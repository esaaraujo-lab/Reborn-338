#!/usr/bin/env python3
"""Convert a Traktor .tsi mapping into the controller library format.

Written for the Behringer BCD3000 Traktor Pro 3 community map
("Custom BCD3000 by srDomoKun 1.0", hosted at
github.com/heritagelive/BCD3000TRAKTOR, tested on Traktor Pro 3
and 4). A .tsi is XML with a base64 binary blob of nested TLV
chunks (4-byte tag + big-endian length); the assignments live in
DDCB > CMAS (CMAI entries: midi index, in/out, Traktor command id,
CMAD fields) with DCBM binding each index to a control name like
"Ch01.CC.019" / "Ch01.Note.F#0". Command ids below are the ones
this map uses (names as in the cmdr-editor command table).

Adaptation rules (Elton, 11/12): deck A/B = instance a/b; DJ-only
functions (cue, crossfader, monitor) stay unbound; tempo nudge is
a performance function and stays bound. Format v1 has no modifier
layers, so only the primary layer (modifier condition = 0) is
converted; modifier-layer assignments are counted and reported,
never silently merged into a second binding on one message.
LED outputs attach to their input control when one exists.

Usage: convert_traktor_tsi.py <map.tsi> <out.json>
"""

import base64
import json
import struct
import sys
import xml.etree.ElementTree as ET

# Traktor command id -> (label, control type, target builder).
# The builder receives the deck target (0 = A, 1 = B) and the
# interaction mode, and returns a library target or None (unbound).
def inst(deck):
    return "a" if deck == 0 else "b"


def param(name):
    return lambda deck, mode: {
        "function": "instrument.param", "instance": inst(deck),
        "instrument": "focused", "param": name}


COMMANDS = {
    5: ("CROSSFADER (unbound: no DJ mode)", "fader",
        lambda deck, mode: None),
    17: ("PHONES MIX (unbound)", "knob", lambda deck, mode: None),
    100: ("PLAY", "button", lambda deck, mode: {
        "function": "transport.play_toggle", "instance": inst(deck)}),
    102: ("VOLUME", "fader", lambda deck, mode: {
        "function": "instance.volume", "instance": inst(deck)}),
    119: ("MONITOR CUE (unbound: no DJ mode)", "button",
          lambda deck, mode: None),
    120: ("JOG", "jog", lambda deck, mode: {
        "function": "jog", "instance": inst(deck)}),
    123: ("PITCH (tempo, inverted in Traktor)", "knob",
          lambda deck, mode: {
              "function": "tempo.master", "instance": inst(deck)}),
    206: ("CUE (unbound: no DJ mode)", "button",
          lambda deck, mode: None),
    301: ("LOW", "knob", param("low")),
    302: ("MID", "knob", param("mid")),
    303: ("HIGH", "knob", param("high")),
    320: ("GAIN/FILTER", "knob", param("filter")),
    365: ("FX DRY/WET (modifier layer)", "knob",
          lambda deck, mode: None),
    366: ("FX KNOB 1", "knob", lambda deck, mode: {
        "function": "fx.data", "instance": inst(deck), "index": 0}),
    367: ("FX KNOB 2", "knob", lambda deck, mode: {
        "function": "fx.data", "instance": inst(deck), "index": 1}),
    368: ("FX KNOB 3 (modifier layer)", "knob",
          lambda deck, mode: None),
    370: ("FX BUTTON 1", "button", lambda deck, mode: {
        "function": "fx.toggle", "instance": inst(deck), "index": 0}),
    371: ("FX BUTTON 2", "button", lambda deck, mode: {
        "function": "fx.toggle", "instance": inst(deck), "index": 1}),
    372: ("FX BUTTON 3", "button", lambda deck, mode: {
        "function": "fx.toggle", "instance": inst(deck), "index": 2}),
    2192: ("SET LOOP", "button", lambda deck, mode: {
        "function": "loop.toggle", "instance": inst(deck)}),
    # Interaction 5 = increment, 6 = decrement (loop size in
    # Traktor; pattern bank here).
    2196: ("LOOP SIZE", "button", lambda deck, mode: {
        "function": "pattern.bank", "instance": inst(deck),
        "param": "up" if mode == 5 else "down"}),
    # Beatgrid move buttons are the physical BEND -/+ keys: tempo
    # nudge, a performance function (Elton, 11/12 22:22).
    2253: ("BEND (tempo nudge)", "button", lambda deck, mode: {
        "function": "tempo.nudge", "instance": inst(deck),
        "param": "up" if mode == 5 else "down"}),
    # Hotcues become pattern selection, index filled in below by
    # order within the deck.
    2328: ("HOTCUE (pattern select)", "button", lambda deck, mode: {
        "function": "pattern.select", "instance": inst(deck)}),
    2350: ("SEARCH + (flux in Traktor)", "button",
           lambda deck, mode: {
               "function": "instance.load_next",
               "instance": inst(deck)}),
    2548: ("MODIFIER 1 / BROWSER (unbound: no modifier layers)",
           "button", lambda deck, mode: None),
    2549: ("MODIFIER 2 (unbound: no modifier layers)", "button",
           lambda deck, mode: None),
    5129: ("SEARCH - (playback mode in Traktor)", "button",
           lambda deck, mode: {
               "function": "instance.load_prev",
               "instance": inst(deck)}),
}

NOTE_BASE = {"C": 0, "C#": 1, "D": 2, "D#": 3, "E": 4, "F": 5,
             "F#": 6, "G": 7, "G#": 8, "A": 9, "A#": 10, "B": 11}


def parse_tlv(data, offset=0):
    chunks = []
    while offset + 8 <= len(data):
        tag = data[offset:offset + 4].decode("ascii", "replace")
        length = struct.unpack(">I", data[offset + 4:offset + 8])[0]
        chunks.append((tag, data[offset + 8:offset + 8 + length]))
        offset += 8 + length
    return chunks


def find(chunks, tag):
    for t, payload in chunks:
        if t == tag:
            return payload
    raise ValueError(f"chunk {tag} not found")


def utf16be(data, offset=0):
    length = struct.unpack(">I", data[offset:offset + 4])[0]
    text = data[offset + 4:offset + 4 + 2 * length].decode("utf-16be")
    return text, offset + 4 + 2 * length


def assignments(tsi_path):
    """Yield (control name, is_output, cmd id, cmad fields)."""
    root = ET.parse(tsi_path).getroot()
    blob = None
    for entry in root.iter("Entry"):
        if entry.get("Name", "").startswith("DeviceIO.Config."):
            blob = base64.b64decode(entry.get("Value"))
    diom = find(parse_tlv(blob), "DIOM")
    devs = find(parse_tlv(diom), "DEVS")
    devi = find(parse_tlv(devs, 4), "DEVI")
    _, offset = utf16be(devi)
    ddat = find(parse_tlv(devi, offset), "DDAT")
    comment, _ = utf16be(find(parse_tlv(ddat), "DDIC"))
    ddcb = find(parse_tlv(ddat), "DDCB")
    cmas = find(parse_tlv(ddcb), "CMAS")
    dcbm = find(parse_tlv(ddcb), "DCBM")
    names = {}
    for _, payload in parse_tlv(dcbm, 4):
        index = struct.unpack(">I", payload[:4])[0]
        names[index], _ = utf16be(payload, 4)
    rows = []
    for _, payload in parse_tlv(cmas, 4):
        index, is_output, cmd = struct.unpack(">III", payload[:12])
        cmad = find(parse_tlv(payload, 12), "CMAD")
        fields = struct.unpack(">30I", cmad[:120])
        rows.append({
            "ctrl": names[index], "output": bool(is_output),
            "cmd": cmd, "control_type": fields[1],
            "mode": fields[2], "target": fields[3],
            "cond1": (fields[13], fields[15]),
            "cond2": (fields[16], fields[18]),
        })
    return comment, rows


def midi_of(ctrl):
    # "Ch01.CC.019" / "Ch01.Note.F#0" (C-1 = note 0).
    channel = int(ctrl[2:4])
    rest = ctrl[5:]
    if rest.startswith("CC."):
        return {"type": "cc", "channel": channel,
                "number": int(rest[3:])}
    name = rest[5:]
    octave = int(name[-1]) if name[-2] != "-" else -int(name[-1])
    pitch = name[:-2] if name[-2] == "-" else name[:-1]
    return {"type": "note", "channel": channel,
            "number": NOTE_BASE[pitch] + 12 * (octave + 1)}


def convert(tsi_path):
    comment, rows = assignments(tsi_path)
    controls, by_message, skipped_layer = [], {}, 0
    hotcue_index = {}
    # LED outputs first, so they can attach to their input control
    # by (command, deck); the rest is reported, not invented.
    leds = {}
    for row in rows:
        # 202 = loop-active LED, attaches to the loop-set control.
        if row["output"] and (row["cmd"] in COMMANDS
                              or row["cmd"] == 202):
            leds.setdefault((row["cmd"], row["target"]), row)
    for row in rows:
        if row["output"]:
            continue
        # Modifier layer: a condition requiring a nonzero modifier
        # value. Format v1 cannot express it; count and skip.
        if row["cond1"][1] or row["cond2"][1]:
            skipped_layer += 1
            continue
        if row["cmd"] == 4209:
            # Only Browser On shares the modifier-1 button; the
            # button itself is already a control below.
            skipped_layer += 1
            continue
        if row["cmd"] not in COMMANDS:
            raise ValueError(f"unknown Traktor command {row['cmd']}")
        label, kind, build = COMMANDS[row["cmd"]]
        deck = row["target"] if row["target"] in (0, 1) else 0
        midi = midi_of(row["ctrl"])
        key = json.dumps(midi, sort_keys=True)
        if key in by_message:
            raise ValueError(f"two primary bindings on {row['ctrl']}")
        target = build(deck, row["mode"])
        if row["cmd"] == 2328 and target:
            target["index"] = hotcue_index.get(deck, 0)
            hotcue_index[deck] = hotcue_index.get(deck, 0) + 1
        side = "AB"[deck]
        control = {
            "id": f"{label.split(' ')[0].lower().replace('/', '_')}"
                  f"_{side.lower()}_{midi['type']}{midi['number']}",
            "label": f"{label} {side}"
                     if row["target"] in (0, 1)
                     and row["cmd"] not in (5, 17, 2548, 2549)
                     else label,
            "type": kind, "midi": midi,
        }
        if kind in ("knob", "fader"):
            control["behavior"] = "absolute"
            control["takeover"] = True
        elif kind == "jog":
            control["behavior"] = "relative"
            control["relative"] = "offset64"
        else:
            control["behavior"] = "momentary"
        if target:
            control["target"] = target
        led = leds.get((row["cmd"], row["target"]))
        if led is None and row["cmd"] == 2192:
            led = leds.get((202, row["target"]))
        if led is not None:
            control["led"] = {"midi": midi_of(led["ctrl"]),
                              "on": 127, "off": 0}
        by_message[key] = control
        controls.append(control)
    print(f"{comment}: {len(rows)} assignments, "
          f"{len(controls)} primary controls, "
          f"{skipped_layer} modifier-layer inputs skipped, "
          f"{sum(1 for r in rows if r['output'])} LED outputs")
    return {
        "format": "reborn-controller-map", "version": 1,
        "id": "behringer-bcd3000-traktor-v3",
        "name": "Behringer BCD3000 Traktor v3 (srDomoKun)",
        "manufacturer": "Behringer", "model": "BCD3000 Traktor v3",
        "kind": "controller",
        # Variant name only: the default BCD3000 port name belongs
        # to the manual-verified map (priority 10 there).
        "match": {"port_patterns": ["bcd3000 traktor v3"],
                  "usb": [{"vid": "0x1397", "pid": "0x00bf"}],
                  "any_channel": True},
        "source": {
            "name": "Custom BCD3000 by srDomoKun 1.0 (.tsi for "
                    "Traktor Pro 3/4)",
            "url": "https://github.com/heritagelive/BCD3000TRAKTOR",
            "license": "no license stated in the repository; "
                       "mapping data converted with credit",
            "credit": "Traktor mapping by srDomoKun, hosted by "
                      "heritagelive; mapping data converted, "
                      "no code copied",
            "confidence": "community",
        },
        "controls": controls,
    }


if __name__ == "__main__":
    result = convert(sys.argv[1])
    with open(sys.argv[2], "w") as fh:
        json.dump(result, fh, indent=1)
        fh.write("\n")
    bound = sum(1 for c in result["controls"] if "target" in c)
    print(f"{len(result['controls'])} controls, {bound} bound")
