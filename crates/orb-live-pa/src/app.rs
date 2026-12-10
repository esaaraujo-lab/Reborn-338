//! The Live PA app: the eframe window (desktop) and the web entry's
//! runner (web). Two decks, the scrolling waveforms + the clickable
//! overview, the crossfader, the library, the radio, the MIDI clock.
//!
//! The visual is the Traktor/Serato/Rekordbox pattern, not a copy of any
//! of them: a dark screen, the waveforms as the hero, the decks color
//! coded (A orange, B teal, as the MIX of the ORB), the big BPM + time
//! per deck, the crossfader between them, the library on the left.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use orb_engine::song::TICKS_PER_BAR;

use crate::audio::LivePaAudio;
use crate::catalog::{Catalog, CatalogSong, LoadedSong, load_catalog_song};
use crate::deck::{Deck, DeckId, LivePa, XfadeCurve, quantize};
use crate::library::{Library, Sort};
use crate::radio::{Radio, RadioSource};
use crate::wave::WAVE_COLS;

/// Deck A's color (orange) and deck B's (teal), as the MIX of the ORB.
pub const WAVE_A: Color32 = Color32::from_rgb(0xf0, 0x8a, 0x24);
pub const WAVE_B: Color32 = Color32::from_rgb(0x2a, 0xa1, 0x98);
/// The screen's background: near-black, darker than the rack.
pub const SCREEN_BG: Color32 = Color32::from_rgb(0x14, 0x15, 0x18);
const PANEL_BG: Color32 = Color32::from_rgb(0x2c, 0x35, 0x42);
const GRID: Color32 = Color32::from_rgb(0x56, 0x64, 0x7a);
const INK: Color32 = Color32::from_rgb(0xe9, 0xed, 0xf2);
const AMBER: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const GREEN: Color32 = Color32::from_rgb(0x7e, 0xc8, 0x6a);

/// The width a phone has to be under for the decks to stack (portrait).
const NARROW: f32 = 700.0;
/// The pitch fader's width, and the center column's (crossfader + master).
const PITCH_W: f32 = 44.0;
const CENTER_W: f32 = 140.0;
/// The center strip's height on the phone (crossfader + curve + master):
/// the strip sits between the stacked decks.
const CENTER_NARROW_H: f32 = 48.0;

fn deck_color(id: DeckId) -> Color32 {
    match id {
        DeckId::A => WAVE_A,
        DeckId::B => WAVE_B,
    }
}

/// A song load the worker finished (the bytes downloaded, the kit
/// resolved): the UI thread parses and hands it to the engine.
struct LoadDone {
    deck: DeckId,
    song: CatalogSong,
    loaded: Result<LoadedSong, String>,
}

/// The app.
pub struct LivePaApp {
    state: LivePa,
    audio: Option<LivePaAudio>,
    audio_error: Option<String>,
    /// The master tempo, BPM*1000: the knob, or the MIDI clock when it
    /// follows. Deck A (unsynced) plays at it; deck B (synced) follows.
    master_tempo_milli: i32,
    catalog: Option<Catalog>,
    catalog_error: Option<String>,
    catalog_rx: Receiver<Result<Catalog, String>>,
    load_rx: Receiver<LoadDone>,
    load_tx: Sender<LoadDone>,
    /// The deck a load is in flight for (LOAD is disabled meanwhile).
    loading: Option<DeckId>,
    library: Library,
    cache_dir: PathBuf,
    show_library: bool,
    lib_sort: Sort,
    lib_crate: Option<String>,
    /// The playlist the library is showing (its songs, in play order).
    lib_playlist: Option<String>,
    /// The name being typed for a new playlist.
    new_playlist: String,
    radio: Radio,
    /// The deck the radio is playing on (its loop end advances the radio).
    radio_deck: Option<DeckId>,
    /// The loop counts last seen per deck (the radio's end signal for
    /// looped songs: the snapshot's `loops` counter).
    last_loops: [u32; 2],
    #[cfg(not(target_arch = "wasm32"))]
    midi: Option<crate::midi::MidiIn>,
    status: Option<String>,
}

impl LivePaApp {
    /// Create the app: the audio starts (native), the catalog fetches on
    /// a worker thread, the library loads from disk.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (catalog_tx, catalog_rx) = channel();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let r = crate::catalog::block_on(Catalog::fetch());
            let _ = catalog_tx.send(r);
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let r = Catalog::fetch().await;
            let _ = catalog_tx.send(r);
        });
        let (load_tx, load_rx) = channel();
        let base = data_dir();
        let library_path = base.join("library.json");
        let cache_dir = base.join("mods");
        let library = Library::load(&library_path);
        #[cfg(not(target_arch = "wasm32"))]
        let (audio, audio_error) = match LivePaAudio::new() {
            Ok(a) => (Some(a), None),
            Err(e) => (None, Some(e)),
        };
        #[cfg(target_arch = "wasm32")]
        let (audio, audio_error) = (None, None);
        #[allow(unused_mut)]
        let mut app = Self {
            state: LivePa::default(),
            audio,
            audio_error,
            master_tempo_milli: 140_000,
            catalog: None,
            catalog_error: None,
            catalog_rx,
            load_rx,
            load_tx,
            loading: None,
            library,
            cache_dir,
            show_library: true,
            lib_sort: Sort::Bpm,
            lib_crate: None,
            lib_playlist: None,
            new_playlist: String::new(),
            radio: Radio::new(RadioSource::Catalog),
            radio_deck: None,
            last_loops: [0, 0],
            #[cfg(not(target_arch = "wasm32"))]
            midi: Some(crate::midi::MidiIn::open_all()),
            status: None,
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(m) = &app.midi
            && let Some(e) = &m.error
        {
            app.status = Some(e.clone());
        }
        app
    }

    /// Set the audio (the web entry builds it after the first gesture,
    /// when the worklet starts).
    pub fn set_audio(&mut self, audio: LivePaAudio) {
        self.audio = Some(audio);
    }

    /// LOAD a catalog song into a deck: the download + the kit resolve on
    /// a worker thread, the engine takes it when the bytes land.
    fn load_song(&mut self, deck: DeckId, song: &CatalogSong) {
        if self.loading.is_some() || self.audio.is_none() {
            return;
        }
        self.loading = Some(deck);
        self.status = Some(format!("Loading {} ...", song.path));
        let tx = self.load_tx.clone();
        let song = song.clone();
        let catalog = self.catalog.clone().unwrap_or_default();
        let cache_dir = self.cache_dir.clone();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let loaded = crate::catalog::block_on(load_catalog_song(&catalog, &song, &cache_dir));
            let _ = tx.send(LoadDone { deck, song, loaded });
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = load_catalog_song(&catalog, &song, &cache_dir).await;
            let _ = tx.send(LoadDone { deck, song, loaded });
        });
    }

    /// The finished loads: parse done already (the worker did it) — hand
    /// the song to the engine, start it when the radio asked for it.
    fn drain_loads(&mut self) {
        while let Ok(done) = self.load_rx.try_recv() {
            self.loading = None;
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
                    let r = self.audio.as_mut().map(|a| {
                        a.load_deck(
                            &mut self.state,
                            deck,
                            loaded.song,
                            loaded.samples,
                            title,
                            Some(path),
                        )
                    });
                    match r {
                        Some(Ok(())) => {
                            if deck == DeckId::A {
                                self.master_tempo_milli =
                                    (self.state.deck_a.file_bpm * 1000.0).round() as i32;
                            }
                            self.status =
                                warn.or_else(|| Some(format!("Loaded {}", done.song.path)));
                            // the radio's song starts at once
                            if self.radio_deck == Some(deck) {
                                self.set_playing(deck, true);
                            }
                        }
                        Some(Err(e)) => self.status = Some(e),
                        None => self.status = Some("no audio output".into()),
                    }
                }
                Err(e) => self.status = Some(e),
            }
        }
    }

    /// Play or pause a deck.
    fn set_playing(&mut self, id: DeckId, playing: bool) {
        self.state.deck_mut(id).playing = playing;
        if let Some(a) = self.audio.as_mut() {
            a.set_playing(id, playing);
        }
    }

    /// The radio's next song into a deck (the same deck keeps playing).
    fn radio_next(&mut self, deck: DeckId) {
        let Some(cat) = self.catalog.clone() else {
            return;
        };
        let Some(song) = self.radio.next_song(&cat, &self.library) else {
            self.status = Some("Radio: the source is empty".into());
            return;
        };
        self.radio_deck = Some(deck);
        self.load_song(deck, song);
    }

    /// Save the library file (native only: on web the library does not
    /// persist — the file system is the page's memory).
    fn save_library(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(e) = self.library.save(&data_dir().join("library.json")) {
            self.status = Some(e);
        }
    }

    /// Add the deck's loaded song to a playlist (and save the library).
    fn add_deck_to_playlist(&mut self, deck: DeckId, playlist: &str) {
        if let Some(path) = self.state.deck(deck).catalog_path.clone() {
            self.library.add_to_playlist(playlist, &path);
            self.save_library();
        }
    }

    /// Apply a MIDI controller action.
    /// A MIDI controller action lands on the decks (native only: there
    /// is no MIDI input on web).
    #[cfg(not(target_arch = "wasm32"))]
    fn apply_midi_action(&mut self, a: crate::midi::MidiAction) {
        use crate::midi::MidiAction;
        match a {
            MidiAction::Play(id) => {
                let playing = !self.state.deck(id).playing;
                self.set_playing(id, playing);
            }
            MidiAction::Cue(id) => {
                let cue = !self.state.deck(id).cue;
                self.state.deck_mut(id).cue = cue;
            }
            MidiAction::Pitch(id, v) => {
                self.state.deck_mut(id).pitch = (v as f32 / 127.0 * 2.0 - 1.0) * 0.08;
            }
            MidiAction::Gain(id, v) => {
                self.state.deck_mut(id).gain = v as f32 / 127.0;
            }
            MidiAction::Xfade(v) => {
                self.state.xfade = v as f32 / 127.0;
            }
            MidiAction::Jog(id, step) | MidiAction::Nudge(id, step) => {
                let deck = self.state.deck(id);
                let tick = (deck.tick as i32 + crate::midi::MidiIn::nudge_ticks(step))
                    .clamp(0, (deck.total_bars * TICKS_PER_BAR) as i32)
                    as u32;
                if let Some(a) = self.audio.as_mut() {
                    a.locate(id, quantize(tick));
                }
                self.state.deck_mut(id).tick = quantize(tick);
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
                self.state.sync_deck(id);
                let tick = self.state.deck(id).tick;
                if let Some(a) = self.audio.as_mut() {
                    a.locate(id, tick);
                }
            }
            // the live actions never arrive here: this app's `MidiIn`
            // has `live: false`, so the map only produces the deck
            // actions above (the live ones are the `orb-live` app's)
            _ => {}
        }
    }

    /// Step to the previous/next catalog song into a deck.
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
}

/// The app's data folder: `$LIVE_PA_DIR`, else `$HOME/.config/live-pa`,
/// else the current folder's `live-pa`. (On web the library does not
/// persist — the file system is the page's memory.)
fn data_dir() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("LIVE_PA_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("live-pa"))
            })
            .unwrap_or_else(|| PathBuf::from("live-pa"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from("live-pa")
    }
}

impl eframe::App for LivePaApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // the catalog, when it lands
        if self.catalog.is_none()
            && let Ok(r) = self.catalog_rx.try_recv()
        {
            match r {
                Ok(c) => self.catalog = Some(c),
                Err(e) => self.catalog_error = Some(e),
            }
        }
        self.drain_loads();
        // the MIDI clock owns the master tempo when it follows; the
        // controller actions land on the decks
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(m) = self.midi.as_mut() {
                m.drain();
                if m.syncing() {
                    self.master_tempo_milli = m.tempo() as i32;
                }
                for a in m.take_actions() {
                    self.apply_midi_action(a);
                }
            }
        }
        // the master tempo is deck A's tempo (deck A is the master; deck
        // B, when synced, follows it in the audio frame)
        if self.state.deck_a.is_loaded() && !self.state.deck_a.synced {
            self.state.deck_a.file_bpm = self.master_tempo_milli as f32 / 1000.0;
        }
        // the audio frame: the snapshots, the tempos, the mix, the waves
        if let Some(a) = self.audio.as_mut() {
            a.frame(&mut self.state);
        }
        // the radio: the deck that just looped (or ended) gets the next song
        if self.state.radio
            && let Some(deck) = self.radio_deck
        {
            let loops = self.audio.as_ref().map(|a| a.loops(deck)).unwrap_or(0);
            let total = self.state.deck(deck).total_bars * TICKS_PER_BAR;
            let ended = self.state.deck(deck).playing
                && (loops > self.last_loops[deck.index()]
                    || (total > 0 && self.state.deck(deck).tick >= total.saturating_sub(1)));
            self.last_loops[deck.index()] = loops;
            // no pick while a load is in flight: `load_song` returns
            // early then, so a persisting `ended` would eat one pick
            // per frame; when the load lands, `ended` still holds and
            // the radio picks once — or the song looped past its end
            // and the radio fires at the next loop end instead
            if ended && self.loading.is_none() {
                self.radio_next(deck);
            }
        }
        self.draw(ui);
        // the keyboard shortcuts (Mixxx P2): the left side is deck A, the
        // right side deck B; the arrows drive the crossfader
        if ui.input(|i| i.key_pressed(egui::Key::Q)) {
            let p = !self.state.deck_a.playing;
            self.set_playing(DeckId::A, p);
        }
        if ui.input(|i| i.key_pressed(egui::Key::W)) {
            let c = !self.state.deck_a.cue;
            self.state.deck_a.cue = c;
        }
        if ui.input(|i| i.key_pressed(egui::Key::P)) {
            let p = !self.state.deck_b.playing;
            self.set_playing(DeckId::B, p);
        }
        if ui.input(|i| i.key_pressed(egui::Key::O)) {
            let c = !self.state.deck_b.cue;
            self.state.deck_b.cue = c;
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            self.state.xfade = (self.state.xfade - 0.05).clamp(0.0, 1.0);
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            self.state.xfade = (self.state.xfade + 0.05).clamp(0.0, 1.0);
        }
        for (key, n, id) in [
            (egui::Key::Num1, 0, DeckId::A),
            (egui::Key::Num2, 1, DeckId::A),
            (egui::Key::Num3, 2, DeckId::A),
            (egui::Key::Num4, 3, DeckId::A),
            (egui::Key::Num7, 0, DeckId::B),
            (egui::Key::Num8, 1, DeckId::B),
            (egui::Key::Num9, 2, DeckId::B),
            (egui::Key::Num0, 3, DeckId::B),
        ] {
            if ui.input(|i| i.key_pressed(key)) {
                if let Some(t) = self.state.deck(id).hotcue_tick(n) {
                    if let Some(a) = self.audio.as_mut() {
                        a.locate(id, t);
                    }
                } else {
                    self.state.deck_mut(id).set_hotcue(n);
                }
            }
        }
        ui.ctx().request_repaint();
    }
}

impl LivePaApp {
    /// The whole screen: the root `Ui` IS the screen in eframe 0.37 (the
    /// `App::ui` method draws straight into it, no CentralPanel).
    fn draw(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        ui.painter().rect_filled(area, 0.0, SCREEN_BG);
        self.ui_header(ui, area);
        let top = area.min.y + 40.0;
        // the waves: A over B, the hero (tall), each with its
        // clickable overview strip below for a fast seek
        let waves = Rect::from_min_max(
            Pos2::new(area.min.x + 8.0, top),
            Pos2::new(area.max.x - 8.0, top + 196.0),
        );
        self.ui_waves(ui, waves);
        let decks = Rect::from_min_max(
            Pos2::new(area.min.x + 8.0, top + 204.0),
            Pos2::new(area.max.x - 8.0, area.max.y - 24.0),
        );
        if self.show_library {
            let lib_w = 220.0;
            let lib = Rect::from_min_size(decks.min, Vec2::new(lib_w, decks.height()));
            self.ui_library(ui, lib);
            let rest =
                Rect::from_min_max(Pos2::new(decks.min.x + lib_w + 8.0, decks.min.y), decks.max);
            self.ui_decks(ui, rest);
        } else {
            self.ui_decks(ui, decks);
        }
        // the status line
        let status = self
            .status
            .clone()
            .or_else(|| self.audio_error.clone())
            .or_else(|| self.catalog_error.clone())
            .unwrap_or_default();
        ui.painter().text(
            Pos2::new(area.min.x + 8.0, area.max.y - 18.0),
            egui::Align2::LEFT_BOTTOM,
            status,
            egui::FontId::proportional(12.0),
            INK,
        );
    }

    /// The header: the title, the master tempo, the sync state, the radio,
    /// the controller, the crossfader curve, the library toggle.
    fn ui_header(&mut self, ui: &mut Ui, area: Rect) {
        let rect = Rect::from_min_size(
            area.min + Vec2::new(8.0, 6.0),
            Vec2::new(area.width() - 16.0, 28.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Live PA").strong().size(18.0));
                ui.separator();
                ui.label("Tempo");
                let mut tempo = self.master_tempo_milli as f32 / 1000.0;
                #[cfg(not(target_arch = "wasm32"))]
                let clock = self.midi.as_ref().map(|m| m.syncing()).unwrap_or(false);
                #[cfg(target_arch = "wasm32")]
                let clock = false;
                let resp = ui.add(
                    egui::DragValue::new(&mut tempo)
                        .range(20.0..=300.0)
                        .speed(0.1)
                        .suffix(" BPM"),
                );
                if resp.changed() && !clock {
                    self.master_tempo_milli = (tempo * 1000.0).round() as i32;
                }
                // the sync state, visible, never a button: the decks lock
                // to the master tempo on load; on native, an external MIDI
                // clock owns the master tempo when it follows
                ui.separator();
                if clock {
                    ui.label(RichText::new("● MIDI SYNC").color(GREEN).strong());
                } else {
                    ui.label(RichText::new("● SYNC").color(WAVE_A));
                }
                ui.separator();
                ui.checkbox(&mut self.state.radio, "Radio");
                if self.state.radio && self.radio_deck.is_none() {
                    // the radio starts on deck A
                    self.radio_deck = Some(DeckId::A);
                    self.radio_next(DeckId::A);
                }
                if !self.state.radio {
                    self.radio_deck = None;
                }
                ui.separator();
                if ui
                    .button(if self.show_library {
                        "‹ Library"
                    } else {
                        "Library ›"
                    })
                    .clicked()
                {
                    self.show_library = !self.show_library;
                }
            });
        });
    }

    /// The stacked waveforms (A over B) with the overview strips.
    fn ui_waves(&mut self, ui: &mut Ui, rect: Rect) {
        let h = (rect.height() - 8.0) / 2.0;
        for (i, id) in [DeckId::A, DeckId::B].iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(rect.min.x, rect.min.y + i as f32 * (h + 8.0)),
                Vec2::new(rect.width(), h),
            );
            // the scrolling wave (the playhead centered, ~8 bars wide)
            let scroll_h = h - 26.0;
            let scroll = Rect::from_min_size(r.min, Vec2::new(r.width(), scroll_h));
            let deck = self.state.deck(*id);
            draw_wave_scrolling(ui, scroll, deck, deck_color(*id));
            // the overview strip (the whole song, click to seek)
            let over = Rect::from_min_size(
                Pos2::new(r.min.x, r.min.y + scroll_h + 4.0),
                Vec2::new(r.width(), 22.0),
            );
            let deck = self.state.deck(*id);
            draw_wave_overview(ui, over, deck, deck_color(*id));
            let resp = ui.interact(
                over,
                ui.scope_id().with(("live-pa-overview", id.name())),
                egui::Sense::click(),
            );
            if resp.clicked()
                && let Some(p) = ui.input(|i| i.pointer.latest_pos())
            {
                let total = deck.total_bars * TICKS_PER_BAR;
                if total > 0 {
                    let f = ((p.x - over.left()) / over.width()).clamp(0.0, 1.0);
                    let tick = (f * total as f32) as u32;
                    if let Some(a) = self.audio.as_mut() {
                        a.locate(*id, quantize(tick));
                    }
                }
            }
        }
    }

    /// The decks: side by side on the desktop, stacked on the phone —
    /// but the pitch and the crossfader stay on the phone too (a deck
    /// without pitch or crossfader is not a DJ deck): the pitch columns
    /// flank the stacked decks on their outer sides, as on the desktop,
    /// and the center strip sits between them.
    fn ui_decks(&mut self, ui: &mut Ui, rect: Rect) {
        if rect.width() < NARROW {
            let deck_h = (rect.height() - CENTER_NARROW_H - 8.0) / 2.0;
            let pa = Rect::from_min_size(rect.min, Vec2::new(PITCH_W, deck_h));
            let da = Rect::from_min_size(
                Pos2::new(rect.min.x + PITCH_W + 4.0, rect.min.y),
                Vec2::new(rect.width() - PITCH_W - 4.0, deck_h),
            );
            self.ui_pitch_column(ui, pa, DeckId::A);
            self.ui_deck(ui, da, DeckId::A);
            let center = Rect::from_min_size(
                Pos2::new(rect.min.x, rect.min.y + deck_h + 4.0),
                Vec2::new(rect.width(), CENTER_NARROW_H),
            );
            self.ui_center_narrow(ui, center);
            let row_b = rect.min.y + deck_h + 4.0 + CENTER_NARROW_H + 4.0;
            let db = Rect::from_min_size(
                Pos2::new(rect.min.x, row_b),
                Vec2::new(rect.width() - PITCH_W - 4.0, deck_h),
            );
            let pb = Rect::from_min_size(
                Pos2::new(rect.max.x - PITCH_W, row_b),
                Vec2::new(PITCH_W, deck_h),
            );
            self.ui_deck(ui, db, DeckId::B);
            self.ui_pitch_column(ui, pb, DeckId::B);
        } else {
            let deck_w = (rect.width() - 2.0 * PITCH_W - CENTER_W - 16.0) / 2.0;
            let pa = Rect::from_min_size(rect.min, Vec2::new(PITCH_W, rect.height()));
            let da = Rect::from_min_size(
                Pos2::new(rect.min.x + PITCH_W + 4.0, rect.min.y),
                Vec2::new(deck_w, rect.height()),
            );
            let center = Rect::from_min_size(
                Pos2::new(da.max.x + 4.0, rect.min.y),
                Vec2::new(CENTER_W, rect.height()),
            );
            let db = Rect::from_min_size(
                Pos2::new(center.max.x + 4.0, rect.min.y),
                Vec2::new(deck_w, rect.height()),
            );
            let pb = Rect::from_min_size(
                Pos2::new(db.max.x + 4.0, rect.min.y),
                Vec2::new(PITCH_W, rect.height()),
            );
            self.ui_pitch_column(ui, pa, DeckId::A);
            self.ui_deck(ui, da, DeckId::A);
            self.ui_center(ui, center);
            self.ui_deck(ui, db, DeckId::B);
            self.ui_pitch_column(ui, pb, DeckId::B);
        }
    }

    /// One deck: the color bar, the transport strip, the card.
    fn ui_deck(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.0)),
            1.0,
            deck_color(id),
        );
        let strip_h = 36.0;
        let strip = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + 4.0),
            Vec2::new(rect.width(), strip_h),
        );
        let body = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + strip_h + 8.0),
            Vec2::new(rect.width(), rect.height() - strip_h - 8.0),
        );
        self.ui_transport_strip(ui, strip, id);
        self.ui_card(ui, body, id);
    }

    /// The deck's transport strip: LOAD, PLAY, CUE, the hotcues, nudge.
    fn ui_transport_strip(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                let loading = self.loading == Some(id);
                let label = if loading { "…" } else { "LOAD" };
                if ui.button(label).clicked() && !loading {
                    // LOAD opens the library's first song (the browser
                    // dialog is the library panel; the file picker is a
                    // follow-up — the catalog is the source)
                    if let Some(cat) = self.catalog.clone()
                        && let Some(song) = cat.songs.first().cloned()
                    {
                        self.load_song(id, &song);
                    }
                }
                let playing = self.state.deck(id).playing;
                let play_label = if playing {
                    RichText::new("PLAY").color(deck_color(id)).strong()
                } else {
                    RichText::new("PLAY")
                };
                if ui.selectable_label(playing, play_label).clicked() {
                    let p = !playing;
                    self.set_playing(id, p);
                }
                let cue = self.state.deck(id).cue;
                if ui.selectable_label(cue, "CUE").clicked() {
                    self.state.deck_mut(id).cue = !cue;
                }
                // the hotcues (Mixxx P1): a set one jumps (quantized), an
                // empty one is set at the playhead
                for n in 0..4 {
                    let set = self.state.deck(id).hotcues[n].is_some();
                    let label = format!("{}.{}", n + 1, if set { "●" } else { "○" });
                    if ui.button(label).clicked() {
                        if let Some(t) = self.state.deck(id).hotcue_tick(n) {
                            if let Some(a) = self.audio.as_mut() {
                                a.locate(id, t);
                            }
                        } else {
                            self.state.deck_mut(id).set_hotcue(n);
                        }
                    }
                }
                if ui.button("−").clicked() {
                    self.nudge(id, -1);
                }
                if ui.button("+").clicked() {
                    self.nudge(id, 1);
                }
                // the collection step: the previous/next song
                if ui.button("‹").clicked() {
                    self.step_collection(id, -1);
                }
                if ui.button("›").clicked() {
                    self.step_collection(id, 1);
                }
            });
        });
    }

    fn nudge(&mut self, id: DeckId, step: i8) {
        let deck = self.state.deck(id);
        let tick = (deck.tick as i32 + crate::midi::MidiIn::nudge_ticks(step))
            .clamp(0, (deck.total_bars * TICKS_PER_BAR) as i32) as u32;
        if let Some(a) = self.audio.as_mut() {
            a.locate(id, quantize(tick));
        }
        self.state.deck_mut(id).tick = quantize(tick);
    }

    /// The deck's card: the title, the big BPM + time, the progress bar,
    /// the gain + the meter, the sync state.
    fn ui_card(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        let deck = self.state.deck(id);
        let title = deck.title.clone().unwrap_or_else(|| "— empty —".into());
        let file_bpm = deck.file_bpm;
        let total_bars = deck.total_bars;
        let mut gain = deck.gain;
        let meter = deck.meter;
        let trim = deck.trim;
        let effective = deck.effective_bpm();
        let (bar, total) = deck.bar();
        let (elapsed, remaining) = deck.times();
        let progress = if total_bars > 0 {
            deck.tick as f32 / (total_bars * TICKS_PER_BAR) as f32
        } else {
            0.0
        };
        let state = if deck.playing { "playing" } else { "paused" };
        let sync = if deck.synced {
            format!("synced to {}", id.other().name())
        } else {
            "not synced".into()
        };
        let color = deck_color(id);
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).color(color).strong());
                ui.label(format!(
                    "{file_bpm:.1} BPM · {total_bars} bars · trim {trim:.2}"
                ));
                ui.label(format!("{state} · {sync}"));
                ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)));
                ui.horizontal(|ui| {
                    ui.label("GAIN");
                    let (_id, r) = ui.allocate_space(Vec2::new(24.0, 80.0));
                    let ng = vertical_drag_fader(ui, r, id, "gain", gain, None);
                    if ng != gain {
                        gain = ng;
                        self.state.deck_mut(id).gain = gain;
                    }
                    // the level meter (green/amber/red, no clip)
                    draw_meter(ui, Vec2::new(10.0, 80.0), meter);
                });
                ui.label(
                    RichText::new(format!("{effective:.1}"))
                        .size(28.0)
                        .color(color)
                        .strong(),
                );
                ui.label(format!(
                    "BPM · bar {bar}/{total} · {elapsed} elapsed · -{remaining}"
                ));
            });
        });
    }

    /// The pitch column: the effective BPM on top, the vertical fader in
    /// the middle, the bar at the bottom.
    fn ui_pitch_column(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        let deck = self.state.deck(id);
        let bpm = format!("{:.1}", deck.effective_bpm());
        let bar = format!(
            "{}/{}",
            deck.tick / TICKS_PER_BAR + 1,
            deck.total_bars.max(1)
        );
        let pitch = deck.pitch;
        let color = deck_color(id);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.center().x, rect.min.y + 13.0),
            egui::Align2::CENTER_CENTER,
            bpm,
            egui::FontId::proportional(16.0),
            color,
        );
        painter.text(
            Pos2::new(rect.center().x, rect.max.y - 13.0),
            egui::Align2::CENTER_CENTER,
            bar,
            egui::FontId::proportional(12.0),
            INK,
        );
        let fader = Rect::from_min_max(
            Pos2::new(rect.min.x + 6.0, rect.min.y + 26.0),
            Pos2::new(rect.max.x - 6.0, rect.max.y - 26.0),
        );
        let t = (pitch / 0.08 + 1.0) / 2.0;
        let nt = vertical_drag_fader(ui, fader, id, "pitch", t, Some(0.5));
        let np = (nt * 2.0 - 1.0) * 0.08;
        if np != pitch {
            self.state.deck_mut(id).pitch = np;
        }
    }

    /// The crossfader curve (Mixxx P1): a fast cut, the equal-power
    /// default, or a long smooth fade.
    fn ui_xfade_curve(&mut self, ui: &mut Ui) {
        let mut curve = self.state.xfade_curve;
        egui::ComboBox::from_id_salt("xfade-curve")
            .selected_text(match curve {
                XfadeCurve::Cut => "Cut",
                XfadeCurve::EqualPower => "Equal power",
                XfadeCurve::Smooth => "Smooth",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut curve, XfadeCurve::Cut, "Cut");
                ui.selectable_value(&mut curve, XfadeCurve::EqualPower, "Equal power");
                ui.selectable_value(&mut curve, XfadeCurve::Smooth, "Smooth");
            });
        self.state.xfade_curve = curve;
    }

    /// The center strip on the phone: the crossfader on one row, the
    /// curve, the master and split cue on the next — the same controls
    /// as the wide center column, laid out horizontally between the
    /// stacked decks.
    fn ui_center_narrow(&mut self, ui: &mut Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("XFADE");
                    let mut x = self.state.xfade;
                    let (_id, r) = ui.allocate_space(Vec2::new(ui.available_width(), 22.0));
                    let nx = crossfader(ui, r, x);
                    if nx != x {
                        x = nx;
                        self.state.xfade = x;
                    }
                });
                ui.horizontal(|ui| {
                    self.ui_xfade_curve(ui);
                    ui.label("MASTER");
                    let mut master = self.state.master;
                    if ui
                        .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
                        .changed()
                    {
                        self.state.master = master;
                    }
                    ui.checkbox(&mut self.state.split_cue, "Split cue");
                });
            });
        });
    }

    /// The center column: the crossfader (through its curve), the master,
    /// split cue, the master meter.
    fn ui_center(&mut self, ui: &mut Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical_centered(|ui| {
                ui.label("XFADE");
                let mut x = self.state.xfade;
                let r = Rect::from_min_size(
                    Pos2::new(rect.min.x + 8.0, ui.cursor().min.y),
                    Vec2::new(rect.width() - 16.0, 22.0),
                );
                let nx = crossfader(ui, r, x);
                if nx != x {
                    x = nx;
                    self.state.xfade = x;
                }
                ui.add_space(4.0);
                self.ui_xfade_curve(ui);
                ui.add_space(4.0);
                ui.label("MASTER");
                let mut master = self.state.master;
                if ui
                    .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    self.state.master = master;
                }
                ui.checkbox(&mut self.state.split_cue, "Split cue");
                let m = self.state.deck_a.meter.max(self.state.deck_b.meter);
                ui.label(format!("master {m:.2}"));
            });
        });
    }

    /// The library panel: the radio source, the crates, the playlists,
    /// and the songs sorted by BPM (the `.rbs` BPM is known — no
    /// detection needed). A playlist IS the order: its songs show in
    /// play order, not sorted.
    fn ui_library(&mut self, ui: &mut Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Library").strong());
                ui.horizontal(|ui| {
                    ui.label("Sort");
                    let mut sort = self.lib_sort;
                    egui::ComboBox::from_id_salt("lib-sort")
                        .selected_text(match sort {
                            Sort::Bpm => "BPM",
                            Sort::Title => "Title",
                            Sort::Style => "Style",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut sort, Sort::Bpm, "BPM");
                            ui.selectable_value(&mut sort, Sort::Title, "Title");
                            ui.selectable_value(&mut sort, Sort::Style, "Style");
                        });
                    self.lib_sort = sort;
                });
                let Some(cat) = self.catalog.clone() else {
                    ui.label("The catalog is loading ...");
                    return;
                };
                // the radio source: the whole catalog, one style, one
                // crate, or one playlist (changing it reshuffles the
                // radio's draw)
                let mut styles: Vec<String> =
                    cat.songs.iter().filter_map(|s| s.style.clone()).collect();
                styles.sort();
                styles.dedup();
                let source_label = match &self.radio.source {
                    RadioSource::Catalog => "Catalog".to_string(),
                    RadioSource::Style(None) => "Style: Sem Estilo".to_string(),
                    RadioSource::Style(Some(s)) => format!("Style: {s}"),
                    RadioSource::Crate(n) => format!("Crate: {n}"),
                    RadioSource::Playlist(n) => format!("Playlist: {n}"),
                };
                ui.horizontal(|ui| {
                    ui.label("Radio");
                    let mut picked: Option<RadioSource> = None;
                    egui::ComboBox::from_id_salt("lib-radio-source")
                        .selected_text(source_label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    matches!(self.radio.source, RadioSource::Catalog),
                                    "Catalog",
                                )
                                .clicked()
                            {
                                picked = Some(RadioSource::Catalog);
                            }
                            for style in &styles {
                                let label = format!("Style: {style}");
                                let selected = matches!(&self.radio.source,
                                    RadioSource::Style(Some(s)) if s == style);
                                if ui.selectable_label(selected, label).clicked() {
                                    picked = Some(RadioSource::Style(Some(style.clone())));
                                }
                            }
                            if ui
                                .selectable_label(
                                    matches!(self.radio.source, RadioSource::Style(None)),
                                    "Style: Sem Estilo",
                                )
                                .clicked()
                            {
                                picked = Some(RadioSource::Style(None));
                            }
                            for name in self.library.crates.keys() {
                                let label = format!("Crate: {name}");
                                let selected = matches!(&self.radio.source,
                                    RadioSource::Crate(n) if n == name);
                                if ui.selectable_label(selected, label).clicked() {
                                    picked = Some(RadioSource::Crate(name.clone()));
                                }
                            }
                            for name in self.library.playlists.keys() {
                                let label = format!("Playlist: {name}");
                                let selected = matches!(&self.radio.source,
                                    RadioSource::Playlist(n) if n == name);
                                if ui.selectable_label(selected, label).clicked() {
                                    picked = Some(RadioSource::Playlist(name.clone()));
                                }
                            }
                        });
                    if let Some(source) = picked {
                        self.radio = Radio::new(source);
                    }
                });
                // the crates (selecting one shows its songs; selecting a
                // playlist instead clears it)
                for name in self.library.crates.keys().cloned().collect::<Vec<_>>() {
                    let selected = self.lib_crate.as_deref() == Some(&name);
                    if ui.selectable_label(selected, format!("▣ {name}")).clicked() {
                        self.lib_crate = if selected { None } else { Some(name) };
                        if self.lib_crate.is_some() {
                            self.lib_playlist = None;
                        }
                    }
                }
                // the playlists: selecting one shows its songs in play
                // order; +A/+B add the deck's song to it
                for name in self.library.playlists.keys().cloned().collect::<Vec<_>>() {
                    let selected = self.lib_playlist.as_deref() == Some(&name);
                    if ui.selectable_label(selected, format!("▤ {name}")).clicked() {
                        if selected {
                            self.lib_playlist = None;
                        } else {
                            self.lib_playlist = Some(name);
                            self.lib_crate = None;
                        }
                    }
                }
                if let Some(name) = self.lib_playlist.clone() {
                    ui.horizontal(|ui| {
                        if ui.button("+ A").clicked() {
                            self.add_deck_to_playlist(DeckId::A, &name);
                        }
                        if ui.button("+ B").clicked() {
                            self.add_deck_to_playlist(DeckId::B, &name);
                        }
                        ui.label("adds the deck's song");
                    });
                }
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.new_playlist);
                    if ui.button("New playlist").clicked() && !self.new_playlist.trim().is_empty() {
                        let name = self.new_playlist.trim().to_string();
                        self.library.playlists.entry(name.clone()).or_default();
                        self.lib_playlist = Some(name);
                        self.lib_crate = None;
                        self.new_playlist.clear();
                        self.save_library();
                    }
                });
                ui.separator();
                // the songs: the playlist's (in play order), the
                // crate's, or the whole catalog, by BPM
                let viewing_playlist = self.lib_playlist.clone();
                let mut songs: Vec<&CatalogSong> = match (&self.lib_playlist, &self.lib_crate) {
                    (Some(name), _) => self.library.playlist_songs(&cat, name),
                    (None, Some(name)) => self.library.crate_songs(&cat, name, self.lib_sort),
                    (None, None) => {
                        let mut s: Vec<&CatalogSong> = cat.songs.iter().collect();
                        crate::library::sort_songs(&mut s, self.lib_sort);
                        s
                    }
                };
                songs.truncate(200);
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
                                if ui.button("A").clicked() {
                                    let song = (*s).clone();
                                    self.load_song(DeckId::A, &song);
                                }
                                if ui.button("B").clicked() {
                                    let song = (*s).clone();
                                    self.load_song(DeckId::B, &song);
                                }
                                // in a playlist view, − drops the song
                                // from the playlist
                                if let Some(pl) = &viewing_playlist
                                    && ui.button("−").clicked()
                                {
                                    let path = s.path.clone();
                                    self.library.remove_from_playlist(pl, &path);
                                    self.save_library();
                                }
                                ui.label(label);
                            });
                        }
                    });
            });
        });
    }
}

/// The scrolling waveform: the playhead centered, ~8 bars on screen, the
/// peaks of the columns that fall in the window (Mixxx P1: the rolling
/// waveform with beats/cues; the bar grid is the beat grid).
fn draw_wave_scrolling(ui: &mut Ui, rect: Rect, deck: &Deck, color: Color32) {
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, PANEL_BG);
    let total = deck.total_bars * TICKS_PER_BAR;
    if total == 0 {
        return;
    }
    // the window: 8 bars around the playhead
    let window = 8 * TICKS_PER_BAR;
    let start = deck
        .tick
        .saturating_sub(window / 2)
        .min(total.saturating_sub(window));
    let end = (start + window).min(total);
    // the bar grid
    for b in 0..=(window / TICKS_PER_BAR) {
        let tick = start + b * TICKS_PER_BAR;
        if tick > end {
            break;
        }
        let x = rect.left() + rect.width() * (tick - start) as f32 / window as f32;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, GRID),
        );
    }
    // the peaks
    for col in 0..WAVE_COLS {
        let peak = deck.wave.peak(col);
        if peak <= 0.0 {
            continue;
        }
        let tick = (col as u64 * total as u64 / WAVE_COLS as u64) as u32;
        if tick < start || tick > end {
            continue;
        }
        let x = rect.left() + rect.width() * (tick - start) as f32 / window as f32;
        let h = peak * rect.height();
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(x, rect.bottom() - h),
                Vec2::new((rect.width() / WAVE_COLS as f32).max(1.0), h),
            ),
            1.0,
            color,
        );
    }
    // the hotcues
    for hc in deck.hotcues.iter().flatten() {
        if *hc < start || *hc > end {
            continue;
        }
        let x = rect.left() + rect.width() * (*hc - start) as f32 / window as f32;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(2.0, AMBER),
        );
    }
    // the playhead, centered
    let x = rect.left() + rect.width() * (deck.tick - start) as f32 / window as f32;
    painter.line_segment(
        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
        Stroke::new(2.0, Color32::WHITE),
    );
    painter.text(
        rect.left_top() + Vec2::new(6.0, 4.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{} — {}",
            deck.id.name(),
            deck.title.clone().unwrap_or_default()
        ),
        egui::FontId::proportional(12.0),
        color,
    );
}

/// The overview strip: the whole song, the playhead, click to seek (Mixxx
/// P1: the overview for a fast seek).
fn draw_wave_overview(ui: &mut Ui, rect: Rect, deck: &Deck, color: Color32) {
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, PANEL_BG);
    let total = deck.total_bars * TICKS_PER_BAR;
    let col_w = rect.width() / WAVE_COLS as f32;
    for col in 0..WAVE_COLS {
        let peak = deck.wave.peak(col);
        if peak <= 0.0 {
            continue;
        }
        let h = peak * rect.height();
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() + col as f32 * col_w + 1.0, rect.bottom() - h),
                Vec2::new((col_w - 2.0).max(1.0), h),
            ),
            1.0,
            color,
        );
    }
    if total > 0 {
        let x = rect.left() + rect.width() * (deck.tick as f32 / total as f32).clamp(0.0, 1.0);
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(2.0, Color32::WHITE),
        );
    }
}

/// A vertical drag fader: the value `t` (0 at the bottom .. 1 at the top)
/// follows the pointer; `detent` (in the same 0..1 space, if any) snaps to
/// its position. Returns the value the control should have.
fn vertical_drag_fader(
    ui: &mut Ui,
    rect: Rect,
    deck: DeckId,
    kind: &str,
    t: f32,
    detent: Option<f32>,
) -> f32 {
    let mut t = t;
    let r = ui.interact(
        rect,
        ui.scope_id().with(("live-pa-vfader", deck.name(), kind)),
        egui::Sense::click_and_drag(),
    );
    if r.is_pointer_button_down_on()
        && let Some(p) = ui.input(|i| i.pointer.latest_pos())
    {
        let mut v = ((rect.bottom() - p.y) / rect.height()).clamp(0.0, 1.0);
        if let Some(d) = detent
            && (v - d).abs() < 0.025
        {
            v = d;
        }
        t = v;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, PANEL_BG);
    if let Some(d) = detent {
        let cy = rect.bottom() - d * rect.height();
        painter.line_segment(
            [Pos2::new(rect.left(), cy), Pos2::new(rect.right(), cy)],
            Stroke::new(1.0, GRID),
        );
    }
    let hy = rect.bottom() - t * rect.height();
    let handle = Rect::from_center_size(
        Pos2::new(rect.center().x, hy),
        Vec2::new(rect.width() + 6.0, 14.0),
    );
    painter.rect_filled(handle, 3.0, AMBER);
    t
}

/// A horizontal crossfader: drag sets the mix 0 (all A) .. 1 (all B). The
/// track fades from deck A's orange (left) to deck B's teal (right).
fn crossfader(ui: &mut Ui, rect: Rect, xfade: f32) -> f32 {
    let mut xfade = xfade;
    let r = ui.interact(
        rect,
        ui.scope_id().with("live-pa-xfade"),
        egui::Sense::click_and_drag(),
    );
    if r.is_pointer_button_down_on()
        && let Some(p) = ui.input(|i| i.pointer.latest_pos())
    {
        xfade = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, PANEL_BG);
    let half = Rect::from_min_max(rect.min, Pos2::new(rect.center().x, rect.bottom()));
    painter.rect_filled(
        half,
        2.0,
        Color32::from_rgba_unmultiplied(0xf0, 0x8a, 0x24, 70),
    );
    let half = Rect::from_min_max(Pos2::new(rect.center().x, rect.top()), rect.max);
    painter.rect_filled(
        half,
        2.0,
        Color32::from_rgba_unmultiplied(0x2a, 0xa1, 0x98, 70),
    );
    let cx = rect.center().x;
    painter.line_segment(
        [Pos2::new(cx, rect.top()), Pos2::new(cx, rect.bottom())],
        Stroke::new(1.0, GRID),
    );
    let hx = rect.left() + xfade * rect.width();
    let handle = Rect::from_center_size(
        Pos2::new(hx, rect.center().y),
        Vec2::new(14.0, rect.height() + 6.0),
    );
    painter.rect_filled(handle, 3.0, AMBER);
    xfade
}

/// A level meter: green to 0.7, amber to 0.9, red above (Mixxx P1: the
/// meters, green/amber/red, no clip).
fn draw_meter(ui: &mut Ui, size: Vec2, level: f32) {
    let (_id, rect) = ui.allocate_space(size);
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, PANEL_BG);
    let h = (level.clamp(0.0, 1.0) * rect.height()).max(0.0);
    let color = if level < 0.7 {
        GREEN
    } else if level < 0.9 {
        AMBER
    } else {
        Color32::from_rgb(0xe2, 0x41, 0x3b)
    };
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - h),
            Vec2::new(rect.width(), h),
        ),
        2.0,
        color,
    );
}
