//! The standalone app's MIDI runtime (task-188, task-184): owns the MIDI input/output ports and
//! the [`orb_player::midi::MidiRouter`], and is driven by the App's update loop.
//!
//! [`MidiRuntime::configure`] opens or closes the input port (real or virtual) and the master
//! output port from the user's [`MidiSettings`], and configures the router (sync on/off, remote
//! on/off, channel). [`MidiRuntime::tick`], called each App idle, drains the input that arrived
//! since the last call, runs the router against the latest [`Snapshot`] (the clock chases against
//! it), and returns the [`Command`]s to send to the engine; if the app is a MIDI Clock master it
//! also sends the 0xF8 pulses and Start/Stop/Continue over the output port itself.
//!
//! The view [`Action`]s the Standard Mapping produces (Bank, Focus, Instrument, KeyMode) are kept
//! in the router's own state — the mapping updates its bank and keyboard mode internally, so
//! pattern selection and the Program/Select switch work — but are not yet reflected onto the
//! panel (a cosmetic follow-up; the plugin does not reflect them either). Everything that carries
//! a [`Command`] (knobs, switches, the mixer, transport, pattern selection) is sent.
//!
//! A local `led` counter bumps on every message received, for the panel's MIDI LED (the
//! [`Snapshot::midi_in`] counter is owned by the audio callback; on the UI thread we keep ours).

use std::time::Instant;

use orb_player::dj::DjControl;
use orb_player::midi::{
    Action, ClockMaster, LearnTarget, LearnedBinding, LearnedMap, MidiRouter, Timed,
};
use orb_player::midi_io::{MidiInputPort, MidiOutputPort};
use orb_player::{Command, Snapshot};

use crate::bcd::{BcdFocus, BcdLeds};
use crate::dj::DjState;
use crate::keys::KeyMode;
use crate::model::Panel;
use crate::settings::MidiSettings;

/// The names of the virtual ports the app creates when no real port is chosen.
pub const VIRTUAL_IN: &str = "Reborn 338 Virtual In";
pub const VIRTUAL_OUT: &str = "Reborn 338 Virtual Out";

/// Which input port is open: none, the virtual port, or a real port by name.
#[derive(Clone, Debug, PartialEq, Eq)]
enum InputPort {
    Closed,
    Virtual,
    Real(String),
}

/// What the input re-scan does (D7).
#[derive(Clone, Debug, PartialEq, Eq)]
enum InputChoice {
    /// Keep the open port.
    Keep,
    /// Open the virtual port.
    Virtual,
    /// Open the named real port.
    Real(String),
}

/// The re-scan's decision (D7), from the open port, the chosen port (`None`: auto mode)
/// and the port list. Pure, so the tests drive it without MIDI hardware:
///
/// - Closed: auto mode opens the first real port, else the virtual one; a chosen port is (re)tried
///   by name.
/// - Virtual: auto mode switches to the first real port when one appears; a chosen port that
///   reappeared is retried.
/// - Real: kept while it is listed; when it disappears, auto mode falls to the first real port
///   still listed, else the virtual one (a chosen port falls to virtual and is retried from there
///   when it reappears).
fn rescan_decision(current: &InputPort, chosen: Option<&str>, ports: &[String]) -> InputChoice {
    match current {
        InputPort::Closed => match chosen {
            None => match ports.first() {
                Some(first) => InputChoice::Real(first.clone()),
                None => InputChoice::Virtual,
            },
            Some(name) => InputChoice::Real(name.to_string()),
        },
        InputPort::Virtual => match chosen {
            None => match ports.first() {
                Some(first) => InputChoice::Real(first.clone()),
                None => InputChoice::Keep,
            },
            Some(name) if ports.iter().any(|p| p == name) => InputChoice::Real(name.to_string()),
            Some(_) => InputChoice::Keep,
        },
        InputPort::Real(name) => {
            if ports.iter().any(|p| p == name) {
                InputChoice::Keep
            } else {
                match chosen {
                    None => match ports.first() {
                        Some(first) => InputChoice::Real(first.clone()),
                        None => InputChoice::Virtual,
                    },
                    Some(_) => InputChoice::Virtual,
                }
            }
        }
    }
}

/// The standalone app's MIDI subsystem: input port + output port (master clock) + router.
pub struct MidiRuntime {
    input: Option<MidiInputPort>,
    /// Which input port is open (what [`MidiRuntime::input_ports`] would call it).
    input_port: InputPort,
    /// Whether input is wanted at all (remote, sync, or a port chosen).
    want_input: bool,
    /// The chosen input port's name (`None`: auto mode — prefer a real port).
    chosen_input: Option<String>,
    /// Whether an input error was already reported (the App shows it once per event).
    input_error_reported: bool,
    output: Option<MidiOutputPort>,
    /// The BCD3000's output port (the LED feedback): opened when a BCD
    /// controller is selected, closed otherwise — never the master clock's
    /// port (see [`MidiRuntime::set_bcd_output`]).
    bcd_output: Option<MidiOutputPort>,
    /// The open BCD output port's name (`None`: no BCD output).
    bcd_output_name: Option<String>,
    /// The BCD LED sender (the last value sent per CC, the 30 ms throttle).
    bcd_leds: BcdLeds,
    /// The mapping channel (0-based, from the settings): the BCD LED CCs go
    /// out on it.
    channel: u8,
    /// Whether the master clock goes out through the BCD output (the clock
    /// and the BCD want the same port — one handle, not two).
    clock_on_bcd: bool,
    /// The clock output port's name, from the settings (for
    /// [`MidiRuntime::set_bcd_output`] to reopen it when the BCD leaves).
    clock_port: Option<String>,
    router: MidiRouter,
    master: ClockMaster,
    start: Instant,
    /// Bumped on every MIDI message received, for the LED.
    pub led: u64,
    /// The last port error (shown once in an error box by the App).
    pub error: Option<String>,
    /// Whether the master output is on (Send MIDI Clock).
    send_clock: bool,
    /// Offset IN (D8), in microseconds: added to an incoming message's time.
    input_offset_us: i64,
    /// Delay OUT (D8), in microseconds: the master clock runs on a delayed clock.
    output_delay_us: u64,
    /// The sampler module's id in the rack, if the session has one: the sampler's live
    /// notes go to it as [`Command::ModuleMidi`]. `None` until the sampler-909 front
    /// gives the sampler a module (its notes are dropped until then).
    sampler_module: Option<u32>,
}

impl Default for MidiRuntime {
    fn default() -> Self {
        Self {
            input: None,
            input_port: InputPort::Closed,
            want_input: false,
            chosen_input: None,
            input_error_reported: false,
            output: None,
            bcd_output: None,
            bcd_output_name: None,
            bcd_leds: BcdLeds::default(),
            channel: 0,
            clock_on_bcd: false,
            clock_port: None,
            router: MidiRouter::new(),
            master: ClockMaster::new(),
            start: Instant::now(),
            led: 0,
            error: None,
            send_clock: false,
            input_offset_us: 0,
            output_delay_us: 0,
            sampler_module: None,
        }
    }
}

impl MidiRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// The MIDI input ports the system has, by name (for the Options > MIDI list).
    pub fn input_ports() -> Vec<String> {
        MidiInputPort::list()
    }

    /// The MIDI output ports the system has, by name.
    pub fn output_ports() -> Vec<String> {
        MidiOutputPort::list()
    }

    /// Whether the engine is following a MIDI Clock (the Sync LED).
    pub fn syncing(&self) -> bool {
        self.router.syncing()
    }

    /// Whether the Standard Mapping is on.
    pub fn remote(&self) -> bool {
        self.router.remote()
    }

    /// Whether an input port is open.
    pub fn input_open(&self) -> bool {
        self.input.is_some()
    }

    /// The open input port's name, if it is a real port (`None`: virtual or closed).
    pub fn active_input_port(&self) -> Option<&str> {
        match &self.input_port {
            InputPort::Real(name) => Some(name),
            _ => None,
        }
    }

    /// Open the input port: the named real port, or the virtual one when `name` is
    /// `None`. A failure is reported once per event (the App shows it once).
    fn open_input(&mut self, name: Option<&str>) {
        match MidiInputPort::open(name, VIRTUAL_IN) {
            Ok(p) => {
                self.input = Some(p);
                self.input_port = match name {
                    Some(name) => InputPort::Real(name.to_string()),
                    None => InputPort::Virtual,
                };
                self.input_error_reported = false;
            }
            Err(e) => {
                if !self.input_error_reported {
                    self.error = Some(format!("MIDI input: {e}"));
                    self.input_error_reported = true;
                }
            }
        }
    }

    /// Close the input port, if one is open.
    fn close_input(&mut self) {
        self.input = None;
        self.input_port = InputPort::Closed;
    }

    /// The input re-scan (D7): re-list the ports and switch as [`rescan_decision`] says —
    /// a real port that appears wins over the virtual one in auto mode, and a port that
    /// disappears falls back without hanging.
    fn rescan_input(&mut self) {
        let ports = MidiInputPort::list();
        match rescan_decision(&self.input_port, self.chosen_input.as_deref(), &ports) {
            InputChoice::Keep => {}
            InputChoice::Virtual => {
                self.close_input();
                self.open_input(None);
            }
            InputChoice::Real(name) => {
                self.close_input();
                self.open_input(Some(&name));
            }
        }
    }

    /// The sampler module's id the runtime routes channel-5 notes to (`None`: dropped).
    /// The App sets it from the rack whenever the module list changes.
    pub fn set_sampler_module(&mut self, id: Option<u32>) {
        self.sampler_module = id;
    }

    /// The learned map (the adaptive anchors and the CC bindings).
    pub fn learned_map(&self) -> &LearnedMap {
        self.router.learned()
    }

    /// Whether the map changed since the App last asked (a Learn bind or a Clear):
    /// the App persists it then. Asking clears the flag.
    pub fn take_learned_changed(&mut self) -> bool {
        self.router.take_learned_changed()
    }

    /// The DJ LIVE [`Action`]s the router kept (a learned DJ CC, or a DJ note
    /// of the active controller), in input order. The App drains them while
    /// DJ mode is on and applies them to its DJ state.
    pub fn take_dj_actions(&mut self) -> Vec<Timed<Action>> {
        self.router.take_dj_actions()
    }

    /// The DJ LIVE note map of the active controller (empty turns the DJ note
    /// diversion off). The App sets it on entering DJ mode and clears it on
    /// leaving.
    pub fn set_dj_note_map(&mut self, map: Vec<(u8, DjControl)>) {
        self.router.set_dj_note_map(map);
    }

    /// The installed DJ LIVE note map, for the App's tick (the authority
    /// over which map is live).
    pub fn dj_note_map(&self) -> &[(u8, DjControl)] {
        self.router.dj_note_map()
    }

    /// Send one CC on the BCD output port (the LED feedback): a no-op
    /// without a BCD output.
    pub fn send_cc(&mut self, channel: u8, cc: u8, value: u8) {
        if let Some(out) = &mut self.bcd_output
            && let Err(e) = out.send(&[0xB0 | (channel & 0x0F), cc, value & 0x7F])
            && self.error.is_none()
        {
            self.error = Some(format!("MIDI output: {e}"));
        }
    }

    /// Open (or close) the BCD output port: the named port when `want` is
    /// `Some(name)`, closed when `None`. Returns whether the port just
    /// connected — the caller then forces a full LED refresh. A missing
    /// port is an error, shown once (the App surfaces it); the next call
    /// retries (the controller may have been plugged in since). When the
    /// BCD takes the clock's port, the clock moves onto the BCD handle
    /// (one handle, not two); when it leaves, the clock port reopens.
    pub fn set_bcd_output(&mut self, want: Option<&str>) -> bool {
        if want == self.bcd_output_name.as_deref() {
            return false;
        }
        match want {
            Some(name) => match MidiOutputPort::open(Some(name), VIRTUAL_OUT) {
                Ok(p) => {
                    self.bcd_output = Some(p);
                    self.bcd_output_name = Some(name.to_string());
                    self.bcd_leds.reset();
                    if self.send_clock && self.clock_port.as_deref() == Some(name) {
                        self.output = None;
                        self.master.reset();
                        self.clock_on_bcd = true;
                    }
                    true
                }
                Err(e) => {
                    self.bcd_output = None;
                    if self.error.is_none() {
                        self.error = Some(format!("MIDI output: {e}"));
                    }
                    false
                }
            },
            None => {
                let was_clock = self.clock_on_bcd;
                self.bcd_output = None;
                self.bcd_output_name = None;
                self.bcd_leds.reset();
                self.clock_on_bcd = false;
                if was_clock && self.send_clock {
                    self.open_clock_output();
                }
                false
            }
        }
    }

    /// Open the master clock's output port (from [`MidiRuntime::clock_port`]).
    fn open_clock_output(&mut self) {
        match MidiOutputPort::open(self.clock_port.as_deref(), VIRTUAL_OUT) {
            Ok(p) => self.output = Some(p),
            Err(e) => {
                if self.error.is_none() {
                    self.error = Some(format!("MIDI output: {e}"));
                }
            }
        }
    }

    /// The BCD3000's connect sequence (design §7): jog acceleration on
    /// (CC 99 = 127), then a data request (CC 100) — the device answers
    /// with its knob/fader state through the normal map. The caller sends
    /// the full LED refresh after it.
    pub fn bcd_connect(&mut self) {
        let channel = self.channel;
        self.send_cc(channel, 99, 127);
        self.send_cc(channel, 100, 127);
    }

    /// The BCD3000's LED feedback for this frame: compute the 25 LED states
    /// from the live state and send what changed (or all 25 when `force` —
    /// the connect and the controller's (de)selection). Throttled to 30 ms
    /// unless forced. A no-op without a BCD output. The seven inputs are
    /// the LED's sources (snapshot, panel, DJ state, live focus, key mode,
    /// clock, force) — bundling them would hide the call.
    #[allow(clippy::too_many_arguments)]
    pub fn bcd_led_tick(
        &mut self,
        snap: &Snapshot,
        panel: &Panel,
        dj: &DjState,
        focus: &BcdFocus,
        key_mode: KeyMode,
        now: Instant,
        force: bool,
    ) {
        if self.bcd_output.is_none() {
            return;
        }
        let leds = crate::bcd::compute_leds(&crate::bcd::led_inputs(
            snap, panel, dj, focus, key_mode, now,
        ));
        let channel = self.channel;
        for (cc, value) in self.bcd_leds.flush(&leds, now, force) {
            self.send_cc(channel, cc, value);
        }
    }

    /// Arm Learn for a target (`None`: disarm).
    pub fn arm_learn(&mut self, target: Option<LearnTarget>) {
        self.router.arm_learn(target);
    }

    /// What Learn is armed to bind, if the UI armed it.
    pub fn learn_armed(&self) -> Option<LearnTarget> {
        self.router.learn_armed()
    }

    /// The binding Learn just made, for the UI's "last learned" field.
    pub fn last_learned(&self) -> Option<LearnedBinding> {
        self.router.last_learned()
    }

    /// Forget the whole learned map (the UI's Clear).
    pub fn clear_learned(&mut self) {
        self.router.clear_learned();
    }

    /// Feed raw MIDI bytes to the router (the input port's drain calls this; tests feed
    /// bytes directly).
    pub fn feed(&mut self, time: u64, bytes: &[u8]) {
        self.router.feed(time, bytes);
    }

    /// Apply the user's MIDI settings: open or close the input and output ports and reconfigure
    /// the router. Port errors are kept in [`MidiRuntime::error`] for the App to show once.
    pub fn configure(&mut self, s: &MidiSettings) {
        self.error = None;
        self.input_error_reported = false;
        self.chosen_input = s.input_port.clone();
        // input port: open unless remote and sync are both off and no port is wanted
        self.want_input = s.remote_control || s.sync_to_clock || s.input_port.is_some();
        let want = if self.want_input {
            Some(self.chosen_input.clone())
        } else {
            None
        };
        let have = self.input.is_some().then(|| match &self.input_port {
            InputPort::Real(name) => Some(name.clone()),
            _ => None,
        });
        if want != have {
            self.close_input();
            if let Some(name) = want {
                self.open_input(name.as_deref());
            }
        }
        // output port (master clock)
        self.send_clock = s.send_clock;
        self.channel = s.channel0();
        self.clock_port = s.output_port.clone();
        // The BCD output owns its port: when the clock wants the same port,
        // no second handle is opened — the tick sends the clock through the
        // BCD output instead.
        self.clock_on_bcd = s.send_clock
            && self.bcd_output_name.is_some()
            && self.bcd_output_name.as_deref() == s.output_port.as_deref();
        let want_out = s.send_clock && !self.clock_on_bcd;
        let have_out = self.output.is_some();
        match (want_out, have_out) {
            (true, false) => self.open_clock_output(),
            (false, true) => {
                self.output = None;
                self.master.reset();
            }
            _ => {}
        }
        self.router
            .configure(s.sync_to_clock, s.remote_control, s.channel0());
        self.router.set_learned(s.learn.to_map());
        self.input_offset_us = s.input_offset_us;
        self.output_delay_us = s.output_delay_us;
    }

    /// Drain the input, run the router against `snap`, send the master clock bytes if on, and
    /// return the [`Command`]s the App should send to the engine via the link.
    pub fn tick(&mut self, snap: &Snapshot) -> Vec<Command> {
        let now = self.start.elapsed().as_micros() as u64;
        // auto-detect (D7): re-scan the ports each tick while input is wanted
        if self.want_input {
            self.rescan_input();
        }
        if let Some(input) = &self.input {
            let mut packets = Vec::new();
            input.drain(&mut packets);
            for p in &packets {
                // offset IN (D8): shift the incoming message's time (clamped at 0)
                self.feed(p.time.saturating_add_signed(self.input_offset_us), &p.bytes);
            }
            self.led = self.led.wrapping_add(packets.len() as u64);
        }
        let mut commands = Vec::new();
        self.router.tick(now, snap, &mut commands);
        // the live notes: the fixed devices play by Command::Note, the sampler by its module
        for n in self.router.take_live_notes() {
            if let Some(c) = n.event.command(self.sampler_module) {
                commands.push(c);
            }
        }
        // the master side: emit clock pulses and transport at the engine's own tempo, on a
        // clock delayed by the OUT delay (D8) — through the BCD output when the clock and
        // the BCD want the same port (one handle, not two)
        if self.send_clock {
            let bytes = self.master.tick(
                now.saturating_sub(self.output_delay_us),
                snap.tempo,
                snap.playing,
            );
            if !bytes.is_empty() {
                let out = if self.clock_on_bcd {
                    self.bcd_output.as_mut()
                } else {
                    self.output.as_mut()
                };
                if let Some(out) = out
                    && let Err(e) = out.send(&bytes)
                    && self.error.is_none()
                {
                    self.error = Some(format!("MIDI output: {e}"));
                }
            }
        }
        commands
    }
}

impl crate::app::App {
    /// Apply new MIDI settings (from the Options menu's toggles): store them, mark the file dirty,
    /// reconfigure the runtime, surface any port error once, and save. The runtime opens or
    /// closes its ports and the router's sync/remote/channel as needed. The runtime owns the
    /// learned map (Learn and Clear write it), so the settings take the runtime's map: a
    /// settings change never clobbers a bind made since the last save.
    pub fn set_midi_settings(&mut self, midi: crate::settings::MidiSettings) {
        let mut midi = midi;
        if let Some(m) = self.midi.as_mut() {
            midi.learn = crate::settings::LearnedSettings::from_map(m.learned_map());
        }
        self.settings.set_midi(midi.clone());
        let mut err = None;
        if let Some(m) = self.midi.as_mut() {
            m.configure(&midi);
            err = m.error.take();
        }
        if let Some(e) = err {
            self.fail(e);
        }
        let _ = self.settings.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn rescan_prefers_a_real_port_when_closed() {
        // auto mode, nothing open: the first real port wins, else the virtual one
        assert_eq!(
            rescan_decision(&InputPort::Closed, None, &ports(&["Keys", "Pad"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Closed, None, &ports(&[])),
            InputChoice::Virtual
        );
        // a chosen port is (re)tried by name
        assert_eq!(
            rescan_decision(&InputPort::Closed, Some("Keys"), &ports(&[])),
            InputChoice::Real("Keys".to_string())
        );
    }

    #[test]
    fn rescan_switches_from_virtual_to_real() {
        assert_eq!(
            rescan_decision(&InputPort::Virtual, None, &ports(&["Keys"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Virtual, None, &ports(&[])),
            InputChoice::Keep
        );
        // a chosen port that reappeared is retried from the virtual fallback
        assert_eq!(
            rescan_decision(&InputPort::Virtual, Some("Keys"), &ports(&["Keys"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Virtual, Some("Keys"), &ports(&[])),
            InputChoice::Keep
        );
    }

    #[test]
    fn rescan_falls_back_when_the_open_port_disappears() {
        let open = InputPort::Real("Keys".to_string());
        assert_eq!(
            rescan_decision(&open, None, &ports(&["Keys", "Pad"])),
            InputChoice::Keep
        );
        // another real port is still listed: fall to it
        assert_eq!(
            rescan_decision(&open, None, &ports(&["Pad"])),
            InputChoice::Real("Pad".to_string())
        );
        // nothing real left: fall to the virtual port, in auto and chosen mode alike
        assert_eq!(
            rescan_decision(&open, None, &ports(&[])),
            InputChoice::Virtual
        );
        assert_eq!(
            rescan_decision(&open, Some("Keys"), &ports(&[])),
            InputChoice::Virtual
        );
    }

    #[test]
    fn bcd_output_without_hardware_is_a_noop() {
        let mut rt = MidiRuntime::default();
        // No BCD output: the LED tick and a CC send do nothing, no error.
        let snap = Snapshot::default();
        let panel = Panel::default();
        let dj = DjState::default();
        let focus = BcdFocus::default();
        rt.bcd_led_tick(
            &snap,
            &panel,
            &dj,
            &focus,
            KeyMode::Patterns,
            Instant::now(),
            false,
        );
        rt.send_cc(0, 18, 127);
        assert!(rt.error.is_none());
        // Closing what is not open changes nothing.
        assert!(!rt.set_bcd_output(None));
        assert!(rt.error.is_none());
    }

    #[test]
    fn bcd_output_missing_port_fails_once_and_retries() {
        let mut rt = MidiRuntime::default();
        // A port that does not exist: not connected, one error kept.
        assert!(!rt.set_bcd_output(Some("no-such-bcd-port")));
        assert!(rt.error.is_some());
        // The next call retries (the controller may have been plugged in).
        rt.error = None;
        assert!(!rt.set_bcd_output(Some("no-such-bcd-port")));
        assert!(rt.error.is_some());
    }
}
