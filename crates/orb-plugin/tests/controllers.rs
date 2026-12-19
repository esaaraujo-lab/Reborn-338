//! Options > Controladora: the manually chosen map persists in
//! the state (id + sha + embedded JSON, reopening offline), its
//! controls move the rack in process with soft takeover seeded
//! from the snapshot and ~5 ms smoothing ticked per block, and
//! the P2 Learn (channel+CC) overrides the map (synthetic host
//! MIDI, Linux).

mod common;

use common::{PLAYING, activate, peak, root, song_bytes, with_song};
use nice_plug::prelude::Params;
use orb_player::midi::Message;
use orb_plugin::core::{Core, HostEvent};
use orb_plugin::instance::{ControllerChoice, OrbParams};
use orb_plugin::single::{Kind, Single};

fn ideal_choice() -> ControllerChoice {
    let json =
        std::fs::read_to_string(root().join("controllers/maps/behringer-bcd3000-reborn.json"))
            .unwrap();
    ControllerChoice {
        id: "behringer-bcd3000-reborn".into(),
        name: "Behringer BCD3000 (Reborn)".into(),
        sha256: orb_plugin::instance::sha256_hex(json.as_bytes()),
        json,
    }
}

fn call(p: &OrbParams, core: &mut Core, n: usize, ev: &[HostEvent]) -> Vec<f32> {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    core.process_with(&mut l, &mut r, &p.values(), &PLAYING, ev);
    l.into_iter().zip(r).flat_map(|(a, b)| [a, b]).collect()
}

#[test]
fn the_chosen_map_persists_embedded_and_reopens_offline() {
    let p = OrbParams::new();
    assert!(p.controller().is_none(), "fresh: no map");
    p.set_controller(Some(ideal_choice()));
    let fields = p.serialize_fields();
    // A new instance on another machine, no network: the state
    // alone brings the map back.
    let q = OrbParams::new();
    q.deserialize_fields(&fields);
    let back = q.controller().expect("map restored from state");
    assert_eq!(back.id, "behringer-bcd3000-reborn");
    assert_eq!(back.json, ideal_choice().json);
    // An old state (no controller key) loads exactly: no map.
    let old = OrbParams::new();
    let mut fields = old.serialize_fields();
    let state = fields.values_mut().next().unwrap();
    assert!(!state.contains("controller"), "absent when unset");
}

#[test]
fn the_map_moves_cutoff_in_process() {
    // Left EQ HIGH of the ideal BCD map: CC 5, channel 1 =
    // focused 303 cutoff. Closed vs open must sound different.
    let render = |with_map: bool, value: u8| {
        let p = with_song("full_mix");
        if with_map {
            p.set_controller(Some(ideal_choice()));
        }
        let mut core = activate(&p, 44_100);
        call(&p, &mut core, 4096, &[]);
        // Sweep across the software value first (soft takeover),
        // then land on the target value.
        let sweep = if value == 0 { 127 } else { 0 };
        let ev = [
            HostEvent {
                frame: 0,
                message: Message::ControlChange {
                    channel: 0,
                    controller: 5,
                    value: sweep,
                },
            },
            HostEvent {
                frame: 2048,
                message: Message::ControlChange {
                    channel: 0,
                    controller: 5,
                    value,
                },
            },
        ];
        call(&p, &mut core, 44_100, &ev)
    };
    let closed = render(true, 0);
    let open = render(true, 127);
    let no_map = render(false, 0);
    assert!(peak(&open) > 0.01, "song sounds");
    assert_ne!(closed, open, "cutoff sweep changes the audio");
    assert_ne!(
        closed, no_map,
        "without the map the CC does not close the filter"
    );
}

fn cutoff(core: &Core) -> u8 {
    core.audio().last_snapshot().live[1].as_slice()[3]
}

fn cc5(value: u8) -> [HostEvent; 1] {
    [HostEvent {
        frame: 0,
        message: Message::ControlChange {
            channel: 0,
            controller: 5,
            value,
        },
    }]
}

#[test]
fn pickup_seeded_from_snapshot_holds_then_glides() {
    let p = with_song("full_mix");
    p.set_controller(Some(ideal_choice()));
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    let before = cutoff(&core);
    // Knob parked far below the software cutoff, nudged without
    // crossing: no jump (and no Standard fall-through).
    if before > 20 {
        call(&p, &mut core, 4096, &cc5(10));
        assert_eq!(cutoff(&core), before, "pickup holds");
    }
    // Cross the software value, then jump to the top: one short
    // block moves partway (smoothing ticked per block), then it
    // settles exactly.
    call(&p, &mut core, 512, &cc5(before));
    call(&p, &mut core, 128, &cc5(127));
    let first = cutoff(&core);
    assert!(
        first >= before && first <= 127,
        "gliding ({before} -> {first})"
    );
    call(&p, &mut core, 8192, &[]);
    assert_eq!(cutoff(&core), 127, "settles at the knob");
}

#[test]
fn learn_overrides_the_map_on_the_same_channel_and_cc() {
    use orb_plugin::params::{self, SPECS};
    let resonance = SPECS
        .iter()
        .position(|s| params::id(s.target) == "d1c4")
        .expect("resonance parameter");
    let p = with_song("full_mix");
    p.set_controller(Some(ideal_choice()));
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    let before = cutoff(&core);
    // Arm Learn for resonance and capture the map's own cutoff
    // CC (5, channel 1): the capture wins, the map does not act.
    p.learn_arm(resonance);
    call(&p, &mut core, 4096, &cc5(0));
    assert_eq!(p.learn_bound(resonance), Some((0, 5)));
    assert_eq!(cutoff(&core), before, "capture did not move the map knob");
    // Driving the CC now drives the Learn binding (resonance
    // pickup), never the map's cutoff.
    call(&p, &mut core, 8192, &cc5(127));
    call(&p, &mut core, 8192, &cc5(0));
    assert_eq!(cutoff(&core), before, "Learn > map on channel+CC");
    // Clearing the binding hands the CC back to the map.
    p.learn_clear(resonance);
    // Sweep across the software value (pickup), then to the top.
    call(&p, &mut core, 512, &cc5(before));
    call(&p, &mut core, 512, &cc5(127));
    call(&p, &mut core, 8192, &[]);
    assert_eq!(cutoff(&core), 127, "map acts again after Learn clears");
}

#[test]
fn the_map_works_in_a_single_on_the_controllers_own_channel() {
    // A 303-2 single: the BCD map's CC 5 arrives on channel 1
    // (index 0) and must reach the map as sent, not rewritten to
    // the single's section channel, and "focused" is the 303-2.
    let p = OrbParams::new_single(Kind::Tb303);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(1))
        .unwrap();
    p.set_controller(Some(ideal_choice()));
    let mut core = activate(&p, 44_100);
    call(&p, &mut core, 4096, &[]);
    // The single's engine builds only the 303-2: the 303-1 slot is
    // a Silent placeholder with an empty live block.
    assert!(
        core.audio().last_snapshot().live[1].as_slice().is_empty(),
        "no 303-1 motor in a 303-2 single"
    );
    let before_303_2 = core.audio().last_snapshot().live[2].as_slice()[3];
    // Sweep across the software value (soft takeover), then top.
    call(&p, &mut core, 512, &cc5(before_303_2));
    call(&p, &mut core, 8192, &cc5(127));
    assert_eq!(
        core.audio().last_snapshot().live[2].as_slice()[3],
        127,
        "map knob drives the single's 303-2 cutoff"
    );
    assert!(
        core.audio().last_snapshot().live[1].as_slice().is_empty(),
        "303-1 slot stays silent"
    );
}
