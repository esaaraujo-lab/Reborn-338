//! The standalone app's MIDI runtime: every input port, source-aware,
//! through the shared live rig (`orb_player::live`) — the same code the
//! Live PA's two instances run, here with one instance. That is the
//! parity rule: MIDI by instrument, functional persistent Learn, playing
//! over the patterns (transpose/hits/707), section CCs, wheels/pedal,
//! external clock start/stop/tempo, per-port role/destination and soft
//! takeover behave identically in both apps.
//!
//! Input ports are always open (a plugged keyboard/controller plays at
//! once; Remote gates the section CCs/Standard Mapping, Sync gates the
//! external clock). A chosen input port restricts input to that port.
//! The master clock output and the BCD LED outputs are separate.

use std::time::Instant;

use orb_player::live::{
    BcdLeds, Destination, LearnTrigger, LedInputs, LiveContext, LiveEffect, LiveInstrument,
    LiveRig, SourceConfig, SourceRole, compute_leds,
};
use orb_player::midi::ClockMaster;
use orb_player::midi_io::{MidiInputPort, MidiOutputPort, MidiPortInfo, VIRTUAL_PORTS_SUPPORTED};
use orb_player::{Command, Snapshot};

use crate::model::Panel;
use crate::settings::MidiSettings;

pub const VIRTUAL_IN: &str = "Reborn 338 Virtual In";
pub const VIRTUAL_OUT: &str = "Reborn 338 Virtual Out";

/// One input the rescan wants open: a real enumerated port, or the virtual
/// port (macOS/Linux only).
enum WantedInput {
    Real(MidiPortInfo),
    Virtual,
}

impl WantedInput {
    fn label(&self) -> &str {
        match self {
            WantedInput::Real(info) => &info.label,
            WantedInput::Virtual => VIRTUAL_IN,
        }
    }
}

/// Which inputs to open. On Windows (no virtual ports) a chosen port that
/// is absent — renamed by the OS, unplugged, or a name saved on the Mac —
/// falls back to **all real ports**, so the plugged-in controller opens and
/// is recognized instead of the old impossible virtual fallback that
/// demanded a third-party MIDI driver. Where virtual ports exist
/// (macOS/Linux) an explicit "only this port" choice stays explicit: absent
/// means the virtual port, not every real source. With no choice, all real
/// ports open; with no real ports, the virtual port where supported, else
/// the runtime waits and the rescan picks the controller up when it appears.
/// A chosen label matches exactly one port; a legacy raw name with no exact
/// label match opens its first occurrence only.
fn wanted_inputs(
    chosen: Option<&str>,
    listed: &[MidiPortInfo],
    virtual_supported: bool,
) -> Vec<WantedInput> {
    if let Some(wanted) = chosen {
        if let Some(info) = listed.iter().find(|info| info.label == wanted) {
            return vec![WantedInput::Real(info.clone())];
        }
        if let Some(info) = listed.iter().find(|info| info.name == wanted) {
            return vec![WantedInput::Real(info.clone())];
        }
        if virtual_supported {
            return vec![WantedInput::Virtual];
        }
        // Windows: fall through to all real ports.
    }
    if listed.is_empty() {
        return if virtual_supported {
            vec![WantedInput::Virtual]
        } else {
            Vec::new()
        };
    }
    listed.iter().cloned().map(WantedInput::Real).collect()
}

/// What one runtime tick produced for the App.
#[derive(Default)]
pub struct MidiTick {
    pub commands: Vec<Command>,
    pub status: Option<String>,
    /// Learn or live settings changed: persist the settings file.
    pub persist: bool,
    /// A controller map asked to load the previous/next song
    /// (-1/+1): the App owns the collection.
    pub load: Option<i32>,
}

pub struct MidiRuntime {
    inputs: Vec<(String, MidiInputPort)>,
    chosen_input: Option<String>,
    chosen_output: Option<String>,
    output: Option<MidiOutputPort>,
    output_label: Option<String>,
    led_outputs: Vec<(String, MidiOutputPort)>,
    leds: BcdLeds,
    pub rig: LiveRig,
    master: ClockMaster,
    start: Instant,
    pub led: u64,
    pub error: Option<String>,
    send_clock: bool,
    input_offset_us: i64,
    output_delay_us: u64,
    error_reported: bool,
    last_rescan: Option<Instant>,
    /// Scanner: guided automatic map generator + map test listen
    /// (Elton, 11/12 23:37), the same as the Live PA.
    pub generator: Option<orb_player::live::MapGenerator>,
    generator_parser: orb_player::midi::Parser,
    pub test_source: Option<String>,
    test_parser: orb_player::midi::Parser,
    /// Recognized controllers and their library maps, per source
    /// port (controllers.rs). A source with no device is generic.
    devices: Vec<crate::controllers::ActiveDevice>,
    recognizing: Vec<crate::controllers::Recognizing>,
    /// The profile's generated/imported map, overriding the
    /// library's on the port it matches.
    profile_map: Option<orb_controllers::ControllerMap>,
    /// Raw capture for the controller window's guided
    /// test/generator.
    capture: bool,
    captured: Vec<[u8; 3]>,
    last_tick: Instant,
    pending_load: Option<i32>,
}

impl Default for MidiRuntime {
    fn default() -> Self {
        Self {
            inputs: Vec::new(),
            chosen_input: None,
            chosen_output: None,
            output: None,
            output_label: None,
            led_outputs: Vec::new(),
            leds: BcdLeds::default(),
            rig: LiveRig::new(1),
            master: ClockMaster::new(),
            start: Instant::now(),
            led: 0,
            error: None,
            send_clock: false,
            input_offset_us: 0,
            output_delay_us: 0,
            error_reported: false,
            last_rescan: None,
            generator: None,
            generator_parser: orb_player::midi::Parser::default(),
            test_source: None,
            test_parser: orb_player::midi::Parser::default(),
            devices: Vec::new(),
            recognizing: Vec::new(),
            profile_map: None,
            capture: false,
            captured: Vec::new(),
            last_tick: Instant::now(),
            pending_load: None,
        }
    }
}

impl MidiRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn input_ports() -> Vec<String> {
        MidiInputPort::list()
    }

    pub fn output_ports() -> Vec<String> {
        MidiOutputPort::list()
    }

    pub fn syncing(&self) -> bool {
        self.rig.clock_following()
    }

    pub fn remote(&self) -> bool {
        self.rig.instances[0].settings.remote_enabled
    }

    pub fn input_open(&self) -> bool {
        !self.inputs.is_empty()
    }

    pub fn active_inputs(&self) -> Vec<String> {
        self.inputs.iter().map(|(n, _)| n.clone()).collect()
    }

    fn report(&mut self, e: String) {
        if !self.error_reported && self.error.is_none() {
            self.error = Some(e);
            self.error_reported = true;
        }
    }

    /// Re-scan input ports: all real ports (or only the chosen one), the
    /// virtual port when there is no real one. Removed sources release
    /// what they held.
    fn rescan_inputs(&mut self, effects: &mut Vec<LiveEffect>) -> bool {
        // At most twice a second (probing ALSA every frame is slow).
        if self
            .last_rescan
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(500))
        {
            return false;
        }
        self.last_rescan = Some(Instant::now());
        let listed = MidiInputPort::list_info();
        let wanted = wanted_inputs(
            self.chosen_input.as_deref(),
            &listed,
            VIRTUAL_PORTS_SUPPORTED,
        );
        let wanted_labels: Vec<&str> = wanted.iter().map(|w| w.label()).collect();
        let mut i = 0;
        while i < self.inputs.len() {
            if wanted_labels.contains(&self.inputs[i].0.as_str()) {
                i += 1;
            } else {
                let (name, _) = self.inputs.remove(i);
                effects.extend(self.rig.source_removed(&name));
            }
        }
        for want in wanted {
            let name = want.label().to_string();
            if self.inputs.iter().any(|(n, _)| n == &name) {
                continue;
            }
            let opened = match want {
                WantedInput::Virtual => MidiInputPort::open(None, VIRTUAL_IN),
                WantedInput::Real(info) => MidiInputPort::open_index(info.index, VIRTUAL_IN),
            };
            match opened {
                Ok(port) => self.inputs.push((name, port)),
                Err(e) => self.report(format!("Entrada MIDI {name}: {e}")),
            }
        }
        true
    }

    fn rescan_led_outputs(&mut self) {
        let wanted: Vec<MidiPortInfo> = MidiOutputPort::list_info()
            .into_iter()
            .filter(|info| SourceRole::detect(&info.name).is_bcd())
            .collect();
        self.led_outputs
            .retain(|(n, _)| wanted.iter().any(|info| &info.label == n));
        for info in wanted {
            let name = info.label.clone();
            if self.led_outputs.iter().any(|(n, _)| n == &name) {
                continue;
            }
            match MidiOutputPort::open_index(info.index, VIRTUAL_OUT) {
                Ok(mut port) => {
                    let _ = port.send(&[0xB0, 99, 127]);
                    let _ = port.send(&[0xB0, 100, 127]);
                    self.led_outputs.push((name, port));
                    self.leds.reset();
                }
                Err(e) => self.report(format!("Saída MIDI {name}: {e}")),
            }
        }
    }

    /// Open the clock-master output: the chosen real port, or the virtual
    /// output where supported. On Windows with no choice it waits — never
    /// a third-party loopback demand. Retried on each rescan, so a chosen
    /// output that appears later opens without touching the settings.
    fn try_open_clock_output(&mut self) {
        if !self.send_clock || self.output.is_some() {
            return;
        }
        let opened = match &self.chosen_output {
            Some(wanted) => {
                let Some(info) = MidiOutputPort::list_info()
                    .into_iter()
                    .find(|info| &info.label == wanted)
                    .or_else(|| {
                        MidiOutputPort::list_info()
                            .into_iter()
                            .find(|info| &info.name == wanted)
                    })
                else {
                    return; // Absent for now: the rescan retries.
                };
                MidiOutputPort::open_index(info.index, VIRTUAL_OUT)
                    .map(|port| (port, Some(info.label)))
            }
            None if VIRTUAL_PORTS_SUPPORTED => {
                MidiOutputPort::open(None, VIRTUAL_OUT).map(|port| (port, None))
            }
            None => return,
        };
        match opened {
            Ok((port, label)) => {
                self.output = Some(port);
                self.output_label = label;
            }
            Err(e) => self.report(format!("Saída MIDI: {e}")),
        }
    }

    /// Drop a clock output whose port disappeared, then retry opening.
    fn rescan_clock_output(&mut self) {
        if let Some(label) = &self.output_label
            && !MidiOutputPort::list().contains(label)
        {
            self.output = None;
            self.output_label = None;
            self.master.reset();
        }
        self.try_open_clock_output();
    }

    pub fn configure(&mut self, s: &MidiSettings) {
        self.error = None;
        self.error_reported = false;
        self.chosen_input = s.input_port.clone();
        self.rig.instances[0].settings = s.live_settings();
        self.rig.learn = s.live_map();
        for (name, code) in &s.sources {
            if let Some(config) = SourceConfig::from_code(name, code) {
                self.rig.set_source_config(config);
            }
        }
        self.rig.set_clock_enabled(s.sync_to_clock);
        self.send_clock = s.send_clock;
        self.chosen_output = s.output_port.clone();
        if !s.send_clock {
            self.output = None;
            self.output_label = None;
            self.master.reset();
        } else if self.output.is_none() {
            self.try_open_clock_output();
        }
        self.input_offset_us = s.input_offset_us;
        self.output_delay_us = s.output_delay_us;
        self.profile_map = s
            .controller_json
            .as_deref()
            .and_then(|j| orb_controllers::ControllerMap::from_json(j).ok());
        // A changed profile map re-recognizes its port.
        self.devices.clear();
        self.recognizing.clear();
    }

    /// Capture raw messages for the controller window's guided
    /// test/generator (the window drains them).
    pub fn set_capture(&mut self, on: bool) {
        self.capture = on;
        if !on {
            self.captured.clear();
        }
    }

    pub fn take_captured(&mut self) -> Vec<[u8; 3]> {
        std::mem::take(&mut self.captured)
    }

    /// Apply a generated/imported map now (saved in the profile
    /// by the App), or clear it back to the library's.
    pub fn set_profile_map(&mut self, map: Option<orb_controllers::ControllerMap>) {
        self.profile_map = map;
        self.devices.clear();
        self.recognizing.clear();
    }

    /// The controller status line for the MIDI window.
    pub fn controller_status(&self) -> String {
        let ports: Vec<String> = self
            .active_inputs()
            .into_iter()
            .filter(|n| n != VIRTUAL_IN)
            .collect();
        crate::controllers::status_line(&self.devices, &self.recognizing, &ports)
    }

    /// Whether the rig's Learn owns this message on this source
    /// (an armed learn captures it; a bound channel+CC/note
    /// overrides the library map: Learn > map > Standard).
    fn learned(&self, source: &str, msg: orb_controllers::MidiMessage) -> bool {
        if self.rig.armed().is_some() || self.rig.armed_anchor.is_some() {
            return true;
        }
        let trigger = match msg {
            orb_controllers::MidiMessage::ControlChange {
                channel, number, ..
            } => LearnTrigger::Cc {
                channel: channel.saturating_sub(1),
                cc: number,
            },
            orb_controllers::MidiMessage::NoteOn {
                channel, number, ..
            }
            | orb_controllers::MidiMessage::NoteOff { channel, number } => LearnTrigger::Note {
                channel: channel.saturating_sub(1),
                note: number,
            },
            orb_controllers::MidiMessage::PitchBend { .. } => return false,
        };
        self.rig.learn.find(source, trigger).is_some()
    }

    /// One message through the source's library map, if it has
    /// one and claims it: the routed outputs as live effects.
    /// `None`: falls through to the rig.
    fn controller_feed(&mut self, source: &str, bytes: &[u8]) -> Option<Vec<LiveEffect>> {
        let at = self.devices.iter().position(|d| d.port == source)?;
        if let Some(msg) = orb_controllers::MidiMessage::parse(bytes)
            && self.learned(source, msg)
        {
            return None;
        }
        let outputs = self.devices[at].feed(bytes, |_| false)?;
        Some(self.routed_effects(outputs))
    }

    /// Routed outputs (per instance) as live effects; the
    /// standalone applies instance A's and declares the rest.
    fn routed_effects(
        &mut self,
        outputs: [Vec<orb_player::controllers::Routed>; 2],
    ) -> Vec<LiveEffect> {
        use orb_player::controllers::Routed;
        let mut effects = Vec::new();
        for routed in outputs.into_iter().next().unwrap_or_default() {
            match routed {
                Routed::Load(d) => self.pending_load = Some(d),
                Routed::Macro { index, .. } => effects.push(LiveEffect::Status(format!(
                    "Macro {} sem função (ainda não há macros)",
                    index + 1
                ))),
                Routed::TransposeLatch(on) => {
                    self.rig.instances[0].settings.transpose_latch = on;
                    effects.push(LiveEffect::SettingsChanged { instance: 0 });
                    effects.push(LiveEffect::Status(format!(
                        "Transpose latch {}",
                        if on { "ligado" } else { "desligado" }
                    )));
                }
                Routed::Focus(inst) => {
                    // The rig focus is the truth sync_software
                    // reads back; panel-only focus reverted the
                    // routing focus every frame.
                    let instrument = match inst {
                        orb_controllers::Instrument::Tb303_2 => {
                            orb_player::live::LiveInstrument::Tb303_2
                        }
                        orb_controllers::Instrument::Tr808 => {
                            orb_player::live::LiveInstrument::Tr808
                        }
                        orb_controllers::Instrument::Tr909 => {
                            orb_player::live::LiveInstrument::Tr909
                        }
                        orb_controllers::Instrument::Tr707 => {
                            orb_player::live::LiveInstrument::Tr707
                        }
                        _ => orb_player::live::LiveInstrument::Tb303_1,
                    };
                    self.rig.set_focus(0, instrument, &mut effects);
                }
                Routed::InstanceFocus(_) => {}
                other => {
                    if let Some(effect) = orb_player::controllers::to_live_effect(other, 0) {
                        effects.push(effect);
                    }
                }
            }
        }
        effects
    }

    /// Keep the recognized devices in step with the open real
    /// ports: a new port is looked up in the library (worker
    /// thread; the map downloads once and is cached), a removed
    /// port's device goes, the profile map wins on its port.
    fn sync_devices(&mut self) {
        let ports: Vec<String> = self
            .active_inputs()
            .into_iter()
            .filter(|n| n != VIRTUAL_IN)
            .collect();
        self.devices.retain(|d| ports.contains(&d.port));
        self.recognizing.retain(|r| ports.contains(&r.port));
        for port in &ports {
            if self.devices.iter().any(|d| &d.port == port)
                || self.recognizing.iter().any(|r| &r.port == port)
            {
                continue;
            }
            match &self.profile_map {
                Some(map) if crate::controllers::map_matches_port(map, port) => {
                    self.devices
                        .push(crate::controllers::ActiveDevice::from_map(
                            port.clone(),
                            map,
                        ));
                }
                _ => self
                    .recognizing
                    .push(crate::controllers::Recognizing::spawn(port.clone())),
            }
        }
        let mut i = 0;
        while i < self.recognizing.len() {
            match self.recognizing[i].poll() {
                Some(answer) => {
                    let rec = self.recognizing.remove(i);
                    if let Some(map) = answer {
                        self.devices
                            .push(crate::controllers::ActiveDevice::from_map(rec.port, &map));
                    }
                }
                None => i += 1,
            }
        }
    }

    /// Feed synthetic bytes from a named source (tests).
    pub fn feed(
        &mut self,
        source: &str,
        time_us: u64,
        bytes: &[u8],
        panel: &mut Panel,
        snap: &Snapshot,
    ) -> MidiTick {
        let ctx = self.context(panel, snap);
        let mut effects = Vec::new();
        self.capture_bytes(bytes);
        if !self.scanner_capture(source, time_us, bytes, &mut effects) {
            match self.controller_feed(source, bytes) {
                Some(routed) => effects.extend(routed),
                None => effects.extend(self.rig.feed(source, time_us, bytes, &ctx)),
            }
        }
        self.apply(effects, panel, snap)
    }

    /// Scanner intercept: the generator captures this device's controls
    /// instead of playing them (returns true); the map test reports what
    /// arrives and still plays.
    fn scanner_capture(
        &mut self,
        source: &str,
        time_us: u64,
        bytes: &[u8],
        effects: &mut Vec<LiveEffect>,
    ) -> bool {
        if let Some(generator) = &mut self.generator
            && generator.source == source
        {
            let mut msgs = Vec::new();
            self.generator_parser.feed(time_us, bytes, &mut msgs);
            for timed in msgs {
                if generator.capture(timed.event) {
                    effects.push(LiveEffect::Status(format!(
                        "Mapa: {} de {} controles capturados",
                        generator.captured.len(),
                        generator.steps.len()
                    )));
                }
            }
            return true;
        }
        if self.test_source.as_deref() == Some(source) {
            let mut msgs = Vec::new();
            self.test_parser.feed(time_us, bytes, &mut msgs);
            for timed in msgs {
                effects.push(LiveEffect::Status(format!(
                    "Teste do mapa · {source}: {:?}",
                    timed.event
                )));
            }
        }
        false
    }

    fn capture_bytes(&mut self, bytes: &[u8]) {
        if self.capture && bytes.len() >= 2 {
            let mut b = [0u8; 3];
            b[..bytes.len().min(3)].copy_from_slice(&bytes[..bytes.len().min(3)]);
            self.captured.push(b);
        }
    }

    fn context(&self, panel: &Panel, snap: &Snapshot) -> LiveContext {
        LiveContext {
            instances: vec![crate::studio::live_context(panel, *snap, 1.0)],
            master_gain: f32::from(snap.mixer.master) / 127.0,
            tempo: snap.tempo,
        }
    }

    fn apply(&mut self, effects: Vec<LiveEffect>, panel: &mut Panel, snap: &Snapshot) -> MidiTick {
        let mut tick = MidiTick {
            load: self.pending_load.take(),
            ..Default::default()
        };
        for effect in effects {
            match effect {
                LiveEffect::Gain { value, .. } | LiveEffect::MasterGain(value) => {
                    tick.commands
                        .push(Command::Master((value.clamp(0.0, 1.0) * 127.0) as u8));
                }
                LiveEffect::Tempo(tempo) => tick.commands.push(Command::Tempo(tempo)),
                LiveEffect::Shuffle { value, .. } => tick.commands.push(Command::Shuffle(value)),
                LiveEffect::ClockCommand(command) => tick.commands.push(command),
                LiveEffect::LearnChanged
                | LiveEffect::SettingsChanged { .. }
                | LiveEffect::Mode { .. } => {
                    tick.persist = true;
                }
                LiveEffect::Status(text) if !text.is_empty() => tick.status = Some(text),
                LiveEffect::FocusInstance(_) => {}
                other => {
                    if let Some(LiveEffect::Status(text)) = crate::studio::apply_live_effect(
                        panel,
                        other,
                        snap.playing,
                        &mut tick.commands,
                    ) && !text.is_empty()
                    {
                        tick.status = Some(text);
                    }
                }
            }
        }
        tick
    }

    /// One frame: rescan ports, drain every input through the rig, run
    /// the external clock, send the master clock and BCD LEDs.
    pub fn tick(&mut self, panel: &mut Panel, snap: &Snapshot) -> MidiTick {
        let now = self.start.elapsed().as_micros() as u64;
        let ctx = self.context(panel, snap);
        let mut effects = Vec::new();
        let rescanned = self.rescan_inputs(&mut effects);
        if rescanned {
            self.rescan_clock_output();
        }
        let mut packets: Vec<(String, u64, Vec<u8>)> = Vec::new();
        for (name, input) in &self.inputs {
            let mut drained = Vec::new();
            input.drain(&mut drained);
            for p in drained {
                packets.push((name.clone(), p.time, p.bytes.to_vec()));
            }
        }
        self.led = self.led.wrapping_add(packets.len() as u64);
        self.sync_devices();
        {
            let state = crate::controllers::SoftwareState {
                snap,
                studio_params: panel.sampler_params(),
                studio_level: (panel.stored_fader("mixer5.level", 800) * 127 / 1000).clamp(0, 127)
                    as u8,
                studio_pan: (panel.stored_knob("mixer5.pan", 500) * 127 / 1000).clamp(0, 127) as u8,
                gain: 1.0,
                focus: self.rig.instances[0].focus,
            };
            for device in &mut self.devices {
                device.sync_software([Some(crate::controllers::SoftwareState { ..state }), None]);
            }
        }
        for (name, time, bytes) in packets {
            let time = time.saturating_add_signed(self.input_offset_us);
            self.capture_bytes(&bytes);
            if self.scanner_capture(&name, time, &bytes, &mut effects) {
                continue;
            }
            match self.controller_feed(&name, &bytes) {
                Some(routed) => effects.extend(routed),
                None => effects.extend(self.rig.feed(&name, time, &bytes, &ctx)),
            }
        }
        effects.extend(self.rig.tick(now, &ctx));
        let dt_ms = self.last_tick.elapsed().as_secs_f32() * 1000.0;
        self.last_tick = Instant::now();
        let mut smoothed = Vec::new();
        for device in &mut self.devices {
            smoothed.push(device.tick(dt_ms));
        }
        for outputs in smoothed {
            effects.extend(self.routed_effects(outputs));
        }
        let tick = self.apply(effects, panel, snap);
        if self.send_clock
            && let Some(out) = &mut self.output
        {
            let bytes = self.master.tick(
                now.saturating_sub(self.output_delay_us),
                snap.tempo,
                snap.playing,
            );
            if !bytes.is_empty()
                && let Err(e) = out.send(&bytes)
            {
                self.report(format!("Saída MIDI: {e}"));
            }
        }
        if rescanned {
            self.rescan_led_outputs();
        }
        if !self.led_outputs.is_empty() {
            let inputs = LedInputs {
                playing_a: snap.playing,
                playing_b: snap.playing,
                synced_a: self.rig.clock_following(),
                synced_b: self.rig.clock_following(),
                learn_armed: self.rig.armed().is_some() || self.rig.armed_anchor.is_some(),
                recording: snap.recording,
                song_mode: snap.song_mode,
                channel_muted: [
                    snap.mixer.channels[0].enabled == 0,
                    snap.mixer.channels[1].enabled == 0,
                    snap.mixer.channels[2].enabled == 0,
                    snap.mixer.channels[3].enabled == 0,
                    !panel.sampler_enabled,
                ],
                pcf_on: snap.mixer.pcf_id != 0,
                focus: self.rig.instances[0].focus,
                focus_instance: 0,
                jog_coarse_a: self.rig.jog_coarse[0],
                jog_coarse_b: self.rig.jog_coarse[1],
                omni_focus: self.rig.instances[0].settings.omni_focus,
                ..Default::default()
            };
            let diffs = self.leds.flush(&compute_leds(&inputs), now / 1000, false);
            let mut led_error = None;
            for (name, out) in &mut self.led_outputs {
                for (cc, value) in &diffs {
                    if let Err(e) = out.send(&[0xB0, *cc, *value]) {
                        led_error = Some(format!("MIDI output {name}: {e}"));
                        break;
                    }
                }
            }
            if let Some(e) = led_error {
                self.report(e);
            }
        }
        tick
    }

    pub fn source_config(&mut self, name: &str) -> SourceConfig {
        self.rig.source_config(name)
    }

    pub fn set_source(&mut self, config: SourceConfig) {
        self.rig.set_source_config(config);
    }

    pub fn focus(&self) -> LiveInstrument {
        self.rig.instances[0].focus
    }

    pub fn set_focus(&mut self, instrument: LiveInstrument) {
        let mut sink = Vec::new();
        self.rig.set_focus(0, instrument, &mut sink);
    }

    pub fn destination_options() -> [Destination; 3] {
        [
            Destination::Focus,
            Destination::Instance(0),
            Destination::Channels,
        ]
    }
}

impl crate::app::App {
    /// Apply new MIDI settings: store, reconfigure the runtime, save. The
    /// runtime owns Learn/live state, so the settings take those from it
    /// first (a settings change never clobbers a fresh bind).
    pub fn set_midi_settings(&mut self, midi: crate::settings::MidiSettings) {
        let mut midi = midi;
        if let Some(m) = self.midi.as_mut() {
            midi.set_live_map(&m.rig.learn.clone());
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

    /// Persist the runtime's Learn/live/source state into the settings.
    pub fn persist_midi_runtime(&mut self) {
        let Some(m) = self.midi.as_mut() else {
            return;
        };
        let mut s = self.settings.midi.clone();
        s.set_live_map(&m.rig.learn.clone());
        s.set_live_settings(m.rig.instances[0].settings);
        for name in m.active_inputs() {
            let config = m.source_config(&name);
            s.sources.insert(name, config.code());
        }
        self.settings.set_midi(s);
        let _ = self.settings.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_keyboard_transposes_and_hits_over_the_pattern() {
        let mut rt = MidiRuntime::new();
        let mut panel = Panel::new();
        let snap = Snapshot {
            playing: true,
            ..Default::default()
        };
        rt.set_source(SourceConfig {
            id: "keys".into(),
            role: SourceRole::Keyboard,
            destination: Destination::Focus,
        });
        let tick = rt.feed("keys", 0, &[0x90, 18, 100], &mut panel, &snap);
        assert!(
            !tick
                .commands
                .iter()
                .any(|c| matches!(c, Command::Play | Command::Stop)),
        );
        let tick = rt.feed("keys", 0, &[0x90, 48, 100], &mut panel, &snap);
        assert!(
            tick.commands
                .iter()
                .any(|c| matches!(c, Command::LiveControl { .. })),
        );
        rt.set_focus(LiveInstrument::Tr808);
        let tick = rt.feed("keys", 0, &[0x90, 36, 112], &mut panel, &snap);
        assert!(
            tick.commands
                .iter()
                .any(|c| matches!(c, Command::LiveHit { .. })),
        );
        rt.set_focus(LiveInstrument::Tr707);
        let tick = rt.feed("keys", 0, &[0x90, 36, 112], &mut panel, &snap);
        assert!(
            tick.commands
                .iter()
                .any(|c| matches!(c, Command::StudioAudition { lane: 0, .. })),
        );
    }

    #[test]
    fn library_map_claims_and_learn_overrides_by_channel_cc_and_note() {
        use orb_player::live::{LearnBinding, LearnKind, LearnTarget};
        let map = orb_controllers::ControllerMap::from_json(
            r#"{
            "format": "reborn-controller-map", "version": 1,
            "id": "test-pad", "name": "Test Pad", "manufacturer": "Test",
            "model": "Pad", "kind": "controller",
            "match": {"port_patterns": ["test pad"]},
            "source": {"name": "test", "url": "https://example.invalid",
                       "license": "GPL-3.0-only", "credit": "test",
                       "confidence": "unverified"},
            "controls": [
                {"id": "cutoff", "label": "CUTOFF", "type": "knob",
                 "midi": {"type": "cc", "channel": 1, "number": 74},
                 "takeover": true,
                 "target": {"function": "instrument.param", "instance": "a",
                            "instrument": "303-1", "param": "cutoff"}},
                {"id": "pattern2", "label": "PATTERN 2", "type": "button",
                 "midi": {"type": "note", "channel": 1, "number": 36},
                 "behavior": "momentary",
                 "target": {"function": "pattern.select", "instance": "a",
                            "instrument": "303-1", "index": 1}}
            ]
        }"#,
        )
        .unwrap();
        let mut rt = MidiRuntime::new();
        rt.devices.push(crate::controllers::ActiveDevice::from_map(
            "Test Pad".into(),
            &map,
        ));
        let mut panel = Panel::new();
        let snap = Snapshot::default();
        // The map claims the pattern pad.
        let tick = rt.feed("Test Pad", 0, &[0x90, 36, 127], &mut panel, &snap);
        assert!(
            tick.commands.iter().any(|c| matches!(
                c,
                Command::DeviceParam {
                    ctrl: 1,
                    value: 1,
                    ..
                }
            )),
            "pattern select through the map: {:?}",
            tick.commands
        );
        // A Learn binding on that channel+note overrides the map:
        // the pad no longer selects the pattern.
        rt.rig.learn.bind(LearnBinding {
            source: "Test Pad".into(),
            trigger: LearnTrigger::Note {
                channel: 0,
                note: 36,
            },
            kind: LearnKind::Button,
            target: LearnTarget::PlayToggle { instance: 0 },
        });
        let tick = rt.feed("Test Pad", 0, &[0x90, 36, 127], &mut panel, &snap);
        assert!(
            !tick
                .commands
                .iter()
                .any(|c| matches!(c, Command::DeviceParam { ctrl: 1, .. })),
            "Learn note override beats the map"
        );
        // Same for channel+CC: learned cutoff CC falls through
        // to the rig instead of the map's smoother.
        rt.rig.learn.bind(LearnBinding {
            source: "Test Pad".into(),
            trigger: LearnTrigger::Cc { channel: 0, cc: 74 },
            kind: LearnKind::Knob,
            target: LearnTarget::MasterGain,
        });
        assert!(rt.learned(
            "Test Pad",
            orb_controllers::MidiMessage::ControlChange {
                channel: 1,
                number: 74,
                value: 10
            }
        ));
        assert!(!rt.learned(
            "Test Pad",
            orb_controllers::MidiMessage::ControlChange {
                channel: 2,
                number: 74,
                value: 10
            }
        ));
    }
    fn info(index: usize, name: &str, label: &str) -> MidiPortInfo {
        MidiPortInfo {
            index,
            name: name.to_string(),
            label: label.to_string(),
        }
    }

    #[test]
    fn windows_missing_chosen_port_opens_real_controller_not_virtual() {
        let listed = vec![info(0, "BCD3000", "BCD3000")];
        let wanted = wanted_inputs(Some("Nome salvo no Mac"), &listed, false);
        assert_eq!(wanted.len(), 1);
        assert_eq!(wanted[0].label(), "BCD3000");
    }

    #[test]
    fn windows_without_ports_waits_instead_of_demanding_third_party_midi() {
        assert!(wanted_inputs(None, &[], false).is_empty());
        assert!(wanted_inputs(Some("BCD3000"), &[], false).is_empty());
        let wanted = wanted_inputs(None, &[], true);
        assert_eq!(wanted[0].label(), VIRTUAL_IN);
    }

    #[test]
    fn duplicate_named_ports_all_open() {
        let listed = vec![
            info(0, "USB Audio Device", "USB Audio Device"),
            info(1, "USB Audio Device", "USB Audio Device (2)"),
        ];
        assert_eq!(wanted_inputs(None, &listed, false).len(), 2);
        // "Only this one" isolates even the first duplicate (its label is
        // the raw name); a legacy raw name opens the first occurrence only.
        assert_eq!(
            wanted_inputs(Some("USB Audio Device"), &listed, false).len(),
            1
        );
        let one = wanted_inputs(Some("USB Audio Device (2)"), &listed, false);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].label(), "USB Audio Device (2)");
    }
}
