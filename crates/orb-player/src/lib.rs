//! The real-time player (task-043): the engine of `orb-engine` rendered in an audio callback,
//! driven by commands from the UI thread.
//!
//! # Threads
//!
//! [`Player::new`] returns two halves:
//!
//! - [`Player`], the UI side: it builds songs ([`Player::load`]), sends [`Command`]s, drops what
//!   the callback hands back, and reads the [`Snapshot`] the callback publishes.
//! - [`Audio`], the callback side: [`Audio::render_i16`] and [`Audio::render_f32`] are the body of
//!   the audio callback at 44.1 kHz; [`output::start`] runs them in a cpal output stream (resampled
//!   when the device does not offer 44.1 kHz).
//!
//! The halves share nothing but three lock-free single-producer single-consumer channels, all
//! allocated up front: the command queue and the garbage queue (`rtrb`), and the snapshot
//! (`triple_buffer`). The callback takes no lock and does not allocate or free memory: every box
//! it lets go (a replaced song, a data block) goes back to the UI thread through the garbage
//! queue, and the engine's own state is lock-free ([`orb_engine::process`]). The
//! `no_alloc` test checks it with a counting allocator.
//!
//! # Timing, as the original
//!
//! The engine renders in calls of [`CALL_FRAMES`] = 1024 frames, the frames of one MME buffer of
//! the original (`docs/export_state.md` section 2.1), into a buffer the callback drains; the
//! commands queued so far are applied at the start of each call, before it renders, as
//! `SafeSoundCallback` drains the panel's messages before it renders (section 2.3). So a command
//! takes effect at the next 64-frame block after the 1024-frame call that is playing, and the
//! device's own buffer size does not change the engine's output. The original drains with a
//! time budget (at least one message per call); the player drains every queued command.
//!
//! A player made with [`Player::with_call_frames`] runs calls of another size: the plugin
//! (`orb-plugin`, task-197) runs 64-frame calls, one engine block each, through
//! [`Audio::drain`], [`Audio::apply_now`] and [`Audio::render_call`].
//!
//! # Songs
//!
//! A song is built on the UI thread ([`Player::build`]: the song constructor, then the load's
//! messages, [`orb_engine::frame::Engine::load`]), sharing the process globals of the songs
//! before it (the drum counters and the delay line, which the original keeps in the DLL), and
//! sent with [`Command::Load`]. The callback makes it current as top-level msg 53 does
//! (`sub_1001BDA4`, `docs/export_state.md` section 3): when the current song is stopped, slot 6
//! runs on the current song (which refills the shared delay line) and the new song becomes
//! current at once; when it plays, the new song is only pending (not rendered), and it becomes
//! current when it is played: msg 35 `{1,1}` on the pending song (`sub_1001BF50` →
//! `sub_1001BE74`) halts the old song, runs its slot 6, starts the new one and makes it
//! current. (The other path into `sub_1001BE74`, `sub_1001C524`, runs only on a MIDI Start
//! message, out of scope.) Every command addresses the newest song, current or pending, as the
//! original's panel addresses its own song.
//!
//! # Mods
//!
//! A song is built with the sample set of its mod. The Mods menu changes the mod of the open
//! song in place, as song msg 19 does (`docs/rbm.md` section 14): [`Player::set_mod`] sends
//! [`Command::Mod`], and the callback runs [`Engine::set_samples`] on the newest song: the 808's
//! and the 909's voices are silenced (slot 6) and their sample table replaced; the song keeps
//! playing from where it is, and nothing else changes. The old tables and the samples the
//! voices held come back to the UI thread in the command's own box.
//!
//! # The preview player
//!
//! The DLL mixes one mono sample after the song, its preview player (`docs/export_state.md`
//! section 8): the exe starts it with top-level msg 58 to play a mod's startup sound (slot 46,
//! `Startup.aif`) when a mod is opened and the logo is clicked, and msg 57 clears it.
//! [`Player::startup_sound`] sends [`Command::Preview`] with the startup sample of a sample set;
//! [`Command::PreviewStop`] is the clear. The callback mixes it into each call's int16 output
//! after the song ([`mix_preview`]), so it does not touch the engine's state.
//!
//! The panel's own device messages (task-055, `docs/song_load.md` section 4.10) have their
//! commands: the knobs and switches ([`Command::DeviceParam`], [`Command::MixerGlobal`],
//! [`Command::MixerChannel`]) and the pattern edits ([`Command::PatternField`],
//! [`Command::PatternHeader`], [`Command::Pattern`], [`Command::StepField`], [`Command::Step`]).
//!
//! # Recording
//!
//! [`Command::Record`] is the transport's Record button (song msg 35 `{2,v}`, task-057): in song
//! mode with record on, the panel's controller messages above record into the song's tracks
//! (the record hook, [`orb_engine::seq::Sequencer::record_hook`]), and the loop wrap, record off
//! and the song end merge the recording into them. The recorded events go into lists whose
//! capacity is reserved when the song is built (`orb_engine::seq`'s module doc: one node pool
//! per song, shared by its lists, as many nodes as the original's pool has), so the callback
//! never grows them;
//! [`Snapshot::recording`] follows the record byte, which the song end clears, and
//! [`Player::tracks`] gives the UI the current song's tracks ([`Tracks`], copied by the callback
//! into a second triple buffer whenever they change), which is what a save of a recorded song
//! writes.
//!
//! # MIDI
//!
//! [`midi`] turns timed MIDI bytes into these commands with the original's Standard Mapping
//! (task-182, `docs/standard_midi_mapping.md`), whatever the source of the bytes.
//!
//! # The web
//!
//! In the browser (task-171, task-170's path C, `docs/web.md`) the engine runs in an
//! AudioWorklet as its own wasm instance and the UI talks to it by messages: [`remote::Player`]
//! is the UI half, with the methods of [`Player`] the UI uses, and [`worklet::Host`] the
//! worklet's half, which owns a [`Player`] and its [`Audio`]; [`wire`] is their message format.
//! All three build on every target (the native tests run them in a loopback). The browser glue
//! is `web` (wasm32 with the feature `web`). cpal's output (`output`, `devices`,
//! `control`) is native only.

#[cfg(not(target_arch = "wasm32"))]
pub mod control;
pub mod controllers;
#[cfg(not(target_arch = "wasm32"))]
pub mod devices;
pub mod eq;
pub mod live;
pub mod live_mix;
pub mod live_out;
pub mod midi;
/// Native MIDI input/output (midir), the standalone app's MIDI source and the master clock output
/// (task-188, task-184). Behind the `midi` feature, native only.
#[cfg(all(not(target_arch = "wasm32"), feature = "midi"))]
pub mod midi_io;
#[cfg(not(target_arch = "wasm32"))]
pub mod output;
pub mod recovery;
pub mod remote;
mod resample;
#[cfg(all(target_arch = "wasm32", feature = "web"))]
pub mod web;
pub mod wire;
pub mod worklet;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use orb_engine::frame::edit::PatternShape;
use orb_engine::frame::export::REALTIME_FRAMES;
use orb_engine::frame::{
    Devices, Engine, Gate, LiveControl, LoadRefused, MixerParams, NoteClock, OutputRouting,
    Sounding, TAP_WIDTH,
};
use orb_engine::process::ProcessState;
use orb_engine::samples::{Retired, STARTUP_ID, Sample, SampleSet};
use orb_engine::seq::Pool;
use orb_engine::song::{Device, LoadSource, Song};
use orb_engine::studio::audio_file::Wave;
use orb_engine::studio::{self, convolution};
use orb_engine::tables::Tables;

/// The engine's output rate.
pub const RATE: u32 = 44_100;
/// The frames of one engine call: one MME buffer of the original.
pub const CALL_FRAMES: usize = REALTIME_FRAMES;
/// The command queue's capacity.
pub const COMMANDS: usize = 1024;
/// The garbage queue's capacity. Each command lets go of at most [`GARBAGE_PER_COMMAND`]
/// boxes, and the callback takes a command only when the queue has room for what it lets go
/// of ([`Audio::room_for`]), so nothing is ever dropped in the callback; a UI that does not
/// collect stalls its commands that carry a box (and the ones queued after them), not the
/// audio, and not the commands that let go of nothing (task-225).
pub const GARBAGE: usize = 64;
/// The boxes one command can hand back: a load replaces the pending song and the current one.
pub const GARBAGE_PER_COMMAND: usize = 2;

/// Why [`Player::load`] did not queue a song.
pub enum LoadError {
    /// The node pool refused a batch of the song's events.
    Refused(LoadRefused),
    /// The command queue was full; the command is given back.
    Queue(Command),
}

impl std::fmt::Debug for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Refused(r) => write!(f, "Refused({r:?})"),
            LoadError::Queue(_) => write!(f, "Queue(..)"),
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Refused(r) => r.fmt(f),
            LoadError::Queue(_) => write!(f, "the player's command queue is full"),
        }
    }
}

/// One pattern-editor note for a rack module, with its frame inside the 64-frame
/// block ([`Command::ModuleMidi`]). Only NoteOn/NoteOff travel — the wire skips
/// any other message, and the apply arm converts to the engine's
/// [`MidiEvent`](orb_engine::rack::MidiEvent) (the engine cannot name the
/// player's [`Message`](crate::midi::Message) without a dependency cycle).
#[derive(Clone, Copy, Debug)]
pub struct TimedMidi {
    pub frame: u32,
    pub message: crate::midi::Message,
}

/// The notes of one [`Command::ModuleMidi`], inline: a fixed
/// buffer, so a module single's note allocates nothing on the
/// audio thread (task-409; it was a `Vec` per note). Twelve
/// notes a block is past every sender (the plugin and the live
/// input send one); the wire keeps the first twelve.
#[derive(Clone, Copy, Debug)]
pub struct ModuleEvents {
    buf: [TimedMidi; 12],
    len: u8,
}

impl Default for ModuleEvents {
    fn default() -> Self {
        ModuleEvents {
            buf: [TimedMidi {
                frame: 0,
                message: crate::midi::Message::NoteOff {
                    channel: 0,
                    note: 0,
                    velocity: 0,
                },
            }; 12],
            len: 0,
        }
    }
}

impl ModuleEvents {
    /// One note.
    pub fn one(event: TimedMidi) -> ModuleEvents {
        let mut events = ModuleEvents::default();
        events.push(event);
        events
    }

    /// Adds a note; past twelve it is dropped.
    pub fn push(&mut self, event: TimedMidi) {
        if (self.len as usize) < self.buf.len() {
            self.buf[self.len as usize] = event;
            self.len += 1;
        }
    }

    /// The notes, in order.
    pub fn iter(&self) -> impl Iterator<Item = &TimedMidi> {
        self.buf[..self.len as usize].iter()
    }

    /// How many notes.
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// No notes.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl std::ops::Index<usize> for ModuleEvents {
    type Output = TimedMidi;

    fn index(&self, at: usize) -> &TimedMidi {
        &self.buf[..self.len as usize][at]
    }
}

/// What the UI sends to the newest song (current, or pending: see the crate doc). Each variant
/// names the engine message it stands for.
pub enum Command {
    /// Song msg 35 `{1,1}`: play (on a pending song, the switch of `sub_1001BE74`).
    Play,
    /// Song msg 35 `{1,0}`: stop, then locate to the start of the bar.
    Stop,
    /// Song msg 35 `{8,tick}`: locate.
    Locate(u32),
    /// The position alone, in ticks (`sub_1001F8B0`, as the TopHat host sync sets it each
    /// audio call; [`Engine::set_position`]): no chase, no relocate, the last tick kept. The
    /// plugin's host sync (`orb-plugin`, task-198).
    Position(f64),
    /// The note-mode clock ([`Engine::set_note_clock`]): the tick the inserts (the PCF) see
    /// while the song is stopped, at the host's position or free-running. The plugin's note
    /// mode (task-242); not a message of the original's.
    NoteClock(NoteClock),
    /// Slot 2 (relocate) on one device at the current tick ([`Engine::relocate_device`]): its
    /// pending pattern and on/off switch take effect at once. The plugin's pattern selection by
    /// notes (task-198); not a message of the original's.
    Relocate(Device),
    /// A MIDI note for a 303, the 808 or the 909, `velocity` 0 a note-off: the plugin's note
    /// mode (task-200; [`Engine::live_note`], ignored while the song plays). Not a message of
    /// the original's.
    Note {
        device: Device,
        note: u8,
        velocity: u8,
    },
    /// Every note a 303, the 808 or the 909 holds in note mode is let go: the plugin's
    /// all-notes-off, all-sound-off and the host's stop (task-258; [`Engine::live_notes_off`],
    /// ignored while the song plays). Not a message of the original's.
    NotesOff(Device),
    /// One live-playing control for a device ([`LiveControl`]: pattern
    /// transpose, pitch bend, mod wheel, aftertouch, sustain pedal,
    /// continuous velocity; [`Engine::live_control`]). Not a message of
    /// the original's; inert at every control's default value.
    LiveControl {
        device: Device,
        control: LiveControl,
    },
    /// One live drum hit over the playing pattern ([`Engine::live_hit`]): the
    /// 808/909 performance input of the standalone and the Live PA. Not a
    /// message of the original's; inert until sent.
    LiveHit {
        device: Device,
        note: u8,
        velocity: u8,
    },
    /// The pattern gate of a 303, the 808 or the 909 at the current tick: the plugin's Gate
    /// Pattern Mode (task-218; [`Engine::set_gate`]). Not a message of the original's.
    Gate { device: Device, gate: Gate },
    /// Song msg 35 `{0,m}`: song mode (`true`) or pattern mode.
    SongMode(bool),
    /// Song msg 35 `{2,v}`: record on or off ([`Engine::set_record`]; off merges the recording).
    Record(bool),
    /// Song msg 35 `{3,v}`.
    LoopOn(bool),
    /// Song msg 35 `{12,v}`, ticks.
    LoopStart(u32),
    /// Song msg 35 `{16,v}`, ticks.
    LoopEnd(u32),
    /// Song msg 35 `{4,v}`, BPM*1000.
    Tempo(u32),
    /// Song msg 35 `{20,v}`.
    Shuffle(u8),
    /// Song msg 35 `{21,v}`: the Vintage sound model.
    Vintage(bool),
    /// Select the 303 engine: DW-303 circuit (main, default) or ReBirth
    /// (corpus/compatibility). Not a song message; never written to .rbs.
    Dw303(bool),
    /// Circuit 303 SUB option on the DW voice (off by default; session
    /// state, never written to .rbs).
    DwSub303(bool),
    /// Song msg 28, the Edit menu's Initialize Song from Pattern Mode ([`Engine::init_song`]):
    /// every track keeps only its tick-0 events, which take the devices' pattern-mode values.
    /// The box, made off the audio thread, takes the lists before the command for orb's Undo
    /// ([`Engine::keep_undo`]); the snapshot it replaces goes back through the garbage queue.
    InitSong(Box<Pool>),
    /// Song msg 29, the Edit menu's Initialize Loop from Pattern Mode ([`Engine::init_loop`]):
    /// the loop's events are replaced by the devices' pattern-mode values at the loop start.
    /// The box as for [`Command::InitSong`].
    InitLoop(Box<Pool>),
    /// orb's Undo of the last Initialize command ([`Engine::undo_init`], not a message of the
    /// original's): the kept lists come back in one swap; the lists it lets go of go back
    /// through the garbage queue.
    UndoInit,
    /// A device controller as a track event sets it (slot 11; [`Engine::set_param`]); for the
    /// controllers it takes, the same store as the panel's messages ([`Command::DeviceParam`],
    /// [`Command::MixerGlobal`] ids 1 and 2, [`Command::MixerChannel`] fields 1..4). The pattern
    /// (controller 1) and the on/off switch (0) of a 303, 808 or 909 are latched by the device
    /// at the next bar line.
    Param { device: Device, ctrl: u8, value: u8 },
    /// The mixer's master level (msg 145 `{0,v}`), not a controller.
    Master(u8),
    /// A mixer channel's on/off (mute) switch (msg 147 `{c,0,v}`), not a controller.
    ChannelEnabled { channel: u8, on: bool },
    /// A device's whole data block (song msg 41, [`Song::device_payload`]): the parameters and
    /// the patterns. It goes into the pattern-mode copy, and live only in pattern mode (so in
    /// pattern mode it also resets the live parameters to the block's: a pattern edit goes as
    /// one of the pattern commands below).
    DeviceData { device: Device, payload: Box<[u8]> },
    /// The panel's knob or switch message `{ctrl, v}` of a 303, 808, 909 or effect
    /// ([`Engine::device_param`]: 303 msg 41 sub 40, 808 57, 909 74, delay 84, dist 92,
    /// compressor 102, PCF 114). The same as [`Command::Param`] for the controllers slot 11
    /// takes, plus the device's one extra live byte. Ignored for the mixer.
    DeviceParam { device: Device, ctrl: u8, value: u8 },
    /// Mixer msg 145 `{id, v}` ([`Engine::mixer_global`]): 0 the master, 1 the compressor id,
    /// 2 the PCF id.
    MixerGlobal { id: u8, value: u8 },
    /// Mixer msg 147 `{c, k, v}` ([`Engine::mixer_channel`]): channel c's field k, 0 enabled,
    /// 1 level, 2 pan, 3 delay send, 4 dist, 5 reverb send (Reborn extension).
    MixerChannel { channel: u8, field: u8, value: u8 },
    /// One master-bus parameter of the mastering suite (the VST3 host's
    /// [`Command`] for the bus): param 0..46 as in
    /// [`orb_engine::mastering::MASTER_BUS_PARAMS`] — 0 the enable switch,
    /// 1 the preset (a whole preset at once), 2..45 the blocks' knobs. The
    /// frame applies it to its settings (a switch-on resets the bus), so the
    /// DAW can automate the bus without a whole Settings box.
    MasterBus { param: u8, value: u8 },
    /// One machine-strip parameter (the VST3 host's [`Command`] for a machine
    /// strip): machine 0..4 (303-1, 303-2, 808, 909, sampler), param 0..13 as
    /// in [`orb_engine::mastering::MACHINE_STRIP_PARAMS`].
    MachineStrip { machine: u8, param: u8, value: u8 },
    /// One voice-strip parameter (the VST3 host's [`Command`] for a voice
    /// strip): voice 0..7 (BD/SD/CP/OH-CH of the 808, then of the 909),
    /// param 0..7 as in [`orb_engine::mastering::VOICE_STRIP_PARAMS`].
    VoiceStrip { voice: u8, param: u8, value: u8 },
    /// One Master Rack parameter (the VST3 host's [`Command`] for the
    /// rack): param 0..22 as in
    /// [`orb_engine::master_rack::MASTER_RACK_PARAMS`]. The frame
    /// applies it to its settings, so the DAW can automate the rack
    /// and a Master window edit sounds live, without a whole Settings
    /// box.
    MasterRack { param: u8, value: u8 },
    /// A pattern's shuffle flag (field 0) or length (1) ([`Engine::pattern_field`]: 303 sub 42,
    /// 808 59, 909 76).
    PatternField {
        device: Device,
        pattern: u8,
        field: u8,
        value: u8,
    },
    /// Both header bytes of a pattern ([`Engine::pattern_header`]: 303 sub 43, 808 60, 909 77).
    PatternHeader {
        device: Device,
        pattern: u8,
        header: [u8; 2],
    },
    /// A whole pattern, 98 bytes for a 303, 194 for a drum machine ([`Engine::pattern`]: 303
    /// sub 44, 808 61, 909 78). The box goes back through the garbage queue.
    Pattern {
        device: Device,
        pattern: u8,
        bytes: Box<[u8]>,
    },
    /// One byte of a step ([`Engine::step_field`]: 303 sub 45, field 0 note .. 5 rest; 808 62
    /// and 909 79, field = instrument).
    StepField {
        device: Device,
        pattern: u8,
        step: u8,
        field: u8,
        value: u8,
    },
    /// A whole step ([`Engine::step`]: 303 sub 46, the first 6 bytes; 808 63 and 909 80, all
    /// 12).
    Step {
        device: Device,
        pattern: u8,
        step: u8,
        bytes: [u8; 12],
    },
    /// Make a song built by [`Player::build`] current (top-level msg 53).
    Load(Box<Engine>),
    /// Song msg 19 `{u16 mod}`, the Mods menu's mod change (`sub_426FB3` → `sub_4259FF`;
    /// [`Engine::set_samples`]). Built by [`Player::set_mod`]; the box goes back through the
    /// garbage queue with what the change let go of.
    Mod(Box<ModSwap>),
    /// The 3-M4T1C sampler's whole settings box (not a message of the original's): the
    /// callback swaps it into the frame's Studio — creating the Studio, with a synthetic
    /// room as its reverb, when the frame has none — and the box it replaces goes back
    /// through the garbage queue. [`orb_engine::studio::Settings::sanitize`] runs on the
    /// audio thread before the swap.
    StudioSettings(Box<studio::Settings>),
    /// A spare Studio, built on the main thread (the synthetic
    /// room's convolver is hundreds of allocations): the callback
    /// installs it when a settings box or a wave arrives before
    /// any Studio exists, instead of building one in `process`
    /// (task-409). Sent by [`Player::send`] itself when the
    /// callback asks; never by the UI.
    StudioSpare(Box<studio::Studio>),
    /// A lane's sample (not a message of the original's): `Some` loads it — the lane's old
    /// wave, if any, goes back through the garbage queue — and `None` unloads it.
    /// `lane` 0..=10 is a lane (BD..RC); 11..=14 is an alternate sample
    /// slot (BD2/SD2/RS2/CP2, the ALT step's sound).
    StudioSample { lane: u8, wave: Option<Box<Wave>> },
    /// One dedicated-FX knob of a fixed instrument (the Reborn extension CCs,
    /// `docs/midi.md` §5): the process side patches the instrument's rack in the
    /// frame's Studio settings and applies it; a rack the song has none of is
    /// created with the defaults (every effect off), so the knob alone never
    /// changes the sound. No Studio yet: nothing to patch, the knob is dropped
    /// (the settings box that creates the Studio carries the racks).
    DedicatedFx {
        owner: studio::DedicatedOwner,
        knob: studio::DedicatedKnob,
        value: f64,
    },
    /// Audition a lane (its pad pressed; not a message of the original's): the step
    /// plays the AutoCut's slice at that index, 0 the whole region.
    StudioAudition { lane: u8, step: u8 },
    /// The sampler bus's reverb send (the Reborn extension; the packed CCs 8..10 carry
    /// it, `docs/standard_midi_mapping.md` section 11): the process side patches the
    /// frame's Studio `sampler_bus.reverb_send`, 0..127 to 0..1. No Studio yet: nothing
    /// to patch, the value is dropped (the settings box that creates the Studio
    /// carries the bus). Unlike the four mixer channels, the sampler's send is not
    /// in the song file: it is a live Studio setting, like the bus's gain and pan.
    SamplerReverb(u8),
    /// One Studio setting as a host parameter's integer
    /// ([`studio::StudioParam`]: the sampler/707, its bus and own
    /// inserts, a fixed machine's dedicated FX rack, the Master Rack's
    /// bitcrusher, the convolution reverb): the process side patches
    /// the frame's Studio settings in place and tells the frame when
    /// the dedicated list or the bitcrusher changed. No Studio yet:
    /// nothing to patch, the value is dropped (the settings box that
    /// creates the Studio carries the values). A value the settings
    /// already read as changes nothing, and a dedicated rack appears
    /// only when a value leaves its default.
    StudioParam {
        param: studio::StudioParam,
        value: i32,
    },
    /// The pattern editor's notes for a rack module by id (not a message of the
    /// original's): into the slot's MIDI queue ([`Engine::module_midi`]), for the
    /// block loop to drain into the module's device.
    ModuleMidi { module: u32, events: ModuleEvents },
    /// Top-level msg 58 `{u16 mod}` (`sub_1001DC14`): the preview player plays `sample` from
    /// its start, replacing what it played. Built by [`Player::startup_sound`]; the box it
    /// replaces goes back through the garbage queue.
    Preview(Box<Preview>),
    /// Top-level msg 57's clear of the preview player (`sub_1001DB60`, 0x1001DBA4: whatever
    /// mod it frees).
    PreviewStop,
    /// The live MIDI output's tracks (not a message of the original's): the plugin's main
    /// thread built them from the song as edited, and the process side's scheduler sends
    /// their notes to the DAW while the song plays. The box it replaces goes back through
    /// the garbage queue. The web player never sends it ([`wire::write_command`] writes
    /// nothing for it, as for [`Command::Preview`]).
    LiveTracks(Box<live_out::LiveTracks>),
}

/// Debug by hand: the live rig's tests and status lines name commands,
/// and several variants carry boxes that must never be printed whole.
impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Play => write!(f, "Play"),
            Command::Stop => write!(f, "Stop"),
            Command::Locate(tick) => write!(f, "Locate({tick})"),
            Command::Position(ticks) => write!(f, "Position({ticks})"),
            Command::Note {
                device,
                note,
                velocity,
            } => write!(
                f,
                "Note {{ device: {device:?}, note: {note}, velocity: {velocity} }}"
            ),
            Command::NotesOff(device) => write!(f, "NotesOff({device:?})"),
            Command::LiveControl { device, control } => {
                write!(
                    f,
                    "LiveControl {{ device: {device:?}, control: {control:?} }}"
                )
            }
            Command::LiveHit {
                device,
                note,
                velocity,
            } => write!(
                f,
                "LiveHit {{ device: {device:?}, note: {note}, velocity: {velocity} }}"
            ),
            Command::Gate { device, gate } => {
                write!(f, "Gate {{ device: {device:?}, gate: {gate:?} }}")
            }
            Command::Tempo(milli) => write!(f, "Tempo({milli})"),
            Command::Shuffle(v) => write!(f, "Shuffle({v})"),
            Command::Param {
                device,
                ctrl,
                value,
            } => write!(
                f,
                "Param {{ device: {device:?}, ctrl: {ctrl}, value: {value} }}"
            ),
            Command::DeviceParam {
                device,
                ctrl,
                value,
            } => write!(
                f,
                "DeviceParam {{ device: {device:?}, ctrl: {ctrl}, value: {value} }}"
            ),
            Command::MixerChannel {
                channel,
                field,
                value,
            } => write!(
                f,
                "MixerChannel {{ channel: {channel}, field: {field}, value: {value} }}"
            ),
            Command::StudioAudition { lane, step } => {
                write!(f, "StudioAudition {{ lane: {lane}, step: {step} }}")
            }
            Command::Record(on) => write!(f, "Record({on})"),
            _ => write!(f, "Command"),
        }
    }
}

/// A sample for the preview player ([`Command::Preview`]).
pub struct Preview {
    sample: Arc<Sample>,
}

impl Preview {
    pub fn new(sample: Arc<Sample>) -> Self {
        Preview { sample }
    }

    pub fn sample(&self) -> &Sample {
        &self.sample
    }
}

/// Mixes the preview `audio` from frame `pos` into the interleaved stereo int16 `buf`, as
/// `SafeSoundCallback` does after the song (0x1001AF15..0x1001B037): `min(len - pos, frames)`
/// frames, each sample halved toward zero (`add 80000000h; adc 80000000h; sar 1`, 0x1001AF7E)
/// and added to L and R, each saturated to int16. Returns the new position; the preview ends
/// when it equals `audio.len()`.
pub fn mix_preview(buf: &mut [i16], audio: &[i16], pos: usize) -> usize {
    let n = audio.len().saturating_sub(pos).min(buf.len() / 2);
    for (k, &s) in audio[pos..pos + n].iter().enumerate() {
        // Rust's division truncates toward zero, as the add/adc/sar sequence
        let h = s as i32 / 2;
        for c in &mut buf[2 * k..2 * k + 2] {
            *c = (*c as i32 + h).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
    }
    pos + n
}

/// A mod change, built on the UI thread ([`Player::set_mod`]): the new sample set and the room
/// for what the change lets go of.
pub struct ModSwap {
    samples: Arc<SampleSet>,
    retired: Retired,
}

impl ModSwap {
    pub(crate) fn new(samples: Arc<SampleSet>) -> Self {
        ModSwap {
            samples,
            retired: Retired::default(),
        }
    }

    /// The sample set the change brings.
    pub fn samples(&self) -> &Arc<SampleSet> {
        &self.samples
    }

    /// What the change let go of: the old sample tables and the samples the voices held (empty
    /// before it ran, or when the song's drum machines were silent placeholders).
    pub fn retired(&self) -> &Retired {
        &self.retired
    }
}

/// What the callback hands back to the UI thread to be dropped there.
pub enum Garbage {
    Engine(Box<Engine>),
    Bytes(Box<[u8]>),
    Mod(Box<ModSwap>),
    Preview(Box<Preview>),
    /// The live MIDI output's tracks a [`Command::LiveTracks`] replaced.
    LiveTracks(Box<live_out::LiveTracks>),
    /// A song's track lists: an Undo snapshot replaced, or the lists an Undo let go of.
    Pool(Box<Pool>),
    /// The 3-M4T1C sampler's settings box a swap replaced.
    Settings(Box<studio::Settings>),
    /// A spare Studio a newer spare replaced (task-409).
    Studio(Box<studio::Studio>),
    /// A lane's wave a load or unload replaced.
    Wave(Box<Wave>),
}

/// One device's live parameter block ([`orb_engine::frame::SongDevice::live`]), inline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveBlock {
    len: u8,
    bytes: [u8; LiveBlock::MAX],
}

impl Default for LiveBlock {
    fn default() -> Self {
        LiveBlock {
            len: 0,
            bytes: [0; LiveBlock::MAX],
        }
    }
}

impl LiveBlock {
    /// The longest block, the TR-909's.
    pub const MAX: usize = 33;

    fn set(&mut self, b: &[u8]) {
        let n = b.len().min(Self::MAX);
        self.bytes[..n].copy_from_slice(&b[..n]);
        // the bytes past the block are zero, so that equal blocks compare equal (the web
        // player's snapshot, rebuilt from the block alone, task-171)
        self.bytes[n..].fill(0);
        self.len = n as u8;
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }

    /// A block from raw bytes (tests, synthetic snapshots).
    pub fn from_bytes(b: &[u8]) -> Self {
        let mut block = Self::default();
        block.set(b);
        block
    }
}

/// What the UI reads back: the current song's state after the last engine call.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Snapshot {
    /// The frames the engine has rendered (44.1 kHz), a multiple of the call size
    /// ([`CALL_FRAMES`] unless the player was made with [`Player::with_call_frames`]).
    pub frames: u64,
    /// The songs made current so far (0: the initial empty song).
    pub generation: u32,
    /// A loaded song waits for Play (the current one is playing).
    pub pending: bool,
    /// The song position in ticks (768 per bar).
    pub tick: i32,
    /// The loop ends passed while playing (the sequencer's count, 0 for a new song):
    /// the radio's loop-end signal, read from here because the UI cannot catch a wrap
    /// between two sparse frames.
    pub loops: u32,
    pub playing: bool,
    /// Record (globals byte 2): set by [`Command::Record`], cleared by it and by the song end.
    pub recording: bool,
    pub song_mode: bool,
    pub loop_on: bool,
    pub loop_start: u32,
    pub loop_end: u32,
    /// BPM*1000.
    pub tempo: u32,
    pub shuffle: u8,
    pub vintage: bool,
    /// Adaptive DW level (realtime CPU guard): 0 = the platform ceiling
    /// (4x macOS/Linux, 2x Windows/Android/web), each step halves the
    /// oversampling, and the last is the ReBirth fallback until Play.
    pub dw_level: u8,
    /// The mixer's live parameters (what the mixer update reads, automation included).
    pub mixer: MixerParams,
    /// The channel meter bytes (0..127) of the last mixer update.
    pub channel_meters: [u8; 4],
    /// The master meter bytes, left and right.
    pub master_meters: [u8; 2],
    /// The bitcrusher's crushed-signal peak of the last block (linear), for its
    /// LED display (0.0 when the unit is off or has not run).
    pub crush_peak: f32,
    /// The Master Rack's peak-meter readings of the last block (best-of-three
    /// P0-8): master L/R, with peak, hold and the CLIP latch.
    pub master_peak: [orb_engine::studio::meter::Reading; 2],
    /// The per-channel peak-meter readings of the last block (best-of-three
    /// P0-8): 303-1, 303-2, 808, 909.
    pub channel_peak: [orb_engine::studio::meter::Reading; 4],
    /// The master bus's LUFS meter readings (D-MST-5): momentary, short-term,
    /// integrated, LRA, true peak, correlation, glue and limiter GR. All
    /// silent (−inf/0) when the bus is off or has not run.
    pub lufs: orb_engine::mastering::MasterMeter,
    /// The sampler's playing bar (0..32) and sixteenth (0..16), 0, 0 when stopped.
    pub sampler_bar: u8,
    pub sampler_step: u8,
    /// The pattern each channel device plays (303-1, 303-2, 808, 909).
    pub patterns: [Option<u8>; 4],
    /// Each channel device's sounding sounds and their last hit's accent after the last block
    /// (303-1, 303-2, 808, 909; the 303s' are empty): the plugin's note-mode lights
    /// (task-202; [`orb_engine::frame::ChannelDevice::sounding`]).
    pub sounding: [Sounding; 4],
    /// Each channel device's pattern gate is closed (303-1, 303-2, 808, 909; the plugin's
    /// Gate Pattern Mode, task-218): the section is silent and does not step, and the panel
    /// shows no step light for it.
    pub gate_closed: [bool; 4],
    /// Every device's live block, by device id (index 0, the mixer, is empty: see `mixer`).
    /// The playing step of the 303s, the 808 and the 909 is their byte 9, 29 and 30.
    pub live: [LiveBlock; 9],
    /// What the original's save would write for each device's parameters now
    /// ([`orb_engine::frame::SongDevice::saved_block`], by device id; index 0 is empty: see
    /// `saved_mixer`): the live block in pattern mode, the pattern-mode copy in song mode.
    pub saved: [LiveBlock; 9],
    /// The mixer's ([`orb_engine::frame::MixerDevice::saved`]).
    pub saved_mixer: MixerParams,
    /// The engine calls that faulted (the PCF's division by zero); a faulting call outputs
    /// silence here (the original leaves the MME buffer as it was).
    pub faulted_calls: u64,
    /// The device callbacks whose resampler failed and that output silence instead
    /// ([`output::Output`]); counted up to the last engine call.
    pub output_errors: u64,
    /// The song follows a host's position (the plugin's Sync LED: pattern mode, orb and the
    /// host playing), as the callback's owner last set it ([`Audio::set_host_sync`]).
    pub host_sync: bool,
    /// The MIDI messages received so far ([`Audio::midi_received`]): the MIDI LED lights when
    /// it changes.
    pub midi_in: u64,
}

/// The current song's track events (task-057), as the callback last copied them: after a song
/// becomes current and whenever its lists change ([`orb_engine::seq::Sequencer::revision`]: a
/// merge of the recording, a stop's prune). This is what the original's save reads from the DLL
/// (the exe's TRAK writer `sub_437CFF` asks with song msg 22, 0x437DE6). The lists are in a
/// node pool of their own, whose capacity holds every node a song can have, so the copy never
/// allocates in the callback.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tracks {
    /// The [`Snapshot::generation`] of the song copied.
    pub generation: u32,
    /// Its [`orb_engine::seq::Sequencer::revision`].
    pub revision: u64,
    /// Its [`orb_engine::seq::Sequencer::merges`]: non-zero when recording changed the tracks.
    pub merges: u64,
    /// Tracks 0..8 (by device id), in list order: `events[i]` is track i's list (the recording
    /// lists, 9..17, are empty). Its clone reserves the pool again (the triple buffer's three
    /// copies).
    pub events: Pool,
}

/// The UI side.
pub struct Player {
    commands: rtrb::Producer<Command>,
    garbage: rtrb::Consumer<Garbage>,
    /// The callback took the spare Studio and wants another
    /// (task-409).
    studio_spare_wanted: Arc<AtomicBool>,
    snapshot: triple_buffer::Output<Snapshot>,
    tracks: triple_buffer::Output<Tracks>,
    tables: Arc<Tables>,
    process: ProcessState,
    /// The one machine this player builds engines for (the VST singles,
    /// Elton 2026-12-15): `Some(channel)` builds only that channel's
    /// device (`None` inside: the 707 sampler, in the Studio); `None`
    /// builds the whole rack, as every other app does.
    single: Option<Option<usize>>,
}

/// The callback side.
pub struct Audio {
    current: Box<Engine>,
    pending: Option<Box<Engine>>,
    commands: rtrb::Consumer<Command>,
    garbage: rtrb::Producer<Garbage>,
    snapshot: triple_buffer::Input<Snapshot>,
    tracks: triple_buffer::Input<Tracks>,
    /// The generation and revision of the last tracks published.
    tracks_published: Option<(u32, u64)>,
    /// The frames of one engine call ([`CALL_FRAMES`] by default).
    call_frames: usize,
    /// The int16 output of the last engine call, `2 * call_frames` samples.
    buf: Box<[i16]>,
    /// The per-channel taps of the last engine call, `TAP_WIDTH * call_frames` values
    /// ([`Audio::enable_taps`], [`Audio::taps`]); `None` until enabled.
    taps: Option<Box<[f32]>>,
    /// The output routing every engine call renders with ([`Audio::set_routing`]).
    routing: OutputRouting,
    /// The 303 engine selection of the session (DW-303 main by default);
    /// applied to every engine a load brings.
    dw303: bool,
    /// Circuit 303 SUB session choice, applied to every loaded engine.
    dw_sub303: bool,
    /// Adaptive DW CPU guard state (see `AdaptiveDw`).
    dw_adaptive: AdaptiveDw,
    /// The guard measures only a realtime output (`Output` enables it,
    /// and the web worklet's `Host`): an offline render (plugin bounce,
    /// radio, tests) runs as fast as it can, so its render time says
    /// nothing about the CPU budget.
    dw_adaptive_on: bool,
    /// The measurements come from outside (`Audio::dw_observe_quantum`,
    /// the web worklet's script), so `render_call` must not also time
    /// itself: one guard, one clock. (Natively the worklet host is
    /// tested in a loopback, where self-timing would step DW down
    /// under test-machine load and break bit-equality with the
    /// native player; on wasm `render_call` has no clock anyway.)
    dw_adaptive_external: bool,
    /// The frames of `buf` already handed out.
    pos: usize,
    frames: u64,
    generation: u32,
    output_errors: u64,
    /// The preview player's sample (engine `+0x428`), kept after it ends or is stopped until a
    /// new one replaces it (the callback frees nothing).
    preview: Option<Box<Preview>>,
    /// The live MIDI output's tracks ([`Command::LiveTracks`]), kept until a new one
    /// replaces them.
    live_tracks: Option<Box<live_out::LiveTracks>>,
    /// A Studio built on the main thread, ready to install when
    /// a settings box or a wave arrives before any Studio exists
    /// (task-409); replenished by [`Player::send`].
    studio_spare: Option<Box<studio::Studio>>,
    studio_spare_wanted: Arc<AtomicBool>,
    /// Its position (engine `+0x42C`), frames.
    preview_pos: usize,
    /// It plays (engine `+0x428` not null).
    preview_on: bool,
    /// The songs [`Command::Load`] brought (current or pending): [`Audio::loads`].
    loads: u64,
    /// [`Snapshot::host_sync`].
    host_sync: bool,
    /// [`Snapshot::midi_in`].
    midi_in: u64,
    /// A copy of the snapshot last published, for the callback's owner.
    last: Snapshot,
}

/// A Studio with the synthetic small room, built on the main
/// thread: the spare the callback installs (task-409). The UI
/// sends a real impulse response later.
fn spare_studio() -> Box<studio::Studio> {
    let room = convolution::synthetic(0, 2.0);
    let convolver = convolution::Convolver::new(&room)
        .unwrap_or_else(|_| convolution::Convolver::new(&[[0.0; 2]; 64]).unwrap());
    Box::new(studio::Studio::new(Box::new(convolver)))
}

impl Player {
    /// A player whose current song is a new empty song (the song constructor, as the app's
    /// "Untitled song" before a song is opened), with the drum samples `samples` (`None`: silent
    /// drum machines).
    pub fn new(tables: Arc<Tables>, samples: Option<Arc<SampleSet>>) -> (Player, Audio) {
        Self::with_call_frames(tables, samples, CALL_FRAMES)
    }

    /// [`Player::new`] with engine calls of `call_frames` frames (at least 1) instead of
    /// [`CALL_FRAMES`]: the queued commands apply at the start of each call.
    pub fn with_call_frames(
        tables: Arc<Tables>,
        samples: Option<Arc<SampleSet>>,
        call_frames: usize,
    ) -> (Player, Audio) {
        Self::with_call_frames_single(tables, samples, call_frames, None)
    }

    /// [`Player::with_call_frames`] for one machine alone (the VST
    /// singles): every engine this player builds carries only that
    /// machine's motor ([`Devices::single_with`]); `channel` is the
    /// frame channel (0/1 a 303, 2 the 808, 3 the 909) or `None` for
    /// the 707 sampler. `single` itself `None` is the whole rack.
    pub fn with_call_frames_single(
        tables: Arc<Tables>,
        samples: Option<Arc<SampleSet>>,
        call_frames: usize,
        single: Option<Option<usize>>,
    ) -> (Player, Audio) {
        let call_frames = call_frames.max(1);
        let process = ProcessState::new();
        let current = Box::new(Engine::new(
            tables.clone(),
            Self::devices(single, samples, process.clone()),
        ));
        let studio_spare_wanted = Arc::new(AtomicBool::new(false));
        let (cp, cc) = rtrb::RingBuffer::new(COMMANDS);
        let (gp, gc) = rtrb::RingBuffer::new(GARBAGE);
        let (si, so) = triple_buffer::triple_buffer(&Snapshot::default());
        let (ti, to) = triple_buffer::triple_buffer(&Tracks::default());
        let mut audio = Audio {
            current,
            pending: None,
            commands: cc,
            garbage: gp,
            snapshot: si,
            tracks: ti,
            tracks_published: None,
            call_frames,
            buf: vec![0; 2 * call_frames].into_boxed_slice(),
            taps: None,
            routing: OutputRouting::default(),
            dw303: true,
            dw_sub303: false,
            dw_adaptive: AdaptiveDw::default(),
            dw_adaptive_on: false,
            dw_adaptive_external: false,
            pos: call_frames,
            frames: 0,
            generation: 0,
            output_errors: 0,
            preview: None,
            live_tracks: None,
            studio_spare: Some(spare_studio()),
            studio_spare_wanted: studio_spare_wanted.clone(),
            preview_pos: 0,
            preview_on: false,
            loads: 0,
            host_sync: false,
            midi_in: 0,
            last: Snapshot::default(),
        };
        audio.publish();
        let player = Player {
            commands: cp,
            garbage: gc,
            studio_spare_wanted,
            snapshot: so,
            tracks: to,
            tables,
            process,
            single,
        };
        (player, audio)
    }

    /// The devices of an engine this player builds: the whole rack, or
    /// the one machine of a single.
    fn devices(
        single: Option<Option<usize>>,
        samples: Option<Arc<SampleSet>>,
        process: ProcessState,
    ) -> Devices {
        match single {
            None => Devices::implemented_with(samples, process),
            Some(channel) => Devices::single_with(channel, samples, process),
        }
    }

    /// The machine the engines built from now on carry (a single whose
    /// picked instance changed, 303-1 to 303-2): the current engine is
    /// untouched, the next build/load replaces it.
    pub fn set_single(&mut self, single: Option<Option<usize>>) {
        self.single = single;
    }

    /// The process globals every song of this player shares.
    pub fn process(&self) -> &ProcessState {
        &self.process
    }

    /// A song as the original makes it when a file is opened: the song constructor (msg 52),
    /// then the load's messages (msgs 36, 41, 37, 32), on this player's process globals.
    ///
    /// A load whose msg-37 batch the node pool refuses gives the [`LoadRefused`], not the
    /// engine (which would hold the batches before it, as the DLL's song does). The exe shows
    /// [`LoadRefused::ALERT`] then and opens no window (docs/song_load.md section 5.2).
    pub fn build(
        &self,
        song: &Song,
        samples: Option<Arc<SampleSet>>,
    ) -> Result<Box<Engine>, LoadRefused> {
        self.build_from(song, samples)
    }

    /// [`Player::build`] from the parts of a song the load reads (the web worklet's songs).
    pub(crate) fn build_from(
        &self,
        song: &impl LoadSource,
        samples: Option<Arc<SampleSet>>,
    ) -> Result<Box<Engine>, LoadRefused> {
        let mut e = Box::new(Engine::new(
            self.tables.clone(),
            Self::devices(self.single, samples, self.process.clone()),
        ));
        e.load(song)?;
        Ok(e)
    }

    /// A new empty song as the song constructor makes it, without a load: the state of the
    /// player's first song ([`Player::new`]), on this player's process globals.
    pub fn build_new(&self, samples: Option<Arc<SampleSet>>) -> Box<Engine> {
        Box::new(Engine::new(
            self.tables.clone(),
            Self::devices(self.single, samples, self.process.clone()),
        ))
    }

    /// [`Player::build`] and [`Command::Load`]. A refused song is not queued.
    pub fn load(&mut self, song: &Song, samples: Option<Arc<SampleSet>>) -> Result<(), LoadError> {
        let e = self.build(song, samples).map_err(LoadError::Refused)?;
        self.send(Command::Load(e)).map_err(LoadError::Queue)
    }

    /// [`Command::Mod`] with `samples`: the newest song's drum machines take them (song msg 19).
    pub fn set_mod(&mut self, samples: Arc<SampleSet>) -> Result<(), Command> {
        self.send(Command::Mod(Box::new(ModSwap::new(samples))))
    }

    /// [`Command::Preview`] with the startup sound of `samples` (slot 46, resource ID 1024, the
    /// mod record's `+184` that msg 58 plays: `sub_1001A030`, 0x1001A178 and 0x1001A2EB).
    pub fn startup_sound(&mut self, samples: &SampleSet) -> Result<(), Command> {
        self.send(Command::Preview(Box::new(Preview::new(
            samples.shared(STARTUP_ID),
        ))))
    }

    /// Queues a command (after dropping what the callback handed back). A full queue returns
    /// the command. A data block of the wrong length is refused here (the device would read
    /// past it).
    pub fn send(&mut self, mut c: Command) -> Result<(), Command> {
        self.collect_garbage();
        // the settings box keeps room for the 12 dedicated racks,
        // reserved here so the callback's sanitize and the
        // automation's rack creation never allocate (task-409)
        if let Command::StudioSettings(settings) = &mut c
            && settings.dedicated.capacity() < 12
        {
            settings.dedicated.reserve(12 - settings.dedicated.len());
        }
        // the callback took the spare Studio: build the next one
        // here, on the main thread, ahead of this command
        if self.studio_spare_wanted.swap(false, Ordering::Relaxed) {
            let spare = Command::StudioSpare(spare_studio());
            if let Err(rtrb::PushError::Full(_)) = self.commands.push(spare) {
                self.studio_spare_wanted.store(true, Ordering::Relaxed);
            }
        }
        if let Command::DeviceData { device, payload } = &c
            && payload.len() != device.data_len()
        {
            return Err(c);
        }
        if let Command::Pattern { device, bytes, .. } = &c
            && PatternShape::of(*device).map(|s| s.len) != Some(bytes.len())
        {
            return Err(c);
        }
        if let Command::Load(e) = &c {
            assert!(
                e.process_state().same(&self.process),
                "a song for this player is built by Player::build"
            );
        }
        self.commands.push(c).map_err(|rtrb::PushError::Full(c)| c)
    }

    /// Drops what the callback handed back; returns how many boxes.
    pub fn collect_garbage(&mut self) -> usize {
        let mut n = 0;
        while let Ok(g) = self.garbage.pop() {
            drop(g);
            n += 1;
        }
        n
    }

    /// The latest snapshot.
    pub fn snapshot(&mut self) -> &Snapshot {
        self.snapshot.read()
    }

    /// The current song's tracks as the callback last copied them ([`Tracks`]).
    pub fn tracks(&mut self) -> &Tracks {
        self.tracks.read()
    }
}

/// Adaptive DW CPU guard (Elton 16/12: DW froze his phone even at 2x;
/// unchecking DW stopped it; 18/12: the same on desktop at 4x — the
/// other machines crackled/crashed and the 303s did not sound). The
/// realtime callback measures each engine call against its real-time
/// budget; sustained overload steps DW down from the platform ceiling
/// (macOS/Linux 4x -> 2x -> 1x, Windows/Android/web 2x -> 1x) to the
/// ReBirth fallback, so the app never freezes or crackles because of
/// the circuit engine. Play retries one step up; nothing steps back
/// up while playing, so the level cannot oscillate.
/// Only a realtime output enables the measurement
/// (`Audio::enable_dw_adaptive`): offline renders keep full quality.
/// The web worklet has no clock of its own (its wasm imports
/// nothing), so the processor script measures each quantum and
/// feeds the previous one in (`AdaptiveDw::observe_quantum`).
#[derive(Default)]
struct AdaptiveDw {
    level: u8,
    over: u32,
    /// Web load window: render microseconds and frames accumulated
    /// until they cover an engine call (`observe_quantum`).
    window_us: u64,
    window_frames: u32,
    /// Frames until another web starvation step may fire (the 1 s
    /// cooldown of `starved`, counted in frames: wasm has no clock).
    starve_cooldown_frames: u32,
    /// Last starvation step-down (cooldown between gap events; the
    /// starvation caller is Android-only).
    #[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]
    last_starve_step: Option<std::time::Instant>,
}

/// The realtime DW oversampling ceiling: 2x on Android/web (CPU) and
/// Windows (its dist rack builds at opt-level 0, so 4x plus the rack
/// overran Elton's callback), 4x on macOS/Linux. This is player-only:
/// plugin bounce/export keep the engine's 4x desktop default.
fn dw_ceiling() -> usize {
    dw_ceiling_for(
        cfg!(target_os = "windows"),
        cfg!(target_os = "android"),
        cfg!(target_arch = "wasm32"),
    )
}

fn dw_ceiling_for(windows: bool, android: bool, wasm: bool) -> usize {
    if windows || android || wasm { 2 } else { 4 }
}

/// The ceiling actually applied to an engine: the realtime ceiling only
/// when the adaptive guard is on. Plugin bounce, radio and other offline
/// Audio paths keep the engine default (4x desktop, 2x Android/web), so
/// a Windows bounce does not drop to the realtime 2x ceiling on load or
/// on a DW toggle.
fn dw_applied_ceiling(adaptive_on: bool, windows: bool, android: bool, wasm: bool) -> usize {
    if adaptive_on {
        dw_ceiling_for(windows, android, wasm)
    } else if android || wasm {
        2
    } else {
        4
    }
}

impl AdaptiveDw {
    /// The last level: the ReBirth fallback (4x/2x/1x/off is levels
    /// 0..3; a 2x ceiling is 0..2).
    fn max_level() -> u8 {
        if dw_ceiling() >= 4 { 3 } else { 2 }
    }

    /// Feed one call's load (render time / budget). Returns the new level
    /// when sustained overload forces a step down. Overload accumulates
    /// with decay instead of resetting on one light call: in the
    /// background (screen off / minimized, Elton 16/12) heavy and light
    /// calls alternate as the CPU governor throttles, and the old
    /// reset-on-light rule never reached the threshold, so DW stayed at
    /// 2x and crackled until unchecked.
    fn observe(&mut self, load: f64, call_frames: usize) -> Option<u8> {
        if self.level >= Self::max_level() {
            self.over = 0;
            return None;
        }
        if load >= 1.0 {
            // The deadline is already missed: two such calls step down
            // instead of crackling for ~0.25 s at each level first.
            self.over += 12;
        } else if load >= 0.85 {
            self.over += 6;
        } else if load >= 0.6 {
            self.over += 2;
        } else {
            self.over = self.over.saturating_sub(1);
        }
        // ~0.25 s of overloaded engine calls at 44.1 kHz
        if self.over * call_frames.max(1) as u32 >= 22_050 {
            self.over = 0;
            self.level += 1;
            return Some(self.level);
        }
        None
    }

    /// The audio callback arrived far later than the frames it last
    /// handed out last (process frozen/throttled in the background):
    /// the render-time measure cannot see this starvation, because the
    /// render itself is fast once the CPU wakes. Step DW down at once
    /// (one level per event, 1 s cooldown); ReBirth is the floor and
    /// plays clean in the background.
    #[cfg(any(target_os = "android", test))]
    fn starved(&mut self, gap: std::time::Duration, expected: std::time::Duration) -> Option<u8> {
        if self.level >= Self::max_level()
            || gap <= expected * 2 + std::time::Duration::from_millis(50)
        {
            return None;
        }
        let now = std::time::Instant::now();
        if self
            .last_starve_step
            .is_some_and(|t| now.duration_since(t) < std::time::Duration::from_secs(1))
        {
            return None;
        }
        self.last_starve_step = Some(now);
        self.over = 0;
        self.level += 1;
        Some(self.level)
    }

    /// One web render quantum's measurements, taken by the processor
    /// script around the previous `process()` call: how long it took
    /// (`render_us`) and how long after the one before it started
    /// (`period_us`), for a quantum of `frames` at `rate` Hz.
    /// `u32::MAX` is unknown (the first quantum, a restarted node).
    /// Returns the new level when a step down is due, as `observe`.
    ///
    /// A quantum alone is too short to judge (128 frames, and the
    /// engine renders a whole call only every eighth one), so the
    /// render time accumulates until the window covers an engine
    /// call, then feeds `observe` the window's load. A period far
    /// beyond the quantum's span is starvation the render time
    /// cannot see (the thread was not scheduled), as in `starved`:
    /// one step at once, then a 1 s cooldown counted in frames.
    fn observe_quantum(
        &mut self,
        render_us: u32,
        period_us: u32,
        frames: usize,
        rate: u32,
    ) -> Option<u8> {
        if frames == 0 || rate == 0 {
            return None;
        }
        self.starve_cooldown_frames = self
            .starve_cooldown_frames
            .saturating_sub(frames.min(u32::MAX as usize) as u32);
        let expected_us = frames as u64 * 1_000_000 / rate as u64;
        if period_us != u32::MAX
            && period_us as u64 > 2 * expected_us + 50_000
            && self.starve_cooldown_frames == 0
            && self.level < Self::max_level()
        {
            self.starve_cooldown_frames = rate;
            self.window_us = 0;
            self.window_frames = 0;
            self.over = 0;
            self.level += 1;
            return Some(self.level);
        }
        if render_us == u32::MAX {
            return None;
        }
        self.window_us += render_us as u64;
        self.window_frames += frames.min(u32::MAX as usize) as u32;
        if self.window_frames < CALL_FRAMES as u32 {
            return None;
        }
        let budget_us = self.window_frames as f64 * 1_000_000.0 / rate as f64;
        let load = self.window_us as f64 / budget_us;
        let window = self.window_frames as usize;
        self.window_us = 0;
        self.window_frames = 0;
        self.observe(load, window)
    }
}

impl Audio {
    /// This audio feeds a realtime output: the adaptive DW guard may
    /// measure render load and step the oversampling down (see
    /// `AdaptiveDw`). Offline renders never enable it.
    pub(crate) fn enable_dw_adaptive(&mut self) {
        self.dw_adaptive_on = true;
        self.dw_adaptive_external = false;
        // Apply the realtime ceiling now: a Windows engine is born at
        // the 4x desktop default and must not play its first song there
        // while waiting for a load/toggle to apply the level.
        self.apply_dw_level();
    }

    /// [`Audio::enable_dw_adaptive`] for the web worklet: the
    /// processor script times the quanta and feeds them back
    /// (`Audio::dw_observe_quantum`); `render_call` does not time
    /// itself.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn enable_dw_adaptive_external(&mut self) {
        self.enable_dw_adaptive();
        self.dw_adaptive_external = true;
    }

    /// Apply the adaptive DW level to current + pending engines.
    fn apply_dw_level(&mut self) {
        // level 0 is the platform ceiling (see `dw_ceiling`);
        // each step halves it, the last level is the ReBirth fallback.
        // Toggling DW resets the level, so it must not drop the ceiling.
        let ceiling = dw_applied_ceiling(
            self.dw_adaptive_on,
            cfg!(target_os = "windows"),
            cfg!(target_os = "android"),
            cfg!(target_arch = "wasm32"),
        );
        let (on, factor) = match self.dw_adaptive.level {
            0 => (self.dw303, ceiling),
            1 => (self.dw303, (ceiling / 2).max(1)),
            2 if ceiling >= 4 => (self.dw303, 1),
            _ => (false, 1),
        };
        self.current.set_dw_factor(factor);
        self.current.set_dw303(on);
        if let Some(p) = &mut self.pending {
            p.set_dw_factor(factor);
            p.set_dw303(on);
        }
    }

    /// Android background starvation (see `AdaptiveDw::starved`):
    /// called by the output callback with the gap since the last one.
    #[cfg(target_os = "android")]
    #[allow(dead_code)] // caller is the Android output (APK branch)
    pub(crate) fn dw_callback_starved(
        &mut self,
        gap: std::time::Duration,
        expected: std::time::Duration,
    ) {
        if self.dw303 && self.dw_adaptive.starved(gap, expected).is_some() {
            self.apply_dw_level();
        }
    }

    /// The web worklet's measurement of its previous quantum (see
    /// `AdaptiveDw::observe_quantum`), fed before the next one
    /// renders, so a step down lands between quanta, never inside
    /// one. Only a realtime output that enabled the guard and has
    /// DW selected steps down; the 2x web ceiling stands while the
    /// load fits, so an unstarved webapp sounds exactly as before.
    pub(crate) fn dw_observe_quantum(
        &mut self,
        render_us: u32,
        period_us: u32,
        frames: usize,
        rate: u32,
    ) {
        if self.dw_adaptive_on
            && self.dw_adaptive_external
            && self.dw303
            && self
                .dw_adaptive
                .observe_quantum(render_us, period_us, frames, rate)
                .is_some()
        {
            self.apply_dw_level();
        }
    }

    /// Fills `out` (interleaved stereo int16 at 44.1 kHz, `out.len() / 2` frames) with the
    /// engine's output, running an engine call whenever the last one is used up.
    pub fn render_i16(&mut self, out: &mut [i16]) {
        self.pull(out.len() / 2, |i, l, r| {
            out[2 * i] = l;
            out[2 * i + 1] = r;
        });
    }

    /// [`Audio::render_i16`] as f32 (`x / 32768`, exact).
    pub fn render_f32(&mut self, out: &mut [f32]) {
        self.pull(out.len() / 2, |i, l, r| {
            out[2 * i] = l as f32 / 32768.0;
            out[2 * i + 1] = r as f32 / 32768.0;
        });
    }

    fn pull(&mut self, frames: usize, mut put: impl FnMut(usize, i16, i16)) {
        let mut i = 0;
        while i < frames {
            if self.pos == self.call_frames {
                self.call();
            }
            let n = (self.call_frames - self.pos).min(frames - i);
            for k in 0..n {
                let s = 2 * (self.pos + k);
                put(i + k, self.buf[s], self.buf[s + 1]);
            }
            self.pos += n;
            i += n;
        }
    }

    /// One engine call: the queued commands, then the call's frames, then the snapshot.
    fn call(&mut self) {
        self.drain();
        self.render_call();
    }

    /// The first step of an engine call: applies the commands queued by the UI side, in order,
    /// while the next one fits the garbage queue ([`Audio::room_for`]): one that does not waits,
    /// with the ones queued after it, for the UI side to collect.
    pub fn drain(&mut self) {
        while let Ok(c) = self.commands.peek() {
            if !self.room_for(c) {
                break;
            }
            let Ok(c) = self.commands.pop() else { break };
            self.apply(c);
        }
    }

    /// Applies a command at once, from the callback's own thread (a plugin's host events),
    /// as a queued one would be applied at the start of a call. Refused (given back) only when
    /// it does not fit the garbage queue ([`Audio::room_for`]): never a command that carries
    /// no box (task-225).
    pub fn apply_now(&mut self, c: Command) -> Result<(), Command> {
        if !self.room_for(&c) {
            return Err(c);
        }
        self.apply(c);
        Ok(())
    }

    /// Whether the garbage queue has room for what applying `c` now lets go of (task-225):
    ///
    /// - a command that carries no box and replaces none lets go of nothing: it always fits;
    /// - [`Command::Play`] while a song is pending switches to it and lets go of the current song:
    ///   one slot;
    /// - a command that carries a box ([`Command::DeviceData`], [`Command::Pattern`],
    ///   [`Command::Mod`], [`Command::Preview`], [`Command::Load`]) lets go of at most
    ///   [`GARBAGE_PER_COMMAND`]; it takes that many free slots, and one more while a song is
    ///   pending, kept for that song's Play.
    ///
    /// So while a song is pending one slot is always free: a load that makes a song pending
    /// (the current one plays, none was pending) lets go of nothing, a box command applied
    /// while one is pending lets go of at most [`GARBAGE_PER_COMMAND`] of the
    /// `GARBAGE_PER_COMMAND + 1` free slots it took, and only `Play` ends the wait. Every
    /// command that carries no box, `Play` included, fits whatever the UI side has collected.
    pub fn room_for(&self, c: &Command) -> bool {
        let pending = self.pending.is_some() as usize;
        let need = match c {
            Command::Play => pending,
            Command::DeviceData { .. }
            | Command::Pattern { .. }
            | Command::Mod(_)
            | Command::Preview(_)
            | Command::LiveTracks(_)
            | Command::InitSong(_)
            | Command::InitLoop(_)
            | Command::UndoInit
            | Command::Load(_)
            | Command::StudioSettings(_)
            | Command::StudioSample { .. } => GARBAGE_PER_COMMAND + pending,
            _ => 0,
        };
        self.garbage.slots() >= need
    }

    /// The garbage queue's free slots: what the callback can still hand back before the UI
    /// side collects.
    pub fn garbage_room(&self) -> usize {
        self.garbage.slots()
    }

    /// The rest of an engine call, after [`Audio::drain`]: renders the call's frames, mixes the
    /// preview player and publishes the snapshot. Returns the call's output (interleaved stereo
    /// int16, `2 * call_frames` samples). A caller that renders this way does not also use
    /// [`Audio::render_i16`] or [`Audio::render_f32`], which would hand the call out again.
    pub fn render_call(&mut self) -> &[i16] {
        #[cfg(not(target_arch = "wasm32"))]
        let t0 = (self.dw_adaptive_on && !self.dw_adaptive_external && self.dw303)
            .then(std::time::Instant::now);
        // a faulting call writes nothing (`Engine::fault`): silence rather than the last call
        self.buf.fill(0);
        let faults = self.faults();
        // the routing is the player's, so a song loaded or switched to keeps it
        self.current.frame.routing = self.routing;
        match &mut self.taps {
            None => self.current.render(&mut self.buf[..], self.call_frames),
            Some(t) => self
                .current
                .render_taps(&mut self.buf[..], self.call_frames, t),
        }
        if self.faults() != faults {
            self.buf.fill(0);
            if let Some(t) = &mut self.taps {
                t.fill(0.0);
            }
        }
        // the preview player, after the song (`SafeSoundCallback` step 4)
        if self.preview_on
            && let Some(p) = &self.preview
        {
            let audio = p.sample.audio();
            self.preview_pos = mix_preview(&mut self.buf[..], audio, self.preview_pos);
            if self.preview_pos == audio.len() {
                self.preview_on = false;
            }
        }
        self.pos = 0;
        self.frames += self.call_frames as u64;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t0) = t0 {
            let budget = self.call_frames as f64 / 44_100.0;
            let load = t0.elapsed().as_secs_f64() / budget;
            if self.dw_adaptive.observe(load, self.call_frames).is_some() {
                self.apply_dw_level();
            }
        }
        self.publish();
        &self.buf
    }

    fn faults(&self) -> u64 {
        self.current.fault().map_or(0, |f| f.calls)
    }

    fn throw(&mut self, g: Garbage) {
        // `drain` and `apply_now` apply a command only when `room_for` finds a slot for each
        // box it lets go of (a Play while a song is pending takes the slot kept for it)
        if let Err(rtrb::PushError::Full(g)) = self.garbage.push(g) {
            // unreachable; leak rather than free memory in the callback
            std::mem::forget(g);
        }
    }

    /// The song the commands address: the pending one, else the current one.
    fn target(&mut self) -> &mut Engine {
        match &mut self.pending {
            Some(p) => p,
            None => &mut self.current,
        }
    }

    /// The spare Studio, for a settings box or a wave that
    /// arrives before any Studio exists: built on the main
    /// thread, never here (task-409). The fallback build stays
    /// for the path where the main thread has not replenished
    /// yet (the web worklet's first wave); it asks for a spare
    /// either way.
    fn take_spare_studio(&mut self) -> Box<studio::Studio> {
        self.studio_spare_wanted.store(true, Ordering::Relaxed);
        self.studio_spare.take().unwrap_or_else(spare_studio)
    }

    fn apply(&mut self, c: Command) {
        match c {
            Command::Play => {
                if self.dw_adaptive.level > 0 {
                    self.dw_adaptive.level -= 1;
                    self.apply_dw_level();
                }
                if let Some(new) = self.pending.take() {
                    self.switch(new);
                } else {
                    self.current.play();
                }
            }
            Command::Stop => self.target().stop(),
            Command::Locate(t) => self.target().locate(t),
            Command::Position(p) => self.target().set_position(p),
            Command::NoteClock(c) => self.target().set_note_clock(c),
            Command::Relocate(d) => self.target().relocate_device(d),
            Command::Note {
                device,
                note,
                velocity,
            } => self.target().live_note(device, note, velocity),
            Command::NotesOff(device) => self.target().live_notes_off(device),
            Command::LiveControl { device, control } => self.target().live_control(device, control),
            Command::LiveHit {
                device,
                note,
                velocity,
            } => self.target().live_hit(device, note, velocity),
            Command::Gate { device, gate } => self.target().set_gate(device, gate),
            Command::SongMode(on) => self.target().set_song_mode(on as u8),
            Command::Record(on) => self.target().set_record(on as u8),
            Command::LoopOn(on) => self.target().set_loop_on(on as u8),
            Command::LoopStart(t) => self.target().set_loop_start(t),
            Command::LoopEnd(t) => self.target().set_loop_end(t),
            Command::Tempo(t) => self.target().set_tempo(t),
            Command::Shuffle(v) => self.target().set_shuffle(v),
            Command::Vintage(on) => self.target().set_vintage(on as u8),
            Command::Dw303(on) => {
                self.dw303 = on;
                self.dw_adaptive = AdaptiveDw::default();
                self.apply_dw_level();
            }
            Command::DwSub303(on) => {
                self.dw_sub303 = on;
                self.current.set_dw_sub303(on);
                if let Some(p) = &mut self.pending {
                    p.set_dw_sub303(on);
                }
            }
            Command::InitSong(snapshot) => {
                if let Some(old) = self.target().keep_undo(snapshot) {
                    self.throw(Garbage::Pool(old));
                }
                self.target().init_song();
            }
            Command::InitLoop(snapshot) => {
                if let Some(old) = self.target().keep_undo(snapshot) {
                    self.throw(Garbage::Pool(old));
                }
                self.target().init_loop();
            }
            Command::UndoInit => {
                if let Some(old) = self.target().undo_init() {
                    self.throw(Garbage::Pool(old));
                }
            }
            Command::Param {
                device,
                ctrl,
                value,
            } => self.target().set_param(device, ctrl, value),
            Command::Master(v) => self.target().frame.devices.mixer.set_master(v),
            Command::ChannelEnabled { channel, on } => self
                .target()
                .frame
                .devices
                .mixer
                .set_enabled(channel as usize, on as u8),
            Command::DeviceData { device, payload } => {
                if payload.len() == device.data_len() {
                    self.target().device_data(device, &payload);
                }
                self.throw(Garbage::Bytes(payload));
            }
            Command::DeviceParam {
                device,
                ctrl,
                value,
            } => self.target().device_param(device, ctrl, value),
            Command::MixerGlobal { id, value } => self.target().mixer_global(id, value),
            Command::MixerChannel {
                channel,
                field,
                value,
            } => self.target().mixer_channel(channel, field, value),
            Command::MasterBus { param, value } => self.target().master_bus_param(param, value),
            Command::MachineStrip {
                machine,
                param,
                value,
            } => self.target().machine_strip_param(machine, param, value),
            Command::VoiceStrip {
                voice,
                param,
                value,
            } => self.target().voice_strip_param(voice, param, value),
            Command::MasterRack { param, value } => self.target().master_rack_param(param, value),
            Command::PatternField {
                device,
                pattern,
                field,
                value,
            } => self.target().pattern_field(device, pattern, field, value),
            Command::PatternHeader {
                device,
                pattern,
                header,
            } => self.target().pattern_header(device, pattern, header),
            Command::Pattern {
                device,
                pattern,
                bytes,
            } => {
                self.target().pattern(device, pattern, &bytes);
                self.throw(Garbage::Bytes(bytes));
            }
            Command::StepField {
                device,
                pattern,
                step,
                field,
                value,
            } => self
                .target()
                .step_field(device, pattern, step, field, value),
            Command::Step {
                device,
                pattern,
                step,
                bytes,
            } => {
                if let Some(s) = PatternShape::of(device) {
                    self.target().step(device, pattern, step, &bytes[..s.step]);
                }
            }
            Command::Load(mut new) => {
                self.loads += 1;
                new.set_dw303(self.dw303);
                new.set_dw_sub303(self.dw_sub303);
                self.activate(new);
            }
            Command::Mod(mut m) => {
                let ModSwap { samples, retired } = &mut *m;
                self.target().set_samples(samples, retired);
                self.throw(Garbage::Mod(m));
            }
            Command::StudioSettings(settings) => {
                let spare = if self.target().frame.studio.is_none() {
                    Some(self.take_spare_studio())
                } else {
                    None
                };
                let old = {
                    let engine = self.target();
                    let old = match &mut engine.frame.studio {
                        None => {
                            // the spare Studio, built on the main
                            // thread (task-409)
                            let mut studio = spare.expect("taken above");
                            let old = studio.replace_settings(settings);
                            engine.frame.studio = Some(studio);
                            old
                        }
                        Some(studio) => studio.replace_settings(settings),
                    };
                    engine.frame.sync_studio_drum_banks();
                    // Fase 1 / T9.1 + Passo 4: the rack's modules ride the settings box;
                    // rebuild the frame's slots from them (a no-op when the list is
                    // unchanged, and empty for every old session, so nothing sounds).
                    // unchanged list: no clone on the audio thread
                    // (task-409); a changed list is the editor's
                    // rebuild, built here as before
                    let unchanged =
                        engine.frame.studio.as_ref().is_some_and(|studio| {
                            engine.frame.modules_match(&studio.settings.modules)
                        }) || (engine.frame.studio.is_none() && engine.frame.modules_match(&[]));
                    if !unchanged {
                        let modules = engine
                            .frame
                            .studio
                            .as_ref()
                            .map(|studio| studio.settings.modules.clone())
                            .unwrap_or_default();
                        engine.frame.set_modules(&modules, None, &|_| None);
                    }
                    // Module 5, Passo 5 + best-of-three P0-7: the
                    // dedicated racks and the bitcrusher ride the
                    // same box, after the modules (a removed
                    // module's rack state is pruned with it); read
                    // in place, no clone (task-409)
                    engine.frame.sync_studio_fx();
                    old
                };
                self.throw(Garbage::Settings(old));
            }
            Command::DedicatedFx { owner, knob, value } => {
                // in place in the settings box (its list reserves
                // the 12 racks up front), then the frame follows
                // without a clone (task-409)
                let frame = &mut self.target().frame;
                if let Some(studio) = frame.studio.as_mut() {
                    let specs = &mut studio.settings.dedicated;
                    match specs.iter_mut().find(|s| s.owner == owner) {
                        Some(spec) => spec.settings.set_knob(knob, value),
                        None => specs.push(studio::DedicatedFxSpec {
                            owner,
                            settings: {
                                let mut s = studio::DedicatedFxSettings::default();
                                s.set_knob(knob, value);
                                s
                            },
                        }),
                    }
                    frame.sync_studio_fx();
                }
            }
            Command::ModuleMidi { module, events } => {
                let engine = self.target();
                for event in events.iter().copied() {
                    let midi = match event.message {
                        crate::midi::Message::NoteOn {
                            channel,
                            note,
                            velocity,
                        } => orb_engine::rack::MidiEvent {
                            frame: event.frame,
                            channel,
                            note,
                            velocity,
                            on: true,
                        },
                        crate::midi::Message::NoteOff {
                            channel,
                            note,
                            velocity,
                        } => orb_engine::rack::MidiEvent {
                            frame: event.frame,
                            channel,
                            note,
                            velocity,
                            on: false,
                        },
                        _ => continue,
                    };
                    engine.module_midi(module, midi);
                }
            }
            Command::SamplerReverb(value) => {
                if let Some(studio) = self.target().frame.studio.as_mut() {
                    studio.settings.sampler_bus.reverb_send = value as f64 / 127.0;
                }
            }
            Command::StudioParam { param, value } => {
                let engine = self.target();
                let changed = match engine.frame.studio.as_mut() {
                    Some(studio) => param.set(&mut studio.settings, value),
                    None => false,
                };
                if changed {
                    // the dedicated list or the bitcrusher: the
                    // frame's own copies follow the settings, read
                    // in place — the clone here was the 409
                    // (task-409)
                    engine.frame.sync_studio_fx();
                }
            }
            Command::StudioAudition { lane, step } => {
                if let Some(s) = self.target().frame.studio.as_mut() {
                    s.sampler
                        .audition(usize::from(lane).min(studio::sampler::LANES - 1), step);
                }
            }
            Command::StudioSample { lane, wave } => {
                let lane =
                    usize::from(lane).min(studio::sampler::LANES + studio::sampler::ALT_COUNT - 1);
                // The wave's Studio, built if absent: the first sample can arrive before any
                // StudioSettings (the web's boot message rides a transport whose port only
                // connects at the first gesture, which drops it), and a picked wave must not
                // be lost to "no Studio yet".
                if wave.is_some() && self.target().frame.studio.is_none() {
                    let studio = self.take_spare_studio();
                    self.target().frame.studio = Some(studio);
                }
                let old = self.target().frame.studio.as_mut().and_then(|s| {
                    if lane >= studio::sampler::LANES {
                        s.sampler.replace_alt(lane - studio::sampler::LANES, wave)
                    } else {
                        s.sampler.replace(lane, wave)
                    }
                });
                if let Some(old) = old {
                    self.throw(Garbage::Wave(old));
                }
            }
            Command::StudioSpare(studio) => {
                // a spare already waiting (two replenishes raced):
                // the older one goes back through the garbage queue
                if let Some(old) = self.studio_spare.replace(studio) {
                    self.throw(Garbage::Studio(old));
                }
            }
            Command::Preview(p) => {
                if let Some(old) = self.preview.replace(p) {
                    self.throw(Garbage::Preview(old));
                }
                self.preview_pos = 0;
                self.preview_on = true;
            }
            Command::PreviewStop => self.preview_on = false,
            Command::LiveTracks(t) => {
                if let Some(old) = self.live_tracks.replace(t) {
                    self.throw(Garbage::LiveTracks(old));
                }
            }
        }
    }

    /// Top-level msg 53, `sub_1001BDA4`: the new song becomes the pending one (0x1001BDB6); unless
    /// the current song plays (0x1001BDC7), slot 6 runs on the current song (0x1001BDD0; of it
    /// only the delay's refill of the shared line outlives the song) and the new song becomes
    /// current (`sub_1001BD24`).
    fn activate(&mut self, new: Box<Engine>) {
        if let Some(old) = self.pending.take() {
            self.throw(Garbage::Engine(old));
        }
        if self.current.playing() {
            self.pending = Some(new);
        } else {
            self.current.frame.devices.silence_all();
            self.make_current(new);
        }
    }

    /// Msg 35 `{1,1}` on the pending song, `sub_1001BE74`: when the current song plays it is
    /// halted (`sub_100218A0`, 0x1001BEB1) and gets slot 6 (0x1001BECB); the new song is started
    /// (0x1001BF23: the play body 0x1001F7E4) and made current (0x1001BF07).
    fn switch(&mut self, mut new: Box<Engine>) {
        if self.current.playing() {
            self.current.halt();
            self.current.frame.devices.silence_all();
        }
        new.play();
        self.make_current(new);
    }

    fn make_current(&mut self, mut new: Box<Engine>) {
        // The 3-M4T1C sampler is app state, not song state: it rides across loads, and
        // the engine it leaves behind carries no Studio (its garbage stays cheap).
        if new.frame.studio.is_none() {
            new.frame.studio = self.current.frame.studio.take();
        }
        let old = std::mem::replace(&mut self.current, new);
        self.throw(Garbage::Engine(old));
        self.generation += 1;
        // a loaded engine starts at platform defaults; the adaptive level wins
        #[cfg(not(target_arch = "wasm32"))]
        self.apply_dw_level();
    }

    fn publish(&mut self) {
        let e = &self.current;
        let f = &e.frame;
        let g = &f.seq.globals;
        let s = self.snapshot.input_buffer_mut();
        s.frames = self.frames;
        s.generation = self.generation;
        s.pending = self.pending.is_some();
        s.tick = f.seq.tick_pos();
        s.loops = f.seq.loops;
        s.playing = g.play != 0;
        s.recording = g.byte2 != 0;
        s.song_mode = g.song_mode != 0;
        s.loop_on = g.loop_on != 0;
        s.loop_start = g.loop_start;
        s.loop_end = g.loop_end;
        s.tempo = g.tempo;
        s.shuffle = g.shuffle;
        s.vintage = f.vintage;
        s.dw_level = self.dw_adaptive.level;
        s.mixer = f.devices.mixer.live;
        for (m, ch) in s.channel_meters.iter_mut().zip(&f.state.channels) {
            *m = ch.meter;
        }
        s.master_meters = f.state.master_meter;
        s.crush_peak = f.crush_peak();
        s.master_peak = f.master_meter();
        s.channel_peak = f.channel_meter();
        s.lufs = f.mastering_meter();
        s.sampler_bar = f.state.sampler_bar;
        s.sampler_step = f.state.sampler_step;
        for (p, d) in s.patterns.iter_mut().zip(&f.devices.channels) {
            *p = d.playing_pattern();
        }
        for (v, d) in s.sounding.iter_mut().zip(&f.devices.channels) {
            *v = d.sounding();
        }
        for (v, d) in s.gate_closed.iter_mut().zip(&f.devices.channels) {
            *v = d.gate().closed();
        }
        let d = &f.devices;
        s.live[0] = LiveBlock::default();
        for (c, dev) in d.channels.iter().enumerate() {
            s.live[1 + c].set(dev.live());
        }
        s.live[Device::Delay as usize].set(d.delay.live());
        s.live[Device::Distortion as usize].set(d.dist.live());
        s.live[Device::Pcf as usize].set(d.pcf.live());
        s.live[Device::Compressor as usize].set(d.comp.live());
        let sm = s.song_mode;
        s.saved[0] = LiveBlock::default();
        for (c, dev) in d.channels.iter().enumerate() {
            s.saved[1 + c].set(dev.saved_block(sm));
        }
        s.saved[Device::Delay as usize].set(d.delay.saved_block(sm));
        s.saved[Device::Distortion as usize].set(d.dist.saved_block(sm));
        s.saved[Device::Pcf as usize].set(d.pcf.saved_block(sm));
        s.saved[Device::Compressor as usize].set(d.comp.saved_block(sm));
        s.saved_mixer = d.mixer.saved(sm);
        s.faulted_calls = e.fault().map_or(0, |f| f.calls);
        s.output_errors = self.output_errors;
        s.host_sync = self.host_sync;
        s.midi_in = self.midi_in;
        self.last = *s;
        self.snapshot.publish();
        // the tracks, when they changed: copied into lists that have the room
        let now = (self.generation, f.seq.revision);
        if self.tracks_published != Some(now) {
            let t = self.tracks.input_buffer_mut();
            t.generation = now.0;
            t.revision = now.1;
            t.merges = f.seq.merges;
            t.events.copy_tracks_from(&f.seq.pool);
            self.tracks.publish();
            self.tracks_published = Some(now);
        }
    }

    /// The current song (for tests and diagnostics; the UI reads the [`Snapshot`]).
    pub fn current(&self) -> &Engine {
        &self.current
    }

    /// The live MIDI output's tracks ([`Command::LiveTracks`]), if the plugin sent any.
    pub fn live_tracks(&self) -> Option<&live_out::LiveTracks> {
        self.live_tracks.as_deref()
    }

    /// The song the commands address: the pending one, else the current one.
    pub fn newest(&self) -> &Engine {
        self.pending.as_deref().unwrap_or(&self.current)
    }

    /// A loaded song waits for Play (the current one plays).
    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// The frames of one engine call.
    pub fn call_frames(&self) -> usize {
        self.call_frames
    }

    /// The current song, mutable (for tests, and for reading the empty song `Player::new`
    /// builds, e.g. its pattern arrays, before the callback runs; the callback is the only
    /// other user).
    pub fn current_mut(&mut self) -> &mut Engine {
        &mut self.current
    }

    /// The preview player's state: its position in frames while it plays, `None` when it does
    /// not (for tests and diagnostics).
    pub fn preview_position(&self) -> Option<usize> {
        self.preview_on.then_some(self.preview_pos)
    }

    /// The songs loaded so far ([`Command::Load`] applied, whether the song became current or
    /// pending): a change means [`Audio::newest`] is another song.
    pub fn loads(&self) -> u64 {
        self.loads
    }

    /// The output of the last engine call, as [`Audio::render_call`] returned it.
    pub fn output(&self) -> &[i16] {
        &self.buf
    }

    /// Makes every later engine call also render the per-channel taps (task-256, the
    /// plugin's per-device outputs; [`Engine::render_taps`]). Allocates: call it before the
    /// callback side goes to the audio thread. The int16 output does not change.
    pub fn enable_taps(&mut self) {
        if self.taps.is_none() {
            self.taps = Some(vec![0.0; TAP_WIDTH * self.call_frames].into_boxed_slice());
        }
    }

    /// The output routing of the later engine calls (task-300, the plugin's Options > Output
    /// Routing; [`orb_engine::frame::Frame::routing`]), whatever song plays. Allocates nothing.
    pub fn set_routing(&mut self, r: OutputRouting) {
        self.routing = r;
    }

    /// The per-channel taps of the last engine call ([`Audio::enable_taps`]): frame i of
    /// channel c (0 303-1, 1 303-2, 2 808, 3 909) is `[TAP_WIDTH * i + c]`, the channel's mono
    /// bus after its inserts and before its level, pan and on switch, f32 (full scale 1.0, not
    /// clamped); from `TAP_808` the drum machines' own outputs (task-300,
    /// [`orb_engine::frame::Taps`]). Zero for a faulting call. `None` while not enabled. The
    /// preview player is not in them.
    pub fn taps(&self) -> Option<&[f32]> {
        self.taps.as_deref()
    }

    /// The snapshot the last engine call published (the callback's own copy).
    pub fn last_snapshot(&self) -> &Snapshot {
        &self.last
    }

    /// Sets [`Snapshot::host_sync`] for the next snapshots.
    pub fn set_host_sync(&mut self, on: bool) {
        self.host_sync = on;
    }

    /// Counts `n` MIDI messages received into [`Snapshot::midi_in`].
    pub fn midi_received(&mut self, n: u64) {
        self.midi_in = self.midi_in.wrapping_add(n);
    }

    /// A device callback output silence because the resampler failed.
    pub(crate) fn output_error(&mut self) {
        self.output_errors += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::mix_preview;

    /// `add esi, 80000000h; adc esi, 80000000h; sar esi, 1` (0x1001AF7E) for one 32-bit value.
    fn original_half(s: i32) -> i32 {
        let (a, c1) = (s as u32).overflowing_add(0x8000_0000);
        let b = a.wrapping_add(0x8000_0000).wrapping_add(c1 as u32);
        (b as i32) >> 1
    }

    #[test]
    fn the_half_rounds_toward_zero_as_the_original() {
        for s in i16::MIN..=i16::MAX {
            let mut buf = [0i16; 2];
            mix_preview(&mut buf, &[s], 0);
            assert_eq!(buf[0] as i32, original_half(s as i32), "s = {s}");
            assert_eq!(buf[0], buf[1]);
        }
        let mut buf = [0i16; 8];
        mix_preview(&mut buf, &[-3, -1, 1, 3], 0);
        assert_eq!(buf, [-1, -1, 0, 0, 0, 0, 1, 1]);
    }

    #[test]
    fn left_and_right_saturate_each() {
        let mut buf = [32_000, -32_000, -32_000, 32_000, 100, -100];
        let end = mix_preview(&mut buf, &[32_767, -32_768, 5], 0);
        assert_eq!(end, 3);
        // +16383: L saturates, R does not; -16384: L saturates, R does not; +2 on both
        assert_eq!(buf, [32_767, -15_617, -32_768, 15_616, 102, -98]);
    }

    #[test]
    fn it_mixes_what_is_left_and_no_more() {
        let audio = [2i16, 4, 6, 8, 10];
        // a two-frame buffer from position 1: frames 1 and 2
        let mut buf = [0i16; 4];
        assert_eq!(mix_preview(&mut buf, &audio, 1), 3);
        assert_eq!(buf, [2, 2, 3, 3]);
        // the last two frames into a longer buffer: the rest of it untouched
        let mut buf = [7i16; 8];
        assert_eq!(mix_preview(&mut buf, &audio, 3), 5);
        assert_eq!(buf, [11, 11, 12, 12, 7, 7, 7, 7]);
        // at the end: nothing
        assert_eq!(mix_preview(&mut buf, &audio, 5), 5);
        assert_eq!(mix_preview(&mut buf, &[], 0), 0);
    }
    #[test]
    fn adaptive_dw_steps_down_only_on_sustained_overload() {
        // A missed deadline steps down after two calls, not ~0.25 s.
        let mut severe = super::AdaptiveDw::default();
        assert_eq!(severe.observe(1.2, 1024), None);
        assert_eq!(severe.observe(1.2, 1024), Some(1));
        let mut a = super::AdaptiveDw::default();
        // light load never steps down
        for _ in 0..100 {
            assert_eq!(a.observe(0.3, 1024), None);
        }
        // alternating heavy/light (background throttling) still steps down
        let mut b = super::AdaptiveDw::default();
        let mut stepped = None;
        for _ in 0..40 {
            stepped = stepped.or(b.observe(0.95, 1024));
            stepped = stepped.or(b.observe(0.2, 1024));
        }
        assert_eq!(stepped, Some(1));
        // sustained overload steps down fast
        let mut stepped = None;
        for _ in 0..4 {
            stepped = stepped.or(a.observe(0.95, 1024));
        }
        assert_eq!(stepped, Some(1));
        // And on down to the ReBirth fallback, then stops.
        let mut stepped = None;
        for _ in 0..120 {
            stepped = a.observe(0.95, 1024).or(stepped);
        }
        assert_eq!(stepped, Some(super::AdaptiveDw::max_level()));
        assert_eq!(a.observe(0.95, 1024), None);
    }
    #[test]
    fn realtime_dw_ceiling_is_2x_on_windows_android_and_web() {
        assert_eq!(super::dw_ceiling_for(true, false, false), 2);
        assert_eq!(super::dw_ceiling_for(false, true, false), 2);
        assert_eq!(super::dw_ceiling_for(false, false, true), 2);
        assert_eq!(super::dw_ceiling_for(false, false, false), 4);
        // Offline/plugin/radio on Windows keep the 4x engine default.
        assert_eq!(super::dw_applied_ceiling(false, true, false, false), 4);
        assert_eq!(super::dw_applied_ceiling(true, true, false, false), 2);
        assert_eq!(super::dw_applied_ceiling(false, false, true, false), 2);
        assert_eq!(super::dw_applied_ceiling(false, false, false, true), 2);
    }
    #[test]
    fn adaptive_dw_steps_down_on_callback_starvation() {
        use std::time::Duration;
        let mut a = super::AdaptiveDw::default();
        let expected = Duration::from_millis(46);
        // on-time callbacks never step down
        assert_eq!(a.starved(Duration::from_millis(50), expected), None);
        // a frozen background callback steps down at once, then cools down
        assert_eq!(a.starved(Duration::from_millis(400), expected), Some(1));
        assert_eq!(a.starved(Duration::from_millis(400), expected), None);
    }

    #[test]
    fn web_quanta_step_dw_down_only_on_sustained_overload() {
        // 128 frames at 44.1 kHz budget ~2902 us; the window judges
        // every 1024 frames (8 quanta), as one engine call.
        let quantum = |a: &mut super::AdaptiveDw, render_us: u32, period_us: u32| {
            a.observe_quantum(render_us, period_us, 128, 44_100)
        };
        let mut a = super::AdaptiveDw::default();
        // unknown first quantum and light load never step down
        assert_eq!(quantum(&mut a, u32::MAX, u32::MAX), None);
        for _ in 0..800 {
            assert_eq!(quantum(&mut a, 900, 2_902), None);
        }
        // sustained overload (4000 us against a 2902 us budget)
        // steps down, then again, to the ReBirth floor, then stops
        let mut steps = Vec::new();
        for _ in 0..800 {
            if let Some(level) = quantum(&mut a, 4_000, 2_902) {
                steps.push(level);
            }
        }
        assert_eq!(steps.first(), Some(&1));
        assert_eq!(steps.last(), Some(&super::AdaptiveDw::max_level()));
        assert_eq!(steps.len(), super::AdaptiveDw::max_level() as usize);
        // a starved period steps down at once, then cools down for
        // ~1 s of frames before the next starvation step
        let mut b = super::AdaptiveDw::default();
        assert_eq!(quantum(&mut b, 900, 400_000), Some(1));
        assert_eq!(quantum(&mut b, 900, 400_000), None);
        for _ in 0..400 {
            assert_eq!(quantum(&mut b, 900, 2_902), None);
        }
        assert_eq!(quantum(&mut b, 900, 400_000), Some(2));
        // degenerate inputs never step down
        let mut c = super::AdaptiveDw::default();
        assert_eq!(c.observe_quantum(4_000, 400_000, 0, 44_100), None);
        assert_eq!(c.observe_quantum(4_000, 400_000, 128, 0), None);
    }
}
