//! Pack de samples 808/909 sem mod `.rbm` (Elton, 18/12): os samples
//! de cada kit foram extraídos dos mods e publicados sample a sample
//! no GitHub (`reborn-338-samples`, `drum-kits/pack/<sha256>.aif`,
//! endereçados pelo conteúdo), com o índice v2 de
//! [`crate::drum_kit_mastering`] apontando arquivo/SHA-256/tamanho de
//! cada slot. A música que nomeia o kit baixa só os samples da
//! máquina que precisa, confere cada um (tamanho + SHA-256 + AIFF
//! decodificável) e guarda no cache — baixou uma vez, fica na pasta
//! e a próxima abertura é offline, sem baixar de novo e sem precisar
//! do arquivo `.rbm`. Slot que o pack não tem vem do kit embutido,
//! como num mod. Sem pack publicado (índice v1) ou com o download
//! falhando, quem chama cai para o caminho antigo (mod local/baixado)
//! e depois para o Standard com aviso — a música nunca morre pelo kit.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use orb_engine::samples::{COUNT, FIRST_ID, NAMES_808, NAMES_909, Sample, SampleSet};
use sha2::{Digest, Sha256};

use crate::drum_kit_mastering::{PackSlot, pack_slots};

/// A base dos packs no GitHub (o `file` do índice é relativo a ela).
pub const PACK_BASE: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/drum-kits/";

/// Um pack carregado: o conjunto composto da máquina e os AIFF crus
/// de cada slot (o VST guarda os bytes no estado do projeto, como
/// guarda os do mod — reabre offline, sem `.rbm` e sem rede).
#[derive(Clone)]
pub struct PackKit {
    pub samples: Arc<SampleSet>,
    pub slots: Vec<(String, Vec<u8>)>,
}

/// A atribuição de pack de uma máquina (nome + AIFF crus por slot):
/// o que o editor entrega ao plugin para o estado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackAssignment {
    pub name: String,
    pub slots: Vec<(String, Vec<u8>)>,
}

/// Os samples de uma atribuição de pack já aplicada (slots crus):
/// o export compõe daqui o kit que toca, sem rebaixar nada.
pub fn assignment_samples(
    assignment: &PackAssignment,
    machine: usize,
    builtin: &Arc<SampleSet>,
) -> Option<Arc<SampleSet>> {
    let mut samples = Vec::with_capacity(assignment.slots.len());
    for (slot, bytes) in &assignment.slots {
        samples.push((slot.clone(), Sample::from_aiff(bytes).ok()?));
    }
    if samples.is_empty() {
        return None;
    }
    Some(composed(builtin, machine, samples))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Um sample do pack conferido: tamanho, SHA-256 e AIFF que decodifica.
/// Nada não conferido entra no cache nem toca.
pub fn checked_sample(slot: &PackSlot, bytes: &[u8]) -> Result<Sample, String> {
    if bytes.len() as u64 != slot.size {
        return Err(format!(
            "{}: tamanho {} != {} do índice",
            slot.file,
            bytes.len(),
            slot.size
        ));
    }
    if sha256_hex(bytes) != slot.sha256 {
        return Err(format!("{}: SHA-256 não confere", slot.file));
    }
    Sample::from_aiff(bytes).map_err(|e| format!("{}: AIFF inválido ({e})", slot.file))
}

/// O conjunto da máquina a partir do pack: os slots do pack por cima
/// do kit embutido (o resto, a outra máquina e o startup, como num
/// mod que não tem todos os slots).
pub fn composed(
    builtin: &Arc<SampleSet>,
    machine: usize,
    samples: Vec<(String, Sample)>,
) -> Arc<SampleSet> {
    let names: &[&str] = if machine == 0 { &NAMES_808 } else { &NAMES_909 };
    let first = if machine == 0 {
        FIRST_ID
    } else {
        FIRST_ID + 25
    };
    let mut out: Vec<Arc<Sample>> = (0..COUNT)
        .map(|i| builtin.shared(FIRST_ID + i as u16))
        .collect();
    for (slot, sample) in samples {
        if let Some(i) = names.iter().position(|n| n.eq_ignore_ascii_case(&slot)) {
            out[(first + i as u16 - FIRST_ID) as usize] = Arc::new(sample);
        }
    }
    Arc::new(SampleSet::from_shared(out))
}

/// O conjunto da máquina a partir dos AIFF crus guardados (estado do
/// VST): cada slot decodifica ou o erro nomeia o slot — nada toca
/// pela metade.
pub fn composed_from_bytes(
    builtin: &Arc<SampleSet>,
    machine: usize,
    slots: &[(String, Vec<u8>)],
) -> Result<Arc<SampleSet>, String> {
    let mut samples = Vec::with_capacity(slots.len());
    for (slot, bytes) in slots {
        let sample = Sample::from_aiff(bytes)
            .map_err(|e| format!("pack: slot {slot} não decodifica ({e})"))?;
        samples.push((slot.clone(), sample));
    }
    Ok(composed(builtin, machine, samples))
}

/// A URL de um sample do pack (jsDelivr primeiro, raw de reserva,
/// como todo download da coleção).
pub fn slot_urls(slot: &PackSlot) -> Vec<String> {
    crate::collection::download_urls(&format!("{PACK_BASE}{}", slot.file))
}

/// O pack de uma máquina com um baixador qualquer (o Live PA passa o
/// dele, com retry; a web passa o fetch do navegador): cache de
/// memória por SHA-256 primeiro, download só do que falta, cada
/// sample conferido antes de tocar. `None` quando o kit não tem pack
/// nessa máquina (índice v1), para quem chama cair para o mod.
pub async fn fetch_pack_with<F, Fut>(
    name: &str,
    machine: usize,
    builtin: &Arc<SampleSet>,
    mut download: F,
) -> Option<Result<PackKit, String>>
where
    F: FnMut(&PackSlot, String) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<u8>, String>>,
{
    let slots = pack_slots(name, machine);
    if slots.is_empty() {
        return None;
    }
    let mut samples = Vec::with_capacity(slots.len());
    let mut raw = Vec::with_capacity(slots.len());
    for (slot_name, slot) in &slots {
        let bytes = match memory_get(&slot.sha256) {
            Some(bytes) => bytes,
            None => {
                let mut last = String::new();
                let mut got = None;
                for url in slot_urls(slot) {
                    match download(slot, url).await {
                        Ok(bytes) => {
                            got = Some(bytes);
                            break;
                        }
                        Err(e) => last = e,
                    }
                }
                let Some(bytes) = got else {
                    return Some(Err(format!(
                        "pack de \"{name}\": {} não baixou ({last})",
                        slot.file
                    )));
                };
                bytes
            }
        };
        match checked_sample(slot, &bytes) {
            Ok(sample) => {
                memory_put(slot.sha256.clone(), bytes.clone());
                raw.push((slot_name.clone(), bytes));
                samples.push((slot_name.clone(), sample));
            }
            Err(e) => return Some(Err(format!("pack de \"{name}\": {e}"))),
        }
    }
    Some(Ok(PackKit {
        samples: composed(builtin, machine, samples),
        slots: raw,
    }))
}

fn memory() -> &'static RwLock<HashMap<String, Vec<u8>>> {
    static MEMORY: OnceLock<RwLock<HashMap<String, Vec<u8>>>> = OnceLock::new();
    MEMORY.get_or_init(|| RwLock::new(HashMap::new()))
}

fn memory_get(sha256: &str) -> Option<Vec<u8>> {
    memory()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(sha256)
        .cloned()
}

fn memory_put(sha256: String, bytes: Vec<u8>) {
    let mut m = memory().write().unwrap_or_else(|e| e.into_inner());
    // teto do cache em memória (web): passou de 64 MiB, limpa e
    // começa de novo — o próximo kit baixa/cacheia outra vez
    let total: usize = m.values().map(|v| v.len()).sum();
    if total + bytes.len() > 64 * 1024 * 1024 {
        m.clear();
    }
    m.insert(sha256, bytes);
}

// ---- nativo: cache em disco primeiro, download só do que falta -----------

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::*;

    /// Onde os packs cacheiam: ao lado do índice de kits tratados
    /// (`~/.cache/reborn-338/drum-kits/pack/<sha256>.aif`; no APK, a
    /// mesma pasta de cache do app). `ORB_DRUM_KIT_CACHE_DIR` aponta
    /// os testes para uma pasta temporária.
    pub fn cache_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("ORB_DRUM_KIT_CACHE_DIR")
            && !dir.is_empty()
        {
            return PathBuf::from(dir).join("pack");
        }
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("reborn-338").join("drum-kits").join("pack")
    }

    fn download(url: &str, limit: u64) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .into();
        let mut last = String::new();
        // jsDelivr primeiro, raw de reserva, duas tentativas cada
        let urls = crate::collection::download_urls(url);
        for attempt in 0..4 {
            let url = &urls[(attempt / 2).min(urls.len() - 1)];
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(400 * attempt as u64));
            }
            match agent
                .get(url.as_str())
                .call()
                .map_err(|e| format!("GET {url}: {e}"))
                .and_then(|mut r| {
                    // leitura limitada ao tamanho do índice (+1 para
                    // detectar excesso): servidor quebrado não aloca
                    // sem teto no worker
                    use std::io::Read;
                    let mut buf = Vec::new();
                    r.body_mut()
                        .as_reader()
                        .take(limit + 1)
                        .read_to_end(&mut buf)
                        .map_err(|e| format!("GET {url}: {e}"))?;
                    if buf.len() as u64 > limit {
                        return Err(format!("GET {url}: maior que o índice"));
                    }
                    Ok(buf)
                }) {
                Ok(bytes) => return Ok(bytes),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// Um sample: o arquivo do cache quando ainda confere (offline,
    /// sem baixar de novo), senão o download conferido e guardado
    /// (escrito ao lado e renomeado, nunca um arquivo pela metade).
    pub fn load_slot(cache: &Path, slot: &PackSlot) -> Result<(Sample, Vec<u8>), String> {
        let path = cache.join(format!("{}.aif", slot.sha256));
        // tamanho conferido no metadado antes de ler: arquivo
        // gigante no cache nunca é alocado inteiro
        if std::fs::metadata(&path).is_ok_and(|m| m.len() == slot.size)
            && let Ok(bytes) = std::fs::read(&path)
            && let Ok(sample) = checked_sample(slot, &bytes)
        {
            return Ok((sample, bytes));
        }
        let bytes = download(&format!("{PACK_BASE}{}", slot.file), slot.size)?;
        let sample = checked_sample(slot, &bytes)?;
        // guardar é o melhor esforço: cache somente-leitura não
        // impede o kit de tocar
        if std::fs::create_dir_all(cache).is_ok() {
            let tmp = cache.join(format!(
                ".{}-{}-{:?}.part",
                slot.sha256,
                std::process::id(),
                std::thread::current().id()
            ));
            if std::fs::write(&tmp, &bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        Ok((sample, bytes))
    }

    /// O pack de uma máquina, bloqueante (worker fora da UI): `None`
    /// sem pack publicado nessa máquina.
    pub fn fetch_pack_in(
        cache: &Path,
        name: &str,
        machine: usize,
        builtin: &Arc<SampleSet>,
    ) -> Option<Result<PackKit, String>> {
        let slots = pack_slots(name, machine);
        if slots.is_empty() {
            return None;
        }
        let mut samples = Vec::with_capacity(slots.len());
        let mut raw = Vec::with_capacity(slots.len());
        for (slot_name, slot) in &slots {
            match load_slot(cache, slot) {
                Ok((sample, bytes)) => {
                    raw.push((slot_name.clone(), bytes));
                    samples.push((slot_name.clone(), sample));
                }
                Err(e) => return Some(Err(format!("pack de \"{name}\": {e}"))),
            }
        }
        Some(Ok(PackKit {
            samples: composed(builtin, machine, samples),
            slots: raw,
        }))
    }

    pub fn fetch_pack(
        name: &str,
        machine: usize,
        builtin: &Arc<SampleSet>,
    ) -> Option<Result<PackKit, String>> {
        fetch_pack_in(&cache_dir(), name, machine, builtin)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{cache_dir, fetch_pack, fetch_pack_in, load_slot};

// ---- web: Cache API primeiro, download só do que falta -------------------
//
// O mesmo "baixou uma vez, fica na pasta" da web: cada sample mora na
// Cache API pela chave do SHA-256 (como os kits da 707), conferido de
// novo ao sair; sem Cache API vale o cache de memória da sessão.

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use wasm_bindgen::{JsCast, JsValue};

    use super::*;

    const CACHE_NAME: &str = "reborn-drum-kit-pack";

    type PackResults = HashMap<u64, [Option<Result<PackKit, String>>; 2]>;

    thread_local! {
        static RESULTS: RefCell<PackResults> = RefCell::new(HashMap::new());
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
        let caches = js_sys::Reflect::get(&web_sys::window()?.into(), &"caches".into()).ok()?;
        if caches.is_undefined() || caches.is_null() {
            return None;
        }
        call_await(&caches, "open", &js_sys::Array::of1(&CACHE_NAME.into()))
            .await
            .ok()
    }

    async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
        let w = web_sys::window().ok_or("sem janela do navegador")?;
        let init = web_sys::RequestInit::new();
        init.set_cache(web_sys::RequestCache::NoCache);
        let resp = wasm_bindgen_futures::JsFuture::from(w.fetch_with_str_and_init(url, &init))
            .await
            .map_err(|e| format!("GET {url}: {}", js_text(e)))?;
        let resp: web_sys::Response = resp
            .dyn_into()
            .map_err(|_| "não é uma resposta".to_string())?;
        if !resp.ok() {
            return Err(format!("GET {url}: HTTP {}", resp.status()));
        }
        let buf = wasm_bindgen_futures::JsFuture::from(resp.array_buffer().map_err(js_text)?)
            .await
            .map_err(js_text)?;
        Ok(js_sys::Uint8Array::new(&buf).to_vec())
    }

    /// Um slot: memória, Cache API (conferido de novo), rede (conferido
    /// antes de cachear em qualquer lugar).
    async fn load_slot_web(slot: &PackSlot, url: String) -> Result<Vec<u8>, String> {
        let key = format!("orb-drum-kit-pack/sha256/{}", slot.sha256);
        let cache = open_cache().await;
        if let Some(c) = &cache
            && let Ok(r) = call_await(c, "match", &js_sys::Array::of1(&key.clone().into())).await
            && let Ok(r) = r.dyn_into::<web_sys::Response>()
            && let Ok(p) = r.array_buffer()
            && let Ok(buf) = wasm_bindgen_futures::JsFuture::from(p).await
        {
            let bytes = js_sys::Uint8Array::new(&buf).to_vec();
            if checked_sample(slot, &bytes).is_ok() {
                return Ok(bytes);
            }
            let _ = call_await(c, "delete", &js_sys::Array::of1(&key.clone().into())).await;
        }
        let bytes = fetch_bytes(&url).await?;
        checked_sample(slot, &bytes)?;
        if let Some(c) = &cache
            && let Ok(r) = web_sys::Response::new_with_opt_u8_array(Some(&mut bytes.clone()))
        {
            let args = js_sys::Array::of2(&key.into(), &r);
            let _ = call_await(c, "put", &args).await;
        }
        Ok(bytes)
    }

    /// O pack de uma máquina na web (Live PA): Cache API primeiro.
    pub async fn fetch_pack_web(
        name: &str,
        machine: usize,
        builtin: &Arc<SampleSet>,
    ) -> Option<Result<PackKit, String>> {
        fetch_pack_with(name, machine, builtin, |slot, url| {
            let slot = slot.clone();
            async move { load_slot_web(&slot, url).await }
        })
        .await
    }

    /// Pede os packs das máquinas nomeadas (só as com pack publicado);
    /// o resultado pousa em [`poll_packs`] pelo token.
    pub fn request_packs(token: u64, names: [String; 2], want: [bool; 2], builtin: Arc<SampleSet>) {
        wasm_bindgen_futures::spawn_local(async move {
            let mut out: [Option<Result<PackKit, String>>; 2] = [None, None];
            for m in 0..2 {
                if !want[m] {
                    continue;
                }
                out[m] = fetch_pack_web(&names[m], m, &builtin).await;
            }
            RESULTS.with(|r| {
                r.borrow_mut().insert(token, out);
            });
        });
    }

    pub fn poll_packs(token: u64) -> Option<[Option<Result<PackKit, String>>; 2]> {
        RESULTS.with(|r| r.borrow_mut().remove(&token))
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::{fetch_pack_web, poll_packs, request_packs};

#[cfg(test)]
mod tests {
    use super::*;

    fn aiff(audio: &[i16]) -> Vec<u8> {
        // AIFF mono 16-bit mínimo que o leitor do motor aceita
        let mut d = Vec::new();
        let ssnd_len = 8 + audio.len() * 2;
        let form_len = 4 + (8 + 18) + (8 + ssnd_len);
        d.extend(b"FORM");
        d.extend((form_len as u32).to_be_bytes());
        d.extend(b"AIFFCOMM");
        d.extend(18u32.to_be_bytes());
        d.extend(1u16.to_be_bytes()); // canais
        d.extend((audio.len() as u32).to_be_bytes());
        d.extend(16u16.to_be_bytes()); // bits
        // 44100 Hz em float estendido de 80 bits
        d.extend([0x40, 0x0E, 0xAC, 0x44, 0, 0, 0, 0, 0, 0]);
        d.extend(b"SSND");
        d.extend((ssnd_len as u32).to_be_bytes());
        d.extend(0u32.to_be_bytes()); // offset
        d.extend(0u32.to_be_bytes()); // block size
        for s in audio {
            d.extend(s.to_be_bytes());
        }
        d
    }

    fn slot_of(bytes: &[u8]) -> PackSlot {
        PackSlot {
            file: format!("pack/{}.aif", sha256_hex(bytes)),
            sha256: sha256_hex(bytes),
            size: bytes.len() as u64,
        }
    }

    #[test]
    fn checked_sample_verifies_size_sha_and_aiff() {
        let bytes = aiff(&[1000, -1000, 500]);
        let slot = slot_of(&bytes);
        assert_eq!(
            checked_sample(&slot, &bytes).unwrap().audio(),
            &[1000, -1000, 500]
        );
        let mut bad = bytes.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0xFF;
        assert!(checked_sample(&slot, &bad).is_err(), "SHA errado cai");
        assert!(checked_sample(&slot, &bytes[..10]).is_err(), "tamanho cai");
    }

    #[test]
    fn composed_replaces_only_the_machine_slots() {
        let builtin = Arc::new(SampleSet::from_samples(
            (0..COUNT).map(|_| Sample::from_audio(&[7; 8])).collect(),
        ));
        let bd = Sample::from_audio(&[9000; 8]);
        let set = composed(&builtin, 0, vec![("BD".into(), bd)]);
        assert_eq!(set.get(FIRST_ID).audio(), &[9000; 8]);
        // outra máquina e startup intactos
        assert_eq!(set.get(FIRST_ID + 24).audio(), &[7; 8]);
        assert_eq!(set.get(FIRST_ID + 25).audio(), &[7; 8]);
    }

    #[test]
    fn composed_from_bytes_rebuilds_the_pack_offline() {
        // estado do VST: AIFF crus guardados compõem de novo
        let builtin = Arc::new(SampleSet::from_samples(
            (0..COUNT).map(|_| Sample::from_audio(&[7; 8])).collect(),
        ));
        let set = composed_from_bytes(&builtin, 1, &[("bd1".into(), aiff(&[8000; 8]))]).unwrap();
        assert_eq!(set.get(FIRST_ID + 25).audio(), &[8000; 8]);
        assert!(composed_from_bytes(&builtin, 0, &[("BD".into(), vec![1])]).is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn cache_first_loads_without_network() {
        // o sample já na pasta do cache toca sem baixar nada: a URL
        // do pack nem é consultada (o arquivo confere e volta)
        let bytes = aiff(&[1234; 16]);
        let slot = slot_of(&bytes);
        let dir = std::env::temp_dir().join(format!("reborn-pack-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{}.aif", slot.sha256)), &bytes).unwrap();
        let (sample, raw) = load_slot(&dir, &slot).expect("cache confere e carrega");
        assert_eq!(raw, bytes);
        assert_eq!(sample.audio(), &[1234; 16]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
