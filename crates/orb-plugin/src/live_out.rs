//! The live MIDI output's scheduler: the export's notes, sent while the song plays.
//!
//! The main thread builds the tracks (`orb_player::live_out::LiveTracks`) from the file
//! export's tracks (`clip::full_tracks`), and sends them to the process side
//! (`Command::LiveTracks`). This scheduler walks them against the engine's position each
//! block and emits the note-ons and note-offs whose tick the block covers, so the live
//! stream is the export by construction: the same pitches, velocities and timing, only
//! sent instead of written.
//!
//! One MIDI output bus (nice-plug 0.4.2 exposes exactly one, named "Note Output", and
//! sends every event on bus 0): the machines ride it on their channels (303-1 channel 1,
//! 303-2 channel 2, 808 channel 3, 909 channel 4). A machine's channel is also its bus
//! index when the framework gains one MIDI output bus per machine, so the scheduler
//! needs no other machine identity — the send loop then addresses `event.channel` as the
//! bus. Until then the Ableton flow that separates the machines is one single-machine
//! plugin per track (each plugin has its own "Note Output" bus); the rack's bus sends
//! every machine on its channel, which Reaper can filter by channel.

use orb_player::live_out::LiveTracks;

/// One note event to send, on the plugin's MIDI output bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutEvent {
    /// The absolute host frame the event is due at.
    pub frame: u64,
    /// The MIDI channel (0-based): the machine's channel, and the bus index the track
    /// takes when the framework gains one MIDI output bus per machine.
    pub channel: u8,
    /// The MIDI key.
    pub key: u8,
    /// The velocity of a note-on; 0 for a note-off.
    pub velocity: u8,
    /// Whether this is a note-on (`true`) or a note-off.
    pub on: bool,
}

/// A note turned on and not yet off.
#[derive(Clone, Copy, Debug)]
struct Active {
    channel: u8,
    key: u8,
    /// The end tick, in the tracks' coordinate (song ticks, or bar ticks in pattern
    /// mode); the note-off is at `end`, which is `note.end.max(note.start + 1)` as in
    /// the file export.
    end: u32,
}

/// What the scheduler reads of the engine each block.
#[derive(Clone, Copy, Debug)]
pub struct EnginePos {
    /// The song plays.
    pub playing: bool,
    /// The preview runs (free-running, not aligned to the host timeline).
    pub preview: bool,
    /// The engine's song mode (song) or pattern mode.
    pub song_mode: bool,
    /// The song's loop is on.
    pub loop_on: bool,
    /// The loop's start tick.
    pub loop_start: u32,
    /// The loop's end tick.
    pub loop_end: u32,
    /// The engine's raw position before the block, in ticks.
    pub pos_before: f64,
    /// The engine's raw position after the block, in ticks (0 after a song end: the
    /// engine stops and locates to 0).
    pub pos_after: f64,
    /// The position the engine would have reached this block (`pos_before` plus the
    /// block's tick advance) if the song had not ended: the song-end span's end.
    pub would_be_after: f64,
    /// The loop wraps counted before the block (`Sequencer::loops`).
    pub loops_before: u32,
    /// The loop wraps counted after the block.
    pub loops_after: u32,
}

/// The bar's length in ticks (a pattern is one bar).
const BAR: f64 = 768.0;

/// The live output's scheduler, owned by the process side's `Engine`.
pub struct LiveOut {
    /// The tracks' identity (their box's address, as a number), for the rebuild
    /// detection. A raw pointer is not `Send`, and the plugin must be, so the address
    /// is kept as a `usize`, never dereferenced.
    tracks_ptr: Option<usize>,
    /// The next note to consider per track (the notes are by start tick).
    next: Vec<usize>,
    /// The notes on.
    active: Vec<Active>,
    /// Whether a block ran before (so a backward jump is a seek, not the first block).
    started: bool,
    /// The raw position after the last block (for the seek detection).
    last_pos: f64,
    /// Whether the last block wrapped the song loop (so the next block's position near
    /// the loop start is the loop's continuation, not a seek).
    wrapped: bool,
    /// The outbox: the events due, mostly in frame order (a flush's offs, due now, can
    /// sit behind events of a later frame; [`LiveOut::take`] drains by frame).
    outbox: Vec<OutEvent>,
}

/// One span the block covers, in the tracks' coordinate: its start and end ticks,
/// the ticks before it in the block, and the wrap cut (the tick a loop or bar wrap
/// cuts the notes at, for the span that ends one).
struct Span {
    start: f64,
    end: f64,
    offset: f64,
    cut: Option<f64>,
}

/// How a span maps ticks to host frames: the block's covered ticks and its host
/// frames.
struct FrameMap {
    total: f64,
    block_start: f64,
    block_len: f64,
}

impl FrameMap {
    /// The host frame of `tick` in the span `[span_start, span_start + span_len)`,
    /// `offset` ticks into the block's covered ticks.
    fn frame(&self, tick: f64, span_start: f64, offset: f64) -> u64 {
        let frac = (offset + (tick - span_start)) / self.total;
        (self.block_start + frac * self.block_len).round().max(0.0) as u64
    }
}

impl Default for LiveOut {
    fn default() -> Self {
        LiveOut {
            tracks_ptr: None,
            next: Vec::new(),
            active: Vec::new(),
            started: false,
            last_pos: 0.0,
            wrapped: false,
            outbox: Vec::new(),
        }
    }
}

impl LiveOut {
    /// An empty scheduler.
    pub fn new() -> Self {
        LiveOut::default()
    }

    /// Drains the events due at or before `up_to` (absolute host frames), in outbox
    /// order. The rest stay for the next call.
    pub fn take(&mut self, up_to: u64) -> Vec<OutEvent> {
        let mut due = Vec::new();
        let mut i = 0;
        while i < self.outbox.len() {
            if self.outbox[i].frame <= up_to {
                due.push(self.outbox.remove(i));
            } else {
                i += 1;
            }
        }
        due
    }

    /// Lets go of the notes on, emitting their offs at `frame` (the current host frame),
    /// so no note hangs in the DAW when the output stops, the song stops or seeks, or
    /// the tracks are replaced.
    fn flush(&mut self, frame: u64) {
        for a in self.active.drain(..) {
            self.outbox.push(OutEvent {
                frame,
                channel: a.channel,
                key: a.key,
                velocity: 0,
                on: false,
            });
        }
    }

    /// Restarts the per-track cursor at `tick` (the tracks' coordinate): the first note
    /// at or after it.
    fn seek_to(&mut self, tracks: &LiveTracks, tick: f64) {
        for (i, t) in tracks.tracks.iter().enumerate() {
            self.next[i] = t.notes.partition_point(|n| (n.start as f64) < tick);
        }
    }

    /// Emits the span `[s, e)` of the tracks' coordinate: the offs whose end it covers
    /// and the ons whose start it covers, offs before ons at one tick, as the file
    /// export writes them. `offset` is the ticks before this span in the block, `total`
    /// the block's covered ticks. `cut` is the tick a loop or bar wrap cuts the notes
    /// at (the span's end, when it ends one): a note on past it is let go there, since
    /// the engine's wrap cuts the sound — its end past the wrap is never covered.
    fn emit_span(&mut self, tracks: &LiveTracks, span: &Span, map: &FrameMap) {
        let Span {
            start: s,
            end: e,
            offset,
            cut,
        } = *span;
        if map.total <= 0.0 || e <= s {
            return;
        }
        // (tick, order, event): order 0 the offs, 1 the ons, as the export's `smf`.
        let mut evs: Vec<(f64, u8, OutEvent)> = Vec::new();
        // the offs whose end the span covers (closed at `e`: a note ending at the
        // span's end is off at it, e.g. at the bar line)
        let mut i = 0;
        while i < self.active.len() {
            let a = self.active[i];
            let end = a.end as f64;
            if end >= s && end <= e {
                self.active.remove(i);
                evs.push((
                    end,
                    0,
                    OutEvent {
                        frame: map.frame(end, s, offset),
                        channel: a.channel,
                        key: a.key,
                        velocity: 0,
                        on: false,
                    },
                ));
            } else {
                i += 1;
            }
        }
        // the ons whose start the span covers
        for (ti, track) in tracks.tracks.iter().enumerate() {
            while self.next[ti] < track.notes.len() {
                let n = &track.notes[self.next[ti]];
                let start = n.start as f64;
                if start < s {
                    // already passed (a seek forward, or the cursor lagging): skip
                    self.next[ti] += 1;
                    continue;
                }
                if start >= e {
                    break;
                }
                let frame = map.frame(start, s, offset);
                // defensive retrigger: the key is already on (a seek left it so) — off
                // first, at the same frame, so the DAW never holds two of one note
                if self
                    .active
                    .iter()
                    .any(|a| a.channel == track.channel && a.key == n.key)
                {
                    evs.push((
                        start,
                        0,
                        OutEvent {
                            frame,
                            channel: track.channel,
                            key: n.key,
                            velocity: 0,
                            on: false,
                        },
                    ));
                    self.active
                        .retain(|a| !(a.channel == track.channel && a.key == n.key));
                }
                evs.push((
                    start,
                    1,
                    OutEvent {
                        frame,
                        channel: track.channel,
                        key: n.key,
                        velocity: n.velocity,
                        on: true,
                    },
                ));
                let end = n.end.max(n.start + 1) as f64;
                if end <= e {
                    // the note ends inside this span (a span longer than the note):
                    // off at its end, in this span, and it never stays on. The offs
                    // section above only sees the notes already on, so a note that
                    // starts and ends here would otherwise lose its off.
                    evs.push((
                        end,
                        0,
                        OutEvent {
                            frame: map.frame(end, s, offset),
                            channel: track.channel,
                            key: n.key,
                            velocity: 0,
                            on: false,
                        },
                    ));
                } else {
                    self.active.push(Active {
                        channel: track.channel,
                        key: n.key,
                        end: n.end.max(n.start + 1),
                    });
                }
                self.next[ti] += 1;
            }
        }
        // the wrap's cut: a note on past the wrap point is let go at it
        if let Some(w) = cut {
            let mut i = 0;
            while i < self.active.len() {
                let a = self.active[i];
                if (a.end as f64) > w {
                    self.active.remove(i);
                    evs.push((
                        w,
                        0,
                        OutEvent {
                            frame: map.frame(w, s, offset),
                            channel: a.channel,
                            key: a.key,
                            velocity: 0,
                            on: false,
                        },
                    ));
                } else {
                    i += 1;
                }
            }
        }
        evs.sort_by(|a, b| {
            (a.0, a.1)
                .partial_cmp(&(b.0, b.1))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        self.outbox.extend(evs.into_iter().map(|(_, _, e)| e));
    }

    /// Drives the scheduler for one engine block: `tracks` the tracks to send (or none),
    /// `enabled` whether the live output is on, `pos` the engine's state, `block_start`
    /// the block's first host frame and `block_len` its host frames.
    pub fn advance(
        &mut self,
        tracks: Option<&LiveTracks>,
        enabled: bool,
        pos: &EnginePos,
        block_start: f64,
        block_len: f64,
    ) {
        // A rebuild: the tracks' identity changed. The notes on are let go at the
        // current frame, and the cursor restarts at the position.
        let ptr = tracks.map(|t| t as *const LiveTracks as usize);
        if ptr != self.tracks_ptr {
            self.flush(block_start.round().max(0.0) as u64);
            self.tracks_ptr = ptr;
            self.next = vec![0; tracks.map_or(0, |t| t.tracks.len())];
            self.started = false;
            self.wrapped = false;
        }
        // Suppressed: not enabled, not playing, the preview, or no tracks. A suppressed
        // block lets go of the notes on, once.
        if !enabled || !pos.playing || pos.preview || tracks.is_none() {
            self.flush(block_start.round().max(0.0) as u64);
            self.started = false;
            return;
        }
        let tracks = tracks.unwrap();
        let now = block_start.round().max(0.0) as u64;
        // The position jumped since the last block (a seek, or a locate): back, or
        // forward by more than a block advances (a block advances a few ticks at any
        // sane tempo; 16 ticks is far above it and far below a seek). The cursor
        // restarts at the position and the notes on are let go. A loop wrap's
        // continuation is not a jump: the last block wrapped and the position is near
        // the loop start.
        let jumped = self.started
            && (pos.pos_before < self.last_pos - 0.001 || pos.pos_before > self.last_pos + 16.0);
        let loop_continuation = self.wrapped
            && pos.loop_on
            && pos.pos_before >= pos.loop_start as f64
            && pos.pos_before <= pos.loop_start as f64 + 16.0;
        if jumped && !loop_continuation {
            self.flush(now);
            self.seek_to(tracks, tick_of(pos.pos_before, pos.song_mode));
        } else if !self.started {
            // The first block: the cursor starts at the position.
            self.seek_to(tracks, tick_of(pos.pos_before, pos.song_mode));
        }
        // The spans the block covers, in the tracks' coordinate, with the ticks before
        // each span in the block, the block's covered ticks, and the wrap cut (the tick
        // a loop or bar wrap cuts the notes at, for the span that ends one).
        let mut spans: Vec<Span> = Vec::new();
        // the block's covered ticks: every path below that reaches the spans assigns
        // it, so it has no initial value
        let total: f64;
        let mut wrapped = false;
        let mut song_ended = false;
        if pos.song_mode {
            let before = pos.pos_before;
            let after = pos.pos_after;
            if after >= before {
                spans.push(Span {
                    start: before,
                    end: after,
                    offset: 0.0,
                    cut: None,
                });
                total = after - before;
            } else if pos.loops_after > pos.loops_before
                && pos.loop_on
                && pos.loop_end > pos.loop_start
            {
                // the loop wrapped: the end of the loop, then its start
                let end = pos.loop_end as f64;
                let start = pos.loop_start as f64;
                spans.push(Span {
                    start: before,
                    end,
                    offset: 0.0,
                    cut: Some(end),
                });
                spans.push(Span {
                    start,
                    end: after,
                    offset: end - before,
                    cut: None,
                });
                total = (end - before) + (after - start);
                wrapped = true;
            } else if after == 0.0 {
                // the song ended: the engine stopped and located to 0. The notes up
                // to where it would have reached played; the notes on are let go at
                // the block's end.
                spans.push(Span {
                    start: before,
                    end: pos.would_be_after,
                    offset: 0.0,
                    cut: None,
                });
                total = pos.would_be_after - before;
                song_ended = true;
            } else {
                // a seek inside the block (a locate): restart at the new position
                self.flush(now);
                self.seek_to(tracks, tick_of(after, true));
                self.last_pos = after;
                self.started = true;
                self.wrapped = false;
                return;
            }
        } else {
            // pattern mode: the position grows unboundedly, the tick is its bar
            let before = pos.pos_before.rem_euclid(BAR);
            let after = pos.pos_after.rem_euclid(BAR);
            if pos.pos_after >= pos.pos_before {
                if after >= before {
                    spans.push(Span {
                        start: before,
                        end: after,
                        offset: 0.0,
                        cut: None,
                    });
                    total = after - before;
                } else {
                    // the bar line: the end of the bar, then its start
                    spans.push(Span {
                        start: before,
                        end: BAR,
                        offset: 0.0,
                        cut: Some(BAR),
                    });
                    spans.push(Span {
                        start: 0.0,
                        end: after,
                        offset: BAR - before,
                        cut: None,
                    });
                    total = (BAR - before) + after;
                }
            } else {
                // a seek (a locate): restart at the new position
                self.flush(now);
                self.seek_to(tracks, after);
                self.last_pos = pos.pos_after;
                self.started = true;
                self.wrapped = false;
                return;
            }
        }
        let map = FrameMap {
            total,
            block_start,
            block_len,
        };
        for (idx, span) in spans.iter().enumerate() {
            self.emit_span(tracks, span, &map);
            // A wrap: the second span restarts the loop or the bar, so the cursor
            // restarts at its start — the notes there play again each pass.
            if idx == 0 && spans.len() == 2 {
                let restart = if pos.song_mode {
                    pos.loop_start as f64
                } else {
                    0.0
                };
                self.seek_to(tracks, restart);
            }
        }
        // The song ended: the notes on are let go at the block's end.
        if song_ended {
            self.flush((block_start + block_len).round().max(0.0) as u64);
        }
        self.last_pos = pos.pos_after;
        self.started = true;
        self.wrapped = wrapped;
    }
}

/// The tick in the tracks' coordinate of the raw position `pos`: the position itself in
/// song mode, its bar in pattern mode.
fn tick_of(pos: f64, song_mode: bool) -> f64 {
    if song_mode { pos } else { pos.rem_euclid(BAR) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::live_out::{LiveNote, LiveTrack, LiveTracks};

    /// A track of one note a bar, `key` at `start` for `len` ticks, on `channel`.
    fn track(channel: u8, key: u8, start: u32, len: u32) -> LiveTrack {
        LiveTrack {
            channel,
            notes: vec![LiveNote {
                start,
                end: start + len,
                key,
                velocity: 100,
            }],
        }
    }

    fn tracks(song_mode: bool, length: u32, ts: Vec<LiveTrack>) -> LiveTracks {
        LiveTracks {
            tracks: ts,
            length,
            song_mode,
        }
    }

    /// A block at `start` ticks, advancing `adv` ticks, over `block_len` host frames.
    fn pos(before: f64, adv: f64, song_mode: bool) -> EnginePos {
        EnginePos {
            playing: true,
            preview: false,
            song_mode,
            loop_on: false,
            loop_start: 0,
            loop_end: 768,
            pos_before: before,
            pos_after: before + adv,
            would_be_after: before + adv,
            loops_before: 0,
            loops_after: 0,
        }
    }

    #[test]
    fn song_span_emits_on_and_off() {
        let t = tracks(true, 768, vec![track(0, 60, 10, 24)]);
        let mut out = LiveOut::new();
        // the block covers ticks 0..48 over 64 host frames: the note-on at tick 10 is
        // due at frame 10/48*64, the off at tick 34 at frame 34/48*64
        out.advance(Some(&t), true, &pos(0.0, 48.0, true), 0.0, 64.0);
        let evs = out.take(64);
        assert_eq!(evs.len(), 2);
        assert_eq!(
            evs[0],
            OutEvent {
                frame: 13,
                channel: 0,
                key: 60,
                velocity: 100,
                on: true
            }
        );
        assert_eq!(
            evs[1],
            OutEvent {
                frame: 45,
                channel: 0,
                key: 60,
                velocity: 0,
                on: false
            }
        );
    }

    #[test]
    fn loop_wrap_emits_both_sides() {
        // the notes are by start tick: one at the loop's restart, one at its end
        // (the end note spans the loop end, so the wrap cuts it)
        let t = tracks(true, 1536, vec![track(1, 62, 4, 24), track(0, 60, 760, 24)]);
        let mut out = LiveOut::new();
        // the first block positions the cursor at tick 750 (the note at 4 is behind
        // it, the note at 760 ahead)
        out.advance(Some(&t), true, &pos(750.0, 10.0, true), 0.0, 64.0);
        assert!(out.take(64).is_empty());
        // the block wraps the loop 0..768: it covers 760..768 then 0..8
        let mut p = pos(760.0, 16.0, true);
        p.loop_on = true;
        p.loop_start = 0;
        p.loop_end = 768;
        p.pos_after = 8.0;
        p.loops_before = 0;
        p.loops_after = 1;
        out.advance(Some(&t), true, &p, 64.0, 64.0);
        let evs = out.take(128);
        // the note at 760 is on at the block's start, cut at the loop end (its end,
        // 784, is past the loop), and the note at 4 is on in the second span
        assert_eq!(evs.len(), 3);
        assert_eq!(
            evs[0],
            OutEvent {
                frame: 64,
                channel: 0,
                key: 60,
                velocity: 100,
                on: true
            }
        );
        assert_eq!(
            evs[1],
            OutEvent {
                frame: 96,
                channel: 0,
                key: 60,
                velocity: 0,
                on: false
            }
        );
        assert_eq!(
            evs[2],
            OutEvent {
                frame: 112,
                channel: 1,
                key: 62,
                velocity: 100,
                on: true
            }
        );
    }

    #[test]
    fn pattern_bar_wrap_repeats() {
        let t = tracks(false, 768, vec![track(0, 60, 4, 24)]);
        let mut out = LiveOut::new();
        out.advance(Some(&t), true, &pos(0.0, 1.0, false), 0.0, 64.0);
        let _ = out.take(64);
        // the block crosses the bar line: 760..768 then 0..8 — the note at tick 4
        // is on in the second span (the bar restarted)
        out.advance(Some(&t), true, &pos(760.0, 16.0, false), 64.0 * 11.0, 64.0);
        let evs = out.take(64 * 12 + 64);
        assert_eq!(evs.len(), 1);
        assert!(evs[0].on && evs[0].key == 60);
    }

    #[test]
    fn seek_flushes_and_restarts() {
        let t = tracks(
            true,
            1536,
            vec![track(0, 60, 10, 100), track(0, 62, 500, 24)],
        );
        let mut out = LiveOut::new();
        out.advance(Some(&t), true, &pos(0.0, 48.0, true), 0.0, 64.0);
        let evs = out.take(64);
        assert_eq!(evs.len(), 1);
        assert!(evs[0].on && evs[0].key == 60);
        // a seek back to tick 400: the note on is let go at the block's start frame,
        // and the cursor restarts at 400 (the note at 500 is still ahead)
        out.advance(Some(&t), true, &pos(400.0, 48.0, true), 64.0, 64.0);
        let evs = out.take(128);
        assert_eq!(evs.len(), 1);
        assert!(!evs[0].on && evs[0].key == 60 && evs[0].frame == 64);
        // the next block covers 448..496: nothing (the note at 500 is not covered)
        out.advance(Some(&t), true, &pos(448.0, 48.0, true), 128.0, 64.0);
        assert!(out.take(192).is_empty());
        // the block covering 496..544 turns the note at 500 on, and off at 524 (its
        // end is inside the same span)
        out.advance(Some(&t), true, &pos(496.0, 48.0, true), 192.0, 64.0);
        let evs = out.take(256);
        assert_eq!(evs.len(), 2);
        assert!(evs[0].on && evs[0].key == 62 && evs[0].frame == 197);
        assert!(!evs[1].on && evs[1].key == 62 && evs[1].frame == 229);
    }

    #[test]
    fn disabled_flushes() {
        let t = tracks(true, 768, vec![track(0, 60, 10, 100)]);
        let mut out = LiveOut::new();
        out.advance(Some(&t), true, &pos(0.0, 48.0, true), 0.0, 64.0);
        assert_eq!(out.take(64).len(), 1);
        // turning the output off lets the note go at the block's start frame, and
        // nothing more is sent while off
        out.advance(Some(&t), false, &pos(48.0, 48.0, true), 64.0, 64.0);
        let evs = out.take(128);
        assert_eq!(evs.len(), 1);
        assert!(!evs[0].on && evs[0].key == 60);
        out.advance(Some(&t), false, &pos(96.0, 48.0, true), 128.0, 64.0);
        assert!(out.take(192).is_empty());
    }

    #[test]
    fn song_end_emits_the_last_notes() {
        let t = tracks(
            true,
            1536,
            vec![track(0, 60, 10, 24), track(0, 62, 760, 100)],
        );
        let mut out = LiveOut::new();
        out.advance(Some(&t), true, &pos(0.0, 48.0, true), 0.0, 64.0);
        assert_eq!(out.take(64).len(), 2);
        // the cursor reaches tick 750 (the note at 760 is ahead)
        out.advance(Some(&t), true, &pos(750.0, 10.0, true), 64.0, 64.0);
        assert!(out.take(128).is_empty());
        // the song ends mid-block at tick 760: the engine would have reached 761.5,
        // but it stopped and located to 0. The note at 760 is on, and let go at the
        // block's end (its end, 860, is past the song end).
        let mut p = pos(760.0, 1.5, true);
        p.pos_after = 0.0;
        p.would_be_after = 761.5;
        out.advance(Some(&t), true, &p, 128.0, 64.0);
        let evs = out.take(192);
        assert_eq!(evs.len(), 2);
        assert!(evs[0].on && evs[0].key == 62 && evs[0].frame == 128);
        assert!(!evs[1].on && evs[1].key == 62 && evs[1].frame == 192);
    }

    #[test]
    fn rebuild_resets_the_cursor() {
        let t1 = tracks(true, 768, vec![track(0, 60, 10, 100)]);
        let t2 = tracks(true, 768, vec![track(0, 62, 20, 24)]);
        let mut out = LiveOut::new();
        out.advance(Some(&t1), true, &pos(0.0, 48.0, true), 0.0, 64.0);
        let evs = out.take(64);
        assert_eq!(evs.len(), 1);
        assert!(evs[0].on && evs[0].key == 60);
        // the tracks are replaced mid-song: the note on is let go at the block's
        // start frame, and the new tracks' cursor restarts at the position (the note
        // at 20 is already passed)
        out.advance(Some(&t2), true, &pos(48.0, 48.0, true), 64.0, 64.0);
        let evs = out.take(128);
        assert_eq!(evs.len(), 1);
        assert!(!evs[0].on && evs[0].key == 60 && evs[0].frame == 64);
    }
}
