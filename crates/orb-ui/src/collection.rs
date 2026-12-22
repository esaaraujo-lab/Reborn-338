//! The rb-songs and rb-mods collections of the web page (task-174, `docs/web.md` section 9):
//! the index `orb web-index` writes (`docs/web.md` section 8, format 1), read into the files the
//! page lists, and the check of a downloaded file against it.
//!
//! The page enters every file of the index into its memory file system as a lazy file
//! (`orb_cli::fs::insert_lazy`, [`File::mem_path`]: `/rb-songs/songs/...` and
//! `/rb-mods/mods/...`), so the in-app browser lists the songs' folders and the Mods menu, the
//! mod lookup by INFO name and the remembered variant preference work on the collection as on a
//! mods folder. A file's bytes are downloaded from its commit-pinned raw URL ([`File::url`])
//! when it is used, and kept only if their SHA-256 is the index's ([`File::check`]). The module
//! builds on every target (its tests run natively); only the web page uses it.

use std::collections::{HashMap, HashSet};

use serde_json::Value;
use sha2::{Digest, Sha256};

/// The memory folder of the song collection's root (the repository `rb-songs`).
pub const SONGS_ROOT: &str = "/rb-songs";
/// The memory folder of the mod collection's root (the repository `rb-mods`).
pub const MODS_ROOT: &str = "/rb-mods";
/// The memory folder of the mod collection's mods: the Mods folder of a web page load
/// (`docs/web.md` section 9).
pub const MODS_FOLDER: &str = "/rb-mods/mods";
/// The memory folder of the song collection's songs: where File > Open from Collection... starts.
pub const SONGS_FOLDER: &str = "/rb-songs/songs";

/// Whether the Mods folder `dir` is the mod collection (Mods > Use Collection is checked).
pub fn is_mods_folder(dir: Option<&std::path::Path>) -> bool {
    dir == Some(std::path::Path::new(MODS_FOLDER))
}

/// A file of the index: where it is, how large, its SHA-256 and where to download it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The repository's name (`rb-songs`, `rb-mods`).
    pub repo: String,
    /// The path in the repository (`songs/Folder/Song.rbs`, `mods/Mod.rbm`).
    pub path: String,
    /// The size in bytes; none for a file the index could not read.
    pub size: Option<u64>,
    /// The SHA-256; none for a file the index could not read.
    pub sha256: Option<[u8; 32]>,
    /// The raw URL base of the repository at the index's commit; none without a commit.
    pub raw_base: Option<String>,
}

impl File {
    /// The file's path in the page's memory file system: `/<repo>/<path>`.
    pub fn mem_path(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(format!("/{}/{}", self.repo, self.path))
    }

    /// The file's name (the last part of its path).
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// The URL of the file's bytes: the commit-pinned raw base and the path, percent-encoded
    /// (`docs/web.md` section 8); none when the index has no commit for the repository.
    pub fn url(&self) -> Option<String> {
        Some(format!(
            "{}{}",
            self.raw_base.as_ref()?,
            encode_path(&self.path)
        ))
    }

    /// Whether `bytes` are this file: its size and its SHA-256 as the index has them.
    pub fn check(&self, bytes: &[u8]) -> Result<(), String> {
        let want = self
            .sha256
            .ok_or_else(|| format!("{}: o índice da coleção não tem o hash dele", self.name()))?;
        if self.size.is_some_and(|n| n != bytes.len() as u64) {
            return Err(format!(
                "{}: o download tem {} bytes, o índice da coleção diz {}; ele não foi usado. \
                 A coleção pode ter mudado desde que esta página foi gerada: recarregue a página.",
                self.name(),
                bytes.len(),
                self.size.unwrap_or(0)
            ));
        }
        if Sha256::digest(bytes).as_slice() != want {
            return Err(format!(
                "{}: o download não é o arquivo do índice da coleção (o SHA-256 difere); \
                 ele não foi usado. Recarregue a página.",
                self.name()
            ));
        }
        Ok(())
    }

    /// The SHA-256 as the index writes it (base64url without padding): the key of the page's
    /// download cache.
    pub fn key(&self) -> Option<String> {
        self.sha256.map(|h| base64url(&h))
    }
}

/// A song of the index.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub file: File,
    /// Why orb cannot read it (then the facts are none).
    pub error: Option<String>,
    /// Its title (the index's, from the song itself; none when untitled).
    pub title: Option<String>,
    /// The INFO name of its mod.
    pub mod_name: Option<String>,
    /// The indexes in [`Index::mods`] of the mods of that name, in orb's lookup order.
    pub mod_variants: Vec<usize>,
    /// Its style in the catalog (`assets/rbs-styles.json`); none for a song the catalog does
    /// not list.
    pub style: Option<String>,
    /// The facts the random choice needs (task-338), none for a song orb cannot read.
    pub play: Option<PlayFacts>,
}

/// What the random choice reads of a song ([`PlayFacts::is_radio_ok`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayFacts {
    /// Song mode, not pattern mode.
    pub song_mode: bool,
    pub loop_on: bool,
    /// The loop's length in bars.
    pub loop_bars: u32,
    pub tempo_bpm: f64,
}

/// The shortest and the longest loop the random choice picks, in seconds (task-338).
pub const RANDOM_MIN_SECS: f64 = 60.0;
pub const RANDOM_MAX_SECS: f64 = 960.0;

impl PlayFacts {
    /// The time the loop takes at the tempo: a bar is 4 beats.
    pub fn loop_secs(&self) -> f64 {
        f64::from(self.loop_bars) * 240.0 / self.tempo_bpm
    }

    /// Whether the random choice may pick the song: song mode, the loop on, and a loop of 1 to
    /// 16 minutes (both ends included).
    pub fn is_radio_ok(&self) -> bool {
        let t = self.loop_secs();
        self.song_mode && self.loop_on && (RANDOM_MIN_SECS..=RANDOM_MAX_SECS).contains(&t)
    }
}

/// A mod of the index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mod {
    pub file: File,
    /// Its INFO menu name; none for a file that is no mod with an INFO.
    pub name: Option<String>,
    /// Whether its embedded key covers every sample slot (`docs/rbm.md` 12.4).
    pub recrypted: bool,
    pub error: Option<String>,
    /// Its style in the catalog (`--mod-styles`); none when the catalog does not list it,
    /// or the index has no style column (an index from before the style column).
    pub style: Option<String>,
}

/// The index of the two collections (`index.json`, format 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    pub songs: Vec<Song>,
    pub mods: Vec<Mod>,
    /// The mods' folder in `rb-mods` (`mods`).
    pub mods_dir: String,
    /// The songs' top folder in `rb-songs` (`songs`): the shortest of `song_dirs`.
    pub songs_dir: String,
}

impl Index {
    /// Reads the text of `index.json`. A format or version it does not know is an error.
    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("não é JSON: {e}"))?;
        if v["format"] != "orb-web-index" {
            return Err("não é um índice web do orb".into());
        }
        if v["version"] != 2 {
            return Err(format!("a versão do índice {} não é 2", v["version"]));
        }
        let repo = |k: &str| -> Result<(String, Option<String>), String> {
            let r = &v[k];
            let name = r["name"]
                .as_str()
                .ok_or_else(|| format!("{k}: no name"))?
                .to_string();
            if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
                return Err(format!("{k}: a bad name {name:?}"));
            }
            Ok((name, r["raw_base"].as_str().map(str::to_string)))
        };
        let (songs_repo, songs_raw) = repo("songs_repo")?;
        let (mods_repo, mods_raw) = repo("mods_repo")?;
        let mods_dir = v["mods_dir"].as_str().ok_or("no mods_dir")?.to_string();
        let song_dirs: Vec<String> = strings(&v["song_dirs"]).ok_or("no song_dirs")?;
        let songs_dir = song_dirs
            .iter()
            .min_by_key(|d| d.len())
            .cloned()
            .unwrap_or_default();

        let mods_table = Table::new(&v, "mod_columns", "mods")?;
        let mut mods = Vec::new();
        for row in mods_table.rows {
            let get = |c: &str| mods_table.cell(row, c);
            let file = file_of(
                &mods_repo,
                &mods_raw,
                format!(
                    "{mods_dir}/{}",
                    text_of(get("file")).ok_or("a mod with no file")?
                ),
                get,
            )?;
            mods.push(Mod {
                file,
                name: text_of(get("name")),
                recrypted: get("recrypted").as_u64() == Some(1),
                error: text_of(get("error")),
                style: text_of(get("style")),
            });
        }

        let songs_table = Table::new(&v, "song_columns", "songs")?;
        let mut songs = Vec::new();
        for row in songs_table.rows {
            let get = |c: &str| songs_table.cell(row, c);
            let dir = get("dir")
                .as_u64()
                .and_then(|d| song_dirs.get(d as usize))
                .ok_or("a song with no folder")?;
            let file = file_of(
                &songs_repo,
                &songs_raw,
                format!(
                    "{dir}/{}",
                    text_of(get("file")).ok_or("a song with no file")?
                ),
                get,
            )?;
            let mod_variants = get("mod_variants")
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|i| i.as_u64().map(|i| i as usize))
                        .filter(|&i| i < mods.len())
                        .collect()
                })
                .unwrap_or_default();
            let play = (|| {
                Some(PlayFacts {
                    song_mode: match get("mode").as_str()? {
                        "song" => true,
                        "pattern" => false,
                        _ => return None,
                    },
                    loop_on: get("loop_on").as_u64()? == 1,
                    loop_bars: u32::try_from(get("loop_bars").as_u64()?).ok()?,
                    tempo_bpm: get("tempo_bpm").as_f64().filter(|t| *t > 0.0)?,
                })
            })();
            songs.push(Song {
                file,
                error: text_of(get("error")),
                title: text_of(get("title")),
                mod_name: text_of(get("mod_name")),
                mod_variants,
                style: text_of(get("style")),
                play,
            });
        }
        Ok(Index {
            songs,
            mods,
            mods_dir,
            songs_dir,
        })
    }

    /// The memory folder of the song collection (`/rb-songs/songs`).
    pub fn songs_folder(&self) -> std::path::PathBuf {
        let repo = self
            .songs
            .first()
            .map_or("rb-songs", |s| s.file.repo.as_str());
        std::path::PathBuf::from(format!("/{repo}/{}", self.songs_dir))
    }

    /// The memory folder of the mod collection (`/rb-mods/mods`).
    pub fn mods_folder(&self) -> std::path::PathBuf {
        let repo = self
            .mods
            .first()
            .map_or("rb-mods", |m| m.file.repo.as_str());
        std::path::PathBuf::from(format!("/{repo}/{}", self.mods_dir))
    }
}

/// A table of the index: its columns and its rows.
struct Table<'a> {
    columns: Vec<String>,
    rows: &'a [Value],
}

impl<'a> Table<'a> {
    fn new(v: &'a Value, columns: &str, rows: &str) -> Result<Self, String> {
        Ok(Table {
            columns: strings(&v[columns]).ok_or_else(|| format!("no {columns}"))?,
            rows: v[rows]
                .as_array()
                .map(Vec::as_slice)
                .ok_or_else(|| format!("no {rows}"))?,
        })
    }

    /// The cell of column `c` in `row` (null when the column or the cell is missing).
    fn cell(&self, row: &'a Value, c: &str) -> &'a Value {
        static NULL: Value = Value::Null;
        self.columns
            .iter()
            .position(|x| x == c)
            .and_then(|i| row.get(i))
            .unwrap_or(&NULL)
    }
}

fn strings(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|s| s.as_str().map(str::to_string))
        .collect()
}

fn text_of(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn file_of<'a>(
    repo: &str,
    raw_base: &Option<String>,
    path: String,
    get: impl Fn(&str) -> &'a Value,
) -> Result<File, String> {
    // a path that would leave the repository's folder in memory is refused
    if path
        .split('/')
        .any(|p| p.is_empty() || p == "." || p == "..")
    {
        return Err(format!("a bad path {path:?}"));
    }
    let sha256 = match get("sha256").as_str() {
        Some(s) => Some(
            unbase64url(s)
                .and_then(|b| <[u8; 32]>::try_from(b).ok())
                .ok_or_else(|| format!("{path}: a bad sha256 {s:?}"))?,
        ),
        None => None,
    };
    Ok(File {
        repo: repo.to_string(),
        path,
        size: get("size").as_u64(),
        sha256,
        raw_base: raw_base.clone(),
    })
}

/// Whether `reference` names one commit (7 to 40 hex digits, the short
/// or full SHA the collection indices carry) rather than a branch or a
/// tag: a commit's files never change, a branch's do.
fn is_commit_ref(reference: &str) -> bool {
    (7..=40).contains(&reference.len()) && reference.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `path` with every byte but the unreserved characters and `/` percent-encoded.
/// The URLs to download `url` from, in order. A commit ref (the
/// collection's songs and mods) tries the jsDelivr CDN first (Elton,
/// 16:11 15/12 — downloads sometimes failed on raw GitHub and worked
/// on the next try), raw GitHub as fallback: the file at a commit is
/// immutable, so the CDN's cache can never be stale. A branch ref
/// (the kits/mastering/update indices at `main`) tries raw GitHub
/// first, jsDelivr as fallback: jsDelivr caches a branch for up to
/// 12 hours (`s-maxage=43200`), and a stale index served with a 200
/// hid a just-published kit from the app for hours (21/12/2026) —
/// the fallback never ran because the stale GET "succeeded". A URL
/// that is not a raw GitHub one (the Pages index, a local test
/// server) is its own only entry. The bytes are checked against the
/// index either way, so the CDN can never serve a wrong file
/// unnoticed.
pub fn download_urls(url: &str) -> Vec<String> {
    let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") else {
        return vec![url.to_string()];
    };
    // owner/repo/ref/path... -> cdn.jsdelivr.net/gh/owner/repo@ref/path...
    let mut parts = rest.splitn(4, '/');
    let (Some(owner), Some(repo), Some(r#ref), Some(path)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return vec![url.to_string()];
    };
    if owner.is_empty() || repo.is_empty() || r#ref.is_empty() || path.is_empty() {
        return vec![url.to_string()];
    }
    let cdn = format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{ref}/{path}");
    if is_commit_ref(r#ref) {
        vec![cdn, url.to_string()]
    } else {
        vec![url.to_string(), cdn]
    }
}

/// Whether a mod is one of ours (Black Tie/DnB/Hard Drum & Bass/
/// Especial, by the drum-kits index's own prefix rule): ours are the
/// 808/909 kits and stay out of the mods list, which keeps every
/// other mod — community, Propellerhead, third-party (Elton,
/// 21/12/2026). Resolution by name is untouched: a song naming one
/// of ours still resolves kit -> mod -> Standard.
pub(crate) fn is_our_mod(name: &str) -> bool {
    crate::drum_kit_mastering::ours_by_name(name)
}

pub fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for &b in path.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

// ---- opening from the index: the random song and the links -----------------------------------

impl Song {
    /// Whether the song can be opened, by what the index says (no download): orb read it, the
    /// index has its hash, and its mod resolves. With `local` (a mods folder of the computer is
    /// in use) a mod resolves when `local` finds it by INFO name; else it does when it is the
    /// built-in kit (`mod_name` is the standard mod's, `docs/web.md` section 8.1) or the
    /// collection has a mod of that name (`mod_variants` is not empty).
    pub fn can_open(&self, local: &mut Option<&mut dyn FnMut(&str) -> bool>) -> bool {
        if self.error.is_some() || self.file.sha256.is_none() || self.file.size.is_none() {
            return false;
        }
        match (self.mod_name.as_deref(), local.as_mut()) {
            (Some(rbm::standard::NAME), _) => true,
            (Some(name), Some(f)) => f(name),
            (Some(_), None) => !self.mod_variants.is_empty(),
            (None, _) => false,
        }
    }
}

/// A style of music for the radio filter (task-340): `All` is no filter, `Techno` is
/// the whole techno family (every `*Techno` variant), the rest are single styles.
/// The filter matches the song's style in the catalog (`Song.style`, the
/// `assets/rbs-styles.json` string, lowercase; the rule v3 of 2026-12-11: USRI+name
/// keywords, the Hard Techno Schranz folder, SHA copies and the style-specific mod;
/// BPM assigns no style), so the radio and the Open song filter agree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// No filter: every style.
    #[default]
    All,
    Techno,
    AcidTechno,
    DetroitTechno,
    MinimalTechno,
    HardTechno,
    MelodicTechno,
    DubTechno,
    Acid,
    Trance,
    GoaPsytrance,
    House,
    DrumBass,
    Electro,
    Hardcore,
    Ambient,
    HipHop,
    /// Inferred electronic, unclassified.
    Other,
}

impl Style {
    /// Whether a song whose catalog style is `style` plays when the filter is
    /// `self`: `All` takes everything (including a song with no catalog style),
    /// `Techno` takes the techno family of the catalog (the styles whose name
    /// is a techno variant), the rest take only their own catalog string
    /// (case-insensitive — the catalog stores it lowercase, as the Open song
    /// filter does). A song with no catalog style (`None`, or the catalog's
    /// "Sem Estilo") plays only under `All`. A catalog style with no radio
    /// counterpart (downtempo) likewise plays only under `All`; a radio style
    /// with no catalog counterpart (Acid Techno, Other) matches no song.
    pub fn matches(self, style: Option<&str>) -> bool {
        match self {
            Style::All => true,
            Style::Techno => style.is_some_and(|s| {
                [
                    Style::Techno,
                    Style::AcidTechno,
                    Style::DetroitTechno,
                    Style::MinimalTechno,
                    Style::HardTechno,
                    Style::MelodicTechno,
                    Style::DubTechno,
                ]
                .iter()
                .any(|v| s.eq_ignore_ascii_case(v.name()))
            }),
            other => style.is_some_and(|s| s.eq_ignore_ascii_case(other.name())),
        }
    }

    /// The name the menu shows.
    pub fn name(self) -> &'static str {
        match self {
            Style::All => "All styles",
            Style::Techno => "Techno",
            Style::AcidTechno => "Acid Techno",
            Style::DetroitTechno => "Detroit Techno",
            Style::MinimalTechno => "Minimal Techno",
            Style::HardTechno => "Hard Techno",
            Style::MelodicTechno => "Melodic Techno",
            Style::DubTechno => "Dub Techno",
            Style::Acid => "Acid",
            Style::Trance => "Trance",
            Style::GoaPsytrance => "Goa/Psytrance",
            Style::House => "House",
            Style::DrumBass => "Drum & Bass",
            Style::Electro => "Electro",
            Style::Hardcore => "Hardcore",
            Style::Ambient => "Ambient",
            Style::HipHop => "Hip-Hop",
            Style::Other => "Other",
        }
    }

    /// Every style the selector offers, in menu order.
    pub const ALL: [Style; 18] = [
        Style::All,
        Style::Techno,
        Style::AcidTechno,
        Style::DetroitTechno,
        Style::MinimalTechno,
        Style::HardTechno,
        Style::MelodicTechno,
        Style::DubTechno,
        Style::Acid,
        Style::Trance,
        Style::GoaPsytrance,
        Style::House,
        Style::DrumBass,
        Style::Electro,
        Style::Hardcore,
        Style::Ambient,
        Style::HipHop,
        Style::Other,
    ];
}
/// the position fell from the last bar before the loop end to the first bar after the loop
/// start. A rewind (10 bars back, or a bar back) is not that.
pub fn loop_wrapped(before: i32, now: i32, loop_start: i32, loop_end: i32) -> bool {
    let bar = crate::model::BAR;
    before < loop_end && before >= loop_end - bar && now < before && now <= loop_start + bar
}

impl Index {
    /// The song of the index at `path` (the path in the repository: `songs/Folder/Song.rbs`).
    pub fn song(&self, path: &str) -> Option<&Song> {
        self.songs.iter().find(|s| s.file.path == path)
    }

    /// The styles of its songs, by their paths in the page's memory file system
    /// (`/rb-songs/songs/...`): what the browser's style filter lists.
    pub fn song_styles(&self) -> HashMap<std::path::PathBuf, String> {
        self.songs
            .iter()
            .filter_map(|s| s.style.clone().map(|style| (s.file.mem_path(), style)))
            .collect()
    }

    /// The mod `song` resolves to by itself (the first of its `mod_variants`: what `orb render`
    /// loads, and what a link to the song opens); none for the built-in kit or a mod the
    /// collection lacks.
    pub fn default_mod(&self, song: &Song) -> Option<&Mod> {
        self.mods.get(*song.mod_variants.first()?)
    }

    /// The mod of the index at `path` (`mods/Mod.rbm`).
    pub fn mod_at(&self, path: &str) -> Option<&Mod> {
        self.mods.iter().find(|m| m.file.path == path)
    }

    /// The recrypted mod of the index whose INFO name is `name`; none when the
    /// index has no recrypted mod of that name. Only a recrypted mod plays
    /// (docs/rbm.md 12.4), so a non-recrypted mod is never the choice, even when
    /// it is the only one of that name. ASCII case is ignored, like the Mods
    /// folder's lookup (`orb_cli::mods::names_match`).
    pub fn find_mod(&self, name: &str) -> Option<&Mod> {
        self.mods.iter().find(|m| {
            m.recrypted
                && m.name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
    }

    /// The styles of its recrypted mods, each with how many recrypted mods carry it, in
    /// the order the styles first appear in the index: what the Mods > Download Mods by
    /// Style dialog lists. A mod with no style is not listed, and neither are our own
    /// mods (Black Tie/DnB/Hard Drum & Bass/Especial): they are the 808/909 kits
    /// already, so the mods list keeps only the others — community, Propellerhead
    /// and third-party (Elton, 21/12/2026).
    pub fn mod_styles(&self) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for m in &self.mods {
            if !m.recrypted || m.name.as_deref().is_some_and(is_our_mod) {
                continue;
            }
            let Some(style) = &m.style else { continue };
            if let Some((_, n)) = out.iter_mut().find(|(s, _)| s == style) {
                *n += 1;
            } else {
                out.push((style.clone(), 1));
            }
        }
        out
    }

    /// Its recrypted mods of the style `style`, in the order of the index: what the Mods >
    /// Download Mods by Style dialog downloads when that style is chosen. Only recrypted
    /// mods download (a non-recrypted mod never plays, docs/rbm.md 12.4).
    pub fn mods_of_style(&self, style: &str) -> Vec<&Mod> {
        self.mods
            .iter()
            .filter(|m| {
                m.recrypted
                    && m.style.as_deref() == Some(style)
                    && !m.name.as_deref().is_some_and(is_our_mod)
            })
            .collect()
    }

    /// The styles of its readable songs, each with how many songs carry it,
    /// in first-appearance order: File > Download Songs by Style.
    pub fn song_style_counts(&self) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for s in &self.songs {
            if s.error.is_some() {
                continue;
            }
            let Some(style) = &s.style else { continue };
            if let Some((_, n)) = out.iter_mut().find(|(x, _)| x == style) {
                *n += 1;
            } else {
                out.push((style.clone(), 1));
            }
        }
        out
    }

    /// Its readable songs of `style`, in index order.
    pub fn songs_of_style(&self, style: &str) -> Vec<&Song> {
        self.songs
            .iter()
            .filter(|s| s.error.is_none() && s.style.as_deref() == Some(style))
            .collect()
    }

    /// Whether the radio must not reach `song`: Elton's own collection (his order of
    /// 2026-12-11, "Remove as minhas músicas Elton Matic da rádio"). The collection is
    /// the `Elton Matic` folder of the song collection; a byte-identical copy of one of
    /// its songs filed elsewhere (three sit in the Hard Techno Schranz folder) is the
    /// same song and is out too. The songs stay in the catalog and in Open song; only
    /// the radio pick and its selector counts skip them. The Black Tie demos are a
    /// different folder and stay in the radio.
    fn radio_excluded_shas(&self) -> HashSet<[u8; 32]> {
        let folder = format!("{}/Elton Matic/", self.songs_dir);
        self.songs
            .iter()
            .filter(|s| s.file.path.starts_with(&folder))
            .filter_map(|s| s.file.sha256)
            .collect()
    }

    fn radio_excluded(&self, song: &Song, excluded: &HashSet<[u8; 32]>, folder: &str) -> bool {
        song.file.path.starts_with(folder)
            || song.file.sha256.is_some_and(|sha| excluded.contains(&sha))
    }

    /// File > Open Random from Collection and Options > Radio Mode: one song chosen uniformly
    /// among those that [`Song::can_open`] and the index says are in song mode with the loop on
    /// and a loop of 1 to 16 minutes ([`PlayFacts::is_radio_ok`], task-338), of the `style`
    /// the filter asks for (task-340; `All` takes every style), not `current` (a song's path
    /// in the repository, the one open) unless it is the only one. The draw is by unique
    /// song (SHA-256), not by index row: the original and its copy in a style folder are
    /// one candidate, so a copied song does not weigh double (Elton, 2026-12-11), and the
    /// open song's copies are out with it. Elton's own collection never plays
    /// ([`Index::radio_excluded`]). `r` is a random number in `[0, 1)`; none when no song
    /// can open.
    pub fn random_song(
        &self,
        mut local: Option<&mut dyn FnMut(&str) -> bool>,
        current: Option<&str>,
        style: Style,
        r: f64,
    ) -> Option<&Song> {
        let excluded = self.radio_excluded_shas();
        let folder = format!("{}/Elton Matic/", self.songs_dir);
        let mut seen: HashSet<[u8; 32]> = HashSet::new();
        let mut all: Vec<&Song> = Vec::new();
        for s in self.songs.iter().filter(|s| {
            s.play.is_some_and(|p| p.is_radio_ok())
                && style.matches(s.style.as_deref())
                && !self.radio_excluded(s, &excluded, &folder)
                && s.can_open(&mut local)
        }) {
            // one candidate per song: a copy already in the draw adds nothing
            if s.file.sha256.is_none_or(|sha| seen.insert(sha)) {
                all.push(s);
            }
        }
        if all.len() > 1 {
            let current_sha = current.and_then(|path| {
                self.songs
                    .iter()
                    .find(|s| s.file.path == path)
                    .and_then(|s| s.file.sha256)
            });
            all.retain(|s| {
                Some(s.file.path.as_str()) != current
                    && (current_sha.is_none() || s.file.sha256 != current_sha)
            });
        }
        let i = ((r * all.len() as f64) as usize).min(all.len().saturating_sub(1));
        all.get(i).copied()
    }

    /// The radio styles the selector offers (task-340 fix): `All` first, then the
    /// styles with at least one song that can start a radio pick (in song mode
    /// with the loop on and a 1–16 minute loop, and not Elton's own collection,
    /// which the radio never reaches). A style with no song in the index — Acid
    /// Techno and Other in the current catalog — is not offered: picking it left
    /// `random_song` with nothing to open, so the Next button did nothing and the
    /// radio looked locked up. Whether the song's mod resolves is checked at pick
    /// time, not here.
    pub fn radio_styles(&self) -> Vec<Style> {
        let excluded = self.radio_excluded_shas();
        let folder = format!("{}/Elton Matic/", self.songs_dir);
        Style::ALL
            .iter()
            .copied()
            .filter(|s| {
                *s == Style::All
                    || self.songs.iter().any(|song| {
                        song.play.is_some_and(|p| p.is_radio_ok())
                            && !self.radio_excluded(song, &excluded, &folder)
                            && s.matches(song.style.as_deref())
                    })
            })
            .collect()
    }
}

/// What the page's address names (`?song=` and `?mod=`, `docs/web.md` section 9.4), each by its
/// path in the index (stable across commits of the collections):
/// - `song` only: that song of the song collection, with the mod it resolves to;
/// - `song` and `mod`: the song with that mod of the mod collection instead;
/// - `mod` only: the demo song of that mod (Mods > Demo Song).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// The song's path in the repository: `songs/Folder/Song.rbs`.
    pub song: Option<String>,
    /// The mod's path in the repository: `mods/Mod.rbm`.
    pub mod_: Option<String>,
}

impl Link {
    /// The link a query string (`?song=...&mod=...`, with or without the `?`) holds: its first
    /// `song` and its first `mod` parameter, percent-decoded. A path may be empty or unknown:
    /// the lookup in the index says so. None when it has neither.
    pub fn parse(query: &str) -> Option<Link> {
        let mut link = Link::default();
        for pair in query.trim_start_matches('?').split('&') {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            match k {
                "song" if link.song.is_none() => link.song = Some(decode(v)),
                "mod" if link.mod_.is_none() => link.mod_ = Some(decode(v)),
                _ => {}
            }
        }
        (link.song.is_some() || link.mod_.is_some()).then_some(link)
    }

    /// The song's path in the repository of a file of the memory file system (`/rb-songs/...`);
    /// None for any other path.
    pub fn song_of_mem_path(path: &std::path::Path) -> Option<String> {
        let p = path.to_str()?;
        Some(p.strip_prefix(SONGS_ROOT)?.strip_prefix('/')?.into())
    }

    /// The mod's path in the repository of a file of the memory file system (`/rb-mods/...`);
    /// None for any other path (a mod of the computer has no link).
    pub fn mod_of_mem_path(path: &std::path::Path) -> Option<String> {
        let p = path.to_str()?;
        Some(p.strip_prefix(MODS_ROOT)?.strip_prefix('/')?.into())
    }

    /// The parameters, with the paths percent-encoded and `/` kept.
    fn params(&self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(s) = &self.song {
            v.push(format!("song={}", encode_path(s)));
        }
        if let Some(m) = &self.mod_ {
            v.push(format!("mod={}", encode_path(m)));
        }
        v
    }

    /// `query` with its link parameters replaced by `link` (or removed, for `None`); the other
    /// parameters stay. Gives the new query with its `?`, or "" when it is empty.
    pub fn with_link(query: &str, link: Option<&Link>) -> String {
        replace_params(
            query,
            &["song", "mod"],
            link.map(Link::params).unwrap_or_default(),
        )
    }
}

/// Whether `query` (`?song=...&radio=true`, with or without the `?`) has the parameter `radio`
/// with the value `true` (task-338): the page starts in radio mode.
pub fn radio_param(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|p| p == "radio=true")
}

/// `query` with `radio=true` at the end while radio mode is `on`, without a `radio` parameter
/// otherwise; the other parameters stay.
pub fn with_radio(query: &str, on: bool) -> String {
    let add = if on {
        vec!["radio=true".to_string()]
    } else {
        vec![]
    };
    replace_params(query, &["radio"], add)
}

/// `query` with its `skin` parameter set to `skin` (`modern`, `classic` or
/// `classic-modern`, task-326; the address always names the skin shown); the other
/// parameters stay.
pub fn with_skin(query: &str, skin: &str) -> String {
    replace_params(query, &["skin"], vec![format!("skin={skin}")])
}

/// `query` without the parameters named `keys`, then with `add` at the end.
fn replace_params(query: &str, keys: &[&str], add: Vec<String>) -> String {
    let mut parts: Vec<String> = query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
        .filter(|p| !keys.contains(&p.split('=').next().unwrap_or("")))
        .map(String::from)
        .collect();
    parts.extend(add);
    if parts.is_empty() {
        String::new()
    } else {
        format!("?{}", parts.join("&"))
    }
}

/// Percent-decodes a query value (`+` is a space); bytes that are not UTF-8 become U+FFFD.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let hex = |c: u8| (c as char).to_digit(16);
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() && hex(b[i + 1]).is_some() && hex(b[i + 2]).is_some() => {
                out.push((hex(b[i + 1]).unwrap() * 16 + hex(b[i + 2]).unwrap()) as u8);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64url without padding, as the index writes a hash.
pub fn base64url(bytes: &[u8]) -> String {
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |n, &b| n << 8 | b as u32) << (8 * (3 - c.len()));
        for i in 0..=c.len() {
            out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

/// The bytes of base64url text without padding; none for a character outside the alphabet or
/// a length no encoding has.
pub fn unbase64url(s: &str) -> Option<Vec<u8>> {
    if s.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut n, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = B64.iter().position(|&x| x == c)? as u32;
        n = n << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    // the bits left over must be zero (one encoding per value)
    (n == 0).then_some(out)
}

/// The most the page's download cache holds: 256 MB (256 x 2^20 bytes; the user's addition of
/// 2026-11-27). Past it the least recently used files are evicted ([`CacheLru::admit`]).
pub const CACHE_CAP: u64 = 256 << 20;

/// The record of the page's download cache (the Cache API keeps no sizes or use times): each
/// file's key (its SHA-256), size and last use, the use a tick of a counter that only grows.
/// The page keeps it as JSON in `localStorage` ([`CacheLru::parse`], [`CacheLru::to_text`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CacheLru {
    clock: u64,
    /// `(key, size, last use)`.
    entries: Vec<(String, u64, u64)>,
}

impl CacheLru {
    /// The record from its text; empty for no text or text it cannot read.
    pub fn parse(text: &str) -> Self {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return Self::default();
        };
        let entries = v["entries"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|e| {
                        Some((
                            e.get(0)?.as_str()?.to_string(),
                            e.get(1)?.as_u64()?,
                            e.get(2)?.as_u64()?,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        CacheLru {
            clock: v["clock"].as_u64().unwrap_or(0),
            entries,
        }
    }

    pub fn to_text(&self) -> String {
        serde_json::json!({"clock": self.clock, "entries": self.entries}).to_string()
    }

    /// The bytes the cache holds by the record.
    pub fn total(&self) -> u64 {
        self.entries.iter().map(|e| e.1).sum()
    }

    /// Whether the record has `key`.
    pub fn has(&self, key: &str) -> bool {
        self.entries.iter().any(|e| e.0 == key)
    }

    /// A use of the file `key` of `size` bytes: a cache hit, or a file about to be stored. It
    /// becomes the most recently used, and the least recently used others are evicted until
    /// the total fits in `cap`: the keys to delete from the cache. None for a file larger than
    /// `cap`, which is not stored (and leaves the record).
    pub fn admit(&mut self, key: &str, size: u64, cap: u64) -> Option<Vec<String>> {
        self.forget(key);
        if size > cap {
            return None;
        }
        let mut evicted = Vec::new();
        while self.total() + size > cap {
            let (i, _) = self.entries.iter().enumerate().min_by_key(|(_, e)| e.2)?;
            evicted.push(self.entries.remove(i).0);
        }
        self.clock += 1;
        self.entries.push((key.to_string(), size, self.clock));
        Some(evicted)
    }

    /// Takes `key` out of the record (a failed cache write, a file deleted).
    pub fn forget(&mut self, key: &str) {
        self.entries.retain(|e| e.0 != key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_urls_put_jsdelivr_first_and_raw_as_fallback() {
        // a commit ref (short SHA): the file is immutable, CDN first
        assert_eq!(
            download_urls(
                "https://raw.githubusercontent.com/esaaraujo-lab/rb-mods/20cc7ec/mods/INFERNALIZER.rbm"
            ),
            vec![
                "https://cdn.jsdelivr.net/gh/esaaraujo-lab/rb-mods@20cc7ec/mods/INFERNALIZER.rbm"
                    .to_string(),
                "https://raw.githubusercontent.com/esaaraujo-lab/rb-mods/20cc7ec/mods/INFERNALIZER.rbm"
                    .to_string(),
            ]
        );
        // a full 40-hex SHA is a commit ref too
        assert_eq!(
            download_urls(concat!(
                "https://raw.githubusercontent.com/esaaraujo-lab/rb-songs/",
                "0123456789abcdef0123456789abcdef01234567/songs/x.rbs"
            ))[0],
            concat!(
                "https://cdn.jsdelivr.net/gh/esaaraujo-lab/rb-songs@",
                "0123456789abcdef0123456789abcdef01234567/songs/x.rbs"
            )
        );
        // a branch ref and a nested path (the samples indices): raw
        // first, so a just-published index is seen at once instead of
        // jsDelivr's up-to-12h branch cache; CDN stays as fallback
        assert_eq!(
            download_urls(
                "https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/kits/index.json"
            ),
            vec![
                concat!(
                    "https://raw.githubusercontent.com/esaaraujo-lab/",
                    "reborn-338-samples/main/kits/index.json"
                )
                .to_string(),
                concat!(
                    "https://cdn.jsdelivr.net/gh/esaaraujo-lab/",
                    "reborn-338-samples@main/kits/index.json"
                )
                .to_string(),
            ]
        );
        // a drum-kits index at main (the 21/12/2026 defect) and a
        // non-hex or short ref are branch-like: raw first
        for url in [
            concat!(
                "https://raw.githubusercontent.com/esaaraujo-lab/",
                "reborn-338-samples/main/drum-kits/index.json"
            ),
            "https://raw.githubusercontent.com/o/r/v1.2.3/x.json",
            "https://raw.githubusercontent.com/o/r/abc123/x.json",
        ] {
            assert_eq!(download_urls(url)[0], url, "{url}");
        }
        // not raw GitHub: unchanged, one entry
        assert_eq!(
            download_urls("https://esaaraujo-lab.github.io/Reborn-338/web/index.json"),
            vec!["https://esaaraujo-lab.github.io/Reborn-338/web/index.json".to_string()]
        );
        assert_eq!(
            download_urls("http://127.0.0.1:9/x.rbm"),
            vec!["http://127.0.0.1:9/x.rbm".to_string()]
        );
    }

    #[test]
    fn use_collection_is_checked_for_the_collection_only() {
        use std::path::Path;
        assert!(is_mods_folder(Some(Path::new("/rb-mods/mods"))));
        // a picked folder, none (natively unset)
        assert!(!is_mods_folder(Some(Path::new("/Mods/Picked"))));
        assert!(!is_mods_folder(None));
        // the folder the index gives is the same
        let i = Index::parse(&index()).unwrap();
        assert!(is_mods_folder(Some(&i.mods_folder())));
        assert_eq!(i.songs_folder(), Path::new(SONGS_FOLDER));
    }

    #[test]
    fn cache_evicts_the_least_recently_used() {
        let mut c = CacheLru::default();
        assert_eq!(c.admit("a", 40, 100), Some(vec![]));
        assert_eq!(c.admit("b", 40, 100), Some(vec![]));
        // a hit counts as a use: "a" is now newer than "b"
        assert_eq!(c.admit("a", 40, 100), Some(vec![]));
        assert_eq!(c.total(), 80);
        // past the cap: evict until it fits, the least recently used first
        assert_eq!(c.admit("c", 50, 100), Some(vec!["b".to_string()]));
        assert_eq!(c.admit("d", 90, 100), Some(vec!["a".into(), "c".into()]));
        assert_eq!(c.total(), 90);
        // a file larger than the cap is not stored
        assert_eq!(c.admit("e", 101, 100), None);
        assert!(!c.has("e") && c.has("d"));
        // the record survives its text
        let back = CacheLru::parse(&c.to_text());
        assert_eq!(back, c);
        assert_eq!(CacheLru::parse("garbage"), CacheLru::default());
        c.forget("d");
        assert_eq!(c.total(), 0);
        assert_eq!(CACHE_CAP, 268_435_456);
    }

    fn index() -> String {
        concat!(
            r#"{"format":"orb-web-index","version":2,"#,
            r#""songs_repo":{"name":"rb-songs","commit":"c1","#,
            r#""raw_base":"https://raw.githubusercontent.com/pingw33n/rb-songs/c1/"},"#,
            r#""mods_repo":{"name":"rb-mods","commit":null,"raw_base":null},"#,
            r#""mods_dir":"mods","song_dirs":["songs","songs/A b"],"#,
            r#""song_columns":["dir","file","size","sha256","error","format","version","title","#,
            r#""mod_name","tempo_bpm","last_event_bar","mode","loop_on","loop_start_bar","#,
            r#""loop_bars","style","mod_variants"],"#,
            r#""songs":[[1,"x&y.rbs",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0",null,"rbs","#,
            r#""4.2","T","M",120,4,"song",1,0,60,"techno",[1,0]],"#,
            r#"[0,"bad.rbs",null,null,"cannot read",null,null,null,null,null,null,null,"#,
            r#"null,null,null,null,null]],"#,
            r#""mod_columns":["file","size","sha256","name","recrypted","error"],"#,
            r#""mods":[["a.rbm",5,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","M",1,null],"#,
            r#"["b.rbm",5,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0",null,0,"no INFO"]]}"#
        )
        .into()
    }

    #[test]
    fn parses_format_1() {
        let i = Index::parse(&index()).unwrap();
        assert_eq!(i.songs.len(), 2);
        assert_eq!(i.mods.len(), 2);
        let s = &i.songs[0];
        assert_eq!(s.file.path, "songs/A b/x&y.rbs");
        assert_eq!(
            s.file.mem_path(),
            std::path::Path::new("/rb-songs/songs/A b/x&y.rbs")
        );
        assert_eq!(
            s.file.url().unwrap(),
            "https://raw.githubusercontent.com/pingw33n/rb-songs/c1/songs/A%20b/x%26y.rbs"
        );
        assert_eq!(s.mod_name.as_deref(), Some("M"));
        assert_eq!(s.mod_variants, vec![1, 0]);
        assert_eq!(s.style.as_deref(), Some("techno"));
        // 60 bars of 2 s (120 bpm) are 2 minutes
        let p = s.play.unwrap();
        assert_eq!((p.song_mode, p.loop_on, p.loop_bars), (true, true, 60));
        assert_eq!(p.loop_secs(), 120.0);
        assert!(p.is_radio_ok());
        assert_eq!(s.file.name(), "x&y.rbs");
        assert!(s.file.check(b"abc").is_ok());
        assert!(s.file.check(b"abd").unwrap_err().contains("SHA-256"));
        assert!(s.file.check(b"abcd").unwrap_err().contains("4 bytes"));
        let bad = &i.songs[1];
        assert_eq!(bad.error.as_deref(), Some("cannot read"));
        assert_eq!(bad.file.sha256, None);
        assert_eq!(bad.play, None);
        assert_eq!(bad.style, None);
        assert!(bad.file.check(b"").is_err());
        assert_eq!(
            i.mods[0].file.mem_path(),
            std::path::Path::new("/rb-mods/mods/a.rbm")
        );
        assert_eq!(i.mods[0].name.as_deref(), Some("M"));
        assert!(i.mods[0].recrypted);
        assert!(!i.mods[1].recrypted);
        // no commit, no URL
        assert_eq!(i.mods[0].file.url(), None);
        assert_eq!(i.songs_folder(), std::path::Path::new("/rb-songs/songs"));
        assert_eq!(i.mods_folder(), std::path::Path::new("/rb-mods/mods"));
    }

    #[test]
    fn find_mod_prefers_a_recrypted_mod() {
        let text = concat!(
            r#"{"format":"orb-web-index","version":2,"#,
            r#""songs_repo":{"name":"rb-songs","raw_base":null},"#,
            r#""mods_repo":{"name":"rb-mods","raw_base":null},"#,
            r#""mods_dir":"mods","song_dirs":["songs"],"#,
            r#""song_columns":["dir","file","size","sha256","error","format","version","title","#,
            r#""mod_name","tempo_bpm","last_event_bar","mode","loop_on","loop_start_bar","#,
            r#""loop_bars","style","mod_variants"],"#,
            r#""songs":[],"#,
            r#""mod_columns":["file","size","sha256","name","recrypted","error"],"#,
            r#""mods":[["a.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Same",0,null],"#,
            r#"["b.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Same",1,null],"#,
            r#"["c.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Other",0,null]]}"#
        );
        let i = Index::parse(text).unwrap();
        // the recrypted one wins, even though it is second
        assert_eq!(i.find_mod("Same").unwrap().file.name(), "b.rbm");
        // ASCII case is ignored, like the Mods folder's lookup
        assert_eq!(i.find_mod("same").unwrap().file.name(), "b.rbm");
        // a name with only a non-recrypted mod resolves to nothing: it never plays
        assert!(i.find_mod("Other").is_none());
        assert!(i.find_mod("Missing").is_none());
    }

    #[test]
    fn mod_style_and_mods_by_style() {
        let text = concat!(
            r#"{"format":"orb-web-index","version":2,"#,
            r#""songs_repo":{"name":"rb-songs","raw_base":null},"#,
            r#""mods_repo":{"name":"rb-mods","raw_base":null},"#,
            r#""mods_dir":"mods","song_dirs":["songs"],"#,
            r#""song_columns":["dir","file","size","sha256","error","format","version","title","#,
            r#""mod_name","tempo_bpm","last_event_bar","mode","loop_on","loop_start_bar","#,
            r#""loop_bars","style","mod_variants"],"#,
            r#""songs":[],"#,
            r#""mod_columns":["file","size","sha256","name","recrypted","error","style"],"#,
            r#""mods":[["a.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","A",1,null,"#,
            r#""hard techno"],"#,
            r#"["b.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","B",1,null,"#,
            r#""hard techno"],"#,
            r#"["c.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","C",1,null,"#,
            r#""drum & bass"],"#,
            r#"["d.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","D",0,null,"#,
            r#""hard techno"],"#,
            r#"["e.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","E",1,null,null],"#,
            // ours (kits already) and one other mod, same style
            r#"["f.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Black Tie - Nosso",1,null,"#,
            r#""hard techno"],"#,
            r#"["g.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","DnB - Nosso",1,null,"#,
            r#""hard techno"],"#,
            r#"["h.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Hard Drum & Bass - Nosso",1,null,"#,
            r#""hard techno"],"#,
            r#"["i.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","Especial Eb@ss Circuito 909",1,null,"#,
            r#""hard techno"],"#,
            r#"["j.rbm",3,"ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0","INFERNALIZER",1,null,"#,
            r#""hard techno"]]}"#
        );
        let i = Index::parse(text).unwrap();
        assert_eq!(i.mods[0].style.as_deref(), Some("hard techno"));
        assert_eq!(i.mods[2].style.as_deref(), Some("drum & bass"));
        // a mod the catalog does not list has no style
        assert_eq!(i.mods[4].style, None);
        // only recrypted mods count, in the order the styles first appear; the
        // non-recrypted "hard techno" mod and the style-less mod are not listed,
        // and neither are ours (Black Tie/DnB/Hard Drum & Bass/Especial — the
        // 808/909 kits already); every other mod lists (Elton, 21/12/2026)
        assert_eq!(
            i.mod_styles(),
            vec![
                ("hard techno".to_string(), 3),
                ("drum & bass".to_string(), 1),
            ]
        );
        let names: Vec<&str> = i
            .mods_of_style("hard techno")
            .iter()
            .map(|m| m.file.name())
            .collect();
        assert_eq!(names, vec!["a.rbm", "b.rbm", "j.rbm"]);
        let names: Vec<&str> = i
            .mods_of_style("drum & bass")
            .iter()
            .map(|m| m.file.name())
            .collect();
        assert_eq!(names, vec!["c.rbm"]);
        assert!(i.mods_of_style("house").is_empty());
        // an index from before the style column still parses, with no style
        let old = Index::parse(&index()).unwrap();
        assert!(old.mods.iter().all(|m| m.style.is_none()));
        assert!(old.mod_styles().is_empty());
    }

    #[test]
    fn refuses_other_formats_and_paths() {
        assert!(Index::parse("{}").is_err());
        assert!(Index::parse("[").is_err());
        let v2 = index().replace(r#""version":2"#, r#""version":3"#);
        assert!(Index::parse(&v2).unwrap_err().contains("versão"));
        let up = index().replace(r#""bad.rbs""#, r#""..""#);
        assert!(Index::parse(&up).unwrap_err().contains("bad path"));
        let hash = index().replace("AFa0", "AFa1");
        assert!(Index::parse(&hash).unwrap_err().contains("sha256"));
    }

    #[test]
    fn base64url_round_trips() {
        for n in 0..40 {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(unbase64url(&base64url(&b)).unwrap(), b, "{n}");
        }
        assert_eq!(base64url(&Sha256::digest(b"abc")).len(), 43);
        assert_eq!(unbase64url("a"), None);
        assert_eq!(unbase64url("a+"), None);
    }

    /// The index `orb web-index` writes is read back: the paths, sizes and hashes of its files.
    #[test]
    fn reads_what_orb_web_index_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let songs = tmp.path().join("songs");
        let mods = tmp.path().join("mods");
        std::fs::create_dir_all(songs.join("Sub dir")).unwrap();
        std::fs::create_dir_all(&mods).unwrap();
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let song = std::fs::read(repo.join("tests/songs/shipped/Clodhopper.rbs")).unwrap();
        std::fs::write(songs.join("Sub dir/Clod #1.rbs"), &song).unwrap();
        let std_mod = std::fs::read(repo.join("assets/Standard.rbm")).unwrap();
        std::fs::write(mods.join("Std.rbm"), &std_mod).unwrap();
        let text = orb_cli::webindex::build(&orb_cli::webindex::Options {
            songs: orb_cli::webindex::Source::Dir(&songs),
            mods: orb_cli::webindex::Source::Dir(&mods),
            songs_commit: Some("abc"),
            mods_commit: Some("def"),
            // The collections merge added these fields; the test uses the defaults.
            owner: "pingw33n",
            exclude_dirs: &[],
            styles: None,
            mod_styles: None,
        })
        .unwrap();
        let i = Index::parse(&text).unwrap();
        assert_eq!(i.songs.len(), 1);
        let s = &i.songs[0].file;
        // no styles file: the song has no style
        assert_eq!(
            s.mem_path(),
            std::path::Path::new("/rb-songs/songs/Sub dir/Clod #1.rbs")
        );
        assert_eq!(
            s.url().unwrap(),
            concat!(
                "https://raw.githubusercontent.com/pingw33n/rb-songs/abc/",
                "songs/Sub%20dir/Clod%20%231.rbs"
            )
        );
        s.check(&song).unwrap();
        let m = &i.mods[0];
        assert_eq!(m.name.as_deref(), Some("Standard ReBirth"));
        assert_eq!(m.file.size, Some(std_mod.len() as u64));
        m.file.check(&std_mod).unwrap();
        assert!(m.file.url().unwrap().ends_with("/rb-mods/def/mods/Std.rbm"));
    }

    fn song(path: &str, mod_name: Option<&str>, variants: &[usize], error: bool) -> Song {
        // a distinct hash per path: the radio draw dedupes by SHA-256
        let mut sha = [0u8; 32];
        for (i, b) in path.bytes().enumerate() {
            sha[i % 32] = sha[i % 32].wrapping_add(b).wrapping_add(i as u8);
        }
        Song {
            file: File {
                repo: "rb-songs".into(),
                path: path.into(),
                size: (!error).then_some(1),
                sha256: (!error).then_some(sha),
                raw_base: None,
            },
            error: error.then(|| "cannot read".to_string()),
            title: None,
            mod_name: mod_name.map(String::from),
            mod_variants: variants.to_vec(),
            style: None,
            // 60 bars of 2 s: 2 minutes, song mode, the loop on
            play: (!error).then_some(PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        }
    }

    fn many() -> Index {
        Index {
            songs: vec![
                song("songs/a.rbs", Some("Standard ReBirth"), &[], false),
                song("songs/b.rbs", Some("M"), &[0], false),
                song("songs/c.rbs", Some("Missing"), &[], false),
                song("songs/d.rbs", Some("M"), &[0], true),
                song("songs/e.rbs", Some("M"), &[0], false),
            ],
            ..Index::default()
        }
    }

    #[test]
    fn random_picks_only_songs_that_can_open_and_not_the_open_one() {
        let i = many();
        // a, b, e can open (c: its mod is not in the collection; d: a read error)
        let at = |r: f64, cur: Option<&str>| {
            i.random_song(None, cur, Style::All, r)
                .map(|s| s.file.path.clone())
                .unwrap()
        };
        assert_eq!(at(0.0, None), "songs/a.rbs");
        assert_eq!(at(0.5, None), "songs/b.rbs");
        assert_eq!(at(0.999, None), "songs/e.rbs");
        // uniform over the candidates: every one of them at its share of [0, 1)
        let mut n = std::collections::HashMap::new();
        for k in 0..300 {
            *n.entry(at(k as f64 / 300.0, None)).or_insert(0) += 1;
        }
        assert_eq!(n.len(), 3);
        assert!(n.values().all(|&c| c == 100));
        // not the open song
        for k in 0..30 {
            assert_ne!(at(k as f64 / 30.0, Some("songs/b.rbs")), "songs/b.rbs");
        }
        // a mods folder of the computer decides by its lookup: only "Missing" is there
        let mut local = |name: &str| name == "Missing";
        let s = i
            .random_song(Some(&mut local), None, Style::All, 0.7)
            .unwrap();
        assert_eq!(s.file.path, "songs/c.rbs");
        // the open song is the only one that can open: it is the answer
        let one = Index {
            songs: vec![i.songs[0].clone(), i.songs[3].clone()],
            ..Index::default()
        };
        let s = one
            .random_song(None, Some("songs/a.rbs"), Style::All, 0.3)
            .unwrap();
        assert_eq!(s.file.path, "songs/a.rbs");
        // none can open
        let none = Index {
            songs: vec![i.songs[3].clone()],
            ..Index::default()
        };
        assert!(none.random_song(None, None, Style::All, 0.3).is_none());
    }

    /// The radio selector offers only the styles with a playable song (task-340
    /// fix): a style whose songs are all too short to play, and the styles with
    /// no song at all in the index, are not offered.
    #[test]
    fn the_radio_selector_offers_only_styles_with_a_playable_song() {
        // a radio-ok song of a style, and one whose loop is too short to play
        let ok = |path: &str, style: &str| Song {
            style: Some(style.into()),
            ..song(path, Some("Standard ReBirth"), &[], false)
        };
        let short = |path: &str, style: &str| {
            let mut s = ok(path, style);
            s.play = Some(PlayFacts {
                loop_bars: 1,
                ..s.play.unwrap()
            });
            s
        };
        let mut index = Index::default();
        index.songs.push(ok("songs/techno.rbs", "techno"));
        index.songs.push(ok("songs/acid.rbs", "acid"));
        index.songs.push(short("songs/hard.rbs", "hard techno"));
        // Techno (the family) and Acid have a playable song; Hard Techno's only
        // song is too short to play, and no song is Acid Techno, Detroit Techno,
        // Melodic Techno, Dub Techno or Other
        assert_eq!(
            index.radio_styles(),
            vec![Style::All, Style::Techno, Style::Acid]
        );
        // a song of the style makes it appear: the list is data-driven, not fixed
        index.songs.push(ok("songs/acid-techno.rbs", "acid techno"));
        assert_eq!(
            index.radio_styles(),
            vec![Style::All, Style::Techno, Style::AcidTechno, Style::Acid]
        );
    }

    /// The draw is by unique song, not by index row (Elton, 2026-12-11): the
    /// original and its copy in a style folder are one candidate, the open
    /// song's copy does not come back, and Elton's own collection — the folder
    /// and a byte-identical copy filed elsewhere — never plays, not even under
    /// `All styles`, nor counts for the selector.
    #[test]
    fn the_draw_dedupes_by_sha_and_skips_elton_matic() {
        let styled = |path: &str, style: &str| Song {
            style: Some(style.into()),
            ..song(path, Some("Standard ReBirth"), &[], false)
        };
        let mut copy = styled("songs/Trance/a.rbs", "trance");
        let original = styled("songs/a.rbs", "trance");
        copy.file.sha256 = original.file.sha256;
        let mut elton_copy = styled("songs/Hard Techno Schranz/mine.rbs", "hard techno");
        let mine = styled("songs/Elton Matic/mine.rbs", "hard techno");
        elton_copy.file.sha256 = mine.file.sha256;
        let index = Index {
            songs: vec![
                original,
                copy,
                styled("songs/b.rbs", "trance"),
                mine,
                elton_copy,
                styled("songs/Black Tie Demos/demo.rbs", "hard techno"),
                styled("songs/goa.rbs", "goa/psytrance"),
                styled("songs/hip.rbs", "hip-hop"),
            ],
            songs_dir: "songs".into(),
            ..Index::default()
        };
        // uniform over the unique songs that may play: a, b, the demo, goa, hip
        let mut n = std::collections::HashMap::new();
        for k in 0..500 {
            let s = index
                .random_song(None, None, Style::All, k as f64 / 500.0)
                .unwrap();
            *n.entry(s.file.path.clone()).or_insert(0) += 1;
        }
        assert_eq!(n.len(), 5, "{n:?}");
        assert!(n.values().all(|&c| c == 100), "{n:?}");
        // the open song's copy is out with it
        for k in 0..50 {
            let s = index
                .random_song(None, Some("songs/a.rbs"), Style::Trance, k as f64 / 50.0)
                .unwrap();
            assert_eq!(s.file.path, "songs/b.rbs");
        }
        // Hard Techno reaches the demo, never Elton's song or its copy
        for k in 0..50 {
            let s = index
                .random_song(None, None, Style::HardTechno, k as f64 / 50.0)
                .unwrap();
            assert_eq!(s.file.path, "songs/Black Tie Demos/demo.rbs");
        }
        // the selector offers Goa/Psytrance and Hip-Hop, and Hard Techno only
        // because the demo plays
        assert_eq!(
            index.radio_styles(),
            vec![
                Style::All,
                Style::Techno,
                Style::HardTechno,
                Style::Trance,
                Style::GoaPsytrance,
                Style::HipHop,
            ]
        );
    }

    /// The choice of task-338: pattern mode, the loop off, and a loop under 1 or over 16 minutes
    /// are skipped (the bounds are in), and a mod that does not resolve, with the counts.
    #[test]
    fn random_skips_pattern_mode_loop_off_and_lengths() {
        let facts = |song_mode, loop_on, loop_bars, tempo_bpm| PlayFacts {
            song_mode,
            loop_on,
            loop_bars,
            tempo_bpm,
        };
        // 120 bpm: a bar is 2 s, so 30 bars are exactly 1 minute and 480 bars 16 minutes
        let cases = [
            ("ok", facts(true, true, 60, 120.0), true),
            ("pattern", facts(false, true, 60, 120.0), false),
            ("loop off", facts(true, false, 60, 120.0), false),
            ("56 s at 60 bpm", facts(true, true, 14, 60.0), false),
            ("1 minute", facts(true, true, 30, 120.0), true),
            ("just under 1 minute", facts(true, true, 29, 120.0), false),
            ("16 minutes", facts(true, true, 480, 120.0), true),
            ("just over 16 minutes", facts(true, true, 481, 120.0), false),
            ("80 s at 60 bpm", facts(true, true, 20, 60.0), true),
            ("8 minutes at 240 bpm", facts(true, true, 480, 240.0), true),
            ("32 minutes at 60 bpm", facts(true, true, 480, 60.0), false),
            ("zero bars", facts(true, true, 0, 120.0), false),
        ];
        let mut i = Index::default();
        for (n, (name, f, _)) in cases.iter().enumerate() {
            let mut s = song(
                &format!("songs/{n}.rbs"),
                Some("Standard ReBirth"),
                &[],
                false,
            );
            s.play = Some(*f);
            assert!(s.can_open(&mut None), "{name}");
            i.songs.push(s);
        }
        // a song with no facts (a read error) and one whose mod is not in the collection
        i.songs.push(song("songs/err.rbs", Some("M"), &[0], true));
        i.songs
            .push(song("songs/nomod.rbs", Some("Missing"), &[], false));
        let want: Vec<String> = cases
            .iter()
            .enumerate()
            .filter(|(_, (_, _, ok))| *ok)
            .map(|(n, _)| format!("songs/{n}.rbs"))
            .collect();
        assert_eq!(want.len(), 5);
        let mut got = std::collections::BTreeSet::new();
        for k in 0..300 {
            let s = i
                .random_song(None, None, Style::All, k as f64 / 300.0)
                .unwrap();
            got.insert(s.file.path.clone());
        }
        assert_eq!(got.into_iter().collect::<Vec<_>>(), want);
        // none eligible: nothing to pick
        i.songs.retain(|s| !want.contains(&s.file.path));
        assert!(i.random_song(None, None, Style::All, 0.5).is_none());
    }

    /// Radio mode's loop-end detection (task-338): a fall from the last bar before the loop end to
    /// the first bar after the loop start; a rewind is not one.
    #[test]
    fn the_loop_wrap_is_a_fall_from_the_end_to_the_start() {
        let (start, end) = (768 * 4, 768 * 40);
        // the position of one frame later, a few ticks on: no wrap
        assert!(!loop_wrapped(end - 100, end - 84, start, end));
        // the wrap itself
        assert!(loop_wrapped(end - 3, start + 12, start, end));
        assert!(loop_wrapped(end - 768, start, start, end));
        // a bar back, or ten bars back, in the middle or near the end: a rewind
        assert!(!loop_wrapped(end - 800, end - 800 - 768, start, end));
        assert!(!loop_wrapped(end - 100, end - 100 - 768, start, end));
        assert!(!loop_wrapped(end - 100, end - 100 - 7680, start, end));
        // a locate to the start from the middle of the loop
        assert!(!loop_wrapped(768 * 20, start, start, end));
        // already past the end (a loop end moved down): not the wrap
        assert!(!loop_wrapped(end + 5, start, start, end));
    }

    /// The style filter reads the catalog style (the decision of 2026-12-07):
    /// the radio and the Open song filter agree, so the tempo band and the
    /// folder/title inference are gone. A song with no catalog style (none, or
    /// the catalog's "Sem Estilo") plays only under `All`.
    #[test]
    fn the_style_filter_uses_the_catalog_style() {
        // `All` takes everything, including no style at all
        assert!(Style::All.matches(None));
        assert!(Style::All.matches(Some("sem estilo")));
        assert!(Style::All.matches(Some("hard techno")));
        // no catalog style plays only under `All`
        assert!(!Style::House.matches(None));
        assert!(!Style::House.matches(Some("sem estilo")));
        assert!(!Style::Techno.matches(None));
        assert!(!Style::Techno.matches(Some("sem estilo")));
        // a family takes its variants, a style takes only itself
        assert!(Style::Techno.matches(Some("techno")));
        assert!(Style::Techno.matches(Some("hard techno")));
        assert!(Style::Techno.matches(Some("minimal techno")));
        assert!(!Style::Techno.matches(Some("acid")));
        assert!(!Style::Techno.matches(Some("trance")));
        assert!(Style::HardTechno.matches(Some("hard techno")));
        assert!(!Style::HardTechno.matches(Some("techno")));
        assert!(Style::Acid.matches(Some("acid")));
        assert!(!Style::Acid.matches(Some("techno")));
        assert!(Style::DrumBass.matches(Some("drum & bass")));
        assert!(Style::Trance.matches(Some("trance")));
        assert!(Style::House.matches(Some("house")));
        // the catalog stores it lowercase; the match does not care about case
        assert!(Style::HardTechno.matches(Some("Hard Techno")));
        assert!(Style::Techno.matches(Some("HARD TECHNO")));
        // goa/psytrance and hip-hop have their own radio styles (2026-12-11)
        assert!(Style::GoaPsytrance.matches(Some("goa/psytrance")));
        assert!(!Style::Trance.matches(Some("goa/psytrance")));
        assert!(Style::HipHop.matches(Some("hip-hop")));
        assert!(!Style::House.matches(Some("hip-hop")));
        // a catalog style with no radio counterpart plays only under `All`
        assert!(Style::All.matches(Some("downtempo")));
        assert!(!Style::Ambient.matches(Some("downtempo")));
        // a radio style with no catalog counterpart matches no song
        assert!(!Style::AcidTechno.matches(Some("acid")));
        assert!(!Style::AcidTechno.matches(Some("techno")));
        assert!(!Style::Other.matches(Some("techno")));
    }

    #[test]
    fn the_radio_parameter_is_read_and_written() {
        assert!(radio_param("?radio=true"));
        assert!(radio_param("?song=a%2Fb.rbs&radio=true&skin=modern"));
        assert!(!radio_param(""));
        assert!(!radio_param("?radio=false"));
        assert!(!radio_param("?radio=1"));
        assert!(!radio_param("?song=radio=true"));
        // it is no part of the link
        assert_eq!(Link::parse("?radio=true"), None);
        let l = Link::parse("?radio=true&song=songs/a.rbs").unwrap();
        assert_eq!(l.song.as_deref(), Some("songs/a.rbs"));
        // set at the end, replacing the old one, other parameters kept; removed when off
        assert_eq!(with_radio("", true), "?radio=true");
        assert_eq!(
            with_radio("?song=songs/a.rbs&skin=modern", true),
            "?song=songs/a.rbs&skin=modern&radio=true"
        );
        assert_eq!(
            with_radio("?radio=true&song=songs/a.rbs", true),
            "?song=songs/a.rbs&radio=true"
        );
        assert_eq!(
            with_radio("?song=songs/a.rbs&radio=true", false),
            "?song=songs/a.rbs"
        );
        assert_eq!(with_radio("?radio=true", false), "");
        // a new song's link keeps it
        let q = with_radio("?song=songs/a.rbs", true);
        let l = Link {
            song: Some("songs/b.rbs".into()),
            mod_: None,
        };
        assert_eq!(
            Link::with_link(&q, Some(&l)),
            "?radio=true&song=songs/b.rbs"
        );
    }

    #[test]
    fn links_parse_and_write() {
        let song = |p: &str| Link {
            song: Some(p.into()),
            mod_: None,
        };
        assert_eq!(
            Link::parse("?song=songs%2FA%20b%2Fx%26y.rbs"),
            Some(song("songs/A b/x&y.rbs"))
        );
        assert_eq!(
            Link::parse("song=songs/a+b.rbs&x=1"),
            Some(song("songs/a b.rbs"))
        );
        // a song and a mod, a mod alone (its demo); the old ?mod-demo= is not a link
        assert_eq!(
            Link::parse("?debug-panic&mod=mods%2FM.rbm&song=x"),
            Some(Link {
                song: Some("x".into()),
                mod_: Some("mods/M.rbm".into())
            })
        );
        assert_eq!(
            Link::parse("?mod=mods%2FM.rbm"),
            Some(Link {
                song: None,
                mod_: Some("mods/M.rbm".into())
            })
        );
        assert_eq!(Link::parse("?mod-demo=mods%2FM.rbm"), None);
        assert_eq!(Link::parse("?song="), Some(song("")));
        assert_eq!(Link::parse("?debug-panic"), None);
        assert_eq!(Link::parse(""), None);
        // a bad escape stays as it is; bytes that are not UTF-8 do not fail
        assert_eq!(Link::parse("?song=100%"), Some(song("100%")));
        assert_eq!(Link::parse("?song=%ZZ"), Some(song("%ZZ")));
        assert_eq!(Link::parse("?song=%FF"), Some(song("\u{fffd}")));
        // written: encoded, '/' kept, other parameters kept, the old link replaced
        let l = Link {
            song: Some("songs/A b/x&y+z.rbs".into()),
            mod_: Some("mods/M 1.rbm".into()),
        };
        let q = Link::with_link("?debug-panic", Some(&l));
        assert_eq!(
            q,
            "?debug-panic&song=songs/A%20b/x%26y%2Bz.rbs&mod=mods/M%201.rbm"
        );
        assert_eq!(Link::parse(&q), Some(l.clone()));
        assert_eq!(Link::with_link(&q, None), "?debug-panic");
        assert_eq!(Link::with_link("?song=a&mod=b", None), "");
        let m = Link {
            song: None,
            mod_: Some("mods/M.rbm".into()),
        };
        assert_eq!(
            Link::with_link("?song=a&mod=b", Some(&m)),
            "?mod=mods/M.rbm"
        );
        // the skin parameter: set, replaced, the others kept
        assert_eq!(with_skin("", "classic"), "?skin=classic");
        assert_eq!(
            with_skin("?skin=bad&song=a&x", "modern"),
            "?song=a&x&skin=modern"
        );
        // the memory paths
        let p = std::path::Path::new("/rb-songs/songs/A b/x.rbs");
        assert_eq!(
            Link::song_of_mem_path(p).as_deref(),
            Some("songs/A b/x.rbs")
        );
        assert_eq!(Link::mod_of_mem_path(p), None);
        let m = std::path::Path::new("/rb-mods/mods/M.rbm");
        assert_eq!(Link::mod_of_mem_path(m).as_deref(), Some("mods/M.rbm"));
        let local = std::path::Path::new("/Songs/x.rbs");
        assert_eq!(Link::song_of_mem_path(local), None);
        assert_eq!(
            Link::mod_of_mem_path(std::path::Path::new("/Mods/a/M.rbm")),
            None
        );
    }

    #[test]
    fn the_index_finds_a_song_and_a_mod_by_path() {
        let i = Index::parse(&index()).unwrap();
        assert!(i.song("songs/A b/x&y.rbs").is_some());
        assert!(i.song("songs/nope.rbs").is_none());
        assert!(i.mod_at("mods/a.rbm").is_some());
        // the first variant is the mod the song resolves to by itself
        let d = i.default_mod(i.song("songs/A b/x&y.rbs").unwrap()).unwrap();
        assert_eq!(d.file.path, "mods/b.rbm");
        assert!(i.default_mod(i.song("songs/bad.rbs").unwrap()).is_none());
        assert!(i.mod_at("a.rbm").is_none());
    }
}
