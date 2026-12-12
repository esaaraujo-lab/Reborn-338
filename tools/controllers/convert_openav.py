#!/usr/bin/env python3
"""Convert open-audiovisual controller profiles to Reborn maps.

Source: open-audiovisual (https://github.com/frank890417/open-audiovisual,
profiles in `packages/midi/profiles/*.json`, also served at
https://openaudiovisual.com/packages/midi/profiles/). The project is
MIT-licensed; only the mapping *data* (which physical control sends
which MIDI message) is converted, with credit to the repository. The
profiles cite their own per-device sources; that research is theirs.

Confidence: a profile control flagged `"verified": false` is
unverified data, so a map with any such control is `unverified`;
otherwise it is `community`.

Target translation is deliberately conservative (no DJ mode):
  keys                    -> live_notes (focused), range as profiled
  pitch bend wheel/strip  -> live_bend; CC 1 mod -> live_mod;
                             CC 64 sustain -> live_sustain
  drum pads (<=16)        -> live_notes on the 909; clip grids unbound
  strip faders 1-5        -> mixer.channel level, instrument strip;
                             master fader -> mixer.master
  labelled pan/send rows  -> mixer.channel pan / fx.data
  other knobs/encoders    -> fx.data by row/position (mod 8)
  play/stop/record/tap    -> transport.*; scene buttons -> pattern.select
Everything else stays in the map *unbound* — known hardware, available
for MIDI Learn. LED feedback is carried over (the profile's led number
is the control's own number). Generic layouts are skipped (the library
already has generic-keyboard/generic-pads) and existing map ids in the
output directory are never overwritten.

Usage: convert_openav.py PROFILES_DIR OUT_MAPS_DIR [--usb-ids FILE]
"""

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import usb_ids  # noqa: E402

INSTRUMENTS = ["303-1", "303-2", "808", "909", "707"]

# profile id -> (map id, manufacturer, model, kind, port_patterns)
# Port patterns are plain substrings (the app matches substrings, not
# the regexes the profiles use); the longest pattern wins, so specific
# models carry their full name.
DEVICES = {
    "akai-apc-mini-mk2": ("akai-apc-mini-mk2", "Akai", "APC mini mk2",
                          "pads", ["apc mini mk2", "apc mini mkii"]),
    "akai-apc40-mk2": ("akai-apc40-mk2", "Akai", "APC40 mkII", "surface",
                       ["apc40 mk2", "apc40 mkii", "apc 40 mk2"]),
    "akai-lpd8": ("akai-lpd8", "Akai", "LPD8", "pads", ["lpd8"]),
    "akai-midimix": ("akai-midimix", "Akai", "MIDImix", "surface",
                     ["midimix", "midi mix"]),
    "akai-mpk-mini-mk3": ("akai-mpk-mini-mk3", "Akai", "MPK mini mk3",
                          "keyboard", ["mpk mini mk3", "mpk mini 3"]),
    "arturia-beatstep": ("arturia-beatstep", "Arturia", "BeatStep",
                         "pads", ["arturia beatstep"]),
    "arturia-keystep37": ("arturia-keystep-37", "Arturia", "KeyStep 37",
                          "keyboard", ["keystep 37", "keystep37"]),
    "arturia-minilab3": ("arturia-minilab-3", "Arturia", "MiniLab 3",
                         "keyboard", ["minilab 3", "minilab3"]),
    "behringer-x-touch-mini": ("behringer-x-touch-mini", "Behringer",
                               "X-Touch Mini", "surface",
                               ["x-touch mini", "xtouch mini"]),
    "djtechtools-midi-fighter-twister": (
        "dj-techtools-midi-fighter-twister", "DJ TechTools",
        "MIDI Fighter Twister", "controller", ["midi fighter twister"]),
    "korg-nanokey2": ("korg-nanokey2", "Korg", "nanoKEY2", "keyboard",
                      ["nanokey2", "nanokey 2"]),
    "korg-nanokontrol2": ("korg-nanokontrol2", "Korg", "nanoKONTROL2",
                          "surface", ["nanokontrol2"]),
    "m-vave-smc-mixer": ("m-vave-smc-mixer", "M-Vave", "SMC-Mixer",
                         "surface", ["smc-mixer", "smc mixer"]),
    "novation-launch-control-xl-3": (
        "novation-launch-control-xl-3", "Novation", "Launch Control XL 3",
        "surface", ["launch control xl 3", "lcxl3", "lcxl 3"]),
    "novation-launch-control-xl-mk2": (
        "novation-launch-control-xl-mk2", "Novation",
        "Launch Control XL mk2", "surface",
        ["launch control xl mk2", "launch control xl"]),
    "novation-launchkey-25-mk4": (
        "novation-launchkey-25-mk4", "Novation", "Launchkey 25 MK4",
        "keyboard", ["launchkey 25 mk4", "launchkey mk4 25"]),
    "novation-launchkey-37-mk4": (
        "novation-launchkey-37-mk4", "Novation", "Launchkey 37 MK4",
        "keyboard", ["launchkey 37 mk4", "launchkey mk4 37"]),
    "novation-launchkey-mini-mk3": (
        "novation-launchkey-mini-mk3", "Novation", "Launchkey Mini MK3",
        "keyboard", ["launchkey mini mk3", "launchkey mini mkiii"]),
    "novation-launchpad-mini-mk3": (
        "novation-launchpad-mini-mk3", "Novation", "Launchpad Mini MK3",
        "pads", ["launchpad mini mk3", "lpminimk3"]),
    "novation-launchpad-pro-mk3": (
        "novation-launchpad-pro-mk3", "Novation", "Launchpad Pro MK3",
        "pads", ["launchpad pro mk3", "lppromk3"]),
    "odd-ball": ("odd-ball", "ODD", "Ball", "controller", ["odd ball"]),
    "teenage-engineering-op-1-field": (
        "teenage-engineering-op-1-field", "Teenage Engineering",
        "OP-1 field", "keyboard", ["op-1 field", "op1 field"]),
}

RELATIVE = {"offset64": "offset64", "twos": "twos_complement",
            "signbit": "sign_magnitude"}


def trailing_number(text):
    m = re.search(r"(\d+)$", text or "")
    return int(m.group(1)) if m else None


def target_for(profile, control, pad_count):
    cid, label = control["id"], (control.get("label") or "")
    group, ctype = control.get("group") or "", control.get("type")
    low = f"{cid} {label}".lower()

    if ctype == "keys":
        return {"function": "live_notes", "instrument": "focused"}
    if control["msg"] == "pitchbend" and ctype in ("wheel", "strip"):
        return {"function": "live_bend", "instrument": "focused"}
    if control.get("cc") == 1 and ("mod" in low):
        return {"function": "live_mod", "instrument": "focused"}
    if control.get("cc") == 64 and "sustain" in low:
        return {"function": "live_sustain", "instrument": "focused"}
    if ctype == "pad" and pad_count <= 16 and profile["id"] != "odd-ball":
        return {"function": "live_notes", "instrument": "909"}
    if cid in ("play",) or label in ("Play", "▶"):
        if group in ("transport", "edit") or cid == "play":
            return {"function": "transport.play"}
    if cid == "stopall" or (cid == "stop" and group != "track"):
        return {"function": "transport.stop"}
    if cid in ("rec", "record") or label == "Record":
        return {"function": "transport.record"}
    if cid == "tap":
        return {"function": "transport.tap_tempo"}
    if cid == "tempo" and ctype == "encoder":
        return {"function": "tempo.master"}
    if cid == "nudgem":
        return {"function": "tempo.nudge", "param": "down"}
    if cid == "nudgep":
        return {"function": "tempo.nudge", "param": "up"}
    if group == "scene" and ctype == "button":
        n = trailing_number(cid)
        if n is not None:
            return {"function": "pattern.select", "index": n - 1}
    if ctype == "fader":
        if cid in ("master",) or label.lower().startswith("master"):
            return {"function": "mixer.master"}
        if cid == "fader":  # X-Touch Mini's single (master) fader
            return {"function": "mixer.master"}
        if cid == "xfade":
            return None  # crossfader: no DJ mode, unbound
        n = trailing_number(cid)
        if n is not None and n <= len(INSTRUMENTS):
            return {"function": "mixer.channel",
                    "instrument": INSTRUMENTS[n - 1], "param": "level"}
        return None
    if group == "pan" and ctype == "knob":
        n = trailing_number(cid)
        if n is not None and n <= len(INSTRUMENTS):
            return {"function": "mixer.channel",
                    "instrument": INSTRUMENTS[n - 1], "param": "pan"}
        return None
    if group in ("sendA", "sendB"):
        return {"function": "fx.data", "index": 0 if group == "sendA" else 1}
    if ctype in ("knob", "encoder") and profile["id"] != "odd-ball":
        # Rows of eight share an FX slot by row (MIDImix, Launch Control
        # XL 3, APC40 track/device rows); a single row cycles mod 8.
        n = trailing_number(cid)
        if n is None:
            return {"function": "fx.data", "index": 0}
        if profile["id"] in ("akai-midimix",
                             "novation-launch-control-xl-3"):
            return {"function": "fx.data", "index": (n - 1) // 8}
        if cid.startswith("tk"):
            return {"function": "fx.data", "index": 0}
        if cid.startswith("dk"):
            return {"function": "fx.data", "index": 1}
        return {"function": "fx.data", "index": (n - 1) % 8}
    if ctype == "fader" or group == "slider":
        n = trailing_number(cid)
        if n is not None and n <= len(INSTRUMENTS):
            return {"function": "mixer.channel",
                    "instrument": INSTRUMENTS[n - 1], "param": "level"}
    return None


def convert(profile):
    map_id, manufacturer, model, kind, patterns = DEVICES[profile["id"]]
    default_channel = profile.get("channel") or 1
    pad_count = sum(1 for c in profile["controls"] if c["type"] == "pad")
    controls, bound = [], {}
    stats = {"bound": 0, "unbound": 0, "unverified": 0}

    for src in profile["controls"]:
        if src.get("verified") is False:
            stats["unverified"] += 1
        channel = src.get("ch") or default_channel
        if src["msg"] == "pitchbend":
            midi = {"type": "pitch_bend", "channel": channel}
        elif src["type"] == "keys":
            midi = {"type": "note_range", "channel": channel,
                    "low": src.get("from", 0), "high": src.get("to", 127)}
        elif src["msg"] == "cc":
            midi = {"type": "cc", "channel": channel, "number": src["cc"]}
        else:
            midi = {"type": "note", "channel": channel,
                    "number": src["note"]}
        ctype = {"wheel": "knob", "strip": "knob",
                 "slider": "fader"}.get(src["type"], src["type"])
        if ctype not in ("knob", "fader", "button", "pad", "jog",
                         "keys", "encoder"):
            ctype = "knob"
        label = src.get("label") or src["id"]
        control = {"id": src["id"], "label": label, "type": ctype,
                   "midi": midi}
        relative = RELATIVE.get(src.get("relative"))
        if relative:
            control["behavior"] = "relative"
            control["relative"] = relative
        elif ctype in ("button", "pad"):
            control["behavior"] = "momentary"
        elif ctype in ("knob", "fader", "encoder"):
            control["takeover"] = True
        led = src.get("led")
        if led and midi["type"] in ("cc", "note"):
            control["led"] = {
                "midi": {"type": led["msg"],
                         "channel": led.get("ch") or channel,
                         "number": midi["number"]},
                "on": led.get("on", 127), "off": led.get("off", 0)}
        target = target_for(profile, src, pad_count)
        key = json.dumps(midi, sort_keys=True)
        if target and midi["type"] != "note_range" and key in bound:
            target = None  # a second bound control would fight
        if target:
            control["target"] = target
            bound[key] = control["id"]
            stats["bound"] += 1
        else:
            stats["unbound"] += 1
        controls.append(control)

    match = {"port_patterns": patterns}
    usb = usb_ids.usb_match(map_id)
    if usb:
        match["usb"] = usb
    return {
        "format": "reborn-controller-map",
        "version": 1,
        "id": map_id,
        "name": f"{manufacturer} {model}",
        "manufacturer": manufacturer,
        "model": model,
        "kind": kind,
        "match": match,
        "source": {
            "name": f"open-audiovisual profile ({profile['id']}.json)",
            "url": "https://github.com/frank890417/open-audiovisual",
            "license": "MIT",
            "credit": "open-audiovisual (frank890417); "
                      "mapping data converted, no code copied",
            "confidence": "unverified" if stats["unverified"]
                          else "community",
        },
        "controls": controls,
    }, stats


def main():
    argv = sys.argv[1:]
    usb_file = None
    if "--usb-ids" in argv:
        i = argv.index("--usb-ids")
        usb_file = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    args = argv
    if len(args) != 2:
        sys.exit(__doc__.splitlines()[-2])
    src, out = Path(args[0]), Path(args[1])
    if usb_file:
        problems = usb_ids.verify(usb_file)
        for problem in problems:
            print("USB PROBLEM", problem)
        if problems:
            sys.exit(1)
    out.mkdir(parents=True, exist_ok=True)
    written, collisions, skipped = [], [], []
    for path in sorted(src.glob("*.json")):
        profile = json.loads(path.read_text())
        if profile.get("kind") == "generic" or profile["id"] not in DEVICES:
            skipped.append((path.name, "generic layout / not in device table"))
            continue
        map_id = DEVICES[profile["id"]][0]
        dest = out / f"{map_id}.json"
        if dest.exists():
            collisions.append((path.name, map_id))
            continue
        controller_map, stats = convert(profile)
        dest.write_text(json.dumps(controller_map, indent=1,
                                   ensure_ascii=False) + "\n")
        written.append((map_id, len(controller_map["controls"]), stats,
                        controller_map["source"]["confidence"]))
    for map_id, count, stats, confidence in written:
        print(f"wrote {map_id}: {count} controls ({stats['bound']} bound, "
              f"{stats['unbound']} unbound, {stats['unverified']} "
              f"unverified) confidence={confidence}")
    for name, map_id in collisions:
        print(f"collision, kept existing: {name} -> {map_id}")
    for name, reason in skipped:
        print(f"skipped {name}: {reason}")
    print(f"open-audiovisual: {len(written)} new maps, "
          f"{len(collisions)} collisions, {len(skipped)} skipped")


if __name__ == "__main__":
    main()
