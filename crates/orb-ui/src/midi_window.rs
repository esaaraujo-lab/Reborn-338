//! Options > MIDI: portas e fontes (papel/destino por porta), tocar ao
//! vivo (foco, modo Song/Latch/Gate/Note, rodas/pedal), sync/remote e
//! MIDI Learn — o mesmo desenho do Live PA, numa instância só.

use egui::{ComboBox, Context, DragValue, Id, Key, Modifiers};
use orb_engine::frame::LiveModTarget;
use orb_engine::song::Device;
use orb_player::live::{Destination, LearnKind, LearnTarget, LiveInstrument, LiveMode, SourceRole};

use crate::app::App;
use crate::layout::DIALOG_MARGIN;
use crate::link::controls;
use crate::midi::MidiRuntime;
use crate::settings::{MidiSettings, device_name};
use crate::value_format::{selectable, selectable_value, selectable_value_row};

pub fn midi_window_id(serial: u32) -> Id {
    Id::unique(("orb_midi_window", serial))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LearnPick {
    Knob,
    Button,
    Anchor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetPick {
    Panel,
    Studio707,
    Play,
    Stop,
    Focus,
    Mode,
    MasterGain,
    MasterTempo,
    Shuffle,
}

#[derive(Clone, Debug)]
pub struct MidiUi {
    learn_pick: LearnPick,
    target_pick: TargetPick,
    param_device: Device,
    param_control: String,
    studio_byte: usize,
    anchor_instrument: LiveInstrument,
    focus_instrument: LiveInstrument,
    mode_pick: LiveMode,
    controls: Vec<(Device, Vec<(String, u8)>)>,
}

impl Default for MidiUi {
    fn default() -> Self {
        let controls = learnable_controls();
        let (param_device, param_control) = controls
            .first()
            .and_then(|(d, cs)| cs.first().map(|(n, _)| (*d, n.clone())))
            .unwrap_or((Device::Tb303_1, String::new()));
        Self {
            learn_pick: LearnPick::Knob,
            target_pick: TargetPick::Panel,
            param_device,
            param_control,
            studio_byte: 3,
            anchor_instrument: LiveInstrument::Tb303_1,
            focus_instrument: LiveInstrument::Tb303_1,
            mode_pick: LiveMode::Song,
            controls,
        }
    }
}

fn learnable_controls() -> Vec<(Device, Vec<(String, u8)>)> {
    let mut by_device: Vec<(Device, Vec<(String, u8)>)> = Vec::new();
    for (name, (device, ctrl)) in controls() {
        match by_device.iter_mut().find(|(d, _)| *d == device) {
            Some((_, cs)) => cs.push((name, ctrl)),
            None => by_device.push((device, vec![(name, ctrl)])),
        }
    }
    by_device.sort_by_key(|(d, _)| device_name(*d));
    for (_, cs) in &mut by_device {
        cs.sort();
    }
    by_device
}

impl App {
    pub fn show_midi(&mut self) {
        if !self.midi_open {
            self.midi_serial += 1;
        } else {
            self.raise_window(self.midi_id());
        }
        self.midi_open = true;
    }

    pub fn midi_id(&self) -> Id {
        midi_window_id(self.midi_serial)
    }

    pub fn midi_is_open(&self) -> bool {
        self.midi_open
    }

    pub fn midi_ui(&mut self, ctx: &Context) {
        if !self.midi_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.midi_open = false;
            return;
        }
        let mut open = true;
        let id = self.midi_id();
        let screen = ctx.content_rect();
        let mut ui_state = std::mem::take(&mut self.midi_ui);
        let mut settings = self.settings.midi.clone();
        let mut midi = std::mem::take(&mut self.midi);
        let mut changed = false;
        egui::Window::new("MIDI")
            .id(id)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .constrain(true)
            .max_width(screen.width() - 2.0 * DIALOG_MARGIN)
            .max_height(screen.height() - 2.0 * DIALOG_MARGIN)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([true, true])
                    .max_height((screen.height() - 2.0 * DIALOG_MARGIN - 50.0).max(60.0))
                    .show(ui, |ui| {
                        ports_ui(ui, &mut settings, midi.as_mut(), &mut changed);
                        if let Some(m) = midi.as_ref() {
                            ui.label(m.controller_status());
                        }
                        ui.separator();
                        live_ui(ui, &mut settings, midi.as_mut(), &mut changed);
                        ui.separator();
                        sync_remote_ui(ui, &mut settings, &mut changed);
                        ui.separator();
                        learn_ui(ui, &mut ui_state, midi.as_mut(), &mut changed);
                    });
            });
        self.midi_ui = ui_state;
        self.midi = midi;
        if changed {
            self.set_midi_settings(settings);
        }
        if !open {
            self.midi_open = false;
        }
    }
}

fn ports_ui(
    ui: &mut egui::Ui,
    settings: &mut MidiSettings,
    mut midi: Option<&mut MidiRuntime>,
    changed: &mut bool,
) {
    ui.heading("Scanner de dispositivos");
    ui.label("Todas as portas de entrada abrem; cada fonte tem papel, destino e o estado do mapa. Problema no mapa ou dispositivo desconhecido: gere o mapa automático, salve na instância e exporte o arquivo.");
    if ui
        .radio(settings.input_port.is_none(), "Todas as portas")
        .clicked()
    {
        settings.input_port = None;
        *changed = true;
    }
    for port in MidiRuntime::input_ports() {
        if ui
            .radio(
                settings.input_port.as_deref() == Some(port.as_str()),
                format!("Só: {port}"),
            )
            .clicked()
        {
            settings.input_port = Some(port);
            *changed = true;
        }
    }
    if let Some(midi) = &mut midi {
        for name in midi.active_inputs() {
            let mut config = midi.source_config(&name);
            ui.horizontal(|ui| {
                ui.label(&name);
                let mut role = config.role;
                ComboBox::from_id_salt(("role", &name))
                    .selected_text(role.name())
                    .show_ui(ui, |ui| {
                        for r in SourceRole::ALL {
                            selectable_value_row(ui, &mut role, r, r.name());
                        }
                    });
                let mut destination = config.destination;
                ComboBox::from_id_salt(("dest", &name))
                    .selected_text(destination.name(1))
                    .show_ui(ui, |ui| {
                        for d in MidiRuntime::destination_options() {
                            selectable_value_row(ui, &mut destination, d, d.name(1));
                        }
                    });
                if role != config.role || destination != config.destination {
                    config.role = role;
                    config.destination = destination;
                    settings.sources.insert(name.clone(), config.code());
                    midi.set_source(config);
                    *changed = true;
                }
            });
        }
    }
    if let Some(midi) = &mut midi {
        for name in midi.active_inputs() {
            let config = midi.source_config(&name);
            let learned = midi
                .rig
                .learn
                .bindings
                .iter()
                .filter(|b| b.source == name)
                .count();
            let status = orb_player::live::map_status(config.role, learned);
            ui.group(|ui| {
                ui.label(format!("{name} · {}", status.label()));
                ui.horizontal_wrapped(|ui| {
                    let testing = midi.test_source.as_deref() == Some(name.as_str());
                    if selectable(ui, testing, "Testar mapa").clicked() {
                        midi.test_source = if testing { None } else { Some(name.clone()) };
                    }
                    if ui.button("Gerar mapa automático").clicked() {
                        midi.generator =
                            Some(orb_player::live::MapGenerator::new(name.clone(), 0, 1));
                    }
                    if learned > 0 && ui.button("Exportar mapa…").clicked() {
                        let bindings: Vec<_> = midi
                            .rig
                            .learn
                            .bindings
                            .iter()
                            .filter(|b| b.source == name)
                            .cloned()
                            .collect();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Mapa MIDI do Reborn", &["rebornmap"])
                            .set_file_name(format!("{name}.rebornmap"))
                            .save_file()
                        {
                            let _ = std::fs::write(
                                path,
                                orb_player::live::export_map(&name, &bindings),
                            );
                        }
                    }
                });
            });
        }
        if ui.button("Importar mapa…").clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Mapa MIDI do Reborn", &["rebornmap"])
                .pick_file()
            && let Ok(text) = std::fs::read_to_string(path)
        {
            for binding in orb_player::live::import_map(&text) {
                midi.rig.learn.bind(binding);
            }
            *changed = true;
        }
        if let Some(generator) = &midi.generator {
            ui.group(|ui| {
                ui.label(format!(
                    "Gerar mapa automático — {} · passo {} de {} · {} capturados",
                    generator.source,
                    (generator.step + 1).min(generator.steps.len()),
                    generator.steps.len(),
                    generator.captured.len()
                ));
                if let Some(step) = generator.current() {
                    ui.heading(&step.label);
                }
            });
            ui.horizontal_wrapped(|ui| {
                if midi.generator.as_ref().is_some_and(|g| !g.done())
                    && ui.button("Pular").clicked()
                    && let Some(generator) = &mut midi.generator
                {
                    generator.skip();
                }
                if midi.generator.as_ref().is_some_and(|g| g.done())
                    && ui.button("Salvar mapa na instância").clicked()
                    && let Some(generator) = midi.generator.take()
                {
                    generator.apply(&mut midi.rig.learn);
                    *changed = true;
                }
                if ui.button("Cancelar gerador").clicked() {
                    midi.generator = None;
                }
            });
        }
    }
    ui.label("Saída (clock master)");
    if ui
        .radio(
            settings.output_port.is_none(),
            if orb_player::midi_io::VIRTUAL_PORTS_SUPPORTED {
                "Virtual Out"
            } else {
                "Nenhuma (escolha uma porta real abaixo)"
            },
        )
        .clicked()
    {
        settings.output_port = None;
        *changed = true;
    }
    for port in MidiRuntime::output_ports() {
        if ui
            .radio(
                settings.output_port.as_deref() == Some(port.as_str()),
                &port,
            )
            .clicked()
        {
            settings.output_port = Some(port);
            *changed = true;
        }
    }
}

fn live_ui(
    ui: &mut egui::Ui,
    settings: &mut MidiSettings,
    midi: Option<&mut MidiRuntime>,
    changed: &mut bool,
) {
    ui.heading("Tocar ao vivo");
    let mut live = settings.live_settings();
    ui.horizontal(|ui| {
        ui.label("Foco:");
        if let Some(midi) = midi {
            for instrument in LiveInstrument::ALL {
                if selectable(ui, midi.focus() == instrument, instrument.name()).clicked() {
                    midi.set_focus(instrument);
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Modo:");
        for mode in LiveMode::ALL {
            if selectable(ui, live.mode == mode, mode.name()).clicked() {
                live.mode = mode;
                settings.set_live_settings(live);
                *changed = true;
            }
        }
    });
    ui.label("Song: nota segurada transpoe a 303; bateria/707 disparam sobre o pattern.");
    let mut flags_changed = false;
    flags_changed |= ui
        .checkbox(&mut live.omni_focus, "Teclado segue o foco (omni)")
        .changed();
    flags_changed |= ui
        .checkbox(
            &mut live.transpose_latch,
            "Transpose fica ao soltar (latch)",
        )
        .changed();
    flags_changed |= ui
        .checkbox(
            &mut live.continuous_velocity,
            "Velocidade contínua da bateria",
        )
        .changed();
    if flags_changed {
        settings.set_live_settings(live);
        *changed = true;
    }
    ui.horizontal(|ui| {
        ui.label("Pitch bend:");
        for range in [2u8, 12] {
            if selectable(ui, live.bend_range == range, format!("±{range} semitons")).clicked() {
                live.bend_range = range;
                settings.set_live_settings(live);
                *changed = true;
            }
        }
    });
    let targets = [
        (LiveModTarget::Cutoff, "Cutoff"),
        (LiveModTarget::Resonance, "Resonance"),
        (LiveModTarget::EnvMod, "Env Mod"),
        (LiveModTarget::Decay, "Decay"),
        (LiveModTarget::Accent, "Accent"),
    ];
    ui.horizontal(|ui| {
        ui.label("Mod wheel:");
        for (target, name) in targets {
            if selectable(ui, live.mod_target == target, name).clicked() {
                live.mod_target = target;
                settings.set_live_settings(live);
                *changed = true;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Aftertouch:");
        for (target, name) in targets {
            if selectable(ui, live.aftertouch_target == target, name).clicked() {
                live.aftertouch_target = target;
                settings.set_live_settings(live);
                *changed = true;
            }
        }
    });
    ui.label("Program Change 0–4 troca o instrumento; 32–63 escolhe o pattern.");
}

fn sync_remote_ui(ui: &mut egui::Ui, settings: &mut MidiSettings, changed: &mut bool) {
    ui.heading("Sync e Remote");
    if ui
        .checkbox(&mut settings.sync_to_clock, "Seguir MIDI Clock externo")
        .changed()
    {
        *changed = true;
    }
    if ui
        .checkbox(&mut settings.send_clock, "Enviar MIDI Clock")
        .changed()
    {
        *changed = true;
    }
    if ui
        .checkbox(
            &mut settings.remote_control,
            "Remote MIDI Control (CCs de seção + Standard Mapping)",
        )
        .changed()
    {
        *changed = true;
    }
    ui.label("Canais 1–5 são os instrumentos; o mapping ouve em 6–16.");
    let mut channel = settings.channel;
    ComboBox::from_label("Canal do mapping")
        .selected_text(format!("{channel}"))
        .show_ui(ui, |ui| {
            for ch in 6..=16 {
                selectable_value_row(ui, &mut channel, ch, format!("{ch}"));
            }
        });
    if channel != settings.channel {
        settings.channel = channel;
        *changed = true;
    }
    ui.horizontal(|ui| {
        ui.label("Offset in");
        if ui
            .add(
                DragValue::new(&mut settings.input_offset_us)
                    .range(-1_000_000..=1_000_000)
                    .suffix(" µs"),
            )
            .changed()
        {
            *changed = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label("Delay out");
        if ui
            .add(
                DragValue::new(&mut settings.output_delay_us)
                    .range(0..=1_000_000)
                    .suffix(" µs"),
            )
            .changed()
        {
            *changed = true;
        }
    });
}

fn learn_ui(
    ui: &mut egui::Ui,
    ui_state: &mut MidiUi,
    midi: Option<&mut MidiRuntime>,
    changed: &mut bool,
) {
    ui.heading("MIDI Learn");
    let Some(midi) = midi else {
        ui.label("MIDI não está rodando.");
        return;
    };
    ui.horizontal(|ui| {
        ui.radio_value(&mut ui_state.learn_pick, LearnPick::Knob, "Knob");
        ui.radio_value(&mut ui_state.learn_pick, LearnPick::Button, "Botão/pad");
        ui.radio_value(
            &mut ui_state.learn_pick,
            LearnPick::Anchor,
            "Âncora de nota",
        );
    });
    if ui_state.learn_pick == LearnPick::Anchor {
        let mut instrument = ui_state.anchor_instrument;
        ComboBox::from_id_salt("learn_anchor")
            .selected_text(instrument.name())
            .show_ui(ui, |ui| {
                for i in LiveInstrument::ALL {
                    selectable_value_row(ui, &mut instrument, i, i.name());
                }
            });
        ui_state.anchor_instrument = instrument;
    } else {
        let mut pick = ui_state.target_pick;
        ComboBox::from_id_salt("learn_target_pick")
            .selected_text(match pick {
                TargetPick::Panel => "Controle do painel",
                TargetPick::Studio707 => "Knob da 707",
                TargetPick::Play => "Play/Pause",
                TargetPick::Stop => "Stop",
                TargetPick::Focus => "Foco de instrumento",
                TargetPick::Mode => "Modo ao vivo",
                TargetPick::MasterGain => "Volume master",
                TargetPick::MasterTempo => "Tempo master",
                TargetPick::Shuffle => "Shuffle",
            })
            .show_ui(ui, |ui| {
                for (value, name) in [
                    (TargetPick::Panel, "Controle do painel"),
                    (TargetPick::Studio707, "Knob da 707"),
                    (TargetPick::Play, "Play/Pause"),
                    (TargetPick::Stop, "Stop"),
                    (TargetPick::Focus, "Foco de instrumento"),
                    (TargetPick::Mode, "Modo ao vivo"),
                    (TargetPick::MasterGain, "Volume master"),
                    (TargetPick::MasterTempo, "Tempo master"),
                    (TargetPick::Shuffle, "Shuffle"),
                ] {
                    selectable_value_row(ui, &mut pick, value, name);
                }
            });
        ui_state.target_pick = pick;
        match pick {
            TargetPick::Panel => {
                let devices: Vec<Device> = ui_state.controls.iter().map(|(d, _)| *d).collect();
                let mut device = ui_state.param_device;
                ComboBox::from_id_salt("learn_device")
                    .selected_text(device_name(device))
                    .show_ui(ui, |ui| {
                        for d in &devices {
                            selectable_value_row(ui, &mut device, *d, device_name(*d));
                        }
                    });
                if device != ui_state.param_device {
                    ui_state.param_device = device;
                    ui_state.param_control = ui_state
                        .controls
                        .iter()
                        .find(|(d, _)| *d == device)
                        .and_then(|(_, cs)| cs.first())
                        .map(|(n, _)| n.clone())
                        .unwrap_or_default();
                }
                let names: Vec<String> = ui_state
                    .controls
                    .iter()
                    .find(|(d, _)| *d == ui_state.param_device)
                    .map(|(_, cs)| cs.iter().map(|(n, _)| n.clone()).collect())
                    .unwrap_or_default();
                let mut control = ui_state.param_control.clone();
                ComboBox::from_id_salt("learn_control")
                    .selected_text(control.clone())
                    .show_ui(ui, |ui| {
                        for n in &names {
                            selectable_value_row(ui, &mut control, n.clone(), n);
                        }
                    });
                ui_state.param_control = control;
            }
            TargetPick::Studio707 => {
                let mut byte = ui_state.studio_byte;
                ComboBox::from_id_salt("learn_studio")
                    .selected_text(
                        crate::model::SAMPLER_KNOB_BYTES
                            .iter()
                            .find(|(_, b)| *b == byte)
                            .map(|(n, _)| *n)
                            .unwrap_or("707"),
                    )
                    .show_ui(ui, |ui| {
                        for (name, b) in crate::model::SAMPLER_KNOB_BYTES {
                            selectable_value_row(ui, &mut byte, b, name);
                        }
                    });
                ui_state.studio_byte = byte;
            }
            TargetPick::Focus => {
                ui.horizontal(|ui| {
                    for instrument in LiveInstrument::ALL {
                        selectable_value(
                            ui,
                            &mut ui_state.focus_instrument,
                            instrument,
                            instrument.name(),
                        );
                    }
                });
            }
            TargetPick::Mode => {
                ui.horizontal(|ui| {
                    for mode in LiveMode::ALL {
                        selectable_value(ui, &mut ui_state.mode_pick, mode, mode.name());
                    }
                });
            }
            _ => {}
        }
    }
    let armed = midi.rig.armed().is_some() || midi.rig.armed_anchor.is_some();
    if ui
        .button(if armed {
            "Aprendendo… (clique para cancelar)"
        } else {
            "Learn"
        })
        .clicked()
    {
        if armed {
            midi.rig.cancel_learn();
            midi.rig.armed_anchor = None;
        } else if ui_state.learn_pick == LearnPick::Anchor {
            midi.rig.armed_anchor = Some(ui_state.anchor_instrument);
        } else {
            let kind = match ui_state.learn_pick {
                LearnPick::Knob => LearnKind::Knob,
                _ => LearnKind::Button,
            };
            midi.rig.arm_learn(learn_target(ui_state), kind);
        }
    }
    ui.label("Knob aprende com soft takeover; botão/pad age ao pressionar.");
    let mut remove: Option<usize> = None;
    for (i, binding) in midi.rig.learn.bindings.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} · {} → {}",
                binding.source,
                binding.trigger.label(),
                binding.target.label(1)
            ));
            if ui.small_button("Remover").clicked() {
                remove = Some(i);
            }
        });
    }
    for anchor in &midi.rig.learn.anchors {
        ui.label(format!(
            "Âncora {}: nota {}",
            anchor.instrument.name(),
            anchor.base_note
        ));
    }
    if let Some(i) = remove {
        midi.rig.learn.remove(i);
        *changed = true;
    }
    if ui.button("Limpar Learn").clicked() {
        midi.rig.learn.clear();
        *changed = true;
    }
    let _ = Destination::Focus;
}

fn learn_target(ui_state: &MidiUi) -> LearnTarget {
    match ui_state.target_pick {
        TargetPick::Panel => {
            let ctrl = ui_state
                .controls
                .iter()
                .find(|(d, _)| *d == ui_state.param_device)
                .and_then(|(_, cs)| cs.iter().find(|(n, _)| n == &ui_state.param_control))
                .map(|(_, c)| *c)
                .unwrap_or(0);
            LearnTarget::DeviceParam {
                instance: 0,
                device: ui_state.param_device,
                ctrl,
            }
        }
        TargetPick::Studio707 => LearnTarget::StudioKnob {
            instance: 0,
            byte: ui_state.studio_byte as u8,
        },
        TargetPick::Play => LearnTarget::PlayToggle { instance: 0 },
        TargetPick::Stop => LearnTarget::Stop { instance: 0 },
        TargetPick::Focus => LearnTarget::FocusInstrument {
            instance: 0,
            instrument: ui_state.focus_instrument,
        },
        TargetPick::Mode => LearnTarget::Mode {
            instance: 0,
            mode: ui_state.mode_pick,
        },
        TargetPick::MasterGain => LearnTarget::MasterGain,
        TargetPick::MasterTempo => LearnTarget::MasterTempo,
        TargetPick::Shuffle => LearnTarget::Shuffle { instance: 0 },
    }
}
