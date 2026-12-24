//! The menu (task-047): load, save and export the song, choose its mod, the Vintage sound flag
//! and the keyboard mode, with the unsaved-changes prompt, and orb's own pattern commands.
//!
//! What each item does (docs/ui_spec.md section 18):
//! - **File**: New (Ctrl/Cmd+N: the state of the app's start), Open (Ctrl/Cmd+O), Save (Ctrl/Cmd+S;
//!   the texts come from [`crate::shortcuts`]; a song that was never saved goes to Save As), Save
//!   As, Info ([`crate::info`]), Export loop as audio file, Export Standard .rbs (the song as a
//!   plain ReBirth file, every fork chunk stripped). The browser (task-046) returns paths only; the
//!   writes happen here and their errors are shown in the error banner ([`crate::error_banner`]).
//! - **Edit**: Undo (one level), Cut, Copy, Paste, Duplicate and Clear Pattern on the focused
//!   pattern editor's pattern, else on the focused row's selected pattern ([`App::undo`],
//!   [`App::copy_pattern`], [`App::paste_pattern`], [`App::duplicate_pattern`],
//!   [`App::clear_pattern`], [`App::pattern_target`], task-290), orb's own commands, and the 303-1,
//!   303-2, 808 and 909 Pattern Editor... (Ctrl/Cmd+E on the focused row's,
//!   [`crate::pattern_editor`], [`crate::drum_editor`]); the original's Initialize Loop and
//!   Initialize Song from Pattern Mode, in song mode only ([`App::init_from_pattern`], task-306); a
//!   plugin's Edit menu has the same items with no shortcut texts.
//! - **Mods**: "Standard ReBirth", the mods of the Mods folder (one entry per INFO menu name, as
//!   the original's Mods menu: `sub_40C163`, docs/rbm.md section 14), and a file picked in the
//!   browser. A choice is the original's `sub_42D80D` -> `sub_426FB3`: the song is marked modified,
//!   the new kit goes to the player as song msg 19 ([`crate::link::Link::set_mod`]) and a save
//!   writes the new name. With the preference "Play Mod Startup Sound" on
//!   ([`crate::settings::Settings::startup_sound`]) the new mod's startup sound plays, as it does
//!   when a song is opened and at the start ([`App::start`]), but only when the kit changes
//!   (task-099). "Demo Song" opens the `Demo.rbs` of the current mod as an unsaved song (task-094).
//! - **View** (the standalone app's only): Classic, Classic Modern, Modern or Modern Grafite, the
//!   main window's skin (task-267, [`App::set_theme`]), kept in the UI settings.
//! - **Options**: the Vintage ReBirth Synth Sound flag (GLOB byte 482; Edit menu item 323 of the
//!   original) and the keyboard mode (Ctrl/Cmd+F, Ctrl/Cmd+G; docs/ui_spec.md section 10).
//! - **Master Rack**: the Master Rack's window and its factory presets, in the bar itself
//!   (deenbee's layout; Elton, 16/12/2026 — buried in Options he never found it).
//! - **Live PA** (never in a plugin's editor): opens the internal Live PA natively, the `live/`
//!   page on the web.

use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU32, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError};

use egui::{
    self, Align, Color32, Context, Frame, Id, Key, Layout, Margin, Modal, Modifiers, RichText,
    Stroke, Ui,
};
use orb_cli::encode::Format;
use orb_cli::info::SongFacts;
use orb_cli::mods::{self, Kit, ModOpts, STANDARD};
#[cfg(not(target_arch = "wasm32"))]
use orb_cli::render::DEFAULT_QUALITY;
use orb_cli::render::{DEFAULT_IDLE_BLOCKS, ExportMastering, Renderer, load_mod};
use orb_engine::samples::SampleSet;

use crate::app::App;
use crate::browser::{ExportFormat, Mode};
use crate::document::{self, Document};
use crate::embed::{LiveMidiSettings, LiveModTarget};
use crate::keys::KeyMode;
use crate::link::{emptied_pattern, next_empty_pattern};
use crate::palette::{INK, INK_DIM, SLATE_DARK, SLATE_LINE};
use crate::session;
use crate::settings::Theme;
use crate::shortcuts;
use crate::value_format::{selectable, selectable_row};

/// File > Open...: on the web the browser's file picker (the user's decision of 2026-11-27); the
/// collection is File > Open from Collection... (task-174).
pub const OPEN_ITEM: &str = "Open...";

/// The height of the menu bar in points.
pub const MENU_H: f32 = 22.0;

/// What the unsaved-changes prompt guards: the action that waits for its answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    /// Open this song (it replaces the one open).
    Open(PathBuf),
    /// Open the demo song of this mod file ([`App::demo_song`]).
    Demo(PathBuf),
    /// Open this song of the online collection (its index path; Elton 16/12:
    /// the collection asks Save/Discard/Cancel like every other open, never
    /// an error banner telling him to save first).
    Collection(String),
    /// Start over with the new song of the app's start ([`App::new_song`]).
    New,
    /// Close the window.
    Quit,
}

/// The prompt's answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Save,
    DontSave,
    Cancel,
}

/// A menu command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    New,
    Open,
    Save,
    SaveAs,
    /// File > Salvar no GitHub... (web only): own repo or contribution PR.
    SaveGithub,
    Export,
    /// File > Export Standard .rbs: the song as a plain ReBirth file, every fork
    /// chunk stripped (Step 5 of the 3-M4T1C's 909 rework).
    ExportStandardRbs,
    /// File > Converter para MIDI... (a plugin's editor only, suite plan §6.1): the whole
    /// song as a type-1 MIDI file, through the plugin's converter and the native save dialog.
    ConvertFullMidi,
    /// File > Enviar notas p/ faixa (a plugin's editor only): the live MIDI output on
    /// or off.
    ToggleMidiOut,
    /// File > Info: the current song's information window.
    Info,
    /// Help > Keyboard Shortcuts.
    KeyHelp,
    /// Options > Audio Output... (the standalone app only, task-191).
    AudioOutput,
    /// Master Rack > Abrir painel Master Rack... (best-of-three P0-7/P0-8):
    /// the Master Rack's window — the rack, the bitcrusher and the peak meters.
    Master,
    /// Master Rack > Presets do rack: the factory preset at this index in
    /// `orb_engine::master_rack::factory_presets()`, applied rack + bus
    /// together, as the window's own preset selector does.
    MasterRackPreset(usize),
    /// Master Rack > Presets nossos (estilo): our genre preset at this
    /// index in `MasterBusSettings::PRESETS`, listed before his rack presets
    /// (Elton, 16/12/2026: ours first).
    MasterGenrePreset(usize),
    /// Live PA > Abrir Live PA (never in a plugin's editor): internal,
    /// `live` binary natively; on the web `menu_bar` opens `live/` instead
    /// (`command` has no context to open a URL with).
    OpenLivePa,
    /// Options > Sync to MIDI Clock (the standalone app only, task-184): the engine follows an
    /// external MIDI Clock; the tempo knob locks and the Sync LED lights while on.
    ToggleMidiSync,
    /// Options > Remote MIDI Control (the standalone app only, task-188): the Standard Mapping is
    /// on — MIDI control changes and notes move the panel.
    ToggleMidiRemote,
    /// Options > Send MIDI Clock (the standalone app only, task-184): the app is a MIDI Clock
    /// master, emitting 0xF8 pulses and Start/Stop so other instances follow this one's tempo.
    ToggleSendClock,
    /// Options > MIDI... (the standalone app only, task-195): the MIDI settings window.
    MidiSettings,
    /// Help > Plugin Usage (a plugin's editor only, task-221).
    PluginUsage,
    /// Options > Output Routing... (a plugin's editor only, task-300).
    OutputRouting,
    /// Options > MIDI ao vivo (a plugin's editor only): the live-playing
    /// settings as the submenu left them.
    LiveMidi(LiveMidiSettings),
    /// Options > MIDI ao vivo > Limpar MIDI Learn (a plugin's editor
    /// only): every learned binding goes.
    LearnClearAll,
    /// Options > MIDI ao vivo > Cancelar MIDI Learn: disarm the capture.
    LearnDisarm,
    /// Options > Controladora: scanner, guided test, map generator.
    Controller,
    /// Help > About.
    About,
    /// "Choose File..." of the Mods menu: the browser for a mod.
    ChooseModFile,
    /// "Choose Mods Folder..." of the web's Mods menu (task-172): the browser's folder picker;
    /// its mods are the Mods folder for the session ([`crate::web`]).
    ChooseModsFolder,
    /// File > Open from Collection... of the web (task-174): the in-app browser on the rb-songs
    /// collection. Nothing natively.
    OpenCollection,
    /// File > Open Random from Collection (task-326 on the web, task-339 in the
    /// standalone): a random song of the collection that can open.
    OpenRandom,
    /// Options > Radio Mode (task-338 on the web, task-339 in the standalone): keeps
    /// opening random songs of the collection at each loop end.
    ToggleRadio,
    /// The skip button at the right of the menu bar while radio mode is on (task-338
    /// on the web, task-339 in the standalone): the next random song now.
    NextRadio,
    /// Options > Radio Style (task-340): the style the radio picks are filtered by.
    /// `All` takes every style, `Techno` the whole techno family.
    RadioStyle(crate::collection::Style),
    /// Mods > Use Collection of the web (task-174, the user's review of 2026-11-27), a check item
    /// checked while the Mods folder is the rb-mods collection: unchecked, it goes back to the
    /// collection (the picked folder is no longer used); checked, it does what Choose Mods
    /// Folder... does (a cancelled picker leaves it checked). Nothing natively.
    UseCollection,
    /// A kit from the Mods menu (or a mod file the browser chose).
    UseKit(Kit),
    /// A variant in the submenu of mods that share an INFO name (task-151): plays it, or when
    /// it is the active one, toggles the preference ([`App::choose_variant`]).
    ChooseVariant(PathBuf),
    /// "Demo Song" of the Mods menu: the current mod's `Demo.rbs`.
    DemoSong,
    /// "Refresh List" of the Mods menu: reads the Mods folder again (task-101).
    RefreshMods,
    /// "Download Mods by Style..." of the Mods menu (the unified installers): the
    /// dialog with the styles of the collection's recrypted mods, and the
    /// download of every recrypted mod of the checked styles. Standalone only.
    DownloadModsByStyle,
    /// File > Baixar músicas por estilo...: RBS library by style, cached offline.
    DownloadSongsByStyle,
    /// "Info" of the Mods menu: the current mod's splash and details (task-106).
    ModInfo,
    /// View > Classic / Classic Modern / Modern / Modern Grafite: the main window's skin
    /// (task-267, [`App::set_theme`]; nothing in a plugin's editor).
    SetTheme(Theme),
    SetDesk(crate::settings::DeskTexture),
    SetGrain(crate::settings::GrainTone),
    SetGrainHue(i32),
    SetWood(crate::settings::WoodBorder),
    ToggleVintage,
    ToggleDw303,
    ToggleDwSub303,
    /// "Play Mod Startup Sound" of the Options menu (the original's Edit > Preferences).
    ToggleStartupSound,
    SetKeyMode(KeyMode),
    /// The plugin's pattern or note mode (the panel's mode selector, a plugin's editor only;
    /// task-217, task-231: the Options menu has no mode items).
    SetPluginMode(crate::embed::PluginMode),
    /// Edit > Undo ([`App::undo`]).
    Undo,
    /// Edit > 303-1 or 303-2 Pattern Editor..., by the 303 (0 or 1;
    /// [`App::open_pattern_editor`], tasks 274 and 290).
    PatternEditor(usize),
    /// Edit > 808 or 909 Pattern Editor... ([`App::open_drum_editor`], tasks 280 and 281).
    DrumEditor(crate::drum_editor::Machine),
    /// Edit > Cut Pattern ([`App::copy_pattern`]).
    CutPattern,
    CopyPattern,
    /// Edit > Paste Pattern from the app's clipboard ([`App::paste_pattern`]).
    PastePattern,
    DuplicatePattern,
    /// Edit > Clear Pattern, no shortcut ([`App::clear_pattern`], task-290).
    ClearPattern,
    /// Edit > Initialize Loop from Pattern Mode, the original's command 306 (song mode only;
    /// [`App::init_from_pattern`], task-306).
    InitLoop,
    /// Edit > Initialize Song from Pattern Mode, the original's command 307: asks first
    /// ([`App::init_song_ui`]).
    InitSong,
    /// The modular rack (Module 5): duplicates the module `id`, right after it.
    #[cfg(feature = "rack-modular")]
    DuplicateModule(u32),
    /// The modular rack (Module 5): removes the module `id` from the rack.
    #[cfg(feature = "rack-modular")]
    RemoveModule(u32),
    /// The modular rack (Module 5, Passo 2): the module menu's Load mod/kit — opens
    /// the mod browser for the module `id`; the choice writes `spec.kit`.
    #[cfg(feature = "rack-modular")]
    LoadKitForModule(u32),
    /// The modular rack (Module 5, Passo 3): collapses or expands the row or
    /// module `owner` — its 24 px bar, or its plate back.
    #[cfg(feature = "rack-modular")]
    ToggleCollapse(crate::rack_layout::Owner),
    /// The modular rack (Module 5, Passo 5): adds or removes the row or module
    /// `owner`'s dedicated FX rack — its own PCF/Delay/Dist/Comp before the Master.
    #[cfg(feature = "rack-modular")]
    ToggleDedicatedFx(crate::rack_layout::Owner),
}

/// What Edit > Undo puts back: pattern `pattern` of row `row` held `bytes` before the command
/// `what`; after a Duplicate, `select` is the pattern it came from, until the user selects a
/// pattern ([`App::note_edits`]). With `tracks` it is an Initialize command's (task-306): the
/// engine keeps the track lists from before it, and no pattern is involved (`row` is
/// `usize::MAX`, so no pattern editor keeps it).
#[derive(Clone, Debug)]
pub struct Undo {
    what: &'static str,
    pub(crate) row: usize,
    pub(crate) pattern: u8,
    bytes: Vec<u8>,
    select: Option<u8>,
    tracks: bool,
}

/// The names of the four rows on the status line.
pub(crate) const ROW_NAMES: [&str; 4] = ["303-1", "303-2", "808", "909"];
/// The kind of each row's patterns: a pattern pastes into a row of its kind.
pub(crate) const ROW_KINDS: [&str; 4] = ["303", "303", "808", "909"];

/// The name of pattern `p` (0..=31): bank and button, A1 to D8.
pub(crate) fn pattern_name(p: u8) -> String {
    format!("{}{}", (b'A' + p / 8) as char, p % 8 + 1)
}

/// One entry of the Mods menu: a mod of the Mods folder, or the several mods that share an
/// INFO name (ignoring ASCII case; task-151) as one entry with a submenu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModEntry {
    /// The mod's file; of mods that share a name, the file the name resolves to: the preferred
    /// one, else the first by file name bytes ([`ModEntry::resolve`]).
    pub path: PathBuf,
    /// The INFO menu name (a file that is no mod has none and is not listed).
    pub name: String,
    /// Empty for a mod with a name of its own; else every file of the name in byte order.
    pub variants: Vec<ModVariant>,
}

/// One file of the submenu of mods that share a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModVariant {
    pub path: PathBuf,
    /// The mod's INFO version ("1.2"); empty when it says "the app's version".
    pub version: String,
}

impl ModVariant {
    /// The file name.
    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// The submenu text: the file name, then the version when there is one.
    pub fn label(&self) -> String {
        if self.version.is_empty() {
            self.file_name()
        } else {
            format!("{}  {}", self.file_name(), self.version)
        }
    }
}

impl ModEntry {
    /// Sets `path` to the file the entry's name resolves to: the variant named by `preferred`
    /// if there is one, else the first. Nothing for an entry with no variants.
    pub fn resolve(&mut self, preferred: Option<&str>) {
        let pick = self
            .variants
            .iter()
            .find(|v| Some(v.file_name().as_str()) == preferred)
            .or_else(|| self.variants.iter().find(|v| mods::playable(&v.path)))
            .or(self.variants.first());
        if let Some(v) = pick {
            self.path = v.path.clone();
        }
    }

    /// Whether `p` is this entry's mod or one of its variants.
    pub fn has(&self, p: &Path) -> bool {
        self.path == p || self.variants.iter().any(|v| v.path == p)
    }

    /// Every file of the entry.
    pub fn paths(&self) -> Vec<PathBuf> {
        if self.variants.is_empty() {
            vec![self.path.clone()]
        } else {
            self.variants.iter().map(|v| v.path.clone()).collect()
        }
    }
}

/// An export that runs on its own thread (on the web: in slices on the page's thread).
pub struct Job {
    #[cfg(not(target_arch = "wasm32"))]
    rx: Receiver<Result<(), String>>,
    /// The export thread's progress, packed by [`export_progress_pack`]: the step and
    /// its percentage, for the status line (Elton, 19/12: the percentage in each step
    /// natively too, as the web already showed — the status stood still until the end).
    #[cfg(not(target_arch = "wasm32"))]
    progress: Arc<AtomicU32>,
    #[cfg(target_arch = "wasm32")]
    web: WebExport,
    /// Where the browser saves the file (the user's choice of `showSaveFilePicker`, or a
    /// download).
    #[cfg(target_arch = "wasm32")]
    target: crate::web::SaveTarget,
    path: PathBuf,
}

/// Packs an export step and its `(done, total)` into the one atomic the native
/// export thread shares with the status line: the step's index times 101 plus the
/// percentage. The steps are the web status line's words.
#[cfg(not(target_arch = "wasm32"))]
fn export_progress_pack(phase: &str, done: usize, total: usize) -> u32 {
    let step = match phase {
        "Encoding" => 1,
        "Writing" => 2,
        _ => 0,
    };
    step * 101 + (done * 100 / total.max(1)).min(100) as u32
}

/// The status line of a native export in flight, in the web's form:
/// "Exporting nome.flac ... N%" (the file's name, never the whole path).
#[cfg(not(target_arch = "wasm32"))]
fn export_status(name: &str, packed: u32) -> String {
    let what = match packed / 101 {
        1 => "Encoding",
        2 => "Writing",
        _ => "Exporting",
    };
    format!("{what} {name} ... {}%", packed % 101)
}

/// The automatic file name an export dialog opens with (Elton, 19/12: the
/// export lost the track's automatic name): the song's own name with the
/// export's extension — "Atomic Cannon.rbs" exports as "Atomic Cannon.wav"
/// (the dialog's default format; its format buttons swap the extension).
/// The web already suggested the same stem (`.flac`, its only format).
fn export_default_name(song_name: &str, extension: &str) -> String {
    let stem = Path::new(song_name)
        .file_stem()
        .map_or_else(|| "Untitled".into(), |s| s.to_string_lossy().into_owned());
    format!("{stem}.{extension}")
}

/// The web's export (task-170: on the main thread, in slices per frame, the progress shown):
/// the engine and the calls of `orb render`'s export ([`Renderer::render`]: a new engine with
/// the song's kit, `export_song`), stepped by [`orb_engine::frame::export::Export`], then the
/// FLAC encoder of `orb render`, stepped by [`orb_cli::encode::FlacSteps`]. The web exports
/// FLAC only (the user's decision of 2026-11-27).
#[cfg(target_arch = "wasm32")]
pub struct WebExport {
    engine: Box<orb_engine::frame::Engine>,
    export: Option<orb_engine::frame::export::Export>,
    /// The FLAC encoder once the samples are rendered.
    flac: Option<orb_cli::encode::FlacSteps>,
}

#[cfg(target_arch = "wasm32")]
impl WebExport {
    /// How long a frame's slice works: the page stays responsive meanwhile (the audio runs
    /// in the worklet and is not held up).
    const SLICE: std::time::Duration = std::time::Duration::from_millis(12);

    fn start(
        mods: ModOpts,
        label: &str,
        song: &orb_engine::song::Song,
        dw303: bool,
        dw_sub303: bool,
        drum_samples: Option<Arc<SampleSet>>,
        mastering: ExportMastering,
    ) -> Result<Self, String> {
        let mut r = Renderer::new(mods);
        r.dw303 = dw303;
        r.dw_sub303 = dw_sub303;
        r.drum_samples = drum_samples;
        r.mastering = Some(mastering);
        let samples = r.samples(label, song).map_err(|orb_cli::Fail(_, m)| m)?;
        let mut engine = Box::new(orb_engine::frame::Engine::new(
            r.tables.clone(),
            if dw303 {
                orb_engine::frame::Devices::implemented(samples)
            } else {
                orb_engine::frame::Devices::implemented_rebirth(samples)
            },
        ));
        engine.set_dw_sub303(dw_sub303);
        mastering.apply(&mut engine);
        let export =
            orb_engine::frame::export::export_song_steps(&mut engine, song, DEFAULT_IDLE_BLOCKS)
                .map_err(|e| format!("{label}: {e}"))?;
        Ok(WebExport {
            engine,
            export: Some(export),
            flac: None,
        })
    }

    /// What the status line shows: the step and its share done, in percent.
    fn progress(&self) -> (&'static str, usize) {
        let pc = |(d, t): (usize, usize)| d * 100 / t.max(1);
        match (&self.export, &self.flac) {
            (_, Some(f)) => ("Encoding", pc(f.progress())),
            (Some(e), None) => ("Exporting", pc((e.done(), e.total()))),
            (None, None) => ("Encoding", 0),
        }
    }

    /// One frame's work: `None` while it goes on, else the file's bytes or the error.
    fn slice(&mut self) -> Option<Result<Vec<u8>, String>> {
        let t0 = web_time::Instant::now();
        if let Some(f) = &mut self.flac {
            while t0.elapsed() < Self::SLICE {
                match f.step(2) {
                    Ok(false) => {}
                    Ok(true) => {
                        let f = self.flac.take()?;
                        return Some(f.finish().map_err(|e| format!("a codificação falhou: {e}")));
                    }
                    Err(e) => return Some(Err(format!("a codificação falhou: {e}"))),
                }
            }
            return None;
        }
        let x = self.export.as_mut()?;
        while t0.elapsed() < Self::SLICE {
            if x.step(&mut self.engine, 4) {
                let samples = self.export.take()?.into_samples();
                match orb_cli::encode::FlacSteps::new(&samples) {
                    Ok(f) => self.flac = Some(f),
                    Err(e) => return Some(Err(format!("a codificação falhou: {e}"))),
                }
                return None;
            }
        }
        None
    }
}

/// Android drum-kit load in flight: resolving folders, reading/parsing the
/// mod, composing both machines and mastering by voice all run on this
/// worker, never on the UI thread (ANR, Elton 15/12). The frame adopts the
/// ready samples; a stale token (a newer choice, another song) is dropped.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DrumKitApply {
    token: u64,
    /// The assignment before this choice, restored if the load fails.
    prev_names: [String; 2],
    /// The assignment being loaded (the LCD's "…" while it resolves).
    pub(crate) names: [String; 2],
    rx: Receiver<DrumKitApplyDone>,
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
// Android-only callers
// One channel message per kit load, never in a hot path: boxing the
// Ready payload would only add an allocation to that load.
#[allow(clippy::large_enum_variant)]
enum DrumKitApplyDone {
    Ready {
        token: u64,
        doc_serial: u64,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
        whole_mod: Option<(String, String, String)>,
        samples: Option<Arc<SampleSet>>,
        missing: Vec<usize>,
        /// Machines whose kit came from the sample pack (no .rbm):
        /// the status must say the pack plays, not "Standard", and
        /// the plugin embeds the raw slots in its state.
        pack: [Option<crate::drum_kit_pack::PackAssignment>; 2],
    },
    Failed {
        token: u64,
        doc_serial: u64,
        error: String,
    },
}

/// Web: um pack de samples em voo (Cache API/fetch assíncrono); o
/// frame adota quando pousa, token velho é descartado.
#[cfg(target_arch = "wasm32")]
pub(crate) struct DrumPackPending {
    pub(crate) token: u64,
    pub(crate) doc_serial: u64,
    pub(crate) kits: [Kit; 2],
    pub(crate) names: [String; 2],
    pub(crate) changed: Option<usize>,
    pub(crate) want: [bool; 2],
}

#[cfg(not(target_arch = "wasm32"))]
type ModsRefreshResult = Result<(Vec<ModEntry>, Vec<String>), String>;

/// Android Mods-folder scan in flight (the scan reads every mod's INFO;
/// on the UI thread it froze the phone).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct ModsRefresh {
    token: u64,
    reported: bool,
    before: Vec<PathBuf>,
    rx: Receiver<ModsRefreshResult>,
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))] // Android-only callers
fn resolve_kit_off_ui(
    kit: &Kit,
    name: &str,
    candidates: &[PathBuf],
    dirs: &[PathBuf],
    preferred: Option<&str>,
) -> Kit {
    if name == STANDARD {
        return Kit::Standard;
    }
    if let Kit::Mod(path) = kit
        && mods::playable(path)
    {
        return kit.clone();
    }
    // The scanned Mods list first, exactly like `resolve_mod_file`:
    // the catalog lists those mods, so choosing one must find it.
    // The worker used to look only in the settings folder and the
    // download folder, so a kit in the implicit Mods folder (the
    // Mac DMG's layout, `ORB_MOD_DIR`) listed but never loaded and
    // fell through to a download that might never land (Elton,
    // 15/12 23:30, tested on Mac).
    let pick = candidates
        .iter()
        .find(|p| {
            preferred.is_some_and(|f| p.file_name().is_some_and(|n| n == f)) && mods::playable(p)
        })
        .or_else(|| candidates.iter().find(|p| mods::playable(p)));
    if let Some(path) = pick {
        return Kit::Mod(path.clone());
    }
    for dir in dirs {
        if orb_cli::fs::is_dir(dir)
            && let Ok(Some(path)) = mods::find_preferring(dir, name, preferred)
            && mods::playable(&path)
        {
            return Kit::Mod(path);
        }
    }
    Kit::Standard
}

/// Prioridade do kit (Elton, 20/12): o pack baixado/cacheado
/// vence; só se ele não baixar (ou não existir) o mod instalado
/// entra; sem nenhum dos dois, Standard (o `missing` do worker
/// ainda tenta o download do mod da coleção antes de desistir).
#[cfg(not(target_arch = "wasm32"))]
fn kit_priority<T>(
    pack: Option<Result<T, String>>,
    installed: impl FnOnce() -> Kit,
) -> (Option<T>, Kit) {
    match pack {
        Some(Ok(pack)) => (Some(pack), Kit::Standard),
        _ => (None, installed()),
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))] // Android-only callers
fn kit_samples_off_ui(
    kit: &Kit,
    builtin: &Option<Arc<SampleSet>>,
) -> Result<Option<Arc<SampleSet>>, String> {
    match kit {
        Kit::Standard => Ok(builtin.clone()),
        Kit::Mod(path) => {
            let builtin = builtin
                .clone()
                .unwrap_or_else(rbm::standard::builtin_samples);
            load_mod(path, &builtin)
                .map(|s| Some(Arc::new(s)))
                .map_err(|orb_cli::Fail(_, m)| m)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))] // Android-only callers
fn composed_samples_off_ui(
    kits: &[Kit; 2],
    names: &[String; 2],
    builtin: &Option<Arc<SampleSet>>,
    pack: &[Option<crate::drum_kit_pack::PackKit>; 2],
) -> Result<Option<Arc<SampleSet>>, String> {
    // metade do pack (samples do GitHub, sem .rbm) trata como kit de
    // mod de verdade: masterização por voz por cima
    let half = |machine: usize| -> Result<Option<Arc<SampleSet>>, String> {
        if let Some(pack) = &pack[machine] {
            return Ok(Some(crate::drum_kit_mastering::treated(
                &pack.samples,
                &names[machine],
                machine,
            )));
        }
        Ok(kit_samples_off_ui(&kits[machine], builtin)?
            .map(|s| App::treated_if_mod(&kits[machine], &s, &names[machine], machine)))
    };
    if kits[0] == kits[1] && pack[0].is_none() && pack[1].is_none() {
        let whole = kit_samples_off_ui(&kits[0], builtin)?;
        let treat = |samples: Option<Arc<SampleSet>>, machine: usize| {
            samples.map(|s| App::treated_if_mod(&kits[machine], &s, &names[machine], machine))
        };
        return Ok(treat(treat(whole, 0), 1));
    }
    match (half(0)?, half(1)?) {
        (Some(a), Some(b)) => Ok(Some(Arc::new(SampleSet::composed(&a, &b)))),
        (a, b) => Ok(a.or(b)),
    }
}

/// The entries the Mods menu shows from the complete scanned list:
/// our own mods (Black Tie/DnB/Hard Drum & Bass/Especial) stay out —
/// they are the 808/909 kits already — and every other mod
/// (community, Propellerhead, third-party) shows (Elton, 21/12/2026).
/// Display only: counts and checks use this view, while resolution
/// keeps the complete list so a song naming one of ours resolves
/// from the cache instead of rescanning the folder.
pub fn menu_mods(list: &[ModEntry]) -> Vec<&ModEntry> {
    list.iter()
        .filter(|e| !crate::collection::is_our_mod(&e.name))
        .collect()
}

impl App {
    // ---- the Mods folder ----------------------------------------------------------------

    /// The options `mods::resolve` and the Mods menu look for mods with: the settings' Mods
    /// folder first, then `ORB_MOD_DIR` and the default places (`ModOpts::mod_dir`).
    pub fn mod_opts(&self) -> ModOpts {
        Self::mod_opts_with(&self.settings)
    }

    fn mod_opts_with(settings: &crate::settings::Settings) -> ModOpts {
        ModOpts {
            mod_dir: settings.mods_dir.clone().filter(|d| orb_cli::fs::is_dir(d)),
            ..ModOpts::default()
        }
    }

    /// Every mod of the Mods folder (our own included: this list is
    /// the resolution cache; the Mods menu filters for display with
    /// [`menu_mods`]), one entry per INFO name (ASCII case ignored), ordered by
    /// that name with ASCII case folded, lowercase first on a tie, then by path
    /// (`mod_name_order`, task-167). The files that share a name are the variants of one entry,
    /// in byte order of the file names, and the first of them owns the name (docs/rbm.md 11.3,
    /// task-151). The Reborn folder (the mods the app downloaded, mod_download.rs) is
    /// merged after it, but only under the names the Mods folder does not have: an explicit
    /// mod beats a downloaded one.
    pub fn list_mods(&self) -> Result<Vec<ModEntry>, String> {
        Self::list_mods_with(&self.settings)
    }

    fn list_mods_with(settings: &crate::settings::Settings) -> Result<Vec<ModEntry>, String> {
        let mut groups: Vec<(String, Vec<PathBuf>)> = Vec::new();
        // the Mods folder first
        match Self::mod_opts_with(settings).mod_dir() {
            Ok(Some(dir)) => {
                let found = mods::scan(&dir).map_err(|orb_cli::Fail(_, m)| m)?;
                for (path, name) in found {
                    let Some(name) = name else { continue };
                    match groups.iter_mut().find(|(n, _)| mods::names_match(n, &name)) {
                        Some((_, files)) => files.push(path),
                        None => groups.push((name, vec![path])),
                    }
                }
            }
            Ok(None) => {}
            Err(orb_cli::Fail(_, m)) => return Err(m),
        }
        // then the Reborn folder, but only the names the Mods folder does not have.
        // The standalone app only, the web page has no downloads.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = crate::mod_download::reborn_mods_dir()
            && orb_cli::fs::is_dir(&dir)
        {
            let found = mods::scan(&dir).map_err(|orb_cli::Fail(_, m)| m)?;
            for (path, name) in found {
                let Some(name) = name else { continue };
                if groups.iter().any(|(n, _)| mods::names_match(n, &name)) {
                    continue;
                }
                groups.push((name, vec![path]));
            }
        }
        // The list stays complete, our own mods included: it is also
        // the resolution cache (`resolve_mod_file` only avoids a full
        // folder rescan on a cache hit, and a song naming one of ours
        // must hit it). Our mods leave only the Mods menu's display
        // (`menu_mods`), never this list (reviewer, 21/12/2026).
        // by name, then by the owner's path as the last tie-break (it never fires, because
        // entries with equal names merged above, but it makes the order total)
        groups.sort_by(|(a, fa), (b, fb)| mod_name_order(a, b).then_with(|| fa[0].cmp(&fb[0])));
        Ok(groups
            .into_iter()
            .map(|(name, files)| {
                let variants = if files.len() < 2 {
                    Vec::new()
                } else {
                    files
                        .iter()
                        .map(|p| ModVariant {
                            path: p.clone(),
                            version: session::mod_info(p)
                                .ok()
                                .and_then(|i| i.version)
                                .map(|v| crate::mod_info::format_version(Some(v)))
                                .unwrap_or_default(),
                        })
                        .collect()
                };
                let mut e = ModEntry {
                    path: files[0].clone(),
                    name,
                    variants,
                };
                e.resolve(settings.preferred_mod(&e.name));
                e
            })
            .collect())
    }

    /// The variant of `entry` the preference names, when it is set and its file is there.
    pub fn preferred_variant<'a>(&self, entry: &'a ModEntry) -> Option<&'a ModVariant> {
        let f = self.settings.preferred_mod(&entry.name)?;
        entry.variants.iter().find(|v| v.file_name() == f)
    }

    /// Clicking the active variant of a shared name (task-151): it becomes the preferred file
    /// of the INFO name, kept in the settings; if it already is, the preference is cleared.
    /// The result is on the status line.
    fn toggle_preferred(&mut self, path: &Path) {
        let name = match session::mod_info(path) {
            Ok(i) => i.name,
            Err(e) => return self.fail(e),
        };
        let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
            return self.fail("O nome do arquivo não é UTF-8 válido e não pode ser guardado.");
        };
        let was = self.settings.preferred_mod(&name) == Some(file);
        self.settings
            .set_preferred_mod(&name, (!was).then_some(file));
        self.status = Some(if was {
            format!("No preferred file for the mod {name} any more")
        } else {
            format!("{file} is now the preferred file for the mod {name}")
        });
        // the Mods menu's entries follow the preference without reading the folder again
        let pref = self.settings.preferred_mod(&name).map(str::to_owned);
        if let Some(Ok(list)) = &mut self.mod_list {
            for e in list
                .iter_mut()
                .filter(|e| mods::names_match(&e.name, &name))
            {
                e.resolve(pref.as_deref());
            }
        }
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
    }

    /// A click on a variant of the Mods menu: the active one is made (or stops being) the
    /// preferred file; another one is played for the song, like any mod choice.
    pub fn choose_variant(&mut self, path: PathBuf) {
        if self.doc.kit == Kit::Mod(path.clone()) {
            self.action(|s| s.toggle_preferred(&path));
        } else {
            self.use_kit(Kit::Mod(path));
        }
    }

    /// Reads the Mods folder again (task-101): the Mods menu's list is read here and nowhere
    /// else, at the app's start, by Mods > Refresh List and when the Mods folder setting
    /// changes. The caches that depend on the folder's files go with it: the demo answer of
    /// the current mod and the splash picture of the mod window.
    pub fn refresh_mods(&mut self) {
        #[cfg(target_os = "android")]
        if self.start_mods_refresh(false, Vec::new()) {
            return;
        }
        let result = self.list_mods().map(|list| {
            let local = Self::local_kit_names(&list);
            (list, local)
        });
        self.adopt_mods_refresh(result, false, Vec::new());
    }

    fn local_kit_names(list: &[ModEntry]) -> Vec<String> {
        // only playable mods are kits: a non-recrypted file listed on
        // the bar would not load when chosen (Elton, 15/12)
        list.iter()
            .filter(|e| {
                // the ReBirth 1.x mods stay out of the kit list
                // (Elton, 15/12), like in the index catalog
                let one_x = |p: &Path| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("(1."))
                };
                (mods::playable(&e.path) && !one_x(&e.path))
                    || e.variants
                        .iter()
                        .any(|v| mods::playable(&v.path) && !one_x(&v.path))
            })
            .map(|e| e.name.clone())
            .collect()
    }

    // Android only: its callers scan off-thread there; elsewhere the
    // scan is inline and this would be dead code.
    #[cfg(target_os = "android")]
    fn start_mods_refresh(&mut self, reported: bool, before: Vec<PathBuf>) -> bool {
        let settings = self.settings.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let started = std::thread::Builder::new()
            .name("mods-refresh".into())
            .spawn(move || {
                let result = Self::list_mods_with(&settings).map(|list| {
                    let local = Self::local_kit_names(&list);
                    (list, local)
                });
                let _ = tx.send(result);
            })
            .is_ok();
        if started {
            self.mods_refresh_token += 1;
            self.mods_refresh = Some(ModsRefresh {
                token: self.mods_refresh_token,
                reported,
                before,
                rx,
            });
        }
        started
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn mods_refresh_frame(&mut self) {
        let Some(pending) = &self.mods_refresh else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(result) => {
                let pending = self.mods_refresh.take().unwrap();
                if pending.token == self.mods_refresh_token {
                    self.adopt_mods_refresh(result, pending.reported, pending.before);
                }
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.mods_refresh = None;
                self.fail("A leitura da pasta de mods parou inesperadamente.");
            }
        }
    }

    fn adopt_mods_refresh(
        &mut self,
        result: Result<(Vec<ModEntry>, Vec<String>), String>,
        reported: bool,
        before: Vec<PathBuf>,
    ) {
        match result {
            Ok((list, local)) => {
                // On the web the collection folder's lazy files are all
                // "playable" here, so the index's recrypted set is the
                // catalog instead (`web_collection_read` publishes it).
                #[cfg(target_arch = "wasm32")]
                let collection = self.settings.mods_dir.as_deref()
                    == Some(std::path::Path::new(crate::web::COLLECTION_MODS));
                #[cfg(not(target_arch = "wasm32"))]
                let collection = false;
                if !collection {
                    crate::drum_kits::publish_local(local);
                }
                self.mod_list = Some(Ok(list));
            }
            Err(e) => self.mod_list = Some(Err(e)),
        }
        self.demo_cache = None;
        self.splash = None;
        if reported {
            match &self.mod_list {
                Some(Ok(list)) => {
                    let shown = menu_mods(list);
                    let after: Vec<PathBuf> = shown.iter().flat_map(|e| e.paths()).collect();
                    let added = after.iter().filter(|p| !before.contains(p)).count();
                    let removed = before.iter().filter(|p| !after.contains(p)).count();
                    let folder = match self.mod_opts().mod_dir() {
                        Ok(Some(d)) => format!(" in {}", d.display()),
                        _ => String::new(),
                    };
                    let n = shown.len();
                    let s = if n == 1 { "" } else { "s" };
                    self.status = Some(format!(
                        "Mod list refreshed: {n} mod{s}{folder} (+{added}, -{removed})"
                    ));
                }
                Some(Err(e)) => {
                    let e = e.clone();
                    self.status = None;
                    self.fail(e);
                }
                None => {}
            }
        }
    }

    /// Mods > Refresh List: [`App::refresh_mods`], then the result on the status line, as the
    /// export reports its end: "Mod list refreshed: N mods in <folder> (+a, -b)" with what
    /// changed against the previous list (by file), or a read error of the folder in the
    /// error banner. On Android the scan runs off the UI thread.
    pub fn refresh_mods_reported(&mut self) {
        self.action(|s| s.refresh_mods_reported_now());
    }

    fn refresh_mods_reported_now(&mut self) {
        let before: Vec<PathBuf> = match &self.mod_list {
            Some(Ok(l)) => menu_mods(l).iter().flat_map(|e| e.paths()).collect(),
            _ => Vec::new(),
        };
        #[cfg(target_os = "android")]
        if self.start_mods_refresh(true, before.clone()) {
            self.status = Some("Atualizando a lista de mods…".into());
            return;
        }
        let result = self.list_mods().map(|list| {
            let local = Self::local_kit_names(&list);
            (list, local)
        });
        self.adopt_mods_refresh(result, true, before);
    }

    /// The complete scanned list as last read by [`App::refresh_mods`]
    /// (our mods included; the menu displays [`menu_mods`] of it);
    /// None before the first read.
    pub fn mods(&self) -> Option<&Result<Vec<ModEntry>, String>> {
        self.mod_list.as_ref()
    }

    /// What the Mods menu checks for the current song (task-093): whether "Standard ReBirth" is
    /// checked, and the index in [`menu_mods`]`(list)` of the checked mod
    /// (one of ours checks nothing: it is not in the menu). The song's resolved kit decides: a
    /// mod is the entry of its file, so a mod the song names in another ASCII case is checked,
    /// and a mod chosen
    /// from outside the folder, or a song whose mod is missing (the built-in kit under another
    /// name), checks nothing. The original checks the item whose mod object is the active
    /// song's (`sub_40B977`, 0x40BF0C).
    pub fn mod_checks(&self, list: &[ModEntry]) -> (bool, Option<usize>) {
        match &self.doc.kit {
            Kit::Standard => (self.doc.mod_name == STANDARD, None),
            Kit::Mod(p) => (false, menu_mods(list).iter().position(|e| e.has(p))),
        }
    }

    /// The file of the mod called `mod_name`: in the Mods folder first, then in
    /// the Reborn folder (the mods the app downloaded, mod_download.rs). An
    /// explicit mod beats a downloaded one. Of the files that share the name, the
    /// preferred one if it is there, else the first by file name bytes (task-151).
    /// The one rule of the UI: a song open, and the Mods menu's entries
    /// ([`ModEntry::resolve`]) use it.
    pub fn resolve_mod_file(&self, mod_name: &str) -> Result<Option<PathBuf>, orb_cli::Fail> {
        // the web collection: the index's recrypted file, never a
        // non-recrypted variant of the same name (Elton, 15/12)
        #[cfg(target_arch = "wasm32")]
        if self.settings.mods_dir.as_deref()
            == Some(std::path::Path::new(crate::web::COLLECTION_MODS))
            && let Some(p) = crate::web::collection_mod_path(mod_name)
        {
            return Ok(Some(p));
        }
        // the scanned list first: choosing a kit must not rescan (and
        // re-read) the whole Mods folder (845 files took ~90 s)
        if let Some(Ok(list)) = &self.mod_list
            && let Some(e) = list.iter().find(|e| mods::names_match(&e.name, mod_name))
        {
            let pref = self.settings.preferred_mod(mod_name);
            let paths = e.paths();
            let pick = paths
                .iter()
                .find(|p| p.exists() && pref.is_some_and(|f| p.file_name().is_some_and(|n| n == f)))
                .or_else(|| paths.iter().find(|p| mods::playable(p)))
                .or(paths.first());
            if let Some(p) = pick
                && mods::playable(p)
            {
                return Ok(Some(p.clone()));
            }
            // a variante local não joga (não recifrada): a cópia
            // baixada na pasta do Reborn, jogável, vence — sem ela o
            // seletor baixava de novo e nunca aplicava (Elton, 15/12)
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(dir) = crate::mod_download::reborn_mods_dir()
                && orb_cli::fs::is_dir(&dir)
                && let Some(p) =
                    mods::find_preferring(&dir, mod_name, self.settings.preferred_mod(mod_name))?
                && mods::playable(&p)
            {
                return Ok(Some(p));
            }
            if let Some(p) = pick {
                return Ok(Some(p.clone()));
            }
        }
        if let Some(dir) = self.mod_opts().mod_dir()? {
            let pref = self.settings.preferred_mod(mod_name);
            if let Some(p) = mods::find_preferring(&dir, mod_name, pref)? {
                if mods::playable(&p) {
                    return Ok(Some(p));
                }
                // variante não jogável fora da lista escaneada também
                // não sombreia a cópia baixada jogável (15/12)
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(rdir) = crate::mod_download::reborn_mods_dir()
                    && orb_cli::fs::is_dir(&rdir)
                    && let Some(rp) = mods::find_preferring(&rdir, mod_name, pref)?
                    && mods::playable(&rp)
                {
                    return Ok(Some(rp));
                }
                return Ok(Some(p));
            }
        }
        // the Reborn folder (the mods the app downloaded, mod_download.rs):
        // the standalone app only, the web page has no downloads
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = crate::mod_download::reborn_mods_dir()
            && orb_cli::fs::is_dir(&dir)
        {
            let pref = self.settings.preferred_mod(mod_name);
            return mods::find_preferring(&dir, mod_name, pref);
        }
        Ok(None)
    }

    /// Whether `name` resolves on `machine` without the collection:
    /// Standard, a published pack for that machine (or a pack kit
    /// settled empty there), or a playable local mod. A machine that
    /// resolves this way is never "missing" and never banners, even
    /// when the song's GLOB mod is outside the collection (Elton,
    /// 21/12/2026, demo Chemical Brothers; gate E-KIT-11).
    fn kit_resolves(&self, name: &str, machine: usize) -> bool {
        name == STANDARD
            || !crate::drum_kit_mastering::pack_slots(name, machine).is_empty()
            || crate::drum_kit_mastering::pack_settled_empty(name, machine)
            || self
                .resolve_mod_file(name)
                .ok()
                .flatten()
                .is_some_and(|p| mods::playable(&p) && !orb_cli::fs::is_lazy(&p))
    }

    /// Whether the song's RKIT resolves on both machines (each
    /// machine's own ref, never the other machine's kit).
    fn rkit_resolves(&self, source: &rbs::Song) -> bool {
        let Some(rkit) = &source.rkit else {
            return false;
        };
        [&rkit.tr808, &rkit.tr909]
            .iter()
            .enumerate()
            .all(|(machine, kit)| match kit {
                rbs::KitRef::Standard => true,
                rbs::KitRef::Mod { name } => self.kit_resolves(name, machine),
                rbs::KitRef::User { .. } => false,
            })
    }

    /// The kit a song names: the standard kit, or the mod of that name in the Mods folder
    /// (or the Reborn folder, the mods the app downloaded). A mod that is not there is
    /// downloaded in the background by the standalone app (the frame applies it when it
    /// lands, if the song still names it) and the built-in kit plays meanwhile; a mod
    /// the collection does not have gives the standard kit and an error.
    pub(crate) fn kit_for(&mut self, mod_name: &str) -> Kit {
        if mod_name == STANDARD {
            return Kit::Standard;
        }
        match self.resolve_mod_file(mod_name) {
            // a file that cannot play (not recrypted) is as absent:
            // the download brings the recrypted one (Elton, 15/12).
            // A lazy file (web collection, not read yet) is as absent
            // too: with a published pack the .rbm is never downloaded
            // (web_fetch_and_open skips it), so reading it here failed
            // with "not read from the computer yet" (Elton, 21/12,
            // Savage Hurricane); the pack branch below plays Standard
            // meanwhile and the async apply brings the pack samples.
            Ok(Some(p)) if mods::playable(&p) && !orb_cli::fs::is_lazy(&p) => Kit::Mod(p),
            Ok(Some(_)) | Ok(None) => {
                // pack de samples publicado: a música toca o kit sem
                // baixar o .rbm (Elton, 18/12); o apply assíncrono
                // busca o pack (cache primeiro) e só cai para o mod
                // se o pack falhar
                if crate::drum_kit_mastering::has_pack(mod_name) {
                    self.status = Some(format!(
                        "Kit \"{mod_name}\": baixando o pack de samples (sem mod). \
                         O kit embutido toca enquanto isso."
                    ));
                    return Kit::Standard;
                }
                // the mod is not installed: the standalone app downloads it in the
                // background; the web page and the plugin have no downloads
                #[cfg(not(target_arch = "wasm32"))]
                if self.download_mod(mod_name) {
                    self.status = Some(format!(
                        "The mod \"{mod_name}\" is not installed; downloading it. The \
                         built-in kit plays meanwhile."
                    ));
                    return Kit::Standard;
                }
                self.fail(format!(
                    "O mod \"{mod_name}\" não foi achado na pasta de mods; o kit embutido \
                     toca. Escolha-o no menu Mods."
                ));
                Kit::Standard
            }
            Err(orb_cli::Fail(_, m)) => {
                self.fail(m);
                Kit::Standard
            }
        }
    }

    /// The drum samples of a kit: the built-in ones, or a mod's on top of them.
    pub(crate) fn kit_samples(&self, kit: &Kit) -> Result<Option<Arc<SampleSet>>, String> {
        match kit {
            Kit::Standard => Ok(self.samples.clone()),
            Kit::Mod(path) => {
                // a mod's missing slots come from the built-in kit
                let builtin = self
                    .samples
                    .clone()
                    .unwrap_or_else(rbm::standard::builtin_samples);
                load_mod(path, &builtin)
                    .map(|s| Some(Arc::new(s)))
                    .map_err(|orb_cli::Fail(_, m)| m)
            }
        }
    }

    /// The kit of one `RKIT` machine reference: the song's mod looked up by INFO name,
    /// or the built-in kit when it cannot be resolved (an unresolvable kit never fails
    /// the song load, per ROADMAP 5.2). A user folder has no loader yet (T2).
    fn kit_for_ref(&mut self, kit: &rbs::KitRef) -> Kit {
        match kit {
            rbs::KitRef::Standard => Kit::Standard,
            rbs::KitRef::Mod { name } => self.kit_for(name),
            rbs::KitRef::User { dir } => {
                self.fail(format!(
                    "A pasta de kit do usuário \"{dir}\" ainda não é suportada; o kit embutido toca \
                     nessa máquina."
                ));
                Kit::Standard
            }
        }
    }

    /// Tratamento por voz só sobre kit de mod de verdade: kit
    /// ausente/baixando toca Standard cru, nunca Standard tratado
    /// com o nome do mod que falta.
    fn treated_if_mod(
        kit: &Kit,
        samples: &Arc<SampleSet>,
        name: &str,
        machine: usize,
    ) -> Arc<SampleSet> {
        if matches!(kit, Kit::Mod(_)) {
            crate::drum_kit_mastering::treated(samples, name, machine)
        } else {
            samples.clone()
        }
    }

    /// The drum samples of the song's kit, and the kit the document keeps: `kit` is the
    /// song's named mod (the GLOB name). When the song's `RKIT` chunk names a different
    /// kit per fixed machine, each machine plays its own kit, composed into one set
    /// (the 808 half from one kit, the 909 half from the other); otherwise the song's
    /// single kit plays, as before. A kit that cannot be loaded falls back to the
    /// built-in kit, and the document keeps the named mod either way.
    pub(crate) fn samples_for(
        &mut self,
        source: &rbs::Song,
        kit: Kit,
    ) -> (Kit, Option<Arc<SampleSet>>, [Kit; 2], [String; 2]) {
        let names = document::kit_names_of(source);
        let load = |s: &mut Self, kit: &Kit| match s.kit_samples(kit) {
            Ok(samples) => Some(samples),
            Err(e) => {
                s.fail(e);
                None
            }
        };
        let Some(rkit) = &source.rkit else {
            return match load(self, &kit) {
                Some(samples) => (
                    kit.clone(),
                    samples.map(|s| {
                        let s = Self::treated_if_mod(&kit, &s, &names[0], 0);
                        Self::treated_if_mod(&kit, &s, &names[1], 1)
                    }),
                    [kit.clone(), kit],
                    names,
                ),
                None => (
                    Kit::Standard,
                    self.samples.clone(),
                    [Kit::Standard, Kit::Standard],
                    names,
                ),
            };
        };
        let kit808 = self.kit_for_ref(&rkit.tr808);
        let kit909 = self.kit_for_ref(&rkit.tr909);
        if kit808 == kit909 {
            // the chunk names one kit for both machines: it is the kit that plays,
            // even when the GLOB name disagrees (a hand-made file)
            return match load(self, &kit808) {
                Some(samples) => (
                    kit808.clone(),
                    samples.map(|s| {
                        let s = Self::treated_if_mod(&kit808, &s, &names[0], 0);
                        Self::treated_if_mod(&kit808, &s, &names[1], 1)
                    }),
                    [kit808.clone(), kit808],
                    names,
                ),
                None => (
                    Kit::Standard,
                    self.samples.clone(),
                    [Kit::Standard, Kit::Standard],
                    names,
                ),
            };
        }
        // `load` returns `Option<Option<...>>`: the outer `None` is a load error, the
        // inner `None` is the built-in kit with no samples loaded yet.
        let (Some(Some(a)), Some(Some(b))) = (load(self, &kit808), load(self, &kit909)) else {
            return (
                Kit::Standard,
                self.samples.clone(),
                [Kit::Standard, Kit::Standard],
                names,
            );
        };
        (
            kit,
            Some(Arc::new(SampleSet::composed(
                &Self::treated_if_mod(&kit808, &a, &names[0], 0),
                &Self::treated_if_mod(&kit909, &b, &names[1], 1),
            ))),
            [kit808, kit909],
            names,
        )
    }

    // ---- opening ------------------------------------------------------------------------

    /// Whether replacing the song asks first: unsaved changes, with a player. Never in a
    /// plugin's editor, whose song is kept in the host's project and which has no Save
    /// (task-201).
    pub(crate) fn asks_to_save(&self) -> bool {
        self.doc.modified && self.link.is_some() && !self.is_plugin()
    }

    /// Opens the song at `path`: with unsaved changes first asks what to do with them.
    pub fn open_song(&mut self, path: &Path) {
        if self.asks_to_save() {
            self.prompt = Some(Then::Open(path.to_path_buf()));
        } else {
            self.open_now(path);
        }
    }

    /// Opens the song at `path` in the player, replacing the document; a failure goes to the
    /// error banner and leaves the song open as it was.
    pub fn open_now(&mut self, path: &Path) {
        self.action(|s| s.open_now_inner(path));
    }

    fn open_now_inner(&mut self, path: &Path) {
        // a song opened by hand stops the radio (task-339)
        #[cfg(not(target_arch = "wasm32"))]
        self.radio_stop_on_manual_open();
        if self.link.is_none() {
            self.fail("Não há player para abrir a música.");
            return;
        }
        match session::open_song(path) {
            Ok(opened) => self.adopt(path, opened),
            Err(e) => self.fail(e),
        }
    }

    /// Makes a song that was read the open document: its mod is looked up, the song is loaded
    /// with that kit.
    pub fn adopt(&mut self, path: &Path, opened: session::Opened) {
        self.action(|s| s.adopt_as(Some(path.to_path_buf()), opened, None, None));
    }

    /// The panel prefix of a fixed machine's dedicated rack in the plugin's editor: the
    /// plugin's orb-ui has no `rack-modular` feature, so the standalone's
    /// `App::dedicated_prefix` does not exist here; a module's rack has no plate in the editor
    /// and is skipped.
    fn plugin_dedicated_prefix(owner: crate::rack_layout::Owner) -> Option<&'static str> {
        use crate::rack_layout::Owner;
        Some(match owner {
            Owner::Fixed(0) => "fx_tb303_1",
            Owner::Fixed(1) => "fx_tb303_2",
            Owner::Fixed(2) => "fx_tr808",
            Owner::Fixed(3) => "fx_tr909",
            Owner::Fixed(4) => "s3m",
            _ => return None,
        })
    }

    /// [`App::adopt`] for a song that may have no file (`path` is `None`: Untitled) and may be
    /// given its mod (`forced`: the mod's INFO name and kit) instead of the one it names.
    pub(crate) fn adopt_as(
        &mut self,
        path: Option<PathBuf>,
        opened: session::Opened,
        forced: Option<(String, Kit)>,
        display_name: Option<String>,
    ) {
        let (mod_name, kit) = match forced {
            Some(f) => f,
            None => {
                let name = opened.engine.mod_name.clone();
                // RKIT resolving on both machines is what plays: a
                // GLOB mod outside the collection must not banner or
                // download over it (Elton, 21/12/2026; E-KIT-11).
                // The GLOB kit is taken quietly when it is local.
                let kit = if self.rkit_resolves(&opened.source) {
                    match self.resolve_mod_file(&name) {
                        Ok(Some(p)) if mods::playable(&p) && !orb_cli::fs::is_lazy(&p) => {
                            Kit::Mod(p)
                        }
                        _ => Kit::Standard,
                    }
                } else {
                    self.kit_for(&name)
                };
                (name, kit)
            }
        };
        // a mod that does not load (not recrypted, unreadable) plays the built-in kit;
        // an RKIT chunk may name a kit per machine instead of the song's single mod
        let (kit, samples, kits, kit_names) = self.samples_for(&opened.source, kit);
        if self.is_plugin() {
            // the plugin's song (task-201): the mod first (the song is built with it), then
            // the song; the panel shows it at the next refresh, now
            let before = self.doc.kit.clone();
            if let Err(e) = self.embed_drum_kits(&kits, &kit_names) {
                self.fail(e);
            }
            let file = opened.file.clone();
            match self.embed().map(|e| e.load_song(Some(file))) {
                Some(Ok(())) => {
                    self.embed_refresh();
                    // prioridade do kit baixado (Elton, 20/12): o
                    // pack busca mesmo com mod instalado tocando; se
                    // não baixar, o mod instalado fica
                    if kit_names.iter().any(|n| {
                        n != STANDARD
                            && (crate::drum_kit_mastering::has_pack(n)
                                || !crate::drum_kit_mastering::pack_index_landed())
                    }) {
                        self.apply_drum_kits_maybe_async(kits.clone(), kit_names.clone(), None);
                    }
                    if self.doc.kit != before {
                        self.mod_opened();
                    }
                    // the 3-M4T1C and the dedicated racks come with the song too (its SMPL
                    // and RACK/RFXD chunks): the panel shows them, as the standalone does.
                    // The engine gets them from the plugin (OrbParams::load -> send_studio);
                    // the panel's own decode into the player is the standalone's (its link),
                    // which the plugin does not have.
                    let mut skipped: Vec<String> = Vec::new();
                    match &opened.source.smpl {
                        Some(smpl) => skipped.extend(self.panel.apply_smpl(smpl)),
                        None => self.panel.clear_sampler(),
                    }
                    for (owner, fx) in document::dedicated_fx_of(&opened.source) {
                        if let Some(prefix) = Self::plugin_dedicated_prefix(owner) {
                            self.panel.apply_dedicated(prefix, &fx);
                        }
                    }
                    if !skipped.is_empty() {
                        self.fail(format!(
                            "Samples ignorados (acima do limite de 16 MiB ou não decodificáveis): {}",
                            skipped.join(", ")
                        ));
                    }
                }
                Some(Err(e)) => self.fail(e),
                None => {}
            }
            return;
        }
        // whole-mod choice supersedes any pack/async kit in flight
        // (reviewer, 19/12): its landing must not overwrite this
        self.drum_kit_apply_token += 1;
        #[cfg(target_arch = "wasm32")]
        {
            self.drum_pack_pending = None;
        }
        self.drum_pack_current = [None, None];
        let Some(link) = &mut self.link else {
            return;
        };
        // a song the node pool refuses opens no window (sub_40B575's STOP alert): the current
        // song, the panel and the document stay, and no startup sound plays
        if link.load(&opened.engine, samples, &mut self.panel).is_err() {
            self.fail("Não há memória suficiente para abrir a música.");
            // the start song refused: the player keeps the built-in kit, which counts as the
            // kit that played, so a later song on it plays nothing (task-099)
            self.settled = true;
            return;
        }
        // the Studio comes with the song (SMPL/RACK/RFXD/BCSH), applied by
        // the shared path the Live PA instances use too
        let mut studio = crate::studio::StudioState::default();
        let studio_load = studio.from_song(&mut self.panel, &opened.source);
        self.modules = studio.modules;
        #[cfg(feature = "rack-modular")]
        self.reset_next_module_id();
        #[cfg(feature = "rack-modular")]
        {
            self.dedicated_fx = studio.dedicated_fx;
        }
        self.bitcrush = studio.bitcrush;
        // the mastering suite comes with the song too (its MBUS/MSTR/VSTR
        // chunks): a song without them loads every strip and the bus off
        // with their defaults (the original sound)
        self.master_bus = studio.master_bus;
        self.machine_strips = studio.machine_strips;
        self.voice_strips = studio.voice_strips;
        self.master_rack = studio.master_rack;
        self.master_preset_name = studio.master_preset_name.clone();
        let skipped = studio_load.skipped;
        for (lane, wave) in studio_load.waves {
            self.studio_sample_done(lane, wave);
        }
        if !skipped.is_empty() {
            self.fail(format!(
                "Samples ignorados (acima do limite de 16 MiB ou não decodificáveis): {}",
                skipped.join(", ")
            ));
        }
        // the song document's constructor `sub_425C4D` opens the mod, then `sub_426C67`
        // (0x425FAB for a 1.x song, 0x426400 for an RBS song): the old song was closed first
        // (the unsaved prompt is the close's), so this song is its mod's only user
        self.settle(
            path,
            display_name,
            opened.source,
            opened.facts_1x,
            mod_name,
            kit,
            kits,
            kit_names,
        );
        // prioridade do kit baixado (Elton, 20/12): busca o pack
        // fora da UI (cache primeiro) mesmo com mod instalado
        // tocando; se não baixar, o mod instalado fica, e sem ele o
        // download do .rbm/Standard, como antes
        if self.doc.kit_names.iter().any(|n| {
            n != STANDARD
                && (crate::drum_kit_mastering::has_pack(n)
                    || !crate::drum_kit_mastering::pack_index_landed())
        }) {
            let kits = self.doc.kits.clone();
            let names = self.doc.kit_names.clone();
            self.apply_drum_kits_maybe_async(kits, names, None);
        }
        // the GENERATE menu comes with the song: an `.rbsx`'s OGEN chunk first (its
        // settings win over the RGEN chunk), else the RGEN chunk; a song with neither
        // starts with the menu empty. The OGEN chunk's other lines stay in `ogen` for
        // the round-trip back to ORB-338X.
        let ogen = crate::rbsx::split(&mut self.doc.source);
        let gen_state = ogen
            .as_ref()
            .map(|(gen_state, _)| gen_state.clone())
            .or_else(|| {
                self.doc
                    .source
                    .rgen
                    .as_ref()
                    .map(|r| crate::rgen::decode(&r.lines))
            })
            .unwrap_or_default();
        self.ogen = ogen.map(|(_, ogen)| ogen);
        self.set_gen_state(gen_state);
        self.studio_start();
    }

    /// Whether the current song's mod has a `Demo.rbs` (the Mods menu's "Demo Song"): never for
    /// the built-in kit. The answer for a mod file is kept until another mod is asked.
    pub fn has_demo(&mut self) -> bool {
        let Kit::Mod(p) = &self.doc.kit else {
            return false;
        };
        if let Some((cp, has)) = &self.demo_cache
            && cp == p
        {
            return *has;
        }
        let has = session::mod_has_demo(p);
        self.demo_cache = Some((p.clone(), has));
        has
    }

    /// Mods > Demo Song: opens the demo of the current song's mod, like [`App::open_song`]
    /// opens a file (the unsaved prompt first).
    pub fn demo_song(&mut self) {
        let Kit::Mod(p) = self.doc.kit.clone() else {
            return;
        };
        if self.asks_to_save() {
            self.prompt = Some(Then::Demo(p));
        } else {
            self.open_demo_now(&p);
        }
    }

    /// Opens the `Demo.rbs` of the mod file `mod_path` as a song that was never saved
    /// (Untitled, so Save goes to Save As and never writes into the mod), on that mod. The
    /// load is [`App::adopt_as`]'s: the player stops the playing song, and a demo the node pool
    /// refuses opens nothing. A failure goes to the error banner.
    pub fn open_demo_now(&mut self, mod_path: &Path) {
        self.action(|s| s.open_demo_inner(mod_path));
    }

    fn open_demo_inner(&mut self, mod_path: &Path) {
        if self.link.is_none() {
            self.fail("Não há player para abrir a música.");
            return;
        }
        let label = format!("{}: {}", mod_path.display(), session::DEMO);
        let opened = session::mod_demo(mod_path).and_then(|b| session::open_bytes(&b, &label));
        let info = session::mod_info(mod_path);
        match (opened, info) {
            (Ok(mut opened), Ok(info)) => {
                // the song's mod is the mod it came from, whatever its GLOB names
                opened.source.glob.mod_name = info.name.clone();
                opened.source.glob.mod_ftp = info.ftp;
                opened.source.glob.mod_www = info.web;
                opened.engine.mod_name = info.name.clone();
                #[cfg(target_arch = "wasm32")]
                let serial = self.doc_serial;
                let display_name = format!("{} Demo.rbs", info.name);
                self.adopt_as(
                    None,
                    opened,
                    Some((info.name, Kit::Mod(mod_path.to_path_buf()))),
                    Some(display_name),
                );
                // the page's address names the demo of a collection mod (task-326)
                #[cfg(target_arch = "wasm32")]
                if self.doc_serial != serial {
                    self.web_nav.demo_of = Some(mod_path.to_path_buf());
                }
            }
            (Err(e), _) | (_, Err(e)) => self.fail(e),
        }
    }

    /// The song is loaded in the player: its mod's startup sound plays when the preference is
    /// on and the kit changed (task-099), and the document is the song, not modified. The tail
    /// of [`App::adopt`] and [`App::fresh`].
    #[allow(clippy::too_many_arguments)]
    fn settle(
        &mut self,
        path: Option<PathBuf>,
        display_name: Option<String>,
        source: rbs::Song,
        facts_1x: Option<SongFacts>,
        mod_name: String,
        kit: Kit,
        kits: [Kit; 2],
        kit_names: [String; 2],
    ) {
        // only a changed kit plays its sound (task-099); the first song has no previous kit
        if !self.settled || self.doc.kit != kit {
            self.mod_opened();
        }
        self.settled = true;
        self.doc_serial += 1;
        // the kit bars show the song's own assignment (RKIT/GLOB),
        // never the previous song's (Elton, 14/12)
        self.panel.drum_kit = kit_names.clone();
        self.panel.drum_kit_list = None;
        self.doc = Document {
            source,
            facts_1x,
            path,
            display_name,
            modified: false,
            mod_name,
            kit,
            kit_names,
            kits,
        };
        self.undo = None;
        self.events_seen = 0;
    }

    /// The app's start (`sub_480AA0`, docs/ui_spec.md section 18): the song named on the
    /// command line is opened ([`App::adopt`]); without one the new empty song stays, and its
    /// mod's startup sound plays as the original's Untitled song's on "Standard ReBirth"
    /// (`sub_40A50D` -> `sub_40A581` -> `sub_426CA8`, `sub_426C67` at 0x426D48) when the
    /// preference is on.
    pub fn start(&mut self, song: Option<(PathBuf, session::Opened)>) {
        self.refresh_mods();
        match song {
            Some((path, opened)) => self.adopt(&path, opened),
            None => self.fresh(),
        }
    }

    /// The state of an app started without a song: the empty song, Untitled, on the standard
    /// mod, not modified, stopped, the panel at its values; its mod's startup sound plays when
    /// the preference is on and the kit changed ([`App::mod_opened`], task-099). The settings
    /// stay. [`App::start`] and File > New
    /// ([`App::new_now`]) both come here. Without a player there is nothing to load: the
    /// panel and the document are made new. The sampler opens with the default kit on its
    /// lanes ([`App::load_default_kit`]).
    fn fresh(&mut self) {
        self.modules = Vec::new();
        // a new song starts with the GENERATE menu empty (its UNDO steps were the old
        // song's) and no `.rbsx` lines kept
        self.set_gen_state(crate::rgen::GenState::default());
        self.ogen = None;
        #[cfg(feature = "rack-modular")]
        self.reset_next_module_id();
        if self.is_plugin() {
            // the plugin's new song, on the plugin's mod (task-201)
            match self.embed().map(|e| e.load_song(None)) {
                Some(Ok(())) => self.embed_refresh(),
                Some(Err(e)) => self.fail(e),
                None => {}
            }
            return;
        }
        if self.link.is_none() {
            self.panel = crate::model::Panel::new();
        } else {
            let samples = self.samples.clone();
            if let Some(link) = &mut self.link {
                link.load_new(samples, &mut self.panel);
            }
        }
        // a new song opens with the default kit on the sampler's lanes
        self.load_default_kit();
        self.settle(
            None,
            None,
            rbs::Song::empty(),
            None,
            STANDARD.into(),
            Kit::Standard,
            [Kit::Standard, Kit::Standard],
            [STANDARD.into(), STANDARD.into()],
        );
    }

    /// File > New: with unsaved changes first asks what to do with them.
    pub fn new_song(&mut self) {
        if self.asks_to_save() {
            self.prompt = Some(Then::New);
        } else {
            self.new_now();
        }
    }

    /// Replaces the open song with the start state (`Link::load_new` stops the playing song).
    pub fn new_now(&mut self) {
        // a new song stops the radio (task-339)
        #[cfg(not(target_arch = "wasm32"))]
        self.radio_stop_on_manual_open();
        self.fresh();
    }

    /// `sub_426C67` after a song's mod was opened by its only user (word +1088 is 1,
    /// 0x426C6E): top-level msg 58, the mod's startup sound, when "Play Mod Startup Sound" is
    /// on (`sub_4098C3` at 0x426C85).
    fn mod_opened(&mut self) {
        if !self.settings.startup_sound {
            return;
        }
        if let Some(link) = &mut self.link {
            link.startup_sound();
        }
    }

    // ---- saving -------------------------------------------------------------------------

    /// The song as the panel shows it, as an `.rbs` file's bytes.
    pub fn song_bytes(&mut self) -> Result<Vec<u8>, String> {
        self.song_for_save(false)?
            .write()
            .map_err(|e| format!("não consegui escrever a música: {e}"))
    }

    pub(crate) fn song_for_save(&mut self, rbsx: bool) -> Result<rbs::Song, String> {
        // the GENERATE menu's settings first: `compose` takes `link` mutably below,
        // and a method on `self` cannot borrow it again inside that call.
        let gen_state = self.gen_state();
        // the dedicated racks first: they read the panel, before `link` borrows
        // the app mutably below
        #[cfg(feature = "rack-modular")]
        let dedicated = self.dedicated_pairs();
        #[cfg(not(feature = "rack-modular"))]
        let dedicated: Vec<(crate::rack_layout::Owner, rbs::DedicatedFx)> = Vec::new();
        let Some(link) = &mut self.link else {
            return Err("There is no song to save.".into());
        };
        let before = link.recorded_revision();
        link.refresh_tracks();
        self.doc.modified |= link.recorded_revision() != before;
        let mut song = document::compose_rkit(
            &self.doc.source,
            &self.panel,
            link,
            &self.doc.mod_name,
            &self.modules,
            &dedicated,
            document::rgen_of(&gen_state),
            document::smpl_of(&self.panel),
            document::bcsh_of(&self.bitcrush),
            &self.doc.kit_names,
            document::mbus_of(&self.master_bus, &self.master_preset_name),
            document::mstr_of(&self.machine_strips),
            document::vstr_of(&self.voice_strips),
            document::mrck_of(&self.master_rack),
        );
        // the `.rbsx`'s OGEN chunk: only an `.rbsx` carries it (its GENERATE settings
        // and the lines the Reborn does not own yet); an `.rbs`/`.rbse` keeps the
        // GENERATE settings in `RGEN` instead, and the chunk goes.
        if rbsx {
            song.rgen = None;
            crate::rbsx::attach(&mut song, &gen_state, self.ogen.as_ref());
        } else {
            song.unknown.retain(|u| u.tag != crate::rbsx::TAG);
        }
        Ok(song)
    }

    /// The song as a standard `.rbs`: the panel's state with every fork chunk
    /// stripped ([`document::standard_rbs`]), so a plain ReBirth opens it.
    pub fn song_for_standard_rbs(&mut self) -> Result<rbs::Song, String> {
        Ok(document::standard_rbs(&self.song_for_save(false)?))
    }

    /// Exports the song as a standard `.rbs` to `path`: an export, so the
    /// song's file and its modified flag do not change. An error is shown in
    /// the error banner and nothing else changes.
    pub fn export_standard_rbs_to(&mut self, path: &Path) {
        self.action(|s| s.export_standard_rbs_to_inner(path));
    }

    fn export_standard_rbs_to_inner(&mut self, path: &Path) {
        let result = self.song_for_standard_rbs().and_then(|song| {
            let bytes = song
                .write()
                .map_err(|e| format!("não consegui escrever a música: {e}"))?;
            session::write_file(path, &bytes)?;
            Ok(())
        });
        match result {
            Ok(()) => self.status = Some(format!("Exported {}", path.display())),
            Err(e) => self.fail(e),
        }
    }

    /// Save: to the song's file, or Save As for a song that has none. On the web: to where the
    /// last Save As of this song went (a file handle, or a download again), else Save As.
    pub fn save(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            let again = self
                .web_target
                .as_ref()
                .and_then(|s| s.again(self.doc_serial, self.doc.path.as_deref()))
                .map(Path::to_path_buf);
            match again {
                Some(p) => self.save_to(&p),
                None => self.web_save_as(),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        match self.doc.path.clone() {
            Some(p) => self.save_to(&p),
            None => self.open_browser(Mode::SaveSong),
        }
    }

    /// Writes the song to `path`; it becomes the song's file and the song is no longer modified.
    /// An error is shown in the error banner and nothing else changes.
    pub fn save_to(&mut self, path: &Path) {
        self.action(|s| s.save_to_inner(path));
    }

    fn save_to_inner(&mut self, path: &Path) {
        #[cfg(target_arch = "wasm32")]
        let target = self
            .web_target
            .as_ref()
            .and_then(|s| s.target_for(self.doc_serial, path))
            .cloned()
            .ok_or_else(|| format!("{}: no place to save to", path.display()));
        let result = self
            .song_for_save(crate::rbsx::is_rbsx(path))
            .and_then(|mut song| {
                // the save's extension chooses the container: a `.rbse` keeps the Reborn-only
                // catalog, any other extension writes the standard one — so a plain Save of
                // an `.rbse` song never converts it back to RB40, and Save As to `.rbs` is
                // the explicit way back.
                song.container = rbs::Container::of_save_path(path);
                let bytes = song
                    .write()
                    .map_err(|e| format!("não consegui escrever a música: {e}"))?;
                session::write_file(path, &bytes)?;
                // the page's files are its memory's: the song goes to the computer where Save As
                // chose (`web_save_to`; task-172); `web_written` finishes the save
                #[cfg(target_arch = "wasm32")]
                crate::web::write_target(crate::web::SaveFor::Song, &target?, bytes);
                Ok(song)
            });
        match result {
            Ok(song) => {
                self.doc.facts_1x = None;
                self.doc.source = song;
                self.doc.path = Some(path.to_path_buf());
                self.doc.modified = false;
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.status = Some(format!("Saved {}", path.display()));
                    if let Some(t) = self.after_save.take() {
                        self.proceed(t);
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    self.status = Some(format!("Saving {name} ..."));
                }
            }
            Err(e) => {
                self.after_save = None;
                self.fail(e);
            }
        }
    }

    // ---- exporting ----------------------------------------------------------------------

    /// Starts the export of the loop to `path` (the format is its extension) on its own thread:
    /// the song as saved is rendered by `orb render`'s code (`orb_cli::render`), so the file is
    /// the one `orb render` writes for the saved song.
    pub fn export_to(&mut self, path: &Path) {
        self.export_to_format(path, None);
    }

    /// [`App::export_to`] with the Export browser's chosen format, which the path alone
    /// cannot tell for the 24-bit WAV (the same `.wav` extension as the 16-bit one).
    pub fn export_to_format(&mut self, path: &Path, chosen: Option<ExportFormat>) {
        #[cfg(not(target_arch = "wasm32"))]
        self.action(|s| s.export_to_inner(path, chosen));
        #[cfg(target_arch = "wasm32")]
        {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let target = crate::web::SaveTarget::download(&name);
            self.action(|s| s.export_to_inner(path, target, chosen));
        }
    }

    /// The mastering chain as chosen (estilo+rack+caráter, strips,
    /// bitcrusher): the export renders with it, never unmastered
    /// (Elton, 18/12). The bus already carries the character overlay.
    fn export_mastering(&self) -> ExportMastering {
        ExportMastering {
            bus: self.master_bus,
            machine_strips: self.machine_strips,
            voice_strips: self.voice_strips,
            rack: self.master_rack,
            bitcrush: self.bitcrush,
        }
    }

    fn export_to_inner(
        &mut self,
        path: &Path,
        #[cfg(target_arch = "wasm32")] target: crate::web::SaveTarget,
        chosen: Option<ExportFormat>,
    ) {
        // the browser's choice wins when it fits the path's extension (wav 24-bit);
        // otherwise the extension decides, as before
        let chosen = chosen.filter(|f| {
            path.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case(f.extension()))
        });
        let Some(format) = chosen
            .or_else(|| ExportFormat::of_path(path))
            .map(|f| match f {
                ExportFormat::Wav => Format::Wav,
                ExportFormat::Wav24 => Format::Wav24,
                ExportFormat::Flac => Format::Flac,
                ExportFormat::Ogg => Format::Ogg,
            })
        else {
            self.fail(format!(
                "{}: a extensão da exportação precisa ser .wav, .flac ou .ogg",
                path.display()
            ));
            return;
        };
        if self.export.is_some() {
            self.fail("Uma exportação ainda está em andamento.");
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(pending) = &self.drum_kit_apply {
            let name = pending
                .names
                .iter()
                .find(|n| *n != STANDARD)
                .cloned()
                .unwrap_or_else(|| STANDARD.to_string());
            self.fail(format!(
                "O kit {name} ainda está carregando; exporte quando ele pousar."
            ));
            return;
        }
        // export nunca entrega Standard calado no lugar do pack que
        // toca/foi escolhido: pendente ou falho nomeia o kit e para
        // (revisor, 19/12)
        #[cfg(target_arch = "wasm32")]
        if let Some(pending) = &self.drum_pack_pending {
            let name = pending
                .names
                .iter()
                .find(|n| *n != STANDARD)
                .cloned()
                .unwrap_or_else(|| STANDARD.to_string());
            self.fail(format!(
                "O pack de samples do kit {name} ainda está baixando; exporte quando ele pousar."
            ));
            return;
        }
        #[cfg(target_arch = "wasm32")]
        for machine in 0..2 {
            let name = &self.doc.kit_names[machine];
            if name != STANDARD
                && self.doc.kits[machine] == Kit::Standard
                && crate::drum_kit_mastering::has_pack(name)
                && !crate::drum_kit_mastering::pack_settled_empty(name, machine)
                && self.drum_pack_current[machine]
                    .as_ref()
                    .is_none_or(|a| a.name != *name)
            {
                self.fail(format!(
                    "O pack de samples do kit {name} não está carregado na {}; escolha o kit de novo antes de exportar.",
                    ["808", "909"][machine]
                ));
                return;
            }
        }
        // the web exports FLAC only, whatever the name says (the user's decision of 2026-11-27)
        #[cfg(target_arch = "wasm32")]
        let _ = format;
        let song = self.song_bytes().and_then(|bytes| {
            let parsed = rbs::Song::parse(&bytes).map_err(|e| e.to_string())?;
            let mut song = orb_engine::load::convert(&parsed).map_err(|e| format!("{e:?}"))?;
            // the kit that plays, whatever the name says (a mod that was not found keeps its
            // name in the song)
            if matches!(self.doc.kit, Kit::Standard) {
                song.mod_name = STANDARD.into();
            }
            Ok(song)
        });
        let song = match song {
            Ok(s) => s,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let mods = ModOpts {
            mod_file: match &self.doc.kit {
                Kit::Mod(p) => Some(p.clone()),
                Kit::Standard => None,
            },
            ..ModOpts::default()
        };
        let label = self.doc.name();
        #[cfg(not(target_arch = "wasm32"))]
        let job = {
            let out = path.to_path_buf();
            let dw303 = self.panel.dw303;
            let dw_sub303 = self.panel.dw_sub303;
            // the export renders what plays: each machine's own kit
            // (treated by voice, composed) and the chosen mastering
            // chain — never the single GLOB mod unmastered (Elton,
            // 18/12). Kits compose on the export thread, not the UI's.
            let kits = self.doc.kits.clone();
            let kit_names = self.doc.kit_names.clone();
            let pack_current = self.drum_pack_current.clone();
            let builtin = self.samples.clone();
            let mastering = self.export_mastering();
            let (tx, rx) = std::sync::mpsc::channel();
            let progress = Arc::new(AtomicU32::new(export_progress_pack("Exporting", 0, 1)));
            let thread_progress = progress.clone();
            std::thread::spawn(move || {
                let mut report = |phase: &str, done: usize, total: usize| {
                    thread_progress
                        .store(export_progress_pack(phase, done, total), Ordering::Relaxed);
                };
                // composing the kits is the render's first step: 0% until it is done
                report("Exporting", 0, 1);
                let mut r = Renderer::new(mods);
                r.dw303 = dw303;
                r.dw_sub303 = dw_sub303;
                r.mastering = Some(mastering);
                // kit de pack (sem mod local) exporta o pack que
                // toca, do cache sample a sample, nunca o Standard
                let builtin_set = builtin
                    .clone()
                    .unwrap_or_else(rbm::standard::builtin_samples);
                let pack_result: Result<[Option<crate::drum_kit_pack::PackKit>; 2], String> =
                    (|| {
                        let mut pack: [Option<crate::drum_kit_pack::PackKit>; 2] = [None, None];
                        for m in 0..2 {
                            if kit_names[m] == STANDARD || kits[m] != Kit::Standard {
                                continue;
                            }
                            // o pack que já toca exporta como está, mesmo
                            // offline/sem índice; falhar aqui nunca vira
                            // Standard calado (revisor, 19/12)
                            if let Some(assignment) = &pack_current[m]
                                && assignment.name == kit_names[m]
                            {
                                let samples = crate::drum_kit_pack::assignment_samples(
                                assignment,
                                m,
                                &builtin_set,
                            )
                            .ok_or_else(|| {
                                format!(
                                    "O pack de samples do kit {} não decodifica na {}; exportação cancelada.",
                                    kit_names[m],
                                    ["808", "909"][m]
                                )
                            })?;
                                pack[m] = Some(crate::drum_kit_pack::PackKit {
                                    samples,
                                    slots: assignment.slots.clone(),
                                });
                                continue;
                            }
                            if crate::drum_kit_mastering::has_pack(&kit_names[m])
                                && !crate::drum_kit_mastering::pack_settled_empty(&kit_names[m], m)
                            {
                                match crate::drum_kit_pack::fetch_pack(
                                    &kit_names[m],
                                    m,
                                    &builtin_set,
                                ) {
                                    Some(Ok(p)) => pack[m] = Some(p),
                                    Some(Err(e)) => {
                                        return Err(format!(
                                            "{e}; exportação cancelada para não entregar o kit Standard no lugar do pack."
                                        ));
                                    }
                                    None => {
                                        return Err(format!(
                                            "O pack de samples do kit {} não está disponível na {}; exportação cancelada.",
                                            kit_names[m],
                                            ["808", "909"][m]
                                        ));
                                    }
                                }
                            }
                        }
                        Ok(pack)
                    })();
                let result = pack_result
                    .and_then(|pack| composed_samples_off_ui(&kits, &kit_names, &builtin, &pack))
                    .and_then(|samples| {
                        r.drum_samples = samples;
                        r.render_to_file_progress(
                            &label,
                            &song,
                            DEFAULT_IDLE_BLOCKS,
                            format,
                            DEFAULT_QUALITY,
                            &out,
                            &mut report,
                        )
                        .map_err(|orb_cli::Fail(_, m)| m)
                    });
                let _ = tx.send(result);
            });
            Job {
                rx,
                progress,
                path: path.to_path_buf(),
            }
        };
        // the web page has one thread: the export runs in slices, one per frame
        // (`poll_export`; task-170)
        #[cfg(target_arch = "wasm32")]
        let job = match self
            .composed_samples(&self.doc.kits.clone(), &self.doc.kit_names.clone())
            .and_then(|samples| {
                WebExport::start(
                    mods,
                    &label,
                    &song,
                    self.panel.dw303,
                    self.panel.dw_sub303,
                    samples,
                    self.export_mastering(),
                )
            }) {
            Ok(web) => Job {
                web,
                target,
                path: path.to_path_buf(),
            },
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let name = path
            .file_name()
            .map_or_else(|| "export".into(), |n| n.to_string_lossy().into_owned());
        self.status = Some(format!("Exporting {name} ... 0%"));
        self.export = Some(job);
    }

    /// Runs the next slice of the web's export, shows its progress, and at the end encodes the
    /// file and has the browser download it.
    #[cfg(target_arch = "wasm32")]
    pub fn poll_export(&mut self, ctx: &Context) {
        let Some(job) = &mut self.export else {
            return;
        };
        let name = job
            .path
            .file_name()
            .map_or_else(|| "export".into(), |n| n.to_string_lossy().into_owned());
        match job.web.slice() {
            None => {
                let (what, pc) = job.web.progress();
                self.status = Some(format!("{what} {name} ... {pc}%"));
                ctx.request_repaint();
            }
            Some(Ok(bytes)) => {
                if let Some(job) = self.export.take() {
                    crate::web::write_target(crate::web::SaveFor::Export, &job.target, bytes);
                    self.status = Some(format!("Writing {name} ..."));
                }
            }
            Some(Err(e)) => {
                self.status = None;
                self.export = None;
                self.fail(format!("A exportação falhou: {e}"));
            }
        }
    }

    /// File > Save As on the web: the browser's save picker, else a download named after the
    /// song (`web_save_to` once the browser answers).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_save_as(&mut self) {
        let name = self.doc.name();
        let name = if name.to_ascii_lowercase().ends_with(".rbs") {
            name
        } else {
            format!("{name}.rbs")
        };
        crate::web::pick_save(crate::web::SaveFor::Song, &name);
    }

    /// File > Export Standard .rbs on the web: the browser's save picker for
    /// `SONG.rbs`, else a download (`web_export_standard_rbs_to` once the
    /// browser answers).
    #[cfg(target_arch = "wasm32")]
    fn web_export_standard_rbs(&mut self) {
        let name = self.doc.name();
        let stem = Path::new(&name)
            .file_stem()
            .map_or_else(|| "Untitled".into(), |s| s.to_string_lossy().into_owned());
        crate::web::pick_save(crate::web::SaveFor::StandardRbs, &format!("{stem}.rbs"));
    }

    /// Exports the song as a standard `.rbs` to `target` (the browser's answer
    /// to Export Standard .rbs).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_export_standard_rbs_to(&mut self, target: crate::web::SaveTarget) {
        let bytes = match self.song_for_standard_rbs().and_then(|song| {
            song.write()
                .map_err(|e| format!("não consegui escrever a música: {e}"))
        }) {
            Ok(bytes) => bytes,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        crate::web::write_target(crate::web::SaveFor::StandardRbs, &target, bytes);
    }

    /// File > Converter para MIDI... (a plugin's editor only, suite plan §6.1): the whole
    /// song as a type-1 MIDI file, through the plugin's converter and the native save dialog.
    /// The plugin never runs on the web, so there is no web branch.
    fn convert_full_midi(&mut self) {
        let Some(e) = self.embed() else {
            return;
        };
        let bytes = match e.convert_full_song() {
            Ok(bytes) => bytes,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        // the in-app browser, not a native dialog: a native save dialog from the
        // plugin window leaves the editor black on macOS (its modal run loop
        // stops the redraws), while the browser is part of the egui frame, so the
        // editor keeps drawing while it is open (docs/plugin.md: no native dialog
        // is opened from the plugin window)
        self.midi_export = Some(bytes);
        self.open_browser(Mode::ExportMidi);
        let name = export_default_name(&self.doc.name(), "mid");
        self.set_browser_name(&name);
    }

    /// Writes the converted MIDI bytes (the browser's answer to Export MIDI) to
    /// `path`: the plugin's "Converter para MIDI" (suite plan §6.1).
    pub fn export_midi_to(&mut self, path: &Path) {
        let Some(bytes) = self.midi_export.take() else {
            self.fail("Nenhuma conversão MIDI está pendente.");
            return;
        };
        // the plugin never runs on the web: the file is written directly
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (path, bytes);
            self.fail("A exportação MIDI não está disponível na web.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        match std::fs::write(path, &bytes) {
            Ok(()) => {
                self.status = Some(format!("Converted to MIDI: {}", path.display()));
            }
            Err(e) => self.fail(format!("não consegui escrever {}: {e}", path.display())),
        }
    }

    /// File > Export on the web: the browser's save picker for `SONG.flac`, else a download
    /// (`web_export_to` once the browser answers).
    #[cfg(target_arch = "wasm32")]
    fn web_export(&mut self) {
        if self.export.is_some() {
            self.fail("Uma exportação ainda está em andamento.");
            return;
        }
        let name = self.doc.name();
        let stem = Path::new(&name)
            .file_stem()
            .map_or_else(|| "Untitled".into(), |s| s.to_string_lossy().into_owned());
        crate::web::pick_save(crate::web::SaveFor::Export, &format!("{stem}.flac"));
    }

    /// Saves the song to `target` (the browser's answer to Save As): its memory path becomes
    /// the song's path, so Save writes there again.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_save_to(&mut self, target: crate::web::SaveTarget) {
        let path = Path::new(crate::web::SONGS_DIR).join(target.file_name());
        self.web_target = Some(crate::document::SaveSlot {
            serial: self.doc_serial,
            path: path.clone(),
            target,
        });
        self.save_to(&path);
    }

    /// Exports the loop to `target` (the browser's answer to Export).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_export_to(&mut self, target: crate::web::SaveTarget) {
        let path = Path::new(crate::web::SONGS_DIR).join(target.file_name());
        self.action(|s| s.export_to_inner(&path, target, None));
    }

    /// The browser's save picker was closed without a choice.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_save_cancelled(&mut self, what: crate::web::SaveFor) {
        if what == crate::web::SaveFor::Song {
            self.after_save = None;
        }
    }

    /// The browser has written (or failed to write) the file `name` of a save or an export;
    /// `how` is what the status line adds: empty for a write to the file the picker chose,
    /// else the download's note, and the status then names it a download, not a save.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn web_written(
        &mut self,
        what: crate::web::SaveFor,
        name: &str,
        how: &str,
        result: Result<(), String>,
    ) {
        // a download has no file the picker chose: `how` is empty only for a write to one
        let downloaded = !how.is_empty();
        match (what, result) {
            (crate::web::SaveFor::Song, Ok(())) => {
                let verb = if downloaded { "Downloaded" } else { "Saved" };
                self.status = Some(format!("{verb} {name}{how}"));
                if let Some(t) = self.after_save.take() {
                    self.proceed(t);
                }
            }
            (crate::web::SaveFor::Song, Err(e)) => {
                self.status = None;
                self.doc.modified = true;
                self.after_save = None;
                self.fail(format!("{name}: não consegui salvar: {e}"));
            }
            (crate::web::SaveFor::Export, Ok(())) => {
                let verb = if downloaded { "Downloaded" } else { "Exported" };
                self.status = Some(format!("{verb} {name}{how}"));
            }
            (crate::web::SaveFor::Export, Err(e)) => {
                self.status = None;
                self.fail(format!("{name}: não consegui exportar: {e}"));
            }
            (crate::web::SaveFor::StandardRbs, Ok(())) => {
                let verb = if downloaded { "Downloaded" } else { "Exported" };
                self.status = Some(format!("{verb} {name}{how}"));
            }
            (crate::web::SaveFor::StandardRbs, Err(e)) => {
                self.status = None;
                self.fail(format!("{name}: não consegui exportar: {e}"));
            }
        }
    }

    /// Takes the result of a running export.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_export(&mut self, ctx: &Context) {
        let Some(job) = &self.export else {
            return;
        };
        match job.rx.try_recv() {
            Ok(Ok(())) => {
                self.status = Some(format!("Exported {}", job.path.display()));
                self.export = None;
            }
            Ok(Err(e)) => {
                self.status = None;
                self.fail(format!("A exportação falhou: {e}"));
                self.export = None;
            }
            Err(TryRecvError::Empty) => {
                // the step and its percentage, as the web shows (Elton, 19/12); the
                // status floats over the skin and never moves it
                let name = job
                    .path
                    .file_name()
                    .map_or_else(|| "export".into(), |n| n.to_string_lossy().into_owned());
                self.status = Some(export_status(&name, job.progress.load(Ordering::Relaxed)));
                ctx.request_repaint_after(std::time::Duration::from_millis(50))
            }
            Err(TryRecvError::Disconnected) => {
                self.status = None;
                self.fail("A exportação parou inesperadamente.");
                self.export = None;
            }
        }
    }

    /// Whether an export is running.
    pub fn exporting(&self) -> bool {
        self.export.is_some()
    }

    // ---- the mod ------------------------------------------------------------------------

    /// Changes the song's kit (`sub_426FB3`): the same kit again does nothing; otherwise the
    /// song is marked modified, its mod name becomes the kit's, and the player takes the kit's
    /// samples. A failure (a mod that is not recrypted) is shown and changes nothing.
    pub fn use_kit(&mut self, kit: Kit) {
        self.action(|s| s.use_kit_inner(kit));
    }

    fn use_kit_inner(&mut self, kit: Kit) {
        let name = match &kit {
            Kit::Standard => STANDARD.to_string(),
            Kit::Mod(p) => match session::mod_info(p) {
                Ok(info) => info.name,
                Err(e) => {
                    self.fail(e);
                    return;
                }
            },
        };
        // mesmo mod de novo: nada a fazer, salvo pack tocando/em voo
        // por cima dele — aí a escolha explícita reaplica o mod e
        // cancela o pack (revisor, 21/12)
        let pack_over_mod = self.drum_pack_current.iter().any(|p| p.is_some());
        #[cfg(target_arch = "wasm32")]
        let pack_over_mod = pack_over_mod || self.drum_pack_pending.is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let pack_over_mod = pack_over_mod || self.drum_kit_apply.is_some();
        if kit == self.doc.kit && name == self.doc.mod_name && !pack_over_mod {
            self.whole_mod_explicit = Some(self.doc_serial);
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.is_plugin()
            && self.apply_drum_kits_async(
                [kit.clone(), kit.clone()],
                [name.clone(), name.clone()],
                None,
                Some(name.clone()),
            )
        {
            self.whole_mod_explicit = Some(self.doc_serial);
            return;
        }
        let samples = match self.kit_samples(&kit) {
            // mod inteiro também carrega tratado por voz (15/12)
            Ok(s) => s.map(|s| {
                let s = Self::treated_if_mod(&kit, &s, &name, 0);
                Self::treated_if_mod(&kit, &s, &name, 1)
            }),
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        // a plugin's editor: the plugin takes the mod into its state (task-201)
        if let Err(e) = self.embed_mod(&kit) {
            self.fail(e);
            return;
        }
        let Some(link) = &mut self.link else {
            self.fail("Não há player para trocar o mod.");
            return;
        };
        if let Some(samples) = samples {
            link.set_mod(samples, &mut self.panel);
            // `sub_426C67` after the change (0x427030): orb has one song, the only user of
            // its mod; a kit that did not change plays nothing (task-099)
            if kit != self.doc.kit {
                self.mod_opened();
            }
        }
        // the save writes the mod's INFO URLs with its name (`sub_4270F7`, docs/rbm.md 14.1)
        let (ftp, web) = match &kit {
            Kit::Mod(p) => session::mod_info(p)
                .map(|i| (i.ftp, i.web))
                .unwrap_or_default(),
            Kit::Standard => Default::default(),
        };
        let treated = [
            crate::drum_kit_mastering::has_machine(&name, 0),
            crate::drum_kit_mastering::has_machine(&name, 1),
        ];
        // mod inteiro explícito vence pack web em voo: cancela o
        // pending para o pouso não sobrescrever a escolha
        self.drum_kit_apply_token += 1;
        #[cfg(target_arch = "wasm32")]
        {
            self.drum_pack_pending = None;
        }
        self.drum_pack_current = [None, None];
        self.whole_mod_explicit = Some(self.doc_serial);
        self.set_song_mod(kit, name.clone(), ftp, web);
        if name != STANDARD {
            let word = |t: bool| if t { "masterizado por voz" } else { "cru" };
            self.status = Some(format!(
                "Kit {name} {} na 808 e {} na 909",
                word(treated[0]),
                word(treated[1])
            ));
        }
    }

    /// Records the song's mod: the kit, the INFO name and the two URLs a save writes. The song
    /// is marked modified when what a save writes changes: the name or an URL. Another file of
    /// the same name and URLs (a variant of the Mods menu, task-151) leaves the song as it is;
    /// one with other URLs (dejenerate.rbm and dejenerate(b3).rbm) changes the save.
    pub fn set_song_mod(&mut self, kit: Kit, name: String, ftp: String, web: String) {
        let glob = &mut self.doc.source.glob;
        let changed = self.doc.mod_name != name || glob.mod_ftp != ftp || glob.mod_www != web;
        glob.mod_ftp = ftp;
        glob.mod_www = web.clone();
        if let Some(f) = &mut self.doc.facts_1x {
            f.mod_ftp = self.doc.source.glob.mod_ftp.clone();
            f.mod_www = web;
        }
        self.doc.kits = [kit.clone(), kit.clone()];
        self.doc.kit_names = [name.clone(), name.clone()];
        self.panel.drum_kit = [name.clone(), name.clone()];
        self.doc.kit = kit;
        if changed {
            self.doc.modified = true;
        }
        self.doc.mod_name = name;
    }

    /// A kit bar choice for one fixed machine (Elton, 14/12): that
    /// machine takes the chosen mod's half, the other machine keeps
    /// its kit, and patterns/mix/effects are untouched — only the
    /// sample set sent to the player changes. A mod not installed
    /// downloads in the background (the built-in kit plays that
    /// machine meanwhile, with the status line saying so; the frame
    /// applies it when it lands, `adopt_mod_download`). The choice
    /// persists in the song's `RKIT` chunk; the GLOB name references
    /// the 808's mod (else the 909's) so stock ReBirth opens the song
    /// on a named mod.
    pub fn apply_drum_kit(&mut self, machine: usize, name: &str) {
        self.action(|s| s.apply_drum_kit_inner(machine, name));
    }

    fn apply_drum_kit_inner(&mut self, machine: usize, name: &str) {
        self.whole_mod_explicit = None;
        // web: pack publicado vence sempre (prioridade do kit
        // baixado, Elton 20/12), mesmo com o mod já lido na memória;
        // o mod resolvido fica só como fallback se o pack falhar
        #[cfg(target_arch = "wasm32")]
        if name != STANDARD && crate::drum_kit_mastering::has_pack(name) {
            let mut kits = self.doc.kits.clone();
            kits[machine] = self.kit_for(name);
            let mut names = self.doc.kit_names.clone();
            names[machine] = name.to_string();
            self.apply_drum_kits_maybe_async(kits, names, Some(machine));
            return;
        }
        // the web page: a collection mod is a lazy file, read first
        #[cfg(target_arch = "wasm32")]
        if name != STANDARD
            && let Some(path) = crate::web::collection_mod_path(name)
                .or_else(|| self.resolve_mod_file(name).ok().flatten())
            && orb_cli::fs::is_lazy(&path)
        {
            self.panel.drum_kit[machine] = name.to_string();
            self.doc.kit_names[machine] = name.to_string();
            // lazy choice vs pack in flight (reviewer, 19/12): same
            // machine supersedes the pack; the other machine merges
            // into the pending snapshot so its landing keeps this
            // choice instead of overwriting it
            if let Some(pending) = &mut self.drum_pack_pending {
                pending.names[machine] = name.to_string();
                pending.kits[machine] = Kit::Standard;
                pending.want[machine] = false;
            }
            self.web_load_then(path, crate::web::Picked::DrumKit(machine, name.to_string()));
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut kits = self.doc.kits.clone();
            kits[machine] = Kit::Standard;
            let mut names = self.doc.kit_names.clone();
            names[machine] = name.to_string();
            if self.apply_drum_kits_async(kits, names, Some(machine), None) {
                return;
            }
        }
        let kit = self.kit_for(name);
        let mut kits = self.doc.kits.clone();
        kits[machine] = kit;
        let mut names = self.doc.kit_names.clone();
        names[machine] = name.to_string();
        self.apply_drum_kits(kits, names, Some(machine));
    }

    /// Both machines' kits at once (a bar choice, a download landing,
    /// a song load in the plugin): composed samples to the player,
    /// the document and the panel in step, modified when the
    /// assignment changed. `changed` is the machine the user chose,
    /// for the status line.
    pub(crate) fn apply_drum_kits(
        &mut self,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
    ) {
        // escolha síncrona posterior vence um pack web ainda em voo:
        // sem invalidar, o pack antigo pousava por cima dela
        // (revisor, 19/12)
        #[cfg(target_arch = "wasm32")]
        {
            // a sync choice on the machine the pack is NOT for merges
            // into the pending snapshot; cancelling it lost that
            // machine's pack (reviewer, 19/12)
            if let Some(machine) = changed
                && self.drum_pack_pending.is_some()
            {
                if let Some(pending) = &mut self.drum_pack_pending {
                    pending.kits[machine] = kits[machine].clone();
                    pending.names[machine] = names[machine].clone();
                    pending.want[machine] = false;
                }
            } else {
                self.drum_kit_apply_token += 1;
                self.drum_pack_pending = None;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.drum_kit_apply_token += 1;
        }
        let samples = match self.composed_samples(&kits, &names) {
            Ok(s) => s,
            Err(e) => {
                self.fail(e);
                self.panel.drum_kit = self.doc.kit_names.clone();
                return;
            }
        };
        self.apply_drum_kits_with_samples(kits, names, changed, samples);
    }

    fn apply_drum_kits_with_samples(
        &mut self,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
        samples: Option<Arc<SampleSet>>,
    ) {
        self.apply_drum_kits_with_pack(kits, names, changed, samples, [None, None]);
    }

    fn apply_drum_kits_with_pack(
        &mut self,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
        samples: Option<Arc<SampleSet>>,
        pack: [Option<crate::drum_kit_pack::PackAssignment>; 2],
    ) {
        // preserve a pack still playing on a machine this assignment
        // did not change; clearing both made the next sync change
        // compose that machine as silent Standard (reviewer, 19/12)
        let mut pack = pack;
        for machine in 0..2 {
            if pack[machine].is_none()
                && kits[machine] == Kit::Standard
                && self.drum_pack_current[machine]
                    .as_ref()
                    .is_some_and(|a| a.name == names[machine])
            {
                pack[machine] = self.drum_pack_current[machine].clone();
            }
        }
        self.drum_pack_current = pack.clone();
        if let Err(e) = self.embed_drum_kits_with_packs(&kits, &pack, &names) {
            self.fail(e);
            self.panel.drum_kit = self.doc.kit_names.clone();
            return;
        }
        if let Some(link) = &mut self.link
            && let Some(samples) = samples
        {
            link.set_mod(samples, &mut self.panel);
        }
        let assignment_changed = self.doc.kit_names != names;
        self.doc.kits = kits;
        self.doc.kit_names = names.clone();
        self.panel.drum_kit = names.clone();
        // the GLOB reference for stock ReBirth: the 808's mod when it
        // has one, else the 909's, else Standard
        let glob = if names[0] != STANDARD {
            0
        } else if names[1] != STANDARD {
            1
        } else {
            0
        };
        self.doc.mod_name = names[glob].clone();
        self.doc.kit = self.doc.kits[glob].clone();
        if assignment_changed {
            self.doc.modified = true;
        }
        // pack aplicado sem máquina "changed" (abertura de música):
        // o status sai do "Carregando kit…" e diz que o pack toca
        let changed = changed.or_else(|| pack.iter().position(|p| p.is_some()));
        if let Some(machine) = changed {
            let label = ["808", "909"][machine];
            // a named kit still downloading/absent: Standard plays
            // that machine meanwhile, and the status says so; a pack
            // kit keeps Kit::Standard but its samples play
            self.status = Some(if pack[machine].is_some() {
                format!(
                    "Kit {} (pack de samples, sem mod) masterizado por voz na {label}",
                    names[machine]
                )
            } else if names[machine] != STANDARD && self.doc.kits[machine] == Kit::Standard {
                format!(
                    "Kit {} na {label}: mod ausente, Standard tocando (baixando se der)",
                    names[machine]
                )
            } else if crate::drum_kit_mastering::has_machine(&names[machine], machine) {
                format!("Kit {} masterizado por voz na {label}", names[machine])
            } else if names[machine] != STANDARD {
                // sem tratamento no índice (ou índice ainda não
                // chegou): o kit cru toca e o status diz
                format!("Kit {} cru na {label}", names[machine])
            } else {
                format!("Kit {} na {label}", names[machine])
            });
        }
    }

    /// Native (standalone, Live PA, plugin editor, Android): the same
    /// assignment, resolved/composed/mastered off the UI thread, so
    /// choosing a mod kit never freezes the window (Elton, 15/12).
    /// The web keeps its lazy-fetch queue.
    pub(crate) fn apply_drum_kits_maybe_async(
        &mut self,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.apply_drum_kits_async(kits.clone(), names.clone(), changed, None) {
            return;
        }
        // web: kit nomeado sem mod local mas com pack publicado busca
        // o pack (Cache API primeiro, sample a sample); o resto da
        // atribuição compõe quando pousar (`drum_pack_poll`)
        #[cfg(target_arch = "wasm32")]
        {
            // prioridade do kit baixado também na web: pack mesmo
            // com mod atribuído; falhando, o mod fica (drum_pack_poll)
            let want: [bool; 2] = std::array::from_fn(|m| {
                names[m] != STANDARD
                    && crate::drum_kit_mastering::has_pack(&names[m])
                    && !crate::drum_kit_mastering::pack_settled_empty(&names[m], m)
            });
            if want.iter().any(|w| *w) {
                self.drum_kit_apply_token += 1;
                let token = self.drum_kit_apply_token;
                let builtin = self
                    .samples
                    .clone()
                    .unwrap_or_else(rbm::standard::builtin_samples);
                crate::drum_kit_pack::request_packs(token, names.clone(), want, builtin);
                self.drum_pack_pending = Some(DrumPackPending {
                    token,
                    doc_serial: self.doc_serial,
                    kits,
                    names: names.clone(),
                    changed,
                    want,
                });
                self.doc.kit_names = names.clone();
                self.panel.drum_kit = names;
                self.status = Some("Baixando o pack de samples do kit (sem mod)…".to_string());
                return;
            }
        }
        self.apply_drum_kits(kits, names, changed);
    }

    /// Web: o pack pousou — compõe as duas máquinas (pack tratado por
    /// voz, a outra como estava) e aplica; pack que falhou cai para
    /// o caminho antigo com aviso, a música nunca morre pelo kit.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn drum_pack_poll(&mut self) {
        let Some(pending) = &self.drum_pack_pending else {
            return;
        };
        let Some(results) = crate::drum_kit_pack::poll_packs(pending.token) else {
            return;
        };
        let pending = self.drum_pack_pending.take().unwrap();
        if pending.token != self.drum_kit_apply_token || pending.doc_serial != self.doc_serial {
            return;
        }
        let mut pack: [Option<crate::drum_kit_pack::PackKit>; 2] = [None, None];
        let mut failed: Vec<String> = Vec::new();
        let mut failed_machines: Vec<usize> = Vec::new();
        for (m, r) in results.into_iter().enumerate() {
            if !pending.want[m] {
                continue;
            }
            match r {
                Some(Ok(p)) => pack[m] = Some(p),
                Some(Err(e)) => {
                    failed.push(e);
                    failed_machines.push(m);
                }
                None => {}
            }
        }
        // compõe: metade do pack tratada, metade do kit como no
        // caminho síncrono
        let half = |app: &Self, m: usize| -> Result<Option<Arc<SampleSet>>, String> {
            if let Some(p) = &pack[m] {
                return Ok(Some(crate::drum_kit_mastering::treated(
                    &p.samples,
                    &pending.names[m],
                    m,
                )));
            }
            Ok(app
                .kit_samples(&pending.kits[m])?
                .map(|s| Self::treated_if_mod(&pending.kits[m], &s, &pending.names[m], m)))
        };
        let samples = match (half(self, 0), half(self, 1)) {
            (Ok(Some(a)), Ok(Some(b))) => Some(Arc::new(SampleSet::composed(&a, &b))),
            (Ok(a), Ok(b)) => a.or(b),
            (Err(e), _) | (_, Err(e)) => {
                self.fail(e);
                return;
            }
        };
        let assignment: [Option<crate::drum_kit_pack::PackAssignment>; 2] =
            std::array::from_fn(|m| {
                pack[m]
                    .as_ref()
                    .map(|p| crate::drum_kit_pack::PackAssignment {
                        name: pending.names[m].clone(),
                        slots: p.slots.clone(),
                    })
            });
        // pack pousado normaliza a máquina para Kit::Standard (como
        // o nativo): composed_samples/export compõem do pack que
        // toca, não do mod fallback; pack falho mantém o fallback
        let mut kits = pending.kits;
        for m in 0..2 {
            if pack[m].is_some() {
                kits[m] = Kit::Standard;
            }
        }
        self.apply_drum_kits_with_pack(kits, pending.names, pending.changed, samples, assignment);
        // pack falhou na web: cai para o caminho antigo, o .rbm lazy
        // da coleção (revisor, 19/12) — Standard só se nem ele houver
        // mod já atribuído tocando é o fallback: pack falho não
        // vira Standard nem banner de kit embutido
        let mut fell_back = failed_machines
            .iter()
            .any(|&m| matches!(self.doc.kits[m], Kit::Mod(_)));
        // mesmo kit nas duas máquinas: um download só do .rbm; a
        // outra máquina encadeia em `web_picked` quando ele pousar
        // (dois `web_load_then` do mesmo arquivo se cancelavam)
        let mut fallback_names: Vec<String> = Vec::new();
        let mut downloading = false;
        for m in failed_machines {
            // mod fallback já tocando: não baixa a variante lazy da
            // coleção por cima dela
            if matches!(self.doc.kits[m], Kit::Mod(_)) {
                continue;
            }
            if fallback_names.contains(&self.doc.kit_names[m]) {
                continue;
            }
            fallback_names.push(self.doc.kit_names[m].clone());
            let name = self.doc.kit_names[m].clone();
            if let Some(path) = crate::web::collection_mod_path(&name)
                .or_else(|| self.resolve_mod_file(&name).ok().flatten())
                && orb_cli::fs::is_lazy(&path)
            {
                self.web_load_then(path, crate::web::Picked::DrumKit(m, name));
                fell_back = true;
                downloading = true;
            }
        }
        if let Some(e) = failed.into_iter().next() {
            if downloading {
                self.status = Some(format!("{e}; baixando o mod da coleção…"));
            } else if fell_back {
                self.status = Some(format!("{e}; o mod instalado toca nessa máquina."));
            } else {
                self.fail(format!("{e}; o kit embutido toca nessa máquina."));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_drum_kits_async(
        &mut self,
        kits: [Kit; 2],
        names: [String; 2],
        changed: Option<usize>,
        whole_mod: Option<String>,
    ) -> bool {
        self.drum_kit_apply_token += 1;
        let token = self.drum_kit_apply_token;
        let doc_serial = self.doc_serial;
        // every place `resolve_mod_file` looks, in its order: the
        // scanned list's files for the name, then the Mods folder
        // (settings, `ORB_MOD_DIR` or the implicit `Mods`), then the
        // download folder. The worker resolving a narrower set than
        // the catalog lists is how a listed kit never loaded on Mac.
        let candidates: [Vec<PathBuf>; 2] = std::array::from_fn(|m| match &self.mod_list {
            Some(Ok(list)) => list
                .iter()
                .find(|e| mods::names_match(&e.name, &names[m]))
                .map(|e| e.paths())
                .unwrap_or_default(),
            _ => Vec::new(),
        });
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(Some(dir)) = self.mod_opts().mod_dir() {
            dirs.push(dir);
        }
        if let Some(dir) = crate::mod_download::reborn_mods_dir()
            && !dirs.contains(&dir)
        {
            dirs.push(dir);
        }
        let preferred = [
            self.settings.preferred_mod(&names[0]).map(str::to_owned),
            self.settings.preferred_mod(&names[1]).map(str::to_owned),
        ];
        let builtin = self.samples.clone();
        // pack em todas as versões (Elton, 18/12): no plugin os
        // bytes crus entram no estado, como os do mod
        let allow_pack = true;
        let (tx, rx) = std::sync::mpsc::channel();
        let worker_names = names.clone();
        let started = std::thread::Builder::new()
            .name("drum-kit-apply".into())
            .spawn(move || {
                // prioridade do kit (Elton, 20/12): pack baixado/
                // cacheado primeiro, mod instalado só se o pack não
                // baixar, Standard por último. Escolha explícita de
                // mod inteiro (menu Mods) continua sendo o mod.
                if allow_pack && whole_mod.is_none() {
                    crate::drum_kit_mastering::wait_for_pack_index(&worker_names);
                }
                let builtin_set = builtin
                    .clone()
                    .unwrap_or_else(rbm::standard::builtin_samples);
                let mut resolved = [Kit::Standard, Kit::Standard];
                let pack: [Option<crate::drum_kit_pack::PackKit>; 2] = std::array::from_fn(|m| {
                    let fetched =
                        if allow_pack && whole_mod.is_none() && worker_names[m] != STANDARD {
                            crate::drum_kit_pack::fetch_pack(&worker_names[m], m, &builtin_set)
                        } else {
                            None
                        };
                    let (pack, kit) = kit_priority(fetched, || {
                        resolve_kit_off_ui(
                            &kits[m],
                            &worker_names[m],
                            &candidates[m],
                            &dirs,
                            preferred[m].as_deref(),
                        )
                    });
                    resolved[m] = kit;
                    pack
                });
                let missing: Vec<usize> = (0..2)
                    .filter(|&m| {
                        worker_names[m] != STANDARD
                            && resolved[m] == Kit::Standard
                            && pack[m].is_none()
                            && !crate::drum_kit_mastering::pack_settled_empty(&worker_names[m], m)
                    })
                    .collect();
                let whole = whole_mod.map(|name| {
                    let (ftp, web) = match &resolved[0] {
                        Kit::Mod(path) => session::mod_info(path)
                            .map(|i| (i.ftp, i.web))
                            .unwrap_or_default(),
                        Kit::Standard => Default::default(),
                    };
                    (name, ftp, web)
                });
                let done = match composed_samples_off_ui(&resolved, &worker_names, &builtin, &pack)
                {
                    Ok(samples) => DrumKitApplyDone::Ready {
                        token,
                        doc_serial,
                        kits: resolved,
                        names: worker_names.clone(),
                        changed,
                        whole_mod: whole,
                        samples,
                        missing,
                        pack: std::array::from_fn(|m| {
                            pack[m]
                                .as_ref()
                                .map(|p| crate::drum_kit_pack::PackAssignment {
                                    name: worker_names[m].clone(),
                                    slots: p.slots.clone(),
                                })
                        }),
                    },
                    Err(error) => DrumKitApplyDone::Failed {
                        token,
                        doc_serial,
                        error,
                    },
                };
                let _ = tx.send(done);
            })
            .is_ok();
        if !started {
            return false;
        }
        let prev_names = self.doc.kit_names.clone();
        self.drum_kit_apply = Some(DrumKitApply {
            token,
            prev_names,
            names: names.clone(),
            rx,
        });
        // the choice is the document's at once (a save during the load
        // keeps it); only the samples wait for the worker
        if self.doc.kit_names != names {
            self.doc.modified = true;
        }
        self.doc.kit_names = names.clone();
        self.panel.drum_kit = names.clone();
        self.status = Some(match changed {
            Some(machine) => format!(
                "Carregando kit {} na {}…",
                names[machine],
                ["808", "909"][machine]
            ),
            None => format!("Carregando kit {}…", names[0]),
        });
        true
    }

    /// Whether a drum-kit load is still resolving off the UI thread.
    pub fn drum_kit_loading(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.drum_kit_apply.is_some();
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// Adopts a finished off-thread drum-kit load, if one landed:
    /// the frame's step, public so tests and API drivers can pump
    /// a kit choice to completion without a window.
    pub fn pump_drum_kit_apply(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.drum_kit_apply_frame();
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn drum_kit_apply_frame(&mut self) {
        let Some(pending) = &self.drum_kit_apply else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(done) => {
                let pending = self.drum_kit_apply.take().unwrap();
                match done {
                    DrumKitApplyDone::Ready {
                        token,
                        doc_serial,
                        kits,
                        names,
                        changed,
                        whole_mod,
                        samples,
                        missing,
                        pack,
                    } => {
                        if token != pending.token
                            || token != self.drum_kit_apply_token
                            || doc_serial != self.doc_serial
                        {
                            return;
                        }
                        if let Some((name, ftp, web)) = whole_mod {
                            let kit_changed = self.doc.kit != kits[0];
                            if let Some(link) = &mut self.link
                                && let Some(samples) = samples
                            {
                                link.set_mod(samples, &mut self.panel);
                            }
                            if kit_changed && missing.is_empty() {
                                self.mod_opened();
                            }
                            self.set_song_mod(kits[0].clone(), name.clone(), ftp, web);
                            if name != STANDARD {
                                let word = |t: bool| {
                                    if t { "masterizado por voz" } else { "cru" }
                                };
                                self.status = Some(format!(
                                    "Kit {name} {} na 808 e {} na 909",
                                    word(crate::drum_kit_mastering::has_machine(&name, 0)),
                                    word(crate::drum_kit_mastering::has_machine(&name, 1))
                                ));
                            }
                        } else {
                            self.apply_drum_kits_with_pack(
                                kits,
                                names.clone(),
                                changed,
                                samples,
                                pack,
                            );
                        }
                        for machine in missing {
                            let name = names[machine].clone();
                            if self.download_mod(&name) {
                                self.status = Some(format!(
                                    "Baixando kit {name} para a {}…",
                                    ["808", "909"][machine]
                                ));
                            } else if crate::drum_kit_mastering::has_pack(&name) {
                                // the kit is in the index and its pack
                                // is the resolution: a pack that did
                                // not land is a status, never the
                                // not-in-the-collection banner (E-KIT-11)
                                self.status = Some(format!(
                                    "Kit {name} (pack de samples): o pack não baixou agora; \
                                     o kit embutido toca nessa máquina."
                                ));
                            } else {
                                self.fail(format!(
                                    "O mod \"{name}\" não foi achado nem está na coleção;                                      o kit embutido toca nessa máquina."
                                ));
                            }
                        }
                    }
                    DrumKitApplyDone::Failed {
                        token,
                        doc_serial,
                        error,
                    } => {
                        if token == pending.token
                            && token == self.drum_kit_apply_token
                            && doc_serial == self.doc_serial
                        {
                            self.doc.kit_names = pending.prev_names.clone();
                            self.panel.drum_kit = pending.prev_names;
                            self.fail(error);
                        }
                    }
                }
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                if let Some(pending) = self.drum_kit_apply.take()
                    && pending.token == self.drum_kit_apply_token
                {
                    self.doc.kit_names = pending.prev_names.clone();
                    self.panel.drum_kit = pending.prev_names;
                }
                self.fail("O carregamento do kit parou inesperadamente.");
            }
        }
    }

    /// The sample set of a per-machine assignment: each machine's
    /// half of its kit, composed. One kit on both machines is that
    /// kit whole.
    pub(crate) fn composed_samples(
        &self,
        kits: &[Kit; 2],
        names: &[String; 2],
    ) -> Result<Option<Arc<SampleSet>>, String> {
        // kit tratado por voz (Elton, 15/12): cada máquina carrega a
        // metade masterizada do seu mod; original intacto, 303 fora
        let treat = |samples: Option<Arc<SampleSet>>, machine: usize| {
            samples.map(|s| Self::treated_if_mod(&kits[machine], &s, &names[machine], machine))
        };
        // máquina tocando kit de pack: compõe dos slots aplicados
        // (export web e síncrono renderizam o que toca)
        let pack_half = |machine: usize| -> Option<Arc<SampleSet>> {
            if kits[machine] != Kit::Standard {
                return None;
            }
            let assignment = self.drum_pack_current[machine].as_ref()?;
            if assignment.name != names[machine] {
                return None;
            }
            let builtin = self
                .samples
                .clone()
                .unwrap_or_else(rbm::standard::builtin_samples);
            crate::drum_kit_pack::assignment_samples(assignment, machine, &builtin)
                .map(|s| crate::drum_kit_mastering::treated(&s, &names[machine], machine))
        };
        if pack_half(0).is_some() || pack_half(1).is_some() {
            let half = |machine: usize| -> Result<Option<Arc<SampleSet>>, String> {
                if let Some(p) = pack_half(machine) {
                    return Ok(Some(p));
                }
                Ok(treat(self.kit_samples(&kits[machine])?, machine))
            };
            return match (half(0)?, half(1)?) {
                (Some(a), Some(b)) => Ok(Some(Arc::new(SampleSet::composed(&a, &b)))),
                (a, b) => Ok(a.or(b)),
            };
        }
        if kits[0] == kits[1] {
            let whole = self.kit_samples(&kits[0])?;
            return Ok(treat(treat(whole, 0), 1));
        }
        let a = treat(self.kit_samples(&kits[0])?, 0);
        let b = treat(self.kit_samples(&kits[1])?, 1);
        match (a, b) {
            (Some(a), Some(b)) => Ok(Some(Arc::new(SampleSet::composed(&a, &b)))),
            (a, b) => Ok(a.or(b)),
        }
    }

    // ---- commands -----------------------------------------------------------------------

    /// Live PA > Abrir Live PA: internal, in this same window/process on
    /// desktop, Android and web. The host switches to Live PA; no sibling
    /// binary, no /system/bin lookup, no other page (Elton, 16/12).
    fn open_live_pa(&mut self) {
        // Out of the Android APK (Elton, 16/12/2026 15:37), menu or not.
        if cfg!(target_os = "android") {
            return;
        }
        self.live_pa_requested = true;
    }

    /// Runs a menu command.
    pub fn command(&mut self, cmd: Cmd) {
        // a mod of the web's picked folder is read from the computer first (task-172)
        #[cfg(target_arch = "wasm32")]
        if let Cmd::UseKit(Kit::Mod(p)) | Cmd::ChooseVariant(p) = &cmd
            && orb_cli::fs::is_lazy(p)
        {
            let p = p.clone();
            self.web_load_then(p, crate::web::Picked::Command(cmd));
            return;
        }
        // a plugin's editor has no Save, Save As, Export or keyboard (task-201)
        if self.is_plugin()
            && matches!(
                cmd,
                Cmd::Save
                    | Cmd::SaveAs
                    | Cmd::Export
                    | Cmd::ExportStandardRbs
                    | Cmd::KeyHelp
                    | Cmd::AudioOutput
                    | Cmd::OpenLivePa
                    | Cmd::SetKeyMode(_)
            )
        {
            return;
        }
        match cmd {
            Cmd::New => self.new_song(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::Open => self.open_browser(Mode::OpenSong),
            // the page cannot list the computer's folders: File > Open... is the browser's
            // own file picker (`App::web_picked` opens what it gives; the user's decision of
            // 2026-11-27)
            #[cfg(target_arch = "wasm32")]
            Cmd::Open => crate::web::pick(crate::web::Pick::Song),
            Cmd::Save => self.save(),
            #[cfg(target_arch = "wasm32")]
            Cmd::SaveGithub => {
                if self.github_form.path.trim().is_empty() {
                    let name = self.doc.name();
                    let name = if name.to_lowercase().ends_with(".rbs") {
                        name
                    } else {
                        format!("{name}.rbs")
                    };
                    self.github_form.path = format!("songs/{name}");
                }
                self.github_open = true;
            }
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::SaveGithub => {}
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::SaveAs => {
                self.open_browser(Mode::SaveSong);
                let name = self.doc.name();
                let name = if name.to_ascii_lowercase().ends_with(".rbs") {
                    name
                } else {
                    format!("{name}.rbs")
                };
                self.set_browser_name(&name);
            }
            // the web has no in-app save dialog: the browser's own (`showSaveFilePicker`) or a
            // download (the user's decision of 2026-11-27)
            #[cfg(target_arch = "wasm32")]
            Cmd::SaveAs => self.web_save_as(),
            Cmd::Export => {
                if self.panel.transport.song_mode {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        self.open_browser(Mode::Export);
                        let name = export_default_name(&self.doc.name(), "wav");
                        self.set_browser_name(&name);
                    }
                    #[cfg(target_arch = "wasm32")]
                    self.web_export();
                } else {
                    self.fail(
                        "Exportar precisa do modo música: a exportação do original é desativada no modo \
                         pattern.",
                    );
                }
            }
            Cmd::ExportStandardRbs => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.open_browser(Mode::ExportStandardRbs);
                    let name = export_default_name(&self.doc.name(), "rbs");
                    self.set_browser_name(&name);
                }
                #[cfg(target_arch = "wasm32")]
                self.web_export_standard_rbs();
            }
            Cmd::ConvertFullMidi => self.convert_full_midi(),
            Cmd::ToggleMidiOut => {
                if let Some(e) = self.embed() {
                    let on = !e.midi_out();
                    e.set_midi_out(on);
                }
            }
            Cmd::Info => self.show_info(),
            Cmd::KeyHelp => self.show_key_help(),
            Cmd::Master => self.show_master(),
            Cmd::MasterRackPreset(i) => {
                if let Some(preset) = orb_engine::master_rack::factory_presets().get(i) {
                    let name = preset.name;
                    // o caráter não apaga o estilo nosso/online: ele
                    // fica (nome inclusive) e recebe o overlay glue+sat
                    let preserve_style = self.master_bus.preset
                        != orb_engine::mastering::MasterPreset::None
                        || !self.master_preset_name.is_empty();
                    (self.master_rack, self.master_bus) =
                        orb_engine::master_rack::apply_factory_preset(
                            self.master_rack,
                            self.master_bus,
                            i,
                            preserve_style,
                        );
                    self.doc.modified = true;
                    self.studio_start();
                    let pt =
                        crate::locale::device_language() == crate::locale::Language::Portuguese;
                    self.status = Some(if pt {
                        format!("Preset do Master aplicado: {name}")
                    } else {
                        format!("Master preset applied: {name}")
                    });
                }
            }
            Cmd::MasterGenrePreset(i) => {
                if let Some(preset) = orb_engine::mastering::MasterBusSettings::PRESETS.get(i) {
                    // o estilo novo entra e o caráter do rack reaplica
                    // por cima, sem perder o glue/sat do deenbee
                    self.master_bus = orb_engine::master_rack::reapply_character(
                        self.master_rack,
                        orb_engine::mastering::MasterBusSettings::preset(*preset),
                        *preset != orb_engine::mastering::MasterPreset::None,
                    );
                    self.master_preset_name.clear();
                    self.doc.modified = true;
                    self.studio_start();
                    let pt =
                        crate::locale::device_language() == crate::locale::Language::Portuguese;
                    self.status = Some(if pt {
                        format!("Preset nosso aplicado: {}", preset.name())
                    } else {
                        format!("Our preset applied: {}", preset.name())
                    });
                }
            }
            Cmd::OpenLivePa => self.open_live_pa(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::AudioOutput => self.show_audio(),
            #[cfg(target_arch = "wasm32")]
            Cmd::AudioOutput => {}
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ToggleMidiSync => {
                let mut m = self.settings.midi.clone();
                m.sync_to_clock = !m.sync_to_clock;
                self.set_midi_settings(m);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ToggleMidiRemote => {
                let mut m = self.settings.midi.clone();
                m.remote_control = !m.remote_control;
                self.set_midi_settings(m);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ToggleSendClock => {
                let mut m = self.settings.midi.clone();
                m.send_clock = !m.send_clock;
                self.set_midi_settings(m);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::MidiSettings => self.show_midi(),
            #[cfg(target_arch = "wasm32")]
            Cmd::MidiSettings => {}
            #[cfg(target_arch = "wasm32")]
            Cmd::ToggleMidiSync | Cmd::ToggleMidiRemote | Cmd::ToggleSendClock => {}
            Cmd::PluginUsage => {
                if self.is_plugin() {
                    self.show_plugin_usage();
                }
            }
            Cmd::OutputRouting => self.show_routing(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::Controller => self.show_controller(),
            #[cfg(target_arch = "wasm32")]
            Cmd::Controller => {}
            Cmd::LiveMidi(settings) => {
                if let Some(e) = self.embed() {
                    e.set_live_midi(settings);
                }
            }
            Cmd::LearnClearAll => {
                if let Some(e) = self.embed() {
                    e.learn_clear_all();
                }
            }
            Cmd::LearnDisarm => {
                if let Some(e) = self.embed() {
                    e.learn_disarm();
                }
            }
            Cmd::About => self.show_about(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ChooseModFile => self.open_browser(Mode::ChooseMod),
            #[cfg(target_arch = "wasm32")]
            Cmd::ChooseModFile => crate::web::pick(crate::web::Pick::Mod),
            #[cfg(target_arch = "wasm32")]
            Cmd::ChooseModsFolder => crate::web::pick(crate::web::Pick::ModsFolder),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ChooseModsFolder | Cmd::UseCollection => {}
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::OpenCollection => self.open_collection(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::OpenRandom => {
                self.open_random();
            }
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::ToggleRadio => self.toggle_radio(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::NextRadio => self.radio_next(),
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::RadioStyle(style) => self.set_radio_style(style),
            #[cfg(target_arch = "wasm32")]
            Cmd::OpenCollection => self.web_open_collection(),
            #[cfg(target_arch = "wasm32")]
            Cmd::OpenRandom => {
                self.web_open_random();
            }
            #[cfg(target_arch = "wasm32")]
            Cmd::ToggleRadio => self.web_toggle_radio(),
            #[cfg(target_arch = "wasm32")]
            Cmd::NextRadio => self.web_radio_next(),
            #[cfg(target_arch = "wasm32")]
            Cmd::RadioStyle(style) => self.set_radio_style(style),
            #[cfg(target_arch = "wasm32")]
            Cmd::UseCollection => {
                if self.uses_collection() {
                    crate::web::pick(crate::web::Pick::ModsFolder);
                } else {
                    self.web_use_collection();
                }
            }
            Cmd::UseKit(kit) => self.use_kit(kit),
            Cmd::ChooseVariant(p) => self.choose_variant(p),
            Cmd::DemoSong => self.demo_song(),
            Cmd::RefreshMods => self.refresh_mods_reported(),
            Cmd::DownloadSongsByStyle => {
                #[cfg(not(target_arch = "wasm32"))]
                self.open_song_download_dialog();
            }
            Cmd::DownloadModsByStyle => {
                // the menu item is standalone only; on the web the command is
                // never made, and here it does nothing
                #[cfg(not(target_arch = "wasm32"))]
                self.open_style_download_dialog();
            }
            Cmd::ModInfo => self.show_mod_info(),
            Cmd::SetTheme(t) => self.set_theme(t),
            Cmd::SetDesk(d) => {
                self.settings.set_desk(d);
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
            }
            Cmd::SetGrain(g) => {
                self.settings.set_grain(g);
                self.apply_theme();
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
            }
            Cmd::SetGrainHue(h) => {
                self.settings.set_grain_hue(h);
                self.apply_theme();
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
            }
            Cmd::SetWood(w) => {
                self.settings.set_wood(w);
                self.apply_theme();
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
            }
            Cmd::ToggleVintage => {
                let on = !self.panel.vintage;
                self.panel.set_vintage(on);
            }
            Cmd::ToggleDw303 => {
                let on = !self.panel.dw303;
                self.panel.set_dw303(on);
            }
            Cmd::ToggleDwSub303 => {
                let on = !self.panel.dw_sub303;
                self.panel.set_dw_sub303(on);
            }
            Cmd::ToggleStartupSound => {
                let on = !self.settings.startup_sound;
                self.settings.set_startup_sound(on);
                if let Err(e) = self.settings.save() {
                    self.fail(e);
                }
            }
            Cmd::SetKeyMode(m) => self.key_mode = m,
            Cmd::SetPluginMode(m) => {
                if let Some(e) = self.embed() {
                    e.set_mode(m);
                }
            }
            Cmd::Undo => self.undo(),
            Cmd::PatternEditor(k) => self.open_pattern_editor(k),
            Cmd::DrumEditor(m) => self.open_drum_editor(m),
            Cmd::CutPattern => self.copy_pattern(true),
            Cmd::CopyPattern => self.copy_pattern(false),
            Cmd::PastePattern => self.paste_pattern(),
            Cmd::DuplicatePattern => self.duplicate_pattern(),
            Cmd::ClearPattern => self.clear_pattern(),
            Cmd::InitLoop => self.init_from_pattern(false),
            Cmd::InitSong => {
                if self.can_init() {
                    self.confirm_init = true;
                }
            }
            #[cfg(feature = "rack-modular")]
            Cmd::DuplicateModule(id) => {
                self.duplicate_module(id);
            }
            #[cfg(feature = "rack-modular")]
            Cmd::RemoveModule(id) => {
                self.remove_module(id);
            }
            #[cfg(feature = "rack-modular")]
            Cmd::LoadKitForModule(id) => {
                self.load_kit_for_module(id);
            }
            #[cfg(feature = "rack-modular")]
            Cmd::ToggleCollapse(owner) => {
                self.toggle_collapse(owner);
            }
            #[cfg(feature = "rack-modular")]
            Cmd::ToggleDedicatedFx(owner) => {
                self.toggle_dedicated_fx(owner);
            }
        }
    }

    // ---- patterns -----------------------------------------------------------------------

    /// The pattern the Edit menu's pattern commands act on (task-290), after the panel's
    /// pending events were noted and sent: the selected pattern of the focused pattern
    /// editor's row ([`App::focused_editor`]; the editor shows it), else of the panel's focused
    /// row; `None` without a link (the demo panel).
    pub fn pattern_target(&mut self) -> Option<(usize, u8)> {
        self.link.as_ref()?;
        self.note_edits();
        self.link.as_mut()?.forward(&mut self.panel);
        let r = self.focused_editor().unwrap_or(self.panel.focus);
        Some((r, self.panel.rows[r].pattern))
    }

    /// The row of the pattern editor that has the focus, when its window is open: 0 and 1 the
    /// 303-1's and the 303-2's, 2 the 808's, 3 the 909's. An editor takes the focus when it
    /// opens (the Edit menu, Ctrl/Cmd+E) and when a primary press goes down on its window; it
    /// loses it when a primary press goes down on the panel or its window closes (task-290).
    pub fn focused_editor(&self) -> Option<usize> {
        use crate::drum_editor::Machine;
        let r = self.editor_focus?;
        let open = match Machine::of_row(r) {
            Some(m) => self.drum_editors[m.index()].open,
            None => self.editors[r.min(1)].open,
        };
        open.then_some(r)
    }

    /// The editor of row `r` closed: it no longer has the focus.
    pub(crate) fn editor_unfocus(&mut self, r: usize) {
        if self.editor_focus == Some(r) {
            self.editor_focus = None;
        }
    }

    /// Writes `bytes` into pattern `p` of row `r` ([`crate::link::Link::set_pattern`]) for the
    /// command `what`: when the pattern changes the song is modified and Undo puts its former
    /// bytes back. False when it held `bytes` already.
    pub(crate) fn write_pattern(
        &mut self,
        r: usize,
        p: u8,
        bytes: &[u8],
        what: &'static str,
    ) -> bool {
        let Some(link) = &mut self.link else {
            return false;
        };
        let before = link.pattern(r, p).to_vec();
        let changed = link.set_pattern(r, p, bytes, &mut self.panel);
        if changed {
            self.doc.modified = true;
            self.undo = Some(Undo {
                what,
                row: r,
                pattern: p,
                bytes: before,
                select: None,
                tracks: false,
            });
        }
        changed
    }

    /// The command Edit > Undo undoes ("Paste Pattern"); `None` when there is none.
    pub fn undo_name(&self) -> Option<&'static str> {
        self.undo.as_ref().map(|u| u.what)
    }

    /// Edit > Undo, one level: the pattern the last Cut, Paste or Duplicate Pattern wrote gets
    /// its former bytes back, and after a Duplicate the pattern it came from is selected again
    /// (unless a pattern was selected since). The selection goes first: a pattern the row does
    /// not select then reaches the engine only once the engine no longer plays it
    /// ([`crate::link::Link::set_pattern_unplayed`]), so a playing row never plays the emptied
    /// copy for the rest of the bar. After Initialize Loop or Song (orb's addition, task-306)
    /// the engine swaps the track lists it kept back in ([`orb_player::Command::UndoInit`]).
    pub fn undo(&mut self) {
        // the panel's pending edits go first, and may forget the undo
        if self.pattern_target().is_none() {
            return;
        }
        let Some(u) = self.undo.take() else {
            return;
        };
        if u.tracks {
            // orb's own (task-306): the engine swaps the kept track lists back and applies them
            // at the position, as the command did
            if let Some(link) = &mut self.link {
                link.send([orb_player::Command::UndoInit]);
                self.doc.modified = true;
                self.status = Some(format!("{} undone", u.what));
            }
            return;
        }
        if let Some(p) = u.select {
            // a click's selection: an edit, recorded in song mode with record on
            self.select_pattern(u.row, p);
            self.note_edits();
        }
        let Some(link) = &mut self.link else {
            return;
        };
        let changed = if self.panel.rows[u.row].pattern == u.pattern {
            link.set_pattern(u.row, u.pattern, &u.bytes, &mut self.panel)
        } else {
            link.set_pattern_unplayed(u.row, u.pattern, &u.bytes, &mut self.panel)
        };
        self.doc.modified |= changed;
        self.status = Some(format!("{}: {} undone", ROW_NAMES[u.row], u.what));
    }

    /// Edit > Copy Pattern, and with `cut` Cut Pattern: the target pattern
    /// ([`App::pattern_target`]) goes to the system clipboard as JSON ([`crate::pattern_json`], at
    /// the end of the frame); Cut then empties its steps, the length and the shuffle flag stay.
    pub fn copy_pattern(&mut self, cut: bool) {
        if let Some((r, p)) = self.pattern_target() {
            self.copy_pattern_at(r, p, cut);
        }
    }

    /// [`App::copy_pattern`] of pattern `p` of row `r` (the 303 pattern editor's Copy, after
    /// the panel's events were sent).
    pub(crate) fn copy_pattern_at(&mut self, r: usize, p: u8, cut: bool) {
        let Some(link) = &self.link else {
            return;
        };
        let bytes = link.pattern(r, p).to_vec();
        let (row, name) = (ROW_NAMES[r], pattern_name(p));
        let text = match crate::pattern_json::to_json(r, &bytes) {
            Ok(text) => text,
            Err(why) => {
                // a 303 tone no note name stands for (only a file can hold one)
                self.fail(format!("{row}: {name} não pode ser copiado: {why}"));
                return;
            }
        };
        // a memory clipboard has it at once; the system's gets it at the end of the frame
        self.clipboard.copied(&text);
        self.clip_text = Some(text);
        let empty = emptied_pattern(r, &bytes);
        if cut {
            self.write_pattern(r, p, &empty, "Cut Pattern");
            self.status = Some(format!("{row}: {name} cut"));
        } else {
            self.status = Some(format!("{row}: {name} copied"));
        }
    }

    /// Edit > Paste Pattern: the system clipboard's pattern (read directly,
    /// [`crate::clipboard::Clipboard::read`]) into the target pattern ([`App::pattern_target`]),
    /// when its row is of the pattern's device (a 303 pattern pastes into either 303).
    pub fn paste_pattern(&mut self) {
        if let Some((r, p)) = self.pattern_target() {
            self.paste_pattern_at(r, p);
        }
    }

    /// [`App::paste_pattern`] into pattern `p` of row `r` (the pattern editors' Paste, after
    /// the panel's events were sent).
    pub(crate) fn paste_pattern_at(&mut self, r: usize, p: u8) {
        match self.clipboard.read() {
            Some(text) => self.paste_text_at(r, p, &text),
            None => self.fail("A área de transferência não tem nenhum pattern"),
        }
    }

    /// `text`, the clipboard's text, into pattern `p` of row `r`: nothing is written, and the
    /// error banner says why, unless the text is a valid pattern of the row's device.
    pub(crate) fn paste_text_at(&mut self, r: usize, p: u8, text: &str) {
        use crate::pattern_json::{Refused, parse_for};
        let pattern = match parse_for(text, ROW_KINDS[r]) {
            Ok(pattern) => pattern,
            Err(Refused::NotPattern) => {
                self.fail("A área de transferência não tem nenhum pattern");
                return;
            }
            Err(Refused::Invalid(why)) => {
                self.fail(format!(
                    "O pattern da área de transferência não é válido: {why}"
                ));
                return;
            }
        };
        if pattern.device != ROW_KINDS[r] {
            self.fail(format!(
                "A área de transferência tem um pattern {}",
                pattern.device
            ));
            return;
        }
        let bytes = pattern.bytes;
        let (row, name) = (ROW_NAMES[r], pattern_name(p));
        self.status = Some(if self.write_pattern(r, p, &bytes, "Paste Pattern") {
            format!("{row}: pasted into {name}")
        } else {
            format!("{row}: {name} holds the pattern already")
        });
    }

    /// Edit > Duplicate Pattern: the target pattern ([`App::pattern_target`]) goes into its
    /// row's next empty pattern ([`next_empty_pattern`]), which is then selected as a click on
    /// its button selects it; a focused editor shows the copy too. The clipboard stays as it
    /// is.
    pub fn duplicate_pattern(&mut self) {
        let Some((r, p)) = self.pattern_target() else {
            return;
        };
        let Some(link) = &self.link else {
            return;
        };
        let row = ROW_NAMES[r];
        let Some(to) = next_empty_pattern(r, &link.patterns()[r], p) else {
            self.fail(format!("{row}: nenhum pattern vazio restante"));
            return;
        };
        let bytes = link.pattern(r, p).to_vec();
        let before = link.pattern(r, to).to_vec();
        // the pattern first, then the selection: the engine never plays `to` before it holds it
        self.write_pattern(r, to, &bytes, "Duplicate Pattern");
        self.select_pattern(r, to);
        // the selection goes now, so the next frame's selections are the user's (which make
        // Undo leave the selection alone)
        self.note_edits();
        if let Some(link) = &mut self.link {
            link.forward(&mut self.panel);
        }
        // Undo selects `p` again, also when `to` held the bytes already
        self.undo = Some(Undo {
            what: "Duplicate Pattern",
            row: r,
            pattern: to,
            bytes: before,
            select: Some(p),
            tracks: false,
        });
        let (from, to) = (pattern_name(p), pattern_name(to));
        self.status = Some(format!("{row}: {from} duplicated to {to}"));
    }

    /// Edit > Clear Pattern (no shortcut, task-290): the target pattern's steps are emptied as
    /// the editors' Clear empties them ([`emptied_pattern`]: the shuffle flag and the length
    /// stay), one write with Undo; the status line says "cleared" also when the pattern was
    /// empty already (then nothing is written and the Undo stays).
    pub fn clear_pattern(&mut self) {
        if let Some((r, p)) = self.pattern_target() {
            self.clear_pattern_at(r, p);
        }
    }

    /// [`App::clear_pattern`] of pattern `p` of row `r` (also the pattern editors' Clear, after
    /// the panel's events were sent).
    pub(crate) fn clear_pattern_at(&mut self, r: usize, p: u8) {
        let Some(link) = &self.link else {
            return;
        };
        let empty = emptied_pattern(r, link.pattern(r, p));
        // the status also when the pattern was empty already (the user's review, round 1)
        self.write_pattern(r, p, &empty, "Clear Pattern");
        self.status = Some(format!("{}: {} cleared", ROW_NAMES[r], pattern_name(p)));
    }

    /// A paste of the system clipboard's `text` (Ctrl/Cmd+V, the standalone's Edit > Paste
    /// Pattern) into the target pattern ([`App::pattern_target`]). Nothing without a link.
    pub fn paste_text(&mut self, text: &str) {
        if self.link.is_none() {
            return;
        }
        if let Some((r, p)) = self.pattern_target() {
            self.paste_text_at(r, p, text);
        }
    }

    /// Whether the Initialize commands are enabled: a song in song mode, as the original
    /// enables commands 306 and 307 only when the song window's song-mode byte is set
    /// (`sub_42BC83`, 0x42BFB4 and 0x42BFC3, under the test of `+0x1060` at 0x42BF24).
    pub fn can_init(&self) -> bool {
        self.link.is_some() && self.panel.transport.song_mode
    }

    /// Edit > Initialize Loop from Pattern Mode (`song` false) and, once its question is
    /// answered, Initialize Song from Pattern Mode (`song` true): the original's commands 306 and
    /// 307 (`sub_42C204`, 0x42C59A and 0x42C5E3), song msgs 29 and 28 to the engine
    /// ([`orb_engine::frame::Engine::init_loop`], [`orb_engine::frame::Engine::init_song`]),
    /// then the song is marked modified (`sub_42590B`). Nothing outside song mode.
    pub fn init_from_pattern(&mut self, song: bool) {
        if !self.can_init() {
            return;
        }
        let Some(link) = &mut self.link else {
            return;
        };
        // the engine copies its lists into this pool before the command, for Undo; made here,
        // off the audio thread, with its whole capacity (task-306)
        let snapshot = Box::new(orb_engine::seq::Pool::new());
        link.send([if song {
            orb_player::Command::InitSong(snapshot)
        } else {
            orb_player::Command::InitLoop(snapshot)
        }]);
        self.doc.modified = true;
        self.undo = Some(Undo {
            what: if song {
                "Initialize Song"
            } else {
                "Initialize Loop"
            },
            row: usize::MAX,
            pattern: 0,
            bytes: Vec::new(),
            select: None,
            tracks: true,
        });
        self.status = Some(
            if song {
                "Song initialized from pattern mode"
            } else {
                "Loop initialized from pattern mode"
            }
            .into(),
        );
    }

    /// The question of Initialize Song from Pattern Mode, the original's alert 500128003 (the
    /// exe's `SALR` text, group 128 item 3; `sub_475D5C` at 0x42C5B7): its text, with the
    /// buttons Initialize (the default: Enter) and Cancel (Escape). Initialize sends the
    /// command (the original sends msg 28 only for the answer 33, 0x42C5CC).
    pub fn init_song_ui(&mut self, ctx: &Context) {
        if !self.confirm_init {
            return;
        }
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let mut answer = None;
        if key(Key::Enter) {
            answer = Some(true);
        } else if key(Key::Escape) {
            answer = Some(false);
        }
        let frame = Frame::new()
            .fill(SLATE_DARK)
            .stroke(Stroke::new(1.0, SLATE_LINE))
            .inner_margin(Margin::same(12))
            .corner_radius(3.0);
        Modal::new(Id::unique("orb_init_song"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 48.0).clamp(220.0, 320.0));
                ui.label(
                    RichText::new("Initialize Song from Pattern Mode")
                        .color(INK)
                        .strong()
                        .size(15.0),
                );
                ui.label(RichText::new(INIT_SONG_TEXT).color(INK_DIM));
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Cancel").clicked() {
                        answer = Some(false);
                    }
                    if ui.button("Initialize").clicked() {
                        answer = Some(true);
                    }
                });
            });
        if let Some(yes) = answer {
            self.confirm_init = false;
            if yes {
                self.init_from_pattern(true);
            }
        }
    }

    /// Whether the question of Initialize Song from Pattern Mode is open.
    pub fn confirming_init(&self) -> bool {
        self.confirm_init
    }

    /// Where the Edit menu drew its items last, by text, and whether each was enabled (for
    /// tests).
    pub fn edit_item(&self, text: &str) -> Option<(egui::Rect, bool)> {
        self.edit_items
            .iter()
            .find(|(t, ..)| *t == text)
            .map(|&(_, r, on)| (r, on))
    }

    /// Selects pattern `p` of row `r` as a click on its button does (`Panel::press`): the bank
    /// shows it, the row takes the focus, the selection is sent with the panel's events.
    pub(crate) fn select_pattern(&mut self, r: usize, p: u8) {
        self.panel.rows[r].bank = p / 8;
        let button = format!("pattern{}.pattern{}", r + 1, p % 8 + 1);
        self.panel.press(&button, 0.0);
    }

    /// Whether the Mods folder is the web page's mod collection (Mods > Use Collection is
    /// checked; task-174). Never natively.
    pub fn uses_collection(&self) -> bool {
        crate::collection::is_mods_folder(self.settings.mods_dir.as_deref())
    }

    /// Makes `dir` the Mods folder (the browser's mode "Choose mods folder", the web's Mods >
    /// Choose Mods Folder...): saved in the settings, and the Mods menu reads it again.
    pub fn use_mods_folder(&mut self, dir: &Path) {
        self.settings.set_mods_dir(Some(dir.to_path_buf()));
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
        self.refresh_mods();
        let n = self
            .mods()
            .and_then(|m| m.as_ref().ok())
            .map_or(0, |m| menu_mods(m).len());
        let name = dir.file_name().map_or_else(
            || dir.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.status = Some(format!(
            "Mods folder {name}: {n} mod{}",
            if n == 1 { "" } else { "s" }
        ));
    }

    /// The module menu's Load mod/kit (Module 5, Passo 2): opens the mod browser
    /// for the module `id`; the browser's choice writes `spec.kit` (see `chosen`).
    /// Drums only — the menu disables it for other kinds.
    #[cfg(feature = "rack-modular")]
    pub fn load_kit_for_module(&mut self, id: u32) {
        if !self.modules.iter().any(|m| m.id == id) {
            return;
        }
        self.kit_target = Some(id);
        self.command(Cmd::ChooseModFile);
    }

    /// Writes the chosen mod into the module `id`'s kit (Module 5, Passo 2): the
    /// mod's INFO name, never the file name. The engine resolves the mod's
    /// samples from the Mods folder when it builds the module; a mod it cannot
    /// find there falls back to the song's kit.
    #[cfg(feature = "rack-modular")]
    fn apply_kit_to_module(&mut self, id: u32, path: PathBuf) {
        let name = match session::mod_info(&path) {
            Ok(info) => info.name,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let Some(spec) = self.modules.iter_mut().find(|m| m.id == id) else {
            return;
        };
        spec.kit = orb_engine::rack::KitSource::Mod { name };
        self.doc.modified = true;
        self.studio_start();
    }

    /// What a chosen mod is for: the module `kit_target` names (Module 5, Passo 2),
    /// or the song's own kit.
    fn choose_mod(&mut self, path: PathBuf) {
        #[cfg(feature = "rack-modular")]
        if let Some(id) = self.kit_target.take() {
            self.apply_kit_to_module(id, path);
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.use_kit(Kit::Mod(path));
        #[cfg(target_arch = "wasm32")]
        self.command(Cmd::UseKit(Kit::Mod(path)));
    }

    /// What a picked mod is for on the web (Module 5, Passo 2): the module
    /// `kit_target` names, or the song's own kit.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn use_picked_mod(&mut self, path: PathBuf) {
        #[cfg(feature = "rack-modular")]
        if let Some(id) = self.kit_target.take() {
            self.apply_kit_to_module(id, path);
            return;
        }
        self.use_kit(Kit::Mod(path));
    }

    /// What a browser chose, by its mode (not an open: `open_song`).
    pub fn chosen(&mut self, mode: Mode, path: PathBuf) {
        self.chosen_with_format(mode, path, None);
    }

    /// [`App::chosen`] with the browser's export format (the 24-bit WAV shares the
    /// `.wav` extension, so the path alone cannot carry it).
    pub fn chosen_with_format(&mut self, mode: Mode, path: PathBuf, format: Option<ExportFormat>) {
        match mode {
            #[cfg(not(target_arch = "wasm32"))]
            Mode::OpenSong => self.open_song(&path),
            // the web's in-app browser lists the collections: a file is downloaded first
            // (task-174)
            #[cfg(target_arch = "wasm32")]
            Mode::OpenSong => self.web_open_song(&path),
            Mode::SaveSong => self.save_to(&path),
            Mode::Export => self.export_to_format(&path, format),
            Mode::ExportMidi => self.export_midi_to(&path),
            Mode::ExportStandardRbs => self.export_standard_rbs_to(&path),
            Mode::ChooseMod => self.choose_mod(path),
            Mode::OpenSample => self.studio_load_chosen(path),
        }
    }

    /// Notes the edits the panel made since the last frame: an edit marks the song modified. The
    /// transport's play, stop, locate and record are not edits.
    pub fn note_edits(&mut self) {
        let events = &self.panel.events[self.events_seen.min(self.panel.events.len())..];
        let edited = events.iter().any(|e| {
            use crate::model::Event;
            match e {
                Event::Press { .. } => false,
                Event::Set { id, .. } => !matches!(
                    id.as_str(),
                    "transport.position" | "transport.bar" | "transport.record"
                ),
                _ => true,
            }
        });
        // any other edit of a pattern forgets what Undo would put back
        let pattern_edited = events.iter().any(|e| {
            use crate::model::Event;
            match e {
                Event::Set { id, .. } => {
                    id.starts_with("pattern")
                        && (id.ends_with(".shuffle") || id.ends_with(".steps"))
                }
                Event::Press { .. } | Event::Pattern { .. } => false,
                _ => true,
            }
        });
        if pattern_edited {
            self.undo = None;
        }
        // after the user selects a pattern, Undo of a Duplicate leaves the selection alone
        if events
            .iter()
            .any(|e| matches!(e, crate::model::Event::Pattern { .. }))
            && let Some(u) = &mut self.undo
        {
            u.select = None;
        }
        self.doc.modified |= edited;
        // with a player the events are drained at the sync that follows
        self.events_seen = if self.link.is_some() {
            0
        } else {
            self.panel.events.len()
        };
    }

    // ---- the unsaved-changes prompt -----------------------------------------------------

    /// Does what the prompt guarded.
    fn proceed(&mut self, then: Then) {
        match then {
            #[cfg(not(target_arch = "wasm32"))]
            Then::Open(p) => self.open_now(&p),
            // the web downloads a song of the collection and its mod after the answer (task-174)
            #[cfg(target_arch = "wasm32")]
            Then::Open(p) => self.web_fetch_and_open(&p),
            Then::Demo(p) => self.open_demo_now(&p),
            #[cfg(not(target_arch = "wasm32"))]
            Then::Collection(p) => self.open_collection_song_now(&p),
            // the web's collection already prompts through Then::Open; this
            // arm only keeps the match exhaustive there
            #[cfg(target_arch = "wasm32")]
            Then::Collection(p) => self.web_fetch_and_open(Path::new(&p)),
            Then::New => self.new_now(),
            Then::Quit => self.allow_close = true,
        }
    }

    /// The prompt's answer: Save saves (through Save As for a song with no file) and then does
    /// the guarded action; Discard does it at once; Cancel drops it.
    pub fn answer(&mut self, answer: Answer) {
        let Some(then) = self.prompt.take() else {
            return;
        };
        match answer {
            Answer::Cancel => {
                #[cfg(target_arch = "wasm32")]
                self.web_radio_cancelled();
            }
            Answer::DontSave => self.proceed(then),
            Answer::Save => {
                self.after_save = Some(then);
                self.save();
            }
        }
    }

    /// Whether the unsaved-changes prompt is open.
    pub fn prompting(&self) -> bool {
        self.prompt.is_some()
    }

    /// Whether a question is open (the unsaved-changes prompt or Initialize Song's; on the web
    /// also the download dialog, task-174): the panel then takes no keys and no clicks of its
    /// own.
    pub(crate) fn asking(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if crate::web::download_shown() {
            return true;
        }
        self.prompt.is_some() || self.confirm_init
    }

    /// Draws the prompt and takes its keys: S or Enter saves, D or N does not, Esc cancels.
    pub fn prompt_ui(&mut self, ctx: &Context) {
        let Some(then) = self.prompt.clone() else {
            return;
        };
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let mut answer = None;
        if key(Key::S) || key(Key::Y) || key(Key::Enter) {
            answer = Some(Answer::Save);
        } else if key(Key::D) || key(Key::N) {
            answer = Some(Answer::DontSave);
        } else if key(Key::Escape) {
            answer = Some(Answer::Cancel);
        }
        // Elton 15/12: Salvar/Descartar/Cancelar in the device language
        // (PT or EN; every other language falls back to EN).
        let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
        let what = match (then, pt) {
            (Then::Open(_) | Then::Demo(_) | Then::Collection(_), true) => {
                "antes de abrir outra música"
            }
            (Then::New, true) => "antes de começar uma música nova",
            (Then::Quit, true) => "antes de fechar",
            (Then::Open(_) | Then::Demo(_) | Then::Collection(_), false) => {
                "before opening another song"
            }
            (Then::New, false) => "before starting a new song",
            (Then::Quit, false) => "before closing",
        };
        let (title, body, save, discard, cancel) = if pt {
            (
                format!("Salvar alterações em {}?", self.doc.name()),
                format!("A música tem alterações não salvas {what}."),
                "Salvar",
                "Descartar",
                "Cancelar",
            )
        } else {
            (
                format!("Save changes to {}?", self.doc.name()),
                format!("The song has unsaved changes {what}."),
                "Save",
                "Discard",
                "Cancel",
            )
        };
        let frame = Frame::new()
            .fill(SLATE_DARK)
            .stroke(Stroke::new(1.0, SLATE_LINE))
            .inner_margin(Margin::same(12))
            .corner_radius(3.0);
        let prompt_width = (ctx.content_rect().width() - 32.0).clamp(240.0, 340.0);
        let modal = Modal::new(Id::unique("orb_unsaved"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(prompt_width);
                ui.label(RichText::new(title).color(INK).strong().size(15.0));
                ui.label(RichText::new(body).color(INK_DIM));
                ui.add_space(8.0);
                // visual order: Salvar | Descartar | Cancelar (Save | Discard | Cancel)
                ui.horizontal(|ui| {
                    if ui.button(save).clicked() {
                        answer = Some(Answer::Save);
                    }
                    if ui.button(discard).clicked() {
                        answer = Some(Answer::DontSave);
                    }
                    if ui.button(cancel).clicked() {
                        answer = Some(Answer::Cancel);
                    }
                });
            });
        self.prompt_rect = Some(modal.response.rect);
        if let Some(a) = answer {
            self.answer(a);
        }
    }

    /// The unsaved-changes prompt's rectangle as last drawn (for tests); `None` when it is not
    /// open.
    pub fn prompt_rect(&self) -> Option<egui::Rect> {
        self.prompt.as_ref().and(self.prompt_rect)
    }

    /// The window's close request: with unsaved changes it asks first.
    pub fn close_check(&mut self, ctx: &Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.request_close() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    /// A request to close the window: true when it may close now; with unsaved changes it
    /// opens the prompt instead and is false until the answer allows it.
    pub fn request_close(&mut self) -> bool {
        if self.allow_close || !self.doc.modified {
            return true;
        }
        if self.prompt.is_none() {
            self.prompt = Some(Then::Quit);
        }
        false
    }

    /// Whether an answer of the prompt has allowed the window to close.
    pub fn close_allowed(&self) -> bool {
        self.allow_close
    }

    /// Closes the window after an answer that allowed it.
    pub fn close_if_allowed(&mut self, ctx: &Context) {
        if self.allow_close {
            // a pending self-update install launches its verified
            // installer before the window closes; if that fails the
            // app stays open and the update prompt shows why
            #[cfg(not(target_arch = "wasm32"))]
            if crate::update::launch_pending_installer().is_err() {
                self.allow_close = false;
                return;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// The text of the window's title: the song's name, marked when modified.
    pub fn title_text(&self) -> String {
        format!(
            "Reborn 338 - {}{}",
            self.doc.name(),
            if self.doc.modified { " *" } else { "" }
        )
    }

    /// The web page's title (task-326): the song first, `<song> - Reborn 338`, or
    /// `<song>* - Reborn 338` when modified. The native window's is [`App::title_text`].
    pub fn page_title_text(&self) -> String {
        format!(
            "{}{} - Reborn 338",
            self.doc.name(),
            if self.doc.modified { "*" } else { "" }
        )
    }

    /// The window's title: the song's name, marked when modified.
    pub fn update_title(&mut self, ctx: &Context) {
        let title = self.title_text();
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    // ---- drawing ------------------------------------------------------------------------

    /// Draws the menu bar and runs what it chooses.
    pub fn menu_bar(&mut self, ui: &mut Ui) {
        let mut cmd: Option<Cmd> = None;
        // the Edit menu's places are this frame's only: none while it is closed
        self.edit_items.clear();
        let enabled = !self.browsing() && !self.prompting();
        egui::Panel::top("orb_menu")
            .exact_size(MENU_H)
            .show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    egui::MenuBar::new().ui(ui, |ui| {
                        self.menu_items(ui, &mut cmd);
                        self.radio_indicator(ui, &mut cmd);
                    });
                });
            });
        match cmd {
            // the system clipboard's text comes back as a Paste event, as for Ctrl/Cmd+V. A
            // plugin's window (egui-baseview 0.9) does not answer `RequestPaste` (it reads the
            // clipboard only on a paste key, which the plugin leaves to the host), so there the
            // item reads the system clipboard directly (task-274, task-287)
            // (the web page reads its own copy: a page cannot read the clipboard unasked)
            Some(Cmd::PastePattern) if !self.is_plugin() && !cfg!(target_arch = "wasm32") => {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            Some(c) => {
                self.command(c);
                // the panel shows the change in the next frame, also with no audio stream
                ui.ctx().request_repaint();
            }
            None => {}
        }
    }

    /// While radio mode is on (task-338 on the web, task-339 in the standalone): at the
    /// right end of the menu bar a highlighted "Radio Mode" (a click turns it off) and
    /// the skip button "Next song", painted
    /// (no font has the glyph). They are placed from the bar's right edge, over the menus'
    /// space, so they are always on the screen; where the menus leave no room for the full
    /// label, it is "Radio" ([`radio_form`]).
    fn radio_indicator(&mut self, ui: &mut Ui, cmd: &mut Option<Cmd>) {
        if !self.radio_on() {
            return;
        }
        let row = ui.max_rect();
        // where the menus end: the layout's cursor (the bar's own `min_rect` is already as wide as
        // the bar, `MenuBar::ui` sets its minimum size to the available width)
        let menus_w = ui.cursor().left() - row.left();
        let font = egui::TextStyle::Button.resolve(ui.style());
        let color = ui.visuals().text_color();
        let pad = 2.0 * ui.spacing().button_padding.x;
        let gap = ui.spacing().item_spacing.x;
        let width = |text: &str| {
            ui.painter()
                .layout_no_wrap(text.into(), font.clone(), color)
                .size()
                .x
                + pad
        };
        let icon = egui::Vec2::new(row.height() * 1.3, row.height());
        // the style filter shows in the label (task-340): "Radio Mode · Techno"
        let style = self.radio_style();
        let (full_text, short_text) = match style {
            crate::collection::Style::All => ("Radio Mode".to_string(), "Radio".to_string()),
            s => (
                format!("Radio Mode · {}", s.name()),
                format!("Radio · {}", s.name()),
            ),
        };
        let full = width(&full_text) + gap + icon.x;
        let short = width(&short_text) + gap + icon.x;
        let form = radio_form(row.width(), menus_w, full, short);
        let (label, w) = match form {
            RadioForm::Full => (full_text.as_str(), full),
            RadioForm::Short => (short_text.as_str(), short),
            RadioForm::Icon => ("", icon.x),
        };
        let rect =
            egui::Rect::from_min_max(egui::pos2(row.right() - w, row.top()), row.right_bottom());
        // over what the menus drew there
        ui.painter().rect_filled(rect, 0.0, ui.visuals().panel_fill);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
            // the first one added is the rightmost
            if skip_icon(ui, icon).on_hover_text("Next song").clicked() {
                *cmd = Some(Cmd::NextRadio);
            }
            if !label.is_empty() {
                let on = selectable(ui, true, label)
                    .on_hover_text("Radio Mode is on. Click to turn it off.");
                if on.clicked() {
                    *cmd = Some(Cmd::ToggleRadio);
                }
            }
        });
    }

    /// The menus of the bar: File, Edit, View, Mods, Options, Master Rack, Live PA (not in a
    /// plugin) and Help; what is chosen goes to `cmd`
    /// (Edit > Paste Pattern as [`Cmd::PastePattern`], which `menu_bar` turns into a paste of
    /// the system clipboard in the standalone app). A plugin's File menu has New, Open and Info
    /// only (task-201); its Edit menu is the standalone's without shortcut texts (task-274).
    fn menu_items(&mut self, ui: &mut Ui, cmd: &mut Option<Cmd>) {
        let plugin = self.is_plugin();
        let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
        let has_routing = self.has_routing();
        // a plugin's editor has no keyboard shortcuts (task-201): no shortcut texts
        let key = |s| (!plugin).then_some(s);
        ui.menu_button("File", |ui| {
            if item(ui, "New", key(&shortcuts::NEW)) {
                *cmd = Some(Cmd::New);
            }
            if item(ui, OPEN_ITEM, key(&shortcuts::OPEN)) {
                *cmd = Some(Cmd::Open);
            }
            // the rb-songs collection (task-174)
            if !plugin
                && item(
                    ui,
                    "Open from Collection...",
                    key(&shortcuts::OPEN_COLLECTION),
                )
            {
                *cmd = Some(Cmd::OpenCollection);
            }
            if !plugin
                && cfg!(not(target_arch = "wasm32"))
                && item(ui, "Baixar músicas por estilo...", None)
            {
                *cmd = Some(Cmd::DownloadSongsByStyle);
            }
            if item(
                ui,
                "Open Random from Collection",
                key(&shortcuts::OPEN_RANDOM),
            ) {
                *cmd = Some(Cmd::OpenRandom);
            }
            if !plugin && item(ui, "Save", key(&shortcuts::SAVE)) {
                *cmd = Some(Cmd::Save);
            }
            if !plugin && item(ui, "Save As...", None) {
                *cmd = Some(Cmd::SaveAs);
            }
            if !plugin && cfg!(target_arch = "wasm32") && item(ui, "Salvar no GitHub...", None) {
                *cmd = Some(Cmd::SaveGithub);
            }
            // Ctrl/Cmd+I (task-310); disabled without a song, which a plugin always has
            if item_if(
                ui,
                plugin || self.link.is_some(),
                if pt {
                    "Info da música..."
                } else {
                    "Song Info..."
                },
                key(&shortcuts::INFO),
            )
            .clicked()
            {
                *cmd = Some(Cmd::Info);
            }
            // the whole song as a type-1 MIDI file (a plugin's editor only, suite plan §6.1)
            if plugin && item(ui, "Converter para MIDI...", None) {
                *cmd = Some(Cmd::ConvertFullMidi);
                ui.close();
            }
            // the live MIDI output (a plugin's editor only), right after the Converter:
            // a checkable item, on while the plugin sends the song's notes to the DAW
            if plugin {
                let on = self.embed().is_some_and(|e| e.midi_out());
                if selectable_row(ui, on, "Enviar notas p/ faixa").clicked() {
                    *cmd = Some(Cmd::ToggleMidiOut);
                    ui.close();
                }
            }
            if plugin {
                return;
            }
            ui.separator();
            let ok = self.panel.transport.song_mode && !self.exporting();
            let r = ui.add_enabled(ok, egui::Button::new("Export Loop as Audio File..."));
            let r = if self.panel.transport.song_mode {
                r
            } else {
                r.on_disabled_hover_text("Export needs song mode.")
            };
            if r.clicked() {
                *cmd = Some(Cmd::Export);
                ui.close();
            }
            if item(ui, "Export Standard .rbs...", None) {
                *cmd = Some(Cmd::ExportStandardRbs);
                ui.close();
            }
        });
        ui.menu_button("Edit", |ui| {
            let song = self.link.is_some();
            // "Undo Paste Pattern": the item names what it undoes (in a plugin's editor too,
            // with no shortcut text: it takes no keys; task-274)
            let what = self.undo_name().filter(|_| song);
            let text = what.map_or("Undo".into(), |w| format!("Undo {w}"));
            let r = item_if(ui, what.is_some(), &text, key(&shortcuts::UNDO));
            self.edit_items.push(("Undo", r.rect, what.is_some()));
            if r.clicked() {
                *cmd = Some(Cmd::Undo);
            }
            ui.separator();
            // the pattern commands, in a plugin's editor too (the user's review of task-274,
            // round 3), there with no shortcut texts
            for (text, sc, c) in EDIT_ITEMS {
                let r = item_if(ui, song, text, sc.and_then(key));
                self.edit_items.push((text, r.rect, song));
                if r.clicked() {
                    *cmd = Some(c);
                }
            }
            ui.separator();
            // the original's commands 306 and 307, enabled in song mode only (task-306); not in a
            // plugin's editor, which has no song mode (the user's decision, 2026-11-25)
            let on = self.can_init();
            for (text, c) in INIT_ITEMS.into_iter().filter(|_| !plugin) {
                let r = item_if(ui, on, text, None);
                self.edit_items.push((text, r.rect, on));
                let r = if on || !song {
                    r
                } else {
                    r.on_disabled_hover_text("Needs song mode.")
                };
                if r.clicked() {
                    *cmd = Some(c);
                }
            }
            if !plugin {
                ui.separator();
            }
            // the pattern editors; Ctrl/Cmd+E opens the focused row's, so its text is on that
            // item (the 303-1's or the 303-2's with that 303 focused, the 808's or the 909's
            // with theirs; tasks 280, 281 and 290)
            let focus = self.panel.focus;
            let sc = key(&shortcuts::PATTERN_EDITOR);
            for k in 0..2 {
                let text = crate::pattern_editor::menu_item(k);
                let r = item_if(ui, song, text, sc.filter(|_| focus == k));
                self.edit_items.push((text, r.rect, song));
                if r.clicked() {
                    *cmd = Some(Cmd::PatternEditor(k));
                }
            }
            for m in crate::drum_editor::Machine::ALL {
                let text = m.menu_item();
                let r = item_if(ui, song, text, sc.filter(|_| focus == m.row()));
                self.edit_items.push((text, r.rect, song));
                if r.clicked() {
                    *cmd = Some(Cmd::DrumEditor(m));
                }
            }
        });
        if !plugin {
            // the main window's look (task-267): the standalone app's only
            ui.menu_button("View", |ui| {
                // radio items directly in View, no submenu (the user's review, 2026-11-21)
                // themes (Elton 22:10): Classic in Danubio's
                // style/palettes, our Classic Modern, Modern (the cream)
                // and Modern Grafite (the graphite alternative, reachable
                // here and not only via ?skin=grafite-premium — auditoria
                // 20/12, B2); the same finish axes combine with all
                for (text, t) in [
                    ("Classic", Theme::DeenbeeClassic),
                    ("Classic Modern", Theme::ClassicModern),
                    ("Modern", Theme::Modern),
                    ("Modern Grafite", Theme::GrafitePremium),
                ] {
                    if ui.radio(self.settings.theme == t, text).clicked() {
                        *cmd = Some(Cmd::SetTheme(t));
                        ui.close();
                    }
                }
                ui.separator();
                let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
                ui.menu_button(
                    if pt {
                        "Textura da mesa"
                    } else {
                        "Desk Texture"
                    },
                    |ui| {
                        for d in crate::settings::DeskTexture::ALL {
                            if ui.radio(self.settings.desk == d, d.label(pt)).clicked() {
                                *cmd = Some(Cmd::SetDesk(d));
                                ui.close();
                            }
                        }
                    },
                );
                // deenbee finish axes (Danubio, GPL-3.0) combine
                // with any theme (Elton 22:03)
                ui.menu_button(if pt { "Tom do grão" } else { "Grain Tone" }, |ui| {
                    for g in crate::settings::GrainTone::ALL {
                        if ui.radio(self.settings.grain == g, g.label(pt)).clicked() {
                            *cmd = Some(Cmd::SetGrain(g));
                            ui.close();
                        }
                        if g == crate::settings::GrainTone::Custom && self.settings.grain == g {
                            let mut hue = self.settings.grain_hue;
                            let slider = ui.add(
                                egui::Slider::new(&mut hue, 0..=360)
                                    .suffix("°")
                                    .text(if pt { "Matiz" } else { "Hue" }),
                            );
                            if slider.changed() {
                                *cmd = Some(Cmd::SetGrainHue(hue));
                            }
                        }
                    }
                });
                ui.menu_button(
                    if pt {
                        "Borda de madeira"
                    } else {
                        "Wood Border"
                    },
                    |ui| {
                        for w in crate::settings::WoodBorder::ALL {
                            if ui.radio(self.settings.wood == w, w.label(pt)).clicked() {
                                *cmd = Some(Cmd::SetWood(w));
                                ui.close();
                            }
                        }
                    },
                );
            });
        }
        ui.menu_button("Mods", |ui| {
            let (std_on, checked) = match &self.mod_list {
                Some(Ok(l)) => self.mod_checks(l),
                _ => self.mod_checks(&[]),
            };
            if selectable_row(ui, std_on, STANDARD).clicked() {
                *cmd = Some(Cmd::UseKit(Kit::Standard));
                ui.close();
            }
            match &self.mod_list {
                None => {}
                Some(Ok(list)) => {
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for (i, e) in menu_mods(list).into_iter().enumerate() {
                                let on = checked == Some(i);
                                if !e.variants.is_empty() {
                                    // mods that share a name: a submenu of files
                                    let name = if on {
                                        egui::RichText::new(&e.name).strong()
                                    } else {
                                        egui::RichText::new(&e.name)
                                    };
                                    let mut b = egui::containers::menu::SubMenuButton::new(name);
                                    b.button = b.button.selected(on);
                                    let active = match &self.doc.kit {
                                        Kit::Mod(p) => Some(p),
                                        Kit::Standard => None,
                                    };
                                    let pref = self.preferred_variant(e);
                                    let sub = b.ui(ui, |ui| {
                                        for v in &e.variants {
                                            let mut t = v.label();
                                            if pref.is_some_and(|p| p == v) {
                                                t.push_str("  (preferred)");
                                            }
                                            let me = active == Some(&v.path);
                                            if selectable_row(ui, me, t).clicked() {
                                                *cmd = Some(Cmd::ChooseVariant(v.path.clone()));
                                                ui.close();
                                            }
                                        }
                                    });
                                    if on {
                                        ui.painter().rect_stroke(
                                            sub.0.rect,
                                            ui.visuals().widgets.active.corner_radius,
                                            egui::Stroke::new(2.0, ui.visuals().text_color()),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    continue;
                                }
                                if selectable_row(ui, on, &e.name).clicked() {
                                    *cmd = Some(Cmd::UseKit(Kit::Mod(e.path.clone())));
                                    ui.close();
                                }
                            }
                        });
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(INK_DIM));
                }
            }
            ui.separator();
            // the rb-mods collection, or a folder of the computer for the session (task-174):
            // on the web Use Collection, Choose File..., Choose Mods Folder...
            if cfg!(target_arch = "wasm32") {
                let mut on = self.uses_collection();
                if ui.checkbox(&mut on, "Use Collection").clicked() {
                    *cmd = Some(Cmd::UseCollection);
                    ui.close();
                }
            }
            if item(ui, "Choose File...", None) {
                *cmd = Some(Cmd::ChooseModFile);
            }
            if cfg!(target_arch = "wasm32") && item(ui, "Choose Mods Folder...", None) {
                *cmd = Some(Cmd::ChooseModsFolder);
            }
            if item(ui, "Refresh List", None) {
                *cmd = Some(Cmd::RefreshMods);
            }
            // the unified installers: the styles of the collection's recrypted
            // mods, downloaded by style. Standalone only (the plugin has no
            // collection, and the web page has its own downloads).
            if cfg!(not(target_arch = "wasm32")) && item(ui, "Download Mods by Style...", None) {
                *cmd = Some(Cmd::DownloadModsByStyle);
            }
            ui.separator();
            let has_demo = self.has_demo();
            let r = ui.add_enabled(has_demo, egui::Button::new("Demo Song"));
            if r.clicked() {
                *cmd = Some(Cmd::DemoSong);
                ui.close();
            }
            // Ctrl/Cmd+Shift+I (task-336)
            if item(
                ui,
                if pt { "Info do mod..." } else { "Mod Info..." },
                key(&shortcuts::MODS_INFO),
            ) {
                *cmd = Some(Cmd::ModInfo);
            }
        });
        ui.menu_button("Options", |ui| {
            let mut v = self.panel.vintage;
            if ui.checkbox(&mut v, "Vintage ReBirth Synth Sound").clicked() {
                *cmd = Some(Cmd::ToggleVintage);
                ui.close();
            }
            let mut dw = self.panel.dw303;
            if ui
                .checkbox(&mut dw, "DW-303 Circuit Engine (303)")
                .clicked()
            {
                *cmd = Some(Cmd::ToggleDw303);
                ui.close();
            }
            let mut sub = self.panel.dw_sub303;
            if ui
                .checkbox(&mut sub, "Circuit 303 SUB (303)")
                .on_hover_text(
                    "Sub quadrada uma oitava abaixo antes do filtro, com fade no gate; desligado por padrão.",
                )
                .clicked()
            {
                *cmd = Some(Cmd::ToggleDwSub303);
                ui.close();
            }
            let mut st = self.settings.startup_sound;
            if ui.checkbox(&mut st, "Play Mod Startup Sound").clicked() {
                *cmd = Some(Cmd::ToggleStartupSound);
                ui.close();
            }
            // radio mode (task-338 on the web, task-339 in the standalone): the
            // collection is the page's on the web, the downloaded index here
            if !plugin {
                let mut on = self.radio_on();
                let r = ui
                    .checkbox(&mut on, "Radio Mode")
                    .on_hover_text("Keep playing random songs.");
                if r.clicked() {
                    *cmd = Some(Cmd::ToggleRadio);
                    ui.close();
                }
                // the style filter (task-340): what the picks are, starting with techno
                // and its variants; session-only, like radio mode itself. Only the
                // styles with a playable song in the index are offered (task-340
                // fix): the others left the radio with no song to open.
                let b = egui::containers::menu::SubMenuButton::new("Radio Style");
                b.ui(ui, |ui| {
                    for &style in self.radio_styles() {
                        if ui
                            .radio(self.radio_style() == style, style.name())
                            .clicked()
                        {
                            *cmd = Some(Cmd::RadioStyle(style));
                            ui.close();
                        }
                    }
                });
            }
            // the keyboard modes: none in a plugin's editor (task-201); the plugin's mode is the
            // panel's selector only (task-231), not a menu item. Nor is Audio Output: a
            // plugin's audio is the host's (task-191). The plugin has its Output Routing
            // instead (task-300). The Master Rack has its own menu in the bar.
            if plugin {
                if let Some(settings) = self.embed().and_then(|e| e.live_midi()) {
                    let learn = self.embed().and_then(|e| e.learn_status());
                    ui.separator();
                    let b = egui::containers::menu::SubMenuButton::new("MIDI ao vivo");
                    b.ui(ui, |ui| {
                        live_midi_menu(ui, settings, learn.as_ref(), cmd);
                    });
                }
                if has_routing {
                    ui.separator();
                    let text = format!("{}...", crate::routing_window::TITLE);
                    if item(ui, &text, None) {
                        *cmd = Some(Cmd::OutputRouting);
                    }
                }
                ui.separator();
                if item(ui, "Controladora...", None) {
                    *cmd = Some(Cmd::Controller);
                }
                return;
            }
            // the web page plays through the browser's default output: nothing to choose
            if !cfg!(target_arch = "wasm32") && item(ui, "Audio Output...", None) {
                *cmd = Some(Cmd::AudioOutput);
            }
            // MIDI (the standalone app only, task-188/184): three live toggles. The port and
            // channel are set in the settings file's [midi] table (or aconnect for virtual ports).
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut sync = self.settings.midi.sync_to_clock;
                if ui.checkbox(&mut sync, "Sync to MIDI Clock").changed() {
                    *cmd = Some(Cmd::ToggleMidiSync);
                    ui.close();
                }
                let mut remote = self.settings.midi.remote_control;
                if ui.checkbox(&mut remote, "Remote MIDI Control").changed() {
                    *cmd = Some(Cmd::ToggleMidiRemote);
                    ui.close();
                }
                let mut send = self.settings.midi.send_clock;
                if ui.checkbox(&mut send, "Send MIDI Clock").changed() {
                    *cmd = Some(Cmd::ToggleSendClock);
                    ui.close();
                }
                if item(ui, "MIDI...", None) {
                    *cmd = Some(Cmd::MidiSettings);
                    ui.close();
                }
                if item(ui, "Controladora...", None) {
                    *cmd = Some(Cmd::Controller);
                    ui.close();
                }
            }
            ui.separator();
            let ctx = ui.ctx().clone();
            let synth = format!(
                "Program Synth ({})",
                shortcuts::text(&ctx, &shortcuts::KEYS_SYNTH)
            );
            let patterns = format!(
                "Select Patterns ({})",
                shortcuts::text(&ctx, &shortcuts::KEYS_PATTERNS)
            );
            if ui.radio(self.key_mode == KeyMode::Synth, synth).clicked() {
                *cmd = Some(Cmd::SetKeyMode(KeyMode::Synth));
                ui.close();
            }
            if ui
                .radio(self.key_mode == KeyMode::Patterns, patterns)
                .clicked()
            {
                *cmd = Some(Cmd::SetKeyMode(KeyMode::Patterns));
                ui.close();
            }
        });
        // The Master Rack in the bar itself (deenbee's layout; Elton,
        // 16/12/2026): buried in Options as "Masterização" he never saw it.
        // Every app has it, the plugin's editor too: its master is the
        // plugin's output (best-of-three P0-7/P0-8).
        ui.menu_button("Master", |ui| {
            if item(
                ui,
                if pt {
                    "Abrir painel..."
                } else {
                    "Open panel..."
                },
                None,
            ) {
                *cmd = Some(Cmd::Master);
            }
            ui.separator();
            // Ours first (Elton, 16/12/2026): the genre presets, then his
            // rack character presets crossed with the famous suites.
            let ours = egui::containers::menu::SubMenuButton::new(if pt {
                "Presets nossos (estilo)"
            } else {
                "Our presets (genre)"
            });
            ours.ui(ui, |ui| {
                for (i, preset) in orb_engine::mastering::MasterBusSettings::PRESETS
                    .iter()
                    .enumerate()
                {
                    if ui.selectable_label(false, preset.name()).clicked() {
                        *cmd = Some(Cmd::MasterGenrePreset(i));
                        ui.close();
                    }
                }
            });
            let b = egui::containers::menu::SubMenuButton::new(if pt {
                "Presets do rack"
            } else {
                "Rack presets"
            });
            b.ui(ui, |ui| {
                for (i, preset) in orb_engine::master_rack::factory_presets()
                    .iter()
                    .enumerate()
                {
                    if ui
                        .selectable_label(false, preset.name)
                        .on_hover_text(preset.description)
                        .clicked()
                    {
                        *cmd = Some(Cmd::MasterRackPreset(i));
                        ui.close();
                    }
                }
            });
        });
        // Live PA inside the Reborn (Elton, 16/12/2026), never in a
        // plugin's editor and out of the Android APK (15:37): internal
        // switch, same window/process, desktop/web only.
        if !plugin
            && !cfg!(target_os = "android")
            && ui
                .button("Live PA")
                .on_hover_text(if pt { "Abrir Live PA" } else { "Open Live PA" })
                .clicked()
        {
            *cmd = Some(Cmd::OpenLivePa);
        }
        // Last in the bar. An item is one line of `HELP_ITEMS`.
        ui.menu_button("Help", |ui| {
            // the plugin's guide (task-221); the standalone's menu is unchanged
            if plugin && item(ui, "Plugin Usage...", None) {
                *cmd = Some(Cmd::PluginUsage);
            }
            for (text, c) in HELP_ITEMS {
                // no Keyboard Shortcuts in a plugin's editor (task-201)
                if plugin && *c == Cmd::KeyHelp {
                    continue;
                }
                if item(ui, text, None) {
                    *cmd = Some(c.clone());
                }
            }
        });
    }
}

/// Options > MIDI ao vivo: the remote control switch and channel, and how
/// the keyboard plays (transpose, wheels, pedal, velocity, omni). Every
/// choice is one [`Cmd::LiveMidi`] with the settings as left.
fn live_midi_menu(
    ui: &mut Ui,
    settings: LiveMidiSettings,
    learn: Option<&crate::embed::LearnStatus>,
    cmd: &mut Option<Cmd>,
) {
    let mut s = settings;
    let mut changed = false;
    if ui
        .checkbox(&mut s.remote_enabled, "Remote MIDI Control")
        .on_hover_text(
            "Knobs pelo canal remoto e pelos canais das seções (CC 74 cutoff, 71 \
             ressonância, 75 decay, 7 volume, 10 pan).",
        )
        .clicked()
    {
        changed = true;
    }
    let b = egui::containers::menu::SubMenuButton::new(format!(
        "Canal remoto: {}",
        s.remote_channel + 1
    ));
    b.ui(ui, |ui| {
        for channel in 4..=15u8 {
            if ui
                .radio(s.remote_channel == channel, format!("{}", channel + 1))
                .clicked()
            {
                s.remote_channel = channel;
                changed = true;
                ui.close();
            }
        }
    });
    ui.separator();
    if ui
        .checkbox(&mut s.omni_focus, "Teclado omni na seção focada")
        .on_hover_text("Notas, rodas e pedal de qualquer canal tocam a seção com o foco do painel.")
        .clicked()
    {
        changed = true;
    }
    if ui
        .checkbox(&mut s.continuous_velocity, "Velocity contínua")
        .on_hover_text(
            "A força da nota vira accent e volume contínuos; desligado, accent só de \
             velocity 100 para cima.",
        )
        .clicked()
    {
        changed = true;
    }
    if ui
        .checkbox(&mut s.transpose_latch, "Transpor pattern com trava (latch)")
        .on_hover_text(
            "Em Song Mode, uma nota no canal do 303 transpõe o pattern (nota 36 é o tom \
             escrito). Com trava, fica até a próxima nota; sem trava, só enquanto a nota \
             estiver segurada.",
        )
        .clicked()
    {
        changed = true;
    }
    let b = egui::containers::menu::SubMenuButton::new(format!(
        "Pitch bend: ±{} semitons",
        s.bend_range
    ));
    b.ui(ui, |ui| {
        for range in [2u8, 12] {
            if ui
                .radio(s.bend_range == range, format!("±{range} semitons"))
                .clicked()
            {
                s.bend_range = range;
                changed = true;
                ui.close();
            }
        }
    });
    for (label, target) in [
        ("Mod wheel (CC 1)", &mut s.mod_target),
        ("Aftertouch", &mut s.aftertouch_target),
    ] {
        let name = LiveModTarget::ALL
            .iter()
            .find(|(t, _)| t == target)
            .map_or("Cutoff", |(_, n)| *n);
        let b = egui::containers::menu::SubMenuButton::new(format!("{label}: {name}"));
        b.ui(ui, |ui| {
            for (t, n) in LiveModTarget::ALL {
                if ui.radio(*target == t, n).clicked() {
                    *target = t;
                    changed = true;
                    ui.close();
                }
            }
        });
    }
    if changed {
        *cmd = Some(Cmd::LiveMidi(s));
        ui.close();
    }
    // MIDI Learn: right-click a knob to bind a CC to it; here the
    // map's state and clearing it whole
    if let Some(learn) = learn {
        ui.separator();
        match &learn.armed {
            Some(name) => {
                ui.label(format!("MIDI Learn: {name} — mova um controle…"));
                if item(ui, "Cancelar MIDI Learn", None) {
                    *cmd = Some(Cmd::LearnDisarm);
                }
            }
            None => {
                ui.label(format!(
                    "MIDI Learn: {} {} (botão direito num knob)",
                    learn.bindings,
                    if learn.bindings == 1 {
                        "controle"
                    } else {
                        "controles"
                    }
                ))
                .on_hover_text(
                    "Botão direito num knob, MIDI Learn, e mova o controle da \
                     controladora. O mapa fica salvo no estado do plugin.",
                );
                if learn.bindings > 0 && item(ui, "Limpar MIDI Learn", None) {
                    *cmd = Some(Cmd::LearnClearAll);
                }
            }
        }
    }
}

/// The pattern items of the Edit menu, in order, with their shortcuts (Clear Pattern has none,
/// task-290).
const EDIT_ITEMS: [(&str, Option<&egui::KeyboardShortcut>, Cmd); 5] = [
    ("Cut Pattern", Some(&shortcuts::CUT), Cmd::CutPattern),
    ("Copy Pattern", Some(&shortcuts::COPY), Cmd::CopyPattern),
    ("Paste Pattern", Some(&shortcuts::PASTE), Cmd::PastePattern),
    (
        "Duplicate Pattern",
        Some(&shortcuts::DUPLICATE),
        Cmd::DuplicatePattern,
    ),
    ("Clear Pattern", None, Cmd::ClearPattern),
];

/// The Edit menu's Initialize items, in the original's order (`SMNU` 128: ids 306 and 307).
const INIT_ITEMS: [(&str, Cmd); 2] = [
    ("Initialize Loop from Pattern Mode", Cmd::InitLoop),
    ("Initialize Song from Pattern Mode", Cmd::InitSong),
];

/// The original's question before Initialize Song from Pattern Mode (alert 500128003).
pub const INIT_SONG_TEXT: &str =
    "This will overwrite your entire Song - all knob and button automation will be cleared.";

/// The items of the Help menu, in order.
const HELP_ITEMS: &[(&str, Cmd)] = &[
    ("Keyboard Shortcuts...", Cmd::KeyHelp),
    ("About Reborn 338...", Cmd::About),
];

/// A menu item with its shortcut; true when clicked (the menu closes).
fn item(ui: &mut Ui, text: &str, shortcut: Option<&egui::KeyboardShortcut>) -> bool {
    item_if(ui, true, text, shortcut).clicked()
}

/// [`item`], enabled or not; its response.
fn item_if(
    ui: &mut Ui,
    enabled: bool,
    text: &str,
    shortcut: Option<&egui::KeyboardShortcut>,
) -> egui::Response {
    let mut b = egui::Button::new(text);
    if let Some(sc) = shortcut {
        b = b.shortcut_text(shortcuts::text(ui.ctx(), sc));
    }
    let r = ui.add_enabled(enabled, b);
    if r.clicked() {
        ui.close();
    }
    r
}

/// How the radio indicator is written in the menu bar (task-338).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RadioForm {
    /// "Radio Mode" and the skip icon.
    Full,
    /// "Radio" and the skip icon, where the menus leave no room for the full label.
    Short,
    /// The skip icon alone, where even "Radio" would paint over the menus
    /// (portrait phone, Elton 17/12: the indicator covered Live PA/Help).
    Icon,
}

/// The form of the indicator in a bar `bar_w` wide whose menus take `menus_w`: the full one when
/// it fits in what they leave (`full_w`, its label, gap and icon), else the short one (`short_w`).
pub(crate) fn radio_form(bar_w: f32, menus_w: f32, full_w: f32, short_w: f32) -> RadioForm {
    if menus_w + full_w <= bar_w {
        RadioForm::Full
    } else if menus_w + short_w <= bar_w {
        RadioForm::Short
    } else {
        RadioForm::Icon
    }
}

/// The skip icon (a bar after two right-pointing triangles) in `rect`: the two triangles'
/// corners and the bar's rectangle, centered, half the rectangle's height tall.
pub(crate) fn skip_shapes(rect: egui::Rect) -> ([[egui::Pos2; 3]; 2], egui::Rect) {
    let h = rect.height() * 0.5;
    let tri = h * 0.55;
    let bar = h * 0.16;
    let gap = h * 0.12;
    let total = 2.0 * tri + gap + bar;
    let x0 = rect.center().x - total / 2.0;
    let (top, bottom) = (rect.center().y - h / 2.0, rect.center().y + h / 2.0);
    let t = |x: f32| {
        [
            egui::pos2(x, top),
            egui::pos2(x + tri, rect.center().y),
            egui::pos2(x, bottom),
        ]
    };
    let bar_x = x0 + 2.0 * tri + gap;
    (
        [t(x0), t(x0 + tri)],
        egui::Rect::from_min_max(egui::pos2(bar_x, top), egui::pos2(bar_x + bar, bottom)),
    )
}

/// The painted skip button: the icon in the text color of its state, with the highlight a
/// button has under the pointer.
fn skip_icon(ui: &mut Ui, size: egui::Vec2) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let v = *ui.style().interact(&r);
        if r.hovered() || r.is_pointer_button_down_on() {
            ui.painter()
                .rect_filled(rect, v.corner_radius, v.weak_bg_fill);
        }
        let (tris, bar) = skip_shapes(rect);
        for t in tris {
            ui.painter().add(egui::Shape::convex_polygon(
                t.to_vec(),
                v.fg_stroke.color,
                egui::Stroke::NONE,
            ));
        }
        ui.painter().rect_filled(bar, 0.0, v.fg_stroke.color);
    }
    r
}

/// The order of the Mods menu's top-level entries (task-167): the names with ASCII letters
/// folded to lowercase (no Unicode folding, no locale); names equal folded go lowercase first at
/// the first position where they differ ("abc", "Abc", "ABC"). The caller breaks the rest by the
/// file path.
pub fn mod_name_order(a: &str, b: &str) -> std::cmp::Ordering {
    let fold = |s: &str| {
        s.bytes()
            .map(|c| c.to_ascii_lowercase())
            .collect::<Vec<u8>>()
    };
    // lowercase letters are the larger bytes, so the tie-break compares the other way round
    fold(a)
        .cmp(&fold(b))
        .then_with(|| b.as_bytes().cmp(a.as_bytes()))
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    use super::{Kit, PathBuf, export_progress_pack, export_status, kit_priority};
    use super::{RadioForm, export_default_name, mod_name_order, radio_form, skip_shapes};

    /// The native export's status (Elton, 19/12): each step with its percentage, in
    /// the web's form, the file's name only.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_native_export_status_shows_each_step_percentage() {
        assert_eq!(
            export_status("song.flac", export_progress_pack("Exporting", 0, 10)),
            "Exporting song.flac ... 0%"
        );
        assert_eq!(
            export_status("song.flac", export_progress_pack("Exporting", 1, 3)),
            "Exporting song.flac ... 33%"
        );
        assert_eq!(
            export_status("song.flac", export_progress_pack("Encoding", 99, 100)),
            "Encoding song.flac ... 99%"
        );
        assert_eq!(
            export_status("song.flac", export_progress_pack("Writing", 1, 1)),
            "Writing song.flac ... 100%"
        );
        // a total of 0 never divides by zero, and done past the total caps at 100%
        assert_eq!(
            export_status("song.wav", export_progress_pack("Encoding", 5, 0)),
            "Encoding song.wav ... 100%"
        );
    }

    /// The export dialog's automatic name (Elton, 19/12): the track's own
    /// name with the export's extension, Untitled included.
    #[test]
    fn the_export_opens_named_after_the_track() {
        assert_eq!(
            export_default_name("Atomic Cannon.rbs", "wav"),
            "Atomic Cannon.wav"
        );
        assert_eq!(export_default_name("Song.rbse", "rbs"), "Song.rbs");
        assert_eq!(export_default_name("Untitled", "wav"), "Untitled.wav");
        assert_eq!(
            export_default_name(
                "Elton Matic aka Black Tie - Atomic Cannon (DJ Mix).rbs",
                "mid"
            ),
            "Elton Matic aka Black Tie - Atomic Cannon (DJ Mix).mid"
        );
    }

    /// The indicator at 390 points (the widths are examples: the menus take 250, the full label
    /// with the icon 150, the short one 100): too wide for the full form, the short one fits; on
    /// a desktop bar the full one fits.
    #[test]
    fn the_radio_indicator_is_short_where_the_menus_leave_no_room() {
        assert_eq!(radio_form(390.0, 250.0, 150.0, 100.0), RadioForm::Short);
        assert_eq!(radio_form(1280.0, 250.0, 150.0, 100.0), RadioForm::Full);
        // exactly what is left
        assert_eq!(radio_form(400.0, 250.0, 150.0, 100.0), RadioForm::Full);
        assert_eq!(radio_form(399.0, 250.0, 150.0, 100.0), RadioForm::Short);
        // even "Radio" would paint over the menus: skip icon alone
        assert_eq!(radio_form(349.0, 250.0, 150.0, 100.0), RadioForm::Icon);
    }

    /// Where the menus end is the layout's cursor: a menu bar's `min_rect` is as wide as the bar
    /// (the first round-2 build took it for the menus' width and always chose the short form).
    #[test]
    fn the_menus_end_at_the_cursor_not_at_the_min_rect() {
        let ctx = egui::Context::default();
        let mut seen = None;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1259.0, 400.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                for m in ["File", "Edit", "View", "Mods", "Options", "Help"] {
                    ui.menu_button(m, |_| {});
                }
                let row = ui.max_rect();
                seen = Some((
                    row.width(),
                    ui.min_rect().right() - row.left(),
                    ui.cursor().left() - row.left(),
                ));
            });
        });
        out.textures_delta.clear();
        let (bar, min_rect_w, cursor_w) = seen.unwrap();
        assert!(bar > 1000.0, "{bar}");
        assert!(min_rect_w > 0.9 * bar, "{min_rect_w}");
        assert!(cursor_w > 100.0 && cursor_w < 0.5 * bar, "{cursor_w}");
        assert_eq!(radio_form(bar, cursor_w, 150.0, 100.0), RadioForm::Full);
        assert_eq!(radio_form(bar, min_rect_w, 150.0, 100.0), RadioForm::Icon);
    }

    #[test]
    fn the_skip_icon_is_two_triangles_and_a_bar_inside_its_button() {
        let rect = egui::Rect::from_min_size(egui::pos2(100.0, 0.0), egui::vec2(28.6, 22.0));
        let (tris, bar) = skip_shapes(rect);
        for t in tris {
            for p in t {
                assert!(rect.contains(p), "{p:?}");
            }
            // points right: the tip is the rightmost, between the base's ends
            assert!(t[1].x > t[0].x && t[0].x == t[2].x && t[0].y < t[1].y && t[1].y < t[2].y);
        }
        // the second triangle is right of the first, the bar right of both
        assert!(tris[1][0].x > tris[0][0].x && tris[1][1].x > tris[0][1].x);
        assert!(bar.left() > tris[1][1].x && rect.contains_rect(bar));
        // centered
        let mid = (tris[0][0].x + bar.right()) / 2.0;
        assert!((mid - rect.center().x).abs() < 1e-3);
        assert!(bar.width() > 0.5);
    }

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        v.sort_by(|a, b| mod_name_order(a, b));
        v
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn kit_priority_is_pack_then_installed_then_standard() {
        // pack baixado vence sem nem procurar o mod instalado
        let (pack, kit) = kit_priority(Some(Ok("pack")), || {
            panic!("mod instalado não pode ser procurado com pack ok")
        });
        assert_eq!(pack, Some("pack"));
        assert_eq!(kit, Kit::Standard);
        // pack falhou ou não existe: mod instalado entra
        let installed = Kit::Mod(PathBuf::from("instalado.rbm"));
        for fetched in [Some(Err("sem rede".to_string())), None] {
            let (pack, kit) = kit_priority::<&str>(fetched, || installed.clone());
            assert_eq!(pack, None);
            assert_eq!(kit, installed);
        }
        // nenhum dos dois: Standard
        let (pack, kit) = kit_priority::<&str>(Some(Err("sem rede".to_string())), || Kit::Standard);
        assert_eq!(pack, None);
        assert_eq!(kit, Kit::Standard);
    }

    #[test]
    fn fold_first_then_lowercase_first() {
        assert_eq!(sorted(&["ac", "Ab"]), ["Ab", "ac"]);
        assert_eq!(sorted(&["ABC", "Abc", "abc"]), ["abc", "Abc", "ABC"]);
        // the first difference in case decides, not the count of lowercase letters
        assert_eq!(sorted(&["aBc", "Abc", "abC"]), ["abC", "aBc", "Abc"]);
    }

    #[test]
    fn non_letters_keep_their_byte_order() {
        // digits and '[' (0x5B) and '_' (0x5F) are below the folded letters
        assert_eq!(
            sorted(&["beta", "_x", "Zed", "1a", "[b"]),
            ["1a", "[b", "_x", "beta", "Zed"]
        );
        // no Unicode folding: a non-ASCII letter is above every ASCII one
        assert_eq!(sorted(&["\u{e9}a", "za"]), ["za", "\u{e9}a"]);
    }
}
