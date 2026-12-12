#!/usr/bin/env python3
"""Convert Ardour MIDI binding maps (.map) to Reborn controller maps.

Source: Ardour `share/midi_maps/*.map` (https://ardour.org,
git.ardour.org; GitHub mirror Ardour/ardour). Ardour is
GPL-2.0-or-later; Reborn 338 is GPL-3.0-only. Only the mapping *data*
(which physical control sends which MIDI message, and the Ardour
function it was bound to) is converted — no Ardour code or text is
copied — and every map credits the .map author named in its comments
(e-mail addresses in those comments are not reproduced).

Ardour maps bind surface controls to DAW strips; they do not list a
keyboard's keybed (Ardour routes notes to tracks), pitch bend, mod
wheel or sustain pedal. For devices whose kind is `keyboard` this
converter therefore adds the standard keyboard controls on the key
channel — keys -> live_notes (focused), pitch bend -> live_bend,
CC 1 -> live_mod, CC 64 -> live_sustain — unless the .map already
binds that message to something else, in which case the .map wins.

Target translation is deliberately conservative (no DJ mode):
  /bus/gain master          -> mixer.master
  /route/gain <strip 1-5>   -> mixer.channel level, instrument strip
  /route/pan|pandirection   -> mixer.channel pan, instrument strip
  /route/send/gain s n      -> fx.data index n-1
  /route/plugin/parameter   -> fx.data index parameter-1
  transport-roll/stop       -> transport.play / transport.stop
  record functions          -> transport.record
  loop-toggle               -> loop.toggle
  Cues/trigger-cue-N        -> pattern.select index N
Strips past the fifth instrument, solo/mute/rec-enable, bank switches,
rewind/forward and anything unlisted stay in the map *unbound* — known
hardware, available for MIDI Learn, never silently bound to a guess.
Bindings the format cannot express (program change, SysEx, system
realtime) and channels outside 1..16 are skipped and counted in the
report. A play+stop (or rec-enable+rec-disable) pair on one message —
one toggle button in Ardour — becomes one play_toggle/record control.

One map per device: alternate presets/modes of a device already
covered (by another Ardour preset, by the Mixxx harvest, or by the
richer open-audiovisual profile) are skipped with the reason printed,
because two maps with the same port pattern would make recognition
ambiguous. Existing map ids in the output directory are never
overwritten.

Usage: convert_ardour.py ARDOUR_MIDI_MAPS_DIR OUT_MAPS_DIR [--usb-ids FILE]
"""

import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import usb_ids  # noqa: E402

INSTRUMENTS = ["303-1", "303-2", "808", "909", "707"]

# filename -> (id, manufacturer, model, kind, port_patterns,
#              key_channel or None, author or None)
# key_channel is set only for keyboards (see the module docstring).
DEVICES = {
    "AKAI_APCmini.map": ("akai-apc-mini", "Akai", "APC mini", "pads",
                         ["apc mini"], None, "Albert Gräf"),
    "AKAI_MPK225_Normal.map": ("akai-mpk225", "Akai", "MPK225", "keyboard",
                               ["mpk225", "mpk 225"], 1, None),
    "AKAI_MPK249.map": ("akai-mpk249", "Akai", "MPK249", "keyboard",
                        ["mpk249", "mpk 249"], 1, "J. Hoffman"),
    "AKAI_MPK61.map": ("akai-mpk61", "Akai", "MPK61", "keyboard",
                       ["mpk61", "mpk 61"], 1, "GMaq"),
    "AKAI_MPKmini.map": ("akai-mpk-mini", "Akai", "MPK mini", "keyboard",
                         ["mpk mini"], 1, "Robert Schneider"),
    "AKAI_MPKminiplus.map": ("akai-mpk-mini-plus", "Akai", "MPK mini Plus",
                             "keyboard", ["mpk mini plus", "mpk miniplus"],
                             1, "Albert Gräf"),
    "Alesis_Q49v2.map": ("alesis-q49-mkii", "Alesis", "Q49 MKII", "keyboard",
                         ["q49"], 1, "Vincent Tassy"),
    "Alesis_QX25.map": ("alesis-qx25", "Alesis", "QX25", "keyboard",
                        ["qx25"], 1, "Nathan Stewart"),
    "Alesis_VI25.map": ("alesis-vi25", "Alesis", "VI25", "keyboard",
                        ["vi25"], 1, "Mathias Wøbbe"),
    "Arturia_KeyLab_49-61-88_mk2.map": (
        "arturia-keylab-mk2", "Arturia", "KeyLab 49/61/88 mk2", "keyboard",
        ["keylab 49 mk2", "keylab 61 mk2", "keylab 88 mk2",
         "keylab mkii"], 1, None),
    "Arturia_MiniLab_mkII.map": ("arturia-minilab-mkii", "Arturia",
                                 "MiniLab mkII", "keyboard",
                                 ["minilab mkii", "minilab mk2"], 1, None),
    "Behringer_CMD-LC1": ("behringer-cmd-lc-1", "Behringer", "CMD LC-1",
                          "surface", ["cmd lc-1", "cmd lc1"], None,
                          "Toni Link"),
    "DDX3216.map": ("behringer-ddx3216", "Behringer", "DDX3216", "surface",
                    ["ddx3216"], None, "Quentin Harley"),
    "Devine_Versakey.map": ("devine-versakey", "Devine", "VersaKey",
                            "keyboard", ["versakey"], 1, None),
    "Donner_StarryPad.map": ("donner-starrypad", "Donner", "StarryPad",
                             "pads", ["starrypad"], None, "Albert Gräf"),
    "Korg_nanoKONTROL_Studio.map": (
        "korg-nanokontrol-studio", "Korg", "nanoKONTROL Studio", "surface",
        ["nanokontrol studio"], None, "Robert Schneider"),
    "Korg_taktile.map": ("korg-taktile", "Korg", "Taktile", "keyboard",
                         ["taktile"], 1, None),
    "LAudio_EASYCONTROL9.map": ("laudio-easycontrol-9", "LAudio",
                                "EASYCONTROL.9", "surface",
                                ["easycontrol"], None, None),
    "M-Audio_Axiom25.map": ("m-audio-axiom-25", "M-Audio", "Axiom 25",
                            "keyboard", ["axiom 25"], 1, "Chooch Schubert"),
    "M-Audio_Axiom61.map": ("m-audio-axiom-61", "M-Audio", "Axiom 61",
                            "keyboard", ["axiom 61"], 1, "Edgar Aichinger"),
    "M-Audio_Axiom_49_mkII.map": (
        "m-audio-axiom-49-mkii", "M-Audio", "Axiom 49 MkII", "keyboard",
        ["axiom 49 mkii", "axiom 49 mk2"], 1,
        "Edgar Aichinger / Francois-Xavier Thomas"),
    "M-Audio_Axiom_AIR_Mini_32.map": (
        "m-audio-axiom-air-mini-32", "M-Audio", "Axiom AIR Mini 32",
        "keyboard", ["axiom air mini 32"], 1, "Shawn Doherty"),
    "M-Audio_Axiom_Air_25_2015_Model_Transport_Only.map": (
        "m-audio-axiom-air-25", "M-Audio", "Axiom Air 25", "keyboard",
        ["axiom air 25"], 1, "Chooch Schubert / Guy Sherman"),
    "M-Audio_Oxygen49.map": ("m-audio-oxygen-49", "M-Audio", "Oxygen 49",
                             "keyboard", ["oxygen 49"], 1, "Erik Deroo"),
    "M-Audio_Oxygen61v3.map": ("m-audio-oxygen-61-v3", "M-Audio",
                               "Oxygen 61 v3", "keyboard", ["oxygen 61"],
                               1, "Sebastiaan Lokhorst"),
    "Nektar_Impact_GX.map": ("nektar-impact-gx", "Nektar", "Impact GX",
                             "keyboard", ["impact gx"], 1, None),
    "Nektar_Impact_LX.map": ("nektar-impact-lx", "Nektar", "Impact LX",
                             "keyboard", ["impact lx"], 1, None),
    "Nektar_Panorama.map": ("nektar-panorama", "Nektar", "Panorama",
                            "keyboard", ["panorama"], 1, None),
    "Novation Impulse 49.map": ("novation-impulse-49", "Novation",
                                "Impulse 49", "keyboard", ["impulse 49"],
                                1, None),
    "Novation_Impulse61.map": ("novation-impulse-61", "Novation",
                               "Impulse 61", "keyboard", ["impulse 61"],
                               1, "Alexandre Prokoudine"),
    "Novation_LaunchKey25.map": ("novation-launchkey-25", "Novation",
                                 "Launchkey 25", "keyboard",
                                 ["launchkey 25"], 1, None),
    "Novation_LaunchKey49.map": ("novation-launchkey-49", "Novation",
                                 "Launchkey 49", "keyboard",
                                 ["launchkey 49"], 1, None),
    "Roland_A-30.map": ("roland-a-30", "Roland", "A-30", "keyboard",
                        ["roland a-30", "a-30"], 1, None),
    "Roland_SI-24.map": ("roland-si-24", "Roland", "SI-24", "surface",
                         ["si-24"], None, None),
    "Roland_V_Studio_20.map": ("roland-v-studio-20", "Roland",
                               "V-Studio 20", "surface", ["v-studio 20"],
                               None, None),
    "Yamaha_KX25.map": ("yamaha-kx25", "Yamaha", "KX25", "keyboard",
                        ["kx25"], 1, "Gerard Aberkrom"),
    "akai-mpd-32.map": ("akai-mpd32", "Akai", "MPD32", "pads",
                        ["mpd32", "mpd 32"], None, "samtuke"),
    "bcf2000.map": ("behringer-bcf2000", "Behringer", "BCF2000", "surface",
                    ["bcf2000"], None, "Sylvain Robitaille"),
    "donnerdmk25.map": ("donner-dmk25", "Donner", "DMK25", "keyboard",
                        ["dmk25"], 1, None),
    "m-audio-keystation88.map": ("m-audio-keystation-88", "M-Audio",
                                 "Keystation 88", "keyboard",
                                 ["keystation 88"], 1, None),
    "m-audio_oxygen25.map": ("m-audio-oxygen-25", "M-Audio", "Oxygen 25",
                             "keyboard", ["oxygen 25"], 1, None),
    "m-audio_oxygen8v2.map": ("m-audio-oxygen-8-v2", "M-Audio",
                              "Oxygen 8 v2", "keyboard", ["oxygen 8"],
                              1, None),
    "xboard-61.map": ("e-mu-xboard-61", "E-MU", "Xboard 61", "keyboard",
                      ["xboard 61", "xboard61"], 1, None),
}

# filename -> why it produces no map (one map per device; see docstring)
SKIP = {
    "AKAI_APCmini_mk2.map": "covered richer by open-audiovisual akai-apc-mini-mk2",
    "AKAI_MIDIMix_EQ_Mode.map": "alternate mode; covered by open-audiovisual akai-midimix",
    "AKAI_MIDIMix_Normal_Mode.map": "covered richer by open-audiovisual akai-midimix",
    "AKAI_MPK225_Plugins.map": "alternate preset of akai-mpk225",
    "AKAI_MPKmini_mk3.map": "covered richer by open-audiovisual akai-mpk-mini-mk3",
    "Arturia_KeyLab49.map": "already in library as arturia-keylab-mk-1 (Mixxx)",
    "Arturia_MiniLab_3.map": "covered richer by open-audiovisual arturia-minilab3",
    "GenericMIDI.map": "empty generic template; generic-keyboard/generic-pads exist",
    "Korg_nanoKONTROL.map": "already in library as korg-nanokontrol (Mixxx)",
    "Korg_nanoKONTROL2.map": "already in library as korg-nanokontrol2 (Mixxx)",
    "Korg_nanoKONTROL2_With_Master.map": "alternate preset of korg-nanokontrol2",
    "Korg_nanoKONTROL_Master.map": "alternate preset of korg-nanokontrol",
    "Novation_LaunchControl_XL.map":
        "covered richer by open-audiovisual novation-launch-control-xl-mk2",
    "bcf2000_mackie.map": "alternate Mackie mode of behringer-bcf2000",
    "m-audio-oxygen61v3.map": "duplicate of M-Audio_Oxygen61v3.map",
    "m-audio_oxygen25_3rdGen.map": "alternate generation preset of m-audio-oxygen-25",
    "midikb_wiimote.map": "WiiMote via midikb, not a MIDI controller",
}


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-") or "control"


def strip_of(token):
    """Ardour strip token (B3, S1, 3, master) -> 1-based strip or None."""
    m = re.fullmatch(r"[BS]?(\d+)", token or "")
    return int(m.group(1)) if m else None


def target_for(binding):
    """Reborn target dict or None (unbound) for one Ardour binding."""
    uri = " ".join((binding.get("uri") or "").split())
    function = binding.get("function") or ""
    action = binding.get("action") or ""
    name = function or action

    if name in ("transport-roll", "Transport/Roll"):
        return {"function": "transport.play"}
    if name in ("transport-stop", "Transport/Stop"):
        return {"function": "transport.stop"}
    if name in ("toggle-rec-enable", "rec-enable", "Transport/Record",
                "Transport/record-roll"):
        return {"function": "transport.record"}
    if name in ("loop-toggle", "Transport/Loop"):
        return {"function": "loop.toggle"}
    if name == "Transport/ToggleRoll":
        return {"function": "transport.play_toggle"}
    m = re.fullmatch(r"Cues/trigger-cue-(\d+)", name)
    if m:
        return {"function": "pattern.select", "index": int(m.group(1))}

    parts = uri.split()
    if not parts:
        return None
    head, args = parts[0].lstrip("/"), parts[1:]
    if head == "bus/gain" and args[:1] == ["master"]:
        return {"function": "mixer.master"}
    if head in ("route/gain", "route/pan", "route/pandirection",
                "route/trim") and args:
        strip = strip_of(args[0])
        if strip is None or strip > len(INSTRUMENTS):
            return None  # past the fifth instrument: Learn, not a guess
        param = "level" if head in ("route/gain", "route/trim") else "pan"
        return {"function": "mixer.channel",
                "instrument": INSTRUMENTS[strip - 1], "param": param}
    if head == "route/send/gain" and len(args) >= 2 and args[1].isdigit():
        return {"function": "fx.data", "index": int(args[1]) - 1}
    if head == "route/plugin/parameter" and len(args) >= 3 \
            and args[2].isdigit():
        return {"function": "fx.data", "index": int(args[2]) - 1}
    m = re.fullmatch(r"route/eq/gain/(\d+)", head)
    if m:  # DDX3216-style 4-band EQ: low / mid / mid / high
        param = ["low", "mid", "mid", "high"][min(int(m.group(1)), 3)]
        return {"function": "instrument.param",
                "instrument": "focused", "param": param}
    if head == "route/filter/low/freq":
        return {"function": "instrument.param",
                "instrument": "focused", "param": "low"}
    if head == "route/filter/hi/freq":
        return {"function": "instrument.param",
                "instrument": "focused", "param": "high"}
    return None


def midi_of(binding):
    """(midi dict, type, behavior, relative) or (None, reason)."""
    channel = binding.get("channel")
    channel = int(channel) if channel and channel.lstrip("-").isdigit() \
        else None

    def chan_ok():
        return channel is not None and 1 <= channel <= 16

    for attr, relative in (("enc-b", "offset64"),
                           ("enc-2", "twos_complement"),
                           ("enc-r", "sign_magnitude"),
                           ("enc-l", "sign_magnitude")):
        if binding.get(attr) is not None:
            if not chan_ok():
                return None, "channel outside 1..16"
            return ({"type": "cc", "channel": channel,
                     "number": int(binding.get(attr))},
                    "encoder", "relative", relative)
    if binding.get("ctl") is not None or binding.get("ctl-dial") is not None:
        if not chan_ok():
            return None, "channel outside 1..16"
        number = int(binding.get("ctl") or binding.get("ctl-dial"))
        # A ctl bound to a button-like function is a button, not a knob.
        name = binding.get("function") or binding.get("action") or ""
        uri = binding.get("uri") or ""
        if name or re.search(r"/(solo|mute|recenable)\b", uri):
            return ({"type": "cc", "channel": channel, "number": number},
                    "button", "momentary", None)
        return ({"type": "cc", "channel": channel, "number": number},
                "knob", "absolute", None)
    if binding.get("note") is not None:
        if not chan_ok():
            return None, "channel outside 1..16"
        return ({"type": "note", "channel": channel,
                 "number": int(binding.get("note"))},
                "button", "momentary", None)
    if binding.get("pb") is not None:
        if not chan_ok():
            return None, "channel outside 1..16"
        return ({"type": "pitch_bend", "channel": channel},
                "fader", "absolute", None)
    if binding.get("msg") is not None:
        raw = [int(b, 16) for b in binding.get("msg").split()]
        if len(raw) >= 2 and raw[0] & 0xF0 in (0xB0, 0x90, 0x80):
            kind = "cc" if raw[0] & 0xF0 == 0xB0 else "note"
            return ({"type": kind, "channel": (raw[0] & 0x0F) + 1,
                     "number": raw[1]},
                    "button", "momentary", None)
        return None, "system realtime / raw msg"
    if binding.get("pgm") is not None:
        return None, "program change (no binding type in format v1)"
    if binding.get("sysex") is not None:
        return None, "sysex (no binding type in format v1)"
    return None, "no recognizable MIDI message"


def label_of(binding):
    uri = " ".join((binding.get("uri") or "").split())
    name = binding.get("function") or binding.get("action") or ""
    return uri or name or "control"


def convert(path, spec):
    map_id, manufacturer, model, kind, patterns, key_channel, author = spec
    root = ET.parse(path).getroot()
    controls, used_ids, bound = [], set(), {}
    stats = {"bound": 0, "unbound": 0, "skipped": {}}

    def add(control):
        base, cid, n = control["id"], control["id"], 2
        while cid in used_ids:
            cid = f"{base}-{n}"
            n += 1
        control["id"] = cid
        used_ids.add(cid)
        controls.append(control)
        return control

    for binding in root.findall(".//Binding"):
        try:
            parsed = midi_of(binding)
        except (TypeError, ValueError):
            stats["skipped"]["invalid number"] = \
                stats["skipped"].get("invalid number", 0) + 1
            continue
        if parsed[0] is None:
            reason = parsed[1]
            stats["skipped"][reason] = stats["skipped"].get(reason, 0) + 1
            continue
        midi, ctype, behavior, relative = parsed
        if midi.get("number", 0) > 127:
            stats["skipped"]["number outside 0..127"] = \
                stats["skipped"].get("number outside 0..127", 0) + 1
            continue
        label = label_of(binding)
        control = {"id": slug(label), "label": label, "type": ctype,
                   "midi": midi}
        if behavior != "absolute":
            control["behavior"] = behavior
        if relative:
            control["relative"] = relative
        if behavior == "absolute" and ctype in ("knob", "fader"):
            control["takeover"] = True
        target = target_for(binding)
        key = json.dumps(midi, sort_keys=True)
        if target and key in bound:
            # One toggle button bound to play+stop (or rec on+off) in
            # Ardour: merge into the toggle function, drop the second.
            first = bound[key]
            pair = {first["target"]["function"], target["function"]}
            if pair == {"transport.play", "transport.stop"}:
                first["target"] = {"function": "transport.play_toggle"}
                first["label"] += " / transport-stop"
                continue
            if pair == {"transport.record"}:
                continue
            target = None  # a second bound control would fight
        if target:
            control["target"] = target
            bound[key] = control
            stats["bound"] += 1
        else:
            stats["unbound"] += 1
        add(control)

    if key_channel:
        standard = [
            ("keys", "KEYS", "keys",
             {"type": "note_range", "channel": key_channel,
              "low": 0, "high": 127},
             {"function": "live_notes", "instrument": "focused"}),
            ("pitch-bend", "PITCH BEND", "knob",
             {"type": "pitch_bend", "channel": key_channel},
             {"function": "live_bend", "instrument": "focused"}),
            ("mod-wheel", "MOD WHEEL (CC 1)", "knob",
             {"type": "cc", "channel": key_channel, "number": 1},
             {"function": "live_mod", "instrument": "focused"}),
            ("sustain", "SUSTAIN PEDAL (CC 64)", "button",
             {"type": "cc", "channel": key_channel, "number": 64},
             {"function": "live_sustain", "instrument": "focused"}),
        ]
        for cid, label, ctype, midi, target in standard:
            key = json.dumps(midi, sort_keys=True)
            if key in bound:
                continue  # the .map binds this message; it wins
            existing = next((c for c in controls
                             if json.dumps(c["midi"], sort_keys=True) == key),
                            None)
            if existing is not None:
                existing["target"] = target
                existing["label"] = label
                bound[key] = existing
                stats["bound"] += 1
                stats["unbound"] -= 1
                continue
            control = {"id": cid, "label": label, "type": ctype,
                       "midi": midi, "target": target}
            if ctype == "button":
                control["behavior"] = "momentary"
            add(control)
            bound[key] = control
            stats["bound"] += 1

    credit = (f"Ardour MIDI binding map by {author}; "
              if author else "Ardour MIDI binding map; ")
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
            "name": f"Ardour MIDI binding map ({path.name})",
            "url": "https://github.com/Ardour/ardour/tree/master/share/midi_maps",
            "license": "GPL-2.0-or-later",
            "credit": credit + "mapping data converted, no Ardour code copied",
            "confidence": "community",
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
    for path in sorted(src.iterdir()):
        if path.suffix not in (".map", "") or path.name == "wscript":
            continue
        if path.name in SKIP:
            skipped.append((path.name, SKIP[path.name]))
            continue
        spec = DEVICES.get(path.name)
        if spec is None:
            skipped.append((path.name, "not in the device table"))
            continue
        dest = out / f"{spec[0]}.json"
        if dest.exists():
            collisions.append((path.name, spec[0]))
            continue
        controller_map, stats = convert(path, spec)
        dest.write_text(json.dumps(controller_map, indent=1,
                                   ensure_ascii=False) + "\n")
        written.append((spec[0], len(controller_map["controls"]), stats))
    for map_id, count, stats in written:
        extra = ", ".join(f"{n} {r}" for r, n in
                          sorted(stats["skipped"].items()))
        print(f"wrote {map_id}: {count} controls "
              f"({stats['bound']} bound, {stats['unbound']} unbound"
              + (f"; skipped {extra}" if extra else "") + ")")
    for name, map_id in collisions:
        print(f"collision, kept existing: {name} -> {map_id}")
    for name, reason in skipped:
        print(f"skipped {name}: {reason}")
    print(f"ardour: {len(written)} new maps, {len(collisions)} collisions, "
          f"{len(skipped)} skipped")


if __name__ == "__main__":
    main()
