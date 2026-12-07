//! The 707's default kit: the hard-techno one-shots a new song opens with,
//! so the 707 is never silent on a fresh song (Elton's order, 2026-12-05:
//! "música nova abre com o kit já carregado, sem LOAD").
//!
//! The eleven WAVs are the starter kit the kit front delivered
//! (`~/workspace/samples/kit-inicial-hard-techno/`, KIT.md), except BD: the
//! 707's own kick from the 707 pack (`reborn-338-samples`, samples/707) —
//! 0.23 s, RMS 0.35, crest 2.6, almost no sub tail — lighter than the old
//! Riemann Hard Techno kick (0.41 s, RMS 0.51, crest 1.9), by Elton's order
//! (2026-12-07: kicks not so heavy for the default bank). SD/CP/CH/OH/CC/RC
//! are Black Octopus Hard Groove (snare Vresh, clap Formed, closed hat
//! Faktum, open hat Lampah, crash Pret, ride Lettuce); LT/MT/HT are
//! kortex-tom-004/008/001 and RS is rimshot-004, all from the
//! reborn-338-samples repo — the toms were chosen by duration (longest =
//! lowest), not by listening, as recorded in KIT.md. All stereo 24-bit
//! 44.1 kHz, ~4.3 MB in total — well under the 16 MiB SMPL cap, so a new song
//! saves byte-identically to a song whose samples were LOADed by hand.
//!
//! The kit is embedded like the standard mod (`assets/Standard.rbm` via
//! `include_bytes!` in `crates/rbm/src/standard.rs`) and loaded in
//! [`App::fresh`](crate::app::App::fresh) only: a new song's panel gets the
//! kit, a song opened afterwards replaces the panel through its own SMPL chunk
//! or `clear_sampler`, so old songs stay byte-identical.

use std::sync::Arc;

use orb_engine::tr909::{BD, CC, CH, CP, HT, LT, MT, OH, RC, RS, SD};

use crate::model::SampleRef;

/// The kit's lanes, in lane order: (lane 0..=10, file name, WAV bytes).
/// Lane is the 909 column minus one (`sampler_samples` is indexed 0..=10).
pub const KIT: [(usize, &str, &[u8]); 11] = [
    (
        BD - 1,
        "BD.wav",
        include_bytes!("../../../assets/samples/default-kit/BD.wav"),
    ),
    (
        SD - 1,
        "SD.wav",
        include_bytes!("../../../assets/samples/default-kit/SD.wav"),
    ),
    (
        LT - 1,
        "LT.wav",
        include_bytes!("../../../assets/samples/default-kit/LT.wav"),
    ),
    (
        MT - 1,
        "MT.wav",
        include_bytes!("../../../assets/samples/default-kit/MT.wav"),
    ),
    (
        HT - 1,
        "HT.wav",
        include_bytes!("../../../assets/samples/default-kit/HT.wav"),
    ),
    (
        RS - 1,
        "RS.wav",
        include_bytes!("../../../assets/samples/default-kit/RS.wav"),
    ),
    (
        CP - 1,
        "CP.wav",
        include_bytes!("../../../assets/samples/default-kit/CP.wav"),
    ),
    (
        CH - 1,
        "CH.wav",
        include_bytes!("../../../assets/samples/default-kit/CH.wav"),
    ),
    (
        OH - 1,
        "OH.wav",
        include_bytes!("../../../assets/samples/default-kit/OH.wav"),
    ),
    (
        CC - 1,
        "CC.wav",
        include_bytes!("../../../assets/samples/default-kit/CC.wav"),
    ),
    (
        RC - 1,
        "RC.wav",
        include_bytes!("../../../assets/samples/default-kit/RC.wav"),
    ),
];

/// The kit as the panel's lane map: (lane, [`SampleRef`]).
pub fn samples() -> [(usize, SampleRef); 11] {
    KIT.map(|(lane, name, bytes)| {
        (
            lane,
            SampleRef {
                name: name.into(),
                format: "wav".into(),
                bytes: Arc::new(bytes.to_vec()),
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use orb_engine::studio::audio_file::Wave;

    use super::*;

    #[test]
    fn kit_has_eleven_lanes_on_the_right_columns() {
        let lanes: Vec<usize> = KIT.iter().map(|(lane, _, _)| *lane).collect();
        assert_eq!(
            lanes,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            "BD SD LT MT HT RS CP CH OH CC RC"
        );
        let names: Vec<&str> = KIT.iter().map(|(_, name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "BD.wav", "SD.wav", "LT.wav", "MT.wav", "HT.wav", "RS.wav", "CP.wav", "CH.wav",
                "OH.wav", "CC.wav", "RC.wav"
            ]
        );
    }

    #[test]
    fn kit_samples_decode_and_fit_the_smpl_cap() {
        let mut total = 0usize;
        for (lane, name, bytes) in KIT {
            assert!(!bytes.is_empty(), "{name} is empty");
            let wave = Wave::decode(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            // decode resamples to stereo f32 frames at 44.1 kHz; the source
            // format (stereo 24-bit 44.1 kHz) was verified with python `wave`
            assert!(!wave.frames.is_empty(), "{name}: no frames");
            assert!(lane < 11, "{name}: lane {lane} out of range");
            total += bytes.len();
        }
        assert!(
            total <= crate::model::SAMPLE_TOTAL_CAP,
            "kit {total} bytes over the {} byte SMPL cap",
            crate::model::SAMPLE_TOTAL_CAP
        );
    }
}
