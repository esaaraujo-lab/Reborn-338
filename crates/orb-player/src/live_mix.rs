//! The Live PA mix: two instances mixed
//! into one stereo master.
//!
//! Pure and audio-thread safe: [`LiveMix::mix_stereo`] takes the two instances'
//! interleaved stereo buffers and writes the mixed master. The native
//! callback ([`crate::output::Output`]) renders both engines into the same
//! block and mixes here; the web player does the same mix in its gain graph
//! (two `AudioWorkletNode`s + `GainNode`s), so this module is the native side
//! only. Nothing here touches the engine — the rack's sound is unchanged
//! with no second instance.

use std::f32::consts::FRAC_PI_2;

/// Which side of the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SideId {
    A,
    B,
}

impl SideId {
    /// The other side.
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}

/// A Live control a MIDI message can drive: a button (a note, or a CC at/above
/// 64) or a knob (a CC value 0..127). The MIDI Learn target
/// ([`crate::midi::LearnedTarget::Dj`]) and the BCD default maps
/// (`orb_ui::dj`) both name controls with this enum, so one name covers the
/// generic Learn and the controller presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LiveControl {
    /// Play / pause the instance (a button: acts on the press).
    Play(SideId),
    /// Toggle the instance's cue (a button: acts on the press).
    Cue(SideId),
    /// Sync the instance to the other one (a button: acts on the press).
    Sync(SideId),
    /// The instance's pitch fader, ±8% (a knob: 0..127).
    Pitch(SideId),
    /// The instance's volume before the crossfader (a knob: 0..127).
    Gain(SideId),
    /// The instance's jog wheel (a relative CC: 63 is −1, 65 is +1).
    Jog(SideId),
    /// Nudge the instance back a step (a button: acts on the press).
    NudgeBack(SideId),
    /// Nudge the instance forward a step (a button: acts on the press).
    NudgeFwd(SideId),
    /// Load the previous song of the collection into the instance (a button).
    LoadPrev(SideId),
    /// Load the next song of the collection into the instance (a button).
    LoadNext(SideId),
    /// The crossfader (a knob: 0..127, 0 is all instance A, 127 all instance B).
    Xfade,
    /// The master volume (a knob: 0..127).
    Master,
    /// The playlist's next track into the focused instance (a button).
    PlaylistNext,
    /// The playlist's previous track into the focused instance (a button).
    PlaylistPrev,
    /// The instance's EQ low band (a knob: 0..127, 64 is flat).
    EqLow(SideId),
    /// The instance's EQ mid band (a knob: 0..127, 64 is flat).
    EqMid(SideId),
    /// The instance's EQ high band (a knob: 0..127, 64 is flat).
    EqHigh(SideId),
}

impl LiveControl {
    /// The stable name the settings file persists (`[midi.learn]` stores
    /// `"{cc}:dj:{name}:knob|button"`). Renaming breaks old files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Play(SideId::A) => "play_a",
            Self::Play(SideId::B) => "play_b",
            Self::Cue(SideId::A) => "cue_a",
            Self::Cue(SideId::B) => "cue_b",
            Self::Sync(SideId::A) => "sync_a",
            Self::Sync(SideId::B) => "sync_b",
            Self::Pitch(SideId::A) => "pitch_a",
            Self::Pitch(SideId::B) => "pitch_b",
            Self::Gain(SideId::A) => "gain_a",
            Self::Gain(SideId::B) => "gain_b",
            Self::Jog(SideId::A) => "jog_a",
            Self::Jog(SideId::B) => "jog_b",
            Self::NudgeBack(SideId::A) => "nudge_back_a",
            Self::NudgeBack(SideId::B) => "nudge_back_b",
            Self::NudgeFwd(SideId::A) => "nudge_fwd_a",
            Self::NudgeFwd(SideId::B) => "nudge_fwd_b",
            Self::LoadPrev(SideId::A) => "load_prev_a",
            Self::LoadPrev(SideId::B) => "load_prev_b",
            Self::LoadNext(SideId::A) => "load_next_a",
            Self::LoadNext(SideId::B) => "load_next_b",
            Self::Xfade => "xfade",
            Self::Master => "master",
            Self::PlaylistNext => "playlist_next",
            Self::PlaylistPrev => "playlist_prev",
            Self::EqLow(SideId::A) => "eq_low_a",
            Self::EqLow(SideId::B) => "eq_low_b",
            Self::EqMid(SideId::A) => "eq_mid_a",
            Self::EqMid(SideId::B) => "eq_mid_b",
            Self::EqHigh(SideId::A) => "eq_high_a",
            Self::EqHigh(SideId::B) => "eq_high_b",
        }
    }

    /// The control a settings name names, if it is one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "play_a" => Self::Play(SideId::A),
            "play_b" => Self::Play(SideId::B),
            "cue_a" => Self::Cue(SideId::A),
            "cue_b" => Self::Cue(SideId::B),
            "sync_a" => Self::Sync(SideId::A),
            "sync_b" => Self::Sync(SideId::B),
            "pitch_a" => Self::Pitch(SideId::A),
            "pitch_b" => Self::Pitch(SideId::B),
            "gain_a" => Self::Gain(SideId::A),
            "gain_b" => Self::Gain(SideId::B),
            "jog_a" => Self::Jog(SideId::A),
            "jog_b" => Self::Jog(SideId::B),
            "nudge_back_a" => Self::NudgeBack(SideId::A),
            "nudge_back_b" => Self::NudgeBack(SideId::B),
            "nudge_fwd_a" => Self::NudgeFwd(SideId::A),
            "nudge_fwd_b" => Self::NudgeFwd(SideId::B),
            "load_prev_a" => Self::LoadPrev(SideId::A),
            "load_prev_b" => Self::LoadPrev(SideId::B),
            "load_next_a" => Self::LoadNext(SideId::A),
            "load_next_b" => Self::LoadNext(SideId::B),
            "xfade" => Self::Xfade,
            "master" => Self::Master,
            "playlist_next" => Self::PlaylistNext,
            "playlist_prev" => Self::PlaylistPrev,
            "eq_low_a" => Self::EqLow(SideId::A),
            "eq_low_b" => Self::EqLow(SideId::B),
            "eq_mid_a" => Self::EqMid(SideId::A),
            "eq_mid_b" => Self::EqMid(SideId::B),
            "eq_high_a" => Self::EqHigh(SideId::A),
            "eq_high_b" => Self::EqHigh(SideId::B),
            _ => return None,
        })
    }
}

/// The crossfader's equal-power gains at position `x` (0..1, clamped): instance
/// A `cos(x·π/2)`, instance B `sin(x·π/2)`. At the middle both are 1/√2, so the
/// two instances together sound as loud as one alone at an end — a linear
/// crossfader would add +3 dB in the middle (spec §1.2).
pub fn xfade_gains(x: f32) -> (f32, f32) {
    let x = x.clamp(0.0, 1.0) * FRAC_PI_2;
    (x.cos(), x.sin())
}

/// The Live mix: the crossfader position, the per-instance gains, the master, and
/// the split cue (§4 of the spec). Lives in the native [`crate::output::Output`]
/// next to the second instance; the UI's DJ state owns the values the faders show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveMix {
    /// The crossfader 0..1: 0 is all instance A, 1 all instance B. Center by
    /// default is 0 (all A): a set starts on instance A.
    pub xfade: f32,
    /// Deck A's gain before the crossfader.
    pub gain_a: f32,
    /// Deck B's gain before the crossfader.
    pub gain_b: f32,
    /// The master volume.
    pub master: f32,
    /// Split cue: the master (mono) on the left channel, the cued instance
    /// (mono) on the right — the one-stereo-output cue trick (§4).
    pub split_cue: bool,
    /// The side the cue listens to, when split cue is on.
    pub cue_side: Option<SideId>,
    /// Deck A's 3-band EQ, low/mid/high as linear gains (1.0 is flat).
    /// Applied by the native callback only; the web graph ignores it.
    pub eq_a: [f32; 3],
    /// Deck B's 3-band EQ, low/mid/high as linear gains (1.0 is flat).
    pub eq_b: [f32; 3],
    /// The one Master Rack on the sum (Elton, 15/12/2026 22:02): 0 =
    /// off (bit-exact sum), 1..=7 = the factory rack preset index+1
    /// (`orb_engine::master_rack::factory_presets`, rack + master
    /// bus). Applied by the native callback after the mix; the web
    /// gain graph ignores it, like the per-instance EQ.
    pub rack_preset: u8,
}

impl Default for LiveMix {
    fn default() -> Self {
        Self {
            xfade: 0.0,
            gain_a: 1.0,
            gain_b: 1.0,
            master: 1.0,
            split_cue: false,
            cue_side: None,
            eq_a: [1.0; 3],
            eq_b: [1.0; 3],
            rack_preset: 0,
        }
    }
}

impl LiveMix {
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
            let cue_is_a = matches!(self.cue_side, Some(SideId::A));
            let cue_is_b = matches!(self.cue_side, Some(SideId::B));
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

    /// Mix the instances' interleaved stereo buffers `a` and `b` (same length)
    /// into `out` (same length). With split cue on and a cued instance, the
    /// left channel carries the master mix in mono and the right channel
    /// the cued instance in mono; otherwise both channels carry the stereo
    /// master mix.
    pub fn mix_stereo(&self, a: &[f32], b: &[f32], out: &mut [f32]) {
        debug_assert_eq!(a.len(), b.len());
        debug_assert_eq!(a.len(), out.len());
        let n = a.len().min(b.len()).min(out.len());
        let (xa, xb) = xfade_gains(self.xfade);
        let (ga, gb) = (self.gain_a * xa, self.gain_b * xb);
        let m = self.master;
        if self.split_cue {
            let cue = match self.cue_side {
                Some(SideId::A) => a,
                Some(SideId::B) => b,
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

/// The Live mix shared with the audio callback without a lock (P3): the UI
/// thread writes it, the callback reads it once per block. Floats travel
/// as `AtomicU32` bits; the generation counts the writes, so the callback
/// only applies a mix the UI actually set — a direct `Output::set_live_mix`
/// still stands, and a slot the UI never wrote reads as the default mix.
pub struct SharedLiveMix {
    xfade: std::sync::atomic::AtomicU32,
    gain_a: std::sync::atomic::AtomicU32,
    gain_b: std::sync::atomic::AtomicU32,
    master: std::sync::atomic::AtomicU32,
    split_cue: std::sync::atomic::AtomicBool,
    cue_side: std::sync::atomic::AtomicU8,
    eq_a: [std::sync::atomic::AtomicU32; 3],
    eq_b: [std::sync::atomic::AtomicU32; 3],
    rack_preset: std::sync::atomic::AtomicU8,
    generation: std::sync::atomic::AtomicU64,
}

impl Default for SharedLiveMix {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedLiveMix {
    pub fn new() -> Self {
        let mix = LiveMix::default();
        Self {
            xfade: std::sync::atomic::AtomicU32::new(mix.xfade.to_bits()),
            gain_a: std::sync::atomic::AtomicU32::new(mix.gain_a.to_bits()),
            gain_b: std::sync::atomic::AtomicU32::new(mix.gain_b.to_bits()),
            master: std::sync::atomic::AtomicU32::new(mix.master.to_bits()),
            split_cue: std::sync::atomic::AtomicBool::new(mix.split_cue),
            cue_side: std::sync::atomic::AtomicU8::new(match mix.cue_side {
                None => 0,
                Some(SideId::A) => 1,
                Some(SideId::B) => 2,
            }),
            eq_a: mix
                .eq_a
                .map(|g| std::sync::atomic::AtomicU32::new(g.to_bits())),
            eq_b: mix
                .eq_b
                .map(|g| std::sync::atomic::AtomicU32::new(g.to_bits())),
            rack_preset: std::sync::atomic::AtomicU8::new(mix.rack_preset),
            generation: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// The UI's write: the mix the callback reads next, one generation on.
    pub fn store(&self, mix: &LiveMix) {
        use std::sync::atomic::Ordering::Release;
        self.xfade.store(mix.xfade.to_bits(), Release);
        self.gain_a.store(mix.gain_a.to_bits(), Release);
        self.gain_b.store(mix.gain_b.to_bits(), Release);
        self.master.store(mix.master.to_bits(), Release);
        self.split_cue.store(mix.split_cue, Release);
        self.cue_side.store(
            match mix.cue_side {
                None => 0,
                Some(SideId::A) => 1,
                Some(SideId::B) => 2,
            },
            Release,
        );
        for (slot, g) in self.eq_a.iter().zip(mix.eq_a) {
            slot.store(g.to_bits(), Release);
        }
        for (slot, g) in self.eq_b.iter().zip(mix.eq_b) {
            slot.store(g.to_bits(), Release);
        }
        self.rack_preset.store(mix.rack_preset, Release);
        self.generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }

    /// The callback's read: the mix and its generation, when the UI wrote
    /// since `seen` (else `None` — nothing to apply).
    pub fn read_if_new(&self, seen: u64) -> Option<(LiveMix, u64)> {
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
        let mix = LiveMix {
            xfade: f32::from_bits(self.xfade.load(Acquire)),
            gain_a: f32::from_bits(self.gain_a.load(Acquire)),
            gain_b: f32::from_bits(self.gain_b.load(Acquire)),
            master: f32::from_bits(self.master.load(Acquire)),
            split_cue: self.split_cue.load(Acquire),
            cue_side: match self.cue_side.load(Acquire) {
                1 => Some(SideId::A),
                2 => Some(SideId::B),
                _ => None,
            },
            eq_a,
            eq_b,
            rack_preset: self.rack_preset.load(Acquire),
        };
        Some((mix, generation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix(mix: &LiveMix, a: &[f32], b: &[f32]) -> Vec<f32> {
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
            &LiveMix {
                xfade: 0.0,
                ..LiveMix::default()
            },
            &a,
            &b,
        );
        for i in 0..4 {
            assert!((got[i] - a[i]).abs() < 1e-6);
        }
        let got = mix(
            &LiveMix {
                xfade: 1.0,
                ..LiveMix::default()
            },
            &a,
            &b,
        );
        for i in 0..4 {
            assert!((got[i] - b[i]).abs() < 1e-6);
        }
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        let got = mix(
            &LiveMix {
                xfade: 0.5,
                ..LiveMix::default()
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
        let m = LiveMix {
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
        let m = LiveMix {
            xfade: 0.0,
            split_cue: true,
            cue_side: Some(SideId::B),
            ..Default::default()
        };
        // Left: the master mix (instance A only) in mono; right: instance B in mono.
        assert_eq!(mix(&m, &a, &b), vec![0.5, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn split_cue_without_a_cued_deck_is_a_plain_mix() {
        let a = [1.0, 0.0];
        let b = [0.0, 2.0];
        let m = LiveMix {
            xfade: 0.0,
            split_cue: true,
            cue_side: None,
            ..Default::default()
        };
        assert_eq!(mix(&m, &a, &b), vec![1.0, 0.0]);
    }

    #[test]
    fn control_names_round_trip() {
        for c in [
            LiveControl::Play(SideId::A),
            LiveControl::Cue(SideId::B),
            LiveControl::Sync(SideId::A),
            LiveControl::Pitch(SideId::B),
            LiveControl::Gain(SideId::A),
            LiveControl::Jog(SideId::B),
            LiveControl::NudgeBack(SideId::A),
            LiveControl::NudgeFwd(SideId::B),
            LiveControl::LoadPrev(SideId::A),
            LiveControl::LoadNext(SideId::B),
            LiveControl::Xfade,
            LiveControl::Master,
        ] {
            assert_eq!(LiveControl::from_name(c.name()), Some(c));
        }
        assert_eq!(LiveControl::from_name("eq_a"), None);
    }

    #[test]
    fn deck_gains_are_the_per_sample_gains() {
        // Center: equal power, both decks at 1/sqrt(2) of master.
        let m = LiveMix {
            xfade: 0.5,
            ..Default::default()
        };
        let (ga, gb) = m.deck_gains();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert!((ga - half).abs() < 1e-6);
        assert!((gb - half).abs() < 1e-6);
        // All A: instance A at gain_a * master, instance B silent.
        let m = LiveMix {
            xfade: 0.0,
            gain_a: 0.5,
            master: 0.8,
            ..Default::default()
        };
        assert_eq!(m.deck_gains(), (0.4, 0.0));
    }

    #[test]
    fn shared_mix_only_reads_after_a_write() {
        let shared = SharedLiveMix::new();
        assert_eq!(shared.read_if_new(0), None);
        let mix = LiveMix {
            xfade: 0.25,
            gain_b: 0.5,
            split_cue: true,
            cue_side: Some(SideId::B),
            ..Default::default()
        };
        shared.store(&mix);
        let (read, generation) = shared.read_if_new(0).expect("a write happened");
        assert_eq!(read, mix);
        assert_eq!(shared.read_if_new(generation), None);
        // A second write reads again, with the new values.
        shared.store(&LiveMix::default());
        let (read, _) = shared.read_if_new(generation).expect("a second write");
        assert_eq!(read, LiveMix::default());
    }
}
