//! The plugin's process side (task-197, task-198): the engine in 64-frame blocks for any host
//! buffer size, with the host's parameter changes, MIDI events and transport, and the
//! resampler when the host is not at 44.1 kHz (`docs/plugin.md` sections 4 and 8).
//!
//! # Timing
//!
//! The engine runs in calls of one block ([`BLOCK`] frames, `orb_player::Audio` made with
//! `Player::with_call_frames`). Host frame `j` (counted from the activation) plays engine frame
//! `j - 64`: one block is rendered ahead. The reported latency ([`Core::latency`]) adds the
//! engine path delays to that block (DW decimator, vinyl, mastering limiter), so after the
//! host's compensation the longest path lands on the grid and block `m`'s drums play early
//! by the declared DW skew. A host event at frame `t` (a parameter change, a MIDI message) reaches
//! the first block with `64m >= t`, never an earlier one (task-227, the user's decision of
//! 2026-11-16): before applying it the blocks that start before `t` are rendered, ahead of their
//! time if need be (at most one beyond the one being handed out); a block is otherwise rendered
//! when its first frame is due. An event sounds 0 to 63 frames late, never early (an early one lost
//! its start at a realtime start off the block grid, where the host drops what comes before the
//! play position), and the output is a function of the events' times alone, not of the host's
//! buffer sizes.
//!
//! With a resampler ([`Resampler`]) host frame `j` plays the engine at
//! `j * 44100 / rate - (64 + W)`; the blocks whose first frame plays at or before host frame
//! `t - 1` after the compensation are rendered before an event at `t`
//! ([`Resampler::render_before`]), the others when a host frame needs them.
//!
//! # Parameters
//!
//! Each call gets every parameter's value. One that differs from the value seen in the call
//! before is a change at the call's first frame: it is sent as the panel's message
//! ([`params::command`]) unless the engine already holds that value (a song's out-of-range
//! byte that the value stands for is kept).
//!
//! # The mode and the preview (task-217)
//!
//! The mode ([`crate::instance::Mode`]) and the preview are the main thread's settings
//! ([`Shared`]), read before each block. Outside the preview, the pattern modes (Latch and
//! Gate) play the song only while the host plays and stop it when the host stops (Gate also
//! while a gate note is held); note mode keeps it stopped. The
//! preview (the panel's Play) plays the song free-running (its step does not follow the host's
//! position) at the host's tempo (the song's when the host reports none), with the preview
//! set's values: entering it applies them, a change of the set is applied at the next block,
//! and leaving it applies the parameters' latest values. While it runs, host notes, the
//! Standard Mapping and parameter changes are ignored (the changes are kept for its end; the
//! MIDI LED still counts the messages).
//!
//! # Host sync (task-198)
//!
//! Each call records the host's transport at its first frame ([`HostTransport`]). Engine block
//! `m` belongs to host timeline frame `h = 64m * rate / 44100`; before it renders, the host's
//! tempo and position at `h` are taken from the last record that starts at or before `h`
//! (extrapolated at its tempo while the host plays, from the first record of the run of
//! records that agree with it, `HostClock`; adaptado de OpenRB-338 task-263):
//!
//! - the tempo (song msg 35 `{4, v}`) is the host's, rounded to BPM*1000, or the song's when the
//!   host reports none;
//! - in pattern mode while the host plays, the position follows the host's, 192 ticks per quarter
//!   note: when the host starts (or pattern mode or the preview's end comes while it plays) the
//!   song is stopped, located to the host's tick and played again; when the position jumps (a seek,
//!   a loop) by a step or more ([`HOST_TICK_DEADBAND`]) from where the last block's position and
//!   the tempo put it, the song is located there; otherwise only the position is set
//!   (`Command::Position`), as the original's TopHat sync does in every audio call (`sub_1001C2F4`,
//!   `docs/plugin.md` section 8);
//! - while the host is stopped the song is stopped (no sound in pattern mode);
//! - in note mode the song is stopped, and the note-mode clock (`Command::NoteClock`, task-242)
//!   gives the PCF its tick: the host's, set before each block, while the host plays with a
//!   position, and free-running at the tempo from where it was otherwise.
//!
//! # MIDI
//!
//! A note-on 0..31 on channel 1..4 (303-1, 303-2, 808, 909) in Latch Pattern Mode selects
//! that section's pattern: the pattern controller (as the panel's message), then, while the song
//! plays, slot 2 on that device (`Command::Relocate`), which takes a pending pattern at once
//! where the panel's waits for the bar line; with the host stopped only the selection changes.
//! A note-off does nothing. In Gate Pattern Mode (task-218, `docs/plugin.md` section 11) the
//! notes 0..31 held on a channel open that section's pattern gate (`Command::Gate`) on the last
//! one's pattern, and the section is silent while none is held; with the host stopped the first
//! open gate plays the song from step 1, free-running. In note mode (task-200) a note-on or
//! note-off on those channels plays the device (`Command::Note`, `docs/plugin.md` section 9),
//! whatever the host's transport does; there an all-notes-off or all-sound-off (CC 123, CC 120)
//! on one of those channels, and the host's stop, let go of the notes held (task-258). A fresh
//! single-machine plugin starts in note mode with the omni keyboard on, so its track's notes
//! play it at once; the rack starts in Song Mode.
//!
//! Playing live (Options > MIDI ao vivo): in Song Mode a held note on a 303's channel transposes
//! that 303's pattern (note 36 is the written pitch, ±24 semitones, releasing returns; the
//! latch setting keeps it until the next note), and in Latch/Gate the notes past the pattern
//! keys do the same. Pitch bend, the mod wheel (CC 1, an offset on its target knob, cutoff by
//! default), aftertouch and the sustain pedal (CC 64) act on the section's 303 from its channel,
//! from any channel with the omni keyboard on (the focused section), and from the remote
//! channel (the focused 303). While Remote MIDI Control is on — a fresh instance's default —
//! a section channel also takes its CCs: the General MIDI aliases (74 cutoff, 71 resonance,
//! 75 decay on a 303; 7 volume and 10 pan on the section's mixer channel) and the Standard
//! Mapping's knobs read as that section's ([`section_control_change`]). Every other message
//! goes, when Remote MIDI Control is on, to the Standard Mapping on the remote channel (default
//! 16, [`crate::instance::Shared`]), whose meanings the aliases never touch; of its actions the
//! controls are applied, the transport ones (Play, Stop, Record, Locate) are not: the transport
//! is the host's. The preview ignores every message and suspends the live offsets, so it
//! auditions the song as written.
//!
//! MIDI Learn (`crate::learn`, `docs/plugin.md` section 8.2) sits before all of that, on the
//! channel as it arrived: an armed learn captures the next CC, and a bound (channel, CC)
//! drives its parameter with a soft takeover (the CC must cross the knob's value) and ~5 ms
//! of smoothing, winning over the section aliases and the Standard Mapping on its exact
//! channel. The host's automation lane is not written; automation moving the same knob makes
//! the CC pick it up again. Program Change 0..31 on channels 1..4 selects the section's
//! pattern (channel 5: the sampler/707's) when the host delivers one — not every host does
//! to a VST3, so the pattern parameters are the reliable way. The mode is a host parameter
//! too (`mode`): only a change of its value applies, so a state saved before it existed
//! loads with its saved mode governing until automation moves the parameter.
//!
//! # A full garbage queue (task-225)
//!
//! Every host event is applied at once (`Audio::apply_now`), even while the garbage queue is
//! full of what the main thread's edits, loads and mods handed back and has not collected yet:
//! none of the process side's commands carries a box, and orb-player refuses only those that
//! do (`Audio::room_for`; a song's Play while it is pending finds the slot kept for it). The
//! main thread's commands wait in their queue, in order, from the first one with a box that
//! does not fit.
//!
//! Nothing here allocates, frees or locks: the queues and the snapshot are orb-player's
//! lock-free ones, the parameter table is a constant, and the buffers are made at activation.

use std::sync::Arc;

use orb_engine::frame::{Gate, LiveControl, NoteClock, OutputRouting, TAP_WIDTH};
use orb_engine::seq::TEMPO_STEP;
use orb_player::midi::{Action, Message, StandardMapping, Timed, section_control_change};
use orb_player::{Audio, Command, TimedMidi};

use crate::instance::{Mode, ROWS, Shared};
use crate::learn::{MAX_BINDINGS, Pickup};
use crate::live_out::{EnginePos, LiveOut, OutEvent};
use crate::params::{self, COUNT, SPECS};
use crate::resample::{Blocks, ENGINE_RATE, Resampler};

/// The frames of one engine block, and of the reported latency at 44.1 kHz.
pub const BLOCK: usize = 64;

pub use crate::routing::{AUX_OUTPUTS, DEVICE_OUTPUTS};

/// The host's aux output buffers of one call: `aux[k]` is tap k's left and right (as long as
/// the call's main output; the per-device outputs, task-256, then the drum outputs, task-300,
/// [`crate::routing`]), `None` when the host gave no buffer: such a bus is skipped.
pub type AuxOut<'a> = [Option<[&'a mut [f32]; 2]>; AUX_OUTPUTS];

/// One engine block as [`Blocks::next_block`] gives it: the main output, [`BLOCK`] frames of
/// interleaved stereo int16, and the per-channel taps, [`TAP_WIDTH`] f32 values per frame
/// ([`orb_player::Audio::taps`]).
pub struct BlockOut<'a> {
    pub main: &'a [i16],
    pub taps: &'a [f32],
}
/// The engine's ticks per quarter note (`docs/initial_investigation.md` section 5).
pub const TICKS_PER_BEAT: f64 = 192.0;
/// The host clock's deadband, in ticks: a jump smaller than one step (48 ticks at 192 a
/// quarter note) only sets the position, it does not relocate the song (the PR #8 clock's
/// `clock.rs:48`). A host whose reported position wobbles by a few ticks a block (PPQ
/// rounding, transport smoothing) would otherwise relocate every block, restarting the
/// devices and taking a pattern waiting for the bar line at once
/// (`tests/sync.rs: jitter_below_one_step_does_not_relocate`).
pub const HOST_TICK_DEADBAND: f64 = 48.0;
/// The transport records kept: more than the calls one block can lie back (a call has at least
/// one frame, and a block is at most the latency behind the call that renders it).
const RECORDS: usize = 1024;
/// The largest tick the plugin locates to.
const MAX_TICK: f64 = 1.0e9;
/// The MIDI actions one message can give (the Standard Mapping gives at most two).
const ACTIONS: usize = 8;
/// The channel mode messages that let go of note mode's held notes (task-258): All Sound Off
/// and All Notes Off.
const ALL_SOUND_OFF: u8 = 120;
const ALL_NOTES_OFF: u8 = 123;

/// What the host says about its transport at a call's first frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostTransport {
    pub playing: bool,
    /// BPM; `None` when the host reports none.
    pub tempo: Option<f64>,
    /// The position in quarter notes; `None` when the host reports none.
    pub pos_beats: Option<f64>,
}

/// How the song's position is derived from the host (the ModLoader's `ClockMode`):
/// Follow uses the host's position; FreeRun uses the internal clock when the host
/// plays but its position does not advance; Hold when the host is stopped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ClockMode {
    /// The host is stopped: the song holds its position.
    #[default]
    Hold,
    /// The host plays and its position advances: follow it.
    Follow,
    /// The host plays but its position is frozen or missing: advance by the internal
    /// clock at the host's tempo.
    FreeRun,
}

/// A host MIDI message at a frame of the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostEvent {
    pub frame: u32,
    pub message: Message,
}

/// The transport of the call that starts at host frame `start`.
#[derive(Clone, Copy, Debug, Default)]
struct Record {
    start: u64,
    t: HostTransport,
}

/// How far, in host frames, a call's position may lie from where the anchor's position and
/// tempo put it and still continue the anchor's run ([`HostClock`]): a thousandth of a frame,
/// far above the rounding of an f64 position (2^-52 relative) and far below any seek or loop.
const ANCHOR_TOLERANCE_FRAMES: f64 = 1.0e-3;

/// The host's position while it plays, extrapolated at its tempo (adaptado de OpenRB-338
/// task-263): the beat at host frame `h` is `p + (h - start) * bpm / 60 / rate` from an anchor,
/// a call that starts at host frame `start` at beat `p`. The anchor is the first call of a run
/// of calls that agree with it: the same tempo and a position within
/// [`ANCHOR_TOLERANCE_FRAMES`] of the anchor's extrapolated to the call's start. A call that
/// does not agree (a seek, a loop, a tempo change, a start) is the new anchor, and a host that
/// stops or reports no position ends the run. Each call's own position is a rounded f64 that
/// differs from the anchor's extrapolation by an ULP or two, so a block extrapolated from the
/// call in force came out on either side of an exact tick (768.0 or 767.9999999999999) by where
/// the host had split its calls; from the anchor the block's position depends on the host's
/// timeline alone.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct HostClock {
    /// The anchor's start, beat and BPM.
    anchor: Option<(u64, f64, f64)>,
}

impl HostClock {
    /// The beat at host frame `h` (at `rate`) for the call that starts at host frame `start` at
    /// beat `p` and `bpm` (positive, finite).
    pub(crate) fn beats(&mut self, start: u64, p: f64, bpm: f64, rate: u32, h: f64) -> f64 {
        let at = |(s, b, t): (u64, f64, f64), x: f64| b + (x - s as f64) * t / 60.0 / rate as f64;
        let keeps = self.anchor.is_some_and(|a| {
            a.2 == bpm
                && a.0 <= start
                && (at(a, start as f64) - p).abs()
                    <= ANCHOR_TOLERANCE_FRAMES * bpm / 60.0 / rate as f64
        });
        if !keeps {
            self.anchor = Some((start, p, bpm));
        }
        at(self.anchor.unwrap_or((start, p, bpm)), h)
    }

    /// The host stops or reports no position: the run ends.
    pub(crate) fn reset(&mut self) {
        self.anchor = None;
    }
}

/// The notes 0..31 held on one section's channel in Gate Pattern Mode, oldest first.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    notes: [u8; 32],
    len: usize,
}

impl Held {
    /// The note that selects the pattern: the last one pressed of those still held.
    fn top(&self) -> Option<u8> {
        self.len.checked_sub(1).map(|i| self.notes[i])
    }

    /// Removes `note`; whether it was held.
    fn remove(&mut self, note: u8) -> bool {
        let Some(i) = self.notes[..self.len].iter().position(|&n| n == note) else {
            return false;
        };
        self.notes.copy_within(i + 1..self.len, i);
        self.len -= 1;
        true
    }

    /// `note` (0..31) is pressed: it becomes the last one.
    fn press(&mut self, note: u8) {
        self.remove(note);
        self.notes[self.len] = note;
        self.len += 1;
    }

    /// Any note is pressed (a transpose key): it becomes the last one,
    /// forgetting the oldest when the stack is full.
    fn press_any(&mut self, note: u8) {
        self.remove(note);
        if self.len == self.notes.len() {
            self.notes.copy_within(1.., 0);
            self.len -= 1;
        }
        self.notes[self.len] = note;
        self.len += 1;
    }
}

/// The engine and its block source.
struct Engine {
    audio: Audio,
    /// The mode, as of the last block or message.
    mode: Mode,
    /// The pattern gates are in use (Gate Pattern Mode outside the preview).
    gating: bool,
    /// The notes held on each section's channel while gating.
    held: [Held; 4],
    /// The preview ran in the last block.
    preview: bool,
    /// The parameters' values as last seen (the host's).
    host: [i32; COUNT],
    /// The preview set's values as last applied.
    shown: [i32; COUNT],
    /// The commands `Audio::apply_now` refused. It refuses only a command that carries a box
    /// and finds the garbage queue full (`Audio::room_for`), and the process side sends none,
    /// so this stays 0 (task-225); a diagnostic.
    dropped: u64,
    /// The parameter messages sent ([`Engine::apply_one`]); a diagnostic (task-275).
    param_messages: u64,
    /// The host rate.
    rate: u32,
    /// The blocks rendered.
    blocks: u64,
    /// The transport records, a ring; `next` the next slot, `len` the records held.
    records: Box<[Record]>,
    next: usize,
    len: usize,
    /// The host's position from the records (task-263).
    clock: HostClock,
    /// The block before followed the host's position, which was `last_tick`.
    following: bool,
    last_tick: f64,
    /// The host's position (quarter notes) at the block before, for the rolling check
    /// ([`Engine::clock_mode`]); `None` when the host reported none.
    last_pos_beats: Option<f64>,
    /// The start frame of the record the clock mode was computed from; `None` before the
    /// first record. A new record (a new process call) is the only new information:
    /// within a call the transport does not change.
    last_rec_start: Option<u64>,
    /// The host's playing, from the flag or from its position rolling.
    clock_playing: bool,
    /// The clock mode of the block before.
    clock_mode: ClockMode,
    /// The host played at the block before (its record's transport): its stop lets go of
    /// note mode's held notes (task-258).
    host_was_playing: bool,
    /// The newest song seen (the player's load count when it came) and its own tempo,
    /// BPM*1000.
    song: Option<u64>,
    song_tempo: u32,
    mapping: StandardMapping,
    actions: Vec<Timed<Action>>,
    /// The transpose keys held on each 303's channel, oldest first.
    transpose_held: [Held; 2],
    /// The live controls as last sent, so a song load or a settings change
    /// can send them again to the new engine: each 303's transpose, bend
    /// (raw 14-bit, centre 8192), mod wheel and aftertouch amounts, and
    /// each section's sustain pedal.
    transpose: [i8; 2],
    bend_raw: [u16; 2],
    mod_wheel: [u8; 2],
    aftertouch: [u8; 2],
    sustain: [bool; 4],
    /// What [`Engine::sync_live_controls`] last sent, as (song loads,
    /// continuous velocity, mod target, aftertouch target, bend range,
    /// transpose latch, preview suspends); `None` before the first send.
    live_sent: Option<(u64, bool, u8, u8, u8, bool, bool)>,
    /// The MIDI Learn map as last read (`crate::learn`), each slot's
    /// soft takeover and smoothing, and the value each slot last
    /// applied (-1: none). A slot whose binding changed starts its
    /// takeover again.
    learn_map: [Option<(u8, u8, usize)>; MAX_BINDINGS],
    learn_pickup: [Pickup; MAX_BINDINGS],
    learn_value: [i32; MAX_BINDINGS],
    shared: Arc<Shared>,
    /// The controller map's routing state (focused instrument,
    /// bank, smoothing): one instance in the plugin.
    controller_routing: orb_player::controllers::ControllerRouting,
    /// The controller map (Options > Controladora), owned by
    /// the process side: the editor writes it through the
    /// triple buffer, no lock in `process` (task-409).
    controller_out: triple_buffer::Output<Option<orb_controllers::compiled::CompiledMap>>,
    /// The hash of the controller map id the pickup was seeded
    /// for (`None`: no map / not seeded yet; a hash, so seeding
    /// allocates no `String`).
    controller_seeded: Option<u64>,
    /// The live MIDI output's scheduler.
    live_out: LiveOut,
}

impl Engine {
    fn send(&mut self, c: Command) {
        if self.audio.apply_now(c).is_err() {
            self.dropped += 1;
        }
    }

    /// The song plays: Play when it is stopped, or when a song loaded over the playing one
    /// waits (pending) for Play, which switches to it.
    fn ensure_playing(&mut self) {
        let a = &self.audio;
        if !a.current().playing() || a.has_pending() {
            self.send(Command::Play);
        }
    }

    /// The song is stopped (song msg 35 `{1,0}`, which locates to the bar start). A song
    /// loaded over the playing one is switched to first, so that the newest song is the one
    /// stopped.
    fn ensure_stopped(&mut self) {
        if self.audio.has_pending() {
            self.send(Command::Play);
        }
        if self.audio.current().playing() {
            self.send(Command::Stop);
        }
    }

    /// Whether the preview runs or is about to (the main thread has turned it on).
    fn previewing(&self) -> bool {
        self.preview || self.shared.previewing()
    }

    /// Parameter `i` at `v`: its message unless the engine already plays it.
    fn apply_one(&mut self, i: usize, v: i32) {
        let s = &SPECS[i];
        let holds = params::engine_byte(self.audio.newest(), s.target)
            .is_some_and(|b| params::value_of(s, b) == v);
        if holds {
            return;
        }
        if let Some(c) = params::command(s, v) {
            self.param_messages += 1;
            self.send(c);
        }
    }

    /// Every parameter at `values` (entering or leaving the preview).
    fn apply_all(&mut self, values: &[i32; COUNT]) {
        for (i, &v) in values.iter().enumerate() {
            self.apply_one(i, v);
        }
    }

    /// The gate of section `c` as its held notes say (gating), else off.
    fn gate_of(&self, c: usize) -> Gate {
        if !self.gating {
            return Gate::default();
        }
        let top = self.held[c].top();
        Gate {
            on: true,
            open: top.is_some(),
            pattern: top.unwrap_or(0),
        }
    }

    /// Sends section `c`'s gate; an open one first shows its pattern on the panel (the pattern
    /// controller's message, as a Latch Pattern Mode note; the parameter does not change).
    fn send_gate(&mut self, c: usize) {
        let device = ROWS[c];
        let gate = self.gate_of(c);
        if gate.open {
            self.send(Command::DeviceParam {
                device,
                ctrl: 1,
                value: gate.pattern,
            });
        }
        self.send(Command::Gate { device, gate });
    }

    /// The pattern gates follow the mode and the preview: Gate Pattern Mode outside the preview
    /// closes the four gates (no note is held yet), anything else turns them off (the original's
    /// path); either change forgets the held notes. Any engine gate that is not as it should
    /// be is sent again: a newly loaded song's (its gates are off).
    fn gates(&mut self) {
        let want = self.mode == Mode::Gate && !self.previewing();
        if want != self.gating {
            self.held = Default::default();
            self.gating = want;
        }
        for c in 0..ROWS.len() {
            let g = if want {
                self.gate_of(c)
            } else {
                Gate::default()
            };
            if self.audio.newest().frame.devices.channels[c].gate() != g {
                self.send_gate(c);
            }
        }
    }

    /// Whether a section's gate is open.
    fn any_open(&self) -> bool {
        self.gating && self.held.iter().any(|h| h.len > 0)
    }

    /// A gate note on section `c`'s channel: a note-on (`on`) opens the gate on its pattern or
    /// switches it there; a note-off of the last note pressed falls back to the newest note
    /// still held, or closes the gate. With the song stopped (the host stopped), the first open
    /// gate starts it at step 1.
    fn gate_note(&mut self, c: usize, note: u8, on: bool) {
        let top = self.held[c].top();
        if on {
            self.held[c].press(note);
        } else if !self.held[c].remove(note) {
            return;
        }
        if self.held[c].top() == top {
            return;
        }
        self.send_gate(c);
        if self.held[c].len > 0
            && !self.host_playing()
            && !self.audio.has_pending()
            && !self.audio.current().playing()
        {
            // the host is stopped and nothing plays: a held note plays its pattern from step 1,
            // free-running at the host's tempo (`sync`); a gate that opens while another
            // section plays joins it in step (the user, 2026-11-16)
            self.send(Command::Locate(0));
            self.send(Command::Play);
        }
    }

    /// Before a block: the mode, and the preview's entry, exit and changes (task-217).
    fn modes(&mut self) {
        let mode = self.shared.mode();
        if mode != self.mode {
            // the mode changed; the engine's song mode follows it (Song: the song plays, its
            // arrangement and automations; otherwise the current pattern)
            if (mode == Mode::Song) != (self.mode == Mode::Song) {
                self.send(Command::SongMode(mode == Mode::Song));
            }
            // a mode change lets go of the transpose: the pattern plays at
            // its written pitch until a note asks again
            self.transpose_held = Default::default();
            for section in 0..2usize {
                if self.transpose[section] != 0 {
                    self.live(section, LiveControl::Transpose(0));
                }
            }
            self.mode = mode;
        }
        let preview = self.shared.previewing();
        if preview != self.preview {
            self.preview = preview;
            self.following = false;
            if preview {
                for (i, v) in self.shown.iter_mut().enumerate() {
                    *v = self.shared.preview_value(i);
                }
                let v = self.shown;
                self.apply_all(&v);
            } else {
                // back to the host's values, the latest ones
                let v = self.host;
                self.apply_all(&v);
            }
        } else if preview {
            for i in 0..COUNT {
                let v = self.shared.preview_value(i);
                if v != self.shown[i] {
                    self.shown[i] = v;
                    self.apply_one(i, v);
                }
            }
        }
        self.gates();
    }

    fn record(&mut self, start: u64, t: HostTransport) {
        self.records[self.next] = Record { start, t };
        self.next = (self.next + 1) % RECORDS;
        self.len = (self.len + 1).min(RECORDS);
    }

    /// The record in force at host frame `h`: the newest that starts at or before it, else the
    /// oldest held.
    fn record_at(&self, h: f64) -> Record {
        let mut oldest = Record::default();
        for k in 1..=self.len {
            let r = self.records[(self.next + RECORDS - k) % RECORDS];
            if r.start as f64 <= h {
                return r;
            }
            oldest = r;
        }
        oldest
    }

    /// Whether the host plays in the current call (its newest record): the next block's
    /// [`Engine::sync`] then starts the song itself, at the host's position.
    fn host_playing(&self) -> bool {
        self.len > 0 && self.records[(self.next + RECORDS - 1) % RECORDS].t.playing
    }

    /// The host's playing and clock mode this block (the ModLoader's `update_clock_mode`):
    /// `playing` from the host's flag, or from its position rolling — a host that omits
    /// `isPlaying` still rolls the playhead by about one buffer — while a locate is a
    /// jump, not play. The check runs per RECORD (a new process call), not per block:
    /// within a call the transport does not change, and the position advance is measured
    /// over the host frames between the records' starts. Follow when the position moves
    /// (rolling, a jump, a wobble — the locate deadband below decides whether to
    /// relocate), on a transport start, or on the first record; FreeRun only when the
    /// host plays but its position does not move at all; Hold when it is stopped.
    /// Updates `last_rec_start`, `last_pos_beats`, `clock_playing` and `clock_mode`.
    fn clock_mode(&mut self, rec: &Record, tempo: u32) -> (bool, ClockMode) {
        if self.last_rec_start == Some(rec.start) {
            return (self.clock_playing, self.clock_mode);
        }
        let frames = match self.last_rec_start {
            Some(prev) => rec.start.saturating_sub(prev) as f64,
            None => 0.0,
        };
        let expected = frames * (tempo as f64 / 1000.0) / 60.0 / self.rate as f64;
        let (rolling, frozen) = match (rec.t.pos_beats, self.last_pos_beats) {
            (Some(p), Some(prev)) if p.is_finite() => {
                let delta = p - prev;
                let rolling =
                    delta > 1e-9 && (delta - expected).abs() < 1e-4f64.max(expected * 0.5);
                (rolling, delta.abs() < 1e-9)
            }
            _ => (false, false),
        };
        let playing = rec.t.playing || rolling;
        let mode = if !playing {
            ClockMode::Hold
        } else if !self.clock_playing || self.last_pos_beats.is_none() {
            // a transport start, or the first record: trust the new position
            ClockMode::Follow
        } else if frozen {
            // the host plays but its position does not move at all: the internal clock
            ClockMode::FreeRun
        } else {
            // any other movement — rolling, a jump, a wobble — is real position
            // information; the locate deadband below decides whether to relocate
            ClockMode::Follow
        };
        self.last_rec_start = Some(rec.start);
        self.last_pos_beats = rec.t.pos_beats.filter(|p| p.is_finite());
        self.clock_playing = playing;
        self.clock_mode = mode;
        (playing, mode)
    }

    /// Before block `blocks` renders: the tempo, whether the song plays, and the position while
    /// it follows the host.
    fn sync(&mut self) {
        let id = Some(self.audio.loads());
        if id != self.song {
            self.song = id;
            self.song_tempo = self.audio.newest().frame.seq.globals.tempo;
        }
        // the block's host timeline frame
        let h = (self.blocks * BLOCK as u64) as f64 * self.rate as f64 / ENGINE_RATE as f64;
        let rec = self.record_at(h);
        // the host's tempo also in the preview and while the host is stopped (hosts report it
        // then; the user, 2026-11-16); the song's only when the host reports none
        let host_tempo = rec.t.tempo.filter(|t| t.is_finite() && *t > 0.0);
        let tempo = match host_tempo {
            Some(t) => (t * 1000.0).round().clamp(1.0, u32::MAX as f64) as u32,
            None => self.song_tempo,
        };
        if self.audio.newest().frame.seq.globals.tempo != tempo {
            self.send(Command::Tempo(tempo));
        }
        // the host's playing, from its flag or from its position rolling (a host that omits
        // `isPlaying` still rolls the playhead); the clock mode follows it
        let (playing, mode) = self.clock_mode(&rec, tempo);
        // the host stops: note mode lets go of every held note, which a note-off the host
        // lost would otherwise keep sliding (task-258)
        if self.host_was_playing && !playing && self.mode == Mode::Note && !self.preview {
            self.notes_off_all();
        }
        self.host_was_playing = playing;
        let host_plays = self.mode.patterns() && playing;
        // the host's tick at `h` while it plays with a position, 192 a quarter note
        // `playing` is ours (the flag or the position rolling, `ClockMode`): the anchor's run
        // ends when the host is not playing by that measure, or reports no position
        let host_tick = match rec.t.pos_beats {
            Some(p) if playing && p.is_finite() => {
                let bpm = host_tempo.unwrap_or(tempo as f64 / 1000.0);
                let beats = self.clock.beats(rec.start, p, bpm, self.rate, h);
                Some((beats * TICKS_PER_BEAT).clamp(0.0, MAX_TICK))
            }
            _ => {
                self.clock.reset();
                None
            }
        };
        let tick = if !self.preview && host_plays {
            match mode {
                // Follow: the host's tick (Some: Follow requires a finite position).
                ClockMode::Follow => host_tick,
                // FreeRun: the host plays but its position is frozen or missing, so the
                // internal clock advances the song instead of freezing it on the same
                // pattern.
                ClockMode::FreeRun => {
                    Some((self.last_tick + tempo as f64 * TEMPO_STEP).clamp(0.0, MAX_TICK))
                }
                ClockMode::Hold => None,
            }
        } else {
            None
        };
        let tick = match tick {
            Some(t) => t,
            None => {
                self.following = false;
                self.audio.set_host_sync(false);
                // before the Stop note mode owes: a clock that starts takes the position the
                // playing song (the preview's) has reached, not the bar start the Stop locates to
                self.note_clock(host_tick);
                let fading = self.audio.newest().frame.gate_fade.contains(&true);
                if self.preview || host_plays || self.any_open() || fading {
                    // the preview, a host that plays without a position, or a held gate note
                    // with the host stopped (or the fade-out of the last one's close, which a
                    // Stop's slot 6 would cut): free-running
                    self.ensure_playing();
                } else {
                    // note mode, or a pattern mode with the host stopped: no pattern sounds
                    self.ensure_stopped();
                }
                return;
            }
        };
        self.note_clock(None);
        let at = tick as u32;
        if self.audio.has_pending() || !self.audio.current().playing() {
            // a song loaded over the playing one: switch to it, then start it cleanly
            if self.audio.has_pending() {
                self.send(Command::Play);
            }
            self.following = false;
        }
        if !self.following {
            // the host starts: a clean start at its position
            self.send(Command::Stop);
            self.send(Command::Locate(at));
            self.send(Command::Play);
        } else {
            let expected = self.last_tick + tempo as f64 * TEMPO_STEP;
            if (tick - expected).abs() >= HOST_TICK_DEADBAND {
                self.send(Command::Locate(at));
            }
        }
        self.send(Command::Position(tick));
        self.following = true;
        self.last_tick = tick;
        self.audio.set_host_sync(true);
    }

    /// The note-mode clock (task-242, `docs/plugin.md` 9.5), before the song's Stop the mode
    /// owes: in note mode outside the preview the PCF's tick is the host's (`host_tick`) while
    /// the host plays with a position, set before the block as pattern mode's
    /// `Command::Position`, and free-running at the tempo from where it was otherwise (a clock
    /// that starts takes the song's position, which a song still playing, the preview's, has
    /// not yet lost to the Stop's locate); in the pattern modes and the preview the clock is
    /// off.
    fn note_clock(&mut self, host_tick: Option<f64>) {
        let on = self.mode == Mode::Note && !self.preview;
        let running = self.audio.newest().frame.note_clock.is_some();
        let c = match (on, host_tick) {
            (true, Some(t)) => NoteClock::At(t),
            (true, None) if !running => NoteClock::Run,
            (false, _) if running => NoteClock::Off,
            _ => return,
        };
        self.send(Command::NoteClock(c));
    }

    /// Note mode's held notes on the four devices are let go (task-258).
    fn notes_off_all(&mut self) {
        for device in ROWS {
            self.send(Command::NotesOff(device));
        }
    }

    /// The channel of a channel message; `None` for a system message.
    fn channel_of(m: &Message) -> Option<u8> {
        Some(match *m {
            Message::NoteOff { channel, .. }
            | Message::NoteOn { channel, .. }
            | Message::PolyPressure { channel, .. }
            | Message::ControlChange { channel, .. }
            | Message::ProgramChange { channel, .. }
            | Message::ChannelPressure { channel, .. }
            | Message::PitchBend { channel, .. } => channel,
            Message::System { .. } | Message::RealTime(_) => return None,
        })
    }

    /// The message on another channel (a single's, the omni focus's).
    fn with_channel(m: Message, channel: u8) -> Message {
        match m {
            Message::NoteOff { note, velocity, .. } => Message::NoteOff {
                channel,
                note,
                velocity,
            },
            Message::NoteOn { note, velocity, .. } => Message::NoteOn {
                channel,
                note,
                velocity,
            },
            Message::PolyPressure { note, pressure, .. } => Message::PolyPressure {
                channel,
                note,
                pressure,
            },
            Message::ControlChange {
                controller, value, ..
            } => Message::ControlChange {
                channel,
                controller,
                value,
            },
            Message::ProgramChange { program, .. } => Message::ProgramChange { channel, program },
            Message::ChannelPressure { pressure, .. } => {
                Message::ChannelPressure { channel, pressure }
            }
            Message::PitchBend { value, .. } => Message::PitchBend { channel, value },
            m => m,
        }
    }

    /// The message as a single-machine plugin hears it: channel 1 (index 0)
    /// as the instance's section channel — or every channel, with the omni
    /// keyboard on (a fresh single's default) — the other section channels
    /// (another machine's) dropped, every other channel untouched for the
    /// remote mapping. `None` when the message is dropped.
    fn single_message(&self, m: Message) -> Option<Message> {
        let Some(target) = self.shared.single_channel() else {
            return Some(m);
        };
        let channel = Self::channel_of(&m)?;
        if self.shared.omni_focus() || channel == 0 {
            return Some(Self::with_channel(m, target));
        }
        if (1..=4).contains(&channel) && channel != target {
            return None;
        }
        Some(m)
    }

    /// One live control to a section, tracked so a song load or a settings
    /// change can send it again ([`Engine::sync_live_controls`]).
    fn live(&mut self, section: usize, control: LiveControl) {
        match control {
            LiveControl::Transpose(v) if section < 2 => self.transpose[section] = v,
            LiveControl::ModWheel { value, .. } if section < 2 => self.mod_wheel[section] = value,
            LiveControl::Aftertouch { value, .. } if section < 2 => {
                self.aftertouch[section] = value
            }
            LiveControl::Sustain(on) if section < 4 => self.sustain[section] = on,
            _ => {}
        }
        self.send(Command::LiveControl {
            device: ROWS[section],
            control,
        });
    }

    /// The bend of 303 `section` in semitones, at the settings' range.
    fn bend_semitones(&self, section: usize) -> f32 {
        (self.bend_raw[section] as f32 - 8192.0) / 8192.0 * self.shared.bend_range() as f32
    }

    /// Every live control as tracked (or zeroed, while the preview
    /// suspends them: the preview auditions the song as written).
    fn send_live_state(&mut self, suspended: bool) {
        let continuous = self.shared.continuous_velocity();
        for (section, &device) in ROWS.iter().enumerate() {
            self.send(Command::LiveControl {
                device,
                control: LiveControl::ContinuousVelocity(continuous),
            });
            self.send(Command::LiveControl {
                device,
                control: LiveControl::Sustain(!suspended && self.sustain[section]),
            });
        }
        for (section, &device) in ROWS[..2].iter().enumerate() {
            let (transpose, bend, wheel, touch) = if suspended {
                (0, 0.0, 0, 0)
            } else {
                (
                    self.transpose[section],
                    self.bend_semitones(section),
                    self.mod_wheel[section],
                    self.aftertouch[section],
                )
            };
            for control in [
                LiveControl::Transpose(transpose),
                LiveControl::PitchBend(bend),
                LiveControl::ModWheel {
                    target: self.shared.mod_target(),
                    value: wheel,
                },
                LiveControl::Aftertouch {
                    target: self.shared.aftertouch_target(),
                    value: touch,
                },
            ] {
                self.send(Command::LiveControl { device, control });
            }
        }
    }

    /// Sends the live controls again when what they depend on changed: a
    /// song load (the new engine starts inert), a settings change (the
    /// targets, the bend range, continuous velocity), the transpose latch
    /// turning off (the latched transpose lets go), or the preview
    /// starting or ending.
    fn sync_live_controls(&mut self) {
        let key = (
            self.audio.loads(),
            self.shared.continuous_velocity(),
            self.shared.mod_target().to_u8(),
            self.shared.aftertouch_target().to_u8(),
            self.shared.bend_range(),
            self.shared.transpose_latch(),
            self.previewing(),
        );
        if self.live_sent == Some(key) {
            return;
        }
        if let Some((.., was_latch, _)) = self.live_sent
            && was_latch
            && !key.5
        {
            self.transpose_held = Default::default();
            self.transpose = [0; 2];
        }
        self.live_sent = Some(key);
        self.send_live_state(key.6);
    }

    /// A transpose key on 303 `section`'s channel: note 36 is no
    /// transposition, ±24 semitones at the extremes, the newest held key
    /// wins and releasing it falls back to the one before (or to the
    /// original pitch). With the latch on, a note-on sets the transpose
    /// until the next one.
    fn transpose_note(&mut self, section: usize, note: u8, on: bool) {
        if self.shared.transpose_latch() {
            if !on {
                return;
            }
            self.transpose_held[section] = Held::default();
            self.transpose_held[section].press_any(note);
        } else if on {
            self.transpose_held[section].press_any(note);
        } else if !self.transpose_held[section].remove(note) {
            return;
        }
        let semis = self.transpose_held[section]
            .top()
            .map_or(0, |n| (n as i32 - 36).clamp(-24, 24) as i8);
        if semis != self.transpose[section] {
            self.live(section, LiveControl::Transpose(semis));
        }
    }

    /// A section's panic (CC 120/123): its held notes, transpose, wheels
    /// and pedal all let go.
    fn panic_section(&mut self, section: usize) {
        self.send(Command::NotesOff(ROWS[section]));
        if section < 2 {
            self.transpose_held[section] = Held::default();
            self.bend_raw[section] = 8192;
            self.live(section, LiveControl::Transpose(0));
            self.live(section, LiveControl::PitchBend(0.0));
            self.live(
                section,
                LiveControl::ModWheel {
                    target: self.shared.mod_target(),
                    value: 0,
                },
            );
            self.live(
                section,
                LiveControl::Aftertouch {
                    target: self.shared.aftertouch_target(),
                    value: 0,
                },
            );
        }
        self.live(section, LiveControl::Sustain(false));
    }

    /// One message for section `c` (0..=3): notes by the mode, the wheels
    /// and the pedal as live controls, and — while Remote MIDI Control is
    /// on — the section's CCs (the General MIDI aliases and the Standard
    /// Mapping's knobs read as this section's,
    /// [`section_control_change`]).
    fn section_message(&mut self, c: u8, m: &Message) {
        let section = c as usize;
        match *m {
            Message::NoteOn { .. } | Message::NoteOff { .. } => {
                let (note, velocity) = match *m {
                    Message::NoteOn { note, velocity, .. } => (note, velocity),
                    Message::NoteOff { note, .. } => (note, 0),
                    _ => unreachable!(),
                };
                // the mode as the main thread has it now, not as of the last block
                self.mode = self.shared.mode();
                self.gates();
                match self.mode {
                    Mode::Note => {
                        // note mode (task-200), whatever the host's transport does: a Stop
                        // the mode still owes the engine comes first, so that it does not
                        // silence the note
                        self.ensure_stopped();
                        self.send(Command::Note {
                            device: ROWS[section],
                            note,
                            velocity,
                        });
                    }
                    Mode::Latch if velocity > 0 && note < 32 => {
                        // the note selects a pattern, at once while the song plays; with
                        // the song stopped (the host stopped) only the selection changes,
                        // and the next start takes it (its locate relocates every device)
                        self.send(Command::DeviceParam {
                            device: ROWS[section],
                            ctrl: 1,
                            value: note,
                        });
                        if self.audio.current().playing() {
                            self.send(Command::Relocate(ROWS[section]));
                        }
                    }
                    Mode::Gate if note < 32 => {
                        self.gate_note(section, note, velocity > 0);
                    }
                    _ if section < 2 => {
                        // Song Mode (and the notes past the pattern keys in
                        // Latch/Gate): a held note transposes the 303's pattern
                        if self.mode == Mode::Song && velocity > 0 {
                            self.shared.note_keyboard_hint(1);
                        }
                        self.transpose_note(section, note, velocity > 0);
                    }
                    _ => {
                        if velocity > 0 {
                            self.shared.note_keyboard_hint(2);
                        }
                    }
                }
            }
            Message::ControlChange {
                controller, value, ..
            } => match controller {
                ALL_SOUND_OFF | ALL_NOTES_OFF => self.panic_section(section),
                1 if section < 2 => self.live(
                    section,
                    LiveControl::ModWheel {
                        target: self.shared.mod_target(),
                        value,
                    },
                ),
                64 => self.live(section, LiveControl::Sustain(value >= 64)),
                _ => {
                    if self.shared.remote_enabled()
                        && let Some(a) = section_control_change(c, controller, value)
                        && let Some(cmd) = a.command()
                    {
                        self.send(cmd);
                    }
                }
            },
            Message::PitchBend { value, .. } if section < 2 => {
                self.bend_raw[section] = value;
                let semis = self.bend_semitones(section);
                self.live(section, LiveControl::PitchBend(semis));
            }
            Message::ChannelPressure { pressure, .. } if section < 2 => self.live(
                section,
                LiveControl::Aftertouch {
                    target: self.shared.aftertouch_target(),
                    value: pressure,
                },
            ),
            Message::PolyPressure { pressure, .. } if section < 2 => self.live(
                section,
                LiveControl::Aftertouch {
                    target: self.shared.aftertouch_target(),
                    value: pressure,
                },
            ),
            _ => {}
        }
    }

    /// Apply routed controller outputs: engine commands (host
    /// transport excluded), studio knobs as studio commands,
    /// focus to the shared focused section, instance volume to
    /// the master. Load/macro/transpose-latch have no plugin
    /// equivalent and are listed in the editor, never guessed.
    fn apply_routed(&mut self, routed: &mut orb_player::controllers::RoutedBuf) {
        use orb_player::controllers::Routed;
        for r in routed.drain() {
            match r {
                Routed::Command(c) => {
                    if matches!(
                        c,
                        Command::Play | Command::Stop | Command::Record(_) | Command::Locate(_)
                    ) {
                        continue;
                    }
                    self.send(c);
                }
                Routed::Studio { param, value } => {
                    if let Some(c) = orb_player::controllers::studio_command(param, value) {
                        self.send(c);
                    }
                }
                Routed::StudioParam { ctrl, value } => {
                    self.send(Command::StudioParam {
                        param: orb_engine::studio::StudioParam::SamplerKnob(ctrl),
                        value: i32::from(value),
                    });
                }
                Routed::StudioPattern(pattern) => {
                    self.send(Command::StudioParam {
                        param: orb_engine::studio::StudioParam::SamplerPattern,
                        value: i32::from(pattern),
                    });
                }
                Routed::Focus(inst) => {
                    self.controller_routing.set_focused(inst);
                    let row = match inst {
                        orb_controllers::Instrument::Tb303_1 => 0,
                        orb_controllers::Instrument::Tb303_2 => 1,
                        orb_controllers::Instrument::Tr808 => 2,
                        orb_controllers::Instrument::Tr909 => 3,
                        _ => 4,
                    };
                    self.shared.set_focus_section(row);
                }
                Routed::InstanceVolume(v) => self.send(Command::Master(v)),
                Routed::Voice { .. }
                | Routed::Load(_)
                | Routed::InstanceFocus(_)
                | Routed::Macro { .. }
                | Routed::TapTempo
                | Routed::TransposeLatch(_) => {}
            }
        }
    }

    /// One block of the controller map: seed the pickup when the
    /// chosen map changes, refresh it from the snapshot (panel
    /// edit / automation re-arms it), and emit the smoothed
    /// parameter commands for the block's real duration.
    fn controller_block(&mut self) {
        let snap = *self.audio.last_snapshot();
        // In a single, "focused" is the single's machine, not
        // the panel row (which starts at 303-1 in every single).
        let focused = match self
            .shared
            .single_channel()
            .unwrap_or_else(|| self.shared.focus_section())
        {
            1 => orb_controllers::Instrument::Tb303_2,
            2 => orb_controllers::Instrument::Tr808,
            3 => orb_controllers::Instrument::Tr909,
            4 => orb_controllers::Instrument::Tr707,
            _ => orb_controllers::Instrument::Tb303_1,
        };
        self.controller_routing.set_focused(focused);
        self.controller_routing
            .set_context(snap.tempo, snap.playing, snap.tick);
        self.controller_routing.set_loop_on(snap.loop_on);
        self.controller_routing
            .set_fx_on(orb_player::controllers::fx_on(&snap));
        self.controller_out.update();
        match self.controller_out.output_buffer_mut().as_mut() {
            Some(compiled) => {
                let value_of = |target: &orb_controllers::Target| {
                    let resolved = orb_controllers::targets::resolve(target, focused)?;
                    orb_player::controllers::software_value(resolved, &snap, &[0; 33], 100, 64, 1.0)
                };
                // FNV-1a of the id: seeding allocates nothing
                let id_hash = compiled
                    .id()
                    .bytes()
                    .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
                    });
                if self.controller_seeded != Some(id_hash) {
                    compiled.seed_software(value_of);
                    self.controller_seeded = Some(id_hash);
                } else {
                    compiled.refresh_software(value_of);
                }
            }
            None => self.controller_seeded = None,
        }
        let dt_ms = BLOCK as f32 / ENGINE_RATE as f32 * 1000.0;
        let mut routed = orb_player::controllers::RoutedBuf::new();
        self.controller_routing.tick(dt_ms, &mut routed);
        self.apply_routed(&mut routed);
    }

    /// One message through the chosen controller map. `true` when
    /// the map claimed it. Transport/load/macro/studio outputs
    /// have no plugin equivalent (the host owns transport): the
    /// editor lists them as "sem função no plugin" instead of the
    /// map guessing. The B side of a two-instance map likewise.
    fn controller_message(&mut self, m: &Message) -> bool {
        use orb_controllers::compiled::{MAX_ACTIONS, RtAction};
        use orb_controllers::{Instance, MidiMessage};
        let msg = match *m {
            Message::NoteOn {
                channel,
                note,
                velocity,
            } => MidiMessage::NoteOn {
                channel: channel + 1,
                number: note,
                velocity,
            },
            Message::NoteOff { channel, note, .. } => MidiMessage::NoteOff {
                channel: channel + 1,
                number: note,
            },
            Message::ControlChange {
                channel,
                controller,
                value,
            } => MidiMessage::ControlChange {
                channel: channel + 1,
                number: controller,
                value,
            },
            Message::PitchBend { channel, value } => MidiMessage::PitchBend {
                channel: channel + 1,
                value,
            },
            _ => return false,
        };
        self.controller_out.update();
        let mut routed = orb_player::controllers::RoutedBuf::new();
        {
            let Some(compiled) = self.controller_out.output_buffer_mut().as_mut() else {
                return false;
            };
            let mut actions = [RtAction::default(); MAX_ACTIONS];
            let n = compiled.feed(msg, &mut actions);
            if !compiled.last_consumed() {
                return false;
            }
            for action in &actions[..n] {
                let Some(target) = compiled.target(action.entry) else {
                    continue;
                };
                if target.instance == Instance::B {
                    continue;
                }
                let Some(resolved) =
                    orb_controllers::targets::resolve(target, self.controller_routing.focused())
                else {
                    continue;
                };
                self.controller_routing
                    .apply(resolved, action.kind, &mut routed);
            }
        }
        self.apply_routed(&mut routed);
        true
    }

    /// Where a message goes: a section (0..=3), the sampler (4), or the
    /// remote mapping (255). With the omni keyboard on, notes, wheels,
    /// pedal and the section CCs reach the focused section from any
    /// channel; the rest still goes to the remote mapping.
    fn route(&self, m: &Message) -> u8 {
        let Some(channel) = Self::channel_of(m) else {
            return 255;
        };
        if let Some(target) = self.shared.single_channel() {
            return if channel == target { target } else { 255 };
        }
        if self.shared.omni_focus() {
            let focus = self.shared.focus_section();
            let live = match *m {
                Message::NoteOn { .. }
                | Message::NoteOff { .. }
                | Message::PolyPressure { .. }
                | Message::ChannelPressure { .. }
                | Message::PitchBend { .. } => true,
                Message::ControlChange {
                    controller, value, ..
                } => {
                    matches!(controller, 1 | 7 | 10 | 64 | 71 | 74 | 75 | 120 | 123)
                        || (focus < 4 && section_control_change(focus, controller, value).is_some())
                }
                _ => false,
            };
            if live {
                return focus;
            }
            return 255;
        }
        match channel {
            0..=3 => channel,
            4 if matches!(m, Message::NoteOn { .. }) => 4,
            _ => 255,
        }
    }

    /// The knob's current value normalized over parameter `i`'s range,
    /// for a learn takeover: the engine's byte where it has one, the
    /// mode itself, else the host's value.
    fn normalized_now(&self, i: usize) -> f32 {
        let s = &SPECS[i];
        let v = if s.target == params::Target::Mode {
            self.shared.mode().param_value()
        } else {
            params::engine_byte(self.audio.newest(), s.target)
                .map_or(self.host[i], |b| params::value_of(s, b))
        };
        (v - s.min as i32) as f32 / (s.max as i32 - s.min as i32) as f32
    }

    /// A CC for the learn map: captured when a learn is armed (the
    /// message is consumed), else driving its bound parameter through
    /// the soft takeover. True when the learn took the message, so it
    /// does not also route as a section or remote CC: a binding wins
    /// on its exact channel.
    /// Reads the learn map, restarting the takeover of any slot whose
    /// binding changed since the last read.
    fn learn_refresh(&mut self) {
        let mut map = [None; MAX_BINDINGS];
        self.shared.learn.read(&mut map);
        for (slot, binding) in map.iter().enumerate() {
            if *binding != self.learn_map[slot] {
                self.learn_map[slot] = *binding;
                self.learn_pickup[slot] = Pickup::default();
                self.learn_value[slot] = -1;
            }
        }
    }

    fn learn_cc(&mut self, channel: u8, controller: u8, value: u8) -> bool {
        if self.shared.learn.capture(channel, controller) {
            return true;
        }
        if self.previewing() {
            return false;
        }
        self.learn_refresh();
        for (slot, binding) in self.learn_map.iter().enumerate() {
            if let Some((c, cc, param)) = *binding
                && c == channel
                && cc == controller
            {
                let current = self.normalized_now(param);
                self.learn_pickup[slot].cc(value, current);
                return true;
            }
        }
        false
    }

    /// One block of the learn smoothing: each picked-up binding's
    /// value chases its CC (~5 ms) and is applied when its integer
    /// changes. A binding that appeared, moved or vanished restarts
    /// its takeover, so it never jumps.
    fn learn_block(&mut self) {
        self.learn_refresh();
        if self.previewing() {
            return;
        }
        for slot in 0..MAX_BINDINGS {
            let Some((_, _, param)) = self.learn_map[slot] else {
                continue;
            };
            let Some(t) = self.learn_pickup[slot].block() else {
                continue;
            };
            let s = &SPECS[param];
            let v = s.min as i32 + (t * (s.max as i32 - s.min as i32) as f32).round() as i32;
            if v == self.learn_value[slot] {
                continue;
            }
            self.learn_value[slot] = v;
            if s.target == params::Target::Mode {
                self.shared.set_mode(Mode::from_param(v));
            } else {
                self.apply_one(param, v);
            }
        }
    }

    /// One host MIDI message.
    fn message(&mut self, m: &Message) {
        // the MIDI LED counts it even in the preview, which ignores it
        self.audio.midi_received(1);
        self.sync_live_controls();
        // MIDI Learn first, on the channel as it arrived: a capture
        // consumes the CC (also during the preview, which otherwise
        // ignores it), and a bound CC drives its knob instead of
        // routing as a section or remote CC
        if let Message::ControlChange {
            channel,
            controller,
            value,
        } = *m
            && self.learn_cc(channel, controller, value)
        {
            return;
        }
        if self.previewing() {
            return;
        }
        // a module single (an extra RACK module, e.g. a second 303): its
        // notes go to the module, not to the fixed machine on a section
        // channel; the other section channels are another machine's and
        // are dropped, as a fixed single drops them. With the omni
        // keyboard on, notes from any channel reach the module.
        if let Some(module) = self.shared.single_module() {
            match *m {
                Message::NoteOn { channel, .. } | Message::NoteOff { channel, .. }
                    if self.shared.omni_focus() || channel == 0 =>
                {
                    let m = Self::with_channel(*m, 0);
                    self.send(Command::ModuleMidi {
                        module,
                        events: orb_player::ModuleEvents::one(TimedMidi {
                            frame: 0,
                            message: m,
                        }),
                    });
                    return;
                }
                Message::NoteOn { channel: 1..=4, .. }
                | Message::NoteOff { channel: 1..=4, .. } => return,
                _ => {}
            }
        }
        // The controller map (and the scanner capture) see the
        // message on the controller's own channel, before a
        // single rewrites it to its section channel or drops
        // another section's channel: map bindings are
        // channel-exact, so the rewrite made every map dead in
        // the singles (audit 2026-12-18).
        // Options > Controladora: the manually chosen map claims
        // its controls before section routing and the Standard
        // Mapping. Precedence Learn > map > Standard/aliases:
        // the P2 Learn already checked its (channel, CC) bindings
        // at the top of this function, before the map sees the
        // message. No allocation: the compiled table writes into
        // a stack buffer, and the swap lock is only try-locked.
        if self
            .shared
            .capture_armed
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            let bytes = match *m {
                Message::NoteOn {
                    channel,
                    note,
                    velocity,
                } => [0x90 | channel, note, velocity],
                Message::NoteOff { channel, note, .. } => [0x80 | channel, note, 0],
                Message::ControlChange {
                    channel,
                    controller,
                    value,
                } => [0xb0 | channel, controller, value],
                _ => [0, 0, 0],
            };
            if bytes[0] != 0 {
                self.shared.captured.push(bytes);
            }
        }
        if self.controller_message(m) {
            return;
        }
        // a single-machine plugin hears its channel as its section channel
        let Some(m) = self.single_message(*m) else {
            return;
        };
        let m = &m;
        // Program Change 0..31 on a section channel selects that
        // section's pattern (channel 5: the sampler/707's), as a Latch
        // note does. Hosts do not all deliver a raw PC to a VST3 (the
        // Ableton track's clip Program Change may never arrive), so the
        // pattern parameters are the reliable, automatizable way; a PC
        // that does arrive is honored.
        if let Message::ProgramChange { channel, program } = *m
            && program < 32
        {
            match channel {
                0..=3 => {
                    self.send(Command::DeviceParam {
                        device: ROWS[channel as usize],
                        ctrl: 1,
                        value: program,
                    });
                    if self.audio.current().playing() {
                        self.send(Command::Relocate(ROWS[channel as usize]));
                    }
                    return;
                }
                4 => {
                    self.send(Command::StudioParam {
                        param: orb_engine::studio::StudioParam::SamplerPattern,
                        value: i32::from(program),
                    });
                    return;
                }
                _ => {}
            }
        }
        match self.route(m) {
            c @ 0..=3 => {
                self.section_message(c, m);
                return;
            }
            4 => {
                // the sampler: in Note mode a note-on plays the General
                // MIDI lane (`tr909::gm_note` — the sampler shares the
                // 909's lanes); a note-off is a one-shot's release, and
                // in the pattern modes the note only earns the hint
                if let Message::NoteOn { note, velocity, .. } = *m
                    && velocity > 0
                {
                    if self.shared.mode() == Mode::Note {
                        if let Some(lane) = orb_engine::tr909::gm_note(note) {
                            self.send(Command::StudioAudition {
                                lane: lane as u8,
                                step: 0,
                            });
                        }
                    } else {
                        self.shared.note_keyboard_hint(2);
                    }
                }
                return;
            }
            _ => {}
        }
        // the wheels and the pedal on the remote channel play the focused
        // 303 (303-1 when a drum row has the focus): a controller on that
        // channel bends and swells without the omni keyboard. In a drum
        // or sampler single they fall through to the mapping.
        if Self::channel_of(m) == Some(self.shared.remote_channel()) {
            let section = match self.shared.single_channel() {
                Some(t) if t < 2 => Some(t as usize),
                Some(_) => None,
                None => {
                    let focus = self.shared.focus_section();
                    Some(if focus < 2 { focus as usize } else { 0 })
                }
            };
            let wheel = matches!(
                m,
                Message::PitchBend { .. }
                    | Message::ChannelPressure { .. }
                    | Message::PolyPressure { .. }
                    | Message::ControlChange {
                        controller: 1 | 64,
                        ..
                    }
            );
            if wheel && let Some(section) = section {
                self.section_message(section as u8, m);
                return;
            }
        }
        if !self.shared.remote_enabled() {
            return;
        }
        self.mapping.channel = self.shared.remote_channel();
        self.actions.clear();
        self.mapping.message(0, m, &mut self.actions);
        for k in 0..self.actions.len() {
            let a = self.actions[k].event;
            if matches!(
                a,
                Action::Play | Action::Stop | Action::Record(_) | Action::Locate(_)
            ) {
                continue;
            }
            if let Some(c) = a.command() {
                self.send(c);
            }
        }
    }
}

impl Blocks for Engine {
    /// One engine call: the UI side's queued commands, the mode and the preview, the host
    /// sync, then the block.
    fn next_block(&mut self) -> BlockOut<'_> {
        self.audio.drain();
        self.modes();
        self.learn_block();
        self.controller_block();
        self.sync_live_controls();
        self.sync();
        // the live MIDI output's block: the engine's position before the block, and
        // the block's host frames (its start, as `sync` computes it, and its length)
        let seq = &self.audio.current().frame.seq;
        let pos_before = seq.pos;
        let loops_before = seq.loops;
        let tempo = seq.globals.tempo;
        let song_mode = seq.globals.song_mode != 0;
        let loop_on = seq.globals.loop_on != 0;
        let loop_start = seq.globals.loop_start;
        let loop_end = seq.globals.loop_end;
        // a song waiting to switch silences the output: the tracks in hand belong to
        // the song being loaded, not the one playing
        let playing = self.audio.current().playing() && !self.audio.has_pending();
        let preview = self.previewing();
        let block_start =
            (self.blocks * BLOCK as u64) as f64 * self.rate as f64 / ENGINE_RATE as f64;
        let block_len = BLOCK as f64 * self.rate as f64 / ENGINE_RATE as f64;
        // task-300: Options > Output Routing, read before each block as the mode is
        self.audio
            .set_routing(OutputRouting::from_bits(self.shared.routing_bits()));
        self.audio.render_call();
        // the live MIDI output: the notes whose tick the block covered
        let seq = &self.audio.current().frame.seq;
        let pos = EnginePos {
            playing,
            preview,
            song_mode,
            loop_on,
            loop_start,
            loop_end,
            pos_before,
            pos_after: seq.pos,
            would_be_after: pos_before + tempo as f64 * TEMPO_STEP,
            loops_before,
            loops_after: seq.loops,
        };
        let tracks = self.audio.live_tracks();
        let enabled = self.shared.midi_out();
        self.live_out
            .advance(tracks, enabled, &pos, block_start, block_len);
        self.blocks += 1;
        self.mapping.follow(self.audio.last_snapshot());
        BlockOut {
            main: self.audio.output(),
            // enabled by `Core::new`
            taps: self.audio.taps().unwrap_or(&[0.0; TAP_WIDTH * BLOCK]),
        }
    }
}

/// The silent blocks [`settle`] renders: enough for the mixer's per-block gain smoothing
/// (`g = f32(g*0.93 + t*0.07)`, 0x100136B7) to reach its f32 fixed point from the new song's
/// 1e-6 (`0.93^k` below `2^-24` takes 230 blocks, after the first mixer update at block 6),
/// and a multiple of the mixer update's 16-block period.
pub const SETTLE_BLOCKS: usize = 256;

/// Readies a new player's callback side at the activation, on the main thread: applies the
/// queued commands (the activation's `Command::Load`), then renders [`SETTLE_BLOCKS`] silent
/// blocks (the song is stopped, nothing sounds) and drops them, so that the mixer's gains have
/// risen from the new song's 1e-6 to their targets.
///
/// Without it a host event of the first host frames was applied to `Player`'s placeholder
/// song and lost when the first block's `Audio::drain` loaded the activation's song over it
/// (a note at the start of an offline render), and a note in the first blocks after the load
/// sounded softer, under the fade-in of a song load (task-226).
pub fn settle(audio: &mut Audio) {
    audio.drain();
    for _ in 0..SETTLE_BLOCKS {
        audio.render_call();
    }
}

/// The blocks [`Out::Direct`] holds: the one being handed out and the ones rendered ahead.
const AHEAD: usize = 3;

/// How engine frames become host frames.
enum Out {
    /// At 44.1 kHz: the blocks rendered and not yet handed out, `ring[(front + k) % AHEAD]` for
    /// `k` in `0..=queued` (the front one is being handed out, its next frame `pos`).
    Direct {
        ring: Box<[[i16; 2 * BLOCK]; AHEAD]>,
        /// The taps of the blocks in `ring`, slot for slot.
        taps: Box<[[f32; TAP_WIDTH * BLOCK]; AHEAD]>,
        front: usize,
        queued: usize,
        pos: usize,
    },
    Resampled(Resampler),
}

/// The process side of one plugin instance.
pub struct Core {
    engine: Engine,
    out: Out,
    rate: u32,
    /// The host frames produced.
    frames: u64,
}

impl Core {
    /// The process side for host rate `rate`, with the parameter values `values` as the ones
    /// already seen (the engine was built with them, `crate::instance`) and the main thread's
    /// settings `shared`. `audio` must run [`BLOCK`]-frame calls.
    ///
    /// The activation's song is put in place here, on the main thread, before the first call
    /// ([`settle`]): a host event of the first call reaches it, and its first block plays at
    /// the mixer's full gain (task-226).
    pub fn new(mut audio: Audio, rate: u32, values: &[i32; COUNT], shared: Arc<Shared>) -> Core {
        assert_eq!(audio.call_frames(), BLOCK);
        // the per-device outputs' taps (task-256), allocated here, on the main thread
        audio.enable_taps();
        settle(&mut audio);
        let out = if rate == ENGINE_RATE {
            // the block ahead: the first 64 host frames are silence
            Out::Direct {
                // made here, on the main thread
                ring: Box::new([[0; 2 * BLOCK]; AHEAD]),
                taps: Box::new([[0.0; TAP_WIDTH * BLOCK]; AHEAD]),
                front: 0,
                queued: 0,
                pos: 0,
            }
        } else {
            Out::Resampled(Resampler::new(rate))
        };
        let mut mapping = StandardMapping::new();
        mapping.channel = shared.remote_channel();
        let controller_out = shared.take_controller_out();
        Core {
            engine: Engine {
                audio,
                mode: shared.mode(),
                // the first block turns the gates on in Gate Pattern Mode
                gating: false,
                held: Default::default(),
                // a preview that runs is entered at the first block
                preview: false,
                host: *values,
                shown: *values,
                dropped: 0,
                param_messages: 0,
                rate,
                blocks: 0,
                records: vec![Record::default(); RECORDS].into_boxed_slice(),
                next: 0,
                len: 0,
                clock: HostClock::default(),
                following: false,
                last_tick: 0.0,
                last_pos_beats: None,
                last_rec_start: None,
                clock_playing: false,
                clock_mode: ClockMode::Hold,
                host_was_playing: false,
                song: None,
                song_tempo: 0,
                mapping,
                actions: Vec::with_capacity(ACTIONS),
                transpose_held: Default::default(),
                transpose: [0; 2],
                bend_raw: [8192; 2],
                mod_wheel: [0; 2],
                aftertouch: [0; 2],
                sustain: [false; 4],
                live_sent: None,
                learn_map: [None; MAX_BINDINGS],
                learn_pickup: [Pickup::default(); MAX_BINDINGS],
                learn_value: [-1; MAX_BINDINGS],
                shared,
                controller_routing: orb_player::controllers::ControllerRouting::new(),
                controller_out,
                controller_seeded: None,
                live_out: LiveOut::new(),
            },
            out,
            rate,
            frames: 0,
        }
    }

    /// The host rate.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// The latency the plugin reports, in host frames: the block (44.1 kHz)
    /// or block+resampler delay, plus the engine's longest path delay
    /// (DW-303 decimator 22.5 engine samples at 4x on the 303 path,
    /// declared so the 303 lands on the host grid while the drums play
    /// that much early against it; Master Rack vinyl 1024 when an old
    /// chunk or `mr16`/`mr17` switches it on; mastering limiter 65),
    /// scaled to the host rate and rounded up so the report is never
    /// shorter than the delay. At 44.1 kHz: 87 by default, 152 with
    /// mastering on, 1111 with vinyl, 1176 with both. At 48 kHz: 129 /
    /// 200 / 1244 / 1315. `process_host` re-reports it when it changes
    /// (a mastering/vinyl/engine toggle), which nice-plug turns into
    /// `restartComponent(kLatencyChanged)`. The aux taps do not pass
    /// the Master Rack/mastering, so a DAW compensating by this number
    /// hears a drum tap early by the master-path part; the Mix is exact.
    pub fn latency(&self) -> u32 {
        let frame = &self.engine.audio.newest().frame;
        // A drum/sampler single (section channel 2..=4) has no 303
        // sounding — its song is filtered to the one machine — so it
        // does not declare the DW decimator delay; the rack, a 303
        // single and a module single (which may be a 303) do.
        let dw = match self.engine.shared.single_channel() {
            Some(2..=4) => 0.0,
            _ => frame.dw_latency_samples(),
        };
        let engine = self.block_delay_engine_frames() + dw + frame.master_path_latency_samples();
        (engine * f64::from(self.rate) / f64::from(ENGINE_RATE)).ceil() as u32
    }

    /// The block/resampler delay alone, in engine frames: the silence
    /// before the first engine frame sounds (64 at 44.1 kHz, 64 + W
    /// resampled), without the engine path delays [`Core::latency`]
    /// adds. A drum hit's attack lands here, before the reported
    /// latency when the DW delay is declared.
    fn block_delay_engine_frames(&self) -> f64 {
        match &self.out {
            Out::Direct { .. } => BLOCK as f64,
            Out::Resampled(r) => r.delay_engine_frames(),
        }
    }

    /// [`Core::block_delay_engine_frames`] in host frames, rounded up.
    pub fn block_latency(&self) -> u32 {
        (self.block_delay_engine_frames() * f64::from(self.rate) / f64::from(ENGINE_RATE)).ceil()
            as u32
    }

    /// The callback side of the player (for tests and diagnostics).
    pub fn audio(&self) -> &Audio {
        &self.engine.audio
    }

    /// The process side's commands `Audio::apply_now` refused: 0, as none of them carries a box,
    /// and only such a command is refused when the garbage queue is full (task-225).
    pub fn dropped_events(&self) -> u64 {
        self.engine.dropped
    }

    /// The parameter messages sent to the engine since the activation (for tests: a host's
    /// changes that keep a continuous parameter's rounded integer send none, task-275).
    pub fn param_messages(&self) -> u64 {
        self.engine.param_messages
    }

    /// Whether the last block followed the host's position (the Sync LED).
    pub fn following(&self) -> bool {
        self.engine.following
    }

    /// The engine blocks rendered since the activation; block `m` belongs to host timeline
    /// frame `64m * rate / 44100`.
    pub fn blocks(&self) -> u64 {
        self.engine.blocks
    }

    /// The host frames produced since the activation.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The live MIDI output's events due at or before `up_to` (absolute host frames),
    /// in order. The rest stay for the next call.
    pub fn take_midi_out(&mut self, up_to: u64) -> Vec<OutEvent> {
        self.engine.live_out.take(up_to)
    }

    /// [`Core::take_midi_out`] into the caller's reused buffer:
    /// the process side allocates nothing (task-409).
    pub fn take_midi_out_into(&mut self, up_to: u64, due: &mut Vec<OutEvent>) {
        self.engine.live_out.take_into(up_to, due);
    }

    /// [`Core::process_with`] for a host that reports no transport and sends no MIDI.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], values: &[i32; COUNT]) {
        self.process_with(l, r, values, &HostTransport::default(), &[]);
    }

    /// Fills `l` and `r` (the same length) with the next host frames; `values` are the
    /// parameters' values for this call, `transport` the host's transport at its first frame
    /// and `events` its MIDI messages, by frame (a frame past the call is its last). A call of
    /// no frames takes nothing: its changes are seen at the next call's first frame, where they
    /// belong.
    pub fn process_with(
        &mut self,
        l: &mut [f32],
        r: &mut [f32],
        values: &[i32; COUNT],
        transport: &HostTransport,
        events: &[HostEvent],
    ) {
        self.process_aux(
            l,
            r,
            &mut [const { None }; AUX_OUTPUTS],
            values,
            transport,
            events,
        );
    }

    /// [`Core::process_with`], and the aux outputs `aux` (task-256, task-300): each bus the
    /// host gave a buffer for gets its tap over the same frames as `l` and `r`, at the same
    /// latency; a `None` bus is skipped. `l` and `r` do not depend on `aux` (they do on the
    /// routing, [`crate::instance::OrbParams::set_routing`]).
    pub fn process_aux(
        &mut self,
        l: &mut [f32],
        r: &mut [f32],
        aux: &mut AuxOut,
        values: &[i32; COUNT],
        transport: &HostTransport,
        events: &[HostEvent],
    ) {
        let n = l.len().min(r.len());
        // a bus shorter than the call (a host's error) is skipped too
        for a in aux.iter_mut() {
            if a.as_ref()
                .is_some_and(|[al, ar]| al.len() < n || ar.len() < n)
            {
                *a = None;
            }
        }
        if n == 0 {
            return;
        }
        self.engine.record(self.frames, *transport);
        // the changes reach the blocks at or after their frame, never one before it (see the
        // module doc)
        self.render_before(self.frames);
        self.apply(values);
        let mut done = 0;
        for e in events {
            let t = (e.frame as usize).min(n - 1);
            if t > done {
                self.produce(&mut l[done..t], &mut r[done..t], aux, done);
                done = t;
            }
            self.render_before(self.frames + t as u64);
            self.engine.message(&e.message);
        }
        self.produce(&mut l[done..n], &mut r[done..n], aux, done);
        self.frames += n as u64;
    }

    /// Applies the parameter values that changed since the last call; during the preview they
    /// are only kept, for its end.
    fn apply(&mut self, values: &[i32; COUNT]) {
        let preview = self.engine.previewing();
        for (i, &v) in values.iter().enumerate() {
            if v == self.engine.host[i] {
                continue;
            }
            self.engine.host[i] = v;
            if !preview {
                if SPECS[i].target == params::Target::Mode {
                    // the mode parameter changed under automation: the
                    // mode follows it at the next block. Only a change
                    // applies, so a state saved before the parameter
                    // existed (parameter at Song, saved mode governing)
                    // loads exactly as saved until automation moves it.
                    self.engine.shared.set_mode(Mode::from_param(v));
                } else {
                    self.engine.apply_one(i, v);
                }
                // automation took the knob: a learned CC must pick it
                // up again before it drives it
                for slot in 0..MAX_BINDINGS {
                    if matches!(self.engine.learn_map[slot], Some((_, _, p)) if p == i) {
                        self.engine.learn_pickup[slot] = Pickup::default();
                        self.engine.learn_value[slot] = -1;
                    }
                }
            }
        }
    }

    /// Whether the last block played the preview.
    pub fn previewing(&self) -> bool {
        self.engine.preview
    }

    /// Renders, ahead of their time, the engine blocks whose first frame plays before host frame
    /// `host` after the host's latency compensation, so that an event at `host` reaches only the
    /// blocks at or after it (task-226). At 44.1 kHz block `m` plays from host frame
    /// `64m + 64`, `64m` compensated: the blocks with `64m < host`.
    fn render_before(&mut self, host: u64) {
        match &mut self.out {
            Out::Direct {
                ring,
                taps,
                front,
                queued,
                ..
            } => {
                while self.engine.blocks * (BLOCK as u64) < host {
                    // at most the playing block and one more (`host` is the next frame to play)
                    assert!(*queued + 1 < AHEAD, "the blocks ahead fit");
                    let slot = (*front + 1 + *queued) % AHEAD;
                    let b = self.engine.next_block();
                    ring[slot].copy_from_slice(b.main);
                    taps[slot].copy_from_slice(b.taps);
                    *queued += 1;
                }
            }
            Out::Resampled(rs) => rs.render_before(host, &mut self.engine),
        }
    }

    /// Fills `l` and `r`, and frames `at..at + l.len()` of the buses of `aux`.
    fn produce(&mut self, l: &mut [f32], r: &mut [f32], aux: &mut AuxOut, at: usize) {
        match &mut self.out {
            Out::Direct {
                ring,
                taps,
                front,
                queued,
                pos,
            } => {
                for (k, (ol, or)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                    if *pos == BLOCK {
                        if *queued == 0 {
                            let slot = (*front + 1) % AHEAD;
                            let b = self.engine.next_block();
                            ring[slot].copy_from_slice(b.main);
                            taps[slot].copy_from_slice(b.taps);
                            *queued = 1;
                        }
                        *front = (*front + 1) % AHEAD;
                        *queued -= 1;
                        *pos = 0;
                    }
                    let block = &ring[*front];
                    // exact: an int16 over 32768
                    *ol = block[2 * *pos] as f32 / 32768.0;
                    *or = block[2 * *pos + 1] as f32 / 32768.0;
                    let t = &taps[*front][TAP_WIDTH * *pos..TAP_WIDTH * (*pos + 1)];
                    for (c, a) in aux.iter_mut().enumerate() {
                        if let Some([al, ar]) = a {
                            // the mono tap on both sides
                            al[at + k] = t[c];
                            ar[at + k] = t[c];
                        }
                    }
                    *pos += 1;
                }
            }
            Out::Resampled(rs) => rs.fill(l, r, aux, at, &mut self.engine),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HostClock;

    /// The host's own position at host frame `f`, rolling from beat `b` at frame `s`.
    fn host(s: u64, b: f64, bpm: f64, rate: u32, f: u64) -> f64 {
        b + (f - s) as f64 * bpm / 60.0 / rate as f64
    }

    /// The extrapolation from one call: `p` at frame `s`, the beat at `h`.
    fn from(s: u64, p: f64, bpm: f64, rate: u32, h: f64) -> f64 {
        p + (h - s as f64) * bpm / 60.0 / rate as f64
    }

    /// task-263: block 1323 at 48 kHz (host frame 92160) at 125 BPM is bar 2's tick, 768,
    /// whatever the calls; extrapolated from the call in force (here the last call that starts
    /// before the block's frame: a block renders ahead, in an earlier call) it was not.
    #[test]
    fn the_block_tick_does_not_depend_on_the_calls() {
        let (rate, bpm, h) = (48_000, 125.0, 92_160.0);
        let mut by_call = Vec::new();
        for buf in [128u64, 256, 512, 1024, 2048] {
            let mut c = HostClock::default();
            let mut start = 0;
            let mut tick = None;
            while (start as f64) < h {
                let p = host(0, 0.0, bpm, rate, start);
                let t = c.beats(start, p, bpm, rate, h) * 192.0;
                if (start + buf) as f64 >= h {
                    tick = Some(t);
                    by_call.push(from(start, p, bpm, rate, h) * 192.0);
                }
                start += buf;
            }
            assert_eq!(tick, Some(768.0), "calls of {buf}");
        }
        // the old extrapolation, from the call in force, landed on either side
        assert!(by_call.contains(&768.0), "{by_call:?}");
        assert!(by_call.contains(&767.9999999999999), "{by_call:?}");
    }

    /// The first call of a run is its own anchor (the old value, bit for bit); a seek, a tempo
    /// change and a stop start a new run.
    #[test]
    fn a_jump_a_tempo_change_or_a_stop_reanchors() {
        let rate = 44_100;
        let mut c = HostClock::default();
        let (p, h) = (3.3, 1000.5);
        assert_eq!(
            c.beats(500, p, 120.0, rate, h),
            from(500, p, 120.0, rate, h)
        );
        // the run goes on: the anchor's extrapolation, not the call's
        let q = host(500, p, 120.0, rate, 900);
        assert_eq!(
            c.beats(900, q, 120.0, rate, h),
            from(500, p, 120.0, rate, h)
        );
        // a seek by a hundredth of a frame is a new anchor
        let s = q + 0.01 * 120.0 / 60.0 / rate as f64;
        assert_eq!(
            c.beats(900, s, 120.0, rate, h),
            from(900, s, 120.0, rate, h)
        );
        // a tempo change at the same position
        let a = host(900, s, 120.0, rate, 1000);
        assert_eq!(
            c.beats(1000, a, 130.0, rate, 1200.0),
            from(1000, a, 130.0, rate, 1200.0)
        );
        // a stop ends the run: the next start is its own anchor
        c.reset();
        let b = host(1000, a, 130.0, rate, 5000);
        assert_eq!(
            c.beats(5000, b, 130.0, rate, 5100.0),
            from(5000, b, 130.0, rate, 5100.0)
        );
    }
}
