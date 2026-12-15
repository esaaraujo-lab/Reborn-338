//! Device language for localized dialogs (Elton, 15/12): Portuguese
//! devices get Portuguese, English devices English, and every other
//! language falls back to English. Only dialogs that opt in use this;
//! the rest of the UI keeps its current wording.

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

/// The device's language now: Android publishes `Locale.getDefault()`
/// as `ORB_UI_LANGUAGE` at startup (orb-android), the web page reads
/// `navigator.language`, and desktop reads the usual locale variables.
/// `ORB_UI_LANGUAGE` also overrides everywhere (tests, support).
pub fn device_language() -> Language {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.navigator().language())
            .map_or(Language::English, |tag| language_of(&tag))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        for var in ["ORB_UI_LANGUAGE", "LC_ALL", "LANGUAGE", "LANG"] {
            if let Ok(tag) = std::env::var(var)
                && !tag.trim().is_empty()
            {
                // LANGUAGE is a colon-separated priority list
                return language_of(tag.split(':').next().unwrap_or_default());
            }
        }
        Language::English
    }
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
    }
}
