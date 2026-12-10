//! The MIDI device library: known keyboards and controllers, for plug
//! and play (Elton, 10/12 12:57).
//!
//! A plugged device is identified by its port name: the registry below
//! names the devices the app knows (their port-name patterns and their
//! default map), and [`MidiIn::open_all`] records which known device
//! each open port is, so the app can say what is plugged in and pick
//! the right map without a manual MIDI Learn. A device the registry
//! does not know is not an error: it falls back to the generic path —
//! its notes play the focused instrument live (the router's live
//! notes), and any CC can still be bound by hand with MIDI Learn.
//!
//! v1 ships the two Behringers (the BCD3000 is Elton's controller, the
//! BCD2000 its sibling — the two swap PLAY/CUE); more keyboards and
//! controllers are follow-up (see `memory/state.md`).

use crate::midi::BcdModel;

/// What a known device is: a controller with a fixed map, or a
/// keyboard that plays live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    /// A controller with buttons, faders and rotaries (a fixed map).
    Controller,
    /// A keyboard: its notes play the focused instrument live.
    Keyboard,
}

/// The default map a known device gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceMap {
    /// The Behringer BCD map (`midi::bcd_action`), 3000 or 2000.
    Bcd(BcdModel),
    /// No fixed map: notes play the focused instrument live.
    GenericKeys,
}

/// A known MIDI device: its registry id, its name, the port-name
/// patterns that identify it, and its default map.
#[derive(Debug)]
pub struct MidiDevice {
    pub id: &'static str,
    pub name: &'static str,
    /// Substrings of the port name (case-insensitive) that identify it.
    pub patterns: &'static [&'static str],
    pub kind: DeviceKind,
    pub map: DeviceMap,
}

/// The known devices, in priority order (a port matching two entries
/// takes the first).
pub static DEVICES: &[MidiDevice] = &[
    MidiDevice {
        id: "bcd3000",
        name: "Behringer BCD3000",
        patterns: &["bcd3000", "bcd 3000"],
        kind: DeviceKind::Controller,
        map: DeviceMap::Bcd(BcdModel::Bcd3000),
    },
    MidiDevice {
        id: "bcd2000",
        name: "Behringer BCD2000",
        patterns: &["bcd2000", "bcd 2000"],
        kind: DeviceKind::Controller,
        map: DeviceMap::Bcd(BcdModel::Bcd2000),
    },
];

/// Identify a MIDI port by name (case-insensitive substring match
/// against the registry's patterns).
pub fn identify(port_name: &str) -> Option<&'static MidiDevice> {
    let lower = port_name.to_lowercase();
    DEVICES
        .iter()
        .find(|d| d.patterns.iter().any(|p| lower.contains(p)))
}

/// A plugged port and what the library knows about it (`None`: an
/// unknown device — the generic path).
#[derive(Clone, Debug)]
pub struct DetectedDevice {
    pub port: String,
    pub device: Option<&'static MidiDevice>,
}

/// The BCD model the detected devices imply: a BCD2000 alone switches
/// the map to the 2000; a BCD3000 wins when both are plugged; no BCD
/// keeps the default (3000).
pub fn model_for(devices: &[DetectedDevice]) -> BcdModel {
    let has = |model: BcdModel| {
        devices
            .iter()
            .any(|d| matches!(d.device.map(|m| m.map), Some(DeviceMap::Bcd(m)) if m == model))
    };
    if has(BcdModel::Bcd3000) {
        BcdModel::Bcd3000
    } else if has(BcdModel::Bcd2000) {
        BcdModel::Bcd2000
    } else {
        BcdModel::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identify_matches_the_bcd3000_by_port_name() {
        let d = identify("Behringer BCD3000").expect("the 3000 matches");
        assert_eq!(d.id, "bcd3000");
        assert_eq!(d.map, DeviceMap::Bcd(BcdModel::Bcd3000));
        assert_eq!(identify("BCD3000 MIDI 1").unwrap().id, "bcd3000");
        assert_eq!(identify("bcd 3000").unwrap().id, "bcd3000");
    }

    #[test]
    fn identify_matches_the_bcd2000() {
        let d = identify("BCD2000").expect("the 2000 matches");
        assert_eq!(d.id, "bcd2000");
        assert_eq!(d.map, DeviceMap::Bcd(BcdModel::Bcd2000));
    }

    #[test]
    fn identify_returns_none_for_an_unknown_device() {
        assert!(identify("Some Keyboard").is_none());
        assert!(identify("").is_none());
    }

    #[test]
    fn model_for_picks_the_2000_alone_and_the_3000_first() {
        let dev = |port: &str| DetectedDevice {
            port: port.into(),
            device: identify(port),
        };
        assert_eq!(model_for(&[dev("BCD2000")]), BcdModel::Bcd2000);
        assert_eq!(
            model_for(&[dev("BCD2000"), dev("BCD3000")]),
            BcdModel::Bcd3000
        );
        assert_eq!(model_for(&[dev("Some Keyboard")]), BcdModel::Bcd3000);
        assert_eq!(model_for(&[]), BcdModel::Bcd3000);
    }
}
