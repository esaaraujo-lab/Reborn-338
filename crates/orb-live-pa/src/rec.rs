//! The Rec engine (Elton, 10/12/2026): records the mixed output of the
//! two instances to a WAV file (16-bit PCM, 44.1 kHz stereo — the engine's
//! rate, so no resampling), started and stopped by the operator. The audio
//! callback pushes the mixed frames into a lock-free ring
//! ([`orb_player::output::RecordTap`]); a writer thread drains it into
//! the file, so the callback never touches the disk. The files are
//! `recordings/live-pa-rec-NNN.wav` in the app's data folder (numbered,
//! so a take never overwrites the last one).
//!
//! A take is the post-mix signal, clamped to 16-bit: two instances at
//! full gain can push the mix past 1.0, and those samples count as
//! `clipped` in the stats the operator sees on stop. The WAV header is
//! the plain RIFF one, so a take past ~6.7 h (4 GiB) would wrap its sizes
//! — a full night outgrows one file; stop and start a new take instead.
//!
//! Markers (Elton 10/12: Rec with markers per track): the app marks the
//! take whenever a track starts playing, and the stop writes a
//! `live-pa-rec-NNN.cue` next to the WAV (one track per marker, at 75
//! fps) — the set's tracks stay separated in the recording.

use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;

use orb_player::RATE;
use orb_player::output::{DjSlot, RecordTap};

/// The ring's capacity in f32 samples (about 6 s of stereo at 44.1 kHz):
/// deep enough that a scheduling hiccup of the writer never drops a
/// block, small enough to stay out of the way.
const RING_SAMPLES: usize = 1 << 19;

/// The samples converted per writer step (stereo frames are pairs).
const CHUNK_SAMPLES: usize = 8192;

/// The take's stats, handed back when the writer finishes.
#[derive(Clone, Debug, Default)]
pub struct RecStats {
    /// The file.
    pub path: PathBuf,
    /// The stereo frames written.
    pub frames: u64,
    /// The samples that clipped (|x| > 1) before the 16-bit clamp.
    pub clipped: u64,
    /// The samples the full ring dropped.
    pub dropped: u64,
    /// The markers in the take (the `.cue` file's tracks).
    pub marks: usize,
    /// The writer's error, if the file could not be written.
    pub error: Option<String>,
}

/// One marker: the frame the track starts at, and its title.
type Mark = (u64, String);

/// A `.cue` sheet for a take: one track per marker, at 75 fps
/// (`INDEX 01 MM:SS:FF`). Titles lose their `"` (the format has no
/// escaping for them).
fn cue_sheet(wav_name: &str, marks: &[Mark]) -> String {
    let mut out = format!("FILE \"{wav_name}\" WAVE\n");
    for (i, (frames, title)) in marks.iter().enumerate() {
        let secs = frames / RATE as u64;
        let ff = (frames % RATE as u64) * 75 / RATE as u64;
        let title = title.replace('"', "");
        out.push_str(&format!(
            "  TRACK {} AUDIO\n    TITLE \"{title}\"\n    INDEX 01 {:02}:{:02}:{:02}\n",
            i + 1,
            secs / 60,
            secs % 60,
            ff
        ));
    }
    out
}

/// A streaming WAV writer: the 44-byte header goes out with placeholder
/// sizes, the PCM follows, and `finish` patches the sizes.
struct WavWriter {
    file: File,
    frames: u64,
    clipped: u64,
}

fn header(data_bytes: u32) -> [u8; 44] {
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36u32 + data_bytes).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes());
    h[22..24].copy_from_slice(&2u16.to_le_bytes());
    h[24..28].copy_from_slice(&RATE.to_le_bytes());
    h[28..32].copy_from_slice(&(RATE * 4).to_le_bytes());
    h[32..34].copy_from_slice(&4u16.to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    h
}

impl WavWriter {
    fn create(path: &Path) -> std::io::Result<Self> {
        let mut file = File::create(path)?;
        file.write_all(&header(0))?;
        Ok(Self {
            file,
            frames: 0,
            clipped: 0,
        })
    }

    /// Append interleaved stereo frames (an even count).
    fn write_frames(&mut self, frames: &[f32]) -> std::io::Result<()> {
        debug_assert_eq!(frames.len() % 2, 0);
        let mut buf = [0u8; CHUNK_SAMPLES * 2];
        for chunk in frames.chunks(CHUNK_SAMPLES) {
            for (i, &v) in chunk.iter().enumerate() {
                if v > 1.0 || v < -1.0 {
                    self.clipped += 1;
                }
                let s = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
                buf[2 * i..2 * i + 2].copy_from_slice(&s.to_le_bytes());
            }
            self.file.write_all(&buf[..chunk.len() * 2])?;
        }
        self.frames += (frames.len() / 2) as u64;
        Ok(())
    }

    fn finish(mut self) -> std::io::Result<(u64, u64)> {
        let data_bytes = (self.frames * 4) as u32;
        self.file.seek(SeekFrom::Start(4))?;
        self.file.write_all(&(36u32 + data_bytes).to_le_bytes())?;
        self.file.seek(SeekFrom::Start(40))?;
        self.file.write_all(&data_bytes.to_le_bytes())?;
        self.file.flush()?;
        Ok((self.frames, self.clipped))
    }
}

/// The next free take number in `dir` (`live-pa-rec-NNN.wav`).
fn next_number(dir: &Path) -> u32 {
    let mut max = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if let Some(n) = name
                .strip_prefix("live-pa-rec-")
                .and_then(|s| s.strip_suffix(".wav"))
                .and_then(|s| s.parse::<u32>().ok())
            {
                max = max.max(n);
            }
        }
    }
    max + 1
}

/// The writer thread: drains the ring into the file until the stop flag
/// is set and the ring is empty, then patches the header. The frames
/// written land in `frames_written` as they land, so the app's markers
/// read the take's current position.
fn writer_main(
    mut consumer: rtrb::Consumer<f32>,
    wav: WavWriter,
    path: PathBuf,
    stop: Arc<AtomicBool>,
    dropped: Arc<AtomicU64>,
    frames_written: Arc<AtomicU64>,
) -> RecStats {
    let mut stats = RecStats {
        path: path.clone(),
        ..Default::default()
    };
    let mut wav = wav;
    let mut buf = [0f32; CHUNK_SAMPLES];
    // drain one pass: everything the ring holds now, in chunk writes.
    // Returns `false` on a write error (the stats carry it).
    fn drain(
        consumer: &mut rtrb::Consumer<f32>,
        wav: &mut WavWriter,
        buf: &mut [f32; CHUNK_SAMPLES],
    ) -> Result<bool, String> {
        let mut got = false;
        loop {
            let mut n = 0;
            while n < buf.len() {
                match consumer.pop() {
                    Ok(v) => {
                        buf[n] = v;
                        n += 1;
                    }
                    Err(_) => break,
                }
            }
            if n == 0 {
                break;
            }
            got = true;
            wav.write_frames(&buf[..n])
                .map_err(|e| format!("write: {e}"))?;
        }
        Ok(got)
    }
    loop {
        match drain(&mut consumer, &mut wav, &mut buf) {
            Ok(true) => {
                frames_written.store(wav.frames, Ordering::Relaxed);
            }
            Ok(false) => {
                if stop.load(Ordering::Acquire) {
                    // the callback reads the flag on its next block and
                    // drops the tap then; wait it out, drain once more so
                    // a push in flight is not lost, and finish.
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    if let Err(e) = drain(&mut consumer, &mut wav, &mut buf) {
                        stats.error = Some(e);
                    }
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(e) => {
                stats.error = Some(e);
                break;
            }
        }
    }
    match wav.finish() {
        Ok((frames, clipped)) => {
            stats.frames = frames;
            stats.clipped = clipped;
            stats.dropped = dropped.load(Ordering::Relaxed);
            frames_written.store(frames, Ordering::Relaxed);
        }
        Err(e) => stats.error = Some(format!("finish: {e}")),
    }
    stats
}

/// A running take: the writer thread, the stop flag and the file.
pub struct Recorder {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    started: web_time::Instant,
    handle: Option<JoinHandle<RecStats>>,
    /// The frames the writer has written (the markers read this).
    frames_written: Arc<AtomicU64>,
    /// The markers: (frame, title), in the order they were marked.
    marks: Arc<Mutex<Vec<Mark>>>,
}

impl Recorder {
    /// Start a take: the file is created now (a failure surfaces here),
    /// the writer thread starts, and the tap goes to the slot (the
    /// callback takes it on the next block). The caller stops any running
    /// take first — a take already on the slot refuses the start.
    pub fn start(dir: &Path, slot: &DjSlot) -> Result<Self, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = dir.join(format!("live-pa-rec-{:03}.wav", next_number(dir)));
        let wav = WavWriter::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (producer, consumer) = rtrb::RingBuffer::new(RING_SAMPLES);
        let stop = Arc::new(AtomicBool::new(false));
        let dropped = Arc::new(AtomicU64::new(0));
        let frames_written = Arc::new(AtomicU64::new(0));
        let tap = Box::new(RecordTap::new(producer, stop.clone(), dropped.clone()));
        if let Some(old) = slot.set_record_tap(tap) {
            // a take is already on the slot: hand its tap back and refuse
            // (the empty file goes away too — the take never started)
            let _ = slot.set_record_tap(old);
            let _ = std::fs::remove_file(&path);
            return Err("a take is already recording".into());
        }
        let path_for_thread = path.clone();
        let stop_for_thread = stop.clone();
        let dropped_for_thread = dropped.clone();
        let frames_for_thread = frames_written.clone();
        let handle = std::thread::spawn(move || {
            writer_main(
                consumer,
                wav,
                path_for_thread,
                stop_for_thread,
                dropped_for_thread,
                frames_for_thread,
            )
        });
        Ok(Self {
            path,
            stop,
            started: web_time::Instant::now(),
            handle: Some(handle),
            frames_written,
            marks: Arc::new(Mutex::new(Vec::new())),
        })
    }

    /// The take's file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// How long the take has run.
    pub fn elapsed(&self) -> std::time::Duration {
        self.started.elapsed()
    }

    /// Mark the take with the track playing now (Elton 10/12: Rec with
    /// markers per track): the marker lands at the frames written so
    /// far. A repeat of the last marker's title adds nothing — a
    /// pause/resume of the same track is one track, not two.
    pub fn mark(&self, title: &str) {
        let frames = self.frames_written.load(Ordering::Relaxed);
        if let Ok(mut marks) = self.marks.lock() {
            if marks.last().is_some_and(|(_, t)| t == title) {
                return;
            }
            marks.push((frames, title.to_string()));
        }
    }

    /// Stop the take: the flag ends it, the writer drains and finishes
    /// the file, the `.cue` sheet lands next to the WAV (one track per
    /// marker), and the stats come back.
    pub fn stop(mut self) -> RecStats {
        self.stop.store(true, Ordering::Release);
        let mut stats = match self.handle.take() {
            Some(h) => h.join().unwrap_or_else(|_| RecStats {
                path: self.path.clone(),
                error: Some("the writer thread died".into()),
                ..Default::default()
            }),
            None => RecStats {
                path: self.path.clone(),
                error: Some("the take never started".into()),
                ..Default::default()
            },
        };
        if let Ok(marks) = self.marks.lock() {
            stats.marks = marks.len();
            if !marks.is_empty() {
                let cue_path = self.path.with_extension("cue");
                let wav_name = self
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let sheet = cue_sheet(&wav_name, &marks);
                if let Err(e) = std::fs::write(&cue_path, sheet)
                    && stats.error.is_none()
                {
                    stats.error = Some(format!("cue: {e}"));
                }
            }
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "orb-live-pa-rec-test-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    #[test]
    fn wav_writer_round_trips_and_counts_clips() {
        let dir = test_dir("wav");
        let path = dir.join("take.wav");
        let mut w = WavWriter::create(&path).expect("create");
        // 0.5 -> 16384, -0.5 -> -16384, 1.5 and -2.0 clip to the rails
        w.write_frames(&[0.5, -0.5, 1.5, -2.0]).expect("write");
        let (frames, clipped) = w.finish().expect("finish");
        assert_eq!((frames, clipped), (2, 2));
        let bytes = std::fs::read(&path).expect("read");
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), RATE);
        assert_eq!(u16::from_le_bytes(bytes[22..24].try_into().unwrap()), 2);
        // 2 stereo frames are 8 bytes of PCM
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 8);
        let samples: Vec<i16> = bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| i16::from_le_bytes(*c))
            .collect();
        assert_eq!(samples, vec![16384, -16384, 32767, -32767]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn next_number_skips_taken_names() {
        let dir = test_dir("numbers");
        std::fs::write(dir.join("live-pa-rec-001.wav"), []).expect("write");
        std::fs::write(dir.join("live-pa-rec-003.wav"), []).expect("write");
        assert_eq!(next_number(&dir), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recorder_marks_land_in_a_cue_file() {
        let dir = test_dir("marks");
        let slot = DjSlot::new();
        let rec = Recorder::start(&dir, &slot).expect("start");
        // the callback's side, by hand: one second of frames, then a
        // mark — the writer drains every 5 ms, so 50 ms is plenty for
        // the frames counter to catch up
        let mut tap = slot.take_record_tap().expect("the tap");
        let frames: Vec<f32> = vec![0.0; RATE as usize * 2];
        assert!(tap.push(&frames));
        std::thread::sleep(std::time::Duration::from_millis(50));
        rec.mark("First track");
        assert!(tap.push(&frames));
        std::thread::sleep(std::time::Duration::from_millis(50));
        // the same title twice is one marker, not two
        rec.mark("Second track");
        rec.mark("Second track");
        drop(tap);
        let stats = rec.stop();
        assert_eq!(stats.error, None);
        assert_eq!(stats.marks, 2);
        assert_eq!(stats.frames, (RATE * 2) as u64);
        let cue = std::fs::read_to_string(stats.path.with_extension("cue")).expect("cue");
        assert!(cue.contains("FILE \"live-pa-rec-001.wav\" WAVE"), "{cue}");
        assert!(cue.contains("TRACK 1 AUDIO"), "{cue}");
        assert!(cue.contains("TITLE \"First track\""), "{cue}");
        assert!(cue.contains("INDEX 01 00:01:00"), "{cue}");
        assert!(cue.contains("TRACK 2 AUDIO"), "{cue}");
        assert!(cue.contains("TITLE \"Second track\""), "{cue}");
        assert!(cue.contains("INDEX 01 00:02:00"), "{cue}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recorder_writes_what_the_tap_pushed() {
        let dir = test_dir("recorder");
        let slot = DjSlot::new();
        let rec = Recorder::start(&dir, &slot).expect("start");
        // the callback's side, by hand: take the tap and push 100 frames
        let mut tap = slot.take_record_tap().expect("the tap");
        let frames: Vec<f32> = (0..200).map(|i| i as f32 / 200.0).collect();
        assert!(tap.push(&frames));
        drop(tap);
        let stats = rec.stop();
        assert_eq!(stats.error, None);
        assert_eq!(stats.frames, 100);
        assert_eq!(stats.dropped, 0);
        assert!(stats.path.exists());
        let bytes = std::fs::read(&stats.path).expect("read");
        assert_eq!(bytes.len() as u64, 44 + 100 * 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
