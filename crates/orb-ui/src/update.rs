//! Self-update (Elton, 15/12): once at startup the app checks a
//! manifest in the repo (jsDelivr first, raw GitHub fallback, via
//! `radio::fetch`); a newer version shows a centered, contained
//! prompt (PT/EN by device language) whose button opens the
//! download. Nothing installs silently.
//!
//! - Android: `android/update.json`, compared by `versionCode`
//!   (stamped by android/build-native-apk.sh); the button opens the
//!   APK and the system installer confirms — the signing key is the
//!   same for every build, so it installs over the old one.
//! - Desktop standalone + Live PA (macOS/Windows/Linux):
//!   `update.json` at the repo root, compared by the build version
//!   stamp (`YYYY.MMDD.HHMM`, scripts/version.sh, embedded by
//!   build.rs as `ORB_UI_VERSION`); the button opens this
//!   platform's release asset (Mac DMG, Windows setup.exe, Linux
//!   AppImage). `scripts/update-manifest.sh` regenerates the
//!   manifest for a release tag.
//! - Web: no prompt (always the served build; this module is not
//!   compiled for wasm32). Plugin: the caller never shows it.

use std::sync::Mutex;

use egui;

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
}

fn notes_of(v: &serde_json::Value) -> (String, String) {
    let get = |k: &str| {
        v.get(k)
            .and_then(|n| n.as_str())
            .unwrap_or("")
            .to_string()
    };
    let plain = get("notes");
    let pt = get("notes_pt");
    let en = get("notes_en");
    (
        if pt.is_empty() { plain.clone() } else { pt },
        if en.is_empty() { plain } else { en },
    )
}

/// The desktop manifest: `{version, tag, notes, platforms:
/// {<platform_key>: {url}}}`. `Some` only when the version is
/// newer than `current` and this platform has a download URL.
fn parse_desktop_manifest(bytes: &[u8], platform: &str, current: &str) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let version = v.get("version")?.as_str()?;
    if !is_newer(version, current) {
        return None;
    }
    let url = v
        .get("platforms")?
        .get(platform)?
        .get("url")?
        .as_str()
        .filter(|u| u.starts_with("https://"))?;
    let (notes_pt, notes_en) = notes_of(&v);
    Some(Update {
        version_name: version.to_string(),
        url: url.to_string(),
        notes_pt,
        notes_en,
    })
}

/// The Android manifest: `{versionCode, versionName, apk, notes}`.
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
    })
}

enum State {
    Idle,
    Checking,
    Available(Update),
    Dismissed,
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
static OPEN_URL: Mutex<Option<fn(&str)>> = Mutex::new(None);

/// The native Android app registers how to open a URL (JNI ACTION_VIEW).
pub fn set_open_url_hook(f: fn(&str)) {
    if let Ok(mut g) = OPEN_URL.lock() {
        *g = Some(f);
    }
}

fn start_check() {
    // Android first (its own manifest/versionCode); desktop next.
    // Anywhere else (unknown platform) there is no check at all.
    type Parse = Box<dyn Fn(&[u8]) -> Option<Update> + Send>;
    let job: Option<(&str, Parse)> = if VERSION_CODE > 0 {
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
    let Ok(mut g) = STATE.lock() else { return };
    if !matches!(*g, State::Idle) {
        return;
    }
    *g = State::Checking;
    drop(g);
    std::thread::spawn(move || {
        let found = crate::radio::fetch(url).ok().and_then(|b| parse(&b));
        if let Ok(mut g) = STATE.lock() {
            *g = match found {
                Some(u) => State::Available(u),
                None => State::Dismissed,
            };
        }
    });
}

/// The update prompt, centered and contained like every secondary
/// window. Call it from the standalone and the Live PA frames
/// (never the plugin editor, never the web).
pub fn update_ui(ctx: &egui::Context) {
    start_check();
    let update = {
        let Ok(g) = STATE.lock() else { return };
        match &*g {
            State::Available(u) => u.clone(),
            _ => return,
        }
    };
    let screen = ctx.content_rect();
    let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
    let android = VERSION_CODE > 0;
    let current = CURRENT_VERSION.split_whitespace().next().unwrap_or("");
    let mut open = true;
    let mut act: Option<bool> = None; // Some(true) = update now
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
                "Nova versão {} do Reborn 338 (a sua é {current}). O botão \
                 abre o download do instalador da sua plataforma; músicas \
                 e ajustes ficam.",
                update.version_name
            ),
            (false, false) => format!(
                "New Reborn 338 version {} (yours is {current}). The button \
                 opens your platform's installer download; songs and \
                 settings stay.",
                update.version_name
            ),
        });
        let notes = if pt { &update.notes_pt } else { &update.notes_en };
        if !notes.is_empty() {
            ui.label(notes);
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if pt { "Atualizar agora" } else { "Update now" })
                .clicked()
            {
                act = Some(true);
            }
            if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                act = Some(false);
            }
        });
    });
    if let Some(now) = act {
        if now {
            // Android's JNI hook when registered; the desktop
            // (eframe) opens the browser itself.
            let hook = OPEN_URL.lock().ok().and_then(|g| *g);
            match hook {
                Some(f) => f(&update.url),
                None => ctx.open_url(egui::OpenUrl::new_tab(&update.url)),
            }
        }
        if let Ok(mut g) = STATE.lock() {
            *g = State::Dismissed;
        }
    } else if !open && let Ok(mut g) = STATE.lock() {
        *g = State::Dismissed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"{
        "version": "2026.1216.0900",
        "tag": "v2026.1216.0900",
        "notes_pt": "notas em português",
        "notes_en": "notes in English",
        "platforms": {
            "macos-aarch64": {"url": "https://example.invalid/a-aarch64-apple-darwin.dmg"},
            "windows-x86_64": {"url": "https://example.invalid/a-x64-setup.exe"},
            "linux-x86_64": {"url": "https://example.invalid/a-x86_64.AppImage"}
        }
    }"#;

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
        let up =
            parse_desktop_manifest(MANIFEST.as_bytes(), "linux-x86_64", "2026.1215.1200 (x)")
                .unwrap();
        assert_eq!(up.version_name, "2026.1216.0900");
        assert!(up.url.ends_with("-x86_64.AppImage"));
        assert_eq!(up.notes_pt, "notas em português");
        assert_eq!(up.notes_en, "notes in English");
        // each platform gets its own asset
        assert!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "macos-aarch64", "2026.1215.1200")
                .unwrap()
                .url
                .ends_with(".dmg")
        );
        assert!(
            parse_desktop_manifest(MANIFEST.as_bytes(), "windows-x86_64", "2026.1215.1200")
                .unwrap()
                .url
                .ends_with("-setup.exe")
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
        assert!(parse_version(CURRENT_VERSION).is_some(), "{CURRENT_VERSION}");
    }
}
