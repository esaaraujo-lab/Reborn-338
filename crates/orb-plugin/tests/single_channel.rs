//! The single-machine plugin hears channel 1 as its instance's section channel (suite plan
//! §2): a note on channel 1 plays the machine, a note on another section channel is dropped.
//! A fresh single has the omni keyboard on (any channel plays it); this test turns it off to
//! check the channel discipline underneath.

mod common;

use common::{activate, peak, song_bytes};
use orb_player::midi::Message;
use orb_plugin::core::{Core, HostEvent, HostTransport};
use orb_plugin::instance::{Mode, OrbParams};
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

/// File > New clears the picked instance: the single must stay on its own row
/// (the kind's first fixed instance), not fall back to the full rack.
#[test]
fn new_song_keeps_the_single_focused_on_its_own_row() {
    let p = OrbParams::new_single(Kind::Tb303);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(0))
        .unwrap();
    assert_eq!(p.instance(), Some(Single::Fixed(0)));
    assert_eq!(focus_row_or_default(Kind::Tb303, p.instance()), Some(0));
    p.new_song().unwrap();
    assert_eq!(p.instance(), None);
    assert_eq!(focus_row_or_default(Kind::Tb303, p.instance()), Some(0));
}
