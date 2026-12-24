//! The UI's small settings file: the songs folder, the mods folder and the recent folders of
//! the file browser (task-046), and the startup sound preference (task-074).
//!
//! It is a TOML file (task-107) with the keys `songs_dir` and `mods_dir` (paths, absent when
//! unset), `recent` (an array of paths, newest first), `last_song_dir` and `last_mod_dir`
//! (paths, absent until a file is chosen: the folder of the last song chosen in Open, Save As
//! or Export, and of the last mod; task-144), `startup_sound` (a bool), `theme` (`"modern"`,
//! the default, `"classic"` or `"classic-modern"`: the main window's skin, View > Classic /
//! Classic Modern / Modern, task-267; the
//! old `theme_viewer_filter` of the removed Theme Viewer is ignored and dropped at the next
//! save),
//! `pattern_editor_303_1_pos` and `pattern_editor_303_2_pos` (two integers each, the 303-1 and
//! 303-2 pattern editor windows' left top in points, absent until the window is moved; the
//! standalone app's only, tasks 274 and 290),
//! `pattern_editor_808_pos` (the same of the 808 pattern editor, task-280),
//! `pattern_editor_909_pos` (the same of the 909 pattern editor, task-281),
//! the tables `randomizer_808` and `randomizer_909` (the drum editors' randomizer panels:
//! `mode`, `rows` the highlighted rows of `"bd"`, `"sd"`, ... `"ac"`, `groove`, and the
//! amounts `hits`, `accent` and the 909's `high`, `flam`; absent while all are the
//! defaults, [`crate::drum_randomizer::Settings::default`]),
//! the keys of the audio output (`audio_driver`, `audio_device`, `audio_device_name`,
//! `audio_sample_rate`, `audio_buffer_size`: [`AudioChoice`], Options > Audio Output, task-191)
//! and the table
//! `preferred_mods` (an INFO name to the file name preferred among mods that share it,
//! task-151), so it can be edited by hand. Where it lives (task-289):
//! 1. `$ORB_UI_CONFIG` if set;
//! 2. on Windows, `OpenRB-338.toml` in the program's folder while the marker file
//!    `OpenRB-338.portable` is there (portable mode, `portable.rs`; its content is ignored): when
//!    the local file is present it alone is used, read and written, and the per-user file is never
//!    touched; when it is absent, the per-user settings are read and written into it, and it is
//!    used from then on. A local file that does not parse is an error ([`Settings::load_error`]). A
//!    folder that cannot be written gives one notice ([`Settings::notice`]) and no per-user write.
//!    Without the marker a local file is ignored; the per-user file is used;
//! 3. `OpenRB-338/OpenRB-338.toml` in the platform's configuration folder (`$XDG_CONFIG_HOME`, or
//!    `~/.config` on Linux, `~/Library/Application Support` on macOS, `%APPDATA%` on Windows). When
//!    it is absent and `ui.toml` (its name before task-289) is in that folder, `ui.toml` is copied
//!    to it once; `ui.toml` is never changed or deleted, so an older version still finds its
//!    settings.
//!
//! Reading never fails: a missing or damaged file gives the defaults (a damaged file stays as
//! it is until the next save), a key of the wrong type is skipped and the others kept, and
//! unknown keys are
//! ignored. Saving reads the file again and applies only what this instance changed since it
//! last read or wrote it, so another instance's changes survive (task-229; saves in the same
//! instant can still race, there is no lock). A change is recorded by the setters
//! (`set_songs_dir`, `set_mods_dir`, `set_last_song_dir`, `set_last_mod_dir`,
//! `set_startup_sound`, `set_theme`, `set_pattern_editor_303_1_pos`,
//! `set_pattern_editor_303_2_pos`, `set_pattern_editor_808_pos`,
//! `set_pattern_editor_909_pos`, `set_drum_randomizer`, `set_preferred_mod`), which win over
//! the file even when the value equals what this instance last saw; a field assigned directly
//! counts as changed when it differs from what was last read or written. The list `recent` is
//! changed only through `note_recent` (a folder is pushed onto the file's list; a direct assignment
//! is not merged unless nothing was noted). When the file is missing or damaged at save time, the
//! whole in-memory copy is written, so an unrelated save never resets this instance's values
//! to the defaults; any other read error (not "not found") makes the save fail and leaves the
//! file and these settings alone. The result is written through a unique temporary file in
//! the same folder and a rename, these settings are refreshed from it, and the errors are
//! returned for the browser to show. `base`, `noted` and `dirty` are public only so a struct
//! literal with `..Settings::default()` compiles outside the crate (its `base` is the defaults). A
//! path that is not valid UTF-8 cannot be stored in TOML (and a lossy string would name another
//! folder), so a save leaves it out: a `recent` entry is dropped, `songs_dir`, `mods_dir`,
//! `last_song_dir` and `last_mod_dir` are omitted and fall back to the default. An empty
//! `$ORB_UI_CONFIG` counts as unset. The old `ui.conf` is neither read nor deleted.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use orb_engine::song::Device;
use orb_player::live_mix::LiveControl;
use orb_player::midi::{LearnedMap, LearnedTarget};

use crate::drum_editor::Machine;
use crate::portable::FILE_NAME;

/// How many recent folders are kept.
pub const MAX_RECENT: usize = 8;

/// The audio output the user chose in Options > Audio Output (task-191): the standalone app's
/// only. The default is the platform's first driver, the system default device, the device's
/// default rate and 2048 frames. Stored as the keys `audio_driver`, `audio_device` (cpal's text
/// id, e.g. `CoreAudio:...`), `audio_device_name` (what the status line names a missing device
/// by), `audio_sample_rate` (Hz) and `audio_buffer_size` (frames); the three optional keys are
/// absent for the default. A value of the wrong type or out of range is skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioChoice {
    /// The driver's name; `None`: the platform's default.
    pub driver: Option<String>,
    /// The device's id; `None`: System default.
    pub device: Option<String>,
    /// The device's name when it was chosen.
    pub device_name: Option<String>,
    /// The rate asked for; `None`: Device default.
    pub rate: Option<u32>,
    /// The buffer size in frames.
    pub buffer: u32,
}

/// The buffer size asked for by default: the native output's request (task-176). The web's
/// output has no such setting (its AudioWorklet renders 128-frame quanta).
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_BUFFER: u32 = orb_player::output::BUFFER_FRAMES;
#[cfg(target_arch = "wasm32")]
const DEFAULT_BUFFER: u32 = 2048;

impl Default for AudioChoice {
    fn default() -> Self {
        AudioChoice {
            driver: None,
            device: None,
            device_name: None,
            rate: None,
            buffer: DEFAULT_BUFFER,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl AudioChoice {
    /// The request that opens this choice.
    pub fn request(&self) -> orb_player::devices::Request {
        orb_player::devices::Request {
            driver: self.driver.clone(),
            device: self
                .device
                .as_ref()
                .map(|id| orb_player::devices::DeviceRef {
                    id: id.clone(),
                    name: self.device_name.clone().unwrap_or_else(|| id.clone()),
                }),
            rate: self.rate,
            buffer: self.buffer,
        }
    }

    /// The choice that a request stands for.
    pub fn from_request(r: &orb_player::devices::Request) -> Self {
        AudioChoice {
            driver: r.driver.clone(),
            device: r.device.as_ref().map(|d| d.id.clone()),
            device_name: r.device.as_ref().map(|d| d.name.clone()),
            rate: r.rate,
            buffer: r.buffer,
        }
    }
}

/// The buffer sizes and rates a file may hold: anything else is skipped.
const AUDIO_BUFFERS: std::ops::RangeInclusive<i64> = 16..=65536;
const AUDIO_RATES: std::ops::RangeInclusive<i64> = 8000..=768_000;

/// The look of the main window's panel (View > Classic / Classic Modern / Modern, task-267):
/// the standalone app's only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Theme {
    /// The SVG panel (`skin::svg::modern`): the unified skin, every machine in its RBR
    /// look at once.
    #[default]
    Modern,
    /// Danubio's (deenbee/OpenRB-F38, GPL-3.0) Classic variant
    /// (`skin::svg::deenbee_classic`): Elton 15/12/2026 22:01 — our
    /// old Classic is out, his classic/modern variants are in, with
    /// his finish axes (Grain Tone, Desk Texture, Wood Border). The
    /// classic layout, no RBR 707 row (the 707 lives in the other
    /// skins and the Live PA rack).
    DeenbeeClassic,
    /// Danubio's Modern variant (`skin::svg::deenbee_modern`): his
    /// `modern_ui` parts over the same classic layout table, classic
    /// parts as fallback (as upstream), Reborn wordmark kept.
    DeenbeeModern,
    /// The classic layout with our skin (`skin::svg::classic_modern`): the
    /// five-row classic-modern table (`assets/ui/classic-modern.tsv`:
    /// 303-1, 303-2, 808, 909, 707 last below the 909) drawn with the
    /// modern part set; the 303 rows are the ORB-338X fork's face on
    /// our Classic plate, the same background color as the plate
    /// (Elton, 15/12/2026).
    ClassicModern,
    /// Grafite premium (Elton, 15/12/2026, proposta C): the Modern
    /// rack whole recolored brushed graphite,
    /// warm silver and lit amber (`skin::svg::grafite_premium`).
    GrafitePremium,
    /// Creme premium (Elton, 15/12/2026, proposta D): the Modern
    /// rack whole recolored warm beige, bronze and contained wine
    /// (`skin::svg::creme_premium`).
    CremePremium,
}

impl Theme {
    /// The value stored in the file.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Modern => "modern",
            Theme::DeenbeeClassic => "deenbee-classic",
            Theme::DeenbeeModern => "deenbee-modern",
            Theme::ClassicModern => "classic-modern",
            Theme::GrafitePremium => "grafite-premium",
            Theme::CremePremium => "creme-premium",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "modern" => Some(Theme::Modern),
            "classic" | "deenbee-classic" => Some(Theme::DeenbeeClassic),
            "deenbee-modern" => Some(Theme::DeenbeeModern),
            "classic-modern" => Some(Theme::ClassicModern),
            "grafite-premium" => Some(Theme::GrafitePremium),
            "creme-premium" => Some(Theme::Modern), // Modern is the cream now
            _ => None,
        }
    }

    /// Whether the theme is one of the classic family's (the classic layout): the fixed
    /// rack, no collapse, no module bands (the modern skin alone is modular).
    pub fn is_classic(self) -> bool {
        matches!(
            self,
            Theme::DeenbeeClassic | Theme::DeenbeeModern | Theme::ClassicModern
        )
    }

    /// The skin the page's query asks for (`?skin=classic`, `?skin=classic-modern` or
    /// `?skin=modern`, task-326): none without the parameter, an error with the value
    /// when it is none of them. The first `skin` parameter counts.
    pub fn from_query(query: &str) -> Result<Option<Self>, String> {
        for pair in query.trim_start_matches('?').split('&') {
            if let Some(v) = pair.strip_prefix("skin=") {
                return Self::from_name(v).map(Some).ok_or_else(|| v.to_string());
            }
        }
        Ok(None)
    }

    /// The skin a page load asks for: the query first, then the page's `orb-skin` meta tag,
    /// then none (the saved setting stands). An unknown value in either is an error with
    /// that value.
    pub fn from_load(query: &str, meta: Option<&str>) -> Result<Option<Self>, String> {
        match Self::from_query(query)? {
            Some(theme) => Ok(Some(theme)),
            None => match meta {
                Some(v) => Self::from_name(v).map(Some).ok_or_else(|| v.to_string()),
                None => Ok(None),
            },
        }
    }
}

#[cfg(test)]
mod skin_query_tests {
    use super::Theme;

    #[test]
    fn the_skin_parameter_is_read() {
        assert_eq!(
            Theme::from_query("?skin=classic"),
            Ok(Some(Theme::DeenbeeClassic))
        );
        assert_eq!(
            Theme::from_query("?skin=classic-modern"),
            Ok(Some(Theme::ClassicModern))
        );
        assert_eq!(
            Theme::from_query("?song=a&skin=modern"),
            Ok(Some(Theme::Modern))
        );
        assert_eq!(
            Theme::from_query("skin=classic&skin=modern"),
            Ok(Some(Theme::DeenbeeClassic))
        );
        assert_eq!(Theme::from_query("?song=a"), Ok(None));
        assert_eq!(Theme::from_query(""), Ok(None));
        assert_eq!(Theme::from_query("?skin=Classic"), Err("Classic".into()));
        assert_eq!(Theme::from_query("?skin="), Err(String::new()));
    }

    #[test]
    fn the_load_prefers_the_query_over_the_meta_tag() {
        assert_eq!(
            Theme::from_load("?skin=classic", Some("modern")),
            Ok(Some(Theme::DeenbeeClassic))
        );
        assert_eq!(
            Theme::from_load("", Some("modern")),
            Ok(Some(Theme::Modern))
        );
        assert_eq!(Theme::from_load("", None), Ok(None));
        assert_eq!(Theme::from_load("", Some("modern2")), Err("modern2".into()));
    }
}

/// The standalone app's MIDI settings (Options > MIDI, task-188 and task-184), stored as the
/// The `[midi.learn]` table: the persisted form of [`orb_player::midi::LearnedMap`] (D5/D6).
/// The anchors are the devices' learned notes; the CC bindings are `"cc:device:ctrl:kind"`
/// strings, e.g. `"23:tb303_1:2:knob"`. Malformed entries are skipped on read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct LearnedSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_303_1: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_303_2: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_808: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_909: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_sampler: Option<u8>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cc: Vec<String>,
}

/// The name a device has in a learned CC binding.
pub fn device_name(device: Device) -> &'static str {
    match device {
        Device::Mixer => "mixer",
        Device::Tb303_1 => "tb303_1",
        Device::Tb303_2 => "tb303_2",
        Device::Tr808 => "tr808",
        Device::Tr909 => "tr909",
        Device::Delay => "delay",
        Device::Distortion => "distortion",
        Device::Pcf => "pcf",
        Device::Compressor => "compressor",
    }
}

/// The device a learned CC binding names, if the name is one.
pub fn device_named(name: &str) -> Option<Device> {
    Some(match name {
        "mixer" => Device::Mixer,
        "tb303_1" => Device::Tb303_1,
        "tb303_2" => Device::Tb303_2,
        "tr808" => Device::Tr808,
        "tr909" => Device::Tr909,
        "delay" => Device::Delay,
        "distortion" => Device::Distortion,
        "pcf" => Device::Pcf,
        "compressor" => Device::Compressor,
        _ => return None,
    })
}

impl LearnedSettings {
    /// Whether nothing was learned yet (for the settings file's skip).
    pub fn is_empty(&self) -> bool {
        self.anchor_303_1.is_none()
            && self.anchor_303_2.is_none()
            && self.anchor_808.is_none()
            && self.anchor_909.is_none()
            && self.anchor_sampler.is_none()
            && self.cc.is_empty()
    }

    /// The player's map of these settings (malformed CC entries are skipped).
    pub fn to_map(&self) -> LearnedMap {
        let mut map = LearnedMap {
            anchors: [
                self.anchor_303_1,
                self.anchor_303_2,
                self.anchor_808,
                self.anchor_909,
                self.anchor_sampler,
            ],
            ..Default::default()
        };
        for entry in &self.cc {
            let mut parts = entry.split(':');
            let (Some(cc), Some(second)) = (
                parts.next().and_then(|s| s.parse::<u8>().ok()),
                parts.next(),
            ) else {
                continue;
            };
            // A DJ binding names its control, not a device controller:
            // "{cc}:dj:{control}:knob|button".
            if second == "dj" {
                let (Some(control), Some(kind)) =
                    (parts.next().and_then(LiveControl::from_name), parts.next())
                else {
                    continue;
                };
                if parts.next().is_some() {
                    continue;
                }
                let target = match kind {
                    "knob" | "button" => LearnedTarget::Dj(control),
                    _ => continue,
                };
                map.bind_cc(cc, target);
                continue;
            }
            let (Some(device), Some(ctrl), Some(kind)) = (
                device_named(second),
                parts.next().and_then(|s| s.parse::<u8>().ok()),
                parts.next(),
            ) else {
                continue;
            };
            if parts.next().is_some() {
                continue;
            }
            let target = match kind {
                "knob" => LearnedTarget::Knob { device, ctrl },
                "button" => LearnedTarget::Button { device, ctrl },
                _ => continue,
            };
            map.bind_cc(cc, target);
        }
        map
    }

    /// These settings for a player's map.
    pub fn from_map(map: &LearnedMap) -> Self {
        let mut s = Self {
            anchor_303_1: map.anchors[0],
            anchor_303_2: map.anchors[1],
            anchor_808: map.anchors[2],
            anchor_909: map.anchors[3],
            anchor_sampler: map.anchors[4],
            cc: Vec::new(),
        };
        for (cc, target) in &map.cc {
            match *target {
                LearnedTarget::Dj(control) => {
                    s.cc.push(format!("{cc}:dj:{}:knob", control.name()));
                }
                LearnedTarget::Knob { device, ctrl } => {
                    s.cc.push(format!("{cc}:{}:{ctrl}:knob", device_name(device)));
                }
                LearnedTarget::Button { device, ctrl } => {
                    s.cc.push(format!("{cc}:{}:{ctrl}:button", device_name(device)));
                }
            }
        }
        s
    }
}

/// `[midi]` table of the settings file. All off by default, as the original's Remote MIDI Control
/// and Sync to MIDI Clock are off by default (`docs/midi.md` §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MidiSettings {
    /// The input port to open (`None`: all real ports; on Windows a chosen port that is
    /// absent also falls back to all real ports, so a controller is never blocked behind
    /// a virtual port or a third-party MIDI driver).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_port: Option<String>,
    /// Whether the engine follows an external MIDI Clock (the slave): the tempo knob locks and
    /// the Sync LED lights while on.
    pub sync_to_clock: bool,
    /// Whether the Standard Mapping is on (channel-voice messages move the panel).
    pub remote_control: bool,
    /// The Standard Mapping's channel, 6..=16 (the mapping uses 0..=15 internally).
    /// 16 by default: channels 1..5 are the devices' live-play channels (D2) and the
    /// mapping listens outside them, as the plugin does (`docs/plugin.md` section 8).
    /// An old file with a channel of 1..5 loads as 16.
    pub channel: u8,
    /// Whether the app emits MIDI Clock (the master): other instances follow this one's tempo.
    pub send_clock: bool,
    /// The output port for the master clock (`None`: a virtual port where supported;
    /// on Windows no output until a real port is chosen — no third-party driver).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_port: Option<String>,
    /// The learned map (D5/D6): the `[midi.learn]` table. Empty by default.
    #[serde(default, skip_serializing_if = "LearnedSettings::is_empty")]
    pub learn: LearnedSettings,
    /// Offset IN (D8), in microseconds: added to an incoming message's time before the
    /// router sees it (latency compensation; negative shifts earlier). 0 by default.
    pub input_offset_us: i64,
    /// Delay OUT (D8), in microseconds: the master clock is sent that much later. 0 by
    /// default.
    pub output_delay_us: u64,
    /// The live-performance settings code (`orb_player::live::LiveSettings`:
    /// mode, omni/focus, transpose latch, bend, mod/aftertouch targets,
    /// continuous velocity). Remote on/off and channel stay in the legacy
    /// fields above and win over the code's copies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<String>,
    /// Per-port role/destination codes (`orb_player::live::SourceConfig`),
    /// keyed by port name: the `[midi.sources]` table.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sources: BTreeMap<String, String>,
    /// Learn v2 bindings, one `source\ntrigger\nkind\ntarget` string each
    /// (the shared Live PA/standalone design). The old `[midi.learn]` CC
    /// bindings migrate into these on first use.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learn2: Vec<String>,
    /// The generated/imported controller map saved in this
    /// profile (the scanner/generator, Elton 11/12 23:37): the
    /// map JSON, applied to the recognized port instead of the
    /// library's. Absent: the library map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller_json: Option<String>,
}

impl Default for MidiSettings {
    fn default() -> Self {
        Self {
            input_port: None,
            sync_to_clock: false,
            remote_control: false,
            channel: 16,
            send_clock: false,
            output_port: None,
            learn: LearnedSettings::default(),
            input_offset_us: 0,
            output_delay_us: 0,
            live: None,
            sources: BTreeMap::new(),
            learn2: Vec::new(),
            controller_json: None,
        }
    }
}

impl MidiSettings {
    /// The channel as 0..=15 (what `orb_player::midi::StandardMapping` takes).
    pub fn channel0(&self) -> u8 {
        self.channel.saturating_sub(1).min(15)
    }

    /// The live settings: the stored code (or the defaults), with Remote
    /// and its channel from the legacy fields.
    pub fn live_settings(&self) -> orb_player::live::LiveSettings {
        let mut live = self
            .live
            .as_deref()
            .and_then(orb_player::live::LiveSettings::from_code)
            .unwrap_or_default();
        live.remote_enabled = self.remote_control;
        live.remote_channel = self.channel0();
        live.sanitized()
    }

    pub fn set_live_settings(&mut self, live: orb_player::live::LiveSettings) {
        self.remote_control = live.remote_enabled;
        self.channel = live.remote_channel + 1;
        self.live = Some(live.code());
    }

    /// The shared Learn map: learn2 bindings plus the migrated old
    /// anchors/CC bindings (wildcard source, the mapping channel).
    pub fn live_map(&self) -> orb_player::live::LearnMap {
        use orb_player::live::{
            LearnAnchor, LearnBinding, LearnKind, LearnMap, LearnTarget, LearnTrigger,
            LiveInstrument,
        };
        let mut map = LearnMap::default();
        for (i, anchor) in [
            self.learn.anchor_303_1,
            self.learn.anchor_303_2,
            self.learn.anchor_808,
            self.learn.anchor_909,
            self.learn.anchor_sampler,
        ]
        .into_iter()
        .enumerate()
        {
            if let (Some(base_note), Some(instrument)) = (anchor, LiveInstrument::from_index(i)) {
                map.anchors.push(LearnAnchor {
                    instance: 0,
                    instrument,
                    base_note,
                });
            }
        }
        // Old CC bindings migrate (DJ deck targets that still mean
        // something become performance targets; the rest are dropped).
        let old = self.learn.to_map();
        for (cc, target) in &old.cc {
            let (target, kind) = match *target {
                LearnedTarget::Knob { device, ctrl } => (
                    LearnTarget::DeviceParam {
                        instance: 0,
                        device,
                        ctrl,
                    },
                    LearnKind::Knob,
                ),
                LearnedTarget::Button { device, ctrl } => (
                    LearnTarget::DeviceParam {
                        instance: 0,
                        device,
                        ctrl,
                    },
                    LearnKind::Button,
                ),
                LearnedTarget::Dj(control) => {
                    use orb_player::live_mix::{LiveControl, SideId};
                    match control {
                        LiveControl::Play(_) => {
                            (LearnTarget::PlayToggle { instance: 0 }, LearnKind::Button)
                        }
                        LiveControl::Gain(_) => {
                            (LearnTarget::InstanceGain { instance: 0 }, LearnKind::Knob)
                        }
                        LiveControl::Master | LiveControl::Xfade => {
                            (LearnTarget::MasterGain, LearnKind::Knob)
                        }
                        LiveControl::Pitch(SideId::A) => {
                            (LearnTarget::MasterTempo, LearnKind::Knob)
                        }
                        _ => continue,
                    }
                }
            };
            map.bind(LearnBinding {
                source: "*".to_string(),
                trigger: LearnTrigger::Cc {
                    channel: self.channel0(),
                    cc: *cc,
                },
                kind,
                target,
            });
        }
        for entry in &self.learn2 {
            let mut parts = entry.split('\n');
            let (Some(source), Some(trigger), Some(kind), Some(target)) = (
                parts.next(),
                parts.next().and_then(LearnTrigger::from_code),
                parts.next().and_then(LearnKind::from_code),
                parts.next().and_then(LearnTarget::from_code),
            ) else {
                continue;
            };
            map.bind(LearnBinding {
                source: source.to_string(),
                trigger,
                kind,
                target,
            });
        }
        map
    }

    /// Store the shared Learn map (anchors keep their old fields; the old
    /// CC list is cleared so migrated bindings do not duplicate).
    pub fn set_live_map(&mut self, map: &orb_player::live::LearnMap) {
        self.learn = LearnedSettings {
            anchor_303_1: map.anchor(0, orb_player::live::LiveInstrument::Tb303_1),
            anchor_303_2: map.anchor(0, orb_player::live::LiveInstrument::Tb303_2),
            anchor_808: map.anchor(0, orb_player::live::LiveInstrument::Tr808),
            anchor_909: map.anchor(0, orb_player::live::LiveInstrument::Tr909),
            anchor_sampler: map.anchor(0, orb_player::live::LiveInstrument::Tr707),
            cc: Vec::new(),
        };
        self.learn2 = map
            .bindings
            .iter()
            .map(|b| {
                format!(
                    "{}\n{}\n{}\n{}",
                    b.source,
                    b.trigger.code(),
                    b.kind.code(),
                    b.target.code()
                )
            })
            .collect();
    }
}

/// Desk texture around the rack. Concept by Danubio (deenbee/OpenRB-F38,
/// GPL-3.0), ported manually; Houndstooth excluded (Elton, 15/12/2026).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DeskTexture {
    #[default]
    Fine,
    Coarse,
    Brushed,
    Carbon,
    Dots,
    Clean,
}
impl DeskTexture {
    pub const ALL: [Self; 6] = [
        Self::Fine,
        Self::Coarse,
        Self::Brushed,
        Self::Carbon,
        Self::Dots,
        Self::Clean,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Fine => "fine",
            Self::Coarse => "coarse",
            Self::Brushed => "brushed",
            Self::Carbon => "carbon",
            Self::Dots => "dots",
            Self::Clean => "clean",
        }
    }
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == s)
    }
    pub fn label(self, pt: bool) -> &'static str {
        match (self, pt) {
            (Self::Fine, true) => "Fina",
            (Self::Fine, false) => "Fine",
            (Self::Coarse, true) => "Grossa",
            (Self::Coarse, false) => "Coarse",
            (Self::Brushed, true) => "Escovada",
            (Self::Brushed, false) => "Brushed",
            (Self::Carbon, _) => "Carbon",
            (Self::Dots, true) => "Pontos",
            (Self::Dots, false) => "Dots",
            (Self::Clean, true) => "Limpa",
            (Self::Clean, false) => "Clean",
        }
    }
}

/// Grain tone of the deenbee Classic variant's grainy plates (his
/// Grain Tone axis, Danubio/deenbee GPL-3.0): 8 tones, Custom = free
/// hue 0-360. Only the Classic variant reads it, as upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GrainTone {
    #[default]
    Classic,
    Purple,
    Pink,
    Brown,
    Green,
    Gray,
    Black,
    Custom,
}
impl GrainTone {
    pub const ALL: [Self; 8] = [
        Self::Classic,
        Self::Purple,
        Self::Pink,
        Self::Brown,
        Self::Green,
        Self::Gray,
        Self::Black,
        Self::Custom,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Brown => "brown",
            Self::Green => "green",
            Self::Gray => "gray",
            Self::Black => "black",
            Self::Custom => "custom",
        }
    }
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.name() == s)
    }
    /// Hue rotation in degrees (his values); None = identity
    /// (Classic) or desaturate (Gray/Black).
    pub fn hue(self, custom: i32) -> Option<f32> {
        match self {
            Self::Classic | Self::Gray | Self::Black => None,
            Self::Purple => Some(65.0),
            Self::Pink => Some(110.0),
            Self::Brown => Some(190.0),
            Self::Green => Some(250.0),
            Self::Custom => Some(custom.rem_euclid(360) as f32),
        }
    }
    pub fn label(self, pt: bool) -> &'static str {
        match (self, pt) {
            (Self::Classic, true) => "Clássico",
            (Self::Classic, false) => "Classic",
            (Self::Purple, true) => "Roxo",
            (Self::Purple, false) => "Purple",
            (Self::Pink, true) => "Rosa",
            (Self::Pink, false) => "Pink",
            (Self::Brown, true) => "Marrom",
            (Self::Brown, false) => "Brown",
            (Self::Green, true) => "Verde",
            (Self::Green, false) => "Green",
            (Self::Gray, true) => "Cinza",
            (Self::Gray, false) => "Gray",
            (Self::Black, true) => "Preto",
            (Self::Black, false) => "Black",
            (Self::Custom, true) => "Personalizado",
            (Self::Custom, false) => "Custom",
        }
    }
}

/// Wood border of the deenbee variants (his Wood Border axis,
/// Danubio/deenbee GPL-3.0): 5 woods for the side cheeks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WoodBorder {
    #[default]
    Original,
    Oak,
    Walnut,
    Cherry,
    Ebony,
}
impl WoodBorder {
    pub const ALL: [Self; 5] = [
        Self::Original,
        Self::Oak,
        Self::Walnut,
        Self::Cherry,
        Self::Ebony,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Oak => "oak",
            Self::Walnut => "walnut",
            Self::Cherry => "cherry",
            Self::Ebony => "ebony",
        }
    }
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.name() == s)
    }
    pub fn label(self, pt: bool) -> &'static str {
        match (self, pt) {
            (Self::Original, _) => "Original",
            (Self::Oak, true) => "Carvalho",
            (Self::Oak, false) => "Oak",
            (Self::Walnut, true) => "Nogueira",
            (Self::Walnut, false) => "Walnut",
            (Self::Cherry, true) => "Cerejeira",
            (Self::Cherry, false) => "Cherry",
            (Self::Ebony, true) => "Ébano",
            (Self::Ebony, false) => "Ebony",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// The original's preference "Play Mod Startup Sound" (on by default: the preferences'
    /// constructor `sub_41CAA4` sets it, 0x41CB13): a mod change plays the mod's startup
    /// sound. Stored as the bool `startup_sound`.
    pub startup_sound: bool,
    /// Where songs are opened from and saved to by default (`None`: the documents folder).
    pub songs_dir: Option<PathBuf>,
    /// Where mods are looked for by default (`None`: the documents folder).
    pub mods_dir: Option<PathBuf>,
    /// The folders files were last chosen in, newest first.
    pub recent: Vec<PathBuf>,
    /// The folder of the last song chosen in Open, Save As or Export (task-144): where those
    /// dialogs start while it exists.
    pub last_song_dir: Option<PathBuf>,
    /// The folder of the last mod chosen in the mod dialog: where that dialog starts while it
    /// exists.
    pub last_mod_dir: Option<PathBuf>,
    /// The mod file preferred for an INFO name that several mods share (task-151): INFO name
    /// to file name. Stored as the table `preferred_mods`. Names are compared ignoring ASCII
    /// case ([`Settings::preferred_mod`]).
    pub preferred_mods: BTreeMap<String, String>,
    /// The main window's skin (View > Classic / Classic Modern / Modern, task-267). Stored
    /// as the string `theme`, `"modern"` (the default), `"classic"` or `"classic-modern"`;
    /// another value is skipped.
    pub theme: Theme,
    /// Desk texture around the rack (View > Desk Texture; concept by
    /// Danubio/deenbee, GPL-3.0 — Houndstooth excluded by Elton 15/12/2026).
    pub desk: DeskTexture,
    /// Grain tone (View > Grain Tone; deenbee Classic variant only).
    pub grain: GrainTone,
    /// Free hue 0-360 for GrainTone::Custom.
    pub grain_hue: i32,
    /// Wood border (View > Wood Border; deenbee variants).
    pub wood: WoodBorder,
    /// The 303-1 pattern editor window's left top in points (tasks 274 and 290), `None` until
    /// it is moved. Stored as the array `pattern_editor_303_1_pos`; the plugin neither reads
    /// nor writes it.
    pub pattern_editor_303_1_pos: Option<[i32; 2]>,
    /// The same of the 303-2 pattern editor's window (task-290), `pattern_editor_303_2_pos`.
    pub pattern_editor_303_2_pos: Option<[i32; 2]>,
    /// The same of the 808 pattern editor's window (task-280), `pattern_editor_808_pos`.
    pub pattern_editor_808_pos: Option<[i32; 2]>,
    /// The same of the 909 pattern editor's window (task-281), `pattern_editor_909_pos`.
    pub pattern_editor_909_pos: Option<[i32; 2]>,
    /// The drum editors' randomizer panels (the 808's, the 909's, by [`Machine::index`]),
    /// stored as the tables `randomizer_808` and `randomizer_909`.
    pub drum_randomizer: [crate::drum_randomizer::Settings; 2],
    /// The audio output (Options > Audio Output, task-191).
    pub audio: AudioChoice,
    /// The MIDI input/output and the Standard Mapping / MIDI Clock settings (Options > MIDI,
    /// task-188 and task-184).
    pub midi: MidiSettings,
    /// Where this was read from and is written to (`None`: never persisted, as in tests).
    pub file: Option<PathBuf>,
    /// Whether `file` is the portable `OpenRB-338.toml` next to the program (task-289): a
    /// failed write is then one notice, not an error, and never goes to the per-user file.
    #[doc(hidden)]
    pub portable: bool,
    /// Whether the notice of a failed portable write was given already.
    #[doc(hidden)]
    pub warned: bool,
    /// A message for the status line, taken by `App::show`: the portable folder cannot be
    /// written.
    #[doc(hidden)]
    pub notice: Option<String>,
    /// A message for the error banner, taken by `App::show`: the portable file does not parse.
    #[doc(hidden)]
    pub load_error: Option<String>,
    /// The values as last read from or written to the file: a save changes only what differs
    /// from them (task-229).
    /// Public only so `..Settings::default()` works outside the crate; not for use.
    #[doc(hidden)]
    pub base: Box<Values>,
    /// Folders noted since the last read or write, oldest first: a save pushes them onto the
    /// list found in the file.
    #[doc(hidden)]
    pub noted: Vec<PathBuf>,
    /// What the setters recorded since the last read or write: the key names, and
    /// `pref:<lowercase INFO name>` for a preferred mod.
    #[doc(hidden)]
    pub dirty: BTreeSet<String>,
}

/// The stored values of [`Settings`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[doc(hidden)]
pub struct Values {
    startup_sound: bool,
    songs_dir: Option<PathBuf>,
    mods_dir: Option<PathBuf>,
    recent: Vec<PathBuf>,
    last_song_dir: Option<PathBuf>,
    last_mod_dir: Option<PathBuf>,
    preferred_mods: BTreeMap<String, String>,
    theme: Theme,
    desk: DeskTexture,
    grain: GrainTone,
    grain_hue: i32,
    wood: WoodBorder,
    pattern_editor_303_1_pos: Option<[i32; 2]>,
    pattern_editor_303_2_pos: Option<[i32; 2]>,
    pattern_editor_808_pos: Option<[i32; 2]>,
    pattern_editor_909_pos: Option<[i32; 2]>,
    audio: AudioChoice,
    midi: MidiSettings,
    drum_randomizer: [crate::drum_randomizer::Settings; 2],
}

/// Equal when the public fields are (the save bookkeeping is not compared).
impl PartialEq for Settings {
    fn eq(&self, o: &Self) -> bool {
        self.values() == o.values() && self.file == o.file
    }
}

impl Eq for Settings {}

impl Default for Settings {
    fn default() -> Self {
        Self {
            startup_sound: true,
            songs_dir: None,
            mods_dir: None,
            recent: Vec::new(),
            last_song_dir: None,
            last_mod_dir: None,
            preferred_mods: BTreeMap::new(),
            theme: Theme::Modern,
            desk: DeskTexture::Fine,
            grain: GrainTone::Classic,
            grain_hue: 0,
            wood: WoodBorder::Original,
            pattern_editor_303_1_pos: None,
            pattern_editor_303_2_pos: None,
            pattern_editor_808_pos: None,
            pattern_editor_909_pos: None,
            drum_randomizer: [crate::drum_randomizer::Settings::default(); 2],
            audio: AudioChoice::default(),
            midi: MidiSettings::default(),
            file: None,
            portable: false,
            warned: false,
            notice: None,
            load_error: None,
            base: Box::new(Values {
                startup_sound: true,
                ..Values::default()
            }),
            noted: Vec::new(),
            dirty: BTreeSet::new(),
        }
    }
}

fn home() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
}

/// The user's documents folder: `~/Documents` if it exists, else the home folder, else the
/// current folder.
pub fn documents_dir() -> PathBuf {
    #[cfg(target_arch = "wasm32")]
    return PathBuf::from(crate::web::SONGS_DIR);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let home = home();
        home.as_ref()
            .map(|h| h.join("Documents"))
            .filter(|d| d.is_dir())
            .or(home)
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

/// The user's home folder, when it is known.
pub fn home_dir() -> Option<PathBuf> {
    home()
}

/// The settings file's default place (see the module text).
pub fn default_file() -> Option<PathBuf> {
    // the web's settings are in localStorage under this key (`read_text`)
    #[cfg(target_arch = "wasm32")]
    return Some(PathBuf::from("/OpenRB-338/").join(FILE_NAME));
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = std::env::var_os("ORB_UI_CONFIG").filter(|p| !p.is_empty()) {
            return Some(PathBuf::from(p));
        }
        let base = if cfg!(windows) {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
            Some(PathBuf::from(x))
        } else if cfg!(target_os = "macos") {
            home().map(|h| h.join("Library/Application Support"))
        } else {
            home().map(|h| h.join(".config"))
        };
        base.map(|b| b.join("OpenRB-338").join(FILE_NAME))
    }
}

/// The name the settings file had before task-289, in the same folder.
pub const LEGACY_FILE_NAME: &str = "ui.toml";

/// What the file holds, in the file's order.
#[derive(Serialize)]
struct Stored<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    songs_dir: Option<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mods_dir: Option<&'a Path>,
    startup_sound: bool,
    recent: Vec<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_song_dir: Option<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_mod_dir: Option<&'a Path>,
    theme: &'a str,
    desk_texture: &'a str,
    grain_tone: &'a str,
    grain_hue: i32,
    wood_border: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pattern_editor_303_1_pos: Option<[i32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pattern_editor_303_2_pos: Option<[i32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pattern_editor_808_pos: Option<[i32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pattern_editor_909_pos: Option<[i32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_driver: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_device: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_device_name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_sample_rate: Option<u32>,
    audio_buffer_size: u32,
    // a table, so last
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    preferred_mods: BTreeMap<&'a str, &'a str>,
    /// The MIDI settings (Options > MIDI), a `[midi]` table.
    midi: &'a MidiSettings,
    #[serde(skip_serializing_if = "Option::is_none")]
    randomizer_808: Option<StoredDrumRandomizer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    randomizer_909: Option<StoredDrumRandomizer>,
}

/// A drum randomizer panel's table in the file.
#[derive(Serialize)]
struct StoredDrumRandomizer {
    mode: &'static str,
    rows: Vec<&'static str>,
    groove: bool,
    hits: u8,
    accent: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    high: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flam: Option<u8>,
}

/// The settings keys of the drum randomizer tables, by [`Machine::index`].
const DRUM_RANDOMIZER_KEYS: [&str; 2] = ["randomizer_808", "randomizer_909"];

/// The names of the rows in a drum randomizer's `rows`, by step byte.
fn drum_rows(m: Machine) -> [&'static str; crate::drum_randomizer::LANES] {
    match m {
        Machine::Tr808 => [
            "ac", "bd", "sd", "lt", "mt", "ht", "rs", "cp", "cb", "cy", "oh", "ch",
        ],
        Machine::Tr909 => [
            "ac", "bd", "sd", "lt", "mt", "ht", "rs", "cp", "ch", "oh", "cc", "rc",
        ],
    }
}

impl StoredDrumRandomizer {
    /// The table of machine `m`'s `r`; `None` for the defaults (no table).
    fn of(m: Machine, r: &crate::drum_randomizer::Settings) -> Option<Self> {
        let names = drum_rows(m);
        let values = m == Machine::Tr909;
        (*r != crate::drum_randomizer::Settings::default()).then(|| Self {
            mode: r.mode.name(),
            rows: (0..names.len())
                .filter(|&c| r.row(c))
                .map(|c| names[c])
                .collect(),
            groove: r.groove,
            hits: r.amounts[0],
            accent: r.amounts[1],
            high: values.then_some(r.amounts[2]),
            flam: values.then_some(r.amounts[3]),
        })
    }
}

/// Machine `m`'s randomizer panel's settings from its table: a missing or wrong value keeps
/// the default.
fn drum_randomizer_of(m: Machine, v: Option<&toml::Value>) -> crate::drum_randomizer::Settings {
    let mut r = crate::drum_randomizer::Settings::default();
    let Some(t) = v.and_then(|v| v.as_table()) else {
        return r;
    };
    if let Some(mode) = t
        .get("mode")
        .and_then(|v| v.as_str())
        .and_then(crate::randomizer::Mode::from_name)
    {
        r.mode = mode;
    }
    if let Some(list) = t.get("rows").and_then(|v| v.as_array()) {
        for (c, n) in drum_rows(m).into_iter().enumerate() {
            r.set_row(c, list.iter().any(|v| v.as_str() == Some(n)));
        }
    }
    if let Some(on) = t.get("groove").and_then(|v| v.as_bool()) {
        r.groove = on;
    }
    // the 808 has only the first two
    let keys: &[&str] = match m {
        Machine::Tr808 => &["hits", "accent"],
        Machine::Tr909 => &["hits", "accent", "high", "flam"],
    };
    for (i, key) in keys.iter().enumerate() {
        if let Some(n) = t
            .get(*key)
            .and_then(|v| v.as_integer())
            .filter(|n| (0..=100).contains(n))
        {
            r.amounts[i] = n as u8;
        }
    }
    r
}

/// The path when TOML can hold it (valid UTF-8). A lossy string would name another folder, so
/// any other path is left out of the file.
fn storable(p: &Path) -> Option<&Path> {
    p.to_str().map(|_| p)
}

/// A path value of the table: a non-empty string.
fn path_of(v: &toml::Value) -> Option<PathBuf> {
    v.as_str().filter(|s| !s.is_empty()).map(PathBuf::from)
}

impl Settings {
    /// Reads the settings from the default file (the defaults when there is none).
    pub fn load() -> Self {
        if std::env::var_os("ORB_UI_CONFIG").is_some_and(|p| !p.is_empty()) {
            return default_file()
                .map(|f| Self::load_from(&f))
                .unwrap_or_default();
        }
        Self::load_resolved(crate::portable::candidate().as_deref(), default_file())
    }

    /// The settings of the portable file `OpenRB-338.toml` in `local` when it is there, else of
    /// `user`, the per-user file (the rules are in the module text). Public so the tests can
    /// run on any system.
    pub fn load_resolved(local: Option<&Path>, user: Option<PathBuf>) -> Self {
        let load_user = |user: Option<PathBuf>| match user {
            Some(f) => Self::load_user(&f),
            None => Self::default(),
        };
        let Some(dir) = local else {
            return load_user(user);
        };
        // no marker: the per-user settings, whatever a local OpenRB-338.toml holds
        if !dir.join(crate::portable::MARKER_NAME).is_file() {
            return load_user(user);
        }
        let file = dir.join(FILE_NAME);
        let problem = match std::fs::read_to_string(&file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // the first start: the per-user settings move in, read without writing any
                // per-user file (not even the copy of ui.toml)
                let mut s = match user {
                    Some(f) => Self::read_user(&f),
                    None => Self::default(),
                };
                s.file = Some(file);
                s.portable = true;
                // everything counts as changed, so the whole copy is written
                s.base = Self::default().base;
                if let Err(e) = s.save() {
                    s.notice = Some(e);
                }
                return s;
            }
            Ok(text) => match text.parse::<toml::Table>() {
                Ok(_) => {
                    let mut s = Self::load_from(&file);
                    s.portable = true;
                    return s;
                }
                Err(e) => format!("está danificado: {}", e.message().trim_end()),
            },
            Err(e) => format!("não pode ser lido: {e}"),
        };
        // Portable mode never falls back to the per-user file: defaults, and the file stays as
        // it is until a save.
        Self {
            load_error: Some(format!(
                "O arquivo de configurações {} {problem}",
                file.display()
            )),
            file: Some(file),
            portable: true,
            ..Self::default()
        }
    }

    /// Reads the per-user file `user`; when it is absent and `ui.toml` (its old name) is in the
    /// same folder, its values are written to `user` first (a save: atomic) and `ui.toml`
    /// stays as it was. Without the write (an error) the old file's values are still used.
    fn load_user(user: &Path) -> Self {
        let mut s = Self::read_user(user);
        if s.file.as_deref() != Some(user) {
            // from ui.toml: written to the new file at once (when that fails they are saved
            // later)
            s.file = Some(user.to_path_buf());
            s.base = Self::default().base;
            let _ = s.save();
        }
        s
    }

    /// The values of the per-user file `user`, else of `ui.toml` beside it (then `file` is
    /// that one's path), else the defaults. Writes nothing.
    fn read_user(user: &Path) -> Self {
        let legacy = user
            .parent()
            .map(|d| d.join(LEGACY_FILE_NAME))
            .filter(|l| l.is_file());
        match legacy {
            Some(legacy) if !user.exists() => Self::load_from(&legacy),
            _ => Self::load_from(user),
        }
    }

    /// Reads `file`; a missing or unreadable file gives the defaults. Later writes go to
    /// `file`.
    pub fn load_from(file: &Path) -> Self {
        let mut s = Self::read(file).ok().flatten().unwrap_or_default();
        s.file = Some(file.to_path_buf());
        s.base = Box::new(s.values());
        s
    }

    /// The values of `file`: `None` when it is missing or damaged, an error for any other
    /// read error.
    fn read(file: &Path) -> Result<Option<Self>, std::io::Error> {
        let mut s = Self::default();
        let text = match read_text(file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            // Not UTF-8: damaged.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => return Ok(None),
            Err(e) => return Err(e),
        };
        let Ok(table) = text.parse::<toml::Table>() else {
            return Ok(None);
        };
        if let Some(b) = table.get("startup_sound").and_then(|v| v.as_bool()) {
            s.startup_sound = b;
        }
        s.songs_dir = table.get("songs_dir").and_then(path_of);
        s.mods_dir = table.get("mods_dir").and_then(path_of);
        s.last_song_dir = table.get("last_song_dir").and_then(path_of);
        s.last_mod_dir = table.get("last_mod_dir").and_then(path_of);
        let pos = |key: &str| {
            table
                .get(key)
                .and_then(|v| v.as_array())
                .and_then(|a| match a.as_slice() {
                    [x, y] => Some([x.as_integer()?, y.as_integer()?]),
                    _ => None,
                })
                .and_then(|[x, y]| Some([i32::try_from(x).ok()?, i32::try_from(y).ok()?]))
        };
        s.pattern_editor_303_1_pos = pos("pattern_editor_303_1_pos");
        s.pattern_editor_303_2_pos = pos("pattern_editor_303_2_pos");
        s.pattern_editor_808_pos = pos("pattern_editor_808_pos");
        s.pattern_editor_909_pos = pos("pattern_editor_909_pos");
        s.drum_randomizer =
            Machine::ALL.map(|m| drum_randomizer_of(m, table.get(DRUM_RANDOMIZER_KEYS[m.index()])));
        let text = |key: &str| {
            table
                .get(key)
                .and_then(|v| v.as_str())
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        let number = |key: &str, range: &std::ops::RangeInclusive<i64>| {
            table
                .get(key)
                .and_then(|v| v.as_integer())
                .filter(|n| range.contains(n))
                .and_then(|n| u32::try_from(n).ok())
        };
        s.audio = AudioChoice {
            driver: text("audio_driver"),
            device: text("audio_device"),
            device_name: text("audio_device_name"),
            rate: number("audio_sample_rate", &AUDIO_RATES),
            buffer: number("audio_buffer_size", &AUDIO_BUFFERS).unwrap_or(DEFAULT_BUFFER),
        };
        if let Some(t) = table
            .get("theme")
            .and_then(|v| v.as_str())
            .and_then(Theme::from_name)
        {
            s.theme = t;
        }
        if let Some(d) = table
            .get("desk_texture")
            .and_then(|v| v.as_str())
            .and_then(DeskTexture::from_name)
        {
            s.desk = d;
        }
        if let Some(g) = table
            .get("grain_tone")
            .and_then(|v| v.as_str())
            .and_then(GrainTone::from_name)
        {
            s.grain = g;
        }
        if let Some(h) = table.get("grain_hue").and_then(|v| v.as_integer()) {
            s.grain_hue = h.rem_euclid(360) as i32;
        }
        if let Some(w) = table
            .get("wood_border")
            .and_then(|v| v.as_str())
            .and_then(WoodBorder::from_name)
        {
            s.wood = w;
        }
        if let Some(list) = table.get("recent").and_then(|v| v.as_array()) {
            for p in list.iter().filter_map(path_of) {
                if s.recent.len() < MAX_RECENT && !s.recent.contains(&p) {
                    s.recent.push(p);
                }
            }
        }
        if let Some(t) = table.get("preferred_mods").and_then(|v| v.as_table()) {
            for (name, file) in t {
                if let Some(f) = file.as_str().filter(|f| !f.is_empty()) {
                    s.preferred_mods.insert(name.clone(), f.to_string());
                }
            }
        }
        if let Some(t) = table.get("midi").and_then(|v| v.as_table()) {
            let text = |k: &str| {
                t.get(k)
                    .and_then(|v| v.as_str())
                    .filter(|v| !v.is_empty())
                    .map(str::to_string)
            };
            s.midi.input_port = text("input_port");
            s.midi.output_port = text("output_port");
            s.midi.sync_to_clock = t
                .get("sync_to_clock")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            s.midi.remote_control = t
                .get("remote_control")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            s.midi.send_clock = t
                .get("send_clock")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            s.midi.channel = t
                .get("channel")
                .and_then(|v| v.as_integer())
                .filter(|n| (6..=16).contains(n))
                .map(|n| n as u8)
                .unwrap_or(16);
            s.midi.input_offset_us = t
                .get("input_offset_us")
                .and_then(|v| v.as_integer())
                .filter(|n| (-1_000_000..=1_000_000).contains(n))
                .unwrap_or(0);
            s.midi.output_delay_us = t
                .get("output_delay_us")
                .and_then(|v| v.as_integer())
                .filter(|n| (0..=1_000_000).contains(n))
                .map(|n| n as u64)
                .unwrap_or(0);
            s.midi.live = text("live");
            if let Some(src) = t.get("sources").and_then(|v| v.as_table()) {
                for (name, code) in src {
                    if let Some(code) = code.as_str() {
                        s.midi.sources.insert(name.clone(), code.to_string());
                    }
                }
            }
            if let Some(l2) = t.get("learn2").and_then(|v| v.as_array()) {
                s.midi.learn2 = l2
                    .iter()
                    .filter_map(|v| v.as_str())
                    .map(str::to_string)
                    .collect();
            }
            if let Some(l) = t.get("learn").and_then(|v| v.as_table()) {
                let anchor = |k: &str| {
                    l.get(k)
                        .and_then(|v| v.as_integer())
                        .filter(|n| (0..=127).contains(n))
                        .map(|n| n as u8)
                };
                s.midi.learn.anchor_303_1 = anchor("anchor_303_1");
                s.midi.learn.anchor_303_2 = anchor("anchor_303_2");
                s.midi.learn.anchor_808 = anchor("anchor_808");
                s.midi.learn.anchor_909 = anchor("anchor_909");
                s.midi.learn.anchor_sampler = anchor("anchor_sampler");
                if let Some(cc) = l.get("cc").and_then(|v| v.as_array()) {
                    s.midi.learn.cc = cc
                        .iter()
                        .filter_map(|v| v.as_str())
                        .map(str::to_string)
                        .collect();
                }
            }
        }
        Ok(Some(s))
    }

    fn values(&self) -> Values {
        Values {
            startup_sound: self.startup_sound,
            songs_dir: self.songs_dir.clone(),
            mods_dir: self.mods_dir.clone(),
            recent: self.recent.clone(),
            last_song_dir: self.last_song_dir.clone(),
            last_mod_dir: self.last_mod_dir.clone(),
            preferred_mods: self.preferred_mods.clone(),
            theme: self.theme,
            desk: self.desk,
            grain: self.grain,
            grain_hue: self.grain_hue,
            wood: self.wood,
            pattern_editor_303_1_pos: self.pattern_editor_303_1_pos,
            pattern_editor_303_2_pos: self.pattern_editor_303_2_pos,
            pattern_editor_808_pos: self.pattern_editor_808_pos,
            pattern_editor_909_pos: self.pattern_editor_909_pos,
            audio: self.audio.clone(),
            midi: self.midi.clone(),
            drum_randomizer: self.drum_randomizer,
        }
    }

    /// The file's current values with this instance's changes since it last read or wrote
    /// applied: each key set through its setter or differing from the base overwrites that
    /// key, the noted folders are pushed onto the file's `recent`, a preferred mod that was
    /// set, changed or cleared sets, changes or clears only its entry. A missing or damaged
    /// file gives this instance's whole copy; another read error is returned.
    fn merged(&self, file: &Path) -> Result<Values, std::io::Error> {
        let v = self.values();
        let Some(disk) = Self::read(file)? else {
            return Ok(v);
        };
        let mut m = disk.values();
        let b = &*self.base;
        let set = |k: &str| self.dirty.contains(k);
        if set("startup_sound") || v.startup_sound != b.startup_sound {
            m.startup_sound = v.startup_sound;
        }
        if set("songs_dir") || v.songs_dir != b.songs_dir {
            m.songs_dir = v.songs_dir;
        }
        if set("mods_dir") || v.mods_dir != b.mods_dir {
            m.mods_dir = v.mods_dir;
        }
        if set("last_song_dir") || v.last_song_dir != b.last_song_dir {
            m.last_song_dir = v.last_song_dir;
        }
        if set("last_mod_dir") || v.last_mod_dir != b.last_mod_dir {
            m.last_mod_dir = v.last_mod_dir;
        }
        if set("theme") || v.theme != b.theme {
            m.theme = v.theme;
        }
        if set("desk_texture") || v.desk != b.desk {
            m.desk = v.desk;
        }
        if set("grain_tone") || v.grain != b.grain {
            m.grain = v.grain;
        }
        if set("grain_hue") || v.grain_hue != b.grain_hue {
            m.grain_hue = v.grain_hue;
        }
        if set("wood_border") || v.wood != b.wood {
            m.wood = v.wood;
        }
        if set("pattern_editor_303_1_pos")
            || v.pattern_editor_303_1_pos != b.pattern_editor_303_1_pos
        {
            m.pattern_editor_303_1_pos = v.pattern_editor_303_1_pos;
        }
        if set("pattern_editor_303_2_pos")
            || v.pattern_editor_303_2_pos != b.pattern_editor_303_2_pos
        {
            m.pattern_editor_303_2_pos = v.pattern_editor_303_2_pos;
        }
        if set("pattern_editor_808_pos") || v.pattern_editor_808_pos != b.pattern_editor_808_pos {
            m.pattern_editor_808_pos = v.pattern_editor_808_pos;
        }
        if set("pattern_editor_909_pos") || v.pattern_editor_909_pos != b.pattern_editor_909_pos {
            m.pattern_editor_909_pos = v.pattern_editor_909_pos;
        }
        if set("audio") || v.audio != b.audio {
            m.audio = v.audio;
        }
        if set("midi") || v.midi != b.midi {
            m.midi = v.midi.clone();
        }
        for (k, key) in DRUM_RANDOMIZER_KEYS.into_iter().enumerate() {
            if set(key) || v.drum_randomizer[k] != b.drum_randomizer[k] {
                m.drum_randomizer[k] = v.drum_randomizer[k];
            }
        }
        if self.noted.is_empty() && v.recent != b.recent {
            // The list was assigned as a whole.
            m.recent = v.recent;
        }
        for dir in &self.noted {
            m.recent.retain(|d| d != dir);
            m.recent.insert(0, dir.clone());
            m.recent.truncate(MAX_RECENT);
        }
        for name in b.preferred_mods.keys() {
            if !v.preferred_mods.contains_key(name) {
                m.preferred_mods
                    .retain(|n, _| !n.eq_ignore_ascii_case(name));
            }
        }
        for (name, f) in &v.preferred_mods {
            if b.preferred_mods.get(name) != Some(f) {
                m.preferred_mods
                    .retain(|n, _| !n.eq_ignore_ascii_case(name));
                m.preferred_mods.insert(name.clone(), f.clone());
            }
        }
        for key in &self.dirty {
            let Some(low) = key.strip_prefix("pref:") else {
                continue;
            };
            m.preferred_mods.retain(|n, _| !n.eq_ignore_ascii_case(low));
            if let Some((n, f)) = v
                .preferred_mods
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(low))
            {
                m.preferred_mods.insert(n.clone(), f.clone());
            }
        }
        Ok(m)
    }

    /// Sets `songs_dir`; the next save writes it whatever the file holds.
    pub fn set_songs_dir(&mut self, dir: Option<PathBuf>) {
        self.songs_dir = dir;
        self.dirty.insert("songs_dir".into());
    }

    /// Sets `mods_dir`; the next save writes it whatever the file holds.
    pub fn set_mods_dir(&mut self, dir: Option<PathBuf>) {
        self.mods_dir = dir;
        self.dirty.insert("mods_dir".into());
    }

    /// Sets `last_song_dir`; the next save writes it whatever the file holds.
    pub fn set_last_song_dir(&mut self, dir: Option<PathBuf>) {
        self.last_song_dir = dir;
        self.dirty.insert("last_song_dir".into());
    }

    /// Sets `last_mod_dir`; the next save writes it whatever the file holds.
    pub fn set_last_mod_dir(&mut self, dir: Option<PathBuf>) {
        self.last_mod_dir = dir;
        self.dirty.insert("last_mod_dir".into());
    }

    /// Sets `startup_sound`; the next save writes it whatever the file holds.
    pub fn set_startup_sound(&mut self, on: bool) {
        self.startup_sound = on;
        self.dirty.insert("startup_sound".into());
    }

    /// Sets the main window's skin (`theme`); the next save writes it whatever the file holds.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.dirty.insert("theme".into());
    }

    /// Sets the skin for this run only (the page's `?skin=`, task-326): it is also the base, so
    /// no save writes it (the file keeps its `theme`) until View switches the skin
    /// ([`Settings::set_theme`]).
    pub fn set_desk(&mut self, desk: DeskTexture) {
        self.desk = desk;
        self.dirty.insert("desk_texture".into());
    }

    pub fn set_grain(&mut self, grain: GrainTone) {
        self.grain = grain;
        self.dirty.insert("grain_tone".into());
    }

    pub fn set_grain_hue(&mut self, hue: i32) {
        self.grain_hue = hue.rem_euclid(360);
        self.dirty.insert("grain_hue".into());
    }

    pub fn set_wood(&mut self, wood: WoodBorder) {
        self.wood = wood;
        self.dirty.insert("wood_border".into());
    }

    pub fn set_theme_for_session(&mut self, theme: Theme) {
        self.theme = theme;
        self.base.theme = theme;
    }

    /// Sets the audio output choice (`audio_*`, task-191); the next save writes it whatever the
    /// file holds.
    pub fn set_audio(&mut self, audio: AudioChoice) {
        self.audio = audio;
        self.dirty.insert("audio".into());
    }

    /// Sets the MIDI settings (Options > MIDI); the next save writes them whatever the file holds.
    pub fn set_midi(&mut self, midi: MidiSettings) {
        self.midi = midi;
        self.dirty.insert("midi".into());
    }

    /// Sets the 303-1 pattern editor window's place (`pattern_editor_303_1_pos`, task-290); the
    /// next save writes it whatever the file holds.
    pub fn set_pattern_editor_303_1_pos(&mut self, pos: Option<[i32; 2]>) {
        self.pattern_editor_303_1_pos = pos;
        self.dirty.insert("pattern_editor_303_1_pos".into());
    }

    /// Sets the 303-2 pattern editor window's place (`pattern_editor_303_2_pos`, task-290); the
    /// next save writes it whatever the file holds.
    pub fn set_pattern_editor_303_2_pos(&mut self, pos: Option<[i32; 2]>) {
        self.pattern_editor_303_2_pos = pos;
        self.dirty.insert("pattern_editor_303_2_pos".into());
    }

    /// Sets the 808 pattern editor window's place (`pattern_editor_808_pos`, task-280); the
    /// next save writes it whatever the file holds.
    pub fn set_pattern_editor_808_pos(&mut self, pos: Option<[i32; 2]>) {
        self.pattern_editor_808_pos = pos;
        self.dirty.insert("pattern_editor_808_pos".into());
    }

    /// Sets the 909 pattern editor window's place (`pattern_editor_909_pos`, task-281); the
    /// next save writes it whatever the file holds.
    pub fn set_pattern_editor_909_pos(&mut self, pos: Option<[i32; 2]>) {
        self.pattern_editor_909_pos = pos;
        self.dirty.insert("pattern_editor_909_pos".into());
    }

    /// Sets the randomizer panel of machine `m`'s pattern editor (`randomizer_808` or
    /// `randomizer_909`); the next save writes it whatever the file holds.
    pub fn set_drum_randomizer(&mut self, m: Machine, r: crate::drum_randomizer::Settings) {
        self.drum_randomizer[m.index()] = r;
        self.dirty.insert(DRUM_RANDOMIZER_KEYS[m.index()].into());
    }

    /// The file preferred for the INFO name `name` (ignoring ASCII case), if one is set.
    pub fn preferred_mod(&self, name: &str) -> Option<&str> {
        self.preferred_mods
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, f)| f.as_str())
    }

    /// Prefers `file` for `name` (`None` clears the preference), replacing an entry of the same
    /// name in another ASCII case.
    pub fn set_preferred_mod(&mut self, name: &str, file: Option<&str>) {
        self.preferred_mods
            .retain(|n, _| !n.eq_ignore_ascii_case(name));
        if let Some(f) = file {
            self.preferred_mods.insert(name.to_string(), f.to_string());
        }
        self.dirty
            .insert(format!("pref:{}", name.to_ascii_lowercase()));
    }

    /// Writes this instance's changes to the file (a no-op without one): the file is read
    /// again first and only what changed here since the last read or write is applied to it,
    /// so another instance's changes to other keys survive (task-229). These settings then
    /// take the merged values. The file is written atomically (a temporary file, then a rename).
    /// In portable mode a failure is not an error: it
    /// sets [`Settings::notice`] once and the values stay unsaved.
    pub fn save(&mut self) -> Result<(), String> {
        let Some(file) = self.file.clone() else {
            return Ok(());
        };
        match self.save_to(&file) {
            Ok(()) => Ok(()),
            Err(reason) if self.portable => {
                if !self.warned {
                    self.warned = true;
                    let dir = file.parent().unwrap_or(Path::new("."));
                    self.notice = Some(format!(
                        "As configurações não podem ser salvas em {}: {reason}",
                        dir.display()
                    ));
                }
                Ok(())
            }
            Err(reason) => Err(format!("{}: {reason}", file.display())),
        }
    }

    fn save_to(&mut self, file: &Path) -> Result<(), String> {
        let m = self
            .merged(file)
            .map_err(|e| format!("não consegui ler: {e}"))?;
        let text = toml::to_string(&Stored {
            songs_dir: m.songs_dir.as_deref().and_then(storable),
            mods_dir: m.mods_dir.as_deref().and_then(storable),
            startup_sound: m.startup_sound,
            recent: m.recent.iter().filter_map(|p| storable(p)).collect(),
            last_song_dir: m.last_song_dir.as_deref().and_then(storable),
            last_mod_dir: m.last_mod_dir.as_deref().and_then(storable),
            theme: m.theme.name(),
            desk_texture: m.desk.name(),
            grain_tone: m.grain.name(),
            grain_hue: m.grain_hue,
            wood_border: m.wood.name(),
            pattern_editor_303_1_pos: m.pattern_editor_303_1_pos,
            pattern_editor_303_2_pos: m.pattern_editor_303_2_pos,
            pattern_editor_808_pos: m.pattern_editor_808_pos,
            pattern_editor_909_pos: m.pattern_editor_909_pos,
            audio_driver: m.audio.driver.as_deref(),
            audio_device: m.audio.device.as_deref(),
            audio_device_name: m.audio.device_name.as_deref(),
            audio_sample_rate: m.audio.rate,
            audio_buffer_size: m.audio.buffer,
            preferred_mods: m
                .preferred_mods
                .iter()
                .map(|(n, f)| (n.as_str(), f.as_str()))
                .collect(),
            midi: &m.midi,
            randomizer_808: StoredDrumRandomizer::of(Machine::Tr808, &m.drum_randomizer[0]),
            randomizer_909: StoredDrumRandomizer::of(Machine::Tr909, &m.drum_randomizer[1]),
        })
        .map_err(|e| format!("não consegui codificar: {e}"))?;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("não consegui criar {}: {e}", dir.display()))?;
        }
        write_atomic(file, text.as_bytes()).map_err(|e| format!("não consegui escrever: {e}"))?;
        self.startup_sound = m.startup_sound;
        self.songs_dir = m.songs_dir.clone();
        self.mods_dir = m.mods_dir.clone();
        self.recent = m.recent.clone();
        self.last_song_dir = m.last_song_dir.clone();
        self.last_mod_dir = m.last_mod_dir.clone();
        self.preferred_mods = m.preferred_mods.clone();
        self.theme = m.theme;
        self.desk = m.desk;
        self.grain = m.grain;
        self.grain_hue = m.grain_hue;
        self.wood = m.wood;
        self.pattern_editor_303_1_pos = m.pattern_editor_303_1_pos;
        self.pattern_editor_303_2_pos = m.pattern_editor_303_2_pos;
        self.pattern_editor_808_pos = m.pattern_editor_808_pos;
        self.pattern_editor_909_pos = m.pattern_editor_909_pos;
        self.audio = m.audio.clone();
        self.midi = m.midi.clone();
        self.drum_randomizer = m.drum_randomizer;
        *self.base = m;
        self.noted.clear();
        self.dirty.clear();
        Ok(())
    }

    /// Puts `dir` first in the recent folders.
    pub fn note_recent(&mut self, dir: &Path) {
        self.recent.retain(|d| d != dir);
        self.recent.insert(0, dir.to_path_buf());
        self.recent.truncate(MAX_RECENT);
        self.noted.retain(|d| d != dir);
        self.noted.push(dir.to_path_buf());
    }
}

/// The text of the settings file `file`.
#[cfg(not(target_arch = "wasm32"))]
fn read_text(file: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(file)
}

/// On the web the settings file is the value of the `localStorage` key that is its path
/// ([`default_file`]; task-170): the same TOML text.
#[cfg(target_arch = "wasm32")]
fn read_text(file: &Path) -> std::io::Result<String> {
    crate::web::storage_get(&file.to_string_lossy())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "not in localStorage"))
}

/// [`read_text`]'s counterpart on the web: one `localStorage.setItem` (atomic by itself).
#[cfg(target_arch = "wasm32")]
fn write_atomic(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    crate::web::storage_set(&file.to_string_lossy(), &String::from_utf8_lossy(bytes))
        .map_err(std::io::Error::other)
}

/// Writes `bytes` to `file` through a temporary file in the same folder and a rename, so a
/// crash or a full disk never leaves a short or empty file. The temporary name is unique per
/// process and call, so two instances saving at once never share one.
#[cfg(not(target_arch = "wasm32"))]
fn write_atomic(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut tmp = file.as_os_str().to_owned();
    tmp.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let tmp = PathBuf::from(tmp);
    // synced before the rename, so a power loss cannot leave a renamed but empty file
    let write = || -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        std::io::Write::write_all(&mut f, bytes)?;
        f.sync_all()
    };
    write()
        .and_then(|()| std::fs::rename(&tmp, file))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::midi::{LearnedTarget, LiveDevice};

    #[test]
    fn learn_settings_round_trip() {
        // the persisted form survives a manual read; malformed entries are skipped
        let dir = std::env::temp_dir().join(format!("orb-midi-learn-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.toml");
        let text = "[midi]\nchannel = 16\ninput_offset_us = -5000\noutput_delay_us = 2000\n[midi.learn]\nanchor_808 = 36\nanchor_909 = 48\ncc = [\"23:tb303_1:2:knob\", \"7:tr808:0:button\", \"bogus\", \"99:unknown:1:knob\"]\n";
        std::fs::write(&file, text).unwrap();
        let s = Settings::read(&file).unwrap().unwrap();
        assert_eq!(s.midi.input_offset_us, -5000);
        assert_eq!(s.midi.output_delay_us, 2000);
        let map = s.midi.learn.to_map();
        assert_eq!(map.anchor(LiveDevice::Tr808), Some(36));
        assert_eq!(map.anchor(LiveDevice::Tr909), Some(48));
        assert_eq!(
            map.cc_target(23),
            Some(LearnedTarget::Knob {
                device: Device::Tb303_1,
                ctrl: 2,
            })
        );
        assert_eq!(
            map.cc_target(7),
            Some(LearnedTarget::Button {
                device: Device::Tr808,
                ctrl: 0,
            })
        );
        assert_eq!(map.cc.len(), 2);
        // and back to settings: the same entries, the malformed ones dropped
        assert_eq!(
            LearnedSettings::from_map(&map),
            LearnedSettings {
                anchor_808: Some(36),
                anchor_909: Some(48),
                cc: vec![
                    "23:tb303_1:2:knob".to_string(),
                    "7:tr808:0:button".to_string(),
                ],
                ..LearnedSettings::default()
            }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn desk_textures_without_houndstooth() {
        for d in DeskTexture::ALL {
            assert_eq!(DeskTexture::from_name(d.name()), Some(d));
        }
        assert_eq!(DeskTexture::from_name("houndstooth"), None);
    }
    #[test]
    fn deenbee_finish_axes_round_trip() {
        assert_eq!(GrainTone::ALL.len(), 8);
        for g in GrainTone::ALL {
            assert_eq!(GrainTone::from_name(g.name()), Some(g));
        }
        assert_eq!(WoodBorder::ALL.len(), 5);
        for w in WoodBorder::ALL {
            assert_eq!(WoodBorder::from_name(w.name()), Some(w));
        }
        assert_eq!(Theme::from_name("classic"), Some(Theme::DeenbeeClassic));
        assert_eq!(
            Theme::from_name("deenbee-modern"),
            Some(Theme::DeenbeeModern)
        );
        assert!(Theme::DeenbeeModern.is_classic());
    }
}
