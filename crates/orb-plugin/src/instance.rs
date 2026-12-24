//! The plugin's main-thread side (task-197): the parameters, the document the state saves, and
//! the calls the editor uses (`docs/plugin.md` sections 3, 5 and 6).
//!
//! [`OrbParams`] is the plugin's `Params` object: the [`HostParam`]s of [`crate::params::SPECS`]
//! and, behind a mutex that only main-thread calls take (never `process`), the UI half of the
//! player ([`orb_player::Player`]) and the [`Doc`]: the song as loaded, the patterns as edited,
//! the Vintage sound model, the mod and the editor size. The controls are the parameters
//! themselves, which the host saves.
//!
//! A song for the engine is built here ([`build`]): the song, in pattern mode and stopped, the
//! document's patterns and sound model, then every parameter whose value the engine does not
//! already hold, through the panel's messages; it reaches the process side as
//! `Command::Load`.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering,
};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use nice_plug::plugin::ParamValue;
use nice_plug::prelude::*;
use orb_engine::frame::edit::{PATTERNS, PatternShape};
use orb_engine::frame::{Engine, LiveModTarget, OutputRouting};
use orb_engine::samples::SampleSet;
use orb_engine::song::{Device, Song};
use orb_engine::tables::Tables;
use orb_player::live_out::{LiveNote, LiveTrack, LiveTracks};
use orb_player::{Audio, Command, Player};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::BLOCK;
use crate::params::{self, COUNT, SPECS, Spec};
use crate::routing;

/// The devices of the four pattern sections.
pub const ROWS: [Device; 4] = [
    Device::Tb303_1,
    Device::Tb303_2,
    Device::Tr808,
    Device::Tr909,
];

/// The persisted field the document is saved under.
pub const STATE_KEY: &str = "orb";
/// The version of the saved document's format.
pub const STATE_VERSION: u32 = 1;

/// The engine's tables, shared by every instance (they are constant).
pub fn tables() -> Arc<Tables> {
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    T.get_or_init(|| Arc::new(Tables::new())).clone()
}

/// The drum samples of an instance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Kit {
    /// The built-in kit (`assets/Standard.rbm`), never embedded in the state.
    #[default]
    Standard,
    /// A recrypted mod, embedded in the state: its INFO name, the SHA-256 of its bytes (hex)
    /// and the bytes.
    Mod {
        name: String,
        sha256: String,
        bytes: Arc<Vec<u8>>,
    },
    /// A sample pack (Elton, 18/12): the kit's raw AIFF slots from
    /// GitHub, embedded in the state like a mod's bytes — the
    /// project reopens offline, no `.rbm` and no network.
    Pack {
        name: String,
        slots: Vec<(String, Arc<Vec<u8>>)>,
    },
}

impl Kit {
    pub fn name(&self) -> Option<&str> {
        match self {
            Kit::Standard => None,
            Kit::Mod { name, .. } | Kit::Pack { name, .. } => Some(name),
        }
    }
}

/// What host notes on the section channels do and when the patterns play, outside the
/// preview (task-217, task-218, `docs/plugin.md` section 4): a setting of the plugin's state
/// and a host parameter (`mode`, 0 Song, 1 Latch, 2 Gate, 3 Note), so automation can change
/// it. A state saved before the parameter existed loads with the parameter at its Song
/// default and the saved mode governing until automation (or the panel's selector) moves
/// the parameter: the process side applies the parameter only when its value changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Song Mode: the whole song plays while the host plays, following its arrangement
    /// (pattern changes), automations (TRAK and SMPL v3) and patterns. The default: a plugin
    /// just inserted plays the loaded song, as the standalone does in song mode.
    #[default]
    Song,
    /// Latch Pattern Mode (task-217's pattern mode): the patterns play while the host plays,
    /// the step following the host position; with the host stopped there is no sound, and
    /// notes 0..31 on channels 1..4 select patterns until the next note.
    Latch,
    /// Gate Pattern Mode (task-218): a section plays only while a note 0..31 on its channel is
    /// held, the held note's pattern, from the note-on to the note-off; with the host playing
    /// the step follows the host position, with the host stopped it starts at step 1.
    Gate,
    /// The song is stopped; notes on channels 1..4 play the devices (task-200).
    Note,
}

impl Mode {
    /// Song, Latch or Gate Pattern Mode: the patterns play while the host plays.
    pub fn patterns(self) -> bool {
        self != Mode::Note
    }

    fn to_u8(self) -> u8 {
        match self {
            Mode::Song => 3,
            Mode::Latch => 0,
            Mode::Gate => 1,
            Mode::Note => 2,
        }
    }

    fn from_u8(v: u8) -> Mode {
        match v {
            0 => Mode::Latch,
            1 => Mode::Gate,
            3 => Mode::Song,
            _ => Mode::Note,
        }
    }

    /// The `mode` host parameter's value (0 Song, 1 Latch, 2 Gate,
    /// 3 Note, `params::display`'s order).
    pub fn param_value(self) -> i32 {
        match self {
            Mode::Song => 0,
            Mode::Latch => 1,
            Mode::Gate => 2,
            Mode::Note => 3,
        }
    }

    /// The mode of a `mode` parameter value.
    pub fn from_param(v: i32) -> Mode {
        match v {
            1 => Mode::Latch,
            2 => Mode::Gate,
            3 => Mode::Note,
            _ => Mode::Song,
        }
    }
}

/// What the mod wheel or aftertouch offsets on a 303 (a state setting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveTarget {
    #[default]
    Cutoff,
    Resonance,
    EnvMod,
    Decay,
    Accent,
}

impl LiveTarget {
    /// The engine's target.
    pub fn engine(self) -> LiveModTarget {
        match self {
            Self::Cutoff => LiveModTarget::Cutoff,
            Self::Resonance => LiveModTarget::Resonance,
            Self::EnvMod => LiveModTarget::EnvMod,
            Self::Decay => LiveModTarget::Decay,
            Self::Accent => LiveModTarget::Accent,
        }
    }

    fn to_u8(self) -> u8 {
        self.engine().to_u8()
    }

    fn from_u8(v: u8) -> Self {
        match LiveModTarget::from_u8(v) {
            Some(LiveModTarget::Resonance) => Self::Resonance,
            Some(LiveModTarget::EnvMod) => Self::EnvMod,
            Some(LiveModTarget::Decay) => Self::Decay,
            Some(LiveModTarget::Accent) => Self::Accent,
            _ => Self::Cutoff,
        }
    }
}

fn default_bend_range() -> u8 {
    2
}

/// The live-playing settings (Options > MIDI ao vivo), kept in the state.
/// Every default is the behavior a session saved before they existed had,
/// except where a fresh instance chooses otherwise in its document (a
/// single's omni): continuous velocity off (the binary accent), omni off
/// in the rack, transpose held not latched, bend ±2 (the General MIDI
/// default; ±12 is one menu click), mod wheel and aftertouch on cutoff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveSettings {
    #[serde(default)]
    pub continuous_velocity: bool,
    #[serde(default)]
    pub omni_focus: bool,
    #[serde(default)]
    pub transpose_latch: bool,
    #[serde(default = "default_bend_range")]
    pub bend_range: u8,
    #[serde(default)]
    pub mod_target: LiveTarget,
    #[serde(default)]
    pub aftertouch_target: LiveTarget,
}

impl Default for LiveSettings {
    fn default() -> Self {
        LiveSettings {
            continuous_velocity: false,
            omni_focus: false,
            transpose_latch: false,
            bend_range: default_bend_range(),
            mod_target: LiveTarget::Cutoff,
            aftertouch_target: LiveTarget::Cutoff,
        }
    }
}

impl LiveSettings {
    /// The bend range is ±2 or ±12; anything else a state held is ±2.
    pub fn sanitized(mut self) -> Self {
        if self.bend_range != 12 {
            self.bend_range = 2;
        }
        self
    }
}

/// What the state saves besides the parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    /// The song file as loaded (`None`: a new song).
    pub song: Option<Vec<u8>>,
    /// The four pattern arrays as edited (303-1, 303-2, 808, 909; 32 patterns each), as the
    /// engine holds them; empty before the first build (the song's own).
    pub patterns: [Vec<u8>; 4],
    /// The Vintage sound model (song msg 35 id 21; `None` before the first build: the song's).
    pub vintage: Option<bool>,
    /// The 303 engine: DW-303 circuit (main, default) or ReBirth.
    pub dw303: bool,
    /// Circuit 303 SUB option (off by default; plugin state only).
    pub dw_sub303: bool,
    pub kit: Kit,
    /// The 909's kit when it differs from the 808's (`kit`, Elton
    /// 14/12): `None` is the legacy single kit on both machines,
    /// `Some(Standard)` a divergent built-in 909.
    pub kit909: Option<Kit>,
    /// The editor's size, kept for the editor (task-201).
    pub editor_size: Option<(u32, u32)>,
    /// Whether the Standard Mapping (Remote MIDI) is on. A fresh instance
    /// has it on, so a controller's knobs work without hunting for a
    /// switch; a state saved with it off (or before the editor could turn
    /// it on) loads exactly as saved.
    pub remote_enabled: bool,
    /// The Standard Mapping's channel, 0..=15 (MIDI channel 1..16; never 0..=3, the sections'
    /// channels 1..4: [`check_remote_channel`]); [`DEFAULT_REMOTE_CHANNEL`].
    pub remote_channel: u8,
    /// Latch Pattern, Gate Pattern or Note Mode.
    pub mode: Mode,
    /// The preview set (task-217): the controls as the panel set them during the preview, by
    /// parameter id; `None` until the first preview, which starts from the parameters' values.
    /// An id it lacks takes the parameter's value.
    pub preview: Option<BTreeMap<String, i32>>,
    /// The sampler's samples as the panel holds them (a LOAD in the editor replaces a lane):
    /// the song file's SMPL chunk is the file's own samples, so a sample loaded after the
    /// song opened lives only here — the state saves it and `send_studio` sends it, so the
    /// sample survives a state save and restore and an editor reopen.
    pub samples: [Option<orb_ui::model::SampleRef>; 11],
    /// The sampler's alternate samples (BD2/SD2/RS2/CP2), as the panel
    /// holds them: saved and sent like `samples`, so the ALT steps
    /// keep their sound across a state restore and an editor reopen.
    pub alt_samples: [Option<orb_ui::model::SampleRef>; 4],
    /// Options > Output Routing (task-300): what goes to Mix-L/R and to the drum machines'
    /// buses; everything by default.
    pub routing: OutputRouting,
    /// Options > MIDI ao vivo: the live-playing settings.
    pub live: LiveSettings,
    /// The MIDI Learn map (`crate::learn`): exact (channel, CC) to a
    /// parameter id; empty until the first learn.
    pub learn: Vec<crate::learn::Binding>,
    /// Options > Controladora: the manually chosen controller map
    /// (the VST3 host gives no device identity, so there is no
    /// automatic recognition in the plugin). The map JSON is
    /// embedded, so the project reopens offline and on another
    /// machine exactly as saved.
    pub controller: Option<ControllerChoice>,
    /// The single-machine plugin's picked instance (303-1/303-2, or a module):
    /// saved so a restore re-filters the song to the same machine instead of
    /// falling back to the first. `None`: the rack, or no pick yet (an old
    /// state has no such key and loads exactly as before).
    pub single_instance: Option<crate::single::Single>,
}

/// A chosen controller map, kept in the state (id + hash + the
/// embedded JSON).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControllerChoice {
    pub id: String,
    pub name: String,
    pub sha256: String,
    pub json: String,
}

impl Default for Doc {
    fn default() -> Doc {
        Doc {
            song: None,
            patterns: Default::default(),
            vintage: None,
            dw303: true,
            dw_sub303: false,
            kit: Kit::default(),
            kit909: None,
            editor_size: None,
            remote_enabled: true,
            remote_channel: DEFAULT_REMOTE_CHANNEL,
            mode: Mode::default(),
            preview: None,
            samples: Default::default(),
            alt_samples: Default::default(),
            routing: OutputRouting::default(),
            live: LiveSettings::default(),
            learn: Vec::new(),
            controller: None,
            single_instance: None,
        }
    }
}

/// The preview set `set` as values in [`SPECS`] order: a parameter it lacks takes its value in
/// `values`, a value out of range is clamped.
pub fn preview_values(set: &BTreeMap<String, i32>, values: &[i32; COUNT]) -> [i32; COUNT] {
    let mut out = *values;
    for (o, s) in out.iter_mut().zip(&SPECS) {
        if let Some(&v) = set.get(&params::id(s.target)) {
            *o = v.clamp(s.min as i32, s.max as i32);
        }
    }
    out
}

/// `values` as a preview set, by parameter id.
pub fn preview_set(values: &[i32; COUNT]) -> BTreeMap<String, i32> {
    SPECS
        .iter()
        .zip(values)
        .map(|(s, &v)| (params::id(s.target), v))
        .collect()
}

/// The Standard Mapping's default channel (0-based): MIDI channel 16.
pub const DEFAULT_REMOTE_CHANNEL: u8 = 15;

fn default_true() -> bool {
    true
}

fn default_remote_channel() -> u8 {
    DEFAULT_REMOTE_CHANNEL
}

/// The MIDI channels (0-based) of the four pattern sections, 303-1, 303-2, 808 and 909: MIDI
/// channels 1..4.
pub const SECTION_CHANNELS: std::ops::RangeInclusive<u8> = 0..=3;

/// Refuses a remote channel (0-based) that is a section's channel or not a MIDI channel.
pub fn check_remote_channel(c: u8) -> Result<(), String> {
    if SECTION_CHANNELS.contains(&c) {
        return Err(format!(
            "MIDI channel {} is a pattern section's channel (1..4); the remote channel must be \
             another",
            c + 1
        ));
    }
    if c > 15 {
        return Err(format!("MIDI channel {} does not exist", c as u32 + 1));
    }
    Ok(())
}

/// The settings the main thread shares with the process side (atomics, plus the
/// compiled controller map behind a try-lock).
pub struct Shared {
    remote_enabled: AtomicBool,
    remote_channel: AtomicU8,
    /// The [`Mode`] ([`Mode::to_u8`]).
    mode: AtomicU8,
    /// The preview runs (the panel's Play).
    preview: AtomicBool,
    /// The preview set's values in [`SPECS`] order, written before `preview` is set.
    preview_values: [AtomicI32; COUNT],
    /// The output routing ([`OutputRouting::to_bits`]).
    routing: AtomicU32,
    /// The section channel channel 1 plays as in a single-machine plugin (`u8::MAX`: the
    /// rack, every section on its own channel). Read live by the process side, so a pick
    /// after activation takes effect at once.
    single_channel: AtomicU8,
    /// The RACK module id channel 1 plays as in a module single-machine plugin
    /// (`u32::MAX`: not a module single). Read live by the process side, like
    /// `single_channel`: a module single has no section channel.
    single_module: AtomicU32,
    /// The live MIDI output ("Enviar notas p/ faixa") is on. Read live by the process
    /// side, so the button takes effect at once.
    midi_out: AtomicBool,
    /// The host transport played in the last process call: the editor's live-output
    /// status tells "waiting for the host Play" from "sending" with it.
    host_playing: AtomicBool,
    /// The live MIDI output's sends the host refused since it was last turned on:
    /// the editor shows the count instead of dropping them in silence.
    midi_out_dropped: AtomicU64,
    /// Panics the process guard contained (`crate::OrbPlugin::process_host`): the
    /// instance is silenced until the host reactivates it, and the editor's status
    /// line shows the count instead of the silence being unexplained.
    process_faults: AtomicU64,
    /// The instance is silenced by a contained panic until reactivation
    /// (the editor's status line; cleared by a successful activation).
    process_faulted: AtomicBool,
    /// The live-playing switches, packed: bit 0 continuous velocity, bit 1
    /// omni/focus, bit 2 transpose latch ([`LiveSettings`]).
    live_bits: AtomicU32,
    /// The pitch bend range in semitones (2 or 12).
    bend_range: AtomicU8,
    /// The mod wheel's and aftertouch's targets ([`LiveTarget::to_u8`]).
    mod_target: AtomicU8,
    aftertouch_target: AtomicU8,
    /// The section row with the panel's focus (0..=4; 4 is the sampler),
    /// for the omni keyboard. The editor writes it every frame; it keeps
    /// its last value while the editor is closed.
    focus_section: AtomicU8,
    /// The keyboard hint for the status line, packed `sequence << 8 | code`
    /// (0: none; the process side sets it when a note lands where it does
    /// not play the instrument, the editor shows it for a few seconds).
    keyboard_hint: AtomicU64,
    /// The MIDI Learn map and arming (`crate::learn`).
    pub learn: crate::learn::Learn,
    /// The compiled controller map (Options > Controladora): a
    /// triple buffer (task-409). The editor compiles and writes
    /// the input (main thread only, behind the mutex); the
    /// process side owns the output and never locks — a map
    /// change can no longer make a note fall through to the
    /// wrong routing while the editor held the lock.
    controller_in: Mutex<triple_buffer::Input<Option<orb_controllers::compiled::CompiledMap>>>,
    controller_out:
        Mutex<Option<triple_buffer::Output<Option<orb_controllers::compiled::CompiledMap>>>>,
    /// Raw host MIDI capture for the editor's guided
    /// test/generator (armed only while that window asks): a
    /// lock-free ring the process side writes without allocating
    /// or locking (task-409).
    pub capture_armed: AtomicBool,
    pub captured: CaptureRing,
}

/// The fixed capture ring: 256 messages, lock-free (one producer,
/// the audio thread; one consumer, the editor). A full ring
/// drops the newest message; the guided test drains it every
/// frame, so that is past any hand.
pub struct CaptureRing {
    buf: [AtomicU32; 256],
    /// Next slot to write (the producer's count).
    head: AtomicUsize,
    /// Next slot to read (the consumer's count).
    tail: AtomicUsize,
}

impl Default for CaptureRing {
    fn default() -> Self {
        Self {
            buf: std::array::from_fn(|_| AtomicU32::new(0)),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }
}

impl CaptureRing {
    /// The audio thread: never blocks, never allocates.
    pub fn push(&self, bytes: [u8; 3]) {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head - tail >= self.buf.len() {
            return;
        }
        let packed = u32::from(bytes[0]) | u32::from(bytes[1]) << 8 | u32::from(bytes[2]) << 16;
        self.buf[head % self.buf.len()].store(packed, Ordering::Relaxed);
        self.head.store(head + 1, Ordering::Release);
    }

    pub fn clear(&self) {
        let head = self.head.load(Ordering::Acquire);
        self.tail.store(head, Ordering::Release);
    }

    pub fn drain(&self) -> Vec<[u8; 3]> {
        let head = self.head.load(Ordering::Acquire);
        let mut tail = self.tail.load(Ordering::Relaxed);
        let mut out = Vec::with_capacity(head - tail);
        while tail < head {
            let packed = self.buf[tail % self.buf.len()].load(Ordering::Relaxed);
            out.push([packed as u8, (packed >> 8) as u8, (packed >> 16) as u8]);
            tail += 1;
        }
        self.tail.store(tail, Ordering::Release);
        out
    }
}

impl Default for Shared {
    fn default() -> Shared {
        let (controller_in, controller_out) = triple_buffer::triple_buffer(&None);
        Shared {
            remote_enabled: AtomicBool::new(true),
            remote_channel: AtomicU8::new(DEFAULT_REMOTE_CHANNEL),
            mode: AtomicU8::new(Mode::default().to_u8()),
            preview: AtomicBool::new(false),
            preview_values: std::array::from_fn(|i| AtomicI32::new(SPECS[i].default as i32)),
            routing: AtomicU32::new(OutputRouting::default().to_bits()),
            single_channel: AtomicU8::new(u8::MAX),
            single_module: AtomicU32::new(u32::MAX),
            midi_out: AtomicBool::new(false),
            host_playing: AtomicBool::new(false),
            midi_out_dropped: AtomicU64::new(0),
            process_faults: AtomicU64::new(0),
            process_faulted: AtomicBool::new(false),
            live_bits: AtomicU32::new(0),
            bend_range: AtomicU8::new(2),
            mod_target: AtomicU8::new(0),
            aftertouch_target: AtomicU8::new(0),
            focus_section: AtomicU8::new(0),
            keyboard_hint: AtomicU64::new(0),
            learn: crate::learn::Learn::default(),
            controller_in: Mutex::new(controller_in),
            controller_out: Mutex::new(Some(controller_out)),
            capture_armed: AtomicBool::new(false),
            captured: CaptureRing::default(),
        }
    }
}

impl Shared {
    /// The editor/main thread writes the compiled controller map
    /// (or clears it): the process side picks it up at its next
    /// block, lock-free (task-409).
    pub fn set_controller_map(&self, compiled: Option<orb_controllers::compiled::CompiledMap>) {
        if let Ok(mut input) = self.controller_in.lock() {
            input.write(compiled);
        }
    }

    /// The process side takes the controller map's output at
    /// activation (`crate::core::Core::new`). A second activation
    /// on the same shared state gets a fresh buffer seeded with
    /// the last written map, so the choice survives it.
    pub fn take_controller_out(
        &self,
    ) -> triple_buffer::Output<Option<orb_controllers::compiled::CompiledMap>> {
        let mut out = self
            .controller_out
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(out) = out.take() {
            return out;
        }
        let seed = self
            .controller_in
            .lock()
            .map(|input| input.input_buffer().clone())
            .unwrap_or_default();
        let (input, output) = triple_buffer::triple_buffer(&seed);
        if let Ok(mut slot) = self.controller_in.lock() {
            *slot = input;
        }
        output
    }

    /// The mode.
    pub fn mode(&self) -> Mode {
        Mode::from_u8(self.mode.load(Ordering::Relaxed))
    }

    /// Sets the mode (the panel's selector, or the `mode` parameter
    /// changing under automation: the process side writes it here and
    /// takes it at the next block).
    pub fn set_mode(&self, m: Mode) {
        self.mode.store(m.to_u8(), Ordering::Relaxed);
    }

    /// The section channel channel 1 plays as in a single-machine plugin (`None`: the rack).
    pub fn single_channel(&self) -> Option<u8> {
        match self.single_channel.load(Ordering::Relaxed) {
            u8::MAX => None,
            c => Some(c),
        }
    }

    /// Sets the section channel channel 1 plays as (`None`: the rack).
    pub fn set_single_channel(&self, channel: Option<u8>) {
        self.single_channel
            .store(channel.unwrap_or(u8::MAX), Ordering::Relaxed);
    }

    /// The RACK module id channel 1 plays as in a module single-machine plugin
    /// (`None`: not a module single).
    pub fn single_module(&self) -> Option<u32> {
        match self.single_module.load(Ordering::Relaxed) {
            u32::MAX => None,
            id => Some(id),
        }
    }

    /// Sets the RACK module id channel 1 plays as (`None`: not a module single).
    pub fn set_single_module(&self, module: Option<u32>) {
        self.single_module
            .store(module.unwrap_or(u32::MAX), Ordering::Relaxed);
    }

    /// Whether the preview runs.
    pub fn previewing(&self) -> bool {
        self.preview.load(Ordering::Acquire)
    }

    fn set_previewing(&self, on: bool) {
        self.preview.store(on, Ordering::Release);
    }

    /// The preview set's value of parameter `i` ([`SPECS`] order).
    pub fn preview_value(&self, i: usize) -> i32 {
        self.preview_values[i].load(Ordering::Relaxed)
    }

    fn set_preview_values(&self, v: &[i32; COUNT]) {
        for (a, &x) in self.preview_values.iter().zip(v) {
            a.store(x, Ordering::Relaxed);
        }
    }

    /// The output routing as bits ([`OutputRouting::to_bits`]).
    pub fn routing_bits(&self) -> u32 {
        self.routing.load(Ordering::Relaxed)
    }

    fn set_routing(&self, r: &OutputRouting) {
        self.routing.store(r.to_bits(), Ordering::Relaxed);
    }

    /// Whether the Standard Mapping is on.
    pub fn remote_enabled(&self) -> bool {
        self.remote_enabled.load(Ordering::Relaxed)
    }

    /// Whether the live MIDI output is on (default off).
    pub fn midi_out(&self) -> bool {
        self.midi_out.load(Ordering::Relaxed)
    }

    fn set_midi_out(&self, on: bool) {
        if on {
            self.midi_out_dropped.store(0, Ordering::Relaxed);
        }
        self.midi_out.store(on, Ordering::Relaxed);
    }

    /// Whether the host transport played in the last process call.
    pub fn host_playing(&self) -> bool {
        self.host_playing.load(Ordering::Relaxed)
    }

    /// Records the host transport of a process call (the process side, every call).
    pub fn set_host_playing(&self, playing: bool) {
        self.host_playing.store(playing, Ordering::Relaxed);
    }

    /// The live MIDI output's sends the host refused since it was last turned on.
    pub fn midi_out_dropped(&self) -> u64 {
        self.midi_out_dropped.load(Ordering::Relaxed)
    }

    /// Counts one live MIDI output send the host refused (the process side).
    pub fn note_midi_out_dropped(&self) {
        self.midi_out_dropped.fetch_add(1, Ordering::Relaxed);
    }

    /// Panics the process guard contained so far (the editor's status line).
    pub fn process_faults(&self) -> u64 {
        self.process_faults.load(Ordering::Relaxed)
    }

    /// Counts one panic the process guard contained (the process side, on the
    /// fault path only: one atomic add, no allocation, no lock).
    pub fn note_process_fault(&self) {
        self.process_faults.fetch_add(1, Ordering::Relaxed);
    }

    /// Whether the instance is silenced by a contained panic.
    pub fn process_faulted(&self) -> bool {
        self.process_faulted.load(Ordering::Relaxed)
    }

    /// Marks the instance silenced by a contained panic, or clears the mark
    /// on a successful reactivation.
    pub fn set_process_faulted(&self, faulted: bool) {
        self.process_faulted.store(faulted, Ordering::Relaxed);
    }

    fn set_remote_enabled(&self, on: bool) {
        self.remote_enabled.store(on, Ordering::Relaxed);
    }

    /// The Standard Mapping's channel, 0..=15.
    pub fn remote_channel(&self) -> u8 {
        self.remote_channel.load(Ordering::Relaxed)
    }

    fn set_remote_channel(&self, c: u8) {
        self.remote_channel.store(c, Ordering::Relaxed);
    }

    fn set_live(&self, live: &LiveSettings) {
        let live = live.sanitized();
        let bits = u32::from(live.continuous_velocity)
            | u32::from(live.omni_focus) << 1
            | u32::from(live.transpose_latch) << 2;
        self.live_bits.store(bits, Ordering::Relaxed);
        self.bend_range.store(live.bend_range, Ordering::Relaxed);
        self.mod_target
            .store(live.mod_target.to_u8(), Ordering::Relaxed);
        self.aftertouch_target
            .store(live.aftertouch_target.to_u8(), Ordering::Relaxed);
    }

    /// Whether velocity is continuous instead of the binary accent.
    pub fn continuous_velocity(&self) -> bool {
        self.live_bits.load(Ordering::Relaxed) & 1 != 0
    }

    /// Whether the keyboard on any channel reaches the focused section.
    pub fn omni_focus(&self) -> bool {
        self.live_bits.load(Ordering::Relaxed) & 2 != 0
    }

    /// Whether a transpose note latches instead of needing to be held.
    pub fn transpose_latch(&self) -> bool {
        self.live_bits.load(Ordering::Relaxed) & 4 != 0
    }

    /// The pitch bend range in semitones (2 or 12).
    pub fn bend_range(&self) -> u8 {
        self.bend_range.load(Ordering::Relaxed)
    }

    /// The mod wheel's target.
    pub fn mod_target(&self) -> LiveModTarget {
        LiveTarget::from_u8(self.mod_target.load(Ordering::Relaxed)).engine()
    }

    /// Aftertouch's target.
    pub fn aftertouch_target(&self) -> LiveModTarget {
        LiveTarget::from_u8(self.aftertouch_target.load(Ordering::Relaxed)).engine()
    }

    /// The focused section row (0..=4; 4 is the sampler).
    pub fn focus_section(&self) -> u8 {
        self.focus_section.load(Ordering::Relaxed).min(4)
    }

    /// Records the focused section row (the editor, every frame).
    pub fn set_focus_section(&self, row: u8) {
        self.focus_section.store(row.min(4), Ordering::Relaxed);
    }

    /// A note landed where it does not play the instrument (the process
    /// side): hint `code` for the status line. The same code again does
    /// not restart the editor's few seconds.
    pub fn note_keyboard_hint(&self, code: u8) {
        let cur = self.keyboard_hint.load(Ordering::Relaxed);
        if cur as u8 != code {
            let seq = (cur >> 8).wrapping_add(1);
            self.keyboard_hint
                .store(seq << 8 | u64::from(code), Ordering::Relaxed);
        }
    }

    /// The keyboard hint as (sequence, code); code 0 is none.
    pub fn keyboard_hint(&self) -> (u64, u8) {
        let v = self.keyboard_hint.load(Ordering::Relaxed);
        (v >> 8, v as u8)
    }

    /// Clears the keyboard hint (a mode change answers it).
    pub fn clear_keyboard_hint(&self) {
        let cur = self.keyboard_hint.load(Ordering::Relaxed);
        if cur as u8 != 0 {
            let seq = (cur >> 8).wrapping_add(1);
            self.keyboard_hint.store(seq << 8, Ordering::Relaxed);
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SavedMod {
    name: String,
    sha256: String,
    data: String,
    /// Sample-pack slots (Elton, 18/12): present instead of `data`
    /// (empty then) when the machine plays the GitHub pack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pack: Vec<SavedPackSlot>,
}

#[derive(Serialize, Deserialize)]
struct SavedPackSlot {
    slot: String,
    sha256: String,
    data: String,
}

fn saved_of(kit: &Kit) -> Option<SavedMod> {
    match kit {
        Kit::Standard => None,
        Kit::Mod {
            name,
            sha256,
            bytes,
        } => Some(SavedMod {
            name: name.clone(),
            sha256: sha256.clone(),
            data: B64.encode(bytes.as_slice()),
            pack: Vec::new(),
        }),
        Kit::Pack { name, slots } => Some(SavedMod {
            name: name.clone(),
            sha256: String::new(),
            data: String::new(),
            pack: slots
                .iter()
                .map(|(slot, bytes)| SavedPackSlot {
                    slot: slot.clone(),
                    sha256: sha256_hex(bytes),
                    data: B64.encode(bytes.as_slice()),
                })
                .collect(),
        }),
    }
}

fn kit_of(m: SavedMod) -> Result<Kit, String> {
    if !m.pack.is_empty() {
        let mut slots = Vec::with_capacity(m.pack.len());
        for s in m.pack {
            let data = B64.decode(&s.data).map_err(|e| e.to_string())?;
            if sha256_hex(&data) != s.sha256 {
                return Err(format!(
                    "the pack slot {:?} of {:?} does not match its SHA-256",
                    s.slot, m.name
                ));
            }
            slots.push((s.slot, Arc::new(data)));
        }
        return Ok(Kit::Pack {
            name: m.name,
            slots,
        });
    }
    let data = B64.decode(&m.data).map_err(|e| e.to_string())?;
    if sha256_hex(&data) != m.sha256 {
        return Err(format!("the mod {:?} does not match its SHA-256", m.name));
    }
    Ok(Kit::Mod {
        name: m.name,
        sha256: m.sha256,
        bytes: Arc::new(data),
    })
}

/// The 909's divergent kit in the state: `standard` true is the
/// built-in kit, else `mod` holds the embedded mod.
#[derive(Serialize, Deserialize)]
struct SavedKit909 {
    standard: bool,
    #[serde(rename = "mod")]
    kit: Option<SavedMod>,
}

/// One sampler lane's loaded sample, as the panel holds it.
#[derive(Serialize, Deserialize)]
struct SavedSample {
    name: String,
    format: String,
    data: String,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    song: Option<String>,
    patterns: Vec<String>,
    vintage: Option<bool>,
    /// Absent (old state): DW-303, the main engine.
    #[serde(default = "default_true")]
    dw303: bool,
    /// Absent (old state): Circuit 303 SUB off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    dw_sub303: bool,
    #[serde(rename = "mod")]
    kit: Option<SavedMod>,
    editor_size: Option<(u32, u32)>,
    /// Absent: off.
    #[serde(default)]
    remote_enabled: bool,
    /// Absent: channel 16 (0-based 15).
    #[serde(default = "default_remote_channel")]
    remote_channel: u8,
    mode: Mode,
    /// Null: no preview yet.
    preview: Option<BTreeMap<String, i32>>,
    /// The sampler's loaded samples, one per lane (`None`: the lane holds the file's
    /// sample or nothing); absent in a state of the released build.
    #[serde(default)]
    samples: Vec<Option<SavedSample>>,
    /// The sampler's alternate samples; absent in a state from before
    /// them, and not written while all empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    alt_samples: Vec<Option<SavedSample>>,
    /// Options > Output Routing (task-300), each box by its key
    /// ([`crate::routing::ROUTING_IDS`]); absent (a state of the released build), or a key
    /// absent: checked.
    #[serde(default)]
    routing: BTreeMap<String, bool>,
    /// Options > MIDI ao vivo; absent in a state of the released build,
    /// which loads with the defaults (and its remote switch as saved).
    #[serde(default)]
    live: LiveSettings,
    /// The MIDI Learn map; absent in a state of the released build,
    /// which loads with no bindings.
    #[serde(default)]
    learn: Vec<crate::learn::Binding>,
    /// Options > Controladora; absent: no map (a state of the
    /// released build loads exactly as saved).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    controller: Option<ControllerChoice>,
    /// The single's picked instance (`fixed:1` is 303-2); absent in an old
    /// state, which loads with no pick, exactly as before.
    #[serde(default)]
    single_instance: Option<String>,
    /// The 909's divergent kit (Elton, 14/12); absent in an old state
    /// (the single kit plays both machines, exactly as saved).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mod909: Option<SavedKit909>,
}

impl Doc {
    /// The document of a new song (task-288): no song file, and the four pattern arrays of the
    /// engine's empty song with the template in A1 ([`orb_ui::template`]). A saved state never
    /// comes here: it brings its own patterns.
    pub fn new_song() -> Doc {
        Doc {
            patterns: template_patterns(),
            ..Doc::default()
        }
    }

    /// The document as the state's JSON.
    pub fn to_json(&self) -> String {
        let s = Saved {
            version: STATE_VERSION,
            song: self.song.as_ref().map(|b| B64.encode(b)),
            patterns: self.patterns.iter().map(|p| B64.encode(p)).collect(),
            vintage: self.vintage,
            dw303: self.dw303,
            dw_sub303: self.dw_sub303,
            kit: saved_of(&self.kit),
            mod909: self.kit909.as_ref().map(|k| SavedKit909 {
                standard: matches!(k, Kit::Standard),
                kit: saved_of(k),
            }),
            editor_size: self.editor_size,
            remote_enabled: self.remote_enabled,
            remote_channel: self.remote_channel,
            mode: self.mode,
            preview: self.preview.clone(),
            samples: self
                .samples
                .iter()
                .map(|s| {
                    s.as_ref().map(|s| SavedSample {
                        name: s.name.clone(),
                        format: s.format.clone(),
                        data: B64.encode(s.bytes.as_slice()),
                    })
                })
                .collect(),
            alt_samples: if self.alt_samples.iter().all(|s| s.is_none()) {
                Vec::new()
            } else {
                self.alt_samples
                    .iter()
                    .map(|s| {
                        s.as_ref().map(|s| SavedSample {
                            name: s.name.clone(),
                            format: s.format.clone(),
                            data: B64.encode(s.bytes.as_slice()),
                        })
                    })
                    .collect()
            },
            routing: routing::to_saved(&self.routing),
            live: self.live.sanitized(),
            learn: self.learn.clone(),
            controller: self.controller.clone(),
            single_instance: self.single_instance.map(|i| i.to_state()),
        };
        serde_json::to_string(&s).expect("the document serializes")
    }

    /// The document of a state's JSON. States of earlier builds are not supported (the user,
    /// 2026-11-16: no compatibility until the plugin's first release).
    pub fn from_json(json: &str) -> Result<Doc, String> {
        let s: Saved = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if s.version != STATE_VERSION {
            return Err(format!(
                "state version {} is not {STATE_VERSION}",
                s.version
            ));
        }
        let bytes = |t: &str| B64.decode(t).map_err(|e| e.to_string());
        let mut patterns: [Vec<u8>; 4] = Default::default();
        if s.patterns.len() != 4 {
            return Err(format!("{} pattern arrays, not 4", s.patterns.len()));
        }
        for (r, (p, t)) in patterns.iter_mut().zip(&s.patterns).enumerate() {
            *p = bytes(t)?;
            if !p.is_empty() && p.len() != pattern_len(r) * PATTERNS {
                return Err(format!("pattern array {r} is {} bytes", p.len()));
            }
        }
        let kit = match s.kit {
            None => Kit::Standard,
            Some(m) => kit_of(m)?,
        };
        let kit909 = match s.mod909 {
            None => None,
            Some(SavedKit909 { standard: true, .. }) => Some(Kit::Standard),
            Some(SavedKit909 {
                standard: false,
                kit: Some(m),
            }) => Some(kit_of(m)?),
            Some(_) => return Err("the 909 kit in the state is incomplete".into()),
        };
        // a section's channel as the remote channel is checked by the restore, which keeps the
        // rest of the document (`OrbParams::deserialize_fields`)
        if s.samples.len() != 11 && !s.samples.is_empty() {
            return Err(format!("{} sampler samples, not 11", s.samples.len()));
        }
        let mut samples: [Option<orb_ui::model::SampleRef>; 11] = Default::default();
        for (i, s) in s.samples.iter().enumerate() {
            samples[i] = match s {
                None => None,
                Some(s) => Some(orb_ui::model::SampleRef {
                    name: s.name.clone(),
                    format: s.format.clone(),
                    bytes: std::sync::Arc::new(bytes(&s.data)?),
                }),
            };
        }
        if s.alt_samples.len() != 4 && !s.alt_samples.is_empty() {
            return Err(format!(
                "{} sampler alternate samples, not 4",
                s.alt_samples.len()
            ));
        }
        let mut alt_samples: [Option<orb_ui::model::SampleRef>; 4] = Default::default();
        for (i, s) in s.alt_samples.iter().enumerate() {
            alt_samples[i] = match s {
                None => None,
                Some(s) => Some(orb_ui::model::SampleRef {
                    name: s.name.clone(),
                    format: s.format.clone(),
                    bytes: std::sync::Arc::new(bytes(&s.data)?),
                }),
            };
        }
        Ok(Doc {
            song: s.song.as_deref().map(bytes).transpose()?,
            patterns,
            vintage: s.vintage,
            dw303: s.dw303,
            dw_sub303: s.dw_sub303,
            kit,
            kit909,
            editor_size: s.editor_size,
            remote_enabled: s.remote_enabled,
            remote_channel: s.remote_channel,
            mode: s.mode,
            preview: s.preview,
            samples,
            alt_samples,
            routing: routing::from_saved(&s.routing),
            live: s.live.sanitized(),
            learn: s.learn,
            controller: s.controller,
            single_instance: s
                .single_instance
                .as_deref()
                .and_then(crate::single::Single::from_state),
        })
    }
}

/// The SHA-256 of `b`, lower-case hex.
pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// The length of one pattern of section `r`.
fn pattern_len(r: usize) -> usize {
    PatternShape::of(ROWS[r]).expect("a pattern device").len
}

/// A song file's engine model: an RBS 4.x song or a ReBirth 1.x MIDI-file song.
pub fn parse_song(data: &[u8]) -> Result<Song, String> {
    if rbs::rb1x::is_1x(data) {
        let s = rbs::rb1x::Song1x::parse(data)
            .map_err(|e| format!("not a valid ReBirth 1.x song: {e}"))?;
        return orb_engine::load::convert_1x(&s).map_err(|e| format!("cannot load the song: {e}"));
    }
    let s = rbs::Song::parse(data).map_err(|e| format!("not a valid .rbs song: {e}"))?;
    orb_engine::load::convert(&s).map_err(|e| format!("cannot load the song: {e}"))
}

/// The `RB20FUL.DAT` (or a CD image holding it) for an original mod: the `ORB_RB20FUL`
/// environment variable, then an `RB20FUL.DAT` in the mod folder (`ORB_MOD_DIR`) or its
/// parent. `None` when none is found. (The ModLoader's `find_dat`.)
fn find_dat() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ORB_RB20FUL")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        && p.is_file()
    {
        return Some(p);
    }
    let mut dirs = Vec::new();
    if let Some(d) = std::env::var_os("ORB_MOD_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
    {
        dirs.push(d.clone());
        if let Some(parent) = d.parent() {
            dirs.push(parent.to_path_buf());
        }
    }
    for d in dirs {
        for name in ["RB20FUL.DAT", "rb20ful.dat", "Rb20ful.dat"] {
            let p = d.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// A key source: a loose `RB20FUL.DAT` or an ISO 9660 image holding one. The DAT body
/// is read in place; nothing is copied out of the image.
enum KeySource {
    Dat(File),
    Iso(rbm::iso::Window),
}

impl Read for KeySource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Dat(f) => f.read(buf),
            Self::Iso(w) => w.read(buf),
        }
    }
}

impl Seek for KeySource {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        match self {
            Self::Dat(f) => f.seek(to),
            Self::Iso(w) => w.seek(to),
        }
    }
}

/// Open a loose `RB20FUL.DAT` (big-endian `DAT_MAGIC` at the start) or an ISO 9660
/// image that contains one.
fn open_key(path: &Path) -> Result<KeySource, String> {
    let mut file = File::open(path).map_err(|_| "needs DAT/ISO".to_string())?;
    let mut head = [0u8; 4];
    if file.read_exact(&mut head).is_ok() && head == rbm::DAT_MAGIC.to_be_bytes() {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| "needs DAT/ISO".to_string())?;
        return Ok(KeySource::Dat(file));
    }
    drop(file);
    rbm::iso::open_dat(path)
        .map(KeySource::Iso)
        .map_err(|_| "needs DAT/ISO".to_string())
}

/// The kit of a mod's bytes: the built-in kit for the standard mod, else the mod, with
/// the built-in samples in the slots it lacks. A recrypted mod loads from its embedded
/// key table; an original mod reads the key from the DAT or CD image ([`find_dat`]),
/// so the user need not run `orb mod recrypt` first.
pub fn load_kit(bytes: Vec<u8>) -> Result<(Kit, Arc<SampleSet>), String> {
    let sha256 = sha256_hex(&bytes);
    let rbm = rbm::Rbm::parse(bytes.clone()).map_err(|e| format!("não é um mod: {e}"))?;
    if rbm.is_standard() {
        return Ok((Kit::Standard, rbm::standard::builtin_samples()));
    }
    let table = match rbm::KeyTable::embedded(&rbm).filter(|t| rbm.slots_covered(t)) {
        Some(t) => t,
        None => {
            let dat_path = find_dat().ok_or(
                "o mod não está recifrado (rode `orb mod recrypt` nele uma vez), e nenhum \
                 RB20FUL.DAT ou imagem de CD foi encontrado (defina ORB_RB20FUL ou ponha-o \
                 junto dos mods)",
            )?;
            let mut key = open_key(&dat_path)?;
            rbm::KeyTable::read(&rbm, &mut key).map_err(|e| match e {
                rbm::RbmError::KeyFile(_) | rbm::RbmError::Io(_) => "needs DAT/ISO".to_string(),
                other => other.to_string(),
            })?
        }
    };
    let set = rbm
        .load_samples(&table, &rbm::standard::builtin_samples())
        .map_err(|e| e.to_string())?
        .set;
    let name = rbm.info().map(|i| i.name.clone()).unwrap_or_default();
    let bytes = Arc::new(bytes);
    Ok((
        Kit::Mod {
            name,
            sha256,
            bytes,
        },
        Arc::new(set),
    ))
}

/// The dedicated racks of a song file's fixed machines (its RFXD chunk) and modules (its RACK
/// entries with a rack): the Studio settings' list, in the file's order.
fn dedicated_specs(song: &rbs::Song) -> Vec<orb_engine::studio::DedicatedFxSpec> {
    use orb_engine::studio::{DedicatedFxSettings, DedicatedFxSpec, DedicatedOwner};
    let mut specs = Vec::new();
    if let Some(rfxd) = &song.rfxd {
        for e in &rfxd.entries {
            specs.push(DedicatedFxSpec {
                owner: DedicatedOwner::Fixed(e.owner),
                settings: DedicatedFxSettings::from(&e.fx),
            });
        }
    }
    if let Some(rack) = &song.rack {
        for e in &rack.entries {
            if let Some(fx) = &e.dedicated {
                specs.push(DedicatedFxSpec {
                    owner: DedicatedOwner::Module(e.id),
                    settings: DedicatedFxSettings::from(fx),
                });
            }
        }
    }
    specs
}

/// The document's Studio settings and sampler waves: the song file's SMPL chunk (patterns,
/// parameters, decoded waves) and its dedicated racks, or the default kit's waves for a new
/// song. A song without an SMPL chunk loads the sampler empty, as the standalone does; a lane
/// whose bytes do not decode stays empty (the load never fails for it). No settings when the
/// song file does not parse.
fn studio_of_doc(
    doc: &Doc,
    kind: Option<crate::single::Kind>,
) -> (
    Option<Box<orb_engine::studio::Settings>>,
    Vec<(u8, orb_engine::studio::audio_file::Wave)>,
) {
    use orb_engine::studio::audio_file::Wave;
    let mut settings = Box::new(orb_engine::studio::Settings::default());
    let mut waves = Vec::new();
    match &doc.song {
        Some(bytes) => {
            let Ok(song) = rbs::Song::parse(bytes) else {
                return (None, waves);
            };
            // a single that is not the sampler never sounds it: its patterns
            // and waves stay out (the file's bytes are untouched, as in
            // `single::filter`); the sampler single and the rack keep them
            let sampler = kind.is_none() || kind == Some(crate::single::Kind::Sampler);
            if !sampler {
                // the default settings carry the default kit's patterns
                settings.sampler_patterns = Box::new([0; 32 * 194]);
            }
            if sampler && let Some(smpl) = &song.smpl {
                settings.sampler_patterns = Box::new(smpl.patterns);
                settings.sampler_params = smpl.params;
                settings.sampler_ext = smpl.ext;
                for (lane, sample) in smpl.lanes.iter().enumerate() {
                    let Some(sample) = sample else {
                        continue;
                    };
                    if let Ok(wave) = Wave::decode(&sample.bytes) {
                        waves.push((lane as u8, wave));
                    }
                }
                // the alternate samples ride slots 11..=14
                for (slot, sample) in smpl.alt.iter().enumerate() {
                    let Some(sample) = sample else {
                        continue;
                    };
                    if let Ok(wave) = Wave::decode(&sample.bytes) {
                        waves.push((11 + slot as u8, wave));
                    }
                }
            }
            // the samples loaded in the editor after the song opened (a LOAD replaces a
            // lane): they ride after the file's waves, so the lane's wave is the loaded
            // one, and a state restore sends them without the editor open
            for (lane, sample) in doc.samples.iter().enumerate() {
                if !sampler {
                    break;
                }
                let Some(sample) = sample else {
                    continue;
                };
                if let Ok(wave) = Wave::decode(&sample.bytes) {
                    waves.push((lane as u8, wave));
                }
            }
            for (slot, sample) in doc.alt_samples.iter().enumerate() {
                if !sampler {
                    break;
                }
                let Some(sample) = sample else {
                    continue;
                };
                if let Ok(wave) = Wave::decode(&sample.bytes) {
                    waves.push((11 + slot as u8, wave));
                }
            }
            settings.dedicated = dedicated_specs(&song);
            settings.bitcrush = orb_ui::document::bitcrush_of(song.bcsh.as_ref());
            // the mastering suite's chunks (MBUS/MSTR/VSTR): the box is
            // their carrier into the frame (sync_studio_fx), so a song
            // saved with mastering sounds with it in the plugin too; the
            // host parameters are synced from these values at a load
            // (studio_values) and laid back over them at an activation
            // or a restore (overlay_studio), so automation wins there
            settings.master_bus = orb_ui::document::master_bus_of(song.mbus.as_ref());
            settings.machine_strips = orb_ui::document::machine_strips_of(song.mstr.as_ref());
            settings.voice_strips = orb_ui::document::voice_strips_of(song.vstr.as_ref());
            // the Master Rack front layer (MRCK): same carrier path
            settings.master_rack = orb_ui::document::master_rack_of(song.mrck.as_ref());
            // The Studio convolver's sends: the song's mixer reverb sends, 0..1.
            for (c, ch) in song.mixer.channels.iter().enumerate() {
                settings.sends[c] = ch.reverb_send as f64 / 127.0;
            }
            (Some(settings), waves)
        }
        None => {
            // a new song's default kit is the sampler's: only the sampler
            // single (and the rack) loads it
            let sampler = kind.is_none() || kind == Some(crate::single::Kind::Sampler);
            if !sampler {
                settings.sampler_patterns = Box::new([0; 32 * 194]);
            }
            for (lane, _name, bytes) in orb_ui::default_kit::KIT {
                if !sampler {
                    break;
                }
                if let Ok(wave) = Wave::decode(bytes) {
                    waves.push((lane as u8, wave));
                }
            }
            (Some(settings), waves)
        }
    }
}
pub fn values_of(e: &Engine) -> [i32; COUNT] {
    let mut v = [0; COUNT];
    for (x, s) in v.iter_mut().zip(&SPECS) {
        *x = params::engine_byte(e, s.target).map_or(s.default as i32, |b| params::value_of(s, b));
    }
    v
}

/// A mastering parameter's byte in `settings` (the master bus, a machine
/// strip, a voice strip, the Master Rack), or `None` for a parameter
/// that is not one. The editor's settings-box sync reads the rack
/// through here too, so a Master window rack edit is recorded.
pub fn mastering_byte(
    settings: &orb_engine::studio::Settings,
    target: params::Target,
) -> Option<u8> {
    use orb_engine::mastering::{
        machine_strip_param_byte, master_bus_param_byte, voice_strip_param_byte,
    };
    Some(match target {
        params::Target::MasterBus(p) => master_bus_param_byte(&settings.master_bus, p),
        params::Target::MachineStrip(m, p) => {
            machine_strip_param_byte(&settings.machine_strips.strips[m as usize], p)
        }
        params::Target::VoiceStrip(v, p) => {
            voice_strip_param_byte(&settings.voice_strips.strips[v as usize], p)
        }
        params::Target::MasterRack(p) => {
            orb_engine::master_rack::master_rack_param_byte(&settings.master_rack, p)
        }
        _ => return None,
    })
}

/// Lays one mastering (or Master Rack) parameter's host value `v`
/// over the settings box `settings` at an activation, a restore or a
/// load (live changes go as the parameter's command). A value
/// the settings already read as changes nothing, so the chunk's exact
/// floats survive a load's round trip through the host bytes. The preset
/// parameter applies its whole chain (the macro the host automation
/// plays), but the enable switch keeps the host's own value: at a
/// restore every parameter's saved value is the state, and the knob
/// parameters after the preset in [`SPECS`] order then lay the saved
/// chain back over the preset's.
fn overlay_mastering(settings: &mut orb_engine::studio::Settings, s: &Spec, v: i32) -> bool {
    use orb_engine::mastering::{
        set_machine_strip_param, set_master_bus_param, set_voice_strip_param,
    };
    let Some(byte) = mastering_byte(settings, s.target) else {
        return false;
    };
    if params::value_of(s, byte) == v {
        return true;
    }
    let value = v.clamp(s.min as i32, s.max as i32) as u8;
    match s.target {
        params::Target::MasterBus(1) => {
            let enabled = settings.master_bus.enabled;
            set_master_bus_param(&mut settings.master_bus, 1, value);
            settings.master_bus.enabled = enabled;
        }
        params::Target::MasterBus(p) => set_master_bus_param(&mut settings.master_bus, p, value),
        params::Target::MachineStrip(m, p) => {
            set_machine_strip_param(&mut settings.machine_strips.strips[m as usize], p, value)
        }
        params::Target::VoiceStrip(vv, p) => {
            set_voice_strip_param(&mut settings.voice_strips.strips[vv as usize], p, value)
        }
        params::Target::MasterRack(p) => {
            orb_engine::master_rack::set_master_rack_param(&mut settings.master_rack, p, value)
        }
        _ => unreachable!("mastering_byte answered"),
    }
    true
}

/// Lays the Studio and mastering parameters of `values` over `settings`
/// (a value the settings already read as changes nothing): at an
/// activation or a state restore the host's saved/automated values win
/// over the song chunk's, for the mastering suite as for the sampler,
/// the racks and the bitcrusher.
fn overlay_studio(settings: &mut orb_engine::studio::Settings, values: &[i32; COUNT]) {
    for (s, &v) in SPECS.iter().zip(values) {
        if let params::Target::Studio(p) = s.target {
            p.set(settings, v);
        } else {
            overlay_mastering(settings, s, v);
        }
    }
}

/// The Studio and mastering parameters' values in `settings`, written
/// into `values`: a loaded song's own sampler, racks, bitcrusher and
/// mastering suite (the engine of a load holds no Studio yet, so
/// [`values_of`] cannot read them). At a load the caller sets the host
/// parameters to these, so the host and the saved state follow the
/// chunk.
fn studio_values(settings: &orb_engine::studio::Settings, values: &mut [i32; COUNT]) {
    for (s, x) in SPECS.iter().zip(values.iter_mut()) {
        if let params::Target::Studio(p) = s.target {
            *x = p.get(settings);
        } else if let Some(byte) = mastering_byte(settings, s.target) {
            *x = params::value_of(s, byte);
        }
    }
}

/// The engine's four pattern arrays.
fn read_patterns(e: &mut Engine) -> [Vec<u8>; 4] {
    let mut out: [Vec<u8>; 4] = Default::default();
    for (r, o) in out.iter_mut().enumerate() {
        if let Some(p) = e.frame.devices.channels[r].patterns_mut() {
            *o = p[..pattern_len(r) * PATTERNS].to_vec();
        }
    }
    out
}

/// The four pattern arrays of a new song: the empty song's with the template in A1.
fn template_patterns() -> [Vec<u8>; 4] {
    let (player, _) = Player::new(tables(), None);
    // the drum machines hold patterns only with samples (a placeholder has none)
    let mut e = player.build_new(Some(rbm::standard::builtin_samples()));
    orb_ui::template::apply(&mut e);
    read_patterns(&mut e)
}

/// Applies a panel message to an engine that no callback runs yet.
fn apply_to(e: &mut Engine, c: Command) {
    match c {
        Command::DeviceParam {
            device,
            ctrl,
            value,
        } => e.device_param(device, ctrl, value),
        Command::MixerGlobal { id, value } => e.mixer_global(id, value),
        Command::MixerChannel {
            channel,
            field,
            value,
        } => e.mixer_channel(channel, field, value),
        Command::Shuffle(v) => e.set_shuffle(v),
        Command::Dw303(on) => e.set_dw303(on),
        Command::DwSub303(on) => e.set_dw_sub303(on),
        Command::StudioParam { param, value } => {
            // no Studio yet: the settings box that creates it carries
            // the values (the send_studio overlay)
            let changed = match e.frame.studio.as_mut() {
                Some(studio) => param.set(&mut studio.settings, value),
                None => false,
            };
            if changed {
                let (dedicated, bitcrush) = match e.frame.studio.as_ref() {
                    Some(studio) => (studio.settings.dedicated.clone(), studio.settings.bitcrush),
                    None => (Vec::new(), Default::default()),
                };
                e.frame.set_dedicated(&dedicated);
                e.frame.set_bitcrush(bitcrush);
            }
        }
        // the mastering suite: applied to the frame (and the Studio box
        // in sync, as the player's arms do), so an activation or a
        // restore reapplies the host's mastering values to the engine
        // being built, not only to the settings box that follows it.
        // The preset macro keeps the enable switch's host value, as
        // overlay_mastering does: the saved values are the state.
        Command::MasterBus { param: 1, value } => {
            let enabled = e.frame.master_bus_settings.enabled;
            let studio_enabled = e
                .frame
                .studio
                .as_ref()
                .map(|studio| studio.settings.master_bus.enabled);
            e.master_bus_param(1, value);
            let mut settings = e.frame.master_bus_settings;
            settings.enabled = enabled;
            e.frame.set_master_bus(settings);
            if let (Some(studio), Some(enabled)) = (e.frame.studio.as_mut(), studio_enabled) {
                studio.settings.master_bus.enabled = enabled;
            }
        }
        Command::MasterBus { param, value } => e.master_bus_param(param, value),
        Command::MachineStrip {
            machine,
            param,
            value,
        } => e.machine_strip_param(machine, param, value),
        Command::VoiceStrip {
            voice,
            param,
            value,
        } => e.voice_strip_param(voice, param, value),
        Command::MasterRack { param, value } => e.master_rack_param(param, value),
        _ => {}
    }
}

/// Builds the engine of `doc`: its song (or a new one) on `player`'s process globals with
/// `samples`, in the document's mode (Song: the song plays, its arrangement and automations;
/// otherwise pattern mode) and stopped, with the document's patterns (when it has them) and
/// sound model, then `values` where the engine does not already hold them. The document's
/// patterns and sound model are then the engine's.
pub fn build(
    player: &Player,
    doc: &mut Doc,
    samples: &Arc<SampleSet>,
    values: Option<&[i32; COUNT]>,
) -> Result<Box<Engine>, String> {
    let mut e = match &doc.song {
        Some(bytes) => {
            let song = parse_song(bytes)?;
            player
                .build(&song, Some(samples.clone()))
                .map_err(|r| r.to_string())?
        }
        None => player.build_new(Some(samples.clone())),
    };
    // Song mode plays the song (its arrangement, automations and patterns); the other modes
    // play the current pattern, so the engine stays in pattern mode.
    if doc.mode == Mode::Song {
        if e.frame.seq.globals.song_mode == 0 {
            e.set_song_mode(1);
        }
    } else if e.frame.seq.globals.song_mode != 0 {
        e.set_song_mode(0);
    }
    if e.playing() {
        e.stop();
    }
    for (r, &d) in ROWS.iter().enumerate() {
        let len = pattern_len(r);
        if doc.patterns[r].len() == len * PATTERNS {
            for (p, bytes) in doc.patterns[r].chunks(len).enumerate() {
                e.pattern(d, p as u8, bytes);
            }
        }
    }
    if let Some(v) = doc.vintage {
        e.set_vintage(v as u8);
    }
    e.set_dw303(doc.dw303);
    e.set_dw_sub303(doc.dw_sub303);
    if let Some(values) = values {
        for (s, &v) in SPECS.iter().zip(values) {
            set_value(&mut e, s, v);
        }
    }
    // a single's engine holds only its machine's patterns (the other
    // channels are silent placeholders with none): keep the document's
    // other rows as the file/edit left them instead of wiping them
    for (row, held) in doc.patterns.iter_mut().zip(read_patterns(&mut e)) {
        if !held.is_empty() {
            *row = held;
        }
    }
    doc.vintage = Some(e.frame.vintage);
    Ok(e)
}

/// Sets parameter `s` to `v` in `e` through the panel's message, unless `e` holds it.
fn set_value(e: &mut Engine, s: &Spec, v: i32) {
    if params::engine_byte(e, s.target).is_some_and(|b| params::value_of(s, b) == v) {
        return;
    }
    if let Some(c) = params::command(s, v) {
        apply_to(e, c);
    }
}

/// What the editor shows of the live MIDI output ("Enviar notas p/ faixa"): enough to
/// tell sending from each silent reason it sends nothing (no song, the panel preview,
/// the host stopped, the host refusing the events).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiOutStatus {
    /// The notes the last built tracks hold (the Master toggle notes included).
    pub notes: usize,
    /// Why the tracks could not be built (`None`: they were).
    pub error: Option<String>,
    /// The sends the host refused since the output was last turned on.
    pub dropped: u64,
    /// The host transport played in the last process call.
    pub host_playing: bool,
    /// The panel preview runs (it suppresses the output by design).
    pub previewing: bool,
}

/// The main-thread state of an instance.
pub struct Main {
    pub doc: Doc,
    /// The UI half of the player, from the first activation on.
    player: Option<Player>,
    /// The samples of `doc.kit`.
    samples: Option<Arc<SampleSet>>,
    /// Voice-mastering index generation the samples were treated with;
    /// a newer index re-treats (parity, Elton 15/12).
    samples_gen: u64,
    /// The last error of a build from the state (the song or the mod could not be loaded).
    pub last_error: Option<String>,
    /// The live MIDI output's prepared note count and build error, as the last
    /// `send_live_tracks` left them (the editor's status line reads them).
    midi_out_notes: usize,
    midi_out_error: Option<String>,
    /// The machine this plugin is, when it is a single-machine plugin (`None`: the full
    /// rack). The engine loads only this machine; the document keeps the whole song.
    kind: Option<crate::single::Kind>,
    /// The instance the picker chose for the loaded song (`None`: the song was not picked,
    /// or it is new). Kept for the restores, which re-filter the same way.
    instance: Option<crate::single::Single>,
}

/// The section channel channel 1 plays as for a single-machine plugin of `kind` with the
/// picked `instance` (303-1: 0, 303-2: 1, 808: 2, 909: 3, sampler: 4). A module instance
/// has no section channel, and the rack has none.
fn single_channel_of(
    kind: Option<crate::single::Kind>,
    instance: Option<crate::single::Single>,
) -> Option<u8> {
    use crate::single::{Kind, Single};
    match (kind, instance) {
        (Some(Kind::Tb303), Some(Single::Fixed(i))) => Some(i as u8),
        (Some(Kind::Tr808), Some(Single::Fixed(_))) => Some(2),
        (Some(Kind::Tr909), Some(Single::Fixed(_))) => Some(3),
        (Some(Kind::Sampler), Some(Single::Fixed(_))) => Some(4),
        _ => None,
    }
}

/// The one machine's motor a single builds its engines with (Elton
/// 2026-12-15): `Some(Some(channel))` only that frame channel's device,
/// `Some(None)` the 707 sampler (Studio voices, silent frame), `None`
/// the whole rack — the rack plugin, and a module single, whose module
/// lives in the rack engine.
fn single_engine_of(
    kind: Option<crate::single::Kind>,
    instance: Option<crate::single::Single>,
) -> Option<Option<usize>> {
    use crate::single::{Kind, Single};
    match (kind, instance) {
        (Some(Kind::Tb303), Some(Single::Fixed(i))) => Some(Some(i.min(1))),
        (Some(Kind::Tb303), None) => Some(Some(0)),
        (Some(Kind::Tr808), Some(Single::Fixed(_)) | None) => Some(Some(2)),
        (Some(Kind::Tr909), Some(Single::Fixed(_)) | None) => Some(Some(3)),
        (Some(Kind::Sampler), Some(Single::Fixed(_)) | None) => Some(None),
        _ => None,
    }
}

/// The RACK module id a module single-machine plugin plays as (`None`: a fixed
/// instance, or the rack — a module single has no section channel, its notes go
/// to [`Command::ModuleMidi`](orb_player::Command::ModuleMidi) instead).
fn single_module_of(
    kind: Option<crate::single::Kind>,
    instance: Option<crate::single::Single>,
) -> Option<u32> {
    use crate::single::Single;
    match (kind, instance) {
        (Some(_), Some(Single::Module(id))) => Some(id),
        _ => None,
    }
}

/// The bytes the engine loads for `song`: the song filtered to the plugin's machine (its
/// kind and chosen instance), or the song itself for the full rack. A song that does not
/// parse, or a filter that does not write, loads whole rather than failing. A ReBirth 1.x
/// song loads whole in a single plugin (it has no `.rbs` to filter: the other machines
/// sound; only the live notes are remapped) — a known limitation, see `single::filter`.
fn engine_song_of(
    kind: Option<crate::single::Kind>,
    instance: Option<crate::single::Single>,
    song: &Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    let (Some(kind), Some(bytes)) = (kind, song.as_ref()) else {
        return song.clone();
    };
    // no pick yet (a fresh single, an old state, the env song): the
    // kind's first fixed instance, the same default the engine motor
    // and the focus row use — never the whole song
    let instance = instance.unwrap_or(crate::single::Single::Fixed(0));
    let Ok(parsed) = rbs::Song::parse(bytes) else {
        return song.clone();
    };
    let filtered = crate::single::filter(&parsed, kind, instance);
    filtered.write().ok().map_or_else(|| song.clone(), Some)
}

/// Builds the engine from the document, with the single-machine filter applied: the engine
/// loads only this plugin's machine, the document keeps the file's bytes (for the
/// byte-for-byte round-trip).
fn build_filtered(
    kind: Option<crate::single::Kind>,
    instance: Option<crate::single::Single>,
    player: &Player,
    doc: &mut Doc,
    samples: &Arc<SampleSet>,
    values: Option<&[i32; COUNT]>,
) -> Result<Box<Engine>, String> {
    let engine_song = engine_song_of(kind, instance, &doc.song);
    let file_song = std::mem::replace(&mut doc.song, engine_song);
    let e = build(player, doc, samples, values);
    doc.song = file_song;
    e
}

impl Main {
    fn samples(&mut self) -> Arc<SampleSet> {
        orb_ui::drum_kit_mastering::ensure_index();
        if self.samples_gen != orb_ui::drum_kit_mastering::generation() {
            self.samples = None;
            self.samples_gen = orb_ui::drum_kit_mastering::generation();
        }
        if let Some(s) = &self.samples {
            return s.clone();
        }
        // (samples, carregou de verdade): falha cai Standard cru,
        // nunca tratado com o nome do mod que não carregou
        let load = |kit: &Kit, machine: usize, this: &mut Self| match kit {
            Kit::Standard => (rbm::standard::builtin_samples(), false),
            Kit::Mod { bytes, .. } => match load_kit(bytes.as_ref().clone()) {
                Ok((_, s)) => (s, true),
                Err(e) => {
                    this.last_error = Some(format!("the mod: {e}"));
                    (rbm::standard::builtin_samples(), false)
                }
            },
            Kit::Pack { slots, .. } => {
                let raw: Vec<(String, Vec<u8>)> = slots
                    .iter()
                    .map(|(slot, b)| (slot.clone(), b.as_ref().clone()))
                    .collect();
                match orb_ui::drum_kit_pack::composed_from_bytes(
                    &rbm::standard::builtin_samples(),
                    machine,
                    &raw,
                ) {
                    Ok(s) => (s, true),
                    Err(e) => {
                        this.last_error = Some(e);
                        (rbm::standard::builtin_samples(), false)
                    }
                }
            }
        };
        orb_ui::drum_kit_mastering::ensure_index();
        let treat =
            |kit: &Kit, (s, loaded): (Arc<SampleSet>, bool), machine: usize| match kit.name() {
                Some(name) if loaded => orb_ui::drum_kit_mastering::treated(&s, name, machine),
                _ => s,
            };
        let kit808 = self.doc.kit.clone();
        let loaded808 = load(&kit808, 0, self);
        let ok808 = loaded808.1;
        let a = treat(&kit808, loaded808, 0);
        let s = match &self.doc.kit909.clone() {
            None => treat(&kit808, (a, ok808), 1),
            Some(kit909) => {
                let b = treat(kit909, load(kit909, 1, self), 1);
                Arc::new(SampleSet::composed(&a, &b))
            }
        };
        self.samples = Some(s.clone());
        s
    }

    /// The engine of the document with `values`; a song that does not load gives a new song
    /// (and [`Main::last_error`]).
    fn build_doc(&mut self, player: &Player, values: &[i32; COUNT]) -> Box<Engine> {
        let samples = self.samples();
        match build_filtered(
            self.kind,
            self.instance,
            player,
            &mut self.doc,
            &samples,
            Some(values),
        ) {
            Ok(e) => e,
            Err(err) => {
                self.last_error = Some(err);
                self.doc.song = None;
                self.doc.patterns = Default::default();
                build(player, &mut self.doc, &samples, Some(values)).expect("a new song builds")
            }
        }
    }

    /// A new player for an activation, its engine built from the document and `values`: the
    /// callback half, with the song queued (it becomes current at the first block).
    pub fn activate(&mut self, values: &[i32; COUNT]) -> Audio {
        let (mut player, audio) = Player::with_call_frames_single(
            tables(),
            None,
            BLOCK,
            single_engine_of(self.kind, self.instance),
        );
        let e = self.build_doc(&player, values);
        // the player's DW switch defaults on and a Load applies it over
        // the engine's: seed it from the document first, or a song with
        // DW off (or a state restore) plays DW anyway
        assert!(
            player.send(Command::Dw303(self.doc.dw303)).is_ok(),
            "an empty queue"
        );
        assert!(
            player.send(Command::DwSub303(self.doc.dw_sub303)).is_ok(),
            "an empty queue"
        );
        assert!(player.send(Command::Load(e)).is_ok(), "an empty queue");
        self.player = Some(player);
        self.send_studio(Some(values));
        audio
    }

    /// Sends a command; a full queue is an error.
    fn send(&mut self, c: Command) -> Result<(), String> {
        match &mut self.player {
            Some(p) => {
                // what the process side let go of (an old song, a mod) is dropped here, on the
                // main thread, so that the garbage queue has room for the command
                p.collect_garbage();
                p.send(c)
                    .map_err(|_| "the plugin's command queue is full".to_string())
            }
            None => Ok(()),
        }
    }

    /// Sends the document's Studio settings and sampler waves after a Load: the sampler's
    /// patterns, parameters and waves and the dedicated racks, from the song file (the default
    /// kit's waves for a new song). The Studio parameters' current `values` are laid over
    /// the document's settings first: the box replaces the settings whole, so without the
    /// overlay an activation or a state restore would lose the host's automated sampler,
    /// FX, bitcrusher, reverb and mastering values (a value the settings already read as changes
    /// nothing, and no dedicated rack appears for a default). Nothing when the instance
    /// has no player yet — activation sends them. A full queue drops the rest: the engine
    /// keeps its old Studio.
    fn send_studio(&mut self, values: Option<&[i32; COUNT]>) {
        let (settings, waves) = studio_of_doc(&self.doc, self.kind);
        if let Some(mut settings) = settings {
            if let Some(values) = values {
                overlay_studio(&mut settings, values);
            }
            if self.send(Command::StudioSettings(settings)).is_err() {
                return;
            }
        }
        for (lane, wave) in waves {
            if self
                .send(Command::StudioSample {
                    lane,
                    wave: Some(Box::new(wave)),
                })
                .is_err()
            {
                return;
            }
        }
    }

    /// Rebuilds the engine from the document after a state restore.
    fn reload(&mut self, values: &[i32; COUNT]) {
        self.samples = None;
        if let Some(mut player) = self.player.take() {
            player.set_single(single_engine_of(self.kind, self.instance));
            let e = self.build_doc(&player, values);
            self.player = Some(player);
            if let Err(err) = self.send(Command::Load(e)) {
                self.last_error = Some(err);
            }
            self.send_studio(Some(values));
        }
    }

    /// Builds a song (`None`: a new song) for loading, in a throwaway player before the first
    /// activation; returns the engine and its parameter values.
    fn build_song(&mut self, song: Option<Vec<u8>>) -> Result<(Box<Engine>, Doc), String> {
        let mut doc = Doc {
            patterns: if song.is_none() {
                crate::single::filter_template(template_patterns(), self.kind, self.instance)
            } else {
                Default::default()
            },
            song,
            vintage: None,
            dw303: self.doc.dw303,
            dw_sub303: self.doc.dw_sub303,
            kit: self.doc.kit.clone(),
            kit909: self.doc.kit909.clone(),
            editor_size: self.doc.editor_size,
            remote_enabled: self.doc.remote_enabled,
            remote_channel: self.doc.remote_channel,
            mode: self.doc.mode,
            preview: None,
            routing: self.doc.routing,
            live: self.doc.live,
            controller: self.doc.controller.clone(),
            samples: Default::default(),
            alt_samples: Default::default(),
            learn: self.doc.learn.clone(),
            single_instance: self.instance,
        };
        let samples = self.samples();
        if let Some(p) = &mut self.player {
            p.set_single(single_engine_of(self.kind, self.instance));
        }
        let e = match &self.player {
            Some(p) => build_filtered(self.kind, self.instance, p, &mut doc, &samples, None)?,
            None => {
                let (p, _) = Player::with_call_frames_single(
                    tables(),
                    None,
                    BLOCK,
                    single_engine_of(self.kind, self.instance),
                );
                build_filtered(self.kind, self.instance, &p, &mut doc, &samples, None)?
            }
        };
        Ok((e, doc))
    }
}

/// One host parameter (task-275, `docs/plugin.md` section 3): a nice-plug `FloatParam` for a
/// continuous one ([`Spec::continuous`]: linear over min..max, no step size, so no VST3 step
/// count), an `IntParam` for a discrete one. Both normalize a value `v` as
/// `(v - min) / (max - min)`, as the released build's `IntParam`s did, so a host's saved
/// automation and values keep their meaning. [`HostParam::value`] is the integer the engine
/// gets.
pub enum HostParam {
    Stepped(IntParam),
    Continuous(FloatParam, Spec),
}

impl HostParam {
    fn new(s: &Spec) -> HostParam {
        let spec = *s;
        let parse_spec = *s;
        let name = params::name(s.target);
        if s.continuous() {
            HostParam::Continuous(
                FloatParam::new(
                    name,
                    s.default as f32,
                    FloatRange::Linear {
                        min: s.min as f32,
                        max: s.max as f32,
                    },
                )
                .with_value_to_string(Arc::new(move |x| {
                    params::display(&spec, params::round(&spec, x))
                }))
                .with_string_to_value(Arc::new(move |t| {
                    params::parse(&parse_spec, t).map(|v| v as f32)
                })),
                *s,
            )
        } else {
            HostParam::Stepped(
                IntParam::new(
                    name,
                    s.default as i32,
                    IntRange::Linear {
                        min: s.min as i32,
                        max: s.max as i32,
                    },
                )
                .with_value_to_string(Arc::new(move |v| params::display(&spec, v)))
                .with_string_to_value(Arc::new(move |t| params::parse(&parse_spec, t))),
            )
        }
    }

    /// The integer the parameter's value stands for: a continuous one's host value rounded
    /// ([`params::round`]), a stepped one's value. Atomics only.
    pub fn value(&self) -> i32 {
        match self {
            HostParam::Stepped(p) => p.value(),
            HostParam::Continuous(p, s) => params::round(s, p.value()),
        }
    }

    /// Sets the value to `v` from the editor, before the host is told (`crate::gesture`).
    ///
    /// nice-plug leaves this to the host while it processes, because a value then changes
    /// during a process call. These parameters allow it: the value is nice-plug's atomics,
    /// the process side only reads it ([`HostParam::value`], once per process call or part
    /// of one) and acts on a change from the value it applied last, and there is no
    /// smoother and no value callback. What is left is that nice-plug stores the value and
    /// the normalized value (`getParamNormalized`) one after the other, so a write of the
    /// host's playback at the same moment can leave them of two writes; the loop checks
    /// both and writes again.
    pub(crate) fn write(&self, v: i32) {
        let p = self.as_ptr();
        let want = self.preview_normalized(v);
        for _ in 0..4 {
            // SAFETY: the parameter lives as long as `self`; all the calls are on atomics
            unsafe {
                let value = self.value() == v;
                if value && (p.modulated_normalized_value() - want).abs() < 1e-5 {
                    return;
                }
                if value {
                    // nice-plug stores nothing for a value equal to the last: another first
                    p._internal_set_normalized_value(if want < 0.5 { 1.0 } else { 0.0 });
                }
                p._internal_set_normalized_value(want);
            }
        }
    }

    /// Whether the host sees the parameter as continuous.
    pub fn is_continuous(&self) -> bool {
        matches!(self, HostParam::Continuous(..))
    }

    /// The host's (normalized) value of the integer `v`.
    pub fn preview_normalized(&self, v: i32) -> f32 {
        match self {
            HostParam::Stepped(p) => p.preview_normalized(v),
            HostParam::Continuous(p, _) => p.preview_normalized(v as f32),
        }
    }

    /// The parameter's current normalized value, as the host sees it.
    pub fn normalized_value(&self) -> f32 {
        match self {
            HostParam::Stepped(p) => p.unmodulated_normalized_value(),
            HostParam::Continuous(p, _) => p.unmodulated_normalized_value(),
        }
    }

    pub fn as_ptr(&self) -> ParamPtr {
        match self {
            HostParam::Stepped(p) => p.as_ptr(),
            HostParam::Continuous(p, _) => p.as_ptr(),
        }
    }
}

/// The plugin's parameters and its main-thread state.
pub struct OrbParams {
    params: Vec<HostParam>,
    ids: Vec<String>,
    main: Mutex<Main>,
    shared: Arc<Shared>,
    /// Counts the changes of the song (a load, File > New, a state restore): the editor shows
    /// the song anew when it changes ([`OrbParams::revision`]).
    revision: AtomicU64,
    /// A state was loaded into this instance (runtime only, never saved; task-219).
    restored: AtomicBool,
    /// An editor has started the logo animation (runtime only, never saved; task-219).
    intro_played: AtomicBool,
    /// The value of the drag going on in the editor (`crate::gesture`).
    pub(crate) held: crate::gesture::Held,
}

impl Default for OrbParams {
    fn default() -> Self {
        Self::new()
    }
}

impl OrbParams {
    pub fn new() -> Self {
        let params = SPECS.iter().map(HostParam::new).collect();
        let mut p = OrbParams {
            params,
            ids: SPECS.iter().map(|s| params::id(s.target)).collect(),
            main: Mutex::new(Main {
                doc: Doc::new_song(),
                player: None,
                samples: None,
                samples_gen: u64::MAX,
                last_error: None,
                midi_out_notes: 0,
                midi_out_error: None,
                kind: None,
                instance: None,
            }),
            shared: Arc::new(Shared::default()),
            revision: AtomicU64::new(0),
            restored: AtomicBool::new(false),
            intro_played: AtomicBool::new(false),
            held: Default::default(),
        };
        {
            let m = p.main();
            p.shared.set_remote_enabled(m.doc.remote_enabled);
            p.shared.set_remote_channel(m.doc.remote_channel);
            p.shared.set_mode(m.doc.mode);
            p.shared.set_live(&m.doc.live);
        }
        p.load_env_song();
        p
    }

    /// Dev only: `REBORN_VST_SONG` loads a song at construction (the PR #8 `ORB_VST_SONG`'s
    /// equivalent, `memory/vst-pr8-comparacao.md` proposal 3) — no UI, no state: a state the
    /// host restores later replaces it. A path that cannot be read, or bytes that do not
    /// parse, are ignored with a diagnostic on stderr.
    fn load_env_song(&mut self) {
        let Ok(path) = std::env::var("REBORN_VST_SONG") else {
            return;
        };
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("REBORN_VST_SONG: cannot read {path}: {e}");
                return;
            }
        };
        if let Err(e) = parse_song(&bytes) {
            eprintln!("REBORN_VST_SONG: {path}: {e}");
            return;
        }
        self.main().doc.song = Some(bytes);
    }

    /// The parameters of a single-machine plugin (suite plan §2): the same 439 parameters,
    /// but the song loads filtered to `kind` (its other machines emptied, their mixer
    /// channels muted; the file bytes are preserved).
    pub fn new_single(kind: crate::single::Kind) -> Self {
        let params = Self::new();
        {
            let mut m = params.main();
            m.kind = Some(kind);
            // a fresh single's template is only its own machine (Elton
            // 2026-12-18): without this the document was born with every
            // machine's template patterns and the panel's Play before any
            // load/New sounded them all; File > New already filtered
            m.doc.patterns = crate::single::filter_template(
                std::mem::take(&mut m.doc.patterns),
                Some(kind),
                None,
            );
            // a fresh single is an instrument: notes play it at once, on
            // whatever channel the track sends (omni). A restored state
            // replaces both choices exactly as saved.
            m.doc.mode = Mode::Note;
            m.doc.live.omni_focus = true;
            params.shared.set_mode(m.doc.mode);
            params.shared.set_live(&m.doc.live);
        }
        params
    }

    /// The machine this plugin is, when it is a single-machine plugin (`None`: the full rack).
    pub fn kind(&self) -> Option<crate::single::Kind> {
        self.main().kind
    }

    /// What loading `data` into this plugin does (D7): the full rack loads straight in
    /// (`None`); a single-machine plugin asks which instance when the song has two or more
    /// of its kind, the first pre-selected. A ReBirth 1.x song has no rack modules, so its
    /// instances are the fixed ones only (the 303 asks, the others load straight in).
    pub fn pick_for(&self, data: &[u8]) -> Result<Option<crate::single::Pick>, String> {
        let Some(kind) = self.kind() else {
            return Ok(None);
        };
        if rbs::rb1x::is_1x(data) {
            return Ok(Some(crate::single::pick_fixed(kind)));
        }
        let song = rbs::Song::parse(data).map_err(|e| format!("not a valid .rbs song: {e}"))?;
        Ok(Some(crate::single::pick(kind, &song)))
    }

    /// Loads `data` into this single-machine plugin as `instance` (the picker's choice):
    /// the instance is kept for the restores, which re-filter the same way.
    pub fn load_song_single(
        &self,
        data: Vec<u8>,
        instance: crate::single::Single,
    ) -> Result<Vec<(String, i32)>, String> {
        self.main().instance = Some(instance);
        self.shared
            .set_single_channel(single_channel_of(self.kind(), Some(instance)));
        self.shared
            .set_single_module(single_module_of(self.kind(), Some(instance)));
        self.load_song(data)
    }

    /// The instance the picker chose for the loaded song (`None`: not picked, or a new song).
    pub fn instance(&self) -> Option<crate::single::Single> {
        self.main().instance
    }

    /// Whether the editor that opens now plays the logo animation (task-219, docs/plugin.md
    /// section 5.1): once per instance, at its first editor open, and only if no state was
    /// ever loaded into it. Calling it counts as the editor starting the animation.
    pub fn take_intro(&self) -> bool {
        !self.intro_played.swap(true, Ordering::AcqRel) && !self.restored.load(Ordering::Acquire)
    }

    /// The song's revision: it changes at each load, File > New and state restore.
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    /// What the editor shows of the song (task-201), as the engine would hold it with the
    /// parameter values `values`: a snapshot of a throwaway engine built from the document
    /// (one stopped 64-frame call, which is not heard) and the four pattern arrays. The
    /// editor opened before an activation, or after a load or a restore whose engine the host
    /// has not run yet, shows the song this way.
    pub fn view(&self, values: &[i32; COUNT]) -> (orb_player::Snapshot, [Vec<u8>; 4]) {
        let mut m = self.main();
        let samples = m.samples();
        let mut doc = m.doc.clone();
        // the throwaway engine shows the song the plugin loads: filtered, for a single
        doc.song = engine_song_of(m.kind, m.instance, &doc.song);
        let single = single_engine_of(m.kind, m.instance);
        drop(m);
        let (mut player, mut audio) =
            Player::with_call_frames_single(tables(), None, BLOCK, single);
        let e = match build(&player, &mut doc, &samples, Some(values)) {
            Ok(e) => e,
            Err(_) => {
                doc.song = None;
                doc.patterns = Default::default();
                build(&player, &mut doc, &samples, Some(values)).expect("a new song builds")
            }
        };
        assert!(player.send(Command::Load(e)).is_ok(), "an empty queue");
        audio.drain();
        audio.render_call();
        let snapshot = *audio.last_snapshot();
        drop(audio);
        player.collect_garbage();
        (snapshot, doc.patterns)
    }

    /// The preview player's commands (the mod's startup sound: `Command::Preview`,
    /// `Command::PreviewStop`); others are refused.
    pub fn preview(&self, c: Command) -> Result<(), String> {
        if !matches!(c, Command::Preview(_) | Command::PreviewStop) {
            return Err("not a preview command".into());
        }
        self.main().send(c)
    }

    /// The last error of a build from the state, once (the editor shows it).
    pub fn take_error(&self) -> Option<String> {
        self.main().last_error.take()
    }

    /// A load error from the editor (the picker's choice failed): the editor shows it at
    /// the next refresh, as a build error.
    pub fn fail_load(&self, e: String) {
        self.main().last_error = Some(e);
    }

    /// The instance's kit (the built-in kit or the embedded mod).
    pub fn kit(&self) -> Kit {
        self.main().doc.kit.clone()
    }

    /// The per-machine kits: index 0 the 808, 1 the 909 (the single
    /// kit on both when no divergent assignment was made).
    pub fn kits(&self) -> [Kit; 2] {
        let m = self.main();
        [
            m.doc.kit.clone(),
            m.doc.kit909.clone().unwrap_or_else(|| m.doc.kit.clone()),
        ]
    }

    /// The song file as loaded (`None`: a new song).
    pub fn song(&self) -> Option<Vec<u8>> {
        self.main().doc.song.clone()
    }

    /// The four pattern arrays as the engine holds them (303-1, 303-2, 808, 909; 32 patterns
    /// each), as edited: the drag-out's and the Converter's source.
    pub fn patterns(&self) -> [Vec<u8>; 4] {
        self.main().doc.patterns.clone()
    }

    /// Whether the live MIDI output ("Enviar notas p/ faixa") is on (default off).
    pub fn midi_out(&self) -> bool {
        self.shared.midi_out()
    }

    /// Turns the live MIDI output on or off; on, the process side sends the song's notes
    /// to the DAW while it plays. The flag is runtime only, never saved: a restore
    /// starts with the output off.
    pub fn set_midi_out(&self, on: bool) {
        self.shared.set_midi_out(on);
        if on {
            self.send_live_tracks();
        }
    }

    /// The live MIDI output's tracks, from the file export's tracks
    /// (`clip::full_tracks`): the same notes, channels and timing as the "Converter
    /// para MIDI" file, only the instrument tracks (no conductor, no Master, no
    /// sampler track). The song mode is the plugin's current mode (Song or not), so the
    /// tracks match what the engine plays. A new song with no .rbs, or a song that does
    /// not parse, is an error — the same limitation as the Converter.
    pub fn build_live_tracks(&self) -> Result<LiveTracks, String> {
        let Some(bytes) = self.song() else {
            return Err("no song loaded".into());
        };
        // as the Converter: a ReBirth 1.x song has no .rbs to walk, so the engine song
        // it loads as stands in (`clip::song_of_1x`)
        let mut song = match rbs::Song::parse(&bytes) {
            Ok(s) => s,
            Err(e) => {
                if rbs::rb1x::is_1x(&bytes) {
                    let s1x = rbs::rb1x::Song1x::parse(&bytes)
                        .map_err(|e| format!("not a valid ReBirth 1.x song: {e}"))?;
                    let engine = orb_engine::load::convert_1x(&s1x)
                        .map_err(|e| format!("cannot load the song: {e}"))?;
                    crate::clip::song_of_1x(&engine, &s1x)
                } else {
                    return Err(format!("not a valid .rbs song: {e}"));
                }
            }
        };
        let song_mode = self.mode() == Mode::Song;
        song.glob.song_mode = u8::from(song_mode);
        let patterns = self.patterns();
        // the single-machine plugin sends its own machine's track; the rack sends the
        // whole song's four instrument tracks
        let only = self
            .kind()
            .and_then(|k| crate::single::focus_row_or_default(k, self.instance()));
        let f = crate::clip::FullSong {
            song: &song,
            patterns: &patterns,
            remote_channel: self.remote_channel(),
            only,
        };
        let (tracks, length) = crate::clip::full_tracks(&f);
        let mut live = Vec::new();
        // the instrument tracks and the Master (the conductor is index 0, the sampler
        // 5 has no notes): the live output sends the export's notes, including the
        // Master's toggle notes on the remote channel, so it is the export live. A
        // single sends its own machine's track and the Master, as the export does
        // (`clip::full_song` keeps the conductor, the machine and the Master).
        for (i, t) in tracks.iter().enumerate().skip(1) {
            if i == 5 {
                continue;
            }
            if only.is_some_and(|row| i != row + 1 && i != tracks.len() - 1) {
                continue;
            }
            live.push(LiveTrack {
                channel: t.channel,
                notes: t
                    .notes
                    .iter()
                    .map(|n| LiveNote {
                        start: n.start,
                        end: n.end,
                        key: n.key,
                        velocity: n.velocity,
                    })
                    .collect(),
            });
        }
        Ok(LiveTracks {
            tracks: live,
            length,
            song_mode,
        })
    }

    /// Sends the live MIDI output's tracks to the process side; on a build error it
    /// sends empty tracks, so the process side sends nothing, and keeps the error
    /// (and the prepared note count) for the editor's status line, so the silence
    /// has a visible reason. A full queue drops the send; the next rebuild retries
    /// (the editor rebuilds every frame while it is open).
    pub fn send_live_tracks(&self) {
        let song_mode = self.mode() == Mode::Song;
        let (tracks, notes, error) = match self.build_live_tracks() {
            Ok(tracks) => {
                let notes = tracks.tracks.iter().map(|t| t.notes.len()).sum();
                (tracks, notes, None)
            }
            Err(e) => (
                LiveTracks {
                    tracks: Vec::new(),
                    length: 0,
                    song_mode,
                },
                0,
                Some(e),
            ),
        };
        {
            let mut m = self.main();
            m.midi_out_notes = notes;
            m.midi_out_error = error;
        }
        let _ = self.main().send(Command::LiveTracks(Box::new(tracks)));
    }

    /// The live MIDI output's status for the editor, when it is on (`None`: off, so
    /// the status line shows nothing of it).
    pub fn midi_out_status(&self) -> Option<MidiOutStatus> {
        if !self.midi_out() {
            return None;
        }
        let (notes, error) = {
            let m = self.main();
            (m.midi_out_notes, m.midi_out_error.clone())
        };
        Some(MidiOutStatus {
            notes,
            error,
            dropped: self.shared.midi_out_dropped(),
            host_playing: self.shared.host_playing(),
            previewing: self.previewing(),
        })
    }

    /// Panics the process guard contained so far: above 0 the instance is
    /// silenced until the host reactivates it (the editor's status line).
    pub fn process_faults(&self) -> u64 {
        self.shared.process_faults()
    }

    /// Whether the instance is silenced by a contained panic until the host
    /// reactivates it (the editor's status line).
    pub fn process_faulted(&self) -> bool {
        self.shared.process_faulted()
    }

    /// Drops what the process side let go of (the editor calls it every frame).
    pub fn collect_garbage(&self) {
        if let Some(p) = &mut self.main().player {
            p.collect_garbage();
        }
    }

    fn bump(&self) {
        self.revision.fetch_add(1, Ordering::AcqRel);
    }

    /// The settings shared with the process side.
    pub fn shared(&self) -> &Arc<Shared> {
        &self.shared
    }

    /// Whether the Standard Mapping (Remote MIDI) is on (a fresh
    /// instance: on; a restored state: as saved).
    pub fn remote_enabled(&self) -> bool {
        self.main().doc.remote_enabled
    }

    /// Turns the Standard Mapping on or off, kept in the state; on, it listens on the remote
    /// channel (default MIDI channel 16).
    pub fn set_remote_enabled(&self, on: bool) {
        let mut m = self.main();
        m.doc.remote_enabled = on;
        self.shared.set_remote_enabled(on);
    }

    /// The Standard Mapping's channel (0-based; default 15, MIDI channel 16).
    pub fn remote_channel(&self) -> u8 {
        self.main().doc.remote_channel
    }

    /// Sets the Standard Mapping's channel (0-based), kept in the state. A pattern section's
    /// channel (0..=3, MIDI channels 1..4) is refused: its notes select patterns.
    pub fn set_remote_channel(&self, c: u8) -> Result<(), String> {
        check_remote_channel(c)?;
        let mut m = self.main();
        m.doc.remote_channel = c;
        self.shared.set_remote_channel(c);
        Ok(())
    }

    /// Options > MIDI ao vivo, kept in the state.
    pub fn live_settings(&self) -> LiveSettings {
        self.main().doc.live
    }

    /// Options > Controladora: the chosen map, kept in the state.
    pub fn controller(&self) -> Option<ControllerChoice> {
        self.main().doc.controller.clone()
    }

    /// Choose (or clear) the controller map: compiled here, on the
    /// editor/main thread, never on the audio thread.
    pub fn set_controller(&self, choice: Option<ControllerChoice>) {
        let compiled = choice.as_ref().and_then(|c| {
            orb_controllers::ControllerMap::from_json(&c.json)
                .ok()
                .map(|m| orb_controllers::compiled::CompiledMap::compile(&m))
        });
        let mut m = self.main();
        m.doc.controller = choice;
        self.shared.set_controller_map(compiled);
    }

    pub fn set_controller_capture(&self, on: bool) {
        self.shared.capture_armed.store(on, Ordering::Relaxed);
        if !on {
            self.shared.captured.clear();
        }
    }

    pub fn take_controller_captured(&self) -> Vec<[u8; 3]> {
        self.shared.captured.drain()
    }

    /// Sets the live-playing settings; the process side takes them at once.
    pub fn set_live_settings(&self, live: LiveSettings) {
        let live = live.sanitized();
        let mut m = self.main();
        m.doc.live = live;
        self.shared.set_live(&live);
    }

    /// The focused section row (the editor, every frame), for the omni
    /// keyboard. Not saved: it is the panel's focus, not a setting.
    pub fn set_focused_section(&self, row: usize) {
        self.shared.set_focus_section(row.min(4) as u8);
    }

    /// The keyboard hint as (sequence, code); code 0 is none.
    pub fn keyboard_hint(&self) -> (u64, u8) {
        self.shared.keyboard_hint()
    }

    /// The mode (default Song Mode), kept in the state.
    pub fn mode(&self) -> Mode {
        self.main().doc.mode
    }

    /// Options > Output Routing (task-300), kept in the state.
    pub fn routing(&self) -> OutputRouting {
        self.main().doc.routing
    }

    /// Sets the output routing (File > Open and File > New keep it); the process side takes it
    /// at its next engine block.
    pub fn set_routing(&self, r: OutputRouting) {
        let mut m = self.main();
        m.doc.routing = r;
        self.shared.set_routing(&r);
    }

    /// Sets the mode (the panel's mode selector; File > Open and File > New keep it, task-228);
    /// the process side takes it at its next engine block. The editor also gestures the
    /// `mode` parameter, so the host's value follows the selector.
    pub fn set_mode(&self, mode: Mode) {
        let mut m = self.main();
        m.doc.mode = mode;
        self.shared.set_mode(mode);
        self.shared.clear_keyboard_hint();
    }

    /// Arms a MIDI Learn for parameter `i` ([`SPECS`] order): the next
    /// CC the process side sees is captured for it (`crate::learn`).
    pub fn learn_arm(&self, i: usize) {
        self.shared.learn.arm(i);
    }

    /// Disarms a MIDI Learn without capturing.
    pub fn learn_disarm(&self) {
        self.shared.learn.disarm();
    }

    /// The parameter a learn is armed for, if any.
    pub fn learn_armed(&self) -> Option<usize> {
        self.shared.learn.armed()
    }

    /// What parameter `i` is bound to, as (channel 0-based, CC).
    pub fn learn_bound(&self, i: usize) -> Option<(u8, u8)> {
        self.shared.learn.bound(i)
    }

    /// Removes parameter `i`'s binding, kept in the state.
    pub fn learn_clear(&self, i: usize) {
        self.shared.learn.clear(i);
        self.learn_persist();
    }

    /// Removes every binding, kept in the state.
    pub fn learn_clear_all(&self) {
        self.shared.learn.clear_all();
        self.learn_persist();
    }

    /// The learn map as bindings, for the menu's count.
    pub fn learn_bindings(&self) -> Vec<crate::learn::Binding> {
        self.shared.learn.bindings()
    }

    /// The last capture as (sequence, channel, CC, parameter index);
    /// the editor watches the sequence, persists and reports.
    pub fn learn_captured(&self) -> Option<(u64, u8, u8, usize)> {
        self.shared.learn.captured()
    }

    /// Writes the shared learn map into the document, so the state
    /// saves it (after a capture or a clear).
    pub fn learn_persist(&self) {
        self.main().doc.learn = self.shared.learn.bindings();
    }

    /// Whether the preview runs (the panel's Play, task-217). Not saved: a restore ends it.
    pub fn previewing(&self) -> bool {
        self.shared.previewing()
    }

    /// The panel's Play (`true`) and Stop (`false`): enters or leaves the preview. The first
    /// entry makes the preview set from the parameters' values; later entries restore it. The
    /// process side takes the change at its next engine block: entering, it plays the preview
    /// set free-running; leaving, it returns to the parameters' values.
    pub fn set_preview(&self, on: bool) {
        if on {
            let values = self.values();
            let mut m = self.main();
            let set = m.doc.preview.get_or_insert_with(|| preview_set(&values));
            self.shared
                .set_preview_values(&preview_values(set, &values));
        }
        self.shared.set_previewing(on);
    }

    /// A control the panel changed during the preview: parameter `i` ([`SPECS`] order) of the
    /// preview set becomes `v` (clamped to its range). The host sees nothing of it. Refused
    /// when the preview does not run.
    pub fn set_preview_value(&self, i: usize, v: i32) -> Result<(), String> {
        if !self.previewing() {
            return Err("the preview does not run".into());
        }
        let s = SPECS.get(i).ok_or("no such parameter")?;
        let v = v.clamp(s.min as i32, s.max as i32);
        let values = self.values();
        let mut m = self.main();
        let set = m.doc.preview.get_or_insert_with(|| preview_set(&values));
        set.insert(params::id(s.target), v);
        self.shared.preview_values[i].store(v, Ordering::Relaxed);
        Ok(())
    }

    /// The preview set's values ([`SPECS`] order; a parameter it lacks takes its value), or
    /// `None` before the first preview.
    pub fn preview_values(&self) -> Option<[i32; COUNT]> {
        let values = self.values();
        let m = self.main();
        m.doc.preview.as_ref().map(|s| preview_values(s, &values))
    }

    /// The values the panel and the engine play: the preview set's while the preview runs,
    /// else the parameters'.
    pub fn panel_values(&self) -> [i32; COUNT] {
        if self.previewing() {
            std::array::from_fn(|i| self.shared.preview_value(i))
        } else {
            self.values()
        }
    }

    /// The player's snapshot after the last engine block (`None` before the first activation):
    /// the engine's state, the Sync LED ([`orb_player::Snapshot::host_sync`]) and the MIDI
    /// activity ([`orb_player::Snapshot::midi_in`]).
    pub fn snapshot(&self) -> Option<orb_player::Snapshot> {
        self.main().player.as_mut().map(|p| *p.snapshot())
    }

    /// The panel's pattern button of section `row` (0..=3): the pattern controller's message
    /// to the engine, which plays it from the next bar line, as the original's panel does. For
    /// the editor when the pattern parameter already holds `pattern` (a host note selected
    /// another since), so that the host sees no change; otherwise the editor sets the
    /// parameter.
    pub fn select_pattern(&self, row: usize, pattern: u8) -> Result<(), String> {
        let device = *ROWS.get(row).ok_or("no such pattern section")?;
        if pattern > 31 {
            return Err("no such pattern".into());
        }
        self.main().send(Command::DeviceParam {
            device,
            ctrl: 1,
            value: pattern,
        })
    }

    /// Every parameter's current value, in [`SPECS`] order (atomics only): the integers, a
    /// continuous parameter's rounded ([`HostParam::value`]); the one the user drags is at
    /// the drag's value, whatever the host plays into it ([`crate::gesture::Held`]).
    pub fn values(&self) -> [i32; COUNT] {
        let mut v = [0; COUNT];
        for (x, p) in v.iter_mut().zip(&self.params) {
            *x = p.value();
        }
        self.held.apply(&mut v);
        v
    }

    /// The parameter at index `i` of [`SPECS`].
    pub fn param_at(&self, i: usize) -> &HostParam {
        &self.params[i]
    }

    /// The parameter of `id`.
    pub fn param(&self, id: &str) -> Option<&HostParam> {
        self.ids
            .iter()
            .position(|i| i == id)
            .map(|i| &self.params[i])
    }

    /// The parameters' ids in [`SPECS`] order.
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// The main-thread state. Never taken by `process`.
    pub fn main(&self) -> MutexGuard<'_, Main> {
        self.main.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The process side's player half for a new activation (see [`Main::activate`]).
    pub fn activate(&self) -> Audio {
        let values = self.values();
        let audio = self.main().activate(&values);
        // the live MIDI output, when it is on: the process side needs the tracks from
        // the first block (the editor's fingerprint rebuild only runs while the editor
        // is open)
        if self.midi_out() {
            self.send_live_tracks();
        }
        audio
    }

    /// File > Open: makes `data` (an `.rbs` or a ReBirth 1.x song) the instance's song, with its
    /// own patterns and controls and the instance's mod. The song is sent to the engine (it
    /// plays at once when the mode is Play); the controls are the song's from then on, and the
    /// caller sets the parameters to the values returned (parameter id, value) through the
    /// host, so that the host and the state follow (the mode is not among them).
    pub fn load_song(&self, data: Vec<u8>) -> Result<Vec<(String, i32)>, String> {
        self.load(Some(data))
    }

    /// File > New: an empty song, as [`OrbParams::load_song`].
    pub fn new_song(&self) -> Result<Vec<(String, i32)>, String> {
        self.load(None)
    }

    fn load(&self, song: Option<Vec<u8>>) -> Result<Vec<(String, i32)>, String> {
        let mut m = self.main();
        if song.is_none() && m.kind.is_some() {
            // File > New keeps the picked instance (303-2 stays 303-2), or
            // defaults to the kind's first: the template is filtered to it
            // and channel 1 keeps playing it
            m.instance = m.instance.or(Some(crate::single::Single::Fixed(0)));
            self.shared
                .set_single_channel(single_channel_of(m.kind, m.instance));
            self.shared
                .set_single_module(single_module_of(m.kind, m.instance));
        }
        let (e, doc) = m.build_song(song)?;
        let mut values = values_of(&e);
        // the song's own Studio values (its sampler, dedicated racks,
        // bitcrusher and mastering suite, from its chunks) and its
        // mode: the engine of a load holds no Studio yet, so values_of
        // read the defaults for them; the caller sets the host
        // parameters to the returned values, syncing the host from
        // the chunk
        if let (Some(settings), _) = studio_of_doc(&doc, m.kind) {
            studio_values(&settings, &mut values);
        }
        for (s, x) in SPECS.iter().zip(values.iter_mut()) {
            if s.target == params::Target::Mode {
                *x = doc.mode.param_value();
            }
        }
        m.send(Command::Load(e))?;
        let mut doc = doc;
        // the old song's preview set is not this song's: the next preview starts from the new
        // song's values, and a running preview plays them now
        if self.previewing() {
            doc.preview = Some(preview_set(&values));
            self.shared.set_preview_values(&values);
        }
        m.doc = doc;
        m.send_studio(Some(&values));
        drop(m);
        self.bump();
        Ok(self.ids.iter().cloned().zip(values).collect())
    }

    /// The Mods menu: the instance's drum machines take the mod `rbm` (recrypted; `None` or the
    /// standard mod: the built-in kit), as song msg 19 does; the mod is embedded in the state
    /// unless it is the built-in kit.
    pub fn set_mod(&self, rbm: Option<Vec<u8>>) -> Result<(), String> {
        orb_ui::drum_kit_mastering::ensure_index();
        let (kit, samples) = match rbm {
            None => (Kit::Standard, rbm::standard::builtin_samples()),
            Some(b) => load_kit(b)?,
        };
        // kit tratado por voz também no host (Elton, 15/12)
        let samples = match kit.name() {
            Some(name) => {
                let s = orb_ui::drum_kit_mastering::treated(&samples, name, 0);
                orb_ui::drum_kit_mastering::treated(&s, name, 1)
            }
            None => samples,
        };
        let mut m = self.main();
        if let Some(p) = &mut m.player {
            p.set_mod(samples.clone())
                .map_err(|_| "the plugin's command queue is full".to_string())?;
        }
        m.doc.kit = kit;
        m.doc.kit909 = None;
        m.samples = Some(samples);
        Ok(())
    }

    /// The 808/909 kit bars' assignment (Elton, 14/12): a mod per
    /// machine (`None` the built-in kit), composed into one sample
    /// set; both mods embed in the state, so a project reopens
    /// exactly. Patterns and parameters are untouched.
    pub fn set_drum_kits(
        &self,
        rbm808: Option<Vec<u8>>,
        rbm909: Option<Vec<u8>>,
    ) -> Result<(), String> {
        let load = |rbm: Option<Vec<u8>>| match rbm {
            None => Ok((Kit::Standard, rbm::standard::builtin_samples())),
            Some(b) => load_kit(b),
        };
        orb_ui::drum_kit_mastering::ensure_index();
        let (kit808, a) = load(rbm808)?;
        let (kit909, b) = load(rbm909)?;
        // tratado por voz por máquina, como no editor (Elton, 15/12)
        let treat = |kit: &Kit, s: &Arc<SampleSet>, machine: usize| match kit.name() {
            Some(name) => orb_ui::drum_kit_mastering::treated(s, name, machine),
            None => s.clone(),
        };
        let a = treat(&kit808, &a, 0);
        let samples = if kit808 == kit909 {
            treat(&kit909, &a, 1)
        } else {
            Arc::new(SampleSet::composed(&a, &treat(&kit909, &b, 1)))
        };
        let mut m = self.main();
        if let Some(p) = &mut m.player {
            p.set_mod(samples.clone())
                .map_err(|_| "the plugin's command queue is full".to_string())?;
        }
        m.doc.kit = kit808;
        m.doc.kit909 = Some(kit909);
        m.samples = Some(samples);
        Ok(())
    }

    /// The assignment with sample packs (Elton, 18/12): each
    /// machine's kit (mod bytes, pack slots or Standard) composed
    /// and treated by voice; both embed in the state, so the
    /// project reopens exactly, offline.
    pub fn set_drum_kit_assignments(&self, kits: [Kit; 2]) -> Result<(), String> {
        orb_ui::drum_kit_mastering::ensure_index();
        // nome/sha do mod vêm do INFO (o editor pode mandar vazio)
        let mut kits = kits;
        for kit in kits.iter_mut() {
            if let Kit::Mod { bytes, .. } = kit {
                *kit = load_kit(bytes.as_ref().clone())?.0;
            }
        }
        let builtin = rbm::standard::builtin_samples();
        let mut halves: [Option<Arc<SampleSet>>; 2] = [None, None];
        for (m, kit) in kits.iter().enumerate() {
            let raw = match kit {
                Kit::Standard => builtin.clone(),
                Kit::Mod { bytes, .. } => load_kit(bytes.as_ref().clone())?.1,
                Kit::Pack { slots, .. } => {
                    let raw: Vec<(String, Vec<u8>)> = slots
                        .iter()
                        .map(|(slot, b)| (slot.clone(), b.as_ref().clone()))
                        .collect();
                    orb_ui::drum_kit_pack::composed_from_bytes(&builtin, m, &raw)?
                }
            };
            halves[m] = Some(match kit.name() {
                Some(name) => orb_ui::drum_kit_mastering::treated(&raw, name, m),
                None => raw,
            });
        }
        let samples = Arc::new(SampleSet::composed(
            halves[0].as_ref().unwrap(),
            halves[1].as_ref().unwrap(),
        ));
        let [kit808, kit909] = kits;
        let mut m = self.main();
        if let Some(p) = &mut m.player {
            p.set_mod(samples.clone())
                .map_err(|_| "the plugin's command queue is full".to_string())?;
        }
        m.doc.kit = kit808;
        m.doc.kit909 = Some(kit909);
        m.samples = Some(samples);
        Ok(())
    }

    /// A pattern edit of the editor (`Command::PatternField`, `PatternHeader`, `Pattern`,
    /// `StepField`, `Step`): sent to the engine and kept in the document. Other commands are
    /// refused: the controls are parameters.
    pub fn edit(&self, c: Command) -> Result<(), String> {
        let mut m = self.main();
        if !mirror(&mut m.doc.patterns, &c) {
            return Err("not a pattern edit".into());
        }
        m.send(c)
    }

    /// A pattern the engine plays but the song does not hold (the drum randomizer's
    /// overlay): to the engine only, never into the document, so a state the host saves
    /// keeps the base. False when there is no engine yet or its queue is full.
    pub fn send_unsaved(&self, c: Command) -> bool {
        let mut m = self.main();
        m.player.is_some() && m.send(c).is_ok()
    }

    /// The Vintage sound model (song msg 35 id 21).
    pub fn set_vintage(&self, on: bool) -> Result<(), String> {
        let mut m = self.main();
        m.send(Command::Vintage(on))?;
        m.doc.vintage = Some(on);
        Ok(())
    }

    pub fn set_dw303(&self, on: bool) -> Result<(), String> {
        let mut m = self.main();
        m.send(Command::Dw303(on))?;
        m.doc.dw303 = on;
        Ok(())
    }

    pub fn set_dw_sub303(&self, on: bool) -> Result<(), String> {
        let mut m = self.main();
        m.send(Command::DwSub303(on))?;
        m.doc.dw_sub303 = on;
        Ok(())
    }

    /// The editor's size as the state keeps it.
    pub fn editor_size(&self) -> Option<(u32, u32)> {
        self.main().doc.editor_size
    }

    pub fn set_editor_size(&self, size: (u32, u32)) {
        self.main().doc.editor_size = Some(size);
    }
}

/// Applies a pattern edit to the document's pattern arrays as the engine applies it
/// (`orb_engine::frame::edit`); false for a command that is not one. An address past the
/// array is dropped, as the engine drops it.
fn mirror(patterns: &mut [Vec<u8>; 4], c: &Command) -> bool {
    let (device, at, bytes): (Device, usize, &[u8]) = match c {
        Command::PatternField {
            device,
            field,
            value,
            ..
        } => {
            if *field > 1 {
                return true;
            }
            (*device, *field as usize, std::slice::from_ref(value))
        }
        Command::PatternHeader { device, header, .. } => (*device, 0, &header[..]),
        Command::Pattern { device, bytes, .. } => (*device, 0, &bytes[..]),
        Command::StepField {
            device,
            step,
            field,
            value,
            ..
        } => {
            let Some(s) = PatternShape::of(*device) else {
                return false;
            };
            if matches!(device, Device::Tb303_1 | Device::Tb303_2) && *field > 5 {
                return true;
            }
            (
                *device,
                2 + s.step * *step as usize + *field as usize,
                std::slice::from_ref(value),
            )
        }
        Command::Step {
            device,
            step,
            bytes,
            ..
        } => {
            let Some(s) = PatternShape::of(*device) else {
                return false;
            };
            (*device, 2 + s.step * *step as usize, &bytes[..s.step])
        }
        _ => return false,
    };
    let pattern = match c {
        Command::PatternField { pattern, .. }
        | Command::PatternHeader { pattern, .. }
        | Command::Pattern { pattern, .. }
        | Command::StepField { pattern, .. }
        | Command::Step { pattern, .. } => *pattern as usize,
        _ => unreachable!(),
    };
    let Some(r) = ROWS.iter().position(|&d| d == device) else {
        return false;
    };
    let start = pattern_len(r) * pattern + at;
    if let Some(dst) = patterns[r].get_mut(start..start + bytes.len()) {
        dst.copy_from_slice(bytes);
    }
    true
}

unsafe impl Params for OrbParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.params
            .iter()
            .zip(&self.ids)
            .zip(&SPECS)
            .map(|((p, id), s)| (id.clone(), p.as_ptr(), params::group(s.target).to_string()))
            .collect()
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        // a panic saving the state must not abort the DAW either: the host
        // gets an empty document instead (the parameters still save)
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.serialize_document()))
            .unwrap_or_default()
    }

    /// A state restore: nice-plug has set the parameters already; the document is replaced and,
    /// when the instance runs, its engine rebuilt and sent. A panic restoring a
    /// malformed state is contained here instead of unwinding through the
    /// host's `extern "C"` setState and aborting the DAW: the fault is counted
    /// and the editor shows the error.
    fn deserialize_fields(&self, serialized: &BTreeMap<String, String>) {
        let restored = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.restore_fields(serialized)
        }));
        if restored.is_err() {
            self.shared.note_process_fault();
            self.main().last_error =
                Some("the saved state could not be restored; the plugin was kept safe".into());
        }
    }
}

impl OrbParams {
    /// [`Params::serialize_fields`]'s body, under its crash guard.
    fn serialize_document(&self) -> BTreeMap<String, String> {
        // the saved document follows the process side: the mode
        // automation last set and the learn map as captured, so a
        // restore brings back what was playing
        let mut doc = self.main().doc.clone();
        doc.single_instance = self.main().instance;
        doc.mode = self.shared.mode();
        doc.learn = self.shared.learn.bindings();
        let mut m = BTreeMap::new();
        m.insert(STATE_KEY.to_string(), doc.to_json());
        m
    }

    /// [`Params::deserialize_fields`]'s body, under its crash guard.
    fn restore_fields(&self, serialized: &BTreeMap<String, String>) {
        self.restored.store(true, Ordering::Release);
        let values = self.values();
        let mut m = self.main();
        match serialized.get(STATE_KEY).map(|j| Doc::from_json(j)) {
            Some(Ok(mut doc)) => {
                // a remote channel that is a section's falls back to the default; the song,
                // the patterns and the controls are kept
                if let Err(e) = check_remote_channel(doc.remote_channel) {
                    m.last_error = Some(format!("the saved state: {e}; channel 16 is used"));
                    doc.remote_channel = DEFAULT_REMOTE_CHANNEL;
                }
                m.doc = doc;
            }
            Some(Err(e)) => {
                m.last_error = Some(format!("the saved state: {e}"));
                m.doc = Doc::default();
                if m.kind.is_some() {
                    m.doc.mode = Mode::Note;
                    m.doc.live.omni_focus = true;
                }
            }
            None => {
                m.doc = Doc::new_song();
                if m.kind.is_some() {
                    m.doc.mode = Mode::Note;
                    m.doc.live.omni_focus = true;
                }
            }
        }
        // the single's picked instance comes back with the state, so the
        // restore re-filters to the same machine (303-2 stays 303-2); an old
        // state has no pick and loads as before
        m.instance = if m.kind.is_some() {
            m.doc.single_instance
        } else {
            None
        };
        self.shared
            .set_single_channel(single_channel_of(m.kind, m.instance));
        self.shared
            .set_single_module(single_module_of(m.kind, m.instance));
        self.shared.set_remote_enabled(m.doc.remote_enabled);
        self.shared.set_remote_channel(m.doc.remote_channel);
        self.shared.set_mode(m.doc.mode);
        self.shared.set_routing(&m.doc.routing);
        self.shared.set_live(&m.doc.live);
        self.shared.learn.load(&m.doc.learn);
        self.shared.learn.disarm();
        {
            let compiled = m.doc.controller.as_ref().and_then(|c| {
                orb_controllers::ControllerMap::from_json(&c.json)
                    .ok()
                    .map(|map| orb_controllers::compiled::CompiledMap::compile(&map))
            });
            self.shared.set_controller_map(compiled);
        }
        self.shared.clear_keyboard_hint();
        // the preview is not saved: a restore ends it, the restored state plays as saved
        self.shared.set_previewing(false);
        if let Some(set) = &m.doc.preview {
            self.shared
                .set_preview_values(&preview_values(set, &values));
        }
        m.reload(&values);
        drop(m);
        self.bump();
        // a restore rebuilds the live MIDI output's tracks when it is on (the editor
        // may be closed, so its fingerprint rebuild does not run)
        if self.midi_out() {
            self.send_live_tracks();
        }
    }
}

/// The process side for a host rate, after [`OrbParams::activate`].
pub fn core(params: &OrbParams, rate: u32) -> crate::core::Core {
    let audio = params.activate();
    crate::core::Core::new(audio, rate, &params.values(), params.shared.clone())
}

/// Sets a parameter's value as the host would (for tests: nice-plug sets it so before a call).
///
/// # Safety
/// Not concurrently with the host setting it.
pub unsafe fn set_param(p: &HostParam, v: i32) {
    unsafe { set_normalized(p, p.preview_normalized(v)) }
}

/// Sets a parameter's normalized value as the host would (for tests: any value of a host's
/// automation, a continuous parameter's between the integers too).
///
/// # Safety
/// Not concurrently with the host setting it.
pub unsafe fn set_normalized(p: &HostParam, normalized: f32) {
    unsafe {
        p.as_ptr()._internal_set_normalized_value(normalized);
    }
}

/// A plugin state's parameter values as the released build (v2026.1118.0919) saved them: every
/// parameter an `IntParam`, `{"i32": v}`. nice-plug restores only an `F32` into a `FloatParam`
/// (`wrapper/state.rs` `deserialize_object`), so a continuous parameter's `I32` becomes the
/// `F32` of the same value before the restore ([`crate::OrbPlugin`]'s `filter_state`; task-275).
/// A value that is neither is left to nice-plug.
///
/// A state saved before the Master Rack parameters existed (417
/// parameters, no `mr*`) is seeded with the saved song's `MRCK`
/// chunk's rack, so the restore's overlay lays the chunk's own
/// values back over it instead of the parameters' defaults erasing
/// the saved rack. A state that carries `mr*` (even at the defaults,
/// the rack switched off on purpose) is left alone.
pub fn migrate_state(state: &mut PluginState) {
    for s in SPECS.iter().filter(|s| s.continuous()) {
        if let Some(v) = state.params.get_mut(&params::id(s.target))
            && let ParamValue::I32(i) = *v
        {
            *v = ParamValue::F32(i as f32);
        }
    }
    let missing: Vec<&Spec> = SPECS
        .iter()
        .filter(|s| {
            matches!(s.target, params::Target::MasterRack(_))
                && !state.params.contains_key(&params::id(s.target))
        })
        .collect();
    if missing.is_empty() {
        return;
    }
    let Some(rack) = state
        .fields
        .get(STATE_KEY)
        .and_then(|j| Doc::from_json(j).ok())
        .and_then(|doc| doc.song)
        .and_then(|bytes| rbs::Song::parse(&bytes).ok())
        .map(|song| orb_ui::document::master_rack_of(song.mrck.as_ref()))
    else {
        return;
    };
    for s in missing {
        let params::Target::MasterRack(p) = s.target else {
            unreachable!("filtered to the rack");
        };
        let v = params::value_of(s, orb_engine::master_rack::master_rack_param_byte(&rack, p));
        state.params.insert(
            params::id(s.target),
            if s.continuous() {
                ParamValue::F32(v as f32)
            } else {
                ParamValue::I32(v)
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{Doc, Kit, LiveSettings, LiveTarget, Mode, OrbParams};

    /// The sampler does not leak into a single that is not the sampler: its
    /// patterns and waves stay out of the Studio settings; the sampler
    /// single and the rack keep them, and a new song's default kit likewise.
    #[test]
    fn the_sampler_does_not_leak_into_other_singles() {
        use super::studio_of_doc;
        use crate::single::Kind;

        let mut song = rbs::Song::empty();
        song.smpl = Some(rbs::Smpl {
            patterns: [7; 32 * 194],
            params: [0; 33],
            lanes: [const { None }; 11],
            ext: std::array::from_fn(|_| rbs::SmplPatternExt::default()),
            song: Vec::new(),
            kit: String::new(),
            alt: Default::default(),
        });
        let doc = Doc {
            song: Some(song.write().expect("the song writes")),
            ..Default::default()
        };
        for kind in [Some(Kind::Tb303), Some(Kind::Tr808), Some(Kind::Tr909)] {
            let (settings, waves) = studio_of_doc(&doc, kind);
            let settings = settings.expect("settings");
            assert!(
                settings.sampler_patterns.iter().all(|b| *b == 0),
                "{kind:?} sampler patterns emptied"
            );
            assert!(waves.is_empty(), "{kind:?} no sampler waves");
        }
        for kind in [Some(Kind::Sampler), None] {
            let (settings, _) = studio_of_doc(&doc, kind);
            assert_eq!(settings.expect("settings").sampler_patterns[0], 7);
        }
        // a new song: the default kit only for the sampler single and the rack
        let new = Doc::default();
        assert!(studio_of_doc(&new, Some(Kind::Tr808)).1.is_empty());
        assert!(!studio_of_doc(&new, Some(Kind::Sampler)).1.is_empty());
        assert!(!studio_of_doc(&new, None).1.is_empty());
    }

    #[test]
    fn the_default_mode_is_song() {
        assert_eq!(Mode::default(), Mode::Song);
    }

    #[test]
    fn song_latch_and_gate_play_patterns_note_does_not() {
        assert!(Mode::Song.patterns());
        assert!(Mode::Latch.patterns());
        assert!(Mode::Gate.patterns());
        assert!(!Mode::Note.patterns());
    }

    #[test]
    fn the_mode_survives_its_byte() {
        for m in [Mode::Song, Mode::Latch, Mode::Gate, Mode::Note] {
            assert_eq!(Mode::from_u8(m.to_u8()), m, "{m:?}");
        }
        assert_eq!(Mode::from_u8(3), Mode::Song);
        // an unknown byte stops the song rather than playing it
        assert_eq!(Mode::from_u8(9), Mode::Note);
    }

    /// Song mode builds the engine in song mode (its arrangement and automations play);
    /// the other modes build it in pattern mode (the current pattern repeats).
    #[test]
    fn build_follows_the_modes_song_mode() {
        use orb_player::Player;

        use super::{Doc, build};
        use crate::instance::tables;

        let (player, _) = Player::new(tables(), None);
        let samples = rbm::standard::builtin_samples();
        let mut song = Doc {
            mode: Mode::Song,
            ..Default::default()
        };
        let e = build(&player, &mut song, &samples, None).expect("a song builds");
        assert_eq!(
            e.frame.seq.globals.song_mode, 1,
            "Song mode builds song mode"
        );
        let mut note = Doc {
            mode: Mode::Note,
            ..Default::default()
        };
        let e = build(&player, &mut note, &samples, None).expect("a song builds");
        assert_eq!(
            e.frame.seq.globals.song_mode, 0,
            "Note mode builds pattern mode"
        );
        let mut latch = Doc {
            mode: Mode::Latch,
            ..Default::default()
        };
        let e = build(&player, &mut latch, &samples, None).expect("a song builds");
        assert_eq!(
            e.frame.seq.globals.song_mode, 0,
            "Latch builds pattern mode"
        );
    }
    #[test]
    fn a_fresh_instance_has_remote_on_and_a_single_plays_notes_omni() {
        let rack = OrbParams::new();
        assert!(rack.remote_enabled());
        assert_eq!(rack.mode(), Mode::Song);
        assert!(!rack.live_settings().omni_focus);
        let single = OrbParams::new_single(crate::single::Kind::Tb303);
        assert!(single.remote_enabled());
        assert_eq!(single.mode(), Mode::Note);
        assert!(single.live_settings().omni_focus);
        assert!(single.shared().omni_focus());
    }

    #[test]
    fn an_old_state_loads_exactly_as_saved() {
        // a state of the released build: no live settings, remote off as
        // saved (absent meant off), Song mode
        let mut doc = Doc {
            remote_enabled: false,
            ..Doc::default()
        };
        let mut v: serde_json::Value = serde_json::from_str(&doc.to_json()).unwrap();
        let o = v.as_object_mut().unwrap();
        o.remove("live");
        o.remove("remote_enabled");
        o.remove("alt_samples");
        let back = Doc::from_json(&v.to_string()).unwrap();
        assert!(back.alt_samples.iter().all(|s| s.is_none()));
        assert!(!back.remote_enabled, "absent remote stays off");
        assert_eq!(back.mode, Mode::Song);
        assert_eq!(back.live, LiveSettings::default());
        // and the new settings round-trip
        doc.live = LiveSettings {
            continuous_velocity: true,
            omni_focus: true,
            transpose_latch: true,
            bend_range: 12,
            mod_target: LiveTarget::Resonance,
            aftertouch_target: LiveTarget::Accent,
        };
        // the alternate samples round-trip in the state too
        doc.alt_samples[0] = Some(orb_ui::model::SampleRef {
            name: "BD2.aif".into(),
            format: "aif".into(),
            bytes: std::sync::Arc::new(vec![1, 2, 3]),
        });
        let back = Doc::from_json(&doc.to_json()).unwrap();
        assert_eq!(back.live, doc.live);
        assert_eq!(back.alt_samples, doc.alt_samples);
    }

    #[test]
    fn a_pack_kit_round_trips_in_the_state_without_rbm() {
        // pack nas duas máquinas (slots crus embutidos): o projeto
        // reabre offline, sem .rbm e sem rede (Elton, 18/12)
        let doc = Doc {
            kit: Kit::Pack {
                name: "Pack 808".into(),
                slots: vec![("BD".into(), Arc::new(vec![1, 2, 3]))],
            },
            kit909: Some(Kit::Pack {
                name: "Pack 909".into(),
                slots: vec![("bd1".into(), Arc::new(vec![4, 5]))],
            }),
            ..Doc::default()
        };
        let back = Doc::from_json(&doc.to_json()).unwrap();
        assert_eq!(back.kit, doc.kit);
        assert_eq!(back.kit909, doc.kit909);
        // slot adulterado não entra: SHA-256 por slot
        let mut v: serde_json::Value = serde_json::from_str(&doc.to_json()).unwrap();
        v["mod"]["pack"][0]["data"] = serde_json::json!("AAAA");
        assert!(Doc::from_json(&v.to_string()).is_err());
    }
}
