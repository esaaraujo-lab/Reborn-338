//! The 808/909 kit catalog (Elton, 14/12): the same kit bar as the 707,
//! on the two fixed drum machines. A drum kit is a mod: choosing one for
//! a machine plays that mod's half of the sample set on that machine
//! (`SampleSet::composed`), and the choice persists per machine in the
//! song's `RKIT` chunk (the GLOB mod name keeps referencing a mod for
//! stock ReBirth). The catalog is process-wide, like the 707 library:
//! "Standard ReBirth" first, then every mod the app knows — the local
//! Mods folder and the downloaded mods ([`publish_local`]), and the
//! GitHub collection index's recrypted mods ([`publish_index`], the
//! same index `mod_download` fetches; choosing one not installed
//! downloads it through that path, verified by SHA-256, cached in the
//! Reborn mods folder for offline use). Community kits stay out of
//! the picker (Elton, 20/12): the drum-kits index marks them
//! `listed: false`, the list shows only our kits (Black Tie/DnB/Hard
//! Drum & Bass/specials), the original mods and locally installed
//! ones — a song naming a community kit still resolves and
//! downloads it on demand, it just is not offered in the list. A mod's style (the index's
//! catalog style) and a Camelot code carried in its name show in the
//! list label; nothing is invented when the index has neither.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use orb_cli::mods::STANDARD;

/// The standard mods, by INFO name (Decide D-STD-1, DECIDED by Elton on
/// 2026-12-08: option A, the ten mods that cover the most songs of the
/// collection that do not use the built-in kit, about 44% of them, about
/// 38 MB in all; every one is in the `rb-mods` catalog and recrypted,
/// checked against the live index on 2026-12-08). The four CD mods are
/// among them under their catalog names (Pitch Black Edition 2.0 is
/// `PBE2.rbm`, Massen's MSM 2.0 is `MSM2.rbm`, Orbit 2.0 is `Orbit2.rbm`,
/// Metallicon+ is `Metallicon.rbm`); their short names are file names, not
/// INFO names, and are not in the catalog.
pub const STANDARD_MODS: [&str; 10] = [
    "Pitch Black Edition 2.0",
    "Massen's MSM 2.0",
    "Orbit 2.0",
    "AXIOM peace",
    "Trancer",
    "Nord Beat",
    "Millennium",
    "Regulation Issue",
    "Metallicon+",
    "Red Stripe - Drum & Bass",
];

/// One row of a drum kit bar's catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumKitEntry {
    /// The mod's INFO name (the kit's identity in the song), or
    /// "Standard ReBirth" for the built-in kit.
    pub name: String,
    /// The list label: name, then Camelot and style when known and not
    /// already in the name.
    pub label: String,
    pub style: Option<String>,
    pub camelot: Option<String>,
}

/// A Camelot code (`1A`..`12B`) as a whole token of `name`, when the
/// mod's name carries one (the Camelot-organized mods). Never guessed:
/// a name without the token has no code.
pub fn camelot_of(name: &str) -> Option<String> {
    for token in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        let t = token.to_ascii_uppercase();
        let (digits, letter) = t.split_at(t.len().saturating_sub(1));
        if (letter == "A" || letter == "B")
            && digits.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))
            && digits.len() == t.len() - 1
            && !digits.starts_with('0')
        {
            return Some(t);
        }
    }
    None
}

fn entry(name: &str, style: Option<String>) -> DrumKitEntry {
    let camelot = camelot_of(name);
    let mut label = name.to_string();
    for extra in [&camelot, &style].into_iter().flatten() {
        // whole words only: "Trancer" does not already say "Trance"
        let words = |s: &str| {
            let flat: String = s
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { ' ' })
                .collect();
            format!(
                " {} ",
                flat.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        };
        if !extra.is_empty() && !words(&label).contains(&words(extra)) {
            label.push_str(" · ");
            label.push_str(extra);
        }
    }
    DrumKitEntry {
        name: name.to_string(),
        label,
        style,
        camelot,
    }
}

/// Catálogo construído, chaveado pelas gerações (coleção, índice de
/// kits tratados).
type CachedCatalog = ((u64, u64), Arc<Vec<DrumKitEntry>>);

#[derive(Default)]
struct State {
    /// Mods from the GitHub collection index (name, style, in a
    /// subdirectory of the mods folder: those list last, Elton 15/12).
    index: Vec<(String, Option<String>, bool)>,
    /// Mods installed locally (Mods folder + downloaded), by INFO name.
    local: Vec<String>,
    /// Bumped by every publish; the built catalog is cached against it.
    /// Rebuilding 763 entries (dedup + labels) on every frame while the
    /// list is open froze the phone (Elton, 15/12).
    generation: u64,
    cached: Option<CachedCatalog>,
}

fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(State::default()))
}

/// The catalog now: Standard, then every known mod once (the index's
/// style wins), sorted by name like the Mods menu. The current kit of a
/// song whose mod is unknown to the catalog is added by the caller
/// ([`catalog_with`]) so the bar always shows what plays.
pub fn catalog() -> Arc<Vec<DrumKitEntry>> {
    // the mastering index carries `listed`: when it lands (or a new
    // one replaces it) the picker rebuilds without community kits
    let mastering = crate::drum_kit_mastering::generation();
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    if let Some((generation, cached)) = &s.cached
        && *generation == (s.generation, mastering)
    {
        return Arc::clone(cached);
    }
    let hidden: Vec<String> = s
        .index
        .iter()
        .map(|(name, _, _)| name)
        .filter(|name| {
            !STANDARD_MODS.iter().any(|m| m.eq_ignore_ascii_case(name))
                && crate::drum_kit_mastering::listed(name) == Some(false)
        })
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let built = Arc::new(catalog_from(&s.index, &s.local, &[], &hidden));
    s.cached = Some(((s.generation, mastering), Arc::clone(&built)));
    built
}

/// [`catalog`] plus `extra` names (the machines' current kits) when the
/// catalog does not know them yet.
pub fn catalog_with(extra: &[&str]) -> Arc<Vec<DrumKitEntry>> {
    let base = catalog();
    let missing: Vec<&str> = extra
        .iter()
        .copied()
        .filter(|name| !name.is_empty() && !base.iter().any(|e| e.name.eq_ignore_ascii_case(name)))
        .collect();
    if missing.is_empty() {
        return base;
    }
    let mut out = (*base).clone();
    for name in missing {
        if !out.iter().any(|e| e.name.eq_ignore_ascii_case(name)) {
            out.push(entry(name, None));
        }
    }
    out[1..].sort_by(|a, b| crate::menu::mod_name_order(&a.name, &b.name));
    Arc::new(out)
}

fn catalog_from(
    index: &[(String, Option<String>, bool)],
    local: &[String],
    extra: &[&str],
    // community kits (`listed: false`, lowercased): out of the picker,
    // still resolved on demand by the song that names one. Local and
    // extra (current) kits always list: original mods stay in the app.
    hidden: &[String],
) -> Vec<DrumKitEntry> {
    // (name, style, lists last: a subdirectory mod, Elton 15/12)
    let mut mods: Vec<(String, Option<String>, bool)> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut push = |name: &str, style: Option<String>, late: bool| {
        if name.is_empty() || name.eq_ignore_ascii_case(STANDARD) {
            return;
        }
        match seen.get(&name.to_lowercase()) {
            Some(&i) => {
                if mods[i].1.is_none() {
                    mods[i].1 = style;
                }
                // a top-level copy of the name lists in place
                mods[i].2 = mods[i].2 && late;
            }
            None => {
                seen.insert(name.to_lowercase(), mods.len());
                mods.push((name.to_string(), style, late));
            }
        }
    };
    for (name, style, late) in index {
        if hidden.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        push(name, style.clone(), *late);
    }
    for name in local {
        push(name, None, false);
    }
    for name in extra {
        push(name, None, false);
    }
    // the standard mods list even before the index lands, so the bar is
    // never just Standard on a fresh install
    for name in STANDARD_MODS {
        push(name, None, false);
    }
    // subdirectory mods at the end of the queue (Elton, 15/12)
    mods.sort_by(|a, b| {
        a.2.cmp(&b.2)
            .then_with(|| crate::menu::mod_name_order(&a.0, &b.0))
    });
    let mut out = vec![entry(STANDARD, None)];
    out.extend(mods.into_iter().map(|(n, s, _)| entry(&n, s)));
    out
}

/// The GitHub collection index landed: its recrypted mods join the
/// catalog (only a recrypted mod plays, docs/rbm.md 12.4). Called by
/// `mod_download` when the index is ready; the kits index itself is
/// not touched (the 707 library's index is a different file, owned by
/// its own front).
pub fn publish_index(index: &crate::collection::Index) {
    let mods: Vec<(String, Option<String>, bool)> = index
        .mods
        .iter()
        .filter(|m| m.recrypted)
        // the ReBirth 1.x mods stay out of the kit list (Elton, 15/12);
        // they still resolve for a song that names one
        .filter(|m| !m.file.name().starts_with("(1."))
        .filter_map(|m| {
            // in a subdirectory of the mods folder: lists last
            let rel = m
                .file
                .path
                .strip_prefix(&index.mods_dir)
                .and_then(|r| r.strip_prefix('/'))
                .unwrap_or(&m.file.path);
            let late = rel.contains('/');
            m.name.clone().map(|n| (n, m.style.clone(), late))
        })
        .collect();
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    s.index = mods;
    s.generation += 1;
    s.cached = None;
}

/// The locally installed mods (the Mods menu's list, refreshed by
/// `App::refresh_mods`): their INFO names join the catalog.
pub fn publish_local(names: Vec<String>) {
    let mut s = state().write().unwrap_or_else(|e| e.into_inner());
    s.local = names;
    s.generation += 1;
    s.cached = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camelot_only_when_the_name_carries_it() {
        assert_eq!(camelot_of("Hard Techno 8A Kit").as_deref(), Some("8A"));
        assert_eq!(camelot_of("DnB-12b").as_deref(), Some("12B"));
        assert_eq!(camelot_of("Pitch Black Edition 2.0"), None);
        assert_eq!(camelot_of("13A"), None);
        assert_eq!(camelot_of("08A"), None);
        assert_eq!(camelot_of("A"), None);
    }

    #[test]
    fn publish_local_after_catalog_appears_and_cache_is_reused() {
        // regression (APK 15/12): a local mod published after the first
        // catalog() never appeared, and the list rebuilt every frame
        let first = catalog();
        let again = catalog();
        assert!(Arc::ptr_eq(&first, &again), "cached catalog reused");
        publish_local(vec!["Mod Local Regressao 1512".to_string()]);
        let after = catalog();
        assert!(
            after.iter().any(|e| e.name == "Mod Local Regressao 1512"),
            "published local mod joins the catalog"
        );
        publish_local(Vec::new());
    }

    #[test]
    fn community_kits_out_of_picker_but_local_and_current_stay() {
        // Elton, 20/12: community kits are not offered in the list;
        // original/local mods and the song's current kit still list
        let index = vec![
            ("Black Tie - Nosso".to_string(), None, false),
            ("Kit Comunidade".to_string(), None, false),
        ];
        let local = vec!["Kit Comunidade".to_string()];
        let hidden = vec!["kit comunidade".to_string()];
        let cat = catalog_from(&index, &local, &[], &hidden);
        let names: Vec<&str> = cat.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"Black Tie - Nosso"));
        // installed locally: the original mod stays in the app
        assert!(names.contains(&"Kit Comunidade"));
        let cat = catalog_from(&index, &[], &["Kit Comunidade"], &hidden);
        assert!(cat.iter().any(|e| e.name == "Kit Comunidade"));
        let cat = catalog_from(&index, &[], &[], &hidden);
        assert!(!cat.iter().any(|e| e.name == "Kit Comunidade"));
    }

    #[test]
    fn catalog_is_standard_first_deduped_and_labelled() {
        let index = vec![
            (
                "Hard Techno 8A".to_string(),
                Some("Hard Techno".to_string()),
                false,
            ),
            ("Trancer".to_string(), Some("Trance".to_string()), false),
            ("Aaa Subdir".to_string(), None, true),
        ];
        let local = vec!["trancer".to_string(), "Meu Mod".to_string()];
        let cat = catalog_from(&index, &local, &["Kit da Música"], &[]);
        assert_eq!(cat[0].name, STANDARD);
        let names: Vec<&str> = cat.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"Meu Mod") && names.contains(&"Kit da Música"));
        assert_eq!(names.iter().filter(|n| **n == "Trancer").count(), 1);
        let ht = cat.iter().find(|e| e.name == "Hard Techno 8A").unwrap();
        assert_eq!(ht.camelot.as_deref(), Some("8A"));
        assert_eq!(ht.label, "Hard Techno 8A");
        let tr = cat.iter().find(|e| e.name == "Trancer").unwrap();
        assert_eq!(tr.label, "Trancer · Trance");
        // a subdirectory mod lists last, whatever its name
        assert_eq!(cat.last().unwrap().name, "Aaa Subdir");
    }
}
