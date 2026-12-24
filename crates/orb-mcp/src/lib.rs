//! `orb-mcp`: a Model Context Protocol server over stdio for composing
//! Reborn 338 tracks with an AI agent. Offline-first: the generator is
//! local and seeded, no network and no API key. Songs go through
//! `rbs::json` (the `orb to-json` / `orb from-json` document,
//! docs/song_json.md), so everything a tool writes is validated exactly
//! as `orb from-json` validates it, and written songs round-trip
//! through `rbs::Song::parse` before the tool reports success.
//!
//! The production library (drum kits, MIDI stems, production skills)
//! is connected read-only through two folders, never copied:
//! `REBORN_MCP_LIBRARY` (a reborn-338-samples checkout: `drum-kits/`,
//! `Midi/midi`, `Midi/skills`, the JSON indexes) and
//! `REBORN_MCP_SKILLS` (a folder of skill folders with `SKILL.md`).
//! Without them the composing tools still work; the library tools say
//! what is missing instead of failing the session.
//!
//! Composition follows the house anti-predictability rule: pattern
//! changes land on irregular phrase lengths (3/5/7/11/13 bars) that
//! differ per machine and never all together, and 303 knob automation
//! moves asymmetrically every 1-3 bars. `create_track` measures the
//! change bars per machine and returns them as evidence.

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Where the server reads and writes.
#[derive(Debug, Clone)]
pub struct Config {
    /// Songs folder for names without a full path (`--dir`,
    /// `REBORN_MCP_DIR`); the current folder when unset.
    pub dir: PathBuf,
    /// reborn-338-samples checkout (`REBORN_MCP_LIBRARY`), if set.
    pub library: Option<PathBuf>,
    /// Folder of production skills (`REBORN_MCP_SKILLS`), if set.
    pub skills: Option<PathBuf>,
}

impl Config {
    pub fn from_env(dir: Option<PathBuf>) -> Config {
        let env_path = |k: &str| std::env::var_os(k).map(PathBuf::from);
        Config {
            dir: dir
                .or_else(|| env_path("REBORN_MCP_DIR"))
                .unwrap_or_else(|| PathBuf::from(".")),
            library: env_path("REBORN_MCP_LIBRARY"),
            skills: env_path("REBORN_MCP_SKILLS"),
        }
    }

    fn song_path(&self, name: &str) -> PathBuf {
        let p = PathBuf::from(name);
        if p.is_absolute() { p } else { self.dir.join(p) }
    }
}

// ---------------------------------------------------------------- RNG

/// xorshift64*: deterministic, so the same seed makes the same track.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.max(1) ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

// ------------------------------------------------------------- styles

struct Style {
    name: &'static str,
    tempo: f64,
    scale: &'static [usize], // semitone offsets in the 303 keyboard
    density: u64,            // percent of 303 steps that sound
    shuffle: u64,
    note: &'static str,
}

const MINOR: &[usize] = &[0, 3, 5, 7, 10, 12];
const PHRYGIAN: &[usize] = &[0, 1, 3, 5, 7, 8, 10, 12];
const DORIAN: &[usize] = &[0, 2, 3, 5, 7, 9, 10, 12];

const STYLES: &[Style] = &[
    Style {
        name: "acid-house",
        tempo: 126.0,
        scale: MINOR,
        density: 70,
        shuffle: 30,
        note: "303-led, slides into accents, sparse 909",
    },
    Style {
        name: "hard-techno",
        tempo: 145.0,
        scale: PHRYGIAN,
        density: 55,
        shuffle: 0,
        note: "driving kick, offbeat hats, short stabbing 303",
    },
    Style {
        name: "techno",
        tempo: 132.0,
        scale: DORIAN,
        density: 50,
        shuffle: 12,
        note: "hypnotic, minimal changes, long filter rides",
    },
    Style {
        name: "drum-and-bass",
        tempo: 174.0,
        scale: MINOR,
        density: 45,
        shuffle: 20,
        note: "fast hats, sub-leaning 303 line, broken fills",
    },
    Style {
        name: "electro",
        tempo: 122.0,
        scale: DORIAN,
        density: 60,
        shuffle: 45,
        note: "syncopated 808, shuffled hats, playful 303",
    },
];

fn style_of(name: &str) -> Option<&'static Style> {
    STYLES.iter().find(|s| s.name == name)
}

const KEYS: &[&str] = &[
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C'",
];

/// One 303 pattern: a seeded Markov walk inside the scale (small steps
/// preferred), rests, accents and slides into the next note.
fn gen_303(rng: &mut Rng, style: &Style, root: usize) -> Vec<String> {
    let mut idx = 0usize; // position in the scale
    let mut steps = Vec::with_capacity(16);
    for i in 0..16 {
        if i > 0 && !rng.chance(style.density) {
            steps.push(".".to_string());
            continue;
        }
        let jump = *rng.pick(&[-2i32, -1, -1, 0, 0, 1, 1, 2, 3]);
        idx = (idx as i32 + jump).clamp(0, style.scale.len() as i32 - 1) as usize;
        let semi = (root + style.scale[idx]) % 13;
        let mut s = KEYS[semi].to_string();
        if rng.chance(12) {
            s.push('^');
        } else if rng.chance(8) {
            s.push('v');
        }
        if rng.chance(25) {
            s.push('!');
        }
        if rng.chance(22) {
            s.push('~');
        }
        steps.push(s);
    }
    steps
}

/// Euclidean rhythm: k hits spread over 16 steps, rotated.
fn euclid(k: usize, rot: usize) -> [bool; 16] {
    let mut out = [false; 16];
    if k == 0 {
        return out;
    }
    for i in 0..16 {
        out[(i + rot) % 16] = (i * k) % 16 < k;
    }
    out
}

fn lane(hits: [bool; 16], on: char) -> String {
    let mut s = String::new();
    for (i, h) in hits.iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            s.push(' ');
        }
        s.push(if *h { on } else { '.' });
    }
    s
}

/// One drum pattern for `machine` ("808" or "909") in the style.
fn gen_drums(rng: &mut Rng, style: &Style, machine: &str, fill: bool) -> Value {
    let hard = style.name == "hard-techno";
    let dnb = style.name == "drum-and-bass";
    let mut lanes = serde_json::Map::new();
    let four = euclid(4, 0);
    let offbeat = euclid(4, 2);
    let backbeat = {
        let mut b = [false; 16];
        b[4] = true;
        b[12] = true;
        b
    };
    if machine == "808" {
        lanes.insert(
            "bd".into(),
            json!(lane(if dnb { euclid(3, 0) } else { four }, 'x')),
        );
        lanes.insert("sd".into(), json!(lane(backbeat, 'x')));
        lanes.insert(
            "ch".into(),
            json!(lane(euclid(if fill { 13 } else { 8 }, rng.below(2)), 'x')),
        );
        lanes.insert("oh".into(), json!(lane(offbeat, 'x')));
        if fill {
            lanes.insert("cp".into(), json!(lane(euclid(5, 3), 'x')));
            lanes.insert("cb".into(), json!(lane(euclid(3, 1), 'x')));
        } else if rng.chance(50) {
            lanes.insert("rs".into(), json!(lane(euclid(3, rng.below(4)), 'x')));
        }
        lanes.insert("ac".into(), json!(lane(euclid(2, 0), 'x')));
    } else {
        lanes.insert(
            "bd".into(),
            json!(lane(if dnb { euclid(2, 0) } else { four }, 'X')),
        );
        lanes.insert(
            "sd".into(),
            json!(lane(backbeat, if fill { 'F' } else { 'x' })),
        );
        lanes.insert(
            "ch".into(),
            json!(lane(euclid(if hard || fill { 16 } else { 8 }, 0), 'x')),
        );
        lanes.insert("oh".into(), json!(lane(offbeat, 'x')));
        if fill {
            lanes.insert("cc".into(), json!(lane(euclid(1, 0), 'X')));
            lanes.insert("lt".into(), json!(lane(euclid(4, 12), 'x')));
        } else if rng.chance(40) {
            lanes.insert("rc".into(), json!(lane(euclid(8, 1), 'x')));
        }
        lanes.insert("ac".into(), json!(lane(euclid(2, 0), 'X')));
    }
    json!({ "length": 16, "shuffle": style.shuffle > 0, "lanes": lanes })
}

// ---------------------------------------------------------- composing

/// Irregular phrase lengths; never 8, never the same for two machines
/// in a row.
const PHRASES: &[u32] = &[3, 5, 7, 11, 13];

struct Track {
    doc: Value,
    /// Pattern-change bars per machine (the anti-predictability proof).
    changes: BTreeMap<String, Vec<u32>>,
    bars: u32,
}

/// Compose a whole track document: patterns per machine plus a song
/// arrangement whose pattern changes follow irregular, desynchronized
/// phrase lengths, with asymmetric 303 knob automation.
fn compose(style: &Style, seed: u64, bars: u32, title: &str) -> Track {
    let bars = bars.clamp(16, 512);
    let mut rng = Rng::new(seed);
    let root = rng.below(12);
    let machines = ["303-1", "303-2", "808", "909"];
    // Entry bars are staggered; no machine waits for an 8-bar grid.
    let entry = [1u32, 6, 1, 4];
    let mut patterns = serde_json::Map::new();
    for (mi, m) in machines.iter().enumerate() {
        let mut bank = serde_json::Map::new();
        for v in 0..4 {
            let pat = if m.starts_with("303") {
                json!({
                    "length": 16, "shuffle": style.shuffle > 0,
                    "steps": gen_303(&mut rng, style, (root + mi * 7) % 12),
                })
            } else {
                gen_drums(&mut rng, style, m, v == 3)
            };
            bank.insert(format!("A{}", v + 1), pat);
        }
        patterns.insert(m.to_string(), Value::Object(bank));
    }

    let mut song = serde_json::Map::new();
    let mut changes: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    // Change bars of the machines already composed: the last machine
    // must not land where the other three already change, or all four
    // would change together (the house rule forbids it).
    let mut earlier: Vec<Vec<u32>> = Vec::new();
    for (mi, m) in machines.iter().enumerate() {
        let mut track = serde_json::Map::new();
        let mut start = serde_json::Map::new();
        start.insert("enabled".into(), json!(entry[mi] <= 1));
        if entry[mi] <= 1 {
            start.insert("pattern".into(), json!("A1"));
        }
        if m.starts_with("303") {
            start.insert("cutoff".into(), json!(35 + rng.below(30)));
            start.insert("resonance".into(), json!(85 + rng.below(35)));
            start.insert("env_mod".into(), json!(55 + rng.below(40)));
            start.insert("decay".into(), json!(45 + rng.below(50)));
            start.insert("accent".into(), json!(70 + rng.below(40)));
        }
        track.insert("1.1".into(), Value::Object(start));
        if entry[mi] > 1 {
            track.insert(
                format!("{}.1", entry[mi]),
                json!({ "enabled": true, "pattern": "A1" }),
            );
        }
        // Pattern changes on irregular phrases, offset per machine.
        let mut bar = entry[mi];
        let mut variant = 0usize;
        let mut my_changes = vec![entry[mi]];
        loop {
            // Pick the phrase; if it would land on a bar where every
            // earlier machine already changes (all four together on
            // the last machine), rotate to the next irregular phrase.
            let first = (rng.below(PHRASES.len()) + mi) % PHRASES.len();
            let mut phrase = PHRASES[first];
            for k in 1..PHRASES.len() {
                let all_together = earlier.len() == machines.len() - 1
                    && earlier.iter().all(|c| c.contains(&(bar + phrase)));
                if !all_together {
                    break;
                }
                phrase = PHRASES[(first + k) % PHRASES.len()];
            }
            bar += phrase;
            if bar > bars {
                break;
            }
            variant = (variant + 1 + rng.below(3)) % 4;
            let pos = format!("{bar}.1");
            let entry_v = track
                .entry(pos)
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .expect("track position is an object");
            entry_v.insert("pattern".into(), json!(format!("A{}", variant + 1)));
            my_changes.push(bar);
        }
        // Asymmetric knob rides on the 303s: every 1-3 bars, values
        // that do not mirror each other.
        if m.starts_with("303") {
            let mut bar = entry[mi] + 1;
            let mut cutoff = 40i64;
            while bar <= bars {
                cutoff = (cutoff + rng.below(41) as i64 - 18).clamp(15, 115);
                let pos = format!("{bar}.1");
                let e = track
                    .entry(pos)
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .expect("track position is an object");
                e.insert("cutoff".into(), json!(cutoff));
                if rng.chance(45) {
                    e.insert("resonance".into(), json!(70 + rng.below(55)));
                }
                bar += 1 + rng.below(3) as u32;
            }
        }
        earlier.push(my_changes.clone());
        changes.insert(m.to_string(), my_changes);
        song.insert(m.to_string(), Value::Object(track));
    }
    song.insert(
        "mixer".into(),
        json!({ "1.1": {
            "303-1.level": 100, "303-1.delay_send": 38,
            "303-2.level": 88, "303-2.delay_send": 24,
            "808.level": 112, "909.level": 104,
        }}),
    );
    song.insert(
        "delay".into(),
        json!({ "1.1": { "steps": 3, "feedback": 52 } }),
    );

    let doc = json!({
        "$schema": "https://pingw33n.github.io/OpenRB-338/schema/song-v1.json",
        "info": { "title": title, "text": format!(
            "{} track composed through orb-mcp (seed {seed}).", style.name) },
        "global": {
            "mode": "song", "tempo": style.tempo, "shuffle": style.shuffle,
            "loop": { "on": true, "start": "1.1", "end": format!("{}.1", bars + 1) },
        },
        "mixer": { "comp": "master" },
        "patterns": patterns,
        "song": song,
    });
    Track { doc, changes, bars }
}

/// Validate a song document and write it as `.rbs`; returns the bytes
/// written after a parse round-trip of the exact file content.
fn write_song_doc(doc: &Value, out: &Path, overwrite: bool) -> Result<usize, String> {
    // A song is a `.rbs` file: never let a tool replace some other
    // file of the user's, even with overwrite=true.
    let is_rbs = out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rbs"));
    if !is_rbs {
        return Err(format!(
            "{} is not a .rbs file name; songs are written as .rbs",
            out.display()
        ));
    }
    if out.exists() && !overwrite {
        return Err(format!(
            "{} already exists; pass overwrite=true to replace it",
            out.display()
        ));
    }
    let text = serde_json::to_string(doc).map_err(|e| e.to_string())?;
    let song = rbs::json::song_from_json(&text, &rbs::json::default_song())
        .map_err(|e| format!("invalid song document: {e}"))?;
    let bytes = song
        .write()
        .map_err(|e| format!("cannot write the song: {e}"))?;
    // Round-trip: the file we are about to leave on disk must parse
    // back as a song.
    rbs::Song::parse(&bytes).map_err(|e| format!("written song does not parse back: {e}"))?;
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(out, &bytes).map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    Ok(bytes.len())
}

// ------------------------------------------------------------ library

fn read_json_index(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Count entries of an index value without assuming its exact shape.
fn index_count(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.len(),
        Value::Object(o) => o
            .values()
            .map(|x| match x {
                Value::Array(a) => a.len(),
                Value::Object(inner) => inner
                    .values()
                    .map(|y| y.get("count").and_then(Value::as_u64).unwrap_or(0) as usize)
                    .sum(),
                _ => 0,
            })
            .sum(),
        _ => 0,
    }
}

fn list_dir_names(dir: &Path, ext: Option<&str>, limit: usize) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if ext.is_none_or(|x| name.to_lowercase().ends_with(x)) {
                names.push(name);
            }
        }
    }
    names.sort();
    names.truncate(limit);
    names
}

fn library_report(cfg: &Config) -> Value {
    let mut out = serde_json::Map::new();
    match &cfg.library {
        None => {
            out.insert(
                "library".into(),
                json!(
                    "not connected: set REBORN_MCP_LIBRARY to a \
                       reborn-338-samples checkout"
                ),
            );
        }
        Some(lib) => {
            let kits = read_json_index(&lib.join("drum-kits/index.json"));
            let midi = read_json_index(&lib.join("Midi/index.json"));
            let producers = read_json_index(&lib.join("Midi/produtores-midi.json"));
            let stems = read_json_index(&lib.join("Midi/stems-midi.json"));
            out.insert(
                "library".into(),
                json!({
                    "path": lib.display().to_string(),
                    "drum_kits_index_entries": kits.as_ref().map(index_count),
                    "midi_index_entries": midi.as_ref().map(index_count),
                    "midi_producers_entries": producers.as_ref().map(index_count),
                    "midi_stems_entries": stems.as_ref().map(index_count),
                    "midi_folders": list_dir_names(&lib.join("Midi/midi"), None, 40),
                    "midi_skills": list_dir_names(&lib.join("Midi/skills"), None, 60),
                }),
            );
        }
    }
    match &cfg.skills {
        None => {
            out.insert(
                "skills".into(),
                json!(
                    "not connected: set REBORN_MCP_SKILLS to the \
                       production skills folder"
                ),
            );
        }
        Some(sk) => {
            let names: Vec<String> = list_dir_names(sk, None, 400)
                .into_iter()
                .filter(|n| {
                    n.starts_with("ia-") || n.starts_with("producao-") || n.contains("reborn")
                })
                .collect();
            out.insert(
                "skills".into(),
                json!({ "path": sk.display().to_string(),
                        "production_skills": names }),
            );
        }
    }
    Value::Object(out)
}

/// Case-insensitive substring search over library file names and skill
/// names/descriptions. Read-only; returns paths, never file contents
/// of samples or melodies.
fn library_search(cfg: &Config, query: &str, limit: usize) -> Value {
    let q = query.to_lowercase();
    let mut hits: Vec<Value> = Vec::new();
    let walk = |root: &Path, kind: &str, depth: usize, hits: &mut Vec<Value>| {
        fn rec(dir: &Path, kind: &str, q: &str, depth: usize, limit: usize, hits: &mut Vec<Value>) {
            if depth == 0 || hits.len() >= limit {
                return;
            }
            let Ok(rd) = std::fs::read_dir(dir) else {
                return;
            };
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                if hits.len() >= limit {
                    return;
                }
                let name = e.file_name().to_string_lossy().into_owned();
                // "pack" is the sample payload of the kits: names and
                // indexes are the reference, never the audio files.
                if name.starts_with('.') || name == "target" || name == "pack" {
                    continue;
                }
                let path = e.path();
                if name.to_lowercase().contains(q) {
                    hits.push(json!({
                        "kind": kind, "name": name,
                        "path": path.display().to_string(),
                    }));
                }
                if path.is_dir() {
                    rec(&path, kind, q, depth - 1, limit, hits);
                }
            }
        }
        rec(root, kind, &q, depth, limit, hits);
    };
    if let Some(lib) = &cfg.library {
        walk(&lib.join("drum-kits"), "drum-kit", 3, &mut hits);
        walk(&lib.join("Midi"), "midi", 4, &mut hits);
    }
    if let Some(sk) = &cfg.skills {
        walk(sk, "skill", 1, &mut hits);
        // Also match skill descriptions (the SKILL.md frontmatter).
        if hits.len() < limit
            && let Ok(rd) = std::fs::read_dir(sk)
        {
            for e in rd.flatten() {
                if hits.len() >= limit {
                    break;
                }
                let md = e.path().join("SKILL.md");
                if let Ok(text) = std::fs::read_to_string(&md)
                    && text.lines().take(6).any(|l| l.to_lowercase().contains(&q))
                    && !hits
                        .iter()
                        .any(|h| h["path"].as_str() == Some(&e.path().display().to_string()))
                {
                    hits.push(json!({
                        "kind": "skill",
                        "name": e.file_name().to_string_lossy(),
                        "path": e.path().display().to_string(),
                    }));
                }
            }
        }
    }
    json!({ "query": query, "hits": hits })
}

// -------------------------------------------------------------- tools

const GUIDE: &str = "\
Composing with orb-mcp (Reborn 338)\n\
\n\
Songs are the JSON document of docs/song_json.md: patterns per machine \
(303-1, 303-2, 808, 909; banks A1-D8), a song arrangement of control \
changes at \"bar.step\" positions, mixer and effects. read_song returns \
that document for an .rbs; write_song validates and writes one back. \
create_track composes a complete track locally (seeded, offline) and \
returns the pattern-change bars per machine as proof of the \
arrangement.\n\
\n\
Anti-predictability, always: never change patterns every 8 bars, never \
change all machines on the same bar. Phrases run 3/5/7/11/13 bars, \
desynchronized per machine; 303 knobs (cutoff, resonance) move \
asymmetrically every 1-3 bars. A track that sounds written by a grid \
is wrong even when every pattern is right.\n\
\n\
The production library (list_library, search_library) is read-only \
reference: drum kits, MIDI stems per machine and the production \
skills. Use it to choose kits and read the style skills before \
composing; never copy another artist's melody or sample into a track.\n\
\n\
No tool needs the network or an API key. Files are written only where \
the arguments say; create_track and write_song refuse to overwrite \
unless overwrite=true.";

fn tool_defs() -> Value {
    let obj = |props: Value, required: Value| json!({ "type": "object", "properties": props, "required": required });
    json!([
        { "name": "get_guide",
          "description": "Composing guide: song document, arrangement rules, library use.",
          "inputSchema": obj(json!({}), json!([])) },
        { "name": "list_styles",
          "description": "Styles the generator knows, with tempo and character.",
          "inputSchema": obj(json!({}), json!([])) },
        { "name": "generate_pattern",
          "description": "One seeded pattern: 303 line in scale, or 808/909 euclidean lanes.",
          "inputSchema": obj(json!({
              "machine": { "type": "string", "enum": ["303", "808", "909"] },
              "style": { "type": "string" },
              "seed": { "type": "integer" },
              "fill": { "type": "boolean" }
          }), json!(["machine"])) },
        { "name": "alter_pattern",
          "description": "Vary a 303 pattern: seeded changes, staying in the style's scale.",
          "inputSchema": obj(json!({
              "steps": { "type": "array", "items": { "type": "string" } },
              "style": { "type": "string" },
              "seed": { "type": "integer" },
              "amount": { "type": "integer", "minimum": 1, "maximum": 16 }
          }), json!(["steps"])) },
        { "name": "shift_pattern",
          "description": "Rotate a 303 pattern by any number of steps.",
          "inputSchema": obj(json!({
              "steps": { "type": "array", "items": { "type": "string" } },
              "by": { "type": "integer" }
          }), json!(["steps", "by"])) },
        { "name": "create_track",
          "description": "Compose a complete track as .rbs + JSON; irregular phrases per machine.",
          "inputSchema": obj(json!({
              "style": { "type": "string" },
              "seed": { "type": "integer" },
              "bars": { "type": "integer", "minimum": 16, "maximum": 512 },
              "title": { "type": "string" },
              "out": { "type": "string", "description": "Output .rbs path" },
              "overwrite": { "type": "boolean" }
          }), json!(["out"])) },
        { "name": "list_library",
          "description": "Connected production library: kit/MIDI indexes, folders, skills.",
          "inputSchema": obj(json!({}), json!([])) },
        { "name": "search_library",
          "description": "Search kits, MIDI stems and skills by name/description. Paths only.",
          "inputSchema": obj(json!({
              "query": { "type": "string" },
              "limit": { "type": "integer", "minimum": 1, "maximum": 100 }
          }), json!(["query"])) },
        { "name": "list_songs",
          "description": "The .rbs songs in the songs folder.",
          "inputSchema": obj(json!({}), json!([])) },
        { "name": "read_song",
          "description": "An .rbs song as its JSON document (docs/song_json.md).",
          "inputSchema": obj(json!({
              "path": { "type": "string" }
          }), json!(["path"])) },
        { "name": "write_song",
          "description": "Validate a song JSON document and write it as .rbs.",
          "inputSchema": obj(json!({
              "document": { "type": "object" },
              "out": { "type": "string" },
              "overwrite": { "type": "boolean" }
          }), json!(["document", "out"])) },
        { "name": "validate_song",
          "description": "Check an .rbs round-trip; report tempo and change bars per machine.",
          "inputSchema": obj(json!({
              "path": { "type": "string" }
          }), json!(["path"])) },
    ])
}

fn arg_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument {key:?}"))
}

fn arg_u64(args: &Value, key: &str, default: u64) -> u64 {
    args.get(key).and_then(Value::as_u64).unwrap_or(default)
}

fn style_arg(args: &Value) -> Result<&'static Style, String> {
    let name = args
        .get("style")
        .and_then(Value::as_str)
        .unwrap_or("acid-house");
    style_of(name)
        .ok_or_else(|| format!("unknown style {name:?}; list_styles names the known ones"))
}

fn steps_arg(args: &Value) -> Result<Vec<String>, String> {
    let arr = args
        .get("steps")
        .and_then(Value::as_array)
        .ok_or("missing array argument \"steps\"")?;
    if arr.len() != 16 {
        return Err(format!("steps must hold 16 tokens, got {}", arr.len()));
    }
    arr.iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| "every step must be a string token".to_string())
        })
        .collect()
}

/// Pattern-change bars per machine read back from a song document:
/// the measured arrangement, not the intended one.
fn measured_changes(doc: &Value) -> BTreeMap<String, Vec<u32>> {
    let mut out = BTreeMap::new();
    if let Some(song) = doc.get("song").and_then(Value::as_object) {
        for m in ["303-1", "303-2", "808", "909"] {
            let mut bars = Vec::new();
            if let Some(track) = song.get(m).and_then(Value::as_object) {
                for (pos, ev) in track {
                    if ev.get("pattern").is_some()
                        && let Some(bar) = pos.split('.').next().and_then(|b| b.parse::<u32>().ok())
                    {
                        bars.push(bar);
                    }
                }
            }
            bars.sort_unstable();
            out.insert(m.to_string(), bars);
        }
    }
    out
}

fn call_tool(cfg: &Config, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "get_guide" => Ok(json!({ "guide": GUIDE })),
        "list_styles" => Ok(json!({
            "styles": STYLES.iter().map(|s| json!({
                "name": s.name, "tempo": s.tempo, "shuffle": s.shuffle,
                "note": s.note,
            })).collect::<Vec<_>>(),
        })),
        "generate_pattern" => {
            let machine = arg_str(args, "machine")?;
            let style = style_arg(args)?;
            let seed = arg_u64(args, "seed", 1);
            let mut rng = Rng::new(seed);
            let pattern = match machine {
                "303" => {
                    let root = rng.below(12);
                    json!({ "length": 16, "shuffle": style.shuffle > 0,
                            "steps": gen_303(&mut rng, style, root) })
                }
                "808" | "909" => gen_drums(
                    &mut rng,
                    style,
                    machine,
                    args.get("fill").and_then(Value::as_bool).unwrap_or(false),
                ),
                other => return Err(format!("unknown machine {other:?}")),
            };
            Ok(json!({ "machine": machine, "style": style.name,
                       "seed": seed, "pattern": pattern }))
        }
        "alter_pattern" => {
            let mut steps = steps_arg(args)?;
            let style = style_arg(args)?;
            let seed = arg_u64(args, "seed", 1);
            let amount = arg_u64(args, "amount", 4).clamp(1, 16) as usize;
            let mut rng = Rng::new(seed);
            let root = rng.below(12);
            for _ in 0..amount {
                let i = rng.below(16);
                steps[i] = if rng.chance(25) {
                    ".".to_string()
                } else {
                    let semi = (root + *rng.pick(style.scale)) % 13;
                    let mut s = KEYS[semi].to_string();
                    if rng.chance(25) {
                        s.push('!');
                    }
                    if rng.chance(20) {
                        s.push('~');
                    }
                    s
                };
            }
            Ok(json!({ "steps": steps, "seed": seed }))
        }
        "shift_pattern" => {
            let steps = steps_arg(args)?;
            let by = args
                .get("by")
                .and_then(Value::as_i64)
                .ok_or("missing integer argument \"by\"")?;
            let n = steps.len() as i64;
            let k = ((by % n) + n) % n;
            let mut out = steps.clone();
            for (i, s) in steps.iter().enumerate() {
                out[(i + k as usize) % steps.len()] = s.clone();
            }
            Ok(json!({ "steps": out, "by": by }))
        }
        "create_track" => {
            let style = style_arg(args)?;
            let seed = arg_u64(args, "seed", 1);
            let bars = arg_u64(args, "bars", 64) as u32;
            let title = args
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Untitled")
                .chars()
                .take(40)
                .collect::<String>();
            let out = cfg.song_path(arg_str(args, "out")?);
            let overwrite = args
                .get("overwrite")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let json_path = out.with_extension("json");
            if json_path.exists() && !overwrite {
                return Err(format!(
                    "{} already exists; pass overwrite=true to replace it",
                    json_path.display()
                ));
            }
            let track = compose(style, seed, bars, &title);
            let bytes = write_song_doc(&track.doc, &out, overwrite)?;
            let pretty = serde_json::to_string_pretty(&track.doc).map_err(|e| e.to_string())?;
            std::fs::write(&json_path, pretty)
                .map_err(|e| format!("cannot write {}: {e}", json_path.display()))?;
            // Measure the arrangement back from the written document.
            let measured = measured_changes(&track.doc);
            debug_assert_eq!(measured, track.changes);
            Ok(json!({
                "path": out.display().to_string(),
                "document": json_path.display().to_string(),
                "bytes": bytes,
                "style": style.name, "seed": seed,
                "bars": track.bars, "tempo": style.tempo,
                "pattern_change_bars": measured,
            }))
        }
        "list_library" => Ok(library_report(cfg)),
        "search_library" => {
            let query = arg_str(args, "query")?;
            let limit = arg_u64(args, "limit", 30).clamp(1, 100) as usize;
            Ok(library_search(cfg, query, limit))
        }
        "list_songs" => Ok(json!({
            "dir": cfg.dir.display().to_string(),
            "songs": list_dir_names(&cfg.dir, Some(".rbs"), 500),
        })),
        "read_song" => {
            let path = cfg.song_path(arg_str(args, "path")?);
            let text = orb_cli::songjson::to_json(&path).map_err(|f| f.1)?;
            let doc: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            Ok(json!({ "path": path.display().to_string(), "document": doc }))
        }
        "write_song" => {
            let doc = args
                .get("document")
                .ok_or("missing object argument \"document\"")?;
            let out = cfg.song_path(arg_str(args, "out")?);
            let overwrite = args
                .get("overwrite")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let bytes = write_song_doc(doc, &out, overwrite)?;
            Ok(json!({ "path": out.display().to_string(), "bytes": bytes }))
        }
        "validate_song" => {
            let path = cfg.song_path(arg_str(args, "path")?);
            let data =
                std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            rbs::Song::parse(&data)
                .map_err(|e| format!("{} does not parse: {e}", path.display()))?;
            let text = orb_cli::songjson::to_json(&path).map_err(|f| f.1)?;
            let doc: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            // And back: the document must rebuild a writable song.
            let song = rbs::json::song_from_json(&text, &rbs::json::default_song())
                .map_err(|e| format!("document does not rebuild: {e}"))?;
            song.write()
                .map_err(|e| format!("rebuilt song does not write: {e}"))?;
            Ok(json!({
                "path": path.display().to_string(),
                "valid": true,
                "title": doc.pointer("/info/title"),
                "tempo": doc.pointer("/global/tempo"),
                "mode": doc.pointer("/global/mode"),
                "pattern_change_bars": measured_changes(&doc),
            }))
        }
        other => Err(format!("unknown tool {other:?}")),
    }
}

// ----------------------------------------------------------- protocol

/// Handle one JSON-RPC message; `None` for notifications.
pub fn handle(cfg: &Config, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    let reply = |result: Value| {
        id.as_ref()
            .map(|id| json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    };
    let error = |code: i64, message: String| {
        id.as_ref().map(|id| {
            json!({ "jsonrpc": "2.0", "id": id,
                    "error": { "code": code, "message": message } })
        })
    };
    match method {
        "initialize" => reply(json!({
            "protocolVersion": params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2025-06-18"),
            "capabilities": { "tools": {}, "resources": {}, "prompts": {} },
            "serverInfo": { "name": "reborn-338", "version": env!("CARGO_PKG_VERSION") },
            "instructions": GUIDE,
        })),
        "notifications/initialized" | "notifications/cancelled" => None,
        "ping" => reply(json!({})),
        "tools/list" => reply(json!({ "tools": tool_defs() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(cfg, name, &args) {
                Ok(v) => reply(json!({
                    "content": [{ "type": "text",
                                  "text": serde_json::to_string_pretty(&v)
                                      .unwrap_or_default() }],
                    "structuredContent": v,
                    "isError": false,
                })),
                Err(e) => reply(json!({
                    "content": [{ "type": "text", "text": e }],
                    "isError": true,
                })),
            }
        }
        "resources/list" => reply(json!({ "resources": [
            { "uri": "reborn://guide", "name": "Composing guide",
              "mimeType": "text/plain" },
            { "uri": "reborn://library", "name": "Production library",
              "mimeType": "application/json" },
        ]})),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            match uri {
                "reborn://guide" => reply(json!({ "contents": [{
                    "uri": uri, "mimeType": "text/plain", "text": GUIDE,
                }]})),
                "reborn://library" => reply(json!({ "contents": [{
                    "uri": uri, "mimeType": "application/json",
                    "text": serde_json::to_string_pretty(&library_report(cfg))
                        .unwrap_or_default(),
                }]})),
                other => error(-32602, format!("unknown resource {other:?}")),
            }
        }
        "prompts/list" => reply(json!({ "prompts": [{
            "name": "make_track",
            "description": "Compose a complete Reborn 338 track in a style.",
            "arguments": [
                { "name": "style", "required": false },
                { "name": "bars", "required": false },
            ],
        }]})),
        "prompts/get" => {
            let a = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let style = a
                .get("style")
                .and_then(Value::as_str)
                .unwrap_or("acid-house");
            let bars = a.get("bars").and_then(Value::as_str).unwrap_or("64");
            reply(json!({ "messages": [{
                "role": "user",
                "content": { "type": "text", "text": format!(
                    "Use the reborn-338 tools: read get_guide and list_library, \
                     search the production skills for {style}, then create_track \
                     (style {style}, {bars} bars), validate_song the result and \
                     report the pattern-change bars per machine.") },
            }]}))
        }
        _ if id.is_none() => None,
        other => error(-32601, format!("unknown method {other:?}")),
    }
}

/// Serve newline-delimited JSON-RPC on stdin/stdout until EOF.
pub fn serve<R: BufRead, W: Write>(cfg: &Config, input: R, mut output: W) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({ "jsonrpc": "2.0", "id": null,
                    "error": { "code": -32700, "message": e.to_string() } });
                writeln!(output, "{err}")?;
                output.flush()?;
                continue;
            }
        };
        if let Some(resp) = handle(cfg, &msg) {
            writeln!(output, "{resp}")?;
            output.flush()?;
        }
    }
    Ok(())
}
