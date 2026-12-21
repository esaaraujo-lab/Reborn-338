//! The open song as a document (task-047): the song file it came from, where it is saved, whether
//! it has unsaved changes, the mod it names, and the way back from the panel's state to an `.rbs`
//! file.
//!
//! The original keeps the song in the engine and, to save, asks every device for its data block
//! (`sub_43920E` and its siblings `sub_438BCE`..`sub_43A1F4`, docs/song_load.md section 4.10) and
//! passes them to the RBS writer `sub_438025`. orb's engine holds the same blocks in the panel and
//! the link: [`compose`] takes the song file as it was read, and puts over it everything the
//! panel can change (the controllers, the pattern selection and on/off switches, the patterns,
//! the mixer, the transport's tempo, mode, loop and shuffle, the sound model and the mod name).
//! The user text, unknown chunks and unused bytes stay as read. Tracks always come from the
//! engine, as task-080's changed decision requires (task-143): rejected events are absent,
//! constructor events and merged recordings are included, and a stop's prune is reflected only
//! after it has run. An unedited save need not be byte-identical to its source. In song mode
//! the device values come from
//! the engine's pattern-mode copies ([`Link::song_mode_blocks`]), which the original's queries
//! reply with then (docs/song_load.md section 4.11), not from the panel, which shows the live
//! values the tracks set. The original saves the tracks it reads back from the DLL.

use std::path::{Path, PathBuf};

use orb_cli::info::SongFacts;
use orb_cli::mods::{Kit, STANDARD};
use orb_engine::seq::Event as TrackEvent;
use orb_engine::song::{Device, Song as EngineSong};

use crate::link::{self, Link, ROW_DEVICES};
use crate::model::Panel;

/// A song that has been opened or made.
pub struct Document {
    /// The song file as read (or an empty song for a new one and a 1.x import).
    pub source: rbs::Song,
    /// The facts of a ReBirth 1.x song, for File > Info: `source` is only a stand-in for it
    /// (task-123). Dropped when the song is saved, which makes it an RBS 4.2 file.
    pub facts_1x: Option<SongFacts>,
    /// Where it is saved; `None` until the first Save As.
    pub path: Option<PathBuf>,
    /// Edited since it was opened or saved.
    pub modified: bool,
    /// The mod the song names (GLOB): "Standard ReBirth" or a mod's INFO menu name. A mod that
    /// was not found keeps its name here while the standard kit plays.
    pub mod_name: String,
    /// The kit that plays.
    pub kit: Kit,
    /// The kit each fixed drum machine plays (Elton, 14/12): index 0
    /// the 808, 1 the 909, by INFO name ("Standard ReBirth" for the
    /// built-in kit). The song's `RKIT` chunk carries them; the GLOB
    /// mod name (`mod_name`) references one mod for stock ReBirth.
    pub kit_names: [String; 2],
    /// The resolved kit file per machine (Standard when the named mod
    /// is missing and the built-in kit plays that machine).
    pub kits: [Kit; 2],
}

impl Document {
    /// A new, empty song on the built-in kit.
    pub fn new() -> Self {
        Self {
            source: rbs::Song::empty(),
            facts_1x: None,
            path: None,
            modified: false,
            mod_name: STANDARD.into(),
            kit: Kit::Standard,
            kit_names: [STANDARD.into(), STANDARD.into()],
            kits: [Kit::Standard, Kit::Standard],
        }
    }

    /// The name shown in the window title and the prompts.
    pub fn name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(|| "Untitled".into(), |n| n.to_string_lossy().into_owned())
    }
}

/// Where the web page saves the document it last saved with Save As (task-172, task-327): the
/// document's number, its memory path and the browser's target (a file handle or a download).
/// Generic in the target so the transitions are tested natively; the page uses `SaveTarget`.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveSlot<T> {
    pub serial: u64,
    pub path: PathBuf,
    pub target: T,
}

impl<T> SaveSlot<T> {
    /// The slot is for the open document: the same number, and the document's file is still
    /// the slot's path (a save that failed leaves the document without one).
    pub fn is_for(&self, serial: u64, doc_path: Option<&Path>) -> bool {
        self.serial == serial && doc_path == Some(self.path.as_path())
    }

    /// Save writes again to the slot's target: its path, if the slot is for the document.
    pub fn again(&self, serial: u64, doc_path: Option<&Path>) -> Option<&Path> {
        self.is_for(serial, doc_path).then_some(self.path.as_path())
    }

    /// The target for a save to `path` of the document `serial` (before the document has
    /// taken `path`): the slot's target when it names that path.
    pub fn target_for(&self, serial: u64, path: &Path) -> Option<&T> {
        (self.serial == serial && self.path == path).then_some(&self.target)
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

/// The `rbs` song of a song loaded from a ReBirth 1.x file: the 1.x format has no `rbs::Song`,
/// so the empty song stands in, with the engine song's mod name and the song information (the
/// devices come from the panel when the song is saved). Its tracks are empty here: the import's
/// lists are in the order of the MIDI tracks, not of the ticks (several MIDI tracks feed the
/// mixer). At save time [`compose`] uses [`set_engine_tracks`] with [`Link::loaded_tracks`],
/// the same path as for 4.x songs, as the original's save writes the engine's lists.
pub fn source_of_1x(engine: &EngineSong, song: &rbs::rb1x::Song1x) -> rbs::Song {
    let mut s = rbs::Song::empty();
    s.glob.mod_name = engine.mod_name.clone();
    // the import copies the song information into the document's USRI fields (`sub_430BA0`,
    // 0x431039..0x431078), so a save writes it (docs/song_load.md 12.6)
    let u = orb_cli::info::Usri1x::of(song);
    s.usri.window_title = u.title;
    s.usri.text = u.text;
    s.usri.web_page = u.web_page;
    s.usri.show_on_open = u.show_on_open;
    s
}

/// Puts the engine's tracks into `s`: the TRAK writer `sub_437CFF` reads each track back from
/// the DLL (song msg 22, 0x437DE6, in list order, `sub_10020EC0`) and writes each tick as
/// `8 * tick / 192` (0x437E9E) after the one before (0x437EA4). The DLL's lists are sorted by
/// tick (`sub_10014750`), so the positions never go back. `rbs::Track::build` writes a position
/// below the one before as a wrap past 2^32 (what a file's own deltas may do) and refuses
/// nothing, so an unsorted list here is a bug of the model, checked in debug builds.
pub fn set_engine_tracks(s: &mut rbs::Song, tracks: &[Vec<TrackEvent>; 9]) {
    for (t, events) in tracks.iter().enumerate() {
        s.tracks[t].events = events
            .iter()
            .map(|e| rbs::Event {
                pos: e.tick as u32 / 24,
                ctrl: e.ctrl,
                value: e.value,
            })
            .collect();
        debug_assert!(
            s.tracks[t].events.windows(2).all(|w| w[0].pos <= w[1].pos),
            "track {t}: events not sorted by position"
        );
    }
}

/// The session's modules, from the `RACK` chunk of the song as read (empty when the song
/// has none: the fixed rack).
pub fn modules_of(source: &rbs::Song) -> Vec<orb_engine::rack::ModuleSpec> {
    source
        .rack
        .as_ref()
        .map(|rack| {
            rack.entries
                .iter()
                .map(orb_engine::rack::ModuleSpec::from_rbs)
                .collect()
        })
        .unwrap_or_default()
}

/// The `RACK` chunk of a module list and its dedicated racks: `None` when the list
/// is empty, so a song with no modules writes no new chunk and stays byte-clean
/// of the fork's extension. A module's dedicated rack rides in its entry (`RACK`
/// v2); a rack for a module that is not in the list is dropped.
pub fn rack_of(
    modules: &[orb_engine::rack::ModuleSpec],
    dedicated: &[(crate::rack_layout::Owner, rbs::DedicatedFx)],
) -> Option<rbs::Rack> {
    if modules.is_empty() {
        return None;
    }
    Some(rbs::Rack {
        entries: modules
            .iter()
            .map(|m| {
                let mut entry = orb_engine::rack::ModuleSpec::to_rbs(m);
                entry.dedicated = dedicated
                    .iter()
                    .find(|(owner, _)| *owner == crate::rack_layout::Owner::Module(m.id))
                    .map(|(_, fx)| *fx);
                entry
            })
            .collect(),
    })
}

/// The session's dedicated racks, from the `RACK` chunk (modules) and the `RFXD`
/// chunk (the fixed rack) of the song as read: one pair per owner that has one.
/// Empty when the song has none.
pub fn dedicated_fx_of(source: &rbs::Song) -> Vec<(crate::rack_layout::Owner, rbs::DedicatedFx)> {
    use crate::rack_layout::Owner;
    let mut pairs: Vec<(Owner, rbs::DedicatedFx)> = Vec::new();
    if let Some(rack) = &source.rack {
        for entry in &rack.entries {
            if let Some(fx) = &entry.dedicated {
                pairs.push((Owner::Module(entry.id), *fx));
            }
        }
    }
    if let Some(rfxd) = &source.rfxd {
        for entry in &rfxd.entries {
            pairs.push((Owner::Fixed(entry.owner as usize), entry.fx));
        }
    }
    pairs.sort_by_key(|(owner, _)| match owner {
        Owner::Fixed(row) => *row as u32,
        Owner::Module(id) => 1000 + id,
    });
    pairs
}

/// The `RFXD` chunk of the fixed rack's dedicated racks: `None` when no fixed
/// instrument has one, so a song without dedicated racks writes no new chunk.
/// A module's rack never lands here (it rides in its `RACK` entry).
pub fn rfxd_of(dedicated: &[(crate::rack_layout::Owner, rbs::DedicatedFx)]) -> Option<rbs::Rfxd> {
    let entries: Vec<rbs::RfxdEntry> = dedicated
        .iter()
        .filter_map(|(owner, fx)| match owner {
            crate::rack_layout::Owner::Fixed(row) if *row <= 4 => Some(rbs::RfxdEntry {
                owner: *row as u8,
                fx: *fx,
            }),
            _ => None,
        })
        .collect();
    if entries.is_empty() {
        None
    } else {
        Some(rbs::Rfxd { entries })
    }
}

/// The `RKIT` chunk of a song's mod: `None` when the mod is the built-in kit, so a song
/// on the standard kit writes no new chunk. A mod names both fixed machines (a mod
/// swaps the whole set today); a divergent per-machine assignment comes from the file
/// and is kept by [`compose`] while the mod does not change.
pub fn rkit_for_mod(mod_name: &str) -> Option<rbs::Rkit> {
    if mod_name == STANDARD {
        return None;
    }
    Some(rbs::Rkit {
        tr808: rbs::KitRef::Mod {
            name: mod_name.into(),
        },
        tr909: rbs::KitRef::Mod {
            name: mod_name.into(),
        },
    })
}

/// The `RKIT` chunk of a per-machine kit assignment: `None` when both
/// machines play the built-in kit (no new chunk, the old song stays
/// byte-identical); a divergent assignment writes both references.
pub fn rkit_of(kit_names: &[String; 2]) -> Option<rbs::Rkit> {
    if kit_names.iter().all(|n| n == STANDARD) {
        return None;
    }
    let of = |n: &String| {
        if n == STANDARD {
            rbs::KitRef::Standard
        } else {
            rbs::KitRef::Mod { name: n.clone() }
        }
    };
    Some(rbs::Rkit {
        tr808: of(&kit_names[0]),
        tr909: of(&kit_names[1]),
    })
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

/// The `RGEN` chunk of the GENERATE menu's settings: `None` when nothing is set, so a
/// song without a GENERATE choice writes no new chunk.
pub fn rgen_of(state: &crate::rgen::GenState) -> Option<rbs::Rgen> {
    if state.is_empty() {
        return None;
    }
    Some(rbs::Rgen {
        lines: crate::rgen::encode(state),
    })
}

/// The `SMPL` chunk of the panel's sampler state: `None` when the sampler is
/// empty (the default patterns and parameters, no sample in any lane), so a
/// song without a sampler writes no new chunk and stays byte-identical.
pub fn smpl_of(panel: &Panel) -> Option<rbs::Smpl> {
    let empty = *panel.sampler_patterns == *orb_engine::studio::sampler::default_patterns()
        && panel.sampler_params() == orb_engine::tr909::DEFAULT_PARAMS
        && panel
            .sampler_ext
            .iter()
            .all(|e| *e == rbs::SmplPatternExt::default())
        && panel.sampler_song.is_empty()
        && panel.sampler_samples.iter().all(|s| s.is_none())
        && panel.sampler_alt_samples.iter().all(|s| s.is_none());
    if empty {
        return None;
    }
    Some(rbs::Smpl {
        patterns: *panel.sampler_patterns,
        params: panel.sampler_params(),
        ext: panel.sampler_ext,
        song: panel.sampler_song.clone(),
        kit: panel.sampler_kit.clone(),
        alt: std::array::from_fn(|i| {
            panel.sampler_alt_samples[i]
                .as_ref()
                .map(|s| rbs::SmplLane {
                    name: s.name.clone(),
                    format: s.format.clone(),
                    bytes: (*s.bytes).clone(),
                })
        }),
        lanes: std::array::from_fn(|i| {
            panel.sampler_samples[i].as_ref().map(|s| rbs::SmplLane {
                name: s.name.clone(),
                format: s.format.clone(),
                bytes: (*s.bytes).clone(),
            })
        }),
    })
}

/// The `BCSH` chunk of the Master Rack's bitcrusher settings: `None` when the
/// unit is off with its defaults, so a song without a bitcrusher writes no new
/// chunk and stays byte-identical.
pub fn bcsh_of(settings: &orb_engine::bitcrush::BitcrushSettings) -> Option<rbs::Bcsh> {
    if *settings == orb_engine::bitcrush::BitcrushSettings::default() {
        return None;
    }
    Some(rbs::Bcsh {
        enabled: settings.enabled,
        mode: settings.mode as u8,
        rate: settings.rate,
        bits: settings.bits,
        mix: settings.mix,
        level_db: settings.level_db,
    })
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

/// The `MRCK` chunk of the Master Rack front layer's settings: `None`
/// when the rack is off with its defaults, so a song without a rack
/// writes no new chunk and stays byte-identical.
pub fn mrck_of(settings: &orb_engine::master_rack::MasterRackSettings) -> Option<rbs::Mrck> {
    if *settings == orb_engine::master_rack::MasterRackSettings::default() {
        return None;
    }
    Some(rbs::Mrck {
        json: serde_json::to_string(settings).unwrap_or_default(),
    })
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

/// The `MBUS` chunk of the mastering suite's master bus settings: `None`
/// when the bus is off with its defaults, so a song without a master bus
/// writes no new chunk and stays byte-identical.
pub fn mbus_of(
    settings: &orb_engine::mastering::MasterBusSettings,
    preset_name: &str,
) -> Option<rbs::Mbus> {
    if *settings == orb_engine::mastering::MasterBusSettings::default() && preset_name.is_empty() {
        return None;
    }
    Some(rbs::Mbus {
        enabled: settings.enabled,
        preset: settings.preset as u8,
        eq_bypass: settings.eq_bypass,
        glue_bypass: settings.glue_bypass,
        mb_bypass: settings.mb_bypass,
        sat_bypass: settings.sat_bypass,
        clip_bypass: settings.clip_bypass,
        img_bypass: settings.img_bypass,
        lim_target: settings.lim_target as u8,
        lim_true_peak: settings.lim_true_peak,
        lim_bypass: settings.lim_bypass,
        eq_hpf_hz: settings.eq_hpf_hz,
        eq_peak_freq_hz: settings.eq_peak_freq_hz,
        eq_peak_gain_db: settings.eq_peak_gain_db,
        eq_peak2_freq_hz: settings.eq_peak2_freq_hz,
        eq_peak2_gain_db: settings.eq_peak2_gain_db,
        eq_shelf_freq_hz: settings.eq_shelf_freq_hz,
        eq_shelf_gain_db: settings.eq_shelf_gain_db,
        glue_threshold_db: settings.glue_threshold_db,
        glue_ratio: settings.glue_ratio,
        glue_attack_ms: settings.glue_attack_ms,
        glue_release_ms: settings.glue_release_ms,
        glue_makeup_db: settings.glue_makeup_db,
        mb_xover_low_hz: settings.mb_xover_low_hz,
        mb_xover_high_hz: settings.mb_xover_high_hz,
        mb_threshold_db: settings.mb_threshold_db,
        mb_ratio: settings.mb_ratio,
        mb_gain_db: settings.mb_gain_db,
        mb_attack_ms: settings.mb_attack_ms,
        mb_release_ms: settings.mb_release_ms,
        sat_drive_db: settings.sat_drive_db,
        sat_mix: settings.sat_mix,
        clip_drive_db: settings.clip_drive_db,
        clip_knee_db: settings.clip_knee_db,
        img_mono_hz: settings.img_mono_hz,
        img_width: settings.img_width,
        lim_ceiling_club_db: settings.lim_ceiling_club_db,
        lim_ceiling_stream_db: settings.lim_ceiling_stream_db,
        lim_release_ms: settings.lim_release_ms,
        lim_input_db: settings.lim_input_db,
        name: preset_name.to_string(),
    })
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

/// One channel strip's settings as an `MSTR`/`VSTR` strip chunk.
pub fn strip_of(settings: &orb_engine::mastering::ChannelStripSettings) -> rbs::StripChunk {
    rbs::StripChunk {
        enabled: settings.enabled,
        eq_bypass: settings.eq_bypass,
        comp_bypass: settings.comp_bypass,
        sat_bypass: settings.sat_bypass,
        eq_hpf_hz: settings.eq_hpf_hz,
        eq_peak1_freq_hz: settings.eq_peak1_freq_hz,
        eq_peak1_gain_db: settings.eq_peak1_gain_db,
        eq_peak2_freq_hz: settings.eq_peak2_freq_hz,
        eq_peak2_gain_db: settings.eq_peak2_gain_db,
        eq_shelf_gain_db: settings.eq_shelf_gain_db,
        eq_lpf_hz: settings.eq_lpf_hz,
        comp_threshold_db: settings.comp_threshold_db,
        comp_ratio: settings.comp_ratio,
        comp_attack_ms: settings.comp_attack_ms,
        comp_release_ms: settings.comp_release_ms,
        sat_drive_db: settings.sat_drive_db,
        sat_mix: settings.sat_mix,
    }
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

/// The `MSTR` chunk of the mastering suite's machine strips' settings:
/// `None` when every strip is off with its defaults, so a song without
/// machine strips writes no new chunk and stays byte-identical.
pub fn mstr_of(settings: &orb_engine::mastering::MachineStripSettings) -> Option<rbs::Mstr> {
    if *settings == orb_engine::mastering::MachineStripSettings::default() {
        return None;
    }
    Some(rbs::Mstr {
        strips: std::array::from_fn(|i| strip_of(&settings.strips[i])),
    })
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

/// The `VSTR` chunk of the mastering suite's voice strips' settings:
/// `None` when every strip is off with its defaults, so a song without
/// voice strips writes no new chunk and stays byte-identical.
pub fn vstr_of(settings: &orb_engine::mastering::VoiceStripSettings) -> Option<rbs::Vstr> {
    if *settings == orb_engine::mastering::VoiceStripSettings::default() {
        return None;
    }
    Some(rbs::Vstr {
        strips: std::array::from_fn(|i| strip_of(&settings.strips[i])),
    })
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

/// A composed song as a standard `.rbs`: every fork chunk stripped (RKIT, RACK,
/// RFXD, RGEN, SMPL, BCSH, the mastering suite's MBUS/MSTR/VSTR and the
/// `.rbsx`'s OGEN), so the four devices are
/// byte-identical to the song as saved and a plain ReBirth opens it. Unknown
/// chunks the fork does not own are kept, as a normal save keeps them. The
/// container is the standard RB40 even when the song was loaded from an `.rbse`:
/// a standard `.rbs` is, by definition, one another OpenRB opens.
pub fn standard_rbs(song: &rbs::Song) -> rbs::Song {
    let mut song = song.clone();
    song.container = rbs::Container::Rb40;
    song.rkit = None;
    song.rack = None;
    song.rfxd = None;
    song.rgen = None;
    song.smpl = None;
    song.bcsh = None;
    song.mbus = None;
    song.mstr = None;
    song.vstr = None;
    song.mrck = None;
    song.unknown.retain(|u| u.tag != crate::rbsx::TAG);
    song
}

/// The song to write: `base` with the panel's state (`link` has the patterns) over it.
/// `modules` is the session's rack (the `RACK` chunk); `dedicated` is the session's
/// dedicated racks (the `RACK` chunk for modules, the `RFXD` chunk for the fixed
/// rack); `mod_name` is the song's mod; `rgen` is the GENERATE menu's settings (the
/// `RGEN` chunk, `None` when nothing is set); `smpl` is the sampler's state (the
/// `SMPL` chunk, `None` when the sampler is empty); `bcsh` is the Master Rack's
/// bitcrusher settings (the `BCSH` chunk, `None` when the unit is off with its
/// defaults).
#[allow(clippy::too_many_arguments)]
pub fn compose(
    base: &rbs::Song,
    panel: &Panel,
    link: &Link,
    mod_name: &str,
    modules: &[orb_engine::rack::ModuleSpec],
    dedicated: &[(crate::rack_layout::Owner, rbs::DedicatedFx)],
    rgen: Option<rbs::Rgen>,
    smpl: Option<rbs::Smpl>,
    bcsh: Option<rbs::Bcsh>,
    mbus: Option<rbs::Mbus>,
    mstr: Option<rbs::Mstr>,
    vstr: Option<rbs::Vstr>,
    mrck: Option<rbs::Mrck>,
) -> rbs::Song {
    compose_inner(
        base, panel, link, mod_name, modules, dedicated, rgen, smpl, bcsh, mbus, mstr, vstr, mrck,
        None,
    )
}

/// [`compose`] with the session's per-machine kit assignment written
/// as the `RKIT` chunk exactly (Elton, 14/12): the kit bars' choice
/// persists, divergent machines included; both Standard writes no
/// chunk. The GLOB mod name still references a mod for stock ReBirth.
#[allow(clippy::too_many_arguments)]
pub fn compose_rkit(
    base: &rbs::Song,
    panel: &Panel,
    link: &Link,
    mod_name: &str,
    modules: &[orb_engine::rack::ModuleSpec],
    dedicated: &[(crate::rack_layout::Owner, rbs::DedicatedFx)],
    rgen: Option<rbs::Rgen>,
    smpl: Option<rbs::Smpl>,
    bcsh: Option<rbs::Bcsh>,
    kit_names: &[String; 2],
    mbus: Option<rbs::Mbus>,
    mstr: Option<rbs::Mstr>,
    vstr: Option<rbs::Vstr>,
    mrck: Option<rbs::Mrck>,
) -> rbs::Song {
    compose_inner(
        base,
        panel,
        link,
        mod_name,
        modules,
        dedicated,
        rgen,
        smpl,
        bcsh,
        mbus,
        mstr,
        vstr,
        mrck,
        Some(rkit_of(kit_names)),
    )
}

#[allow(clippy::too_many_arguments)]
fn compose_inner(
    base: &rbs::Song,
    panel: &Panel,
    link: &Link,
    mod_name: &str,
    modules: &[orb_engine::rack::ModuleSpec],
    dedicated: &[(crate::rack_layout::Owner, rbs::DedicatedFx)],
    rgen: Option<rbs::Rgen>,
    smpl: Option<rbs::Smpl>,
    bcsh: Option<rbs::Bcsh>,
    mbus: Option<rbs::Mbus>,
    mstr: Option<rbs::Mstr>,
    vstr: Option<rbs::Vstr>,
    mrck: Option<rbs::Mrck>,
    rkit: Option<Option<rbs::Rkit>>,
) -> rbs::Song {
    let mut s = base.clone();
    // What the load made of the file's bytes, for a file of the current version: a controller
    // the panel still shows as loaded keeps the byte of the file, so that the quirks of the
    // load (the 909's mid tom decay is copied from the low tom's, `docs/song_load.md` 4.8) do
    // not rewrite a byte the user did not touch. An older file is written with the values the
    // load made of it (a 4.1 file has every mixer channel enabled): it is a 4.2 file now.
    let current = (base.head.major, base.head.minor, base.head.revision) == (4, 2, 0);
    let engine = orb_engine::load::convert(base).ok();
    let loaded = engine.as_ref().filter(|_| current);
    set_engine_tracks(&mut s, link.loaded_tracks());
    s.head.major = 4;
    s.head.minor = 2;
    s.head.revision = 0;
    // sets a byte to the panel's value (when it has one) unless that is what the load made
    let put = |slot: &mut u8, new: Option<u8>, was: Option<u8>| {
        if let Some(n) = new
            && was != Some(n)
        {
            *slot = n;
        }
    };

    let t = &panel.transport;
    let g = &mut s.glob;
    g.song_mode = t.song_mode as u8;
    g.loop_on = t.looping as u8;
    g.tempo = t.tempo as u32;
    g.loop_start = t.loop_start as u32;
    g.loop_end = t.loop_end as u32;
    g.shuffle = panel.value("transport.shuffle").unwrap_or(g.shuffle);
    g.mod_name = mod_name.into();
    g.vintage = panel.vintage as u8;

    // In song mode the original's save writes the devices' pattern-mode copies, not the live
    // values the tracks and the panel set (docs/song_load.md 4.11): those are the engine's
    // saved blocks. In pattern mode, and before the panel has followed a song just loaded, the
    // panel's values are the ones (the live values, and the song's blocks after a load). The
    // mixer's master and channel enables are saved live in both modes (query 138), so they are
    // the panel's, which has the edits the engine has not run yet.
    let saved = link.song_mode_blocks();

    let lm = loaded.as_ref().map(|e| &e.mixer);
    let sm = saved.map(|b| b.mixer);
    put(
        &mut s.mixer.master,
        panel.value("master.fader"),
        lm.map(|m| m.master),
    );
    put(
        &mut s.mixer.comp_id,
        Some(sm.map_or(panel.comp_id, |m| m.comp_id)),
        lm.map(|m| m.comp_id),
    );
    put(
        &mut s.mixer.pcf_id,
        Some(sm.map_or(panel.pcf_id, |m| m.pcf_id)),
        lm.map(|m| m.pcf_id),
    );
    for (c, ch) in s.mixer.channels.iter_mut().enumerate() {
        let n = c + 1;
        let get = |name: &str| panel.value(&format!("mixer{n}.{name}"));
        let was = lm.map(|m| m.channels[c]);
        let new: [Option<u8>; 5] = match sm.map(|m| m.channels[c]) {
            Some(e) => [e.level, e.pan, e.send, e.dist, e.reverb_send].map(Some),
            None => ["level", "pan", "delay", "dist", "reverb"].map(get),
        };
        put(&mut ch.enabled, get("mute"), was.map(|w| w.enabled));
        put(&mut ch.level, new[0], was.map(|w| w.level));
        put(&mut ch.pan, new[1], was.map(|w| w.pan));
        put(&mut ch.delay_send, new[2], was.map(|w| w.delay_send));
        put(&mut ch.dist, new[3], was.map(|w| w.dist));
        put(&mut ch.reverb_send, new[4], was.map(|w| w.reverb_send));
    }

    // The controllers: controller c of a device is parameter c of its block.
    let was = |d: Device, c: usize| -> Option<u8> {
        let e = loaded.as_ref()?;
        match d {
            Device::Tb303_1 => e.tb303[0].params.get(c),
            Device::Tb303_2 => e.tb303[1].params.get(c),
            Device::Tr808 => e.tr808.params.get(c),
            Device::Tr909 => e.tr909.params.get(c),
            Device::Delay => e.delay.params.get(c),
            Device::Pcf => e.pcf.params.get(c),
            Device::Distortion => e.dist.params.get(c),
            Device::Compressor => e.comp.params.get(c),
            Device::Mixer => None,
        }
        .copied()
    };
    for (id, (d, c)) in link::controls() {
        // a device without a block (a drum machine without drum samples is a placeholder) has
        // the panel's value, which is the load's: nothing follows it
        let v = saved
            .and_then(|b| b.param(d, c))
            .or_else(|| panel.value(&id));
        let (c, Some(v)) = (c as usize, v) else {
            continue;
        };
        let slot = match d {
            Device::Tb303_1 => s.tb303[0].params.get_mut(c),
            Device::Tb303_2 => s.tb303[1].params.get_mut(c),
            Device::Tr808 => s.tr808.params.get_mut(c),
            Device::Tr909 => s.tr909.params.get_mut(c),
            Device::Delay => s.delay.values.get_mut(c),
            Device::Pcf => s.pcf.values.get_mut(c),
            Device::Distortion => s.dist.values.get_mut(c),
            Device::Compressor => s.comp.values.get_mut(c),
            Device::Mixer => None,
        };
        if let Some(slot) = slot {
            put(slot, Some(v), was(d, c));
        }
    }
    // The selected pattern of each pattern device (controller 1).
    for (r, d) in ROW_DEVICES.into_iter().enumerate() {
        let p = saved
            .and_then(|b| b.param(d, 1))
            .or(Some(panel.rows[r].pattern));
        let slot = match d {
            Device::Tb303_1 => &mut s.tb303[0].params[1],
            Device::Tb303_2 => &mut s.tb303[1].params[1],
            Device::Tr808 => &mut s.tr808.params[1],
            _ => &mut s.tr909.params[1],
        };
        put(slot, p, was(d, 1));
    }

    // The patterns: 98 bytes (a 303) or 194 (a drum machine) each, as the engine holds them.
    let pats = link.patterns();
    for (synth, bytes) in s.tb303.iter_mut().zip(pats) {
        for (p, pat) in synth.patterns.iter_mut().enumerate() {
            let b = &bytes[p * 98..(p + 1) * 98];
            pat.shuffle = b[0];
            pat.length = b[1];
            for (i, st) in pat.steps.iter_mut().enumerate() {
                let b = &b[2 + 6 * i..8 + 6 * i];
                // the flag bits 5..7 are not the engine's: they stay as read
                (st.note, st.slide, st.accent) = (b[0], b[1], b[2]);
                (st.up, st.down, st.rest) = (b[3], b[4], b[5]);
            }
        }
    }
    for (row, drums, is808) in [(2, &mut s.tr808, true), (3, &mut s.tr909, false)] {
        for (p, pat) in drums.patterns.iter_mut().enumerate() {
            let b = &pats[row][p * 194..(p + 1) * 194];
            pat.shuffle = b[0];
            pat.length = b[1];
            for (i, st) in pat.steps.iter_mut().enumerate() {
                for (j, v) in st.iter_mut().enumerate() {
                    let new = b[2 + 12 * i + j];
                    // the 808 stores a step as `raw != 0`: a nonzero byte read stays as read
                    if !is808 || (*v != 0) != (new != 0) {
                        *v = new;
                    }
                }
            }
        }
    }
    // The fork's chunks: the rack from the session's modules, and the fixed machines'
    // kits from the song's mod — except that a kit assignment read from the file is
    // kept while the mod has not changed, so a divergent per-machine assignment (one
    // mod on the 808, another on the 909) survives a save that only touches the panel.
    // A module's dedicated rack rides in its `RACK` entry, a fixed instrument's in
    // the `RFXD` chunk; a song with neither writes no new chunk.
    s.rack = rack_of(modules, dedicated);
    s.rfxd = rfxd_of(dedicated);
    // The GENERATE menu's settings ride in the `RGEN` chunk; a song with none set writes
    // no new chunk, so an old song stays byte-identical apart from the panel's edits.
    s.rgen = rgen;
    // The sampler's state rides in the `SMPL` chunk; an empty sampler writes no chunk.
    s.smpl = smpl;
    // The Master Rack's bitcrusher settings ride in the `BCSH` chunk; a unit off
    // with its defaults writes no chunk.
    s.bcsh = bcsh;
    // The mastering suite's settings ride in the `MBUS`/`MSTR`/`VSTR` chunks;
    // a bus and strips off with their defaults write no chunk.
    s.mbus = mbus;
    s.mstr = mstr;
    s.vstr = vstr;
    // The Master Rack front layer rides in the `MRCK` chunk; a rack off
    // with its defaults writes no chunk.
    s.mrck = mrck;
    s.rkit = match rkit {
        Some(rkit) => rkit,
        None if mod_name == base.glob.mod_name => base.rkit.clone(),
        None => rkit_for_mod(mod_name),
    };
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web page's New -> Save (picker) -> Save: the second Save writes to the chosen file
    /// without asking, and the title's name is the chosen file's (task-327).
    #[test]
    fn save_after_save_as_writes_to_the_chosen_file() {
        let mut doc = Document::new();
        let serial = 3;
        assert_eq!(doc.name(), "Untitled");
        // the picker answers: web_save_to sets the slot, save_to takes the path
        let path = PathBuf::from("/Songs/Mine.rbs");
        let slot = SaveSlot {
            serial,
            path: path.clone(),
            target: "handle",
        };
        // before the save went through, Save asks (the document has no path)
        assert_eq!(slot.again(serial, doc.path.as_deref()), None);
        assert_eq!(slot.target_for(serial, &path), Some(&"handle"));
        doc.path = Some(path.clone());
        doc.modified = false;
        assert_eq!(doc.name(), "Mine.rbs");
        // Save again: to the same target, no picker
        assert_eq!(
            slot.again(serial, doc.path.as_deref()),
            Some(path.as_path())
        );
        // another document (New, Open) does not inherit the target
        assert!(!slot.is_for(serial + 1, doc.path.as_deref()));
        // a Save As to another name does not use this slot's target
        assert_eq!(slot.target_for(serial, Path::new("/Songs/Other.rbs")), None);
    }

    /// C-05: MBUS/BCSH/MSTR/VSTR adulterados (NaN, extremo) entram
    /// sanitizados — clamp na fronteira, nunca valor cru no DSP.
    /// Sem chunk, os defaults (corpus sem chunk byte-idêntico).
    #[test]
    fn chunks_adulterados_entram_sanitizados() {
        let mb = orb_engine::mastering::MasterBusSettings {
            enabled: true,
            ..Default::default()
        };
        let mut chunk = mbus_of(&mb, "").unwrap();
        chunk.lim_ceiling_club_db = f32::NAN;
        chunk.lim_input_db = 1e30;
        chunk.glue_ratio = f32::INFINITY;
        let got = master_bus_of(Some(&chunk));
        assert_eq!(got.lim_ceiling_club_db, -12.0, "NaN cai no piso");
        assert_eq!(got.lim_input_db, 24.0, "extremo clampa no teto");
        assert_eq!(got.glue_ratio, 20.0);
        assert_eq!(
            master_bus_of(None),
            orb_engine::mastering::MasterBusSettings::default()
        );

        let bc = orb_engine::bitcrush::BitcrushSettings {
            enabled: true,
            ..Default::default()
        };
        let mut chunk = bcsh_of(&bc).unwrap();
        chunk.rate = f32::NAN;
        chunk.mix = 99.0;
        let got = bitcrush_of(Some(&chunk));
        assert!(got.rate.is_finite());
        assert_eq!(got.mix, 1.0);
        assert_eq!(
            bitcrush_of(None),
            orb_engine::bitcrush::BitcrushSettings::default()
        );

        let mut strip = strip_of(&orb_engine::mastering::ChannelStripSettings::default());
        strip.comp_ratio = f32::NAN;
        strip.sat_mix = 99.0;
        let got = channel_strip_of(&strip);
        assert_eq!(got.comp_ratio, 1.0);
        assert_eq!(got.sat_mix, 1.0);
        // MSTR/VSTR passam pelo mesmo channel_strip_of
        let mstr = rbs::Mstr {
            strips: std::array::from_fn(|_| strip.clone()),
        };
        assert!(
            machine_strips_of(Some(&mstr))
                .strips
                .iter()
                .all(|s| s.comp_ratio.is_finite() && s.sat_mix <= 1.0)
        );
        assert_eq!(
            machine_strips_of(None),
            orb_engine::mastering::MachineStripSettings::default()
        );
        assert_eq!(
            voice_strips_of(None),
            orb_engine::mastering::VoiceStripSettings::default()
        );
    }

    fn ev(tick: i32) -> TrackEvent {
        TrackEvent {
            tick,
            ctrl: 6,
            value: 1,
        }
    }

    #[test]
    fn engine_tracks_become_positions() {
        let mut s = rbs::Song::empty();
        let mut tracks: [Vec<TrackEvent>; 9] = Default::default();
        tracks[0] = vec![ev(0), ev(24), ev(768)];
        set_engine_tracks(&mut s, &tracks);
        let pos: Vec<u32> = s.tracks[0].events.iter().map(|e| e.pos).collect();
        assert_eq!(pos, [0, 1, 32]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "events not sorted by position")]
    fn unsorted_engine_tracks_are_a_model_bug() {
        let mut s = rbs::Song::empty();
        let mut tracks: [Vec<TrackEvent>; 9] = Default::default();
        tracks[2] = vec![ev(48), ev(24)];
        set_engine_tracks(&mut s, &tracks);
    }

    #[test]
    fn smpl_of_writes_only_a_non_empty_sampler_and_applies_back() {
        // a new panel's sampler is empty: no chunk
        let panel = Panel::new();
        assert_eq!(smpl_of(&panel), None);
        // a demo pattern, a knob and a sample make one
        let mut panel = Panel::demo();
        panel.sampler_samples[0] = Some(crate::model::SampleRef {
            name: "kick.wav".into(),
            format: "wav".into(),
            bytes: std::sync::Arc::new(vec![1, 2, 3, 4]),
        });
        // the kit name and its alternate samples ride too (SMPL v5): a
        // saved song reopens with the kit whole, no download needed
        panel.sampler_kit = "Techno 1A 01".into();
        panel.sampler_alt_samples[0] = Some(crate::model::SampleRef {
            name: "BD2.aif".into(),
            format: "aif".into(),
            bytes: std::sync::Arc::new(vec![5, 6, 7]),
        });
        let smpl = smpl_of(&panel).expect("a non-empty sampler");
        assert_eq!(smpl.kit, "Techno 1A 01");
        assert_eq!(smpl.alt[0].as_ref().unwrap().name, "BD2.aif");
        // pattern 0, step 0, BD (column 1): 2 + 12 * 0 + 1
        assert_eq!(smpl.patterns[3], 2);
        assert_eq!(smpl.params[orb_engine::tr909::BD_LEVEL], 100);
        assert_eq!(smpl.lanes[0].as_ref().unwrap().name, "kick.wav");
        // back onto a fresh panel: the same state, and clearing empties it again
        let mut fresh = Panel::new();
        assert!(fresh.apply_smpl(&smpl).is_empty());
        assert_eq!(fresh.sampler_kit, "Techno 1A 01");
        assert_eq!(
            fresh.sampler_alt_samples[0].as_ref().unwrap().name,
            "BD2.aif"
        );
        assert_eq!(smpl_of(&fresh), Some(smpl));
        fresh.clear_sampler();
        assert_eq!(smpl_of(&fresh), None);
    }

    #[test]
    fn apply_smpl_skips_a_lane_over_the_cap_instead_of_failing() {
        let mut smpl = rbs::Smpl {
            patterns: *orb_engine::studio::sampler::default_patterns(),
            params: orb_engine::tr909::DEFAULT_PARAMS,
            ext: std::array::from_fn(|_| rbs::SmplPatternExt::default()),
            song: Vec::new(),
            kit: String::new(),
            alt: Default::default(),
            lanes: std::array::from_fn(|_| None),
        };
        smpl.lanes[0] = Some(rbs::SmplLane {
            name: "huge.wav".into(),
            format: "wav".into(),
            bytes: vec![0; crate::model::SAMPLE_TOTAL_CAP + 1],
        });
        let mut panel = Panel::new();
        assert_eq!(panel.apply_smpl(&smpl), vec!["huge.wav".to_string()]);
        assert!(panel.sampler_samples[0].is_none());
        assert_eq!(smpl_of(&panel), None);
    }

    #[test]
    fn fork_chunks_convert_between_the_song_and_the_session() {
        use orb_engine::rack::{KitSource, ModuleKind, ModuleSpec};
        let mut source = rbs::Song::empty();
        assert!(modules_of(&source).is_empty());
        assert_eq!(rack_of(&[], &[]), None);
        assert_eq!(rkit_for_mod(STANDARD), None);
        assert_eq!(
            rkit_for_mod("Acid Test"),
            Some(rbs::Rkit {
                tr808: rbs::KitRef::Mod {
                    name: "Acid Test".into()
                },
                tr909: rbs::KitRef::Mod {
                    name: "Acid Test".into()
                },
            })
        );
        source.rack = Some(rbs::Rack {
            entries: vec![
                rbs::RackEntry {
                    kind: rbs::RackKind::Tb303,
                    id: 1,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                rbs::RackEntry {
                    kind: rbs::RackKind::Tr808,
                    id: 2,
                    kit: Some(rbs::KitRef::Mod {
                        name: "Acid Test".into(),
                    }),
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
            ],
        });
        let modules = modules_of(&source);
        assert_eq!(
            modules,
            vec![
                ModuleSpec {
                    kind: ModuleKind::Tb303,
                    id: 1,
                    kit: KitSource::Standard,
                    plugin: None,
                },
                ModuleSpec {
                    kind: ModuleKind::Tr808,
                    id: 2,
                    kit: KitSource::Mod {
                        name: "Acid Test".into()
                    },
                    plugin: None,
                },
            ]
        );
        assert_eq!(rack_of(&modules, &[]), source.rack);
    }

    #[test]
    fn dedicated_racks_round_trip_through_the_chunks() {
        use crate::rack_layout::Owner;
        use orb_engine::rack::{KitSource, ModuleKind, ModuleSpec};
        let fx = rbs::DedicatedFx {
            dist_enabled: true,
            dist_amount: 750,
            ..rbs::DedicatedFx::default()
        };
        // fixed owners first, then modules by id — the order `dedicated_fx_of` reads
        let dedicated = vec![
            (Owner::Fixed(2), fx),
            (Owner::Fixed(4), fx),
            (Owner::Module(2), fx),
        ];
        let modules = vec![ModuleSpec {
            kind: ModuleKind::Tr808,
            id: 2,
            kit: KitSource::Standard,
            plugin: None,
        }];
        // the module's rack rides in its `RACK` entry; the fixed ones' in `RFXD`
        let rack = rack_of(&modules, &dedicated).expect("a rack with a module");
        assert_eq!(rack.entries[0].dedicated, Some(fx));
        let rfxd = rfxd_of(&dedicated).expect("an RFXD with fixed racks");
        assert_eq!(rfxd.entries.len(), 2);
        assert_eq!(rfxd.entries[0].owner, 2);
        assert_eq!(rfxd.entries[0].fx, fx);
        assert_eq!(rfxd.entries[1].owner, 4);
        // and back: both chunks read as the same pairs
        let mut source = rbs::Song::empty();
        source.rack = Some(rack);
        source.rfxd = Some(rfxd);
        assert_eq!(dedicated_fx_of(&source), dedicated);
        // no dedicated racks: the entries carry none, and no `RFXD` is written
        assert_eq!(rack_of(&modules, &[]).unwrap().entries[0].dedicated, None);
        assert_eq!(rfxd_of(&[]), None);
        assert!(dedicated_fx_of(&rbs::Song::empty()).is_empty());
        // a rack for a module that is not in the list is dropped
        assert_eq!(rack_of(&[], &dedicated), None, "no modules, no RACK chunk");
    }
}
