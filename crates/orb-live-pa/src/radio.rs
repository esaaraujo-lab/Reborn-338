//! The radio: continuous playback from the catalog (Mixxx's Auto DJ is
//! the P6 reference — the Auto Mix — and is NOT this: the radio loads the
//! next song into the deck that just ended and plays it; it does not take
//! the crossfader or mix the decks. The decks, the sync and the crossfader
//! below are the base the Auto Mix will build on).
//!
//! The pick is a draw without repetition from the source (a crate, a
//! playlist, a style, or the whole catalog): the deck never repeats a
//! song until the source is exhausted, then the draw reshuffles. The
//! Standard fallback lives in the load (`catalog::load_catalog_song`), so
//! a failed mod never stops the radio — the song plays with the Standard
//! kit and a warning (Elton, 09/12 10:12).

use crate::catalog::{Catalog, CatalogSong};

/// The radio's source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RadioSource {
    /// The whole catalog.
    #[default]
    Catalog,
    /// One style of the catalog (`None`: "Sem Estilo").
    Style(Option<String>),
    /// One crate of the library.
    Crate(String),
    /// One playlist of the library, in play order.
    Playlist(String),
}

/// The radio: the source, the draw order, and where the draw is.
#[derive(Clone, Debug, Default)]
pub struct Radio {
    pub source: RadioSource,
    /// The draw order (the catalog paths, shuffled, or the playlist's
    /// order): the deck plays through it without repeating.
    order: Vec<String>,
    /// The next pick's index in `order`.
    at: usize,
    /// The last song played (never picked twice in a row across a
    /// reshuffle).
    last: Option<String>,
}

impl Radio {
    pub fn new(source: RadioSource) -> Self {
        Self {
            source,
            order: Vec::new(),
            at: 0,
            last: None,
        }
    }

    /// The next song to play (`None`: the source is empty). The draw
    /// reshuffles when the order runs out, keeping the last song out of
    /// the first pick.
    pub fn next_song<'a>(
        &mut self,
        catalog: &'a Catalog,
        library: &crate::library::Library,
    ) -> Option<&'a CatalogSong> {
        if self.at >= self.order.len() {
            self.reshuffle(catalog, library);
        }
        let path = self.order.get(self.at)?;
        self.at += 1;
        let song = catalog.songs.iter().find(|s| &s.path == path)?;
        self.last = Some(song.path.clone());
        Some(song)
    }

    /// Build the draw order from the source.
    fn reshuffle(&mut self, catalog: &Catalog, library: &crate::library::Library) {
        let mut paths: Vec<String> = match &self.source {
            RadioSource::Catalog => catalog.songs.iter().map(|s| s.path.clone()).collect(),
            RadioSource::Style(style) => catalog
                .songs_of_style(style.as_deref())
                .iter()
                .map(|s| s.path.clone())
                .collect(),
            RadioSource::Crate(name) => library.crates.get(name).cloned().unwrap_or_default(),
            RadioSource::Playlist(name) => library.playlists.get(name).cloned().unwrap_or_default(),
        };
        match &self.source {
            // a playlist IS the order: no shuffle
            RadioSource::Playlist(_) => {}
            _ => {
                // a shuffled draw: the last song played stays out of the
                // first pick, so the reshuffle never repeats it at once
                shuffle(&mut paths);
                if let Some(last) = &self.last
                    && paths.len() > 1
                    && paths.first() == Some(last)
                {
                    let half = paths.len() / 2;
                    paths.swap(0, half);
                }
            }
        }
        self.order = paths;
        self.at = 0;
    }
}

/// A shuffle without an RNG dependency: a xorshift over the time, good
/// enough for a draw order (the radio is not a shuffle test).
fn shuffle(paths: &mut [String]) {
    let mut x = web_time::Instant::now().elapsed().as_nanos() as u64 | 1;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for i in (1..paths.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        paths.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        Catalog {
            songs: (0..5)
                .map(|i| CatalogSong {
                    path: format!("songs/{i}.rbs"),
                    url: String::new(),
                    title: None,
                    mod_name: None,
                    style: None,
                    bpm: Some(140.0),
                })
                .collect(),
            mods: vec![],
        }
    }

    #[test]
    fn radio_draws_without_repeating_until_exhausted() {
        let cat = catalog();
        let lib = crate::library::Library::default();
        let mut radio = Radio::new(RadioSource::Catalog);
        let mut seen = Vec::new();
        for _ in 0..5 {
            let s = radio.next_song(&cat, &lib).expect("a song");
            assert!(!seen.contains(&s.path), "repeated {}", s.path);
            seen.push(s.path.clone());
        }
        // the sixth pick reshuffles: a song again, but never the last one
        // twice in a row
        let sixth = radio.next_song(&cat, &lib).expect("a song");
        assert_ne!(sixth.path, *seen.last().unwrap());
    }
}
