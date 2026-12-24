//! The window: draws the panel with the current skin at the displayed size and runs the
//! original's interaction (docs/ui_spec.md section 2) on the [`Panel`] model through the one
//! controller (`controller`, task-266).
//!
//! Rendering follows decision task-040: every part is an `egui::Image` of its SVG, rasterized as
//! egui_extras' SVG loader does it (usvg + resvg) at the displayed size in physical pixels; a
//! scale change gives a new, crisp raster. The panel keeps its aspect ratio (624 x 776: the
//! original's 624 x 546 plus the fork's 3-M4T1C row and the top effects strip); the
//! space around it is the desk of `backdrop` (task-179), on a taller window above
//! and below the panel: the panel is never stretched to fill the height, so the
//! instruments keep their proportions at any window shape (the mobile fit).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use orb_engine::samples::SampleSet;

use egui::{
    self, Color32, Image, Pos2, Rect, Ui, Vec2, emath::GuiRounding,
    text_selection::LabelSelectionState,
};

use crate::art;
use crate::browser::{Browser, Mode, Poll};
use crate::document::Document;
use crate::keys::KeyMode;
use crate::layout::{PANEL_H, PANEL_W};
use crate::link::Link;
use crate::logo_anim;
use crate::menu::{Cmd, Job, MENU_H, ModEntry, Then};
use crate::model::Panel;
use crate::settings::Settings;
use crate::shortcuts;
use crate::skin::{Frame, Layout, Skin};

/// Where the panel is on screen: the point of the panel's origin and points per panel pixel
/// (per skin unit, for a skin whose units are not the panel's pixels).
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub origin: Pos2,
    pub scale: f32,
}

/// The desk around a focused module (points): the focus fit leaves this margin on every side
/// of the module, so the module never touches the screen's edge. The fit used to fill the
/// whole area edge to edge; on a phone the canvas starts in from the screen's left edge (the
/// display cutout in landscape, Chrome's viewport fit), so the module came out shifted right
/// with its MIX column flush against — and past — the screen's right edge, its knobs cut.
/// The margin absorbs the inset and the rounding, in portrait and landscape, and the fit
/// stays uniform, so the module never deforms.
pub const FOCUS_MARGIN: f32 = 16.0;

/// A tap: press to release at most this long and this far (points); a
/// double-tap: two taps at most this far apart in time and place. Wider
/// than egui's mouse double-click (0.3 s), for a finger (Elton 20/12).
pub const TAP_MAX_S: f64 = 0.4;
pub const TAP_MAX_DIST: f32 = 24.0;
pub const DOUBLE_TAP_S: f64 = 0.45;
pub const DOUBLE_TAP_DIST: f32 = 48.0;

/// The desk around a single-machine plugin's row (points): much less than
/// the standalone focus mode's [`FOCUS_MARGIN`], so the single's header
/// (menu bar, transport strip and desk) is a smaller share of its window
/// and no empty desk frames the instrument. The editor's window
/// (`orb_plugin::editor::single_size`) is sized with this margin, so the
/// row and its transport still fit at 1:1.
pub const SINGLE_MARGIN: f32 = 6.0;

/// The desk around the whole rack (points): the rack fit
/// ([`View::fit_size_margined`]) leaves this margin on every side, so the
/// panel never touches the window's edge — the bottom row (the RBR 707,
/// its ORG sliders included) used to sit flush with the bottom, and the
/// origin's snap to whole pixels could push it up to half a point past
/// the edge, cutting the sliders. The plugin keeps its own margins
/// (`embed::panel_area`, the host window's exact fit; messages float
/// over it) and the focus mode its larger [`FOCUS_MARGIN`]; both share
/// the no-cut clamp of
/// [`View::fit_size`].
pub const PANEL_MARGIN: f32 = 8.0;

/// The floating status pill's height (points): it overlays the skin's
/// bottom edge and reserves nothing (`rack_areas`).
pub const STATUS_H: f32 = 22.0;

/// The areas `App::show` fits and paints in, for a window `win`: the
/// desk area (`avail`, below the menu bar when `menu`) and the panel's
/// fit area. Messages are FLOATING overlays (Elton 14/12): the status
/// pill and the error banner draw over the skin and reserve no strip,
/// so showing or closing one never moves or resizes the interface —
/// `status`/`banner` are accepted only so callers/tests state what is
/// showing; they change nothing.
pub fn rack_areas(
    win: Rect,
    menu: bool,
    plugin: bool,
    _status: bool,
    _banner: bool,
) -> (Rect, Rect) {
    let mut avail = win;
    if menu {
        avail.min.y += MENU_H;
    }
    let area = if plugin {
        crate::embed::panel_area(win)
    } else {
        avail
    };
    (avail, area)
}

impl View {
    /// The largest panel-shaped area centered in `avail`, snapped to whole pixels. An empty or
    /// inverted `avail` (a plugin window the host made shorter than the menu bar, task-234)
    /// gets a panel one point wide, so the scale stays positive and finite (`to_panel`
    /// divides by it).
    pub fn fit(avail: Rect, ppp: f32) -> Self {
        Self::fit_size(avail, ppp, Vec2::new(PANEL_W, PANEL_H))
    }

    /// [`View::fit`] for a skin of `size` units: the scale is points per skin unit.
    /// The size is the panel's: the scale is the same on both axes, so the panel
    /// never deforms, and the leftover space is the desk around it. The origin
    /// snaps to whole pixels and then clamps inside `avail`, so the snap can
    /// never push the panel past an edge (the vertical fit cutting the 707's
    /// sliders at exact-fit heights): at any size the whole panel is inside
    /// the area it was fitted in, whenever the area can hold it at all.
    pub fn fit_size(avail: Rect, ppp: f32, size: Vec2) -> Self {
        let scale = (avail.width() / size.x)
            .min(avail.height() / size.y)
            .max(1.0 / size.x);
        let on_screen = size * scale;
        let snapped = (avail.center() - on_screen / 2.0).round_to_pixels(ppp);
        // the clamp range inverts when the area is smaller than the panel
        // (the degenerate plugin window): then the snapped origin stands
        let origin = Pos2::new(
            snapped.x.clamp(
                avail.min.x.min(avail.max.x - on_screen.x),
                avail.min.x.max(avail.max.x - on_screen.x),
            ),
            snapped.y.clamp(
                avail.min.y.min(avail.max.y - on_screen.y),
                avail.min.y.max(avail.max.y - on_screen.y),
            ),
        );
        Self { origin, scale }
    }

    /// [`View::fit_size`] with the desk margin ([`PANEL_MARGIN`]) around the
    /// panel: the rack's fit in the standalone, the web page and the Live PA
    /// (the plugin's area already carries its margins, `embed::panel_area`).
    /// A tiny area keeps a proportional margin instead of none, so the panel
    /// still never touches the edge.
    pub fn fit_size_margined(avail: Rect, ppp: f32, size: Vec2) -> Self {
        let margin = PANEL_MARGIN
            .min(avail.width() / 8.0)
            .min(avail.height() / 8.0)
            .max(0.0);
        Self::fit_size(avail.shrink(margin), ppp, size)
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.origin + Vec2::new(x, y) * self.scale,
            Vec2::new(w, h) * self.scale,
        )
    }

    /// Screen point to panel pixels.
    pub fn to_panel(&self, p: Pos2) -> Pos2 {
        ((p - self.origin) / self.scale).to_pos2()
    }
}

/// The top-left corner that centers a block of `size` (a text galley, wrapped lines included)
/// in `r`, horizontally and vertically (the mod name in the 808's mod window).
pub fn centered_in(r: Rect, size: Vec2) -> Pos2 {
    Pos2::new(r.center().x - size.x / 2.0, r.center().y - size.y / 2.0)
}

/// The time between two frames while the engine's side of the panel moves (task-153): 30 per
/// second, enough for the meters and the running lights (a sixteenth at 200 BPM is 75 ms).
pub const METER_FRAME: Duration = Duration::from_millis(33);

/// Where to save a screenshot and quit (`--screenshot`).
pub struct Shot {
    pub path: PathBuf,
    pub frames: u32,
    requested: bool,
}

impl Shot {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            frames: 0,
            requested: false,
        }
    }
}

/// The focused skin's cache: its base skin, the row, the focused skin.
/// The last key element: whether the skin is the single's (with transport) or the focus mode's.
type FocusCached = (Arc<dyn Skin>, usize, bool, Arc<dyn Skin>);

/// A sample file read + decoded on a worker: (name, format, bytes, wave).
#[cfg(not(target_arch = "wasm32"))]
type SamplerFileRx = std::sync::mpsc::Receiver<
    Result<
        (
            String,
            String,
            std::sync::Arc<Vec<u8>>,
            orb_engine::studio::audio_file::Wave,
        ),
        String,
    >,
>;

pub struct App {
    pub panel: Panel,
    /// The player the panel drives (task-045); without one the model's events pile up in
    /// `Panel::events`.
    pub link: Option<Link>,
    /// The drum samples of the kit "Standard ReBirth" (`rbm::standard::builtin_samples`, the
    /// embedded standard mod's; None: silent drum machines). A mod's samples are laid over the
    /// built-in kit.
    pub samples: Option<Arc<SampleSet>>,
    /// The folders of the file browser (task-046).
    pub settings: Settings,
    /// The open file browser, if any (`open_browser`).
    browser: Option<Browser>,
    /// The open song: its file, its mod, whether it has unsaved changes (task-047).
    pub doc: Document,
    /// The open song's modular rack (Fase 0 / T9.1): the module list from its `RACK`
    /// chunk, empty for the fixed rack. The settings box carries it to the engine; the
    /// save writes it back through [`crate::document::compose`].
    pub modules: Vec<orb_engine::rack::ModuleSpec>,
    /// The Master Rack's bitcrusher settings of the session (best-of-three
    /// P0-7): the settings box carries them to the engine; the save writes
    /// them back through [`crate::document::compose`] (`BCSH` chunk). Off by
    /// default, so an old song loads and sounds as before.
    pub bitcrush: orb_engine::bitcrush::BitcrushSettings,
    /// The mastering suite's settings of the session: the master bus, the
    /// machine strips and the voice strips. The settings box carries them to
    /// the engine; the save writes them back through
    /// [`crate::document::compose`] (`MBUS`/`MSTR`/`VSTR` chunks). All off by
    /// default, so an old song loads and sounds as before.
    pub master_bus: orb_engine::mastering::MasterBusSettings,
    pub machine_strips: orb_engine::mastering::MachineStripSettings,
    pub voice_strips: orb_engine::mastering::VoiceStripSettings,
    /// The Master Rack front layer of the session (MRCK chunk), off
    /// by default: Trim/Sub Clean/EQ6/Stereo/Vinyl before the BCSH
    /// and the master bus (concept Danubio/deenbee, GPL-3.0).
    pub master_rack: orb_engine::master_rack::MasterRackSettings,
    /// The online library preset the master bus came from (saved in the
    /// MBUS chunk's name); empty otherwise.
    pub master_preset_name: String,
    /// The 303 whose GENERATE menu is open (the ORB-338X clone's RNDM button).
    /// None: no menu open.
    pub generate_open: Option<usize>,
    /// The rack the runtime skin was last built for (Module 5, Passo 1): when it
    /// differs from `modules`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    rack_layout: Vec<orb_engine::rack::ModuleSpec>,
    /// The module bands of the last built runtime skin (Module 5, Passo 2): the
    /// rack menu's hit areas, in rack order. Empty in the classic skins (no bands)
    /// and with no modules.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_bands: Vec<crate::rack_layout::Band>,
    /// The next module id to hand out (Module 5, Passo 2): one past the highest
    /// id in the rack, so a removed module's id is never reused in the session.
    #[cfg(feature = "rack-modular")]
    next_module_id: u32,
    /// The target of the rack menu open now (Module 5, Passo 2): which fixed row
    /// or module the background was right-clicked on; None on empty rack space,
    /// which opens no menu (the rack is fixed: no Add instrument menu).
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_menu_target: Option<crate::rack_menu::MenuTarget>,
    /// The module a browser opened for Load mod/kit is choosing for (Module 5,
    /// Passo 2): None is the song's own kit (`use_kit`). Cleared when the browser
    /// answers or is cancelled.
    #[cfg(feature = "rack-modular")]
    pub(crate) kit_target: Option<u32>,
    /// Where the rack menu drew each item last (Module 5, Passo 2): the tests'
    /// click targets, like `browser_hit`. Cleared at the start of every frame.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_menu_hits: std::collections::HashMap<String, egui::Rect>,
    /// The collapsed rows and modules of the session (Module 5, Passo 3): a
    /// collapsed row shows only its 24 px bar. Session-only: it never reaches
    /// the `.rbse`, and a song load clears it.
    #[cfg(feature = "rack-modular")]
    pub(crate) collapsed: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The collapse set the runtime skin was last built for (Module 5, Passo 3):
    /// when it differs from `collapsed`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    collapsed_layout: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The owners with a dedicated FX rack in the session (Module 5, Passo 5):
    /// their instrument sounds through its own PCF/Delay/Dist/Comp before the
    /// Master. Persists in the `.rbse` (`RACK` for modules, `RFXD` for the fixed
    /// rack); the panel's `fx_*`/`s3m_*` controls carry the settings.
    #[cfg(feature = "rack-modular")]
    pub(crate) dedicated_fx: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The dedicated set the runtime skin was last built for (Module 5, Passo 5):
    /// when it differs from `dedicated_fx`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    dedicated_layout: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The dedicated FX bands of the last built runtime skin (Module 5, Passo 5):
    /// the rack menu's hit areas, in rack order. Empty in the classic skins (no bands)
    /// and with no dedicated racks.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_fx_bands: Vec<crate::rack_layout::FxBand>,
    /// The owner whose dedicated FX rack window is open (Elton, 20/12/2026):
    /// adding a rack opens it; the row menu's button reopens it.
    #[cfg(feature = "rack-modular")]
    pub(crate) dedicated_open: Option<crate::rack_layout::Owner>,
    /// Whether a song has settled yet; until then the "previous kit" of the startup sound's
    /// rule is none and the first song's mod plays (task-099).
    pub(crate) settled: bool,
    /// Os erros não fechados: o primeiro está no banner (`App::error_banner_ui`),
    /// o resto espera na fila.
    pub errors: std::collections::VecDeque<String>,
    /// Por tipo de erro repetido (`App::notify`): quantas vezes veio e o
    /// texto que está no banner, para atualizar no lugar sem empilhar.
    pub(crate) notified: std::collections::HashMap<String, (u32, String)>,
    /// The audio stream's health (None: no stream), checked every frame: a lost device or a
    /// stall is reported once (`App::check_audio`), as in `orb-play` (task-139).
    #[cfg(not(target_arch = "wasm32"))]
    pub audio_health: Option<orb_player::output::Health>,
    /// The owner of the output stream (the standalone app; `None` in a plugin, in the tests
    /// and in the demo): the Audio Output window drives it and `App::check_audio` polls it.
    #[cfg(not(target_arch = "wasm32"))]
    pub audio: Option<orb_player::control::Controller>,
    /// The MIDI runtime: input/output ports and the router (Standard Mapping + MIDI Clock). The
    /// standalone app configures it from `settings.midi`; `None` in the demo and the tests.
    #[cfg(not(target_arch = "wasm32"))]
    pub midi: Option<crate::midi::MidiRuntime>,
    audio_reported: bool,
    /// Os erros da ação em curso, mostrados num banner só no fim (`App::action`).
    pub(crate) batch: Option<Vec<String>>,
    /// Onde o Fechar do banner foi desenhado por último.
    pub(crate) error_close: Option<Rect>,
    /// Onde o banner inteiro foi desenhado por último.
    pub(crate) error_banner: Option<Rect>,
    /// Onde o Copiar do banner foi desenhado por último.
    pub(crate) error_copy: Option<Rect>,
    /// Onde o texto do banner foi desenhado por último.
    pub(crate) error_text: Option<Rect>,
    /// What was done, shown at the bottom of the window ("Saved ...").
    pub status: Option<String>,
    /// Where the floating status pill was drawn last (tests).
    pub(crate) status_rect: Option<Rect>,
    /// The status text last drawn and when it first appeared: a
    /// click dismisses the pill only after a grace period, never
    /// the release of the very tap that created it (choosing a
    /// kit set "Carregando…" and lifting the finger erased it in
    /// the same gesture — "nada aparece", Elton 16/12 22:56).
    pub(crate) status_seen: Option<(String, f64)>,
    /// The live MIDI output's status line as last put on `status` (a plugin's
    /// editor): it returns under the panel's own messages while the output is on,
    /// and leaves with it when it turns off.
    pub(crate) midi_out_status: Option<String>,
    /// Where a direct paste reads the clipboard text from (task-287): a memory clipboard until
    /// the standalone binary and the plugin's editor switch it to the system's.
    pub clipboard: crate::clipboard::Clipboard,
    /// The JSON Edit > Copy Pattern or Cut Pattern took, for the system clipboard at the end of
    /// the frame.
    pub(crate) clip_text: Option<String>,
    /// What Edit > Undo puts back (`App::undo`).
    pub(crate) undo: Option<crate::menu::Undo>,
    /// The 303 pattern editors' windows, by 303 (Edit > 303-1 and 303-2 Pattern Editor...,
    /// tasks 274 and 290).
    pub(crate) editors: [crate::pattern_editor::Editor; 2],
    /// The GENERATE menu (RNDM, ORB-338X port): its open scale/key list.
    /// Session-only; the settings persist in the `RGEN` chunk.
    pub(crate) generate_list: Option<crate::generate::List>,
    /// The GENERATE menu's scale and key note of both 303s (303 2 only what fits 303 1).
    pub(crate) scale_keys: crate::scale::ScaleKeys,
    /// The GENERATE menu's chosen buttons, indexed by row (`Op`), synth, button; and
    /// whether each row's action ran with the buttons chosen now (its name green).
    pub(crate) op_sel: [[[bool; 5]; 2]; 3],
    pub(crate) op_done: [[bool; 2]; 3],
    /// Whether GENERATE has run on each synth (ALTER and SHIFT wait for it).
    pub(crate) generated: [bool; 2],
    /// The GENERATE menu's UNDO and REDO steps, per synth: the pattern number and its
    /// steps before the change. Session-only.
    pub(crate) gen_undo: [Vec<(u8, [crate::model::Step303; 16])>; 2],
    pub(crate) gen_redo: [Vec<(u8, [crate::model::Step303; 16])>; 2],
    /// The GENERATE menu's random numbers (the crate's `Rng`, shared, not a second one).
    pub(crate) rng: crate::rng::Rng,
    /// The `.rbsx` settings the Reborn does not own yet (LFO, sub, limit, the effects
    /// slots, SOLO/MUTE, FLIP, lanes): the `OGEN` chunk's version and its lines, kept
    /// verbatim for the round-trip back to ORB-338X. `None` for a song that had no
    /// chunk.
    pub(crate) ogen: Option<crate::rbsx::Ogen>,
    /// The pattern editor that has the focus, by its row (0 and 1 the 303s' editors, 2 the
    /// 808's, 3 the 909's): the one last opened or pressed on, until a press on the panel or its
    /// window closes (task-290). The Edit menu's pattern commands act on its pattern
    /// (`App::pattern_target`).
    pub(crate) editor_focus: Option<usize>,
    /// The drum pattern editors' windows, by `drum_editor::Machine::index` (Edit > 808 and 909
    /// Pattern Editor..., tasks 280 and 281).
    pub(crate) drum_editors:
        [crate::drum_editor::DrumEditor; crate::drum_editor::Machine::ALL.len()],
    /// Where the Edit menu drew its items last, and whether each was enabled
    /// (`App::edit_item`).
    pub(crate) edit_items: Vec<(&'static str, Rect, bool)>,
    /// The Options menu's keyboard mode (Ctrl/Cmd+F / +G).
    pub key_mode: KeyMode,
    /// Whether the window draws the menu bar (the window of OpenRB-338 does; the headless tests
    /// of the panel at 1:1 do not).
    pub menu: bool,
    /// Touch pan/zoom of the whole panel (Android native): pinch 1x-4x,
    /// two-finger drag, double-tap the background back to the framed panel.
    /// Design after KazMace/afterbirth-km41 (GPL-3.0), adapted to our skins.
    pub pan_zoom: bool,
    pub(crate) pan: Vec2,
    pub zoom: Option<f32>,
    /// The focused row's own pan/zoom on touch, so entering focus does
    /// not disturb the rack's framing (and vice versa).
    pub(crate) focus_pan: Vec2,
    pub(crate) focus_zoom: Option<f32>,
    /// Whether each touch zoom is the derived cover framing (not the
    /// whole-rack fit or a pinch the user chose), and the area it was
    /// derived for. Android can report a settling surface size before
    /// the final portrait area; a cover multiple from that first area
    /// left the rack centered with empty desk in Elton's 21/12 prints.
    /// When the area's aspect changes, only a cover framing is derived
    /// again -- an intentional whole-rack/pinch framing stands.
    pub(crate) pan_zoom_cover: bool,
    pub(crate) focus_cover: bool,
    pub(crate) pan_zoom_avail: Option<Vec2>,
    pub(crate) focus_avail: Option<Vec2>,
    /// Last orientation the touch view framed: rotating the phone
    /// re-frames to cover instead of keeping the other orientation's zoom.
    pub(crate) pan_zoom_landscape: Option<bool>,
    pub(crate) pinching: bool,
    /// Double-tap detection of our own (Elton 20/12: egui's 0.3 s double-click
    /// is too tight for a finger, and its background response stole the
    /// gesture from the focus mode): the press a tap may start from, the
    /// last completed tap, and this frame's double-tap, if any.
    tap_down: Option<(f64, Pos2)>,
    last_tap: Option<(f64, Pos2)>,
    double_tap: Option<Pos2>,
    /// The rack view of the last frame drawn, so a double-tap is judged
    /// against the framing the finger actually saw, before any zoom toggle.
    last_rack_view: Option<View>,
    /// Menu Live PA > Abrir: host switches same window/process to internal
    /// Live PA. Never spawn sibling binary/page (Elton, 16/12: /system/bin).
    pub live_pa_requested: bool,
    pub(crate) prompt: Option<Then>,
    /// The question of Edit > Initialize Song from Pattern Mode is open
    /// ([`App::init_song_ui`]).
    pub(crate) confirm_init: bool,
    /// The unsaved-changes prompt's rectangle as last drawn (for tests).
    pub(crate) prompt_rect: Option<Rect>,
    pub(crate) after_save: Option<Then>,
    pub(crate) export: Option<Job>,
    /// The converted MIDI bytes waiting for the Export MIDI browser's answer
    /// (`App::convert_full_midi`): taken by `App::export_midi_to`, dropped when
    /// the browser is cancelled.
    pub(crate) midi_export: Option<Vec<u8>>,
    pub(crate) mod_list: Option<Result<Vec<ModEntry>, String>>,
    /// Whether a mod file has a `Demo.rbs`, for the file last asked (the Mods menu's item).
    pub(crate) demo_cache: Option<(PathBuf, bool)>,
    /// The splash picture of the kit last shown in the 808's mod window (`App::mod_view`).
    pub(crate) splash: Option<(orb_cli::mods::Kit, Option<egui::TextureHandle>)>,
    /// The embedded standard mod's splash picture, which the 808's mod window shows for a kit
    /// that has none (task-309); loaded once.
    standard_splash: Option<Option<egui::TextureHandle>>,
    /// Whether the File > Info window is open (`App::info_ui`).
    pub(crate) info_open: bool,
    /// The number of the info window's opens; it is in the window's id, so that each open
    /// starts with no stored place and egui centers it (`App::info_ui`).
    pub(crate) info_serial: u32,
    /// Whether the Help > About window is open, and the number of its opens (its id, as
    /// `info_serial`; `App::about_ui`).
    pub(crate) about_open: bool,
    pub(crate) about_serial: u32,
    /// Whether the logo plays its startup animation (task-114): the panel once, from the first
    /// frame it is drawn, and the About window at each open. Off by default, so the headless
    /// tests and `--screenshot` see the final state; `enable_logo_anim` turns it on.
    pub logo_anim: bool,
    /// The egui time the panel's animation started at, and the About window's (None until its
    /// first frame after the open).
    pub(crate) logo_start: Option<f64>,
    pub(crate) about_start: Option<f64>,
    pub(crate) about_start_due: bool,
    /// The Mods > Info window (task-106): open, the number of its opens (its id), the file
    /// details of the kit shown and what it drew of the splash last.
    pub(crate) mod_info_open: bool,
    pub(crate) mod_info_serial: u32,
    pub(crate) mod_details: Option<crate::mod_info::Cached>,
    pub(crate) mod_info_shown: Option<crate::mod_info::SplashShown>,
    /// The Options > Audio Output window (task-191): open, the number of its opens (its id)
    /// and what it knows of the drivers and devices (`App::audio_ui`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_open: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_serial: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_ui: crate::audio_window::AudioUi,
    /// The same for the Options > MIDI window (`App::midi_ui`, task-195).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) midi_open: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) midi_serial: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) midi_ui: crate::midi_window::MidiUi,
    /// The Options > Master window (best-of-three P0-7/P0-8): open, and the number
    /// of its opens (its id). The Master Rack's home until its skinned panel (P0-2)
    /// exists.
    pub(crate) master_open: bool,
    pub(crate) master_serial: u32,
    /// O download de preset online em andamento (token da biblioteca) e
    /// o último erro dele, mostrado na janela Master em PT.
    pub(crate) preset_download: Option<u64>,
    pub(crate) preset_error: Option<String>,
    /// The same for the Help > Keyboard Shortcuts window (`App::key_help_ui`).
    pub(crate) key_help_open: bool,
    pub(crate) key_help_serial: u32,
    /// The same for the plugin's Help > Plugin Usage window (`App::plugin_usage_ui`, task-221).
    pub(crate) plugin_usage_open: bool,
    pub(crate) plugin_usage_serial: u32,
    /// The same for the plugin's Options > Output Routing window (`App::routing_ui`, task-300).
    pub(crate) routing_open: bool,
    pub(crate) routing_serial: u32,
    /// Options > Controladora: scanner/test/generator window.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) controller_open: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) controller_serial: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) controller_ui: crate::controller_window::ControllerUi,
    /// The ids of the open windows whose command was chosen again: they come to the front at the
    /// end of the frame (`App::raise_window`, task-283).
    pub(crate) to_front: Vec<egui::Id>,
    /// The classic-family skin last shown with View > Classic or View > Classic Modern:
    /// made once, it no longer follows the kit (the classic skins are one set each now,
    /// not the kit's bitmaps). During a fade out of a classic theme it is the source skin
    /// until the fade ends.
    classic: Option<Arc<crate::skin::svg::SvgSkin>>,
    /// A premium Modern-rack skin (Grafite/Creme) is on (startup/switch applied it).
    premium_on: bool,
    /// A non-default finish (grain/wood) skin is on: apply_theme
    /// keeps replacing it until the finish returns to default, so a
    /// test's own Modern skin is never overridden at default finish.
    finish_on: bool,
    /// Last (theme, grain, hue, wood) applied: a change rebuilds
    /// the modular rack skin with the new finish parts.
    finish_key: Option<(
        crate::settings::Theme,
        crate::settings::GrainTone,
        i32,
        crate::settings::WoodBorder,
    )>,
    /// What the info window drew last (`App::info_shown`).
    pub(crate) info_shown: Option<crate::info::SongInfo>,
    pub(crate) events_seen: usize,
    pub(crate) allow_close: bool,
    /// The window title last sent (`App::update_title`).
    pub title: String,
    /// The computer keys that are down (`controller`).
    pub(crate) holds: Vec<crate::controller::Hold>,
    /// The look of the main window's panel (task-266): the modern skin unless set.
    skin: Arc<dyn Skin>,
    /// The row open alone in the focus mode (None: the whole rack): set by a double-click
    /// on a row, cleared by a double-click again or the back button. Session-only: the
    /// rack, the song and the row focus are untouched.
    pub focus: Option<usize>,
    /// Whether the focus mode is pinned on one row (a single-machine plugin's row,
    /// Fase 1b): the back button is hidden and nothing leaves the focus.
    pub focus_pinned: bool,
    /// The focused skin of the last frame, by its base skin and row.
    focus_cached: Option<FocusCached>,
    /// Where the focus mode's back button was drawn last (None: not in focus mode).
    pub focus_back: Option<Rect>,
    /// The crossfade between the skins in progress (task-268) and the classic overlay's alpha
    /// of the last frame (1 with the classic skin alone, 0 with the modern one alone).
    fade: Option<crate::skin::fade::Fade>,
    overlay_alpha: f32,
    /// The size of the splash picture the last frame gave the skins (for tests).
    splash_in_frame: Option<[usize; 2]>,
    shot: Option<Shot>,
    /// `ORB_UI_FRAME_STATS=1`: the frame rate and cost, printed (`FrameStats`).
    pub frame_stats: Option<FrameStats>,
    /// The panel's pixels per panel pixel in the last frame, and the egui time until which a
    /// change of it counts as a resize in progress (`RESIZE_SETTLE_S`, task-179).
    last_px_scale: Option<f32>,
    resize_until: f64,
    /// The frames `show` has drawn.
    pub(crate) shown: u64,
    /// The plugin, when this is a plugin's editor (`App::embedded`, task-201).
    pub(crate) plugin: Option<crate::embed::Plugin>,
    /// The web page's `?debug-panic`: the next frame panics (`App::web_frame`, task-172).
    #[cfg(target_arch = "wasm32")]
    pub web_debug_panic: bool,
    /// The web page's `?debug-audio`: the status line shows the audio context's state and the
    /// recovery's events (`App::web_audio_frame`, task-329).
    #[cfg(target_arch = "wasm32")]
    pub web_debug_audio: bool,
    /// The open document's number: a new one each time a song replaces it (open, New, a drop,
    /// the start), not on a save. What is kept for one document is kept with its number.
    pub(crate) doc_serial: u64,
    /// The web page's song file: the document's number, its memory path and where the browser
    /// saves it (the file handle of `showSaveFilePicker`, or a download); Save writes there
    /// again only for that document at that path (task-172).
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_nav: crate::web::WebNav,
    /// The sample an import is carrying (lane, file name, format, original bytes):
    /// set when a LOAD starts, taken when its wave lands, so the panel's lane→sample
    /// map (the SMPL chunk's source) keeps the original bytes.
    pub(crate) sampler_import: Option<(usize, String, String, std::sync::Arc<Vec<u8>>)>,
    /// The lane a LOAD dialog is open for, and its decode worker's answer.
    pub(crate) sampler_decode: Option<(
        usize,
        std::sync::mpsc::Receiver<Result<orb_engine::studio::audio_file::Wave, String>>,
    )>,
    /// The lane a LOAD pick is open for (the web picker, or the Android
    /// in-app sample browser).
    pub(crate) sampler_pick_lane: Option<usize>,
    /// A chosen sample file being read + decoded off the UI thread
    /// (Android LOAD picker; reading a big file never blocks a frame).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) sampler_file: Option<(usize, SamplerFileRx)>,
    /// The web's Studio settings box went again once the audio runs (the boot's send rides
    /// a transport whose port only connects at the first gesture, which drops it).
    #[cfg(target_arch = "wasm32")]
    pub(crate) studio_booted: bool,
    /// Options > Radio Mode (task-338).
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_radio: crate::web::Radio,
    /// Radio mode of the standalone app (task-339).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) radio: crate::radio::Radio,
    /// The mod downloads of the standalone app (the unified installers).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mod_downloads: crate::mod_download::ModDownloads,
    /// Android: a drum-kit load resolving/composing/mastering off the UI
    /// thread (menu.rs `DrumKitApply`); the frame adopts it when it lands.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) drum_kit_apply: Option<crate::menu::DrumKitApply>,
    pub(crate) drum_kit_apply_token: u64,
    /// Web: pack de samples em voo (`menu::DrumPackPending`).
    #[cfg(target_arch = "wasm32")]
    pub(crate) drum_pack_pending: Option<crate::menu::DrumPackPending>,
    /// O pack aplicado agora em cada máquina (nome + slots crus):
    /// o export renderiza o kit que toca, não o Standard.
    pub(crate) drum_pack_current: [Option<crate::drum_kit_pack::PackAssignment>; 2],
    /// Android: the Mods-folder scan running off the UI thread.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mods_refresh: Option<crate::menu::ModsRefresh>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mods_refresh_token: u64,
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_target: Option<crate::document::SaveSlot<crate::web::SaveTarget>>,
    #[cfg(target_arch = "wasm32")]
    pub(crate) autosave_clock: crate::autosave::AutosaveClock,
    #[cfg(target_arch = "wasm32")]
    pub(crate) github_open: bool,
    #[cfg(target_arch = "wasm32")]
    pub(crate) github_form: crate::autosave::GithubForm,
    /// The 707 kit whose samples are on the lanes (the name a failed
    /// remote download reverts to).
    pub(crate) kit_applied: String,
    /// A remote 707 kit downloading: (token, name, previous kit name).
    pub(crate) kit_pending: Option<(u64, String, String)>,
    /// The kit whose restore (a saved song's kit, alternates missing)
    /// was already tried this session: a failed or alternate-less
    /// download is not retried every frame.
    pub(crate) kit_restore_tried: String,
    /// The kit index's failure was already told on the status line.
    pub(crate) kit_index_error_shown: bool,
    /// geração do índice de kits tratados já reaplicada (15/12)
    pub(crate) drum_kit_mastering_gen: u64,
    /// No background kit index (embedding and tests).
    pub(crate) kit_library_off: bool,
}

impl App {
    pub fn new(panel: Panel, shot: Option<Shot>) -> Self {
        let kit_applied = panel.sampler_kit_name().to_string();
        Self {
            panel,
            link: None,
            samples: None,
            settings: Settings::default(),
            browser: None,
            doc: Document::new(),
            modules: Vec::new(),
            bitcrush: Default::default(),
            master_bus: Default::default(),
            machine_strips: Default::default(),
            voice_strips: Default::default(),
            master_rack: Default::default(),
            master_preset_name: String::new(),
            generate_open: None,
            #[cfg(feature = "rack-modular")]
            rack_layout: Vec::new(),
            #[cfg(feature = "rack-modular")]
            rack_bands: Vec::new(),
            #[cfg(feature = "rack-modular")]
            next_module_id: 1,
            #[cfg(feature = "rack-modular")]
            rack_menu_target: None,
            #[cfg(feature = "rack-modular")]
            kit_target: None,
            #[cfg(feature = "rack-modular")]
            rack_menu_hits: Default::default(),
            #[cfg(feature = "rack-modular")]
            collapsed: Default::default(),
            #[cfg(feature = "rack-modular")]
            collapsed_layout: Default::default(),
            #[cfg(feature = "rack-modular")]
            dedicated_fx: Default::default(),
            #[cfg(feature = "rack-modular")]
            dedicated_layout: Default::default(),
            #[cfg(feature = "rack-modular")]
            rack_fx_bands: Vec::new(),
            #[cfg(feature = "rack-modular")]
            dedicated_open: None,
            settled: false,
            errors: Default::default(),
            notified: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            audio_health: None,
            #[cfg(not(target_arch = "wasm32"))]
            audio: None,
            #[cfg(not(target_arch = "wasm32"))]
            midi: None,
            audio_reported: false,
            batch: None,
            error_close: None,
            error_banner: None,
            error_copy: None,
            error_text: None,
            status: None,
            status_rect: None,
            status_seen: None,
            midi_out_status: None,
            clipboard: crate::clipboard::Clipboard::memory(),
            clip_text: None,
            undo: None,
            editors: [
                crate::pattern_editor::Editor::new(0),
                crate::pattern_editor::Editor::new(1),
            ],
            generate_list: None,
            scale_keys: Default::default(),
            op_sel: Default::default(),
            op_done: Default::default(),
            generated: [false; 2],
            gen_undo: Default::default(),
            gen_redo: Default::default(),
            rng: crate::rng::Rng::new(),
            ogen: None,
            editor_focus: None,
            sampler_import: None,
            sampler_decode: None,
            sampler_pick_lane: None,
            #[cfg(not(target_arch = "wasm32"))]
            sampler_file: None,
            #[cfg(target_arch = "wasm32")]
            studio_booted: false,
            drum_editors: Default::default(),
            edit_items: Vec::new(),
            key_mode: KeyMode::default(),
            menu: false,
            pan_zoom: false,
            pan: Vec2::ZERO,
            zoom: None,
            focus_pan: Vec2::ZERO,
            focus_zoom: None,
            pan_zoom_cover: false,
            focus_cover: false,
            pan_zoom_avail: None,
            focus_avail: None,
            pan_zoom_landscape: None,
            pinching: false,
            tap_down: None,
            last_tap: None,
            double_tap: None,
            last_rack_view: None,
            live_pa_requested: false,
            prompt: None,
            confirm_init: false,
            prompt_rect: None,
            after_save: None,
            export: None,
            midi_export: None,
            mod_list: None,
            demo_cache: None,
            splash: None,
            standard_splash: None,
            info_open: false,
            info_serial: 0,
            about_open: false,
            about_serial: 0,
            logo_anim: false,
            logo_start: None,
            about_start: None,
            about_start_due: false,
            mod_info_open: false,
            mod_info_serial: 0,
            mod_details: None,
            mod_info_shown: None,
            #[cfg(not(target_arch = "wasm32"))]
            audio_open: false,
            #[cfg(not(target_arch = "wasm32"))]
            audio_serial: 0,
            #[cfg(not(target_arch = "wasm32"))]
            audio_ui: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            midi_open: false,
            #[cfg(not(target_arch = "wasm32"))]
            midi_serial: 0,
            #[cfg(not(target_arch = "wasm32"))]
            midi_ui: Default::default(),
            key_help_open: false,
            key_help_serial: 0,
            master_open: false,
            master_serial: 0,
            preset_download: None,
            preset_error: None,
            plugin_usage_open: false,
            plugin_usage_serial: 0,
            routing_open: false,
            routing_serial: 0,
            #[cfg(not(target_arch = "wasm32"))]
            controller_open: false,
            #[cfg(not(target_arch = "wasm32"))]
            controller_serial: 0,
            #[cfg(not(target_arch = "wasm32"))]
            controller_ui: Default::default(),
            to_front: Vec::new(),
            classic: None,
            premium_on: false,
            finish_on: false,
            finish_key: None,
            info_shown: None,
            events_seen: 0,
            allow_close: false,
            title: String::new(),
            holds: Vec::new(),
            skin: crate::skin::svg::modern(),
            focus: None,
            focus_pinned: false,
            focus_cached: None,
            focus_back: None,
            fade: None,
            overlay_alpha: 0.0,
            splash_in_frame: None,
            shot,
            frame_stats: FrameStats::from_env(),
            last_px_scale: None,
            resize_until: f64::NEG_INFINITY,
            shown: 0,
            plugin: None,
            #[cfg(target_arch = "wasm32")]
            web_debug_panic: false,
            #[cfg(target_arch = "wasm32")]
            web_debug_audio: false,
            doc_serial: 0,
            #[cfg(target_arch = "wasm32")]
            web_target: None,
            #[cfg(target_arch = "wasm32")]
            autosave_clock: Default::default(),
            #[cfg(target_arch = "wasm32")]
            github_open: false,
            #[cfg(target_arch = "wasm32")]
            github_form: Default::default(),
            #[cfg(target_arch = "wasm32")]
            web_nav: Default::default(),
            #[cfg(target_arch = "wasm32")]
            web_radio: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            radio: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            mod_downloads: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            drum_kit_apply: None,
            drum_kit_apply_token: 0,
            #[cfg(target_arch = "wasm32")]
            drum_pack_pending: None,
            drum_pack_current: [None, None],
            #[cfg(not(target_arch = "wasm32"))]
            mods_refresh: None,
            #[cfg(not(target_arch = "wasm32"))]
            mods_refresh_token: 0,
            kit_applied,
            kit_pending: None,
            kit_restore_tried: String::new(),
            kit_index_error_shown: false,
            drum_kit_mastering_gen: 0,
            kit_library_off: false,
        }
    }

    /// For embedding and tests: no background kit-library index (the
    /// catalog then holds the embedded kits and "User" only).
    pub fn disable_kit_library(&mut self) {
        self.kit_library_off = true;
    }

    /// The open document's number: it changes whenever another
    /// song replaces the document, and only then.
    pub fn doc_serial(&self) -> u64 {
        self.doc_serial
    }

    /// Whether radio mode is on: the web page's `web_radio` (task-338), the
    /// standalone's `radio` (task-339).
    pub(crate) fn radio_on(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        return self.web_radio.on;
        #[cfg(not(target_arch = "wasm32"))]
        return self.radio.on;
    }

    /// The style the radio picks are filtered by (task-340): the web page's
    /// `web_radio`, the standalone's `radio`.
    pub(crate) fn radio_style(&self) -> crate::collection::Style {
        #[cfg(target_arch = "wasm32")]
        return self.web_radio.style;
        #[cfg(not(target_arch = "wasm32"))]
        return self.radio.style;
    }

    /// The styles the radio selector offers (task-340 fix): the index's
    /// `radio_styles`, computed when the index lands; every style while the
    /// collection is loading (the selector cannot know yet).
    pub(crate) fn radio_styles(&self) -> &[crate::collection::Style] {
        #[cfg(target_arch = "wasm32")]
        {
            if self.web_radio.available_styles.is_empty() {
                &crate::collection::Style::ALL
            } else {
                &self.web_radio.available_styles
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.radio.available_styles.is_empty() {
                &crate::collection::Style::ALL
            } else {
                &self.radio.available_styles
            }
        }
    }

    /// Sets the style the radio picks are filtered by (task-340). Session-only, like
    /// radio mode itself; turning radio mode off and on keeps it.
    pub(crate) fn set_radio_style(&mut self, style: crate::collection::Style) {
        #[cfg(target_arch = "wasm32")]
        {
            self.web_radio.style = style;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.radio.style = style;
        }
    }

    /// The skin the main window's panel is drawn with.
    pub fn skin(&self) -> &Arc<dyn Skin> {
        &self.skin
    }

    /// Draws the panel with `skin` from the next frame on; the same controller takes its
    /// input (task-266).
    pub fn set_skin(&mut self, skin: Arc<dyn Skin>) {
        self.skin = skin;
    }

    /// Opens or closes a 303's GENERATE menu (the ORB-338X clone's RNDM button).
    /// `synth`: the 303's index (0 or 1); anything else is ignored. The open
    /// scale/key list goes with the menu.
    pub fn toggle_generate(&mut self, synth: Option<usize>) {
        let Some(k) = synth.filter(|&k| k < 2) else {
            return;
        };
        self.generate_open = if self.generate_open == Some(k) {
            None
        } else {
            Some(k)
        };
        self.generate_list = None;
    }

    /// Duplicates the module `id` (Module 5): a copy with the next free id, right after
    /// the original in the rack. None: no such module.
    #[cfg(feature = "rack-modular")]
    pub fn duplicate_module(&mut self, id: u32) -> Option<u32> {
        let at = self.modules.iter().position(|m| m.id == id)?;
        let new_id = self.next_module_id;
        self.next_module_id += 1;
        let mut spec = self.modules[at].clone();
        spec.id = new_id;
        self.modules.insert(at + 1, spec);
        self.doc.modified = true;
        self.studio_start();
        Some(new_id)
    }

    /// Removes the module `id` from the rack (Module 5). False: no such module.
    #[cfg(feature = "rack-modular")]
    pub fn remove_module(&mut self, id: u32) -> bool {
        let before = self.modules.len();
        self.modules.retain(|m| m.id != id);
        let removed = self.modules.len() != before;
        if removed {
            // the satellite state goes with the module, so a re-added module with
            // the same id cannot inherit it: its collapse and its dedicated rack
            self.collapsed
                .remove(&crate::rack_layout::Owner::Module(id));
            self.dedicated_fx
                .remove(&crate::rack_layout::Owner::Module(id));
            self.doc.modified = true;
            self.studio_start();
        }
        removed
    }

    /// Whether the fixed row `row` is collapsed in the modern skin (Module 5,
    /// Passo 3): the classic skin keeps the fixed rack, so it never is.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn is_collapsed_row(&self, row: usize) -> bool {
        !self.theme().is_classic()
            && self
                .collapsed
                .contains(&crate::rack_layout::Owner::Fixed(row))
    }

    /// The owner of the module or fixed row a control's `section` belongs to
    /// (Module 5, Passo 3): the fixed machine sections first, else the module
    /// band with that section. A dedicated rack's sections (`fx_<owner>_<plate>`,
    /// the sampler's `s3m_dist`/`s3m_comp`) belong to their rack's owner. None:
    /// the control is not in a collapsible row.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn owner_for_section(&self, section: &str) -> Option<crate::rack_layout::Owner> {
        use crate::rack_layout::Owner;
        match section {
            "tb303_1" => Some(Owner::Fixed(0)),
            "tb303_2" => Some(Owner::Fixed(1)),
            "tr808" => Some(Owner::Fixed(2)),
            "tr909" => Some(Owner::Fixed(3)),
            "ondamoler" | "pattern_s3m" | "mixs3m" | "s3m_dist" | "s3m_comp" => {
                Some(Owner::Fixed(4))
            }
            _ if let Some(rest) = section.strip_prefix("fx_") => {
                // `fx_tb303_3_pcf` belongs to the `tb303_3` band's owner: the
                // plate is the last `_`-word of the section
                let owner_section = rest.rsplit_once('_').map(|(s, _)| s).unwrap_or(rest);
                self.owner_for_section(owner_section)
            }
            _ => self
                .rack_bands
                .iter()
                .find(|b| b.section == section)
                .map(|b| Owner::Module(b.id)),
        }
    }

    /// The nearest visible row to `row` (Module 5, Passo 3): above first, else
    /// below; None when every row is collapsed.
    #[cfg(feature = "rack-modular")]
    fn nearest_visible_row(&self, row: usize) -> Option<usize> {
        (0..row)
            .rev()
            .find(|r| !self.is_collapsed_row(*r))
            .or_else(|| (row + 1..crate::skin::ROW_COUNT).find(|r| !self.is_collapsed_row(*r)))
    }

    /// Collapses or expands a row or module (Module 5, Passo 3): the skin is
    /// rebuilt on the next frame. Session-only: the document is not modified,
    /// and the collapse never reaches the `.rbse`.
    #[cfg(feature = "rack-modular")]
    pub fn toggle_collapse(&mut self, owner: crate::rack_layout::Owner) {
        if !self.collapsed.remove(&owner) {
            self.collapsed.insert(owner);
        }
    }

    /// Adds or removes an owner's dedicated FX rack (Module 5, Passo 5): the skin
    /// is rebuilt on the next frame. Persists in the `.rbse` and marks the
    /// document modified; removing it returns the instrument to the Master.
    #[cfg(feature = "rack-modular")]
    pub fn toggle_dedicated_fx(&mut self, owner: crate::rack_layout::Owner) {
        if !self.dedicated_fx.remove(&owner) {
            self.dedicated_fx.insert(owner);
            // Adding a rack opens its window (Elton, 20/12/2026): in the
            // classic skins there is no band, so the rack must not land
            // invisible.
            self.dedicated_open = Some(owner);
        } else if self.dedicated_open == Some(owner) {
            self.dedicated_open = None;
        }
        self.doc.modified = true;
        self.studio_start();
    }

    /// Whether the owner has a dedicated FX rack (Module 5, Passo 5): the rack
    /// menu's label toggles on it.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn has_dedicated_fx(&self, owner: crate::rack_layout::Owner) -> bool {
        self.dedicated_fx.contains(&owner)
    }

    /// The machine section of the module `id` (Module 5, Passo 5): the same
    /// numbering `rack_layout::build` uses for its bands, so the dedicated rack's
    /// panel prefix (`fx_<section>`) matches the band even in the classic skins,
    /// where the bands are never built.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn module_section(&self, id: u32) -> Option<String> {
        use orb_engine::rack::ModuleKind;
        let (mut seen_303, mut seen_808, mut seen_909) = (0, 0, 0);
        for m in &self.modules {
            let section = match m.kind {
                ModuleKind::Tb303 => {
                    seen_303 += 1;
                    format!("tb303_{}", 2 + seen_303)
                }
                ModuleKind::Tr808 => {
                    seen_808 += 1;
                    format!("tr808_{}", 1 + seen_808)
                }
                ModuleKind::Tr909 => {
                    seen_909 += 1;
                    format!("tr909_{}", 1 + seen_909)
                }
                _ => continue,
            };
            if m.id == id {
                return Some(section);
            }
        }
        None
    }

    /// The panel prefix of an owner's dedicated rack (Module 5, Passo 5):
    /// `fx_tb303_1`, `fx_tr808`, `fx_tb303_3` for a module, `s3m` for the sampler.
    /// None when the module is gone.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn dedicated_prefix(&self, owner: crate::rack_layout::Owner) -> Option<String> {
        use crate::rack_layout::Owner;
        Some(match owner {
            Owner::Fixed(0) => "fx_tb303_1".to_string(),
            Owner::Fixed(1) => "fx_tb303_2".to_string(),
            Owner::Fixed(2) => "fx_tr808".to_string(),
            Owner::Fixed(3) => "fx_tr909".to_string(),
            Owner::Fixed(4) => "s3m".to_string(),
            Owner::Module(id) => format!("fx_{}", self.module_section(id)?),
            // no row 5: a fixed owner is always one of the five rows
            Owner::Fixed(_) => return None,
        })
    }

    /// The dedicated racks of the session as chunk blocks, for the save (Module 5,
    /// Passo 5): one pair per owner in `dedicated_fx`, read from the panel. Fixed
    /// owners first, then modules by id, so the save is stable across frames.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn dedicated_pairs(&self) -> Vec<(crate::rack_layout::Owner, rbs::DedicatedFx)> {
        use crate::rack_layout::Owner;
        let mut pairs: Vec<(Owner, rbs::DedicatedFx)> = Vec::new();
        for owner in &self.dedicated_fx {
            if let Some(prefix) = self.dedicated_prefix(*owner) {
                pairs.push((*owner, self.panel.dedicated_fx(&prefix)));
            }
        }
        pairs.sort_by_key(|(owner, _)| match owner {
            Owner::Fixed(row) => *row as u32,
            Owner::Module(id) => 1000 + id,
        });
        pairs
    }

    /// The next module id after the rack changed (Module 5, Passo 2): one past the
    /// highest id in the rack. A song load calls it after the rack is set; a test
    /// does the same after pushing the modules a song already holds.
    #[cfg(feature = "rack-modular")]
    pub fn reset_next_module_id(&mut self) {
        self.next_module_id = self.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        // a reloaded rack starts expanded: the collapse is session-only
        self.collapsed.clear();
    }

    /// The modular rack's runtime skin (Module 5, Passo 1): when the rack changed, the
    /// modern skin is rebuilt from the base table plus one band per module, and the
    /// panel seeds the new controls' demo values. The classic skins have no module bands
    /// (their bitmaps cannot split), so they keep the fixed rack.
    #[cfg(feature = "rack-modular")]
    fn rebuild_rack_skin(&mut self) {
        if self.theme().is_classic()
            || (self.rack_layout == self.modules
                && self.collapsed_layout == self.collapsed
                && self.dedicated_layout == self.dedicated_fx)
        {
            return;
        }
        let rows = crate::layout::rows();
        let layout =
            crate::rack_layout::build(&rows, &self.modules, &self.collapsed, &self.dedicated_fx);
        let parts = crate::skin::svg::rack_parts_finish(
            self.theme() == crate::settings::Theme::GrafitePremium,
            self.settings.grain,
            self.settings.grain_hue,
            self.settings.wood,
        );
        if let Ok(skin) = crate::skin::svg::SvgSkin::from_rows(layout.rows, parts) {
            self.panel.ensure_controls(&skin.layout().controls);
            self.skin = Arc::new(skin);
            self.rack_layout = self.modules.clone();
            self.collapsed_layout = self.collapsed.clone();
            self.dedicated_layout = self.dedicated_fx.clone();
            self.rack_bands = layout.bands;
            self.rack_fx_bands = layout.fx_bands;
            // a collapsed row keeps no focus: the keyboard focus and the focus
            // mode move to the nearest visible row above, else below
            // (Module 5, Passo 3)
            if self
                .collapsed
                .contains(&crate::rack_layout::Owner::Fixed(self.panel.focus))
                && let Some(to) = self.nearest_visible_row(self.panel.focus)
            {
                self.panel.focus = to;
            }
            if let Some(f) = self.focus
                && self
                    .collapsed
                    .contains(&crate::rack_layout::Owner::Fixed(f))
                && let Some(to) = self.nearest_visible_row(f)
            {
                self.focus = Some(to);
            }
        }
    }

    /// The skin of only the row `row`, from the cache when the skin and the row are the
    /// last ones asked for (None: the skin does not focus).
    fn focus_skin(&mut self, skin: &Arc<dyn Skin>, row: usize) -> Option<Arc<dyn Skin>> {
        // a single-machine plugin (pinned focus in a plugin editor) gets its
        // compact transport strip back; the standalone focus mode does not
        let single = self.focus_pinned && self.is_plugin();
        if let Some((base, r, sg, s)) = &self.focus_cached
            && Arc::ptr_eq(base, skin)
            && *r == row
            && *sg == single
        {
            return Some(s.clone());
        }
        let s = if single {
            skin.single(row)
        } else {
            skin.focused(row)
        };
        self.focus_cached = s.clone().map(|s| (skin.clone(), row, single, s));
        s
    }

    /// Whether the panel now shows a single-machine plugin's row with its
    /// transport strip (pinned focus in a plugin editor): the plugin's mode
    /// selector, Bar display and LEDs then sit on the strip's plate, 16 points
    /// left of their rack places (`embed::plugin_ui`).
    pub(crate) fn single_transport(&self) -> bool {
        self.focus_pinned && self.focus.is_some() && self.is_plugin()
    }

    /// Cover zoom for touch (Android): the multiple of the fit scale at
    /// which the panel fills the whole area edge to edge, cropping only
    /// the overflow axis. Same scale on both axes, so the panel never
    /// deforms; the cropped part is reached by panning. This is how the
    /// ReBirth iPhone app resolved a square rack on a tall/wide phone:
    /// a scalable interface, double-tap a device to zoom in, pinch and
    /// two-finger drag to move (Engadget/RA reviews of ReBirth 1.1 iOS).
    fn cover_times(avail: Rect, size: Vec2, fit_scale: f32) -> f32 {
        ((avail.width() / size.x).max(avail.height() / size.y) / fit_scale).max(1.0)
    }

    /// Pan (in panel units) that centers the crop window on the panel.
    fn centered_pan(avail: Rect, size: Vec2, scale: f32) -> Vec2 {
        ((size - avail.size() / scale) / 2.0).max(Vec2::ZERO)
    }

    /// The zoom a touch view starts (or re-derives) at: the rack opens
    /// whole and centered (fit, Elton 24/12 -- opening cropped in cover
    /// hid the machines' edges), a cover framing the user chose is
    /// re-derived as cover after rotation/theme/aspect changes, and a
    /// focused instrument still opens covering the landscape screen.
    fn initial_zoom(focus: bool, cover_mode: bool, cover: f32) -> f32 {
        if focus || cover_mode { cover } else { 1.0 }
    }

    /// Whether panel point `q` is on a transport button (play, stop,
    /// rewind, fast forward): a double-tap there only activates the
    /// button, however many taps -- it never toggles the zoom (Elton
    /// 24/12). The rest of the transport bar is background and does.
    fn on_transport_button(layout: &Layout, q: Pos2) -> bool {
        layout.controls.iter().any(|c| {
            matches!(
                c.id.as_str(),
                "transport.play" | "transport.stop" | "transport.rewind" | "transport.ff"
            ) && c.contains(q)
        })
    }

    /// This frame's double-tap, from the raw pointer events: two short,
    /// nearly still primary taps within `DOUBLE_TAP_S` and
    /// `DOUBLE_TAP_DIST` points. A drag (pan), a long press or a pinch
    /// never counts: the release must land near its press, quickly.
    fn detect_double_tap(&mut self, ui: &Ui) {
        self.double_tap = None;
        let (time, events, multi) = ui.input(|i| {
            (
                i.time,
                i.events.clone(),
                i.multi_touch().is_some() || i.any_touches() && self.pinching,
            )
        });
        if multi {
            self.tap_down = None;
            self.last_tap = None;
            return;
        }
        for e in &events {
            let egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                ..
            } = e
            else {
                continue;
            };
            // Taps on a menu/window layer are not panel taps: choosing
            // View > Modern with two quick taps must not also read as
            // a background double-tap and toggle cover to the centered
            // whole rack.
            if ui
                .ctx()
                .layer_id_at(*pos)
                .is_some_and(|l| l != ui.layer_id())
            {
                self.tap_down = None;
                self.last_tap = None;
                continue;
            }
            if *pressed {
                self.tap_down = Some((time, *pos));
            } else if let Some((t0, p0)) = self.tap_down.take()
                && time - t0 <= TAP_MAX_S
                && p0.distance(*pos) <= TAP_MAX_DIST
            {
                if self.last_tap.is_some_and(|(t1, p1)| {
                    time - t1 <= DOUBLE_TAP_S && p1.distance(*pos) <= DOUBLE_TAP_DIST
                }) {
                    self.double_tap = Some(*pos);
                    self.last_tap = None;
                } else {
                    self.last_tap = Some((time, *pos));
                }
            }
        }
    }

    /// The row a double-tap at screen point `p` would focus, judged in
    /// `view`: the row's whole band across the panel (the MIX column
    /// included, not only the table's focus area), but not a control, a
    /// step strip or an instrument select -- those operate instead (the
    /// 909's steps cycle on rapid taps, a knob resets on double-click).
    /// `None` is the background: there the double-tap toggles the zoom.
    fn focus_row_at(
        &mut self,
        view: &View,
        layout: &Layout,
        skin: &Arc<dyn Skin>,
        p: Pos2,
    ) -> Option<usize> {
        let q = view.to_panel(p);
        if q.x < 0.0 || q.x > layout.size.x {
            return None;
        }
        // the row band: row_at knows the y cuts; widen its x to the panel
        let r = layout.row_at(Pos2::new(q.x.clamp(16.0, 525.0), q.y))?;
        #[cfg(feature = "rack-modular")]
        if self.is_collapsed_row(r) {
            return None;
        }
        if layout.controls.iter().any(|c| c.contains(q))
            || layout.strips.iter().any(|c| c.contains(q))
            || layout.selects.iter().any(|c| c.contains(q))
            || self.focus_skin(skin, r).is_none()
        {
            return None;
        }
        Some(r)
    }

    /// The touch view (Android): opens with the whole rack centered
    /// (fit, Elton 24/12: opening in cover cropped the machines).
    /// Pinch in further, drag the plate or two fingers to pan the
    /// crop, double-tap the background toggles cover <-> whole rack.
    /// Rotating the phone keeps the framing kind (cover re-derives,
    /// fit stays fit). `focus` keeps its own pan/zoom, opens covering
    /// the landscape screen and never toggles on double-tap (that
    /// leaves focus).
    /// After KazMace/afterbirth-km41's touch controls (GPL-3.0).
    fn pan_zoom_view(
        &mut self,
        ui: &mut Ui,
        avail: Rect,
        ppp: f32,
        size: Vec2,
        focus: bool,
        allow_double: bool,
    ) -> View {
        let fit = View::fit_size_margined(avail, ppp, size);
        let cover = Self::cover_times(avail, size, fit.scale);
        let zoom_max = (cover * 2.0).max(4.0);
        let landscape = avail.width() > avail.height();
        if self.pan_zoom_landscape != Some(landscape) {
            self.pan_zoom_landscape = Some(landscape);
            self.zoom = None;
            self.focus_zoom = None;
        }
        let (pan, zoom, cover_mode, last_avail) = if focus {
            (
                &mut self.focus_pan,
                &mut self.focus_zoom,
                &mut self.focus_cover,
                &mut self.focus_avail,
            )
        } else {
            (
                &mut self.pan,
                &mut self.zoom,
                &mut self.pan_zoom_cover,
                &mut self.pan_zoom_avail,
            )
        };
        // A cover multiple is only valid for the aspect it was derived
        // from. Android's first surface can settle from a squarer area
        // to the phone's portrait area without crossing the landscape
        // flag above; keeping that multiple framed the whole rack
        // centered over empty desk (Elton's Classic/Modern prints,
        // 21/12). Re-derive cover then, but never override a whole-rack
        // or pinch framing the user chose.
        let aspect = avail.width() / avail.height().max(1.0);
        if *cover_mode && last_avail.is_some_and(|a| (a.x / a.y.max(1.0) - aspect).abs() > 0.01) {
            *zoom = None;
        }
        *last_avail = Some(avail.size());
        if zoom.is_none() {
            // open whole and centered; only a chosen cover (or focus)
            // re-derives cover, crop centered on the panel
            let z = Self::initial_zoom(focus, *cover_mode, cover);
            *zoom = Some(z);
            *cover_mode = z > 1.0;
            *pan = Self::centered_pan(avail, size, fit.scale * z);
        }
        let bg = ui.interact(
            avail,
            egui::Id::unique(if focus { "focus_pan" } else { "panel_pan" }),
            egui::Sense::click_and_drag(),
        );
        // with a kit list open, a finger drag on it scrolls the list:
        // the rack must not pan along under it (Elton, 17/12 09:23)
        let kit_list_open = self.panel.drum_kit_list.is_some() || self.panel.sampler_kit_list;
        let (touch, any_touches) = ui.input(|i| (i.multi_touch(), i.any_touches()));
        self.pinching = touch.is_some() || (self.pinching && any_touches);
        let old = zoom.unwrap_or(cover);
        let slack = |s: f32| ((avail.size() - size * s) / 2.0).max(Vec2::ZERO);
        let old_scale = fit.scale * old;
        let old_origin = avail.min + slack(old_scale) - *pan * old_scale;
        let mut times = old;
        let mut anchor = None;
        if let Some(t) = &touch {
            times = (old * t.zoom_delta).clamp(1.0, zoom_max);
            anchor = Some(t.center_pos);
        } else if allow_double && !kit_list_open && self.double_tap.is_some() {
            // only a double-tap on the background reaches here: one on a
            // module is the focus mode's (decided in `show`, before this)
            times = if old > cover * 0.99 { 1.0 } else { cover };
            anchor = self.double_tap;
        }
        if times != old {
            *zoom = Some(times);
            *cover_mode = (times - cover).abs() <= cover * 0.01;
        }
        if times <= 1.0 {
            *pan = Vec2::ZERO;
            return fit;
        }
        let scale = fit.scale * times;
        if let Some(a) = anchor {
            let q = (a - old_origin) / old_scale;
            *pan = (avail.min + slack(scale) - (a - q * scale)) / scale;
        }
        if let Some(t) = &touch {
            *pan -= t.translation_delta / scale;
        } else if bg.dragged() && !self.pinching && !kit_list_open {
            *pan -= bg.drag_delta() / scale;
        }
        *pan = pan.clamp(Vec2::ZERO, (size - avail.size() / scale).max(Vec2::ZERO));
        View {
            origin: (avail.min + slack(scale) - *pan * scale).round_to_pixels(ppp),
            scale,
        }
    }

    /// The focus mode's double-click: in the rack, a double-click on a row's plate opens
    /// that row alone; in focus, any double-click closes it again (the back button does
    /// too). Only a skin that focuses opens it (the classic's bitmaps cannot split);
    /// a plugin never focuses, and neither does a frame with a browser or a prompt
    /// open (the error banner blocks nothing). A double-click on a control, a step strip or
    /// an instrument
    /// hit area operates it instead: the 909's steps cycle on rapid clicks, and that
    /// must not yank the row into focus. A double-click is also two clicks: the row
    /// takes the focus and the controls under it act as usual.
    fn focus_toggle(&mut self, ui: &Ui, view: &View, layout: &Layout, skin: &Arc<dyn Skin>) {
        if self.is_plugin()
            || self.browser.is_some()
            || self.asking()
            || self.panel.drum_kit_list.is_some()
            || self.panel.sampler_kit_list
        {
            return;
        }
        let Some(p) = self.double_tap else {
            return;
        };
        // A double-click on a window, a menu or any other layer over the panel is not the
        // panel's (task-235): the same guard as the row focus click.
        if ui.ctx().layer_id_at(p).is_some_and(|l| l != ui.layer_id()) {
            return;
        }
        if self.focus.is_some() {
            self.focus = None;
            return;
        }
        let p = view.to_panel(p);
        // a double-click on a lane pad LOADs a sample into that lane (the AC pad has
        // no lane, so it does nothing)
        if let Some(lane) = layout.controls.iter().find_map(|c| {
            if c.section == "ondamoler" && c.name().starts_with("lane") && c.contains(p) {
                let i: usize = c.name()["lane".len()..].parse().ok()?;
                let i = (i - 1).clamp(0, 11);
                (i > 0).then_some(i - 1)
            } else {
                None
            }
        }) {
            self.studio_load(lane);
            return;
        }
        // a collapsed row does not open in focus: its bar has no plate to
        // edit (`focus_row_at`); the whole row band is the target
        if let Some(r) = self.focus_row_at(view, layout, skin, self.double_tap.unwrap()) {
            self.focus = Some(r);
            // enter focus covering the screen again, not at the zoom
            // the last focus visit ended with
            self.focus_zoom = None;
        }
    }

    /// View > Classic / Classic Modern / Modern (task-267): draws the main window's panel
    /// with the modern, the classic or the classic-modern skin from the next frame on and
    /// saves the choice in the UI settings. Nothing in a plugin's editor, which has the
    /// modern skin only.
    pub fn set_theme(&mut self, theme: crate::settings::Theme) {
        if self.is_plugin() {
            return;
        }
        let changed = self.settings.theme != theme;
        if changed && self.pan_zoom {
            // Classic and Modern have different rack heights: a cover
            // multiple derived for one is not cover for the other.
            // Re-derive it on the next frame so alternating skins on
            // the phone fills the screen instead of centering the
            // whole rack over empty desk. A whole-rack/pinch framing
            // the user chose is kept.
            if self.pan_zoom_cover {
                self.zoom = None;
            }
            if self.focus_cover {
                self.focus_zoom = None;
            }
        }
        self.settings.set_theme(theme);
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
        // the input goes to the target skin from now on; the classic skin stays until the fade
        // to the modern one is over (`show`)
        if theme == crate::settings::Theme::Modern {
            self.skin = crate::skin::svg::modern();
            self.premium_on = false;
        }
        if theme == crate::settings::Theme::GrafitePremium {
            self.skin = crate::skin::svg::grafite_premium();
            self.premium_on = true;
        }
        if theme == crate::settings::Theme::CremePremium {
            self.skin = crate::skin::svg::creme_premium();
            self.premium_on = true;
        }
        self.apply_theme();
        // the theme switch drops the runtime skin: the next frame rebuilds it from
        // the rack and the collapse set, so a collapsed row stays collapsed across
        // the switch (Module 5, Passo 3)
        #[cfg(feature = "rack-modular")]
        if changed {
            self.rack_layout = Vec::new();
            self.collapsed_layout = Default::default();
        }
        if changed && self.classic.is_some() {
            let to = f32::from(theme.is_classic());
            self.fade = Some(crate::skin::fade::Fade::new(self.overlay_alpha, to));
        } else if !theme.is_classic() {
            self.classic = None;
        }
    }

    /// Whether the last frame's skins got the mod's splash picture.
    pub fn splash_in_frame(&self) -> bool {
        self.splash_in_frame.is_some()
    }

    /// The size in pixels of the picture the last frame's skins got (task-309).
    pub fn splash_in_frame_size(&self) -> Option<[usize; 2]> {
        self.splash_in_frame
    }

    /// The classic overlay's alpha of the last frame while a crossfade runs (task-268).
    pub fn fading(&self) -> Option<f32> {
        self.fade.map(|_| self.overlay_alpha)
    }

    /// The theme the main window shows: the settings' in the standalone app, Modern in a
    /// plugin's editor.
    pub fn theme(&self) -> crate::settings::Theme {
        if self.is_plugin() {
            crate::settings::Theme::Modern
        } else {
            self.settings.theme
        }
    }

    /// With a classic theme, its classic-family skin: the classic or the classic-modern
    /// one, made once and kept (it no longer follows the kit). The modern theme leaves
    /// the skin alone (a test may have set its own).
    pub(crate) fn apply_theme(&mut self) {
        // The finish axes combine with ANY theme (Elton 22:03):
        // grain + wood over every theme's plates. Classic-family
        // themes always take their finish skin; Modern/Grafite/
        // Creme only while a non-default finish is on (or returning
        // to default), so a test's own skin stands at default.
        use crate::settings::{GrainTone, Theme, WoodBorder};
        let (grain, hue, wood) = (
            self.settings.grain,
            self.settings.grain_hue,
            self.settings.wood,
        );
        let key = (self.theme(), grain, hue, wood);
        if self.finish_key != Some(key) {
            self.finish_key = Some(key);
            #[cfg(feature = "rack-modular")]
            {
                self.rack_layout = Vec::new();
                self.collapsed_layout = Default::default();
            }
        }
        let finish_default = grain == GrainTone::Classic && wood == WoodBorder::Original;
        match self.theme() {
            Theme::DeenbeeClassic => {
                let want = crate::skin::svg::deenbee_classic_finish(grain, hue, wood);
                self.premium_on = false;
                self.finish_on = !finish_default;
                self.skin = want.clone();
                self.classic = Some(want);
            }
            Theme::DeenbeeModern => {
                let want = crate::skin::svg::deenbee_modern_finish(grain, hue, wood);
                self.premium_on = false;
                self.finish_on = !finish_default;
                self.skin = want.clone();
                self.classic = Some(want);
            }
            Theme::ClassicModern => {
                let want = crate::skin::svg::classic_modern_finish(grain, hue, wood);
                self.premium_on = false;
                self.finish_on = !finish_default;
                self.skin = want.clone();
                self.classic = Some(want);
            }
            theme @ (Theme::Modern | Theme::GrafitePremium | Theme::CremePremium) => {
                if finish_default && !self.finish_on {
                    // startup/set_theme already put the base skin;
                    // Grafite/Creme still need theirs once
                    if theme != Theme::Modern && !self.premium_on {
                        self.skin = match theme {
                            Theme::GrafitePremium => crate::skin::svg::grafite_premium(),
                            _ => crate::skin::svg::creme_premium(),
                        };
                        self.premium_on = true;
                        self.classic = None;
                    }
                    return;
                }
                self.skin = match theme {
                    Theme::Modern => crate::skin::svg::modern_finish(grain, hue, wood),
                    Theme::GrafitePremium => crate::skin::svg::grafite_finish(grain, hue, wood),
                    _ => crate::skin::svg::creme_finish(grain, hue, wood),
                };
                self.premium_on = theme != Theme::Modern;
                self.finish_on = !finish_default;
                self.classic = None;
            }
        }
    }

    /// Opens the file browser for `mode` over the panel (the menu calls this). Ctrl/Cmd+O opens it
    /// for a song.
    pub fn open_browser(&mut self, mode: Mode) {
        self.browser = Some(Browser::new(mode, &self.settings));
    }

    /// Opens the file browser for `mode` in the folder `dir` (the web's collections, task-174),
    /// with the styles of the collection's songs for the style filter (empty outside the
    /// collection).
    pub fn open_browser_in(
        &mut self,
        mode: Mode,
        dir: &std::path::Path,
        styles: HashMap<PathBuf, String>,
    ) {
        self.browser = Some(
            Browser::new(mode, &self.settings)
                .with_dir(dir)
                .with_styles(styles),
        );
    }

    /// Sets the open browser's file name (the Export MIDI default name).
    pub fn set_browser_name(&mut self, name: &str) {
        if let Some(b) = &mut self.browser {
            b.set_name(name);
        }
    }

    /// Where the open browser drew its part `name` last (for tests; `Browser::hit`).
    pub fn browser_hit(&self, name: &str) -> Option<Rect> {
        self.browser.as_ref().and_then(|b| b.hit(name))
    }

    /// Whether a browser is open (the panel takes no input meanwhile).
    pub fn browsing(&self) -> bool {
        self.browser.is_some()
    }

    /// Runs the browser for a frame and acts on its answer.
    fn browse(&mut self, ctx: &egui::Context) {
        let Some(b) = &mut self.browser else {
            return;
        };
        let mode = b.mode();
        let mods_dir = self.settings.mods_dir.clone();
        let poll = b.show(ctx, &mut self.settings);
        // a failed settings write (the recent-folder note, "Use as ... folder"): the banner
        let failures = b.take_failures();
        self.fail_many(failures);
        // the browser's "Use as mods folder" (task-101)
        if self.settings.mods_dir != mods_dir {
            self.refresh_mods();
        }
        match poll {
            Poll::Open => {}
            Poll::Cancelled => {
                self.browser = None;
                if mode == Mode::OpenSample {
                    self.sampler_pick_lane = None;
                }
                // a Load mod/kit whose browser was cancelled chooses for nothing:
                // a later ChooseMod must not inherit its target
                #[cfg(feature = "rack-modular")]
                {
                    self.kit_target = None;
                }
                // a Save As that the prompt's Save started, and was cancelled, ends that action
                self.after_save = None;
                // an Export MIDI whose browser was cancelled drops its bytes
                self.midi_export = None;
            }
            Poll::Chosen(path) => {
                let format = self.browser.as_ref().map(|b| b.format());
                self.browser = None;
                self.chosen_with_format(mode, path, format);
            }
        }
    }

    /// A mensagem de status: pílula FLUTUANTE sobre a skin (Elton
    /// 14/12), sem reservar faixa — mostrar/fechar nunca move a
    /// interface. Erro não fica aqui, fica no banner flutuante
    /// (`App::error_banner_ui`).
    fn status_bar(&mut self, ui: &Ui) {
        let Some(text) = self.status.clone() else {
            self.status_rect = None;
            self.status_seen = None;
            return;
        };
        let now = ui.input(|i| i.time);
        if self.status_seen.as_ref().map(|(t, _)| t) != Some(&text) {
            self.status_seen = Some((text.clone(), now));
        }
        let status_age = now - self.status_seen.as_ref().map_or(now, |(_, t)| *t);
        let avail = ui.ctx().content_rect();
        let max_w = (avail.width() - 24.0).max(80.0);
        // quebra manual por palavras, medida na fonte da pílula
        let font = egui::FontId::proportional(12.0);
        let measure = |ui: &Ui, t: &str| {
            ui.ctx()
                .fonts_mut(|f| f.layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE))
                .size()
                .x
        };
        let mut lines: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            match lines.last_mut() {
                Some(line) if measure(ui, &format!("{line} {word}")) <= max_w - 20.0 => {
                    line.push(' ');
                    line.push_str(word);
                }
                _ => lines.push(word.to_owned()),
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        let text_w = lines.iter().map(|l| measure(ui, l)).fold(0.0f32, f32::max);
        let size = Vec2::new(text_w + 20.0, lines.len() as f32 * 15.0 + 9.0);
        let pos = Pos2::new(avail.min.x + 12.0, avail.max.y - 12.0 - size.y);
        // desenhada por último sobre a skin (overlay flutuante, sem
        // área/camada própria: clique atravessa, nada se move)
        let r = Rect::from_min_size(pos, size);
        let painter = ui.painter();
        painter.rect(
            r,
            11.0,
            Color32::from_rgba_unmultiplied(0x1f, 0x2d, 0x24, 0xe6),
            egui::Stroke::new(1.0, Color32::from_rgb(0x3d, 0x5c, 0x46)),
            egui::StrokeKind::Inside,
        );
        for (i, line) in lines.iter().enumerate() {
            painter.text(
                r.min + Vec2::new(10.0, 4.5 + i as f32 * 15.0),
                egui::Align2::LEFT_TOP,
                line,
                font.clone(),
                Color32::from_rgb(0xb8, 0xd8, 0xc0),
            );
        }
        let rect = Some(r);
        self.status_rect = rect;
        // Clique no browser ou no prompt por cima não dispensa; clique no
        // banner também não (outra camada, checada abaixo).
        let blocked = self.browser.is_some() || self.asking();
        let clicked = ui.input(|i| i.pointer.any_click().then(|| i.pointer.interact_pos()));
        if !blocked
            && status_age > 2.5
            && self.export.is_none()
            && let Some(p) = clicked
            && p.is_none_or(|p| ui.ctx().layer_id_at(p).is_none_or(|l| l == ui.layer_id()))
        {
            self.status = None;
            self.status_rect = None;
            self.status_seen = None;
        }
    }

    /// Onde a pílula de status foi desenhada por último (testes).
    pub fn status_rect(&self) -> Option<Rect> {
        self.status_rect
    }

    /// Turns the logo's startup animation on (task-114), except with `--screenshot`, which
    /// captures the final state.
    pub fn enable_logo_anim(&mut self) {
        self.logo_anim = self.shot.is_none();
    }

    /// Sends the settings box once, so the audio side's Studio exists from the start.
    pub fn studio_start(&mut self) {
        let settings = self.sampler_settings();
        if let Some(link) = &mut self.link {
            link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
        }
    }

    /// The 3-M4T1C frame: drains the row's events back from the link, polls the decode
    /// worker, and sends the settings box when the row's state changed.
    pub fn studio_frame(&mut self) {
        // a 303 piano key pressed last frame is heard (audition.rs)
        self.audition_303();
        // Song mode: the 707 follows its recorded song events bar by bar. When
        // the transport enters a bar it has not applied yet, the bar's pattern
        // and knob values take over (the panel's Edit re-sends the settings
        // box below). A bar applies once; the user's edits at a fixed bar are
        // not overridden until the bar changes.
        let (edits, loads, auditions, kits, drum_kits, _) =
            crate::studio::studio_frame_events(&mut self.panel);
        let settings = edits.then(|| self.sampler_settings());
        if let Some(link) = &mut self.link {
            for (lane, step) in auditions {
                link.send_extension(orb_player::Command::StudioAudition {
                    lane: lane as u8,
                    step: step as u8,
                });
            }
            if let Some(settings) = settings {
                link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
            }
        }
        for lane in loads {
            self.studio_load(lane);
        }
        // the GitHub kit library lists in the background from the first
        // frame of a real window (standalone, web, plugin editor)
        if self.menu && !self.kit_library_off {
            crate::kit_library::ensure_index();
            crate::preset_library::ensure_index();
            crate::drum_kit_mastering::ensure_index();
            // índice de kits tratados pousou: reaplica o kit atual já
            // masterizado por voz (o cru tocava enquanto baixava)
            let generation = crate::drum_kit_mastering::generation();
            if generation != self.drum_kit_mastering_gen {
                self.drum_kit_mastering_gen = generation;
                // reaplica mesmo se o índice novo removeu o kit (volta
                // ao cru) e atualiza o status da máquina nomeada
                let changed = self
                    .doc
                    .kit_names
                    .iter()
                    .zip(self.doc.kits.iter())
                    .position(|(n, k)| {
                        n != orb_cli::mods::STANDARD
                            && (matches!(k, orb_cli::mods::Kit::Mod(_))
                                // índice com pack pousou depois da música:
                                // o kit nomeado sem mod busca o pack agora
                                || crate::drum_kit_mastering::has_pack(n))
                    });
                if generation > 0
                    && let Some(machine) = changed
                {
                    let kits = self.doc.kits.clone();
                    let names = self.doc.kit_names.clone();
                    self.apply_drum_kits_maybe_async(kits, names, Some(machine));
                }
            }
            // índice de kits tratados: embutido/cache tocam tratado e a
            // busca repete em segundo plano — falha de rede não vira
            // banner de erro (Elton, 16/12)
            if !self.kit_index_error_shown
                && crate::kit_library::index_error().is_some()
                && !crate::kit_library::catalog()
                    .iter()
                    .any(|k| k.kind == crate::kit_library::KitKind::Remote)
            {
                self.kit_index_error_shown = true;
                self.fail(
                    "Kits online indisponíveis (sem rede?) — os embutidos e o cache funcionam",
                );
            }
        }
        // a song load (or a new song) put its kit name on the panel with
        // its samples already in the SMPL chunk: adopt it, no download
        if kits.is_empty()
            && self.kit_pending.is_none()
            && self.panel.sampler_kit_name() != self.kit_applied
        {
            self.kit_applied = self.panel.sampler_kit_name().to_string();
            self.kit_restore_tried.clear();
        }
        // …but a song saved before the alternate samples (or with lanes
        // skipped over the cap) carries the kit's name without the kit
        // whole: restore it — embedded at once, remote by download
        // (the cache first) — so the kit persists whole on the next
        // save/autosave and the ALT steps play the alternate samples.
        if kits.is_empty() && self.kit_pending.is_none() && self.menu && !self.kit_library_off {
            self.kit_restore();
        }
        for kit in kits {
            self.kit_restore_tried.clear();
            // The embedded kit replaces every lane; "User" keeps the lanes
            // as they are (the name alone changed); a remote kit downloads
            // by itself and applies when it lands.
            if let Some(def) = crate::default_kit::kit_by_name(&kit) {
                self.kit_pending = None;
                self.load_kit(def);
                self.status = Some(format!("Kit {kit} carregado na 707"));
            } else if kit == "User" {
                self.kit_pending = None;
                self.kit_applied = kit;
            } else if let Some(token) = crate::kit_library::request_kit(&kit) {
                self.kit_pending = Some((token, kit.clone(), self.kit_applied.clone()));
                self.status = Some(format!("Baixando kit {kit}…"));
            } else {
                self.kit_pending = None;
                self.panel.sampler_kit = self.kit_applied.clone();
                self.fail(format!("Kit {kit} não está na biblioteca de kits"));
            }
        }
        for (machine, name) in drum_kits {
            self.apply_drum_kit(machine, &name);
        }
        self.kit_poll();
        #[cfg(target_arch = "wasm32")]
        self.drum_pack_poll();
        self.studio_poll();
    }

    /// Restore the panel's named kit when the song did not carry it
    /// whole (lanes or alternate samples missing): the embedded kit
    /// loads at once, a remote kit downloads (cache first, verified).
    /// "User" and a whole kit are left alone; a kit already tried is
    /// not retried (its download failed, or the index's kit has no
    /// alternates) until the user chooses a kit by hand.
    fn kit_restore(&mut self) {
        // only a kit the song actually names: an empty name is the
        // inferred default/User, and an old song stays as it was
        if self.panel.sampler_kit.is_empty() {
            return;
        }
        let name = self.panel.sampler_kit_name().to_string();
        if name == "User" || name == self.kit_restore_tried {
            return;
        }
        let lanes_whole = self.panel.sampler_samples.iter().all(|s| s.is_some());
        if let Some(def) = crate::default_kit::kit_by_name(&name) {
            if lanes_whole && (def.alt.is_empty() || self.panel.sampler_alt_complete()) {
                return;
            }
            self.load_kit(def);
            self.status = Some(format!("Kit {name} restaurado na 707"));
            return;
        }
        if lanes_whole && self.panel.sampler_alt_complete() {
            return;
        }
        match crate::kit_library::request_kit(&name) {
            Some(token) => {
                self.kit_restore_tried = name.clone();
                self.kit_pending = Some((token, name.clone(), name.clone()));
                self.status = Some(format!("Baixando kit {name}…"));
            }
            None => {
                // the index may still be downloading: wait for it
                // before deciding the kit is really absent
                if crate::kit_library::index_loaded() {
                    self.kit_restore_tried = name;
                }
            }
        }
    }

    /// One slot's wave to the player: lane 0..=10, alternate 11..=14,
    /// `None` empties the slot.
    pub(crate) fn studio_sample_done(
        &mut self,
        lane: usize,
        wave: Option<orb_engine::studio::audio_file::Wave>,
    ) {
        if let Some(link) = &mut self.link {
            link.send_extension(orb_player::Command::StudioSample {
                lane: lane as u8,
                wave: wave.map(Box::new),
            });
        }
    }

    /// A lane's LOAD button: the file dialog, then the decode worker (the import's limits
    /// and decode run off the UI thread).
    pub(crate) fn studio_load(&mut self, lane: usize) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.sampler_file.is_some() {
            self.fail("Um sample ainda está importando; tente de novo");
            return;
        }
        if self.sampler_decode.is_some() {
            self.fail("Um sample ainda está importando; tente de novo");
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.sampler_pick_lane = Some(lane);
            crate::web::pick(crate::web::Pick::Sample);
            self.status = Some(format!("Pick an audio file for lane {}...", lane + 1));
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.studio_load_native(lane);
    }

    /// Android LOAD: the in-app browser (Songs/Mods/Downloads/Documents
    /// + the storage grant), audio files only; the chosen file is read
    /// and decoded off the UI thread (`studio_load_chosen`).
    #[cfg(target_os = "android")]
    fn studio_load_native(&mut self, lane: usize) {
        self.sampler_pick_lane = Some(lane);
        self.open_browser(Mode::OpenSample);
        self.status = Some(format!("Escolha um sample para a lane {}...", lane + 1));
    }

    /// The sample browser's choice: read + decode on a worker, then the
    /// wave lands on the lane the LOAD was pressed for.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn studio_load_chosen(&mut self, path: PathBuf) {
        let Some(lane) = self.sampler_pick_lane.take() else {
            self.fail("LOAD de sample: nenhuma lane esperando o arquivo");
            return;
        };
        self.studio_load_path(lane, path);
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn studio_load_chosen(&mut self, _path: PathBuf) {
        self.sampler_pick_lane = None;
    }

    /// Reads and decodes a sample file off the UI thread (64 MiB cap
    /// before reading, so a huge file cannot stall or OOM the app).
    #[cfg(not(target_arch = "wasm32"))]
    fn studio_load_path(&mut self, lane: usize, path: PathBuf) {
        if self.sampler_decode.is_some() || self.sampler_file.is_some() {
            self.fail("Um sample ainda está importando; tente de novo");
            return;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let format = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let (tx, rx) = std::sync::mpsc::channel();
        self.sampler_file = Some((lane, rx));
        self.status = Some(format!("Importando {name} para a lane {}...", lane + 1));
        std::thread::Builder::new()
            .name("sample-load".into())
            .spawn(move || {
                let result = (|| {
                    let len = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    if len > 64 * 1024 * 1024 {
                        return Err(format!(
                            "{name}: arquivo grande demais para sample (limite 64 MiB)"
                        ));
                    }
                    let bytes = std::fs::read(&path)
                        .map_err(|e| format!("Não consegui ler {}: {e}", path.display()))?;
                    let wave = orb_engine::studio::audio_file::Wave::decode(&bytes)
                        .map_err(|e| format!("Não consegui importar o sample: {e}"))?;
                    Ok((name, format, std::sync::Arc::new(bytes), wave))
                })();
                let _ = tx.send(result);
            })
            .ok();
    }

    /// The native LOAD: the file dialog, then the decode worker.
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    fn studio_load_native(&mut self, lane: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Audio",
                &["wav", "aiff", "aif", "aifc", "mp3", "flac", "ogg", "oga"],
            )
            .pick_file()
        else {
            return;
        };
        self.studio_load_path(lane, path);
    }

    /// An audio file's bytes onto a lane (the LOAD dialog and drag-drop
    /// share this): the import record plus the decode worker. Native only:
    /// both callers read a file from disk.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn studio_load_bytes(
        &mut self,
        lane: usize,
        name: String,
        format: String,
        bytes: Vec<u8>,
    ) {
        if self.sampler_decode.is_some() {
            self.fail("Um sample ainda está importando; tente de novo");
            return;
        }
        let bytes = std::sync::Arc::new(bytes);
        self.sampler_import = Some((lane, name.clone(), format, bytes.clone()));
        let (tx, rx) = std::sync::mpsc::channel();
        self.sampler_decode = Some((lane, rx));
        std::thread::spawn(move || {
            let _ = tx.send(orb_engine::studio::audio_file::Wave::decode(&bytes));
        });
        self.status = Some(format!("Importando {name} para a lane {}...", lane + 1));
    }

    /// Drag-drop onto the 707 row: an audio file dropped on a lane pad
    /// loads that lane; on the LOAD button or elsewhere on the panel it
    /// loads the selected lane. Native only (the web drop is web.rs).
    #[cfg(not(target_arch = "wasm32"))]
    fn studio_drop(&mut self, ui: &Ui, view: &View, layout: &crate::skin::Layout) {
        let dropped = ui.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let pos = ui
            .input(|i| i.pointer.latest_pos())
            .map(|p| view.to_panel(p));
        for file in dropped {
            let path = file.path();
            if path.as_os_str().is_empty() {
                continue;
            }
            let format = path
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            if !matches!(
                format.as_str(),
                "wav" | "aiff" | "aif" | "aifc" | "mp3" | "flac" | "ogg" | "oga"
            ) {
                continue;
            }
            let mut lane = self.panel.sampler_inst.saturating_sub(1).min(10);
            if let Some(p) = pos {
                for c in &layout.controls {
                    if c.section == "ondamoler"
                        && p.x >= c.x
                        && p.x < c.x + c.w
                        && p.y >= c.y
                        && p.y < c.y + c.h
                        && let Some(n) = c
                            .name()
                            .strip_prefix("lane")
                            .and_then(|n| n.parse::<usize>().ok())
                        && (2..=12).contains(&n)
                    {
                        lane = n - 2;
                    }
                }
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            match std::fs::read(path) {
                Ok(bytes) => {
                    self.panel.sampler_inst = lane + 1;
                    self.studio_load_bytes(lane, name, format, bytes);
                }
                Err(e) => self.fail(format!("Não consegui ler {}: {e}", path.display())),
            }
        }
    }

    /// The decode worker's answer: the wave goes to the player.
    fn studio_poll(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((lane, rx)) = self.sampler_file.take() {
            match rx.try_recv() {
                Ok(Ok((name, format, bytes, wave))) => {
                    self.sampler_import = Some((lane, name, format, bytes));
                    self.studio_wave_done(lane, wave);
                }
                Ok(Err(e)) => self.fail(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.sampler_file = Some((lane, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.fail("A importação do sample parou inesperadamente");
                }
            }
        }
        let Some((lane, rx)) = self.sampler_decode.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(wave)) => self.studio_wave_done(lane, wave),
            Ok(Err(e)) => self.fail(format!("Não consegui importar o sample: {e}")),
            // Still decoding: take the slot again for the next frame.
            Err(std::sync::mpsc::TryRecvError::Empty) => self.sampler_decode = Some((lane, rx)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.fail("A importação do sample parou inesperadamente");
            }
        }
    }

    /// A decoded wave for the row, from the native decode worker or the web's picked or
    /// dropped file: the wave itself to the player, and the import's original bytes to
    /// the panel's lane→sample map (the SMPL chunk's source). A sample over the 16 MiB
    /// cap leaves the lane empty, with a warning.
    pub(crate) fn studio_wave_done(
        &mut self,
        lane: usize,
        wave: orb_engine::studio::audio_file::Wave,
    ) {
        if lane >= orb_engine::studio::sampler::LANES {
            return;
        }
        if let Some((ilane, name, format, bytes)) = self.sampler_import.take()
            && ilane == lane
        {
            if self.panel.sampler_can_replace(lane, bytes.len()) {
                self.panel.sampler_kit = "User".to_string();
                self.panel.sampler_samples[lane] = Some(crate::model::SampleRef {
                    name,
                    format,
                    bytes,
                });
                // the lane is the user's now: its kit alternate goes,
                // so an ALT step is the strong hit of the user's sample
                if let Some(slot) = orb_engine::studio::sampler::alt_index(lane) {
                    self.panel.sampler_alt_samples[slot] = None;
                    self.studio_sample_done(11 + slot, None);
                }
            } else {
                self.fail(format!(
                    "{name}: os samples da música passam do limite de 16 MiB; a lane {} ficou vazia",
                    lane + 1
                ));
                return;
            }
        }
        if let Some(link) = &mut self.link {
            link.send_extension(orb_player::Command::StudioSample {
                lane: lane as u8,
                wave: Some(Box::new(wave)),
            });
        }
    }

    /// The default kit onto a fresh panel: the embedded one-shots on their lanes,
    /// decoded into the player, like a song's SMPL chunk on open. Only a new song
    /// gets it (see [`App::fresh`](crate::menu::App::fresh)); a pending import of
    /// the discarded song is cancelled first, so its decode cannot overwrite a kit
    /// lane afterwards. A lane whose embedded WAV fails to decode stays empty,
    /// with a warning — the embedded files decode, so this is defensive only.
    pub(crate) fn load_default_kit(&mut self) {
        self.load_kit(&crate::default_kit::KITS[0]);
    }

    /// An embedded kit onto the panel: every lane and alternate
    /// replaced (a kit with no alternates empties them), decoded into
    /// the player (the kit bar's LOAD of a whole kit).
    pub(crate) fn load_kit(&mut self, def: &crate::default_kit::KitDef) {
        self.panel.sampler_kit = def.name.to_string();
        self.kit_applied = def.name.to_string();
        self.sampler_import = None;
        self.sampler_decode = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.sampler_file = None;
            self.sampler_pick_lane = None;
        }
        for (lane, sample) in def.samples() {
            self.panel.sampler_samples[lane] = Some(sample);
        }
        self.panel.sampler_alt_samples = std::array::from_fn(|_| None);
        for (slot, sample) in def.alt_samples() {
            self.panel.sampler_alt_samples[slot] = Some(sample);
        }
        for &(lane, name, bytes) in def.lanes {
            match orb_engine::studio::audio_file::Wave::decode(bytes) {
                Ok(wave) => self.studio_wave_done(lane, wave),
                Err(e) => {
                    self.panel.sampler_samples[lane] = None;
                    self.fail(format!(
                        "o sample {name} do kit não decodificou ({e}); a lane ficou vazia"
                    ));
                }
            }
        }
        for slot in 0..4 {
            let wave = def
                .alt
                .iter()
                .find(|(s, _, _)| *s == slot)
                .and_then(|&(_, name, bytes)| {
                    match orb_engine::studio::audio_file::Wave::decode(bytes) {
                        Ok(wave) => Some(wave),
                        Err(e) => {
                            self.panel.sampler_alt_samples[slot] = None;
                            self.status = Some(format!(
                                "the kit's {name} could not be decoded ({e}); \
                                 its alternate stays empty"
                            ));
                            None
                        }
                    }
                });
            self.studio_sample_done(11 + slot, wave);
        }
        // post the kit's waves at once, without moving the mark: left in the
        // backlog, the next frame's sync would flush them and delay the first
        // adoption of the engine's knob values past the sampled frames
        if let Some(link) = &mut self.link {
            link.flush_backlog();
        }
    }

    /// A remote kit's download landed (or failed): apply its 11 lanes,
    /// or revert the kit name with the lanes untouched.
    fn kit_poll(&mut self) {
        let Some((token, name, previous)) = self.kit_pending.clone() else {
            return;
        };
        let Some(result) = crate::kit_library::poll_kit(token) else {
            return;
        };
        self.kit_pending = None;
        match result {
            Ok(download) => {
                self.load_downloaded_kit(download);
                self.status = Some(format!("Kit {name} carregado na 707"));
            }
            Err(e) => {
                self.panel.sampler_kit = previous;
                self.fail(format!(
                    "Não consegui baixar o kit {name}: {e}. As lanes ficaram como estavam."
                ));
                let settings = self.sampler_settings();
                if let Some(link) = &mut self.link {
                    link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
                }
            }
        }
    }

    /// A downloaded kit onto the panel: every lane and alternate
    /// replaced (a kit with no alternates empties them), decoded
    /// into the player (the remote twin of [`App::load_kit`]).
    fn load_downloaded_kit(&mut self, download: crate::kit_library::KitDownload) {
        self.panel.sampler_kit = download.name.clone();
        self.kit_applied = download.name;
        self.sampler_import = None;
        self.sampler_decode = None;
        for (lane, sample) in download.samples {
            let wave = orb_engine::studio::audio_file::Wave::decode(&sample.bytes);
            self.panel.sampler_samples[lane] = Some(sample);
            match wave {
                Ok(wave) => self.studio_wave_done(lane, wave),
                Err(e) => {
                    self.panel.sampler_samples[lane] = None;
                    self.fail(format!(
                        "o sample da lane {} não decodificou ({e}); a lane ficou vazia",
                        lane + 1
                    ));
                }
            }
        }
        self.panel.sampler_alt_samples = std::array::from_fn(|_| None);
        for slot in 0..4 {
            self.studio_sample_done(11 + slot, None);
        }
        for (slot, sample) in download.alt_samples {
            let wave = orb_engine::studio::audio_file::Wave::decode(&sample.bytes);
            self.panel.sampler_alt_samples[slot] = Some(sample);
            match wave {
                Ok(wave) => self.studio_sample_done(11 + slot, Some(wave)),
                Err(e) => {
                    self.panel.sampler_alt_samples[slot] = None;
                    self.status = Some(format!(
                        "o sample alternado {} não decodificou ({e}); ficou vazio",
                        slot + 1
                    ));
                }
            }
        }
        if let Some(link) = &mut self.link {
            link.flush_backlog();
        }
    }

    /// The whole settings box the row's state builds: the pattern bank, the per-instrument
    /// parameters and the selected pattern come from the panel (the document's source of
    /// truth); the bus and the rack come from the panel as before.
    pub fn sampler_settings(&self) -> orb_engine::studio::Settings {
        self.studio_state().settings(&self.panel)
    }

    /// This instance's Studio state (modules/bitcrush/dedicated), the
    /// shared form the Live PA instances carry too.
    pub fn studio_state(&self) -> crate::studio::StudioState {
        crate::studio::StudioState {
            modules: self.modules.clone(),
            bitcrush: self.bitcrush,
            master_bus: self.master_bus,
            machine_strips: self.machine_strips,
            voice_strips: self.voice_strips,
            master_rack: self.master_rack,
            master_preset_name: self.master_preset_name.clone(),
            #[cfg(feature = "rack-modular")]
            dedicated_fx: self.dedicated_fx.clone(),
            #[cfg(not(feature = "rack-modular"))]
            dedicated_fx: Default::default(),
        }
    }

    /// An app whose panel drives `link`.
    pub fn with_link(panel: Panel, link: Link, shot: Option<Shot>) -> Self {
        let mut app = Self::new(panel, shot);
        app.link = Some(link);
        app.studio_start();
        app
    }
}

#[cfg(feature = "app")]
impl App {
    pub fn take_live_pa_request(&mut self) -> bool {
        std::mem::take(&mut self.live_pa_requested)
    }

    /// Switching to the internal Live PA: stop this side and release its
    /// MIDI ports so Live PA can open the same controller. Returns whether
    /// MIDI was on, for [`App::resume_from_live_pa`].
    pub fn suspend_for_live_pa(&mut self) -> bool {
        self.panel.transport.playing = false;
        if let Some(link) = &mut self.link {
            link.send([orb_player::Command::Stop]);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(c) = &mut self.audio {
                c.suspend();
            }
            self.midi.take().is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    pub fn resume_from_live_pa(&mut self, restore_midi: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(c) = &mut self.audio {
            let events = c.resume();
            self.audio_events(events);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if restore_midi && self.midi.is_none() && !self.is_plugin() {
            let mut midi = crate::midi::MidiRuntime::new();
            midi.configure(&self.settings.midi);
            self.midi = Some(midi);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = restore_midi;
    }
}

#[cfg(feature = "app")]
impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        egui_extras::install_image_loaders(ui.ctx());
        #[cfg(target_arch = "wasm32")]
        self.web_frame(&ui.ctx().clone());
        self.close_check(&ui.ctx().clone());
        self.show(ui);
        self.screenshot(ui.ctx());
        if let Some(s) = &mut self.frame_stats
            && let Some(line) = s.frame(ui.input(|i| i.time), frame.info().cpu_usage)
        {
            eprintln!("{line}");
        }
    }
}

/// `ORB_UI_FRAME_STATS=1` (task-153): every 2 s, the frames drawn per second and the mean CPU
/// time of a frame (eframe's `cpu_usage`: `App::ui`, tessellation and rendering, without the
/// vsync wait), on the standard error.
#[derive(Default)]
pub struct FrameStats {
    since: Option<f64>,
    frames: u32,
    cpu: f64,
}

impl FrameStats {
    /// On when `ORB_UI_FRAME_STATS` is `1`.
    pub fn from_env() -> Option<Self> {
        std::env::var_os("ORB_UI_FRAME_STATS")
            .is_some_and(|v| v == "1")
            .then(Self::default)
    }

    /// One frame at egui time `now`; `cpu` is eframe's measure of the previous frame.
    /// Returns the line to print when 2 s of frames are counted.
    pub fn frame(&mut self, now: f64, cpu: Option<f32>) -> Option<String> {
        let since = *self.since.get_or_insert(now);
        self.frames += 1;
        self.cpu += cpu.unwrap_or(0.0) as f64;
        let dt = now - since;
        if dt < 2.0 {
            return None;
        }
        let line = format!(
            "frame stats: {:.1} frames/s, {:.2} ms CPU per frame",
            self.frames as f64 / dt,
            self.cpu * 1000.0 / self.frames as f64
        );
        *self = Self {
            since: Some(now),
            ..Self::default()
        };
        Some(line)
    }
}

#[cfg(test)]
mod frame_stats_tests {
    use super::FrameStats;

    #[test]
    fn a_line_every_two_seconds_of_frames() {
        let mut s = FrameStats::default();
        // 30 frames a second, 2 ms each
        let mut lines = vec![];
        for i in 0..=120 {
            lines.extend(s.frame(i as f64 / 30.0, Some(0.002)));
        }
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(
            lines[0],
            "frame stats: 30.5 frames/s, 2.00 ms CPU per frame"
        );
    }
}

#[cfg(test)]
mod cover_tests {
    use super::{App, Pos2, Rect, Skin, Vec2, View};

    #[test]
    fn cover_fills_portrait_and_landscape_without_deforming() {
        // the square-ish Classic Modern rack on a tall and a wide phone:
        // fit left empty desk in both (Elton's prints, 15/12)
        let size = Vec2::new(624.0, 625.0);
        for avail in [
            Rect::from_min_size(Pos2::ZERO, Vec2::new(360.0, 780.0)),
            Rect::from_min_size(Pos2::ZERO, Vec2::new(780.0, 360.0)),
        ] {
            let fit = View::fit_size_margined(avail, 2.0, size);
            let cover = App::cover_times(avail, size, fit.scale);
            let scale = fit.scale * cover;
            // one scale both axes: fills the short axis exactly and
            // overflows only the long one, which panning reaches
            assert!(
                (size.x * scale - avail.width()).abs() < 1.0
                    || (size.y * scale - avail.height()).abs() < 1.0
            );
            assert!(size.x * scale >= avail.width() - 1.0);
            assert!(size.y * scale >= avail.height() - 1.0);
            let pan = App::centered_pan(avail, size, scale);
            let max = (size - avail.size() / scale).max(Vec2::ZERO);
            assert!(pan.x >= 0.0 && pan.x <= max.x && pan.y >= 0.0 && pan.y <= max.y);
        }
    }

    #[test]
    fn rack_opens_whole_centered_and_transport_buttons_never_zoom() {
        // Elton 24/12: opening cropped in cover hid the machines; the
        // rack opens fit (whole, centered), a chosen cover re-derives
        // as cover, and focus still opens covering the screen.
        assert_eq!(App::initial_zoom(false, false, 2.5), 1.0);
        assert_eq!(App::initial_zoom(false, true, 2.5), 2.5);
        assert_eq!(App::initial_zoom(true, false, 2.5), 2.5);
        // a double-tap on play/stop/rewind/ff only activates the
        // button; the rest of the transport bar is background (zoom)
        let skin = crate::skin::svg::modern();
        let layout = skin.layout();
        for id in [
            "transport.play",
            "transport.stop",
            "transport.rewind",
            "transport.ff",
        ] {
            let c = layout.controls.iter().find(|c| c.id == id).unwrap();
            let center = Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0);
            assert!(App::on_transport_button(layout, center), "{id}");
        }
        assert!(!App::on_transport_button(layout, Pos2::new(450.0, 33.0)));
    }
}

/// An image of the embedded part `name` painted into `rect` (the windows and the plugin's
/// own parts; a skin paints from its part set, [`paint_part_in`]).
pub(crate) fn paint_part(ui: &Ui, name: &str, rect: Rect) {
    paint_part_rotated(ui, name, rect, None);
}

/// `paint_part` multiplied by `tint` (the logo's fades, task-114).
pub(crate) fn paint_part_tinted(ui: &Ui, name: &str, rect: Rect, tint: Color32) {
    paint_part_in(ui, art::PartSet::embedded(), name, rect, None, tint);
}

/// The size to rasterize an image of `pixels` at when a side may be at most `max`: None when it
/// fits, else the size scaled down (both sides by the same factor) to fit.
fn capped_hint(pixels: Vec2, max: usize) -> Option<egui::load::SizeHint> {
    let max = max as f32;
    let big = pixels.x.max(pixels.y);
    if big <= max {
        return None;
    }
    let k = max / big;
    Some(egui::load::SizeHint::Size {
        width: (pixels.x * k).floor().max(1.0) as u32,
        height: (pixels.y * k).floor().max(1.0) as u32,
        maintain_aspect_ratio: false,
    })
}

fn missing_part(name: &str) {
    if art::report_missing(name) {
        eprintln!("Reborn 338: no art part {name}; drawn as nothing");
    }
}

/// The textures of the art's parts by (part URI, pixel width, pixel height), kept in the
/// context's memory (`paint_part_with`, task-153). The map owns each texture (its handle:
/// egui frees a texture when its last handle drops) and drops the ones not drawn for
/// [`PART_TEXTURE_FRAMES`] frames, the sizes of a window size left behind.
///
/// A texture missing in a frame is not rasterized where it is drawn: the frame draws a
/// placeholder handle, and `flush_part_textures` rasterizes every missing part of the frame
/// at once, on all the CPU's cores, and sets the handles before the frame goes to the GPU
/// (task-179: the redesign's filters made the one-by-one rasterizing too slow). During a
/// resize a part is drawn from the texture of its last size, scaled, until the size settles.
#[derive(Clone, Default)]
pub struct PartTextures {
    map: std::collections::HashMap<(usize, u32, u32), PartTexture>,
    /// The size each part (by URI) was last rasterized at: the texture a resize draws.
    latest: std::collections::HashMap<usize, (u32, u32)>,
    /// The pass of the last sweep.
    swept: u64,
    /// The textures drawn as placeholders in this frame, to rasterize (`flush_part_textures`).
    pending: Vec<PendingTexture>,
    /// The web page: the size each part was last rasterized at (not only asked for, as
    /// `latest`). A part whose new size waits for its slice is drawn from that texture meanwhile,
    /// so a resize never shows a half-drawn panel (task-172).
    #[cfg(target_arch = "wasm32")]
    ready: std::collections::HashMap<usize, (u32, u32)>,
}

#[derive(Clone)]
struct PendingTexture {
    /// The web page: its key in `PartTextures::map`, and whether the part has no rasterized
    /// texture of any size kept (a skin drawn for the first time: the page covers the panel
    /// with its drawing progress until no such part waits, `orb_ui::web::redraw_progress`).
    #[cfg(target_arch = "wasm32")]
    key: (usize, u32, u32),
    #[cfg(target_arch = "wasm32")]
    fresh: bool,
    svg: &'static [u8],
    size: [u32; 2],
    /// A smaller size to rasterize first, when the full size is dense (`PREVIEW_DENSITY`): the
    /// full size follows on a background thread.
    /// (The web page has no background thread: it rasterizes the full size.)
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    preview: Option<[u32; 2]>,
    handle: egui::TextureHandle,
    options: egui::TextureOptions,
}

/// When a frame misses more than `PREVIEW_MIN_PARTS` parts and a part is denser than 1.25
/// times this many pixels per panel pixel, the part is first rasterized at this density and
/// then, on a background thread, at its full size (task-179): the window shows the whole panel
/// at once, a little soft, and sharp a moment later, instead of waiting for the filters at the
/// full size.
pub const PREVIEW_DENSITY: f32 = 1.0;
pub const PREVIEW_MIN_PARTS: usize = 8;

/// The process's start, for `ORB_UI_START_STATS` (set by `main`).
pub static PROCESS_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// `ORB_UI_START_STATS=1` (task-179): prints when the first complete frame was drawn and when
/// the last part reached its full resolution, in ms since the process started.
fn start_stats(what: &str) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("ORB_UI_START_STATS").is_some_and(|v| v == "1"))
        && let Some(t0) = PROCESS_START.get()
    {
        eprintln!(
            "start stats: {what} at {:.0} ms",
            t0.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// The id under which a frame notes that its parts must be rasterized at their full size at
/// once (`--screenshot` takes no preview).
fn no_preview_id() -> egui::Id {
    egui::Id::unique("orb-ui no preview")
}

/// Rasterizes `svg` at `size` pixels as egui_extras' SVG loader does.
fn raster(svg: &[u8], size: [u32; 2]) -> Option<egui::ColorImage> {
    let hint = egui::load::SizeHint::Size {
        width: size[0],
        height: size[1],
        maintain_aspect_ratio: false,
    };
    let options = resvg::usvg::Options::default();
    egui_extras::image::load_svg_bytes_with_size(svg, hint, &options).ok()
}

/// Rasterizes the jobs (svg, size) on `threads` threads, the biggest first.
#[cfg(not(target_arch = "wasm32"))]
fn raster_all(jobs: &[(&'static [u8], [u32; 2])], threads: usize) -> Vec<Option<egui::ColorImage>> {
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(jobs[i].1[0] * jobs[i].1[1]));
    let images: Vec<std::sync::Mutex<Option<egui::ColorImage>>> =
        jobs.iter().map(|_| Default::default()).collect();
    if threads <= 1 {
        for &i in &order {
            *images[i].lock().unwrap() = raster(jobs[i].0, jobs[i].1);
        }
    } else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..threads.min(jobs.len()) {
                s.spawn(|| {
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&i) = order.get(k) else {
                            break;
                        };
                        let image = raster(jobs[i].0, jobs[i].1);
                        *images[i].lock().unwrap() = image;
                    }
                });
            }
        });
    }
    images
        .into_iter()
        .map(|m| m.into_inner().unwrap())
        .collect()
}

/// How long after the last change of the panel's pixel size a resize counts as going on: the
/// parts are drawn from the textures of their old size until then (task-179).
pub const RESIZE_SETTLE_S: f64 = 0.3;

#[derive(Clone)]
struct PartTexture {
    handle: egui::TextureHandle,
    source_size: Vec2,
    /// The egui pass it was last drawn in.
    used: u64,
}

/// A part texture not drawn for this many frames is dropped.
pub const PART_TEXTURE_FRAMES: u64 = 120;

impl PartTextures {
    fn id() -> egui::Id {
        egui::Id::unique("orb-ui part textures")
    }

    /// How many part textures the context's map holds (tests).
    pub fn count(ctx: &egui::Context) -> usize {
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<PartTextures>(Self::id())
                .map
                .len()
        })
    }

    /// The texture of `key` drawn in pass `pass`, if the map has it. Once per
    /// [`PART_TEXTURE_FRAMES`] passes the textures unused that long are dropped.
    fn get(&mut self, key: &(usize, u32, u32), pass: u64) -> Option<egui::load::SizedTexture> {
        if pass >= self.swept + PART_TEXTURE_FRAMES {
            self.swept = pass;
            self.map.retain(|_, t| t.used + PART_TEXTURE_FRAMES > pass);
        }
        let t = self.map.get_mut(key)?;
        t.used = pass;
        Some(egui::load::SizedTexture::new(t.handle.id(), t.source_size))
    }

    /// The web page: the texture of the part `uri` at the last size rasterized, if it is kept.
    #[cfg(target_arch = "wasm32")]
    fn ready_size(&mut self, uri: usize, pass: u64) -> Option<egui::load::SizedTexture> {
        let &(w, h) = self.ready.get(&uri)?;
        self.get(&(uri, w, h), pass)
    }

    /// The texture of the part `uri` at the size it was last rasterized at, if it is kept.
    fn last_size(&mut self, uri: usize, pass: u64) -> Option<egui::load::SizedTexture> {
        let &(w, h) = self.latest.get(&uri)?;
        self.get(&(uri, w, h), pass)
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    /// The parts the web page has rasterized so far (its loading progress, `orb_ui::web`).
    pub(crate) static RASTERIZED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The part textures waiting to be rasterized (drawn as placeholders until then).
pub fn pending_parts(ctx: &egui::Context) -> usize {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<PartTextures>(PartTextures::id())
            .pending
            .len()
    })
}

/// Rasterizes the part textures the frame drew as placeholders, on all the CPU's cores (one
/// thread where there are no threads, as in a browser), and sets their images. `App::show`
/// calls it at the end of every frame; a frame drawn outside it calls it before its next part.
pub fn flush_part_textures(ctx: &egui::Context) {
    let pending = ctx.data_mut(|d| {
        std::mem::take(
            &mut d
                .get_temp_mut_or_default::<PartTextures>(PartTextures::id())
                .pending,
        )
    });
    if pending.is_empty() {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    flush_slice(ctx, pending);
    #[cfg(not(target_arch = "wasm32"))]
    flush_threads(ctx, pending);
}

/// The web page has one thread: the parts are rasterized a slice per frame (30 ms), so the
/// page stays responsive and its loading screen shows the progress (task-172); the rest wait
/// for the next frame, which is asked for at once.
#[cfg(target_arch = "wasm32")]
fn flush_slice(ctx: &egui::Context, mut pending: Vec<PendingTexture>) {
    let t0 = web_time::Instant::now();
    let mut done = 0;
    while done < pending.len() && t0.elapsed() < std::time::Duration::from_millis(30) {
        let p = &mut pending[done];
        if let Some(image) = raster(p.svg, p.size) {
            p.handle.set(image, p.options);
        }
        done += 1;
    }
    let rest = pending.split_off(done);
    RASTERIZED.with(|n| n.set(n.get() + done));
    let fresh_done = pending.iter().filter(|p| p.fresh).count();
    let fresh_left = rest.iter().filter(|p| p.fresh).count();
    ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        for p in &pending {
            t.ready.insert(p.key.0, (p.key.1, p.key.2));
        }
        if !rest.is_empty() {
            t.pending.extend(rest);
        }
    });
    crate::web::redraw_progress(fresh_done, fresh_left);
    if pending_parts(ctx) > 0 {
        ctx.request_repaint();
    }
}

/// The newest full-size refinement's generation (`flush_threads`): a
/// refinement whose generation is no longer the newest is stale (the zoom
/// moved again) and stops at the next part.
static REFINE_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The full-size refinement one part at a time, biggest first, each image
/// set into its texture and dropped before the next is rasterized: at
/// most one full-size image is alive, so the memory spike that killed
/// the app on the phone (16/12) cannot repeat, and the plate sharpens
/// part by part after a pinch zoom settles (Elton 20/12). Android's
/// refinement; compiled everywhere so the tests drive the same code.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn refine_sequential(ctx: &egui::Context, mut later: Vec<PendingTexture>, generation: u64) {
    later.sort_by_key(|p| std::cmp::Reverse(p.size[0] as u64 * p.size[1] as u64));
    for mut p in later {
        if REFINE_GENERATION.load(std::sync::atomic::Ordering::SeqCst) != generation {
            return;
        }
        if let Some(image) = raster(p.svg, p.size) {
            p.handle.set(image, p.options);
        }
        ctx.request_repaint();
    }
}

/// [`flush_part_textures`] on all the CPU's cores, with previews (`PREVIEW_DENSITY`).
#[cfg(not(target_arch = "wasm32"))]
fn flush_threads(ctx: &egui::Context, pending: Vec<PendingTexture>) {
    // Android: rasterizing on every core at once spikes memory (all part
    // images alive together) and the phone kills/throttles the app
    // (Elton 16/12). Two threads for the previews there, and the full-size
    // refinement runs one part at a time on one background thread
    // (`refine_sequential`): without it a pinch zoom stayed at the preview
    // density forever, stretched and soft (Elton 20/12).
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    #[cfg(target_os = "android")]
    let threads = threads.min(2);
    // Previews when many parts are missing at once (the start, the end of a resize), not for
    // a part or two (a piece of the logo fading in). Where there are no threads (a browser)
    // there is no background refinement either.
    let preview = threads > 1
        && pending.len() > PREVIEW_MIN_PARTS
        && !ctx.data(|d| d.get_temp(no_preview_id()).unwrap_or(false));
    let now: Vec<_> = pending
        .iter()
        .map(|p| (p.svg, p.preview.filter(|_| preview).unwrap_or(p.size)))
        .collect();
    let images = raster_all(&now, threads);
    let mut later = Vec::new();
    for (mut p, image) in pending.into_iter().zip(images) {
        if let Some(image) = image {
            p.handle.set(image, p.options);
        }
        if preview && p.preview.is_some() {
            later.push(p);
        }
    }
    if later.is_empty() {
        return;
    }
    // the full sizes, on a background thread; a texture dropped meanwhile
    // is set for nothing. A newer flush (the zoom moved again) supersedes
    // this one: the generation check stops the stale refinement instead
    // of rasterizing sizes nobody shows any more.
    let generation = REFINE_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        #[cfg(target_os = "android")]
        refine_sequential(&ctx, later, generation);
        #[cfg(not(target_os = "android"))]
        {
            let jobs: Vec<_> = later.iter().map(|p| (p.svg, p.size)).collect();
            let images = raster_all(&jobs, threads);
            for (mut p, image) in later.into_iter().zip(images) {
                if let Some(image) = image {
                    p.handle.set(image, p.options);
                }
            }
            let _ = generation;
        }
        start_stats("all parts at full resolution");
        ctx.request_repaint();
    });
}

pub(crate) fn paint_part_rotated(ui: &Ui, name: &str, rect: Rect, rot: Option<(f32, Vec2)>) {
    paint_part_in(
        ui,
        art::PartSet::embedded(),
        name,
        rect,
        rot,
        Color32::WHITE,
    );
}

/// The texture of `svg` (whose URI is `uri`) at `pixels`, from the context's map, or a new
/// placeholder whose image `flush_part_textures` rasterizes at the end of the frame. While the
/// window is being resized a missing size is drawn from the part's last texture instead.
pub(crate) fn part_texture(
    ctx: &egui::Context,
    uri: &'static str,
    svg: &'static [u8],
    pixels: Vec2,
    units: Vec2,
    options: egui::TextureOptions,
) -> Option<egui::load::SizedTexture> {
    let pass = ctx.cumulative_pass_nr();
    let (now, max) = ctx.input(|i| (i.time, i.max_texture_side));
    let (until, first) = ctx.data(|d| {
        (
            d.get_temp(resize_id()).unwrap_or(f64::NEG_INFINITY),
            d.get_temp(first_frame_id()).unwrap_or(false),
        )
    });
    let resizing = now < until;
    let key = (uri.as_ptr() as usize, pixels.x as u32, pixels.y as u32);
    let found = ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        t.get(&key, pass)
            .or_else(|| resizing.then(|| t.last_size(key.0, pass)).flatten())
    });
    // the web page: a size still waiting for its slice is drawn from the last rasterized one
    #[cfg(target_arch = "wasm32")]
    let found = found.map(|f| {
        ctx.data_mut(|d| {
            let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
            if t.pending.iter().any(|p| p.handle.id() == f.id) {
                t.ready_size(key.0, pass).unwrap_or(f)
            } else {
                f
            }
        })
    });
    if found.is_some() || first {
        return found;
    }
    // A rect too big (a frame drawn before the window settles, a huge window, a high density)
    // would make a texture wider than the GPU allows, which wgpu refuses with a panic.
    // Rasterize it smaller then and let egui scale the texture up: a part this big is mostly
    // plain fill.
    let size = match capped_hint(pixels, max) {
        Some(egui::load::SizeHint::Size { width, height, .. }) => [width, height],
        _ => [pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32],
    };
    // dense: a preview at PREVIEW_DENSITY first (`flush_part_textures`)
    let preview = (size[0] as f32 > 1.25 * PREVIEW_DENSITY * units.x).then(|| {
        let p = (units * PREVIEW_DENSITY).round();
        [p.x.max(1.0) as u32, p.y.max(1.0) as u32]
    });
    let blank = egui::ColorImage::filled([1, 1], Color32::TRANSPARENT);
    let handle = ctx.load_texture(uri, blank, options);
    let texture = egui::load::SizedTexture::new(handle.id(), pixels);
    let shown = ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        #[cfg(target_arch = "wasm32")]
        let ready = t.ready_size(key.0, pass);
        t.pending.push(PendingTexture {
            #[cfg(target_arch = "wasm32")]
            key,
            #[cfg(target_arch = "wasm32")]
            fresh: ready.is_none(),
            svg,
            size,
            preview,
            handle: handle.clone(),
            options,
        });
        t.map.insert(
            key,
            PartTexture {
                handle,
                source_size: pixels,
                used: pass,
            },
        );
        t.latest.insert(key.0, (key.1, key.2));
        #[cfg(target_arch = "wasm32")]
        let texture = ready.unwrap_or(texture);
        texture
    });
    Some(shown)
}

/// The id under which `App::show` keeps the egui time a resize counts as going on until.
fn resize_id() -> egui::Id {
    egui::Id::unique("orb-ui resize until")
}

/// The id under which `App::show` notes that this is the window's first frame.
fn first_frame_id() -> egui::Id {
    egui::Id::unique("orb-ui first frame")
}

/// The part `name` of `set` painted into `rect` (the control's rectangle; the art reaches its
/// bleed beyond it), turned by `rot` (radians, pivot in the rectangle's fractions) and
/// multiplied by `tint`.
pub fn paint_part_in(
    ui: &Ui,
    set: &art::PartSet,
    name: &str,
    rect: Rect,
    rot: Option<(f32, Vec2)>,
    tint: Color32,
) {
    // A part name no art has (a state the panel does not foresee) draws nothing: it must not
    // close the app (task-156). It is reported once per name.
    let Some(part) = set.part(name) else {
        missing_part(name);
        return;
    };
    // `rect` is the control's rectangle; the art reaches `bleed` panel pixels beyond it.
    let k = rect.width() / part.w.max(f32::EPSILON);
    let art = rect.expand(part.bleed * k);
    // The SVG is rasterized at the art's size in pixels, once per size, as egui_extras' SVG
    // loader does it (`load_svg_bytes_with_size` with the default options); the texture is
    // then found here, not through the loaders (task-153: their lookup and `include_bytes`
    // were most of a part's cost per frame).
    let ctx = ui.ctx();
    let ppp = ui.pixels_per_point();
    let pixels = (art.round_to_pixels(ppp).size() * ppp).round();
    let units = Vec2::new(part.w, part.h) + Vec2::splat(2.0 * part.bleed);
    let linear = egui::TextureOptions::LINEAR;
    let Some(texture) = part_texture(ctx, part.uri, part.svg, pixels, units, linear) else {
        return;
    };
    let mut image = Image::from_texture(texture)
        .fit_to_exact_size(art.size())
        .tint(tint);
    if let Some((angle, origin)) = rot {
        // the pivot is given in the control's rectangle; the image is the art's
        let b = part.bleed;
        let pivot = Vec2::new(
            (origin.x * part.w + b) / (part.w + 2.0 * b),
            (origin.y * part.h + b) / (part.h + 2.0 * b),
        );
        image = image.rotate(angle, pivot);
    }
    image.paint_at(ui, art);
}

impl App {
    /// Asks for the open window `id` (an `egui::Window` of the one viewport, Middle order) to
    /// come to the front at the end of this frame: its command was chosen while it is open.
    /// Its place, size and contents stay (task-283).
    pub(crate) fn raise_window(&mut self, id: egui::Id) {
        if !self.to_front.contains(&id) {
            self.to_front.push(id);
        }
    }

    fn raise_windows(&mut self, ctx: &egui::Context) {
        for id in self.to_front.drain(..) {
            ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
        }
    }

    /// Reports once, in the error banner, that the sound has stopped for good (the rule of
    /// `orb_player::output::Health`); a transient stream error that the sound survives is only
    /// logged by the stream. It runs on every frame, so a device lost while the UI is idle is
    /// reported on the next frame it repaints.
    #[cfg(not(target_arch = "wasm32"))]
    fn check_audio(&mut self, ctx: &egui::Context) {
        // the owner of the stream (task-191): it reopens on the new default device or after a
        // lost one, and says what it did
        if let Some(c) = &mut self.audio {
            let events = c.poll();
            // a lost device and a changed system default are looked for once a second while a
            // stream is open, also while nothing else makes the window repaint; without one
            // (a refused open) the controller's retry is looked at every two seconds
            ctx.request_repaint_after(Duration::from_secs(if c.is_open() { 1 } else { 2 }));
            self.audio_events(events);
            return;
        }
        if self.audio_reported {
            return;
        }
        if let Some(why) = self.audio_health.as_ref().and_then(|h| h.failure()) {
            self.audio_reported = true;
            self.fail(format!("Saída de áudio: {why}"));
        }
    }

    /// The web page's audio (task-172, `docs/web.md`): the worklet's errors (a malformed
    /// message, a panic of its module) are shown once, in the error banner; its output is silent
    /// from then on.
    #[cfg(target_arch = "wasm32")]
    fn check_audio(&mut self, _ctx: &egui::Context) {
        let Some(link) = &mut self.link else {
            return;
        };
        let errors = link.player().take_errors();
        if !errors.is_empty() && !self.audio_reported {
            self.audio_reported = true;
            self.fail(format!("Saída de áudio: {}", errors.join("; ")));
        }
    }

    /// Draws the whole panel in the free area of `ui` and handles the input.
    pub fn show(&mut self, ui: &mut Ui) {
        // what the settings found when they were read or written (task-289)
        if let Some(e) = self.settings.load_error.take() {
            self.fail(e);
        }
        if let Some(n) = self.settings.notice.take() {
            self.status = Some(n);
        }
        self.check_audio(ui.ctx());
        self.detect_double_tap(ui);
        // The theme is always dark (task-127): the colors of the windows assume it. Set on
        // every frame, so a system theme that changes at run time cannot switch it back.
        if ui.ctx().options(|o| o.theme_preference) != egui::ThemePreference::Dark {
            ui.ctx().set_theme(egui::ThemePreference::Dark);
        }
        // a frame drawn outside `show` may have left part textures to rasterize
        flush_part_textures(ui.ctx());
        // a plugin's editor: the plugin's song when it changed (task-201)
        self.embed_refresh();
        // the plugin's live-output line, read before the fit: a line that
        // appears this frame (the first frame included) reserves its strip
        // in this frame's fit, never covering the bottom row for a frame
        self.midi_out_status_refresh();
        // the panel takes the window below the menu bar; status and
        // banner float over it and reserve nothing (`rack_areas`)
        // Android focus (Elton 15/12): landscape + focused instrument
        // fills the screen, no top menu over it. Back (button/gesture,
        // delivered as Escape/BrowserBack) or double-tap leaves focus.
        let content = ui.ctx().content_rect();
        if self.pan_zoom
            && self.focus.is_some()
            && ui.input(|i| {
                i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::BrowserBack)
            })
        {
            self.focus = None;
        }
        let focus_full =
            self.pan_zoom && self.focus.is_some() && content.width() > content.height();
        let (avail, area) = rack_areas(
            content,
            self.menu && !focus_full,
            self.is_plugin(),
            self.status.is_some(),
            self.error_open(),
        );
        let ppp = ui.ctx().pixels_per_point();
        // the classic theme shows the classic skin
        self.apply_theme();
        // the modular rack's runtime skin (Module 5, Passo 1): the modern skin is rebuilt
        // from the base table plus one band per module when the rack changed
        #[cfg(feature = "rack-modular")]
        self.rebuild_rack_skin();
        let skin = self.skin.clone();
        // The fit is uniform at any window shape: the panel keeps its aspect ratio
        // and centers in the area, the desk filling the rest above and below (a
        // portrait phone) or on the sides (landscape). The rows never stretch to
        // fill the height, so the instruments keep their proportions.
        // The crossfade's modern skin (task-268), the same size as the main view when
        // a switch is in progress, so the two skins stay aligned; the main skin
        // already is it when the target is modern. None when no switch is in progress.
        let fade_modern = self.fade.is_some().then(|| {
            if self.theme().is_classic() {
                crate::skin::svg::modern_finish(
                    self.settings.grain,
                    self.settings.grain_hue,
                    self.settings.wood,
                )
            } else {
                skin.clone()
            }
        });
        let layout = skin.layout();
        // the rack keeps the desk margin around the panel ([`PANEL_MARGIN`]),
        // so no row touches the window's edge; the plugin's area already
        // carries the host window's margins (`embed::panel_area`)
        let was_focus = self.focus.is_some();
        // A double-tap on a module opens its focus and must not also
        // toggle the cover zoom (Elton 20/12: the zoom ran first, the
        // framing moved under the finger and the focus never opened).
        // Judged against last frame's view -- what the finger saw; a
        // double-tap anywhere else (the background) toggles the zoom.
        // anywhere on a module's band -- plate, knob, step, lane pad --
        // is not background: the control operates (a knob resets, a step
        // cycles, a lane LOADs) or the plate opens the focus; only the
        // desk and the header toggle the zoom. The transport buttons
        // are not background either (Elton 24/12): a double-tap on
        // play/stop/rewind/ff only activates the button, while the
        // rest of the transport bar toggles the zoom and back.
        let double_on_module = self.double_tap.is_some_and(|p| {
            self.last_rack_view.is_some_and(|v| {
                let q = v.to_panel(p);
                q.x >= 0.0
                    && q.x <= layout.size.x
                    && (layout
                        .row_at(Pos2::new(q.x.clamp(16.0, 525.0), q.y))
                        .is_some()
                        || Self::on_transport_button(layout, q))
            })
        });
        let zoom_consumed =
            self.pan_zoom && !was_focus && self.double_tap.is_some() && !double_on_module;
        let view = if self.is_plugin() {
            View::fit_size(area, ppp, layout.size)
        } else if self.pan_zoom && !was_focus {
            // touch: cover the whole screen, crop panned (no deform)
            self.pan_zoom_view(ui, area, ppp, layout.size, false, !double_on_module)
        } else {
            View::fit_size_margined(area, ppp, layout.size)
        };
        if !was_focus {
            self.last_rack_view = Some(view);
        }
        // The focus mode's double-click: a row opens alone (its skin is built from the
        // rack's), a double-click again closes it.
        if !zoom_consumed {
            self.focus_toggle(ui, &view, layout, &skin);
        }
        // The focus mode: only the focused row is shown, big, on the desk; the rack
        // returns as it was. A skin that cannot focus (the classic's bitmaps, after a
        // theme switch while focused) leaves the focus and the rack shows instead.
        let mut focus_skin: Option<Arc<dyn Skin>> = None;
        if let Some(row) = self.focus {
            match self.focus_skin(&skin, row) {
                Some(f) => focus_skin = Some(f),
                None => self.focus = None,
            }
        }
        let (skin, layout, view) = match &focus_skin {
            Some(focused) => {
                let layout = focused.layout();
                (
                    focused.clone(),
                    layout,
                    // the focused module keeps a margin of desk on every side
                    // ([`FOCUS_MARGIN`]), so it fits whole on a phone instead of
                    // filling the area edge to edge and cutting its right column;
                    // a single-machine plugin keeps only [`SINGLE_MARGIN`], its
                    // window being sized for exactly that desk
                    if focus_full {
                        // instrument covers the whole landscape screen,
                        // nothing over it; the cropped sides are reached
                        // by dragging/pinching, never by deforming
                        self.pan_zoom_view(ui, area, ppp, layout.size, true, false)
                    } else {
                        View::fit_size(
                            area.shrink(if self.single_transport() {
                                SINGLE_MARGIN
                            } else {
                                FOCUS_MARGIN
                            }),
                            ppp,
                            layout.size,
                        )
                    },
                )
            }
            None => {
                // focus just closed by double-tap/back: back to the
                // rack's cover framing this same frame (the double-tap
                // that closed focus must not also toggle the zoom)
                let view = if self.pan_zoom && was_focus && !self.is_plugin() {
                    self.pan_zoom_view(ui, area, ppp, layout.size, false, false)
                } else {
                    view
                };
                (skin.clone(), layout, view)
            }
        };
        let now = ui.input(|i| i.time);
        self.track_resize(ui.ctx(), view.scale * ppp, now);
        // the desk and the panel's shadows, around any skin
        crate::backdrop::paint(ui, avail, &view, layout.size, self.settings.desk);
        self.panel.held = None;

        // Com o browser ou o prompt abertos o painel não recebe tecla nem
        // clique; o banner de erro não bloqueia nada
        // and no clicks of its own.
        if self.is_plugin() {
            // a plugin's editor has no keyboard at all (task-201): the host keeps its keys
            self.holds.clear();
            if self.browser.is_none() && !self.asking() {
                self.focus_click(ui, &view, layout);
            }
        } else if self.browser.is_none() && !self.asking() {
            // a shortcut does what its menu item does (the web's File > Open is the browser's
            // picker, task-172)
            if shortcuts::consume(ui, &shortcuts::NEW) {
                self.command(Cmd::New);
            } else if shortcuts::consume(ui, &shortcuts::OPEN_COLLECTION) {
                // the web's File > Open from Collection... (task-324); natively nothing, but the
                // key is taken and is not Open
                self.command(Cmd::OpenCollection);
            } else if shortcuts::consume(ui, &shortcuts::OPEN_RANDOM) {
                // the web's File > Open Random from Collection (task-326); natively nothing
                self.command(Cmd::OpenRandom);
            } else if shortcuts::consume(ui, &shortcuts::OPEN) {
                self.command(Cmd::Open);
            } else if !self.is_plugin() && shortcuts::consume(ui, &shortcuts::SAVE) {
                self.command(Cmd::Save);
            } else if shortcuts::consume(ui, &shortcuts::MODS_INFO) {
                // Mods > Info (task-336); it needs no song
                self.show_mod_info();
            } else if shortcuts::consume(ui, &shortcuts::INFO) {
                // File > Info (task-310); nothing without a song, as the item is disabled
                if self.link.is_some() {
                    self.show_info();
                }
            } else {
                // Ctrl/Cmd+F and +G: the Options menu's two keyboard modes.
                if shortcuts::consume(ui, &shortcuts::KEYS_SYNTH) {
                    self.key_mode = KeyMode::Synth;
                }
                if shortcuts::consume(ui, &shortcuts::KEYS_PATTERNS) {
                    self.key_mode = KeyMode::Patterns;
                }
                // Ctrl/Cmd+E: the focused row's pattern editor, Edit > 303, 808 or 909 Pattern
                // Editor... (tasks 274, 280 and 281)
                if shortcuts::consume(ui, &shortcuts::PATTERN_EDITOR) {
                    self.open_focused_editor();
                }
                if ui.ctx().text_edit_focused() {
                    // typing in a text field (File > Info, task-117): the other keys are the
                    // field's, not the panel's
                    self.holds.clear();
                } else {
                    self.pattern_keys(ui);
                    self.keyboard(ui);
                }
                self.focus_click(ui, &view, layout);
            }
        } else {
            self.holds.clear();
        }

        // All the panel's input first, through the one controller on the skin's layout, then
        // The 3-M4T1C row: its events (the link hands them back), the decode worker's
        // answer, then the settings box the row's state builds.
        self.studio_frame();
        // a kit downloading in the background lands between frames:
        // keep drawing until it applies, or stopped the status stays
        // "Baixando kit…" and the kit never switches (Elton 13/12)
        if self.kit_pending.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        // the skin draws the state (task-266).
        // the rack menu's hit areas (Module 5, Passo 2): the background and the module
        // bands go UNDER the controls, so a right-click on a control opens no menu
        // (Decide 2) and a right-click on empty panel space opens the rack's; the
        // areas are installed before `panel_input` because egui gives the click to
        // the widget added last — the plan's "after panel_input" would put the
        // background on top and steal every control's click
        #[cfg(feature = "rack-modular")]
        self.rack_menu_hits.clear();
        #[cfg(feature = "rack-modular")]
        if self.focus.is_none() && self.browser.is_none() && !self.asking() {
            self.rack_background_input(ui, &view, layout);
        }
        // While the MIDI Clock is followed, the tempo knob is locked (D8): the clock owns
        // the tempo, and Link::push drops the panel's tempo messages. Native only:
        // `App::midi` does not exist on wasm32, where there is no MIDI runtime.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(link) = &mut self.link {
            link.set_tempo_locked(self.midi.as_ref().is_some_and(|m| m.syncing()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.studio_drop(ui, &view, layout);
        let pressed = self.panel_input(ui, &view, layout);
        // Drain what this input just emitted (kit choices above all)
        // in the same frame: studio_frame ran before panel_input, and
        // stopped on the phone no further frame is drawn, so a batched
        // tap's choice sat in panel.events with no status, no download
        // and no sound change (Elton, 17/12, APK 2.0.21).
        self.studio_frame();
        let lit = self.note_lights(ui, now);
        if layout.logo.is_some() && self.logo_anim && self.logo_start.is_none() {
            // once per app start, from the first frame the logo is drawn
            self.logo_start = Some(now);
        }
        let logo_t = logo_anim::time_now(now, self.logo_start.filter(|_| self.logo_anim));
        // (during a fade the modern skin is drawn under the classic one, so the picture
        // stays in the frame, task-268)
        let splash = if self.fade.is_some() || layout.controls.iter().any(|c| c.kind == "modview") {
            self.panel_splash_texture(ui.ctx())
        } else {
            None
        };
        self.splash_in_frame = splash.as_ref().map(|t| t.size());
        // the crossfade's alpha of this frame and the classic skin it fades (task-268)
        let fading = match (self.fade.as_mut(), self.classic.as_ref()) {
            (Some(fade), Some(classic)) => Some((fade.alpha(now), classic.clone())),
            _ => None,
        };
        // the kit LCDs' "…" while a choice resolves/downloads
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.panel.drum_kit_loading = [self.drum_kit_pending(0), self.drum_kit_pending(1)];
        }
        {
            let hidden = |c: &crate::skin::Ctl| self.hidden(&c.id) || self.panel.hidden(c);
            let frame = Frame {
                panel: &self.panel,
                pressed: &pressed,
                now,
                lit: &lit,
                plugin: self.is_plugin(),
                hidden: &hidden,
                logo_t,
                mod_name: &self.doc.mod_name,
                splash: splash.as_ref(),
                kit_strip_extended: self.settings.kit_strip_extended,
            };
            if self.focus.is_none()
                && let Some((alpha, classic)) = &fading
            {
                // The crossfade (task-268): the modern skin, then the classic image over it.
                // Both are live; the desk and the shadows above are the target skin's. The
                // modern skin is the same size as the main view, so it stays
                // aligned with it.
                let modern = fade_modern.as_ref().expect("a switch is in progress");
                // the same margined fit as the main view, so the two skins
                // stay aligned with it (the plugin never crossfades)
                let mview = View::fit_size_margined(area, ppp, modern.layout().size);
                modern.paint(ui, &mview, &frame);
                let cview = View::fit_size_margined(area, ppp, classic.layout().size);
                classic.paint_over(ui, &cview, &frame, *alpha);
                ui.ctx().request_repaint();
            } else {
                // in focus the crossfade stays out: only the focused row is drawn
                skin.paint(ui, &view, &frame);
            }
        }
        // The GENERATE menu, above the panel and after its controls (a press of the RNDM
        // button has already opened or closed it this frame).
        self.generate_ui(ui, &view, layout);
        // The focus mode's way back: a button at the desk's top-left, below the menu
        // bar, never over the module (the module is centered; the button sits in the
        // desk above it). Not while the focus is pinned on a single-machine
        // plugin's row: there is no rack to go back to.
        if self.focus.is_some() && !self.focus_pinned && !focus_full {
            let rect =
                Rect::from_min_size(avail.min + Vec2::new(12.0, 12.0), Vec2::new(96.0, 28.0));
            self.focus_back = Some(rect);
            if ui.put(rect, egui::Button::new("‹ Back")).clicked() {
                self.focus = None;
            }
        } else {
            self.focus_back = None;
        }
        self.overlay_alpha = match &fading {
            Some((alpha, _)) => *alpha,
            None => f32::from(self.theme().is_classic()),
        };
        if self.fade.is_some_and(|f| f.done(now)) {
            let to = self.fade.take().map_or(0.0, |f| f.to);
            if to == 0.0 {
                self.classic = None;
            }
            self.overlay_alpha = to;
        }
        // a plugin's LEDs, menus and resize corner (task-201)
        self.plugin_ui(ui, &view, layout.size, now);

        // Send what was done, take what the engine did (the panel follows playback).
        self.note_edits();
        #[cfg(not(target_arch = "wasm32"))]
        let mut midi_err: Option<String> = None;
        #[cfg(not(target_arch = "wasm32"))]
        let mut midi_persist = false;
        if let Some(link) = &mut self.link {
            let before = link.recorded_revision();
            // MIDI input (task-188, task-184): drain the port, run the router (Standard Mapping
            // and/or MIDI Clock) against the snapshot, and send the resulting Commands to the
            // engine as the panel's own. The master clock bytes go out over the output port
            // inside `tick`. Applied before `sync` so the panel follows this frame's moves.
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(midi) = self.midi.as_mut() {
                // The shared live rig (standalone = one instance): every
                // port, source-aware, playing over the patterns.
                let snap = *link.player().snapshot();
                let tick = midi.tick(&mut self.panel, &snap);
                if !tick.commands.is_empty() {
                    link.send(tick.commands);
                }
                if let Some(status) = tick.status {
                    self.status = Some(status);
                }
                if tick.load.is_some() {
                    // Declared, not silent: the standalone has no
                    // prev/next collection navigation (the Live
                    // PA loads per instance from its catalog).
                    self.status = Some(
                        "Load anterior/próxima: sem navegação de coleção no standalone".into(),
                    );
                }
                midi_persist = tick.persist;
                if let Some(e) = midi.error.take() {
                    midi_err = Some(e);
                }
            }
            link.sync(&mut self.panel);
            // a plugin's Play light is its preview, not the engine's play state: the host's
            // transport does not light it (task-217)
            if let Some(on) = self.plugin.as_ref().and_then(|p| p.embed.previewing()) {
                self.panel.transport.playing = on;
            }
            // a merge of the recording changed the song's tracks: an edit
            self.doc.modified |= link.recorded_revision() != before;
            // The repaint rule (task-153, docs/ui_spec.md section 16): at the meter rate while
            // the engine's side of the panel moves, else not at all (input repaints). Without
            // a working audio stream the snapshot never moves.
            // (a plugin's engine runs in the host)
            #[cfg(not(target_arch = "wasm32"))]
            let sound = (self.audio_health.is_some() && !self.audio_reported)
                || self.audio.as_ref().is_some_and(|c| c.is_open())
                || self.plugin.is_some();
            // the web page's worklet plays while the page is open (its errors: `check_audio`)
            #[cfg(target_arch = "wasm32")]
            let sound = !self.audio_reported;
            if sound && link.moving(&self.panel) {
                ui.ctx().request_repaint_after(METER_FRAME);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if midi_persist {
            self.persist_midi_runtime();
        }
        // a MIDI port error from this frame's tick, shown once (deferred so it does not borrow
        // self while the link is held above)
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(e) = midi_err {
            self.fail(e);
        }
        // the 303's lit note in pitch mode goes out by itself
        if let Some(t) = self.panel.next_change(now) {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(t - now));
        }
        self.embed_focused_section();
        self.status_bar(ui);
        let ctx = ui.ctx().clone();
        // o banner de erro: não-modal, não bloqueia nada fora dele
        self.error_banner_ui(&ctx);
        if self.menu && !focus_full {
            self.menu_bar(ui);
        }
        self.browse(&ctx);
        self.prompt_ui(&ctx);
        self.init_song_ui(&ctx);
        self.info_ui(&ctx);
        self.pattern_editors_ui(&ctx);
        self.drum_editors_ui(&ctx);
        self.about_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.style_download_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.collection_browser_ui(&ctx);
        self.key_help_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.audio_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.midi_ui(&ctx);
        self.master_ui(&ctx);
        #[cfg(feature = "rack-modular")]
        self.dedicated_window_ui(&ctx);
        self.plugin_usage_ui(&ctx);
        self.routing_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.controller_ui(&ctx);
        self.mod_info_ui(&ctx);
        // Self-update: Android APK + desktop standalone; never the
        // plugin editor (the host owns updates there), never web.
        #[cfg(not(target_arch = "wasm32"))]
        if !self.is_plugin() {
            crate::update::update_ui(&ctx);
        }
        #[cfg(target_arch = "wasm32")]
        self.web_download_ui(&ctx);
        #[cfg(target_arch = "wasm32")]
        self.github_ui(&ctx);
        self.raise_windows(&ctx);
        self.poll_export(&ctx);
        if let Some(text) = self.clip_text.take() {
            ctx.copy_text(text);
        }
        self.update_title(&ctx);
        self.close_if_allowed(&ctx);
        // the part textures this frame drew as placeholders, rasterized together
        flush_part_textures(&ctx);
        // radio mode of the standalone app (task-339): the downloads land, the song
        // plays, the next one opens at the loop end; nothing in the plugin
        #[cfg(not(target_arch = "wasm32"))]
        {
            // a radio download in flight keeps the frame (and its progress
            // status) moving until the answer lands
            if self.radio_busy() {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            self.radio_frame();
        }
        // the mod downloads of the standalone app (the unified installers): the
        // standard mods of the first opening, and the mod of a song whose mod is
        // not installed; nothing in the plugin
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.mod_downloads_busy()
                || self.drum_kit_apply.is_some()
                || self.mods_refresh.is_some()
                || self.sampler_file.is_some()
                || self.sampler_decode.is_some()
            {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            self.drum_kit_apply_frame();
            self.mods_refresh_frame();
            self.mod_download_frame();
        }
        self.shown += 1;
        if self.shown == 2 {
            // the first frame draws no part (`track_resize`): the second is the first complete
            start_stats("first complete frame");
        }
        // a plugin's own windows over the panel (the single-machine picker's question)
        if let Some(e) = self.embed() {
            e.show_windows(ui);
        }
    }

    /// Notes a change of the panel's pixel scale (a resize, a move to another display): until
    /// it has not changed for `RESIZE_SETTLE_S`, a part missing at the new size is drawn from
    /// its texture at the old size, and the frame after the settling rasterizes the new size.
    ///
    /// The window's first frame rasterizes nothing: eframe draws it before the window has its
    /// size (a content area of 20000 x 20000 points was seen on macOS, task-179), and the
    /// filtered parts at that size took seconds. It draws the desk only and asks for the next
    /// frame at once.
    fn track_resize(&mut self, ctx: &egui::Context, px_scale: f32, now: f64) {
        let first = self.last_px_scale.is_none();
        if self
            .last_px_scale
            .is_some_and(|s| (s - px_scale).abs() > 1e-4)
        {
            self.resize_until = now + RESIZE_SETTLE_S;
        }
        self.last_px_scale = Some(px_scale);
        let until = self.resize_until;
        let shot = self.shot.is_some();
        ctx.data_mut(|d| {
            d.insert_temp(resize_id(), until);
            d.insert_temp(first_frame_id(), first);
            // a screenshot takes the parts at their full size, no preview
            d.insert_temp(no_preview_id(), shot);
        });
        if first {
            ctx.request_repaint();
        } else if now < until {
            ctx.request_repaint_after(Duration::from_secs_f64(until - now));
        }
    }

    /// The Edit menu's keys: Ctrl/Cmd+Z and +D, and egui's Cut, Copy and Paste events
    /// (docs/ui_spec.md section 16). A Cut or Copy while a window's text is selected is the
    /// text's.
    fn pattern_keys(&mut self, ui: &Ui) {
        if shortcuts::consume(ui, &shortcuts::UNDO) {
            self.command(Cmd::Undo);
        }
        if shortcuts::consume(ui, &shortcuts::DUPLICATE) {
            self.command(Cmd::DuplicatePattern);
        }
        let text_selected = ui
            .ctx()
            .plugin_opt::<LabelSelectionState>()
            .is_some_and(|s| s.lock().has_selection());
        for e in ui.input(|i| i.events.clone()) {
            match e {
                egui::Event::Cut if !text_selected => self.command(Cmd::CutPattern),
                egui::Event::Copy if !text_selected => self.command(Cmd::CopyPattern),
                egui::Event::Paste(text) => self.paste_text(&text),
                _ => {}
            }
        }
    }

    /// The splash picture of the kit that plays, as a texture (cached per kit, shared by the
    /// 808's mod window and Mods > Info); None when there is none.
    pub(crate) fn splash_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        if self.splash.as_ref().is_none_or(|(k, _)| *k != self.doc.kit) {
            let tex = crate::session::splash_image(&self.doc.kit)
                .map(|c| ctx.load_texture("mod-splash", c, egui::TextureOptions::LINEAR));
            self.splash = Some((self.doc.kit.clone(), tex));
        }
        self.splash.as_ref().and_then(|(_, t)| t.clone())
    }

    /// The picture of the 808's mod window: the splash of the kit that plays, or the embedded
    /// standard mod's when the kit has none or it does not decode (task-309). Mods > Info uses
    /// [`App::splash_texture`] and still says the mod has none.
    pub(crate) fn panel_splash_texture(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<egui::TextureHandle> {
        if let Some(t) = self.splash_texture(ctx) {
            return Some(t);
        }
        self.standard_splash
            .get_or_insert_with(|| {
                crate::session::splash_image(&orb_cli::mods::Kit::Standard)
                    .map(|c| ctx.load_texture("standard-splash", c, egui::TextureOptions::LINEAR))
            })
            .clone()
    }

    /// With `--screenshot`: after a few frames (the SVGs are loaded and rasterized) save the
    /// window to the file and quit. Each frame of the window calls it after [`App::show`].
    pub fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else {
            return;
        };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.frames == 8 && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            ctx.request_screenshot(Box::new(move |image: std::sync::Arc<egui::ColorImage>| {
                save_png(&path, &image).expect("writing the screenshot");
                crate::crash::end_process(0);
            }));
        }
    }
}

/// Saves an egui screenshot as a PNG (`--screenshot`).
pub fn save_png(path: &PathBuf, image: &egui::ColorImage) -> Result<(), image::ImageError> {
    let [w, h] = image.size;
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in &image.pixels {
        raw.extend_from_slice(&p.to_array());
    }
    image::save_buffer(path, &raw, w as u32, h as u32, image::ColorType::Rgba8)
}

#[cfg(test)]
mod refine_tests {
    use super::*;

    fn pending(ctx: &egui::Context, size: [u32; 2]) -> PendingTexture {
        let part = art::PartSet::embedded().part("bg_tr909_909").expect("part");
        PendingTexture {
            #[cfg(target_arch = "wasm32")]
            key: (0, size[0], size[1]),
            #[cfg(target_arch = "wasm32")]
            fresh: false,
            svg: part.svg,
            size,
            preview: Some([size[0] / 4, size[1] / 4]),
            handle: ctx.load_texture(
                "refine-test",
                egui::ColorImage::filled([1, 1], Color32::TRANSPARENT),
                egui::TextureOptions::LINEAR,
            ),
            options: egui::TextureOptions::LINEAR,
        }
    }

    /// The Android refinement (Elton 20/12): after a zoom settles every
    /// preview part reaches its full size, one image at a time; a stale
    /// generation (the zoom moved again) refines nothing.
    #[test]
    fn sequential_refinement_reaches_full_size_and_stale_stops() {
        let ctx = egui::Context::default();
        let generation = REFINE_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        let a = pending(&ctx, [800, 200]);
        let b = pending(&ctx, [400, 100]);
        let (ha, hb) = (a.handle.clone(), b.handle.clone());
        refine_sequential(&ctx, vec![b, a], generation);
        assert_eq!(ha.size(), [800, 200]);
        assert_eq!(hb.size(), [400, 100]);
        let stale = pending(&ctx, [800, 200]);
        let hs = stale.handle.clone();
        refine_sequential(&ctx, vec![stale], generation - 1);
        assert_eq!(hs.size(), [1, 1], "a superseded refinement does nothing");
    }
}
