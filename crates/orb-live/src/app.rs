//! Live PA — the live performance app: two Reborn instances (each a
//! full rack, its own song/mod), MIDI Sync (a real external MIDI Clock),
//! MIDI Learn and a controller map. Not DJ mode: no decks, no crossfader
//! (the mix is fixed at center — both instances audible), no radio.
//! Each instance has its own song list (one click, with scroll), the
//! operator's playlist (saved as JSON), a thin wave strip per instance,
//! per-instance volume and EQ, pre-listen (split cue), Auto Mix, a Rec
//! engine with markers per track, keyboard shortcuts and a fullscreen
//! performance mode.
//!
//! The two instances, their audio and the tempo/sync model are
//! `orb-live-pa` as a library (`PerfMode`, `LivePa`); this file is the
//! window around them: the header, the transport, the song list (LOAD
//! from the online catalog), the Learn UI and the map.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{RichText, Ui};
use orb_live_pa::catalog::{Catalog, CatalogSong, LoadedSong, load_catalog_song};
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::deck::quantize;
use orb_live_pa::deck::{DeckId, LivePa};
use orb_live_pa::performance::PerfMode;
use orb_live_pa::playlist::Playlist;
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::rec::Recorder;
use orb_live_pa::wave::WAVE_COLS;
use orb_player::Command;
use rbm::standard::builtin_samples;

#[cfg(not(target_arch = "wasm32"))]
use crate::learn::{LearnUi, load_learn, save_learn};

/// The app's data folder: `$LIVE_DIR`, else `$HOME/.config/live` (else `%APPDATA%\live` on
/// Windows, where there is no HOME), else the current folder's `live`. (On web nothing
/// persists — the file system is the page's memory.)
fn data_dir() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("LIVE_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                // Windows has no HOME: the per-user folder is %APPDATA% (the main app's
                // settings live there too). Without this the map would land in a relative
                // `live/` folder next to the working directory — not writable from
                // Program Files, where the installer puts the app, so the learned map
                // and the catalog cache would fail to save there.
                if cfg!(windows) {
                    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("live"))
                } else {
                    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("live"))
                }
            })
            .unwrap_or_else(|| PathBuf::from("live"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from("live")
    }
}

struct LoadDone {
    deck: DeckId,
    song: CatalogSong,
    loaded: Result<LoadedSong, String>,
}

/// The performance deck id for a player's deck id (both are A/B).
/// Native only: the learned transport actions arrive from the MIDI input.
#[cfg(not(target_arch = "wasm32"))]
fn pa_id(id: orb_player::dj::DeckId) -> DeckId {
    match id {
        orb_player::dj::DeckId::A => DeckId::A,
        orb_player::dj::DeckId::B => DeckId::B,
    }
}

pub struct LiveApp {
    perf: PerfMode,
    state: LivePa,
    master_tempo_milli: i32,
    #[cfg(not(target_arch = "wasm32"))]
    midi: Option<orb_live_pa::midi::MidiIn>,
    #[cfg(not(target_arch = "wasm32"))]
    midi_out: Option<orb_live_pa::midi::MidiOut>,
    #[cfg(not(target_arch = "wasm32"))]
    leds: orb_live_pa::bcd::BcdLeds,
    catalog: Option<Catalog>,
    catalog_error: Option<String>,
    catalog_rx: Option<Receiver<Result<Catalog, String>>>,
    /// One load in flight per instance (the two lists load
    /// independently — one loading never blocks the other).
    loading: [bool; 2],
    load_tx: Sender<LoadDone>,
    load_rx: Receiver<LoadDone>,
    cache_dir: PathBuf,
    /// The operator's playlist (Elton 10/12), saved as JSON.
    playlist: Playlist,
    playlist_path: PathBuf,
    show_playlist: bool,
    /// The running take (native only — Rec is the native mix tap).
    #[cfg(not(target_arch = "wasm32"))]
    rec: Option<Recorder>,
    #[cfg(not(target_arch = "wasm32"))]
    recordings_dir: PathBuf,
    /// The fullscreen performance mode (Elton 10/12): big BPM and time,
    /// readable from afar; the racks hide in it.
    show_performance: bool,
    /// The fullscreen state last sent to the viewport (the command goes
    /// out only when it changes — sending Fullscreen(false) every frame
    /// would fight the user's own fullscreen).
    fullscreen_sent: bool,
    #[cfg(not(target_arch = "wasm32"))]
    learn: LearnUi,
    #[cfg(not(target_arch = "wasm32"))]
    learn_path: PathBuf,
    show_learn: bool,
    show_songs: bool,
    search: String,
    style_filter: Option<String>,
    status: Option<String>,
}

impl LiveApp {
    /// Create the app: the audio starts (native), the catalog fetches in
    /// the background, the learned map loads. On web the audio is set
    /// later (`enter_web`).
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // the UI paints no background of its own (eframe's `App::ui` doc:
        // the root Ui has none), and eframe follows the system theme — on
        // a light-mode system the text is dark over the page's dark
        // background, so the song names were invisible. Pin the dark
        // theme: light text on a dark background, on every device.
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        // `mut` only on native (the audio entry mutates them there)
        #[allow(unused_mut)]
        let mut perf = PerfMode::new();
        #[allow(unused_mut)]
        let mut status = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Err(e) = perf.enter(Some(builtin_samples())) {
                status = Some(e);
            }
        }
        let (load_tx, load_rx) = channel();
        let base = data_dir();
        let cache_dir = base.join("cache");
        // the operator's playlist: saved as JSON, loaded back (native
        // only — on the web it starts empty, see `Playlist::load`)
        let playlist_path = base.join("playlist.json");
        let playlist = Playlist::load(&playlist_path);
        // the catalog fetches in the background — the song list shows
        // once it lands (`drain_catalog`)
        let (catalog_tx, catalog_rx) = channel::<Result<Catalog, String>>();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let r = orb_live_pa::catalog::block_on(Catalog::fetch());
            let _ = catalog_tx.send(r);
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let r = Catalog::fetch().await;
            let _ = catalog_tx.send(r);
        });
        #[cfg(not(target_arch = "wasm32"))]
        let (midi, midi_out, leds, learn, learn_path) = {
            let learn_path = base.join("learn.json");
            let mut midi = orb_live_pa::midi::MidiIn::open_all();
            let mut router = orb_player::midi::MidiRouter::new();
            if let Some(map) = load_learn(&learn_path) {
                router.set_learned(map);
            }
            midi.router = Some(router);
            let mut out = orb_live_pa::midi::MidiOut::open_all();
            out.bcd_connect();
            (
                Some(midi),
                Some(out),
                orb_live_pa::bcd::BcdLeds::default(),
                LearnUi::new(),
                learn_path,
            )
        };
        Self {
            perf,
            state: LivePa::default(),
            master_tempo_milli: 120_000,
            #[cfg(not(target_arch = "wasm32"))]
            midi,
            #[cfg(not(target_arch = "wasm32"))]
            midi_out,
            #[cfg(not(target_arch = "wasm32"))]
            leds,
            catalog: None,
            catalog_error: None,
            catalog_rx: Some(catalog_rx),
            loading: [false; 2],
            load_tx,
            load_rx,
            cache_dir,
            playlist,
            playlist_path,
            show_playlist: false,
            #[cfg(not(target_arch = "wasm32"))]
            rec: None,
            #[cfg(not(target_arch = "wasm32"))]
            recordings_dir: base.join("recordings"),
            show_performance: false,
            fullscreen_sent: false,
            #[cfg(not(target_arch = "wasm32"))]
            learn,
            #[cfg(not(target_arch = "wasm32"))]
            learn_path,
            show_learn: false,
            show_songs: true,
            search: String::new(),
            style_filter: None,
            status,
        }
    }

    /// Enter the mode on the web: build the two links on the transports
    /// lent by the page's output, then adopt the output as this mode's
    /// audio.
    #[cfg(target_arch = "wasm32")]
    pub fn enter_web(
        &mut self,
        transport_a: Box<dyn orb_player::remote::Transport>,
        transport_b: Box<dyn orb_player::remote::Transport>,
        output: orb_player::web::WebOutput,
    ) -> Result<(), String> {
        self.perf
            .enter_web_transports(transport_a, transport_b, Some(builtin_samples()))?;
        self.perf.adopt_output(output);
        self.status = self
            .perf
            .enter_warning
            .take()
            .or_else(|| Some("Live PA: two Reborn instances".into()));
        Ok(())
    }

    /// Whether any audio is up (the performance audio).
    fn audio_up(&self) -> bool {
        self.perf.audio.is_some()
    }

    /// The catalog, when the background fetch landed.
    fn drain_catalog(&mut self) {
        if let Some(rx) = self.catalog_rx.take() {
            match rx.try_recv() {
                Ok(Ok(cat)) => self.catalog = Some(cat),
                Ok(Err(e)) => self.catalog_error = Some(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => self.catalog_rx = Some(rx),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.catalog_error = Some("the catalog fetch died".into())
                }
            }
        }
    }

    /// LOAD a catalog song into an instance: the download runs on a
    /// worker (native) or a local task (web); `drain_loads` hands it to
    /// the instance when it lands. One load per instance — the other
    /// instance keeps playing while one loads.
    fn load_song(&mut self, deck: DeckId, song: &CatalogSong) {
        if self.loading[deck.index()] || !self.audio_up() {
            return;
        }
        self.loading[deck.index()] = true;
        self.status = Some(format!("Loading {} ...", song.path));
        let tx = self.load_tx.clone();
        let song = song.clone();
        let catalog = self.catalog.clone().unwrap_or_default();
        let cache_dir = self.cache_dir.clone();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let loaded =
                orb_live_pa::catalog::block_on(load_catalog_song(&catalog, &song, &cache_dir));
            let _ = tx.send(LoadDone { deck, song, loaded });
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = load_catalog_song(&catalog, &song, &cache_dir).await;
            let _ = tx.send(LoadDone { deck, song, loaded });
        });
    }

    /// The finished loads: hand the song to the instance.
    fn drain_loads(&mut self) {
        while let Ok(done) = self.load_rx.try_recv() {
            self.loading[done.deck.index()] = false;
            match done.loaded {
                Ok(loaded) => {
                    let title = done
                        .song
                        .title
                        .clone()
                        .unwrap_or_else(|| done.song.path.clone());
                    let path = done.song.path.clone();
                    let warn = loaded.warning.clone();
                    let deck = done.deck;
                    match self.perf.load_instance(
                        &mut self.state,
                        deck,
                        loaded.song,
                        loaded.samples,
                        title,
                        Some(path),
                    ) {
                        Ok(()) => {
                            if deck == self.perf.master {
                                self.master_tempo_milli =
                                    (self.state.deck(deck).file_bpm * 1000.0).round() as i32;
                            }
                            self.status =
                                warn.or_else(|| Some(format!("Loaded {}", done.song.path)));
                        }
                        Err(e) => self.status = Some(e),
                    }
                }
                Err(e) => self.status = Some(e),
            }
        }
    }

    /// Play or pause an instance. A play-start marks the running take
    /// (Elton 10/12: Rec with markers per track — the marker lands at
    /// the take's current frame, and a repeat title adds nothing).
    /// An instance with no song stays stopped: Play on it would only
    /// render silence and look like no sound.
    fn set_perf_playing(&mut self, id: DeckId, playing: bool) {
        if playing && !self.state.deck(id).is_loaded() {
            return;
        }
        self.state.deck_mut(id).playing = playing;
        self.perf.instance(id).send(if playing {
            Command::Play
        } else {
            Command::Stop
        });
        #[cfg(not(target_arch = "wasm32"))]
        if playing
            && let Some(title) = self.state.deck(id).title.clone()
            && let Some(rec) = self.rec.as_ref()
        {
            rec.mark(&title);
        }
    }

    /// Save the playlist (native only — a no-op on the web).
    fn save_playlist(&mut self) {
        if let Err(e) = self.playlist.save(&self.playlist_path) {
            self.status = Some(e);
        }
    }

    /// The playlist's next/previous entry into the focused instance
    /// (Elton 10/12: the "next" of the playlist loads on the focused
    /// instance — by click, by key, or by MIDI Learn). The entries
    /// carry the full song, so they load even when the live index
    /// changed.
    fn step_playlist(&mut self, dir: i32) {
        let song = if dir > 0 {
            self.playlist.next_song()
        } else {
            self.playlist.prev_song()
        };
        let Some(song) = song else {
            self.status = Some("The playlist is empty".into());
            return;
        };
        let focus = self.perf.focus_instance;
        self.load_song(focus, &song);
        self.save_playlist();
    }

    /// Load one playlist entry into the focused instance (the panel's
    /// ▶ button): the entry becomes the current one.
    fn load_playlist_entry(&mut self, i: usize) {
        let Some(entry) = self.playlist.entries.get(i).cloned() else {
            return;
        };
        self.playlist.current = Some(i);
        let focus = self.perf.focus_instance;
        self.load_song(focus, &entry.to_song());
        self.save_playlist();
    }

    /// Start a take (native only): the mixed output of both instances
    /// to `recordings/live-pa-rec-NNN.wav`. The playing tracks mark
    /// the take's start.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_rec(&mut self) {
        let slot = self.perf.audio.as_ref().and_then(|a| a.slot());
        let Some(slot) = slot else {
            self.status = Some("Rec needs the audio up".into());
            return;
        };
        match Recorder::start(&self.recordings_dir, &slot) {
            Ok(rec) => {
                for id in [DeckId::A, DeckId::B] {
                    if self.state.deck(id).playing
                        && let Some(title) = self.state.deck(id).title.clone()
                    {
                        rec.mark(&title);
                    }
                }
                self.rec = Some(rec);
                self.status = Some("Recording…".into());
            }
            Err(e) => self.status = Some(e),
        }
    }

    /// Stop the take (native only): the stats land on the status line.
    #[cfg(not(target_arch = "wasm32"))]
    fn stop_rec(&mut self) {
        if let Some(rec) = self.rec.take() {
            let stats = rec.stop();
            self.status = Some(match stats.error {
                Some(e) => format!("Rec stopped with an error: {e}"),
                None => format!(
                    "Recorded {} — {} frames, {} clipped, {} dropped, {} tracks",
                    stats.path.display(),
                    stats.frames,
                    stats.clipped,
                    stats.dropped,
                    stats.marks
                ),
            });
        }
    }

    /// The collection step: the previous/next song into an instance.
    fn step_collection(&mut self, deck: DeckId, dir: i32) {
        let Some(cat) = self.catalog.clone() else {
            return;
        };
        if cat.songs.is_empty() {
            return;
        }
        let cur = self.state.deck(deck).catalog_path.clone();
        let idx = cur
            .as_ref()
            .and_then(|p| cat.songs.iter().position(|s| &s.path == p))
            .map(|i| i as i32)
            .unwrap_or(-1);
        let n = cat.songs.len() as i32;
        let next = (((idx + dir) % n) + n) % n;
        let song = cat.songs[next as usize].clone();
        self.load_song(deck, &song);
    }

    /// Nudge an instance by a beat (native only: the jog/nudge actions).
    #[cfg(not(target_arch = "wasm32"))]
    fn nudge(&mut self, id: DeckId, step: i8) {
        let deck = self.state.deck(id);
        let tick = (deck.tick as i32 + orb_live_pa::midi::MidiIn::nudge_ticks(step)).clamp(
            0,
            (deck.total_bars * orb_engine::song::TICKS_PER_BAR) as i32,
        ) as u32;
        self.perf.instance(id).send(Command::Locate(quantize(tick)));
        self.state.deck_mut(id).tick = quantize(tick);
    }

    /// Apply a MIDI controller action (native only): the BCD map drives
    /// the instances.
    #[cfg(not(target_arch = "wasm32"))]
    fn apply_midi_action(&mut self, a: orb_live_pa::midi::MidiAction) {
        use orb_live_pa::midi::MidiAction;
        match a {
            MidiAction::Play(id) => {
                let playing = !self.state.deck(id).playing;
                self.set_perf_playing(id, playing);
            }
            // the VOLUME fader: the instance's mix volume (the deck
            // gain — the engine's own master stays untouched)
            MidiAction::Gain(id, v) => {
                self.state.deck_mut(id).gain = v as f32 / 127.0;
            }
            // the CUE button: pre-listen the instance (split cue); a
            // second press un-cues, cueing one un-cues the other
            MidiAction::Cue(id) => {
                self.state.cue = if self.state.cue == Some(id) {
                    None
                } else {
                    Some(id)
                };
            }
            MidiAction::Nudge(id, step) => {
                self.nudge(id, step);
            }
            MidiAction::LoadPrev(id) | MidiAction::LoadNext(id) => {
                let dir = if matches!(a, MidiAction::LoadPrev(_)) {
                    -1
                } else {
                    1
                };
                self.step_collection(id, dir);
            }
            MidiAction::Sync(id) => {
                self.perf.resync(&mut self.state, id);
            }
            _ => {
                if let Some(s) =
                    self.perf
                        .apply_live(&mut self.state, &mut self.master_tempo_milli, a)
                {
                    self.status = Some(s);
                }
            }
        }
    }

    /// Apply a learned transport action (the router's `take_dj_actions`):
    /// a transport action of an instance. Buttons act on the press (value
    /// 64 and up); knobs take the value. The control names the player's
    /// deck id; the instances take the performance deck id (both A/B).
    /// Native only: the learned actions arrive from the MIDI input.
    #[cfg(not(target_arch = "wasm32"))]
    fn apply_learned_dj(&mut self, control: orb_player::dj::DjControl, value: u8) {
        use orb_player::dj::DjControl;
        let press = value >= 64;
        match control {
            DjControl::Play(id) => {
                let id = pa_id(id);
                if press {
                    let playing = !self.state.deck(id).playing;
                    self.set_perf_playing(id, playing);
                }
            }
            DjControl::Sync(id) => {
                let id = pa_id(id);
                if press {
                    self.perf.resync(&mut self.state, id);
                }
            }
            DjControl::Pitch(id) => {
                let id = pa_id(id);
                self.state.deck_mut(id).pitch = (value as f32 / 127.0 * 2.0 - 1.0) * 0.08;
            }
            DjControl::Gain(id) => {
                let id = pa_id(id);
                self.state.deck_mut(id).gain = value as f32 / 127.0;
            }
            DjControl::Cue(id) => {
                let id = pa_id(id);
                if press {
                    self.state.cue = if self.state.cue == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                }
            }
            // the playlist steps (Elton 10/12: MIDI Learn for the
            // playlist): no deck — they act on the focused instance
            DjControl::PlaylistNext => {
                if press {
                    self.step_playlist(1);
                }
            }
            DjControl::PlaylistPrev => {
                if press {
                    self.step_playlist(-1);
                }
            }
            // the per-instance EQ (Elton 10/12): the knob 0..127 maps
            // to 0..2, so 64 is about flat
            DjControl::EqLow(id) => {
                let id = pa_id(id);
                self.state.deck_mut(id).eq[0] = value as f32 / 127.0 * 2.0;
            }
            DjControl::EqMid(id) => {
                let id = pa_id(id);
                self.state.deck_mut(id).eq[1] = value as f32 / 127.0 * 2.0;
            }
            DjControl::EqHigh(id) => {
                let id = pa_id(id);
                self.state.deck_mut(id).eq[2] = value as f32 / 127.0 * 2.0;
            }
            DjControl::LoadPrev(id) => {
                let id = pa_id(id);
                if press {
                    self.step_collection(id, -1);
                }
            }
            DjControl::LoadNext(id) => {
                let id = pa_id(id);
                if press {
                    self.step_collection(id, 1);
                }
            }
            DjControl::Jog(id) => {
                let id = pa_id(id);
                let steps = match value {
                    65..=127 => 1,
                    1..=63 => -1,
                    _ => 0,
                };
                if steps != 0 {
                    self.nudge(id, steps);
                }
            }
            DjControl::NudgeBack(id) => {
                let id = pa_id(id);
                if press {
                    self.nudge(id, -1);
                }
            }
            DjControl::NudgeFwd(id) => {
                let id = pa_id(id);
                if press {
                    self.nudge(id, 1);
                }
            }
            // no crossfader in Live PA; Master is the header's
            // master gain
            DjControl::Xfade => {}
            DjControl::Master => {
                self.state.master = value as f32 / 127.0;
            }
        }
    }

    /// The instance's transport row: PLAY, LOAD, the focus, the title,
    /// the BPM, the bar/time, and a "synced" mark when the instance
    /// follows the master tempo. No SYNC button (the sync is a
    /// mechanism, never a button — the header has the one Re-sync);
    /// the prev/next song buttons live in the song list. Below the row:
    /// the volume slider, the EQ sliders (native only — the web graph
    /// has no filter stage), the CUE button and the thin wave strip.
    fn ui_transport(&mut self, ui: &mut Ui, id: DeckId) {
        let deck = self.state.deck(id);
        let title = deck.title.clone().unwrap_or_else(|| "— empty —".into());
        let playing = deck.playing;
        let loaded = deck.is_loaded();
        let effective = deck.effective_bpm();
        let (bar, total) = deck.bar();
        let (elapsed, remaining) = deck.times();
        let synced = deck.synced;
        let focus = self.perf.focus_instance == id;
        ui.horizontal(|ui| {
            let play_label = if playing { "❚❚" } else { "▶" };
            if ui
                .add_enabled(
                    loaded,
                    egui::Button::new(RichText::new(play_label).strong()),
                )
                .on_hover_text("Play / pause")
                .clicked()
            {
                self.set_perf_playing(id, !playing);
            }
            if ui
                .button("LOAD")
                .on_hover_text("Load a song from the catalog")
                .clicked()
            {
                self.show_songs = true;
            }
            if ui
                .selectable_label(focus, format!("Instance {}", id.name()))
                .on_hover_text("The focused instance: Learn and the shared controls act on it")
                .clicked()
            {
                self.perf.focus_instance = id;
            }
            ui.label(RichText::new(title).strong());
            ui.label(format!("{effective:.1} BPM"));
            ui.label(format!("bar {bar}/{total} · {elapsed} · -{remaining}"));
            if synced {
                ui.label("synced");
            }
        });
        ui.horizontal(|ui| {
            ui.label("Vol");
            let mut gain = self.state.deck(id).gain;
            if ui
                .add(egui::Slider::new(&mut gain, 0.0..=1.0).show_value(false))
                .on_hover_text("The instance's mix volume")
                .changed()
            {
                self.state.deck_mut(id).gain = gain;
            }
            // the 3-band EQ (native only — the web graph ignores the EQ)
            #[cfg(not(target_arch = "wasm32"))]
            {
                for (label, band) in [("Low", 0), ("Mid", 1), ("High", 2)] {
                    ui.label(label);
                    let mut eq = self.state.deck(id).eq[band];
                    if ui
                        .add(egui::Slider::new(&mut eq, 0.0..=2.0).show_value(false))
                        .on_hover_text(format!("{label} EQ: 0 cuts, 1 flat, 2 is +6 dB"))
                        .changed()
                    {
                        self.state.deck_mut(id).eq[band] = eq;
                    }
                }
            }
            // CUE: pre-listen the instance (split cue)
            let cued = self.state.cue == Some(id);
            if ui
                .selectable_label(cued, "CUE")
                .on_hover_text("Pre-listen this instance (split cue)")
                .clicked()
            {
                self.state.cue = if cued { None } else { Some(id) };
            }
            if self.loading[id.index()] {
                ui.label("Loading…");
            }
        });
        self.ui_wave(ui, id);
    }

    /// The thin wave strip (Elton 10/12): 96 columns, the played
    /// portion brighter, a white playhead line at the deck's tick.
    fn ui_wave(&self, ui: &mut Ui, id: DeckId) {
        let deck = self.state.deck(id);
        let wave = &deck.wave;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(0x1a, 0x1a, 0x1a));
        let played = wave.col_of(deck.tick);
        for c in 0..WAVE_COLS {
            let peak = wave.peak(c);
            if peak <= 0.0 {
                continue;
            }
            let x0 = rect.min.x + rect.width() * c as f32 / WAVE_COLS as f32;
            let x1 = rect.min.x + rect.width() * (c + 1) as f32 / WAVE_COLS as f32;
            let color = if c <= played {
                egui::Color32::from_rgb(0x4a, 0x9e, 0xff)
            } else {
                egui::Color32::from_rgb(0x55, 0x55, 0x55)
            };
            let h = peak.clamp(0.0, 1.0) * rect.height();
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x0, rect.center().y - h / 2.0),
                    egui::pos2(x1, rect.center().y + h / 2.0),
                ),
                0.0,
                color,
            );
        }
        let px = rect.min.x + rect.width() * played as f32 / WAVE_COLS as f32;
        painter.line_segment(
            [egui::pos2(px, rect.min.y), egui::pos2(px, rect.max.y)],
            egui::Stroke::new(1.0, egui::Color32::WHITE),
        );
    }

    /// The song list (LOAD from the online catalog): a search box, a
    /// style filter, and A/B buttons per song.
    fn ui_songs(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Songs");
            ui.text_edit_singleline(&mut self.search);
            if ui.button("✕").clicked() {
                self.show_songs = false;
            }
        });
        // prev/next song for the focused instance (the transport rows
        // have no ‹ › of their own)
        ui.horizontal(|ui| {
            let focus = self.perf.focus_instance;
            ui.label(format!("Focused: Instance {}", focus.name()));
            if ui.button("‹ Prev").on_hover_text("Previous song").clicked() {
                self.step_collection(focus, -1);
            }
            if ui.button("Next ›").on_hover_text("Next song").clicked() {
                self.step_collection(focus, 1);
            }
        });
        let Some(cat) = self.catalog.clone() else {
            ui.label(
                self.catalog_error
                    .clone()
                    .unwrap_or_else(|| "The catalog is loading ...".into()),
            );
            return;
        };
        let mut styles: Vec<String> = cat.songs.iter().filter_map(|s| s.style.clone()).collect();
        styles.sort();
        styles.dedup();
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.style_filter.is_none(), "All styles")
                .clicked()
            {
                self.style_filter = None;
            }
            for style in styles {
                let selected = self.style_filter.as_deref() == Some(&style);
                if ui.selectable_label(selected, &style).clicked() {
                    self.style_filter = if selected { None } else { Some(style) };
                }
            }
        });
        let search = self.search.to_lowercase();
        let mut songs: Vec<&CatalogSong> = cat
            .songs
            .iter()
            .filter(|s| {
                self.style_filter
                    .as_deref()
                    .map(|f| s.style.as_deref() == Some(f))
                    .unwrap_or(true)
            })
            .filter(|s| {
                search.is_empty()
                    || s.title
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&search)
                    || s.path.to_lowercase().contains(&search)
            })
            .collect();
        songs.sort_by_key(|s| s.title.clone().unwrap_or_else(|| s.path.clone()));
        songs.truncate(200);
        // one list per instance, side by side (Elton 10/12): a click
        // on the title loads into that instance, "+" adds to the
        // playlist — the two lists load independently
        ui.columns(2, |columns| {
            self.ui_song_column(&mut columns[0], DeckId::A, &songs);
            self.ui_song_column(&mut columns[1], DeckId::B, &songs);
        });
    }

    /// One instance's song list: click the title to load into that
    /// instance, "+" to add the song to the playlist.
    fn ui_song_column(&mut self, ui: &mut Ui, id: DeckId, songs: &[&CatalogSong]) {
        let now = self
            .state
            .deck(id)
            .title
            .clone()
            .unwrap_or_else(|| "— empty —".into());
        ui.label(format!("Instance {} — {now}", id.name()));
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for s in songs {
                    let bpm = s
                        .bpm
                        .map(|b| format!("{b:.0}"))
                        .unwrap_or_else(|| "—".into());
                    let label = format!(
                        "{bpm} · {}",
                        s.title.clone().unwrap_or_else(|| s.path.clone())
                    );
                    ui.horizontal(|ui| {
                        if ui
                            .button(label)
                            .on_hover_text(format!("Load into instance {}", id.name()))
                            .clicked()
                        {
                            let song = (*s).clone();
                            self.load_song(id, &song);
                        }
                        if ui
                            .button("+")
                            .on_hover_text("Add to the playlist")
                            .clicked()
                        {
                            let song = (*s).clone();
                            self.playlist.add(&song);
                            self.save_playlist();
                        }
                    });
                }
            });
    }

    /// The operator's playlist (Elton 10/12): the rows, with ▶ to load
    /// into the focused instance, ↑/↓ to reorder, ✕ to remove.
    fn ui_playlist(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Playlist");
            if ui
                .button("＋ focused")
                .on_hover_text("Add the focused instance's song to the playlist")
                .clicked()
            {
                let focus = self.perf.focus_instance;
                if let Some(path) = self.state.deck(focus).catalog_path.clone()
                    && let Some(cat) = self.catalog.clone()
                    && let Some(song) = cat.songs.iter().find(|s| s.path == path)
                {
                    self.playlist.add(song);
                    self.save_playlist();
                } else {
                    self.status = Some("The focused instance has no song to add".into());
                }
            }
            if ui
                .button("Next ›")
                .on_hover_text("Next in the playlist (N)")
                .clicked()
            {
                self.step_playlist(1);
            }
            if ui
                .button("‹ Prev")
                .on_hover_text("Previous in the playlist (P)")
                .clicked()
            {
                self.step_playlist(-1);
            }
            if ui
                .button("Clear")
                .on_hover_text("Empty the playlist")
                .clicked()
            {
                self.playlist.clear();
                self.save_playlist();
            }
            if ui.button("✕").clicked() {
                self.show_playlist = false;
            }
        });
        let n = self.playlist.entries.len();
        for i in 0..n {
            let Some(entry) = self.playlist.entries.get(i).cloned() else {
                continue;
            };
            let current = self.playlist.current == Some(i);
            let label = if current {
                format!("▶ {}", entry.display())
            } else {
                entry.display()
            };
            ui.horizontal(|ui| {
                if ui
                    .button("▶")
                    .on_hover_text("Load into the focused instance")
                    .clicked()
                {
                    self.load_playlist_entry(i);
                }
                ui.label(label);
                if ui.button("↑").on_hover_text("Move up").clicked() {
                    self.playlist.move_up(i);
                    self.save_playlist();
                }
                if ui.button("↓").on_hover_text("Move down").clicked() {
                    self.playlist.move_down(i);
                    self.save_playlist();
                }
                if ui.button("✕").on_hover_text("Remove").clicked() {
                    self.playlist.remove(i);
                    self.save_playlist();
                }
            });
        }
        if n == 0 {
            ui.label("Empty — add songs with + from the song lists, or ＋ focused.");
        }
    }

    /// The BCD LED inputs for this frame (native, performance mode):
    /// the two instances' play and sync states, the playlist's next
    /// track, the focused instrument, the focus.
    #[cfg(not(target_arch = "wasm32"))]
    fn led_inputs(&self) -> orb_live_pa::bcd::LedInputs {
        use orb_live_pa::bcd::BcdFocus;
        let now = web_time::Instant::now();
        let focus = match self.perf.focus_instance {
            DeckId::A => &self.perf.instance_a.focus,
            DeckId::B => &self.perf.instance_b.focus,
        };
        let snap = self.perf.snapshot(self.perf.focus_instance);
        let mut channel_muted = [false; 4];
        for (c, m) in channel_muted.iter_mut().enumerate() {
            *m = snap.mixer.channels[c].enabled == 0;
        }
        orb_live_pa::bcd::LedInputs {
            focus: focus.instrument,
            scratch_a: focus.scratch_a,
            scratch_b: focus.scratch_b,
            key_synth: self.perf.key_synth,
            flash_action: BcdFocus::flashed(focus.last_tap, now),
            flash_reloop_a: BcdFocus::flashed(focus.last_retrigger, now),
            flash_reloop_b: BcdFocus::flashed(focus.last_retrigger_all, now),
            flash_sync_a: BcdFocus::flashed(focus.last_resync, now),
            playing: self.perf.snapshot(DeckId::A).playing || self.perf.snapshot(DeckId::B).playing,
            playing_a: self.perf.snapshot(DeckId::A).playing,
            playing_b: self.perf.snapshot(DeckId::B).playing,
            synced_a: self.state.deck(DeckId::A).synced,
            synced_b: self.state.deck(DeckId::B).synced,
            playlist_next: self.playlist.has_next(),
            recording: snap.recording,
            song_mode: snap.song_mode,
            pcf_on: snap.mixer.pcf_id != 0,
            channel_muted,
            ..Default::default()
        }
    }

    /// The fullscreen performance view (Elton 10/12): big BPM and time,
    /// readable from afar — the title, the BPM, the bar/time, the wave
    /// strip per instance, and the master tempo, the playlist's
    /// current/next, and the Rec state at the bottom. The racks hide.
    fn ui_performance(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for id in [DeckId::A, DeckId::B] {
                let deck = self.state.deck(id);
                let title = deck.title.clone().unwrap_or_else(|| "— empty —".into());
                let (bar, total) = deck.bar();
                let (elapsed, remaining) = deck.times();
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("Instance {}", id.name())).size(20.0));
                    ui.label(RichText::new(title).size(28.0).strong());
                    ui.label(
                        RichText::new(format!("{:.1} BPM", deck.effective_bpm()))
                            .size(64.0)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!("bar {bar}/{total} · {elapsed} · -{remaining}"))
                            .size(24.0),
                    );
                    ui.label(if deck.playing {
                        "▶ playing"
                    } else {
                        "❚❚ stopped"
                    });
                });
                self.ui_wave(ui, id);
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(format!(
                "Tempo {:.1} BPM",
                self.master_tempo_milli as f32 / 1000.0
            ));
            let cur = self
                .playlist
                .current
                .and_then(|i| self.playlist.entries.get(i))
                .map(|e| e.display());
            let next = self
                .playlist
                .entries
                .get(self.playlist.current.map(|c| c + 1).unwrap_or(0))
                .map(|e| e.display());
            ui.label(format!(
                "Playlist: {} → {}",
                cur.unwrap_or_else(|| "—".into()),
                next.unwrap_or_else(|| "—".into())
            ));
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(rec) = &self.rec {
                let s = rec.elapsed().as_secs();
                ui.label(format!("● REC {:02}:{:02}", s / 60, s % 60));
            }
            if ui.button("Exit (F / Esc)").clicked() {
                self.show_performance = false;
            }
        });
    }
}

impl eframe::App for LiveApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // the root Ui has no background: paint the dark window fill, so
        // the text never sits on the page's bare background.
        let rect = ui.max_rect();
        ui.painter()
            .rect_filled(rect, 0.0, ui.visuals().window_fill);
        // the fullscreen performance mode (Elton 10/12): the command
        // goes out only when the mode changes
        if self.fullscreen_sent != self.show_performance {
            self.fullscreen_sent = self.show_performance;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.show_performance));
        }
        // the keyboard shortcuts (Elton 10/12): N/P step the playlist,
        // R toggles Rec, F toggles the performance mode — only when no
        // widget has the focus, so typing in the search box does not
        // trigger them
        let no_focus = ui.memory(|m| m.focused().is_none());
        let (key_next, key_prev, key_rec, key_perf, key_esc) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::N),
                i.key_pressed(egui::Key::P),
                i.key_pressed(egui::Key::R),
                i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if no_focus {
            if key_next {
                self.step_playlist(1);
            }
            if key_prev {
                self.step_playlist(-1);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if key_rec {
                if self.rec.is_some() {
                    self.stop_rec();
                } else {
                    self.start_rec();
                }
            }
            if key_perf {
                self.show_performance = !self.show_performance;
            }
        }
        if key_esc {
            self.show_performance = false;
        }
        // MIDI in (native only): drain the input into locals first (the
        // borrow ends), then apply — the actions need `&mut self`.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut bcd_actions = Vec::new();
            let mut dj_actions = Vec::new();
            let mut router_actions = Vec::new();
            let mut live_notes = Vec::new();
            let mut learned_changed = false;
            let mut clock_syncing = false;
            if let Some(m) = self.midi.as_mut() {
                m.drain();
                // the clock owns the master tempo when it follows
                if m.syncing() {
                    self.master_tempo_milli = m.tempo() as i32;
                }
                bcd_actions = m.take_actions();
                if let Some(r) = m.router.as_mut() {
                    dj_actions = r.take_dj_actions();
                    router_actions = r.take_actions();
                    live_notes = r.take_live_notes();
                    learned_changed = r.take_learned_changed();
                }
                clock_syncing = m.syncing();
            }
            for a in bcd_actions {
                self.apply_midi_action(a);
            }
            for a in dj_actions {
                if let orb_player::midi::Action::Dj { control, value } = a.event {
                    self.apply_learned_dj(control, value);
                }
            }
            for a in router_actions {
                if let Some(cmd) = a.event.command() {
                    self.perf.focused().send(cmd);
                }
            }
            for n in live_notes {
                if let Some(cmd) = n.event.command(None) {
                    self.perf.focused().send(cmd);
                }
            }
            if learned_changed {
                let path = self.learn_path.clone();
                let map = self
                    .midi
                    .as_mut()
                    .and_then(|m| m.router.as_ref().map(|r| r.learned().clone()));
                if let Some(map) = map
                    && let Err(e) = save_learn(&path, &map)
                {
                    self.status = Some(e);
                }
            }
            // the BCD LEDs (native): the diff since the last flush,
            // 30 ms throttled
            let inputs = self.led_inputs();
            let leds = orb_live_pa::bcd::compute_leds(&inputs);
            let now = web_time::Instant::now();
            for (cc, v) in self.leds.flush(&leds, now, false) {
                if let Some(o) = self.midi_out.as_mut() {
                    o.send_cc(cc, v);
                }
            }
            // the per-frame audio work needs the clock state
            self.perf
                .frame(&mut self.state, &mut self.master_tempo_milli, clock_syncing);
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.perf
                .frame(&mut self.state, &mut self.master_tempo_milli, false);
        }
        self.drain_catalog();
        self.drain_loads();
        // the header: the title, the master tempo + clock, the one
        // Re-sync, the master gain, the plugged devices, the panels
        ui.horizontal(|ui| {
            ui.heading("Live PA");
            ui.label("two Reborn instances · MIDI Sync · MIDI Learn");
            ui.label(format!(
                "Tempo {:.1} BPM",
                self.master_tempo_milli as f32 / 1000.0
            ));
            let clock = {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.midi
                        .as_ref()
                        .map(|m| {
                            if m.syncing() {
                                format!("MIDI Clock {:.1}", m.tempo() as f32 / 1000.0)
                            } else {
                                "MIDI Clock: none".into()
                            }
                        })
                        .unwrap_or_else(|| "no MIDI".into())
                }
                #[cfg(target_arch = "wasm32")]
                {
                    "no MIDI on web".to_string()
                }
            };
            ui.label(clock);
            // the one manual re-sync (the sync itself is automatic):
            // the other instance, when the master has a song
            let master_loaded = self.state.deck(self.perf.master).is_loaded();
            let re_sync = ui
                .add_enabled(master_loaded, egui::Button::new("Re-sync"))
                .on_hover_text("Re-sync the other instance to the master");
            if re_sync.clicked() {
                let slave = self.perf.master.other();
                self.perf.resync(&mut self.state, slave);
            }
            let mut master = self.state.master;
            ui.label("Master");
            if ui
                .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
                .changed()
            {
                self.state.master = master;
            }
            // Rec (native only — the mix tap is the native callback):
            // ● Rec starts a take, ■ Stop ends it
            #[cfg(not(target_arch = "wasm32"))]
            {
                if let Some(rec) = &self.rec {
                    let s = rec.elapsed().as_secs();
                    if ui
                        .button(format!("■ Stop ({:02}:{:02})", s / 60, s % 60))
                        .on_hover_text("Stop the take (R)")
                        .clicked()
                    {
                        self.stop_rec();
                    }
                } else if ui
                    .button("● Rec")
                    .on_hover_text("Record the mix of both instances (R)")
                    .clicked()
                {
                    self.start_rec();
                }
            }
            // Auto Mix (Elton 10/12): a smooth 16-beat transition, the
            // direction chosen, never guessed
            if ui
                .button("A→B")
                .on_hover_text("Auto Mix from A to B (16 beats)")
                .clicked()
            {
                match self.perf.start_auto_mix(&self.state, DeckId::A, DeckId::B) {
                    Ok(()) => self.status = Some("Auto Mix A→B".into()),
                    Err(e) => self.status = Some(e),
                }
            }
            if ui
                .button("B→A")
                .on_hover_text("Auto Mix from B to A (16 beats)")
                .clicked()
            {
                match self.perf.start_auto_mix(&self.state, DeckId::B, DeckId::A) {
                    Ok(()) => self.status = Some("Auto Mix B→A".into()),
                    Err(e) => self.status = Some(e),
                }
            }
            if ui
                .selectable_label(self.show_playlist, "Playlist")
                .on_hover_text("The operator's playlist")
                .clicked()
            {
                self.show_playlist = !self.show_playlist;
            }
            if ui
                .selectable_label(self.show_performance, "Performance")
                .on_hover_text("Fullscreen performance mode (F)")
                .clicked()
            {
                self.show_performance = !self.show_performance;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let devices = self
                    .midi
                    .as_ref()
                    .map(|m| m.device_summary())
                    .unwrap_or_else(|| "no MIDI".into());
                ui.label(devices);
            }
            if ui.selectable_label(self.show_songs, "Songs").clicked() {
                self.show_songs = !self.show_songs;
            }
            if ui.selectable_label(self.show_learn, "Learn").clicked() {
                self.show_learn = !self.show_learn;
            }
        });
        if let Some(s) = &self.status {
            ui.label(s);
        }
        // the fullscreen performance view replaces the normal layout
        // (the racks hide in it); Esc or F leaves it
        if self.show_performance {
            self.ui_performance(ui);
            ui.ctx().request_repaint();
            return;
        }
        // the two transport rows
        self.ui_transport(ui, DeckId::A);
        self.ui_transport(ui, DeckId::B);
        // the Learn panel (with the transport and playlist quick-learn)
        if self.show_learn {
            ui.separator();
            #[cfg(not(target_arch = "wasm32"))]
            {
                if let Some(m) = self.midi.as_mut()
                    && let Some(r) = m.router.as_mut()
                {
                    self.learn.show(ui, r);
                    self.learn.show_transport_learn(ui, r, DeckId::A);
                    self.learn.show_transport_learn(ui, r, DeckId::B);
                    self.learn.show_playlist_learn(ui, r);
                } else {
                    ui.label("MIDI Learn needs a MIDI input (native only).");
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                ui.label("MIDI Learn needs a MIDI input (native only).");
            }
        }
        // the operator's playlist
        if self.show_playlist {
            ui.separator();
            self.ui_playlist(ui);
        }
        // the song list
        if self.show_songs {
            ui.separator();
            self.ui_songs(ui);
        }
        // the two racks (side by side, stacked when narrow)
        let rest = ui.available_rect_before_wrap();
        let now = ui.input(|i| i.time);
        self.perf.draw(ui, rest, now);
        ui.ctx().request_repaint();
    }
}
