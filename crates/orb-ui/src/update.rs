//! APK auto-update (Elton, 15/12): on Android the app checks
//! `android/update.json` in the repo (jsDelivr first, raw GitHub
//! fallback, via `radio::fetch`) once at startup; a newer
//! `versionCode` shows a centered prompt whose button opens the APK
//! download (the system installer confirms; the signing key is the
//! same for every build, so it installs over the old one).

use std::sync::Mutex;

use egui;

/// This build's versionCode, stamped by android/build-native-apk.sh
/// from android/version.txt. 0 outside the APK build: no check.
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

const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/esaaraujo-lab/Reborn-338/apk-mobile-fullscreen/android/update.json";

#[derive(Clone)]
struct Update {
    version_name: String,
    apk_url: String,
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
    let Ok(mut g) = STATE.lock() else { return };
    if !matches!(*g, State::Idle) {
        return;
    }
    *g = State::Checking;
    drop(g);
    std::thread::spawn(|| {
        let found = crate::radio::fetch(MANIFEST_URL)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| {
                let code = v.get("versionCode")?.as_u64()? as u32;
                if code <= VERSION_CODE {
                    return None;
                }
                Some(Update {
                    version_name: v
                        .get("versionName")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string(),
                    apk_url: v.get("apk")?.as_str()?.to_string(),
                })
            });
        if let Ok(mut g) = STATE.lock() {
            *g = match found {
                Some(u) => State::Available(u),
                None => State::Dismissed,
            };
        }
    });
}

/// The update prompt, centered and contained like every secondary
/// window. Android only; elsewhere this is a no-op.
pub fn update_ui(ctx: &egui::Context) {
    if VERSION_CODE == 0 {
        return;
    }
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
    let mut open = true;
    let mut act: Option<bool> = None; // Some(true) = update now
    egui::Window::new(if pt { "Atualização disponível" } else { "Update available" })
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
            ui.label(if pt {
                format!(
                    "Nova versão {} do Reborn 338. Baixa e instala por cima, sem perder músicas nem ajustes.",
                    update.version_name
                )
            } else {
                format!(
                    "New Reborn 338 version {}. Downloads and installs over the current one, keeping songs and settings.",
                    update.version_name
                )
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(if pt { "Atualizar agora" } else { "Update now" }).clicked() {
                    act = Some(true);
                }
                if ui.button(if pt { "Depois" } else { "Later" }).clicked() {
                    act = Some(false);
                }
            });
        });
    if let Some(now) = act {
        if now && let Ok(g) = OPEN_URL.lock() && let Some(f) = *g {
            f(&update.apk_url);
        }
        if let Ok(mut g) = STATE.lock() {
            *g = State::Dismissed;
        }
    } else if !open && let Ok(mut g) = STATE.lock() {
        *g = State::Dismissed;
    }
}
