//! The live MIDI output ("Enviar notas p/ faixa"): the notes the plugin sends while the
//! song plays are the notes the file export ("Converter para MIDI") writes, on the same
//! channels and at the same ticks — only sent live instead of written to a file.
//! (`docs/plugin.md` section on the live MIDI output.)

mod common;

use common::{activate, song_bytes, with_song};
use orb_plugin::clip::{self, FullSong};
use orb_plugin::core::{Core, HostTransport};
use orb_plugin::instance::{Mode, OrbParams};
use orb_plugin::single::{Kind, Single, focus_row_or_default};

/// The host's rate.
const RATE: u32 = 44_100;
/// The host's buffer size.
const BUF: usize = 512;
/// The ticks of a bar.
const BAR: u32 = 768;
/// The tick tolerance of a live event (the scheduler maps a tick to a frame by linear
/// interpolation within a block, rounded, and the engine follows the host's tick within
/// its deadband).
const TICK_TOL: i64 = 1;

/// One note-on or note-off of the export, with its tick and channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ev {
    tick: u32,
    channel: u8,
    key: u8,
    velocity: u8,
    on: bool,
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

/// A type-1 file read back: the conductor's tempo (microseconds per quarter note) and
/// every note as an on/off event. The export writes no running status.
fn parse1(f: &[u8]) -> (Option<u32>, Vec<Ev>) {
    assert_eq!(&f[0..4], b"MThd");
    assert_eq!(u32::from_be_bytes(f[4..8].try_into().unwrap()), 6);
    let ntracks = u16::from_be_bytes([f[10], f[11]]);
    assert_eq!(
        u16::from_be_bytes([f[12], f[13]]),
        192,
        "the export's division"
    );
    let mut i = 14;
    let mut tempo = None;
    let mut events = Vec::new();
    for _ in 0..ntracks {
        assert_eq!(&f[i..i + 4], b"MTrk");
        let len = u32::from_be_bytes(f[i + 4..i + 8].try_into().unwrap()) as usize;
        let t = &f[i + 8..i + 8 + len];
        i += 8 + len;
        let (mut j, mut now) = (0, 0u32);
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
                    0x51 => {
                        assert_eq!(n, 3, "a Set Tempo is 3 bytes");
                        tempo = Some(u32::from_be_bytes([0, data[0], data[1], data[2]]));
                    }
                    0x2F => {
                        assert_eq!(j, t.len(), "the end of track is last");
                        break;
                    }
                    _ => {}
                }
                continue;
            }
            let (d1, d2) = (t[j], t[j + 1]);
            j += 2;
            match status & 0xF0 {
                0x90 if d2 > 0 => events.push(Ev {
                    tick: now,
                    channel: status & 15,
                    key: d1,
                    velocity: d2,
                    on: true,
                }),
                0x90 | 0x80 => events.push(Ev {
                    tick: now,
                    channel: status & 15,
                    key: d1,
                    velocity: 0,
                    on: false,
                }),
                0xB0 => {}
                s => panic!("status {s:#x}"),
            }
        }
    }
    assert_eq!(i, f.len(), "the file ends after the last track");
    (tempo, events)
}

/// The file export's bytes for the params' song (the "Converter para MIDI" path), with
/// the mode override the live output applies (the tracks match what the engine plays).
fn export(p: &OrbParams) -> Vec<u8> {
    let bytes = p.song().expect("a song loaded");
    let mut song = rbs::Song::parse(&bytes).expect("a valid .rbs song");
    song.glob.song_mode = (p.mode() == Mode::Song) as u8;
    let patterns = p.patterns();
    let only = p.kind().and_then(|k| focus_row_or_default(k, p.instance()));
    let f = FullSong {
        song: &song,
        patterns: &patterns,
        remote_channel: p.shared().remote_channel(),
        only,
    };
    clip::full_song(&f)
}

/// The song's tempo (BPM), loop start and loop end (ticks), from its `.rbs` globals.
fn song_globals(p: &OrbParams) -> (f64, u32, u32) {
    let bytes = p.song().expect("a song loaded");
    let song = rbs::Song::parse(&bytes).expect("a valid .rbs song");
    (
        song.glob.tempo as f64 / 1000.0,
        song.glob.loop_start,
        song.glob.loop_end,
    )
}

/// The host frame of a tick at `bpm` (the host plays from beat 0).
fn frame_of(tick: u32, bpm: f64) -> u64 {
    (tick as f64 * 60.0 / bpm * RATE as f64 / 192.0).round() as u64
}

/// The tick of a host frame at `bpm`.
fn tick_of(frame: u64, bpm: f64) -> u32 {
    (frame as f64 * bpm / 60.0 / RATE as f64 * 192.0).round() as u32
}

/// Drives the Core for `frames` host frames, playing from beat 0 at `bpm`, in calls of
/// [`BUF`] frames.
fn drive(p: &OrbParams, core: &mut Core, bpm: f64, frames: usize) {
    let mut pos = 0;
    while pos < frames {
        let n = BUF.min(frames - pos);
        let t = HostTransport {
            playing: true,
            tempo: Some(bpm),
            pos_beats: Some(pos as f64 * bpm / 60.0 / RATE as f64),
        };
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        core.process_with(&mut l, &mut r, &p.values(), &t, &[]);
        pos += n;
    }
}

/// Drives the Core for `drive_frames` host frames and returns the live events up to host
/// tick `end_tick` (exclusive): the drive runs past the window, so the outbox holds
/// every event of it.
fn live(p: &OrbParams, core: &mut Core, bpm: f64, drive_frames: usize, end_tick: u32) -> Vec<Ev> {
    drive(p, core, bpm, drive_frames);
    let up_to = frame_of(end_tick - 1, bpm) + 1;
    core.take_midi_out(up_to)
        .iter()
        .map(|e| Ev {
            tick: tick_of(e.frame, bpm),
            channel: e.channel,
            key: e.key,
            velocity: e.velocity,
            on: e.on,
        })
        .filter(|e| e.tick < end_tick)
        .collect()
}

/// Sorts events so that a tick's small error cannot reorder them: by machine, key and
/// on/off first, then by tick.
fn sort_events(e: &mut [Ev]) {
    e.sort_by_key(|e| (e.channel, e.key, e.on, e.tick));
}

/// The live events are the export's, up to a tick of error.
fn assert_events(got: &[Ev], want: &[Ev], what: &str) {
    assert_eq!(
        got.len(),
        want.len(),
        "{what}: {} live events, {} exported",
        got.len(),
        want.len()
    );
    for (g, w) in got.iter().zip(want) {
        assert_eq!(
            (g.channel, g.key, g.velocity, g.on),
            (w.channel, w.key, w.velocity, w.on),
            "{what}: live {g:?}, exported {w:?}"
        );
        assert!(
            (g.tick as i64 - w.tick as i64).abs() <= TICK_TOL,
            "{what}: live {g:?}, exported {w:?}"
        );
    }
}

/// Whether `live` has an event matching `want` (channel, key, velocity, on/off) within
/// a tick of `tick`.
fn has(live: &[Ev], want: Ev, tick: u32) -> bool {
    live.iter().any(|e| {
        e.channel == want.channel
            && e.key == want.key
            && e.velocity == want.velocity
            && e.on == want.on
            && (e.tick as i64 - tick as i64).abs() <= TICK_TOL
    })
}

/// The first on-event of `events` with a tick in `[from, to)`, if any.
fn on_in(events: &[Ev], from: u32, to: u32) -> Option<Ev> {
    events
        .iter()
        .copied()
        .find(|e| e.on && e.tick >= from && e.tick < to)
}

/// The live output sends the file export's notes, on the same channels and at the same
/// ticks: `full_mix` in song mode, the first three bars (the fourth ends in the loop
/// wrap, whose second pass re-emits bar 1 — the wrap has its own test).
#[test]
fn live_matches_export_in_song_mode() {
    let p = with_song("full_mix");
    p.set_mode(Mode::Song);
    let mut core = activate(&p, RATE);
    p.set_midi_out(true);
    let (bpm, _, _) = song_globals(&p);
    let (tempo_us, want) = parse1(&export(&p));
    // the export's tempo is the song's (within the rounding of a whole microsecond)
    let want_bpm = 60_000_000.0 / tempo_us.expect("the conductor's tempo") as f64;
    assert!(
        (want_bpm - bpm).abs() < 0.01,
        "export tempo {want_bpm}, song tempo {bpm}"
    );
    let end_tick = 3 * BAR;
    let drive_frames = frame_of(4 * BAR, bpm) as usize;
    let mut got = live(&p, &mut core, bpm, drive_frames, end_tick);
    let mut want: Vec<Ev> = want.into_iter().filter(|e| e.tick < end_tick).collect();
    sort_events(&mut got);
    sort_events(&mut want);
    assert_events(&got, &want, "song mode, first three bars");
}

/// The loop wrap re-emits the loop start: `full_mix` (loop bars 0..4, the whole song)
/// plays the loop twice — a note just after the loop start sounds in both passes, and a
/// note just before the loop end in the first.
#[test]
fn loop_wrap_reemits_the_loop_start() {
    let p = with_song("full_mix");
    p.set_mode(Mode::Song);
    let mut core = activate(&p, RATE);
    p.set_midi_out(true);
    let (bpm, loop_start, loop_end) = song_globals(&p);
    let (_, want) = parse1(&export(&p));
    let len = loop_end - loop_start;
    // the instruments only (the Master's toggle notes ride the remote channel)
    let want: Vec<Ev> = want.into_iter().filter(|e| e.channel < 4).collect();
    let start_note =
        on_in(&want, loop_start, loop_start + BAR).expect("a note in the loop's first bar");
    let end_note = on_in(&want, loop_end - BAR, loop_end).expect("a note in the loop's last bar");
    // the loop once, then one bar into the second pass (so the outbox holds it)
    let end_tick = loop_end + BAR;
    let drive_frames = frame_of(end_tick + BAR, bpm) as usize;
    let got = live(&p, &mut core, bpm, drive_frames, end_tick);
    assert!(
        has(&got, end_note, end_note.tick),
        "the note before the loop end: {end_note:?}"
    );
    assert!(
        has(&got, start_note, start_note.tick),
        "the loop-start note, first pass: {start_note:?}"
    );
    assert!(
        has(&got, start_note, start_note.tick + len),
        "the loop-start note, second pass: {start_note:?}"
    );
}

/// Pattern mode repeats one bar: `full_mix` in Latch Pattern Mode plays its pattern
/// twice in two bars — the second bar is the first, and the first bar is the export's
/// pattern-mode notes.
#[test]
fn pattern_mode_repeats_one_bar() {
    let p = with_song("full_mix");
    // Latch Pattern Mode (with_song sets it): the pattern repeats every bar
    let mut core = activate(&p, RATE);
    p.set_midi_out(true);
    let (bpm, _, _) = song_globals(&p);
    let (_, want) = parse1(&export(&p));
    let end_tick = 2 * BAR;
    let drive_frames = frame_of(3 * BAR, bpm) as usize;
    let got = live(&p, &mut core, bpm, drive_frames, end_tick);
    // the first bar is the export's pattern-mode notes
    let mut bar1: Vec<Ev> = got.iter().copied().filter(|e| e.tick < BAR).collect();
    let mut want: Vec<Ev> = want.into_iter().filter(|e| e.tick < BAR).collect();
    sort_events(&mut bar1);
    sort_events(&mut want);
    assert_events(&bar1, &want, "pattern mode, first bar");
    // the second bar is the first, a bar later (a note-off at the wrap belongs to the
    // bar before, not to the bar after)
    let mut bar2: Vec<Ev> = got
        .iter()
        .copied()
        .filter(|e| e.tick >= BAR && e.tick < end_tick)
        .map(|e| Ev {
            tick: e.tick - BAR,
            ..e
        })
        .filter(|e| e.on || e.tick > 0)
        .collect();
    sort_events(&mut bar2);
    assert_events(&bar2, &bar1, "pattern mode, second bar repeats the first");
}

/// A single 303 sends only its own machine, on its channel: the 303-1 of `full_mix`,
/// in song mode, is the export's 303-1 track alone.
#[test]
fn single_303_sends_only_its_channel() {
    let p = OrbParams::new_single(Kind::Tb303);
    p.load_song_single(song_bytes("full_mix"), Single::Fixed(0))
        .unwrap();
    p.set_mode(Mode::Song);
    let mut core = activate(&p, RATE);
    p.set_midi_out(true);
    let (bpm, _, _) = song_globals(&p);
    let (_, want) = parse1(&export(&p));
    let end_tick = 3 * BAR;
    let drive_frames = frame_of(4 * BAR, bpm) as usize;
    let mut got = live(&p, &mut core, bpm, drive_frames, end_tick);
    let mut want: Vec<Ev> = want.into_iter().filter(|e| e.tick < end_tick).collect();
    assert!(!got.is_empty(), "the single 303 sends notes");
    // its own machine on channel 1, and the Master's toggle notes on the remote
    // channel (as the export: the single keeps the conductor, its machine and the
    // Master)
    let remote = p.shared().remote_channel();
    assert!(
        got.iter().all(|e| e.channel == 0 || e.channel == remote),
        "the single 303 sends only its machine and the Master"
    );
    assert!(
        got.iter().any(|e| e.channel == 0),
        "the single 303 sends its machine's notes"
    );
    sort_events(&mut got);
    sort_events(&mut want);
    assert_events(&got, &want, "single 303, first three bars");
}

/// With the live output off (the default), nothing is sent.
#[test]
fn off_sends_nothing() {
    let p = with_song("full_mix");
    p.set_mode(Mode::Song);
    let mut core = activate(&p, RATE);
    let (bpm, _, _) = song_globals(&p);
    let drive_frames = frame_of(2 * BAR, bpm) as usize;
    drive(&p, &mut core, bpm, drive_frames);
    let got = core.take_midi_out(core.frames());
    assert!(
        got.is_empty(),
        "off sends nothing, got {} events",
        got.len()
    );
}

/// The editor's status data: no song is an error with no notes (not silent empty
/// tracks), a loaded song counts its prepared notes, and the host-playing and
/// refused-send counts ride along; turning the output off hides it and turning it
/// back on starts the refused count again.
#[test]
fn status_reports_no_song_notes_and_refused_sends() {
    let p = OrbParams::new();
    assert_eq!(p.midi_out_status(), None, "off shows no status");
    p.set_midi_out(true);
    let s = p.midi_out_status().expect("on shows a status");
    assert_eq!(s.notes, 0);
    assert_eq!(s.error.as_deref(), Some("no song loaded"));

    let p = with_song("full_mix");
    p.set_midi_out(true);
    let s = p.midi_out_status().expect("on shows a status");
    assert!(s.notes > 0, "the song's notes are prepared");
    assert_eq!(s.error, None);
    assert!(!s.host_playing);
    p.shared().set_host_playing(true);
    p.shared().note_midi_out_dropped();
    let s = p.midi_out_status().expect("still on");
    assert!(s.host_playing);
    assert_eq!(s.dropped, 1);
    p.set_midi_out(false);
    assert_eq!(p.midi_out_status(), None);
    p.set_midi_out(true);
    assert_eq!(p.midi_out_status().expect("on again").dropped, 0);
}
