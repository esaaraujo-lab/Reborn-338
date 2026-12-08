//! One machine of the Rebirth Curereca suite as a VST3 instrument plugin (suite plan §2): the
//! 303, 808,
//! 909 or 3-M4T1C alone, with its dedicated FX rack, on nice-plug. One feature builds one
//! plugin (own name, own VST3 class id); the rack plugin stays orb-plugin's.
//!
//! The plugin delegates to orb-plugin's instance and process side ([`orb_plugin::OrbPlugin`]:
//! the same parameters, the same engine, the same editor); the song loads filtered to the
//! machine ([`orb_plugin::single`]) and channel 1 plays as its section channel. The editor
//! shows the full panel for now; the filtered single-row editor is Phase 1b.

use std::num::NonZeroU32;
use std::sync::Arc;

use nice_plug::prelude::*;
use orb_plugin::core::HostEvent;
use orb_plugin::single::Kind;
use orb_plugin::{MAX_EVENTS, OrbPlugin, URL, VENDOR, collect_events};

/// The machine this build is, from the one feature enabled.
#[cfg(feature = "303")]
const KIND: Kind = Kind::Tb303;
#[cfg(feature = "808")]
const KIND: Kind = Kind::Tr808;
#[cfg(feature = "909")]
const KIND: Kind = Kind::Tr909;
#[cfg(feature = "sampler")]
const KIND: Kind = Kind::Sampler;

/// Exactly one feature: one plugin per build.
const KIND_COUNT: usize = (cfg!(feature = "303") as usize)
    + (cfg!(feature = "808") as usize)
    + (cfg!(feature = "909") as usize)
    + (cfg!(feature = "sampler") as usize);
const _: () = assert!(
    KIND_COUNT == 1,
    "orb-plugin-single needs exactly one of the features 303, 808, 909, sampler"
);

/// The plugin's name, permanent after the first release.
#[cfg(feature = "303")]
pub const NAME: &str = "Rebirth Curereca 303";
#[cfg(feature = "808")]
pub const NAME: &str = "Rebirth Curereca 808";
#[cfg(feature = "909")]
pub const NAME: &str = "Rebirth Curereca 909";
#[cfg(feature = "sampler")]
pub const NAME: &str = "Rebirth Curereca 3-M4T1C";

/// The VST3 class id, a fresh GUID per plugin (made with `uuidgen`, 2026-12-08, the Rebirth
/// Curereca suite's parallel identity: fresh GUIDs, so the suite installs beside the older
/// Reborn 338 builds). It never changes: hosts find the plugin in saved projects by it. None
/// reuses the rack's `F1427895-0925-41F8-9E71-2F6C2BB817D2`.
#[cfg(feature = "303")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0xBE, 0xE4, 0xED, 0xF9, 0x5B, 0x05, 0x4F, 0x77, 0x85, 0x2F, 0xD7, 0xA8, 0xBE, 0x81, 0x27, 0xD5,
];
#[cfg(feature = "808")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0x0D, 0xAC, 0xD4, 0xA4, 0x84, 0xF6, 0x44, 0xB2, 0xBC, 0xB7, 0xC6, 0x26, 0x01, 0x22, 0x2B, 0xB1,
];
#[cfg(feature = "909")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0xAE, 0xB6, 0x19, 0x75, 0xA1, 0xDB, 0x42, 0xB3, 0xA2, 0xBE, 0xC5, 0xC2, 0xD5, 0x7C, 0xBA, 0x49,
];
#[cfg(feature = "sampler")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0x90, 0x73, 0xB9, 0x8B, 0x07, 0xDC, 0x4E, 0x46, 0x8B, 0x36, 0xCC, 0x5E, 0x48, 0xC3, 0xAA, 0xD3,
];

const STEREO: NonZeroU32 = NonZeroU32::new(2).unwrap();

/// One single-machine plugin instance: the rack plugin's instance, built for this machine,
/// and the host's MIDI messages of one call.
pub struct SinglePlugin {
    inner: OrbPlugin,
    events: Vec<HostEvent>,
}

impl Default for SinglePlugin {
    fn default() -> Self {
        SinglePlugin {
            inner: OrbPlugin::new_single(KIND),
            events: Vec::with_capacity(MAX_EVENTS),
        }
    }
}

impl SinglePlugin {
    /// The machine this plugin is.
    pub fn kind() -> Kind {
        KIND
    }
}

impl Plugin for SinglePlugin {
    const NAME: &'static str = NAME;
    const VENDOR: &'static str = VENDOR;
    const URL: &'static str = URL;
    const EMAIL: &'static str = "";
    /// The About box's version string (`YYYY.MMDD.HHMM (<[dev-]hash[-dirty]>)`, task-291), not
    /// Cargo's `0.1.0`: the host's plugin list and the state's `version` show it.
    const VERSION: &'static str = orb_ui::about::VERSION;

    /// The rack's layouts: the stereo Mix, the four stereo per-device outputs and the 22 stereo
    /// drum outputs. The other machines' buses stay silent; hosts keep a project's routing by
    /// bus index, so the layout does not change between the rack and the singles.
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        aux_output_ports: &[STEREO; orb_plugin::core::AUX_OUTPUTS],
        names: PortNames {
            layout: Some("Mix and devices"),
            main_input: Some(orb_plugin::MIX_NAME),
            main_output: Some(orb_plugin::MIX_NAME),
            aux_inputs: &[],
            aux_outputs: &orb_plugin::OUTPUT_NAMES,
        },
        ..AudioIOLayout::const_default()
    }];

    // notes select patterns (channel 1: this machine); the Standard Mapping also takes control
    // changes
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = orb_plugin::editor::OrbEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        <OrbPlugin as Plugin>::params(&self.inner)
    }

    /// A state of the released build restores its 0..127 values into the continuous
    /// parameters (task-275, [`orb_plugin::instance::migrate_state`]).
    fn filter_state(state: &mut PluginState) {
        <OrbPlugin as Plugin>::filter_state(state);
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        Some(orb_plugin::editor::OrbEditor::new(
            self.inner.orb_params().clone(),
        ))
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
        context.set_latency_samples(self.inner.activate_core(rate));
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // the host's MIDI, into the buffer made at construction (no allocation: a message past
        // its capacity is dropped). The buffer is taken out for the call and put back after it,
        // so `process_events` can borrow the inner plugin while it reads the events.
        let transport = collect_events(&mut self.events, context);
        let events = std::mem::take(&mut self.events);
        let status = self.inner.process_events(buffer, aux, &transport, &events);
        self.events = events;
        status
    }
}

impl Vst3Plugin for SinglePlugin {
    const VST3_CLASS_ID: [u8; 16] = VST3_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nice_export_vst3!(SinglePlugin);
