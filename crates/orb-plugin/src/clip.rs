//! The pattern drag-out's clip (task-203, `docs/plugin.md` section 12, `docs/midi.md` 5.6): one
//! pattern of a section as a Standard MIDI File in the plugin's note mapping, so that the host's
//! MIDI item played back into the plugin in note mode sounds as the pattern.
//!
//! - [`notes`]: the pattern's notes, in engine ticks (192 a quarter note, 48 a step).
//! - [`smf`]: a type-0 file of one track with them, at 192 ticks a quarter note, so a MIDI tick is
//!   an engine tick.
//! - [`write_temp`] and [`sweep`]: the temporary files the drag hands to the host.
//!
//! The 303's notes follow its step machinery (step 0x100253A0, note-on 0x10023CD4, note-off
//! 0x10023C74; `orb_engine::tb303`): the gate opens at a played step and closes 24 ticks later
//! unless the step slides. A step after a sliding one is legato (no new attack, the pitch glides):
//! a note that overlaps the sounding one by [`OVERLAP`] ticks, or the same note made longer when
//! the pitch is the same (a tie). A rest step after a slide is legato too: the original's rest
//! keeps the gate as it is and still moves the pitch (and the accent). Shuffle is baked in: with
//! the pattern's Shuffle on, the steps and the gate's ends move as the engine's shuffled tick
//! moves them (`orb_engine::seq::shuffled`, 0x1001F3D0).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

use orb_engine::{tr808, tr909};

/// The engine's ticks of a step (a 16th note).
pub const STEP: u32 = 48;
/// The ticks of a quarter note: the file's division, so a MIDI tick is an engine tick.
pub const PPQ: u16 = 192;
/// The 303's gate: a step that does not slide closes it this many ticks after it opened
/// (`gate_off = v + 24`, 0x100254D3).
pub const GATE: u32 = 24;
/// How long a legato note overlaps the note before it (the earlier one ends this many ticks
/// after the later one starts): shorter than [`GATE`], so the later note sounds on alone.
pub const OVERLAP: u32 = 12;
/// The length of a drum note (a drum ignores the note-off).
pub const DRUM_LEN: u32 = 24;

/// The 303's key of pattern note 0 (C) with no Up or Down (`docs/midi.md` 5.3).
pub const TB303_C: i32 = 36;
/// The export velocities (`docs/midi.md` 5.6).
pub const VEL_NORMAL: u8 = 80;
pub const VEL_ACCENT: u8 = 127;
/// The 909's, by flam (values 1 and 2, then 3 and 4: `tr909::velocity_band`'s flam slices),
/// then low (value 1 or 3) and high (2 or 4), each without and with AC.
pub const VEL_909: [[[u8; 2]; 2]; 2] = [[[40, 104], [80, 127]], [[4, 98], [52, 114]]];

/// The bytes of one pattern: the shuffle flag, the length, 16 steps.
pub const LEN_303: usize = 2 + 16 * 6;
pub const LEN_DRUM: usize = 2 + 16 * 12;

/// The values the clip takes from the controls besides the pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    /// The shuffle amount (song msg 35 id 20, 0..127): a shuffled step moves `shuffle / 6` ticks.
    pub shuffle: u8,
    /// The 808's shared-slot switches in the order LT/LC, MT/MC, HT/HC, RS/CL, CP/MA
    /// (controllers 11, 14, 17, 19, 21): `true` is the tom, rim shot or clap (a non-zero byte).
    pub switches_808: [bool; 5],
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            shuffle: 0,
            switches_808: [true; 5],
        }
    }
}

/// One note of the clip, in engine ticks from the pattern's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub start: u32,
    pub end: u32,
    pub key: u8,
    pub velocity: u8,
}

/// The section names: in the track name and the file name.
pub const SECTIONS: [&str; 4] = ["303-1", "303-2", "808", "909"];

/// The pattern's name on the panel: bank A..D and button 1..8 (`pattern` 0..31).
pub fn pattern_name(pattern: u8) -> String {
    format!(
        "{}{}",
        (b'A' + (pattern / 8).min(3)) as char,
        pattern % 8 + 1
    )
}

/// The clip file's name: `303-1 A1.mid`, `808 B3.mid`.
pub fn file_name(row: usize, pattern: u8) -> String {
    format!("{} {}.mid", SECTIONS[row.min(3)], pattern_name(pattern))
}

/// The steps a pattern plays: its length byte, 1..16 (a hand-made 0 or more than 16 is cut; the
/// engine would divide by zero or read the next pattern's bytes).
fn steps(pattern: &[u8]) -> u32 {
    pattern.get(1).copied().unwrap_or(16).clamp(1, 16) as u32
}

/// The clip's length in ticks: the pattern's steps.
pub fn length(pattern: &[u8]) -> u32 {
    STEP * steps(pattern)
}

/// The ticks a shuffled step moves: `shuffle / 6` when the pattern's Shuffle is on (the
/// engine's shuffled tick `96*(t/96) + max(0, t%96 - shuffle/6)`, `orb_engine::seq::shuffled`).
fn shift(pattern: &[u8], c: &Controls) -> u32 {
    if pattern.first().copied().unwrap_or(0) != 0 {
        c.shuffle as u32 / 6
    } else {
        0
    }
}

/// When the engine's step `k` starts (the shuffled tick reaches `48k`): the second step of each
/// 8th moves `s` ticks later.
fn step_on(k: u32, s: u32) -> u32 {
    STEP * k + if k % 2 == 1 { s } else { 0 }
}

/// When the 303's gate of step `k` closes (the shuffled tick reaches `48k + 24`): every step's
/// moves `s` ticks later (the shuffled tick lags the tick by `s` in the whole 8th but its start).
fn gate_off(k: u32, s: u32) -> u32 {
    STEP * k + GATE + s
}

/// The notes of `pattern`, the bytes of one pattern of section `row` (0, 1 a 303, 2 the 808, 3
/// the 909), sorted by start.
pub fn notes(row: usize, pattern: &[u8], c: &Controls) -> Vec<Note> {
    let mut v = match row {
        0 | 1 => notes_303(pattern, c),
        2 => notes_drums(pattern, c, key_808, |r, _| {
            if r[tr808::AC] != 0 {
                VEL_ACCENT
            } else {
                VEL_NORMAL
            }
        }),
        _ => notes_drums(
            pattern,
            c,
            |i, _| key_909(i),
            |r, v| {
                // values 1 and 3 are low; 2, 4 and the flam-only 5..255 high; 3 and 4 flam (the
                // flam-only hit has no band: the step's high hit; `docs/midi.md` 5.6)
                let high = !matches!(v, 1 | 3);
                let flam = matches!(v, 3 | 4);
                VEL_909[flam as usize][high as usize][(r[tr909::AC] != 0) as usize]
            },
        ),
    };
    v.sort_by_key(|n| (n.start, n.key));
    v
}

/// One step of a pattern: its bytes, zero past the end.
fn step_bytes<const N: usize>(pattern: &[u8], k: u32) -> [u8; N] {
    let at = 2 + N * k as usize;
    std::array::from_fn(|i| pattern.get(at + i).copied().unwrap_or(0))
}

/// The 303's notes, from its gate (see the module's documentation).
fn notes_303(pattern: &[u8], c: &Controls) -> Vec<Note> {
    let s = shift(pattern, c);
    let len = length(pattern);
    // keys outside 0..127 (only a hand-made note byte gives one) are kept until the end, so the
    // gate stays right, and then dropped
    let mut out: Vec<(Note, bool)> = Vec::new();
    let mut sounding: Option<usize> = None;
    let mut slide = false;
    for k in 0..steps(pattern) {
        let [note, step_slide, accent, up, down, rest] = step_bytes::<6>(pattern, k);
        // 0x10023E61: (int16)(note + 12*up - 12*down)
        let semis = (note as i32 + 12 * up as i32 - 12 * down as i32) as i16 as i32;
        let key = TB303_C + semis;
        let valid = (0..=127).contains(&key);
        let key = key.clamp(0, 127) as u8;
        let velocity = if accent != 0 { VEL_ACCENT } else { VEL_NORMAL };
        let on = step_on(k, s);
        match sounding {
            // legato: the gate is open and the step before slid; a rest moves the pitch too
            Some(i) if slide => {
                if out[i].0.key != key || out[i].1 != valid {
                    out[i].0.end = on + OVERLAP;
                    out.push((
                        Note {
                            start: on,
                            end: len,
                            key,
                            velocity,
                        },
                        valid,
                    ));
                    sounding = Some(out.len() - 1);
                }
            }
            _ => {
                if let Some(i) = sounding {
                    // not reached: a step that does not slide has closed the gate
                    out[i].0.end = on;
                }
                sounding = None;
                // With `slide` set here (a rest that slid, the gate closed), the engine opens the
                // gate without a new attack and glides from the rest's pitch, which never
                // sounded; note mode cannot (a note with nothing held attacks), so the clip
                // writes an attacking note: a limit of the clip (`docs/midi.md` 5.6).
                if rest == 0 {
                    out.push((
                        Note {
                            start: on,
                            end: len,
                            key,
                            velocity,
                        },
                        valid,
                    ));
                    sounding = Some(out.len() - 1);
                }
            }
        }
        slide = step_slide != 0;
        if !slide && let Some(i) = sounding.take() {
            out[i].0.end = gate_off(k, s).min(len);
        }
    }
    // a slide out of the last step goes into the next loop's first step: the note ends with the
    // clip (it stays at `len`)
    out.into_iter().filter(|n| n.1).map(|n| n.0).collect()
}

/// The 808's key of instrument column `i` with the shared slots' switches (`docs/midi.md` 5.4).
fn key_808(i: usize, c: &Controls) -> Option<u8> {
    let sw = |n: usize, first: u8, second: u8| {
        if c.switches_808[n] { first } else { second }
    };
    Some(match i {
        tr808::BD => 36,
        tr808::SD => 38,
        tr808::LT => sw(0, 43, 64),
        tr808::MT => sw(1, 47, 63),
        tr808::HT => sw(2, 50, 62),
        tr808::RS => sw(3, 37, 75),
        tr808::CP => sw(4, 39, 70),
        tr808::CB => 56,
        tr808::CY => 49,
        tr808::OH => 46,
        tr808::CH => 42,
        _ => return None,
    })
}

/// The 909's key of instrument column `i` (`docs/midi.md` 5.4).
fn key_909(i: usize) -> Option<u8> {
    Some(match i {
        tr909::BD => 36,
        tr909::SD => 38,
        tr909::LT => 43,
        tr909::MT => 47,
        tr909::HT => 50,
        tr909::RS => 37,
        tr909::CP => 39,
        tr909::CH => 42,
        tr909::OH => 46,
        tr909::CC => 49,
        tr909::RC => 51,
        _ => return None,
    })
}

/// A drum machine's notes: every non-zero instrument byte of a step is a hit at the step's start.
fn notes_drums(
    pattern: &[u8],
    c: &Controls,
    key: impl Fn(usize, &Controls) -> Option<u8>,
    velocity: impl Fn(&[u8; 12], u8) -> u8,
) -> Vec<Note> {
    let s = shift(pattern, c);
    let mut out = Vec::new();
    for k in 0..steps(pattern) {
        let row = step_bytes::<12>(pattern, k);
        let start = step_on(k, s);
        for (i, &v) in row.iter().enumerate().skip(1) {
            if v == 0 {
                continue;
            }
            if let Some(key) = key(i, c) {
                out.push(Note {
                    start,
                    end: start + DRUM_LEN,
                    key,
                    velocity: velocity(&row, v),
                });
            }
        }
    }
    out
}

/// A variable-length quantity of a Standard MIDI File.
fn vlq(out: &mut Vec<u8>, mut v: u32) {
    let mut b = [0u8; 5];
    let mut n = 0;
    loop {
        b[n] = (v & 0x7F) as u8;
        n += 1;
        v >>= 7;
        if v == 0 {
            break;
        }
    }
    for i in (0..n).rev() {
        out.push(b[i] | if i > 0 { 0x80 } else { 0 });
    }
}

/// A type-1 Standard MIDI File of `notes` on MIDI channel `channel` (0-based), named `name`, that
/// ends at tick `length`: 192 ticks a quarter note, a 4/4 time signature, no tempo (the host's
/// tempo plays it). At one tick note-offs come before note-ons.
pub fn smf(channel: u8, name: &str, notes: &[Note], length: u32) -> Vec<u8> {
    // (tick, order, bytes): order 0 the meta events, 1 note-offs, 2 note-ons
    let mut ev: Vec<(u32, u8, [u8; 3])> = Vec::new();
    for n in notes {
        ev.push((
            n.start,
            2,
            [0x90 | (channel & 15), n.key & 127, n.velocity.clamp(1, 127)],
        ));
        ev.push((
            n.end.max(n.start + 1),
            1,
            [0x80 | (channel & 15), n.key & 127, 0],
        ));
    }
    ev.sort_by_key(|e| (e.0, e.1));
    let mut t = Vec::new();
    // the track's name
    t.extend([0x00, 0xFF, 0x03]);
    vlq(&mut t, name.len() as u32);
    t.extend(name.as_bytes());
    // 4/4, 24 clocks a click, 8 32nds a quarter
    t.extend([0x00, 0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08]);
    let mut now = 0;
    for (tick, _, b) in ev {
        vlq(&mut t, tick - now);
        now = tick;
        t.extend(b);
    }
    vlq(&mut t, length.max(now) - now);
    t.extend([0xFF, 0x2F, 0x00]);
    let mut f = Vec::with_capacity(22 + t.len());
    f.extend(b"MThd");
    f.extend(6u32.to_be_bytes());
    f.extend(0u16.to_be_bytes());
    f.extend(1u16.to_be_bytes());
    f.extend(PPQ.to_be_bytes());
    f.extend(b"MTrk");
    f.extend((t.len() as u32).to_be_bytes());
    f.extend(t);
    f
}

// --- The full-song export (the "Converter para MIDI" button, suite plan §6.1) ---

/// The 3-M4T1C's note of lane `i` (0..11): C1..A#1 (suite plan §3.2).
pub const SAMPLER_C: u8 = 36;

/// One track of the full-song export.
pub struct FullTrack {
    pub name: String,
    /// The MIDI channel (0-based) of the track's notes.
    pub channel: u8,
    pub notes: Vec<Note>,
    /// (tick, CC, value): the CCs ride the remote channel, not `channel`.
    pub ccs: Vec<(u32, u8, u8)>,
}

/// What the full-song export needs, besides the song file itself.
pub struct FullSong<'a> {
    /// The song file, parsed (its arrangement, globals, device parameters, effects, RFXD, SMPL).
    pub song: &'a rbs::Song,
    /// The four sections' pattern arrays as edited (32 patterns each).
    pub patterns: &'a [Vec<u8>; 4],
    /// The sampler's pattern bank (32 x 194 bytes, 909 form), as edited.
    pub sampler_patterns: &'a [u8],
    /// The sampler's selected pattern.
    pub sampler_pattern: u8,
    /// The MIDI channel (0-based) the Standard Mapping listens on: the CCs go on it.
    pub remote_channel: u8,
}

/// The file name of the full-song export.
pub const FULL_FILE_NAME: &str = "Reborn-338-full.mid";

/// A switch's CC value: on at 64 and above, as the Standard Mapping reads it.
fn cc_switch(v: u8) -> u8 {
    if v >= 64 { 127 } else { 0 }
}

/// A plate value 0..1000 as a CC value 0..127.
fn cc_plate(v: u16) -> u8 {
    ((v as u32 * 127 + 500) / 1000).min(127) as u8
}

/// The delay's steps 1..32 as CC 100's value, the inverse of the input's `32 * v / 128 + 1`.
fn cc_delay_steps(steps: u8) -> u8 {
    steps.saturating_sub(1).saturating_mul(4).min(124)
}

/// The section's selected pattern as the song file holds it (controller 1).
fn selected_pattern(song: &rbs::Song, row: usize) -> u8 {
    match row {
        0 => song.tb303[0].params[1],
        1 => song.tb303[1].params[1],
        2 => song.tr808.params.get(1).copied().unwrap_or(0),
        _ => song.tr909.params.get(1).copied().unwrap_or(0),
    }
}

/// The song's bars: 1 in pattern mode; in song mode to the loop end, else to the last
/// pattern event, rounded up to the next bar.
fn bar_count(song: &rbs::Song) -> u32 {
    use orb_engine::song::TICKS_PER_BAR;
    if song.glob.song_mode == 0 {
        return 1;
    }
    if song.glob.loop_on != 0 && song.glob.loop_end > song.glob.loop_start {
        // the engine ends the song past bar 999 (`seq::SONG_END`); a hand-made loop end
        // past it would export millions of bars, so the count is capped there
        return (song.glob.loop_end / TICKS_PER_BAR).min(1000).max(1);
    }
    let mut last = 0u32;
    for t in song.tracks.iter().skip(1).take(4) {
        for e in &t.events {
            last = last.max(e.pos * 24);
        }
    }
    (last / TICKS_PER_BAR + 1).min(1000).max(1)
}

/// The pattern each section plays in each bar: the last pattern-select event (controller 1)
/// at or before the bar's start, else the selected pattern as loaded.
fn arrangement(song: &rbs::Song) -> Vec<[u8; 4]> {
    let bars = bar_count(song);
    let mut out = Vec::with_capacity(bars as usize);
    for b in 0..bars {
        let start = b * 32; // the bar's start in 32nd notes
        let mut pats = [0u8; 4];
        for r in 0..4 {
            let mut p = selected_pattern(song, r);
            let mut events: Vec<&rbs::Event> = song.tracks[1 + r].events.iter().collect();
            events.sort_by_key(|e| e.pos);
            for e in events {
                if e.ctrl == 1 && e.pos <= start {
                    p = e.value;
                }
            }
            pats[r] = p;
        }
        out.push(pats);
    }
    out
}

/// The 909's velocity of a step's value `v` with the AC column `row` (`docs/midi.md` 5.6),
/// shared by the 909 and the sampler (the sampler plays its lanes in 909 form).
fn velocity_909(row: &[u8; 12], v: u8) -> u8 {
    let high = !matches!(v, 1 | 3);
    let flam = matches!(v, 3 | 4);
    VEL_909[flam as usize][high as usize][(row[tr909::AC] != 0) as usize]
}

/// A pattern's notes tiled across one bar: a pattern shorter than 16 steps loops inside the
/// bar, as the engine loops it.
fn tiled_notes(row: usize, pattern: &[u8], c: &Controls, bar_start: u32) -> Vec<Note> {
    use orb_engine::song::TICKS_PER_BAR;
    let len = length(pattern);
    let base = notes(row, pattern, c);
    let mut out = Vec::new();
    let mut off = 0;
    while off < TICKS_PER_BAR {
        for n in &base {
            let s = bar_start + off + n.start;
            if s < bar_start + TICKS_PER_BAR {
                out.push(Note {
                    start: s,
                    end: (bar_start + off + n.end).min(bar_start + TICKS_PER_BAR),
                    key: n.key,
                    velocity: n.velocity,
                });
            }
        }
        off += len;
    }
    out.sort_by_key(|n| (n.start, n.key));
    out
}

/// The sampler's notes of one pattern: its lanes on 36..46, velocities as the 909's.
fn sampler_notes(pattern: &[u8], c: &Controls, bar_start: u32) -> Vec<Note> {
    use orb_engine::song::TICKS_PER_BAR;
    let len = length(pattern);
    let base = notes_drums(
        pattern,
        c,
        |i, _| Some(SAMPLER_C + (i - 1) as u8),
        velocity_909,
    );
    let mut out = Vec::new();
    let mut off = 0;
    while off < TICKS_PER_BAR {
        for n in &base {
            let s = bar_start + off + n.start;
            if s < bar_start + TICKS_PER_BAR {
                out.push(Note {
                    start: s,
                    end: (bar_start + off + n.end).min(bar_start + TICKS_PER_BAR),
                    key: n.key,
                    velocity: n.velocity,
                });
            }
        }
        off += len;
    }
    out.sort_by_key(|n| (n.start, n.key));
    out
}

/// The dedicated rack of fixed instrument `row` (0..3) as the song holds it, else the engine's
/// default (every effect off).
fn dedicated_of(song: &rbs::Song, row: usize) -> orb_engine::studio::DedicatedFxSettings {
    use orb_engine::studio::DedicatedFxSettings;
    let fx = song
        .rfxd
        .as_ref()
        .and_then(|r| r.entries.iter().find(|e| e.owner as usize == row))
        .map(|e| e.fx);
    match fx {
        Some(fx) => DedicatedFxSettings::from(&fx),
        None => DedicatedFxSettings::default(),
    }
}

/// The CC lanes of one fixed instrument's track at tick 0: its mixer channel, its device
/// parameters (the Standard Mapping's CCs) and its dedicated rack's four knobs (the Reborn
/// extension CCs, `docs/midi.md` §5).
fn instrument_ccs(song: &rbs::Song, row: usize) -> Vec<(u32, u8, u8)> {
    use orb_engine::studio::DedicatedKnob as K;
    let mut out = Vec::new();
    let ch = &song.mixer.channels[row];
    let base = 11 + 3 * row as u8;
    out.push((0, base, ch.level));
    out.push((0, base + 1, ch.pan));
    out.push((0, base + 2, ch.delay_send));
    match row {
        0 | 1 => {
            let p = &song.tb303[row].params;
            let cc = 23 + 7 * row as u8;
            out.push((0, cc, cc_switch(p[8])));
            for k in 0..6 {
                out.push((0, cc + 1 + k as u8, p[2 + k]));
            }
        }
        2 => {
            for ctrl in 2..=28u8 {
                let v = song.tr808.params.get(ctrl as usize).copied().unwrap_or(0);
                let v = if [11, 14, 17, 19, 21].contains(&ctrl) {
                    cc_switch(v)
                } else {
                    v
                };
                out.push((0, ctrl + 35, v));
            }
        }
        _ => {
            for ctrl in 2..=29u8 {
                let v = song.tr909.params.get(ctrl as usize).copied().unwrap_or(0);
                let cc = match ctrl {
                    20 => 84,
                    21 => 85,
                    22 => 83,
                    _ => ctrl + 63,
                };
                out.push((0, cc, v));
            }
        }
    }
    let dedicated = dedicated_of(song, row);
    for (k, knob) in [K::PcfFreq, K::PcfAmt, K::DelayFeedback, K::DistAmount]
        .iter()
        .enumerate()
    {
        let cc = orb_player::midi::DEDICATED_CC[row][k];
        out.push((0, cc, (dedicated.knob(*knob) * 127.0).round() as u8));
    }
    out
}

/// The Master track's CC lanes at tick 0: the Master level, the Master FX (the Standard
/// Mapping's CC 94..107) and the shuffle (CC 108). The mixer's CompId/PcfId and the channels'
/// on/dist switches have no CC in the mapping, so they are not exported (see `docs/midi.md`
/// §5).
fn master_ccs(song: &rbs::Song) -> Vec<(u32, u8, u8)> {
    let at = |p: &rbs::Params, ctrl: usize| p.values.get(ctrl).copied().unwrap_or(0);
    vec![
        (0, 7, song.mixer.master),
        (0, 94, at(&song.pcf, 4).min(54)),
        (0, 95, cc_switch(at(&song.pcf, 6))),
        (0, 96, at(&song.pcf, 1)),
        (0, 97, at(&song.pcf, 2)),
        (0, 98, at(&song.pcf, 3)),
        (0, 99, at(&song.pcf, 5)),
        (0, 100, cc_delay_steps(at(&song.delay, 1))),
        (0, 101, cc_switch(at(&song.delay, 2))),
        (0, 102, at(&song.delay, 4)),
        (0, 103, at(&song.delay, 3)),
        (0, 104, at(&song.dist, 2)),
        (0, 105, at(&song.dist, 1)),
        (0, 106, at(&song.comp, 1)),
        (0, 107, at(&song.comp, 2)),
        (0, 108, song.glob.shuffle),
    ]
}

/// A type-1 Standard MIDI File of `tracks` (one track per instrument, plus the Master): 192
/// ticks a quarter note, a 4/4 time signature, no tempo (the host's tempo plays it). The notes
/// ride their track's channel, the CCs the remote channel. At one tick note-offs come before
/// CCs, CCs before note-ons.
pub fn smf1(tracks: &[FullTrack], remote_channel: u8) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend(b"MThd");
    f.extend(6u32.to_be_bytes());
    f.extend(1u16.to_be_bytes());
    f.extend((tracks.len() as u16).to_be_bytes());
    f.extend(PPQ.to_be_bytes());
    for t in tracks {
        // (tick, order, bytes): order 0 the meta events, 1 note-offs, 2 CCs, 3 note-ons
        let mut ev: Vec<(u32, u8, Vec<u8>)> = Vec::new();
        for n in &t.notes {
            ev.push((
                n.start,
                3,
                vec![
                    0x90 | (t.channel & 15),
                    n.key & 127,
                    n.velocity.clamp(1, 127),
                ],
            ));
            ev.push((
                n.end.max(n.start + 1),
                1,
                vec![0x80 | (t.channel & 15), n.key & 127, 0],
            ));
        }
        for &(tick, cc, v) in &t.ccs {
            ev.push((tick, 2, vec![0xB0 | (remote_channel & 15), cc, v & 127]));
        }
        ev.sort_by_key(|e| (e.0, e.1));
        let mut tr = Vec::new();
        tr.extend([0x00, 0xFF, 0x03]);
        vlq(&mut tr, t.name.len() as u32);
        tr.extend(t.name.as_bytes());
        tr.extend([0x00, 0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08]);
        let mut now = 0;
        let mut end = 0u32;
        for (tick, _, b) in ev {
            vlq(&mut tr, tick - now);
            now = tick;
            end = end.max(tick);
            tr.extend(b);
        }
        vlq(&mut tr, end.max(now) - now);
        tr.extend([0xFF, 0x2F, 0x00]);
        f.extend(b"MTrk");
        f.extend((tr.len() as u32).to_be_bytes());
        f.extend(tr);
    }
    f
}

/// The whole song as a type-1 file (the "Converter para MIDI" button): in song mode the
/// arrangement walked bar by bar, in pattern mode the selected patterns once; one track per
/// instrument (303-1, 303-2, 808, 909, 3-M4T1C) plus the Master track with the CC lanes. The
/// sampler has no arrangement track in the song file, so its selected pattern loops over the
/// song's bars. What does NOT travel: the kits/mods, the dedicated racks' enabled flags and
/// the mixer routing (they have no CC in the mapping) — only the knobs' values, as CCs; the
/// live performance's movements need the automation recorder (Decide D9), so only the song's
/// static values are exported.
pub fn full_song(f: &FullSong) -> Vec<u8> {
    use orb_engine::song::TICKS_PER_BAR;
    let c = Controls {
        shuffle: f.song.glob.shuffle,
        switches_808: [11, 14, 17, 19, 21]
            .map(|ctrl| f.song.tr808.params.get(ctrl).copied().unwrap_or(0) != 0),
    };
    let bars = arrangement(f.song);
    let mut tracks: Vec<FullTrack> = Vec::with_capacity(6);
    for row in 0..4 {
        let len = if row < 2 { LEN_303 } else { LEN_DRUM };
        let mut notes = Vec::new();
        for (b, pats) in bars.iter().enumerate() {
            let p = pats[row] as usize;
            let bytes = f.patterns[row].get(p * len..(p + 1) * len).unwrap_or(&[]);
            notes.extend(tiled_notes(row, bytes, &c, b as u32 * TICKS_PER_BAR));
        }
        tracks.push(FullTrack {
            name: SECTIONS[row].to_string(),
            channel: row as u8,
            notes,
            ccs: instrument_ccs(f.song, row),
        });
    }
    let mut notes = Vec::new();
    for b in 0..bars.len() {
        let p = f.sampler_pattern as usize;
        let bytes = f
            .sampler_patterns
            .get(p * LEN_DRUM..(p + 1) * LEN_DRUM)
            .unwrap_or(&[]);
        notes.extend(sampler_notes(bytes, &c, b as u32 * TICKS_PER_BAR));
    }
    tracks.push(FullTrack {
        name: "3-M4T1C".to_string(),
        channel: 4,
        notes,
        ccs: Vec::new(),
    });
    tracks.push(FullTrack {
        name: "Master".to_string(),
        channel: f.remote_channel,
        notes: Vec::new(),
        ccs: master_ccs(f.song),
    });
    smf1(&tracks, f.remote_channel)
}

/// The clip of pattern `pattern` (0..31) of section `row`, whose bytes are `bytes`: a Standard
/// MIDI File on the section's channel (1..4).
pub fn clip(row: usize, pattern: u8, bytes: &[u8], c: &Controls) -> Vec<u8> {
    let row = row.min(3);
    let name = format!("{} {}", SECTIONS[row], pattern_name(pattern));
    smf(row as u8, &name, &notes(row, bytes, c), length(bytes))
}

/// The folder of the clips: `OpenRB-338/clips` in the temporary folder.
pub fn clips_dir() -> PathBuf {
    std::env::temp_dir().join("OpenRB-338").join("clips")
}

/// How long a clip's file is kept at least: the host reads it at the drop, a few seconds at most.
pub const KEEP: Duration = Duration::from_secs(600);

/// Writes a clip into a new folder of its own in `base` (so that its name is the clip's), after
/// sweeping `base` ([`sweep`]); returns the file's path.
pub fn write_temp(base: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    static N: AtomicU32 = AtomicU32::new(0);
    sweep(base, KEEP);
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = base.join(format!("{}-{stamp}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    std::fs::write(&path, bytes)?;
    Ok(path)
}

/// Removes the clip folders of `base` older than `keep` (by their time of change), of any
/// process: a folder whose host still holds its file open (Windows) stays for the next sweep.
pub fn sweep(base: &Path, keep: Duration) {
    let Ok(dir) = std::fs::read_dir(base) else {
        return;
    };
    let now = SystemTime::now();
    for e in dir.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age >= keep);
        if old && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

#[cfg(test)]
mod tests;
