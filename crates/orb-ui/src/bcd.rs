//! The Behringer BCD3000 in both systems (DJ + live): the instrument
//! focus, the FX Data bank, the LED feedback and the live-mode dispatch
//! (`memory/dj-live-bcd.md`, `research_notes/bcd3000-live/design.md`).
//!
//! Pure model: no audio, no egui, no MIDI hardware. [`BcdFocus`] is the
//! focused instrument (and its voice/lane, bank, scratch flags and TAP
//! instants); [`fx_bank`] is the FX Data 1–4 table per instrument/voice;
//! [`BcdLeds`] computes the 25 LED states from a [`LedInputs`] snapshot
//! and diffs them for sending; [`apply_live`] translates one DJ [`Action`]
//! into the rack's live meaning (the App calls it for every DJ action
//! while DJ mode is off and a BCD3000 is selected).
//!
//! The BCD2000 keeps its old maps (`dj::bcd_note_map(false)` +
//! `bcd_cc_defaults(false)`): no FX bank, no focus, no LEDs, no live mode.

use std::time::{Duration, Instant};

use orb_engine::song::{Device, TICKS_PER_BAR};
use orb_player::dj::{DeckId, DjControl};
use orb_player::midi::Action;
use orb_player::{Command, Snapshot};

use crate::dj::DjState;
use crate::keys::KeyMode;
use crate::model::Panel;

/// The instruments the BCD focus cycles through, in FX ▲/▼ order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcdInstrument {
    Tb303_1,
    Tb303_2,
    Tr808,
    Tr909,
    Sampler,
}

impl BcdInstrument {
    /// The five, in focus order.
    pub const ALL: [Self; 5] = [
        Self::Tb303_1,
        Self::Tb303_2,
        Self::Tr808,
        Self::Tr909,
        Self::Sampler,
    ];

    /// The pattern row 0..=3, for the 303s, the 808 and the 909 (`None`:
    /// the sampler has its own pattern column).
    pub fn row(self) -> Option<usize> {
        match self {
            Self::Tb303_1 => Some(0),
            Self::Tb303_2 => Some(1),
            Self::Tr808 => Some(2),
            Self::Tr909 => Some(3),
            Self::Sampler => None,
        }
    }

    /// The engine device (`None`: the sampler has no [`Device`]).
    pub fn device(self) -> Option<Device> {
        match self {
            Self::Tb303_1 => Some(Device::Tb303_1),
            Self::Tb303_2 => Some(Device::Tb303_2),
            Self::Tr808 => Some(Device::Tr808),
            Self::Tr909 => Some(Device::Tr909),
            Self::Sampler => None,
        }
    }

    /// The MIX channel 0..=4 (303-1, 303-2, 808, 909, sampler).
    pub fn mix_channel(self) -> usize {
        match self {
            Self::Tb303_1 => 0,
            Self::Tb303_2 => 1,
            Self::Tr808 => 2,
            Self::Tr909 => 3,
            Self::Sampler => 4,
        }
    }

    /// The highest voice/lane the jog selects (the 808's AC + 11, the
    /// 909's and the sampler's 11 lanes BD..RC; the 303s select patterns,
    /// not voices).
    pub fn voice_max(self) -> u8 {
        match self {
            Self::Tb303_1 | Self::Tb303_2 => 0,
            Self::Tr808 => 11,
            Self::Tr909 | Self::Sampler => 10,
        }
    }
}

/// The BCD focus: the instrument the FX Data bank (CC 13–16) and the
/// SEARCH / SET CUE / SET LOOP / RELOOP buttons act on, in live mode (and
/// per deck in DJ mode — [`DjState::focus`]).
#[derive(Clone, Debug)]
pub struct BcdFocus {
    /// The focused instrument.
    pub instrument: BcdInstrument,
    /// The selected voice/lane per instrument (808: 0 AC, 1..=11 BD..CH;
    /// 909/sampler: 0..=10 BD..RC; the 303s keep 0).
    pub voice: [u8; 5],
    /// The shown pattern bank A–D per instrument (kept for the panel's
    /// bank buttons; the engine's pattern carries its own bank).
    pub bank: [u8; 5],
    /// SCRATCH A held (its jog rolls the position).
    pub scratch_a: bool,
    /// SCRATCH B held (its jog rolls the position).
    pub scratch_b: bool,
    /// The last ACTION/TAP press (the TAP tempo and the ACTION LED blink).
    pub last_tap: Option<Instant>,
    /// The last RELOOP A press (its LED blinks 150 ms).
    pub last_retrigger: Option<Instant>,
    /// The last RELOOP B press (its LED blinks 150 ms).
    pub last_retrigger_all: Option<Instant>,
    /// The last SYNC A press (its LED blinks 150 ms).
    pub last_resync: Option<Instant>,
}

impl Default for BcdFocus {
    fn default() -> Self {
        Self {
            instrument: BcdInstrument::Tb303_1,
            voice: [0; 5],
            bank: [0; 5],
            scratch_a: false,
            scratch_b: false,
            last_tap: None,
            last_retrigger: None,
            last_retrigger_all: None,
            last_resync: None,
        }
    }
}

impl BcdFocus {
    fn index(&self) -> usize {
        match self.instrument {
            BcdInstrument::Tb303_1 => 0,
            BcdInstrument::Tb303_2 => 1,
            BcdInstrument::Tr808 => 2,
            BcdInstrument::Tr909 => 3,
            BcdInstrument::Sampler => 4,
        }
    }

    /// The selected voice/lane of the focused instrument.
    pub fn voice(&self) -> u8 {
        self.voice[self.index()]
    }

    /// FX ▲: the next instrument, clamped at the sampler (no wrap).
    pub fn next(&mut self) {
        let i = (self.index() + 1).min(4);
        self.instrument = BcdInstrument::ALL[i];
    }

    /// FX ▼: the previous instrument, clamped at 303-1 (no wrap).
    pub fn prev(&mut self) {
        let i = self.index().saturating_sub(1);
        self.instrument = BcdInstrument::ALL[i];
    }

    /// ACTION: back to 303-1.
    pub fn home(&mut self) {
        self.instrument = BcdInstrument::Tb303_1;
    }

    /// Jump the focus to an instrument (CUE SELECT A/B).
    pub fn jump_to(&mut self, instrument: BcdInstrument) {
        self.instrument = instrument;
    }

    /// Move the focused voice/lane by `delta`, clamped to the
    /// instrument's range; the new voice.
    pub fn jog_voice(&mut self, delta: i32) -> u8 {
        let max = self.instrument.voice_max() as i32;
        let v = (self.voice() as i32 + delta).clamp(0, max) as u8;
        self.voice[self.index()] = v;
        v
    }

    /// The pattern the jog selects for a 303, from the current pattern
    /// (clamped 0..=31).
    pub fn jog_pattern(current: u8, delta: i32) -> u8 {
        (current as i32 + delta).clamp(0, 31) as u8
    }

    /// A TAP: the BPM from the interval since the last tap, `None` for
    /// the first tap or an interval outside 100 ms..2 s (a new series
    /// starts). 20..500 BPM.
    pub fn tap(&mut self, now: Instant) -> Option<u32> {
        let bpm = match self.last_tap {
            Some(prev) => {
                let dt = now.duration_since(prev);
                if dt < Duration::from_millis(100) || dt > Duration::from_secs(2) {
                    None
                } else {
                    Some((60_000 / dt.as_millis().max(1) as u32).clamp(20, 500))
                }
            }
            None => None,
        };
        self.last_tap = Some(now);
        bpm
    }

    /// Whether the instant flashed within the last 150 ms (the LED blink).
    pub fn flashed(t: Option<Instant>, now: Instant) -> bool {
        t.is_some_and(|t| now.duration_since(t) < Duration::from_millis(150))
    }
}

/// One FX Data slot's target: a device controller, or a sampler knob id
/// (`ondamoler.*`, set on the panel — the sampler has no [`Device`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxParam {
    Param(Device, u8),
    Knob(&'static str),
}

fn p(device: Device, ctrl: u8) -> Option<FxParam> {
    Some(FxParam::Param(device, ctrl))
}

fn k(id: &'static str) -> Option<FxParam> {
    Some(FxParam::Knob(id))
}

/// The FX Data 1–4 bank (design §6) for the focused instrument/voice:
/// `None` is a slot with no parameter (the CC does nothing). The 303s are
/// Cutoff/Reso/EnvMod/Decay; the 808/909 are the selected voice's
/// Level/Tune/Decay/Extra; the sampler is the selected lane's
/// Level/Tune/Decay (D4 reserved). The controller numbers are those of
/// `link::controls()` — the `fx_bank_matches_controls` test checks every
/// pair against it.
pub fn fx_bank(instrument: BcdInstrument, voice: u8) -> [Option<FxParam>; 4] {
    use Device::*;
    match instrument {
        BcdInstrument::Tb303_1 => [p(Tb303_1, 3), p(Tb303_1, 4), p(Tb303_1, 5), p(Tb303_1, 6)],
        BcdInstrument::Tb303_2 => [p(Tb303_2, 3), p(Tb303_2, 4), p(Tb303_2, 5), p(Tb303_2, 6)],
        BcdInstrument::Tr808 => match voice {
            0 => [p(Tr808, 2), None, None, None],
            1 => [p(Tr808, 3), p(Tr808, 4), p(Tr808, 5), None],
            2 => [p(Tr808, 6), p(Tr808, 7), None, p(Tr808, 8)],
            3 => [p(Tr808, 9), p(Tr808, 10), None, None],
            4 => [p(Tr808, 12), p(Tr808, 13), None, None],
            5 => [p(Tr808, 15), p(Tr808, 16), None, None],
            6 => [p(Tr808, 18), None, None, None],
            7 => [p(Tr808, 20), None, None, None],
            8 => [p(Tr808, 22), None, None, None],
            9 => [p(Tr808, 23), p(Tr808, 24), p(Tr808, 25), None],
            10 => [p(Tr808, 26), p(Tr808, 27), None, None],
            _ => [p(Tr808, 28), None, None, None],
        },
        // The 909 has no AC lane (its 11 lanes are BD..RC): voice 0 is BD.
        // The design's §6 table lists an AC row too; it is not reachable —
        // see `state.md` (QC).
        BcdInstrument::Tr909 => match voice {
            0 => [p(Tr909, 3), p(Tr909, 4), p(Tr909, 6), p(Tr909, 5)],
            1 => [p(Tr909, 7), p(Tr909, 8), p(Tr909, 9), p(Tr909, 10)],
            2 => [p(Tr909, 11), p(Tr909, 12), p(Tr909, 13), None],
            3 => [p(Tr909, 14), p(Tr909, 15), p(Tr909, 16), None],
            4 => [p(Tr909, 17), p(Tr909, 18), p(Tr909, 19), None],
            5 => [p(Tr909, 20), None, None, None],
            6 => [p(Tr909, 21), None, None, None],
            7 => [p(Tr909, 22), None, p(Tr909, 23), None],
            8 => [p(Tr909, 22), None, p(Tr909, 24), None],
            9 => [p(Tr909, 25), p(Tr909, 26), None, None],
            _ => [p(Tr909, 27), p(Tr909, 28), None, None],
        },
        BcdInstrument::Sampler => match voice {
            0 => [
                k("ondamoler.bd_level"),
                k("ondamoler.bd_tune"),
                k("ondamoler.bd_decay"),
                None,
            ],
            1 => [k("ondamoler.sd_level"), k("ondamoler.sd_tune"), None, None],
            2 => [
                k("ondamoler.lt_level"),
                k("ondamoler.lt_tune"),
                k("ondamoler.lt_decay"),
                None,
            ],
            3 => [
                k("ondamoler.mt_level"),
                k("ondamoler.mt_tune"),
                k("ondamoler.mt_decay"),
                None,
            ],
            4 => [
                k("ondamoler.ht_level"),
                k("ondamoler.ht_tune"),
                k("ondamoler.ht_decay"),
                None,
            ],
            5 => [k("ondamoler.rs_level"), None, None, None],
            6 => [k("ondamoler.cp_level"), None, None, None],
            7 => [k("ondamoler.hh_level"), None, k("ondamoler.ch_decay"), None],
            8 => [k("ondamoler.hh_level"), None, k("ondamoler.oh_decay"), None],
            9 => [k("ondamoler.cc_level"), k("ondamoler.cc_tune"), None, None],
            _ => [k("ondamoler.rc_level"), k("ondamoler.rc_tune"), None, None],
        },
    }
}

/// The state the 25 LEDs read: the rack (live mode) or the decks (DJ
/// mode), the focus, and the flash instants. Built by [`led_inputs`].
#[derive(Clone, Copy, Debug)]
pub struct LedInputs {
    /// `true` is live mode (the rack), `false` DJ mode (the decks).
    pub live: bool,
    /// The transport plays (live mode).
    pub playing: bool,
    /// The transport records (live mode).
    pub recording: bool,
    /// Song mode (live mode).
    pub song_mode: bool,
    /// The MIX channels 1..4 muted (303-1, 303-2, 808, 909; live mode).
    pub channel_muted: [bool; 4],
    /// The sampler muted (live mode).
    pub sampler_muted: bool,
    /// The shared PCF on (live mode).
    pub pcf_on: bool,
    /// The focused instrument.
    pub focus: BcdInstrument,
    /// The focused instrument's MIX channel soloed (live mode).
    pub focus_solo: bool,
    /// SCRATCH A held.
    pub scratch_a: bool,
    /// SCRATCH B held.
    pub scratch_b: bool,
    /// The keyboard mode is Program Synth (live mode).
    pub key_synth: bool,
    /// Deck A plays (DJ mode).
    pub deck_a_playing: bool,
    /// Deck A is cued (DJ mode).
    pub deck_a_cue: bool,
    /// Deck A is synced (DJ mode).
    pub deck_a_synced: bool,
    /// Deck B plays (DJ mode).
    pub deck_b_playing: bool,
    /// Deck B is cued (DJ mode).
    pub deck_b_cue: bool,
    /// Deck B is synced (DJ mode).
    pub deck_b_synced: bool,
    /// Split cue on (DJ mode).
    pub split_cue: bool,
    /// The deck split cue listens to (DJ mode).
    pub cue_deck: Option<DeckId>,
    /// The ACTION LED blinks (a TAP within 150 ms).
    pub flash_action: bool,
    /// The RELOOP A LED blinks (a retrigger within 150 ms).
    pub flash_reloop_a: bool,
    /// The RELOOP B LED blinks (a retrigger-all within 150 ms).
    pub flash_reloop_b: bool,
    /// The SYNC A LED blinks (a resync within 150 ms).
    pub flash_sync_a: bool,
}

impl Default for LedInputs {
    fn default() -> Self {
        Self {
            live: true,
            playing: false,
            recording: false,
            song_mode: false,
            channel_muted: [false; 4],
            sampler_muted: false,
            pcf_on: false,
            focus: BcdInstrument::Tb303_1,
            focus_solo: false,
            scratch_a: false,
            scratch_b: false,
            key_synth: false,
            deck_a_playing: false,
            deck_a_cue: false,
            deck_a_synced: false,
            deck_b_playing: false,
            deck_b_cue: false,
            deck_b_synced: false,
            split_cue: false,
            cue_deck: None,
            flash_action: false,
            flash_reloop_a: false,
            flash_reloop_b: false,
            flash_sync_a: false,
        }
    }
}

/// The 25 LED states by CC (index 1..=25; index 0 unused): `true` is lit
/// (send 127), `false` dark (send 0). The design's §7 table — with the DJ
/// focus-strip proposal (QC decides): in DJ mode the strip (CC 3/4/5/6/25)
/// shows the selected deck's focus (ACTION = 909, KEY = sampler), while in
/// live mode ACTION stays the TAP blink and KEY the key mode, as the table
/// says. A KILL LED lit means cut/muted.
pub fn compute_leds(inp: &LedInputs) -> [bool; 26] {
    use BcdInstrument::*;
    let mut l = [false; 26];
    let f = inp.focus;
    // CUE SELECT B/A: the PFL deck in DJ mode, off in live mode.
    l[1] = !inp.live && inp.split_cue && inp.cue_deck == Some(DeckId::B);
    l[2] = !inp.live && inp.split_cue && inp.cue_deck == Some(DeckId::A);
    // ACTION: the TAP blink; in DJ mode also the 909 focus (the strip).
    l[3] = inp.flash_action || (!inp.live && f == Tr909);
    // The focus strip: FX ▲ (4) = 808, FX ▼ (5) = 303-2, FX ON (6) = 303-1.
    l[4] = f == Tr808;
    l[5] = f == Tb303_2;
    l[6] = f == Tb303_1;
    // EXT IN B/A: off — the app does not know the analog input.
    l[7] = false;
    l[8] = false;
    // CUE B: the focus solo (live) / deck B in cue (DJ).
    l[9] = if inp.live {
        inp.focus_solo
    } else {
        inp.deck_b_cue
    };
    // PLAY B: recording (live) / deck B playing (DJ).
    l[10] = if inp.live {
        inp.recording
    } else {
        inp.deck_b_playing
    };
    l[11] = inp.scratch_b;
    // SYNC B: song mode (live) / deck B synced (DJ).
    l[12] = if inp.live {
        inp.song_mode
    } else {
        inp.deck_b_synced
    };
    l[13] = if inp.live { inp.flash_reloop_b } else { false };
    l[14] = if inp.live { !inp.pcf_on } else { false };
    l[15] = if inp.live { inp.sampler_muted } else { false };
    l[16] = if inp.live {
        inp.channel_muted[3]
    } else {
        false
    };
    // CUE A: the transport stopped (live) / deck A in cue (DJ).
    l[17] = if inp.live {
        !inp.playing
    } else {
        inp.deck_a_cue
    };
    // PLAY A: playing (live) / deck A playing (DJ).
    l[18] = if inp.live {
        inp.playing
    } else {
        inp.deck_a_playing
    };
    l[19] = inp.scratch_a;
    // SYNC A: the resync blink (live) / deck A synced (DJ).
    l[20] = if inp.live {
        inp.flash_sync_a
    } else {
        inp.deck_a_synced
    };
    l[21] = if inp.live { inp.flash_reloop_a } else { false };
    l[22] = if inp.live {
        inp.channel_muted[2]
    } else {
        false
    };
    l[23] = if inp.live {
        inp.channel_muted[1]
    } else {
        false
    };
    l[24] = if inp.live {
        inp.channel_muted[0]
    } else {
        false
    };
    // KEY: the key mode (live) / the sampler focus in DJ mode (the strip).
    l[25] = if inp.live {
        inp.key_synth
    } else {
        f == Sampler
    };
    l
}

/// The LED sender: the last value sent per CC (1..=25) and the last flush
/// instant (the 30 ms throttle). `None` is "never sent": the first flush
/// (or a forced one) sends all 25.
#[derive(Default)]
pub struct BcdLeds {
    last_sent: [Option<u8>; 26],
    last_flush: Option<Instant>,
}

impl BcdLeds {
    /// The CCs to send for `leds` now: what changed since the last flush
    /// (or everything, when `force` — the connect and the controller's
    /// (de)selection). Throttled to 30 ms unless forced.
    pub fn flush(&mut self, leds: &[bool; 26], now: Instant, force: bool) -> Vec<(u8, u8)> {
        if !force
            && let Some(last) = self.last_flush
            && now.duration_since(last) < Duration::from_millis(30)
        {
            return Vec::new();
        }
        self.last_flush = Some(now);
        let mut out = Vec::new();
        for cc in 1..=25u8 {
            let value = if leds[cc as usize] { 127 } else { 0 };
            if force || self.last_sent[cc as usize] != Some(value) {
                self.last_sent[cc as usize] = Some(value);
                out.push((cc, value));
            }
        }
        out
    }

    /// Forget what was sent: the next flush sends all 25.
    pub fn reset(&mut self) {
        self.last_sent = [None; 26];
    }
}

/// The LED inputs from the live state: the snapshot, the panel, the DJ
/// state and the focus (the live focus, or the selected deck's in DJ mode).
pub fn led_inputs(
    snap: &Snapshot,
    panel: &Panel,
    dj: &DjState,
    focus: &BcdFocus,
    key_mode: KeyMode,
    now: Instant,
) -> LedInputs {
    let live = !dj.active;
    let f = if live { focus } else { dj.focus() };
    LedInputs {
        live,
        playing: snap.playing,
        recording: snap.recording,
        song_mode: snap.song_mode,
        channel_muted: [
            snap.mixer.channels[0].enabled == 0,
            snap.mixer.channels[1].enabled == 0,
            snap.mixer.channels[2].enabled == 0,
            snap.mixer.channels[3].enabled == 0,
        ],
        sampler_muted: panel.toggle_on("mixer5.mute"),
        pcf_on: panel.switch("pcf.on") != 0,
        focus: f.instrument,
        focus_solo: panel.solo[f.instrument.mix_channel()],
        scratch_a: f.scratch_a,
        scratch_b: f.scratch_b,
        key_synth: matches!(key_mode, KeyMode::Synth),
        deck_a_playing: dj.deck_a.playing,
        deck_a_cue: dj.deck_a.cue,
        deck_a_synced: dj.deck_a.synced,
        deck_b_playing: dj.deck_b.playing,
        deck_b_cue: dj.deck_b.cue,
        deck_b_synced: dj.deck_b.synced,
        split_cue: dj.split_cue,
        cue_deck: dj.mix().cue_deck,
        flash_action: BcdFocus::flashed(f.last_tap, now),
        flash_reloop_a: BcdFocus::flashed(f.last_retrigger, now),
        flash_reloop_b: BcdFocus::flashed(f.last_retrigger_all, now),
        flash_sync_a: BcdFocus::flashed(f.last_resync, now),
    }
}

/// A CC value 0..127 as a fader position 0..=999.
fn cc_fader(value: u8) -> i32 {
    value as i32 * crate::behavior::FADER_MAX / 127
}

/// A CC value as a switch bit (below 64 off, 64 and up on).
fn cc_bit(value: u8) -> u8 {
    u8::from(value >= 64)
}

/// A jog wheel's relative step: 65..=127 forward, 1..=63 back, else none
/// (64 is the detent; 0 never arrives).
fn jog_steps(value: u8) -> i32 {
    match value {
        65..=127 => 1,
        1..=63 => -1,
        _ => 0,
    }
}

/// The start of the bar the tick falls in.
fn bar_start(tick: i32) -> u32 {
    (tick.max(0) / TICKS_PER_BAR as i32 * TICKS_PER_BAR as i32) as u32
}

/// The next bar line after the tick.
fn next_bar(tick: i32) -> u32 {
    ((tick.max(0) / TICKS_PER_BAR as i32 + 1) * TICKS_PER_BAR as i32) as u32
}

/// One FX Data knob (CC 13–16): the focused instrument/voice's parameter
/// — a device controller goes back as a command, a sampler knob is set on
/// the panel (0..1000). `None`: the slot has no parameter.
fn fx_data(panel: &mut Panel, focus: &BcdFocus, slot: usize, value: u8) -> Option<Command> {
    match fx_bank(focus.instrument, focus.voice())[slot]? {
        FxParam::Param(device, ctrl) => Some(Command::DeviceParam {
            device,
            ctrl,
            value,
        }),
        FxParam::Knob(id) => {
            panel.set_knob(id, value as i32 * 1000 / 127);
            None
        }
    }
}

/// The pattern the focused 303/808/909 plays (the snapshot's, or the
/// panel's row when the engine has none yet).
fn current_pattern(snap: &Snapshot, panel: &Panel, instrument: BcdInstrument) -> u8 {
    let row = instrument.row().unwrap_or(0);
    snap.patterns[row].unwrap_or(panel.rows[row].pattern)
}

/// Set the sampler's pattern, changing its bank first when the pattern
/// falls in another bank (the panel's buttons are per bank).
fn set_sampler_pattern(panel: &mut Panel, new: u8, now_secs: f64) {
    let bank = new / 8;
    if panel.sampler_bank != bank {
        panel.press(
            &format!("pattern_s3m.bank{}", (b'A' + bank) as char),
            now_secs,
        );
    }
    panel.press(&format!("pattern_s3m.pattern{}", (new % 8) + 1), now_secs);
}

/// A SEARCH step (pattern ±1/±8): the focused 303/808/909 changes pattern
/// at the next bar, the sampler changes its own pattern at once.
fn search_pattern(
    panel: &mut Panel,
    snap: &Snapshot,
    focus: &BcdFocus,
    delta: i32,
    now_secs: f64,
) -> Option<Command> {
    match focus.instrument {
        BcdInstrument::Sampler => {
            let new = (panel.sampler_pattern as i32 + delta).clamp(0, 31) as u8;
            set_sampler_pattern(panel, new, now_secs);
            None
        }
        inst => {
            let cur = current_pattern(snap, panel, inst);
            let new = BcdFocus::jog_pattern(cur, delta);
            Some(Command::DeviceParam {
                device: inst.device()?,
                ctrl: 1,
                value: new,
            })
        }
    }
}

/// Toggle a MIX channel's mute (field 0): the command carries the new
/// state, read from the snapshot.
fn mixer_mute(snap: &Snapshot, channel: usize) -> Command {
    let on = snap.mixer.channels[channel].enabled != 0;
    Command::MixerChannel {
        channel: channel as u8,
        field: 0,
        value: u8::from(!on),
    }
}

/// One DJ [`Action`] in live mode (the rack): the BCD3000's live meaning
/// (`memory/dj-live-bcd.md` §3). Returns the [`Command`]s the App sends to
/// the engine; the panel is moved directly (knobs, faders, switches, solo,
/// the sampler's pattern) — the link's sync follows. A button acts on the
/// press (`value > 0`); only SCRATCH reads the release. `now` is the
/// TAP/flash clock, `now_secs` the panel's frame time (for `press`).
pub fn apply_live(
    panel: &mut Panel,
    snap: &Snapshot,
    focus: &mut BcdFocus,
    key_mode: &mut KeyMode,
    action: Action,
    now: Instant,
    now_secs: f64,
) -> Vec<Command> {
    let Action::Dj { control, value } = action else {
        return Vec::new();
    };
    let mut cmds = Vec::new();
    match control {
        // The knobs.
        DjControl::Gain(DeckId::A) => panel.set_fader("mixer1.level", cc_fader(value)),
        DjControl::Gain(DeckId::B) => panel.set_fader("mixer2.level", cc_fader(value)),
        DjControl::Xfade => {
            let (l1, l2) = crate::dj::live_balance(value);
            panel.set_fader("mixer1.level", l1);
            panel.set_fader("mixer2.level", l2);
        }
        DjControl::RotLow(DeckId::A) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_1,
            ctrl: 2,
            value,
        }),
        DjControl::RotMid(DeckId::A) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_1,
            ctrl: 7,
            value,
        }),
        DjControl::RotHigh(DeckId::A) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_1,
            ctrl: 8,
            value: cc_bit(value),
        }),
        DjControl::RotGain(DeckId::A) => panel.set_fader("mixer1.level", cc_fader(value)),
        DjControl::RotLow(DeckId::B) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_2,
            ctrl: 2,
            value,
        }),
        DjControl::RotMid(DeckId::B) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_2,
            ctrl: 7,
            value,
        }),
        DjControl::RotHigh(DeckId::B) => cmds.push(Command::DeviceParam {
            device: Device::Tb303_2,
            ctrl: 8,
            value: cc_bit(value),
        }),
        DjControl::RotGain(DeckId::B) => panel.set_fader("mixer2.level", cc_fader(value)),
        DjControl::Pitch(DeckId::A) => {
            // 20..500 BPM, linear (the panel shows the tempo).
            let bpm = 20 + value as u32 * 480 / 127;
            cmds.push(Command::Tempo(bpm * 1000));
        }
        DjControl::Pitch(DeckId::B) => cmds.push(Command::Shuffle(value)),
        DjControl::FxData1 => {
            if let Some(cmd) = fx_data(panel, focus, 0, value) {
                cmds.push(cmd);
            }
        }
        DjControl::FxData2 => {
            if let Some(cmd) = fx_data(panel, focus, 1, value) {
                cmds.push(cmd);
            }
        }
        DjControl::FxData3 => {
            if let Some(cmd) = fx_data(panel, focus, 2, value) {
                cmds.push(cmd);
            }
        }
        DjControl::FxData4 => {
            if let Some(cmd) = fx_data(panel, focus, 3, value) {
                cmds.push(cmd);
            }
        }
        DjControl::PhonesMix => {}
        DjControl::Master => panel.set_fader("master.fader", cc_fader(value)),
        DjControl::Jog(DeckId::A) => {
            let steps = jog_steps(value);
            if steps != 0 {
                if focus.scratch_a {
                    // SCRATCH A held: the jog rolls the position (±32 ticks).
                    cmds.push(Command::Position((snap.tick + steps * 32).max(0) as f64));
                } else {
                    match focus.instrument {
                        BcdInstrument::Tb303_1 | BcdInstrument::Tb303_2 => {
                            let cur = current_pattern(snap, panel, focus.instrument);
                            let pat = BcdFocus::jog_pattern(cur, steps);
                            cmds.push(Command::DeviceParam {
                                device: focus.instrument.device().unwrap(),
                                ctrl: 1,
                                value: pat,
                            });
                        }
                        BcdInstrument::Tr808 => {
                            panel.inst808 = focus.jog_voice(steps) as usize;
                        }
                        BcdInstrument::Tr909 => {
                            panel.inst909 = focus.jog_voice(steps) as usize + 1;
                        }
                        BcdInstrument::Sampler => {
                            panel.sampler_inst = focus.jog_voice(steps) as usize + 1;
                        }
                    }
                }
            }
        }
        DjControl::Jog(DeckId::B) => {
            let steps = jog_steps(value);
            if steps != 0 {
                if focus.scratch_b {
                    cmds.push(Command::Position((snap.tick + steps * 32).max(0) as f64));
                } else {
                    // D-BCD-3: the position in bars.
                    let to = (snap.tick + steps * TICKS_PER_BAR as i32).max(0) as u32;
                    cmds.push(Command::Locate(to));
                }
            }
        }
        // The buttons (press only, unless noted).
        DjControl::FocusPrev => {
            if value > 0 {
                focus.prev();
            }
        }
        DjControl::FocusNext => {
            if value > 0 {
                focus.next();
            }
        }
        DjControl::FocusHome => {
            if value > 0 {
                focus.home();
                if let Some(bpm) = focus.tap(now) {
                    cmds.push(Command::Tempo(bpm * 1000));
                }
            }
        }
        DjControl::Focus303 => {
            if value > 0 {
                focus.jump_to(BcdInstrument::Tb303_1);
            }
        }
        DjControl::FocusSampler => {
            if value > 0 {
                focus.jump_to(BcdInstrument::Sampler);
            }
        }
        DjControl::LoadPrev(DeckId::A) => {
            if value > 0
                && let Some(cmd) = search_pattern(panel, snap, focus, -1, now_secs)
            {
                cmds.push(cmd);
            }
        }
        DjControl::LoadNext(DeckId::A) => {
            if value > 0
                && let Some(cmd) = search_pattern(panel, snap, focus, 1, now_secs)
            {
                cmds.push(cmd);
            }
        }
        DjControl::LoadPrev(DeckId::B) => {
            if value > 0
                && let Some(cmd) = search_pattern(panel, snap, focus, -8, now_secs)
            {
                cmds.push(cmd);
            }
        }
        DjControl::LoadNext(DeckId::B) => {
            if value > 0
                && let Some(cmd) = search_pattern(panel, snap, focus, 8, now_secs)
            {
                cmds.push(cmd);
            }
        }
        DjControl::NudgeBack(_) => {
            if value > 0 {
                cmds.push(Command::Position((snap.tick - 32).max(0) as f64));
            }
        }
        DjControl::NudgeFwd(_) => {
            if value > 0 {
                cmds.push(Command::Position((snap.tick + 32).max(0) as f64));
            }
        }
        DjControl::SetCue(_) => {
            if value > 0 {
                match focus.instrument {
                    BcdInstrument::Sampler => panel.press("pattern_s3m.on", now_secs),
                    inst => {
                        let row = inst.row().unwrap();
                        let on = panel.toggle_on(&format!("pattern{}.on", row + 1));
                        cmds.push(Command::DeviceParam {
                            device: inst.device().unwrap(),
                            ctrl: 0,
                            value: u8::from(!on),
                        });
                    }
                }
            }
        }
        DjControl::Reloop(DeckId::A) => {
            if value > 0 {
                cmds.push(Command::Locate(bar_start(snap.tick)));
                focus.last_retrigger = Some(now);
            }
        }
        DjControl::Reloop(DeckId::B) => {
            if value > 0 {
                cmds.push(Command::Locate(bar_start(snap.tick)));
                focus.last_retrigger_all = Some(now);
            }
        }
        DjControl::KillLow(DeckId::A) => {
            if value > 0 {
                cmds.push(mixer_mute(snap, 0));
            }
        }
        DjControl::KillMid(DeckId::A) => {
            if value > 0 {
                cmds.push(mixer_mute(snap, 1));
            }
        }
        DjControl::KillHigh(DeckId::A) => {
            if value > 0 {
                cmds.push(mixer_mute(snap, 2));
            }
        }
        DjControl::KillLow(DeckId::B) => {
            if value > 0 {
                cmds.push(mixer_mute(snap, 3));
            }
        }
        DjControl::KillMid(DeckId::B) => {
            if value > 0 {
                // The sampler's bus mute is the panel's `mixer5.mute`
                // toggle (the same path as clicking its MIX LED).
                panel.press("mixs3m.activity", now_secs);
            }
        }
        DjControl::KillHigh(DeckId::B) => {
            if value > 0 {
                let on = panel.switch("pcf.on") != 0;
                cmds.push(Command::DeviceParam {
                    device: Device::Pcf,
                    ctrl: 0,
                    value: u8::from(!on),
                });
            }
        }
        DjControl::SetLoop(DeckId::A) => {
            if value > 0 {
                match focus.instrument {
                    BcdInstrument::Sampler => {
                        let new_bank = (panel.sampler_bank + 1) % 4;
                        let new = new_bank * 8 + (panel.sampler_pattern % 8);
                        set_sampler_pattern(panel, new, now_secs);
                    }
                    inst => {
                        let cur = current_pattern(snap, panel, inst);
                        let new_bank = (cur / 8 + 1) % 4;
                        let new = new_bank * 8 + (cur % 8);
                        cmds.push(Command::DeviceParam {
                            device: inst.device().unwrap(),
                            ctrl: 1,
                            value: new,
                        });
                    }
                }
            }
        }
        DjControl::SetLoop(DeckId::B) => {
            if value > 0 {
                cmds.push(Command::LoopOn(!snap.loop_on));
            }
        }
        DjControl::Sync(DeckId::A) => {
            if value > 0 {
                cmds.push(Command::Locate(next_bar(snap.tick)));
                focus.last_resync = Some(now);
            }
        }
        DjControl::Sync(DeckId::B) => {
            if value > 0 {
                // The panel's switch path turns record off when leaving
                // song mode (`sub_42A058`).
                panel.set_switch("transport.mode", u8::from(!snap.song_mode));
            }
        }
        DjControl::Scratch(DeckId::A) => focus.scratch_a = value > 0,
        DjControl::Scratch(DeckId::B) => focus.scratch_b = value > 0,
        DjControl::Play(DeckId::A) => {
            if value > 0 {
                cmds.push(if snap.playing {
                    Command::Stop
                } else {
                    Command::Play
                });
            }
        }
        DjControl::Play(DeckId::B) => {
            if value > 0 && snap.song_mode {
                cmds.push(Command::Record(!snap.recording));
            }
        }
        DjControl::Cue(DeckId::A) => {
            if value > 0 {
                cmds.push(Command::Stop);
            }
        }
        DjControl::Cue(DeckId::B) => {
            if value > 0 {
                // Solo the focus: its MIX channel alone, or all off when
                // it already is the only solo (the engine has no solo —
                // panel state only).
                let ch = focus.instrument.mix_channel();
                let only = panel.solo[ch] && panel.solo.iter().filter(|&&s| s).count() == 1;
                panel.solo = [false; 5];
                if !only {
                    panel.solo[ch] = true;
                }
            }
        }
        DjControl::Key => {
            if value > 0 {
                *key_mode = match *key_mode {
                    KeyMode::Synth => KeyMode::Patterns,
                    KeyMode::Patterns => KeyMode::Synth,
                };
            }
        }
        DjControl::FxOn => {}
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::dj::DjControl;

    fn snap_playing() -> Snapshot {
        Snapshot {
            playing: true,
            tick: 2 * TICKS_PER_BAR as i32 + 100,
            patterns: [Some(5), Some(9), Some(0), Some(3)],
            ..Default::default()
        }
    }

    fn dj(action_control: DjControl, value: u8) -> Action {
        Action::Dj {
            control: action_control,
            value,
        }
    }

    /// The single command `apply_live` returned (`Command` has no
    /// `PartialEq`/`Debug`, so the tests match on it).
    fn only(cmds: Vec<Command>) -> Command {
        assert_eq!(cmds.len(), 1);
        cmds.into_iter().next().unwrap()
    }

    #[test]
    fn focus_cycles_without_wrap_and_jumps() {
        let mut f = BcdFocus::default();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        f.prev();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        for _ in 0..10 {
            f.next();
        }
        assert_eq!(f.instrument, BcdInstrument::Sampler);
        f.home();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        f.jump_to(BcdInstrument::Tr909);
        assert_eq!(f.instrument, BcdInstrument::Tr909);
        f.prev();
        assert_eq!(f.instrument, BcdInstrument::Tr808);
        f.jump_to(BcdInstrument::Sampler);
        assert_eq!(f.instrument, BcdInstrument::Sampler);
    }

    #[test]
    fn focus_jog_clamps_voices_and_patterns() {
        let mut f = BcdFocus::default();
        f.jump_to(BcdInstrument::Tr808);
        assert_eq!(f.jog_voice(3), 3);
        assert_eq!(f.jog_voice(99), 11);
        assert_eq!(f.jog_voice(-99), 0);
        f.jump_to(BcdInstrument::Tr909);
        assert_eq!(f.jog_voice(99), 10);
        f.jump_to(BcdInstrument::Sampler);
        assert_eq!(f.jog_voice(99), 10);
        assert_eq!(BcdFocus::jog_pattern(31, 1), 31);
        assert_eq!(BcdFocus::jog_pattern(0, -1), 0);
        assert_eq!(BcdFocus::jog_pattern(5, 8), 13);
    }

    #[test]
    fn tap_tempo_needs_two_taps_in_range() {
        let mut f = BcdFocus::default();
        let t0 = Instant::now();
        assert_eq!(f.tap(t0), None);
        // 500 ms apart: 120 BPM.
        assert_eq!(f.tap(t0 + Duration::from_millis(500)), Some(120));
        // A 50 ms bounce starts no new measurement.
        assert_eq!(f.tap(t0 + Duration::from_millis(550)), None);
        // A 3 s gap restarts the series.
        assert_eq!(f.tap(t0 + Duration::from_millis(3550)), None);
        assert_eq!(f.tap(t0 + Duration::from_millis(4050)), Some(120));
    }

    #[test]
    fn fx_bank_303_is_cutoff_reso_envmod_decay() {
        assert_eq!(
            fx_bank(BcdInstrument::Tb303_1, 0),
            [
                Some(FxParam::Param(Device::Tb303_1, 3)),
                Some(FxParam::Param(Device::Tb303_1, 4)),
                Some(FxParam::Param(Device::Tb303_1, 5)),
                Some(FxParam::Param(Device::Tb303_1, 6)),
            ]
        );
        assert_eq!(
            fx_bank(BcdInstrument::Tb303_2, 0),
            [
                Some(FxParam::Param(Device::Tb303_2, 3)),
                Some(FxParam::Param(Device::Tb303_2, 4)),
                Some(FxParam::Param(Device::Tb303_2, 5)),
                Some(FxParam::Param(Device::Tb303_2, 6)),
            ]
        );
    }

    #[test]
    fn fx_bank_808_voices_and_909_voices() {
        // 808 BD: level/tone/decay; SD: level/tone/snappy on D4.
        assert_eq!(
            fx_bank(BcdInstrument::Tr808, 1),
            [
                Some(FxParam::Param(Device::Tr808, 3)),
                Some(FxParam::Param(Device::Tr808, 4)),
                Some(FxParam::Param(Device::Tr808, 5)),
                None,
            ]
        );
        assert_eq!(
            fx_bank(BcdInstrument::Tr808, 2),
            [
                Some(FxParam::Param(Device::Tr808, 6)),
                Some(FxParam::Param(Device::Tr808, 7)),
                None,
                Some(FxParam::Param(Device::Tr808, 8)),
            ]
        );
        // 909 BD: level/tune/decay/attack; SD: level/tune/tone/snappy.
        assert_eq!(
            fx_bank(BcdInstrument::Tr909, 0),
            [
                Some(FxParam::Param(Device::Tr909, 3)),
                Some(FxParam::Param(Device::Tr909, 4)),
                Some(FxParam::Param(Device::Tr909, 6)),
                Some(FxParam::Param(Device::Tr909, 5)),
            ]
        );
        assert_eq!(
            fx_bank(BcdInstrument::Tr909, 1),
            [
                Some(FxParam::Param(Device::Tr909, 7)),
                Some(FxParam::Param(Device::Tr909, 8)),
                Some(FxParam::Param(Device::Tr909, 9)),
                Some(FxParam::Param(Device::Tr909, 10)),
            ]
        );
        // 909 CH and OH share hh_level, with their own decays.
        assert_eq!(
            fx_bank(BcdInstrument::Tr909, 7),
            [
                Some(FxParam::Param(Device::Tr909, 22)),
                None,
                Some(FxParam::Param(Device::Tr909, 23)),
                None,
            ]
        );
        assert_eq!(
            fx_bank(BcdInstrument::Tr909, 8),
            [
                Some(FxParam::Param(Device::Tr909, 22)),
                None,
                Some(FxParam::Param(Device::Tr909, 24)),
                None,
            ]
        );
    }

    #[test]
    fn fx_bank_sampler_lanes_are_knobs() {
        assert_eq!(
            fx_bank(BcdInstrument::Sampler, 0),
            [
                Some(FxParam::Knob("ondamoler.bd_level")),
                Some(FxParam::Knob("ondamoler.bd_tune")),
                Some(FxParam::Knob("ondamoler.bd_decay")),
                None,
            ]
        );
        // CH/OH share hh_level, with their own decays; D4 reserved.
        assert_eq!(
            fx_bank(BcdInstrument::Sampler, 7),
            [
                Some(FxParam::Knob("ondamoler.hh_level")),
                None,
                Some(FxParam::Knob("ondamoler.ch_decay")),
                None,
            ]
        );
        // SD has no decay knob in SAMPLER_KNOB_BYTES.
        assert_eq!(
            fx_bank(BcdInstrument::Sampler, 1),
            [
                Some(FxParam::Knob("ondamoler.sd_level")),
                Some(FxParam::Knob("ondamoler.sd_tune")),
                None,
                None,
            ]
        );
    }

    #[test]
    fn fx_bank_matches_controls() {
        // Every (device, ctrl) pair of the bank is the pair
        // `link::controls()` gives for its name — the table is authoritative.
        let controls = crate::link::controls();
        let check = |name: &str, want: Option<FxParam>| {
            let got = controls.get(name).map(|&(d, c)| FxParam::Param(d, c));
            assert_eq!(got, want, "{name}");
        };
        check("tb303_1.cutoff", fx_bank(BcdInstrument::Tb303_1, 0)[0]);
        check("tb303_2.decay", fx_bank(BcdInstrument::Tb303_2, 0)[3]);
        check("tr808.bd_tone", fx_bank(BcdInstrument::Tr808, 1)[1]);
        check("tr808.sd_snappy", fx_bank(BcdInstrument::Tr808, 2)[3]);
        check("tr808.cy_decay", fx_bank(BcdInstrument::Tr808, 9)[2]);
        check("tr808.ch_level", fx_bank(BcdInstrument::Tr808, 11)[0]);
        check("tr909.bd_attack", fx_bank(BcdInstrument::Tr909, 0)[3]);
        check("tr909.sd_tone", fx_bank(BcdInstrument::Tr909, 1)[2]);
        check("tr909.ch_decay", fx_bank(BcdInstrument::Tr909, 7)[2]);
        check("tr909.oh_decay", fx_bank(BcdInstrument::Tr909, 8)[2]);
        check("tr909.rc_tune", fx_bank(BcdInstrument::Tr909, 10)[1]);
        // The sampler knobs exist in SAMPLER_KNOB_BYTES.
        for lane in 0..=10u8 {
            for slot in fx_bank(BcdInstrument::Sampler, lane) {
                if let Some(FxParam::Knob(id)) = slot {
                    let name = id.strip_prefix("ondamoler.").unwrap();
                    assert!(
                        crate::model::sampler_knob_byte(name).is_some(),
                        "{id} is not a sampler knob"
                    );
                }
            }
        }
    }

    #[test]
    fn leds_live_fixture() {
        // Playing, 303-1 muted, PCF off, song mode, focus on the 808.
        let inp = LedInputs {
            playing: true,
            song_mode: true,
            channel_muted: [true, false, false, false],
            focus: BcdInstrument::Tr808,
            ..Default::default()
        };
        let l = compute_leds(&inp);
        assert!(!l[1] && !l[2]); // no PFL in live mode
        assert!(!l[3]); // no TAP flash
        assert!(l[4]); // focus = 808
        assert!(!l[5] && !l[6]);
        assert!(!l[9]); // no solo
        assert!(!l[10]); // not recording
        assert!(l[12]); // song mode lights SYNC B
        assert!(l[14]); // PCF off lights HIGH KILL B
        assert!(!l[17]); // playing: CUE A dark
        assert!(l[18]); // PLAY A lit
        assert!(l[24]); // 303-1 muted lights LOW KILL A
        assert!(!l[22] && !l[23]); // 808 and 303-2 sounding
        assert!(!l[25]); // Select Patterns
    }

    #[test]
    fn leds_dj_fixture() {
        // Deck A playing + cue, deck B synced, focus of the selected deck
        // on the sampler.
        let inp = LedInputs {
            live: false,
            deck_a_playing: true,
            deck_a_cue: true,
            deck_b_synced: true,
            split_cue: true,
            cue_deck: Some(DeckId::A),
            focus: BcdInstrument::Sampler,
            ..Default::default()
        };
        let l = compute_leds(&inp);
        assert!(l[2]); // deck A in PFL
        assert!(!l[1]);
        assert!(!l[3]); // no TAP flash, focus is not 909
        assert!(!l[4] && !l[5] && !l[6]);
        assert!(l[25]); // the strip shows the sampler in DJ mode
        assert!(l[17]); // deck A in cue
        assert!(l[18]); // deck A playing
        assert!(!l[10]); // deck B not playing
        assert!(l[12]); // deck B synced
        assert!(!l[20]); // deck A not synced
    }

    #[test]
    fn leds_only_send_what_changed() {
        let mut sender = BcdLeds::default();
        let now = Instant::now();
        let inp = LedInputs {
            playing: true,
            ..Default::default()
        };
        let leds = compute_leds(&inp);
        let first = sender.flush(&leds, now, false);
        assert_eq!(first.len(), 25);
        // Nothing changed and 30 ms have not passed: nothing to send.
        let second = sender.flush(&leds, now, false);
        assert!(second.is_empty());
        // 30 ms later, still nothing changed: nothing to send.
        let third = sender.flush(&leds, now + Duration::from_millis(30), false);
        assert!(third.is_empty());
        // One LED changed: only it goes out — 30 ms after the previous
        // flush (the throttle restarts at every non-throttled flush).
        let mut inp2 = inp;
        inp2.recording = true;
        let leds2 = compute_leds(&inp2);
        let fourth = sender.flush(&leds2, now + Duration::from_millis(61), false);
        assert_eq!(fourth, vec![(10, 127)]);
        // Forced: all 25 go out again.
        let fifth = sender.flush(&leds2, now + Duration::from_millis(61), true);
        assert_eq!(fifth.len(), 25);
    }

    #[test]
    fn live_jog_b_moves_by_bars_and_scratch_nudges() {
        let mut panel = Panel::default();
        let snap = snap_playing();
        let mut focus = BcdFocus::default();
        let mut key_mode = KeyMode::Patterns;
        let now = Instant::now();
        // Jog B +1: one bar forward from the current tick (D-BCD-3) —
        // 2 bars + 100 ticks in, so 3 bars + 100 ticks out.
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::Jog(DeckId::B), 65),
            now,
            0.0,
        );
        assert!(matches!(only(cmds), Command::Locate(n) if n == 3 * 768 + 100));
        // SCRATCH B held: the jog nudges ±32 ticks.
        focus.scratch_b = true;
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::Jog(DeckId::B), 1),
            now,
            0.0,
        );
        assert!(matches!(
            only(cmds),
            Command::Position(p) if p == (2 * 768 + 100 - 32) as f64
        ));
    }

    #[test]
    fn live_crossfader_balances_the_303s() {
        let mut panel = Panel::default();
        let snap = snap_playing();
        let mut focus = BcdFocus::default();
        let mut key_mode = KeyMode::Patterns;
        let now = Instant::now();
        apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::Xfade, 0),
            now,
            0.0,
        );
        assert_eq!(panel.fader("mixer1.level"), 999);
        assert_eq!(panel.fader("mixer2.level"), 0);
        apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::Xfade, 127),
            now,
            0.0,
        );
        assert_eq!(panel.fader("mixer1.level"), 0);
        assert_eq!(panel.fader("mixer2.level"), 999);
    }

    #[test]
    fn live_search_and_bank_step_the_focus_pattern() {
        let mut panel = Panel::default();
        let snap = snap_playing(); // 303-1 plays pattern 5
        let mut focus = BcdFocus::default();
        let mut key_mode = KeyMode::Patterns;
        let now = Instant::now();
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::LoadNext(DeckId::A), 127),
            now,
            0.0,
        );
        assert!(matches!(
            only(cmds),
            Command::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 1,
                value: 6,
            }
        ));
        // SET LOOP A: bank B, same step in the bank (5 -> 13).
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::SetLoop(DeckId::A), 127),
            now,
            0.0,
        );
        assert!(matches!(
            only(cmds),
            Command::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 1,
                value: 13,
            }
        ));
    }

    #[test]
    fn live_fx_data_follows_the_focus() {
        let mut panel = Panel::default();
        let snap = snap_playing();
        let mut focus = BcdFocus::default();
        let mut key_mode = KeyMode::Patterns;
        let now = Instant::now();
        // 303-1: Data 1 is Cutoff (ctrl 3).
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::FxData1, 100),
            now,
            0.0,
        );
        assert!(matches!(
            only(cmds),
            Command::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 3,
                value: 100,
            }
        ));
        // 808, voice BD (1): Data 2 is Tone (ctrl 4).
        focus.jump_to(BcdInstrument::Tr808);
        focus.jog_voice(1);
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::FxData2, 90),
            now,
            0.0,
        );
        assert!(matches!(
            only(cmds),
            Command::DeviceParam {
                device: Device::Tr808,
                ctrl: 4,
                value: 90,
            }
        ));
        // Sampler, lane BD (0): Data 1 is the bd_level knob (0..1000).
        focus.jump_to(BcdInstrument::Sampler);
        let cmds = apply_live(
            &mut panel,
            &snap,
            &mut focus,
            &mut key_mode,
            dj(DjControl::FxData1, 127),
            now,
            0.0,
        );
        assert!(cmds.is_empty());
        assert_eq!(panel.stored_knob("ondamoler.bd_level", -1), 1000);
    }
}
