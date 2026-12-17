//! The controller library in the standalone and the Live PA
//! (Elton, 11/12 23:20): the plugged device is recognized by its
//! MIDI port name, its map is downloaded from the GitHub library
//! (hash-checked, cached for offline use) on a worker thread, and
//! its controls drive the rack(s) through the same compiled table
//! and target registry every app uses. An unknown device stays
//! generic: live notes and MIDI Learn, never an error.
//!
//! Precedence on a message the map claims: a Learn binding on
//! that source+channel+CC/note wins (the user's own bind beats
//! the library), then the map, then the rig's Standard
//! Mapping/aliases. A message the map does not claim falls
//! through untouched. Soft takeover is seeded from the snapshot
//! when the map loads and refreshed per frame, so a knob parked
//! elsewhere never jumps a parameter, and a panel edit re-arms
//! the pickup. Absolute values glide through the ~5 ms smoother,
//! ticked with the real frame dt.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use orb_controllers::compiled::CompiledMap;
use orb_controllers::targets::resolve;
use orb_controllers::{ControllerMap, MidiMessage};
use orb_player::controllers::{InstanceMaps, Routed, RoutedBuf, fx_on, software_value};
use orb_player::live::LiveInstrument;

/// Where downloaded maps are cached (shared with the plugin).
pub fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("reborn-338").join("controllers")
}

/// One instance's software state for pickup seeding/refresh.
#[derive(Clone, Copy)]
pub struct SoftwareState<'a> {
    pub snap: &'a orb_player::Snapshot,
    pub studio_params: [u8; 33],
    pub studio_level: u8,
    pub studio_pan: u8,
    pub gain: f32,
    pub focus: LiveInstrument,
}

fn instrument_of(focus: LiveInstrument) -> orb_controllers::Instrument {
    use orb_controllers::Instrument;
    match focus {
        LiveInstrument::Tb303_1 => Instrument::Tb303_1,
        LiveInstrument::Tb303_2 => Instrument::Tb303_2,
        LiveInstrument::Tr808 => Instrument::Tr808,
        LiveInstrument::Tr909 => Instrument::Tr909,
        LiveInstrument::Tr707 => Instrument::Tr707,
    }
}

/// Whether a generated/imported map belongs to this port (its
/// match patterns, case-insensitive substring, as recognition).
pub fn map_matches_port(map: &ControllerMap, port: &str) -> bool {
    let lower = port.to_lowercase();
    map.match_
        .port_patterns
        .iter()
        .any(|p| !p.is_empty() && lower.contains(&p.to_lowercase()))
}

/// One recognized device and its active map (one compiled table,
/// a routing per instance).
pub struct ActiveDevice {
    pub port: String,
    pub map_name: String,
    maps: InstanceMaps,
    seeded: bool,
}

impl ActiveDevice {
    pub fn from_map(port: String, map: &ControllerMap) -> Self {
        Self {
            port,
            map_name: map.name.clone(),
            maps: InstanceMaps::from_compiled(CompiledMap::compile(map)),
            seeded: false,
        }
    }

    /// Feed one raw message. `Some(outputs)` per instance when
    /// the map claimed it (a modifier press or a pickup still
    /// waiting claims with no output); `None` when it falls
    /// through to Learn/Standard/live notes. `learned` is the
    /// Learn override check on the parsed message
    /// (source+channel+CC/note, checked by the caller against
    /// the rig's Learn map).
    pub fn feed(
        &mut self,
        bytes: &[u8],
        learned: impl Fn(MidiMessage) -> bool,
    ) -> Option<[Vec<Routed>; 2]> {
        let msg = MidiMessage::parse(bytes)?;
        let mut out = [RoutedBuf::new(), RoutedBuf::new()];
        if !self.maps.feed(msg, learned, &mut out) {
            return None;
        }
        Some([out[0].drain().collect(), out[1].drain().collect()])
    }

    /// The smoothed parameter outputs for the elapsed time.
    pub fn tick(&mut self, dt_ms: f32) -> [Vec<Routed>; 2] {
        let mut out = [RoutedBuf::new(), RoutedBuf::new()];
        self.maps.tick(dt_ms, &mut out);
        [out[0].drain().collect(), out[1].drain().collect()]
    }

    /// Sync focus/context and the pickup with the apps' state:
    /// seeded once on the first frame after the map loads, then
    /// refreshed so panel edits re-arm the pickup.
    pub fn sync_software(&mut self, states: [Option<SoftwareState<'_>>; 2]) {
        for (i, state) in states.iter().enumerate() {
            if let Some(s) = state {
                self.maps.set_focused(i, instrument_of(s.focus));
                let routing = self.maps.routing(i);
                routing.set_context(s.snap.tempo, s.snap.playing, s.snap.tick);
                routing.set_loop_on(s.snap.loop_on);
                routing.set_fx_on(fx_on(s.snap));
            }
        }
        let value_of =
            |i: usize, target: &orb_controllers::Target, focused: orb_controllers::Instrument| {
                let s = states[i].as_ref()?;
                let resolved = resolve(target, focused)?;
                software_value(
                    resolved,
                    s.snap,
                    &s.studio_params,
                    s.studio_level,
                    s.studio_pan,
                    s.gain,
                )
            };
        if self.seeded {
            self.maps.refresh_software(value_of);
        } else {
            self.maps.seed_software(value_of);
            self.seeded = true;
        }
    }
}

/// Recognition in flight: the worker thread downloads (or reads
/// the cache) and answers with the map, or `None` for an unknown
/// device (generic + Learn).
pub struct Recognizing {
    pub port: String,
    rx: Receiver<Option<ControllerMap>>,
}

impl Recognizing {
    pub fn spawn(port: String) -> Self {
        let (tx, rx) = channel();
        let name = port.clone();
        std::thread::spawn(move || {
            let map = orb_controllers::fetch::load_default(&cache_dir())
                .ok()
                .and_then(|library| {
                    let entry = orb_controllers::identify(&library.index, &name)?.clone();
                    library.load_map(&entry).ok()
                });
            let _ = tx.send(map);
        });
        Self { port, rx }
    }

    /// The answer, once it arrives: `Some(Some(map))` recognized,
    /// `Some(None)` unknown/offline, `None` still working.
    pub fn poll(&self) -> Option<Option<ControllerMap>> {
        self.rx.try_recv().ok()
    }
}

/// The status line the MIDI window shows (Portuguese, the apps'
/// language).
pub fn status_line(
    devices: &[ActiveDevice],
    recognizing: &[Recognizing],
    ports: &[String],
) -> String {
    if devices.is_empty() && recognizing.is_empty() && ports.is_empty() {
        return "Controladora: nenhuma porta real".to_string();
    }
    let mut parts: Vec<String> = devices
        .iter()
        .map(|d| format!("{} — mapa {}", d.port, d.map_name))
        .collect();
    for r in recognizing {
        parts.push(format!("{} — procurando o mapa na biblioteca…", r.port));
    }
    for p in ports {
        if !devices.iter().any(|d| &d.port == p) && !recognizing.iter().any(|r| &r.port == p) {
            parts.push(format!("{p} — sem mapa na biblioteca (genérica + Learn)"));
        }
    }
    format!("Controladora: {}", parts.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_controllers::Instance;

    fn binding(c: &orb_controllers::Control) -> (u8, u8, bool) {
        match c.midi {
            orb_controllers::MidiBinding::Cc { channel, number } => (channel - 1, number, false),
            orb_controllers::MidiBinding::Note { channel, number } => (channel - 1, number, true),
            _ => panic!("unexpected binding"),
        }
    }

    fn ideal_map() -> ControllerMap {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../controllers/maps/behringer-bcd3000-reborn.json");
        let text = std::fs::read_to_string(path).expect("the ideal BCD map ships");
        ControllerMap::from_json(&text).expect("and validates")
    }

    fn eq_high(map: &ControllerMap, instance: Instance) -> (u8, u8) {
        let eq = map
            .controls
            .iter()
            .find(|c| {
                c.target.as_ref().is_some_and(|t| {
                    t.function == "instrument.param"
                        && t.param.as_deref() == Some("high")
                        && t.instance == instance
                        && c.modifier.is_none()
                })
            })
            .expect("EQ high bound");
        let (ch, cc, _) = binding(eq);
        (ch, cc)
    }

    #[test]
    fn bcd3000_ideal_map_drives_the_rack_including_page_two() {
        let map = ideal_map();
        let mut dev = ActiveDevice::from_map("BCD3000 MIDI 1".into(), &map);
        let (ch, cc) = eq_high(&map, Instance::A);
        let out = dev
            .feed(&[0xB0 | ch, cc, 100], |_| false)
            .expect("the map claims EQ high");
        assert!(out[0].is_empty(), "absolute value waits for the tick");
        let ticked = dev.tick(1000.0);
        assert!(
            ticked[0].iter().any(|r| matches!(
                r,
                Routed::Command(orb_player::Command::DeviceParam {
                    ctrl: 3,
                    value: 100,
                    ..
                })
            )),
            "cutoff moved on tick: {:?}",
            ticked[0]
        );
        // A Learn binding on that channel+CC beats the map.
        assert!(
            dev.feed(&[0xB0 | ch, cc, 90], |m| matches!(
                m,
                MidiMessage::ControlChange { channel, number, .. }
                    if channel == ch + 1 && number == cc
            ))
            .is_none()
        );
        // The B side lands on instance B's outputs.
        let (bch, bcc) = eq_high(&map, Instance::B);
        assert!(dev.feed(&[0xB0 | bch, bcc, 90], |_| false).is_some());
        let ticked = dev.tick(1000.0);
        assert!(ticked[0].is_empty());
        assert!(
            ticked[1].iter().any(|r| matches!(
                r,
                Routed::Command(orb_player::Command::DeviceParam {
                    ctrl: 3,
                    value: 90,
                    ..
                })
            )),
            "B cutoff on B: {:?}",
            ticked[1]
        );
        // Page 2: hold KEY (the modifier setter), then a page-2
        // control answers with its layer target.
        let setter = map
            .controls
            .iter()
            .find(|c| c.sets_modifier.is_some())
            .expect("KEY sets the modifier");
        let (sch, sn, _) = binding(setter);
        let held = dev.feed(&[0x90 | sch, sn, 127], |_| false);
        assert!(held.is_some(), "the modifier press is claimed");
        let page2 = map
            .controls
            .iter()
            .find(|c| c.modifier.is_some() && c.target.is_some())
            .expect("page 2 has bound controls");
        let (pch, pn, is_note) = binding(page2);
        let status = if is_note { 0x90 | pch } else { 0xB0 | pch };
        assert!(
            dev.feed(&[status, pn, 127], |_| false).is_some(),
            "page-2 control claimed while KEY held"
        );
    }

    #[test]
    fn scaled_pickup_from_snapshot_moves_without_jumping() {
        let map = ideal_map();
        let mut dev = ActiveDevice::from_map("BCD3000 MIDI 1".into(), &map);
        let (ch, cc) = eq_high(&map, Instance::A);
        // Software cutoff at 64 (303-1 live block byte 3).
        let mut snap = orb_player::Snapshot::default();
        snap.live[1] = orb_player::LiveBlock::from_bytes(&[0, 0, 0, 64]);
        fn state<'a>(snap: &'a orb_player::Snapshot) -> SoftwareState<'a> {
            SoftwareState {
                snap,
                studio_params: [0; 33],
                studio_level: 100,
                studio_pan: 64,
                gain: 1.0,
                focus: LiveInstrument::Tb303_1,
            }
        }
        dev.sync_software([Some(state(&snap)), None]);
        // First message establishes the parked position; the next
        // moves cutoff proportionally from 64, never jumping to 30.
        let out = dev.feed(&[0xB0 | ch, cc, 20], |_| false).expect("claimed");
        assert!(out[0].is_empty() && dev.tick(1000.0)[0].is_empty());
        assert!(dev.feed(&[0xB0 | ch, cc, 30], |_| false).is_some());
        assert!(dev.tick(1000.0)[0].iter().any(|r| matches!(
            r,
            Routed::Command(orb_player::Command::DeviceParam {
                ctrl: 3, value, ..
            }) if *value > 64 && *value < 80
        )));
        // Crossing the (scaled) software value engages: the
        // scaled move above already took it to ~70, so 75 crosses.
        assert!(dev.feed(&[0xB0 | ch, cc, 75], |_| false).is_some());
        assert!(
            dev.tick(1000.0)[0].iter().any(|r| matches!(
                r,
                Routed::Command(orb_player::Command::DeviceParam {
                    ctrl: 3,
                    value: 75,
                    ..
                })
            )),
            "engaged after crossing"
        );
        // Panel edit: software cutoff now 10. Refresh re-arms;
        // the knob at 70 must come back across 10.
        snap.live[1] = orb_player::LiveBlock::from_bytes(&[0, 0, 0, 10]);
        dev.sync_software([Some(state(&snap)), None]);
        assert!(dev.feed(&[0xB0 | ch, cc, 60], |_| false).is_some());
        assert!(
            dev.tick(1000.0)[0].iter().any(|r| matches!(
                r,
                Routed::Command(orb_player::Command::DeviceParam {
                    ctrl: 3, value, ..
                }) if *value < 10
            )),
            "scaled move after panel edit, no jump"
        );
        assert!(dev.feed(&[0xB0 | ch, cc, 12], |_| false).is_some());
        assert!(
            dev.tick(1000.0)[0].iter().any(|r| matches!(
                r,
                Routed::Command(orb_player::Command::DeviceParam { ctrl: 3, .. })
            )),
            "crossing back engages"
        );
    }

    #[test]
    fn unknown_messages_fall_through() {
        let mut dev = ActiveDevice::from_map("BCD3000".into(), &ideal_map());
        // A note the map does not claim: generic live playing.
        assert!(dev.feed(&[0x90, 60, 100], |_| false).is_none());
    }
}
