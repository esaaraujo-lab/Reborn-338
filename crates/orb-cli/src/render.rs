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
use crate::mods::{self, Kit, ModOpts};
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

/// Renders songs, each in a new engine with every device, sharing the tables and the sample
/// sets: the built-in drum samples (the embedded standard mod's, `rbm::standard`) and one set
/// per mod file used.
pub struct Renderer {
    pub tables: Arc<Tables>,
    /// The 303 engine of the render: DW-303 circuit (main, default) or
    /// ReBirth (corpus/compatibility, `orb render --rebirth-303`).
    pub dw303: bool,
    /// The drum samples the caller already composed (the UI export:
    /// each fixed machine's own kit, treated by voice, exactly as it
    /// plays — Elton, 18/12: two different mod kits exported as the
    /// single GLOB mod). When set, the song's GLOB mod is not resolved.
    pub drum_samples: Option<Arc<SampleSet>>,
    /// The mastering chain of the export; `None` renders unmastered.
    pub mastering: Option<ExportMastering>,
    mods: ModOpts,
    mod_sets: HashMap<PathBuf, Arc<SampleSet>>,
}

impl Renderer {
    pub fn new(mods: ModOpts) -> Self {
        Renderer {
            tables: Arc::new(Tables::new()),
            dw303: true,
            drum_samples: None,
            mastering: None,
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
        if let Some(mastering) = &self.mastering {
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

    #[test]
    fn load_mod_bytes_rejects_garbage() {
        let builtin = rbm::standard::builtin_samples();
        assert!(load_mod_bytes(vec![0u8; 64], &builtin, "garbage.rbm").is_err());
    }
}
