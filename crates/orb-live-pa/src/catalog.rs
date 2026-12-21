//! The online catalog: the `index.json` of the two collections
//! (orb-web-index v2, the same index the web app reads), the song and mod
//! downloads, and the Standard fallback.
//!
//! The fallback is Elton's order (09/12 10:12): when the download of the
//! song's mod fails — a transient network error, like the DarkStar.rbm
//! failure he photographed ("the download failed (no connection to the
//! server?): network error", while the URL works) — the song still loads
//! with the built-in Standard kit and a visible warning, and the radio
//! keeps going. The song never fails outright because of its mod.
//!
//! The download is retried once before the fallback (the error is usually
//! transient). Cache first (Elton, 18/12): the kit's sample pack from
//! GitHub (sample by sample, no `.rbm` needed) or the cached mod on
//! disk loads directly, download only when missing — except on the
//! web, which has no filesystem: there the pack/mod loads from the
//! downloaded bytes (`orb_cli::render::load_mod_bytes`).

use std::path::Path;
use std::sync::Arc;

use orb_engine::samples::SampleSet;
use orb_engine::song::Song;
use serde_json::Value;

/// The live index.
pub const INDEX_URL: &str = "https://esaaraujo-lab.github.io/Reborn-338/web/index.json";

/// One song of the catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogSong {
    /// The index path (`songs/...`), the library's key.
    pub path: String,
    /// The download URL (the commit-pinned raw base + the path).
    pub url: String,
    pub title: Option<String>,
    /// The mod the song names (`None`: the built-in Standard kit).
    pub mod_name: Option<String>,
    /// The style (`None`: "Sem Estilo").
    pub style: Option<String>,
    /// The BPM, when the index knows it.
    pub bpm: Option<f32>,
}

/// One mod of the catalog.
#[derive(Clone, Debug)]
pub struct CatalogMod {
    pub path: String,
    pub url: String,
    /// Its INFO menu name; `None` for a file that is no mod with an INFO.
    pub name: Option<String>,
    /// Whether its embedded key covers every sample slot.
    pub recrypted: bool,
}

/// The catalog: the songs and the mods of the live index.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub songs: Vec<CatalogSong>,
    pub mods: Vec<CatalogMod>,
}

impl Catalog {
    /// Fetch the live index (native: HTTP; web: the browser's fetch).
    pub async fn fetch() -> Result<Self, String> {
        let text = download_text(INDEX_URL).await?;
        Self::parse(&text)
    }

    /// Parse the text of `index.json` (orb-web-index v2).
    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("não é JSON: {e}"))?;
        if v["format"] != "orb-web-index" {
            return Err("não é um índice web do orb".into());
        }
        if v["version"] != 2 {
            return Err(format!("a versão do índice {} não é 2", v["version"]));
        }
        let repo = |k: &str| -> Result<(String, Option<String>), String> {
            let r = &v[k];
            let name = r["name"]
                .as_str()
                .ok_or_else(|| format!("{k}: no name"))?
                .to_string();
            Ok((name, r["raw_base"].as_str().map(str::to_string)))
        };
        let (_songs_repo, songs_raw) = repo("songs_repo")?;
        let (_mods_repo, mods_raw) = repo("mods_repo")?;
        let mods_dir = v["mods_dir"].as_str().ok_or("no mods_dir")?.to_string();
        let song_dirs: Vec<String> = v["song_dirs"]
            .as_array()
            .ok_or("no song_dirs")?
            .iter()
            .filter_map(|s| s.as_str().map(str::to_string))
            .collect();
        let table = |columns: &str, rows: &str| -> Result<(Vec<String>, Vec<Value>), String> {
            let cols: Vec<String> = v[columns]
                .as_array()
                .ok_or_else(|| format!("no {columns}"))?
                .iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect();
            let rows: Vec<Value> = v[rows]
                .as_array()
                .ok_or_else(|| format!("no {rows}"))?
                .clone();
            Ok((cols, rows))
        };
        let cell = |cols: &[String], row: &Value, c: &str| -> Value {
            cols.iter()
                .position(|x| x == c)
                .and_then(|i| row.get(i))
                .cloned()
                .unwrap_or(Value::Null)
        };
        let text_of = |v: &Value| v.as_str().map(str::to_string);
        let url_of = |raw: &Option<String>, path: &str| -> Option<String> {
            raw.as_ref().map(|b| format!("{b}{}", encode_path(path)))
        };
        let (mod_cols, mod_rows) = table("mod_columns", "mods")?;
        let mut mods = Vec::new();
        for row in &mod_rows {
            let get = |c: &str| cell(&mod_cols, row, c);
            let file = text_of(&get("file")).ok_or("a mod with no file")?;
            let path = format!("{mods_dir}/{file}");
            let Some(url) = url_of(&mods_raw, &path) else {
                continue;
            };
            mods.push(CatalogMod {
                path,
                url,
                name: text_of(&get("name")),
                recrypted: get("recrypted").as_u64() == Some(1),
            });
        }
        let (song_cols, song_rows) = table("song_columns", "songs")?;
        let mut songs = Vec::new();
        for row in &song_rows {
            let get = |c: &str| cell(&song_cols, row, c);
            let dir = get("dir")
                .as_u64()
                .and_then(|d| song_dirs.get(d as usize))
                .ok_or("a song with no folder")?;
            let file = text_of(&get("file")).ok_or("a song with no file")?;
            let path = format!("{dir}/{file}");
            let Some(url) = url_of(&songs_raw, &path) else {
                continue;
            };
            songs.push(CatalogSong {
                path,
                url,
                title: text_of(&get("title")),
                mod_name: text_of(&get("mod_name")),
                style: text_of(&get("style")),
                bpm: get("tempo_bpm").as_f64().map(|t| t as f32),
            });
        }
        Ok(Catalog { songs, mods })
    }

    /// The mod a song names, by its INFO name: a recrypted one first.
    pub fn mod_for(&self, mod_name: &str) -> Option<&CatalogMod> {
        self.mods
            .iter()
            .filter(|m| m.name.as_deref() == Some(mod_name))
            .max_by_key(|m| m.recrypted)
    }

    /// The songs of a style (`None`: every song).
    pub fn songs_of_style<'a>(&'a self, style: Option<&str>) -> Vec<&'a CatalogSong> {
        self.songs
            .iter()
            .filter(|s| match style {
                None => true,
                Some(want) => s.style.as_deref() == Some(want),
            })
            .collect()
    }
}

/// A loaded song: the song, its kit, and the warning when the mod fell
/// back to Standard (shown on the status line, never a modal that blocks
/// the song).
pub struct LoadedSong {
    /// The parsed document, kept whole: SMPL/RACK/RFXD/BCSH ride in it,
    /// and dropping it was what left the 707/Studio empty in Live PA.
    pub source: rbs::Song,
    pub song: Song,
    pub samples: Option<Arc<SampleSet>>,
    pub warning: Option<String>,
    /// The per-machine kit names the song carries (RKIT, else GLOB).
    pub kit_names: [String; 2],
    /// Each machine's kit samples (its half source), for a later
    /// kit-bar change on one machine only.
    pub kit_samples: [Option<Arc<SampleSet>>; 2],
}

/// Load a catalog song with its kit: the `.rbs` downloads and parses; the
/// mod it names downloads into `cache_dir` and loads on top of the
/// built-in kit. When the mod's download or load fails, the song loads
/// with the built-in Standard kit and a warning — the Standard fallback
/// (Elton, 09/12 10:12). A failed `.rbs` download or an unparsable song
/// is still an error: there is no song to play then.
pub async fn load_catalog_song(
    catalog: &Catalog,
    song: &CatalogSong,
    cache_dir: &Path,
) -> Result<LoadedSong, String> {
    let bytes = download_bytes_retry(&song.url).await?;
    let rbs = rbs::Song::parse(&bytes)
        .map_err(|e| format!("{}: a música não pôde ser lida ({e})", song.path))?;
    let engine_song = orb_engine::load::convert(&rbs).map_err(|e| format!("{}: {e}", song.path))?;
    let builtin = rbm::standard::builtin_samples();
    // the song's own assignment manda (Elton, 14/12): RKIT per
    // machine, else the GLOB mod on both; a missing kit falls back
    // to Standard on that machine with a warning, never inheriting
    // the previous song's kit
    let kit_names = orb_ui::document::kit_names_of(&rbs);
    let mut halves: [Option<Arc<SampleSet>>; 2] = [None, None];
    let mut warnings: Vec<String> = Vec::new();
    // as duas máquinas sempre, mesmo com o mesmo kit nas duas: o
    // pack compõe só a máquina pedida sobre o embutido, então derivar
    // a 909 da metade 808 tocaria Standard na 909 (revisor, 18/12);
    // com mod, as metades compostas são o conjunto inteiro de novo
    for m in 0..2 {
        let (samples, warning) = load_mod_kit(catalog, &kit_names[m], m, cache_dir, &builtin).await;
        halves[m] = Some(samples);
        if let Some(w) = warning
            && !warnings.contains(&w)
        {
            warnings.push(w);
        }
    }
    let samples = match (&halves[0], &halves[1]) {
        (Some(a), Some(b)) => Some(Arc::new(SampleSet::composed(a, b))),
        (Some(a), _) => Some(a.clone()),
        _ => Some(builtin),
    };
    Ok(LoadedSong {
        source: rbs.clone(),
        song: engine_song,
        samples,
        warning: (!warnings.is_empty()).then(|| warnings.join(" ")),
        kit_names,
        kit_samples: halves,
    })
}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: i32) {
    if let Some(w) = web_sys::window() {
        let p = js_sys::Promise::new(&mut |res, _| {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
        });
        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
    }
}

/// One machine's kit by name: Standard, the sample pack from GitHub
/// (sample by sample, cache first — no `.rbm` needed, Elton 18/12),
/// or the catalog mod (cached on disk native, cache first) as the
/// fallback; any failure is the Standard kit plus a warning (the
/// cause on screen, never a dead song).
pub async fn load_mod_kit(
    catalog: &Catalog,
    mod_name: &str,
    machine: usize,
    cache_dir: &Path,
    builtin: &Arc<SampleSet>,
) -> (Arc<SampleSet>, Option<String>) {
    if mod_name == orb_cli::mods::STANDARD {
        return (builtin.clone(), None);
    }
    // o índice v2 pode ainda estar pousando (cache/rede): espera um
    // pouco antes de concluir que não há pack, senão o pack em cache
    // não serve e a música cai para o .rbm/Standard (revisor, 18/12)
    orb_ui::drum_kit_mastering::ensure_index();
    if !orb_ui::drum_kit_mastering::has_pack(mod_name)
        && !orb_ui::drum_kit_mastering::pack_index_landed()
    {
        for _ in 0..30 {
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::sleep(std::time::Duration::from_millis(100));
            #[cfg(target_arch = "wasm32")]
            sleep_ms(100).await;
            if orb_ui::drum_kit_mastering::has_pack(mod_name)
                || orb_ui::drum_kit_mastering::pack_index_landed()
            {
                break;
            }
        }
    }
    // pack primeiro: só os samples da máquina, conferidos e
    // cacheados; sem pack publicado (índice v1) cai para o mod
    // o mesmo cache do app principal: pack baixado num lado serve no
    // outro, inclusive offline (revisor, 18/12)
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(Ok(pack)) = orb_ui::drum_kit_pack::fetch_pack(mod_name, machine, builtin) {
        return (
            orb_ui::drum_kit_mastering::treated(&pack.samples, mod_name, machine),
            None,
        );
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = cache_dir;
        if let Some(Ok(pack)) =
            orb_ui::drum_kit_pack::fetch_pack_web(mod_name, machine, builtin).await
        {
            return (
                orb_ui::drum_kit_mastering::treated(&pack.samples, mod_name, machine),
                None,
            );
        }
    }
    // kit só-808 na 909 (pack publicado, máquina vazia): Standard
    // definitivo, sem baixar o .rbm nem aviso espúrio (revisor, 19/12)
    if orb_ui::drum_kit_mastering::pack_settled_empty(mod_name, machine) {
        return (builtin.clone(), None);
    }
    let Some(m) = catalog.mod_for(mod_name) else {
        return (
            builtin.clone(),
            Some(format!(
                "O mod \"{mod_name}\" não está no catálogo; toca o kit Standard."
            )),
        );
    };
    let cache = cache_dir.join(m.path.replace('/', "_"));
    // cache primeiro (Elton, 18/12): o mod já na pasta carrega direto,
    // sem baixar de novo a cada abertura; download só se faltar ou o
    // cache não carregar, gravando na pasta para a próxima
    #[cfg(not(target_arch = "wasm32"))]
    if cache.is_file()
        && let Ok(s) = orb_cli::render::load_mod(&cache, builtin)
    {
        return (
            orb_ui::drum_kit_mastering::treated(&Arc::new(s), mod_name, machine),
            None,
        );
    }
    match download_bytes_retry(&m.url).await {
        Ok(bytes) => {
            #[cfg(target_arch = "wasm32")]
            let loaded = {
                let _ = &cache;
                orb_cli::render::load_mod_bytes(bytes, builtin, &m.path)
            };
            #[cfg(not(target_arch = "wasm32"))]
            let loaded = {
                match std::fs::create_dir_all(cache_dir)
                    .and_then(|()| std::fs::write(&cache, &bytes))
                {
                    Ok(()) => orb_cli::render::load_mod(&cache, builtin),
                    Err(_) => orb_cli::render::load_mod_bytes(bytes, builtin, &m.path),
                }
            };
            match loaded {
                // kit tratado por voz na máquina (Elton, 15/12)
                Ok(s) => (
                    orb_ui::drum_kit_mastering::treated(&Arc::new(s), mod_name, machine),
                    None,
                ),
                Err(orb_cli::Fail(_, e)) => (
                    builtin.clone(),
                    Some(format!(
                        "O mod \"{mod_name}\" falhou ao carregar ({e}); toca o kit Standard."
                    )),
                ),
            }
        }
        Err(e) => (
            builtin.clone(),
            Some(format!(
                "O mod \"{mod_name}\" falhou ao baixar ({e}); toca o kit Standard."
            )),
        ),
    }
}

/// Download bytes, retried twice: the failure is usually transient (the
/// DarkStar.rbm and INFERNALIZER.rbm errors were intermittent while their
/// URLs worked). The same three attempts as the main app's downloads.
pub async fn download_bytes_retry(url: &str) -> Result<Vec<u8>, String> {
    // jsDelivr first, raw GitHub fallback (Elton, 15/12 16:11)
    let urls = orb_ui::collection::download_urls(url);
    let mut last = String::new();
    for attempt in 0..4 {
        #[cfg(not(target_arch = "wasm32"))]
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(400 * attempt as u64));
        }
        match download_bytes(&urls[(attempt / 2).min(urls.len() - 1)]).await {
            Ok(b) => return Ok(b),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Run an async load on a worker thread (native): the native futures
/// never yield (ureq blocks), so one poll with a noop waker finishes.
/// On web the same loads run on `spawn_local` instead.
#[cfg(not(target_arch = "wasm32"))]
pub fn block_on<F: std::future::Future>(f: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    fn noop(_: *const ()) {}
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut f = Box::pin(f);
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            // the native futures never yield; a Pending here would spin,
            // so yield the thread instead of burning it
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// Download bytes (native: ureq; web: the browser's fetch).
pub async fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // the same shape as the main app's radio download (orb-ui
        // radio.rs): an agent with a global timeout, a non-2xx status is
        // an error naming it, the body read whole. The timeout matters:
        // the DarkStar download had none on web, so a stalled fetch hung
        // until the browser gave up with "network error".
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(30)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let res = agent
            .get(url)
            .call()
            .map_err(|e| format!("{url}: o download falhou: {e}"))?;
        let status = res.status();
        if !(200..300).contains(&status.as_u16()) {
            return Err(format!("{url}: o servidor respondeu HTTP {status}"));
        }
        res.into_body()
            .read_to_vec()
            .map_err(|e| format!("{url}: o download falhou: {e}"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        let window = web_sys::window().ok_or("no window")?;
        let resp: web_sys::Response = JsFuture::from(window.fetch_with_str(url))
            .await
            .map_err(|e| format!("{url}: o download falhou: {e:?}"))?
            .dyn_into()
            .map_err(|_| "não é uma resposta".to_string())?;
        if !resp.ok() {
            return Err(format!(
                "{url}: o servidor respondeu HTTP {}",
                resp.status()
            ));
        }
        let buf = JsFuture::from(resp.array_buffer().map_err(|e| format!("{e:?}"))?)
            .await
            .map_err(|e| format!("{e:?}"))?;
        Ok(js_sys::Uint8Array::new(&buf).to_vec())
    }
}

/// Download text (native: ureq; web: the browser's fetch).
async fn download_text(url: &str) -> Result<String, String> {
    let bytes = download_bytes(url).await?;
    String::from_utf8(bytes).map_err(|e| format!("{url}: não é UTF-8 ({e})"))
}

/// `path` with every byte but the unreserved characters and `/`
/// percent-encoded (the index's URLs are built this way).
fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_the_index_tables() {
        let text = serde_json::json!({
            "format": "orb-web-index",
            "version": 2,
            "songs_repo": {"name": "rb-songs", "commit": "abc", "raw_base": "https://example.invalid/songs/"},
            "mods_repo": {"name": "rb-mods", "commit": "def", "raw_base": "https://example.invalid/mods/"},
            "mods_dir": "mods",
            "song_dirs": ["songs"],
            "mod_columns": ["file", "size", "sha256", "name", "recrypted"],
            "mods": [["DarkStar.rbm", 100, null, "DarkStar", 1]],
            "song_columns": ["dir", "file", "size", "sha256", "title", "mod_name", "style", "tempo_bpm"],
            "songs": [[0, "Dark.rbs", 200, null, "Dark", "DarkStar", "hard techno", 140.0]],
        })
        .to_string();
        let cat = Catalog::parse(&text).expect("the index parses");
        assert_eq!(cat.songs.len(), 1);
        assert_eq!(cat.mods.len(), 1);
        assert_eq!(cat.songs[0].bpm, Some(140.0));
        assert_eq!(cat.songs[0].style.as_deref(), Some("hard techno"));
        assert!(
            cat.songs[0]
                .url
                .starts_with("https://example.invalid/songs/")
        );
        let m = cat
            .mod_for("DarkStar")
            .expect("the mod resolves by INFO name");
        assert!(m.recrypted);
        assert!(m.url.starts_with("https://example.invalid/mods/"));
    }

    #[test]
    fn parse_rejects_a_wrong_format_or_version() {
        let bad = r#"{"format": "other", "version": 2}"#;
        assert!(Catalog::parse(bad).is_err());
        let bad = r#"{"format": "orb-web-index", "version": 1}"#;
        assert!(Catalog::parse(bad).is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn pack_loads_both_machines_without_rbm() {
        // mesmo kit nas duas máquinas: a 909 vem do pack dela, não
        // do Standard derivado da metade 808 (revisor, 18/12)
        fn aiff(v: i16) -> Vec<u8> {
            let audio = [v; 16];
            let ssnd = 8 + audio.len() * 2;
            let form = 4 + 26 + 8 + ssnd;
            let mut d = Vec::new();
            d.extend(b"FORM");
            d.extend((form as u32).to_be_bytes());
            d.extend(b"AIFFCOMM");
            d.extend(18u32.to_be_bytes());
            d.extend(1u16.to_be_bytes());
            d.extend((audio.len() as u32).to_be_bytes());
            d.extend(16u16.to_be_bytes());
            d.extend([0x40, 0x0E, 0xAC, 0x44, 0, 0, 0, 0, 0, 0]);
            d.extend(b"SSND");
            d.extend((ssnd as u32).to_be_bytes());
            d.extend(0u32.to_be_bytes());
            d.extend(0u32.to_be_bytes());
            for s in audio {
                d.extend(s.to_be_bytes());
            }
            d
        }
        let sha808 = "9761404b1ed2cff33e6e85bebce06d779afd2af95c0d68a8b0c60be6b4ea7504";
        let sha909 = "2604cf734bc5e41b09f534701c27442172f7d7c1600ad1860a5d3025b3ab3584";
        let dir = std::env::temp_dir().join(format!("reborn-live-pack-{}", std::process::id()));
        let pack = dir.join("pack");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&pack).unwrap();
        std::fs::write(pack.join(format!("{sha808}.aif")), aiff(9000)).unwrap();
        std::fs::write(pack.join(format!("{sha909}.aif")), aiff(8000)).unwrap();
        // SAFETY: teste único a usar a variável; removida ao fim
        unsafe { std::env::set_var("ORB_DRUM_KIT_CACHE_DIR", &dir) };
        let index = format!(
            r#"{{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {{"name":"Pack Live Teste","slots":{{
              "808":{{"BD":{{"treatment":[0.0,0,0.0],"file":"pack/{sha808}.aif","sha256":"{sha808}","size":86}}}},
              "909":{{"bd1":{{"treatment":[0.0,0,0.0],"file":"pack/{sha909}.aif","sha256":"{sha909}","size":86}}}}}}}}]}}"#
        );
        orb_ui::drum_kit_mastering::publish_for_test(&index).unwrap();
        let catalog = Catalog::default();
        let builtin = rbm::standard::builtin_samples();
        let (half808, warn808) =
            block_on(load_mod_kit(&catalog, "Pack Live Teste", 0, &dir, &builtin));
        let (half909, warn909) =
            block_on(load_mod_kit(&catalog, "Pack Live Teste", 1, &dir, &builtin));
        unsafe { std::env::remove_var("ORB_DRUM_KIT_CACHE_DIR") };
        let _ = std::fs::remove_dir_all(&dir);
        assert!(warn808.is_none() && warn909.is_none());
        // tratamento neutro: DC fora, pico preservado
        assert!(half808.get(1000).audio().iter().all(|&s| s.abs() < 100));
        let composed = SampleSet::composed(&half808, &half909);
        assert_ne!(
            composed.get(1025).audio(),
            builtin.get(1025).audio(),
            "909 do pack, não Standard"
        );
    }
}
