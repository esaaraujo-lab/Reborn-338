//! The Master Rack (Elton, 15/12/2026 22:01): Danubio's (deenbee,
//! OpenRB-338-F38, GPL-3.0) master rack adapted to our mastering suite,
//! not copied module for module. His chain is Trim -> Sub Clean ->
//! 6-band M/S EQ -> Stereo -> Vinyl -> BCSH -> saturation -> bus comp ->
//! limiter -> meter. Ours already had the second half: the F38-BCSH
//! bitcrusher ([`crate::bitcrush`], chunk `BCSH`), the master bus's
//! glue/multiband/saturator/clipper/imager/true-peak limiter and the
//! LUFS/correlation meter ([`crate::mastering`]). Duplicating those
//! would give two saturators, two limiters and two meters fighting, so
//! the rack is the editable front layer we lacked — Trim, Sub Clean
//! (24 dB/oct), the 6-band stereo/mid/side EQ with cuts, stereo
//! width + bass-mono, and the vinyl unit — running before the existing
//! BCSH and master bus, which keep their chunks (`BCSH`/`MBUS`).
//! Rack settings ride in the song's `MRCK` chunk; no chunk = rack off
//! = the song renders byte-identically (the frame does not even enter
//! [`MasterRack::process`], as with the bitcrusher).
//!
//! Presets: his six factory rack presets translated onto rack + master
//! bus ([`factory_presets`]), his twelve EQ-only and nine vinyl-only
//! presets ([`eq_presets`], [`vinyl_presets`]). They are a character
//! axis next to our 38 genre presets (14 embedded + the online
//! library), not replacements: see `docs/master-rack.md` for the
//! overlap analysis and what the translation drops (saturation warmth,
//! compressor knee/parallel mix, auto-release).

use serde::{Deserialize, Serialize};

use crate::mastering::{MasterBusSettings, MasterPreset};

const SR: f64 = 44_100.0;
/// Butterworth Q of the rack cuts/vinyl filters, as tuned (not the
/// exact 1/sqrt(2): changing it would move every preset render).
#[allow(clippy::approx_constant)]
const Q_BUTTER: f64 = 0.7071;
/// Highest frequency an EQ filter is placed at (stability near Nyquist).
const EQ_MAX_HZ: f64 = 19_800.0;
/// Bands of the parametric EQ: low shelf, four bells, high shelf.
pub const EQ_BANDS: usize = 6;

fn finite(x: f32, lo: f32, hi: f32) -> f32 {
    if x.is_finite() { x.clamp(lo, hi) } else { lo }
}
fn db_to_lin(db: f64) -> f64 {
    10.0f64.powf(db / 20.0)
}
fn clean(x: f64) -> f64 {
    if x.abs() < 1e-18 { 0.0 } else { x }
}

/// The Sub Clean infrasonic filter (24 dB/oct high-pass).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubCleanSettings {
    pub enabled: bool,
    /// Cutoff in Hz (20..40, his steps 20/25/30/40).
    pub cutoff_hz: f32,
}
impl Default for SubCleanSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cutoff_hz: 25.0,
        }
    }
}

/// Which signal an EQ band works on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EqTarget {
    #[default]
    Stereo,
    Mid,
    Side,
}

/// One EQ band (0 low shelf, 1..4 bells, 5 high shelf).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EqBand {
    pub enabled: bool,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub target: EqTarget,
}
impl Default for EqBand {
    fn default() -> Self {
        Self {
            enabled: true,
            freq: 1_000.0,
            gain_db: 0.0,
            q: 1.0,
            target: EqTarget::Stereo,
        }
    }
}

/// An EQ cut filter (low cut = high-pass, high cut = low-pass).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutSettings {
    pub enabled: bool,
    pub freq: f32,
    /// 24 dB/oct when true, 12 dB/oct when false.
    pub steep: bool,
}
impl Default for CutSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            freq: 20.0,
            steep: false,
        }
    }
}

/// The 6-band parametric EQ (RBR-EQ1; his ORB-EQ1 renamed, credit kept).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MasterEqSettings {
    pub enabled: bool,
    pub low_cut: CutSettings,
    pub high_cut: CutSettings,
    pub bands: [EqBand; EQ_BANDS],
    pub output_db: f32,
}
impl Default for MasterEqSettings {
    fn default() -> Self {
        let band = |freq: f32, q: f32| EqBand {
            freq,
            q,
            ..EqBand::default()
        };
        Self {
            enabled: true,
            low_cut: CutSettings::default(),
            high_cut: CutSettings {
                freq: 20_000.0,
                ..CutSettings::default()
            },
            bands: [
                band(80.0, 0.71),
                band(250.0, 1.0),
                band(900.0, 1.0),
                band(3_000.0, 1.0),
                band(6_500.0, 1.0),
                band(11_000.0, 0.71),
            ],
            output_db: 0.0,
        }
    }
}

/// Stereo width + bass-mono.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StereoSettings {
    pub enabled: bool,
    pub bass_mono_freq: f32,
    pub bass_mono_enabled: bool,
    /// 0 = mono, 1 = normal, 2 = 200% wide.
    pub width: f32,
}
impl Default for StereoSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            bass_mono_freq: 100.0,
            bass_mono_enabled: true,
            width: 1.0,
        }
    }
}

/// The vinyl cartridge: an EQ voice + how much record noise it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cartridge {
    #[default]
    MovingMagnet,
    MovingCoil,
    Ceramic,
    Shellac,
}
impl Cartridge {
    pub const ALL: [Cartridge; 4] = [
        Cartridge::MovingMagnet,
        Cartridge::MovingCoil,
        Cartridge::Ceramic,
        Cartridge::Shellac,
    ];
    /// (hp_hz, lp_hz, peak_hz, peak_db, peak_q, noise gain)
    fn voice(self) -> (f64, f64, f64, f64, f64, f64) {
        match self {
            Cartridge::MovingMagnet => (25.0, 15_000.0, 2_500.0, 1.5, 0.8, 1.0),
            Cartridge::MovingCoil => (20.0, 19_000.0, 9_000.0, 2.0, 0.7, 0.9),
            Cartridge::Ceramic => (120.0, 7_000.0, 1_500.0, 5.0, 1.2, 1.3),
            Cartridge::Shellac => (300.0, 5_000.0, 1_800.0, 3.0, 1.0, 2.0),
        }
    }
}

/// The vinyl unit (RBR-Vinyl): crackle/hiss/rumble, wow/flutter, wear.
/// Off by default even in a rack that is on. The noise seed is fixed, so
/// a render repeats bit for bit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VinylSettings {
    pub enabled: bool,
    pub cartridge: Cartridge,
    pub crackle: f32,
    pub density: f32,
    pub hiss: f32,
    pub rumble: f32,
    pub wow: f32,
    pub flutter: f32,
    pub wear: f32,
    pub rpm45: bool,
    pub mix: f32,
}
impl Default for VinylSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            cartridge: Cartridge::MovingMagnet,
            crackle: 0.4,
            density: 0.4,
            hiss: 0.25,
            rumble: 0.2,
            wow: 0.35,
            flutter: 0.3,
            wear: 0.2,
            rpm45: false,
            mix: 1.0,
        }
    }
}

/// One pluggable unit of the rack. The trim always runs first; the
/// four units then run in [`PatchSettings::order`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RackUnit {
    SubClean,
    Eq,
    Stereo,
    Vinyl,
}
impl RackUnit {
    /// Every unit, in the default (pre-patch) chain order.
    pub const ALL: [RackUnit; 4] = [
        RackUnit::SubClean,
        RackUnit::Eq,
        RackUnit::Stereo,
        RackUnit::Vinyl,
    ];
}

/// What the patch LFO modulates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LfoTarget {
    /// Input trim, ±depth·12 dB.
    Trim,
    /// Stereo width, ±depth.
    #[default]
    Width,
    /// EQ output gain, ±depth·12 dB.
    EqOutput,
}

/// The patch LFO: a sine, evaluated per sample.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PatchLfo {
    pub enabled: bool,
    pub target: LfoTarget,
    /// Rate in Hz (0.01..=20).
    pub rate_hz: f32,
    /// Depth (0..=1): ±depth·12 dB on Trim/EqOutput, ±depth on Width.
    pub depth: f32,
}
impl Default for PatchLfo {
    fn default() -> Self {
        Self {
            enabled: false,
            target: LfoTarget::Width,
            rate_hz: 1.0,
            depth: 0.5,
        }
    }
}

/// The pluggable patch: the order the four units run in, plus the LFO.
/// The default order with the LFO off is the original fixed chain,
/// bit for bit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PatchSettings {
    /// A permutation of [`RackUnit::ALL`]; anything else sanitizes
    /// back to the default order.
    pub order: [RackUnit; 4],
    pub lfo: PatchLfo,
}
impl Default for PatchSettings {
    fn default() -> Self {
        Self {
            order: RackUnit::ALL,
            lfo: PatchLfo::default(),
        }
    }
}

fn order_is_permutation(order: &[RackUnit; 4]) -> bool {
    RackUnit::ALL.iter().all(|u| order.contains(u))
}

/// The rack's settings: the front layer only. Saturation, bus
/// compression, limiting and metering are the master bus's
/// ([`MasterBusSettings`]); the bitcrusher is the existing BCSH unit.
/// Off by default: a song without an `MRCK` chunk sounds as before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MasterRackSettings {
    pub enabled: bool,
    /// Input trim in dB (-24..+24).
    pub trim_db: f32,
    pub sub_clean: SubCleanSettings,
    pub eq: MasterEqSettings,
    pub stereo: StereoSettings,
    pub vinyl: VinylSettings,
    /// Unit order + LFO. Absent in old `MRCK` bodies: the default
    /// order, LFO off, sounds exactly as the fixed chain did.
    #[serde(default)]
    pub patch: PatchSettings,
    /// The character axis: the [`factory_presets`] index whose
    /// glue/saturation character overlays the master bus (0 = none,
    /// the bypass preset). Persisted in `MRCK` next to the rack (the
    /// style axis rides in `MBUS`), so style, rack and character
    /// survive independently in any choosing order. Absent in old
    /// `MRCK` bodies: 0, no character, sounds exactly as before.
    #[serde(default)]
    pub character: u8,
}
impl Default for MasterRackSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            trim_db: 0.0,
            sub_clean: SubCleanSettings::default(),
            eq: MasterEqSettings::default(),
            stereo: StereoSettings::default(),
            vinyl: VinylSettings::default(),
            patch: PatchSettings::default(),
            character: 0,
        }
    }
}

/// The vinyl unit's nominal audio delay, in engine samples: the wet path
/// reads its delay line 1024 samples back (the wow/flutter wobble moves
/// the tap around that centre, which is the effect itself). The GUI no
/// longer shows the unit, but an old `MRCK` chunk or the `mr16`/`mr17`
/// host parameters can still switch it on, so the plugin declares the
/// delay in its reported latency whenever it can sound.
pub const VINYL_LATENCY: usize = 1024;

/// The rack's audio latency in engine samples: the vinyl wet delay when
/// the rack and the unit are on and the mix lets the wet path sound
/// (`mix > 0`); 0 otherwise (every other unit is zero-latency).
pub fn latency_samples(s: &MasterRackSettings) -> usize {
    if s.enabled && s.vinyl.enabled && s.vinyl.mix > 0.0 {
        VINYL_LATENCY
    } else {
        0
    }
}

impl MasterRackSettings {
    pub fn sanitize(&mut self) {
        self.trim_db = finite(self.trim_db, -24.0, 24.0);
        self.sub_clean.cutoff_hz = finite(self.sub_clean.cutoff_hz, 20.0, 40.0);
        self.eq.low_cut.freq = finite(self.eq.low_cut.freq, 20.0, 400.0);
        self.eq.high_cut.freq = finite(self.eq.high_cut.freq, 3_000.0, 20_000.0);
        for b in &mut self.eq.bands {
            b.freq = finite(b.freq, 20.0, 20_000.0);
            b.gain_db = finite(b.gain_db, -12.0, 12.0);
            b.q = finite(b.q, 0.3, 10.0);
        }
        self.eq.output_db = finite(self.eq.output_db, -12.0, 12.0);
        self.stereo.bass_mono_freq = finite(self.stereo.bass_mono_freq, 60.0, 150.0);
        self.stereo.width = finite(self.stereo.width, 0.0, 2.0);
        let v = &mut self.vinyl;
        for x in [
            &mut v.crackle,
            &mut v.density,
            &mut v.hiss,
            &mut v.rumble,
            &mut v.wow,
            &mut v.flutter,
            &mut v.wear,
            &mut v.mix,
        ] {
            *x = finite(*x, 0.0, 1.0);
        }
        if !order_is_permutation(&self.patch.order) {
            self.patch.order = RackUnit::ALL;
        }
        self.patch.lfo.rate_hz = finite(self.patch.lfo.rate_hz, 0.01, 20.0);
        self.patch.lfo.depth = finite(self.patch.lfo.depth, 0.0, 1.0);
        self.character = self.character.min(FACTORY_PRESET_COUNT as u8 - 1);
    }
}

// ---- host parameters ------------------------------------------------------
//
// The rack's VST parameters, appended after the mastering suite's 417
// host parameters (ids never move): 22 bytes in the mastering pattern
// ([`crate::mastering::ParamCurve`], byte 0..127, switches 0/127).
// Only the headline controls are parameters; band freq/Q/target, EQ
// cuts, the vinyl knobs and the patch order stay in the `MRCK` chunk.

/// The rack's host parameters, in the order the VST3 `SPECS` table
/// lists them: 0 enabled, 1 trim, 2/3 Sub Clean on/cutoff, 4/5 EQ
/// on/output, 6..11 the six band gains, 12..15 stereo on/width/
/// bass-mono on/bass-mono freq, 16/17 vinyl on/mix, 18..21 patch LFO
/// on/target/rate/depth.
pub const MASTER_RACK_PARAMS: usize = 22;

/// The current byte of a rack parameter (for the plugin's
/// `engine_byte`: the host reads the engine's live value back).
pub fn master_rack_param_byte(s: &MasterRackSettings, param: u8) -> u8 {
    use crate::mastering::{ParamCurve, plain_to_byte};
    use ParamCurve::{Linear as Lin, Log, Stepped, Switch};
    let sw = |on: bool| plain_to_byte(if on { 1.0 } else { 0.0 }, Switch);
    match param {
        0 => sw(s.enabled),
        1 => plain_to_byte(
            s.trim_db,
            Lin {
                min: -24.0,
                max: 24.0,
            },
        ),
        2 => sw(s.sub_clean.enabled),
        3 => plain_to_byte(
            s.sub_clean.cutoff_hz,
            Log {
                min: 20.0,
                max: 40.0,
            },
        ),
        4 => sw(s.eq.enabled),
        5 => plain_to_byte(
            s.eq.output_db,
            Lin {
                min: -12.0,
                max: 12.0,
            },
        ),
        6..=11 => plain_to_byte(
            s.eq.bands[(param - 6) as usize].gain_db,
            Lin {
                min: -12.0,
                max: 12.0,
            },
        ),
        12 => sw(s.stereo.enabled),
        13 => plain_to_byte(s.stereo.width, Lin { min: 0.0, max: 2.0 }),
        14 => sw(s.stereo.bass_mono_enabled),
        15 => plain_to_byte(
            s.stereo.bass_mono_freq,
            Log {
                min: 60.0,
                max: 150.0,
            },
        ),
        16 => sw(s.vinyl.enabled),
        17 => plain_to_byte(s.vinyl.mix, Lin { min: 0.0, max: 1.0 }),
        18 => sw(s.patch.lfo.enabled),
        19 => plain_to_byte(
            match s.patch.lfo.target {
                LfoTarget::Trim => 0.0,
                LfoTarget::Width => 1.0,
                LfoTarget::EqOutput => 2.0,
            },
            Stepped { count: 3 },
        ),
        20 => plain_to_byte(
            s.patch.lfo.rate_hz,
            Log {
                min: 0.01,
                max: 20.0,
            },
        ),
        21 => plain_to_byte(s.patch.lfo.depth, Lin { min: 0.0, max: 1.0 }),
        _ => 0,
    }
}

/// Set a rack parameter from a host byte (the plugin's settings-box
/// overlay). A switch is on at any nonzero byte; the LFO target byte
/// is the index (0 Trim, 1 Width, 2 EQ output).
pub fn set_master_rack_param(s: &mut MasterRackSettings, param: u8, byte: u8) {
    use crate::mastering::{ParamCurve, byte_to_plain};
    use ParamCurve::{Linear as Lin, Log, Stepped, Switch};
    let byte = byte.min(127);
    let sw = byte_to_plain(byte, Switch) != 0.0;
    match param {
        0 => s.enabled = sw,
        1 => {
            s.trim_db = byte_to_plain(
                byte,
                Lin {
                    min: -24.0,
                    max: 24.0,
                },
            )
        }
        2 => s.sub_clean.enabled = sw,
        3 => {
            s.sub_clean.cutoff_hz = byte_to_plain(
                byte,
                Log {
                    min: 20.0,
                    max: 40.0,
                },
            )
        }
        4 => s.eq.enabled = sw,
        5 => {
            s.eq.output_db = byte_to_plain(
                byte,
                Lin {
                    min: -12.0,
                    max: 12.0,
                },
            )
        }
        6..=11 => {
            s.eq.bands[(param - 6) as usize].gain_db = byte_to_plain(
                byte,
                Lin {
                    min: -12.0,
                    max: 12.0,
                },
            )
        }
        12 => s.stereo.enabled = sw,
        13 => s.stereo.width = byte_to_plain(byte, Lin { min: 0.0, max: 2.0 }),
        14 => s.stereo.bass_mono_enabled = sw,
        15 => {
            s.stereo.bass_mono_freq = byte_to_plain(
                byte,
                Log {
                    min: 60.0,
                    max: 150.0,
                },
            )
        }
        16 => s.vinyl.enabled = sw,
        17 => s.vinyl.mix = byte_to_plain(byte, Lin { min: 0.0, max: 1.0 }),
        18 => s.patch.lfo.enabled = sw,
        19 => {
            s.patch.lfo.target = match byte_to_plain(byte, Stepped { count: 3 }) as u8 {
                0 => LfoTarget::Trim,
                2 => LfoTarget::EqOutput,
                _ => LfoTarget::Width,
            }
        }
        20 => {
            s.patch.lfo.rate_hz = byte_to_plain(
                byte,
                Log {
                    min: 0.01,
                    max: 20.0,
                },
            )
        }
        21 => s.patch.lfo.depth = byte_to_plain(byte, Lin { min: 0.0, max: 1.0 }),
        _ => {}
    }
}

// ---- DSP ------------------------------------------------------------------

/// One RBJ biquad, f64, direct form I. Coefficients are recomputed when
/// the settings change (the rack compares per block), never per sample.
#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}
impl Biquad {
    fn set(&mut self, b: [f64; 3], a: [f64; 2]) {
        (self.b0, self.b1, self.b2, self.a1, self.a2) = (b[0], b[1], b[2], a[0], a[1]);
    }
    fn identity(&mut self) {
        self.set([1.0, 0.0, 0.0], [0.0, 0.0]);
    }
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = clean(y);
        self.y1
    }
}

fn coeffs(kind: u8, freq: f64, gain_db: f64, q: f64) -> ([f64; 3], [f64; 2]) {
    // kind: 0 lowpass, 1 highpass, 2 peaking, 3 low shelf, 4 high shelf
    let f = freq.clamp(10.0, EQ_MAX_HZ);
    let w = 2.0 * std::f64::consts::PI * f / SR;
    let (sin, cos) = (w.sin(), w.cos());
    let alpha = sin / (2.0 * q.max(0.1));
    let a = db_to_lin(gain_db / 2.0);
    let (b, a0, a1, a2) = match kind {
        0 => (
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            1.0 + alpha,
            -2.0 * cos,
            1.0 - alpha,
        ),
        1 => (
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            1.0 + alpha,
            -2.0 * cos,
            1.0 - alpha,
        ),
        3 => {
            let s = 2.0 * a.sqrt() * alpha;
            (
                [
                    a * ((a + 1.0) - (a - 1.0) * cos + s),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    a * ((a + 1.0) - (a - 1.0) * cos - s),
                ],
                (a + 1.0) + (a - 1.0) * cos + s,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                (a + 1.0) + (a - 1.0) * cos - s,
            )
        }
        4 => {
            let s = 2.0 * a.sqrt() * alpha;
            (
                [
                    a * ((a + 1.0) + (a - 1.0) * cos + s),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                    a * ((a + 1.0) + (a - 1.0) * cos - s),
                ],
                (a + 1.0) - (a - 1.0) * cos + s,
                2.0 * ((a - 1.0) - (a + 1.0) * cos),
                (a + 1.0) - (a - 1.0) * cos - s,
            )
        }
        _ => (
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            1.0 + alpha / a,
            -2.0 * cos,
            1.0 - alpha / a,
        ),
    };
    ([b[0] / a0, b[1] / a0, b[2] / a0], [a1 / a0, a2 / a0])
}

/// The rack's DSP state. No allocation after construction, no locks:
/// it runs in the audio callback (standalone, web worklet, plugin,
/// Live PA sum).
pub struct MasterRack {
    applied: Option<MasterRackSettings>,
    trim: f64,
    sub: [[Biquad; 2]; 2],
    low_cut: [[Biquad; 2]; 2],
    high_cut: [[Biquad; 2]; 2],
    /// Per band: [left/mid, right/side] filter state.
    bands: [[Biquad; 2]; EQ_BANDS],
    bass_lp: Biquad,
    vinyl: Vinyl,
    /// Patch LFO phase in radians; frozen while the LFO is off.
    lfo_phase: f64,
}

impl Default for MasterRack {
    fn default() -> Self {
        Self::new()
    }
}

impl MasterRack {
    pub fn new() -> Self {
        Self {
            applied: None,
            trim: 1.0,
            sub: [[Biquad::default(); 2]; 2],
            low_cut: [[Biquad::default(); 2]; 2],
            high_cut: [[Biquad::default(); 2]; 2],
            bands: [[Biquad::default(); 2]; EQ_BANDS],
            bass_lp: Biquad::default(),
            vinyl: Vinyl::new(),
            lfo_phase: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn apply(&mut self, s: &MasterRackSettings) {
        if self.applied == Some(*s) {
            return;
        }
        self.applied = Some(*s);
        let cut = |filters: &mut [[Biquad; 2]; 2], on: bool, kind: u8, freq: f32, steep: bool| {
            for ch in filters.iter_mut() {
                if on {
                    let (b, a) = coeffs(kind, f64::from(freq), 0.0, Q_BUTTER);
                    ch[0].set(b, a);
                    if steep {
                        ch[1].set(b, a);
                    } else {
                        ch[1].identity();
                    }
                } else {
                    ch[0].identity();
                    ch[1].identity();
                }
            }
        };
        cut(
            &mut self.sub,
            s.sub_clean.enabled,
            1,
            s.sub_clean.cutoff_hz,
            true,
        );
        cut(
            &mut self.low_cut,
            s.eq.enabled && s.eq.low_cut.enabled,
            1,
            s.eq.low_cut.freq,
            s.eq.low_cut.steep,
        );
        cut(
            &mut self.high_cut,
            s.eq.enabled && s.eq.high_cut.enabled,
            0,
            s.eq.high_cut.freq,
            s.eq.high_cut.steep,
        );
        for (i, band) in s.eq.bands.iter().enumerate() {
            let kind = match i {
                0 => 3,
                5 => 4,
                _ => 2,
            };
            let on = s.eq.enabled && band.enabled && band.gain_db != 0.0;
            for f in &mut self.bands[i] {
                if on {
                    let (b, a) = coeffs(
                        kind,
                        f64::from(band.freq),
                        f64::from(band.gain_db),
                        f64::from(band.q),
                    );
                    f.set(b, a);
                } else {
                    f.identity();
                }
            }
        }
        let (b, a) = coeffs(0, f64::from(s.stereo.bass_mono_freq), 0.0, Q_BUTTER);
        self.bass_lp.set(b, a);
        self.vinyl.apply(&s.vinyl);
    }

    fn unit_sub_clean(&mut self, mut x: [f64; 2]) -> [f64; 2] {
        // Identity coefficients when disabled, as before the patch:
        // the samples still pass the filters (and their denormal
        // clean), so the default order stays bit-exact.
        for (ch, sample) in x.iter_mut().enumerate() {
            let y = self.sub[ch][0].process(*sample);
            *sample = self.sub[ch][1].process(y);
        }
        x
    }

    fn unit_eq(&mut self, s: &MasterRackSettings, mut x: [f64; 2], eq_out: f64) -> [f64; 2] {
        for (ch, sample) in x.iter_mut().enumerate() {
            let y = self.low_cut[ch][0].process(*sample);
            let y = self.low_cut[ch][1].process(y);
            let y = self.high_cut[ch][0].process(y);
            *sample = self.high_cut[ch][1].process(y);
        }
        if s.eq.enabled {
            for (i, band) in s.eq.bands.iter().enumerate() {
                if !band.enabled || band.gain_db == 0.0 {
                    continue;
                }
                match band.target {
                    EqTarget::Stereo => {
                        x[0] = self.bands[i][0].process(x[0]);
                        x[1] = self.bands[i][1].process(x[1]);
                    }
                    EqTarget::Mid => {
                        let m = (x[0] + x[1]) / 2.0;
                        let d = self.bands[i][0].process(m) - m;
                        x[0] += d;
                        x[1] += d;
                    }
                    EqTarget::Side => {
                        let side = (x[0] - x[1]) / 2.0;
                        let d = self.bands[i][0].process(side) - side;
                        x[0] += d;
                        x[1] -= d;
                    }
                }
            }
            x[0] *= eq_out;
            x[1] *= eq_out;
        }
        x
    }

    fn unit_stereo(&mut self, s: &MasterRackSettings, x: [f64; 2], width: f64) -> [f64; 2] {
        if !s.stereo.enabled {
            return x;
        }
        let m = (x[0] + x[1]) / 2.0;
        let mut side = (x[0] - x[1]) / 2.0;
        if s.stereo.bass_mono_enabled {
            side -= self.bass_lp.process(side);
        } else {
            self.bass_lp.process(side);
        }
        side *= width;
        [m + side, m - side]
    }

    fn unit_vinyl(&mut self, s: &MasterRackSettings, x: [f64; 2]) -> [f64; 2] {
        if s.vinyl.enabled {
            self.vinyl.process(&s.vinyl, x)
        } else {
            x
        }
    }

    /// Process one stereo block in place. A disabled rack is not
    /// entered by the frame; called directly it is the identity.
    /// Trim first, then the four units in `s.patch.order`; the patch
    /// LFO (sine, per sample) modulates trim/width/EQ output. The
    /// default order with the LFO off is bit-exact vs the old fixed
    /// chain.
    pub fn process(&mut self, s: &MasterRackSettings, l: &mut [f32], r: &mut [f32]) {
        if !s.enabled {
            return;
        }
        self.apply(s);
        // An unsanitized order that is not a permutation falls back
        // to the default instead of running a unit twice.
        let order = if order_is_permutation(&s.patch.order) {
            s.patch.order
        } else {
            RackUnit::ALL
        };
        let lfo = s.patch.lfo;
        let lfo_rate = f64::from(finite(lfo.rate_hz, 0.01, 20.0));
        let lfo_depth = f64::from(finite(lfo.depth, 0.0, 1.0));
        let trim_target = db_to_lin(f64::from(s.trim_db));
        let eq_out = if s.eq.enabled {
            db_to_lin(f64::from(s.eq.output_db))
        } else {
            1.0
        };
        let width = f64::from(s.stereo.width);
        // ~10 ms one-pole on the trim, per sample: block-size independent.
        let k = 1.0 - (-1.0 / (0.010 * SR)).exp();
        for i in 0..l.len().min(r.len()) {
            let lfo_val = if lfo.enabled {
                let v = self.lfo_phase.sin();
                self.lfo_phase += 2.0 * std::f64::consts::PI * lfo_rate / SR;
                if self.lfo_phase >= 2.0 * std::f64::consts::PI {
                    self.lfo_phase -= 2.0 * std::f64::consts::PI;
                }
                v
            } else {
                0.0
            };
            let trim_target = if lfo.enabled && lfo.target == LfoTarget::Trim {
                db_to_lin(f64::from(s.trim_db) + lfo_val * lfo_depth * 12.0)
            } else {
                trim_target
            };
            let eq_out = if lfo.enabled && lfo.target == LfoTarget::EqOutput && s.eq.enabled {
                db_to_lin(f64::from(s.eq.output_db) + lfo_val * lfo_depth * 12.0)
            } else {
                eq_out
            };
            let width = if lfo.enabled && lfo.target == LfoTarget::Width {
                width + lfo_val * lfo_depth
            } else {
                width
            };
            self.trim += (trim_target - self.trim) * k;
            let mut x = [f64::from(l[i]) * self.trim, f64::from(r[i]) * self.trim];
            for unit in order {
                x = match unit {
                    RackUnit::SubClean => self.unit_sub_clean(x),
                    RackUnit::Eq => self.unit_eq(s, x, eq_out),
                    RackUnit::Stereo => self.unit_stereo(s, x, width),
                    RackUnit::Vinyl => self.unit_vinyl(s, x),
                };
            }
            l[i] = clean(x[0]) as f32;
            r[i] = clean(x[1]) as f32;
        }
    }

    /// Interleaved stereo (the Live PA sum, the plugin's buffer).
    pub fn process_interleaved(&mut self, s: &MasterRackSettings, buf: &mut [f32]) {
        if !s.enabled {
            return;
        }
        // Deinterleave into fixed stack chunks: no allocation.
        let mut l = [0.0f32; 512];
        let mut r = [0.0f32; 512];
        for chunk in buf.chunks_mut(1024) {
            let frames = chunk.len() / 2;
            for i in 0..frames {
                l[i] = chunk[2 * i];
                r[i] = chunk[2 * i + 1];
            }
            self.process(s, &mut l[..frames], &mut r[..frames]);
            for i in 0..frames {
                chunk[2 * i] = l[i];
                chunk[2 * i + 1] = r[i];
            }
        }
    }
}

/// The vinyl unit's state: a modulated delay (wow/flutter), the
/// cartridge voice, and seeded record noise.
struct Vinyl {
    // Boxed: 64 KiB inline overflowed the 1 MB Windows main-thread
    // stack in the plugin validators (engine built on the stack).
    delay: Box<[[f64; 4096]; 2]>,
    write: usize,
    phase: f64,
    rng: u64,
    crackle_env: f64,
    hiss_lp: [Biquad; 2],
    rumble_lp: Biquad,
    voice: [[Biquad; 3]; 2],
    applied: Option<VinylSettings>,
}
impl Vinyl {
    fn new() -> Self {
        Self {
            delay: Box::new([[0.0; 4096]; 2]),
            write: 0,
            phase: 0.0,
            rng: 0x3380_1998_1501_2026,
            crackle_env: 0.0,
            hiss_lp: [Biquad::default(); 2],
            rumble_lp: Biquad::default(),
            voice: [[Biquad::default(); 3]; 2],
            applied: None,
        }
    }
    fn apply(&mut self, s: &VinylSettings) {
        if self.applied == Some(*s) {
            return;
        }
        self.applied = Some(*s);
        let (hp, lp, peak, peak_db, peak_q, _) = s.cartridge.voice();
        // Wear closes the top: the cartridge LP slides down with it.
        let lp = lp * (1.0 - 0.6 * f64::from(s.wear));
        for ch in 0..2 {
            let (b, a) = coeffs(1, hp, 0.0, Q_BUTTER);
            self.voice[ch][0].set(b, a);
            let (b, a) = coeffs(2, peak, peak_db, peak_q);
            self.voice[ch][1].set(b, a);
            let (b, a) = coeffs(0, lp, 0.0, Q_BUTTER);
            self.voice[ch][2].set(b, a);
            let (b, a) = coeffs(0, 6_000.0, 0.0, Q_BUTTER);
            self.hiss_lp[ch].set(b, a);
        }
        let (b, a) = coeffs(0, 60.0, 0.0, Q_BUTTER);
        self.rumble_lp.set(b, a);
    }
    fn noise(&mut self) -> f64 {
        // xorshift64*: fixed seed, a render repeats bit for bit.
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (v >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
    fn process(&mut self, s: &VinylSettings, x: [f64; 2]) -> [f64; 2] {
        let (_, _, _, _, _, noise_gain) = s.cartridge.voice();
        let wear = f64::from(s.wear);
        // Wow: once per turn; flutter: 6.2 + 10.7 Hz. Depth on his
        // 1.5-power curve (wow to ~1.2%, flutter to ~0.6% pitch).
        let rpm = if s.rpm45 { 45.0 } else { 33.333 };
        self.phase += 2.0 * std::f64::consts::PI * (rpm / 60.0) / SR;
        let t = self.phase / (2.0 * std::f64::consts::PI) * (60.0 / rpm);
        let wow = f64::from(s.wow).powf(1.5) * 0.012 * self.phase.sin();
        let flutter = f64::from(s.flutter).powf(1.5)
            * 0.006
            * ((2.0 * std::f64::consts::PI * 6.2 * t).sin()
                + (2.0 * std::f64::consts::PI * 10.7 * t).sin())
            / 2.0;
        // Base delay VINYL_LATENCY samples; the pitch wobble moves the read tap.
        let depth = VINYL_LATENCY as f64 * (wow + flutter) * 8.0;
        let read = VINYL_LATENCY as f64 + depth;
        let mut wet = [0.0; 2];
        for ch in 0..2 {
            self.delay[ch][self.write] = x[ch];
            let pos = self.write as f64 - read;
            let i0 = pos.floor();
            let frac = pos - i0;
            let idx = |k: f64| ((k as i64).rem_euclid(4096)) as usize;
            let a = self.delay[ch][idx(i0)];
            let b = self.delay[ch][idx(i0 + 1.0)];
            let mut y = a + (b - a) * frac;
            for f in &mut self.voice[ch] {
                y = f.process(y);
            }
            wet[ch] = y;
        }
        self.write = (self.write + 1) % 4096;
        // Record noise, added to the wet path.
        let density = 2.0 + f64::from(s.density) * 118.0; // crackles/second
        if self.noise() > 1.0 - 2.0 * density / SR {
            self.crackle_env = 1.0;
        }
        self.crackle_env *= 0.92;
        let crackle_noise = self.noise();
        let crackle = self.crackle_env * crackle_noise * f64::from(s.crackle) * 0.25;
        let rumble_noise = self.noise();
        let rumble = self.rumble_lp.process(rumble_noise) * f64::from(s.rumble) * 0.5;
        for (ch, sample) in wet.iter_mut().enumerate() {
            let hiss_noise = self.noise();
            let hiss =
                self.hiss_lp[ch].process(hiss_noise) * f64::from(s.hiss) * 0.02 * (1.0 + wear);
            *sample += (crackle + hiss + rumble) * noise_gain * (1.0 + 0.5 * wear);
        }
        let mix = f64::from(s.mix);
        if mix == 1.0 {
            wet
        } else if mix == 0.0 {
            x
        } else {
            [
                x[0] * (1.0 - mix) + wet[0] * mix,
                x[1] * (1.0 - mix) + wet[1] * mix,
            ]
        }
    }
}

// ---- presets --------------------------------------------------------------

/// A factory rack preset: the rack layer plus the master-bus layer it
/// was translated onto (his saturation/comp/limiter live there).
#[derive(Clone, Debug, PartialEq)]
pub struct RackPreset {
    pub name: &'static str,
    pub description: &'static str,
    pub rack: MasterRackSettings,
    pub bus: MasterBusSettings,
}

fn band(s: &mut MasterRackSettings, i: usize, freq: f32, gain_db: f32, q: f32) {
    let b = &mut s.eq.bands[i];
    b.enabled = true;
    b.freq = freq;
    b.gain_db = gain_db;
    b.q = q;
}

/// The master bus as his rack's back half: glue = his VCA comp (knee,
/// parallel mix and auto-release have no counterpart; auto-release
/// becomes 250 ms), saturator = his tape (warmth dropped, drive read
/// as dB), limiter input = his boost, ceilings = his ceiling. Our
/// multiband/clipper/EQ/imager bypass: his chain has none, the rack
/// EQ/stereo already did that work.
#[allow(clippy::too_many_arguments)]
fn bus_back(
    thr: f32,
    ratio: f32,
    attack: f32,
    release: f32,
    makeup: f32,
    sat_drive: f32,
    sat_mix: f32,
    boost: f32,
    ceiling: f32,
) -> MasterBusSettings {
    MasterBusSettings {
        enabled: true,
        preset: MasterPreset::None,
        eq_bypass: true,
        mb_bypass: true,
        clip_bypass: true,
        img_bypass: true,
        glue_threshold_db: thr,
        glue_ratio: ratio,
        glue_attack_ms: attack,
        glue_release_ms: if release < 0.0 { 250.0 } else { release },
        glue_makeup_db: makeup,
        sat_drive_db: sat_drive,
        sat_mix,
        lim_input_db: boost,
        lim_ceiling_club_db: ceiling,
        lim_ceiling_stream_db: ceiling,
        ..MasterBusSettings::default()
    }
}

fn on(f: impl FnOnce(&mut MasterRackSettings)) -> MasterRackSettings {
    let mut s = MasterRackSettings {
        enabled: true,
        ..MasterRackSettings::default()
    };
    f(&mut s);
    s
}

/// How many [`factory_presets`] there are (bypass + twelve): the
/// valid range of [`MasterRackSettings::character`] is
/// `0..FACTORY_PRESET_COUNT`, and `sanitize` clamps to it without
/// building the list. A test pins this to the list's real length.
pub const FACTORY_PRESET_COUNT: usize = 13;

/// His six factory presets (+ bypass), translated. Credit: Danubio
/// (deenbee), GPL-3.0. They add a character axis to our 38 genre
/// presets; the overlap analysis is in `docs/master-rack.md`. Each
/// preset's rack carries its own index in `character`, so applying
/// one records the character axis with the rack.
pub fn factory_presets() -> Vec<RackPreset> {
    let mut presets = vec![
        RackPreset {
            name: "Default (Bypass: classic ReBirth)",
            description: "No processing: the 1998 ReBirth sound, bit for bit.",
            rack: MasterRackSettings::default(),
            bus: MasterBusSettings::default(),
        },
        RackPreset {
            name: "Console Glue (TG style)",
            description: "Broad shelves, warm console saturation, slow bus compression.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 25.0;
                band(s, 0, 100.0, 2.0, 0.6);
                band(s, 2, 1_200.0, -0.8, 0.8);
                band(s, 5, 10_000.0, 2.0, 0.6);
            }),
            bus: bus_back(-10.0, 2.0, 30.0, -1.0, 1.5, 3.5, 0.5, 1.0, -0.3),
        },
        RackPreset {
            name: "Acid Club Punch",
            description: "Solid sub bass, 303 presence, fast VCA glue, +3 dB into the limiter.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 25.0;
                band(s, 0, 80.0, 3.0, 0.71);
                band(s, 1, 320.0, -1.5, 0.9);
                band(s, 3, 3_000.0, 2.5, 0.9);
                band(s, 5, 11_000.0, 3.0, 0.71);
                s.stereo.width = 1.15;
            }),
            bus: bus_back(-14.0, 4.0, 10.0, 150.0, 3.0, 3.0, 0.6, 3.0, -0.3),
        },
        RackPreset {
            name: "90s Warehouse Rave",
            description: "Heavy tape drive, hard bass punch, stereo width 125%.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 30.0;
                band(s, 0, 60.0, 4.0, 0.71);
                band(s, 1, 400.0, -2.0, 0.9);
                band(s, 3, 2_500.0, 1.5, 0.9);
                band(s, 5, 10_000.0, 2.0, 0.71);
                s.stereo.width = 1.25;
            }),
            bus: bus_back(-16.0, 4.0, 3.0, 200.0, 4.0, 5.0, 0.75, 4.0, -0.3),
        },
        RackPreset {
            name: "Wide & Loud (Club)",
            description: "Mid/side EQ: tight center, open sides; bass mono at 120 Hz.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 30.0;
                band(s, 1, 250.0, -1.0, 1.0);
                s.eq.bands[1].target = EqTarget::Mid;
                band(s, 3, 5_000.0, 2.5, 0.8);
                s.eq.bands[3].target = EqTarget::Side;
                band(s, 5, 12_000.0, 2.0, 0.71);
                s.stereo.width = 1.3;
                s.stereo.bass_mono_freq = 120.0;
            }),
            bus: bus_back(-12.0, 3.0, 8.0, -1.0, 2.5, 2.5, 1.0, 5.0, -0.3),
        },
        RackPreset {
            name: "Clean & Transparent Master",
            description: "Sub clean, 1.5:1 compression, light shelves, transparent maximizer.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 30.0;
                band(s, 0, 80.0, 1.0, 0.71);
                band(s, 5, 12_000.0, 1.5, 0.71);
                s.stereo.width = 1.05;
            }),
            bus: bus_back(-10.0, 1.5, 30.0, -1.0, 1.5, 1.0, 0.3, 1.5, -0.3),
        },
        RackPreset {
            name: "Warm Analog Tape",
            description: "Deep warmth, softened 303 resonances, smooth glue.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 25.0;
                band(s, 0, 80.0, 2.0, 0.71);
                band(s, 3, 3_200.0, -1.0, 0.9);
                band(s, 5, 10_000.0, 1.0, 0.71);
            }),
            bus: bus_back(-12.0, 2.0, 10.0, 300.0, 2.5, 4.5, 0.85, 2.0, -0.2),
        },
        // Crossed with the famous mastering suites (Elton, 16/12/2026):
        // character concepts adapted with our own values, nothing copied
        // from Ozone/FabFilter/Waves/T-RackS/bx/LANDR presets.
        RackPreset {
            name: "Transparente Cirúrgico (estilo Ozone)",
            description: "Cortes precisos, sem cor: sub limpo, presença contida, teto streaming.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 28.0;
                band(s, 1, 250.0, -1.0, 1.2);
                band(s, 3, 3_500.0, 0.8, 1.0);
                band(s, 5, 12_000.0, 1.0, 0.71);
                s.stereo.width = 1.02;
            }),
            bus: bus_back(-12.0, 1.8, 20.0, 200.0, 1.0, 0.5, 0.2, 2.0, -1.0),
        },
        RackPreset {
            name: "EQ Dinâmico Suave (estilo FabFilter)",
            description: "Bandas estreitas só onde dói: ressonância do 303 domada sem apagar.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 25.0;
                band(s, 2, 900.0, -1.5, 2.0);
                band(s, 3, 2_800.0, -2.0, 2.5);
                band(s, 4, 6_000.0, 1.0, 1.5);
            }),
            bus: bus_back(-11.0, 2.0, 15.0, 180.0, 1.5, 1.0, 0.3, 2.5, -0.5),
        },
        RackPreset {
            name: "Cola de Console (estilo SSL/Waves)",
            description: "Bus comp lento colando tudo, grave redondo, agudo macio.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 25.0;
                band(s, 0, 90.0, 2.5, 0.6);
                band(s, 5, 9_000.0, 1.5, 0.6);
                s.stereo.width = 1.08;
            }),
            bus: bus_back(-13.0, 2.5, 30.0, 300.0, 2.5, 2.5, 0.5, 2.0, -0.3),
        },
        RackPreset {
            name: "Fita e Válvula (estilo T-RackS)",
            description: "Saturação quente, médios cheios, topo arredondado.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 24.0;
                band(s, 0, 70.0, 2.0, 0.71);
                band(s, 2, 700.0, 1.0, 0.8);
                band(s, 5, 10_000.0, -1.0, 0.71);
            }),
            bus: bus_back(-12.0, 2.0, 12.0, 280.0, 2.0, 5.0, 0.8, 2.0, -0.3),
        },
        RackPreset {
            name: "Grave Mono Club (estilo bx_masterdesk)",
            description: "Grave mono até 130 Hz, lados abertos, punch de pista.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 30.0;
                band(s, 0, 60.0, 3.0, 0.71);
                band(s, 3, 4_500.0, 1.5, 0.8);
                s.eq.bands[3].target = EqTarget::Side;
                s.stereo.width = 1.2;
                s.stereo.bass_mono_freq = 130.0;
            }),
            bus: bus_back(-14.0, 3.0, 8.0, 160.0, 3.0, 2.0, 0.5, 4.0, -0.3),
        },
        RackPreset {
            name: "Alto Streaming (estilo LANDR)",
            description: "Alto e brilhante com teto -1 dBTP para streaming.",
            rack: on(|s| {
                s.sub_clean.cutoff_hz = 30.0;
                band(s, 0, 80.0, 2.0, 0.71);
                band(s, 3, 3_000.0, 1.5, 0.9);
                band(s, 5, 11_000.0, 2.5, 0.71);
                s.stereo.width = 1.15;
            }),
            bus: bus_back(-15.0, 3.0, 6.0, 140.0, 3.5, 2.0, 0.5, 5.0, -1.0),
        },
    ];
    for (i, preset) in presets.iter_mut().enumerate() {
        preset.rack.character = i as u8;
    }
    presets
}

/// The character overlay: `style` keeps its identity — enabled,
/// preset, EQ, multiband, clipper, imager and the limiter's target/
/// release/true-peak — and takes the character's glue and saturation
/// wholesale. One limiter serves both: its input drive is the louder
/// of the two (`max`), each ceiling the safer of the two (`min` per
/// destination, so the style's ceiling is never raised), and
/// glue/saturation/limiter all sound (`bypass = false`).
fn overlay_character(style: MasterBusSettings, character: MasterBusSettings) -> MasterBusSettings {
    MasterBusSettings {
        glue_threshold_db: character.glue_threshold_db,
        glue_ratio: character.glue_ratio,
        glue_attack_ms: character.glue_attack_ms,
        glue_release_ms: character.glue_release_ms,
        glue_makeup_db: character.glue_makeup_db,
        glue_bypass: false,
        sat_drive_db: character.sat_drive_db,
        sat_mix: character.sat_mix,
        sat_bypass: false,
        lim_input_db: style.lim_input_db.max(character.lim_input_db),
        lim_ceiling_club_db: style.lim_ceiling_club_db.min(character.lim_ceiling_club_db),
        lim_ceiling_stream_db: style
            .lim_ceiling_stream_db
            .min(character.lim_ceiling_stream_db),
        lim_bypass: false,
        ..style
    }
}

/// Applies factory preset `index` (clamped to the list) over the
/// current rack + bus: the three axes — style (`MBUS`), rack and
/// character (`MRCK`) — interconnect instead of overwriting.
///
/// - Bypass (index 0) zeroes rack and character; the bus survives untouched when `preserve_style`,
///   else it returns to default.
/// - A normal preset replaces the rack (its `character` records the index). With `preserve_style`
///   the bus keeps the style's eq/multiband/clipper/imager/preset/enabled and receives the
///   character's glue + saturation overlay (see `overlay_character`); without it the bus becomes
///   the preset's own bus, the historic behavior when no style is chosen.
///
/// The incoming `rack` is replaced either way; it is taken so call
/// sites read as a transition of the pair.
pub fn apply_factory_preset(
    _rack: MasterRackSettings,
    bus: MasterBusSettings,
    index: usize,
    preserve_style: bool,
) -> (MasterRackSettings, MasterBusSettings) {
    let presets = factory_presets();
    let preset = &presets[index.min(presets.len() - 1)];
    if preset.rack.character == 0 {
        let bus = if preserve_style {
            bus
        } else {
            MasterBusSettings::default()
        };
        return (MasterRackSettings::default(), bus);
    }
    let bus = if preserve_style {
        overlay_character(bus, preset.bus)
    } else {
        preset.bus
    };
    (preset.rack, bus)
}

/// Re-applies the rack's recorded character over a bus that just
/// changed underneath it (a new style preset, embedded or online):
/// the character's glue/saturation survive the style change. With
/// `preserve_style` the new bus keeps its identity under the overlay
/// (see `overlay_character`); without it — the style was switched
/// off while a character is active — the bus becomes the character's
/// own bus. No character (0, or out of range before `sanitize`):
/// the bus passes through when preserving, default otherwise.
pub fn reapply_character(
    rack: MasterRackSettings,
    bus: MasterBusSettings,
    preserve_style: bool,
) -> MasterBusSettings {
    let presets = factory_presets();
    match presets.get(usize::from(rack.character)) {
        Some(preset) if rack.character != 0 => {
            if preserve_style {
                overlay_character(bus, preset.bus)
            } else {
                preset.bus
            }
        }
        _ if preserve_style => bus,
        _ => MasterBusSettings::default(),
    }
}

/// An EQ-only factory preset (his twelve): replaces the rack EQ,
/// leaves the rest of the rack as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct EqPreset {
    pub name: &'static str,
    pub description: &'static str,
    pub eq: MasterEqSettings,
}

fn eq_with(f: impl FnOnce(&mut MasterEqSettings)) -> MasterEqSettings {
    let mut eq = MasterEqSettings::default();
    f(&mut eq);
    eq
}
fn eq_band(eq: &mut MasterEqSettings, i: usize, freq: f32, gain_db: f32, q: f32) {
    let b = &mut eq.bands[i];
    b.enabled = true;
    b.freq = freq;
    b.gain_db = gain_db;
    b.q = q;
}
fn eq_cut(cut: &mut CutSettings, freq: f32, steep: bool) {
    cut.enabled = true;
    cut.freq = freq;
    cut.steep = steep;
}

pub fn eq_presets() -> Vec<EqPreset> {
    vec![
        EqPreset {
            name: "Flat",
            description: "Every band at 0 dB, no cuts.",
            eq: MasterEqSettings::default(),
        },
        EqPreset {
            name: "Smile (Loudness)",
            description: "Lows and highs up, a wide dip in the mids.",
            eq: eq_with(|eq| {
                eq_band(eq, 0, 80.0, 3.5, 0.71);
                eq_band(eq, 2, 900.0, -2.0, 0.6);
                eq_band(eq, 5, 10_000.0, 3.5, 0.71);
            }),
        },
        EqPreset {
            name: "Warm Low End",
            description: "A round bottom, less boxiness, softer top.",
            eq: eq_with(|eq| {
                eq_band(eq, 0, 90.0, 2.5, 0.71);
                eq_band(eq, 1, 250.0, -1.5, 1.0);
                eq_band(eq, 5, 11_000.0, -1.0, 0.71);
            }),
        },
        EqPreset {
            name: "Air & Sparkle",
            description: "Open top end, the sub rumble cut.",
            eq: eq_with(|eq| {
                eq_cut(&mut eq.low_cut, 30.0, false);
                eq_band(eq, 4, 4_500.0, 1.0, 0.9);
                eq_band(eq, 5, 12_000.0, 3.0, 0.71);
            }),
        },
        EqPreset {
            name: "Acid Bite (303)",
            description: "The 303's squelch forward: upper mids up, low mids down.",
            eq: eq_with(|eq| {
                eq_band(eq, 0, 80.0, 1.0, 0.71);
                eq_band(eq, 1, 300.0, -2.0, 1.0);
                eq_band(eq, 2, 1_200.0, 2.5, 1.2);
                eq_band(eq, 3, 3_200.0, 2.0, 1.4);
            }),
        },
        EqPreset {
            name: "808 Sub Boom",
            description: "Deep sub, a clean low end, the mud taken out.",
            eq: eq_with(|eq| {
                eq_cut(&mut eq.low_cut, 25.0, true);
                eq_band(eq, 0, 60.0, 3.5, 0.71);
                eq_band(eq, 1, 200.0, -2.0, 1.2);
            }),
        },
        EqPreset {
            name: "909 Punch",
            description: "Kick weight and click, less cardboard.",
            eq: eq_with(|eq| {
                eq_band(eq, 1, 100.0, 2.0, 1.4);
                eq_band(eq, 2, 450.0, -2.0, 1.0);
                eq_band(eq, 4, 3_500.0, 2.5, 1.2);
            }),
        },
        EqPreset {
            name: "Mud Cleanup",
            description: "Low mids cut, the infrasonics gone.",
            eq: eq_with(|eq| {
                eq_cut(&mut eq.low_cut, 35.0, false);
                eq_band(eq, 1, 300.0, -3.0, 0.9);
                eq_band(eq, 2, 600.0, -1.5, 1.2);
            }),
        },
        EqPreset {
            name: "Wide Top (Mid/Side)",
            description: "The sides brighter, the bass of the sides down (mono low end).",
            eq: eq_with(|eq| {
                eq_band(eq, 0, 120.0, -3.0, 0.71);
                eq.bands[0].target = EqTarget::Side;
                eq_band(eq, 4, 6_500.0, 2.5, 0.8);
                eq.bands[4].target = EqTarget::Side;
                eq_band(eq, 5, 12_000.0, 2.0, 0.71);
                eq.bands[5].target = EqTarget::Side;
            }),
        },
        EqPreset {
            name: "Dark Tape",
            description: "Rolled-off highs, a little body.",
            eq: eq_with(|eq| {
                eq_band(eq, 0, 100.0, 1.5, 0.71);
                eq_band(eq, 3, 2_500.0, -1.0, 1.0);
                eq_band(eq, 5, 8_000.0, -4.0, 0.71);
            }),
        },
        EqPreset {
            name: "Lo-Fi Radio",
            description: "A narrow band with a nasal peak.",
            eq: eq_with(|eq| {
                eq_cut(&mut eq.low_cut, 300.0, true);
                eq_cut(&mut eq.high_cut, 4_000.0, true);
                eq_band(eq, 2, 1_500.0, 4.0, 1.0);
            }),
        },
        EqPreset {
            name: "Telephone",
            description: "The phone line's band, 400 Hz to 3.4 kHz.",
            eq: eq_with(|eq| {
                eq_cut(&mut eq.low_cut, 400.0, true);
                eq_cut(&mut eq.high_cut, 3_400.0, true);
                eq_band(eq, 3, 1_800.0, 6.0, 1.0);
            }),
        },
    ]
}

/// A vinyl-only factory preset (his nine).
#[derive(Clone, Debug, PartialEq)]
pub struct VinylPreset {
    pub name: &'static str,
    pub description: &'static str,
    pub vinyl: VinylSettings,
}

fn vinyl(cartridge: Cartridge, knobs: [f32; 7], rpm45: bool) -> VinylSettings {
    let [crackle, density, hiss, rumble, wow, flutter, wear] = knobs;
    VinylSettings {
        enabled: true,
        cartridge,
        crackle,
        density,
        hiss,
        rumble,
        wow,
        flutter,
        wear,
        rpm45,
        mix: 1.0,
    }
}

pub fn vinyl_presets() -> Vec<VinylPreset> {
    use Cartridge::*;
    vec![
        VinylPreset {
            name: "Default",
            description: "A played record on a good deck.",
            vinyl: VinylSettings {
                enabled: true,
                ..VinylSettings::default()
            },
        },
        VinylPreset {
            name: "Clean Pressing",
            description: "A new record: a few ticks, almost no hiss.",
            vinyl: vinyl(MovingCoil, [0.1, 0.2, 0.1, 0.05, 0.1, 0.1, 0.0], false),
        },
        VinylPreset {
            name: "Dusty Crate",
            description: "A thrift-shop find: steady crackle and some hiss.",
            vinyl: vinyl(MovingMagnet, [0.55, 0.5, 0.3, 0.2, 0.3, 0.25, 0.35], false),
        },
        VinylPreset {
            name: "Lo-Fi Beats",
            description: "Warm, wobbly and soft on top.",
            vinyl: vinyl(
                MovingMagnet,
                [0.6, 0.35, 0.35, 0.25, 0.45, 0.35, 0.5],
                false,
            ),
        },
        VinylPreset {
            name: "Warped Record",
            description: "A record left in the sun: the pitch sways every turn.",
            vinyl: vinyl(MovingMagnet, [0.4, 0.4, 0.25, 0.3, 0.9, 0.4, 0.4], false),
        },
        VinylPreset {
            name: "Portable Player",
            description: "A ceramic cartridge in a suitcase player at 45.",
            vinyl: vinyl(Ceramic, [0.5, 0.5, 0.4, 0.35, 0.5, 0.55, 0.45], true),
        },
        VinylPreset {
            name: "Shellac 78",
            description: "An old shellac disc: a narrow band and a lot of surface noise.",
            vinyl: vinyl(Shellac, [0.8, 0.7, 0.7, 0.3, 0.35, 0.35, 0.6], true),
        },
        VinylPreset {
            name: "Worn Out",
            description: "Played a thousand times: crackle everywhere, the highs gone.",
            vinyl: vinyl(MovingMagnet, [0.9, 0.85, 0.6, 0.4, 0.4, 0.4, 1.0], false),
        },
        VinylPreset {
            name: "Crackle Only",
            description: "Just the crackle: no hiss, rumble or pitch movement.",
            vinyl: vinyl(MovingCoil, [0.7, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], false),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f64, n: usize, amp: f32) -> Vec<f32> {
        (0..n)
            .map(|i| amp * (2.0 * std::f64::consts::PI * freq * i as f64 / SR).sin() as f32)
            .collect()
    }
    fn rms(x: &[f32]) -> f64 {
        (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
    }

    #[test]
    fn off_is_bit_exact() {
        let s = MasterRackSettings::default();
        let (mut l, mut r) = (sine(440.0, 4096, 0.5), sine(220.0, 4096, 0.25));
        let (l0, r0) = (l.clone(), r.clone());
        MasterRack::new().process(&s, &mut l, &mut r);
        assert_eq!(l, l0);
        assert_eq!(r, r0);
    }

    #[test]
    fn sub_clean_kills_infrasonics_keeps_bass() {
        let s = on(|s| {
            s.eq.enabled = false;
            s.stereo.enabled = false;
        });
        for (freq, max_ratio) in [(10.0, 0.05), (100.0, 1.05)] {
            let mut l = sine(freq, 44_100, 0.5);
            let mut r = l.clone();
            let before = rms(&l[22_050..]);
            MasterRack::new().process(&s, &mut l, &mut r);
            let ratio = rms(&l[22_050..]) / before;
            assert!(ratio < max_ratio, "{freq} Hz ratio {ratio}");
            if freq == 100.0 {
                assert!(ratio > 0.9, "100 Hz kept: {ratio}");
            }
        }
    }

    #[test]
    fn side_band_leaves_mono_alone() {
        let s = on(|s| {
            s.sub_clean.enabled = false;
            s.stereo.enabled = false;
            band(s, 5, 12_000.0, 6.0, 0.71);
            s.eq.bands[5].target = EqTarget::Side;
        });
        let mut l = sine(8_000.0, 8192, 0.4);
        let mut r = l.clone();
        let before = rms(&l[4096..]);
        MasterRack::new().process(&s, &mut l, &mut r);
        assert!((rms(&l[4096..]) / before - 1.0).abs() < 0.01);
    }

    #[test]
    fn width_zero_is_mono_and_bass_mono_centers_sub() {
        let s = on(|s| {
            s.sub_clean.enabled = false;
            s.eq.enabled = false;
            s.stereo.width = 0.0;
        });
        let (mut l, mut r) = (sine(440.0, 4096, 0.5), sine(440.0, 4096, -0.5));
        MasterRack::new().process(&s, &mut l, &mut r);
        assert!(l.iter().zip(&r).all(|(a, b)| a == b));
    }

    #[test]
    fn vinyl_is_deterministic_and_adds_crackle() {
        let s = on(|s| {
            s.sub_clean.enabled = false;
            s.eq.enabled = false;
            s.stereo.enabled = false;
            s.vinyl = vinyl_presets().pop().unwrap().vinyl; // Crackle Only
        });
        let run = || {
            let (mut l, mut r) = (vec![0.0f32; 44_100], vec![0.0f32; 44_100]);
            MasterRack::new().process(&s, &mut l, &mut r);
            l
        };
        let (a, b) = (run(), run());
        assert_eq!(a, b, "fixed seed: renders repeat");
        assert!(rms(&a) > 0.001, "crackle over silence: {}", rms(&a));
    }

    #[test]
    fn factory_presets_sanitize_and_differ() {
        let presets = factory_presets();
        // his six + bypass + six crossed with the famous suites
        assert_eq!(presets.len(), 13);
        assert!(!presets[0].rack.enabled && !presets[0].bus.enabled);
        for p in &presets[1..] {
            let mut rack = p.rack;
            rack.sanitize();
            assert_eq!(rack, p.rack, "{}", p.name);
            assert!(p.rack.enabled && p.bus.enabled, "{}", p.name);
            assert!(!p.rack.vinyl.enabled, "vinyl stays opt-in: {}", p.name);
        }
        assert_eq!(eq_presets().len(), 12);
        assert_eq!(vinyl_presets().len(), 9);
        assert_eq!(presets.len(), FACTORY_PRESET_COUNT);
        for (i, p) in presets.iter().enumerate() {
            assert_eq!(usize::from(p.rack.character), i, "{}", p.name);
        }
    }

    #[test]
    fn character_interconnects_with_style_in_both_orders() {
        use crate::mastering::MasterPreset;
        let character = factory_presets()[2].bus; // Acid Club Punch
        // Style first, then the deenbee character over it: the style
        // keeps eq/multiband/clipper/imager/preset/enabled and its
        // ceilings, the character brings glue + saturation.
        let mut style = MasterBusSettings::preset(MasterPreset::HardTechno);
        style.glue_bypass = true;
        style.sat_bypass = true;
        style.lim_bypass = true;
        style.lim_input_db = 1.0;
        let (rack, bus) = apply_factory_preset(MasterRackSettings::default(), style, 2, true);
        assert_eq!(rack, factory_presets()[2].rack);
        assert_eq!(rack.character, 2);
        assert!(bus.enabled);
        assert_eq!(bus.preset, MasterPreset::HardTechno);
        assert_eq!(bus.eq_hpf_hz, style.eq_hpf_hz);
        assert_eq!(bus.eq_peak_gain_db, style.eq_peak_gain_db);
        assert_eq!(bus.eq_shelf_gain_db, style.eq_shelf_gain_db);
        assert_eq!(bus.eq_bypass, style.eq_bypass);
        assert_eq!(bus.mb_ratio, style.mb_ratio);
        assert_eq!(bus.mb_bypass, style.mb_bypass);
        assert_eq!(bus.clip_drive_db, style.clip_drive_db);
        assert_eq!(bus.clip_bypass, style.clip_bypass);
        assert_eq!(bus.img_width, style.img_width);
        assert_eq!(bus.img_bypass, style.img_bypass);
        assert_eq!(bus.glue_threshold_db, character.glue_threshold_db);
        assert_eq!(bus.glue_ratio, character.glue_ratio);
        assert_eq!(bus.glue_attack_ms, character.glue_attack_ms);
        assert_eq!(bus.glue_release_ms, character.glue_release_ms);
        assert_eq!(bus.glue_makeup_db, character.glue_makeup_db);
        assert_eq!(bus.sat_drive_db, character.sat_drive_db);
        assert_eq!(bus.sat_mix, character.sat_mix);
        assert!(!bus.glue_bypass && !bus.sat_bypass && !bus.lim_bypass);
        // One limiter: louder input drive, safer ceiling per target.
        assert_eq!(
            bus.lim_input_db,
            style.lim_input_db.max(character.lim_input_db)
        );
        assert_eq!(
            bus.lim_ceiling_club_db,
            style.lim_ceiling_club_db.min(character.lim_ceiling_club_db)
        );
        assert_eq!(
            bus.lim_ceiling_stream_db,
            style
                .lim_ceiling_stream_db
                .min(character.lim_ceiling_stream_db)
        );
        assert!(bus.lim_ceiling_stream_db < character.lim_ceiling_stream_db);

        // Character first (no style: the historic bus replacement),
        // then a new style with the character re-applied over it.
        let (rack, bus) = apply_factory_preset(
            MasterRackSettings::default(),
            MasterBusSettings::default(),
            2,
            false,
        );
        assert_eq!(bus, character);
        let techno = MasterBusSettings::preset(MasterPreset::Techno);
        let bus = reapply_character(rack, techno, true);
        assert_eq!(bus.preset, MasterPreset::Techno);
        assert_eq!(bus.eq_peak_gain_db, techno.eq_peak_gain_db);
        assert_eq!(bus.mb_ratio, techno.mb_ratio);
        assert_eq!(bus.glue_ratio, character.glue_ratio);
        assert_eq!(bus.sat_drive_db, character.sat_drive_db);
        assert_eq!(bus.lim_input_db, character.lim_input_db);
        assert_eq!(bus.lim_ceiling_club_db, techno.lim_ceiling_club_db);
        assert_eq!(bus.lim_ceiling_stream_db, techno.lim_ceiling_stream_db);
        // Style switched off with a character active: its own bus.
        let none = MasterBusSettings::preset(MasterPreset::None);
        assert_eq!(reapply_character(rack, none, false), character);
        // No character: re-applying is a pass-through / default.
        let plain = MasterRackSettings::default();
        assert_eq!(reapply_character(plain, techno, true), techno);
        assert_eq!(
            reapply_character(plain, techno, false),
            MasterBusSettings::default()
        );

        // Bypass zeroes rack + character and preserves the style;
        // without a style it also defaults the bus.
        let (rack, kept) = apply_factory_preset(rack, bus, 0, true);
        assert_eq!(rack, MasterRackSettings::default());
        assert_eq!(kept, bus);
        let (rack, bus) = apply_factory_preset(rack, bus, 0, false);
        assert_eq!(rack, MasterRackSettings::default());
        assert_eq!(bus, MasterBusSettings::default());
    }

    #[test]
    fn character_persists_and_old_mrck_defaults_to_none() {
        let rack = factory_presets()[2].rack;
        let text = serde_json::to_string(&rack).unwrap();
        let back: MasterRackSettings = serde_json::from_str(&text).unwrap();
        assert_eq!(back, rack);
        assert_eq!(back.character, 2);
        // An old MRCK body has no character field: 0, opens as before.
        let old: MasterRackSettings = serde_json::from_str("{\"enabled\":true}").unwrap();
        assert_eq!(old.character, 0);
        // Out-of-range clamps to the last preset on sanitize.
        let mut wild = rack;
        wild.character = u8::MAX;
        wild.sanitize();
        assert_eq!(usize::from(wild.character), FACTORY_PRESET_COUNT - 1);
    }

    #[test]
    fn patch_default_order_lfo_off_is_bit_exact_golden() {
        // Golden bits captured from the fixed chain before the patch
        // existed: default order + LFO off must not move a sample.
        let s = on(|s| {
            s.trim_db = 3.0;
            band(s, 0, 80.0, 2.0, 0.71);
            band(s, 3, 3_000.0, -1.5, 1.0);
            s.eq.output_db = -2.0;
            s.stereo.width = 1.2;
        });
        assert_eq!(s.patch, PatchSettings::default());
        assert_eq!(s.patch.order, RackUnit::ALL);
        assert!(!s.patch.lfo.enabled);
        let mut l: Vec<f32> = (0..2048)
            .map(|i| {
                0.4 * (2.0 * std::f64::consts::PI * 110.0 * i as f64 / SR).sin() as f32
                    + 0.2 * (2.0 * std::f64::consts::PI * 3_700.0 * i as f64 / SR).sin() as f32
            })
            .collect();
        let mut r: Vec<f32> = (0..2048)
            .map(|i| {
                0.3 * (2.0 * std::f64::consts::PI * 220.0 * i as f64 / SR).cos() as f32
                    - 0.15 * (2.0 * std::f64::consts::PI * 5_100.0 * i as f64 / SR).sin() as f32
            })
            .collect();
        MasterRack::new().process(&s, &mut l, &mut r);
        let golden: [(usize, u32, u32); 7] = [
            (0, 0xbcbc_d962, 0x3e81_de8e),
            (1, 0x3d9c_4605, 0x3e17_4c72),
            (2, 0x3e12_7435, 0x3dc8_f91e),
            (3, 0x3e26_7276, 0x3df7_237f),
            (100, 0x3e91_cbd8, 0xbe47_1885),
            (1000, 0xbf12_b42c, 0x3f38_5fb2),
            (2047, 0x3eba_abe1, 0x3ced_bf8b),
        ];
        for (i, lb, rb) in golden {
            assert_eq!(l[i].to_bits(), lb, "l[{i}]");
            assert_eq!(r[i].to_bits(), rb, "r[{i}]");
        }
    }

    #[test]
    fn patch_order_changes_sound_vinyl_vs_stereo() {
        // Width 0 (mono) last collapses the vinyl noise to mono;
        // vinyl last keeps its per-channel noise stereo.
        let base = on(|s| {
            s.sub_clean.enabled = false;
            s.eq.enabled = false;
            s.stereo.width = 0.0;
            s.vinyl.enabled = true;
        });
        let run = |order: [RackUnit; 4]| {
            let mut s = base;
            s.patch.order = order;
            let (mut l, mut r) = (sine(440.0, 44_100, 0.5), sine(330.0, 44_100, 0.5));
            MasterRack::new().process(&s, &mut l, &mut r);
            (l, r)
        };
        let (la, ra) = run(RackUnit::ALL); // Stereo -> Vinyl
        let (lb, rb) = run([
            RackUnit::SubClean,
            RackUnit::Eq,
            RackUnit::Vinyl,
            RackUnit::Stereo,
        ]);
        assert!(lb.iter().zip(&rb).all(|(a, b)| a == b), "mono last");
        let spread = la
            .iter()
            .zip(&ra)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(spread > 0.001, "vinyl last stays stereo: {spread}");
        let diff = la
            .iter()
            .zip(&lb)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(diff > 0.001, "order changes the sound: {diff}");
    }

    #[test]
    fn patch_lfo_width_modulates_between_halves() {
        // Constant side signal, width 1 +- depth 1 at 1 Hz: the
        // first half (sine positive) is wide, the second narrow.
        let s = on(|s| {
            s.sub_clean.enabled = false;
            s.eq.enabled = false;
            s.stereo.bass_mono_enabled = false;
            s.patch.lfo = PatchLfo {
                enabled: true,
                target: LfoTarget::Width,
                rate_hz: 1.0,
                depth: 1.0,
            };
        });
        let (mut l, mut r) = (vec![0.5f32; 44_100], vec![-0.5f32; 44_100]);
        MasterRack::new().process(&s, &mut l, &mut r);
        let (first, second) = (rms(&l[..22_050]), rms(&l[22_050..]));
        assert!(first > second * 2.0, "width LFO: {first} vs {second}");
        // LFO off: the same signal is constant.
        let mut off = s;
        off.patch.lfo.enabled = false;
        let (mut l, mut r) = (vec![0.5f32; 44_100], vec![-0.5f32; 44_100]);
        MasterRack::new().process(&off, &mut l, &mut r);
        assert!((rms(&l[..22_050]) - rms(&l[22_050..])).abs() < 1e-6);
    }

    #[test]
    fn patch_sanitize_rejects_invalid_permutation() {
        let mut s = MasterRackSettings::default();
        s.patch.order = [
            RackUnit::Eq,
            RackUnit::Eq,
            RackUnit::Stereo,
            RackUnit::Vinyl,
        ];
        s.patch.lfo.rate_hz = 100.0;
        s.patch.lfo.depth = 2.0;
        s.sanitize();
        assert_eq!(s.patch.order, RackUnit::ALL);
        assert_eq!(s.patch.lfo.rate_hz, 20.0);
        assert_eq!(s.patch.lfo.depth, 1.0);
        // A valid permutation survives; out-of-range LFO clamps.
        s.patch.order = [
            RackUnit::Vinyl,
            RackUnit::Stereo,
            RackUnit::Eq,
            RackUnit::SubClean,
        ];
        s.patch.lfo.rate_hz = 0.0;
        s.patch.lfo.depth = -1.0;
        s.sanitize();
        assert_eq!(s.patch.order[0], RackUnit::Vinyl);
        assert_eq!(s.patch.lfo.rate_hz, 0.01);
        assert_eq!(s.patch.lfo.depth, 0.0);
        s.patch.lfo.rate_hz = f32::NAN;
        s.sanitize();
        assert_eq!(s.patch.lfo.rate_hz, 0.01);
        // The patch rides in JSON; an old body without it defaults.
        let parsed: MasterRackSettings = serde_json::from_str(
            "{\"patch\":{\"order\":[\"Vinyl\",\"Stereo\",\"Eq\",\"SubClean\"],\
             \"lfo\":{\"enabled\":true,\"target\":\"Trim\",\"rate_hz\":2.0,\"depth\":0.25}}}",
        )
        .unwrap();
        assert_eq!(parsed.patch.order[0], RackUnit::Vinyl);
        assert_eq!(parsed.patch.lfo.target, LfoTarget::Trim);
        let old: MasterRackSettings = serde_json::from_str("{\"enabled\":true}").unwrap();
        assert_eq!(old.patch, PatchSettings::default());
    }

    #[test]
    fn settings_json_round_trips() {
        let s = factory_presets()[2].rack;
        let text = serde_json::to_string(&s).unwrap();
        let back: MasterRackSettings = serde_json::from_str(&text).unwrap();
        assert_eq!(back, s);
        // An old/partial MRCK body loads with defaults for the rest.
        let partial: MasterRackSettings =
            serde_json::from_str("{\"enabled\":true,\"trim_db\":-3.0}").unwrap();
        assert!(partial.enabled && partial.trim_db == -3.0 && partial.eq.enabled);
    }

    #[test]
    fn param_bytes_round_trip() {
        // byte -> plain -> byte is the identity for every parameter
        // (the mastering pattern), and the defaults are the bytes the
        // plugin's specs carry (switches there as 0/1).
        let d = MasterRackSettings::default();
        let defaults: [u8; MASTER_RACK_PARAMS] = [
            0, 64, 127, 41, 127, 64, 64, 64, 64, 64, 64, 64, 127, 64, 127, 71, 0, 127, 0, 1, 77, 64,
        ];
        for p in 0..MASTER_RACK_PARAMS as u8 {
            assert_eq!(
                master_rack_param_byte(&d, p),
                defaults[p as usize],
                "default {p}"
            );
            let bytes: &[u8] = match p {
                0 | 2 | 4 | 12 | 14 | 16 | 18 => &[0, 127],
                19 => &[0, 1, 2],
                _ => &[],
            };
            let all: Vec<u8> = if bytes.is_empty() {
                (0..=127).collect()
            } else {
                bytes.to_vec()
            };
            for b in all {
                let mut t = d;
                set_master_rack_param(&mut t, p, b);
                assert_eq!(master_rack_param_byte(&t, p), b, "rack param {p} byte {b}");
            }
        }
        // an out-of-range byte clamps, an unknown parameter is a no-op
        let mut t = d;
        set_master_rack_param(&mut t, 1, 255);
        assert_eq!(master_rack_param_byte(&t, 1), 127);
        set_master_rack_param(&mut t, 22, 0);
        assert_eq!(master_rack_param_byte(&t, 22), 0);
    }
}
