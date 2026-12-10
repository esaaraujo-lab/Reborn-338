//! The live performance mode: two Reborn instances side by side.
//!
//! The performance mode plays the instruments (not ready songs): each
//! instance IS a full Reborn rack — its own [`Panel`] and [`Link`],
//! drawn with [`deck_panel_input`] + the skin (the shared rack input
//! in `orb-ui::panel_input`) — over two engines (one `Player` per
//! instance, one cpal stream, the second instance handed over through
//! the `DjSlot`, mixed at a fixed center — both instances always
//! audible, no crossfader).
//!
//! The tempo/sync model is the [`LivePa`] one: the instances hold the
//! file BPM, the pitch and the synced flag; the frame drains their
//! effective tempo into the racks' engines. The master is selectable (A by default): its
//! tempo owns the clock, its panel tempo knob moves the master tempo, an
//! external MIDI Clock owns it when one is following, and TAP sets it.
//! The slave follows via [`LivePa::follow_master`]; a manual re-sync is
//! `sync_deck` + a Locate to the aligned tick (the sync itself is
//! automatic — there is no Sync control to press).
//!
//! Entry builds the two racks' audio: on native `enter` starts a new
//! stream; on the web the caller lends the two transports
//! (`enter_web_transports`) and the mode adopts the page's output once
//! the links are up (`adopt_output`), so a failed entry leaves the app
//! intact. Leaving (`leave`) stops both instances and drops the audio;
//! the racks keep their songs, so re-entering rebuilds them.
//!
//! What is NOT here (v1 limits, recorded in `memory/state.md`):
//! - the 707 lane knobs have no Studio command path: the FX Data slots for the 707 are inert, and
//!   the surface never draws them as working controls;
//! - no Web MIDI on the web (native only);
//! - the BCD KEY mode has no keyboard to play through in the Live PA: KEY only lights its LED; a
//!   keyboard plays the focused instrument through the live notes (the device library's generic
//!   path);
//! - FX ON and PHONES/PFL MIX have no function in v1;
//! - no stream rebuild on a device switch mid-performance.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Rect, Ui};
use orb_engine::samples::SampleSet;
use orb_engine::song::{Device, Song};
use orb_engine::tables::Tables;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::Audio;
use orb_player::dj::DjMix;
#[cfg(not(target_arch = "wasm32"))]
use orb_player::output::DjSlot;
use orb_player::{Command, Snapshot};
use orb_ui::app::{View, flush_part_textures};
use orb_ui::embed::Lit;
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::panel_input::deck_panel_input;
use orb_ui::skin::{Ctl, Frame, Layout, Skin};

use crate::bcd::{BcdFocus, BcdInstrument, FxParam, fx_bank};
use crate::deck::{DeckId, LivePa};
use crate::midi::MidiAction;
use crate::wave::WavePrecompute;

/// The tempo bounds the drain sends (milli-BPM), as in `DjEngines`.
const SEND_MIN_MILLI: u32 = 20_000;
const SEND_MAX_MILLI: u32 = 1_000_000;

/// One performance instance: a live Reborn rack.
pub struct Instance {
    pub id: DeckId,
    pub panel: Panel,
    /// The link (`None` until the mode enters and builds it; the audio
    /// backend owns the other end, so leaving the mode drops it).
    pub link: Option<Link>,
    pub title: Option<String>,
    pub catalog_path: Option<String>,
    /// The song + kit, kept to rebuild the instance after the mode
    /// leaves and re-enters.
    song: Option<Song>,
    samples: Option<Arc<SampleSet>>,
    /// The player generation the open song will have (see
    /// [`orb_ui::link::Link::open_generation`]): a snapshot older than
    /// this predates the open song, so its tempo must not be adopted.
    pub loaded_generation: u32,
    /// The BCD focus of this instance (the FX Data bank acts on it).
    pub focus: BcdFocus,
}

impl Instance {
    pub fn new(id: DeckId) -> Self {
        Self {
            id,
            panel: Panel::new(),
            link: None,
            title: None,
            catalog_path: None,
            song: None,
            samples: None,
            loaded_generation: 0,
            focus: BcdFocus::default(),
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.song.is_some()
    }

    /// The engine's snapshot, cloned (`None` while the link is down).
    pub fn snapshot(&mut self) -> Option<Snapshot> {
        self.link.as_mut().map(|l| *l.player().snapshot())
    }

    /// A live parameter byte 0..=127 of the snapshot (`None` while the
    /// link is down or the device has no such byte) — the soft takeover
    /// reads the software value here.
    pub fn live_value(&mut self, device: Device, ctrl: u8) -> Option<u8> {
        let snap = *self.link.as_mut()?.player().snapshot();
        snap.live[device as usize]
            .as_slice()
            .get(ctrl as usize)
            .copied()
    }

    /// Send one command to the instance's engine (ignored while the
    /// link is down).
    pub fn send(&mut self, cmd: Command) {
        if let Some(l) = self.link.as_mut() {
            l.send([cmd]);
        }
    }

    /// Load a song into the instance: the engine takes it (with its
    /// kit) and the panel rebuilds from it. A refused song leaves the
    /// instance as it was.
    pub fn load(
        &mut self,
        song: Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        catalog_path: Option<String>,
    ) -> Result<(), String> {
        let Some(l) = self.link.as_mut() else {
            return Err("the performance audio is not up".into());
        };
        l.load(&song, samples.clone(), &mut self.panel)
            .map_err(|e| format!("{title}: the song was refused ({e:?})"))?;
        self.loaded_generation = l.open_generation();
        self.title = Some(title);
        self.catalog_path = catalog_path;
        self.song = Some(song);
        self.samples = samples;
        Ok(())
    }

    /// Draw the rack into `rect`: the panel at its fitted size, with the
    /// deck-salted input ids (`deck_panel_input`).
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        ppp: f32,
        skin: &Arc<dyn Skin>,
        layout: &Layout,
        now: f64,
    ) {
        let view = View::fit_size(rect, ppp, layout.size);
        let deck_id = match self.id {
            DeckId::A => orb_player::dj::DeckId::A,
            DeckId::B => orb_player::dj::DeckId::B,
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

/// The performance audio: the stream (native) or the page's output
/// (web), holding the second instance's audio in the slot. The Links
/// stay with the instances on the UI thread; only their Audios live
/// here, handed over at entry.
pub struct PerfAudio {
    tables: Arc<Tables>,
    #[cfg(not(target_arch = "wasm32"))]
    stream: Option<orb_player::output::Stream>,
    #[cfg(target_arch = "wasm32")]
    output: Option<orb_player::web::WebOutput>,
}

impl PerfAudio {
    /// Build the audio from the two instances' Audios (native): deck A
    /// starts the stream, deck B goes through the slot.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(tables: Arc<Tables>, audio_a: Audio, audio_b: Audio) -> Result<Self, String> {
        let stream =
            orb_player::output::start(audio_a).map_err(|e| format!("audio output: {e}"))?;
        stream.dj_slot().give(audio_b);
        Ok(Self {
            tables,
            stream: Some(stream),
        })
    }

    /// Take over the page's output (web): the output was already entered
    /// (`dj_enter`), so the two transports are there for the two
    /// instances' remote players.
    #[cfg(target_arch = "wasm32")]
    pub fn from_output(output: orb_player::web::WebOutput) -> Self {
        Self {
            tables: Arc::new(Tables::new()),
            output: Some(output),
        }
    }

    pub fn tables(&self) -> Arc<Tables> {
        self.tables.clone()
    }

    /// The slot (native), for the mix.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn slot(&self) -> Option<Arc<DjSlot>> {
        self.stream.as_ref().map(|s| s.dj_slot())
    }

    /// Push the mix (web).
    #[cfg(target_arch = "wasm32")]
    pub fn set_gains(&mut self, mix: &DjMix) {
        if let Some(o) = self.output.as_mut() {
            o.dj_set_gains(mix);
        }
    }

    /// Hand the page's output back (web, on leaving the mode).
    #[cfg(target_arch = "wasm32")]
    pub fn take_output(&mut self) -> Option<orb_player::web::WebOutput> {
        self.output.take()
    }
}

/// The soft takeover (Mixxx): a physical knob only takes over its
/// parameter when it passes the software value, so switching focus or
/// instance never jumps a parameter. Per (instance, parameter): the last
/// software value, the last physical value, and whether the knob caught
/// up.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TakeKey {
    instance: DeckId,
    param: FxParam,
}

#[derive(Clone, Copy)]
struct TakeState {
    software: f64,
    physical: Option<f64>,
    caught: bool,
}

#[derive(Default)]
pub struct SoftTakeover {
    state: HashMap<TakeKey, TakeState>,
}

impl SoftTakeover {
    /// The value to send for a physical move (`None`: not caught up yet
    /// — remember the move, send nothing). `software` is the parameter's
    /// current value 0..1, `physical` the knob's 0..1.
    pub fn apply(&mut self, key: TakeKey, software: f64, physical: f64) -> Option<f64> {
        let entry = self.state.entry(key).or_insert(TakeState {
            software,
            physical: None,
            caught: false,
        });
        if entry.caught {
            entry.software = physical;
            entry.physical = Some(physical);
            return Some(physical);
        }
        // caught up: close enough, or crossed the software value since
        // the last physical move.
        let close = (physical - entry.software).abs() < 0.04;
        let crossed = match entry.physical {
            Some(prev) => (prev - entry.software) * (physical - entry.software) <= 0.0,
            None => false,
        };
        entry.physical = Some(physical);
        if close || crossed {
            entry.caught = true;
            entry.software = physical;
            Some(physical)
        } else {
            None
        }
    }

    /// The software moved (a panel edit, a song load): the knob has to
    /// catch up again.
    pub fn reset(&mut self, key: TakeKey, software: f64) {
        self.state.insert(
            key,
            TakeState {
                software,
                physical: None,
                caught: false,
            },
        );
    }
}

/// The performance mode: the two instances, their audio, the master, the
/// BCD focus and the takeover state.
pub struct PerfMode {
    pub instance_a: Instance,
    pub instance_b: Instance,
    pub audio: Option<PerfAudio>,
    /// The master instance (A by default): its tempo owns the clock.
    pub master: DeckId,
    /// The instance the shared BCD controls act on (CUE SELECT switches
    /// it, A by default).
    pub focus_instance: DeckId,
    /// The tempo last sent to each instance's engine (milli-BPM).
    last_tempo: [u32; 2],
    /// The last snapshots (playing, meters, tempo for the UI).
    last_snap: [Snapshot; 2],
    /// The soft takeover for the FX Data bank and the rotaries.
    pub takeover: SoftTakeover,
    /// KEY mode (the BCD KEY button): lights LED 25; a keyboard plays
    /// the focused instrument through the live notes, not through KEY.
    pub key_synth: bool,
    /// A kept song the entry could not reload (web), shown once.
    pub enter_warning: Option<String>,
    /// The shared skin (the Modern skin).
    pub skin: Arc<dyn Skin>,
    /// The waveform pre-compute per instance (Elton 10/12: a thin wave
    /// per instance): stepped a slice per frame, `None` once done or
    /// when the load had no audio to build it from.
    wave_pre: [Option<WavePrecompute>; 2],
    /// An Auto Mix in flight (`None`: none): `from` fades out while
    /// `to` fades in over [`AUTO_MIX_BEATS`] beats at the master tempo.
    auto_mix: Option<AutoMix>,
    /// The Auto Mix's per-instance gain multipliers (1.0 outside a mix).
    auto_gain: [f32; 2],
    /// The last frame an Auto Mix advanced (the wall clock the beats
    /// are counted from).
    auto_mix_last: Option<web_time::Instant>,
}

/// An Auto Mix in flight: `from` fades out, `to` fades in, over
/// [`AUTO_MIX_BEATS`] beats at the master tempo (16 beats is 8 s at
/// 120 BPM — long enough to blend, short enough to stay deliberate).
pub struct AutoMix {
    from: DeckId,
    to: DeckId,
    /// Beats elapsed in the transition.
    beats: f32,
}

/// The Auto Mix's length in beats.
pub const AUTO_MIX_BEATS: f32 = 16.0;

impl Default for PerfMode {
    fn default() -> Self {
        Self::new()
    }
}

impl PerfMode {
    pub fn new() -> Self {
        Self {
            instance_a: Instance::new(DeckId::A),
            instance_b: Instance::new(DeckId::B),
            audio: None,
            master: DeckId::A,
            focus_instance: DeckId::A,
            last_tempo: [0, 0],
            last_snap: [Snapshot::default(), Snapshot::default()],
            takeover: SoftTakeover::default(),
            key_synth: false,
            enter_warning: None,
            skin: orb_ui::skin::svg::modern(),
            wave_pre: [None, None],
            auto_mix: None,
            auto_gain: [1.0, 1.0],
            auto_mix_last: None,
        }
    }

    pub fn instance(&mut self, id: DeckId) -> &mut Instance {
        match id {
            DeckId::A => &mut self.instance_a,
            DeckId::B => &mut self.instance_b,
        }
    }

    /// The focused instance (the shared BCD controls' target).
    pub fn focused(&mut self) -> &mut Instance {
        let id = self.focus_instance;
        self.instance(id)
    }

    /// The last snapshot of an instance (playing, meters, tempo).
    pub fn snapshot(&self, id: DeckId) -> Snapshot {
        self.last_snap[id.index()]
    }

    /// Enter the mode (native): build the two links on the shared kit,
    /// reload the kept songs, and start the stream.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn enter(&mut self, samples: Option<Arc<SampleSet>>) -> Result<(), String> {
        let tables = Arc::new(Tables::new());
        let mut audios = Vec::new();
        for id in [DeckId::A, DeckId::B] {
            let inst = self.instance(id);
            if inst.link.is_none() {
                let (link, audio) = Link::new(tables.clone(), samples.clone());
                inst.link = Some(link);
                if let (Some(song), Some(samples)) = (inst.song.clone(), inst.samples.clone()) {
                    let title = inst.title.clone().unwrap_or_default();
                    let path = inst.catalog_path.clone();
                    if let Err(e) = inst.load(song, Some(samples), title, path) {
                        // the entry failed: clear the links, or the
                        // Audios dropped with the error would orphan them
                        for id in [DeckId::A, DeckId::B] {
                            self.instance(id).link = None;
                        }
                        return Err(e);
                    }
                }
                audios.push(audio);
            }
        }
        let [audio_a, audio_b] = audios.try_into().map_err(|_| "the links came back short")?;
        match PerfAudio::new(tables, audio_a, audio_b) {
            Ok(audio) => {
                self.audio = Some(audio);
            }
            Err(e) => {
                // the stream failed: the Audios died with it, so the
                // links are orphaned — clear them for the next entry
                for id in [DeckId::A, DeckId::B] {
                    self.instance(id).link = None;
                }
                return Err(e);
            }
        }
        self.last_tempo = [0, 0];
        Ok(())
    }

    /// Enter the mode on the web, first phase: build the two links on
    /// the transports lent by the caller — the main transport for A,
    /// the second node for B — and reload the kept songs. The output
    /// itself stays with the caller until the links are up (so a
    /// failure here leaves the app intact); the app then adopts it with
    /// [`PerfMode::adopt_output`]. A kept song the link refuses stays
    /// unloaded and its error lands in [`PerfMode::enter_warning`].
    #[cfg(target_arch = "wasm32")]
    pub fn enter_web_transports(
        &mut self,
        transport_a: Box<dyn orb_player::remote::Transport>,
        transport_b: Box<dyn orb_player::remote::Transport>,
        samples: Option<Arc<SampleSet>>,
    ) -> Result<(), String> {
        let tables = Arc::new(Tables::new());
        for (id, transport) in [(DeckId::A, transport_a), (DeckId::B, transport_b)] {
            let player =
                orb_player::remote::Player::new(tables.clone(), samples.clone(), transport);
            let link = Link::with_port(Box::new(WebPort(player)), tables.clone(), samples.clone());
            // the kept song, if the link refuses it (the borrow ends
            // before the warning is set, so the error can land)
            let load_err = {
                let inst = self.instance(id);
                inst.link = Some(link);
                let kept = match (&inst.song, &inst.samples) {
                    (Some(song), Some(samples)) => Some((
                        song.clone(),
                        samples.clone(),
                        inst.title.clone().unwrap_or_default(),
                        inst.catalog_path.clone(),
                    )),
                    _ => None,
                };
                match kept {
                    Some((song, samples, title, path)) => {
                        inst.load(song, Some(samples), title, path).err()
                    }
                    None => None,
                }
            };
            if let Some(e) = load_err {
                self.enter_warning = Some(e);
                let inst = self.instance(id);
                inst.song = None;
                inst.title = None;
            }
        }
        self.last_tempo = [0, 0];
        Ok(())
    }

    /// Enter the mode on the web, second phase: adopt the page's output
    /// (already entered by the caller) as this mode's audio.
    #[cfg(target_arch = "wasm32")]
    pub fn adopt_output(&mut self, output: orb_player::web::WebOutput) {
        self.audio = Some(PerfAudio::from_output(output));
    }

    /// Hand the page's output back (web, on leaving the mode).
    #[cfg(target_arch = "wasm32")]
    pub fn take_output(&mut self) -> Option<orb_player::web::WebOutput> {
        self.audio.as_mut().and_then(|a| a.take_output())
    }

    /// Leave the mode: stop both instances, drop the audio (the stream
    /// stops, the Audios die with it) and the links (their Players are
    /// orphaned without an Audio). The songs stay for the next entry.
    pub fn leave(&mut self) {
        for id in [DeckId::A, DeckId::B] {
            self.instance(id).send(Command::Stop);
        }
        self.audio = None;
        for id in [DeckId::A, DeckId::B] {
            self.instance(id).link = None;
            // the links are gone, so the generations restart with them
            self.instance(id).loaded_generation = 0;
        }
        self.last_tempo = [0, 0];
        // the pre-computes die with the audio (their engines render
        // offline from the same tables); an Auto Mix in flight ends
        self.wave_pre = [None, None];
        self.auto_mix = None;
        self.auto_gain = [1.0, 1.0];
        self.auto_mix_last = None;
    }

    /// Load a song into an instance (the song-list path): the engine
    /// takes it, the deck model takes the song's tempo and bars, and the
    /// instance auto-syncs to the other one when it has a tempo to
    /// follow.
    pub fn load_instance(
        &mut self,
        state: &mut LivePa,
        id: DeckId,
        song: Song,
        samples: Option<Arc<SampleSet>>,
        title: String,
        catalog_path: Option<String>,
    ) -> Result<(), String> {
        let deck = crate::deck::Deck::loaded(id, &song, title.clone());
        // the wave pre-compute (Elton 10/12: a thin wave per instance):
        // the song rendered offline into the deck's wave, a slice per
        // frame — skipped when the audio is down (the tables live on
        // it) or the song refuses; the live peaks still fill the wave
        // as the deck plays
        let wave_pre = self
            .audio
            .as_ref()
            .and_then(|a| WavePrecompute::new(a.tables(), samples.clone(), &song, deck.total_bars));
        self.instance(id).load(song, samples, title, catalog_path)?;
        self.wave_pre[id.index()] = wave_pre;
        *state.deck_mut(id) = deck;
        let other = id.other();
        if state.deck(other).is_loaded() && state.deck(other).effective_bpm() > 0.0 {
            state.sync_deck(id);
        }
        self.last_tempo[id.index()] = 0;
        Ok(())
    }

    /// The mix the audio callback applies: the two instances' gains at a
    /// fixed center (no crossfader — `xfade: 0.5`, both gains at their
    /// deck gain), the master, the split cue and the per-instance EQs.
    /// The Auto Mix's gains ride on top of the deck gains while a mix
    /// is in flight.
    pub fn live_mix(&self, state: &LivePa) -> DjMix {
        DjMix {
            xfade: 0.5,
            gain_a: state.deck_a.gain * self.auto_gain[DeckId::A.index()],
            gain_b: state.deck_b.gain * self.auto_gain[DeckId::B.index()],
            master: state.master,
            split_cue: state.cue.is_some(),
            cue_deck: state.cue.map(|id| match id {
                DeckId::A => orb_player::dj::DeckId::A,
                DeckId::B => orb_player::dj::DeckId::B,
            }),
            eq_a: state.deck_a.eq,
            eq_b: state.deck_b.eq,
        }
    }

    /// Start an Auto Mix from `from` to `to` (Elton 10/12: a smooth
    /// transition between the instances): `to` must have a song loaded,
    /// and starts playing if it is not; the mix runs 16 beats at the
    /// master tempo, then stops `from`. An error leaves no mix running.
    pub fn start_auto_mix(
        &mut self,
        state: &LivePa,
        from: DeckId,
        to: DeckId,
    ) -> Result<(), String> {
        if !state.deck(to).is_loaded() {
            return Err(format!("{} has no song to mix to", to.name()));
        }
        if !state.deck(to).playing {
            self.instance(to).send(Command::Play);
        }
        self.auto_mix = Some(AutoMix {
            from,
            to,
            beats: 0.0,
        });
        self.auto_gain = [1.0, 1.0];
        self.auto_mix_last = None;
        Ok(())
    }

    /// Advance the Auto Mix in flight by `beats` (the pure step: the
    /// frame counts the beats from the wall clock and the master tempo).
    /// At the end `from` stops and the gains reset — the mix is over.
    fn step_auto_mix(&mut self, beats: f32) {
        let Some(mix) = self.auto_mix.as_mut() else {
            return;
        };
        mix.beats += beats;
        let t = (mix.beats / AUTO_MIX_BEATS).clamp(0.0, 1.0);
        self.auto_gain[mix.from.index()] = 1.0 - t;
        self.auto_gain[mix.to.index()] = t;
        if t >= 1.0 {
            let from = mix.from;
            self.instance(from).send(Command::Stop);
            self.auto_mix = None;
            self.auto_gain = [1.0, 1.0];
            self.auto_mix_last = None;
        }
    }

    /// The per-frame work: the panels' events into the engines, the
    /// snapshots back, the master tempo (the clock owns it when one is
    /// following, else the master instance's tempo knob), the slave
    /// following the master, the tempos into the engines, and the mix.
    pub fn frame(&mut self, state: &mut LivePa, master_tempo_milli: &mut i32, clock_syncing: bool) {
        // the panels' events into the engines, the snapshots back
        for id in [DeckId::A, DeckId::B] {
            let inst = self.instance(id);
            if let Some(l) = inst.link.as_mut() {
                l.sync(&mut inst.panel);
            }
        }
        let snap_a = self.instance_a.snapshot().unwrap_or_default();
        let snap_b = self.instance_b.snapshot().unwrap_or_default();
        self.last_snap = [snap_a, snap_b];
        state.deck_a.tick = snap_a.tick.max(0) as u32;
        state.deck_b.tick = snap_b.tick.max(0) as u32;
        state.deck_a.playing = snap_a.playing;
        state.deck_b.playing = snap_b.playing;
        // the live peak into the meter and the wave: the pre-compute
        // renders a slice per frame into the wave, and the live peak
        // fills the column the deck is playing in (Elton 10/12: a thin
        // wave per instance, to see where you are in the track)
        for (id, snap) in [(DeckId::A, &snap_a), (DeckId::B, &snap_b)] {
            let deck = state.deck_mut(id);
            let done = self.wave_pre[id.index()]
                .as_mut()
                .map(|pre| pre.step(&mut deck.wave))
                .unwrap_or(false);
            if done {
                self.wave_pre[id.index()] = None;
            }
            let peak = snap.master_meters.iter().max().copied().unwrap_or(0) as f32 / 127.0;
            deck.meter = peak;
            deck.wave.push_peak(peak, deck.tick);
        }
        // the master tempo: the clock owns it when one is following, else
        // the master instance's tempo knob (adopted from its snapshot) —
        // but never from a snapshot older than the open song: the worklet
        // applies a load asynchronously, so the snapshot read right after
        // a load is still the old song's, and adopting it collapsed the
        // master tempo to the floor (20 BPM) and locked it there — the
        // next Tempo command then re-poisoned the new engine.
        if clock_syncing {
            let deck = state.deck_mut(self.master);
            deck.file_bpm = *master_tempo_milli as f32 / 1000.0;
            deck.pitch = 0.0;
        } else {
            let master_snap = self.snapshot(self.master);
            let loaded = self.instance(self.master).loaded_generation;
            // fresh: the snapshot is the open song's (or newer), so its
            // tempo is the engine's — a stale one must not move the
            // master tempo NOR the deck's file tempo, which the load just
            // set from the song (overwriting it with the stale master
            // tempo is the same collapse one step later).
            let fresh = master_snap.tempo != 0 && master_snap.generation >= loaded;
            if fresh && master_snap.tempo as i32 != *master_tempo_milli {
                *master_tempo_milli = master_snap.tempo as i32;
            }
            let deck = state.deck_mut(self.master);
            if deck.is_loaded() && !deck.synced {
                if fresh {
                    deck.file_bpm = *master_tempo_milli as f32 / 1000.0;
                    deck.pitch = 0.0;
                } else {
                    // the snapshot predates the open song: the deck's own
                    // tempo (from the song) is the best known master tempo
                    // until the engine confirms it — the header must read
                    // the song's tempo right after the load, not the old
                    // engine's.
                    *master_tempo_milli = (deck.effective_bpm() * 1000.0).round() as i32;
                }
            }
        }
        // a synced instance follows the master tempo
        state.follow_master();
        // the instances' tempos, when they changed — an unloaded instance
        // has no tempo (0 BPM), and the floor clamp would send it 20 BPM
        // to an engine with no song; that poisoned the snapshot a load
        // then adopted (see above), so unloaded instances send nothing.
        for id in [DeckId::A, DeckId::B] {
            let deck = state.deck(id);
            if !deck.is_loaded() {
                continue;
            }
            let tempo = ((deck.effective_bpm() * 1000.0).round() as u32)
                .clamp(SEND_MIN_MILLI, SEND_MAX_MILLI);
            if tempo != self.last_tempo[id.index()] {
                self.instance(id).send(Command::Tempo(tempo));
                self.last_tempo[id.index()] = tempo;
            }
        }
        // the Auto Mix in flight: the beats since the last frame at
        // the master tempo (the pure step below does the fade)
        if self.auto_mix.is_some() {
            let now = web_time::Instant::now();
            let dt = self
                .auto_mix_last
                .map(|t| now.duration_since(t).as_secs_f32())
                .unwrap_or(0.0);
            self.auto_mix_last = Some(now);
            let beats = dt * (*master_tempo_milli as f32 / 1000.0) / 60.0;
            self.step_auto_mix(beats);
        }
        // the mix: fixed at center — both instances at their deck gain —
        // the master, the cue and the per-instance EQs; the racks' own
        // mixers already inside each engine
        let mix = self.live_mix(state);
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
        for id in [DeckId::A, DeckId::B] {
            if let Some(l) = self.instance(id).link.as_mut() {
                l.player().collect_garbage();
            }
        }
    }

    /// Draw the two racks side by side (stacked when `rect` is narrow),
    /// then rasterize the parts both drew.
    pub fn draw(&mut self, ui: &mut Ui, rect: Rect, now: f64) {
        let layout = self.skin.layout();
        let ppp = ui.ctx().pixels_per_point();
        let narrow = rect.width() < 700.0;
        if narrow {
            let half = Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.center().y));
            let half_b = Rect::from_min_max(egui::pos2(rect.min.x, rect.center().y), rect.max);
            self.instance_a.draw(ui, half, ppp, &self.skin, layout, now);
            self.instance_b
                .draw(ui, half_b, ppp, &self.skin, layout, now);
        } else {
            let half = Rect::from_min_max(rect.min, egui::pos2(rect.center().x, rect.max.y));
            let half_b = Rect::from_min_max(egui::pos2(rect.center().x, rect.min.y), rect.max);
            self.instance_a.draw(ui, half, ppp, &self.skin, layout, now);
            self.instance_b
                .draw(ui, half_b, ppp, &self.skin, layout, now);
        }
        flush_part_textures(ui.ctx());
    }

    /// A manual re-sync of `slave` to the master: the tempo locks and
    /// the slave jumps to the master's next bar (the sync itself is
    /// automatic; this is only the manual re-sync).
    pub fn resync(&mut self, state: &mut LivePa, slave: DeckId) {
        state.sync_deck(slave);
        let tick = state.deck(slave).tick;
        self.instance(slave).send(Command::Locate(tick));
        self.last_tempo[slave.index()] = 0;
        self.instance(slave).focus.last_resync = Some(web_time::Instant::now());
    }

    /// Apply one live MIDI action (the performance mode's dispatch).
    /// Returns a status line for the actions the user should see
    /// (a TAP tempo, an inert slot), `None` otherwise.
    pub fn apply_live(
        &mut self,
        state: &mut LivePa,
        master_tempo_milli: &mut i32,
        action: MidiAction,
    ) -> Option<String> {
        match action {
            MidiAction::FxData(slot, value) => self.apply_fx_data(slot, value),
            MidiAction::RotLow(id, v) => self.apply_rotary(id, Rot::Low, v),
            MidiAction::RotMid(id, v) => self.apply_rotary(id, Rot::Mid, v),
            MidiAction::RotHigh(id, v) => self.apply_rotary(id, Rot::High, v),
            MidiAction::RotGain(id, v) => self.apply_rotary(id, Rot::Gain, v),
            MidiAction::FocusPrev => {
                self.focused().focus.prev();
                None
            }
            MidiAction::FocusNext => {
                self.focused().focus.next();
                None
            }
            MidiAction::FocusHome => {
                let now = web_time::Instant::now();
                self.focused().focus.home();
                let bpm = self.focused().focus.tap(now);
                if let Some(bpm) = bpm {
                    *master_tempo_milli = (bpm * 1000) as i32;
                    Some(format!("TAP {bpm} BPM"))
                } else {
                    None
                }
            }
            MidiAction::FocusDeck(id) => {
                self.focus_instance = id;
                None
            }
            MidiAction::Key => {
                self.key_synth = !self.key_synth;
                Some(if self.key_synth {
                    "KEY: program synth (no keyboard in Live PA)".into()
                } else {
                    "KEY: off".into()
                })
            }
            MidiAction::SetCue(id) => {
                self.toggle_pattern(id);
                None
            }
            MidiAction::Reloop(id) => {
                self.retrigger(id);
                None
            }
            MidiAction::SetLoop(id) => {
                let on = !self.snapshot(id).loop_on;
                self.instance(id).send(Command::LoopOn(on));
                None
            }
            MidiAction::KillLow(id) => self.toggle_mix_mute(id, Kill::Low),
            MidiAction::KillMid(id) => self.toggle_mix_mute(id, Kill::Mid),
            MidiAction::KillHigh(id) => self.toggle_mix_mute(id, Kill::High),
            MidiAction::Scratch(id, held) => {
                let focus = &mut self.instance(id).focus;
                match id {
                    DeckId::A => focus.scratch_a = held,
                    DeckId::B => focus.scratch_b = held,
                }
                None
            }
            MidiAction::Sync(id) => {
                self.resync(state, id);
                None
            }
            MidiAction::MasterTempo(value) => {
                // the PITCH A fader, absolute: 0..127 -> 60..200 BPM
                let bpm = 60.0 + value as f32 / 127.0 * 140.0;
                *master_tempo_milli = (bpm * 1000.0).round() as i32;
                Some(format!(
                    "Tempo {:.1} BPM",
                    *master_tempo_milli as f32 / 1000.0
                ))
            }
            MidiAction::Shuffle(value) => {
                // the PITCH B fader: 0..127 straight into the shuffle
                for id in [DeckId::A, DeckId::B] {
                    self.instance(id).send(Command::Shuffle(value));
                }
                None
            }
            MidiAction::FxOn => Some("FX ON: no function (no PCF toggle path)".into()),
            MidiAction::PhonesMix(_) => None,
            MidiAction::Jog(id, step) => self.apply_jog(id, step),
            _ => None,
        }
    }

    /// An FX Data slot (CC 13–16) on the focused instance's focus: the
    /// bank's target, through the soft takeover. A 707 slot is inert —
    /// the status says so instead of moving nothing.
    fn apply_fx_data(&mut self, slot: u8, value: u8) -> Option<String> {
        let (id, focus) = {
            let inst = self.focused();
            (inst.id, inst.focus.clone())
        };
        let param = fx_bank(focus.instrument, focus.voice())[slot as usize]?;
        match param {
            FxParam::Param(device, ctrl) => {
                let software = self
                    .instance(id)
                    .live_value(device, ctrl)
                    .map(|b| b as f64 / 127.0)
                    .unwrap_or(0.0);
                let key = TakeKey {
                    instance: id,
                    param,
                };
                let physical = value as f64 / 127.0;
                let send = self
                    .takeover
                    .apply(key, software, physical)
                    .map(|v| (v * 127.0).round() as u8);
                if let Some(byte) = send {
                    self.instance(id).send(Command::DeviceParam {
                        device,
                        ctrl,
                        value: byte,
                    });
                }
                None
            }
            FxParam::Knob(id) => Some(format!("{id}: the 707 lane knobs are not available")),
        }
    }

    /// A BCD rotary (LOW/MID/HIGH/GAIN) on one instance: LOW/MID/HIGH
    /// are the focused 303's tune/accent/waveform (ctrls 0/1/2), GAIN is
    /// the focused channel's MIX level. All through the soft takeover.
    fn apply_rotary(&mut self, id: DeckId, rot: Rot, value: u8) -> Option<String> {
        let focus = self.instance(id).focus.clone();
        if matches!(rot, Rot::Gain) {
            // the focused MIX channel's level (field 1); the 707 has no
            // mixer channel (only 0..3 exist), so its GAIN is inert
            let channel = focus.instrument.mix_channel();
            if channel > 3 {
                return Some("the 707 has no mixer channel".into());
            }
            let software = self
                .instance(id)
                .snapshot()
                .map(|s| s.mixer.channels[channel].level as f64 / 127.0)
                .unwrap_or(0.0);
            let key = TakeKey {
                instance: id,
                // the key only: Mixer is not a device param
                param: FxParam::Param(Device::Mixer, 0),
            };
            let physical = value as f64 / 127.0;
            if let Some(v) = self.takeover.apply(key, software, physical) {
                let byte = (v * 127.0).round() as u8;
                self.instance(id).send(Command::MixerChannel {
                    channel: channel as u8,
                    field: 1,
                    value: byte,
                });
            }
            return None;
        }
        // LOW/MID/HIGH: the 303s' tune/accent/waveform; a drum focus
        // keeps the rotary on its voice's level instead
        let (device, ctrl) = match focus.instrument {
            BcdInstrument::Tb303_1 | BcdInstrument::Tb303_2 => {
                let device = focus.instrument.device().unwrap_or(Device::Tb303_1);
                let ctrl = match rot {
                    Rot::Low => 0,
                    Rot::Mid => 1,
                    _ => 2,
                };
                (device, ctrl)
            }
            BcdInstrument::Tr707 => {
                return Some("the 707 focus has no rotary control".into());
            }
            _ => match fx_bank(focus.instrument, focus.voice())[0] {
                Some(FxParam::Param(d, c)) => (d, c),
                _ => return None,
            },
        };
        let param = FxParam::Param(device, ctrl);
        let software = self
            .instance(id)
            .live_value(device, ctrl)
            .map(|b| b as f64 / 127.0)
            .unwrap_or(0.0);
        let key = TakeKey {
            instance: id,
            param,
        };
        let physical = value as f64 / 127.0;
        if let Some(v) = self.takeover.apply(key, software, physical) {
            let byte = (v * 127.0).round() as u8;
            self.instance(id).send(Command::DeviceParam {
                device,
                ctrl,
                value: byte,
            });
        }
        None
    }

    /// SET CUE: the focused pattern on/off (ctrl 0, latched at the next
    /// bar), as the main app's live dispatch.
    fn toggle_pattern(&mut self, id: DeckId) {
        let focus = self.instance(id).focus.clone();
        let Some(device) = focus.instrument.device() else {
            return;
        };
        let Some(row) = focus.instrument.row() else {
            return;
        };
        let inst = self.instance(id);
        let on = inst.snapshot().and_then(|s| s.patterns[row]).is_some();
        inst.send(Command::Param {
            device,
            ctrl: 0,
            value: if on { 0 } else { 1 },
        });
    }

    /// RELOOP: retrigger — back to the start of the current bar.
    fn retrigger(&mut self, id: DeckId) {
        let tick = self.snapshot(id).tick.max(0) as u32;
        let bar = tick / orb_engine::song::TICKS_PER_BAR * orb_engine::song::TICKS_PER_BAR;
        self.instance(id).send(Command::Locate(bar));
        let now = web_time::Instant::now();
        let focus = &mut self.instance(id).focus;
        match id {
            DeckId::A => focus.last_retrigger = Some(now),
            DeckId::B => focus.last_retrigger_all = Some(now),
        }
    }

    /// A KILL: the focused instrument's MIX channel mute, toggled.
    /// LOW/MID/HIGH all mute the focused channel (the per-instrument
    /// three-band mute has no DSP path here); the 707 has no mixer
    /// channel, so its KILLs are inert.
    fn toggle_mix_mute(&mut self, id: DeckId, _kill: Kill) -> Option<String> {
        let channel = self.instance(id).focus.instrument.mix_channel();
        if channel > 3 {
            return Some("the 707 has no mixer channel".into());
        }
        let inst = self.instance(id);
        let on = inst
            .snapshot()
            .map(|s| s.mixer.channels[channel].enabled != 0)
            .unwrap_or(true);
        inst.send(Command::MixerChannel {
            channel: channel as u8,
            field: 0,
            value: if on { 0 } else { 1 },
        });
        None
    }

    /// The jog wheel: the position when SCRATCH is held, else the focus
    /// (the pattern for a 303, the voice for the drums).
    fn apply_jog(&mut self, id: DeckId, step: i8) -> Option<String> {
        let focus = self.instance(id).focus.clone();
        let scratch = match id {
            DeckId::A => focus.scratch_a,
            DeckId::B => focus.scratch_b,
        };
        if scratch {
            let tick = self.snapshot(id).tick.max(0);
            let tick = (tick + crate::midi::MidiIn::nudge_ticks(step)).max(0) as u32;
            self.instance(id).send(Command::Locate(tick));
            return None;
        }
        match focus.instrument {
            BcdInstrument::Tb303_1 | BcdInstrument::Tb303_2 => {
                let row = focus.instrument.row().unwrap_or(0);
                let current = self.snapshot(id).patterns[row].unwrap_or(0);
                let next = BcdFocus::jog_pattern(current, step as i32);
                let device = focus.instrument.device().unwrap_or(Device::Tb303_1);
                self.instance(id).send(Command::Param {
                    device,
                    ctrl: 1,
                    value: next,
                });
            }
            _ => {
                self.instance(id).focus.jog_voice(step as i32);
            }
        }
        None
    }
}

/// A BCD rotary.
enum Rot {
    Low,
    Mid,
    High,
    Gain,
}

/// A KILL button.
enum Kill {
    Low,
    Mid,
    High,
}

/// A `Link`'s port over the worklet (web): the remote player behind the
/// transport, as the main app's `WebPort` (`orb-ui::web`). The panel
/// drives the engine in the worklet through it; the audio never comes
/// back to this module.
#[cfg(target_arch = "wasm32")]
struct WebPort(orb_player::remote::Player);

#[cfg(target_arch = "wasm32")]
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

    /// The snapshot that shows the commands is told by
    /// [`WebPort::unapplied`], not by frames.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takeover_waits_for_catch_up_then_follows() {
        let mut t = SoftTakeover::default();
        let key = TakeKey {
            instance: DeckId::A,
            param: FxParam::Param(Device::Tb303_1, 3),
        };
        // the software is at 0.8; the knob at 0.0 moves but applies nothing
        assert_eq!(t.apply(key, 0.8, 0.0), None);
        assert_eq!(t.apply(key, 0.8, 0.5), None);
        // crossing 0.8 catches up
        assert_eq!(t.apply(key, 0.8, 0.8), Some(0.8));
        // caught: every move applies
        assert_eq!(t.apply(key, 0.8, 0.3), Some(0.3));
        assert_eq!(t.apply(key, 0.3, 0.9), Some(0.9));
    }

    #[test]
    fn takeover_close_enough_catches_up() {
        let mut t = SoftTakeover::default();
        let key = TakeKey {
            instance: DeckId::B,
            param: FxParam::Param(Device::Tr808, 3),
        };
        assert_eq!(t.apply(key, 0.5, 0.52), Some(0.52));
    }

    #[test]
    fn takeover_reset_forces_catch_up_again() {
        let mut t = SoftTakeover::default();
        let key = TakeKey {
            instance: DeckId::A,
            param: FxParam::Param(Device::Tb303_1, 3),
        };
        assert_eq!(t.apply(key, 0.5, 0.5), Some(0.5));
        t.reset(key, 0.9);
        assert_eq!(t.apply(key, 0.9, 0.5), None);
        assert_eq!(t.apply(key, 0.9, 0.9), Some(0.9));
    }

    #[test]
    fn master_tempo_maps_the_pitch_fader() {
        // CC 0 -> 60 BPM, CC 127 -> 200 BPM, CC 64 -> ~130 BPM
        let bpm = |v: u8| 60.0 + v as f32 / 127.0 * 140.0;
        assert!((bpm(0) - 60.0).abs() < 0.01);
        assert!((bpm(127) - 200.0).abs() < 0.01);
        assert!((bpm(64) - 130.5).abs() < 1.0);
    }

    #[test]
    fn perf_mode_starts_on_a_with_empty_instances() {
        let perf = PerfMode::new();
        assert_eq!(perf.master, DeckId::A);
        assert_eq!(perf.focus_instance, DeckId::A);
        assert!(!perf.instance_a.is_loaded());
        assert!(!perf.instance_b.is_loaded());
        assert!(perf.audio.is_none());
    }

    #[test]
    fn live_mix_is_centered() {
        // the mix has no crossfader: both instances at the same level,
        // 1/sqrt(2) of master (equal power at center)
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let perf = PerfMode::new();
        let state = LivePa::default();
        let (a, b) = perf.live_mix(&state).deck_gains();
        assert!((a - half).abs() < 1e-6);
        assert!((b - half).abs() < 1e-6);
        // the master scales both together
        let state = LivePa {
            master: 0.5,
            ..LivePa::default()
        };
        let (a, b) = perf.live_mix(&state).deck_gains();
        assert!((a - half * 0.5).abs() < 1e-6);
        assert!((b - half * 0.5).abs() < 1e-6);
    }

    #[test]
    fn auto_mix_fades_and_stops_the_source() {
        let mut perf = PerfMode::new();
        let state = LivePa::default();
        // no song on B: the mix refuses, and nothing runs
        assert!(perf.start_auto_mix(&state, DeckId::A, DeckId::B).is_err());
        assert!(perf.auto_mix.is_none());
        let mut state = LivePa::default();
        state.deck_b.title = Some("B".into());
        perf.start_auto_mix(&state, DeckId::A, DeckId::B)
            .expect("B is loaded");
        assert_eq!(perf.auto_gain, [1.0, 1.0]);
        perf.step_auto_mix(AUTO_MIX_BEATS / 2.0);
        assert!((perf.auto_gain[0] - 0.5).abs() < 1e-6);
        assert!((perf.auto_gain[1] - 0.5).abs() < 1e-6);
        assert!(perf.auto_mix.is_some());
        perf.step_auto_mix(AUTO_MIX_BEATS / 2.0);
        assert!(perf.auto_mix.is_none());
        assert_eq!(perf.auto_gain, [1.0, 1.0]);
    }

    #[test]
    fn both_instances_render_sound() {
        // Elton, 10/12 12:57: both instances must play, not just one.
        // Loads a song into each instance through the app's own path
        // (`load_instance`), plays both, and renders two seconds of
        // each offline (no audio hardware): both must be non-silent,
        // and different — the two instances are independent.
        use orb_ui::link::Link;
        use rbm::standard::builtin_samples;

        let tables = Arc::new(Tables::new());
        let samples = Some(builtin_samples());
        let mut perf = PerfMode::new();
        let mut state = LivePa::default();
        let mut audios = Vec::new();
        for id in [DeckId::A, DeckId::B] {
            let (link, audio) = Link::new(tables.clone(), samples.clone());
            perf.instance(id).link = Some(link);
            audios.push(audio);
        }
        let song_a = orb_engine::load::convert(
            &rbs::Song::parse(include_bytes!(
                "../../../tests/songs/diag/songs/303_two_voices.rbs"
            ))
            .expect("diag song A parses"),
        )
        .expect("diag song A converts");
        let song_b = orb_engine::load::convert(
            &rbs::Song::parse(include_bytes!(
                "../../../tests/songs/diag/songs/808_bass.rbs"
            ))
            .expect("diag song B parses"),
        )
        .expect("diag song B converts");
        perf.load_instance(
            &mut state,
            DeckId::A,
            song_a,
            samples.clone(),
            "A".into(),
            None,
        )
        .expect("instance A loads");
        perf.load_instance(
            &mut state,
            DeckId::B,
            song_b,
            samples.clone(),
            "B".into(),
            None,
        )
        .expect("instance B loads");
        perf.instance(DeckId::A).send(Command::Play);
        perf.instance(DeckId::B).send(Command::Play);
        let mut master = 120_000i32;
        perf.frame(&mut state, &mut master, false);
        let mut buf_a = vec![0i16; 44100 * 2 * 2];
        audios[0].render_i16(&mut buf_a);
        let mut buf_b = vec![0i16; 44100 * 2 * 2];
        audios[1].render_i16(&mut buf_b);
        assert!(buf_a.iter().any(|&s| s != 0), "instance A renders silence");
        assert!(buf_b.iter().any(|&s| s != 0), "instance B renders silence");
        assert_ne!(buf_a, buf_b, "the two instances render the same audio");
    }

    #[test]
    fn loaded_song_keeps_its_tempo() {
        // Live PA web, 10/12: loading a song collapsed the master tempo
        // to 20 BPM (the floor) and locked it there, so the song played
        // extremely slowly and sparsely — it sounded like no sound. The
        // empty instances sent Tempo(20000) to engines with no song; the
        // snapshot read right after the load was still the old engine's
        // (20 BPM), the frame adopted it as the master tempo, and the
        // next Tempo command re-poisoned the new engine. A load must keep
        // its own tempo, even before the engine has applied it.
        use orb_ui::link::Link;
        use rbm::standard::builtin_samples;

        let tables = Arc::new(Tables::new());
        let samples = Some(builtin_samples());
        let mut perf = PerfMode::new();
        let mut state = LivePa::default();
        let mut audios = Vec::new();
        for id in [DeckId::A, DeckId::B] {
            let (link, audio) = Link::new(tables.clone(), samples.clone());
            perf.instance(id).link = Some(link);
            audios.push(audio);
        }
        let song_a = orb_engine::load::convert(
            &rbs::Song::parse(include_bytes!(
                "../../../tests/songs/diag/songs/303_two_voices.rbs"
            ))
            .expect("diag song A parses"),
        )
        .expect("diag song A converts");
        let want_milli = song_a.globals.tempo as i32;
        let want = want_milli as f32 / 1000.0;
        assert!(want > 20.0, "the diag song must not itself be 20 BPM");
        let mut master = 140_000i32;
        let mut buf = vec![0i16; 44100 * 2];
        // a frame on the empty instances, then a render: an engine with
        // no song takes no tempo from the drain.
        perf.frame(&mut state, &mut master, false);
        audios[0].render_i16(&mut buf);
        let snap = perf
            .instance(DeckId::A)
            .snapshot()
            .expect("A has a snapshot");
        assert_ne!(snap.tempo, 20_000, "an empty engine took the floor tempo");
        // poison the empty engine the way the old drain did, then load:
        // the snapshot right after the load is still the old engine's.
        perf.instance(DeckId::A).send(Command::Tempo(20_000));
        audios[0].render_i16(&mut buf);
        let snap = perf
            .instance(DeckId::A)
            .snapshot()
            .expect("A has a snapshot");
        assert_eq!(snap.tempo, 20_000, "the setup did not poison the snapshot");
        assert_eq!(snap.generation, 0, "the setup advanced the generation");
        perf.load_instance(
            &mut state,
            DeckId::A,
            song_a,
            samples.clone(),
            "A".into(),
            None,
        )
        .expect("instance A loads");
        perf.frame(&mut state, &mut master, false);
        assert_eq!(state.deck_a.file_bpm, want, "the load lost its tempo");
        assert_eq!(master, want_milli, "the master tempo collapsed");
        // the engine applies the load, then a frame adopts the fresh
        // snapshot: the tempo stays the song's.
        audios[0].render_i16(&mut buf);
        perf.frame(&mut state, &mut master, false);
        assert_eq!(state.deck_a.file_bpm, want, "the tempo drifted");
        assert_eq!(master, want_milli, "the master tempo drifted");
    }
}
