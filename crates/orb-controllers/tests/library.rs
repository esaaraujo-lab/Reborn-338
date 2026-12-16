//! The shipped library (`controllers/` in the repository root):
//! every map parses and validates, recognition picks the right
//! device, and a mapped control moves the right target under
//! synthetic MIDI — the Linux test of the whole pipeline short of
//! real hardware.

use std::path::PathBuf;

use orb_controllers::{ActionKind, ControllerMap, Index, MapRuntime, MidiMessage, identify};

fn controllers_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../controllers")
}

fn load_index() -> Index {
    let text = std::fs::read_to_string(controllers_dir().join("index.json"))
        .expect("controllers/index.json");
    Index::from_json(&text).expect("the shipped index validates")
}

#[test]
fn every_shipped_map_validates() {
    let index = load_index();
    assert!(
        index.maps.len() >= 100,
        "the first lot is dozens of devices, got {}",
        index.maps.len()
    );
    let mut bound = 0usize;
    for entry in &index.maps {
        let text = std::fs::read_to_string(controllers_dir().join(&entry.file))
            .unwrap_or_else(|e| panic!("{}: {e}", entry.file));
        let map = ControllerMap::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", entry.id));
        assert_eq!(map.id, entry.id);
        assert_eq!(map.controls.len(), entry.controls);
        bound += map.controls.iter().filter(|c| c.target.is_some()).count();
    }
    assert!(bound >= 1000, "bound controls across the library: {bound}");
}

#[test]
fn recognition_picks_the_plugged_device() {
    let index = load_index();
    for (port, id) in [
        ("Behringer BCD3000", "behringer-bcd3000-reborn"),
        ("BCD2000 MIDI 1", "behringer-bcd2000-reborn"),
        ("Akai MPD24", "akai-mpd24"),
        // The suffixed port name is the common case: the full
        // Reborn BCD patch wins by default, never the community
        // "advanced" variant or the 55-control manual map.
        ("BCD3000 MIDI 1", "behringer-bcd3000-reborn"),
        ("Behringer BCD3000 MIDI 1", "behringer-bcd3000-reborn"),
        ("BCD 3000", "behringer-bcd3000-reborn"),
        ("Behringer BCD3000 Advanced", "behringer-bcd3000-advanced"),
        // The Traktor v3 variant keeps its own name; the default
        // port name above resolves to the Reborn patch.
        (
            "Behringer BCD3000 Traktor v3",
            "behringer-bcd3000-traktor-v3",
        ),
        ("Behringer BCD3000 Reborn", "behringer-bcd3000-reborn"),
        // Former exact-pattern ties resolve to the base device;
        // the variant keeps its own name.
        ("Vestax Typhoon", "vestax-typhoon"),
        ("Vestax Typhoon Enhanced", "vestax-typhoon-enhanced"),
        (
            "American Audio Radius 2000 MIDI 1",
            "american-audio-radius-2000-ch1",
        ),
        (
            "American Audio Radius 2000 CH2",
            "american-audio-radius-2000-ch2",
        ),
        ("Hercules DJ Console RMX MIDI", "hercules-dj-console-rmx"),
        (
            "Hercules DJ Console RMX Advanced",
            "hercules-dj-console-rmx-advanced",
        ),
        ("Numark Mixtrack", "numark-mixtrack"),
        ("Behringer CMD Micro", "behringer-cmd-micro"),
        ("Gemini CDMP-7000 L", "gemini-cdmp-7000-l"),
        ("Gemini CDMP-7000 R", "gemini-cdmp-7000-r"),
        ("Reloop Beatpad", "reloop-beatpad"),
        ("Reloop Jockey 3 ME", "reloop-jockey-3-me"),
        ("Pioneer DDJ-SB", "pioneer-ddj-sb"),
        ("Pioneer DDJ-SB2", "pioneer-ddj-sb2"),
    ] {
        assert_eq!(
            identify(&index, port).map(|e| e.id.as_str()),
            Some(id),
            "port {port}"
        );
    }
    // Unknown hardware is the generic path, not an error — also
    // when the brand is known: brand/family-only patterns are
    // pruned, so these download no specific map.
    for port in [
        "Totally Unknown Synth 9000",
        "Pioneer DJ DDJ-1000",
        "DJ Controller X",
        "Mixtrack",
        "CMD",
    ] {
        assert!(identify(&index, port).is_none(), "port {port}");
    }
}

#[test]
fn the_bcd3000_map_drives_the_right_targets() {
    let text =
        std::fs::read_to_string(controllers_dir().join("maps/behringer-bcd3000.json")).unwrap();
    let mut rt = MapRuntime::new(ControllerMap::from_json(&text).unwrap());
    // PLAY A (note 18, any channel: the BCD channel is configurable).
    let actions = rt.feed(MidiMessage::NoteOn {
        channel: 7,
        number: 18,
        velocity: 127,
    });
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].target.function, "transport.play_toggle");
    assert_eq!(actions[0].kind, ActionKind::Press(127));
    // PITCH A (CC 11) is the master tempo, through soft takeover:
    // the first move defines the value, a panel change re-arms it.
    let cc = |value| MidiMessage::ControlChange {
        channel: 1,
        number: 11,
        value,
    };
    assert_eq!(rt.feed(cc(64))[0].target.function, "tempo.master");
    rt.set_software_value("pitch_a", 20);
    assert!(rt.feed(cc(64)).is_empty(), "no jump after a panel edit");
    assert_eq!(rt.feed(cc(21)).len(), 1, "crossing re-engages");
    // The crossfader (CC 1) is known but unbound: no DJ mode.
    assert!(
        rt.feed(MidiMessage::ControlChange {
            channel: 1,
            number: 1,
            value: 64,
        })
        .is_empty()
    );
    // LED feedback for PLAY A.
    assert_eq!(rt.led_message("play_a", true), Some(vec![0xB0, 18, 127]));
}

#[test]
fn the_bcd3000_reborn_map_is_the_ideal_layout() {
    // Elton 11/12 22:59: side = instance, EQ row = focused
    // instrument, SYNC/CUE cycle the instrument, hotcues select
    // patterns, KEY holds page 2, crossfader free for Learn.
    let text =
        std::fs::read_to_string(controllers_dir().join("maps/behringer-bcd3000-reborn.json"))
            .unwrap();
    let mut rt = MapRuntime::new(ControllerMap::from_json(&text).unwrap());
    let note = |number| MidiMessage::NoteOn {
        channel: 1,
        number,
        velocity: 127,
    };
    let cc = |number, value| MidiMessage::ControlChange {
        channel: 1,
        number,
        value,
    };
    // SYNC A / CUE B cycle each side's focused instrument, with
    // their LEDs declared for the app to light.
    let a = rt.feed(note(16));
    assert_eq!(a[0].target.function, "instrument.focus_next");
    assert_eq!(format!("{:?}", a[0].target.instance), "A");
    let a = rt.feed(note(27));
    assert_eq!(a[0].target.function, "instrument.focus_prev");
    assert_eq!(format!("{:?}", a[0].target.instance), "B");
    assert_eq!(rt.led_message("sync_a", true), Some(vec![0xB0, 20, 127]));
    assert_eq!(rt.led_message("cue_b", true), Some(vec![0xB0, 9, 127]));
    // EQ row A: HIGH cutoff, MID resonance, LOW decay of the
    // focused instrument; GAIN is the instance volume.
    for (number, param) in [(5, "cutoff"), (4, "resonance"), (3, "decay")] {
        let a = rt.feed(cc(number, 64));
        assert_eq!(a.len(), 1, "cc {number}");
        assert_eq!(a[0].target.function, "instrument.param");
        assert_eq!(a[0].target.param.as_deref(), Some(param));
    }
    assert_eq!(rt.feed(cc(6, 64))[0].target.function, "instance.volume");
    // Play, tempo and nudge per instance; hotcue selects pattern.
    assert_eq!(
        rt.feed(note(26))[0].target.function,
        "transport.play_toggle"
    );
    assert_eq!(rt.feed(cc(12, 64))[0].target.function, "tempo.master");
    assert_eq!(rt.feed(note(3))[0].target.function, "tempo.nudge");
    let a = rt.feed(note(13));
    assert_eq!(a[0].target.function, "pattern.select");
    assert_eq!(a[0].target.index, Some(1));
    // Crossfader is no DJ control here: focused 303 env mod.
    let a = rt.feed(cc(1, 64));
    assert_eq!(a[0].target.param.as_deref(), Some("env_mod"));
    // KEY holds page 2: EQ row becomes 707, pitch shuffle,
    // hotcues patterns 4-6, FX knobs complete the focused 303
    // row — and the primary page stays silent meanwhile.
    assert!(rt.feed(note(28)).is_empty(), "page key consumed");
    assert!(rt.modifier_active("page2"));
    let a = rt.feed(cc(5, 65));
    assert_eq!(a.len(), 1, "no double binding across pages");
    assert_eq!(format!("{:?}", a[0].target.instrument), "Some(Tr707)");
    assert_eq!(rt.feed(cc(11, 65))[0].target.function, "shuffle");
    assert_eq!(rt.feed(note(12))[0].target.index, Some(3));
    assert_eq!(rt.feed(cc(13, 65))[0].target.param.as_deref(), Some("tune"));
    assert_eq!(rt.feed(note(17))[0].target.function, "live_transpose_latch");
    rt.feed(MidiMessage::NoteOff {
        channel: 1,
        number: 28,
    });
    assert!(!rt.modifier_active("page2"));
    assert_eq!(rt.feed(note(12))[0].target.index, Some(0));
}

#[test]
fn every_bound_target_resolves_in_the_registry() {
    // The canonical registry covers the shipped library: a bound
    // control that does not resolve would be dead in every app.
    let index = load_index();
    let mut unresolved = Vec::new();
    let mut bound = 0usize;
    for entry in &index.maps {
        let text = std::fs::read_to_string(controllers_dir().join(&entry.file)).unwrap();
        let map = ControllerMap::from_json(&text).unwrap();
        for c in &map.controls {
            if let Some(t) = &c.target {
                bound += 1;
                if !orb_controllers::targets::resolves(t) {
                    unresolved.push(format!("{}/{}: {t:?}", map.id, c.id));
                }
            }
        }
    }
    assert!(bound >= 1000, "bound controls: {bound}");
    assert!(
        unresolved.is_empty(),
        "{} bound targets do not resolve:\n{}",
        unresolved.len(),
        unresolved[..unresolved.len().min(20)].join("\n")
    );
}
