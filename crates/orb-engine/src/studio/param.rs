//! One Studio setting as a host parameter's integer (the plugin's P2
//! parameters, `docs/plugin.md` section 3): the sampler/707, its bus and
//! own inserts, each fixed machine's dedicated FX rack, the Master
//! Rack's bitcrusher and the convolution reverb. The integer is the
//! panel's byte where the panel has one (the sampler's 909-layout
//! parameter bytes, the pattern) and 0..127 over the setting's range
//! otherwise, so a host's automation reads like every other knob.
//!
//! [`StudioParam::set`] is a no-op when the settings already read as
//! the value ([`StudioParam::get`]): a fresh instance's defaults and a
//! song's own values are never rewritten by their rounded form, and a
//! dedicated rack is only created when a value actually leaves its
//! default — with nothing automated, no rack appears and old songs
//! render byte-identically.

use super::dedicated::{DedicatedFxSettings, DedicatedFxSpec, DedicatedOwner};
use super::{OwnCompSettings, OwnDelaySettings, OwnDistSettings, OwnPcfSettings, Settings};
use crate::bitcrush::CrushMode;

/// The sampler's own inserts as an FX owner (the fixed machines are
/// 0..=3, their channel order).
pub const FX_SAMPLER: u8 = 4;

/// One Studio setting a host parameter sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioParam {
    /// The sampler/707's playing pattern, 0..31.
    SamplerPattern,
    /// One byte of the sampler's parameter block (the 909's 33-byte
    /// layout; the panel's knobs are 25 of them).
    SamplerKnob(u8),
    /// The sampler bus: 0 on, 1 gain, 2 pan, 3 delay send, 4 reverb
    /// send, 5 distortion routing, 6 PCF routing, 7 compressor routing.
    SamplerBus(u8),
    /// One knob of an FX rack: `owner` 0..=3 a fixed machine's
    /// dedicated rack, [`FX_SAMPLER`] the sampler's own inserts;
    /// `knob` 0 PCF on, 1 frequency, 2 resonance, 3 amount, 4 decay,
    /// 5 delay on, 6 feedback, 7 pan, 8 steps, 9 triplets,
    /// 10 distortion on, 11 amount, 12 shape, 13 compressor on,
    /// 14 ratio, 15 threshold.
    Fx { owner: u8, knob: u8 },
    /// The Master Rack's bitcrusher: 0 on, 1 mode, 2 rate, 3 bits,
    /// 4 mix, 5 level.
    Bitcrush(u8),
    /// The convolution reverb: 0 on, 1 return, 2 predelay, 3 low cut,
    /// 4 high cut, 5 width.
    Reverb(u8),
}

/// A 0..1 setting as 0..127.
fn unit_get(v: f64) -> i32 {
    (v.clamp(0.0, 1.0) * 127.0).round() as i32
}

/// 0..127 as a 0..1 setting.
fn unit_set(v: i32) -> f64 {
    f64::from(v.clamp(0, 127)) / 127.0
}

/// A -1..1 pan as 0..127, centered exactly at 64.
fn pan_get(v: f64) -> i32 {
    (v.clamp(-1.0, 1.0) * 64.0).round() as i32 + 64
}

/// 0..127 as a -1..1 pan.
fn pan_set(v: i32) -> f64 {
    (f64::from(v.clamp(0, 127)) - 64.0) / 64.0
}

/// A 0..2 gain as 0..127.
fn gain_get(v: f64) -> i32 {
    (v.clamp(0.0, 2.0) / 2.0 * 127.0).round() as i32
}

/// 0..127 as a 0..2 gain.
fn gain_set(v: i32) -> f64 {
    f64::from(v.clamp(0, 127)) / 127.0 * 2.0
}

/// A frequency in `lo..=hi` as 0..127, logarithmic.
fn freq_get(v: f64, lo: f64, hi: f64) -> i32 {
    let t = (v.clamp(lo, hi) / lo).ln() / (hi / lo).ln();
    (t * 127.0).round() as i32
}

/// 0..127 as a frequency in `lo..=hi`, logarithmic.
fn freq_set(v: i32, lo: f64, hi: f64) -> f64 {
    lo * (hi / lo).powf(f64::from(v.clamp(0, 127)) / 127.0)
}

/// One FX knob of the four plates.
fn fx_get(
    pcf: &OwnPcfSettings,
    delay: &OwnDelaySettings,
    dist: &OwnDistSettings,
    comp: &OwnCompSettings,
    knob: u8,
) -> i32 {
    match knob {
        0 => i32::from(pcf.enabled),
        1 => unit_get(pcf.freq),
        2 => unit_get(pcf.q),
        3 => unit_get(pcf.amt),
        4 => unit_get(pcf.dec),
        5 => i32::from(delay.enabled),
        6 => unit_get(delay.feedback),
        7 => pan_get(delay.pan),
        8 => i32::from(delay.steps.min(16)),
        9 => i32::from(delay.triplet),
        10 => i32::from(dist.enabled),
        11 => unit_get(dist.amount),
        12 => unit_get(dist.shape),
        13 => i32::from(comp.enabled),
        14 => unit_get(comp.ratio),
        _ => unit_get(comp.threshold),
    }
}

/// Sets one FX knob of the four plates.
fn fx_set(
    pcf: &mut OwnPcfSettings,
    delay: &mut OwnDelaySettings,
    dist: &mut OwnDistSettings,
    comp: &mut OwnCompSettings,
    knob: u8,
    v: i32,
) {
    match knob {
        0 => pcf.enabled = v != 0,
        1 => pcf.freq = unit_set(v),
        2 => pcf.q = unit_set(v),
        3 => pcf.amt = unit_set(v),
        4 => pcf.dec = unit_set(v),
        5 => delay.enabled = v != 0,
        6 => delay.feedback = unit_set(v),
        7 => delay.pan = pan_set(v),
        8 => delay.steps = v.clamp(0, 16) as u8,
        9 => delay.triplet = v != 0,
        10 => dist.enabled = v != 0,
        11 => dist.amount = unit_set(v),
        12 => dist.shape = unit_set(v),
        13 => comp.enabled = v != 0,
        14 => comp.ratio = unit_set(v),
        _ => comp.threshold = unit_set(v),
    }
}

impl StudioParam {
    /// The setting's integer in `s`: a dedicated rack the settings do
    /// not hold reads as its defaults.
    pub fn get(self, s: &Settings) -> i32 {
        match self {
            StudioParam::SamplerPattern => i32::from(s.sampler_pattern.min(31)),
            StudioParam::SamplerKnob(byte) => {
                i32::from(s.sampler_params.get(byte as usize).copied().unwrap_or(0))
            }
            StudioParam::SamplerBus(field) => {
                let b = &s.sampler_bus;
                match field {
                    0 => i32::from(b.enabled),
                    1 => gain_get(b.gain),
                    2 => pan_get(b.pan),
                    3 => unit_get(b.delay),
                    4 => unit_get(b.reverb_send),
                    5 => i32::from(b.dist),
                    6 => i32::from(b.pcf),
                    _ => i32::from(b.comp),
                }
            }
            StudioParam::Fx { owner, knob } => {
                if owner == FX_SAMPLER {
                    let b = &s.sampler_bus;
                    fx_get(&b.own_pcf, &b.own_delay, &b.own_dist, &b.own_comp, knob)
                } else {
                    let spec = s
                        .dedicated
                        .iter()
                        .find(|d| d.owner == DedicatedOwner::Fixed(owner));
                    let fx = spec.map_or_else(DedicatedFxSettings::default, |d| d.settings);
                    fx_get(&fx.pcf, &fx.delay, &fx.dist, &fx.comp, knob)
                }
            }
            StudioParam::Bitcrush(field) => {
                let b = &s.bitcrush;
                match field {
                    0 => i32::from(b.enabled),
                    1 => b.mode as i32,
                    2 => unit_get(f64::from(b.rate)),
                    3 => i32::from(b.bits.round().clamp(1.0, 16.0) as u8),
                    4 => unit_get(f64::from(b.mix)),
                    _ => ((f64::from(b.level_db).clamp(-24.0, 6.0) + 24.0) / 30.0 * 127.0).round()
                        as i32,
                }
            }
            StudioParam::Reverb(field) => match field {
                0 => i32::from(s.enabled),
                1 => unit_get(s.return_gain),
                2 => (s.predelay_ms.clamp(0.0, 200.0) / 200.0 * 127.0).round() as i32,
                3 => freq_get(s.low_cut, 20.0, 2000.0),
                4 => freq_get(s.high_cut, 2000.0, 20000.0),
                _ => gain_get(s.width),
            },
        }
    }

    /// Sets the setting in `s` to the integer `v`; nothing when `s`
    /// already reads as `v`, so defaults and a song's own values keep
    /// their exact form. True when the dedicated list or the
    /// bitcrusher changed and the frame must be told
    /// (`Frame::set_dedicated` / `Frame::set_bitcrush`).
    pub fn set(self, s: &mut Settings, v: i32) -> bool {
        if self.get(s) == v {
            return false;
        }
        match self {
            StudioParam::SamplerPattern => {
                s.sampler_pattern = v.clamp(0, 31) as u8;
                false
            }
            StudioParam::SamplerKnob(byte) => {
                if let Some(b) = s.sampler_params.get_mut(byte as usize) {
                    *b = v.clamp(0, 127) as u8;
                }
                false
            }
            StudioParam::SamplerBus(field) => {
                let b = &mut s.sampler_bus;
                match field {
                    0 => b.enabled = v != 0,
                    1 => b.gain = gain_set(v),
                    2 => b.pan = pan_set(v),
                    3 => b.delay = unit_set(v),
                    4 => b.reverb_send = unit_set(v),
                    5 => b.dist = v != 0,
                    6 => b.pcf = v != 0,
                    _ => b.comp = v != 0,
                }
                false
            }
            StudioParam::Fx { owner, knob } => {
                if owner == FX_SAMPLER {
                    let b = &mut s.sampler_bus;
                    fx_set(
                        &mut b.own_pcf,
                        &mut b.own_delay,
                        &mut b.own_dist,
                        &mut b.own_comp,
                        knob,
                        v,
                    );
                    false
                } else if owner < 4 {
                    let at = s
                        .dedicated
                        .iter()
                        .position(|d| d.owner == DedicatedOwner::Fixed(owner));
                    let at = match at {
                        Some(at) => at,
                        None => {
                            s.dedicated.push(DedicatedFxSpec {
                                owner: DedicatedOwner::Fixed(owner),
                                settings: DedicatedFxSettings::default(),
                            });
                            s.dedicated.len() - 1
                        }
                    };
                    let fx = &mut s.dedicated[at].settings;
                    fx_set(
                        &mut fx.pcf,
                        &mut fx.delay,
                        &mut fx.dist,
                        &mut fx.comp,
                        knob,
                        v,
                    );
                    true
                } else {
                    false
                }
            }
            StudioParam::Bitcrush(field) => {
                let b = &mut s.bitcrush;
                match field {
                    0 => b.enabled = v != 0,
                    1 => {
                        b.mode = match v.clamp(0, 2) {
                            1 => CrushMode::HighCrush,
                            2 => CrushMode::SineCrush,
                            _ => CrushMode::Bitcrush,
                        }
                    }
                    2 => b.rate = unit_set(v) as f32,
                    3 => b.bits = v.clamp(1, 16) as f32,
                    4 => b.mix = unit_set(v) as f32,
                    _ => b.level_db = (-24.0 + f64::from(v.clamp(0, 127)) / 127.0 * 30.0) as f32,
                }
                true
            }
            StudioParam::Reverb(field) => {
                match field {
                    0 => s.enabled = v != 0,
                    1 => s.return_gain = unit_set(v),
                    2 => s.predelay_ms = f64::from(v.clamp(0, 127)) / 127.0 * 200.0,
                    3 => s.low_cut = freq_set(v, 20.0, 2000.0),
                    4 => s.high_cut = freq_set(v, 2000.0, 20000.0),
                    _ => s.width = gain_set(v),
                }
                false
            }
        }
    }

    /// The integer of a fresh instance (the default settings').
    pub fn default_value(self) -> i32 {
        self.get(&Settings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<StudioParam> {
        let mut v = vec![StudioParam::SamplerPattern];
        v.extend((0..33).map(StudioParam::SamplerKnob));
        v.extend((0..8).map(StudioParam::SamplerBus));
        for owner in 0..=FX_SAMPLER {
            v.extend((0..16).map(|knob| StudioParam::Fx { owner, knob }));
        }
        v.extend((0..6).map(StudioParam::Bitcrush));
        v.extend((0..6).map(StudioParam::Reverb));
        v
    }

    #[test]
    fn defaults_set_nothing_and_create_no_rack() {
        let mut s = Settings::default();
        for p in all() {
            assert!(!p.set(&mut s, p.default_value()), "{p:?}");
        }
        assert_eq!(s, Settings::default());
        assert!(s.dedicated.is_empty());
    }

    #[test]
    fn every_value_round_trips() {
        for p in all() {
            for v in [0, 1, 2, 16, 31, 32, 64, 100, 127] {
                let mut s = Settings::default();
                p.set(&mut s, v);
                let back = p.get(&s);
                // the stepped fields clamp into their range
                let want = match p {
                    StudioParam::SamplerPattern => v.min(31),
                    StudioParam::Fx { knob: 8, .. } => v.min(16),
                    StudioParam::Bitcrush(1) => v.min(2),
                    StudioParam::Bitcrush(3) => v.clamp(1, 16),
                    StudioParam::SamplerBus(0 | 5 | 6 | 7)
                    | StudioParam::Fx {
                        knob: 0 | 5 | 9 | 10 | 13,
                        ..
                    }
                    | StudioParam::Bitcrush(0)
                    | StudioParam::Reverb(0) => i32::from(v != 0),
                    _ => v,
                };
                assert_eq!(back, want, "{p:?} {v}");
            }
        }
    }

    #[test]
    fn a_dedicated_knob_creates_only_its_rack() {
        let mut s = Settings::default();
        let p = StudioParam::Fx { owner: 2, knob: 0 };
        assert!(p.set(&mut s, 1));
        assert_eq!(s.dedicated.len(), 1);
        assert_eq!(s.dedicated[0].owner, DedicatedOwner::Fixed(2));
        assert!(s.dedicated[0].settings.pcf.enabled);
        // another owner's knob still reads as the default
        assert_eq!(StudioParam::Fx { owner: 3, knob: 0 }.get(&s), 0);
    }
}
