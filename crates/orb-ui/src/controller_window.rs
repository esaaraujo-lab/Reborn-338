//! Options > Controladora: the scanner, the guided map test and
//! the automatic map generator (Elton, 11/12 23:20 + 23:37).
//!
//! Standalone/Live PA own the ports: the scanner lists every
//! connected MIDI device, identifies it against the library index
//! and downloads/caches its map; a found map can be tested control
//! by control, and a problem (or an unknown device) opens the
//! generator, which asks the user to move each control and builds
//! a `reborn-controller-map` v1 file — saved in the profile/
//! instance, exportable, importable anywhere.
//!
//! The plugin has no device identity (VST3): the same window lists
//! the library for manual selection, shows the actions with no
//! plugin function, and the generator/test capture host MIDI.

use std::sync::mpsc::{Receiver, channel};

use egui::{self, Context, Key, Modifiers};
use orb_controllers::generate::{Generator, MapTest, Scanned, export, import, scan};
use orb_controllers::{ControllerMap, Index, MidiMessage};

use crate::app::App;

pub const TITLE: &str = "Controladora";

enum Mode {
    Scan,
    Test(Box<MapTest>, Box<ControllerMap>),
    Generate(Box<Generator>),
}

type IndexLoad = Receiver<Option<(Index, Vec<Scanned>)>>;

/// The window's state (one per App).
pub struct ControllerUi {
    mode: Mode,
    search: String,
    scanned: Vec<Scanned>,
    index: Option<Index>,
    loading: Option<IndexLoad>,
    downloading: Option<Receiver<Option<ControllerMap>>>,
    message: Option<String>,
    /// The map being tested/generated for this port name.
    device_name: String,
    pending_test: bool,
}

impl Default for ControllerUi {
    fn default() -> Self {
        Self {
            mode: Mode::Scan,
            search: String::new(),
            scanned: Vec::new(),
            index: None,
            loading: None,
            downloading: None,
            message: None,
            device_name: String::new(),
            pending_test: false,
        }
    }
}

fn load_index_and_scan(ports: Vec<String>) -> Receiver<Option<(Index, Vec<Scanned>)>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let out = orb_controllers::fetch::load_default(&crate::controllers::cache_dir())
            .ok()
            .map(|library| {
                let scanned = scan(&ports, &library.index);
                (library.index, scanned)
            });
        let _ = tx.send(out);
    });
    rx
}

fn download_map(id: String) -> Receiver<Option<ControllerMap>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let out = orb_controllers::fetch::load_default(&crate::controllers::cache_dir())
            .ok()
            .and_then(|library| {
                let entry = library.index.maps.iter().find(|e| e.id == id)?.clone();
                library.load_map(&entry).ok()
            });
        let _ = tx.send(out);
    });
    rx
}

/// The actions of a map with no plugin function, named for the
/// editor list (never guessed): transport/load/macro/studio and
/// the B side, plus unbound hardware.
pub fn no_function_in_plugin(map: &ControllerMap) -> Vec<String> {
    let mut out = Vec::new();
    for c in &map.controls {
        let why = match &c.target {
            None if c.sets_modifier.is_none() => Some("sem vínculo (Learn)"),
            Some(t) if t.instance == orb_controllers::Instance::B => {
                Some("lado B (sem função no plugin)")
            }
            Some(t)
                if t.function.starts_with("transport.")
                    || t.function.starts_with("instance.load")
                    || t.function == "instance.focus"
                    || t.function == "live_transpose_latch"
                    || t.function == "macro" =>
            {
                Some("sem função no plugin")
            }
            _ => None,
        };
        if let Some(why) = why {
            out.push(format!("{} — {why}", c.label));
        }
    }
    out
}

impl App {
    pub fn show_controller(&mut self) {
        if !self.controller_open {
            self.controller_serial += 1;
        } else {
            self.raise_window(self.controller_id());
        }
        self.controller_open = true;
        if self.controller_ui.index.is_none() && self.controller_ui.loading.is_none() {
            self.controller_scan();
        }
    }

    pub fn controller_id(&self) -> egui::Id {
        egui::Id::unique(("orb_controller_window", self.controller_serial))
    }

    fn controller_scan(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        let ports = crate::midi::MidiRuntime::input_ports();
        #[cfg(target_arch = "wasm32")]
        let ports = Vec::new();
        self.controller_ui.loading = Some(load_index_and_scan(ports));
    }

    fn controller_apply(&mut self, map: &ControllerMap) {
        let json = export(map);
        let sha = {
            use sha2::{Digest, Sha256};
            Sha256::digest(json.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        if self.is_plugin() {
            if let Some(e) = self.embed() {
                e.set_controller(Some((map.id.clone(), map.name.clone(), sha, json)));
            }
        } else {
            // Saved in the profile/instance; applied at once.
            let mut s = self.settings.midi.clone();
            s.controller_json = Some(json);
            self.settings.set_midi(s);
            let _ = self.settings.save();
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(m) = self.midi.as_mut() {
                m.set_profile_map(Some(map.clone()));
            }
        }
        self.controller_ui.message = Some(format!("Mapa aplicado e salvo: {}", map.name));
    }

    fn controller_capture(&mut self, on: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(m) = self.midi.as_mut() {
            m.set_capture(on);
        }
        if let Some(e) = self.embed() {
            e.set_controller_capture(on);
        }
    }

    fn controller_captured(&mut self) -> Vec<MidiMessage> {
        let mut bytes = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(m) = self.midi.as_mut() {
            bytes.extend(m.take_captured());
        }
        if let Some(e) = self.embed() {
            bytes.extend(e.take_controller_captured());
        }
        bytes.iter().filter_map(|b| MidiMessage::parse(b)).collect()
    }

    pub fn controller_ui(&mut self, ctx: &Context) {
        if !self.controller_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.controller_open = false;
            self.controller_capture(false);
            return;
        }
        // Poll the workers.
        if let Some(rx) = &self.controller_ui.loading
            && let Ok(answer) = rx.try_recv()
        {
            self.controller_ui.loading = None;
            match answer {
                Some((index, scanned)) => {
                    self.controller_ui.index = Some(index);
                    self.controller_ui.scanned = scanned;
                }
                None => {
                    self.controller_ui.message =
                        Some("Biblioteca inacessível (sem rede e sem cache).".into())
                }
            }
        }
        if let Some(rx) = &self.controller_ui.downloading
            && let Ok(answer) = rx.try_recv()
        {
            self.controller_ui.downloading = None;
            match answer {
                Some(map) if self.controller_ui.pending_test => {
                    self.controller_ui.pending_test = false;
                    self.controller_ui.mode =
                        Mode::Test(Box::new(MapTest::new(&map, 8)), Box::new(map));
                    self.controller_capture(true);
                }
                Some(map) => self.controller_apply(&map),
                None => {
                    self.controller_ui.message =
                        Some("Não consegui baixar o mapa (hash/rede).".into())
                }
            }
        }
        // Guided test / generator capture.
        let captured = self.controller_captured();
        for msg in captured {
            match &mut self.controller_ui.mode {
                Mode::Test(test, _) => {
                    test.feed(msg);
                }
                Mode::Generate(generator) => {
                    if let Err(e) = generator.feed(msg) {
                        self.controller_ui.message = Some(e);
                    }
                }
                Mode::Scan => {}
            }
        }

        let mut open = true;
        let screen = ctx.content_rect();
        let mut action: Option<Action> = None;
        egui::Window::new(TITLE)
            .id(self.controller_id())
            .open(&mut open)
            .collapsible(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .max_width((screen.width() - 40.0).max(300.0))
            .max_height((screen.height() - 40.0).max(200.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.controller_body(ui, &mut action);
                });
            });
        if let Some(action) = action {
            self.controller_action(action);
        }
        if !open {
            self.controller_open = false;
            self.controller_capture(false);
        }
    }

    fn controller_body(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        if let Some(m) = &self.controller_ui.message {
            ui.label(m);
            ui.separator();
        }
        match &mut self.controller_ui.mode {
            Mode::Scan => self.scan_body(ui, action),
            Mode::Test(test, map) => {
                ui.heading(format!("Testando o mapa {}", map.name));
                if test.done() {
                    ui.label(format!(
                        "Teste: {} passaram, {} falharam.",
                        test.passed.len(),
                        test.failed.len()
                    ));
                    if !test.failed.is_empty() && ui.button("Gerar mapa novo (corrigir)").clicked()
                    {
                        *action = Some(Action::Generate);
                    }
                    if ui.button("Voltar").clicked() {
                        *action = Some(Action::Back);
                    }
                } else if let Some(c) = test.current() {
                    ui.label(format!("Mova/aperte: {}", c.label));
                    if ui.button("Não responde / está errado").clicked() {
                        test.fail_current();
                    }
                    if ui.button("Cancelar teste").clicked() {
                        *action = Some(Action::Back);
                    }
                }
            }
            Mode::Generate(generator) => {
                let (at, total) = generator.progress();
                ui.heading("Gerando o mapa");
                ui.label(format!(
                    "Passo {} de {total} — {} vinculados",
                    at + 1,
                    generator.bound()
                ));
                match generator.current() {
                    Some(step) => {
                        ui.label(format!("Mova/aperte: {}", step.label));
                        if ui.button("Pular").clicked() {
                            generator.skip();
                        }
                    }
                    None => {
                        ui.label("Pronto. Salvar aplica o mapa e guarda na instância/perfil.");
                    }
                }
                if ui.button("Salvar mapa gerado").clicked() {
                    *action = Some(Action::FinishGenerate);
                }
                if ui.button("Cancelar").clicked() {
                    *action = Some(Action::Back);
                }
            }
        }
    }

    fn scan_body(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        let plugin = self.is_plugin();
        if plugin {
            let name = self.plugin.as_ref().and_then(|p| p.embed.controller_name());
            ui.label(match name {
                Some(n) => format!("Mapa escolhido: {n}"),
                None => "Nenhum mapa escolhido (o host não diz qual é o dispositivo).".into(),
            });
            if ui.button("Remover mapa").clicked() {
                *action = Some(Action::Clear);
            }
            // The chosen map's actions with no plugin function,
            // named instead of guessed (transport/load/macro/
            // transpose latch and the B side).
            if let Some(json) = self.plugin.as_ref().and_then(|p| p.embed.controller_json())
                && let Ok(map) = ControllerMap::from_json(&json)
            {
                let no_function = no_function_in_plugin(&map);
                if !no_function.is_empty() {
                    ui.separator();
                    ui.heading("Sem função no plugin");
                    for line in no_function {
                        ui.label(line);
                    }
                }
            }
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(m) = self.midi.as_ref() {
                ui.label(m.controller_status());
            }
            ui.heading("Dispositivos conectados");
            if self.controller_ui.scanned.is_empty() {
                ui.label("Nenhum dispositivo MIDI encontrado.");
            }
            for s in self.controller_ui.scanned.clone() {
                ui.horizontal(|ui| {
                    ui.label(&s.port);
                    match &s.map_name {
                        Some(name) => {
                            ui.label(format!("— mapa: {name}"));
                            if ui.button("Usar").clicked() {
                                *action = Some(Action::Download(s.map_id.clone().unwrap()));
                            }
                            if ui.button("Testar").clicked() {
                                *action = Some(Action::Test(s.clone()));
                            }
                        }
                        None => {
                            ui.label("— desconhecido");
                            if ui.button("Gerar mapa").clicked() {
                                *action = Some(Action::GenerateFor(s.port.clone()));
                            }
                        }
                    }
                });
            }
            if ui.button("Escanear de novo").clicked() {
                *action = Some(Action::Scan);
            }
        }
        ui.separator();
        ui.heading("Biblioteca de mapas");
        ui.horizontal(|ui| {
            ui.label("Buscar:");
            ui.text_edit_singleline(&mut self.controller_ui.search);
        });
        if self.controller_ui.loading.is_some() {
            ui.label("Carregando a biblioteca…");
        }
        if let Some(index) = &self.controller_ui.index {
            let search = self.controller_ui.search.to_lowercase();
            let mut shown = 0;
            for entry in &index.maps {
                if !search.is_empty()
                    && !entry.name.to_lowercase().contains(&search)
                    && !entry.id.contains(&search)
                {
                    continue;
                }
                shown += 1;
                if shown > 40 {
                    ui.label("… refine a busca");
                    break;
                }
                ui.horizontal(|ui| {
                    ui.label(&entry.name);
                    if ui.button("Usar este mapa").clicked() {
                        *action = Some(Action::Download(entry.id.clone()));
                    }
                });
            }
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Importar mapa (.json)…").clicked() {
                *action = Some(Action::Import);
            }
            if ui.button("Gerar mapa novo").clicked() {
                *action = Some(Action::Generate);
            }
        });
    }

    fn controller_action(&mut self, action: Action) {
        match action {
            Action::Scan => self.controller_scan(),
            Action::Download(id) => {
                self.controller_ui.downloading = Some(download_map(id));
            }
            Action::Clear => {
                if let Some(e) = self.embed() {
                    e.set_controller(None);
                }
                self.controller_ui.message = Some("Mapa removido.".into());
            }
            Action::Test(scanned) => {
                self.controller_ui.device_name = scanned.port.clone();
                if let Some(id) = scanned.map_id {
                    self.controller_ui.pending_test = true;
                    self.controller_ui.downloading = Some(download_map(id));
                }
            }
            Action::Generate => {
                let name = if self.controller_ui.device_name.is_empty() {
                    "Controladora".to_string()
                } else {
                    self.controller_ui.device_name.clone()
                };
                self.controller_ui.mode = Mode::Generate(Box::new(Generator::new(name)));
                self.controller_capture(true);
            }
            Action::GenerateFor(port) => {
                self.controller_ui.device_name = port.clone();
                self.controller_ui.mode = Mode::Generate(Box::new(Generator::new(port)));
                self.controller_capture(true);
            }
            Action::FinishGenerate => {
                let mode = std::mem::replace(&mut self.controller_ui.mode, Mode::Scan);
                self.controller_capture(false);
                if let Mode::Generate(generator) = mode {
                    let generator = *generator;
                    match generator.finish() {
                        Ok(map) => {
                            self.controller_apply(&map);
                            // Offer the file: export next to the
                            // cache so the user can keep/share it
                            // (nothing is sent anywhere).
                            let dir = crate::controllers::cache_dir();
                            let _ = std::fs::create_dir_all(&dir);
                            let path = dir.join(format!("{}.json", map.id));
                            if std::fs::write(&path, export(&map)).is_ok() {
                                self.controller_ui.message = Some(format!(
                                    "Mapa gerado, aplicado e salvo. Arquivo: {}",
                                    path.display()
                                ));
                            }
                        }
                        Err(e) => {
                            self.controller_ui.message = Some(format!("Mapa gerado inválido: {e}"))
                        }
                    }
                }
            }
            Action::Import => {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Mapa de controladora", &["json"])
                    .pick_file()
                {
                    match std::fs::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|t| import(&t))
                    {
                        Ok(map) => self.controller_apply(&map),
                        Err(e) => {
                            self.controller_ui.message = Some(format!("Importar falhou: {e}"))
                        }
                    }
                }
            }
            Action::Back => {
                self.controller_ui.mode = Mode::Scan;
                self.controller_capture(false);
            }
        }
    }
}

enum Action {
    Scan,
    Download(String),
    Clear,
    Test(Scanned),
    Generate,
    GenerateFor(String),
    FinishGenerate,
    Import,
    Back,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_function_list_names_transport_load_macro_and_b_side() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../controllers/maps/behringer-bcd3000-reborn.json");
        let map = ControllerMap::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let list = no_function_in_plugin(&map);
        assert!(!list.is_empty(), "the ideal map has no-function actions");
        assert!(
            list.iter().any(|l| l.contains("lado B")),
            "B side named: {list:?}"
        );
        assert!(
            list.iter()
                .all(|l| l.contains("sem função") || l.contains("sem vínculo")),
            "every line says why: {list:?}"
        );
    }
}
