//! The live performance: two complete Reborn instances, one per side.
//!
//! Each instance is a full rack (its own panel, link, Studio state and
//! song) drawn in the literal Classic skin, plus a compact 707 strip in
//! the app under the rack. The Classic keeps its original identity (no
//! 707 row, Elton 12/12 20:54); the strip is the Modern sampler row in
//! the skin's own finish (kit bar, pads, ORG sliders, pages, steps —
//! the same controls as the Modern rack's row), never an egui block.
//! There is no DJ surface: no Auto
//! Mix, cue, EQ, pitch/nudge/scratch, playlist or waveform. The mix is
//! the two instance volumes and the master gain at a fixed center; the
//! internal `LiveMix` plumbing stays with EQ flat and cue off until
//! D-LIVE-4 extracts it.
//!
//! MIDI is the shared `orb_player::live::LiveRig` — the same core the
//! standalone runs with one instance (parity rule, Elton 11/12 20:18):
//! source-aware routing, BCD only from BCD ports, Learn with instance +
//! instrument, P0+P1 playing over the patterns, external clock. This
//! module adds what is two-instance by nature: master/slave sync with a
//! preserved ratio, quantized entry/exit and phase correction.

use std::sync::Arc;

use egui::{Rect, Ui};
use orb_engine::samples::SampleSet;
use orb_engine::song::{Song, TICKS_PER_BAR};
#[cfg(not(target_arch = "wasm32"))]
use orb_player::Audio;
use orb_player::live::{LedInputs, LiveContext, LiveEffect, LiveRig, compute_leds};
use orb_player::live_mix::LiveMix;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::output::LiveSlot;
use orb_player::{Command, Snapshot};

/// One instance's boxed transport (the Live PA pair).
#[cfg(target_arch = "wasm32")]
type BoxedTransport = Box<dyn orb_player::remote::Transport>;
use orb_ui::app::{View, flush_part_textures};
use orb_ui::embed::Lit;
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::panel_input::deck_panel_input;
use orb_ui::skin::{Ctl, Frame, Skin};
use orb_ui::studio::{StudioState, apply_live_effect, live_context, studio_frame_events};

use crate::catalog::LoadedSong;
use crate::instance::{InstanceId, InstanceState, LivePaState, aligned_slave_tick};

const SEND_MIN_MILLI: u32 = 20_000;
const SEND_MAX_MILLI: u32 = 1_000_000;

/// One performance instance: a complete Reborn rack.
pub struct Instance {
    pub id: InstanceId,
    pub panel: Panel,
    pub link: Option<Link>,
    pub studio: StudioState,
    pub title: Option<String>,
    pub catalog_path: Option<String>,
    song: Option<Song>,
    source: Option<rbs::Song>,
    samples: Option<Arc<SampleSet>>,
    /// Each machine's kit samples + name (Elton, 14/12), so a kit-bar
    /// change on one machine recomposes with the other's half kept.
    kit_samples: [Option<Arc<SampleSet>>; 2],
    pub kit_names: [String; 2],
    pub loaded_generation: u32,
}

impl Instance {
    pub fn new(id: InstanceId) -> Self {
        Self {
            id,
            panel: Panel::new(),
            link: None,
            studio: StudioState::default(),
            title: None,
            catalog_path: None,
            song: None,
            source: None,
            samples: None,
            kit_samples: [None, None],
            kit_names: [
                orb_cli::mods::STANDARD.to_string(),
                orb_cli::mods::STANDARD.to_string(),
            ],
            loaded_generation: 0,
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.song.is_some()
    }

    pub fn snapshot(&mut self) -> Option<Snapshot> {
        self.link.as_mut().map(|l| *l.player().snapshot())
    }

    pub fn send(&mut self, cmd: Command) {
        if let Some(l) = self.link.as_mut() {
            l.send([cmd]);
        }
    }

    pub fn send_extension(&mut self, cmd: Command) {
        if let Some(l) = self.link.as_mut() {
            l.send_extension(cmd);
        }
    }

    /// Load a song whole: engine song + kit, then the document's Studio
    /// chunks (SMPL 707, RACK modules, dedicated FX, bitcrusher) — the
    /// same path the standalone takes. Returns a warning when samples
    /// were skipped.
    pub fn load(
        &mut self,
        song: Song,
        source: rbs::Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        catalog_path: Option<String>,
    ) -> Result<Option<String>, String> {
        let kit_names = orb_ui::document::kit_names_of(&source);
        self.load_kits(
            song,
            source,
            samples,
            title,
            catalog_path,
            kit_names,
            [None, None],
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn load_kits(
        &mut self,
        song: Song,
        source: rbs::Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        catalog_path: Option<String>,
        kit_names: [String; 2],
        kit_samples: [Option<Arc<SampleSet>>; 2],
    ) -> Result<Option<String>, String> {
        let Some(l) = self.link.as_mut() else {
            return Err("o áudio da performance não está ligado".into());
        };
        l.load(&song, samples.clone(), &mut self.panel)
            .map_err(|e| format!("{title}: a música foi recusada ({e:?})"))?;
        self.loaded_generation = l.open_generation();
        let studio_load = self.studio.from_song(&mut self.panel, &source);
        // every slot (lanes 0..=10, alternates 11..=14): the new
        // song's wave, or empty — a previous song's sample must never
        // leak into this one
        for (lane, wave) in studio_load.waves {
            self.send_extension(Command::StudioSample {
                lane: lane as u8,
                wave: wave.map(Box::new),
            });
        }
        let settings = self.studio.settings(&self.panel);
        self.send_extension(Command::StudioSettings(Box::new(settings)));
        self.title = Some(title);
        self.catalog_path = catalog_path;
        self.song = Some(song);
        self.source = Some(source);
        self.samples = samples;
        self.kit_names = kit_names.clone();
        self.panel.drum_kit = kit_names;
        self.panel.drum_kit_list = None;
        self.kit_samples = kit_samples;
        Ok((!studio_load.skipped.is_empty()).then(|| {
            format!(
                "707: samples ignorados ({})",
                studio_load.skipped.join(", ")
            )
        }))
    }

    /// Draw the Classic rack into `rect`.
    pub fn draw(&mut self, ui: &mut Ui, rect: Rect, skin: &Arc<dyn Skin>, now: f64) {
        let layout = skin.layout();
        let ppp = ui.ctx().pixels_per_point();
        // the same desk margin as the standalone rack, so neither
        // instance's panel touches its half's edge (the 707's sliders
        // were cut at exact-fit heights)
        let view = View::fit_size_margined(rect, ppp, layout.size);
        let deck_id = match self.id {
            InstanceId::A => orb_player::live_mix::SideId::A,
            InstanceId::B => orb_player::live_mix::SideId::B,
        };
        let pressed = deck_panel_input(
            ui,
            &view,
            layout,
            &mut self.panel,
            self.link.as_mut(),
            deck_id,
        );
        let hidden = |c: &Ctl| self.panel.hidden(c);
        let lit = Lit::default();
        let frame = Frame {
            panel: &self.panel,
            pressed: &pressed,
            now,
            lit: &lit,
            plugin: false,
            hidden: &hidden,
            logo_t: None,
            mod_name: self.title.as_deref().unwrap_or(""),
            splash: None,
        };
        skin.paint(ui, &view, &frame);
    }
}

/// The performance audio (native stream / web output).
pub struct PerfAudio {
    #[cfg(not(target_arch = "wasm32"))]
    stream: Option<orb_player::output::Stream>,
    #[cfg(target_arch = "wasm32")]
    output: Option<orb_player::web::WebOutput>,
}

impl PerfAudio {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(audio_a: Audio, audio_b: Audio) -> Result<Self, String> {
        let stream = orb_player::output::start(audio_a).map_err(|e| format!("áudio: {e}"))?;
        stream.live_slot().give(audio_b);
        Ok(Self {
            stream: Some(stream),
        })
    }

    #[cfg(target_arch = "wasm32")]
    pub fn from_output(output: orb_player::web::WebOutput) -> Self {
        // A gesture rebuilds a context/worklet that cannot play any more
        // (task-329, as the main web app): without this the recovery
        // machine closes a broken context and every later gesture only
        // resumes the closed one — loaded songs, Play showing, no sound
        // until a reload (Elton, 14/12/2026).
        output.enable_rebuild();
        Self {
            output: Some(output),
        }
    }

    /// Resume the context now (a Play/Load click; the output's own
    /// gesture listeners already resume in the gesture itself).
    #[cfg(target_arch = "wasm32")]
    pub fn resume(&self) {
        if let Some(o) = &self.output {
            let _ = o.resume();
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn audible(&self) -> bool {
        self.output.as_ref().is_some_and(|o| o.audible())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn take_stopped(&self) -> bool {
        self.output.as_ref().is_some_and(|o| o.take_stopped())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn poll_recovery(&mut self) -> Option<&'static str> {
        self.output.as_mut().and_then(|o| o.poll_recovery())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn restore_failed(&self) {
        if let Some(o) = &self.output {
            o.restore_failed();
        }
    }

    /// The rebuilt output's two nodes: re-enter the two-node mix and
    /// lend both transports again (a rebuild drops the second node
    /// with the old context).
    #[cfg(target_arch = "wasm32")]
    pub fn rebuilt_transports(
        &mut self,
        mix: &LiveMix,
    ) -> Result<(BoxedTransport, BoxedTransport), String> {
        let o = self
            .output
            .as_mut()
            .ok_or("o áudio da performance não está ligado")?;
        o.live_enter(mix).map_err(|e| format!("áudio: {e:?}"))?;
        let a = Box::new(o.transport()) as Box<dyn orb_player::remote::Transport>;
        let b = o
            .dj_transport()
            .ok_or("a segunda instância ficou sem saída de áudio")?;
        Ok((a, Box::new(b) as Box<dyn orb_player::remote::Transport>))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn slot(&self) -> Option<Arc<LiveSlot>> {
        self.stream.as_ref().map(|s| s.live_slot())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn set_gains(&mut self, mix: &LiveMix) {
        if let Some(o) = self.output.as_mut() {
            o.dj_set_gains(mix);
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn take_output(&mut self) -> Option<orb_player::web::WebOutput> {
        self.output.take()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingAction {
    Enter,
    Exit,
}

/// A quantized entry/exit waiting for the other instance's next bar.
#[derive(Clone, Copy)]
struct Pending {
    id: InstanceId,
    action: PendingAction,
    /// The other instance's tick at which it fires (its next bar).
    at_other_tick: u32,
}

/// The performance: two instances, the sync state and the shared rig.
pub struct PerfMode {
    pub instances: [Instance; 2],
    pub state: LivePaState,
    pub rig: LiveRig,
    pub audio: Option<PerfAudio>,
    pub skin: Arc<dyn Skin>,
    /// The compact 707 strip's skin: the Modern rack's sampler row alone
    /// (the focused row), in the skin's own finish — the Classic rack
    /// above it keeps its original identity, with no 707 row.
    pub strip_skin: Arc<dyn Skin>,
    pub enter_warning: Option<String>,
    last_tempo: [u32; 2],
    /// The GitHub 707 kit library lists in the background (the app
    /// enables it; tests stay offline).
    kit_library_on: bool,
    /// Each instance's kit whose samples are on its lanes.
    kit_applied: [String; 2],
    /// Each instance's remote kit downloading: (token, name, previous).
    kit_pending: [Option<(u64, String, String)>; 2],
    /// Each instance's kit whose restore was already tried (the
    /// standalone's `kit_restore_tried`, per instance).
    kit_restore_tried: [String; 2],
    last_snap: [Snapshot; 2],
    pending: Option<Pending>,
    last_correction_bar: Option<u32>,
    shuffle: [u8; 2],
    /// The web output could be heard at the last frame (the status
    /// line says when that changes, never silence without a cause).
    #[cfg(target_arch = "wasm32")]
    web_audible: bool,
    /// Recognized controllers and their library maps, per source
    /// port (native only; the web has no MIDI ports).
    #[cfg(not(target_arch = "wasm32"))]
    devices: Vec<orb_ui::controllers::ActiveDevice>,
    #[cfg(not(target_arch = "wasm32"))]
    recognizing: Vec<orb_ui::controllers::Recognizing>,
    #[cfg(not(target_arch = "wasm32"))]
    last_tick_us: u64,
}

impl Default for PerfMode {
    fn default() -> Self {
        Self::new()
    }
}

impl PerfMode {
    pub fn new() -> Self {
        Self {
            instances: [Instance::new(InstanceId::A), Instance::new(InstanceId::B)],
            state: LivePaState::default(),
            rig: LiveRig::new(2),
            audio: None,
            // The literal Classic skin on both instances (Elton 11/12),
            // its original identity: no 707 row (Elton 12/12 20:54).
            skin: orb_ui::skin::svg::deenbee_classic(),
            // The 707 stays in the app as the declared compact strip
            // under each rack: the Modern sampler row in its own finish.
            strip_skin: orb_ui::skin::svg::modern()
                .focused(4)
                .expect("the modern sampler row focuses"),
            enter_warning: None,
            last_tempo: [0, 0],
            kit_library_on: false,
            kit_applied: [
                orb_ui::model::SAMPLER_KITS[0].to_string(),
                orb_ui::model::SAMPLER_KITS[0].to_string(),
            ],
            kit_pending: [None, None],
            kit_restore_tried: [String::new(), String::new()],
            last_snap: [Snapshot::default(), Snapshot::default()],
            pending: None,
            last_correction_bar: None,
            shuffle: [0, 0],
            #[cfg(target_arch = "wasm32")]
            web_audible: true,
            #[cfg(not(target_arch = "wasm32"))]
            devices: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            recognizing: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            last_tick_us: 0,
        }
    }

    /// The app enables the GitHub 707 kit library: its index downloads
    /// in the background and both instances' kit bars list it.
    pub fn enable_kit_library(&mut self) {
        self.kit_library_on = true;
    }

    pub fn instance(&mut self, id: InstanceId) -> &mut Instance {
        &mut self.instances[id.index()]
    }

    pub fn snapshot(&self, id: InstanceId) -> Snapshot {
        self.last_snap[id.index()]
    }

    pub fn master(&self) -> InstanceId {
        self.state.master
    }

    /// The performance mix: the two instance volumes and the master
    /// at a fixed center (`xfade: 0.5`, both instances audible — the
    /// DJ default `xfade: 0.0` would silence instance B), EQ flat,
    /// cue off. The one mix the native callback, the web gain graph
    /// and a rebuilt web output all take.
    pub fn live_mix(&self) -> LiveMix {
        LiveMix {
            xfade: 0.5,
            gain_a: self.state.a.gain,
            gain_b: self.state.b.gain,
            master: self.state.master_gain,
            split_cue: false,
            cue_side: None,
            eq_a: [1.0; 3],
            eq_b: [1.0; 3],
            rack_preset: self.state.rack_preset,
        }
    }

    /// Enter (native): build both links, reload kept songs, start audio.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn enter(&mut self, samples: Option<Arc<SampleSet>>) -> Result<(), String> {
        let tables = Arc::new(orb_engine::tables::Tables::new());
        let mut audios = Vec::new();
        for id in [InstanceId::A, InstanceId::B] {
            let inst = self.instance(id);
            if inst.link.is_none() {
                let (link, audio) = Link::new(tables.clone(), samples.clone());
                inst.link = Some(link);
                audios.push(audio);
            }
        }
        if audios.len() == 2 {
            let [audio_a, audio_b] = audios.try_into().map_err(|_| "links incompletos")?;
            match PerfAudio::new(audio_a, audio_b) {
                Ok(audio) => self.audio = Some(audio),
                // No audio device (the Linux VM): the instances still
                // load and play silently, like the standalone — never a
                // dead window that cannot even LOAD.
                Err(e) => {
                    self.enter_warning = Some(format!(
                        "Sem dispositivo de áudio ({e}) — as instâncias carregam sem som"
                    ));
                }
            }
        }
        self.reload_kept()?;
        self.last_tempo = [0, 0];
        Ok(())
    }

    /// Enter on the web with the page's two transports.
    #[cfg(target_arch = "wasm32")]
    pub fn enter_web_transports(
        &mut self,
        transport_a: Box<dyn orb_player::remote::Transport>,
        transport_b: Box<dyn orb_player::remote::Transport>,
        samples: Option<Arc<SampleSet>>,
    ) -> Result<(), String> {
        let tables = Arc::new(orb_engine::tables::Tables::new());
        for (id, transport) in [(InstanceId::A, transport_a), (InstanceId::B, transport_b)] {
            let player =
                orb_player::remote::Player::new(tables.clone(), samples.clone(), transport);
            let link = Link::with_port(Box::new(WebPort(player)), tables.clone(), samples.clone());
            self.instance(id).link = Some(link);
        }
        if let Err(e) = self.reload_kept() {
            self.enter_warning = Some(e);
        }
        self.last_tempo = [0, 0];
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn adopt_output(&mut self, output: orb_player::web::WebOutput) {
        self.audio = Some(PerfAudio::from_output(output));
    }

    #[cfg(target_arch = "wasm32")]
    pub fn take_output(&mut self) -> Option<orb_player::web::WebOutput> {
        self.audio.as_mut().and_then(|a| a.take_output())
    }

    fn reload_kept(&mut self) -> Result<(), String> {
        for id in [InstanceId::A, InstanceId::B] {
            let kept = {
                let inst = self.instance(id);
                match (&inst.song, &inst.source) {
                    (Some(song), Some(source)) => Some((
                        song.clone(),
                        source.clone(),
                        inst.samples.clone(),
                        inst.title.clone().unwrap_or_default(),
                        inst.catalog_path.clone(),
                    )),
                    _ => None,
                }
            };
            if let Some((song, source, samples, title, path)) = kept {
                self.instance(id).load(song, source, samples, title, path)?;
                self.apply_settings_effects(id);
            }
        }
        Ok(())
    }

    pub fn leave(&mut self) {
        for id in [InstanceId::A, InstanceId::B] {
            self.instance(id).send(Command::Stop);
            self.instance(id).link = None;
            self.instance(id).loaded_generation = 0;
        }
        self.audio = None;
        self.pending = None;
        self.last_tempo = [0, 0];
    }

    /// A kit-bar choice landed (downloaded by the app): that machine
    /// takes the kit's half, the other keeps its own; patterns, mix
    /// and effects untouched. `samples` is the chosen kit's whole set.
    pub fn apply_drum_kit(
        &mut self,
        id: InstanceId,
        machine: usize,
        name: String,
        samples: Arc<SampleSet>,
    ) {
        let inst = self.instance(id);
        inst.kit_samples[machine] = Some(samples);
        inst.kit_names[machine] = name.clone();
        inst.panel.drum_kit[machine] = name;
        let composed = match (&inst.kit_samples[0], &inst.kit_samples[1]) {
            (Some(a), Some(b)) => Arc::new(SampleSet::composed(a, b)),
            (Some(a), None) => a.clone(),
            (None, Some(b)) => b.clone(),
            (None, None) => return,
        };
        inst.samples = Some(composed.clone());
        if let Some(link) = &mut inst.link {
            link.set_mod(composed, &mut inst.panel);
        }
    }

    /// Load a catalog song into one instance and re-lock the sync.
    pub fn load_instance(
        &mut self,
        id: InstanceId,
        loaded: LoadedSong,
        title: String,
        catalog_path: Option<String>,
    ) -> Result<Option<String>, String> {
        #[cfg(target_arch = "wasm32")]
        if let Some(a) = self.audio.as_ref() {
            a.resume();
        }
        let loaded_state = InstanceState::loaded(id, &loaded.song, title.clone());
        let gain = self.state.instance(id).gain;
        let warning = loaded.warning.clone();
        let studio_warning = self.instance(id).load_kits(
            loaded.song,
            loaded.source,
            loaded.samples,
            title,
            catalog_path.clone(),
            loaded.kit_names,
            loaded.kit_samples,
        )?;
        let mut state = loaded_state;
        state.gain = gain;
        state.catalog_path = catalog_path;
        *self.state.instance_mut(id) = state;
        self.state.relock();
        self.last_tempo[id.index()] = 0;
        self.apply_settings_effects(id);
        Ok(warning.or(studio_warning))
    }

    fn apply_settings_effects(&mut self, id: InstanceId) {
        let effects = self.rig.instances[id.index()].settings_effects(id.index());
        self.apply_effects(effects);
    }

    /// Make `id` the master (the other becomes the synced slave).
    pub fn set_master(&mut self, id: InstanceId) {
        self.state.set_master(id);
        self.rig.master_instance = id.index();
        self.last_tempo = [0, 0];
        self.last_correction_bar = None;
    }

    /// The master tempo from the UI/TAP/Learn (BPM×1000).
    pub fn set_master_tempo(&mut self, milli: u32) {
        let master = self.master();
        self.state.instance_mut(master).file_bpm = milli as f32 / 1000.0;
    }

    pub fn master_tempo_milli(&self) -> u32 {
        (self.state.effective_bpm(self.master()) * 1000.0).round() as u32
    }

    // ---- transport with quantized entry/exit ----

    pub fn play(&mut self, id: InstanceId) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        if let Some(a) = self.audio.as_ref() {
            a.resume();
        }
        if !self.state.instance(id).is_loaded() {
            return Some(format!("Instância {} sem música carregada", id.name()));
        }
        if self.state.instance(id).playing {
            return None;
        }
        let other = id.other();
        if self.state.instance(other).playing {
            let at = next_bar(self.state.instance(other).tick);
            self.pending = Some(Pending {
                id,
                action: PendingAction::Enter,
                at_other_tick: at,
            });
            return Some(format!("Instância {} entra no próximo compasso", id.name()));
        }
        if self.state.instance(other).is_loaded() {
            // both stopped: start together, phase-aligned at bar starts
            for side in [InstanceId::A, InstanceId::B] {
                let bar = bar_start(self.state.instance(side).tick);
                self.instance(side).send(Command::Locate(bar));
                self.instance(side).send(Command::Play);
                self.state.instance_mut(side).playing = true;
            }
            return Some("As duas instâncias começam juntas".into());
        }
        self.instance(id).send(Command::Play);
        self.state.instance_mut(id).playing = true;
        None
    }

    pub fn stop(&mut self, id: InstanceId) -> Option<String> {
        if id == self.master() {
            // the master stops: both stop, now
            self.pending = None;
            for side in [InstanceId::A, InstanceId::B] {
                self.instance(side).send(Command::Stop);
                self.state.instance_mut(side).playing = false;
            }
            return None;
        }
        let master = self.master();
        if self.state.instance(master).playing && self.state.instance(id).playing {
            let at = next_bar(self.state.instance(master).tick);
            self.pending = Some(Pending {
                id,
                action: PendingAction::Exit,
                at_other_tick: at,
            });
            return Some(format!("Instância {} sai no próximo compasso", id.name()));
        }
        self.instance(id).send(Command::Stop);
        self.state.instance_mut(id).playing = false;
        None
    }

    pub fn toggle(&mut self, id: InstanceId) -> Option<String> {
        if let Some(p) = self.pending
            && p.id == id
            && p.action == PendingAction::Enter
        {
            self.pending = None;
            return Some(format!("Entrada da instância {} cancelada", id.name()));
        }
        if self.state.instance(id).playing {
            self.stop(id)
        } else {
            self.play(id)
        }
    }

    pub fn pending_entry(&self, id: InstanceId) -> bool {
        self.pending
            .is_some_and(|p| p.id == id && p.action == PendingAction::Enter)
    }

    fn step_pending(&mut self) {
        let Some(p) = self.pending else {
            return;
        };
        let other = p.id.other();
        if !self.state.instance(other).playing {
            // the reference stopped: enter/exit now
            self.pending = None;
            self.fire_pending(p);
            return;
        }
        if self.state.instance(other).tick >= p.at_other_tick {
            self.pending = None;
            self.fire_pending(p);
        }
    }

    fn fire_pending(&mut self, p: Pending) {
        match p.action {
            PendingAction::Enter => {
                let bar = bar_start(self.state.instance(p.id).tick);
                self.instance(p.id).send(Command::Locate(bar));
                self.instance(p.id).send(Command::Play);
                self.state.instance_mut(p.id).playing = true;
            }
            PendingAction::Exit => {
                self.instance(p.id).send(Command::Stop);
                self.state.instance_mut(p.id).playing = false;
            }
        }
    }

    // ---- MIDI (shared rig) ----

    fn context(&self) -> LiveContext {
        let mut ctx = LiveContext::new(2);
        for id in [InstanceId::A, InstanceId::B] {
            let inst = &self.instances[id.index()];
            ctx.instances[id.index()] = live_context(
                &inst.panel,
                self.last_snap[id.index()],
                self.state.instance(id).gain,
            );
        }
        ctx.master_gain = self.state.master_gain;
        ctx.tempo = self.master_tempo_milli();
        ctx
    }

    /// Feed raw bytes from one named source. Returns (statuses, persist).
    /// A recognized controller's library map claims its controls
    /// first (Learn > map > Standard, checked against the rig's
    /// Learn map by source+channel+CC/note); anything else goes
    /// through the rig.
    pub fn feed(&mut self, source: &str, time_us: u64, bytes: &[u8]) -> (Vec<String>, bool) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(effects) = self.controller_feed(source, bytes) {
            return self.apply_effects(effects);
        }
        let ctx = self.context();
        let effects = self.rig.feed(source, time_us, bytes, &ctx);
        self.apply_effects(effects)
    }

    /// Every frame: the external clock (tempo/transport/position to the
    /// master; the slave follows the internal lock), plus the
    /// controller maps' pickup refresh and smoothing tick with
    /// the real frame dt.
    pub fn tick_clock(&mut self, time_us: u64) -> (Vec<String>, bool) {
        let ctx = self.context();
        let effects = self.rig.tick(time_us, &ctx);
        #[cfg(not(target_arch = "wasm32"))]
        let mut effects = effects;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dt_ms = if self.last_tick_us == 0 {
                16.0
            } else {
                (time_us.saturating_sub(self.last_tick_us)) as f32 / 1000.0
            };
            self.last_tick_us = time_us;
            self.sync_controller_software();
            let mut smoothed = Vec::new();
            for device in &mut self.devices {
                smoothed.push(device.tick(dt_ms));
            }
            for outputs in smoothed {
                effects.extend(self.routed_effects(outputs));
            }
        }
        self.apply_effects(effects)
    }

    pub fn source_removed(&mut self, source: &str) -> (Vec<String>, bool) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.devices.retain(|d| d.port != source);
            self.recognizing.retain(|r| r.port != source);
        }
        let effects = self.rig.source_removed(source);
        self.apply_effects(effects)
    }

    /// One message through the source's library map (native):
    /// recognition starts on first sight of a source, the map
    /// downloads/caches on a worker thread, and until it arrives
    /// the source stays generic through the rig.
    #[cfg(not(target_arch = "wasm32"))]
    fn controller_feed(&mut self, source: &str, bytes: &[u8]) -> Option<Vec<LiveEffect>> {
        use orb_player::live::LearnTrigger;
        if !self.devices.iter().any(|d| d.port == source)
            && !self.recognizing.iter().any(|r| r.port == source)
        {
            self.recognizing
                .push(orb_ui::controllers::Recognizing::spawn(source.to_string()));
        }
        let mut i = 0;
        while i < self.recognizing.len() {
            match self.recognizing[i].poll() {
                Some(answer) => {
                    let rec = self.recognizing.remove(i);
                    if let Some(map) = answer {
                        self.devices
                            .push(orb_ui::controllers::ActiveDevice::from_map(rec.port, &map));
                    }
                }
                None => i += 1,
            }
        }
        let at = self.devices.iter().position(|d| d.port == source)?;
        let armed = self.rig.armed().is_some() || self.rig.armed_anchor.is_some();
        let outputs = {
            let learn = &self.rig.learn;
            self.devices[at].feed(bytes, |msg| {
                if armed {
                    return true;
                }
                let trigger = match msg {
                    orb_controllers::MidiMessage::ControlChange {
                        channel, number, ..
                    } => LearnTrigger::Cc {
                        channel: channel.saturating_sub(1),
                        cc: number,
                    },
                    orb_controllers::MidiMessage::NoteOn {
                        channel, number, ..
                    }
                    | orb_controllers::MidiMessage::NoteOff { channel, number } => {
                        LearnTrigger::Note {
                            channel: channel.saturating_sub(1),
                            note: number,
                        }
                    }
                    orb_controllers::MidiMessage::PitchBend { .. } => return false,
                };
                learn.find(source, trigger).is_some()
            })?
        };
        Some(self.routed_effects(outputs))
    }

    /// Seed/refresh every device's pickup from both instances'
    /// snapshots (panel edits re-arm it).
    #[cfg(not(target_arch = "wasm32"))]
    fn sync_controller_software(&mut self) {
        let states: [orb_ui::controllers::SoftwareState<'_>; 2] = [InstanceId::A, InstanceId::B]
            .map(|id| {
                let inst = &self.instances[id.index()];
                orb_ui::controllers::SoftwareState {
                    snap: &self.last_snap[id.index()],
                    studio_params: inst.panel.sampler_params(),
                    studio_level: (inst.panel.stored_fader("mixer5.level", 800) * 127 / 1000)
                        .clamp(0, 127) as u8,
                    studio_pan: (inst.panel.stored_knob("mixer5.pan", 500) * 127 / 1000)
                        .clamp(0, 127) as u8,
                    gain: self.state.instance(id).gain,
                    focus: self.rig.instances[id.index()].focus,
                }
            });
        for device in &mut self.devices {
            device.sync_software([Some(states[0]), Some(states[1])]);
        }
    }

    /// Routed outputs per instance as live effects.
    #[cfg(not(target_arch = "wasm32"))]
    fn routed_effects(
        &mut self,
        outputs: [Vec<orb_player::controllers::Routed>; 2],
    ) -> Vec<LiveEffect> {
        use orb_player::controllers::Routed;
        let mut effects = Vec::new();
        for (i, routed) in outputs.into_iter().enumerate() {
            for routed in routed {
                match routed {
                    Routed::Load(_) => effects.push(LiveEffect::Status(
                        "Load: carregue pelo catálogo da instância".into(),
                    )),
                    Routed::Macro { index, .. } => effects.push(LiveEffect::Status(format!(
                        "Macro {} sem função (ainda não há macros)",
                        index + 1
                    ))),
                    Routed::TransposeLatch(on) => {
                        self.rig.instances[i].settings.transpose_latch = on;
                        effects.push(LiveEffect::SettingsChanged { instance: i });
                    }
                    Routed::InstanceFocus(inst) => {
                        self.rig.focus_instance = match inst {
                            orb_controllers::Instance::B => 1,
                            _ => 0,
                        };
                        effects.push(LiveEffect::FocusInstance(self.rig.focus_instance));
                    }
                    other => {
                        if let Some(effect) = orb_player::controllers::to_live_effect(other, i) {
                            effects.push(effect);
                        }
                    }
                }
            }
        }
        effects
    }

    /// Apply rig effects. Returns (statuses, persist-needed).
    pub fn apply_effects(&mut self, effects: Vec<LiveEffect>) -> (Vec<String>, bool) {
        let mut statuses = Vec::new();
        let mut persist = false;
        for effect in effects {
            match effect {
                LiveEffect::Play { instance } => {
                    if let Some(s) = self.play(InstanceId::from_index(instance)) {
                        statuses.push(s);
                    }
                }
                LiveEffect::Stop { instance } | LiveEffect::EnsureStopped { instance } => {
                    let id = InstanceId::from_index(instance);
                    // Note mode / explicit stop of one side: immediate,
                    // and never stops the other side through the master
                    // rule unless it is the master transport itself.
                    self.instance(id).send(Command::Stop);
                    self.state.instance_mut(id).playing = false;
                    if self.pending.is_some_and(|p| p.id == id) {
                        self.pending = None;
                    }
                }
                LiveEffect::PlayToggle { instance } => {
                    if let Some(s) = self.toggle(InstanceId::from_index(instance)) {
                        statuses.push(s);
                    }
                }
                LiveEffect::Gain { instance, value } => {
                    self.state
                        .instance_mut(InstanceId::from_index(instance))
                        .gain = value.clamp(0.0, 1.0);
                }
                LiveEffect::MasterGain(value) => {
                    self.state.master_gain = value.clamp(0.0, 1.0);
                }
                LiveEffect::Tempo(milli) => {
                    if self.rig.clock_following() {
                        statuses.push("Tempo pelo clock externo".into());
                    } else {
                        self.set_master_tempo(milli);
                    }
                }
                LiveEffect::Shuffle { instance, value } => {
                    self.shuffle[instance.min(1)] = value;
                    self.instance(InstanceId::from_index(instance))
                        .send(Command::Shuffle(value));
                }
                LiveEffect::ClockCommand(cmd) => {
                    if let Some(s) = self.apply_clock(cmd) {
                        statuses.push(s);
                    }
                }
                LiveEffect::LearnChanged | LiveEffect::SettingsChanged { .. } => {
                    persist = true;
                }
                LiveEffect::Mode { instance, mode } => {
                    persist = true;
                    statuses.push(format!(
                        "Instância {} · modo {}",
                        InstanceId::from_index(instance).name(),
                        mode.name()
                    ));
                }
                LiveEffect::Status(s) => {
                    if !s.is_empty() {
                        statuses.push(s);
                    }
                }
                LiveEffect::FocusInstance(_) => {}
                other => {
                    let instance = effect_instance(&other);
                    let id = InstanceId::from_index(instance);
                    let playing = self.state.instance(id).playing;
                    let mut commands = Vec::new();
                    let inst = self.instance(id);
                    if let Some(rest) =
                        apply_live_effect(&mut inst.panel, other, playing, &mut commands)
                    {
                        let _ = rest;
                        statuses.push("Efeito sem destino".into());
                    }
                    for cmd in commands {
                        // Studio commands ride the extension path
                        if matches!(
                            cmd,
                            Command::StudioSettings(_)
                                | Command::StudioSample { .. }
                                | Command::StudioAudition { .. }
                        ) {
                            self.instance(id).send_extension(cmd);
                        } else {
                            self.instance(id).send(cmd);
                        }
                    }
                }
            }
        }
        (statuses, persist)
    }

    fn apply_clock(&mut self, cmd: Command) -> Option<String> {
        let master = self.master();
        let slave = master.other();
        match cmd {
            Command::Tempo(milli) => {
                self.set_master_tempo(milli);
                None
            }
            Command::Play => {
                if !self.state.instance(master).is_loaded() {
                    return Some("Clock externo: mestre sem música".into());
                }
                self.instance(master).send(Command::Play);
                self.state.instance_mut(master).playing = true;
                if self.state.instance(slave).is_loaded() && !self.state.instance(slave).playing {
                    let bar = bar_start(self.state.instance(slave).tick);
                    self.instance(slave).send(Command::Locate(bar));
                    self.instance(slave).send(Command::Play);
                    self.state.instance_mut(slave).playing = true;
                }
                Some("Clock externo: Play nas duas instâncias".into())
            }
            Command::Stop => {
                self.pending = None;
                for side in [InstanceId::A, InstanceId::B] {
                    self.instance(side).send(Command::Stop);
                    self.state.instance_mut(side).playing = false;
                }
                Some("Clock externo: Stop".into())
            }
            Command::Locate(tick) => {
                self.instance(master).send(Command::Locate(tick));
                if self.state.instance(slave).is_loaded() {
                    let aligned =
                        aligned_slave_tick(tick, self.state.instance(slave).tick, self.state.ratio);
                    self.instance(slave).send(Command::Locate(aligned));
                }
                None
            }
            Command::Position(ticks) => {
                self.instance(master).send(Command::Position(ticks));
                None
            }
            other => {
                self.instance(master).send(other);
                None
            }
        }
    }

    /// BCD LED state (shared computation; the app sends it to BCD
    /// outputs only).
    pub fn leds(&self, recording: bool) -> [bool; 26] {
        let focus = self.rig.focus_instance.min(1);
        let inst = &self.rig.instances[focus];
        let mut mutes = [false; 5];
        for (i, mute) in mutes.iter_mut().enumerate().take(4) {
            *mute = self.last_snap[focus].mixer.channels[i].enabled == 0;
        }
        mutes[4] = !self.instances[focus].panel.sampler_enabled;
        compute_leds(&LedInputs {
            playing_a: self.state.a.playing,
            playing_b: self.state.b.playing,
            synced_a: self.state.phase_locked(),
            synced_b: self.state.phase_locked(),
            learn_armed: self.rig.armed().is_some() || self.rig.armed_anchor.is_some(),
            recording,
            song_mode: inst.settings.mode == orb_player::live::LiveMode::Song,
            channel_muted: mutes,
            pcf_on: self.instances[focus].panel.toggle_on("pcf.on"),
            focus: inst.focus,
            focus_instance: focus,
            jog_coarse_a: self.rig.jog_coarse[0],
            jog_coarse_b: self.rig.jog_coarse[1],
            omni_focus: inst.settings.omni_focus,
            flash_action: false,
            flash_retrigger_a: false,
            flash_retrigger_b: false,
        })
    }

    // ---- per-frame ----

    /// The web audio's part of a frame (task-329 parity with the main
    /// web app): a rebuilt context/worklet pair gets both instances
    /// again — reconnect, reload the kept songs, restore position and
    /// play state; an output that broke shows both stopped at once;
    /// and the status line names a suspended context instead of
    /// leaving Play silent without a cause.
    #[cfg(target_arch = "wasm32")]
    fn web_audio_frame(&mut self, statuses: &mut Vec<String>) {
        let Some(audio) = self.audio.as_mut() else {
            return;
        };
        if let Some(why) = audio.poll_recovery() {
            match self.web_restore_audio() {
                Ok(()) => statuses.push(format!("Áudio retomado ({why})")),
                Err(e) => {
                    if let Some(a) = self.audio.as_ref() {
                        a.restore_failed();
                    }
                    statuses.push(format!("O áudio não retomou: {e} — toque na tela"));
                }
            }
        }
        if self.audio.as_ref().is_some_and(|a| a.take_stopped()) {
            // nothing is heard: both snapshots show stopped now, not
            // when the next gesture's rebuild takes a Stop
            self.pending = None;
            for id in [InstanceId::A, InstanceId::B] {
                if let Some(l) = self.instance(id).link.as_mut() {
                    l.player().stop_offline();
                }
                self.state.instance_mut(id).playing = false;
            }
            statuses.push("Áudio interrompido — toque na tela para retomar".into());
        }
        let audible = self.audio.as_ref().is_some_and(|a| a.audible());
        if audible != self.web_audible {
            self.web_audible = audible;
            if !audible {
                statuses.push("Áudio suspenso — toque na tela para ouvir".into());
            }
        }
    }

    /// Gives a rebuilt web output both instances again: the two-node
    /// mix re-entered, each remote player reconnected to its new
    /// worklet, its kept song reloaded, then the position/play
    /// commands the reconnect returned.
    #[cfg(target_arch = "wasm32")]
    fn web_restore_audio(&mut self) -> Result<(), String> {
        let mix = self.live_mix();
        let (transport_a, transport_b) = self
            .audio
            .as_mut()
            .ok_or("o áudio da performance não está ligado")?
            .rebuilt_transports(&mix)?;
        for (id, transport) in [(InstanceId::A, transport_a), (InstanceId::B, transport_b)] {
            let kept = {
                let inst = self.instance(id);
                match (&inst.song, &inst.source) {
                    (Some(song), Some(source)) => Some((
                        song.clone(),
                        source.clone(),
                        inst.samples.clone(),
                        inst.title.clone().unwrap_or_default(),
                        inst.catalog_path.clone(),
                    )),
                    _ => None,
                }
            };
            let samples = kept.as_ref().and_then(|k| k.2.clone());
            let then = {
                let inst = self.instance(id);
                let Some(l) = inst.link.as_mut() else {
                    return Err(format!("instância {} sem link de áudio", id.name()));
                };
                l.player()
                    .reconnect(transport, samples)
                    .ok_or_else(|| format!("instância {} não reconectou", id.name()))?
            };
            if let Some((song, source, samples, title, path)) = kept {
                self.instance(id).load(song, source, samples, title, path)?;
                self.apply_settings_effects(id);
                for cmd in then {
                    self.instance(id).send(cmd);
                }
            }
        }
        self.last_tempo = [0, 0];
        Ok(())
    }

    /// Panels into engines, Studio events, snapshots, master tempo
    /// adoption, quantized pending, phase correction, tempos, mix.
    /// Returns status lines (707 lane LOAD requests and the like).
    pub fn frame(&mut self) -> Vec<String> {
        let mut statuses = Vec::new();
        #[cfg(target_arch = "wasm32")]
        self.web_audio_frame(&mut statuses);
        if self.kit_library_on {
            orb_ui::kit_library::ensure_index();
            orb_ui::preset_library::ensure_index();
            orb_ui::drum_kit_mastering::ensure_index();
        }
        let mut kit_loads: Vec<(InstanceId, String)> = Vec::new();
        for id in [InstanceId::A, InstanceId::B] {
            let inst = self.instance(id);
            if let Some(l) = inst.link.as_mut() {
                l.sync(&mut inst.panel);
            }
            let (edits, loads, auditions, kits, drum_kits, audition303) =
                studio_frame_events(&mut inst.panel);
            // a 303 piano key is heard on this instance too (Elton, 15/12;
            // audition.rs): the note renders as a preview from the song as
            // the panel shows it, mixed after the instance's song, the
            // pattern untouched beyond the note the press wrote
            if let Some((synth, pattern, step, any_time)) = audition303
                && (any_time || !inst.panel.transport.playing)
            {
                let note = inst.panel.synth[synth].patterns[pattern as usize][step];
                let song = match (&inst.source, &inst.link) {
                    (Some(source), Some(link)) => {
                        let composed = orb_ui::document::compose(
                            source,
                            &inst.panel,
                            link,
                            &inst.kit_names[0],
                            &[],
                            &[],
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                        );
                        orb_engine::load::convert(&composed).ok()
                    }
                    _ => inst.song.clone(),
                };
                if let (Some(song), Some(link)) = (song, &mut inst.link)
                    && let Some(audio) =
                        orb_ui::audition::preview_audio(&song, synth, pattern, note)
                {
                    link.preview(&audio);
                }
            }
            for (lane, step) in auditions {
                inst.send_extension(Command::StudioAudition {
                    lane: lane as u8,
                    step: step as u8,
                });
            }
            if edits {
                let settings = inst.studio.settings(&inst.panel);
                inst.send_extension(Command::StudioSettings(Box::new(settings)));
            }
            for lane in loads {
                // The app frame opens the file dialog for this lane (the
                // row's LOAD SAMPLE, in the rack now, not a strip).
                statuses.push(format!("load707:{}:{}", id.index(), lane));
            }
            for kit in kits {
                kit_loads.push((id, kit));
            }
            for (machine, name) in drum_kits {
                // the app owns the catalog/download; it applies the
                // kit back through `apply_drum_kit`
                statuses.push(format!("drumkit:{}:{machine}:{name}", id.index()));
            }
        }
        for (id, kit) in kit_loads {
            let i = id.index();
            self.kit_restore_tried[i].clear();
            if let Some(def) = orb_ui::default_kit::kit_by_name(&kit) {
                self.kit_pending[i] = None;
                // clear first: two big kits never share the SMPL cap
                self.clear_kit_samples(id);
                for (lane, sample) in def.samples() {
                    let name = sample.name.clone();
                    let format = sample.format.clone();
                    let bytes = (*sample.bytes).clone();
                    if let Err(e) = self.load_lane_sample(id, lane, name, format, bytes) {
                        statuses.push(e);
                    }
                }
                for (slot, sample) in def.alt_samples() {
                    let bytes = (*sample.bytes).clone();
                    if let Err(e) =
                        self.load_alt_sample(id, slot, sample.name, sample.format, bytes)
                    {
                        statuses.push(e);
                    }
                }
                self.instance(id).panel.sampler_kit = kit.clone();
                self.kit_applied[i] = kit.clone();
                statuses.push(format!(
                    "Instância {} · Kit {kit} carregado na 707",
                    id.name()
                ));
            } else if kit == "User" {
                self.kit_pending[i] = None;
                self.kit_applied[i] = kit;
            } else if let Some(token) = orb_ui::kit_library::request_kit(&kit) {
                self.kit_pending[i] = Some((token, kit.clone(), self.kit_applied[i].clone()));
                statuses.push(format!("Instância {} · Baixando kit {kit}…", id.name()));
            } else {
                self.kit_pending[i] = None;
                self.instance(id).panel.sampler_kit = self.kit_applied[i].clone();
                statuses.push(format!(
                    "Instância {} · Kit {kit} não está na biblioteca de kits",
                    id.name()
                ));
            }
        }
        // remote kits that landed apply to their instance; a failure
        // reverts the name with the lanes untouched
        for id in [InstanceId::A, InstanceId::B] {
            let i = id.index();
            // a song load put its kit name on the panel with its samples
            // in the SMPL chunk: adopt it, no download
            if self.kit_pending[i].is_none()
                && self.instances[i].panel.sampler_kit_name() != self.kit_applied[i]
            {
                self.kit_applied[i] = self.instances[i].panel.sampler_kit_name().to_string();
                self.kit_restore_tried[i].clear();
            }
            // a song saved before the alternate samples carries the
            // kit's name without the kit whole: restore it (embedded
            // at once, remote by download), as the standalone does
            if self.kit_library_on
                && self.kit_pending[i].is_none()
                && let Some(status) = self.kit_restore(id)
            {
                statuses.push(status);
            }
            let Some((token, name, previous)) = self.kit_pending[i].clone() else {
                continue;
            };
            let Some(result) = orb_ui::kit_library::poll_kit(token) else {
                continue;
            };
            self.kit_pending[i] = None;
            match result {
                Ok(download) => {
                    // clear first: two big kits never share the SMPL cap
                    self.clear_kit_samples(id);
                    for (lane, sample) in download.samples {
                        let bytes = (*sample.bytes).clone();
                        if let Err(e) =
                            self.load_lane_sample(id, lane, sample.name, sample.format, bytes)
                        {
                            statuses.push(e);
                        }
                    }
                    for (slot, sample) in download.alt_samples {
                        let bytes = (*sample.bytes).clone();
                        if let Err(e) =
                            self.load_alt_sample(id, slot, sample.name, sample.format, bytes)
                        {
                            statuses.push(e);
                        }
                    }
                    self.instance(id).panel.sampler_kit = name.clone();
                    self.kit_applied[i] = name.clone();
                    statuses.push(format!(
                        "Instância {} · Kit {name} carregado na 707",
                        id.name()
                    ));
                }
                Err(e) => {
                    self.instance(id).panel.sampler_kit = previous;
                    statuses.push(format!(
                        "Instância {} · Não consegui baixar o kit {name}: {e}. \
                         As lanes ficaram como estavam.",
                        id.name()
                    ));
                }
            }
        }
        let snap_a = self.instances[0].snapshot().unwrap_or_default();
        let snap_b = self.instances[1].snapshot().unwrap_or_default();
        self.last_snap = [snap_a, snap_b];
        for (id, snap) in [(InstanceId::A, snap_a), (InstanceId::B, snap_b)] {
            let st = self.state.instance_mut(id);
            st.tick = snap.tick.max(0) as u32;
            st.playing = snap.playing;
            st.meter = snap.master_meters.iter().max().copied().unwrap_or(0) as f32 / 127.0;
        }
        // master tempo adoption from its panel knob (never while the
        // external clock owns it, never from a stale snapshot)
        if !self.rig.clock_following() {
            let master = self.master();
            let snap = self.last_snap[master.index()];
            let loaded = self.instances[master.index()].loaded_generation;
            if snap.tempo != 0
                && snap.generation >= loaded
                && self.state.instance(master).is_loaded()
            {
                self.state.instance_mut(master).file_bpm = snap.tempo as f32 / 1000.0;
            }
        }
        self.step_pending();
        // phase safety net: rare correction, at most once per master bar
        let master = self.master();
        let slave = master.other();
        if self.state.instance(master).playing && self.state.instance(slave).playing {
            let err = self.state.phase_error();
            let bar = self.state.instance(master).tick / TICKS_PER_BAR;
            if err.abs() > 8 && self.last_correction_bar != Some(bar) {
                self.last_correction_bar = Some(bar);
                let aligned = aligned_slave_tick(
                    self.state.instance(master).tick,
                    self.state.instance(slave).tick,
                    self.state.ratio,
                );
                self.instance(slave).send(Command::Locate(aligned));
            }
        }
        // tempos into the engines (loaded instances only)
        for id in [InstanceId::A, InstanceId::B] {
            if !self.state.instance(id).is_loaded() {
                continue;
            }
            let tempo = ((self.state.effective_bpm(id) * 1000.0).round() as u32)
                .clamp(SEND_MIN_MILLI, SEND_MAX_MILLI);
            if tempo != self.last_tempo[id.index()] {
                self.instance(id).send(Command::Tempo(tempo));
                self.last_tempo[id.index()] = tempo;
            }
        }
        // mix: instance volumes + master, EQ flat, cue off (no DJ surface)
        let mix = self.live_mix();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(a) = self.audio.as_ref()
            && let Some(slot) = a.slot()
        {
            slot.set_mix(&mix);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(a) = self.audio.as_mut() {
            a.set_gains(&mix);
        }
        for id in [InstanceId::A, InstanceId::B] {
            if let Some(l) = self.instance(id).link.as_mut() {
                l.player().collect_garbage();
            }
        }
        statuses
    }

    /// Draw one instance's Classic rack; call `flush` after both.
    pub fn draw_instance(&mut self, ui: &mut Ui, rect: Rect, id: InstanceId, now: f64) {
        let skin = self.skin.clone();
        self.instance(id).draw(ui, rect, &skin, now);
    }

    /// Draw one instance's compact 707 strip under its rack (the Classic
    /// has no 707 row); call `flush` after both.
    pub fn draw_strip(&mut self, ui: &mut Ui, rect: Rect, id: InstanceId, now: f64) {
        let skin = self.strip_skin.clone();
        self.instance(id).draw(ui, rect, &skin, now);
    }

    pub fn flush(&self, ui: &Ui) {
        flush_part_textures(ui.ctx());
    }

    /// Load a sample file into a 707 lane (the strip's LOAD).
    pub fn load_lane_sample(
        &mut self,
        id: InstanceId,
        lane: usize,
        name: String,
        format: String,
        bytes: Vec<u8>,
    ) -> Result<(), String> {
        let wave = orb_engine::studio::audio_file::Wave::decode(&bytes)
            .map_err(|e| format!("{name}: {e}"))?;
        let inst = self.instance(id);
        if lane >= inst.panel.sampler_samples.len() {
            return Err("lane da 707 inválida".into());
        }
        if !inst.panel.sampler_can_replace(lane, bytes.len()) {
            return Err(format!(
                "{name}: samples acima do limite de 16 MiB; lane {} fica como está",
                lane + 1
            ));
        }
        inst.panel.sampler_kit = "User".to_string();
        inst.panel.sampler_samples[lane] = Some(orb_ui::model::SampleRef {
            name,
            format,
            bytes: Arc::new(bytes),
        });
        inst.send_extension(Command::StudioSample {
            lane: lane as u8,
            wave: Some(Box::new(wave)),
        });
        // the lane's kit alternate goes with the kit (a kit apply
        // loads its alternates after its lanes)
        if let Some(slot) = orb_engine::studio::sampler::alt_index(lane) {
            inst.panel.sampler_alt_samples[slot] = None;
            inst.send_extension(Command::StudioSample {
                lane: 11 + slot as u8,
                wave: None,
            });
        }
        let settings = inst.studio.settings(&inst.panel);
        inst.send_extension(Command::StudioSettings(Box::new(settings)));
        Ok(())
    }

    /// Empty an instance's lanes and alternates, panel and engine:
    /// a kit apply starts from nothing, so two big kits never share
    /// the SMPL cap and no alternate of the old kit survives.
    fn clear_kit_samples(&mut self, id: InstanceId) {
        let inst = self.instance(id);
        inst.panel.sampler_samples = std::array::from_fn(|_| None);
        inst.panel.sampler_alt_samples = std::array::from_fn(|_| None);
        for lane in 0..15u8 {
            inst.send_extension(Command::StudioSample { lane, wave: None });
        }
    }

    /// Load an alternate sample into alt slot `slot` (a kit apply).
    pub fn load_alt_sample(
        &mut self,
        id: InstanceId,
        slot: usize,
        name: String,
        format: String,
        bytes: Vec<u8>,
    ) -> Result<(), String> {
        let wave = orb_engine::studio::audio_file::Wave::decode(&bytes)
            .map_err(|e| format!("{name}: {e}"))?;
        let inst = self.instance(id);
        if slot >= inst.panel.sampler_alt_samples.len() {
            return Err("alternate da 707 inválido".into());
        }
        if !inst.panel.sampler_can_add(bytes.len()) {
            return Err(format!(
                "{name}: samples acima do limite de 16 MiB; alternate fica vazio"
            ));
        }
        inst.panel.sampler_alt_samples[slot] = Some(orb_ui::model::SampleRef {
            name,
            format,
            bytes: Arc::new(bytes),
        });
        inst.send_extension(Command::StudioSample {
            lane: 11 + slot as u8,
            wave: Some(Box::new(wave)),
        });
        Ok(())
    }

    /// Restore an instance's named kit when the song did not carry it
    /// whole (the standalone's `kit_restore`, per instance).
    fn kit_restore(&mut self, id: InstanceId) -> Option<String> {
        let i = id.index();
        if self.instances[i].panel.sampler_kit.is_empty() {
            return None;
        }
        let name = self.instances[i].panel.sampler_kit_name().to_string();
        if name == "User" || name == self.kit_restore_tried[i] {
            return None;
        }
        let panel = &self.instances[i].panel;
        let lanes_whole = panel.sampler_samples.iter().all(|s| s.is_some());
        let alt_whole = panel.sampler_alt_complete();
        if let Some(def) = orb_ui::default_kit::kit_by_name(&name) {
            if lanes_whole && (def.alt.is_empty() || alt_whole) {
                return None;
            }
            self.clear_kit_samples(id);
            let mut statuses = Vec::new();
            for (lane, sample) in def.samples() {
                let bytes = (*sample.bytes).clone();
                if let Err(e) = self.load_lane_sample(id, lane, sample.name, sample.format, bytes) {
                    statuses.push(e);
                }
            }
            for (slot, sample) in def.alt_samples() {
                let bytes = (*sample.bytes).clone();
                if let Err(e) = self.load_alt_sample(id, slot, sample.name, sample.format, bytes) {
                    statuses.push(e);
                }
            }
            self.instance(id).panel.sampler_kit = name.clone();
            self.kit_applied[i] = name.clone();
            if let Some(e) = statuses.into_iter().next() {
                return Some(e);
            }
            return Some(format!(
                "Instância {} · Kit {name} restaurado na 707",
                id.name()
            ));
        }
        if lanes_whole && alt_whole {
            return None;
        }
        match orb_ui::kit_library::request_kit(&name) {
            Some(token) => {
                self.kit_restore_tried[i] = name.clone();
                self.kit_pending[i] = Some((token, name.clone(), name.clone()));
                Some(format!("Instância {} · Baixando kit {name}…", id.name()))
            }
            None => {
                if orb_ui::kit_library::index_loaded() {
                    self.kit_restore_tried[i] = name;
                }
                None
            }
        }
    }
}

fn next_bar(tick: u32) -> u32 {
    (tick / TICKS_PER_BAR + 1) * TICKS_PER_BAR
}

fn bar_start(tick: u32) -> u32 {
    tick / TICKS_PER_BAR * TICKS_PER_BAR
}

fn effect_instance(effect: &LiveEffect) -> usize {
    match effect {
        LiveEffect::Command { instance, .. }
        | LiveEffect::Record { instance, .. }
        | LiveEffect::Locate { instance, .. }
        | LiveEffect::FocusInstrument { instance, .. }
        | LiveEffect::StudioKnob { instance, .. }
        | LiveEffect::StudioPattern { instance, .. }
        | LiveEffect::StudioEnabled { instance, .. }
        | LiveEffect::StudioBus { instance, .. }
        | LiveEffect::PatternBank { instance, .. }
        | LiveEffect::Voice { instance, .. } => *instance,
        _ => 0,
    }
}

/// The web link port (the remote player as a `Port`). In tests too:
/// the loopback test drives it against a worklet `Host` natively.
#[cfg(any(target_arch = "wasm32", test))]
struct WebPort(orb_player::remote::Player);

#[cfg(any(target_arch = "wasm32", test))]
impl orb_ui::link::Port for WebPort {
    fn send(&mut self, c: Command) -> Result<(), Command> {
        self.0.send(c)
    }
    fn snapshot(&mut self) -> &Snapshot {
        self.0.snapshot()
    }
    fn tracks(&mut self) -> &orb_player::Tracks {
        self.0.tracks()
    }
    fn collect_garbage(&mut self) {
        self.0.collect_garbage();
    }
    fn build(
        &self,
        song: &Song,
        samples: Option<Arc<SampleSet>>,
    ) -> Result<Box<orb_engine::frame::Engine>, orb_engine::frame::LoadRefused> {
        self.0.build(song, samples)
    }
    fn build_new(&self, samples: Option<Arc<SampleSet>>) -> Box<orb_engine::frame::Engine> {
        self.0.build_new(samples)
    }
    fn set_mod(&mut self, samples: Arc<SampleSet>) -> Result<(), Command> {
        self.0.set_mod(samples)
    }
    fn follow_frames(&self) -> u64 {
        0
    }
    fn unapplied(&self) -> u64 {
        self.0.unapplied()
    }
    fn take_errors(&mut self) -> Vec<String> {
        self.0.take_errors()
    }
    fn stop_offline(&mut self) {
        self.0.stop_offline();
    }
    fn reconnect(
        &mut self,
        transport: Box<dyn orb_player::remote::Transport>,
        samples: Option<Arc<SampleSet>>,
    ) -> Option<Vec<Command>> {
        Some(self.0.reconnect(transport, samples))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use rbm::standard::builtin_samples;

    fn loaded(bytes: &[u8]) -> LoadedSong {
        let source = rbs::Song::parse(bytes).expect("diag song parses");
        let song = orb_engine::load::convert(&source).expect("diag song converts");
        let kit_names = orb_ui::document::kit_names_of(&source);
        LoadedSong {
            source,
            song,
            samples: Some(builtin_samples()),
            warning: None,
            kit_names,
            kit_samples: [Some(builtin_samples()), Some(builtin_samples())],
        }
    }

    fn perf_with_links() -> (PerfMode, Vec<Audio>) {
        let tables = Arc::new(orb_engine::tables::Tables::new());
        let samples = Some(builtin_samples());
        let mut perf = PerfMode::new();
        let mut audios = Vec::new();
        for id in [InstanceId::A, InstanceId::B] {
            let (link, audio) = Link::new(tables.clone(), samples.clone());
            perf.instance(id).link = Some(link);
            audios.push(audio);
        }
        (perf, audios)
    }

    #[test]
    fn starts_on_a_classic_and_empty() {
        let perf = PerfMode::new();
        assert_eq!(perf.master(), InstanceId::A);
        assert!(!perf.instances[0].is_loaded());
        assert!(!perf.instances[1].is_loaded());
        assert!(perf.audio.is_none());
        // The literal Classic skin, not Modern or Classic Modern.
        let classic = orb_ui::skin::svg::deenbee_classic();
        assert_eq!(perf.skin.layout().size, classic.layout().size);
        assert_ne!(
            perf.skin.layout().size,
            orb_ui::skin::svg::modern().layout().size
        );
        // The Classic keeps its original identity: 624 x 546, no 707
        // row (Elton 12/12 20:54). The 707 is the compact strip under
        // the rack, with the Modern row's controls.
        assert_eq!(perf.skin.layout().size, egui::vec2(624.0, 546.0));
        assert!(perf.skin.layout().control("ondamoler.kit_name").is_none());
        assert!(
            perf.strip_skin
                .layout()
                .control("ondamoler.kit_name")
                .is_some()
        );
        assert_eq!(
            perf.strip_skin
                .layout()
                .controls
                .iter()
                .filter(|c| c.kind == "slider")
                .count(),
            12
        );
    }

    #[test]
    fn joint_start_and_master_stop() {
        let mut perf = PerfMode::new();
        for id in [InstanceId::A, InstanceId::B] {
            perf.state.instance_mut(id).title = Some(id.name().into());
            perf.state.instance_mut(id).file_bpm = 140.0;
        }
        perf.play(InstanceId::B);
        assert!(
            perf.state.a.playing && perf.state.b.playing,
            "both start together"
        );
        perf.stop(InstanceId::A);
        assert!(
            !perf.state.a.playing && !perf.state.b.playing,
            "master stops both"
        );
    }

    #[test]
    fn slave_entry_and_exit_are_quantized_to_the_bar() {
        let mut perf = PerfMode::new();
        for id in [InstanceId::A, InstanceId::B] {
            perf.state.instance_mut(id).title = Some(id.name().into());
            perf.state.instance_mut(id).file_bpm = 140.0;
        }
        perf.state.a.playing = true;
        perf.state.a.tick = 100;
        perf.play(InstanceId::B);
        assert!(!perf.state.b.playing, "slave waits for the bar");
        assert!(perf.pending_entry(InstanceId::B));
        perf.state.a.tick = 767;
        perf.step_pending();
        assert!(!perf.state.b.playing);
        perf.state.a.tick = 768;
        perf.step_pending();
        assert!(perf.state.b.playing, "slave enters at the bar");
        // exit quantized too
        perf.state.a.tick = 800;
        perf.stop(InstanceId::B);
        assert!(perf.state.b.playing, "slave exit waits for the bar");
        perf.state.a.tick = 1536;
        perf.step_pending();
        assert!(!perf.state.b.playing);
    }

    #[test]
    fn load_b_while_a_plays_locks_ratio() {
        let (mut perf, _audios) = perf_with_links();
        perf.load_instance(
            InstanceId::A,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/303_two_voices.rbs"
            )),
            "A".into(),
            None,
        )
        .expect("A loads");
        perf.state.a.playing = true;
        let a_bpm = perf.state.a.file_bpm;
        perf.load_instance(
            InstanceId::B,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/808_bass.rbs"
            )),
            "B".into(),
            None,
        )
        .expect("B loads");
        assert!(perf.state.is_synced(InstanceId::B));
        assert!(!perf.state.is_synced(InstanceId::A));
        let want = a_bpm * perf.state.ratio;
        assert!((perf.state.effective_bpm(InstanceId::B) - want).abs() < 0.01);
    }

    #[test]
    fn external_clock_drives_both_instances() {
        let mut perf = PerfMode::new();
        for id in [InstanceId::A, InstanceId::B] {
            perf.state.instance_mut(id).title = Some(id.name().into());
            perf.state.instance_mut(id).file_bpm = 120.0;
        }
        perf.apply_clock(Command::Tempo(140_000));
        assert_eq!(perf.state.a.file_bpm, 140.0);
        perf.apply_clock(Command::Play);
        assert!(perf.state.a.playing && perf.state.b.playing);
        perf.apply_clock(Command::Stop);
        assert!(!perf.state.a.playing && !perf.state.b.playing);
    }

    #[test]
    fn both_instances_render_sound() {
        let (mut perf, mut audios) = perf_with_links();
        perf.load_instance(
            InstanceId::A,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/303_two_voices.rbs"
            )),
            "A".into(),
            None,
        )
        .expect("A loads");
        perf.load_instance(
            InstanceId::B,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/808_bass.rbs"
            )),
            "B".into(),
            None,
        )
        .expect("B loads");
        perf.play(InstanceId::A);
        perf.frame();
        let mut buf_a = vec![0i16; 44100 * 2 * 2];
        audios[0].render_i16(&mut buf_a);
        let mut buf_b = vec![0i16; 44100 * 2 * 2];
        audios[1].render_i16(&mut buf_b);
        assert!(buf_a.iter().any(|&s| s != 0), "A renders silence");
        assert!(buf_b.iter().any(|&s| s != 0), "B renders silence");
        assert_ne!(buf_a, buf_b);
    }

    /// The web path end to end, minus the browser: two remote
    /// players talking wire to two worklet hosts (the two
    /// AudioWorkletNodes), both songs loaded, joint Play, and the
    /// rendered quanta mixed at `live_mix`'s gains — RMS above
    /// silence on A, on B and on the mix (Elton, 14/12/2026: two
    /// tracks loaded on the Live web and no sound came out).
    #[test]
    fn web_loopback_both_instances_render_sound() {
        use std::sync::Mutex;

        struct Loopback(Arc<Mutex<orb_player::worklet::Host>>);
        impl orb_player::remote::Transport for Loopback {
            fn post(&mut self, msg: Vec<u8>) {
                self.0.lock().unwrap().receive(&msg);
            }
            fn poll(&mut self) -> Option<Vec<u8>> {
                self.0.lock().unwrap().take_outgoing()
            }
        }

        let tables = Arc::new(orb_engine::tables::Tables::new());
        let samples = Some(builtin_samples());
        let mut perf = PerfMode::new();
        let mut hosts = Vec::new();
        for id in [InstanceId::A, InstanceId::B] {
            let host = Arc::new(Mutex::new(orb_player::worklet::Host::new(44_100)));
            let player = orb_player::remote::Player::new(
                tables.clone(),
                samples.clone(),
                Box::new(Loopback(host.clone())),
            );
            let link = Link::with_port(Box::new(WebPort(player)), tables.clone(), samples.clone());
            perf.instance(id).link = Some(link);
            hosts.push(host);
        }
        perf.load_instance(
            InstanceId::A,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/303_two_voices.rbs"
            )),
            "A".into(),
            None,
        )
        .expect("A loads");
        perf.load_instance(
            InstanceId::B,
            loaded(include_bytes!(
                "../../../tests/songs/diag/songs/808_bass.rbs"
            )),
            "B".into(),
            None,
        )
        .expect("B loads");
        perf.play(InstanceId::A);
        perf.frame();
        let (ga, gb) = perf.live_mix().deck_gains();
        assert!(ga > 0.0 && gb > 0.0, "live mix gains ({ga}, {gb})");
        // two seconds of AudioWorklet quanta from each host
        let (mut sum_a, mut sum_b, mut sum_mix, mut n) = (0f64, 0f64, 0f64, 0usize);
        for _ in 0..(44_100 * 2 / 128) {
            let a: Vec<f32> = hosts[0].lock().unwrap().render(128).to_vec();
            let b: Vec<f32> = hosts[1].lock().unwrap().render(128).to_vec();
            for i in 0..256 {
                sum_a += f64::from(a[i]) * f64::from(a[i]);
                sum_b += f64::from(b[i]) * f64::from(b[i]);
                let m = f64::from(a[i]) * f64::from(ga) + f64::from(b[i]) * f64::from(gb);
                sum_mix += m * m;
                n += 1;
            }
        }
        perf.frame();
        let rms = |s: f64| (s / n as f64).sqrt();
        assert!(rms(sum_a) > 0.001, "A RMS {}", rms(sum_a));
        assert!(rms(sum_b) > 0.001, "B RMS {}", rms(sum_b));
        assert!(rms(sum_mix) > 0.001, "mix RMS {}", rms(sum_mix));
        assert!(
            perf.state.a.playing && perf.state.b.playing,
            "snapshots show both playing"
        );
    }

    #[test]
    fn loaded_song_keeps_its_tempo() {
        let (mut perf, mut audios) = perf_with_links();
        let song = loaded(include_bytes!(
            "../../../tests/songs/diag/songs/303_two_voices.rbs"
        ));
        let want = song.song.globals.tempo as f32 / 1000.0;
        assert!(want > 20.0);
        perf.frame();
        let mut buf = vec![0i16; 44100 * 2];
        audios[0].render_i16(&mut buf);
        perf.instance(InstanceId::A).send(Command::Tempo(20_000));
        audios[0].render_i16(&mut buf);
        perf.load_instance(InstanceId::A, song, "A".into(), None)
            .expect("A loads");
        perf.frame();
        assert_eq!(perf.state.a.file_bpm, want, "the load lost its tempo");
        audios[0].render_i16(&mut buf);
        perf.frame();
        assert_eq!(perf.state.a.file_bpm, want, "the tempo drifted");
    }
}
