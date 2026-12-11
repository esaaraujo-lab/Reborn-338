//! Tocar ao vivo (P0+P1): a fresh single plays notes on any channel, the
//! section channels take the General MIDI CC aliases, a held note
//! transposes a 303's pattern in Song Mode, the wheels and the pedal act,
//! and the omni keyboard reaches the focused section of the rack.

mod common;

use common::{activate, peak, with_song};
use orb_player::midi::Message;
use orb_plugin::core::{Core, HostEvent, HostTransport};
use orb_plugin::instance::{Mode, OrbParams};
use orb_plugin::single::Kind;

fn ev(frame: u32, message: Message) -> HostEvent {
    HostEvent { frame, message }
}

fn on(channel: u8, note: u8, velocity: u8) -> HostEvent {
    ev(
        0,
        Message::NoteOn {
            channel,
            note,
            velocity,
        },
    )
}

fn off(channel: u8, note: u8) -> HostEvent {
    ev(
        0,
        Message::NoteOff {
            channel,
            note,
            velocity: 64,
        },
    )
}

fn cc(channel: u8, controller: u8, value: u8) -> HostEvent {
    ev(
        0,
        Message::ControlChange {
            channel,
            controller,
            value,
        },
    )
}

/// One call of `n` frames with `events`; the output interleaved.
fn call(p: &OrbParams, core: &mut Core, n: usize, t: &HostTransport, ev: &[HostEvent]) -> Vec<f32> {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    core.process_with(&mut l, &mut r, &p.values(), t, ev);
    l.into_iter().zip(r).flat_map(|(a, b)| [a, b]).collect()
}

fn note_instance() -> (OrbParams, Core) {
    let p = OrbParams::new();
    p.set_mode(Mode::Note);
    let core = activate(&p, 44_100);
    (p, core)
}

#[test]
fn a_fresh_single_plays_notes_on_any_channel() {
    let p = OrbParams::new_single(Kind::Tb303);
    assert_eq!(p.mode(), Mode::Note, "a fresh single is an instrument");
    assert!(p.live_settings().omni_focus);
    let mut core = activate(&p, 44_100);
    let t = HostTransport::default();
    call(&p, &mut core, 4096, &t, &[]);
    // channel 8 (index 7): no section channel discipline in the way
    let out = call(&p, &mut core, 8192, &t, &[on(7, 36, 100)]);
    assert!(peak(&out) > 0.05, "{}", peak(&out));
    call(&p, &mut core, 512, &t, &[off(7, 36)]);
    // a note above 83 folds down instead of staying mute
    call(&p, &mut core, 20_000, &t, &[]);
    let out = call(&p, &mut core, 8192, &t, &[on(0, 96, 100)]);
    assert!(peak(&out) > 0.05, "96 folds to 84/72 and sounds");
}

#[test]
fn section_channels_take_the_gm_aliases_and_remote_off_stops_them() {
    let (p, mut core) = note_instance();
    let t = HostTransport::default();
    call(&p, &mut core, 4096, &t, &[]);
    let live = |core: &Core, at: usize| core.audio().last_snapshot().live[1].as_slice()[at];
    // CC 74/71/75 on 303-1's channel: cutoff, resonance, decay
    call(
        &p,
        &mut core,
        512,
        &t,
        &[cc(0, 74, 90), cc(0, 71, 91), cc(0, 75, 92)],
    );
    assert_eq!(
        (live(&core, 3), live(&core, 4), live(&core, 6)),
        (90, 91, 92)
    );
    // CC 7/10: the section's mixer level and pan, not the master's
    let master = core.audio().last_snapshot().mixer.master;
    call(&p, &mut core, 512, &t, &[cc(0, 7, 55), cc(0, 10, 20)]);
    let mixer = core.audio().last_snapshot().mixer;
    assert_eq!((mixer.channels[0].level, mixer.channels[0].pan), (55, 20));
    assert_eq!(mixer.master, master);
    // the other 303's channel moves the other 303
    call(&p, &mut core, 512, &t, &[cc(1, 74, 33)]);
    assert_eq!(core.audio().last_snapshot().live[2].as_slice()[3], 33);
    assert_eq!(live(&core, 3), 90);
    // Remote MIDI Control off: the section CCs stop too
    p.set_remote_enabled(false);
    call(&p, &mut core, 512, &t, &[cc(0, 74, 10)]);
    assert_eq!(live(&core, 3), 90, "off: no knob moves");
}

#[test]
fn a_held_note_transposes_the_pattern_in_song_mode() {
    let render = |events: &[HostEvent]| {
        let p = with_song("full_mix");
        p.set_mode(Mode::Song);
        let mut core = activate(&p, 44_100);
        let t = HostTransport {
            playing: true,
            tempo: Some(120.0),
            pos_beats: Some(0.0),
        };
        call(&p, &mut core, 4096, &t, &[]);
        let out = call(&p, &mut core, 44_100, &t, events);
        (out, p.keyboard_hint().1)
    };
    let (plain, hint) = render(&[]);
    assert!(peak(&plain) > 0.05);
    assert_eq!(hint, 0);
    // note 48 held on 303-1's channel: +12 semitones on its pattern
    let (transposed, hint) = render(&[on(0, 48, 100)]);
    assert!(peak(&transposed) > 0.05);
    assert_ne!(transposed, plain, "the pattern sounds transposed");
    assert_eq!(hint, 1, "the status line explains Song Mode");
    // note 36 is the written pitch: no transposition
    let (root, _) = render(&[on(0, 36, 100)]);
    assert_eq!(root, plain, "the root note changes nothing");
    // a drum note in Song Mode earns the other hint and changes nothing
    let (drums, hint) = render(&[on(2, 36, 100)]);
    assert_eq!(drums, plain);
    assert_eq!(hint, 2);
}

#[test]
fn the_wheels_and_the_pedal_act_on_the_303() {
    let t = HostTransport::default();
    let render = |events: &[HostEvent]| {
        let (p, mut core) = note_instance();
        call(&p, &mut core, 4096, &t, &[]);
        call(&p, &mut core, 8192, &t, &[on(0, 36, 100)]);
        call(&p, &mut core, 8192, &t, events)
    };
    let plain = render(&[]);
    assert!(peak(&plain) > 0.05);
    // pitch bend all the way up (±2 by default)
    let bent = render(&[ev(
        0,
        Message::PitchBend {
            channel: 0,
            value: 16383,
        },
    )]);
    assert_ne!(bent, plain, "the bend moves the pitch");
    // the mod wheel opens the cutoff (its default target)
    let wheeled = render(&[cc(0, 1, 127)]);
    assert_ne!(wheeled, plain, "the mod wheel opens the cutoff");
    // aftertouch likewise
    let touched = render(&[ev(
        0,
        Message::ChannelPressure {
            channel: 0,
            pressure: 127,
        },
    )]);
    assert_ne!(touched, plain, "aftertouch opens the cutoff");
    // the wheels on the remote channel reach the focused 303 too
    let remote = render(&[cc(15, 1, 127)]);
    assert_eq!(remote, wheeled, "the remote channel's wheel is the same");
}

#[test]
fn the_sustain_pedal_holds_the_gate() {
    let (p, mut core) = note_instance();
    let t = HostTransport::default();
    call(&p, &mut core, 4096, &t, &[]);
    call(&p, &mut core, 8192, &t, &[on(0, 36, 100), cc(0, 64, 127)]);
    // the key is released with the pedal down: the note keeps sounding
    let held = call(&p, &mut core, 8192, &t, &[off(0, 36)]);
    assert!(peak(&held) > 0.01, "{}", peak(&held));
    // the pedal lifts: the gate closes
    call(&p, &mut core, 512, &t, &[cc(0, 64, 0)]);
    call(&p, &mut core, 20_000, &t, &[]);
    assert!(peak(&call(&p, &mut core, 1024, &t, &[])) < 0.002);
}

#[test]
fn continuous_velocity_is_an_option_and_binary_stays_the_default() {
    let t = HostTransport::default();
    let render = |continuous: bool, velocity: u8| {
        let (p, mut core) = note_instance();
        if continuous {
            let mut live = p.live_settings();
            live.continuous_velocity = true;
            p.set_live_settings(live);
        }
        call(&p, &mut core, 4096, &t, &[]);
        call(&p, &mut core, 8192, &t, &[on(0, 36, velocity)])
    };
    // binary: 30 and 99 are the same unaccented note
    assert_eq!(render(false, 30), render(false, 99));
    // continuous: the soft note is softer than the hard one
    let soft = render(true, 30);
    let hard = render(true, 127);
    assert!(
        peak(&soft) < peak(&hard),
        "{} vs {}",
        peak(&soft),
        peak(&hard)
    );
}

#[test]
fn the_omni_keyboard_reaches_the_focused_section() {
    let (p, mut core) = note_instance();
    let mut live = p.live_settings();
    live.omni_focus = true;
    p.set_live_settings(live);
    let t = HostTransport::default();
    call(&p, &mut core, 4096, &t, &[]);
    // the 808 focused: a note on channel 10 hits its bass drum
    p.set_focused_section(2);
    let out = call(&p, &mut core, 8192, &t, &[on(9, 36, 100)]);
    assert!(peak(&out) > 0.01, "the focused 808 sounds");
    assert_ne!(
        core.audio().last_snapshot().sounding[2].mask & 1 << orb_engine::tr808::sound::BD,
        0
    );
    // 303-2 focused: the same channel plays it, and its CC 74 is its cutoff
    p.set_focused_section(1);
    call(&p, &mut core, 512, &t, &[cc(9, 74, 44)]);
    assert_eq!(core.audio().last_snapshot().live[2].as_slice()[3], 44);
    let out = call(&p, &mut core, 8192, &t, &[on(9, 36, 100)]);
    assert!(peak(&out) > 0.05, "the focused 303-2 sounds");
    call(&p, &mut core, 512, &t, &[off(9, 36)]);
}
