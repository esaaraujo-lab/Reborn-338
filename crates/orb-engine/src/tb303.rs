//! The TB-303 (`CTB303Device`, vtable 0x10033FD4, 0xD04 bytes, ctor `sub_10023920`;
//! `docs/initial_investigation.md` section 6).
//!
//! The device keeps the DLL's fields; each field's doc names its offset. The step function
//! (slot 1, 0x100253A0) plays the current pattern on the sequencer's ticks: note-on 0x10023CD4,
//! note-off 0x10023C74. The audio (slot 14, 0x10023F10) runs one of two sound engines, chosen by
//! the song's sound-model byte (`song+0x16D`, tested at 0x10023F2D):
//! - zero, "ReBirth 2.0 sound": `sub_100248C4`, control values once per 64-sample block, the filter
//!   coefficients interpolated between two resonance rows (`sub_10023800`) and ramped every 2
//!   samples;
//! - non-zero, "Vintage": the code inline in 0x10023F10, control values every 4 samples from one
//!   resonance row.
//!
//! Both feed the same per-sample voice: the oscillator, a one-pole pre-filter, the 2-pole
//! resonant low-pass and a DC blocker. The sample loops keep every state in x87 registers or
//! qword locals and store an f32 only at the block end; the output samples and the accent
//! envelope (`+0xCBC`) are the only f32 stores inside the loops.

#[cfg(test)]
mod note_tests;
#[cfg(test)]
mod tests;

use crate::dw303::{Knobs as DwKnobs, Voice as DwVoice, VoiceInput as DwInput};
use crate::frame::{
    Block, BlockContext, ChannelDevice, Gate, GateClock, LiveControl, LiveModTarget, SongDevice,
    ZeroLength, gate_arm,
};

/// Which 303 sound engine plays: the DW-303 circuit model (mo0kid, GPL-3.0;
/// `crate::dw303`, `docs/dw303.md`) is the main engine of both 303s; the
/// ReBirth engine (2.0/Vintage by the song byte) stays selectable for
/// corpus/compatibility renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Engine303 {
    #[default]
    Dw303,
    Rebirth,
}

/// The DW-303 voice and its per-note control state. Not part of the song
/// state: clones start fresh and equality ignores it, as with the process
/// globals.
pub struct DwState {
    voice: Box<DwVoice>,
    note: u8,
    accent: bool,
    slide: bool,
    trigger: bool,
    /// Continuous-velocity accent scaling (1 = binary accent amount).
    vel_accent: f64,
}

impl DwState {
    fn new() -> Self {
        let mut voice = Box::new(DwVoice::new());
        // The engine renders at 44.1 kHz; hosts resample.
        let _ = voice.prepare(44_100.0);
        DwState {
            voice,
            note: 12,
            accent: false,
            slide: false,
            trigger: false,
            vel_accent: 1.0,
        }
    }
    fn reset(&mut self) {
        self.voice.reset();
        self.trigger = false;
    }
}
impl Clone for DwState {
    fn clone(&self) -> Self {
        DwState::new()
    }
}
impl PartialEq for DwState {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl std::fmt::Debug for DwState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DwState")
            .field("note", &self.note)
            .finish_non_exhaustive()
    }
}

/// Output gain after the DW-303 circuit, matching the ReBirth 303 level in
/// the mixer (measured against the ReBirth engine; DW-303's own plug-in
/// uses +18 dB over its calibrated reference level).
const DW_GAIN: f64 = 22.7;
use crate::seq::TrackMut;
use crate::tables::Tables;

/// The parameter block (`+0x30` pattern-mode copy, `+0xC7C` live): controllers 0..8, then the
/// step function's last step at byte 9 and two unused bytes.
pub type Params = [u8; 12];
/// Live/param byte indices.
pub const ENABLED: usize = 0;
pub const PATTERN: usize = 1;
pub const TUNE: usize = 2;
pub const CUTOFF: usize = 3;
pub const RESONANCE: usize = 4;
pub const ENVMOD: usize = 5;
pub const DECAY: usize = 6;
pub const ACCENT: usize = 7;
pub const WAVEFORM: usize = 8;
/// Byte 9 of the live block (`+0xC85`): the last step the step function played.
const LAST_STEP: usize = 9;
/// One pattern: shuffle flag, length, 16 steps of `{note, slide, accent, up, down, rest}`.
pub const PATTERN_LEN: usize = 98;
pub const PATTERNS: usize = 32;

/// The parameter block of `sub_10018C20` (ctor, both copies): enabled, pattern 0, tune 64,
/// cutoff 20, resonance 90, envmod 20, decay 100, accent 64, saw.
pub const DEFAULT_PARAMS: Params = [1, 0, 0x40, 0x14, 0x5A, 0x14, 0x64, 0x40, 0, 0, 0, 0];

/// The tune table `word_10033F90` (i16[32]), indexed by `tune >> 2`, in semitones, followed by
/// the 32 i16 the note-on reads for a Tune byte of 128..255 (`sar edx, 2` at 0x10023E90, then
/// `movsx edx, word_10033F90[edx*2]` at 0x10023EA1, no bound; task-335, `docs/original_bugs.md`
/// OB-28): the file's bytes at 0x10033FD0..0x10034010, sixteen addresses (the 303's vtable [G]),
/// low half first, at the DLL's preferred base 0x10000000 [G: not rebased].
pub(crate) const TUNE_TABLE: [i16; 64] = [
    -12, -12, -11, -10, -9, -8, -7, -6, -5, -4, -3, -2, -1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7,
    8, 9, 10, 11, 12, 12, //
    0x4070, 0x1003, 0x3470, 0x1002, 0x53A0, 0x1002, 0x55E0, 0x1002, 0x55B0, 0x1002, 0x06C0, 0x1001,
    0x6CC0, 0x1002, 0x5630, 0x1002, 0x6C40, 0x1002, 0x5650, 0x1002, 0x6B60, 0x1002, 0x56E0, 0x1002,
    0x6180, 0x1002, 0x61F0, 0x1002, 0x6700, 0x1002, 0x3F10, 0x1002,
];

// Note mode (not in the original; task-200, `docs/midi.md` section 5.3).
/// The MIDI note of ReBirth's C (pattern note 0) at the Tune knob's center.
pub const MIDI_C: i32 = 36;
/// The velocity from which a note is accented.
pub const ACCENT_VELOCITY: u8 = 100;
/// The range of `tuneTab + semitones` whose pitch-table index (`64*x + 3072`, 0..6080) is in
/// the 6144-entry table: the original checks no bound, so a note outside it is not played.
const SEMIS_MIN: i32 = -48;
const SEMIS_MAX: i32 = 47;
/// The held notes kept; a note beyond them forgets the oldest.
const HELD: usize = 16;

// Note-on (0x10023CD4).
/// `dbl_10153B28`: 1/12700.
const ACC_RESO_SCALE: f64 = f64::from_bits(0x3F14_A429_9AE3_DC33);
/// `dbl_10153B30`.
const ACC_RESO_BASE: f64 = f64::from_bits(0x3FEF_AE14_7AE1_47AE); // 0.99
/// `dbl_10153B38`.
const ACC_RESO_MUL: f64 = f64::from_bits(0x3FEF_F7CE_D916_872B); // 0.999
/// `dbl_10153B40`: 3/127.
const ACC_AMOUNT_SCALE: f64 = f64::from_bits(0x3F98_3060_C183_060C);
/// `dbl_10153B48`.
const DECAY_ONE: f64 = 1.0;
/// `dbl_10153B50`.
const DECAY_SPAN: f64 = f64::from_bits(0x3F33_A92A_3055_3261); // 0.0003
/// `dbl_10153B58`.
const DECAY_BASE: f64 = f64::from_bits(0x3FEF_FFEB_074A_771D); // 0.99999
/// `flt_10153B74`: f32 1/127.
const DECAY_SCALE: f32 = f32::from_bits(0x3C01_0204);
/// The accented envelope decay (`mov eax, 3F7FEBAFh` at 0x10023DB0).
const ACC_DECAY: f32 = f32::from_bits(0x3F7F_EBAF); // 0.99969

// The amp's input and feedback constants (immediates).
/// Note-on, 2.0 sound (0x10023E3D: `esi` = 1.0, `edi` = 0).
const AMP_ON_20: (f32, f32) = (1.0, 0.0);
/// Note-on and note-off, Vintage (0x10023E25, 0x10023C9B).
/// The values are 0.1 and 0.9.
const AMP_VINTAGE: (f32, f32) = (f32::from_bits(0x3DCC_CCCD), f32::from_bits(0x3F66_6666));
/// Note-off, 2.0 sound (0x10023CB3). The values are 0.063 and 0.937.
const AMP_OFF_20: (f32, f32) = (f32::from_bits(0x3D81_0625), f32::from_bits(0x3F6F_DF3B));

// The audio. The Vintage engine's constants are at 0x10153B78..0x10153BDC, the 2.0 engine's at
// 0x10153BE0..0x10153C50; the values are the same except the resonance scale.
/// `dbl_10153B78` / `dbl_10153BE0`.
const ONE: f64 = 1.0;
/// `dbl_10153B80` / `dbl_10153BE8`.
const CUT_SCALE: f64 = f64::from_bits(0x3F62_B4C5_B45E_7F8E); // 0.0022834645669291337
/// `dbl_10153B88` / `dbl_10153BF0`.
const CUT_BASE: f64 = f64::from_bits(0x3FDD_70A3_D70A_3D71); // 0.46
/// `dbl_10153B90` / `dbl_10153BF8`.
const EM_SCALE: f64 = f64::from_bits(0x3F68_82F1_67EE_957D); // 0.0029921259842519685
/// `dbl_10153B98` / `dbl_10153C00`.
const EM_BASE: f64 = f64::from_bits(0x3FB4_7AE1_47AE_147B); // 0.08
/// `dbl_10153BA0` / `dbl_10153C10`.
const KA_SLOPE: f64 = f64::from_bits(0x3FB1_1111_1111_1111); // 1/15
/// `dbl_10153BA8` / `dbl_10153C18`.
const KA_BASE: f64 = f64::from_bits(0x3FBA_06D3_A06D_3A07); // 0.10166666666666667
/// `dbl_10153BB0` / `dbl_10153C20`.
const ENV_BIAS: f64 = f64::from_bits(0x3FD9_9999_9999_999A); // 0.4
/// `flt_10153BB8` / `flt_10153C30`: the denormal offset added to the envelope and the amp.
const OFFSET: f32 = f32::from_bits(0x3586_37BD);
/// `flt_10153BBC`: the Vintage resonance scale, f32 1/127.
const RESO_VINTAGE: f32 = f32::from_bits(0x3C01_0204);
/// `dbl_10153C08`: the 2.0 resonance scale, f64 1/127.
const RESO_20: f64 = f64::from_bits(0x3F80_2040_8102_0408);
/// `flt_10153C3C`: the 2.0 resonance row position scale (`7 * x * 127 < 7`).
const RESO_ROW: f32 = f32::from_bits(0x3C00_FEB7); // 0.0078732288
/// `flt_10153A70`: rows per unit in `sub_10023800`.
const ROWS: f32 = 7.0;
/// `flt_10153BC0`, `flt_10153BC4` (and `flt_10153C34`, `flt_10153C38`): the cutoff clamp.
const C_MAX: f32 = 1.0;
const C_MIN: f32 = 0.0;
/// `flt_10153BC8`, `flt_10153A6C`: the cutoff index scale.
const C_SCALE: f32 = 1023.0;
/// `dbl_10153C28`: the 2.0 ramp step, 1/32.
const RAMP: f64 = f64::from_bits(0x3FA0_0000_0000_0000);
/// `flt_10153BC0`: the phase wraps above 1 ...
const PHASE_MAX: f32 = 1.0;
/// ... by `flt_10153BCC`.
const PHASE_WRAP: f32 = 2.0;
/// `flt_10153BD0`: the DC blocker's feedback.
const DC: f32 = f32::from_bits(0x3F7C_60E3); // 0.985853374
/// `flt_10153BD4`: the square wave's threshold, `flt_10153BD8`/`flt_10153BDC` its levels.
const SQ_THRESH: f32 = f32::from_bits(0x3D3B_8000); // 0.0457763671875
const SQ_HI: f32 = f32::from_bits(0x3F0C_A000); // 0.54931640625
const SQ_LO: f32 = f32::from_bits(0xBF0C_A000);

fn st(x: f64) -> f32 {
    x as f32
}

/// `x^(2^n)` by repeated `fmul st, st`, from the stored f32 and stored back as f32.
fn square_n(x: f32, n: u32) -> f32 {
    let mut v = x as f64;
    for _ in 0..n {
        v = v * v;
    }
    st(v)
}

/// The cutoff clamp of both engines: `> 1` gives 1 (0x10024152), then `< 0` gives 0
/// (0x10024173).
fn clamp_c(c: f64) -> f64 {
    let c = if c > C_MAX as f64 { C_MAX as f64 } else { c };
    if c < C_MIN as f64 { C_MIN as f64 } else { c }
}

/// The filter coefficients of one sample pair: `c0`, `c1` the 2-pole feedback, `g` the input
/// gain (`c2` times the accent and amp gain), `c3` the pre-filter's feedback.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Coefs {
    c0: f64,
    c1: f64,
    g: f64,
    c3: f64,
}

/// The per-sample state the loops keep in registers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Voice {
    ph: f64,
    s: f64,
    y1: f64,
    y2: f64,
    o: f64,
}

impl Voice {
    /// One sample (0x100241A5..0x1002429A for the Vintage saw; the same expression in every
    /// loop): the phase step and wrap, the oscillator, `s = c3*s + x`,
    /// `y = (s*g + y1*c0) - y2*c1`, `o = (y - y1) + o*DC`; the output is `f32(o)`.
    #[inline]
    fn sample(&mut self, inc: f64, square: bool, k: &Coefs) -> f32 {
        let mut ph = self.ph + inc;
        if ph > PHASE_MAX as f64 {
            ph -= PHASE_WRAP as f64;
        }
        self.ph = ph;
        let x = if !square {
            ph
        } else if ph <= SQ_THRESH as f64 {
            SQ_LO as f64
        } else {
            SQ_HI as f64
        };
        self.s = self.s * k.c3 + x;
        let y = (self.s * k.g + self.y1 * k.c0) - self.y2 * k.c1;
        self.o = (y - self.y1) + self.o * DC as f64;
        self.y2 = self.y1;
        self.y1 = y;
        st(self.o)
    }
}

/// A TB-303.
#[derive(Debug, Clone, PartialEq)]
pub struct Tb303 {
    /// `+4` (CDevice): the tick of the bar the pattern started at (song mode).
    pub pat_start: i32,
    /// `+0x30`: the pattern-mode parameter copy.
    pub params: Params,
    /// `+0x3C`: the 32 patterns, 98 bytes each, as msg 39 sends them.
    pub patterns: Box<[u8; PATTERNS * PATTERN_LEN]>,
    /// `+0xC7C`: the live parameters.
    pub live: Params,
    /// `+0xC94`: the playing pattern.
    pub cur_pattern: u8,
    /// `+0xC95`: the enable flag latched at the bar line.
    pub enabled: u8,
    /// `+0xC96`: set by a pattern wrap and by play; forces the next step to trigger.
    pub wrapped: bool,
    /// `+0xC98`: the tick position (in the pattern) of the pending gate-off, -1 for none.
    pub gate_off: i32,
    /// `+0xC9C`: the pattern position of the last step call.
    pub last_pos: i32,
    /// `+0xCA0`: note-on without slide sets it; the 2.0 engine then starts the block's
    /// coefficients without a ramp and with `g = 0`.
    pub retrig: bool,
    /// `+0xCA1`: the slide flag of the last step; a sliding step skips the note-off.
    pub slide: bool,
    /// `+0xCA4`: the oscillator phase, -1..1.
    pub phase: f32,
    /// `+0xCA8`: the envelope (1 at note-on, decays by `env_decay`).
    pub env: f32,
    /// `+0xCAC`: the envelope decay per control step.
    pub env_decay: f32,
    /// `+0xCB0`: the target pitch, `+0xCB4` the gliding pitch (both 16 * table index).
    pub pitch_target: u32,
    pub pitch: u32,
    /// `+0xCB8`: the accent amount, `+0xCBC` the accent envelope.
    pub acc_amount: f32,
    pub acc_env: f32,
    /// `+0xCC0`, `+0xCC4`: the cutoff smoother's last two outputs.
    pub cs1: f32,
    pub cs2: f32,
    /// `+0xCC8`, `+0xCCC`: the amp's input and feedback; `+0xCD0` the gate (0 or 1);
    /// `+0xCD4` the amp.
    pub amp_in: f32,
    pub amp_fb: f32,
    pub gate: f32,
    pub amp: f32,
    /// `+0xCDC`, `+0xCE0`: the 2-pole's last two outputs; `+0xCE4` the pre-filter;
    /// `+0xCE8` the DC blocker.
    pub y1: f32,
    pub y2: f32,
    pub s: f32,
    pub o: f32,
    /// `+0xCEC`: the accent envelope's feedback.
    pub acc_coef: f32,
    /// `+0xCF4`, `+0xCF8`, `+0xCFC`, `+0xD00`: the 2.0 engine's coefficients at the block end
    /// (`c0`, `c1`, `c2*G`, `c3`).
    pub coefs: [f32; 4],
    /// The song's global byte 0 (`sub_1001FCB0`), followed through slot 9.
    pub song_mode: bool,
    /// The song's byte `+0x16D` (`sub_10013DA0()+0x15`), followed through msg 36.
    pub vintage: bool,
    /// Not in the original (task-200): note mode's held keys, oldest first, as (MIDI note,
    /// accent, velocity, still physically down), one entry a key (task-258); the first
    /// `held_len` are valid. A key the sustain pedal holds after its release stays with
    /// the last field false until the pedal lifts. Cleared by slots 3 and 6 and
    /// [`Tb303::key_all_off`].
    pub held: [(u8, bool, u8, bool); HELD],
    pub held_len: u8,
    /// Not in the original: the live pattern transpose in semitones (-24..=24, 0 inert).
    pub live_transpose: i8,
    /// Not in the original: the pitch bend in semitones (0 inert).
    pub live_bend: f64,
    /// Not in the original: the mod wheel's target and amount (0..127, 0 inert).
    pub live_mod: (LiveModTarget, u8),
    /// Not in the original: aftertouch's target and amount (0..127, 0 inert).
    pub live_aftertouch: (LiveModTarget, u8),
    /// Not in the original: the sustain pedal is down (CC 64).
    pub live_sustain: bool,
    /// Not in the original: velocity is continuous instead of the binary accent.
    pub live_continuous_velocity: bool,
    /// Not in the original (task-218): the plugin's pattern gate ([`ChannelDevice::set_gate`]).
    pub pattern_gate: Gate,
    /// Not in the original: the selected 303 engine ([`Engine303`], DW-303
    /// by default).
    pub engine303: Engine303,
    /// Circuit 303 SUB (lovkov-ops/ORB-338X, Minikod, GPL-3.0): session
    /// option on the DW voice, off by default, never a song byte.
    pub sub303: bool,
    dw: DwState,
}

impl Default for Tb303 {
    fn default() -> Self {
        Self::new()
    }
}

impl Tb303 {
    /// The ctor `sub_10023920`: the parameter defaults in both copies, every pattern 16 steps of
    /// rests (`sub_10018D20`, `sub_10018D30`), the state zero except `cs1 = cs2 = 0.5`, the
    /// enable flag 1, no gate-off pending.
    pub fn new() -> Self {
        let mut patterns = Box::new([0u8; PATTERNS * PATTERN_LEN]);
        for p in patterns.chunks_mut(PATTERN_LEN) {
            p[1] = 16;
            for s in 0..16 {
                p[2 + 6 * s + 5] = 1;
            }
        }
        Tb303 {
            pat_start: 0,
            params: DEFAULT_PARAMS,
            patterns,
            live: DEFAULT_PARAMS,
            cur_pattern: 0,
            enabled: 1,
            wrapped: false,
            gate_off: -1,
            last_pos: 0,
            retrig: false,
            slide: false,
            phase: 0.0,
            env: 0.0,
            env_decay: 0.0,
            pitch_target: 0,
            pitch: 0,
            acc_amount: 0.0,
            acc_env: 0.0,
            cs1: 0.5,
            cs2: 0.5,
            amp_in: 0.0,
            amp_fb: 0.0,
            gate: 0.0,
            amp: 0.0,
            y1: 0.0,
            y2: 0.0,
            s: 0.0,
            o: 0.0,
            acc_coef: 0.0,
            coefs: [0.0; 4],
            song_mode: false,
            vintage: false,
            held: [(0, false, 0, false); HELD],
            held_len: 0,
            live_transpose: 0,
            live_bend: 0.0,
            live_mod: (LiveModTarget::Cutoff, 0),
            live_aftertouch: (LiveModTarget::Cutoff, 0),
            live_sustain: false,
            live_continuous_velocity: false,
            pattern_gate: Gate::default(),
            engine303: Engine303::Dw303,
            sub303: false,
            dw: DwState::new(),
        }
    }

    /// A 303 on the ReBirth engine (corpus/compatibility renders).
    pub fn rebirth() -> Self {
        let mut s = Self::new();
        s.engine303 = Engine303::Rebirth;
        s
    }

    /// Select the 303 engine; switching resets the DW voice so no tail of
    /// the other engine rings through.
    pub fn set_engine303(&mut self, engine: Engine303) {
        if self.engine303 != engine {
            self.engine303 = engine;
            self.dw.reset();
        }
    }

    /// The semitones of MIDI note `note` and whether the pitch-table index it gives at the
    /// current Tune is in the table.
    fn key_semis(&self, note: u8) -> Option<i32> {
        let semis = note as i32 - MIDI_C;
        let tune = TUNE_TABLE[(self.live[TUNE] >> 2) as usize] as i32;
        (SEMIS_MIN..=SEMIS_MAX)
            .contains(&(tune + semis))
            .then_some(semis)
    }

    /// [`Tb303::key_semis`], folding a note above 83 down by octaves until it
    /// is in the pitch table instead of leaving it mute (not in the original).
    /// A note that already plays is never folded, so a low Tune keeps its
    /// high notes exactly as they were.
    fn key_semis_folded(&self, note: u8) -> Option<i32> {
        let mut n = note;
        loop {
            if let Some(semis) = self.key_semis(n) {
                return Some(semis);
            }
            if n <= 83 {
                return None;
            }
            n -= 12;
        }
    }

    /// A live parameter byte with the mod wheel's and aftertouch's offsets
    /// (not in the original): each amount adds up to half the knob's travel,
    /// clamped to 0..127. Both amounts 0 give the byte itself (clamped), so
    /// an untouched song computes exactly as before. The clamp is ours (the
    /// mod feature): a resonance byte above 127 plays as 127 everywhere,
    /// where the original scales it unclamped outside its filter-row lookups
    /// (OB-29; divergência registrada, adaptado de OpenRB-338 task-341 sem
    /// reverter o clamp).
    fn live_value(&self, idx: usize) -> f64 {
        let mut v = self.live[idx] as f64;
        for (target, amount) in [self.live_mod, self.live_aftertouch] {
            let t = match target {
                LiveModTarget::Cutoff => CUTOFF,
                LiveModTarget::Resonance => RESONANCE,
                LiveModTarget::EnvMod => ENVMOD,
                LiveModTarget::Decay => DECAY,
                LiveModTarget::Accent => ACCENT,
            };
            if t == idx {
                v += amount as f64 * 0.5;
            }
        }
        v.clamp(0.0, 127.0)
    }

    /// Note mode's note-on (task-200, `docs/midi.md` section 5.3): the step note-on with the
    /// note's semitones, accent at velocity [`ACCENT_VELOCITY`] and up, no rest. With another
    /// note held, the slide flag is set first, as a sliding step before it would have it: no
    /// new attack, the pitch glides (a tie for the same pitch). A note outside the pitch table
    /// is ignored. A key is held once (task-258): a note-on of a key already held presses it
    /// again (its old entry goes, the new one is the newest), so one note-off releases it, and
    /// a key whose note-off was lost is let go at its next note-off.
    pub fn key_on(&mut self, note: u8, velocity: u8) {
        let Some(semis) = self.key_semis_folded(note) else {
            return;
        };
        let accent = velocity >= ACCENT_VELOCITY;
        let legato = self.held_len > 0;
        let n = self.held_len as usize;
        if let Some(i) = self.held[..n].iter().position(|h| h.0 == note) {
            self.held.copy_within(i + 1..n, i);
            self.held_len -= 1;
        }
        if self.held_len as usize == HELD {
            self.held.copy_within(1.., 0);
            self.held_len -= 1;
        }
        self.held[self.held_len as usize] = (note, accent, velocity, true);
        self.held_len += 1;
        self.key_play(semis, accent, velocity, legato);
    }

    fn key_play(&mut self, semis: i32, accent: bool, velocity: u8, legato: bool) {
        self.slide = legato;
        self.note_on_semis(semis, 0, accent as u8, 0);
        if self.live_continuous_velocity {
            // continuous velocity (not in the original): the accent amount
            // follows the velocity (100 is the binary accent's amount) and
            // the amp opens with it, instead of the threshold alone
            self.acc_amount =
                st(self.live_value(ACCENT) * ACC_AMOUNT_SCALE * velocity as f64 / 100.0);
            let amp = 0.35 + 0.65 * velocity as f64 / 127.0;
            self.amp_in = st(self.amp_in as f64 * amp);
            self.dw.vel_accent = velocity as f64 / 100.0;
        }
    }

    /// Note mode's note-off: the held key `note` is let go (a key not held: nothing). The last
    /// key's release is the note-off (the gate lasts as long as the notes); the release of the
    /// sounding (newest) note slides back to the newest one still held (last-note priority),
    /// skipping one the Tune has since put outside the table.
    pub fn key_off(&mut self, note: u8) {
        let n = self.held_len as usize;
        let Some(i) = self.held[..n].iter().position(|h| h.0 == note) else {
            return;
        };
        if self.live_sustain {
            // the pedal holds the gate: the key is up, the note stays
            self.held[i].3 = false;
            return;
        }
        self.held.copy_within(i + 1..n, i);
        self.held_len -= 1;
        if i + 1 < n {
            return;
        }
        self.key_fallback();
    }

    /// The sounding note was let go: slide back to the newest key still held
    /// (skipping one the Tune has since put outside the table), or close
    /// the gate when none is.
    fn key_fallback(&mut self) {
        while self.held_len > 0 {
            let (m, accent, velocity, _) = self.held[self.held_len as usize - 1];
            if let Some(semis) = self.key_semis_folded(m) {
                self.key_play(semis, accent, velocity, true);
                return;
            }
            self.held_len -= 1;
        }
        // the slide flag is clear: every note-on here is a step without slide
        self.note_off();
    }

    /// The sustain pedal lifted: every key it held after its release is let
    /// go; if the sounding note was one of them, fall back as at its
    /// note-off.
    fn sustain_release(&mut self) {
        let n = self.held_len as usize;
        if n == 0 || self.held[..n].iter().all(|h| h.3) {
            return;
        }
        let sounding_held = self.held[n - 1].3;
        let mut w = 0;
        for r in 0..n {
            if self.held[r].3 {
                self.held[w] = self.held[r];
                w += 1;
            }
        }
        self.held_len = w as u8;
        if !sounding_held {
            self.key_fallback();
        }
    }

    /// Not in the original (task-258): every held key is let go at once, the gate closing as
    /// at the last key's note-off (the plugin's all-notes-off and all-sound-off, the host's
    /// stop). Nothing when no key is held.
    pub fn key_all_off(&mut self) {
        if self.held_len == 0 {
            return;
        }
        self.held_len = 0;
        self.live_sustain = false;
        self.slide = false;
        self.note_off();
    }

    #[cfg(test)]
    fn pattern(&self, p: u8) -> &[u8] {
        let at = p as usize * PATTERN_LEN;
        &self.patterns[at..at + PATTERN_LEN]
    }

    /// The header (shuffle flag, length) of pattern `p`, 0..255, read as the step function reads
    /// it ([`Self::object_byte`]): a pattern number above 31 reads past the 32 patterns (OB-29;
    /// adaptado de OpenRB-338 task-341).
    fn header(&self, p: u8) -> [u8; 2] {
        let at = p as usize * PATTERN_LEN;
        [self.object_byte(at), self.object_byte(at + 1)]
    }

    /// The byte at `off` from the patterns' start (`+0x3C`) as the step function reads it,
    /// with no bound (OB-27; adaptado de OpenRB-338 task-337): the 32 patterns, then the live
    /// block (`+0xC7C`, laid out as [`Self::live`]), then 0. Past the live block the original
    /// reads the panel's changed flags (`+0xC88`) and the object's run-time state, which orb
    /// does not hold (a deviation [G]).
    fn object_byte(&self, off: usize) -> u8 {
        match off.checked_sub(self.patterns.len()) {
            None => self.patterns[off],
            Some(i) => self.live.get(i).copied().unwrap_or(0),
        }
    }

    /// Note-off `sub_10023C74`: skipped while the last step slides; else the gate closes and the
    /// amp gets its release constants.
    pub fn note_off(&mut self) {
        if self.slide {
            return;
        }
        self.gate = 0.0;
        (self.amp_in, self.amp_fb) = if self.vintage {
            AMP_VINTAGE
        } else {
            AMP_OFF_20
        };
    }

    /// Note-on 0x10023CD4 with the step's six bytes. A rest step still sets the coefficients,
    /// the pitch and the slide flag; only a played step opens the gate.
    pub fn note_on(&mut self, step: [u8; 6]) {
        let [note, slide, accent, up, down, rest] = step;
        // 0x10023E61: (int16)(note + 12*up - 12*down)
        let semis = (note as i32 + 12 * up as i32 - 12 * down as i32) as i16 as i32;
        // the live transpose (0 unless a held note asks for it)
        self.note_on_semis(semis + self.live_transpose as i32, slide, accent, rest);
    }

    /// The body of [`Tb303::note_on`] with the step's semitones (`note + 12*up - 12*down`,
    /// already cut to i16) in place of its note bytes.
    fn note_on_semis(&mut self, semis: i32, slide: u8, accent: u8, rest: u8) {
        let n = if self.vintage { 2 } else { 6 };
        // 0x10023CF2: fild reso; fmul 1/12700; fadd 0.99; fmul 0.999; fstp
        let c = st((self.live_value(RESONANCE) * ACC_RESO_SCALE + ACC_RESO_BASE) * ACC_RESO_MUL);
        self.acc_coef = square_n(c, n);
        if accent == 0 {
            self.acc_amount = 0.0;
            // 0x10023D72: 0.99999 - (1 - decay*f32(1/127))^2 * 0.0003
            let d = DECAY_ONE - self.live_value(DECAY) * DECAY_SCALE as f64;
            self.env_decay = st(DECAY_BASE - d * d * DECAY_SPAN);
        } else {
            self.env_decay = ACC_DECAY;
            self.acc_amount = st(self.live_value(ACCENT) * ACC_AMOUNT_SCALE);
        }
        self.env_decay = square_n(self.env_decay, n);
        if rest == 0 {
            self.gate = 1.0;
            (self.amp_in, self.amp_fb) = if self.vintage { AMP_VINTAGE } else { AMP_ON_20 };
            if !self.slide {
                self.env = 1.0;
                self.retrig = true;
            }
        }
        // 0x10023E61: ((tune + (int16)(note + 12*up - 12*down)) * 64 + 3072) * 16
        let tune = TUNE_TABLE[(self.live[TUNE] >> 2) as usize] as i32;
        self.pitch_target = (((tune << 6) + (semis << 6) + 0xC00) << 4) as u32;
        if !self.slide {
            self.pitch = self.pitch_target;
        }
        // DW-303 control state: pattern note 0 is MIDI 36, the DW voice's
        // note 0 is MIDI 24, so the index is semis + tune + 12. A note the
        // previous step slides into glides without retriggering.
        if rest == 0 {
            self.dw.note = (semis + tune + 12).clamp(0, 127) as u8;
            self.dw.accent = accent != 0;
            self.dw.slide = self.slide;
            self.dw.trigger = !self.slide;
            if !self.live_continuous_velocity {
                self.dw.vel_accent = 1.0;
            }
        }
        // 0x10023ED5: dword_10124708 counts note-ons; nothing reads it
        self.slide = slide != 0;
    }

    /// The live block from the pattern-mode copy (0x10025CD4, 0x10026B86).
    fn params_live(&mut self) {
        self.live = self.params;
    }

    /// `patStart = 768 * (now / 768)` (0x100255EE, 0x100255BE).
    fn bar_of(now: i32) -> i32 {
        768 * (now / 768)
    }

    /// The glide `(11*pitch + target) / 12` in u32 (0x10023F9F, 0x100248EB) and the phase
    /// increment `PITCH[pitch >> 4]` (`shr eax, 4` at 0x10024014 and 0x10024983), read past the
    /// table as the original reads it ([`Tables::tb303_inc`]).
    fn glide(&mut self, t: &Tables) -> f64 {
        self.pitch = self.pitch.wrapping_mul(11).wrapping_add(self.pitch_target) / 12;
        let inc = t.tb303_inc(self.pitch >> 4) as f64;
        if self.live_bend == 0.0 {
            inc
        } else {
            // the pitch bend (not in the original): a live offset on the
            // increment alone; the stored pitch and the corpus never see it
            inc * (self.live_bend / 12.0).exp2()
        }
    }

    /// The cutoff smoother (0x10023F73..0x10023FEC; 0x100248E7..0x1002495F):
    /// `cs = (A*cs1 + cut*g) - b2*cs2`, `cs1` stored as f32 and the old `cs1` moved to `cs2`.
    fn smooth_cutoff(&mut self, t: &Tables) -> f64 {
        let k = &t.tb303_smoother;
        let cut = self.live_value(CUTOFF) * CUT_SCALE + CUT_BASE;
        let cs = (k.a as f64 * self.cs1 as f64 + cut * k.g as f64) - k.b2 as f64 * self.cs2 as f64;
        self.cs2 = self.cs1;
        self.cs1 = st(cs);
        cs
    }

    fn voice(&self) -> Voice {
        Voice {
            ph: self.phase as f64,
            s: self.s as f64,
            y1: self.y1 as f64,
            y2: self.y2 as f64,
            o: self.o as f64,
        }
    }

    fn store_voice(&mut self, v: &Voice) {
        self.phase = st(v.ph);
        self.s = st(v.s);
        self.y1 = st(v.y1);
        self.y2 = st(v.y2);
        self.o = st(v.o);
    }

    /// `sub_10023800`: the coefficients at cutoff `c` (an f32), between the resonance rows
    /// `l = trunc(rf*7)` and `l + 1`, each `f32(lo + (hi - lo)*frac)`.
    fn interpolate(t: &Tables, c: f32, rf: f64) -> [f32; 4] {
        let idx = (c as f64 * C_SCALE as f64) as i64 as i32 as usize;
        let r7 = rf * ROWS as f64;
        let l = (r7 as i64 as u16) as usize;
        let frac = r7 - l as f64;
        let lo = &t.tb303_filter[l][idx];
        let hi = &t.tb303_filter[l + 1][idx];
        std::array::from_fn(|k| {
            let d = hi[k] as f64 - lo[k] as f64;
            st(lo[k] as f64 + d * frac)
        })
    }

    /// The 2.0 sound, `sub_100248C4`.
    fn process_20(&mut self, bus: &mut Block, t: &Tables) {
        let cs = self.smooth_cutoff(t);
        let inc = self.glide(t);
        // 0x1002494C: amp = (amp + 1e-6)*fb + gate*in, once per block
        let amp0 = self.amp as f64 + OFFSET as f64;
        self.amp = st(amp0);
        let amp = amp0 * self.amp_fb as f64 + self.gate as f64 * self.amp_in as f64;
        let e0 = OFFSET as f64 + self.env as f64;
        self.env = st(e0);
        // 0x100249BB: acc = coef*acc + E*((1 - coef)*amount)
        let acc_coef = self.acc_coef as f64;
        let acc = acc_coef * self.acc_env as f64 + e0 * ((ONE - acc_coef) * self.acc_amount as f64);
        self.acc_env = st(acc);
        let g = amp * (acc + ONE);
        let em = self.live_value(ENVMOD) * EM_SCALE + EM_BASE;
        let r = self.live_value(RESONANCE) * RESO_20;
        let ka = KA_BASE - r * KA_SLOPE;
        let acc32 = self.acc_env as f64;
        let rf = self.live_value(RESONANCE) * RESO_ROW as f64;
        if self.retrig {
            // 0x10024ABC: the coefficients at the unchanged envelope, c2*G starting at 0
            let c = clamp_c(ka * acc32 + ((e0 - ENV_BIAS) * em + cs));
            let k = Self::interpolate(t, st(c), rf);
            self.coefs = [k[0], k[1], 0.0, k[3]];
            self.retrig = false;
        }
        // 0x10024B65: the targets at the decayed envelope
        let e1 = e0 * self.env_decay as f64;
        let c = clamp_c(ka * acc32 + ((e1 - ENV_BIAS) * em + cs));
        let n = Self::interpolate(t, st(c), rf);
        let [k0, k1, k2, k3] = self.coefs.map(|x| x as f64);
        // 0x10024BE8: the ramp steps, (target - start) * 1/32
        let d2 = (n[2] as f64 * g - k2) * RAMP;
        let d0 = (n[0] as f64 - k0) * RAMP;
        let d1 = (n[1] as f64 - k1) * RAMP;
        let d3 = (n[3] as f64 - k3) * RAMP;
        let mut k = Coefs {
            c0: k0,
            c1: k1,
            g: k2,
            c3: k3,
        };
        let square = self.live[WAVEFORM] != 0;
        let mut v = self.voice();
        for pair in bus.as_chunks_mut::<2>().0 {
            pair[0] = v.sample(inc, square, &k);
            pair[1] = v.sample(inc, square, &k);
            k.c0 += d0;
            k.c1 += d1;
            k.g += d2;
            k.c3 += d3;
        }
        self.coefs = [st(k.c0), st(k.c1), st(k.g), st(k.c3)];
        self.store_voice(&v);
        self.env = st(e1);
        self.amp = st(amp);
    }

    /// The Vintage sound, inline in 0x10023F10 (0x10023F38..0x10024897).
    fn process_vintage(&mut self, bus: &mut Block, t: &Tables) {
        let r = self.live_value(RESONANCE) * RESO_VINTAGE as f64;
        let cs = self.smooth_cutoff(t);
        let inc = self.glide(t);
        // 0x10023FDA, 0x10024002: the amp and the envelope get the offset, are stored, and the
        // loop runs on the unrounded sums
        let mut amp = self.amp as f64 + OFFSET as f64;
        self.amp = st(amp);
        let mut e = OFFSET as f64 + self.env as f64;
        self.env = st(e);
        let ka = KA_BASE - r * KA_SLOPE;
        let em = self.live_value(ENVMOD) * EM_SCALE + EM_BASE;
        let acc_in = (ONE - self.acc_coef as f64) * self.acc_amount as f64;
        let acc_coef = self.acc_coef as f64;
        let decay = self.env_decay as f64;
        let row = &t.tb303_filter[((self.live_value(RESONANCE) as u8) >> 4) as usize];
        let square = self.live[WAVEFORM] != 0;
        let mut v = self.voice();
        for quad in bus.as_chunks_mut::<4>().0 {
            // 0x100240DD
            let e1 = e * decay;
            let acc = acc_coef * self.acc_env as f64 + e * acc_in;
            self.acc_env = st(acc);
            amp = amp * self.amp_fb as f64 + self.gate as f64 * self.amp_in as f64;
            let c = clamp_c(((e1 - ENV_BIAS) * em + cs) + acc * ka);
            let g = (acc + ONE) * amp;
            e = e1;
            let f = &row[(c * C_SCALE as f64) as i64 as i32 as usize];
            let k = Coefs {
                c0: f[0] as f64,
                c1: f[1] as f64,
                g: g * f[2] as f64,
                c3: f[3] as f64,
            };
            for o in quad.iter_mut() {
                *o = v.sample(inc, square, &k);
            }
        }
        // 0x10024841
        self.store_voice(&v);
        self.env = st(e);
        self.amp = st(amp);
    }
}

impl Tb303 {
    /// The DW-303 circuit voice: knobs are the live bytes as panel
    /// fractions (mod wheel/aftertouch included through `live_value`), the
    /// tune byte already transposed the note index, pitch bend rides the
    /// tuning knob (span about 1.65 octaves), volume fixed (the mixer
    /// channel sets the level).
    fn process_dw(&mut self, bus: &mut Block) {
        let frac = |v: f64| (v / 127.0).clamp(0.0, 1.0);
        self.dw.voice.set_knobs(DwKnobs {
            tuning: (0.5 + self.live_bend / (1.65 * 12.0)).clamp(0.0, 1.0),
            cutoff: frac(self.live_value(CUTOFF)),
            resonance: frac(self.live_value(RESONANCE)),
            env_mod: frac(self.live_value(ENVMOD)),
            decay: frac(self.live_value(DECAY)),
            accent: frac(self.live_value(ACCENT) * self.dw.vel_accent),
            volume: 0.85,
            square: self.live[WAVEFORM] != 0,
            sub_level: if self.sub303 { 0.6 } else { 0.0 },
        });
        let gate = self.gate != 0.0;
        for out in bus.iter_mut() {
            let input = DwInput {
                note: self.dw.note,
                gate,
                trigger: self.dw.trigger,
                accent: self.dw.accent,
                slide: self.dw.slide,
            };
            self.dw.trigger = false;
            *out = (self.dw.voice.tick(input) * DW_GAIN) as f32;
        }
    }
}

impl SongDevice for Tb303 {
    fn live(&self) -> &[u8] {
        &self.live
    }

    fn pattern_params(&self) -> &[u8] {
        &self.params
    }

    /// Slot 1, 0x100253A0.
    fn step(&mut self, tick: i32, shuffled: i32, _tempo: i32) -> Result<(), ZeroLength> {
        if self.pattern_gate.closed() {
            // not in the original (task-218): a closed gate does not step, so it does not fault
            // on a length of 0 either
            return Ok(());
        }
        let pat = self.cur_pattern;
        // the header of a pattern 0..255 (the byte at `cur_pattern`, unbounded)
        let [shuffle, len] = self.header(pat);
        let t = if shuffle != 0 { shuffled } else { tick };
        let base = if self.song_mode { self.pat_start } else { 0 };
        let period = 48 * len as u32;
        if period == 0 {
            // 0x10025423: `div` by zero, a divide error before anything is stored (OB-27)
            return Err(ZeroLength { pattern: pat });
        }
        // 0x10025423: unsigned (t - base) % (48*len)
        let v = (t.wrapping_sub(base) as u32 % period) as i32;
        if self.last_pos.wrapping_sub(v) > 24 {
            if self.gate_off >= 0 {
                self.note_off();
                self.gate_off = -1;
            }
            self.wrapped = true;
        }
        self.last_pos = v;
        let step = (v / 48) & 0xFFFF;
        if self.gate_off >= 0 {
            // 0x1002547E
            if self.enabled == 0 {
                self.slide = false;
            }
            if v >= self.gate_off {
                self.note_off();
                self.gate_off = -1;
            }
            return Ok(());
        }
        if step == self.live[LAST_STEP] as i32 && !self.wrapped {
            return Ok(());
        }
        // 0x100254D3
        self.gate_off = v + 24;
        self.wrapped = false;
        let mut pat = pat;
        let q = tick / 48;
        let s16 = if q < 0 { -((-q) & 15) } else { q & 15 };
        if s16 == 0 {
            // the bar line: the pending pattern (an open gate's, task-218) and the enable flag
            let p = self.pattern_gate.latch(self.live[PATTERN]);
            if p != self.cur_pattern {
                self.pat_start = 768 * (tick / 768);
                self.cur_pattern = p;
                pat = p;
            }
            self.enabled = self.live[ENABLED];
        }
        if self.enabled != 0 {
            // 0x1002557D: pattern + 2 + 6*step, unbounded: a step past the 16th (a length of
            // 17..255) reads the bytes after the pattern (OB-27)
            let at = pat as usize * PATTERN_LEN + 2 + 6 * step as usize;
            let s: [u8; 6] = std::array::from_fn(|i| self.object_byte(at + i));
            self.note_on(s);
        } else {
            self.note_off();
        }
        self.live[LAST_STEP] = step as u8;
        Ok(())
    }

    /// Slot 2, 0x100255E0: the argument is not read; the bar of the song's position, the pending
    /// pattern and the enable flag.
    fn relocate(&mut self, _tick: i32, now: i32) {
        self.pat_start = Self::bar_of(now);
        // an open gate's pattern instead of the controller's (task-218)
        let p = self.pattern_gate.latch(self.live[PATTERN]);
        if p != self.cur_pattern {
            self.cur_pattern = p;
        }
        self.enabled = self.live[ENABLED];
    }

    /// Slot 3, 0x100255B0. (Note mode's held notes are forgotten: the pattern plays.)
    fn start(&mut self, now: i32) {
        self.wrapped = true;
        self.pat_start = Self::bar_of(now);
        self.held_len = 0;
    }

    /// Slot 4, 0x100106C0: slot 6.
    fn stop(&mut self) {
        self.silence();
    }

    /// Slot 5, 0x10026CC0, then slot 6. The cutoff smoother restarts at 0.5; the 2.0
    /// coefficients, the retrigger flag, the patterns and the pattern position are kept.
    fn reset(&mut self) {
        self.wrapped = false;
        self.slide = false;
        self.pitch_target = 0;
        self.pitch = 0;
        self.last_pos = 0;
        self.acc_coef = 0.0;
        self.o = 0.0;
        self.s = 0.0;
        self.y2 = 0.0;
        self.y1 = 0.0;
        self.amp = 0.0;
        self.gate = 0.0;
        self.amp_fb = 0.0;
        self.amp_in = 0.0;
        self.acc_env = 0.0;
        self.acc_amount = 0.0;
        self.env_decay = 0.0;
        self.env = 0.0;
        self.phase = 0.0;
        self.cs2 = 0.5;
        self.cs1 = 0.5;
        self.gate_off = -1;
        self.live_transpose = 0;
        self.live_bend = 0.0;
        self.live_mod.1 = 0;
        self.live_aftertouch.1 = 0;
        self.live_sustain = false;
        self.silence();
    }

    /// Slot 6, 0x10025630: the slide flag cleared, then note-off. (Note mode's held notes are
    /// forgotten.)
    fn silence(&mut self) {
        self.slide = false;
        self.note_off();
        self.held_len = 0;
        self.dw.reset();
    }

    /// Slot 9, 0x10026B60: entering song mode saves the live block into the pattern-mode copy,
    /// leaving it restores it.
    fn set_song_mode(&mut self, on: bool) {
        if on {
            self.params = self.live;
        } else {
            self.params_live();
        }
        self.song_mode = on;
    }

    /// Msg 39 (0x10025CB0 → `sub_10018EF0`): the parameter block into the pattern-mode copy
    /// and the patterns; in pattern mode the block also goes live (bytes 9..11 included).
    fn data(&mut self, payload: &[u8], song_mode: bool) {
        self.params.copy_from_slice(&payload[..12]);
        self.patterns
            .copy_from_slice(&payload[12..12 + PATTERNS * PATTERN_LEN]);
        if !song_mode {
            self.params_live();
        }
    }

    /// Slot 11, 0x10026180: controllers 0..8 set the live byte. (The "changed" flags at
    /// `+0xC88 + ctrl`, read only by the panel update 0x10026700, are not modelled; the load
    /// accepts no other controller on a 303 track.)
    fn set_param(&mut self, ctrl: u8, value: u8) {
        if (ctrl as usize) <= WAVEFORM {
            self.live[ctrl as usize] = value;
        }
    }

    /// Msg 40 `{ctrl, v}` (0x10025CFC, sender `sub_43EC83`): controllers 0..8 as slot 11
    /// (0x10025D33..0x10025ECD), 9 nothing (0x10025EFB: the last-step byte stays), 10 the unused
    /// live byte 10 (`+0xC86`, 0x10025EFD); then the changed flag `+0xC88 + ctrl` is cleared
    /// (not modelled).
    fn param_message(&mut self, ctrl: u8, value: u8) {
        match ctrl {
            10 => self.live[10] = value,
            _ => self.set_param(ctrl, value),
        }
    }

    fn set_sound_model(&mut self, vintage: bool) {
        self.vintage = vintage;
    }

    fn set_engine303(&mut self, dw303: bool) {
        self.set_engine303(if dw303 {
            Engine303::Dw303
        } else {
            Engine303::Rebirth
        });
    }

    fn set_dw_factor(&mut self, factor: usize) {
        self.dw.voice.set_oversampling(44_100.0, factor);
    }

    fn set_sub303(&mut self, on: bool) {
        self.sub303 = on;
    }

    /// Slot 7 (0x10026C40): controllers 0 and 1 of the track are quantised to 32 * 24 ticks (a
    /// bar, `sub_10021560` → `sub_10014600`).
    fn quantise(&mut self, track: &mut TrackMut) {
        track.set_quant(ENABLED as u8, 32);
        track.set_quant(PATTERN as u8, 32);
    }

    /// Slot 8 (0x10025650): an event at `tick` of every controller 0..8 with the pattern copy's
    /// value (`+0x30`, packed by `sub_10018C60` at 0x10025669) is inserted (`sub_1001F900` →
    /// `sub_10014750`).
    fn insert_pattern(&mut self, track: &mut TrackMut, tick: i32) {
        for c in 0..=WAVEFORM {
            track.insert(tick, c as u8, self.params[c]);
        }
    }
}

impl ChannelDevice for Tb303 {
    /// The gate amp's switch, independent of the mixer volume (the sampler's modulation).
    fn gate_open(&self) -> bool {
        self.gate != 0.0 && self.enabled != 0
    }

    fn playing_pattern(&self) -> Option<u8> {
        Some(self.cur_pattern)
    }

    fn patterns_mut(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.patterns[..])
    }

    fn live_note_on(&mut self, note: u8, velocity: u8) {
        self.key_on(note, velocity);
    }

    fn live_note_off(&mut self, note: u8) {
        self.key_off(note);
    }

    fn live_notes_off(&mut self) {
        self.key_all_off();
    }

    fn live_control(&mut self, control: LiveControl) {
        match control {
            LiveControl::Transpose(semis) => {
                let semis = semis.clamp(-24, 24);
                let delta = semis as i32 - self.live_transpose as i32;
                self.live_transpose = semis;
                if delta != 0 && self.gate != 0.0 {
                    // the sounding note glides to the transposed pitch; the
                    // steps that follow are transposed in `note_on`
                    self.pitch_target = self.pitch_target.wrapping_add((delta * 1024) as u32);
                }
            }
            LiveControl::PitchBend(semis) => {
                self.live_bend = if semis.is_finite() {
                    (semis as f64).clamp(-24.0, 24.0)
                } else {
                    0.0
                };
            }
            LiveControl::ModWheel { target, value } => self.live_mod = (target, value),
            LiveControl::Aftertouch { target, value } => self.live_aftertouch = (target, value),
            LiveControl::Sustain(on) => {
                self.live_sustain = on;
                if !on {
                    self.sustain_release();
                }
            }
            LiveControl::ContinuousVelocity(on) => self.live_continuous_velocity = on,
        }
    }

    /// Not in the original (MIDI standalone R1): a module slot's note (the
    /// `Command::ModuleMidi` queue) plays the voice as [`ChannelDevice::live_note_on`]
    /// does for the fixed rack — a note-on (velocity 1..127) presses the key, a
    /// note-off or a velocity-0 note-on releases it.
    fn midi_event(&mut self, event: &crate::rack::MidiEvent) {
        if event.on && event.velocity > 0 {
            self.live_note_on(event.note, event.velocity);
        } else {
            self.live_note_off(event.note);
        }
    }

    fn gate(&self) -> Gate {
        self.pattern_gate
    }

    fn set_gate(&mut self, g: Gate, c: &GateClock) {
        let old = std::mem::replace(&mut self.pattern_gate, g);
        if !g.starts(&old) {
            // a close: the fade-out and slot 6 are `Frame::block`'s
            return;
        }
        // slot 2 with the gate's pattern; the pending note-off first, as a pattern wrap in
        // slot 1 does
        self.relocate(c.now, c.now);
        if self.gate_off >= 0 {
            self.note_off();
            self.gate_off = -1;
        }
        let base = if self.song_mode { self.pat_start } else { 0 };
        match gate_arm(&self.header(self.cur_pattern), base, c) {
            Ok(()) => {
                self.wrapped = true;
                if c.playing {
                    // a length of 0 changes nothing (the original's step faults before any
                    // store; the gate is not in the original)
                    let _ = self.step(c.now, c.shuffled, c.tempo);
                    // a step entered late: its note ends by the step's end at the latest, so
                    // the next step triggers on time
                    if self.gate_off >= 0 {
                        self.gate_off = self.gate_off.min(self.last_pos / 48 * 48 + 47);
                    }
                }
            }
            Err(v) => {
                // the next step triggers, on time
                self.live[LAST_STEP] = ((v / 48) & 0xFF) as u8;
                self.last_pos = v;
                self.wrapped = false;
            }
        }
    }

    /// Slot 14, 0x10023F10. The DW-303 circuit engine is the main engine;
    /// the ReBirth engines (Vintage/2.0 by the song byte) play when
    /// selected for corpus/compatibility.
    fn process(&mut self, bus: &mut Block, ctx: &BlockContext) {
        match self.engine303 {
            Engine303::Dw303 => self.process_dw(bus),
            Engine303::Rebirth if self.vintage => self.process_vintage(bus, ctx.tables),
            Engine303::Rebirth => self.process_20(bus, ctx.tables),
        }
    }
}
