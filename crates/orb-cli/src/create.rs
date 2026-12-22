//! `orb create`: compõe uma faixa completa (.rbs) a partir de um gênero.
//!
//! Conceito adaptado (reimplementado, não copiado) do painel Create / genres /
//! phrase composer de dougiebz/OpenRB-338 (branch plugin-next, GPL-3.0): uma
//! única "ideia" (tempo na faixa do gênero, tonalidade, escala, âncoras de
//! bateria, célula rítmica do baixo e motivo) gera todas as máquinas, e o
//! phrase composer deriva resposta e turnaround do compasso-base em vez de
//! sortear compassos independentes. Saves nunca sobrescrevem outro arquivo e
//! a tonalidade vai gravada nas informações da música (library keys).
//!
//! Conceitos de smldms/Acid-Recall (base antiga, só conceito, GPL-3.0):
//! kick rumble (808 fora do tempo em techno/hard techno), TR gater (chimbal
//! 808 em blocos liga/desliga em acid/breaks), FX quantizado (mudanças de
//! efeito só em início de compasso) e evolução reversível (a mesma seed
//! reproduz a faixa byte a byte; `--variation` desloca e volta).
//!
//! O arranjo segue frases irregulares (3/5/7/11/13 compassos) dessincronizadas
//! por máquina: nenhuma troca de pattern é religiosa a cada 8 compassos nem
//! todas as máquinas trocam juntas. Automação de cutoff/resonance a cada
//! 1–3 compassos, assimétrica entre os dois 303.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::songjson;
use crate::{Fail, fail};

/// Os gêneros do Create: os cinco do conceito original mais techno e
/// hard techno.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    House,
    DrumAndBass,
    Trance,
    Breaks,
    Acid,
    Techno,
    HardTechno,
}

impl Genre {
    pub const ALL: [Genre; 7] = [
        Genre::House,
        Genre::DrumAndBass,
        Genre::Trance,
        Genre::Breaks,
        Genre::Acid,
        Genre::Techno,
        Genre::HardTechno,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Genre::House => "house",
            Genre::DrumAndBass => "dnb",
            Genre::Trance => "trance",
            Genre::Breaks => "breaks",
            Genre::Acid => "acid",
            Genre::Techno => "techno",
            Genre::HardTechno => "hard-techno",
        }
    }

    pub fn from_id(s: &str) -> Option<Genre> {
        let s = s.to_ascii_lowercase();
        Genre::ALL.into_iter().find(|g| {
            g.id() == s
                || (*g == Genre::DrumAndBass && matches!(s.as_str(), "drum-and-bass" | "d&b"))
                || (*g == Genre::HardTechno && s == "hardtechno")
        })
    }

    /// Faixa de BPM do gênero (inclusive).
    pub fn bpm(self) -> (u32, u32) {
        match self {
            Genre::House => (122, 128),
            Genre::DrumAndBass => (170, 176),
            Genre::Trance => (134, 142),
            Genre::Breaks => (126, 136),
            Genre::Acid => (128, 138),
            Genre::Techno => (130, 140),
            Genre::HardTechno => (148, 158),
        }
    }
}

/// RNG determinístico (xorshift64*): a mesma seed, a mesma faixa.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n.max(1))) as u32
    }
    fn chance(&mut self, pct: u32) -> bool {
        self.below(100) < pct
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len() as u32) as usize]
    }
}

const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];
const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A ideia única da faixa: tudo deriva dela (tonalidade compartilhada).
struct Idea {
    genre: Genre,
    bpm: u32,
    root: i32, // pitch class 0..11
    scale: [i32; 7],
    motif: [i32; 4], // graus da escala
}

fn idea(genre: Genre, rng: &mut Rng) -> Idea {
    let (lo, hi) = genre.bpm();
    let scale = match genre {
        Genre::House | Genre::Techno => *rng.pick(&[MINOR, DORIAN, DORIAN]),
        Genre::Acid | Genre::HardTechno => *rng.pick(&[MINOR, MINOR, PHRYGIAN]),
        _ => MINOR,
    };
    Idea {
        genre,
        bpm: lo + rng.below(hi - lo + 1),
        root: rng.below(12) as i32,
        scale,
        motif: [
            0,
            *rng.pick(&[2, 3, 4]),
            *rng.pick(&[4, 5, 6]),
            *rng.pick(&[1, 2, 3]),
        ],
    }
}

fn key_name(idea: &Idea) -> String {
    let mode = if idea.scale == DORIAN {
        "dorian"
    } else if idea.scale == PHRYGIAN {
        "phrygian"
    } else {
        "minor"
    };
    format!("{} {}", NOTE_NAMES[idea.root as usize], mode)
}

/// Grau da escala (pode passar de uma oitava) como passo 303 escrito.
fn step303(idea: &Idea, degree: i32, accent: bool, slide: bool) -> String {
    let oct = degree.div_euclid(7);
    let semi = idea.root + idea.scale[degree.rem_euclid(7) as usize] + 12 * oct;
    let name = NOTE_NAMES[semi.rem_euclid(12) as usize];
    let mut s = name.to_string();
    match semi.div_euclid(12) {
        1 => s.push('^'),
        -1 => s.push('v'),
        _ => {}
    }
    if accent {
        s.push('!');
    }
    if slide {
        s.push('~');
    }
    s
}

/// Célula rítmica do baixo por gênero (steps 0..15).
fn bass_cell(genre: Genre, rng: &mut Rng) -> Vec<usize> {
    match genre {
        Genre::House | Genre::Techno => vec![2, 6, 10, 14],
        Genre::Trance => vec![2, 3, 6, 7, 10, 11, 14, 15],
        Genre::DrumAndBass => {
            if rng.chance(50) {
                vec![0, 3, 10]
            } else {
                vec![0, 6, 10, 12]
            }
        }
        Genre::Breaks => vec![0, 3, 6, 10, 11, 14],
        Genre::Acid | Genre::HardTechno => {
            (0..16).filter(|i| i % 2 == 0 || rng.chance(35)).collect()
        }
    }
}

/// Linha 303: variante 0 statement, 1 answer, 2 turnaround, 3 sparse, 4 climax.
fn line303(idea: &Idea, variant: usize, lead: bool, rng: &mut Rng) -> Value {
    let cell = if lead {
        vec![0, 3, 6, 8, 11, 14]
    } else {
        bass_cell(idea.genre, rng)
    };
    let mut steps: Vec<String> = vec![".".into(); 16];
    for (n, &pos) in cell.iter().enumerate() {
        if variant == 3 && n % 2 == 1 {
            continue; // sparse: metade das notas
        }
        let mut degree = if lead {
            idea.motif[n % 4] + 7
        } else if matches!(idea.genre, Genre::House | Genre::Trance | Genre::Techno) {
            [0, 0, 4, 0][n % 4] // baixo preso na tônica/quinta
        } else {
            idea.motif[n % 4]
        };
        // Phrase composer: answer sobe um grau no fim; turnaround glida
        // entre oitavas; climax acentua e desliza mais.
        if variant == 1 && n >= cell.len().saturating_sub(2) {
            degree += 2;
        }
        if variant == 2 && n % 2 == 1 {
            degree += 7;
        }
        let accent = variant == 4 || n % 4 == 0 || rng.chance(20);
        let slide = matches!(idea.genre, Genre::Acid | Genre::HardTechno)
            && (variant == 2 || rng.chance(if variant == 4 { 45 } else { 25 }));
        steps[pos] = step303(idea, degree, accent, slide);
    }
    json!({ "steps": steps })
}

type LaneHits = Vec<(usize, char)>;

fn lane(hits: &[(usize, char)]) -> String {
    let mut s = ['.'; 16];
    for &(i, c) in hits {
        s[i] = c;
    }
    s.iter().collect()
}

fn hits(steps: &[usize], c: char) -> Vec<(usize, char)> {
    steps.iter().map(|&i| (i, c)).collect()
}

/// 909 por gênero/variante, com âncoras fixas do gênero.
fn drums909(idea: &Idea, variant: usize, rng: &mut Rng) -> Value {
    let (mut bd, mut sd, cp): (LaneHits, LaneHits, LaneHits);
    let (mut ch, mut oh): (LaneHits, LaneHits);
    match idea.genre {
        Genre::DrumAndBass => {
            cp = vec![];
            bd = hits(&[0, 10], 'X');
            sd = hits(&[4, 12], 'X');
            if variant >= 1 {
                sd.extend(hits(&[7, 15], 'x')); // ghost snares
            }
            ch = hits(&[0, 2, 4, 6, 8, 10, 12, 14], 'x');
            oh = hits(&[14], 'x');
        }
        Genre::Breaks => {
            cp = vec![];
            bd = hits(&[0, 7, 10], 'X');
            sd = hits(&[4, 12], 'X');
            if variant == 2 {
                sd.extend(hits(&[14, 15], 'x'));
            }
            ch = hits(&[0, 2, 5, 6, 8, 10, 13, 14], 'x');
            oh = hits(&[6], 'x');
        }
        _ => {
            bd = hits(&[0, 4, 8, 12], 'X');
            if idea.genre == Genre::HardTechno && variant == 4 {
                bd.extend(hits(&[14], 'x'));
            }
            if matches!(idea.genre, Genre::House | Genre::Trance) {
                cp = hits(&[4, 12], 'X');
                sd = vec![];
            } else {
                sd = hits(&[4, 12], 'X');
                cp = vec![];
            }
            ch = hits(&[0, 2, 4, 6, 8, 10, 12, 14], 'x');
            oh = hits(&[2, 6, 10, 14], 'x');
            if variant == 2 {
                sd.extend(hits(&[14, 15], 'x')); // turnaround
            }
        }
    }
    if variant == 3 {
        ch.retain(|(i, _)| i % 4 == 0);
        oh.clear();
    }
    if variant == 4 && rng.chance(60) {
        oh.extend(hits(&[15], 'x'));
    }
    json!({ "lanes": {
        "bd": lane(&bd), "sd": lane(&sd), "cp": lane(&cp),
        "ch": lane(&ch), "oh": lane(&oh),
        "ac": lane(&hits(&[0], 'X')),
    }})
}

/// 808: percussão (nunca um segundo kick, exceto o rumble de techno/hard).
fn drums808(idea: &Idea, variant: usize, _rng: &mut Rng) -> Value {
    let mut lanes = Map::new();
    lanes.insert("ch".into(), json!(lane(&hits(&[2, 6, 10, 14], 'x'))));
    lanes.insert("rs".into(), json!(lane(&hits(&[3, 11], 'x'))));
    lanes.insert("cb".into(), json!(lane(&hits(&[7], 'x'))));
    match idea.genre {
        // Kick rumble: 808 fora do tempo, por baixo do kick principal.
        Genre::Techno | Genre::HardTechno => {
            lanes.insert("bd".into(), json!(lane(&hits(&[2, 6, 10, 14], 'x'))));
        }
        // TR gater: chimbal em blocos liga/desliga.
        Genre::Acid | Genre::Breaks => {
            let gated: Vec<usize> = (0..16).filter(|i| (i / 4) % 2 == 0).collect();
            lanes.insert("ch".into(), json!(lane(&hits(&gated, 'x'))));
            lanes.insert("oh".into(), json!(lane(&hits(&[14], 'x'))));
        }
        Genre::DrumAndBass => {
            lanes.insert("lt".into(), json!(lane(&hits(&[6, 14], 'x'))));
        }
        _ => {
            lanes.insert("oh".into(), json!(lane(&hits(&[14], 'x'))));
        }
    }
    if variant == 2 {
        lanes.insert("sd".into(), json!(lane(&hits(&[12, 14, 15], 'x'))));
    }
    if variant == 3 {
        lanes.retain(|k, _| k == "ch");
    }
    json!({ "lanes": Value::Object(lanes) })
}

const PATTERNS: [&str; 5] = ["A1", "A2", "A3", "A4", "A5"]; // statement..climax

/// Energia 0..1 ao longo da faixa: intro, build, climax, break, outro.
fn energy(bar: u32, bars: u32) -> f32 {
    let t = bar as f32 / bars.max(1) as f32;
    match t {
        t if t < 0.12 => 0.25,
        t if t < 0.45 => 0.55,
        t if t < 0.72 => 1.0,
        t if t < 0.85 => 0.35,
        _ => 0.6,
    }
}

fn variant_for(e: f32, rng: &mut Rng) -> usize {
    if e < 0.4 {
        3
    } else if e < 0.8 {
        *rng.pick(&[0, 0, 1, 2])
    } else {
        *rng.pick(&[4, 4, 1, 2, 0])
    }
}

/// Fronteiras de frase irregulares e dessincronizadas por máquina.
fn phrase_bars(bars: u32, offset: u32, rng: &mut Rng) -> Vec<u32> {
    let mut out = vec![0];
    let mut bar = offset;
    while bar < bars {
        out.push(bar);
        bar += *rng.pick(&[3u32, 5, 7, 11, 13]);
    }
    out.retain(|&b| b < bars);
    out.sort_unstable();
    out.dedup();
    out
}

fn put(track: &mut Map<String, Value>, bar: u32, key: &str, value: Value) {
    let pos = format!("{}.1", bar + 1);
    track
        .entry(pos)
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .expect("track position object")
        .insert(key.into(), value);
}

/// O documento JSON da faixa (formato de `orb from-json`).
pub fn compose(genre: Genre, seed: u64, variation: u64, bars: u32) -> Value {
    let mut rng = Rng(seed ^ variation.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x338);
    let idea = idea(genre, &mut rng);
    let bars = bars.clamp(16, 512);

    let mut patterns = Map::new();
    for (machine, lead) in [("303-1", false), ("303-2", true)] {
        let mut pats = Map::new();
        for (v, name) in PATTERNS.iter().enumerate() {
            pats.insert((*name).into(), line303(&idea, v, lead, &mut rng));
        }
        patterns.insert(machine.into(), Value::Object(pats));
    }
    for machine in ["808", "909"] {
        let mut pats = Map::new();
        for (v, name) in PATTERNS.iter().enumerate() {
            let p = if machine == "909" {
                drums909(&idea, v, &mut rng)
            } else {
                drums808(&idea, v, &mut rng)
            };
            pats.insert((*name).into(), p);
        }
        patterns.insert(machine.into(), Value::Object(pats));
    }

    // Arranjo: cada máquina troca nas suas próprias fronteiras irregulares.
    let mut song = Map::new();
    let machines = ["303-1", "303-2", "808", "909"];
    for (i, machine) in machines.iter().enumerate() {
        let mut track = Map::new();
        let enter = [0, 5, 3, 0][i].min(bars - 1);
        put(&mut track, 0, "enabled", json!(enter == 0));
        put(&mut track, 0, "pattern", json!("A4"));
        if enter > 0 {
            put(&mut track, enter, "enabled", json!(true));
        }
        for bar in phrase_bars(bars, enter + i as u32, &mut rng) {
            if bar == 0 {
                continue;
            }
            let v = variant_for(energy(bar, bars), &mut rng);
            put(&mut track, bar, "pattern", json!(PATTERNS[v]));
        }
        // Knobs assimétricos a cada 1–3 compassos (só os 303).
        if i < 2 {
            let (mut cutoff, mut bar) = (if i == 0 { 45 } else { 70 }, 0u32);
            while bar < bars {
                cutoff = (cutoff + rng.below(31) as i32 - 15).clamp(25, 115);
                put(&mut track, bar, "cutoff", json!(cutoff));
                if rng.chance(40) {
                    put(&mut track, bar, "resonance", json!(70 + rng.below(50)));
                }
                bar += 1 + rng.below(3);
            }
            put(
                &mut track,
                0,
                "waveform",
                json!(if i == 0 { "saw" } else { "square" }),
            );
            put(
                &mut track,
                0,
                "env_mod",
                json!(if genre == Genre::Acid { 95 } else { 60 }),
            );
            put(&mut track, 0, "decay", json!(80));
            put(&mut track, 0, "accent", json!(90));
        }
        song.insert((*machine).into(), Value::Object(track));
    }
    // FX quantizado: placement só muda em início de compasso de seção.
    let mut mixer = Map::new();
    put(&mut mixer, 0, "comp", json!("master"));
    put(&mut mixer, 0, "303-2.delay_send", json!(45));
    let climax = bars * 45 / 100;
    let brk = bars * 72 / 100;
    put(&mut mixer, climax, "pcf", json!("303-1"));
    put(&mut mixer, brk, "pcf", json!("off"));
    song.insert("mixer".into(), Value::Object(mixer));

    json!({
        "$schema": "https://pingw33n.github.io/OpenRB-338/schema/song-v1.json",
        "info": {
            "title": format!("Create {} {}", genre.id(), seed % 100000),
            "text": format!("genre={} key={} bpm={} seed={} variation={} bars={}",
                genre.id(), key_name(&idea), idea.bpm, seed, variation, bars),
            "show_on_open": false
        },
        "global": {
            "mode": "song",
            "tempo": idea.bpm,
            "shuffle": if genre == Genre::Breaks { 45 } else { 12 },
            "loop": { "on": true, "start": "1.1", "end": format!("{}.1", bars + 1) }
        },
        "mixer": { "master": 105, "comp": "master" },
        "effects": {
            "delay": { "enabled": true, "steps": 3, "mode": "sixteenths", "feedback": 55, "pan": 64 },
            "dist": { "enabled": true, "amount": if genre == Genre::HardTechno { 80 } else { 45 }, "shape": 30 },
            "comp": { "enabled": true, "amount": 70, "threshold": 64 }
        },
        "patterns": Value::Object(patterns),
        "song": Value::Object(song),
    })
}

/// Caminho que nunca sobrescreve: `faixa.rbs`, `faixa-2.rbs`, …
pub fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    for n in 2.. {
        let candidate = path.with_file_name(format!("{stem}-{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

/// `orb create`: compõe, valida pelo mesmo caminho do from-json e grava sem
/// sobrescrever. Devolve o caminho gravado e um resumo de uma linha.
pub fn create(
    genre: Genre,
    seed: u64,
    variation: u64,
    bars: u32,
    output: &Path,
) -> Result<(PathBuf, String), Fail> {
    let doc = compose(genre, seed, variation, bars);
    let text = doc.to_string();
    let song = songjson::from_json(&text, "create", None)?;
    let bytes = song
        .write()
        .map_err(|e| fail(1, format!("create: cannot write the song: {e}")))?;
    let path = unique_path(output);
    std::fs::write(&path, &bytes)
        .map_err(|e| fail(1, format!("{}: cannot write: {e}", path.display())))?;
    let summary = doc["info"]["text"].as_str().unwrap_or_default().to_string();
    Ok((path, summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genres_parse_and_bpm_in_range() {
        for g in Genre::ALL {
            assert_eq!(Genre::from_id(g.id()), Some(g));
            let doc = compose(g, 42, 0, 64);
            let bpm = doc["global"]["tempo"].as_u64().unwrap() as u32;
            assert!(
                (g.bpm().0..=g.bpm().1).contains(&bpm),
                "{} bpm {bpm}",
                g.id()
            );
        }
        assert_eq!(Genre::from_id("nope"), None);
    }

    #[test]
    fn same_seed_same_song_variation_differs() {
        let a = compose(Genre::Acid, 7, 0, 64).to_string();
        assert_eq!(a, compose(Genre::Acid, 7, 0, 64).to_string());
        assert_ne!(a, compose(Genre::Acid, 7, 1, 64).to_string());
    }

    #[test]
    fn composed_song_is_a_valid_rbs() {
        for g in Genre::ALL {
            let doc = compose(g, 1234, 0, 96);
            let song = songjson::from_json(&doc.to_string(), "test", None)
                .unwrap_or_else(|e| panic!("{}: {}", g.id(), e.1));
            assert!(song.write().unwrap().len() > 1000);
        }
    }

    #[test]
    fn phrases_are_irregular_and_desynced() {
        let doc = compose(Genre::HardTechno, 99, 0, 128);
        let mut all_bars: Vec<u32> = vec![];
        let mut per_machine: Vec<Vec<u32>> = vec![];
        for m in ["303-1", "303-2", "808", "909"] {
            let bars: Vec<u32> = doc["song"][m]
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, v)| v.get("pattern").is_some())
                .map(|(pos, _)| pos.split('.').next().unwrap().parse::<u32>().unwrap() - 1)
                .collect();
            all_bars.extend(&bars);
            per_machine.push(bars);
        }
        // Nem toda troca cai em múltiplo de 8, e as máquinas não trocam juntas.
        assert!(all_bars.iter().any(|b| b % 8 != 0));
        assert!(per_machine.windows(2).any(|w| w[0] != w[1]));
    }

    #[test]
    fn unique_path_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("orb-create-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("faixa.rbs");
        std::fs::write(&p, b"x").unwrap();
        assert_eq!(unique_path(&p), dir.join("faixa-2.rbs"));
        std::fs::write(dir.join("faixa-2.rbs"), b"x").unwrap();
        assert_eq!(unique_path(&p), dir.join("faixa-3.rbs"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
