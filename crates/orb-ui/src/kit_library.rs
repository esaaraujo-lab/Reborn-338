//! The 707 kit library (Elton, 13/12): many kits hosted on GitHub, listed
//! in the kit bar and downloaded by themselves when chosen. The index is
//! `kits/index.json` of the `reborn-338-samples` repository
//! (`{"format":"reborn-707-kit-index","version":1,"kits":[...]}`); each kit
//! carries its 11 lanes (BD SD LT MT HT RS CP CH OH CC RC) and its four
//! alternate samples (`alt`: BD/SD/RS/CP -> BD2/SD2/RS2/CP2, the ALT
//! step's sound) with the file
//! (relative to the repository root), its SHA-256 and size, and optionally
//! the style, BPM, root note and Camelot code (`"camelot":"8A"`, Elton
//! 13/12 16:50 — per kit and per tuned sample; both optional, an index
//! without them parses the same). A new kit in the repository appears in
//! every installed app on the next opening — the program never changes.
//!
//! The catalog is process-wide (one list for the standalone, the web page,
//! each Live PA instance and every plugin editor in the process): the
//! embedded kits, then the remote ones, then "User". The index downloads
//! in the background at the first frame ([`ensure_index`]); the cached copy
//! lists first, so offline the cached kits and the embedded ones work.
//! Choosing a remote kit downloads its 11 lanes and 4 alternates
//! ([`request_kit`]), each
//! verified by SHA-256 (and size, and decodable) before it is cached or
//! applied; the caller polls [`poll_kit`] and applies the samples only on
//! success, so a network error leaves the lanes as they are. The kit name
//! persists as before (SMPL/settings) and a reopened song already carries
//! the samples in its SMPL chunk — no download to reopen.
//!
//! Cache: native `~/.cache/reborn-338/kits` (the controller library's
//! pattern, `controllers::cache_dir`); web the Cache API (keyed by
//! SHA-256) plus the index in `localStorage`, memory when the browser has
//! no Cache API. Developer overrides: `ORB_KIT_INDEX_URL`,
//! `ORB_KIT_CACHE_DIR`, `ORB_KIT_LIBRARY=off` (no background index).

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use sha2::{Digest, Sha256};

use crate::model::{SAMPLE_TOTAL_CAP, SAMPLER_KITS, SampleRef};

/// The kit index on GitHub (raw). Lane files are relative to the
/// repository root: this URL without `/kits/index.json`.
pub const INDEX_URL: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/kits/index.json";

/// The 11 lanes, in panel order.
pub const LANE_CODES: [&str; 11] = [
    "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
];

/// The alternate samples' index keys, in alt order: the `alt` object's
/// BD/SD/RS/CP entries hold the BD2/SD2/RS2/CP2 files.
pub const ALT_CODES: [&str; 4] = ["BD", "SD", "RS", "CP"];

/// One lane file of a remote kit, as the index names it.
#[derive(Clone, Debug, PartialEq)]
pub struct LaneFile {
    /// The panel lane, 0..=10.
    pub lane: usize,
    /// The lane code (`BD`..`RC`).
    pub code: String,
    /// The file, relative to the repository root (`kits/<id>/BD.aif`).
    pub file: String,
    pub sha256: String,
    pub size: u64,
    /// The tuned sample's note / Camelot code, when the index carries them.
    pub note: Option<String>,
    pub camelot: Option<String>,
}

/// One remote kit of the index.
#[derive(Clone, Debug, PartialEq)]
pub struct RemoteKit {
    pub id: String,
    pub name: String,
    pub style: Option<String>,
    pub bpm: Option<f64>,
    pub root_note: Option<String>,
    /// The kit's Camelot code (`8A`), when the index carries it.
    pub camelot: Option<String>,
    /// The 11 lanes, in panel order.
    pub lanes: Vec<LaneFile>,
    /// The 4 alternate samples, in alt order; empty for a kit of an
    /// index from before the alternates (its ALT steps stay strong).
    pub alt: Vec<LaneFile>,
}

impl RemoteKit {
    /// The kit list's label: the name, then the Camelot code, style and
    /// root note when present and not already in the name
    /// (`Hard Techno 8A 01 · Hard Techno · F`).
    pub fn label(&self) -> String {
        let mut label = self.name.clone();
        // the index's style is a slug (`hard-techno`): shown as words
        let style = self.style.as_ref().map(|s| {
            s.split('-')
                .map(|w| {
                    let mut c = w.chars();
                    match c.next() {
                        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        });
        for extra in [&self.camelot, &style, &self.root_note]
            .into_iter()
            .flatten()
        {
            if !extra.is_empty() && !label.to_lowercase().contains(&extra.to_lowercase()) {
                label.push_str(" · ");
                label.push_str(extra);
            }
        }
        label
    }

    fn total_size(&self) -> u64 {
        self.lanes
            .iter()
            .chain(self.alt.iter())
            .map(|l| l.size)
            .sum()
    }
}

/// What a kit of the catalog is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitKind {
    Embedded,
    Remote,
    User,
}

/// One row of the kit bar's catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct KitEntry {
    pub name: String,
    pub label: String,
    pub kind: KitKind,
}

/// A downloaded kit, ready to apply: (lane, sample) for the 11 lanes
/// and (alt slot, sample) for the alternate samples.
pub struct KitDownload {
    pub name: String,
    pub samples: Vec<(usize, SampleRef)>,
    pub alt_samples: Vec<(usize, SampleRef)>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A safe repository-relative path: no scheme, no absolute, no `..`.
fn safe_rel_path(file: &str) -> bool {
    !file.is_empty()
        && !file.starts_with('/')
        && !file.contains("://")
        && !file.contains('\\')
        && file
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

/// A safe cache path component (a kit id).
fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !id.starts_with('.')
}

fn str_field(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// One lane entry of the index, checked: a safe path, a SHA-256, a size.
fn lane_file(l: &serde_json::Value, lane: usize, code: &str) -> Option<LaneFile> {
    let (file, sha256, size) = (
        str_field(l, "file")?,
        str_field(l, "sha256")?,
        l.get("size").and_then(|s| s.as_u64())?,
    );
    if !safe_rel_path(&file)
        || sha256.len() != 64
        || !sha256.chars().all(|c| c.is_ascii_hexdigit())
        || size == 0
    {
        return None;
    }
    Some(LaneFile {
        lane,
        code: code.to_string(),
        file,
        sha256: sha256.to_ascii_lowercase(),
        size,
        note: str_field(l, "note"),
        camelot: str_field(l, "camelot"),
    })
}

/// Parse the index. Tolerant: unknown fields (the per-lane tuning, the
/// credits, ...) are ignored and every metadata field is optional;
/// a kit is listed only whole — all 11 lanes, each with a safe path, a
/// SHA-256 and a size, the kit inside the SMPL cap — and never under a
/// name the embedded kits or "User" already own (the name is the kit's
/// identity in the song). The `alt` alternates are whole or absent: an
/// index from before them lists the kit with no alternates, an `alt`
/// that is present but incomplete or unsafe drops the kit.
pub fn parse_index(text: &str) -> Result<Vec<RemoteKit>, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("índice de kits inválido: {e}"))?;
    if root.get("format").and_then(|f| f.as_str()) != Some("reborn-707-kit-index") {
        return Err("índice de kits: formato desconhecido".into());
    }
    if root.get("version").and_then(|v| v.as_u64()) != Some(1) {
        return Err("índice de kits: versão desconhecida".into());
    }
    let kits = root
        .get("kits")
        .and_then(|k| k.as_array())
        .ok_or("índice de kits: sem a lista de kits")?;
    let mut out: Vec<RemoteKit> = Vec::new();
    for k in kits {
        let (Some(id), Some(name)) = (str_field(k, "id"), str_field(k, "name")) else {
            continue;
        };
        if !safe_id(&id)
            || SAMPLER_KITS.contains(&name.as_str())
            || out.iter().any(|r: &RemoteKit| r.id == id || r.name == name)
        {
            continue;
        }
        let Some(lanes) = k.get("lanes").and_then(|l| l.as_object()) else {
            continue;
        };
        let mut files: Vec<LaneFile> = Vec::with_capacity(11);
        for (lane, code) in LANE_CODES.iter().enumerate() {
            let Some(f) = lanes.get(*code).and_then(|l| lane_file(l, lane, code)) else {
                break;
            };
            files.push(f);
        }
        if files.len() != 11 {
            continue;
        }
        // the alternates: absent (an old index) is a kit with none;
        // present must be the whole four, checked like the lanes
        let mut alt: Vec<LaneFile> = Vec::with_capacity(4);
        if let Some(alt_obj) = k.get("alt") {
            let Some(alt_obj) = alt_obj.as_object() else {
                continue;
            };
            for (slot, code) in ALT_CODES.iter().enumerate() {
                let Some(f) = alt_obj
                    .get(*code)
                    .and_then(|l| lane_file(l, slot, &format!("{code}2")))
                else {
                    break;
                };
                alt.push(f);
            }
            if alt.len() != 4 {
                continue;
            }
        }
        let kit = RemoteKit {
            id,
            name,
            style: str_field(k, "style"),
            bpm: k.get("bpm").and_then(|b| b.as_f64()),
            root_note: str_field(k, "root_note"),
            camelot: str_field(k, "camelot"),
            lanes: files,
            alt,
        };
        if kit.total_size() <= SAMPLE_TOTAL_CAP as u64 {
            out.push(kit);
        }
    }
    Ok(out)
}

/// The catalog for a remote list: embedded, remote, "User" last.
pub fn catalog_with(remote: &[RemoteKit]) -> Vec<KitEntry> {
    let mut out: Vec<KitEntry> = SAMPLER_KITS[..SAMPLER_KITS.len() - 1]
        .iter()
        .map(|name| KitEntry {
            name: (*name).to_string(),
            label: (*name).to_string(),
            kind: KitKind::Embedded,
        })
        .collect();
    out.extend(remote.iter().map(|k| KitEntry {
        name: k.name.clone(),
        label: k.label(),
        kind: KitKind::Remote,
    }));
    out.push(KitEntry {
        name: "User".to_string(),
        label: "User".to_string(),
        kind: KitKind::User,
    });
    out
}

/// The repository base of an index URL (the index without
/// `/kits/index.json`; any trailing `index.json` directory is dropped one
/// level more when the layout is the contracted one).
pub fn base_of(index_url: &str) -> String {
    let dir = index_url
        .rsplit_once('/')
        .map(|(d, _)| d)
        .unwrap_or(index_url);
    dir.strip_suffix("/kits").unwrap_or(dir).to_string()
}

/// Check downloaded lane bytes against the index (size + SHA-256) and
/// that they decode: nothing unverified is cached or applied.
fn check_lane(lane: &LaneFile, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 != lane.size {
        return Err(format!(
            "{}: tamanho {} diferente do índice ({})",
            lane.code,
            bytes.len(),
            lane.size
        ));
    }
    let hash = sha256_hex(bytes);
    if hash != lane.sha256 {
        return Err(format!("{}: SHA-256 não confere com o índice", lane.code));
    }
    orb_engine::studio::audio_file::Wave::decode(bytes)
        .map_err(|e| format!("{}: sample não decodifica ({e})", lane.code))?;
    Ok(())
}

fn lane_sample(lane: &LaneFile, bytes: Vec<u8>) -> (usize, SampleRef) {
    let name = lane
        .file
        .rsplit('/')
        .next()
        .unwrap_or(&lane.code)
        .to_string();
    let format = name
        .rsplit('.')
        .next()
        .unwrap_or("wav")
        .to_ascii_lowercase();
    (
        lane.lane,
        SampleRef {
            name,
            format,
            bytes: Arc::new(bytes),
        },
    )
}

// ---- the process-wide library ------------------------------------------------

#[derive(Default)]
struct State {
    remote: Vec<RemoteKit>,
    index_started: bool,
    /// The index answered (a list, or an error): a kit name the catalog
    /// does not hold is then really absent, not still downloading.
    index_loaded: bool,
    index_error: Option<String>,
    /// The built catalog, rebuilt only when the remote list changes:
    /// rebuilding it per frame while the list is open froze the phone.
    cached_catalog: Option<Arc<Vec<KitEntry>>>,
    next_token: u64,
    results: HashMap<u64, Result<KitDownload, String>>,
    /// The web's in-memory lane cache (SHA-256 -> bytes), for browsers
    /// without the Cache API and as its front.
    #[cfg(target_arch = "wasm32")]
    memory: HashMap<String, Vec<u8>>,
}

fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(State::default()))
}

fn read_state<T>(f: impl FnOnce(&State) -> T) -> T {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    f(&s)
}

fn write_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    f(&mut s)
}

/// The kit bar's catalog now: embedded + remote (cached or downloaded) +
/// "User".
pub fn catalog() -> Arc<Vec<KitEntry>> {
    write_state(|s| {
        if let Some(cached) = &s.cached_catalog {
            return Arc::clone(cached);
        }
        let built = Arc::new(catalog_with(&s.remote));
        s.cached_catalog = Some(Arc::clone(&built));
        built
    })
}

/// The remote kit of that name, if the index lists it.
pub fn remote_by_name(name: &str) -> Option<RemoteKit> {
    read_state(|s| s.remote.iter().find(|k| k.name == name).cloned())
}

/// Why the index could not be read, when it could not (the catalog then
/// holds the embedded kits and whatever the cache had).
pub fn index_error() -> Option<String> {
    read_state(|s| s.index_error.clone())
}

fn index_url() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(url) = std::env::var("ORB_KIT_INDEX_URL")
        && !url.is_empty()
    {
        return url;
    }
    INDEX_URL.to_string()
}

fn library_off() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("ORB_KIT_LIBRARY").is_ok_and(|v| v == "off") {
        return true;
    }
    false
}

/// Start the background index download, once per process: the cached
/// index lists immediately, the fresh one replaces it when it lands.
/// Called at the first frame of every app that shows the kit bar.
pub fn ensure_index() {
    if library_off() {
        return;
    }
    let start = write_state(|s| {
        if s.index_started {
            false
        } else {
            s.index_started = true;
            true
        }
    });
    if !start {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    native::load_index(index_url());
    #[cfg(target_arch = "wasm32")]
    web::load_index(index_url());
}

fn publish_index(remote: Vec<RemoteKit>) {
    write_state(|s| {
        s.remote = remote;
        s.cached_catalog = None;
        s.index_error = None;
        s.index_loaded = true;
    });
}

/// Whether the kit index has answered (list or error): the restore of a
/// saved kit waits for it before giving up on a name.
pub fn index_loaded() -> bool {
    read_state(|s| s.index_loaded)
}

fn publish_index_error(error: String) {
    write_state(|s| {
        s.index_loaded = true;
        // a cached list stays; the error only explains a short catalog
        if s.remote.is_empty() {
            s.index_error = Some(error);
        }
    });
}

/// Download a remote kit by name in the background; the token polls
/// [`poll_kit`]. `None` when the name is not a remote kit.
pub fn request_kit(name: &str) -> Option<u64> {
    let kit = remote_by_name(name)?;
    let token = write_state(|s| {
        s.next_token += 1;
        s.next_token
    });
    #[cfg(not(target_arch = "wasm32"))]
    native::download_kit(token, kit, index_url());
    #[cfg(target_arch = "wasm32")]
    web::download_kit(token, kit, index_url());
    Some(token)
}

/// A requested kit's answer, once it lands (taken: poll once true).
pub fn poll_kit(token: u64) -> Option<Result<KitDownload, String>> {
    write_state(|s| s.results.remove(&token))
}

fn publish_result(token: u64, result: Result<KitDownload, String>) {
    write_state(|s| {
        s.results.insert(token, result);
    });
}

// ---- native: ureq + the disk cache -------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::*;

    /// Where the index and the kits cache: `~/.cache/reborn-338/kits`
    /// (the controller library's pattern), `ORB_KIT_CACHE_DIR` for tests.
    pub fn cache_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("ORB_KIT_CACHE_DIR")
            && !dir.is_empty()
        {
            return PathBuf::from(dir);
        }
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("reborn-338").join("kits")
    }

    fn get(url: &str) -> Result<Vec<u8>, String> {
        // Retried like the collection download (radio::fetch): a transient
        // network error must not lose the index or a lane (15/12).
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .into();
        let mut last = String::new();
        // download_urls orders by ref: a branch raw first, a commit jsDelivr first (21/12/2026)
        for (i, url) in crate::collection::download_urls(url).iter().enumerate() {
            for attempt in 0..2 {
                if i + attempt > 0 {
                    std::thread::sleep(Duration::from_millis(400 * (i + attempt) as u64));
                }
                match agent.get(url.as_str()).call() {
                    Ok(mut resp) => match resp.body_mut().read_to_vec() {
                        Ok(bytes) => return Ok(bytes),
                        Err(e) => last = format!("GET {url}: {e}"),
                    },
                    Err(e) => last = format!("GET {url}: {e}"),
                }
            }
        }
        Err(last)
    }

    /// The index: the cached copy lists at once, the fresh download
    /// replaces it (and the cache) when it lands; offline the cached
    /// list stands.
    pub fn load_index(url: String) {
        let spawned = std::thread::Builder::new()
            .name("kit-library-index".into())
            .spawn(move || {
                let cache = cache_dir();
                if let Ok(text) = std::fs::read_to_string(cache.join("index.json"))
                    && let Ok(remote) = parse_index(&text)
                {
                    publish_index(remote);
                }
                match get(&url).and_then(|bytes| {
                    let text = String::from_utf8(bytes.clone())
                        .map_err(|e| format!("o índice de kits não é UTF-8: {e}"))?;
                    parse_index(&text).map(|remote| (bytes, remote))
                }) {
                    Ok((bytes, remote)) => {
                        // best effort: a read-only cache must not block use
                        let _ = std::fs::create_dir_all(&cache);
                        let _ = std::fs::write(cache.join("index.json"), &bytes);
                        publish_index(remote);
                    }
                    Err(e) => publish_index_error(e),
                }
            });
        if spawned.is_err() {
            publish_index_error("não consegui iniciar o download do índice de kits".into());
        }
    }

    fn lane_cache_path(cache: &Path, kit: &RemoteKit, lane: &LaneFile) -> PathBuf {
        let name = lane.file.rsplit('/').next().unwrap_or(&lane.code);
        cache.join(&kit.id).join(name)
    }

    /// One lane: the cached file when it still checks, else a download
    /// verified before it is cached (written aside, then renamed).
    fn load_lane(
        cache: &Path,
        base: &str,
        kit: &RemoteKit,
        lane: &LaneFile,
    ) -> Result<Vec<u8>, String> {
        let path = lane_cache_path(cache, kit, lane);
        if let Ok(bytes) = std::fs::read(&path)
            && check_lane(lane, &bytes).is_ok()
        {
            return Ok(bytes);
        }
        let bytes = get(&format!("{base}/{}", lane.file))?;
        check_lane(lane, &bytes)?;
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
            let tmp = path.with_extension("part");
            if std::fs::write(&tmp, &bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        Ok(bytes)
    }

    /// A whole kit from a base URL and a cache dir (the tests point both
    /// at a local server and a temp dir).
    pub fn fetch_kit(cache: &Path, base: &str, kit: &RemoteKit) -> Result<KitDownload, String> {
        let mut samples = Vec::with_capacity(11);
        for lane in &kit.lanes {
            let bytes = load_lane(cache, base, kit, lane)?;
            samples.push(lane_sample(lane, bytes));
        }
        let mut alt_samples = Vec::with_capacity(kit.alt.len());
        for lane in &kit.alt {
            let bytes = load_lane(cache, base, kit, lane)?;
            alt_samples.push(lane_sample(lane, bytes));
        }
        Ok(KitDownload {
            name: kit.name.clone(),
            samples,
            alt_samples,
        })
    }

    pub fn download_kit(token: u64, kit: RemoteKit, index_url: String) {
        let spawned = std::thread::Builder::new()
            .name("kit-library-kit".into())
            .spawn(move || {
                let result = fetch_kit(&cache_dir(), &base_of(&index_url), &kit);
                publish_result(token, result);
            });
        if spawned.is_err() {
            publish_result(token, Err("não consegui iniciar o download do kit".into()));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::cache_dir;

// ---- web: fetch + Cache API + localStorage index ------------------------------

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;

    use super::*;

    const CACHE_NAME: &str = "reborn-707-kits";
    const INDEX_KEY: &str = "/OpenRB-338/kit-index.json";

    fn window() -> Option<web_sys::Window> {
        web_sys::window()
    }

    fn js_text(e: JsValue) -> String {
        e.as_string().unwrap_or_else(|| format!("{e:?}"))
    }

    async fn call_await(
        obj: &JsValue,
        method: &str,
        args: &js_sys::Array,
    ) -> Result<JsValue, JsValue> {
        let f = js_sys::Reflect::get(obj, &method.into())?;
        let f: js_sys::Function = f.dyn_into()?;
        let p = f.apply(obj, args)?;
        wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(p)).await
    }

    async fn open_cache() -> Option<JsValue> {
        let caches = js_sys::Reflect::get(&window()?.into(), &"caches".into()).ok()?;
        if caches.is_undefined() || caches.is_null() {
            return None;
        }
        call_await(&caches, "open", &js_sys::Array::of1(&CACHE_NAME.into()))
            .await
            .ok()
    }

    async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
        // Retried like the collection download (web.rs fetch_file): a
        // transient "network error" must not lose the index or a lane
        // (INFERNALIZER.rbm, 15/12). A 4xx is not retried.
        let w = window().ok_or("sem janela do navegador")?;
        // download_urls orders by ref: a branch raw first, a commit jsDelivr first (21/12/2026)
        let urls = crate::collection::download_urls(url);
        let mut last = String::new();
        for attempt in 0..4 {
            let url = &urls[(attempt / 2).min(urls.len() - 1)];
            if attempt > 0 {
                let p = js_sys::Promise::new(&mut |res, _| {
                    let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(
                        &res,
                        400 * attempt as i32,
                    );
                });
                let _ = wasm_bindgen_futures::JsFuture::from(p).await;
            }
            let init = web_sys::RequestInit::new();
            init.set_cache(web_sys::RequestCache::NoCache);
            let resp =
                match wasm_bindgen_futures::JsFuture::from(w.fetch_with_str_and_init(url, &init))
                    .await
                {
                    Ok(r) => r,
                    Err(e) => {
                        last = format!("GET {url}: {}", js_text(e));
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
                    last = format!("GET {url}: HTTP {status}");
                    continue;
                }
                last = format!("GET {url}: HTTP {status}");
                if urls.len() == 1 {
                    return Err(last);
                }
                continue;
            }
            match resp.array_buffer() {
                Ok(p) => match wasm_bindgen_futures::JsFuture::from(p).await {
                    Ok(buf) => return Ok(js_sys::Uint8Array::new(&buf).to_vec()),
                    Err(e) => last = js_text(e),
                },
                Err(e) => last = js_text(e),
            }
        }
        Err(last)
    }

    fn storage_get(key: &str) -> Option<String> {
        window()?.local_storage().ok()??.get_item(key).ok()?
    }

    fn storage_set(key: &str, value: &str) {
        if let Some(Ok(Some(storage))) = window().map(|w| w.local_storage()) {
            let _ = storage.set_item(key, value);
        }
    }

    pub fn load_index(url: String) {
        if let Some(text) = storage_get(INDEX_KEY)
            && let Ok(remote) = parse_index(&text)
        {
            publish_index(remote);
        }
        wasm_bindgen_futures::spawn_local(async move {
            match fetch_bytes(&url).await.and_then(|bytes| {
                let text = String::from_utf8(bytes)
                    .map_err(|e| format!("o índice de kits não é UTF-8: {e}"))?;
                parse_index(&text).map(|remote| (text, remote))
            }) {
                Ok((text, remote)) => {
                    storage_set(INDEX_KEY, &text);
                    publish_index(remote);
                }
                Err(e) => publish_index_error(e),
            }
        });
    }

    /// One lane: memory, then the Cache API (checked again), then the
    /// network (verified before it is cached anywhere).
    async fn load_lane(base: &str, lane: &LaneFile) -> Result<Vec<u8>, String> {
        if let Some(bytes) = read_state(|s| s.memory.get(&lane.sha256).cloned())
            && check_lane(lane, &bytes).is_ok()
        {
            return Ok(bytes);
        }
        let key = format!("orb-707-kit/sha256/{}", lane.sha256);
        let cache = open_cache().await;
        if let Some(c) = &cache
            && let Ok(r) = call_await(c, "match", &js_sys::Array::of1(&key.clone().into())).await
            && let Ok(r) = r.dyn_into::<web_sys::Response>()
            && let Ok(p) = r.array_buffer()
            && let Ok(buf) = wasm_bindgen_futures::JsFuture::from(p).await
        {
            let bytes = js_sys::Uint8Array::new(&buf).to_vec();
            if check_lane(lane, &bytes).is_ok() {
                return Ok(bytes);
            }
            let _ = call_await(c, "delete", &js_sys::Array::of1(&key.clone().into())).await;
        }
        let bytes = fetch_bytes(&format!("{base}/{}", lane.file)).await?;
        check_lane(lane, &bytes)?;
        write_state(|s| {
            s.memory.insert(lane.sha256.clone(), bytes.clone());
        });
        if let Some(c) = &cache
            && let Ok(r) = web_sys::Response::new_with_opt_u8_array(Some(&mut bytes.clone()))
        {
            let args = js_sys::Array::of2(&key.into(), &r);
            let _ = call_await(c, "put", &args).await;
        }
        Ok(bytes)
    }

    pub fn download_kit(token: u64, kit: RemoteKit, index_url: String) {
        wasm_bindgen_futures::spawn_local(async move {
            let base = base_of(&index_url);
            let mut samples = Vec::with_capacity(11);
            let mut alt_samples = Vec::with_capacity(kit.alt.len());
            let mut result = Ok(());
            for lane in &kit.lanes {
                match load_lane(&base, lane).await {
                    Ok(bytes) => samples.push(lane_sample(lane, bytes)),
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
            if result.is_ok() {
                for lane in &kit.alt {
                    match load_lane(&base, lane).await {
                        Ok(bytes) => alt_samples.push(lane_sample(lane, bytes)),
                        Err(e) => {
                            result = Err(e);
                            break;
                        }
                    }
                }
            }
            publish_result(
                token,
                result.map(|()| KitDownload {
                    name: kit.name.clone(),
                    samples,
                    alt_samples,
                }),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal decodable WAV (the embedded kit's BD lane, small enough
    /// to serve from the local test server).
    fn wav() -> &'static [u8] {
        crate::default_kit::KITS[0].lanes[0].2
    }

    fn index_json(kits: &str) -> String {
        format!(
            concat!(
                r#"{{"format":"reborn-707-kit-index","version":1,"#,
                r#""generated":"2026-12-13T00:00:00Z","kits":[{}]}}"#
            ),
            kits
        )
    }

    fn kit_json(id: &str, name: &str, extra: &str, lane_extra: &str) -> String {
        let lanes: Vec<String> = LANE_CODES
            .iter()
            .map(|code| {
                format!(
                    concat!(
                        r#""{}":{{"file":"kits/{}/{}.aif","#,
                        r#""sha256":"{}","size":{}{}}}"#
                    ),
                    code,
                    id,
                    code,
                    sha256_hex(wav()),
                    wav().len(),
                    lane_extra
                )
            })
            .collect();
        format!(
            r#"{{"id":"{id}","name":"{name}"{extra},"lanes":{{{}}}}}"#,
            lanes.join(",")
        )
    }

    /// The `alt` object of a kit, as an `extra` fragment: BD2/SD2/RS2/CP2.
    fn alt_json(id: &str) -> String {
        let alt: Vec<String> = ALT_CODES
            .iter()
            .map(|code| {
                format!(
                    r#""{}":{{"file":"kits/{}/{}2.aif","sha256":"{}","size":{}}}"#,
                    code,
                    id,
                    code,
                    sha256_hex(wav()),
                    wav().len()
                )
            })
            .collect();
        format!(r#","alt":{{{}}}"#, alt.join(","))
    }

    #[test]
    fn parse_reads_the_alt_samples_whole_or_not_at_all() {
        let with_alt = kit_json(
            "techno-1a-01",
            "Techno 1A 01",
            &alt_json("techno-1a-01"),
            "",
        );
        let without = kit_json("velho-01", "Velho 01", "", "");
        // an alt present but incomplete drops the kit whole
        let mut broken = kit_json("quebrado-01", "Quebrado 01", &alt_json("quebrado-01"), "");
        broken = broken.replace(
            r#","CP":{"file":"kits/quebrado-01/CP2.aif""#,
            r#","XX":{"file":"kits/quebrado-01/CP2.aif""#,
        );
        let remote = parse_index(&index_json(&format!("{with_alt},{without},{broken}"))).unwrap();
        assert_eq!(remote.len(), 2, "{remote:?}");
        assert_eq!(remote[0].alt.len(), 4);
        assert_eq!(remote[0].alt[0].code, "BD2");
        assert_eq!(remote[0].alt[0].file, "kits/techno-1a-01/BD2.aif");
        assert_eq!(remote[0].alt[3].lane, 3);
        assert!(remote[1].alt.is_empty(), "an old index: no alternates");
    }

    #[test]
    fn parse_tolerates_missing_camelot_and_shows_it_when_present() {
        let plain = kit_json("techno-8a-01", "Techno 01 remoto", "", "");
        let camelot = kit_json(
            "hard-techno-8a-01",
            "Hard Techno 8A 01",
            r#","style":"Hard Techno","bpm":150,"root_note":"F","camelot":"8A""#,
            r#","note":"F1","hz":43.65,"camelot":"8A","source":"x","credit":"y","license":"CC0""#,
        );
        let remote = parse_index(&index_json(&format!("{plain},{camelot}"))).unwrap();
        assert_eq!(remote.len(), 2);
        assert_eq!(remote[0].camelot, None);
        assert_eq!(remote[0].label(), "Techno 01 remoto");
        assert_eq!(remote[1].camelot.as_deref(), Some("8A"));
        assert_eq!(remote[1].lanes[0].camelot.as_deref(), Some("8A"));
        // the name already carries 8A and Hard Techno: only the root joins
        assert_eq!(remote[1].label(), "Hard Techno 8A 01 · F");
        let catalog = catalog_with(&remote);
        assert_eq!(catalog.len(), 5 + 2 + 1);
        assert_eq!(catalog[5].kind, KitKind::Remote);
        assert_eq!(catalog.last().unwrap().name, "User");
    }

    #[test]
    fn parse_rejects_bad_format_and_drops_incomplete_or_unsafe_kits() {
        assert!(parse_index("{}").is_err());
        assert!(parse_index("not json").is_err());
        // an embedded name, a missing lane and a path escape never list
        let embedded = kit_json("x-01", "Techno 01", "", "");
        let mut incomplete = kit_json("y-01", "Incompleto 01", "", "");
        incomplete = incomplete.replace(r#","RC":{"#, r#","XX":{"#);
        let escape = kit_json("z-01", "Escape 01", "", "").replace("kits/z-01/BD.aif", "../BD.aif");
        let remote =
            parse_index(&index_json(&format!("{embedded},{incomplete},{escape}"))).unwrap();
        assert!(remote.is_empty(), "{remote:?}");
    }

    #[test]
    fn base_is_the_repository_root() {
        assert_eq!(
            base_of(INDEX_URL),
            "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main"
        );
        assert_eq!(
            base_of("http://127.0.0.1:9/kits/index.json"),
            "http://127.0.0.1:9"
        );
    }

    /// A local HTTP server for the index and the lanes (the fetch.rs
    /// pattern): download, SHA-256 check, disk cache, then offline from
    /// the cache with the server gone.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn download_verify_cache_and_offline() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let extra = format!(r#","camelot":"8A"{}"#, alt_json("teste-8a-01"));
        let kit = parse_index(&index_json(&kit_json(
            "teste-8a-01",
            "Teste 8A 01",
            &extra,
            "",
        )))
        .unwrap()
        .remove(0);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let body = wav().to_vec();
        std::thread::spawn(move || {
            // 11 lanes + 4 alternates, then the server is gone
            for _ in 0..15 {
                let Ok((mut sock, _)) = listener.accept() else {
                    return;
                };
                let mut req = [0u8; 1024];
                let _ = sock.read(&mut req);
                let _ = write!(
                    sock,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(&body);
            }
        });
        let cache =
            std::env::temp_dir().join(format!("orb-kit-library-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let base = format!("http://{addr}");
        let got = native::fetch_kit(&cache, &base, &kit).unwrap();
        assert_eq!(got.name, "Teste 8A 01");
        assert_eq!(got.samples.len(), 11);
        assert_eq!(got.samples[0].1.name, "BD.aif");
        assert_eq!(got.samples[0].1.format, "aif");
        assert_eq!(got.alt_samples.len(), 4);
        assert_eq!(got.alt_samples[0].0, 0);
        assert_eq!(got.alt_samples[0].1.name, "BD2.aif");
        assert_eq!(got.alt_samples[3].1.name, "CP2.aif");
        assert!(cache.join("teste-8a-01/BD.aif").exists());
        assert!(cache.join("teste-8a-01/BD2.aif").exists());
        // offline: a dead base still serves the verified cache, alt too
        let got = native::fetch_kit(&cache, "http://127.0.0.1:1", &kit).unwrap();
        assert_eq!(got.samples.len(), 11);
        assert_eq!(got.alt_samples.len(), 4);
        // a corrupted cache file is not applied: it re-downloads, and
        // offline that fails instead of applying bad bytes
        std::fs::write(cache.join("teste-8a-01/BD.aif"), b"lixo").unwrap();
        assert!(native::fetch_kit(&cache, "http://127.0.0.1:1", &kit).is_err());
        let _ = std::fs::remove_dir_all(&cache);
    }
}
