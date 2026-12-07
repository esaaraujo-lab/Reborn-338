//! The DJ LIVE deck engines (spec `memory/dj-live-plano.md` §6, §P3): the
//! second deck's own engine, the enter/exit, the per-frame drain of
//! `pending_cmds`, and LOAD per deck.
//!
//! Deck A is the rack: its Link and Panel are the App's. Deck B is its own
//! Link + Panel + Audio (native) or worklet node (web), owned here. Only
//! performance state (pitch/sync/xfade) ever moves between the decks and
//! the rack — the rack's document is never touched: on enter, deck A copies
//! the rack's current song; on exit, the rack comes back untouched and the
//! decks are dropped.
//!
//! The native second deck rides the same stream as deck A: its Audio is
//! handed to the callback through the [`DjSlot`], never a blocking lock,
//! and comes back the same way on exit. A rebuilt stream brings a new slot,
//! and the deck is handed over again from the stored song. On the web the
//! second deck is a second worklet node on the same context
//! ([`WebOutput::dj_enter`]); a rebuild drops it with the old context, and
//! the frame re-enters DJ.

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use orb_engine::samples::SampleSet;
use orb_engine::song::{Song, TrackEvent};
use orb_engine::tables::Tables;
use orb_player::Command;
use orb_player::dj::DeckId;
#[cfg(target_arch = "wasm32")]
use orb_player::dj::DjMix;

use crate::dj::{Deck, DjEngineCmd, DjState};
use crate::link::Link;
use crate::model::Panel;

#[cfg(not(target_arch = "wasm32"))]
use orb_player::Audio;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::control::Controller;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::output::DjSlot;

/// How long a DJ exit (or a re-LOAD) waits for the callback to hand deck
/// B's engine back (native): after that the engine is gone with the dead
/// stream, and the exit finishes without it.
#[cfg(not(target_arch = "wasm32"))]
const TAKE_BACK_TIMEOUT: Duration = Duration::from_secs(2);

/// The deck tempo range (milli-BPM): the panel's own (`Transport::tempo_step`
/// clamps to it). A panel tempo outside it is not a knob move — it is a
/// stale or wrapped echo — and is never adopted as the deck's base tempo.
const TEMPO_MIN_MILLI: u32 = 20_000;
const TEMPO_MAX_MILLI: u32 = 500_000;

/// The tempo the drain sends for a deck (milli-BPM): at least the panel's
/// floor, at most 1000 BPM — wide enough for any real song, far below the
/// i32 wrap (~2.1M BPM) that froze a runaway deck at 0.
const SEND_MIN_MILLI: u32 = 20_000;
const SEND_MAX_MILLI: u32 = 1_000_000;

/// The base tempo (BPM) deck A adopts from the rack panel's tempo
/// (milli-BPM): a moved tempo knob — or a new song — is a new base tempo,
/// but the echo of the tempo the drain itself sent to the engine is not.
/// The engine's snapshot feeds the panel tempo back every frame, so
/// adopting the echo would feed the effective tempo (file BPM x pitch)
/// back as the file BPM and grow it by (1+pitch) every cycle — past 2M
/// BPM and, past the i32 wrap, into a 0-BPM freeze. `None` for an
/// unchanged tempo, the echo, a synced deck, or an out-of-range tempo.
fn adopt_panel_tempo(
    panel_tempo: i32,
    last_panel_tempo: i32,
    last_sent: u32,
    synced: bool,
) -> Option<f32> {
    if panel_tempo == last_panel_tempo || synced {
        return None;
    }
    if panel_tempo as u32 == last_sent {
        return None;
    }
    let t = panel_tempo as u32;
    if !(TEMPO_MIN_MILLI..=TEMPO_MAX_MILLI).contains(&t) {
        return None;
    }
    Some(panel_tempo as f32 / 1000.0)
}

/// The tempo (milli-BPM) the drain sends for a deck: the file BPM with the
/// pitch applied, clamped to the deck range. A file BPM outside the range
/// — 0, negative, NaN, or a runaway — can never freeze the engine at 0 or
/// run it past the range.
fn effective_tempo_milli(deck: &Deck) -> u32 {
    let effective = (deck.effective_bpm() * 1000.0).round().max(1.0) as u32;
    effective.clamp(SEND_MIN_MILLI, SEND_MAX_MILLI)
}

/// The DJ LIVE deck engines: deck B's own engine plus the frame that keeps
/// both decks' engines where their state says.
#[derive(Default)]
pub struct DjEngines {
    /// Deck B's link (`None` until a song is LOADed into deck B).
    link_b: Option<Link>,
    /// Deck B's panel: its rack in Modo Reborn, rebuilt by `Link::load`.
    panel_b: Panel,
    /// The deck B song, to rebuild the deck after a stream/context rebuild.
    song_b: Option<Song>,
    /// The deck B song's title (the deck's state carries it too).
    title_b: Option<String>,
    /// The deck B song's samples (its kit), for the rebuild.
    samples_b: Option<Arc<SampleSet>>,
    /// The tables deck B's player is built with (its own copy; the App's
    /// tables are not kept after the main link is built).
    tables: Option<Arc<Tables>>,
    /// The tempo last sent to each deck's engine (A, B): the pitch and the
    /// SYNC only send when the effective BPM changes.
    last_tempo: [u32; 2],
    /// The rack's tempo last seen: a moved tempo knob is the deck's new
    /// base tempo (the pitch fader stays the offset on top of it).
    last_panel_tempo: i32,
    /// The collection steps the frame queued (deck, direction): the App
    /// loads them (deck A into the rack, deck B through the fetch).
    loads: Vec<(DeckId, i32)>,
    /// The rack song deck A was copied from (its doc key): when the rack
    /// opens another song in DJ mode, deck A is re-copied.
    pub(crate) last_rack_key: Option<String>,
    /// A status message for the App to show (a refused load, a failed
    /// second node), taken with [`DjEngines::take_status`].
    status: Option<String>,
    /// Deck B's engine while the callback does not own it (native).
    #[cfg(not(target_arch = "wasm32"))]
    audio_b: Option<Audio>,
    /// The slot the deck was handed to (native): a new slot means a
    /// rebuilt stream, and the deck is handed over again.
    #[cfg(not(target_arch = "wasm32"))]
    slot: Option<Arc<DjSlot>>,
    /// The callback owns the deck B engine (native).
    #[cfg(not(target_arch = "wasm32"))]
    handed_over: bool,
    /// An exit (or a re-LOAD) asked for the engine back at this time
    /// (native): the frame collects it when the callback returns it.
    #[cfg(not(target_arch = "wasm32"))]
    take_back_since: Option<Instant>,
    /// The web second node is up (web): a rebuild drops it, and the frame
    /// re-enters DJ.
    #[cfg(target_arch = "wasm32")]
    web_up: bool,
    /// The mix last pushed to the web graph (web): the gains only move
    /// when it changes.
    #[cfg(target_arch = "wasm32")]
    last_mix: DjMix,
}

impl DjEngines {
    pub fn new() -> Self {
        Self::default()
    }

    /// Deck B's link, for the view (the Reborn rack) and the frame.
    pub fn link_b(&mut self) -> Option<&mut Link> {
        self.link_b.as_mut()
    }

    /// Deck B's panel: its rack in Modo Reborn.
    pub fn panel_b(&mut self) -> &mut Panel {
        &mut self.panel_b
    }

    /// Deck B's link and panel together (the view's input): two disjoint
    /// fields, so one call borrows both mutably.
    pub fn link_and_panel_b(&mut self) -> (Option<&mut Link>, &mut Panel) {
        (self.link_b.as_mut(), &mut self.panel_b)
    }

    /// Whether a song is loaded into deck B.
    pub fn has_deck_b(&self) -> bool {
        self.link_b.is_some()
    }

    /// Whether an exit's take-back is still in flight (native): the App
    /// keeps calling the frame until this is false.
    pub fn exiting(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.take_back_since.is_some();
        #[cfg(target_arch = "wasm32")]
        return false;
    }

    /// A status message for the App to show, if any.
    pub fn take_status(&mut self) -> Option<String> {
        self.status.take()
    }

    /// The collection steps the frame queued (deck, direction): the App
    /// loads them — deck A into the rack, deck B through the fetch.
    pub fn take_load_requests(&mut self) -> Vec<(DeckId, i32)> {
        std::mem::take(&mut self.loads)
    }

    /// The tables deck B's player is built with (made once).
    fn tables(&mut self) -> Arc<Tables> {
        self.tables
            .get_or_insert_with(|| Arc::new(Tables::new()))
            .clone()
    }

    /// Enter DJ mode (P3 §6): deck A copies the rack's current song
    /// (title/tempo/tracks); deck B starts empty. The rack's document is
    /// never touched.
    pub fn enter(
        &mut self,
        state: &mut DjState,
        title_a: &str,
        tempo_milli: i32,
        tracks: &[Vec<TrackEvent>; 9],
    ) {
        state.active = true;
        state.deck_a = Deck::live(DeckId::A, title_a.to_string(), tempo_milli, tracks);
        state.deck_b = Deck::empty(DeckId::B);
        // the crossfader opens centered, so both decks sound: hard left
        // would silence deck B even if it played.
        state.xfade = 0.5;
        self.link_b = None;
        self.panel_b = Panel::new();
        self.song_b = None;
        self.title_b = None;
        self.samples_b = None;
        self.last_tempo = [0, 0];
        self.last_panel_tempo = tempo_milli;
        self.loads.clear();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.audio_b = None;
            self.slot = None;
            self.handed_over = false;
            // a take-back in flight stays in flight: the frame still
            // collects the old engine (its slot is re-recorded there)
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.web_up = false;
        }
    }

    /// Exit DJ mode (P3 §6): the decks are dropped, the rack comes back
    /// untouched. The native engine comes back through the take-back (see
    /// [`DjEngines::exit_take_back`]); the web node is dropped at once.
    pub fn exit(&mut self, state: &mut DjState) {
        state.active = false;
        self.link_b = None;
        self.song_b = None;
        self.title_b = None;
        self.samples_b = None;
        self.loads.clear();
        self.last_rack_key = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.audio_b = None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::with_output(|o| o.dj_exit());
            self.web_up = false;
        }
    }

    /// Re-copy deck A from the rack's current song (P3): the title, tempo,
    /// bars and waveform are the new song's; the pitch, gain, cue and
    /// playing state stay — changing the song does not stop the deck. The
    /// sync does NOT stay: a new song is not synced until SYNC is pressed
    /// again. The tick restarts at the top (the snapshot corrects it).
    pub fn refresh_deck_a(
        &mut self,
        state: &mut DjState,
        title: String,
        tempo_milli: i32,
        tracks: &[Vec<TrackEvent>; 9],
        collection_path: Option<String>,
    ) {
        let old = &state.deck_a;
        let mut deck = Deck::live(DeckId::A, title, tempo_milli, tracks);
        deck.pitch = old.pitch;
        deck.gain = old.gain;
        deck.cue = old.cue;
        deck.playing = old.playing;
        deck.collection_path = collection_path;
        state.deck_a = deck;
        // a new song is a new engine tempo: the drain re-sends the
        // effective tempo instead of trusting the old song's (as
        // `load_deck_b` does for deck B).
        self.last_tempo[0] = 0;
    }

    /// Ask the callback for deck B's engine back (native, on exit): the
    /// frame collects it when the callback returns it a block later.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn exit_take_back(&mut self, slot: Option<Arc<DjSlot>>) {
        if !self.handed_over {
            return;
        }
        if let Some(slot) = slot.or_else(|| self.slot.clone()) {
            slot.request_take_back();
            self.take_back_since = Some(Instant::now());
            self.slot = Some(slot);
        } else {
            // no stream: the engine is gone with it already
            self.handed_over = false;
        }
    }

    /// The web second node (web, on enter): the deck B player connects
    /// through [`WebOutput::dj_transport`] once this is up.
    #[cfg(target_arch = "wasm32")]
    pub fn enter_web(&mut self, state: &DjState) -> Result<(), String> {
        crate::web::with_output(|o| o.dj_enter(&state.mix()))
            .ok_or_else(|| "DJ: no audio output".to_string())?
            .map_err(|e| format!("DJ: the second deck failed: {e:?}"))?;
        self.web_up = true;
        Ok(())
    }

    /// LOAD a song into deck B (native): a new Link + Audio, handed to the
    /// callback at once when a slot is live, else stashed until the frame
    /// hands it over. A re-LOAD asks the old engine back first; the new
    /// one goes over when it returns.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_deck_b(
        &mut self,
        song: Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        collection_path: Option<String>,
        state: &mut DjState,
        slot: Option<Arc<DjSlot>>,
    ) -> Result<(), String> {
        let tables = self.tables();
        let (mut link, audio) = Link::new(tables, samples.clone());
        link.load(&song, samples.clone(), &mut self.panel_b)
            .map_err(|_| "Deck B: the song was refused (node pool full)".to_string())?;
        if self.handed_over {
            if let Some(slot) = slot.clone().or_else(|| self.slot.clone()) {
                slot.request_take_back();
                self.take_back_since = Some(Instant::now());
                self.slot = Some(slot);
            } else {
                self.handed_over = false;
            }
        }
        let mut deck = Deck::loaded(DeckId::B, &song, title.clone());
        deck.collection_path = collection_path;
        state.deck_b = deck;
        self.link_b = Some(link);
        self.song_b = Some(song);
        self.title_b = Some(title);
        self.samples_b = samples;
        self.last_tempo[1] = 0;
        self.audio_b = Some(audio);
        Ok(())
    }

    /// LOAD a song into deck B (web): a new Link over the second node's
    /// transport; the worklet starts it as an empty song and `Link::load`
    /// sends the Load.
    #[cfg(target_arch = "wasm32")]
    pub fn load_deck_b(
        &mut self,
        song: Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        collection_path: Option<String>,
        state: &mut DjState,
    ) -> Result<(), String> {
        let transport = crate::web::with_output(|o| o.dj_transport())
            .flatten()
            .ok_or_else(|| "Deck B: the second deck has no output".to_string())?;
        let tables = self.tables();
        let mut link = crate::web::web_link(Box::new(transport), tables, samples.clone());
        link.load(&song, samples.clone(), &mut self.panel_b)
            .map_err(|_| "Deck B: the song was refused (node pool full)".to_string())?;
        let mut deck = Deck::loaded(DeckId::B, &song, title.clone());
        deck.collection_path = collection_path;
        state.deck_b = deck;
        self.link_b = Some(link);
        self.song_b = Some(song);
        self.title_b = Some(title);
        self.samples_b = samples;
        self.last_tempo[1] = 0;
        Ok(())
    }

    /// Rebuild deck B from the stored song (native): the old engine is
    /// gone with the old stream, so a fresh Link + Audio takes its place.
    #[cfg(not(target_arch = "wasm32"))]
    fn rebuild_deck_b(&mut self) -> Result<(), String> {
        let Some(song) = self.song_b.clone() else {
            return Ok(());
        };
        let tables = self.tables();
        let samples = self.samples_b.clone();
        let (mut link, audio) = Link::new(tables, samples.clone());
        link.load(&song, samples, &mut self.panel_b)
            .map_err(|_| "Deck B: the song was refused (node pool full)".to_string())?;
        self.link_b = Some(link);
        self.audio_b = Some(audio);
        self.handed_over = false;
        Ok(())
    }

    /// Rebuild deck B from the stored song (web): the old worklet is gone
    /// with the old context, so a fresh Link over the new node takes its
    /// place.
    #[cfg(target_arch = "wasm32")]
    fn rebuild_deck_b(&mut self) -> Result<(), String> {
        let Some(song) = self.song_b.clone() else {
            return Ok(());
        };
        let transport = crate::web::with_output(|o| o.dj_transport())
            .flatten()
            .ok_or_else(|| "Deck B: the second deck has no output".to_string())?;
        let tables = self.tables();
        let samples = self.samples_b.clone();
        let mut link = crate::web::web_link(Box::new(transport), tables, samples.clone());
        link.load(&song, samples, &mut self.panel_b)
            .map_err(|_| "Deck B: the song was refused (node pool full)".to_string())?;
        self.link_b = Some(link);
        Ok(())
    }

    /// The per-frame work (P3): the snapshots (tick/playing/peaks), the
    /// drain of `pending_cmds`, and the tempo the pitch and the SYNC own.
    /// Called from `App::show` every frame while DJ is active or an exit
    /// is in flight. Returns a status message for the App to show, if any.
    pub fn frame(
        &mut self,
        state: &mut DjState,
        mut link_a: Option<&mut Link>,
        tempo_a_milli: i32,
    ) -> Option<String> {
        if !state.active && !self.exiting() {
            return None;
        }
        // a moved tempo knob is deck A's new base tempo (the pitch fader
        // stays the offset on top of it); a synced deck follows the master.
        // The drain's own echo is never adopted (see `adopt_panel_tempo`):
        // it would feed the effective tempo back as the file BPM.
        if let Some(bpm) = adopt_panel_tempo(
            tempo_a_milli,
            self.last_panel_tempo,
            self.last_tempo[0],
            state.deck_a.synced,
        ) {
            state.deck_a.file_bpm = bpm;
        }
        self.last_panel_tempo = tempo_a_milli;
        let snap_a = link_a.as_mut().map(|l| *l.player().snapshot());
        let snap_b = self.link_b.as_mut().map(|l| *l.player().snapshot());
        let moved_a = drain(
            &mut state.deck_a,
            link_a,
            &mut self.last_tempo[0],
            &mut self.loads,
        );
        let moved_b = drain(
            &mut state.deck_b,
            self.link_b.as_mut(),
            &mut self.last_tempo[1],
            &mut self.loads,
        );
        if let Some(s) = snap_a {
            apply_snapshot(&mut state.deck_a, &s, moved_a);
        }
        if let Some(s) = snap_b {
            apply_snapshot(&mut state.deck_b, &s, moved_b);
        }
        self.take_status()
    }

    /// The native transport's frame (P3): the mix, the slot (a new one
    /// means a rebuilt stream), the hand-over and the take-back.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame_native(&mut self, state: &mut DjState, controller: Option<&mut Controller>) {
        let Some(c) = controller else {
            return;
        };
        // the mix, only when it changed (Controller::set_dj_mix dedups)
        c.set_dj_mix(state.mix());
        // the slot: a new one means a rebuilt stream — the deck is handed
        // over again from the stored song, and the mix is re-pushed
        let slot = c.dj_slot();
        let changed = match (&slot, &self.slot) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        };
        if changed {
            self.slot = slot.clone();
            if slot.is_some()
                && self.song_b.is_some()
                && let Err(e) = self.rebuild_deck_b()
            {
                self.status = Some(e);
            }
            if slot.is_some() {
                c.push_dj_mix();
            }
        }
        // the exit's (or a re-LOAD's) take-back: collect the old engine
        // when the callback returns it, then the new one goes over
        if let Some(since) = self.take_back_since {
            match &self.slot {
                Some(slot) => match slot.collect() {
                    Some(audio) => {
                        drop(audio);
                        self.take_back_since = None;
                        self.handed_over = false;
                    }
                    None if since.elapsed() > TAKE_BACK_TIMEOUT => {
                        self.take_back_since = None;
                        self.handed_over = false;
                    }
                    None => {}
                },
                None => {
                    self.take_back_since = None;
                    self.handed_over = false;
                }
            }
        }
        // hand the deck over when the callback does not own it yet
        if !self.handed_over
            && let Some(slot) = &self.slot
            && let Some(audio) = self.audio_b.take()
        {
            if let Some(displaced) = slot.give(audio) {
                drop(displaced);
            }
            self.handed_over = true;
        }
    }

    /// The web transport's frame (P3): the gains, and the re-enter after a
    /// rebuild dropped the second node with the old context.
    #[cfg(target_arch = "wasm32")]
    pub fn frame_web(&mut self, state: &mut DjState) {
        let mix = state.mix();
        if mix != self.last_mix {
            self.last_mix = mix;
            crate::web::with_output(|o| o.dj_set_gains(&mix));
        }
        if !state.active || !self.web_up {
            return;
        }
        let up = crate::web::with_output(|o| o.dj_active()).unwrap_or(false);
        if !up {
            match crate::web::with_output(|o| o.dj_enter(&mix)) {
                Some(Ok(())) => {
                    if let Err(e) = self.rebuild_deck_b() {
                        self.status = Some(e);
                    }
                }
                Some(Err(e)) => {
                    self.status = Some(format!("DJ: the second deck failed: {e:?}"));
                    self.web_up = false;
                }
                None => {}
            }
        }
    }
}

/// One deck's snapshot, read into its state: the engine's tick (unless a
/// position command went out this frame — the UI's tick is newer then),
/// the play state, and the block's peak into the waveform.
fn apply_snapshot(deck: &mut Deck, s: &orb_player::Snapshot, moved: bool) {
    deck.playing = s.playing;
    if !moved {
        deck.tick = s.tick.max(0) as u32;
    }
    let peak = s.master_peak[0].peak.max(s.master_peak[1].peak);
    deck.wave.push_peak(peak, deck.tick);
}

/// Drain one deck's `pending_cmds` into its engine, then send the effective
/// tempo when it changed (the pitch fader and the SYNC own the tempo).
/// Returns whether a position command went out this frame (the snapshot's
/// tick is stale then).
fn drain(
    deck: &mut Deck,
    mut link: Option<&mut Link>,
    last_tempo: &mut u32,
    loads: &mut Vec<(DeckId, i32)>,
) -> bool {
    let mut moved = false;
    let cmds: Vec<DjEngineCmd> = std::mem::take(&mut deck.pending_cmds);
    for cmd in cmds {
        match cmd {
            DjEngineCmd::Play => {
                if let Some(link) = link.as_mut() {
                    link.send([Command::Play]);
                }
            }
            DjEngineCmd::Stop => {
                if let Some(link) = link.as_mut() {
                    link.send([Command::Stop]);
                }
            }
            DjEngineCmd::Tempo(t) => {
                if let Some(link) = link.as_mut() {
                    link.send([Command::Tempo(t)]);
                    *last_tempo = t;
                }
            }
            DjEngineCmd::Locate(tick) => {
                if let Some(link) = link.as_mut() {
                    link.send([Command::Locate(tick)]);
                }
                moved = true;
            }
            DjEngineCmd::SetPosition(p) => {
                if let Some(link) = link.as_mut() {
                    link.send([Command::Position(p)]);
                }
                moved = true;
            }
            DjEngineCmd::LoadPrev => loads.push((deck.id, -1)),
            DjEngineCmd::LoadNext => loads.push((deck.id, 1)),
        }
    }
    // the pitch fader's effective BPM, when it changed (and when the deck
    // is not waiting on a SYNC's tempo, which already set it)
    let effective = effective_tempo_milli(deck);
    if effective != *last_tempo
        && let Some(link) = link.as_mut()
    {
        link.send([Command::Tempo(effective)]);
        *last_tempo = effective;
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_player::dj::DeckId;

    #[test]
    fn adopt_panel_tempo_takes_a_knob_move_not_the_drains_echo() {
        // a moved knob (184000 -> 190000, the sent tempo is still the old
        // one): adopted
        assert_eq!(
            adopt_panel_tempo(190_000, 184_000, 184_000, false),
            Some(190.0)
        );
        // the drain's own echo (the panel tempo is the tempo last sent):
        // not adopted, whatever the last panel tempo was
        assert_eq!(adopt_panel_tempo(184_000, 184_000, 184_000, false), None);
        assert_eq!(adopt_panel_tempo(190_000, 184_000, 190_000, false), None);
        // unchanged: not adopted
        assert_eq!(adopt_panel_tempo(184_000, 184_000, 0, false), None);
        // a synced deck follows the master, not the knob
        assert_eq!(adopt_panel_tempo(190_000, 184_000, 0, true), None);
        // out of range (a wrapped or stale echo): not adopted
        assert_eq!(adopt_panel_tempo(-5, 184_000, 0, false), None);
        assert_eq!(adopt_panel_tempo(2_000_000_000, 184_000, 0, false), None);
        assert_eq!(adopt_panel_tempo(0, 184_000, 0, false), None);
    }

    #[test]
    fn effective_tempo_milli_clamps_a_bad_file_bpm() {
        let mut deck = Deck::empty(DeckId::A);
        deck.file_bpm = 184.0;
        assert_eq!(effective_tempo_milli(&deck), 184_000);
        deck.pitch = 0.08;
        assert_eq!(effective_tempo_milli(&deck), 198_720);
        // 0, negative and NaN file BPMs can never freeze the engine at 0
        deck.file_bpm = 0.0;
        deck.pitch = 0.0;
        assert_eq!(effective_tempo_milli(&deck), 20_000);
        deck.file_bpm = -50.0;
        assert_eq!(effective_tempo_milli(&deck), 20_000);
        deck.file_bpm = f32::NAN;
        assert_eq!(effective_tempo_milli(&deck), 20_000);
        // a runaway file BPM stops at the send cap, below the i32 wrap
        deck.file_bpm = 2_000_000.0;
        assert_eq!(effective_tempo_milli(&deck), 1_000_000);
    }

    #[test]
    fn the_runaway_replayed_a_small_pitch_does_not_move_the_file_bpm() {
        // the 07/12 bug, replayed: a deck at 184 BPM with a hair of
        // positive pitch, the panel echoing the sent tempo back every
        // cycle — 10,000 cycles, the file BPM must stay put (the old
        // code fed the echo back and grew it by (1+pitch) a cycle,
        // past 2M BPM and into a 0-BPM freeze).
        let mut deck = Deck::empty(DeckId::A);
        deck.file_bpm = 184.0;
        deck.pitch = 0.004;
        let mut last_panel = 184_000i32;
        let mut last_sent = 0u32;
        let mut panel = 184_000i32;
        for _ in 0..10_000 {
            if let Some(bpm) = adopt_panel_tempo(panel, last_panel, last_sent, false) {
                deck.file_bpm = bpm;
            }
            last_panel = panel;
            let effective = effective_tempo_milli(&deck);
            if effective != last_sent {
                last_sent = effective;
            }
            panel = last_sent as i32;
            assert!((deck.file_bpm - 184.0).abs() < 0.01);
        }
        assert_eq!(last_sent, 184_736);
    }

    #[test]
    fn enter_centers_the_crossfader() {
        let mut engines = DjEngines::new();
        let mut state = DjState {
            xfade: 0.0,
            ..Default::default()
        };
        engines.enter(&mut state, "song", 184_000, &Default::default());
        assert!((state.xfade - 0.5).abs() < f32::EPSILON);
    }
}
