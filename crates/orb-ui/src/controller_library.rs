//! The controller-library list, shared by the standalone/plugin
//! Controladora window (`controller_window`) and the Live PA MIDI
//! panel (paridade, Elton 15/12): one async load of the GitHub index
//! (205 maps; jsDelivr first, raw fallback, retries and the on-disk
//! cache live in `orb_controllers::fetch`), one search, one row
//! wording — name, controls, confidence, license and credit — and
//! one counter. The standalone keeps its scanner/test/generator
//! around the same helpers; the Live PA shows the list under its
//! connected-device scanner.

use std::sync::mpsc::{Receiver, channel};

use orb_controllers::{Confidence, Index, IndexEntry};

/// Confidence in Portuguese, as shown on every row and detail.
pub(crate) fn confidence_label(c: Confidence) -> &'static str {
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
pub(crate) fn entry_subtitle(entry: &IndexEntry) -> String {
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
/// `search` is already lowercased by the caller.
pub(crate) fn entry_matches(entry: &IndexEntry, search: &str) -> bool {
    search.is_empty()
        || entry.name.to_lowercase().contains(search)
        || entry.id.contains(search)
        || entry.manufacturer.to_lowercase().contains(search)
        || entry.model.to_lowercase().contains(search)
}

/// "X de Y mapas" — the library counter (with the shown cap named
/// when the list is truncated).
pub(crate) fn library_counter(found: usize, total: usize, shown: usize) -> String {
    if shown < found {
        format!("{found} de {total} mapas — mostrando {shown}, refine a busca")
    } else if found == total {
        format!("{total} mapas")
    } else {
        format!("{found} de {total} mapas")
    }
}

/// Rows shown at once (the standalone's cap; the search narrows).
pub(crate) const SHOWN_CAP: usize = 40;

/// Load the index off the UI thread: fresh from GitHub when online,
/// the cached copy when not. `None` = no network and no cache.
pub fn spawn_load_index() -> Receiver<Option<Index>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let out = orb_controllers::fetch::load_default(&crate::controllers::cache_dir())
            .ok()
            .map(|library| library.index);
        let _ = tx.send(out);
    });
    rx
}

/// The list widget state (one per app/panel).
pub struct LibraryList {
    search: String,
    index: Option<Index>,
    loading: Option<Receiver<Option<Index>>>,
    failed: bool,
    selected: Option<String>,
}

impl Default for LibraryList {
    fn default() -> Self {
        Self {
            search: String::new(),
            index: None,
            loading: None,
            failed: false,
            selected: None,
        }
    }
}

impl LibraryList {
    /// The selected map id, if any.
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Search + counter + rows + the selected map's detail. The
    /// first frame starts the async load; nothing blocks the UI.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if self.index.is_none() && self.loading.is_none() && !self.failed {
            self.loading = Some(spawn_load_index());
        }
        if let Some(rx) = &self.loading
            && let Ok(answer) = rx.try_recv()
        {
            self.loading = None;
            match answer {
                Some(index) => self.index = Some(index),
                None => self.failed = true,
            }
        }
        ui.horizontal(|ui| {
            ui.label("Buscar:");
            ui.text_edit_singleline(&mut self.search);
        });
        if self.loading.is_some() {
            ui.label("Carregando a biblioteca…");
        }
        if self.failed {
            ui.label("Biblioteca inacessível (sem rede e sem cache).");
            if ui.button("Tentar de novo").clicked() {
                self.failed = false;
            }
        }
        let Some(index) = &self.index else {
            return;
        };
        let search = self.search.to_lowercase();
        let found: Vec<&IndexEntry> = index
            .maps
            .iter()
            .filter(|e| entry_matches(e, &search))
            .collect();
        let shown = found.len().min(SHOWN_CAP);
        ui.label(library_counter(found.len(), index.maps.len(), shown));
        let width = ui.available_width();
        let mut clicked: Option<String> = None;
        egui::ScrollArea::vertical()
            .id_salt("controller_library_rows")
            .max_height(320.0)
            .show(ui, |ui| {
                for entry in found.iter().take(SHOWN_CAP) {
                    let selected = self.selected.as_deref() == Some(entry.id.as_str());
                    let text = format!(
                        "{}{}\n{}",
                        if selected { "▸ " } else { "" },
                        entry.name,
                        entry_subtitle(entry)
                    );
                    if ui
                        .add_sized([width, 48.0], egui::Button::selectable(selected, text))
                        .clicked()
                    {
                        clicked = Some(entry.id.clone());
                    }
                    ui.add_space(4.0);
                }
            });
        if let Some(id) = clicked {
            self.selected = Some(id);
        }
        if let Some(entry) = self
            .selected
            .as_ref()
            .and_then(|id| index.maps.iter().find(|e| &e.id == id))
        {
            ui.separator();
            ui.label(egui::RichText::new(&entry.name).strong());
            ui.label(format!(
                "{} {} · {} controles · confiança: {}",
                entry.manufacturer,
                entry.model,
                entry.controls,
                confidence_label(entry.confidence)
            ));
            if !entry.license.is_empty() || !entry.credit.is_empty() {
                ui.label(format!(
                    "{}{}",
                    entry.license,
                    if entry.credit.is_empty() {
                        String::new()
                    } else {
                        format!(" · crédito: {}", entry.credit)
                    }
                ));
            }
        }
    }
}
