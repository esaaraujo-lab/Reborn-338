//! task-197 AC #5: every control the plugin's panel shows is a host parameter with a stable id.
//! `param_ids.txt` lists them (id, what it sets, range, default); a change of the list fails.

use std::sync::Arc;

use orb_engine::tables::Tables;
use orb_player::Player;
use orb_plugin::instance::{OrbParams, values_of};
use orb_plugin::params::{self, COUNT, SPECS, Target};

fn listing() -> String {
    SPECS
        .iter()
        .map(|s| {
            format!(
                "{}\t{:?}\t{}..={}\t{}\n",
                params::id(s.target),
                s.target,
                s.min,
                s.max,
                s.default
            )
        })
        .collect()
}

#[test]
fn the_ids_do_not_change() {
    let want = include_str!("param_ids.txt");
    let got = listing();
    if got != want {
        let first = want
            .lines()
            .zip(got.lines())
            .find(|(a, b)| a != b)
            .map(|(a, b)| format!("committed {a:?}, now {b:?}"));
        panic!(
            "the parameter list changed ({} lines committed, {} now; {first:?}). The ids are \
             permanent: hosts save automation and state under them. Now:\n{got}",
            want.lines().count(),
            got.lines().count()
        );
    }
}

#[test]
fn the_ids_are_unique_and_short() {
    let p = OrbParams::new();
    let mut ids = p.ids().to_vec();
    assert_eq!(ids.len(), COUNT);
    // nice-plug hashes the ids; it asks for up to 6 characters
    assert!(ids.iter().all(|i| i.len() <= 6), "{ids:?}");
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), COUNT);
}

/// The visible controls (task-185): every controller of the nine devices (the 303s' and drum
/// machines' on/off and pattern included, the five 808 voice switches 11, 14, 17, 19, 21), the
/// mixer's master, inserts, mutes, levels, pans, sends and distortion switches and the shuffle.
/// Hidden in the plugin and not parameters: the pattern/song switch, loop, Rewind, Record, the
/// tempo buttons; not parameters either: Play/Stop (the preview) and the mode (task-217).
#[test]
fn every_visible_control_is_a_parameter() {
    use orb_engine::song::Device::*;
    let has = |t: Target| SPECS.iter().any(|s| s.target == t);
    for (d, n) in [
        (Tb303_1, 9),
        (Tb303_2, 9),
        (Tr808, 29),
        (Tr909, 30),
        (Delay, 5),
        (Distortion, 3),
        (Pcf, 7),
        (Compressor, 3),
    ] {
        for c in 0..n {
            assert!(has(Target::Ctrl(d, c)), "{d:?} {c}");
        }
    }
    for c in [11, 14, 17, 19, 21] {
        let s = SPECS
            .iter()
            .find(|s| s.target == Target::Ctrl(Tr808, c))
            .unwrap();
        assert_eq!((s.min, s.max), (0, 1), "808 switch {c}");
    }
    for c in 0..4 {
        for k in 0..5 {
            assert!(has(Target::Channel(c, k)));
        }
    }
    for t in [
        Target::Master,
        Target::CompId,
        Target::PcfId,
        Target::Shuffle,
    ] {
        assert!(has(t), "{t:?}");
    }
}

/// The mode is a host parameter again (`mode`, 0 Song..3 Note) so
/// automation can change it; `g1`, orb's Play/Stop until task-217,
/// stays unused, and Play/Stop are the preview. The 123 parameters of
/// the released build keep their ids and order; the mode and the 126
/// Studio parameters are appended after them.
#[test]
fn the_mode_is_a_host_parameter_appended_after_the_released_123() {
    let p = OrbParams::new();
    assert!(p.param("g1").is_none());
    assert!(!p.ids().iter().any(|i| i == "g1"));
    assert!(!include_str!("param_ids.txt").contains("g1\t"));
    assert_eq!(COUNT, 439);
    assert_eq!(SPECS[123].target, Target::Mode);
    assert_eq!(p.ids()[123], "mode");
    assert_eq!(p.param("mode").unwrap().value(), 0, "Song by default");
    assert_eq!(
        p.param("g20").unwrap().value(),
        64,
        "the shuffle keeps its id"
    );
    // the Studio parameters follow, sampler first, reverb last of them;
    // the mastering suite is appended after all 250 (D-MST-8)
    assert_eq!(p.ids()[124], "707p");
    assert_eq!(p.ids()[249], "rv5");
    assert_eq!(p.ids()[250], "mb0");
    assert_eq!(p.ids()[416], "vs7p6");
    // the Master Rack's 22 are appended after the 417, ids mr0..mr21
    assert_eq!(p.ids()[417], "mr0");
    assert_eq!(p.ids()[COUNT - 1], "mr21");
    assert_eq!(SPECS[417].target, Target::MasterRack(0));
}

/// The defaults are the new song's values (`docs/song_load.md` section 4.9): a new instance's
/// parameters change nothing in a new song.
#[test]
fn the_defaults_are_the_new_songs_values() {
    let (p, _a) = Player::new(
        Arc::new(Tables::new()),
        Some(rbm::standard::builtin_samples()),
    );
    let e = p.build_new(Some(rbm::standard::builtin_samples()));
    let engine = values_of(&e);
    let ours = OrbParams::new().values();
    for (i, s) in SPECS.iter().enumerate() {
        // the mode is the instance's, not an engine byte; every other
        // parameter reads in a new song (the Studio ones as their
        // default settings, which the spec defaults must equal)
        if s.target != Target::Mode {
            assert!(
                params::engine_byte(&e, s.target).is_some(),
                "{:?}",
                s.target
            );
        }
        assert_eq!(ours[i], engine[i], "{}", params::id(s.target));
    }
}

#[test]
fn the_values_read_and_parse() {
    for s in &SPECS {
        for v in s.min as i32..=s.max as i32 {
            let t = params::display(s, v);
            assert_eq!(params::parse(s, &t), Some(v), "{:?} {v} {t:?}", s.target);
        }
    }
    let pat = SPECS
        .iter()
        .find(|s| s.target == Target::Ctrl(orb_engine::song::Device::Tr909, 1))
        .unwrap();
    assert_eq!(params::display(pat, 0), "A1");
    assert_eq!(params::display(pat, 31), "D8");
}

/// task-220: the host shows the devices as 303-1, 303-2, 808 and 909, never as the
/// Roland names; the ids (`param_ids.txt`) are unchanged.
#[test]
fn the_device_names_have_no_orb_prefix() {
    use orb_engine::song::Device::*;
    let name = |d, c| params::name(Target::Ctrl(d, c));
    assert_eq!(name(Tb303_1, 3), "303-1 Cutoff");
    assert_eq!(name(Tb303_2, 0), "303-2 On");
    assert_eq!(name(Tr808, 0), "808 On");
    assert_eq!(name(Tr909, 0), "909 On");
}

/// task-293: no parameter name or group has the ORB- prefix or a "303 1" form, and the MIDI
/// clip sections read 303-1 and 303-2.
#[test]
fn no_orb_prefix_or_old_303_forms_in_names() {
    for s in &SPECS {
        for t in [params::name(s.target), params::group(s.target).to_string()] {
            for bad in ["ORB-", "303 1", "303 2", "303 #"] {
                assert!(!t.contains(bad), "{bad} in {t:?}");
            }
        }
    }
    assert_eq!(orb_plugin::clip::SECTIONS, ["303-1", "303-2", "808", "909"]);
}

/// The Master Rack parameters round-trip through the engine bytes:
/// every host value of an appended spec, set on the default rack
/// settings, reads back as itself (the switches through 0/127, the
/// LFO target as its index).
#[test]
fn the_master_rack_parameters_round_trip() {
    use orb_engine::master_rack::{
        MasterRackSettings, master_rack_param_byte, set_master_rack_param,
    };
    let d = MasterRackSettings::default();
    for s in &SPECS[417..] {
        let Target::MasterRack(p) = s.target else {
            panic!("appended spec is not the rack: {:?}", s.target);
        };
        assert_eq!(
            params::value_of(s, master_rack_param_byte(&d, p)),
            s.default as i32,
            "{}",
            params::id(s.target)
        );
        for v in s.min as i32..=s.max as i32 {
            let mut t = d;
            set_master_rack_param(&mut t, p, v as u8);
            assert_eq!(
                params::value_of(s, master_rack_param_byte(&t, p)),
                v,
                "{} {v}",
                params::id(s.target)
            );
        }
        // the live command (automation / editor edit) and its inverse
        // (the editor's panel message back to the host parameter)
        let c = params::command(s, s.default as i32).expect("a rack command");
        assert!(
            matches!(
                c,
                orb_player::Command::MasterRack { param, value }
                    if param == p && value == s.default
            ),
            "{c:?}"
        );
        assert_eq!(
            params::of_command(&c),
            Some((417 + p as usize, s.default as i32))
        );
    }
}
