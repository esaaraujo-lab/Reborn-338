//! Live PA — the live performance app: two Reborn instances (each a
//! full rack, its own song/mod), MIDI Sync (MIDI clock), MIDI Learn and
//! a controller map. Not DJ mode: no decks, no crossfader, no radio.
//!
//! The two instances, their audio and the tempo/sync model live in
//! `orb-live-pa` as a library (`performance`, `deck`, `midi`, `bcd`,
//! `catalog`, `library`, `wave`); this crate is the app around them:
//! the window, the header, the transport, the Learn UI and the map.
//!
//! The web route (`/live/`) is Pages integration work, not this
//! crate's: `web::start_live` is the entry the page calls.

pub mod app;
pub mod learn;

#[cfg(target_arch = "wasm32")]
pub mod web;
