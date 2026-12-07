//! The DJ LIVE view (spec `memory/dj-live-plano.md` §7, P3): the decks,
//! the stacked waveforms with the shared beat grid, the crossfader, the
//! pitch faders on each deck's outer side with the effective BPM and the
//! bar beside them, and the two modes (Simples, fully interactive; Reborn,
//! with the live racks).
//!
//! The view replaces the rack while DJ mode is on (`App::show` branches
//! to [`App::dj_show`] for the input + paint region); everything after the
//! paint (the MIDI tick, the link sync, the menu bar, the windows) runs as
//! in the rack, so deck A — the rack — keeps working.
//!
//! D-BCD-1 (decided 06/12/2026): in DJ mode the voice/lane is chosen by
//! touch on the screen — a tap on a deck's rack row selects that row as
//! the deck's focus, and a tap on a drum legend selects that voice
//! ([`deck_panel_input`]). Holding SCRATCH + turning the jog does NOT
//! select in DJ mode (in live mode the jog A is the focus selector,
//! `memory/dj-live-bcd.md`).

use std::sync::Arc;
use std::time::Duration;

use egui::{Color32, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

use orb_player::dj::DeckId;

use crate::app::View;
use crate::behavior;
use crate::dj::{Deck, DjEngineCmd, WAVE_COLS};
use crate::embed::Lit;
use crate::link::Link;
use crate::model::Panel;
use crate::palette::{AMBER, INK, SLATE_DARK, SLATE_LINE};
use crate::skin::{Ctl, Frame, Layout, Skin};

/// The waves' colors (spec §7): deck A the spec's orange `#f08a24`,
/// deck B teal ("A laranja, B teal, como o MIX do ORB").
const WAVE_A: Color32 = Color32::from_rgb(0xf0, 0x8a, 0x24);
const WAVE_B: Color32 = Color32::from_rgb(0x2a, 0xa1, 0x98);

/// The width a phone has to be under for the decks to stack (portrait).
const NARROW: f32 = 700.0;

/// The pitch fader's width, and the center column's (crossfader + master).
const PITCH_W: f32 = 40.0;
const CENTER_W: f32 = 132.0;

impl crate::app::App {
    /// The DJ engines' per-frame work: the snapshots, the drain of
    /// `pending_cmds`, the mix and the transport. Called from `App::show`
    /// every frame, before the view paints.
    pub(crate) fn dj_frame(&mut self) {
        if !self.dj.active && !self.dj_engines.exiting() {
            return;
        }
        // the rack opened another song in DJ mode (LoadPrev/Next on deck
        // A, or any open the guard let through): deck A is a copy — re-copy
        // it, keeping the performance state (P3.6)
        if self.dj.active {
            let key = self.rack_key();
            if self.dj_engines.last_rack_key.as_deref() != Some(key.as_str()) {
                let title = self.doc.name();
                let tempo = self.panel.transport.tempo;
                let tracks = self.rack_tracks();
                #[cfg(target_arch = "wasm32")]
                let collection_path = self
                    .doc
                    .path
                    .as_ref()
                    .and_then(|p| crate::web::collection_path_of(p));
                #[cfg(not(target_arch = "wasm32"))]
                let collection_path = None;
                self.dj_engines.refresh_deck_a(
                    &mut self.dj,
                    title,
                    tempo,
                    &tracks,
                    collection_path,
                );
                self.dj_engines.last_rack_key = Some(key);
            }
        }
        let tempo = self.panel.transport.tempo;
        if let Some(msg) = self
            .dj_engines
            .frame(&mut self.dj, self.link.as_mut(), tempo)
        {
            self.status = Some(msg);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.dj_engines
            .frame_native(&mut self.dj, self.audio.as_mut());
        #[cfg(target_arch = "wasm32")]
        self.dj_engines.frame_web(&mut self.dj);
        // the collection steps the drain queued (deck, direction)
        for (deck, dir) in self.dj_engines.take_load_requests() {
            self.dj_load_step(deck, dir);
        }
        if let Some(msg) = self.dj_engines.take_status() {
            self.status = Some(msg);
        }
    }

    /// Enter DJ mode (P3 §6): deck A copies the rack's current song, the
    /// controller's note map goes on, and the web second node starts.
    pub(crate) fn dj_enter(&mut self) {
        if self.dj.active {
            return;
        }
        // the DJ view replaces the rack (and its focus)
        self.focus = None;
        let title = self.doc.name();
        let tempo = self.panel.transport.tempo;
        let tracks = self.rack_tracks();
        self.dj_engines.enter(&mut self.dj, &title, tempo, &tracks);
        self.dj_engines.last_rack_key = Some(self.rack_key());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(midi) = self.midi.as_mut() {
            midi.set_dj_note_map(self.dj.note_map());
        }
        #[cfg(target_arch = "wasm32")]
        if let Err(e) = self.dj_engines.enter_web(&self.dj) {
            self.fail(e);
        }
    }

    /// The rack's song as deck A's bars: the rack's tracks are `seq::Event`s
    /// (tick i32); the deck counts bars from `song::TrackEvent`s (tick u32)
    /// — convert, clamped at 0. Empty without a player.
    fn rack_tracks(&self) -> [Vec<orb_engine::song::TrackEvent>; 9] {
        let mut t: [Vec<orb_engine::song::TrackEvent>; 9] = Default::default();
        if let Some(l) = self.link.as_ref() {
            for (i, track) in l.loaded_tracks().iter().enumerate() {
                t[i] = track
                    .iter()
                    .map(|e| orb_engine::song::TrackEvent {
                        tick: e.tick.max(0) as u32,
                        ctrl: e.ctrl,
                        value: e.value,
                    })
                    .collect();
            }
        }
        t
    }

    /// What identifies the rack's song for deck A's copy: its path and
    /// name. A Save As changes the path (a harmless re-copy); an open
    /// changes both.
    fn rack_key(&self) -> String {
        format!("{:?}|{}", self.doc.path, self.doc.name())
    }

    /// Exit DJ mode (P3 §6): the decks are dropped, the rack comes back
    /// untouched, the controller's note map goes off.
    pub(crate) fn dj_exit(&mut self) {
        if !self.dj.active {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let slot = self.audio.as_ref().and_then(|c| c.dj_slot());
            self.dj_engines.exit_take_back(slot);
            if let Some(midi) = self.midi.as_mut() {
                midi.set_dj_note_map(Vec::new());
            }
        }
        self.dj_engines.exit(&mut self.dj);
    }

    /// A collection step the drain queued (deck, direction): deck A opens
    /// into the rack, deck B through the fetch. The standalone app has no
    /// collection index, so it says so (a follow-up).
    fn dj_load_step(&mut self, deck: DeckId, dir: i32) {
        #[cfg(target_arch = "wasm32")]
        {
            let current = self.dj.deck(deck).collection_path.clone();
            match crate::web::collection_step(current.as_deref(), dir) {
                Some((path, _)) => match deck {
                    DeckId::A => self.web_fetch_and_open(&path),
                    DeckId::B => self.web_fetch_and_open_deck(&path),
                },
                None => {
                    self.status = Some("DJ: no collection song to step to".into());
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (deck, dir);
            self.status = Some(
                "DJ: the collection step needs the web collection (standalone: LOAD a file)".into(),
            );
        }
    }

    /// The DJ LIVE screen (P3 §7): the header, the stacked waveforms, and
    /// the decks — side by side on the desktop, stacked on the phone — with
    /// the pitch fader on each deck's outer side and the effective BPM and
    /// the bar beside it.
    pub(crate) fn dj_show(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
        // deck B's held control, reset every frame as the rack's is in `App::show`
        self.dj_engines.panel_b().held = None;
        // ‹ Back, top-left below the menu bar, never over the decks
        let back = Rect::from_min_size(area.min + Vec2::new(12.0, 12.0), Vec2::new(96.0, 28.0));
        if ui.put(back, egui::Button::new("‹ Back")).clicked() {
            self.dj_exit();
            return;
        }
        self.dj_header(ui, area);
        let top = area.min.y + 48.0;
        let waves = Rect::from_min_max(
            Pos2::new(area.min.x + 8.0, top),
            Pos2::new(area.max.x - 8.0, top + 124.0),
        );
        self.dj_waves(ui, waves);
        let decks = Rect::from_min_max(
            Pos2::new(area.min.x + 8.0, top + 132.0),
            Pos2::new(area.max.x - 8.0, area.max.y - 8.0),
        );
        if decks.height() <= 0.0 || decks.width() <= 0.0 {
            return;
        }
        if area.width() < NARROW {
            self.dj_decks_stacked(ui, decks, ppp, skin, layout, now);
        } else {
            self.dj_decks_side_by_side(ui, decks, ppp, skin, layout, now);
        }
    }

    /// The header: the title, the mode toggle (Simples / Reborn) and the
    /// controller choice (None / BCD3000 / BCD2000).
    fn dj_header(&mut self, ui: &mut Ui, area: Rect) {
        let rect = Rect::from_min_size(
            area.min + Vec2::new(116.0, 8.0),
            Vec2::new(area.width() - 128.0, 32.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("DJ LIVE").strong());
                ui.separator();
                let simple = ui
                    .selectable_label(!self.dj.reborn_mode, "Simples")
                    .clicked();
                let reborn = ui.selectable_label(self.dj.reborn_mode, "Reborn").clicked();
                if simple {
                    self.dj.reborn_mode = false;
                }
                if reborn {
                    self.dj.reborn_mode = true;
                }
                ui.separator();
                let mut controller = self.dj.controller;
                egui::ComboBox::from_id_salt("dj-controller")
                    .selected_text(match controller {
                        None => "No controller",
                        Some(crate::dj::DjController::Bcd3000) => "BCD3000",
                        Some(crate::dj::DjController::Bcd2000) => "BCD2000",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut controller, None, "No controller");
                        ui.selectable_value(
                            &mut controller,
                            Some(crate::dj::DjController::Bcd3000),
                            "BCD3000",
                        );
                        ui.selectable_value(
                            &mut controller,
                            Some(crate::dj::DjController::Bcd2000),
                            "BCD2000",
                        );
                    });
                if controller != self.dj.controller {
                    self.dj.controller = controller;
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(midi) = self.midi.as_mut() {
                        midi.set_dj_note_map(self.dj.note_map());
                    }
                }
            });
        });
    }

    /// The stacked waveforms (spec §2.2): A over B, same time scale, bar
    /// grid, playhead.
    fn dj_waves(&self, ui: &mut Ui, rect: Rect) {
        let h = (rect.height() - 8.0) / 2.0;
        let ra = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
        let rb = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + h + 8.0),
            Vec2::new(rect.width(), h),
        );
        waveform(ui, ra, &self.dj.deck_a, WAVE_A, "A");
        waveform(ui, rb, &self.dj.deck_b, WAVE_B, "B");
    }

    /// The decks side by side (desktop): the pitch fader on each deck's
    /// outer side, the crossfader + master between them.
    fn dj_decks_side_by_side(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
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
        self.dj_pitch_column(ui, pa, DeckId::A);
        self.dj_deck(ui, da, DeckId::A, ppp, skin, layout, now);
        self.dj_center(ui, center);
        self.dj_deck(ui, db, DeckId::B, ppp, skin, layout, now);
        self.dj_pitch_column(ui, pb, DeckId::B);
    }

    /// The decks stacked (phone): the pitch fader on each deck's outer
    /// edge — A on the left, B on the right — and the crossfader between
    /// them. In Reborn mode the deck that is not playing collapses to a
    /// visor (title + PLAY) when both racks do not fit.
    fn dj_decks_stacked(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
        let h = (rect.height() - 44.0) / 2.0;
        let ra = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
        let xf = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + h + 4.0),
            Vec2::new(rect.width(), 36.0),
        );
        let rb = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + h + 44.0),
            Vec2::new(rect.width(), h),
        );
        let narrow_reborn = self.dj.reborn_mode;
        let visor_a = narrow_reborn && !self.dj.deck_a.playing && self.dj.deck_b.playing;
        let visor_b = narrow_reborn && !self.dj.deck_b.playing && self.dj.deck_a.playing;
        // deck A: pitch on the left edge
        let pa = Rect::from_min_size(ra.min, Vec2::new(PITCH_W, ra.height()));
        let da = Rect::from_min_size(
            Pos2::new(ra.min.x + PITCH_W + 4.0, ra.min.y),
            Vec2::new(ra.width() - PITCH_W - 4.0, ra.height()),
        );
        self.dj_pitch_column(ui, pa, DeckId::A);
        if visor_a {
            self.dj_visor(ui, da, DeckId::A);
        } else {
            self.dj_deck(ui, da, DeckId::A, ppp, skin, layout, now);
        }
        // the crossfader + master ride between the decks on the phone
        self.dj_center(ui, xf);
        // deck B: pitch on the right edge
        let db = Rect::from_min_size(rb.min, Vec2::new(rb.width() - PITCH_W - 4.0, rb.height()));
        let pb = Rect::from_min_size(
            Pos2::new(rb.max.x - PITCH_W, rb.min.y),
            Vec2::new(PITCH_W, rb.height()),
        );
        if visor_b {
            self.dj_visor(ui, db, DeckId::B);
        } else {
            self.dj_deck(ui, db, DeckId::B, ppp, skin, layout, now);
        }
        self.dj_pitch_column(ui, pb, DeckId::B);
    }

    /// A collapsed deck (phone Reborn): the title and PLAY, nothing else.
    fn dj_visor(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                let title = self.dj.deck(id).title.clone().unwrap_or_default();
                ui.label(RichText::new(format!("{} — {}", id_name(id), title)).strong());
                if ui.button("PLAY").clicked() {
                    self.dj.deck_mut(id).toggle_play();
                }
                if ui.button("LOAD").clicked() {
                    self.dj_open_deck(id);
                }
            });
        });
    }

    /// One deck: the transport strip, then the Simple card or the live
    /// rack (Reborn).
    #[allow(clippy::too_many_arguments)]
    fn dj_deck(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        id: DeckId,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
        let strip_h = 36.0;
        let strip = Rect::from_min_size(rect.min, Vec2::new(rect.width(), strip_h));
        let body = Rect::from_min_size(
            Pos2::new(rect.min.x, rect.min.y + strip_h + 4.0),
            Vec2::new(rect.width(), rect.height() - strip_h - 4.0),
        );
        self.dj_transport_strip(ui, strip, id);
        if self.dj.reborn_mode {
            self.dj_rack(ui, body, id, ppp, skin, layout, now);
        } else {
            self.dj_card(ui, body, id);
        }
    }

    /// The deck's transport strip: LOAD, PLAY, CUE, SYNC, nudge.
    fn dj_transport_strip(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                if ui.button("LOAD").clicked() {
                    self.dj_open_deck(id);
                }
                let playing = self.dj.deck(id).playing;
                if ui.selectable_label(playing, "PLAY").clicked() {
                    self.dj.deck_mut(id).toggle_play();
                }
                let cue = self.dj.deck(id).cue;
                if ui.selectable_label(cue, "CUE").clicked() {
                    self.dj.deck_mut(id).cue = !cue;
                }
                let synced = self.dj.deck(id).synced;
                if ui.selectable_label(synced, "SYNC").clicked() {
                    self.dj.sync_deck(id);
                }
                if ui.button("−").clicked() {
                    self.dj.deck_mut(id).nudge(-1);
                }
                if ui.button("+").clicked() {
                    self.dj.deck_mut(id).nudge(1);
                }
                // the collection (spec §5): the previous/next song, from
                // the deck's song — or the first one, from an empty deck
                if ui
                    .button("‹")
                    .on_hover_text("Previous song in the collection")
                    .clicked()
                {
                    self.dj
                        .deck_mut(id)
                        .pending_cmds
                        .push(DjEngineCmd::LoadPrev);
                }
                if ui
                    .button("›")
                    .on_hover_text("Next song in the collection")
                    .clicked()
                {
                    self.dj
                        .deck_mut(id)
                        .pending_cmds
                        .push(DjEngineCmd::LoadNext);
                }
            });
        });
    }

    /// LOAD for a deck: deck A opens into the rack (the normal open), deck
    /// B opens its own browser — the file dialog natively, the file picker
    /// on the web (spec §5); the collection comes from the ‹ › buttons
    /// (LoadPrev/LoadNext).
    fn dj_open_deck(&mut self, id: DeckId) {
        match id {
            DeckId::A => self.open_browser(crate::browser::Mode::OpenSong),
            #[cfg(not(target_arch = "wasm32"))]
            DeckId::B => self.open_browser(crate::browser::Mode::OpenDeck(DeckId::B)),
            #[cfg(target_arch = "wasm32")]
            DeckId::B => crate::web::pick(crate::web::Pick::DeckSong),
        }
    }

    /// The Simple deck card: the title, the file BPM, the state (spec
    /// §2.2: playing/paused, SYNC and its master), the progress bar and
    /// the gain — a vertical drag, as §7 wants for the faders.
    fn dj_card(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        // the card's values, copied out first: the closure below writes the
        // gain back through `deck_mut`, so it cannot hold a `&Deck` too
        let deck = self.dj.deck(id);
        let title = deck.title.clone().unwrap_or_else(|| "— empty —".into());
        let file_bpm = deck.file_bpm;
        let total_bars = deck.total_bars;
        let mut gain = deck.gain;
        let effective = deck.effective_bpm();
        let bar = deck.tick / orb_engine::song::TICKS_PER_BAR + 1;
        let progress = if total_bars > 0 {
            deck.tick as f32 / (total_bars * orb_engine::song::TICKS_PER_BAR) as f32
        } else {
            0.0
        };
        let state = if deck.playing { "playing" } else { "paused" };
        let sync = if deck.synced {
            format!("synced to {}", id_name(id.other()))
        } else {
            "not synced".to_string()
        };
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong());
                ui.label(format!("{file_bpm:.1} BPM · {total_bars} bars"));
                ui.label(format!("{state} · {sync}"));
                ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)));
                ui.horizontal(|ui| {
                    ui.label("GAIN");
                    let (_id, rect) = ui.allocate_space(Vec2::new(24.0, 80.0));
                    let ng = vertical_drag_fader(ui, rect, id, "gain", gain, None);
                    if ng != gain {
                        gain = ng;
                        self.dj.deck_mut(id).gain = gain;
                    }
                });
                ui.label(format!(
                    "effective {effective:.1} BPM · bar {bar}/{}",
                    total_bars.max(1),
                ));
            });
        });
    }

    /// The live rack of a deck (Reborn): deck A is the App's rack, deck B
    /// its own. The focused input covers knobs, faders, switches, chanled,
    /// sololed, stepled and strips; the pattern editors, the GENERATE menu,
    /// the keyboard and the strip editing stay with the main rack.
    #[allow(clippy::too_many_arguments)]
    fn dj_rack(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        id: DeckId,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
        let view = View::fit_size(rect, ppp, layout.size);
        match id {
            DeckId::A => {
                let pressed = self.panel_input(ui, &view, layout);
                // the rack's row focus, as in `App::show` (the main
                // `focus_click` is off in DJ mode)
                self.focus_click(ui, &view, layout);
                let hidden = |c: &Ctl| self.hidden(&c.id) || self.panel.hidden(c);
                let lit = Lit::default();
                let frame = Frame {
                    panel: &self.panel,
                    pressed: &pressed,
                    now,
                    lit: &lit,
                    plugin: self.is_plugin(),
                    hidden: &hidden,
                    logo_t: None,
                    mod_name: &self.doc.mod_name,
                    splash: None,
                };
                skin.paint(ui, &view, &frame);
            }
            DeckId::B => {
                let (link, panel) = self.dj_engines.link_and_panel_b();
                let pressed = deck_panel_input(ui, &view, layout, panel, link, DeckId::B);
                // before the panel borrow: `is_plugin` needs `&self`, which
                // the `hidden` closure's borrow of the panel forbids below.
                let plugin = self.is_plugin();
                let panel = self.dj_engines.panel_b();
                let hidden = |c: &Ctl| panel.hidden(c);
                let lit = Lit::default();
                let frame = Frame {
                    panel: &*panel,
                    pressed: &pressed,
                    now,
                    lit: &lit,
                    plugin,
                    hidden: &hidden,
                    logo_t: None,
                    mod_name: "",
                    splash: None,
                };
                skin.paint(ui, &view, &frame);
            }
        }
    }

    /// The pitch column: the effective BPM on top, the vertical fader in
    /// the middle, the bar at the bottom. The labels are painted, not laid
    /// out, so they never overlap the fader.
    fn dj_pitch_column(&mut self, ui: &mut Ui, rect: Rect, id: DeckId) {
        let deck = self.dj.deck(id);
        let bpm = format!("{:.1}", deck.effective_bpm());
        let bar = format!(
            "{}/{}",
            deck.tick / orb_engine::song::TICKS_PER_BAR + 1,
            deck.total_bars.max(1)
        );
        let pitch = deck.pitch;
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.center().x, rect.min.y + 13.0),
            egui::Align2::CENTER_CENTER,
            bpm,
            egui::FontId::proportional(12.0),
            INK,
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
            self.dj.deck_mut(id).pitch = np;
        }
    }

    /// The center column (desktop): the crossfader, the master, split cue.
    fn dj_center(&mut self, ui: &mut Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.vertical_centered(|ui| {
                ui.label("XFADE");
                let mut x = self.dj.xfade;
                let r = Rect::from_min_size(
                    Pos2::new(rect.min.x + 8.0, ui.cursor().min.y),
                    Vec2::new(rect.width() - 16.0, 22.0),
                );
                let nx = crossfader(ui, r, x);
                if nx != x {
                    x = nx;
                    self.dj.xfade = x;
                }
                ui.add_space(26.0);
                ui.label("MASTER");
                let mut master = self.dj.master;
                if ui
                    .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    self.dj.master = master;
                }
                ui.checkbox(&mut self.dj.split_cue, "Split cue");
            });
        });
    }
}

/// "A" or "B".
fn id_name(id: DeckId) -> &'static str {
    match id {
        DeckId::A => "A",
        DeckId::B => "B",
    }
}

/// One deck's waveform: the peaks, the bar grid, the playhead. Both waves
/// share the time scale (spec §2.2), so the kicks fall in the same columns
/// when the decks are synced.
fn waveform(ui: &mut Ui, rect: Rect, deck: &Deck, color: Color32, label: &str) {
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, SLATE_DARK);
    let bars = deck.total_bars.max(1);
    for b in 1..bars {
        let x = rect.left() + rect.width() * b as f32 / bars as f32;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, SLATE_LINE),
        );
    }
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
    // the playhead, at the tick's exact fraction of the content
    let total = (bars * orb_engine::song::TICKS_PER_BAR) as f32;
    let x = rect.left() + rect.width() * (deck.tick as f32 / total.max(1.0)).clamp(0.0, 1.0);
    painter.line_segment(
        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
        Stroke::new(2.0, Color32::WHITE),
    );
    painter.text(
        rect.left_top() + Vec2::new(6.0, 4.0),
        egui::Align2::LEFT_TOP,
        format!("{} — {}", label, deck.title.clone().unwrap_or_default()),
        egui::FontId::proportional(12.0),
        INK,
    );
}

/// A vertical drag fader: the value `t` (0 at the bottom .. 1 at the
/// top) follows the pointer; `detent` (in the same 0..1 space, if any)
/// snaps to its position. Returns the value the control should have.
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
        egui::Id::unique(("dj-vfader", id_name(deck), kind)),
        Sense::click_and_drag(),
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
    painter.rect_filled(rect, 2.0, SLATE_DARK);
    if let Some(d) = detent {
        let cy = rect.bottom() - d * rect.height();
        painter.line_segment(
            [Pos2::new(rect.left(), cy), Pos2::new(rect.right(), cy)],
            Stroke::new(1.0, SLATE_LINE),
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

/// A horizontal crossfader: drag sets the mix 0 (all A) .. 1 (all B).
fn crossfader(ui: &mut Ui, rect: Rect, xfade: f32) -> f32 {
    let mut xfade = xfade;
    let r = ui.interact(rect, egui::Id::unique("dj-xfade"), Sense::click_and_drag());
    if r.is_pointer_button_down_on()
        && let Some(p) = ui.input(|i| i.pointer.latest_pos())
    {
        xfade = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, SLATE_DARK);
    let cx = rect.center().x;
    painter.line_segment(
        [Pos2::new(cx, rect.top()), Pos2::new(cx, rect.bottom())],
        Stroke::new(1.0, SLATE_LINE),
    );
    let hx = rect.left() + xfade * rect.width();
    let handle = Rect::from_center_size(
        Pos2::new(hx, rect.center().y),
        Vec2::new(14.0, rect.height() + 6.0),
    );
    painter.rect_filled(handle, 3.0, AMBER);
    xfade
}

/// One deck's rack input (P3): the knobs, faders, switches, chanled,
/// sololed, stepled, repeat/wind and strips of `layout` at `view`, on
/// `panel` — the same gestures as the main rack's `App::panel_input`,
/// but on the deck's own panel and link, and with every egui id tagged
/// with the deck so deck B's rack never collides with deck A's.
///
/// What stays with the main rack (a follow-up front, not decided alone):
/// the pattern editors, the GENERATE menu (here RNDM only flips the
/// panel state), the keyboard and the strip editing.
///
/// D-BCD-1 (decided 06/12/2026): the voice/lane is chosen by touch —
/// a tap on a drum legend selects that voice (`deck_instrument_selection`)
/// and a tap on a row selects that row as the deck's focus
/// (`deck_focus_tap`), the same as the main rack's `focus_click`.
pub fn deck_panel_input(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    mut link: Option<&mut Link>,
    id: DeckId,
) -> Vec<bool> {
    let now = ui.input(|i| i.time);
    let mut pressed = vec![false; layout.controls.len()];
    for (n, c) in layout.controls.iter().enumerate() {
        if !panel.hidden(c) {
            pressed[n] = deck_control(
                ui,
                view,
                Placed { c, n, deck: id },
                now,
                panel,
                link.as_deref_mut(),
            );
        }
    }
    deck_strips(ui, view, layout, panel, id);
    deck_instrument_selection(ui, view, layout, panel, id);
    deck_focus_tap(ui, view, layout, panel, link);
    pressed
}

/// A control of the deck's rack, in the layout's order (which is the
/// order egui hit-tests them in). Returns whether it shows pressed.
fn deck_control(
    ui: &mut Ui,
    view: &View,
    p: Placed,
    now: f64,
    panel: &mut Panel,
    link: Option<&mut Link>,
) -> bool {
    let c = p.c;
    match c.kind.as_str() {
        "area" | "steps" | "display" | "led" | "meter" | "modview" | "label" | "kit" => false,
        "knob" | "lfoknob" => {
            deck_knob(ui, view, p, panel, link);
            false
        }
        "fader" => {
            deck_fader(ui, view, p, panel);
            false
        }
        // the menu's Collapse toggles the same way; the deck has no owner
        "collapse" => false,
        kind => {
            let r = hit(ui, p, view);
            let down = r.is_pointer_button_down_on();
            match kind {
                "repeat" | "wind" => deck_repeat(ui, p, &r, panel),
                // the MIX column's activity LED mutes its channel, the C
                // key flips its dedicated compressor (the ORB-338X fork's)
                "chanled" | "ccompkey" | "sololed" => {
                    if first_press(ui, p, &r) {
                        panel.press(&c.id, now);
                    }
                }
                // the LFO mode button's left half toggles the tempo sync,
                // the right half flips the wave (the ORB-338X fork's `lfo.rs`)
                "lfomode" => {
                    if first_press(ui, p, &r) {
                        let half = u8::from(
                            r.interact_pointer_pos()
                                .map(|pos| view.to_panel(pos).x)
                                .unwrap_or(0.0)
                                > c.x + c.w / 2.0,
                        );
                        panel.press_lfo_mode(&c.id, half);
                    }
                }
                // a step LED chooses the edit step (the ORB-338X fork's `model.rs`)
                "stepled" => {
                    if first_press(ui, p, &r)
                        && let Some(i) = c
                            .name()
                            .strip_prefix("stepled")
                            .and_then(|n| n.parse::<usize>().ok())
                            .filter(|&i| (1..=16).contains(&i))
                    {
                        let k = crate::model::index_of(&c.section, "tb303_")
                            .unwrap_or(0)
                            .min(1);
                        panel.synth[k].choose_edit_step(i - 1);
                    }
                }
                "switch" | "toggle" | "radio" | "trigger" | "grid" => {
                    if first_press(ui, p, &r) {
                        // the GENERATE menu stays with the main rack: here
                        // the button only flips the panel state
                        panel.press(&c.id, now);
                    }
                }
                // a click anywhere on a two-position switch flips the
                // position it shows
                "hswitch" | "vswitch" if first_press(ui, p, &r) => {
                    let v = 1 - panel.switch_position(&c.id);
                    panel.set_switch(&c.id, v);
                }
                _ => {}
            }
            down
        }
    }
}

/// A knob: a vertical drag over the skin's `span` for the full range (5
/// times with Shift held at mouse down), no jump; a double click resets
/// it to its value in a new empty song.
fn deck_knob(ui: &mut Ui, view: &View, placed: Placed, panel: &mut Panel, link: Option<&mut Link>) {
    let c = placed.c;
    let r = hit(ui, placed, view);
    let (id, mut g) = gesture(ui, placed);
    let down = r.is_pointer_button_down_on();
    if r.hovered() || down {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if down {
        // a MIX column knob holds its canonical id, so the engine's adopts
        // of it (which carry the canonical id) do not fight the drag
        panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
        if !g.down {
            // mouse down grabs the knob where it is (no jump); Shift now
            // means fine
            g.p0 = panel.knob(&c.id);
            g.y0 = press_origin(ui, view).map_or(0.0, |p| p.y);
            g.fine = ui.input(|i| i.modifiers.shift);
        }
        if let Some(p) = pointer(ui, view) {
            let v = behavior::knob_drag(g.p0, g.y0, p.y, c.knob_span(), g.fine);
            panel.set_knob(&c.id, v);
        }
    }
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
    if r.double_clicked()
        && let Some(v) = link.as_deref().and_then(|l| l.knob_default(&c.id))
    {
        panel.set_knob(&c.id, behavior::knob_from_engine(v as i32));
    }
}

/// A fader: a press off the handle jumps the handle's center to the
/// pointer, then the handle follows the drag (the skin's track and
/// handle).
fn deck_fader(ui: &mut Ui, view: &View, placed: Placed, panel: &mut Panel) {
    let c = placed.c;
    let r = hit(ui, placed, view);
    let (id, mut g) = gesture(ui, placed);
    let f = c.fader();
    let down = r.is_pointer_button_down_on();
    if down {
        // a MIX column fader holds its canonical id (see `deck_knob`)
        panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
        if !g.down {
            let y = press_origin(ui, view).map_or(0.0, |p| p.y) - c.y;
            let p = panel.fader(&c.id);
            if !behavior::fader_on_handle(p, y, &f) {
                panel.set_fader(&c.id, behavior::fader_jump(y, &f));
            }
            g.p0 = panel.fader(&c.id);
            g.y0 = y + c.y;
        }
        if let Some(p) = pointer(ui, view) {
            panel.set_fader(&c.id, behavior::fader_drag(g.p0, g.y0, p.y, &f));
        }
    }
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
}

/// Repeat and wind buttons: one step at mouse down, then the held-button
/// schedule.
fn deck_repeat(ui: &Ui, p: Placed, r: &Response, panel: &mut Panel) {
    let c = p.c;
    let (id, mut g) = gesture(ui, p);
    let down = r.is_pointer_button_down_on();
    let time = ui.input(|i| i.time);
    if down && !g.down {
        g.t0 = time;
        g.taken = 0;
    }
    g.down = down;
    if down {
        let t = ((time - g.t0) * 1000.0) as u32;
        let total = 1 + behavior::repeat_extra_steps(t);
        while g.taken < total {
            panel.arrow(&c.id);
            g.taken += 1;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
    ui.data_mut(|d| d.insert_temp(id, g));
}

/// The step strips of the two drum machines and the 3-M4T1C: press sets
/// the step to the opposite (808) or the cycled value (909, sampler) and
/// a drag paints every crossed step with that value.
fn deck_strips(ui: &mut Ui, view: &View, layout: &Layout, panel: &mut Panel, deck: DeckId) {
    for (n, s) in layout.strips.iter().enumerate() {
        let is808 = s.section == "tr808";
        let is_sampler = s.section == "ondamoler";
        let rect = view.rect(s.x, s.y, s.w, s.h);
        // keyed by the deck too, so a skin may show a strip twice
        let r = ui.interact(
            rect,
            egui::Id::unique(("dj-hit", "strip", id_name(deck), &s.id, n)),
            Sense::click_and_drag(),
        );
        let gid = egui::Id::unique(("dj-gesture", "strip", id_name(deck), &s.id, n));
        let mut g: Gesture = ui.data(|d| d.get_temp(gid)).unwrap_or_default();
        let down = r.is_pointer_button_down_on();
        if down {
            let Some(p) = (if g.down {
                pointer(ui, view)
            } else {
                press_origin(ui, view)
            }) else {
                continue;
            };
            if let Some(step) = behavior::strip_step(s.x, s.cell(), p.x) {
                let step = step as i32;
                if !g.down {
                    g.new_value = if is808 {
                        u8::from(!panel.steps808[panel.inst808][step as usize])
                    } else if is_sampler {
                        // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                        let m = ui.input(|i| behavior::step_mods(i.modifiers));
                        panel.step_sampler_new_value(step as usize, m)
                    } else {
                        // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                        let m = ui.input(|i| behavior::step_mods(i.modifiers));
                        panel.step909_new_value(step as usize, m)
                    };
                    g.last_step = step;
                }
                // every step crossed since the last frame
                let (a, b) = (g.last_step.min(step), g.last_step.max(step));
                for s in a..=b {
                    if is808 {
                        panel.set_step808(s as usize, g.new_value != 0);
                    } else if is_sampler {
                        panel.set_step_sampler(s as usize, g.new_value);
                    } else {
                        panel.set_step909(s as usize, g.new_value);
                    }
                }
                g.last_step = step;
            }
        }
        g.down = down;
        ui.data_mut(|d| d.insert_temp(gid, g));
    }
}

/// The drum machines' legends and name rows select the instrument (D-BCD-1:
/// the voice/lane is chosen by touch in DJ mode); dragging keeps
/// selecting, over all of the machine's hit areas.
fn deck_instrument_selection(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    deck: DeckId,
) {
    for (n, a) in layout.selects.iter().enumerate() {
        let rect = view.rect(a.x, a.y, a.w, a.h);
        let r = ui.interact(
            rect,
            egui::Id::unique(("dj-hit", "select", id_name(deck), &a.id, n)),
            Sense::click_and_drag(),
        );
        if !r.is_pointer_button_down_on() {
            continue;
        }
        let Some(p) = pointer(ui, view) else {
            continue;
        };
        if let Some(i) = layout.select_hit(&a.section, p) {
            panel.select_instrument(a.section == "tr808", i);
        }
    }
}

/// A click anywhere inside a row gives the row the focus (D-BCD-1: the
/// voice/lane is chosen by touch in DJ mode) — the deck's `focus_click`.
fn deck_focus_tap(
    ui: &Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    link: Option<&mut Link>,
) {
    let pressed = ui.input(|i| {
        i.pointer
            .button_pressed(egui::PointerButton::Primary)
            .then(|| i.pointer.press_origin())
            .flatten()
    });
    if let Some(p) = pressed {
        // a press on a window, a menu or any other layer over the panel is
        // not the panel's (task-235)
        if ui.ctx().layer_id_at(p).is_some_and(|l| l != ui.layer_id()) {
            return;
        }
        let p = view.to_panel(p);
        if let Some(r) = layout.row_at(p) {
            panel.focus = r;
        }
        // the logo plays the mod's startup sound, whatever the preference
        if layout.on_logo(p)
            && let Some(link) = link
        {
            link.startup_sound();
        }
    }
}

/// A control of the layout, with its index and its deck (the deck tags
/// the egui ids, so the two racks never collide).
#[derive(Clone, Copy)]
struct Placed<'a> {
    c: &'a Ctl,
    n: usize,
    deck: DeckId,
}

/// A drag's state, kept in egui's temp data between frames.
#[derive(Clone, Copy, Default)]
struct Gesture {
    down: bool,
    p0: i32,
    y0: f32,
    fine: bool,
    t0: f64,
    taken: u32,
    new_value: u8,
    last_step: i32,
}

fn gesture(ui: &Ui, p: Placed) -> (egui::Id, Gesture) {
    let id = egui::Id::unique(("dj-gesture", id_name(p.deck), &p.c.kind, &p.c.id, p.n));
    (id, ui.data(|d| d.get_temp(id)).unwrap_or_default())
}

fn hit(ui: &mut Ui, p: Placed, view: &View) -> Response {
    let c = p.c;
    ui.interact(
        view.rect(c.x, c.y, c.w, c.h),
        egui::Id::unique(("dj-hit", id_name(p.deck), &c.kind, &c.id, p.n)),
        Sense::click_and_drag(),
    )
}

/// True on the frame the mouse goes down on the control (the action runs
/// at mouse down).
fn first_press(ui: &Ui, p: Placed, r: &Response) -> bool {
    let (id, mut g) = gesture(ui, p);
    let down = r.is_pointer_button_down_on();
    let first = down && !g.down;
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
    first
}

/// The pointer's position in panel coordinates, or nothing when it left
/// the window.
fn pointer(ui: &mut Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.latest_pos())
        .map(|p| view.to_panel(p))
}

/// The position the current press started at, in panel coordinates.
fn press_origin(ui: &mut Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.press_origin())
        .map(|p| view.to_panel(p))
}
