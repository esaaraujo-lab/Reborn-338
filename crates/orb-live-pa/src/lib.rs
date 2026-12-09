//! Live PA — the standalone two-deck DJ app (Elton, 09/12/2026): the DJ
//! mode leaves the main app and becomes its own app, desktop + web.
//!
//! It reuses the engine, it does not rewrite it: `orb-engine` renders the
//! songs, `orb-player` plays them live (one `Player` per deck, one cpal
//! stream, the second deck handed over through the `DjSlot`, mixed by
//! `DjMix`), `orb-cli` loads songs and mods, `rbs` parses the songs.
//!
//! What the old in-app DJ view taught this app (kept here as design, the
//! view itself is gone):
//! - Deck B's commands went into a `Link` backlog nobody ever flushed, so deck B loaded but never
//!   played and its pitch and SYNC did nothing. This app sends every command straight to the deck's
//!   `Player` — there is no intermediate backlog to forget.
//! - SYNC was a dead button twice over: the commands never arrived, and the drain re-sent the
//!   song's own tempo in the same frame. Here sync is a mechanism, never a button: a deck locks to
//!   the master tempo on load and follows it (MIDI clock on native), with double/half BPM.
//! - A failed mod download dropped the whole song. Here the song loads with the Standard kit and a
//!   visible warning, and the radio keeps going (Elton's order, 09/12 10:12).
//! - The waveform was a thin bar at load. Here the whole Wave is pre-computed at load (F7's
//!   `WavePrecompute`, ported to `wave.rs`).

pub mod app;
pub mod audio;
pub mod catalog;
pub mod deck;
pub mod library;
pub mod midi;
pub mod radio;
pub mod wave;
#[cfg(target_arch = "wasm32")]
pub mod web;
