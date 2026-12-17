//! The controller map library: a versioned JSON map format, a master
//! index hosted on GitHub, device recognition by MIDI port name, and
//! map application — so a new controller needs a new file in the
//! `controllers/` folder, never a new program (Elton, 11/12 21:44).
//!
//! How it fits: the app lists its MIDI input ports; for each port name
//! [`identify`] finds the device in the [`Index`] (downloaded once from
//! GitHub, cached on disk for offline use — see the `fetch` feature);
//! only that device's [`ControllerMap`] is downloaded. A device the
//! index does not know is not an error: the caller falls back to the
//! generic path (live notes + MIDI Learn). [`MapRuntime`] turns the
//! device's MIDI messages into [`ControllerAction`]s; the standalone
//! and the Live PA translate those into engine commands through their
//! own routing (the plugin receives MIDI from the DAW host, so maps
//! apply there only where the host passes the controller through).
//!
//! The format is documented in `docs/controllers.md`; the maps and the
//! index live in `controllers/` in the repository (the same folder in
//! Reborn-338 and Open-Reborn-338). Every map credits its source and
//! carries the source's confidence level: a forum map is `unverified`
//! until it passes the schema and a consistency check.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[cfg(feature = "fetch")]
pub mod fetch;

/// The canonical target registry: what a map target means in every
/// app, resolved the same way (standalone, Live PA, plugin).
pub mod targets;

/// The compiled map: a fixed table the real-time thread applies
/// without allocating (the plugin's process side).
pub mod compiled;

/// Scanner, guided map test and the automatic map generator.
pub mod generate;

/// The map format identifier every map file carries.
pub const MAP_FORMAT: &str = "reborn-controller-map";
/// The index format identifier the master file carries.
pub const INDEX_FORMAT: &str = "reborn-controller-index";
/// The format version this crate reads (a newer version is refused,
/// never half-applied).
pub const FORMAT_VERSION: u32 = 1;

/// Where the master index lives, in priority order: the development
/// repository first, the public open-source repository as the mirror.
/// A new controller lands in `controllers/` and every installed app
/// sees it on the next index refresh — no program update.
pub const INDEX_URLS: &[&str] = &[
    "https://raw.githubusercontent.com/esaaraujo-lab/Reborn-338/main/controllers/index.json",
    "https://raw.githubusercontent.com/esaaraujo-lab/Open-Reborn-338/main/controllers/index.json",
];

/// What kind of device a map describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    /// Buttons, knobs, faders, jogs (a DJ/performance controller).
    Controller,
    /// A keyboard: its keys play live notes.
    Keyboard,
    /// A pad grid: pads trigger drums/patterns.
    Pads,
    /// A mixer/control surface: faders and rotaries.
    Surface,
}

/// How much the map's source can be trusted. A forum map starts
/// `unverified` and is only promoted after the schema/converter and a
/// consistency check (plausible channels/numbers, no internal
/// conflict); manufacturer charts and official repositories are
/// `verified`; maintained community mappings are `community`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Verified,
    Community,
    Unverified,
}

impl Confidence {
    /// Tie-break rank in [`identify`]: verified beats community
    /// beats unverified when patterns are equally specific.
    fn rank(self) -> u8 {
        match self {
            Confidence::Verified => 2,
            Confidence::Community => 1,
            Confidence::Unverified => 0,
        }
    }
}

/// Where a map came from: the credit every map carries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    /// The source's name ("Mixxx mapping", "Behringer manual", ...).
    pub name: String,
    /// The source page/file the mapping data was taken from.
    pub url: String,
    /// The source's license, as written there ("GPL-2.0-or-later", ...).
    pub license: String,
    /// The credit line for the original mapping's author(s).
    pub credit: String,
    pub confidence: Confidence,
}

/// A USB vendor/product id pair, hex strings ("0x1397").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsbId {
    pub vid: String,
    pub pid: String,
}

/// How a plugged device is recognized.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Match {
    /// Substrings of the MIDI port name (case-insensitive) that
    /// identify the device. The longest matching pattern across the
    /// index wins, so "ddj-400" beats a generic "ddj". A specific
    /// map's pattern must identify the model: brand-only or
    /// family-only patterns ("pioneer", "dj", "mixtrack") are
    /// refused by validation, so an unknown device of a known brand
    /// falls to the generic path instead of downloading a wrong map.
    /// Only the generic maps keep family patterns.
    pub port_patterns: Vec<String>,
    /// Explicit recognition priority (default 0): breaks ties
    /// between equally specific patterns before confidence does.
    /// The manual-verified BCD maps carry 10 so the base device's
    /// port name never resolves to a community variant map.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub priority: i32,
    /// USB ids when known (informational today: recognition is by
    /// port name, which is what every OS MIDI stack exposes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub usb: Vec<UsbId>,
    /// The device sends on a configurable channel (the BCDs do): the
    /// bindings' channel is the factory default and the runtime
    /// matches any channel. Only safe when the caller routes by port
    /// (source-aware input), never on a merged stream.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_channel: bool,
}

/// The MIDI message a control sends (or an LED receives).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MidiBinding {
    /// A control change: channel 1..=16, controller 0..=127.
    Cc { channel: u8, number: u8 },
    /// A note (button/pad): channel 1..=16, note 0..=127.
    Note { channel: u8, number: u8 },
    /// A key/pad range (keyboard, pad grid): notes low..=high.
    NoteRange { channel: u8, low: u8, high: u8 },
    /// A pitch bend (channel 1..=16), 14-bit.
    PitchBend { channel: u8 },
}

/// The physical control a map entry describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlType {
    Knob,
    Fader,
    Button,
    Pad,
    Jog,
    Keys,
    Encoder,
}

/// How a continuous control reports its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behavior {
    /// The value is the position, 0..=127 (knob/fader).
    #[default]
    Absolute,
    /// Each message is a step (jog/encoder); see [`Relative`].
    Relative,
    /// A press/release (button/pad).
    Momentary,
    /// Each press flips the state (button with a latched LED).
    Toggle,
}

/// How a relative control encodes its steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relative {
    /// 64 is still, 65.. is +, 63.. is - (the common jog encoding).
    #[default]
    Offset64,
    /// Values 1..=63 are +, 127..=65 are - (two's complement).
    TwosComplement,
    /// Bit 6 is the sign, bits 0..=5 the magnitude.
    SignMagnitude,
}

/// Which instance a target acts on. The standalone has one instance,
/// so `a` and `focused` are the same there; the Live PA has two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Instance {
    A,
    B,
    #[default]
    Focused,
    Both,
}

/// Which instrument a target acts on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Instrument {
    #[serde(rename = "303-1")]
    Tb303_1,
    #[serde(rename = "303-2")]
    Tb303_2,
    #[serde(rename = "808")]
    Tr808,
    #[serde(rename = "909")]
    Tr909,
    #[serde(rename = "707")]
    Tr707,
    #[default]
    Focused,
}

/// What a control does in the Reborn. `function` is one of the stable
/// names in [`FUNCTIONS`]; the optional fields qualify it. A control
/// with no target is known hardware with no Reborn function yet — it
/// stays available for MIDI Learn, never silently bound to a guess.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub function: String,
    #[serde(default)]
    pub instance: Instance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument: Option<Instrument>,
    /// A named parameter for `instrument.param` / `mixer.channel`
    /// ("cutoff", "resonance", "level", "pan", ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    /// A slot/index for banked targets (FX data slot, pattern bank).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u8>,
}

/// The stable target-function vocabulary. Adding a function is a
/// format-compatible change (old apps ignore unknown functions and
/// leave the control to Learn); renaming one is not.
pub const FUNCTIONS: &[&str] = &[
    "transport.play",
    "transport.stop",
    "transport.play_toggle",
    "transport.record",
    "transport.retrigger",
    "transport.tap_tempo",
    "tempo.master",
    "tempo.nudge",
    "shuffle",
    "instance.volume",
    "instance.focus",
    "instance.load_prev",
    "instance.load_next",
    "instrument.focus_next",
    "instrument.focus_prev",
    "instrument.focus_home",
    "instrument.pattern_on_off",
    "instrument.param",
    "pattern.bank",
    "pattern.select",
    "voice.select",
    "mixer.master",
    "mixer.channel",
    "mixer.mute_focused",
    "fx.data",
    "fx.toggle",
    "loop.toggle",
    "live_notes",
    "live_transpose_latch",
    "macro",
    "live_bend",
    "live_mod",
    "live_sustain",
    "jog",
];

/// The LED feedback a control has, if any.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Led {
    pub midi: MidiBinding,
    /// The value that lights it.
    pub on: u8,
    /// The value that turns it off.
    pub off: u8,
}

/// One physical control of the device.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Control {
    /// Stable id inside the map ("play_a", "knob_filter_1", ...).
    pub id: String,
    /// The label printed on the hardware.
    pub label: String,
    #[serde(rename = "type")]
    pub control_type: ControlType,
    pub midi: MidiBinding,
    #[serde(default)]
    pub behavior: Behavior,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relative: Option<Relative>,
    /// Soft takeover: an absolute control only acts once it crosses
    /// the software value (no jump when the map loads).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub takeover: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub led: Option<Led>,
    /// The modifier layer this control lives on: it only acts while
    /// a control with `sets_modifier` of the same name is held (or
    /// toggled on). `None` is the primary layer. Additive in format
    /// v1: old maps have no layers and read exactly as before; an
    /// old app reading a layered map refuses it (the layers share
    /// MIDI messages) and falls back to the generic path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<String>,
    /// This button holds/toggles the named modifier layer (the
    /// second page). A setter has no target of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sets_modifier: Option<String>,
}

/// One device's map file (`controllers/maps/<id>.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControllerMap {
    pub format: String,
    pub version: u32,
    /// The registry id ("behringer-bcd3000"): the file's name too.
    pub id: String,
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    pub kind: DeviceKind,
    #[serde(rename = "match")]
    pub match_: Match,
    pub source: Source,
    pub controls: Vec<Control>,
}

/// One entry of the master index: enough to recognize the device and
/// fetch only its map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexEntry {
    pub id: String,
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    pub kind: DeviceKind,
    pub port_patterns: Vec<String>,
    /// Explicit recognition priority from the map (default 0):
    /// breaks ties between equally specific patterns.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub priority: i32,
    /// The map file, relative to the index ("maps/<id>.json").
    pub file: String,
    /// SHA-256 of the map file's bytes (hex): the download is
    /// verified before it is cached or applied.
    pub sha256: String,
    /// How many controls the map has (shown in the device list).
    pub controls: usize,
    pub confidence: Confidence,
    /// The map source's name, license and credit line, copied from
    /// the map so the library list can show them without downloading
    /// every map (item 6). Additive: an older index without them
    /// still parses, with empty strings.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source_name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub license: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub credit: String,
}

/// The master file (`controllers/index.json`): every known device.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub format: String,
    pub version: u32,
    pub maps: Vec<IndexEntry>,
}

/// A map/index problem, named so the caller can show it and fall back
/// to the generic path instead of applying a broken map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapError(pub String);

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for MapError {}

fn err<T>(msg: impl Into<String>) -> Result<T, MapError> {
    Err(MapError(msg.into()))
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

/// Patterns that name a brand family, not a model. A specific map
/// carrying one would claim every unknown device of that family
/// ("Pioneer DJ DDJ-1000" downloading the DDJ-SB map); validation
/// refuses them outside the generic maps, whose whole job is the
/// family fallback.
const FAMILY_ONLY_PATTERNS: &[&str] = &[
    "dj",
    "cmd",
    "mixtrack",
    "djcontrol",
    "djconsole",
    "kaoss",
    "network",
    "usb audio device",
    "usb audio device (2)",
];

/// The generic maps keep family patterns; every other map's pattern
/// must identify the model (not the brand alone, not the family).
fn check_patterns(id: &str, manufacturer: &str, patterns: &[String]) -> Result<(), MapError> {
    if manufacturer.eq_ignore_ascii_case("generic") {
        return Ok(());
    }
    for p in patterns {
        let q = p.trim().to_lowercase();
        if q == manufacturer.trim().to_lowercase() || FAMILY_ONLY_PATTERNS.contains(&q.as_str()) {
            return err(format!(
                "{id}: port pattern {p:?} names the brand/family, not the model"
            ));
        }
    }
    Ok(())
}

fn check_binding(map: &str, control: &str, b: &MidiBinding) -> Result<(), MapError> {
    let (channel, numbers): (u8, &[u8]) = match b {
        MidiBinding::Cc { channel, number } | MidiBinding::Note { channel, number } => {
            (*channel, std::slice::from_ref(number))
        }
        MidiBinding::NoteRange { channel, low, high } => {
            if low > high {
                return err(format!("{map}/{control}: note range low > high"));
            }
            (*channel, &[*low, *high])
        }
        MidiBinding::PitchBend { channel } => (*channel, &[]),
    };
    if !(1..=16).contains(&channel) {
        return err(format!("{map}/{control}: channel {channel} outside 1..=16"));
    }
    if numbers.iter().any(|n| *n > 127) {
        return err(format!("{map}/{control}: MIDI number outside 0..=127"));
    }
    Ok(())
}

impl ControllerMap {
    /// Parse and validate a map file. Validation is the consistency
    /// check an unverified source must pass: plausible channels and
    /// numbers, unique control ids, no two bound controls fighting
    /// over the same message, known target functions.
    pub fn from_json(text: &str) -> Result<Self, MapError> {
        let map: Self =
            serde_json::from_str(text).map_err(|e| MapError(format!("map JSON: {e}")))?;
        map.validate()?;
        Ok(map)
    }

    pub fn validate(&self) -> Result<(), MapError> {
        if self.format != MAP_FORMAT {
            return err(format!("{}: not a {MAP_FORMAT} file", self.id));
        }
        if self.version > FORMAT_VERSION {
            return err(format!(
                "{}: map version {} is newer than this app reads ({FORMAT_VERSION})",
                self.id, self.version
            ));
        }
        if self.match_.port_patterns.is_empty() {
            return err(format!("{}: no port patterns to recognize it by", self.id));
        }
        check_patterns(&self.id, &self.manufacturer, &self.match_.port_patterns)?;
        let mut ids = std::collections::HashSet::new();
        let mut bound: HashMap<String, &str> = HashMap::new();
        // Modifier layers: every referenced layer needs a setter,
        // a setter is a plain button with no target and no layer of
        // its own (no chained pages).
        let setters: std::collections::HashSet<&str> = self
            .controls
            .iter()
            .filter_map(|c| c.sets_modifier.as_deref())
            .collect();
        for c in &self.controls {
            for name in [&c.modifier, &c.sets_modifier].into_iter().flatten() {
                if name.trim().is_empty() {
                    return err(format!("{}/{}: empty modifier name", self.id, c.id));
                }
            }
            if let Some(layer) = &c.modifier
                && !setters.contains(layer.as_str())
            {
                return err(format!(
                    "{}/{}: modifier layer {layer:?} has no setter control",
                    self.id, c.id
                ));
            }
            if c.sets_modifier.is_some() {
                if c.target.is_some() || c.modifier.is_some() {
                    return err(format!(
                        "{}/{}: a modifier setter has no target and no layer",
                        self.id, c.id
                    ));
                }
                if !matches!(c.behavior, Behavior::Momentary | Behavior::Toggle) {
                    return err(format!(
                        "{}/{}: a modifier setter is momentary or toggle",
                        self.id, c.id
                    ));
                }
            }
        }
        for c in &self.controls {
            if !ids.insert(c.id.as_str()) {
                return err(format!("{}: duplicate control id {}", self.id, c.id));
            }
            check_binding(&self.id, &c.id, &c.midi)?;
            if self.match_.any_channel {
                let channel = match c.midi {
                    MidiBinding::Cc { channel, .. }
                    | MidiBinding::Note { channel, .. }
                    | MidiBinding::NoteRange { channel, .. }
                    | MidiBinding::PitchBend { channel } => channel,
                };
                if channel != 1 {
                    return err(format!(
                        "{}/{}: any_channel maps write bindings on channel 1",
                        self.id, c.id
                    ));
                }
            }
            if let Some(led) = &c.led {
                check_binding(&self.id, &c.id, &led.midi)?;
            }
            if let Some(t) = &c.target {
                if !FUNCTIONS.contains(&t.function.as_str()) {
                    return err(format!(
                        "{}/{}: unknown target function {}",
                        self.id, c.id, t.function
                    ));
                }
                // Two bound controls on the exact same message would
                // fight; the same message unbound (Learn material) or
                // a note range overlapping pads is the hardware's own
                // business and stays allowed.
                if !matches!(c.midi, MidiBinding::NoteRange { .. }) {
                    // The same message on different layers is the
                    // second page working as designed; the same
                    // message twice on one layer still fights.
                    let key = format!("{:?}|{:?}", c.midi, c.modifier);
                    if let Some(other) = bound.insert(key, &c.id) {
                        return err(format!(
                            "{}: controls {other} and {} share one MIDI message",
                            self.id, c.id
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

impl Index {
    pub fn from_json(text: &str) -> Result<Self, MapError> {
        let index: Self =
            serde_json::from_str(text).map_err(|e| MapError(format!("index JSON: {e}")))?;
        if index.format != INDEX_FORMAT {
            return err(format!("not a {INDEX_FORMAT} file"));
        }
        if index.version > FORMAT_VERSION {
            return err(format!(
                "index version {} is newer than this app reads ({FORMAT_VERSION})",
                index.version
            ));
        }
        let mut ids = std::collections::HashSet::new();
        for m in &index.maps {
            if !ids.insert(m.id.as_str()) {
                return err(format!("index: duplicate device id {}", m.id));
            }
            if m.port_patterns.is_empty() {
                return err(format!("index: {} has no port patterns", m.id));
            }
            check_patterns(&m.id, &m.manufacturer, &m.port_patterns)?;
        }
        Ok(index)
    }
}

/// Recognize a plugged device by its MIDI port name. The entry
/// whose longest matching pattern is longest wins (specific beats
/// generic), case-insensitive. Ties are deterministic, never index
/// order: explicit `priority` first, then confidence (verified >
/// community > unverified), then the smaller id — so the base
/// device's map beats a variant map claiming the same port name,
/// and "BCD3000 MIDI 1" resolves to the manual-verified BCD3000.
/// `None` is the generic path, not an error: an unknown device of a
/// known brand matches no specific map (brand/family-only patterns
/// are refused by validation) and falls back to generic + Learn.
pub fn identify<'a>(index: &'a Index, port_name: &str) -> Option<&'a IndexEntry> {
    let lower = port_name.to_lowercase();
    index
        .maps
        .iter()
        .filter_map(|m| {
            m.port_patterns
                .iter()
                .filter(|p| lower.contains(&p.to_lowercase()))
                .map(|p| p.len())
                .max()
                .map(|len| (len, m))
        })
        .max_by(|(len_a, a), (len_b, b)| {
            len_a
                .cmp(len_b)
                .then_with(|| a.priority.cmp(&b.priority))
                .then_with(|| a.confidence.rank().cmp(&b.confidence.rank()))
                .then_with(|| b.id.cmp(&a.id))
        })
        .map(|(_, m)| m)
}

/// A parsed MIDI message, the input [`MapRuntime`] consumes. The
/// caller's own parser (orb-player's) produces these; keeping the
/// type here keeps this crate free of engine dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiMessage {
    ControlChange {
        channel: u8,
        number: u8,
        value: u8,
    },
    NoteOn {
        channel: u8,
        number: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        number: u8,
    },
    PitchBend {
        channel: u8,
        value: u16,
    },
}

impl MidiMessage {
    /// Parse one channel-voice message from raw bytes (channel
    /// 1..=16). `None` for clock/SysEx/truncated: never a map
    /// control.
    pub fn parse(bytes: &[u8]) -> Option<MidiMessage> {
        let status = *bytes.first()?;
        let channel = (status & 0x0f) + 1;
        let number = *bytes.get(1)? & 0x7f;
        match status & 0xf0 {
            0x80 => Some(MidiMessage::NoteOff { channel, number }),
            0x90 => {
                let velocity = *bytes.get(2)? & 0x7f;
                if velocity == 0 {
                    Some(MidiMessage::NoteOff { channel, number })
                } else {
                    Some(MidiMessage::NoteOn {
                        channel,
                        number,
                        velocity,
                    })
                }
            }
            0xb0 => Some(MidiMessage::ControlChange {
                channel,
                number,
                value: *bytes.get(2)? & 0x7f,
            }),
            0xe0 => Some(MidiMessage::PitchBend {
                channel,
                value: (number as u16) | ((*bytes.get(2)? as u16 & 0x7f) << 7),
            }),
            _ => None,
        }
    }
}

/// What a mapped control did: the target, plus the value in the
/// target's terms. The standalone/Live PA routing translates this
/// into engine commands.
#[derive(Clone, Debug, PartialEq)]
pub struct ControllerAction {
    /// The control that moved (its map id).
    pub control: String,
    pub target: Target,
    pub kind: ActionKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActionKind {
    /// An absolute position, 0..=127.
    Absolute(u8),
    /// A relative step (jog/encoder), signed.
    Relative(i32),
    /// A button/pad press (velocity for pads) or release.
    Press(u8),
    Release,
    /// A live note from keys/pads, velocity 0 = release.
    LiveNote {
        note: u8,
        velocity: u8,
    },
}

/// A loaded map, ready to apply: holds the soft-takeover state per
/// absolute control.
pub struct MapRuntime {
    map: ControllerMap,
    /// Per control id: the last software value the caller reported
    /// (or the value the control last drove), and whether the
    /// physical control has crossed it since.
    takeover: HashMap<String, (u8, bool, Option<u8>)>,
    /// Modifier layers currently held/toggled on (the second page).
    modifiers: std::collections::HashSet<String>,
}

impl MapRuntime {
    pub fn new(map: ControllerMap) -> Self {
        Self {
            map,
            takeover: HashMap::new(),
            modifiers: std::collections::HashSet::new(),
        }
    }

    pub fn map(&self) -> &ControllerMap {
        &self.map
    }

    /// Whether a modifier layer is currently held/toggled on.
    pub fn modifier_active(&self, name: &str) -> bool {
        self.modifiers.contains(name)
    }

    /// Tell the runtime the software's current value for a control
    /// (after a load, a panel edit, automation): a takeover control
    /// must cross it again before it acts — no jump.
    pub fn set_software_value(&mut self, control: &str, value: u8) {
        self.takeover
            .insert(control.to_string(), (value, false, None));
    }

    /// Scaled pickup, same as the compiled table: before crossing,
    /// a physical delta moves the software proportionally instead
    /// of leaving a parked knob silent.
    fn takeover_value(&mut self, control: &Control, value: u8) -> Option<u8> {
        if !control.takeover {
            return Some(value);
        }
        match self.takeover.get_mut(&control.id) {
            None => {
                self.takeover
                    .insert(control.id.clone(), (value, true, Some(value)));
                Some(value)
            }
            Some((software, engaged, last)) => {
                let crossed = value.abs_diff(*software) <= 2
                    || last.is_some_and(|l| (l < *software) != (value < *software));
                let previous = last.replace(value);
                if *engaged || crossed {
                    *engaged = true;
                    *software = value;
                    return Some(value);
                }
                let delta = i32::from(value) - i32::from(previous?);
                if delta == 0 {
                    return None;
                }
                let (room, physical) = if delta > 0 {
                    (
                        127 - i32::from(*software),
                        127 - i32::from(previous.unwrap()),
                    )
                } else {
                    (i32::from(*software), i32::from(previous.unwrap()))
                };
                if physical <= 0 {
                    return None;
                }
                let effective = (i32::from(*software) + (delta * room + physical / 2) / physical)
                    .clamp(0, 127) as u8;
                if effective == *software {
                    return None;
                }
                *software = effective;
                Some(effective)
            }
        }
    }

    /// Apply one MIDI message from the device's port. Unmapped and
    /// unbound messages produce nothing (the caller may still offer
    /// them to MIDI Learn).
    pub fn feed(&mut self, msg: MidiMessage) -> Vec<ControllerAction> {
        // A configurable-channel device: normalize to the bindings'
        // channel (the caller routes by port, so this is its stream).
        let msg = if self.map.match_.any_channel {
            match msg {
                MidiMessage::ControlChange { number, value, .. } => MidiMessage::ControlChange {
                    channel: 1,
                    number,
                    value,
                },
                MidiMessage::NoteOn {
                    number, velocity, ..
                } => MidiMessage::NoteOn {
                    channel: 1,
                    number,
                    velocity,
                },
                MidiMessage::NoteOff { number, .. } => MidiMessage::NoteOff { channel: 1, number },
                MidiMessage::PitchBend { value, .. } => {
                    MidiMessage::PitchBend { channel: 1, value }
                }
            }
        } else {
            msg
        };
        // Modifier setters first: holding (momentary) or flipping
        // (toggle) the second page. The setter's own message is
        // consumed — it is a page key, not a performance control.
        let press = match msg {
            MidiMessage::NoteOn { velocity, .. } => Some(velocity > 0),
            MidiMessage::NoteOff { .. } => Some(false),
            MidiMessage::ControlChange { value, .. } => Some(value >= 64),
            MidiMessage::PitchBend { .. } => None,
        };
        if let Some(press) = press {
            let mut consumed = false;
            for c in &self.map.controls {
                let Some(layer) = &c.sets_modifier else {
                    continue;
                };
                let hit = match (c.midi, msg) {
                    (
                        MidiBinding::Note { channel, number },
                        MidiMessage::NoteOn {
                            channel: ch,
                            number: n,
                            ..
                        }
                        | MidiMessage::NoteOff {
                            channel: ch,
                            number: n,
                        },
                    ) => ch == channel && n == number,
                    (
                        MidiBinding::Cc { channel, number },
                        MidiMessage::ControlChange {
                            channel: ch,
                            number: n,
                            ..
                        },
                    ) => ch == channel && n == number,
                    _ => false,
                };
                if hit {
                    consumed = true;
                    match c.behavior {
                        Behavior::Toggle => {
                            if press && !self.modifiers.remove(layer) {
                                self.modifiers.insert(layer.clone());
                            }
                        }
                        _ => {
                            if press {
                                self.modifiers.insert(layer.clone());
                            } else {
                                self.modifiers.remove(layer);
                            }
                        }
                    }
                }
            }
            if consumed {
                return Vec::new();
            }
        }
        let mut out: Vec<(bool, String, ControllerAction)> = Vec::new();
        for i in 0..self.map.controls.len() {
            let control = self.map.controls[i].clone();
            if let Some(layer) = &control.modifier
                && !self.modifiers.contains(layer)
            {
                continue;
            }
            let Some(target) = &control.target else {
                continue;
            };
            let kind = match (control.midi, msg) {
                (
                    MidiBinding::Cc { channel, number },
                    MidiMessage::ControlChange {
                        channel: ch,
                        number: n,
                        value,
                    },
                ) if ch == channel && n == number => match control.behavior {
                    Behavior::Relative => {
                        let step = decode_relative(control.relative.unwrap_or_default(), value);
                        if step == 0 {
                            continue;
                        }
                        ActionKind::Relative(step)
                    }
                    Behavior::Momentary | Behavior::Toggle => {
                        if value >= 64 {
                            ActionKind::Press(value)
                        } else {
                            ActionKind::Release
                        }
                    }
                    Behavior::Absolute => ActionKind::Absolute(value),
                },
                (
                    MidiBinding::Note { channel, number },
                    MidiMessage::NoteOn {
                        channel: ch,
                        number: n,
                        velocity,
                    },
                ) if ch == channel && n == number => {
                    if velocity == 0 {
                        ActionKind::Release
                    } else {
                        ActionKind::Press(velocity)
                    }
                }
                (
                    MidiBinding::Note { channel, number },
                    MidiMessage::NoteOff {
                        channel: ch,
                        number: n,
                    },
                ) if ch == channel && n == number => ActionKind::Release,
                (
                    MidiBinding::NoteRange { channel, low, high },
                    MidiMessage::NoteOn {
                        channel: ch,
                        number: n,
                        velocity,
                    },
                ) if ch == channel && (low..=high).contains(&n) => {
                    ActionKind::LiveNote { note: n, velocity }
                }
                (
                    MidiBinding::NoteRange { channel, low, high },
                    MidiMessage::NoteOff {
                        channel: ch,
                        number: n,
                    },
                ) if ch == channel && (low..=high).contains(&n) => ActionKind::LiveNote {
                    note: n,
                    velocity: 0,
                },
                (
                    MidiBinding::PitchBend { channel },
                    MidiMessage::PitchBend { channel: ch, value },
                ) if ch == channel => ActionKind::Absolute((value >> 7) as u8),
                _ => continue,
            };
            let kind = match kind {
                ActionKind::Absolute(value) => match self.takeover_value(&control, value) {
                    Some(effective) => ActionKind::Absolute(effective),
                    None => continue,
                },
                other => other,
            };
            out.push((
                control.modifier.is_some(),
                format!("{:?}", control.midi),
                ControllerAction {
                    control: control.id.clone(),
                    target: target.clone(),
                    kind,
                },
            ));
        }
        // The second page replaces the primary one on a shared
        // message: while a layer control answers, the base control
        // on the same message stays silent (no double binding).
        let layered: std::collections::HashSet<String> = out
            .iter()
            .filter(|(layer, _, _)| *layer)
            .map(|(_, key, _)| key.clone())
            .collect();
        out.into_iter()
            .filter(|(layer, key, _)| *layer || !layered.contains(key.as_str()))
            .map(|(_, _, action)| action)
            .collect()
    }

    /// The LED message that lights/unlights a control, as raw MIDI
    /// bytes for the device's output port.
    pub fn led_message(&self, control: &str, lit: bool) -> Option<Vec<u8>> {
        let c = self.map.controls.iter().find(|c| c.id == control)?;
        let led = c.led?;
        let value = if lit { led.on } else { led.off };
        Some(match led.midi {
            MidiBinding::Cc { channel, number } => {
                vec![0xB0 | (channel - 1), number, value]
            }
            MidiBinding::Note { channel, number } => {
                vec![0x90 | (channel - 1), number, value]
            }
            _ => return None,
        })
    }
}

fn decode_relative(encoding: Relative, value: u8) -> i32 {
    match encoding {
        Relative::Offset64 => value as i32 - 64,
        Relative::TwosComplement => {
            if value < 64 {
                value as i32
            } else {
                value as i32 - 128
            }
        }
        Relative::SignMagnitude => {
            let magnitude = (value & 0x3F) as i32;
            if value & 0x40 != 0 {
                -magnitude
            } else {
                magnitude
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = r#"{
        "format": "reborn-controller-map", "version": 1,
        "id": "test-pad", "name": "Test Pad", "manufacturer": "Test",
        "model": "Pad", "kind": "controller",
        "match": {"port_patterns": ["test pad", "pad"]},
        "source": {"name": "test", "url": "https://example.invalid",
                   "license": "GPL-3.0-only", "credit": "test",
                   "confidence": "unverified"},
        "controls": [
            {"id": "play_a", "label": "PLAY", "type": "button",
             "midi": {"type": "note", "channel": 1, "number": 18},
             "behavior": "momentary",
             "target": {"function": "transport.play_toggle", "instance": "a"},
             "led": {"midi": {"type": "cc", "channel": 1, "number": 18},
                     "on": 127, "off": 0}},
            {"id": "cutoff", "label": "CUTOFF", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 74},
             "takeover": true,
             "target": {"function": "instrument.param", "instance": "a",
                        "instrument": "303-1", "param": "cutoff"}},
            {"id": "jog_a", "label": "JOG", "type": "jog",
             "midi": {"type": "cc", "channel": 1, "number": 19},
             "behavior": "relative", "relative": "offset64",
             "target": {"function": "jog", "instance": "a"}},
            {"id": "keys", "label": "KEYS", "type": "keys",
             "midi": {"type": "note_range", "channel": 1, "low": 36, "high": 60},
             "target": {"function": "live_notes",
                        "instrument": "focused"}},
            {"id": "mystery", "label": "?", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 99}}
        ]
    }"#;

    #[test]
    fn a_map_parses_validates_and_applies() {
        let map = ControllerMap::from_json(MAP).unwrap();
        let mut rt = MapRuntime::new(map);
        let a = rt.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 18,
            velocity: 127,
        });
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].target.function, "transport.play_toggle");
        assert_eq!(a[0].kind, ActionKind::Press(127));
        // The unbound control and an unknown message stay silent.
        assert!(
            rt.feed(MidiMessage::ControlChange {
                channel: 1,
                number: 99,
                value: 64
            })
            .is_empty()
        );
        // Keys play live notes; the jog decodes relative steps.
        let a = rt.feed(MidiMessage::NoteOn {
            channel: 1,
            number: 36,
            velocity: 100,
        });
        assert_eq!(
            a[0].kind,
            ActionKind::LiveNote {
                note: 36,
                velocity: 100
            }
        );
        let a = rt.feed(MidiMessage::ControlChange {
            channel: 1,
            number: 19,
            value: 65,
        });
        assert_eq!(a[0].kind, ActionKind::Relative(1));
        assert_eq!(rt.led_message("play_a", true), Some(vec![0xB0, 18, 127]));
    }

    #[test]
    fn scaled_takeover_moves_without_jumping() {
        let mut rt = MapRuntime::new(ControllerMap::from_json(MAP).unwrap());
        rt.set_software_value("cutoff", 64);
        let cc = |value| MidiMessage::ControlChange {
            channel: 1,
            number: 74,
            value,
        };
        assert!(rt.feed(cc(10)).is_empty(), "first position only");
        assert_eq!(rt.feed(cc(30))[0].kind, ActionKind::Absolute(75));
        assert_eq!(rt.feed(cc(63)).len(), 1, "crossing engages");
        assert_eq!(rt.feed(cc(90)).len(), 1, "engaged: follows");
        rt.set_software_value("cutoff", 20);
        assert!(rt.feed(cc(90)).is_empty(), "first position after re-arm");
        assert!(matches!(rt.feed(cc(80))[0].kind,
                         ActionKind::Absolute(v) if v < 20));
    }

    #[test]
    fn validation_refuses_inconsistent_maps() {
        let bad = MAP.replace(
            "\"channel\": 1, \"number\": 74",
            "\"channel\": 17, \"number\": 74",
        );
        assert!(ControllerMap::from_json(&bad).is_err());
        let bad = MAP.replace("transport.play_toggle", "dj.crossfader");
        assert!(ControllerMap::from_json(&bad).is_err());
        let bad = MAP.replace("\"number\": 99", "\"number\": 74").replace(
            "\"id\": \"mystery\", \"label\": \"?\", \"type\": \"knob\",\n             \"midi\": {\"type\": \"cc\", \"channel\": 1, \"number\": 74}",
            "\"id\": \"mystery\", \"label\": \"?\", \"type\": \"knob\",\n             \"midi\": {\"type\": \"cc\", \"channel\": 1, \"number\": 74},\n             \"target\": {\"function\": \"shuffle\"}",
        );
        assert!(ControllerMap::from_json(&bad).is_err(), "shared message");
    }

    #[test]
    fn identify_prefers_the_specific_pattern() {
        let index = Index::from_json(
            r#"{"format": "reborn-controller-index", "version": 1, "maps": [
                {"id": "generic-ddj", "name": "DDJ", "manufacturer": "Pioneer",
                 "model": "DDJ", "kind": "controller", "port_patterns": ["ddj"],
                 "file": "maps/generic-ddj.json", "sha256": "00", "controls": 1,
                 "confidence": "community"},
                {"id": "pioneer-ddj-400", "name": "DDJ-400", "manufacturer": "Pioneer",
                 "model": "DDJ-400", "kind": "controller",
                 "port_patterns": ["ddj-400"], "file": "maps/pioneer-ddj-400.json",
                 "sha256": "00", "controls": 1, "confidence": "community"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(
            identify(&index, "Pioneer DDJ-400 MIDI 1").unwrap().id,
            "pioneer-ddj-400"
        );
        assert_eq!(identify(&index, "DDJ-SX3").unwrap().id, "generic-ddj");
        assert!(identify(&index, "Some Keyboard").is_none());
    }

    #[test]
    fn identify_ties_are_deterministic() {
        // Same pattern length on every entry: explicit priority
        // first, then confidence, then the smaller id — never the
        // index order (the entries below are in losing order).
        let index = Index::from_json(
            r#"{"format": "reborn-controller-index", "version": 1, "maps": [
                {"id": "zzz-variant", "name": "Pad X Variant",
                 "manufacturer": "Acme", "model": "Pad X Variant",
                 "kind": "controller", "port_patterns": ["pad x"],
                 "file": "maps/zzz.json", "sha256": "00", "controls": 1,
                 "confidence": "community"},
                {"id": "aaa-base", "name": "Pad X",
                 "manufacturer": "Acme", "model": "Pad X",
                 "kind": "controller", "port_patterns": ["pad x"],
                 "file": "maps/aaa.json", "sha256": "00", "controls": 1,
                 "confidence": "community"},
                {"id": "mmm-verified", "name": "Pad Y",
                 "manufacturer": "Acme", "model": "Pad Y",
                 "kind": "controller", "port_patterns": ["pad y"],
                 "file": "maps/mmm.json", "sha256": "00", "controls": 1,
                 "confidence": "verified"},
                {"id": "bbb-community", "name": "Pad Y",
                 "manufacturer": "Acme", "model": "Pad Y",
                 "kind": "controller", "port_patterns": ["pad y"],
                 "file": "maps/bbb.json", "sha256": "00", "controls": 1,
                 "confidence": "community"},
                {"id": "yyy-priority", "name": "Pad Z",
                 "manufacturer": "Acme", "model": "Pad Z",
                 "kind": "controller", "port_patterns": ["pad z"],
                 "priority": 10,
                 "file": "maps/yyy.json", "sha256": "00", "controls": 1,
                 "confidence": "community"},
                {"id": "ccc-verified", "name": "Pad Z",
                 "manufacturer": "Acme", "model": "Pad Z",
                 "kind": "controller", "port_patterns": ["pad z"],
                 "file": "maps/ccc.json", "sha256": "00", "controls": 1,
                 "confidence": "verified"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(identify(&index, "Pad X MIDI 1").unwrap().id, "aaa-base");
        assert_eq!(identify(&index, "Pad Y MIDI 1").unwrap().id, "mmm-verified");
        assert_eq!(identify(&index, "Pad Z MIDI 1").unwrap().id, "yyy-priority");
    }

    #[test]
    fn validation_refuses_brand_only_patterns() {
        let bad = MAP.replace("\"test pad\", \"pad\"", "\"test\"");
        assert!(ControllerMap::from_json(&bad).is_err(), "brand-only");
        let bad = MAP.replace("\"test pad\", \"pad\"", "\"dj\"");
        assert!(ControllerMap::from_json(&bad).is_err(), "family-only");
    }
    #[test]
    fn modifier_layer_replaces_the_primary_page() {
        // KEY (note 28) holds the "page2" layer: the same knob is
        // cutoff on the primary page and shuffle on page 2, never
        // both at once; releasing KEY returns to the primary page.
        let layered = MAP.replace(
            r#"{"id": "mystery", "label": "?", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 99}}"#,
            r#"{"id": "page2_key", "label": "KEY", "type": "button",
             "midi": {"type": "note", "channel": 1, "number": 28},
             "behavior": "momentary", "sets_modifier": "page2"},
            {"id": "cutoff_page2", "label": "CUTOFF P2", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 74},
             "modifier": "page2",
             "target": {"function": "shuffle", "instance": "a"}}"#,
        );
        let mut rt = MapRuntime::new(ControllerMap::from_json(&layered).unwrap());
        let cc = |value| MidiMessage::ControlChange {
            channel: 1,
            number: 74,
            value,
        };
        assert_eq!(rt.feed(cc(64))[0].target.function, "instrument.param");
        assert!(
            rt.feed(MidiMessage::NoteOn {
                channel: 1,
                number: 28,
                velocity: 127
            })
            .is_empty(),
            "the page key itself is consumed"
        );
        assert!(rt.modifier_active("page2"));
        let a = rt.feed(cc(65));
        assert_eq!(a.len(), 1, "no double binding across pages");
        assert_eq!(a[0].target.function, "shuffle");
        rt.feed(MidiMessage::NoteOff {
            channel: 1,
            number: 28,
        });
        assert!(!rt.modifier_active("page2"));
        assert_eq!(rt.feed(cc(66))[0].target.function, "instrument.param");
        // A layer with no setter, and a setter with a target, refuse.
        let bad = layered.replace(r#""sets_modifier": "page2""#, r#""sets_modifier": "other""#);
        assert!(ControllerMap::from_json(&bad).is_err(), "orphan layer");
        let bad = layered.replace(
            r#""behavior": "momentary", "sets_modifier": "page2"}"#,
            r#""behavior": "momentary", "sets_modifier": "page2",
             "target": {"function": "shuffle"}}"#,
        );
        assert!(
            ControllerMap::from_json(&bad).is_err(),
            "setter with target"
        );
    }
}
