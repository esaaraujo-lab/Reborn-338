//! `orb to-json` and `orb from-json` (task-319, docs/song_json.md).
//!
//! - The round trip: every song of `tests/songs` (the corpus, RBS 4.x) and, with
//!   `ORB_THIRDPARTY_SONGS_DIR` set, every song of that folder (RBS 4.x and ReBirth 1.x) goes
//!   through to-json and from-json; the RBS 4.2 song it gives must load into the same engine state,
//!   render to the same samples and show the same `orb info` (the format aside), and its document
//!   must validate against `schema/song-v1.json`. The gated run renders thousands of songs on all
//!   cores (run it in release with `--nocapture` for the counts):
//!
//!   ```text
//!   ORB_THIRDPARTY_SONGS_DIR=~/rb-songs/songs cargo test --release -p orb-cli --test songjson \
//!       thirdparty -- --nocapture
//!   ```
//! - The command line: partial documents, `--merge-onto`, `--check`, the refusals.
//! - The worked example of docs/song_json.md converts and renders.

mod common;
#[path = "../../../tests/common/python.rs"]
mod python;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use common::root;
use orb_cli::info::SongFacts;
use orb_cli::mods::ModOpts;
use orb_cli::render::{Parsed, Renderer, read_song};
use orb_cli::songjson;
use orb_engine::song::{Device, LoadForm, Song as EngineSong};
use serde_json::Value;

fn orb() -> Command {
    Command::new(env!("CARGO_BIN_EXE_orb"))
}

/// The two schemas, compiled.
struct Validator {
    schemas: boon::Schemas,
    song: boon::SchemaIndex,
    pattern: boon::SchemaIndex,
}

impl Validator {
    fn new() -> Self {
        let read = |n: &str| -> Value {
            serde_json::from_slice(&std::fs::read(root().join("schema").join(n)).unwrap()).unwrap()
        };
        let mut c = boon::Compiler::new();
        c.add_resource(rbs::json::SONG_SCHEMA, read("song-v1.json"))
            .unwrap();
        c.add_resource(rbs::json::PATTERN_SCHEMA, read("pattern-v1.json"))
            .unwrap();
        let mut schemas = boon::Schemas::new();
        let song = c.compile(rbs::json::SONG_SCHEMA, &mut schemas).unwrap();
        let pattern = c.compile(rbs::json::PATTERN_SCHEMA, &mut schemas).unwrap();
        Validator {
            schemas,
            song,
            pattern,
        }
    }

    fn song(&self, text: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        self.schemas
            .validate(&v, self.song)
            .map_err(|e| format!("{e:#}"))
    }

    fn pattern(&self, text: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        self.schemas
            .validate(&v, self.pattern)
            .map_err(|e| format!("{e:#}"))
    }
}

/// Each track as the DLL's list after the inserts: one value per tick and controller, the last
/// inserted (`sub_10014750`, docs/song_load.md 12.6).
fn lists(s: &EngineSong) -> Vec<BTreeMap<(u32, u8), u8>> {
    s.tracks
        .iter()
        .map(|t| t.iter().map(|e| ((e.tick, e.ctrl), e.value)).collect())
        .collect()
}

/// The device blocks of `s` as the engine receives them, each byte as it plays: a 1.x import's
/// 909 is the ctor's with the live enabled byte its `4/74 {0, 0}` sets, a pattern's shuffle
/// flag is tested against zero (0x100253D0), a 909 drum byte from 5 up plays as 5 (only the
/// flam retrigger, 0x1002AAC0), and a 303 tone of 13..24 without "up" as tone - 12 with it
/// (0x10023E61). The document writes these as their equals; the renders check that they are.
fn blocks(s: &EngineSong) -> Vec<Vec<u8>> {
    let mut s = s.clone();
    if s.form == LoadForm::Rb1x {
        s.tr909.params[0] = 0;
    }
    for t in &mut s.tb303 {
        for p in &mut t.patterns {
            p.shuffle = (p.shuffle != 0) as u8;
            for st in &mut p.steps {
                if st.note > 12 && st.up == 0 {
                    st.note -= 12;
                    st.up = 1;
                }
            }
        }
    }
    for (d, p) in s
        .tr808
        .patterns
        .iter_mut()
        .map(|p| (8, p))
        .chain(s.tr909.patterns.iter_mut().map(|p| (9, p)))
    {
        p.shuffle = (p.shuffle != 0) as u8;
        for st in &mut p.steps {
            for (c, x) in st.iter_mut().enumerate() {
                if d == 9 && c > 0 {
                    *x = (*x).min(5);
                }
            }
        }
    }
    Device::ALL.iter().map(|&d| s.device_payload(d)).collect()
}

fn facts_of(parsed: &Parsed, song: &EngineSong) -> SongFacts {
    let mut f = match parsed {
        Parsed::Rbs(s) => SongFacts::of_loaded(s, song),
        Parsed::Rb1x(s) => SongFacts::of_1x(s, song),
    };
    f.rb1x = false;
    f.version = String::new();
    f
}

/// One song's round trip; `Ok` with whether it was rendered.
fn round_trip(path: &Path, v: &Validator, r: Option<&mut Renderer>) -> Result<(), String> {
    let orig = read_song(path).map_err(|e| format!("read: {}", e.1))?;
    let text = songjson::to_json(path).map_err(|e| format!("to-json: {}", e.1))?;
    v.song(&text).map_err(|e| format!("schema: {e}"))?;
    let song =
        songjson::from_json(&text, "doc", None).map_err(|e| format!("from-json: {}", e.1))?;
    let bytes = song.write().map_err(|e| format!("write: {e}"))?;
    let back = rbs::Song::parse(&bytes).map_err(|e| format!("re-read: {e}"))?;
    assert_eq!(back.head.version(), "4.2");
    let engine = orb_engine::load::convert(&back).map_err(|e| format!("load: {e}"))?;
    if engine.globals != orig.song.globals {
        return Err(format!(
            "globals {:?} != {:?}",
            engine.globals, orig.song.globals
        ));
    }
    let (a, b) = (blocks(&orig.song), blocks(&engine));
    if let Some(d) = (0..9).find(|&d| a[d] != b[d]) {
        return Err(format!("device {:?} differs", Device::ALL[d]));
    }
    if lists(&orig.song) != lists(&engine) {
        return Err("the tracks differ".into());
    }
    if engine.mod_name != orig.song.mod_name {
        return Err("the mod differs".into());
    }
    let f0 = facts_of(&orig.parsed, &orig.song);
    let f1 = facts_of(&Parsed::Rbs(Box::new(back)), &engine);
    if f0 != f1 {
        return Err(format!("orb info differs: {f0:?} != {f1:?}"));
    }
    if let Some(r) = r {
        let render = |r: &mut Renderer, s: &EngineSong| {
            let mut s = s.clone();
            // the comparison is of the two songs; the built-in kit plays both
            s.mod_name = "Standard ReBirth".into();
            r.render("song", &s, 9088).map_err(|e| e.1)
        };
        let x = render(r, &orig.song)?;
        let y = render(r, &engine)?;
        if x != y {
            let i = x.iter().zip(&y).position(|(a, b)| a != b);
            return Err(format!(
                "the renders differ: {} and {} samples, first at {i:?}",
                x.len(),
                y.len()
            ));
        }
    }
    Ok(())
}

fn songs_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            songs_under(&p, out);
        } else if p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().to_lowercase().contains(".rbs"))
        {
            out.push(p);
        }
    }
}

/// Runs [`round_trip`] over `songs` on all cores; returns the failures and the counts.
fn run_all(songs: &[PathBuf], render: bool) -> (Vec<String>, BTreeMap<String, usize>) {
    let v = Validator::new();
    let next = Mutex::new(0usize);
    let out = Mutex::new((Vec::new(), BTreeMap::new()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut r = Renderer::new(ModOpts::default());
                // round-trip equality on the fast ReBirth engine, not DW-303
                r.dw303 = false;
                loop {
                    let i = {
                        let mut n = next.lock().unwrap();
                        *n += 1;
                        *n - 1
                    };
                    let Some(p) = songs.get(i) else { break };
                    let data = std::fs::read(p).unwrap();
                    let kind = if data.starts_with(b"MThd") {
                        "1.x"
                    } else if data.starts_with(b"CAT ") {
                        "4.x"
                    } else {
                        "other"
                    };
                    let res = if kind == "other" || read_song(p).is_err() {
                        // a file no orb command reads (no song): not a round trip
                        Err(None)
                    } else {
                        round_trip(p, &v, render.then_some(&mut r)).map_err(Some)
                    };
                    let mut o = out.lock().unwrap();
                    let key = match &res {
                        Ok(()) => format!("{kind} equal"),
                        Err(None) => "not a song orb reads".to_string(),
                        Err(Some(_)) => format!("{kind} FAIL"),
                    };
                    *o.1.entry(key).or_insert(0) += 1;
                    if let Err(Some(e)) = res {
                        o.0.push(format!("{}: {e}", p.display()));
                    }
                }
            });
        }
    });
    out.into_inner().unwrap()
}

#[test]
fn every_corpus_song_round_trips() {
    let mut songs = Vec::new();
    songs_under(&root().join("tests/songs"), &mut songs);
    // the songs of the corpus manifest are all among them
    let m: Value =
        serde_json::from_slice(&std::fs::read(root().join("tests/refs/manifest.json")).unwrap())
            .unwrap();
    for set in m.as_object().unwrap().values() {
        for e in set.as_object().unwrap().values() {
            if let Some(s) = e.get("song").and_then(Value::as_str) {
                let p = root().join(s);
                assert!(songs.iter().any(|x| x == &p), "{s}");
            }
        }
    }
    let (fails, counts) = run_all(&songs, true);
    println!("tests/songs: {counts:?}");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    assert_eq!(counts.get("4.x equal"), Some(&songs.len()));
}

#[test]
fn thirdparty() {
    let Some(dir) = orb_testkit::thirdparty_songs() else {
        return;
    };
    let mut songs = Vec::new();
    songs_under(&dir, &mut songs);
    let (fails, counts) = run_all(&songs, true);
    println!("{}: {} files: {counts:?}", dir.display(), songs.len());
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn the_schemas_are_what_the_tool_writes() {
    let o = python::python()
        .arg(root().join("tools/song_schema.py"))
        .arg("--check")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn the_default_song_is_the_engines_new_song() {
    let d = rbs::json::default_song();
    let e = orb_engine::load::convert(&d).unwrap();
    assert_eq!(e.tb303[0].params, orb_engine::tb303::DEFAULT_PARAMS);
    assert_eq!(e.tb303[1].params, orb_engine::tb303::DEFAULT_PARAMS);
    assert_eq!(e.tr808.params, orb_engine::tr808::DEFAULT_PARAMS);
    assert_eq!(e.tr909.params, orb_engine::tr909::DEFAULT_PARAMS);
    assert_eq!(e.delay.params, orb_engine::delay::DEFAULTS);
    assert_eq!(e.dist.params, orb_engine::dist::DEFAULTS);
    assert_eq!(e.pcf.params, orb_engine::pcf::DEFAULTS);
    assert_eq!(e.comp.params, orb_engine::comp::DEFAULTS);
    let m = orb_engine::frame::MixerParams::from(&e.mixer);
    assert_eq!(m, orb_engine::frame::MixerParams::default());
    // the globals ctor sub_10018AC0 (docs/initial_investigation.md): tempo 120000, loop end
    // 768, shuffle 64, the rest 0
    let g = &e.globals;
    assert_eq!(
        (g.tempo, g.loop_start, g.loop_end, g.shuffle),
        (120_000, 0, 768, 64)
    );
    assert_eq!((g.song_mode, g.loop_on, g.vintage), (0, 0, 0));
}

#[test]
fn the_track_ranges_are_the_loads() {
    for t in 0..9u8 {
        for c in 0..=255u8 {
            assert_eq!(
                rbs::json::track_range(t as usize, c),
                orb_engine::load::control_range(t, c),
                "track {t} controller {c}"
            );
        }
    }
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn shipped(name: &str) -> PathBuf {
    root().join("tests/songs/shipped").join(name)
}

#[test]
fn the_commands_convert_and_merge() {
    let d = tmp();
    let song = shipped("Fast Forward.rbs");
    // to-json to stdout and to a file give the same text
    let o = orb().arg("to-json").arg(&song).output().unwrap();
    assert!(o.status.success());
    let json = d.path().join("ff.json");
    assert!(
        orb()
            .arg("to-json")
            .arg(&song)
            .arg("-o")
            .arg(&json)
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(std::fs::read(&json).unwrap(), o.stdout);
    // from-json writes a 4.2 song
    let out = d.path().join("ff.rbs");
    assert!(
        orb()
            .args(["from-json"])
            .arg(&json)
            .arg("-o")
            .arg(&out)
            .status()
            .unwrap()
            .success()
    );
    let back = rbs::Song::parse(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(back.head.version(), "4.2");
    // --check writes nothing
    let o = orb()
        .args(["from-json", "--check"])
        .arg(&json)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    // a pattern set merges into another song: only B1 of the first 303 and the tempo change
    let set = d.path().join("set.json");
    std::fs::write(
        &set,
        format!(
            "{{\"$schema\": \"{}\",\n \"global\": {{\"tempo\": 133.25}},\n \"patterns\": \
             {{\"303-1\": {{\"B1\": {{\"length\": 4, \"steps\": [\"C!\", \"D#~\", \".\", \
             \"G^\", \".\", \".\", \".\", \".\", \".\", \".\", \".\", \".\", \".\", \".\", \
             \".\", \".\"]}}}}}}}}",
            rbs::json::SONG_SCHEMA
        ),
    )
    .unwrap();
    let base = shipped("Calm.rbs");
    let merged = d.path().join("merged.rbs");
    let o = orb()
        .arg("from-json")
        .arg(&set)
        .arg("--merge-onto")
        .arg(&base)
        .arg("-o")
        .arg(&merged)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let m = rbs::Song::parse(&std::fs::read(&merged).unwrap()).unwrap();
    let mut want = songjson::engine_view(&read_song(&base).unwrap());
    want.glob.tempo = 133_250;
    let p = &mut want.tb303[0].patterns[8];
    *p = rbs::json::empty_303();
    p.length = 4;
    for (i, t) in ["C!", "D#~", ".", "G^"].iter().enumerate() {
        p.steps[i] = rbs::json::parse_step(t).unwrap();
    }
    let reparse = |s: &rbs::Song| rbs::Song::parse(&s.write().unwrap()).unwrap();
    assert_eq!(m, reparse(&want));
    // without --merge-onto the rest is the default new song
    let alone = d.path().join("alone.rbs");
    assert!(
        orb()
            .arg("from-json")
            .arg(&set)
            .arg("-o")
            .arg(&alone)
            .status()
            .unwrap()
            .success()
    );
    let a = rbs::Song::parse(&std::fs::read(&alone).unwrap()).unwrap();
    let mut want = rbs::json::default_song();
    want.glob.tempo = 133_250;
    want.tb303[0].patterns[8] = m.tb303[0].patterns[8].clone();
    assert_eq!(a, reparse(&want));
    // and it renders
    let o = orb()
        .arg("render")
        .arg(&alone)
        .arg("-o")
        .arg(d.path().join("a.wav"))
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn a_refusal_names_the_path_and_writes_nothing() {
    let d = tmp();
    let doc = d.path().join("bad.json");
    let mut steps = vec!["\".\""; 16];
    steps[5] = "\"H\"";
    std::fs::write(
        &doc,
        format!(
            "{{\"$schema\": \"{}\", \"patterns\": {{\"303-1\": {{\"A3\": {{\"steps\": [{}]}}}}}}}}",
            rbs::json::SONG_SCHEMA,
            steps.join(", ")
        ),
    )
    .unwrap();
    let out = d.path().join("bad.rbs");
    for check in [false, true] {
        let mut c = orb();
        c.arg("from-json").arg(&doc);
        if check {
            c.arg("--check");
        } else {
            c.arg("-o").arg(&out);
        }
        let o = c.output().unwrap();
        assert_eq!(o.status.code(), Some(1));
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            err.contains("/patterns/303-1/A3/steps/5: \"H\": \"H\" is not a note"),
            "{err}"
        );
        assert!(!out.exists());
    }
    // a document that is no song
    std::fs::write(&doc, "{\"tempo\": 120}").unwrap();
    let o = orb()
        .arg("from-json")
        .arg("--check")
        .arg(&doc)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("no \"$schema\""));
    // -o or --check is needed
    let o = orb().arg("from-json").arg(&doc).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
}

/// The first ```json block after the heading "9. A worked example" of docs/song_json.md.
fn worked_example() -> String {
    let doc = std::fs::read_to_string(root().join("docs/song_json.md")).unwrap();
    let at = doc
        .find("\n9. A worked example\n")
        .expect("the example's heading");
    let rest = &doc[at..];
    let start = rest.find("```json\n").unwrap() + 8;
    let end = start + rest[start..].find("```").unwrap();
    rest[start..end].to_string()
}

#[test]
fn the_worked_example_converts_and_renders() {
    let d = tmp();
    let text = worked_example();
    Validator::new().song(&text).unwrap();
    let doc = d.path().join("example.json");
    std::fs::write(&doc, &text).unwrap();
    let song = d.path().join("example.rbs");
    let o = orb()
        .arg("from-json")
        .arg(&doc)
        .arg("-o")
        .arg(&song)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let wav = d.path().join("example.wav");
    let o = orb()
        .arg("render")
        .arg(&song)
        .arg("-o")
        .arg(&wav)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    // it is not silence
    let pcm = std::fs::read(&wav).unwrap();
    assert!(
        pcm[44..]
            .chunks(2)
            .any(|s| i16::from_le_bytes([s[0], s[1]]).abs() > 1000)
    );
    // and to-json gives back what the example says, every value the example omits aside
    let back = String::from_utf8(orb().arg("to-json").arg(&song).output().unwrap().stdout).unwrap();
    let a = rbs::json::song_from_json(&text, &rbs::json::default_song()).unwrap();
    let b = rbs::json::song_from_json(&back, &rbs::json::default_song()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn a_clipboard_document_validates() {
    let v = Validator::new();
    let mut p = rbs::json::empty_303();
    p.steps[0] = rbs::json::parse_step("C#^!~").unwrap();
    let t = rbs::json::clipboard_text("303", &rbs::json::Pattern::Tb303(p)).unwrap();
    v.pattern(&t).unwrap();
    // each mark at most once, in any order, as the reader takes them
    assert!(v.pattern(&t.replace("C#^!~", "C#~!v^")).is_ok());
    for bad in ["C#!!", "C#^^", "C#~v~", "H", "C#x"] {
        assert!(v.pattern(&t.replace("C#^!~", bad)).is_err(), "{bad}");
        assert!(rbs::json::parse_step(bad).is_err(), "{bad}");
    }
    let mut p = rbs::json::empty_drum();
    p.steps[0] = [77, 1, 2, 3, 4, 5, 6, 0, 0, 0, 0, 0];
    let t = rbs::json::clipboard_text("909", &rbs::json::Pattern::Drum(rbs::DrumKind::Tr909, p))
        .unwrap();
    v.pattern(&t).unwrap();
    assert!(v.pattern(&t.replace("\"909\"", "\"808\"")).is_err());
}

fn out(args: &[&str]) -> (Option<i32>, String, String) {
    let o = orb().args(args).output().unwrap();
    (
        o.status.code(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// `orb help` is clap's help for a command and prints a guide by its name, as `git help`.
#[test]
fn orb_help_prints_the_commands_and_the_guide() {
    assert_eq!(out(&["help"]), out(&["--help"]));
    assert_eq!(out(&["help"]).0, Some(0));
    for cmd in [
        &["render"][..],
        &["to-json"],
        &["from-json"],
        &["mod", "pack"],
        &["help"],
    ] {
        let mut with = cmd.to_vec();
        with.push("--help");
        let mut via = vec!["help"];
        via.extend_from_slice(cmd);
        assert_eq!(out(&via), out(&with), "{cmd:?}");
    }
    // the top level's list still ends with help, as clap's own help subcommand wrote it
    let top = out(&["--help"]).1;
    assert!(
        top.contains("\n  help       Print this message or the help of the given subcommand(s)\n"),
        "{top}"
    );
    // the guide is docs/song_json.md as it is
    let (code, text, _) = out(&["help", "song-json"]);
    assert_eq!(code, Some(0));
    let doc = std::fs::read_to_string(root().join("docs/song_json.md")).unwrap();
    assert_eq!(text, doc);
    // an unknown topic lists the guides
    let (code, _, err) = out(&["help", "nope"]);
    assert_eq!(code, Some(2));
    assert!(
        err.contains("no command or guide 'nope'") && err.contains("song-json"),
        "{err}"
    );
    // to-json's and from-json's help end with the guide
    for cmd in ["to-json", "from-json"] {
        let h = out(&[cmd, "--help"]).1;
        assert_eq!(
            h.trim_end().lines().last(),
            Some("The format: orb help song-json"),
            "{h}"
        );
    }
}

/// The guide reads as plain text in a terminal and stands alone: short lines, no references to
/// the repository (the schema URLs are its one link).
#[test]
fn the_guide_is_self_contained() {
    let doc = std::fs::read_to_string(root().join("docs/song_json.md")).unwrap();
    for (i, l) in doc.lines().enumerate() {
        assert!(
            l.chars().count() < 100,
            "line {}: {} columns",
            i + 1,
            l.chars().count()
        );
        let l2 = l.replace("https://pingw33n.github.io/OpenRB-338/schema/", "");
        for bad in [
            "task-", "crates/", "docs/", ".rs", "0x", "OB-", "http", "<", "|",
        ] {
            assert!(!l2.contains(bad), "line {}: {bad:?} in {l:?}", i + 1);
        }
    }
}
