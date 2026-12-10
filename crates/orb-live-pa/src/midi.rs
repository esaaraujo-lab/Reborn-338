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
//! everything and swap PLAY/CUE between them. In DJ mode the map is the
//! deck map (pitch, gain, crossfader, jog, load, nudge, sync); in
//! performance mode (`live`) the same hardware drives the racks: the
//! PITCH faders become the master tempo and the shuffle, the rotaries and
//! the FX Data bank act on the focused instrument (through the soft
//! takeover), and the buttons become focus, cue, loop, kill and scratch
//! (`performance.rs` applies them). The EQ rotaries, the FX data, the SET
//! CUE / RELOOP / SET LOOP / CUT-KILL / SCRATCH buttons have no function
//! in DJ mode v1 (the per-deck EQ DSP and the loop/scratch do not exist
//! yet — Mixxx P2).
//!
//! MIDI output (native only) drives the BCD's LEDs: [`MidiOut`] opens the
//! output ports, `bcd_connect` runs the connect sequence (CC 99 jog
//! accel on, CC 100 data request), and the app sends the LED diffs
//! (`bcd::BcdLeds::flush`, 30 ms throttle) through `send_cc`.

use std::sync::{Arc, Mutex};

use orb_engine::song::TICKS_PER_BAR;
use orb_player::midi::{ClockSync, Message, MidiRouter, Parser, Timed};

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
    // --- the performance mode's live actions (the BCD drives the racks) ---
    /// An FX Data rotary (CC 13–16), slot 0..3, value 0..127: the focused
    /// instrument's banked parameter, through the soft takeover.
    FxData(u8, u8),
    /// The LOW/MID/HIGH rotaries (CC 3/4/5 A, 7/8/9 B), value 0..127.
    RotLow(DeckId, u8),
    RotMid(DeckId, u8),
    RotHigh(DeckId, u8),
    /// The GAIN rotary (CC 6 A, 10 B), value 0..127: the focused MIX
    /// channel's level.
    RotGain(DeckId, u8),
    /// FX ▼/▲: the previous/next focused instrument.
    FocusPrev,
    FocusNext,
    /// ACTION: back to 303-1, and a TAP (the master tempo).
    FocusHome,
    /// CUE SELECT A/B: the instance the shared controls act on.
    FocusDeck(DeckId),
    /// KEY: the program-synth mode (LED only in v1).
    Key,
    /// SET CUE: the focused pattern on/off.
    SetCue(DeckId),
    /// RELOOP: retrigger (back to the current bar's start).
    Reloop(DeckId),
    /// SET LOOP: the loop on/off.
    SetLoop(DeckId),
    /// CUT/KILL LOW/MID/HIGH: the focused MIX channel's mute.
    KillLow(DeckId),
    KillMid(DeckId),
    KillHigh(DeckId),
    /// SCRATCH held (NoteOn) or released (NoteOff): the jog rolls the
    /// position while held, the focus otherwise.
    Scratch(DeckId, bool),
    /// PITCH A in live mode: the master tempo, absolute, 0..127 →
    /// 60..200 BPM.
    MasterTempo(u8),
    /// PITCH B in live mode: the shuffle, 0..127.
    Shuffle(u8),
    /// FX ON: no function in v1 (no PCF toggle path).
    FxOn,
    /// PHONES/PFL MIX (CC 17): no function in v1.
    PhonesMix(u8),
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
/// `live` is the performance mode: the same hardware drives the racks
/// instead of the decks (the PITCH faders become the master tempo and the
/// shuffle, the rotaries and the FX Data bank act on the focused
/// instrument, the buttons become focus/cue/loop/kill/scratch).
pub fn bcd_action(model: BcdModel, m: &Message, live: bool) -> Option<MidiAction> {
    match *m {
        Message::ControlChange {
            controller, value, ..
        } => match controller {
            11 => Some(if live {
                MidiAction::MasterTempo(value)
            } else {
                MidiAction::Pitch(DeckId::A, value)
            }),
            12 => Some(if live {
                MidiAction::Shuffle(value)
            } else {
                MidiAction::Pitch(DeckId::B, value)
            }),
            0 => Some(MidiAction::Gain(DeckId::A, value)),
            2 => Some(MidiAction::Gain(DeckId::B, value)),
            6 => Some(if live {
                MidiAction::RotGain(DeckId::A, value)
            } else {
                MidiAction::Gain(DeckId::A, value)
            }),
            10 => Some(if live {
                MidiAction::RotGain(DeckId::B, value)
            } else {
                MidiAction::Gain(DeckId::B, value)
            }),
            1 => Some(MidiAction::Xfade(value)),
            19 => Some(MidiAction::Jog(DeckId::A, jog_step(value))),
            18 => Some(MidiAction::Jog(DeckId::B, jog_step(value))),
            3 if live => Some(MidiAction::RotLow(DeckId::A, value)),
            4 if live => Some(MidiAction::RotMid(DeckId::A, value)),
            5 if live => Some(MidiAction::RotHigh(DeckId::A, value)),
            7 if live => Some(MidiAction::RotLow(DeckId::B, value)),
            8 if live => Some(MidiAction::RotMid(DeckId::B, value)),
            9 if live => Some(MidiAction::RotHigh(DeckId::B, value)),
            13 if live => Some(MidiAction::FxData(0, value)),
            14 if live => Some(MidiAction::FxData(1, value)),
            15 if live => Some(MidiAction::FxData(2, value)),
            16 if live => Some(MidiAction::FxData(3, value)),
            17 if live => Some(MidiAction::PhonesMix(value)),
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
                4 if live => Some(MidiAction::SetCue(DeckId::A)),
                5 if live => Some(MidiAction::Reloop(DeckId::A)),
                15 if live => Some(MidiAction::SetLoop(DeckId::A)),
                10 if live => Some(MidiAction::SetCue(DeckId::B)),
                11 if live => Some(MidiAction::Reloop(DeckId::B)),
                23 if live => Some(MidiAction::SetLoop(DeckId::B)),
                12 if live => Some(MidiAction::KillLow(DeckId::A)),
                13 if live => Some(MidiAction::KillMid(DeckId::A)),
                14 if live => Some(MidiAction::KillHigh(DeckId::A)),
                20 if live => Some(MidiAction::KillLow(DeckId::B)),
                21 if live => Some(MidiAction::KillMid(DeckId::B)),
                22 if live => Some(MidiAction::KillHigh(DeckId::B)),
                17 if live => Some(MidiAction::Scratch(DeckId::A, true)),
                25 if live => Some(MidiAction::Scratch(DeckId::B, true)),
                28 if live => Some(MidiAction::Key),
                31 if live => Some(MidiAction::FxOn),
                32 if live => Some(MidiAction::FocusNext),
                33 if live => Some(MidiAction::FocusPrev),
                34 if live => Some(MidiAction::FocusHome),
                35 if live => Some(MidiAction::FocusDeck(DeckId::A)),
                36 if live => Some(MidiAction::FocusDeck(DeckId::B)),
                _ => None,
            }
        }
        // SCRATCH releases (NoteOff): the jog goes back to the focus.
        Message::NoteOff { note, .. } if live => match note {
            17 => Some(MidiAction::Scratch(DeckId::A, false)),
            25 => Some(MidiAction::Scratch(DeckId::B, false)),
            _ => None,
        },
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
    /// The performance mode: the map drives the racks, not the decks.
    /// The app sets it on the mode switch.
    pub live: bool,
    /// The generic MIDI Learn router (the Live PA app sets it): when
    /// present, the raw bytes also feed it, so a learned CC drives its
    /// target and a Learn arm binds the next CC. `None` in the DJ app —
    /// it has no Learn, and an un-drained router would grow unbounded.
    pub router: Option<MidiRouter>,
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
            live: false,
            router: None,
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
    /// gets its messages, the BCD map gets its actions, and the Learn
    /// router gets them too when the app set one.
    pub fn feed(&mut self, time_us: u64, bytes: &[u8]) {
        if let Some(r) = self.router.as_mut() {
            r.feed(time_us, bytes);
        }
        let mut out: Vec<Timed<Message>> = Vec::new();
        self.parser.feed(time_us, bytes, &mut out);
        for t in out {
            self.clock.message(t.time, &t.event);
            if let Some(a) = bcd_action(self.model, &t.event, self.live)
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

/// The MIDI output (native only): the BCD's LEDs. Every output port is
/// opened, as every input port is — the BCD is the device that answers
/// the LED CCs; another device simply ignores them.
#[cfg(not(target_arch = "wasm32"))]
pub struct MidiOut {
    /// The open output connections (kept alive by holding them).
    connections: Vec<midir::MidiOutputConnection>,
    /// The last error (a port that failed to open), shown once.
    pub error: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl MidiOut {
    /// Open every MIDI output port. No port is an error only when the
    /// MIDI system itself fails — an app with no controller still runs,
    /// it just has no LEDs.
    pub fn open_all() -> Self {
        let mut this = Self {
            connections: Vec::new(),
            error: None,
        };
        let probe = match midir::MidiOutput::new("Live PA") {
            Ok(o) => o,
            Err(e) => {
                this.error = Some(format!("MIDI out: {e}"));
                return this;
            }
        };
        for port in probe.ports() {
            let name = probe
                .port_name(&port)
                .unwrap_or_else(|_| "MIDI port".to_string());
            let output = match midir::MidiOutput::new("Live PA") {
                Ok(o) => o,
                Err(e) => {
                    this.error = Some(format!("MIDI out: {e}"));
                    break;
                }
            };
            match output.connect(&port, &format!("Live PA out ({name})")) {
                Ok(c) => this.connections.push(c),
                Err(e) => {
                    this.error = Some(format!("MIDI out: cannot open {name}: {e}"));
                }
            }
        }
        this
    }

    /// Send one CC (channel 1, the BCD's channel) to every open port.
    pub fn send_cc(&mut self, cc: u8, value: u8) {
        for c in self.connections.iter_mut() {
            let _ = c.send(&[0xB0, cc, value]);
        }
    }

    /// The BCD connect sequence (the main app's `bcd_connect`): CC 99
    /// jog accel on, CC 100 data request — the controller answers by
    /// sending its state, and its LEDs come under the app's control.
    pub fn bcd_connect(&mut self) {
        self.send_cc(99, 127);
        self.send_cc(100, 127);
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
            false,
        );
        assert_eq!(play_a_3000, Some(MidiAction::Play(DeckId::A)));
        let play_a_2000 = bcd_action(
            BcdModel::Bcd2000,
            &Message::NoteOn {
                channel: 0,
                note: 18,
                velocity: 127,
            },
            false,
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
                false,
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

    #[test]
    fn bcd_live_map_turns_pitch_into_tempo_and_shuffle() {
        let cc = |c: u8, v: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::ControlChange {
                    channel: 0,
                    controller: c,
                    value: v,
                },
                true,
            )
        };
        assert_eq!(cc(11, 64), Some(MidiAction::MasterTempo(64)));
        assert_eq!(cc(12, 64), Some(MidiAction::Shuffle(64)));
        assert_eq!(cc(3, 90), Some(MidiAction::RotLow(DeckId::A, 90)));
        assert_eq!(cc(9, 90), Some(MidiAction::RotHigh(DeckId::B, 90)));
        assert_eq!(cc(13, 90), Some(MidiAction::FxData(0, 90)));
        assert_eq!(cc(16, 90), Some(MidiAction::FxData(3, 90)));
        assert_eq!(cc(6, 90), Some(MidiAction::RotGain(DeckId::A, 90)));
        assert_eq!(cc(17, 90), Some(MidiAction::PhonesMix(90)));
        assert_eq!(cc(0, 90), Some(MidiAction::Gain(DeckId::A, 90)));
        assert_eq!(cc(1, 90), Some(MidiAction::Xfade(90)));
    }

    #[test]
    fn bcd_live_map_buttons_are_focus_cue_loop_kill_scratch() {
        let note = |n: u8| {
            bcd_action(
                BcdModel::Bcd3000,
                &Message::NoteOn {
                    channel: 0,
                    note: n,
                    velocity: 127,
                },
                true,
            )
        };
        assert_eq!(note(32), Some(MidiAction::FocusNext));
        assert_eq!(note(33), Some(MidiAction::FocusPrev));
        assert_eq!(note(34), Some(MidiAction::FocusHome));
        assert_eq!(note(35), Some(MidiAction::FocusDeck(DeckId::A)));
        assert_eq!(note(36), Some(MidiAction::FocusDeck(DeckId::B)));
        assert_eq!(note(28), Some(MidiAction::Key));
        assert_eq!(note(31), Some(MidiAction::FxOn));
        assert_eq!(note(4), Some(MidiAction::SetCue(DeckId::A)));
        assert_eq!(note(5), Some(MidiAction::Reloop(DeckId::A)));
        assert_eq!(note(15), Some(MidiAction::SetLoop(DeckId::A)));
        assert_eq!(note(12), Some(MidiAction::KillLow(DeckId::A)));
        assert_eq!(note(22), Some(MidiAction::KillHigh(DeckId::B)));
        assert_eq!(note(17), Some(MidiAction::Scratch(DeckId::A, true)));
        // the same buttons do nothing in DJ mode
        let dj = bcd_action(
            BcdModel::Bcd3000,
            &Message::NoteOn {
                channel: 0,
                note: 32,
                velocity: 127,
            },
            false,
        );
        assert_eq!(dj, None);
        // SCRATCH releases on NoteOff
        let off = bcd_action(
            BcdModel::Bcd3000,
            &Message::NoteOff {
                channel: 0,
                note: 17,
                velocity: 0,
            },
            true,
        );
        assert_eq!(off, Some(MidiAction::Scratch(DeckId::A, false)));
    }
}
