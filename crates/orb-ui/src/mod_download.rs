//! The mods the app downloads itself (the unified installers): the standard mods
//! on the first opening, and the mod of a song whose mod is not installed. Only
//! the standalone app downloads: the plugin has no collection, and the web page
//! has its own (task-338). The downloads run on threads, like the radio's
//! (radio.rs); the frame takes their answers.
//!
//! The downloaded mods live in the Reborn-only mods folder, `mods` next to the
//! settings file (`%APPDATA%\OpenRB-338\mods`, `~/Library/Application
//! Support/OpenRB-338/mods`, `~/.config/OpenRB-338/mods`, or next to
//! `$ORB_UI_CONFIG`). The Mods folder is always tried first
//! ([`App::resolve_mod_file`]): an explicit mod beats a downloaded one, and the
//! Mods menu lists a downloaded mod only under a name the Mods folder does not
//! have ([`App::list_mods`]).
//!
//! The first opening downloads the standard mods ([`STANDARD_MODS`]) in the
//! background, with the progress on the status line; when they are all there,
//! the marker `.standard-mods-downloaded` is written in the Reborn folder, so
//! the next opening does not download them again. A failure writes no marker
//! (the next opening tries again), and a mod the user deletes after the marker
//! is not downloaded again. Only a recrypted mod is downloaded
//! ([`Index::find_mod`], docs/rbm.md 12.4), and a download is only used when
//! its SHA-256 is the index's ([`File::check`]).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use orb_cli::mods::Kit;

use crate::collection::{self, Index};

pub use crate::drum_kits::STANDARD_MODS;

/// The marker in the Reborn folder: the standard mods are downloaded.
const MARKER: &str = ".standard-mods-downloaded";

/// The Reborn-only mods folder: `mods` next to the settings file.
pub fn reborn_mods_dir() -> Option<PathBuf> {
    crate::settings::default_file().and_then(|f| f.parent().map(|d| d.join("mods")))
}

/// The marker's path in the Reborn folder.
fn marker_path() -> Option<PathBuf> {
    reborn_mods_dir().map(|d| d.join(MARKER))
}

/// A background download's answer.
enum Msg {
    Index(u64, Result<Index, String>),
    Mod(ModDone),
    Song(String, Result<PathBuf, String>),
}

/// A downloaded mod: its INFO name, whether it is a standard mod, and the file
/// it was written to (or why it could not be downloaded).
struct ModDone {
    name: String,
    standard: bool,
    result: Result<PathBuf, String>,
}

/// The collection index's state.
enum IndexState {
    Idle,
    Loading,
    Ready(Index),
    Failed,
}

/// The Mods > Download Mods by Style dialog: the styles of the collection's
/// recrypted mods, each with how many mods carry it, and which are checked.
struct StyleDialog {
    styles: Vec<(String, usize)>,
    checked: Vec<bool>,
}

/// The mod downloads of the standalone app: the index, the downloads in flight
/// and the first-run check. The downloads run on threads; the frame takes their
/// answers.
pub struct ModDownloads {
    index: IndexState,
    index_gen: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    /// whether the first-run check ran this session (set by tests that paint
    /// the panel without the first-run download, e.g. the logo animation)
    pub(crate) checked: bool,
    /// whether downloads are off entirely (embedding and tests): no first-run
    /// download and no song-mod download, so a missing mod is an error
    disabled: bool,
    /// the standard mods still downloading (their INFO names)
    standard_pending: Vec<String>,
    /// how many standard mods this opening downloads (for the progress line)
    standard_total: usize,
    /// whether any standard mod of this opening failed (then no marker is written)
    standard_failed: bool,
    /// the song mods with a download in flight (their INFO names)
    song_mods: Vec<String>,
    /// the song mods waiting for the index (their INFO names)
    song_mods_queued: Vec<String>,
    /// the Download Mods by Style dialog, when it is open
    style_dialog: Option<StyleDialog>,
    /// the user asked for the style dialog, but the index is not ready yet: it
    /// opens when the index lands
    style_dialog_pending: bool,
    /// the style mods with a download in flight (their INFO names)
    style_pending: Vec<String>,
    /// how many style mods this download downloads (for the progress line)
    style_total: usize,
    /// whether any style mod of this download failed
    style_failed: bool,
    song_dialog: Option<StyleDialog>,
    song_dialog_pending: bool,
    song_pending: Vec<String>,
    song_total: usize,
    song_failed: bool,
    /// a fresh (cache-skipping) index fetch already ran this session,
    /// so a mod the fresh index also lacks is really absent
    index_refreshed: bool,
}

impl Default for ModDownloads {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            index: IndexState::Idle,
            index_gen: 0,
            tx,
            rx,
            checked: false,
            disabled: false,
            standard_pending: Vec::new(),
            standard_total: 0,
            standard_failed: false,
            song_mods: Vec::new(),
            song_mods_queued: Vec::new(),
            style_dialog: None,
            style_dialog_pending: false,
            style_pending: Vec::new(),
            style_total: 0,
            style_failed: false,
            song_dialog: None,
            song_dialog_pending: false,
            song_pending: Vec::new(),
            song_total: 0,
            song_failed: false,
            index_refreshed: false,
        }
    }
}

/// Fetches the collection index on a thread; the answer carries `epoch` so a
/// stale fetch is ignored. False when the thread could not start.
fn fetch_index(tx: Sender<Msg>, epoch: u64) -> bool {
    fetch_index_mode(tx, epoch, false)
}

/// `fresh`: skip the disk cache. A kit the catalog lists (from the
/// treated-kit index) but the cached collection index cannot find
/// is a stale cache, not a missing mod: without a fresh fetch every
/// kit choice failed the same way on Mac and APK (Elton, 15/12).
fn fetch_index_mode(tx: Sender<Msg>, epoch: u64, fresh: bool) -> bool {
    std::thread::Builder::new()
        .name("mod-download-index".into())
        .spawn(move || {
            let r = if fresh {
                crate::radio::fetch_and_cache_index()
            } else {
                match crate::radio::cached_index() {
                    Some(index) => Ok(index),
                    None => crate::radio::fetch_and_cache_index(),
                }
            };
            let _ = tx.send(Msg::Index(epoch, r));
        })
        .is_ok()
}

/// Songs folder: the app's Songs folder (Android external Songs), else
/// `songs` next to the settings file. Downloaded songs keep their
/// collection-relative path under it, so the cache works offline.
pub fn reborn_songs_dir(settings_dir: Option<&Path>) -> Option<PathBuf> {
    settings_dir.map(Path::to_path_buf).or_else(|| {
        crate::settings::default_file().and_then(|f| f.parent().map(|d| d.join("songs")))
    })
}

fn song_file_path(dir: &Path, songs_dir: &str, file: &collection::File) -> PathBuf {
    let rel = file
        .path
        .strip_prefix(&format!("{songs_dir}/"))
        .unwrap_or(file.name());
    // never let an index path escape the songs folder
    let mut out = dir.to_path_buf();
    for part in rel.split('/') {
        if !part.is_empty() && part != "." && part != ".." {
            out.push(part);
        }
    }
    out
}

fn download_song_file(
    file: &collection::File,
    songs_dir: &str,
    dir: &Path,
) -> Result<PathBuf, String> {
    let path = song_file_path(dir, songs_dir, file);
    if std::fs::read(&path).is_ok_and(|b| file.check(&b).is_ok()) {
        return Ok(path);
    }
    let url = file
        .url()
        .ok_or_else(|| format!("{}: sem URL no índice", file.name()))?;
    let bytes = crate::radio::fetch(&url)?;
    file.check(&bytes).map_err(|e| e.to_string())?;
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The file a downloaded mod is written to: its name in the Reborn folder.
fn mod_file_path(dir: &Path, file: &collection::File) -> PathBuf {
    dir.join(file.name())
}

/// Whether the Reborn folder already has this mod, with the index's bytes.
fn already_have(dir: &Path, file: &collection::File) -> bool {
    std::fs::read(mod_file_path(dir, file)).is_ok_and(|b| file.check(&b).is_ok())
}

/// Downloads the mod `file` to the Reborn folder: a file already there with the
/// index's bytes is not fetched again. Only bytes the index checks are written.
fn download_mod_file(file: &collection::File, dir: &Path) -> Result<PathBuf, String> {
    let path = mod_file_path(dir, file);
    if already_have(dir, file) {
        return Ok(path);
    }
    let url = file.url().ok_or_else(|| {
        format!(
            "{}: the collection index has no download URL for it",
            file.name()
        )
    })?;
    let bytes = crate::radio::fetch(&url)?;
    file.check(&bytes).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // escrita atômica: dois downloads do mesmo mod (padrão + seletor)
    // nunca deixam arquivo truncado para o outro ler (Elton, 15/12)
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_extension(format!("part-{}-{seq}", std::process::id()));
    std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// Downloads the mod `file` to the Reborn folder on a thread. The answer
/// carries the mod's INFO name and whether it is a standard mod. False when
/// the thread could not start.
fn fetch_mod(
    tx: Sender<Msg>,
    file: collection::File,
    dir: PathBuf,
    name: String,
    standard: bool,
) -> bool {
    std::thread::Builder::new()
        .name("mod-download".into())
        .spawn(move || {
            let answer = download_mod_file(&file, &dir);
            let _ = tx.send(Msg::Mod(ModDone {
                name,
                standard,
                result: answer,
            }));
        })
        .is_ok()
}

impl crate::app::App {
    /// For embedding and tests: keep the first-run mod download off. The app
    /// then never downloads the standard mods or a song's mod on its own.
    pub fn disable_mod_downloads(&mut self) {
        self.mod_downloads.checked = true;
        self.mod_downloads.disabled = true;
    }

    /// Each frame: the first-run check (once per session), and the mod
    /// downloads' answers. The plugin editor too: its 808/909 kit bars
    /// list the same collection and load the same voice-mastered kits
    /// (Elton, 15/12). The web page has its own downloads.
    pub(crate) fn mod_download_frame(&mut self) {
        if !self.mod_downloads.checked {
            self.mod_downloads.checked = true;
            self.ensure_standard_mods();
        }
        while let Ok(msg) = self.mod_downloads.rx.try_recv() {
            match msg {
                Msg::Index(epoch, r) => {
                    if epoch != self.mod_downloads.index_gen {
                        continue;
                    }
                    match r {
                        Ok(index) => {
                            crate::drum_kits::publish_index(&index);
                            self.mod_downloads.index = IndexState::Ready(index);
                            self.start_pending_downloads();
                        }
                        Err(e) => {
                            self.mod_downloads.index = IndexState::Failed;
                            // a failed fresh fetch must not latch:
                            // choosing the kit again retries fresh.
                            // The queued names leave the queue too:
                            // left there, download_mod answered "already
                            // queued" forever and the chosen 808/909 kit
                            // never downloaded again (Elton, 16/12 20:44;
                            // the 707 has no such queue).
                            self.mod_downloads.index_refreshed = false;
                            let queued = std::mem::take(&mut self.mod_downloads.song_mods_queued);
                            if std::mem::take(&mut self.mod_downloads.song_dialog_pending) {
                                self.fail(format!(
                                    "As músicas por estilo não puderam ser listadas: {e}."
                                ));
                            } else if std::mem::take(&mut self.mod_downloads.style_dialog_pending) {
                                self.fail(format!(
                                    "Os mods por estilo não puderam ser listados: {e}. Tente de \
                                     novo em Mods > Download Mods by Style…."
                                ));
                            } else if !marker_path().is_some_and(|m| m.is_file()) {
                                self.fail(format!(
                                    "Os mods padrão não puderam ser baixados: {e}. O kit embutido \
                                     toca; será tentado de novo na próxima abertura do app."
                                ));
                            } else if !queued.is_empty() {
                                self.fail(format!(
                                    "O kit \"{}\" não pôde ser baixado: {e}. Escolha o kit \
                                     de novo para tentar outra vez.",
                                    queued.join("\", \"")
                                ));
                            } else {
                                self.fail(format!(
                                    "Catálogo de kits online indisponível: {e}. Os kits \
                                     instalados continuam tocando."
                                ));
                            }
                        }
                    }
                }
                Msg::Mod(done) => self.adopt_mod_download(done),
                Msg::Song(name, result) => self.adopt_song_done(&name, result),
            }
        }
    }

    /// Draws the Mods > Download Mods by Style dialog when it is open: the
    /// styles of the collection's recrypted mods, each with how many mods carry
    /// it, and a Download button for the checked ones. Escape and the close
    /// button close it. Nothing in the plugin (it has no collection); the web
    /// page has its own downloads.
    pub(crate) fn style_download_ui(&mut self, ctx: &egui::Context) {
        if self.is_plugin() {
            return;
        }
        self.song_download_ui(ctx);
        if self.mod_downloads.style_dialog.is_none() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.mod_downloads.style_dialog = None;
            return;
        }
        let mut open = true;
        let mut download: Option<Vec<String>> = None;
        // the window owns `open` (its close button writes it), so Cancel uses
        // its own flag instead of writing `open` from inside the window
        let mut cancelled = false;
        egui::Window::new("Download Mods by Style")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(ctx.content_rect().center())
            .constrain(true)
            .max_width((ctx.content_rect().width() - 16.0).max(200.0))
            .max_height((ctx.content_rect().height() - 16.0).max(200.0))
            .show(ctx, |ui| {
                let Some(dialog) = &mut self.mod_downloads.style_dialog else {
                    return;
                };
                ui.label(
                    "Downloads every recrypted mod of the checked styles into the Reborn \
                     mods folder.",
                );
                if dialog.styles.is_empty() {
                    ui.label("The collection has no mods with a style yet.");
                }
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (i, (style, n)) in dialog.styles.iter().enumerate() {
                            let label = format!("{style} ({n})");
                            ui.checkbox(&mut dialog.checked[i], label);
                        }
                    });
                ui.horizontal(|ui| {
                    let any = dialog.checked.iter().any(|c| *c);
                    if ui.add_enabled(any, egui::Button::new("Download")).clicked() {
                        download = Some(
                            dialog
                                .styles
                                .iter()
                                .zip(dialog.checked.iter())
                                .filter(|(_, c)| **c)
                                .map(|((s, _), _)| s.clone())
                                .collect(),
                        );
                    }
                    if ui.button("Cancel").clicked() {
                        cancelled = true;
                    }
                });
            });
        if let Some(styles) = download {
            self.mod_downloads.style_dialog = None;
            self.start_style_downloads(styles);
        } else if !open || cancelled {
            self.mod_downloads.style_dialog = None;
        }
    }

    /// Starts the background download of the mod `name` (a song names it and it
    /// is not installed): true when the download started or is queued for the
    /// index, false when the mod is definitely not downloadable (the index is
    /// ready and has no mod of that name, or there is no Reborn folder). The
    /// frame applies it when it lands, if the song still names it.
    pub(crate) fn download_mod(&mut self, name: &str) -> bool {
        if self.mod_downloads.disabled {
            return false;
        }
        if self.mod_downloads.song_mods.iter().any(|n| n == name)
            || self
                .mod_downloads
                .song_mods_queued
                .iter()
                .any(|n| n == name)
            // already coming as a standard/style download: its landing
            // applies the waiting kit choice (adopt_mod_download), so a
            // second fetch of the same mod only races the first
            || self.mod_downloads.standard_pending.iter().any(|n| n == name)
            || self.mod_downloads.style_pending.iter().any(|n| n == name)
        {
            return true;
        }
        let Some(dir) = reborn_mods_dir() else {
            return false;
        };
        if matches!(self.mod_downloads.index, IndexState::Ready(_)) {
            let file = {
                let IndexState::Ready(index) = &self.mod_downloads.index else {
                    unreachable!()
                };
                index.find_mod(name).map(|m| m.file.clone())
            };
            return match file {
                Some(file) => {
                    self.mod_downloads.song_mods.push(name.to_string());
                    let ok = fetch_mod(
                        self.mod_downloads.tx.clone(),
                        file,
                        dir,
                        name.to_string(),
                        false,
                    );
                    if !ok {
                        self.mod_downloads.song_mods.retain(|n| n != name);
                        self.fail(format!(
                            "O mod \"{name}\" não pôde ser baixado: não consegui iniciar o \
                             download."
                        ));
                        return false;
                    }
                    true
                }
                None => {
                    // listed in the kit catalog but absent from the
                    // cached collection index: refresh the index
                    // fresh once and queue, instead of failing every
                    // kit the same way (Mac/APK, Elton 15/12)
                    if self.mod_downloads.index_refreshed {
                        return false;
                    }
                    self.mod_downloads.index_refreshed = true;
                    self.mod_downloads.song_mods_queued.push(name.to_string());
                    self.mod_downloads.index_gen += 1;
                    let epoch = self.mod_downloads.index_gen;
                    self.mod_downloads.index = IndexState::Loading;
                    if !fetch_index_mode(self.mod_downloads.tx.clone(), epoch, true) {
                        self.mod_downloads.index = IndexState::Failed;
                        self.mod_downloads.index_refreshed = false;
                        self.mod_downloads.song_mods_queued.retain(|n| n != name);
                        return false;
                    }
                    true
                }
            };
        }
        self.mod_downloads.song_mods_queued.push(name.to_string());
        if matches!(self.mod_downloads.index, IndexState::Loading) {
            return true;
        }
        self.start_index_fetch();
        true
    }

    /// Mods > Download Mods by Style...: the dialog with the styles of the
    /// collection's recrypted mods, each with how many mods carry it. When the
    /// index is not ready yet, the index is fetched and the dialog opens when
    /// it lands ([`Self::start_pending_downloads`]). Nothing in the plugin, and
    /// nothing without a Reborn folder to download into.
    pub(crate) fn open_style_download_dialog(&mut self) {
        if self.is_plugin() {
            return;
        }
        if self.mod_downloads.style_dialog.is_some() {
            return;
        }
        if reborn_mods_dir().is_none() {
            self.fail("Os mods por estilo não puderam ser listados: sem pasta do Reborn.");
            return;
        }
        if matches!(self.mod_downloads.index, IndexState::Ready(_)) {
            let styles = {
                let IndexState::Ready(index) = &self.mod_downloads.index else {
                    unreachable!()
                };
                index.mod_styles()
            };
            self.mod_downloads.style_dialog = Some(StyleDialog {
                checked: vec![false; styles.len()],
                styles,
            });
            return;
        }
        self.mod_downloads.style_dialog_pending = true;
        if matches!(self.mod_downloads.index, IndexState::Loading) {
            return;
        }
        self.status = Some("Fetching the collection…".into());
        self.start_index_fetch();
    }

    /// The styles the user checked in the dialog, downloaded: every recrypted
    /// mod of those styles, in the order of the index. A mod already in the
    /// Reborn folder with the index's bytes is not fetched again
    /// ([`download_mod_file`]).
    fn start_style_downloads(&mut self, styles: Vec<String>) {
        let Some(dir) = reborn_mods_dir() else {
            self.fail("Os mods não puderam ser baixados: sem pasta do Reborn.");
            return;
        };
        let files = {
            let IndexState::Ready(index) = &self.mod_downloads.index else {
                return;
            };
            let mut files = Vec::new();
            for style in &styles {
                for m in index.mods_of_style(style) {
                    let name = m.name.clone().unwrap_or_else(|| m.file.name().into());
                    files.push((name, m.file.clone()));
                }
            }
            files
        };
        if files.is_empty() {
            self.fail("Nenhum mod desses estilos está na coleção.");
            return;
        }
        self.mod_downloads.style_total = files.len();
        self.mod_downloads.style_failed = false;
        self.mod_downloads.style_pending = files.iter().map(|(n, _)| n.clone()).collect();
        self.status = Some(format!(
            "Downloading the mods of {} (0/{})…",
            styles.join(", "),
            self.mod_downloads.style_total
        ));
        for (name, file) in files {
            let ok = fetch_mod(
                self.mod_downloads.tx.clone(),
                file,
                dir.clone(),
                name.clone(),
                false,
            );
            if !ok {
                self.adopt_style_done(&name, Err("não consegui iniciar o download".into()));
            }
        }
    }

    /// File > Baixar músicas por estilo...: styles of the RBS library
    /// (GitHub collection index, cached for offline use).
    pub(crate) fn open_song_download_dialog(&mut self) {
        if self.is_plugin() || self.mod_downloads.song_dialog.is_some() {
            return;
        }
        if matches!(self.mod_downloads.index, IndexState::Ready(_)) {
            let styles = {
                let IndexState::Ready(index) = &self.mod_downloads.index else {
                    unreachable!()
                };
                index.song_style_counts()
            };
            self.mod_downloads.song_dialog = Some(StyleDialog {
                checked: vec![false; styles.len()],
                styles,
            });
            return;
        }
        self.mod_downloads.song_dialog_pending = true;
        if matches!(self.mod_downloads.index, IndexState::Loading) {
            return;
        }
        self.status = Some("Buscando a biblioteca RBS…".into());
        self.start_index_fetch();
    }

    fn song_download_ui(&mut self, ctx: &egui::Context) {
        if self.mod_downloads.song_dialog.is_none() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.mod_downloads.song_dialog = None;
            return;
        }
        let mut open = true;
        let mut download: Option<Vec<String>> = None;
        let mut cancelled = false;
        let screen = ctx.content_rect();
        egui::Window::new("Baixar músicas por estilo")
            .open(&mut open).collapsible(false).resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .constrain(true)
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
            .show(ctx, |ui| {
                let Some(dialog) = &mut self.mod_downloads.song_dialog else { return };
                ui.set_max_width((screen.width() - 40.0).clamp(200.0, 520.0));
                ui.label("Baixa as músicas .rbs dos estilos marcados para a pasta Songs. Já baixadas não baixam de novo; depois funciona offline.");
                if dialog.styles.is_empty() { ui.label("A biblioteca não tem estilos ainda."); }
                egui::ScrollArea::vertical()
                    .max_height((screen.height() - 220.0).clamp(80.0, 300.0))
                    .show(ui, |ui| {
                    for (i, (style, n)) in dialog.styles.iter().enumerate() {
                        ui.checkbox(&mut dialog.checked[i], format!("{style} ({n})"));
                    }
                });
                ui.horizontal(|ui| {
                    let any = dialog.checked.iter().any(|c| *c);
                    if ui.add_enabled(any, egui::Button::new("Baixar")).clicked() {
                        download = Some(dialog.styles.iter().zip(dialog.checked.iter())
                            .filter(|(_, c)| **c).map(|((s, _), _)| s.clone()).collect());
                    }
                    if ui.button("Cancelar").clicked() { cancelled = true; }
                });
            });
        if let Some(styles) = download {
            self.mod_downloads.song_dialog = None;
            self.start_song_downloads(styles);
        } else if !open || cancelled {
            self.mod_downloads.song_dialog = None;
        }
    }

    fn start_song_downloads(&mut self, styles: Vec<String>) {
        let Some(dir) = reborn_songs_dir(self.settings.songs_dir.as_deref()) else {
            self.fail("Sem pasta Songs para baixar as músicas.");
            return;
        };
        let (songs_dir, files) = {
            let IndexState::Ready(index) = &self.mod_downloads.index else {
                return;
            };
            let mut files = Vec::new();
            for style in &styles {
                for song in index.songs_of_style(style) {
                    files.push((song.file.path.clone(), song.file.clone()));
                }
            }
            (index.songs_dir.clone(), files)
        };
        if files.is_empty() {
            self.fail("Nenhuma música desses estilos na biblioteca.");
            return;
        }
        self.mod_downloads.song_total = files.len();
        self.mod_downloads.song_failed = false;
        self.mod_downloads.song_pending = files.iter().map(|(n, _)| n.clone()).collect();
        self.status = Some(format!(
            "Baixando músicas de {} (0/{})…",
            styles.join(", "),
            self.mod_downloads.song_total
        ));
        // bounded concurrency: one worker thread walks the list, so a whole
        // style (hundreds of songs) does not spawn hundreds of threads
        let tx = self.mod_downloads.tx.clone();
        let spawned = std::thread::Builder::new()
            .name("song-download".into())
            .spawn(move || {
                for (name, file) in files {
                    let result = download_song_file(&file, &songs_dir, &dir);
                    if tx.send(Msg::Song(name, result)).is_err() {
                        break;
                    }
                }
            })
            .is_ok();
        if !spawned {
            let pending = std::mem::take(&mut self.mod_downloads.song_pending);
            for name in pending {
                self.adopt_song_done(&name, Err("não consegui iniciar".into()));
            }
        }
    }

    fn adopt_song_done(&mut self, name: &str, result: Result<PathBuf, String>) {
        if let Some(pos) = self
            .mod_downloads
            .song_pending
            .iter()
            .position(|n| n == name)
        {
            self.mod_downloads.song_pending.remove(pos);
        }
        if let Err(e) = result {
            self.mod_downloads.song_failed = true;
            self.fail(format!("A música \"{name}\" não pôde ser baixada: {e}"));
        }
        if !self.mod_downloads.song_pending.is_empty() {
            let done = self.mod_downloads.song_total - self.mod_downloads.song_pending.len();
            self.status = Some(format!(
                "Baixando músicas ({done}/{})…",
                self.mod_downloads.song_total
            ));
            return;
        }
        if self.mod_downloads.song_failed {
            self.fail("Algumas músicas não puderam ser baixadas. Tente de novo em                        File > Baixar músicas por estilo….");
        } else {
            self.status = Some(format!(
                "Biblioteca instalada: {} músicas na pasta Songs,                 disponíveis offline.",
                self.mod_downloads.song_total
            ));
        }
    }

    /// The first-run check: when the marker is missing, the standard mods are
    /// downloaded in the background. Nothing when there is no Reborn folder or
    /// the marker is already there.
    fn ensure_standard_mods(&mut self) {
        if self.mod_downloads.disabled || reborn_mods_dir().is_none() {
            return;
        }
        // The index always loads at startup: it is also the 808/909 kit
        // catalog. With the standard-mods marker present the old code
        // never fetched it, so the APK listed only the ten standard
        // mods and a chosen kit could sit waiting (Elton, 15/12).
        if matches!(self.mod_downloads.index, IndexState::Ready(_)) {
            self.start_pending_downloads();
        } else {
            if !marker_path().is_some_and(|m| m.is_file()) {
                // The count format from the start, so the status does not
                // change shape when the index lands (the logo animation
                // test paints the panel twice and requires the same shapes).
                self.status = Some(format!(
                    "Downloading the standard mods (0/{})…",
                    STANDARD_MODS.len()
                ));
            }
            self.start_index_fetch();
        }
    }

    /// Whether this machine's chosen kit is still resolving or
    /// downloading: the LCD's "…" and the status pill's subject.
    /// Silent waiting read as "kit não carregou, nada aparece"
    /// (Elton, 16/12 22:56).
    pub(crate) fn drum_kit_pending(&self, machine: usize) -> bool {
        let name = &self.doc.kit_names[machine];
        if name == orb_cli::mods::STANDARD {
            return false;
        }
        let applying = self
            .drum_kit_apply
            .as_ref()
            .is_some_and(|a| &a.names[machine] == name);
        let downloading = self.mod_downloads.song_mods.iter().any(|n| n == name)
            || self
                .mod_downloads
                .song_mods_queued
                .iter()
                .any(|n| n == name)
            || self
                .mod_downloads
                .standard_pending
                .iter()
                .any(|n| n == name)
            || self.mod_downloads.style_pending.iter().any(|n| n == name);
        applying || downloading
    }

    pub(crate) fn mod_downloads_busy(&self) -> bool {
        matches!(self.mod_downloads.index, IndexState::Loading)
            || !self.mod_downloads.song_mods.is_empty()
            || !self.mod_downloads.song_mods_queued.is_empty()
            || !self.mod_downloads.standard_pending.is_empty()
            || !self.mod_downloads.style_pending.is_empty()
            || !self.mod_downloads.song_pending.is_empty()
    }

    /// Starts the index fetch, unless one is already running or the index is
    /// ready.
    fn start_index_fetch(&mut self) {
        if !matches!(
            self.mod_downloads.index,
            IndexState::Idle | IndexState::Failed
        ) {
            return;
        }
        self.mod_downloads.index_gen += 1;
        let epoch = self.mod_downloads.index_gen;
        self.mod_downloads.index = IndexState::Loading;
        if !fetch_index(self.mod_downloads.tx.clone(), epoch) {
            self.mod_downloads.index = IndexState::Failed;
            self.fail("A coleção não está disponível: não consegui iniciar o download.");
        }
    }

    /// The index landed: start the downloads it was waited for (the standard
    /// mods of the first opening, and the song mods queued meanwhile), and open
    /// the style dialog when the user asked for it before the index was ready.
    fn start_pending_downloads(&mut self) {
        let Some(dir) = reborn_mods_dir() else {
            return;
        };
        // the files to download, resolved while the index is borrowed; the
        // borrow ends before the threads start
        let (standard, queued, missing) = {
            let IndexState::Ready(index) = &self.mod_downloads.index else {
                return;
            };
            let mut standard = Vec::new();
            if !marker_path().is_some_and(|m| m.is_file()) {
                for name in STANDARD_MODS {
                    match index.find_mod(name) {
                        Some(m) => standard.push((name.to_string(), m.file.clone())),
                        None => self.mod_downloads.standard_failed = true,
                    }
                }
            }
            let names = std::mem::take(&mut self.mod_downloads.song_mods_queued);
            let mut queued = Vec::new();
            let mut missing = Vec::new();
            for name in names {
                match index.find_mod(&name) {
                    Some(m) => queued.push((name, m.file.clone())),
                    None => missing.push(name),
                }
            }
            (standard, queued, missing)
        };
        if !missing.is_empty() && !self.mod_downloads.index_refreshed {
            // queued while a cached (stale) index was still loading and
            // absent from it: one fresh fetch, the names stay queued —
            // failing here left the chosen kit on Standard with no
            // retry (the direct download_mod path already refreshed)
            self.mod_downloads.index_refreshed = true;
            self.mod_downloads.song_mods_queued.extend(missing);
            self.mod_downloads.index_gen += 1;
            let epoch = self.mod_downloads.index_gen;
            self.mod_downloads.index = IndexState::Loading;
            if !fetch_index_mode(self.mod_downloads.tx.clone(), epoch, true) {
                self.mod_downloads.index = IndexState::Failed;
                self.mod_downloads.index_refreshed = false;
                let queued = std::mem::take(&mut self.mod_downloads.song_mods_queued);
                for name in queued {
                    self.fail(format!(
                        "O mod \"{name}\" não pôde ser baixado; escolha o kit de novo \
                         para tentar outra vez."
                    ));
                }
            }
        } else {
            for name in missing {
                self.fail(format!(
                    "O mod \"{name}\" não está na coleção; o kit embutido toca."
                ));
            }
        }
        if !standard.is_empty() {
            self.mod_downloads.standard_total = standard.len();
            self.mod_downloads.standard_pending = standard.iter().map(|(n, _)| n.clone()).collect();
            self.status = Some(format!(
                "Downloading the standard mods (0/{})…",
                self.mod_downloads.standard_total
            ));
            for (name, file) in standard {
                let ok = fetch_mod(
                    self.mod_downloads.tx.clone(),
                    file,
                    dir.clone(),
                    name.clone(),
                    true,
                );
                if !ok {
                    self.adopt_standard_done(&name, Err("não consegui iniciar o download".into()));
                }
            }
        } else if self.mod_downloads.standard_failed && !marker_path().is_some_and(|m| m.is_file())
        {
            // none of the standard mods is in the collection: no marker, so the
            // next opening tries again
            self.fail(
                "Os mods padrão não estão na coleção; serão tentados de novo na próxima \
                 abertura do app.",
            );
        }
        for (name, file) in queued {
            self.mod_downloads.song_mods.push(name.clone());
            let ok = fetch_mod(
                self.mod_downloads.tx.clone(),
                file,
                dir.clone(),
                name.clone(),
                false,
            );
            if !ok {
                self.mod_downloads.song_mods.retain(|n| *n != name);
                self.fail(format!(
                    "O mod \"{name}\" não pôde ser baixado: não consegui iniciar o download."
                ));
            }
        }
        if std::mem::take(&mut self.mod_downloads.style_dialog_pending) {
            self.open_style_download_dialog();
        }
        if std::mem::take(&mut self.mod_downloads.song_dialog_pending) {
            self.open_song_download_dialog();
        }
    }

    /// A download landed: a standard mod moves the progress (and writes the
    /// marker when none is left); a style mod moves its own progress; a song
    /// mod plays when the song still names it.
    fn adopt_mod_download(&mut self, done: ModDone) {
        // padrão/estilo só movem o progresso: se o seletor espera este
        // mod, ele aplica também (antes retornava e o kit nunca entrava)
        // padrão/estilo que o seletor não espera: só progresso, sem
        // cair no match geral (status/fail duplo, use_kit apagando a
        // escolha per-machine da outra máquina)
        // Waiting is the choice naming this mod — whatever kit plays
        // meanwhile. Requiring Kit::Standard here meant switching from
        // one loaded kit to an absent one downloaded the new mod and
        // never applied it: the old kit kept sounding and the choice
        // looked ignored (Elton, 16/12 20:44; the 707 applies its
        // download unconditionally, which is why only 808/909 broke).
        let waiting = self.doc.kit_names.iter().any(|n| n == &done.name);
        if (done.standard || self.mod_downloads.style_pending.contains(&done.name)) && !waiting {
            if done.standard {
                self.adopt_standard_done(&done.name, done.result);
            } else {
                self.adopt_style_done(&done.name, done.result);
            }
            self.mod_downloads.song_mods.retain(|n| *n != done.name);
            return;
        }
        let mut result = done.result;
        if done.standard {
            result = match result {
                Ok(p) => {
                    self.adopt_standard_done(&done.name, Ok(p.clone()));
                    Ok(p)
                }
                Err(e) => {
                    self.adopt_standard_done(&done.name, Err(e.clone()));
                    Err(e)
                }
            };
        } else if self.mod_downloads.style_pending.contains(&done.name) {
            result = match result {
                Ok(p) => {
                    self.adopt_style_done(&done.name, Ok(p.clone()));
                    Ok(p)
                }
                Err(e) => {
                    self.adopt_style_done(&done.name, Err(e.clone()));
                    Err(e)
                }
            };
        }
        self.mod_downloads.song_mods.retain(|n| *n != done.name);
        match result {
            Ok(path) => {
                self.refresh_mods();
                // a kit bar choice waiting on this mod applies to its
                // machine(s) now (Elton, 14/12) — nas duas quando as
                // duas escolheram o mesmo kit também (15/12)
                // sem exigir mod_name: no caminho assíncrono ele só
                // muda no pouso do worker do mod inteiro
                if self.whole_mod_explicit == Some(self.doc_serial) {
                    // mod inteiro explícito já toca: o download pousando
                    // não reaplica via pack por cima da escolha
                    self.status = Some(format!("O kit \"{}\" foi baixado e já toca.", done.name));
                } else if self.doc.kit_names.contains(&done.name) {
                    let mut kits = self.doc.kits.clone();
                    for (m, slot) in kits.iter_mut().enumerate() {
                        if self.doc.kit_names[m] == done.name {
                            *slot = Kit::Mod(path.clone());
                        }
                    }
                    let names = self.doc.kit_names.clone();
                    self.apply_drum_kits_maybe_async(kits, names, None);
                    if self.drum_kit_apply.is_none() {
                        self.status =
                            Some(format!("O kit \"{}\" foi baixado e já toca.", done.name));
                    }
                } else if self.doc.mod_name == done.name {
                    self.use_kit(Kit::Mod(path.clone()));
                    if self.drum_kit_apply.is_some() {
                        // Android: loading off the UI thread; its frame
                        // reports when the kit actually plays
                    } else if self.doc.kit == Kit::Mod(path) {
                        self.status = Some(format!(
                            "The mod \"{}\" was downloaded and now plays.",
                            done.name
                        ));
                    } else {
                        // use_kit failed (and said why); the file stays in the
                        // Reborn folder, but it is not the song's kit
                        self.fail(format!(
                            "O mod \"{}\" foi baixado, mas não pôde ser usado.",
                            done.name
                        ));
                    }
                } else {
                    self.status = Some(format!("The mod \"{}\" was downloaded.", done.name));
                }
            }
            Err(e) => {
                self.fail(format!(
                    "O mod \"{}\" não pôde ser baixado: {e}; o kit embutido toca.",
                    done.name
                ));
            }
        }
    }

    /// A style mod finished (or could not start): the progress line, and when
    /// none is left, the Mods menu reads the folder again. Only one entry is
    /// taken out: two mods of a style can share an INFO name, so the same name
    /// can be pending twice.
    fn adopt_style_done(&mut self, name: &str, result: Result<PathBuf, String>) {
        if let Some(pos) = self
            .mod_downloads
            .style_pending
            .iter()
            .position(|n| n == name)
        {
            self.mod_downloads.style_pending.remove(pos);
        }
        if let Err(e) = result {
            self.mod_downloads.style_failed = true;
            self.fail(format!("O mod \"{name}\" não pôde ser baixado: {e}"));
        }
        if !self.mod_downloads.style_pending.is_empty() {
            let done = self.mod_downloads.style_total - self.mod_downloads.style_pending.len();
            let total = self.mod_downloads.style_total;
            self.status = Some(format!("Downloading the mods ({done}/{total})…"));
            return;
        }
        self.refresh_mods();
        if self.mod_downloads.style_failed {
            self.fail(
                "Alguns mods não puderam ser baixados; o kit embutido toca. Tente de novo \
                 em Mods > Download Mods by Style….",
            );
            return;
        }
        self.status = Some("The mods are installed.".into());
    }

    /// A standard mod finished (or could not start): the progress line, and
    /// when none is left, the marker (or the retry notice).
    fn adopt_standard_done(&mut self, name: &str, result: Result<PathBuf, String>) {
        self.mod_downloads.standard_pending.retain(|n| n != name);
        if let Err(e) = result {
            self.mod_downloads.standard_failed = true;
            self.fail(format!("O mod padrão \"{name}\" não pôde ser baixado: {e}"));
        }
        if !self.mod_downloads.standard_pending.is_empty() {
            let done =
                self.mod_downloads.standard_total - self.mod_downloads.standard_pending.len();
            let total = self.mod_downloads.standard_total;
            self.status = Some(format!("Downloading the standard mods ({done}/{total})…"));
            return;
        }
        self.finish_standard_downloads();
    }

    /// All the standard mods of this opening are in (or failed): the Mods menu
    /// reads the folder again, and the marker is written when they all
    /// downloaded, so the next opening does not download them again. A failure
    /// writes no marker (the next opening tries again).
    fn finish_standard_downloads(&mut self) {
        self.refresh_mods();
        if self.mod_downloads.standard_failed {
            self.fail(
                "Alguns mods padrão não puderam ser baixados; o kit embutido toca. Serão \
                 tentados de novo na próxima abertura do app.",
            );
            return;
        }
        // the mods are there; when only the marker fails to be written, the
        // next opening downloads them again (they are already there, so it is
        // quick)
        if let Some(marker) = marker_path() {
            let _ = std::fs::write(&marker, b"");
        }
        self.status = Some("The standard mods are installed.".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    /// A collection file of `bytes` (its SHA-256 is the index's).
    fn file_for(bytes: &[u8]) -> collection::File {
        collection::File {
            repo: "rb-mods".into(),
            path: "mods/Test.rbm".into(),
            size: Some(bytes.len() as u64),
            sha256: Some(Sha256::digest(bytes).into()),
            raw_base: None,
        }
    }

    #[test]
    fn standard_mods_are_ten_distinct_names() {
        assert_eq!(STANDARD_MODS.len(), 10);
        let mut names: Vec<&str> = STANDARD_MODS.to_vec();
        assert!(names.iter().all(|n| !n.is_empty()));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10);
    }

    #[test]
    fn song_path_keeps_relative_and_never_escapes() {
        let mut f = file_for(b"x");
        f.path = "songs/Hard Techno/../Evil.rbs".into();
        assert_eq!(
            song_file_path(Path::new("/Songs"), "songs", &f),
            Path::new("/Songs/Hard Techno/Evil.rbs")
        );
    }

    #[test]
    fn already_have_matches_only_the_index_bytes() {
        let dir = std::env::temp_dir().join(format!(
            "orb-mod-download-{}-already-have",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = file_for(b"abc");
        // nothing there yet
        assert!(!already_have(&dir, &file));
        assert_eq!(mod_file_path(&dir, &file), dir.join("Test.rbm"));
        // other bytes are not the mod
        std::fs::write(dir.join("Test.rbm"), b"abd").unwrap();
        assert!(!already_have(&dir, &file));
        // the index's bytes are
        std::fs::write(dir.join("Test.rbm"), b"abc").unwrap();
        assert!(already_have(&dir, &file));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn make_app() -> crate::app::App {
        use std::sync::{Arc, OnceLock};
        static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
        let dir = DIR.get_or_init(|| tempfile::tempdir().unwrap());
        // SAFETY: set once for this test binary; the Reborn mods folder
        // is the empty temp dir, so no real settings or mods are read.
        unsafe { std::env::set_var("ORB_UI_CONFIG", dir.path().join("ui.toml")) };
        static T: OnceLock<Arc<orb_engine::tables::Tables>> = OnceLock::new();
        let tables = T
            .get_or_init(|| Arc::new(orb_engine::tables::Tables::new()))
            .clone();
        let samples = rbm::standard::builtin_samples();
        let (link, audio) = crate::link::Link::new(tables, Some(samples.clone()));
        std::mem::forget(audio);
        let mut app = crate::app::App::with_link(crate::model::Panel::new(), link, None);
        app.disable_kit_library();
        app.samples = Some(samples);
        app.mod_downloads.checked = true;
        app
    }

    /// Elton, 16/12 20:44: 707 loads, 808/909 do not. Switching from a
    /// loaded kit to an absent one downloaded the mod but never
    /// applied it, because adoption required the machine to still be
    /// on Standard while the old kit was playing.
    #[test]
    fn a_downloaded_kit_applies_over_the_kit_already_playing() {
        let mut app = make_app();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let downloaded = root.join("assets/Standard.rbm");
        // a kit is already playing on the 808; the choice names the
        // absent one whose download now lands (as a standard download)
        app.doc.kit_names = ["Kit Novo".into(), orb_cli::mods::STANDARD.into()];
        app.doc.kits = [Kit::Mod(root.join("assets/Standard.rbm")), Kit::Standard];
        app.mod_downloads.standard_pending = vec!["Kit Novo".into()];
        app.mod_downloads.standard_total = 1;
        app.adopt_mod_download(ModDone {
            name: "Kit Novo".into(),
            standard: true,
            result: Ok(downloaded.clone()),
        });
        for _ in 0..1200 {
            if !app.drum_kit_loading() {
                break;
            }
            app.pump_drum_kit_apply();
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(app.doc.kits[0], Kit::Mod(downloaded));
        assert_eq!(app.doc.kit_names[0], "Kit Novo");
    }

    /// A failed collection index must free the queued kit names:
    /// left queued, choosing the kit again answered "already queued"
    /// and never retried the download.
    #[test]
    fn a_failed_index_frees_the_queued_kits_for_a_retry() {
        let mut app = make_app();
        app.mod_downloads.song_mods_queued = vec!["Kit Novo".into()];
        let epoch = app.mod_downloads.index_gen;
        app.mod_downloads
            .tx
            .send(Msg::Index(epoch, Err("sem rede".into())))
            .unwrap();
        app.mod_download_frame();
        assert!(app.mod_downloads.song_mods_queued.is_empty());
        assert!(matches!(app.mod_downloads.index, IndexState::Failed));
    }
}
