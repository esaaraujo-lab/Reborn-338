//! The operator's playlist (Elton, 10/12/2026): the tracks he chose
//! beforehand for the show, saved as JSON (`playlist.json` in the app's
//! data folder), addable and editable before and during the show. "Next"
//! loads the next entry into the focused instance; the entries are catalog
//! songs (path + download URL + title + mod + style + BPM), so a playlist
//! loads even when the live index changed since it was saved.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::catalog::CatalogSong;

/// One playlist entry: a catalog song, with everything a load needs
/// (the download URL included, so the entry loads without the live
/// index).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaylistEntry {
    pub path: String,
    pub url: String,
    pub title: Option<String>,
    pub mod_name: Option<String>,
    pub style: Option<String>,
    pub bpm: Option<f32>,
}

impl PlaylistEntry {
    pub fn from_song(song: &CatalogSong) -> Self {
        Self {
            path: song.path.clone(),
            url: song.url.clone(),
            title: song.title.clone(),
            mod_name: song.mod_name.clone(),
            style: song.style.clone(),
            bpm: song.bpm,
        }
    }

    pub fn to_song(&self) -> CatalogSong {
        CatalogSong {
            path: self.path.clone(),
            url: self.url.clone(),
            title: self.title.clone(),
            mod_name: self.mod_name.clone(),
            style: self.style.clone(),
            bpm: self.bpm,
        }
    }

    /// The display name: the title, else the path.
    pub fn display(&self) -> String {
        self.title.clone().unwrap_or_else(|| self.path.clone())
    }
}

/// The playlist: the entries in play order and the current one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Playlist {
    pub entries: Vec<PlaylistEntry>,
    /// The current entry (`None`: nothing played yet).
    pub current: Option<usize>,
}

impl Playlist {
    /// Load the playlist file (`None` or unparsable: an empty playlist).
    /// Native only — the web has no file system, so the playlist
    /// starts empty there.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// The web has no file system: the playlist starts empty.
    #[cfg(target_arch = "wasm32")]
    pub fn load(_path: &Path) -> Self {
        Self::default()
    }

    /// Save the playlist file (the app calls this on every change).
    /// Native only — a no-op on the web.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| format!("playlist: {e}"))?;
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The web has no file system: saving is a no-op.
    #[cfg(target_arch = "wasm32")]
    pub fn save(&self, _path: &Path) -> Result<(), String> {
        Ok(())
    }

    /// Whether a next track exists (the BCD LED's "next ready"): any
    /// non-empty playlist has one — `next` wraps.
    pub fn has_next(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Add a catalog song to the end (a song may appear twice: the
    /// operator may want it as the opener and the closer).
    pub fn add(&mut self, song: &CatalogSong) {
        self.entries.push(PlaylistEntry::from_song(song));
    }

    /// Remove an entry; `current` follows the same entry.
    pub fn remove(&mut self, i: usize) {
        if i >= self.entries.len() {
            return;
        }
        self.entries.remove(i);
        self.current = match self.current {
            None => None,
            Some(_) if self.entries.is_empty() => None,
            Some(c) if c == i => Some(c.min(self.entries.len() - 1)),
            Some(c) if c > i => Some(c - 1),
            Some(c) => Some(c),
        };
    }

    /// Move an entry one step up; `current` follows the same entry.
    pub fn move_up(&mut self, i: usize) {
        if i > 0 && i < self.entries.len() {
            self.entries.swap(i - 1, i);
            self.current = self.current.map(|c| {
                if c == i {
                    i - 1
                } else if c == i - 1 {
                    i
                } else {
                    c
                }
            });
        }
    }

    /// Move an entry one step down; `current` follows the same entry.
    pub fn move_down(&mut self, i: usize) {
        if i + 1 < self.entries.len() {
            self.entries.swap(i, i + 1);
            self.current = self.current.map(|c| {
                if c == i {
                    i + 1
                } else if c == i + 1 {
                    i
                } else {
                    c
                }
            });
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.current = None;
    }

    /// The next song (wrapping): advances `current` and returns it.
    pub fn next_song(&mut self) -> Option<CatalogSong> {
        if self.entries.is_empty() {
            return None;
        }
        let n = match self.current {
            None => 0,
            Some(c) => (c + 1) % self.entries.len(),
        };
        self.current = Some(n);
        Some(self.entries[n].to_song())
    }

    /// The previous song (wrapping).
    pub fn prev_song(&mut self) -> Option<CatalogSong> {
        if self.entries.is_empty() {
            return None;
        }
        let n = match self.current {
            None => 0,
            Some(c) => (c + self.entries.len() - 1) % self.entries.len(),
        };
        self.current = Some(n);
        Some(self.entries[n].to_song())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(path: &str) -> CatalogSong {
        CatalogSong {
            path: path.into(),
            url: format!("https://example.invalid/{path}"),
            title: Some(path.into()),
            mod_name: None,
            style: None,
            bpm: Some(120.0),
        }
    }

    fn test_dir() -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("orb-live-pa-playlist-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    #[test]
    fn round_trips_through_json() {
        let dir = test_dir();
        let path = dir.join("playlist.json");
        let mut p = Playlist::default();
        p.add(&song("songs/a.rbs"));
        p.add(&song("songs/b.rbs"));
        p.next_song();
        p.save(&path).expect("save");
        let q = Playlist::load(&path);
        assert_eq!(q.entries, p.entries);
        assert_eq!(q.current, Some(0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn next_and_prev_wrap_and_remove_follows() {
        let mut p = Playlist::default();
        assert_eq!(p.next_song(), None);
        p.add(&song("songs/a.rbs"));
        p.add(&song("songs/b.rbs"));
        p.add(&song("songs/c.rbs"));
        assert_eq!(p.next_song().unwrap().path, "songs/a.rbs");
        assert_eq!(p.next_song().unwrap().path, "songs/b.rbs");
        assert_eq!(p.next_song().unwrap().path, "songs/c.rbs");
        assert_eq!(p.next_song().unwrap().path, "songs/a.rbs");
        assert_eq!(p.prev_song().unwrap().path, "songs/c.rbs");
        // remove the current entry (c): current follows b
        p.remove(2);
        assert_eq!(p.current, Some(1));
        assert_eq!(p.entries.len(), 2);
        // move the first entry down: b and a swap, current follows b
        p.move_down(0);
        assert_eq!(p.entries[0].path, "songs/b.rbs");
        assert_eq!(p.current, Some(0));
        p.move_up(0);
        assert_eq!(p.entries[0].path, "songs/b.rbs");
        p.clear();
        assert!(p.entries.is_empty());
        assert_eq!(p.current, None);
    }
}
