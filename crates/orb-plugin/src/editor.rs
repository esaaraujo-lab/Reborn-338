//! The editor (task-201, `docs/plugin.md` section 10): orb-ui's panel in the host's plugin
//! window, through nice-plug's egui adapter (egui-baseview on wgpu).
//!
//! - [`OrbEditor`] is nice-plug's `Editor`: its size is the state's (`editor_size`), the host may
//!   resize it to any size ([`resize_hint`], [`adjust_logical`]) and the panel is letterboxed in
//!   it, the panel's resize corner asks the host for the panel's exact fit (height = panel height
//!   at the width + the unscaled menu bar), and each open spawns a new egui window with a new
//!   [`orb_ui::app::App`].
//! - [`PluginPort`] is the panel's player ([`orb_ui::link::Port`]): a control's message sets its
//!   host parameter (so the host records and saves it; during the preview it goes to the preview
//!   set instead), a pattern edit goes to [`OrbParams::edit`], Play and Stop enter and leave the
//!   preview (task-217), the rest of the transport is dropped.
//! - [`EditorEmbed`] is the plugin's side of the panel ([`orb_ui::embed::Embed`]): the song, File >
//!   Open and New, the mod.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::error::Error;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::{LogicalSize, NativeSize, Size};
use nice_plug::editor::{EditorHandle, HostCallbacks, HostMethods, SpawnedEditor};
use nice_plug::prelude::*;
use nice_plug_egui::baseview::{Error as BaseviewError, HandlerError, Window, WindowSize};
use nice_plug_egui::{
    EguiEditorHandle, EguiEditorState, EguiNiceSettings, Frame, KeyCapture, NiceEguiApp,
    RepaintNotifier, create_egui_editor,
};
use orb_engine::frame::{Engine, LoadRefused};
use orb_engine::samples::SampleSet;
use orb_engine::song::Song;
use orb_player::{Command, Snapshot, Tracks};
use orb_ui::app::{App, SINGLE_MARGIN};
use orb_ui::embed::{
    Embed, LearnControl, LearnStatus, LiveMidiSettings, LiveModTarget as UiLiveTarget, MARGIN_X,
    MARGIN_Y, MENU_H, PluginMode, SongView,
};
use orb_ui::layout::{MIN_WINDOW_H, MIN_WINDOW_W, PANEL_H, PANEL_W};
use orb_ui::link::{Link, Port};
use orb_ui::settings::Settings;

use crate::clip;
use crate::drag::{self, Pending};
use crate::gesture::Gestures;
use crate::instance::{self, Kit, LiveSettings, LiveTarget, Mode, OrbParams, ROWS};
use crate::params::{self, SPECS, Target};
use crate::plugin_log;

/// The editor's size before the state has one, in logical points: the panel at its native
/// size, the margins of desk beside it (`orb_ui::embed::MARGIN_X`, `MARGIN_Y`) and the menu bar
/// above: 656 x 762.
pub const DEFAULT_SIZE: (u32, u32) = (
    PANEL_W as u32 + 2 * MARGIN_X as u32,
    PANEL_H as u32 + MENU_H as u32 + 2 * MARGIN_Y as u32,
);

/// The single row's layout size (logical points): the compact transport strip
/// (592 x 50 plus a 2-point gap) over every row's focused skin (592 x 115,
/// `SvgSkin::single_skin`, orb-ui `the_single_skin_holds_the_transport_and_one_row`).
const FOCUSED_ROW_SIZE: (f32, f32) = (592.0, 167.0);

/// The single-machine editor's window (logical points): its transport strip and
/// focused row fitted in the panel area with the menu bar and the single's own
/// small desk margin (`SINGLE_MARGIN`) around it, so a single opens as its own
/// window, only its instrument and its transport, without the rack's dark
/// empty area and with a smaller header than the old focus margin gave it:
/// 636 x 201 (the row still fits at 1:1). Exactly the old default (656 x
/// 221, [`OLD_SINGLE_SIZE`]) migrates to it; any other saved single size
/// is kept, as a resized window is.
pub fn single_size() -> (u32, u32) {
    (
        (FOCUSED_ROW_SIZE.0 + 2.0 * MARGIN_X + 2.0 * SINGLE_MARGIN) as u32,
        (FOCUSED_ROW_SIZE.1 + MENU_H + 2.0 * MARGIN_Y + 2.0 * SINGLE_MARGIN) as u32,
    )
}

/// The single's window before the smaller header (the focus margin's
/// 656 x 221): a state saved at exactly this size was the old default,
/// never a resize the user chose, so it migrates to [`single_size`]
/// instead of reopening with the big empty header.
const OLD_SINGLE_SIZE: (u32, u32) = (656, 221);

/// The engine frames after which the panel takes the engine's values again after it set a
/// parameter: the host passes the change to `process` in its next buffer, so this is longer
/// than any buffer a host uses (8192 frames, 186 ms).
pub const FOLLOW_FRAMES: u64 = 8192;

/// How the host may resize the editor (VST3 `IPlugView::canResize`; the CLAP format, dropped in
/// task-278, had `gui.can_resize` and `gui.get_resize_hints`) and for baseview's window: both ways,
/// to any size of at least `MIN_WINDOW_W` x `MIN_WINDOW_H` (536 x 580, the standalone window's
/// minimum, task-297), with no aspect ratio. The editor takes any size the host gives
/// ([`adjust_logical`]) and letterboxes the panel in it (task-234, the user's decision of
/// 2026-11-17; `docs/plugin.md` section 10). A single uses a shorter minimum (its
/// instrument's window height) through [`OrbEditor::hint`], so the host does not force it
/// back to the rack's height.
pub fn resize_hint() -> ResizeHint {
    ResizeHint::RESIZABLE.with_min_max_logical_size(
        Some(LogicalSize {
            width: MIN_WINDOW_W,
            height: MIN_WINDOW_H,
        }),
        None,
    )
}

/// The size (logical points) the editor takes for a size `new` the host proposes (CLAP
/// `gui.adjust_size`, VST3 `IPlugView::checkSizeConstraint`): the host's size itself, at least
/// `MIN_WINDOW_W` wide and `min_h` tall, with no maximum. The panel is letterboxed in
/// whatever size the window has (orb-ui `View::fit`). Any answer that changed the host's size
/// failed somewhere (task-234, `docs/plugin.md` section 10): Live (VST3) and Bitwig (CLAP)
/// ask on every mouse event of a drag and make the answer the window's size, so an answer
/// that depended on the window's current size flipped; REAPER (CLAP) sets the editor to the
/// answer but keeps its own window at the size it asked for, so a larger answer was cropped.
pub fn adjust_logical_min(new: (f64, f64), min_h: f64) -> (f64, f64) {
    let min = (MIN_WINDOW_W as f64, min_h);
    // NaN (none seen) becomes the minimum
    (new.0.max(min.0), new.1.max(min.1))
}

/// The size (logical points) the editor takes for a size `new` the host proposes: the host's
/// size itself, at least the minimum of [`resize_hint`] (536 x 580), with no maximum.
pub fn adjust_logical(new: (f64, f64)) -> (f64, f64) {
    adjust_logical_min(new, MIN_WINDOW_H as f64)
}

/// The editor window's handle: egui's, taking the host's sizes ([`adjust_logical`]).
pub struct OrbHandle {
    inner: EguiEditorHandle,
    /// The window's way to the host, told of `set_parent` and `set_size` ([`HostProxy`]).
    route: Option<HostRoute>,
    /// The editor's minimum height (logical points): a single's instrument window, the
    /// rack's minimum otherwise, so the host does not force a single back to the rack's
    /// height ([`adjust_size`]).
    min_h: f64,
}

impl EditorHandle for OrbHandle {
    type Window = Window;
    type Error = BaseviewError;

    fn run_until_closed(window: Self::Window) -> Result<(), Self::Error> {
        guard_err("run", || EguiEditorHandle::run_until_closed(window))
    }

    fn set_parent(
        &self,
        parent: ParentWindowHandle,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        size_log(format_args!("set_parent"));
        guard_err("set_parent", || {
            let r = self.inner.set_parent(parent, window);
            if r.is_ok()
                && let Some(route) = &self.route
            {
                route.set_parented();
            }
            r
        })
    }

    fn show(&self, window: &Self::Window) -> Result<(), Self::Error> {
        guard_err("show", || self.inner.show(window))
    }

    fn hide(&self, window: &Self::Window) -> Result<(), Self::Error> {
        guard_err("hide", || self.inner.hide(window))
    }

    fn set_size(
        &self,
        new_size: NativeSize<u32>,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        size_log(format_args!(
            "set_size {}x{}",
            new_size.width, new_size.height
        ));
        guard_err("set_size", || match &self.route {
            Some(route) => route.host_sizing(|| self.inner.set_size(new_size, window)),
            None => self.inner.set_size(new_size, window),
        })
    }

    fn host_main_thread_callback(&self, window: &Self::Window) {
        let _ = guard("host_main_thread_callback", || {
            self.inner.host_main_thread_callback(window)
        });
    }

    /// A size of the rule for the host's (CLAP `gui.adjust_size`, VST3 `checkSizeConstraint`;
    /// [`adjust_logical`]).
    fn adjust_size(
        &self,
        new_size: NativeSize<u32>,
        window: &Self::Window,
    ) -> Option<NativeSize<u32>> {
        // a panic accepts the host's size as it is (`Some` of it: CLAP `adjust_size` true with
        // the size unchanged, VST3 `checkSizeConstraint` kResultOk, nice-plug 0.4.2
        // wrapper/vst3/view.rs 758-772; `None` would refuse it)
        guard("adjust_size", || {
            let cur = window.size();
            let scale = cur.scale_factor;
            let l = new_size.cast::<f64>().to_logical(scale);
            let (w, h) = adjust_logical_min((l.width, l.height), self.min_h);
            // the host's size given back as it came (no round trip through logical points)
            let a = if (w, h) == (l.width, l.height) {
                new_size
            } else {
                NativeSize::from_size(Size::Logical(LogicalSize::new(w, h)), scale)
            };
            size_log(format_args!(
                "adjust_size {}x{} (scale {scale}, window {}x{}) -> {}x{}",
                new_size.width,
                new_size.height,
                cur.logical.width,
                cur.logical.height,
                a.width,
                a.height
            ));
            Some(a)
        })
        .unwrap_or(Some(new_size))
    }

    fn set_fallback_scale_factor(
        &self,
        scale_factor: f64,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        guard_err("set_fallback_scale_factor", || {
            self.inner.set_fallback_scale_factor(scale_factor, window)
        })
    }

    fn on_virtual_key_from_host(
        &self,
        key_code: VirtualKeyCode,
        is_down: bool,
        modifiers: Modifiers,
    ) -> bool {
        guard("on_virtual_key_from_host", || {
            self.inner
                .on_virtual_key_from_host(key_code, is_down, modifiers)
        })
        .unwrap_or(false)
    }

    fn state_changed(&self) {
        let _ = guard("state_changed", || self.inner.state_changed());
    }

    fn param_value_changed(&self, id: &str, normalized_value: f32) {
        let _ = guard("param_value_changed", || {
            self.inner.param_value_changed(id, normalized_value)
        });
    }

    fn param_modulation_changed(&self, id: &str, modulation_offset: f32) {
        let _ = guard("param_modulation_changed", || {
            self.inner.param_modulation_changed(id, modulation_offset)
        });
    }
}

/// Runs `f`, an editor entry point the host calls through nice-plug's `extern "C"` functions:
/// a panic there cannot unwind and aborts the host (the user's Reaper check, task-201). A
/// panic becomes an error, logged; the host gets no editor, or the call does nothing.
pub(crate) fn guard<T>(what: &str, f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let msg = p
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic".into());
        let e = format!("the editor's {what} panicked: {msg}");
        nice_plug::nice_error!("{e}");
        e
    })
}

/// [`guard`] for a call that returns a window error.
fn guard_err<T>(
    what: &str,
    f: impl FnOnce() -> Result<T, BaseviewError>,
) -> Result<T, BaseviewError> {
    guard(what, f).unwrap_or_else(|e| Err(BaseviewError::from(HandlerError::from_boxed(e.into()))))
}

/// The plugin's editor.
pub struct OrbEditor {
    params: Arc<OrbParams>,
    /// The window's scale factor last seen (logical to physical), for [`Editor::size`].
    scale: Arc<Mutex<f64>>,
}

impl OrbEditor {
    pub fn new(params: Arc<OrbParams>) -> Self {
        OrbEditor {
            params,
            scale: Arc::new(Mutex::new(1.0)),
        }
    }

    /// Whether this plugin shows only its own row (a fixed single): the focus row exists.
    /// A module single keeps the full rack.
    fn is_single(&self) -> bool {
        self.params
            .kind()
            .and_then(|k| crate::single::focus_row_or_default(k, self.params.instance()))
            .is_some()
    }

    /// How the host may resize the editor: a single may be as short as its instrument's
    /// window, so the host does not force it back to the rack's height; the rack keeps its
    /// minimum ([`resize_hint`]).
    fn hint(&self) -> ResizeHint {
        if self.is_single() {
            ResizeHint::RESIZABLE.with_min_max_logical_size(
                Some(LogicalSize {
                    width: MIN_WINDOW_W,
                    height: single_size().1 as f32,
                }),
                None,
            )
        } else {
            resize_hint()
        }
    }

    /// The size the state keeps, or [`DEFAULT_SIZE`] (logical points). A single opens at
    /// its instrument's size ([`single_size`]): a saved size from when the single showed
    /// the full rack (at least the rack's minimum height) is discarded, and so is a saved
    /// size shorter than the single with its transport strip (the old 656 x 169 window
    /// would crop it), and exactly the old default 656 x 221
    /// ([`OLD_SINGLE_SIZE`]) migrates to the smaller header; a saved
    /// single size in between is kept, so the single never reopens as
    /// the tall rack window nor too short for its transport, and a
    /// window the user resized stays resized.
    pub fn logical_size(&self) -> (u32, u32) {
        if self.is_single() {
            if let Some((w, h)) = self.params.editor_size()
                && (w, h) != OLD_SINGLE_SIZE
                && (single_size().1..MIN_WINDOW_H as u32).contains(&h)
            {
                return (w, h);
            }
            return single_size();
        }
        self.params.editor_size().unwrap_or(DEFAULT_SIZE)
    }
}

impl Editor for OrbEditor {
    type Handle = OrbHandle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn Error>> {
        guard("spawn", || {
            self.open(
                parent,
                wait_for_parent,
                fallback_scale_factor,
                gui_context,
                host,
            )
        })
        .unwrap_or_else(|e| Err(e.into()))
    }

    fn size(&self) -> NativeSize<u32> {
        // a panic gives the default size
        guard("size", || {
            let (w, h) = self.logical_size();
            let scale = *self.scale.lock().unwrap_or_else(|e| e.into_inner());
            let s =
                NativeSize::from_size(Size::Logical(LogicalSize::new(w as f64, h as f64)), scale);
            size_log(format_args!("size -> {}x{}", s.width, s.height));
            s
        })
        .unwrap_or_else(|_| NativeSize::new(DEFAULT_SIZE.0, DEFAULT_SIZE.1))
    }

    fn resize_hint(&self) -> ResizeHint {
        size_log(format_args!("resize_hint"));
        guard("resize_hint", || self.hint()).unwrap_or_default()
    }
}

impl OrbEditor {
    /// [`Editor::spawn`], under [`guard`].
    fn open(
        &self,
        parent: Option<ParentWindowHandle>,
        wait_for_parent: bool,
        fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<OrbHandle>, Box<dyn Error>> {
        let (w, h) = self.logical_size();
        let state =
            EguiEditorState::from_size(Size::Logical(LogicalSize::new(w as f64, h as f64)), 1.0);
        plugin_log::init();
        plugin_log::line(format_args!(
            "editor: spawn, {w}x{h} pt, parent {parent:?}, wait for parent {wait_for_parent}"
        ));
        let settings = EguiNiceSettings::new()
            .with_tile(crate::NAME)
            .with_resize_hint(self.hint())
            .with_graphics_config(plugin_log::graphics_config());
        // the host's callbacks through a proxy, so that the resize corner reaches them
        let (route, host) = match host {
            Some(h) => {
                let (route, proxy) = HostRoute::register(h.callbacks, self.scale.clone());
                // VST3 gives the parent here; CLAP gives none until `gui.set_parent`
                if parent.is_some() {
                    route.set_parented();
                }
                let h = HostMethods {
                    callbacks: proxy,
                    main_thread_caller: h.main_thread_caller,
                };
                (Some(route), Some(h))
            }
            None => (None, None),
        };
        let notifier = RepaintNotifier::new();
        let handle_route = route.clone();
        let app = EditorApp {
            params: self.params.clone(),
            scale: self.scale.clone(),
            route,
            drag: Pending::default(),
            notifier: notifier.clone(),
            clock: None,
            app: None,
            doc_serial: 0,
            probe: None,
        };
        let editor = create_egui_editor(state, notifier, settings, app)
            .ok_or("the egui editor could not be made")?;
        let s = editor.spawn(
            parent,
            wait_for_parent,
            fallback_scale_factor,
            gui_context,
            host,
        )?;
        Ok(SpawnedEditor {
            handle: OrbHandle {
                inner: s.handle,
                route: handle_route,
                min_h: if self.is_single() {
                    single_size().1 as f64
                } else {
                    MIN_WINDOW_H as f64
                },
            },
            window: s.window,
        })
    }
}

/// The egui app of one open editor window.
struct EditorApp {
    params: Arc<OrbParams>,
    scale: Arc<Mutex<f64>>,
    route: Option<HostRoute>,
    /// The clip of a pattern drag-out, from the panel's frame to the native drag after it.
    drag: Pending,
    /// egui-baseview's realtime-safe repaint flag, polled by its window timer (1/64 s).
    notifier: RepaintNotifier,
    /// egui's repaint requests, turned into `notifier` at their time ([`RepaintClock`]).
    clock: Option<RepaintClock>,
    app: Option<App>,
    /// The panel's document serial the sampler samples were last restored for: the panel
    /// is rebuilt on a doc revision change, so a new serial restores the samples from the
    /// document instead of saving the fresh panel's empty lanes over them.
    doc_serial: u64,
    /// The window's diagnostics while the plugin log is on (task-260).
    probe: Option<plugin_log::Probe>,
}

impl NiceEguiApp for EditorApp {
    fn build(
        &mut self,
        egui_ctx: egui::Context,
        gui_context: GuiContext,
        frame: &mut Frame,
    ) -> Result<(), HandlerError> {
        frame.set_key_capture(KeyCapture::IgnoreAll);
        self.probe = guard("build", || {
            plugin_log::Probe::start(frame.baseview_window())
        })
        .ok()
        .flatten();
        // egui's repaint requests go through the clock, not egui-baseview's waker (RepaintClock)
        let clock = RepaintClock::start({
            let n = self.notifier.clone();
            move || n.request_repaint()
        });
        let requests = clock.handle();
        egui_ctx.set_request_repaint_callback(move |info| requests.request_after(info.delay));
        self.clock = Some(clock);
        // a panic leaves the window empty (`guard`)
        self.app = guard("build", || {
            egui_extras::install_image_loaders(&egui_ctx);
            // the system fonts behind egui's own, as eframe adds them in the standalone app
            egui_ctx.add_font_provider(Arc::new(
                egui_system_font_provider::SystemFontProvider::new(),
            ));
            egui_ctx.set_theme(egui::ThemePreference::Dark);
            debug_assert!(
                has_fonts(),
                "egui has no fonts: its `default_fonts` feature is off (every text would be boxes)"
            );
            let mut app = editor_app_with(
                self.params.clone(),
                gui_context,
                Settings::load(),
                self.route.clone(),
                Some(self.drag.clone()),
            );
            // Edit > Paste Pattern reads the system clipboard directly (task-287; the tests
            // build the app with `editor_app*`, which keep a memory clipboard)
            app.clipboard = orb_ui::clipboard::Clipboard::System;
            // the logo animation only for a new instance (task-219)
            if self.params.take_intro() {
                app.enable_logo_anim();
            }
            app
        })
        .ok();
        Ok(())
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        if let Some(p) = &mut self.probe {
            p.frame(ui.ctx().content_rect().size(), ui.ctx().pixels_per_point());
        }
        // a single-machine plugin shows only its own row (Fase 1b): the focus mode,
        // pinned on that row, so the Back button cannot open the whole rack; the
        // rack and a module single keep the full panel. With no instance picked
        // yet — the first open, and after File > New, which clears the pick —
        // the kind's first fixed instance is the row, so the single never shows
        // the full rack
        if let Some(app) = &mut self.app {
            let row = self
                .params
                .kind()
                .and_then(|k| crate::single::focus_row_or_default(k, self.params.instance()));
            app.focus_pinned = row.is_some();
            app.focus = row;
        }
        // Song mode plays the song (its arrangement and automations): the panel's song mode
        // follows the plugin's mode, so the 707's per-bar automation applies
        // (`studio_frame`); the other modes play the current pattern. Pattern mode turns
        // record off, as `set_switch("transport.mode", 0)` does.
        if let Some(app) = &mut self.app {
            let song = self.params.mode() == Mode::Song;
            app.panel.transport.song_mode = song;
            if !song {
                app.panel.transport.recording = false;
            }
        }
        if let Some(app) = &mut self.app
            && guard("frame", || app.show(ui)).is_err()
        {
            // the panel is gone until the editor is opened again
            self.app = None;
        }
        // the sampler's samples: a LOAD in the frame goes into the document, so the
        // state saves it; a rebuilt panel (a new doc serial) gets the document's samples
        // back instead — the fresh panel's empty lanes would wipe them
        if let Some(app) = &mut self.app {
            let serial = app.doc_serial();
            if serial != self.doc_serial {
                self.doc_serial = serial;
                Self::restore_sampler_samples(&self.params, app);
            } else {
                Self::sync_sampler_samples(&self.params, app);
            }
        }
        // a pattern drag-out asked for in the frame: the native drag, after the frame
        if let Some(path) = self.drag.take() {
            let window = frame.baseview_window();
            if !guard("drag", || drag::start(window, path)).unwrap_or(false) {
                nice_plug::nice_warn!("the pattern drag could not be started");
            }
        }
        // The editor takes no keys (task-201): every key also goes back to the host, except
        // while a text field (the file browser's) has the focus.
        frame.set_key_capture(if ui.ctx().text_edit_focused() {
            KeyCapture::CaptureAll
        } else {
            KeyCapture::IgnoreAll
        });
    }

    /// The host or the corner resized the window: the size goes into the state.
    fn resized(&mut self, size: WindowSize) {
        // a panic leaves the state's size as it was
        let _ = guard("resized", || {
            size_log(format_args!(
                "resized {}x{} (scale {})",
                size.logical.width, size.logical.height, size.scale_factor
            ));
            *self.scale.lock().unwrap_or_else(|e| e.into_inner()) = size.scale_factor;
            self.params.set_editor_size((
                size.logical.width.round() as u32,
                size.logical.height.round() as u32,
            ));
        });
    }

    fn editor_closed(&mut self) {
        self.closing();
    }
}

impl EditorApp {
    /// The editor's closing, once: the drum randomizers' overlays go back to the base
    /// patterns in the engine, a knob drag's host gesture ends (dropping the panel drops
    /// its gestures), and drags not begun are dropped. nice-plug-egui 0.6 never calls
    /// `NiceEguiApp::editor_closed`, so this also runs from `Drop` when the window is
    /// dropped; whichever comes first does it, the other finds nothing.
    fn closing(&mut self) {
        if self.app.is_none() && self.clock.is_none() && self.probe.is_none() {
            return;
        }
        // the clock's thread ends (dropping it stops it), and the probe's
        self.clock = None;
        self.probe = None;
        // the overlays restored while the link is alive, then the panel dropped; a panic
        // in either is logged
        let mut app = self.app.take();
        let _ = guard("editor_closed", move || {
            if let Some(app) = &mut app {
                app.close_drum_randomizers();
            }
            drop(app);
        });
        // drags not begun are dropped; old clips are removed
        let _ = guard("editor_closed", || {
            drag::editor_closed();
            clip::sweep(&clip::clips_dir(), clip::KEEP);
        });
    }
}

impl Drop for EditorApp {
    fn drop(&mut self) {
        self.closing();
    }
}

impl EditorApp {
    /// The panel's sampler samples into the document, so the state saves a sample a LOAD
    /// brought in. Only when a lane changed: the samples share their bytes (`Arc`), so an
    /// unchanged lane is a pointer comparison.
    fn sync_sampler_samples(params: &OrbParams, app: &App) {
        let mut main = params.main();
        if main
            .doc
            .samples
            .iter()
            .zip(app.panel.sampler_samples.iter())
            .any(|(a, b)| a != b)
        {
            main.doc.samples = app.panel.sampler_samples.clone();
        }
        if main
            .doc
            .alt_samples
            .iter()
            .zip(app.panel.sampler_alt_samples.iter())
            .any(|(a, b)| a != b)
        {
            main.doc.alt_samples = app.panel.sampler_alt_samples.clone();
        }
    }

    /// The document's sampler samples onto a rebuilt panel: the song file's SMPL chunk
    /// first, then the samples a LOAD brought in — the loaded lane wins. A song load
    /// builds a fresh document, so the samples of the old song never land on the new one.
    fn restore_sampler_samples(params: &OrbParams, app: &mut App) {
        let main = params.main();
        if let Some(bytes) = &main.doc.song
            && let Ok(song) = rbs::Song::parse(bytes)
            && let Some(smpl) = &song.smpl
        {
            app.panel.apply_smpl(smpl);
        }
        for (lane, sample) in main.doc.samples.iter().enumerate() {
            if let Some(sample) = sample {
                app.panel.sampler_samples[lane] = Some(sample.clone());
            }
        }
        for (slot, sample) in main.doc.alt_samples.iter().enumerate() {
            if let Some(sample) = sample {
                app.panel.sampler_alt_samples[slot] = Some(sample.clone());
            }
        }
    }
}

/// Whether this build's egui has fonts of its own (its `default_fonts` feature): without them
/// the editor's texts are boxes. `tests/fonts.rs` checks the feature for the plugin's normal
/// (non-dev) dependencies, which a test or an example build cannot show.
pub fn has_fonts() -> bool {
    !egui::FontDefinitions::default().font_data.is_empty()
}

/// The panel of the plugin `params` as an editor: a link to its [`PluginPort`] and its
/// [`EditorEmbed`]; host parameters are set through `gui`, the file browser's folders and the
/// Mods folder come from `settings` (the standalone app's settings file).
pub fn editor_app(params: Arc<OrbParams>, gui: GuiContext, settings: Settings) -> App {
    editor_app_routed(params, gui, settings, None)
}

/// [`editor_app`] with a way to the host's resize request for the resize corner (`None`: the
/// window resizes itself).
pub fn editor_app_routed(
    params: Arc<OrbParams>,
    gui: GuiContext,
    settings: Settings,
    route: Option<HostRoute>,
) -> App {
    editor_app_with(params, gui, settings, route, None)
}

/// [`editor_app_routed`] with the pattern drag-out: a press-and-move on a pattern button writes
/// the pattern's clip and leaves its file in `drag` for the native drag (`None`: no drag-out).
pub fn editor_app_with(
    params: Arc<OrbParams>,
    gui: GuiContext,
    settings: Settings,
    route: Option<HostRoute>,
    drag: Option<Pending>,
) -> App {
    // one gesture state for the port and the embed: a load or a mode change in mid-drag
    // is a complete gesture inside the drag's, never a second open one
    let gestures = Arc::new(Gestures::new(params.clone(), gui.clone()));
    let port = PluginPort::with_gestures(params.clone(), gui.clone(), gestures.clone());
    let link = Link::with_port(
        Box::new(port),
        instance::tables(),
        Some(rbm::standard::builtin_samples()),
    );
    let mut embed = EditorEmbed::new(params, gui);
    embed.gestures = gestures;
    embed.route = route;
    embed.drag = drag;
    App::embedded(Box::new(embed), link, settings)
}

/// When the editor window draws next: egui's repaint requests, turned into a wake-up at their
/// time on a thread of the editor's own.
///
/// egui-baseview 0.9 hands egui's requests to baseview's waker (`window.rs` 382-384), and
/// baseview 0.4.2 on macOS loses a request made while the window draws: a zero delay sets the
/// display link running (`platform/macos/waker.rs` 20-26, `wrappers/appkit/main_thread.rs`
/// 73-77 runs it at once on the main thread), and the end of the frame pauses it again
/// (`platform/macos/view.rs` 280-296, `set_next_frame_needed(redraw_requested)`). egui makes
/// such a request at the start of the frame after any immediate one (`begin_pass_repaint_logic`
/// with an outstanding repaint, egui 0.37 `context.rs` 113-125), and the delayed requests of
/// that frame then skip the callback (`context.rs` 164-172, only a shorter delay calls it), so
/// the editor stopped drawing until the mouse moved (the user's Reaper check, 2026-11-16).
/// The clock replaces the callback (`EditorApp::build`): each request moves its due time, and
/// at the due time `wake` sets nice-plug's `RepaintNotifier`, which egui-baseview's window timer
/// polls every 1/64 s outside the frame and turns into `request_redraw`. No request, no wake-up:
/// the thread sleeps, so a still panel costs nothing; while the engine plays the panel asks
/// at its meter rate (orb-ui's repaint rule), and the plugin's LEDs every 50 ms (`embed::POLL`).
pub struct RepaintClock {
    shared: Arc<ClockShared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// The clock's state and its condition variable.
struct ClockShared {
    state: Mutex<ClockState>,
    changed: std::sync::Condvar,
}

#[derive(Default)]
struct ClockState {
    /// The earliest requested repaint.
    due: Option<std::time::Instant>,
    stop: bool,
}

/// What egui's repaint callback holds: requests to the clock.
#[derive(Clone)]
pub struct RepaintRequests(Arc<ClockShared>);

impl RepaintRequests {
    /// A repaint is wanted after `delay` (`Duration::MAX`: never).
    pub fn request_after(&self, delay: std::time::Duration) {
        let Some(at) = std::time::Instant::now().checked_add(delay) else {
            return;
        };
        let mut s = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if s.due.is_none_or(|d| at < d) {
            s.due = Some(at);
            self.0.changed.notify_one();
        }
    }
}

impl RepaintClock {
    /// Starts the clock's thread, which calls `wake` at each due time.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let shared = Arc::new(ClockShared {
            state: Mutex::new(ClockState::default()),
            changed: std::sync::Condvar::new(),
        });
        let s = shared.clone();
        let thread = std::thread::Builder::new()
            .name("orb editor repaint".into())
            .spawn(move || {
                let _ = guard("repaint clock", || clock_loop(&s, &wake));
            })
            .ok();
        RepaintClock { shared, thread }
    }

    /// The requests' side, for egui's callback.
    pub fn handle(&self) -> RepaintRequests {
        RepaintRequests(self.shared.clone())
    }
}

impl Drop for RepaintClock {
    fn drop(&mut self) {
        {
            let mut s = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            s.stop = true;
            self.shared.changed.notify_one();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn clock_loop(shared: &ClockShared, wake: &dyn Fn()) {
    let mut s = shared.state.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if s.stop {
            return;
        }
        match s.due {
            None => s = shared.changed.wait(s).unwrap_or_else(|e| e.into_inner()),
            Some(at) => {
                let now = std::time::Instant::now();
                if now >= at {
                    s.due = None;
                    drop(s);
                    wake();
                    s = shared.state.lock().unwrap_or_else(|e| e.into_inner());
                } else {
                    s = shared
                        .changed
                        .wait_timeout(s, at - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            }
        }
    }
}

/// The host's callbacks of an editor window, shared by the window (egui-baseview holds the
/// [`HostProxy`]) and the resize corner, on the window's thread.
type Callbacks = Rc<RefCell<Box<dyn HostCallbacks>>>;

thread_local! {
    /// The host callbacks of the editor windows of this thread, by [`HostRoute`] id.
    static ROUTES: RefCell<BTreeMap<u64, Rc<RouteState>>> =
        const { RefCell::new(BTreeMap::new()) };
}

static NEXT_ROUTE: AtomicU64 = AtomicU64::new(1);

/// The way from an editor's resize corner to the host's resize request: nice-plug hands the
/// host's callbacks (`HostMethods`) to `Editor::spawn` for baseview, whose own `resize` does not
/// call them (baseview 0.4.2 `Window::resize`). [`HostRoute::register`] puts a [`HostProxy`]
/// in between that keeps them reachable, by id, from the thread that spawned the window (the
/// main thread on macOS and Windows, where the window runs; on X11 the window has a thread of
/// its own, the route is not found there and the window resizes itself).
///
/// The request is not made inside the egui frame: egui-baseview 0.9 holds its window state
/// borrowed for the whole frame (`window.rs` 584-592), and a host that answers with
/// `set_size` at once (Reaper; CLAP `request_resize` and VST3 `resizeView` may) resizes the
/// window, whose `resized` borrows that state again (`window.rs` 736) and panics. The corner
/// only records the size ([`HostRoute::request`]); a callback posted to the window's thread
/// ([`post`]: libdispatch's main queue on macOS, a thread timer on Windows) makes the request
/// after the frame ([`HostRoute::flush`]).
#[derive(Clone)]
pub struct HostRoute {
    id: u64,
    /// The window's scale factor last seen.
    scale: Arc<Mutex<f64>>,
}

/// A route's state on the window's thread.
struct RouteState {
    callbacks: Callbacks,
    /// The size the corner wants and its scale factor, not yet asked for.
    pending: std::cell::Cell<Option<(f64, f64, f64)>>,
    /// A flush is posted.
    posted: std::cell::Cell<bool>,
    /// Posts the flush of a route to this thread ([`post`]; tests post nothing and flush).
    post: fn(u64) -> bool,
    /// The window is in the host's view (VST3 `attached`, CLAP `gui.set_parent`).
    parented: std::cell::Cell<bool>,
    /// The host's `set_size` is running.
    sizing: std::cell::Cell<bool>,
}

/// The host callbacks as egui-baseview gets them: the shared [`Callbacks`]; dropped with the
/// window, it forgets the route. It holds an `Rc`, so it is not `Send` and is dropped on the
/// thread that registered it, where the route lives.
pub struct HostProxy {
    id: u64,
    inner: Callbacks,
}

/// baseview's own requests (task-224): baseview 0.4.2 on macOS asks the host for every size
/// change it observes (`platform/macos/view.rs` 362-405, `view_did_change_backing_properties`
/// with `notify_host`) and, when the host refuses, sets the previous size back. Before CLAP's
/// `gui.set_parent` the view is the content of a window of baseview's own (nice-plug spawns
/// CLAP editors with no parent, and baseview ignores `wait_for_parent` on macOS), whose resize
/// notification calls that again: a host's `set_size` there was asked back, refused (Reaper),
/// set back, asked, ... until the stack overflowed. So the proxy answers `Ok` without asking
/// the host while the window has no parent (there is no host window to resize), while the
/// host's `set_size` runs (the host chose the size; baseview's Windows backend skips that case
/// too, `resize_host_originated`), and while another request is in progress (the host may
/// answer a request with `set_size` at once). Then baseview never sets a size back where that
/// re-enters it; in the host's view, setting it back resizes only baseview's view, which asks
/// nothing. The corner's requests ([`HostRoute::flush`]) go to the host directly.
impl HostCallbacks for HostProxy {
    fn request_resize(&mut self, new_size: Size, scale_factor: f64) -> Result<(), Box<dyn Error>> {
        let quiet = ROUTES
            .try_with(|r| {
                let r = r.try_borrow().ok()?;
                let s = r.get(&self.id)?;
                Some(!s.parented.get() || s.sizing.get())
            })
            .ok()
            .flatten()
            // no route on this thread (X11's window thread): ask
            .unwrap_or(false);
        if quiet {
            size_log(format_args!(
                "baseview request {new_size:?}: Ok, the host not asked"
            ));
            return Ok(());
        }
        let r = match self.inner.try_borrow_mut() {
            Ok(mut c) => c.request_resize(new_size, scale_factor),
            // a request in progress
            Err(_) => Ok(()),
        };
        size_log(format_args!(
            "baseview request {new_size:?} (scale {scale_factor}) -> {}",
            if r.is_ok() { "Ok" } else { "Err" }
        ));
        r
    }

    fn destroyed(&mut self) {
        if let Ok(mut c) = self.inner.try_borrow_mut() {
            c.destroyed();
        }
    }
}

impl Drop for HostProxy {
    fn drop(&mut self) {
        let id = self.id;
        let _ = ROUTES.try_with(|r| r.borrow_mut().remove(&id));
        cancel_posts(id);
    }
}

impl HostRoute {
    /// Registers `callbacks` on this thread: the route for the corner and the proxy for the
    /// window.
    pub fn register(
        callbacks: Box<dyn HostCallbacks>,
        scale: Arc<Mutex<f64>>,
    ) -> (HostRoute, Box<dyn HostCallbacks>) {
        Self::register_with(callbacks, scale, post)
    }

    /// [`HostRoute::register`] with a function of its own that posts the flush (tests: one
    /// that posts nothing, then [`HostRoute::flush`] by hand).
    pub fn register_with(
        callbacks: Box<dyn HostCallbacks>,
        scale: Arc<Mutex<f64>>,
        post: fn(u64) -> bool,
    ) -> (HostRoute, Box<dyn HostCallbacks>) {
        let id = NEXT_ROUTE.fetch_add(1, Ordering::Relaxed);
        let inner: Callbacks = Rc::new(RefCell::new(callbacks));
        let state = Rc::new(RouteState {
            callbacks: inner.clone(),
            pending: Default::default(),
            posted: Default::default(),
            post,
            parented: Default::default(),
            sizing: Default::default(),
        });
        ROUTES.with(|r| r.borrow_mut().insert(id, state));
        (HostRoute { id, scale }, Box::new(HostProxy { id, inner }))
    }

    /// The corner wants a window of `w` x `h` logical points: recorded, and asked for after
    /// the frame. `Some(true)` when it will be; `None` when the callbacks are not reachable
    /// from this thread or nothing can be posted to it (the window then resizes itself).
    pub fn request(&self, w: f32, h: f32) -> Option<bool> {
        let s = ROUTES.with(|r| r.borrow().get(&self.id).cloned())?;
        let scale = *self.scale.lock().unwrap_or_else(|e| e.into_inner());
        s.pending.set(Some((w as f64, h as f64, scale)));
        if !s.posted.get() {
            if !(s.post)(self.id) {
                s.pending.set(None);
                return None;
            }
            s.posted.set(true);
        }
        Some(true)
    }

    /// Asks the host for the size the corner recorded, if any (the posted callback; tests).
    /// Returns whether the host accepted it.
    pub fn flush(&self) -> Option<bool> {
        flush_route(self.id)
    }

    /// The window is in the host's view: baseview's requests go to the host ([`HostProxy`]).
    pub fn set_parented(&self) {
        if let Some(s) = ROUTES.with(|r| r.borrow().get(&self.id).cloned()) {
            s.parented.set(true);
        }
    }

    /// Runs `f`, the host's `set_size`: baseview's requests in it are not asked of the host
    /// ([`HostProxy`]).
    pub fn host_sizing<T>(&self, f: impl FnOnce() -> T) -> T {
        /// Clears the flag, also when `f` panics.
        struct Sizing(Option<Rc<RouteState>>, bool);
        impl Drop for Sizing {
            fn drop(&mut self) {
                if let Some(s) = &self.0 {
                    s.sizing.set(self.1);
                }
            }
        }
        let s = ROUTES.with(|r| r.borrow().get(&self.id).cloned());
        let was = s.as_ref().is_some_and(|s| s.sizing.replace(true));
        let _reset = Sizing(s, was);
        f()
    }
}

/// [`HostRoute::flush`] of the route `id` of this thread.
fn flush_route(id: u64) -> Option<bool> {
    let s = ROUTES.with(|r| r.borrow().get(&id).cloned())?;
    s.posted.set(false);
    let (w, h, scale) = s.pending.take()?;
    let size = Size::Logical(LogicalSize::new(w, h));
    let ok = match s.callbacks.try_borrow_mut() {
        Ok(mut c) => c.request_resize(size, scale).is_ok(),
        Err(_) => false,
    };
    size_log(format_args!(
        "corner request {w}x{h} (scale {scale}) -> {ok}"
    ));
    Some(ok)
}

/// The variable that names the file of the size log ([`size_log`]).
pub const SIZE_LOG_VAR: &str = "ORB_PLUGIN_SIZE_LOG";

/// Appends a line to the file `ORB_PLUGIN_SIZE_LOG` names, if it is set (read once per
/// process): the host's size calls and the editor's requests, each with the milliseconds since
/// the first line, for capturing a host's real sequence (task-234, Ableton Live). Off by
/// default; a file that cannot be opened turns it off.
pub fn size_log(line: std::fmt::Arguments) {
    use std::io::Write;
    use std::sync::OnceLock;
    use std::time::Instant;
    static LOG: OnceLock<Option<Mutex<(std::fs::File, Instant)>>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let path = std::env::var_os(SIZE_LOG_VAR).filter(|p| !p.is_empty())?;
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some(Mutex::new((f, Instant::now())))
    });
    if let Some(log) = log {
        let mut g = log.lock().unwrap_or_else(|e| e.into_inner());
        let ms = g.1.elapsed().as_secs_f64() * 1000.0;
        let _ = writeln!(g.0, "{ms:10.1} {line}");
    }
}

/// Runs [`flush_route`] of route `id` on this thread once the current event (the egui frame)
/// is over: libdispatch's main queue (the window's thread on macOS). `false`: not posted.
#[cfg(target_os = "macos")]
fn post(id: u64) -> bool {
    use std::ffi::c_void;
    unsafe extern "C" {
        static _dispatch_main_q: c_void;
        fn dispatch_async_f(
            queue: *const c_void,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
    }
    extern "C" fn run(context: *mut c_void) {
        let id = context as usize as u64;
        let _ = guard("resize request", || flush_route(id));
    }
    if !is_main_thread() {
        return false;
    }
    // SAFETY: `_dispatch_main_q` is the main queue (`dispatch_get_main_queue()`); the context
    // is a plain number.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, id as usize as *mut c_void, run) };
    true
}

/// Whether this is the process's main thread (macOS), where the main queue runs.
#[cfg(target_os = "macos")]
pub(crate) fn is_main_thread() -> bool {
    unsafe extern "C" {
        fn pthread_main_np() -> i32;
    }
    // SAFETY: no arguments, no state.
    unsafe { pthread_main_np() != 0 }
}

/// [`post`] on Windows: a thread timer of 0 ms (`SetTimer` without a window), whose
/// `WM_TIMER` the host's message loop dispatches after the current message.
#[cfg(windows)]
type TimerProc = unsafe extern "system" fn(*mut std::ffi::c_void, u32, usize, u32);

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn SetTimer(hwnd: *mut std::ffi::c_void, id: usize, ms: u32, proc_: Option<TimerProc>)
    -> usize;
    fn KillTimer(hwnd: *mut std::ffi::c_void, id: usize) -> i32;
}

#[cfg(windows)]
thread_local! {
    /// The route of each pending timer of this thread ([`post`]).
    static TIMERS: RefCell<BTreeMap<usize, u64>> = const { RefCell::new(BTreeMap::new()) };
}

/// Cancels the posted flushes of route `id` (its window closes): Windows kills its timers.
/// macOS cannot take back a block on the main queue; it finds no route and does nothing,
/// running this image's code once more (docs/plugin.md, the residual risk).
#[cfg(windows)]
fn cancel_posts(id: u64) {
    let timers: Vec<usize> = TIMERS
        .try_with(|t| {
            let mut t = t.borrow_mut();
            let mine: Vec<usize> = t.iter().filter(|e| *e.1 == id).map(|e| *e.0).collect();
            for k in &mine {
                t.remove(k);
            }
            mine
        })
        .unwrap_or_default();
    for timer in timers {
        // SAFETY: a timer of this thread, without a window.
        unsafe { KillTimer(std::ptr::null_mut(), timer) };
    }
}

/// [`cancel_posts`] where nothing can be cancelled.
#[cfg(not(windows))]
fn cancel_posts(_id: u64) {}

#[cfg(windows)]
fn post(id: u64) -> bool {
    use std::ffi::c_void;
    unsafe extern "system" fn tick(_: *mut c_void, _: u32, timer: usize, _: u32) {
        // SAFETY: a timer of this thread, without a window.
        unsafe { KillTimer(std::ptr::null_mut(), timer) };
        if let Some(id) = TIMERS.with(|t| t.borrow_mut().remove(&timer)) {
            let _ = guard("resize request", || flush_route(id));
        }
    }
    // SAFETY: a thread timer with a callback of the right signature.
    let timer = unsafe { SetTimer(std::ptr::null_mut(), 0, 0, Some(tick)) };
    if timer == 0 {
        return false;
    }
    TIMERS.with(|t| t.borrow_mut().insert(timer, id));
    true
}

/// [`post`] elsewhere: nothing to post to (on X11 the route is not found anyway).
#[cfg(not(any(target_os = "macos", windows)))]
fn post(_id: u64) -> bool {
    false
}

/// The panel's player in the plugin.
pub struct PluginPort {
    params: Arc<OrbParams>,
    /// The host gestures of this editor (`crate::gesture`): a knob drag is one gesture.
    gestures: Arc<Gestures>,
    snapshot: Snapshot,
    tracks: Tracks,
    /// The last Studio settings box the panel sent: an edit's box is
    /// diffed against it, and the Studio parameters that changed are
    /// set through the host, so a sampler/FX edit in the panel is
    /// recorded and saved like any other control (before the Studio
    /// parameters existed the box was dropped here and the edit never
    /// reached the engine). The first box only sets the baseline: it
    /// is the panel's opening state, not an edit, and must not
    /// overwrite the host's automation.
    last_studio: Option<Box<orb_engine::studio::Settings>>,
}

impl PluginPort {
    pub fn new(params: Arc<OrbParams>, gui: GuiContext) -> Self {
        let gestures = Arc::new(Gestures::new(params.clone(), gui.clone()));
        Self::with_gestures(params, gui, gestures)
    }

    fn with_gestures(params: Arc<OrbParams>, _gui: GuiContext, gestures: Arc<Gestures>) -> Self {
        PluginPort {
            params,
            gestures,
            snapshot: Snapshot::default(),
            tracks: Tracks::default(),
            last_studio: None,
        }
    }

    /// A Studio settings box from the panel: the Studio and mastering
    /// parameters whose value changed since the last box are set
    /// through the host (the preview set while the preview runs), so a
    /// Master window edit is recorded and saved like any other control.
    /// The box itself is not forwarded: it would replace the settings
    /// whole and erase the host's automated values the panel does not
    /// show. Step and pattern edits of the sampler are not parameters
    /// and stay panel-side, as before.
    fn studio_box(&mut self, settings: Box<orb_engine::studio::Settings>) {
        if let Some(last) = &self.last_studio {
            for (i, s) in SPECS.iter().enumerate() {
                let (was, now) = match s.target {
                    Target::Studio(p) => (p.get(last), p.get(&settings)),
                    target => match (
                        instance::mastering_byte(last, target),
                        instance::mastering_byte(&settings, target),
                    ) {
                        (Some(was), Some(now)) => {
                            (params::value_of(s, was), params::value_of(s, now))
                        }
                        _ => continue,
                    },
                };
                if was != now {
                    if self.params.previewing() {
                        let _ = self.params.set_preview_value(i, now);
                    } else {
                        self.gestures.set(i, now);
                    }
                }
            }
        }
        self.last_studio = Some(settings);
    }
}

impl Port for PluginPort {
    fn send(&mut self, c: Command) -> Result<(), Command> {
        if let Command::StudioSettings(settings) = c {
            self.studio_box(settings);
            return Ok(());
        }
        let p = &self.params;
        // a failure (a full queue) drops the change: the panel then follows the engine
        let _ = match c {
            // orb's Play/Stop enter and leave the preview (task-217); the preview's
            // controls are not the host's, so a drag's gesture ends as it starts
            Command::Play => {
                self.gestures.hold(None);
                p.set_preview(true);
                Ok(())
            }
            Command::Stop => {
                self.gestures.hold(None);
                p.set_preview(false);
                Ok(())
            }
            Command::PatternField { .. }
            | Command::PatternHeader { .. }
            | Command::Pattern { .. }
            | Command::StepField { .. }
            | Command::Step { .. } => p.edit(c),
            Command::Vintage(on) => p.set_vintage(on),
            Command::Dw303(on) => p.set_dw303(on),
            Command::DwSub303(on) => p.set_dw_sub303(on),
            Command::Preview(_) | Command::PreviewStop => p.preview(c),
            c => match params::of_command(&c) {
                // in the preview a control goes to the preview set, not to the host
                Some((i, v)) if p.previewing() => p.set_preview_value(i, v),
                Some((i, v)) => {
                    // a pattern button on the pattern the parameter holds: a host note has
                    // selected another since; the panel's message selects it again
                    if let Target::Ctrl(d, 1) = SPECS[i].target
                        && let Some(row) = ROWS.iter().position(|&r| r == d)
                        && p.param_at(i).value() == v
                    {
                        p.select_pattern(row, v as u8)
                    } else {
                        self.gestures.set(i, v);
                        Ok(())
                    }
                }
                // the song mode, record, loop, locate and tempo: the plugin has none
                None => Ok(()),
            },
        };
        Ok(())
    }

    fn snapshot(&mut self) -> &Snapshot {
        // before the first activation the engine has run no call: no values to take
        self.snapshot = self.params.snapshot().unwrap_or_default();
        &self.snapshot
    }

    fn tracks(&mut self) -> &Tracks {
        &self.tracks
    }

    fn records(&self) -> bool {
        false
    }

    fn collect_garbage(&mut self) {
        self.params.collect_garbage();
    }

    fn build(
        &self,
        _song: &Song,
        _samples: Option<Arc<SampleSet>>,
    ) -> Result<Box<Engine>, LoadRefused> {
        unreachable!("the plugin's editor loads songs through Embed::load_song")
    }

    fn build_new(&self, _samples: Option<Arc<SampleSet>>) -> Box<Engine> {
        unreachable!("the plugin's editor makes new songs through Embed::load_song")
    }

    /// The plugin took the mod already (`Embed::set_mod`).
    fn set_mod(&mut self, _samples: Arc<SampleSet>) -> Result<(), Command> {
        Ok(())
    }

    fn follow_frames(&self) -> u64 {
        FOLLOW_FRAMES
    }

    /// One host gesture per knob or fader drag (`crate::gesture`): begin at the press, end
    /// at the release. In the preview the controls are not the host's: no gesture. A
    /// control that is no parameter (a module's knob) opens none.
    fn grab(&mut self, control: Option<&str>) {
        let i = control
            .filter(|_| !self.params.previewing())
            .and_then(param_of_control);
        self.gestures.hold(i);
    }

    /// The drum randomizer's overlay: to the engine only, never into the document, so a
    /// state the host saves keeps the base pattern.
    fn send_unsaved(&mut self, c: Command) -> bool {
        self.params.send_unsaved(c)
    }
}

/// The mod files the editors of this process chose, by the SHA-256 of their bytes: an editor
/// opened again names the file (the Mods menu checks it). Not saved: a restored state's mod
/// is a copy in the temporary folder ([`EditorEmbed::kit_file`]).
fn mod_files() -> std::sync::MutexGuard<'static, BTreeMap<String, PathBuf>> {
    static FILES: Mutex<BTreeMap<String, PathBuf>> = Mutex::new(BTreeMap::new());
    FILES.lock().unwrap_or_else(|e| e.into_inner())
}

/// The host parameter a panel control sets, for MIDI Learn: the
/// devices' knobs (`orb_ui::link::controls`), the mixer and master,
/// the shuffle, the sampler row's knobs and bus, and the dedicated FX
/// plates (`fx_<machine>_<plate>.<knob>`, the sampler's `s3m_*`).
/// `None` for a control that is no parameter (a pattern button, a
/// step, a module's knob: modules have no host parameters).
fn param_of_control(id: &str) -> Option<usize> {
    use orb_engine::studio::StudioParam;
    use orb_ui::link::MixerTarget;
    let target = if id == "transport.shuffle" {
        Target::Shuffle
    } else if let Some(m) = orb_ui::link::mixer_target(id) {
        match m {
            MixerTarget::Global(0) => Target::Master,
            MixerTarget::Global(1) => Target::CompId,
            MixerTarget::Global(2) => Target::PcfId,
            MixerTarget::Global(_) => return None,
            MixerTarget::Channel(c, k) => Target::Channel(c, k),
        }
    } else if let Some(name) = id.strip_prefix("mixer5.") {
        // the sampler's MIX column is its bus
        let field = match name {
            "mute" => 0,
            "level" => 1,
            "pan" => 2,
            "delay" => 3,
            "reverb" => 4,
            "dist" => 5,
            "pcf" => 6,
            "comp" => 7,
            _ => return None,
        };
        Target::Studio(StudioParam::SamplerBus(field))
    } else if let Some(name) = id.strip_prefix("ondamoler.") {
        let byte = orb_ui::model::sampler_knob_byte(name)?;
        Target::Studio(StudioParam::SamplerKnob(byte as u8))
    } else if let Some(rest) = id.strip_prefix("fx_").or_else(|| id.strip_prefix("s3m_")) {
        // fx_tb303_1_pcf.freq, s3m_dist.amount: the owner, the plate,
        // the knob
        let (owner, rest) = if id.starts_with("s3m_") {
            (orb_engine::studio::FX_SAMPLER, rest)
        } else {
            let mut found = None;
            for (prefix, owner) in [
                ("tb303_1_", 0),
                ("tb303_2_", 1),
                ("tr808_", 2),
                ("tr909_", 3),
            ] {
                if let Some(rest) = rest.strip_prefix(prefix) {
                    found = Some((owner, rest));
                    break;
                }
            }
            found?
        };
        let (plate, knob) = rest.split_once('.')?;
        let knob = match (plate, knob) {
            ("pcf", "on") => 0,
            ("pcf", "freq") => 1,
            ("pcf", "q") => 2,
            ("pcf", "amt") => 3,
            ("pcf", "dec") => 4,
            ("delay", "on") => 5,
            ("delay", "feedback") => 6,
            ("delay", "pan") => 7,
            ("delay", "steps") => 8,
            ("delay", "triplet") => 9,
            ("dist", "on") => 10,
            ("dist", "amount") => 11,
            ("dist", "shape") => 12,
            ("comp", "on") => 13,
            ("comp", "ratio") => 14,
            ("comp", "threshold") => 15,
            _ => return None,
        };
        Target::Studio(StudioParam::Fx { owner, knob })
    } else {
        let (device, ctrl) = *orb_ui::link::controls().get(id)?;
        Target::Ctrl(device, ctrl)
    };
    SPECS.iter().position(|s| s.target == target)
}

/// The plugin's side of the panel.
pub struct EditorEmbed {
    params: Arc<OrbParams>,
    /// The host gestures of this editor, shared with its port (`crate::gesture`).
    gestures: Arc<Gestures>,
    /// The parameter values of the last load, until the panel has shown them (the host may
    /// apply the editor's changes later).
    pending: Option<Vec<(String, i32)>>,
    /// A song waiting for the single-machine picker (D7): the file's bytes, the instances
    /// of this plugin's kind in it, and the selected one (the first, pre-selected).
    pending_single: Option<(Vec<u8>, Vec<crate::single::Single>, usize)>,
    /// The parallel-suite suggestion after a load (the modular ask): the song's other
    /// instances of this kind, each one in its own DAW track.
    hint: Option<String>,
    /// The way to the host's resize request.
    route: Option<HostRoute>,
    /// Where a pattern drag-out leaves its clip for the native drag (`None`: no drag-out).
    drag: Option<Pending>,
    /// The live MIDI output's fingerprint the process side has (`None`: never sent).
    midi_out_fingerprint: Option<u64>,
    /// The keyboard hint last shown, as (sequence, until when).
    hint_until: Cell<(u64, Option<Instant>)>,
    /// The MIDI Learn capture last persisted (its sequence) and the
    /// line it earned, shown for a few seconds.
    learn_seen: u64,
    learn_hint: Option<(String, Instant)>,
}

impl EditorEmbed {
    pub fn new(params: Arc<OrbParams>, gui: GuiContext) -> Self {
        EditorEmbed {
            gestures: Arc::new(Gestures::new(params.clone(), gui)),
            params,
            pending: None,
            pending_single: None,
            hint: None,
            route: None,
            drag: None,
            midi_out_fingerprint: None,
            hint_until: Cell::new((0, None)),
            learn_seen: 0,
            learn_hint: None,
        }
    }

    /// Rebuilds and sends the live MIDI output's tracks when what they are built from
    /// changed (the song's bytes, the patterns as edited, the mode, the single's row):
    /// the revision only changes on a load, a New or a restore, not on a pattern edit,
    /// so the fingerprint is the song's hash with the patterns, the mode and the row.
    /// Runs every editor frame; a rebuild hashes the song's bytes and the patterns.
    fn rebuild_live_tracks(&mut self) {
        if !self.params.midi_out() {
            return;
        }
        let fp = live_fingerprint(&self.params);
        if self.midi_out_fingerprint == Some(fp) {
            return;
        }
        self.midi_out_fingerprint = Some(fp);
        self.params.send_live_tracks();
    }

    /// The clip of pattern `pattern` of section `row` as the plugin plays it (its pattern
    /// arrays and the values the panel shows: the shuffle, the 808's switches), written to a
    /// temporary file ([`clip::write_temp`]).
    fn clip_file(&self, row: usize, pattern: u8) -> Result<PathBuf, String> {
        if row > 3 || pattern > 31 {
            return Err("no such pattern".into());
        }
        let values = self.params.panel_values();
        let mut bytes = self.params.main().doc.patterns[row].clone();
        if bytes.is_empty() {
            // before the first build the song's own patterns
            bytes = self.params.view(&values).1[row].clone();
        }
        let len = if row < 2 {
            clip::LEN_303
        } else {
            clip::LEN_DRUM
        };
        let at = pattern as usize * len;
        let one = bytes
            .get(at..at + len)
            .ok_or("the pattern array is short")?;
        let data = clip::clip(row, pattern, one, &clip_controls(&values));
        clip::write_temp(&clip::clips_dir(), &clip::file_name(row, pattern), &data)
            .map_err(|e| format!("the clip could not be written: {e}"))
    }

    /// The clip of the whole song of section `row` as the plugin plays it (its pattern
    /// arrays and the song's arrangement), written to a temporary file
    /// ([`clip::write_temp`]).
    fn clip_song_file(&self, row: usize) -> Result<PathBuf, String> {
        if row > 3 {
            return Err("no such section".into());
        }
        let Some(bytes) = self.params.song() else {
            return Err("no song loaded".into());
        };
        // the Converter walks the .rbs file's fields; a ReBirth 1.x song has no .rbs to
        // walk, so the engine song it loads as stands in (`clip::song_of_1x`)
        let song = match rbs::Song::parse(&bytes) {
            Ok(s) => s,
            Err(e) => {
                if rbs::rb1x::is_1x(&bytes) {
                    let s1x = rbs::rb1x::Song1x::parse(&bytes)
                        .map_err(|e| format!("not a valid ReBirth 1.x song: {e}"))?;
                    let engine = orb_engine::load::convert_1x(&s1x)
                        .map_err(|e| format!("cannot load the song: {e}"))?;
                    crate::clip::song_of_1x(&engine, &s1x)
                } else {
                    return Err(format!("not a valid .rbs song: {e}"));
                }
            }
        };
        let patterns = self.params.patterns();
        let data = clip::song_clip(row, &song, &patterns);
        clip::write_temp(&clip::clips_dir(), &clip::song_file_name(row), &data)
            .map_err(|e| format!("the clip could not be written: {e}"))
    }
}

/// The clip's controls of the parameter values `values` ([`SPECS`] order).
pub fn clip_controls(values: &[i32; params::COUNT]) -> clip::Controls {
    let value = |t: Target| {
        SPECS
            .iter()
            .position(|s| s.target == t)
            .map_or(0, |i| values[i])
    };
    let mut c = clip::Controls {
        shuffle: value(Target::Shuffle).clamp(0, 127) as u8,
        ..clip::Controls::default()
    };
    for (s, ctrl) in c.switches_808.iter_mut().zip([11, 14, 17, 19, 21]) {
        *s = value(Target::Ctrl(orb_engine::song::Device::Tr808, ctrl)) != 0;
    }
    c
}

impl EditorEmbed {
    /// A file holding the instance's mod: the one the editor chose, else a copy of the state's
    /// bytes in the temporary folder (the 808's mod window and Mods > Info read the file).
    fn kit_file(&self) -> Option<(String, PathBuf)> {
        Self::kit_file_of(&self.params.kit())
    }

    fn kit_file_of(kit: &Kit) -> Option<(String, PathBuf)> {
        let Kit::Mod {
            name,
            sha256,
            bytes,
        } = kit
        else {
            return None;
        };
        let (name, sha256, bytes) = (name.clone(), sha256.clone(), bytes.clone());
        if let Some(p) = mod_files().get(&sha256).filter(|p| p.is_file()) {
            return Some((name, p.clone()));
        }
        let dir = std::env::temp_dir().join("OpenRB-338").join("mods");
        let path = dir.join(format!("{sha256}.rbm"));
        if !path.is_file() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&path, bytes.as_slice());
        }
        Some((name, path))
    }

    /// The parameter values of a load, to the host (and the panel, at the next refresh).
    fn sync_params(&mut self, changes: Vec<(String, i32)>) {
        for (id, v) in &changes {
            if let Some(i) = self.params.ids().iter().position(|x| x == id) {
                self.gestures.set(i, *v);
            }
        }
        self.pending = Some(changes);
    }

    /// The parallel-suite suggestion (the modular ask): one window with the hint, Ok closes.
    fn show_hint(&mut self, ui: &mut egui::Ui) {
        let Some(hint) = self.hint.clone() else {
            return;
        };
        let mut close = false;
        let screen = ui.ctx().content_rect();
        egui::Window::new("Reborn 338 — as outras instâncias")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .constrain(true)
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
            .show(ui.ctx(), |ui| {
                ui.set_max_width((screen.width() - 40.0).clamp(200.0, 520.0));
                ui.label(hint);
                if ui.button("Ok").clicked() {
                    close = true;
                }
            });
        if close {
            self.hint = None;
        }
    }
}

/// The live MIDI output's fingerprint: what the tracks are built from — the song's
/// bytes, the four pattern arrays, the mode and the single's row. Two fingerprints
/// differ when the tracks differ.
fn live_fingerprint(p: &OrbParams) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    p.song().hash(&mut h);
    p.patterns().hash(&mut h);
    let mode = match p.mode() {
        Mode::Song => 0u8,
        Mode::Latch => 1u8,
        Mode::Gate => 2u8,
        Mode::Note => 3u8,
    };
    mode.hash(&mut h);
    let instance = match p.instance() {
        None => (0u8, 0u64),
        Some(crate::single::Single::Fixed(i)) => (1u8, i as u64),
        Some(crate::single::Single::Module(id)) => (2u8, id as u64),
    };
    instance.hash(&mut h);
    h.finish()
}

impl Embed for EditorEmbed {
    fn revision(&self) -> u64 {
        self.params.revision()
    }

    fn view(&mut self) -> SongView {
        // the preview set's values while the preview runs
        let mut values = self.params.panel_values();
        for (id, v) in self.pending.take().unwrap_or_default() {
            if let Some(i) = self.params.ids().iter().position(|x| *x == id) {
                values[i] = v;
            }
        }
        let (snapshot, patterns) = self.params.view(&values);
        SongView {
            song: self.params.song(),
            kit: self.kit_file(),
            kits: self.params.kits().map(|k| Self::kit_file_of(&k)),
            kit_packs: self.params.kits().map(|k| match k {
                Kit::Pack { name, .. } => Some(name),
                _ => None,
            }),
            patterns,
            snapshot,
        }
    }

    fn load_song(&mut self, file: Option<Vec<u8>>) -> Result<(), String> {
        let changes = match file {
            Some(b) => {
                // a single-machine plugin asks which instance to load (D7): one instance
                // loads straight in; two or more wait for the picker's answer
                match self.params.pick_for(&b)? {
                    None => self.params.load_song(b)?,
                    Some(crate::single::Pick::Load(i)) => self.params.load_song_single(b, i)?,
                    Some(crate::single::Pick::Ask(instances)) => {
                        self.pending_single = Some((b, instances, 0));
                        return Ok(());
                    }
                }
            }
            None => self.params.new_song()?,
        };
        self.sync_params(changes);
        Ok(())
    }

    /// The whole song as a type-1 MIDI file (the "Converter para MIDI" button, suite plan
    /// §6.1): the song's patterns as edited.
    fn convert_full_song(&mut self) -> Result<Vec<u8>, String> {
        let Some(bytes) = self.params.song() else {
            return Err("no song loaded".into());
        };
        // the Converter walks the .rbs file's fields (`clip::FullSong`); a ReBirth 1.x song
        // has no .rbs to walk, so the engine song it loads as stands in (`clip::song_of_1x`)
        let song = match rbs::Song::parse(&bytes) {
            Ok(s) => s,
            Err(e) => {
                if rbs::rb1x::is_1x(&bytes) {
                    let s1x = rbs::rb1x::Song1x::parse(&bytes)
                        .map_err(|e| format!("not a valid ReBirth 1.x song: {e}"))?;
                    let engine = orb_engine::load::convert_1x(&s1x)
                        .map_err(|e| format!("cannot load the song: {e}"))?;
                    crate::clip::song_of_1x(&engine, &s1x)
                } else {
                    return Err(format!("not a valid .rbs song: {e}"));
                }
            }
        };
        let patterns = self.params.patterns();
        // the single-machine plugin exports its own machine's track (suite plan §6.1); the
        // rack exports the whole song. With no instance picked yet the kind's first
        // fixed instance is the track, so a single never exports the whole song
        let only = self
            .params
            .kind()
            .and_then(|k| crate::single::focus_row_or_default(k, self.params.instance()));
        let f = crate::clip::FullSong {
            song: &song,
            patterns: &patterns,
            remote_channel: self.params.shared().remote_channel(),
            only,
        };
        Ok(crate::clip::full_song(&f))
    }

    /// Whether the live MIDI output ("Enviar notas p/ faixa") is on.
    fn midi_out(&self) -> bool {
        self.params.midi_out()
    }

    /// Turns the live MIDI output on or off; on, the tracks are sent at once, and the
    /// fingerprint rebuild keeps them current while the editor is open.
    fn set_midi_out(&mut self, on: bool) {
        self.params.set_midi_out(on);
        // the tracks were just sent (on) or need not be (off): the fingerprint is the
        // current one, so the rebuild does not resend until something changes
        self.midi_out_fingerprint = on.then(|| live_fingerprint(&self.params));
    }

    fn midi_out_status(&self) -> Option<String> {
        // a contained process panic silences the instance until the host
        // reactivates it: say so on the status line, with or without the
        // live MIDI output on, instead of unexplained silence
        let faults = self.params.process_faults();
        let fault = self.params.process_faulted().then(|| {
            format!(
                "Erro interno contido ({faults}x): o plugin foi silenciado por \
                 segurança — desative e reative o plugin na DAW"
            )
        });
        match (
            fault,
            self.params
                .midi_out_status()
                .map(|s| midi_out_status_text(&s)),
        ) {
            (Some(f), Some(s)) => Some(format!("{f}; {s}")),
            (Some(f), None) => Some(f),
            (None, s) => s,
        }
    }

    fn set_mod(&mut self, file: Option<&Path>) -> Result<(), String> {
        let Some(path) = file else {
            return self.params.set_mod(None);
        };
        let bytes = std::fs::read(path)
            .map_err(|e| format!("{}: não consegui ler: {e}", path.display()))?;
        let sha = instance::sha256_hex(&bytes);
        self.params.set_mod(Some(bytes))?;
        mod_files().insert(sha, path.to_path_buf());
        Ok(())
    }

    fn set_drum_kits(&mut self, files: [Option<&std::path::Path>; 2]) -> Result<(), String> {
        let mut bytes: [Option<Vec<u8>>; 2] = [None, None];
        for (m, file) in files.iter().enumerate() {
            if let Some(path) = file {
                bytes[m] = Some(
                    std::fs::read(path)
                        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?,
                );
            }
        }
        let [b808, b909] = bytes;
        self.params.set_drum_kits(b808, b909)?;
        for file in files.into_iter().flatten() {
            if let Ok(b) = std::fs::read(file) {
                mod_files().insert(instance::sha256_hex(&b), file.to_path_buf());
            }
        }
        Ok(())
    }

    fn set_drum_kits_with_packs(
        &mut self,
        files: [Option<&std::path::Path>; 2],
        packs: [Option<&orb_ui::drum_kit_pack::PackAssignment>; 2],
        names: [&str; 2],
    ) -> Result<(), String> {
        // reaplicação do mesmo kit sem pack novo (fetch falhou,
        // offline): o pack embutido no estado fica, não vira
        // Standard (revisor, 19/12)
        let existing = self.params.kits();
        let preserve = |m: usize| match &existing[m] {
            Kit::Pack { name, .. } if name == names[m] => Some(existing[m].clone()),
            _ => None,
        };
        if packs.iter().all(|p| p.is_none())
            && (0..2).all(|m| files[m].is_some() || preserve(m).is_none())
        {
            return self.set_drum_kits(files);
        }
        let mut kits: [Kit; 2] = [Kit::Standard, Kit::Standard];
        for m in 0..2 {
            kits[m] = if let Some(pack) = packs[m] {
                Kit::Pack {
                    name: pack.name.clone(),
                    slots: pack
                        .slots
                        .iter()
                        .map(|(slot, b)| (slot.clone(), std::sync::Arc::new(b.clone())))
                        .collect(),
                }
            } else if let Some(path) = files[m] {
                let bytes = std::fs::read(path)
                    .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
                // o nome/sha do mod, como em set_mod
                let sha256 = instance::sha256_hex(&bytes);
                mod_files().insert(sha256.clone(), path.to_path_buf());
                Kit::Mod {
                    name: String::new(),
                    sha256,
                    bytes: std::sync::Arc::new(bytes),
                }
            } else if let Some(kept) = preserve(m) {
                kept
            } else {
                Kit::Standard
            };
        }
        // nome do mod vem do INFO ao carregar; aqui só o pack nomeia
        self.params.set_drum_kit_assignments(kits)
    }

    fn take_error(&mut self) -> Option<String> {
        self.params.take_error()
    }

    /// The single-machine picker's question (D7): which instance of this plugin's kind to
    /// load from the song that waits. The first is pre-selected; Carregar loads it, Cancelar
    /// keeps the song that plays.
    fn show_windows(&mut self, ui: &mut egui::Ui) {
        self.rebuild_live_tracks();
        // a MIDI Learn capture: persist the map and say what was bound
        if let Some((seq, channel, cc, param)) = self.params.learn_captured()
            && seq != self.learn_seen
        {
            self.learn_seen = seq;
            self.params.learn_persist();
            if let Some(spec) = SPECS.get(param) {
                self.learn_hint = Some((
                    format!(
                        "MIDI Learn: {} ← CC {} no canal {}",
                        params::name(spec.target),
                        cc,
                        channel + 1
                    ),
                    Instant::now() + Duration::from_secs(8),
                ));
            }
        }
        self.show_hint(ui);
        let Some((_bytes, instances, selected)) = &mut self.pending_single else {
            return;
        };
        let kind = match self.params.kind() {
            Some(k) => k,
            None => {
                self.pending_single = None;
                return;
            }
        };
        let mut load: Option<crate::single::Single> = None;
        let mut cancel = false;
        let screen = ui.ctx().content_rect();
        egui::Window::new(format!("Qual {} carregar?", kind.name()))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .constrain(true)
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
            .show(ui.ctx(), |ui| {
                ui.set_max_width((screen.width() - 40.0).clamp(200.0, 520.0));
                ui.label(format!(
                    "A música tem {} {} — escolha qual carregar neste plugin:",
                    instances.len(),
                    kind.name()
                ));
                for (i, instance) in instances.iter().enumerate() {
                    if ui.radio(*selected == i, instance.name(kind)).clicked() {
                        *selected = i;
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button("Carregar").clicked() {
                        load = Some(instances[*selected]);
                    }
                    if ui.button("Cancelar").clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            self.pending_single = None;
        } else if let Some(instance) = load {
            let (bytes, instances, selected) = self.pending_single.take().unwrap();
            match self.params.load_song_single(bytes, instance) {
                Ok(changes) => {
                    self.sync_params(changes);
                    // the suite's modular ask: the song's other instances of this kind load
                    // in their own DAW tracks (the second 303, the rack modules)
                    if let Some(hint) = parallel_hint(kind, &instances, selected) {
                        self.hint = Some(hint);
                    }
                }
                Err(e) => {
                    // the panel shows the error at the next refresh (take_error)
                    self.params.fail_load(e);
                }
            }
        }
    }

    fn request_size(&mut self, size: egui::Vec2) -> Option<bool> {
        self.route.as_ref()?.request(size.x, size.y)
    }

    fn mode(&self) -> Option<PluginMode> {
        // the process side's mode: automation of the `mode` parameter
        // moves the selector too
        Some(match self.params.shared().mode() {
            Mode::Song => PluginMode::Song,
            Mode::Latch => PluginMode::Latch,
            Mode::Gate => PluginMode::Gate,
            Mode::Note => PluginMode::Note,
        })
    }

    fn previewing(&self) -> Option<bool> {
        Some(self.params.previewing())
    }

    /// Options > Output Routing (task-300), kept in the state.
    fn routing(&self) -> Option<orb_engine::frame::OutputRouting> {
        Some(self.params.routing())
    }

    fn set_routing(&mut self, r: orb_engine::frame::OutputRouting) {
        self.params.set_routing(r);
    }

    /// Options > MIDI ao vivo, kept in the state.
    fn live_midi(&self) -> Option<LiveMidiSettings> {
        let live = self.params.live_settings();
        Some(LiveMidiSettings {
            remote_enabled: self.params.remote_enabled(),
            remote_channel: self.params.remote_channel(),
            continuous_velocity: live.continuous_velocity,
            omni_focus: live.omni_focus,
            transpose_latch: live.transpose_latch,
            bend_range: live.bend_range,
            mod_target: ui_target(live.mod_target),
            aftertouch_target: ui_target(live.aftertouch_target),
        })
    }

    fn set_live_midi(&mut self, settings: LiveMidiSettings) {
        self.params.set_remote_enabled(settings.remote_enabled);
        // the menu only offers channels 5..16; a refused one keeps the old
        let _ = self.params.set_remote_channel(settings.remote_channel);
        self.params.set_live_settings(LiveSettings {
            continuous_velocity: settings.continuous_velocity,
            omni_focus: settings.omni_focus,
            transpose_latch: settings.transpose_latch,
            bend_range: settings.bend_range,
            mod_target: instance_target(settings.mod_target),
            aftertouch_target: instance_target(settings.aftertouch_target),
        });
    }

    fn set_focused_section(&mut self, row: usize) {
        self.params.set_focused_section(row);
    }

    fn has_controller(&self) -> bool {
        true
    }

    fn controller_name(&self) -> Option<String> {
        self.params.controller().map(|c| c.name)
    }

    fn controller_json(&self) -> Option<String> {
        self.params.controller().map(|c| c.json)
    }

    fn set_controller(&mut self, choice: Option<(String, String, String, String)>) {
        self.params
            .set_controller(choice.map(|(id, name, sha256, json)| {
                crate::instance::ControllerChoice {
                    id,
                    name,
                    sha256,
                    json,
                }
            }));
    }

    fn set_controller_capture(&mut self, on: bool) {
        self.params.set_controller_capture(on);
    }

    fn take_controller_captured(&mut self) -> Vec<[u8; 3]> {
        self.params.take_controller_captured()
    }

    /// The keyboard hint, for a few seconds after the note that earned it:
    /// in Song Mode a 303 note transposes instead of playing, and a drum
    /// note does not play at all — say so instead of staying silent.
    fn live_hint(&self) -> Option<String> {
        if let Some((text, until)) = &self.learn_hint
            && Instant::now() < *until
        {
            return Some(text.clone());
        }
        if let Some(param) = self.params.learn_armed()
            && let Some(spec) = SPECS.get(param)
        {
            return Some(format!(
                "MIDI Learn: mova um controle da controladora para ligar em {} (Options > \
                 MIDI ao vivo cancela).",
                params::name(spec.target)
            ));
        }
        let (seq, code) = self.params.keyboard_hint();
        if code == 0 {
            return None;
        }
        let (seen, until) = self.hint_until.get();
        let until = if seen != seq {
            let until = Instant::now() + Duration::from_secs(8);
            self.hint_until.set((seq, Some(until)));
            until
        } else {
            until?
        };
        if Instant::now() > until {
            return None;
        }
        Some(
            match code {
                1 => "Nota recebida em Song Mode: ela transpõe o pattern do 303 enquanto                       estiver segurada (nota 36 é o tom escrito). Para tocar o instrumento,                       mude para Note Mode.",
                _ => "Nota recebida, mas em Song Mode o teclado não dispara a bateria. Para                       tocar, mude para Note Mode.",
            }
            .into(),
        )
    }

    fn set_mode(&mut self, mode: PluginMode) {
        let mode = match mode {
            PluginMode::Song => Mode::Song,
            PluginMode::Latch => Mode::Latch,
            PluginMode::Gate => Mode::Gate,
            PluginMode::Note => Mode::Note,
        };
        self.params.set_mode(mode);
        // the host's `mode` parameter follows the selector, so the
        // saved state and the automation lane agree with the panel
        if let Some(i) = SPECS.iter().position(|s| s.target == Target::Mode) {
            self.gestures.set(i, mode.param_value());
        }
    }

    fn learn_control(&self, control_id: &str) -> Option<LearnControl> {
        let i = param_of_control(control_id)?;
        Some(LearnControl {
            name: params::name(SPECS[i].target),
            bound: self.params.learn_bound(i).map(|(c, cc)| (c + 1, cc)),
            armed: self.params.learn_armed() == Some(i),
        })
    }

    fn learn_arm(&mut self, control_id: &str) {
        if let Some(i) = param_of_control(control_id) {
            self.params.learn_arm(i);
        }
    }

    fn learn_clear(&mut self, control_id: &str) {
        if let Some(i) = param_of_control(control_id) {
            self.params.learn_clear(i);
        }
    }

    fn learn_status(&self) -> Option<LearnStatus> {
        Some(LearnStatus {
            bindings: self.params.learn_bindings().len(),
            armed: self
                .params
                .learn_armed()
                .and_then(|i| SPECS.get(i))
                .map(|s| params::name(s.target)),
        })
    }

    fn learn_clear_all(&mut self) {
        self.params.learn_clear_all();
    }

    fn learn_disarm(&mut self) {
        self.params.learn_disarm();
    }

    /// The pattern drag-out (task-203): the clip's file, for the native drag after the frame.
    fn drag_pattern(&mut self, row: usize, pattern: u8) -> bool {
        let Some(pending) = &self.drag else {
            return false;
        };
        match self.clip_file(row, pattern) {
            Ok(path) => {
                pending.put(path);
                true
            }
            Err(e) => {
                nice_plug::nice_warn!("the pattern drag: {e}");
                false
            }
        }
    }

    /// The whole-song drag-out (the ModLoader's `fromSong`): the song clip's file, for
    /// the native drag after the frame.
    fn drag_song(&mut self, row: usize) -> bool {
        let Some(pending) = &self.drag else {
            return false;
        };
        match self.clip_song_file(row) {
            Ok(path) => {
                pending.put(path);
                true
            }
            Err(e) => {
                nice_plug::nice_warn!("the song drag: {e}");
                false
            }
        }
    }
}

fn ui_target(t: LiveTarget) -> UiLiveTarget {
    match t {
        LiveTarget::Cutoff => UiLiveTarget::Cutoff,
        LiveTarget::Resonance => UiLiveTarget::Resonance,
        LiveTarget::EnvMod => UiLiveTarget::EnvMod,
        LiveTarget::Decay => UiLiveTarget::Decay,
        LiveTarget::Accent => UiLiveTarget::Accent,
    }
}

fn instance_target(t: UiLiveTarget) -> LiveTarget {
    match t {
        UiLiveTarget::Cutoff => LiveTarget::Cutoff,
        UiLiveTarget::Resonance => LiveTarget::Resonance,
        UiLiveTarget::EnvMod => LiveTarget::EnvMod,
        UiLiveTarget::Decay => LiveTarget::Decay,
        UiLiveTarget::Accent => LiveTarget::Accent,
    }
}

/// The live MIDI output's status line: the prepared notes and, when nothing is
/// sent, the reason (no song, the panel preview, the host stopped) instead of the
/// old silence; events the host refused are counted on the same line.
fn midi_out_status_text(s: &instance::MidiOutStatus) -> String {
    let notes = if s.notes == 1 {
        "1 nota".to_string()
    } else {
        format!("{} notas", s.notes)
    };
    let prepared = if s.notes == 1 {
        "1 nota preparada".to_string()
    } else {
        format!("{} notas preparadas", s.notes)
    };
    let mut text = match &s.error {
        Some(e) if e == "no song loaded" => {
            "Enviar notas ligado, mas sem música .rbs carregada — abra uma música".into()
        }
        Some(e) => format!("Enviar notas ligado, mas não deu para preparar as notas: {e}"),
        None if s.notes == 0 => "Enviar notas ligado, mas nenhuma nota preparada".into(),
        None if s.previewing => format!(
            "Enviar notas ligado ({notes}), mas o Play do painel não envia — dê Play \
             no Ableton"
        ),
        None if !s.host_playing => {
            format!("Enviar notas ligado ({prepared}) — dê Play no Ableton")
        }
        None => format!("Enviando notas p/ faixa ({prepared})"),
    };
    if s.dropped > 0 {
        let events = if s.dropped == 1 { "evento" } else { "eventos" };
        text += &format!("; o host descartou {} {events}", s.dropped);
    }
    text
}

/// The suite's modular suggestion after a single load (the user's ask): the song's other
/// instances of this kind each play in their own DAW track. `None` when this was the only
/// one.
fn parallel_hint(
    kind: crate::single::Kind,
    instances: &[crate::single::Single],
    chosen: usize,
) -> Option<String> {
    let others: Vec<String> = instances
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != chosen)
        .map(|(_, s)| s.name(kind))
        .collect();
    if others.is_empty() {
        return None;
    }
    Some(format!(
        "O arquivo também tem {}. Abra outra faixa MIDI com este plugin, carregue o mesmo \
         arquivo e escolha {} na pergunta: as faixas tocam juntas, no tempo do host.",
        others.join(", "),
        others.join(" ou ")
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU32;
    use std::time::{Duration, Instant};

    use super::*;

    /// The parallel-suite hint after a single load: it lists the song's other instances of
    /// the kind (the second 303, the rack modules), and is `None` when this was the only one.
    #[test]
    fn the_parallel_hint_lists_the_song_s_other_instances() {
        let hint = parallel_hint(
            crate::single::Kind::Tb303,
            &[
                crate::single::Single::Fixed(0),
                crate::single::Single::Fixed(1),
            ],
            0,
        )
        .expect("the song's second 303 hints");
        assert!(hint.contains("303-2"), "{hint}");
        assert_eq!(
            parallel_hint(
                crate::single::Kind::Tr909,
                &[crate::single::Single::Fixed(0)],
                0
            ),
            None
        );
    }

    /// The live output's status line names each silent reason instead of saying
    /// nothing: no song, the panel preview, the host stopped, and the sends the
    /// host refused; playing, it says it is sending and how many notes are ready.
    #[test]
    fn the_midi_out_status_names_why_nothing_is_sent() {
        let base = instance::MidiOutStatus {
            notes: 242,
            error: None,
            dropped: 0,
            host_playing: false,
            previewing: false,
        };
        assert_eq!(
            midi_out_status_text(&base),
            "Enviar notas ligado (242 notas preparadas) — dê Play no Ableton"
        );
        assert_eq!(
            midi_out_status_text(&instance::MidiOutStatus {
                previewing: true,
                host_playing: true,
                ..base.clone()
            }),
            "Enviar notas ligado (242 notas), mas o Play do painel não envia — dê Play \
             no Ableton"
        );
        assert_eq!(
            midi_out_status_text(&instance::MidiOutStatus {
                notes: 0,
                error: Some("no song loaded".into()),
                ..base.clone()
            }),
            "Enviar notas ligado, mas sem música .rbs carregada — abra uma música"
        );
        assert_eq!(
            midi_out_status_text(&instance::MidiOutStatus {
                host_playing: true,
                dropped: 3,
                ..base
            }),
            "Enviando notas p/ faixa (242 notas preparadas); o host descartou 3 eventos"
        );
    }

    /// Waits up to a second for `n` wake-ups.
    fn wait_for(count: &AtomicU32, n: u32) -> bool {
        let end = Instant::now() + Duration::from_secs(1);
        while Instant::now() < end {
            if count.load(Ordering::SeqCst) >= n {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    #[test]
    fn the_repaint_clock_wakes_at_the_requested_time_and_not_otherwise() {
        let count = Arc::new(AtomicU32::new(0));
        let clock = RepaintClock::start({
            let c = count.clone();
            move || {
                c.fetch_add(1, Ordering::SeqCst);
            }
        });
        let r = clock.handle();
        // no request: no wake-up
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(count.load(Ordering::SeqCst), 0);
        // never (egui's "no repaint")
        r.request_after(Duration::MAX);
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(count.load(Ordering::SeqCst), 0);
        // a delayed request: not before its time, then once
        let t0 = Instant::now();
        r.request_after(Duration::from_millis(60));
        assert!(wait_for(&count, 1));
        assert!(
            t0.elapsed() >= Duration::from_millis(60),
            "{:?}",
            t0.elapsed()
        );
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(count.load(Ordering::SeqCst), 1, "one wake-up per request");
        // an immediate request (egui's zero delay, also from inside a frame) wakes at once;
        // a later request does not delay an earlier one
        let t0 = Instant::now();
        r.request_after(Duration::ZERO);
        r.request_after(Duration::from_secs(5));
        assert!(wait_for(&count, 2));
        assert!(t0.elapsed() < Duration::from_millis(500));
        // dropping the clock ends its thread
        drop(clock);
        r.request_after(Duration::ZERO);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_panic_in_an_entry_point_becomes_an_error() {
        assert_eq!(guard("x", || 3), Ok(3));
        let e = guard("spawn", || -> i32 { panic!("could not create new class") }).unwrap_err();
        assert_eq!(e, "the editor's spawn panicked: could not create new class");
        let e = guard_err("set_parent", || -> Result<(), BaseviewError> {
            panic!("{}", String::from("boom"))
        })
        .unwrap_err();
        assert!(e.to_string().contains("set_parent panicked: boom"), "{e}");
    }

    /// The single's window is its transport strip and focused row (592 x 167) fitted in
    /// the panel area with the menu bar and the single's small desk margin
    /// around it: 636 x 201, not the rack's 656 x 762 and smaller than the
    /// old 656 x 221 header.
    #[test]
    fn single_size_is_the_focused_row_fitted() {
        assert_eq!(single_size(), (636, 201));
        assert_ne!(single_size(), DEFAULT_SIZE);
    }

    /// A single editor opens at its instrument's size, and a saved size from when the
    /// single showed the full rack is discarded while a saved single size is kept.
    #[test]
    fn a_single_editor_opens_at_its_instruments_size() {
        use std::sync::Arc;

        use crate::instance::OrbParams;
        use crate::single::Kind;

        let p = Arc::new(OrbParams::new_single(Kind::Tb303));
        let e = OrbEditor::new(p.clone());
        assert_eq!(e.logical_size(), single_size());
        // a saved rack size (tall) is discarded
        p.set_editor_size(DEFAULT_SIZE);
        assert_eq!(e.logical_size(), single_size());
        // a saved single size is kept, as is a resized single window
        p.set_editor_size(single_size());
        assert_eq!(e.logical_size(), single_size());
        p.set_editor_size((700, 260));
        assert_eq!(e.logical_size(), (700, 260));
        // exactly the old default migrates to the smaller header...
        p.set_editor_size((656, 221));
        assert_eq!(e.logical_size(), (636, 201));
        assert_eq!(e.logical_size(), single_size());
        // ...but a size near it is the user's own and is kept
        p.set_editor_size((656, 220));
        assert_eq!(e.logical_size(), (656, 220));
        p.set_editor_size((657, 221));
        assert_eq!(e.logical_size(), (657, 221));
        // the old transport-less single size (656 x 169) is too short now
        p.set_editor_size((656, 169));
        assert_eq!(e.logical_size(), single_size());
        // the rack keeps its size
        let r = OrbEditor::new(Arc::new(OrbParams::new()));
        assert_eq!(r.logical_size(), DEFAULT_SIZE);
    }

    /// A single's resize hint lets the window be as short as its instrument, so the host
    /// does not force it back to the rack's height; the rack keeps its minimum.
    #[test]
    fn a_singles_resize_hint_is_as_short_as_its_instrument() {
        use std::sync::Arc;

        use nice_plug::editor::SizeConstraints;

        use crate::instance::OrbParams;
        use crate::single::Kind;

        fn min_h(hint: ResizeHint) -> f32 {
            match hint.size_constraints {
                SizeConstraints::Logical { min_size, .. } => {
                    min_size.map(|s| s.height).unwrap_or(0.0)
                }
                _ => panic!("expected logical size constraints"),
            }
        }

        let s = OrbEditor::new(Arc::new(OrbParams::new_single(Kind::Tr808)));
        assert_eq!(min_h(s.hint()), 201.0);
        let r = OrbEditor::new(Arc::new(OrbParams::new()));
        assert_eq!(min_h(r.hint()), 580.0);
    }

    /// The single's minimum height lets its window through, where the rack's minimum
    /// would clamp it back to the rack's height.
    #[test]
    fn adjust_logical_min_lets_a_single_window_through() {
        assert_eq!(adjust_logical_min((636.0, 201.0), 201.0), (636.0, 201.0));
        assert_eq!(adjust_logical_min((636.0, 100.0), 201.0), (636.0, 201.0));
        assert_eq!(adjust_logical((636.0, 201.0)), (636.0, 580.0));
    }
}
