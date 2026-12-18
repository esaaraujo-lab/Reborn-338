//! One machine of Reborn 338 as a VST3 instrument plugin (suite plan §2): the 303, 808,
//! 909 or 707 alone, with its dedicated FX rack, on nice-plug. One feature builds one
//! plugin (own name, own VST3 class id); the rack plugin stays orb-plugin's.
//!
//! The plugin delegates to orb-plugin's instance and process side ([`orb_plugin::OrbPlugin`]:
//! the same parameters, the same engine, the same editor); the song loads filtered to the
//! machine ([`orb_plugin::single`]) and channel 1 plays as its section channel. The editor
//! shows only that machine's row (Phase 1b: the focus mode, pinned on the row).

use std::num::NonZeroU32;
use std::sync::Arc;

use nice_plug::prelude::*;
use orb_plugin::single::Kind;
use orb_plugin::{OrbPlugin, URL, VENDOR};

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
pub const NAME: &str = "Reborn 303";
#[cfg(feature = "808")]
pub const NAME: &str = "Reborn 808";
#[cfg(feature = "909")]
pub const NAME: &str = "Reborn 909";
#[cfg(feature = "sampler")]
pub const NAME: &str = "Reborn 707";

/// The VST3 class id, a fresh GUID per plugin (made with `uuidgen`, 2026-12-06). It never
/// changes: hosts find the plugin in saved projects by it. None reuses the rack's
/// `EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6`.
#[cfg(feature = "303")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0xEC, 0xA1, 0x3E, 0xCD, 0x30, 0xA4, 0x40, 0x01, 0x91, 0x3F, 0x88, 0x7B, 0x11, 0x6B, 0xB8, 0xFD,
];
#[cfg(feature = "808")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0x05, 0x0C, 0x23, 0xE8, 0xF9, 0x5C, 0x49, 0x89, 0x92, 0xC1, 0xCE, 0xA0, 0xFF, 0x3E, 0x0C, 0x6B,
];
#[cfg(feature = "909")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0x2D, 0x75, 0x3D, 0x21, 0x43, 0x21, 0x4D, 0xDA, 0x87, 0x59, 0xAE, 0xD9, 0xA7, 0x4D, 0x7E, 0x5E,
];
#[cfg(feature = "sampler")]
pub const VST3_CLASS_ID: [u8; 16] = [
    0x33, 0x3C, 0x51, 0x5E, 0xEA, 0x4C, 0x4D, 0x25, 0xBA, 0xCD, 0xC6, 0x0C, 0x97, 0x97, 0x53, 0xC0,
];

const STEREO: NonZeroU32 = NonZeroU32::new(2).unwrap();

/// One single-machine plugin instance: the rack plugin's instance, built for this machine.
pub struct SinglePlugin {
    inner: OrbPlugin,
}

impl Default for SinglePlugin {
    fn default() -> Self {
        SinglePlugin {
            inner: OrbPlugin::new_single(KIND),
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
    /// The live MIDI output ("Enviar notas p/ faixa"): this machine's notes (and the
    /// Master toggles) on the one "Note Output" bus, as the rack's.
    const MIDI_OUTPUT: MidiConfig = MidiConfig::Basic;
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
        // the rack's guarded editor construction, shared: a panic building
        // the editor is contained instead of aborting the DAW
        self.inner.editor_guarded()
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
        match self.inner.activate_guarded(rate) {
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
        // the rack's guarded process call, whole: a panic is contained,
        // silenced and counted instead of aborting the DAW
        self.inner.process_host(buffer, aux, context)
    }
}

impl Vst3Plugin for SinglePlugin {
    const VST3_CLASS_ID: [u8; 16] = VST3_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The single declares the live output's bus, as the rack does: without it the
    /// host gives no "Note Output" and "Enviar notas p/ faixa" sends nowhere.
    #[test]
    fn the_single_declares_the_midi_output() {
        assert!(matches!(
            <SinglePlugin as Plugin>::MIDI_OUTPUT,
            MidiConfig::Basic
        ));
    }

    /// Editor parity with the rack: both build their editor through the
    /// same guarded constructor (`OrbPlugin::editor_guarded`, which both
    /// `Plugin::editor` call), so the single's editor creation is contained
    /// exactly as the rack's — and each still opens at its own size, the
    /// rack's full panel and the single's focused row.
    #[test]
    fn the_single_builds_its_editor_like_the_rack() {
        let rack = OrbPlugin::default()
            .editor_guarded()
            .expect("the rack's guarded editor");
        assert_eq!(rack.logical_size(), orb_plugin::editor::DEFAULT_SIZE);
        let single = SinglePlugin::default()
            .inner
            .editor_guarded()
            .expect("the single's guarded editor");
        assert_eq!(single.logical_size(), orb_plugin::editor::single_size());
    }
}

nice_export_vst3!(SinglePlugin);
