//! The shared live-performance MIDI core of the standalone and the Live PA.
//!
//! One [`LiveRig`] owns one instance (the standalone) or two (the Live PA).
//! It is source-aware: every input port keeps its own parser, a persisted
//! role (BCD controller, keyboard, generic controller, clock) and a visible
//! destination (the focused instance/instrument, a fixed instance, or
//! channels 1-5 / 6-10). A generic keyboard therefore never fires the BCD
//! map, and a BCD button never becomes a live note.
//!
//! The musical behavior is the plugin's P0+P1 behavior, per instance:
//! Song/Latch/Gate/Note modes, a held 303 note transposing the playing
//! pattern, 808/909 hits and 707 lane auditions over the pattern, section
//! CCs (the GM aliases 74/71/75/7/10 plus the section's own Standard
//! Mapping knobs), pitch bend, mod wheel, aftertouch and sustain pedal.
//! MIDI Learn (the P2 design) binds a source/channel/CC-or-note to a named
//! instance/instrument target, with soft takeover on knobs; a binding
//! consumes its message. The external MIDI clock is followed through the
//! one [`ClockSync`] here — there is no second clock in a router.
//!
//! The rig never touches audio, a panel or a file: it returns
//! [`LiveEffect`]s and the app applies them to its instance(s). That is the
//! parity path: a correction here is a correction in both apps.

use std::collections::HashMap;

use orb_engine::frame::{Gate, LiveControl, LiveModTarget};
use orb_engine::song::Device;

use crate::midi::{Action, ClockSync, Message, Parser, StandardMapping, section_control_change};
use crate::{Command, Snapshot};

/// The five instruments of one instance, in channel order (MIDI channels
/// 1-5 of the instance; 6-10 in the Live PA are the second instance's).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LiveInstrument {
    Tb303_1,
    Tb303_2,
    Tr808,
    Tr909,
    Tr707,
}

impl LiveInstrument {
    pub const ALL: [Self; 5] = [
        Self::Tb303_1,
        Self::Tb303_2,
        Self::Tr808,
        Self::Tr909,
        Self::Tr707,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Tb303_1 => 0,
            Self::Tb303_2 => 1,
            Self::Tr808 => 2,
            Self::Tr909 => 3,
            Self::Tr707 => 4,
        }
    }

    pub fn from_index(i: usize) -> Option<Self> {
        Self::ALL.get(i).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tb303_1 => "303-1",
            Self::Tb303_2 => "303-2",
            Self::Tr808 => "808",
            Self::Tr909 => "909",
            Self::Tr707 => "707",
        }
    }

    /// The engine device; the 707 is the Studio sampler and has none.
    pub fn device(self) -> Option<Device> {
        match self {
            Self::Tb303_1 => Some(Device::Tb303_1),
            Self::Tb303_2 => Some(Device::Tb303_2),
            Self::Tr808 => Some(Device::Tr808),
            Self::Tr909 => Some(Device::Tr909),
            Self::Tr707 => None,
        }
    }

    pub fn is_303(self) -> bool {
        matches!(self, Self::Tb303_1 | Self::Tb303_2)
    }

    /// The highest voice/lane the jog selects (808: 0 AC, 1..=11 BD..CH;
    /// 909/707: 0..=10 BD..RC; the 303s select patterns, not voices).
    pub fn voice_max(self) -> u8 {
        match self {
            Self::Tb303_1 | Self::Tb303_2 => 0,
            Self::Tr808 => 11,
            Self::Tr909 | Self::Tr707 => 10,
        }
    }

    /// The GM note that hits voice/lane `voice` (the audition note).
    pub fn voice_note(self, voice: u8) -> u8 {
        // 808 voices: 0 AC (the BD note), 1..=11 BD SD LT MT HT RS CP CY CB OH CH.
        const NOTES_808: [u8; 12] = [36, 36, 38, 43, 47, 50, 37, 39, 56, 49, 46, 42];
        // 909/707 lanes: BD SD LT MT HT RS CP CH OH CC RC.
        const NOTES_909: [u8; 11] = [36, 38, 43, 47, 50, 37, 39, 42, 46, 49, 51];
        match self {
            Self::Tr808 => NOTES_808[(voice as usize).min(11)],
            Self::Tr909 | Self::Tr707 => NOTES_909[(voice as usize).min(10)],
            _ => 36,
        }
    }
}

/// How notes behave, as in the plugin (P0+P1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LiveMode {
    /// The song plays; a held 303 note transposes its pattern, drum notes
    /// hit over the pattern, 707 notes audition lanes over the pattern.
    #[default]
    Song,
    /// Notes 0..=31 select the pattern (latched); higher 303 notes transpose.
    Latch,
    /// Held notes 0..=31 open the pattern gate; higher 303 notes transpose.
    Gate,
    /// The song is stopped and the notes play the instrument itself.
    Note,
}

impl LiveMode {
    pub const ALL: [Self; 4] = [Self::Song, Self::Latch, Self::Gate, Self::Note];

    pub fn name(self) -> &'static str {
        match self {
            Self::Song => "Song",
            Self::Latch => "Latch",
            Self::Gate => "Gate",
            Self::Note => "Note",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Song => "song",
            Self::Latch => "latch",
            Self::Gate => "gate",
            Self::Note => "note",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.code() == s)
    }
}

/// One instance's live settings (the plugin's live settings, per instance).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveSettings {
    pub mode: LiveMode,
    /// Section CCs and the remote channel's Standard Mapping act.
    pub remote_enabled: bool,
    /// The Standard Mapping channel, 0-based; never a section channel
    /// (clamped to 5..=15, MIDI channels 6..16).
    pub remote_channel: u8,
    /// A keyboard aimed at the focus plays the focused instrument whatever
    /// channel it sends on.
    pub omni_focus: bool,
    /// The transpose stays after the note is released.
    pub transpose_latch: bool,
    /// Pitch bend range in semitones (2 or 12).
    pub bend_range: u8,
    pub mod_target: LiveModTarget,
    pub aftertouch_target: LiveModTarget,
    /// Drum accent follows velocity continuously instead of the binary
    /// threshold at 100.
    pub continuous_velocity: bool,
}

impl Default for LiveSettings {
    fn default() -> Self {
        Self {
            mode: LiveMode::Song,
            remote_enabled: true,
            remote_channel: 15,
            omni_focus: false,
            transpose_latch: false,
            bend_range: 2,
            mod_target: LiveModTarget::Cutoff,
            aftertouch_target: LiveModTarget::Cutoff,
            continuous_velocity: false,
        }
    }
}

impl LiveSettings {
    pub fn sanitized(mut self) -> Self {
        self.remote_channel = self.remote_channel.clamp(5, 15);
        if self.bend_range != 12 {
            self.bend_range = 2;
        }
        self
    }

    /// The persisted form (settings files / learn.json): comma-separated,
    /// tolerant on the way back.
    pub fn code(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{}",
            self.mode.code(),
            self.remote_enabled as u8,
            self.remote_channel,
            self.omni_focus as u8,
            self.transpose_latch as u8,
            self.bend_range,
            self.mod_target.to_u8(),
            self.aftertouch_target.to_u8(),
            self.continuous_velocity as u8,
        )
    }

    pub fn from_code(s: &str) -> Option<Self> {
        let mut it = s.split(',');
        let mode = LiveMode::from_code(it.next()?)?;
        let num = |it: &mut std::str::Split<'_, char>| it.next()?.parse::<u8>().ok();
        Some(
            Self {
                mode,
                remote_enabled: num(&mut it)? != 0,
                remote_channel: num(&mut it)?,
                omni_focus: num(&mut it)? != 0,
                transpose_latch: num(&mut it)? != 0,
                bend_range: num(&mut it)?,
                mod_target: LiveModTarget::from_u8(num(&mut it)?)?,
                aftertouch_target: LiveModTarget::from_u8(num(&mut it)?)?,
                continuous_velocity: num(&mut it)? != 0,
            }
            .sanitized(),
        )
    }
}

/// What a physical input port is. Persisted per port name by the apps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SourceRole {
    Bcd3000,
    Bcd2000,
    Keyboard,
    #[default]
    Generic,
    Clock,
}

impl SourceRole {
    pub const ALL: [Self; 5] = [
        Self::Bcd3000,
        Self::Bcd2000,
        Self::Keyboard,
        Self::Generic,
        Self::Clock,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bcd3000 => "BCD3000",
            Self::Bcd2000 => "BCD2000",
            Self::Keyboard => "Teclado",
            Self::Generic => "Controladora",
            Self::Clock => "Clock",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Bcd3000 => "bcd3000",
            Self::Bcd2000 => "bcd2000",
            Self::Keyboard => "keyboard",
            Self::Generic => "generic",
            Self::Clock => "clock",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.code() == s)
    }

    pub fn is_bcd(self) -> bool {
        matches!(self, Self::Bcd3000 | Self::Bcd2000)
    }

    /// The role a port name suggests (the device library's identification,
    /// shared so both apps agree).
    pub fn detect(port_name: &str) -> Self {
        let n = port_name.to_ascii_lowercase();
        if n.contains("bcd3000") || n.contains("bcd 3000") {
            Self::Bcd3000
        } else if n.contains("bcd2000") || n.contains("bcd 2000") {
            Self::Bcd2000
        } else if n.contains("key") || n.contains("teclado") || n.contains("piano") {
            Self::Keyboard
        } else {
            Self::Generic
        }
    }
}

/// Where a source's notes/CCs go. Visible and persisted per port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Destination {
    /// The focused instance's focused instrument (a keyboard follows the
    /// focus; Program Change 0..=4 switches the instrument).
    #[default]
    Focus,
    /// A fixed instance (0 = A / the standalone, 1 = B); channels 1-5 pick
    /// its instruments.
    Instance(u8),
    /// Channels 1-5 = instance A, 6-10 = instance B (the standalone: 1-5).
    Channels,
}

impl Destination {
    pub fn name(self, instances: usize) -> String {
        match self {
            Self::Focus => "Foco".to_string(),
            Self::Instance(0) if instances < 2 => "Instância".to_string(),
            Self::Instance(0) => "A".to_string(),
            Self::Instance(_) => "B".to_string(),
            Self::Channels if instances < 2 => "Canais 1–5".to_string(),
            Self::Channels => "Canais 1–10".to_string(),
        }
    }

    pub fn code(self) -> String {
        match self {
            Self::Focus => "focus".to_string(),
            Self::Instance(i) => format!("instance{i}"),
            Self::Channels => "channels".to_string(),
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "focus" => Some(Self::Focus),
            "channels" => Some(Self::Channels),
            _ => s
                .strip_prefix("instance")?
                .parse::<u8>()
                .ok()
                .map(Self::Instance),
        }
    }

    /// The default for a role: a keyboard follows the focus, a generic
    /// controller addresses instruments by channel, a BCD's sides are the
    /// instances and its shared controls follow the focus.
    pub fn default_for(role: SourceRole) -> Self {
        match role {
            SourceRole::Keyboard
            | SourceRole::Bcd3000
            | SourceRole::Bcd2000
            | SourceRole::Clock => Self::Focus,
            SourceRole::Generic => Self::Channels,
        }
    }
}

/// One input port's identity and routing.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceConfig {
    /// The stable id: the port name as the OS reports it.
    pub id: String,
    pub role: SourceRole,
    pub destination: Destination,
}

impl SourceConfig {
    pub fn detected(id: &str) -> Self {
        let role = SourceRole::detect(id);
        Self {
            id: id.to_string(),
            role,
            destination: Destination::default_for(role),
        }
    }

    pub fn code(&self) -> String {
        format!("{}|{}", self.role.code(), self.destination.code())
    }

    pub fn from_code(id: &str, s: &str) -> Option<Self> {
        let (role, destination) = s.split_once('|')?;
        Some(Self {
            id: id.to_string(),
            role: SourceRole::from_code(role)?,
            destination: Destination::from_code(destination)?,
        })
    }
}

/// What the app tells the rig about one instance, for soft takeover (the
/// software value a physical knob must catch) and toggle state.
#[derive(Clone, Copy, Debug)]
pub struct InstanceContext {
    pub snapshot: Snapshot,
    /// The instance volume 0..=1 (the Live PA side volume; 1 in the
    /// standalone, whose volume is the mixer's master).
    pub gain: f32,
    pub shuffle: u8,
    /// The 707's parameter bytes (the 909 byte layout).
    pub studio_params: [u8; 33],
    pub studio_level: u8,
    pub studio_pan: u8,
    pub studio_enabled: bool,
    pub studio_pattern: u8,
}

impl Default for InstanceContext {
    fn default() -> Self {
        Self {
            snapshot: Snapshot::default(),
            gain: 1.0,
            shuffle: 0,
            studio_params: [0; 33],
            studio_level: 100,
            studio_pan: 64,
            studio_enabled: true,
            studio_pattern: 0,
        }
    }
}

/// The rig's view of the app at one frame.
#[derive(Clone, Debug)]
pub struct LiveContext {
    pub instances: Vec<InstanceContext>,
    pub master_gain: f32,
    /// The master tempo, BPM*1000.
    pub tempo: u32,
}

impl LiveContext {
    pub fn new(instances: usize) -> Self {
        Self {
            instances: vec![InstanceContext::default(); instances.max(1)],
            master_gain: 1.0,
            tempo: 120_000,
        }
    }

    fn instance(&self, i: usize) -> InstanceContext {
        self.instances.get(i).copied().unwrap_or_default()
    }
}

/// One thing the app must do for the rig. `instance` is 0 (A / standalone)
/// or 1 (B).
#[derive(Debug)]
pub enum LiveEffect {
    /// Send an engine command to the instance (through its panel/link, so
    /// the panel follows).
    Command {
        instance: usize,
        command: Command,
    },
    Play {
        instance: usize,
    },
    Stop {
        instance: usize,
    },
    PlayToggle {
        instance: usize,
    },
    Record {
        instance: usize,
        on: bool,
    },
    Locate {
        instance: usize,
        tick: u32,
    },
    /// Note mode: the instance's transport must be stopped before its
    /// notes sound.
    EnsureStopped {
        instance: usize,
    },
    Gain {
        instance: usize,
        value: f32,
    },
    MasterGain(f32),
    /// The master tempo, BPM*1000.
    Tempo(u32),
    Shuffle {
        instance: usize,
        value: u8,
    },
    FocusInstance(usize),
    FocusInstrument {
        instance: usize,
        instrument: LiveInstrument,
    },
    Mode {
        instance: usize,
        mode: LiveMode,
    },
    /// A 707 parameter byte (the 909 layout) set to `value` 0..=127.
    StudioKnob {
        instance: usize,
        byte: usize,
        value: u8,
    },
    StudioPattern {
        instance: usize,
        pattern: u8,
    },
    StudioEnabled {
        instance: usize,
        on: bool,
    },
    /// The 707 bus: field 1 level, 2 pan (0..=127).
    StudioBus {
        instance: usize,
        field: u8,
        value: u8,
    },
    PatternBank {
        instance: usize,
        instrument: LiveInstrument,
        bank: u8,
    },
    Voice {
        instance: usize,
        instrument: LiveInstrument,
        voice: u8,
    },
    /// A command of the external clock, for the master instance (the app
    /// applies its sync rules to Play/Stop/Locate/Position/Tempo).
    ClockCommand(Command),
    /// The Learn map changed: persist it.
    LearnChanged,
    /// An instance's live settings changed from a controller: persist them.
    SettingsChanged {
        instance: usize,
    },
    Status(String),
}

/// Soft takeover (pick-up): a physical knob does nothing until it crosses
/// the software value, then it follows; if the software value later moves
/// away on its own (panel edit, song load, automation), the knob must
/// catch it again. Keyed by the physical control and its target, so two
/// controllers never share a catch.
#[derive(Default)]
pub struct SoftTakeover {
    caught: HashMap<String, Caught>,
}

#[derive(Clone, Copy)]
struct Caught {
    /// The last value this control sent (0..=1).
    sent: f32,
    /// The last physical value seen (0..=1).
    physical: f32,
    /// Whether it has caught the software value.
    live: bool,
}

impl SoftTakeover {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether `physical` (0..=1) may drive the software value now. When it
    /// may, the caller applies `physical`.
    pub fn apply(&mut self, key: &str, software: f32, physical: f32) -> bool {
        let e = self.caught.entry(key.to_string()).or_insert(Caught {
            sent: software,
            physical,
            live: false,
        });
        if e.live {
            // The software moved away from what this knob last sent (a
            // panel edit, a load, automation): re-arm unless the knob is
            // already at the new value.
            if (software - e.sent).abs() > 0.04 && (physical - software).abs() > 0.04 {
                e.live = false;
            }
        }
        if !e.live {
            let crossed = (e.physical - software) * (physical - software) <= 0.0;
            if crossed || (physical - software).abs() <= 0.02 {
                e.live = true;
            }
        }
        e.physical = physical;
        if e.live {
            e.sent = physical;
            true
        } else {
            false
        }
    }

    /// Remember a control's physical position without catching (the
    /// Learn bind message), so the next move can cross the software
    /// value instead of jumping it.
    pub fn seed(&mut self, key: &str, physical: f32) {
        self.caught.insert(
            key.to_string(),
            Caught {
                sent: physical,
                physical,
                live: false,
            },
        );
    }

    pub fn reset(&mut self) {
        self.caught.clear();
    }

    pub fn reset_key(&mut self, key: &str) {
        self.caught.remove(key);
    }
}

/// What fires a Learn binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LearnTrigger {
    Cc { channel: u8, cc: u8 },
    Note { channel: u8, note: u8 },
}

impl LearnTrigger {
    pub fn code(self) -> String {
        match self {
            Self::Cc { channel, cc } => format!("cc:{channel}:{cc}"),
            Self::Note { channel, note } => format!("note:{channel}:{note}"),
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        let mut it = s.split(':');
        let kind = it.next()?;
        let channel: u8 = it.next()?.parse().ok()?;
        let n: u8 = it.next()?.parse().ok()?;
        if channel > 15 || n > 127 {
            return None;
        }
        match kind {
            "cc" => Some(Self::Cc { channel, cc: n }),
            "note" => Some(Self::Note { channel, note: n }),
            _ => None,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Cc { channel, cc } => format!("CC{cc} canal {}", channel + 1),
            Self::Note { channel, note } => format!("Nota {note} canal {}", channel + 1),
        }
    }
}

/// Whether a learned control is a knob (soft takeover, absolute value) or a
/// button (acts on the press, releases a switch target).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnKind {
    Knob,
    Button,
}

impl LearnKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Knob => "knob",
            Self::Button => "button",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "knob" => Some(Self::Knob),
            "button" => Some(Self::Button),
            _ => None,
        }
    }
}

/// What a Learn binding drives. The instance and the instrument are part of
/// the binding: a knob learned for B's 909 never acts on the focused
/// instance at use time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnTarget {
    /// A device controller (a knob or a switch of a 303/808/909/effect).
    DeviceParam {
        instance: u8,
        device: Device,
        ctrl: u8,
    },
    /// A 707 parameter byte.
    StudioKnob {
        instance: u8,
        byte: u8,
    },
    /// A mixer channel field (0 on, 1 level, 2 pan, 3 delay, 4 dist,
    /// 5 reverb); channel 4 is the 707 bus (level/pan only).
    MixerChannel {
        instance: u8,
        channel: u8,
        field: u8,
    },
    InstanceGain {
        instance: u8,
    },
    MasterGain,
    MasterTempo,
    Shuffle {
        instance: u8,
    },
    PlayToggle {
        instance: u8,
    },
    Stop {
        instance: u8,
    },
    FocusInstrument {
        instance: u8,
        instrument: LiveInstrument,
    },
    Mode {
        instance: u8,
        mode: LiveMode,
    },
    Pattern {
        instance: u8,
        instrument: LiveInstrument,
        pattern: u8,
    },
    /// Hit a drum voice / audition a 707 lane.
    Audition {
        instance: u8,
        instrument: LiveInstrument,
        voice: u8,
    },
}

impl LearnTarget {
    pub fn instance(self) -> Option<usize> {
        match self {
            Self::DeviceParam { instance, .. }
            | Self::StudioKnob { instance, .. }
            | Self::MixerChannel { instance, .. }
            | Self::InstanceGain { instance }
            | Self::Shuffle { instance }
            | Self::PlayToggle { instance }
            | Self::Stop { instance }
            | Self::FocusInstrument { instance, .. }
            | Self::Mode { instance, .. }
            | Self::Pattern { instance, .. }
            | Self::Audition { instance, .. } => Some(instance as usize),
            Self::MasterGain | Self::MasterTempo => None,
        }
    }

    pub fn code(self) -> String {
        match self {
            Self::DeviceParam {
                instance,
                device,
                ctrl,
            } => format!("param:{instance}:{}:{ctrl}", device.id()),
            Self::StudioKnob { instance, byte } => format!("studio:{instance}:{byte}"),
            Self::MixerChannel {
                instance,
                channel,
                field,
            } => format!("mixer:{instance}:{channel}:{field}"),
            Self::InstanceGain { instance } => format!("gain:{instance}"),
            Self::MasterGain => "master-gain".to_string(),
            Self::MasterTempo => "master-tempo".to_string(),
            Self::Shuffle { instance } => format!("shuffle:{instance}"),
            Self::PlayToggle { instance } => format!("play:{instance}"),
            Self::Stop { instance } => format!("stop:{instance}"),
            Self::FocusInstrument {
                instance,
                instrument,
            } => format!("focus:{instance}:{}", instrument.index()),
            Self::Mode { instance, mode } => format!("mode:{instance}:{}", mode.code()),
            Self::Pattern {
                instance,
                instrument,
                pattern,
            } => format!("pattern:{instance}:{}:{pattern}", instrument.index()),
            Self::Audition {
                instance,
                instrument,
                voice,
            } => format!("audition:{instance}:{}:{voice}", instrument.index()),
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split(':').collect();
        let n = |i: usize| parts.get(i)?.parse::<u8>().ok();
        Some(match parts.first().copied()? {
            "param" => Self::DeviceParam {
                instance: n(1)?,
                device: Device::from_id(n(2)?)?,
                ctrl: n(3)?,
            },
            "studio" => Self::StudioKnob {
                instance: n(1)?,
                byte: n(2)?,
            },
            "mixer" => Self::MixerChannel {
                instance: n(1)?,
                channel: n(2)?,
                field: n(3)?,
            },
            "gain" => Self::InstanceGain { instance: n(1)? },
            "master-gain" => Self::MasterGain,
            "master-tempo" => Self::MasterTempo,
            "shuffle" => Self::Shuffle { instance: n(1)? },
            "play" => Self::PlayToggle { instance: n(1)? },
            "stop" => Self::Stop { instance: n(1)? },
            "focus" => Self::FocusInstrument {
                instance: n(1)?,
                instrument: LiveInstrument::from_index(n(2)? as usize)?,
            },
            "mode" => Self::Mode {
                instance: n(1)?,
                mode: LiveMode::from_code(parts.get(2)?)?,
            },
            "pattern" => Self::Pattern {
                instance: n(1)?,
                instrument: LiveInstrument::from_index(n(2)? as usize)?,
                pattern: n(3)?,
            },
            "audition" => Self::Audition {
                instance: n(1)?,
                instrument: LiveInstrument::from_index(n(2)? as usize)?,
                voice: n(3)?,
            },
            _ => return None,
        })
    }

    /// The Portuguese label the Learn panel shows.
    pub fn label(self, instances: usize) -> String {
        let side = |i: u8| {
            if instances < 2 {
                String::new()
            } else if i == 0 {
                "A · ".to_string()
            } else {
                "B · ".to_string()
            }
        };
        match self {
            Self::DeviceParam {
                instance,
                device,
                ctrl,
            } => format!("{}{} ctrl {ctrl}", side(instance), device_name(device)),
            Self::StudioKnob { instance, byte } => {
                format!("{}707 byte {byte}", side(instance))
            }
            Self::MixerChannel {
                instance,
                channel,
                field,
            } => format!("{}MIX canal {} campo {field}", side(instance), channel + 1),
            Self::InstanceGain { instance } => format!("{}Volume", side(instance)),
            Self::MasterGain => "Volume master".to_string(),
            Self::MasterTempo => "Tempo master".to_string(),
            Self::Shuffle { instance } => format!("{}Shuffle", side(instance)),
            Self::PlayToggle { instance } => format!("{}Play/Pause", side(instance)),
            Self::Stop { instance } => format!("{}Stop", side(instance)),
            Self::FocusInstrument {
                instance,
                instrument,
            } => format!("{}Foco {}", side(instance), instrument.name()),
            Self::Mode { instance, mode } => {
                format!("{}Modo {}", side(instance), mode.name())
            }
            Self::Pattern {
                instance,
                instrument,
                pattern,
            } => format!(
                "{}Pattern {} {}",
                side(instance),
                instrument.name(),
                pattern + 1
            ),
            Self::Audition {
                instance,
                instrument,
                voice,
            } => format!(
                "{}Disparo {} voz {}",
                side(instance),
                instrument.name(),
                voice + 1
            ),
        }
    }
}

fn device_name(device: Device) -> &'static str {
    match device {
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

/// One learned binding: this physical control, from this source, drives
/// this target.
#[derive(Clone, Debug, PartialEq)]
pub struct LearnBinding {
    pub source: String,
    pub trigger: LearnTrigger,
    pub kind: LearnKind,
    pub target: LearnTarget,
}

/// A note-window anchor (the old router's adaptive note range): in Note
/// mode, notes from `base_note` map onto the instrument's GM notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LearnAnchor {
    pub instance: u8,
    pub instrument: LiveInstrument,
    pub base_note: u8,
}

/// The Learn map of a rig.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LearnMap {
    pub bindings: Vec<LearnBinding>,
    pub anchors: Vec<LearnAnchor>,
}

impl LearnMap {
    /// Bind (or rebind: the same source+trigger replaces its old target).
    pub fn bind(&mut self, binding: LearnBinding) {
        self.bindings
            .retain(|b| !(b.source == binding.source && b.trigger == binding.trigger));
        self.bindings.push(binding);
    }

    pub fn remove(&mut self, index: usize) -> Option<LearnBinding> {
        (index < self.bindings.len()).then(|| self.bindings.remove(index))
    }

    pub fn clear(&mut self) {
        self.bindings.clear();
        self.anchors.clear();
    }

    pub fn find(&self, source: &str, trigger: LearnTrigger) -> Option<&LearnBinding> {
        // An exact source wins; a "*" source is a migrated old binding
        // (learned before bindings carried their source).
        self.bindings
            .iter()
            .find(|b| b.source == source && b.trigger == trigger)
            .or_else(|| {
                self.bindings
                    .iter()
                    .find(|b| b.source == "*" && b.trigger == trigger)
            })
    }

    pub fn anchor(&self, instance: usize, instrument: LiveInstrument) -> Option<u8> {
        self.anchors
            .iter()
            .find(|a| a.instance as usize == instance && a.instrument == instrument)
            .map(|a| a.base_note)
    }
}

/// The 707 lane a GM note auditions (the sampler shares the 909's lanes).
pub fn studio_lane(note: u8) -> Option<u8> {
    orb_engine::tr909::gm_note(note).map(|lane| (lane - 1) as u8)
}

/// The 707 parameter bytes of a lane: (level, tune, decay).
pub fn studio_lane_bytes(lane: u8) -> (usize, Option<usize>, Option<usize>) {
    use orb_engine::tr909 as t;
    match lane {
        0 => (t::BD_LEVEL, Some(t::BD_TUNE), Some(t::BD_DECAY)),
        1 => (t::SD_LEVEL, Some(t::SD_TUNE), None),
        2 => (t::LT_LEVEL, Some(t::LT_LEVEL + 1), Some(t::LT_LEVEL + 2)),
        3 => (t::MT_LEVEL, Some(t::MT_LEVEL + 1), Some(t::MT_LEVEL + 2)),
        4 => (t::HT_LEVEL, Some(t::HT_LEVEL + 1), Some(t::HT_LEVEL + 2)),
        5 => (t::RS_LEVEL, None, None),
        6 => (t::CP_LEVEL, None, None),
        7 => (t::HH_LEVEL, None, Some(t::CH_DECAY)),
        8 => (t::HH_LEVEL, None, Some(t::OH_DECAY)),
        9 => (t::CC_LEVEL, Some(t::CC_TUNE), None),
        _ => (t::RC_LEVEL, Some(t::RC_TUNE), None),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct HeldNote {
    source: String,
    channel: u8,
    note: u8,
}

/// One instance's live state: settings, focus, held notes, the Standard
/// Mapping state. The rig owns one or two of these.
pub struct LiveInstance {
    pub settings: LiveSettings,
    pub focus: LiveInstrument,
    /// The selected voice/lane per instrument.
    pub voice: [u8; 5],
    /// The shown pattern bank per instrument.
    pub bank: [u8; 5],
    mapping: StandardMapping,
    /// Held transpose notes per 303, last on top, source-aware so a
    /// note-off releases exactly the note its source pressed.
    transpose_held: [Vec<HeldNote>; 2],
    /// Held gate notes (note 0..=31) with their instrument.
    gate_held: Vec<(HeldNote, LiveInstrument)>,
    hinted: [bool; 3],
}

impl Default for LiveInstance {
    fn default() -> Self {
        Self::new(LiveSettings::default())
    }
}

impl LiveInstance {
    pub fn new(settings: LiveSettings) -> Self {
        let settings = settings.sanitized();
        let mut mapping = StandardMapping::new();
        mapping.channel = settings.remote_channel;
        Self {
            settings,
            focus: LiveInstrument::Tb303_1,
            voice: [0; 5],
            bank: [0; 5],
            mapping,
            transpose_held: [Vec::new(), Vec::new()],
            gate_held: Vec::new(),
            hinted: [false; 3],
        }
    }

    /// New settings: the effects that make the engine match (continuous
    /// velocity; a mode change releases transpose and gates).
    pub fn set_settings(&mut self, instance: usize, settings: LiveSettings) -> Vec<LiveEffect> {
        let settings = settings.sanitized();
        let mut out = Vec::new();
        if settings.mode != self.settings.mode {
            out.extend(self.release_all(instance));
        }
        if settings.continuous_velocity != self.settings.continuous_velocity {
            for device in [Device::Tr808, Device::Tr909] {
                out.push(cmd(
                    instance,
                    Command::LiveControl {
                        device,
                        control: LiveControl::ContinuousVelocity(settings.continuous_velocity),
                    },
                ));
            }
        }
        self.settings = settings;
        self.mapping.channel = settings.remote_channel;
        out
    }

    /// The effects that apply the current settings to a freshly loaded
    /// song (continuous velocity is engine state, reset by a load).
    pub fn settings_effects(&self, instance: usize) -> Vec<LiveEffect> {
        if !self.settings.continuous_velocity {
            return Vec::new();
        }
        [Device::Tr808, Device::Tr909]
            .into_iter()
            .map(|device| {
                cmd(
                    instance,
                    Command::LiveControl {
                        device,
                        control: LiveControl::ContinuousVelocity(true),
                    },
                )
            })
            .collect()
    }

    /// Release every held transpose/gate/note of this instance.
    pub fn release_all(&mut self, instance: usize) -> Vec<LiveEffect> {
        let mut out = Vec::new();
        for (i, held) in self.transpose_held.iter_mut().enumerate() {
            if !held.is_empty() {
                held.clear();
                if !self.settings.transpose_latch {
                    out.push(transpose_effect(instance, i, 0));
                }
            }
        }
        let gates: Vec<LiveInstrument> = self.gate_held.drain(..).map(|(_, inst)| inst).collect();
        for instrument in gates {
            out.extend(self.gate_close(instance, instrument));
        }
        for device in [
            Device::Tb303_1,
            Device::Tb303_2,
            Device::Tr808,
            Device::Tr909,
        ] {
            out.push(cmd(instance, Command::NotesOff(device)));
        }
        out
    }

    /// Release only what `source` holds (it was unplugged).
    pub fn release_source(&mut self, instance: usize, source: &str) -> Vec<LiveEffect> {
        let mut out = Vec::new();
        for i in 0..2 {
            let before = self.transpose_held[i].len();
            self.transpose_held[i].retain(|h| h.source != source);
            if self.transpose_held[i].len() != before {
                out.push(self.transpose_now(instance, i));
            }
        }
        let gates: Vec<LiveInstrument> = self
            .gate_held
            .iter()
            .filter(|(h, _)| h.source == source)
            .map(|(_, inst)| *inst)
            .collect();
        self.gate_held.retain(|(h, _)| h.source != source);
        for instrument in gates {
            out.extend(self.gate_now(instance, instrument));
        }
        out
    }

    fn transpose_now(&self, instance: usize, row: usize) -> LiveEffect {
        let value = match self.transpose_held[row].last() {
            Some(h) => transpose_of(h.note),
            None if self.settings.transpose_latch => return LiveEffect::Status(String::new()),
            None => 0,
        };
        transpose_effect(instance, row, value)
    }

    fn gate_close(&self, instance: usize, instrument: LiveInstrument) -> Vec<LiveEffect> {
        match instrument.device() {
            Some(device) => vec![cmd(
                instance,
                Command::Gate {
                    device,
                    gate: Gate {
                        on: true,
                        open: false,
                        pattern: 0,
                    },
                },
            )],
            None => vec![LiveEffect::StudioEnabled {
                instance,
                on: false,
            }],
        }
    }

    fn gate_now(&self, instance: usize, instrument: LiveInstrument) -> Vec<LiveEffect> {
        match self
            .gate_held
            .iter()
            .rev()
            .find(|(_, inst)| *inst == instrument)
        {
            Some((h, _)) => self.gate_open(instance, instrument, h.note),
            None => self.gate_close(instance, instrument),
        }
    }

    fn gate_open(
        &self,
        instance: usize,
        instrument: LiveInstrument,
        pattern: u8,
    ) -> Vec<LiveEffect> {
        match instrument.device() {
            Some(device) => vec![cmd(
                instance,
                Command::Gate {
                    device,
                    gate: Gate {
                        on: true,
                        open: true,
                        pattern,
                    },
                },
            )],
            None => vec![
                LiveEffect::StudioPattern { instance, pattern },
                LiveEffect::StudioEnabled { instance, on: true },
            ],
        }
    }

    fn pattern_select(
        &mut self,
        instance: usize,
        instrument: LiveInstrument,
        pattern: u8,
        ctx: &InstanceContext,
    ) -> Vec<LiveEffect> {
        self.bank[instrument.index()] = pattern / 8;
        match instrument.device() {
            Some(device) => {
                let mut out = vec![
                    cmd(
                        instance,
                        Command::Param {
                            device,
                            ctrl: 0,
                            value: 1,
                        },
                    ),
                    cmd(
                        instance,
                        Command::Param {
                            device,
                            ctrl: 1,
                            value: pattern,
                        },
                    ),
                ];
                if ctx.snapshot.playing {
                    out.push(cmd(instance, Command::Relocate(device)));
                }
                out
            }
            None => vec![
                LiveEffect::StudioPattern { instance, pattern },
                LiveEffect::StudioEnabled { instance, on: true },
            ],
        }
    }

    fn hint(&mut self, which: usize, text: &str) -> Vec<LiveEffect> {
        if self.hinted[which] {
            return Vec::new();
        }
        self.hinted[which] = true;
        vec![LiveEffect::Status(text.to_string())]
    }

    /// One message routed to `instrument` of this instance.
    pub fn instrument_message(
        &mut self,
        instance: usize,
        source: &str,
        instrument: LiveInstrument,
        msg: &Message,
        ctx: &InstanceContext,
    ) -> Vec<LiveEffect> {
        match *msg {
            Message::NoteOn {
                channel,
                note,
                velocity,
            } if velocity > 0 => {
                self.note_on(instance, source, channel, instrument, note, velocity, ctx)
            }
            Message::NoteOn { channel, note, .. } | Message::NoteOff { channel, note, .. } => {
                self.note_off(instance, source, channel, instrument, note)
            }
            Message::ControlChange {
                controller, value, ..
            } => self.control_change(instance, instrument, controller, value),
            Message::PitchBend { value, .. } => {
                self.wheel(instance, instrument, Wheel::Bend(value))
            }
            Message::ChannelPressure { pressure, .. } => {
                self.wheel(instance, instrument, Wheel::Aftertouch(pressure))
            }
            Message::PolyPressure { pressure, .. } => {
                self.wheel(instance, instrument, Wheel::Aftertouch(pressure))
            }
            Message::ProgramChange { program, .. } => {
                // 0..=4 switch the instrument (the rig), 32..=63 select
                // the pattern of the routed instrument.
                if (32..=63).contains(&program) {
                    self.pattern_select(instance, instrument, program - 32, ctx)
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn note_on(
        &mut self,
        instance: usize,
        source: &str,
        channel: u8,
        instrument: LiveInstrument,
        note: u8,
        velocity: u8,
        ctx: &InstanceContext,
    ) -> Vec<LiveEffect> {
        let held = HeldNote {
            source: source.to_string(),
            channel,
            note,
        };
        match self.settings.mode {
            LiveMode::Note => match instrument.device() {
                Some(device) => vec![
                    LiveEffect::EnsureStopped { instance },
                    cmd(
                        instance,
                        Command::Note {
                            device,
                            note,
                            velocity,
                        },
                    ),
                ],
                None => match studio_lane(note) {
                    Some(lane) => vec![
                        LiveEffect::EnsureStopped { instance },
                        cmd(instance, Command::StudioAudition { lane, step: 0 }),
                    ],
                    None => self.hint(2, "707: nota fora das lanes (use as notas GM da bateria)"),
                },
            },
            LiveMode::Latch if note < 32 => self.pattern_select(instance, instrument, note, ctx),
            LiveMode::Gate if note < 32 => {
                self.gate_held.retain(|(h, _)| h != &held);
                self.gate_held.push((held, instrument));
                self.gate_open(instance, instrument, note)
            }
            _ => {
                // Song (and Latch/Gate above the pattern notes): play over
                // the patterns.
                if instrument.is_303() {
                    let row = instrument.index();
                    self.transpose_held[row].retain(|h| h != &held);
                    self.transpose_held[row].push(held);
                    vec![transpose_effect(instance, row, transpose_of(note))]
                } else if let Some(device) = instrument.device() {
                    vec![cmd(
                        instance,
                        Command::LiveHit {
                            device,
                            note,
                            velocity,
                        },
                    )]
                } else {
                    match studio_lane(note) {
                        Some(lane) => {
                            vec![cmd(instance, Command::StudioAudition { lane, step: 0 })]
                        }
                        None => {
                            self.hint(2, "707: nota fora das lanes (use as notas GM da bateria)")
                        }
                    }
                }
            }
        }
    }

    fn note_off(
        &mut self,
        instance: usize,
        source: &str,
        channel: u8,
        instrument: LiveInstrument,
        note: u8,
    ) -> Vec<LiveEffect> {
        let held = HeldNote {
            source: source.to_string(),
            channel,
            note,
        };
        let mut out = Vec::new();
        if instrument.is_303() {
            let row = instrument.index();
            let before = self.transpose_held[row].len();
            self.transpose_held[row].retain(|h| h != &held);
            if self.transpose_held[row].len() != before {
                out.push(self.transpose_now(instance, row));
            }
        }
        let before = self.gate_held.len();
        self.gate_held.retain(|(h, _)| h != &held);
        if self.gate_held.len() != before {
            out.extend(self.gate_now(instance, instrument));
        }
        if self.settings.mode == LiveMode::Note
            && let Some(device) = instrument.device()
        {
            out.push(cmd(
                instance,
                Command::Note {
                    device,
                    note,
                    velocity: 0,
                },
            ));
        }
        out.retain(|e| !matches!(e, LiveEffect::Status(s) if s.is_empty()));
        out
    }

    fn control_change(
        &mut self,
        instance: usize,
        instrument: LiveInstrument,
        cc: u8,
        value: u8,
    ) -> Vec<LiveEffect> {
        match cc {
            120 | 123 => return self.panic(instance),
            1 => return self.wheel(instance, instrument, Wheel::Mod(value)),
            64 => return self.wheel(instance, instrument, Wheel::Sustain(value >= 64)),
            _ => {}
        }
        if !self.settings.remote_enabled {
            return Vec::new();
        }
        if instrument == LiveInstrument::Tr707 {
            return self.studio_control_change(instance, cc, value);
        }
        match section_control_change(instrument.index() as u8, cc, value) {
            Some(action) => action_effects(instance, action),
            None => Vec::new(),
        }
    }

    fn studio_control_change(&mut self, instance: usize, cc: u8, value: u8) -> Vec<LiveEffect> {
        let lane = self.voice[4];
        let (level, tune, decay) = studio_lane_bytes(lane);
        match cc {
            7 => vec![LiveEffect::StudioBus {
                instance,
                field: 1,
                value,
            }],
            10 => vec![LiveEffect::StudioBus {
                instance,
                field: 2,
                value,
            }],
            74 => vec![LiveEffect::StudioKnob {
                instance,
                byte: level,
                value,
            }],
            71 => match tune {
                Some(byte) => vec![LiveEffect::StudioKnob {
                    instance,
                    byte,
                    value,
                }],
                None => self.hint(1, "707: esta lane não tem tune"),
            },
            75 => match decay {
                Some(byte) => vec![LiveEffect::StudioKnob {
                    instance,
                    byte,
                    value,
                }],
                None => self.hint(1, "707: esta lane não tem decay"),
            },
            _ => match crate::midi::control_change(cc, value) {
                // The 909's Standard knobs read as the 707's parameter bytes.
                Some(Action::DeviceParam {
                    device: Device::Tr909,
                    ctrl,
                    value,
                }) => vec![LiveEffect::StudioKnob {
                    instance,
                    byte: ctrl as usize,
                    value,
                }],
                Some(Action::MixerChannel { field, value, .. }) if field <= 2 => {
                    vec![LiveEffect::StudioBus {
                        instance,
                        field,
                        value,
                    }]
                }
                Some(Action::DedicatedFx { knob, value, .. }) => vec![cmd(
                    instance,
                    Command::DedicatedFx {
                        owner: orb_engine::studio::DedicatedOwner::Fixed(4),
                        knob,
                        value: f64::from(value) / 127.0,
                    },
                )],
                Some(Action::Shuffle(v)) => vec![LiveEffect::Shuffle { instance, value: v }],
                _ => Vec::new(),
            },
        }
    }

    fn wheel(
        &mut self,
        instance: usize,
        instrument: LiveInstrument,
        wheel: Wheel,
    ) -> Vec<LiveEffect> {
        // Wheels and pedal act even with Remote off (the plugin's rule),
        // on a 303; on the drums/707 they say so once instead of vanishing.
        let Some(device) = instrument.device().filter(|_| instrument.is_303()) else {
            return self.hint(
                0,
                "Rodas/pedal atuam na 303 em foco (troque o foco ou o canal)",
            );
        };
        let control = match wheel {
            Wheel::Bend(value) => {
                let semis =
                    (f32::from(value) - 8192.0) / 8192.0 * f32::from(self.settings.bend_range);
                LiveControl::PitchBend(semis)
            }
            Wheel::Mod(value) => LiveControl::ModWheel {
                target: self.settings.mod_target,
                value,
            },
            Wheel::Aftertouch(value) => LiveControl::Aftertouch {
                target: self.settings.aftertouch_target,
                value,
            },
            Wheel::Sustain(on) => LiveControl::Sustain(on),
        };
        vec![cmd(instance, Command::LiveControl { device, control })]
    }

    fn panic(&mut self, instance: usize) -> Vec<LiveEffect> {
        let mut out = self.release_all(instance);
        for device in [Device::Tb303_1, Device::Tb303_2] {
            for control in [
                LiveControl::Transpose(0),
                LiveControl::PitchBend(0.0),
                LiveControl::ModWheel {
                    target: self.settings.mod_target,
                    value: 0,
                },
                LiveControl::Aftertouch {
                    target: self.settings.aftertouch_target,
                    value: 0,
                },
                LiveControl::Sustain(false),
            ] {
                out.push(cmd(instance, Command::LiveControl { device, control }));
            }
        }
        out
    }

    /// One message on the remote channel: the Standard Mapping (when
    /// Remote is on) plus the wheels/pedal to the focused 303.
    pub fn remote_message(
        &mut self,
        instance: usize,
        msg: &Message,
        ctx: &InstanceContext,
    ) -> Vec<LiveEffect> {
        match *msg {
            Message::ControlChange {
                controller: 1,
                value,
                ..
            } => {
                let target = self.focused_303();
                return self.wheel(instance, target, Wheel::Mod(value));
            }
            Message::ControlChange {
                controller: 64,
                value,
                ..
            } => {
                let target = self.focused_303();
                return self.wheel(instance, target, Wheel::Sustain(value >= 64));
            }
            Message::PitchBend { value, .. } => {
                let target = self.focused_303();
                return self.wheel(instance, target, Wheel::Bend(value));
            }
            Message::ChannelPressure { pressure, .. } => {
                let target = self.focused_303();
                return self.wheel(instance, target, Wheel::Aftertouch(pressure));
            }
            _ => {}
        }
        if !self.settings.remote_enabled {
            return Vec::new();
        }
        self.mapping.channel = self.settings.remote_channel;
        self.mapping.follow(&ctx.snapshot);
        let mut actions = Vec::new();
        self.mapping.message(0, msg, &mut actions);
        let mut out = Vec::new();
        for timed in actions {
            out.extend(action_effects(instance, timed.event));
        }
        out
    }

    fn focused_303(&self) -> LiveInstrument {
        if self.focus.is_303() {
            self.focus
        } else {
            LiveInstrument::Tb303_1
        }
    }
}

enum Wheel {
    Bend(u16),
    Mod(u8),
    Aftertouch(u8),
    Sustain(bool),
}

fn cmd(instance: usize, command: Command) -> LiveEffect {
    LiveEffect::Command { instance, command }
}

fn transpose_of(note: u8) -> i8 {
    (i32::from(note) - 36).clamp(-24, 24) as i8
}

fn transpose_effect(instance: usize, row: usize, value: i8) -> LiveEffect {
    let device = if row == 0 {
        Device::Tb303_1
    } else {
        Device::Tb303_2
    };
    cmd(
        instance,
        Command::LiveControl {
            device,
            control: LiveControl::Transpose(value),
        },
    )
}

/// A Standard Mapping / section action as effects.
pub fn action_effects(instance: usize, action: Action) -> Vec<LiveEffect> {
    match action {
        Action::Play => vec![LiveEffect::Play { instance }],
        Action::Stop => vec![LiveEffect::Stop { instance }],
        Action::Record(on) => vec![LiveEffect::Record { instance, on }],
        Action::Locate(tick) => vec![LiveEffect::Locate { instance, tick }],
        Action::Bank { row, bank } => match LiveInstrument::from_index(row as usize) {
            Some(instrument) => vec![LiveEffect::PatternBank {
                instance,
                instrument,
                bank,
            }],
            None => Vec::new(),
        },
        Action::Focus(row) => match LiveInstrument::from_index(row as usize) {
            Some(instrument) => vec![LiveEffect::FocusInstrument {
                instance,
                instrument,
            }],
            None => Vec::new(),
        },
        Action::Instrument { device, index } => {
            let instrument = match device {
                Device::Tr808 => LiveInstrument::Tr808,
                Device::Tr909 => LiveInstrument::Tr909,
                _ => return Vec::new(),
            };
            vec![LiveEffect::Voice {
                instance,
                instrument,
                voice: index,
            }]
        }
        Action::KeyMode(_) => vec![LiveEffect::Status(
            "Modo do teclado: use Song/Latch/Gate/Note no painel MIDI".to_string(),
        )],
        Action::Shuffle(v) => vec![LiveEffect::Shuffle { instance, value: v }],
        Action::Dj { .. } => Vec::new(),
        other => match other.command() {
            Some(command) => vec![cmd(instance, command)],
            None => Vec::new(),
        },
    }
}

/// One BCD3000/BCD2000 control, read as a performance controller (no DJ
/// deck behavior: no cue/pre-listen, no pitch/nudge/scratch, no playlist).
/// The side is 0 (A) or 1 (B); in the standalone both sides act on the one
/// instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BcdAction {
    Play(u8),
    /// The side VOLUME fader, 0..=127.
    Gain(u8, u8),
    /// The jog wheel, relative steps: pattern (303) or voice/lane.
    Jog(u8, i8),
    /// SCRATCH held: the jog moves by bank/voice-coarse instead.
    JogCoarse(u8, bool),
    /// LOAD -/+ and BEND -/+: pattern bank / pattern step of the side's
    /// focused instrument.
    PatternStep(u8, i8),
    /// SYNC: the sync is automatic; this only reports its state.
    SyncStatus(u8),
    /// An FX Data rotary (CC 13-16), slot 0..=3.
    FxData(u8, u8),
    RotLow(u8, u8),
    RotMid(u8, u8),
    RotHigh(u8, u8),
    /// The GAIN rotary: the focused channel's MIX level.
    RotGain(u8, u8),
    FocusPrev,
    FocusNext,
    /// ACTION: back to 303-1, and a TAP for the master tempo.
    FocusHome,
    /// CUE SELECT A/B: the instance the shared controls act on.
    FocusInstance(u8),
    /// KEY: the keyboard follows the focus (omni) on/off.
    Key,
    /// SET CUE: the focused pattern on/off (707: the Studio on/off).
    PatternOnOff(u8),
    /// RELOOP: back to the current bar's start.
    Retrigger(u8),
    /// SET LOOP: the loop on/off.
    Loop(u8),
    /// CUT/KILL LOW: mute/unmute the focused MIX channel.
    KillLow(u8),
    /// CUT/KILL MID: the focused pattern on/off.
    KillMid(u8),
    /// CUT/KILL HIGH: the PCF on the focused channel on/off.
    KillHigh(u8),
    /// CUE: audition the focused voice/lane (303: nothing to audition, the
    /// focus moves to that side).
    Audition(u8),
    /// PITCH A: the master tempo, 0..=127 to 60..200 BPM.
    MasterTempo(u8),
    /// PITCH B: the shuffle, 0..=127.
    Shuffle(u8),
    /// FX ON: the PCF on the focused channel on/off.
    FxOn,
    /// PHONES/PFL MIX: the master volume.
    MasterGain(u8),
    /// The crossfader: a performance macro on the focused instrument
    /// (303 cutoff, drum/707 selected voice level).
    Macro(u8),
}

/// Map one parsed message from a BCD source to its action. Only channel 1
/// (the BCD's own channel) maps; anything else is not a BCD control. The
/// caller must only feed sources whose role is BCD — that is what keeps a
/// generic keyboard's note 18 from pressing Play.
pub fn bcd_action(role: SourceRole, m: &Message) -> Option<BcdAction> {
    match *m {
        Message::ControlChange {
            channel: 0,
            controller,
            value,
        } => match controller {
            11 => Some(BcdAction::MasterTempo(value)),
            12 => Some(BcdAction::Shuffle(value)),
            0 => Some(BcdAction::Gain(0, value)),
            2 => Some(BcdAction::Gain(1, value)),
            1 => Some(BcdAction::Macro(value)),
            6 => Some(BcdAction::RotGain(0, value)),
            10 => Some(BcdAction::RotGain(1, value)),
            19 => Some(BcdAction::Jog(0, jog_step(value))),
            18 => Some(BcdAction::Jog(1, jog_step(value))),
            3 => Some(BcdAction::RotLow(0, value)),
            4 => Some(BcdAction::RotMid(0, value)),
            5 => Some(BcdAction::RotHigh(0, value)),
            7 => Some(BcdAction::RotLow(1, value)),
            8 => Some(BcdAction::RotMid(1, value)),
            9 => Some(BcdAction::RotHigh(1, value)),
            13 => Some(BcdAction::FxData(0, value)),
            14 => Some(BcdAction::FxData(1, value)),
            15 => Some(BcdAction::FxData(2, value)),
            16 => Some(BcdAction::FxData(3, value)),
            17 => Some(BcdAction::MasterGain(value)),
            _ => None,
        },
        Message::NoteOn {
            channel: 0,
            note,
            velocity,
        } if velocity > 0 => {
            // PLAY/CUE are swapped between the models (the manuals).
            let (play_a, play_b, cue_a, cue_b) = match role {
                SourceRole::Bcd2000 => (19, 27, 18, 26),
                _ => (18, 26, 19, 27),
            };
            match note {
                n if n == play_a => Some(BcdAction::Play(0)),
                n if n == play_b => Some(BcdAction::Play(1)),
                n if n == cue_a => Some(BcdAction::Audition(0)),
                n if n == cue_b => Some(BcdAction::Audition(1)),
                0 => Some(BcdAction::PatternStep(0, -8)),
                1 => Some(BcdAction::PatternStep(0, 8)),
                6 => Some(BcdAction::PatternStep(1, -8)),
                7 => Some(BcdAction::PatternStep(1, 8)),
                2 => Some(BcdAction::PatternStep(0, -1)),
                3 => Some(BcdAction::PatternStep(0, 1)),
                8 => Some(BcdAction::PatternStep(1, -1)),
                9 => Some(BcdAction::PatternStep(1, 1)),
                16 => Some(BcdAction::SyncStatus(0)),
                24 => Some(BcdAction::SyncStatus(1)),
                4 => Some(BcdAction::PatternOnOff(0)),
                5 => Some(BcdAction::Retrigger(0)),
                15 => Some(BcdAction::Loop(0)),
                10 => Some(BcdAction::PatternOnOff(1)),
                11 => Some(BcdAction::Retrigger(1)),
                23 => Some(BcdAction::Loop(1)),
                12 => Some(BcdAction::KillLow(0)),
                13 => Some(BcdAction::KillMid(0)),
                14 => Some(BcdAction::KillHigh(0)),
                20 => Some(BcdAction::KillLow(1)),
                21 => Some(BcdAction::KillMid(1)),
                22 => Some(BcdAction::KillHigh(1)),
                17 => Some(BcdAction::JogCoarse(0, true)),
                25 => Some(BcdAction::JogCoarse(1, true)),
                28 => Some(BcdAction::Key),
                31 => Some(BcdAction::FxOn),
                32 => Some(BcdAction::FocusNext),
                33 => Some(BcdAction::FocusPrev),
                34 => Some(BcdAction::FocusHome),
                35 => Some(BcdAction::FocusInstance(0)),
                36 => Some(BcdAction::FocusInstance(1)),
                _ => None,
            }
        }
        Message::NoteOff {
            channel: 0, note, ..
        } => match note {
            17 => Some(BcdAction::JogCoarse(0, false)),
            25 => Some(BcdAction::JogCoarse(1, false)),
            _ => None,
        },
        _ => None,
    }
}

fn jog_step(value: u8) -> i8 {
    if value < 64 { -1 } else { 1 }
}

/// One FX Data slot's target: a device controller, or a 707 parameter byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FxParam {
    Param(Device, u8),
    StudioByte(usize),
}

fn p(device: Device, ctrl: u8) -> Option<FxParam> {
    Some(FxParam::Param(device, ctrl))
}

fn sb(byte: usize) -> Option<FxParam> {
    Some(FxParam::StudioByte(byte))
}

/// The FX Data 1-4 bank for the focused instrument/voice: the 303s are
/// Cutoff/Reso/EnvMod/Decay; the 808/909 the selected voice's
/// Level/Tune/Decay/Extra; the 707 the selected lane's Level/Tune/Decay
/// (slot 4: accent for BD, flam otherwise). No slot is dead: a voice
/// without a tune/decay repeats its level on the spare slot.
pub fn fx_bank(instrument: LiveInstrument, voice: u8) -> [Option<FxParam>; 4] {
    use Device::*;
    match instrument {
        LiveInstrument::Tb303_1 => [p(Tb303_1, 3), p(Tb303_1, 4), p(Tb303_1, 5), p(Tb303_1, 6)],
        LiveInstrument::Tb303_2 => [p(Tb303_2, 3), p(Tb303_2, 4), p(Tb303_2, 5), p(Tb303_2, 6)],
        LiveInstrument::Tr808 => match voice {
            0 => [p(Tr808, 2), p(Tr808, 2), p(Tr808, 2), p(Tr808, 2)],
            1 => [p(Tr808, 3), p(Tr808, 4), p(Tr808, 5), p(Tr808, 3)],
            2 => [p(Tr808, 6), p(Tr808, 7), p(Tr808, 6), p(Tr808, 8)],
            3 => [p(Tr808, 9), p(Tr808, 10), p(Tr808, 9), p(Tr808, 9)],
            4 => [p(Tr808, 12), p(Tr808, 13), p(Tr808, 12), p(Tr808, 12)],
            5 => [p(Tr808, 15), p(Tr808, 16), p(Tr808, 15), p(Tr808, 15)],
            6 => [p(Tr808, 18), p(Tr808, 18), p(Tr808, 18), p(Tr808, 18)],
            7 => [p(Tr808, 20), p(Tr808, 20), p(Tr808, 20), p(Tr808, 20)],
            8 => [p(Tr808, 22), p(Tr808, 22), p(Tr808, 22), p(Tr808, 22)],
            9 => [p(Tr808, 23), p(Tr808, 24), p(Tr808, 25), p(Tr808, 23)],
            10 => [p(Tr808, 26), p(Tr808, 27), p(Tr808, 26), p(Tr808, 26)],
            _ => [p(Tr808, 28), p(Tr808, 28), p(Tr808, 28), p(Tr808, 28)],
        },
        LiveInstrument::Tr909 => match voice {
            0 => [p(Tr909, 3), p(Tr909, 4), p(Tr909, 6), p(Tr909, 5)],
            1 => [p(Tr909, 7), p(Tr909, 8), p(Tr909, 9), p(Tr909, 10)],
            2 => [p(Tr909, 11), p(Tr909, 12), p(Tr909, 13), p(Tr909, 11)],
            3 => [p(Tr909, 14), p(Tr909, 15), p(Tr909, 16), p(Tr909, 14)],
            4 => [p(Tr909, 17), p(Tr909, 18), p(Tr909, 19), p(Tr909, 17)],
            5 => [p(Tr909, 20), p(Tr909, 20), p(Tr909, 20), p(Tr909, 20)],
            6 => [p(Tr909, 21), p(Tr909, 21), p(Tr909, 21), p(Tr909, 21)],
            7 => [p(Tr909, 22), p(Tr909, 22), p(Tr909, 23), p(Tr909, 22)],
            8 => [p(Tr909, 22), p(Tr909, 22), p(Tr909, 24), p(Tr909, 22)],
            9 => [p(Tr909, 25), p(Tr909, 26), p(Tr909, 25), p(Tr909, 25)],
            _ => [p(Tr909, 27), p(Tr909, 28), p(Tr909, 27), p(Tr909, 27)],
        },
        LiveInstrument::Tr707 => {
            let (level, tune, decay) = studio_lane_bytes(voice);
            [
                sb(level),
                sb(tune.unwrap_or(level)),
                sb(decay.unwrap_or(level)),
                sb(orb_engine::tr909::ACCENT),
            ]
        }
    }
}

/// The TAP tempo: the BPM from the interval since the last tap.
#[derive(Default)]
pub struct TapTempo {
    last_ms: Option<u64>,
}

impl TapTempo {
    pub fn tap(&mut self, now_ms: u64) -> Option<u32> {
        let bpm = match self.last_ms {
            Some(prev) => {
                let dt = now_ms.saturating_sub(prev);
                if !(100..=2000).contains(&dt) {
                    None
                } else {
                    Some((60_000_000 / dt.max(1) as u32).clamp(20_000, 500_000))
                }
            }
            None => None,
        };
        self.last_ms = Some(now_ms);
        bpm
    }
}

/// The state the BCD's 25 LEDs read.
#[derive(Clone, Copy, Debug)]
pub struct LedInputs {
    pub playing_a: bool,
    pub playing_b: bool,
    /// Phase-locked to the master (not just the sync flag).
    pub synced_a: bool,
    pub synced_b: bool,
    /// A Learn arm is waiting for a control.
    pub learn_armed: bool,
    pub recording: bool,
    pub song_mode: bool,
    /// MIX channels 1..5 muted (303-1, 303-2, 808, 909, 707).
    pub channel_muted: [bool; 5],
    pub pcf_on: bool,
    pub focus: LiveInstrument,
    pub focus_instance: usize,
    pub jog_coarse_a: bool,
    pub jog_coarse_b: bool,
    /// The keyboard follows the focus (KEY).
    pub omni_focus: bool,
    pub flash_action: bool,
    pub flash_retrigger_a: bool,
    pub flash_retrigger_b: bool,
}

impl Default for LedInputs {
    fn default() -> Self {
        Self {
            playing_a: false,
            playing_b: false,
            synced_a: false,
            synced_b: false,
            learn_armed: false,
            recording: false,
            song_mode: false,
            channel_muted: [false; 5],
            pcf_on: false,
            focus: LiveInstrument::Tb303_1,
            focus_instance: 0,
            jog_coarse_a: false,
            jog_coarse_b: false,
            omni_focus: false,
            flash_action: false,
            flash_retrigger_a: false,
            flash_retrigger_b: false,
        }
    }
}

/// The 25 LED states by CC (index 1..=25). The performance remap: PLAY A/B
/// are the instances' play states, SYNC A/B their phase lock, CUE SELECT
/// A/B the focused instance, EXT IN B a waiting Learn arm, CUE A/B the
/// focused side. The label mismatch is deliberate and documented.
pub fn compute_leds(inp: &LedInputs) -> [bool; 26] {
    use LiveInstrument::*;
    let mut l = [false; 26];
    let f = inp.focus;
    l[1] = inp.focus_instance == 1; // CUE SELECT B
    l[2] = inp.focus_instance == 0; // CUE SELECT A
    l[3] = inp.flash_action; // ACTION (TAP blink)
    l[4] = f == Tr808; // FX up: 808 focus
    l[5] = f == Tb303_2; // FX down: 303-2 focus
    l[6] = f == Tb303_1; // FX ON: 303-1 focus
    l[7] = inp.learn_armed; // EXT IN B: Learn waiting
    l[8] = inp.recording; // EXT IN A: recording
    l[9] = inp.focus_instance == 1; // CUE B: B focused
    l[10] = inp.playing_b; // PLAY B
    l[11] = inp.jog_coarse_b;
    l[12] = inp.synced_b; // SYNC B: phase lock
    l[13] = inp.flash_retrigger_b;
    l[14] = !inp.pcf_on;
    l[15] = inp.channel_muted[4]; // 707 muted
    l[16] = inp.channel_muted[3];
    l[17] = inp.focus_instance == 0; // CUE A: A focused
    l[18] = inp.playing_a; // PLAY A
    l[19] = inp.jog_coarse_a;
    l[20] = inp.synced_a; // SYNC A: phase lock
    l[21] = inp.flash_retrigger_a;
    l[22] = inp.channel_muted[2];
    l[23] = inp.channel_muted[1];
    l[24] = inp.channel_muted[0];
    l[25] = inp.omni_focus; // KEY
    let _ = inp.song_mode;
    l
}

/// The LED sender: diffs against what was sent, throttled to 30 ms.
#[derive(Default)]
pub struct BcdLeds {
    last_sent: [Option<u8>; 26],
    last_flush_ms: Option<u64>,
}

impl BcdLeds {
    pub fn flush(&mut self, leds: &[bool; 26], now_ms: u64, force: bool) -> Vec<(u8, u8)> {
        if !force
            && self
                .last_flush_ms
                .is_some_and(|last| now_ms.saturating_sub(last) < 30)
        {
            return Vec::new();
        }
        self.last_flush_ms = Some(now_ms);
        let mut out = Vec::new();
        for cc in 1..=25u8 {
            let value = if leds[cc as usize] { 127 } else { 0 };
            if force || self.last_sent[cc as usize] != Some(value) {
                self.last_sent[cc as usize] = Some(value);
                out.push((cc, value));
            }
        }
        out
    }
    pub fn reset(&mut self) {
        self.last_sent = [None; 26];
        self.last_flush_ms = None;
    }
}

/// The rig: one or two instances, their sources, Learn, BCD and clock.
pub struct LiveRig {
    pub instances: Vec<LiveInstance>,
    pub focus_instance: usize,
    pub master_instance: usize,
    pub learn: LearnMap,
    armed: Option<(LearnTarget, LearnKind)>,
    pub armed_anchor: Option<LiveInstrument>,
    sources: HashMap<String, SourceConfig>,
    parsers: HashMap<String, Parser>,
    /// Held notes by physical identity: (instance, instrument, the note
    /// the instance heard). A note-off returns to its origin even after
    /// the focus moved.
    held: HashMap<HeldNote, (usize, LiveInstrument, u8)>,
    clock: ClockSync,
    clock_source: Option<String>,
    pub clock_enabled: bool,
    takeover: SoftTakeover,
    button_state: HashMap<String, bool>,
    pub jog_coarse: [bool; 2],
    tap: TapTempo,
}

impl LiveRig {
    pub fn new(instances: usize) -> Self {
        Self {
            instances: (0..instances.max(1))
                .map(|_| LiveInstance::default())
                .collect(),
            focus_instance: 0,
            master_instance: 0,
            learn: LearnMap::default(),
            armed: None,
            armed_anchor: None,
            sources: HashMap::new(),
            parsers: HashMap::new(),
            held: HashMap::new(),
            clock: ClockSync::new(),
            clock_source: None,
            clock_enabled: true,
            takeover: SoftTakeover::new(),
            button_state: HashMap::new(),
            jog_coarse: [false; 2],
            tap: TapTempo::default(),
        }
    }

    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    pub fn source_config(&mut self, id: &str) -> SourceConfig {
        self.sources
            .entry(id.to_string())
            .or_insert_with(|| SourceConfig::detected(id))
            .clone()
    }

    pub fn set_source_config(&mut self, config: SourceConfig) {
        self.sources.insert(config.id.clone(), config);
    }

    pub fn arm_learn(&mut self, target: LearnTarget, kind: LearnKind) {
        self.armed = Some((target, kind));
    }

    pub fn cancel_learn(&mut self) {
        self.armed = None;
    }

    pub fn armed(&self) -> Option<(LearnTarget, LearnKind)> {
        self.armed
    }

    pub fn clock_following(&self) -> bool {
        self.clock.following()
    }

    pub fn clock_tempo(&self) -> u32 {
        self.clock.tempo()
    }

    pub fn set_clock_enabled(&mut self, on: bool) {
        self.clock_enabled = on;
        if !on {
            self.clock.reset();
            self.clock_source = None;
        }
    }

    /// A source was unplugged: release what it holds, forget its parser.
    pub fn source_removed(&mut self, id: &str) -> Vec<LiveEffect> {
        let mut out = Vec::new();
        let held: Vec<(HeldNote, (usize, LiveInstrument, u8))> = self
            .held
            .iter()
            .filter(|(h, _)| h.source == id)
            .map(|(h, v)| (h.clone(), *v))
            .collect();
        for (h, (instance, instrument, note)) in held {
            self.held.remove(&h);
            out.extend(
                self.instances[instance].note_off(instance, id, h.channel, instrument, note),
            );
        }
        for i in 0..self.instances.len() {
            out.extend(self.instances[i].release_source(i, id));
        }
        self.parsers.remove(id);
        if self.clock_source.as_deref() == Some(id) {
            if self.clock.following() {
                out.push(LiveEffect::ClockCommand(Command::Stop));
            }
            self.clock.reset();
            self.clock_source = None;
        }
        out
    }

    /// Feed raw bytes from one source (its own parser: running status and
    /// SysEx of two ports never interleave).
    pub fn feed(
        &mut self,
        source: &str,
        time_us: u64,
        bytes: &[u8],
        ctx: &LiveContext,
    ) -> Vec<LiveEffect> {
        let mut messages = Vec::new();
        self.parsers
            .entry(source.to_string())
            .or_default()
            .feed(time_us, bytes, &mut messages);
        let mut out = Vec::new();
        for timed in messages {
            self.dispatch(source, timed.time, &timed.event, ctx, &mut out);
        }
        out
    }

    /// One already-parsed message from a source (synthetic tests, the
    /// plugin-style host path).
    pub fn message(
        &mut self,
        source: &str,
        time_us: u64,
        msg: &Message,
        ctx: &LiveContext,
    ) -> Vec<LiveEffect> {
        let mut out = Vec::new();
        self.dispatch(source, time_us, msg, ctx, &mut out);
        out
    }

    /// Every frame: the external clock's tempo/transport/position for the
    /// master instance, including the 500 ms timeout stop.
    pub fn tick(&mut self, time_us: u64, ctx: &LiveContext) -> Vec<LiveEffect> {
        if !self.clock_enabled {
            return Vec::new();
        }
        let snap = ctx.instance(self.master_instance).snapshot;
        let mut commands = Vec::new();
        self.clock.tick(time_us, &snap, &mut commands);
        if !self.clock.following() && !commands.is_empty() {
            self.clock_source = None;
        }
        commands.into_iter().map(LiveEffect::ClockCommand).collect()
    }

    fn dispatch(
        &mut self,
        source: &str,
        time_us: u64,
        msg: &Message,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let config = self.source_config(source);
        // The external clock: one source at a time owns it.
        let is_clock = matches!(
            msg,
            Message::RealTime(0xF8 | 0xFA | 0xFB | 0xFC) | Message::System { status: 0xF2, .. }
        );
        if is_clock {
            if self.clock_enabled
                && (config.role == SourceRole::Clock
                    || self.clock_source.is_none()
                    || self.clock_source.as_deref() == Some(source))
            {
                self.clock_source = Some(source.to_string());
                self.clock.message(time_us, msg);
                if matches!(msg, Message::RealTime(0xFC)) {
                    // Stop frees the clock for another source; the queued
                    // Stop still drains on the next tick.
                }
            }
            return;
        }
        if config.role == SourceRole::Clock {
            return;
        }
        // Anchor arm: the next note-on is the instrument's anchor note.
        if let Some(instrument) = self.armed_anchor
            && let Message::NoteOn { note, velocity, .. } = *msg
            && velocity > 0
        {
            self.armed_anchor = None;
            let instance = self.focus_instance as u8;
            self.learn
                .anchors
                .retain(|a| !(a.instance == instance && a.instrument == instrument));
            self.learn.anchors.push(LearnAnchor {
                instance,
                instrument,
                base_note: note,
            });
            out.push(LiveEffect::LearnChanged);
            out.push(LiveEffect::Status(format!(
                "Âncora {}: nota {note}",
                instrument.name()
            )));
            return;
        }
        // Learn arm: the next CC or note-on binds, from any source.
        if let Some((target, kind)) = self.armed {
            let trigger = match *msg {
                Message::ControlChange {
                    channel,
                    controller,
                    ..
                } => Some(LearnTrigger::Cc {
                    channel,
                    cc: controller,
                }),
                Message::NoteOn {
                    channel,
                    note,
                    velocity,
                } if velocity > 0 => Some(LearnTrigger::Note { channel, note }),
                _ => None,
            };
            if let Some(trigger) = trigger {
                self.armed = None;
                if kind == LearnKind::Knob {
                    let value = match *msg {
                        Message::ControlChange { value, .. } => value,
                        Message::NoteOn { velocity, .. } => velocity,
                        _ => 0,
                    };
                    let key = format!("learn:{}:{}:{}", source, trigger.code(), target.code());
                    self.takeover.seed(&key, f32::from(value) / 127.0);
                }
                self.learn.bind(LearnBinding {
                    source: source.to_string(),
                    trigger,
                    kind,
                    target,
                });
                out.push(LiveEffect::LearnChanged);
                out.push(LiveEffect::Status(format!(
                    "Learn: {} → {}",
                    trigger.label(),
                    target.label(self.instances.len())
                )));
                return;
            }
        }
        // A learned binding consumes its message (before BCD/generic).
        let trigger = match *msg {
            Message::ControlChange {
                channel,
                controller,
                ..
            } => Some(LearnTrigger::Cc {
                channel,
                cc: controller,
            }),
            Message::NoteOn { channel, note, .. } | Message::NoteOff { channel, note, .. } => {
                Some(LearnTrigger::Note { channel, note })
            }
            _ => None,
        };
        if let Some(trigger) = trigger
            && let Some(binding) = self.learn.find(source, trigger).cloned()
        {
            self.apply_learn(&binding, msg, ctx, out);
            return;
        }
        // The BCD map only ever reads a BCD source, on its own channel.
        if config.role.is_bcd() {
            if let Some(action) = bcd_action(config.role, msg) {
                self.apply_bcd(source, action, time_us, ctx, out);
            }
            return;
        }
        self.route_generic(&config, msg, ctx, out);
    }

    fn route_generic(
        &mut self,
        config: &SourceConfig,
        msg: &Message,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let channel = match *msg {
            Message::NoteOn { channel, .. }
            | Message::NoteOff { channel, .. }
            | Message::PolyPressure { channel, .. }
            | Message::ControlChange { channel, .. }
            | Message::ProgramChange { channel, .. }
            | Message::ChannelPressure { channel, .. }
            | Message::PitchBend { channel, .. } => channel,
            _ => return,
        };
        // A held note's release returns to its origin instance/instrument.
        if let Message::NoteOff { note, .. }
        | Message::NoteOn {
            note, velocity: 0, ..
        } = *msg
        {
            let held = HeldNote {
                source: config.id.clone(),
                channel,
                note,
            };
            if let Some((instance, instrument, heard)) = self.held.remove(&held) {
                out.extend(
                    self.instances[instance]
                        .note_off(instance, &config.id, channel, instrument, heard),
                );
                return;
            }
        }
        // Program Change: 0..=4 (or 0..=9 by channels) switch the
        // instrument; 32..=63 select the routed instrument's pattern.
        if let Message::ProgramChange { program, .. } = *msg {
            if program < 10 && config.destination == Destination::Channels {
                let instance = (program / 5) as usize;
                if instance < self.instances.len() {
                    let instrument = LiveInstrument::from_index((program % 5) as usize)
                        .unwrap_or(LiveInstrument::Tb303_1);
                    self.set_focus(instance, instrument, out);
                }
                return;
            }
            if program < 5 {
                let instance = self.destination_instance(config);
                let instrument =
                    LiveInstrument::from_index(program as usize).unwrap_or(LiveInstrument::Tb303_1);
                self.set_focus(instance, instrument, out);
                return;
            }
            if (32..=63).contains(&program) {
                let (instance, instrument) = self.route_target(config, channel);
                let ictx = ctx.instance(instance);
                out.extend(self.instances[instance].pattern_select(
                    instance,
                    instrument,
                    program - 32,
                    &ictx,
                ));
                return;
            }
            return;
        }
        let (instance, instrument, remote) = self.route(config, channel);
        let ictx = ctx.instance(instance);
        if remote {
            out.extend(self.instances[instance].remote_message(instance, msg, &ictx));
            self.sync_focus_from_effects(out);
            return;
        }
        // Anchor adaptation in Note mode (the old router's window).
        let physical_note = match *msg {
            Message::NoteOn { note, .. } => note,
            _ => 0,
        };
        let mut msg = *msg;
        if self.instances[instance].settings.mode == LiveMode::Note
            && let Message::NoteOn { note, .. } = msg
            && let Some(anchor) = self.learn.anchor(instance, instrument)
        {
            match adapt_note(instrument, anchor, note) {
                Some(heard) => {
                    if let Message::NoteOn { note: n, .. } = &mut msg {
                        *n = heard;
                    }
                }
                None => return,
            }
        }
        if let Message::NoteOn { note, velocity, .. } = msg
            && velocity > 0
        {
            let physical = physical_note;
            self.held.insert(
                HeldNote {
                    source: config.id.clone(),
                    channel,
                    note: physical,
                },
                (instance, instrument, note),
            );
        }
        out.extend(
            self.instances[instance]
                .instrument_message(instance, &config.id, instrument, &msg, &ictx),
        );
    }

    fn destination_instance(&self, config: &SourceConfig) -> usize {
        match config.destination {
            Destination::Focus | Destination::Channels => self.focus_instance,
            Destination::Instance(i) => (i as usize).min(self.instances.len() - 1),
        }
    }

    fn route_target(&self, config: &SourceConfig, channel: u8) -> (usize, LiveInstrument) {
        let (instance, instrument, _) = self.route(config, channel);
        (instance, instrument)
    }

    /// (instance, instrument, is-remote-channel)
    fn route(&self, config: &SourceConfig, channel: u8) -> (usize, LiveInstrument, bool) {
        match config.destination {
            Destination::Focus => {
                let instance = self.focus_instance;
                let inst = &self.instances[instance];
                if !inst.settings.omni_focus
                    && channel == inst.settings.remote_channel
                    && channel >= 5
                {
                    (instance, inst.focus, true)
                } else {
                    (instance, inst.focus, false)
                }
            }
            Destination::Instance(i) => {
                let instance = (i as usize).min(self.instances.len() - 1);
                let inst = &self.instances[instance];
                if channel < 5 {
                    (
                        instance,
                        LiveInstrument::from_index(channel as usize)
                            .unwrap_or(LiveInstrument::Tb303_1),
                        false,
                    )
                } else if channel == inst.settings.remote_channel {
                    (instance, inst.focus, true)
                } else {
                    (instance, inst.focus, false)
                }
            }
            Destination::Channels => {
                if channel < 5 {
                    (
                        0,
                        LiveInstrument::from_index(channel as usize)
                            .unwrap_or(LiveInstrument::Tb303_1),
                        false,
                    )
                } else if channel < 10 && self.instances.len() > 1 {
                    (
                        1,
                        LiveInstrument::from_index((channel - 5) as usize)
                            .unwrap_or(LiveInstrument::Tb303_1),
                        false,
                    )
                } else {
                    let instance = self.focus_instance;
                    let inst = &self.instances[instance];
                    if channel == inst.settings.remote_channel {
                        (instance, inst.focus, true)
                    } else {
                        (instance, inst.focus, false)
                    }
                }
            }
        }
    }

    pub fn set_focus(
        &mut self,
        instance: usize,
        instrument: LiveInstrument,
        out: &mut Vec<LiveEffect>,
    ) {
        let instance = instance.min(self.instances.len() - 1);
        self.focus_instance = instance;
        self.instances[instance].focus = instrument;
        out.push(LiveEffect::FocusInstance(instance));
        out.push(LiveEffect::FocusInstrument {
            instance,
            instrument,
        });
    }

    fn sync_focus_from_effects(&mut self, out: &[LiveEffect]) {
        for effect in out {
            if let LiveEffect::FocusInstrument {
                instance,
                instrument,
            } = effect
            {
                self.instances[*instance].focus = *instrument;
            }
            if let LiveEffect::Voice {
                instance,
                instrument,
                voice,
            } = effect
            {
                self.instances[*instance].voice[instrument.index()] = *voice;
            }
            if let LiveEffect::PatternBank {
                instance,
                instrument,
                bank,
            } = effect
            {
                self.instances[*instance].bank[instrument.index()] = *bank;
            }
        }
    }

    fn apply_learn(
        &mut self,
        binding: &LearnBinding,
        msg: &Message,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let (value, pressed, released) = match *msg {
            Message::ControlChange { value, .. } => {
                let key = format!("learn:{}:{}", binding.source, binding.trigger.code());
                let was = self.button_state.get(&key).copied().unwrap_or(false);
                let now = value >= 64;
                self.button_state.insert(key, now);
                (value, now && !was, !now && was)
            }
            Message::NoteOn { velocity, .. } if velocity > 0 => (velocity, true, false),
            Message::NoteOn { .. } | Message::NoteOff { .. } => (0, false, true),
            _ => return,
        };
        match binding.kind {
            LearnKind::Knob => {
                let physical = f32::from(value) / 127.0;
                let software = self.target_software(binding.target, ctx);
                let key = format!(
                    "learn:{}:{}:{}",
                    binding.source,
                    binding.trigger.code(),
                    binding.target.code()
                );
                if self.takeover.apply(&key, software, physical) {
                    self.target_set(binding.target, physical, ctx, out);
                }
            }
            LearnKind::Button => {
                if pressed {
                    self.target_button(binding.target, true, ctx, out);
                } else if released {
                    self.target_button(binding.target, false, ctx, out);
                }
            }
        }
    }

    fn target_software(&self, target: LearnTarget, ctx: &LiveContext) -> f32 {
        let byte = |v: u8| f32::from(v) / 127.0;
        match target {
            LearnTarget::DeviceParam {
                instance,
                device,
                ctrl,
            } => {
                let snap = ctx.instance(instance as usize).snapshot;
                let block = snap.live[device.id() as usize].as_slice();
                block.get(ctrl as usize).map(|v| byte(*v)).unwrap_or(0.0)
            }
            LearnTarget::StudioKnob { instance, byte: b } => {
                byte(ctx.instance(instance as usize).studio_params[(b as usize).min(32)])
            }
            LearnTarget::MixerChannel {
                instance,
                channel,
                field,
            } => {
                let ictx = ctx.instance(instance as usize);
                if channel >= 4 {
                    return byte(if field == 2 {
                        ictx.studio_pan
                    } else {
                        ictx.studio_level
                    });
                }
                let ch = ictx.snapshot.mixer.channels[channel as usize];
                byte(match field {
                    0 => ch.enabled.saturating_mul(127),
                    1 => ch.level,
                    2 => ch.pan,
                    3 => ch.send,
                    4 => ch.dist,
                    _ => ch.reverb_send,
                })
            }
            LearnTarget::InstanceGain { instance } => ctx.instance(instance as usize).gain,
            LearnTarget::MasterGain => ctx.master_gain,
            LearnTarget::MasterTempo => ((ctx.tempo as f32 - 60_000.0) / 140_000.0).clamp(0.0, 1.0),
            LearnTarget::Shuffle { instance } => byte(ctx.instance(instance as usize).shuffle),
            _ => 0.0,
        }
    }

    fn target_set(
        &mut self,
        target: LearnTarget,
        value: f32,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let v = (value.clamp(0.0, 1.0) * 127.0).round() as u8;
        match target {
            LearnTarget::DeviceParam {
                instance,
                device,
                ctrl,
            } => out.push(cmd(
                instance as usize,
                Command::DeviceParam {
                    device,
                    ctrl,
                    value: v,
                },
            )),
            LearnTarget::StudioKnob { instance, byte } => out.push(LiveEffect::StudioKnob {
                instance: instance as usize,
                byte: byte as usize,
                value: v,
            }),
            LearnTarget::MixerChannel {
                instance,
                channel,
                field,
            } => {
                if channel >= 4 {
                    out.push(LiveEffect::StudioBus {
                        instance: instance as usize,
                        field: if field == 2 { 2 } else { 1 },
                        value: v,
                    });
                } else {
                    out.push(cmd(
                        instance as usize,
                        Command::MixerChannel {
                            channel,
                            field,
                            value: v,
                        },
                    ));
                }
            }
            LearnTarget::InstanceGain { instance } => out.push(LiveEffect::Gain {
                instance: instance as usize,
                value: value.clamp(0.0, 1.0),
            }),
            LearnTarget::MasterGain => out.push(LiveEffect::MasterGain(value.clamp(0.0, 1.0))),
            LearnTarget::MasterTempo => out.push(LiveEffect::Tempo(
                60_000 + (value.clamp(0.0, 1.0) * 140_000.0) as u32,
            )),
            LearnTarget::Shuffle { instance } => out.push(LiveEffect::Shuffle {
                instance: instance as usize,
                value: v,
            }),
            _ => {
                let _ = ctx;
            }
        }
    }

    fn target_button(
        &mut self,
        target: LearnTarget,
        on: bool,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        match target {
            LearnTarget::PlayToggle { instance } if on => out.push(LiveEffect::PlayToggle {
                instance: instance as usize,
            }),
            LearnTarget::Stop { instance } if on => out.push(LiveEffect::Stop {
                instance: instance as usize,
            }),
            LearnTarget::FocusInstrument {
                instance,
                instrument,
            } if on => self.set_focus(instance as usize, instrument, out),
            LearnTarget::Mode { instance, mode } if on => {
                let instance = instance as usize;
                let mut settings = self.instances[instance].settings;
                settings.mode = mode;
                out.extend(self.instances[instance].set_settings(instance, settings));
                out.push(LiveEffect::Mode { instance, mode });
                out.push(LiveEffect::SettingsChanged { instance });
            }
            LearnTarget::Pattern {
                instance,
                instrument,
                pattern,
            } if on => {
                let instance = instance as usize;
                let ictx = ctx.instance(instance);
                out.extend(
                    self.instances[instance].pattern_select(instance, instrument, pattern, &ictx),
                );
            }
            LearnTarget::Audition {
                instance,
                instrument,
                voice,
            } if on => {
                let instance = instance as usize;
                match instrument {
                    LiveInstrument::Tr707 => out.push(cmd(
                        instance,
                        Command::StudioAudition {
                            lane: voice.min(10),
                            step: 0,
                        },
                    )),
                    LiveInstrument::Tr808 | LiveInstrument::Tr909 => {
                        if let Some(device) = instrument.device() {
                            out.push(cmd(
                                instance,
                                Command::LiveHit {
                                    device,
                                    note: instrument.voice_note(voice),
                                    velocity: 112,
                                },
                            ));
                        }
                    }
                    _ => out.push(LiveEffect::Status(
                        "303 não tem disparo: use transpose com nota segurada".to_string(),
                    )),
                }
            }
            // Switch-like knob targets take 127/0 on press/release.
            LearnTarget::DeviceParam { .. }
            | LearnTarget::StudioKnob { .. }
            | LearnTarget::MixerChannel { .. }
            | LearnTarget::InstanceGain { .. }
            | LearnTarget::MasterGain
            | LearnTarget::Shuffle { .. } => {
                self.target_set(target, if on { 1.0 } else { 0.0 }, ctx, out)
            }
            _ => {}
        }
    }
}

/// The anchor window (the old router's adaptive map), Note mode only.
fn adapt_note(instrument: LiveInstrument, anchor: u8, note: u8) -> Option<u8> {
    let i = note.checked_sub(anchor)?;
    match instrument {
        LiveInstrument::Tb303_1 | LiveInstrument::Tb303_2 => (i < 24).then_some(note),
        LiveInstrument::Tr808 => {
            const LANES: [Option<u8>; 12] = [
                None,
                Some(36),
                Some(38),
                Some(43),
                Some(47),
                Some(50),
                Some(37),
                Some(39),
                Some(56),
                Some(49),
                Some(46),
                Some(42),
            ];
            LANES.get(i as usize).copied().flatten()
        }
        LiveInstrument::Tr909 | LiveInstrument::Tr707 => {
            const LANES: [u8; 11] = [36, 38, 43, 47, 50, 37, 39, 42, 46, 49, 51];
            LANES.get(i as usize).copied()
        }
    }
}

impl LiveRig {
    fn side_instance(&self, side: u8) -> usize {
        if self.instances.len() < 2 {
            0
        } else {
            (side as usize).min(1)
        }
    }

    fn takeover_knob(
        &mut self,
        source: &str,
        target: &str,
        software: f32,
        value: u8,
    ) -> Option<f32> {
        let physical = f32::from(value) / 127.0;
        let key = format!("bcd:{source}:{target}");
        self.takeover
            .apply(&key, software, physical)
            .then_some(physical)
    }

    fn fx_param_effect(
        &mut self,
        source: &str,
        instance: usize,
        param: FxParam,
        value: u8,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let ictx = ctx.instance(instance);
        let (software, target) = match param {
            FxParam::Param(device, ctrl) => {
                let block = ictx.snapshot.live[device.id() as usize].as_slice();
                (
                    block
                        .get(ctrl as usize)
                        .map(|v| f32::from(*v) / 127.0)
                        .unwrap_or(0.0),
                    format!("param:{instance}:{}:{ctrl}", device.id()),
                )
            }
            FxParam::StudioByte(byte) => (
                f32::from(ictx.studio_params[byte.min(32)]) / 127.0,
                format!("studio:{instance}:{byte}"),
            ),
        };
        if self
            .takeover_knob(source, &target, software, value)
            .is_none()
        {
            return;
        }
        match param {
            FxParam::Param(device, ctrl) => out.push(cmd(
                instance,
                Command::DeviceParam {
                    device,
                    ctrl,
                    value,
                },
            )),
            FxParam::StudioByte(byte) => out.push(LiveEffect::StudioKnob {
                instance,
                byte,
                value,
            }),
        }
    }

    fn rotary(
        &mut self,
        source: &str,
        side: u8,
        slot: usize,
        value: u8,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let instance = self.side_instance(side);
        let instrument = self.instances[instance].focus;
        let voice = self.instances[instance].voice[instrument.index()];
        let param = match instrument {
            LiveInstrument::Tb303_1 | LiveInstrument::Tb303_2 => {
                let device = instrument.device().unwrap_or(Device::Tb303_1);
                // LOW cutoff, MID resonance, HIGH decay.
                Some(FxParam::Param(device, [3, 4, 6][slot.min(2)]))
            }
            _ => fx_bank(instrument, voice)[slot.min(2)],
        };
        if let Some(param) = param {
            self.fx_param_effect(source, instance, param, value, ctx, out);
        }
    }

    fn pattern_step(
        &mut self,
        instance: usize,
        step: i32,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        let instrument = self.instances[instance].focus;
        let ictx = ctx.instance(instance);
        let current = match instrument {
            LiveInstrument::Tr707 => ictx.studio_pattern,
            _ => ictx.snapshot.patterns[instrument.index()].unwrap_or(0),
        };
        let pattern = (i32::from(current) + step).clamp(0, 31) as u8;
        out.extend(self.instances[instance].pattern_select(instance, instrument, pattern, &ictx));
        out.push(LiveEffect::Status(format!(
            "{} pattern {}",
            instrument.name(),
            pattern + 1
        )));
    }

    fn apply_bcd(
        &mut self,
        source: &str,
        action: BcdAction,
        time_us: u64,
        ctx: &LiveContext,
        out: &mut Vec<LiveEffect>,
    ) {
        match action {
            BcdAction::Play(side) => out.push(LiveEffect::PlayToggle {
                instance: self.side_instance(side),
            }),
            BcdAction::Gain(side, value) => {
                let instance = self.side_instance(side);
                let software = ctx.instance(instance).gain;
                if let Some(v) =
                    self.takeover_knob(source, &format!("gain:{instance}"), software, value)
                {
                    out.push(LiveEffect::Gain { instance, value: v });
                }
            }
            BcdAction::MasterGain(value) => {
                if let Some(v) = self.takeover_knob(source, "master-gain", ctx.master_gain, value) {
                    out.push(LiveEffect::MasterGain(v));
                }
            }
            BcdAction::MasterTempo(value) => {
                let software = ((ctx.tempo as f32 - 60_000.0) / 140_000.0).clamp(0.0, 1.0);
                if let Some(v) = self.takeover_knob(source, "master-tempo", software, value) {
                    out.push(LiveEffect::Tempo(60_000 + (v * 140_000.0) as u32));
                }
            }
            BcdAction::Shuffle(value) => {
                let software = f32::from(ctx.instance(self.focus_instance).shuffle) / 127.0;
                if self
                    .takeover_knob(source, "shuffle", software, value)
                    .is_some()
                {
                    for instance in 0..self.instances.len() {
                        out.push(LiveEffect::Shuffle { instance, value });
                    }
                }
            }
            BcdAction::Jog(side, step) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                let coarse = self.jog_coarse[(side as usize).min(1)];
                if instrument.is_303() {
                    let step = i32::from(step) * if coarse { 8 } else { 1 };
                    self.pattern_step(instance, step, ctx, out);
                } else {
                    let max = i32::from(instrument.voice_max());
                    let current = i32::from(self.instances[instance].voice[instrument.index()]);
                    let voice = (current + i32::from(step)).clamp(0, max) as u8;
                    self.instances[instance].voice[instrument.index()] = voice;
                    out.push(LiveEffect::Voice {
                        instance,
                        instrument,
                        voice,
                    });
                    out.push(LiveEffect::Status(format!(
                        "{} voz {}",
                        instrument.name(),
                        voice + 1
                    )));
                }
            }
            BcdAction::JogCoarse(side, on) => {
                self.jog_coarse[(side as usize).min(1)] = on;
            }
            BcdAction::PatternStep(side, step) => {
                let instance = self.side_instance(side);
                self.pattern_step(instance, i32::from(step), ctx, out);
            }
            BcdAction::SyncStatus(_) => out.push(LiveEffect::Status(
                "Sincronização automática ativa (LED SYNC = fase travada)".to_string(),
            )),
            BcdAction::FxData(slot, value) => {
                let instance = self.focus_instance;
                let instrument = self.instances[instance].focus;
                let voice = self.instances[instance].voice[instrument.index()];
                if let Some(param) = fx_bank(instrument, voice)[slot as usize] {
                    self.fx_param_effect(source, instance, param, value, ctx, out);
                }
            }
            BcdAction::RotLow(side, value) => self.rotary(source, side, 0, value, ctx, out),
            BcdAction::RotMid(side, value) => self.rotary(source, side, 1, value, ctx, out),
            BcdAction::RotHigh(side, value) => self.rotary(source, side, 2, value, ctx, out),
            BcdAction::RotGain(side, value) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                let ictx = ctx.instance(instance);
                if instrument == LiveInstrument::Tr707 {
                    let software = f32::from(ictx.studio_level) / 127.0;
                    if self
                        .takeover_knob(source, &format!("mixer:{instance}:4:1"), software, value)
                        .is_some()
                    {
                        out.push(LiveEffect::StudioBus {
                            instance,
                            field: 1,
                            value,
                        });
                    }
                } else {
                    let channel = instrument.index() as u8;
                    let software =
                        f32::from(ictx.snapshot.mixer.channels[channel as usize].level) / 127.0;
                    if self
                        .takeover_knob(
                            source,
                            &format!("mixer:{instance}:{channel}:1"),
                            software,
                            value,
                        )
                        .is_some()
                    {
                        out.push(cmd(
                            instance,
                            Command::MixerChannel {
                                channel,
                                field: 1,
                                value,
                            },
                        ));
                    }
                }
            }
            BcdAction::Macro(value) => {
                // The crossfader as a performance macro on the focus.
                let instance = self.focus_instance;
                let instrument = self.instances[instance].focus;
                let voice = self.instances[instance].voice[instrument.index()];
                let param = match instrument {
                    LiveInstrument::Tb303_1 | LiveInstrument::Tb303_2 => Some(FxParam::Param(
                        instrument.device().unwrap_or(Device::Tb303_1),
                        3,
                    )),
                    _ => fx_bank(instrument, voice)[0],
                };
                if let Some(param) = param {
                    self.fx_param_effect(source, instance, param, value, ctx, out);
                }
            }
            BcdAction::FocusPrev | BcdAction::FocusNext | BcdAction::FocusHome => {
                let instance = self.focus_instance;
                let current = self.instances[instance].focus.index() as i32;
                let next = match action {
                    BcdAction::FocusPrev => (current - 1).clamp(0, 4),
                    BcdAction::FocusNext => (current + 1).clamp(0, 4),
                    _ => 0,
                };
                let instrument =
                    LiveInstrument::from_index(next as usize).unwrap_or(LiveInstrument::Tb303_1);
                self.set_focus(instance, instrument, out);
                out.push(LiveEffect::Status(format!("Foco: {}", instrument.name())));
                if action == BcdAction::FocusHome
                    && let Some(bpm) = self.tap.tap(time_us / 1000)
                {
                    out.push(LiveEffect::Tempo(bpm));
                }
            }
            BcdAction::FocusInstance(side) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                self.set_focus(instance, instrument, out);
            }
            BcdAction::Key => {
                let instance = self.focus_instance;
                let mut settings = self.instances[instance].settings;
                settings.omni_focus = !settings.omni_focus;
                out.extend(self.instances[instance].set_settings(instance, settings));
                out.push(LiveEffect::SettingsChanged { instance });
                out.push(LiveEffect::Status(if settings.omni_focus {
                    "Teclado segue o foco: ligado".to_string()
                } else {
                    "Teclado segue o foco: desligado".to_string()
                }));
            }
            BcdAction::PatternOnOff(side) | BcdAction::KillMid(side) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                let ictx = ctx.instance(instance);
                match instrument.device() {
                    Some(device) => {
                        let block = ictx.snapshot.live[device.id() as usize].as_slice();
                        let on = block.first().copied().unwrap_or(1) == 0;
                        out.push(cmd(
                            instance,
                            Command::Param {
                                device,
                                ctrl: 0,
                                value: u8::from(on),
                            },
                        ));
                    }
                    None => out.push(LiveEffect::StudioEnabled {
                        instance,
                        on: !ictx.studio_enabled,
                    }),
                }
            }
            BcdAction::KillLow(side) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                let ictx = ctx.instance(instance);
                if instrument == LiveInstrument::Tr707 {
                    out.push(LiveEffect::StudioEnabled {
                        instance,
                        on: !ictx.studio_enabled,
                    });
                } else {
                    let channel = instrument.index() as u8;
                    let enabled = ictx.snapshot.mixer.channels[channel as usize].enabled;
                    out.push(cmd(
                        instance,
                        Command::MixerChannel {
                            channel,
                            field: 0,
                            value: u8::from(enabled == 0),
                        },
                    ));
                }
            }
            BcdAction::KillHigh(side) => {
                let instance = self.side_instance(side);
                self.toggle_pcf(instance, ctx, out);
            }
            BcdAction::FxOn => {
                let instance = self.focus_instance;
                self.toggle_pcf(instance, ctx, out);
            }
            BcdAction::Audition(side) => {
                let instance = self.side_instance(side);
                let instrument = self.instances[instance].focus;
                self.set_focus(instance, instrument, out);
                let voice = self.instances[instance].voice[instrument.index()];
                match instrument {
                    LiveInstrument::Tr707 => out.push(cmd(
                        instance,
                        Command::StudioAudition {
                            lane: voice.min(10),
                            step: 0,
                        },
                    )),
                    LiveInstrument::Tr808 | LiveInstrument::Tr909 => {
                        if let Some(device) = instrument.device() {
                            out.push(cmd(
                                instance,
                                Command::LiveHit {
                                    device,
                                    note: instrument.voice_note(voice),
                                    velocity: 112,
                                },
                            ));
                        }
                    }
                    _ => out.push(LiveEffect::Status(format!(
                        "Foco {}: nota segurada transpoe o pattern",
                        instrument.name()
                    ))),
                }
            }
            BcdAction::Retrigger(side) => {
                let instance = self.side_instance(side);
                let tick = ctx.instance(instance).snapshot.tick.max(0) as u32;
                out.push(LiveEffect::Locate {
                    instance,
                    tick: tick / 768 * 768,
                });
            }
            BcdAction::Loop(side) => {
                let instance = self.side_instance(side);
                let on = !ctx.instance(instance).snapshot.loop_on;
                out.push(cmd(instance, Command::LoopOn(on)));
            }
        }
    }

    fn toggle_pcf(&mut self, instance: usize, ctx: &LiveContext, out: &mut Vec<LiveEffect>) {
        let instrument = self.instances[instance].focus;
        let channel = instrument.index() as u8;
        let current = ctx.instance(instance).snapshot.mixer.pcf_id;
        // pcf_id: 0 off, 1..=4 channel 0..=3 (the 707 has no PCF channel:
        // it toggles the master instead, id 1 of comp is not PCF; use off/on
        // of channel 4 -> master PCF is not a thing, so report honestly).
        if instrument == LiveInstrument::Tr707 {
            out.push(LiveEffect::Status(
                "707: PCF é dos canais 303/808/909 (troque o foco)".to_string(),
            ));
            return;
        }
        let value = if current == channel + 1 {
            0
        } else {
            channel + 1
        };
        out.push(cmd(instance, Command::MixerGlobal { id: 2, value }));
    }
}

// ---------------------------------------------------------------------
// Scanner + automatic map generator (Elton, 11/12 23:37): the app scans
// the connected MIDI devices; when a device has a known map it can be
// tested, and when the user finds a problem (or the device is unknown)
// the guided generator asks them to move each control and builds the
// map — saved in the instance (the Learn map) and exportable as a file
// another Reborn can import. The controller library front owns the
// repository maps; this is the shared capture/format core both the
// Live PA and the standalone screens drive.

/// One guided step of the automatic map generator.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorStep {
    pub label: String,
    pub kind: LearnKind,
    pub target: LearnTarget,
}

/// The guided steps for one instance: transport, instrument focus (the
/// controller switches instrument, Elton 11/12 23:29), volume, tempo and
/// the 303-1 cutoff knob.
pub fn generator_steps(instance: u8, instances: usize) -> Vec<GeneratorStep> {
    let side = if instances > 1 {
        format!(" {}", if instance == 0 { "A" } else { "B" })
    } else {
        String::new()
    };
    let mut steps = vec![
        GeneratorStep {
            label: format!("Aperte o botão Play/Pause{side}"),
            kind: LearnKind::Button,
            target: LearnTarget::PlayToggle { instance },
        },
        GeneratorStep {
            label: format!("Aperte o botão Stop{side}"),
            kind: LearnKind::Button,
            target: LearnTarget::Stop { instance },
        },
    ];
    for instrument in LiveInstrument::ALL {
        steps.push(GeneratorStep {
            label: format!("Aperte o botão de foco {}{side}", instrument.name()),
            kind: LearnKind::Button,
            target: LearnTarget::FocusInstrument {
                instance,
                instrument,
            },
        });
    }
    steps.push(GeneratorStep {
        label: format!("Mova o knob/fader de volume{side}"),
        kind: LearnKind::Knob,
        target: LearnTarget::InstanceGain { instance },
    });
    steps.push(GeneratorStep {
        label: "Mova o knob/fader de BPM master".into(),
        kind: LearnKind::Knob,
        target: LearnTarget::MasterTempo,
    });
    steps.push(GeneratorStep {
        label: format!("Mova o knob de cutoff da 303-1{side}"),
        kind: LearnKind::Knob,
        target: LearnTarget::DeviceParam {
            instance,
            device: Device::Tb303_1,
            ctrl: 1,
        },
    });
    steps
}

/// Guided automatic map generation for one device: feed it the device's
/// messages; each CC/note press captures the current step.
#[derive(Clone, Debug)]
pub struct MapGenerator {
    pub source: String,
    pub steps: Vec<GeneratorStep>,
    pub step: usize,
    pub captured: Vec<LearnBinding>,
}

impl MapGenerator {
    pub fn new(source: String, instance: u8, instances: usize) -> Self {
        Self {
            source,
            steps: generator_steps(instance, instances),
            step: 0,
            captured: Vec::new(),
        }
    }

    pub fn current(&self) -> Option<&GeneratorStep> {
        self.steps.get(self.step)
    }

    pub fn done(&self) -> bool {
        self.step >= self.steps.len()
    }

    pub fn skip(&mut self) {
        self.step = (self.step + 1).min(self.steps.len());
    }

    /// Capture one message for the current step. Returns true when a
    /// control was captured (CC any value for a knob, CC >= 64 or a
    /// note press for a button).
    pub fn capture(&mut self, msg: Message) -> bool {
        let Some(step) = self.current().cloned() else {
            return false;
        };
        let trigger = match (step.kind, msg) {
            (
                LearnKind::Knob,
                Message::ControlChange {
                    channel,
                    controller,
                    ..
                },
            ) => LearnTrigger::Cc {
                channel,
                cc: controller,
            },
            (
                LearnKind::Button,
                Message::ControlChange {
                    channel,
                    controller,
                    value,
                },
            ) if value >= 64 => LearnTrigger::Cc {
                channel,
                cc: controller,
            },
            (
                LearnKind::Button,
                Message::NoteOn {
                    channel,
                    note,
                    velocity,
                },
            ) if velocity > 0 => LearnTrigger::Note { channel, note },
            _ => return false,
        };
        // one physical control, one function in the generated map
        self.captured.retain(|b| b.trigger != trigger);
        self.captured.push(LearnBinding {
            source: self.source.clone(),
            trigger,
            kind: step.kind,
            target: step.target,
        });
        self.step += 1;
        true
    }

    /// Apply the generated map to the instance's Learn map.
    pub fn apply(&self, learn: &mut LearnMap) {
        for binding in &self.captured {
            learn.bind(binding.clone());
        }
    }
}

/// The importable map file (`.rebornmap`, plain text): one binding per
/// line, tolerant on import (bad lines are skipped, the rest loads).
pub fn export_map(device: &str, bindings: &[LearnBinding]) -> String {
    let mut out = String::from("# Reborn mapa MIDI v1\n");
    out.push_str(&format!("device: {device}\n"));
    for b in bindings {
        out.push_str(&format!(
            "binding: {}\t{}\t{}\t{}\n",
            b.source,
            b.trigger.code(),
            b.kind.code(),
            b.target.code()
        ));
    }
    out
}

pub fn import_map(text: &str) -> Vec<LearnBinding> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("binding:") else {
            continue;
        };
        let mut it = rest.trim().split('\t');
        let (Some(source), Some(trigger), Some(kind), Some(target)) =
            (it.next(), it.next(), it.next(), it.next())
        else {
            continue;
        };
        if let (Some(trigger), Some(kind), Some(target)) = (
            LearnTrigger::from_code(trigger),
            LearnKind::from_code(kind),
            LearnTarget::from_code(target),
        ) {
            out.push(LearnBinding {
                source: source.to_string(),
                trigger,
                kind,
                target,
            });
        }
    }
    out
}

/// What the scanner knows about one connected device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapStatus {
    /// A built-in/repository map exists (BCD3000/BCD2000 here; the
    /// controller library adds the repository maps).
    Known,
    /// A generated/learned map is saved in the instance.
    Learned(usize),
    /// No map: offer the automatic generator.
    Unknown,
}

pub fn map_status(role: SourceRole, learned_bindings: usize) -> MapStatus {
    if role.is_bcd() {
        MapStatus::Known
    } else if learned_bindings > 0 {
        MapStatus::Learned(learned_bindings)
    } else {
        MapStatus::Unknown
    }
}

impl MapStatus {
    pub fn label(self) -> String {
        match self {
            Self::Known => "mapa encontrado (embutido) — testar".into(),
            Self::Learned(n) => format!("mapa salvo na instância ({n} controles) — testar"),
            Self::Unknown => "sem mapa — gerar mapa automático".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx2() -> LiveContext {
        LiveContext::new(2)
    }

    fn has(effects: &[LiveEffect], needle: &str) -> bool {
        effects.iter().any(|e| format!("{e:?}").contains(needle))
    }

    fn rig2() -> LiveRig {
        let mut rig = LiveRig::new(2);
        rig.set_source_config(SourceConfig {
            id: "Teclado USB".into(),
            role: SourceRole::Keyboard,
            destination: Destination::Focus,
        });
        rig.set_source_config(SourceConfig {
            id: "BCD3000".into(),
            role: SourceRole::Bcd3000,
            destination: Destination::Focus,
        });
        rig.set_source_config(SourceConfig {
            id: "Controladora".into(),
            role: SourceRole::Generic,
            destination: Destination::Channels,
        });
        rig
    }

    #[test]
    fn keyboard_note_18_does_not_play_and_bcd_note_18_does() {
        let mut rig = rig2();
        let ctx = ctx2();
        // A generic keyboard's note 18 is a (low) transpose note, not Play.
        let fx = rig.feed("Teclado USB", 0, &[0x90, 18, 100], &ctx);
        assert!(!has(&fx, "PlayToggle"), "{fx:?}");
        assert!(has(&fx, "Transpose(-18)"), "{fx:?}");
        // The BCD's note 18 on channel 1 is Play A...
        let fx = rig.feed("BCD3000", 0, &[0x90, 18, 127], &ctx);
        assert!(has(&fx, "PlayToggle { instance: 0 }"), "{fx:?}");
        // ...but not on another channel, and it never becomes a note.
        let fx = rig.feed("BCD3000", 0, &[0x91, 18, 127], &ctx);
        assert!(fx.is_empty(), "{fx:?}");
        let fx = rig.feed("BCD3000", 0, &[0x90, 36, 127], &ctx);
        assert!(!has(&fx, "LiveHit"), "{fx:?}");
        assert!(has(&fx, "FocusInstance(1)"), "{fx:?}");
    }

    #[test]
    fn channels_1_to_10_route_both_instances() {
        let mut rig = rig2();
        let ctx = ctx2();
        // Channel 6 = B's 303-1 transpose; channel 9 = B's 909 hit;
        // channel 10 = B's 707 audition; channel 3 = A's 808 hit.
        let fx = rig.feed("Controladora", 0, &[0x95, 48, 100], &ctx);
        assert!(
            has(&fx, "instance: 1") && has(&fx, "Transpose(12)"),
            "{fx:?}"
        );
        let fx = rig.feed("Controladora", 0, &[0x98, 36, 112], &ctx);
        assert!(has(&fx, "LiveHit") && has(&fx, "Tr909"), "{fx:?}");
        let fx = rig.feed("Controladora", 0, &[0x99, 36, 112], &ctx);
        assert!(has(&fx, "StudioAudition { lane: 0"), "{fx:?}");
        let fx = rig.feed("Controladora", 0, &[0x92, 36, 112], &ctx);
        assert!(has(&fx, "LiveHit") && has(&fx, "Tr808"), "{fx:?}");
    }

    #[test]
    fn keyboard_follows_focus_and_note_off_returns_to_origin() {
        let mut rig = rig2();
        let ctx = ctx2();
        // Hold a transpose note on A/303-1, move the focus to B/808, play
        // a drum hit there, then release: the transpose must clear on A.
        let fx = rig.feed("Teclado USB", 0, &[0x90, 48, 100], &ctx);
        assert!(has(&fx, "Transpose(12)"), "{fx:?}");
        let mut sink = Vec::new();
        rig.set_focus(1, LiveInstrument::Tr808, &mut sink);
        let fx = rig.feed("Teclado USB", 0, &[0x90, 36, 112], &ctx);
        assert!(has(&fx, "LiveHit") && has(&fx, "instance: 1"), "{fx:?}");
        let fx = rig.feed("Teclado USB", 0, &[0x80, 48, 0], &ctx);
        assert!(
            has(&fx, "instance: 0") && has(&fx, "Transpose(0)"),
            "{fx:?}"
        );
    }

    #[test]
    fn program_change_switches_instrument_and_pattern() {
        let mut rig = rig2();
        let ctx = ctx2();
        // PC 7 by channels = B's 808; PC 40 = pattern 9 of the routed row.
        let fx = rig.feed("Controladora", 0, &[0xC0, 7], &ctx);
        assert!(has(&fx, "FocusInstance(1)") && has(&fx, "Tr808"), "{fx:?}");
        let fx = rig.feed("Teclado USB", 0, &[0xC0, 40], &ctx);
        assert!(has(&fx, "ctrl: 1, value: 8"), "{fx:?}");
    }

    #[test]
    fn section_ccs_wheels_and_pedal_act_on_the_routed_instrument() {
        let mut rig = rig2();
        let ctx = ctx2();
        // CC74 cutoff on B's 303-2 (channel 7), CC7 its mixer level.
        let fx = rig.feed("Controladora", 0, &[0xB6, 74, 90], &ctx);
        assert!(
            has(&fx, "Tb303_2") && has(&fx, "ctrl: 3, value: 90"),
            "{fx:?}"
        );
        let fx = rig.feed("Controladora", 0, &[0xB6, 7, 80], &ctx);
        assert!(has(&fx, "MixerChannel { channel: 1, field: 1"), "{fx:?}");
        // Bend, mod wheel and sustain on the focused 303.
        let fx = rig.feed("Teclado USB", 0, &[0xE0, 0x00, 0x60], &ctx);
        assert!(has(&fx, "PitchBend(1.0)"), "{fx:?}");
        let fx = rig.feed("Teclado USB", 0, &[0xB0, 1, 64], &ctx);
        assert!(has(&fx, "ModWheel"), "{fx:?}");
        let fx = rig.feed("Teclado USB", 0, &[0xB0, 64, 127], &ctx);
        assert!(has(&fx, "Sustain(true)"), "{fx:?}");
        // The 707's CC74 is the selected lane's level byte, not silence.
        let fx = rig.feed("Controladora", 0, &[0xB9, 74, 90], &ctx);
        assert!(has(&fx, "StudioKnob") && has(&fx, "byte: 3"), "{fx:?}");
    }

    #[test]
    fn modes_latch_gate_note() {
        let mut rig = LiveRig::new(1);
        rig.set_source_config(SourceConfig {
            id: "keys".into(),
            role: SourceRole::Keyboard,
            destination: Destination::Focus,
        });
        let ctx = LiveContext::new(1);
        let mut settings = rig.instances[0].settings;
        settings.mode = LiveMode::Latch;
        rig.instances[0].set_settings(0, settings);
        let fx = rig.feed("keys", 0, &[0x90, 5, 100], &ctx);
        assert!(has(&fx, "ctrl: 1, value: 5"), "{fx:?}");
        settings.mode = LiveMode::Gate;
        rig.instances[0].set_settings(0, settings);
        let fx = rig.feed("keys", 0, &[0x90, 7, 100], &ctx);
        assert!(has(&fx, "Gate") && has(&fx, "pattern: 7"), "{fx:?}");
        let fx = rig.feed("keys", 0, &[0x80, 7, 0], &ctx);
        assert!(has(&fx, "open: false"), "{fx:?}");
        settings.mode = LiveMode::Note;
        rig.instances[0].set_settings(0, settings);
        let fx = rig.feed("keys", 0, &[0x90, 60, 100], &ctx);
        assert!(has(&fx, "EnsureStopped") && has(&fx, "Note {"), "{fx:?}");
    }

    #[test]
    fn learn_bind_fire_remove_and_codes_round_trip() {
        let mut rig = rig2();
        let ctx = ctx2();
        // Arm a knob for B's 909 cutoff-ish ctrl, bind CC20 channel 3.
        rig.arm_learn(
            LearnTarget::DeviceParam {
                instance: 1,
                device: Device::Tr909,
                ctrl: 3,
            },
            LearnKind::Knob,
        );
        let fx = rig.feed("Controladora", 0, &[0xB2, 20, 0], &ctx);
        assert!(has(&fx, "LearnChanged"), "{fx:?}");
        assert_eq!(rig.learn.bindings.len(), 1);
        let binding = rig.learn.bindings[0].clone();
        assert_eq!(binding.source, "Controladora");
        assert_eq!(
            LearnTrigger::from_code(&binding.trigger.code()),
            Some(binding.trigger)
        );
        assert_eq!(
            LearnTarget::from_code(&binding.target.code()),
            Some(binding.target)
        );
        // It fires on B only, and consumes the message (no section CC).
        let fx = rig.feed("Controladora", 0, &[0xB2, 20, 127], &ctx);
        assert!(has(&fx, "instance: 1") && has(&fx, "Tr909"), "{fx:?}");
        // The same CC from another source does not fire it.
        let fx = rig.feed("Teclado USB", 0, &[0xB2, 20, 127], &ctx);
        assert!(!has(&fx, "Tr909"), "{fx:?}");
        // Removal is final.
        rig.learn.remove(0);
        let fx = rig.feed("Controladora", 0, &[0xB2, 20, 127], &ctx);
        assert!(!has(&fx, "Tr909"), "{fx:?}");
        // A pad note learns transport and acts on the press only.
        rig.arm_learn(LearnTarget::PlayToggle { instance: 1 }, LearnKind::Button);
        rig.feed("Controladora", 0, &[0x90, 60, 100], &ctx);
        let fx = rig.feed("Controladora", 0, &[0x90, 60, 100], &ctx);
        assert!(has(&fx, "PlayToggle { instance: 1 }"), "{fx:?}");
        let fx = rig.feed("Controladora", 0, &[0x80, 60, 0], &ctx);
        assert!(!has(&fx, "PlayToggle"), "{fx:?}");
    }

    #[test]
    fn soft_takeover_catches_and_rearms_after_a_panel_edit() {
        let mut t = SoftTakeover::new();
        // Software at 0.5, knob starts at 0: nothing until it crosses.
        assert!(!t.apply("k", 0.5, 0.0));
        assert!(!t.apply("k", 0.5, 0.3));
        assert!(t.apply("k", 0.5, 0.6));
        assert!(t.apply("k", 0.6, 0.7));
        // A panel edit moves the software to 0.1: the knob at 0.7 must
        // catch it again instead of jumping the value.
        assert!(!t.apply("k", 0.1, 0.72));
        assert!(!t.apply("k", 0.1, 0.4));
        assert!(t.apply("k", 0.1, 0.05));
    }

    #[test]
    fn external_clock_start_pulses_stop_and_timeout() {
        let mut rig = rig2();
        rig.set_source_config(SourceConfig {
            id: "Clock USB".into(),
            role: SourceRole::Clock,
            destination: Destination::Focus,
        });
        let ctx = ctx2();
        rig.feed("Clock USB", 0, &[0xFA], &ctx);
        let fx = rig.tick(0, &ctx);
        assert!(has(&fx, "ClockCommand(Stop)"), "{fx:?}");
        assert!(has(&fx, "ClockCommand(Play)"), "{fx:?}");
        // 24 pulses at 120 BPM (20833 us apart) then a tick: tempo+position.
        let mut t = 0u64;
        for _ in 0..24 {
            t += 20_833;
            rig.feed("Clock USB", t, &[0xF8], &ctx);
        }
        let fx = rig.tick(t, &ctx);
        assert!(has(&fx, "Tempo(120"), "{fx:?}");
        assert!(has(&fx, "Position"), "{fx:?}");
        // Stop reaches the master.
        rig.feed("Clock USB", t, &[0xFC], &ctx);
        let fx = rig.tick(t, &ctx);
        assert!(has(&fx, "ClockCommand(Stop)"), "{fx:?}");
        // Start again, then silence: the 500 ms timeout stops it.
        rig.feed("Clock USB", t, &[0xFA], &ctx);
        rig.tick(t, &ctx);
        let fx = rig.tick(t + 600_000, &ctx);
        assert!(has(&fx, "ClockCommand(Stop)"), "{fx:?}");
        assert!(!rig.clock_following());
    }

    #[test]
    fn two_ports_running_status_do_not_corrupt_each_other() {
        let mut rig = rig2();
        let ctx = ctx2();
        // Port 1 starts a note with running status pending; port 2 sends a
        // full message in between; port 1's running-status note must still
        // parse as port 1's channel.
        let fx = rig.feed("Controladora", 0, &[0x92, 36, 112], &ctx);
        assert!(has(&fx, "Tr808"), "{fx:?}");
        let fx = rig.feed("Teclado USB", 0, &[0x90, 48, 100], &ctx);
        assert!(has(&fx, "Transpose(12)"), "{fx:?}");
        let fx = rig.feed("Controladora", 0, &[38, 112], &ctx);
        assert!(has(&fx, "LiveHit") && has(&fx, "Tr808"), "{fx:?}");
    }

    #[test]
    fn settings_and_source_codes_round_trip() {
        let s = LiveSettings {
            mode: LiveMode::Gate,
            remote_channel: 9,
            omni_focus: true,
            bend_range: 12,
            ..Default::default()
        };
        assert_eq!(LiveSettings::from_code(&s.code()), Some(s.sanitized()));
        let c = SourceConfig {
            id: "X".into(),
            role: SourceRole::Bcd2000,
            destination: Destination::Channels,
        };
        assert_eq!(SourceConfig::from_code("X", &c.code()), Some(c));
        assert_eq!(SourceRole::detect("Behringer BCD3000"), SourceRole::Bcd3000);
        assert_eq!(SourceRole::detect("USB Keyboard"), SourceRole::Keyboard);
    }
    #[test]
    fn map_generator_captures_and_map_file_round_trips() {
        let mut generator = MapGenerator::new("Controladora X".into(), 1, 2);
        assert!(generator.current().unwrap().label.contains("Play/Pause B"));
        // a note release / low CC does not capture a button step
        assert!(!generator.capture(Message::ControlChange {
            channel: 0,
            controller: 20,
            value: 0,
        }));
        assert!(generator.capture(Message::NoteOn {
            channel: 0,
            note: 36,
            velocity: 100,
        }));
        generator.skip(); // Stop
        // focus steps: capture 303-1, skip the rest until volume knob
        assert!(generator.capture(Message::ControlChange {
            channel: 0,
            controller: 21,
            value: 127,
        }));
        while !generator.done() && generator.current().unwrap().kind == LearnKind::Button {
            generator.skip();
        }
        assert!(generator.capture(Message::ControlChange {
            channel: 0,
            controller: 7,
            value: 64,
        }));
        while !generator.done() {
            generator.skip();
        }
        assert_eq!(generator.captured.len(), 3);
        // saved in the instance + exportable/importable file
        let mut learn = LearnMap::default();
        generator.apply(&mut learn);
        assert_eq!(learn.bindings.len(), 3);
        let text = export_map("Controladora X", &generator.captured);
        let back = import_map(&text);
        assert_eq!(back, generator.captured);
        // tolerant import: bad lines skipped
        assert_eq!(import_map("lixo\nbinding: ruim\n").len(), 0);
        assert_eq!(map_status(SourceRole::Bcd3000, 0), MapStatus::Known);
        assert_eq!(map_status(SourceRole::Generic, 3), MapStatus::Learned(3));
        assert_eq!(map_status(SourceRole::Generic, 0), MapStatus::Unknown);
    }
}
