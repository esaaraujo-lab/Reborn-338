//! MIDI Learn and the controller map (the Live PA app).
//!
//! Learn binds a controller CC to a target: a device knob/button of the
//! FOCUSED instance (v1, D-LIVE-3), or a transport action of an instance
//! (Play, Re-sync, Tempo, Volume, Prev/Next song). The map panel lists
//! every binding; the map persists to `learn.json` in the app's data dir.
//!
//! The BCD default map (CCs 3–10, 13–17) and Learn share the input: a
//! CC bound by both fires both, so Learn should pick a free CC — the
//! panel says so.

use std::path::PathBuf;

use egui::{ComboBox, Ui};
use orb_engine::song::Device;
use orb_live_pa::deck::DeckId;
use orb_player::dj::DjControl;
use orb_player::midi::{
    LearnTarget, LearnedBinding, LearnedMap, LearnedTarget, LiveDevice, MidiRouter,
};
use serde::{Deserialize, Serialize};

/// The Learn panel's state.
pub struct LearnUi {
    kind: LearnKind,
    param_device: Device,
    param_control: String,
    anchor_device: LiveDevice,
    controls: Vec<(Device, Vec<(String, u8)>)>,
    last_learned: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LearnKind {
    Knob,
    Button,
    Anchor,
}

impl Default for LearnUi {
    fn default() -> Self {
        Self::new()
    }
}

impl LearnUi {
    pub fn new() -> Self {
        let controls = learnable_controls();
        let (param_device, param_control) = controls
            .first()
            .and_then(|(d, cs)| cs.first().map(|(n, _)| (*d, n.clone())))
            .unwrap_or((Device::Tb303_1, String::new()));
        Self {
            kind: LearnKind::Knob,
            param_device,
            param_control,
            anchor_device: LiveDevice::Tb303_1,
            controls,
            last_learned: None,
        }
    }

    /// The Learn panel: the target pickers, the Learn button, the last
    /// learned binding, and the map (every binding, with remove + clear).
    /// `router` is the app's Learn router (in the MIDI input).
    pub fn show(&mut self, ui: &mut Ui, router: &mut MidiRouter) {
        ui.heading("MIDI Learn");
        ui.label("Arm a target, then move a knob or press a button on the controller. CCs 3–10 and 13–17 are the BCD default map — pick another CC.");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.kind, LearnKind::Knob, "Knob");
            ui.selectable_value(&mut self.kind, LearnKind::Button, "Button");
            ui.selectable_value(&mut self.kind, LearnKind::Anchor, "Anchor");
        });
        match self.kind {
            LearnKind::Knob | LearnKind::Button => {
                ui.horizontal(|ui| {
                    let device = self.param_device;
                    ComboBox::from_id_salt("learn device")
                        .selected_text(orb_ui::settings::device_name(device))
                        .show_ui(ui, |ui| {
                            for d in Device::ALL {
                                ui.selectable_value(
                                    &mut self.param_device,
                                    d,
                                    orb_ui::settings::device_name(d),
                                );
                            }
                        });
                    let controls = self
                        .controls
                        .iter()
                        .find(|(d, _)| *d == self.param_device)
                        .map(|(_, cs)| cs.clone())
                        .unwrap_or_default();
                    if !controls.iter().any(|(n, _)| n == &self.param_control) {
                        self.param_control =
                            controls.first().map(|(n, _)| n.clone()).unwrap_or_default();
                    }
                    ComboBox::from_id_salt("learn control")
                        .selected_text(short_name(&self.param_control))
                        .show_ui(ui, |ui| {
                            for (n, _) in &controls {
                                ui.selectable_value(
                                    &mut self.param_control,
                                    n.clone(),
                                    short_name(n),
                                );
                            }
                        });
                });
            }
            LearnKind::Anchor => {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("learn anchor device")
                        .selected_text(live_device_name(self.anchor_device))
                        .show_ui(ui, |ui| {
                            for d in [
                                LiveDevice::Tb303_1,
                                LiveDevice::Tb303_2,
                                LiveDevice::Tr808,
                                LiveDevice::Tr909,
                                LiveDevice::Sampler,
                            ] {
                                ui.selectable_value(
                                    &mut self.anchor_device,
                                    d,
                                    live_device_name(d),
                                );
                            }
                        });
                });
            }
        }
        let armed = router.learn_armed();
        let target = self.learn_target();
        let arming = armed == Some(target);
        if ui
            .button(if arming {
                "Learning… move a control"
            } else {
                "Learn"
            })
            .clicked()
        {
            router.arm_learn(if arming { None } else { Some(target) });
        }
        if let Some(b) = router.last_learned() {
            let text = binding_text(b, &self.controls);
            if self.last_learned.as_deref() != Some(&text) {
                self.last_learned = Some(text);
            }
        }
        if let Some(t) = &self.last_learned {
            ui.label(format!("Last learned: {t}"));
        }
        ui.separator();
        ui.heading("Controller map");
        self.show_map(ui, router);
    }

    /// The transport quick-learn: one Learn button per instance action.
    /// `id` is the performance instance; the transport control takes the
    /// player's deck id (the two are both A/B, converted here).
    pub fn show_transport_learn(&mut self, ui: &mut Ui, router: &mut MidiRouter, id: DeckId) {
        let dj_id = dj_id(id);
        ui.horizontal(|ui| {
            ui.label(format!("Instance {}:", id.name()));
            for (label, control) in [
                ("Play", DjControl::Play(dj_id)),
                ("Cue", DjControl::Cue(dj_id)),
                ("Re-sync", DjControl::Sync(dj_id)),
                ("Tempo", DjControl::Pitch(dj_id)),
                ("Volume", DjControl::Gain(dj_id)),
                ("EQ low", DjControl::EqLow(dj_id)),
                ("EQ mid", DjControl::EqMid(dj_id)),
                ("EQ high", DjControl::EqHigh(dj_id)),
                ("Prev song", DjControl::LoadPrev(dj_id)),
                ("Next song", DjControl::LoadNext(dj_id)),
            ] {
                let target = LearnTarget::Param(LearnedTarget::Dj(control));
                let arming = router.learn_armed() == Some(target);
                let text = if arming {
                    format!("{label}…")
                } else {
                    label.to_string()
                };
                if ui.button(text).clicked() {
                    router.arm_learn(if arming { None } else { Some(target) });
                }
            }
        });
    }

    /// The playlist quick-learn: one Learn button per playlist step
    /// (Elton 10/12: MIDI Learn for the playlist — next/previous).
    /// The steps have no deck: they act on the focused instance.
    pub fn show_playlist_learn(&mut self, ui: &mut Ui, router: &mut MidiRouter) {
        ui.horizontal(|ui| {
            ui.label("Playlist:");
            for (label, control) in [
                ("Next", DjControl::PlaylistNext),
                ("Prev", DjControl::PlaylistPrev),
            ] {
                let target = LearnTarget::Param(LearnedTarget::Dj(control));
                let arming = router.learn_armed() == Some(target);
                let text = if arming {
                    format!("{label}…")
                } else {
                    label.to_string()
                };
                if ui.button(text).clicked() {
                    router.arm_learn(if arming { None } else { Some(target) });
                }
            }
        });
    }

    /// The map: every learned binding, with remove per binding and a
    /// clear-all. The router's map is the source of truth.
    fn show_map(&mut self, ui: &mut Ui, router: &mut MidiRouter) {
        let map = router.learned().clone();
        let mut remove_cc: Option<u8> = None;
        let mut remove_anchor: Option<LiveDevice> = None;
        for (cc, target) in &map.cc {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "CC {cc} → {}",
                    target_text(*target, &self.controls)
                ));
                if ui.button("✕").clicked() {
                    remove_cc = Some(*cc);
                }
            });
        }
        for (i, anchor) in map.anchors.iter().enumerate() {
            if let Some(note) = anchor
                && let Some(device) = live_device_from_index(i)
            {
                ui.horizontal(|ui| {
                    ui.label(format!("{} anchor = note {note}", live_device_name(device)));
                    if ui.button("✕").clicked() {
                        remove_anchor = Some(device);
                    }
                });
            }
        }
        if map.is_empty() {
            ui.label("Nothing learned yet.");
        }
        if let Some(cc) = remove_cc {
            let mut m = map.clone();
            m.cc.retain(|(c, _)| *c != cc);
            router.set_learned(m);
        }
        if let Some(device) = remove_anchor {
            let mut m = map.clone();
            m.anchors[device as usize] = None;
            router.set_learned(m);
        }
        if ui.button("Clear all").clicked() {
            router.clear_learned();
        }
    }

    fn learn_target(&self) -> LearnTarget {
        match self.kind {
            LearnKind::Anchor => LearnTarget::Anchor(self.anchor_device),
            LearnKind::Knob | LearnKind::Button => {
                let ctrl = self
                    .controls
                    .iter()
                    .find(|(d, _)| *d == self.param_device)
                    .and_then(|(_, cs)| cs.iter().find(|(n, _)| n == &self.param_control))
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                match self.kind {
                    LearnKind::Knob => LearnTarget::Param(LearnedTarget::Knob {
                        device: self.param_device,
                        ctrl,
                    }),
                    _ => LearnTarget::Param(LearnedTarget::Button {
                        device: self.param_device,
                        ctrl,
                    }),
                }
            }
        }
    }
}

/// The learnable controls, by device: (device, [(name, ctrl)]), names
/// sorted — the main app's list (`orb_ui::link::controls`), grouped.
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

/// A control id's short name: the part after the device prefix
/// (`tb303_1.cutoff` → `cutoff`).
fn short_name(id: &str) -> &str {
    id.split('.').nth(1).unwrap_or(id)
}

/// A learned target's text: the control's name and its kind.
fn target_text(target: LearnedTarget, controls: &[(Device, Vec<(String, u8)>)]) -> String {
    if let LearnedTarget::Dj(control) = target {
        return format!("{} (transport)", control.name());
    }
    let (device, ctrl, kind) = match target {
        LearnedTarget::Knob { device, ctrl } => (device, ctrl, "knob"),
        LearnedTarget::Button { device, ctrl } => (device, ctrl, "button"),
        LearnedTarget::Dj(_) => unreachable!(),
    };
    let name = controls
        .iter()
        .find(|(d, _)| *d == device)
        .and_then(|(_, cs)| cs.iter().find(|(_, c)| *c == ctrl))
        .map(|(n, _)| short_name(n));
    match name {
        Some(n) => format!("{} {n} ({kind})", orb_ui::settings::device_name(device)),
        None => format!("{}:{ctrl} ({kind})", orb_ui::settings::device_name(device)),
    }
}

/// A binding Learn just made, for the panel's "last learned" field.
fn binding_text(b: LearnedBinding, controls: &[(Device, Vec<(String, u8)>)]) -> String {
    match b {
        LearnedBinding::Cc { cc, target } => format!("CC {cc} → {}", target_text(target, controls)),
        LearnedBinding::Anchor { device, note } => {
            format!("{} anchor = note {note}", live_device_name(device))
        }
    }
}

fn live_device_name(device: LiveDevice) -> &'static str {
    match device {
        LiveDevice::Tb303_1 => "303-1",
        LiveDevice::Tb303_2 => "303-2",
        LiveDevice::Tr808 => "808",
        LiveDevice::Tr909 => "909",
        LiveDevice::Sampler => "Sampler",
    }
}

fn live_device_from_index(i: usize) -> Option<LiveDevice> {
    Some(match i {
        0 => LiveDevice::Tb303_1,
        1 => LiveDevice::Tb303_2,
        2 => LiveDevice::Tr808,
        3 => LiveDevice::Tr909,
        4 => LiveDevice::Sampler,
        _ => return None,
    })
}

/// The learned map, saved as JSON (`learn.json` in the app's data dir).
#[derive(Serialize, Deserialize)]
struct SavedLearn {
    anchors: [Option<u8>; 5],
    cc: Vec<SavedCc>,
}

#[derive(Serialize, Deserialize)]
struct SavedCc {
    cc: u8,
    kind: u8,
    device: u8,
    ctrl: u8,
    dj: Option<String>,
}

/// Save the learned map to `path` (a missing parent is created).
pub fn save_learn(path: &PathBuf, map: &LearnedMap) -> Result<(), String> {
    let saved = SavedLearn {
        anchors: map.anchors,
        cc: map
            .cc
            .iter()
            .map(|(cc, target)| match *target {
                LearnedTarget::Knob { device, ctrl } => SavedCc {
                    cc: *cc,
                    kind: 0,
                    device: device as u8,
                    ctrl,
                    dj: None,
                },
                LearnedTarget::Button { device, ctrl } => SavedCc {
                    cc: *cc,
                    kind: 1,
                    device: device as u8,
                    ctrl,
                    dj: None,
                },
                LearnedTarget::Dj(control) => SavedCc {
                    cc: *cc,
                    kind: 2,
                    device: 0,
                    ctrl: 0,
                    dj: Some(dj_code(control)),
                },
            })
            .collect(),
    };
    let text = serde_json::to_string_pretty(&saved).map_err(|e| format!("learn: {e}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("learn: {e}"))?;
    }
    std::fs::write(path, text).map_err(|e| format!("learn: {e}"))?;
    Ok(())
}

/// Load the learned map from `path` (`None`: no file, or unreadable).
pub fn load_learn(path: &PathBuf) -> Option<LearnedMap> {
    let text = std::fs::read_to_string(path).ok()?;
    let saved: SavedLearn = serde_json::from_str(&text).ok()?;
    let mut map = LearnedMap {
        anchors: saved.anchors,
        ..Default::default()
    };
    for b in saved.cc {
        let target = match b.kind {
            0 => LearnedTarget::Knob {
                device: device_from_u8(b.device)?,
                ctrl: b.ctrl,
            },
            1 => LearnedTarget::Button {
                device: device_from_u8(b.device)?,
                ctrl: b.ctrl,
            },
            2 => LearnedTarget::Dj(dj_from_code(b.dj.as_deref()?)?),
            _ => return None,
        };
        map.bind_cc(b.cc, target);
    }
    Some(map)
}

fn device_from_u8(v: u8) -> Option<Device> {
    Some(match v {
        0 => Device::Mixer,
        1 => Device::Tb303_1,
        2 => Device::Tb303_2,
        3 => Device::Tr808,
        4 => Device::Tr909,
        5 => Device::Delay,
        6 => Device::Distortion,
        7 => Device::Pcf,
        8 => Device::Compressor,
        _ => return None,
    })
}

/// A transport control as a code (`Play:A`, `Pitch:B`, `LoadNext:A`,
/// `PlaylistNext`, `EqLow:A`).
fn dj_code(control: DjControl) -> String {
    let (name, id) = match control {
        DjControl::Play(id) => ("Play", id),
        DjControl::Cue(id) => ("Cue", id),
        DjControl::Sync(id) => ("Sync", id),
        DjControl::Pitch(id) => ("Pitch", id),
        DjControl::Gain(id) => ("Gain", id),
        DjControl::Jog(id) => ("Jog", id),
        DjControl::NudgeBack(id) => ("NudgeBack", id),
        DjControl::NudgeFwd(id) => ("NudgeFwd", id),
        DjControl::LoadPrev(id) => ("LoadPrev", id),
        DjControl::LoadNext(id) => ("LoadNext", id),
        DjControl::EqLow(id) => ("EqLow", id),
        DjControl::EqMid(id) => ("EqMid", id),
        DjControl::EqHigh(id) => ("EqHigh", id),
        DjControl::Xfade => return "Xfade".to_string(),
        DjControl::Master => return "Master".to_string(),
        DjControl::PlaylistNext => return "PlaylistNext".to_string(),
        DjControl::PlaylistPrev => return "PlaylistPrev".to_string(),
    };
    format!("{name}:{}", dj_id_name(id))
}

/// The player's deck id for a performance instance id (both are A/B).
fn dj_id(id: DeckId) -> orb_player::dj::DeckId {
    match id {
        DeckId::A => orb_player::dj::DeckId::A,
        DeckId::B => orb_player::dj::DeckId::B,
    }
}

/// A player's deck id's name (`A`/`B`) — that enum has no `name()`.
fn dj_id_name(id: orb_player::dj::DeckId) -> &'static str {
    match id {
        orb_player::dj::DeckId::A => "A",
        orb_player::dj::DeckId::B => "B",
    }
}

fn dj_from_code(code: &str) -> Option<DjControl> {
    if code == "Xfade" {
        return Some(DjControl::Xfade);
    }
    if code == "Master" {
        return Some(DjControl::Master);
    }
    if code == "PlaylistNext" {
        return Some(DjControl::PlaylistNext);
    }
    if code == "PlaylistPrev" {
        return Some(DjControl::PlaylistPrev);
    }
    let (name, id) = code.split_once(':')?;
    let id = match id {
        "A" => orb_player::dj::DeckId::A,
        "B" => orb_player::dj::DeckId::B,
        _ => return None,
    };
    Some(match name {
        "Play" => DjControl::Play(id),
        "Cue" => DjControl::Cue(id),
        "Sync" => DjControl::Sync(id),
        "Pitch" => DjControl::Pitch(id),
        "Gain" => DjControl::Gain(id),
        "Jog" => DjControl::Jog(id),
        "NudgeBack" => DjControl::NudgeBack(id),
        "NudgeFwd" => DjControl::NudgeFwd(id),
        "LoadPrev" => DjControl::LoadPrev(id),
        "LoadNext" => DjControl::LoadNext(id),
        "EqLow" => DjControl::EqLow(id),
        "EqMid" => DjControl::EqMid(id),
        "EqHigh" => DjControl::EqHigh(id),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::midi::LearnedTarget;

    #[test]
    fn learn_round_trips_through_learn_json() {
        // the map persists (Elton, 10/12 12:53: MIDI Learn must stay):
        // a knob binding and a transport binding survive a save/load
        let mut map = LearnedMap::default();
        map.bind_cc(
            20,
            LearnedTarget::Knob {
                device: Device::Tb303_1,
                ctrl: 3,
            },
        );
        map.bind_cc(
            21,
            LearnedTarget::Dj(DjControl::Play(orb_player::dj::DeckId::A)),
        );
        let path = std::env::temp_dir().join("live-pa-learn-roundtrip.json");
        save_learn(&path, &map).expect("save");
        let back = load_learn(&path).expect("load");
        assert_eq!(back.cc, map.cc);
        assert_eq!(back.anchors, map.anchors);
        let _ = std::fs::remove_file(&path);
    }
}
