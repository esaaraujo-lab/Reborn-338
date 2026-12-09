//! The library: crates and playlists (Mixxx P1), over the catalog.
//!
//! A crate is a named collection of songs (the user's own grouping — a
//! style, a night, a crate of promos); a playlist is an ordered set, the
//! plan of a set. Both hold catalog paths. The songs sort by BPM (the
//! `.rbs` BPM is known — no detection needed), by title, or by style.
//! The library lives in one JSON file next to the settings.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, CatalogSong};

/// How the library sorts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Sort {
    /// By BPM, then title.
    #[default]
    Bpm,
    Title,
    Style,
}

/// The library file: the crates and the playlists.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Library {
    /// Crates: name → the catalog paths in them.
    pub crates: BTreeMap<String, Vec<String>>,
    /// Playlists: name → the catalog paths, in play order.
    pub playlists: BTreeMap<String, Vec<String>>,
}

impl Library {
    /// Load the library file (`None` when there is none yet).
    pub fn load(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Save the library file.
    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| format!("the library: {e}"))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("the library: {e}"))?;
        }
        std::fs::write(path, text).map_err(|e| format!("the library: {e}"))
    }

    /// A crate's songs, resolved against the catalog, sorted.
    pub fn crate_songs<'a>(
        &self,
        catalog: &'a Catalog,
        name: &str,
        sort: Sort,
    ) -> Vec<&'a CatalogSong> {
        let paths = self.crates.get(name);
        let mut songs: Vec<&CatalogSong> = match paths {
            Some(paths) => paths
                .iter()
                .filter_map(|p| catalog.songs.iter().find(|s| &s.path == p))
                .collect(),
            None => Vec::new(),
        };
        sort_songs(&mut songs, sort);
        songs
    }

    /// A playlist's songs, in play order (the playlist IS the order).
    pub fn playlist_songs<'a>(&self, catalog: &'a Catalog, name: &str) -> Vec<&'a CatalogSong> {
        match self.playlists.get(name) {
            Some(paths) => paths
                .iter()
                .filter_map(|p| catalog.songs.iter().find(|s| &s.path == p))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Add a song to a crate (no duplicates).
    pub fn add_to_crate(&mut self, name: &str, path: &str) {
        let list = self.crates.entry(name.to_string()).or_default();
        if !list.iter().any(|p| p == path) {
            list.push(path.to_string());
        }
    }

    /// Remove a song from a crate.
    pub fn remove_from_crate(&mut self, name: &str, path: &str) {
        if let Some(list) = self.crates.get_mut(name) {
            list.retain(|p| p != path);
        }
    }

    /// Add a song to a playlist (no duplicates; the playlist IS the
    /// order, so it appends at the end).
    pub fn add_to_playlist(&mut self, name: &str, path: &str) {
        let list = self.playlists.entry(name.to_string()).or_default();
        if !list.iter().any(|p| p == path) {
            list.push(path.to_string());
        }
    }

    /// Remove a song from a playlist.
    pub fn remove_from_playlist(&mut self, name: &str, path: &str) {
        if let Some(list) = self.playlists.get_mut(name) {
            list.retain(|p| p != path);
        }
    }
}

/// Sort the songs: by BPM (unknown BPM last), then title; or by title;
/// or by style, then BPM.
pub fn sort_songs(songs: &mut Vec<&CatalogSong>, sort: Sort) {
    match sort {
        Sort::Bpm => songs.sort_by(|a, b| {
            a.bpm
                .unwrap_or(f32::MAX)
                .partial_cmp(&b.bpm.unwrap_or(f32::MAX))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.path.cmp(&b.path))
        }),
        Sort::Title => songs.sort_by(|a, b| {
            a.title
                .as_deref()
                .unwrap_or(&a.path)
                .cmp(b.title.as_deref().unwrap_or(&b.path))
        }),
        Sort::Style => songs.sort_by(|a, b| {
            a.style
                .as_deref()
                .unwrap_or("")
                .cmp(b.style.as_deref().unwrap_or(""))
                .then_with(|| {
                    a.bpm
                        .unwrap_or(f32::MAX)
                        .partial_cmp(&b.bpm.unwrap_or(f32::MAX))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        Catalog {
            songs: vec![
                CatalogSong {
                    path: "songs/a.rbs".into(),
                    url: "".into(),
                    title: Some("A".into()),
                    mod_name: None,
                    style: Some("hard techno".into()),
                    bpm: Some(160.0),
                },
                CatalogSong {
                    path: "songs/b.rbs".into(),
                    url: "".into(),
                    title: Some("B".into()),
                    mod_name: None,
                    style: Some("DnB".into()),
                    bpm: Some(174.0),
                },
                CatalogSong {
                    path: "songs/c.rbs".into(),
                    url: "".into(),
                    title: Some("C".into()),
                    mod_name: None,
                    style: Some("hard techno".into()),
                    bpm: Some(140.0),
                },
            ],
            mods: vec![],
        }
    }

    #[test]
    fn sort_by_bpm_puts_the_slowest_first() {
        let cat = catalog();
        let mut songs: Vec<&CatalogSong> = cat.songs.iter().collect();
        sort_songs(&mut songs, Sort::Bpm);
        assert_eq!(songs[0].path, "songs/c.rbs");
        assert_eq!(songs[1].path, "songs/a.rbs");
        assert_eq!(songs[2].path, "songs/b.rbs");
    }

    #[test]
    fn crates_hold_songs_without_duplicates() {
        let mut lib = Library::default();
        lib.add_to_crate("night", "songs/a.rbs");
        lib.add_to_crate("night", "songs/a.rbs");
        lib.add_to_crate("night", "songs/b.rbs");
        assert_eq!(lib.crates["night"].len(), 2);
        let cat = catalog();
        assert_eq!(lib.crate_songs(&cat, "night", Sort::Bpm).len(), 2);
    }

    #[test]
    fn playlists_keep_play_order_without_duplicates() {
        let mut lib = Library::default();
        lib.add_to_playlist("set", "songs/b.rbs");
        lib.add_to_playlist("set", "songs/a.rbs");
        lib.add_to_playlist("set", "songs/b.rbs");
        assert_eq!(lib.playlists["set"].len(), 2);
        let cat = catalog();
        let songs = lib.playlist_songs(&cat, "set");
        assert_eq!(songs[0].path, "songs/b.rbs");
        assert_eq!(songs[1].path, "songs/a.rbs");
        lib.remove_from_playlist("set", "songs/b.rbs");
        assert_eq!(lib.playlists["set"].len(), 1);
    }
}
