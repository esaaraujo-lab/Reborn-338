//! Loading a song and rendering it to a file: the part of `orb render`, `orb compare` and `orb
//! play` that does not parse arguments, shared with the UI's export (task-047).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orb_engine::frame::export;
use orb_engine::frame::{Devices, Engine};
use orb_engine::samples::SampleSet;
use orb_engine::song::{DrumPattern, Song};
use orb_engine::tables::Tables;

use crate::encode::{self, Format};
use crate::mods::{self, Kit, ModOpts, STANDARD};
use crate::{Fail, fail};

/// The default initial-state preset of an export: the idle 64-frame blocks run before it starts
/// (the reference corpus' capture protocol).
pub const DEFAULT_IDLE_BLOCKS: u32 = 9088;

/// The default Ogg Vorbis quality.
pub const DEFAULT_QUALITY: f32 = 0.5;

/// An export's progress as it runs: the step's name (the web status line's words,
/// "Exporting" the render, "Encoding" the file's encoding, "Writing" the write) and
/// its `(done, total)`. The native export shows the percentage in each step, as the
/// web already did (Elton, 19/12).
pub type ExportProgress<'a> = &'a mut dyn FnMut(&'static str, usize, usize);

/// Runs a stepped export to the end, reporting `(done, total)` every few rendering
/// calls: the same engine calls in the same order as the whole export, so the samples
/// are the whole export's.
fn stepped<T: export::ExportSample>(
    mut e: export::Export<T>,
    engine: &mut Engine,
    progress: &mut dyn FnMut(usize, usize),
) -> Vec<T> {
    progress(e.done(), e.total().max(1));
    while !e.step(engine, 4) {
        progress(e.done(), e.total().max(1));
    }
    progress(e.done(), e.total().max(1));
    e.into_samples()
}

/// A song file as parsed, before the engine converts it.
pub enum Parsed {
    /// An RBS 4.x file.
    Rbs(Box<rbs::Song>),
    /// A ReBirth 1.x MIDI file.
    Rb1x(Box<rbs::rb1x::Song1x>),
}

/// A song file read: what it parsed to and the engine's song.
pub struct Loaded {
    pub parsed: Parsed,
    pub song: Song,
}

/// Reads and converts an `.rbs` song: an RBS 4.x file or a ReBirth 1.x MIDI file.
pub fn load_song(input: &Path) -> Result<Song, Fail> {
    read_song(input).map(|l| l.song)
}

/// [`load_song`] that also keeps the parsed file (for `orb info`); the messages are render's.
pub fn read_song(input: &Path) -> Result<Loaded, Fail> {
    let data = crate::fs::read(input)
        .map_err(|e| fail(1, format!("{}: cannot read the song: {e}", input.display())))?;
    if rbs::rb1x::is_1x(&data) {
        // a ReBirth 1.x song: a MIDI file, imported as Rebirth.exe does (docs/song_load.md 12)
        let parsed = rbs::rb1x::Song1x::parse(&data).map_err(|e| {
            fail(
                1,
                format!("{}: not a valid ReBirth 1.x song: {e}", input.display()),
            )
        })?;
        let song = orb_engine::load::convert_1x(&parsed)
            .map_err(|e| fail(1, format!("{}: cannot load the song: {e}", input.display())))?;
        return Ok(Loaded {
            parsed: Parsed::Rb1x(Box::new(parsed)),
            song,
        });
    }
    let parsed = rbs::Song::parse(&data).map_err(|e| {
        fail(
            1,
            format!("{}: not a valid .rbs song: {e}", input.display()),
        )
    })?;
    let song = orb_engine::load::convert(&parsed).map_err(|e| {
        fail(
            1,
            format!("{}: cannot load the song: {e:?}", input.display()),
        )
    })?;
    Ok(Loaded {
        parsed: Parsed::Rbs(Box::new(parsed)),
        song,
    })
}

/// Warns of what the render cannot do as the original would: pattern mode.
pub fn warn_unsupported(song: &Song) {
    if song.globals.song_mode == 0 {
        eprintln!(
            "orb: warning: the song is in pattern mode; the original cannot export it, the \
             output is the engine's song-mode render of the loop"
        );
    }
}

/// The drum machines that play in the song, or that step into a fault: "808" and "909"
/// (adaptado de OpenRB-338 task-337).
pub fn drums_playing(song: &Song) -> Vec<&'static str> {
    // A drum machine is audible when it is enabled and a pattern it plays has a step: the
    // initial selection (controller 1, `params[1]`) plus the values of its controller-1 track
    // events (tracks 3 and 4, docs/song_load.md section 5). With no such event the initial
    // selection plays throughout.
    // The enable flag counts as on when the chunk or any enable event (controller 0) sets it.
    // A pattern longer than 16 steps counts as having one: its later steps read the bytes after
    // it (OB-27), such as the next pattern's length, the bass drum of its step 16. A pattern of
    // length 0 counts, enabled or not: its step divides by zero, which the engine's device
    // models and the placeholder does not.
    let plays = |params: &[u8], track: usize, patterns: &[DrumPattern]| {
        let played = || {
            std::iter::once(params[1])
                .chain(
                    song.tracks[track]
                        .iter()
                        .filter(|e| e.ctrl == 1)
                        .map(|e| e.value),
                )
                .filter_map(|p| patterns.get(p as usize))
        };
        let enabled = params[0] != 0
            || song.tracks[track]
                .iter()
                .any(|e| e.ctrl == 0 && e.value != 0);
        played().any(|p| p.length == 0)
            || enabled
                && played()
                    .any(|p| p.length > 16 || p.steps.iter().any(|s| s.iter().any(|&c| c != 0)))
    };
    let mut v = Vec::new();
    if plays(&song.tr808.params, 3, &song.tr808.patterns) {
        v.push("808");
    }
    if plays(&song.tr909.params, 4, &song.tr909.patterns) {
        v.push("909");
    }
    v
}

/// Reads and parses an `.rbm` file.
pub fn read_mod(path: &Path) -> Result<rbm::Rbm, Fail> {
    let bytes = crate::fs::read(path)
        .map_err(|e| fail(1, format!("{}: cannot read the mod: {e}", path.display())))?;
    rbm::Rbm::parse(bytes).map_err(|e| fail(1, format!("{}: {e}", path.display())))
}

/// The mod's samples on top of the built-in ones, from the parsed mod: a slot the mod lacks
/// stays built in. Only a recrypted mod (`orb mod recrypt`) loads: with the key bytes orb
/// embeds. Any other mod is an error that names the fix; orb render, compare and play never
/// read RB20FUL.DAT (task-063).
pub fn load_mod_rbm(rbm: &rbm::Rbm, builtin: &SampleSet, name: &str) -> Result<SampleSet, Fail> {
    let Some(table) = rbm::KeyTable::embedded(rbm).filter(|t| rbm.slots_covered(t)) else {
        return Err(fail(
            1,
            format!(
                "{name}: the song plays a drum machine with this mod, which is not recrypted. \
                 Run `orb mod recrypt --rb20ful RB20FUL.DAT {name} -o OUT.rbm` once and use OUT.rbm",
            ),
        ));
    };
    let loaded = rbm
        .load_samples(&table, builtin)
        .map_err(|e| fail(1, format!("{name}: {e}")))?;
    Ok(loaded.set)
}

/// Reads and parses an `.rbm` file, then [`load_mod_rbm`].
pub fn load_mod(path: &Path, builtin: &SampleSet) -> Result<SampleSet, Fail> {
    let rbm = read_mod(path)?;
    load_mod_rbm(&rbm, builtin, &path.display().to_string())
}

/// [`load_mod`] from the mod's bytes, not a file: the web player has no filesystem, so a
/// downloaded mod loads from memory instead of a cache file (the cache write failed on every
/// web load — "cannot cache the mod (operation not supported on this platform)" — and the
/// failure failed the whole song, so no song with a mod ever loaded on the web).
pub fn load_mod_bytes(bytes: Vec<u8>, builtin: &SampleSet, name: &str) -> Result<SampleSet, Fail> {
    let rbm = rbm::Rbm::parse(bytes).map_err(|e| fail(1, format!("{name}: {e}")))?;
    load_mod_rbm(&rbm, builtin, name)
}

/// The mastering chain an export renders with (Elton, 18/12): the
/// chosen style preset on the master bus (character already overlaid),
/// the Master Rack (its `character` axis included), the machine and
/// voice strips and the rack's bitcrusher — exactly as they play.
/// `None` (the CLI/corpus default) is the suite off, byte-identical.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct ExportMastering {
    pub bus: orb_engine::mastering::MasterBusSettings,
    pub machine_strips: orb_engine::mastering::MachineStripSettings,
    pub voice_strips: orb_engine::mastering::VoiceStripSettings,
    pub rack: orb_engine::master_rack::MasterRackSettings,
    pub bitcrush: orb_engine::bitcrush::BitcrushSettings,
}

impl ExportMastering {
    /// Lay the chain on a fresh export engine, in the live frame's order.
    pub fn apply(&self, engine: &mut Engine) {
        engine.frame.set_machine_strips(self.machine_strips);
        engine.frame.set_voice_strips(self.voice_strips);
        engine.frame.set_master_rack(self.rack);
        engine.frame.set_bitcrush(self.bitcrush);
        engine.frame.set_master_bus(self.bus);
    }
}

/// The kit names a song loads with: its `RKIT` chunk per machine when
/// present, else its GLOB mod on both machines (an old song), else
/// Standard. The song's own assignment always wins — nothing is
/// inherited from the previously open song.
pub fn kit_names_of(source: &rbs::Song) -> [String; 2] {
    let name = |r: &rbs::KitRef| match r {
        rbs::KitRef::Standard => STANDARD.to_string(),
        rbs::KitRef::Mod { name } => name.clone(),
        rbs::KitRef::User { dir } => dir.clone(),
    };
    match &source.rkit {
        Some(rkit) => [name(&rkit.tr808), name(&rkit.tr909)],
        None => [source.glob.mod_name.clone(), source.glob.mod_name.clone()],
    }
}

/// The Master Rack's bitcrusher settings of a song's `BCSH` chunk: the
/// defaults when the song has none.
pub fn bitcrush_of(chunk: Option<&rbs::Bcsh>) -> orb_engine::bitcrush::BitcrushSettings {
    use orb_engine::bitcrush::{BitcrushSettings, CrushMode};
    let Some(c) = chunk else {
        return BitcrushSettings::default();
    };
    // fronteira: chunk adulterado (NaN/extremo) nunca chega ao DSP
    // cru (auditoria 20/12, C-05)
    let mut s = BitcrushSettings {
        enabled: c.enabled,
        mode: match c.mode {
            1 => CrushMode::HighCrush,
            2 => CrushMode::SineCrush,
            _ => CrushMode::Bitcrush,
        },
        rate: c.rate,
        bits: c.bits,
        mix: c.mix,
        level_db: c.level_db,
    };
    s.sanitize();
    s
}

/// The Master Rack front layer's settings of a song's `MRCK` chunk:
/// the defaults (rack off) when the song has none or its body does
/// not parse; fields a newer writer added are ignored, missing ones
/// default.
pub fn master_rack_of(chunk: Option<&rbs::Mrck>) -> orb_engine::master_rack::MasterRackSettings {
    let Some(c) = chunk else {
        return orb_engine::master_rack::MasterRackSettings::default();
    };
    let mut s: orb_engine::master_rack::MasterRackSettings =
        serde_json::from_str(&c.json).unwrap_or_default();
    s.sanitize();
    s
}

/// The mastering suite's master bus settings of a song's `MBUS` chunk: the
/// defaults when the song has none.
pub fn master_bus_of(chunk: Option<&rbs::Mbus>) -> orb_engine::mastering::MasterBusSettings {
    use orb_engine::mastering::{LimTarget, MasterBusSettings, MasterPreset};
    let Some(c) = chunk else {
        return MasterBusSettings::default();
    };
    let mut s = MasterBusSettings {
        enabled: c.enabled,
        preset: match c.preset {
            1 => MasterPreset::HardTechno,
            2 => MasterPreset::Techno,
            3 => MasterPreset::DrumAndBass,
            4 => MasterPreset::House,
            5 => MasterPreset::Acid,
            6 => MasterPreset::Hardstyle,
            7 => MasterPreset::Trance,
            8 => MasterPreset::Psytrance,
            9 => MasterPreset::Electro,
            10 => MasterPreset::Dubstep,
            11 => MasterPreset::MinimalDeep,
            12 => MasterPreset::MelodicTechno,
            13 => MasterPreset::LiquidDnb,
            14 => MasterPreset::Neurofunk,
            _ => MasterPreset::None,
        },
        eq_bypass: c.eq_bypass,
        glue_bypass: c.glue_bypass,
        mb_bypass: c.mb_bypass,
        sat_bypass: c.sat_bypass,
        clip_bypass: c.clip_bypass,
        img_bypass: c.img_bypass,
        lim_target: match c.lim_target {
            1 => LimTarget::Streaming,
            _ => LimTarget::Club,
        },
        lim_true_peak: c.lim_true_peak,
        lim_bypass: c.lim_bypass,
        eq_hpf_hz: c.eq_hpf_hz,
        eq_peak_freq_hz: c.eq_peak_freq_hz,
        eq_peak_gain_db: c.eq_peak_gain_db,
        eq_peak2_freq_hz: c.eq_peak2_freq_hz,
        eq_peak2_gain_db: c.eq_peak2_gain_db,
        eq_shelf_freq_hz: c.eq_shelf_freq_hz,
        eq_shelf_gain_db: c.eq_shelf_gain_db,
        glue_threshold_db: c.glue_threshold_db,
        glue_ratio: c.glue_ratio,
        glue_attack_ms: c.glue_attack_ms,
        glue_release_ms: c.glue_release_ms,
        glue_makeup_db: c.glue_makeup_db,
        mb_xover_low_hz: c.mb_xover_low_hz,
        mb_xover_high_hz: c.mb_xover_high_hz,
        mb_threshold_db: c.mb_threshold_db,
        mb_ratio: c.mb_ratio,
        mb_gain_db: c.mb_gain_db,
        mb_attack_ms: c.mb_attack_ms,
        mb_release_ms: c.mb_release_ms,
        sat_drive_db: c.sat_drive_db,
        sat_mix: c.sat_mix,
        clip_drive_db: c.clip_drive_db,
        clip_knee_db: c.clip_knee_db,
        img_mono_hz: c.img_mono_hz,
        img_width: c.img_width,
        lim_ceiling_club_db: c.lim_ceiling_club_db,
        lim_ceiling_stream_db: c.lim_ceiling_stream_db,
        lim_release_ms: c.lim_release_ms,
        lim_input_db: c.lim_input_db,
    };
    s.sanitize();
    s
}

/// One channel strip's settings of an `MSTR`/`VSTR` strip chunk.
pub fn channel_strip_of(chunk: &rbs::StripChunk) -> orb_engine::mastering::ChannelStripSettings {
    let mut s = orb_engine::mastering::ChannelStripSettings {
        enabled: chunk.enabled,
        eq_bypass: chunk.eq_bypass,
        comp_bypass: chunk.comp_bypass,
        sat_bypass: chunk.sat_bypass,
        eq_hpf_hz: chunk.eq_hpf_hz,
        eq_peak1_freq_hz: chunk.eq_peak1_freq_hz,
        eq_peak1_gain_db: chunk.eq_peak1_gain_db,
        eq_peak2_freq_hz: chunk.eq_peak2_freq_hz,
        eq_peak2_gain_db: chunk.eq_peak2_gain_db,
        eq_shelf_gain_db: chunk.eq_shelf_gain_db,
        eq_lpf_hz: chunk.eq_lpf_hz,
        comp_threshold_db: chunk.comp_threshold_db,
        comp_ratio: chunk.comp_ratio,
        comp_attack_ms: chunk.comp_attack_ms,
        comp_release_ms: chunk.comp_release_ms,
        sat_drive_db: chunk.sat_drive_db,
        sat_mix: chunk.sat_mix,
    };
    s.sanitize();
    s
}

/// The mastering suite's machine strips' settings of a song's `MSTR`
/// chunk: the defaults when the song has none.
pub fn machine_strips_of(chunk: Option<&rbs::Mstr>) -> orb_engine::mastering::MachineStripSettings {
    let Some(c) = chunk else {
        return orb_engine::mastering::MachineStripSettings::default();
    };
    orb_engine::mastering::MachineStripSettings {
        strips: c.strips.clone().map(|s| channel_strip_of(&s)),
    }
}

/// The mastering suite's voice strips' settings of a song's `VSTR` chunk:
/// the defaults when the song has none.
pub fn voice_strips_of(chunk: Option<&rbs::Vstr>) -> orb_engine::mastering::VoiceStripSettings {
    let Some(c) = chunk else {
        return orb_engine::mastering::VoiceStripSettings::default();
    };
    orb_engine::mastering::VoiceStripSettings {
        strips: c.strips.clone().map(|s| channel_strip_of(&s)),
    }
}

impl ExportMastering {
    /// The mastering chain a song file carries in its chunks
    /// (MBUS/MRCK/MSTR/VSTR/BCSH): `None` when it carries none of
    /// them, so an old song renders byte-identical, unmastered.
    pub fn of_song(source: &rbs::Song) -> Option<Self> {
        if source.mbus.is_none()
            && source.mrck.is_none()
            && source.mstr.is_none()
            && source.vstr.is_none()
            && source.bcsh.is_none()
        {
            return None;
        }
        Some(ExportMastering {
            bus: master_bus_of(source.mbus.as_ref()),
            machine_strips: machine_strips_of(source.mstr.as_ref()),
            voice_strips: voice_strips_of(source.vstr.as_ref()),
            rack: master_rack_of(source.mrck.as_ref()),
            bitcrush: bitcrush_of(source.bcsh.as_ref()),
        })
    }
}

/// The dedicated FX racks a song file carries: the fixed machines'
/// `RFXD` entries and the rack modules' dedicated racks (`RACK`).
pub fn dedicated_specs_of(source: &rbs::Song) -> Vec<orb_engine::studio::DedicatedFxSpec> {
    use orb_engine::studio::{DedicatedFxSettings, DedicatedFxSpec, DedicatedOwner};
    let mut specs = Vec::new();
    if let Some(rfxd) = &source.rfxd {
        for entry in &rfxd.entries {
            specs.push(DedicatedFxSpec {
                owner: DedicatedOwner::Fixed(entry.owner),
                settings: DedicatedFxSettings::from(&entry.fx),
            });
        }
    }
    if let Some(rack) = &source.rack {
        for entry in &rack.entries {
            if let Some(fx) = &entry.dedicated {
                specs.push(DedicatedFxSpec {
                    owner: DedicatedOwner::Module(entry.id),
                    settings: DedicatedFxSettings::from(fx),
                });
            }
        }
    }
    specs
}

/// Renders songs, each in a new engine with every device, sharing the tables and the sample
/// sets: the built-in drum samples (the embedded standard mod's, `rbm::standard`) and one set
/// per mod file used.
pub struct Renderer {
    pub tables: Arc<Tables>,
    /// The 303 engine of the render: DW-303 circuit (main, default) or
    /// ReBirth (corpus/compatibility, `orb render --rebirth-303`).
    pub dw303: bool,
    /// Circuit 303 SUB in the render (off by default).
    pub dw_sub303: bool,
    /// The drum samples the caller already composed (the UI export:
    /// each fixed machine's own kit, treated by voice, exactly as it
    /// plays — Elton, 18/12: two different mod kits exported as the
    /// single GLOB mod). When set, the song's GLOB mod is not resolved.
    pub drum_samples: Option<Arc<SampleSet>>,
    /// The mastering chain of the export; `None` renders unmastered
    /// unless `source` carries the mastering chunks.
    pub mastering: Option<ExportMastering>,
    /// The song file as parsed (`orb render`): its chunks compose the
    /// app chain — each machine's RKIT kit treated by voice, the
    /// dedicated FX racks and the mastering suite — exactly as the
    /// app plays and exports it (Elton, 20/12). `None` (corpus,
    /// compare, the UI export, which composes its own) renders the
    /// single GLOB mod unmastered, byte-identical to before.
    pub source: Option<Arc<rbs::Song>>,
    /// A declared starting master preset (`orb render
    /// --master-preset`): its bus replaces the song's, announced by
    /// the caller, never applied silently.
    pub master_preset: Option<orb_engine::mastering::MasterPreset>,
    mods: ModOpts,
    mod_sets: HashMap<PathBuf, Arc<SampleSet>>,
}

impl Renderer {
    pub fn new(mods: ModOpts) -> Self {
        Renderer {
            tables: Arc::new(Tables::new()),
            dw303: true,
            dw_sub303: false,
            drum_samples: None,
            mastering: None,
            source: None,
            master_preset: None,
            mods,
            mod_sets: HashMap::new(),
        }
    }

    /// The export of `song` after `idle_blocks` idle blocks: interleaved int16 stereo.
    /// `label` names the song in a warning.
    pub fn render(&mut self, label: &str, song: &Song, idle_blocks: u32) -> Result<Vec<i16>, Fail> {
        self.render_as(
            label,
            song,
            idle_blocks,
            &mut |_, _, _| {},
            |engine, song, idle, _| export::export_song(engine, song, idle),
        )
    }

    /// [`Renderer::render`] in steps, reporting `("Exporting", done, total)` as the
    /// rendering calls go (the native export's status line): the same samples.
    pub fn render_progress(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
        progress: ExportProgress,
    ) -> Result<Vec<i16>, Fail> {
        self.render_as(
            label,
            song,
            idle_blocks,
            progress,
            |engine, song, idle, report| {
                let e = export::export_song_steps(engine, song, idle)?;
                Ok(stepped(e, engine, &mut |d, t| report("Exporting", d, t)))
            },
        )
    }

    /// [`Renderer::render`] as interleaved `f32` stereo, without the int16 conversion:
    /// the 24-bit WAV's render (`orb render --wav24`, the Export browser's "wav 24-bit"),
    /// keeping the resolution below 16 bits the Master Rack and master bus produce.
    pub fn render_f32(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
    ) -> Result<Vec<f32>, Fail> {
        self.render_as(
            label,
            song,
            idle_blocks,
            &mut |_, _, _| {},
            |engine, song, idle, _| export::export_song_f32(engine, song, idle),
        )
    }

    /// [`Renderer::render_f32`] in steps, reporting `("Exporting", done, total)`.
    pub fn render_f32_progress(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
        progress: ExportProgress,
    ) -> Result<Vec<f32>, Fail> {
        self.render_as(
            label,
            song,
            idle_blocks,
            progress,
            |engine, song, idle, report| {
                let e = export::export_song_steps_f32(engine, song, idle)?;
                Ok(stepped(e, engine, &mut |d, t| report("Exporting", d, t)))
            },
        )
    }

    fn render_as<T>(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
        progress: ExportProgress,
        export_song: impl FnOnce(
            &mut Engine,
            &Song,
            u32,
            ExportProgress,
        ) -> Result<Vec<T>, orb_engine::frame::LoadRefused>,
    ) -> Result<Vec<T>, Fail> {
        let samples = self.samples(label, song)?;
        let devices = if self.dw303 {
            Devices::implemented(samples)
        } else {
            Devices::implemented_rebirth(samples)
        };
        let mut engine = Engine::new(self.tables.clone(), devices);
        // the frame's selection (module 303s follow it) matches the devices'
        engine.set_dw303(self.dw303);
        engine.set_dw_sub303(self.dw_sub303);
        if let Some(source) = &self.source {
            let specs = dedicated_specs_of(source);
            if !specs.is_empty() {
                engine.frame.set_dedicated(&specs);
            }
        }
        let mastering = self
            .mastering
            .or_else(|| self.source.as_deref().and_then(ExportMastering::of_song));
        // a declared family preset carries the input gain its LUFS
        // target needs over the app chain (measured on the demos:
        // hard-techno chain alone landed -10.5 LUFS, +7 dB landed -7.20, target -6..-4)
        let preset_bus = |preset| {
            use orb_engine::mastering::MasterPreset;
            let mut bus = orb_engine::mastering::MasterBusSettings::preset(preset);
            bus.lim_input_db = match preset {
                MasterPreset::HardTechno | MasterPreset::Hardstyle => 7.0,
                MasterPreset::DrumAndBass
                | MasterPreset::Neurofunk
                | MasterPreset::Techno
                | MasterPreset::Dubstep => 6.5,
                MasterPreset::None => 0.0,
                _ => 5.0,
            };
            // hold the family true-peak ceiling under oversampled
            // measurement (the hard proof measured -0.26 over -0.3)
            bus.lim_ceiling_club_db -= 0.2;
            bus.lim_ceiling_stream_db -= 0.2;
            bus
        };
        let mastering = match (mastering, self.master_preset) {
            (Some(mut m), Some(preset)) => {
                m.bus = preset_bus(preset);
                Some(m)
            }
            (None, Some(preset)) => Some(ExportMastering {
                bus: preset_bus(preset),
                ..ExportMastering::default()
            }),
            (m, None) => m,
        };
        if let Some(mastering) = &mastering {
            mastering.apply(&mut engine);
        }
        let samples = export_song(&mut engine, song, idle_blocks, progress)
            .map_err(|r| fail(1, format!("{label}: {r}")))?;
        // A render call that faults in the original (a divide by zero: the PCF's, or a step
        // function's on a pattern of length 0) writes nothing; the output is what the original
        // writes, but say why it is silent or repeats itself.
        if let Some(f) = engine.fault() {
            eprintln!(
                "orb: warning: {label}: the original's render calls fault here: {}; {} render \
                 calls faulted, the first in block {}, and each left its output unwritten, so the \
                 export is silent or repeats earlier audio from there",
                f.first, f.calls, f.block
            );
        }
        Ok(samples)
    }

    /// The drum samples `song` renders with: its mod's on top of the built-in kit, or the
    /// built-in kit, or none when no drum machine plays.
    pub fn samples(&mut self, label: &str, song: &Song) -> Result<Option<Arc<SampleSet>>, Fail> {
        if let Some(samples) = &self.drum_samples {
            return Ok(Some(samples.clone()));
        }
        if let Some(source) = self.source.clone() {
            return self.app_samples(label, song, &source);
        }
        // The mod is resolved for every song, so that a missing one is an error even when no
        // drum machine plays (and then needs no key file: nothing of it is read).
        let kit = mods::resolve(&self.mods, label, &song.mod_name)?;
        // The drum samples are given only to a song that plays a drum machine; a 303-only song
        // renders without them (its drum machines play no step, so the silent placeholders the
        // engine uses without samples are exact), and a mod it names is never read.
        let samples = if drums_playing(song).is_empty() {
            None
        } else {
            let builtin = rbm::standard::builtin_samples();
            match kit {
                Kit::Standard => Some(builtin),
                Kit::Mod(path) => {
                    if !self.mod_sets.contains_key(&path) {
                        let set = load_mod(&path, &builtin)?;
                        self.mod_sets.insert(path.clone(), Arc::new(set));
                    }
                    Some(self.mod_sets[&path].clone())
                }
            }
        };
        Ok(samples)
    }

    /// The drum samples as the app plays them: each fixed machine's
    /// own kit (the `RKIT` names, else the GLOB mod on both), a mod
    /// kit treated by voice from the embedded index, composed into
    /// one set. A user-folder kit has no loader yet: it warns and
    /// that machine plays the built-in kit, as in the app.
    fn app_samples(
        &mut self,
        label: &str,
        song: &Song,
        source: &rbs::Song,
    ) -> Result<Option<Arc<SampleSet>>, Fail> {
        let playing = drums_playing(song);
        if playing.is_empty() {
            return Ok(None);
        }
        let names = kit_names_of(source);
        let user = [
            matches!(
                source.rkit.as_ref().map(|r| &r.tr808),
                Some(rbs::KitRef::User { .. })
            ),
            matches!(
                source.rkit.as_ref().map(|r| &r.tr909),
                Some(rbs::KitRef::User { .. })
            ),
        ];
        // `--mod FILE` overrides the mod machines: a machine the
        // song's RKIT puts on Standard stays Standard (a GLOB-only
        // Standard song still takes the explicit file, as before),
        // and the file's samples
        // are treated by the file's own INFO name, never by the name
        // of a kit that is not there
        let override_name = self.mods.mod_file.as_ref().and_then(|f| {
            crate::fs::read(f)
                .ok()
                .and_then(|b| rbm::Rbm::parse(b).ok())
                .and_then(|r| r.info().map(|i| i.name.clone()))
        });
        let mut warned = false;
        let mut kits = [Kit::Standard, Kit::Standard];
        let mut treat_names = names.clone();
        for m in 0..2 {
            if !playing.contains(&["808", "909"][m]) {
                continue;
            }
            if user[m] {
                eprintln!(
                    "orb: warning: {label}: the user kit folder {:?} is not supported yet; \
                     the built-in kit plays on the {}",
                    names[m],
                    ["808", "909"][m]
                );
            } else if let Some(file) = &self.mods.mod_file {
                let rkit_standard = matches!(
                    source
                        .rkit
                        .as_ref()
                        .map(|r| { if m == 0 { &r.tr808 } else { &r.tr909 } }),
                    Some(rbs::KitRef::Standard)
                );
                if !rkit_standard {
                    if !crate::fs::is_file(file) {
                        return Err(fail(1, format!("--mod {}: no such file", file.display())));
                    }
                    if !warned
                        && !override_name
                            .as_deref()
                            .is_some_and(|n| mods::names_match(n, &names[m]))
                    {
                        warned = true;
                        eprintln!(
                            "orb: warning: {label}: --mod {} (mod name {:?}) is not the mod \
                             the song names ({:?}); the original would not load it for this song",
                            file.display(),
                            override_name.clone().unwrap_or_default(),
                            names[m]
                        );
                    }
                    kits[m] = Kit::Mod(file.clone());
                    // no INFO name: no treatment, never the absent
                    // kit's treatment over the file's samples
                    treat_names[m] = override_name.clone().unwrap_or_default();
                }
            } else {
                kits[m] = mods::resolve(&self.mods, label, &names[m])?;
            }
        }
        if !std::env::var("ORB_DRUM_KIT_MASTERING").is_ok_and(|v| v == "off") {
            crate::drum_kit_mastering::ensure_embedded();
        }
        let builtin = rbm::standard::builtin_samples();
        let mut halves: [Option<Arc<SampleSet>>; 2] = [None, None];
        for m in 0..2 {
            halves[m] = Some(match &kits[m] {
                Kit::Standard => builtin.clone(),
                Kit::Mod(path) => {
                    if !self.mod_sets.contains_key(path) {
                        let set = load_mod(path, &builtin)?;
                        self.mod_sets.insert(path.clone(), Arc::new(set));
                    }
                    crate::drum_kit_mastering::treated(&self.mod_sets[path], &treat_names[m], m)
                }
            });
        }
        let [a, b] = halves;
        Ok(match (a, b) {
            (Some(_), Some(_)) if kits[0] == kits[1] && treat_names[0] == treat_names[1] => {
                // one kit on both machines: each half treated in turn,
                // as the app composes it
                let set = match &kits[0] {
                    Kit::Standard => builtin,
                    Kit::Mod(path) => {
                        let s = crate::drum_kit_mastering::treated(
                            &self.mod_sets[path],
                            &treat_names[0],
                            0,
                        );
                        crate::drum_kit_mastering::treated(&s, &treat_names[1], 1)
                    }
                };
                Some(set)
            }
            (Some(a), Some(b)) => Some(Arc::new(SampleSet::composed(&a, &b))),
            (a, b) => a.or(b),
        })
    }

    /// Renders `song` and writes it to `output`, encoded by `format` (`orb render`'s output,
    /// and the UI export's). The 24-bit WAV renders `f32` all the way to
    /// [`encode::encode24`]; every other format renders the int16 export as before.
    pub fn render_to_file(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
        format: Format,
        quality: f32,
        output: &Path,
    ) -> Result<(), Fail> {
        let bytes = if format == Format::Wav24 {
            encode::encode24(&self.render_f32(label, song, idle_blocks)?)
        } else {
            let samples = self.render(label, song, idle_blocks)?;
            encode::encode(format, &samples, quality)
                .map_err(|e| fail(1, format!("encoding failed: {e}")))?
        };
        crate::fs::write(output, &bytes)
            .map_err(|e| fail(1, format!("{}: cannot write: {e}", output.display())))
    }

    /// [`Renderer::render_to_file`] reporting each step's progress — "Exporting" the
    /// render, "Encoding" the encoding, "Writing" the file's write — for the native
    /// export's status line (desktop and APK, Elton 19/12: the percentage in each
    /// step, as the web already showed). The file is [`Renderer::render_to_file`]'s,
    /// byte for byte: the render is the web's stepped export and the FLAC the web's
    /// stepped encoder.
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_file_progress(
        &mut self,
        label: &str,
        song: &Song,
        idle_blocks: u32,
        format: Format,
        quality: f32,
        output: &Path,
        progress: ExportProgress,
    ) -> Result<(), Fail> {
        let bytes = if format == Format::Wav24 {
            let samples = self.render_f32_progress(label, song, idle_blocks, progress)?;
            encode::encode24_progress(&samples, &mut |d, t| progress("Encoding", d, t))
        } else {
            let samples = self.render_progress(label, song, idle_blocks, progress)?;
            encode::encode_progress(format, &samples, quality, &mut |d, t| {
                progress("Encoding", d, t)
            })
            .map_err(|e| fail(1, format!("encoding failed: {e}")))?
        };
        progress("Writing", 0, 1);
        crate::fs::write(output, &bytes)
            .map_err(|e| fail(1, format!("{}: cannot write: {e}", output.display())))?;
        progress("Writing", 1, 1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_mod_bytes_loads_the_embedded_standard_mod() {
        // the web player loads a downloaded mod from its bytes, never
        // from a cache file (no filesystem on wasm): the bytes path must
        // load the same samples as the file path.
        let builtin = rbm::standard::builtin_samples();
        let from_bytes = load_mod_bytes(rbm::standard::EMBEDDED.to_vec(), &builtin, "Standard.rbm")
            .expect("Standard.rbm loads from bytes");
        for id in orb_engine::samples::FIRST_ID..=orb_engine::samples::LAST_ID {
            assert_eq!(
                from_bytes.get(id).frames(),
                builtin.get(id).frames(),
                "slot {id} differs between the bytes and file paths"
            );
        }
    }

    /// task-337: a played drum pattern of length 0 counts even disabled (its step faults), and
    /// one longer than 16 counts when enabled (its later steps read the bytes after it).
    #[test]
    fn drums_playing_counts_zero_and_long_lengths() {
        let song = || orb_engine::load::convert(&rbs::Song::empty()).unwrap();
        let mut s = song();
        s.tr808.params[0] = 0;
        s.tr808.patterns[0].length = 16;
        s.tr808.patterns[0].steps = [[0; 12]; 16];
        assert!(
            drums_playing(&s).is_empty(),
            "disabled, empty: {:?}",
            drums_playing(&s)
        );
        s.tr808.patterns[0].length = 0;
        assert_eq!(drums_playing(&s), ["808"], "length 0 faults even disabled");
        s.tr808.patterns[0].length = 20;
        assert!(drums_playing(&s).is_empty(), "long but disabled");
        s.tr808.params[0] = 1;
        assert_eq!(
            drums_playing(&s),
            ["808"],
            "length 20 enabled plays past the 16th"
        );
    }

    /// The native export's progress (Elton 19/12): each step reports an advancing
    /// percentage, and neither the samples nor the file change for it.
    #[test]
    fn render_to_file_progress_advances_each_step_same_file() {
        let song = orb_engine::load::convert(&rbs::Song::empty()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("plain.flac");
        let stepped_path = dir.path().join("stepped.flac");
        let mut r = Renderer::new(ModOpts::default());
        r.render_to_file("empty", &song, 160, Format::Flac, DEFAULT_QUALITY, &plain)
            .unwrap();
        let mut seen: Vec<(&'static str, usize, usize)> = Vec::new();
        r.render_to_file_progress(
            "empty",
            &song,
            160,
            Format::Flac,
            DEFAULT_QUALITY,
            &stepped_path,
            &mut |phase, d, t| seen.push((phase, d, t)),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(&plain).unwrap(),
            std::fs::read(&stepped_path).unwrap(),
            "the stepped export's file differs"
        );
        for phase in ["Exporting", "Encoding", "Writing"] {
            let steps: Vec<(usize, usize)> = seen
                .iter()
                .filter(|(p, _, _)| *p == phase)
                .map(|&(_, d, t)| (d, t))
                .collect();
            assert!(!steps.is_empty(), "{phase} never reported: {seen:?}");
            assert_eq!(steps.first().unwrap().0, 0, "{phase} starts at 0");
            let (done, total) = *steps.last().unwrap();
            assert_eq!(done, total, "{phase} ends at its total: {steps:?}");
            assert!(
                steps.windows(2).all(|w| w[1].0 >= w[0].0),
                "{phase} goes backwards: {steps:?}"
            );
        }
        // the render itself has intermediate steps, not just 0 and 100%
        assert!(
            seen.iter()
                .any(|&(p, d, t)| p == "Exporting" && d > 0 && d < t),
            "no intermediate Exporting step: {seen:?}"
        );
        // phases run in order
        let order: Vec<&str> = seen.iter().map(|(p, _, _)| *p).collect();
        let last_exporting = order.iter().rposition(|p| *p == "Exporting").unwrap();
        let first_encoding = order.iter().position(|p| *p == "Encoding").unwrap();
        let last_encoding = order.iter().rposition(|p| *p == "Encoding").unwrap();
        let first_writing = order.iter().position(|p| *p == "Writing").unwrap();
        assert!(last_exporting < first_encoding && last_encoding < first_writing);
    }

    /// The app chain from the chunks: no mastering chunk renders
    /// without the mastering suite (kit treatment still applies, as
    /// in the app); a chunk composes the chain, and the dedicated
    /// racks come from RFXD.
    #[test]
    fn app_chain_comes_from_the_song_chunks() {
        let mut source = rbs::Song::empty();
        assert!(ExportMastering::of_song(&source).is_none());
        assert!(dedicated_specs_of(&source).is_empty());
        assert_eq!(
            kit_names_of(&source),
            [
                "Standard ReBirth".to_string(),
                "Standard ReBirth".to_string()
            ]
        );
        source.rkit = Some(rbs::Rkit {
            tr808: rbs::KitRef::Mod {
                name: "Kit A".into(),
            },
            tr909: rbs::KitRef::Standard,
        });
        assert_eq!(
            kit_names_of(&source),
            ["Kit A".to_string(), "Standard ReBirth".to_string()]
        );
        source.rfxd = Some(rbs::Rfxd {
            entries: vec![rbs::RfxdEntry {
                owner: 2,
                fx: rbs::DedicatedFx {
                    dist_enabled: true,
                    dist_amount: 700,
                    ..rbs::DedicatedFx::default()
                },
            }],
        });
        let specs = dedicated_specs_of(&source);
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].owner, orb_engine::studio::DedicatedOwner::Fixed(2));
        assert!(specs[0].settings.dist.enabled);
        assert!((specs[0].settings.dist.amount - 0.7).abs() < 1e-9);
    }

    /// `--mod` overrides mod machines only: an RKIT Standard machine
    /// that plays stays the built-in kit, the mod machine plays the
    /// file, and a machine that does not play never resolves (or
    /// errors on) its missing kit.
    #[test]
    fn app_samples_mod_override_respects_standard() {
        let mut source = rbs::Song::empty();
        source.rkit = Some(rbs::Rkit {
            tr808: rbs::KitRef::Standard,
            tr909: rbs::KitRef::Mod {
                name: "Kit Que Nao Existe".into(),
            },
        });
        let mut song = orb_engine::load::convert(&source).unwrap();
        song.tr808.params[0] = 1;
        song.tr808.patterns[0].length = 16;
        song.tr808.patterns[0].steps[0][0] = 1;
        song.tr909.params[0] = 1;
        song.tr909.patterns[0].length = 16;
        song.tr909.patterns[0].steps[0][0] = 1;
        let builtin = rbm::standard::builtin_samples();
        let mut renderer = Renderer::new(ModOpts {
            mod_file: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/Standard.rbm")),
            ..ModOpts::default()
        });
        renderer.source = Some(Arc::new(source.clone()));
        let samples = renderer
            .samples("test", &song)
            .unwrap()
            .expect("drums play");
        // the Standard 808 half is the built-in kit, untouched by
        // the override file; the 909 half is the file (the standard
        // mod itself here), treated by its own INFO name
        assert_eq!(
            samples.get(orb_engine::samples::FIRST_ID).audio(),
            builtin.get(orb_engine::samples::FIRST_ID).audio()
        );
        assert_eq!(
            samples.get(orb_engine::samples::FIRST_ID + 25).audio(),
            builtin.get(orb_engine::samples::FIRST_ID + 25).audio()
        );
        // a stopped machine's missing kit never resolves: only the
        // 808 plays, no override, the absent 909 kit is no error
        song.tr909.params[0] = 0;
        song.tr909.patterns[0].steps = [[0; 12]; 16];
        let mut renderer = Renderer::new(ModOpts::default());
        renderer.source = Some(Arc::new(source));
        assert!(renderer.samples("test", &song).unwrap().is_some());
    }

    #[test]
    fn load_mod_bytes_rejects_garbage() {
        let builtin = rbm::standard::builtin_samples();
        assert!(load_mod_bytes(vec![0u8; 64], &builtin, "garbage.rbm").is_err());
    }
}
