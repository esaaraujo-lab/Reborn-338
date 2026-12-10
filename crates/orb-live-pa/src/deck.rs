//! The Live PA decks: the model of two decks, the automatic sync, the
//! hotcues with quantize, and the crossfader curve (Mixxx P1, reimplemented
//! in Rust — no Mixxx code, GPL-2.0, is copied).
//!
//! The differences from the old in-app DJ view's model (`orb-ui/src/dj.rs`,
//! discarded with the view): the sync understands double/half BPM (a 140
//! DnB track syncs to a 70 dubstep one), the hotcues and the intro/outro
//! are here, and the loudness trim is here. The sync is a mechanism, never
//! a button (Elton, 09/12 09:58): a deck locks to the master tempo on load
//! and follows it; there is no Sync control to press.

use orb_engine::song::{Song, TICKS_PER_BAR};

use crate::wave::Waveform;

/// A deck: A or B.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckId {
    A,
    B,
}

impl DeckId {
    pub fn other(self) -> DeckId {
        match self {
            DeckId::A => DeckId::B,
            DeckId::B => DeckId::A,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DeckId::A => "A",
            DeckId::B => "B",
        }
    }
}

/// The beats in a bar (768 ticks per bar, 192 per beat).
pub const TICKS_PER_BEAT: u32 = TICKS_PER_BAR / 4;

/// The hotcues of a deck (Mixxx P1): four marked points, each a tick.
/// `None` is an unset hotcue.
pub type Hotcues = [Option<u32>; 4];

/// One deck: its song, its state, its waveform.
#[derive(Clone, Debug)]
pub struct Deck {
    pub id: DeckId,
    pub title: Option<String>,
    /// The file's BPM (from `Globals.tempo`); the sync rewrites it to the
    /// master's tempo, so the effective tempo IS the synced tempo.
    pub file_bpm: f32,
    /// Total bars of the CONTENT (the last track event's tick).
    pub total_bars: u32,
    /// The deck's pitch: −0.08..=0.08 (±8%), the offset on top of the
    /// locked tempo while synced.
    pub pitch: f32,
    /// The deck's gain before the crossfader, 0..=1.
    pub gain: f32,
    /// The loudness trim (Mixxx P1, ReplayGain): the factor that brings
    /// this song to the app's reference loudness, from the pre-compute's
    /// peak/RMS. 1.0 when the song has no measured loudness yet.
    pub trim: f32,
    pub playing: bool,
    pub cue: bool,
    /// Whether the deck is synced to the other one (and follows its tempo).
    pub synced: bool,
    /// The current position in ticks.
    pub tick: u32,
    /// The output meter (0..=1) of the deck's own engine, from the last
    /// snapshot (Mixxx P1: the level meters, green/amber/red, no clip).
    pub meter: f32,
    /// The waveform peaks (the whole Wave, pre-computed at load).
    pub wave: Waveform,
    /// The hotcues (Mixxx P1).
    pub hotcues: Hotcues,
    /// The intro's end tick and the outro's start tick (Mixxx P2, intro/
    /// outro cues): the first/last sound above −60 dBFS in the render.
    /// `None` until the pre-compute measures them.
    pub intro_end: Option<u32>,
    pub outro_start: Option<u32>,
    /// The song's path in the catalog (for the library and the radio).
    pub catalog_path: Option<String>,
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
            trim: 1.0,
            playing: false,
            cue: false,
            synced: false,
            tick: 0,
            meter: 0.0,
            wave: Waveform::new(0),
            hotcues: [None; 4],
            intro_end: None,
            outro_start: None,
            catalog_path: None,
        }
    }

    /// A deck loaded with `song` (the title is the file name the caller
    /// passes; the song itself carries no file name).
    pub fn loaded(id: DeckId, song: &Song, title: String) -> Self {
        let total_bars = total_bars(&song.tracks, song.globals.loop_end);
        Self {
            id,
            title: Some(title),
            file_bpm: song.globals.tempo as f32 / 1000.0,
            total_bars,
            pitch: 0.0,
            gain: 1.0,
            trim: 1.0,
            playing: false,
            cue: false,
            synced: false,
            tick: 0,
            meter: 0.0,
            wave: Waveform::new(total_bars),
            hotcues: [None; 4],
            intro_end: None,
            outro_start: None,
            catalog_path: None,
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

    /// The effective gain: the fader gain times the loudness trim.
    pub fn effective_gain(&self) -> f32 {
        (self.gain * self.trim).clamp(0.0, 1.0)
    }

    /// The bar the deck is on (1-based), and the total bars.
    pub fn bar(&self) -> (u32, u32) {
        (self.tick / TICKS_PER_BAR + 1, self.total_bars.max(1))
    }

    /// The elapsed and remaining time at the effective tempo, mm:ss.
    pub fn times(&self) -> (String, String) {
        let secs = |tick: u32| -> String {
            let s = (tick as f32 * 60.0 / (TICKS_PER_BEAT as f32 * self.effective_bpm().max(1.0)))
                .max(0.0);
            format!("{:02}:{:02}", (s / 60.0) as u32, (s % 60.0) as u32)
        };
        let total = self.total_bars.saturating_mul(TICKS_PER_BAR);
        (secs(self.tick), secs(total.saturating_sub(self.tick)))
    }

    /// Set hotcue `n` (0..4) at the current position, quantized to the
    /// beat (Mixxx P1: Quantize — a cue lands exactly on the beat).
    pub fn set_hotcue(&mut self, n: usize) {
        if n < 4 {
            self.hotcues[n] = Some(quantize(self.tick));
        }
    }

    /// The tick hotcue `n` jumps to (quantized already at set time).
    pub fn hotcue_tick(&self, n: usize) -> Option<u32> {
        self.hotcues.get(n).copied().flatten()
    }
}

/// The total bars of the CONTENT: the last track event's tick plus the
/// bar its pattern plays, or the loop's end — whichever runs longer.
/// A song whose only trigger sits at tick 0 is one bar of content, not
/// zero: the last event's tick alone would say the song is empty (that
/// is what the wave test caught on the 303 diag song). A song with no
/// events at all has no content, even with a loop range (it plays
/// silence) — the pre-compute stays off and only the live peaks fill
/// the wave.
pub fn total_bars(tracks: &[Vec<orb_engine::song::TrackEvent>; 9], loop_end: u32) -> u32 {
    let mut end = 0u32;
    let mut any = false;
    for t in tracks.iter() {
        for e in t.iter() {
            // a trigger plays its pattern (one bar) from its tick
            end = end.max(e.tick + TICKS_PER_BAR);
            any = true;
        }
    }
    if !any {
        return 0;
    }
    end.max(loop_end).div_ceil(TICKS_PER_BAR)
}

/// Quantize a tick to the nearest beat (Mixxx P1: Quantize).
pub fn quantize(tick: u32) -> u32 {
    let beat = TICKS_PER_BEAT;
    ((tick + beat / 2) / beat) * beat
}

/// The sync's target: the slave copies the master's EFFECTIVE BPM and
/// aligns to the master's NEXT bar. The BPM is normalized by doubling or
/// halving (Mixxx P1: a 140 DnB track syncs to a 70 dubstep one, and a 87.5
/// track to a 175 one) — the slave takes the multiple closest to its own
/// file BPM, so the rate change stays small.
pub fn sync_target(master_tick: u32, master_bpm: f32, slave_file_bpm: f32) -> (u32, u32) {
    let mut bpm = master_bpm;
    if slave_file_bpm > 0.0 {
        // the multiple of the master's BPM closest to the slave's own
        while bpm * 2.0 <= slave_file_bpm * 1.5 {
            bpm *= 2.0;
        }
        while bpm / 2.0 >= slave_file_bpm / 1.5 && bpm / 2.0 > 0.0 {
            bpm /= 2.0;
        }
    }
    let tempo = (bpm * 1000.0).round().max(1.0) as u32;
    let next_bar = (master_tick / TICKS_PER_BAR + 1) * TICKS_PER_BAR;
    (tempo, next_bar)
}

/// The two decks, the crossfader, the master, the cue, and the radio.
#[derive(Clone, Debug)]
pub struct LivePa {
    pub deck_a: Deck,
    pub deck_b: Deck,
    /// The crossfader, 0 (all A) .. 1 (all B); 0.5 is centered.
    pub xfade: f32,
    /// The crossfader's curve (Mixxx P1): how fast the mix cuts.
    pub xfade_curve: XfadeCurve,
    /// The master gain, 0..=1.
    pub master: f32,
    /// Split cue: the cue deck in one ear, the mix in the other.
    pub split_cue: bool,
    /// The radio (continuous playback) is on.
    pub radio: bool,
}

impl Default for LivePa {
    fn default() -> Self {
        Self {
            deck_a: Deck::empty(DeckId::A),
            deck_b: Deck::empty(DeckId::B),
            xfade: 0.5,
            xfade_curve: XfadeCurve::EqualPower,
            master: 1.0,
            split_cue: false,
            radio: false,
        }
    }
}

/// The crossfader's curve (Mixxx P1): a fast cut, the equal-power default,
/// or a long smooth fade. Only the mapping — the equal-power mix itself
/// lives in `orb_player::dj::DjMix`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum XfadeCurve {
    /// A fast cut: most of the travel is at one end.
    Cut,
    /// The equal-power default.
    #[default]
    EqualPower,
    /// A long smooth fade: most of the travel mixes both decks.
    Smooth,
}

impl XfadeCurve {
    /// The crossfader position the mix sees: the curve's mapping of `x`.
    /// All three pass through (0, 0), (0.5, 0.5) and (1, 1).
    pub fn map(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            // smoothstep: flat at the ends, steep in the middle — the mix
            // switches fast around the center (a fast cut)
            XfadeCurve::Cut => x * x * (3.0 - 2.0 * x),
            XfadeCurve::EqualPower => x,
            // slow in the middle, fast at the ends — both decks stay up
            // through most of the travel (a long smooth fade)
            XfadeCurve::Smooth => {
                x + (2.0 * std::f32::consts::PI * x).sin() / (2.0 * std::f32::consts::PI)
            }
        }
    }
}

impl LivePa {
    pub fn deck(&self, id: DeckId) -> &Deck {
        match id {
            DeckId::A => &self.deck_a,
            DeckId::B => &self.deck_b,
        }
    }

    pub fn deck_mut(&mut self, id: DeckId) -> &mut Deck {
        match id {
            DeckId::A => &mut self.deck_a,
            DeckId::B => &mut self.deck_b,
        }
    }

    /// Sync `slave` to the other deck (automatic, never a button): copy
    /// the master's effective BPM (double/half normalized) and align to
    /// its next bar. The slave's base tempo becomes the master's, so the
    /// drain's effective tempo IS the synced tempo and the sync sticks;
    /// the pitch resets to 0 and stays the offset on top of it.
    pub fn sync_deck(&mut self, slave: DeckId) {
        let master = self.deck(slave.other());
        let master_bpm = master.effective_bpm();
        let master_tick = master.tick;
        let slave_bpm = self.deck(slave).file_bpm;
        let (tempo, tick) = sync_target(master_tick, master_bpm, slave_bpm);
        let deck = self.deck_mut(slave);
        deck.file_bpm = tempo as f32 / 1000.0;
        deck.pitch = 0.0;
        deck.synced = true;
        deck.tick = tick;
    }

    /// A synced deck follows the other one (the master): its base tempo
    /// tracks the master's effective tempo, so a master tempo move — or
    /// the external MIDI clock, which owns the master tempo — moves both
    /// decks together. The pitch stays the offset on top of it.
    pub fn follow_master(&mut self) {
        if self.deck_a.synced {
            self.deck_a.file_bpm = self.deck_b.effective_bpm();
        }
        if self.deck_b.synced {
            self.deck_b.file_bpm = self.deck_a.effective_bpm();
        }
    }

    /// The mix the audio callback applies: the crossfader (through its
    /// curve), the decks' effective gains, the master, the split cue.
    pub fn mix(&self) -> orb_player::dj::DjMix {
        orb_player::dj::DjMix {
            xfade: self.xfade_curve.map(self.xfade),
            gain_a: self.deck_a.effective_gain(),
            gain_b: self.deck_b.effective_gain(),
            master: self.master,
            split_cue: self.split_cue,
            cue_deck: if self.deck_a.cue {
                Some(orb_player::dj::DeckId::A)
            } else if self.deck_b.cue {
                Some(orb_player::dj::DeckId::B)
            } else {
                None
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_understands_double_and_half_bpm() {
        // a 140 DnB master, a 70 dubstep slave: the slave takes 70, not 140
        let (tempo, _) = sync_target(0, 140.0, 70.0);
        assert_eq!(tempo, 70_000);
        // the other way: a 70 master, a 140 slave: the slave takes 140
        let (tempo, _) = sync_target(0, 70.0, 140.0);
        assert_eq!(tempo, 140_000);
        // close BPMs: no doubling (128 to 130 stays 128)
        let (tempo, _) = sync_target(0, 128.0, 130.0);
        assert_eq!(tempo, 128_000);
    }

    #[test]
    fn sync_aligns_to_the_masters_next_bar() {
        let (tempo, tick) = sync_target(100, 140.0, 140.0);
        assert_eq!(tempo, 140_000);
        assert_eq!(tick, TICKS_PER_BAR);
    }

    #[test]
    fn quantize_lands_on_the_beat() {
        assert_eq!(quantize(0), 0);
        assert_eq!(quantize(100), 192);
        assert_eq!(quantize(96), 192);
        assert_eq!(quantize(95), 0);
    }

    #[test]
    fn xfade_curve_maps_the_ends_and_the_center() {
        for c in [XfadeCurve::Cut, XfadeCurve::EqualPower, XfadeCurve::Smooth] {
            assert_eq!(c.map(0.0), 0.0);
            assert_eq!(c.map(1.0), 1.0);
            assert!((c.map(0.5) - 0.5).abs() < 0.05);
        }
    }

    #[test]
    fn sync_deck_locks_the_slave_to_the_master() {
        let mut st = LivePa::default();
        st.deck_a.file_bpm = 140.0;
        st.deck_a.tick = 100;
        st.deck_b.file_bpm = 140.0;
        st.sync_deck(DeckId::B);
        assert!(st.deck_b.synced);
        assert_eq!(st.deck_b.file_bpm, 140.0);
        assert_eq!(st.deck_b.pitch, 0.0);
        assert_eq!(st.deck_b.tick, TICKS_PER_BAR);
    }

    #[test]
    fn total_bars_counts_the_triggered_pattern() {
        use orb_engine::song::TrackEvent;
        // a single trigger at tick 0 is one bar of content, not zero
        let mut tracks: [Vec<TrackEvent>; 9] = Default::default();
        tracks[1].push(TrackEvent {
            tick: 0,
            ctrl: 0,
            value: 0,
        });
        assert_eq!(total_bars(&tracks, 768), 1);
        // the loop running longer than the triggers governs
        assert_eq!(total_bars(&tracks, 768 * 4), 4);
        // no events: no content, even with a loop range
        let empty: [Vec<TrackEvent>; 9] = Default::default();
        assert_eq!(total_bars(&empty, 768), 0);
    }
}
