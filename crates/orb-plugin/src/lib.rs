//! OpenRB-338 as a VST3 instrument plugin (milestone m-7; task-185's decisions, task-197
//! the core): the whole ReBirth (two 303s, 808, 909, effects, mixer) in one instance, on
//! nice-plug. `docs/plugin.md` describes it.
//!
//! - [`instance`]: the parameters, the state and the main thread's calls (load a song, set a mod,
//!   edit a pattern), and the UI half of the player.
//! - [`core`]: the process side, the engine in 64-frame blocks for any host buffer size.
//! - [`resample`]: the resampler for host rates other than 44.1 kHz.
//! - [`params`]: the parameter table.
//!
//! - [`editor`]: the editor, orb-ui's panel in the host's window (task-201).
//! - [`clip`] and [`drag`]: the pattern drag-out, a pattern as a MIDI clip dragged to the host
//!   (task-203).
//! - [`live_out`]: the live MIDI output's scheduler, the export's notes sent to the DAW while the
//!   song plays.
//! - [`plugin_log`]: the diagnostic log (task-260), with each activation's library that a test
//!   reads to tell which copy of the plugin runs (task-244), and the editor's wgpu adapter.
//!
//! Host sync, pattern selection by notes and the Standard Mapping are task-198's ([`core`]),
//! note mode task-200's. Not yet: packaging (task-204).

pub mod clip;
pub mod core;
pub mod drag;
pub mod editor;
pub mod gesture;
pub mod instance;
pub mod learn;
pub mod live_out;
pub mod params;
pub mod plugin_log;
pub mod resample;
pub mod routing;
pub mod single;

use std::num::NonZeroU32;
use std::sync::Arc;

use nice_plug::midi::{Channel, Key, VoiceID};
use nice_plug::prelude::*;

use orb_player::midi::Message;

use crate::core::{AuxOut, Core, HostEvent, HostTransport};
use crate::instance::OrbParams;

/// The plugin's name, permanent after the first release (task-185).
pub const NAME: &str = "Reborn 338";
/// The vendor, permanent.
pub const VENDOR: &str = "Reborn 338";
/// The VST3 class id, the GUID EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6 made once with `uuidgen`
/// (2026-11-16, task-197). It never changes: hosts find the plugin in saved projects by it.
pub const VST3_CLASS_ID: [u8; 16] = [
    0xEF, 0xAB, 0x08, 0xAF, 0xB3, 0x9D, 0x43, 0x99, 0x8A, 0x80, 0x3D, 0xC1, 0xF8, 0x4E, 0xD3, 0xD6,
];
/// The project's page.
pub const URL: &str = "https://pingw33n.github.io/OpenRB-338/";

/// The main output's name.
pub const MIX_NAME: &str = "Mix";
/// The aux outputs' names: the per-device outputs (task-256), the mixer's channels 0 to 3 in
/// order, each its channel after its inserts and before its level, pan and on switch, as
/// ReWire's channel outputs; then the drum outputs (task-300), "808 BD" .. "909 RC", each
/// an instrument's voice sum. Mono on both sides (`docs/plugin.md` section 13,
/// `docs/rewire.md` section 4; [`routing::OUTPUT_NAMES`]).
pub const OUTPUT_NAMES: [&str; core::AUX_OUTPUTS] = routing::OUTPUT_NAMES;

const STEREO: NonZeroU32 = NonZeroU32::new(2).unwrap();

/// The host MIDI messages one `process` call takes; more are dropped.
pub const MAX_EVENTS: usize = 4096;

/// One plugin instance: its parameters and main-thread state, and the process side once
/// activated.
pub struct OrbPlugin {
    params: Arc<OrbParams>,
    core: Option<Core>,
    /// A panic was contained by the process guard: the engine's state is no
    /// longer trusted, so every call is silence until the host reactivates
    /// the instance ([`OrbPlugin::activate_guarded`] clears it).
    faulted: bool,
    /// The latency last reported to the host, in host frames (`None` before
    /// the first activation). When the engine's path delay changes (the
    /// mastering bus, the vinyl unit or the 303 engine toggles),
    /// `process_host` reports the new value, which nice-plug turns into
    /// `restartComponent(kLatencyChanged)`.
    reported_latency: Option<u32>,
    /// The host's MIDI messages of one call ([`MAX_EVENTS`] reserved).
    events: Vec<HostEvent>,
    /// The live MIDI output's due events of one call, reused
    /// (task-409: it was a fresh `Vec` per call).
    out_events: Vec<live_out::OutEvent>,
}

/// Builds the parameters on a thread with a large stack. `OrbParams`
/// (439 host parameters plus the main-thread document) is built by value,
/// and at low opt-levels its construction frames overflow the 1 MB
/// main-thread stack of Windows hosts and validators, which crash inside
/// createInstance before any of our code can report it (the CI validators
/// died at [Scan Editor Classes] on every bundle). A 16 MB stack makes
/// construction safe at any opt-level; if the thread cannot spawn, fall
/// back to building inline rather than failing the instance.
fn params_on_big_stack(kind: Option<crate::single::Kind>) -> Arc<OrbParams> {
    let build = move || {
        Arc::new(match kind {
            Some(kind) => OrbParams::new_single(kind),
            None => OrbParams::new(),
        })
    };
    match std::thread::Builder::new()
        .name("reborn-params".into())
        .stack_size(16 << 20)
        .spawn(build)
    {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
            Arc::new(match kind {
                Some(kind) => OrbParams::new_single(kind),
                None => OrbParams::new(),
            })
        }),
        Err(_) => Arc::new(match kind {
            Some(kind) => OrbParams::new_single(kind),
            None => OrbParams::new(),
        }),
    }
}

impl Default for OrbPlugin {
    fn default() -> Self {
        // the earliest point of ours inside the host's createInstance (task-304)
        plugin_log::created();
        OrbPlugin {
            params: params_on_big_stack(None),
            core: None,
            faulted: false,
            reported_latency: None,
            events: Vec::with_capacity(MAX_EVENTS),
            out_events: Vec::with_capacity(1024),
        }
    }
}

/// A 7-bit MIDI value of nice-plug's normalized one.
fn seven_bits(v: f32) -> u8 {
    (v * 127.0).round().clamp(0.0, 127.0) as u8
}

/// The MIDI message of a nice-plug note event; `None` for the events that are not MIDI (a
/// note of a wildcard channel or key).
pub fn midi_message(e: &NoteEvent<()>) -> Option<Message> {
    Some(match *e {
        NoteEvent::NoteOn {
            channel: Channel::Number(channel),
            key: Key::Number(note),
            velocity,
            ..
        } => Message::NoteOn {
            channel,
            note,
            velocity: seven_bits(velocity),
        },
        NoteEvent::NoteOff {
            channel: Channel::Number(channel),
            key: Key::Number(note),
            velocity,
            ..
        } => Message::NoteOff {
            channel,
            note,
            velocity: seven_bits(velocity),
        },
        NoteEvent::PolyPressure {
            channel: Channel::Number(channel),
            key: Key::Number(note),
            pressure,
            ..
        } => Message::PolyPressure {
            channel,
            note,
            pressure: seven_bits(pressure),
        },
        NoteEvent::MidiCC {
            channel, cc, value, ..
        } => Message::ControlChange {
            channel,
            controller: cc,
            value: seven_bits(value),
        },
        NoteEvent::MidiProgramChange {
            channel, program, ..
        } => Message::ProgramChange { channel, program },
        NoteEvent::MidiChannelPressure {
            channel, pressure, ..
        } => Message::ChannelPressure {
            channel,
            pressure: seven_bits(pressure),
        },
        NoteEvent::MidiPitchBend { channel, value, .. } => Message::PitchBend {
            channel,
            value: (value * 16383.0).round().clamp(0.0, 16383.0) as u16,
        },
        _ => return None,
    })
}

impl OrbPlugin {
    /// One machine alone (suite plan §2): the parameters and main-thread state of a
    /// single-machine plugin.
    pub fn new_single(kind: crate::single::Kind) -> Self {
        // the earliest point of ours inside the host's createInstance (task-304)
        plugin_log::created();
        OrbPlugin {
            params: params_on_big_stack(Some(kind)),
            core: None,
            faulted: false,
            reported_latency: None,
            events: Vec::with_capacity(MAX_EVENTS),
            out_events: Vec::with_capacity(1024),
        }
    }

    /// The parameters and the main thread's calls (the editor's handle).
    pub fn orb_params(&self) -> &Arc<OrbParams> {
        &self.params
    }

    /// The editor, built under the crash guard: a panic building it is
    /// contained (the host is told there is no editor) instead of unwinding
    /// through nice-plug's `extern "C"` entry points and aborting the DAW.
    /// Shared by the rack plugin and the single-machine plugins, whose
    /// `Plugin::editor` both call this, so neither can drift unguarded.
    pub fn editor_guarded(&self) -> Option<editor::OrbEditor> {
        guarded(|| editor::OrbEditor::new(self.params.clone()))
    }

    /// The live MIDI output's sends the host refused (it gave no output event list).
    pub fn midi_out_dropped(&self) -> u64 {
        self.params.shared().midi_out_dropped()
    }

    /// The process side's host frames so far (0 before the first activation): a
    /// process call reads it before the audio half for the live output's offsets.
    pub fn core_frames(&self) -> u64 {
        self.core.as_ref().map_or(0, |c| c.frames())
    }

    /// [`OrbPlugin::activate_core`] under the crash guard: a panic building the
    /// process side is contained (the host is told the activation failed, the
    /// instance stays silenced and the fault is counted for the editor's status
    /// line) instead of unwinding through nice-plug's `extern "C"` entry points
    /// and aborting the DAW. `None`: the activation failed.
    pub fn activate_guarded(&mut self, rate: u32) -> Option<u32> {
        match guarded(|| self.activate_core(rate)) {
            Some(latency) => {
                self.faulted = false;
                self.params.shared().set_process_faulted(false);
                // a contained panic may have left the taken event buffers
                // behind empty: reserve them again here, on the main thread,
                // so the process side never allocates growing them back
                if self.events.capacity() < MAX_EVENTS {
                    self.events = Vec::with_capacity(MAX_EVENTS);
                }
                if self.out_events.capacity() < 1024 {
                    self.out_events = Vec::with_capacity(1024);
                }
                Some(latency)
            }
            None => {
                self.core = None;
                self.faulted = true;
                self.params.shared().note_process_fault();
                self.params.shared().set_process_faulted(true);
                None
            }
        }
    }

    /// One host process call, whole, under the crash guard: collecting the
    /// host's events, the audio half and the live MIDI output. A panic in any
    /// of them cannot unwind through nice-plug's `extern "C"` entry points and
    /// abort the DAW: the call's outputs are silenced, the fault is counted
    /// for the editor's status line and the instance stays silenced (its
    /// engine state is no longer trusted) until the host reactivates it.
    /// The guard costs nothing on the happy path (no allocation, no lock:
    /// `catch_unwind` only registers the landing pad), which the `no_alloc`
    /// gate measures on this whole call. Shared by the rack plugin and the single-machine
    /// plugins, whose contexts differ by plugin type.
    pub fn process_host<P: Plugin<SysExMessage = ()>>(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<P>,
    ) -> ProcessStatus {
        let status = guarded(|| {
            if self.faulted {
                // drain the host's events so its queue does not pile up, and
                // stay silent: the contained panic left the state untrusted
                let _ = collect_events(&mut self.events, context);
                silence(buffer, aux);
                return (ProcessStatus::KeepAlive, None);
            }
            // the host's MIDI, into the buffer made at construction (no
            // allocation: a message past its capacity is dropped). The buffer
            // is taken out for the call and put back after it, so
            // `process_events` can borrow `self` while it reads the events.
            let transport = collect_events(&mut self.events, context);
            let events = std::mem::take(&mut self.events);
            // the call's host frames, for the live MIDI output's offsets
            let call_start = self.core_frames();
            let call_len = buffer.as_slice().first().map_or(0, |b| b.len()) as u64;
            let status = self.process_events(buffer, aux, &transport, &events);
            self.events = events;
            self.send_midi_out(context, call_start, call_len);
            // the latency is read inside the guard, with the rest of the
            // engine access; only the host call below stays outside it
            let latency = self.core.as_ref().map(|core| core.latency());
            (status, latency)
        });
        match status {
            Some((status, latency)) => {
                if let Some(latency) = latency
                    && self.reported_latency != Some(latency)
                {
                    self.reported_latency = Some(latency);
                    context.set_latency_samples(latency);
                }
                status
            }
            None => {
                self.faulted = true;
                self.params.shared().note_process_fault();
                self.params.shared().set_process_faulted(true);
                silence(buffer, aux);
                ProcessStatus::KeepAlive
            }
        }
    }

    /// Activates the process side for the host's rate: the core, and the latency to report.
    /// Shared by the rack plugin and the single-machine plugins.
    pub fn activate_core(&mut self, rate: u32) -> u32 {
        // which library runs, for a test that drives a real host (only with the plugin log on;
        // task-244, task-260)
        plugin_log::activated(rate);
        // the old player is dropped here, on the main thread
        self.core = None;
        let core = instance::core(&self.params, rate);
        let latency = core.latency();
        self.reported_latency = Some(latency);
        self.core = Some(core);
        latency
    }

    /// One process call with the host's events already collected: the audio half, shared by
    /// the rack plugin and the single-machine plugins.
    pub fn process_events(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        transport: &HostTransport,
        events: &[HostEvent],
    ) -> ProcessStatus {
        self.params.shared().set_host_playing(transport.playing);
        let values = self.params.values();
        // the aux outputs the host gave buffers for: nice-plug gives an empty slice for a bus
        // without one (`wrapper/util/buffer_management.rs`), which is skipped
        let mut buses: AuxOut = [const { None }; core::AUX_OUTPUTS];
        for (slot, b) in buses.iter_mut().zip(aux.outputs.iter_mut()) {
            if let [l, r, ..] = b.as_slice()
                && !l.is_empty()
                && !r.is_empty()
            {
                *slot = Some([&mut **l, &mut **r]);
            }
        }
        let out = buffer.as_slice();
        match (&mut self.core, out) {
            (Some(core), [l, r, ..]) => {
                core.process_aux(l, r, &mut buses, &values, transport, events)
            }
            (_, out) => {
                for ch in out.iter_mut() {
                    ch.fill(0.0);
                }
                for [l, r] in buses.iter_mut().flatten() {
                    l.fill(0.0);
                    r.fill(0.0);
                }
            }
        }
        ProcessStatus::KeepAlive
    }
    /// Sends the live MIDI output's notes due in the call that started at host
    /// frame `call_start` and ran `call_len` frames, on the plugin's one MIDI
    /// output bus. Shared by the rack plugin and the single-machine plugins (each
    /// wrapper declares the bus and calls this after the audio half). A send the
    /// host refuses (it gave no output event list) is dropped and counted in the
    /// shared state for the editor's status line, never a panic.
    pub fn send_midi_out<P: Plugin<SysExMessage = ()>>(
        &mut self,
        context: &mut impl ProcessContext<P>,
        call_start: u64,
        call_len: u64,
    ) {
        if call_len == 0 {
            return;
        }
        let Some(core) = &mut self.core else {
            return;
        };
        let up_to = core.frames();
        let mut due = std::mem::take(&mut self.out_events);
        core.take_midi_out_into(up_to, &mut due);
        for e in due.drain(..) {
            let offset = e.frame.saturating_sub(call_start).min(call_len - 1) as u32;
            let event = if e.on {
                NoteEvent::NoteOn {
                    timing: offset,
                    voice_id: VoiceID::Wildcard,
                    channel: Channel::Number(e.channel),
                    key: Key::Number(e.key),
                    velocity: e.velocity as f32 / 127.0,
                }
            } else {
                NoteEvent::NoteOff {
                    timing: offset,
                    voice_id: VoiceID::Wildcard,
                    channel: Channel::Number(e.channel),
                    key: Key::Number(e.key),
                    velocity: 0.0,
                }
            };
            if context.try_send_event(event).is_err() {
                self.params.shared().note_midi_out_dropped();
            }
        }
        self.out_events = due;
    }
}

/// Runs `f`, a plugin entry point the host calls through nice-plug's
/// `extern "C"` functions, containing a panic: `None` instead of the panic
/// unwinding into the host and aborting the DAW (the editor's entries have
/// the same guard, [`editor::guard`]). Zero cost and no allocation on the
/// happy path; the panic payload is dropped on the fault path only.
fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

/// Silences a process call's outputs, main and aux (the contained-fault and
/// faulted paths of [`OrbPlugin::process_host`]).
fn silence(buffer: &mut Buffer, aux: &mut AuxiliaryBuffers) {
    for ch in buffer.as_slice().iter_mut() {
        ch.fill(0.0);
    }
    for b in aux.outputs.iter_mut() {
        for ch in b.as_slice().iter_mut() {
            ch.fill(0.0);
        }
    }
}

/// The host MIDI messages of one process call, collected into `events` (no allocation past
/// its capacity), and the transport of the same call. Shared by the rack plugin and the
/// single-machine plugins, whose contexts differ by plugin type. Both use `SysExMessage = ()`,
/// so the collected messages are `NoteEvent<()>`s.
pub fn collect_events<P: Plugin<SysExMessage = ()>>(
    events: &mut Vec<HostEvent>,
    context: &mut impl ProcessContext<P>,
) -> HostTransport {
    events.clear();
    while let Some(e) = context.next_event() {
        if let Some(m) = midi_message(&e)
            && events.len() < events.capacity()
        {
            events.push(HostEvent {
                frame: e.timing(),
                message: m,
            });
        }
    }
    let t = context.transport();
    HostTransport {
        playing: t.playing,
        tempo: t.tempo,
        pos_beats: t.pos_beats(),
    }
}

impl Plugin for OrbPlugin {
    const NAME: &'static str = NAME;
    const VENDOR: &'static str = VENDOR;
    const URL: &'static str = URL;
    const EMAIL: &'static str = "";
    /// The About box's version string (`YYYY.MMDD.HHMM (<[dev-]hash[-dirty]>)`, task-291), not
    /// Cargo's `0.1.0`: the host's plugin list and the state's `version` show it.
    const VERSION: &'static str = orb_ui::about::VERSION;

    /// The stereo Mix, the four stereo per-device outputs (task-256) and the 22 stereo drum
    /// outputs after them (task-300; [`OUTPUT_NAMES`]). Hosts keep a project's routing by bus
    /// index, so new buses only ever go after the released ones.
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        aux_output_ports: &[STEREO; core::AUX_OUTPUTS],
        names: PortNames {
            layout: Some("Mix and devices"),
            // nice-plug 0.4.2 names the main output after `main_input`
            // (`AudioIOLayout::main_output_name`); there is no main input to name
            main_input: Some(MIX_NAME),
            main_output: Some(MIX_NAME),
            aux_inputs: &[],
            aux_outputs: &OUTPUT_NAMES,
        },
        ..AudioIOLayout::const_default()
    }];

    // notes select patterns (channels 1..4); the Standard Mapping also takes control changes
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    /// The live MIDI output: notes only, one event bus ("Note Output"), the machines on
    /// their channels. Nice-plug 0.4.2 exposes exactly one MIDI output bus and sends
    /// every event on bus 0, so one bus per machine needs a framework change (Decide);
    /// until then the single-machine plugins give the Ableton flow one output per
    /// machine, and the rack's bus carries every machine on its channel.
    const MIDI_OUTPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = editor::OrbEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    /// A state of the released build restores its 0..127 values into the continuous
    /// parameters (task-275, [`instance::migrate_state`]).
    fn filter_state(state: &mut PluginState) {
        // a malformed saved state must not take the DAW down with it
        let _ = guarded(|| instance::migrate_state(state));
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        self.editor_guarded()
    }

    /// A fresh player and engine from the state and the parameters, for the host's rate: every
    /// activation starts from the same state, so an offline bounce does not depend on what
    /// played before it.
    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl ActivateContext<Self>,
    ) -> bool {
        let rate = config.sample_rate.round() as u32;
        match self.activate_guarded(rate) {
            Some(latency) => {
                context.set_latency_samples(latency);
                true
            }
            None => false,
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.process_host(buffer, aux, context)
    }
}

impl Vst3Plugin for OrbPlugin {
    const VST3_CLASS_ID: [u8; 16] = VST3_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

#[cfg(feature = "export")]
nice_export_vst3!(OrbPlugin);

#[cfg(test)]
mod tests {
    use super::guarded;

    /// The crash guard: a value passes through, a panic is contained as
    /// `None` instead of unwinding into the host.
    #[test]
    fn a_panic_in_a_guarded_entry_point_is_contained() {
        assert_eq!(guarded(|| 42), Some(42));
        let contained: Option<i32> = guarded(|| panic!("a crafted song byte"));
        assert_eq!(contained, None);
        // and the guard still works after containing one
        assert_eq!(guarded(|| 7), Some(7));
    }
}
