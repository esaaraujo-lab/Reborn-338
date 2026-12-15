//! What the window needs to open: a song file and the built-in drum samples.
//!
//! The song loader is that of `orb-play` (`crates/orb-play/src/main.rs`): an RBS 4.x file or a
//! ReBirth 1.x MIDI-file song. The samples are the built-in kit orb embeds (the standard mod
//! `assets/Standard.rbm`, `rbm::standard::builtin_samples`; docs/rbm.md section 13). The
//! song's own mod is applied by the window (`App::open_song`, the Mods menu).

use std::path::{Path, PathBuf};

use orb_cli::info::SongFacts;
use orb_engine::song::Song;

/// A song file read: the engine's song and the `rbs` song it came from (the document's source).
pub struct Opened {
    pub engine: Song,
    pub source: rbs::Song,
    /// The facts of a ReBirth 1.x song, which has no `rbs` song of its own (`source` is a
    /// stand-in): File > Info shows them (task-123).
    pub facts_1x: Option<SongFacts>,
    /// The file's bytes (the plugin keeps them in its state, task-201).
    pub file: Vec<u8>,
}

/// Reads and converts an `.rbs` song, keeping the file's `rbs` song.
pub fn open_song(path: &Path) -> Result<Opened, String> {
    let data = orb_cli::fs::read(path)
        .map_err(|e| format!("{}: não consegui ler: {e}", path.display()))?;
    open_bytes(&data, &path.display().to_string())
}

/// What the loader actually received, for the error message: a valid song
/// refused as "not RB40/RBSE at offset 0" (Elton, 14/12: Terracotta.rbs in
/// the web radio) means the bytes were not the file's — empty, an HTML error
/// page, a truncated read — and the message must say which, with the size
/// and the first bytes, instead of blaming the song.
pub fn describe_received(data: &[u8]) -> String {
    if data.is_empty() {
        return "recebi 0 bytes (arquivo vazio ou a leitura do navegador \
                falhou; tente abrir de novo)"
            .into();
    }
    let head: String = data
        .iter()
        .take(12)
        .map(|b| {
            if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '.'
            }
        })
        .collect();
    let lower = head.to_ascii_lowercase();
    if lower.starts_with("<!doctype") || lower.starts_with("<html") {
        return format!(
            "recebi {} bytes começando com {head:?}: parece uma página HTML \
             (erro de download), não a música; tente de novo",
            data.len()
        );
    }
    format!("recebi {} bytes começando com {head:?}", data.len())
}

/// Reads and converts the bytes of a song; `label` names the file in the errors.
pub fn open_bytes(data: &[u8], label: &str) -> Result<Opened, String> {
    if rbs::rb1x::is_1x(data) {
        let parsed = rbs::rb1x::Song1x::parse(data)
            .map_err(|e| format!("{label}: não é uma música ReBirth 1.x válida: {e}"))?;
        let engine = orb_engine::load::convert_1x(&parsed)
            .map_err(|e| format!("{label}: não consegui carregar a música: {e}"))?;
        let source = crate::document::source_of_1x(&engine, &parsed);
        let facts_1x = Some(SongFacts::of_1x(&parsed, &engine));
        return Ok(Opened {
            engine,
            source,
            facts_1x,
            file: data.to_vec(),
        });
    }
    let source = rbs::Song::parse(data).map_err(|e| {
        format!(
            "{label}: não é uma música .rbs válida ({}): {e}",
            describe_received(data)
        )
    })?;
    let engine = orb_engine::load::convert(&source)
        .map_err(|e| format!("{label}: não consegui carregar a música: {e:?}"))?;
    Ok(Opened {
        engine,
        source,
        facts_1x: None,
        file: data.to_vec(),
    })
}

/// The name of the demo song a mod carries (docs/rbm.md 13.1; `sub_417000` looks it up).
pub const DEMO: &str = "Demo.rbs";

/// Whether the mod file has an embedded `Demo.rbs`; false for a file that is no mod.
pub fn mod_has_demo(path: &Path) -> bool {
    orb_cli::fs::read(path)
        .ok()
        .and_then(|b| rbm::Rbm::parse(b).ok())
        .is_some_and(|r| r.find(DEMO).is_some())
}

/// The bytes of the `Demo.rbs` of a recrypted mod. An error says why there are none (no demo,
/// not a mod, not recrypted).
pub fn mod_demo(path: &Path) -> Result<Vec<u8>, String> {
    mod_file(path, DEMO)
}

/// The name of the mod's splash picture (`Splash.jpg`, id 12999; docs/rbm.md 12.1).
pub const SPLASH: &str = "splash.jpg";

/// The bytes of the embedded file `name` (case-insensitive, the first) of a recrypted mod. An
/// error says why there are none (no such file, not a mod, not recrypted).
pub fn mod_file(path: &Path, name: &str) -> Result<Vec<u8>, String> {
    let bytes = orb_cli::fs::read(path)
        .map_err(|e| format!("{}: não consegui ler: {e}", path.display()))?;
    let rbm =
        rbm::Rbm::parse(bytes).map_err(|e| format!("{}: não é um mod: {e}", path.display()))?;
    if rbm.find(name).is_none() {
        return Err(format!("{}: o mod não tem {name}", path.display()));
    }
    let table = rbm::KeyTable::embedded(&rbm)
        .filter(|t| rbm.slots_covered(t))
        .ok_or_else(|| {
            format!(
                "{}: o mod não está recifrado para o orb (`orb mod recrypt`); o {name} dele não pode ser lido",
                path.display()
            )
        })?;
    rbm.file_by_name(name, &table)
        .map_err(|e| format!("{}: {name}: {e}", path.display()))
}

/// Reads and converts an `.rbs` song.
pub fn load_song(path: &Path) -> Result<Song, String> {
    open_song(path).map(|o| o.engine)
}

/// The INFO chunk of a mod file (its menu name and URLs).
pub fn mod_info(path: &Path) -> Result<rbm::Info, String> {
    // a mod of the web's picked folder not read yet: its INFO was read alone
    if let Some(info) = orb_cli::fs::lazy_info(path) {
        return info.ok_or_else(|| format!("{}: não é um mod com chunk INFO", path.display()));
    }
    let bytes = orb_cli::fs::read(path)
        .map_err(|e| format!("{}: não consegui ler: {e}", path.display()))?;
    let rbm =
        rbm::Rbm::parse(bytes).map_err(|e| format!("{}: não é um mod: {e}", path.display()))?;
    rbm.info()
        .cloned()
        .ok_or_else(|| format!("{}: não é um mod: não tem chunk INFO", path.display()))
}

/// The splash picture of the kit that plays, decoded (`App::mod_view`, Mods > Info); None when
/// the kit has none or it does not decode.
pub fn splash_image(kit: &orb_cli::mods::Kit) -> Option<egui::ColorImage> {
    let bytes = match kit {
        orb_cli::mods::Kit::Mod(p) => mod_file(p, SPLASH).ok()?,
        orb_cli::mods::Kit::Standard => rbm::standard::builtin_file(SPLASH)?,
    };
    let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
        .ok()?
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

/// What Mods > Info shows of a mod file besides its splash (task-106).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModDetails {
    pub name: String,
    /// `(major, minor, revision)`; None when the mod says "the app's version".
    pub version: Option<(u8, u8, u8)>,
    /// The description, with `\r` and `\r\n` turned into `\n`.
    pub text: String,
    pub web: String,
    pub ftp: String,
    pub file_name: String,
    pub folder: Option<String>,
    pub size: u64,
    /// The number of embedded files (EMBF chunks).
    pub files: usize,
}

impl ModDetails {
    /// The details of the file of a kit: the mod file, or the embedded standard mod.
    pub fn of(kit: &orb_cli::mods::Kit) -> Result<Self, String> {
        match kit {
            orb_cli::mods::Kit::Standard => Self::from_bytes(
                rbm::standard::EMBEDDED.to_vec(),
                "Standard.rbm (built in)".into(),
                None,
            ),
            orb_cli::mods::Kit::Mod(p) => {
                let bytes = orb_cli::fs::read(p)
                    .map_err(|e| format!("{}: não consegui ler: {e}", p.display()))?;
                let name = p.file_name().map_or_else(
                    || p.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                let folder = p.parent().map(|d| d.display().to_string());
                Self::from_bytes(bytes, name, folder)
            }
        }
    }

    /// The details of the bytes of a mod file; `file_name` names the file in the errors.
    pub fn from_bytes(
        bytes: Vec<u8>,
        file_name: String,
        folder: Option<String>,
    ) -> Result<Self, String> {
        let size = bytes.len() as u64;
        let rbm = rbm::Rbm::parse(bytes).map_err(|e| format!("{file_name}: não é um mod: {e}"))?;
        let info = rbm
            .info()
            .cloned()
            .ok_or_else(|| format!("{file_name}: não é um mod: não tem chunk INFO"))?;
        Ok(Self {
            name: info.name,
            version: info.version,
            text: info.text.replace("\r\n", "\n").replace('\r', "\n"),
            web: info.web,
            ftp: info.ftp,
            file_name,
            folder,
            size,
            files: rbm.embedded().count(),
        })
    }
}

/// Writes `bytes` to `path` through a temporary file next to it, renamed over it, so a failed
/// write leaves the old file.
pub fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    orb_cli::fs::write(&tmp, bytes)
        .and_then(|()| orb_cli::fs::rename(&tmp, path))
        .map_err(|e| {
            let _ = orb_cli::fs::remove_file(&tmp);
            format!("{}: não consegui escrever: {e}", path.display())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_song_says_what_was_received() {
        // the Terracotta case (14/12): a valid file refused at offset 0 in
        // the web — the bytes were not the file's, and the message says so
        let e = open_bytes(&[], "/Songs/Terracotta.rbs").err().unwrap();
        assert!(e.contains("recebi 0 bytes"), "{e}");
        let e = open_bytes(b"<!DOCTYPE html><html>404", "x.rbs")
            .err()
            .unwrap();
        assert!(e.contains("página HTML"), "{e}");
        let e = open_bytes(b"junkjunkjunk", "x.rbs").err().unwrap();
        assert!(e.contains("recebi 12 bytes"), "{e}");
        assert!(e.contains("não é uma música .rbs válida"), "{e}");
    }
}
