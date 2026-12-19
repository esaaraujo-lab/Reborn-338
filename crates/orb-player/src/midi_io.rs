//! Native MIDI input/output for the standalone app, behind the `midi` feature. A thin wrapper
//! over [`midir`] that the [`crate::midi`] layer is fed from.
//!
//! [`MidiInputPort`] owns a midir input connection — a real port chosen by name, or a virtual
//! port the app creates (macOS CoreMIDI and Linux ALSA support virtual ports natively; on Windows
//! WinMM has none, so real controller ports are opened directly — no third-party MIDI driver is
//! needed for a physical controller). midir's input
//! callback runs on its own thread and pushes each packet into a [`crossbeam_channel`] the UI
//! thread drains with [`MidiInputPort::drain`], so no MIDI parsing touches the audio thread. The
//! packet's timestamp is midir's, in microseconds since the connection opened — the unit
//! [`crate::midi::ClockSync`] expects. midir's default is to ignore nothing, so the real-time
//! bytes MIDI Clock needs (0xF8/0xFA/0xFB/0xFC) and Song Position Pointer (0xF2) come through.
//!
//! [`MidiOutputPort`] is the master side of MIDI Clock sync: a real or virtual output port the
//! app sends 0xF8 pulses and Start/Stop/Continue to, so other Reborn 338 instances (or any MIDI
//! Clock slave) follow this one's tempo and transport.
//!
//! Errors are strings an error banner can show (no panic): a missing port, a failed open, a port
//! that disappears. Development without MIDI hardware: virtual ports and `sendmidi`/`receivemidi`.

use crossbeam_channel::{Receiver, Sender, bounded};
use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
// Virtual ports: midir's `ext::VirtualInput`/`VirtualOutput` are implemented only by the CoreMIDI
// (macOS) and ALSA (Linux) backends. WinMM (Windows) has no virtual ports, so on Windows the user
// must name a real port for inter-app routing; physical controllers need no loopback driver. The
// helpers below return an error there rather than fail to compile.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use midir::ext::{VirtualInput, VirtualOutput};

/// One received MIDI packet: midir's timestamp (microseconds since the connection opened) and the
/// raw bytes of the message (a status byte and its data, a system real-time byte, or a system
/// exclusive dump — exactly what [`crate::midi::Parser`] takes).
pub struct MidiPacket {
    pub time: u64,
    pub bytes: Box<[u8]>,
}

/// The capacity of the input→UI channel: enough for a burst of input, after which packets are
/// dropped (a MIDI flood must not grow the queue without bound, and a dropped CC is a missed
/// knob move, not a crash).
const CHANNEL: usize = 1024;

/// Whether this platform can create virtual MIDI ports. Windows WinMM cannot; callers must
/// open real ports there instead of falling back to a virtual port (which used to produce a
/// misleading "install a third-party loopback driver" banner even with a controller plugged in).
pub const VIRTUAL_PORTS_SUPPORTED: bool = cfg!(any(target_os = "macos", target_os = "linux"));

/// One enumerated MIDI port. `index` is the identity used to open it: Windows commonly gives
/// several ports of one controller the exact same name, so opening by name would reopen the
/// first port and never reach the others. `label` is unique for display/source identity
/// (duplicates gain a ` (2)`, ` (3)` suffix); `name` is the raw system name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiPortInfo {
    pub index: usize,
    pub name: String,
    pub label: String,
}

/// Unique labels for raw port names, preserving order. A generated suffix
/// never collides with a raw name or an earlier label (`["A", "A", "A (2)"]`
/// must not yield two `"A (2)"`).
pub fn unique_port_labels(names: &[String]) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    names
        .iter()
        .map(|name| {
            if !used.contains(name) {
                used.push(name.clone());
                return name.clone();
            }
            let mut n = 2;
            loop {
                let label = format!("{name} ({n})");
                if !used.contains(&label) && !names.contains(&label) {
                    used.push(label.clone());
                    return label;
                }
                n += 1;
            }
        })
        .collect()
}

/// Port infos from `(enumeration index, raw name)` pairs. The index is the
/// position in the **unfiltered** system enumeration: a port whose name
/// failed to read leaves a hole, and later indices must still point at
/// their own port when opened.
fn port_infos(indexed: Vec<(usize, String)>) -> Vec<MidiPortInfo> {
    let names: Vec<String> = indexed.iter().map(|(_, name)| name.clone()).collect();
    let labels = unique_port_labels(&names);
    indexed
        .into_iter()
        .zip(labels)
        .map(|((index, name), label)| MidiPortInfo { index, name, label })
        .collect()
}

/// Owns a midir input connection and the channel its callback feeds.
pub struct MidiInputPort {
    /// Kept alive so the callback keeps running: dropped (closing the port) when this is.
    _conn: MidiInputConnection<()>,
    rx: Receiver<MidiPacket>,
}

impl MidiInputPort {
    /// The MIDI input ports the system has, by name (the order midir reports them). Empty if
    /// MIDI is not available on the platform/build.
    pub fn list() -> Vec<String> {
        Self::list_info().into_iter().map(|p| p.label).collect()
    }

    /// The MIDI input ports with their enumeration index and unique label.
    pub fn list_info() -> Vec<MidiPortInfo> {
        let Ok(input) = MidiInput::new("Reborn 338 (probe)") else {
            return Vec::new();
        };
        port_infos(
            input
                .ports()
                .iter()
                .enumerate()
                .filter_map(|(index, p)| input.port_name(p).ok().map(|name| (index, name)))
                .collect(),
        )
    }

    /// Open the enumerated input port at `index` (duplicate names stay distinct).
    pub fn open_index(index: usize, virtual_name: &str) -> Result<Self, String> {
        let input = MidiInput::new("Reborn 338").map_err(|e| e.to_string())?;
        let (tx, rx) = bounded::<MidiPacket>(CHANNEL);
        let port = input
            .ports()
            .into_iter()
            .nth(index)
            .ok_or_else(|| format!("porta de entrada MIDI #{index} não encontrada"))?;
        let conn = input
            .connect(&port, virtual_name, mk_cb(tx), ())
            .map_err(|e| e.to_string())?;
        Ok(Self { _conn: conn, rx })
    }

    /// Open `name` if given, else create a virtual port named `virtual_name`. The packets that
    /// arrive are drained with [`MidiInputPort::drain`].
    pub fn open(name: Option<&str>, virtual_name: &str) -> Result<Self, String> {
        let input = MidiInput::new("Reborn 338").map_err(|e| e.to_string())?;
        let (tx, rx) = bounded::<MidiPacket>(CHANNEL);
        let conn = match name {
            Some(wanted) => {
                let port = input
                    .ports()
                    .into_iter()
                    .find(|p| input.port_name(p).ok().as_deref() == Some(wanted))
                    .ok_or_else(|| format!("porta de entrada MIDI {wanted:?} não encontrada"))?;
                input
                    .connect(&port, virtual_name, mk_cb(tx), ())
                    .map_err(|e| e.to_string())?
            }
            None => open_virtual_input(input, virtual_name, tx)?,
        };
        Ok(Self { _conn: conn, rx })
    }

    /// Drain every packet waiting into `out` (non-blocking).
    pub fn drain(&self, out: &mut Vec<MidiPacket>) {
        while let Ok(p) = self.rx.try_recv() {
            out.push(p);
        }
    }
}

/// The midir callback: copies the bytes and forwards them. `try_send`: a full queue drops the
/// packet rather than blocking the MIDI thread.
fn mk_cb(tx: Sender<MidiPacket>) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |time, bytes, _| {
        let _ = tx.try_send(MidiPacket {
            time,
            bytes: bytes.into(),
        });
    }
}

/// Create a virtual input port (macOS CoreMIDI, Linux ALSA).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn open_virtual_input(
    input: MidiInput,
    virtual_name: &str,
    tx: Sender<MidiPacket>,
) -> Result<MidiInputConnection<()>, String> {
    input
        .create_virtual(virtual_name, mk_cb(tx), ())
        .map_err(|e| e.to_string())
}

/// Backends without virtual ports (Windows WinMM): no virtual input can be created. The user
/// must name a real port. A physical controller never needs a third-party loopback driver.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_virtual_input(
    _input: MidiInput,
    _virtual_name: &str,
    _tx: Sender<MidiPacket>,
) -> Result<MidiInputConnection<()>, String> {
    Err(
        "porta virtual de entrada MIDI indisponível nesta plataforma; \
         escolha uma porta real em Options > MIDI"
            .to_string(),
    )
}

/// Owns a midir output connection for sending MIDI Clock (master) or any MIDI the app emits.
pub struct MidiOutputPort {
    conn: MidiOutputConnection,
}

impl MidiOutputPort {
    /// The MIDI output ports the system has, by name.
    pub fn list() -> Vec<String> {
        Self::list_info().into_iter().map(|p| p.label).collect()
    }

    /// The MIDI output ports with their enumeration index and unique label.
    pub fn list_info() -> Vec<MidiPortInfo> {
        let Ok(output) = MidiOutput::new("Reborn 338 (probe)") else {
            return Vec::new();
        };
        port_infos(
            output
                .ports()
                .iter()
                .enumerate()
                .filter_map(|(index, p)| output.port_name(p).ok().map(|name| (index, name)))
                .collect(),
        )
    }

    /// Open the enumerated output port at `index` (duplicate names stay distinct).
    pub fn open_index(index: usize, virtual_name: &str) -> Result<Self, String> {
        let output = MidiOutput::new("Reborn 338").map_err(|e| e.to_string())?;
        let port = output
            .ports()
            .into_iter()
            .nth(index)
            .ok_or_else(|| format!("porta de saída MIDI #{index} não encontrada"))?;
        let conn = output
            .connect(&port, virtual_name)
            .map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    /// Open `name` if given, else create a virtual port named `virtual_name`.
    pub fn open(name: Option<&str>, virtual_name: &str) -> Result<Self, String> {
        let output = MidiOutput::new("Reborn 338").map_err(|e| e.to_string())?;
        let conn = match name {
            Some(wanted) => {
                let port = output
                    .ports()
                    .into_iter()
                    .find(|p| output.port_name(p).ok().as_deref() == Some(wanted))
                    .ok_or_else(|| format!("porta de saída MIDI {wanted:?} não encontrada"))?;
                output
                    .connect(&port, virtual_name)
                    .map_err(|e| e.to_string())?
            }
            None => open_virtual_output(output, virtual_name)?,
        };
        Ok(Self { conn })
    }

    /// Send raw MIDI bytes (a clock pulse `[0xF8]`, a Start `[0xFA]`, ...).
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.conn.send(bytes).map_err(|e| e.to_string())
    }
}

/// Create a virtual output port (macOS CoreMIDI, Linux ALSA).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn open_virtual_output(
    output: MidiOutput,
    virtual_name: &str,
) -> Result<MidiOutputConnection, String> {
    output
        .create_virtual(virtual_name)
        .map_err(|e| e.to_string())
}

/// Backends without virtual ports (Windows WinMM): no virtual output can be created.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_virtual_output(
    _output: MidiOutput,
    _virtual_name: &str,
) -> Result<MidiOutputConnection, String> {
    Err(
        "porta virtual de saída MIDI indisponível nesta plataforma; \
         escolha uma porta real em Options > MIDI"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_windows_port_names_get_unique_labels() {
        let names = vec![
            "USB Audio Device".to_string(),
            "USB Audio Device".to_string(),
            "BCD3000".to_string(),
        ];
        assert_eq!(
            unique_port_labels(&names),
            ["USB Audio Device", "USB Audio Device (2)", "BCD3000"]
        );
        let infos = port_infos(names.into_iter().enumerate().collect());
        assert_eq!(infos[1].index, 1);
        assert_eq!(infos[1].name, "USB Audio Device");
    }

    #[test]
    fn generated_labels_never_collide_with_raw_names() {
        let names = vec!["A".to_string(), "A".to_string(), "A (2)".to_string()];
        let labels = unique_port_labels(&names);
        assert_eq!(labels, ["A", "A (3)", "A (2)"]);
    }

    #[test]
    fn enumeration_holes_keep_original_indices() {
        // Port 1 failed to report a name: port 2 keeps index 2, so
        // open_index(2) opens it, not the port after it.
        let infos = port_infos(vec![(0, "A".to_string()), (2, "B".to_string())]);
        assert_eq!(infos[1].index, 2);
        assert_eq!(infos[1].label, "B");
    }
}
