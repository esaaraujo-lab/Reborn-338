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
//! The plugin has no device identity (VST3): it never enumerates
//! ports, so no badge, no pre-selection and no device test there;
//! the same window lists the library for manual selection, shows
//! the actions with no plugin function, and the generator captures
//! host MIDI.
//!
//! Item 6 (13/12): the dialog carries its own light palette in
//! every app (the standalone/plugin chrome is dark, which made
//! this window near-black with weak text), every text/background
//! pair measures at least 4.5:1 (WCAG, tested below), the whole
//! row is the click target, the selected row is marked by border,
//! fill and a marker (never color alone), a map that matches a
//! connected device wears the badge "casou com seu dispositivo",
//! both lists show counters, and credit/license/confidence are
//! visible per map — the actions live once, in the detail panel
//! under the lists, not repeated on every row. Rows take keyboard
//! focus (Tab) with a visible ring and Enter/Space activation;
//! the web note says recognition is standalone/Live PA only and
//! the plugin choice is manual.

use std::sync::mpsc::{Receiver, channel};

use egui::{self, Align2, Context, FontId, Key, Modifiers, Sense, Stroke, Vec2};
use orb_controllers::generate::{Generator, MapTest, Scanned, export, import, scan};
use orb_controllers::{Confidence, ControllerMap, Index, IndexEntry, MidiMessage};

use crate::app::App;

pub const TITLE: &str = "Controladora";

/// The badge on a map that matches a connected device.
pub const BADGE: &str = "casou com seu dispositivo";

/// The web note: no MIDI ports in the browser, and recognition
/// is standalone/Live PA only — the plugin never identifies the
/// device (no identity in VST3), there the map is chosen by hand.
pub const WEB_NOTE: &str = "Na web não há acesso às portas MIDI: a biblioteca abaixo \
     é para consulta; o reconhecimento do dispositivo é no \
     standalone e no Live PA; no plugin, a escolha do mapa é manual.";

// The dialog palette (item 6): the Live PA cream, in every app, so
// the window reads the same in standalone, Live PA and plugin.
// Every foreground below is measured against every background it
// can sit on in `palette_contrast_is_at_least_4_5`.
mod palette {
    use egui::Color32;

    pub const BG: Color32 = Color32::from_rgb(0xf2, 0xee, 0xe2);
    pub const INK: Color32 = Color32::from_rgb(0x26, 0x22, 0x1a);
    pub const MUTED: Color32 = Color32::from_rgb(0x57, 0x50, 0x3f);
    pub const ACCENT: Color32 = Color32::from_rgb(0x7a, 0x3e, 0x00);
    pub const WARN: Color32 = Color32::from_rgb(0x8c, 0x2b, 0x12);
    pub const SELECTED: Color32 = Color32::from_rgb(0xe6, 0xdc, 0xbf);
    pub const HOVER: Color32 = Color32::from_rgb(0xea, 0xe2, 0xcf);
    pub const BUTTON: Color32 = Color32::from_rgb(0xe0, 0xd6, 0xba);
    pub const FIELD: Color32 = Color32::from_rgb(0xff, 0xfc, 0xf4);
    pub const BADGE_BG: Color32 = Color32::from_rgb(0x1f, 0x5c, 0x2e);
    pub const BADGE_FG: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    /// Decorative row divider (carries no text).
    pub const LINE: Color32 = Color32::from_rgb(0xb8, 0xab, 0x8c);
}
use palette as pal;

/// WCAG 2.x relative-luminance contrast ratio of two colors
/// (the palette gate below; not needed at runtime).
#[cfg(test)]
fn contrast_ratio(a: egui::Color32, b: egui::Color32) -> f32 {
    fn luminance(c: egui::Color32) -> f32 {
        fn channel(v: u8) -> f32 {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Confidence in Portuguese, as shown on every row and detail.
fn confidence_label(c: Confidence) -> &'static str {
    match c {
        Confidence::Verified => "verificado",
        Confidence::Community => "comunidade",
        Confidence::Unverified => "não verificado",
    }
}

/// One library row's second line: controls, confidence, license
/// and credit, visible without opening the map. The license comes
/// before the credit: credits run long (203 of 205 over 55 chars),
/// so the row's ellipsis must cut the credit's tail, never the
/// license or the confidence. An older index (no credit/license
/// fields) says so instead of inventing them.
fn entry_subtitle(entry: &IndexEntry) -> String {
    let mut parts = vec![
        format!("{} controles", entry.controls),
        confidence_label(entry.confidence).to_string(),
    ];
    if !entry.license.is_empty() {
        parts.push(entry.license.clone());
    }
    if !entry.credit.is_empty() {
        parts.push(format!("crédito: {}", entry.credit));
    }
    if entry.credit.is_empty() && entry.license.is_empty() {
        parts.push("crédito/licença no arquivo do mapa".into());
    }
    parts.join(" · ")
}

/// The search matches name, id, manufacturer and model.
fn entry_matches(entry: &IndexEntry, search: &str) -> bool {
    search.is_empty()
        || entry.name.to_lowercase().contains(search)
        || entry.id.contains(search)
        || entry.manufacturer.to_lowercase().contains(search)
        || entry.model.to_lowercase().contains(search)
}

/// The ports to scan. The plugin has no device identity (VST3):
/// it never enumerates ports, so it can never badge, pre-select
/// or offer a device test — manual selection only.
fn scan_ports(plugin: bool, enumerate: impl FnOnce() -> Vec<String>) -> Vec<String> {
    if plugin { Vec::new() } else { enumerate() }
}

/// The map ids that matched a connected device: those rows (and
/// the detail) wear the badge. Never in the plugin, even if a
/// stale scan somehow carries a match.
fn matched_ids(plugin: bool, scanned: &[Scanned]) -> Vec<String> {
    if plugin {
        return Vec::new();
    }
    scanned.iter().filter_map(|s| s.map_id.clone()).collect()
}

/// The map pre-selected when the library loads: the one that
/// matched a connected device. Never in the plugin.
fn preselected(plugin: bool, scanned: &[Scanned]) -> Option<Selection> {
    if plugin {
        return None;
    }
    scanned
        .iter()
        .find_map(|s| s.map_id.clone())
        .map(Selection::Map)
}

/// The connected device behind a map, for the guided test button.
/// Never in the plugin (the host owns the device there).
fn device_for(plugin: bool, scanned: &[Scanned], id: &str) -> Option<Scanned> {
    if plugin {
        return None;
    }
    scanned
        .iter()
        .find(|s| s.map_id.as_deref() == Some(id))
        .cloned()
}

/// "X de Y mapas" — the library counter (with the shown cap named
/// when the list is truncated).
fn library_counter(found: usize, total: usize, shown: usize) -> String {
    if shown < found {
        format!("{found} de {total} mapas — mostrando {shown}, refine a busca")
    } else if found == total {
        format!("{total} mapas")
    } else {
        format!("{found} de {total} mapas")
    }
}

/// Paint the dialog palette over whatever chrome the app uses.
fn style(ui: &mut egui::Ui) {
    let v = ui.visuals_mut();
    v.override_text_color = Some(pal::INK);
    v.window_fill = pal::BG;
    v.panel_fill = pal::BG;
    v.extreme_bg_color = pal::FIELD;
    v.selection.bg_fill = pal::SELECTED;
    v.selection.stroke = Stroke::new(1.0, pal::ACCENT);
    v.hyperlink_color = pal::ACCENT;
    v.warn_fg_color = pal::WARN;
    v.error_fg_color = pal::WARN;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.fg_stroke = Stroke::new(1.0, pal::INK);
        w.bg_stroke = Stroke::new(1.0, pal::LINE);
    }
    v.widgets.inactive.weak_bg_fill = pal::BUTTON;
    v.widgets.inactive.bg_fill = pal::BUTTON;
    v.widgets.hovered.weak_bg_fill = pal::HOVER;
    v.widgets.hovered.bg_fill = pal::HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, pal::ACCENT);
    v.widgets.active.weak_bg_fill = pal::SELECTED;
    v.widgets.active.bg_fill = pal::SELECTED;
    v.widgets.active.bg_stroke = Stroke::new(2.0, pal::ACCENT);
    v.widgets.noninteractive.weak_bg_fill = pal::BG;
    v.widgets.noninteractive.bg_fill = pal::BG;
}

/// One full-width clickable row: title, subtitle and the optional
/// badge. The whole row is the target (44+ px tall); selection is
/// border + fill + marker, never color alone. `Sense::click` is
/// focusable, so Tab reaches the row and Enter/Space activate it
/// (egui turns that into `clicked()`); keyboard focus is visible
/// as an accent ring outside the row, distinct from the selected
/// border inside it.
fn row(
    ui: &mut egui::Ui,
    selected: bool,
    title: &str,
    subtitle: &str,
    badge: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click());
    // Room for the focus ring just outside the row (the 4px gap
    // between rows absorbs it; the layout does not move).
    let painter = ui.painter_at(rect.expand(3.0));
    let fill = if selected {
        pal::SELECTED
    } else if response.hovered() || response.has_focus() {
        pal::HOVER
    } else {
        pal::BG
    };
    painter.rect_filled(rect, 4.0, fill);
    let (stroke_w, stroke_c) = if selected {
        (2.0, pal::ACCENT)
    } else {
        (1.0, pal::LINE)
    };
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(stroke_w, stroke_c),
        egui::StrokeKind::Inside,
    );
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            6.0,
            Stroke::new(2.0, pal::ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    let inner = rect.shrink2(Vec2::new(10.0, 5.0));
    let mut text_width = inner.width();
    if badge {
        let galley =
            painter.layout_no_wrap(BADGE.to_string(), FontId::proportional(12.0), pal::BADGE_FG);
        let pill = egui::Rect::from_min_size(
            egui::pos2(
                inner.right() - galley.size().x - 16.0,
                inner.center().y - 11.0,
            ),
            Vec2::new(galley.size().x + 16.0, 22.0),
        );
        painter.rect_filled(pill, 11.0, pal::BADGE_BG);
        painter.galley(pill.min + Vec2::new(8.0, 4.0), galley, pal::BADGE_FG);
        text_width -= pill.width() + 8.0;
    }
    let marker = if selected { "▸ " } else { "" };
    // One line each, ellipsized: a long credit must not wrap into
    // the next row (the detail panel shows it in full).
    let title_galley = ellipsized(
        &painter,
        &format!("{marker}{title}"),
        FontId::proportional(15.0),
        pal::INK,
        text_width,
    );
    painter.galley(inner.min, title_galley, pal::INK);
    let sub_galley = ellipsized(
        &painter,
        subtitle,
        FontId::proportional(12.0),
        pal::MUTED,
        text_width,
    );
    painter.galley(
        egui::pos2(inner.left(), inner.bottom() - sub_galley.size().y),
        sub_galley,
        pal::MUTED,
    );
    response
}

/// `text` on one line, cut with "…" to fit `max_width`.
fn ellipsized(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: egui::Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let full = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    if full.size().x <= max_width {
        return full;
    }
    let mut cut: String = text.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let galley = painter.layout_no_wrap(format!("{cut}…"), font.clone(), color);
        if galley.size().x <= max_width {
            return galley;
        }
    }
    painter.layout_no_wrap("…".into(), font, color)
}

enum Mode {
    Scan,
    Test(Box<MapTest>, Box<ControllerMap>),
    Generate(Box<Generator>),
}

/// What the detail panel is about: a library map, or a connected
/// device the library does not know.
#[derive(Clone, PartialEq)]
enum Selection {
    Map(String),
    UnknownPort(String),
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
    selected: Option<Selection>,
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
            selected: None,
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
        // The plugin never enumerates ports (no device identity
        // in VST3): it only loads the library for manual choice.
        #[cfg(not(target_arch = "wasm32"))]
        let ports = scan_ports(self.is_plugin(), crate::midi::MidiRuntime::input_ports);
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
                    // Pre-select the map that matched a connected
                    // device, so the badge and the detail agree.
                    // Never in the plugin: no scan, no badge, no
                    // pre-selection, and any stale scan is dropped.
                    let plugin = self.is_plugin();
                    if self.controller_ui.selected.is_none() {
                        self.controller_ui.selected = preselected(plugin, &scanned);
                    }
                    self.controller_ui.index = Some(index);
                    self.controller_ui.scanned = if plugin { Vec::new() } else { scanned };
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
        let frame = egui::Frame::new()
            .fill(pal::BG)
            .stroke(Stroke::new(1.0, pal::LINE))
            .inner_margin(egui::Margin::same(12))
            .corner_radius(6.0);
        egui::Window::new(TITLE)
            .id(self.controller_id())
            .open(&mut open)
            // Own header below: egui's title bar keeps the app's
            // dark chrome, which is the near-black this dialog
            // must not have.
            .title_bar(false)
            .collapsible(false)
            .frame(frame)
            .pivot(Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .constrain(true)
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
            .default_width(580.0)
            .default_height(760.0)
            .max_width((screen.width() - 40.0).max(300.0))
            .max_height((screen.height() - 40.0).max(200.0))
            .show(ctx, |ui| {
                style(ui);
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
        ui.horizontal(|ui| {
            ui.heading(TITLE);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Fechar ✕").clicked() {
                    *action = Some(Action::Close);
                }
            });
        });
        ui.separator();
        if let Some(m) = &self.controller_ui.message {
            ui.label(egui::RichText::new(m).strong().color(pal::INK));
            ui.separator();
        }
        match &mut self.controller_ui.mode {
            Mode::Scan => self.scan_body(ui, action),
            Mode::Test(test, map) => {
                ui.heading(format!("Testando o mapa {}", map.name));
                ui.label(format!(
                    "Fonte: {} · crédito: {} · {} · {}",
                    map.source.name,
                    map.source.credit,
                    map.source.license,
                    confidence_label(map.source.confidence)
                ));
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
        // Map ids that matched a connected device (the badge);
        // always empty in the plugin.
        let matched = matched_ids(plugin, &self.controller_ui.scanned);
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
                    ui.heading(format!("Sem função no plugin ({})", no_function.len()));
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
            #[cfg(target_arch = "wasm32")]
            ui.label(WEB_NOTE);
            let n = self.controller_ui.scanned.len();
            ui.heading(format!("Dispositivos conectados ({n})"));
            if n == 0 {
                ui.label("Nenhum dispositivo MIDI encontrado.");
            }
            for s in self.controller_ui.scanned.clone() {
                let (selection, subtitle, badge) = match (&s.map_id, &s.map_name) {
                    (Some(id), Some(name)) => {
                        (Selection::Map(id.clone()), format!("mapa: {name}"), true)
                    }
                    _ => (
                        Selection::UnknownPort(s.port.clone()),
                        "desconhecido — toque para gerar o mapa".into(),
                        false,
                    ),
                };
                let selected = self.controller_ui.selected.as_ref() == Some(&selection);
                let response = row(ui, selected, &s.port, &subtitle, badge);
                if response.clicked() {
                    self.controller_ui.selected = Some(selection);
                }
                ui.add_space(4.0);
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
            let found: Vec<&IndexEntry> = index
                .maps
                .iter()
                .filter(|e| entry_matches(e, &search))
                .collect();
            let shown = found.len().min(40);
            ui.label(
                egui::RichText::new(library_counter(found.len(), index.maps.len(), shown))
                    .color(pal::MUTED),
            );
            ui.label(
                egui::RichText::new("Toque numa linha para ver o detalhe; duplo toque usa o mapa.")
                    .color(pal::MUTED),
            );
            // The rows scroll in their own area, so the detail
            // panel below stays in reach (it used to sit after
            // forty rows).
            let current = self.controller_ui.selected.clone();
            let mut clicked: Option<Selection> = None;
            let mut use_now: Option<String> = None;
            egui::ScrollArea::vertical()
                .id_salt("controller_library_rows")
                .max_height(280.0)
                .show(ui, |ui| {
                    for entry in found.iter().take(40) {
                        let selection = Selection::Map(entry.id.clone());
                        let selected = current.as_ref() == Some(&selection);
                        let response = row(
                            ui,
                            selected,
                            &entry.name,
                            &entry_subtitle(entry),
                            matched.contains(&entry.id),
                        );
                        if response.double_clicked() {
                            clicked = Some(selection);
                            use_now = Some(entry.id.clone());
                        } else if response.clicked() {
                            clicked = Some(selection);
                        }
                        ui.add_space(4.0);
                    }
                });
            if let Some(selection) = clicked {
                self.controller_ui.selected = Some(selection);
            }
            if let Some(id) = use_now {
                *action = Some(Action::Download(id));
            }
        }
        // The detail panel: the one place the actions live.
        if let Some(selection) = self.controller_ui.selected.clone() {
            ui.separator();
            match &selection {
                Selection::Map(id) => {
                    if let Some(entry) = self
                        .controller_ui
                        .index
                        .as_ref()
                        .and_then(|i| i.maps.iter().find(|e| &e.id == id))
                        .cloned()
                    {
                        self.map_detail(ui, action, &entry, matched.contains(id));
                    }
                }
                Selection::UnknownPort(port) => {
                    ui.heading(port);
                    ui.label(
                        "Dispositivo desconhecido: ele toca no genérico + Learn, \
                         ou você gera o mapa dele movendo cada controle.",
                    );
                    if ui.button("Gerar mapa deste dispositivo").clicked() {
                        *action = Some(Action::GenerateFor(port.clone()));
                    }
                }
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

    /// The selected map in full: identity, credit/license/
    /// confidence, and the actions (once, not per row).
    fn map_detail(
        &mut self,
        ui: &mut egui::Ui,
        action: &mut Option<Action>,
        entry: &IndexEntry,
        badge: bool,
    ) {
        ui.horizontal(|ui| {
            ui.heading(&entry.name);
            if badge {
                egui::Frame::new()
                    .fill(pal::BADGE_BG)
                    .corner_radius(11.0)
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(BADGE).color(pal::BADGE_FG).size(12.0));
                    });
            }
        });
        ui.label(format!(
            "{} {} · {} controles · confiança: {}",
            entry.manufacturer,
            entry.model,
            entry.controls,
            confidence_label(entry.confidence)
        ));
        if entry.credit.is_empty() && entry.license.is_empty() {
            ui.label("Crédito e licença estão no arquivo do mapa.");
        } else {
            ui.label(format!(
                "Fonte: {} · crédito: {} · licença: {}",
                entry.source_name, entry.credit, entry.license
            ));
        }
        // The guided device test exists only where the app owns
        // the ports; the plugin never offers it.
        let device = device_for(
            self.is_plugin(),
            &self.controller_ui.scanned,
            entry.id.as_str(),
        );
        ui.horizontal(|ui| {
            if ui.button("Usar este mapa").clicked() {
                *action = Some(Action::Download(entry.id.clone()));
            }
            if let Some(scanned) = device
                && ui.button("Testar no dispositivo").clicked()
            {
                *action = Some(Action::Test(scanned));
            }
        });
        if self.controller_ui.downloading.is_some() {
            ui.label("Baixando o mapa…");
        }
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
                if self.is_plugin() {
                    // No device test in the plugin, even if the
                    // action somehow fires there.
                    return;
                }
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
                #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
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
            Action::Close => {
                self.controller_open = false;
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
    Close,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> IndexEntry {
        IndexEntry {
            id: "behringer-bcd3000-reborn".into(),
            name: "Behringer BCD3000 (Reborn)".into(),
            manufacturer: "Behringer".into(),
            model: "BCD3000".into(),
            kind: orb_controllers::DeviceKind::Controller,
            port_patterns: vec!["bcd3000".into()],
            priority: 0,
            file: "maps/behringer-bcd3000-reborn.json".into(),
            sha256: "0".repeat(64),
            controls: 42,
            confidence: Confidence::Verified,
            source_name: "manual".into(),
            license: "GPL-3.0-only".into(),
            credit: "Reborn 338".into(),
        }
    }

    #[test]
    fn palette_contrast_is_at_least_4_5() {
        // Every text color against every background it can sit on.
        let foregrounds = [pal::INK, pal::MUTED, pal::ACCENT, pal::WARN];
        let backgrounds = [pal::BG, pal::SELECTED, pal::HOVER, pal::BUTTON, pal::FIELD];
        for fg in foregrounds {
            for bg in backgrounds {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{fg:?} on {bg:?} is {ratio:.2}:1, below 4.5:1"
                );
            }
        }
        let badge = contrast_ratio(pal::BADGE_FG, pal::BADGE_BG);
        assert!(badge >= 4.5, "badge is {badge:.2}:1, below 4.5:1");
    }

    #[test]
    fn row_subtitle_shows_credit_license_and_confidence() {
        let line = entry_subtitle(&entry());
        assert!(line.contains("42 controles"), "{line}");
        assert!(line.contains("verificado"), "{line}");
        assert!(line.contains("crédito: Reborn 338"), "{line}");
        assert!(line.contains("GPL-3.0-only"), "{line}");
        // License before credit: with a long credit (203 of 205
        // over 55 chars) the row ellipsis cuts the credit tail,
        // never the license or the confidence.
        let mut long = entry();
        long.credit = "x".repeat(200);
        let line = entry_subtitle(&long);
        let license_at = line.find("GPL-3.0-only").unwrap();
        let credit_at = line.find("crédito:").unwrap();
        assert!(license_at < credit_at, "{line}");
        assert!(license_at < 55, "license survives the ellipsis: {line}");
        assert!(line.find("verificado").unwrap() < credit_at, "{line}");
        // An older index without the fields says where they live.
        let mut old = entry();
        old.credit.clear();
        old.license.clear();
        assert!(
            entry_subtitle(&old).contains("crédito/licença no arquivo do mapa"),
            "{}",
            entry_subtitle(&old)
        );
    }

    #[test]
    fn search_matches_name_id_manufacturer_and_model() {
        let e = entry();
        for q in ["", "bcd3000", "behringer", "reborn"] {
            assert!(entry_matches(&e, q), "{q} should match");
        }
        assert!(!entry_matches(&e, "akai"));
    }

    #[test]
    fn library_counter_names_found_total_and_the_cap() {
        assert_eq!(
            library_counter(205, 205, 40),
            "205 de 205 mapas — mostrando 40, refine a busca"
        );
        assert_eq!(library_counter(3, 205, 3), "3 de 205 mapas");
        assert_eq!(library_counter(3, 3, 3), "3 mapas");
    }

    #[test]
    fn badge_ids_come_from_the_matched_devices_only() {
        let scanned = vec![
            Scanned {
                port: "BCD3000 MIDI 1".into(),
                map_id: Some("behringer-bcd3000-reborn".into()),
                map_name: Some("Behringer BCD3000 (Reborn)".into()),
            },
            Scanned {
                port: "Teclado Misterioso".into(),
                map_id: None,
                map_name: None,
            },
        ];
        assert_eq!(matched_ids(false, &scanned), ["behringer-bcd3000-reborn"]);
        assert!(matched_ids(false, &[]).is_empty());
    }

    #[test]
    fn plugin_never_scans_badges_preselects_or_tests() {
        // Even with a scan that matched a device, the plugin
        // shows no badge, pre-selects nothing and offers no
        // device test; and it never enumerates ports at all.
        let scanned = vec![Scanned {
            port: "BCD3000 MIDI 1".into(),
            map_id: Some("behringer-bcd3000-reborn".into()),
            map_name: Some("Behringer BCD3000 (Reborn)".into()),
        }];
        assert!(matched_ids(true, &scanned).is_empty());
        assert!(preselected(true, &scanned).is_none());
        assert!(device_for(true, &scanned, "behringer-bcd3000-reborn").is_none());
        assert!(scan_ports(true, || panic!("plugin must not enumerate ports")).is_empty());
        // Standalone/Live PA keep all of it.
        assert_eq!(scan_ports(false, || vec!["BCD3000".into()]), ["BCD3000"]);
        assert!(matches!(
            preselected(false, &scanned),
            Some(Selection::Map(id)) if id == "behringer-bcd3000-reborn"
        ));
        assert!(device_for(false, &scanned, "behringer-bcd3000-reborn").is_some());
    }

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

    #[test]
    fn web_note_never_claims_plugin_recognition() {
        // Recognition is standalone/Live PA; the plugin has no
        // device identity, so there the choice is manual.
        assert!(WEB_NOTE.contains("standalone e no Live PA"), "{WEB_NOTE}");
        assert!(
            WEB_NOTE.contains("no plugin, a escolha do mapa é manual"),
            "{WEB_NOTE}"
        );
        assert!(!WEB_NOTE.contains("Live PA e no plugin"), "{WEB_NOTE}");
    }

    #[test]
    fn row_takes_keyboard_focus_shows_a_ring_and_enter_activates() {
        let ctx = egui::Context::default();
        let input = |events: Vec<egui::Event>| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 200.0),
            )),
            events,
            ..Default::default()
        };
        let mut seen: Option<egui::Response> = None;
        // Frame 1: the row exists; ask for keyboard focus (what
        // Tab does, `Sense::click` being focusable).
        let mut out = ctx.run_ui(input(vec![]), |ui| {
            seen = Some(row(ui, false, "Mapa", "subtítulo", false));
        });
        out.textures_delta.clear();
        let first = seen.take().unwrap();
        assert!(!first.has_focus());
        first.request_focus();
        // Frame 2: focused, and the focus ring is painted: an
        // accent stroke on a rect larger than the row itself.
        let mut out = ctx.run_ui(input(vec![]), |ui| {
            seen = Some(row(ui, false, "Mapa", "subtítulo", false));
        });
        let focused = seen.take().unwrap();
        assert!(focused.has_focus(), "row must take keyboard focus");
        let ring = out.shapes.iter().any(|s| match &s.shape {
            egui::Shape::Rect(r) => {
                r.stroke.color == pal::ACCENT
                    && r.stroke.width == 2.0
                    && r.rect.width() > focused.rect.width()
            }
            _ => false,
        });
        assert!(ring, "focused row paints a visible ring: {:?}", out.shapes);
        out.textures_delta.clear();
        // Frame 3: Enter on the focused row activates it, like a
        // click (the callers only check `clicked()`).
        let enter = egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut out = ctx.run_ui(input(vec![enter]), |ui| {
            seen = Some(row(ui, false, "Mapa", "subtítulo", false));
        });
        out.textures_delta.clear();
        assert!(seen.take().unwrap().clicked(), "Enter activates the row");
    }
}
