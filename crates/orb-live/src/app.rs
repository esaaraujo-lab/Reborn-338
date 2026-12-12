//! Live PA — performance ao vivo com duas instâncias completas do
//! Reborn, uma de cada lado (A esquerda, B direita), em skin Clássica.
//! Sem interface de DJ e sem modo preto (Elton, 11/12 23:29): abre com
//! os dois Reborns lado a lado dentro da janela de fundo, cada lado uma
//! instância completa em skin Clássica + faixa 707. Carregar música é
//! igual ao standalone: menu Arquivo > Abrir da coleção… (ou Abrir
//! arquivo .rbs… no nativo), sem LOAD lateral nem lista de deck. No
//! celular, pinçar aumenta (zoom) e arrastar move a vista para focar no
//! instrumento; o toque manipula os controles.
//! A área comum é mínima e neutra: tempo/clock, mestre/escrava,
//! dispositivos MIDI, status e Rec (nativo).
//!
//! MIDI/Learn/sync/tocar-junto são o núcleo compartilhado
//! `orb_player::live`, o mesmo do standalone (paridade, Elton 11/12).
//! Na web não há Web MIDI nem Rec — a tela diz isso, sem prometer.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{RichText, Ui};
use orb_live_pa::catalog::{Catalog, CatalogSong, LoadedSong, load_catalog_song};
use orb_live_pa::instance::InstanceId;
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::midi::LiveConfig;
use orb_live_pa::performance::PerfMode;
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::rec::Recorder;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::live::{Destination, SourceConfig, SourceRole};
use orb_player::live::{LiveInstrument, LiveMode, LiveSettings};
use rbm::standard::builtin_samples;

#[cfg(not(target_arch = "wasm32"))]
use crate::learn::LearnUi;

#[cfg(not(target_arch = "wasm32"))]
fn screenshot_frame() -> u64 {
    std::env::var("LIVE_PA_SCREENSHOT_FRAME")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(240)
}

fn data_dir() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("LIVE_DIR")
            .map(PathBuf::from)
            .or_else(|| {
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
    id: InstanceId,
    song: CatalogSong,
    loaded: Result<LoadedSong, String>,
}

/// Zoom limits of the two-instance view (pinch on the phone).
pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(1.0, 4.0)
}

fn initial_zoom() -> f32 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("LIVE_PA_ZOOM")
            .ok()
            .and_then(|v| v.parse().ok())
            .map(clamp_zoom)
            .unwrap_or(1.0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        1.0
    }
}

/// The full display name of a catalog song: its title, else the file name
/// without extension — never empty, never just the BPM (the old web list
/// showed duplicated nameless rows, Elton 11/12 23:29).
pub fn song_display_name(song: &CatalogSong) -> String {
    if let Some(title) = song
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        return title.to_string();
    }
    let base = song.path.rsplit('/').next().unwrap_or(&song.path);
    let stem = base.rsplit_once('.').map_or(base, |(stem, _)| stem);
    if stem.trim().is_empty() {
        song.path.clone()
    } else {
        stem.to_string()
    }
}

/// Dedupe key of the collection dialog: same name + same BPM is the same
/// row shown once (the catalog carries copies of some songs).
pub fn song_dedupe_key(song: &CatalogSong) -> (String, i64) {
    (
        song_display_name(song).to_lowercase(),
        song.bpm.map_or(-1, |b| (b * 10.0).round() as i64),
    )
}

pub struct LiveApp {
    perf: PerfMode,
    #[cfg(not(target_arch = "wasm32"))]
    midi: orb_live_pa::midi::MidiIo,
    #[cfg(not(target_arch = "wasm32"))]
    learn: LearnUi,
    #[cfg(not(target_arch = "wasm32"))]
    config_path: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    source_names: Vec<String>,
    catalog: Option<Arc<Catalog>>,
    catalog_styles: Vec<String>,
    catalog_error: Option<String>,
    catalog_rx: Option<Receiver<Result<Catalog, String>>>,
    loading: [bool; 2],
    load_tx: Sender<LoadDone>,
    load_rx: Receiver<LoadDone>,
    cache_dir: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    rec: Option<Recorder>,
    #[cfg(not(target_arch = "wasm32"))]
    recordings_dir: PathBuf,
    show_midi: bool,
    search: [String; 2],
    style_filter: [Option<String>; 2],
    open_dialog: [bool; 2],
    /// Pinch/button zoom of the two-instance view (1 = both fit).
    zoom: f32,
    tap: orb_player::live::TapTempo,
    status: Option<String>,
    frames: u64,
    #[cfg(not(target_arch = "wasm32"))]
    demo_loaded: bool,
    /// Scanner: guided automatic map generator + map test listen.
    #[cfg(not(target_arch = "wasm32"))]
    generator: Option<orb_player::live::MapGenerator>,
    #[cfg(not(target_arch = "wasm32"))]
    generator_parser: orb_player::midi::Parser,
    #[cfg(not(target_arch = "wasm32"))]
    test_source: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    test_parser: orb_player::midi::Parser,
}

impl LiveApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // No black mode (Elton, 11/12 23:29): light chrome in the Classic
        // panel's cream over the background window (the desk).
        cc.egui_ctx.set_theme(egui::Theme::Light);
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = egui::Color32::from_rgb(0xe8, 0xe2, 0xd4);
        visuals.window_fill = egui::Color32::from_rgb(0xf2, 0xee, 0xe2);
        visuals.extreme_bg_color = egui::Color32::from_rgb(0xff, 0xfc, 0xf4);
        cc.egui_ctx.set_visuals(visuals);
        #[allow(unused_mut)]
        let mut perf = PerfMode::new();
        #[allow(unused_mut)]
        let mut status = None;
        let base = data_dir();
        #[cfg(not(target_arch = "wasm32"))]
        let config_path = base.join("learn.json");
        #[cfg(not(target_arch = "wasm32"))]
        {
            let config = LiveConfig::load(&config_path);
            perf.rig.learn = config.learn;
            for i in 0..2 {
                perf.rig.instances[i].settings = config.settings[i];
            }
            for source in &config.sources {
                perf.rig.set_source_config(source.clone());
            }
            perf.rig.clock_enabled = config.clock_enabled;
            perf.rig.focus_instance = config.focus.min(1);
            perf.set_master(InstanceId::from_index(config.master.min(1)));
            if let Err(e) = perf.enter(Some(builtin_samples())) {
                status = Some(e);
            }
            if status.is_none() {
                status = perf.enter_warning.take();
            }
        }
        let (load_tx, load_rx) = channel();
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
        Self {
            perf,
            #[cfg(not(target_arch = "wasm32"))]
            midi: orb_live_pa::midi::MidiIo::new(),
            #[cfg(not(target_arch = "wasm32"))]
            learn: LearnUi::new(),
            #[cfg(not(target_arch = "wasm32"))]
            config_path,
            #[cfg(not(target_arch = "wasm32"))]
            source_names: Vec::new(),
            catalog: None,
            catalog_styles: Vec::new(),
            catalog_error: None,
            catalog_rx: Some(catalog_rx),
            loading: [false; 2],
            load_tx,
            load_rx,
            cache_dir: base.join("cache"),
            #[cfg(not(target_arch = "wasm32"))]
            rec: None,
            #[cfg(not(target_arch = "wasm32"))]
            recordings_dir: base.join("recordings"),
            show_midi: false,
            search: [String::new(), String::new()],
            style_filter: [None, None],
            open_dialog: [false, false],
            zoom: initial_zoom(),
            tap: orb_player::live::TapTempo::default(),
            status,
            frames: 0,
            #[cfg(not(target_arch = "wasm32"))]
            demo_loaded: false,
            #[cfg(not(target_arch = "wasm32"))]
            generator: None,
            #[cfg(not(target_arch = "wasm32"))]
            generator_parser: orb_player::midi::Parser::default(),
            #[cfg(not(target_arch = "wasm32"))]
            test_source: None,
            #[cfg(not(target_arch = "wasm32"))]
            test_parser: orb_player::midi::Parser::default(),
        }
    }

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
        self.status = self.perf.enter_warning.take().or_else(|| {
            Some("Live PA web: duas instâncias sincronizadas (sem MIDI/Rec no navegador)".into())
        });
        Ok(())
    }

    fn drain_catalog(&mut self) {
        if let Some(rx) = self.catalog_rx.take() {
            match rx.try_recv() {
                Ok(Ok(cat)) => {
                    let mut styles: Vec<String> =
                        cat.songs.iter().filter_map(|s| s.style.clone()).collect();
                    styles.sort();
                    styles.dedup();
                    self.catalog_styles = styles;
                    self.catalog = Some(Arc::new(cat));
                }
                Ok(Err(e)) => self.catalog_error = Some(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => self.catalog_rx = Some(rx),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.catalog_error = Some("a busca do catálogo morreu".into())
                }
            }
        }
        // Screenshot/demo hook (Linux test): load two local diag songs
        // (the VM has no direct route to the catalog) and play both.
        #[cfg(not(target_arch = "wasm32"))]
        if !self.demo_loaded && std::env::var_os("LIVE_PA_DEMO").is_some() {
            self.demo_loaded = true;
            for (id, bytes, title) in [
                (
                    InstanceId::A,
                    include_bytes!("../../../tests/songs/diag/songs/303_two_voices.rbs").as_slice(),
                    "Demo A (303)",
                ),
                (
                    InstanceId::B,
                    include_bytes!("../../../tests/songs/diag/songs/808_bass.rbs").as_slice(),
                    "Demo B (808)",
                ),
            ] {
                if let Ok(source) = rbs::Song::parse(bytes)
                    && let Ok(song) = orb_engine::load::convert(&source)
                {
                    let loaded = LoadedSong {
                        source,
                        song,
                        samples: Some(builtin_samples()),
                        warning: None,
                    };
                    let _ = self.perf.load_instance(id, loaded, title.into(), None);
                }
            }
            let _ = self.perf.play(InstanceId::A);
        }
    }

    fn load_song(&mut self, id: InstanceId, song: &CatalogSong) {
        if self.loading[id.index()] {
            return;
        }
        self.loading[id.index()] = true;
        self.status = Some(format!("Carregando {} …", song.path));
        let tx = self.load_tx.clone();
        let song = song.clone();
        let catalog = self.catalog.as_deref().cloned().unwrap_or_default();
        let cache_dir = self.cache_dir.clone();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let loaded =
                orb_live_pa::catalog::block_on(load_catalog_song(&catalog, &song, &cache_dir));
            let _ = tx.send(LoadDone { id, song, loaded });
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = load_catalog_song(&catalog, &song, &cache_dir).await;
            let _ = tx.send(LoadDone { id, song, loaded });
        });
    }

    fn drain_loads(&mut self) {
        while let Ok(done) = self.load_rx.try_recv() {
            self.loading[done.id.index()] = false;
            match done.loaded {
                Ok(loaded) => {
                    let title = done
                        .song
                        .title
                        .clone()
                        .unwrap_or_else(|| done.song.path.clone());
                    let path = done.song.path.clone();
                    match self.perf.load_instance(done.id, loaded, title, Some(path)) {
                        Ok(warning) => {
                            self.status = warning.or_else(|| {
                                Some(format!("Instância {}: {}", done.id.name(), done.song.path))
                            });
                            #[cfg(not(target_arch = "wasm32"))]
                            if std::env::var_os("LIVE_PA_DEMO").is_some()
                                && self.perf.state.a.is_loaded()
                                && self.perf.state.b.is_loaded()
                                && !self.perf.state.a.playing
                            {
                                let _ = self.perf.play(InstanceId::A);
                            }
                        }
                        Err(e) => self.status = Some(e),
                    }
                }
                Err(e) => self.status = Some(e),
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn persist(&mut self) {
        let mut sources: Vec<SourceConfig> = Vec::new();
        for name in self.source_names.clone() {
            sources.push(self.perf.rig.source_config(&name));
        }
        let config = LiveConfig {
            learn: self.perf.rig.learn.clone(),
            settings: [
                self.perf.rig.instances[0].settings,
                self.perf.rig.instances[1].settings,
            ],
            sources,
            master: self.perf.master().index(),
            focus: self.perf.rig.focus_instance.min(1),
            clock_enabled: self.perf.rig.clock_enabled,
        };
        if let Err(e) = config.save(&self.config_path) {
            self.status = Some(e);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll_midi(&mut self) {
        let (events, removed) = self.midi.poll();
        let mut persist = false;
        for name in removed {
            let (statuses, p) = self.perf.source_removed(&name);
            persist |= p;
            if let Some(s) = statuses.into_iter().last() {
                self.status = Some(s);
            }
        }
        for name in self.midi.input_names() {
            if !self.source_names.contains(&name) {
                self.source_names.push(name.clone());
                let cfg = self.perf.rig.source_config(&name);
                self.status = Some(format!(
                    "MIDI: {name} ({}, destino {})",
                    cfg.role.name(),
                    cfg.destination.name(2)
                ));
            }
        }
        for event in events {
            // Scanner: the generator captures this device's controls
            // instead of playing them; the map test reports what arrives.
            if let Some(generator) = &mut self.generator
                && generator.source == event.source
            {
                let mut msgs = Vec::new();
                self.generator_parser
                    .feed(event.time_us, &event.bytes, &mut msgs);
                for timed in msgs {
                    if generator.capture(timed.event) {
                        self.status = Some(format!(
                            "Mapa: {} de {} controles capturados",
                            generator.captured.len(),
                            generator.steps.len()
                        ));
                    }
                }
                continue;
            }
            if self.test_source.as_deref() == Some(event.source.as_str()) {
                let mut msgs = Vec::new();
                self.test_parser
                    .feed(event.time_us, &event.bytes, &mut msgs);
                for timed in msgs {
                    self.status = Some(format!(
                        "Teste do mapa · {}: {:?}",
                        event.source, timed.event
                    ));
                }
            }
            let (statuses, p) = self.perf.feed(&event.source, event.time_us, &event.bytes);
            persist |= p;
            if let Some(s) = statuses.into_iter().last() {
                self.status = Some(s);
            }
        }
        let now = self.midi.now_us();
        let (statuses, p) = self.perf.tick_clock(now);
        persist |= p;
        if let Some(s) = statuses.into_iter().last() {
            self.status = Some(s);
        }
        if let Some(e) = self.midi.error.take() {
            self.status = Some(e);
        }
        // BCD LEDs only to BCD outputs
        let bcd_names: Vec<String> = self
            .source_names
            .iter()
            .filter(|n| self.perf.rig.source_config(n).role.is_bcd())
            .cloned()
            .collect();
        let leds = self.perf.leds(self.rec.is_some());
        self.midi.send_leds(&leds, &bcd_names);
        if persist {
            self.persist();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn toggle_rec(&mut self) {
        if let Some(rec) = self.rec.take() {
            let stats = rec.stop();
            self.status = Some(match stats.error {
                Some(e) => format!("Rec: {e}"),
                None => format!(
                    "Rec salvo: {} ({} frames, {} clips)",
                    stats.path.display(),
                    stats.frames,
                    stats.clipped
                ),
            });
            return;
        }
        let Some(slot) = self.perf.audio.as_ref().and_then(|a| a.slot()) else {
            self.status = Some("Rec: áudio não está ligado".into());
            return;
        };
        match Recorder::start(&self.recordings_dir, &slot) {
            Ok(rec) => {
                self.status = Some(format!("Gravando {}", rec.path().display()));
                self.rec = Some(rec);
            }
            Err(e) => self.status = Some(format!("Rec: {e}")),
        }
    }

    fn common_bar(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Live PA");
            ui.separator();
            let master = self.perf.master();
            ui.label(format!("Mestre {}", master.name()));
            for id in [InstanceId::A, InstanceId::B] {
                if ui
                    .selectable_label(master == id, format!("Mestre {}", id.name()))
                    .clicked()
                    && master != id
                {
                    self.perf.set_master(id);
                    #[cfg(not(target_arch = "wasm32"))]
                    self.persist();
                }
            }
            let mut bpm = self.perf.master_tempo_milli() as f32 / 1000.0;
            let clock = self.perf.rig.clock_following();
            ui.add_enabled_ui(!clock && bpm > 0.0, |ui| {
                if ui
                    .add(egui::Slider::new(&mut bpm, 40.0..=240.0).text("BPM master"))
                    .changed()
                {
                    self.perf.set_master_tempo((bpm * 1000.0).round() as u32);
                }
            });
            if ui.button("TAP").clicked() {
                let now_ms = (now * 1000.0) as u64;
                if let Some(tapped) = self.tap.tap(now_ms) {
                    self.perf.set_master_tempo(tapped);
                    self.status = Some(format!("TAP {:.1} BPM", tapped as f32 / 1000.0));
                }
            }
            if clock {
                ui.label(
                    RichText::new(format!(
                        "Clock externo {:.1} BPM",
                        self.perf.rig.clock_tempo() as f32 / 1000.0
                    ))
                    .strong(),
                );
            }
            let locked = self.perf.state.phase_locked();
            ui.label(if locked {
                "Sync: fase travada"
            } else if self.perf.state.a.playing && self.perf.state.b.playing {
                "Sync: corrigindo fase"
            } else {
                "Sync: automático ao tocar"
            });
            ui.label(format!("Razão {:.1}×", self.perf.state.ratio));
            let mut master_gain = self.perf.state.master_gain;
            if ui
                .add(egui::Slider::new(&mut master_gain, 0.0..=1.0).text("Master"))
                .changed()
            {
                self.perf.state.master_gain = master_gain;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                if ui
                    .button(if self.rec.is_some() {
                        "■ Rec"
                    } else {
                        "● Rec"
                    })
                    .clicked()
                {
                    self.toggle_rec();
                }
                if let Some(rec) = &self.rec {
                    let s = rec.elapsed().as_secs();
                    ui.label(format!("REC {:02}:{:02}", s / 60, s % 60));
                }
            }
            ui.separator();
            ui.label("Zoom:");
            if ui.button("−").clicked() {
                self.zoom = clamp_zoom(self.zoom / 1.25);
            }
            ui.label(format!("{:.0}%", self.zoom * 100.0));
            if ui.button("+").clicked() {
                self.zoom = clamp_zoom(self.zoom * 1.25);
            }
            if self.zoom > 1.0 && ui.button("Enquadrar").clicked() {
                self.zoom = 1.0;
            }
            if ui
                .selectable_label(self.show_midi, "MIDI / Learn")
                .clicked()
            {
                self.show_midi = !self.show_midi;
            }
        });
        if let Some(status) = &self.status {
            ui.label(status.clone());
        }
        #[cfg(target_arch = "wasm32")]
        ui.label("Web: sem Web MIDI e sem Rec no navegador — MIDI/Learn/Rec são do app nativo.");
    }

    fn column(&mut self, ui: &mut Ui, id: InstanceId, now: f64) {
        let idx = id.index();
        let focused = self.perf.rig.focus_instance == idx;
        let is_master = self.perf.master() == id;
        ui.horizontal_wrapped(|ui| {
            // Load like the standalone: File menu of this instance, no
            // side LOAD button and no deck song list.
            ui.menu_button("Arquivo", |ui| {
                if ui.button("Abrir da coleção…").clicked() {
                    self.open_dialog[idx] = true;
                    ui.close();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Abrir arquivo .rbs…").clicked() {
                    ui.close();
                    self.open_file_dialog(id);
                }
                if self.loading[idx] {
                    ui.spinner();
                }
            });
            ui.heading(format!("Instância {}", id.name()));
            ui.label(if is_master { "MESTRE" } else { "ESCRAVA" });
            if ui.selectable_label(focused, "Foco MIDI").clicked() {
                let instrument = self.perf.rig.instances[idx].focus;
                let mut effects = Vec::new();
                self.perf.rig.set_focus(idx, instrument, &mut effects);
                let _ = self.perf.apply_effects(effects);
                #[cfg(not(target_arch = "wasm32"))]
                self.persist();
            }
            if !is_master && ui.button("Tornar mestre").clicked() {
                self.perf.set_master(id);
                #[cfg(not(target_arch = "wasm32"))]
                self.persist();
            }
        });
        let title = self
            .perf
            .state
            .instance(id)
            .title
            .clone()
            .unwrap_or_else(|| "Sem música — Arquivo > Abrir da coleção…".into());
        ui.label(RichText::new(title).strong());
        ui.horizontal_wrapped(|ui| {
            let playing = self.perf.state.instance(id).playing;
            let pending = self.perf.pending_entry(id);
            let label = if pending {
                "Entra no compasso…"
            } else if playing {
                "⏸ Pause"
            } else {
                "▶ Play"
            };
            if ui.button(label).clicked()
                && let Some(s) = self.perf.toggle(id)
            {
                self.status = Some(s);
            }
            if ui.button("■ Stop").clicked()
                && let Some(s) = self.perf.stop(id)
            {
                self.status = Some(s);
            }
            let bpm = self.perf.state.effective_bpm(id);
            let (bar, total) = self.perf.state.instance(id).bar();
            let (elapsed, remaining) = self.perf.state.instance(id).times(bpm);
            ui.label(format!(
                "{bpm:.1} BPM · compasso {bar}/{total} · {elapsed} / -{remaining}"
            ));
            let mut gain = self.perf.state.instance(id).gain;
            if ui
                .add(egui::Slider::new(&mut gain, 0.0..=1.0).text("Volume"))
                .changed()
            {
                self.perf.state.instance_mut(id).gain = gain;
            }
            let meter = self.perf.state.instance(id).meter;
            ui.add(egui::ProgressBar::new(meter).desired_width(70.0));
        });
        // focus instrument + live mode (same settings as standalone/plugin)
        ui.horizontal_wrapped(|ui| {
            ui.label("Instrumento:");
            for instrument in LiveInstrument::ALL {
                let selected = self.perf.rig.instances[idx].focus == instrument;
                if ui.selectable_label(selected, instrument.name()).clicked() {
                    let mut effects = Vec::new();
                    self.perf.rig.set_focus(idx, instrument, &mut effects);
                    let _ = self.perf.apply_effects(effects);
                }
            }
            let mut mode = self.perf.rig.instances[idx].settings.mode;
            ComboBox::from_id_salt(format!("mode-{idx}"))
                .selected_text(mode.name())
                .show_ui(ui, |ui| {
                    for m in LiveMode::ALL {
                        ui.selectable_value(&mut mode, m, m.name());
                    }
                });
            if mode != self.perf.rig.instances[idx].settings.mode {
                let mut settings = self.perf.rig.instances[idx].settings;
                settings.mode = mode;
                self.set_live_settings(id, settings);
            }
        });
        // Classic rack
        let layout_size = self.perf.skin.layout().size;
        let width = ui.available_width();
        let rack_h = (width * layout_size.y / layout_size.x).min(620.0 * self.zoom);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, rack_h), egui::Sense::click());
        self.perf.draw_instance(ui, rect, id, now);
        // Double tap/click on the rack: focus that instrument (by the
        // rack band touched) and zoom in on it (phone, Elton 23:37).
        if response.double_clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let band = (((pos.y - rect.top()) / rect.height().max(1.0)) * 5.0) as usize;
            let instrument = LiveInstrument::ALL[band.min(4)];
            let mut effects = Vec::new();
            self.perf.rig.set_focus(idx, instrument, &mut effects);
            let _ = self.perf.apply_effects(effects);
            self.zoom = clamp_zoom(self.zoom.max(2.0));
            self.status = Some(format!(
                "Foco: instância {} · {}",
                id.name(),
                instrument.name()
            ));
        }
        self.strip_707(ui, id);
    }

    fn set_live_settings(&mut self, id: InstanceId, settings: LiveSettings) {
        let idx = id.index();
        let effects = self.perf.rig.instances[idx].set_settings(idx, settings);
        let (statuses, _) = self.perf.apply_effects(effects);
        if let Some(s) = statuses.into_iter().last() {
            self.status = Some(s);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.persist();
    }

    fn strip_707(&mut self, ui: &mut Ui, id: InstanceId) {
        let idx = id.index();
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("RBR 707").strong());
                let panel = &mut self.perf.instances[idx].panel;
                let mut enabled = panel.sampler_enabled;
                if ui.checkbox(&mut enabled, "Ligada").changed() {
                    panel.sampler_enabled = enabled;
                    panel.events.push(orb_ui::model::Event::Studio(
                        orb_ui::model::StudioUiEvent::Edit,
                    ));
                }
                ui.label(format!("Pattern {}", panel.sampler_pattern + 1));
                if ui.button("−").clicked() {
                    panel.sampler_pattern = panel.sampler_pattern.saturating_sub(1);
                    panel.sampler_bank = panel.sampler_pattern / 8;
                    panel.events.push(orb_ui::model::Event::Studio(
                        orb_ui::model::StudioUiEvent::Edit,
                    ));
                }
                if ui.button("+").clicked() {
                    panel.sampler_pattern = (panel.sampler_pattern + 1).min(31);
                    panel.sampler_bank = panel.sampler_pattern / 8;
                    panel.events.push(orb_ui::model::Event::Studio(
                        orb_ui::model::StudioUiEvent::Edit,
                    ));
                }
                let modules = self.perf.instances[idx].studio.modules.len();
                let dedicated = self.perf.instances[idx].studio.dedicated_fx.len();
                if modules > 0 || dedicated > 0 {
                    ui.label(format!("Módulos {modules} · FX dedicados {dedicated}"));
                }
            });
            ui.horizontal_wrapped(|ui| {
                let lane = self.perf.rig.instances[idx].voice[4].min(10);
                for (i, name) in [
                    "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
                ]
                .iter()
                .enumerate()
                {
                    if ui.selectable_label(lane as usize == i, *name).clicked() {
                        self.perf.rig.instances[idx].voice[4] = i as u8;
                        self.perf.instances[idx].panel.sampler_inst = i + 1;
                    }
                }
                if ui.button("Disparar").clicked() {
                    self.perf.instances[idx]
                        .send_extension(orb_player::Command::StudioAudition { lane, step: 0 });
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Abrir sample…").clicked() {
                    self.load_lane_dialog(id, lane as usize);
                }
            });
            // level/tune/decay of the selected lane
            let lane = self.perf.rig.instances[idx].voice[4].min(10);
            let (level, tune, decay) = orb_player::live::studio_lane_bytes(lane);
            ui.horizontal_wrapped(|ui| {
                for (label, byte) in [("Level", Some(level)), ("Tune", tune), ("Decay", decay)] {
                    match byte {
                        Some(byte) => {
                            if let Some((name, _)) = orb_ui::model::SAMPLER_KNOB_BYTES
                                .iter()
                                .find(|(_, b)| *b == byte)
                            {
                                let panel = &mut self.perf.instances[idx].panel;
                                let mut v =
                                    panel.knob(&format!("ondamoler.{name}")) as f32 / 1000.0;
                                if ui
                                    .add(egui::Slider::new(&mut v, 0.0..=1.0).text(label))
                                    .changed()
                                {
                                    panel.set_knob(
                                        &format!("ondamoler.{name}"),
                                        (v * 1000.0).round() as i32,
                                    );
                                    panel.events.push(orb_ui::model::Event::Studio(
                                        orb_ui::model::StudioUiEvent::Edit,
                                    ));
                                }
                            }
                        }
                        None => {
                            ui.label(format!("{label}: —"));
                        }
                    }
                }
            });
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_lane_dialog(&mut self, id: InstanceId, lane: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Áudio",
                &["wav", "aiff", "aif", "aifc", "mp3", "flac", "ogg", "oga"],
            )
            .pick_file()
        else {
            return;
        };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let format = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        match std::fs::read(&path) {
            Ok(bytes) => match self
                .perf
                .load_lane_sample(id, lane, name.clone(), format, bytes)
            {
                Ok(()) => {
                    self.status = Some(format!(
                        "Instância {} · 707 lane {}: {name}",
                        id.name(),
                        lane + 1
                    ))
                }
                Err(e) => self.status = Some(e),
            },
            Err(e) => self.status = Some(format!("{}: {e}", path.display())),
        }
    }

    /// Arquivo > Abrir da coleção… — the standalone's collection browser
    /// gesture, per instance: search + style, full names, no duplicated
    /// rows, click a song to open it (no LOAD button).
    fn open_collection_dialog(&mut self, ctx: &egui::Context, id: InstanceId) {
        let idx = id.index();
        if !self.open_dialog[idx] {
            return;
        }
        let mut open = true;
        let mut picked: Option<CatalogSong> = None;
        egui::Window::new(format!("Abrir da coleção — Instância {}", id.name()))
            .open(&mut open)
            .default_width(460.0)
            .show(ctx, |ui| {
                if let Some(err) = &self.catalog_error {
                    ui.label(format!("Catálogo: {err}"));
                    return;
                }
                let Some(catalog) = self.catalog.clone() else {
                    ui.label("Buscando o catálogo…");
                    return;
                };
                ui.horizontal(|ui| {
                    ui.label("Buscar:");
                    ui.text_edit_singleline(&mut self.search[idx]);
                });
                let styles = self.catalog_styles.clone();
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(self.style_filter[idx].is_none(), "Todos")
                        .clicked()
                    {
                        self.style_filter[idx] = None;
                    }
                    for style in &styles {
                        if ui
                            .selectable_label(
                                self.style_filter[idx].as_deref() == Some(style.as_str()),
                                style,
                            )
                            .clicked()
                        {
                            self.style_filter[idx] = Some(style.clone());
                        }
                    }
                });
                let search = self.search[idx].to_lowercase();
                let style = self.style_filter[idx].clone();
                egui::ScrollArea::vertical()
                    .id_salt(format!("collection-{idx}"))
                    .max_height(420.0)
                    .show(ui, |ui| {
                        let mut shown = 0;
                        let mut seen = std::collections::HashSet::new();
                        for song in &catalog.songs {
                            if let Some(want) = &style
                                && song.style.as_deref() != Some(want.as_str())
                            {
                                continue;
                            }
                            let title = song_display_name(song);
                            if !search.is_empty()
                                && !title.to_lowercase().contains(&search)
                                && !song.path.to_lowercase().contains(&search)
                            {
                                continue;
                            }
                            if !seen.insert(song_dedupe_key(song)) {
                                continue;
                            }
                            shown += 1;
                            if shown > 300 {
                                ui.label("… refine a busca");
                                break;
                            }
                            let label = format!(
                                "{title}{}",
                                song.bpm
                                    .map(|b| format!(" · {b:.0} BPM"))
                                    .unwrap_or_default()
                            );
                            if ui.selectable_label(false, label).clicked() {
                                picked = Some(song.clone());
                            }
                        }
                        if shown == 0 {
                            ui.label("Nenhuma música nesse filtro.");
                        }
                    });
            });
        if !open {
            self.open_dialog[idx] = false;
        }
        if let Some(song) = picked {
            self.open_dialog[idx] = false;
            self.load_song(id, &song);
        }
    }

    /// Arquivo > Abrir arquivo .rbs… (native): the standalone's File >
    /// Open gesture for this instance.
    #[cfg(not(target_arch = "wasm32"))]
    fn open_file_dialog(&mut self, id: InstanceId) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Música ReBirth", &["rbs"])
            .pick_file()
        else {
            return;
        };
        let title = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let result = std::fs::read(&path)
            .map_err(|e| format!("{}: {e}", path.display()))
            .and_then(|bytes| {
                let source = rbs::Song::parse(&bytes).map_err(|e| format!("{title}: {e}"))?;
                let song =
                    orb_engine::load::convert(&source).map_err(|e| format!("{title}: {e}"))?;
                Ok(LoadedSong {
                    source,
                    song,
                    samples: Some(builtin_samples()),
                    warning: None,
                })
            });
        match result {
            Ok(loaded) => match self.perf.load_instance(id, loaded, title, None) {
                Ok(warning) => {
                    self.status =
                        warning.or_else(|| Some(format!("Instância {}: música aberta", id.name())));
                }
                Err(e) => self.status = Some(e),
            },
            Err(e) => self.status = Some(e),
        }
    }

    /// Scanner de dispositivos (Elton, 11/12 23:37): every connected
    /// device with its map status — known map to test, saved map, or
    /// the automatic generator when there is a problem/no map. The
    /// repository maps belong to the controller-library front; the
    /// screen/routing and the generator are here.
    #[cfg(not(target_arch = "wasm32"))]
    fn scanner_ui(&mut self, ui: &mut Ui) {
        ui.label(
            "Dispositivos conectados e o mapa de cada um. Achou problema              no mapa, ou o dispositivo é desconhecido: gere o mapa              automático, salve na instância e exporte o arquivo para              importar em outro Reborn.",
        );
        if self.source_names.is_empty() {
            ui.label("Nenhum dispositivo MIDI conectado.");
        }
        for name in self.source_names.clone() {
            let cfg = self.perf.rig.source_config(&name);
            let learned = self
                .perf
                .rig
                .learn
                .bindings
                .iter()
                .filter(|b| b.source == name)
                .count();
            let status = orb_player::live::map_status(cfg.role, learned);
            ui.group(|ui| {
                ui.label(RichText::new(&name).strong());
                ui.label(format!(
                    "{} · destino {} · {}",
                    cfg.role.name(),
                    cfg.destination.name(2),
                    status.label()
                ));
                ui.horizontal_wrapped(|ui| {
                    let testing = self.test_source.as_deref() == Some(name.as_str());
                    if ui.selectable_label(testing, "Testar mapa").clicked() {
                        self.test_source = if testing { None } else { Some(name.clone()) };
                        self.status = Some(if testing {
                            "Teste do mapa encerrado".into()
                        } else {
                            format!("Testando {name}: mova um controle…")
                        });
                    }
                    for id in [InstanceId::A, InstanceId::B] {
                        if ui
                            .button(format!("Gerar mapa automático · {}", id.name()))
                            .clicked()
                        {
                            self.generator = Some(orb_player::live::MapGenerator::new(
                                name.clone(),
                                id.index() as u8,
                                2,
                            ));
                            self.generator_parser = orb_player::midi::Parser::default();
                        }
                    }
                    if learned > 0 && ui.button("Exportar mapa…").clicked() {
                        self.export_map_file(&name);
                    }
                });
            });
        }
        if ui.button("Importar mapa…").clicked() {
            self.import_map_file();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn export_map_file(&mut self, device: &str) {
        let bindings: Vec<_> = self
            .perf
            .rig
            .learn
            .bindings
            .iter()
            .filter(|b| b.source == device)
            .cloned()
            .collect();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Mapa MIDI do Reborn", &["rebornmap"])
            .set_file_name(format!("{device}.rebornmap"))
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, orb_player::live::export_map(device, &bindings)) {
            Ok(()) => {
                self.status = Some(format!(
                    "Mapa exportado: {} ({} controles)",
                    path.display(),
                    bindings.len()
                ))
            }
            Err(e) => self.status = Some(format!("Exportar mapa: {e}")),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn import_map_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Mapa MIDI do Reborn", &["rebornmap"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let bindings = orb_player::live::import_map(&text);
                let n = bindings.len();
                for binding in bindings {
                    self.perf.rig.learn.bind(binding);
                }
                self.persist();
                self.status = Some(format!("Mapa importado: {n} controles salvos na instância"));
            }
            Err(e) => self.status = Some(format!("Importar mapa: {e}")),
        }
    }

    /// Guided automatic map generator window.
    #[cfg(not(target_arch = "wasm32"))]
    fn generator_window(&mut self, ctx: &egui::Context) {
        let Some(generator) = &self.generator else {
            return;
        };
        let mut open = true;
        let mut action = "";
        egui::Window::new(format!("Gerar mapa automático — {}", generator.source))
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Passo {} de {} · {} controles capturados",
                    (generator.step + 1).min(generator.steps.len()),
                    generator.steps.len(),
                    generator.captured.len()
                ));
                if let Some(step) = generator.current() {
                    ui.heading(&step.label);
                    ui.label("Mova/aperte o controle no dispositivo…");
                    ui.horizontal(|ui| {
                        if ui.button("Pular").clicked() {
                            action = "skip";
                        }
                        if ui.button("Cancelar").clicked() {
                            action = "cancel";
                        }
                    });
                } else {
                    ui.heading("Mapa gerado!");
                    ui.label(format!("{} controles mapeados.", generator.captured.len()));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Salvar na instância").clicked() {
                            action = "save";
                        }
                        if ui.button("Salvar e exportar arquivo…").clicked() {
                            action = "export";
                        }
                        if ui.button("Descartar").clicked() {
                            action = "cancel";
                        }
                    });
                }
            });
        match action {
            "skip" => {
                if let Some(generator) = &mut self.generator {
                    generator.skip();
                }
            }
            "save" | "export" => {
                if let Some(generator) = self.generator.take() {
                    generator.apply(&mut self.perf.rig.learn);
                    self.persist();
                    self.status = Some(format!(
                        "Mapa de {} salvo na instância ({} controles)",
                        generator.source,
                        generator.captured.len()
                    ));
                    if action == "export" {
                        self.export_map_file(&generator.source);
                    }
                }
            }
            "cancel" => self.generator = None,
            _ => {}
        }
        if !open {
            self.generator = None;
        }
    }

    fn midi_panel(&mut self, ui: &mut Ui) {
        ui.heading("MIDI");
        #[cfg(target_arch = "wasm32")]
        {
            ui.label(
                "A versão web não tem Web MIDI: controladoras, teclados, \
                 clock externo e Learn funcionam no app nativo. Aqui as \
                 duas instâncias sincronizam entre si e tocam pelo mouse.",
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.label(
                "Canais 1–5 → A (303-1, 303-2, 808, 909, 707); 6–10 → B. \
                 Program Change 0–9 troca o instrumento, 32–63 o pattern. \
                 No modo Song, nota segurada transpõe a 303 e bateria/707 \
                 disparam sobre o pattern.",
            );
            let mut clock = self.perf.rig.clock_enabled;
            if ui
                .checkbox(&mut clock, "Seguir clock MIDI externo (mestre)")
                .changed()
            {
                self.perf.rig.set_clock_enabled(clock);
                self.persist();
            }
            ui.separator();
            ui.heading("Scanner de dispositivos");
            if self.source_names.is_empty() {
                ui.label("Nenhuma porta MIDI — conecte uma controladora ou teclado.");
            }
            let mut changed = false;
            for name in self.source_names.clone() {
                let mut cfg = self.perf.rig.source_config(&name);
                ui.horizontal_wrapped(|ui| {
                    ui.label(&name);
                    ComboBox::from_id_salt(format!("role-{name}"))
                        .selected_text(cfg.role.name())
                        .show_ui(ui, |ui| {
                            for role in SourceRole::ALL {
                                if ui
                                    .selectable_value(&mut cfg.role, role, role.name())
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                    ComboBox::from_id_salt(format!("dest-{name}"))
                        .selected_text(cfg.destination.name(2))
                        .show_ui(ui, |ui| {
                            for dest in [
                                Destination::Focus,
                                Destination::Instance(0),
                                Destination::Instance(1),
                                Destination::Channels,
                            ] {
                                if ui
                                    .selectable_value(&mut cfg.destination, dest, dest.name(2))
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
                self.perf.rig.set_source_config(cfg);
            }
            if changed {
                self.persist();
            }
            ui.separator();
            self.scanner_ui(ui);
            ui.separator();
            for id in [InstanceId::A, InstanceId::B] {
                self.live_settings_ui(ui, id);
            }
            ui.separator();
            if self.learn.show(ui, &mut self.perf) {
                self.persist();
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn live_settings_ui(&mut self, ui: &mut Ui, id: InstanceId) {
        let idx = id.index();
        let mut settings = self.perf.rig.instances[idx].settings;
        let before = settings;
        ui.heading(format!("Tocar ao vivo · instância {}", id.name()));
        ui.horizontal_wrapped(|ui| {
            for mode in LiveMode::ALL {
                ui.selectable_value(&mut settings.mode, mode, mode.name());
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut settings.remote_enabled, "Remote (CCs de seção)");
            ui.checkbox(&mut settings.omni_focus, "Teclado segue o foco");
            ui.checkbox(&mut settings.transpose_latch, "Transpose fica (latch)");
            ui.checkbox(&mut settings.continuous_velocity, "Velocidade contínua");
        });
        ui.horizontal_wrapped(|ui| {
            let mut channel = settings.remote_channel + 1;
            if ui
                .add(egui::Slider::new(&mut channel, 6..=16).text("Canal Remote"))
                .changed()
            {
                settings.remote_channel = channel - 1;
            }
            ui.label("Bend:");
            ui.selectable_value(&mut settings.bend_range, 2, "±2");
            ui.selectable_value(&mut settings.bend_range, 12, "±12");
        });
        let targets = [
            (orb_engine::frame::LiveModTarget::Cutoff, "Cutoff"),
            (orb_engine::frame::LiveModTarget::Resonance, "Resonance"),
            (orb_engine::frame::LiveModTarget::EnvMod, "Env Mod"),
            (orb_engine::frame::LiveModTarget::Decay, "Decay"),
            (orb_engine::frame::LiveModTarget::Accent, "Accent"),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.label("Mod wheel:");
            for (target, name) in targets {
                ui.selectable_value(&mut settings.mod_target, target, name);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Aftertouch:");
            for (target, name) in targets {
                ui.selectable_value(&mut settings.aftertouch_target, target, name);
            }
        });
        if settings != before {
            self.set_live_settings(id, settings);
        }
    }
}

impl eframe::App for LiveApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // The background window (the desk the two Reborns sit in): a warm
        // gradient, not the black DJ theme (Elton, 11/12 23:29).
        let rect = ui.max_rect();
        let painter = ui.painter().clone();
        let mut desk = egui::Mesh::default();
        for (pos, color) in [
            (rect.left_top(), egui::Color32::from_rgb(0x8a, 0x80, 0x6f)),
            (rect.right_top(), egui::Color32::from_rgb(0x8a, 0x80, 0x6f)),
            (
                rect.right_bottom(),
                egui::Color32::from_rgb(0x5d, 0x55, 0x47),
            ),
            (
                rect.left_bottom(),
                egui::Color32::from_rgb(0x5d, 0x55, 0x47),
            ),
        ] {
            desk.colored_vertex(pos, color);
        }
        desk.add_triangle(0, 1, 2);
        desk.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(desk));
        self.frames += 1;
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_midi();
        let statuses = self.perf.frame();
        if let Some(s) = statuses.into_iter().last() {
            self.status = Some(s);
        }
        self.drain_catalog();
        self.drain_loads();
        // repaint while playing / waiting (meters, quantized entry)
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
        let now = ui.input(|i| i.time);
        // Pinch (phone) / ctrl-wheel: zoom into an instrument; dragging
        // then pans the view (the scroll area below). At 100% both
        // Reborns fit side by side and touch manipulates the controls.
        let zoom_delta = ui.input(|i| i.zoom_delta());
        if zoom_delta != 1.0 {
            self.zoom = clamp_zoom(self.zoom * zoom_delta);
        }
        egui::Panel::top("common")
            .frame(
                egui::Frame::default()
                    .fill(egui::Color32::from_rgb(0xe8, 0xe2, 0xd4))
                    .inner_margin(6.0),
            )
            .show(ui, |ui| {
                self.common_bar(ui, now);
            });
        if self.show_midi {
            egui::Panel::right("midi")
                .default_size(420.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        self.midi_panel(ui);
                    });
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::default().inner_margin(6.0))
            .show(ui, |ui| {
                let avail = ui.available_rect_before_wrap();
                // Always two Reborns side by side inside the background
                // window — on the phone too; pinch zoom + drag pan focus
                // one instrument instead of stacking the instances.
                let content_w = (avail.width() * self.zoom).max(avail.width());
                let half = content_w / 2.0;
                let layout = self.perf.skin.layout().size;
                let rack_w = (half - 20.0).max(80.0);
                let rack_h = (rack_w * layout.y / layout.x).min(620.0 * self.zoom);
                let content_h = avail.height().max(rack_h + 560.0);
                egui::ScrollArea::both()
                    .id_salt("two-reborns")
                    .scroll_source(egui::containers::scroll_area::ScrollSource {
                        drag: if self.zoom > 1.0 {
                            egui::containers::scroll_area::DragScroll::Always
                        } else {
                            egui::containers::scroll_area::DragScroll::OnTouch
                        },
                        ..Default::default()
                    })
                    .show(ui, |ui| {
                        let (content, _) = ui.allocate_exact_size(
                            egui::vec2(content_w, content_h),
                            egui::Sense::hover(),
                        );
                        for (i, id) in [InstanceId::A, InstanceId::B].into_iter().enumerate() {
                            let rect = egui::Rect::from_min_size(
                                egui::pos2(
                                    content.min.x + i as f32 * half + 4.0,
                                    content.min.y + 4.0,
                                ),
                                egui::vec2(half - 8.0, content_h - 8.0),
                            );
                            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                                egui::Frame::default()
                                    .fill(egui::Color32::from_rgb(0xe8, 0xe2, 0xd4))
                                    .corner_radius(6.0)
                                    .inner_margin(6.0)
                                    .show(ui, |ui| {
                                        ui.set_min_width(half - 20.0);
                                        ui.set_max_width(half - 20.0);
                                        self.column(ui, id, now);
                                    });
                            });
                        }
                    });
                self.perf.flush(ui);
            });
        let ctx = ui.ctx().clone();
        #[cfg(not(target_arch = "wasm32"))]
        self.generator_window(&ctx);
        self.open_collection_dialog(&ctx, InstanceId::A);
        self.open_collection_dialog(&ctx, InstanceId::B);
        // Linux screenshot hook for the test evidence.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = std::env::var_os("LIVE_PA_SCREENSHOT")
            && self.frames == screenshot_frame()
        {
            let ctx = ui.ctx().clone();
            ui.ctx().request_screenshot(move |image| {
                let [w, h] = image.size;
                let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in &image.pixels {
                    ppm.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                let _ = std::fs::write(&path, ppm);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        }
    }
}

use egui::ComboBox;

#[cfg(test)]
mod tests {
    use super::*;

    fn song(path: &str, title: Option<&str>, bpm: Option<f32>) -> CatalogSong {
        CatalogSong {
            path: path.into(),
            url: String::new(),
            title: title.map(str::to_string),
            mod_name: None,
            style: None,
            bpm,
        }
    }

    #[test]
    fn zoom_clamps_between_fit_and_focus() {
        assert_eq!(clamp_zoom(0.5), 1.0);
        assert_eq!(clamp_zoom(2.0), 2.0);
        assert_eq!(clamp_zoom(9.0), 4.0);
    }

    #[test]
    fn collection_rows_have_full_names_and_no_duplicates() {
        // nameless row falls back to the file name, never empty/BPM-only
        assert_eq!(
            song_display_name(&song("songs/acid/Acid Brain 2.rbs", None, Some(140.0))),
            "Acid Brain 2"
        );
        assert_eq!(
            song_display_name(&song("songs/x.rbs", Some("  "), None)),
            "x"
        );
        // copies of the same song collapse to one row
        let a = song("songs/a.rbs", Some("Acid"), Some(140.0));
        let b = song("songs/copy/a.rbs", Some("acid"), Some(140.04));
        assert_eq!(song_dedupe_key(&a), song_dedupe_key(&b));
        let c = song("songs/c.rbs", Some("Acid"), Some(135.0));
        assert_ne!(song_dedupe_key(&a), song_dedupe_key(&c));
    }
}
