//! MIDI ports and persistence for the Live PA.
//!
//! Input is source-aware: every port keeps its name, its own parser (in
//! the shared `LiveRig`) and its persisted role/destination, so a
//! keyboard can never trigger the BCD map and two ports' running status
//! never interleave. Output LEDs go only to BCD ports — never broadcast
//! to keyboards. The Learn/settings file is versioned JSON, parsed entry
//! by entry: one invalid binding is skipped, the rest survive, and a
//! removal saved to disk stays removed. The pre-correction `learn.json`
//! (anchors + CC list, no source/instance) migrates tolerantly.

use std::path::Path;

use orb_player::live::{
    LearnAnchor, LearnBinding, LearnKind, LearnMap, LearnTarget, LearnTrigger, LiveInstrument,
    LiveSettings, SourceConfig,
};
use serde_json::{Value, json};

/// Everything the Live PA persists between runs.
#[derive(Clone, Debug)]
pub struct LiveConfig {
    pub learn: LearnMap,
    pub settings: [LiveSettings; 2],
    pub sources: Vec<SourceConfig>,
    pub master: usize,
    pub focus: usize,
    pub clock_enabled: bool,
    /// Desk texture name (finish axis, no houndstooth) and the one
    /// Master Rack preset on the sum (0 off, 1..=7 factory).
    pub desk: String,
    pub rack_preset: u8,
}

impl Default for LiveConfig {
    fn default() -> Self {
        Self {
            learn: LearnMap::default(),
            settings: [LiveSettings::default(), LiveSettings::default()],
            sources: Vec::new(),
            master: 0,
            focus: 0,
            clock_enabled: true,
            desk: "fine".to_string(),
            rack_preset: 0,
        }
    }
}

impl LiveConfig {
    /// Load from `path`; a missing/unreadable file is the default, a
    /// partly invalid file keeps every entry that parses.
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&text).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        if v.get("version").and_then(Value::as_u64) == Some(2) {
            Some(Self::parse_v2(&v))
        } else {
            Some(Self::parse_legacy(&v))
        }
    }

    fn parse_v2(v: &Value) -> Self {
        let mut cfg = Self::default();
        if let Some(bindings) = v.get("bindings").and_then(Value::as_array) {
            for b in bindings {
                let parsed = (|| {
                    Some(LearnBinding {
                        source: b.get("source")?.as_str()?.to_string(),
                        trigger: LearnTrigger::from_code(b.get("trigger")?.as_str()?)?,
                        kind: LearnKind::from_code(b.get("kind")?.as_str()?)?,
                        target: LearnTarget::from_code(b.get("target")?.as_str()?)?,
                    })
                })();
                if let Some(binding) = parsed {
                    cfg.learn.bind(binding);
                }
            }
        }
        if let Some(anchors) = v.get("anchors").and_then(Value::as_array) {
            for a in anchors {
                let parsed = (|| {
                    Some(LearnAnchor {
                        instance: a.get("instance")?.as_u64()? as u8,
                        instrument: LiveInstrument::from_index(
                            a.get("instrument")?.as_u64()? as usize
                        )?,
                        base_note: a.get("base_note")?.as_u64()? as u8,
                    })
                })();
                if let Some(anchor) = parsed {
                    cfg.learn.anchors.push(anchor);
                }
            }
        }
        if let Some(settings) = v.get("settings").and_then(Value::as_array) {
            for (i, s) in settings.iter().take(2).enumerate() {
                if let Some(parsed) = s.as_str().and_then(LiveSettings::from_code) {
                    cfg.settings[i] = parsed;
                }
            }
        }
        if let Some(sources) = v.get("sources").and_then(Value::as_array) {
            for s in sources {
                let parsed =
                    (|| SourceConfig::from_code(s.get("id")?.as_str()?, s.get("code")?.as_str()?))(
                    );
                if let Some(source) = parsed {
                    cfg.sources.push(source);
                }
            }
        }
        cfg.master = v.get("master").and_then(Value::as_u64).unwrap_or(0).min(1) as usize;
        cfg.focus = v.get("focus").and_then(Value::as_u64).unwrap_or(0).min(1) as usize;
        cfg.clock_enabled = v.get("clock").and_then(Value::as_bool).unwrap_or(true);
        cfg.desk = v
            .get("desk")
            .and_then(Value::as_str)
            .unwrap_or("fine")
            .to_string();
        cfg.rack_preset = v
            .get("rack_preset")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(7) as u8;
        cfg
    }

    /// The old file: `{anchors:[..5], cc:[{cc,kind,device,ctrl,dj}]}`.
    /// Bindings had no source/channel/instance: they migrate as wildcard
    /// source, channel 1, instance A (device knobs/buttons) or their
    /// named instance (transport). DJ-only targets (cue/EQ/playlist/
    /// jog/load) drop; Play/Gain/Master/Pitch keep their performance
    /// meaning. Anchors applied to the focused instance, so they land
    /// on both.
    fn parse_legacy(v: &Value) -> Self {
        let mut cfg = Self::default();
        if let Some(anchors) = v.get("anchors").and_then(Value::as_array) {
            for (i, a) in anchors.iter().enumerate().take(5) {
                if let (Some(note), Some(instrument)) = (a.as_u64(), LiveInstrument::from_index(i))
                {
                    for instance in [0u8, 1] {
                        cfg.learn.anchors.push(LearnAnchor {
                            instance,
                            instrument,
                            base_note: note as u8,
                        });
                    }
                }
            }
        }
        if let Some(ccs) = v.get("cc").and_then(Value::as_array) {
            for b in ccs {
                let Some(cc) = b.get("cc").and_then(Value::as_u64) else {
                    continue;
                };
                let kind = b.get("kind").and_then(Value::as_u64).unwrap_or(0);
                let target = match kind {
                    0 | 1 => {
                        let device = b.get("device").and_then(Value::as_u64).unwrap_or(0);
                        let ctrl = b.get("ctrl").and_then(Value::as_u64).unwrap_or(0);
                        orb_engine::song::Device::from_id(device as u8).map(|device| {
                            LearnTarget::DeviceParam {
                                instance: 0,
                                device,
                                ctrl: ctrl as u8,
                            }
                        })
                    }
                    2 => legacy_dj_target(b.get("dj").and_then(Value::as_str).unwrap_or("")),
                    _ => None,
                };
                if let Some(target) = target {
                    cfg.learn.bind(LearnBinding {
                        source: "*".to_string(),
                        trigger: LearnTrigger::Cc {
                            channel: 0,
                            cc: cc as u8,
                        },
                        kind: if kind == 1 {
                            LearnKind::Button
                        } else {
                            LearnKind::Knob
                        },
                        target,
                    });
                }
            }
        }
        cfg
    }

    pub fn to_json(&self) -> String {
        let v = json!({
            "version": 2,
            "bindings": self.learn.bindings.iter().map(|b| json!({
                "source": b.source,
                "trigger": b.trigger.code(),
                "kind": b.kind.code(),
                "target": b.target.code(),
            })).collect::<Vec<_>>(),
            "anchors": self.learn.anchors.iter().map(|a| json!({
                "instance": a.instance,
                "instrument": a.instrument.index(),
                "base_note": a.base_note,
            })).collect::<Vec<_>>(),
            "settings": [self.settings[0].code(), self.settings[1].code()],
            "sources": self.sources.iter().map(|s| json!({
                "id": s.id,
                "code": s.code(),
            })).collect::<Vec<_>>(),
            "master": self.master,
            "focus": self.focus,
            "clock": self.clock_enabled,
            "desk": self.desk,
            "rack_preset": self.rack_preset,
        });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("learn: {e}"))?;
        }
        std::fs::write(path, self.to_json()).map_err(|e| format!("learn: {e}"))
    }
}

fn legacy_dj_target(code: &str) -> Option<LearnTarget> {
    let instance = |s: &str| match s {
        "A" => Some(0u8),
        "B" => Some(1u8),
        _ => None,
    };
    match code {
        "Master" | "Xfade" => Some(LearnTarget::MasterGain),
        _ => {
            let (name, side) = code.split_once(':')?;
            let instance = instance(side)?;
            match name {
                "Play" => Some(LearnTarget::PlayToggle { instance }),
                "Gain" => Some(LearnTarget::InstanceGain { instance }),
                "Pitch" => Some(LearnTarget::MasterTempo),
                _ => None,
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use io::{MidiEvent, MidiIo};

#[cfg(not(target_arch = "wasm32"))]
mod io {
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::Instant;

    use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
    use orb_player::live::{BcdLeds, SourceRole};
    use orb_player::midi_io::unique_port_labels;

    /// One raw message with its source port name and time.
    pub struct MidiEvent {
        pub source: String,
        pub time_us: u64,
        pub bytes: Vec<u8>,
    }

    /// All MIDI ports, rescanned every poll: hot-plugged keyboards play
    /// at once, unplugged sources are reported so the rig releases what
    /// they held.
    pub struct MidiIo {
        inputs: Vec<(String, MidiInputConnection<()>)>,
        outputs: Vec<(String, MidiOutputConnection)>,
        tx: Sender<MidiEvent>,
        rx: Receiver<MidiEvent>,
        leds: BcdLeds,
        started: Instant,
        last_rescan: Option<Instant>,
        error_reported: bool,
        pub error: Option<String>,
    }

    impl Default for MidiIo {
        fn default() -> Self {
            Self::new()
        }
    }

    impl MidiIo {
        pub fn new() -> Self {
            let (tx, rx) = channel();
            Self {
                inputs: Vec::new(),
                outputs: Vec::new(),
                tx,
                rx,
                leds: BcdLeds::default(),
                started: Instant::now(),
                last_rescan: None,
                error_reported: false,
                error: None,
            }
        }

        pub fn now_us(&self) -> u64 {
            self.started.elapsed().as_micros() as u64
        }

        pub fn input_names(&self) -> Vec<String> {
            self.inputs.iter().map(|(n, _)| n.clone()).collect()
        }

        /// Rescan ports and drain messages. Returns (events, removed
        /// source names).
        pub fn poll(&mut self) -> (Vec<MidiEvent>, Vec<String>) {
            // Rescan at most twice a second: probing ALSA every frame
            // is slow (and spams where there is no /dev/snd).
            let due = self
                .last_rescan
                .is_none_or(|t| t.elapsed() >= std::time::Duration::from_millis(500));
            let removed = if due {
                self.last_rescan = Some(Instant::now());
                self.rescan()
            } else {
                Vec::new()
            };
            let events = self.rx.try_iter().collect();
            (events, removed)
        }

        fn rescan(&mut self) -> Vec<String> {
            let mut removed = Vec::new();
            // inputs
            match MidiInput::new("Live PA in") {
                Ok(probe) => {
                    let ports: Vec<_> = probe
                        .ports()
                        .into_iter()
                        .filter_map(|p| probe.port_name(&p).ok().map(|name| (p, name)))
                        .collect();
                    // Windows gives several ports of one controller the
                    // same name: unique labels keep every port open
                    // instead of reopening only the first by name.
                    let raw: Vec<String> = ports.iter().map(|(_, name)| name.clone()).collect();
                    let names = unique_port_labels(&raw);
                    self.inputs.retain(|(name, _)| {
                        let keep = names.contains(name);
                        if !keep {
                            removed.push(name.clone());
                        }
                        keep
                    });
                    for ((port, _raw), name) in ports.iter().zip(&names) {
                        let name = name.clone();
                        if self.inputs.iter().any(|(n, _)| *n == name) {
                            continue;
                        }
                        let Ok(input) = MidiInput::new("Live PA in") else {
                            continue;
                        };
                        let tx = self.tx.clone();
                        let started = self.started;
                        let source = name.clone();
                        match input.connect(
                            port,
                            "live-pa",
                            move |_stamp, bytes, _| {
                                let _ = tx.send(MidiEvent {
                                    source: source.clone(),
                                    time_us: started.elapsed().as_micros() as u64,
                                    bytes: bytes.to_vec(),
                                });
                            },
                            (),
                        ) {
                            Ok(conn) => self.inputs.push((name, conn)),
                            Err(e) => self.error = Some(format!("MIDI {name}: {e}")),
                        }
                    }
                }
                Err(e) => {
                    if !self.error_reported {
                        self.error_reported = true;
                        self.error = Some(format!("MIDI indisponível nesta máquina: {e}"));
                    }
                }
            }
            // outputs (BCD LEDs only)
            if let Ok(probe) = MidiOutput::new("Live PA out") {
                let ports: Vec<_> = probe
                    .ports()
                    .into_iter()
                    .filter_map(|p| probe.port_name(&p).ok().map(|name| (p, name)))
                    .collect();
                let raw: Vec<String> = ports.iter().map(|(_, name)| name.clone()).collect();
                let names = unique_port_labels(&raw);
                self.outputs.retain(|(name, _)| names.contains(name));
                for ((port, raw_name), name) in ports.iter().zip(&names) {
                    let name = name.clone();
                    if self.outputs.iter().any(|(n, _)| *n == name) {
                        continue;
                    }
                    let Ok(output) = MidiOutput::new("Live PA out") else {
                        continue;
                    };
                    match output.connect(port, "live-pa") {
                        Ok(mut conn) => {
                            if SourceRole::detect(raw_name).is_bcd() {
                                // BCD connect: jog accel on, data request
                                let _ = conn.send(&[0xB0, 99, 127]);
                                let _ = conn.send(&[0xB0, 100, 127]);
                                self.leds.reset();
                            }
                            self.outputs.push((name, conn));
                        }
                        Err(e) => self.error = Some(format!("MIDI {name}: {e}")),
                    }
                }
            }
            removed
        }

        /// Push the BCD LED state to BCD outputs only (detected by name
        /// or configured with a BCD role under the same name).
        pub fn send_leds(&mut self, leds: &[bool; 26], bcd_names: &[String]) {
            let now_ms = self.started.elapsed().as_millis() as u64;
            let changes = self.leds.flush(leds, now_ms, false);
            if changes.is_empty() {
                return;
            }
            for (name, conn) in &mut self.outputs {
                if SourceRole::detect(name).is_bcd() || bcd_names.contains(name) {
                    for (cc, value) in &changes {
                        let _ = conn.send(&[0xB0, *cc, *value]);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::live::{Destination, LiveMode, SourceRole};

    fn sample() -> LiveConfig {
        let mut cfg = LiveConfig::default();
        cfg.learn.bind(LearnBinding {
            source: "Teclado USB".into(),
            trigger: LearnTrigger::Cc { channel: 0, cc: 21 },
            kind: LearnKind::Knob,
            target: LearnTarget::InstanceGain { instance: 1 },
        });
        cfg.learn.bind(LearnBinding {
            source: "Pad".into(),
            trigger: LearnTrigger::Note {
                channel: 9,
                note: 36,
            },
            kind: LearnKind::Button,
            target: LearnTarget::PlayToggle { instance: 0 },
        });
        cfg.learn.anchors.push(LearnAnchor {
            instance: 1,
            instrument: LiveInstrument::Tr909,
            base_note: 36,
        });
        cfg.settings[1].mode = LiveMode::Latch;
        cfg.sources.push(SourceConfig {
            id: "Teclado USB".into(),
            role: SourceRole::Keyboard,
            destination: Destination::Instance(1),
        });
        cfg.master = 1;
        cfg
    }

    #[test]
    fn config_round_trips() {
        let cfg = sample();
        let back = LiveConfig::parse(&cfg.to_json()).expect("parses");
        assert_eq!(back.learn, cfg.learn);
        assert_eq!(back.settings, cfg.settings);
        assert_eq!(back.sources, cfg.sources);
        assert_eq!(back.master, 1);
    }

    #[test]
    fn removal_persists_and_never_resurrects() {
        let dir = std::env::temp_dir().join(format!("live-pa-learn-{}", std::process::id()));
        let path = dir.join("learn.json");
        let mut cfg = sample();
        cfg.save(&path).expect("save");
        cfg.learn.remove(0);
        cfg.save(&path).expect("save after remove");
        let back = LiveConfig::load(&path);
        assert_eq!(back.learn.bindings.len(), 1);
        assert_eq!(back.learn.bindings[0].source, "Pad");
        cfg.learn.clear();
        cfg.save(&path).expect("save after clear");
        assert!(LiveConfig::load(&path).learn.bindings.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_invalid_entry_does_not_drop_the_map() {
        let text = r#"{"version":2,"bindings":[
            {"source":"X","trigger":"cc:0:21","kind":"knob","target":"gain:1"},
            {"source":"X","trigger":"lixo","kind":"knob","target":"gain:1"},
            {"source":"Y","trigger":"note:0:36","kind":"button","target":"play:0"}
        ]}"#;
        let cfg = LiveConfig::parse(text).expect("parses");
        assert_eq!(cfg.learn.bindings.len(), 2);
    }

    #[test]
    fn legacy_file_migrates() {
        let text = r#"{"anchors":[36,null,null,null,null],"cc":[
            {"cc":21,"kind":0,"device":1,"ctrl":3,"dj":null},
            {"cc":22,"kind":2,"device":0,"ctrl":0,"dj":"Play:B"},
            {"cc":23,"kind":2,"device":0,"ctrl":0,"dj":"EqLow:A"},
            {"cc":24,"kind":2,"device":0,"ctrl":0,"dj":"Master"}
        ]}"#;
        let cfg = LiveConfig::parse(text).expect("parses");
        assert_eq!(cfg.learn.anchors.len(), 2, "anchor lands on both");
        assert_eq!(cfg.learn.bindings.len(), 3, "EQ binding drops");
        assert_eq!(cfg.learn.bindings[0].source, "*");
        assert_eq!(
            cfg.learn.bindings[1].target,
            LearnTarget::PlayToggle { instance: 1 }
        );
    }
}
