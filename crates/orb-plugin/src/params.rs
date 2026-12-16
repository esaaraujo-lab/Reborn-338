//! The host parameters (task-197): one per control the plugin's panel shows, mirroring the u8
//! controller it sets (`docs/plugin.md` section 3): continuous for the host over 0..127 and
//! rounded to the integer ([`Spec::continuous`], [`round`]; task-275), stepped otherwise.
//!
//! The table [`SPECS`] is a constant, so the process side reads it without allocating: what each
//! parameter sets ([`Target`]), its range and its default, the device constructors' value
//! (`docs/song_load.md` section 4.9). The ids ([`id`]) are derived from the device and controller
//! numbers and never change: the host saves automation and state under them. New parameters are
//! only ever appended at the end (the mode and the Studio parameters after the released build's
//! 123), never renumbered.

use orb_engine::frame::Engine;
use orb_engine::song::Device;
use orb_engine::studio::StudioParam;
use orb_engine::tr909;
use orb_player::Command;

/// What a parameter sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// The shuffle amount, song msg 35 id 20.
    Shuffle,
    /// The mixer's master level: msg 145 `{0, v}`.
    Master,
    /// The compressor's place (0 off, 1 the master, 2..5 channel 1..4): msg 145 `{1, v}`.
    CompId,
    /// The PCF's place (0 off, 1..4 channel 1..4): msg 145 `{2, v}`.
    PcfId,
    /// Mixer channel `c`'s field `k` (0 on, 1 level, 2 pan, 3 delay send, 4 distortion,
    /// 5 reverb send): msg 147 `{c, k, v}`.
    Channel(u8, u8),
    /// Controller `ctrl` of a device other than the mixer: its `{ctrl, v}` message
    /// (`docs/song_load.md` section 4.10).
    Ctrl(Device, u8),
    /// The pattern/note mode (0 Song, 1 Latch, 2 Gate, 3 Note): no
    /// engine message; the process side reads a change of it as the
    /// mode selector does. Appended after the 123 parameters of the
    /// released build, with the Studio ones below, so no id moved.
    Mode,
    /// One Studio setting: the sampler/707, its bus and own inserts, a
    /// fixed machine's dedicated FX rack, the Master Rack's
    /// bitcrusher, the convolution reverb ([`StudioParam`]).
    Studio(StudioParam),
    /// Master bus parameter `p` of the mastering suite (D-MST-8): 0..46 as in
    /// [`orb_engine::mastering::MASTER_BUS_PARAMS`] — 0 the enable switch, 1
    /// the preset, 2..45 the blocks' knobs. Its command is
    /// [`Command::MasterBus`].
    MasterBus(u8),
    /// Machine strip parameter `p` of machine `m` (0..4: 303-1, 303-2, 808,
    /// 909, sampler), 0..13 as in
    /// [`orb_engine::mastering::MACHINE_STRIP_PARAMS`]. Its command is
    /// [`Command::MachineStrip`].
    MachineStrip(u8, u8),
    /// Voice strip parameter `p` of voice `v` (0..7: BD/SD/CP/OH-CH of the
    /// 808, then of the 909), 0..7 as in
    /// [`orb_engine::mastering::VOICE_STRIP_PARAMS`]. Its command is
    /// [`Command::VoiceStrip`].
    VoiceStrip(u8, u8),
    /// Master Rack parameter `p`, 0..22 as in
    /// [`orb_engine::master_rack::MASTER_RACK_PARAMS`], appended after
    /// the mastering suite's 417. Its command is
    /// [`Command::MasterRack`].
    MasterRack(u8),
}

/// How a parameter's value relates to the engine's byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The byte itself, within the range.
    Value,
    /// A two-position switch: off at 0, on at any other byte (the devices read it so).
    Switch,
    /// The PCF's mode: low-pass only at 1, band-pass at any other byte (`cmp dl, 1` at
    /// 0x10016921, `crates/orb-ui/src/behavior.rs` `switch_position`).
    PcfMode,
}

/// One parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub target: Target,
    pub kind: Kind,
    pub min: u8,
    pub max: u8,
    pub default: u8,
}

impl Spec {
    /// Whether the host sees the parameter as continuous (task-275, `docs/plugin.md` section 3):
    /// a [`Kind::Value`] over 0..=127 (the knobs, faders, levels, pans, sends and the shuffle).
    /// A host draws and plays a stepped parameter's automation as steps (Studio One, GitHub
    /// issue 21); the engine still gets the integer ([`round`]). The switches, the patterns,
    /// the delay steps, the PCF wave and the inserts stay stepped.
    pub const fn continuous(&self) -> bool {
        matches!(self.kind, Kind::Value) && self.min == 0 && self.max == 127
    }
}

/// The integer a continuous parameter's host value `x` stands for: the nearest one, a half
/// rounded away from zero (`f32::round`), within the range; NaN gives the minimum. The engine,
/// the panel and the display get this integer.
pub fn round(s: &Spec, x: f32) -> i32 {
    if x.is_nan() {
        return s.min as i32;
    }
    (x.round() as i32).clamp(s.min as i32, s.max as i32)
}

/// The number of parameters: the 123 of the released build, then the
/// mode and the 126 Studio parameters appended after them (the
/// sampler/707, its bus and own inserts, the four dedicated FX racks,
/// the bitcrusher, the reverb), then the mastering suite's 167
/// (D-MST-8): the master bus's 46, the machine strips' 13 per machine
/// (5 machines) and the voice strips' 7 per voice (8 voices), then the
/// Master Rack's 22. Appended only, so no earlier id moved.
pub const COUNT: usize = 439;

const fn value(target: Target, min: u8, max: u8, default: u8) -> Spec {
    Spec {
        target,
        kind: Kind::Value,
        min,
        max,
        default,
    }
}

const fn switch(target: Target, default: u8) -> Spec {
    Spec {
        target,
        kind: Kind::Switch,
        min: 0,
        max: 1,
        default,
    }
}

/// The 303's controllers 0..8 (`docs/song_load.md` sections 4.6, 4.9).
const fn tb303(d: Device, c: u8) -> Spec {
    let def = orb_engine::tb303::DEFAULT_PARAMS[c as usize];
    match c {
        0 | 8 => switch(Target::Ctrl(d, c), def),
        1 => value(Target::Ctrl(d, c), 0, 31, def),
        _ => value(Target::Ctrl(d, c), 0, 127, def),
    }
}

/// The 808's controllers 0..28; 11, 14, 17, 19 and 21 are the voice switches.
const fn tr808(c: u8) -> Spec {
    let t = Target::Ctrl(Device::Tr808, c);
    let def = orb_engine::tr808::DEFAULT_PARAMS[c as usize];
    match c {
        0 | 11 | 14 | 17 | 19 | 21 => switch(t, def),
        1 => value(t, 0, 31, def),
        _ => value(t, 0, 127, def),
    }
}

/// The 909's controllers 0..29 (in RBS order; the engine's block permutes 20..22).
const fn tr909(c: u8) -> Spec {
    let t = Target::Ctrl(Device::Tr909, c);
    let def = orb_engine::tr909::DEFAULT_PARAMS[tr909::internal_index(c as usize)];
    match c {
        0 => switch(t, def),
        1 => value(t, 0, 31, def),
        _ => value(t, 0, 127, def),
    }
}

/// The effects' controllers.
const fn effect(d: Device, c: u8) -> Spec {
    let t = Target::Ctrl(d, c);
    match d {
        Device::Delay => {
            let def = orb_engine::delay::DEFAULTS[c as usize];
            match c {
                0 | 2 => switch(t, def),
                1 => value(t, 1, 32, def),
                _ => value(t, 0, 127, def),
            }
        }
        Device::Distortion => {
            let def = orb_engine::dist::DEFAULTS[c as usize];
            match c {
                0 => switch(t, def),
                _ => value(t, 0, 127, def),
            }
        }
        Device::Pcf => {
            let def = orb_engine::pcf::DEFAULTS[c as usize];
            match c {
                0 => switch(t, def),
                4 => value(t, 0, 54, def),
                6 => Spec {
                    target: t,
                    kind: Kind::PcfMode,
                    min: 0,
                    max: 1,
                    default: def,
                },
                _ => value(t, 0, 127, def),
            }
        }
        _ => {
            let def = orb_engine::comp::DEFAULTS[c as usize];
            match c {
                0 => switch(t, def),
                _ => value(t, 0, 127, def),
            }
        }
    }
}

/// The sampler row's knobs (the 909-layout parameter bytes of
/// `orb_ui::model::SAMPLER_KNOB_BYTES`, in plate order).
const SAMPLER_KNOBS: [u8; 25] = [
    2, 29, 3, 4, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 20, 23, 24, 25, 26, 27, 28,
];

/// One FX rack knob ([`StudioParam::Fx`]): the switches stepped, the
/// delay steps 0..16, the rest 0..127 with the pan centered.
const fn fx(owner: u8, knob: u8) -> Spec {
    let t = Target::Studio(StudioParam::Fx { owner, knob });
    match knob {
        0 | 5 | 9 | 10 | 13 => switch(t, 0),
        7 => value(t, 0, 127, 64),
        8 => value(t, 0, 16, 0),
        _ => value(t, 0, 127, 0),
    }
}

/// The master bus parameters' defaults (D-MST-8): the bytes of the engine's
/// default settings (`orb_engine::mastering::master_bus_param_byte`), the
/// switches as 0/1 (the host's positions) rather than the engine's 0/127.
/// The test `the_defaults_are_the_new_songs_values` guards them.
const MASTER_BUS_DEFAULTS: [u8; 46] = [
    0, 0, 0, 48, 64, 103, 64, 74, 64, 0, 102, 38, 92, 89, 0, 0, 47, 43, 102, 102, 102, 38, 38, 38,
    64, 64, 64, 110, 102, 0, 0, 0, 0, 0, 64, 0, 71, 64, 0, 124, 116, 0, 75, 0, 1, 0,
];

/// The machine strip parameters' defaults (D-MST-8): the bytes of the
/// engine's default strip settings
/// (`orb_engine::mastering::machine_strip_param_byte`), the switches as 0/1.
/// The same for all five machines.
const MACHINE_STRIP_DEFAULTS: [u8; 13] = [0, 0, 48, 64, 103, 64, 64, 0, 102, 59, 0, 0, 0];

/// The voice strip parameters' defaults (D-MST-8): the bytes of the engine's
/// default strip settings (`orb_engine::mastering::voice_strip_param_byte`),
/// the switches as 0/1. The same for all eight voices.
const VOICE_STRIP_DEFAULTS: [u8; 7] = [0, 0, 48, 64, 102, 0, 0];

/// The Master Rack parameters' defaults: the bytes of the engine's
/// default rack settings
/// (`orb_engine::master_rack::master_rack_param_byte`), the switches
/// as 0/1. The test `the_defaults_are_the_new_songs_values` guards
/// them.
const MASTER_RACK_DEFAULTS: [u8; 22] = [
    0, 64, 1, 41, 1, 64, 64, 64, 64, 64, 64, 64, 1, 64, 1, 71, 0, 127, 0, 1, 77, 64,
];

/// A Master Rack parameter's spec: the switches 0/1, the patch LFO's
/// target 0..2 (Trim/Width/EQ output), the knobs 0..127.
const fn master_rack_spec(p: u8) -> Spec {
    let t = Target::MasterRack(p);
    match p {
        0 | 2 | 4 | 12 | 14 | 16 | 18 => switch(t, MASTER_RACK_DEFAULTS[p as usize]),
        19 => value(t, 0, 2, MASTER_RACK_DEFAULTS[p as usize]),
        _ => value(t, 0, 127, MASTER_RACK_DEFAULTS[p as usize]),
    }
}

/// A mastering suite parameter's spec (D-MST-8): the kind and range of its
/// curve, with the default above. The switches are 0/1; the preset 0..14;
/// the knobs 0..127 (the HPF's byte 0 is off).
const fn mastering_spec(target: Target) -> Spec {
    match target {
        Target::MasterBus(p) => match p {
            0 | 9 | 15 | 29 | 32 | 35 | 38 | 41 | 44 | 45 => {
                switch(target, MASTER_BUS_DEFAULTS[p as usize])
            }
            1 => value(target, 0, 14, MASTER_BUS_DEFAULTS[p as usize]),
            _ => value(target, 0, 127, MASTER_BUS_DEFAULTS[p as usize]),
        },
        Target::MachineStrip(_, p) => match p {
            0 | 7 | 10 | 12 => switch(target, MACHINE_STRIP_DEFAULTS[p as usize]),
            _ => value(target, 0, 127, MACHINE_STRIP_DEFAULTS[p as usize]),
        },
        Target::VoiceStrip(_, p) => match p {
            0 | 6 => switch(target, VOICE_STRIP_DEFAULTS[p as usize]),
            _ => value(target, 0, 127, VOICE_STRIP_DEFAULTS[p as usize]),
        },
        _ => value(target, 0, 127, 0),
    }
}

const fn build() -> [Spec; COUNT] {
    // index 0 the shuffle, the song constructor's value (the sequencer's ctor state); the fill
    // is overwritten by every other entry below
    let mut s = [value(Target::Shuffle, 0, 127, 64); COUNT];
    let mut i = 1;
    // the mixer: the constructor's values (`sub_10019CC0`, `sub_10019D50`)
    s[i] = value(Target::Master, 0, 127, 100);
    s[i + 1] = value(Target::CompId, 0, 5, 0);
    s[i + 2] = value(Target::PcfId, 0, 4, 0);
    i += 3;
    let mut c = 0;
    while c < 4 {
        s[i] = switch(Target::Channel(c, 0), 1);
        s[i + 1] = value(Target::Channel(c, 1), 0, 127, 100);
        s[i + 2] = value(Target::Channel(c, 2), 0, 127, 64);
        s[i + 3] = value(Target::Channel(c, 3), 0, 127, 0);
        s[i + 4] = switch(Target::Channel(c, 4), 0);
        s[i + 5] = value(Target::Channel(c, 5), 0, 127, 0);
        i += 6;
        c += 1;
    }
    let mut c = 0;
    while c <= 8 {
        s[i] = tb303(Device::Tb303_1, c);
        i += 1;
        c += 1;
    }
    let mut c = 0;
    while c <= 8 {
        s[i] = tb303(Device::Tb303_2, c);
        i += 1;
        c += 1;
    }
    let mut c = 0;
    while c <= 28 {
        s[i] = tr808(c);
        i += 1;
        c += 1;
    }
    let mut c = 0;
    while c <= 29 {
        s[i] = tr909(c);
        i += 1;
        c += 1;
    }
    let effects = [
        (Device::Delay, 5),
        (Device::Distortion, 3),
        (Device::Pcf, 7),
        (Device::Compressor, 3),
    ];
    let mut e = 0;
    while e < effects.len() {
        let (d, n) = effects[e];
        let mut c = 0;
        while c < n {
            s[i] = effect(d, c);
            i += 1;
            c += 1;
        }
        e += 1;
    }
    // appended after the released build's 123, in this order forever:
    // the mode, then the Studio parameters. Their defaults are the
    // default Studio settings' integers (`StudioParam::default_value`,
    // checked by the tests), so a new instance changes nothing.
    s[i] = value(Target::Mode, 0, 3, 0);
    i += 1;
    s[i] = value(Target::Studio(StudioParam::SamplerPattern), 0, 31, 0);
    i += 1;
    let mut k = 0;
    while k < SAMPLER_KNOBS.len() {
        let byte = SAMPLER_KNOBS[k];
        s[i] = value(
            Target::Studio(StudioParam::SamplerKnob(byte)),
            0,
            127,
            tr909::DEFAULT_PARAMS[byte as usize],
        );
        i += 1;
        k += 1;
    }
    let mut f = 0;
    while f < 8 {
        let t = Target::Studio(StudioParam::SamplerBus(f));
        s[i] = match f {
            0 => switch(t, 1),
            1 | 2 => value(t, 0, 127, 64),
            5..=7 => switch(t, 0),
            _ => value(t, 0, 127, 0),
        };
        i += 1;
        f += 1;
    }
    // each fixed machine's dedicated rack (303-1, 303-2, 808, 909),
    // then the sampler's own inserts
    let mut owner = 0;
    while owner <= 4 {
        let o = if owner == 4 {
            orb_engine::studio::FX_SAMPLER
        } else {
            owner
        };
        let mut knob = 0;
        while knob < 16 {
            s[i] = fx(o, knob);
            i += 1;
            knob += 1;
        }
        owner += 1;
    }
    let mut f = 0;
    while f < 6 {
        let t = Target::Studio(StudioParam::Bitcrush(f));
        s[i] = match f {
            0 => switch(t, 0),
            1 => value(t, 0, 2, 0),
            2 => value(t, 0, 127, 44),
            3 => value(t, 1, 16, 8),
            4 => value(t, 0, 127, 64),
            _ => value(t, 0, 127, 102),
        };
        i += 1;
        f += 1;
    }
    let mut f = 0;
    while f < 6 {
        let t = Target::Studio(StudioParam::Reverb(f));
        s[i] = match f {
            0 => switch(t, 1),
            1 => value(t, 0, 127, 32),
            2 => value(t, 0, 127, 11),
            3 => value(t, 0, 127, 54),
            4 => value(t, 0, 127, 89),
            _ => value(t, 0, 127, 64),
        };
        i += 1;
        f += 1;
    }
    // the mastering suite (D-MST-8): the master bus's 46, the machine strips'
    // 13 per machine (5 machines) and the voice strips' 7 per voice (8 voices),
    // in the order `orb_engine::mastering` lists their parameters
    let mut p = 0;
    while p < orb_engine::mastering::MASTER_BUS_PARAMS {
        s[i] = mastering_spec(Target::MasterBus(p as u8));
        i += 1;
        p += 1;
    }
    let mut m = 0;
    while m < 5 {
        let mut p = 0;
        while p < orb_engine::mastering::MACHINE_STRIP_PARAMS {
            s[i] = mastering_spec(Target::MachineStrip(m as u8, p as u8));
            i += 1;
            p += 1;
        }
        m += 1;
    }
    let mut v = 0;
    while v < 8 {
        let mut p = 0;
        while p < orb_engine::mastering::VOICE_STRIP_PARAMS {
            s[i] = mastering_spec(Target::VoiceStrip(v as u8, p as u8));
            i += 1;
            p += 1;
        }
        v += 1;
    }
    // the Master Rack's 22, appended after the mastering suite's 417
    let mut p = 0;
    while p < orb_engine::master_rack::MASTER_RACK_PARAMS {
        s[i] = master_rack_spec(p as u8);
        i += 1;
        p += 1;
    }
    assert!(i == COUNT);
    s
}

/// Every parameter, in the host's display order.
pub const SPECS: [Spec; COUNT] = build();

/// The parameter's stable id: `g20` the shuffle (its song msg 35 id; `g1`, the mode's until
/// task-217, is not used), `d<device>c<controller>` the others, with the device's id
/// (`orb_engine::song::Device`) and for the mixer the byte's offset in its msg-41 block (0 master,
/// 1 compressor, 2 PCF, `5 + 6c + k` channel c's field k), which is the controller number where the
/// byte has one. The appended Studio parameters: `mode`, `707p` the sampler's pattern,
/// `707k<byte>` its knobs, `707b<field>` its bus, `fx<owner>k<knob>` an FX rack (owner 0..3 the
/// fixed machines, 4 the sampler's own inserts), `bc<field>` the bitcrusher, `rv<field>` the
/// reverb. Six characters at most (nice-plug's limit).
pub fn id(t: Target) -> String {
    match t {
        Target::Shuffle => "g20".into(),
        Target::Master => "d0c0".into(),
        Target::CompId => "d0c1".into(),
        Target::PcfId => "d0c2".into(),
        Target::Channel(c, k) => format!("d0c{}", 5 + 6 * c + k),
        Target::Ctrl(d, c) => format!("d{}c{c}", d.id()),
        Target::Mode => "mode".into(),
        Target::Studio(p) => match p {
            StudioParam::SamplerPattern => "707p".into(),
            StudioParam::SamplerKnob(byte) => format!("707k{byte}"),
            StudioParam::SamplerBus(f) => format!("707b{f}"),
            StudioParam::Fx { owner, knob } => format!("fx{owner}k{knob}"),
            StudioParam::Bitcrush(f) => format!("bc{f}"),
            StudioParam::Reverb(f) => format!("rv{f}"),
        },
        // the mastering suite (D-MST-8): the parameter numbers are the ids,
        // so a host's saved automation keeps working
        Target::MasterBus(p) => format!("mb{p}"),
        Target::MachineStrip(m, p) => format!("ms{m}p{p}"),
        Target::VoiceStrip(v, p) => format!("vs{v}p{p}"),
        Target::MasterRack(p) => format!("mr{p}"),
    }
}

/// The host's group of a parameter.
pub fn group(t: Target) -> &'static str {
    match t {
        Target::Shuffle | Target::Mode => "Transport",
        Target::Master | Target::CompId | Target::PcfId | Target::Channel(..) => "Mixer",
        Target::Ctrl(d, _) => device_name(d),
        Target::Studio(p) => match p {
            StudioParam::SamplerPattern
            | StudioParam::SamplerKnob(_)
            | StudioParam::SamplerBus(_) => "707",
            StudioParam::Fx { owner, .. } => match owner {
                0 => "303-1 FX",
                1 => "303-2 FX",
                2 => "808 FX",
                3 => "909 FX",
                _ => "707 FX",
            },
            StudioParam::Bitcrush(_) => "Master Rack",
            StudioParam::Reverb(_) => "Reverb",
        },
        Target::MasterBus(_) => "Master Bus",
        Target::MachineStrip(m, _) => [
            "303-1 Strip",
            "303-2 Strip",
            "808 Strip",
            "909 Strip",
            "Sampler Strip",
        ][m as usize],
        Target::VoiceStrip(v, _) => [
            "808 BD Strip",
            "808 SD Strip",
            "808 CP Strip",
            "808 Hats Strip",
            "909 BD Strip",
            "909 SD Strip",
            "909 CP Strip",
            "909 Hats Strip",
        ][v as usize],
        Target::MasterRack(_) => "Master Rack",
    }
}

fn device_name(d: Device) -> &'static str {
    match d {
        Device::Mixer => "Mixer",
        Device::Tb303_1 => "303-1",
        Device::Tb303_2 => "303-2",
        Device::Tr808 => "808",
        Device::Tr909 => "909",
        Device::Delay => "Delay",
        Device::Distortion => "Distortion",
        Device::Pcf => "PCF",
        Device::Compressor => "Compressor",
    }
}

const TB303: [&str; 9] = [
    "On",
    "Pattern",
    "Tune",
    "Cutoff",
    "Resonance",
    "Env Mod",
    "Decay",
    "Accent",
    "Waveform",
];

const TR808: [&str; 29] = [
    "On",
    "Pattern",
    "Accent",
    "BD Level",
    "BD Tone",
    "BD Decay",
    "SD Level",
    "SD Tone",
    "SD Snappy",
    "LT Level",
    "LT Tuning",
    "LT/LC Switch",
    "MT Level",
    "MT Tuning",
    "MT/MC Switch",
    "HT Level",
    "HT Tuning",
    "HT/HC Switch",
    "RS Level",
    "RS/CL Switch",
    "CP Level",
    "CP/MA Switch",
    "CB Level",
    "CY Level",
    "CY Tone",
    "CY Decay",
    "OH Level",
    "OH Decay",
    "CH Level",
];

const TR909: [&str; 30] = [
    "On",
    "Pattern",
    "Accent",
    "BD Level",
    "BD Tune",
    "BD Attack",
    "BD Decay",
    "SD Level",
    "SD Tune",
    "SD Tone",
    "SD Snappy",
    "LT Level",
    "LT Tune",
    "LT Decay",
    "MT Level",
    "MT Tune",
    "MT Decay",
    "HT Level",
    "HT Tune",
    "HT Decay",
    "RS Level",
    "CP Level",
    "HH Level",
    "CH Decay",
    "OH Decay",
    "CC Level",
    "CC Tune",
    "RC Level",
    "RC Tune",
    "Flam",
];

const FX_KNOBS: [&str; 16] = [
    "PCF On",
    "PCF Frequency",
    "PCF Resonance",
    "PCF Amount",
    "PCF Decay",
    "Delay On",
    "Delay Feedback",
    "Delay Pan",
    "Delay Steps",
    "Delay Triplets",
    "Distortion On",
    "Distortion Amount",
    "Distortion Shape",
    "Compressor On",
    "Compressor Ratio",
    "Compressor Threshold",
];

/// The master bus parameters' names, in parameter order (D-MST-8).
const MASTER_BUS_NAMES: [&str; 46] = [
    "On",
    "Preset",
    "HPF",
    "Peak Freq",
    "Peak Gain",
    "Peak 2 Freq",
    "Peak 2 Gain",
    "Shelf Freq",
    "Shelf Gain",
    "EQ Bypass",
    "Glue Threshold",
    "Glue Ratio",
    "Glue Attack",
    "Glue Release",
    "Glue Makeup",
    "Glue Bypass",
    "MB Low Xover",
    "MB High Xover",
    "MB Low Threshold",
    "MB Mid Threshold",
    "MB High Threshold",
    "MB Low Ratio",
    "MB Mid Ratio",
    "MB High Ratio",
    "MB Low Gain",
    "MB Mid Gain",
    "MB High Gain",
    "MB Attack",
    "MB Release",
    "MB Bypass",
    "Sat Drive",
    "Sat Mix",
    "Sat Bypass",
    "Clip Drive",
    "Clip Knee",
    "Clip Bypass",
    "Mono Below",
    "Width",
    "Imager Bypass",
    "Ceiling Club",
    "Ceiling Streaming",
    "Target",
    "Limiter Release",
    "Limiter Input",
    "True Peak",
    "Limiter Bypass",
];

/// The machine strip parameters' names, in parameter order (D-MST-8).
const MACHINE_STRIP_NAMES: [&str; 13] = [
    "On",
    "HPF",
    "Peak 1 Freq",
    "Peak 1 Gain",
    "Peak 2 Freq",
    "Peak 2 Gain",
    "Shelf Gain",
    "EQ Bypass",
    "Comp Threshold",
    "Comp Ratio",
    "Comp Bypass",
    "Sat Drive",
    "Sat Bypass",
];

/// The voice strip parameters' names, in parameter order (D-MST-8).
const VOICE_STRIP_NAMES: [&str; 7] = [
    "On",
    "HPF",
    "Peak Freq",
    "Peak Gain",
    "Comp Threshold",
    "Sat Drive",
    "Bypass",
];

/// The Master Rack parameters' names, in parameter order.
const MASTER_RACK_NAMES: [&str; 22] = [
    "On",
    "Trim",
    "Sub Clean On",
    "Sub Clean Cutoff",
    "EQ On",
    "EQ Output",
    "EQ Band 1 Gain",
    "EQ Band 2 Gain",
    "EQ Band 3 Gain",
    "EQ Band 4 Gain",
    "EQ Band 5 Gain",
    "EQ Band 6 Gain",
    "Stereo On",
    "Stereo Width",
    "Bass Mono On",
    "Bass Mono Freq",
    "Vinyl On",
    "Vinyl Mix",
    "LFO On",
    "LFO Target",
    "LFO Rate",
    "LFO Depth",
];

/// The machines a machine strip belongs to, in machine order.
const MACHINE_NAMES: [&str; 5] = ["303-1", "303-2", "808", "909", "Sampler"];

/// The voices a voice strip belongs to, in voice order.
const VOICE_NAMES: [&str; 8] = [
    "808 BD", "808 SD", "808 CP", "808 Hats", "909 BD", "909 SD", "909 CP", "909 Hats",
];

/// The master bus presets' names, in preset order (0 none).
const PRESET_NAMES: [&str; 15] = [
    "None",
    "Hard Techno",
    "Techno",
    "Drum and Bass",
    "House",
    "Acid",
    "Hardstyle",
    "Trance",
    "Psytrance",
    "Electro",
    "Dubstep",
    "Minimal Deep",
    "Melodic Techno",
    "Liquid DnB",
    "Neurofunk",
];

/// The parameter's name, with its device: "303-1 Cutoff".
pub fn name(t: Target) -> String {
    let ctrl = |d: Device, c: u8| -> &'static str {
        let c = c as usize;
        match d {
            Device::Tb303_1 | Device::Tb303_2 => TB303[c],
            Device::Tr808 => TR808[c],
            Device::Tr909 => TR909[c],
            Device::Delay => ["On", "Steps", "Sixteenths", "Feedback", "Pan"][c],
            Device::Distortion => ["On", "Amount", "Shape"][c],
            Device::Pcf => [
                "On",
                "Frequency",
                "Resonance",
                "Amount",
                "Wave",
                "Decay",
                "Low-Pass",
            ][c],
            Device::Compressor => ["On", "Ratio", "Threshold"][c],
            Device::Mixer => "",
        }
    };
    match t {
        Target::Shuffle => "Shuffle".into(),
        Target::Master => "Master Level".into(),
        Target::CompId => "Compressor Insert".into(),
        Target::PcfId => "PCF Insert".into(),
        Target::Channel(c, k) => {
            let f = [
                "On",
                "Level",
                "Pan",
                "Delay Send",
                "Distortion",
                "Reverb Send",
            ][k as usize];
            format!("Channel {} {f}", c + 1)
        }
        Target::Ctrl(d, c) => format!("{} {}", device_name(d), ctrl(d, c)),
        Target::Mode => "Mode".into(),
        Target::Studio(p) => match p {
            StudioParam::SamplerPattern => "707 Pattern".into(),
            StudioParam::SamplerKnob(byte) => {
                // the byte's controller (20..22 are permuted), whose
                // 909 name the sampler row keeps
                let c = match byte {
                    20 => 22,
                    21 => 20,
                    22 => 21,
                    b => b,
                };
                format!("707 {}", TR909[c as usize])
            }
            StudioParam::SamplerBus(f) => format!(
                "707 {}",
                [
                    "On",
                    "Level",
                    "Pan",
                    "Delay Send",
                    "Reverb Send",
                    "Distortion",
                    "PCF",
                    "Compressor",
                ][f as usize]
            ),
            StudioParam::Fx { owner, knob } => {
                let who = ["303-1", "303-2", "808", "909", "707"][owner as usize];
                format!("{who} FX {}", FX_KNOBS[knob as usize])
            }
            StudioParam::Bitcrush(f) => format!(
                "Bitcrusher {}",
                ["On", "Mode", "Rate", "Bits", "Mix", "Level"][f as usize]
            ),
            StudioParam::Reverb(f) => format!(
                "Reverb {}",
                ["On", "Return", "Predelay", "Low Cut", "High Cut", "Width"][f as usize]
            ),
        },
        Target::MasterBus(p) => format!("Master Bus {}", MASTER_BUS_NAMES[p as usize]),
        Target::MachineStrip(m, p) => format!(
            "{} Strip {}",
            MACHINE_NAMES[m as usize], MACHINE_STRIP_NAMES[p as usize]
        ),
        Target::VoiceStrip(v, p) => format!(
            "{} Strip {}",
            VOICE_NAMES[v as usize], VOICE_STRIP_NAMES[p as usize]
        ),
        Target::MasterRack(p) => format!("Master Rack {}", MASTER_RACK_NAMES[p as usize]),
    }
}

/// The value's text in the host: the switches' positions by name, the patterns as A1..D8, the
/// inserts by place; the plain number otherwise.
pub fn display(s: &Spec, v: i32) -> String {
    let two = |off: &str, on: &str| if v != 0 { on.into() } else { off.into() };
    match s.target {
        // the master bus's preset by name (0 none, 1..14 the styles)
        Target::MasterBus(1) => PRESET_NAMES
            .get(v as usize)
            .copied()
            .unwrap_or("None")
            .into(),
        // the master bus's loudness target (D-MST-6)
        Target::MasterBus(41) => two("Club", "Streaming"),
        // the patch LFO's target
        Target::MasterRack(19) => ["Trim", "Width", "EQ Output"][v.clamp(0, 2) as usize].into(),
        Target::CompId => match v {
            0 => "Off".into(),
            1 => "Master".into(),
            n => format!("Channel {}", n - 1),
        },
        Target::PcfId => match v {
            0 => "Off".into(),
            n => format!("Channel {n}"),
        },
        Target::Ctrl(Device::Tb303_1 | Device::Tb303_2, 8) => two("Saw", "Square"),
        Target::Ctrl(Device::Tr808, 11 | 14 | 17) => two("Conga", "Tom"),
        Target::Ctrl(Device::Tr808, 19) => two("Claves", "Rim Shot"),
        Target::Ctrl(Device::Tr808, 21) => two("Maracas", "Clap"),
        Target::Ctrl(Device::Delay, 2) => two("Triplets", "Sixteenths"),
        Target::Ctrl(Device::Pcf, 6) => two("Band-Pass", "Low-Pass"),
        Target::Ctrl(Device::Tb303_1 | Device::Tb303_2 | Device::Tr808 | Device::Tr909, 1) => {
            format!("{}{}", (b'A' + (v / 8) as u8) as char, v % 8 + 1)
        }
        Target::Mode => ["Song", "Latch", "Gate", "Note"][v.clamp(0, 3) as usize].into(),
        Target::Studio(StudioParam::SamplerPattern) => {
            format!("{}{}", (b'A' + (v / 8) as u8) as char, v % 8 + 1)
        }
        Target::Studio(StudioParam::Bitcrush(1)) => {
            ["Bitcrush", "High Crush", "Sine Crush"][v.clamp(0, 2) as usize].into()
        }
        _ if s.kind != Kind::Value => two("Off", "On"),
        _ => v.to_string(),
    }
}

/// The value of a parameter's text ([`display`]'s, or a number).
pub fn parse(s: &Spec, text: &str) -> Option<i32> {
    let t = text.trim();
    if let Ok(n) = t.parse::<i32>() {
        return Some(n.clamp(s.min as i32, s.max as i32));
    }
    (s.min as i32..=s.max as i32).find(|&v| display(s, v).eq_ignore_ascii_case(t))
}

/// The engine's byte for a parameter in `e`: the live value the panel shows (`None` for a
/// drum machine without samples, which has no live block).
pub fn engine_byte(e: &Engine, t: Target) -> Option<u8> {
    let d = &e.frame.devices;
    let m = &d.mixer.live;
    Some(match t {
        Target::Shuffle => e.frame.seq.globals.shuffle,
        Target::Master => m.master,
        Target::CompId => m.comp_id,
        Target::PcfId => m.pcf_id,
        Target::Channel(c, k) => {
            let ch = &m.channels[c as usize];
            [
                ch.enabled,
                ch.level,
                ch.pan,
                ch.send,
                ch.dist,
                ch.reverb_send,
            ][k as usize]
        }
        Target::Ctrl(dev, c) => {
            let c = c as usize;
            let (block, i) = match dev {
                Device::Tb303_1 | Device::Tb303_2 | Device::Tr808 => {
                    (d.channels[dev as usize - 1].live(), c)
                }
                Device::Tr909 => (d.channels[3].live(), tr909::internal_index(c)),
                Device::Delay => (d.delay.live(), c),
                Device::Distortion => (d.dist.live(), c),
                Device::Pcf => (d.pcf.live(), c),
                Device::Compressor => (d.comp.live(), c),
                Device::Mixer => return None,
            };
            *block.get(i)?
        }
        // the mode is the instance's, not the engine's byte
        Target::Mode => return None,
        Target::Studio(p) => {
            let v = match &e.frame.studio {
                Some(studio) => p.get(&studio.settings),
                None => p.default_value(),
            };
            v.clamp(0, 127) as u8
        }
        // the mastering suite (D-MST-8): the frame's settings are live; the
        // sampler's strip lives in the Studio, and without one it is at its
        // defaults (off)
        Target::MasterBus(p) => {
            orb_engine::mastering::master_bus_param_byte(&e.frame.master_bus_settings, p)
        }
        Target::MachineStrip(m, p) => {
            if m < 4 {
                orb_engine::mastering::machine_strip_param_byte(
                    &e.frame.machine_strip_settings.strips[m as usize],
                    p,
                )
            } else {
                let s = e
                    .frame
                    .studio
                    .as_ref()
                    .map(|st| st.settings.machine_strips.strips[4])
                    .unwrap_or_default();
                orb_engine::mastering::machine_strip_param_byte(&s, p)
            }
        }
        Target::VoiceStrip(v, p) => orb_engine::mastering::voice_strip_param_byte(
            &e.frame.voice_strip_settings.strips[v as usize],
            p,
        ),
        Target::MasterRack(p) => {
            orb_engine::master_rack::master_rack_param_byte(&e.frame.master_rack_settings, p)
        }
    })
}

/// The parameter value that stands for the engine's byte `b`: the switch position it plays,
/// or the byte within the range.
pub fn value_of(s: &Spec, b: u8) -> i32 {
    match s.kind {
        Kind::Switch => (b != 0) as i32,
        Kind::PcfMode => (b == 1) as i32,
        Kind::Value => b.clamp(s.min, s.max) as i32,
    }
}

/// The parameter a panel message sets and its value (the editor, task-201): the index in
/// [`SPECS`] and [`value_of`] the message's byte. `None` for a message that is no parameter's.
pub fn of_command(c: &Command) -> Option<(usize, i32)> {
    if let Command::StudioParam { param, value } = *c {
        let i = SPECS
            .iter()
            .position(|s| s.target == Target::Studio(param))?;
        return Some((i, value.clamp(SPECS[i].min as i32, SPECS[i].max as i32)));
    }
    let (target, b) = match *c {
        Command::Shuffle(v) => (Target::Shuffle, v),
        Command::MixerGlobal { id: 0, value } => (Target::Master, value),
        Command::MixerGlobal { id: 1, value } => (Target::CompId, value),
        Command::MixerGlobal { id: 2, value } => (Target::PcfId, value),
        Command::MixerChannel {
            channel,
            field,
            value,
        } => (Target::Channel(channel, field), value),
        Command::DeviceParam {
            device,
            ctrl,
            value,
        } => (Target::Ctrl(device, ctrl), value),
        Command::MasterBus { param, value } => (Target::MasterBus(param), value),
        Command::MachineStrip {
            machine,
            param,
            value,
        } => (Target::MachineStrip(machine, param), value),
        Command::VoiceStrip {
            voice,
            param,
            value,
        } => (Target::VoiceStrip(voice, param), value),
        Command::MasterRack { param, value } => (Target::MasterRack(param), value),
        _ => return None,
    };
    let i = SPECS.iter().position(|s| s.target == target)?;
    Some((i, value_of(&SPECS[i], b)))
}

/// The panel's message for a parameter value, as a player command
/// (`None` for the mode, which is the instance's, not the engine's).
pub fn command(s: &Spec, v: i32) -> Option<Command> {
    let value = v.clamp(s.min as i32, s.max as i32) as u8;
    Some(match s.target {
        Target::Shuffle => Command::Shuffle(value),
        Target::Master => Command::MixerGlobal { id: 0, value },
        Target::CompId => Command::MixerGlobal { id: 1, value },
        Target::PcfId => Command::MixerGlobal { id: 2, value },
        Target::Channel(channel, field) => Command::MixerChannel {
            channel,
            field,
            value,
        },
        Target::Ctrl(device, ctrl) => Command::DeviceParam {
            device,
            ctrl,
            value,
        },
        Target::Mode => return None,
        Target::Studio(param) => Command::StudioParam {
            param,
            value: i32::from(value),
        },
        Target::MasterBus(param) => Command::MasterBus { param, value },
        Target::MachineStrip(machine, param) => Command::MachineStrip {
            machine,
            param,
            value,
        },
        Target::VoiceStrip(voice, param) => Command::VoiceStrip {
            voice,
            param,
            value,
        },
        Target::MasterRack(param) => Command::MasterRack { param, value },
    })
}
