//! The Live PA instances: the model of two instances of the Reborn engine
//! (`DeckId::A`/`DeckId::B`), the automatic sync and the master gain. The
//! mix has no crossfader: it is the two instances' gains at a fixed
//! center, so both instances are always audible — each with its own
//! volume and 3-band EQ, and one of them cueable (split cue) for the
//! pre-listen.
//!
//! The sync understands double/half BPM (a 140 DnB track syncs to a 70
//! dubstep one). The sync is a mechanism, never a button (Elton, 09/12
//! 09:58): an instance locks to the master tempo on load and follows it;
//! there is no Sync control to press.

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

    /// The index of an instance in the `last_tempo` pair (A 0, B 1).
    pub fn index(self) -> usize {
        match self {
            DeckId::A => 0,
            DeckId::B => 1,
        }
    }
}

/// The beats in a bar (768 ticks per bar, 192 per beat).
pub const TICKS_PER_BEAT: u32 = TICKS_PER_BAR / 4;

/// One instance: its song, its state, its waveform.
#[derive(Clone, Debug)]
pub struct Deck {
    pub id: DeckId,
    pub title: Option<String>,
    /// The file's BPM (from `Globals.tempo`); the sync rewrites it to the
    /// master's tempo, so the effective tempo IS the synced tempo.
    pub file_bpm: f32,
    /// Total bars of the CONTENT (the last track event's tick).
    pub total_bars: u32,
    /// The instance's pitch: −0.08..=0.08 (±8%), the offset on top of the
    /// locked tempo while synced.
    pub pitch: f32,
    pub playing: bool,
    /// Whether the instance is synced to the other one (and follows its tempo).
    pub synced: bool,
    /// The current position in ticks.
    pub tick: u32,
    /// The output meter (0..=1) of the instance's own engine, from the last
    /// snapshot.
    pub meter: f32,
    /// The instance's mix volume, 0..=1 (the UI slider, the Learn Gain
    /// knob and the BCD VOLUME fader all drive this — the engine's own
    /// master stays untouched).
    pub gain: f32,
    /// The instance's 3-band EQ, low/mid/high as linear gains (1.0 is
    /// flat, 0.0 cuts the band, 2.0 is +6 dB).
    pub eq: [f32; 3],
    /// The overview waveform (Elton 10/12: a thin wave per instance):
    /// the pre-compute fills it at load, the live peaks fill the column
    /// the deck is playing in.
    pub wave: Waveform,
    /// The song's path in the catalog (for the song list).
    pub catalog_path: Option<String>,
}

impl Deck {
    /// An empty instance (no song loaded).
    pub fn empty(id: DeckId) -> Self {
        Self {
            id,
            title: None,
            file_bpm: 0.0,
            total_bars: 0,
            pitch: 0.0,
            playing: false,
            synced: false,
            tick: 0,
            meter: 0.0,
            gain: 1.0,
            eq: [1.0; 3],
            wave: Waveform::new(0),
            catalog_path: None,
        }
    }

    /// An instance loaded with `song` (the title is the file name the caller
    /// passes; the song itself carries no file name).
    pub fn loaded(id: DeckId, song: &Song, title: String) -> Self {
        let total_bars = total_bars(&song.tracks, song.globals.loop_end);
        Self {
            id,
            title: Some(title),
            file_bpm: song.globals.tempo as f32 / 1000.0,
            total_bars,
            pitch: 0.0,
            playing: false,
            synced: false,
            tick: 0,
            meter: 0.0,
            gain: 1.0,
            eq: [1.0; 3],
            wave: Waveform::new(total_bars),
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

    /// The bar the instance is on (1-based), and the total bars.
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
}

/// The total bars of the CONTENT: the last track event's tick plus the
/// bar its pattern plays, or the loop's end — whichever runs longer.
/// A song whose only trigger sits at tick 0 is one bar of content, not
/// zero: the last event's tick alone would say the song is empty (that
/// is what the wave test caught on the 303 diag song). A song with no
/// events at all has no content, even with a loop range (it plays
/// silence).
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

/// Quantize a tick to the nearest beat (a locate lands exactly on the beat).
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

/// The two instances and the master gain (the mix is fixed at center:
/// both instances always audible, no crossfader).
#[derive(Clone, Debug)]
pub struct LivePa {
    pub deck_a: Deck,
    pub deck_b: Deck,
    /// The master gain, 0..=1.
    pub master: f32,
    /// The cued instance (split cue: the master mono on the left, the
    /// cued instance mono on the right) — the pre-listen. `None`: no cue.
    pub cue: Option<DeckId>,
}

impl Default for LivePa {
    fn default() -> Self {
        Self {
            deck_a: Deck::empty(DeckId::A),
            deck_b: Deck::empty(DeckId::B),
            master: 1.0,
            cue: None,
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

    /// Sync `slave` to the other instance (automatic, never a button): copy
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

    /// A synced instance follows the other one (the master): its base tempo
    /// tracks the master's effective tempo, so a master tempo move — or
    /// the external MIDI clock, which owns the master tempo — moves both
    /// instances together. The pitch stays the offset on top of it.
    pub fn follow_master(&mut self) {
        if self.deck_a.synced {
            self.deck_a.file_bpm = self.deck_b.effective_bpm();
        }
        if self.deck_b.synced {
            self.deck_b.file_bpm = self.deck_a.effective_bpm();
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
