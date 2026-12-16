//! The two Live PA instances and their sync model.
//!
//! Each side is a complete Reborn instance (A left, B right) — not a DJ
//! deck: no EQ, no cue, no pitch fader, no waveform. One instance is the
//! master (its tempo owns the clock); the other is the slave and follows
//! at a preserved ratio (0.5 / 1 / 2, so a 140 track locks to a 70 one
//! without either changing speed class). Only the slave is ever synced:
//! choosing a new master clears the old arrangement in the same step, so
//! the two can never both be synced and compound each other's tempo.
//!
//! Phase is measured modulo one bar (768 ticks), normalized by the
//! ratio. Entry and exit are quantized to the other instance's next bar
//! (see `performance`); the phase error here is the safety net and the
//! synced LED's truth, not a button.

use orb_engine::song::{Song, TICKS_PER_BAR};

/// Which instance: A (left) or B (right).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstanceId {
    A,
    B,
}

impl InstanceId {
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }
    pub fn from_index(i: usize) -> Self {
        if i == 0 { Self::A } else { Self::B }
    }
}

/// Ticks per beat (768 per bar).
pub const TICKS_PER_BEAT: u32 = TICKS_PER_BAR / 4;

/// One instance's transport state (the rack itself lives in
/// `performance::Instance`).
#[derive(Clone, Debug)]
pub struct InstanceState {
    pub id: InstanceId,
    pub title: Option<String>,
    /// The song's own BPM. The slave keeps its file BPM: the sync ratio
    /// is applied on top, never written over it.
    pub file_bpm: f32,
    pub total_bars: u32,
    /// A deliberate offset on the locked tempo, preserved by the follow.
    pub pitch: f32,
    pub playing: bool,
    pub tick: u32,
    pub meter: f32,
    /// The instance volume 0..=1 (its side's slider / Learn / BCD).
    pub gain: f32,
    pub catalog_path: Option<String>,
}

impl InstanceState {
    pub fn empty(id: InstanceId) -> Self {
        Self {
            id,
            title: None,
            file_bpm: 0.0,
            total_bars: 0,
            pitch: 0.0,
            playing: false,
            tick: 0,
            meter: 0.0,
            gain: 1.0,
            catalog_path: None,
        }
    }
    pub fn loaded(id: InstanceId, song: &Song, title: String) -> Self {
        Self {
            title: Some(title),
            file_bpm: song.globals.tempo as f32 / 1000.0,
            total_bars: total_bars(&song.tracks, song.globals.loop_end),
            ..Self::empty(id)
        }
    }
    pub fn is_loaded(&self) -> bool {
        self.title.is_some()
    }
    pub fn bar(&self) -> (u32, u32) {
        (self.tick / TICKS_PER_BAR + 1, self.total_bars.max(1))
    }
    pub fn times(&self, bpm: f32) -> (String, String) {
        let secs = |tick: u32| -> String {
            let s = (tick as f32 * 60.0 / (TICKS_PER_BEAT as f32 * bpm.max(1.0))).max(0.0);
            format!("{:02}:{:02}", (s / 60.0) as u32, (s % 60.0) as u32)
        };
        let total = self.total_bars.saturating_mul(TICKS_PER_BAR);
        (secs(self.tick), secs(total.saturating_sub(self.tick)))
    }
}

/// Total bars of the content.
pub fn total_bars(tracks: &[Vec<orb_engine::song::TrackEvent>; 9], loop_end: u32) -> u32 {
    let mut end = 0u32;
    let mut any = false;
    for t in tracks.iter() {
        for e in t.iter() {
            end = end.max(e.tick + TICKS_PER_BAR);
            any = true;
        }
    }
    if !any {
        return 0;
    }
    end.max(loop_end).div_ceil(TICKS_PER_BAR)
}

/// The ratio (0.5 / 1 / 2) that brings `slave_bpm` closest to master.
pub fn ratio_for(master_bpm: f32, slave_bpm: f32) -> f32 {
    if master_bpm <= 0.0 || slave_bpm <= 0.0 {
        return 1.0;
    }
    let mut best = 1.0f32;
    let mut best_err = f32::MAX;
    for r in [0.5f32, 1.0, 2.0] {
        let err = (master_bpm * r / slave_bpm).ln().abs();
        if err < best_err {
            best_err = err;
            best = r;
        }
    }
    best
}

/// Signed phase error in master ticks, modulo one bar, -384..=384.
pub fn phase_error(master_tick: u32, slave_tick: u32, ratio: f32) -> i32 {
    let bar = TICKS_PER_BAR as f64;
    let master_phase = f64::from(master_tick % TICKS_PER_BAR);
    let slave_phase = (f64::from(slave_tick) / f64::from(ratio.max(0.01))) % bar;
    let mut err = master_phase - slave_phase;
    if err > bar / 2.0 {
        err -= bar;
    } else if err < -bar / 2.0 {
        err += bar;
    }
    err.round() as i32
}

/// The slave tick that aligns its phase to the master's.
pub fn aligned_slave_tick(master_tick: u32, slave_tick: u32, ratio: f32) -> u32 {
    let err = phase_error(master_tick, slave_tick, ratio) as f64;
    let mut moved = f64::from(slave_tick) + err * f64::from(ratio);
    if moved < 0.0 {
        moved += f64::from(TICKS_PER_BAR) * f64::from(ratio);
    }
    moved.max(0.0).round() as u32
}

/// The two instances, the master and the shared gains.
#[derive(Clone, Debug)]
pub struct LivePaState {
    pub a: InstanceState,
    pub b: InstanceState,
    /// Single source of truth: only the other instance can be synced.
    pub master: InstanceId,
    pub ratio: f32,
    pub master_gain: f32,
    /// The one Master Rack preset on the sum: 0 off, 1..=7 factory.
    pub rack_preset: u8,
}

impl Default for LivePaState {
    fn default() -> Self {
        Self {
            a: InstanceState::empty(InstanceId::A),
            b: InstanceState::empty(InstanceId::B),
            master: InstanceId::A,
            ratio: 1.0,
            master_gain: 1.0,
            rack_preset: 0,
        }
    }
}

impl LivePaState {
    pub fn instance(&self, id: InstanceId) -> &InstanceState {
        match id {
            InstanceId::A => &self.a,
            InstanceId::B => &self.b,
        }
    }
    pub fn instance_mut(&mut self, id: InstanceId) -> &mut InstanceState {
        match id {
            InstanceId::A => &mut self.a,
            InstanceId::B => &mut self.b,
        }
    }
    pub fn slave(&self) -> InstanceId {
        self.master.other()
    }
    pub fn is_synced(&self, id: InstanceId) -> bool {
        id != self.master && self.instance(self.master).is_loaded() && self.instance(id).is_loaded()
    }
    pub fn effective_bpm(&self, id: InstanceId) -> f32 {
        let inst = self.instance(id);
        if !inst.is_loaded() {
            return 0.0;
        }
        if self.is_synced(id) {
            let master = self.instance(self.master);
            master.file_bpm * (1.0 + master.pitch) * self.ratio * (1.0 + inst.pitch)
        } else {
            inst.file_bpm * (1.0 + inst.pitch)
        }
    }
    pub fn relock(&mut self) {
        let master_bpm = self.instance(self.master).file_bpm;
        let slave_bpm = self.instance(self.slave()).file_bpm;
        if master_bpm > 0.0 && slave_bpm > 0.0 {
            self.ratio = ratio_for(master_bpm, slave_bpm);
        }
    }
    pub fn set_master(&mut self, id: InstanceId) {
        if id == self.master {
            return;
        }
        let slave_effective = self.effective_bpm(id.other());
        self.master = id;
        let master_bpm = self.instance(id).file_bpm;
        if master_bpm > 0.0 && slave_effective > 0.0 {
            self.ratio = ratio_for(master_bpm, slave_effective);
        } else {
            self.relock();
        }
    }
    pub fn phase_error(&self) -> i32 {
        phase_error(
            self.instance(self.master).tick,
            self.instance(self.slave()).tick,
            self.ratio,
        )
    }
    pub fn phase_locked(&self) -> bool {
        self.instance(self.master).playing
            && self.instance(self.slave()).playing
            && self.phase_error().abs() <= 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded_pair(master_bpm: f32, slave_bpm: f32) -> LivePaState {
        let mut st = LivePaState::default();
        st.a.title = Some("A".into());
        st.a.file_bpm = master_bpm;
        st.b.title = Some("B".into());
        st.b.file_bpm = slave_bpm;
        st.relock();
        st
    }

    #[test]
    fn ratio_understands_double_and_half() {
        assert_eq!(ratio_for(140.0, 70.0), 0.5);
        assert_eq!(ratio_for(70.0, 140.0), 2.0);
        assert_eq!(ratio_for(128.0, 130.0), 1.0);
        assert_eq!(ratio_for(0.0, 120.0), 1.0);
    }

    #[test]
    fn follow_preserves_ratio_and_pitch_over_many_frames() {
        let mut st = loaded_pair(140.0, 70.0);
        st.b.pitch = 0.02;
        for frame in 0..100 {
            st.a.file_bpm = 140.0 + frame as f32 * 0.1;
            let want = st.a.file_bpm * 0.5 * 1.02;
            assert!((st.effective_bpm(InstanceId::B) - want).abs() < 0.001);
            assert_eq!(st.ratio, 0.5);
            assert_eq!(st.b.file_bpm, 70.0);
        }
    }

    #[test]
    fn both_synced_is_impossible() {
        let mut st = loaded_pair(140.0, 70.0);
        assert!(!st.is_synced(InstanceId::A));
        assert!(st.is_synced(InstanceId::B));
        st.set_master(InstanceId::B);
        assert!(st.is_synced(InstanceId::A));
        assert!(!st.is_synced(InstanceId::B));
        st.relock();
        assert!(!st.is_synced(InstanceId::B));
    }

    #[test]
    fn master_switch_does_not_jump_tempos() {
        let mut st = loaded_pair(140.0, 70.0);
        assert_eq!(st.effective_bpm(InstanceId::B), 70.0);
        st.set_master(InstanceId::B);
        assert_eq!(st.effective_bpm(InstanceId::B), 70.0);
        assert_eq!(st.effective_bpm(InstanceId::A), 140.0);
    }

    #[test]
    fn phase_error_wraps_the_bar() {
        assert_eq!(phase_error(0, 0, 1.0), 0);
        assert_eq!(phase_error(768, 0, 1.0), 0);
        assert_eq!(phase_error(760, 8, 1.0), -16);
        assert_eq!(phase_error(8, 760, 1.0), 16);
        assert_eq!(phase_error(0, 384, 0.5), 0);
        assert_eq!(phase_error(192, 384, 0.5), 192);
        assert_eq!(phase_error(0, 1536, 2.0), 0);
        assert_eq!(aligned_slave_tick(100, 90, 1.0), 100);
        assert_eq!(aligned_slave_tick(760, 8, 1.0), 760);
    }

    #[test]
    fn quantized_entry_stays_locked_for_ten_seconds() {
        let bpm = 140.0f64;
        let ticks_per_sec = bpm / 60.0 * f64::from(TICKS_PER_BEAT);
        let ratio = 0.5f64;
        let mut master = 100.0f64;
        master = (master / 768.0).ceil() * 768.0;
        let mut slave = 0.0f64;
        for _ in 0..1000 {
            master += ticks_per_sec * 0.01;
            slave += ticks_per_sec * ratio * 0.01;
            let err = phase_error(master.round() as u32, slave.round() as u32, ratio as f32);
            assert!(err.abs() <= 1, "phase error {err} at master {master}");
        }
    }
}
