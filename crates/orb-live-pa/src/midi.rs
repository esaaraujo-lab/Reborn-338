//! MIDI: the real MIDI Clock sync, the BCD controllers and the device
//! library.
//!
//! The sync is REAL and has no button (Elton, 09/12 09:58): the app
//! follows an external MIDI Clock when one is present — the clock's tempo
//! becomes the master tempo, and both instances follow it (the synced
//! instance tracks the master; the pitch stays the offset). On the web
//! there is no Web MIDI, so the master tempo is the tempo knob there (a
//! known gap, shared with the main app).
//!
//! The controller map is the BCD3000 + BCD2000 map of
//! `memory/dj-live-bcd.md` (the manuals): the two models share almost
//! everything and swap PLAY/CUE between them. The hardware drives the
//! racks: the PITCH faders are the master tempo and the shuffle, the
//! rotaries and the FX Data bank act on the focused instrument (through
//! the soft takeover), and the buttons become focus, cue, loop, kill and
//! scratch (`performance.rs` applies them). The crossfader (CC 1) and the
//! CUE buttons have no function in the Live PA (no crossfader, no cue).
//! The device library (`devices.rs`) identifies the plugged device by
//! its port name, so a BCD2000 alone switches the map to the 2000 and
//! an unknown device falls back to the generic live-notes path.
//!
//! MIDI output (native only) drives the BCD's LEDs: [`MidiOut`] opens the
//! output ports, `bcd_connect` runs the connect sequence (CC 99 jog
//! accel on, CC 100 data request), and the app sends the LED diffs
//! (`bcd::BcdLeds::flush`, 30 ms throttle) through `send_cc`.

use std::sync::{Arc, Mutex};

use orb_engine::song::TICKS_PER_BAR;
use orb_player::midi::{ClockSync, Message, MidiRouter, Parser, Timed};

/// The queued raw MIDI bytes: the callback's timestamp (microseconds
/// since start) and the bytes.
type QueuedMidi = Vec<(u64, Vec<u8>)>;
use orb_player::{Command, Snapshot};

use crate::deck::DeckId;
use crate::devices::DetectedDevice;
#[cfg(not(target_arch = "wasm32"))]
use crate::devices::{identify, model_for};

/// A MIDI action from a controller (a BCD button or fader).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MidiAction {
    Play(DeckId),
    /// The gain (the VOLUME fader or the GAIN rotary), 0..127.
    Gain(DeckId, u8),
    /// The jog wheel, relative steps (−1 / +1).
    Jog(DeckId, i8),
    /// The BEND −/+ buttons: a fine nudge, one beat back/forward.
    Nudge(DeckId, i8),
    LoadPrev(DeckId),
    LoadNext(DeckId),
    /// The controller's SYNC: re-sync the instance to the other one now (the
    /// sync itself is automatic; this is only a manual re-sync).
    Sync(DeckId),
    // --- the live actions (the BCD drives the racks) ---
    /// An FX Data rotary (CC 13–16), slot 0..3, value 0..127: the focused
    /// instrument's banked parameter, through the soft takeover.
    FxData(u8, u8),
    /// The LOW/MID/HIGH rotaries (CC 3/4/5 A, 7/8/9 B), value 0..127.
    RotLow(DeckId, u8),
    RotMid(DeckId, u8),
    RotHigh(DeckId, u8),
    /// The GAIN rotary (CC 6 A, 10 B), value 0..127: the focused MIX
    /// channel's level.
    RotGain(DeckId, u8),
    /// FX ▼/▲: the previous/next focused instrument.
    FocusPrev,
    FocusNext,
    /// ACTION: back to 303-1, and a TAP (the master tempo).
    FocusHome,
    /// CUE SELECT A/B: the instance the shared controls act on.
    FocusDeck(DeckId),
    /// KEY: the program-synth mode (LED only — no keyboard in Live PA).
    Key,
    /// SET CUE: the focused pattern on/off.
    SetCue(DeckId),
    /// RELOOP: retrigger (back to the current bar's start).
    Reloop(DeckId),
    /// SET LOOP: the loop on/off.
    SetLoop(DeckId),
    /// CUT/KILL LOW/MID/HIGH: the focused MIX channel's mute.
    KillLow(DeckId),
    KillMid(DeckId),
    KillHigh(DeckId),
    /// SCRATCH held (NoteOn) or released (NoteOff): the jog rolls the
    /// position while held, the focus otherwise.
    Scratch(DeckId, bool),
    /// CUE: pre-listen the instance (split cue — the master mono on the
    /// left, the cued instance mono on the right). A second press
    /// un-cues; cueing one instance un-cues the other.
    Cue(DeckId),
    /// PITCH A: the master tempo, absolute, 0..127 →
    /// 60..200 BPM.
    MasterTempo(u8),
    /// PITCH B: the shuffle, 0..127.
    Shuffle(u8),
    /// FX ON: no function (no PCF toggle path).
    FxOn,
    /// PHONES/PFL MIX (CC 17): no function.
    PhonesMix(u8),
}

/// Which BCD model drives the app (Elton's is the 3000).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BcdModel {
    #[default]
    Bcd3000,
    Bcd2000,
}

/// Map one parsed MIDI message to a controller action, if it is one.
/// The channel is ignored: the BCD sends on channel 1 by default and the
/// app's mapping channel is a setting the new app does not have yet.
/// This is the live map: the hardware drives the racks — the PITCH
/// faders are the master tempo and the shuffle, the rotaries and the FX
/// Data bank act on the focused instrument, the buttons are focus/cue/
/// loop/kill/scratch, and the CUE buttons pre-listen their instance
/// (split cue). The crossfader (CC 1) has no function in the Live PA
/// (no crossfader), so it maps to nothing.
pub fn bcd_action(model: BcdModel, m: &Message) -> Option<MidiAction> {
    match *m {
        Message::ControlChange {
            controller, value, ..
        } => match controller {
            11 => Some(MidiAction::MasterTempo(value)),
            12 => Some(MidiAction::Shuffle(value)),
            0 => Some(MidiAction::Gain(DeckId::A, value)),
            2 => Some(MidiAction::Gain(DeckId::B, value)),
            6 => Some(MidiAction::RotGain(DeckId::A, value)),
            10 => Some(MidiAction::RotGain(DeckId::B, value)),
            // CC 1 (the crossfader) has no function in the Live PA
            19 => Some(MidiAction::Jog(DeckId::A, jog_step(value))),
            18 => Some(MidiAction::Jog(DeckId::B, jog_step(value))),
            3 => Some(MidiAction::RotLow(DeckId::A, value)),
            4 => Some(MidiAction::RotMid(DeckId::A, value)),
            5 => Some(MidiAction::RotHigh(DeckId::A, value)),
            7 => Some(MidiAction::RotLow(DeckId::B, value)),
            8 => Some(MidiAction::RotMid(DeckId::B, value)),
            9 => Some(MidiAction::RotHigh(DeckId::B, value)),
            13 => Some(MidiAction::FxData(0, value)),
            14 => Some(MidiAction::FxData(1, value)),
            15 => Some(MidiAction::FxData(2, value)),
            16 => Some(MidiAction::FxData(3, value)),
            17 => Some(MidiAction::PhonesMix(value)),
            _ => None,
        },
        Message::NoteOn { note, velocity, .. } if velocity > 0 => {
            // PLAY/CUE are swapped between the models (the doc's table):
            // PLAY is 18/26 on the 3000 and 19/27 on the 2000, CUE the
            // other two — the pre-listen (split cue)
            let (play_a, play_b, cue_a, cue_b) = match model {
                BcdModel::Bcd3000 => (18, 26, 19, 27),
                BcdModel::Bcd2000 => (19, 27, 18, 26),
            };
            match note {
                n if n == play_a => Some(MidiAction::Play(DeckId::A)),
                n if n == play_b => Some(MidiAction::Play(DeckId::B)),
                n if n == cue_a => Some(MidiAction::Cue(DeckId::A)),
                n if n == cue_b => Some(MidiAction::Cue(DeckId::B)),
                0 => Some(MidiAction::LoadPrev(DeckId::A)),
                1 => Some(MidiAction::LoadNext(DeckId::A)),
                6 => Some(MidiAction::LoadPrev(DeckId::B)),
                7 => Some(MidiAction::LoadNext(DeckId::B)),
                2 => Some(MidiAction::Nudge(DeckId::A, -1)),
                3 => Some(MidiAction::Nudge(DeckId::A, 1)),
                8 => Some(MidiAction::Nudge(DeckId::B, -1)),
                9 => Some(MidiAction::Nudge(DeckId::B, 1)),
                16 => Some(MidiAction::Sync(DeckId::A)),
                24 => Some(MidiAction::Sync(DeckId::B)),
                4 => Some(MidiAction::SetCue(DeckId::A)),
                5 => Some(MidiAction::Reloop(DeckId::A)),
                15 => Some(MidiAction::SetLoop(DeckId::A)),
                10 => Some(MidiAction::SetCue(DeckId::B)),
                11 => Some(MidiAction::Reloop(DeckId::B)),
                23 => Some(MidiAction::SetLoop(DeckId::B)),
                12 => Some(MidiAction::KillLow(DeckId::A)),
                13 => Some(MidiAction::KillMid(DeckId::A)),
                14 => Some(MidiAction::KillHigh(DeckId::A)),
                20 => Some(MidiAction::KillLow(DeckId::B)),
                21 => Some(MidiAction::KillMid(DeckId::B)),
                22 => Some(MidiAction::KillHigh(DeckId::B)),
                17 => Some(MidiAction::Scratch(DeckId::A, true)),
                25 => Some(MidiAction::Scratch(DeckId::B, true)),
                28 => Some(MidiAction::Key),
                31 => Some(MidiAction::FxOn),
                32 => Some(MidiAction::FocusNext),
                33 => Some(MidiAction::FocusPrev),
                34 => Some(MidiAction::FocusHome),
                35 => Some(MidiAction::FocusDeck(DeckId::A)),
                36 => Some(MidiAction::FocusDeck(DeckId::B)),
                _ => None,
            }
        }
        // SCRATCH releases (NoteOff): the jog goes back to the focus.
        Message::NoteOff { note, .. } => match note {
            17 => Some(MidiAction::Scratch(DeckId::A, false)),
            25 => Some(MidiAction::Scratch(DeckId::B, false)),
            _ => None,
        },
        _ => None,
    }
}

/// A jog CC value to relative steps: 63 is −1, 65 is +1 (the BCD's
/// relative mode; other values are the same direction, faster).
fn jog_step(value: u8) -> i8 {
    if value == 63 || value < 64 { -1 } else { 1 }
}

/// The MIDI Clock's LED CCs (the doc's correction, 06/12/2026): PLAY 18/10
/// and CUE 17/9, deck A/B. 64..127 lights the LED, 0..63 turns it off.
pub fn led_cc(id: DeckId, play: bool) -> u8 {
    match (id, play) {
        (DeckId::A, true) => 18,
        (DeckId::A, false) => 17,
        (DeckId::B, true) => 10,
        (DeckId::B, false) => 9,
    }
}

/// The MIDI input: every input port, fed into one parser, one clock, and
/// the BCD map. The clock and the controller may be the same device or
/// two different ones — opening every port covers both. The input
/// callbacks only queue raw bytes (they cannot touch the clock, which
/// lives on the UI thread); the UI thread drains the queue each frame.
pub struct MidiIn {
    /// The clock sync: the external MIDI Clock's tempo and position.
    pub clock: ClockSync,
    parser: Parser,
    /// The queued actions the app drains each frame.
    actions: Arc<Mutex<Vec<MidiAction>>>,
    /// The raw bytes the input callbacks queued (time in microseconds,
    /// since `start`), drained by the UI thread.
    queue: Arc<Mutex<QueuedMidi>>,
    /// The BCD model the map uses (Elton's is the 3000; the device
    /// library picks the 2000 when only a BCD2000 is plugged).
    pub model: BcdModel,
    /// The plugged input ports and what the device library knows about
    /// them (filled by `open_all`).
    pub detected: Vec<DetectedDevice>,
    /// The generic MIDI Learn router (the Live PA app sets it): when
    /// present, the raw bytes also feed it, so a learned CC drives its
    /// target and a Learn arm binds the next CC. `None` when the app has
    /// no Learn — an un-drained router would grow unbounded.
    pub router: Option<MidiRouter>,
    /// The open input connections (kept alive by holding them).
    #[cfg(not(target_arch = "wasm32"))]
    _connections: Vec<midir::MidiInputConnection<()>>,
    /// The start time, for the clock's microsecond timestamps.
    start: Arc<web_time::Instant>,
    /// The last error (a port that failed to open), shown once.
    pub error: Option<String>,
}

impl MidiIn {
    /// Open every MIDI input port (native). No port is an error only when
    /// the MIDI system itself fails — an app with no controller still
    /// runs, it just has no clock and no controller.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_all() -> Self {
        let mut this = Self {
            clock: ClockSync::new(),
            parser: Parser::new(),
            actions: Arc::new(Mutex::new(Vec::new())),
            queue: Arc::new(Mutex::new(Vec::new())),
            model: BcdModel::default(),
            detected: Vec::new(),
            router: None,
            _connections: Vec::new(),
            start: Arc::new(web_time::Instant::now()),
            error: None,
        };
        let probe = match midir::MidiInput::new("Live PA") {
            Ok(i) => i,
            Err(e) => {
                this.error = Some(format!("MIDI: {e}"));
                return this;
            }
        };
        for port in probe.ports() {
            let name = probe
                .port_name(&port)
                .unwrap_or_else(|_| "MIDI port".to_string());
            // plug and play: the device library identifies the port, so
            // the app knows what is plugged in
            this.detected.push(DetectedDevice {
                port: name.clone(),
                device: identify(&name),
            });
            let queue = this.queue.clone();
            let start = this.start.clone();
            let input = match midir::MidiInput::new("Live PA") {
                Ok(i) => i,
                Err(e) => {
                    this.error = Some(format!("MIDI: {e}"));
                    break;
                }
            };
            match input.connect(
                &port,
                &format!("Live PA in ({name})"),
                move |_, bytes, _| {
                    let t = start.elapsed().as_micros() as u64;
                    if let Ok(mut q) = queue.lock() {
                        q.push((t, bytes.to_vec()));
                    }
                },
                (),
            ) {
                Ok(c) => this._connections.push(c),
                Err(e) => {
                    this.error = Some(format!("MIDI: cannot open {name}: {e}"));
                }
            }
        }
        // a plugged BCD2000 alone switches the map to the 2000
        this.model = model_for(&this.detected);
        this
    }

    /// Drain the input callbacks' queue through the parser: the clock
    /// gets its messages, the BCD map gets its actions.
    pub fn drain(&mut self) {
        let packets = self
            .queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        for (t, bytes) in packets {
            self.feed(t, &bytes);
        }
    }

    /// Feed raw MIDI bytes (the input port's drain, or a test): the clock
    /// gets its messages, the BCD map gets its actions, and the Learn
    /// router gets them too when the app set one.
    pub fn feed(&mut self, time_us: u64, bytes: &[u8]) {
        if let Some(r) = self.router.as_mut() {
            r.feed(time_us, bytes);
        }
        let mut out: Vec<Timed<Message>> = Vec::new();
        self.parser.feed(time_us, bytes, &mut out);
        for t in out {
            self.clock.message(t.time, &t.event);
            if let Some(a) = bcd_action(self.model, &t.event)
                && let Ok(mut q) = self.actions.lock()
            {
                q.push(a);
            }
        }
    }

    /// The clock's tick: the commands the engines should get (Tempo when
    /// the clock's tempo moved, Position when a pulse arrived), against
    /// deck A's snapshot (the master deck).
    pub fn tick(&mut self, snap: &Snapshot) -> Vec<Command> {
        let now = self.start.elapsed().as_micros() as u64;
        let mut out = Vec::new();
        self.clock.tick(now, snap, &mut out);
        out
    }

    /// Whether an external MIDI Clock is driving the tempo now.
    pub fn syncing(&self) -> bool {
        self.clock.following()
    }

    /// The clock's tempo (BPM*1000), when it is following.
    pub fn tempo(&self) -> u32 {
        self.clock.tempo()
    }

    /// The plugged devices, as one line for the header: the known
    /// devices' names, then the unknown ports' count ("BCD3000",
    /// "BCD3000 + 1 more", "no MIDI devices").
    pub fn device_summary(&self) -> String {
        if self.detected.is_empty() {
            return "no MIDI devices".into();
        }
        let mut known: Vec<&str> = self
            .detected
            .iter()
            .filter_map(|d| d.device.map(|m| m.name))
            .collect();
        known.sort();
        known.dedup();
        let unknown = self.detected.iter().filter(|d| d.device.is_none()).count();
        let mut s = known.join(" + ");
        if unknown > 0 {
            if !s.is_empty() {
                s.push_str(" + ");
            }
            s.push_str(&format!("{unknown} more"));
        }
        s
    }

    /// Drain the queued controller actions.
    pub fn take_actions(&mut self) -> Vec<MidiAction> {
        self.actions
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    /// The nudge of a jog/bend step, in ticks: one beat (the decks nudge
    /// by the beat, so a nudge never lands off the grid).
    pub fn nudge_ticks(step: i8) -> i32 {
        step as i32 * (TICKS_PER_BAR as i32 / 4)
    }
}

/// The MIDI output (native only): the BCD's LEDs. Every output port is
/// opened, as every input port is — the BCD is the device that answers
/// the LED CCs; another device simply ignores them.
#[cfg(not(target_arch = "wasm32"))]
pub struct MidiOut {
    /// The open output connections (kept alive by holding them).
    connections: Vec<midir::MidiOutputConnection>,
    /// The last error (a port that failed to open), shown once.
    pub error: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl MidiOut {
    /// Open every MIDI output port. No port is an error only when the
    /// MIDI system itself fails — an app with no controller still runs,
    /// it just has no LEDs.
    pub fn open_all() -> Self {
        let mut this = Self {
            connections: Vec::new(),
            error: None,
        };
        let probe = match midir::MidiOutput::new("Live PA") {
            Ok(o) => o,
            Err(e) => {
                this.error = Some(format!("MIDI out: {e}"));
                return this;
            }
        };
        for port in probe.ports() {
            let name = probe
                .port_name(&port)
                .unwrap_or_else(|_| "MIDI port".to_string());
            let output = match midir::MidiOutput::new("Live PA") {
                Ok(o) => o,
                Err(e) => {
                    this.error = Some(format!("MIDI out: {e}"));
                    break;
                }
            };
            match output.connect(&port, &format!("Live PA out ({name})")) {
                Ok(c) => this.connections.push(c),
                Err(e) => {
                    this.error = Some(format!("MIDI out: cannot open {name}: {e}"));
                }
            }
        }
        this
    }

    /// Send one CC (channel 1, the BCD's channel) to every open port.
    pub fn send_cc(&mut self, cc: u8, value: u8) {
        for c in self.connections.iter_mut() {
            let _ = c.send(&[0xB0, cc, value]);
        }
    }

    /// The BCD connect sequence (the main app's `bcd_connect`): CC 99
    /// jog accel on, CC 100 data request — the controller answers by
    /// sending its state, and its LEDs come under the app's control.
    pub fn bcd_connect(&mut self) {
        self.send_cc(99, 127);
        self.send_cc(100, 127);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::midi::Message;

    #[test]
    fn bcd3000_and_bcd2000_play_are_not_swapped() {
        let note = |model: BcdModel, n: u8| {
            bcd_action(
                model,
                &Message::NoteOn {
                    channel: 0,
                    note: n,
                    velocity: 127,
                },
            )
        };
        // PLAY is note 18 on the 3000, 19 on the 2000 (swapped with CUE)
        assert_eq!(
            note(BcdModel::Bcd3000, 18),
            Some(MidiAction::Play(DeckId::A))
        );
        assert_eq!(
            note(BcdModel::Bcd2000, 19),
            Some(MidiAction::Play(DeckId::A))
        );
        // the CUE buttons (the swapped notes) pre-listen their instance
        assert_eq!(
            note(BcdModel::Bcd3000, 19),
            Some(MidiAction::Cue(DeckId::A))
        );
        assert_eq!(
            note(BcdModel::Bcd2000, 18),
            Some(MidiAction::Cue(DeckId::A))
        );
        assert_eq!(
            note(BcdModel::Bcd3000, 27),
            Some(MidiAction::Cue(DeckId::B))
        );
        assert_eq!(
            note(BcdModel::Bcd2000, 26),
            Some(MidiAction::Cue(DeckId::B))
        );
    }

    #[test]
    fn bcd_gain_jog_map() {
        let cc = |c: u8, v: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::ControlChange {
                    channel: 0,
                    controller: c,
                    value: v,
                },
            )
        };
        assert_eq!(cc(11, 64), Some(MidiAction::MasterTempo(64)));
        assert_eq!(cc(12, 64), Some(MidiAction::Shuffle(64)));
        assert_eq!(cc(0, 100), Some(MidiAction::Gain(DeckId::A, 100)));
        // the crossfader has no function in Live PA
        assert_eq!(cc(1, 64), None);
        assert_eq!(cc(19, 65), Some(MidiAction::Jog(DeckId::A, 1)));
        assert_eq!(cc(18, 63), Some(MidiAction::Jog(DeckId::B, -1)));
        assert_eq!(cc(3, 90), Some(MidiAction::RotLow(DeckId::A, 90)));
        assert_eq!(cc(6, 90), Some(MidiAction::RotGain(DeckId::A, 90)));
    }

    #[test]
    fn bcd_map_turns_pitch_into_tempo_and_shuffle() {
        let cc = |c: u8, v: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::ControlChange {
                    channel: 0,
                    controller: c,
                    value: v,
                },
            )
        };
        assert_eq!(cc(11, 64), Some(MidiAction::MasterTempo(64)));
        assert_eq!(cc(12, 64), Some(MidiAction::Shuffle(64)));
        assert_eq!(cc(3, 90), Some(MidiAction::RotLow(DeckId::A, 90)));
        assert_eq!(cc(9, 90), Some(MidiAction::RotHigh(DeckId::B, 90)));
        assert_eq!(cc(13, 90), Some(MidiAction::FxData(0, 90)));
        assert_eq!(cc(16, 90), Some(MidiAction::FxData(3, 90)));
        assert_eq!(cc(6, 90), Some(MidiAction::RotGain(DeckId::A, 90)));
        assert_eq!(cc(17, 90), Some(MidiAction::PhonesMix(90)));
        assert_eq!(cc(0, 90), Some(MidiAction::Gain(DeckId::A, 90)));
        assert_eq!(cc(1, 90), None);
    }

    #[test]
    fn bcd_map_buttons_are_focus_cue_loop_kill_scratch() {
        let note = |n: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::NoteOn {
                    channel: 0,
                    note: n,
                    velocity: 127,
                },
            )
        };
        assert_eq!(note(32), Some(MidiAction::FocusNext));
        assert_eq!(note(33), Some(MidiAction::FocusPrev));
        assert_eq!(note(34), Some(MidiAction::FocusHome));
        assert_eq!(note(35), Some(MidiAction::FocusDeck(DeckId::A)));
        assert_eq!(note(36), Some(MidiAction::FocusDeck(DeckId::B)));
        assert_eq!(note(28), Some(MidiAction::Key));
        assert_eq!(note(31), Some(MidiAction::FxOn));
        assert_eq!(note(4), Some(MidiAction::SetCue(DeckId::A)));
        assert_eq!(note(5), Some(MidiAction::Reloop(DeckId::A)));
        assert_eq!(note(15), Some(MidiAction::SetLoop(DeckId::A)));
        assert_eq!(note(12), Some(MidiAction::KillLow(DeckId::A)));
        assert_eq!(note(22), Some(MidiAction::KillHigh(DeckId::B)));
        assert_eq!(note(17), Some(MidiAction::Scratch(DeckId::A, true)));
        // SCRATCH releases on NoteOff
        let off = bcd_action(
            BcdModel::Bcd3000,
            &Message::NoteOff {
                channel: 0,
                note: 17,
                velocity: 0,
            },
        );
        assert_eq!(off, Some(MidiAction::Scratch(DeckId::A, false)));
    }
}
