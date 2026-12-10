//! A 3-band EQ for a deck (Live PA, Elton 10/12/2026: volume per
//! instance + master, and EQ per instance): a low shelf, a peaking mid
//! and a high shelf, RBJ's cookbook biquads at the engine's rate, one
//! filter chain per channel (stereo). The gains are linear (1.0 is flat,
//! 0.0 cuts the band, 2.0 is +6 dB); flat is a bit-exact passthrough —
//! the coefficients of a unity shelf are not the identity, so the
//! process short-circuits when every band is flat.
//!
//! The native callback applies it ([`crate::output::Output`]); the web
//! graph ignores the EQ (its mix has no filter stage), so the EQ sliders
//! are native-only in the app.

use crate::RATE;

/// The low shelf's corner, the mid's center, the high shelf's corner.
const LOW_FREQ: f32 = 200.0;
const MID_FREQ: f32 = 1000.0;
const HIGH_FREQ: f32 = 4000.0;

/// The mid's Q.
const MID_Q: f32 = 1.0;

/// One biquad (Direct Form I): the state is the last two inputs and
/// outputs, so a block's samples run through in order.
#[derive(Clone, Copy, Debug, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            ..Default::default()
        }
    }

    /// RBJ's coefficients for a low shelf of linear gain `g`. The gain
    /// floors at −60 dB: the formulas divide by the gain, so a true zero
    /// would make the coefficients NaN. Note `A` is the square root of
    /// the linear gain (the cookbook's `A = 10^(dBgain/40)`).
    fn low_shelf(g: f32) -> Self {
        let a = g.clamp(0.001, 2.0).sqrt();
        let w0 = 2.0 * std::f32::consts::PI * LOW_FREQ / RATE as f32;
        let (sin, cos) = w0.sin_cos();
        // the shelf slope is 1, so alpha is sin/2 · √2
        let alpha = sin / 2.0 * std::f32::consts::SQRT_2;
        let sq = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos + sq;
        Self {
            b0: a * ((a + 1.0) - (a - 1.0) * cos + sq) / a0,
            b1: 2.0 * a * ((a - 1.0) - (a + 1.0) * cos) / a0,
            b2: a * ((a + 1.0) - (a - 1.0) * cos - sq) / a0,
            a1: -2.0 * ((a - 1.0) + (a + 1.0) * cos) / a0,
            a2: ((a + 1.0) + (a - 1.0) * cos - sq) / a0,
            ..Default::default()
        }
    }

    /// RBJ's coefficients for a peaking filter of linear gain `g`
    /// (floored at −60 dB, as the low shelf's; `A` is the square root of
    /// the linear gain here too).
    fn peaking(g: f32) -> Self {
        let a = g.clamp(0.001, 2.0).sqrt();
        let w0 = 2.0 * std::f32::consts::PI * MID_FREQ / RATE as f32;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * MID_Q);
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: -2.0 * cos / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: -2.0 * cos / a0,
            a2: (1.0 - alpha / a) / a0,
            ..Default::default()
        }
    }

    /// RBJ's coefficients for a high shelf of linear gain `g`
    /// (floored at −60 dB, as the low shelf's; `A` is the square root of
    /// the linear gain here too).
    fn high_shelf(g: f32) -> Self {
        let a = g.clamp(0.001, 2.0).sqrt();
        let w0 = 2.0 * std::f32::consts::PI * HIGH_FREQ / RATE as f32;
        let (sin, cos) = w0.sin_cos();
        // the shelf slope is 1, so alpha is sin/2 · √2
        let alpha = sin / 2.0 * std::f32::consts::SQRT_2;
        let sq = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cos + sq;
        Self {
            b0: a * ((a + 1.0) + (a - 1.0) * cos + sq) / a0,
            b1: -2.0 * a * ((a - 1.0) + (a + 1.0) * cos) / a0,
            b2: a * ((a + 1.0) + (a - 1.0) * cos - sq) / a0,
            a1: 2.0 * ((a - 1.0) - (a + 1.0) * cos) / a0,
            a2: ((a + 1.0) - (a - 1.0) * cos - sq) / a0,
            ..Default::default()
        }
    }

    fn step(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// One deck's 3-band EQ: a chain per channel (low, then mid, then high).
#[derive(Clone, Debug)]
pub struct Eq3 {
    low: [Biquad; 2],
    mid: [Biquad; 2],
    high: [Biquad; 2],
    gains: [f32; 3],
}

impl Default for Eq3 {
    fn default() -> Self {
        Self {
            low: [Biquad::identity(); 2],
            mid: [Biquad::identity(); 2],
            high: [Biquad::identity(); 2],
            gains: [1.0; 3],
        }
    }
}

impl Eq3 {
    /// Set the bands' linear gains (clamped to 0..=2); the coefficients
    /// rebuild only when a gain changed, and the state resets with them
    /// (a gain move never pops from a stale filter state).
    pub fn set_gains(&mut self, gains: [f32; 3]) {
        let gains = gains.map(|g| g.clamp(0.0, 2.0));
        if gains == self.gains {
            return;
        }
        self.gains = gains;
        self.low = [Biquad::low_shelf(gains[0]); 2];
        self.mid = [Biquad::peaking(gains[1]); 2];
        self.high = [Biquad::high_shelf(gains[2]); 2];
    }

    /// Whether the EQ is flat (a passthrough).
    pub fn is_flat(&self) -> bool {
        self.gains == [1.0; 3]
    }

    /// Filter interleaved stereo samples in place (an even count). Flat
    /// is a no-op.
    pub fn process(&mut self, stereo: &mut [f32]) {
        if self.is_flat() {
            return;
        }
        for pair in stereo.as_chunks_mut::<2>().0 {
            pair[0] = self.high[0].step(self.mid[0].step(self.low[0].step(pair[0])));
            pair[1] = self.high[1].step(self.mid[1].step(self.low[1].step(pair[1])));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sine's RMS over whole cycles (the tails settle the filters).
    fn rms_after(eq: &mut Eq3, freq: f32, frames: usize) -> f32 {
        let mut sum = 0.0f64;
        let mut buf = vec![0.0f32; 2048];
        let mut n = 0;
        while n < frames {
            let m = (frames - n).min(1024);
            for i in 0..m {
                let t = (n + i) as f32 / RATE as f32;
                let v = (2.0 * std::f32::consts::PI * freq * t).sin() * 0.5;
                buf[2 * i] = v;
                buf[2 * i + 1] = v;
            }
            eq.process(&mut buf[..2 * m]);
            // skip the first second (the filters' settle)
            if n >= RATE as usize {
                for v in &buf[..2 * m] {
                    sum += (*v as f64) * (*v as f64);
                }
            }
            n += m;
        }
        let count = (frames - RATE as usize).max(1) * 2;
        (sum / count as f64).sqrt() as f32
    }

    #[test]
    fn flat_is_a_bit_exact_passthrough() {
        let mut eq = Eq3::default();
        let mut buf = [0.1, -0.2, 0.3, -0.4, 0.5, -0.5];
        let want = buf;
        eq.process(&mut buf);
        assert_eq!(buf, want);
    }

    #[test]
    fn low_boost_lifts_the_lows_and_leaves_the_highs() {
        let mut eq = Eq3::default();
        eq.set_gains([2.0, 1.0, 1.0]);
        let low = rms_after(&mut eq, 100.0, RATE as usize * 3);
        // +6 dB is a doubling; the shelf's skirt leaves most of it
        assert!(low > 0.5, "low sine after +6 dB low: {low}");
        let mut eq = Eq3::default();
        eq.set_gains([2.0, 1.0, 1.0]);
        let high = rms_after(&mut eq, 8000.0, RATE as usize * 3);
        // the low shelf does not reach 8 kHz
        assert!(
            (high - 0.3535).abs() < 0.02,
            "high sine after low boost: {high}"
        );
    }

    #[test]
    fn low_cut_kills_the_lows() {
        let mut eq = Eq3::default();
        eq.set_gains([0.0, 1.0, 1.0]);
        let low = rms_after(&mut eq, 100.0, RATE as usize * 3);
        assert!(low < 0.05, "low sine after low cut: {low}");
    }

    #[test]
    fn high_boost_lifts_the_highs() {
        let mut eq = Eq3::default();
        eq.set_gains([1.0, 1.0, 2.0]);
        let high = rms_after(&mut eq, 8000.0, RATE as usize * 3);
        assert!(high > 0.5, "high sine after +6 dB high: {high}");
    }

    #[test]
    fn a_boosted_dc_stays_bounded() {
        let mut eq = Eq3::default();
        eq.set_gains([2.0, 2.0, 2.0]);
        let mut buf = vec![1.0f32; 2048];
        for _ in 0..10 {
            // a fresh DC input each pass: re-processing the filter's own
            // output would compound the +6 dB low shelf (2^10), which is
            // the input's gain, not the filter's instability
            buf.fill(1.0);
            eq.process(&mut buf);
            assert!(buf.iter().all(|v| v.abs() < 10.0), "runaway");
        }
        // the low shelf's DC gain is A² = 2.0; the mid and high are 1.0 at DC
        assert!((buf[2047] - 2.0).abs() < 0.1, "DC settles at {}", buf[2047]);
    }
}
