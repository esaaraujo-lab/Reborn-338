//! The DJ LIVE mix (spec `memory/dj-live-plano.md` §1.2, §4): two decks mixed
//! into one stereo master.
//!
//! Pure and audio-thread safe: [`DjMix::mix_stereo`] takes the two decks'
//! interleaved stereo buffers and writes the mixed master. The native
//! callback ([`crate::output::Output`]) renders both engines into the same
//! block and mixes here; the web player does the same mix in its gain graph
//! (two `AudioWorkletNode`s + `GainNode`s), so this module is the native side
//! only. Nothing here touches the engine — the rack's sound is unchanged
//! with no second deck.

use std::f32::consts::FRAC_PI_2;

/// Which deck of the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckId {
    A,
    B,
}

impl DeckId {
    /// The other deck.
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}

/// A DJ control a MIDI message can drive: a button (a note, or a CC at/above
/// 64) or a knob (a CC value 0..127). The MIDI Learn target
/// ([`crate::midi::LearnedTarget::Dj`]) and the BCD default maps
/// (`orb_ui::dj`) both name controls with this enum, so one name covers the
/// generic Learn and the controller presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DjControl {
    /// Play / pause the deck (a button: acts on the press).
    Play(DeckId),
    /// Toggle the deck's cue (a button: acts on the press).
    Cue(DeckId),
    /// Sync the deck to the other one (a button: acts on the press).
    Sync(DeckId),
    /// The deck's pitch fader, ±8% (a knob: 0..127).
    Pitch(DeckId),
    /// The deck's volume before the crossfader (a knob: 0..127).
    Gain(DeckId),
    /// The deck's jog wheel (a relative CC: 63 is −1, 65 is +1).
    Jog(DeckId),
    /// Nudge the deck back a step (a button: acts on the press).
    NudgeBack(DeckId),
    /// Nudge the deck forward a step (a button: acts on the press).
    NudgeFwd(DeckId),
    /// Load the previous song of the collection into the deck (a button).
    LoadPrev(DeckId),
    /// Load the next song of the collection into the deck (a button).
    LoadNext(DeckId),
    /// The crossfader (a knob: 0..127, 0 is all deck A, 127 all deck B).
    Xfade,
    /// The master volume (a knob: 0..127).
    Master,
    /// The FX Data 1 knob (BCD CC 13): the focused instrument/voice's
    /// first parameter (live mode) or the selected deck's rack (DJ mode).
    FxData1,
    /// The FX Data 2 knob (BCD CC 14).
    FxData2,
    /// The FX Data 3 knob (BCD CC 15).
    FxData3,
    /// The FX Data 4 knob (BCD CC 16).
    FxData4,
    /// The deck's LOW rotary (BCD CC 3/7): the 303's tune in live mode,
    /// the deck's EQ low in DJ mode (P4 — the EQ DSP does not exist yet).
    RotLow(DeckId),
    /// The deck's MID rotary (BCD CC 4/8): the 303's accent in live mode.
    RotMid(DeckId),
    /// The deck's HIGH rotary (BCD CC 5/9): the 303's waveform in live
    /// mode (below 64 saw, 64 and up square).
    RotHigh(DeckId),
    /// The deck's GAIN rotary (BCD CC 6/10): the 303's MIX level in live
    /// mode (the same as the deck's volume fader; the last move wins).
    RotGain(DeckId),
    /// The phones mix (BCD CC 17): the cue mix in DJ mode (P4), no
    /// function in live mode v1.
    PhonesMix,
    /// The focus moves to the previous instrument (BCD note 32, FX ▼).
    FocusPrev,
    /// The focus moves to the next instrument (BCD note 33, FX ▲).
    FocusNext,
    /// The focus jumps to 303-1 (BCD note 34, ACTION) — and taps the
    /// tempo in live mode.
    FocusHome,
    /// The focus jumps to 303-1 (BCD note 35, CUE SELECT A, live mode).
    Focus303,
    /// The focus jumps to the sampler (BCD note 36, CUE SELECT B, live
    /// mode).
    FocusSampler,
    /// The keyboard mode (BCD note 28, KEY): Program Synth ↔ Select
    /// Patterns in live mode; the key lock in DJ mode (future).
    Key,
    /// Set the deck's cue point (BCD notes 4/10, SET CUE): PFL in DJ
    /// mode, the focus pattern's on/off in live mode.
    SetCue(DeckId),
    /// Reloop / exit (BCD notes 5/11, RELOOP): the retrigger in live
    /// mode, the deck's loop in DJ mode (future).
    Reloop(DeckId),
    /// The deck's LOW kill (BCD notes 12/20): the MIX channel's mute in
    /// live mode, the deck's EQ kill in DJ mode (P4).
    KillLow(DeckId),
    /// The deck's MID kill (BCD notes 13/21).
    KillMid(DeckId),
    /// The deck's HIGH kill (BCD notes 14/22).
    KillHigh(DeckId),
    /// Set the deck's loop (BCD notes 15/23, SET LOOP): the focus
    /// pattern bank in live mode, the deck's loop in DJ mode (future).
    SetLoop(DeckId),
    /// Scratch the deck's jog (BCD notes 17/25, SCRATCH): hold to scratch.
    Scratch(DeckId),
    /// The FX on/off (BCD note 31, FX ON): the focus FX bypass in live
    /// mode (when the FX rack exists), the deck's FX in DJ mode (future).
    FxOn,
}

impl DjControl {
    /// The stable name the settings file persists (`[midi.learn]` stores
    /// `"{cc}:dj:{name}:knob|button"`). Renaming breaks old files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Play(DeckId::A) => "play_a",
            Self::Play(DeckId::B) => "play_b",
            Self::Cue(DeckId::A) => "cue_a",
            Self::Cue(DeckId::B) => "cue_b",
            Self::Sync(DeckId::A) => "sync_a",
            Self::Sync(DeckId::B) => "sync_b",
            Self::Pitch(DeckId::A) => "pitch_a",
            Self::Pitch(DeckId::B) => "pitch_b",
            Self::Gain(DeckId::A) => "gain_a",
            Self::Gain(DeckId::B) => "gain_b",
            Self::Jog(DeckId::A) => "jog_a",
            Self::Jog(DeckId::B) => "jog_b",
            Self::NudgeBack(DeckId::A) => "nudge_back_a",
            Self::NudgeBack(DeckId::B) => "nudge_back_b",
            Self::NudgeFwd(DeckId::A) => "nudge_fwd_a",
            Self::NudgeFwd(DeckId::B) => "nudge_fwd_b",
            Self::LoadPrev(DeckId::A) => "load_prev_a",
            Self::LoadPrev(DeckId::B) => "load_prev_b",
            Self::LoadNext(DeckId::A) => "load_next_a",
            Self::LoadNext(DeckId::B) => "load_next_b",
            Self::Xfade => "xfade",
            Self::Master => "master",
            Self::FxData1 => "fx_data_1",
            Self::FxData2 => "fx_data_2",
            Self::FxData3 => "fx_data_3",
            Self::FxData4 => "fx_data_4",
            Self::RotLow(DeckId::A) => "rot_low_a",
            Self::RotLow(DeckId::B) => "rot_low_b",
            Self::RotMid(DeckId::A) => "rot_mid_a",
            Self::RotMid(DeckId::B) => "rot_mid_b",
            Self::RotHigh(DeckId::A) => "rot_high_a",
            Self::RotHigh(DeckId::B) => "rot_high_b",
            Self::RotGain(DeckId::A) => "rot_gain_a",
            Self::RotGain(DeckId::B) => "rot_gain_b",
            Self::PhonesMix => "phones_mix",
            Self::FocusPrev => "focus_prev",
            Self::FocusNext => "focus_next",
            Self::FocusHome => "focus_home",
            Self::Focus303 => "focus_303",
            Self::FocusSampler => "focus_sampler",
            Self::Key => "key",
            Self::SetCue(DeckId::A) => "set_cue_a",
            Self::SetCue(DeckId::B) => "set_cue_b",
            Self::Reloop(DeckId::A) => "reloop_a",
            Self::Reloop(DeckId::B) => "reloop_b",
            Self::KillLow(DeckId::A) => "kill_low_a",
            Self::KillLow(DeckId::B) => "kill_low_b",
            Self::KillMid(DeckId::A) => "kill_mid_a",
            Self::KillMid(DeckId::B) => "kill_mid_b",
            Self::KillHigh(DeckId::A) => "kill_high_a",
            Self::KillHigh(DeckId::B) => "kill_high_b",
            Self::SetLoop(DeckId::A) => "set_loop_a",
            Self::SetLoop(DeckId::B) => "set_loop_b",
            Self::Scratch(DeckId::A) => "scratch_a",
            Self::Scratch(DeckId::B) => "scratch_b",
            Self::FxOn => "fx_on",
        }
    }

    /// The control a settings name names, if it is one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "play_a" => Self::Play(DeckId::A),
            "play_b" => Self::Play(DeckId::B),
            "cue_a" => Self::Cue(DeckId::A),
            "cue_b" => Self::Cue(DeckId::B),
            "sync_a" => Self::Sync(DeckId::A),
            "sync_b" => Self::Sync(DeckId::B),
            "pitch_a" => Self::Pitch(DeckId::A),
            "pitch_b" => Self::Pitch(DeckId::B),
            "gain_a" => Self::Gain(DeckId::A),
            "gain_b" => Self::Gain(DeckId::B),
            "jog_a" => Self::Jog(DeckId::A),
            "jog_b" => Self::Jog(DeckId::B),
            "nudge_back_a" => Self::NudgeBack(DeckId::A),
            "nudge_back_b" => Self::NudgeBack(DeckId::B),
            "nudge_fwd_a" => Self::NudgeFwd(DeckId::A),
            "nudge_fwd_b" => Self::NudgeFwd(DeckId::B),
            "load_prev_a" => Self::LoadPrev(DeckId::A),
            "load_prev_b" => Self::LoadPrev(DeckId::B),
            "load_next_a" => Self::LoadNext(DeckId::A),
            "load_next_b" => Self::LoadNext(DeckId::B),
            "xfade" => Self::Xfade,
            "master" => Self::Master,
            "fx_data_1" => Self::FxData1,
            "fx_data_2" => Self::FxData2,
            "fx_data_3" => Self::FxData3,
            "fx_data_4" => Self::FxData4,
            "rot_low_a" => Self::RotLow(DeckId::A),
            "rot_low_b" => Self::RotLow(DeckId::B),
            "rot_mid_a" => Self::RotMid(DeckId::A),
            "rot_mid_b" => Self::RotMid(DeckId::B),
            "rot_high_a" => Self::RotHigh(DeckId::A),
            "rot_high_b" => Self::RotHigh(DeckId::B),
            "rot_gain_a" => Self::RotGain(DeckId::A),
            "rot_gain_b" => Self::RotGain(DeckId::B),
            "phones_mix" => Self::PhonesMix,
            "focus_prev" => Self::FocusPrev,
            "focus_next" => Self::FocusNext,
            "focus_home" => Self::FocusHome,
            "focus_303" => Self::Focus303,
            "focus_sampler" => Self::FocusSampler,
            "key" => Self::Key,
            "set_cue_a" => Self::SetCue(DeckId::A),
            "set_cue_b" => Self::SetCue(DeckId::B),
            "reloop_a" => Self::Reloop(DeckId::A),
            "reloop_b" => Self::Reloop(DeckId::B),
            "kill_low_a" => Self::KillLow(DeckId::A),
            "kill_low_b" => Self::KillLow(DeckId::B),
            "kill_mid_a" => Self::KillMid(DeckId::A),
            "kill_mid_b" => Self::KillMid(DeckId::B),
            "kill_high_a" => Self::KillHigh(DeckId::A),
            "kill_high_b" => Self::KillHigh(DeckId::B),
            "set_loop_a" => Self::SetLoop(DeckId::A),
            "set_loop_b" => Self::SetLoop(DeckId::B),
            "scratch_a" => Self::Scratch(DeckId::A),
            "scratch_b" => Self::Scratch(DeckId::B),
            "fx_on" => Self::FxOn,
            _ => return None,
        })
    }
}

/// The crossfader's equal-power gains at position `x` (0..1, clamped): deck
/// A `cos(x·π/2)`, deck B `sin(x·π/2)`. At the middle both are 1/√2, so the
/// two decks together sound as loud as one alone at an end — a linear
/// crossfader would add +3 dB in the middle (spec §1.2).
pub fn xfade_gains(x: f32) -> (f32, f32) {
    let x = x.clamp(0.0, 1.0) * FRAC_PI_2;
    (x.cos(), x.sin())
}

/// The DJ mix: the crossfader position, the per-deck gains, the master, and
/// the split cue (§4 of the spec). Lives in the native [`crate::output::Output`]
/// next to the second deck; the UI's DJ state owns the values the faders show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DjMix {
    /// The crossfader 0..1: 0 is all deck A, 1 all deck B. Center by
    /// default is 0 (all A): a set starts on deck A.
    pub xfade: f32,
    /// Deck A's gain before the crossfader.
    pub gain_a: f32,
    /// Deck B's gain before the crossfader.
    pub gain_b: f32,
    /// The master volume.
    pub master: f32,
    /// Split cue: the master (mono) on the left channel, the cued deck
    /// (mono) on the right — the one-stereo-output cue trick (§4).
    pub split_cue: bool,
    /// The deck the cue listens to, when split cue is on.
    pub cue_deck: Option<DeckId>,
}

impl Default for DjMix {
    fn default() -> Self {
        Self {
            xfade: 0.0,
            gain_a: 1.0,
            gain_b: 1.0,
            master: 1.0,
            split_cue: false,
            cue_deck: None,
        }
    }
}

impl DjMix {
    /// Mix deck `b` into deck `a`'s buffer, in place: each output sample
    /// reads only its own index of both decks, so writing over `a` is safe.
    /// The callback's path — no third buffer per block.
    pub fn mix_in_place(&self, a: &mut [f32], b: &[f32]) {
        debug_assert_eq!(a.len(), b.len());
        let n = a.len().min(b.len());
        let (xa, xb) = xfade_gains(self.xfade);
        let (ga, gb) = (self.gain_a * xa, self.gain_b * xb);
        let m = self.master;
        if self.split_cue {
            let cue_is_a = matches!(self.cue_deck, Some(DeckId::A));
            let cue_is_b = matches!(self.cue_deck, Some(DeckId::B));
            if cue_is_a || cue_is_b {
                for i in (0..n).step_by(2) {
                    let ml = (a[i] * ga + b[i] * gb) * m;
                    let mr = (a[i + 1] * ga + b[i + 1] * gb) * m;
                    let cue = if cue_is_a {
                        (a[i] + a[i + 1]) * 0.5
                    } else {
                        (b[i] + b[i + 1]) * 0.5
                    };
                    a[i] = (ml + mr) * 0.5;
                    a[i + 1] = cue;
                }
                return;
            }
        }
        for i in 0..n {
            a[i] = (a[i] * ga + b[i] * gb) * m;
        }
    }

    /// Mix the decks' interleaved stereo buffers `a` and `b` (same length)
    /// into `out` (same length). With split cue on and a cued deck, the
    /// left channel carries the master mix in mono and the right channel
    /// the cued deck in mono; otherwise both channels carry the stereo
    /// master mix.
    pub fn mix_stereo(&self, a: &[f32], b: &[f32], out: &mut [f32]) {
        debug_assert_eq!(a.len(), b.len());
        debug_assert_eq!(a.len(), out.len());
        let n = a.len().min(b.len()).min(out.len());
        let (xa, xb) = xfade_gains(self.xfade);
        let (ga, gb) = (self.gain_a * xa, self.gain_b * xb);
        let m = self.master;
        if self.split_cue {
            let cue = match self.cue_deck {
                Some(DeckId::A) => a,
                Some(DeckId::B) => b,
                None => {
                    // No deck cued: split cue is a plain mix.
                    self.mix_plain(a, b, out, n, ga, gb, m);
                    return;
                }
            };
            for i in (0..n).step_by(2) {
                let ml = (a[i] * ga + b[i] * gb) * m;
                let mr = (a[i + 1] * ga + b[i + 1] * gb) * m;
                out[i] = (ml + mr) * 0.5;
                out[i + 1] = (cue[i] + cue[i + 1]) * 0.5;
            }
            return;
        }
        self.mix_plain(a, b, out, n, ga, gb, m);
    }

    /// The plain stereo mix (no split cue): each deck's stereo, gained,
    /// summed, mastered.
    #[allow(clippy::too_many_arguments)]
    fn mix_plain(&self, a: &[f32], b: &[f32], out: &mut [f32], n: usize, ga: f32, gb: f32, m: f32) {
        for i in 0..n {
            out[i] = (a[i] * ga + b[i] * gb) * m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix(mix: &DjMix, a: &[f32], b: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0; a.len()];
        mix.mix_stereo(a, b, &mut out);
        out
    }

    #[test]
    fn xfade_ends_are_one_deck_only() {
        let (a0, b0) = xfade_gains(0.0);
        assert_eq!((a0, b0), (1.0, 0.0));
        let (a1, b1) = xfade_gains(1.0);
        assert!((a1 - 0.0).abs() < 1e-7);
        assert!((b1 - 1.0).abs() < 1e-7);
    }

    #[test]
    fn xfade_middle_is_equal_power() {
        let (a, b) = xfade_gains(0.5);
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        assert!((a - s2).abs() < 1e-6);
        assert!((b - s2).abs() < 1e-6);
        assert!((a * a + b * b - 1.0).abs() < 1e-6);
    }

    #[test]
    fn mix_at_the_ends_and_middle() {
        let a = [1.0, 0.5, -1.0, 0.25];
        let b = [0.25, -0.5, 0.5, 1.0];
        let mut m = DjMix::default();
        // The ends are exact only to float error: the equal-power gains are
        // cos/sin, and cos(pi/2) is -4.37e-8 in f32, not 0 — so the ends
        // use the same 1e-6 tolerance as the middle (base fix: the exact
        // assert_eq never passed on this commit).
        let close = |got: Vec<f32>, want: [f32; 4]| {
            for i in 0..4 {
                assert!((got[i] - want[i]).abs() < 1e-6);
            }
        };
        m.xfade = 0.0;
        close(mix(&m, &a, &b), [1.0, 0.5, -1.0, 0.25]);
        m.xfade = 1.0;
        close(mix(&m, &a, &b), [0.25, -0.5, 0.5, 1.0]);
        m.xfade = 0.5;
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        let got = mix(&m, &a, &b);
        for i in 0..4 {
            assert!((got[i] - (a[i] + b[i]) * s2).abs() < 1e-6);
        }
    }

    #[test]
    fn mix_gains_and_master_scale() {
        let a = [1.0, 1.0];
        let b = [1.0, 1.0];
        let m = DjMix {
            xfade: 0.0,
            gain_a: 0.5,
            gain_b: 0.0,
            master: 0.5,
            ..Default::default()
        };
        assert_eq!(mix(&m, &a, &b), vec![0.25, 0.25]);
    }

    #[test]
    fn split_cue_puts_master_left_and_cue_right() {
        let a = [1.0, 0.0, 0.0, 0.0];
        let b = [0.0, 0.0, 0.0, 2.0];
        let m = DjMix {
            xfade: 0.0,
            split_cue: true,
            cue_deck: Some(DeckId::B),
            ..Default::default()
        };
        // Left: the master mix (deck A only) in mono; right: deck B in mono.
        assert_eq!(mix(&m, &a, &b), vec![0.5, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn split_cue_without_a_cued_deck_is_a_plain_mix() {
        let a = [1.0, 0.0];
        let b = [0.0, 2.0];
        let m = DjMix {
            xfade: 0.0,
            split_cue: true,
            cue_deck: None,
            ..Default::default()
        };
        assert_eq!(mix(&m, &a, &b), vec![1.0, 0.0]);
    }

    #[test]
    fn control_names_round_trip() {
        for c in [
            DjControl::Play(DeckId::A),
            DjControl::Cue(DeckId::B),
            DjControl::Sync(DeckId::A),
            DjControl::Pitch(DeckId::B),
            DjControl::Gain(DeckId::A),
            DjControl::Jog(DeckId::B),
            DjControl::NudgeBack(DeckId::A),
            DjControl::NudgeFwd(DeckId::B),
            DjControl::LoadPrev(DeckId::A),
            DjControl::LoadNext(DeckId::B),
            DjControl::Xfade,
            DjControl::Master,
            DjControl::FxData1,
            DjControl::FxData2,
            DjControl::FxData3,
            DjControl::FxData4,
            DjControl::RotLow(DeckId::A),
            DjControl::RotMid(DeckId::B),
            DjControl::RotHigh(DeckId::A),
            DjControl::RotGain(DeckId::B),
            DjControl::PhonesMix,
            DjControl::FocusPrev,
            DjControl::FocusNext,
            DjControl::FocusHome,
            DjControl::Focus303,
            DjControl::FocusSampler,
            DjControl::Key,
            DjControl::SetCue(DeckId::A),
            DjControl::Reloop(DeckId::B),
            DjControl::KillLow(DeckId::A),
            DjControl::KillMid(DeckId::B),
            DjControl::KillHigh(DeckId::A),
            DjControl::SetLoop(DeckId::B),
            DjControl::Scratch(DeckId::A),
            DjControl::FxOn,
        ] {
            assert_eq!(DjControl::from_name(c.name()), Some(c));
        }
        assert_eq!(DjControl::from_name("eq_a"), None);
    }
}
