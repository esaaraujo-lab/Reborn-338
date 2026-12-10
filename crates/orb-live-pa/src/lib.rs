//! Live PA — the live performance library (Elton, 10/12/2026): two
//! Reborn instances side by side, each a full rack, synced by MIDI
//! Clock and driven by MIDI controllers and MIDI Learn.
//!
//! It reuses the engine, it does not rewrite it: `orb-engine` renders the
//! songs, `orb-player` plays them live (one `Player` per instance, one cpal
//! stream, the second instance handed over through the `DjSlot`, mixed at
//! a fixed center — both instances always audible, no crossfader),
//! `orb-cli` loads songs and mods, `rbs` parses the songs.
//!
//! The app itself is the separate `orb-live` crate (the `/live/` route).
//! This crate is its library: `performance` (the two instances, their
//! audio and the tempo/sync model), `deck` (the instance model),
//! `midi` (the MIDI Clock sync and the BCD map), `devices` (the
//! plug-and-play device library), `bcd` (the BCD focus, FX bank and
//! LEDs), `catalog` (the online song catalog), `wave` (the overview
//! waveform — a thin strip per instance, pre-computed at load), `playlist` (the
//! operator's playlist, saved as JSON), `rec` (the Rec engine: the mixed
//! output of both instances to a WAV file, native only).
//!
//! The old two-deck DJ app (`/live-pa/`) is gone (D-LIVE-1, Elton,
//! 10/12/2026: "Substitui o antigo pelo Live PA novo") — its route
//! redirects to `/live/`.
//!
//! What the old DJ app taught this library (kept here as design):
//! - Deck B's commands went into a `Link` backlog nobody ever flushed, so deck B loaded but never
//!   played and its pitch and SYNC did nothing. This library sends every command straight to the
//!   instance's `Player` — there is no intermediate backlog to forget. The
//!   `both_instances_render_sound` test proves both instances render sound.
//! - SYNC was a dead button twice over: the commands never arrived, and the drain re-sent the
//!   song's own tempo in the same frame. Here sync is a mechanism, never a button: an instance
//!   locks to the master tempo on load and follows it (MIDI clock on native), with double/half BPM.
//! - A failed mod download dropped the whole song. Here the song loads with the Standard kit and a
//!   visible warning (Elton's order, 09/12 10:12).
//! - The waveform was a thin bar at load. The whole Wave was pre-computed at load (F7's
//!   `WavePrecompute`, ported to `wave.rs`) — the Live PA draws it as a thin strip per instance
//!   (Elton 10/12: a thin wave per instance), stepped a slice per frame from `load_instance`.

pub mod bcd;
pub mod catalog;
pub mod deck;
pub mod devices;
pub mod midi;
pub mod performance;
pub mod playlist;
#[cfg(not(target_arch = "wasm32"))]
pub mod rec;
pub mod wave;
