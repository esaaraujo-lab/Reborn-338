//! Scanner, guided map test and the automatic map generator
//! (Elton, 11/12 23:37): scan the connected MIDI devices, identify
//! each against the library index, test a found map control by
//! control, and — for an unknown device or a map with a problem —
//! generate a new map by moving each control when asked. The
//! generated map is the same `reborn-controller-map` v1 format,
//! passes the same validation, and is saved in the instance/profile
//! and exportable as a file to import anywhere (standalone, Live
//! PA, plugin). Nothing is sent anywhere: offering the map to the
//! public library is the user's move, with the exported file.

use crate::{
    Behavior, Confidence, Control, ControlType, ControllerMap, DeviceKind, Index, Instance,
    Instrument, Match, MidiBinding, MidiMessage, Source, Target, identify,
};

fn binding_of(c: &Control) -> Option<(u8, u8)> {
    match c.midi {
        MidiBinding::Cc { channel, number } | MidiBinding::Note { channel, number } => {
            Some((channel, number))
        }
        _ => None,
    }
}

/// A message's physical identity: (is_cc, channel, number). A CC
/// and a note with the same number are different controls.
fn message_binding(msg: MidiMessage) -> Option<(bool, u8, u8)> {
    match msg {
        MidiMessage::ControlChange {
            channel, number, ..
        } => Some((true, channel, number)),
        MidiMessage::NoteOn {
            channel,
            number,
            velocity,
        } if velocity > 0 => Some((false, channel, number)),
        _ => None,
    }
}

fn control_binding(c: &Control) -> Option<(bool, u8, u8)> {
    match c.midi {
        MidiBinding::Cc { channel, number } => Some((true, channel, number)),
        MidiBinding::Note { channel, number } => Some((false, channel, number)),
        _ => None,
    }
}

/// One scanned device: the port name and what the library knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scanned {
    pub port: String,
    /// The library map id, when the device is known.
    pub map_id: Option<String>,
    pub map_name: Option<String>,
}

/// Identify every connected port against the index. A port with no
/// match is unknown: generic playing + Learn, and the generator
/// can build its map.
pub fn scan(ports: &[String], index: &Index) -> Vec<Scanned> {
    ports
        .iter()
        .map(|port| {
            let found = identify(index, port);
            Scanned {
                port: port.clone(),
                map_id: found.map(|e| e.id.clone()),
                map_name: found.map(|e| e.name.clone()),
            }
        })
        .collect()
}

/// The guided test of a found map: ask for one bound control at a
/// time, the user moves it, and the answer says whether the right
/// control responded. A failure is the door to the generator.
pub struct MapTest {
    controls: Vec<Control>,
    at: usize,
    pub passed: Vec<String>,
    pub failed: Vec<String>,
    /// Bindings already answered: an absolute knob sweeps dozens
    /// of CCs, and the tail of that stream must not fail the
    /// next controls asked for.
    answered: Vec<(bool, u8, u8)>,
}

impl MapTest {
    /// Test up to `limit` bound controls (the first ones; a quick
    /// check, not the whole surface).
    pub fn new(map: &ControllerMap, limit: usize) -> Self {
        Self {
            controls: map
                .controls
                .iter()
                .filter(|c| c.target.is_some() && c.modifier.is_none())
                .take(limit)
                .cloned()
                .collect(),
            at: 0,
            passed: Vec::new(),
            failed: Vec::new(),
            answered: Vec::new(),
        }
    }

    /// The control to move now (`None`: the test is done).
    pub fn current(&self) -> Option<&Control> {
        self.controls.get(self.at)
    }

    pub fn done(&self) -> bool {
        self.at >= self.controls.len()
    }

    /// Feed a message: `Some(true)` the asked control responded,
    /// `Some(false)` another control answered (the map is wrong
    /// for this unit — the generator fixes it), `None` nothing
    /// recognizable yet.
    pub fn feed(&mut self, msg: MidiMessage) -> Option<bool> {
        let want = self.current()?.clone();
        let binding = message_binding(msg)?;
        // The tail of a sweep (or a button still held/repeated):
        // a control that already answered says nothing about the
        // one now being asked for.
        if self.answered.contains(&binding) {
            return None;
        }
        let ok = control_binding(&want) == Some(binding);
        self.answered.push(binding);
        if let Some(want_binding) = control_binding(&want) {
            self.answered.push(want_binding);
        }
        if ok {
            self.passed.push(want.id.clone());
        } else {
            self.failed.push(want.id.clone());
        }
        self.at += 1;
        Some(ok)
    }

    /// The user says this control does not respond / is wrong.
    pub fn fail_current(&mut self) {
        if let Some(c) = self.current().cloned() {
            if let Some(binding) = control_binding(&c) {
                self.answered.push(binding);
            }
            self.failed.push(c.id.clone());
            self.at += 1;
        }
    }
}

/// One generator step: move this control, it becomes this function.
#[derive(Clone, Debug)]
pub struct Step {
    /// What to move, in Portuguese (the apps' language).
    pub label: &'static str,
    pub target: Target,
    /// The step wants a button (a note or a CC that only presses).
    pub button: bool,
    /// The step is on the modifier page (hold the modifier first).
    pub page2: bool,
}

fn t(function: &str, instrument: Option<Instrument>, param: Option<&str>) -> Target {
    Target {
        function: function.into(),
        instance: Instance::Focused,
        instrument,
        param: param.map(str::to_string),
        index: None,
    }
}

/// The generator's script: the performance surface of one instance,
/// in the order a hand finds it. Every step can be skipped.
pub fn steps() -> Vec<Step> {
    let f = Some(Instrument::Focused);
    let mut out = vec![
        Step {
            label: "Play",
            target: t("transport.play", None, None),
            button: true,
            page2: false,
        },
        Step {
            label: "Stop",
            target: t("transport.stop", None, None),
            button: true,
            page2: false,
        },
        Step {
            label: "Knob/fader de tempo",
            target: t("tempo.master", None, None),
            button: false,
            page2: false,
        },
        Step {
            label: "Volume da instância",
            target: t("instance.volume", None, None),
            button: false,
            page2: false,
        },
        Step {
            label: "Cutoff do instrumento focado",
            target: t("instrument.param", f, Some("cutoff")),
            button: false,
            page2: false,
        },
        Step {
            label: "Ressonância do instrumento focado",
            target: t("instrument.param", f, Some("resonance")),
            button: false,
            page2: false,
        },
        Step {
            label: "Decay do instrumento focado",
            target: t("instrument.param", f, Some("decay")),
            button: false,
            page2: false,
        },
        Step {
            label: "Env Mod do instrumento focado",
            target: t("instrument.param", f, Some("env_mod")),
            button: false,
            page2: false,
        },
        Step {
            label: "Accent do instrumento focado",
            target: t("instrument.param", f, Some("accent")),
            button: false,
            page2: false,
        },
        Step {
            label: "Ganho do instrumento focado",
            target: t("instrument.param", f, Some("level")),
            button: false,
            page2: false,
        },
        Step {
            label: "Trocar de instrumento (próximo)",
            target: t("instrument.focus_next", None, None),
            button: true,
            page2: false,
        },
        Step {
            label: "Pattern anterior (banco)",
            target: t("pattern.bank", None, Some("down")),
            button: true,
            page2: false,
        },
        Step {
            label: "Pattern seguinte (banco)",
            target: t("pattern.bank", None, Some("up")),
            button: true,
            page2: false,
        },
        Step {
            label: "Carregar música anterior",
            target: t("instance.load_prev", None, None),
            button: true,
            page2: false,
        },
        Step {
            label: "Carregar próxima música",
            target: t("instance.load_next", None, None),
            button: true,
            page2: false,
        },
        Step {
            label: "Shuffle",
            target: t("shuffle", None, None),
            button: false,
            page2: false,
        },
    ];
    for i in 0..8u8 {
        let mut target = t("pattern.select", f, None);
        target.index = Some(i);
        out.push(Step {
            label: match i {
                0 => "Pattern 1",
                1 => "Pattern 2",
                2 => "Pattern 3",
                3 => "Pattern 4",
                4 => "Pattern 5",
                5 => "Pattern 6",
                6 => "Pattern 7",
                _ => "Pattern 8",
            },
            target,
            button: true,
            page2: false,
        });
    }
    out.push(Step {
        label: "Botão de página 2 (modifier, segurar)",
        target: t("transport.play", None, None),
        button: true,
        page2: true,
    });
    out
}

/// The guided generator: feed it the message of the control the
/// user moved for the current step; it records the binding and
/// advances. Skipping leaves the function unbound. A control
/// already used on the same page is refused (no double binding —
/// the same validation the library applies).
pub struct Generator {
    device_name: String,
    steps: Vec<Step>,
    at: usize,
    controls: Vec<Control>,
    modifier: Option<(u8, u8)>, // (channel, number) of the setter
    /// The binding just recorded: the tail of its sweep (dozens
    /// of CCs from one knob move) is ignored, not bound to the
    /// next step.
    last_recorded: Option<(bool, u8, u8)>,
}

impl Generator {
    pub fn new(device_name: impl Into<String>) -> Self {
        Self {
            device_name: device_name.into(),
            steps: steps(),
            at: 0,
            controls: Vec::new(),
            modifier: None,
            last_recorded: None,
        }
    }

    pub fn current(&self) -> Option<&Step> {
        self.steps.get(self.at)
    }

    pub fn progress(&self) -> (usize, usize) {
        (self.at, self.steps.len())
    }

    pub fn bound(&self) -> usize {
        self.controls.iter().filter(|c| c.target.is_some()).count()
    }

    pub fn skip(&mut self) {
        self.last_recorded = None;
        self.at += 1;
    }

    /// Record the moved control for the current step. `Err` says
    /// why not (already used, wrong kind) and stays on the step.
    pub fn feed(&mut self, msg: MidiMessage) -> Result<(), String> {
        if message_binding(msg).is_some() && message_binding(msg) == self.last_recorded {
            return Ok(());
        }
        let step = self.current().ok_or("gerador terminou")?.clone();
        let (channel, number, kind, behavior) = match msg {
            MidiMessage::ControlChange {
                channel,
                number: controller,
                value,
            } => {
                let (kind, behavior) = if step.button {
                    if value == 0 {
                        return Err("aperte o botão (soltar não conta)".into());
                    }
                    (ControlType::Button, Behavior::Momentary)
                } else {
                    (ControlType::Knob, Behavior::Absolute)
                };
                (channel, controller, kind, behavior)
            }
            MidiMessage::NoteOn {
                channel,
                number: note,
                velocity,
            } if velocity > 0 => (channel, note, ControlType::Button, Behavior::Momentary),
            _ => return Err("mova um knob/fader ou aperte um botão".into()),
        };
        if step.page2 {
            // The modifier setter itself.
            if self
                .controls
                .iter()
                .any(|c| binding_of(c) == Some((channel, number)))
            {
                return Err("esse controle já está usado na página 1".into());
            }
            self.modifier = Some((channel, number));
            self.controls.push(Control {
                id: "pagina-2".into(),
                label: "Página 2 (modifier)".into(),
                control_type: ControlType::Button,
                midi: if matches!(msg, MidiMessage::NoteOn { .. }) {
                    MidiBinding::Note { channel, number }
                } else {
                    MidiBinding::Cc { channel, number }
                },
                behavior: Behavior::Momentary,
                relative: None,
                takeover: false,
                target: None,
                led: None,
                modifier: None,
                sets_modifier: Some("page2".into()),
            });
            self.last_recorded = message_binding(msg);
            self.at += 1;
            return Ok(());
        }
        if self
            .controls
            .iter()
            .any(|c| binding_of(c) == Some((channel, number)) && c.modifier.is_none())
        {
            return Err("esse controle já foi usado — mova outro ou pule".into());
        }
        let id = format!("c{}", self.controls.len() + 1);
        self.controls.push(Control {
            id,
            label: step.label.into(),
            control_type: kind,
            midi: if kind == ControlType::Button && matches!(msg, MidiMessage::NoteOn { .. }) {
                MidiBinding::Note { channel, number }
            } else {
                MidiBinding::Cc { channel, number }
            },
            behavior,
            relative: None,
            takeover: kind == ControlType::Knob,
            target: Some(step.target),
            led: None,
            modifier: None,
            sets_modifier: None,
        });
        self.last_recorded = message_binding(msg);
        self.at += 1;
        Ok(())
    }

    /// The generated map, validated like every library map. The id
    /// is the device name slugified with `-gerado`; recognition
    /// matches the port name it was generated from.
    pub fn finish(self) -> Result<ControllerMap, String> {
        let slug: String = self
            .device_name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let slug = slug.trim_matches('-').replace("--", "-");
        let map = ControllerMap {
            format: crate::MAP_FORMAT.into(),
            version: crate::FORMAT_VERSION,
            id: format!("{slug}-gerado"),
            name: format!("{} (mapa gerado)", self.device_name),
            manufacturer: String::new(),
            model: self.device_name.clone(),
            kind: DeviceKind::Controller,
            match_: Match {
                port_patterns: vec![self.device_name.clone()],
                priority: 0,
                usb: Vec::new(),
                any_channel: false,
            },
            source: Source {
                name: "gerador automático do Reborn".into(),
                url: String::new(),
                license: "gerado pelo usuário".into(),
                credit: "usuário do Reborn, guiado pelo assistente".into(),
                confidence: Confidence::Unverified,
            },
            controls: self.controls,
        };
        map.validate().map_err(|e| e.to_string())?;
        Ok(map)
    }
}

/// Import a map file's text: parse + validate, or the reason.
pub fn import(text: &str) -> Result<ControllerMap, String> {
    ControllerMap::from_json(text).map_err(|e| e.to_string())
}

/// Export a map as the importable file's text.
pub fn export(map: &ControllerMap) -> String {
    serde_json::to_string_pretty(map).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanner_identifies_known_and_unknown() {
        let index = Index {
            format: "reborn-controller-index".into(),
            version: 1,
            maps: vec![crate::IndexEntry {
                id: "behringer-bcd3000".into(),
                name: "Behringer BCD3000".into(),
                manufacturer: "Behringer".into(),
                model: "BCD3000".into(),
                kind: DeviceKind::Controller,
                port_patterns: vec!["BCD3000".into()],
                priority: 10,
                file: "maps/behringer-bcd3000.json".into(),
                sha256: "0".repeat(64),
                controls: 1,
                confidence: Confidence::Verified,
            }],
        };
        let out = scan(
            &["BCD3000 MIDI 1".into(), "Teclado Misterioso".into()],
            &index,
        );
        assert_eq!(out[0].map_id.as_deref(), Some("behringer-bcd3000"));
        assert_eq!(out[1].map_id, None);
    }

    #[test]
    fn generator_builds_a_valid_map_from_synthetic_moves() {
        let mut g = Generator::new("Controladora X2000");
        // Play (note), Stop (note), tempo (CC), volume (CC),
        // cutoff/resonance/decay/env/accent/gain (CCs)…
        g.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 60,
            velocity: 127,
        })
        .unwrap();
        g.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 61,
            velocity: 127,
        })
        .unwrap();
        for cc in 10..18u8 {
            g.feed(MidiMessage::ControlChange {
                channel: 1,
                number: cc,
                value: 64,
            })
            .unwrap();
        }
        // Reusing a control is refused.
        assert!(
            g.feed(MidiMessage::ControlChange {
                channel: 1,
                number: 10,
                value: 1
            })
            .is_err()
        );
        while g.current().is_some() {
            g.skip();
        }
        let map = g.finish().expect("generated map validates");
        assert_eq!(map.id, "controladora-x2000-gerado");
        assert!(map.controls.iter().filter(|c| c.target.is_some()).count() >= 10);
        // Export → import round-trips.
        let back = import(&export(&map)).unwrap();
        assert_eq!(back.id, map.id);
        assert_eq!(back.controls.len(), map.controls.len());
    }

    #[test]
    fn guided_test_passes_and_fails() {
        let mut g = Generator::new("X");
        g.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 60,
            velocity: 127,
        })
        .unwrap();
        g.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 61,
            velocity: 127,
        })
        .unwrap();
        while g.current().is_some() {
            g.skip();
        }
        let map = g.finish().unwrap();
        let mut test = MapTest::new(&map, 8);
        assert_eq!(
            test.feed(MidiMessage::NoteOn {
                channel: 1,
                number: 60,
                velocity: 127
            }),
            Some(true)
        );
        assert_eq!(
            test.feed(MidiMessage::NoteOn {
                channel: 1,
                number: 99,
                velocity: 127
            }),
            Some(false),
            "another control answered: the map is wrong for this unit"
        );
        assert!(test.done());
    }

    #[test]
    fn guided_test_tolerates_a_knob_sweep_stream() {
        // Three absolute knobs asked in a row; each sweep sends
        // dozens of CCs. The tail of one sweep must not fail the
        // next control.
        let mut g = Generator::new("X");
        g.skip();
        g.skip();
        for cc in [10u8, 11, 12] {
            g.feed(MidiMessage::ControlChange {
                channel: 1,
                number: cc,
                value: 64,
            })
            .unwrap();
        }
        while g.current().is_some() {
            g.skip();
        }
        let map = g.finish().unwrap();
        let mut test = MapTest::new(&map, 8);
        for cc in [10u8, 11, 12] {
            let mut verdict = None;
            for value in 0..=127u8 {
                if let Some(v) = test.feed(MidiMessage::ControlChange {
                    channel: 1,
                    number: cc,
                    value,
                }) {
                    verdict = Some(v);
                }
            }
            assert_eq!(verdict, Some(true), "cc {cc} sweep passes");
        }
        assert_eq!(test.passed.len(), 3);
        assert!(test.failed.is_empty(), "no sweep tail failed a control");
        assert!(test.done());
    }

    #[test]
    fn generator_ignores_the_tail_of_a_sweep() {
        let mut g = Generator::new("X");
        g.skip();
        g.skip();
        // Tempo knob sweep: 128 CCs bind one step, not many.
        for value in 0..=127u8 {
            g.feed(MidiMessage::ControlChange {
                channel: 1,
                number: 10,
                value,
            })
            .unwrap();
        }
        assert_eq!(g.bound(), 1);
        assert_eq!(g.progress().0, 3);
    }
}
