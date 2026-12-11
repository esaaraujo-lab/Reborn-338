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

/// One track of the full-song export.
pub struct FullTrack {
    pub name: String,
    /// The MIDI channel (0-based) of the track's notes.
    pub channel: u8,
    pub notes: Vec<Note>,
    /// (tick, CC, value): the CCs ride the remote channel, not `channel`.
    pub ccs: Vec<(u32, u8, u8)>,
    /// A Set Tempo meta at tick 0 (microseconds per quarter note), on the conductor track only.
    pub tempo_us: Option<u32>,
    /// (tick, text) Marker metas (0x06).
    pub markers: Vec<(u32, String)>,
}

/// What the full-song export needs, besides the song file itself.
pub struct FullSong<'a> {
    /// The song file, parsed (its arrangement, globals, device parameters, effects, RFXD).
    pub song: &'a rbs::Song,
    /// The four sections' pattern arrays as edited (32 patterns each).
    pub patterns: &'a [Vec<u8>; 4],
    /// The MIDI channel (0-based) the Standard Mapping listens on: the CCs go on it.
    pub remote_channel: u8,
    /// Only this machine's track (the single-machine export, suite plan §6.1): the export
    /// keeps the conductor, this row's track and the Master, so each DAW track holds one
    /// instrument and its own master FX. `None`: the whole song's 7 tracks (the rack).
    pub only: Option<usize>,
}

/// The file version as the engine compares it (`orb_engine::load::Version::key`).
fn version_key(song: &rbs::Song) -> u32 {
    ((song.head.major as u32) << 16) | ((song.head.minor as u32) << 8) | song.head.revision as u32
}

/// The 808 tom tuning of files before 4.2, as the engine plays it
/// (`orb_engine::load::old_tom_tune`): `v/2 + 32` for the tom-tuning controllers 10, 13, 16.
fn tom_tune(ctrl: u8, value: u8, old808: bool) -> u8 {
    if old808 && matches!(ctrl, 10 | 13 | 16) {
        value / 2 + 32
    } else {
        value
    }
}

/// The range a track's controller accepts (`docs/song_load.md` section 5); an event outside it
/// is dropped by the engine, and the Converter drops it too.
fn ctrl_range(track: usize, ctrl: u8) -> Option<(u8, u8)> {
    match track {
        0 => match ctrl {
            1 => Some((0, 5)),
            2 => Some((0, 4)),
            6..=29 => {
                let k = (ctrl - 6) % 6;
                if k == 3 {
                    Some((0, 1))
                } else if k < 3 {
                    Some((0, 127))
                } else {
                    None
                }
            }
            _ => None,
        },
        1 | 2 => match ctrl {
            0 => Some((0, 1)),
            1 => Some((0, 31)),
            2..=7 => Some((0, 127)),
            8 => Some((0, 1)),
            _ => None,
        },
        3 => match ctrl {
            0 => Some((0, 1)),
            1 => Some((0, 31)),
            2..=28 => Some((0, 127)),
            _ => None,
        },
        4 => match ctrl {
            0 => Some((0, 1)),
            1 => Some((0, 31)),
            2..=29 => Some((0, 127)),
            _ => None,
        },
        5 => match ctrl {
            0 => Some((0, 1)),
            1 => Some((1, 32)),
            2 => Some((0, 1)),
            3 | 4 => Some((0, 127)),
            _ => None,
        },
        6 => match ctrl {
            0 => Some((0, 1)),
            1 | 2 => Some((0, 127)),
            _ => None,
        },
        7 => match ctrl {
            0 => Some((0, 1)),
            1..=5 => Some((0, 127)),
            6 => Some((0, 1)),
            _ => None,
        },
        8 => match ctrl {
            0 => Some((0, 1)),
            1 | 2 => Some((0, 127)),
            _ => None,
        },
        _ => None,
    }
}

/// The 4.0 mixer track's controller remap (`orb_engine::load::Mixer40`, `docs/song_load.md`
/// 5.1): the old 8-per-channel numbering to the current one, with the flag-to-id state (a flag
/// off at or before the last flag on of its group is dropped, as the engine drops it).
struct Mixer40 {
    comp_last: i32,
    pcf_last: i32,
}

impl Mixer40 {
    fn convert(&mut self, tick: u32, ctrl: u8, value: u8) -> (u8, u8, bool) {
        let tick = tick as i32;
        let flag = |last: &mut i32, new_ctrl: u8, id: u8| {
            if value != 0 {
                *last = tick;
                (new_ctrl, id, true)
            } else if tick > *last {
                *last = tick;
                (new_ctrl, 0, true)
            } else {
                (new_ctrl, value, false)
            }
        };
        match ctrl {
            1 => flag(&mut self.comp_last, 1, 1),
            10 | 18 | 26 | 34 => flag(&mut self.comp_last, 1, (ctrl - 10) / 8 + 2),
            9 | 17 | 25 | 33 => flag(&mut self.pcf_last, 2, (ctrl - 9) / 8 + 1),
            4..=8 | 12..=16 | 20..=24 | 28..=32 => {
                let (c, k) = ((ctrl - 4) / 8, (ctrl - 4) % 8);
                (5 + 6 * c + k, value, true)
            }
            _ => (ctrl, value, true),
        }
    }
}

/// One track's events as the engine plays them, in tick order: (tick, controller, value). The
/// position is in 32nd notes (tick = pos * 24); only pos < 32000 survives (tick < 768000, the
/// engine's only discard, `docs/song_load.md` section 5 — events past the loop end are kept).
/// The 4.0 mixer remap and the pre-4.2 808 tom tuning are applied, then the range check drops
/// what the engine drops.
fn track_ticks(song: &rbs::Song, track: usize) -> Vec<(u32, u8, u8)> {
    let old808 = version_key(song) < 0x04_02_00;
    let is40 = version_key(song) == 0x04_00_00;
    let mut mixer40 = Mixer40 {
        comp_last: 0,
        pcf_last: 0,
    };
    let mut out = Vec::new();
    for e in &song.tracks[track].events {
        if e.pos >= 32000 {
            continue;
        }
        let tick = e.pos * 24;
        let (ctrl, mut value, mut keep) = if track == 0 && is40 {
            mixer40.convert(tick, e.ctrl, e.value)
        } else {
            (e.ctrl, e.value, true)
        };
        if track == 3 {
            value = tom_tune(ctrl, value, old808);
        }
        match ctrl_range(track, ctrl) {
            Some((lo, hi)) if (lo..=hi).contains(&value) => {}
            _ => keep = false,
        }
        if keep {
            out.push((tick, ctrl, value));
        }
    }
    out
}

/// The value of controller `ctrl` of `events` (tick order) at `tick`, else `devl` (the chunk's
/// static value): the last event at or before the tick wins. The tick-0 state is the last event
/// at tick 0, else the static value — in song mode the TRAK wins over the DEVL.
fn value_at(events: &[(u32, u8, u8)], ctrl: u8, tick: u32, devl: u8) -> u8 {
    let mut v = devl;
    for &(t, c, val) in events {
        if t > tick {
            break;
        }
        if c == ctrl {
            v = val;
        }
    }
    v
}

/// The file name of the full-song export.
pub const FULL_FILE_NAME: &str = "Reborn-338-full.mid";

/// A switch's CC value: on at 64 and above, as the Standard Mapping reads it.
fn cc_switch(v: u8) -> u8 {
    if v >= 64 { 127 } else { 0 }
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

/// The song's bars: 1 in pattern mode; in song mode to the end of the bar of the last event of
/// any of the 9 tracks (the arrangement's whole extent — the loop is not the range). With no
/// event past tick 0 the loop, if on, else one bar. Capped at 1000 bars (`seq::SONG_END`).
fn bar_count(timelines: &[Vec<(u32, u8, u8)>; 9], song: &rbs::Song) -> u32 {
    use orb_engine::song::TICKS_PER_BAR;
    if song.glob.song_mode == 0 {
        return 1;
    }
    let last = timelines
        .iter()
        .flatten()
        .map(|&(tick, _, _)| tick)
        .max()
        .unwrap_or(0);
    if last == 0 {
        if song.glob.loop_on != 0 && song.glob.loop_end > song.glob.loop_start {
            return (song.glob.loop_end / TICKS_PER_BAR).clamp(1, 1000);
        }
        return 1;
    }
    (last / TICKS_PER_BAR + 1).clamp(1, 1000)
}

/// The pattern each section plays in each bar: the last pattern-select event (controller 1) at
/// or before the bar's start, else the selected pattern as loaded (which the tick-0 event
/// overrides, as the walk consumes it at bar 0).
fn arrangement(timelines: &[Vec<(u32, u8, u8)>; 9], bars: u32, song: &rbs::Song) -> Vec<[u8; 4]> {
    use orb_engine::song::TICKS_PER_BAR;
    let mut out = Vec::with_capacity(bars as usize);
    let mut cur = [0u8; 4];
    let mut idx = [0usize; 4];
    for (r, c) in cur.iter_mut().enumerate() {
        *c = selected_pattern(song, r);
    }
    for b in 0..bars {
        let start = b * TICKS_PER_BAR;
        for r in 0..4 {
            let evs = &timelines[1 + r];
            while idx[r] < evs.len() {
                let (tick, ctrl, value) = evs[idx[r]];
                if tick > start {
                    break;
                }
                if ctrl == 1 {
                    cur[r] = value;
                }
                idx[r] += 1;
            }
        }
        out.push(cur);
    }
    out
}

/// One bar of a pattern: the pattern's steps repeated to fill the bar's 16 steps (the engine's
/// period 48*len: bar step k plays pattern step k mod L, `tb303::step`). A length of 0 plays
/// nothing (the engine skips the step, OB-27), so the bar is all rests.
fn bar_pattern(pattern: &[u8], step: usize, rest: &[u8]) -> Vec<u8> {
    let shuffle = pattern.first().copied().unwrap_or(0);
    let raw = pattern.get(1).copied().unwrap_or(16) as usize;
    let mut out = vec![shuffle, 16];
    if raw == 0 {
        for _ in 0..16 {
            out.extend_from_slice(rest);
        }
        return out;
    }
    let len = raw.min(16);
    for k in 0..16 {
        let at = 2 + step * (k % len);
        for i in 0..step {
            out.push(pattern.get(at + i).copied().unwrap_or(0));
        }
    }
    out
}

/// One bar's notes of section `row`: the pattern repeated to fill the bar, at `bar_start`.
fn bar_notes(row: usize, pattern: &[u8], c: &Controls, bar_start: u32) -> Vec<Note> {
    let (step, rest): (usize, &[u8]) = if row < 2 {
        (6, &[0, 0, 0, 0, 0, 1])
    } else {
        (12, &[0; 12])
    };
    let bar = bar_pattern(pattern, step, rest);
    notes(row, &bar, c)
        .into_iter()
        .map(|mut n| {
            n.start += bar_start;
            n.end += bar_start;
            n
        })
        .collect()
}

/// The 909's notes of one bar, with the flam's second hit as a grace note after the main hit:
/// the engine's flam pass (`tr909::note_flams`) fires the second hit `d + 1` ticks after the
/// step, `d = flam_interval * tempo / 700000` (the flam interval in force at the bar's start,
/// `tempo` the song's BPM * 1000). The main hit keeps the non-flam band's velocity, the grace
/// hit the flam band's (`VEL_909`).
fn bar_notes_909(
    pattern: &[u8],
    c: &Controls,
    flam_interval: u8,
    tempo: u32,
    bar_start: u32,
) -> Vec<Note> {
    let bar = bar_pattern(pattern, 12, &[0; 12]);
    let s = shift(&bar, c);
    let d = (flam_interval as i32).wrapping_mul(tempo as i32) / 700_000;
    let mut out = Vec::new();
    for k in 0..steps(&bar) {
        let row = step_bytes::<12>(&bar, k);
        let start = bar_start + step_on(k, s);
        for (i, &v) in row.iter().enumerate().skip(1) {
            if v == 0 {
                continue;
            }
            let Some(key) = key_909(i) else { continue };
            let high = !matches!(v, 1 | 3);
            let flam = matches!(v, 3 | 4);
            let ac = row[tr909::AC] != 0;
            out.push(Note {
                start,
                end: start + DRUM_LEN,
                key,
                velocity: VEL_909[0][high as usize][ac as usize],
            });
            if flam {
                let g = start + (d as u32) + 1;
                out.push(Note {
                    start: g,
                    end: g + DRUM_LEN,
                    key,
                    velocity: VEL_909[1][high as usize][ac as usize],
                });
            }
        }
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

/// A track's CC lane: the initial value (the last event at or before tick 0, else the chunk's
/// static value) at tick 0, then one CC per later event. `devl` lists the mappable controllers
/// with their static values; `map` turns a controller and a value into its CC and converted
/// value, or None for a controller that is not a CC. The values are clamped to 127.
fn cc_lane(
    events: &[(u32, u8, u8)],
    devl: &[(u8, u8)],
    map: impl Fn(u8, u8) -> Option<(u8, u8)>,
) -> Vec<(u32, u8, u8)> {
    let mut out = Vec::new();
    for &(ctrl, d) in devl {
        let Some((cc, _)) = map(ctrl, d) else {
            continue;
        };
        let init = value_at(events, ctrl, 0, d);
        let Some((_, v)) = map(ctrl, init) else {
            continue;
        };
        out.push((0, cc, v.min(127)));
    }
    for &(tick, ctrl, value) in events {
        if tick == 0 {
            continue;
        }
        let Some((cc, v)) = map(ctrl, value) else {
            continue;
        };
        out.push((tick, cc, v.min(127)));
    }
    out
}

/// A 303's controller to its CC (`docs/standard_midi_mapping.md` 2.2): tune..accent on 24..29
/// (+7 per 303), the waveform switch on 23 (+7).
fn cc_303(row: usize, ctrl: u8, value: u8) -> Option<(u8, u8)> {
    let base = 23 + 7 * row as u8;
    match ctrl {
        2..=7 => Some((base + ctrl - 1, value)),
        8 => Some((base, cc_switch(value))),
        _ => None,
    }
}

/// The 808's controller to its CC (2.3): ctrl + 35, the shared-slot selectors (11, 14, 17, 19,
/// 21) as switches.
fn cc_808(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    if (2..=28).contains(&ctrl) {
        let v = if [11, 14, 17, 19, 21].contains(&ctrl) {
            cc_switch(value)
        } else {
            value
        };
        Some((ctrl + 35, v))
    } else {
        None
    }
}

/// The 909's controller to its CC (2.4): ctrl + 63, with the rim/clap/hihat level swaps
/// (20 -> 84, 21 -> 85, 22 -> 83).
fn cc_909(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    if (2..=29).contains(&ctrl) {
        let cc = match ctrl {
            20 => 84,
            21 => 85,
            22 => 83,
            _ => ctrl + 63,
        };
        Some((cc, value))
    } else {
        None
    }
}

/// The delay's controller to its CC: steps 100 (as 1..32), mode 101 (switch), feedback 103,
/// pan 102.
fn cc_delay(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    match ctrl {
        1 => Some((100, cc_delay_steps(value))),
        2 => Some((101, cc_switch(value))),
        3 => Some((103, value)),
        4 => Some((102, value)),
        _ => None,
    }
}

/// The distortion's controller to its CC: amount 105, shape 104.
fn cc_dist(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    match ctrl {
        1 => Some((105, value)),
        2 => Some((104, value)),
        _ => None,
    }
}

/// The PCF's controller to its CC: frequency 96, resonance 97, amount 98, wave 94 (0..54),
/// decay 99, mode 95 (switch).
fn cc_pcf(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    match ctrl {
        1 => Some((96, value)),
        2 => Some((97, value)),
        3 => Some((98, value)),
        4 => Some((94, value.min(54))),
        5 => Some((99, value)),
        6 => Some((95, cc_switch(value))),
        _ => None,
    }
}

/// The compressor's controller to its CC: amount 106, threshold 107.
fn cc_comp(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    match ctrl {
        1 => Some((106, value)),
        2 => Some((107, value)),
        _ => None,
    }
}

/// The mixer's controller to its CC: the channel's level/pan/delay send on 11..22 (3 per
/// channel). The dist, PCF id and compressor id are toggle notes, not CCs (`master_notes`).
fn cc_mixer(ctrl: u8, value: u8) -> Option<(u8, u8)> {
    if (6..=29).contains(&ctrl) {
        let c = (ctrl - 6) / 6;
        let k = (ctrl - 6) % 6;
        if k < 3 {
            return Some((11 + 3 * c + k, value));
        }
    }
    None
}

/// The CC lane of one fixed instrument's track: its device parameters (the Standard Mapping's
/// CCs) and its dedicated rack's four knobs (the Reborn extension CCs,
/// `docs/standard_midi_mapping.md` section 11). The initial values are the tick-0 TRAK events,
/// else the chunk's static values; the later TRAK events are the lane.
fn device_ccs(
    song: &rbs::Song,
    timelines: &[Vec<(u32, u8, u8)>; 9],
    row: usize,
    old808: bool,
) -> Vec<(u32, u8, u8)> {
    use orb_engine::studio::DedicatedKnob as K;
    let mut out = Vec::new();
    match row {
        0 | 1 => {
            let p = &song.tb303[row].params;
            let devl: Vec<(u8, u8)> = (2..=8).map(|ctrl| (ctrl, p[ctrl as usize])).collect();
            out.extend(cc_lane(&timelines[1 + row], &devl, |ctrl, v| {
                cc_303(row, ctrl, v)
            }));
        }
        2 => {
            let devl: Vec<(u8, u8)> = (2..=28)
                .map(|ctrl| {
                    (
                        ctrl,
                        tom_tune(
                            ctrl,
                            song.tr808.params.get(ctrl as usize).copied().unwrap_or(0),
                            old808,
                        )
                        .min(127),
                    )
                })
                .collect();
            out.extend(cc_lane(&timelines[3], &devl, cc_808));
        }
        _ => {
            let devl: Vec<(u8, u8)> = (2..=29)
                .map(|ctrl| {
                    (
                        ctrl,
                        song.tr909.params.get(ctrl as usize).copied().unwrap_or(0),
                    )
                })
                .collect();
            out.extend(cc_lane(&timelines[4], &devl, cc_909));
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
    out.sort_by_key(|&(tick, _, _)| tick);
    out
}

/// One toggle note of the Master track: the note-on at `tick`, 24 ticks long (a drum length;
/// the mapping acts on the note-on only, the note-off does nothing).
fn toggle_note(tick: u32, key: u8) -> Note {
    Note {
        start: tick,
        end: tick + DRUM_LEN,
        key,
        velocity: VEL_ACCENT,
    }
}

/// The notes that move the PCF id from `cur` to `to` (the map's notes 80+4c, one per channel):
/// off first when both are set, then on.
fn set_pcf_id(cur: &mut u8, to: u8, tick: u32, out: &mut Vec<Note>) {
    if *cur == to {
        return;
    }
    if *cur != 0 {
        out.push(toggle_note(tick, 80 + 4 * (*cur - 1)));
    }
    if to != 0 {
        out.push(toggle_note(tick, 80 + 4 * (to - 1)));
    }
    *cur = to;
}

/// The notes that move the compressor id from `cur` to `to`: note 94 for the master (id 1),
/// 81+4c for channel c (id c+2).
fn set_comp_id(cur: &mut u8, to: u8, tick: u32, out: &mut Vec<Note>) {
    if *cur == to {
        return;
    }
    let note = |id: u8| if id == 1 { 94 } else { 81 + 4 * (id - 2) };
    if *cur != 0 {
        out.push(toggle_note(tick, note(*cur)));
    }
    if to != 0 {
        out.push(toggle_note(tick, note(to)));
    }
    *cur = to;
}

/// The Master track's toggle notes (the Standard Mapping's section 4): the mixer routing
/// (dist per channel, PCF id, compressor id) and the FX on/off switches have no CC, so they
/// travel as the map's notes on the remote channel. The mapping toggles on each note-on
/// (`orb_player::midi::StandardMapping::note_on`), so a note is emitted only when the value
/// changes from the importer's initial state (`State::default`: the channels on, dist off,
/// PCF/compressor id 0, the effects off). `fx` are the delay, distortion, PCF and compressor
/// timelines, in that order.
fn master_notes(song: &rbs::Song, mixer: &[(u32, u8, u8)], fx: [&[(u32, u8, u8)]; 4]) -> Vec<Note> {
    // the importer's initial state
    let mut effect_on = [false; 4];
    let mut channel_on = [true; 4];
    let mut channel_dist = [false; 4];
    let mut pcf_id = 0u8;
    let mut comp_id = 0u8;
    let mut out: Vec<Note> = Vec::new();
    // the notes of the FX on/off switches: delay 75, distortion 76, PCF 74, compressor 77
    let fx_note = [75, 76, 74, 77];
    let fx_devl = [
        song.delay.values.first().copied().unwrap_or(0),
        song.dist.values.first().copied().unwrap_or(0),
        song.pcf.values.first().copied().unwrap_or(0),
        song.comp.values.first().copied().unwrap_or(0),
    ];
    // the song's initial values (the tick-0 event, else the chunk's static value), toggled on
    // at tick 0 when they differ from the importer's
    for k in 0..4 {
        let on = value_at(fx[k], 0, 0, fx_devl[k]) != 0;
        if on != effect_on[k] {
            out.push(toggle_note(0, fx_note[k]));
            effect_on[k] = on;
        }
    }
    for c in 0..4 {
        let on = song.mixer.channels[c].enabled != 0;
        if on != channel_on[c] {
            out.push(toggle_note(0, 78 + 4 * c as u8));
            channel_on[c] = on;
        }
        let dist = value_at(mixer, 9 + 6 * c as u8, 0, song.mixer.channels[c].dist) != 0;
        if dist != channel_dist[c] {
            out.push(toggle_note(0, 79 + 4 * c as u8));
            channel_dist[c] = dist;
        }
    }
    set_pcf_id(
        &mut pcf_id,
        value_at(mixer, 2, 0, song.mixer.pcf_id),
        0,
        &mut out,
    );
    set_comp_id(
        &mut comp_id,
        value_at(mixer, 1, 0, song.mixer.comp_id),
        0,
        &mut out,
    );
    // the later events, in tick order: a note only when the value changes
    let mut evs: Vec<(u32, u8, u8, u8)> = Vec::new();
    for &(tick, ctrl, value) in mixer {
        if tick == 0 {
            continue;
        }
        if matches!(ctrl, 1 | 2) || (9..=27).contains(&ctrl) && (ctrl - 9) % 6 == 0 {
            evs.push((tick, 0, ctrl, value));
        }
    }
    for (k, f) in fx.iter().enumerate() {
        for &(tick, ctrl, value) in *f {
            if tick > 0 && ctrl == 0 {
                evs.push((tick, 1 + k as u8, ctrl, value));
            }
        }
    }
    evs.sort_by_key(|&(tick, _, _, _)| tick);
    for (tick, source, ctrl, value) in evs {
        match source {
            0 => match ctrl {
                1 => set_comp_id(&mut comp_id, value, tick, &mut out),
                2 => set_pcf_id(&mut pcf_id, value, tick, &mut out),
                _ => {
                    let c = ((ctrl - 9) / 6) as usize;
                    let dist = value != 0;
                    if dist != channel_dist[c] {
                        out.push(toggle_note(tick, 79 + 4 * c as u8));
                        channel_dist[c] = dist;
                    }
                }
            },
            s => {
                let k = (s - 1) as usize;
                let on = value != 0;
                if on != effect_on[k] {
                    out.push(toggle_note(tick, fx_note[k]));
                    effect_on[k] = on;
                }
            }
        }
    }
    out.sort_by_key(|n| (n.start, n.key));
    out
}

/// The reverb sends' CC lanes: the four mixer channels' reverb sends (TRAK ctrl
/// `10 + 6c`) plus the sampler's (0: not in the song), packed into CCs 8..10
/// (`orb_player::midi::pack_reverb_sends`). The tick-0 values are the mixer's static
/// sends, overridden by tick-0 events; a later event re-packs the sends and emits
/// the CCs that changed.
fn reverb_ccs(song: &rbs::Song, events: &[(u32, u8, u8)]) -> Vec<(u32, u8, u8)> {
    use orb_player::midi::pack_reverb_sends;
    let mut out = Vec::new();
    let mut sends = [
        song.mixer.channels[0].reverb_send,
        song.mixer.channels[1].reverb_send,
        song.mixer.channels[2].reverb_send,
        song.mixer.channels[3].reverb_send,
        0,
    ];
    let is_reverb = |ctrl: u8| (10..=28).contains(&ctrl) && (ctrl - 10).is_multiple_of(6);
    for &(tick, ctrl, value) in events {
        if tick == 0 && is_reverb(ctrl) {
            sends[((ctrl - 10) / 6) as usize] = value;
        }
    }
    let mut packed = pack_reverb_sends(sends);
    for (i, &v) in packed.iter().enumerate() {
        out.push((0, 8 + i as u8, v));
    }
    let mut evs: Vec<(u32, u8, u8)> = events
        .iter()
        .copied()
        .filter(|&(tick, ctrl, _)| tick != 0 && is_reverb(ctrl))
        .collect();
    evs.sort_by_key(|&(tick, _, _)| tick);
    for (tick, ctrl, value) in evs {
        let c = ((ctrl - 10) / 6) as usize;
        if sends[c] == value {
            continue;
        }
        sends[c] = value;
        let next = pack_reverb_sends(sends);
        for (i, &v) in next.iter().enumerate() {
            if v != packed[i] {
                out.push((tick, 8 + i as u8, v));
            }
        }
        packed = next;
    }
    out
}

/// The Master track's CC lanes: the Master level (DEVL only — no TRAK event carries it), the
/// mixer channels (level/pan/delay send), the Master FX (the Standard Mapping's CC 94..107)
/// and the shuffle (CC 108). The initial values are the tick-0 TRAK events, else the chunk's
/// static values; the later TRAK events are the lanes.
fn master_ccs(song: &rbs::Song, timelines: &[Vec<(u32, u8, u8)>; 9]) -> Vec<(u32, u8, u8)> {
    let mut out = vec![(0, 7, song.mixer.master), (0, 108, song.glob.shuffle)];
    let devl = |p: &rbs::Params, ctrls: &[u8]| -> Vec<(u8, u8)> {
        ctrls
            .iter()
            .map(|&c| (c, p.values.get(c as usize).copied().unwrap_or(0)))
            .collect()
    };
    let mixer_devl: Vec<(u8, u8)> = (0..4)
        .flat_map(|c| {
            [
                (6 + 6 * c, song.mixer.channels[c as usize].level),
                (7 + 6 * c, song.mixer.channels[c as usize].pan),
                (8 + 6 * c, song.mixer.channels[c as usize].delay_send),
            ]
        })
        .collect();
    out.extend(cc_lane(&timelines[0], &mixer_devl, cc_mixer));
    out.extend(reverb_ccs(song, &timelines[0]));
    out.extend(cc_lane(
        &timelines[5],
        &devl(&song.delay, &[1, 2, 3, 4]),
        cc_delay,
    ));
    out.extend(cc_lane(&timelines[6], &devl(&song.dist, &[1, 2]), cc_dist));
    out.extend(cc_lane(
        &timelines[7],
        &devl(&song.pcf, &[1, 2, 3, 4, 5, 6]),
        cc_pcf,
    ));
    out.extend(cc_lane(&timelines[8], &devl(&song.comp, &[1, 2]), cc_comp));
    out.sort_by_key(|&(tick, _, _)| tick);
    out
}

/// A type-1 Standard MIDI File of `tracks` (the conductor first, then one track per
/// instrument, plus the Master): 192 ticks a quarter note, a 4/4 time signature, the song's
/// tempo on the conductor track (the file carries its own tempo). The notes ride their track's
/// channel, the CCs the remote channel. At one tick the meta events come first, then note-offs,
/// CCs, note-ons.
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
        if let Some(us) = t.tempo_us {
            ev.push((
                0,
                0,
                vec![
                    0xFF,
                    0x51,
                    0x03,
                    ((us >> 16) & 0xFF) as u8,
                    ((us >> 8) & 0xFF) as u8,
                    (us & 0xFF) as u8,
                ],
            ));
        }
        for &(tick, ref text) in &t.markers {
            let mut b = vec![0xFF, 0x06];
            vlq(&mut b, text.len() as u32);
            b.extend(text.as_bytes());
            ev.push((tick, 0, b));
        }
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

/// The `rbs::Song` of a ReBirth 1.x song, for the Converter: the 1.x format has no `.rbs`
/// to walk, so the engine song it loads as stands in — [`source_of_1x`] for the head, the
/// glob and the USRI, [`set_engine_tracks`] for the TRAK events, and the engine's device
/// and mixer values copied field by field. The head stays the empty song's (4, 2), so
/// `version_key` reads 4.2 and the 808 tom tuning is not remapped: the 1.x loader already
/// applied `tom_tune(v) = v / 2 + 64` to the 808 tom-tuning params and the track events,
/// and `full_song`'s pre-4.2 mapping would double-map them. The sampler track stays empty
/// by design (the .rbs has no 5th device), and `rfxd` stays `None`, so the dedicated
/// racks read their defaults.
pub fn song_of_1x(engine: &orb_engine::song::Song, song1x: &rbs::rb1x::Song1x) -> rbs::Song {
    let mut s = orb_ui::document::source_of_1x(engine, song1x);
    // the engine's tracks hold the song's own event type; the writer takes the
    // sequencer's, same fields (tick, ctrl, value)
    let tracks: [Vec<orb_engine::seq::Event>; 9] = std::array::from_fn(|t| {
        engine.tracks[t]
            .iter()
            .map(|e| orb_engine::seq::Event {
                tick: e.tick as i32,
                ctrl: e.ctrl,
                value: e.value,
            })
            .collect()
    });
    orb_ui::document::set_engine_tracks(&mut s, &tracks);
    let g = &engine.globals;
    s.glob.song_mode = g.song_mode;
    s.glob.loop_on = g.loop_on;
    s.glob.tempo = g.tempo;
    s.glob.loop_start = g.loop_start;
    s.glob.loop_end = g.loop_end;
    s.glob.shuffle = g.shuffle;
    for (i, t) in engine.tb303.iter().enumerate() {
        s.tb303[i].params.copy_from_slice(&t.params[..9]);
    }
    s.tr808.params = engine.tr808.params[..rbs::TR808_PARAMS.len()].to_vec();
    s.tr909.params = engine.tr909.params[..rbs::TR909_PARAMS.len()].to_vec();
    s.delay.values = engine.delay.params[..5].to_vec();
    s.pcf.values = engine.pcf.params[..7].to_vec();
    s.dist.values = engine.dist.params[..3].to_vec();
    s.comp.values = engine.comp.params[..3].to_vec();
    s.mixer.master = engine.mixer.master;
    s.mixer.comp_id = engine.mixer.comp_id;
    s.mixer.pcf_id = engine.mixer.pcf_id;
    for (c, ch) in engine.mixer.channels.iter().enumerate() {
        let d = &mut s.mixer.channels[c];
        d.enabled = ch.enabled;
        d.level = ch.level;
        d.pan = ch.pan;
        d.delay_send = ch.delay_send;
        d.dist = ch.dist;
        d.reverb_send = ch.reverb_send;
    }
    s
}

/// The full song's tracks (the "Converter para MIDI" button's content, and the live MIDI
/// output's source): in song mode the arrangement walked bar by bar, in pattern mode the
/// selected patterns once; the conductor track first (the tempo, the loop markers), then one
/// track per instrument (303-1, 303-2, 808, 909, the 3-M4T1C empty — the .rbs has no 5th
/// device) plus the Master track with the mixer and Master FX CC lanes and the routing toggle
/// notes. Returns the tracks and the length in ticks (bars * 768). The recorded performance
/// travels: the TRAK events become CC lanes (the tick-0 events are the initial state, not the
/// DEVL), the `enabled` events gate the notes bar by bar, short patterns repeat inside the
/// bar, and the 909's flam is a grace note after the main hit. What does NOT travel: the
/// kits/mods, the dedicated racks (only in .rbse), the sampler (no 5th device in .rbs).
pub fn full_tracks(f: &FullSong) -> (Vec<FullTrack>, u32) {
    use orb_engine::song::TICKS_PER_BAR;
    let song = f.song;
    let old808 = version_key(song) < 0x04_02_00;
    let timelines: [Vec<(u32, u8, u8)>; 9] = std::array::from_fn(|t| track_ticks(song, t));
    let bars = bar_count(&timelines, song);
    // the lanes only cover the export's range: in pattern mode the song's later automation
    // does not play
    let timelines: [Vec<(u32, u8, u8)>; 9] = timelines.map(|t| {
        t.into_iter()
            .filter(|&(tick, _, _)| tick < bars * TICKS_PER_BAR)
            .collect()
    });
    let arr = arrangement(&timelines, bars, song);
    let mut tracks: Vec<FullTrack> = Vec::with_capacity(7);
    // the conductor: the tempo (the song's own, so the host need not guess it) and the loop
    // markers (the loop is not the export's range)
    let tempo_us = if song.glob.tempo == 0 {
        None
    } else {
        Some(
            ((60_000_000_000u64 + song.glob.tempo as u64 / 2) / song.glob.tempo as u64)
                .min(0xFF_FFFF) as u32,
        )
    };
    let mut markers = Vec::new();
    if song.glob.loop_on != 0
        && song.glob.loop_end > song.glob.loop_start
        && song.glob.loop_start < 768_000
    {
        markers.push((song.glob.loop_start, "loop start".to_string()));
        if song.glob.loop_end < 768_000 {
            markers.push((song.glob.loop_end, "loop end".to_string()));
        }
    }
    tracks.push(FullTrack {
        name: "Reborn 338".to_string(),
        channel: 0,
        notes: Vec::new(),
        ccs: Vec::new(),
        tempo_us,
        markers,
    });
    for row in 0..4 {
        let len = if row < 2 { LEN_303 } else { LEN_DRUM };
        let mut notes = Vec::new();
        for (b, pats) in arr.iter().enumerate() {
            let bar_start = b as u32 * TICKS_PER_BAR;
            // the device's notes stop where its `enabled` is off at the bar's start
            let devl = match row {
                0 => song.tb303[0].params[0],
                1 => song.tb303[1].params[0],
                2 => song.tr808.params.first().copied().unwrap_or(0),
                _ => song.tr909.params.first().copied().unwrap_or(0),
            };
            if value_at(&timelines[1 + row], 0, bar_start, devl) == 0 {
                continue;
            }
            let c = Controls {
                shuffle: song.glob.shuffle,
                switches_808: [11, 14, 17, 19, 21].map(|ctrl| {
                    value_at(
                        &timelines[3],
                        ctrl,
                        bar_start,
                        song.tr808.params.get(ctrl as usize).copied().unwrap_or(0),
                    ) != 0
                }),
            };
            let p = pats[row] as usize;
            let bytes = f.patterns[row].get(p * len..(p + 1) * len).unwrap_or(&[]);
            if row == 3 {
                let flam = value_at(
                    &timelines[4],
                    29,
                    bar_start,
                    song.tr909.params.get(29).copied().unwrap_or(0),
                );
                notes.extend(bar_notes_909(bytes, &c, flam, song.glob.tempo, bar_start));
            } else {
                notes.extend(bar_notes(row, bytes, &c, bar_start));
            }
        }
        tracks.push(FullTrack {
            name: SECTIONS[row].to_string(),
            channel: row as u8,
            notes,
            ccs: device_ccs(song, &timelines, row, old808),
            tempo_us: None,
            markers: Vec::new(),
        });
    }
    // the sampler has no device in the .rbs: its track is empty, only named, so the host
    // creates the track
    tracks.push(FullTrack {
        name: "3-M4T1C".to_string(),
        channel: 4,
        notes: Vec::new(),
        ccs: Vec::new(),
        tempo_us: None,
        markers: Vec::new(),
    });
    tracks.push(FullTrack {
        name: "Master".to_string(),
        channel: f.remote_channel,
        notes: master_notes(
            song,
            &timelines[0],
            [&timelines[5], &timelines[6], &timelines[7], &timelines[8]],
        ),
        ccs: master_ccs(song, &timelines),
        tempo_us: None,
        markers: Vec::new(),
    });
    (tracks, bars * TICKS_PER_BAR)
}

/// The whole song as a type-1 file (the "Converter para MIDI" button): [`full_tracks`]
/// as a file. The live performance inside Reborn still needs the automation recorder
/// (Decide D9) — the .rbs's own recorded performance is already in the file.
pub fn full_song(f: &FullSong) -> Vec<u8> {
    let (mut tracks, _) = full_tracks(f);
    // the single-machine export keeps the conductor, its machine's track and the Master (the
    // machine's own master FX): one DAW track, one instrument
    if let Some(row) = f.only {
        let keep = row + 1;
        let last = tracks.len() - 1;
        tracks = tracks
            .into_iter()
            .enumerate()
            .filter(|&(i, _)| i == 0 || i == keep || i == last)
            .map(|(_, t)| t)
            .collect();
    }
    smf1(&tracks, f.remote_channel)
}

/// The clip of pattern `pattern` (0..31) of section `row`, whose bytes are `bytes`: a Standard
/// MIDI File on the section's channel (1..4).
pub fn clip(row: usize, pattern: u8, bytes: &[u8], c: &Controls) -> Vec<u8> {
    let row = row.min(3);
    let name = format!("{} {}", SECTIONS[row], pattern_name(pattern));
    smf(row as u8, &name, &notes(row, bytes, c), length(bytes))
}

/// The whole song of one section as a MIDI file (the ModLoader's `fromSong`): bar 1 to
/// the end of the loop, the arrangement's pattern per bar, empty where the section's
/// `enabled` is off at the bar's start. The 909's flam is a grace note after the main
/// hit, as in [`full_song`].
pub fn song_clip(row: usize, song: &rbs::Song, patterns: &[Vec<u8>; 4]) -> Vec<u8> {
    use orb_engine::song::TICKS_PER_BAR;
    let row = row.min(3);
    let timelines: [Vec<(u32, u8, u8)>; 9] = std::array::from_fn(|t| track_ticks(song, t));
    let bars = bar_count(&timelines, song);
    let timelines: [Vec<(u32, u8, u8)>; 9] = timelines.map(|t| {
        t.into_iter()
            .filter(|&(tick, _, _)| tick < bars * TICKS_PER_BAR)
            .collect()
    });
    let arr = arrangement(&timelines, bars, song);
    let len = if row < 2 { LEN_303 } else { LEN_DRUM };
    let mut notes = Vec::new();
    for (b, pats) in arr.iter().enumerate() {
        let bar_start = b as u32 * TICKS_PER_BAR;
        // the section's notes stop where its `enabled` is off at the bar's start
        let devl = match row {
            0 => song.tb303[0].params[0],
            1 => song.tb303[1].params[0],
            2 => song.tr808.params.first().copied().unwrap_or(0),
            _ => song.tr909.params.first().copied().unwrap_or(0),
        };
        if value_at(&timelines[1 + row], 0, bar_start, devl) == 0 {
            continue;
        }
        let c = Controls {
            shuffle: song.glob.shuffle,
            switches_808: [11, 14, 17, 19, 21].map(|ctrl| {
                value_at(
                    &timelines[3],
                    ctrl,
                    bar_start,
                    song.tr808.params.get(ctrl as usize).copied().unwrap_or(0),
                ) != 0
            }),
        };
        let p = pats[row] as usize;
        let bytes = patterns[row].get(p * len..(p + 1) * len).unwrap_or(&[]);
        if row == 3 {
            let flam = value_at(
                &timelines[4],
                29,
                bar_start,
                song.tr909.params.get(29).copied().unwrap_or(0),
            );
            notes.extend(bar_notes_909(bytes, &c, flam, song.glob.tempo, bar_start));
        } else {
            notes.extend(bar_notes(row, bytes, &c, bar_start));
        }
    }
    let name = format!("{} song", SECTIONS[row]);
    smf(row as u8, &name, &notes, bars * TICKS_PER_BAR)
}

/// The file name of a whole-song clip of section `row`.
pub fn song_file_name(row: usize) -> String {
    format!("{} song.mid", SECTIONS[row.min(3)])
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
