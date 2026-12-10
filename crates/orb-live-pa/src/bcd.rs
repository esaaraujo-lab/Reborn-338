//! The Behringer BCD3000/BCD2000 live model for the performance mode:
//! the instrument focus, the FX Data bank and the LED feedback.
//!
//! Pure model: no audio, no egui, no MIDI hardware. Ported (and adapted)
//! from our own `bcd3000-live` branch (`crates/orb-ui/src/bcd.rs`,
//! commit `0f966ea`) — the BCD map itself comes from the manuals
//! (`memory/dj-live-bcd.md`). Nothing here is Mixxx code: the Mixxx
//! skills only describe the behavior (MIDI Learn, soft takeover) that
//! this module implements in Rust.
//!
//! [`BcdFocus`] is the focused instrument (and its voice/lane, bank,
//! scratch flags and TAP instants); [`fx_bank`] is the FX Data 1–4 table
//! per instrument/voice; [`BcdLeds`] computes the 25 LED states and diffs
//! them for sending. The dispatch (what a control DOES to an instance)
//! lives in `performance.rs`, which sends the engine `Command`s — this
//! module never touches a `Panel` or a `Link`.

use std::time::Duration;

use orb_engine::song::Device;
use web_time::Instant;

/// The instruments the BCD focus cycles through, in FX ▲/▼ order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BcdInstrument {
    Tb303_1,
    Tb303_2,
    Tr808,
    Tr909,
    /// The RBR 707 row (the sampler/`ondamoler` row of the rack).
    Tr707,
}

impl BcdInstrument {
    /// The five, in focus order.
    pub const ALL: [Self; 5] = [
        Self::Tb303_1,
        Self::Tb303_2,
        Self::Tr808,
        Self::Tr909,
        Self::Tr707,
    ];

    /// The name the performance surface shows.
    pub fn name(self) -> &'static str {
        match self {
            Self::Tb303_1 => "303-1",
            Self::Tb303_2 => "303-2",
            Self::Tr808 => "808",
            Self::Tr909 => "909",
            Self::Tr707 => "707",
        }
    }

    /// The pattern row 0..=3, for the 303s, the 808 and the 909 (`None`:
    /// the 707 has its own pattern column).
    pub fn row(self) -> Option<usize> {
        match self {
            Self::Tb303_1 => Some(0),
            Self::Tb303_2 => Some(1),
            Self::Tr808 => Some(2),
            Self::Tr909 => Some(3),
            Self::Tr707 => None,
        }
    }

    /// The engine device (`None`: the 707 has no [`Device`]).
    pub fn device(self) -> Option<Device> {
        match self {
            Self::Tb303_1 => Some(Device::Tb303_1),
            Self::Tb303_2 => Some(Device::Tb303_2),
            Self::Tr808 => Some(Device::Tr808),
            Self::Tr909 => Some(Device::Tr909),
            Self::Tr707 => None,
        }
    }

    /// The MIX channel 0..=4 (303-1, 303-2, 808, 909, 707).
    pub fn mix_channel(self) -> usize {
        match self {
            Self::Tb303_1 => 0,
            Self::Tb303_2 => 1,
            Self::Tr808 => 2,
            Self::Tr909 => 3,
            Self::Tr707 => 4,
        }
    }

    /// The highest voice/lane the jog selects (the 808's AC + 11, the
    /// 909's and the 707's 11 lanes BD..RC; the 303s select patterns,
    /// not voices).
    pub fn voice_max(self) -> u8 {
        match self {
            Self::Tb303_1 | Self::Tb303_2 => 0,
            Self::Tr808 => 11,
            Self::Tr909 | Self::Tr707 => 10,
        }
    }
}

/// The BCD focus: the instrument the FX Data bank (CC 13–16) and the
/// SEARCH / SET CUE / SET LOOP / RELOOP buttons act on, per instance.
#[derive(Clone, Debug)]
pub struct BcdFocus {
    /// The focused instrument.
    pub instrument: BcdInstrument,
    /// The selected voice/lane per instrument (808: 0 AC, 1..=11 BD..CH;
    /// 909/707: 0..=10 BD..RC; the 303s keep 0).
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
            BcdInstrument::Tr707 => 4,
        }
    }

    /// The selected voice/lane of the focused instrument.
    pub fn voice(&self) -> u8 {
        self.voice[self.index()]
    }

    /// FX ▲: the next instrument, clamped at the 707 (no wrap).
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

/// One FX Data slot's target: a device controller, or a 707 lane knob id
/// (`ondamoler.*`, set on the panel in the main app — the 707 has no
/// [`Device`], so in the Live PA these slots are inert in v1, D-PERF-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// The FX Data 1–4 bank for the focused instrument/voice: `None` is a
/// slot with no parameter (the CC does nothing). The 303s are
/// Cutoff/Reso/EnvMod/Decay; the 808/909 are the selected voice's
/// Level/Tune/Decay/Extra; the 707 is the selected lane's
/// Level/Tune/Decay (D4 reserved). The controller numbers are those of
/// `link::controls()` — the `fx_bank_matches_controls` test of the
/// `bcd3000-live` branch checks every pair against it.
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
        // The design's §6 table lists an AC row too; it is not reachable.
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
        BcdInstrument::Tr707 => match voice {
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

/// The state the 25 LEDs read: the performance mode's instances, the
/// focus, and the flash instants.
#[derive(Clone, Copy, Debug)]
pub struct LedInputs {
    /// `true` is performance mode (the racks), `false` DJ mode (the decks).
    pub live: bool,
    /// The transport plays (performance mode: either instance plays).
    pub playing: bool,
    /// The transport records (performance mode).
    pub recording: bool,
    /// Song mode (performance mode).
    pub song_mode: bool,
    /// The MIX channels 1..4 muted (303-1, 303-2, 808, 909).
    pub channel_muted: [bool; 4],
    /// The 707 muted (performance mode; the Studio path has no live mute
    /// in v1, so this stays false — D-PERF-2).
    pub sampler_muted: bool,
    /// The shared PCF on (performance mode).
    pub pcf_on: bool,
    /// The focused instrument (of the master instance).
    pub focus: BcdInstrument,
    /// The focused instrument's MIX channel soloed (performance mode).
    pub focus_solo: bool,
    /// SCRATCH A held.
    pub scratch_a: bool,
    /// SCRATCH B held.
    pub scratch_b: bool,
    /// The keyboard mode is Program Synth (performance mode).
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
    pub cue_deck: Option<crate::deck::DeckId>,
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
/// (send 127), `false` dark (send 0). A KILL LED lit means cut/muted.
pub fn compute_leds(inp: &LedInputs) -> [bool; 26] {
    use BcdInstrument::*;
    let mut l = [false; 26];
    let f = inp.focus;
    // CUE SELECT B/A: the PFL deck in DJ mode, off in performance mode.
    l[1] = !inp.live && inp.split_cue && inp.cue_deck == Some(crate::deck::DeckId::B);
    l[2] = !inp.live && inp.split_cue && inp.cue_deck == Some(crate::deck::DeckId::A);
    // ACTION: the TAP blink; in DJ mode also the 909 focus (the strip).
    l[3] = inp.flash_action || (!inp.live && f == Tr909);
    // The focus strip: FX ▲ (4) = 808, FX ▼ (5) = 303-2, FX ON (6) = 303-1.
    l[4] = f == Tr808;
    l[5] = f == Tb303_2;
    l[6] = f == Tb303_1;
    // EXT IN B/A: off — the app does not know the analog input.
    l[7] = false;
    l[8] = false;
    // CUE B: the focus solo (performance) / deck B in cue (DJ).
    l[9] = if inp.live {
        inp.focus_solo
    } else {
        inp.deck_b_cue
    };
    // PLAY B: recording (performance) / deck B playing (DJ).
    l[10] = if inp.live {
        inp.recording
    } else {
        inp.deck_b_playing
    };
    l[11] = inp.scratch_b;
    // SYNC B: song mode (performance) / deck B synced (DJ).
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
    // CUE A: the transport stopped (performance) / deck A in cue (DJ).
    l[17] = if inp.live {
        !inp.playing
    } else {
        inp.deck_a_cue
    };
    // PLAY A: playing (performance) / deck A playing (DJ).
    l[18] = if inp.live {
        inp.playing
    } else {
        inp.deck_a_playing
    };
    l[19] = inp.scratch_a;
    // SYNC A: the resync blink (performance) / deck A synced (DJ).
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
    // KEY: the key mode (performance) / the 707 focus in DJ mode (the strip).
    l[25] = if inp.live { inp.key_synth } else { f == Tr707 };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_cycles_without_wrap_and_jumps() {
        let mut f = BcdFocus::default();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        f.prev();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        for _ in 0..10 {
            f.next();
        }
        assert_eq!(f.instrument, BcdInstrument::Tr707);
        f.home();
        assert_eq!(f.instrument, BcdInstrument::Tb303_1);
        f.jump_to(BcdInstrument::Tr909);
        assert_eq!(f.instrument, BcdInstrument::Tr909);
        f.prev();
        assert_eq!(f.instrument, BcdInstrument::Tr808);
        f.jump_to(BcdInstrument::Tr707);
        assert_eq!(f.instrument, BcdInstrument::Tr707);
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
        f.jump_to(BcdInstrument::Tr707);
        assert_eq!(f.jog_voice(99), 10);
        assert_eq!(BcdFocus::jog_pattern(5, 1), 6);
        assert_eq!(BcdFocus::jog_pattern(31, 1), 31);
        assert_eq!(BcdFocus::jog_pattern(0, -1), 0);
    }

    #[test]
    fn fx_bank_303_is_cutoff_reso_envmod_decay() {
        let bank = fx_bank(BcdInstrument::Tb303_1, 0);
        assert_eq!(
            bank,
            [
                Some(FxParam::Param(Device::Tb303_1, 3)),
                Some(FxParam::Param(Device::Tb303_1, 4)),
                Some(FxParam::Param(Device::Tb303_1, 5)),
                Some(FxParam::Param(Device::Tb303_1, 6)),
            ]
        );
    }

    #[test]
    fn fx_bank_909_has_no_ac_lane() {
        // voice 0 is BD (the 909's 11 lanes are BD..RC)
        let bank = fx_bank(BcdInstrument::Tr909, 0);
        assert_eq!(bank[0], Some(FxParam::Param(Device::Tr909, 3)));
        // voice 10 is RC
        let bank = fx_bank(BcdInstrument::Tr909, 10);
        assert_eq!(bank[0], Some(FxParam::Param(Device::Tr909, 27)));
    }

    #[test]
    fn fx_bank_707_slots_are_lane_knobs() {
        let bank = fx_bank(BcdInstrument::Tr707, 0);
        assert_eq!(bank[0], Some(FxParam::Knob("ondamoler.bd_level")));
        assert_eq!(bank[3], None);
    }

    #[test]
    fn leds_light_play_and_focus() {
        let inp = LedInputs {
            playing: true,
            focus: BcdInstrument::Tr808,
            ..Default::default()
        };
        let l = compute_leds(&inp);
        assert!(l[18]); // PLAY A: playing
        assert!(!l[17]); // CUE A: the transport stopped
        assert!(l[4]); // FX ▲: 808 focus
        assert!(!l[5]);
        assert!(!l[6]);
    }

    #[test]
    fn leds_flush_sends_only_what_changed() {
        let mut leds = BcdLeds::default();
        let now = Instant::now();
        let mut inp = LedInputs::default();
        let first = leds.flush(&compute_leds(&inp), now, true);
        assert_eq!(first.len(), 25);
        let second = leds.flush(&compute_leds(&inp), now, false);
        assert!(second.is_empty());
        inp.playing = true;
        let third = leds.flush(&compute_leds(&inp), now + Duration::from_millis(31), false);
        // PLAY A lights, CUE A goes dark
        assert_eq!(third, vec![(17, 0), (18, 127)]);
    }
}
