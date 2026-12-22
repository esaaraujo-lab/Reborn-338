//! A biblioteca online de presets de masterização (Elton, 14/12): presets
//! hospedados no GitHub, listados na janela Master e baixados sozinhos ao
//! escolher — o mesmo padrão da biblioteca de kits 707 (`kit_library`).
//! O índice é `mastering/index.json` do repositório `reborn-338-samples`
//! (o mesmo dos kits: um repositório só para as bibliotecas vivas);
//! `{"format":"reborn-mastering-preset-index","version":1,"presets":[...]}`,
//! cada preset com o arquivo (relativo à raiz do repositório), SHA-256 e
//! tamanho. Um preset novo no repositório aparece em todo app instalado na
//! próxima abertura — o programa nunca muda.
//!
//! O catálogo é do processo inteiro (standalone, web, cada instância do
//! Live PA e cada editor do plugin): os 14 presets de estilo embutidos e
//! os remotos. Um remoto com o mesmo nome de um embutido SUBSTITUI o
//! embutido (override): o seletor esconde o embutido e só o remoto lista
//! sob aquele nome, então atualizar um preset de estilo no GitHub chega a
//! todo app instalado sem mexer no programa — é assim que o gerador
//! (`mastering_presets_json`) publica os 14. O índice baixa em segundo plano no primeiro frame
//! ([`ensure_index`]); a cópia em cache lista primeiro, então offline os
//! presets em cache e os embutidos funcionam. Escolher um preset remoto
//! baixa o arquivo ([`request_preset`]), verificado por SHA-256 (e tamanho,
//! e parse) antes de cachear ou aplicar; quem chama consulta
//! [`poll_preset`] e só aplica no sucesso — erro de rede não muda nada.
//! O preset aplicado grava os VALORES no chunk `MBUS` (e o nome, na v2):
//! a música salva soa igual sem rede e sem o índice — o índice é só
//! catálogo, quem manda é o chunk.
//!
//! Cache: nativo `~/.cache/reborn-338/mastering-presets`; web a Cache API
//! (por SHA-256) e o índice no `localStorage`, memória sem Cache API.
//! Overrides de dev: `ORB_PRESET_INDEX_URL`, `ORB_PRESET_CACHE_DIR`,
//! `ORB_PRESET_LIBRARY=off` (sem índice em segundo plano).

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use orb_engine::mastering::{
    MachineStripSettings, MasterBusSettings, MasterPreset, VoiceStripSettings,
};
use sha2::{Digest, Sha256};

/// O índice de presets no GitHub (raw). Os arquivos são relativos à raiz
/// do repositório: esta URL sem `/mastering/index.json`.
pub const INDEX_URL: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/mastering/index.json";

/// O limite do nome de um preset, em bytes: é o que o chunk `MBUS` v2
/// guarda (`rbs::Mbus::MAX_NAME_BYTES`). Nome maior é recusado no índice
/// com erro em português, nunca omitido em silêncio ao salvar a música.
pub const MAX_PRESET_NAME_BYTES: usize = rbs::Mbus::MAX_NAME_BYTES;

/// O erro de um nome de preset longo demais para o chunk `MBUS`.
fn name_too_long(name: &str) -> String {
    format!(
        "preset \"{name}\": nome com {} bytes passa do limite de \
         {MAX_PRESET_NAME_BYTES} bytes do chunk MBUS; encurte o nome no índice",
        name.len()
    )
}

/// Um preset remoto do índice.
#[derive(Clone, Debug, PartialEq)]
pub struct RemotePreset {
    pub id: String,
    pub name: String,
    pub style: Option<String>,
    /// O arquivo, relativo à raiz do repositório
    /// (`mastering/presets/<id>.json`).
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

/// Um preset baixado e verificado, pronto para aplicar: o master bus
/// sempre; os strips só quando o arquivo os traz.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetDownload {
    pub name: String,
    pub master_bus: MasterBusSettings,
    pub machine_strips: Option<MachineStripSettings>,
    pub voice_strips: Option<VoiceStripSettings>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Um caminho relativo seguro do repositório: sem esquema, sem absoluto,
/// sem `..`.
fn safe_rel_path(file: &str) -> bool {
    !file.is_empty()
        && !file.starts_with('/')
        && !file.contains("://")
        && !file.contains('\\')
        && file
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

/// Um componente seguro de caminho de cache (o id do preset).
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

/// Os nomes dos presets embutidos (a identidade no seletor e no chunk).
pub fn embedded_names() -> Vec<&'static str> {
    MasterBusSettings::PRESETS
        .iter()
        .map(|p| p.name())
        .collect()
}

/// Os presets embutidos que o seletor mostra dado o catálogo remoto: um
/// remoto com o mesmo nome substitui o embutido (override), então o
/// embutido some da lista e só o remoto lista sob aquele nome — atualizar
/// o preset no GitHub atualiza o app sem mexer no programa.
pub fn visible_embedded(remote: &[RemotePreset]) -> Vec<MasterPreset> {
    MasterBusSettings::PRESETS
        .into_iter()
        .filter(|p| !remote.iter().any(|r| r.name == p.name()))
        .collect()
}

/// Lê o índice. Tolerante: campos desconhecidos são ignorados e todo
/// metadado é opcional; um preset só lista inteiro — caminho seguro,
/// SHA-256 e tamanho. Um remoto com nome de preset embutido lista e
/// substitui o embutido no seletor ([`visible_embedded`]): é o override
/// que atualiza um preset de estilo pelo GitHub. Dentro do índice, uma
/// entrada posterior com o mesmo nome substitui a anterior. Um nome com
/// mais de [`MAX_PRESET_NAME_BYTES`] bytes é erro do índice inteiro (em
/// português): o nome não caberia no chunk `MBUS` da música, e omiti-lo
/// em silêncio ao salvar foi o defeito que isto corrige.
pub fn parse_index(text: &str) -> Result<Vec<RemotePreset>, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("índice de presets inválido: {e}"))?;
    if root.get("format").and_then(|f| f.as_str()) != Some("reborn-mastering-preset-index") {
        return Err("índice de presets: formato desconhecido".into());
    }
    if root.get("version").and_then(|v| v.as_u64()) != Some(1) {
        return Err("índice de presets: versão desconhecida".into());
    }
    let presets = root
        .get("presets")
        .and_then(|p| p.as_array())
        .ok_or("índice de presets: sem a lista de presets")?;
    let mut out: Vec<RemotePreset> = Vec::new();
    for p in presets {
        let (Some(id), Some(name), Some(file), Some(sha256), Some(size)) = (
            str_field(p, "id"),
            str_field(p, "name"),
            str_field(p, "file"),
            str_field(p, "sha256"),
            p.get("size").and_then(|s| s.as_u64()),
        ) else {
            continue;
        };
        if name.len() > MAX_PRESET_NAME_BYTES {
            return Err(name_too_long(&name));
        }
        if !safe_id(&id)
            || !safe_rel_path(&file)
            || sha256.len() != 64
            || !sha256.chars().all(|c| c.is_ascii_hexdigit())
            || size == 0
            || size > 1_000_000
            || out.iter().any(|r: &RemotePreset| r.id == id)
        {
            continue;
        }
        // o mesmo nome de novo no índice: a entrada posterior é a
        // atualização e substitui a anterior
        out.retain(|r| r.name != name);
        out.push(RemotePreset {
            id,
            name,
            style: str_field(p, "style"),
            file,
            sha256: sha256.to_ascii_lowercase(),
            size,
        });
    }
    Ok(out)
}

/// Lê um arquivo de preset (`reborn-mastering-preset` v1): o master bus é
/// obrigatório, os strips são opcionais. Valores fora do finito são
/// recusados — nada não verificado é aplicado.
pub fn parse_preset(name: &str, bytes: &[u8]) -> Result<PresetDownload, String> {
    if name.len() > MAX_PRESET_NAME_BYTES {
        return Err(name_too_long(name));
    }
    let root: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("preset {name} inválido: {e}"))?;
    if root.get("format").and_then(|f| f.as_str()) != Some("reborn-mastering-preset") {
        return Err(format!("preset {name}: formato desconhecido"));
    }
    if root.get("version").and_then(|v| v.as_u64()) != Some(1) {
        return Err(format!("preset {name}: versão desconhecida"));
    }
    let mut master_bus: MasterBusSettings = serde_json::from_value(
        root.get("master_bus")
            .cloned()
            .ok_or_else(|| format!("preset {name}: sem master_bus"))?,
    )
    .map_err(|e| format!("preset {name}: master_bus inválido ({e})"))?;
    let mut machine_strips: Option<MachineStripSettings> = match root.get("machine_strips") {
        Some(v) => Some(
            serde_json::from_value(v.clone())
                .map_err(|e| format!("preset {name}: machine_strips inválido ({e})"))?,
        ),
        None => None,
    };
    let mut voice_strips: Option<VoiceStripSettings> = match root.get("voice_strips") {
        Some(v) => Some(
            serde_json::from_value(v.clone())
                .map_err(|e| format!("preset {name}: voice_strips inválido ({e})"))?,
        ),
        None => None,
    };
    let finite = serde_json::to_value(master_bus)
        .map(|v| {
            fn all_finite(v: &serde_json::Value) -> bool {
                match v {
                    serde_json::Value::Number(n) => n.as_f64().is_some_and(|f| f.is_finite()),
                    serde_json::Value::Array(a) => a.iter().all(all_finite),
                    serde_json::Value::Object(o) => o.values().all(all_finite),
                    _ => true,
                }
            }
            all_finite(&v)
        })
        .unwrap_or(false);
    if !finite {
        return Err(format!("preset {name}: valor não finito"));
    }
    // fronteira (C-05): extremo finito também clampa, bus e strips —
    // nada fora da faixa é aplicado ao DSP
    master_bus.sanitize();
    if let Some(ms) = &mut machine_strips {
        ms.sanitize();
    }
    if let Some(vs) = &mut voice_strips {
        vs.sanitize();
    }
    Ok(PresetDownload {
        name: name.to_string(),
        master_bus,
        machine_strips,
        voice_strips,
    })
}

/// A raiz do repositório de uma URL de índice (o índice sem
/// `/mastering/index.json`).
pub fn base_of(index_url: &str) -> String {
    let dir = index_url
        .rsplit_once('/')
        .map(|(d, _)| d)
        .unwrap_or(index_url);
    dir.strip_suffix("/mastering").unwrap_or(dir).to_string()
}

/// Confere os bytes baixados contra o índice (tamanho + SHA-256) e que o
/// preset lê: nada não verificado é cacheado ou aplicado.
fn check_preset(preset: &RemotePreset, bytes: &[u8]) -> Result<PresetDownload, String> {
    if bytes.len() as u64 != preset.size {
        return Err(format!(
            "{}: tamanho {} diferente do índice ({})",
            preset.name,
            bytes.len(),
            preset.size
        ));
    }
    if sha256_hex(bytes) != preset.sha256 {
        return Err(format!("{}: SHA-256 não confere com o índice", preset.name));
    }
    parse_preset(&preset.name, bytes)
}

// ---- a biblioteca do processo inteiro ---------------------------------------

#[derive(Default)]
struct State {
    remote: Vec<RemotePreset>,
    index_started: bool,
    index_error: Option<String>,
    next_token: u64,
    results: HashMap<u64, Result<PresetDownload, String>>,
    /// O cache em memória da web (SHA-256 -> bytes).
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

/// Os presets remotos do catálogo agora (cache ou download).
pub fn remote_presets() -> Vec<RemotePreset> {
    read_state(|s| s.remote.clone())
}

/// Por que o índice não pôde ser lido, quando não pôde.
pub fn index_error() -> Option<String> {
    read_state(|s| s.index_error.clone())
}

fn index_url() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(url) = std::env::var("ORB_PRESET_INDEX_URL")
        && !url.is_empty()
    {
        return url;
    }
    INDEX_URL.to_string()
}

fn library_off() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("ORB_PRESET_LIBRARY").is_ok_and(|v| v == "off") {
        return true;
    }
    false
}

/// Inicia o download do índice em segundo plano, uma vez por processo: o
/// índice em cache lista na hora, o novo substitui quando chega. Chamado
/// no primeiro frame de todo app que mostra a janela Master.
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

fn publish_index(remote: Vec<RemotePreset>) {
    write_state(|s| {
        s.remote = remote;
        s.index_error = None;
    });
}

fn publish_index_error(error: String) {
    write_state(|s| {
        if s.remote.is_empty() {
            s.index_error = Some(error);
        }
    });
}

/// Baixa um preset remoto pelo nome em segundo plano; o token consulta
/// [`poll_preset`]. `None` quando o nome não é um preset remoto.
pub fn request_preset(name: &str) -> Option<u64> {
    let preset = read_state(|s| s.remote.iter().find(|p| p.name == name).cloned())?;
    let token = write_state(|s| {
        s.next_token += 1;
        s.next_token
    });
    #[cfg(not(target_arch = "wasm32"))]
    native::download_preset(token, preset, index_url());
    #[cfg(target_arch = "wasm32")]
    web::download_preset(token, preset, index_url());
    Some(token)
}

/// A resposta de um preset pedido, quando chega (consumida: consulte até
/// vir `Some`).
pub fn poll_preset(token: u64) -> Option<Result<PresetDownload, String>> {
    write_state(|s| s.results.remove(&token))
}

fn publish_result(token: u64, result: Result<PresetDownload, String>) {
    write_state(|s| {
        s.results.insert(token, result);
    });
}

// ---- nativo: ureq + cache em disco ------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::*;

    /// Onde o índice e os presets cacheiam:
    /// `~/.cache/reborn-338/mastering-presets`, `ORB_PRESET_CACHE_DIR`
    /// para testes.
    pub fn cache_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("ORB_PRESET_CACHE_DIR")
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
        base.join("reborn-338").join("mastering-presets")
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

    pub fn load_index(url: String) {
        let spawned = std::thread::Builder::new()
            .name("preset-library-index".into())
            .spawn(move || {
                let cache = cache_dir();
                if let Ok(text) = std::fs::read_to_string(cache.join("index.json"))
                    && let Ok(remote) = parse_index(&text)
                {
                    publish_index(remote);
                }
                match get(&url).and_then(|bytes| {
                    let text = String::from_utf8(bytes.clone())
                        .map_err(|e| format!("o índice de presets não é UTF-8: {e}"))?;
                    parse_index(&text).map(|remote| (bytes, remote))
                }) {
                    Ok((bytes, remote)) => {
                        let _ = std::fs::create_dir_all(&cache);
                        let _ = std::fs::write(cache.join("index.json"), &bytes);
                        publish_index(remote);
                    }
                    Err(e) => publish_index_error(e),
                }
            });
        if spawned.is_err() {
            publish_index_error("não consegui iniciar o download do índice de presets".into());
        }
    }

    /// Um preset de uma base e um cache (os testes apontam os dois para um
    /// servidor local e um diretório temporário): o arquivo em cache
    /// quando ainda confere, senão um download verificado antes de
    /// cachear (escrito ao lado, depois renomeado).
    pub fn fetch_preset(
        cache: &Path,
        base: &str,
        preset: &RemotePreset,
    ) -> Result<PresetDownload, String> {
        let path = cache.join(format!("{}.json", preset.id));
        if let Ok(bytes) = std::fs::read(&path)
            && let Ok(got) = check_preset(preset, &bytes)
        {
            return Ok(got);
        }
        let bytes = get(&format!("{base}/{}", preset.file))?;
        let got = check_preset(preset, &bytes)?;
        let _ = std::fs::create_dir_all(cache);
        let tmp = path.with_extension("part");
        if std::fs::write(&tmp, &bytes).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
        Ok(got)
    }

    pub fn download_preset(token: u64, preset: RemotePreset, index_url: String) {
        let spawned = std::thread::Builder::new()
            .name("preset-library-preset".into())
            .spawn(move || {
                let result = fetch_preset(&cache_dir(), &base_of(&index_url), &preset);
                publish_result(token, result);
            });
        if spawned.is_err() {
            publish_result(
                token,
                Err("não consegui iniciar o download do preset".into()),
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::cache_dir;

// ---- web: fetch + Cache API + índice no localStorage -------------------------

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;

    use super::*;

    const CACHE_NAME: &str = "reborn-mastering-presets";
    const INDEX_KEY: &str = "/OpenRB-338/mastering-preset-index.json";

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
                    .map_err(|e| format!("o índice de presets não é UTF-8: {e}"))?;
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

    pub fn download_preset(token: u64, preset: RemotePreset, index_url: String) {
        wasm_bindgen_futures::spawn_local(async move {
            let base = base_of(&index_url);
            let result = load_preset(&base, &preset).await;
            publish_result(token, result);
        });
    }

    /// Um preset: memória, depois a Cache API (conferida de novo), depois
    /// a rede (verificado antes de cachear em qualquer lugar).
    async fn load_preset(base: &str, preset: &RemotePreset) -> Result<PresetDownload, String> {
        if let Some(bytes) = read_state(|s| s.memory.get(&preset.sha256).cloned())
            && let Ok(got) = check_preset(preset, &bytes)
        {
            return Ok(got);
        }
        let key = format!("orb-mastering-preset/sha256/{}", preset.sha256);
        let cache = open_cache().await;
        if let Some(c) = &cache
            && let Ok(r) = call_await(c, "match", &js_sys::Array::of1(&key.clone().into())).await
            && let Ok(r) = r.dyn_into::<web_sys::Response>()
            && let Ok(p) = r.array_buffer()
            && let Ok(buf) = wasm_bindgen_futures::JsFuture::from(p).await
        {
            let bytes = js_sys::Uint8Array::new(&buf).to_vec();
            if let Ok(got) = check_preset(preset, &bytes) {
                return Ok(got);
            }
            let _ = call_await(c, "delete", &js_sys::Array::of1(&key.clone().into())).await;
        }
        let bytes = fetch_bytes(&format!("{base}/{}", preset.file)).await?;
        let got = check_preset(preset, &bytes)?;
        write_state(|s| {
            s.memory.insert(preset.sha256.clone(), bytes.clone());
        });
        if let Some(c) = &cache
            && let Ok(r) = web_sys::Response::new_with_opt_u8_array(Some(&mut bytes.clone()))
        {
            let args = js_sys::Array::of2(&key.into(), &r);
            let _ = call_await(c, "put", &args).await;
        }
        Ok(got)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset_json(name: &str) -> String {
        let mb = MasterBusSettings::preset(orb_engine::mastering::MasterPreset::HardTechno);
        serde_json::json!({
            "format": "reborn-mastering-preset",
            "version": 1,
            "id": "teste-online-01",
            "name": name,
            "style": "hard-techno",
            "master_bus": mb,
        })
        .to_string()
    }

    fn index_json(presets: &str) -> String {
        format!(r#"{{"format":"reborn-mastering-preset-index","version":1,"presets":[{presets}]}}"#)
    }

    fn entry_json(id: &str, name: &str, body: &str) -> String {
        format!(
            r#"{{"id":"{id}","name":"{name}","style":"hard-techno","file":"mastering/presets/{id}.json","sha256":"{}","size":{}}}"#,
            sha256_hex(body.as_bytes()),
            body.len()
        )
    }

    /// O índice que o gerador publica (os 14 embutidos, com os nomes
    /// embutidos) lista inteiro: cada remoto substitui o embutido do
    /// mesmo nome no seletor, então a biblioteca online não nasce vazia
    /// e atualizar um preset no GitHub atualiza o app.
    #[test]
    fn parse_index_lists_the_generated_index_and_overrides_embedded() {
        let mut entries = Vec::new();
        for preset in MasterBusSettings::PRESETS {
            let body = preset_json(preset.name());
            let id = preset.name().to_lowercase().replace(' ', "-");
            entries.push(entry_json(&id, preset.name(), &body));
        }
        let remote = parse_index(&index_json(&entries.join(","))).unwrap();
        assert_eq!(remote.len(), MasterBusSettings::PRESETS.len());
        assert_eq!(remote[0].name, "Hard Techno");
        // todos substituídos: nenhum embutido lista ao lado do remoto
        assert!(visible_embedded(&remote).is_empty());
        // sem remoto, todos os embutidos listam
        assert_eq!(
            visible_embedded(&[]).len(),
            MasterBusSettings::PRESETS.len()
        );
        // um override só esconde o embutido dele
        let one = parse_index(&index_json(&entry_json(
            "hard-techno",
            "Hard Techno",
            &preset_json("Hard Techno"),
        )))
        .unwrap();
        let visible = visible_embedded(&one);
        assert_eq!(visible.len(), MasterBusSettings::PRESETS.len() - 1);
        assert!(!visible.contains(&MasterPreset::HardTechno));
        // o mesmo nome de novo no índice: a entrada posterior substitui
        let body = preset_json("Teste Online 01");
        let first = entry_json("teste-online-01", "Teste Online 01", &body);
        let second = entry_json("teste-online-02", "Teste Online 01", &body);
        let remote = parse_index(&index_json(&format!("{first},{second}"))).unwrap();
        assert_eq!(remote.len(), 1);
        assert_eq!(remote[0].id, "teste-online-02");
    }

    #[test]
    fn parse_index_drops_unsafe_and_rejects_a_long_name_in_portuguese() {
        let body = preset_json("Teste Online 01");
        let good = entry_json("teste-online-01", "Teste Online 01", &body);
        let escape = entry_json("escape-01", "Escape 01", &body)
            .replace("mastering/presets/escape-01.json", "../escape.json");
        let remote = parse_index(&index_json(&format!("{good},{escape}"))).unwrap();
        assert_eq!(remote.len(), 1);
        assert_eq!(remote[0].name, "Teste Online 01");
        assert!(parse_index("{}").is_err());
        assert!(parse_index("not json").is_err());
        assert_eq!(
            base_of(INDEX_URL),
            "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main"
        );
        // nome com mais de 64 bytes: erro em português, nunca omissão
        // silenciosa do nome ao salvar no chunk MBUS (bytes, não letras:
        // "ã" são 2 bytes)
        let long = "ã".repeat(33);
        assert_eq!(long.len(), 66);
        let entry = entry_json("longo-01", &long, &body);
        let err = parse_index(&index_json(&entry)).unwrap_err();
        assert!(err.contains("66 bytes"), "{err}");
        assert!(err.contains("limite de 64 bytes"), "{err}");
        assert!(parse_preset(&long, body.as_bytes()).is_err());
        // exatamente 64 bytes cabe
        let exact = "a".repeat(64);
        let entry = entry_json("exato-01", &exact, &body);
        assert_eq!(parse_index(&index_json(&entry)).unwrap().len(), 1);
    }

    #[test]
    fn parse_preset_reads_the_master_bus_and_rejects_bad_files() {
        let body = preset_json("Teste Online 01");
        let got = parse_preset("Teste Online 01", body.as_bytes()).unwrap();
        assert_eq!(
            got.master_bus,
            MasterBusSettings::preset(orb_engine::mastering::MasterPreset::HardTechno)
        );
        assert!(got.machine_strips.is_none());
        assert!(parse_preset("x", b"{}").is_err());
        assert!(parse_preset("x", b"not json").is_err());
    }

    /// C-05: preset online com valor extremo (bus e strips) entra
    /// clampado na leitura, não cru no DSP.
    #[test]
    fn parse_preset_clampa_extremo_do_bus_e_dos_strips() {
        let mb = MasterBusSettings {
            lim_input_db: 1e30,
            glue_ratio: 1e30,
            ..Default::default()
        };
        let mut ms = orb_engine::mastering::MachineStripSettings::default();
        ms.strips[0].comp_ratio = 1e30;
        ms.strips[0].sat_mix = 99.0;
        let body = serde_json::json!({
            "format": "reborn-mastering-preset",
            "version": 1,
            "id": "extremo-01",
            "name": "Extremo",
            "style": "hard-techno",
            "master_bus": mb,
            "machine_strips": ms,
        })
        .to_string();
        let got = parse_preset("Extremo", body.as_bytes()).unwrap();
        assert_eq!(got.master_bus.lim_input_db, 24.0);
        assert_eq!(got.master_bus.glue_ratio, 20.0);
        let strip = got.machine_strips.unwrap().strips[0];
        assert_eq!(strip.comp_ratio, 20.0);
        assert_eq!(strip.sat_mix, 1.0);
    }

    /// Servidor HTTP local (o padrão do kit_library): download, SHA-256,
    /// cache em disco, depois offline do cache com o servidor fora.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn download_verify_cache_and_offline() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let body = preset_json("Teste Online 01");
        let preset = parse_index(&index_json(&entry_json(
            "teste-online-01",
            "Teste Online 01",
            &body,
        )))
        .unwrap()
        .remove(0);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let bytes = body.into_bytes();
        std::thread::spawn(move || {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let mut req = [0u8; 1024];
            let _ = sock.read(&mut req);
            let _ = write!(
                sock,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            );
            let _ = sock.write_all(&bytes);
        });
        let cache =
            std::env::temp_dir().join(format!("orb-preset-library-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let got = native::fetch_preset(&cache, &format!("http://{addr}"), &preset).unwrap();
        assert_eq!(got.name, "Teste Online 01");
        assert!(cache.join("teste-online-01.json").exists());
        // offline: uma base morta ainda serve o cache verificado
        let got = native::fetch_preset(&cache, "http://127.0.0.1:1", &preset).unwrap();
        assert_eq!(got.name, "Teste Online 01");
        // cache corrompido não aplica: rebaixa, e offline isso falha
        std::fs::write(cache.join("teste-online-01.json"), b"lixo").unwrap();
        assert!(native::fetch_preset(&cache, "http://127.0.0.1:1", &preset).is_err());
        let _ = std::fs::remove_dir_all(&cache);
    }
}
