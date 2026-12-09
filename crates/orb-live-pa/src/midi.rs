//! MIDI: the real MIDI Clock sync and the BCD controllers.
//!
//! The sync is REAL and has no button (Elton, 09/12 09:58): the app
//! follows an external MIDI Clock when one is present — the clock's tempo
//! becomes the master tempo, and both decks follow it (the synced deck
//! tracks the master; the pitch stays the offset). On the web there is no
//! Web MIDI, so the master tempo is the tempo knob there (a known gap,
//! shared with the main app).
//!
//! The controller maps are the BCD3000 + BCD2000 maps of
//! `memory/dj-live-bcd.md` (the manuals): the two models share almost
//! everything and swap PLAY/CUE between them. The EQ rotaries, the FX
//! data, the SET CUE / RELOOP / SET LOOP / CUT-KILL / SCRATCH buttons have
//! no function in v1 (the per-deck EQ DSP and the loop/scratch do not exist
//! yet — Mixxx P2).

use std::sync::{Arc, Mutex};

use orb_engine::song::TICKS_PER_BAR;
use orb_player::midi::{ClockSync, Message, Parser, Timed};

/// The queued raw MIDI bytes: the callback's timestamp (microseconds
/// since start) and the bytes.
type QueuedMidi = Vec<(u64, Vec<u8>)>;
use orb_player::{Command, Snapshot};

use crate::deck::DeckId;

/// A MIDI action from a controller (a BCD button or fader).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MidiAction {
    Play(DeckId),
    Cue(DeckId),
    /// The pitch fader, 0..127 → −8%..+8%.
    Pitch(DeckId, u8),
    /// The gain (the VOLUME fader or the GAIN rotary), 0..127.
    Gain(DeckId, u8),
    /// The crossfader, 0..127.
    Xfade(u8),
    /// The jog wheel, relative steps (−1 / +1).
    Jog(DeckId, i8),
    /// The BEND −/+ buttons: a fine nudge, one beat back/forward.
    Nudge(DeckId, i8),
    LoadPrev(DeckId),
    LoadNext(DeckId),
    /// The controller's SYNC: re-sync the deck to the other one now (the
    /// sync itself is automatic; this is only a manual re-sync).
    Sync(DeckId),
}

/// Which BCD model drives the app (Elton's is the 3000).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BcdModel {
    #[default]
    Bcd3000,
    Bcd2000,
}

/// Map one parsed MIDI message to a controller action, if it is one.
/// The channel is ignored: the BCD sends on channel 1 by default and the
/// app's mapping channel is a setting the new app does not have yet.
pub fn bcd_action(model: BcdModel, m: &Message) -> Option<MidiAction> {
    match *m {
        Message::ControlChange {
            controller, value, ..
        } => match controller {
            11 => Some(MidiAction::Pitch(DeckId::A, value)),
            12 => Some(MidiAction::Pitch(DeckId::B, value)),
            0 => Some(MidiAction::Gain(DeckId::A, value)),
            2 => Some(MidiAction::Gain(DeckId::B, value)),
            6 => Some(MidiAction::Gain(DeckId::A, value)),
            10 => Some(MidiAction::Gain(DeckId::B, value)),
            1 => Some(MidiAction::Xfade(value)),
            19 => Some(MidiAction::Jog(DeckId::A, jog_step(value))),
            18 => Some(MidiAction::Jog(DeckId::B, jog_step(value))),
            _ => None,
        },
        Message::NoteOn { note, velocity, .. } if velocity > 0 => {
            // PLAY/CUE are swapped between the models (the doc's table)
            let (play_a, cue_a, play_b, cue_b) = match model {
                BcdModel::Bcd3000 => (18, 19, 26, 27),
                BcdModel::Bcd2000 => (19, 18, 27, 26),
            };
            match note {
                n if n == play_a => Some(MidiAction::Play(DeckId::A)),
                n if n == cue_a => Some(MidiAction::Cue(DeckId::A)),
                n if n == play_b => Some(MidiAction::Play(DeckId::B)),
                n if n == cue_b => Some(MidiAction::Cue(DeckId::B)),
                0 => Some(MidiAction::LoadPrev(DeckId::A)),
                1 => Some(MidiAction::LoadNext(DeckId::A)),
                6 => Some(MidiAction::LoadPrev(DeckId::B)),
                7 => Some(MidiAction::LoadNext(DeckId::B)),
                2 => Some(MidiAction::Nudge(DeckId::A, -1)),
                3 => Some(MidiAction::Nudge(DeckId::A, 1)),
                8 => Some(MidiAction::Nudge(DeckId::B, -1)),
                9 => Some(MidiAction::Nudge(DeckId::B, 1)),
                16 => Some(MidiAction::Sync(DeckId::A)),
                24 => Some(MidiAction::Sync(DeckId::B)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A jog CC value to relative steps: 63 is −1, 65 is +1 (the BCD's
/// relative mode; other values are the same direction, faster).
fn jog_step(value: u8) -> i8 {
    if value == 63 || value < 64 { -1 } else { 1 }
}

/// The MIDI Clock's LED CCs (the doc's correction, 06/12/2026): PLAY 18/10
/// and CUE 17/9, deck A/B. 64..127 lights the LED, 0..63 turns it off.
pub fn led_cc(id: DeckId, play: bool) -> u8 {
    match (id, play) {
        (DeckId::A, true) => 18,
        (DeckId::A, false) => 17,
        (DeckId::B, true) => 10,
        (DeckId::B, false) => 9,
    }
}

/// The MIDI input: every input port, fed into one parser, one clock, and
/// the BCD map. The clock and the controller may be the same device or
/// two different ones — opening every port covers both. The input
/// callbacks only queue raw bytes (they cannot touch the clock, which
/// lives on the UI thread); the UI thread drains the queue each frame.
pub struct MidiIn {
    /// The clock sync: the external MIDI Clock's tempo and position.
    pub clock: ClockSync,
    parser: Parser,
    /// The queued actions the app drains each frame.
    actions: Arc<Mutex<Vec<MidiAction>>>,
    /// The raw bytes the input callbacks queued (time in microseconds,
    /// since `start`), drained by the UI thread.
    queue: Arc<Mutex<QueuedMidi>>,
    /// The BCD model the map uses (Elton's is the 3000).
    pub model: BcdModel,
    /// The open input connections (kept alive by holding them).
    #[cfg(not(target_arch = "wasm32"))]
    _connections: Vec<midir::MidiInputConnection<()>>,
    /// The start time, for the clock's microsecond timestamps.
    start: Arc<web_time::Instant>,
    /// The last error (a port that failed to open), shown once.
    pub error: Option<String>,
}

impl MidiIn {
    /// Open every MIDI input port (native). No port is an error only when
    /// the MIDI system itself fails — an app with no controller still
    /// runs, it just has no clock and no controller.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_all() -> Self {
        let mut this = Self {
            clock: ClockSync::new(),
            parser: Parser::new(),
            actions: Arc::new(Mutex::new(Vec::new())),
            queue: Arc::new(Mutex::new(Vec::new())),
            model: BcdModel::default(),
            _connections: Vec::new(),
            start: Arc::new(web_time::Instant::now()),
            error: None,
        };
        let probe = match midir::MidiInput::new("Live PA") {
            Ok(i) => i,
            Err(e) => {
                this.error = Some(format!("MIDI: {e}"));
                return this;
            }
        };
        for port in probe.ports() {
            let name = probe
                .port_name(&port)
                .unwrap_or_else(|_| "MIDI port".to_string());
            let queue = this.queue.clone();
            let start = this.start.clone();
            let input = match midir::MidiInput::new("Live PA") {
                Ok(i) => i,
                Err(e) => {
                    this.error = Some(format!("MIDI: {e}"));
                    break;
                }
            };
            match input.connect(
                &port,
                &format!("Live PA in ({name})"),
                move |_, bytes, _| {
                    let t = start.elapsed().as_micros() as u64;
                    if let Ok(mut q) = queue.lock() {
                        q.push((t, bytes.to_vec()));
                    }
                },
                (),
            ) {
                Ok(c) => this._connections.push(c),
                Err(e) => {
                    this.error = Some(format!("MIDI: cannot open {name}: {e}"));
                }
            }
        }
        this
    }

    /// Drain the input callbacks' queue through the parser: the clock
    /// gets its messages, the BCD map gets its actions.
    pub fn drain(&mut self) {
        let packets = self
            .queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        for (t, bytes) in packets {
            self.feed(t, &bytes);
        }
    }

    /// Feed raw MIDI bytes (the input port's drain, or a test): the clock
    /// gets its messages, the BCD map gets its actions.
    pub fn feed(&mut self, time_us: u64, bytes: &[u8]) {
        let mut out: Vec<Timed<Message>> = Vec::new();
        self.parser.feed(time_us, bytes, &mut out);
        for t in out {
            self.clock.message(t.time, &t.event);
            if let Some(a) = bcd_action(self.model, &t.event)
                && let Ok(mut q) = self.actions.lock()
            {
                q.push(a);
            }
        }
    }

    /// The clock's tick: the commands the engines should get (Tempo when
    /// the clock's tempo moved, Position when a pulse arrived), against
    /// deck A's snapshot (the master deck).
    pub fn tick(&mut self, snap: &Snapshot) -> Vec<Command> {
        let now = self.start.elapsed().as_micros() as u64;
        let mut out = Vec::new();
        self.clock.tick(now, snap, &mut out);
        out
    }

    /// Whether an external MIDI Clock is driving the tempo now.
    pub fn syncing(&self) -> bool {
        self.clock.following()
    }

    /// The clock's tempo (BPM*1000), when it is following.
    pub fn tempo(&self) -> u32 {
        self.clock.tempo()
    }

    /// Drain the queued controller actions.
    pub fn take_actions(&mut self) -> Vec<MidiAction> {
        self.actions
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    /// The nudge of a jog/bend step, in ticks: one beat (the decks nudge
    /// by the beat, so a nudge never lands off the grid).
    pub fn nudge_ticks(step: i8) -> i32 {
        step as i32 * (TICKS_PER_BAR as i32 / 4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::midi::Message;

    #[test]
    fn bcd3000_play_cue_are_not_swapped_with_the_2000() {
        let play_a_3000 = bcd_action(
            BcdModel::Bcd3000,
            &Message::NoteOn {
                channel: 0,
                note: 18,
                velocity: 127,
            },
        );
        assert_eq!(play_a_3000, Some(MidiAction::Play(DeckId::A)));
        let play_a_2000 = bcd_action(
            BcdModel::Bcd2000,
            &Message::NoteOn {
                channel: 0,
                note: 18,
                velocity: 127,
            },
        );
        assert_eq!(play_a_2000, Some(MidiAction::Cue(DeckId::A)));
    }

    #[test]
    fn bcd_pitch_gain_xfade_jog_map() {
        let cc = |c: u8, v: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::ControlChange {
                    channel: 0,
                    controller: c,
                    value: v,
                },
            )
        };
        assert_eq!(cc(11, 64), Some(MidiAction::Pitch(DeckId::A, 64)));
        assert_eq!(cc(12, 64), Some(MidiAction::Pitch(DeckId::B, 64)));
        assert_eq!(cc(0, 100), Some(MidiAction::Gain(DeckId::A, 100)));
        assert_eq!(cc(1, 64), Some(MidiAction::Xfade(64)));
        assert_eq!(cc(19, 65), Some(MidiAction::Jog(DeckId::A, 1)));
        assert_eq!(cc(18, 63), Some(MidiAction::Jog(DeckId::B, -1)));
        assert_eq!(cc(3, 0), None);
    }
}
