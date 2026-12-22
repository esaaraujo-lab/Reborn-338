//! The web page (task-172, `docs/web.md` section 7): the standalone app's window as a page,
//! built for wasm32 by `scripts/build-web.sh` (the module `crates/orb-web` calls [`start`]).
//!
//! What the browser gives the page instead of the desktop's:
//! - **Files.** The page sees no folders of the computer. The songs and mods it reads are those the
//!   user picked ([`pick`]: File > Open..., the Mods menu's Choose File... and Choose Mods
//!   Folder...) or dropped onto the page ([`App::web_dropped`]), held in memory for the session
//!   (`orb_cli::fs`: [`SONGS_DIR`] for songs and single mods, [`MODS_DIR`] for the picked mods
//!   folder). The rb-songs and rb-mods collections are files of the memory file system too
//!   ([`crate::collection`]: `/rb-songs/...`, `/rb-mods/...`), listed from the page's `index.json`
//!   and downloaded when used ([`App::web_load_then`], task-174). Save As and Export ask the
//!   browser where to write ([`pick_save`]: its own save picker, `showSaveFilePicker`, where it has
//!   one, else a download named after the song); there is no in-app save dialog on the web.
//! - **Settings** in `localStorage`, under the key `/OpenRB-338/OpenRB-338.toml`, the same TOML
//!   text as the native file (`settings.rs`, task-170).
//! - **Audio** in an AudioWorklet ([`orb_player::web::WebOutput`] and
//!   [`orb_player::remote::Player`], docs/web.md sections 1 to 6), at 44100 Hz.
//! - **A panic** logs to the console (eframe's handler, then [`install_panic_hook`]'s line) and
//!   shows the page's error banner (the `#orb-error` element of `web/index.html`, a top strip, not
//!   a modal); the module is dead after it (wasm32 aborts), so it offers Recarregar.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// The folder of the songs and single mods picked or dropped, and of the saves.
pub const SONGS_DIR: &str = "/Songs";
/// The folder under which a picked mods folder is kept (`/Mods/<its name>`).
pub const MODS_DIR: &str = "/Mods";
/// The folder of the audio files picked or dropped for the 3-M4T1C's lanes.
pub const SAMPLES_DIR: &str = "/Samples";

fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

fn document() -> Option<web_sys::Document> {
    window()?.document()
}

fn js_text(e: JsValue) -> String {
    e.as_string()
        .or_else(|| {
            e.dyn_ref::<js_sys::Error>()
                .map(|e| String::from(e.message()))
        })
        .unwrap_or_else(|| format!("{e:?}"))
}

// ---- localStorage ----------------------------------------------------------------------------

/// The value of `key` in the page's `localStorage` (none: no such key, or no storage).
pub fn storage_get(key: &str) -> Option<String> {
    window()?.local_storage().ok()??.get_item(key).ok()?
}

/// Sets `key` in the page's `localStorage`.
pub fn storage_set(key: &str, value: &str) -> Result<(), String> {
    let s = window()
        .and_then(|w| w.local_storage().ok().flatten())
        .ok_or("this browser gives the page no localStorage")?;
    s.set_item(key, value).map_err(js_text)
}

// ---- downloads -------------------------------------------------------------------------------

/// Has the browser download `bytes` as the file `name` (a Blob URL on a link that is clicked).
/// The link is off-screen, not `display: none`: Safari and some mobile browsers ignore a click
/// on a hidden link, so the download never starts and nothing tells the user. The link stays in
/// the page a moment so the browser has started the download before it goes.
pub fn download(name: &str, bytes: &[u8]) -> Result<(), String> {
    let doc = document().ok_or("no document")?;
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("application/octet-stream");
    let blob =
        web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag).map_err(js_text)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js_text)?;
    let a: web_sys::HtmlAnchorElement = doc
        .create_element("a")
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "not an anchor")?;
    a.set_href(&url);
    a.set_download(name);
    let style = a.style();
    style.set_property("position", "fixed").map_err(js_text)?;
    style.set_property("left", "-10000px").map_err(js_text)?;
    style.set_property("top", "0").map_err(js_text)?;
    let body = doc.body().ok_or("no body")?;
    body.append_child(&a).map_err(js_text)?;
    a.click();
    let remove = Closure::once_into_js(move || {
        let _ = body.remove_child(&a);
    });
    if let Some(w) = window() {
        let _ =
            w.set_timeout_with_callback_and_timeout_and_arguments_0(remove.unchecked_ref(), 1_000);
    }
    // the download has started from the URL; it is freed a while later
    let revoke = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    if let Some(w) = window() {
        let _ =
            w.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 60_000);
    }
    Ok(())
}

// ---- the page's title and the unload question ------------------------------------------------

/// Sets the page's title (eframe's web runner does not apply `ViewportCommand::Title`).
pub fn set_title(title: &str) {
    if let Some(d) = document() {
        d.set_title(title);
    }
}

/// Whether the browser asks before the page is closed or reloaded: while the song has unsaved
/// changes (the native window's close prompt; a page can only ask the browser's own question).
pub fn set_unsaved(unsaved: bool) {
    thread_local! {
        static SET: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    }
    if SET.replace(Some(unsaved)) == Some(unsaved) {
        return;
    }
    let Some(w) = window() else {
        return;
    };
    if unsaved {
        let f = Closure::<dyn Fn(web_sys::Event)>::new(|e: web_sys::Event| e.prevent_default());
        w.set_onbeforeunload(Some(f.as_ref().unchecked_ref()));
        f.forget();
    } else {
        w.set_onbeforeunload(None);
    }
}

// ---- Options > Radio Mode (task-338) ---------------------------------------------------------

/// How long a pick may take (the prompt, the downloads) before radio mode gives up on it and
/// looks for the next loop end, in milliseconds.
const RADIO_PICK_MS: f64 = 60_000.0;

/// Options > Radio Mode of the page (task-338, `docs/web.md` section 9.5): keeps opening and
/// playing random songs of the collection, one at each loop end. Not kept between loads.
#[derive(Default)]
pub struct Radio {
    /// The menu item's check.
    pub(crate) on: bool,
    /// The turn-on's open waits for the unsaved-changes prompt of this document: a Cancel turns
    /// radio mode off again.
    arming: Option<u64>,
    /// A random song was asked for while this document was open, at this time (`Date.now()`):
    /// no other is asked for until the document changes or the time runs out.
    picked: Option<(u64, f64)>,
    /// The document number last seen.
    seen: u64,
    /// The song opened by radio mode is to be played as soon as its player is ready.
    play_due: bool,
    /// Radio mode was started by a link: until the audio runs (the first tap), the status line
    /// says to tap.
    hint: bool,
    /// The last frame's transport in the open document: its number, position, loop start and
    /// loop end in ticks.
    prev: Option<(u64, i32, i32, i32)>,
    /// The loop ends the engine counted for the song playing (task-340): the signal that
    /// cannot be missed between two sparse frames. None until the first frame read it;
    /// a new document resets it.
    loops: Option<u32>,
    /// The style the picks are filtered by (task-340): `All` takes every style.
    pub(crate) style: crate::collection::Style,
    /// The styles the selector offers (task-340 fix): the index's
    /// `radio_styles`, computed when the index lands; empty until then
    /// (the selector offers every style while the collection is loading).
    pub(crate) available_styles: Vec<crate::collection::Style>,
}

// ---- the address bar and the History API (task-326) ------------------------------------------

/// What the page's links need of the app (`App::web_nav_frame`).
#[derive(Default)]
pub struct WebNav {
    /// The document number the address was last made for.
    pub(crate) seen: u64,
    /// The link of the open document: a collection song (with the collection mod it plays when
    /// that is not the one it resolves to), a collection mod's demo song, or none.
    pub(crate) doc_link: Option<crate::collection::Link>,
    /// The collection mod whose demo song was just opened (`App::open_demo_inner`).
    pub(crate) demo_of: Option<PathBuf>,
    /// The collection mod whose demo song is the open document (taken from `demo_of` when the
    /// document changes).
    pub(crate) demo: Option<PathBuf>,
    /// A link's song and the mod it names (`?song=&mod=`): the mod is used once that song is
    /// the document.
    pub(crate) pending_mod: Option<(PathBuf, PathBuf)>,
    /// The link the page was loaded with, until the index is read and it is opened.
    pub(crate) initial: Option<crate::collection::Link>,
    /// The page was loaded with `radio=true` (task-338), until the index is read and radio mode
    /// is turned on (the address keeps the parameter meanwhile).
    pub(crate) initial_radio: bool,
    /// While a Back or Forward is being followed: the history entry it left.
    pub(crate) from: Option<i64>,
    /// The autosave to restore once the collection index is read (its
    /// mod downloads first, as a collection song's does): the memory
    /// path its bytes were written to, its name, its modified flag.
    /// Restoring at startup applied the mod before it was downloaded
    /// ("not read from the computer yet", Elton 13/12).
    pub(crate) pending_autosave: Option<(PathBuf, String, bool, u64, bool)>,
    /// The IndexedDB autosave read is still in flight: autosave writes
    /// wait, so a first edit never overwrites the record being restored.
    pub(crate) autosave_restore_pending: bool,
}

thread_local! {
    /// The number of the history entry shown: each entry this page pushes has its number in its
    /// state (`{n}`), so a Back or Forward knows its direction and size.
    static HIST_N: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

fn history() -> Option<web_sys::History> {
    window()?.history().ok()
}

/// The page's query string (`?song=...`), or "".
fn location_search() -> String {
    window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default()
}

/// The page's `orb-skin` meta tag (`<meta name="orb-skin" content="classic">`), or none:
/// a page whose skin the query may still override.
fn meta_skin() -> Option<String> {
    document()?
        .query_selector("meta[name=\"orb-skin\"]")
        .ok()?
        .and_then(|el| el.get_attribute("content"))
}

fn state_n(state: &JsValue) -> i64 {
    js_sys::Reflect::get(state, &"n".into())
        .ok()
        .and_then(|n| n.as_f64())
        .unwrap_or(0.0) as i64
}

fn history_n() -> i64 {
    history()
        .and_then(|h| h.state().ok())
        .map_or(0, |s| state_n(&s))
}

/// Makes the address `query` on the page's path: a new history entry (`push`) or the current
/// one replaced.
fn set_url(query: &str, push: bool) {
    let (Some(w), Some(h)) = (window(), history()) else {
        return;
    };
    let Ok(path) = w.location().pathname() else {
        return;
    };
    let n = if push { HIST_N.get() + 1 } else { HIST_N.get() };
    let state = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&state, &"n".into(), &(n as f64).into());
    let url = format!("{path}{query}");
    let r = if push {
        h.push_state_with_url(&state, "", Some(&url))
    } else {
        h.replace_state_with_url(&state, "", Some(&url))
    };
    match r {
        Ok(()) => HIST_N.set(n),
        Err(e) => {
            web_sys::console::warn_1(&format!("OpenRB-338: the address: {}", js_text(e)).into())
        }
    }
}

/// Reports every Back and Forward (`Picked::Popstate`).
fn listen_popstate() {
    let Some(w) = window() else {
        return;
    };
    let f = Closure::<dyn Fn(web_sys::PopStateEvent)>::new(|e: web_sys::PopStateEvent| {
        picked(Picked::Popstate(
            crate::collection::Link::parse(&location_search()),
            state_n(&e.state()),
        ));
    });
    let _ = w.add_event_listener_with_callback("popstate", f.as_ref().unchecked_ref());
    f.forget();
}

// ---- the loading screen ----------------------------------------------------------------------

thread_local! {
    /// The loading screen is gone: the app is drawn and takes input.
    static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Shows `what` on the page's loading screen (`#orb-loading`, which covers the page and takes
/// the input until [`loaded`]), with its bar at `fraction` (none: no bar).
pub fn loading(what: &str, fraction: Option<f64>) {
    let Some(doc) = document() else {
        return;
    };
    if let Some(t) = doc.get_element_by_id("orb-loading-text") {
        let text = match fraction {
            Some(f) => format!("{what}... {:.0}%", f * 100.0),
            None => format!("{what}..."),
        };
        t.set_text_content(Some(&text));
    }
    if let Some(b) = doc
        .get_element_by_id("orb-loading-bar")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let w = fraction.map_or("0%".to_string(), |f| format!("{:.1}%", f * 100.0));
        let _ = b.style().set_property("width", &w);
    }
}

/// Shows or hides the loading screen (`#orb-loading`).
fn cover(shown: bool) {
    if let Some(e) = document()
        .and_then(|d| d.get_element_by_id("orb-loading"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = e
            .style()
            .set_property("display", if shown { "flex" } else { "none" });
    }
}

thread_local! {
    /// The parts of a redraw rasterized so far, while the loading screen covers it.
    static REDRAWN: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// After the start: a frame's slice of the part textures rasterized `done` parts that had no
/// texture of any size, and `left` such parts wait (a skin drawn for the first time, View >
/// Modern after a start in Classic). While any waits, the loading screen covers the panel with
/// the drawing's progress, as at the start: the page never shows a half-drawn panel. A few
/// such parts, done in one slice (the frame shows them whole), show nothing.
pub fn redraw_progress(done: usize, left: usize) {
    if !LOADED.get() {
        return;
    }
    let before = REDRAWN.get();
    if left == 0 {
        if before.is_some() {
            REDRAWN.set(None);
            cover(false);
            focus_canvas();
        }
        return;
    }
    let done = before.unwrap_or(0) + done;
    REDRAWN.set(Some(done));
    if before.is_none() {
        cover(true);
    }
    loading(
        "Drawing the panel",
        Some(done as f64 / (done + left) as f64),
    );
}

fn focus_canvas() {
    if let Some(c) = document()
        .and_then(|d| d.get_element_by_id("orb-canvas"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = c.focus();
    }
}

/// Hides the loading screen (kept for a redraw, [`redraw_progress`]) and gives the canvas the
/// keyboard.
fn loaded() {
    LOADED.set(true);
    cover(false);
    focus_canvas();
}

// ---- the file pickers ------------------------------------------------------------------------

/// What a picker is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// File > Open: one song.
    Song,
    /// Mods > Choose File...: one mod.
    Mod,
    /// Mods > Choose Mods Folder...: a folder, whose mods become the Mods folder.
    ModsFolder,
    /// The 3-M4T1C row's LOAD: one audio file for the lane that asked.
    Sample,
}

impl Pick {
    /// The id of its `<input type=file>` (kept in the page, so a test can give it files).
    pub fn input_id(self) -> &'static str {
        match self {
            Pick::Song => "orb-pick-song",
            Pick::Mod => "orb-pick-mod",
            Pick::ModsFolder => "orb-pick-mods-folder",
            Pick::Sample => "orb-pick-sample",
        }
    }
}

/// What a save picker is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveFor {
    /// File > Save As (and Save of a song with no place yet): the song.
    Song,
    /// File > Export audio: the loop as FLAC.
    Export,
    /// File > Export Standard .rbs: the song as a plain ReBirth file.
    StandardRbs,
}

/// Where the browser writes a saved file: the file handle the user chose in the browser's save
/// picker, or none (a download named `name`).
#[derive(Clone, Debug)]
pub struct SaveTarget {
    name: String,
    handle: Option<JsValue>,
    /// A download because the browser's save picker failed (not because it has none): the
    /// status says so, as the song is then not tied to a file (task-327).
    picker_failed: bool,
}

impl SaveTarget {
    /// A download named `name`.
    pub fn download(name: &str) -> Self {
        SaveTarget {
            name: safe_name(name),
            handle: None,
            picker_failed: false,
        }
    }

    /// The file's name, usable as one component of a memory path.
    pub fn file_name(&self) -> String {
        safe_name(&self.name)
    }
}

/// What the user picked, read into the memory file system.
#[derive(Clone, Debug)]
pub enum Picked {
    Song(PathBuf),
    /// A song whose unsaved-changes question was answered, once it and its mod are read
    /// (`App::web_fetch_and_open`).
    OpenNow(PathBuf),
    /// The demo song of this collection mod, once the mod is read (a `?mod=` link).
    Demo(PathBuf),
    /// This collection mod is the mod of the song a link opened, once the mod is read.
    LinkMod(PathBuf),
    /// The browser went Back or Forward (the History API): the link the address names now and
    /// the number of the history entry (`WebNav`).
    Popstate(Option<crate::collection::Link>, i64),
    Mod(PathBuf),
    /// A sample for the 3-M4T1C's waiting lane, read into the memory file system.
    Sample(PathBuf),
    /// A sample the browser's own decoder turned into the engine's wave (m4a, aac, ogg,
    /// flac, opus, webm...): the lane, its file's name and the wave.
    DecodedWave(usize, String, orb_engine::studio::audio_file::Wave),
    /// The folder and the number of mods (`.rbm` files) in it.
    ModsFolder(PathBuf, usize),
    /// A file dropped onto the page: its name and bytes.
    Dropped(String, Vec<u8>),
    /// A menu command that waited for its mod to be read (`App::web_load_then`).
    Command(crate::menu::Cmd),
    /// A drum kit bar choice that waited for its mod to be read:
    /// machine (0 the 808, 1 the 909) and the mod's INFO name.
    DrumKit(usize, String),
    /// What the status line shows while a picked folder is checked.
    Status(String),
    /// The collection index was read (the numbers of songs and mods) or not (task-174).
    Collection(Result<(usize, usize), String>),
    /// Where the browser's save picker (or the download fallback) says to write.
    SaveTo(SaveFor, SaveTarget),
    /// The save picker was closed without a choice.
    SaveCancelled(SaveFor),
    /// A save or an export was written: the file's name, what the status line adds, and the
    /// result.
    Written(SaveFor, String, &'static str, Result<(), String>),
    Error(String),
}

/// The audio checks' stand-ins for what an iPhone does (task-329, docs/web.md section 4.1):
/// `suspend`, `interrupt`, `close`, `stall` (the worklet stops), `hide` and `show`
/// ([`orb_player::web::WebOutput::debug`]).
#[cfg(feature = "app")]
pub fn debug_audio(what: &str) -> Result<(), String> {
    OUTPUT.with_borrow(|o| match o {
        Some(o) => o.debug(what),
        None => Err("no audio output".into()),
    })
}

/// Suspends the audio context, as a browser does before the first gesture (checks of the
/// resume, which a context running already would hide).
#[cfg(feature = "app")]
pub fn suspend_audio() {
    OUTPUT.with_borrow(|o| {
        if let Some(o) = o {
            let _ = o.context().suspend();
        }
    });
}

/// The state the last frame saw, as JSON ([`state`]).
#[cfg(feature = "app")]
pub fn state() -> String {
    let ctx = OUTPUT.with_borrow(|o| {
        o.as_ref().map(|o| {
            format!(
                concat!(
                    "\"context\":\"{}\",\"rebuilding\":{},\"events\":{:?},\"wake\":{},",
                    "\"media\":{},\"audible\":{},",
                    "\"rate\":{},\"worklet\":{},\"playback\":{},",
                    "\"loaded\":{},\"wasmMemory\":{}"
                ),
                o.recovery_state().0.as_str(),
                o.recovery_state().1,
                o.recovery_state().2,
                orb_player::web::wake::state(),
                orb_player::web::media::state(),
                o.audible(),
                o.context().sample_rate(),
                o.worklet_stats()
                    .and_then(|v| js_sys::JSON::stringify(&v).ok())
                    .and_then(|s| s.as_string())
                    .unwrap_or_else(|| "null".into()),
                // Chrome's `AudioContext.playbackStats` (underruns), where there is one
                js_sys::Reflect::get(o.context(), &"playbackStats".into())
                    .ok()
                    .filter(|v| v.is_object())
                    .map(|v| {
                        let n = |k: &str| {
                            js_sys::Reflect::get(&v, &k.into())
                                .ok()
                                .and_then(|x| x.as_f64())
                                .map_or("null".into(), |x| x.to_string())
                        };
                        format!(
                            "{{\"underrunEvents\":{},\"underrunDuration\":{}}}",
                            n("underrunEvents"),
                            n("underrunDuration")
                        )
                    })
                    .unwrap_or_else(|| "null".into()),
                LOADED.get(),
                wasm_bindgen::memory()
                    .unchecked_into::<js_sys::WebAssembly::Memory>()
                    .buffer()
                    .unchecked_into::<js_sys::ArrayBuffer>()
                    .byte_length()
            )
        })
    });
    let frame = STATE.with_borrow(|s| s.clone());
    format!(
        "{{{},{},{}}}",
        ctx.unwrap_or_else(|| "\"context\":null".into()),
        collection_state(),
        if frame.is_empty() {
            "\"frames\":null".into()
        } else {
            frame
        }
    )
}

thread_local! {
    /// The last frame's state ([`state`]): what the page's checks read (task-172).
    static STATE: RefCell<String> = const { RefCell::new(String::new()) };
    static PICKED: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
}

/// Notes `p` for the next frame and has one drawn.
fn picked(p: Picked) {
    PICKED.with_borrow_mut(|v| v.push(p));
    CTX.with_borrow(|c| {
        if let Some(c) = c {
            c.request_repaint();
        }
    });
}

/// What was picked since the last call.
pub fn take_picked() -> Vec<Picked> {
    PICKED.with_borrow_mut(std::mem::take)
}

/// A file name usable as one component of a memory path.
fn safe_name(name: &str) -> String {
    let n: String = name
        .chars()
        .map(|c| if c == '/' || c == '\\' { '_' } else { c })
        .collect();
    match n.as_str() {
        "" | "." | ".." => "unnamed".into(),
        _ => n,
    }
}

/// The `<input type=file>` of `kind`, made once and kept (hidden) in the page.
fn input(kind: Pick) -> Result<web_sys::HtmlInputElement, String> {
    let doc = document().ok_or("no document")?;
    if let Some(e) = doc.get_element_by_id(kind.input_id()) {
        return e.dyn_into().map_err(|_| "not an input".into());
    }
    let input: web_sys::HtmlInputElement = doc
        .create_element("input")
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "not an input")?;
    input.set_type("file");
    input.set_id(kind.input_id());
    input
        .style()
        .set_property("display", "none")
        .map_err(js_text)?;
    match kind {
        Pick::Song => input.set_accept(".rbs,.rbse"),
        Pick::Mod => input.set_accept(".rbm"),
        Pick::ModsFolder => {
            input.set_multiple(true);
            input.set_webkitdirectory(true);
        }
        Pick::Sample => input
            .set_accept(".wav,.aiff,.aif,.mp3,.m4a,.aac,.ogg,.oga,.flac,.opus,.webm,.mp4,audio/*"),
    }
    let target = input.clone();
    let on_change = Closure::<dyn Fn()>::new(move || {
        let Some(files) = target.files() else {
            return;
        };
        let files: Vec<web_sys::File> = (0..files.length()).filter_map(|i| files.get(i)).collect();
        if files.is_empty() {
            // the same file picked again must fire `change` again
            target.set_value("");
            return;
        }
        // The input is cleared only after the read: clearing it first can
        // invalidate the picked file's handle on Android Chrome (a
        // content-provider backed file), and the read then lands empty —
        // a valid song refused as "not RB40/RBSE at offset 0" (Elton,
        // 14/12: Terracotta.rbs with the radio on).
        let target = target.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let r = read_picked(kind, files).await;
            target.set_value("");
            picked(r.unwrap_or_else(Picked::Error));
        });
    });
    input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
    on_change.forget();
    doc.body()
        .ok_or("no body")?
        .append_child(&input)
        .map_err(js_text)?;
    Ok(input)
}

/// The bytes of a picked file.
async fn bytes_of(f: &web_sys::File) -> Result<Vec<u8>, String> {
    let buf = wasm_bindgen_futures::JsFuture::from(f.array_buffer())
        .await
        .map_err(|e| format!("{}: não consegui ler: {}", f.name(), js_text(e)))?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// The bytes of a picked file, checked against the size the browser
/// reported for it: a short or empty read (an invalidated handle, a file
/// that changed under the picker) is retried once, and a read that still
/// disagrees is an error naming both sizes — never bytes that later fail
/// as an invalid song/mod/sample (Terracotta.rbs, 14/12).
async fn bytes_of_checked(f: &web_sys::File) -> Result<Vec<u8>, String> {
    let want = f.size() as usize;
    let mut bytes = bytes_of(f).await?;
    if bytes.len() != want {
        bytes = bytes_of(f).await?;
    }
    if bytes.len() != want {
        return Err(format!(
            "{}: li {} bytes, mas o navegador diz que o arquivo tem {want}; \
             tente abrir de novo",
            f.name(),
            bytes.len()
        ));
    }
    Ok(bytes)
}

/// The engine's rate: whatever the browser decoded at is resampled to it.
const ENGINE_RATE: f32 = 44_100.0;

/// The sample budget the hand decoder enforces (240 MiB of f32 frame pairs), here in
/// frames, so a browser-decoded file cannot blow the audio thread's memory either.
const DECODE_FRAMES_MAX: usize = 240 * 1024 * 1024 / 8;

/// The browser's own decoder (`decode_audio_data` on a throwaway offline context, which
/// needs no gesture): whatever the hand decoder refuses — m4a, aac, ogg, flac, opus,
/// webm — comes back as the engine's wave, resampled to the engine's rate by linear
/// interpolation, mono doubled to stereo.
async fn browser_decode(bytes: &[u8]) -> Result<orb_engine::studio::audio_file::Wave, String> {
    use wasm_bindgen::JsCast;
    let ctx = web_sys::OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(
        2,
        1,
        ENGINE_RATE,
    )
    .map_err(js_text)?;
    let ab = js_sys::Uint8Array::from(bytes).buffer();
    let audio = wasm_bindgen_futures::JsFuture::from(ctx.decode_audio_data(&ab).map_err(js_text)?)
        .await
        .map_err(js_text)?;
    let audio: web_sys::AudioBuffer = audio
        .dyn_into()
        .map_err(|_| "the browser decoded into something else".to_string())?;
    let rate = audio.sample_rate();
    let len = audio.length() as usize;
    if len * 8 > DECODE_FRAMES_MAX {
        return Err(format!(
            "Decoded audio exceeds the 240 MiB memory budget ({} frames)",
            len
        ));
    }
    let l = audio
        .get_channel_data(0)
        .map_err(|_| "the decoder returned no channel")?;
    let r = audio.get_channel_data(1).unwrap_or_else(|_| l.clone());
    let wave = |frames: Vec<[f32; 2]>| orb_engine::studio::audio_file::Wave { frames };
    if (rate - ENGINE_RATE).abs() < 0.5 {
        // the copy in chunks too: a ten-minute file is millions of frames and the page
        // must keep painting while they move
        let mut frames = Vec::with_capacity(len);
        let mut done = 0usize;
        while done < len {
            let end = (done + DECODE_CHUNK).min(len);
            frames.extend((done..end).map(|i| [l[i], r[i]]));
            done = end;
            breathe().await;
        }
        Ok(wave(frames))
    } else {
        let n = ((len as f64) * f64::from(ENGINE_RATE) / f64::from(rate))
            .round()
            .max(1.0) as usize;
        let step = (len as f64 - 1.0) / (n as f64 - 1.0).max(1.0);
        let mut frames = Vec::with_capacity(n);
        let mut done = 0usize;
        while done < n {
            let end = (done + DECODE_CHUNK).min(n);
            for i in done..end {
                let pos = i as f64 * step;
                let i0 = (pos as usize).min(len - 1);
                let i1 = (i0 + 1).min(len - 1);
                let t = (pos - i0 as f64) as f32;
                frames.push([l[i0] + (l[i1] - l[i0]) * t, r[i0] + (r[i1] - r[i0]) * t]);
            }
            done = end;
            breathe().await;
        }
        Ok(wave(frames))
    }
}

/// The resample's chunk, in frames: between chunks the decoder yields to the browser.
const DECODE_CHUNK: usize = 1 << 18;

/// One macrotask of rest: a resolved-promise await is a microtask (the page would not
/// paint), so this goes through `setTimeout(0)` — the page keeps breathing while a long
/// file's chunks move.
async fn breathe() {
    let window = web_sys::window().expect("no window");
    wasm_bindgen_futures::JsFuture::from(js_sys::Promise::new(&mut |res, _rej| {
        window
            .set_timeout_with_callback_and_timeout_and_arguments_0(&res, 0)
            .expect("setTimeout");
    }))
    .await
    .expect("setTimeout future");
}

/// A pause between download attempts (the retry of [`fetch_file`]).
async fn sleep_ms(ms: i32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let p = js_sys::Promise::new(&mut |res, _rej| {
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

/// Where the bytes of a lazy file (`orb_cli::fs::insert_lazy`) come from.
#[derive(Clone, Debug)]
enum Source {
    /// A mod of a picked mods folder: the browser's handle of the file.
    Picked(web_sys::File),
    /// A file of the rb-songs or rb-mods collection: downloaded and checked (task-174).
    Remote(crate::collection::File),
}

thread_local! {
    /// The sources of the files not read yet (`orb_cli::fs::insert_lazy`), by path.
    static LAZY: RefCell<std::collections::HashMap<PathBuf, Source>> =
        RefCell::new(std::collections::HashMap::new());
}

/// Bytes `start..end` of a picked file (the browser reads that part only).
async fn slice_of(f: &web_sys::File, start: f64, end: f64) -> Option<Vec<u8>> {
    let blob = f.slice_with_f64_and_f64(start, end).ok()?;
    let buf = wasm_bindgen_futures::JsFuture::from(blob.array_buffer())
        .await
        .ok()?;
    Some(js_sys::Uint8Array::new(&buf).to_vec())
}

/// The INFO of a mod file, with the checks of `rbm::Rbm::parse` and without reading the
/// samples: [`rbm::Walk`] (the parse's own walk) is given the slices it asks for, the CAT
/// header, every chunk header, the start of every `EMBF` up to its name's NUL and the INFO body.
/// `None` for a file the parse refuses or that has no 1280-byte INFO, as natively.
/// Each read takes at least [`READ_AHEAD`] bytes (to the file's end), so a chunk header and the
/// `EMBF` name after it are one read: a browser's read of a slice costs about a millisecond
/// whatever its size.
async fn mod_info_of(f: &web_sys::File) -> Option<rbm::Info> {
    let size = f.size() as usize;
    let mut w = rbm::Walk::new(size);
    let (mut start, mut buf) = (0usize, Vec::new());
    while let rbm::Want::Bytes { at, len } = w.want() {
        if at < start || at + len > start + buf.len() {
            let end = (at + len.max(READ_AHEAD)).min(size);
            buf = slice_of(f, at as f64, end as f64).await?;
            start = at;
        }
        w.feed(buf.get(at - start..at - start + len)?).ok()?;
    }
    w.finish().ok()?.info
}

/// The least a lazy read of a mod takes (`mod_info_of`).
const READ_AHEAD: usize = 1024;

/// How many mods of a picked folder are checked at once: the browser's reads overlap (326 mods:
/// 81 s one by one, 4.5 s 32 at a time, 3.5 s 128 at a time).
const PARALLEL_CHECKS: usize = 128;

/// Reads the picked `files` into the memory file system.
async fn read_picked(kind: Pick, files: Vec<web_sys::File>) -> Result<Picked, String> {
    match kind {
        Pick::Song | Pick::Mod => {
            let f = &files[0];
            let path = Path::new(SONGS_DIR).join(safe_name(&f.name()));
            let bytes = bytes_of_checked(f).await?;
            // a song is validated before it lands in the memory file
            // system: bad bytes never overwrite a good file of the same
            // name, and the error names what was received
            // (`session::describe_received`)
            if kind == Pick::Song {
                crate::session::open_bytes(&bytes, &path.display().to_string())?;
            }
            orb_cli::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            Ok(if kind == Pick::Song {
                Picked::Song(path)
            } else {
                Picked::Mod(path)
            })
        }
        Pick::Sample => {
            let f = &files[0];
            let path = Path::new(SAMPLES_DIR).join(safe_name(&f.name()));
            orb_cli::fs::write(&path, &bytes_of_checked(f).await?).map_err(|e| e.to_string())?;
            Ok(Picked::Sample(path))
        }
        Pick::ModsFolder => {
            // `webkitRelativePath` is `<folder>/<path in it>`; a file given without one (a
            // test's) counts as in the folder "Picked"
            let rel = |f: &web_sys::File| {
                js_sys::Reflect::get(f, &"webkitRelativePath".into())
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default()
            };
            let top = files
                .iter()
                .find_map(|f| {
                    let r = rel(f);
                    r.split_once('/').map(|(t, _)| t.to_string())
                })
                .unwrap_or_else(|| "Picked".into());
            let dir = Path::new(MODS_DIR).join(safe_name(&top));
            orb_cli::fs::remove_dir_all(&dir);
            orb_cli::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            LAZY.with_borrow_mut(|l| l.retain(|p, _| !p.starts_with(&dir)));
            let mut mods = Vec::new();
            for f in &files {
                let r = rel(f);
                let inner = r
                    .split_once('/')
                    .map_or_else(|| f.name(), |(_, i)| i.to_string());
                // only the mods at the top are kept: the Mods folder's rules read its top
                // level only (`orb_cli::mods::scan`)
                let is_mod = Path::new(&inner)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("rbm"));
                if !is_mod || inner.contains('/') {
                    continue;
                }
                // A mods folder can be large (a collection of 326 mods is 1 GB): a mod is not
                // read now, only its INFO (the Mods menu's name), and the browser's file handle
                // is kept; its bytes are read when a song or the Mods menu uses it
                // (`App::web_load_then`).
                mods.push((dir.join(safe_name(&inner)), f.clone()));
            }
            let n = mods.len();
            // the mods are checked [`PARALLEL_CHECKS`] at a time, the status line counting
            let queue = std::rc::Rc::new(RefCell::new(std::collections::VecDeque::from(mods)));
            let done = std::rc::Rc::new(std::cell::Cell::new(0usize));
            let workers = js_sys::Array::new();
            for _ in 0..PARALLEL_CHECKS.min(n) {
                let (queue, done, top) = (queue.clone(), done.clone(), top.clone());
                workers.push(&wasm_bindgen_futures::future_to_promise(async move {
                    loop {
                        let Some((path, f)) = queue.borrow_mut().pop_front() else {
                            return Ok(JsValue::UNDEFINED);
                        };
                        let info = mod_info_of(&f).await;
                        orb_cli::fs::insert_lazy(&path, f.size() as u64, info);
                        LAZY.with_borrow_mut(|l| l.insert(path, Source::Picked(f)));
                        done.set(done.get() + 1);
                        if done.get() % 16 == 0 {
                            picked(Picked::Status(format!(
                                "Reading the mods folder {top} ... {} of {n}",
                                done.get()
                            )));
                        }
                    }
                }));
            }
            wasm_bindgen_futures::JsFuture::from(js_sys::Promise::all(&workers))
                .await
                .map_err(js_text)?;
            Ok(Picked::ModsFolder(dir, n))
        }
    }
}

/// Opens the browser's file picker for `kind`; what is picked arrives in [`take_picked`]
/// (`App::web_frame` acts on it). The browser opens a picker only shortly after a click or a
/// key press, which a menu item is.
pub fn pick(kind: Pick) {
    match input(kind) {
        Ok(i) => i.click(),
        Err(e) => picked(Picked::Error(format!(
            "não consegui abrir o seletor de arquivos: {e}"
        ))),
    }
}

// ---- the save picker ------------------------------------------------------------------------

/// The browser's `showSaveFilePicker` (Chrome, Edge, Opera, Brave; not Firefox or Safari), if it
/// has one.
fn save_picker() -> Option<(web_sys::Window, js_sys::Function)> {
    let w = window()?;
    let f = js_sys::Reflect::get(&w, &"showSaveFilePicker".into()).ok()?;
    let f = f.dyn_into::<js_sys::Function>().ok()?;
    Some((w, f))
}

/// Asks the browser where to save `suggested` for `what`: its save picker, where it has one;
/// else (or when the picker cannot open) a download named `suggested`. The answer arrives as
/// [`Picked::SaveTo`] or [`Picked::SaveCancelled`]. As [`pick`], the picker opens only shortly
/// after a click or a key press.
pub fn pick_save(what: SaveFor, suggested: &str) {
    let mut fallback = SaveTarget::download(suggested);
    let Some((w, f)) = save_picker() else {
        picked(Picked::SaveTo(what, fallback));
        return;
    };
    let (description, mime, ext) = match what {
        SaveFor::Song => ("ReBirth song", "application/octet-stream", ".rbs"),
        SaveFor::Export => ("FLAC audio", "audio/flac", ".flac"),
        SaveFor::StandardRbs => ("ReBirth song", "application/octet-stream", ".rbs"),
    };
    let accept = js_sys::Object::new();
    let set = |o: &JsValue, k: &str, v: &JsValue| {
        let _ = js_sys::Reflect::set(o, &k.into(), v);
    };
    set(&accept, mime, &js_sys::Array::of1(&ext.into()));
    let kind = js_sys::Object::new();
    set(&kind, "description", &description.into());
    set(&kind, "accept", &accept);
    let opts = js_sys::Object::new();
    set(&opts, "suggestedName", &fallback.name.clone().into());
    set(&opts, "types", &js_sys::Array::of1(&kind));
    let promise = match f.call1(&w, &opts) {
        Ok(p) => js_sys::Promise::resolve(&p),
        Err(e) => {
            web_sys::console::warn_1(&e);
            fallback.picker_failed = true;
            picked(Picked::SaveTo(what, fallback));
            return;
        }
    };
    wasm_bindgen_futures::spawn_local(async move {
        match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(handle) => {
                let name = js_sys::Reflect::get(&handle, &"name".into())
                    .ok()
                    .and_then(|n| n.as_string())
                    .unwrap_or_else(|| fallback.name.clone());
                picked(Picked::SaveTo(
                    what,
                    SaveTarget {
                        name,
                        handle: Some(handle),
                        picker_failed: false,
                    },
                ));
            }
            Err(e) => {
                let name = js_sys::Reflect::get(&e, &"name".into())
                    .ok()
                    .and_then(|n| n.as_string());
                if name.as_deref() == Some("AbortError") {
                    picked(Picked::SaveCancelled(what));
                } else {
                    // no user gesture any more, a blocked picker: the download instead
                    web_sys::console::warn_1(&e);
                    let mut fallback = fallback;
                    fallback.picker_failed = true;
                    picked(Picked::SaveTo(what, fallback));
                }
            }
        }
    });
}

/// Calls `obj.method(...args)` and waits for the promise it returns.
async fn call_await(obj: &JsValue, method: &str, args: &js_sys::Array) -> Result<JsValue, JsValue> {
    let f: js_sys::Function = js_sys::Reflect::get(obj, &method.into())?.dyn_into()?;
    let p = f.apply(obj, args)?;
    wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&p)).await
}

/// Writes `bytes` to `target` (its file handle, or a download); the result arrives as
/// [`Picked::Written`].
pub fn write_target(what: SaveFor, target: &SaveTarget, bytes: Vec<u8>) {
    let name = target.name.clone();
    let Some(handle) = target.handle.clone() else {
        let r = download(&name, &bytes).map_err(|e| format!("o download falhou: {e}"));
        // a download, not a write to a file the picker chose: the status says so, and where
        // to look for the file (`how` is empty for a write to a handle)
        let how = if target.picker_failed {
            " (the save picker failed; check Downloads)"
        } else {
            " (check Downloads)"
        };
        picked(Picked::Written(what, name, how, r));
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        let r = async {
            let w = call_await(&handle, "createWritable", &js_sys::Array::new()).await?;
            let data = js_sys::Uint8Array::from(bytes.as_slice());
            call_await(&w, "write", &js_sys::Array::of1(&data)).await?;
            call_await(&w, "close", &js_sys::Array::new()).await?;
            Ok::<(), JsValue>(())
        }
        .await
        .map_err(js_text);
        picked(Picked::Written(what, name, "", r));
    });
}

// ---- the panic hook --------------------------------------------------------------------------

/// The text of the page's error banner after a panic (as the native box's, `crash::box_text`,
/// without the crash log: the console has the message and the stack).
pub fn banner_text(message: &str, location: Option<&str>) -> String {
    let at = location.map(|l| format!(" ({l})")).unwrap_or_default();
    format!(
        "O Reborn 338 parou por um erro interno. O console do navegador tem os \
         detalhes.\n\n{message}{at}\n\nRecarregue a página para começar de novo; \
         sem link na URL, o autosave tenta restaurar a música em edição."
    )
}

/// Shows `text` in the page's error banner (the `#orb-error` element with its `#orb-error-text`).
fn show_error_banner(text: &str) {
    let Some(doc) = document() else {
        return;
    };
    if let Some(t) = doc.get_element_by_id("orb-error-text") {
        t.set_text_content(Some(text));
    }
    if let Some(b) = doc.get_element_by_id("orb-error") {
        let _ = b.class_list().add_1("shown");
    }
}

/// Hides the page's error banner (the `#orb-error` element's `shown` class)
/// only while it still shows `expected`: the skin error's timer must never
/// hide a crash banner that replaced its text meanwhile.
fn hide_error_banner_if(expected: &str) {
    let Some(doc) = document() else {
        return;
    };
    let current = doc
        .get_element_by_id("orb-error-text")
        .and_then(|t| t.text_content());
    if current.as_deref() != Some(expected) {
        return;
    }
    if let Some(b) = doc.get_element_by_id("orb-error") {
        let _ = b.class_list().remove_1("shown");
    }
}

/// How long the unknown-`?skin=` error banner stays up before dismissing
/// itself: long enough to read, then the page is Modern underneath — no click
/// needed. Only the skin error dismisses itself; a panic's box stays until
/// Reload, because the app has stopped.
const SKIN_ERROR_DISMISS_MS: i32 = 5_000;

/// Chains a hook to the one installed before (eframe's, which logs the message and the stack to
/// the console): it logs the version and shows the page's error banner. `version` is the About
/// box's.
pub fn install_panic_hook(version: &'static str) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        let p = info.payload();
        let message = p
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".into());
        let location = info.location().map(|l| l.to_string());
        web_sys::console::error_1(
            &format!(
                "Reborn 338 {version}: panic: {message} ({})",
                location.as_deref().unwrap_or("?")
            )
            .into(),
        );
        show_error_banner(&banner_text(&message, location.as_deref()));
    }));
}

// ---- the player ------------------------------------------------------------------------------

/// The link's port on the web: the UI half of the worklet's player (docs/web.md section 2).
struct WebPort(orb_player::remote::Player);

impl crate::link::Port for WebPort {
    fn send(&mut self, c: orb_player::Command) -> Result<(), orb_player::Command> {
        self.0.send(c)
    }

    fn snapshot(&mut self) -> &orb_player::Snapshot {
        self.0.snapshot()
    }

    fn tracks(&mut self) -> &orb_player::Tracks {
        self.0.tracks()
    }

    fn collect_garbage(&mut self) {
        self.0.collect_garbage();
    }

    fn build(
        &self,
        song: &orb_engine::song::Song,
        samples: Option<std::sync::Arc<orb_engine::samples::SampleSet>>,
    ) -> Result<Box<orb_engine::frame::Engine>, orb_engine::frame::LoadRefused> {
        self.0.build(song, samples)
    }

    fn build_new(
        &self,
        samples: Option<std::sync::Arc<orb_engine::samples::SampleSet>>,
    ) -> Box<orb_engine::frame::Engine> {
        self.0.build_new(samples)
    }

    fn set_mod(
        &mut self,
        samples: std::sync::Arc<orb_engine::samples::SampleSet>,
    ) -> Result<(), orb_player::Command> {
        self.0.set_mod(samples)
    }

    /// The snapshot that shows the commands is told by [`WebPort::unapplied`], not by frames.
    fn follow_frames(&self) -> u64 {
        0
    }

    fn unapplied(&self) -> u64 {
        self.0.unapplied()
    }

    fn take_errors(&mut self) -> Vec<String> {
        self.0.take_errors()
    }

    fn stop_offline(&mut self) {
        self.0.stop_offline();
    }

    fn reconnect(
        &mut self,
        transport: Box<dyn orb_player::remote::Transport>,
        samples: Option<std::sync::Arc<orb_engine::samples::SampleSet>>,
    ) -> Option<Vec<orb_player::Command>> {
        Some(self.0.reconnect(transport, samples))
    }
}

thread_local! {
    /// The audio output, open for the page's life.
    static OUTPUT: RefCell<Option<orb_player::web::WebOutput>> = const { RefCell::new(None) };
}

#[cfg(feature = "app")]
thread_local! {
    static RUNNER: RefCell<Option<eframe::WebRunner>> = const { RefCell::new(None) };
}

/// Internal Live PA (web): lend this page's one output to Live PA — same
/// context/worklet, second node for instance B. The studio is suspended
/// (not polling its transport) while Live PA runs.
/// The two Live PA transports plus the web output they ride on.
#[cfg(feature = "app")]
pub type LiveAudio = (
    Box<dyn orb_player::remote::Transport>,
    Box<dyn orb_player::remote::Transport>,
    orb_player::web::WebOutput,
);

#[cfg(feature = "app")]
pub fn take_live_audio() -> Result<LiveAudio, String> {
    let mut out = OUTPUT
        .with_borrow_mut(|o| o.take())
        .ok_or_else(|| "saída de áudio da página não está pronta".to_string())?;
    if let Err(e) = out.live_enter(&orb_player::live_mix::LiveMix {
        xfade: 0.5,
        ..orb_player::live_mix::LiveMix::default()
    }) {
        OUTPUT.with_borrow_mut(|o| *o = Some(out));
        return Err(format!("saída de áudio: {e:?}"));
    }
    let a = Box::new(out.transport()) as Box<dyn orb_player::remote::Transport>;
    let Some(b) = out.dj_transport() else {
        out.dj_exit();
        OUTPUT.with_borrow_mut(|o| *o = Some(out));
        return Err("a segunda instância não tem saída de áudio".to_string());
    };
    Ok((a, Box::new(b), out))
}

/// Back to the studio: second node out, instance A full, output home.
#[cfg(feature = "app")]
pub fn restore_live_audio(mut out: orb_player::web::WebOutput) {
    out.dj_exit();
    OUTPUT.with_borrow_mut(|o| *o = Some(out));
}

/// Starts the page: the panel on `canvas`, the audio with the worklet module at `worklet_url`
/// (relative to the page, so any sub-path works). The page's query `?debug-panic` panics in the
/// first frame on purpose (the error banner's test, as the native `--debug-panic-window`).
#[cfg(feature = "app")]
pub async fn start(canvas: web_sys::HtmlCanvasElement, worklet_url: &str) -> Result<(), JsValue> {
    start_wrapped(canvas, worklet_url, |app| app).await
}

/// What the page's background watchdog drives once a second (Elton, 17/12): the
/// radio must open the next song at the loop end even when the browser window
/// is in the background and no egui frame is drawn (an occluded or inactive
/// window pauses `requestAnimationFrame`, and the frame is where the loop end
/// was noticed). A `setInterval` keeps firing while hidden (throttled to
/// about once a second), so the tick runs the radio's frame logic directly.
#[cfg(feature = "app")]
pub trait BackgroundTick {
    fn background_tick(&mut self);
}

#[cfg(feature = "app")]
impl BackgroundTick for crate::app::App {
    fn background_tick(&mut self) {
        if !self.web_radio.on {
            return;
        }
        // a radio download that landed while no frame drew opens now
        for p in take_picked() {
            self.web_picked(p);
        }
        // the panel follows the engine (transport, loop count) before the
        // radio reads it, as in a drawn frame
        if let Some(link) = &mut self.link {
            link.sync(&mut self.panel);
        }
        self.web_radio_frame();
        // a play the radio pressed reaches the engine without a frame:
        // sync again so the press event drains now, not next tick
        if let Some(link) = &mut self.link {
            link.sync(&mut self.panel);
        }
        self.note_edits();
        repaint();
    }
}

/// Like [`start`], but the page's host wraps the studio app (orb-host:
/// internal Live PA in this same page/process, Elton 16/12).
#[cfg(feature = "app")]
pub async fn start_wrapped<F, A>(
    canvas: web_sys::HtmlCanvasElement,
    worklet_url: &str,
    wrap: F,
) -> Result<(), JsValue>
where
    F: FnOnce(crate::app::App) -> A + 'static,
    A: eframe::App + BackgroundTick + 'static,
{
    use std::sync::Arc;

    let runner = eframe::WebRunner::new();
    install_panic_hook(crate::about::VERSION);
    for d in [SONGS_DIR, MODS_DIR] {
        let _ = orb_cli::fs::create_dir_all(Path::new(d));
    }
    // the pickers' inputs are in the page from the start (a check can give them files)
    for kind in [Pick::Song, Pick::Mod, Pick::ModsFolder] {
        input(kind).map_err(|e| JsValue::from_str(&e))?;
    }
    let debug_panic = window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| q.split(['?', '&']).any(|p| p == "debug-panic"));
    let mut settings = crate::settings::Settings::load();
    // ?skin=classic, ?skin=classic-modern or ?skin=modern, else the page's `orb-skin`
    // meta tag: this load's skin, not the saved setting (task-326)
    let search = location_search();
    match crate::settings::Theme::from_load(&search, meta_skin().as_deref()) {
        Ok(Some(t)) => {
            settings.set_theme_for_session(t);
        }
        Ok(None) => {}
        Err(v) => {
            web_sys::console::warn_1(
                &format!(
                    "OpenRB-338: ?skin={v}: not a skin (classic, classic-modern, modern, grafite-premium, creme-premium), ignored"
                )
                .into(),
            );
            // an unknown skin is a visible error, not a silent fall back to
            // Modern: the page's error banner says so, and the app still loads
            // Modern below; the box dismisses itself, no click needed
            let skin_error = format!(
                "?skin={v} não é uma skin. Use ?skin=modern, ?skin=classic, \
                 ?skin=classic-modern, ?skin=grafite-premium ou ?skin=creme-premium. Carregando a Modern."
            );
            show_error_banner(&skin_error);
            if let Some(w) = window() {
                let hide = Closure::once_into_js(move || hide_error_banner_if(&skin_error));
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(
                    hide.unchecked_ref(),
                    SKIN_ERROR_DISMISS_MS,
                );
            }
        }
    }
    let initial_link = crate::collection::Link::parse(&search);
    let initial_radio = crate::collection::radio_param(&search);
    HIST_N.set(history_n());
    listen_popstate();
    // the mods source of a page load is the mod collection (the user's decision of
    // 2026-11-27): a picked mods folder is for its session only, and the collection's mods
    // join the folder when the index is read (`load_index`)
    let _ = orb_cli::fs::create_dir_all(Path::new(COLLECTION_MODS));
    settings.mods_dir = Some(PathBuf::from(COLLECTION_MODS));
    load_index();
    loading("Starting the audio", None);
    let out = orb_player::web::WebOutput::start(worklet_url).await?;
    // a gesture rebuilds a context or worklet that cannot play; the frame gives the new one
    // the song (`App::web_audio_frame`, task-329)
    out.enable_rebuild();
    out.set_notify(Box::new(repaint));
    orb_player::web::media::set_notify(Box::new(repaint));
    let debug_audio = window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| q.split(['?', '&']).any(|p| p == "debug-audio"));
    // iOS and iPadOS WebKit stop the song when the page is hidden (an in-app browser's page
    // lives on after its view closes: task-329, the user's decision of 2026-11-28); `?ios` forces
    // it, for the checks on a desktop browser
    let forced_ios = window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| q.split(['?', '&']).any(|p| p == "ios"));
    let ios = window().is_some_and(|w| {
        let n = w.navigator();
        orb_player::recovery::ios_webkit(&n.user_agent().unwrap_or_default(), n.max_touch_points())
    });
    out.set_stop_on_hidden(forced_ios || ios);
    web_sys::console::log_1(
        &format!(
            "OpenRB-338: a hidden page {} the song{}",
            if forced_ios || ios { "stops" } else { "plays" },
            if forced_ios { " (?ios)" } else { "" }
        )
        .into(),
    );
    loading("Drawing the panel", None);
    let tables = Arc::new(orb_engine::tables::Tables::new());
    let samples = Some(rbm::standard::builtin_samples());
    // 256-frame engine calls on the web: a 1024 call lands whole in one
    // 128-frame AudioWorklet quantum (DW spike = travadinha, Elton 17/12)
    let player = orb_player::remote::Player::with_call_frames(
        tables.clone(),
        samples.clone(),
        256,
        Box::new(out.transport()),
    );
    OUTPUT.with_borrow_mut(|o| *o = Some(out));
    let link = crate::link::Link::with_port(Box::new(WebPort(player)), tables, samples.clone());
    let options = eframe::WebOptions::default();
    runner
        .start(
            canvas,
            options,
            Box::new(move |cc| {
                // always dark (task-127), as natively
                cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
                // the app's fonts only, as natively: eframe's fallback draws a glyph the fonts
                // lack on a 2D canvas and reads it back (getImageData), which Chrome warns about
                cc.egui_ctx.set_glyph_rasterizers(Vec::new());
                CTX.with_borrow_mut(|c| *c = Some(cc.egui_ctx.clone()));
                let mut app = crate::app::App::with_link(crate::model::Panel::new(), link, None);
                app.samples = samples;
                app.menu = true;
                app.enable_logo_anim();
                app.settings = settings;
                app.web_debug_panic = debug_panic;
                app.web_debug_audio = debug_audio;
                let restore =
                    crate::autosave::should_restore(initial_link.is_some(), initial_radio);
                app.web_nav.initial = initial_link;
                app.web_nav.initial_radio = initial_radio;
                app.action(|app| app.start(None));
                // autosave restore: a plain load reopens what the user
                // was doing, once the collection index is read so its
                // mod downloads first (`web_collection_read`)
                if restore {
                    // IndexedDB (async): the record arrives in
                    // `autosave_restore_poll`; the legacy localStorage
                    // record is the fallback there and is deleted after
                    // migration, freeing the quota it ate (14/12)
                    app.web_nav.autosave_restore_pending = true;
                    let serial = app.doc_serial;
                    wasm_bindgen_futures::spawn_local(async move {
                        let text = idb_get(AUTOSAVE_IDB_KEY).await;
                        AUTOSAVE_RESTORE.with_borrow_mut(|r| *r = Some((serial, text)));
                        repaint();
                    });
                }
                if let Some(text) = storage_get(crate::autosave::GITHUB_KEY)
                    && let Ok(form) = serde_json::from_str(&text)
                {
                    app.github_form = form;
                }
                Ok(Box::new(wrap(app)) as Box<dyn eframe::App>)
            }),
        )
        .await?;
    // the radio's background watchdog (Elton, 17/12): once a second, frame or
    // no frame, so the next song opens at the loop end with the browser
    // window in the background too
    if let Some(w) = window() {
        let tick_runner = runner.clone();
        let tick = Closure::wrap(Box::new(move || {
            if let Some(mut app) = tick_runner.app_mut::<A>() {
                app.background_tick();
            }
        }) as Box<dyn FnMut()>);
        let _ = w.set_interval_with_callback_and_timeout_and_arguments_0(
            tick.as_ref().unchecked_ref(),
            1_000,
        );
        tick.forget();
    }
    RUNNER.with_borrow_mut(|r| *r = Some(runner));
    Ok(())
}

// ---- the app's side --------------------------------------------------------------------------

impl crate::app::App {
    /// The web's part of a frame: what the pickers gave and what was dropped onto the page, the
    /// title and the unload question.
    pub fn web_frame(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.web_debug_panic) {
            panic!("?debug-panic: a deliberate panic");
        }
        if !LOADED.get() {
            // the loading screen covers the page until every part of the first complete
            // frame is rasterized (the first frame draws none, `App::track_resize`)
            let pending = crate::app::pending_parts(ctx);
            let done = crate::app::RASTERIZED.with(|n| n.get());
            if self.shown >= 2 && pending == 0 && done > 0 {
                loaded();
            } else {
                let all = done + pending;
                loading(
                    "Drawing the panel",
                    (all > 0).then(|| done as f64 / all as f64),
                );
            }
        }
        for p in take_picked() {
            self.web_picked(p);
        }
        // a browser reads a dropped file only asynchronously: it arrives as `Picked::Dropped`
        for f in ctx.input(|i| i.raw.dropped_files.clone()) {
            wasm_bindgen_futures::spawn_local(async move {
                let name = f
                    .path()
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                picked(match f.bytes_async().await {
                    Ok(b) => Picked::Dropped(name, b),
                    Err(e) => Picked::Error(format!("{name}: não consegui ler: {e}")),
                });
            });
        }
        set_title(&self.page_title_text());
        // an autosave restore whose mod downloaded async: once its
        // song is the document, its name/modified flag come back
        if let Some((path, name, modified, _, started)) = self.web_nav.pending_autosave.clone() {
            if self.doc.path.as_deref() == Some(path.as_path()) {
                self.web_nav.pending_autosave = None;
                self.doc.modified = modified;
                self.status = Some(format!("Restaurado do autosave: {name}"));
            } else if started && !download_shown() {
                // the mod download failed or was cancelled: open on
                // the built-in kit with the usual warning, and never
                // leave a stale pending behind (review 13/12)
                self.web_nav.pending_autosave = None;
                self.open_now(&path);
                if self.doc.path.as_deref() == Some(path.as_path()) {
                    self.doc.modified = modified;
                    self.status = Some(format!("Restaurado do autosave: {name}"));
                }
            }
        }
        self.web_nav_frame();
        self.web_radio_frame();
        self.autosave_restore_poll();
        self.autosave_tick(ctx);
        set_unsaved(self.doc.modified && !self.autosave_clock.ok);
        self.web_audio_frame();
        if let Some(link) = &mut self.link {
            let p = link.player();
            let unapplied = p.unapplied();
            let s = *p.snapshot();
            let text = format!(
                concat!(
                    "\"frames\":{},\"tick\":{},\"playing\":{},\"generation\":{},",
                    "\"unapplied\":{},\"modified\":{},\"kit\":{:?},\"status\":{:?},",
                    "\"errors\":{}"
                ),
                s.frames,
                s.tick,
                s.playing,
                s.generation,
                unapplied,
                self.doc.modified,
                format!("{:?}", self.doc.kit),
                self.status.clone().unwrap_or_default(),
                self.errors.len()
            );
            STATE.with_borrow_mut(|t| *t = text);
        }
    }

    /// The audio's part of a frame (task-329, docs/web.md section 4): a rebuilt audio context
    /// and worklet get the open song, its mod and its position and play state again
    /// ([`App::web_restore_audio`]); a song nobody hears any more (the output broke, the page
    /// was unloaded) shows stopped at once; the Media Session's play and stop drive the player; the
    /// screen wake lock and the Media Session's state follow what is heard; with `?debug-audio`
    /// the status line shows the context's state and the recovery's events.
    fn web_audio_frame(&mut self) {
        use orb_player::web::media::{self, MediaAction};
        let why = OUTPUT.with_borrow_mut(|o| o.as_mut().and_then(|o| o.poll_recovery()));
        if let Some(why) = why {
            self.web_restore_audio(why);
        }
        let (stopped, audible) = OUTPUT.with_borrow(|o| {
            o.as_ref()
                .map_or((false, false), |o| (o.take_stopped(), o.audible()))
        });
        // The boot's Studio settings box rode a transport whose port only connects at the
        // first gesture, which dropped it: once the audio runs (and again after every
        // rebuild), the box goes once more, so a LOAD before the first row edit finds its
        // Studio frame on the audio side.
        if audible && !self.studio_booted {
            self.studio_booted = true;
            self.studio_start();
        } else if !audible {
            self.studio_booted = false;
        }
        let action = media::take_action();
        let name = self.doc.name();
        if let Some(link) = &mut self.link {
            if stopped {
                // nothing is heard: the snapshot shows the song stopped now, not when the next
                // Play's new worklet takes the Stop (the iPhone round 1: the panel showed it
                // playing until a tap)
                link.forward(&mut self.panel);
                link.player().stop_offline();
                repaint();
            }
            match action {
                Some(MediaAction::Play) => link.send([orb_player::Command::Play]),
                // the handler closed the context, as an unload does: `stopped` stopped it
                Some(MediaAction::Stop) => {}
                None => {}
            }
            let playing = audible && link.player().snapshot().playing;
            orb_player::web::wake::set_playing(playing);
            media::set(&name, playing);
        }
        if self.web_debug_audio {
            let line = OUTPUT.with_borrow(|o| {
                o.as_ref().map(|o| {
                    let (state, rebuilding, events) = o.recovery_state();
                    format!(
                        "audio {}{} | wake {} | {}",
                        state.as_str(),
                        if rebuilding { ", rebuilding" } else { "" },
                        orb_player::web::wake::last(),
                        events.last().map_or("", String::as_str)
                    )
                })
            });
            self.status = line;
        }
    }

    /// Gives a rebuilt audio worklet the open song: the song as Save writes it (the panel's
    /// edits and the recorded tracks with it), with its kit, then the position and play state
    /// the old worklet had, and a Play or Stop it did not take ([`Port::reconnect`]). The
    /// document is not touched: the song stays as open as it was.
    ///
    /// [`Port::reconnect`]: crate::link::Port::reconnect
    fn web_restore_audio(&mut self, why: &str) {
        web_sys::console::log_1(&format!("OpenRB-338: audio restarted: {why}").into());
        // The new context and worklet are swapped in already (`poll_recovery`). The song is built
        // before the reconnect: a song that does not convert or load is not reconnected (the
        // player keeps its old transport, whose port is gone), and the output is marked broken,
        // so the song shows stopped at the next frame and the next tap rebuilds and tries again
        let song = self.song_for_save(false).and_then(|s| {
            orb_engine::load::convert(&s)
                .map_err(|e| format!("não consegui carregar a música: {e:?}"))
        });
        let transport = OUTPUT.with_borrow(|o| o.as_ref().map(|o| o.transport()));
        let (Some(link), Some(transport)) = (&mut self.link, transport) else {
            return;
        };
        let engine = match song.map(|s| link.rebuild_song(&s)) {
            Ok(Ok(e)) => e,
            failed => {
                OUTPUT.with_borrow(|o| {
                    if let Some(o) = o {
                        o.restore_failed();
                    }
                });
                return match failed {
                    Err(e) => self.fail(format!("O áudio não pôde reiniciar: {e}")),
                    _ => self.fail("Não há memória suficiente para abrir a música."),
                };
            }
        };
        let kit = link.kit();
        let Some(then) = link.player().reconnect(Box::new(transport), kit) else {
            return;
        };
        link.reload(engine, &mut self.panel);
        link.send(then);
        self.status = Some(format!("Audio restarted ({why})"));
    }

    /// Opens the song at `path` (picked, dropped or of the song collection); a song of the
    /// collection is downloaded first, and when its mod is not read yet (a mod of the picked
    /// mods folder or of the mod collection), the mod is read first (`web_load_then`).
    /// The unsaved-changes prompt comes first, as natively, so a cancel downloads nothing.
    pub fn web_open_song(&mut self, path: &Path) {
        if self.asks_to_save() {
            self.prompt = Some(crate::menu::Then::Open(path.to_path_buf()));
        } else {
            self.web_fetch_and_open(path);
        }
    }

    /// Opens the song at `path` without asking (the prompt was answered, or there are no
    /// unsaved changes): a song of the collection is downloaded first, then its mod when it is
    /// not read yet, each a frame later (`Picked::OpenNow`).
    pub fn web_fetch_and_open(&mut self, path: &Path) {
        if orb_cli::fs::is_lazy(path) {
            self.web_load_then(path.to_path_buf(), Picked::OpenNow(path.to_path_buf()));
            return;
        }
        // every kit the song names is read first: the GLOB mod and the
        // per-machine RKIT kits (808/909 may name different mods, and
        // opening with one still lazy failed with "not read from the
        // computer yet", Elton 13/12). One a frame later each: the
        // OpenNow re-checks until none is lazy.
        let lazy = crate::session::open_song(path).ok().and_then(|o| {
            let mut names = vec![o.engine.mod_name.clone()];
            if let Some(rkit) = &o.source.rkit {
                for kit in [&rkit.tr808, &rkit.tr909] {
                    if let rbs::KitRef::Mod { name } = kit {
                        names.push(name.clone());
                    }
                }
            }
            names
                .iter()
                .filter(|n| n.as_str() != orb_cli::mods::STANDARD)
                // kit com pack publicado não baixa o .rbm: abre já e
                // o pack busca sample a sample (Cache API primeiro)
                .filter(|n| !crate::drum_kit_mastering::has_pack(n))
                .find_map(|n| {
                    self.resolve_mod_file(n)
                        .ok()
                        .flatten()
                        .filter(|m| orb_cli::fs::is_lazy(m))
                })
        });
        match lazy {
            Some(m) => self.web_load_then(m, Picked::OpenNow(path.to_path_buf())),
            None => self.open_now(path),
        }
    }

    /// Reads the lazy file `path` into the memory file system, then acts on `then` (a frame
    /// later: the browser reads files asynchronously): a mod of the picked mods folder from the
    /// computer, a file of a collection from its server ([`fetch_into`], with the download
    /// dialog).
    pub fn web_load_then(&mut self, path: PathBuf, then: Picked) {
        let f = match LAZY.with_borrow(|l| l.get(&path).cloned()) {
            Some(Source::Picked(f)) => f,
            Some(Source::Remote(file)) => {
                fetch_into(path, file, then);
                return;
            }
            None => {
                self.fail(format!("{}: o arquivo escolhido sumiu", file_name(&path)));
                return;
            }
        };
        self.status = Some(format!("Reading {} ...", file_name(&path)));
        wasm_bindgen_futures::spawn_local(async move {
            let read = bytes_of_checked(&f).await.and_then(|b| {
                orb_cli::fs::write(&path, &b).map_err(|e| format!("{}: {e}", path.display()))
            });
            match read {
                Ok(()) => {
                    LAZY.with_borrow_mut(|l| l.remove(&path));
                    picked(then);
                }
                Err(e) => picked(Picked::Error(e)),
            }
        });
    }

    /// Acts on a picker's files.
    pub fn web_picked(&mut self, p: Picked) {
        // the "Reading NAME ..." of `web_load_then` is over
        if self
            .status
            .as_deref()
            .is_some_and(|s| s.starts_with("Reading "))
        {
            self.status = None;
        }
        match p {
            Picked::Song(path) => self.web_open_song(&path),
            Picked::OpenNow(path) => self.web_fetch_and_open(&path),
            Picked::Demo(path) => self.web_demo_of(&path),
            Picked::LinkMod(path) => self.web_link_mod(&path),
            Picked::Popstate(link, n) => self.web_popstate(link, n),
            Picked::Command(cmd) => self.command(cmd),
            Picked::DrumKit(machine, name) => {
                // mod inteiro explícito escolhido enquanto o lazy
                // baixava vence o pouso (não reaplica kit/pack)
                if self.whole_mod_explicit == Some(self.doc_serial) {
                    return;
                }
                self.apply_drum_kit(machine, &name);
                // escolher a outra máquina cancelava este download
                // (fetch único): agora a que esperava busca em seguida
                let other = 1 - machine;
                let other_name = self.doc.kit_names[other].clone();
                if self.doc.kit_names[machine] == name
                    && matches!(self.doc.kits[machine], orb_cli::mods::Kit::Mod(_))
                    && other_name != orb_cli::mods::STANDARD
                    && self.doc.kits[other] == orb_cli::mods::Kit::Standard
                    && (other_name == name
                        || crate::web::collection_mod_path(&other_name)
                            .is_some_and(|p| orb_cli::fs::is_lazy(&p)))
                {
                    self.apply_drum_kit(other, &other_name);
                }
            }
            Picked::Status(s) => self.status = Some(s),
            Picked::Collection(r) => self.web_collection_read(r),
            Picked::Mod(path) => match crate::browser::ModStatus::of(&path) {
                crate::browser::ModStatus::Ready => self.use_picked_mod(path),
                crate::browser::ModStatus::NeedsRecrypt => self.fail(format!(
                    "{}: mod não recifrado. Rode `orb mod recrypt --rb20ful RB20FUL.DAT FILE -o \
                     OUT.rbm` uma vez e escolha OUT.rbm.",
                    file_name(&path)
                )),
                crate::browser::ModStatus::Invalid(e) => {
                    self.fail(format!("{}: {e}", file_name(&path)))
                }
            },
            Picked::Sample(path) => self.web_sample_loaded(&path),
            Picked::DecodedWave(lane, name, wave) => {
                self.studio_wave_done(lane, wave);
                self.status = Some(format!("Lane {} loaded: {name}", lane + 1));
            }
            Picked::ModsFolder(dir, n) => {
                self.use_mods_folder(&dir);
                self.status = Some(format!(
                    "Mods folder {}: {n} mod file{} (for this session)",
                    file_name(&dir),
                    if n == 1 { "" } else { "s" }
                ));
            }
            Picked::Dropped(name, bytes) => self.web_dropped(&name, &bytes),
            Picked::SaveTo(SaveFor::Song, t) => self.web_save_to(t),
            Picked::SaveTo(SaveFor::Export, t) => self.web_export_to(t),
            Picked::SaveTo(SaveFor::StandardRbs, t) => self.web_export_standard_rbs_to(t),
            Picked::SaveCancelled(what) => self.web_save_cancelled(what),
            Picked::Written(what, name, how, r) => self.web_written(what, &name, how, r),
            Picked::Error(e) => self.fail(e),
        }
    }

    /// A sample the user picked for the 3-M4T1C's LOAD: its bytes decode into the lane that
    /// asked ([`App::sampler_pick_lane`]), as the native dialog's decode worker does.
    fn web_sample_loaded(&mut self, path: &Path) {
        let Some(lane) = self.sampler_pick_lane.take() else {
            return;
        };
        let bytes = match orb_cli::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.fail(format!("{}: {e}", file_name(path)));
                return;
            }
        };
        let name = file_name(path);
        let format = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        self.sampler_import = Some((
            lane,
            name.clone(),
            format,
            std::sync::Arc::new(bytes.clone()),
        ));
        match orb_engine::studio::audio_file::Wave::decode(&bytes) {
            Ok(wave) => {
                self.studio_wave_done(lane, wave);
                self.status = Some(format!("Lane {} loaded: {}", lane + 1, name));
            }
            // not a file the hand decoder knows (wav, aiff, aifc, mp3, flac, ogg): the
            // browser decodes it (m4a, aac, opus, webm...), off this thread, back through
            // the queue
            Err(e) => {
                let bytes = bytes.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let what = format!("{}: {e}; o decodificador do navegador", name);
                    match browser_decode(&bytes).await {
                        Ok(wave) => picked(Picked::DecodedWave(lane, name, wave)),
                        Err(e2) => picked(Picked::Error(format!("{what}: {e2}"))),
                    }
                });
            }
        }
    }

    /// A file dropped onto the page: a song opens; a mod joins the Mods folder (the picked one,
    /// else `/Mods/Dropped`), which is then read again; an audio file decodes into the 3-M4T1C
    /// row's selected lane.
    pub fn web_dropped(&mut self, name: &str, bytes: &[u8]) {
        let ext = Path::new(name)
            .extension()
            .map(|x| x.to_string_lossy().to_ascii_lowercase());
        match ext.as_deref() {
            Some("rbs" | "rbse") => {
                let path = Path::new(SONGS_DIR).join(safe_name(name));
                // validated before it lands, as a picked song is
                // (`read_picked`): bad bytes never overwrite a good file
                match crate::session::open_bytes(bytes, &path.display().to_string()) {
                    Ok(_) => match orb_cli::fs::write(&path, bytes) {
                        Ok(()) => self.web_open_song(&path),
                        Err(e) => self.fail(format!("{name}: {e}")),
                    },
                    Err(e) => self.fail(e),
                }
            }
            Some("wav" | "aiff" | "aif" | "aifc" | "mp3" | "flac" | "ogg" | "oga") => {
                let Some(lane) = self.panel.sampler_inst.checked_sub(1) else {
                    self.fail("Selecione uma lane de instrumento antes de soltar um sample");
                    return;
                };
                self.sampler_import = Some((
                    lane,
                    name.to_string(),
                    ext.as_deref().unwrap_or_default().to_string(),
                    std::sync::Arc::new(bytes.to_vec()),
                ));
                match orb_engine::studio::audio_file::Wave::decode(bytes) {
                    Ok(wave) => {
                        self.studio_wave_done(lane, wave);
                        self.status = Some(format!("Lane {} loaded: {name}", lane + 1));
                    }
                    Err(_) => {
                        let bytes = bytes.to_vec();
                        let name = name.to_string();
                        wasm_bindgen_futures::spawn_local(async move {
                            match browser_decode(&bytes).await {
                                Ok(wave) => picked(Picked::DecodedWave(lane, name, wave)),
                                Err(e) => picked(Picked::Error(e)),
                            }
                        });
                    }
                }
            }
            Some("m4a" | "aac" | "opus" | "webm" | "mp4" | "wma") => {
                let Some(lane) = self.panel.sampler_inst.checked_sub(1) else {
                    self.fail("Selecione uma lane de instrumento antes de soltar um sample");
                    return;
                };
                self.sampler_import = Some((
                    lane,
                    name.to_string(),
                    ext.as_deref().unwrap_or_default().to_string(),
                    std::sync::Arc::new(bytes.to_vec()),
                ));
                let bytes = bytes.to_vec();
                let name = name.to_string();
                wasm_bindgen_futures::spawn_local(async move {
                    match browser_decode(&bytes).await {
                        Ok(wave) => picked(Picked::DecodedWave(lane, name, wave)),
                        Err(e) => picked(Picked::Error(e)),
                    }
                });
            }
            Some("rbm") => {
                let dir = self
                    .settings
                    .mods_dir
                    .clone()
                    .filter(|d| d.starts_with(MODS_DIR) && orb_cli::fs::is_dir(d))
                    .unwrap_or_else(|| Path::new(MODS_DIR).join("Dropped"));
                if let Err(e) = orb_cli::fs::write(&dir.join(safe_name(name)), bytes) {
                    self.fail(format!("{name}: {e}"));
                    return;
                }
                if self.settings.mods_dir.as_deref() != Some(dir.as_path()) {
                    self.settings.set_mods_dir(Some(dir.clone()));
                    if let Err(e) = self.settings.save() {
                        self.fail(e);
                    }
                }
                self.refresh_mods();
                self.status = Some(format!(
                    "{name} added to the Mods folder {} (for this session)",
                    file_name(&dir)
                ));
            }
            _ => self.fail(format!(
                "{name}: só músicas (.rbs) e mods (.rbm) podem ser soltos aqui"
            )),
        }
    }
}

// ---- the collections (task-174) --------------------------------------------------------------

/// The mod collection's folder in memory: the Mods folder of a page load.
pub const COLLECTION_MODS: &str = crate::collection::MODS_FOLDER;

/// The collection's recrypted file for the mod `name`, as its lazy
/// memory path: a kit choice resolves through this, never to a
/// non-recrypted variant of the same INFO name (Elton, 15/12).
pub fn collection_mod_path(name: &str) -> Option<PathBuf> {
    INDEX.with_borrow(|i| {
        i.as_ref()
            .and_then(|index| index.find_mod(name))
            .map(|m| m.file.mem_path())
    })
}
/// The song collection's folder in memory: where File > Open from Collection... starts.
pub const COLLECTION_SONGS: &str = crate::collection::SONGS_FOLDER;
/// The index of the collections, next to the page (`scripts/build-web.sh --index`).
const INDEX_URL: &str = "index.json";
/// The page's download cache (the Cache API), keyed by a file's SHA-256.
const CACHE_NAME: &str = "orb-collection";

/// Where the collection index is.
#[derive(Clone, Debug)]
enum CollectionState {
    Loading,
    /// Read: the numbers of songs and mods entered.
    Ready(usize, usize),
    Failed(String),
}

/// A download of a collection file: what the download dialog shows.
#[derive(Clone, Debug)]
struct Download {
    /// Its number: a result of a download that was cancelled or replaced is dropped.
    serial: u64,
    name: String,
    done: u64,
    total: u64,
    /// Why it failed: the dialog shows it until it is closed.
    error: Option<String>,
    abort: Option<web_sys::AbortController>,
}

thread_local! {
    static COLLECTION: RefCell<CollectionState> = const { RefCell::new(CollectionState::Loading) };
    static DOWNLOAD: RefCell<Option<Download>> = const { RefCell::new(None) };
    /// The collection index, kept for the random song and the links (task-326).
    static INDEX: RefCell<Option<crate::collection::Index>> = const { RefCell::new(None) };
    static SERIAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// For the checks ([`state`]): files taken from the cache, files downloaded, downloads
    /// cancelled.
    static COUNTS: std::cell::Cell<(u32, u32, u32)> = const { std::cell::Cell::new((0, 0, 0)) };
}

/// The collections' part of [`state`].
fn collection_state() -> String {
    let c = COLLECTION.with_borrow(|c| match c {
        CollectionState::Loading => "\"loading\"".to_string(),
        CollectionState::Ready(s, m) => format!("{{\"songs\":{s},\"mods\":{m}}}"),
        CollectionState::Failed(e) => format!("{{\"error\":{e:?}}}"),
    });
    let d = DOWNLOAD.with_borrow(|d| match d {
        None => "null".to_string(),
        Some(d) => format!(
            "{{\"name\":{:?},\"done\":{},\"total\":{},\"error\":{}}}",
            d.name,
            d.done,
            d.total,
            d.error
                .as_ref()
                .map_or_else(|| "null".into(), |e| format!("{e:?}"))
        ),
    });
    let (hits, fetched, cancelled) = COUNTS.get();
    format!(
        concat!(
            "\"collection\":{},\"download\":{},\"cacheHits\":{},\"downloaded\":{},",
            "\"cancelled\":{}"
        ),
        c, d, hits, fetched, cancelled
    )
}

fn repaint() {
    CTX.with_borrow(|c| {
        if let Some(c) = c {
            c.request_repaint();
        }
    });
}

/// Fetches the collection index next to the page and enters its files into the memory file
/// system as lazy files (each song, each mod with its INFO name), whose bytes are downloaded
/// when used; the result arrives as [`Picked::Collection`].
fn load_index() {
    COLLECTION.with_borrow_mut(|c| *c = CollectionState::Loading);
    wasm_bindgen_futures::spawn_local(async {
        let r = async {
            let w = window().ok_or("no window")?;
            let init = web_sys::RequestInit::new();
            // the index changes with a deploy: asked again, the server answers 304 when it
            // did not
            init.set_cache(web_sys::RequestCache::NoCache);
            // retried like the file download: one transient "network
            // error" must not leave the page without the collection
            let mut text = String::new();
            let mut last = String::new();
            for attempt in 0..3 {
                if attempt > 0 {
                    sleep_ms(400 * attempt).await;
                }
                let resp = match wasm_bindgen_futures::JsFuture::from(
                    w.fetch_with_str_and_init(INDEX_URL, &init),
                )
                .await
                {
                    Ok(r) => r,
                    Err(e) => {
                        last = format!("não consegui baixar {INDEX_URL}: {}", js_text(e));
                        continue;
                    }
                };
                let resp: web_sys::Response = resp.dyn_into().map_err(|_| "não é uma resposta")?;
                if !resp.ok() {
                    let status = resp.status();
                    if status == 429 || status >= 500 {
                        last = format!("{INDEX_URL}: HTTP {status}");
                        continue;
                    }
                    return Err(format!("{INDEX_URL}: HTTP {status}"));
                }
                match resp.text() {
                    Ok(p) => match wasm_bindgen_futures::JsFuture::from(p).await {
                        Ok(t) => {
                            text = t.as_string().unwrap_or_default();
                            last.clear();
                            break;
                        }
                        Err(e) => last = js_text(e),
                    },
                    Err(e) => last = js_text(e),
                }
            }
            if !last.is_empty() {
                return Err(last);
            }
            let index =
                crate::collection::Index::parse(&text).map_err(|e| format!("{INDEX_URL}: {e}"))?;
            let n = enter_index(&index);
            INDEX.with_borrow_mut(|i| *i = Some(index));
            Ok::<_, String>(n)
        }
        .await;
        COLLECTION.with_borrow_mut(|c| {
            *c = match &r {
                Ok((s, m)) => CollectionState::Ready(*s, *m),
                Err(e) => CollectionState::Failed(e.clone()),
            }
        });
        if let Err(e) = &r {
            web_sys::console::warn_1(&format!("OpenRB-338: the collections: {e}").into());
        }
        picked(Picked::Collection(r));
    });
}

/// Enters the files of `index` (those it has a hash of) as lazy files; the numbers of songs
/// and mods entered.
fn enter_index(index: &crate::collection::Index) -> (usize, usize) {
    let mut n = (0, 0);
    LAZY.with_borrow_mut(|l| {
        for s in &index.songs {
            if let (Some(size), Some(_)) = (s.file.size, s.file.sha256) {
                let p = s.file.mem_path();
                orb_cli::fs::insert_lazy(&p, size, None);
                l.insert(p, Source::Remote(s.file.clone()));
                n.0 += 1;
            }
        }
        for m in &index.mods {
            if let (Some(size), Some(_)) = (m.file.size, m.file.sha256) {
                let p = m.file.mem_path();
                // the INFO name is what the Mods menu and the lookup need; the rest of the INFO
                // is read with the mod
                let info = m.name.clone().map(|name| rbm::Info {
                    text: String::new(),
                    ftp: String::new(),
                    web: String::new(),
                    name,
                    version: None,
                });
                orb_cli::fs::insert_lazy(&p, size, info);
                l.insert(p, Source::Remote(m.file.clone()));
                n.1 += 1;
            }
        }
    });
    n
}

/// The browser's download cache, if it has one (the Cache API: secure contexts only).
async fn open_cache() -> Option<JsValue> {
    let caches = js_sys::Reflect::get(&window()?.into(), &"caches".into()).ok()?;
    if caches.is_undefined() || caches.is_null() {
        return None;
    }
    call_await(&caches, "open", &js_sys::Array::of1(&CACHE_NAME.into()))
        .await
        .ok()
}

/// The download of `serial` is still the one shown.
fn current(serial: u64) -> bool {
    DOWNLOAD.with_borrow(|d| d.as_ref().is_some_and(|d| d.serial == serial))
}

fn progress(serial: u64, done: u64) {
    DOWNLOAD.with_borrow_mut(|d| {
        if let Some(d) = d.as_mut().filter(|d| d.serial == serial) {
            d.done = done;
        }
    });
    repaint();
}

/// The bytes of the collection file `file`: from the cache when it holds them (checked again),
/// else downloaded from the file's raw URL, checked against the index and put into the cache.
/// The download's progress goes to the dialog; an error says what went wrong.
async fn fetch_file(file: &crate::collection::File, serial: u64) -> Result<Vec<u8>, String> {
    let name = file.name().to_string();
    let key = file
        .key()
        .map(|k| format!("orb-cache/sha256/{k}"))
        .ok_or_else(|| format!("{name}: the collection index has no hash of it"))?;
    let cache = open_cache().await;
    if let Some(c) = &cache
        && let Ok(r) = call_await(c, "match", &js_sys::Array::of1(&key.clone().into())).await
        && let Ok(r) = r.dyn_into::<web_sys::Response>()
        && let Ok(p) = r.array_buffer()
        && let Ok(buf) = wasm_bindgen_futures::JsFuture::from(p).await
    {
        let bytes = js_sys::Uint8Array::new(&buf).to_vec();
        if file.check(&bytes).is_ok() {
            COUNTS.set({
                let (h, f, c) = COUNTS.get();
                (h + 1, f, c)
            });
            // a hit is a use (the least recently used are evicted first)
            let evicted = lru(|l| l.admit(&key, bytes.len() as u64, crate::collection::CACHE_CAP));
            evict(c, evicted.unwrap_or_default()).await;
            return Ok(bytes);
        }
        lru(|l| l.forget(&key));
        let _ = call_await(c, "delete", &js_sys::Array::of1(&key.clone().into())).await;
    }
    let url = file
        .url()
        .ok_or_else(|| format!("{name}: o índice da coleção não tem commit para baixar"))?;
    let w = window().ok_or("no window")?;
    let failed = |e: JsValue| {
        let offline = !w.navigator().on_line();
        format!(
            "{name}: o download falhou{}: {}",
            if offline {
                " (o navegador está offline)"
            } else {
                " (sem conexão com o servidor?)"
            },
            js_text(e)
        )
    };
    // A transient failure is retried twice with a short pause: the
    // INFERNALIZER.rbm download (5.4 MB, 15/12) died once with "network
    // error" while its URL, CORS and hash were all fine, and one attempt
    // turned that blip into a lost mod. A 4xx and a cancel are not retried.
    // jsDelivr CDN first, raw GitHub as fallback (Elton, 15/12 16:11):
    // two attempts on each, the error only after all of them
    let urls = crate::collection::download_urls(&url);
    let mut last = String::new();
    let mut bytes = Vec::new();
    let mut downloaded = false;
    for attempt in 0..4 {
        let url = &urls[(attempt / 2).min(urls.len() - 1)];
        if attempt > 0 {
            if !current(serial) {
                return Err(format!("{name}: cancelled"));
            }
            progress(serial, 0);
            sleep_ms(400 * attempt as i32).await;
        }
        let ctrl = web_sys::AbortController::new().map_err(js_text)?;
        DOWNLOAD.with_borrow_mut(|d| {
            if let Some(d) = d.as_mut().filter(|d| d.serial == serial) {
                d.abort = Some(ctrl.clone());
            }
        });
        let init = web_sys::RequestInit::new();
        init.set_signal(Some(&ctrl.signal()));
        let resp = match wasm_bindgen_futures::JsFuture::from(w.fetch_with_str_and_init(url, &init))
            .await
        {
            Ok(r) => r,
            Err(e) => {
                if !current(serial) {
                    return Err(format!("{name}: cancelled"));
                }
                last = failed(e);
                continue;
            }
        };
        let resp: web_sys::Response = match resp.dyn_into() {
            Ok(r) => r,
            Err(_) => return Err("não é uma resposta".into()),
        };
        if !resp.ok() {
            let status = resp.status();
            if status == 429 || status >= 500 {
                last = format!(
                    "{name}: o servidor respondeu HTTP {status} {}",
                    resp.status_text()
                );
                continue;
            }
            // a 4xx on the CDN still tries the raw fallback; the error
            // (with the reload hint on 404) shows only after every attempt
            last = match status {
                404 => format!(
                    "{name}: o servidor não tem esse arquivo (HTTP 404). A coleção pode ter \
                     mudado desde que esta página foi gerada: recarregue a página."
                ),
                s => format!(
                    "{name}: o servidor respondeu HTTP {s} {}",
                    resp.status_text()
                ),
            };
            if urls.len() == 1 {
                return Err(last);
            }
            continue;
        }
        bytes = Vec::with_capacity(file.size.unwrap_or(0) as usize);
        let mut cut = None;
        match resp.body() {
            Some(body) => {
                let reader: web_sys::ReadableStreamDefaultReader =
                    body.get_reader().unchecked_into();
                loop {
                    let chunk = match wasm_bindgen_futures::JsFuture::from(reader.read()).await {
                        Ok(c) => c,
                        Err(e) => {
                            cut = Some(failed(e));
                            break;
                        }
                    };
                    let done = js_sys::Reflect::get(&chunk, &"done".into())
                        .ok()
                        .is_some_and(|d| d.is_truthy());
                    if done {
                        break;
                    }
                    if let Ok(v) = js_sys::Reflect::get(&chunk, &"value".into()) {
                        bytes.extend(js_sys::Uint8Array::new(&v).to_vec());
                    }
                    if !current(serial) {
                        return Err(format!("{name}: cancelled"));
                    }
                    progress(serial, bytes.len() as u64);
                }
            }
            None => match resp.array_buffer() {
                Ok(p) => match wasm_bindgen_futures::JsFuture::from(p).await {
                    Ok(buf) => bytes = js_sys::Uint8Array::new(&buf).to_vec(),
                    Err(e) => cut = Some(failed(e)),
                },
                Err(e) => cut = Some(js_text(e)),
            },
        }
        if let Some(e) = cut {
            if !current(serial) {
                return Err(format!("{name}: cancelled"));
            }
            last = e;
            continue;
        }
        // a body cut short without an error fails the check: retried too
        match file.check(&bytes) {
            Ok(()) => {
                downloaded = true;
                break;
            }
            Err(e) => last = e,
        }
    }
    if !downloaded {
        return Err(last);
    }
    COUNTS.set({
        let (h, f, c) = COUNTS.get();
        (h, f + 1, c)
    });
    // stored within the cap, the least recently used evicted first; a file larger than the cap
    // is not stored. A failed write (the quota) is like any cache failure: the file opens from
    // memory, with no error shown
    if let Some(c) = &cache
        && let Some(evicted) =
            lru(|l| l.admit(&key, bytes.len() as u64, crate::collection::CACHE_CAP))
    {
        evict(c, evicted).await;
        let Ok(r) = web_sys::Response::new_with_opt_u8_array(Some(&mut bytes.clone())) else {
            lru(|l| l.forget(&key));
            return Ok(bytes);
        };
        let args = js_sys::Array::of2(&key.clone().into(), &r);
        if let Err(e) = call_await(c, "put", &args).await {
            web_sys::console::warn_1(&e);
            lru(|l| l.forget(&key));
        }
    }
    Ok(bytes)
}

/// The `localStorage` key of the download cache's record ([`crate::collection::CacheLru`]).
const LRU_KEY: &str = "/OpenRB-338/cache-lru.json";

/// Runs `f` on the download cache's record, read from and written back to `localStorage` (no
/// await between, so two downloads never interleave on it).
fn lru<T>(f: impl FnOnce(&mut crate::collection::CacheLru) -> T) -> T {
    let mut l = crate::collection::CacheLru::parse(&storage_get(LRU_KEY).unwrap_or_default());
    let r = f(&mut l);
    if let Err(e) = storage_set(LRU_KEY, &l.to_text()) {
        web_sys::console::warn_1(&format!("OpenRB-338: the cache record: {e}").into());
    }
    r
}

/// Deletes the `keys` from the cache `c`.
async fn evict(c: &JsValue, keys: Vec<String>) {
    for k in keys {
        let _ = call_await(c, "delete", &js_sys::Array::of1(&k.into())).await;
    }
}

/// Downloads the collection file `file` into the memory file system at `path`, with the
/// download dialog ([`App::web_download_ui`]), then acts on `then`. A download that runs is
/// replaced. A failure stays in the dialog until it is closed; nothing else changes (the song
/// that plays plays on).
fn fetch_into(path: PathBuf, file: crate::collection::File, then: Picked) {
    cancel_download(false);
    let serial = SERIAL.get() + 1;
    SERIAL.set(serial);
    DOWNLOAD.with_borrow_mut(|d| {
        *d = Some(Download {
            serial,
            name: file.name().to_string(),
            done: 0,
            total: file.size.unwrap_or(0),
            error: None,
            abort: None,
        })
    });
    repaint();
    wasm_bindgen_futures::spawn_local(async move {
        let r = fetch_file(&file, serial).await;
        if !current(serial) {
            // cancelled or replaced: the result is dropped
            return;
        }
        match r.and_then(|b| {
            orb_cli::fs::write(&path, &b).map_err(|e| format!("{}: {e}", path.display()))
        }) {
            Ok(()) => {
                LAZY.with_borrow_mut(|l| l.remove(&path));
                DOWNLOAD.with_borrow_mut(|d| *d = None);
                picked(then);
            }
            Err(e) => {
                DOWNLOAD.with_borrow_mut(|d| {
                    if let Some(d) = d.as_mut() {
                        d.error = Some(e);
                        d.abort = None;
                    }
                });
                repaint();
            }
        }
    });
}

/// Stops the download that runs, if any, and closes its dialog; `by_user`: the status line
/// says so.
fn cancel_download(by_user: bool) {
    let Some(d) = DOWNLOAD.with_borrow_mut(|d| d.take()) else {
        return;
    };
    if let Some(a) = &d.abort {
        a.abort();
    }
    if by_user && d.error.is_none() {
        COUNTS.set({
            let (h, f, c) = COUNTS.get();
            (h, f, c + 1)
        });
        picked(Picked::Status(format!(
            "The download of {} was cancelled",
            d.name
        )));
    }
}

/// Whether the download dialog is shown (the panel takes no input meanwhile).
pub fn download_shown() -> bool {
    DOWNLOAD.with_borrow(|d| d.is_some())
}

impl crate::app::App {
    /// The collection index was read (or not): the Mods menu lists the mod collection when it
    /// is the Mods folder.
    fn web_collection_read(&mut self, r: Result<(usize, usize), String>) {
        if r.is_ok() {
            // the selector offers only the styles with a playable song
            // (task-340 fix); a style picked while the collection was loading
            // that has none falls back to All, so the radio never sits on a
            // style with no song to open
            let available = INDEX.with_borrow(|i| i.as_ref().map(|index| index.radio_styles()));
            if let Some(available) = available {
                self.web_radio.available_styles = available;
                if !self
                    .web_radio
                    .available_styles
                    .contains(&self.web_radio.style)
                {
                    let name = self.web_radio.style.name();
                    self.web_radio.style = crate::collection::Style::All;
                    self.fail(format!(
                        "Nenhuma música {name} na coleção: o estilo do Modo Rádio \
                         voltou para todos os estilos"
                    ));
                }
            }
        }
        if r.is_ok() && self.settings.mods_dir.as_deref() == Some(Path::new(COLLECTION_MODS)) {
            // the 808/909 kit bars list the collection's recrypted
            // mods (only those load when chosen, Elton 15/12)
            INDEX.with_borrow(|i| {
                if let Some(index) = i {
                    crate::drum_kits::publish_index(index);
                }
            });
            self.refresh_mods();
        }
        // the autosave restore waits for the index: its mod downloads
        // first through the normal open path; without the collection
        // it still opens, on the built-in kit with the usual warning
        if self.web_nav.initial.is_none() {
            self.autosave_open_pending();
        }
        // the page's link (`?song=`, `?mod=`) opens now that the index is here
        let radio = std::mem::take(&mut self.web_nav.initial_radio);
        if let Some(link) = self.web_nav.initial.take() {
            self.web_nav.from = Some(HIST_N.get());
            // (the start's own document is not the link's: the address stays until it opens)
            self.web_nav.seen = self.doc_serial;
            match r {
                Ok(_) => {
                    self.web_open_link(link);
                    if radio {
                        self.web_radio_from_link(false);
                    }
                }
                Err(e) => self.fail(format!(
                    "O link não pôde ser aberto, a coleção não está disponível: {e}"
                )),
            }
        } else if radio {
            match r {
                Ok(_) => self.web_radio_from_link(true),
                Err(e) => self.fail(format!(
                    "Modo Rádio não pôde começar, a coleção não está disponível: {e}"
                )),
            }
        }
    }

    /// Opens what a link names, through the normal open path (the unsaved-changes prompt first
    /// for a song): a song of the collection (with `mod`, that mod of the collection once the
    /// song is open), or, with no song, the demo song of a mod of the collection (the mod is
    /// downloaded first). A path the index does not list, a file it could not read, or a mod
    /// with no demo song shows a message and changes nothing else.
    pub fn web_open_link(&mut self, link: crate::collection::Link) {
        type Found = Result<(Option<PathBuf>, Option<PathBuf>), String>;
        let found: Found = INDEX.with_borrow(|i| {
            let Some(i) = i else {
                return Err("O índice da coleção não está disponível".to_string());
            };
            let song = match &link.song {
                None => None,
                Some(p) => match i.song(p) {
                    None => {
                        return Err(format!(
                            "O link nomeia uma música que não está na coleção: {p}"
                        ));
                    }
                    Some(s) => match &s.error {
                        Some(e) => {
                            return Err(format!(
                                "{}: a música não pode ser aberta: {e}",
                                s.file.name()
                            ));
                        }
                        None => Some(s.file.mem_path()),
                    },
                },
            };
            let md = match &link.mod_ {
                None => None,
                Some(p) => match i.mod_at(p) {
                    None => {
                        return Err(format!("O link nomeia um mod que não está na coleção: {p}"));
                    }
                    Some(m) => match &m.error {
                        Some(e) => {
                            return Err(format!("{}: o mod não pode ser lido: {e}", m.file.name()));
                        }
                        None => Some(m.file.mem_path()),
                    },
                },
            };
            Ok((song, md))
        });
        match found {
            Err(e) => self.fail(e),
            Ok((Some(song), md)) => {
                self.web_nav.pending_mod = md.map(|m| (song.clone(), m));
                self.web_open_song(&song);
            }
            Ok((None, Some(path))) => {
                if orb_cli::fs::is_lazy(&path) {
                    self.web_load_then(path.clone(), Picked::Demo(path));
                } else {
                    self.web_demo_of(&path);
                }
            }
            Ok((None, None)) => {}
        }
    }

    /// The mod of a link's song (`?song=&mod=`) is read: it becomes the song's mod, and the
    /// song stays unmodified (the link, not an edit, chose it).
    pub fn web_link_mod(&mut self, path: &Path) {
        use orb_cli::mods::Kit;
        self.use_kit(Kit::Mod(path.to_path_buf()));
        if self.doc.kit == Kit::Mod(path.to_path_buf()) {
            self.doc.modified = false;
        }
    }

    /// The link of the open document (`None` for a local file, New, a drop): a collection song,
    /// with `mod` when its mod is a collection mod other than the one the song resolves to by
    /// itself (the first of the index's `mod_variants`; a mod of the computer, or the built-in
    /// kit where the song resolves to a mod, cannot be named by a link); or a collection mod's
    /// demo song.
    fn web_doc_link(&self) -> Option<crate::collection::Link> {
        use crate::collection::Link;
        if let Some(m) = &self.web_nav.demo {
            return Some(Link {
                song: None,
                mod_: Some(Link::mod_of_mem_path(m)?),
            });
        }
        let song = Link::song_of_mem_path(self.doc.path.as_deref()?)?;
        let mod_ = match &self.doc.kit {
            orb_cli::mods::Kit::Mod(p) => Link::mod_of_mem_path(p).filter(|m| {
                INDEX.with_borrow(|i| {
                    let default = i
                        .as_ref()
                        .and_then(|i| i.song(&song).and_then(|s| i.default_mod(s)));
                    default.map(|d| d.file.path.as_str()) != Some(m.as_str())
                })
            }),
            orb_cli::mods::Kit::Standard => None,
        };
        Some(Link {
            song: Some(song),
            mod_,
        })
    }

    /// Opens the demo song of the mod file `path` (read): the unsaved-changes prompt first,
    /// as Mods > Demo Song does.
    pub fn web_demo_of(&mut self, path: &Path) {
        if !crate::session::mod_has_demo(path) {
            self.fail(format!(
                "{}: este mod não tem música de demonstração",
                file_name(path)
            ));
        } else if self.asks_to_save() {
            self.prompt = Some(crate::menu::Then::Demo(path.to_path_buf()));
        } else {
            self.open_demo_now(path);
        }
    }

    /// File > Open Random from Collection (task-326): a song chosen uniformly among those
    /// the index says can open (no read error, a mod that resolves: the built-in kit, one of
    /// the collection, or, with a mods folder of the computer in use, one that folder has),
    /// not the open song, opened as the browser's choice is.
    pub fn web_open_random(&mut self) -> bool {
        match self.web_random_pick() {
            Some(p) => {
                self.web_fetch_and_open(&p);
                true
            }
            None => false,
        }
    }

    /// The memory path of the random song ([`web_open_random`]); none, with the reason in the
    /// status line or the error banner, when the index is not ready or no song can open.
    fn web_random_pick(&mut self) -> Option<PathBuf> {
        match COLLECTION.with_borrow(|c| c.clone()) {
            CollectionState::Ready(..) => {}
            CollectionState::Loading => {
                self.status =
                    Some("The collection index is still loading; try again in a moment".into());
                return None;
            }
            CollectionState::Failed(e) => {
                self.fail(format!("A coleção não está disponível: {e}"));
                load_index();
                return None;
            }
        }
        let current = self
            .doc
            .path
            .as_deref()
            .and_then(crate::collection::Link::song_of_mem_path);
        let local = !crate::collection::is_mods_folder(self.settings.mods_dir.as_deref());
        let mut memo = std::collections::HashMap::<String, bool>::new();
        let mut lookup = |name: &str| {
            *memo
                .entry(name.to_string())
                .or_insert_with(|| self.resolve_mod_file(name).is_ok_and(|m| m.is_some()))
        };
        let r = js_sys::Math::random();
        let path = INDEX.with_borrow(|i| {
            let local: Option<&mut dyn FnMut(&str) -> bool> =
                if local { Some(&mut lookup) } else { None };
            i.as_ref()?
                .random_song(local, current.as_deref(), self.web_radio.style, r)
                .map(|s| s.file.mem_path())
        });
        if path.is_none() {
            // the style names the failure (task-340 fix): with the selector
            // offering only playable styles, a pick fails only when no song of
            // the style can open (its mod does not resolve)
            let style = self.web_radio.style;
            self.fail(match style {
                crate::collection::Style::All => "Nenhuma música da coleção pode ser aberta".into(),
                s => format!("Nenhuma música {} da coleção pode ser aberta", s.name()),
            });
        }
        path
    }

    /// Options > Radio Mode: turning it on opens a random song as File > Open Random from
    /// Collection does (changes ignored, no save prompt; Elton, 15/12) and
    /// plays it; turning it off only stops the picking.
    pub fn web_toggle_radio(&mut self) {
        let r = &mut self.web_radio;
        if r.on {
            // turning off keeps the style: the filter is the user's choice, not the mode's
            let style = r.style;
            let available_styles = std::mem::take(&mut r.available_styles);
            *r = Radio {
                seen: self.doc_serial,
                style,
                available_styles,
                ..Radio::default()
            };
            return;
        }
        if self.web_open_random() {
            let now = js_sys::Date::now();
            let r = &mut self.web_radio;
            r.on = true;
            r.seen = self.doc_serial;
            r.play_due = true;
            r.picked = Some((self.doc_serial, now));
            r.arming = self.prompt.is_some().then_some(self.doc_serial);
        }
    }

    /// A link with `radio=true` (task-338): radio mode is on with the link's song (already being
    /// opened), or with a random pick when `random` (the link names no song). The audio waits
    /// for a tap, so the status line says so.
    fn web_radio_from_link(&mut self, random: bool) {
        if random {
            self.web_toggle_radio();
        } else {
            let r = &mut self.web_radio;
            r.on = true;
            r.seen = self.doc_serial;
            r.play_due = true;
            r.picked = Some((self.doc_serial, js_sys::Date::now()));
        }
        self.web_radio.hint = self.web_radio.on;
    }

    /// The prompt of the turn-on's open was cancelled: radio mode stays off.
    pub(crate) fn web_radio_cancelled(&mut self) {
        if self.web_radio.arming.take().is_some() {
            // turning off keeps the style: the filter is the user's choice, not the mode's
            let style = self.web_radio.style;
            let available_styles = std::mem::take(&mut self.web_radio.available_styles);
            self.web_radio = Radio {
                seen: self.doc_serial,
                style,
                available_styles,
                ..Radio::default()
            };
        } else {
            // a skip's prompt: radio mode stays on and waits for the next loop end
            self.web_radio.picked = None;
            self.web_radio.play_due = false;
        }
    }

    /// The menu bar's skip button ("Next song"): the next random song now, as a loop-end switch
    /// picks it. Changes are ignored, never a save prompt (Elton, 15/12): the radio
    /// always moves on, at the loop end, on skip and on turn-on alike.
    pub fn web_radio_next(&mut self) {
        if !self.web_radio.on {
            return;
        }
        if let Some(p) = self.web_random_pick() {
            self.web_radio.picked = Some((self.doc_serial, js_sys::Date::now()));
            self.web_radio.play_due = true;
            self.web_fetch_and_open(&p);
        }
    }

    /// Each frame: plays the song radio mode opened, and at the loop end of the song playing
    /// opens the next random one, changes ignored (Elton, 15/12).
    fn web_radio_frame(&mut self) {
        let now = js_sys::Date::now();
        let serial = self.doc_serial;
        let audible = OUTPUT.with_borrow(|o| o.as_ref().is_some_and(|o| o.audible()));
        let r = &mut self.web_radio;
        if !r.on {
            r.prev = None;
            r.loops = None;
            return;
        }
        if r.hint {
            if audible {
                r.hint = false;
            } else if self.status.is_none() {
                self.status = Some("Radio Mode: tap anywhere to start".into());
            }
        }
        let r = &mut self.web_radio;
        if r.seen != serial {
            r.seen = serial;
            r.picked = None;
            r.arming = None;
            r.loops = None;
            // any song opened while radio mode is on plays at once (Open, Open from
            // Collection..., Open Random, a drop, Back); not File > New
            if self.doc.path.is_some() {
                r.play_due = true;
            }
        } else if r.picked.is_some_and(|(_, t)| now - t > RADIO_PICK_MS) {
            // the pick did not open anything (a failed download, a prompt left open)
            r.picked = None;
            r.play_due = false;
        }
        if r.play_due && r.picked.is_none() {
            // the new song's values are in the panel: a play sent earlier would be undone by
            // the song's own commands
            let ready = self.link.as_mut().is_some_and(|l| {
                let after = l.adopts_after();
                let p = l.player();
                let s = *p.snapshot();
                p.unapplied() == 0 && !s.pending && s.frames > after
            });
            if ready {
                r.play_due = false;
                if !self
                    .link
                    .as_mut()
                    .is_some_and(|l| l.player().snapshot().playing)
                {
                    self.panel.press("transport.play", 0.0);
                }
            }
        }
        let t = &self.panel.transport;
        // the loop end, counted by the engine (task-340): the position test below misses
        // the wrap when the frames are sparse — a phone's screen off, a throttled page —
        // while the audio keeps looping, so the count is the signal that cannot be missed
        let loop_counted = self
            .link
            .as_mut()
            .map(|l| l.player().snapshot().loops)
            .is_some_and(|n| r.loops.replace(n).is_some_and(|prev| n > prev));
        let cur = (serial, t.position, t.loop_start, t.loop_end);
        let prev = r.prev.replace(cur);
        let Some(prev) = prev.filter(|p| p.0 == serial) else {
            return;
        };
        if !(t.playing && t.looping && t.song_mode)
            || r.picked.is_some()
            || !(loop_counted
                || crate::collection::loop_wrapped(prev.1, t.position, t.loop_start, t.loop_end))
        {
            return;
        }
        // always the next song, changes ignored (Elton, 15/12)
        if let Some(p) = self.web_random_pick() {
            let r = &mut self.web_radio;
            r.picked = Some((serial, now));
            r.play_due = true;
            self.web_fetch_and_open(&p);
        }
    }

    /// The browser went Back or Forward to the history entry `n` (task-326): the song its link
    /// names opens through the normal path (an entry with no link is File > New), unless that
    /// song is open already. A song that does not open (the prompt cancelled, a failed
    /// download) sends the browser back to the entry it left ([`App::web_nav_frame`]).
    fn web_popstate(&mut self, link: Option<crate::collection::Link>, n: i64) {
        let from = HIST_N.replace(n);
        if link == self.web_nav.doc_link {
            return;
        }
        self.web_nav.from = Some(from);
        match link {
            Some(l) => self.web_open_link(l),
            None => self.command(crate::menu::Cmd::New),
        }
    }

    /// The address bar follows the page (task-326, `docs/web.md` section 9.4), each frame:
    /// - a new document: a collection song or mod demo is pushed as a history entry (Back and
    ///   Forward go between them); a local file or New removes the link (replaced, no entry); a
    ///   link's `mod` is applied once its song is open;
    /// - a change of the song's mod (Mods menu, a collection mod chosen, a variant): `mod` is set,
    ///   or removed when it is the mod the song resolves to by itself (replaced, no entry);
    /// - `?skin=` names the skin shown, replaced (no entry) when View switches it;
    /// - a Back or Forward whose song did not open (settled: no prompt, download or read left) goes
    ///   back to the entry it left.
    fn web_nav_frame(&mut self) {
        use crate::collection::{Link, with_skin};
        let q = location_search();
        let cur = Link::parse(&q);
        let mut want = cur.clone();
        let mut push = false;
        let mut new_doc = false;
        if self.doc_serial != self.web_nav.seen {
            self.web_nav.seen = self.doc_serial;
            // (the first documents of a load wait for the page's own link to be opened)
            if self.web_nav.initial.is_none() {
                new_doc = true;
                self.web_nav.demo = self.web_nav.demo_of.take();
                let pending = self
                    .web_nav
                    .pending_mod
                    .take()
                    .filter(|(s, _)| self.doc.path.as_deref() == Some(s.as_path()));
                if let Some((_, m)) = pending {
                    // the address keeps the link's mod while it is applied
                    if orb_cli::fs::is_lazy(&m) {
                        self.web_load_then(m.clone(), Picked::LinkMod(m));
                    } else {
                        self.web_link_mod(&m);
                    }
                } else {
                    let link = self.web_doc_link();
                    push = link.is_some() && link != cur;
                    want = link;
                }
            }
        }
        let doc_link = self.web_doc_link();
        let reading = self
            .status
            .as_deref()
            .is_some_and(|s| s.starts_with("Reading "));
        if !new_doc
            && doc_link != cur
            && !self.asking()
            && !reading
            && self.web_nav.pending_mod.is_none()
            && self.web_nav.from.is_none()
            && self.web_nav.initial.is_none()
        {
            // the song's mod changed, or the document is not what the address names
            want = doc_link.clone();
        }
        self.web_nav.doc_link = doc_link;
        // radio mode is in the address (task-338), also while a link's is yet to be turned on
        let radio = self.web_radio.on || self.web_nav.initial_radio;
        let target = crate::collection::with_radio(
            &with_skin(&Link::with_link(&q, want.as_ref()), self.theme().name()),
            radio,
        );
        if target != q {
            set_url(&target, push);
        }
        if let Some(from) = self.web_nav.from
            && !self.asking()
            && !reading
            && self.web_nav.initial.is_none()
        {
            self.web_nav.from = None;
            self.web_nav.pending_mod = None;
            if Link::parse(&location_search()) != self.web_nav.doc_link {
                let at = HIST_N.get();
                if from != at {
                    if let Some(h) = history() {
                        let _ = h.go_with_delta((from - at) as i32);
                    }
                } else {
                    let q = location_search();
                    let t = Link::with_link(&q, self.web_nav.doc_link.as_ref());
                    set_url(&with_skin(&t, self.theme().name()), false);
                }
            }
        }
    }

    /// File > Open from Collection...: the in-app browser on the song collection, in the folder of
    /// the last song chosen there. While the index loads, or when it could not be read, a
    /// message says so (and a failed index is asked for again).
    pub fn web_open_collection(&mut self) {
        match COLLECTION.with_borrow(|c| c.clone()) {
            CollectionState::Ready(..) => {
                let dir = self
                    .settings
                    .last_song_dir
                    .clone()
                    .filter(|d| d.starts_with(COLLECTION_SONGS) && orb_cli::fs::is_dir(d))
                    .unwrap_or_else(|| PathBuf::from(COLLECTION_SONGS));
                let styles =
                    INDEX.with_borrow(|i| i.as_ref().map(|i| i.song_styles()).unwrap_or_default());
                self.open_browser_in(crate::browser::Mode::OpenSong, &dir, styles);
            }
            CollectionState::Loading => {
                self.status =
                    Some("The collection index is still loading; try again in a moment".into())
            }
            CollectionState::Failed(e) => {
                self.fail(format!("A coleção não está disponível: {e}"));
                load_index();
            }
        }
    }

    /// Mods > Use Collection checked again (task-174, the user's review of 2026-11-27): the Mods
    /// folder is the mod collection again; the picked folder is no longer used (its files stay
    /// in memory: the song may play one of its mods). The Mods menu is read again.
    pub fn web_use_collection(&mut self) {
        let _ = orb_cli::fs::create_dir_all(Path::new(COLLECTION_MODS));
        self.settings
            .set_mods_dir(Some(PathBuf::from(COLLECTION_MODS)));
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
        self.refresh_mods();
        let n = self
            .mods()
            .and_then(|m| m.as_ref().ok())
            .map_or(0, |m| crate::menu::menu_mods(m).len());
        self.status = Some(format!(
            "Mods from the collection: {n} mod{}",
            if n == 1 { "" } else { "s" }
        ));
    }

    /// Draws the download dialog while a collection file downloads (the name, a bar, Cancel)
    /// or after it failed (the error, Close). Esc cancels or closes.
    pub fn web_download_ui(&mut self, ctx: &egui::Context) {
        use crate::palette::{INK, INK_DIM, SLATE_DARK, SLATE_LINE};
        let Some(d) = DOWNLOAD.with_borrow(|d| d.clone()) else {
            return;
        };
        let esc = ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                || (d.error.is_some() && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
        });
        let frame = egui::Frame::new()
            .fill(SLATE_DARK)
            .stroke(egui::Stroke::new(1.0, SLATE_LINE))
            .inner_margin(egui::Margin::same(12))
            .corner_radius(3.0);
        let mut close = esc;
        // FLUTUANTE (Elton 14/12 17:49): overlay sem backdrop e sem
        // reservar faixa — carregar sample/kit nunca empurra a skin
        let width = (ctx.content_rect().width() - 24.0).clamp(200.0, 360.0);
        let mut button_rect: Option<egui::Rect> = None;
        egui::Area::new(egui::Id::unique("orb_download"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 40.0))
            .fade_in(false)
            .interactable(false)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(width);
                    ui.visuals_mut().override_text_color = Some(INK);
                    let title = if d.error.is_some() {
                        "Download falhou"
                    } else {
                        "Downloading"
                    };
                    ui.label(egui::RichText::new(title).strong().size(15.0));
                    ui.add_space(4.0);
                    ui.label(&d.name);
                    ui.add_space(4.0);
                    match &d.error {
                        Some(e) => {
                            ui.colored_label(egui::Color32::from_rgb(0xe2, 0x41, 0x3b), e);
                        }
                        None => {
                            let f = if d.total > 0 {
                                (d.done as f32 / d.total as f32).min(1.0)
                            } else {
                                0.0
                            };
                            ui.add(egui::ProgressBar::new(f).desired_width(width));
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} of {}",
                                    crate::browser::human_size(d.done),
                                    crate::browser::human_size(d.total)
                                ))
                                .color(INK_DIM),
                            );
                        }
                    }
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let text = if d.error.is_some() { "Close" } else { "Cancel" };
                        button_rect = Some(ui.button(text).rect);
                    });
                });
            });
        // click-through: só o botão responde, o resto atravessa
        if let Some(r) = button_rect {
            let (clicked, pos) = ctx.input(|i| {
                (
                    i.pointer.any_click(),
                    i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
                )
            });
            if let Some(p) = pos.filter(|p| r.contains(*p)) {
                let _ = p;
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                close |= clicked;
            }
        }
        if close {
            cancel_download(true);
        }
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map_or_else(
        || p.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

// ---- IndexedDB (the autosave's home since 14/12) --------------------------------------------
//
// `localStorage` (~5 MB) could not hold a song whose SMPL chunk carries
// a 707 kit's samples: every sample change failed the autosave
// ("armazenamento cheio"). IndexedDB's quota is orders of magnitude
// larger; a named kit is additionally stored by reference
// (`autosave::strip_kit_samples`). Driven through Reflect so no extra
// web-sys features are needed; every request becomes a Promise.

const AUTOSAVE_IDB_KEY: &str = "autosave";

thread_local! {
    /// Finished autosave writes: (hash, result), drained by the tick.
    static AUTOSAVE_DONE: RefCell<Vec<(u64, Result<(), String>)>> =
        const { RefCell::new(Vec::new()) };
    /// The startup restore read: (doc_serial at startup, record text).
    static AUTOSAVE_RESTORE: RefCell<Option<(u64, Option<String>)>> = const { RefCell::new(None) };
}

/// One IndexedDB request as a future: resolves with `request.result`.
async fn idb_request(req: JsValue) -> Result<JsValue, String> {
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let req_ok = req.clone();
        let on_ok = Closure::once_into_js(move || {
            let r = js_sys::Reflect::get(&req_ok, &"result".into()).unwrap_or(JsValue::NULL);
            let _ = resolve.call1(&JsValue::NULL, &r);
        });
        let req_err = req.clone();
        let on_err = Closure::once_into_js(move || {
            let e = js_sys::Reflect::get(&req_err, &"error".into()).unwrap_or(JsValue::NULL);
            let _ = reject.call1(&JsValue::NULL, &e);
        });
        let _ = js_sys::Reflect::set(&req, &"onsuccess".into(), &on_ok);
        let _ = js_sys::Reflect::set(&req, &"onerror".into(), &on_err);
    });
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .map_err(js_text)
}

/// Opens (creating on first use) the `reborn-338` database's `kv` store.
async fn idb_store(write: bool) -> Result<JsValue, String> {
    let w = window().ok_or("no window")?;
    let idb = js_sys::Reflect::get(&w, &"indexedDB".into()).map_err(js_text)?;
    if idb.is_undefined() || idb.is_null() {
        return Err("este navegador não oferece IndexedDB".into());
    }
    let open: js_sys::Function = js_sys::Reflect::get(&idb, &"open".into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "indexedDB.open")?;
    let req = open
        .call2(&idb, &"reborn-338".into(), &JsValue::from(1))
        .map_err(js_text)?;
    // first open: create the store inside the upgrade transaction
    let req_up = req.clone();
    let on_up = Closure::once_into_js(move || {
        if let Ok(db) = js_sys::Reflect::get(&req_up, &"result".into())
            && let Ok(f) = js_sys::Reflect::get(&db, &"createObjectStore".into())
            && let Ok(f) = f.dyn_into::<js_sys::Function>()
        {
            let _ = f.call1(&db, &"kv".into());
        }
    });
    let _ = js_sys::Reflect::set(&req, &"onupgradeneeded".into(), &on_up);
    let db = idb_request(req).await?;
    let tx_fn: js_sys::Function = js_sys::Reflect::get(&db, &"transaction".into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "db.transaction")?;
    let mode = if write { "readwrite" } else { "readonly" };
    let tx = tx_fn
        .call2(&db, &"kv".into(), &mode.into())
        .map_err(js_text)?;
    let store_fn: js_sys::Function = js_sys::Reflect::get(&tx, &"objectStore".into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "tx.objectStore")?;
    store_fn.call1(&tx, &"kv".into()).map_err(js_text)
}

async fn idb_call(store: &JsValue, method: &str, args: &[JsValue]) -> Result<JsValue, String> {
    let f: js_sys::Function = js_sys::Reflect::get(store, &method.into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "store method")?;
    let argv = js_sys::Array::new();
    for a in args {
        argv.push(a);
    }
    let req = f.apply(store, &argv).map_err(js_text)?;
    idb_request(req).await
}

/// The autosave record from IndexedDB (none: absent or unavailable —
/// the caller falls back to the legacy localStorage record).
async fn idb_get(key: &str) -> Option<String> {
    let store = idb_store(false).await.ok()?;
    idb_call(&store, "get", &[key.into()])
        .await
        .ok()?
        .as_string()
}

/// Writes the autosave record to IndexedDB (the full song, samples
/// included — exact restore). Only if IndexedDB is unavailable does
/// the by-reference record (`fallback`: named kit without sample
/// bytes) go to the legacy localStorage, whose quota the full record
/// overflowed.
async fn idb_put(key: &str, text: String, fallback: Option<String>) -> Result<(), String> {
    let r = async {
        let store = idb_store(true).await?;
        idb_call(&store, "put", &[text.clone().into(), key.into()]).await?;
        Ok::<(), String>(())
    }
    .await;
    match r {
        Ok(()) => {
            // migrated: free the localStorage quota the old record ate
            if let Some(w) = window()
                && let Ok(Some(st)) = w.local_storage()
            {
                let _ = st.remove_item(crate::autosave::AUTOSAVE_KEY);
            }
            Ok(())
        }
        Err(e) => {
            let small = fallback.unwrap_or(text);
            if small.len() < 2_000_000 {
                storage_set(crate::autosave::AUTOSAVE_KEY, &small).map_err(|_| e)
            } else {
                Err(e)
            }
        }
    }
}

// ---- autosave + GitHub (web persistence) ------------------------------------------------------

impl crate::app::App {
    /// The startup restore read landed: queue it as pending (the
    /// collection index may still be loading — `web_collection_read`
    /// opens it then; if the index is already in, open now). A user
    /// who already touched the start document is never restored over.
    fn autosave_restore_poll(&mut self) {
        let Some((serial, text)) = AUTOSAVE_RESTORE.with_borrow_mut(|r| r.take()) else {
            return;
        };
        self.web_nav.autosave_restore_pending = false;
        // IndexedDB first; the legacy localStorage record is the
        // migration fallback (deleted once a write lands in IDB)
        let text = text.or_else(|| storage_get(crate::autosave::AUTOSAVE_KEY));
        let Some(text) = text else { return };
        if self.doc_serial != serial || self.doc.modified || self.web_nav.initial.is_some() {
            return;
        }
        if let Some((name, modified, bytes)) = crate::autosave::Autosave::decode(&text)
            && crate::session::open_bytes(&bytes, &name).is_ok()
        {
            let path = Path::new(SONGS_DIR).join(safe_name(&name));
            if orb_cli::fs::write(&path, &bytes).is_ok() {
                self.web_nav.pending_autosave =
                    Some((path, name, modified, self.doc_serial, false));
                if !COLLECTION.with_borrow(|c| matches!(c, CollectionState::Loading)) {
                    self.autosave_open_pending();
                }
            }
        }
    }

    /// Opens the pending autosave restore (its mod downloads first
    /// through the normal open path).
    fn autosave_open_pending(&mut self) {
        let Some((path, name, modified, serial, _)) = self.web_nav.pending_autosave.clone() else {
            return;
        };
        if self.doc_serial != serial || self.doc.modified {
            self.web_nav.pending_autosave = None;
            return;
        }
        self.web_nav.pending_autosave = Some((path.clone(), name.clone(), modified, serial, true));
        self.web_fetch_and_open(&path);
        if self.doc.path.as_deref() == Some(path.as_path()) {
            self.web_nav.pending_autosave = None;
            self.doc.modified = modified;
            self.status = Some(format!("Restaurado do autosave: {name}"));
        }
    }

    /// Autosave: the composed song to IndexedDB, debounced (14/12 —
    /// localStorage overflowed on the kit's samples at every sample
    /// change; the by-reference record is only the no-IndexedDB
    /// fallback). A failed write is reported once per distinct song
    /// state, never at every tick.
    fn autosave_tick(&mut self, ctx: &egui::Context) {
        for (h, r) in AUTOSAVE_DONE.with_borrow_mut(std::mem::take) {
            if self.autosave_clock.pending_hash == h {
                self.autosave_clock.pending_hash = 0;
            }
            match r {
                Ok(()) => {
                    self.autosave_clock.last_hash = h;
                    self.autosave_clock.failed_hash = 0;
                    // covered only if nothing newer is in flight/edited
                    self.autosave_clock.ok = self.autosave_clock.pending_hash == 0;
                }
                Err(e) => {
                    self.autosave_clock.ok = false;
                    self.autosave_clock.failed_hash = h;
                    self.notify(
                        "autosave",
                        format!("Autosave falhou (armazenamento cheio?): {e}"),
                    );
                }
            }
        }
        if self.web_nav.pending_autosave.is_some() || self.web_nav.autosave_restore_pending {
            // never overwrite the stored record before it restores
            return;
        }
        let now = ctx.input(|i| i.time);
        if self.doc.modified && self.autosave_clock.ok {
            self.autosave_clock.ok = false;
        }
        if !self.autosave_clock.due(self.doc.modified, now) {
            return;
        }
        self.autosave_clock.last_write = now;
        let composed = self.song_for_save(false).and_then(|song| {
            // the by-reference fallback, only when a named kit's bytes
            // are what makes the record big
            let mut stripped = song.clone();
            let fallback = (crate::autosave::strip_kit_samples(&mut stripped) > 0)
                .then(|| stripped.write().ok())
                .flatten();
            let bytes = song
                .write()
                .map_err(|e| format!("não consegui escrever a música: {e}"))?;
            Ok((bytes, fallback))
        });
        match composed {
            Ok((bytes, fallback)) => {
                let h = crate::autosave::hash(&bytes);
                if h != 0
                    && (h == self.autosave_clock.last_hash || h == self.autosave_clock.pending_hash)
                {
                    if h == self.autosave_clock.last_hash {
                        self.autosave_clock.ok = true;
                        self.autosave_clock.was_modified = self.doc.modified;
                    }
                    return;
                }
                if h == self.autosave_clock.failed_hash {
                    return; // already reported; retry when the song changes
                }
                let text =
                    crate::autosave::Autosave::encode(&self.doc.name(), self.doc.modified, &bytes);
                let fallback = fallback.map(|b| {
                    crate::autosave::Autosave::encode(&self.doc.name(), self.doc.modified, &b)
                });
                self.autosave_clock.pending_hash = h;
                self.autosave_clock.was_modified = self.doc.modified;
                wasm_bindgen_futures::spawn_local(async move {
                    let r = idb_put(AUTOSAVE_IDB_KEY, text, fallback).await;
                    AUTOSAVE_DONE.with_borrow_mut(|d| d.push((h, r)));
                    repaint();
                });
            }
            Err(_) => self.autosave_clock.ok = false,
        }
    }

    /// File > Salvar no GitHub: own repo direct, or contribution PR for anyone.
    pub fn github_ui(&mut self, ctx: &egui::Context) {
        if !self.github_open {
            return;
        }
        let mut open = true;
        let mut act: Option<bool> = None; // true=direct, false=contribution
        let screen = ctx.content_rect();
        egui::Window::new("Salvar no GitHub")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .constrain(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
            .show(ctx, |ui| {
                ui.set_max_width((screen.width() - 40.0).clamp(200.0, 520.0));
                ui.label("Token pessoal: no seu repo, fine-grained (Contents). Para contribuir via PR em repo público, classic com public_repo (limitação do GitHub). Só vai para api.github.com.");
                ui.horizontal(|ui| { ui.label("Token:"); ui.add(egui::TextEdit::singleline(&mut self.github_form.token).password(true).desired_width(f32::INFINITY)); });
                ui.horizontal(|ui| { ui.label("Seu repo (dono/nome):"); ui.add(egui::TextEdit::singleline(&mut self.github_form.repo).desired_width(f32::INFINITY)); });
                ui.horizontal(|ui| { ui.label("Arquivo:"); ui.add(egui::TextEdit::singleline(&mut self.github_form.path).desired_width(f32::INFINITY)); });
                ui.horizontal(|ui| { ui.label("Autor (crédito):"); ui.add(egui::TextEdit::singleline(&mut self.github_form.author).desired_width(f32::INFINITY)); });
                ui.checkbox(&mut self.github_form.remember, "Lembrar token neste navegador");
                ui.horizontal(|ui| {
                    if ui.button("Salvar no meu repo").clicked() { act = Some(true); }
                    if ui.button("Contribuir via PR").clicked() { act = Some(false); }
                });
                ui.label("Contribuir: fork + branch + commit + pull request para revisão. Sem escrita direta no repo principal.");
            });
        self.github_open = open;
        if let Some(direct) = act {
            self.github_open = false;
            let form = self.github_form.clone();
            if form.token.trim().is_empty() {
                self.fail("GitHub: informe seu token pessoal.");
                return;
            }
            if form.remember {
                if let Ok(text) = serde_json::to_string(&form) {
                    let _ = storage_set(crate::autosave::GITHUB_KEY, &text);
                }
            } else if let Some(w) = window()
                && let Ok(Some(st)) = w.local_storage()
            {
                let _ = st.remove_item(crate::autosave::GITHUB_KEY);
            }
            if !form.remember {
                self.github_form.token.clear();
            }
            match self.song_bytes() {
                Ok(bytes) => github_save(form, bytes, direct),
                Err(e) => self.fail(e),
            }
        }
    }
}

/// One GitHub REST call via fetch; returns (status, json text).
async fn gh(token: &str, call: &crate::autosave::GhCall) -> Result<(u16, String), String> {
    let w = window().ok_or("no window")?;
    let headers = js_sys::Object::new();
    let set = |o: &JsValue, k: &str, v: &str| {
        let _ = js_sys::Reflect::set(o, &k.into(), &v.into());
    };
    set(&headers, "Authorization", &format!("Bearer {token}"));
    set(&headers, "Accept", "application/vnd.github+json");
    set(&headers, "Content-Type", "application/json");
    let opts = js_sys::Object::new();
    set(&opts, "method", call.method);
    let _ = js_sys::Reflect::set(&opts, &"headers".into(), &headers);
    if call.method != "GET" {
        set(&opts, "body", &call.body.to_string());
    }
    let fetch: js_sys::Function = js_sys::Reflect::get(&w, &"fetch".into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "no fetch")?;
    let p = fetch
        .call2(&w, &call.url.clone().into(), &opts)
        .map_err(js_text)?;
    let resp = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&p))
        .await
        .map_err(js_text)?;
    let status = js_sys::Reflect::get(&resp, &"status".into())
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as u16;
    let text_fn: js_sys::Function = js_sys::Reflect::get(&resp, &"text".into())
        .map_err(js_text)?
        .dyn_into()
        .map_err(|_| "no text")?;
    let tp = text_fn.call0(&resp).map_err(js_text)?;
    let text = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&tp))
        .await
        .map_err(js_text)?
        .as_string()
        .unwrap_or_default();
    Ok((status, text))
}

fn gh_get(url: String) -> crate::autosave::GhCall {
    crate::autosave::GhCall {
        method: "GET",
        url,
        body: serde_json::json!({}),
    }
}

fn github_save(form: crate::autosave::GithubForm, bytes: Vec<u8>, direct: bool) {
    wasm_bindgen_futures::spawn_local(async move {
        let r = github_save_inner(&form, &bytes, direct).await;
        picked(match r {
            Ok(m) => Picked::Status(m),
            Err(e) => Picked::Error(format!("GitHub: {e}")),
        });
    });
}

async fn github_save_inner(
    form: &crate::autosave::GithubForm,
    bytes: &[u8],
    direct: bool,
) -> Result<String, String> {
    use crate::autosave::*;
    let token = form.token.trim();
    if direct {
        if !valid_repo(&form.repo) || !valid_path(&form.path) {
            return Err("Repo dono/nome e caminho .rbs válidos.".into());
        }
        let get = gh_get(format!(
            "https://api.github.com/repos/{}/contents/{}",
            form.repo.trim(),
            encode_path(form.path.trim())
        ));
        let (st, text) = gh(token, &get).await?;
        let sha = (st == 200)
            .then(|| serde_json::from_str::<serde_json::Value>(&text).ok())
            .flatten()
            .and_then(|v| v["sha"].as_str().map(String::from));
        let call = direct_save(form, bytes, sha.as_deref())?;
        let (st, text) = gh(token, &call).await?;
        if (200..300).contains(&st) {
            Ok(format!(
                "Salvo no GitHub: {}/{}",
                form.repo.trim(),
                form.path.trim()
            ))
        } else {
            Err(format!(
                "HTTP {st}: {}",
                text.chars().take(200).collect::<String>()
            ))
        }
    } else {
        let (st, text) = gh(token, &gh_get("https://api.github.com/user".into())).await?;
        if st != 200 {
            return Err(format!("token recusado (HTTP {st})"));
        }
        let user = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["login"].as_str().map(String::from))
            .ok_or("sem login")?;
        let branch = format!("contrib-{}", js_sys::Date::now() as u64);
        // fork first (idempotent), then base sha from the fork's main
        let fork_call = GhCall {
            method: "POST",
            url: format!("https://api.github.com/repos/{CONTRIB_REPO}/forks"),
            body: serde_json::json!({}),
        };
        let (st, text) = gh(token, &fork_call).await?;
        if !(200..300).contains(&st) {
            return Err(format!(
                "fork HTTP {st}: {}",
                text.chars().take(200).collect::<String>()
            ));
        }
        let fork = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["full_name"].as_str().map(String::from))
            .unwrap_or_else(|| format!("{user}/{}", CONTRIB_REPO.split('/').nth(1).unwrap()));
        let mut base_sha = String::new();
        for _ in 0..10 {
            let (st, text) = gh(
                token,
                &gh_get(format!(
                    "https://api.github.com/repos/{fork}/git/ref/heads/main"
                )),
            )
            .await?;
            if st == 200 {
                base_sha = serde_json::from_str::<serde_json::Value>(&text)
                    .ok()
                    .and_then(|v| v["object"]["sha"].as_str().map(String::from))
                    .unwrap_or_default();
                if !base_sha.is_empty() {
                    break;
                }
            }
            // fork still being created: wait a second
            let p = js_sys::Promise::new(&mut |res, _| {
                if let Some(w) = window() {
                    let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, 1000);
                }
            });
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        }
        if base_sha.is_empty() {
            return Err("fork ainda criando; tente de novo".into());
        }
        let file = form.path.trim().rsplit('/').next().unwrap_or("musica.rbs");
        let (st, text) = gh(
            token,
            &gh_get(format!(
                "https://api.github.com/repos/{fork}/contents/{CONTRIB_DIR}/{}?ref=main",
                encode_path(file)
            )),
        )
        .await?;
        let existing = (st == 200)
            .then(|| serde_json::from_str::<serde_json::Value>(&text).ok())
            .flatten()
            .and_then(|v| v["sha"].as_str().map(String::from));
        let plan = contribution_plan(
            form,
            &user,
            &fork,
            &branch,
            &base_sha,
            existing.as_deref(),
            bytes,
        )?;
        let mut pr_url = String::new();
        for call in &plan[1..] {
            let (st, text) = gh(token, call).await?;
            if !(200..300).contains(&st) {
                return Err(format!(
                    "{} HTTP {st}: {}",
                    call.url,
                    text.chars().take(200).collect::<String>()
                ));
            }
            if call.url.ends_with("/pulls") {
                pr_url = serde_json::from_str::<serde_json::Value>(&text)
                    .ok()
                    .and_then(|v| v["html_url"].as_str().map(String::from))
                    .unwrap_or_default();
            }
        }
        Ok(format!("Pull request aberto para revisão: {pr_url}"))
    }
}
