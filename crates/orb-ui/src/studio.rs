//! The Studio (RBR 707 + modular rack + dedicated FX + bitcrusher) state
//! one instance carries, shared by the standalone and each Live PA
//! instance: loading a song applies its SMPL/RACK/RFXD/BCSH chunks the
//! same way in both apps, and the settings box is built by one function.

use std::collections::HashSet;

use crate::model::{Event, Panel, StudioUiEvent};
use crate::rack_layout::Owner;

/// One instance's Studio state beyond the panel.
#[derive(Clone, Default)]
pub struct StudioState {
    pub modules: Vec<orb_engine::rack::ModuleSpec>,
    pub bitcrush: orb_engine::bitcrush::BitcrushSettings,
    /// The mastering suite (MBUS/MSTR/VSTR chunks): all off by default,
    /// so a song without them loads and sounds as before.
    pub master_bus: orb_engine::mastering::MasterBusSettings,
    pub machine_strips: orb_engine::mastering::MachineStripSettings,
    pub voice_strips: orb_engine::mastering::VoiceStripSettings,
    /// The Master Rack front layer (MRCK chunk), off by default.
    pub master_rack: orb_engine::master_rack::MasterRackSettings,
    /// The online library preset the master bus came from (the MBUS
    /// chunk's name); empty for an embedded preset or a hand-built chain.
    pub master_preset_name: String,
    pub dedicated_fx: HashSet<Owner>,
}

/// What a song load produced for the Studio: samples that were skipped
/// (over the cap or undecodable) and every slot's decoded wave to send:
/// lanes 0..=10 and alternate slots 11..=14, `None` for an empty slot —
/// the previous song's sample must never leak into this one.
pub struct StudioLoad {
    pub skipped: Vec<String>,
    pub waves: Vec<(usize, Option<orb_engine::studio::audio_file::Wave>)>,
}

impl StudioState {
    /// Apply a loaded song's Studio chunks to the panel and this state:
    /// SMPL (707 patterns/params/samples), RACK modules, RFXD/RACK
    /// dedicated FX, BCSH bitcrusher. A song without them loads empty/off.
    pub fn from_song(&mut self, panel: &mut Panel, source: &rbs::Song) -> StudioLoad {
        self.modules = crate::document::modules_of(source);
        self.dedicated_fx.clear();
        for (owner, fx) in crate::document::dedicated_fx_of(source) {
            if let Some(prefix) = dedicated_prefix(owner, &self.modules) {
                panel.apply_dedicated(&prefix, &fx);
                self.dedicated_fx.insert(owner);
            }
        }
        self.bitcrush = crate::document::bitcrush_of(source.bcsh.as_ref());
        self.master_bus = crate::document::master_bus_of(source.mbus.as_ref());
        self.machine_strips = crate::document::machine_strips_of(source.mstr.as_ref());
        self.voice_strips = crate::document::voice_strips_of(source.vstr.as_ref());
        self.master_rack = crate::document::master_rack_of(source.mrck.as_ref());
        self.master_preset_name = source
            .mbus
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let mut skipped = Vec::new();
        match &source.smpl {
            Some(smpl) => skipped.extend(panel.apply_smpl(smpl)),
            None => panel.clear_sampler(),
        }
        // every slot, empty ones included: lanes 0..=10, alternates 11..=14
        let slots: Vec<_> = panel
            .sampler_samples
            .iter()
            .chain(panel.sampler_alt_samples.iter())
            .enumerate()
            .map(|(i, s)| (i, s.as_ref().map(|s| (s.name.clone(), s.bytes.clone()))))
            .collect();
        let mut waves = Vec::with_capacity(slots.len());
        for (lane, sample) in slots {
            let wave = match sample {
                Some((name, bytes)) => match orb_engine::studio::audio_file::Wave::decode(&bytes) {
                    Ok(wave) => Some(wave),
                    Err(_) => {
                        skipped.push(name);
                        None
                    }
                },
                None => None,
            };
            waves.push((lane, wave));
        }
        StudioLoad { skipped, waves }
    }

    /// The whole settings box: the panel is the source of truth for the
    /// 707; modules/bitcrush/dedicated come from this state.
    pub fn settings(&self, panel: &Panel) -> orb_engine::studio::Settings {
        use orb_engine::studio::sampler::Lane;
        let p = panel;
        orb_engine::studio::Settings {
            sampler_patterns: p.sampler_patterns.clone(),
            sampler_params: p.sampler_params(),
            sampler_pattern: p.sampler_pattern,
            sampler_kit: p.sampler_kit.clone(),
            sampler_ext: p.sampler_ext,
            sampler_bus: orb_engine::studio::SamplerBusSettings {
                enabled: p.sampler_enabled && !p.toggle_on("mixer5.mute"),
                gain: p.stored_fader("mixer5.level", 800) as f64 / 1000.0 * 1.25,
                pan: p.stored_knob("mixer5.pan", 500) as f64 / 500.0 - 1.0,
                dist: p.toggle_on("mixer5.dist"),
                pcf: p.toggle_on("mixer5.pcf"),
                comp: p.toggle_on("mixer5.comp"),
                delay: p.knob("mixer5.delay") as f64 / 1000.0,
                own_dist: orb_engine::studio::OwnDistSettings {
                    enabled: p.toggle_on("s3m_dist.on"),
                    amount: p.knob("s3m_dist.amount") as f64 / 1000.0,
                    shape: p.knob("s3m_dist.shape") as f64 / 1000.0,
                },
                own_comp: orb_engine::studio::OwnCompSettings {
                    enabled: p.toggle_on("s3m_comp.on"),
                    ratio: p.knob("s3m_comp.ratio") as f64 / 1000.0,
                    threshold: p.knob("s3m_comp.threshold") as f64 / 1000.0,
                },
                ..orb_engine::studio::SamplerBusSettings::default()
            },
            lanes: std::array::from_fn(|_| Lane::default()),
            modules: self.modules.clone(),
            bitcrush: self.bitcrush,
            master_bus: self.master_bus,
            machine_strips: self.machine_strips,
            voice_strips: self.voice_strips,
            master_rack: self.master_rack,
            #[cfg(feature = "rack-modular")]
            dedicated: self.dedicated_specs(panel),
            ..orb_engine::studio::Settings::default()
        }
    }

    /// The engine's dedicated racks: one spec per owner, read from the
    /// panel. The sampler's own rack rides in the bus settings instead.
    pub fn dedicated_specs(&self, panel: &Panel) -> Vec<orb_engine::studio::DedicatedFxSpec> {
        use orb_engine::studio::{DedicatedFxSpec, DedicatedOwner};
        let mut specs: Vec<DedicatedFxSpec> = Vec::new();
        for owner in &self.dedicated_fx {
            if *owner == Owner::Fixed(4) {
                continue;
            }
            let Some(prefix) = dedicated_prefix(*owner, &self.modules) else {
                continue;
            };
            let ded_owner = match owner {
                Owner::Fixed(row) => DedicatedOwner::Fixed(*row as u8),
                Owner::Module(id) => DedicatedOwner::Module(*id),
            };
            specs.push(DedicatedFxSpec {
                owner: ded_owner,
                settings: orb_engine::studio::DedicatedFxSettings::from(
                    &panel.dedicated_fx(&prefix),
                ),
            });
        }
        specs.sort_by_key(|s| match s.owner {
            DedicatedOwner::Fixed(row) => u32::from(row),
            DedicatedOwner::Module(id) => 1000 + id,
        });
        specs
    }

    /// The dedicated racks as chunk blocks, for a save.
    pub fn dedicated_pairs(&self, panel: &Panel) -> Vec<(Owner, rbs::DedicatedFx)> {
        let mut pairs: Vec<(Owner, rbs::DedicatedFx)> = Vec::new();
        for owner in &self.dedicated_fx {
            if let Some(prefix) = dedicated_prefix(*owner, &self.modules) {
                pairs.push((*owner, panel.dedicated_fx(&prefix)));
            }
        }
        pairs.sort_by_key(|(owner, _)| match owner {
            Owner::Fixed(row) => *row as u32,
            Owner::Module(id) => 1000 + id,
        });
        pairs
    }
}

/// The panel prefix of an owner's dedicated rack; `None` when the module
/// is gone.
pub fn dedicated_prefix(owner: Owner, modules: &[orb_engine::rack::ModuleSpec]) -> Option<String> {
    Some(match owner {
        Owner::Fixed(0) => "fx_tb303_1".to_string(),
        Owner::Fixed(1) => "fx_tb303_2".to_string(),
        Owner::Fixed(2) => "fx_tr808".to_string(),
        Owner::Fixed(3) => "fx_tr909".to_string(),
        Owner::Fixed(4) => "s3m".to_string(),
        Owner::Module(id) => format!("fx_{}", module_section(id, modules)?),
        Owner::Fixed(_) => return None,
    })
}

fn module_section(id: u32, modules: &[orb_engine::rack::ModuleSpec]) -> Option<String> {
    use orb_engine::rack::ModuleKind;
    let (mut seen_303, mut seen_808, mut seen_909) = (0, 0, 0);
    for m in modules {
        let section = match m.kind {
            ModuleKind::Tb303 => {
                seen_303 += 1;
                format!("tb303_{}", 2 + seen_303)
            }
            ModuleKind::Tr808 => {
                seen_808 += 1;
                format!("tr808_{}", 1 + seen_808)
            }
            ModuleKind::Tr909 => {
                seen_909 += 1;
                format!("tr909_{}", 1 + seen_909)
            }
            _ => continue,
        };
        if m.id == id {
            return Some(section);
        }
    }
    None
}

/// One frame of Studio panel events: (edited, lane loads, auditions,
/// kit choices, drum-kit choices, a 303 piano key to hear). The app sends
/// the settings box when edited.
pub type StudioFrameEvents = (
    bool,
    Vec<usize>,
    Vec<(usize, usize)>,
    Vec<String>,
    Vec<(usize, String)>,
    Option<(usize, u8, usize, bool)>,
);

/// One frame of Studio panel events: the 707's song events apply bar by
/// bar, and the panel's Studio events drain into [`StudioFrameEvents`].
pub fn studio_frame_events(panel: &mut Panel) -> StudioFrameEvents {
    if panel.transport.song_mode {
        let bar = panel.song_bar();
        if bar != panel.sampler_song_bar {
            panel.apply_sampler_song_bar(bar);
        }
    }
    let mut edits = false;
    let mut loads: Vec<usize> = Vec::new();
    let mut auditions: Vec<(usize, usize)> = Vec::new();
    let mut kits: Vec<String> = Vec::new();
    let mut drum_kits: Vec<(usize, String)> = Vec::new();
    let mut rest = Vec::new();
    for e in panel.events.drain(..) {
        match e {
            Event::Studio(StudioUiEvent::Edit) => edits = true,
            Event::Studio(StudioUiEvent::Load { lane }) => loads.push(lane),
            Event::Studio(StudioUiEvent::Audition { lane, step }) => auditions.push((lane, step)),
            Event::Studio(StudioUiEvent::Kit { name }) => kits.push(name),
            Event::DrumKit { machine, name } => drum_kits.push((machine, name)),
            e => rest.push(e),
        }
    }
    panel.events = rest;
    let audition303 = panel.audition303.take();
    (edits, loads, auditions, kits, drum_kits, audition303)
}

/// Apply one live effect to an instance's panel, queueing engine commands.
/// Returns the effect back when the app itself must handle it (instance
/// gain, master gain/tempo, shuffle, persistence, status): those differ
/// between the standalone and the Live PA. Transport effects need the
/// snapshot's playing state for Play/Pause.
pub fn apply_live_effect(
    panel: &mut Panel,
    effect: orb_player::live::LiveEffect,
    playing: bool,
    commands: &mut Vec<orb_player::Command>,
) -> Option<orb_player::live::LiveEffect> {
    use orb_player::Command;
    use orb_player::live::{LiveEffect, LiveInstrument};
    match effect {
        LiveEffect::Command { command, .. } => commands.push(command),
        LiveEffect::Play { .. } => commands.push(Command::Play),
        LiveEffect::Stop { .. } | LiveEffect::EnsureStopped { .. } => {
            if playing {
                commands.push(Command::Stop);
            }
        }
        LiveEffect::PlayToggle { .. } => commands.push(if playing {
            Command::Stop
        } else {
            Command::Play
        }),
        LiveEffect::Record { on, .. } => commands.push(Command::Record(on)),
        LiveEffect::Locate { tick, .. } => commands.push(Command::Locate(tick)),
        LiveEffect::FocusInstrument { instrument, .. } => {
            panel.focus = instrument.index().min(3);
            if instrument == LiveInstrument::Tr707 {
                panel.sampler_inst = panel.sampler_inst.clamp(1, 11);
            }
        }
        LiveEffect::Voice {
            instrument, voice, ..
        } => match instrument {
            LiveInstrument::Tr808 => panel.inst808 = voice as usize,
            LiveInstrument::Tr909 => panel.inst909 = voice as usize,
            LiveInstrument::Tr707 => panel.sampler_inst = voice as usize + 1,
            _ => {}
        },
        LiveEffect::PatternBank {
            instrument, bank, ..
        } => {
            if instrument == LiveInstrument::Tr707 {
                panel.sampler_bank = bank;
            } else {
                panel.rows[instrument.index()].bank = bank;
            }
        }
        LiveEffect::StudioKnob { byte, value, .. } => {
            if let Some((name, _)) = crate::model::SAMPLER_KNOB_BYTES
                .iter()
                .find(|(_, b)| *b == byte)
            {
                panel.set_knob(&format!("ondamoler.{name}"), i32::from(value) * 1000 / 127);
                panel.events.push(Event::Studio(StudioUiEvent::Edit));
            }
        }
        LiveEffect::StudioPattern { pattern, .. } => {
            panel.sampler_pattern = pattern.min(31);
            panel.sampler_bank = panel.sampler_pattern / 8;
            panel.events.push(Event::Studio(StudioUiEvent::Edit));
        }
        LiveEffect::StudioEnabled { on, .. } => {
            panel.sampler_enabled = on;
            panel.events.push(Event::Studio(StudioUiEvent::Edit));
        }
        LiveEffect::StudioBus { field, value, .. } => {
            if field == 2 {
                panel.set_knob("mixer5.pan", i32::from(value) * 1000 / 127);
                panel.events.push(Event::Studio(StudioUiEvent::Edit));
            } else if field == 1 {
                panel.set_fader("mixer5.level", i32::from(value) * 1000 / 127);
                panel.events.push(Event::Studio(StudioUiEvent::Edit));
            } else {
                panel.set_toggle("mixer5.mute", value == 0);
                panel.events.push(Event::Studio(StudioUiEvent::Edit));
            }
        }
        other => return Some(other),
    }
    None
}

/// The live context of one instance, from its panel and snapshot (the
/// software values soft takeover catches).
pub fn live_context(
    panel: &Panel,
    snapshot: orb_player::Snapshot,
    gain: f32,
) -> orb_player::live::InstanceContext {
    orb_player::live::InstanceContext {
        snapshot,
        gain,
        shuffle: snapshot.shuffle,
        studio_params: panel.sampler_params(),
        studio_level: (panel.stored_fader("mixer5.level", 800) * 127 / 1000).clamp(0, 127) as u8,
        studio_pan: (panel.stored_knob("mixer5.pan", 500) * 127 / 1000).clamp(0, 127) as u8,
        studio_enabled: panel.sampler_enabled && !panel.toggle_on("mixer5.mute"),
        studio_pattern: panel.sampler_pattern,
    }
}
