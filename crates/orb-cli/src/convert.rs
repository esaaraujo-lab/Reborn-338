//! `orb convert --to-rbse`: an RB40 song into the Reborn-only RBSE container (`docs/rbse.md`).
//!
//! Through the model, not a byte patch: the input parses, the song is written with the RBSE
//! catalog, and what was written re-parses to the same song. The chunks are byte-identical
//! apart from the catalog's four bytes, so the music is unchanged — only another OpenRB can
//! no longer open the file.

use std::path::Path;

use orb_cli::{Fail, fail};

/// `orb convert --to-rbse IN.rbs -o OUT.rbse`: the song of `input` in the RBSE container,
/// written to `output` and validated by a parse round trip.
pub fn to_rbse(input: &Path, output: &Path) -> Result<(), Fail> {
    if !rbs::Container::is_rbse_path(output) {
        return Err(fail(
            2,
            format!(
                "{}: the output of --to-rbse must end in .rbse",
                output.display()
            ),
        ));
    }
    if input == output {
        return Err(fail(2, "refusing to overwrite the input file"));
    }
    let data = orb_cli::fs::read(input)
        .map_err(|e| fail(1, format!("{}: cannot read: {e}", input.display())))?;
    let mut song =
        rbs::Song::parse(&data).map_err(|e| fail(1, format!("{}: {e}", input.display())))?;
    let from = song.container;
    song.container = rbs::Container::Rbse;
    let bytes = song
        .write()
        .map_err(|e| fail(1, format!("{}: cannot write: {e}", output.display())))?;
    orb_cli::fs::write(output, &bytes)
        .map_err(|e| fail(1, format!("{}: cannot write: {e}", output.display())))?;
    // the round trip: what was written parses, in the RBSE container, as the same song
    let back = rbs::Song::parse(&bytes)
        .map_err(|e| fail(1, format!("{}: re-read failed: {e}", output.display())))?;
    if back != song {
        return Err(fail(
            1,
            format!(
                "{}: re-read is not the song that was written",
                output.display()
            ),
        ));
    }
    let from = match from {
        rbs::Container::Rb40 => "RB40",
        rbs::Container::Rbse => "RBSE",
    };
    println!(
        "{}: {from} -> {} (RBSE, \"{}\", {:.3} BPM)",
        input.display(),
        output.display(),
        song.usri.window_title,
        song.glob.tempo as f64 / 1000.0,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent() -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/songs/shipped/Silent Default Song.rbs");
        std::fs::read(p).unwrap()
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("orb-convert-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn converts_and_validates_the_round_trip() {
        let dir = tmp("round-trip");
        let input = dir.join("song.rbs");
        let output = dir.join("song.rbse");
        std::fs::write(&input, silent()).unwrap();
        to_rbse(&input, &output).unwrap();
        let out = std::fs::read(&output).unwrap();
        assert_eq!(&out[8..12], b"RBSE");
        let back = rbs::Song::parse(&out).unwrap();
        assert_eq!(back.container, rbs::Container::Rbse);
        assert_eq!(&out[12..], &silent()[12..], "the chunks are unchanged");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refuses_a_non_rbse_output() {
        let dir = tmp("non-rbse");
        let input = dir.join("song.rbs");
        std::fs::write(&input, silent()).unwrap();
        assert!(to_rbse(&input, &dir.join("song.rbs")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
