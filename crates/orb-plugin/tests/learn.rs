//! Tocar ao vivo (P2): MIDI Learn captures a CC and drives its knob
//! with a soft takeover and smoothing, the map persists in the state,
//! the mode is a host parameter, Program Change selects patterns, and
//! the Studio parameters (sampler/707, dedicated FX, bitcrusher,
//! reverb) answer automation. A state saved before all of this loads
//! exactly as saved.

mod common;

use common::{activate, peak, set, with_song};
use orb_player::midi::Message;
use orb_plugin::core::{Core, HostEvent, HostTransport};
use orb_plugin::instance::{Doc, Mode, OrbParams};
use orb_plugin::params::{self, SPECS, Target};

fn ev(message: Message) -> HostEvent {
    HostEvent { frame: 0, message }
}

fn cc(channel: u8, controller: u8, value: u8) -> HostEvent {
    ev(Message::ControlChange {
        channel,
        controller,
        value,
    })
}

fn call(p: &OrbParams, core: &mut Core, n: usize, ev: &[HostEvent]) -> Vec<f32> {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    core.process_with(&mut l, &mut r, &p.values(), &HostTransport::default(), ev);
    l.into_iter().zip(r).flat_map(|(a, b)| [a, b]).collect()
}

fn param_index(id: &str) -> usize {
    SPECS
        .iter()
        .position(|s| params::id(s.target) == id)
        .unwrap_or_else(|| panic!("no parameter {id}"))
}

/// 303-1's cutoff byte in the snapshot.
fn cutoff(core: &Core) -> u8 {
    core.audio().last_snapshot().live[1].as_slice()[3]
}

#[test]
fn learn_captures_a_cc_and_the_knob_picks_up_without_jumping() {
    let p = OrbParams::new();
    p.set_mode(Mode::Note);
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    let before = cutoff(&core);
    // arm the cutoff (d1c3), move CC 20 on channel 16: captured, and
    // the capturing move itself does not drive the knob
    p.learn_arm(param_index("d1c3"));
    call(&p, &mut core, 512, &[cc(15, 20, 0)]);
    assert_eq!(p.learn_bound(param_index("d1c3")), Some((15, 20)));
    assert_eq!(p.learn_armed(), None);
    assert_eq!(cutoff(&core), before);
    // the fader is far below the knob: rising toward it does not move
    // the knob until it crosses the knob's value (soft takeover)
    let knob = i32::from(before);
    for v in [10u8, 20, 30] {
        if i32::from(v) < knob - 1 {
            call(&p, &mut core, 512, &[cc(15, 20, v)]);
            assert_eq!(cutoff(&core), before, "no jump at CC {v}");
        }
    }
    // cross it, then drive to the top: the knob follows, smoothed
    call(&p, &mut core, 512, &[cc(15, 20, before)]);
    call(&p, &mut core, 128, &[cc(15, 20, 127)]);
    let first = cutoff(&core);
    assert!(
        first > before && first < 127,
        "smoothing: one block moves partway ({before} -> {first})"
    );
    call(&p, &mut core, 8192, &[]);
    assert_eq!(cutoff(&core), 127, "and settles at the CC's value");
    // the same CC on another channel is not the binding
    call(&p, &mut core, 512, &[cc(14, 20, 0)]);
    call(&p, &mut core, 512, &[]);
    assert_eq!(cutoff(&core), 127);
    // removing the binding frees the CC
    p.learn_clear(param_index("d1c3"));
    assert_eq!(p.learn_bound(param_index("d1c3")), None);
    call(&p, &mut core, 512, &[cc(15, 20, 0)]);
    call(&p, &mut core, 512, &[]);
    assert_eq!(cutoff(&core), 127);
}

#[test]
fn the_learn_map_persists_in_the_state() {
    let p = OrbParams::new();
    p.learn_arm(param_index("d1c3"));
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 512, &[cc(15, 20, 64)]);
    p.learn_persist();
    let doc = p.main().doc.clone();
    assert_eq!(doc.learn.len(), 1);
    let restored = Doc::from_json(&doc.to_json()).unwrap();
    assert_eq!(restored.learn, doc.learn);
    assert_eq!(restored.learn[0].param, "d1c3");
    assert_eq!((restored.learn[0].channel, restored.learn[0].cc), (15, 20));
}

#[test]
fn an_old_state_loads_with_no_bindings_and_its_mode_governing() {
    // a state as the released build saved it: no learn key, mode note
    let doc = Doc {
        mode: Mode::Note,
        ..Default::default()
    };
    let json = doc.to_json().replace(",\"learn\":[]", "");
    let restored = Doc::from_json(&json).unwrap();
    assert!(restored.learn.is_empty());
    assert_eq!(restored.mode, Mode::Note);
    // and the mode parameter at its Song default does not override a
    // saved Note mode until automation moves it
    let p = OrbParams::new();
    p.set_mode(Mode::Note);
    assert_eq!(p.param("mode").unwrap().value(), 0);
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    assert_eq!(p.shared().mode(), Mode::Note);
    let out = call(
        &p,
        &mut core,
        8192,
        &[ev(Message::NoteOn {
            channel: 0,
            note: 36,
            velocity: 100,
        })],
    );
    assert!(peak(&out) > 0.05, "the saved Note mode still plays");
}

#[test]
fn the_mode_parameter_changes_the_mode_under_automation() {
    let p = OrbParams::new();
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    assert_eq!(p.shared().mode(), Mode::Song);
    // automation moves the parameter to Note: notes play the 303
    set(&p, "mode", 3);
    call(&p, &mut core, 512, &[]);
    assert_eq!(p.shared().mode(), Mode::Note);
    let out = call(
        &p,
        &mut core,
        8192,
        &[ev(Message::NoteOn {
            channel: 0,
            note: 36,
            velocity: 100,
        })],
    );
    assert!(peak(&out) > 0.05);
    // and back to Song
    set(&p, "mode", 0);
    call(&p, &mut core, 512, &[]);
    assert_eq!(p.shared().mode(), Mode::Song);
}

#[test]
fn program_change_selects_patterns() {
    let p = OrbParams::new();
    p.set_mode(Mode::Latch);
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    let pc = |channel: u8, program: u8| ev(Message::ProgramChange { channel, program });
    call(&p, &mut core, 512, &[pc(0, 17), pc(3, 9), pc(4, 5)]);
    let snap = core.audio().last_snapshot();
    assert_eq!(snap.live[1].as_slice()[1], 17, "303-1 pattern");
    assert_eq!(snap.live[4].as_slice()[1], 9, "909 pattern");
    let studio = core.audio().newest().frame.studio.as_ref().unwrap();
    assert_eq!(studio.settings.sampler_pattern, 5, "707 pattern");
    // a program past the patterns does nothing
    call(&p, &mut core, 512, &[pc(0, 40)]);
    assert_eq!(core.audio().last_snapshot().live[1].as_slice()[1], 17);
}

#[test]
fn the_studio_parameters_answer_automation() {
    // the bitcrusher at full mix and 2 bits changes the song's sound;
    // with its defaults the render is the song's own
    let render = |crush: bool| {
        let p = with_song("full_mix");
        p.set_mode(Mode::Song);
        if crush {
            set(&p, "bc0", 1);
            set(&p, "bc3", 2);
            set(&p, "bc4", 127);
        }
        let mut core = activate(&p, 44_100);
        let (mut l, mut r) = (vec![0f32; 44_100], vec![0f32; 44_100]);
        core.process_with(&mut l, &mut r, &p.values(), &common::PLAYING, &[]);
        l
    };
    let plain = render(false);
    let crushed = render(true);
    assert!(peak(&plain) > 0.01);
    assert_ne!(plain, crushed, "the bitcrusher parameters reach the audio");
    // a dedicated rack appears only when a value leaves its default
    let p = OrbParams::new();
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    let studio = core.audio().newest().frame.studio.as_ref().unwrap();
    assert!(studio.settings.dedicated.is_empty());
    set(&p, "fx2k0", 1);
    set(&p, "fx2k3", 100);
    call(&p, &mut core, 512, &[]);
    let studio = core.audio().newest().frame.studio.as_ref().unwrap();
    assert_eq!(studio.settings.dedicated.len(), 1);
    assert!(studio.settings.dedicated[0].settings.pcf.enabled);
    // the sampler's knobs and bus are parameters too
    set(&p, "707k3", 40);
    set(&p, "707b1", 0);
    call(&p, &mut core, 512, &[]);
    let studio = core.audio().newest().frame.studio.as_ref().unwrap();
    assert_eq!(studio.settings.sampler_params[3], 40);
    assert_eq!(studio.settings.sampler_bus.gain, 0.0);
    // and the reverb's return
    set(&p, "rv1", 127);
    call(&p, &mut core, 512, &[]);
    let studio = core.audio().newest().frame.studio.as_ref().unwrap();
    assert_eq!(studio.settings.return_gain, 1.0);
}

#[test]
fn every_studio_parameter_has_a_name_and_a_group() {
    for s in &SPECS {
        assert!(!params::name(s.target).is_empty(), "{:?}", s.target);
        assert!(!params::group(s.target).is_empty(), "{:?}", s.target);
    }
    let name = |id: &str| params::name(SPECS[param_index(id)].target);
    assert_eq!(name("mode"), "Mode");
    assert_eq!(name("707p"), "707 Pattern");
    assert_eq!(name("fx3k1"), "909 FX PCF Frequency");
    assert_eq!(name("bc2"), "Bitcrusher Rate");
    assert_eq!(name("rv1"), "Reverb Return");
    assert!(matches!(
        SPECS[param_index("707k3")].target,
        Target::Studio(_)
    ));
}
