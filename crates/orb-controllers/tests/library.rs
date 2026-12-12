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
        ("Behringer BCD3000", "behringer-bcd3000"),
        ("BCD2000 MIDI 1", "behringer-bcd2000"),
        ("Akai MPD24", "akai-mpd24"),
        // The suffixed port name is the common case: the
        // manual-verified BCD map wins, never the community
        // "advanced" variant that claimed the default port name.
        ("BCD3000 MIDI 1", "behringer-bcd3000"),
        ("Behringer BCD3000 MIDI 1", "behringer-bcd3000"),
        ("BCD 3000", "behringer-bcd3000"),
        ("Behringer BCD3000 Advanced", "behringer-bcd3000-advanced"),
        // The Traktor v3 variant keeps its own name; the default
        // port name above still resolves to the manual map.
        (
            "Behringer BCD3000 Traktor v3",
            "behringer-bcd3000-traktor-v3",
        ),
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
