//! The output encoders: WAV (byte-identical to the engine export's file), WAV 24-bit
//! (Master Rack F38), FLAC and Ogg Vorbis.

use std::error::Error;
#[cfg(feature = "ogg")]
use std::num::{NonZeroU8, NonZeroU32};

use flacenc::component::BitRepr;
use flacenc::error::Verify;
#[cfg(feature = "ogg")]
use vorbis_rs::{VorbisBitrateManagementStrategy, VorbisEncoderBuilder};

pub const SAMPLE_RATE: u32 = 44100;

/// The Ogg stream serial of every .ogg file orb writes ("rb", the project's first name; kept so
/// the files stay the same).
#[cfg(feature = "ogg")]
const OGG_SERIAL: i32 = 0x7262;

/// The container chosen by the output file's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Wav,
    /// 24-bit WAV: the same `.wav` extension as [`Format::Wav`], so
    /// [`Format::from_extension`] never yields it; the caller chooses it (`orb render
    /// --wav24`, the Export browser's "wav 24-bit").
    Wav24,
    Flac,
    Ogg,
}

impl Format {
    pub fn from_extension(ext: Option<&str>) -> Option<Format> {
        match ext?.to_ascii_lowercase().as_str() {
            "wav" => Some(Format::Wav),
            "flac" => Some(Format::Flac),
            "ogg" => Some(Format::Ogg),
            _ => None,
        }
    }
}

/// Encodes interleaved 16-bit stereo samples. [`Format::Wav24`] is refused here: widening
/// int16 would leave every low byte zero, so the 24-bit file is [`encode24`] of the
/// render's `f32` samples (`Renderer::render_f32`), never of these.
pub fn encode(format: Format, samples: &[i16], quality: f32) -> Result<Vec<u8>, Box<dyn Error>> {
    match format {
        Format::Wav => Ok(orb_engine::frame::export::wav_bytes(samples)),
        Format::Wav24 => Err("24-bit WAV needs the f32 render (encode24)".into()),
        Format::Flac => flac(samples),
        Format::Ogg => ogg(samples, quality),
    }
}

/// The 24-bit WAV file of interleaved stereo `f32` samples in [-1, 1]: the Master Rack's
/// output path, keeping the resolution below 16 bits that [`encode`] cannot.
pub fn encode24(samples: &[f32]) -> Vec<u8> {
    orb_engine::frame::export::wav_bytes24(samples)
}

/// [`encode`] reporting `(done, total)` as it goes (the native export's status line,
/// Elton 19/12: the percentage in each step, as the web already showed): FLAC in steps
/// ([`FlacSteps`], the same file as [`encode`]'s — the test
/// `the_flac_in_steps_is_the_whole_flac`), Ogg chunk by chunk, WAV at once (0 then 1).
/// [`encode`] itself keeps flacenc's parallel encoder for the CLI.
pub fn encode_progress(
    format: Format,
    samples: &[i16],
    quality: f32,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<Vec<u8>, Box<dyn Error>> {
    match format {
        Format::Wav => {
            progress(0, 1);
            let bytes = orb_engine::frame::export::wav_bytes(samples);
            progress(1, 1);
            Ok(bytes)
        }
        Format::Wav24 => Err("24-bit WAV needs the f32 render (encode24)".into()),
        Format::Flac => {
            let mut steps = FlacSteps::new(samples)?;
            progress(0, steps.progress().1.max(1));
            while !steps.step(4)? {
                let (done, total) = steps.progress();
                progress(done, total.max(1));
            }
            let (done, total) = steps.progress();
            progress(done.max(total), total.max(1));
            steps.finish()
        }
        Format::Ogg => ogg_progress(samples, quality, progress),
    }
}

/// [`encode24`] reporting `(done, total)`: the bytes are made at once (0 then 1).
pub fn encode24_progress(samples: &[f32], progress: &mut dyn FnMut(usize, usize)) -> Vec<u8> {
    progress(0, 1);
    let bytes = encode24(samples);
    progress(1, 1);
    bytes
}

fn flac(samples: &[i16]) -> Result<Vec<u8>, Box<dyn Error>> {
    #[allow(unused_mut)]
    let mut config = flacenc::config::Encoder::default();
    // wasm32 has no threads: flacenc's parallel encoder (feature `par`) would spawn some; the
    // frames are the same either way
    #[cfg(target_arch = "wasm32")]
    {
        config.multithread = false;
    }
    let config = config
        .into_verified()
        .map_err(|e| format!("FLAC encoder configuration: {e:?}"))?;
    let pcm: Vec<i32> = samples.iter().map(|&s| s as i32).collect();
    let source = flacenc::source::MemSource::from_samples(&pcm, 2, 16, SAMPLE_RATE as usize);
    let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| format!("FLAC encoding failed: {e:?}"))?;
    let mut sink = flacenc::bitsink::ByteSink::new();
    stream
        .write(&mut sink)
        .map_err(|e| format!("FLAC output failed: {e:?}"))?;
    Ok(sink.as_slice().to_vec())
}

/// The FLAC file of [`encode`] made in steps, a few FLAC frames at a time (the web's export
/// encodes on the page's one thread, a slice per frame, task-172): flacenc's single-threaded
/// `encode_with_fixed_block_size`, step by step, with the configuration [`encode`] uses. The
/// file is the same as [`encode`]'s (flacenc's parallel encoder makes the same frames; the
/// test `the_flac_in_steps_is_the_whole_flac`).
pub struct FlacSteps {
    config: flacenc::error::Verified<flacenc::config::Encoder>,
    src: flacenc::source::MemSource,
    fill: (flacenc::source::FrameBuf, flacenc::source::Context),
    stream: flacenc::component::Stream,
    /// The FLAC frames encoded and in all.
    done: usize,
    total: usize,
    finished: bool,
}

impl FlacSteps {
    /// The encoder of `samples` (interleaved 16-bit stereo); nothing is encoded yet.
    pub fn new(samples: &[i16]) -> Result<Self, Box<dyn Error>> {
        let mut config = flacenc::config::Encoder::default();
        config.multithread = false;
        let config = config
            .into_verified()
            .map_err(|e| format!("FLAC encoder configuration: {e:?}"))?;
        let block = config.block_size;
        let pcm: Vec<i32> = samples.iter().map(|&s| s as i32).collect();
        let src = flacenc::source::MemSource::from_samples(&pcm, 2, 16, SAMPLE_RATE as usize);
        let fill = (
            flacenc::source::FrameBuf::with_size(2, block)
                .map_err(|e| format!("FLAC encoder: {e:?}"))?,
            flacenc::source::Context::new(16, 2),
        );
        let mut stream = flacenc::component::Stream::new(SAMPLE_RATE as usize, 2, 16)
            .map_err(|e| format!("FLAC encoder: {e:?}"))?;
        // as flacenc's encoder does (the reference encoder's rule for a single short frame)
        stream
            .stream_info_mut()
            .set_block_sizes(block, block)
            .map_err(|e| format!("FLAC encoder: {e:?}"))?;
        Ok(FlacSteps {
            total: (samples.len() / 2).div_ceil(block),
            config,
            src,
            fill,
            stream,
            done: 0,
            finished: false,
        })
    }

    /// The FLAC frames encoded so far and in all.
    pub fn progress(&self) -> (usize, usize) {
        (self.done, self.total)
    }

    /// Encodes up to `frames` FLAC frames; true once all are encoded.
    pub fn step(&mut self, frames: usize) -> Result<bool, Box<dyn Error>> {
        use flacenc::source::Source;
        for _ in 0..frames {
            if self.finished {
                break;
            }
            let read = self
                .src
                .read_samples(self.config.block_size, &mut self.fill)
                .map_err(|e| format!("FLAC encoding failed: {e:?}"))?;
            if read == 0 {
                self.finished = true;
                break;
            }
            let frame = flacenc::encode_fixed_size_frame(
                &self.config,
                &self.fill.0,
                self.fill.1.current_frame_number().unwrap_or(0),
                self.stream.stream_info(),
            )
            .map_err(|e| format!("FLAC encoding failed: {e:?}"))?;
            self.stream.add_frame(frame);
            self.done += 1;
        }
        Ok(self.finished)
    }

    /// The file, once [`FlacSteps::step`] has returned true.
    pub fn finish(mut self) -> Result<Vec<u8>, Box<dyn Error>> {
        use flacenc::source::Source;
        let ctx = &self.fill.1;
        let total = self.src.len_hint().unwrap_or_else(|| ctx.total_samples());
        let md5 = ctx.md5_digest();
        let info = self.stream.stream_info_mut();
        info.set_md5_digest(&md5);
        info.set_total_samples(total);
        let mut sink = flacenc::bitsink::ByteSink::new();
        self.stream
            .write(&mut sink)
            .map_err(|e| format!("FLAC output failed: {e:?}"))?;
        Ok(sink.as_slice().to_vec())
    }
}

/// Without the feature `ogg` (the web build) there is no Vorbis encoder.
#[cfg(not(feature = "ogg"))]
fn ogg(_samples: &[i16], _quality: f32) -> Result<Vec<u8>, Box<dyn Error>> {
    Err("Ogg Vorbis is not available in this build".into())
}

#[cfg(not(feature = "ogg"))]
fn ogg_progress(
    _samples: &[i16],
    _quality: f32,
    _progress: &mut dyn FnMut(usize, usize),
) -> Result<Vec<u8>, Box<dyn Error>> {
    Err("Ogg Vorbis is not available in this build".into())
}

#[cfg(feature = "ogg")]
fn ogg(samples: &[i16], quality: f32) -> Result<Vec<u8>, Box<dyn Error>> {
    ogg_progress(samples, quality, &mut |_, _| {})
}

#[cfg(feature = "ogg")]
fn ogg_progress(
    samples: &[i16],
    quality: f32,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut out = Vec::new();
    // A fixed stream serial, so that the same samples give the same file.
    let mut enc = VorbisEncoderBuilder::new_with_serial(
        NonZeroU32::new(SAMPLE_RATE).unwrap(),
        NonZeroU8::new(2).unwrap(),
        &mut out,
        OGG_SERIAL,
    )
    .bitrate_management_strategy(VorbisBitrateManagementStrategy::QualityVbr {
        target_quality: quality,
    })
    .build()?;
    let total = samples.len().div_ceil(2 * 4096).max(1);
    progress(0, total);
    for (i, chunk) in samples.chunks(2 * 4096).enumerate() {
        let l: Vec<f32> = chunk
            .iter()
            .step_by(2)
            .map(|&s| s as f32 / 32768.0)
            .collect();
        let r: Vec<f32> = chunk
            .iter()
            .skip(1)
            .step_by(2)
            .map(|&s| s as f32 / 32768.0)
            .collect();
        enc.encode_audio_block([&l[..], &r[..]])?;
        progress(i + 1, total);
    }
    enc.finish()?;
    progress(total, total);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stereo test audio: a sine on the left, a noise on the right, `frames` long.
    fn audio(frames: usize) -> Vec<i16> {
        let mut seed = 0x1234_5678u32;
        (0..frames)
            .flat_map(|i| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let l = ((i as f64 * 0.031).sin() * 20000.0) as i16;
                [l, (seed >> 16) as i16]
            })
            .collect()
    }

    /// The web's FLAC in steps (task-172) is the file of `encode`, whose frames flacenc's
    /// parallel encoder makes natively: for a long and a short input, one and three frames a
    /// step.
    #[test]
    fn wav24_header_and_bytes_and_wav16_unchanged() {
        let samples = [0i16, 16384, -32768, 32767];
        // 24-bit from int16 is refused, never widened with a zero low byte
        assert!(encode(Format::Wav24, &samples, 0.5).is_err());
        let b = encode24(&[0.0, 0.5, -1.0, 32767.0 / 32768.0]);
        assert_eq!(b.len(), 44 + 2 * 6);
        assert_eq!(u16::from_le_bytes(b[34..36].try_into().unwrap()), 24);
        assert_eq!(u16::from_le_bytes(b[32..34].try_into().unwrap()), 6);
        assert_eq!(u32::from_le_bytes(b[28..32].try_into().unwrap()), 44100 * 6);
        assert_eq!(&b[44..], [0, 0, 0, 0, 0, 0x40, 0, 0, 0x80, 0, 0xff, 0x7f]);
        // sub-16-bit detail survives: one 24-bit step is a nonzero low byte
        assert_eq!(
            &encode24(&[1.0 / 8_388_608.0, 0.0])[44..],
            [1, 0, 0, 0, 0, 0]
        );
        // 16-bit is byte-identical to the engine export, as before
        let b16 = encode(Format::Wav, &samples, 0.5).unwrap();
        assert_eq!(b16, orb_engine::frame::export::wav_bytes(&samples));
        assert_eq!(u16::from_le_bytes(b16[34..36].try_into().unwrap()), 16);
        // the extension alone still means 16-bit
        assert_eq!(Format::from_extension(Some("wav")), Some(Format::Wav));
    }

    /// The native export's encode (Elton 19/12): the progress advances in steps to the
    /// total, and the file is `encode`'s, byte for byte, in every format.
    #[test]
    fn encode_progress_advances_and_writes_the_same_file() {
        let samples = audio(4096 * 9 + 123);
        #[cfg(feature = "ogg")]
        let formats = [Format::Wav, Format::Flac, Format::Ogg];
        #[cfg(not(feature = "ogg"))]
        let formats = [Format::Wav, Format::Flac];
        for format in formats {
            let whole = encode(format, &samples, 0.5).unwrap();
            let mut seen: Vec<(usize, usize)> = Vec::new();
            let stepped =
                encode_progress(format, &samples, 0.5, &mut |d, t| seen.push((d, t))).unwrap();
            assert_eq!(stepped, whole, "{format:?} bytes differ");
            assert!(seen.len() > 1, "{format:?} reported once: {seen:?}");
            assert_eq!(seen.first().unwrap().0, 0, "{format:?} starts at 0");
            let (done, total) = *seen.last().unwrap();
            assert_eq!(done, total, "{format:?} ends at the total: {seen:?}");
            assert!(
                seen.windows(2)
                    .all(|w| w[1].0 >= w[0].0 && w[1].1 == w[0].1),
                "{format:?} progress goes backwards: {seen:?}"
            );
            if format != Format::Wav {
                assert!(
                    seen.iter().any(|&(d, t)| d > 0 && d < t),
                    "{format:?} has no intermediate step: {seen:?}"
                );
            }
        }
        // 24-bit WAV: refused as int16, and its own path reports 0 then 1
        assert!(encode_progress(Format::Wav24, &samples, 0.5, &mut |_, _| {}).is_err());
        let mut seen = Vec::new();
        let b = encode24_progress(&[0.0, 0.5], &mut |d, t| seen.push((d, t)));
        assert_eq!(b, encode24(&[0.0, 0.5]));
        assert_eq!(seen, [(0, 1), (1, 1)]);
    }

    #[test]
    fn the_flac_in_steps_is_the_whole_flac() {
        for frames in [4096 * 5 + 123, 100, 0] {
            let samples = audio(frames);
            let whole = encode(Format::Flac, &samples, 0.5).unwrap();
            for per in [1, 3] {
                let mut s = FlacSteps::new(&samples).unwrap();
                let mut steps = 0;
                while !s.step(per).unwrap() {
                    steps += 1;
                }
                assert_eq!(s.progress().0, s.progress().1, "{frames} {per}");
                assert!(steps <= s.progress().1.div_ceil(per), "{frames} {per}");
                assert!(
                    s.finish().unwrap() == whole,
                    "{frames} frames, {per} a step"
                );
            }
        }
    }
}
