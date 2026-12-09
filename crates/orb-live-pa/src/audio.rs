//! The Live PA audio: one player per deck, one stream, the mix.
//!
//! The Deck B lesson from the old in-app DJ view is built into this
//! module's shape: every command goes STRAIGHT to the deck's `Player`
//! (`Player::send`, drained by the audio callback every call). There is
//! no intermediate backlog, no `Link`, nothing that can sit unflushed —
//! the view's bug was a `Link` backlog that only the main link's sync
//! ever flushed, so deck B loaded but never played and its pitch and
//! SYNC did nothing.
//!
//! Native: one cpal stream (`output::start`) runs deck A; deck B's `Audio`
//! is handed to the callback through the stream's `DjSlot` (`give`), and
//! the live mix travels through the same slot (`set_mix`), so both decks
//! render in the same callback block on one clock, no drift.
//!
//! Web: one `WebOutput` (the AudioContext + worklet) runs deck A through
//! its main transport; deck B gets the second node (`dj_transport`, after
//! `dj_enter`), and the mix travels as `dj_set_gains`.

use std::sync::Arc;

use orb_engine::samples::SampleSet;
use orb_engine::song::Song;
use orb_engine::tables::Tables;
use orb_player::{Command, Snapshot};
use rbm::standard::builtin_samples;

use crate::deck::{DeckId, LivePa};
use crate::wave::WavePrecompute;

/// The deck's player: the native `Player` on desktop, the worklet's
/// `remote::Player` on web. Both have the same command interface (`load`,
/// `send`, `snapshot`), so the frame below is shared.
#[cfg(not(target_arch = "wasm32"))]
pub type DeckPlayer = orb_player::Player;
#[cfg(target_arch = "wasm32")]
pub type DeckPlayer = orb_player::remote::Player;

/// The audio of both decks, and the stream/output they play through.
pub struct LivePaAudio {
    tables: Arc<Tables>,
    pub player_a: DeckPlayer,
    pub player_b: DeckPlayer,
    /// The tempo last sent to each deck's engine (to skip a resend).
    last_tempo: [u32; 2],
    /// The last snapshots (the radio reads the `loops` counter).
    last_snap: [Snapshot; 2],
    /// The pre-computes in flight (one per deck).
    pre_a: Option<WavePrecompute>,
    pre_b: Option<WavePrecompute>,
    #[cfg(not(target_arch = "wasm32"))]
    stream: Option<orb_player::output::Stream>,
    #[cfg(target_arch = "wasm32")]
    output: Option<orb_player::web::WebOutput>,
}

impl LivePaAudio {
    /// Build the two players on the built-in kit (no song yet). The
    /// stream/output starts lazily on the first user gesture (the web
    /// context stays suspended until one; the native stream starts here).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new() -> Result<Self, String> {
        let tables = Arc::new(Tables::new());
        let samples = Some(builtin_samples());
        let (player_a, audio_a) = orb_player::Player::new(tables.clone(), samples.clone());
        let stream =
            orb_player::output::start(audio_a).map_err(|e| format!("audio output: {e}"))?;
        let (player_b, audio_b) = orb_player::Player::new(tables.clone(), samples);
        stream.dj_slot().give(audio_b);
        Ok(Self {
            tables,
            player_a,
            player_b,
            last_tempo: [0, 0],
            last_snap: [Snapshot::default(), Snapshot::default()],
            pre_a: None,
            pre_b: None,
            stream: Some(stream),
        })
    }

    /// Build the two players on the built-in kit (web): the worklet's
    /// wasm module at `worklet_url` starts the output; deck A takes the
    /// main transport, deck B the second node once `dj_enter` runs.
    #[cfg(target_arch = "wasm32")]
    pub async fn new(worklet_url: &str) -> Result<Self, String> {
        let tables = Arc::new(Tables::new());
        let samples = Some(builtin_samples());
        let mut output = orb_player::web::WebOutput::start(worklet_url)
            .await
            .map_err(|e| format!("audio output: {e:?}"))?;
        output
            .dj_enter(&orb_player::dj::DjMix::default())
            .map_err(|e| format!("audio output: {e:?}"))?;
        let transport_a = output.transport();
        let player_a =
            orb_player::remote::Player::new(tables.clone(), samples.clone(), Box::new(transport_a));
        let transport_b = output
            .dj_transport()
            .ok_or_else(|| "the second deck has no output".to_string())?;
        let player_b =
            orb_player::remote::Player::new(tables.clone(), samples, Box::new(transport_b));
        Ok(Self {
            tables,
            player_a,
            player_b,
            last_tempo: [0, 0],
            last_snap: [Snapshot::default(), Snapshot::default()],
            pre_a: None,
            pre_b: None,
            output: Some(output),
        })
    }

    pub fn tables(&self) -> Arc<Tables> {
        self.tables.clone()
    }

    /// A deck's loop count from its last snapshot (the radio's end
    /// signal for looped songs).
    pub fn loops(&self, id: DeckId) -> u32 {
        self.last_snap[id.index()].loops
    }

    /// Load a song into a deck: the engine takes it (with its kit), the
    /// deck's state takes the song's tempo and bars, and the waveform
    /// pre-compute starts. A refused song (the node pool is full) leaves
    /// the deck as it was. The deck auto-syncs to the other one when it
    /// has a tempo to follow — the sync is automatic, never a button.
    pub fn load_deck(
        &mut self,
        state: &mut LivePa,
        id: DeckId,
        song: Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        catalog_path: Option<String>,
    ) -> Result<(), String> {
        let player = match id {
            DeckId::A => &mut self.player_a,
            DeckId::B => &mut self.player_b,
        };
        player
            .load(&song, samples.clone())
            .map_err(|e| format!("{title}: the song was refused ({e:?})"))?;
        let deck = crate::deck::Deck::loaded(id, &song, title);
        let total = deck.total_bars;
        let pre = WavePrecompute::new(self.tables.clone(), samples, &song, total);
        match id {
            DeckId::A => {
                state.deck_a = deck;
                self.pre_a = pre;
            }
            DeckId::B => {
                state.deck_b = deck;
                self.pre_b = pre;
            }
        }
        state.deck_mut(id).catalog_path = catalog_path;
        // the automatic sync: a deck locks to the other one on load, when
        // the other one has a song with a tempo to follow
        let other = id.other();
        if state.deck(other).is_loaded() && state.deck(other).effective_bpm() > 0.0 {
            state.sync_deck(id);
        }
        self.last_tempo[id.index()] = 0;
        Ok(())
    }

    /// Play or pause a deck (straight to the engine — no backlog).
    pub fn set_playing(&mut self, id: DeckId, playing: bool) {
        let player = match id {
            DeckId::A => &mut self.player_a,
            DeckId::B => &mut self.player_b,
        };
        let _ = player.send(if playing {
            Command::Play
        } else {
            Command::Stop
        });
    }

    /// Jump a deck to a tick (a hotcue, the overview seek, the sync's
    /// alignment): straight to the engine.
    pub fn locate(&mut self, id: DeckId, tick: u32) {
        let player = match id {
            DeckId::A => &mut self.player_a,
            DeckId::B => &mut self.player_b,
        };
        let _ = player.send(Command::Locate(tick));
    }

    /// The per-frame work: the snapshots (tick, playing, meters), the
    /// tempo the engines follow (the master tempo, the pitch offset, the
    /// MIDI clock), the mix, and a slice of each waveform pre-compute.
    pub fn frame(&mut self, state: &mut LivePa) {
        // a synced deck follows the master tempo (the MIDI clock owns the
        // master tempo on native); the pitch stays the offset on top
        state.follow_master();
        // the decks' tempos, when they changed
        for id in [DeckId::A, DeckId::B] {
            let deck = state.deck(id);
            let tempo = (deck.effective_bpm() * 1000.0).round().max(1.0) as u32;
            if tempo != self.last_tempo[id.index()] {
                let player = match id {
                    DeckId::A => &mut self.player_a,
                    DeckId::B => &mut self.player_b,
                };
                if player.send(Command::Tempo(tempo)).is_ok() {
                    self.last_tempo[id.index()] = tempo;
                }
            }
        }
        // the snapshots: the tick, the playing state, the meters
        let snap_a = *self.player_a.snapshot();
        let snap_b = *self.player_b.snapshot();
        self.last_snap = [snap_a, snap_b];
        apply_snapshot(&mut state.deck_a, &snap_a);
        apply_snapshot(&mut state.deck_b, &snap_b);
        // the mix (crossfader through its curve, gains, master)
        let mix = state.mix();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(s) = self.stream.as_ref() {
            s.dj_slot().set_mix(&mix);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(o) = self.output.as_mut() {
            o.dj_set_gains(&mix);
        }
        // a slice of each waveform pre-compute; a finished one drops, and
        // its stats land on the deck (the trim, the intro/outro)
        if let Some(mut pre) = self.pre_a.take() {
            if pre.step(&mut state.deck_a.wave) {
                let stats = pre.stats();
                state.deck_a.trim = stats.trim;
                state.deck_a.intro_end = stats.intro_end;
                state.deck_a.outro_start = stats.outro_start;
            } else {
                self.pre_a = Some(pre);
            }
        }
        if let Some(mut pre) = self.pre_b.take() {
            if pre.step(&mut state.deck_b.wave) {
                let stats = pre.stats();
                state.deck_b.trim = stats.trim;
                state.deck_b.intro_end = stats.intro_end;
                state.deck_b.outro_start = stats.outro_start;
            } else {
                self.pre_b = Some(pre);
            }
        }
        self.player_a.collect_garbage();
        self.player_b.collect_garbage();
    }
}

/// The snapshot's tick and playing state onto the deck, and the live peak
/// into the waveform's played column (the pre-compute's peaks are corrected
/// by `max()`, so the wave never goes backwards).
fn apply_snapshot(deck: &mut crate::deck::Deck, snap: &Snapshot) {
    deck.tick = snap.tick.max(0) as u32;
    deck.playing = snap.playing;
    // the master meter bytes (0..127) of this deck's own engine
    let peak = snap.master_meters.iter().max().copied().unwrap_or(0) as f32 / 127.0;
    deck.meter = peak;
    if snap.playing {
        deck.wave.push_peak(peak, deck.tick);
    }
}

impl DeckId {
    /// The index of a deck in the `last_tempo` pair (A 0, B 1).
    pub fn index(self) -> usize {
        match self {
            DeckId::A => 0,
            DeckId::B => 1,
        }
    }
}
