//! The waveform: the whole Wave at load, pre-computed offline (F7's
//! `WavePrecompute`, ported here from the discarded DJ view — the approach
//! is the same, the wiring is the app's own).
//!
//! The Live PA draws the wave as a thin strip per instance (Elton
//! 10/12: a thin wave per instance): `WavePrecompute` is wired into
//! the Live PA path — `load_instance` starts it, the frame steps it
//! a slice per frame and folds the live peaks in.
//!
//! The problem F7 solved: the wave opened as a thin bar because the peaks
//! accumulated live and were empty at load. The fix: render the whole song
//! offline at load (the export's drive: stop, locate to the content's
//! start, play, the chunks, stop/reset), with the loop OFF so the wave
//! shows the content's end, and fold the peaks into the waveform.
//!
//! - One peak per engine block (64 frames), at the block's tick, in the same 0..=1 scale as the
//!   live snapshot's master peak, so the pre-computed wave matches the live one; live peaks correct
//!   the played columns by `max()`.
//! - A fixed 8 KB chunk buffer: a long song costs no big allocation.
//! - A slice per frame (~8 ms of wall time), no threads: the same code runs native and web, the
//!   deck stays usable while the wave fills left to right.
//! - `None` when there is no content, the tempo is zero, or the load is refused — then only the
//!   live peaks fill the wave.
//!
//! The app has no rack, so F7's open question (live rack edits not in the
//! wave until the song reopens) does not apply: both instances load from file,
//! and the wave always matches the loaded song.
//!
//! The pre-compute also measures the loudness (Mixxx P1, ReplayGain) and
//! the intro/outro (Mixxx P2): the overall peak and RMS give the deck's
//! trim, and the first/last frame above −60 dBFS gives the intro's end
//! and the outro's start.

use std::sync::Arc;

use orb_engine::frame::export::{CHUNK_FRAMES, ExportRange, chunk_sizes, frame_count};
use orb_engine::frame::{Activation, BLOCK, Devices, Engine};
use orb_engine::samples::SampleSet;
use orb_engine::song::{Song, TICKS_PER_BAR};

/// The waveform's columns.
pub const WAVE_COLS: usize = 96;

/// The wall time one frame spends on a waveform pre-compute: the wave
/// fills a slice per frame, so the deck stays usable while the whole Wave
/// lands soon after load.
const WAVE_SLICE: std::time::Duration = std::time::Duration::from_millis(8);

/// One export chunk, in stereo samples: the pre-compute's render buffer.
const WAVE_BUF: usize = 2 * CHUNK_FRAMES as usize;

/// The silence threshold for the intro/outro cues: −60 dBFS.
const SILENCE_PEAK: f32 = 0.001;

/// The reference loudness the trim targets (Mixxx P1, ReplayGain): the
/// deck's trim brings the song's peak to this level.
pub const REFERENCE_PEAK: f32 = 0.89;

/// The waveform: the peak (0..=1) per column, over the song's content.
#[derive(Clone, Debug)]
pub struct Waveform {
    /// The peak (0..=1) per column.
    pub cols: [f32; WAVE_COLS],
    /// Total bars of the song (0: no song — every peak goes to column 0).
    pub total_bars: u32,
}

impl Waveform {
    pub fn new(total_bars: u32) -> Self {
        Self {
            cols: [0.0; WAVE_COLS],
            total_bars,
        }
    }

    /// The column the tick falls in.
    pub fn col_of(&self, tick: u32) -> usize {
        if self.total_bars == 0 {
            return 0;
        }
        let total = self.total_bars as u64 * TICKS_PER_BAR as u64;
        ((tick as u64 * WAVE_COLS as u64) / total.max(1)).min((WAVE_COLS - 1) as u64) as usize
    }

    /// Record a rendered block's peak at the playhead's tick: the column
    /// keeps the loudest peak seen (the kick is the tallest peak).
    pub fn push_peak(&mut self, peak: f32, tick: u32) {
        let col = self.col_of(tick);
        self.cols[col] = self.cols[col].max(peak.clamp(0.0, 1.0));
    }

    /// The peak of a column.
    pub fn peak(&self, col: usize) -> f32 {
        self.cols[col.min(WAVE_COLS - 1)]
    }
}

/// What the pre-compute measured besides the peaks.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaveStats {
    /// The loudest block peak of the whole song (0..=1).
    pub peak: f32,
    /// The RMS of the whole song (0..=1).
    pub rms: f32,
    /// The trim that brings the song to the reference loudness.
    pub trim: f32,
    /// The intro's end tick: the first block above −60 dBFS.
    pub intro_end: Option<u32>,
    /// The outro's start tick: the last block above −60 dBFS.
    pub outro_start: Option<u32>,
}

/// One deck's waveform pre-compute: the song rendered offline, a slice
/// per frame, folding peaks into the deck's `Waveform` as the slices land.
pub struct WavePrecompute {
    engine: Engine,
    /// The chunk frame counts of the content's export.
    chunks: Vec<i32>,
    /// The chunk being rendered.
    chunk: usize,
    /// Frames rendered so far (of `total_frames`).
    frames_done: usize,
    total_frames: usize,
    /// The content's end tick (the `Waveform`'s domain).
    end_tick: u32,
    /// One chunk of stereo samples.
    buf: [i16; WAVE_BUF],
    /// The start sequence (stop/locate/play) ran.
    started: bool,
    /// The last chunk rendered and the engine stopped.
    done: bool,
    /// The loudness measured so far (sum of squares + peak + frames).
    sum_sq: f64,
    peak: f32,
    /// The first/last sounding block's frame (for the intro/outro).
    first_sound: Option<usize>,
    last_sound: Option<usize>,
}

impl WavePrecompute {
    /// Start pre-computing `song`'s waveform over its whole content
    /// (`total_bars` from the deck): `None` when the song has no content,
    /// its tempo is zero, or its load is refused — the live peaks still
    /// fill the wave as the deck plays.
    pub fn new(
        tables: Arc<orb_engine::tables::Tables>,
        samples: Option<Arc<SampleSet>>,
        song: &Song,
        total_bars: u32,
    ) -> Option<Self> {
        if total_bars == 0 || song.globals.tempo == 0 {
            return None;
        }
        // the loop off: the engine plays straight through the content
        // instead of wrapping at the loop's end mid-render
        let mut song = song.clone();
        song.globals.loop_on = 0;
        let mut engine = Engine::new(tables, Devices::implemented(samples));
        engine.load(&song).ok()?;
        engine.activate(Activation::ReplacesCurrent {
            current_playing: false,
        });
        let end_tick = total_bars * TICKS_PER_BAR;
        let range = ExportRange {
            tempo: song.globals.tempo,
            loop_start: 0,
            loop_end: end_tick,
        };
        let total_frames = frame_count(range);
        if total_frames == 0 {
            return None;
        }
        Some(Self {
            engine,
            chunks: chunk_sizes(range),
            chunk: 0,
            frames_done: 0,
            total_frames,
            end_tick,
            buf: [0; WAVE_BUF],
            started: false,
            done: false,
            sum_sq: 0.0,
            peak: 0.0,
            first_sound: None,
            last_sound: None,
        })
    }

    /// Render the next slice (up to `WAVE_SLICE` of wall time) and fold
    /// its peaks into `wave`. True once the whole content is done. Every
    /// call renders at least one chunk, so a pre-compute always makes
    /// progress.
    pub fn step(&mut self, wave: &mut Waveform) -> bool {
        if self.done {
            return true;
        }
        let t0 = web_time::Instant::now();
        if !self.started {
            // the export's start: stop, locate to the content's start,
            // play — the 0-frame calls apply the messages, rendering nothing
            self.engine.stop();
            self.engine.render(&mut [], 0);
            self.engine.locate(0);
            self.engine.play();
            self.engine.render(&mut [], 0);
            self.started = true;
        }
        while self.chunk < self.chunks.len() {
            let n = self.chunks[self.chunk].max(0) as usize;
            self.engine.render(&mut self.buf, n);
            // an associated function, not a method: it takes the buffer
            // and the accumulators as separate borrows (a method taking
            // `&mut self` cannot also borrow `self.buf`)
            Self::measure(
                &self.buf[..2 * n],
                self.frames_done,
                &mut self.peak,
                &mut self.sum_sq,
                &mut self.first_sound,
                &mut self.last_sound,
            );
            fold_peaks(
                &self.buf[..2 * n],
                self.frames_done,
                self.end_tick,
                self.total_frames,
                wave,
            );
            self.frames_done += n;
            self.chunk += 1;
            if self.chunk >= self.chunks.len() {
                // the export's end: stop, reset, a 0-frame call
                self.engine.stop();
                self.engine.reset();
                self.engine.render(&mut [], 0);
                self.done = true;
                break;
            }
            if t0.elapsed() >= WAVE_SLICE {
                break;
            }
        }
        self.done
    }

    /// The measured stats so far (final once `step` returns true).
    pub fn stats(&self) -> WaveStats {
        let rms = if self.frames_done > 0 {
            (self.sum_sq / (2 * self.frames_done) as f64).sqrt() as f32
        } else {
            0.0
        };
        let trim = if self.peak > 0.0 {
            (REFERENCE_PEAK / self.peak).min(2.0)
        } else {
            1.0
        };
        let tick_of_frame = |f: usize| -> u32 {
            if self.total_frames == 0 {
                0
            } else {
                ((self.end_tick as u64 * f as u64) / self.total_frames as u64) as u32
            }
        };
        WaveStats {
            peak: self.peak,
            rms,
            trim,
            intro_end: self.first_sound.map(tick_of_frame),
            outro_start: self.last_sound.map(tick_of_frame),
        }
    }

    /// Measure one rendered chunk for the loudness and the intro/outro:
    /// the peak, the sum of squares, and the first/last block above
    /// −60 dBFS.
    fn measure(
        samples: &[i16],
        frames_done: usize,
        peak: &mut f32,
        sum_sq: &mut f64,
        first_sound: &mut Option<usize>,
        last_sound: &mut Option<usize>,
    ) {
        let mut frame = frames_done;
        let mut rest = samples;
        while rest.len() >= 2 * BLOCK {
            let (block, tail) = rest.split_at(2 * BLOCK);
            let p = block_peak(block);
            *peak = (*peak).max(p);
            for s in block {
                let v = *s as f64 / 32768.0;
                *sum_sq += v * v;
            }
            if p > SILENCE_PEAK {
                if first_sound.is_none() {
                    *first_sound = Some(frame);
                }
                *last_sound = Some(frame + BLOCK);
            }
            frame += BLOCK;
            rest = tail;
        }
        if !rest.is_empty() {
            let p = block_peak(rest);
            *peak = (*peak).max(p);
            for s in rest {
                let v = *s as f64 / 32768.0;
                *sum_sq += v * v;
            }
            if p > SILENCE_PEAK {
                if first_sound.is_none() {
                    *first_sound = Some(frame);
                }
                *last_sound = Some(frame + rest.len() / 2);
            }
        }
    }
}

/// Fold a rendered chunk's peaks into the wave: one peak per engine block
/// (64 frames), at the block's tick — the same granularity the live path
/// feeds. The tick is the block's fraction of the content, so the peaks
/// land in the columns the live playhead would fill.
fn fold_peaks(
    samples: &[i16],
    frames_start: usize,
    end_tick: u32,
    total_frames: usize,
    wave: &mut Waveform,
) {
    let mut frame = frames_start;
    let mut rest = samples;
    while rest.len() >= 2 * BLOCK {
        let (block, tail) = rest.split_at(2 * BLOCK);
        wave.push_peak(
            block_peak(block),
            tick_of(frame + BLOCK / 2, end_tick, total_frames),
        );
        frame += BLOCK;
        rest = tail;
    }
    if !rest.is_empty() {
        // the last chunk's partial block (its frame count is not a
        // multiple of the engine's block)
        wave.push_peak(
            block_peak(rest),
            tick_of(frame + rest.len() / 4, end_tick, total_frames),
        );
    }
}

/// The peak of a block's interleaved stereo samples, 0..=1 — the same
/// scale as the live snapshot's master peak.
fn block_peak(block: &[i16]) -> f32 {
    let max = block.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    max as f32 / 32768.0
}

/// The tick of a frame: its fraction of the content's frames, over the
/// content's ticks.
fn tick_of(frame: usize, end_tick: u32, total_frames: usize) -> u32 {
    if total_frames == 0 {
        return 0;
    }
    ((end_tick as u64 * frame as u64) / total_frames as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_engine::tables::Tables;

    /// A real song for the pre-compute tests: the 303 diagnostic song
    /// (a sounding 303, no drums, so no samples are needed).
    fn diag_song() -> Song {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/songs/diag/songs/303_accent0.rbs"
        );
        let bytes = std::fs::read(path).expect("the diag song exists");
        let rbs = rbs::Song::parse(&bytes).expect("the diag song parses");
        orb_engine::load::convert(&rbs).expect("the diag song converts")
    }

    #[test]
    fn wave_precompute_fills_the_wave_and_matches_the_export() {
        let song = diag_song();
        let total = crate::deck::total_bars(&song.tracks, song.globals.loop_end);
        assert!(total > 0);
        let tables = Arc::new(Tables::new());
        let mut pre = WavePrecompute::new(tables.clone(), None, &song, total)
            .expect("a sounding song pre-computes");
        let mut wave = Waveform::new(total);
        // step to completion (a safety cap: a stuck pre-compute must
        // fail, not hang the suite)
        let mut steps = 0;
        while !pre.step(&mut wave) {
            steps += 1;
            assert!(steps < 100_000, "the pre-compute stalls");
        }
        // the song sounds: some column has a peak
        assert!(
            (0..WAVE_COLS).any(|c| wave.peak(c) > 0.0),
            "the pre-computed wave is silent"
        );
        // the reference: the same song through the export, one-shot,
        // over the same content range — the peaks must match (the
        // pre-compute drives the engine with the export's own call
        // sequence, and every chunk but the last is a multiple of the
        // engine's block, so the folding grid is the same)
        let mut ref_song = song.clone();
        ref_song.globals.loop_on = 0;
        let mut engine = Engine::new(tables, Devices::implemented(None));
        engine.load(&ref_song).expect("the reference song loads");
        engine.activate(Activation::ReplacesCurrent {
            current_playing: false,
        });
        let range = ExportRange {
            tempo: ref_song.globals.tempo,
            loop_start: 0,
            loop_end: total * TICKS_PER_BAR,
        };
        let total_frames = frame_count(range);
        let mut ref_wave = Waveform::new(total);
        let mut buf = vec![0i16; WAVE_BUF];
        let mut frames_done = 0;
        engine.stop();
        engine.render(&mut [], 0);
        engine.locate(0);
        engine.play();
        engine.render(&mut [], 0);
        for n in chunk_sizes(range) {
            let n = n.max(0) as usize;
            engine.render(&mut buf, n);
            fold_peaks(
                &buf[..2 * n],
                frames_done,
                total * TICKS_PER_BAR,
                total_frames,
                &mut ref_wave,
            );
            frames_done += n;
        }
        for c in 0..WAVE_COLS {
            assert!(
                (wave.peak(c) - ref_wave.peak(c)).abs() < 1e-4,
                "column {c} differs: {} vs {}",
                wave.peak(c),
                ref_wave.peak(c)
            );
        }
        // the stats: the song sounds, so there is a peak, a trim, and an
        // intro/outro inside the content
        let stats = pre.stats();
        assert!(stats.peak > 0.0);
        assert!(stats.trim > 0.0);
        assert!(stats.intro_end.is_some());
        assert!(stats.outro_start.is_some());
    }

    #[test]
    fn wave_precompute_is_none_without_content_or_tempo() {
        let song = diag_song();
        let tables = Arc::new(Tables::new());
        assert!(WavePrecompute::new(tables.clone(), None, &song, 0).is_none());
        let mut no_tempo = song.clone();
        no_tempo.globals.tempo = 0;
        let total = crate::deck::total_bars(&no_tempo.tracks, no_tempo.globals.loop_end);
        assert!(WavePrecompute::new(tables, None, &no_tempo, total).is_none());
    }

    #[test]
    fn wave_precompute_of_an_empty_song_is_silent() {
        let tables = Arc::new(Tables::new());
        let mut song = diag_song();
        for t in song.tracks.iter_mut() {
            t.clear();
        }
        let total = crate::deck::total_bars(&song.tracks, song.globals.loop_end);
        // an empty song has no content: no pre-compute (the live peaks
        // still fill the wave as the deck plays)
        assert!(WavePrecompute::new(tables, None, &song, total).is_none());
    }
}
