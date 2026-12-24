//! Kits 808/909 masterizados por voz: o núcleo (índice, tratamento,
//! embutido) vive em `orb_cli::drum_kit_mastering`, compartilhado com
//! o `orb render`; aqui fica só a busca do índice publicado
//! (cache/rede), que o CLI não faz.

pub use orb_cli::drum_kit_mastering::*;

/// Worker nativo: espera o índice v2 pousar antes de concluir que
/// um kit não tem pack (prioridade do kit baixado, Elton 20/12) —
/// sem isso, abrir a música cedo demais caía para o mod instalado
/// mesmo com o pack em cache. Teto curto: offline, o fallback
/// (mod instalado, depois Standard) não fica preso esperando.
#[cfg(not(target_arch = "wasm32"))]
pub fn wait_for_pack_index(names: &[String; 2]) {
    if std::env::var("ORB_DRUM_KIT_MASTERING").is_ok_and(|v| v == "off") {
        return;
    }
    ensure_index();
    if pack_index_landed() || names.iter().any(|n| has_pack(n)) {
        return;
    }
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if pack_index_landed() || names.iter().any(|n| has_pack(n)) {
            return;
        }
    }
}

/// Inicia o download do índice em segundo plano, uma vez por processo
/// (cache primeiro). Chamado no primeiro frame, como os kits 707.
pub fn ensure_index() {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("ORB_DRUM_KIT_MASTERING").is_ok_and(|v| v == "off") {
        return;
    }
    if !mark_started() {
        return;
    }
    // fallback embutido já: tratado desde a primeira abertura, mesmo
    // sem cache e sem rede; cache/rede substituem quando pousarem
    ensure_embedded();
    #[cfg(not(target_arch = "wasm32"))]
    native::load_index();
    #[cfg(target_arch = "wasm32")]
    web::load_index();
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    fn cache_file() -> PathBuf {
        if let Ok(dir) = std::env::var("ORB_DRUM_KIT_CACHE_DIR")
            && !dir.is_empty()
        {
            return PathBuf::from(dir).join("index.json");
        }
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("reborn-338").join("drum-kits").join("index.json")
    }

    pub fn load_index() {
        let url = std::env::var("ORB_DRUM_KIT_INDEX_URL")
            .ok()
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| INDEX_URL.to_string());
        let spawned = std::thread::Builder::new()
            .name("drum-kit-mastering-index".into())
            .spawn(move || {
                let cache = cache_file();
                if let Ok(text) = std::fs::read_to_string(&cache)
                    && let Ok(kits) = parse_index(&text)
                {
                    publish(kits);
                }
                let agent: ureq::Agent = ureq::Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(60)))
                    .build()
                    .into();
                // sem rede o embutido/cache já toca tratado; a busca
                // repete em segundo plano (1 min, depois 5 min) até o
                // índice novo pousar — nunca banner de erro
                let mut wait = Duration::from_secs(60);
                loop {
                    // retried like the collection download (radio::fetch)
                    let mut fetched = Err(format!("GET {url}: sem tentativa"));
                    // download_urls orders by ref: a branch raw first, a
                    // commit jsDelivr first (21/12/2026)
                    let urls = crate::collection::download_urls(&url);
                    for attempt in 0..4 {
                        let url = &urls[(attempt / 2).min(urls.len() - 1)];
                        if attempt > 0 {
                            std::thread::sleep(std::time::Duration::from_millis(
                                400 * attempt as u64,
                            ));
                        }
                        fetched = agent
                            .get(url.as_str())
                            .call()
                            .map_err(|e| format!("GET {url}: {e}"))
                            .and_then(|mut r| {
                                r.body_mut()
                                    .read_to_vec()
                                    .map_err(|e| format!("GET {url}: {e}"))
                            });
                        if fetched.is_ok() {
                            break;
                        }
                    }
                    let fetched = fetched.and_then(|bytes| {
                        let text = String::from_utf8(bytes.clone())
                            .map_err(|e| format!("índice de kits tratados não é UTF-8: {e}"))?;
                        parse_index(&text).map(|kits| (bytes, kits))
                    });
                    match fetched {
                        Ok((bytes, kits)) => {
                            if let Some(dir) = cache.parent() {
                                let _ = std::fs::create_dir_all(dir);
                            }
                            let tmp = cache.with_extension(format!("part-{}", std::process::id()));
                            if std::fs::write(&tmp, &bytes).is_ok() {
                                let _ = std::fs::rename(&tmp, &cache);
                            }
                            publish(kits);
                            // kit novo publicado aparece com o app
                            // aberto, sem restart nem update (E-KIT-12):
                            // refaz a busca a cada 15 min
                            std::thread::sleep(Duration::from_secs(900));
                            wait = Duration::from_secs(60);
                        }
                        Err(e) => {
                            publish_error(e);
                            std::thread::sleep(wait);
                            wait = Duration::from_secs(300);
                        }
                    }
                }
            });
        if spawned.is_err() {
            publish_error("não consegui iniciar o download do índice de kits tratados".into());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;

    const INDEX_KEY: &str = "/OpenRB-338/drum-kit-mastering-index.json";

    fn storage_get(key: &str) -> Option<String> {
        web_sys::window()?
            .local_storage()
            .ok()??
            .get_item(key)
            .ok()?
    }

    fn storage_set(key: &str, value: &str) {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.set_item(key, value);
        }
    }

    async fn sleep_ms(ms: i32) {
        if let Some(w) = web_sys::window() {
            let p = js_sys::Promise::new(&mut |res, _| {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
            });
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        }
    }

    pub fn load_index() {
        if let Some(text) = storage_get(INDEX_KEY)
            && let Ok(kits) = parse_index(&text)
        {
            publish(kits);
        }
        wasm_bindgen_futures::spawn_local(async move {
            // sem rede o embutido/cache já toca tratado; repete em
            // segundo plano (1 min, depois 5 min) até pousar, sem banner
            let mut wait_ms = 60_000;
            loop {
                // retried like the collection download (web.rs fetch_file)
                let mut fetched = Err("sem tentativa".to_string());
                // download_urls orders by ref: a branch raw first, a
                // commit jsDelivr first (21/12/2026)
                let urls = crate::collection::download_urls(INDEX_URL);
                for attempt in 0..4 {
                    let url = urls[(attempt / 2).min(urls.len() - 1)].clone();
                    if attempt > 0 {
                        sleep_ms(400 * attempt as i32).await;
                    }
                    fetched = async {
                        let w = web_sys::window().ok_or("sem janela do navegador")?;
                        let init = web_sys::RequestInit::new();
                        init.set_cache(web_sys::RequestCache::NoCache);
                        let resp = wasm_bindgen_futures::JsFuture::from(
                            w.fetch_with_str_and_init(&url, &init),
                        )
                        .await
                        .map_err(|e| format!("GET {url}: {e:?}"))?;
                        let resp: web_sys::Response = wasm_bindgen::JsCast::dyn_into(resp)
                            .map_err(|_| "não é uma resposta")?;
                        if !resp.ok() {
                            return Err(format!("GET {url}: HTTP {}", resp.status()));
                        }
                        let buf = wasm_bindgen_futures::JsFuture::from(
                            resp.array_buffer().map_err(|e| format!("{e:?}"))?,
                        )
                        .await
                        .map_err(|e| format!("{e:?}"))?;
                        let bytes = js_sys::Uint8Array::new(&buf).to_vec();
                        let text = String::from_utf8(bytes)
                            .map_err(|e| format!("índice de kits tratados não é UTF-8: {e}"))?;
                        parse_index(&text).map(|kits| (text, kits))
                    }
                    .await;
                    if fetched.is_ok() {
                        break;
                    }
                }
                match fetched {
                    Ok((text, kits)) => {
                        storage_set(INDEX_KEY, &text);
                        publish(kits);
                        // kit novo aparece com a pagina aberta
                        // (E-KIT-12): refaz a busca a cada 15 min
                        sleep_ms(900_000).await;
                        wait_ms = 60_000;
                    }
                    Err(e) => {
                        publish_error(e);
                        sleep_ms(wait_ms).await;
                        wait_ms = 300_000;
                    }
                }
            }
        });
    }
}
