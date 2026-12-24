//! Kits 808/909 masterizados por voz (núcleo compartilhado UI/CLI) (Elton, 15/12): todos os mods da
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
pub struct KitTreatment {
    slots: [HashMap<String, VoiceTreatment>; 2],
    pack: [HashMap<String, PackSlot>; 2],
    /// Aparece na lista/picker de kits (Elton, 20/12): kits da
    /// comunidade têm `listed: false` no índice — fora da lista, mas
    /// resolvem e baixam sob demanda quando a música pede. `None`
    /// num índice antigo sem o campo: classifica pelo nome.
    listed: Option<bool>,
    /// Nome de exibição (caixa original do índice) e estilo: a lista
    /// de kits 808/909 nasce daqui, não da coleção de mods — nossos
    /// mods saíram da lista de mods e os kits seguem (Elton, 21/12).
    pub name: String,
    pub style: Option<String>,
}

/// Prefixos dos kits nossos (Black Tie/DnB/Hard Drum & Bass e os
/// especiais): o resto do índice é comunidade. Só classifica quando
/// o índice não traz o campo `listed` (índice antigo/embutido).
pub fn ours_by_name(name: &str) -> bool {
    // caixa-insensível: a chave resolvida do índice já vem em
    // minúsculas (revisor, 20/12)
    let lower = name.to_ascii_lowercase();
    ["black tie", "dnb", "hard drum & bass", "especial"]
        .iter()
        .any(|p| lower.starts_with(p))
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

/// A chave do kit no índice para `name`: exata, ou tolerante a
/// prefixo — a música guarda o nome curto ("Storm Sound") e o kit
/// chama "Black Tie - Storm Sound" (Elton, 20/12). Só resolve por
/// sufixo quando o candidato é único, nunca chuta entre dois.
fn resolve_key(kits: &HashMap<String, KitTreatment>, name: &str) -> Option<String> {
    let k = key(name);
    if kits.contains_key(&k) {
        return Some(k);
    }
    let suffix = format!(" - {k}");
    let mut found: Option<&String> = None;
    for candidate in kits.keys() {
        if candidate.ends_with(&suffix) {
            if found.is_some() {
                return None;
            }
            found = Some(candidate);
        }
    }
    found.cloned()
}

/// Se o kit aparece na lista/picker: `listed` do índice manda;
/// sem o campo, classifica pelo nome. Kit desconhecido: `None`
/// (quem lista decide — mod local/original fica na lista).
pub fn listed(name: &str) -> Option<bool> {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    let k = resolve_key(&s.kits, name)?;
    let t = s.kits.get(&k)?;
    Some(t.listed.unwrap_or_else(|| ours_by_name(&k)))
}

/// Os kits nossos que a lista 808/909 oferece: `listed` do índice
/// (ou classificação pelo nome em índice antigo/embutido), com nome
/// de exibição e estilo. Comunidade/originais ficam fora da lista —
/// são mods, na aba de mods, baixados sob demanda quando a música
/// pede (Elton, 21/12).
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
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    resolve_key(&s.kits, name).is_some()
}

/// Se a máquina (0 = 808, 1 = 909) tem voz tratada neste mod: 51
/// kits só têm 808, e escolher um deles na 909 toca cru.
pub fn has_machine(name: &str, machine: usize) -> bool {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    resolve_key(&s.kits, name)
        .and_then(|k| s.kits.get(&k))
        .is_some_and(|t| !t.slots[machine].is_empty())
}

/// Se o kit tem pack de samples publicado (índice v2) em alguma
/// máquina: com pack, a música não precisa do mod `.rbm`.
pub fn has_pack(name: &str) -> bool {
    let s = state().read().unwrap_or_else(|e| e.into_inner());
    resolve_key(&s.kits, name)
        .and_then(|k| s.kits.get(&k))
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
    let Some(t) = resolve_key(&s.kits, name).and_then(|k| s.kits.get(&k)) else {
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

pub fn parse_index(text: &str) -> Result<HashMap<String, KitTreatment>, String> {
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

pub fn publish(kits: HashMap<String, KitTreatment>) {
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

pub fn publish_error(e: String) {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    if s.kits.is_empty() {
        s.error = Some(e);
    }
}

/// Marca o download do índice como iniciado (uma vez por processo):
/// `true` para quem deve iniciar a busca (a UI, que tem rede/cache).
pub fn mark_started() -> bool {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    if s.started {
        false
    } else {
        s.started = true;
        true
    }
}

/// O índice embutido já: tratado desde a primeira abertura, mesmo
/// sem cache e sem rede; cache/rede substituem quando pousarem.
/// É tudo que o `orb render` usa (sem rede no CLI): o mesmo
/// tratamento que o app aplica ao kit do mod local.
pub fn ensure_embedded() {
    if known() == 0 {
        let embedded = parse_embedded(EMBEDDED_INDEX);
        if !embedded.is_empty() {
            // recheck under the lock: a published index landing
            // while the embedded one parsed must not be overwritten
            // by it (the E-KIT-11 gate raced exactly this)
            let mut s = state().write().unwrap_or_else(|e| e.into_inner());
            if s.kits.is_empty() {
                s.generation += 1;
                s.kits = embedded;
                s.error = None;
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
        resolve_key(&s.kits, mod_name).and_then(|k| s.kits.get(&k).cloned())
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
        // kits criados em 23/12 listam já do embutido, sem rede
        for name in [
            "especial subterraneo drive 808",
            "especial subterraneo drive 909",
            "especial petduo drive 808",
            "especial club loop 175 909",
        ] {
            let kit = kits.get(name).unwrap_or_else(|| panic!("{name} embutido"));
            assert_eq!(kit.listed, Some(true), "{name} listado");
        }
        let anomaly = kits.get("anomaly 2.0").expect("Anomaly 2.0 embutido");
        assert!(!anomaly.slots[0].is_empty());
        assert!(!anomaly.slots[1].is_empty());
        // treatments zerados: a masterização por voz já está assada
        // nos samples dos mods/pack; o embutido não pode reaplicar e
        // dobrar o tratamento offline (Elton, 20-21/12)
        for t in kits.values() {
            for slot in t.slots.iter().flat_map(|m| m.values()) {
                assert_eq!(*slot, [0.0, 0.0, 0.0]);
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

    #[test]
    fn listed_field_and_prefix_tolerant_resolver() {
        // Elton, 20/12: comunidade fora da lista (listed:false) mas
        // resolve sob demanda; nome curto da música acha o kit com
        // prefixo quando o candidato é único, nunca entre dois
        let _guard = PUBLISH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let text = r#"{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {"name":"Black Tie - Storm Sound","listed":true,
             "slots":{"808":{"BD":[6.0,25.0,0.2]}}},
            {"name":"Kit Comunidade","listed":false,
             "slots":{"808":{"BD":[6.0,25.0,0.2]}}},
            {"name":"DnB - Sem Campo","slots":{"808":{"BD":[6.0,25.0,0.2]}}},
            {"name":"Outro - Ambiguo","slots":{"808":{"BD":[6.0,25.0,0.2]}}},
            {"name":"Mais - Ambiguo","slots":{"808":{"BD":[6.0,25.0,0.2]}}}
        ]}"#;
        publish_for_test(text).unwrap();
        assert_eq!(listed("Black Tie - Storm Sound"), Some(true));
        assert_eq!(listed("Kit Comunidade"), Some(false));
        // sem o campo: classifica pelo nome
        assert_eq!(listed("DnB - Sem Campo"), Some(true));
        assert_eq!(listed("Desconhecido"), None);
        // nome curto resolve pelo sufixo único
        assert!(has("Storm Sound"));
        assert_eq!(listed("Storm Sound"), Some(true));
        // sufixo ambíguo não chuta
        assert!(!has("Ambiguo"));
    }

    /// Gate E-KIT-12 (Elton, 23/12/2026, "Subterrâneo não está no
    /// APK"): um kit novo publicado no índice aparece na lista sem
    /// atualizar o app — publicar um índice novo no mesmo processo
    /// troca o catálogo listado e sobe a geração que invalida o
    /// cache da lista. A outra metade do gate é a ordem de download
    /// (branch raw primeiro, sem o cache de 12h do jsDelivr), coberta
    /// em `collection::tests::download_urls_put_jsdelivr_first_and_raw_as_fallback`.
    #[test]
    fn e_kit_12_new_listed_kit_appears_without_app_update() {
        let _guard = PUBLISH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let before = r#"{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {"name":"Especial Kit Antigo 808","listed":true,
             "slots":{"808":{"BD":[0,0,0]}}}
        ]}"#;
        publish_for_test(before).unwrap();
        let generation_before = generation();
        assert!(
            !listed_kits()
                .iter()
                .any(|(n, _)| n == "Especial Kit Novo 808"),
            "kit novo ainda não existe no índice antigo"
        );
        // o índice publicado ganha o kit novo; o app aberto o recebe
        // pelo download em segundo plano, sem restart nem update
        let after = r#"{"format":"reborn-drum-kit-mastering-index","version":2,"kits":[
            {"name":"Especial Kit Antigo 808","listed":true,
             "slots":{"808":{"BD":[0,0,0]}}},
            {"name":"Especial Kit Novo 808","listed":true,"style":"Hard Techno",
             "slots":{"808":{"BD":[0,0,0]}}},
            {"name":"Especial Kit Novo 909","listed":true,"style":"Hard Techno",
             "slots":{"909":{"bd1":[0,0,0]}}}
        ]}"#;
        publish_for_test(after).unwrap();
        assert!(
            generation() > generation_before,
            "geração sobe: o cache da lista invalida"
        );
        let names: Vec<String> = listed_kits().into_iter().map(|(n, _)| n).collect();
        assert!(names.contains(&"Especial Kit Novo 808".to_string()));
        assert!(names.contains(&"Especial Kit Novo 909".to_string()));
    }
}
