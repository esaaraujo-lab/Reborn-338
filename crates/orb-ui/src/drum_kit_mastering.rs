//! Kits 808/909 masterizados por voz (Elton, 15/12): todos os mods da
//! coleção foram extraídos e medidos slot a slot (peak/RMS/crest/
//! centroid/sub/DC); o tratamento de cada voz — ganho, passa-altas e
//! drive de soft-clip — vive num índice no GitHub
//! (`drum-kits/index.json` do `reborn-338-samples`, gerado por
//! `tools/drum-kits-mastered/build_index.py`). O seletor de kit carrega
//! o kit TRATADO: os samples do mod são processados em memória ao
//! carregar, o arquivo original nunca é tocado, e as 303 ficam fora
//! (só slots 808/909; o sample de startup fica como está). Índice novo no
//! repositório chega a todo app sem mudar o programa; offline vale o
//! cache e, sem cache nem rede, o índice embutido
//! (`assets/drum-kits-index.tsv`, cópia compacta do publicado) — o kit
//! tratado toca desde a primeira abertura e nenhuma falha de rede vira
//! banner de erro (Elton, 16/12: o print do Master Rack abria com
//! "Índice de kits tratados indisponível"). Cache/rede substituem o
//! embutido quando pousam; a busca repete em segundo plano até pousar.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use orb_engine::samples::{COUNT, FIRST_ID, NAMES_808, NAMES_909, Sample, SampleSet};

pub const INDEX_URL: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/drum-kits/index.json";

/// O tratamento de uma voz: `[gain_db, hpf_hz, drive]`.
pub type VoiceTreatment = [f32; 3];

/// Um sample do pack do kit (índice v2, Elton 18/12): o arquivo AIFF
/// extraído do mod, publicado sample a sample no GitHub
/// (`drum-kits/pack/<sha256>.aif`, endereçado pelo conteúdo — o mesmo
/// sample em vários kits é um arquivo só). Com o pack, a música toca
/// o kit sem precisar do mod `.rbm`: baixa só os samples da máquina,
/// confere SHA-256/tamanho e guarda no cache para a próxima vez.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackSlot {
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Clone, Default)]
struct KitTreatment {
    slots: [HashMap<String, VoiceTreatment>; 2],
    pack: [HashMap<String, PackSlot>; 2],
    /// Aparece na lista/picker de kits: kits da comunidade têm
    /// `listed: false` no índice — fora da lista, mas resolvem e
    /// baixam sob demanda quando a música pede. `None` num índice
    /// antigo sem o campo: classifica pelo nome.
    listed: Option<bool>,
    /// Nome de exibição (caixa original do índice) e estilo: a
    /// lista de kits 808/909 nasce daqui, não da coleção de mods.
    name: String,
    style: Option<String>,
}

/// Prefixos dos kits nossos (Black Tie/DnB/Hard Drum & Bass e os
/// especiais): o resto do índice é comunidade. Só classifica
/// quando o índice não traz o campo `listed`.
pub fn ours_by_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    ["black tie", "dnb", "hard drum & bass", "especial"]
        .iter()
        .any(|p| lower.starts_with(p))
}

/// Os kits nossos que a lista 808/909 oferece: `listed` do índice
/// (ou classificação pelo nome em índice antigo/embutido), com
/// nome de exibição e estilo. Comunidade/originais ficam fora da
/// lista — são mods, na aba de mods, baixados sob demanda quando
/// a música pede.
pub fn listed_kits() -> Vec<(String, Option<String>)> {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    let mut out: Vec<(String, Option<String>)> = s
        .kits
        .iter()
        .filter(|(k, t)| t.listed.unwrap_or_else(|| ours_by_name(k)))
        .map(|(_, t)| (t.name.clone(), t.style.clone()))
        .filter(|(name, _)| !name.is_empty())
        .collect();
    out.sort_by_key(|a| a.0.to_ascii_lowercase());
    out
}

#[derive(Default)]
struct State {
    kits: HashMap<String, KitTreatment>,
    started: bool,
    generation: u64,
    error: Option<String>,
    /// Um índice publicado (cache ou rede) já pousou, não só o
    /// embutido: quem espera o pack sabe que a ausência é definitiva.
    pack_index_landed: bool,
}

fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(State::default()))
}

fn key(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// Quantos kits tratados o índice conhece agora.
pub fn known() -> usize {
    state().read().unwrap_or_else(|e| e.into_inner()).kits.len()
}

/// A geração do índice: muda quando um índice novo pousa, para o frame
/// reaplicar o kit atual já tratado.
pub fn generation() -> u64 {
    state().read().unwrap_or_else(|e| e.into_inner()).generation
}

pub fn index_error() -> Option<String> {
    state()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .error
        .clone()
}

/// Se o mod `name` tem tratamento no índice.
pub fn has(name: &str) -> bool {
    state()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .kits
        .contains_key(&key(name))
}

/// Se a máquina (0 = 808, 1 = 909) tem voz tratada neste mod: 51
/// kits só têm 808, e escolher um deles na 909 toca cru.
pub fn has_machine(name: &str, machine: usize) -> bool {
    state()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .kits
        .get(&key(name))
        .is_some_and(|t| !t.slots[machine].is_empty())
}

/// Se o kit tem pack de samples publicado (índice v2) em alguma
/// máquina: com pack, a música não precisa do mod `.rbm`.
pub fn has_pack(name: &str) -> bool {
    state()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .kits
        .get(&key(name))
        .is_some_and(|t| !t.pack[0].is_empty() || !t.pack[1].is_empty())
}

/// Kit com pack publicado mas máquina vazia (sem sample e sem
/// tratamento nela — kit só-808 na 909): o Standard dessa máquina é
/// definitivo, não "missing" — não baixa o `.rbm` por ela
/// (revisor, 19/12).
pub fn pack_settled_empty(name: &str, machine: usize) -> bool {
    has_pack(name) && pack_slots(name, machine).is_empty() && !has_machine(name, machine)
}

/// Os samples do pack de uma máquina (slot, arquivo), em ordem de
/// slot; vazio quando o índice ainda é v1 (só tratamento) ou o kit
/// não tem pack nessa máquina.
pub fn pack_slots(name: &str, machine: usize) -> Vec<(String, PackSlot)> {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    let Some(t) = s.kits.get(&key(name)) else {
        return Vec::new();
    };
    let names: &[&str] = if machine == 0 { &NAMES_808 } else { &NAMES_909 };
    names
        .iter()
        .filter_map(|slot| {
            t.pack[machine]
                .get(&slot.to_ascii_lowercase())
                .map(|p| (slot.to_string(), p.clone()))
        })
        .collect()
}

fn parse_index(text: &str) -> Result<HashMap<String, KitTreatment>, String> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("índice de kits tratados: {e}"))?;
    if v.get("format").and_then(|f| f.as_str()) != Some("reborn-drum-kit-mastering-index") {
        return Err("índice de kits tratados: formato desconhecido".into());
    }
    let mut out = HashMap::new();
    for kit in v
        .get("kits")
        .and_then(|k| k.as_array())
        .into_iter()
        .flatten()
    {
        let Some(name) = kit.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let mut t = KitTreatment {
            listed: kit.get("listed").and_then(|l| l.as_bool()),
            name: name.to_string(),
            style: kit
                .get("style")
                .and_then(|s| s.as_str())
                .map(str::to_string),
            ..KitTreatment::default()
        };
        for (machine, mkey) in [(0usize, "808"), (1usize, "909")] {
            let Some(slots) = kit
                .get("slots")
                .and_then(|s| s.get(mkey))
                .and_then(|s| s.as_object())
            else {
                continue;
            };
            for (slot, params) in slots {
                // v1: [gain, hpf, drive]; v2 (pack): objeto com o
                // tratamento e o sample extraído (file/sha256/size)
                let (a, pack) = match params.as_array() {
                    Some(a) => (Some(a.clone()), None),
                    None => {
                        let a = params.get("treatment").and_then(|x| x.as_array()).cloned();
                        let pack = (|| {
                            let file = params.get("file")?.as_str()?.to_string();
                            let sha256 = params.get("sha256")?.as_str()?.to_ascii_lowercase();
                            let size = params.get("size")?.as_u64()?;
                            let safe = !file.is_empty()
                                && !file.starts_with('/')
                                && !file.contains("://")
                                && !file.contains('\\')
                                && file
                                    .split('/')
                                    .all(|p| !p.is_empty() && p != "." && p != "..");
                            (safe
                                && sha256.len() == 64
                                && sha256.chars().all(|c| c.is_ascii_hexdigit())
                                && size > 0
                                && size <= 16 * 1024 * 1024)
                                .then_some(PackSlot { file, sha256, size })
                        })();
                        (a, pack)
                    }
                };
                if let Some(pack) = pack {
                    t.pack[machine].insert(slot.to_ascii_lowercase(), pack);
                }
                let Some(a) = a else { continue };
                let get = |i: usize| {
                    a.get(i)
                        .and_then(|x| x.as_f64())
                        .filter(|x| x.is_finite())
                        .unwrap_or(0.0) as f32
                };
                t.slots[machine].insert(
                    slot.to_ascii_lowercase(),
                    [
                        get(0).clamp(-18.0, 18.0),
                        get(1).clamp(0.0, 800.0),
                        get(2).clamp(0.0, 1.0),
                    ],
                );
            }
        }
        if t.listed.is_some()
            || !t.slots[0].is_empty()
            || !t.slots[1].is_empty()
            || !t.pack[0].is_empty()
            || !t.pack[1].is_empty()
        {
            out.insert(key(name), t);
        }
    }
    if out.is_empty() {
        return Err("índice de kits tratados: nenhum kit".into());
    }
    Ok(out)
}

/// O índice embutido: cópia compacta do publicado, para o kit tratado
/// tocar offline já na primeira abertura, sem cache e sem rede.
const EMBEDDED_INDEX: &str = include_str!("../../../assets/drum-kits-index.tsv");

fn parse_embedded(text: &str) -> HashMap<String, KitTreatment> {
    let mut out = HashMap::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let (Some(name), Some(s808), Some(s909)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let mut t = KitTreatment {
            listed: Some(ours_by_name(name)),
            name: name.to_string(),
            ..KitTreatment::default()
        };
        for (machine, entries, names) in [
            (0usize, s808, NAMES_808.as_slice()),
            (1usize, s909, NAMES_909.as_slice()),
        ] {
            for (entry, slot) in entries.split(' ').zip(names) {
                let mut v = entry.split(',');
                let (Some(gain), Some(hpf), Some(drive)) = (v.next(), v.next(), v.next()) else {
                    continue;
                };
                let (Ok(gain), Ok(hpf), Ok(drive)) = (
                    gain.parse::<f32>(),
                    hpf.parse::<f32>(),
                    drive.parse::<f32>(),
                ) else {
                    continue;
                };
                t.slots[machine].insert(
                    slot.to_ascii_lowercase(),
                    [
                        (gain / 100.0).clamp(-18.0, 18.0),
                        hpf.clamp(0.0, 800.0),
                        (drive / 1000.0).clamp(0.0, 1.0),
                    ],
                );
            }
        }
        if !t.slots[0].is_empty() || !t.slots[1].is_empty() {
            out.insert(key(name), t);
        }
    }
    out
}

fn publish(kits: HashMap<String, KitTreatment>) {
    publish_from(kits, true);
}

fn publish_from(kits: HashMap<String, KitTreatment>, from_index: bool) {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    s.generation += 1;
    s.kits = kits;
    s.error = None;
    // só um índice com pack (v2) conta como pousado: cache v1 antigo
    // não pode encerrar a espera pelo v2 e mandar a música para o
    // .rbm mesmo com o pack na Cache API (revisor, 19/12)
    if from_index
        && s.kits
            .values()
            .any(|t| !t.pack[0].is_empty() || !t.pack[1].is_empty())
    {
        s.pack_index_landed = true;
    }
}

/// Se um índice publicado (cache/rede) já pousou além do embutido.
pub fn pack_index_landed() -> bool {
    state()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .pack_index_landed
}

fn publish_error(e: String) {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    if s.kits.is_empty() {
        s.error = Some(e);
    }
}

/// Inicia o download do índice em segundo plano, uma vez por processo
/// (cache primeiro). Chamado no primeiro frame, como os kits 707.
pub fn ensure_index() {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("ORB_DRUM_KIT_MASTERING").is_ok_and(|v| v == "off") {
        return;
    }
    let start = {
        let mut s = state().write().unwrap_or_else(|e| e.into_inner());
        if s.started {
            false
        } else {
            s.started = true;
            true
        }
    };
    if !start {
        return;
    }
    ensure_embedded();
    #[cfg(not(target_arch = "wasm32"))]
    native::load_index();
    #[cfg(target_arch = "wasm32")]
    web::load_index();
}

/// Semeia o índice embutido (offline) se nada pousou ainda: a
/// lista de kits nasce dele na primeira chamada, antes de qualquer
/// download — nunca só Standard com setas mortas.
pub fn ensure_embedded() {
    if known() == 0 {
        let embedded = parse_embedded(EMBEDDED_INDEX);
        if !embedded.is_empty() {
            // recheck sob o lock: indice publicado que pousou durante
            // o parse nao pode ser sobrescrito pelo embutido
            let mut st = state().write().unwrap_or_else(|e| e.into_inner());
            if st.kits.is_empty() {
                st.generation += 1;
                st.kits = embedded;
                st.error = None;
            }
        }
    }
}

/// Para testes: publica um índice em memória.
pub fn publish_for_test(text: &str) -> Result<(), String> {
    publish(parse_index(text)?);
    Ok(())
}

/// Trata uma voz: DC fora, passa-altas de um polo, ganho e soft-clip
/// (tanh) com teto -0,3 dBFS. Determinístico, sem alocação além da
/// saída; `drive` 0 e ganho 0 com HPF 0 devolvem o áudio quase igual
/// (só o DC sai).
fn treat_audio(audio: &[i16], [gain_db, hpf_hz, drive]: VoiceTreatment) -> Vec<i16> {
    if audio.is_empty() {
        return Vec::new();
    }
    let dc = audio.iter().map(|&s| f64::from(s)).sum::<f64>() / audio.len() as f64;
    let gain = 10f64.powf(f64::from(gain_db) / 20.0);
    // um polo passa-altas a 44,1 kHz (a taxa dos samples do mod)
    let alpha = if hpf_hz > 0.0 {
        let rc = 1.0 / (2.0 * std::f64::consts::PI * f64::from(hpf_hz));
        let dt = 1.0 / 44_100.0;
        rc / (rc + dt)
    } else {
        0.0
    };
    let ceiling = 10f64.powf(-0.3 / 20.0) * 32_767.0;
    let drive = f64::from(drive);
    let mut prev_x = 0.0f64;
    let mut prev_y = 0.0f64;
    audio
        .iter()
        .map(|&s| {
            let x = f64::from(s) - dc;
            let y = if hpf_hz > 0.0 {
                let y = alpha * (prev_y + x - prev_x);
                prev_x = x;
                prev_y = y;
                y
            } else {
                x
            };
            let mut v = y * gain;
            if drive > 0.0 {
                // soft-clip: empurra o corpo, segura o pico no teto
                let k = 1.0 + drive * 3.0;
                v = ceiling * (k * v / ceiling).tanh() / k.tanh().max(0.2);
            }
            v.clamp(-ceiling, ceiling).round() as i16
        })
        .collect()
}

/// O kit tratado de uma máquina: os slots dela processados voz a voz,
/// o resto compartilhado como estava (a outra máquina e o startup não
/// são tocados aqui). Sem tratamento no índice, devolve o conjunto
/// como veio.
pub fn treated(samples: &Arc<SampleSet>, mod_name: &str, machine: usize) -> Arc<SampleSet> {
    let treatment = {
        let s = state().read().unwrap_or_else(|e| e.into_inner());
        s.kits.get(&key(mod_name)).cloned()
    };
    let Some(t) = treatment else {
        return samples.clone();
    };
    let names: &[&str] = if machine == 0 { &NAMES_808 } else { &NAMES_909 };
    let first = if machine == 0 {
        FIRST_ID
    } else {
        FIRST_ID + 25
    };
    let mut out: Vec<Arc<Sample>> = (0..COUNT)
        .map(|i| samples.shared(FIRST_ID + i as u16))
        .collect();
    for (i, name) in names.iter().enumerate() {
        if let Some(params) = t.slots[machine].get(&name.to_ascii_lowercase()) {
            let id = first + i as u16;
            let audio = samples.get(id).audio();
            out[(id - FIRST_ID) as usize] =
                Arc::new(Sample::from_audio(&treat_audio(audio, *params)));
        }
    }
    Arc::new(SampleSet::from_shared(out))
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
                    // jsDelivr first, raw GitHub fallback (Elton, 15/12 16:11)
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
                // jsDelivr first, raw GitHub fallback (Elton, 15/12 16:11)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// O estado do índice é global: testes que publicam serializam.
    static PUBLISH_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn set_with(slot_audio: &[i16]) -> Arc<SampleSet> {
        let samples = (0..COUNT)
            .map(|i| {
                if i == 0 {
                    Sample::from_audio(slot_audio)
                } else {
                    Sample::from_audio(&[100; 16])
                }
            })
            .collect();
        Arc::new(SampleSet::from_samples(samples))
    }

    #[test]
    fn treatment_gains_clips_and_leaves_other_slots() {
        // BD quieto com DC: ganho +12 dB, teto segurado, DC fora
        let audio: Vec<i16> = (0..4410)
            .map(|i| 500 + ((i as f64 * 0.1).sin() * 4000.0) as i16)
            .collect();
        let out = treat_audio(&audio, [12.0, 25.0, 0.3]);
        let peak = out.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 12_000, "ganho aplicado: peak {peak}");
        assert!(peak <= 31_650, "teto -0,3 dB: peak {peak}");
        let mean: f64 = out.iter().map(|&s| f64::from(s)).sum::<f64>() / out.len() as f64;
        assert!(mean.abs() < 50.0, "DC fora: média {mean}");
    }

    #[test]
    fn embedded_index_is_the_offline_fallback() {
        // sem cache e sem rede o tratado toca do embutido: os 814 kits
        // publicados, com as duas máquinas quando o índice as tem
        let kits = parse_embedded(EMBEDDED_INDEX);
        assert_eq!(kits.len(), 814);
        for name in ["especial subterraneo drive 808", "especial petduo drive 909"] {
            assert_eq!(kits.get(name).expect(name).listed, Some(true), "{name}");
        }
        let anomaly = kits.get("anomaly 2.0").expect("Anomaly 2.0 embutido");
        assert!(!anomaly.slots[0].is_empty());
        assert!(!anomaly.slots[1].is_empty());
        // ganho/hpf/drive dentro das faixas do tratamento
        for t in kits.values() {
            for slot in t.slots.iter().flat_map(|m| m.values()) {
                assert!((-18.0..=18.0).contains(&slot[0]));
                assert!((0.0..=800.0).contains(&slot[1]));
                assert!((0.0..=1.0).contains(&slot[2]));
            }
        }
    }

    #[test]
    fn index_parses_and_treated_only_touches_its_machine() {
        let _guard = PUBLISH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let text = r#"{"format":"reborn-drum-kit-mastering-index","version":1,"kits":[
            {"name":"Anomaly 2.0","slots":{"808":{"BD":[6.0,25.0,0.2]},
             "909":{"bd1":[-3.0,30.0,0.0]}}}
        ]}"#;
        publish_for_test(text).unwrap();
        assert!(has("anomaly 2.0"));
        let set = set_with(&[1000; 100]);
        let t808 = treated(&set, "Anomaly 2.0", 0);
        assert_ne!(t808.get(FIRST_ID).audio(), set.get(FIRST_ID).audio());
        // slot da 909 intacto no tratamento da 808, e vice-versa
        assert_eq!(
            t808.get(FIRST_ID + 25).audio(),
            set.get(FIRST_ID + 25).audio()
        );
        let raw = treated(&set, "Mod Sem Índice", 0);
        assert!(Arc::ptr_eq(&raw, &set));
    }

    #[test]
    fn index_v2_pack_slots_parse_and_unsafe_paths_drop() {
        let _guard = PUBLISH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let sha = "a".repeat(64);
        let text = format!(
            r#"{{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {{"name":"Pack Kit","slots":{{"808":{{
              "BD":{{"treatment":[6.0,25.0,0.2],"file":"pack/{sha}.aif",
                     "sha256":"{sha}","size":1234}},
              "SD1":{{"treatment":[0.0,80.0,0.0],"file":"../evil.aif",
                      "sha256":"{sha}","size":10}}}}}}}}]}}"#
        );
        publish_for_test(&text).unwrap();
        assert!(has_pack("pack kit"));
        assert!(has_machine("Pack Kit", 0));
        let slots = pack_slots("Pack Kit", 0);
        assert_eq!(slots.len(), 1, "só o BD seguro entra no pack");
        assert_eq!(slots[0].0, "BD");
        assert_eq!(slots[0].1.size, 1234);
        assert!(pack_slots("Pack Kit", 1).is_empty());
        // kit só-808: a 909 vazia é Standard definitivo, sem .rbm
        assert!(pack_settled_empty("Pack Kit", 1));
        assert!(!pack_settled_empty("Pack Kit", 0));
    }

    /// Gate E-KIT-12 (Elton, 23/12/2026): kit novo no indice aparece
    /// na lista sem atualizar o app; publicar indice novo no mesmo
    /// processo troca o catalogo e sobe a geracao (refresh 15 min).
    #[test]
    fn e_kit_12_new_listed_kit_appears_without_app_update() {
        let _guard = PUBLISH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        publish_for_test(
            r#"{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {"name":"Especial Kit Antigo 808","listed":true,
             "slots":{"808":{"BD":[0,0,0]}}}]}"#,
        )
        .unwrap();
        let generation_before = generation();
        assert!(!listed_kits().iter().any(|(n, _)| n == "Especial Kit Novo 808"));
        publish_for_test(
            r#"{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {"name":"Especial Kit Antigo 808","listed":true,
             "slots":{"808":{"BD":[0,0,0]}}},
            {"name":"Especial Kit Novo 808","listed":true,
             "slots":{"808":{"BD":[0,0,0]}}},
            {"name":"Especial Kit Novo 909","listed":true,
             "slots":{"909":{"bd1":[0,0,0]}}}]}"#,
        )
        .unwrap();
        assert!(generation() > generation_before);
        let names: Vec<String> = listed_kits().into_iter().map(|(n, _)| n).collect();
        assert!(names.contains(&"Especial Kit Novo 808".to_string()));
        assert!(names.contains(&"Especial Kit Novo 909".to_string()));
    }
}
