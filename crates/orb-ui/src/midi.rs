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
    BcdLeds, Destination, LedInputs, LiveContext, LiveEffect, LiveInstrument, LiveRig,
    SourceConfig, SourceRole, compute_leds,
};
use orb_player::midi::ClockMaster;
use orb_player::midi_io::{MidiInputPort, MidiOutputPort};
use orb_player::{Command, Snapshot};

use crate::model::Panel;
use crate::settings::MidiSettings;

pub const VIRTUAL_IN: &str = "Reborn 338 Virtual In";
pub const VIRTUAL_OUT: &str = "Reborn 338 Virtual Out";

/// What one runtime tick produced for the App.
#[derive(Default)]
pub struct MidiTick {
    pub commands: Vec<Command>,
    pub status: Option<String>,
    /// Learn or live settings changed: persist the settings file.
    pub persist: bool,
}

pub struct MidiRuntime {
    inputs: Vec<(String, MidiInputPort)>,
    chosen_input: Option<String>,
    output: Option<MidiOutputPort>,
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
}

impl Default for MidiRuntime {
    fn default() -> Self {
        Self {
            inputs: Vec::new(),
            chosen_input: None,
            output: None,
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
        let listed = MidiInputPort::list();
        let wanted: Vec<String> = match &self.chosen_input {
            Some(name) if listed.contains(name) => vec![name.clone()],
            Some(_) => vec![VIRTUAL_IN.to_string()],
            None if listed.is_empty() => vec![VIRTUAL_IN.to_string()],
            None => listed,
        };
        let mut i = 0;
        while i < self.inputs.len() {
            if wanted.contains(&self.inputs[i].0) {
                i += 1;
            } else {
                let (name, _) = self.inputs.remove(i);
                effects.extend(self.rig.source_removed(&name));
            }
        }
        for name in wanted {
            if self.inputs.iter().any(|(n, _)| n == &name) {
                continue;
            }
            let opened = if name == VIRTUAL_IN {
                MidiInputPort::open(None, VIRTUAL_IN)
            } else {
                MidiInputPort::open(Some(&name), VIRTUAL_IN)
            };
            match opened {
                Ok(port) => self.inputs.push((name, port)),
                Err(e) => self.report(format!("Entrada MIDI {name}: {e}")),
            }
        }
        true
    }

    fn rescan_led_outputs(&mut self) {
        let listed = MidiOutputPort::list();
        let wanted: Vec<String> = listed
            .into_iter()
            .filter(|n| SourceRole::detect(n).is_bcd())
            .collect();
        self.led_outputs.retain(|(n, _)| wanted.contains(n));
        for name in wanted {
            if self.led_outputs.iter().any(|(n, _)| n == &name) {
                continue;
            }
            match MidiOutputPort::open(Some(&name), VIRTUAL_OUT) {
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
        match (s.send_clock, self.output.is_some()) {
            (true, false) => match MidiOutputPort::open(s.output_port.as_deref(), VIRTUAL_OUT) {
                Ok(p) => self.output = Some(p),
                Err(e) => self.report(format!("Saída MIDI: {e}")),
            },
            (false, true) => {
                self.output = None;
                self.master.reset();
            }
            _ => {}
        }
        self.input_offset_us = s.input_offset_us;
        self.output_delay_us = s.output_delay_us;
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
        if !self.scanner_capture(source, time_us, bytes, &mut effects) {
            effects.extend(self.rig.feed(source, time_us, bytes, &ctx));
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

    fn context(&self, panel: &Panel, snap: &Snapshot) -> LiveContext {
        LiveContext {
            instances: vec![crate::studio::live_context(panel, *snap, 1.0)],
            master_gain: f32::from(snap.mixer.master) / 127.0,
            tempo: snap.tempo,
        }
    }

    fn apply(&mut self, effects: Vec<LiveEffect>, panel: &mut Panel, snap: &Snapshot) -> MidiTick {
        let mut tick = MidiTick::default();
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
        let mut packets: Vec<(String, u64, Vec<u8>)> = Vec::new();
        for (name, input) in &self.inputs {
            let mut drained = Vec::new();
            input.drain(&mut drained);
            for p in drained {
                packets.push((name.clone(), p.time, p.bytes.to_vec()));
            }
        }
        self.led = self.led.wrapping_add(packets.len() as u64);
        for (name, time, bytes) in packets {
            let time = time.saturating_add_signed(self.input_offset_us);
            if self.scanner_capture(&name, time, &bytes, &mut effects) {
                continue;
            }
            effects.extend(self.rig.feed(&name, time, &bytes, &ctx));
        }
        effects.extend(self.rig.tick(now, &ctx));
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
}
