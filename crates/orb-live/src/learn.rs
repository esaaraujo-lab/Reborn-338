//! MIDI Learn UI (Live PA): arm a target naming instance + instrument,
//! move a control; the binding saves source/channel/trigger/kind/target
//! and consumes that message from then on. Removal and clear persist
//! immediately (the app saves on the returned flag).

use egui::{ComboBox, Ui};
use orb_engine::song::Device;
use orb_live_pa::performance::PerfMode;
use orb_player::live::{LearnKind, LearnTarget, LiveInstrument, LiveMode};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Control,
    Studio707,
    Transport,
    Focus,
    Mode,
    Pattern,
    Audition,
    Gain,
    MasterGain,
    MasterTempo,
    Shuffle,
}

pub struct LearnUi {
    instance: usize,
    category: Category,
    kind: LearnKind,
    device: Device,
    control: String,
    studio_byte: usize,
    instrument: LiveInstrument,
    mode: LiveMode,
    pattern: u8,
    voice: u8,
    controls: Vec<(Device, Vec<(String, u8)>)>,
}

impl Default for LearnUi {
    fn default() -> Self {
        Self::new()
    }
}

impl LearnUi {
    pub fn new() -> Self {
        let controls = learnable_controls();
        let (device, control) = controls
            .first()
            .and_then(|(d, cs)| cs.first().map(|(n, _)| (*d, n.clone())))
            .unwrap_or((Device::Tb303_1, String::new()));
        Self {
            instance: 0,
            category: Category::Control,
            kind: LearnKind::Knob,
            device,
            control,
            studio_byte: orb_engine::tr909::BD_LEVEL,
            instrument: LiveInstrument::Tb303_1,
            mode: LiveMode::Song,
            pattern: 0,
            voice: 0,
            controls,
        }
    }

    fn target(&self) -> LearnTarget {
        let instance = self.instance as u8;
        match self.category {
            Category::Control => {
                let ctrl = self
                    .controls
                    .iter()
                    .find(|(d, _)| *d == self.device)
                    .and_then(|(_, cs)| cs.iter().find(|(n, _)| n == &self.control))
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                LearnTarget::DeviceParam {
                    instance,
                    device: self.device,
                    ctrl,
                }
            }
            Category::Studio707 => LearnTarget::StudioKnob {
                instance,
                byte: self.studio_byte as u8,
            },
            Category::Transport => LearnTarget::PlayToggle { instance },
            Category::Focus => LearnTarget::FocusInstrument {
                instance,
                instrument: self.instrument,
            },
            Category::Mode => LearnTarget::Mode {
                instance,
                mode: self.mode,
            },
            Category::Pattern => LearnTarget::Pattern {
                instance,
                instrument: self.instrument,
                pattern: self.pattern,
            },
            Category::Audition => LearnTarget::Audition {
                instance,
                instrument: self.instrument,
                voice: self.voice,
            },
            Category::Gain => LearnTarget::InstanceGain { instance },
            Category::MasterGain => LearnTarget::MasterGain,
            Category::MasterTempo => LearnTarget::MasterTempo,
            Category::Shuffle => LearnTarget::Shuffle { instance },
        }
    }

    /// Draw the panel; returns true when the map changed (persist now).
    pub fn show(&mut self, ui: &mut Ui, perf: &mut PerfMode) -> bool {
        let mut persist = false;
        ui.heading("MIDI Learn");
        ui.label(
            "Arme um alvo e mova o knob ou aperte o botão/pad. O binding \
             guarda a porta, o canal e a instância, consome a mensagem e \
             knob usa soft takeover.",
        );
        ui.horizontal(|ui| {
            ui.label("Instância:");
            ui.selectable_value(&mut self.instance, 0, "A");
            ui.selectable_value(&mut self.instance, 1, "B");
            ui.label("Tipo:");
            ui.selectable_value(&mut self.kind, LearnKind::Knob, "Knob");
            ui.selectable_value(&mut self.kind, LearnKind::Button, "Botão/pad");
        });
        ui.horizontal_wrapped(|ui| {
            for (cat, label) in [
                (Category::Control, "Controle do painel"),
                (Category::Studio707, "Knob da 707"),
                (Category::Transport, "Play/Pause"),
                (Category::Focus, "Foco instrumento"),
                (Category::Mode, "Modo ao vivo"),
                (Category::Pattern, "Pattern"),
                (Category::Audition, "Disparo de voz"),
                (Category::Gain, "Volume da instância"),
                (Category::MasterGain, "Volume master"),
                (Category::MasterTempo, "Tempo master"),
                (Category::Shuffle, "Shuffle"),
            ] {
                ui.selectable_value(&mut self.category, cat, label);
            }
        });
        match self.category {
            Category::Control => {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("learn-device")
                        .selected_text(orb_ui::settings::device_name(self.device))
                        .show_ui(ui, |ui| {
                            for d in Device::ALL {
                                ui.selectable_value(
                                    &mut self.device,
                                    d,
                                    orb_ui::settings::device_name(d),
                                );
                            }
                        });
                    let controls = self
                        .controls
                        .iter()
                        .find(|(d, _)| *d == self.device)
                        .map(|(_, cs)| cs.clone())
                        .unwrap_or_default();
                    if !controls.iter().any(|(n, _)| n == &self.control) {
                        self.control = controls.first().map(|(n, _)| n.clone()).unwrap_or_default();
                    }
                    ComboBox::from_id_salt("learn-control")
                        .selected_text(short_name(&self.control))
                        .show_ui(ui, |ui| {
                            for (n, _) in &controls {
                                ui.selectable_value(&mut self.control, n.clone(), short_name(n));
                            }
                        });
                });
            }
            Category::Studio707 => {
                ComboBox::from_id_salt("learn-707")
                    .selected_text(
                        orb_ui::model::SAMPLER_KNOB_BYTES
                            .iter()
                            .find(|(_, b)| *b == self.studio_byte)
                            .map(|(n, _)| *n)
                            .unwrap_or("707"),
                    )
                    .show_ui(ui, |ui| {
                        for (name, byte) in orb_ui::model::SAMPLER_KNOB_BYTES {
                            ui.selectable_value(&mut self.studio_byte, byte, name);
                        }
                    });
            }
            Category::Focus | Category::Pattern | Category::Audition => {
                ui.horizontal_wrapped(|ui| {
                    for inst in LiveInstrument::ALL {
                        ui.selectable_value(&mut self.instrument, inst, inst.name());
                    }
                });
                if self.category == Category::Pattern {
                    ui.add(egui::Slider::new(&mut self.pattern, 0..=31).text("Pattern"));
                }
                if self.category == Category::Audition {
                    let max = self.instrument.voice_max();
                    self.voice = self.voice.min(max);
                    ui.add(egui::Slider::new(&mut self.voice, 0..=max).text("Voz"));
                }
            }
            Category::Mode => {
                ui.horizontal_wrapped(|ui| {
                    for mode in LiveMode::ALL {
                        ui.selectable_value(&mut self.mode, mode, mode.name());
                    }
                });
            }
            _ => {}
        }
        let target = self.target();
        let armed = perf.rig.armed() == Some((target, self.kind));
        ui.horizontal(|ui| {
            if ui
                .button(if armed {
                    "Aprendendo… mova o controle (clique cancela)"
                } else {
                    "Learn"
                })
                .clicked()
            {
                if armed {
                    perf.rig.cancel_learn();
                } else {
                    perf.rig.arm_learn(target, self.kind);
                }
            }
            ui.label(target.label(2));
        });
        ui.horizontal(|ui| {
            let anchor_armed = perf.rig.armed_anchor.is_some();
            if ui
                .button(if anchor_armed {
                    "Âncora: aperte a nota base (clique cancela)"
                } else {
                    "Âncora de nota do foco"
                })
                .clicked()
            {
                if anchor_armed {
                    perf.rig.armed_anchor = None;
                } else {
                    let focus = perf.rig.focus_instance.min(1);
                    perf.rig.armed_anchor = Some(perf.rig.instances[focus].focus);
                }
            }
            ui.label("No modo Nota, a janela de notas do instrumento focado.");
        });
        ui.separator();
        ui.heading("Mapa aprendido");
        let bindings = perf.rig.learn.bindings.clone();
        if bindings.is_empty() {
            ui.label("Nada aprendido ainda.");
        }
        let mut remove = None;
        for (i, b) in bindings.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} · {} → {} ({})",
                    b.source,
                    b.trigger.label(),
                    b.target.label(2),
                    if b.kind == LearnKind::Knob {
                        "knob"
                    } else {
                        "botão"
                    }
                ));
                if ui.button("Remover").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            perf.rig.learn.remove(i);
            persist = true;
        }
        let anchors = perf.rig.learn.anchors.clone();
        let mut remove_anchor = None;
        for (i, a) in anchors.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Âncora {} · {} = nota {}",
                    if a.instance == 0 { "A" } else { "B" },
                    a.instrument.name(),
                    a.base_note
                ));
                if ui.button("Remover").clicked() {
                    remove_anchor = Some(i);
                }
            });
        }
        if let Some(i) = remove_anchor {
            perf.rig.learn.anchors.remove(i);
            persist = true;
        }
        if ui.button("Limpar tudo").clicked() {
            perf.rig.learn.clear();
            persist = true;
        }
        persist
    }
}

fn learnable_controls() -> Vec<(Device, Vec<(String, u8)>)> {
    let mut by_device: Vec<(Device, Vec<(String, u8)>)> = Vec::new();
    for (name, (device, ctrl)) in orb_ui::link::controls() {
        match by_device.iter_mut().find(|(d, _)| *d == device) {
            Some((_, cs)) => cs.push((name, ctrl)),
            None => by_device.push((device, vec![(name, ctrl)])),
        }
    }
    by_device.sort_by_key(|(d, _)| orb_ui::settings::device_name(*d));
    for (_, cs) in &mut by_device {
        cs.sort();
    }
    by_device
}

fn short_name(id: &str) -> &str {
    id.split('.').nth(1).unwrap_or(id)
}
