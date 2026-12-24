//! Vendored from DW-303 by mo0kid (https://github.com/mo0kid/DW-303),
//! commit 55eff2a, licensed GPL-3.0 (see LICENSE in that repository and
//! `docs/dw303.md` here). Modified for Reborn 338 in 2026-12: module paths
//! adapted to this crate; the ravet-signal half-band decimator replaced by
//! the local FIR half-band in `voice.rs`. No panel name or artwork copied.

//! The complete DW-303 signal path, following the TB-303 block diagram:
//!
//! ```text
//! PitchCv -> Vco -> WAVEFORM -> Vcf --(output + resonance tap)--> Vca -> OutputStage
//! TriggerPulse -> Meg -> Accent (VR7) -> AccentSweep (VR4B) -> FilterControl -^
//!              -> Veg (C42/Q31) --------------------------------------------^ (Vca)
//! ```
//!
//! Wiring order follows `docs/circuit/env.md` ("integration order").
//!
//! The circuit runs at an oversampled rate (1x/2x/4x/8x, chosen from the
//! host rate by [`oversampling_for`]) and is decimated with f64 elliptic
//! half-band stages.
use super::env::{
    Accent, AccentSweep, FilterControl, Meg, OutputStage, TriggerPulse, Vca, VcfSignals, Veg,
};
use super::osc::{PitchCv, Vco};
use super::vcf::{Quality, Vcf};

/// Local FIR half-band decimator (Reborn 338 modification replacing
/// ravet-signal's elliptic IIR): 63-tap Kaiser-windowed sinc, cutoff at
/// Fs/4 of the input rate, polyphase downsample by 2. Half-band structure:
/// even taps are zero except the centre, so only odd taps are stored.
pub struct ConfiguredHalfBand2x {
    taps: [f64; 17], // odd offsets 1..31 plus centre at index 16
    hist: [f64; 63],
    pos: usize,
}

#[derive(Clone, Copy)]
pub struct HalfBandIirDesign;
impl HalfBandIirDesign {
    pub fn from_attenuation(_a: f64, _b: f64) -> Self {
        Self
    }
}

impl ConfiguredHalfBand2x {
    pub fn new(_a: HalfBandIirDesign, _b: HalfBandIirDesign) -> Self {
        // Kaiser beta for ~90 dB stopband.
        let beta = 8.6f64;
        let i0 = |x: f64| {
            let (mut s, mut term, mut k) = (1.0f64, 1.0f64, 1.0f64);
            while term > 1e-15 {
                term *= (x / (2.0 * k)).powi(2);
                s += term;
                k += 1.0;
            }
            s
        };
        let denom = i0(beta);
        let mut taps = [0.0f64; 17];
        for (i, tap) in taps.iter_mut().enumerate() {
            // offset from centre: odd offsets 1,3,..61 plus centre at index 31
            let off = if i == 16 { 0.0 } else { (2 * i + 1) as f64 };
            let sinc = if off == 0.0 {
                0.5
            } else {
                (core::f64::consts::PI * off / 2.0).sin() / (core::f64::consts::PI * off)
            };
            let r = off / 31.0;
            let w = i0(beta * (1.0 - r * r).max(0.0).sqrt()) / denom;
            *tap = sinc * w;
        }
        Self {
            taps,
            hist: [0.0; 63],
            pos: 0,
        }
    }
    pub fn reset(&mut self) {
        self.hist = [0.0; 63];
        self.pos = 0;
    }
    /// Push two input samples, return one decimated output (gain 1 in band:
    /// centre tap 0.5 plus symmetric odd taps sum to 0.5).
    pub fn downsample(&mut self, pair: [f64; 2]) -> f64 {
        for x in pair {
            self.hist[self.pos] = x;
            self.pos = (self.pos + 1) % 63;
        }
        // newest sample at pos-1; centre of the filter is 31 samples back
        let at = |back: usize| self.hist[(self.pos + 63 - 1 - back) % 63];
        let mut y = self.taps[16] * at(31);
        for i in 0..16 {
            let off = 2 * i + 1;
            y += self.taps[i] * (at(31 - off) + at(31 + off));
        }
        y
    }
}

/// The decimator chain's group delay, in host (output) samples, for an
/// oversampling `factor` (a power of two; 1 = no decimation, no delay).
/// Each 63-tap half-band stage is linear-phase with its centre 31 input
/// samples back; paired as `tick_over` pairs them, an impulse at the
/// first circuit tick of a host sample comes out with centroid
/// `30 * (1 - 1/factor)` host samples later (15 at 2x, 22.5 at 4x,
/// measured by `decimator_latency_is_the_impulse_centroid`). Only the
/// 303 path carries it, so the plugin declares it in its reported
/// latency; the drums do not wait for it (declared skew, not aligned).
pub fn decimator_latency_samples(factor: usize) -> f64 {
    if factor <= 1 {
        0.0
    } else {
        30.0 * (1.0 - 1.0 / factor as f64)
    }
}

/// Preferred minimum internal circuit rate (4x at 44.1 kHz).
pub const MIN_CIRCUIT_RATE: f64 = 176_400.0;
/// Highest internal rate the circuit stages accept.
pub const MAX_CIRCUIT_RATE: f64 = 384_000.0;
/// Lowest internal rate the circuit stages accept.
const STAGE_MIN_RATE: f64 = 44_100.0;
/// Up to 64x oversampling (hosts down to 1 kHz).
const MAX_DECIMATION_STAGES: usize = 6;

/// How the circuit rate relates to the host rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateRatio {
    /// Circuit runs n times faster (n = 1..=64, power of two) and is decimated.
    Over(usize),
    /// Circuit runs n times slower (hosts above 384 kHz); its output is
    /// linearly interpolated, so content near the host Nyquist is imaged far
    /// above the audio band.
    Under(usize),
}

/// Circuit/host rate ratio: the smallest oversampling reaching
/// `MIN_CIRCUIT_RATE` within the stages' accepted range, else the nearest
/// accepted rate. Returns `None` only for non-finite or non-positive rates.
pub fn oversampling_for(host_rate: f64) -> Option<RateRatio> {
    if !(host_rate.is_finite() && host_rate > 0.0) {
        return None;
    }
    let valid = |rate: f64| (STAGE_MIN_RATE..=MAX_CIRCUIT_RATE).contains(&rate);
    // Android and web (Elton 16/12 APK travando; 17/12 webapp com
    // travadinhas): 4x circuit on both 303s starves the phone CPU /
    // the AudioWorklet thread; 2x keeps the circuit model at half the
    // cost. Desktop/plugin keep full 4x quality. Android and the web
    // also adapt down live under load (`AdaptiveDw` in orb-player):
    // the worklet's wasm imports no clock, so the processor script
    // times each quantum and feeds the guard 2x -> 1x -> ReBirth.
    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
    if host_rate >= 44_100.0 {
        return Some(RateRatio::Over(2));
    }
    let factors = [1, 2, 4, 8, 16, 32, 64];
    if let Some(&f) = factors
        .iter()
        .find(|&&f| valid(host_rate * f as f64) && host_rate * f as f64 >= MIN_CIRCUIT_RATE)
        .or_else(|| factors.iter().rev().find(|&&f| valid(host_rate * f as f64)))
    {
        return Some(RateRatio::Over(f));
    }
    [2, 4, 8, 16]
        .into_iter()
        .find(|&n| valid(host_rate / n as f64))
        .map(RateRatio::Under)
}

/// Highest VCO harmonic frequency synthesised (above audibility, below the
/// decimator's stopband at 44.1 kHz host rates).
pub const VCO_BAND_LIMIT_HZ: f64 = 20_000.0;

/// Output node voltage that maps to digital full scale (1.0).
/// VERIFY: session1 overall-RMS fit to TD-3 / UMC1820 at unity gain.
/// Round 1 used 11.595 V after a +7.10 dB baseline correction; round 2
/// used 10.334 V. Round 3 adds 0.25 dB after the physical envelope fit,
/// minimizing the full Harness-v2 objective with one session-wide gain.
/// Round 4 uses 10.192 V (about −0.13 dB) after the Harness-v3 timing audit;
/// see docs/circuit/env.md for unchanged-model v2/v3 scores and residuals.
/// This calibrates the recording chain, not a TB-303 component value.
/// VERIFY: absolute volts are unknown (no interface dBFS-per-volt calibration).
pub const FULL_SCALE_VOLTS: f64 = 10.192;

/// Knob positions as panel rotation fractions (0 = fully counter-clockwise).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs {
    pub tuning: f64,
    pub cutoff: f64,
    pub resonance: f64,
    pub env_mod: f64,
    pub decay: f64,
    pub accent: f64,
    pub volume: f64,
    pub square: bool,
    /// Circuit 303 SUB level (lovkov-ops/ORB-338X, Minikod, GPL-3.0;
    /// reimplemented here from the feature description, no code copied):
    /// a square one octave below the VCO mixed before the VCF, with a
    /// 2 ms gate fade / VCA anti-click opening and ENV MOD audible from
    /// the start of the knob. 0 = off (the default), bit-exact with the
    /// plain DW-303 voice; 1 = full SUB level.
    pub sub_level: f64,
}

impl Knobs {
    fn all_finite(self) -> bool {
        [
            self.tuning,
            self.cutoff,
            self.resonance,
            self.env_mod,
            self.decay,
            self.accent,
            self.volume,
            self.sub_level,
        ]
        .into_iter()
        .all(f64::is_finite)
    }
}

impl Default for Knobs {
    fn default() -> Self {
        Self {
            tuning: 0.5,
            cutoff: 0.5,
            resonance: 0.5,
            env_mod: 0.5,
            decay: 0.5,
            accent: 0.5,
            volume: 0.7,
            square: false,
            sub_level: 0.0,
        }
    }
}

/// The sequencer's control outputs for the current host sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VoiceInput {
    /// Semitone index from the sequencer DAC (0 = lowest C).
    pub note: u8,
    pub gate: bool,
    /// True only on the host sample where a new (non-slid) note begins.
    pub trigger: bool,
    pub accent: bool,
    pub slide: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceError {
    InvalidSampleRate,
}

/// Knob smoothing time; the original pots have no zipper, so host steps are
/// slewed before they reach the circuit.
const KNOB_SMOOTHING_SECONDS: f64 = 0.005;

pub struct Voice {
    pitch: PitchCv,
    vco: Vco,
    vcf: Vcf,
    trigger: TriggerPulse,
    meg: Meg,
    veg: Veg,
    accent: Accent,
    sweep: AccentSweep,
    filter_control: FilterControl,
    vca: Vca,
    output: OutputStage,
    decimators: [ConfiguredHalfBand2x; MAX_DECIMATION_STAGES],
    ratio: RateRatio,
    /// Undersampled mode: host samples since the last circuit sample, the
    /// last two circuit outputs, and a trigger latched until the next tick.
    under_phase: usize,
    under_previous: f64,
    under_current: f64,
    under_trigger: bool,
    target: Knobs,
    knobs: Knobs,
    /// Circuit rate (Hz), for the SUB oscillator and its gate fade.
    circuit_rate: f64,
    /// SUB square phase (cycles) and its 2 ms gate fade (0..1).
    sub_phase: f64,
    sub_fade: f64,
    knob_coefficient: f64,
    knobs_settled: bool,
}

impl Voice {
    pub fn new() -> Self {
        // 4x: each stage passes the audio band with >100 dB stopband.
        let design = HalfBandIirDesign::from_attenuation(0.1, 110.0);
        Self {
            pitch: PitchCv::new(super::osc::Components::NOMINAL),
            vco: Vco::new(super::osc::Components::NOMINAL),
            vcf: Vcf::new(super::vcf::Components::NOMINAL),
            trigger: TriggerPulse::new(super::env::Components::NOMINAL),
            meg: Meg::new(super::env::Components::NOMINAL),
            veg: Veg::new(super::env::Components::NOMINAL),
            accent: Accent::new(super::env::Components::NOMINAL),
            sweep: AccentSweep::new(super::env::Components::NOMINAL),
            filter_control: FilterControl::new(calibrated_env_components()),
            vca: Vca::new(super::env::Components::NOMINAL),
            output: OutputStage::new(super::env::Components::NOMINAL),
            decimators: core::array::from_fn(|_| ConfiguredHalfBand2x::new(design, design)),
            ratio: RateRatio::Over(4),
            under_phase: 0,
            under_previous: 0.0,
            under_current: 0.0,
            under_trigger: false,
            target: Knobs::default(),
            knobs: Knobs::default(),
            circuit_rate: 176_400.0,
            sub_phase: 0.0,
            sub_fade: 0.0,
            knob_coefficient: 0.0,
            knobs_settled: true,
        }
    }

    pub fn prepare(&mut self, host_sample_rate: f64) -> Result<(), VoiceError> {
        self.prepare_ratio(host_sample_rate, None, true)
    }

    /// Change oversampling live (adaptive CPU guard): circuit state is
    /// kept, only coefficients/decimators re-derive, so no reset click.
    pub fn set_oversampling(&mut self, host_sample_rate: f64, factor: usize) -> bool {
        matches!(factor, 1 | 2 | 4)
            && self
                .prepare_ratio(host_sample_rate, Some(RateRatio::Over(factor)), false)
                .is_ok()
    }

    fn prepare_ratio(
        &mut self,
        host_sample_rate: f64,
        forced: Option<RateRatio>,
        reset: bool,
    ) -> Result<(), VoiceError> {
        if !host_sample_rate.is_finite() {
            return Err(VoiceError::InvalidSampleRate);
        }
        let ratio = match forced {
            Some(r) => r,
            None => oversampling_for(host_sample_rate).ok_or(VoiceError::InvalidSampleRate)?,
        };
        let rate = match ratio {
            RateRatio::Over(n) => host_sample_rate * n as f64,
            RateRatio::Under(n) => host_sample_rate / n as f64,
        };
        let ok = self.pitch.prepare(rate).is_ok()
            && self.vco.prepare(rate).is_ok()
            && self.vcf.prepare(rate).is_ok()
            && self.trigger.prepare(rate).is_ok()
            && self.meg.prepare(rate).is_ok()
            && self.veg.prepare(rate).is_ok()
            && self.accent.prepare(rate).is_ok()
            && self.sweep.prepare(rate).is_ok()
            && self.filter_control.prepare(rate).is_ok()
            && self.vca.prepare(rate).is_ok()
            && self.output.prepare(rate).is_ok();
        if !ok {
            return Err(VoiceError::InvalidSampleRate);
        }
        self.ratio = ratio;
        self.circuit_rate = rate;
        // Harmonics above the host band are removed by the decimator anyway.
        self.vco
            .set_band_limit(Some((0.45 * host_sample_rate).min(VCO_BAND_LIMIT_HZ)));
        self.knob_coefficient = 1.0 - (-1.0 / (KNOB_SMOOTHING_SECONDS * rate)).exp();
        if reset {
            self.reset();
        } else {
            for d in &mut self.decimators {
                d.reset();
            }
        }
        Ok(())
    }

    pub fn reset(&mut self) {
        self.pitch.reset();
        self.vco.reset();
        self.vcf.reset();
        self.trigger.reset();
        self.meg.reset();
        self.veg.reset();
        self.accent.reset();
        self.sweep.reset();
        self.filter_control.reset();
        self.vca.reset();
        self.output.reset();
        for d in &mut self.decimators {
            d.reset();
        }
        self.under_phase = 0;
        self.under_previous = 0.0;
        self.under_current = 0.0;
        self.under_trigger = false;
        self.sub_phase = 0.0;
        self.sub_fade = 0.0;
        self.knobs = self.target;
        self.knobs_settled = self.target.all_finite();
    }

    pub fn set_knobs(&mut self, knobs: Knobs) {
        // The host re-sends the same knobs every block; an unchanged
        // target must not restart the per-tick smoothing work. NaN
        // never compares equal, so invalid targets keep the old path.
        if knobs != self.target {
            self.target = knobs;
            self.knobs_settled = false;
        }
    }

    pub fn set_quality(&mut self, quality: Quality) {
        self.vcf.set_quality(quality);
    }

    pub fn vcf_diagnostics(&self) -> super::vcf::VcfDiagnostics {
        self.vcf.diagnostics()
    }

    fn smooth_knobs(&mut self) {
        // The existing snap reaches the exact target. Until another setter,
        // every remaining smoothing update would assign those same bits.
        // Invalid targets retain the original sanitisation/smoothing path.
        if self.knobs_settled {
            return;
        }
        let k = self.knob_coefficient;
        // Snap when settled so downstream coefficient caches see identical values.
        let s = |current: &mut f64, target: f64| {
            let delta = target - *current;
            if delta.abs() < 1.0e-7 {
                *current = target;
            } else {
                *current += delta * k;
            }
        };
        s(&mut self.knobs.tuning, self.target.tuning);
        s(&mut self.knobs.cutoff, self.target.cutoff);
        s(&mut self.knobs.resonance, self.target.resonance);
        s(&mut self.knobs.env_mod, self.target.env_mod);
        s(&mut self.knobs.decay, self.target.decay);
        s(&mut self.knobs.accent, self.target.accent);
        s(&mut self.knobs.volume, self.target.volume);
        s(&mut self.knobs.sub_level, self.target.sub_level);
        self.knobs.square = self.target.square;
        self.knobs_settled = self.knobs == self.target && self.target.all_finite();
    }

    /// One oversampled circuit tick, returning the OUTPUT jack voltage.
    fn tick_circuit(&mut self, input: VoiceInput, trigger: bool) -> f64 {
        self.smooth_knobs();
        let k = self.knobs;
        let cv = self.pitch.tick(input.note, input.slide);
        let osc = self.vco.tick(cv, k.tuning);
        let mut waveform = if k.square { osc.square } else { osc.saw };
        // Circuit 303 SUB (off = untouched waveform, bit-exact): square
        // one octave below the VCO, polyBLEP at the circuit rate, mixed
        // before the VCF; the 2 ms gate fade also opens the VCA below
        // (anti-click). No extra delay: declared latency is unchanged.
        let sub_on = k.sub_level > 0.0;
        if sub_on {
            let inc =
                (self.vco.frequency_hz(cv, k.tuning) * 0.5 / self.circuit_rate).clamp(0.0, 0.25);
            self.sub_phase = (self.sub_phase + inc) % 1.0;
            let ph = self.sub_phase;
            let polyblep = |mut t: f64| {
                if t < inc {
                    t /= inc;
                    2.0 * t - t * t - 1.0
                } else if t > 1.0 - inc {
                    t = (t - 1.0) / inc;
                    t * t + 2.0 * t + 1.0
                } else {
                    0.0
                }
            };
            let mut sq = if ph < 0.5 { 1.0 } else { -1.0 };
            if inc > 0.0 {
                sq += polyblep(ph) - polyblep((ph + 0.5) % 1.0);
            }
            let coef = 1.0 - (-1.0 / (0.002 * self.circuit_rate)).exp();
            let goal = if input.gate { 1.0 } else { 0.0 };
            self.sub_fade += (goal - self.sub_fade) * coef;
            waveform += sq * 1.6 * k.sub_level.clamp(0.0, 1.0) * self.sub_fade;
        }
        let pulse = self.trigger.tick(trigger);
        let meg = self.meg.tick(pulse, input.accent, k.decay);
        let accent_wiper = self.accent.tick(input.accent, meg, k.accent);
        let sweep = self.sweep.tick(accent_wiper, k.resonance);
        // Circuit 303: ENV MOD audible from the start of the knob
        // (square-root remap of the fitted taper's dead first half).
        let env_mod = if sub_on {
            k.env_mod.clamp(0.0, 1.0).sqrt()
        } else {
            k.env_mod
        };
        let ladder_current = self
            .filter_control
            .ladder_current(k.cutoff, env_mod, meg, sweep);
        self.veg.set_gate(input.gate);
        let veg_current = self.veg.tick(pulse);
        let vcf = self.vcf.tick(waveform, ladder_current, k.resonance);
        let vca = self.vca.tick(
            VcfSignals {
                output: vcf.output,
                resonance_tap: vcf.resonance_tap,
            },
            veg_current,
            accent_wiper,
        );
        let out = self.output.tick(vca, k.volume, 0.0);
        // Circuit 303 VCA opening: the same 2 ms gate fade, anti-click.
        if sub_on { out * self.sub_fade } else { out }
    }

    /// Render one host-rate sample (digital full scale = `FULL_SCALE_VOLTS`).
    pub fn tick(&mut self, input: VoiceInput) -> f64 {
        match self.ratio {
            RateRatio::Over(n) => self.tick_over(input, n),
            RateRatio::Under(n) => self.tick_under(input, n),
        }
    }

    fn tick_over(&mut self, input: VoiceInput, factor: usize) -> f64 {
        // Common host rates need no 64-sample temporary or variable reduction
        // loop. Decimator states are independent of the circuit states.
        match factor {
            4 => {
                let a = self.tick_circuit(input, input.trigger);
                let b = self.tick_circuit(input, false);
                let lower = self.decimators[0].downsample([a, b]);
                let c = self.tick_circuit(input, false);
                let d = self.tick_circuit(input, false);
                let upper = self.decimators[0].downsample([c, d]);
                self.decimators[1].downsample([lower, upper]) / FULL_SCALE_VOLTS
            }
            2 => {
                let a = self.tick_circuit(input, input.trigger);
                let b = self.tick_circuit(input, false);
                self.decimators[0].downsample([a, b]) / FULL_SCALE_VOLTS
            }
            _ => self.tick_over_generic(input, factor),
        }
    }

    fn tick_over_generic(&mut self, input: VoiceInput, factor: usize) -> f64 {
        let mut x = [0.0; 1 << MAX_DECIMATION_STAGES];
        let mut count = factor;
        for (i, sample) in x[..count].iter_mut().enumerate() {
            *sample = self.tick_circuit(input, input.trigger && i == 0);
        }
        let mut stage = 0;
        while count > 1 {
            for i in 0..count / 2 {
                x[i] = self.decimators[stage].downsample([x[2 * i], x[2 * i + 1]]);
            }
            count /= 2;
            stage += 1;
        }
        x[0] / FULL_SCALE_VOLTS
    }

    fn tick_under(&mut self, input: VoiceInput, divisor: usize) -> f64 {
        self.under_trigger |= input.trigger;
        if self.under_phase == 0 {
            let trigger = core::mem::take(&mut self.under_trigger);
            self.under_previous = self.under_current;
            self.under_current = self.tick_circuit(input, trigger);
        }
        let t = self.under_phase as f64 / divisor as f64;
        self.under_phase = (self.under_phase + 1) % divisor;
        (self.under_previous + (self.under_current - self.under_previous) * t) / FULL_SCALE_VOLTS
    }

    /// Current circuit/host rate ratio.
    pub fn rate_ratio(&self) -> RateRatio {
        self.ratio
    }
}

/// Centre-cutoff small-signal ring pole used to normalise the fitted VR3 law.
/// VERIFY: 535 Hz gives a settled C1 harmonic-response peak at 523 Hz, compared
/// with session1 TD-3 page-7's 520 Hz (early-window peak approximately 552 Hz).
/// The service-note 500 Hz / 2 ms procedure remains the sanity check, rather
/// than an assertion that this measured clone or its damped pole is exactly 500 Hz.
/// See `docs/circuit/vcf-calibration.md` for the fitting evidence and limits.
pub const CALIBRATION_RING_HZ: f64 = 535.0;

/// VERIFY: rest MEG and accent-sweep voltages from the present envelope/device
/// reduction, not measured internal TD-3 voltages. Used with all knobs at minimum.
const CALIBRATION_MEG_REST: f64 = super::env::Components::NOMINAL.diode_drop
    + 2.0 * super::env::Components::NOMINAL.meg_discharge_drop
    - 2.0 * super::env::Components::NOMINAL.vbe;
/// VERIFY: computed Q9 rest/reference voltage; no internal-node capture calibration.
const CALIBRATION_SWEEP_REST: f64 = 3.3165;

/// VERIFY: output-only VR3 electrical track fit with R47 at +5% tolerance.
/// Supported ring-sweep corrections use half the measured residual to allow
/// harmonic-grid/placement uncertainty; the .4 current retains the joint
/// envelope fit. Centre normalisation and
/// the fixed electrical endpoints retain the established 535-Hz calibration.
const CALIBRATION_CUTOFF_TRACK: [f64; 11] = [
    0.000000000000,
    0.015992842107,
    0.048602438627,
    0.082664695567,
    0.106791530946,
    0.132999821583,
    0.150492774318,
    0.309012150489,
    0.662387518618,
    0.988512075163,
    1.000000000000,
];

/// VERIFY: R47 printed 10 kΩ → fitted 10.5 kΩ, assuming ±5% tolerance.
/// The low-cutoff ring is under-predicted; no hardware resistor measurement.
const CALIBRATION_CUTOFF_RETURN: f64 = 10_500.0;

/// Return fitted cutoff components with the expo ratio normalised at centre.
/// TM3 retains the ENV component setting; VR3 uses the top-range calibration
/// above. The bounded continuous pole search adjusts only Is(Q11)/Is(Q10),
/// on the control thread.
/// VERIFY: the effective ratio is derived from the fitted VCF and model rest
/// voltages (ENV default 3.074323); audio identifies its product with TM3's
/// reference current, not either device parameter independently.
pub fn calibrated_env_components() -> super::env::Components {
    let mut c = super::env::Components {
        vr3_taper: CALIBRATION_CUTOFF_TRACK,
        r47: CALIBRATION_CUTOFF_RETURN,
        ..super::env::Components::NOMINAL
    };
    let vcf = Vcf::new(super::vcf::Components::NOMINAL);
    let Some(target) = vcf.calibration_current(CALIBRATION_RING_HZ) else {
        return c;
    };
    let mut control = FilterControl::new(c);
    let actual = control.ladder_current(0.5, 0.0, CALIBRATION_MEG_REST, CALIBRATION_SWEEP_REST);
    if actual.is_finite() && actual > 0.0 {
        c.expo_is_ratio *= target / actual;
    }
    c
}

impl Default for Voice {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_decimation_matches_generic_during_notes_and_knob_switches() {
        for (rate, factor) in [(48_000.0, 4), (96_000.0, 2)] {
            let mut direct = Voice::new();
            let mut generic = Voice::new();
            direct.prepare(rate).unwrap();
            generic.prepare(rate).unwrap();
            for n in 0..24_000 {
                if n % 4096 == 0 {
                    let knobs = Knobs {
                        cutoff: (n / 4096 % 5) as f64 / 4.0,
                        square: n / 4096 % 2 == 1,
                        ..Knobs::default()
                    };
                    direct.set_knobs(knobs);
                    generic.set_knobs(knobs);
                }
                let input = VoiceInput {
                    note: (n / 3000 % 25) as u8,
                    gate: n % 3000 < 2400,
                    trigger: n % 3000 == 0,
                    accent: n / 3000 % 2 == 0,
                    slide: n / 3000 % 3 == 0,
                };
                assert_eq!(
                    direct.tick(input).to_bits(),
                    generic.tick_over_generic(input, factor).to_bits()
                );
            }
            assert_eq!(direct.vcf_diagnostics(), generic.vcf_diagnostics());
        }
    }

    #[test]
    fn settled_smoothing_matches_unconditional_updates_and_invalid_targets() {
        let mut cached = Voice::new();
        let mut reference = Voice::new();
        cached.prepare(48_000.0).unwrap();
        reference.prepare(48_000.0).unwrap();
        let bits = |k: Knobs| {
            [
                k.tuning,
                k.cutoff,
                k.resonance,
                k.env_mod,
                k.decay,
                k.accent,
                k.volume,
                k.sub_level,
            ]
            .map(f64::to_bits)
        };
        for cutoff in [0.0, 1.0, 0.25, -0.0, f64::INFINITY, f64::NAN, 0.5] {
            let knobs = Knobs {
                cutoff,
                square: cutoff == 1.0,
                ..Knobs::default()
            };
            cached.set_knobs(knobs);
            reference.set_knobs(knobs);
            for _ in 0..20_000 {
                cached.smooth_knobs();
                reference.knobs_settled = false;
                reference.smooth_knobs();
                assert_eq!(bits(cached.knobs), bits(reference.knobs));
                assert_eq!(cached.knobs.square, reference.knobs.square);
            }
            cached.reset();
            reference.reset();
            cached.smooth_knobs();
            reference.knobs_settled = false;
            reference.smooth_knobs();
            assert_eq!(bits(cached.knobs), bits(reference.knobs));
        }
    }

    #[test]
    fn unchanged_knobs_do_not_restart_smoothing() {
        let mut v = Voice::new();
        assert!(v.knobs_settled);
        v.set_knobs(v.target);
        assert!(v.knobs_settled);
        v.set_knobs(Knobs {
            cutoff: 0.25,
            ..Knobs::default()
        });
        assert!(!v.knobs_settled);
        v.knobs_settled = true;
        v.set_knobs(Knobs {
            cutoff: f64::NAN,
            ..Knobs::default()
        });
        assert!(!v.knobs_settled);
    }

    #[test]
    fn decimator_latency_is_the_impulse_centroid() {
        // An impulse at the first circuit tick of host sample 0, paired
        // exactly as `tick_over` pairs the stages: the output centroid
        // is the declared group delay.
        for factor in [2usize, 4, 8] {
            let stages = factor.trailing_zeros() as usize;
            let mut ds: Vec<ConfiguredHalfBand2x> = (0..stages)
                .map(|_| ConfiguredHalfBand2x::new(HalfBandIirDesign, HalfBandIirDesign))
                .collect();
            let (mut num, mut den) = (0.0f64, 0.0f64);
            for k in 0..120usize {
                let mut x: Vec<f64> = (0..factor)
                    .map(|j| if k * factor + j == 0 { 1.0 } else { 0.0 })
                    .collect();
                for d in &mut ds {
                    x = (0..x.len() / 2)
                        .map(|i| d.downsample([x[2 * i], x[2 * i + 1]]))
                        .collect();
                }
                num += k as f64 * x[0];
                den += x[0];
            }
            let centroid = num / den;
            assert!(
                (centroid - decimator_latency_samples(factor)).abs() < 1e-4,
                "factor {factor}: centroid {centroid}"
            );
        }
        assert_eq!(decimator_latency_samples(1), 0.0);
        assert_eq!(decimator_latency_samples(4), 22.5);
    }

    #[test]
    fn circuit_sub_adds_the_octave_below_and_off_is_bit_exact() {
        // A/B render of one held note; Goertzel power at the note and at
        // half its frequency. SUB on must raise the octave-below bin by
        // >10 dB; SUB off (default) must equal an explicit 0.0 render.
        let render = |sub_level: f64| -> Vec<f64> {
            let mut v = Voice::new();
            v.prepare(44_100.0).unwrap();
            v.set_knobs(Knobs {
                cutoff: 0.9,
                resonance: 0.2,
                env_mod: 0.0,
                decay: 0.8,
                accent: 0.0,
                sub_level,
                ..Knobs::default()
            });
            let mut input = VoiceInput {
                note: 24,
                gate: true,
                trigger: true,
                accent: false,
                slide: false,
            };
            let mut out = Vec::new();
            for n in 0..44_100 {
                let x = v.tick(input);
                input.trigger = false;
                if n >= 22_050 {
                    out.push(x);
                }
            }
            out
        };
        let goertzel = |x: &[f64], hz: f64| {
            let w = 2.0 * core::f64::consts::PI * hz / 44_100.0;
            let (mut re, mut im) = (0.0, 0.0);
            for (n, s) in x.iter().enumerate() {
                re += s * (w * n as f64).cos();
                im -= s * (w * n as f64).sin();
            }
            (re * re + im * im).sqrt() / x.len() as f64
        };
        // note 24 at centre tuning: measure the fundamental from the
        // off render's strongest bin near 100-200 Hz instead of assuming.
        let off = render(0.0);
        let on = render(0.6);
        let mut fund = 0.0;
        let mut best = 0.0;
        for hz in 80..=240 {
            let m = goertzel(&off, hz as f64);
            if m > best {
                best = m;
                fund = hz as f64;
            }
        }
        let (off_sub, on_sub) = (goertzel(&off, fund / 2.0), goertzel(&on, fund / 2.0));
        eprintln!(
            "SUB A/B: fund {fund} Hz, octave-below bin fund-bin {best:.6} off {off_sub:.6} on {on_sub:.6} ({:.1} dB)",
            20.0 * (on_sub / off_sub.max(1e-12)).log10()
        );
        assert!(
            on_sub > off_sub * 3.16,
            "fund {fund} Hz: sub bin fund-bin {best:.6} off {off_sub:.6} on {on_sub:.6}"
        );
        assert!(on.iter().all(|x| x.is_finite()));
        // gate fade: first 0.5 ms of SUB-on stays near silence (2 ms VCA)
        let mut v = Voice::new();
        v.prepare(44_100.0).unwrap();
        v.set_knobs(Knobs {
            sub_level: 0.6,
            ..Knobs::default()
        });
        let input = VoiceInput {
            note: 24,
            gate: true,
            trigger: true,
            accent: false,
            slide: false,
        };
        let early: f64 = (0..22).map(|_| v.tick(input).abs()).fold(0.0, f64::max);
        assert!(early < 0.05, "anti-click opening, early peak {early}");
    }

    #[test]
    fn oversampling_covers_common_and_extreme_host_rates() {
        use RateRatio::{Over, Under};
        for (rate, ratio) in [
            (1_000.0, Over(64)),
            (8_000.0, Over(32)),
            (22_050.0, Over(8)),
            (44_100.0, Over(4)),
            (48_000.0, Over(4)),
            (88_200.0, Over(2)),
            (96_000.0, Over(2)),
            (192_000.0, Over(1)),
            (384_000.0, Over(1)),
            (768_000.0, Under(2)),
        ] {
            assert_eq!(oversampling_for(rate), Some(ratio), "{rate}");
        }
        assert_eq!(oversampling_for(0.0), None);
        assert_eq!(oversampling_for(f64::NAN), None);
    }

    #[test]
    fn prepares_and_renders_finite_audio_across_host_rates() {
        for rate in [
            1_000.0, 8_000.0, 44_100.0, 96_000.0, 192_000.0, 384_000.0, 768_000.0,
        ] {
            let mut voice = Voice::new();
            voice.prepare(rate).expect("supported rate");
            let mut input = VoiceInput {
                note: 12,
                gate: true,
                trigger: true,
                accent: true,
                slide: false,
            };
            for _ in 0..(rate as usize / 10) {
                assert!(voice.tick(input).is_finite());
                input.trigger = false;
            }
        }
    }
}
