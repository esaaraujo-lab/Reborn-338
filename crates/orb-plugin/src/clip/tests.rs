//! The clip writer (task-203 AC #1): the written file read back and compared with the pattern's
//! steps.

use orb_engine::seq;

use super::*;

/// What a written file holds.
#[derive(Debug)]
struct Parsed {
    format: u16,
    tracks: u16,
    division: u16,
    name: String,
    /// The channel of every note event.
    channels: Vec<u8>,
    notes: Vec<Note>,
    /// The end of track's tick.
    end: u32,
}

fn read_vlq(b: &[u8], i: &mut usize) -> u32 {
    let mut v = 0u32;
    loop {
        let x = b[*i];
        *i += 1;
        v = (v << 7) | (x & 0x7F) as u32;
        if x & 0x80 == 0 {
            return v;
        }
    }
}

/// Reads a type-0 file as [`smf`] writes it (no running status), pairing each note-off with the
/// oldest open note of its key.
fn parse(f: &[u8]) -> Parsed {
    assert_eq!(&f[0..4], b"MThd");
    assert_eq!(u32::from_be_bytes(f[4..8].try_into().unwrap()), 6);
    let format = u16::from_be_bytes([f[8], f[9]]);
    let tracks = u16::from_be_bytes([f[10], f[11]]);
    let division = u16::from_be_bytes([f[12], f[13]]);
    assert_eq!(&f[14..18], b"MTrk");
    let len = u32::from_be_bytes(f[18..22].try_into().unwrap()) as usize;
    let t = &f[22..];
    assert_eq!(t.len(), len, "the track's length");
    let (mut i, mut now) = (0, 0u32);
    let mut name = String::new();
    let mut channels = Vec::new();
    let mut open: Vec<Note> = Vec::new();
    let mut notes = Vec::new();
    loop {
        now += read_vlq(t, &mut i);
        let status = t[i];
        i += 1;
        if status == 0xFF {
            let kind = t[i];
            i += 1;
            let n = read_vlq(t, &mut i) as usize;
            let data = &t[i..i + n];
            i += n;
            match kind {
                0x03 => name = String::from_utf8(data.to_vec()).unwrap(),
                0x58 => assert_eq!(data, [4, 2, 24, 8], "4/4"),
                0x2F => {
                    assert_eq!(i, t.len(), "the end of track is last");
                    break;
                }
                k => panic!("meta event {k:#x}"),
            }
            continue;
        }
        let (key, vel) = (t[i], t[i + 1]);
        i += 2;
        channels.push(status & 15);
        match status & 0xF0 {
            0x90 => {
                assert!(vel > 0, "a note-on has a velocity");
                open.push(Note {
                    start: now,
                    end: 0,
                    key,
                    velocity: vel,
                });
            }
            0x80 => {
                let at = open
                    .iter()
                    .position(|n| n.key == key)
                    .expect("a note-off of an open note");
                let mut n = open.remove(at);
                n.end = now;
                notes.push(n);
            }
            s => panic!("status {s:#x}"),
        }
    }
    assert!(open.is_empty(), "every note ends");
    notes.sort_by_key(|n| (n.start, n.key));
    Parsed {
        format,
        tracks,
        division,
        name,
        channels,
        notes,
        end: now,
    }
}

/// A 303 pattern of `steps` (`{note, slide, accent, up, down, rest}`), its length the steps'.
fn pattern_303(shuffle: bool, steps: &[[u8; 6]]) -> Vec<u8> {
    let mut b = vec![shuffle as u8, steps.len() as u8];
    for k in 0..16 {
        b.extend(steps.get(k).copied().unwrap_or([0, 0, 0, 0, 0, 1]));
    }
    assert_eq!(b.len(), LEN_303);
    b
}

/// A drum pattern of `steps` (12 columns, 0 the AC), 16 steps.
fn pattern_drums(shuffle: bool, steps: &[[u8; 12]]) -> Vec<u8> {
    let mut b = vec![shuffle as u8, 16];
    for k in 0..16 {
        b.extend(steps.get(k).copied().unwrap_or([0; 12]));
    }
    assert_eq!(b.len(), LEN_DRUM);
    b
}

fn n(start: u32, end: u32, key: u8, velocity: u8) -> Note {
    Note {
        start,
        end,
        key,
        velocity,
    }
}

/// A type-1 file read back: one entry per track.
#[derive(Debug)]
struct ParsedTrack {
    name: String,
    channels: Vec<u8>,
    notes: Vec<Note>,
    /// (tick, channel, CC, value).
    ccs: Vec<(u32, u8, u8, u8)>,
    /// The Set Tempo meta's microseconds per quarter note, if any.
    tempo: Option<u32>,
    /// (tick, text) Marker metas.
    markers: Vec<(u32, String)>,
    end: u32,
}

fn parse1(f: &[u8]) -> (u16, Vec<ParsedTrack>) {
    assert_eq!(&f[0..4], b"MThd");
    assert_eq!(u32::from_be_bytes(f[4..8].try_into().unwrap()), 6);
    let format = u16::from_be_bytes([f[8], f[9]]);
    let ntracks = u16::from_be_bytes([f[10], f[11]]);
    assert_eq!(u16::from_be_bytes([f[12], f[13]]), 192);
    let mut i = 14;
    let mut tracks = Vec::new();
    for _ in 0..ntracks {
        assert_eq!(&f[i..i + 4], b"MTrk");
        let len = u32::from_be_bytes(f[i + 4..i + 8].try_into().unwrap()) as usize;
        let t = &f[i + 8..i + 8 + len];
        i += 8 + len;
        let (mut j, mut now) = (0, 0u32);
        let mut name = String::new();
        let mut channels = Vec::new();
        let mut open: Vec<Note> = Vec::new();
        let mut notes = Vec::new();
        let mut ccs = Vec::new();
        let mut tempo = None;
        let mut markers = Vec::new();
        loop {
            now += read_vlq(t, &mut j);
            let status = t[j];
            j += 1;
            if status == 0xFF {
                let kind = t[j];
                j += 1;
                let n = read_vlq(t, &mut j) as usize;
                let data = &t[j..j + n];
                j += n;
                match kind {
                    0x03 => name = String::from_utf8(data.to_vec()).unwrap(),
                    0x06 => markers.push((now, String::from_utf8(data.to_vec()).unwrap())),
                    0x51 => {
                        assert_eq!(n, 3, "a Set Tempo is 3 bytes");
                        tempo = Some(u32::from_be_bytes([0, data[0], data[1], data[2]]));
                    }
                    0x58 => assert_eq!(data, [4, 2, 24, 8], "4/4"),
                    0x2F => {
                        assert_eq!(j, t.len(), "the end of track is last");
                        break;
                    }
                    k => panic!("meta event {k:#x}"),
                }
                continue;
            }
            let (d1, d2) = (t[j], t[j + 1]);
            j += 2;
            match status & 0xF0 {
                0x90 => {
                    assert!(d2 > 0, "a note-on has a velocity");
                    channels.push(status & 15);
                    open.push(Note {
                        start: now,
                        end: 0,
                        key: d1,
                        velocity: d2,
                    });
                }
                0x80 => {
                    channels.push(status & 15);
                    let at = open
                        .iter()
                        .position(|n| n.key == d1)
                        .expect("a note-off of an open note");
                    let mut n = open.remove(at);
                    n.end = now;
                    notes.push(n);
                }
                0xB0 => ccs.push((now, status & 15, d1, d2)),
                s => panic!("status {s:#x}"),
            }
        }
        assert!(open.is_empty(), "every note ends");
        notes.sort_by_key(|n| (n.start, n.key));
        tracks.push(ParsedTrack {
            name,
            channels,
            notes,
            ccs,
            tempo,
            markers,
            end: now,
        });
    }
    assert_eq!(i, f.len(), "the file ends after the last track");
    (format, tracks)
}

/// The four sections' pattern arrays of empty patterns (32 each).
fn empty_patterns() -> [Vec<u8>; 4] {
    let p303: Vec<u8> = std::iter::repeat_n(pattern_303(false, &[]), 32)
        .flatten()
        .collect();
    let pdrum: Vec<u8> = std::iter::repeat_n(pattern_drums(false, &[]), 32)
        .flatten()
        .collect();
    [p303.clone(), p303, pdrum.clone(), pdrum]
}

/// An empty song (pattern mode, one bar, no events) with empty pattern banks and all four
/// devices enabled: a real song's DEVL has `enabled` 1 for the machines in the arrangement,
/// while `Song::empty` leaves them 0, which the `enabled` gate would silence.
fn song_and_patterns() -> (rbs::Song, [Vec<u8>; 4]) {
    let mut song = rbs::Song::empty();
    song.tb303[0].params[0] = 1;
    song.tb303[1].params[0] = 1;
    song.tr808.params[0] = 1;
    song.tr909.params[0] = 1;
    (song, empty_patterns())
}

/// `{note, slide, accent, up, down, rest}`.
fn st(note: u8, slide: bool, accent: bool, up: bool, down: bool, rest: bool) -> [u8; 6] {
    [
        note,
        slide as u8,
        accent as u8,
        up as u8,
        down as u8,
        rest as u8,
    ]
}

/// The 303 pattern of the tests: pitch with Up and Down, accent, a slide, a tie, a rest, a rest
/// after a slide and a slide out of the last step.
fn steps_303() -> Vec<[u8; 6]> {
    vec![
        // 0: C, accent: 36, the gate (24 ticks)
        st(0, false, true, false, false, false),
        // 1: D# up, slides into step 2: 36 + 3 + 12
        st(3, true, false, true, false, false),
        // 2: F down, slides into step 3 at the same pitch: a tie
        st(5, true, false, false, true, false),
        // 3: F down again, accent (the tie keeps the first step's velocity), no slide
        st(5, false, true, false, true, false),
        // 4: a rest
        st(9, false, true, false, false, true),
        // 5: G, slides into a rest
        st(7, true, false, false, false, false),
        // 6: a rest after a slide: legato to its pitch A (the gate stays open), accent
        st(9, false, true, false, false, true),
        // 7: C', slides out of the pattern
        st(12, true, false, false, false, false),
    ]
}

#[test]
fn a_303_pattern_pitch_slide_tie_accent_and_gate() {
    let bytes = pattern_303(false, &steps_303());
    let f = parse(&clip(1, 10, &bytes, &Controls::default()));
    assert_eq!((f.format, f.tracks, f.division), (0, 1, 192));
    assert_eq!(f.name, "303-2 B3");
    assert!(f.channels.iter().all(|&c| c == 1), "303-2: channel 2");
    assert_eq!(f.end, 8 * 48, "the clip ends with the pattern's 8 steps");
    assert_eq!(
        f.notes,
        [
            // the gate: half a step
            n(0, 24, 36, 127),
            // the slide: overlaps the next note by OVERLAP
            n(48, 96 + 12, 51, 80),
            // the tie: one note over steps 2 and 3, to step 3's gate
            n(96, 144 + 24, 29, 80),
            // step 4 rests; step 5 slides into the rest of step 6
            n(240, 288 + 12, 43, 80),
            // the rest after a slide: legato at its pitch and accent, to its gate
            n(288, 288 + 24, 45, 127),
            // the slide out of the last step ends with the clip
            n(336, 384, 48, 80),
        ]
    );
}

#[test]
fn a_303_pattern_with_shuffle_moves_as_the_engine() {
    let steps = steps_303();
    for shuffle in [0u8, 6, 64, 127] {
        let c = Controls {
            shuffle,
            ..Controls::default()
        };
        // the pattern's Shuffle off: straight whatever the amount
        let straight = notes(0, &pattern_303(false, &steps), &c);
        assert_eq!(
            straight,
            notes(0, &pattern_303(false, &steps), &Controls::default())
        );
        let s = shuffle as u32 / 6;
        let got = notes(0, &pattern_303(true, &steps), &c);
        let want: Vec<Note> = [
            n(0, 24 + s, 36, 127),
            n(48 + s, 96 + 12, 51, 80),
            n(96, 144 + 24 + s, 29, 80),
            n(240 + s, 288 + 12, 43, 80),
            n(288, 288 + 24 + s, 45, 127),
            n(336 + s, 384, 48, 80),
        ]
        .into();
        assert_eq!(got, want, "shuffle {shuffle}");
    }
}

/// The 303 playing pattern 0 = `bytes` through its step machinery and, in a second 303, the
/// clip's notes through note mode (task-200), 12 ticks a block, each event before its block's
/// audio as the sequencer's step; the two outputs, `blocks` blocks of each.
fn play_303(bytes: &[u8], shuffle: u8, blocks: usize, vintage: bool) -> (Vec<f32>, Vec<f32>) {
    use orb_engine::frame::{BLOCK, BlockContext, ChannelDevice, SongDevice};
    use orb_engine::tables::Tables;
    use orb_engine::tb303::{DEFAULT_PARAMS, PATTERNS, Tb303};
    const TICKS: u32 = 12;
    let t = Tables::new();
    let ctx = BlockContext {
        tables: &t,
        meter_index: 0,
        tempo: 120_000,
        tick: 0,
        stack_word: None,
    };
    let payload = |first: &[u8]| {
        let mut b = DEFAULT_PARAMS.to_vec();
        for p in 0..PATTERNS {
            if p == 0 {
                b.extend(first);
            } else {
                b.extend(pattern_303(false, &[]));
            }
        }
        b
    };
    let mut a = Tb303::rebirth();
    a.data(&payload(bytes), false);
    a.set_sound_model(vintage);
    a.relocate(0, 0);
    a.start(0);
    let mut b = Tb303::rebirth();
    b.data(&payload(&pattern_303(false, &[])), false);
    b.set_sound_model(vintage);
    let c = Controls {
        shuffle,
        ..Controls::default()
    };
    let f = parse(&clip(0, 0, bytes, &c));
    // (tick, 0 note-off / 1 note-on, key, velocity), as the file orders them
    let mut events: Vec<(u32, u8, u8, u8)> = Vec::new();
    for n in &f.notes {
        events.push((n.start, 1, n.key, n.velocity));
        events.push((n.end, 0, n.key, 0));
    }
    events.sort_by_key(|e| (e.0, e.1));
    assert!(
        events.iter().all(|e| e.0 % TICKS == 0),
        "the events fall on block starts"
    );
    let (mut oa, mut ob) = (Vec::new(), Vec::new());
    for k in 0..blocks as u32 {
        let tick = (k * TICKS) as i32;
        a.step(tick, seq::shuffled(tick, shuffle), 120_000).unwrap();
        for &(_, on, key, vel) in events.iter().filter(|e| e.0 / TICKS == k) {
            if on == 1 {
                b.live_note_on(key, vel);
            } else {
                b.live_note_off(key);
            }
        }
        let mut bus = [0.0f32; BLOCK];
        a.process(&mut bus, &ctx);
        oa.extend(bus);
        let mut bus = [0.0f32; BLOCK];
        b.process(&mut bus, &ctx);
        ob.extend(bus);
    }
    (oa, ob)
}

/// The 303's clip played back in note mode sounds as this pattern, bit for bit, in both sound
/// models, straight and shuffled (a shuffle of 72..77 moves the steps 12 ticks, a whole block):
/// the gate, the slides, the tie, the rest after a slide. The pattern avoids the three things
/// the clip cannot carry (see [`the_clip_cannot_carry_a_rest_or_a_ties_own_accent`]): the tie's
/// second step has the first one's accent, step 4 plays instead of resting, and no rest slides
/// into a played step with the gate closed.
#[test]
fn the_303_clip_in_note_mode_sounds_as_the_pattern() {
    let mut steps = steps_303();
    steps[3][2] = 0;
    steps[4] = st(2, false, false, false, false, false);
    for (shuffle, flag) in [(0u8, false), (72, true), (77, true)] {
        let bytes = pattern_303(flag, &steps);
        for vintage in [false, true] {
            // the pattern once (the slide out of the last step goes on into the next loop)
            let (a, b) = play_303(&bytes, shuffle, 8 * 4, vintage);
            assert!(a.iter().any(|&x| x != 0.0));
            let first = a
                .iter()
                .zip(&b)
                .position(|(x, y)| x.to_bits() != y.to_bits());
            assert_eq!(
                first, None,
                "shuffle {shuffle}, vintage {vintage}: first difference"
            );
        }
    }
}

/// What the clip cannot carry, found by playing it back: the step path's note-on runs at every
/// step, a rest's too, and a tied step's. A tie written as one note loses the second step's
/// accent (its note-on sets the accent anew); a rest after a closed gate sets the pitch of the
/// release's tail at once (`pitch = target` without slide), cutting short a glide the step
/// before began, where note mode's tail glides on; a played step after a rest that slid (the
/// gate closed) opens the gate without a new attack and glides from the rest's pitch, which
/// never sounded, where the clip's note attacks (note mode attacks a note with nothing held).
/// Each difference starts at its step (block 4k of step k); the second one changes the
/// oscillator's phase from then on.
#[test]
fn the_clip_cannot_carry_a_rest_or_a_ties_own_accent() {
    let first_difference = |steps: &[[u8; 6]]| {
        let (a, b) = play_303(&pattern_303(false, steps), 0, steps.len() * 4, false);
        a.iter()
            .zip(&b)
            .position(|(x, y)| x.to_bits() != y.to_bits())
            .map(|i| i / BLOCK_FRAMES)
    };
    let steps = steps_303();
    // the tie's second step (3) has an accent of its own
    assert_eq!(first_difference(&steps[..5]), Some(3 * 4));
    // a rest (4) after the tie, whose glide from 51 to 29 has not ended, at the same pitch
    let mut s = steps.clone();
    s[3][2] = 0;
    s[4] = st(5, false, false, false, true, true);
    assert_eq!(first_difference(&s[..5]), Some(4 * 4));
    // a played step (2) after a rest that slid (1), the gate closed: the step path opens the
    // gate without a new attack and glides from the rest's pitch; the clip's note attacks
    let s = [
        st(0, false, false, false, false, false),
        st(0, true, false, false, false, true),
        st(0, false, false, false, false, false),
    ];
    assert_eq!(
        notes(0, &pattern_303(false, &s), &Controls::default()),
        [n(0, 24, 36, 80), n(96, 120, 36, 80)]
    );
    assert_eq!(first_difference(&s), Some(2 * 4));
}

/// The frames of an engine block.
const BLOCK_FRAMES: usize = orb_engine::frame::BLOCK;

/// The first tick whose shuffled tick (the engine's, [`seq::shuffled`]) reaches `target`.
fn shuffled_reaches(target: u32, shuffle: u8) -> u32 {
    (0..)
        .find(|&t| seq::shuffled(t as i32, shuffle) >= target as i32)
        .unwrap()
}

#[test]
fn the_step_and_gate_times_are_the_engines_shuffled_ticks() {
    for shuffle in 0..=127u8 {
        let s = shuffle as u32 / 6;
        for k in 0..16 {
            assert_eq!(
                step_on(k, s),
                shuffled_reaches(48 * k, shuffle),
                "{shuffle} {k}"
            );
            assert_eq!(
                gate_off(k, s),
                shuffled_reaches(48 * k + 24, shuffle),
                "{shuffle} {k}"
            );
        }
    }
}

#[test]
fn an_808_pattern_shared_slots_and_accent() {
    use tr808::*;
    let mut s0 = [0u8; 12];
    s0[AC] = 1;
    s0[BD] = 1;
    s0[LT] = 1;
    s0[RS] = 1;
    let mut s1 = [0u8; 12];
    s1[MT] = 1;
    s1[HT] = 1;
    s1[CP] = 1;
    let mut s2 = [0u8; 12];
    s2[SD] = 1;
    s2[CB] = 1;
    s2[CY] = 1;
    s2[OH] = 1;
    s2[CH] = 1;
    // the AC row alone plays nothing
    let mut s3 = [0u8; 12];
    s3[AC] = 1;
    let bytes = pattern_drums(false, &[s0, s1, s2, s3]);
    // LT/LC on tom, MT/MC on conga, HT/HC on conga, RS/CL on claves, CP/MA on clap
    let c = Controls {
        shuffle: 127,
        switches_808: [true, false, false, false, true],
    };
    let f = parse(&clip(2, 0, &bytes, &c));
    assert_eq!(f.name, "808 A1");
    assert!(f.channels.iter().all(|&c| c == 2), "the 808: channel 3");
    assert_eq!(f.end, 16 * 48);
    let mut want = vec![
        n(0, 24, 36, 127),
        n(0, 24, 43, 127),
        n(0, 24, 75, 127),
        n(48, 72, 39, 80),
        n(48, 72, 62, 80),
        n(48, 72, 63, 80),
        n(96, 120, 38, 80),
        n(96, 120, 42, 80),
        n(96, 120, 46, 80),
        n(96, 120, 49, 80),
        n(96, 120, 56, 80),
    ];
    want.sort_by_key(|n| (n.start, n.key));
    assert_eq!(f.notes, want);
    // the other positions of the switches
    let c = Controls {
        shuffle: 0,
        switches_808: [false, true, true, true, false],
    };
    let keys: Vec<u8> = notes(2, &bytes, &c).iter().map(|n| n.key).collect();
    assert_eq!(keys, [36, 37, 64, 47, 50, 70, 38, 42, 46, 49, 56]);
    // shuffled: the second step of each 8th moves
    let shuffled = notes(2, &pattern_drums(true, &[s0, s1]), &Controls::default());
    assert!(shuffled.iter().all(|n| n.start == 0 || n.start == 48));
    let c = Controls {
        shuffle: 127,
        ..Controls::default()
    };
    let shuffled = notes(2, &pattern_drums(true, &[s0, s1]), &c);
    assert!(
        shuffled
            .iter()
            .all(|n| n.start == 0 || (n.start == 48 + 21 && n.end == 48 + 21 + 24))
    );
}

#[test]
fn a_909_pattern_four_levels_and_flam() {
    use tr909::*;
    let hit = |i: usize, v: u8, ac: u8| {
        let mut s = [0u8; 12];
        s[i] = v;
        s[AC] = ac;
        s
    };
    let steps = [
        hit(BD, 1, 0),
        hit(SD, 2, 0),
        hit(LT, 1, 2),
        hit(MT, 2, 2),
        // flam: value 3 is low + flam, 4 high + flam, 5..255 the flam hit alone (high)
        hit(HT, 3, 0),
        hit(RS, 4, 0),
        hit(CP, 7, 0),
        hit(CH, 4, 2),
        // any AC byte counts as AC
        hit(OH, 1, 1),
        hit(CC, 2, 0),
        hit(RC, 255, 2),
        // the AC row alone plays nothing
        hit(BD, 0, 2),
    ];
    let bytes = pattern_drums(false, &steps);
    let f = parse(&clip(3, 31, &bytes, &Controls::default()));
    assert_eq!(f.name, "909 D8");
    assert!(f.channels.iter().all(|&c| c == 3), "the 909: channel 4");
    let got: Vec<(u32, u8, u8)> = f
        .notes
        .iter()
        .map(|n| (n.start, n.key, n.velocity))
        .collect();
    assert_eq!(
        got,
        [
            (0, 36, 40),
            (48, 38, 80),
            (96, 43, 104),
            (144, 47, 127),
            // the flam bands (task-245); the flam-only value 7 is the plain high band
            (192, 50, 4),
            (240, 37, 52),
            (288, 39, 80),
            (336, 42, 114),
            (384, 46, 104),
            (432, 49, 80),
            (480, 51, 127),
        ]
    );
    // each band plays back in note mode as the step's value (3 and 4 with flam) and AC
    // (tr909::velocity_band)
    for (flam, by_high) in VEL_909.iter().enumerate() {
        for (high, by_ac) in by_high.iter().enumerate() {
            for (&vel, ac) in by_ac.iter().zip([0, 2]) {
                assert_eq!(velocity_band(vel), (1 + high as u8 + 2 * flam as u8, ac));
            }
        }
    }
    assert!(f.notes.iter().all(|n| n.end == n.start + DRUM_LEN));
}

// The export velocities fall in note mode's bands (the 303's and the 808's accent threshold).
const _: () = assert!(VEL_NORMAL < tr808::ACCENT_VELOCITY && VEL_ACCENT >= tr808::ACCENT_VELOCITY);

#[test]
fn names_and_lengths() {
    assert_eq!(file_name(0, 0), "303-1 A1.mid");
    assert_eq!(file_name(1, 9), "303-2 B2.mid");
    assert_eq!(file_name(2, 23), "808 C8.mid");
    assert_eq!(file_name(3, 24), "909 D1.mid");
    // a length byte outside 1..16 is cut
    let mut b = pattern_drums(false, &[]);
    b[1] = 0;
    assert_eq!(length(&b), 48);
    b[1] = 40;
    assert_eq!(length(&b), 16 * 48);
    // an empty pattern is a clip of its length with no notes
    let f = parse(&clip(
        2,
        0,
        &pattern_drums(false, &[]),
        &Controls::default(),
    ));
    assert!(f.notes.is_empty());
    assert_eq!(f.end, 16 * 48);
}

#[test]
fn a_variable_length_quantity() {
    for (v, want) in [
        (0u32, vec![0x00]),
        (0x7F, vec![0x7F]),
        (0x80, vec![0x81, 0x00]),
        (0x3FFF, vec![0xFF, 0x7F]),
        (0x0FFF_FFFF, vec![0xFF, 0xFF, 0xFF, 0x7F]),
    ] {
        let mut out = Vec::new();
        vlq(&mut out, v);
        assert_eq!(out, want, "{v:#x}");
        let mut i = 0;
        assert_eq!(read_vlq(&out, &mut i), v);
    }
}

#[test]
fn a_note_off_comes_before_a_note_on_at_the_same_tick() {
    let f = smf(0, "x", &[n(0, 48, 40, 80), n(48, 96, 40, 80)], 96);
    let p = parse(&f);
    assert_eq!(p.notes, [n(0, 48, 40, 80), n(48, 96, 40, 80)]);
}

#[test]
fn the_temporary_files_are_swept() {
    let base = tempfile::tempdir().unwrap();
    let a = write_temp(base.path(), "303-1 A1.mid", b"one").unwrap();
    assert_eq!(std::fs::read(&a).unwrap(), b"one");
    assert_eq!(a.file_name().unwrap(), "303-1 A1.mid");
    // a second clip of the same name: a folder of its own
    let b = write_temp(base.path(), "303-1 A1.mid", b"two").unwrap();
    assert_ne!(a, b);
    assert!(a.is_file() && b.is_file(), "younger than KEEP: kept");
    sweep(base.path(), KEEP);
    assert!(a.is_file() && b.is_file());
    sweep(base.path(), Duration::ZERO);
    assert!(!a.exists() && !b.exists());
    assert_eq!(std::fs::read_dir(base.path()).unwrap().count(), 0);
    // no folder: nothing to do
    sweep(&base.path().join("none"), Duration::ZERO);
}

/// A 16-step 303 pattern with one sounding step (the note at step 0) and rests elsewhere.
fn pattern_303_note(note: u8) -> Vec<u8> {
    let mut steps = vec![st(note, false, false, false, false, false)];
    steps.extend([[0, 0, 0, 0, 0, 1]; 15]);
    pattern_303(false, &steps)
}

/// The single-machine export keeps only the chosen machine's track, the conductor and the
/// Master (suite plan §6.1): one DAW track, one instrument and its own master FX.
#[test]
fn full_song_only_keeps_the_machine_track_and_the_master() {
    let (song, mut patterns) = song_and_patterns();
    patterns[1][..LEN_303].copy_from_slice(&pattern_303_note(12));
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: Some(1),
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(
        tracks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["Reborn 338", "303-2", "Master"]
    );
    // the machine's track keeps its section's channel (303-2: channel 1), so the host's
    // clip plays the instance that listens on it
    assert!(tracks[1].channels.contains(&1), "{:?}", tracks[1].channels);
}

#[test]
fn full_song_pattern_mode_has_seven_tracks_with_notes_and_cc_lanes() {
    let (mut song, mut patterns) = song_and_patterns();
    // 303-1 plays one note in A1, with its cutoff at 90
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    song.tb303[0].params[1] = 0;
    song.tb303[0].params[3] = 90;
    song.mixer.master = 100;
    song.mixer.channels[0].level = 80;
    song.glob.shuffle = 60;
    song.delay.values[1] = 5;
    song.pcf.values[1] = 70;
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (format, tracks) = parse1(&full_song(&f));
    assert_eq!(format, 1);
    assert_eq!(
        tracks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        [
            "Reborn 338",
            "303-1",
            "303-2",
            "808",
            "909",
            "3-M4T1C",
            "Master"
        ]
    );
    // the conductor carries the song's tempo (140 BPM) and no loop markers (the loop is off)
    assert_eq!(tracks[0].tempo, Some(428571));
    assert!(tracks[0].markers.is_empty());
    let t303 = &tracks[1];
    assert_eq!(t303.notes, [n(0, 24, 48, 80)]);
    // the note rides channel 1 (0): one entry per note-on and note-off
    assert!(t303.channels.iter().all(|&c| c == 0));
    // the cutoff rides the remote channel (16)
    assert!(t303.ccs.contains(&(0, 15, 25, 90)), "cutoff {:?}", t303.ccs);
    // no dedicated rack: the extension CCs carry the engine's defaults (all zero)
    for cc in [109, 110, 111, 112] {
        assert!(t303.ccs.contains(&(0, 15, cc, 0)), "CC {cc} {:?}", t303.ccs);
    }
    assert!(tracks[2].notes.is_empty() && tracks[3].notes.is_empty());
    assert!(tracks[4].notes.is_empty() && tracks[5].notes.is_empty());
    // the sampler track is empty, only named
    assert!(tracks[5].ccs.is_empty() && tracks[5].channels.is_empty());
    let master = &tracks[6];
    assert!(master.notes.is_empty());
    assert!(
        master.ccs.contains(&(0, 15, 7, 100)),
        "master {:?}",
        master.ccs
    );
    // the mixer channel rides the Master track (the spec's table)
    assert!(
        master.ccs.contains(&(0, 15, 11, 80)),
        "level {:?}",
        master.ccs
    );
    assert!(
        master.ccs.contains(&(0, 15, 96, 70)),
        "pcf freq {:?}",
        master.ccs
    );
    assert!(
        master.ccs.contains(&(0, 15, 100, 16)),
        "delay steps {:?}",
        master.ccs
    );
    assert!(
        master.ccs.contains(&(0, 15, 108, 60)),
        "shuffle {:?}",
        master.ccs
    );
}

#[test]
fn full_song_song_mode_walks_the_arrangement_bar_by_bar() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    // bar 0: A1 (note 12), bar 1: A2 (note 14)
    song.tracks[1].events.push(rbs::Event {
        pos: 0,
        ctrl: 1,
        value: 0,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 1,
        value: 1,
    });
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    patterns[0][LEN_303..2 * LEN_303].copy_from_slice(&pattern_303_note(14));
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(tracks[1].notes, [n(0, 24, 48, 80), n(768, 792, 50, 80)]);
    assert_eq!(tracks[1].end, 792);
}

/// The whole-song drag (the ModLoader's `fromSong`): the song clip of one section walks
/// the arrangement bar by bar, like the full-song export's track of that section.
#[test]
fn song_clip_walks_the_arrangement_bar_by_bar() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    // bar 0: A1 (note 12), bar 1: A2 (note 14)
    song.tracks[1].events.push(rbs::Event {
        pos: 0,
        ctrl: 1,
        value: 0,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 1,
        value: 1,
    });
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    patterns[0][LEN_303..2 * LEN_303].copy_from_slice(&pattern_303_note(14));
    let parsed = parse(&song_clip(0, &song, &patterns));
    assert_eq!(parsed.name, "303-1 song");
    assert_eq!(parsed.notes, [n(0, 24, 48, 80), n(768, 792, 50, 80)]);
    assert_eq!(parsed.end, 1536, "two bars");
}

/// The whole-song drag: a bar whose `enabled` is off at its start is empty, as in the
/// full-song export.
#[test]
fn song_clip_enabled_gates_notes_bar_by_bar() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    // 303-1 off from the start, on at bar 1
    song.tracks[1].events.push(rbs::Event {
        pos: 0,
        ctrl: 0,
        value: 0,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 0,
        value: 1,
    });
    let parsed = parse(&song_clip(0, &song, &patterns));
    assert_eq!(parsed.notes, [n(768, 792, 48, 80)]);
}

#[test]
fn full_song_dedicated_rack_knobs_ride_the_extension_ccs() {
    let (mut song, patterns) = song_and_patterns();
    song.rfxd = Some(rbs::Rfxd {
        entries: vec![rbs::RfxdEntry {
            owner: 0,
            fx: rbs::DedicatedFx {
                pcf_freq: 500,
                pcf_amt: 1000,
                delay_feedback: 250,
                dist_amount: 750,
                ..Default::default()
            },
        }],
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    // 500/999, 1000/999, 250/1000, 750/1000 of 127
    for (cc, want) in [(109, 64), (110, 127), (111, 32), (112, 95)] {
        assert!(
            tracks[1].ccs.contains(&(0, 15, cc, want)),
            "CC {cc} = {want}: {:?}",
            tracks[1].ccs
        );
    }
}

#[test]
fn full_song_sampler_track_is_empty_only_named() {
    let (song, patterns) = song_and_patterns();
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    // the .rbs has no 5th device: the sampler track is empty, only named, so the host creates
    // the track
    assert_eq!(tracks[5].name, "3-M4T1C");
    assert!(tracks[5].notes.is_empty());
    assert!(tracks[5].ccs.is_empty());
    assert!(tracks[5].channels.is_empty());
}

#[test]
fn full_song_loop_end_is_capped_at_1000_bars() {
    let (mut song, patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    song.glob.loop_on = 1;
    song.glob.loop_end = 0xFFFF_FFF0;
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert!(tracks.iter().all(|t| t.notes.is_empty()));
}

#[test]
fn full_song_trak_events_become_cc_lanes_with_tick0_initial_state() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    // the DEVL cutoff (90) loses to the tick-0 TRAK event (31)
    song.tb303[0].params[3] = 90;
    song.tracks[1].events.push(rbs::Event {
        pos: 0,
        ctrl: 3,
        value: 31,
    });
    // a later cutoff sweep and a tune move at bar 1
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 3,
        value: 100,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 2,
        value: 70,
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    let t303 = &tracks[1];
    assert!(t303.ccs.contains(&(0, 15, 25, 31)), "cutoff {:?}", t303.ccs);
    assert!(
        !t303.ccs.contains(&(0, 15, 25, 90)),
        "DEVL loses {:?}",
        t303.ccs
    );
    assert!(
        t303.ccs.contains(&(768, 15, 25, 100)),
        "sweep {:?}",
        t303.ccs
    );
    assert!(t303.ccs.contains(&(768, 15, 24, 70)), "tune {:?}", t303.ccs);
}

#[test]
fn full_song_enabled_gates_notes_bar_by_bar() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    // 303-1 off from the start, on at bar 1
    song.tracks[1].events.push(rbs::Event {
        pos: 0,
        ctrl: 0,
        value: 0,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32,
        ctrl: 0,
        value: 1,
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(tracks[1].notes, [n(768, 792, 48, 80)]);
}

#[test]
fn full_song_short_pattern_repeats_inside_the_bar() {
    let (mut song, mut patterns) = song_and_patterns();
    // a length-1 pattern, shuffle on: the step plays at every bar step, the odd steps moved
    // by shuffle/6 (glob.shuffle 60 -> 10 ticks)
    patterns[0][..LEN_303].copy_from_slice(&pattern_303(
        true,
        &[st(12, false, false, false, false, false)],
    ));
    song.glob.shuffle = 60;
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    let want: Vec<Note> = (0..16)
        .map(|k| {
            let s = 48 * k + if k % 2 == 1 { 10 } else { 0 };
            // the even steps ring 10 ticks longer: the next (odd) step starts 10 ticks late
            n(s, s + if k % 2 == 0 { 34 } else { 24 }, 48, 80)
        })
        .collect();
    assert_eq!(tracks[1].notes, want);
    // a length-0 pattern plays nothing (the engine skips the step)
    let (song, patterns) = song_and_patterns();
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert!(tracks[1].notes.is_empty());
}

#[test]
fn full_song_tempo_and_loop_markers_on_the_conductor() {
    let (mut song, patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    song.glob.tempo = 176_000;
    song.glob.loop_on = 1;
    song.glob.loop_start = 0;
    song.glob.loop_end = 235 * 768;
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(tracks[0].tempo, Some(340909));
    assert_eq!(
        tracks[0].markers,
        [
            (0, "loop start".to_string()),
            (235 * 768, "loop end".to_string())
        ]
    );
}

#[test]
fn full_song_range_is_the_whole_arrangement_not_the_loop() {
    let (mut song, mut patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    song.glob.loop_on = 1;
    song.glob.loop_end = 235 * 768;
    patterns[0][..LEN_303].copy_from_slice(&pattern_303_note(12));
    // a mixer event at bar 380, past the loop end (235 bars)
    song.tracks[0].events.push(rbs::Event {
        pos: 380 * 32,
        ctrl: 6,
        value: 90,
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    // the last bar's note still plays, and the late CC is in the file
    assert!(
        tracks[1]
            .notes
            .contains(&n(380 * 768, 380 * 768 + 24, 48, 80)),
        "last bar {:?}",
        tracks[1].notes.last()
    );
    assert!(
        tracks[6].ccs.contains(&(380 * 768, 15, 11, 90)),
        "late CC {:?}",
        tracks[6].ccs.last()
    );
}

#[test]
fn full_song_mixer_routing_travels_as_toggle_notes() {
    let (mut song, patterns) = song_and_patterns();
    // 303-2 dist on, PCF on channel 1, the master compressor on, the delay on
    song.mixer.channels[1].dist = 1;
    song.mixer.pcf_id = 2;
    song.mixer.comp_id = 1;
    song.delay.values[0] = 1;
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    let master = &tracks[6];
    assert_eq!(
        master.notes,
        [
            n(0, 24, 75, 127),
            n(0, 24, 83, 127),
            n(0, 24, 84, 127),
            n(0, 24, 94, 127),
        ]
    );
    assert!(master.channels.iter().all(|&c| c == 15));
}

#[test]
fn full_song_mixer_routing_toggles_follow_trak_events() {
    let (mut song, patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    // channel 0 dist on at bar 1, off at bar 2
    song.tracks[0].events.push(rbs::Event {
        pos: 32,
        ctrl: 9,
        value: 1,
    });
    song.tracks[0].events.push(rbs::Event {
        pos: 64,
        ctrl: 9,
        value: 0,
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(
        tracks[6].notes,
        [n(768, 792, 79, 127), n(1536, 1560, 79, 127)]
    );
}

#[test]
fn full_song_909_flam_is_a_grace_note_after_the_hit() {
    let (mut song, mut patterns) = song_and_patterns();
    song.tr909.params[29] = 64; // flam interval: d = 64 * 140000 / 700000 = 12
    // step 0: BD low flam; step 1: SD high flam
    let mut steps = [[0u8; 12]; 16];
    steps[0][tr909::BD] = 3;
    steps[1][tr909::SD] = 4;
    patterns[3][..LEN_DRUM].copy_from_slice(&pattern_drums(false, &steps));
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert_eq!(
        tracks[4].notes,
        [
            n(0, 24, 36, 40),
            n(13, 37, 36, 4),
            n(48, 72, 38, 80),
            n(61, 85, 38, 52),
        ]
    );
}

#[test]
fn full_song_events_past_pos_32000_are_dropped() {
    let (mut song, patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    song.tracks[1].events.push(rbs::Event {
        pos: 31999,
        ctrl: 3,
        value: 100,
    });
    song.tracks[1].events.push(rbs::Event {
        pos: 32000,
        ctrl: 3,
        value: 50,
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    assert!(
        tracks[1].ccs.contains(&(31999 * 24, 15, 25, 100)),
        "kept {:?}",
        tracks[1].ccs.last()
    );
    assert!(
        !tracks[1].ccs.iter().any(|&(t, _, _, _)| t >= 32000 * 24),
        "dropped {:?}",
        tracks[1].ccs.last()
    );
}

#[test]
fn full_song_old808_tom_tuning() {
    let (mut song, patterns) = song_and_patterns();
    song.glob.song_mode = 1;
    song.head.minor = 1; // 4.1: the tom tunings are v/2 + 32
    song.tr808.params[10] = 100; // low tom tuning: 100/2 + 32 = 82
    song.tracks[3].events.push(rbs::Event {
        pos: 32,
        ctrl: 10,
        value: 190, // 190/2 + 32 = 127, kept
    });
    song.tracks[3].events.push(rbs::Event {
        pos: 64,
        ctrl: 10,
        value: 200, // 200/2 + 32 = 132, dropped
    });
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: 15,
        only: None,
    };
    let (_, tracks) = parse1(&full_song(&f));
    let t808 = &tracks[3];
    assert!(t808.ccs.contains(&(0, 15, 45, 82)), "tuned {:?}", t808.ccs);
    assert!(
        t808.ccs.contains(&(768, 15, 45, 127)),
        "tuned event {:?}",
        t808.ccs
    );
    assert!(
        !t808.ccs.iter().any(|&(t, _, _, _)| t == 1536),
        "out of range dropped {:?}",
        t808.ccs
    );
}

/// A 1.x song with a valid sysex block (the "TinY" tag the loader requires), no events.
fn song1x_minimal() -> rbs::rb1x::Song1x {
    let mut b = Box::new([0u8; rbs::rb1x::BLOCK_LEN]);
    b[5..9].copy_from_slice(b"TinY");
    rbs::rb1x::Song1x {
        format: 1,
        division: 96,
        tracks: vec![
            vec![],
            vec![rbs::rb1x::Event {
                time: 0,
                kind: rbs::rb1x::Kind::Sysex(rbs::rb1x::Block(b).encode()),
            }],
        ],
        version: (2, 0),
    }
}

#[test]
fn song_of_1x_maps_the_engine_song_without_remapping_the_808_toms() {
    let (mut song, _patterns) = song_and_patterns();
    song.glob.tempo = 120_000;
    song.glob.shuffle = 48;
    song.tb303[0].params[3] = 90;
    song.tr808.params[13] = 40; // a tom-tuning controller: the 1.x load already halved it
    song.mixer.master = 100;
    song.mixer.channels[2].level = 80;
    song.mixer.channels[2].reverb_send = 9;
    song.delay.values[1] = 5;
    let engine = orb_engine::load::convert(&song).unwrap();
    let out = song_of_1x(&engine, &song1x_minimal());
    assert_eq!(version_key(&out), 0x04_02_00, "the head stays 4.2");
    assert_eq!(out.glob.tempo, 120_000);
    assert_eq!(out.glob.shuffle, 48);
    assert_eq!(out.tb303[0].params[3], 90);
    assert_eq!(out.tr808.params.len(), rbs::TR808_PARAMS.len());
    assert_eq!(
        out.tr808.params[13], 40,
        "no pre-4.2 remap on top of the 1.x load"
    );
    assert_eq!(out.mixer.master, 100);
    assert_eq!(out.mixer.channels[2].level, 80);
    assert_eq!(out.mixer.channels[2].reverb_send, 9);
    assert_eq!(out.delay.values[1], 5);
    assert!(
        out.rfxd.is_none(),
        "the dedicated racks read their defaults"
    );
}
