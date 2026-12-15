//! Device language for localized dialogs (Elton, 15/12): Portuguese
//! devices get Portuguese, every other language English. One rule
//! for every app — standalone, Live PA, web, APK and the VST3
//! plugin editor all read it here. Only dialogs that opt in use
//! this; the rest of the UI keeps its current wording.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Portuguese,
    English,
}

/// The language of a locale tag (`pt-BR`, `en_US.UTF-8`, `fr-FR`, …):
/// Portuguese only for `pt`, English for `en` and for everything else.
pub fn language_of(tag: &str) -> Language {
    let primary = tag
        .trim()
        .split(['-', '_', '.', '@', ':'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if primary == "pt" {
        Language::Portuguese
    } else {
        Language::English
    }
}

/// The device's language, detected once and cached (menus ask
/// every frame): `ORB_UI_LANGUAGE` overrides everywhere (the
/// Android shell publishes `Locale.getDefault()` there at startup;
/// tests/support too), the web reads `navigator.language`, Linux
/// the locale variables, and macOS/Windows — where a GUI process
/// usually has no locale variables — the OS user locale.
pub fn device_language() -> Language {
    static CACHE: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    *CACHE.get_or_init(detect)
}

fn detect() -> Language {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(tag) = web_sys::window().and_then(|w| w.navigator().language()) {
            return language_of(&tag);
        }
        Language::English
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        for var in [
            "ORB_UI_LANGUAGE",
            "LC_ALL",
            "LC_MESSAGES",
            "LANGUAGE",
            "LANG",
        ] {
            if let Ok(tag) = std::env::var(var)
                && !tag.trim().is_empty()
            {
                // LANGUAGE is a colon-separated priority list
                return language_of(tag.split(':').next().unwrap_or_default());
            }
        }
        os_locale_tag().map_or(Language::English, |tag| language_of(&tag))
    }
}

/// The OS user locale tag where environment variables do not carry
/// it: Windows `GetUserDefaultLocaleName` (e.g. `pt-BR`), macOS
/// `AppleLocale` (e.g. `pt_BR`). Linux/Android rely on the
/// variables above (Android's shell sets `ORB_UI_LANGUAGE`).
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn os_locale_tag() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32;
    }
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..(n - 1) as usize]))
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn os_locale_tag() -> Option<String> {
    let out = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    let tag = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!tag.is_empty()).then_some(tag)
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "windows"),
    not(target_os = "macos")
))]
fn os_locale_tag() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portuguese_devices_get_portuguese_others_english() {
        assert_eq!(language_of("pt-BR"), Language::Portuguese);
        assert_eq!(language_of("pt_PT.UTF-8"), Language::Portuguese);
        assert_eq!(language_of("en-US"), Language::English);
        assert_eq!(language_of("fr-FR"), Language::English);
        assert_eq!(language_of("es"), Language::English);
        assert_eq!(language_of(""), Language::English);
        assert_eq!(language_of("C.UTF-8"), Language::English);
        // the tags each platform actually reports
        assert_eq!(language_of("pt"), Language::Portuguese);
        assert_eq!(language_of("PT-BR"), Language::Portuguese);
        assert_eq!(language_of("pt_BR"), Language::Portuguese); // macOS
        assert_eq!(language_of("pt-BR"), Language::Portuguese); // Windows
        assert_eq!(language_of("de-DE"), Language::English);
        assert_eq!(language_of("ja_JP.UTF-8"), Language::English);
        assert_eq!(language_of("  pt-PT  "), Language::Portuguese);
    }
}
