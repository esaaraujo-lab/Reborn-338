//! Self-update (Elton, 15/12; pacote completo 18/12): the app
//! checks a manifest in the repo (jsDelivr first, raw GitHub
//! fallback, via `radio::fetch`) at startup, again every 6 h of
//! session, and 30 min after a failed check. A newer version shows
//! a centered, contained prompt (PT/EN by device language).
//! "Depois" silences that version for the session; a still newer
//! one prompts again. Nothing downloads or installs silently:
//! every step is a click.
//!
//! - Desktop standalone + Live PA (macOS/Windows/Linux): `update.json` at the repo root, compared
//!   by the build version stamp (`YYYY.MMDD.HHMM`, scripts/version.sh, embedded by build.rs as
//!   `ORB_UI_VERSION`). "Baixar agora" streams this platform's complete universal package (Mac DMG,
//!   Windows universal setup.exe, Linux universal .sh) into Downloads with a progress bar and
//!   cancel, verifies the manifest's SHA-256 and size, and only then offers install: Windows runs
//!   the setup and closes the app (through the unsaved-song prompt), Linux chmod +x and runs the
//!   .sh (which extracts and starts the new version) and closes the old one, macOS opens the DMG. A
//!   manifest without `sha256` never auto-launches: the prompt warns and falls back to opening the
//!   download in the browser. `scripts/update-manifest.sh` regenerates the manifest (with hashes
//!   from the release's SHA256SUMS.txt) for a release tag.
//! - Android: `android/update.json`, compared by `versionCode` (stamped by
//!   android/build-native-apk.sh); the button opens the APK through the registered JNI hook and the
//!   system installer confirms — the signing key is the same for every build, so it installs over
//!   the old one. Downloading the APK in-app and handing the file to the installer needs a
//!   FileProvider + ACTION_VIEW with a content URI on the APK side (the hook only opens URLs
//!   today); until that lands in the APK branch the button keeps opening the APK URL.
//! - Web: no prompt (always the served build; this module is not compiled for wasm32). Plugin: the
//!   caller never shows it.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui;
use sha2::Digest;

/// This build's Android versionCode, stamped by
/// android/build-native-apk.sh from android/version.txt.
/// 0 outside the APK build: no Android check.
pub const VERSION_CODE: u32 = match option_env!("REBORN_VERSION_CODE") {
    Some(s) => parse_u32(s),
    None => 0,
};

const fn parse_u32(s: &str) -> u32 {
    let b = s.as_bytes();
    let mut n: u32 = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            n = n * 10 + (b[i] - b'0') as u32;
        }
        i += 1;
    }
    n
}

/// This build's version stamp: `YYYY.MMDD.HHMM (<git>)`
/// (build.rs, from SOURCE_DATE_EPOCH — the release tag is `v` + the
/// number, scripts/version.sh).
pub const CURRENT_VERSION: &str = env!("ORB_UI_VERSION");

const ANDROID_MANIFEST_URL: &str = "https://raw.githubusercontent.com/\
    esaaraujo-lab/Reborn-338/apk-mobile-fullscreen/android/update.json";
const DESKTOP_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/Reborn-338/main/update.json";

/// A long session re-checks this often; a failed check retries
/// sooner, so a network blip at startup no longer waits for a
/// restart (Elton, 18/12: "sempre ter um gatilho de nova versão").
const RECHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const RETRY_AFTER_FAILURE: Duration = Duration::from_secs(30 * 60);

/// The `update.json` platform key of this build, or `None` where
/// the desktop check does not run (Android has its own manifest;
/// unknown OS/arch never prompts).
pub fn platform_key() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Some("macos-aarch64"),
        ("macos", "x86_64") => Some("macos-x86_64"),
        ("windows", "x86_64") => Some("windows-x86_64"),
        ("windows", "aarch64") => Some("windows-aarch64"),
        ("linux", "x86_64") => Some("linux-x86_64"),
        ("linux", "aarch64") => Some("linux-aarch64"),
        _ => None,
    }
}

/// `2026.1215.1200`, `v2026.1215.1200` or the build stamp
/// `2026.1215.1200 (abc1234)` as comparable numbers.
pub fn parse_version(s: &str) -> Option<[u32; 3]> {
    let s = s.trim();
    let s = s.strip_prefix('v').unwrap_or(s);
    let s = s.split_whitespace().next()?;
    let mut parts = s.split('.');
    let out = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    parts.next().is_none().then_some(out)
}

/// Whether `manifest` is a strictly newer version than `current`.
/// An unparseable side never prompts.
pub fn is_newer(manifest: &str, current: &str) -> bool {
    match (parse_version(manifest), parse_version(current)) {
        (Some(m), Some(c)) => m > c,
        _ => false,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Update {
    version_name: String,
    url: String,
    /// The bilingual build description (Elton, 15/12): the prompt
    /// shows the device language; a manifest with only `notes`
    /// (older Android ones) fills both.
    notes_pt: String,
    notes_en: String,
    /// SHA-256 (lowercase hex) and size of the complete package,
    /// when the manifest carries them. Without the hash the
    /// downloaded file is never auto-launched.
    sha256: Option<String>,
    size: Option<u64>,
}

/// A manifest `sha256`: exactly 64 hex digits, stored lowercase.
/// Anything else is treated as absent (never auto-launch).
fn parse_sha256(v: &serde_json::Value) -> Option<String> {
    let s = v.as_str()?.trim().to_ascii_lowercase();
    (s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())).then_some(s)
}

fn parse_size(v: &serde_json::Value) -> Option<u64> {
    v.as_u64().filter(|n| *n > 0)
}

fn notes_of(v: &serde_json::Value) -> (String, String) {
    let get = |k: &str| v.get(k).and_then(|n| n.as_str()).unwrap_or("").to_string();
    let plain = get("notes");
    let pt = get("notes_pt");
    let en = get("notes_en");
    (
        if pt.is_empty() { plain.clone() } else { pt },
        if en.is_empty() { plain } else { en },
    )
}

/// The desktop manifest: `{version, tag, notes, platforms:
/// {<platform_key>: {url, sha256, size}}}`. `Some` only when the
/// version is newer than `current` and this platform has a
/// download URL.
fn parse_desktop_manifest(bytes: &[u8], platform: &str, current: &str) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let version = v.get("version")?.as_str()?;
    if !is_newer(version, current) {
        return None;
    }
    let entry = v.get("platforms")?.get(platform)?;
    let url = entry
        .get("url")?
        .as_str()
        .filter(|u| u.starts_with("https://"))?;
    let (notes_pt, notes_en) = notes_of(&v);
    Some(Update {
        version_name: version.to_string(),
        url: url.to_string(),
        notes_pt,
        notes_en,
        sha256: entry.get("sha256").and_then(parse_sha256),
        size: entry.get("size").and_then(parse_size),
    })
}

/// The Android manifest: `{versionCode, versionName, apk, notes}`
/// (sha256/size optional, for when the APK side can install a
/// downloaded file).
fn parse_android_manifest(bytes: &[u8], current_code: u32) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let code = v.get("versionCode")?.as_u64()? as u32;
    if code <= current_code {
        return None;
    }
    let (notes_pt, notes_en) = notes_of(&v);
    Some(Update {
        version_name: v
            .get("versionName")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string(),
        url: v.get("apk")?.as_str()?.to_string(),
        notes_pt,
        notes_en,
        sha256: v.get("sha256").and_then(parse_sha256),
        size: v.get("size").and_then(parse_size),
    })
}

// ---- scheduling: startup, every 6 h, 30 min after a failure -----

/// When the next check is due after one that just ran: a check
/// that reached the manifest waits the full interval, a network
/// failure retries sooner.
fn delay_after(reached_manifest: bool) -> Duration {
    if reached_manifest {
        RECHECK_EVERY
    } else {
        RETRY_AFTER_FAILURE
    }
}

fn check_due(now: Instant, next: Option<Instant>) -> bool {
    next.is_none_or(|t| now >= t)
}

/// "Depois" silences exactly that version for the session; a
/// still newer version prompts again.
fn suppressed(dismissed: Option<&str>, version: &str) -> bool {
    dismissed == Some(version)
}

#[derive(Default)]
struct Sched {
    next_check: Option<Instant>,
    dismissed_version: Option<String>,
}

// ---- download: streaming, progress, cancel, integrity -----------

#[derive(Default)]
struct Progress {
    downloaded: AtomicU64,
    /// 0 = not known yet (manifest size wins, else Content-Length).
    total: AtomicU64,
    cancel: AtomicBool,
}

impl Progress {
    fn fraction(&self) -> Option<f32> {
        let total = self.total.load(Ordering::Relaxed);
        (total > 0).then(|| {
            (self.downloaded.load(Ordering::Relaxed) as f64 / total as f64).clamp(0.0, 1.0) as f32
        })
    }
}

enum DownloadOutcome {
    Ready { path: PathBuf, verified: bool },
    Cancelled,
    Failed(String),
}

/// The file name of a package URL, sanitized to a plain name
/// (never a path): the last segment, `[A-Za-z0-9._-]` only.
fn package_file_name(url: &str) -> String {
    let name = url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("");
    let clean: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if clean.is_empty() || clean.starts_with('.') {
        "reborn-338-update.bin".to_string()
    } else {
        clean
    }
}

/// Where the complete package lands: Downloads when it exists,
/// else the home folder, else a temp folder of the app.
fn download_dir() -> PathBuf {
    if let Some(home) = crate::settings::home_dir() {
        let downloads = home.join("Downloads");
        if downloads.is_dir() {
            return downloads;
        }
        return home;
    }
    std::env::temp_dir().join("reborn-338-updates")
}

#[cfg(test)]
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256Hex::of(bytes)
}

struct Sha256Hex;

impl Sha256Hex {
    #[cfg(test)]
    fn of(bytes: &[u8]) -> String {
        Self::fmt(&sha2::Sha256::digest(bytes))
    }
    fn fmt(digest: &[u8]) -> String {
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// The SHA-256 of a file already on disk, streamed.
fn hash_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(Sha256Hex::fmt(&hasher.finalize()))
}

/// Integrity verdict for a finished download. `Ok(true)` = hash
/// checked, `Ok(false)` = manifest had no hash (never
/// auto-launch), `Err` = size/hash mismatch (caller deletes).
fn verify(
    want_sha: Option<&str>,
    want_size: Option<u64>,
    got: u64,
    got_sha: &str,
) -> Result<bool, String> {
    if let Some(size) = want_size
        && size != got
    {
        return Err(format!(
            "o download tem {got} bytes, o manifest diz {size} / \
             the download is {got} bytes, the manifest says {size}"
        ));
    }
    match want_sha {
        Some(want) if want != got_sha => Err(
            "o SHA-256 do download não confere com o manifest; o arquivo foi apagado / \
             the download's SHA-256 does not match the manifest; the file was deleted"
                .to_string(),
        ),
        Some(_) => Ok(true),
        None => Ok(false),
    }
}

/// Streams `reader` to `part`, updating progress and hashing as it
/// goes. Cancel is checked per chunk. When the manifest declares a
/// `size`, receiving more than that aborts before the excess chunk
/// is written (a server streaming past the manifest size is never
/// trusted to fill the disk). Returns (bytes, sha256).
fn stream_to_file(
    mut reader: impl Read,
    part: &Path,
    prog: &Progress,
    max: Option<u64>,
) -> Result<(u64, String), StreamError> {
    let mut file = std::fs::File::create(part)
        .map_err(|e| StreamError::Io(format!("{}: {e}", part.display())))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut got: u64 = 0;
    loop {
        if prog.cancel.load(Ordering::Relaxed) {
            return Err(StreamError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| StreamError::Io(e.to_string()))?;
        if n == 0 {
            break;
        }
        if let Some(limit) = max
            && got + n as u64 > limit
        {
            return Err(StreamError::TooLarge(format!(
                "o servidor enviou mais que os {limit} bytes do manifest; \
                 o download foi abortado e o arquivo parcial apagado / \
                 the server sent more than the manifest's {limit} bytes; \
                 the download was aborted and the partial file deleted"
            )));
        }
        file.write_all(&buf[..n])
            .map_err(|e| StreamError::Io(format!("{}: {e}", part.display())))?;
        hasher.update(&buf[..n]);
        got += n as u64;
        prog.downloaded.store(got, Ordering::Relaxed);
    }
    file.sync_all().ok();
    Ok((got, Sha256Hex::fmt(&hasher.finalize())))
}

enum StreamError {
    Cancelled,
    /// More bytes arrived than the manifest size: an integrity
    /// failure like a hash mismatch, so it never retries.
    TooLarge(String),
    Io(String),
}

/// Opens one download URL as a stream: no global timeout (the
/// package is 100–300 MB), a per-read stall timeout instead.
/// Returns the reader and Content-Length when the server sends it.
fn open_stream(url: &str) -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(60)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let res = agent.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let status = res.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("{url}: HTTP {status}"));
    }
    let body = res.into_body();
    let total = body.content_length();
    Ok((Box::new(body.into_reader()), total))
}

/// Opens a download URL as a stream plus its total size, when known.
type PackageOpener<'a> = &'a dyn Fn(&str) -> Result<(Box<dyn Read + Send>, Option<u64>), String>;

/// Downloads the complete package into `dir`: a file already there
/// with the right hash is reused; otherwise each candidate URL
/// (jsDelivr → raw for raw-GitHub URLs; a release asset URL is its
/// own only entry) gets two attempts, restarting from scratch.
/// Hash/size mismatch deletes the file and does not retry.
fn download_package(
    update: &Update,
    dir: &Path,
    prog: &Progress,
    open: PackageOpener<'_>,
) -> DownloadOutcome {
    let final_path = dir.join(package_file_name(&update.url));
    if let Some(want) = &update.sha256
        && final_path.is_file()
        && hash_file(&final_path).is_ok_and(|h| &h == want)
        && update
            .size
            .is_none_or(|s| std::fs::metadata(&final_path).is_ok_and(|m| m.len() == s))
    {
        let got = std::fs::metadata(&final_path).map(|m| m.len()).unwrap_or(0);
        prog.downloaded.store(got, Ordering::Relaxed);
        prog.total.store(got, Ordering::Relaxed);
        return DownloadOutcome::Ready {
            path: final_path,
            verified: true,
        };
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        return DownloadOutcome::Failed(format!("{}: {e}", dir.display()));
    }
    let part = final_path.with_extension(format!(
        "{}.part",
        final_path
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
    if let Some(size) = update.size {
        prog.total.store(size, Ordering::Relaxed);
    }
    let urls = crate::collection::download_urls(&update.url);
    let mut last = String::new();
    for (i, url) in urls.iter().enumerate() {
        for attempt in 0..2 {
            if prog.cancel.load(Ordering::Relaxed) {
                let _ = std::fs::remove_file(&part);
                return DownloadOutcome::Cancelled;
            }
            if i + attempt > 0 {
                std::thread::sleep(Duration::from_millis(600 * (i + attempt) as u64));
            }
            prog.downloaded.store(0, Ordering::Relaxed);
            let (reader, total) = match open(url) {
                Ok(r) => r,
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            if update.size.is_none()
                && let Some(t) = total
            {
                prog.total.store(t, Ordering::Relaxed);
            }
            match stream_to_file(reader, &part, prog, update.size) {
                Ok((got, got_sha)) => {
                    match verify(update.sha256.as_deref(), update.size, got, &got_sha) {
                        Ok(verified) => {
                            let _ = std::fs::remove_file(&final_path);
                            return match std::fs::rename(&part, &final_path) {
                                Ok(()) => DownloadOutcome::Ready {
                                    path: final_path,
                                    verified,
                                },
                                Err(e) => {
                                    let _ = std::fs::remove_file(&part);
                                    DownloadOutcome::Failed(format!(
                                        "{}: {e}",
                                        final_path.display()
                                    ))
                                }
                            };
                        }
                        Err(msg) => {
                            let _ = std::fs::remove_file(&part);
                            return DownloadOutcome::Failed(msg);
                        }
                    }
                }
                Err(StreamError::Cancelled) => {
                    let _ = std::fs::remove_file(&part);
                    return DownloadOutcome::Cancelled;
                }
                Err(StreamError::TooLarge(msg)) => {
                    let _ = std::fs::remove_file(&part);
                    return DownloadOutcome::Failed(msg);
                }
                Err(StreamError::Io(e)) => last = format!("{url}: {e}"),
            }
        }
    }
    let _ = std::fs::remove_file(&part);
    DownloadOutcome::Failed(last)
}

// ---- state machine ------------------------------------------------

enum State {
    Idle,
    Checking,
    Available(Update),
    Downloading {
        update: Update,
        prog: Arc<Progress>,
    },
    /// Downloaded. `verified` = the manifest hash matched; only a
    /// verified package may be launched by the app.
    Ready {
        update: Update,
        path: PathBuf,
        verified: bool,
    },
    /// The user clicked install (Windows/Linux): the studio's
    /// unsaved-song prompt decides, then the installer launches
    /// and the app closes.
    LaunchPending {
        update: Update,
        path: PathBuf,
    },
    Failed {
        update: Update,
        msg: String,
    },
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
static SCHED: Mutex<Sched> = Mutex::new(Sched {
    next_check: None,
    dismissed_version: None,
});
static OPEN_URL: Mutex<Option<fn(&str)>> = Mutex::new(None);

/// The native Android app registers how to open a URL (JNI ACTION_VIEW).
pub fn set_open_url_hook(f: fn(&str)) {
    if let Ok(mut g) = OPEN_URL.lock() {
        *g = Some(f);
    }
}

/// Where a finished download lands in the state machine.
fn state_after_download(update: Update, outcome: DownloadOutcome) -> State {
    match outcome {
        DownloadOutcome::Ready { path, verified } => State::Ready {
            update,
            path,
            verified,
        },
        // Cancel goes back to the offer: download again or Depois.
        DownloadOutcome::Cancelled => State::Available(update),
        DownloadOutcome::Failed(msg) => State::Failed { update, msg },
    }
}

fn dismiss(version: &str) {
    if let Ok(mut s) = SCHED.lock() {
        s.dismissed_version = Some(version.to_string());
        s.next_check = Some(Instant::now() + RECHECK_EVERY);
    }
    if let Ok(mut g) = STATE.lock() {
        *g = State::Idle;
    }
}

fn start_check() {
    // Android first (its own manifest/versionCode); desktop next.
    // Anywhere else (unknown platform) there is no check at all.
    type Parse = Box<dyn Fn(&[u8]) -> Option<Update> + Send>;
    let job: Option<(&str, Parse)> = if VERSION_CODE != 0 {
        Some((
            ANDROID_MANIFEST_URL,
            Box::new(|b| parse_android_manifest(b, VERSION_CODE)),
        ))
    } else if let Some(platform) = platform_key() {
        Some((
            DESKTOP_MANIFEST_URL,
            Box::new(move |b| parse_desktop_manifest(b, platform, CURRENT_VERSION)),
        ))
    } else {
        None
    };
    let Some((url, parse)) = job else {
        return;
    };
    {
        let Ok(g) = STATE.lock() else { return };
        if !matches!(*g, State::Idle) {
            return;
        }
    }
    {
        let Ok(s) = SCHED.lock() else { return };
        if !check_due(Instant::now(), s.next_check) {
            return;
        }
    }
    if let Ok(mut g) = STATE.lock() {
        if !matches!(*g, State::Idle) {
            return;
        }
        *g = State::Checking;
    }
    std::thread::spawn(move || {
        let fetched = crate::radio::fetch(url);
        let reached = fetched.is_ok();
        let found = fetched.ok().and_then(|b| parse(&b));
        if let Ok(mut s) = SCHED.lock() {
            s.next_check = Some(Instant::now() + delay_after(reached));
            if let Some(u) = &found
                && !suppressed(s.dismissed_version.as_deref(), &u.version_name)
            {
                // a version never dismissed: forget the old one
                s.dismissed_version = None;
            }
        }
        let dismissed = SCHED
            .lock()
            .map(|s| s.dismissed_version.clone())
            .unwrap_or_default();
        if let Ok(mut g) = STATE.lock() {
            *g = match found {
                Some(u) if !suppressed(dismissed.as_deref(), &u.version_name) => {
                    State::Available(u)
                }
                _ => State::Idle,
            };
        }
    });
}

fn start_download(update: Update) {
    let prog = Arc::new(Progress::default());
    if let Ok(mut g) = STATE.lock() {
        *g = State::Downloading {
            update: update.clone(),
            prog: prog.clone(),
        };
    }
    std::thread::spawn(move || {
        let outcome = download_package(&update, &download_dir(), &prog, &open_stream);
        if let Ok(mut g) = STATE.lock() {
            // only land if nobody cancelled into another state
            if matches!(*g, State::Downloading { .. }) {
                *g = state_after_download(update, outcome);
            }
        }
    });
}

/// Whether the user clicked install and the app must now go
/// through its close flow (unsaved-song prompt first).
pub fn install_close_pending() -> bool {
    STATE
        .lock()
        .map(|g| matches!(*g, State::LaunchPending { .. }))
        .unwrap_or(false)
}

/// Re-checks the downloaded package on disk right before launch:
/// it sat in Downloads since the download-time verification, so
/// its size and SHA-256 must still match the manifest. A mismatch
/// deletes the file and refuses; no manifest hash refuses too
/// (the file stays for a manual install, never auto-launched).
fn reverify_before_launch(update: &Update, path: &Path) -> Result<(), String> {
    let Some(want) = update.sha256.as_deref() else {
        return Err(
            "o manifest não traz SHA-256; o instalador não será lançado \
             automaticamente / the manifest carries no SHA-256; the \
             installer will not be launched automatically"
                .to_string(),
        );
    };
    let len = std::fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let got_sha = hash_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Err(msg) = verify(Some(want), update.size, len, &got_sha) {
        let _ = std::fs::remove_file(path);
        return Err(msg);
    }
    Ok(())
}

/// Launches the pending installer (Windows setup.exe, Linux
/// universal .sh). Called by the close flow once closing is
/// allowed; on failure the prompt shows the error and the app
/// stays open. No pending install is a no-op `Ok`.
pub fn launch_pending_installer() -> Result<(), String> {
    let (update, path) = {
        let Ok(g) = STATE.lock() else {
            return Ok(());
        };
        match &*g {
            State::LaunchPending { update, path } => (update.clone(), path.clone()),
            _ => return Ok(()),
        }
    };
    // The file waited in Downloads since it was verified; check
    // it again so a swapped/tampered package never launches.
    match reverify_before_launch(&update, &path).and_then(|()| launch_installer(&path)) {
        Ok(()) => {
            dismiss(&update.version_name);
            Ok(())
        }
        Err(msg) => {
            if let Ok(mut g) = STATE.lock() {
                *g = State::Failed {
                    update,
                    msg: msg.clone(),
                };
            }
            Err(msg)
        }
    }
}

#[cfg(target_os = "linux")]
fn launch_installer(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .permissions();
    perms.set_mode(perms.mode() | 0o755);
    std::fs::set_permissions(path, perms).map_err(|e| format!("{}: {e}", path.display()))?;
    // the universal .sh extracts its AppImage and runs the new
    // version; this process closes right after spawning it
    std::process::Command::new(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(target_os = "windows")]
fn launch_installer(path: &Path) -> Result<(), String> {
    std::process::Command::new(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(target_os = "macos")]
fn launch_installer(path: &Path) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn launch_installer(path: &Path) -> Result<(), String> {
    Err(format!(
        "{}: installer launch is not supported on this platform",
        path.display()
    ))
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1_000_000.0
}

/// The update prompt, centered and contained like every secondary
/// window. Call it from the standalone and the Live PA frames
/// (never the plugin editor, never the web). `in_live_pa` only
/// changes the install wording: closing goes through the studio's
/// unsaved-song prompt, so Live PA asks the user to go back there.
pub fn update_ui(ctx: &egui::Context, in_live_pa: bool) {
    start_check();
    enum View {
        Available(Update),
        Downloading(Update, Arc<Progress>),
        Ready(Update, PathBuf, bool),
        LaunchPending(Update),
        Failed(Update, String),
    }
    let view = {
        let Ok(g) = STATE.lock() else { return };
        match &*g {
            State::Available(u) => View::Available(u.clone()),
            State::Downloading { update, prog } => View::Downloading(update.clone(), prog.clone()),
            State::Ready {
                update,
                path,
                verified,
            } => View::Ready(update.clone(), path.clone(), *verified),
            State::LaunchPending { update, .. } => View::LaunchPending(update.clone()),
            State::Failed { update, msg } => View::Failed(update.clone(), msg.clone()),
            State::Idle | State::Checking => return,
        }
    };
    if matches!(view, View::Downloading(..)) {
        ctx.request_repaint_after(Duration::from_millis(100));
    }
    let screen = ctx.content_rect();
    let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
    let android = VERSION_CODE != 0;
    let current = CURRENT_VERSION.split_whitespace().next().unwrap_or("");
    let mut open = true;
    // actions, applied after the window (never under the lock)
    let mut act: Option<&'static str> = None;
    let version = match &view {
        View::Available(u)
        | View::Downloading(u, _)
        | View::Ready(u, ..)
        | View::LaunchPending(u)
        | View::Failed(u, _) => u.version_name.clone(),
    };
    egui::Window::new(if pt {
        "Atualização disponível"
    } else {
        "Update available"
    })
    .open(&mut open)
    .collapsible(false)
    .resizable(false)
    .pivot(egui::Align2::CENTER_CENTER)
    .fixed_pos(screen.center())
    .constrain(true)
    .max_width((screen.width() - 16.0).max(200.0))
    .max_height((screen.height() - 16.0).max(200.0))
    .show(ctx, |ui| {
        ui.set_max_width((screen.width() - 40.0).clamp(200.0, 420.0));
        match &view {
            View::Available(update) => {
                ui.label(match (pt, android) {
                    (true, true) => format!(
                        "Nova versão {} do Reborn 338. Baixa e instala por cima, \
                         sem perder músicas nem ajustes.",
                        update.version_name
                    ),
                    (false, true) => format!(
                        "New Reborn 338 version {}. Downloads and installs over \
                         the current one, keeping songs and settings.",
                        update.version_name
                    ),
                    (true, false) => format!(
                        "Nova versão {} do Reborn 338 (a sua é {current}). \
                         \"Baixar agora\" baixa o pacote completo da sua \
                         plataforma dentro do app e confere a integridade; \
                         instalar é outro clique. Músicas e ajustes ficam.",
                        update.version_name
                    ),
                    (false, false) => format!(
                        "New Reborn 338 version {} (yours is {current}). \
                         \"Download now\" downloads your platform's complete \
                         package inside the app and verifies it; installing \
                         is a separate click. Songs and settings stay.",
                        update.version_name
                    ),
                });
                let notes = if pt {
                    &update.notes_pt
                } else {
                    &update.notes_en
                };
                if !notes.is_empty() {
                    ui.label(notes);
                }
                ui.horizontal_wrapped(|ui| {
                    let label = match (pt, android) {
                        (true, true) => "Atualizar agora",
                        (false, true) => "Update now",
                        (true, false) => "Baixar agora",
                        (false, false) => "Download now",
                    };
                    if ui.button(label).clicked() {
                        act = Some("download");
                    }
                    if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                        act = Some("later");
                    }
                });
            }
            View::Downloading(update, prog) => {
                let got = prog.downloaded.load(Ordering::Relaxed);
                let total = prog.total.load(Ordering::Relaxed);
                ui.label(if pt {
                    format!(
                        "Baixando o pacote completo da versão {}…",
                        update.version_name
                    )
                } else {
                    format!(
                        "Downloading the complete version {} package…",
                        update.version_name
                    )
                });
                let text = if total > 0 {
                    format!("{:.1} / {:.1} MB", mb(got), mb(total))
                } else {
                    format!("{:.1} MB", mb(got))
                };
                match prog.fraction() {
                    Some(f) => {
                        ui.add(egui::ProgressBar::new(f).text(text).animate(true));
                    }
                    None => {
                        ui.add(egui::ProgressBar::new(0.0).text(text).animate(true));
                    }
                }
                if ui.button(if pt { "Cancelar" } else { "Cancel" }).clicked() {
                    prog.cancel.store(true, Ordering::Relaxed);
                }
            }
            View::Ready(update, path, verified) => {
                if *verified {
                    ui.label(if pt {
                        format!(
                            "Versão {} baixada e conferida (SHA-256) em {}.",
                            update.version_name,
                            path.display()
                        )
                    } else {
                        format!(
                            "Version {} downloaded and verified (SHA-256) at {}.",
                            update.version_name,
                            path.display()
                        )
                    });
                    ui.horizontal_wrapped(|ui| {
                        let label = match (pt, std::env::consts::OS) {
                            (true, "macos") => "Abrir o instalador",
                            (false, "macos") => "Open the installer",
                            (true, _) => "Instalar e fechar o Reborn",
                            (false, _) => "Install and close Reborn",
                        };
                        if ui.button(label).clicked() {
                            act = Some("install");
                        }
                        if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                            act = Some("later");
                        }
                    });
                    if std::env::consts::OS != "macos" {
                        ui.label(if pt {
                            "Se a música tiver alterações não salvas, o app \
                             pergunta Salvar / Descartar / Cancelar antes de fechar."
                        } else {
                            "If the song has unsaved changes, the app asks \
                             Save / Discard / Cancel before closing."
                        });
                    }
                } else {
                    ui.label(if pt {
                        format!(
                            "Versão {} baixada em {}, mas o manifest não traz o \
                             SHA-256 dela, então o app não lança o instalador \
                             sozinho. Baixe pelo navegador e confira antes de instalar.",
                            update.version_name,
                            path.display()
                        )
                    } else {
                        format!(
                            "Version {} downloaded to {}, but the manifest carries \
                             no SHA-256 for it, so the app will not launch the \
                             installer itself. Download it in the browser and \
                             check it before installing.",
                            update.version_name,
                            path.display()
                        )
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button(if pt {
                                "Abrir no navegador"
                            } else {
                                "Open in browser"
                            })
                            .clicked()
                        {
                            act = Some("browser");
                        }
                        if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                            act = Some("later");
                        }
                    });
                }
            }
            View::LaunchPending(update) => {
                ui.label(match (pt, in_live_pa) {
                    (true, true) => format!(
                        "Instalador da versão {} pronto. Volte ao studio: lá o \
                         app pergunta pela música não salva, lança o instalador \
                         e fecha.",
                        update.version_name
                    ),
                    (false, true) => format!(
                        "Version {} installer ready. Go back to the studio: there \
                         the app asks about the unsaved song, launches the \
                         installer and closes.",
                        update.version_name
                    ),
                    (true, false) => format!(
                        "Lançando o instalador da versão {} e fechando o Reborn…",
                        update.version_name
                    ),
                    (false, false) => format!(
                        "Launching the version {} installer and closing Reborn…",
                        update.version_name
                    ),
                });
                if ui
                    .button(if pt {
                        "Cancelar instalação"
                    } else {
                        "Cancel install"
                    })
                    .clicked()
                {
                    act = Some("cancel-install");
                }
            }
            View::Failed(update, msg) => {
                ui.label(if pt {
                    format!(
                        "Não deu para baixar/instalar a versão {}: {msg}",
                        update.version_name
                    )
                } else {
                    format!(
                        "Could not download/install version {}: {msg}",
                        update.version_name
                    )
                });
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if pt { "Tentar de novo" } else { "Try again" })
                        .clicked()
                    {
                        act = Some("download");
                    }
                    if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                        act = Some("later");
                    }
                });
            }
        }
    });
    match act {
        Some("download") => {
            let update = match &view {
                View::Available(u) | View::Failed(u, _) => u.clone(),
                _ => return,
            };
            if android {
                // the APK side opens the URL; the system installer
                // confirms (see the module text for the pending
                // in-app APK download)
                let hook = OPEN_URL.lock().ok().and_then(|g| *g);
                match hook {
                    Some(f) => f(&update.url),
                    None => ctx.open_url(egui::OpenUrl::new_tab(&update.url)),
                }
                dismiss(&update.version_name);
            } else {
                start_download(update);
            }
        }
        Some("install") => {
            if let View::Ready(update, path, true) = &view {
                if std::env::consts::OS == "macos" {
                    // open the DMG; the app stays open for the drag.
                    // Re-verify first, like launch_pending_installer:
                    // the file waited in Downloads since the
                    // download-time check, so a swapped/tampered
                    // package is deleted and refused (State::Failed
                    // below) instead of opened.
                    match reverify_before_launch(update, path).and_then(|()| launch_installer(path))
                    {
                        Ok(()) => dismiss(&update.version_name),
                        Err(msg) => {
                            if let Ok(mut g) = STATE.lock() {
                                *g = State::Failed {
                                    update: update.clone(),
                                    msg,
                                };
                            }
                        }
                    }
                } else if let Ok(mut g) = STATE.lock() {
                    *g = State::LaunchPending {
                        update: update.clone(),
                        path: path.clone(),
                    };
                }
            }
        }
        Some("cancel-install") => {
            if let Ok(mut g) = STATE.lock() {
                let back = match &*g {
                    State::LaunchPending { update, path } => Some(State::Ready {
                        update: update.clone(),
                        path: path.clone(),
                        verified: true,
                    }),
                    _ => None,
                };
                if let Some(back) = back {
                    *g = back;
                }
            }
        }
        Some("browser") => {
            if let View::Ready(update, ..) = &view {
                ctx.open_url(egui::OpenUrl::new_tab(&update.url));
                dismiss(&update.version_name);
            }
        }
        Some("later") => dismiss(&version),
        _ => {
            // the window's X: same as Depois, except mid-download
            // (cancel there is its own button) and mid-install
            if !open
                && matches!(
                    view,
                    View::Available(..) | View::Ready(..) | View::Failed(..)
                )
            {
                dismiss(&version);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const MANIFEST: &str = r#"{
        "version": "2026.1216.0900",
        "tag": "v2026.1216.0900",
        "notes_pt": "notas em português",
        "notes_en": "notes in English",
        "platforms": {
            "macos-aarch64": {"url": "https://example.invalid/a-aarch64-apple-darwin.dmg"},
            "windows-x86_64": {"url": "https://example.invalid/a-x64-setup.exe"},
            "linux-x86_64": {"url": "https://example.invalid/a-x86_64.AppImage",
                "sha256": "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "size": 3}
        }
    }"#;

    fn test_update(url: &str, sha256: Option<String>, size: Option<u64>) -> Update {
        Update {
            version_name: "2026.1216.0900".into(),
            url: url.into(),
            notes_pt: String::new(),
            notes_en: String::new(),
            sha256,
            size,
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("orb-update-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn versions_parse_and_compare() {
        assert_eq!(parse_version("2026.1215.1200"), Some([2026, 1215, 1200]));
        assert_eq!(parse_version("v2026.1215.1200"), Some([2026, 1215, 1200]));
        // the build stamp carries the git hash after the number
        assert_eq!(
            parse_version("2026.1215.1200 (79eb81e)"),
            Some([2026, 1215, 1200])
        );
        assert_eq!(parse_version("2.0.2"), Some([2, 0, 2]));
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("2026.1215"), None);
        assert_eq!(parse_version("2026.1215.1200.1"), None);
        assert_eq!(parse_version("latest"), None);

        assert!(is_newer("2026.1216.0900", "2026.1215.2359 (abc)"));
        assert!(is_newer("2027.0101.0000", "2026.1231.2359"));
        assert!(!is_newer("2026.1215.1200", "2026.1215.1200 (abc)"));
        assert!(!is_newer("2026.1215.1159", "2026.1215.1200"));
        assert!(!is_newer("lixo", "2026.1215.1200"));
        assert!(!is_newer("2026.1216.0900", "lixo"));
    }

    #[test]
    fn desktop_manifest_picks_this_platform_only_when_newer() {
        let up = parse_desktop_manifest(MANIFEST.as_bytes(), "linux-x86_64", "2026.1215.1200 (x)")
            .unwrap();
        assert_eq!(up.version_name, "2026.1216.0900");
        assert!(up.url.ends_with("-x86_64.AppImage"));
        assert_eq!(up.notes_pt, "notas em português");
        assert_eq!(up.notes_en, "notes in English");
        // hash normalized to lowercase, size carried
        assert_eq!(
            up.sha256.as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert_eq!(up.size, Some(3));
        // each platform gets its own asset; no hash = unverified
        let mac =
            parse_desktop_manifest(MANIFEST.as_bytes(), "macos-aarch64", "2026.1215.1200").unwrap();
        assert!(mac.url.ends_with(".dmg"));
        assert_eq!(mac.sha256, None);
        assert_eq!(mac.size, None);
        assert!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "windows-x86_64", "2026.1215.1200")
                .unwrap()
                .url
                .ends_with("-setup.exe")
        );
        // a malformed hash is treated as absent, never trusted
        let bad = MANIFEST.replace(
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
            "xyz",
        );
        assert_eq!(
            parse_desktop_manifest(bad.as_bytes(), "linux-x86_64", "2026.1215.1200")
                .unwrap()
                .sha256,
            None
        );
        // same or older build: no prompt
        assert_eq!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "linux-x86_64", "2026.1216.0900"),
            None
        );
        assert_eq!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "linux-x86_64", "2026.1217.0000"),
            None
        );
        // a platform the manifest does not carry: no prompt
        assert_eq!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "linux-aarch64", "2026.1215.1200"),
            None
        );
        // broken manifests never prompt
        assert_eq!(
            parse_desktop_manifest(b"{}", "linux-x86_64", "2026.1215.1200"),
            None
        );
        assert_eq!(
            parse_desktop_manifest(b"not json", "linux-x86_64", "2026.1215.1200"),
            None
        );
        // a non-https download is refused
        let http = MANIFEST.replace("https://", "http://");
        assert_eq!(
            parse_desktop_manifest(http.as_bytes(), "linux-x86_64", "2026.1215.1200"),
            None
        );
    }

    #[test]
    fn android_manifest_still_compares_by_version_code() {
        let m = br#"{"versionCode": 8, "versionName": "2.0.3",
                     "apk": "https://example.invalid/reborn.apk", "notes": "n"}"#;
        let up = parse_android_manifest(m, 7).unwrap();
        assert_eq!(up.version_name, "2.0.3");
        assert!(up.url.ends_with(".apk"));
        assert_eq!(up.notes_pt, "n");
        assert_eq!(up.notes_en, "n");
        assert_eq!(up.sha256, None);
        assert_eq!(parse_android_manifest(m, 8), None);
        assert_eq!(parse_android_manifest(m, 9), None);
        assert_eq!(parse_android_manifest(b"{}", 7), None);
    }

    #[test]
    fn platform_key_matches_this_build() {
        // the keys scripts/update-manifest.sh writes
        let known = [
            "macos-aarch64",
            "macos-x86_64",
            "windows-x86_64",
            "windows-aarch64",
            "linux-x86_64",
            "linux-aarch64",
        ];
        if let Some(key) = platform_key() {
            assert!(known.contains(&key), "{key}");
            assert!(key.starts_with(std::env::consts::OS));
        }
        // the embedded stamp always parses (build.rs writes it)
        assert!(
            parse_version(CURRENT_VERSION).is_some(),
            "{CURRENT_VERSION}"
        );
    }

    #[test]
    fn schedule_rechecks_and_dismissed_version_stays_silent() {
        let now = Instant::now();
        assert!(check_due(now, None));
        assert!(check_due(now, Some(now)));
        assert!(!check_due(now, Some(now + RECHECK_EVERY)));
        assert_eq!(delay_after(true), RECHECK_EVERY);
        assert_eq!(delay_after(false), RETRY_AFTER_FAILURE);
        assert!(RETRY_AFTER_FAILURE < RECHECK_EVERY);
        // Depois silences that version only
        assert!(suppressed(Some("2026.1216.0900"), "2026.1216.0900"));
        assert!(!suppressed(Some("2026.1216.0900"), "2026.1217.0000"));
        assert!(!suppressed(None, "2026.1216.0900"));
    }

    #[test]
    fn download_streams_progress_and_verifies_hash() {
        let dir = temp_dir("ok");
        let body = b"abc".to_vec();
        let update = test_update(
            "https://example.invalid/pkg-universal-linux.sh",
            Some(sha256_hex(&body)),
            Some(3),
        );
        let prog = Progress::default();
        let open = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            Ok((Box::new(Cursor::new(body.clone())), Some(3)))
        };
        match download_package(&update, &dir, &prog, &open) {
            DownloadOutcome::Ready { path, verified } => {
                assert!(verified);
                assert_eq!(std::fs::read(&path).unwrap(), b"abc");
                assert!(path.ends_with("pkg-universal-linux.sh"));
            }
            _ => panic!("expected Ready"),
        }
        assert_eq!(prog.downloaded.load(Ordering::Relaxed), 3);
        assert_eq!(prog.fraction(), Some(1.0));
        // a second run reuses the verified file, no network
        let open_never = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            Err("must not be called".into())
        };
        assert!(matches!(
            download_package(&update, &dir, &Progress::default(), &open_never),
            DownloadOutcome::Ready { verified: true, .. }
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_hash_or_size_deletes_and_fails_without_retry() {
        let dir = temp_dir("hash");
        let calls = AtomicU64::new(0);
        let open = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok((Box::new(Cursor::new(b"abc".to_vec())), Some(3)))
        };
        let bad_hash = test_update(
            "https://example.invalid/pkg.sh",
            Some(sha256_hex(b"xyz")),
            Some(3),
        );
        match download_package(&bad_hash, &dir, &Progress::default(), &open) {
            DownloadOutcome::Failed(msg) => assert!(msg.contains("SHA-256"), "{msg}"),
            _ => panic!("expected Failed"),
        }
        assert_eq!(
            calls.load(Ordering::Relaxed),
            1,
            "hash mismatch never retries"
        );
        assert!(!dir.join("pkg.sh").exists());
        assert!(!dir.join("pkg.sh.part").exists());
        // size mismatch likewise
        let bad_size = test_update(
            "https://example.invalid/pkg.sh",
            Some(sha256_hex(b"abc")),
            Some(99),
        );
        assert!(matches!(
            download_package(&bad_size, &dir, &Progress::default(), &open),
            DownloadOutcome::Failed(_)
        ));
        assert!(!dir.join("pkg.sh").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_hash_downloads_unverified_and_never_auto_launches() {
        let dir = temp_dir("nohash");
        let update = test_update("https://example.invalid/pkg.dmg", None, None);
        let open = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            Ok((Box::new(Cursor::new(b"abc".to_vec())), None))
        };
        match download_package(&update, &dir, &Progress::default(), &open) {
            DownloadOutcome::Ready { verified, .. } => assert!(!verified),
            _ => panic!("expected Ready unverified"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_and_network_failure_retry_then_report() {
        let dir = temp_dir("cancel");
        let update = test_update("https://example.invalid/pkg.sh", None, None);
        // cancelled before the first chunk: no file left
        let prog = Progress::default();
        prog.cancel.store(true, Ordering::Relaxed);
        let open = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            Ok((Box::new(Cursor::new(vec![7u8; 200_000])), None))
        };
        assert!(matches!(
            download_package(&update, &dir, &prog, &open),
            DownloadOutcome::Cancelled
        ));
        assert!(!dir.join("pkg.sh").exists());
        assert!(!dir.join("pkg.sh.part").exists());
        // a reader that dies mid-stream is retried, then reported
        struct Dies;
        impl Read for Dies {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::ConnectionReset,
                    "boom",
                ))
            }
        }
        let calls = AtomicU64::new(0);
        let open_dies = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok((Box::new(Dies), None))
        };
        match download_package(&update, &dir, &Progress::default(), &open_dies) {
            DownloadOutcome::Failed(msg) => assert!(msg.contains("boom"), "{msg}"),
            _ => panic!("expected Failed"),
        }
        assert_eq!(calls.load(Ordering::Relaxed), 2, "one retry per URL");
        // state machine: cancel returns to the offer, failure keeps retry
        assert!(matches!(
            state_after_download(update.clone(), DownloadOutcome::Cancelled),
            State::Available(_)
        ));
        assert!(matches!(
            state_after_download(update, DownloadOutcome::Failed("x".into())),
            State::Failed { .. }
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_over_local_http_server() {
        use std::io::Read as _;
        let dir = temp_dir("http");
        let body = vec![42u8; 150_000];
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let served = body.clone();
        std::thread::spawn(move || {
            if let Ok((mut sock, _)) = listener.accept() {
                let mut req = [0u8; 1024];
                let _ = sock.read(&mut req);
                let _ = write!(
                    sock,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    served.len()
                );
                let _ = sock.write_all(&served);
            }
        });
        let update = test_update(
            &format!("http://{addr}/pkg-universal-linux.sh"),
            Some(sha256_hex(&body)),
            Some(body.len() as u64),
        );
        let prog = Progress::default();
        match download_package(&update, &dir, &prog, &open_stream) {
            DownloadOutcome::Ready { path, verified } => {
                assert!(verified);
                assert_eq!(std::fs::read(&path).unwrap(), body);
            }
            DownloadOutcome::Failed(msg) => panic!("download failed: {msg}"),
            DownloadOutcome::Cancelled => panic!("cancelled"),
        }
        assert_eq!(prog.fraction(), Some(1.0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stream_aborts_past_manifest_size_without_retry() {
        let dir = temp_dir("toolarge");
        // manifest says 3 bytes, the server streams 10: abort,
        // delete the partial, never retry the same URL
        let update = test_update(
            "https://example.invalid/pkg.sh",
            Some(sha256_hex(b"abc")),
            Some(3),
        );
        let calls = AtomicU64::new(0);
        let open = |_: &str| -> Result<(Box<dyn Read + Send>, Option<u64>), String> {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok((Box::new(Cursor::new(b"abcdefghij".to_vec())), Some(10)))
        };
        match download_package(&update, &dir, &Progress::default(), &open) {
            DownloadOutcome::Failed(msg) => assert!(msg.contains("3"), "{msg}"),
            _ => panic!("expected Failed"),
        }
        assert_eq!(calls.load(Ordering::Relaxed), 1, "oversize never retries");
        assert!(!dir.join("pkg.sh").exists());
        assert!(!dir.join("pkg.sh.part").exists());
        // exactly the manifest size still streams fine
        let part = dir.join("exact.part");
        let (got, _) = stream_to_file(
            Cursor::new(b"abc".to_vec()),
            &part,
            &Progress::default(),
            Some(3),
        )
        .ok()
        .expect("exact size streams");
        assert_eq!(got, 3);
        // and one byte past the cap aborts before writing the excess
        let part = dir.join("over.part");
        assert!(matches!(
            stream_to_file(
                Cursor::new(b"abcd".to_vec()),
                &part,
                &Progress::default(),
                Some(3),
            ),
            Err(StreamError::TooLarge(_))
        ));
        assert!(std::fs::metadata(&part).unwrap().len() <= 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn launch_reverify_refuses_tampered_package() {
        let dir = temp_dir("reverify");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pkg.sh");
        let update = test_update(
            "https://example.invalid/pkg.sh",
            Some(sha256_hex(b"abc")),
            Some(3),
        );
        // untouched package: re-verification passes, file stays
        std::fs::write(&path, b"abc").unwrap();
        assert!(reverify_before_launch(&update, &path).is_ok());
        assert!(path.exists());
        // same size, different bytes (swapped in Downloads):
        // refused and deleted, never launched
        std::fs::write(&path, b"xyz").unwrap();
        let err = reverify_before_launch(&update, &path).unwrap_err();
        assert!(err.contains("SHA-256"), "{err}");
        assert!(!path.exists(), "tampered package is deleted");
        // size drift is refused and deleted too
        std::fs::write(&path, b"abcd").unwrap();
        assert!(reverify_before_launch(&update, &path).is_err());
        assert!(!path.exists());
        // no manifest hash: refused, file kept for manual install
        let no_hash = test_update("https://example.invalid/pkg.sh", None, None);
        std::fs::write(&path, b"abc").unwrap();
        assert!(reverify_before_launch(&no_hash, &path).is_err());
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn package_file_name_is_plain() {
        assert_eq!(
            package_file_name("https://x/releases/download/v1/OpenRB-338-1-universal-setup.exe"),
            "OpenRB-338-1-universal-setup.exe"
        );
        assert_eq!(package_file_name("https://x/../../etc/passwd"), "passwd");
        assert_eq!(package_file_name("https://x/"), "reborn-338-update.bin");
        assert_eq!(package_file_name("https://x/pkg.sh?token=1"), "pkg.sh");
    }
}
