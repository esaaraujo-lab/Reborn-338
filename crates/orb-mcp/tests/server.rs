//! The server driven the way a client drives it: JSON-RPC messages in,
//! replies out, a real track written and read back.

use std::path::PathBuf;

use orb_mcp::{Config, handle};
use serde_json::{Value, json};

fn cfg(dir: &std::path::Path) -> Config {
    Config {
        dir: dir.to_path_buf(),
        library: None,
        skills: None,
    }
}

fn call(cfg: &Config, name: &str, args: Value) -> Value {
    let resp = handle(
        cfg,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                 "params": { "name": name, "arguments": args } }),
    )
    .expect("tools/call replies");
    let result = &resp["result"];
    assert_eq!(result["isError"], false, "{name}: {result}");
    result["structuredContent"].clone()
}

#[test]
fn handshake_and_tool_list() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    let init = handle(
        &cfg,
        &json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
                 "params": { "protocolVersion": "2025-06-18" } }),
    )
    .unwrap();
    assert_eq!(init["result"]["serverInfo"]["name"], "reborn-338");
    assert!(
        handle(
            &cfg,
            &json!({ "jsonrpc": "2.0",
                     "method": "notifications/initialized" })
        )
        .is_none()
    );
    let list = handle(
        &cfg,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    )
    .unwrap();
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for want in [
        "get_guide",
        "list_styles",
        "generate_pattern",
        "alter_pattern",
        "shift_pattern",
        "create_track",
        "list_library",
        "search_library",
        "read_song",
        "write_song",
        "validate_song",
    ] {
        assert!(names.contains(&want), "missing tool {want}: {names:?}");
    }
}

#[test]
fn seeded_patterns_repeat() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    let a = call(
        &cfg,
        "generate_pattern",
        json!({ "machine": "303", "style": "acid-house", "seed": 42 }),
    );
    let b = call(
        &cfg,
        "generate_pattern",
        json!({ "machine": "303", "style": "acid-house", "seed": 42 }),
    );
    assert_eq!(a, b, "same seed, same pattern");
    assert_eq!(a["pattern"]["steps"].as_array().unwrap().len(), 16);
    let drums = call(
        &cfg,
        "generate_pattern",
        json!({ "machine": "909", "style": "hard-techno", "seed": 7 }),
    );
    assert!(drums["pattern"]["lanes"]["bd"].is_string());
}

#[test]
fn create_track_writes_a_valid_irregular_song() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    let made = call(
        &cfg,
        "create_track",
        json!({ "style": "hard-techno", "seed": 2212, "bars": 96,
                "title": "MCP Proof", "out": "proof.rbs" }),
    );
    let path = PathBuf::from(made["path"].as_str().unwrap());
    assert!(path.exists());
    assert!(path.with_extension("json").exists());

    // Anti-predictability, measured from the reply: no machine changes
    // on a plain 8-bar grid, and the four never all change together.
    let changes = made["pattern_change_bars"].as_object().unwrap();
    let mut per_bar: std::collections::BTreeMap<u64, usize> = Default::default();
    for (machine, bars) in changes {
        let bars: Vec<u64> = bars
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap())
            .collect();
        assert!(bars.len() >= 4, "{machine} changes too rarely: {bars:?}");
        for w in bars.windows(2) {
            let phrase = w[1] - w[0];
            assert!(
                [3, 5, 7, 11, 13].contains(&phrase),
                "{machine} phrase of {phrase} bars at {}",
                w[0]
            );
        }
        for b in bars {
            *per_bar.entry(b).or_default() += 1;
        }
    }
    assert!(
        per_bar.values().all(|&n| n < 4),
        "all machines change together somewhere: {per_bar:?}"
    );

    // Round-trip through the tools: validate, read, write elsewhere.
    let valid = call(&cfg, "validate_song", json!({ "path": "proof.rbs" }));
    assert_eq!(valid["valid"], true);
    assert_eq!(valid["title"], "MCP Proof");
    let read = call(&cfg, "read_song", json!({ "path": "proof.rbs" }));
    let written = call(
        &cfg,
        "write_song",
        json!({ "document": read["document"], "out": "copy.rbs" }),
    );
    assert!(PathBuf::from(written["path"].as_str().unwrap()).exists());

    // Overwrite is refused without the flag.
    let resp = handle(
        &cfg,
        &json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call",
                 "params": { "name": "create_track",
                             "arguments": { "out": "proof.rbs" } } }),
    )
    .unwrap();
    assert_eq!(resp["result"]["isError"], true);
}

#[test]
fn library_tools_read_indexes_and_skills() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("samples");
    std::fs::create_dir_all(lib.join("drum-kits")).unwrap();
    std::fs::create_dir_all(lib.join("Midi/midi/bass")).unwrap();
    std::fs::create_dir_all(lib.join("Midi/skills/ia-hard-kits")).unwrap();
    std::fs::write(
        lib.join("drum-kits/index.json"),
        r#"{"kits":[{"name":"Hard Kit A"},{"name":"Acid Kit B"}]}"#,
    )
    .unwrap();
    std::fs::write(lib.join("Midi/index.json"), r#"[{"file":"a.mid"}]"#).unwrap();
    let skills = dir.path().join("skills");
    std::fs::create_dir_all(skills.join("ia-hard-techno")).unwrap();
    std::fs::write(
        skills.join("ia-hard-techno/SKILL.md"),
        "---\nname: ia-hard-techno\ndescription: hard techno production\n---\n",
    )
    .unwrap();
    let cfg = Config {
        dir: dir.path().to_path_buf(),
        library: Some(lib),
        skills: Some(skills),
    };
    let report = call(&cfg, "list_library", json!({}));
    assert_eq!(report["library"]["drum_kits_index_entries"], 2);
    assert_eq!(report["library"]["midi_index_entries"], 1);
    assert!(
        report["skills"]["production_skills"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "ia-hard-techno")
    );
    let hits = call(&cfg, "search_library", json!({ "query": "hard" }));
    assert!(
        hits["hits"].as_array().unwrap().len() >= 2,
        "kit folder and skill found: {hits}"
    );
}

#[test]
fn stdio_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":",
        "{\"name\":\"list_styles\",\"arguments\":{}}}\n",
    );
    let mut out: Vec<u8> = Vec::new();
    orb_mcp::serve(&cfg, input.as_bytes(), &mut out).unwrap();
    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "notification gets no reply");
    assert_eq!(lines[1]["id"], 2);
}

/// The anti-predictability rule holds for every seed and style, not
/// just the proof seed: irregular phrases, never all four machines
/// changing on the same bar.
#[test]
fn create_track_never_changes_all_machines_together() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    for style in [
        "acid-house",
        "hard-techno",
        "techno",
        "drum-and-bass",
        "electro",
    ] {
        for seed in 1..=12u64 {
            let made = call(
                &cfg,
                "create_track",
                json!({ "style": style, "seed": seed, "bars": 160,
                        "out": format!("{style}-{seed}.rbs") }),
            );
            let changes = made["pattern_change_bars"].as_object().unwrap();
            let mut per_bar: std::collections::BTreeMap<u64, usize> = Default::default();
            for (machine, bars) in changes {
                let bars: Vec<u64> = bars
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| b.as_u64().unwrap())
                    .collect();
                for w in bars.windows(2) {
                    assert!(
                        [3, 5, 7, 11, 13].contains(&(w[1] - w[0])),
                        "{style} seed {seed} {machine}: phrase {} at {}",
                        w[1] - w[0],
                        w[0]
                    );
                }
                for b in bars {
                    *per_bar.entry(b).or_default() += 1;
                }
            }
            assert!(
                per_bar.values().all(|&n| n < 4),
                "{style} seed {seed}: all machines change together: {per_bar:?}"
            );
        }
    }
}

/// Writing never replaces a non-song file, and the `.json` document
/// beside a created track is protected like the `.rbs` itself.
#[test]
fn writing_protects_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = cfg(dir.path());
    let refused = |name: &str, args: Value| {
        let resp = handle(
            &cfg,
            &json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call",
                     "params": { "name": name, "arguments": args } }),
        )
        .unwrap();
        assert_eq!(resp["result"]["isError"], true, "{name}: {resp}");
    };
    // A non-.rbs name is refused, even with overwrite.
    std::fs::write(dir.path().join("keep.txt"), "mine").unwrap();
    refused(
        "create_track",
        json!({ "out": "keep.txt", "overwrite": true }),
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("keep.txt")).unwrap(),
        "mine"
    );
    refused("create_track", json!({ "out": "song.json" }));
    // An existing .json sibling blocks create_track without overwrite
    // and is left untouched; no .rbs is written either.
    std::fs::write(dir.path().join("pair.json"), "mine too").unwrap();
    refused("create_track", json!({ "out": "pair.rbs" }));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("pair.json")).unwrap(),
        "mine too"
    );
    assert!(!dir.path().join("pair.rbs").exists());
}
