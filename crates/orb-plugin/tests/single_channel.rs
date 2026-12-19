//! The single-machine plugin hears channel 1 as its instance's section channel (suite plan
//! §2): a note on channel 1 plays the machine, a note on another section channel is dropped.
//! A fresh single has the omni keyboard on (any channel plays it); this test turns it off to
//! check the channel discipline underneath.

mod common;

use common::{activate, peak, song_bytes};
use nice_plug::prelude::Params;
use orb_player::midi::Message;
use orb_plugin::core::{Core, HostEvent, HostTransport};
use orb_plugin::instance::{Doc, Mode, OrbParams};
use orb_plugin::single::{Kind, Single, focus_row_or_default};

fn on(frame: u32, channel: u8, note: u8, velocity: u8) -> HostEvent {
    HostEvent {
        frame,
        message: Message::NoteOn {
            channel,
            note,
            velocity,
        },
    }
}

/// One call of `n` frames with `events`; the output interleaved.
fn call(p: &OrbParams, core: &mut Core, n: usize, t: &HostTransport, ev: &[HostEvent]) -> Vec<f32> {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    core.process_with(&mut l, &mut r, &p.values(), t, ev);
    l.into_iter().zip(r).flat_map(|(a, b)| [a, b]).collect()
}

#[test]
fn channel_1_plays_the_single_808_and_the_other_section_channels_are_dropped() {
    let p = OrbParams::new_single(Kind::Tr808);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(0))
        .unwrap();
    p.set_mode(Mode::Note);
    let mut live = p.live_settings();
    live.omni_focus = false;
    p.set_live_settings(live);
    let mut core = activate(&p, 44_100);
    let t = HostTransport::default();
    assert_eq!(peak(&call(&p, &mut core, 8192, &t, &[])), 0.0);
    // channel 1 (index 0) as the 808's channel: the bass drum sounds
    let out = call(&p, &mut core, 8192, &t, &[on(0, 0, 36, 100)]);
    assert!(peak(&out) > 0.01, "channel 1 plays the 808's bass drum");
    // the first note's tail must die out before the dropped channel's call, else its
    // decay reads as the dropped note sounding
    let mut silent = false;
    for _ in 0..64 {
        if peak(&call(&p, &mut core, 8192, &t, &[])) == 0.0 {
            silent = true;
            break;
        }
    }
    assert!(silent, "the bass drum's tail never died out");
    // channel 2 (index 1, the second 303's) is another machine's: silence
    let out = call(&p, &mut core, 8192, &t, &[on(0, 1, 36, 100)]);
    assert_eq!(peak(&out), 0.0, "channel 2 is dropped");
}

/// File > New keeps the picked instance: the single stays on its own row,
/// not the full rack, and its template is filtered to that machine.
#[test]
fn new_song_keeps_the_single_focused_on_its_own_row() {
    let p = OrbParams::new_single(Kind::Tb303);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(0))
        .unwrap();
    assert_eq!(p.instance(), Some(Single::Fixed(0)));
    assert_eq!(focus_row_or_default(Kind::Tb303, p.instance()), Some(0));
    p.new_song().unwrap();
    assert_eq!(p.instance(), Some(Single::Fixed(0)));
    assert_eq!(focus_row_or_default(Kind::Tb303, p.instance()), Some(0));
}

/// The picked 303-2 is saved in the state and restored as 303-2 (not the
/// first row); File > New keeps it and filters the template to row 1; an old
/// state without the key loads with no pick, exactly as before.
#[test]
fn the_picked_303_2_survives_the_state_and_new_song() {
    let p = OrbParams::new_single(Kind::Tb303);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(1))
        .unwrap();
    let saved = p.serialize_fields();
    let q = OrbParams::new_single(Kind::Tb303);
    q.deserialize_fields(&saved);
    assert_eq!(q.instance(), Some(Single::Fixed(1)), "303-2 restored");
    assert_eq!(focus_row_or_default(Kind::Tb303, q.instance()), Some(1));
    // File > New: still 303-2, template only on row 1
    q.new_song().unwrap();
    assert_eq!(q.instance(), Some(Single::Fixed(1)));
    let patterns = q.patterns();
    assert!(patterns[1].iter().any(|b| *b != 0), "303-2 template kept");
    for r in [0, 2, 3] {
        assert!(
            patterns[r].iter().all(|b| *b == 0),
            "row {r} template emptied"
        );
    }
    // an old state (no single_instance key) loads with no pick
    let doc = Doc::default();
    let json = doc.to_json().replace(",\"single_instance\":null", "");
    assert!(!json.contains("single_instance"));
    assert_eq!(Doc::from_json(&json).unwrap().single_instance, None);
    // and the new key round-trips
    let doc = Doc {
        single_instance: Some(Single::Fixed(1)),
        ..Default::default()
    };
    assert_eq!(
        Doc::from_json(&doc.to_json()).unwrap().single_instance,
        Some(Single::Fixed(1))
    );
}

/// A new song in the 808 single: the template sounds only the 808 row.
#[test]
fn new_song_template_is_filtered_to_the_808() {
    let p = OrbParams::new_single(Kind::Tr808);
    p.new_song().unwrap();
    assert_eq!(p.instance(), Some(Single::Fixed(0)));
    let patterns = p.patterns();
    assert!(patterns[2].iter().any(|b| *b != 0), "808 template kept");
    for r in [0, 1, 3] {
        assert!(
            patterns[r].iter().all(|b| *b == 0),
            "row {r} template emptied"
        );
    }
}

/// A fresh single (just inserted, no song loaded, no File > New): its
/// template is already only its own machine, so the panel's Play sounds
/// that machine alone — the same audio as after File > New (Elton
/// 2026-12-18: opening the 303 and pressing play played every machine
/// until a song was loaded).
#[test]
fn a_fresh_single_plays_only_its_own_machine() {
    for (kind, row) in [(Kind::Tb303, 0), (Kind::Tr808, 2), (Kind::Tr909, 3)] {
        let p = OrbParams::new_single(kind);
        let patterns = p.patterns();
        assert!(
            patterns[row].iter().any(|b| *b != 0),
            "{kind:?}: its template row is kept"
        );
        for (r, pattern) in patterns.iter().enumerate() {
            if r != row {
                assert!(
                    pattern.iter().all(|b| *b == 0),
                    "{kind:?}: row {r} template emptied at birth"
                );
            }
        }
        // the panel's Play, fresh vs after File > New: identical audio
        let render = |p: &OrbParams| {
            let mut core = activate(p, 44_100);
            let t = HostTransport::default();
            call(p, &mut core, 4096, &t, &[]);
            p.set_preview(true);
            call(p, &mut core, 88_200, &t, &[])
        };
        let fresh = render(&p);
        assert!(peak(&fresh) > 0.01, "{kind:?}: the fresh single sounds");
        let q = OrbParams::new_single(kind);
        q.new_song().unwrap();
        assert_eq!(fresh, render(&q), "{kind:?}: fresh play = New play");
    }
}
