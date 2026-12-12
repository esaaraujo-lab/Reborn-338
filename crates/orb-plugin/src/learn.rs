//! MIDI Learn (`docs/plugin.md` section 8.2): right-click a knob,
//! choose Learn, move a controller — that CC then drives the knob.
//!
//! A binding is an exact (channel, CC) pair and the parameter's stable
//! id, saved in the plugin state (`learn`). The exact channel is the
//! design: the same CC on a section channel keeps its section meaning
//! (the Standard Mapping aliases), and a learned binding wins over the
//! aliases on its own channel, as the standalone's learned map does.
//! One CC drives one parameter and one parameter takes one CC: a new
//! learn replaces either side's old binding.
//!
//! The editor and the process side share the map through [`Learn`]:
//! fixed slots of packed atomics, so the audio thread reads the whole
//! map without a lock or an allocation. Arming is one atomic; the
//! process side captures the next CC it sees, writes the binding into
//! a slot, disarms and publishes the capture, and the editor persists
//! the slots into the state and says what was learned.
//!
//! A learned knob takes over softly (pick-up): the CC must cross the
//! knob's current value before it moves it, so grabbing a fader that
//! sits elsewhere never jumps. The value is smoothed over ~5 ms
//! against zipper noise ([`Pickup`]). The host's automation lane is
//! not written (as with the Standard Mapping knobs): the knob moves,
//! the panel follows, and the last writer — automation or CC — wins.

use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::params::{self, SPECS};

/// The most bindings one instance holds.
pub const MAX_BINDINGS: usize = 64;

/// One learned binding, as saved in the state: the CC's channel
/// (0-based) and number, and the parameter's stable id
/// (`params::id`), so the map survives parameter additions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub channel: u8,
    pub cc: u8,
    pub param: String,
}

/// The shared learn state: the map as packed slots plus the armed
/// parameter and the last capture.
#[derive(Debug)]
pub struct Learn {
    /// Packed bindings: bit 63 valid, bits 32.. channel, bits 16..
    /// CC, bits 0.. the parameter's index in `SPECS`.
    slots: [AtomicU64; MAX_BINDINGS],
    /// The parameter index a learn is armed for, -1 when disarmed.
    armed: AtomicI32,
    /// The last capture, packed: sequence (bits 32..), channel, CC,
    /// parameter index; 0 before any capture.
    captured: AtomicU64,
}

fn pack(channel: u8, cc: u8, param: usize) -> u64 {
    (1u64 << 63) | (u64::from(channel) << 32) | (u64::from(cc) << 16) | param as u64
}

fn unpack(v: u64) -> Option<(u8, u8, usize)> {
    if v >> 63 == 0 {
        return None;
    }
    Some(((v >> 32) as u8, (v >> 16) as u8, (v & 0xffff) as usize))
}

impl Default for Learn {
    fn default() -> Learn {
        Learn {
            slots: std::array::from_fn(|_| AtomicU64::new(0)),
            armed: AtomicI32::new(-1),
            captured: AtomicU64::new(0),
        }
    }
}

impl Learn {
    /// Loads the saved map (a binding whose parameter id no longer
    /// exists is dropped, never guessed).
    pub fn load(&self, bindings: &[Binding]) {
        for slot in &self.slots {
            slot.store(0, Ordering::Relaxed);
        }
        let mut at = 0;
        for b in bindings {
            if at >= MAX_BINDINGS || b.channel > 15 || b.cc > 127 {
                continue;
            }
            let Some(param) = SPECS.iter().position(|s| params::id(s.target) == b.param) else {
                continue;
            };
            if self.slot_of(b.channel, b.cc).is_some() || self.param_slot(param).is_some() {
                continue;
            }
            self.slots[at].store(pack(b.channel, b.cc, param), Ordering::Relaxed);
            at += 1;
        }
    }

    /// The map as bindings, for the state.
    pub fn bindings(&self) -> Vec<Binding> {
        let mut out = Vec::new();
        for slot in &self.slots {
            if let Some((channel, cc, param)) = unpack(slot.load(Ordering::Relaxed))
                && let Some(spec) = SPECS.get(param)
            {
                out.push(Binding {
                    channel,
                    cc,
                    param: params::id(spec.target),
                });
            }
        }
        out
    }

    /// The slot holding (channel, CC), if any.
    fn slot_of(&self, channel: u8, cc: u8) -> Option<usize> {
        self.slots.iter().position(|s| {
            matches!(unpack(s.load(Ordering::Relaxed)), Some((c, n, _)) if c == channel && n == cc)
        })
    }

    /// The slot holding a parameter's binding, if any.
    fn param_slot(&self, param: usize) -> Option<usize> {
        self.slots.iter().position(
            |s| matches!(unpack(s.load(Ordering::Relaxed)), Some((_, _, p)) if p == param),
        )
    }

    /// What a parameter is bound to, for the panel's menu.
    pub fn bound(&self, param: usize) -> Option<(u8, u8)> {
        let at = self.param_slot(param)?;
        unpack(self.slots[at].load(Ordering::Relaxed)).map(|(c, n, _)| (c, n))
    }

    /// Arms a learn for a parameter (the panel's right-click menu);
    /// the next CC the process side sees is captured for it.
    pub fn arm(&self, param: usize) {
        self.armed.store(param as i32, Ordering::Relaxed);
    }

    /// Disarms without capturing.
    pub fn disarm(&self) {
        self.armed.store(-1, Ordering::Relaxed);
    }

    /// The armed parameter, if any.
    pub fn armed(&self) -> Option<usize> {
        let v = self.armed.load(Ordering::Relaxed);
        (v >= 0).then_some(v as usize)
    }

    /// Removes a parameter's binding.
    pub fn clear(&self, param: usize) {
        if let Some(at) = self.param_slot(param) {
            self.slots[at].store(0, Ordering::Relaxed);
        }
    }

    /// Removes every binding.
    pub fn clear_all(&self) {
        for slot in &self.slots {
            slot.store(0, Ordering::Relaxed);
        }
    }

    /// The process side's read of the map, one block's worth: the
    /// valid bindings as (channel, CC, parameter index).
    pub fn read(&self, out: &mut [Option<(u8, u8, usize)>; MAX_BINDINGS]) {
        for (dst, slot) in out.iter_mut().zip(&self.slots) {
            *dst = unpack(slot.load(Ordering::Relaxed));
        }
    }

    /// The process side captures a CC for the armed parameter:
    /// replaces the binding of the same (channel, CC) or of the same
    /// parameter, else takes a free slot (a full map replaces the
    /// armed parameter's own or refuses). Disarms and publishes the
    /// capture either way, so the panel can say what happened. True
    /// when the CC was consumed by the learn.
    pub fn capture(&self, channel: u8, cc: u8) -> bool {
        let Some(param) = self.armed() else {
            return false;
        };
        self.disarm();
        let at = self
            .slot_of(channel, cc)
            .or_else(|| self.param_slot(param))
            .or_else(|| {
                self.slots
                    .iter()
                    .position(|s| s.load(Ordering::Relaxed) == 0)
            });
        if let Some(at) = at {
            self.slots[at].store(pack(channel, cc, param), Ordering::Relaxed);
        }
        let seq = (self.captured.load(Ordering::Relaxed) >> 32) + 1;
        self.captured.store(
            (seq << 32) | (u64::from(channel) << 24) | (u64::from(cc) << 16) | param as u64,
            Ordering::Relaxed,
        );
        true
    }

    /// The last capture as (sequence, channel, CC, parameter index);
    /// the editor watches the sequence to persist and report.
    pub fn captured(&self) -> Option<(u64, u8, u8, usize)> {
        let v = self.captured.load(Ordering::Relaxed);
        let seq = v >> 32;
        (seq > 0).then_some((seq, (v >> 24) as u8, (v >> 16) as u8, (v & 0xffff) as usize))
    }
}

/// One binding's soft takeover and smoothing on the process side.
///
/// The CC's value is the target; the knob's smoothed value chases it
/// with a ~5 ms time constant, one 64-frame block at a time. Before
/// the pick-up the target is ignored: the CC must reach or cross the
/// knob's current value (within one CC step) before it drives it, so
/// a controller that starts elsewhere never jumps the knob. Once
/// picked up, it stays picked up until the binding changes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pickup {
    picked_up: bool,
    last_cc: Option<u8>,
    /// The smoothed value, normalized 0..1 over the parameter's range.
    value: f32,
    /// The target, normalized; `None` before the first CC.
    target: Option<f32>,
}

impl Pickup {
    /// A CC arrives: `current` is the knob's value now, normalized
    /// 0..1 over its range.
    pub fn cc(&mut self, cc: u8, current: f32) {
        let t = f32::from(cc) / 127.0;
        if !self.picked_up {
            let crossed = match self.last_cc {
                Some(last) => {
                    let l = f32::from(last) / 127.0;
                    (l <= current && t >= current) || (l >= current && t <= current)
                }
                None => false,
            };
            if crossed || (t - current).abs() <= 1.0 / 127.0 {
                self.picked_up = true;
                self.value = current;
            }
        }
        self.last_cc = Some(cc);
        if self.picked_up {
            self.target = Some(t);
        }
    }

    /// One 64-frame block passes: the smoothed value moves toward the
    /// target. True (with the value) while it is still moving.
    pub fn block(&mut self) -> Option<f32> {
        let target = self.target?;
        // 1 - exp(-64 / (44100 * 0.005)), a ~5 ms time constant
        const ALPHA: f32 = 0.252_03;
        let next = self.value + (target - self.value) * ALPHA;
        if (next - target).abs() < 0.25 / 127.0 {
            self.target = None;
            self.value = target;
            return Some(target);
        }
        self.value = next;
        Some(next)
    }

    /// Whether the CC has picked the knob up.
    pub fn picked_up(&self) -> bool {
        self.picked_up
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(channel: u8, cc: u8, param: usize) -> Binding {
        Binding {
            channel,
            cc,
            param: params::id(SPECS[param].target),
        }
    }

    #[test]
    fn the_map_round_trips_and_drops_unknown_ids() {
        let learn = Learn::default();
        learn.load(&[
            binding(15, 20, 10),
            binding(0, 74, 11),
            Binding {
                channel: 0,
                cc: 1,
                param: "nope".into(),
            },
            binding(15, 20, 12), // same CC twice: the first wins
        ]);
        assert_eq!(
            learn.bindings(),
            vec![binding(15, 20, 10), binding(0, 74, 11)]
        );
        assert_eq!(learn.bound(10), Some((15, 20)));
        learn.clear(10);
        assert_eq!(learn.bound(10), None);
        learn.clear_all();
        assert!(learn.bindings().is_empty());
    }

    #[test]
    fn a_capture_replaces_either_side_and_disarms() {
        let learn = Learn::default();
        learn.load(&[binding(15, 20, 10), binding(15, 21, 11)]);
        learn.arm(11);
        assert!(learn.capture(15, 20));
        assert_eq!(learn.armed(), None);
        // CC 20 moved to parameter 11; parameter 10 lost its binding
        assert_eq!(learn.bound(11), Some((15, 20)));
        assert_eq!(learn.bound(10), None);
        assert_eq!(learn.captured().map(|c| c.0), Some(1));
        assert!(!learn.capture(15, 22)); // not armed: not consumed
        learn.arm(12);
        assert!(learn.capture(0, 74));
        assert_eq!(learn.bound(12), Some((0, 74)));
        assert_eq!(learn.captured().map(|c| c.0), Some(2));
    }

    #[test]
    fn pickup_waits_for_the_crossing_then_smooths() {
        let mut p = Pickup::default();
        // the knob sits at 0.5, the fader starts at 0 and rises
        p.cc(0, 0.5);
        assert!(!p.picked_up());
        assert_eq!(p.block(), None);
        p.cc(32, 0.5);
        assert!(!p.picked_up());
        p.cc(64, 0.5); // crosses (within a step of) 0.5
        assert!(p.picked_up());
        // now drive it to the top: the value chases, never jumps
        p.cc(127, 0.5);
        let first = p.block().unwrap();
        assert!(first > 0.5 && first < 0.7, "{first}");
        let mut last = first;
        while let Some(v) = p.block() {
            assert!(v >= last);
            last = v;
        }
        assert_eq!(last, 1.0);
    }

    #[test]
    fn pickup_from_above_and_at_rest() {
        let mut p = Pickup::default();
        p.cc(127, 0.25);
        assert!(!p.picked_up());
        p.cc(32, 0.25); // 32/127 is within a step of 0.25
        assert!(p.picked_up());
        // a fader already at the knob picks up at once
        let mut q = Pickup::default();
        q.cc(64, 64.0 / 127.0);
        assert!(q.picked_up());
    }
}
