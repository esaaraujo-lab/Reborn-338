//! The pattern editors' randomizer, the shared pure pieces (docs/ui_spec.md section 23.1):
//! the mode, the small generator and a fresh seed. The drum editors' rules are
//! `crate::drum_randomizer`; the panel's window side is `crate::randomizer_panel`.
//!
//! Ported from OpenRB-338 upstream (pingw33n, GPL-3.0), commits 3c5f82b and d36738c,
//! adapted: only the pieces the 808 and 909 panels use.

/// Random makes new values; Alter moves the values the pattern has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Random,
    Alter,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Random => "random",
            Mode::Alter => "alter",
        }
    }

    pub fn from_name(s: &str) -> Option<Mode> {
        match s {
            "random" => Some(Mode::Random),
            "alter" => Some(Mode::Alter),
            _ => None,
        }
    }
}

/// A small random number generator (xorshift64*): enough for musical randomness, no crate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        // splitmix64 of the seed, so near seeds give unrelated streams; never 0
        let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        Self(if z == 0 { 0x9e37_79b9_7f4a_7c15 } else { z })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A number in 0.0..1.0.
    pub(crate) fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A seed for a new roll: the clock (the page's on the web) and a counter.
pub fn fresh_seed() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    #[cfg(not(target_arch = "wasm32"))]
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    #[cfg(target_arch = "wasm32")]
    let t = (js_sys::Date::now() as u64) ^ ((js_sys::Math::random() * 9.0e15) as u64);
    Rng::new(t ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15)).next_u64()
}
