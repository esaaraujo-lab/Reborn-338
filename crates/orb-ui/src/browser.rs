//! The in-app file browser (task-046): a modal overlay drawn with egui, used instead of any
//! native dialog to open and save songs (`.rbs`), to choose the export target (path and format
//! `.wav`, `.flac` or `.ogg`, the containers `orb render` writes) and to choose an RBM mod.
//!
//! A component for the menu (task-047). The caller makes a [`Browser`] for a [`Mode`], calls
//! [`Browser::show`] every frame while it is open, and acts on the [`Poll`] it returns:
//!
//! ```ignore
//! let mut browser = Browser::new(Mode::OpenSong, &settings);
//! // every frame:
//! match browser.show(ctx, &mut settings) {
//!     Poll::Open => {}
//!     Poll::Chosen(path) => { /* load, save or export `path` */ }
//!     Poll::Cancelled => { /* drop the browser */ }
//! }
//! ```
//!
//! What it does: lists a folder (folders first, then the files of the mode's extensions, or
//! every file with "All files"), navigates by mouse (click, double click, the Up button, the
//! places and the recent folders on the left) and by keyboard (Up/Down/PageUp/PageDown/Home/End
//! select, Enter opens a folder or accepts a file, Backspace and Alt+Up (Option+Up on macOS) go to
//! the parent, Ctrl/Cmd+L edits the path, typing a letter jumps to the next name that starts with
//! it, Esc cancels). On the web page's song collection the Open song dialog has a Style selector
//! above the list (from the collection index): a style lists that style's songs in every folder,
//! by file name, with the folder as the row's note; All (or any navigation) is the folder view
//! again. The save and export modes have a name field and ask before replacing a file;
//! every problem (a folder that cannot be read, a bad name, a missing folder, a mod orb cannot
//! load) is shown in the dialog. A mod that is not recrypted is listed and marked "needs orb mod
//! recrypt" (docs/rbm.md section 12.4); it cannot be chosen. The folders (songs, mods, recent) are
//! kept in [`Settings`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{
    self, Align, Color32, Context, Event, Frame, Id, Key, Layout, Margin, Modal, Modifiers, Rect,
    RichText, Sense, Stroke, TextEdit, Ui, Vec2,
};

use crate::layout::DIALOG_MARGIN;
use crate::palette::{AMBER, BG, INK, INK_DIM, SLATE_DARK, SLATE_LINE};
use crate::settings::{self, Settings};
use crate::shortcuts;
use crate::value_format::{selectable, selectable_row, selectable_value_row};

/// Android: opens the system screen that grants access to the shared folders
/// (Downloads/Documents). The native app registers it; the browser only shows
/// the button. Scoped storage keeps `Android/data` of other apps unreadable
/// even then, so navigation never relies on it.
static ANDROID_GRANT: std::sync::Mutex<Option<fn()>> = std::sync::Mutex::new(None);

pub fn set_android_grant_hook(f: fn()) {
    if let Ok(mut g) = ANDROID_GRANT.lock() {
        *g = Some(f);
    }
}

/// The shared-storage root on Android, where Downloads/Documents live.
#[cfg(target_os = "android")]
const ANDROID_SHARED: &str = "/storage/emulated/0";

// The art's palette (crates/orb-ui-art/src/svg.rs `pal`); the colors the windows share are in
// `crate::palette`.
const SLATE: Color32 = Color32::from_rgb(0x3b, 0x46, 0x56);
const RED: Color32 = Color32::from_rgb(0xe2, 0x41, 0x3b);
const ORANGE: Color32 = Color32::from_rgb(0xf0, 0x8a, 0x24);
const GOLD: Color32 = Color32::from_rgb(0xcd, 0xb5, 0x4a);

/// A file list row's text: drawn twice, a hair apart, when the row is selected, so the
/// selected label reads bold in its type/status color (docs/ui_spec.md section 27).
fn paint_row_text(
    painter: &egui::Painter,
    pos: egui::Pos2,
    align: egui::Align2,
    text: String,
    font: egui::FontId,
    color: Color32,
    bold: bool,
) {
    painter.text(pos, align, &text, font.clone(), color);
    if bold {
        painter.text(pos + Vec2::new(0.4, 0.0), align, text, font, color);
    }
}

/// A list row's height: a target, so at the 24-point floor (docs/ui_spec.md section 27).
const ROW_H: f32 = crate::value_format::MIN_TARGET;

/// What the browser is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// An existing `.rbs` song.
    OpenSong,
    /// A `.rbs` song to write (an existing file is replaced after a confirmation).
    SaveSong,
    /// The audio file to write: `.wav`, `.flac` or `.ogg`.
    Export,
    /// The MIDI file to write: `.mid` or `.midi` (the plugin's "Converter para
    /// MIDI", through this browser, not a native dialog: a native dialog from
    /// the plugin window leaves the editor black on macOS).
    ExportMidi,
    /// A standard `.rbs` song to write: the song as a plain ReBirth file.
    ExportStandardRbs,
    /// An existing `.rbm` mod.
    ChooseMod,
    /// An existing audio file for a 707 lane (Android's LOAD picker;
    /// desktop keeps its native dialog, the web its file input).
    OpenSample,
}

impl Mode {
    fn title(self) -> &'static str {
        match self {
            Mode::OpenSong => "Open song",
            Mode::SaveSong => "Save song",
            Mode::Export => "Export audio",
            Mode::ExportMidi => "Export MIDI",
            Mode::ExportStandardRbs => "Export standard .rbs",
            Mode::ChooseMod => "Choose mod",
            Mode::OpenSample => "Load sample",
        }
    }

    fn button(self) -> &'static str {
        match self {
            Mode::OpenSong | Mode::ChooseMod | Mode::OpenSample => "Open",
            Mode::SaveSong => "Save",
            Mode::Export | Mode::ExportMidi | Mode::ExportStandardRbs => "Export",
        }
    }

    fn writes(self) -> bool {
        matches!(
            self,
            Mode::SaveSong | Mode::Export | Mode::ExportMidi | Mode::ExportStandardRbs
        )
    }
}

/// The container of an exported file, chosen by the extension as `orb render` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Wav,
    /// 24-bit WAV (Master Rack F38): the same `.wav` extension as [`ExportFormat::Wav`],
    /// told apart by the chosen format, not the path ([`ExportFormat::from_extension`]
    /// of "wav" stays 16-bit).
    Wav24,
    Flac,
    Ogg,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 4] = [
        ExportFormat::Wav,
        ExportFormat::Wav24,
        ExportFormat::Flac,
        ExportFormat::Ogg,
    ];
    /// The formats the Export browser offers: all natively; FLAC only on the web, whose Export
    /// asks the browser where to save and has no format choice (the user's decision of
    /// 2026-11-27, narrowing task-170's WAV and FLAC).
    #[cfg(not(target_arch = "wasm32"))]
    pub const OFFERED: &[ExportFormat] = &Self::ALL;
    #[cfg(target_arch = "wasm32")]
    pub const OFFERED: &[ExportFormat] = &[ExportFormat::Flac];

    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Wav | ExportFormat::Wav24 => "wav",
            ExportFormat::Flac => "flac",
            ExportFormat::Ogg => "ogg",
        }
    }

    /// The format button's text: the extension, the 24-bit WAV named as such.
    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Wav24 => "wav 24-bit",
            f => f.extension(),
        }
    }

    pub fn from_extension(ext: Option<&str>) -> Option<Self> {
        let ext = ext?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|f| f.extension() == ext)
    }

    /// The format a chosen export path asks for.
    pub fn of_path(path: &Path) -> Option<Self> {
        Self::from_extension(path.extension().and_then(|e| e.to_str()))
    }
}

/// What a frame of the browser decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Poll {
    /// Still open.
    Open,
    /// The user chose this path (for the writing modes: after the overwrite confirmation).
    Chosen(PathBuf),
    /// The user closed it without choosing.
    Cancelled,
}

/// Whether a mod file is usable by orb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModStatus {
    Ready,
    /// Parses, but is not recrypted (docs/rbm.md section 12.4).
    NeedsRecrypt,
    /// Not an RBM file.
    Invalid(String),
}

impl ModStatus {
    /// Reads the mod at `path` the way `orb` does to decide whether it can load its samples.
    pub fn of(path: &Path) -> Self {
        let data = match orb_cli::fs::read(path) {
            Ok(d) => d,
            Err(e) => return ModStatus::Invalid(format!("cannot read: {e}")),
        };
        let rbm = match rbm::Rbm::parse(data) {
            Ok(r) => r,
            Err(e) => return ModStatus::Invalid(e.to_string()),
        };
        match rbm::KeyTable::embedded(&rbm) {
            Some(t) if rbm.slots_covered(&t) => ModStatus::Ready,
            _ => ModStatus::NeedsRecrypt,
        }
    }
}

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    path: PathBuf,
    dir: bool,
    size: u64,
}

pub struct Browser {
    mode: Mode,
    dir: PathBuf,
    path_text: String,
    name: String,
    format: ExportFormat,
    show_all: bool,
    /// The styles of the collection's songs, by their path in the page's memory file system
    /// (`/rb-songs/songs/...`): the style filter's data, from the collection index; empty
    /// outside the web page's collection, where the dialog has no filter.
    styles: HashMap<PathBuf, String>,
    /// The style the list shows, none for all songs (the folder view).
    style_filter: Option<String>,
    entries: Vec<Entry>,
    selected: Option<usize>,
    error: Option<String>,
    /// The errors of the settings writes (the recent-folder note, "Use as ... folder"): they
    /// are not about the dialog's input, the app shows them in its error banner
    /// ([`Browser::take_failures`], task-130).
    failures: Vec<String>,
    /// A path that exists and waits for the overwrite confirmation.
    confirm: Option<PathBuf>,
    mods: HashMap<PathBuf, ModStatus>,
    scroll: f32,
    view_h: f32,
    /// The height of the status part (the "All files" row to the buttons) with no error and no
    /// question, and how much taller it was in the last frame.
    status_base: f32,
    status_extra: f32,
    /// The distance between the tops of two rows: the row height plus the item spacing that
    /// `ScrollArea::show_rows` and the layout both add (task-285).
    row_pitch: f32,
    scroll_to_selected: bool,
    /// With `scroll_to_selected`: put the row in the middle of the list (going Up) instead of
    /// scrolling just enough to show it.
    center_selected: bool,
    first_frame: bool,
    /// Where the widgets were drawn in the last frame, by name (`row:NAME`, `place:LABEL`,
    /// `button:LABEL`): lets tests (and a UI test driver) click them.
    hits: Vec<(String, Rect)>,
}

/// The height of the Places column with no recent folder: the least the list's row is high.
const PLACES_H: f32 = 199.0;
/// The least the list is high when the status lines take room.
const MIN_BODY_H: f32 = 60.0;
/// The folder of the user's own songs, pinned first in the browser (Elton, 2026-12-06).
const ELTON_MATIC: &str = "Elton Matic";

impl Browser {
    /// A browser for `mode`, starting in the folder of the last file chosen in its kind (songs
    /// and export share one, mods have their own) while it exists, else the songs folder
    /// (songs, export) or the mods folder (mods) of `settings`, else the documents folder.
    pub fn new(mode: Mode, settings: &Settings) -> Self {
        let (last, configured) = match mode {
            Mode::ChooseMod => (&settings.last_mod_dir, &settings.mods_dir),
            _ => (&settings.last_song_dir, &settings.songs_dir),
        };
        let dir = [last, configured]
            .into_iter()
            .flatten()
            .find(|d| orb_cli::fs::is_dir(d))
            .cloned()
            .unwrap_or_else(settings::documents_dir);
        // A sample LOAD starts where samples are downloaded to, and an
        // export starts in the shared Download folder, where the user can
        // actually see the file: the songs folder lives under Android/data,
        // which file managers hide, so an export there looked unsaved
        // (Elton, 2026-12-18). The grant button is in the dialog when the
        // shared folder is not accessible yet.
        #[cfg(target_os = "android")]
        let dir = if matches!(
            mode,
            Mode::OpenSample | Mode::Export | Mode::ExportMidi | Mode::ExportStandardRbs
        ) {
            let downloads = PathBuf::from(ANDROID_SHARED).join("Download");
            if orb_cli::fs::is_dir(&downloads) {
                downloads
            } else {
                dir
            }
        } else {
            dir
        };
        let mut b = Self {
            mode,
            dir: dir.clone(),
            path_text: String::new(),
            name: String::new(),
            format: ExportFormat::Wav,
            show_all: false,
            styles: HashMap::new(),
            style_filter: None,
            entries: Vec::new(),
            selected: None,
            error: None,
            failures: Vec::new(),
            confirm: None,
            mods: HashMap::new(),
            scroll: 0.0,
            view_h: 0.0,
            status_base: 0.0,
            status_extra: 0.0,
            // Only the value before the first frame: egui's default item spacing is 3; `draw_list`
            // reads the real one.
            row_pitch: ROW_H + 3.0,
            scroll_to_selected: false,
            center_selected: false,
            first_frame: true,
            hits: Vec::new(),
        };
        b.go(dir);
        b
    }

    /// An explicit start-folder override: starts in `dir` when it is a folder, whatever the
    /// settings remember. The app does not use it; tests do.
    pub fn with_dir(mut self, dir: &Path) -> Self {
        if orb_cli::fs::is_dir(dir) {
            self.go(dir.to_path_buf());
        }
        self
    }

    /// The styles of the collection's songs, by their path in the page's memory file system:
    /// with them the Open song dialog gains a style filter. The web page sets them from the
    /// collection index; the standalone app has none.
    pub fn with_styles(mut self, styles: HashMap<PathBuf, String>) -> Self {
        self.styles = styles;
        self
    }

    /// The suggested file name of a writing mode ("song.rbs"); an export takes the format from
    /// its extension.
    pub fn with_name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        if let Some(f) =
            ExportFormat::from_extension(Path::new(name).extension().and_then(|e| e.to_str()))
        {
            self.format = f;
        }
        self
    }

    /// The rectangle a widget had in the last frame (`row:NAME`, `place:LABEL`,
    /// `recent:LABEL`, `button:LABEL`).
    pub fn hit(&self, name: &str) -> Option<Rect> {
        self.hits.iter().find(|(n, _)| n == name).map(|(_, r)| *r)
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The text of the dialog's error line, if any.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// The path waiting for the overwrite confirmation, if any.
    pub fn pending_overwrite(&self) -> Option<&Path> {
        self.confirm.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn format(&self) -> ExportFormat {
        self.format
    }

    /// The listed entries' names, in order (folders first).
    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    pub fn selected_name(&self) -> Option<&str> {
        self.selected.map(|i| self.entries[i].name.as_str())
    }

    pub fn set_show_all(&mut self, all: bool) {
        self.show_all = all;
        self.reload();
    }

    /// The styles the filter offers, with their song counts, most songs first.
    pub fn style_options(&self) -> Vec<(String, usize)> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for s in self.styles.values() {
            *counts.entry(s.as_str()).or_default() += 1;
        }
        let mut out: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(s, n)| (s.to_string(), n))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    /// Shows the songs of `style`, or all songs in the folder view for none.
    pub fn set_style_filter(&mut self, style: Option<String>) {
        if style != self.style_filter {
            self.style_filter = style;
            self.reload();
        }
    }

    /// The songs of `style` in the collection, in every folder, by file name: the style
    /// filter's list (no folders).
    fn style_entries(&self, style: &str) -> Vec<Entry> {
        let mut out: Vec<Entry> = self
            .styles
            .iter()
            .filter(|(_, s)| s.as_str() == style)
            .filter_map(|(p, _)| {
                Some(Entry {
                    name: p.file_name()?.to_string_lossy().into_owned(),
                    path: p.clone(),
                    dir: false,
                    size: 0,
                })
            })
            .collect();
        out.sort_by(|a, b| (a.name.to_lowercase(), &a.path).cmp(&(b.name.to_lowercase(), &b.path)));
        out
    }

    /// The extensions the mode lists (lowercase).
    fn extensions(&self) -> Vec<&'static str> {
        match self.mode {
            Mode::OpenSong | Mode::SaveSong => vec!["rbs", "rbse", "rbsx"],
            Mode::ExportStandardRbs => vec!["rbs"],
            Mode::Export => vec![self.format.extension()],
            Mode::ExportMidi => vec!["mid", "midi"],
            Mode::ChooseMod => vec!["rbm"],
            Mode::OpenSample => vec!["wav", "aiff", "aif", "aifc", "mp3", "flac", "ogg", "oga"],
        }
    }

    /// Lists `dir` and makes it the current folder; on an error the folder stays and the error
    /// is shown. Navigation leaves the style filter: the folder view is the list again.
    pub fn go(&mut self, dir: PathBuf) {
        let dir = clean(dir);
        match self.read_entries(&dir) {
            Ok(entries) => {
                self.dir = dir;
                self.path_text = self.dir.display().to_string();
                self.entries = entries;
                self.selected = None;
                self.scroll = 0.0;
                self.error = None;
                self.confirm = None;
                self.style_filter = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn reload(&mut self) {
        let keep = self.selected_name().map(str::to_string);
        match self.style_filter.clone() {
            Some(style) => {
                self.entries = self.style_entries(&style);
                self.selected = None;
                self.scroll = 0.0;
                self.error = None;
                self.confirm = None;
            }
            None => {
                let dir = self.dir.clone();
                self.go(dir);
            }
        }
        self.selected = keep.and_then(|n| self.entries.iter().position(|e| e.name == n));
    }

    fn read_entries(&self, dir: &Path) -> Result<Vec<Entry>, String> {
        let rd = orb_cli::fs::read_dir(dir).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                #[cfg(target_os = "android")]
                return "Sem acesso a esta pasta. Use Songs/Mods, ou toque em \"Permitir acesso às pastas\" e conceda o acesso para navegar em Downloads/Documents.".to_string();
                #[cfg(not(target_os = "android"))]
                return format!("{}: sem permissão de leitura.", dir.display());
            }
            format!("{}: cannot open: {e}", dir.display())
        })?;
        let exts = self.extensions();
        let mut out = Vec::new();
        for path in rd {
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            // `metadata` follows links, so a link to a folder is a folder.
            let Ok(md) = orb_cli::fs::metadata(&path) else {
                continue;
            };
            let dir = md.is_dir;
            if !dir && !self.show_all {
                let ext = path
                    .extension()
                    .and_then(|x| x.to_str())
                    .map(str::to_ascii_lowercase);
                if !ext.is_some_and(|x| exts.contains(&x.as_str())) {
                    continue;
                }
            }
            out.push(Entry {
                name,
                path,
                dir,
                size: md.len,
            });
        }
        // Folders first, the user's own folder first among them, the rest by name.
        out.sort_by_key(|e| {
            (
                !e.dir,
                !(e.dir && e.name == ELTON_MATIC),
                e.name.to_lowercase(),
            )
        });
        Ok(out)
    }

    /// Goes to the parent folder, selecting the folder that was left and scrolling it to the
    /// middle of the list (as near as the list's ends allow).
    pub fn up(&mut self) {
        let Some(parent) = self.dir.parent().map(Path::to_path_buf) else {
            return;
        };
        // Android: the app folder lives under Android/data, whose parent the
        // system never lets any app list. Up from there goes to the shared
        // root (Downloads/Documents) instead of a raw permission error.
        #[cfg(target_os = "android")]
        let parent = if parent.ends_with("Android/data") || parent.ends_with("Android/obb") {
            PathBuf::from(ANDROID_SHARED)
        } else {
            parent
        };
        let left = self
            .dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        self.go(parent);
        self.selected = left.and_then(|n| self.entries.iter().position(|e| e.name == n));
        self.scroll_to_selected = true;
        self.center_selected = true;
    }

    /// Moves the selection by `delta` rows (clamped); `None` selects the first or last.
    pub fn move_selection(&mut self, delta: isize) {
        if self.entries.is_empty() {
            return;
        }
        let last = self.entries.len() as isize - 1;
        let from = self
            .selected
            .map_or(if delta > 0 { -1 } else { last + 1 }, |i| i as isize);
        self.select((from + delta).clamp(0, last) as usize);
    }

    pub fn select(&mut self, i: usize) {
        self.selected = Some(i);
        self.scroll_to_selected = true;
        // A choice in the list replaces a path typed and left in the path bar.
        self.path_text = self.dir.display().to_string();
        self.confirm = None;
        self.error = None;
        let e = &self.entries[i];
        if !e.dir && self.mode.writes() {
            self.name = e.name.clone();
            if let Some(f) = ExportFormat::of_path(&e.path) {
                self.format = f;
            }
        }
    }

    /// Selects the first entry after the selection whose name starts with `prefix`
    /// (case-insensitive).
    pub fn type_ahead(&mut self, prefix: &str) {
        let p = prefix.to_lowercase();
        let n = self.entries.len();
        let start = self.selected.map_or(0, |i| i + 1);
        if let Some(i) = (0..n)
            .map(|k| (start + k) % n)
            .find(|&i| self.entries[i].name.to_lowercase().starts_with(&p))
        {
            self.select(i);
        }
    }

    /// Replaces the extension of the name with the one of `format` (the export format buttons).
    pub fn set_format(&mut self, format: ExportFormat) {
        self.format = format;
        if !self.name.is_empty() {
            let stem = Path::new(&self.name)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.name = format!("{stem}.{}", format.extension());
        }
        self.reload();
    }

    /// Enter on the path bar: a folder is entered, a file is chosen.
    pub fn go_to_text(&mut self, settings: &mut Settings) -> Poll {
        let text = self.path_text.trim();
        let p = expand_home(text);
        let p = if p.is_relative() { self.dir.join(p) } else { p };
        if orb_cli::fs::is_dir(&p) {
            self.go(p);
            Poll::Open
        } else if orb_cli::fs::is_file(&p) && !self.mode.writes() {
            self.finish(p, settings)
        } else if orb_cli::fs::is_file(&p) {
            self.error = Some(format!(
                "{text} is a file; type its name in the Name field, or enter a folder here."
            ));
            Poll::Open
        } else {
            self.error = Some(format!("{}: no such folder", text));
            Poll::Open
        }
    }

    /// True when the path bar holds something other than the current folder (the user typed or
    /// pasted a path there).
    fn path_edited(&self) -> bool {
        self.path_text.trim() != self.dir.display().to_string()
    }

    /// The main button (Open, Save, Choose): what Enter does. A path typed in the path bar goes
    /// first (a folder is entered, a file is chosen, a relative name resolves in the current
    /// folder), as Enter in the path bar does; otherwise the list's selection or the typed name.
    pub fn press_button(&mut self, settings: &mut Settings) -> Poll {
        if self.path_edited() {
            self.go_to_text(settings)
        } else {
            self.activate(settings)
        }
    }

    /// Enter (or a double click) on the list: enters the selected folder, accepts the selected
    /// file or the typed name.
    pub fn activate(&mut self, settings: &mut Settings) -> Poll {
        if let Some(i) = self.selected
            && self.entries[i].dir
        {
            let p = self.entries[i].path.clone();
            self.go(p);
            return Poll::Open;
        }
        self.accept(settings)
    }

    /// The path the dialog would choose now, or why it cannot.
    pub fn target(&self) -> Result<PathBuf, String> {
        if !self.mode.writes() {
            return match self.selected.map(|i| &self.entries[i]) {
                Some(e) if !e.dir => Ok(e.path.clone()),
                _ => Err("Select a file first.".into()),
            };
        }
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Type a file name.".into());
        }
        if let Some(c) = name
            .chars()
            .find(|c| c.is_control() || "/\\:*?\"<>|".contains(*c))
        {
            return Err(format!("The name cannot contain {c:?}."));
        }
        let ext = Path::new(name).extension().and_then(|e| e.to_str());
        let name = match self.mode {
            Mode::SaveSong => {
                if ext.is_some_and(|e| {
                    e.eq_ignore_ascii_case("rbs")
                        || e.eq_ignore_ascii_case("rbse")
                        || e.eq_ignore_ascii_case("rbsx")
                }) {
                    name.to_string()
                } else {
                    format!("{name}.rbs")
                }
            }
            Mode::ExportMidi => {
                if ext.is_some_and(|e| {
                    e.eq_ignore_ascii_case("mid") || e.eq_ignore_ascii_case("midi")
                }) {
                    name.to_string()
                } else {
                    format!("{name}.mid")
                }
            }
            _ => match (ext, ExportFormat::from_extension(ext)) {
                (_, Some(_)) => name.to_string(),
                (None, _) => format!("{name}.{}", self.format.extension()),
                (Some(_), None) => {
                    return Err("The extension must be .wav, .flac or .ogg.".into());
                }
            },
        };
        Ok(self.dir.join(name))
    }

    /// Validates the target and chooses it; an existing file of a writing mode first asks
    /// (see [`Browser::pending_overwrite`]).
    pub fn accept(&mut self, settings: &mut Settings) -> Poll {
        let path = match self.target() {
            Ok(p) => p,
            Err(e) => {
                self.error = Some(e);
                return Poll::Open;
            }
        };
        if self.mode.writes() {
            if orb_cli::fs::is_dir(&path) {
                self.error = Some(format!("{} is a folder.", path.display()));
                return Poll::Open;
            }
            if !orb_cli::fs::is_dir(&self.dir) {
                self.error = Some(format!(
                    "{}: the folder does not exist.",
                    self.dir.display()
                ));
                return Poll::Open;
            }
            if orb_cli::fs::metadata(&self.dir).is_ok_and(|m| m.readonly) {
                self.error = Some(format!("{}: the folder is read-only.", self.dir.display()));
                return Poll::Open;
            }
            if orb_cli::fs::exists(&path) {
                self.error = None;
                self.confirm = Some(path);
                return Poll::Open;
            }
        }
        self.finish(path, settings)
    }

    /// Yes to the overwrite question.
    pub fn confirm_overwrite(&mut self, settings: &mut Settings) -> Poll {
        match self.confirm.take() {
            Some(p) => self.finish(p, settings),
            None => Poll::Open,
        }
    }

    /// No to the overwrite question.
    pub fn decline_overwrite(&mut self) {
        self.confirm = None;
    }

    fn finish(&mut self, path: PathBuf, settings: &mut Settings) -> Poll {
        if self.mode == Mode::ChooseMod {
            match ModStatus::of(&path) {
                ModStatus::Ready => {}
                ModStatus::NeedsRecrypt => {
                    self.error = Some(format!(
                        "{}: not recrypted. Run `orb mod recrypt --rb20ful RB20FUL.DAT FILE \
                         -o OUT.rbm` once and choose OUT.rbm.",
                        path.display()
                    ));
                    return Poll::Open;
                }
                ModStatus::Invalid(e) => {
                    self.error = Some(format!("{}: {e}", path.display()));
                    return Poll::Open;
                }
            }
        } else if !self.mode.writes() && !orb_cli::fs::is_file(&path) {
            self.error = Some(format!("{}: no such file.", path.display()));
            return Poll::Open;
        }
        if let Some(dir) = path.parent() {
            settings.note_recent(dir);
            match self.mode {
                Mode::ChooseMod => settings.set_last_mod_dir(Some(dir.to_path_buf())),
                // a sample folder is not the songs folder; on Android the
                // export folder is Downloads, also not the songs folder:
                // Open/Save Song keep opening in Songs
                Mode::OpenSample => {}
                #[cfg(target_os = "android")]
                Mode::Export | Mode::ExportMidi | Mode::ExportStandardRbs => {}
                _ => settings.set_last_song_dir(Some(dir.to_path_buf())),
            }
            if let Err(e) = settings.save() {
                // The choice stands; the failed note does not block it, the app shows it.
                self.failures.push(e);
            }
        }
        Poll::Chosen(path)
    }

    fn mod_status(&mut self, path: &Path) -> ModStatus {
        self.mods
            .entry(path.to_path_buf())
            .or_insert_with(|| ModStatus::of(path))
            .clone()
    }

    /// Draws the dialog over the app and handles its input for one frame.
    pub fn show(&mut self, ctx: &Context, settings: &mut Settings) -> Poll {
        let name_id = Id::unique("orb_browser_name");
        let path_id = Id::unique("orb_browser_path");
        let mut poll = Poll::Open;
        let screen = ctx.content_rect();
        // the frame (10 points of margin and the stroke) is outside the width
        let width = (screen.width() - 2.0 * DIALOG_MARGIN - 22.0).clamp(240.0, 620.0);
        // Portrait phone: the 130pt Places column would squeeze the list
        // to a slit; Places become a chip row above a full-width list.
        let narrow = width < 520.0;
        // the style filter row, when the dialog has one, takes its height from the list, so
        // the dialog never grows past the window
        let style_row_h = if self.show_style_row() { 26.0 } else { 0.0 };
        let places_row_h = if narrow { 78.0 } else { 0.0 };
        let list_h = (screen.height() - 230.0 - style_row_h - places_row_h).clamp(80.0, 270.0);
        // The row of the Places column and the list: the Places column's height with no recent
        // folder (PLACES_H) at least, as before the list filled the row (task-297); the
        // status lines the dialog shows (an error, the overwrite question) take their height
        // from it, so the dialog never grows past the window.
        let body_h = if narrow {
            (list_h - self.status_extra).max(MIN_BODY_H)
        } else {
            (list_h.max(PLACES_H) - self.status_extra).max(MIN_BODY_H)
        };

        self.hits.clear();
        // Keys first, so the widgets do not take them.
        let path_focus = ctx.memory(|m| m.has_focus(path_id));
        let name_focus = ctx.memory(|m| m.has_focus(name_id));
        let typing = path_focus || name_focus;
        let key = |k: Key, m: Modifiers| ctx.input_mut(|i| i.consume_key(m, k));
        if self.confirm.is_some() {
            // The safe answer is the default: Enter, Esc and N go back, only Y replaces. The
            // typed letters must not reach the Name field behind the question.
            let yes = key(Key::Y, Modifiers::NONE);
            let no = key(Key::Enter, Modifiers::NONE)
                || key(Key::Escape, Modifiers::NONE)
                || key(Key::N, Modifiers::NONE);
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Text(_))));
            if yes {
                poll = self.confirm_overwrite(settings);
            } else if no {
                self.decline_overwrite();
            }
        } else {
            if key(Key::Escape, Modifiers::NONE) {
                return Poll::Cancelled;
            }
            // Alt+Up first: `consume_key` ignores an extra Alt, so the plain Up would take it.
            if key(Key::ArrowUp, Modifiers::ALT)
                || (!typing && key(Key::Backspace, Modifiers::NONE))
            {
                self.up();
            }
            if key(Key::ArrowDown, Modifiers::NONE) {
                self.move_selection(1);
            }
            if key(Key::ArrowUp, Modifiers::NONE) {
                self.move_selection(-1);
            }
            let page = (self.view_h / self.row_pitch).max(2.0) as isize - 1;
            if key(Key::PageDown, Modifiers::NONE) {
                self.move_selection(page);
            }
            if key(Key::PageUp, Modifiers::NONE) {
                self.move_selection(-page);
            }
            if !typing && key(Key::Home, Modifiers::NONE) && !self.entries.is_empty() {
                self.select(0);
            }
            if !typing && key(Key::End, Modifiers::NONE) && !self.entries.is_empty() {
                self.select(self.entries.len() - 1);
            }
            if ctx.input_mut(|i| shortcuts::consume_in(i, &shortcuts::EDIT_PATH)) {
                ctx.memory_mut(|m| m.request_focus(path_id));
            }
            if key(Key::Enter, Modifiers::NONE) {
                poll = if path_focus {
                    self.go_to_text(settings)
                } else if name_focus {
                    self.accept(settings)
                } else {
                    self.activate(settings)
                };
            }
            if !typing {
                let typed: String = ctx.input(|i| {
                    i.events
                        .iter()
                        .filter_map(|e| match e {
                            Event::Text(t) => Some(t.as_str()),
                            _ => None,
                        })
                        .collect()
                });
                if !typed.trim().is_empty() {
                    self.type_ahead(typed.trim());
                }
            }
        }
        if poll != Poll::Open {
            return poll;
        }

        let frame = Frame::new()
            .fill(SLATE_DARK)
            .stroke(Stroke::new(1.0, SLATE_LINE))
            .inner_margin(Margin::same(10))
            .corner_radius(3.0);
        let modal = Modal::new(Id::unique("orb_browser"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(170));
        let first = std::mem::take(&mut self.first_frame);
        let resp = modal.show(ctx, |ui| {
            // fixed width both ways: a wide row (the style filter) must
            // not widen the modal and shift it left off-center (15/12)
            ui.set_width(width);
            ui.set_max_width(width);
            style(ui);
            ui.label(
                RichText::new(self.mode.title())
                    .color(INK)
                    .strong()
                    .size(15.0),
            );
            ui.add_space(4.0);
            self.path_row(ui, path_id);
            ui.add_space(4.0);
            if self.show_style_row() {
                self.style_row(ui);
                ui.add_space(4.0);
            }
            if narrow {
                self.places_row(ui, settings);
                ui.add_space(4.0);
                if self.draw_list(ui, body_h) {
                    poll = self.activate(settings);
                }
            } else {
                ui.horizontal_top(|ui| {
                    self.sidebar(ui, settings, body_h);
                    ui.vertical(|ui| {
                        // The Places column sets the row's height when it is taller than the list:
                        // the list takes all of it, so no gap is left below the list.
                        if self.draw_list(ui, body_h) {
                            poll = self.activate(settings);
                        }
                    });
                });
            }
            ui.add_space(4.0);
            if self.mode.writes() {
                // Narrow (portrait phone at zoom 1.3): the name field and the
                // four format buttons cannot share a row — the row overflowed
                // the fixed dialog width and egui shifted the modal left off
                // the screen (Elton, 2026-12-18, same defect as the Master
                // window). Formats get their own wrapped row.
                let formats_inline = self.mode == Mode::Export && !narrow;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Name").color(INK_DIM));
                    let w = ui.available_width() - if formats_inline { 245.0 } else { 0.0 };
                    ui.add(
                        TextEdit::singleline(&mut self.name)
                            .id(name_id)
                            .desired_width(w.max(60.0)),
                    );
                    if formats_inline {
                        for &f in ExportFormat::OFFERED {
                            let on = self.format == f;
                            let r = selectable(ui, on, f.label());
                            self.hits.push((format!("format:{}", f.label()), r.rect));
                            if r.clicked() && !on {
                                self.set_format(f);
                            }
                        }
                    }
                });
                if self.mode == Mode::Export && narrow {
                    ui.horizontal_wrapped(|ui| {
                        for &f in ExportFormat::OFFERED {
                            let on = self.format == f;
                            let r = selectable(ui, on, f.label());
                            self.hits.push((format!("format:{}", f.label()), r.rect));
                            if r.clicked() && !on {
                                self.set_format(f);
                            }
                        }
                    });
                }
                if first {
                    ui.memory_mut(|m| m.request_focus(name_id));
                }
            }
            let status_top = ui.cursor().top();
            self.status_and_buttons(ui, settings, &mut poll);
            let status_h = ui.cursor().top() - status_top;
            if self.error.is_none() && self.confirm.is_none() {
                self.status_base = status_h;
            }
            let extra = if self.status_base > 0.0 {
                (status_h - self.status_base).max(0.0)
            } else {
                0.0
            };
            // the list gives it back in the next frame
            if (extra - self.status_extra).abs() > 0.5 {
                self.status_extra = extra;
                ui.ctx().request_repaint();
            }
        });
        self.hits.push(("dialog".into(), resp.response.rect));
        if resp.should_close() && self.confirm.is_none() && poll == Poll::Open {
            return Poll::Cancelled;
        }
        poll
    }

    fn path_row(&mut self, ui: &mut Ui, path_id: Id) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.dir.parent().is_some(), egui::Button::new("Up"))
                .on_hover_text(if cfg!(target_os = "macos") {
                    "Parent folder (Backspace, Option+Up)"
                } else {
                    "Parent folder (Backspace, Alt+Up)"
                })
                .clicked()
            {
                self.up();
            }
            let r = ui.add(
                TextEdit::singleline(&mut self.path_text)
                    .id(path_id)
                    .desired_width(f32::INFINITY),
            );
            let tip = format!(
                "{} edits the path; Enter goes there",
                shortcuts::text(ui.ctx(), &shortcuts::EDIT_PATH)
            );
            r.on_hover_text(tip);
        });
    }

    /// Whether the dialog shows the style filter: the collection's Open song dialog, with
    /// styles from the index.
    fn show_style_row(&self) -> bool {
        !self.styles.is_empty() && self.mode == Mode::OpenSong
    }

    /// The style filter row: a selector of the styles the index lists, with their counts. A
    /// combo box: the styles do not fit in one row of buttons, and the dialog is narrow on a
    /// phone.
    fn style_row(&mut self, ui: &mut Ui) {
        let options = self.style_options();
        let total: usize = options.iter().map(|(_, n)| n).sum();
        let mut filter = self.style_filter.clone();
        let label = match &filter {
            None => format!("All ({total})"),
            Some(s) => format!(
                "{s} ({})",
                options.iter().find(|(o, _)| o == s).map_or(0, |(_, n)| *n)
            ),
        };
        let r = egui::ComboBox::from_label("Style")
            .width((ui.available_width() - 56.0).max(120.0))
            .selected_text(label)
            .show_ui(ui, |ui| {
                selectable_value_row(ui, &mut filter, None, format!("All ({total})"));
                for (style, n) in &options {
                    selectable_value_row(
                        ui,
                        &mut filter,
                        Some(style.clone()),
                        format!("{style} ({n})"),
                    );
                }
            });
        self.hits.push(("style:filter".into(), r.response.rect));
        if filter != self.style_filter {
            self.set_style_filter(filter);
        }
    }

    /// Portrait layout: Places as a wrapping chip row (plus the Android
    /// grant button), so the file list keeps the dialog's full width and
    /// every button stays reachable with the keyboard up.
    fn places_row(&mut self, ui: &mut Ui, settings: &mut Settings) {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = settings;
            let p = PathBuf::from(crate::web::COLLECTION_SONGS);
            if orb_cli::fs::is_dir(&p) {
                let r = selectable_row(ui, self.dir.starts_with(&p), "Song collection")
                    .on_hover_text(p.display().to_string());
                self.hits.push(("place:Song collection".into(), r.rect));
                if r.clicked() {
                    self.go(p);
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut places: Vec<(String, PathBuf)> = Vec::new();
            places.push((
                "Songs".into(),
                settings
                    .songs_dir
                    .clone()
                    .unwrap_or_else(settings::documents_dir),
            ));
            places.push((
                "Mods".into(),
                settings
                    .mods_dir
                    .clone()
                    .unwrap_or_else(settings::documents_dir),
            ));
            #[cfg(target_os = "android")]
            {
                let shared = PathBuf::from(ANDROID_SHARED);
                places.push(("Downloads".into(), shared.join("Download")));
                places.push(("Documents".into(), shared.join("Documents")));
            }
            #[cfg(not(target_os = "android"))]
            {
                places.push(("Documents".into(), settings::documents_dir()));
                if let Some(h) = settings::home_dir() {
                    places.push(("Home".into(), h));
                }
            }
            ui.horizontal_wrapped(|ui| {
                for (label, p) in places {
                    let r = ui
                        .selectable_label(self.dir == p, label.as_str())
                        .on_hover_text(p.display().to_string());
                    self.hits.push((format!("place:{label}"), r.rect));
                    if r.clicked() {
                        self.go(p);
                    }
                }
            });
            #[cfg(target_os = "android")]
            {
                let b = ui.button("Permitir acesso às pastas");
                self.hits
                    .push(("button:Permitir acesso às pastas".into(), b.rect));
                if b.clicked()
                    && let Ok(g) = ANDROID_GRANT.lock()
                    && let Some(f) = *g
                {
                    f();
                }
            }
        }
    }

    /// Draws the Places column in `height`: what does not fit scrolls, so the recent folders
    /// never make the dialog taller.
    fn sidebar(&mut self, ui: &mut Ui, settings: &mut Settings, height: f32) {
        let size = Vec2::new(130.0, height);
        ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
            ui.set_width(130.0);
            egui::ScrollArea::vertical()
                .id_salt("orb_browser_sidebar")
                .auto_shrink([false, false])
                .max_height(height)
                .show(ui, |ui| {
                    ui.set_width(124.0);
                    self.sidebar_body(ui, settings);
                });
        });
    }

    fn sidebar_body(&mut self, ui: &mut Ui, settings: &mut Settings) {
        // the web page (task-174, the user's review of 2026-11-27): the in-app browser is File >
        // Open from Collection...'s, so its one place is the song collection; the page has no songs
        // or mods folder to use, no home and no recent folders of the computer
        #[cfg(target_arch = "wasm32")]
        {
            let _ = settings;
            ui.label(RichText::new("Places").color(INK_DIM));
            let p = PathBuf::from(crate::web::COLLECTION_SONGS);
            if orb_cli::fs::is_dir(&p) {
                let r = selectable_row(ui, self.dir.starts_with(&p), "Song collection")
                    .on_hover_text(p.display().to_string());
                self.hits.push(("place:Song collection".into(), r.rect));
                if r.clicked() {
                    self.go(p);
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut places: Vec<(String, PathBuf)> = Vec::new();
            let songs = settings
                .songs_dir
                .clone()
                .unwrap_or_else(settings::documents_dir);
            let mods = settings
                .mods_dir
                .clone()
                .unwrap_or_else(settings::documents_dir);
            places.push(("Songs".into(), songs));
            places.push(("Mods".into(), mods));
            #[cfg(target_os = "android")]
            {
                // Shared folders the user actually downloads to; Home/Documents
                // of the private app folder only confused navigation.
                let shared = PathBuf::from(ANDROID_SHARED);
                places.push(("Downloads".into(), shared.join("Download")));
                places.push(("Documents".into(), shared.join("Documents")));
            }
            #[cfg(not(target_os = "android"))]
            {
                places.push(("Documents".into(), settings::documents_dir()));
                if let Some(h) = settings::home_dir() {
                    places.push(("Home".into(), h));
                }
            }
            ui.label(RichText::new("Places").color(INK_DIM));
            for (label, p) in places {
                let r = selectable_row(ui, self.dir == p, label.as_str())
                    .on_hover_text(p.display().to_string());
                self.hits.push((format!("place:{label}"), r.rect));
                if r.clicked() {
                    self.go(p);
                }
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Recent folders").color(INK_DIM));
            let recent = settings.recent.clone();
            if recent.is_empty() {
                ui.label(RichText::new("none yet").color(INK_DIM));
            }
            for p in recent {
                let label = p.file_name().map_or_else(
                    || p.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                let r = selectable_row(ui, self.dir == p, label.as_str())
                    .on_hover_text(p.display().to_string());
                self.hits.push((format!("recent:{label}"), r.rect));
                if r.clicked() {
                    self.go(p);
                }
            }
            ui.add_space(6.0);
            let b = ui.button("Use as songs folder");
            self.hits
                .push(("button:Use as songs folder".into(), b.rect));
            if b.clicked() {
                settings.set_songs_dir(Some(self.dir.clone()));
                self.save_settings(settings);
            }
            let b = ui.button("Use as mods folder");
            self.hits.push(("button:Use as mods folder".into(), b.rect));
            if b.clicked() {
                settings.set_mods_dir(Some(self.dir.clone()));
                self.save_settings(settings);
            }
            #[cfg(target_os = "android")]
            {
                ui.add_space(6.0);
                let b = ui.button("Permitir acesso às pastas");
                self.hits
                    .push(("button:Permitir acesso às pastas".into(), b.rect));
                if b.clicked() {
                    if let Ok(g) = ANDROID_GRANT.lock() {
                        if let Some(f) = *g {
                            f();
                        }
                    }
                }
            }
        }
    }

    // the "Use as ... folder" buttons' (none on the web)
    #[cfg(not(target_arch = "wasm32"))]
    fn save_settings(&mut self, settings: &mut Settings) {
        if let Err(e) = settings.save() {
            self.failures.push(e);
        }
    }

    /// The errors of the settings writes since the last call. The inline error line stays for
    /// what is wrong with the dialog's input ("not a folder", "no such file", read-only).
    pub fn take_failures(&mut self) -> Vec<String> {
        std::mem::take(&mut self.failures)
    }

    /// Draws the list; true when a row was double clicked.
    fn draw_list(&mut self, ui: &mut Ui, height: f32) -> bool {
        let mut activated = false;
        let mut clicked = None;
        let n = self.entries.len();
        ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
            Frame::new().fill(BG).show(ui, |ui| {
                ui.set_min_size(Vec2::new(ui.available_width(), height));
                self.row_pitch = ROW_H + ui.spacing().item_spacing.y;
                let mut area = egui::ScrollArea::vertical()
                    .id_salt("orb_browser_list")
                    .auto_shrink([false, false])
                    .max_height(height);
                if self.scroll_to_selected {
                    if let Some(i) = self.selected {
                        let top = i as f32 * self.row_pitch;
                        let mut off = self.scroll;
                        if self.center_selected {
                            let max = (n as f32 * self.row_pitch
                                - ui.spacing().item_spacing.y
                                - self.view_h)
                                .max(0.0);
                            off = (top + ROW_H / 2.0 - self.view_h / 2.0).clamp(0.0, max);
                        } else if top < off {
                            off = top;
                        } else if top + ROW_H > off + self.view_h {
                            off = top + ROW_H - self.view_h;
                        }
                        area = area.vertical_scroll_offset(off.max(0.0));
                    }
                    self.scroll_to_selected = false;
                    self.center_selected = false;
                }
                let out = area.show_rows(ui, ROW_H, n, |ui, range| {
                    for i in range {
                        let e = self.entries[i].clone();
                        let is_mod = self.mode == Mode::ChooseMod && !e.dir;
                        let status = is_mod.then(|| self.mod_status(&e.path));
                        let (rect, r) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), ROW_H),
                            Sense::click(),
                        );
                        self.hits.push((format!("row:{}", e.name), rect));
                        let selected = self.selected == Some(i);
                        if selected {
                            ui.painter().rect_filled(rect, 2.0, SLATE);
                            ui.painter().rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(2.0, ORANGE),
                                egui::StrokeKind::Inside,
                            );
                        } else if r.hovered() {
                            ui.painter().rect_filled(rect, 2.0, SLATE_DARK);
                        }
                        let font = egui::FontId::proportional(13.0);
                        let (label, color) = if e.dir {
                            (format!("{}/", e.name), GOLD)
                        } else if matches!(status, Some(ModStatus::NeedsRecrypt)) {
                            (e.name.clone(), AMBER)
                        } else if matches!(status, Some(ModStatus::Invalid(_))) {
                            (e.name.clone(), RED)
                        } else {
                            (e.name.clone(), INK)
                        };
                        let p = ui.painter();
                        // the selected row's label reads bold (docs/ui_spec.md section 27),
                        // in its own type/status color: egui has no bold face here, so it
                        // is drawn twice a hair apart, as generate.rs draws its words
                        paint_row_text(
                            p,
                            rect.left_center() + Vec2::new(6.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            label,
                            font.clone(),
                            color,
                            selected,
                        );
                        let right = match &status {
                            Some(ModStatus::NeedsRecrypt) => {
                                Some(("needs orb mod recrypt".to_string(), AMBER))
                            }
                            Some(ModStatus::Invalid(_)) => Some(("not a mod".to_string(), RED)),
                            // in the style view the file's folder names it: the same name in
                            // two folders is told apart by it
                            _ if !e.dir && self.style_filter.is_some() => e
                                .path
                                .parent()
                                .and_then(|p| p.file_name())
                                .map(|n| (n.to_string_lossy().into_owned(), INK_DIM)),
                            _ if !e.dir => Some((human_size(e.size), INK_DIM)),
                            _ => None,
                        };
                        if let Some((t, c)) = right {
                            paint_row_text(
                                p,
                                rect.right_center() - Vec2::new(6.0, 0.0),
                                egui::Align2::RIGHT_CENTER,
                                t,
                                egui::FontId::proportional(11.0),
                                c,
                                selected,
                            );
                        }
                        if r.clicked() {
                            clicked = Some(i);
                        }
                        if r.double_clicked() {
                            activated = true;
                        }
                    }
                });
                self.scroll = out.state.clamped_offset().y;
                self.view_h = out.inner_rect.height();
                self.hits.push(("list".to_string(), out.inner_rect));
                if n == 0 {
                    ui.painter().text(
                        out.inner_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "no matching files",
                        egui::FontId::proportional(12.0),
                        INK_DIM,
                    );
                }
            });
        });
        if let Some(i) = clicked {
            // A click does not move the view: the row is under the pointer already.
            self.select(i);
            self.scroll_to_selected = false;
        }
        activated
    }

    fn status_and_buttons(&mut self, ui: &mut Ui, settings: &mut Settings, poll: &mut Poll) {
        ui.horizontal(|ui| {
            let mut all = self.show_all;
            if ui.checkbox(&mut all, "All files").changed() {
                self.set_show_all(all);
            }
            let exts = self
                .extensions()
                .iter()
                .map(|e| format!("*.{e}"))
                .collect::<Vec<_>>();
            ui.label(RichText::new(exts.join(" ")).color(INK_DIM).small());
        });
        if let Some(path) = self.confirm.clone() {
            ui.add_space(2.0);
            ui.colored_label(
                AMBER,
                format!(
                    "{} already exists. Replace it?",
                    path.file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
                ),
            );
            ui.horizontal(|ui| {
                let replace = ui.button("Replace");
                self.hits.push(("button:Replace".into(), replace.rect));
                if replace.clicked() {
                    *poll = self.confirm_overwrite(settings);
                }
                let back = ui.button("Back");
                self.hits.push(("button:Back".into(), back.rect));
                if back.clicked() {
                    self.decline_overwrite();
                }
            });
            return;
        }
        if let Some(e) = &self.error {
            ui.add_space(2.0);
            ui.colored_label(RED, e.as_str());
        }
        ui.add_space(4.0);
        // One row high: `with_layout` alone takes all the height left in the window.
        let row = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
            let main = ui.button(self.mode.button());
            self.hits
                .push((format!("button:{}", self.mode.button()), main.rect));
            if main.clicked() {
                *poll = self.press_button(settings);
            }
            if ui.button("Cancel").clicked() {
                *poll = Poll::Cancelled;
            }
        });
    }
}

fn style(ui: &mut Ui) {
    let v = ui.visuals_mut();
    v.override_text_color = Some(INK);
    v.selection.bg_fill = SLATE_LINE;
    v.extreme_bg_color = BG;
    v.widgets.inactive.weak_bg_fill = SLATE;
    v.widgets.hovered.weak_bg_fill = SLATE_LINE;
    v.widgets.active.weak_bg_fill = ORANGE;
}

/// `/a/b/../c` without the dots, so the path bar stays short (no link resolution).
fn clean(p: PathBuf) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push(c);
                }
            }
            std::path::Component::CurDir => {}
            _ => out.push(c),
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
}

fn expand_home(s: &str) -> PathBuf {
    if let (Some(rest), Some(h)) = (s.strip_prefix('~'), settings::home_dir())
        && (rest.is_empty() || rest.starts_with(['/', '\\']))
    {
        return h.join(rest.trim_start_matches(['/', '\\']));
    }
    PathBuf::from(s)
}

/// A file size as the browser lists it (also the web page's download dialog).
pub(crate) fn human_size(n: u64) -> String {
    if n < 10_000 {
        format!("{n} B")
    } else if n < 10_000_000 {
        format!("{:.0} kB", n as f64 / 1000.0)
    } else {
        format!("{:.1} MB", n as f64 / 1e6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_mode_lists_audio_and_titles_the_picker() {
        let dir = std::env::temp_dir();
        let b = Browser::new(Mode::OpenSample, &Settings::default()).with_dir(&dir);
        assert_eq!(b.mode.title(), "Load sample");
        assert_eq!(b.mode.button(), "Open");
        assert!(!b.mode.writes());
        assert_eq!(
            b.extensions(),
            ["wav", "aiff", "aif", "aifc", "mp3", "flac", "ogg", "oga"]
        );
    }

    #[test]
    fn a_selected_row_label_reads_bold_in_its_own_color() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let p = ui.painter();
            paint_row_text(
                p,
                egui::pos2(10.0, 10.0),
                egui::Align2::LEFT_CENTER,
                "song.rbs".into(),
                egui::FontId::proportional(13.0),
                GOLD,
                true,
            );
            paint_row_text(
                p,
                egui::pos2(10.0, 40.0),
                egui::Align2::LEFT_CENTER,
                "other.rbs".into(),
                egui::FontId::proportional(13.0),
                INK,
                false,
            );
        });
        out.textures_delta.clear();
        let texts: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.job.text.clone(),
                    t.pos,
                    t.galley.job.sections[0].format.color,
                )),
                _ => None,
            })
            .collect();
        // the selected label is drawn twice, a hair apart, both times in its own color;
        // the unselected one once
        let selected: Vec<_> = texts.iter().filter(|(t, ..)| t == "song.rbs").collect();
        assert_eq!(selected.len(), 2, "selected label drawn bold: {texts:?}");
        assert!((selected[1].1.x - selected[0].1.x - 0.4).abs() < 0.01);
        assert!(selected.iter().all(|(.., c)| *c == GOLD), "color kept");
        assert_eq!(texts.iter().filter(|(t, ..)| t == "other.rbs").count(), 1);
    }
}
