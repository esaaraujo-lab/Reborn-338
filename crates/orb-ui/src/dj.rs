//! The DJ LIVE decks (spec `memory/dj-live-plano.md` §2, §3): the model of
//! two decks, the one-touch SYNC, the nudge, the waveform peaks, and the
//! BCD controller maps (`memory/dj-live-bcd.md`).
//!
//! Pure model: no audio, no egui. A [`Deck`] holds the loaded song's facts
//! (title, file BPM, total bars from the end of the CONTENT, not the loop)
//! and the deck's state (pitch, gain, playing, cue, sync). The commands a
//! deck's engine needs ([`DjEngineCmd`]) queue in the deck's
//! `pending_cmds`: the DJ view (P3) drains the queue and sends each command
//! to the deck's own engine (`Engine::play` / `stop` / `set_tempo` /
//! `set_position` / `relocate`). The rack's document is never touched: on
//! entering DJ mode deck A copies the rack's current song, on leaving the
//! rack comes back untouched and the decks are dropped.

use orb_engine::song::{Device, Song, TICKS_PER_BAR, TrackEvent};
use orb_player::dj::{DeckId, DjControl};
use orb_player::midi::{Action, LearnedTarget};

use crate::bcd::BcdFocus;

/// Ticks per bar (768): the sequencer's bar grid (`song::TICKS_PER_BAR`).
const BAR: u32 = TICKS_PER_BAR;

/// The pitch range: ±8% over the file BPM, the CDJ standard (spec §2.3).
const PITCH_RANGE: f32 = 0.08;

/// Total bars of a song's CONTENT: the last track event's tick, in bars —
/// not the loop's end, because content can run past the loop (spec §2.2).
pub fn total_bars(tracks: &[Vec<TrackEvent>; 9]) -> u32 {
    let last_tick = tracks.iter().flatten().map(|e| e.tick).max().unwrap_or(0);
    last_tick / BAR + 1
}

/// One jog step: 1/24 of a bar (32 ticks, a 16th at 4/4). Proposed
/// (D-DJ-1): the ear decides at the P5 live set.
const NUDGE_TICKS: i64 = BAR as i64 / 24;

/// Waveform columns over the whole song (spec §2.2: the two waves stacked,
/// same time scale, bar grid, so the kicks fall in the same columns when
/// the decks are synced).
pub const WAVE_COLS: usize = 96;

/// A command for a deck's own engine. The view drains the deck's
/// `pending_cmds` and sends each to that deck's engine; nothing here runs
/// audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DjEngineCmd {
    /// `Engine::play` — the deck starts.
    Play,
    /// `Engine::stop` — the deck pauses.
    Stop,
    /// `Engine::set_tempo` — BPM × 1000 (the SYNC's tempo copy).
    Tempo(u32),
    /// `Engine::set_position` — the position in ticks as f64 (the SYNC's
    /// alignment and the nudge).
    SetPosition(f64),
    /// Load the previous song of the collection into the deck.
    LoadPrev,
    /// Load the next song of the collection into the deck.
    LoadNext,
    /// A device parameter of the deck's rack (`Engine::set_param`): the
    /// FX Data bank of the BCD3000 (CC 13–16) on the focus instrument
    /// (`DjState::focus`). The view's drain sends it to the deck's engine
    /// (`dj_audio.rs`); the sampler has no device, so its knobs never
    /// queue here (they live in the live rack — a DJ limitation).
    DeviceParam { device: Device, ctrl: u8, value: u8 },
}

/// One deck: an engine + its song + its state (spec §2.1).
#[derive(Clone, Debug)]
pub struct Deck {
    /// The deck's id (A/B).
    pub id: DeckId,
    /// The loaded song's title (file name / `.rbs` title).
    pub title: Option<String>,
    /// The file's BPM (from `Globals.tempo`).
    pub file_bpm: f32,
    /// Total bars of the CONTENT (the last track event's tick), not the
    /// loop's end — content can run past the loop (spec §2.2).
    pub total_bars: u32,
    /// The deck's pitch: −0.08..=0.08 (±8%).
    pub pitch: f32,
    /// The deck's gain before the crossfader, 0..=1.
    pub gain: f32,
    /// Whether the deck plays.
    pub playing: bool,
    /// Whether the deck is cued (pre-listen).
    pub cue: bool,
    /// Whether the deck was synced to the other one (and follows its tempo).
    pub synced: bool,
    /// The current position in ticks, as the view last read it from the
    /// deck's snapshot (the SYNC and the nudge read it from here).
    pub tick: u32,
    /// The waveform peaks (spec §2.2).
    pub wave: Waveform,
    /// The commands the deck's engine still needs.
    pub pending_cmds: Vec<DjEngineCmd>,
}

impl Deck {
    /// An empty deck (no song loaded).
    pub fn empty(id: DeckId) -> Self {
        Self {
            id,
            title: None,
            file_bpm: 0.0,
            total_bars: 0,
            pitch: 0.0,
            gain: 1.0,
            playing: false,
            cue: false,
            synced: false,
            tick: 0,
            wave: Waveform::new(0),
            pending_cmds: Vec::new(),
        }
    }

    /// A deck loaded with `song` (the title is the file name the caller
    /// passes; the song itself carries no file name).
    pub fn loaded(id: DeckId, song: &Song, title: String) -> Self {
        let total_bars = total_bars(&song.tracks);
        Self {
            id,
            title: Some(title),
            file_bpm: song.globals.tempo as f32 / 1000.0,
            total_bars,
            pitch: 0.0,
            gain: 1.0,
            playing: false,
            cue: false,
            synced: false,
            tick: 0,
            wave: Waveform::new(total_bars),
            pending_cmds: Vec::new(),
        }
    }

    /// Whether a song is loaded.
    pub fn is_loaded(&self) -> bool {
        self.title.is_some()
    }

    /// The effective BPM: the file BPM with the pitch applied.
    pub fn effective_bpm(&self) -> f32 {
        self.file_bpm * (1.0 + self.pitch)
    }

    /// The pitch from a CC value 0..127: 0 is −8%, 64 is 0%, 127 is +8%.
    pub fn set_pitch_cc(&mut self, value: u8) {
        self.pitch = (value as f32 / 127.0) * 2.0 * PITCH_RANGE - PITCH_RANGE;
    }

    /// The gain from a CC value 0..127.
    pub fn set_gain_cc(&mut self, value: u8) {
        self.gain = value as f32 / 127.0;
    }

    /// Toggle play/pause: the command queues for the deck's engine.
    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
        self.pending_cmds.push(if self.playing {
            DjEngineCmd::Play
        } else {
            DjEngineCmd::Stop
        });
    }

    /// Nudge the position by `steps` jog steps (positive forward): the
    /// command queues for the deck's engine, and the stored tick follows
    /// so the next nudge starts from the right place.
    pub fn nudge(&mut self, steps: i32) {
        let tick = (self.tick as i64 + steps as i64 * NUDGE_TICKS).max(0) as u32;
        self.tick = tick;
        self.pending_cmds
            .push(DjEngineCmd::SetPosition(tick as f64));
    }
}

/// The waveform peaks of one deck: one peak per column over the whole song.
/// Fed from the deck's rendered audio (the peak of each engine block) by the
/// view; the playhead column comes from the deck's tick.
#[derive(Clone, Debug)]
pub struct Waveform {
    /// The peak (0..=1) per column.
    pub cols: [f32; WAVE_COLS],
    /// Total bars of the song (0: no song — every peak goes to column 0).
    pub total_bars: u32,
}

impl Waveform {
    pub fn new(total_bars: u32) -> Self {
        Self {
            cols: [0.0; WAVE_COLS],
            total_bars,
        }
    }

    /// The column the tick falls in.
    pub fn col_of(&self, tick: u32) -> usize {
        if self.total_bars == 0 {
            return 0;
        }
        let total = self.total_bars as u64 * BAR as u64;
        ((tick as u64 * WAVE_COLS as u64) / total.max(1)).min((WAVE_COLS - 1) as u64) as usize
    }

    /// Record a rendered block's peak at the playhead's tick: the column
    /// keeps the loudest peak seen (the kick is the tallest peak).
    pub fn push_peak(&mut self, peak: f32, tick: u32) {
        let col = self.col_of(tick);
        self.cols[col] = self.cols[col].max(peak.clamp(0.0, 1.0));
    }

    /// The peak of a column.
    pub fn peak(&self, col: usize) -> f32 {
        self.cols[col.min(WAVE_COLS - 1)]
    }
}

/// The one-touch SYNC's target (spec §3): the slave copies the master's
/// EFFECTIVE BPM and aligns to the master's NEXT bar. Pure: the caller sends
/// the tempo to the slave's engine (`set_tempo`) and the position
/// (`set_position` + `relocate`).
pub fn sync_target(master_tick: u32, master_effective_bpm: f32) -> (u32, u32) {
    let tempo = (master_effective_bpm * 1000.0).round().max(1.0) as u32;
    let next_bar = (master_tick / BAR + 1) * BAR;
    (tempo, next_bar)
}

/// Which controller drives the DJ mode (the BCD maps are in
/// `memory/dj-live-bcd.md`; the 3000 is Elton's, the 2000 is also listed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DjController {
    Bcd3000,
    Bcd2000,
}

/// The DJ LIVE state: the two decks, the crossfader, the master, the cue,
/// the view mode, and the active controller. The rack's document is never
/// touched by this state (spec §6).
#[derive(Clone, Debug)]
pub struct DjState {
    /// Whether DJ mode is on (the view shows the decks instead of the rack).
    pub active: bool,
    /// Deck A.
    pub deck_a: Deck,
    /// Deck B (starts empty — Decide 3, covered by the blanket approval).
    pub deck_b: Deck,
    /// The crossfader 0..1: 0 is all deck A, 1 all deck B.
    pub xfade: f32,
    /// The master volume 0..1.
    pub master: f32,
    /// Split cue on: master (mono) left, cued deck (mono) right.
    pub split_cue: bool,
    /// The view mode: `false` is Modo Simples, `true` Modo Reborn (§7).
    pub reborn_mode: bool,
    /// The active controller, if any (its note map drives the decks).
    pub controller: Option<DjController>,
    /// The BCD focus per deck (the instrument the FX Data bank and the
    /// SEARCH / SET CUE / SET LOOP / RELOOP buttons act on, design §4).
    pub focus: [BcdFocus; 2],
    /// The deck whose focus the BCD3000's focus strip shows — chosen by
    /// CUE SELECT A/B (design §4: it also sets the PFL).
    pub focus_deck: DeckId,
}

impl Default for DjState {
    fn default() -> Self {
        Self {
            active: false,
            deck_a: Deck::empty(DeckId::A),
            deck_b: Deck::empty(DeckId::B),
            xfade: 0.0,
            master: 1.0,
            split_cue: false,
            reborn_mode: false,
            controller: None,
            focus: Default::default(),
            focus_deck: DeckId::A,
        }
    }
}

impl DjState {
    /// The deck of `id`, mutably.
    pub fn deck_mut(&mut self, id: DeckId) -> &mut Deck {
        match id {
            DeckId::A => &mut self.deck_a,
            DeckId::B => &mut self.deck_b,
        }
    }

    /// The deck of `id`.
    pub fn deck(&self, id: DeckId) -> &Deck {
        match id {
            DeckId::A => &self.deck_a,
            DeckId::B => &self.deck_b,
        }
    }

    /// The focus of the selected deck ([`focus_deck`](Self::focus_deck)).
    pub fn focus(&self) -> &BcdFocus {
        match self.focus_deck {
            DeckId::A => &self.focus[0],
            DeckId::B => &self.focus[1],
        }
    }

    /// The focus of the selected deck, mutably.
    pub fn focus_mut(&mut self) -> &mut BcdFocus {
        match self.focus_deck {
            DeckId::A => &mut self.focus[0],
            DeckId::B => &mut self.focus[1],
        }
    }

    /// The note map to install for the current mode: the DJ map when DJ
    /// mode is on, the BCD3000's live map when it is off and a BCD3000 is
    /// selected, nothing otherwise. The App's tick installs it every frame
    /// — it is the authority; the P3 view's installs on enter/exit stay
    /// harmless.
    pub fn note_map_for(&self) -> Vec<(u8, DjControl)> {
        if self.active {
            self.note_map()
        } else if matches!(self.controller, Some(DjController::Bcd3000)) {
            bcd_live_note_map()
        } else {
            Vec::new()
        }
    }

    /// One FX Data knob (CC 13–16): the selected deck's focus instrument's
    /// parameter, queued for that deck's engine. The sampler has no engine
    /// device — its knobs live in the live rack, so DJ mode cannot drive
    /// them (a documented limitation; the deck would need its own
    /// StudioSettings box). `None` slots do nothing.
    fn fx_data(&mut self, slot: usize, value: u8) {
        let bank = crate::bcd::fx_bank(self.focus().instrument, self.focus().voice());
        let Some(crate::bcd::FxParam::Param(device, ctrl)) = bank[slot] else {
            return;
        };
        let deck = self.deck_mut(self.focus_deck);
        deck.pending_cmds.push(DjEngineCmd::DeviceParam {
            device,
            ctrl,
            value,
        });
    }

    /// The crossfader from a CC value 0..127.
    pub fn set_xfade_cc(&mut self, value: u8) {
        self.xfade = value as f32 / 127.0;
    }

    /// The master from a CC value 0..127.
    pub fn set_master_cc(&mut self, value: u8) {
        self.master = value as f32 / 127.0;
    }

    /// The mix the native callback applies ([`orb_player::dj::DjMix`]).
    pub fn mix(&self) -> orb_player::dj::DjMix {
        orb_player::dj::DjMix {
            xfade: self.xfade,
            gain_a: self.deck_a.gain,
            gain_b: self.deck_b.gain,
            master: self.master,
            split_cue: self.split_cue,
            cue_deck: if self.deck_a.cue {
                Some(DeckId::A)
            } else if self.deck_b.cue {
                Some(DeckId::B)
            } else {
                None
            },
        }
    }

    /// Sync `slave` to the other deck (one touch, spec §3): copy the
    /// master's effective BPM and align to its next bar. The tempo and the
    /// position queue for the slave's engine; the slave's pitch resets to
    /// 0 (its tempo is the master's now).
    pub fn sync_deck(&mut self, slave: DeckId) {
        let master = self.deck(slave.other());
        let (tempo, tick) = sync_target(master.tick, master.effective_bpm());
        let deck = self.deck_mut(slave);
        deck.pitch = 0.0;
        deck.synced = true;
        deck.tick = tick;
        deck.pending_cmds.push(DjEngineCmd::Tempo(tempo));
        deck.pending_cmds
            .push(DjEngineCmd::SetPosition(tick as f64));
    }

    /// Apply one DJ [`Action`] (from MIDI Learn or the controller's note
    /// map). A button acts on the press (value > 0); a knob drives its
    /// value at once. Anything that needs the deck's engine queues a
    /// [`DjEngineCmd`] in that deck — the view drains it (P3).
    pub fn apply_action(&mut self, action: Action) {
        let Action::Dj { control, value } = action else {
            return;
        };
        match control {
            DjControl::Play(id) => {
                if value > 0 {
                    self.deck_mut(id).toggle_play();
                }
            }
            DjControl::Cue(id) => {
                if value > 0 {
                    let deck = self.deck_mut(id);
                    deck.cue = !deck.cue;
                }
            }
            DjControl::Sync(id) => {
                if value > 0 {
                    self.sync_deck(id);
                }
            }
            DjControl::Pitch(id) => self.deck_mut(id).set_pitch_cc(value),
            DjControl::Gain(id) => self.deck_mut(id).set_gain_cc(value),
            DjControl::Jog(id) => {
                // Relative CC (the BCD jog: 63 is −1, 65 is +1; the
                // standard two's-complement range reads the same way).
                let steps = match value {
                    65..=127 => 1,
                    1..=63 => -1,
                    _ => 0,
                };
                if steps != 0 {
                    self.deck_mut(id).nudge(steps);
                }
            }
            DjControl::NudgeBack(id) => {
                if value > 0 {
                    self.deck_mut(id).nudge(-1);
                }
            }
            DjControl::NudgeFwd(id) => {
                if value > 0 {
                    self.deck_mut(id).nudge(1);
                }
            }
            DjControl::LoadPrev(id) => {
                if value > 0 {
                    self.deck_mut(id).pending_cmds.push(DjEngineCmd::LoadPrev);
                }
            }
            DjControl::LoadNext(id) => {
                if value > 0 {
                    self.deck_mut(id).pending_cmds.push(DjEngineCmd::LoadNext);
                }
            }
            DjControl::Xfade => self.set_xfade_cc(value),
            DjControl::Master => self.set_master_cc(value),
            DjControl::FxData1 => self.fx_data(0, value),
            DjControl::FxData2 => self.fx_data(1, value),
            DjControl::FxData3 => self.fx_data(2, value),
            DjControl::FxData4 => self.fx_data(3, value),
            DjControl::FocusPrev => {
                if value > 0 {
                    self.focus_mut().prev();
                }
            }
            DjControl::FocusNext => {
                if value > 0 {
                    self.focus_mut().next();
                }
            }
            DjControl::FocusHome => {
                if value > 0 {
                    self.focus_mut().home();
                }
            }
            // CUE SELECT A/B (design §4): the PFL — split cue on, the
            // deck cued — and the focus deck (whose focus the strip shows).
            DjControl::Focus303 => {
                if value > 0 {
                    self.focus_deck = DeckId::A;
                    self.split_cue = true;
                    self.deck_a.cue = true;
                    self.deck_b.cue = false;
                }
            }
            DjControl::FocusSampler => {
                if value > 0 {
                    self.focus_deck = DeckId::B;
                    self.split_cue = true;
                    self.deck_b.cue = true;
                    self.deck_a.cue = false;
                }
            }
            // The per-deck EQ (P4), the cue mix (P4), the scratch, the
            // key lock and the §8 buttons (FX ON / SET CUE / SET LOOP /
            // RELOOP / KILLs): ignored in DJ v1 (design §4).
            DjControl::RotLow(_)
            | DjControl::RotMid(_)
            | DjControl::RotHigh(_)
            | DjControl::RotGain(_)
            | DjControl::PhonesMix
            | DjControl::Key
            | DjControl::SetCue(_)
            | DjControl::Reloop(_)
            | DjControl::KillLow(_)
            | DjControl::KillMid(_)
            | DjControl::KillHigh(_)
            | DjControl::SetLoop(_)
            | DjControl::Scratch(_)
            | DjControl::FxOn => {}
        }
    }

    /// The active controller's note map (note → control) for the router's
    /// [`MidiRouter::set_dj_note_map`](orb_player::midi::MidiRouter::set_dj_note_map).
    /// Empty when no controller is chosen.
    pub fn note_map(&self) -> Vec<(u8, DjControl)> {
        match self.controller {
            Some(DjController::Bcd3000) => bcd_note_map(true),
            Some(DjController::Bcd2000) => bcd_note_map(false),
            None => Vec::new(),
        }
    }
}

/// The BCD note map (`memory/dj-live-bcd.md`): `is_3000` picks the model —
/// PLAY and CUE swap notes between the 2000 and the 3000, everything else
/// is shared.
fn bcd_note_map(is_3000: bool) -> Vec<(u8, DjControl)> {
    use DjControl::*;
    let (play_a, cue_a, play_b, cue_b) = if is_3000 {
        (18, 19, 26, 27)
    } else {
        (19, 18, 27, 26)
    };
    vec![
        (play_a, Play(DeckId::A)),
        (cue_a, Cue(DeckId::A)),
        (play_b, Play(DeckId::B)),
        (cue_b, Cue(DeckId::B)),
        (16, Sync(DeckId::A)),
        (24, Sync(DeckId::B)),
        (0, LoadPrev(DeckId::A)),
        (1, LoadNext(DeckId::A)),
        (6, LoadPrev(DeckId::B)),
        (7, LoadNext(DeckId::B)),
        (2, NudgeBack(DeckId::A)),
        (3, NudgeFwd(DeckId::A)),
        (8, NudgeBack(DeckId::B)),
        (9, NudgeFwd(DeckId::B)),
    ]
}

/// The BCD3000's live note map (design §3): the same 37 buttons, wired to
/// the rack — the transport's play/cue/sync, the pattern navigation, the
/// focus navigation and the kills. EXT IN A/B (29/30) have no function in
/// Reborn. The BCD2000 has no live mode.
fn bcd_live_note_map() -> Vec<(u8, DjControl)> {
    use DjControl::*;
    vec![
        (0, LoadPrev(DeckId::A)),
        (1, LoadNext(DeckId::A)),
        (2, NudgeBack(DeckId::A)),
        (3, NudgeFwd(DeckId::A)),
        (4, SetCue(DeckId::A)),
        (5, Reloop(DeckId::A)),
        (6, LoadPrev(DeckId::B)),
        (7, LoadNext(DeckId::B)),
        (8, NudgeBack(DeckId::B)),
        (9, NudgeFwd(DeckId::B)),
        (10, SetCue(DeckId::B)),
        (11, Reloop(DeckId::B)),
        (12, KillLow(DeckId::A)),
        (13, KillMid(DeckId::A)),
        (14, KillHigh(DeckId::A)),
        (15, SetLoop(DeckId::A)),
        (16, Sync(DeckId::A)),
        (17, Scratch(DeckId::A)),
        (18, Play(DeckId::A)),
        (19, Cue(DeckId::A)),
        (20, KillLow(DeckId::B)),
        (21, KillMid(DeckId::B)),
        (22, KillHigh(DeckId::B)),
        (23, SetLoop(DeckId::B)),
        (24, Sync(DeckId::B)),
        (25, Scratch(DeckId::B)),
        (26, Play(DeckId::B)),
        (27, Cue(DeckId::B)),
        (28, Key),
        (31, FxOn),
        (32, FocusPrev),
        (33, FocusNext),
        (34, FocusHome),
        (35, Focus303),
        (36, FocusSampler),
    ]
}

/// The live-mode crossfader balance (D-BCD-2, decided 06/12/2026): the
/// fader (CC 0..127) balances the MIX channels of 303-1 and 303-2 — center
/// both full, the ends one silent. Fader positions 0..999.
pub fn live_balance(value: u8) -> (i32, i32) {
    const MAX: i32 = crate::behavior::FADER_MAX;
    let v = value.min(127) as i32;
    if v <= 64 {
        (MAX, MAX * v / 64)
    } else {
        (MAX * (127 - v) / 63, MAX)
    }
}

/// The BCD PLAY/CUE LED CCs (`memory/dj-live-bcd.md`): the same on both
/// models — deck A PLAY 18 / CUE 17, deck B PLAY 10 / CUE 9 (the deep
/// dive's correction, 06/12/2026: the earlier map had them swapped). The
/// full 25-LED feedback is [`crate::bcd::compute_leds`], sent by
/// [`crate::midi::MidiRuntime::bcd_led_tick`].
pub fn bcd_led_cc(control: DjControl) -> Option<u8> {
    use DjControl::*;
    match control {
        Play(DeckId::A) => Some(18),
        Cue(DeckId::A) => Some(17),
        Play(DeckId::B) => Some(10),
        Cue(DeckId::B) => Some(9),
        _ => None,
    }
}

/// The BCD CC defaults (`memory/dj-live-bcd.md`): the faders, the
/// crossfader and the jog wheels as Learn targets, the same on both models.
/// The caller binds them into the learned map when the user loads the
/// controller's default map (Options > DJ, P3); a CC the user re-learns
/// replaces its default. The BCD3000 also gains its 8 rotaries (CC 3–10:
/// LOW/MID/HIGH/GAIN per deck), the FX Data bank (CC 13–16) and PHONES
/// MIX (CC 17).
pub fn bcd_cc_defaults(is_3000: bool) -> Vec<(u8, LearnedTarget)> {
    use DjControl::*;
    let mut map = vec![
        (11, LearnedTarget::Dj(Pitch(DeckId::A))),
        (12, LearnedTarget::Dj(Pitch(DeckId::B))),
        (0, LearnedTarget::Dj(Gain(DeckId::A))),
        (2, LearnedTarget::Dj(Gain(DeckId::B))),
        (1, LearnedTarget::Dj(Xfade)),
        (19, LearnedTarget::Dj(Jog(DeckId::A))),
        (18, LearnedTarget::Dj(Jog(DeckId::B))),
    ];
    if is_3000 {
        map.extend([
            (3, LearnedTarget::Dj(RotLow(DeckId::A))),
            (4, LearnedTarget::Dj(RotMid(DeckId::A))),
            (5, LearnedTarget::Dj(RotHigh(DeckId::A))),
            (6, LearnedTarget::Dj(RotGain(DeckId::A))),
            (7, LearnedTarget::Dj(RotLow(DeckId::B))),
            (8, LearnedTarget::Dj(RotMid(DeckId::B))),
            (9, LearnedTarget::Dj(RotHigh(DeckId::B))),
            (10, LearnedTarget::Dj(RotGain(DeckId::B))),
            (13, LearnedTarget::Dj(FxData1)),
            (14, LearnedTarget::Dj(FxData2)),
            (15, LearnedTarget::Dj(FxData3)),
            (16, LearnedTarget::Dj(FxData4)),
            (17, LearnedTarget::Dj(PhonesMix)),
        ]);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bcd::BcdInstrument;

    #[test]
    fn deck_total_bars_come_from_the_last_event() {
        // Content to bar 3 (tick 2 * 768 + 100): 3 bars, not the loop's 1.
        let mut tracks: [Vec<TrackEvent>; 9] = Default::default();
        tracks[0].push(TrackEvent {
            tick: 100,
            ctrl: 0,
            value: 0,
        });
        tracks[1].push(TrackEvent {
            tick: 2 * 768 + 100,
            ctrl: 0,
            value: 0,
        });
        assert_eq!(total_bars(&tracks), 3);
        assert_eq!(total_bars(&Default::default()), 1);
    }

    #[test]
    fn pitch_cc_maps_to_minus_eight_to_plus_eight() {
        let mut deck = Deck::empty(DeckId::A);
        deck.set_pitch_cc(0);
        assert!((deck.pitch + 0.08).abs() < 1e-6);
        deck.set_pitch_cc(127);
        assert!((deck.pitch - 0.08).abs() < 1e-6);
        deck.set_pitch_cc(64);
        assert!(deck.pitch.abs() < 0.002);
        deck.file_bpm = 140.0;
        deck.pitch = 0.08;
        assert!((deck.effective_bpm() - 151.2).abs() < 1e-4);
    }

    #[test]
    fn sync_copies_the_effective_bpm_and_aligns_to_the_next_bar() {
        let mut st = DjState::default();
        st.deck_a.file_bpm = 140.0;
        st.deck_a.pitch = 0.05; // master at 147 BPM
        st.deck_a.tick = 768 + 100; // bar 1, 100 ticks in
        st.sync_deck(DeckId::B);
        assert_eq!(st.deck_b.pending_cmds[0], DjEngineCmd::Tempo(147_000));
        assert_eq!(
            st.deck_b.pending_cmds[1],
            DjEngineCmd::SetPosition((2 * 768) as f64)
        );
        assert_eq!(st.deck_b.pitch, 0.0);
        assert!(st.deck_b.synced);
    }

    #[test]
    fn play_toggles_and_queues_the_engine_command() {
        let mut st = DjState::default();
        st.apply_action(Action::Dj {
            control: DjControl::Play(DeckId::A),
            value: 127,
        });
        assert!(st.deck_a.playing);
        assert_eq!(st.deck_a.pending_cmds, vec![DjEngineCmd::Play]);
        st.apply_action(Action::Dj {
            control: DjControl::Play(DeckId::A),
            value: 127,
        });
        assert!(!st.deck_a.playing);
        assert_eq!(st.deck_a.pending_cmds[1], DjEngineCmd::Stop);
    }

    #[test]
    fn jog_and_nudge_move_one_step_per_press() {
        let mut st = DjState::default();
        st.deck_a.tick = 768;
        st.apply_action(Action::Dj {
            control: DjControl::Jog(DeckId::A),
            value: 65,
        });
        assert_eq!(st.deck_a.tick, 768 + 32);
        st.apply_action(Action::Dj {
            control: DjControl::NudgeBack(DeckId::A),
            value: 127,
        });
        assert_eq!(st.deck_a.tick, 768);
    }

    #[test]
    fn bcd_play_cue_swap_between_models() {
        let m3000 = bcd_note_map(true);
        let m2000 = bcd_note_map(false);
        let find = |m: &[(u8, DjControl)], n: u8| m.iter().find(|(note, _)| *note == n).unwrap().1;
        assert_eq!(find(&m3000, 18), DjControl::Play(DeckId::A));
        assert_eq!(find(&m3000, 19), DjControl::Cue(DeckId::A));
        assert_eq!(find(&m2000, 18), DjControl::Cue(DeckId::A));
        assert_eq!(find(&m2000, 19), DjControl::Play(DeckId::A));
        assert_eq!(find(&m3000, 26), DjControl::Play(DeckId::B));
        assert_eq!(find(&m2000, 27), DjControl::Play(DeckId::B));
    }

    #[test]
    fn waveform_columns_follow_the_tick() {
        let mut w = Waveform::new(4);
        assert_eq!(w.col_of(0), 0);
        assert_eq!(w.col_of(4 * 768 - 1), WAVE_COLS - 1);
        w.push_peak(0.8, 0);
        w.push_peak(0.5, 0);
        assert!((w.peak(0) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn live_balance_centers_both_full_and_ends_one_silent() {
        // D-BCD-2, decided 06/12/2026: crossfader in live mode balances
        // 303-1 ↔ 303-2 (fader positions 0..999).
        assert_eq!(live_balance(0), (999, 0));
        assert_eq!(live_balance(64), (999, 999));
        assert_eq!(live_balance(127), (0, 999));
        assert_eq!(live_balance(32), (999, 499));
        assert_eq!(live_balance(96), (491, 999));
    }

    #[test]
    fn bcd_play_cue_led_ccs_are_the_same_on_both_models() {
        // The deep dive's correction (06/12/2026): PLAY 18 / CUE 17 (A),
        // PLAY 10 / CUE 9 (B) — the earlier map had them swapped.
        assert_eq!(bcd_led_cc(DjControl::Play(DeckId::A)), Some(18));
        assert_eq!(bcd_led_cc(DjControl::Cue(DeckId::A)), Some(17));
        assert_eq!(bcd_led_cc(DjControl::Play(DeckId::B)), Some(10));
        assert_eq!(bcd_led_cc(DjControl::Cue(DeckId::B)), Some(9));
        assert_eq!(bcd_led_cc(DjControl::Sync(DeckId::A)), None);
    }

    #[test]
    fn live_note_map_covers_the_buttons() {
        // 35 entries: the 37 buttons minus EXT IN A/B (29/30, no function).
        let map = bcd_live_note_map();
        assert_eq!(map.len(), 35);
        let find = |n: u8| map.iter().find(|(note, _)| *note == n).unwrap().1;
        assert_eq!(find(34), DjControl::FocusHome);
        assert_eq!(find(32), DjControl::FocusPrev);
        assert_eq!(find(33), DjControl::FocusNext);
        assert_eq!(find(35), DjControl::Focus303);
        assert_eq!(find(36), DjControl::FocusSampler);
        assert_eq!(find(28), DjControl::Key);
        assert_eq!(find(5), DjControl::Reloop(DeckId::A));
        assert_eq!(find(11), DjControl::Reloop(DeckId::B));
        assert_eq!(find(12), DjControl::KillLow(DeckId::A));
        assert_eq!(find(21), DjControl::KillMid(DeckId::B));
        assert_eq!(find(22), DjControl::KillHigh(DeckId::B));
        assert_eq!(find(15), DjControl::SetLoop(DeckId::A));
        assert_eq!(find(17), DjControl::Scratch(DeckId::A));
        assert_eq!(find(25), DjControl::Scratch(DeckId::B));
        // The shared buttons match the DJ map's notes.
        assert_eq!(find(18), DjControl::Play(DeckId::A));
        assert_eq!(find(19), DjControl::Cue(DeckId::A));
        assert_eq!(find(16), DjControl::Sync(DeckId::A));
    }

    #[test]
    fn cc_defaults_3000_adds_the_rotaries_fx_data_and_phones() {
        let map3000 = bcd_cc_defaults(true);
        let map2000 = bcd_cc_defaults(false);
        assert_eq!(map2000.len(), 7);
        assert_eq!(map3000.len(), 20);
        let find = |m: &[(u8, LearnedTarget)], cc: u8| m.iter().find(|(c, _)| *c == cc).unwrap().1;
        assert_eq!(
            find(&map3000, 3),
            LearnedTarget::Dj(DjControl::RotLow(DeckId::A))
        );
        assert_eq!(
            find(&map3000, 10),
            LearnedTarget::Dj(DjControl::RotGain(DeckId::B))
        );
        assert_eq!(find(&map3000, 13), LearnedTarget::Dj(DjControl::FxData1));
        assert_eq!(find(&map3000, 16), LearnedTarget::Dj(DjControl::FxData4));
        assert_eq!(find(&map3000, 17), LearnedTarget::Dj(DjControl::PhonesMix));
        // The shared 7 are the same on both models.
        assert_eq!(find(&map2000, 11), find(&map3000, 11));
        assert_eq!(find(&map2000, 19), find(&map3000, 19));
    }

    #[test]
    fn cue_select_sets_the_pfl_and_the_focus_deck() {
        let mut st = DjState::default();
        st.apply_action(Action::Dj {
            control: DjControl::FocusSampler,
            value: 127,
        });
        assert_eq!(st.focus_deck, DeckId::B);
        assert!(st.split_cue);
        assert!(st.deck_b.cue);
        assert!(!st.deck_a.cue);
        st.apply_action(Action::Dj {
            control: DjControl::Focus303,
            value: 127,
        });
        assert_eq!(st.focus_deck, DeckId::A);
        assert!(st.deck_a.cue);
        assert!(!st.deck_b.cue);
    }

    #[test]
    fn fx_data_queues_a_device_param_on_the_focus_deck() {
        let mut st = DjState::default();
        // Focus 303-1 (default): Data 1 is Cutoff (ctrl 3), deck A.
        st.apply_action(Action::Dj {
            control: DjControl::FxData1,
            value: 100,
        });
        assert_eq!(
            st.deck_a.pending_cmds,
            vec![DjEngineCmd::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 3,
                value: 100,
            }]
        );
        // The same knob on deck B (focus deck B, focus 303-2): ctrl 3 of
        // the second 303.
        st.focus_deck = DeckId::B;
        st.focus_mut().jump_to(BcdInstrument::Tb303_2);
        st.apply_action(Action::Dj {
            control: DjControl::FxData1,
            value: 90,
        });
        assert_eq!(
            st.deck_b.pending_cmds,
            vec![DjEngineCmd::DeviceParam {
                device: Device::Tb303_2,
                ctrl: 3,
                value: 90,
            }]
        );
        // The sampler's knobs live in the live rack: nothing queues.
        st.focus_mut().jump_to(BcdInstrument::Sampler);
        st.apply_action(Action::Dj {
            control: DjControl::FxData1,
            value: 90,
        });
        assert_eq!(st.deck_b.pending_cmds.len(), 1);
    }

    #[test]
    fn note_map_for_switches_with_the_mode() {
        let mut st = DjState {
            controller: Some(DjController::Bcd3000),
            ..Default::default()
        };
        // Live mode: the live map (ACTION is note 34).
        let live = st.note_map_for();
        assert_eq!(
            live.iter().find(|(n, _)| *n == 34).unwrap().1,
            DjControl::FocusHome
        );
        // DJ mode: the DJ map (note 34 is not a DJ button).
        st.active = true;
        let dj = st.note_map_for();
        assert!(dj.iter().all(|(n, _)| *n != 34));
        assert_eq!(
            dj.iter().find(|(n, _)| *n == 18).unwrap().1,
            DjControl::Play(DeckId::A)
        );
        // No BCD3000 in live mode: nothing installed.
        st.active = false;
        st.controller = Some(DjController::Bcd2000);
        assert!(st.note_map_for().is_empty());
        st.controller = None;
        assert!(st.note_map_for().is_empty());
    }
}
