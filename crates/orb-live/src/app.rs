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
use orb_live_pa::catalog::{Catalog, CatalogSong, LoadedSong, load_catalog_song, load_mod_kit};
use orb_live_pa::instance::InstanceId;
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::midi::LiveConfig;
use orb_live_pa::performance::PerfMode;
#[cfg(not(target_arch = "wasm32"))]
use orb_live_pa::rec::Recorder;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::live::{Destination, SourceConfig, SourceRole};
use orb_player::live::{LiveInstrument, LiveMode, LiveSettings};
#[cfg(not(target_arch = "wasm32"))]
use orb_ui::value_format::selectable_value_row;
use orb_ui::value_format::{bpm as bpm_text, percent, selectable};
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

struct KitDone {
    id: InstanceId,
    machine: usize,
    name: String,
    samples: Arc<orb_engine::samples::SampleSet>,
    warning: Option<String>,
}

/// Zoom limits of the two-instance view (pinch on the phone).
pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(1.0, 4.0)
}

/// Phone layout (Elton approved 12/12 13:35, design review P0): below
/// this width two racks side by side shrink to unreadable, untouchable
/// targets, so the phone shows ONE instance in focus with a large A/B
/// switch instead of shrinking both.
pub fn is_phone_width(width: f32) -> bool {
    width < 700.0
}

/// Touch target floor of the phone layout (design skill: 44–48 px).
pub const PHONE_TARGET: f32 = 48.0;

fn initial_phone_focus() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        match std::env::var("LIVE_PA_FOCUS").ok().as_deref() {
            Some("B" | "b" | "1") => 1,
            _ => 0,
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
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

fn initial_top_more() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("LIVE_PA_TOP_MORE").is_some()
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

/// Short sync state of the one-line top strip (never color alone).
pub fn sync_state_label(locked: bool, both_playing: bool) -> &'static str {
    if locked {
        "Sync travada"
    } else if both_playing {
        "Sync corrigindo"
    } else {
        "Sync auto"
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
    /// Internal host: "← Reborn" in the top strip asks the host to switch
    /// this same window/process back to the studio (Elton, 16/12).
    pub return_requested: bool,
    perf: PerfMode,
    /// Desk texture of the Live desk (finish axis, concept
    /// Danubio/deenbee; no houndstooth).
    desk: orb_ui::settings::DeskTexture,
    /// The 303 engine of both instances: DW-303 circuit (main) or ReBirth.
    dw303: bool,
    /// Circuit 303 SUB of both instances (off by default).
    dw_sub303: bool,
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
    kit_tx: Sender<KitDone>,
    kit_rx: Receiver<KitDone>,
    cache_dir: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    rec: Option<Recorder>,
    #[cfg(not(target_arch = "wasm32"))]
    recordings_dir: PathBuf,
    show_midi: bool,
    /// Top strip drawer: the common controls that do not fit the one
    /// thin line (ratio, zoom, full status) — collapsed by default.
    show_top_more: bool,
    search: [String; 2],
    style_filter: [Option<String>; 2],
    open_dialog: [bool; 2],
    /// Pinch/button zoom of the two-instance view (1 = both fit).
    zoom: f32,
    /// Phone layout: which instance is on screen (large A/B switch).
    /// Switching also moves the MIDI focus to that instance.
    phone_focus: usize,
    /// Set each frame from the window width; sizes touch targets.
    phone: bool,
    tap: orb_player::live::TapTempo,
    status: Option<String>,
    /// Erros no banner único (o mesmo desenho do standalone/web/plugin,
    /// `orb_ui::error_banner`): o primeiro visível, o resto na fila.
    /// Status é só informação; erro não se esconde na linha de status.
    errors: std::collections::VecDeque<String>,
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
    /// Biblioteca de controladoras (lista compartilhada com o
    /// standalone, paridade 15/12): busca/nome/confiança/controles.
    #[cfg(not(target_arch = "wasm32"))]
    library: orb_ui::controller_library::LibraryList,
}

impl LiveApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new_with_ctx(&cc.egui_ctx)
    }

    pub fn apply_theme(ctx: &egui::Context) {
        // No black mode (Elton, 11/12 23:29): light chrome in the Classic
        // panel's cream over the background window (the desk).
        ctx.set_theme(egui::Theme::Light);
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = egui::Color32::from_rgb(0xe8, 0xe2, 0xd4);
        visuals.window_fill = egui::Color32::from_rgb(0xf2, 0xee, 0xe2);
        visuals.extreme_bg_color = egui::Color32::from_rgb(0xff, 0xfc, 0xf4);
        ctx.set_visuals(visuals);
    }

    pub fn new_with_ctx(ctx: &egui::Context) -> Self {
        Self::apply_theme(ctx);
        #[allow(unused_mut)]
        let mut perf = PerfMode::new();
        perf.enable_kit_library();
        #[allow(unused_mut, unused_assignments)]
        let mut desk = orb_ui::settings::DeskTexture::default();
        #[allow(unused_mut)]
        let mut status = None;
        #[allow(unused_mut)]
        let mut errors: std::collections::VecDeque<String> = Default::default();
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
            perf.state.rack_preset = config.rack_preset;
            desk = orb_ui::settings::DeskTexture::from_name(&config.desk).unwrap_or_default();
            perf.rig.focus_instance = config.focus.min(1);
            perf.set_master(InstanceId::from_index(config.master.min(1)));
            if let Err(e) = perf.enter(Some(builtin_samples())) {
                errors.push_back(e);
            }
            if let Some(w) = perf.enter_warning.take() {
                errors.push_back(w);
            }
        }
        let (load_tx, load_rx) = channel();
        let (kit_tx, kit_rx) = channel();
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
            return_requested: false,
            perf,
            desk,
            dw303: true,
            dw_sub303: false,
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
            kit_tx,
            kit_rx,
            cache_dir: base.join("cache"),
            #[cfg(not(target_arch = "wasm32"))]
            rec: None,
            #[cfg(not(target_arch = "wasm32"))]
            recordings_dir: base.join("recordings"),
            show_midi: false,
            show_top_more: initial_top_more(),
            search: [String::new(), String::new()],
            style_filter: [None, None],
            open_dialog: [false, false],
            zoom: initial_zoom(),
            phone_focus: initial_phone_focus(),
            phone: false,
            tap: orb_player::live::TapTempo::default(),
            errors,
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
            #[cfg(not(target_arch = "wasm32"))]
            library: orb_ui::controller_library::LibraryList::default(),
        }
    }

    pub fn report_error(&mut self, message: String) {
        self.fail(message);
    }

    #[cfg(target_arch = "wasm32")]
    pub fn take_web_output(&mut self) -> Option<orb_player::web::WebOutput> {
        self.perf.take_output()
    }

    pub fn take_return_request(&mut self) -> bool {
        std::mem::take(&mut self.return_requested)
    }

    /// Host switch back to the studio: stop both instances, release audio
    /// and MIDI ports. Songs/settings stay in memory for resume.
    pub fn suspend(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.rec.is_some() {
                self.toggle_rec();
            }
            self.persist();
            self.midi = orb_live_pa::midi::MidiIo::new();
        }
        self.perf.leave();
    }

    /// Host switch into Live PA again after [`LiveApp::suspend`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn resume(&mut self) {
        if let Err(e) = self.perf.enter(Some(builtin_samples())) {
            self.fail(e);
        }
        if let Some(w) = self.perf.enter_warning.take() {
            self.fail(w);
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
        if let Some(w) = self.perf.enter_warning.take() {
            self.fail(w);
        }
        self.status =
            Some("Live PA web: duas instâncias sincronizadas (sem MIDI/Rec no navegador)".into());
        Ok(())
    }

    /// Erro no banner único, sem duplicar o que já está visível ou na fila.
    fn fail(&mut self, message: String) {
        if !self.errors.contains(&message) {
            self.errors.push_back(message);
        }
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
                    orb_ui::drum_kits::publish_local(
                        cat.mods
                            .iter()
                            .filter(|m| m.recrypted)
                            .filter_map(|m| m.name.clone())
                            .collect(),
                    );
                    self.catalog = Some(Arc::new(cat));
                }
                Ok(Err(e)) => {
                    self.fail(format!("Catálogo: {e}"));
                    self.catalog_error = Some(e);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => self.catalog_rx = Some(rx),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.fail("Catálogo: a busca do catálogo morreu".into());
                    self.catalog_error = Some("a busca do catálogo morreu".into());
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
                    let kit_names = orb_ui::document::kit_names_of(&source);
                    let loaded = LoadedSong {
                        source,
                        song,
                        samples: Some(builtin_samples()),
                        warning: None,
                        kit_names,
                        kit_samples: [Some(builtin_samples()), Some(builtin_samples())],
                    };
                    let _ = self.perf.load_instance(id, loaded, title.into(), None);
                }
            }
            let _ = self.perf.play(InstanceId::A);
            // Screenshot hook: focus a named instrument (phone mockup).
            if let Ok(name) = std::env::var("LIVE_PA_INSTRUMENT")
                && let Some(instrument) = LiveInstrument::ALL
                    .into_iter()
                    .find(|i| i.name().eq_ignore_ascii_case(&name))
            {
                let idx = self.phone_focus;
                let mut effects = Vec::new();
                self.perf.rig.set_focus(idx, instrument, &mut effects);
                let _ = self.perf.apply_effects(effects);
            }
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
                            if let Some(w) = warning {
                                self.fail(w);
                            }
                            self.status =
                                Some(format!("Instância {}: {}", done.id.name(), done.song.path));
                            #[cfg(not(target_arch = "wasm32"))]
                            if std::env::var_os("LIVE_PA_DEMO").is_some()
                                && self.perf.state.a.is_loaded()
                                && self.perf.state.b.is_loaded()
                                && !self.perf.state.a.playing
                            {
                                let _ = self.perf.play(InstanceId::A);
                            }
                        }
                        Err(e) => self.fail(e),
                    }
                }
                Err(e) => self.fail(e),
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
            desk: self.desk.name().to_string(),
            rack_preset: self.perf.state.rack_preset,
        };
        if let Err(e) = config.save(&self.config_path) {
            self.fail(e);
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
            self.fail(e);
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
            match stats.error {
                Some(e) => self.fail(format!("Rec: {e}")),
                None => {
                    self.status = Some(format!(
                        "Rec salvo: {} ({} frames, {} clips)",
                        stats.path.display(),
                        stats.frames,
                        stats.clipped
                    ));
                }
            }
            return;
        }
        let Some(slot) = self.perf.audio.as_ref().and_then(|a| a.slot()) else {
            self.fail("Rec: áudio não está ligado".into());
            return;
        };
        match Recorder::start(&self.recordings_dir, &slot) {
            Ok(rec) => {
                self.status = Some(format!("Gravando {}", rec.path().display()));
                self.rec = Some(rec);
            }
            Err(e) => self.fail(format!("Rec: {e}")),
        }
    }

    /// Phone common strip: ONE thin neutral line — master tempo,
    /// master instance, sync, Rec, MIDI and the drawer toggle — without
    /// duplicating the panel's transport/BPM/volume (design review P1,
    /// queue item 2). Everything else (tempo slider/TAP, master gain,
    /// zoom, full status) lives in the collapsible drawer below.
    fn common_bar_phone(&mut self, ui: &mut Ui, now: f64) {
        ui.spacing_mut().interact_size.y = PHONE_TARGET;
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);
        ui.horizontal(|ui| {
            if ui
                .add_sized([76.0, PHONE_TARGET], egui::Button::new("← Reborn"))
                .clicked()
            {
                self.return_requested = true;
            }
            let bpm = self.perf.master_tempo_milli() as f32 / 1000.0;
            ui.label(
                RichText::new(format!("{bpm:.0} BPM"))
                    .size(16.0)
                    .strong()
                    .color(egui::Color32::from_rgb(0x2b, 0x24, 0x1a)),
            );
            ui.label(RichText::new(format!("Mestre {}", self.perf.master().name())).size(13.0));
            ui.label(
                RichText::new(sync_state_label(
                    self.perf.state.phase_locked(),
                    self.perf.state.a.playing && self.perf.state.b.playing,
                ))
                .size(13.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [48.0, PHONE_TARGET],
                        egui::Button::selectable(
                            self.show_top_more,
                            if self.show_top_more { "▾" } else { "▸" },
                        ),
                    )
                    .on_hover_text("Mais controles comuns")
                    .clicked()
                {
                    self.show_top_more = !self.show_top_more;
                }
                if ui
                    .add_sized(
                        [52.0, PHONE_TARGET],
                        egui::Button::selectable(self.show_midi, "MIDI"),
                    )
                    .clicked()
                {
                    self.show_midi = !self.show_midi;
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui
                    .add_sized(
                        [52.0, PHONE_TARGET],
                        egui::Button::new(if self.rec.is_some() {
                            "■ Rec"
                        } else {
                            "● Rec"
                        }),
                    )
                    .clicked()
                {
                    self.toggle_rec();
                }
            });
        });
        if self.show_top_more {
            self.top_drawer(ui, now, true);
        }
    }

    /// Collapsible drawer under the one-line top strip: the common
    /// controls that are not on the line. Same controls on desktop and
    /// phone (parity); on the phone the tempo/master sliders move here
    /// so the line itself stays one line at 390 px.
    fn top_drawer(&mut self, ui: &mut Ui, now: f64, phone: bool) {
        ui.separator();
        if phone {
            ui.spacing_mut().slider_width = 130.0;
            ui.horizontal(|ui| {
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
                if ui
                    .add_sized([56.0, PHONE_TARGET], egui::Button::new("TAP"))
                    .clicked()
                {
                    let now_ms = (now * 1000.0) as u64;
                    if let Some(tapped) = self.tap.tap(now_ms) {
                        self.perf.set_master_tempo(tapped);
                        self.status = Some(format!("TAP {:.1} BPM", tapped as f32 / 1000.0));
                    }
                }
            });
            ui.horizontal(|ui| {
                let mut master_gain = self.perf.state.master_gain;
                ui.label("Master");
                if ui
                    .add(egui::Slider::new(&mut master_gain, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    self.perf.state.master_gain = master_gain;
                }
                ui.label(format!("{:.0}%", master_gain * 100.0));
            });
        }
        ui.horizontal_wrapped(|ui| {
            if self.perf.rig.clock_following() {
                ui.label(
                    RichText::new(format!(
                        "Clock externo {:.1} BPM",
                        self.perf.rig.clock_tempo() as f32 / 1000.0
                    ))
                    .strong(),
                );
            }
            ui.label(format!("Razão {:.1}×", self.perf.state.ratio));
            ui.separator();
            // Desk texture (finish axis) + the one Master Rack on
            // the sum (Elton, 15/12/2026 22:02).
            ui.label("Mesa:");
            egui::ComboBox::from_id_salt("live_desk")
                .selected_text(self.desk.name())
                .show_ui(ui, |ui| {
                    for d in orb_ui::settings::DeskTexture::ALL {
                        if ui.selectable_value(&mut self.desk, d, d.name()).changed() {
                            #[cfg(not(target_arch = "wasm32"))]
                            self.persist();
                        }
                    }
                });
            if ui
                .checkbox(&mut self.dw303, "DW-303 (303)")
                .on_hover_text("Motor principal dos 303; desmarcado = ReBirth")
                .changed()
            {
                for inst in &mut self.perf.instances {
                    inst.panel.dw303 = self.dw303;
                    inst.send(orb_player::Command::Dw303(self.dw303));
                }
            }
            if ui
                .checkbox(&mut self.dw_sub303, "Circuit 303 SUB (303)")
                .on_hover_text(
                    "Sub quadrada uma oitava abaixo antes do filtro; desligado por padrão",
                )
                .changed()
            {
                for inst in &mut self.perf.instances {
                    inst.panel.dw_sub303 = self.dw_sub303;
                    inst.send(orb_player::Command::DwSub303(self.dw_sub303));
                }
            }
            ui.label("Master (soma):");
            let presets = orb_engine::master_rack::factory_presets();
            let shown = if self.perf.state.rack_preset == 0 {
                "Desligado".to_string()
            } else {
                presets
                    .get(usize::from(self.perf.state.rack_preset - 1))
                    .map(|p| p.name.to_string())
                    .unwrap_or_else(|| "Desligado".to_string())
            };
            egui::ComboBox::from_id_salt("live_rack_preset")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut self.perf.state.rack_preset, 0, "Desligado")
                        .changed()
                    {
                        #[cfg(not(target_arch = "wasm32"))]
                        self.persist();
                    }
                    for (i, preset) in presets.iter().enumerate() {
                        if ui
                            .selectable_value(
                                &mut self.perf.state.rack_preset,
                                (i + 1) as u8,
                                preset.name,
                            )
                            .changed()
                        {
                            #[cfg(not(target_arch = "wasm32"))]
                            self.persist();
                        }
                    }
                });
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
        });
        if let Some(status) = &self.status {
            ui.add(egui::Label::new(RichText::new(status.clone()).size(12.0)).wrap());
        }
        #[cfg(target_arch = "wasm32")]
        ui.label("Web: sem MIDI/Rec no navegador — app nativo tem.");
        // Sobre / About: version + the bilingual build description,
        // the same text as the standalone About (paridade 15/12).
        ui.label(
            RichText::new(format!(
                "Reborn 338 Live PA · Versão / Version {}",
                orb_ui::about::VERSION
            ))
            .size(12.0)
            .strong(),
        );
        let pt_first = orb_ui::locale::device_language() == orb_ui::locale::Language::Portuguese;
        let notes_order = if pt_first {
            [orb_ui::about::BUILD_NOTES_PT, orb_ui::about::BUILD_NOTES_EN]
        } else {
            [orb_ui::about::BUILD_NOTES_EN, orb_ui::about::BUILD_NOTES_PT]
        };
        for notes in notes_order {
            ui.add(egui::Label::new(RichText::new(notes).size(12.0)).wrap());
        }
    }

    /// Large A/B switch of the phone layout: each half is a 56 px target
    /// naming the instance, its master/slave role, song and play state;
    /// the instance on screen is filled (never color alone: the label
    /// also says "na tela"). Switching moves the MIDI focus with it.
    fn ab_switch(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let each = (width - 8.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for id in [InstanceId::A, InstanceId::B] {
                let idx = id.index();
                let on_screen = self.phone_focus == idx;
                let state = self.perf.state.instance(id);
                let role = if self.perf.master() == id {
                    "MESTRE"
                } else {
                    "ESCRAVA"
                };
                let title = state.title.clone().unwrap_or_else(|| "sem música".into());
                let play = if state.playing { "▶" } else { "■" };
                let title: String = title.chars().take(18).collect();
                let text = format!(
                    "{} · {role}{}\n{title} {play}",
                    id.name(),
                    if on_screen { " · na tela" } else { "" }
                );
                let (fill, ink) = if on_screen {
                    (
                        egui::Color32::from_rgb(0x4a, 0x3f, 0x30),
                        egui::Color32::from_rgb(0xf2, 0xee, 0xe2),
                    )
                } else {
                    (
                        egui::Color32::from_rgb(0xf2, 0xee, 0xe2),
                        egui::Color32::from_rgb(0x2b, 0x24, 0x1a),
                    )
                };
                let button = egui::Button::new(RichText::new(text).size(15.0).strong().color(ink))
                    .fill(fill)
                    .stroke(egui::Stroke::new(
                        1.5,
                        egui::Color32::from_rgb(0x4a, 0x3f, 0x30),
                    ));
                if ui.add_sized([each, 56.0], button).clicked() && !on_screen {
                    self.phone_focus = idx;
                    let instrument = self.perf.rig.instances[idx].focus;
                    let mut effects = Vec::new();
                    self.perf.rig.set_focus(idx, instrument, &mut effects);
                    let _ = self.perf.apply_effects(effects);
                    self.status = Some(format!(
                        "Na tela: instância {} · foco {}",
                        id.name(),
                        instrument.name()
                    ));
                    #[cfg(not(target_arch = "wasm32"))]
                    self.persist();
                }
            }
        });
    }

    /// Desktop common strip: ONE thin neutral line — title, master
    /// A/B, master tempo + TAP, sync, master gain,
    /// Rec, MIDI/Learn and the drawer toggle. No Play/Stop/volume here:
    /// transport and per-instance volume live in each panel, never
    /// duplicated in the chrome (design review P1, queue item 2). The
    /// rest (ratio, zoom, full status) is in the collapsible drawer.
    fn common_bar(&mut self, ui: &mut Ui, now: f64) {
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.spacing_mut().slider_width = if width < 1050.0 { 72.0 } else { 110.0 };
        ui.horizontal(|ui| {
            if ui.button("← Reborn").clicked() {
                self.return_requested = true;
            }
            ui.label(RichText::new("Live PA").size(16.0).strong());
            ui.separator();
            let master = self.perf.master();
            for id in [InstanceId::A, InstanceId::B] {
                if selectable(ui, master == id, format!("Mestre {}", id.name())).clicked()
                    && master != id
                {
                    self.perf.set_master(id);
                    #[cfg(not(target_arch = "wasm32"))]
                    self.persist();
                }
            }
            ui.separator();
            let mut bpm = self.perf.master_tempo_milli() as f32 / 1000.0;
            let clock = self.perf.rig.clock_following();
            ui.add_enabled_ui(!clock && bpm > 0.0, |ui| {
                if ui
                    .add(
                        egui::Slider::new(&mut bpm, 40.0..=240.0)
                            .text("Tempo master")
                            .custom_formatter(|v, _| bpm_text(v)),
                    )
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
            ui.separator();
            ui.label(sync_state_label(
                self.perf.state.phase_locked(),
                self.perf.state.a.playing && self.perf.state.b.playing,
            ));
            ui.separator();
            let mut master_gain = self.perf.state.master_gain;
            if ui
                .add(
                    egui::Slider::new(&mut master_gain, 0.0..=1.0)
                        .text("Master")
                        .custom_formatter(|v, _| percent(v)),
                )
                .changed()
            {
                self.perf.state.master_gain = master_gain;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .selectable_label(
                        self.show_top_more,
                        if self.show_top_more {
                            "▾ Menos"
                        } else {
                            "▸ Mais"
                        },
                    )
                    .clicked()
                {
                    self.show_top_more = !self.show_top_more;
                }
                if ui
                    .selectable_label(self.show_midi, "MIDI / Learn")
                    .clicked()
                {
                    self.show_midi = !self.show_midi;
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(rec) = &self.rec {
                        let secs = rec.elapsed().as_secs();
                        ui.label(format!("REC {:02}:{:02}", secs / 60, secs % 60));
                    }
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
                }
            });
        });
        if self.show_top_more {
            self.top_drawer(ui, now, false);
        }
    }

    fn column(&mut self, ui: &mut Ui, id: InstanceId, now: f64) {
        let idx = id.index();
        if self.phone {
            // Touch targets 48 px tall across the phone column.
            ui.spacing_mut().interact_size.y = PHONE_TARGET;
            ui.spacing_mut().button_padding = egui::vec2(10.0, 8.0);
            ui.spacing_mut().slider_width = 150.0;
        }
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
            if !self.phone {
                ui.heading(format!("Instância {}", id.name()));
                ui.label(if is_master { "MESTRE" } else { "ESCRAVA" });
            }
            if selectable(ui, focused, "Foco MIDI").clicked() {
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
            if self.phone {
                ui.label(format!("{bpm:.0} BPM · {bar}/{total} · {elapsed}"));
            } else {
                ui.label(format!(
                    "{bpm:.1} BPM · compasso {bar}/{total} · {elapsed} / -{remaining}"
                ));
            }
            if !self.phone {
                let mut gain = self.perf.state.instance(id).gain;
                if ui
                    .add(
                        egui::Slider::new(&mut gain, 0.0..=1.0)
                            .text("Volume")
                            .custom_formatter(|v, _| percent(v)),
                    )
                    .changed()
                {
                    self.perf.state.instance_mut(id).gain = gain;
                }
                let meter = self.perf.state.instance(id).meter;
                ui.add(
                    egui::ProgressBar::new(meter)
                        .desired_width(70.0)
                        .desired_height(12.0),
                );
            }
        });
        if self.phone {
            ui.horizontal(|ui| {
                ui.label("Volume");
                let mut gain = self.perf.state.instance(id).gain;
                if ui
                    .add(egui::Slider::new(&mut gain, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    self.perf.state.instance_mut(id).gain = gain;
                }
                ui.label(format!("{:.0}%", gain * 100.0));
                let meter = self.perf.state.instance(id).meter;
                ui.add(
                    egui::ProgressBar::new(meter)
                        .desired_width(70.0)
                        .desired_height(12.0),
                );
            });
        }
        // focus instrument + live mode (same settings as standalone/plugin)
        if self.phone {
            // Five 48 px instrument targets across the phone width; the
            // focused instrument is filled and named below the row.
            let each = (ui.available_width() - 32.0) / 5.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for instrument in LiveInstrument::ALL {
                    let selected = self.perf.rig.instances[idx].focus == instrument;
                    if ui
                        .add_sized(
                            [each, PHONE_TARGET],
                            egui::Button::selectable(
                                selected,
                                RichText::new(instrument.name()).size(16.0).strong(),
                            ),
                        )
                        .clicked()
                    {
                        let mut effects = Vec::new();
                        self.perf.rig.set_focus(idx, instrument, &mut effects);
                        let _ = self.perf.apply_effects(effects);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Foco: {} · modo",
                    self.perf.rig.instances[idx].focus.name()
                ));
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
        } else {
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
        }
        // Classic rack (its original identity: no 707 row) plus the
        // compact 707 strip under it, in the skin's finish (the strip
        // keeps the 707 in the app with the Modern row's controls). At
        // 100% on the desktop the two fit the window's height together
        // (the common bar and the column header take the rest), so the
        // strip's sliders are never below the fold; zoomed, the scroll
        // area pans as before. On the phone the column scrolls by
        // design (one instance in focus).
        let layout_size = self.perf.skin.layout().size;
        let strip_size = self.perf.strip_skin.layout().size;
        let width = ui.available_width();
        let strip_h = (width * strip_size.y / strip_size.x).min(140.0 * self.zoom);
        let mut rack_h = (width * layout_size.y / layout_size.x).min(620.0 * self.zoom);
        if !self.phone && self.zoom <= 1.0 {
            let budget = ui.ctx().content_rect().height() - 220.0 - strip_h;
            rack_h = rack_h.min(budget.max(200.0));
        }
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, rack_h), egui::Sense::click());
        self.perf.draw_instance(ui, rect, id, now);
        let (strip_rect, strip_response) =
            ui.allocate_exact_size(egui::vec2(width, strip_h), egui::Sense::click());
        self.perf.draw_strip(ui, strip_rect, id, now);
        // Drag-drop onto the 707 strip: an audio file on a lane pad
        // loads that lane of this instance; elsewhere on the strip, the
        // selected lane. Native only.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dropped = ui.input(|i| i.raw.dropped_files.clone());
            let pos = ui.input(|i| i.pointer.latest_pos());
            if let Some(pos) = pos.filter(|p| strip_rect.contains(*p)) {
                for file in dropped {
                    let path = file.path();
                    if path.as_os_str().is_empty() {
                        continue;
                    }
                    let format = path
                        .extension()
                        .map(|e| e.to_string_lossy().to_ascii_lowercase())
                        .unwrap_or_default();
                    if !matches!(
                        format.as_str(),
                        "wav" | "aiff" | "aif" | "aifc" | "mp3" | "flac" | "ogg" | "oga"
                    ) {
                        continue;
                    }
                    // the strip's own margined fit, so the lane under
                    // the drop is the lane drawn there
                    let view = orb_ui::app::View::fit_size_margined(
                        strip_rect,
                        ui.ctx().pixels_per_point(),
                        strip_size,
                    );
                    let p = view.to_panel(pos);
                    let (px, py) = (p.x, p.y);
                    let mut lane = self.perf.instances[idx]
                        .panel
                        .sampler_inst
                        .saturating_sub(1)
                        .min(10);
                    for c in &self.perf.strip_skin.layout().controls {
                        if c.section == "ondamoler"
                            && px >= c.x
                            && px < c.x + c.w
                            && py >= c.y
                            && py < c.y + c.h
                            && let Some(n) = c
                                .name()
                                .strip_prefix("lane")
                                .and_then(|n| n.parse::<usize>().ok())
                            && (2..=12).contains(&n)
                        {
                            lane = n - 2;
                        }
                    }
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match std::fs::read(path) {
                        Ok(bytes) => {
                            self.perf.instances[idx].panel.sampler_inst = lane + 1;
                            match self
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
                                Err(e) => self.fail(e),
                            }
                        }
                        Err(e) => self.fail(format!("Não consegui ler {}: {e}", path.display())),
                    }
                }
            }
        }
        // Double tap/click on the rack: focus that instrument (by the
        // rack band touched; the Classic rack has four rows) and zoom
        // in on it (phone, Elton 23:37). On the 707 strip: the 707.
        let strip_tap = strip_response.double_clicked();
        if strip_tap || response.double_clicked() {
            let instrument = if strip_tap {
                LiveInstrument::Tr707
            } else {
                let pos = response.interact_pointer_pos().unwrap_or(rect.center());
                let band = (((pos.y - rect.top()) / rect.height().max(1.0)) * 4.0) as usize;
                LiveInstrument::ALL[band.min(3)]
            };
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

    #[cfg(target_os = "android")]
    fn load_lane_dialog(&mut self, _id: InstanceId, _lane: usize) {
        self.status = Some("707: carregue o sample pelo Reborn (LOAD) ou pela coleção".into());
    }

    #[cfg(target_os = "android")]
    fn open_file_dialog(&mut self, _id: InstanceId) {
        self.status = Some("Use Arquivo > Abrir da coleção…".into());
    }

    #[cfg(target_os = "android")]
    fn export_map_file(&mut self, _device: &str) {
        self.status = Some("Exportar mapa: use o desktop".into());
    }

    #[cfg(target_os = "android")]
    fn import_map_file(&mut self) {
        self.status = Some("Importar mapa: use o desktop".into());
    }

    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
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
                Err(e) => self.fail(e),
            },
            Err(e) => self.fail(format!("{}: {e}", path.display())),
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
        let screen = ctx.content_rect();
        egui::Window::new(format!("Abrir da coleção — Instância {}", id.name()))
            .open(&mut open)
            .collapsible(false)
            .constrain(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .max_width((screen.width() - 16.0).clamp(200.0, 560.0))
            .max_height((screen.height() - 16.0).max(200.0))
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
                    if selectable(ui, self.style_filter[idx].is_none(), "Todos").clicked() {
                        self.style_filter[idx] = None;
                    }
                    for style in &styles {
                        if selectable(
                            ui,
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
                            if selectable(ui, false, label).clicked() {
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
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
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
                let kit_names = orb_ui::document::kit_names_of(&source);
                let warning = kit_names
                    .iter()
                    .find(|n| n.as_str() != rbm::standard::NAME)
                    .map(|n| {
                        format!(
                            "O kit \"{n}\" da música não foi resolvido do arquivo local; toca o kit Standard."
                        )
                    });
                Ok(LoadedSong {
                    source,
                    song,
                    samples: Some(builtin_samples()),
                    warning,
                    kit_names,
                    kit_samples: [Some(builtin_samples()), Some(builtin_samples())],
                })
            });
        match result {
            Ok(loaded) => match self.perf.load_instance(id, loaded, title, None) {
                Ok(warning) => {
                    if let Some(w) = warning {
                        self.fail(w);
                    }
                    self.status = Some(format!("Instância {}: música aberta", id.name()));
                }
                Err(e) => self.fail(e),
            },
            Err(e) => self.fail(e),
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
                    if selectable(ui, testing, "Testar mapa").clicked() {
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
        ui.separator();
        ui.heading("Biblioteca de controladoras");
        ui.label(
            "Todos os mapas do índice no GitHub (busca por nome, \
             fabricante ou modelo). O mapa do dispositivo conectado \
             é reconhecido pelo scanner acima.",
        );
        self.library.ui(ui);
    }

    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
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
            Err(e) => self.fail(format!("Exportar mapa: {e}")),
        }
    }

    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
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
            Err(e) => self.fail(format!("Importar mapa: {e}")),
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
        let screen = ctx.content_rect();
        egui::Window::new(format!("Gerar mapa automático — {}", generator.source))
            .open(&mut open)
            .collapsible(false)
            .constrain(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .max_width((screen.width() - 16.0).max(200.0))
            .max_height((screen.height() - 16.0).max(200.0))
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
                                if selectable_value_row(ui, &mut cfg.role, role, role.name())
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
                                if selectable_value_row(
                                    ui,
                                    &mut cfg.destination,
                                    dest,
                                    dest.name(2),
                                )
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
                if selectable(ui, settings.mode == mode, mode.name()).clicked() {
                    settings.mode = mode;
                }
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
            if selectable(ui, settings.bend_range == 2, "±2 semitons").clicked() {
                settings.bend_range = 2;
            }
            if selectable(ui, settings.bend_range == 12, "±12 semitons").clicked() {
                settings.bend_range = 12;
            }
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
                if selectable(ui, settings.mod_target == target, name).clicked() {
                    settings.mod_target = target;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Aftertouch:");
            for (target, name) in targets {
                if selectable(ui, settings.aftertouch_target == target, name).clicked() {
                    settings.aftertouch_target = target;
                }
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
        orb_ui::backdrop::paint_pattern(ui, rect, self.desk);
        self.frames += 1;
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_midi();
        let statuses = self.perf.frame();
        for s in statuses {
            // The 707 row's LOAD SAMPLE: open the file dialog for the lane.
            if let Some(rest) = s.strip_prefix("load707:") {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let mut it = rest.split(':');
                    let idx: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                    let lane: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                    let id = if idx == 0 {
                        InstanceId::A
                    } else {
                        InstanceId::B
                    };
                    self.load_lane_dialog(id, lane);
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = rest;
                    self.status =
                        Some("707: solte um arquivo de áudio na página para carregar".into());
                }
            } else if let Some(rest) = s.strip_prefix("drumkit:") {
                // a kit-bar choice: download the mod (cache offline)
                // and apply it to that machine when it lands
                let mut it = rest.splitn(3, ':');
                let idx: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let machine: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let name = it.next().unwrap_or_default().to_string();
                let id = InstanceId::from_index(idx.min(1));
                self.status = Some(format!("Baixando kit {name}…"));
                let tx = self.kit_tx.clone();
                let catalog = self.catalog.as_deref().cloned().unwrap_or_default();
                let cache_dir = self.cache_dir.clone();
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::spawn(move || {
                    let (samples, warning) = orb_live_pa::catalog::block_on(load_mod_kit(
                        &catalog,
                        &name,
                        machine,
                        &cache_dir,
                        &builtin_samples(),
                    ));
                    let _ = tx.send(KitDone {
                        id,
                        machine,
                        name,
                        samples,
                        warning,
                    });
                });
                #[cfg(target_arch = "wasm32")]
                wasm_bindgen_futures::spawn_local(async move {
                    let (samples, warning) =
                        load_mod_kit(&catalog, &name, machine, &cache_dir, &builtin_samples())
                            .await;
                    let _ = tx.send(KitDone {
                        id,
                        machine,
                        name,
                        samples,
                        warning,
                    });
                });
            } else {
                self.status = Some(s);
            }
        }
        while let Ok(done) = self.kit_rx.try_recv() {
            self.perf
                .apply_drum_kit(done.id, done.machine, done.name.clone(), done.samples);
            self.status = done.warning.or_else(|| {
                let treated =
                    orb_ui::drum_kit_mastering::has_machine(&done.name, done.machine.min(1));
                Some(format!(
                    "Instância {} · Kit {} {} na {}",
                    done.id.name(),
                    done.name,
                    if treated {
                        "masterizado por voz"
                    } else {
                        "cru"
                    },
                    ["808", "909"][done.machine.min(1)]
                ))
            });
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
        self.phone = is_phone_width(rect.width());
        // FLUTUANTE (Elton 14/12): overlay sobre as instâncias, sem
        // reservar faixa — mostrar/fechar nunca move a interface
        if let Some(message) = self.errors.front().cloned() {
            let queued = self.errors.len() - 1;
            let content = ui.ctx().content_rect();
            let mut outcome = orb_ui::error_banner::BannerOutcome::default();
            egui::Area::new(egui::Id::unique("live_error_banner"))
                .order(egui::Order::Middle)
                .fixed_pos(egui::pos2(content.min.x + 12.0, content.min.y + 8.0))
                .fade_in(false)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    ui.set_width((content.width() - 24.0).clamp(40.0, content.width().max(40.0)));
                    outcome = orb_ui::error_banner::draw_banner(ui, &message, queued);
                });
            orb_ui::error_banner::consume_banner_buttons(ui.ctx(), &outcome, "live");
            let close = orb_ui::error_banner::banner_click(ui.ctx(), &outcome, &message);
            if close {
                self.errors.pop_front();
            }
        }
        // status: pílula flutuante no rodapé, fora das barras (a linha
        // dentro da barra mudava a altura dela e movia as instâncias)
        if let Some(status) = self.status.clone() {
            egui::Area::new(egui::Id::unique("live_status_pill"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(12.0, -12.0))
                .fade_in(false)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(
                            0x1f, 0x2d, 0x24, 0xe6,
                        ))
                        .stroke(egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgb(0x3d, 0x5c, 0x46),
                        ))
                        .inner_margin(egui::Margin::symmetric(10, 5))
                        .corner_radius(11.0)
                        .show(ui, |ui| {
                            ui.set_max_width(
                                (ui.ctx().content_rect().width() - 44.0).clamp(40.0, 640.0),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(status)
                                        .size(12.0)
                                        .color(egui::Color32::from_rgb(0xb8, 0xd8, 0xc0)),
                                )
                                .wrap(),
                            );
                        });
                });
        }
        egui::Panel::top("common")
            .frame(
                egui::Frame::default()
                    .fill(egui::Color32::from_rgb(0xe8, 0xe2, 0xd4))
                    .inner_margin(6.0),
            )
            .show(ui, |ui| {
                if self.phone {
                    self.common_bar_phone(ui, now);
                } else {
                    self.common_bar(ui, now);
                }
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
                if self.phone {
                    // Phone (Elton approved 12/12 13:35): ONE instance
                    // in focus at readable/touchable size, large A/B
                    // switch on top; pinch zoom + drag pan remain as the
                    // complement for one instrument band.
                    self.ab_switch(ui);
                    ui.add_space(6.0);
                    let avail = ui.available_rect_before_wrap();
                    let content_w = (avail.width() * self.zoom).max(avail.width());
                    let layout = self.perf.skin.layout().size;
                    let rack_w = (content_w - 20.0).max(80.0);
                    let rack_h = rack_w * layout.y / layout.x;
                    let content_h = avail.height().max(rack_h + 560.0);
                    let id = InstanceId::from_index(self.phone_focus);
                    // Vertical-only at 100% bounds the column width;
                    // both axes only when zoomed (pan complement).
                    let scroll = if self.zoom > 1.0 {
                        egui::ScrollArea::both()
                    } else {
                        egui::ScrollArea::vertical()
                    };
                    scroll
                        .id_salt("phone-focus")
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
                            let rect = egui::Rect::from_min_size(
                                egui::pos2(content.min.x + 2.0, content.min.y + 2.0),
                                egui::vec2(content_w - 4.0, content_h - 4.0),
                            );
                            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                                egui::Frame::default()
                                    .fill(egui::Color32::from_rgb(0xe8, 0xe2, 0xd4))
                                    .corner_radius(6.0)
                                    .inner_margin(6.0)
                                    .show(ui, |ui| {
                                        ui.set_width(content_w - 16.0);
                                        self.column(ui, id, now);
                                    });
                            });
                        });
                } else {
                    let avail = ui.available_rect_before_wrap();
                    // Desktop: two Reborns side by side inside the
                    // background window; pinch zoom + drag pan focus one
                    // instrument.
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
                }
                self.perf.flush(ui);
            });
        let ctx = ui.ctx().clone();
        #[cfg(not(target_arch = "wasm32"))]
        self.generator_window(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        orb_ui::update::update_ui(&ctx, true);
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
    fn top_strip_sync_label_is_one_short_line() {
        assert_eq!(sync_state_label(true, true), "Sync travada");
        assert_eq!(sync_state_label(false, true), "Sync corrigindo");
        assert_eq!(sync_state_label(false, false), "Sync auto");
    }

    #[test]
    fn phone_width_focuses_one_instance() {
        assert!(is_phone_width(390.0));
        assert!(is_phone_width(699.0));
        assert!(!is_phone_width(700.0));
        assert!(!is_phone_width(1600.0));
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

    /// O caminho fatal do Live PA: página com banner Recarregar/Copiar/
    /// Fechar em PT, panic web mostrando esse banner, e o nativo com
    /// crash hook + caixa (nunca só stderr/console).
    #[test]
    fn live_fatal_path_has_banner_and_box() {
        let html = include_str!("../live.html");
        for needle in [
            "live-error",
            "live-error-text",
            "Recarregar",
            "Copiar",
            "Fechar",
            "O Live PA não conseguiu iniciar",
        ] {
            assert!(html.contains(needle), "live.html: {needle}");
        }
        let web = include_str!("web.rs");
        assert!(web.contains("live-error-text"), "panic web mostra o banner");
        assert!(web.contains("parou por um erro interno"), "panic em PT");
        let main = include_str!("main.rs");
        assert!(main.contains("crash::install"), "crash hook nativo");
        assert!(main.contains("crash::fatal_box"), "janela fatal com caixa");
        assert!(main.contains("não conseguiu abrir a janela"), "fatal em PT");
    }
}
