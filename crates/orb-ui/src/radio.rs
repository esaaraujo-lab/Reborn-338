//! Radio mode of the standalone app (ROADMAP §5.11; the web page's Options > Radio
//! Mode, task-338, is the model): keeps opening and playing random songs of the
//! rb-songs / rb-mods collection, one at each loop end. The collection index is the
//! one the web page fetches (`index.json` next to it on the site); the songs and mods
//! come from the index's raw URLs, checked against it and cached on disk next to the
//! settings file. Only the standalone app has it: the plugin has no collection, and
//! the web page has its own (task-338).
//!
//! A pick never repeats the song playing, and a song opened by hand (or a new song)
//! stops the radio. The current song's title and mod are in the status line.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use orb_cli::mods::Kit;

use crate::collection::{self, Index};
use crate::rng::Rng;

/// The collection index, as the web page fetches it (scripts/build-web.sh --index
/// copies it to the site as index.json; docs/web.md section 8).
pub const INDEX_URL: &str = "https://esaaraujo-lab.github.io/Reborn-338/web/index.json";

/// How long a pick may take (the downloads) before radio mode gives up on it and
/// waits for the next loop end (the web's RADIO_PICK_MS, task-338).
const PICK_TIMEOUT: Duration = Duration::from_secs(60);

// The radio threads' stack: the Windows release build is opt-level 0 and its
// TLS/download/index-parse frames overflow a default thread stack, which
// closed the whole app on a download error (2026-12-18). 32 MiB, like the
// main thread's reserve (.cargo/config.toml), and every radio worker runs
// under `crash::catch_recoverable`, so a panic there is a banner error.

/// A download's timeout, whole request (the pick's, so a slow song cannot stall the
/// next pick past it).
const FETCH_TIMEOUT: Duration = Duration::from_secs(60);

/// The downloads' folder, next to the settings file (`OpenRB-338/radio-cache` in
/// the configuration folder, or next to `$ORB_UI_CONFIG`).
pub(crate) fn index_cache_path() -> Option<PathBuf> {
    crate::settings::default_file()
        .and_then(|f| f.parent().map(|d| d.join("collection-index.json")))
}

/// Cached index (instant, offline) plus a background refresh that only
/// rewrites the cache file. Returns None when there is no usable cache.
pub(crate) fn cached_index() -> Option<Index> {
    let text = std::fs::read_to_string(index_cache_path()?).ok()?;
    let index = Index::parse(&text).ok()?;
    std::thread::Builder::new()
        .name("index-refresh".into())
        .stack_size(32 << 20)
        .spawn(|| {
            // a panic here must never close the app (crash::catch_recoverable)
            let _ = crate::crash::catch_recoverable(|| {
                if let Ok(bytes) = fetch(INDEX_URL)
                    && let Ok(t) = String::from_utf8(bytes)
                    && Index::parse(&t).is_ok()
                    && let Some(c) = index_cache_path()
                {
                    if let Some(d) = c.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = std::fs::write(c, t);
                }
            });
        })
        .ok();
    Some(index)
}

pub(crate) fn fetch_and_cache_index() -> Result<Index, String> {
    let bytes = fetch(INDEX_URL)?;
    let text = String::from_utf8(bytes).map_err(|e| format!("o índice não é UTF-8: {e}"))?;
    let index = Index::parse(&text)?;
    if let Some(c) = index_cache_path() {
        if let Some(d) = c.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(c, &text);
    }
    Ok(index)
}

pub fn cache_dir() -> Option<PathBuf> {
    crate::settings::default_file().and_then(|f| f.parent().map(|d| d.join("radio-cache")))
}

/// The cache file of a collection file: its SHA-256 (base64url, the web's download
/// cache key) with the file's extension (`.rbs`, `.rbm`); the repository path with
/// `/` as `_` when the index has no hash (a file the index cannot check is never
/// downloaded, so this is only a name for a file already there).
fn cache_path(dir: &Path, file: &collection::File) -> PathBuf {
    let ext = Path::new(&file.path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let name = match (file.key(), ext.is_empty()) {
        (Some(k), false) => format!("{k}.{ext}"),
        _ => file.path.replace('/', "_"),
    };
    dir.join(name)
}

/// The cached bytes of a collection file, checked against the index.
fn read_cached(dir: &Path, file: &collection::File) -> Option<Vec<u8>> {
    let bytes = std::fs::read(cache_path(dir, file)).ok()?;
    file.check(&bytes).ok()?;
    Some(bytes)
}

/// Stores `bytes` (already checked) in the cache, then prunes the oldest files
/// until the cache fits the cap (the web's 256 MB, [`collection::CACHE_CAP`]).
fn store_cached(dir: &Path, file: &collection::File, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(cache_path(dir, file), bytes)?;
    prune(dir, collection::CACHE_CAP);
    Ok(())
}

/// Deletes the least recently modified cache files until the folder fits `cap`.
fn prune(dir: &Path, cap: u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(SystemTime, PathBuf, u64)> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            m.is_file().then(|| {
                (
                    m.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    e.path(),
                    m.len(),
                )
            })
        })
        .collect();
    let mut total: u64 = entries.iter().map(|e| e.2).sum();
    entries.sort_by_key(|e| e.0);
    for (_, path, size) in entries {
        if total <= cap {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

/// The bytes of `url` (a GET with a timeout); an HTTP status that is not 2xx is an
/// error naming it. (`pub(crate)`: the mod downloads fetch the same way.)
/// A transient failure (network error, 429, 5xx, a body cut short) is retried
/// twice with a short pause: a 5 MB mod (INFERNALIZER.rbm, 15/12) failed once
/// with "network error" while its URL, CORS and hash were all fine, and one
/// attempt turned that blip into a lost download. A 4xx is not retried.
pub(crate) fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_global(Some(FETCH_TIMEOUT))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    // jsDelivr CDN first, raw GitHub as fallback (Elton, 15/12 16:11);
    // two attempts on each, the error only after all of them
    let urls = collection::download_urls(url);
    let mut last = String::new();
    for (i, url) in urls.iter().enumerate() {
        for attempt in 0..2 {
            if i + attempt > 0 {
                std::thread::sleep(Duration::from_millis(400 * (i + attempt) as u64));
            }
            match agent.get(url.as_str()).call() {
                Ok(res) => {
                    let status = res.status().as_u16();
                    if (200..300).contains(&status) {
                        match res.into_body().read_to_vec() {
                            Ok(bytes) => return Ok(bytes),
                            Err(e) => last = format!("{url}: {e}"),
                        }
                    } else {
                        last = format!("{url}: HTTP {status}");
                        if status != 429 && status < 500 {
                            break; // a 4xx here: try the fallback URL
                        }
                    }
                }
                Err(e) => last = format!("{url}: {e}"),
            }
        }
    }
    Err(last)
}

/// A collection file's bytes: from the disk cache when the index checks them, else
/// from the index's URL, checked and stored.
fn download(file: &collection::File, dir: Option<&Path>) -> Result<Vec<u8>, String> {
    if let Some(d) = dir
        && let Some(b) = read_cached(d, file)
    {
        return Ok(b);
    }
    let url = file.url().ok_or_else(|| {
        format!(
            "{}: the collection index has no download URL for it",
            file.name()
        )
    })?;
    let bytes = fetch(&url)?;
    file.check(&bytes).map_err(|e| e.to_string())?;
    if let Some(d) = dir {
        let _ = store_cached(d, file, &bytes);
    }
    Ok(bytes)
}

/// What a radio song is, once downloaded: the song's bytes and the file of its mod
/// in the cache (none for the built-in kit).
struct ReadySong {
    pick: u64,
    path: String,
    song: Vec<u8>,
    mod_path: Option<PathBuf>,
}

/// The index, its radio styles and the browser rows, all computed on
/// the fetch thread.
type IndexReady = (Arc<Index>, Vec<collection::Style>, Arc<BrowserBase>);

/// A background download's answer.
enum Msg {
    /// The index and its radio styles, both computed on the fetch thread:
    /// parsing/scanning 11k songs never runs on the UI thread (ANR, 15/12).
    Index(u64, Result<IndexReady, String>),
    Song(Result<ReadySong, (u64, String)>),
}

/// The index's state.
enum IndexState {
    Idle,
    Loading,
    Ready(Arc<Index>),
    /// The fetch failed (the error was shown when it happened).
    Failed,
}

/// The song radio mode is playing: its path in the repository (the pick never
/// repeats it).
#[derive(Clone, Debug)]
struct Current {
    path: String,
}

/// Radio mode of the standalone app: on/off, the index, the pick in flight and the
/// song playing. The downloads run on threads; the frame takes their answers.
pub struct Radio {
    pub(crate) on: bool,
    index: IndexState,
    index_gen: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    pick: u64,
    picked: Option<(u64, Instant)>,
    play_due: bool,
    prev: Option<(u64, i32, i32, i32)>,
    /// The loop ends the engine counted for the song playing (task-340): the signal
    /// that cannot be missed between two sparse frames. None until the first frame
    /// read it; a new document resets it.
    loops: Option<u32>,
    /// The style the picks are filtered by (task-340): `All` takes every style.
    pub(crate) style: collection::Style,
    /// The styles the selector offers (task-340 fix): the index's
    /// [`Index::radio_styles`], computed when the index lands; empty until then
    /// (the selector offers every style while the collection is loading).
    pub(crate) available_styles: Vec<collection::Style>,
    seen: u64,
    current: Option<Current>,
    rng: Rng,
    pub(crate) browser_open: bool,
    browser_pending: bool,
    browser_search: String,
    browser_style: Option<String>,
    /// When the index fetch started (the status line's elapsed progress).
    loading_since: Option<Instant>,
    /// The last elapsed second shown in the status line (progress without
    /// rewriting the status every frame).
    progress_sec: u64,
    /// The collection browser's rows, rebuilt only when the search, the
    /// style filter or the index changes — never per frame over 11k songs.
    browser_cache: Option<BrowserCache>,
    /// All collection rows with precomputed search text, built on the
    /// index fetch thread: typing never lowercases 11k songs on the UI.
    browser_base: Option<Arc<BrowserBase>>,
}

/// One collection-browser row; `haystack` is the lowercased title+path
/// the search matches, computed once when the index lands.
struct CollectionRow {
    path: String,
    title: String,
    style: String,
    note: String,
    haystack: String,
}

/// The collection browser's unfiltered rows + style counts.
struct BrowserBase {
    styles: Vec<(String, usize)>,
    rows: Vec<Arc<CollectionRow>>,
}

impl BrowserBase {
    fn of(index: &Index) -> Self {
        let rows = index
            .songs
            .iter()
            .filter(|s| s.error.is_none())
            .map(|s| {
                let title = s.title.clone().unwrap_or_else(|| s.file.name().into());
                let style = s.style.clone().unwrap_or_default();
                let folder = s
                    .file
                    .path
                    .rsplit('/')
                    .nth(1)
                    .unwrap_or_default()
                    .to_string();
                let note = match (style.is_empty(), folder.is_empty()) {
                    (false, false) if style != folder => format!("{style} · {folder}"),
                    (false, _) => style.clone(),
                    (true, false) => folder,
                    (true, true) => String::new(),
                };
                let haystack = format!("{title} {}", s.file.path).to_lowercase();
                Arc::new(CollectionRow {
                    path: s.file.path.clone(),
                    title,
                    style,
                    note,
                    haystack,
                })
            })
            .collect();
        Self {
            styles: index.song_style_counts(),
            rows,
        }
    }
}

/// Whether a row's lowercased title+path matches the browser search
/// (already lowercased): plain text is a substring, and a token with a
/// leading `-` excludes — `-method -meho -elton` lists everything but
/// those artists, `acid -method` keeps the acid songs without them.
/// A lone `-` is ignored, so typing the minus never empties the list.
fn search_matches(haystack: &str, query: &str) -> bool {
    let mut positive: Vec<&str> = Vec::new();
    for token in query.split_whitespace() {
        match token.strip_prefix('-') {
            Some("") => {}
            Some(excluded) => {
                if haystack.contains(excluded) {
                    return false;
                }
            }
            None => positive.push(token),
        }
    }
    positive.is_empty() || haystack.contains(&positive.join(" "))
}

/// One built state of the collection browser's list.
struct BrowserCache {
    key: (String, Option<String>, u64, usize),
    styles: Vec<(String, usize)>,
    rows: Arc<Vec<Arc<CollectionRow>>>,
}

impl Default for Radio {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            on: false,
            index: IndexState::Idle,
            index_gen: 0,
            tx,
            rx,
            pick: 0,
            picked: None,
            play_due: false,
            prev: None,
            loops: None,
            style: collection::Style::default(),
            available_styles: Vec::new(),
            seen: 0,
            current: None,
            rng: Rng::new(),
            browser_open: false,
            browser_pending: false,
            browser_search: String::new(),
            browser_style: None,
            loading_since: None,
            progress_sec: u64::MAX,
            browser_cache: None,
            browser_base: None,
        }
    }
}

/// Fetches the index on a thread; the answer carries `epoch` so a stale fetch (radio
/// mode turned off and on again meanwhile) is ignored. False when the thread could
/// not start.
fn fetch_index(tx: Sender<Msg>, epoch: u64) -> bool {
    std::thread::Builder::new()
        .name("radio-index".into())
        .stack_size(32 << 20)
        .spawn(move || {
            // cache first: radio/list open instantly and offline; the
            // network only refreshes the cache for next time
            let r = crate::crash::catch_recoverable(|| {
                match cached_index() {
                    Some(index) => Ok(index),
                    None => fetch_and_cache_index(),
                }
                .map(|index| {
                    let styles = index.radio_styles();
                    let base = Arc::new(BrowserBase::of(&index));
                    (Arc::new(index), styles, base)
                })
            })
            .unwrap_or_else(|e| Err(format!("o download da coleção falhou: {e}")));
            let _ = tx.send(Msg::Index(epoch, r));
        })
        .is_ok()
}

/// Downloads the pick's song and its mod (when it is not the built-in kit) on a
/// thread. `mod_file` is the collection mod the song resolves to (none for the
/// built-in kit, or a mod the computer's Mods folder has instead). The answer
/// carries `pick` so a stale pick (a skip meanwhile) is ignored. False when the
/// thread could not start.
fn fetch_song(
    tx: Sender<Msg>,
    song: collection::Song,
    mod_file: Option<collection::File>,
    pick: u64,
) -> bool {
    std::thread::Builder::new()
        .name("radio-song".into())
        .stack_size(32 << 20)
        .spawn(move || {
            let answer =
                crate::crash::catch_recoverable(|| download_song(&song, mod_file.as_ref(), pick))
                    .unwrap_or_else(|e| Err((pick, format!("o download da música falhou: {e}"))));
            let _ = tx.send(Msg::Song(answer));
        })
        .is_ok()
}

fn download_song(
    song: &collection::Song,
    mod_file: Option<&collection::File>,
    pick: u64,
) -> Result<ReadySong, (u64, String)> {
    let err = |e: String| (pick, e);
    let dir = cache_dir();
    let song_bytes = download(&song.file, dir.as_deref()).map_err(err)?;
    let mod_path = match mod_file {
        Some(m) => {
            download(m, dir.as_deref()).map_err(err)?;
            dir.map(|d| cache_path(&d, m))
        }
        None => None,
    };
    Ok(ReadySong {
        pick,
        path: song.file.path.clone(),
        song: song_bytes,
        mod_path,
    })
}

/// The pick itself, pure over the index: one random song and the collection
/// mod it resolves to. Runs on the pick thread, never the UI thread: the
/// draw scans every song, and resolving each candidate's mod against the
/// Mods folder on the UI thread froze the APK into an ANR (Elton, 15/12 —
/// `resolve_mod_file` rescanned/reparsed the folder per candidate).
/// `local_names` is the lowercased INFO names the Mods menu already scanned
/// (no file is read here); a song also opens when the index holds a variant
/// of its mod, which the download then brings.
fn pick_song(
    index: &Index,
    style: collection::Style,
    current: Option<&str>,
    r: f64,
    local_names: &HashSet<String>,
) -> Option<(collection::Song, Option<collection::File>)> {
    let mut playable: HashSet<String> = local_names.clone();
    for song in &index.songs {
        if !song.mod_variants.is_empty()
            && let Some(name) = &song.mod_name
        {
            playable.insert(name.to_lowercase());
        }
    }
    let mut lookup = |name: &str| playable.contains(&name.to_lowercase());
    let song = index
        .random_song(Some(&mut lookup), current, style, r)?
        .clone();
    let mod_file = match song.mod_name.as_deref() {
        Some(name) if name != rbm::standard::NAME => {
            index.default_mod(&song).map(|m| m.file.clone())
        }
        _ => None,
    };
    Some((song, mod_file))
}

/// Picks and downloads the next radio song on a thread; the answer carries
/// `pick` so a stale pick is ignored. False when the thread could not start.
fn fetch_pick(
    tx: Sender<Msg>,
    index: Arc<Index>,
    style: collection::Style,
    current: Option<String>,
    r: f64,
    local_names: HashSet<String>,
    pick: u64,
) -> bool {
    std::thread::Builder::new()
        .name("radio-pick".into())
        .stack_size(32 << 20)
        .spawn(move || {
            let answer = crate::crash::catch_recoverable(|| {
                match pick_song(&index, style, current.as_deref(), r, &local_names) {
                    Some((song, mod_file)) => download_song(&song, mod_file.as_ref(), pick),
                    None => Err((
                        pick,
                        match style {
                            collection::Style::All => {
                                "Nenhuma música da coleção pode ser aberta".into()
                            }
                            s => format!("Nenhuma música {} da coleção pode ser aberta", s.name()),
                        },
                    )),
                }
            })
            .unwrap_or_else(|e| Err((pick, format!("o download da música falhou: {e}"))));
            let _ = tx.send(Msg::Song(answer));
        })
        .is_ok()
}

impl crate::app::App {
    /// Options > Radio Mode: turning it on opens a random song of the collection and
    /// plays it; turning it off only stops the picking. Changes are ignored,
    /// never a save prompt (Elton, 15/12).
    pub fn toggle_radio(&mut self) {
        if self.radio.on {
            self.radio_stop();
            return;
        }
        // radio ignores unsaved changes and always moves on (Elton, 15/12)
        self.radio.on = true;
        self.radio.prev = None;
        self.radio.loops = None;
        self.radio.play_due = false;
        self.radio.picked = None;
        match &self.radio.index {
            IndexState::Ready(_) => self.radio_pick(),
            IndexState::Loading => {
                self.status = Some("Radio Mode: the collection is still loading…".into());
            }
            IndexState::Idle | IndexState::Failed => {
                self.radio.index_gen += 1;
                let epoch = self.radio.index_gen;
                self.radio.index = IndexState::Loading;
                self.radio.loading_since = Some(Instant::now());
                self.radio.progress_sec = u64::MAX;
                self.status = Some("Radio Mode: loading the collection…".into());
                if !fetch_index(self.radio.tx.clone(), epoch) {
                    self.radio.index = IndexState::Failed;
                    self.radio.on = false;
                    self.fail("Modo Rádio não pôde começar: não consegui iniciar o download.");
                }
            }
        }
    }

    /// Turns radio mode off, keeping the index (a later turn-on does not fetch it
    /// again) and the song playing.
    fn radio_stop(&mut self) {
        self.radio.on = false;
        self.radio.picked = None;
        self.radio.play_due = false;
        self.radio.prev = None;
        self.radio.loops = None;
        self.status = Some("Radio Mode off".into());
    }

    /// A song opened by hand (or a new song) stops the radio; its own opens do not
    /// go through here.
    pub(crate) fn radio_stop_on_manual_open(&mut self) {
        if self.radio.on {
            self.radio_stop();
        }
    }

    /// The menu bar's skip button ("Next song"): the next random song now, as a
    /// loop-end switch picks it, changes ignored (Elton, 15/12).
    pub fn radio_next(&mut self) {
        if !self.radio.on {
            return;
        }
        self.radio_pick();
    }

    /// File > Open Random from Collection: one random song of the collection, without
    /// radio mode. False when no song can open (the reason is in the status line).
    pub fn open_random(&mut self) -> bool {
        if !matches!(self.radio.index, IndexState::Ready(_)) {
            self.ensure_index();
            return false;
        }
        self.radio_pick_once()
    }

    /// Starts the index fetch when radio mode (or a random open) needs it; the frame
    /// picks when it lands. True when the index is already ready.
    fn ensure_index(&mut self) -> bool {
        match &self.radio.index {
            IndexState::Ready(_) => true,
            IndexState::Loading => {
                self.status =
                    Some("The collection index is still loading; try again in a moment".into());
                false
            }
            IndexState::Idle | IndexState::Failed => {
                self.radio.index_gen += 1;
                let epoch = self.radio.index_gen;
                self.radio.index = IndexState::Loading;
                self.radio.loading_since = Some(Instant::now());
                self.radio.progress_sec = u64::MAX;
                self.status = Some("Loading the collection…".into());
                if !fetch_index(self.radio.tx.clone(), epoch) {
                    self.radio.index = IndexState::Failed;
                    self.fail("A coleção não está disponível: não consegui iniciar o download.");
                }
                false
            }
        }
    }

    /// Picks the next random song (not the one playing) and downloads it; the frame
    /// adopts it when it lands. Nothing when the index is not ready or no song can
    /// open.
    fn radio_pick(&mut self) {
        if !self.radio.on {
            return;
        }
        self.radio_pick_once();
    }

    /// The pick itself, shared by radio mode and File > Open Random from Collection.
    /// True when a download started.
    fn radio_pick_once(&mut self) -> bool {
        let IndexState::Ready(index) = &self.radio.index else {
            return false;
        };
        let index = Arc::clone(index);
        let r = self.radio.rng.next_f64();
        let current = self.radio.current.as_ref().map(|c| c.path.clone());
        // the INFO names the Mods menu already scanned; no file is read for
        // the pick, and the draw itself runs on the pick thread (ANR, 15/12)
        let local_names: HashSet<String> = match &self.mod_list {
            Some(Ok(list)) => list.iter().map(|e| e.name.to_lowercase()).collect(),
            _ => HashSet::new(),
        };
        self.radio.pick += 1;
        let pick = self.radio.pick;
        if self.radio.on {
            self.radio.picked = Some((self.doc_serial, Instant::now()));
            self.radio.play_due = true;
        }
        self.radio.progress_sec = u64::MAX;
        self.status = Some("Radio Mode: escolhendo e baixando a próxima música…".into());
        if !fetch_pick(
            self.radio.tx.clone(),
            index,
            self.radio.style,
            current,
            r,
            local_names,
            pick,
        ) {
            self.radio.picked = None;
            self.radio.play_due = false;
            self.fail("Modo Rádio não pôde começar: não consegui iniciar o download.");
            return false;
        }
        true
    }

    /// File > Open from Collection... (native/APK, like the webapp): list
    /// the GitHub library from the cached index; only the clicked song and
    /// its mod download.
    pub fn open_collection(&mut self) {
        if self.is_plugin() {
            return;
        }
        if matches!(self.radio.index, IndexState::Ready(_)) {
            self.radio.browser_open = true;
        } else {
            self.radio.browser_pending = true;
            self.ensure_index();
        }
    }

    pub(crate) fn collection_browser_ui(&mut self, ctx: &egui::Context) {
        if !self.radio.browser_open {
            return;
        }
        let IndexState::Ready(index) = &self.radio.index else {
            return;
        };
        let index = Arc::clone(index);
        // rows + search text were built on the index fetch thread; a
        // keystroke only matches precomputed haystacks (ANR, 15/12)
        if self.radio.browser_base.is_none() {
            self.radio.browser_base = Some(Arc::new(BrowserBase::of(&index)));
        }
        let base = Arc::clone(self.radio.browser_base.as_ref().unwrap());
        let key = (
            self.radio.browser_search.clone(),
            self.radio.browser_style.clone(),
            self.radio.index_gen,
            index.songs.len(),
        );
        if self
            .radio
            .browser_cache
            .as_ref()
            .is_none_or(|c| c.key != key)
        {
            let query = key.0.trim().to_lowercase();
            let rows: Vec<Arc<CollectionRow>> = base
                .rows
                .iter()
                .filter(|r| {
                    key.1.as_ref().is_none_or(|st| &r.style == st)
                        && search_matches(&r.haystack, &query)
                })
                .cloned()
                .collect();
            self.radio.browser_cache = Some(BrowserCache {
                styles: base.styles.clone(),
                rows: Arc::new(rows),
                key,
            });
        }
        let cache = self.radio.browser_cache.as_ref().unwrap();
        let styles = cache.styles.clone();
        let rows = Arc::clone(&cache.rows);
        let mut open = true;
        let mut chosen: Option<String> = None;
        // Portrait phone (Elton 15/12): the window always fits the
        // screen — search full width, style below it, rows title-first.
        // With adjustResize the content rect shrinks when the keyboard
        // opens, so the window recenters above it.
        let screen = ctx.content_rect();
        let width = (screen.width() - 16.0).clamp(260.0, 560.0);
        let height = (screen.height() - 16.0).clamp(300.0, 560.0);
        let narrow = width < 520.0;
        let row_h = if narrow { 40.0 } else { 34.0 };
        egui::Window::new("Open from Collection")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .constrain(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .fixed_size([width, height])
            .max_width(width)
            .max_height(height)
            .show(ctx, |ui| {
                // content capped at the window width: a long row must
                // wrap, never widen the window off-screen (Elton 18:04)
                ui.set_max_width(width - 24.0);
                ui.label("Buscar:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.radio.browser_search)
                        .desired_width(f32::INFINITY)
                        .hint_text("nome ou pasta; -termo exclui (ex.: -method)"),
                );
                ui.add_space(4.0);
                egui::ComboBox::from_label("Estilo")
                    .width((ui.available_width() - 52.0).max(120.0))
                    .selected_text(self.radio.browser_style.as_deref().unwrap_or("Todos"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.radio.browser_style, None, "Todos");
                        for (style, n) in &styles {
                            ui.selectable_value(
                                &mut self.radio.browser_style,
                                Some(style.clone()),
                                format!("{style} ({n})"),
                            );
                        }
                    });
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} músicas", rows.len()));
                    if (!self.radio.browser_search.is_empty() || self.radio.browser_style.is_some())
                        && ui.button("Limpar").clicked()
                    {
                        self.radio.browser_search.clear();
                        self.radio.browser_style = None;
                    }
                });
                let list_h = (ui.available_height() - 8.0).max(80.0);
                egui::ScrollArea::vertical()
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, rows.len(), |ui, range| {
                        for i in range {
                            let row = &rows[i];
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), row_h),
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                ui.painter().rect_filled(
                                    rect,
                                    3.0,
                                    egui::Color32::from_rgb(0x2a, 0x32, 0x40),
                                );
                            }
                            let clip = ui.painter().with_clip_rect(rect);
                            clip.text(
                                rect.left_top() + egui::vec2(6.0, 3.0),
                                egui::Align2::LEFT_TOP,
                                &row.title,
                                egui::FontId::proportional(14.0),
                                egui::Color32::from_rgb(0xe8, 0xe4, 0xda),
                            );
                            if !row.note.is_empty() {
                                clip.text(
                                    rect.left_top() + egui::vec2(6.0, 21.0),
                                    egui::Align2::LEFT_TOP,
                                    &row.note,
                                    egui::FontId::proportional(11.0),
                                    egui::Color32::from_rgb(0x9a, 0xa3, 0xb2),
                                );
                            }
                            if resp.clicked() {
                                chosen = Some(row.path.clone());
                            }
                        }
                    });
            });
        if !open {
            self.radio.browser_open = false;
        }
        if let Some(path) = chosen {
            self.radio.browser_open = false;
            self.open_collection_song(&path);
        }
    }

    pub fn open_collection_song(&mut self, path: &str) {
        // Elton 16/12: unsaved changes ask Save/Discard/Cancel here too,
        // like File > Open — never an error banner ordering a save first.
        if self.asks_to_save() {
            self.prompt = Some(crate::menu::Then::Collection(path.to_string()));
            return;
        }
        self.open_collection_song_now(path);
    }

    pub(crate) fn open_collection_song_now(&mut self, path: &str) {
        let picked = {
            let IndexState::Ready(index) = &self.radio.index else {
                return;
            };
            let Some(song) = index.songs.iter().find(|s| s.file.path == path).cloned() else {
                return;
            };
            let mod_file = match song.mod_name.as_deref() {
                Some(name) if name != rbm::standard::NAME => {
                    index.default_mod(&song).map(|m| m.file.clone())
                }
                _ => None,
            };
            (song, mod_file)
        };
        self.radio_stop_on_manual_open();
        self.radio.pick += 1;
        let pick = self.radio.pick;
        self.status = Some(format!("Baixando {}…", picked.0.file.name()));
        if !fetch_song(self.radio.tx.clone(), picked.0, picked.1, pick) {
            self.fail("Não consegui iniciar o download da música.");
        }
    }

    /// Each frame: the radio's downloads land, the song radio mode opened plays, and
    /// at the loop end of the song playing the next random one opens, changes
    /// ignored (Elton, 15/12). The web's `web_radio_frame`
    /// (task-338), without the page's address and prompt.
    /// True while a radio download (index or pick) is in flight: the frame
    /// keeps repainting so the progress moves and the answer lands even
    /// when nothing else on the panel moves.
    pub(crate) fn radio_busy(&self) -> bool {
        matches!(self.radio.index, IndexState::Loading) || self.radio.picked.is_some()
    }

    pub(crate) fn radio_frame(&mut self) {
        if self.is_plugin() {
            return;
        }
        // elapsed progress in the status line, once a second: a slow
        // network reads as progress with a known timeout, never as a freeze
        let waiting = self
            .radio
            .loading_since
            .map(|t| ("carregando a coleção", t))
            .or_else(|| {
                self.radio
                    .picked
                    .map(|(_, t)| ("escolhendo e baixando a próxima música", t))
            });
        if let Some((what, since)) = waiting {
            let sec = since.elapsed().as_secs();
            if sec != self.radio.progress_sec {
                self.radio.progress_sec = sec;
                self.status = Some(format!(
                    "Radio Mode: {what}… {sec}s (limite {}s)",
                    PICK_TIMEOUT.as_secs()
                ));
            }
        }
        while let Ok(msg) = self.radio.rx.try_recv() {
            match msg {
                Msg::Index(epoch, r) => {
                    if epoch != self.radio.index_gen {
                        continue;
                    }
                    match r {
                        Ok((index, styles, base)) => {
                            self.radio.browser_base = Some(base);
                            self.radio.browser_cache = None;
                            self.radio.loading_since = None;
                            // the selector offers only the styles with a playable
                            // song (task-340 fix), computed on the fetch thread;
                            // a style picked while the collection was loading
                            // that has none falls back to All, so the radio
                            // never sits on a style with no song to open
                            self.radio.available_styles = styles;
                            if !self.radio.available_styles.contains(&self.radio.style) {
                                let name = self.radio.style.name();
                                self.radio.style = collection::Style::All;
                                self.fail(format!(
                                    "Nenhuma música {name} na coleção: o estilo do Modo Rádio \
                                     voltou para todos os estilos"
                                ));
                            }
                            self.radio.index = IndexState::Ready(index);
                            if std::mem::take(&mut self.radio.browser_pending) {
                                self.radio.browser_open = true;
                            }
                            if self.radio.on {
                                self.radio_pick();
                            }
                        }
                        Err(e) => {
                            self.radio.loading_since = None;
                            self.radio.index = IndexState::Failed;
                            if self.radio.on {
                                self.radio.on = false;
                                self.fail(format!(
                                    "Modo Rádio não pôde começar, a coleção não está \
                                     disponível: {e}"
                                ));
                            } else {
                                self.fail(format!("A coleção não está disponível: {e}"));
                            }
                        }
                    }
                }
                Msg::Song(Ok(ready)) => {
                    if ready.pick != self.radio.pick {
                        continue;
                    }
                    self.adopt_radio(ready);
                }
                Msg::Song(Err((pick, e))) => {
                    if pick != self.radio.pick {
                        continue;
                    }
                    self.radio.picked = None;
                    self.radio.play_due = false;
                    self.fail(format!("Modo Rádio: {e}"));
                }
            }
        }
        if !self.radio.on {
            self.radio.prev = None;
            self.radio.loops = None;
            return;
        }
        if self.radio.seen != self.doc_serial {
            self.radio.seen = self.doc_serial;
            self.radio.picked = None;
            self.radio.loops = None;
            // any song opened while radio mode is on plays at once; not File > New
            // (a new song stops the radio before it opens)
            if self.doc.path.is_some() {
                self.radio.play_due = true;
            }
        } else if self
            .radio
            .picked
            .is_some_and(|(_, t)| t.elapsed() > PICK_TIMEOUT)
        {
            // the pick did not open anything (a failed download, a prompt left open)
            self.radio.picked = None;
            self.radio.play_due = false;
        }
        if self.radio.play_due && self.radio.picked.is_none() {
            // the new song's values are in the panel: a play sent earlier would be undone by
            // the song's own commands
            let ready = self.link.as_mut().is_some_and(|l| {
                let after = l.adopts_after();
                let p = l.player();
                let s = *p.snapshot();
                p.unapplied() == 0 && !s.pending && s.frames > after
            });
            if ready {
                self.radio.play_due = false;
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
        let (playing, looping, song_mode, position, loop_start, loop_end) = (
            t.playing,
            t.looping,
            t.song_mode,
            t.position,
            t.loop_start,
            t.loop_end,
        );
        // the loop end, counted by the engine (task-340): the position test below misses
        // the wrap when the frames are sparse — a phone's screen off, a throttled page —
        // while the audio keeps looping, so the count is the signal that cannot be missed
        let loop_counted = self
            .link
            .as_mut()
            .map(|l| l.player().snapshot().loops)
            .is_some_and(|n| self.radio.loops.replace(n).is_some_and(|prev| n > prev));
        let cur = (self.doc_serial, position, loop_start, loop_end);
        let prev = self.radio.prev.replace(cur);
        let Some(prev) = prev.filter(|p| p.0 == self.doc_serial) else {
            return;
        };
        if !(playing && looping && song_mode)
            || self.radio.picked.is_some()
            || !(loop_counted || collection::loop_wrapped(prev.1, position, loop_start, loop_end))
        {
            return;
        }
        // always the next song, changes ignored (Elton, 15/12)
        self.radio_pick();
    }

    /// Adopts a downloaded radio song: its mod is the downloaded file in the cache
    /// (the built-in kit when the song names it, or the Mods folder's when the song
    /// has no mod in the collection). The status line says what is playing.
    fn adopt_radio(&mut self, ready: ReadySong) {
        let opened = match crate::session::open_bytes(&ready.song, &ready.path) {
            Ok(opened) => opened,
            Err(e) => {
                // never silent: the message says what was received
                // (`session::describe_received`); the next loop end picks
                // another song
                self.fail(e);
                self.radio.picked = None;
                self.radio.play_due = false;
                return;
            }
        };
        let title = opened.source.usri.window_title.clone();
        let title = if title.is_empty() {
            Path::new(&ready.path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| ready.path.clone())
        } else {
            title
        };
        let mod_name = opened.engine.mod_name.clone();
        let forced = ready.mod_path.map(|p| (mod_name.clone(), Kit::Mod(p)));
        // known by its collection file name (title/export), with no
        // save path: Save still goes to Save As
        let display_name = Path::new(&ready.path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        self.adopt_as(None, opened, forced, display_name);
        self.radio.current = Some(Current { path: ready.path });
        self.status = Some(format!("Radio: {title} — {mod_name}"));
    }
}

#[cfg(test)]
mod tests {
    use sha2::Digest;

    use super::*;

    #[test]
    fn browser_rows_precompute_search_and_note() {
        let mut index = Index::default();
        index.songs.push(collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: "songs/Acid/Minha Musica.rbs".into(),
                size: None,
                sha256: None,
                raw_base: None,
            },
            error: None,
            title: Some("Minha Música".into()),
            mod_name: None,
            mod_variants: Vec::new(),
            style: Some("Acid".into()),
            play: None,
        });
        let base = BrowserBase::of(&index);
        assert_eq!(base.rows.len(), 1);
        assert_eq!(base.rows[0].note, "Acid");
        assert!(base.rows[0].haystack.contains("minha música"));
        assert!(base.rows[0].haystack.contains("songs/acid/"));
        assert_eq!(base.styles, vec![("Acid".to_string(), 1)]);
    }

    #[test]
    fn the_browser_search_excludes_minus_terms() {
        let method = "detroit songs/techno/methodinthemadness-detroit.rbs";
        let meho = "bass songs/techno/meho-bass.rbs";
        let mine = "atomic cannon songs/elton matic/atomic cannon.rbs";
        let other = "acid rain songs/acid/acid rain.rbs";
        // plain text still matches as a substring, empty matches all
        assert!(search_matches(other, "acid rain"));
        assert!(search_matches(method, ""));
        // exclusions alone list everything but the named artists
        let q = "-method -meho -elton";
        assert!(!search_matches(method, q));
        assert!(!search_matches(meho, q));
        assert!(!search_matches(mine, q));
        assert!(search_matches(other, q));
        // positive text and exclusion combine; a lone minus is ignored
        assert!(search_matches(other, "acid -method"));
        assert!(!search_matches(method, "detroit -method"));
        assert!(search_matches(other, "-"));
    }

    #[test]
    fn the_generator_stays_in_range_and_differs() {
        let mut r = Rng::from_seed(42);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..1000 {
            let v = r.next_f64();
            assert!((0.0..1.0).contains(&v), "{v}");
            seen.insert(v.to_bits());
        }
        assert!(seen.len() > 900);
        // the same seed gives the same numbers
        let mut a = Rng::from_seed(7);
        let mut b = Rng::from_seed(7);
        for _ in 0..10 {
            assert_eq!(a.next_f64().to_bits(), b.next_f64().to_bits());
        }
    }

    #[test]
    fn the_cache_names_files_by_hash_and_prunes_the_oldest() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let file = |path: &str| collection::File {
            repo: "rb-songs".into(),
            path: path.into(),
            size: Some(3),
            sha256: Some(sha2::Sha256::digest(b"abc").into()),
            raw_base: None,
        };
        let f = file("songs/a.rbs");
        // a file the index cannot check is never read back
        std::fs::write(cache_path(dir, &f), b"abc").unwrap();
        assert_eq!(read_cached(dir, &f).unwrap(), b"abc");
        std::fs::write(cache_path(dir, &f), b"abd").unwrap();
        assert!(read_cached(dir, &f).is_none());
        // the name carries the hash and the extension
        assert!(
            cache_path(dir, &f)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".rbs")
        );
        // over the cap the oldest goes first
        let big = vec![0u8; 100];
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            let p = dir.join(name);
            std::fs::write(&p, &big).unwrap();
            let t = SystemTime::now() - Duration::from_secs(30 - i as u64 * 10);
            std::fs::File::options()
                .write(true)
                .open(&p)
                .unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(t))
                .unwrap();
        }
        prune(dir, 250);
        assert!(!dir.join("a").exists());
        assert!(dir.join("b").exists() && dir.join("c").exists());
        // store_cached writes and prunes
        store_cached(dir, &f, b"abc").unwrap();
        assert_eq!(read_cached(dir, &f).unwrap(), b"abc");
    }

    /// The pick runs off the UI thread over names only (ANR, 15/12): a song
    /// opens by a locally scanned mod name or by an index variant of its
    /// mod, and by nothing else.
    #[test]
    fn the_pick_uses_names_not_the_mods_folder() {
        let song = |name: &str, mod_name: &str, variants: Vec<usize>| collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: format!("songs/{name}.rbs"),
                size: Some(1),
                sha256: Some([name.len() as u8; 32]),
                raw_base: None,
            },
            error: None,
            title: None,
            mod_name: Some(mod_name.into()),
            mod_variants: variants,
            style: Some("techno".into()),
            play: Some(collection::PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        };
        let mut index = Index::default();
        index.mods.push(collection::Mod {
            file: collection::File {
                repo: "rb-mods".into(),
                path: "mods/variant.rbm".into(),
                size: Some(1),
                sha256: Some([9; 32]),
                raw_base: None,
            },
            name: Some("Variant Mod".into()),
            recrypted: true,
            error: None,
            style: None,
        });
        index.songs.push(song("local", "Local Mod", vec![]));
        index.songs.push(song("variant", "Variant Mod", vec![0]));
        index.songs.push(song("missing", "Missing Mod", vec![]));
        let local: HashSet<String> = ["local mod".to_string()].into();
        // every draw lands on the local or the variant song, never missing
        for i in 0..20 {
            let (picked, _) = pick_song(
                &index,
                collection::Style::Techno,
                None,
                i as f64 / 20.0,
                &local,
            )
            .unwrap();
            assert_ne!(picked.file.path, "songs/missing.rbs");
        }
        // without the local name and without variants nothing opens
        index.songs.retain(|s| s.file.path != "songs/variant.rbs");
        assert!(
            pick_song(
                &index,
                collection::Style::Techno,
                None,
                0.5,
                &HashSet::new()
            )
            .is_none()
        );
    }

    /// The pick respects the style filter (task-340): the filter reads the
    /// catalog style, so the three test songs are House, House and Techno by
    /// their catalog style (not by tempo), and no Hard Techno pick exists
    /// among them; a song with no catalog style is picked only by `All`.
    #[test]
    fn the_pick_respects_the_style_filter() {
        let styled = |name: &str, style: Option<&str>| collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: format!("songs/{name}.rbs"),
                size: Some(1),
                sha256: Some([0; 32]),
                raw_base: None,
            },
            error: None,
            title: None,
            mod_name: Some(rbm::standard::NAME.into()),
            mod_variants: vec![],
            style: style.map(str::to_string),
            play: Some(collection::PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        };
        let mut index = Index::default();
        index.songs.push(styled("a", Some("house")));
        index.songs.push(styled("b", Some("house")));
        index.songs.push(styled("c", Some("techno")));
        index.songs.push(styled("d", Some("sem estilo")));
        assert!(
            index
                .random_song(None, None, collection::Style::House, 0.5)
                .is_some()
        );
        assert!(
            index
                .random_song(None, None, collection::Style::Techno, 0.5)
                .is_some()
        );
        assert!(
            index
                .random_song(None, None, collection::Style::HardTechno, 0.5)
                .is_none()
        );
        // only the song with no catalog style: House finds nothing, All finds it
        let mut index = Index::default();
        index.songs.push(styled("d", Some("sem estilo")));
        assert!(
            index
                .random_song(None, None, collection::Style::House, 0.5)
                .is_none()
        );
        assert!(
            index
                .random_song(None, None, collection::Style::All, 0.5)
                .is_some()
        );
    }

    /// The style falls back to All when the index lands and it has no playable
    /// song (task-340 fix): a style picked while the collection was loading
    /// never leaves the radio with nothing to open, so Next always has a song.
    #[test]
    fn the_style_falls_back_when_the_index_has_none_of_it() {
        use std::sync::Arc;

        use orb_engine::tables::Tables;

        // the index holds one Techno song: Acid Techno has none
        let mut index = Index::default();
        index.songs.push(collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: "songs/techno.rbs".into(),
                size: Some(1),
                sha256: Some([0; 32]),
                raw_base: None,
            },
            error: None,
            title: None,
            mod_name: Some(rbm::standard::NAME.into()),
            mod_variants: vec![],
            style: Some("techno".into()),
            play: Some(collection::PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        });
        let samples = Some(rbm::standard::builtin_samples());
        let (link, _audio) = crate::link::Link::new(Arc::new(Tables::new()), samples);
        let panel = crate::model::Panel::new();
        let mut app = crate::app::App::with_link(panel, link, None);
        // the style was picked while the collection was loading (epoch 0: the
        // index was never fetched)
        app.radio.style = collection::Style::AcidTechno;
        let styles = index.radio_styles();
        let base = Arc::new(BrowserBase::of(&index));
        app.radio
            .tx
            .send(Msg::Index(0, Ok((Arc::new(index), styles, base))))
            .unwrap();
        app.radio_frame();
        assert_eq!(app.radio.style, collection::Style::All);
        assert_eq!(
            app.radio.available_styles,
            vec![collection::Style::All, collection::Style::Techno]
        );
        assert!(
            app.errors.iter().any(|s| s.contains("Acid Techno")),
            "the banner names the style: {:?}",
            app.errors
        );
    }

    /// The loop end advances the radio even when the frames are sparse (task-340): the
    /// engine wraps while no frame runs, and the counted loops are the signal that the
    /// next song opens and plays. The position test alone cannot fire here: the last
    /// frame before the silence saw the position early in the loop, far from the last
    /// bar.
    #[test]
    fn the_radio_advances_on_sparse_frames() {
        use std::sync::Arc;

        use orb_engine::tables::Tables;
        use orb_player::{Audio, CALL_FRAMES};

        /// Calm with a 2-bar loop (4 s at 120 BPM), song mode, the loop on.
        fn looped(data: &[u8]) -> Vec<u8> {
            let mut song = rbs::Song::parse(data).unwrap();
            song.glob.song_mode = 1;
            song.glob.loop_on = 1;
            song.glob.loop_start = 0;
            song.glob.loop_end = 1536;
            song.glob.tempo = 120_000;
            song.write().unwrap()
        }

        fn calls(audio: &mut Audio, n: usize) {
            let mut out = vec![0i16; 2 * CALL_FRAMES];
            for _ in 0..n {
                audio.render_i16(&mut out);
            }
        }

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let calm = std::fs::read(root.join("tests/songs/shipped/Calm.rbs")).unwrap();
        let a = looped(&calm);
        let b = a.clone();

        let samples = Some(rbm::standard::builtin_samples());
        let (mut link, mut audio) =
            crate::link::Link::new(Arc::new(Tables::new()), samples.clone());
        let mut panel = crate::model::Panel::new();
        let opened = crate::session::open_bytes(&a, "songs/a.rbs").unwrap();
        link.load(&opened.engine, samples, &mut panel).unwrap();
        let mut app = crate::app::App::with_link(panel, link, None);
        app.audio_health = Some(orb_player::output::Health::started());

        // the index holds only B: the next song. Its download fails fast (a refused
        // address): the test answers the pick itself, as the download thread would.
        let mut index = Index::default();
        index.songs.push(collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: "songs/b.rbs".into(),
                size: Some(b.len() as u64),
                sha256: Some(sha2::Sha256::digest(&b).into()),
                raw_base: Some("http://127.0.0.1:9/".into()),
            },
            error: None,
            title: None,
            mod_name: Some(rbm::standard::NAME.into()),
            mod_variants: vec![],
            style: None,
            play: Some(collection::PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        });
        app.radio.index = IndexState::Ready(Arc::new(index));
        app.radio.on = true;
        app.radio.seen = app.doc_serial;
        app.radio.prev = None;
        app.radio.loops = None;

        // play A: a few calls put the position early in the loop, and the first frame
        // reads loops == 0
        app.panel.press("transport.play", 0.0);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        calls(&mut audio, 5);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        app.radio_frame();
        assert!(app.panel.transport.playing);
        assert_eq!(app.radio.loops, Some(0));
        let early = app.panel.transport.position;
        assert!(early < 768, "early in the loop: {early}");

        // the screen off: 7 s of audio, a whole loop end, with no frame at all
        calls(&mut audio, 300);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        assert_eq!(app.radio.loops, Some(0), "no frame read the wrap yet");
        app.radio_frame();
        assert!(
            app.radio.picked.is_some(),
            "the wrap was counted, a pick issued"
        );
        assert_eq!(app.radio.pick, 1);

        // the download thread's answer (a refused fetch) is spent, so it cannot undo
        // the adoption below; then the test answers the pick as the thread would
        let _ = app.radio.rx.recv_timeout(std::time::Duration::from_secs(2));
        app.radio
            .tx
            .send(Msg::Song(Ok(ReadySong {
                pick: app.radio.pick,
                path: "songs/b.rbs".into(),
                song: b,
                mod_path: None,
            })))
            .unwrap();
        app.radio_frame();
        // the radio tracks the current song's collection path itself (radio.current);
        // the document has no local path (the song came from bytes, not a file)
        assert!(
            app.radio
                .current
                .as_ref()
                .is_some_and(|c| c.path.ends_with("b.rbs")),
            "B opened: {:?}",
            app.radio.current.as_ref().map(|c| &c.path)
        );
        for _ in 0..200 {
            calls(&mut audio, 2);
            app.link.as_mut().unwrap().sync(&mut app.panel);
            app.radio_frame();
            if app.panel.transport.playing {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.panel.transport.playing, "the next song plays");
    }

    /// The song ends (its loop wraps) after the style was switched: the radio
    /// advances by itself to a song of the NEW style, and it plays. The
    /// advance and the Next button share the pick, so a style with no song
    /// broke both; with a style that has songs, the loop-end pick opens the
    /// next song of that style.
    #[test]
    fn the_radio_advances_to_the_new_style_when_the_song_ends() {
        use std::sync::Arc;

        use orb_engine::tables::Tables;
        use orb_player::{Audio, CALL_FRAMES};

        /// Calm with a 2-bar loop (4 s at 120 BPM), song mode, the loop on.
        fn looped(data: &[u8]) -> Vec<u8> {
            let mut song = rbs::Song::parse(data).unwrap();
            song.glob.song_mode = 1;
            song.glob.loop_on = 1;
            song.glob.loop_start = 0;
            song.glob.loop_end = 1536;
            song.glob.tempo = 120_000;
            song.write().unwrap()
        }

        fn calls(audio: &mut Audio, n: usize) {
            let mut out = vec![0i16; 2 * CALL_FRAMES];
            for _ in 0..n {
                audio.render_i16(&mut out);
            }
        }

        fn index_song(path: &str, style: &str, bytes: &[u8]) -> collection::Song {
            collection::Song {
                file: collection::File {
                    repo: "rb-songs".into(),
                    path: path.into(),
                    size: Some(bytes.len() as u64),
                    sha256: Some(sha2::Sha256::digest(bytes).into()),
                    raw_base: Some("http://127.0.0.1:9/".into()),
                },
                error: None,
                title: None,
                mod_name: Some(rbm::standard::NAME.into()),
                mod_variants: vec![],
                style: Some(style.into()),
                play: Some(collection::PlayFacts {
                    song_mode: true,
                    loop_on: true,
                    loop_bars: 60,
                    tempo_bpm: 120.0,
                }),
            }
        }

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let calm = std::fs::read(root.join("tests/songs/shipped/Calm.rbs")).unwrap();
        let a = looped(&calm);
        let b = a.clone();

        let samples = Some(rbm::standard::builtin_samples());
        let (mut link, mut audio) =
            crate::link::Link::new(Arc::new(Tables::new()), samples.clone());
        let mut panel = crate::model::Panel::new();
        let opened = crate::session::open_bytes(&a, "songs/a.rbs").unwrap();
        link.load(&opened.engine, samples, &mut panel).unwrap();
        let mut app = crate::app::App::with_link(panel, link, None);
        app.audio_health = Some(orb_player::output::Health::started());

        // the index holds A (Techno) and B (Acid): the style was switched to
        // Acid, so the loop-end pick can only open B
        let mut index = Index::default();
        index.songs.push(index_song("songs/a.rbs", "techno", &a));
        index.songs.push(index_song("songs/b.rbs", "acid", &b));
        app.radio.index = IndexState::Ready(Arc::new(index));
        app.radio.on = true;
        app.radio.seen = app.doc_serial;
        app.radio.prev = None;
        app.radio.loops = None;
        // the style was switched (Radio Style menu) while A was playing
        app.set_radio_style(collection::Style::Acid);

        // play A: a few calls put the position early in the loop, and the first frame
        // reads loops == 0
        app.panel.press("transport.play", 0.0);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        calls(&mut audio, 5);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        app.radio_frame();
        assert!(app.panel.transport.playing);
        assert_eq!(app.radio.loops, Some(0));

        // the song ends: 7 s of audio, a whole loop end, with no frame at all
        calls(&mut audio, 300);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        app.radio_frame();
        assert!(app.radio.picked.is_some(), "the song ended, a pick issued");
        assert_eq!(app.radio.pick, 1);

        // the download thread's answer (a refused fetch) is spent, so it cannot undo
        // the adoption below; then the test answers the pick as the thread would
        let _ = app.radio.rx.recv_timeout(std::time::Duration::from_secs(2));
        app.radio
            .tx
            .send(Msg::Song(Ok(ReadySong {
                pick: app.radio.pick,
                path: "songs/b.rbs".into(),
                song: b,
                mod_path: None,
            })))
            .unwrap();
        app.radio_frame();
        // the next song is B, of the new style (Acid), not A again
        assert!(
            app.radio
                .current
                .as_ref()
                .is_some_and(|c| c.path.ends_with("b.rbs")),
            "B opened: {:?}",
            app.radio.current.as_ref().map(|c| &c.path)
        );
        for _ in 0..200 {
            calls(&mut audio, 2);
            app.link.as_mut().unwrap().sync(&mut app.panel);
            app.radio_frame();
            if app.panel.transport.playing {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(app.panel.transport.playing, "the next song plays");
    }

    #[test]
    fn the_pick_never_repeats_the_song_playing() {
        let mut index = Index::default();
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            index.songs.push(collection::Song {
                file: collection::File {
                    repo: "rb-songs".into(),
                    path: format!("songs/{name}.rbs"),
                    size: Some(1),
                    // distinct hashes: the draw dedupes by SHA-256
                    sha256: Some([i as u8 + 1; 32]),
                    raw_base: None,
                },
                error: None,
                title: None,
                mod_name: Some(rbm::standard::NAME.into()),
                mod_variants: vec![],
                style: None,
                play: Some(collection::PlayFacts {
                    song_mode: true,
                    loop_on: true,
                    loop_bars: 60,
                    tempo_bpm: 120.0,
                }),
            });
        }
        let mut rng = Rng::from_seed(1);
        let mut last: Option<String> = None;
        for _ in 0..50 {
            let s = index
                .random_song(
                    None,
                    last.as_deref(),
                    collection::Style::All,
                    rng.next_f64(),
                )
                .unwrap();
            assert_ne!(Some(&s.file.path), last.as_ref());
            last = Some(s.file.path.clone());
        }
    }
}
