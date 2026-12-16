//! The compiled map: a fixed table the audio/MIDI thread applies
//! without allocating (the plugin's process side, and the same
//! table standalone/Live PA use so a map behaves identically).
//!
//! [`MapRuntime`](super::MapRuntime) is the readable reference: it
//! clones controls and allocates a `Vec` per message. A plugin
//! cannot do that in `process`. [`CompiledMap::compile`] runs on a
//! non-real-time thread (the editor, the app's UI) and produces a
//! flat entry table; [`CompiledMap::feed`] then matches one message
//! against it writing into a caller-owned buffer — no allocation,
//! no locks, no string work. Targets are resolved through the
//! canonical registry ([`super::targets`]) at compile time where
//! they do not depend on the focused instrument; a focused target
//! keeps its canonical names and resolves at apply time in the app
//! routing, which knows the focus.
//!
//! Modifier layers (the second page) are entry state here: a setter
//! entry holds/toggles a layer bit, a layered entry only acts while
//! its layer is on, and on a shared message the layered entry
//! replaces the primary one — never a double binding. Maps without
//! layers compile exactly as before.

use super::targets::{self, Resolved};
use super::{
    ActionKind, Behavior, ControllerMap, Instrument, MidiBinding, MidiMessage, Relative, Target,
};

/// The most actions one message can produce (a note range plus a
/// pad on the same note, layered variants): the caller's buffer.
pub const MAX_ACTIONS: usize = 8;

/// One compiled action: which entry fired, its resolved meaning
/// (when focus-independent) and the value. `target` is the entry's
/// canonical target for the app routing to resolve against the
/// current focus; `resolved` is precomputed when it does not
/// depend on the focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RtAction {
    pub entry: u16,
    pub kind: ActionKind,
}

impl Default for RtAction {
    fn default() -> Self {
        Self {
            entry: 0,
            kind: ActionKind::Release,
        }
    }
}

/// One row of the compiled table.
#[derive(Clone, Debug)]
struct Entry {
    binding: MidiBinding,
    behavior: Behavior,
    relative: Relative,
    takeover: bool,
    /// The modifier layer this entry lives on (bit index), if any.
    layer: Option<u8>,
    /// The layer this entry's button holds/toggles, if it is a
    /// setter (a setter has no target).
    sets_layer: Option<u8>,
    target: Option<Target>,
    /// Soft-takeover state: the software value and whether the
    /// physical control has crossed it.
    software: Option<(u8, bool)>,
    last_physical: Option<u8>,
    /// The last physical value that passed takeover (what the
    /// software should now hold, in physical scale): a refresh
    /// that finds the software elsewhere re-arms the pickup
    /// (panel edit / automation / load moved it) — unless the
    /// software is only gliding toward `sent` under the ~5 ms
    /// smoothing, which at a ~1.45 ms plugin block is legitimately
    /// far behind a fast sweep.
    sent: Option<u8>,
    /// The hull (lo, hi) of the values sent since the pickup
    /// engaged (or last settled): the software's own glide stays
    /// inside it, a panel edit outside it is not the glide.
    glide: Option<(u8, u8)>,
    /// The software value at the previous refresh, so a refresh
    /// can tell approaching `sent` (glide) from moving away
    /// from it (panel edit / automation).
    prev_software: Option<u8>,
    /// `sent` as of the previous refresh: when the knob moved
    /// since, the snapshot may still show the old glide target,
    /// so one refresh of apparent retreat is not a panel edit.
    refreshed_sent: Option<u8>,
}

/// A map compiled for the real-time thread, plus the report of what
/// did not compile into a function (the plugin lists these as
/// "sem função no plugin" instead of guessing).
#[derive(Clone)]
pub struct CompiledMap {
    id: String,
    name: String,
    entries: Vec<Entry>,
    /// Modifier layers currently held/toggled, by bit.
    layers_on: u32,
    any_channel: bool,
    /// Control ids with a target that does not resolve under the
    /// canonical registry, or with no target at all: known
    /// hardware, available for Learn.
    pub unbound: Vec<String>,
    consumed: bool,
}

impl CompiledMap {
    /// Compile a validated map. Entries whose target does not
    /// resolve under the registry are kept unbound (reported in
    /// [`CompiledMap::unbound`]) so their messages stay available
    /// for Learn instead of being silently dropped or guessed.
    pub fn compile(map: &ControllerMap) -> CompiledMap {
        let mut layers: Vec<String> = Vec::new();
        let mut layer_bit = |name: &str| -> u8 {
            match layers.iter().position(|l| l == name) {
                Some(i) => i as u8,
                None => {
                    layers.push(name.to_string());
                    (layers.len() - 1) as u8
                }
            }
        };
        let mut entries = Vec::with_capacity(map.controls.len());
        let mut unbound = Vec::new();
        for c in &map.controls {
            let target = match &c.target {
                Some(t) if targets::resolves(t) => Some(t.clone()),
                Some(_) => {
                    unbound.push(c.id.clone());
                    None
                }
                None => {
                    if c.sets_modifier.is_none() {
                        unbound.push(c.id.clone());
                    }
                    None
                }
            };
            entries.push(Entry {
                binding: c.midi,
                behavior: c.behavior,
                relative: c.relative.unwrap_or_default(),
                takeover: c.takeover,
                layer: c.modifier.as_deref().map(&mut layer_bit),
                sets_layer: c.sets_modifier.as_deref().map(&mut layer_bit),
                target,
                software: None,
                last_physical: None,
                sent: None,
                glide: None,
                prev_software: None,
                refreshed_sent: None,
            });
        }
        CompiledMap {
            id: map.id.clone(),
            name: map.name.clone(),
            entries,
            layers_on: 0,
            any_channel: map.match_.any_channel,
            unbound,
            consumed: false,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The canonical target of an entry (for the app routing).
    pub fn target(&self, entry: u16) -> Option<&Target> {
        self.entries.get(entry as usize)?.target.as_ref()
    }

    /// Resolve an entry's target against the current focus.
    pub fn resolve(&self, entry: u16, focused: Instrument) -> Option<Resolved> {
        targets::resolve(self.target(entry)?, focused)
    }

    /// Tell the table the software's current value for an entry
    /// (panel edit, automation, load): a takeover entry must cross
    /// it again before it acts.
    pub fn set_software_value(&mut self, entry: u16, value: u8) {
        if let Some(e) = self.entries.get_mut(entry as usize) {
            e.software = Some((value, false));
            e.sent = None;
            e.last_physical = None;
            e.glide = None;
            e.prev_software = Some(value);
            e.refreshed_sent = None;
        }
    }

    /// Seed every takeover entry with the software's current
    /// value (physical scale, from the app's snapshot) when a map
    /// is loaded or switched: a knob sitting elsewhere does not
    /// jump the parameter — it must cross the software value
    /// first. Entries the app cannot value stay unseeded (first
    /// move engages, as before).
    /// Re-arm pickup entries whose target follows the focus of
    /// instance `i` (0 = A, 1 = B): the next refresh seeds them
    /// from the newly focused machine, first move only positions.
    pub fn rearm_focused(&mut self, i: usize) {
        for e in &mut self.entries {
            let Some(target) = &e.target else { continue };
            let focused_target = matches!(
                target.instrument,
                None | Some(Instrument::Focused)
            );
            let instance_matches = match target.instance {
                super::Instance::A => i == 0,
                super::Instance::B => i == 1,
                _ => true,
            };
            if focused_target && instance_matches {
                e.software = None;
                e.sent = None;
                e.last_physical = None;
                e.glide = None;
                e.prev_software = None;
                e.refreshed_sent = None;
            }
        }
    }

    pub fn seed_software(&mut self, mut value_of: impl FnMut(&Target) -> Option<u8>) {
        for e in &mut self.entries {
            if !e.takeover {
                continue;
            }
            if let Some(target) = &e.target
                && let Some(value) = value_of(target)
            {
                e.software = Some((value, false));
                e.sent = None;
                e.last_physical = None;
                e.glide = None;
                e.prev_software = Some(value);
                e.refreshed_sent = None;
            }
        }
    }

    /// Refresh the software values (panel edit, automation, song
    /// load): an entry not yet picked up tracks the new software
    /// value; an engaged entry whose software moved away from
    /// what the knob last sent must catch it again. The software
    /// gliding toward `sent` under the smoothing is not a panel
    /// edit, however far behind a fast sweep it still is: it
    /// stays inside the hull of the values sent since engagement
    /// and approaches `sent` between refreshes (one refresh of
    /// apparent retreat right after the knob moved is the
    /// snapshot still showing the old glide target). Only a
    /// value outside that hull, or moving away from `sent` with
    /// the knob still, re-arms. Called per frame/block by the
    /// apps; allocates nothing.
    pub fn refresh_software(&mut self, mut value_of: impl FnMut(&Target) -> Option<u8>) {
        for e in &mut self.entries {
            if !e.takeover {
                continue;
            }
            let Some(target) = &e.target else { continue };
            let Some(value) = value_of(target) else {
                continue;
            };
            match e.software {
                None => {
                    e.software = Some((value, false));
                    e.prev_software = Some(value);
                    e.refreshed_sent = None;
                    e.glide = None;
                    e.last_physical = None;
                }
                Some((estimate, false)) => {
                    // Scaled pickup is already moving the software
                    // toward `sent`; a snapshot inside that glide
                    // (or settled on it) is our own movement, not
                    // a panel edit. Anything else is the truth and
                    // re-seeds the estimate.
                    let own_glide = e.sent.is_some_and(|sent| {
                        sent.abs_diff(value) <= 4
                            || e.glide
                                .is_some_and(|(lo, hi)| (lo..=hi).contains(&value))
                                && e.prev_software.is_some_and(|prev| {
                                    sent.abs_diff(value) <= sent.abs_diff(prev)
                                })
                    });
                    if !own_glide && value != estimate {
                        e.software = Some((value, false));
                        e.sent = None;
                        e.glide = None;
                        e.refreshed_sent = None;
                    }
                    e.prev_software = Some(value);
                }
                Some((_, true)) => {
                    let Some(sent) = e.sent else {
                        e.prev_software = Some(value);
                        continue;
                    };
                    if sent.abs_diff(value) <= 4 {
                        // Settled on the knob: the glide hull
                        // collapses, so the next move away is a
                        // panel edit again.
                        e.glide = Some((sent, sent));
                    } else {
                        let in_glide = e.glide.is_some_and(|(lo, hi)| (lo..=hi).contains(&value));
                        let approaching = e
                            .prev_software
                            .is_some_and(|prev| sent.abs_diff(value) <= sent.abs_diff(prev));
                        let knob_moved = e.refreshed_sent != Some(sent);
                        if !(in_glide && (approaching || knob_moved)) {
                            e.software = Some((value, false));
                            e.sent = None;
                            e.glide = None;
                            e.prev_software = Some(value);
                            e.refreshed_sent = None;
                            continue;
                        }
                    }
                    e.software = Some((value, true));
                    e.prev_software = Some(value);
                    e.refreshed_sent = Some(sent);
                }
            }
        }
    }

    /// The effective value a takeover knob may send. Before the
    /// physical knob reaches the software value this is a scaled
    /// pickup, not silence: each physical delta moves the software
    /// by the proportion of the remaining ranges, so a parked 303
    /// knob answers at once in the right direction, never jumps,
    /// and converges exactly when the knob crosses the software.
    fn takeover_value(entry: &mut Entry, value: u8) -> Option<u8> {
        if !entry.takeover {
            return Some(value);
        }
        match entry.software {
            None => {
                entry.software = Some((value, true));
                entry.sent = Some(value);
                entry.last_physical = Some(value);
                entry.glide = Some((value, value));
                entry.prev_software = Some(value);
                entry.refreshed_sent = Some(value);
                Some(value)
            }
            Some((software, true)) => {
                entry.software = Some((value, true));
                entry.sent = Some(value);
                entry.last_physical = Some(value);
                entry.glide = Some(match entry.glide {
                    Some((lo, hi)) => (lo.min(value), hi.max(value)),
                    None => (software.min(value), software.max(value)),
                });
                Some(value)
            }
            Some((software, false)) => {
                let crossed = value.abs_diff(software) <= 2
                    || entry
                        .last_physical
                        .is_some_and(|last| (last < software) != (value < software));
                let last = entry.last_physical.replace(value);
                if crossed {
                    entry.software = Some((value, true));
                    entry.sent = Some(value);
                    entry.glide = Some((software.min(value), software.max(value)));
                    entry.prev_software = Some(software);
                    entry.refreshed_sent = Some(value);
                    return Some(value);
                }
                let last = last?;
                let delta = i32::from(value) - i32::from(last);
                if delta == 0 {
                    return None;
                }
                let (software_room, physical_room) = if delta > 0 {
                    (127 - i32::from(software), 127 - i32::from(last))
                } else {
                    (i32::from(software), i32::from(last))
                };
                if physical_room <= 0 {
                    return None;
                }
                let moved = (delta * software_room + physical_room / 2) / physical_room;
                let effective = (i32::from(software) + moved).clamp(0, 127) as u8;
                if effective == software {
                    return None;
                }
                entry.software = Some((effective, false));
                entry.sent = Some(effective);
                entry.glide = Some(match entry.glide {
                    Some((lo, hi)) => (lo.min(effective), hi.max(effective)),
                    None => (software.min(effective), software.max(effective)),
                });
                entry.prev_software = Some(software);
                entry.refreshed_sent = Some(effective);
                Some(effective)
            }
        }
    }

    /// Apply one message, writing actions into `out` and returning
    /// how many. No allocation. A modifier setter's message is
    /// consumed (it is a page key); the return is then 0 with
    /// `consumed` set through [`CompiledMap::last_consumed`].
    /// Whether the last [`Self::feed`] claimed the message (a
    /// bound control or a modifier setter), so the app does not
    /// also run it through Learn/Standard.
    pub fn last_consumed(&self) -> bool {
        self.consumed
    }

    pub fn feed(&mut self, msg: MidiMessage, out: &mut [RtAction; MAX_ACTIONS]) -> usize {
        self.consumed = false;
        let msg = if self.any_channel {
            match msg {
                MidiMessage::ControlChange { number, value, .. } => MidiMessage::ControlChange {
                    channel: 1,
                    number,
                    value,
                },
                MidiMessage::NoteOn {
                    number, velocity, ..
                } => MidiMessage::NoteOn {
                    channel: 1,
                    number,
                    velocity,
                },
                MidiMessage::NoteOff { number, .. } => MidiMessage::NoteOff { channel: 1, number },
                MidiMessage::PitchBend { value, .. } => {
                    MidiMessage::PitchBend { channel: 1, value }
                }
            }
        } else {
            msg
        };
        // Modifier setters first.
        let press = match msg {
            MidiMessage::NoteOn { velocity, .. } => Some(velocity > 0),
            MidiMessage::NoteOff { .. } => Some(false),
            MidiMessage::ControlChange { value, .. } => Some(value >= 64),
            MidiMessage::PitchBend { .. } => None,
        };
        if let Some(press) = press {
            let mut consumed = false;
            for e in &self.entries {
                let Some(bit) = e.sets_layer else { continue };
                if !binding_matches(e.binding, msg) {
                    continue;
                }
                consumed = true;
                match e.behavior {
                    Behavior::Toggle => {
                        if press {
                            self.layers_on ^= 1 << bit;
                        }
                    }
                    _ => {
                        if press {
                            self.layers_on |= 1 << bit;
                        } else {
                            self.layers_on &= !(1 << bit);
                        }
                    }
                }
            }
            if consumed {
                self.consumed = true;
                return 0;
            }
        }
        // Collect matches; a layered entry replaces the primary
        // entry on the same message.
        let mut n = 0usize;
        let mut claimed = false;
        let mut layered_hit = false;
        for i in 0..self.entries.len() {
            if self.entries[i].layer.is_some()
                && self.entries[i].target.is_some()
                && binding_matches(self.entries[i].binding, msg)
                && self.layer_active(self.entries[i].layer)
            {
                layered_hit = true;
                break;
            }
        }
        for i in 0..self.entries.len() {
            if n >= MAX_ACTIONS {
                break;
            }
            let (is_layered, has_target) = {
                let e = &self.entries[i];
                (e.layer.is_some(), e.target.is_some())
            };
            if !has_target {
                continue;
            }
            if is_layered && !self.layer_active(self.entries[i].layer) {
                continue;
            }
            if !is_layered && layered_hit && binding_matches(self.entries[i].binding, msg) {
                continue;
            }
            let Some(kind) = entry_kind(&self.entries[i], msg) else {
                continue;
            };
            // A bound control claims its message even while the
            // pickup has not caught the software value: falling
            // through to Learn/Standard would jump the parameter
            // the pickup exists to protect.
            claimed = true;
            let kind = match kind {
                ActionKind::Absolute(value) => {
                    match Self::takeover_value(&mut self.entries[i], value) {
                        Some(effective) => ActionKind::Absolute(effective),
                        None => continue,
                    }
                }
                other => other,
            };
            out[n] = RtAction {
                entry: i as u16,
                kind,
            };
            n += 1;
        }
        self.consumed = claimed;
        n
    }

    fn layer_active(&self, layer: Option<u8>) -> bool {
        layer.is_some_and(|bit| self.layers_on & (1 << bit) != 0)
    }

    /// Whether a modifier layer bit is currently held/toggled.
    pub fn layers_on(&self) -> u32 {
        self.layers_on
    }
}

fn binding_matches(binding: MidiBinding, msg: MidiMessage) -> bool {
    match (binding, msg) {
        (
            MidiBinding::Cc { channel, number },
            MidiMessage::ControlChange {
                channel: ch,
                number: n,
                ..
            },
        ) => ch == channel && n == number,
        (
            MidiBinding::Note { channel, number },
            MidiMessage::NoteOn {
                channel: ch,
                number: n,
                ..
            }
            | MidiMessage::NoteOff {
                channel: ch,
                number: n,
            },
        ) => ch == channel && n == number,
        (
            MidiBinding::NoteRange { channel, low, high },
            MidiMessage::NoteOn {
                channel: ch,
                number: n,
                ..
            }
            | MidiMessage::NoteOff {
                channel: ch,
                number: n,
            },
        ) => ch == channel && (low..=high).contains(&n),
        (MidiBinding::PitchBend { channel }, MidiMessage::PitchBend { channel: ch, .. }) => {
            ch == channel
        }
        _ => false,
    }
}

fn entry_kind(entry: &Entry, msg: MidiMessage) -> Option<ActionKind> {
    Some(match (entry.binding, msg) {
        (
            MidiBinding::Cc { channel, number },
            MidiMessage::ControlChange {
                channel: ch,
                number: n,
                value,
            },
        ) if ch == channel && n == number => match entry.behavior {
            Behavior::Relative => {
                let step = super::decode_relative(entry.relative, value);
                if step == 0 {
                    return None;
                }
                ActionKind::Relative(step)
            }
            Behavior::Momentary | Behavior::Toggle => {
                if value >= 64 {
                    ActionKind::Press(value)
                } else {
                    ActionKind::Release
                }
            }
            Behavior::Absolute => ActionKind::Absolute(value),
        },
        (
            MidiBinding::Note { channel, number },
            MidiMessage::NoteOn {
                channel: ch,
                number: n,
                velocity,
            },
        ) if ch == channel && n == number => {
            if velocity == 0 {
                ActionKind::Release
            } else {
                ActionKind::Press(velocity)
            }
        }
        (
            MidiBinding::Note { channel, number },
            MidiMessage::NoteOff {
                channel: ch,
                number: n,
            },
        ) if ch == channel && n == number => ActionKind::Release,
        (
            MidiBinding::NoteRange { channel, low, high },
            MidiMessage::NoteOn {
                channel: ch,
                number: n,
                velocity,
            },
        ) if ch == channel && (low..=high).contains(&n) => {
            ActionKind::LiveNote { note: n, velocity }
        }
        (
            MidiBinding::NoteRange { channel, low, high },
            MidiMessage::NoteOff {
                channel: ch,
                number: n,
            },
        ) if ch == channel && (low..=high).contains(&n) => ActionKind::LiveNote {
            note: n,
            velocity: 0,
        },
        (MidiBinding::PitchBend { channel }, MidiMessage::PitchBend { channel: ch, value })
            if ch == channel =>
        {
            ActionKind::Absolute((value >> 7) as u8)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ControllerMap;

    const MAP: &str = r#"{
        "format": "reborn-controller-map", "version": 1,
        "id": "test-pad", "name": "Test Pad", "manufacturer": "Test",
        "model": "Pad", "kind": "controller",
        "match": {"port_patterns": ["test pad"], "any_channel": true},
        "source": {"name": "test", "url": "https://example.invalid",
                   "license": "GPL-3.0-only", "credit": "test",
                   "confidence": "unverified"},
        "controls": [
            {"id": "cutoff", "label": "CUTOFF", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 74},
             "takeover": true,
             "target": {"function": "instrument.param", "instance": "a",
                        "instrument": "focused", "param": "high"}},
            {"id": "page2_key", "label": "KEY", "type": "button",
             "midi": {"type": "note", "channel": 1, "number": 28},
             "behavior": "momentary", "sets_modifier": "page2"},
            {"id": "shuffle_p2", "label": "SHUFFLE", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 74},
             "modifier": "page2",
             "target": {"function": "shuffle", "instance": "a"}},
            {"id": "mystery", "label": "?", "type": "knob",
             "midi": {"type": "cc", "channel": 1, "number": 99},
             "target": {"function": "instrument.param",
                        "instrument": "303-1", "param": "wobble"}}
        ]
    }"#;

    #[test]
    fn compiled_table_applies_without_the_runtime() {
        let map = ControllerMap::from_json(MAP).unwrap();
        let mut rt = CompiledMap::compile(&map);
        assert_eq!(rt.unbound, vec!["mystery".to_string()]);
        let mut out = [RtAction {
            entry: 0,
            kind: ActionKind::Release,
        }; MAX_ACTIONS];
        let cc = |value| MidiMessage::ControlChange {
            channel: 7,
            number: 74,
            value,
        };
        // Any channel, primary page: cutoff of the focused 303.
        let n = rt.feed(cc(90), &mut out);
        assert_eq!(n, 1);
        assert_eq!(
            rt.resolve(out[0].entry, Instrument::Tb303_1),
            Some(Resolved::Param {
                instrument: Instrument::Tb303_1,
                fx: None,
                ctrl: 3,
                min: 0,
                max: 127
            })
        );
        // KEY held: the same knob is shuffle, never both.
        let n = rt.feed(
            MidiMessage::NoteOn {
                channel: 1,
                number: 28,
                velocity: 127,
            },
            &mut out,
        );
        assert_eq!(n, 0, "the setter is consumed");
        let n = rt.feed(cc(40), &mut out);
        assert_eq!(n, 1);
        assert_eq!(
            rt.resolve(out[0].entry, Instrument::Tb303_1),
            Some(Resolved::Shuffle)
        );
        // Released: back to cutoff; takeover re-armed by the panel
        // waits for the crossing, including a jump over it.
        rt.feed(
            MidiMessage::NoteOff {
                channel: 1,
                number: 28,
            },
            &mut out,
        );
        rt.set_software_value(0, 64);
        assert_eq!(rt.feed(cc(10), &mut out), 0, "first position only");
        assert_eq!(rt.feed(cc(90), &mut out), 1, "jump over engages");
    }

    #[test]
    fn scaled_pickup_moves_without_jumping_and_rearms_on_panel_edit() {
        let map = ControllerMap::from_json(MAP).unwrap();
        let mut rt = CompiledMap::compile(&map);
        let mut out = [RtAction::default(); MAX_ACTIONS];
        let cc = |value| MidiMessage::ControlChange {
            channel: 1,
            number: 74,
            value,
        };
        // Map loaded with the software cutoff at 64, knob parked
        // at 10: the first message only establishes its position;
        // moving it then moves the cutoff proportionally from 64,
        // never jumping to the physical 30.
        rt.seed_software(|_| Some(64));
        assert_eq!(rt.feed(cc(10), &mut out), 0);
        assert!(rt.last_consumed(), "claimed while pickup scales");
        assert_eq!(rt.feed(cc(30), &mut out), 1);
        assert_eq!(out[0].kind, ActionKind::Absolute(75));
        assert_eq!(rt.feed(cc(63), &mut out), 1, "crossing engages");
        assert_eq!(rt.feed(cc(90), &mut out), 1, "engaged follows");
        // Panel edit moves the software to 20: refresh re-arms,
        // the knob at 90 must come back down across 20.
        rt.refresh_software(|_| Some(20));
        assert_eq!(rt.feed(cc(80), &mut out), 1, "scaled move, no jump");
        assert!(matches!(out[0].kind, ActionKind::Absolute(v) if v < 20));
        assert!(rt.last_consumed());
        assert_eq!(rt.feed(cc(21), &mut out), 1, "crossing back engages");
        // A refresh that agrees with what the knob sent (within
        // the smoothing window) never re-arms.
        rt.refresh_software(|_| Some(23));
        assert_eq!(rt.feed(cc(50), &mut out), 1);
    }

    #[test]
    fn sweep_with_refresh_per_block_never_rearms_mid_glide() {
        // The plugin path: ~1.45 ms blocks, ~5 ms smoothing, so
        // during a fast sweep the software is legitimately far
        // behind the knob at every refresh. The sweep must keep
        // acting and settle on the final value.
        let map = ControllerMap::from_json(MAP).unwrap();
        let mut rt = CompiledMap::compile(&map);
        let mut out = [RtAction::default(); MAX_ACTIONS];
        let cc = |value| MidiMessage::ControlChange {
            channel: 1,
            number: 74,
            value,
        };
        rt.seed_software(|_| Some(64));
        assert_eq!(rt.feed(cc(63), &mut out), 1, "crossing engages");
        // (knob, software still gliding toward it at refresh)
        for (knob, software) in [(90, 70), (100, 85), (110, 98), (127, 115)] {
            assert_eq!(rt.feed(cc(knob), &mut out), 1, "sweep acts at {knob}");
            rt.refresh_software(|_| Some(software));
        }
        rt.refresh_software(|_| Some(124));
        rt.refresh_software(|_| Some(127));
        assert_eq!(rt.feed(cc(127), &mut out), 1, "settled on the final value");
        // Reversal: the snapshot may still show the old glide for
        // one refresh after the knob turns back.
        assert_eq!(rt.feed(cc(30), &mut out), 1);
        rt.refresh_software(|_| Some(120));
        assert_eq!(rt.feed(cc(28), &mut out), 1, "reversal keeps acting");
        rt.refresh_software(|_| Some(60));
        rt.refresh_software(|_| Some(28));
        assert_eq!(rt.feed(cc(28), &mut out), 1);
    }

    #[test]
    fn panel_edit_away_during_glide_still_rearms() {
        let map = ControllerMap::from_json(MAP).unwrap();
        let mut rt = CompiledMap::compile(&map);
        let mut out = [RtAction::default(); MAX_ACTIONS];
        let cc = |value| MidiMessage::ControlChange {
            channel: 1,
            number: 74,
            value,
        };
        rt.seed_software(|_| Some(64));
        assert_eq!(rt.feed(cc(63), &mut out), 1);
        assert_eq!(rt.feed(cc(100), &mut out), 1);
        rt.refresh_software(|_| Some(85)); // own glide, approaching
        // Panel edit pulls the software away with the knob still:
        // inside the glide hull, but moving away from `sent`.
        rt.refresh_software(|_| Some(60));
        assert_eq!(rt.feed(cc(95), &mut out), 1, "scaled after panel edit");
        assert!(matches!(out[0].kind, ActionKind::Absolute(v) if v < 60));
        assert!(rt.last_consumed());
        assert_eq!(rt.feed(cc(61), &mut out), 1, "crossing back engages");
        // Automation overshooting past the knob is outside the
        // hull and re-arms too.
        assert_eq!(rt.feed(cc(90), &mut out), 1);
        rt.refresh_software(|_| Some(75)); // glide
        rt.refresh_software(|_| Some(120)); // automation past the knob
        assert_eq!(rt.feed(cc(95), &mut out), 1, "scaled after overshoot");
        assert!(matches!(out[0].kind, ActionKind::Absolute(v) if v > 120));
    }
}
