//! Copy a pattern machine from another song into the open one
//! ([`Engine::copy_machine`]): the patterns, the track and the live params land, and Undo
//! puts the open song's tracks back. The patterns are not in the pool, so the UI's Undo
//! completes the restore with the former data block ([`orb_player::Command::DeviceData`]);
//! the engine's snapshot covers the track lists only.

use std::sync::Arc;

use orb_engine::frame::{ChannelDevice, Devices, Engine, SongDevice};
use orb_engine::seq::{POOL_NODES, Pool};
use orb_engine::song::{Device, Song, TrackEvent};
use orb_engine::tables::Tables;
use rbs::{Event, Song as RbsSong, Step303};

/// The open song: empty, so anything the copy brings is visible.
fn open() -> Song {
    orb_engine::load::convert(&RbsSong::empty()).unwrap()
}

/// The source song: a 303 with notes and params, a track that selects its patterns, and
/// an 808 with hits.
fn source() -> Song {
    let mut b = RbsSong::empty();
    b.tb303[0].params = [64, 3, 200, 90, 70, 60, 50, 40, 30];
    b.tb303[0].patterns[3].steps[0] = Step303 {
        note: 5,
        slide: 0,
        accent: 1,
        up: 0,
        down: 0,
        rest: 0,
        flags_hi: 0,
    };
    b.tb303[0].patterns[3].steps[1] = Step303 {
        note: 7,
        slide: 1,
        accent: 0,
        up: 0,
        down: 0,
        rest: 0,
        flags_hi: 0,
    };
    b.tb303[0].patterns[5].steps[0] = Step303 {
        note: 9,
        slide: 0,
        accent: 0,
        up: 0,
        down: 0,
        rest: 0,
        flags_hi: 0,
    };
    b.tracks[1].events = vec![
        Event {
            pos: 0,
            ctrl: 1,
            value: 3,
        },
        Event {
            pos: 0,
            ctrl: 3,
            value: 200,
        },
        Event {
            pos: 32,
            ctrl: 1,
            value: 5,
        },
    ];
    b.tr808.patterns[2].steps[0][0] = 1;
    b.tr808.patterns[2].steps[4][1] = 1;
    b.tracks[3].events = vec![Event {
        pos: 0,
        ctrl: 1,
        value: 2,
    }];
    orb_engine::load::convert(&b).unwrap()
}

fn engine(song: &Song) -> Engine {
    let mut e = Engine::new(
        Arc::new(Tables::new()),
        Devices::implemented(Some(rbm::standard::builtin_samples())),
    );
    e.load(song).unwrap();
    e
}

/// Track i's list as `(tick, ctrl, value)`.
fn lists(e: &Engine) -> Vec<Vec<(u32, u8, u8)>> {
    (0..9)
        .map(|i| {
            e.frame
                .seq
                .events(i)
                .iter()
                .map(|n| (n.tick as u32, n.ctrl, n.value))
                .collect()
        })
        .collect()
}

/// A device's patterns as the engine holds them (its pattern-mode copy).
fn patterns(e: &mut Engine, d: Device) -> Vec<u8> {
    let c = d as usize - 1;
    e.frame.devices.channels[c].patterns_mut().unwrap().to_vec()
}

/// A device's pattern-mode parameters.
fn pattern_params(e: &mut Engine, d: Device) -> Vec<u8> {
    e.frame.devices.device_mut(d).pattern_params().to_vec()
}

#[test]
fn copy_machine_brings_patterns_track_and_live_params() {
    let (a, b) = (open(), source());
    let mut e = engine(&a);
    let mut oracle = engine(&b);
    let before = lists(&e);
    assert!(e.keep_undo(Box::new(Pool::new())).is_none());
    e.copy_machine(
        Device::Tb303_1,
        &b.device_payload(Device::Tb303_1),
        Some(&b.tracks[1]),
    )
    .unwrap();
    // the patterns, the whole track and the live params are the source's as loaded
    assert_eq!(
        patterns(&mut e, Device::Tb303_1),
        patterns(&mut oracle, Device::Tb303_1)
    );
    assert_eq!(lists(&e)[1], lists(&oracle)[1]);
    assert_eq!(
        pattern_params(&mut e, Device::Tb303_1),
        pattern_params(&mut oracle, Device::Tb303_1)
    );
    assert_eq!(
        e.frame.devices.device_mut(Device::Tb303_1).live().to_vec(),
        oracle
            .frame
            .devices
            .device_mut(Device::Tb303_1)
            .live()
            .to_vec()
    );
    // the other machines are untouched
    assert_eq!(lists(&e)[3], before[3]);
    assert_eq!(
        patterns(&mut e, Device::Tr808),
        patterns(&mut engine(&a), Device::Tr808)
    );
    // Undo puts the tracks back (the patterns need the UI's former data block)
    assert!(e.undo_init().is_some());
    assert_eq!(lists(&e), before);
}

#[test]
fn copy_machine_without_a_track_leaves_the_track_alone() {
    let (a, b) = (open(), source());
    let mut e = engine(&a);
    let mut oracle = engine(&b);
    let before = lists(&e);
    e.copy_machine(Device::Tr808, &b.device_payload(Device::Tr808), None)
        .unwrap();
    assert_eq!(
        patterns(&mut e, Device::Tr808),
        patterns(&mut oracle, Device::Tr808)
    );
    assert_eq!(
        pattern_params(&mut e, Device::Tr808),
        pattern_params(&mut oracle, Device::Tr808)
    );
    assert_eq!(lists(&e), before);
}

#[test]
fn a_track_the_pool_cannot_hold_is_refused_whole() {
    let a = open();
    let mut e = engine(&a);
    let before = lists(&e);
    let patterns_before = patterns(&mut e, Device::Tb303_1);
    let events: Vec<TrackEvent> = (0..=POOL_NODES as u32)
        .map(|_| TrackEvent {
            tick: 0,
            ctrl: 1,
            value: 0,
        })
        .collect();
    let refused = e
        .copy_machine(
            Device::Tb303_1,
            &a.device_payload(Device::Tb303_1),
            Some(&events),
        )
        .unwrap_err();
    assert_eq!(refused.count, events.len() as u32);
    assert!(e.load_refused().is_some());
    assert_eq!(lists(&e), before);
    assert_eq!(patterns(&mut e, Device::Tb303_1), patterns_before);
}
