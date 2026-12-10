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
    /// The playlist's next track into the focused instance (a button).
    PlaylistNext,
    /// The playlist's previous track into the focused instance (a button).
    PlaylistPrev,
    /// The deck's EQ low band (a knob: 0..127, 64 is flat).
    EqLow(DeckId),
    /// The deck's EQ mid band (a knob: 0..127, 64 is flat).
    EqMid(DeckId),
    /// The deck's EQ high band (a knob: 0..127, 64 is flat).
    EqHigh(DeckId),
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
            Self::PlaylistNext => "playlist_next",
            Self::PlaylistPrev => "playlist_prev",
            Self::EqLow(DeckId::A) => "eq_low_a",
            Self::EqLow(DeckId::B) => "eq_low_b",
            Self::EqMid(DeckId::A) => "eq_mid_a",
            Self::EqMid(DeckId::B) => "eq_mid_b",
            Self::EqHigh(DeckId::A) => "eq_high_a",
            Self::EqHigh(DeckId::B) => "eq_high_b",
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
            "playlist_next" => Self::PlaylistNext,
            "playlist_prev" => Self::PlaylistPrev,
            "eq_low_a" => Self::EqLow(DeckId::A),
            "eq_low_b" => Self::EqLow(DeckId::B),
            "eq_mid_a" => Self::EqMid(DeckId::A),
            "eq_mid_b" => Self::EqMid(DeckId::B),
            "eq_high_a" => Self::EqHigh(DeckId::A),
            "eq_high_b" => Self::EqHigh(DeckId::B),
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
    /// Deck A's 3-band EQ, low/mid/high as linear gains (1.0 is flat).
    /// Applied by the native callback only; the web graph ignores it.
    pub eq_a: [f32; 3],
    /// Deck B's 3-band EQ, low/mid/high as linear gains (1.0 is flat).
    pub eq_b: [f32; 3],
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
            eq_a: [1.0; 3],
            eq_b: [1.0; 3],
        }
    }
}

impl DjMix {
    /// The scalar gain each deck's stereo gets (deck gain × equal-power
    /// crossfader gain × master): the number `mix_in_place` applies per
    /// sample, and the web graph applies per `GainNode` (P3).
    pub fn deck_gains(&self) -> (f32, f32) {
        let (xa, xb) = xfade_gains(self.xfade);
        (
            self.gain_a * xa * self.master,
            self.gain_b * xb * self.master,
        )
    }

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

/// The DJ mix shared with the audio callback without a lock (P3): the UI
/// thread writes it, the callback reads it once per block. Floats travel
/// as `AtomicU32` bits; the generation counts the writes, so the callback
/// only applies a mix the UI actually set — a direct `Output::set_dj_mix`
/// still stands, and a slot the UI never wrote reads as the default mix.
pub struct SharedDjMix {
    xfade: std::sync::atomic::AtomicU32,
    gain_a: std::sync::atomic::AtomicU32,
    gain_b: std::sync::atomic::AtomicU32,
    master: std::sync::atomic::AtomicU32,
    split_cue: std::sync::atomic::AtomicBool,
    cue_deck: std::sync::atomic::AtomicU8,
    eq_a: [std::sync::atomic::AtomicU32; 3],
    eq_b: [std::sync::atomic::AtomicU32; 3],
    generation: std::sync::atomic::AtomicU64,
}

impl Default for SharedDjMix {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedDjMix {
    pub fn new() -> Self {
        let mix = DjMix::default();
        Self {
            xfade: std::sync::atomic::AtomicU32::new(mix.xfade.to_bits()),
            gain_a: std::sync::atomic::AtomicU32::new(mix.gain_a.to_bits()),
            gain_b: std::sync::atomic::AtomicU32::new(mix.gain_b.to_bits()),
            master: std::sync::atomic::AtomicU32::new(mix.master.to_bits()),
            split_cue: std::sync::atomic::AtomicBool::new(mix.split_cue),
            cue_deck: std::sync::atomic::AtomicU8::new(match mix.cue_deck {
                None => 0,
                Some(DeckId::A) => 1,
                Some(DeckId::B) => 2,
            }),
            eq_a: mix
                .eq_a
                .map(|g| std::sync::atomic::AtomicU32::new(g.to_bits())),
            eq_b: mix
                .eq_b
                .map(|g| std::sync::atomic::AtomicU32::new(g.to_bits())),
            generation: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// The UI's write: the mix the callback reads next, one generation on.
    pub fn store(&self, mix: &DjMix) {
        use std::sync::atomic::Ordering::Release;
        self.xfade.store(mix.xfade.to_bits(), Release);
        self.gain_a.store(mix.gain_a.to_bits(), Release);
        self.gain_b.store(mix.gain_b.to_bits(), Release);
        self.master.store(mix.master.to_bits(), Release);
        self.split_cue.store(mix.split_cue, Release);
        self.cue_deck.store(
            match mix.cue_deck {
                None => 0,
                Some(DeckId::A) => 1,
                Some(DeckId::B) => 2,
            },
            Release,
        );
        for (slot, g) in self.eq_a.iter().zip(mix.eq_a) {
            slot.store(g.to_bits(), Release);
        }
        for (slot, g) in self.eq_b.iter().zip(mix.eq_b) {
            slot.store(g.to_bits(), Release);
        }
        self.generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }

    /// The callback's read: the mix and its generation, when the UI wrote
    /// since `seen` (else `None` — nothing to apply).
    pub fn read_if_new(&self, seen: u64) -> Option<(DjMix, u64)> {
        use std::sync::atomic::Ordering::Acquire;
        let generation = self.generation.load(Acquire);
        if generation == seen {
            return None;
        }
        let mut eq_a = [1.0; 3];
        let mut eq_b = [1.0; 3];
        for (i, s) in self.eq_a.iter().enumerate() {
            eq_a[i] = f32::from_bits(s.load(Acquire));
        }
        for (i, s) in self.eq_b.iter().enumerate() {
            eq_b[i] = f32::from_bits(s.load(Acquire));
        }
        let mix = DjMix {
            xfade: f32::from_bits(self.xfade.load(Acquire)),
            gain_a: f32::from_bits(self.gain_a.load(Acquire)),
            gain_b: f32::from_bits(self.gain_b.load(Acquire)),
            master: f32::from_bits(self.master.load(Acquire)),
            split_cue: self.split_cue.load(Acquire),
            cue_deck: match self.cue_deck.load(Acquire) {
                1 => Some(DeckId::A),
                2 => Some(DeckId::B),
                _ => None,
            },
            eq_a,
            eq_b,
        };
        Some((mix, generation))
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
        // the ends, like `xfade_ends_are_one_deck_only`: the equal-power
        // gains are cos/sin, so at xfade 1.0 the silent deck's gain is
        // -4.4e-8, not exactly 0 — compare with a tolerance, not exactly.
        let got = mix(
            &DjMix {
                xfade: 0.0,
                ..DjMix::default()
            },
            &a,
            &b,
        );
        for i in 0..4 {
            assert!((got[i] - a[i]).abs() < 1e-6);
        }
        let got = mix(
            &DjMix {
                xfade: 1.0,
                ..DjMix::default()
            },
            &a,
            &b,
        );
        for i in 0..4 {
            assert!((got[i] - b[i]).abs() < 1e-6);
        }
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        let got = mix(
            &DjMix {
                xfade: 0.5,
                ..DjMix::default()
            },
            &a,
            &b,
        );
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
        ] {
            assert_eq!(DjControl::from_name(c.name()), Some(c));
        }
        assert_eq!(DjControl::from_name("eq_a"), None);
    }

    #[test]
    fn deck_gains_are_the_per_sample_gains() {
        // Center: equal power, both decks at 1/sqrt(2) of master.
        let m = DjMix {
            xfade: 0.5,
            ..Default::default()
        };
        let (ga, gb) = m.deck_gains();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert!((ga - half).abs() < 1e-6);
        assert!((gb - half).abs() < 1e-6);
        // All A: deck A at gain_a * master, deck B silent.
        let m = DjMix {
            xfade: 0.0,
            gain_a: 0.5,
            master: 0.8,
            ..Default::default()
        };
        assert_eq!(m.deck_gains(), (0.4, 0.0));
    }

    #[test]
    fn shared_mix_only_reads_after_a_write() {
        let shared = SharedDjMix::new();
        assert_eq!(shared.read_if_new(0), None);
        let mix = DjMix {
            xfade: 0.25,
            gain_b: 0.5,
            split_cue: true,
            cue_deck: Some(DeckId::B),
            ..Default::default()
        };
        shared.store(&mix);
        let (read, generation) = shared.read_if_new(0).expect("a write happened");
        assert_eq!(read, mix);
        assert_eq!(shared.read_if_new(generation), None);
        // A second write reads again, with the new values.
        shared.store(&DjMix::default());
        let (read, _) = shared.read_if_new(generation).expect("a second write");
        assert_eq!(read, DjMix::default());
    }
}
