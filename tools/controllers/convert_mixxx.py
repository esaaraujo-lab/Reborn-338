#!/usr/bin/env python3
"""Convert Mixxx controller presets (.midi.xml) to Reborn controller maps.

The mapping *data* (which physical control sends which MIDI message)
is converted; no Mixxx JavaScript is copied or needed. Mixxx is
GPL-2.0-or-later (see its COPYING); Reborn 338 is GPL-3.0-only, and
every converted map credits the Mixxx preset and its author.

Function translation is deliberately conservative and has no DJ
mode: deck 1/2 become instance A/B, play/tempo/volume/EQ/filter/jog/
loop/hotcue become the Reborn performance functions, and DJ-only
controls (cue/pre-listen, crossfader, sync button, scratch) are kept
in the map *unbound* — known hardware, available for MIDI Learn,
never silently bound to a guess.

Usage: convert_mixxx.py MIXXX_RES_CONTROLLERS_DIR OUT_MAPS_DIR
Writes one JSON per preset and prints a conversion report.
"""

import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

# Mixxx group -> Reborn instance. Decks 3/4 act on the focused
# instance (the Live PA has two); the standalone ignores the field.
def instance_of(group):
    if "Channel1" in group or group in ("[Deck1]",):
        return "a"
    if "Channel2" in group or group in ("[Deck2]",):
        return "b"
    if "Channel3" in group or "Channel4" in group:
        return "focused"
    return None


def target_for(group, key):
    """(function, extra-fields) or None for unbound (DJ-only/unknown)."""
    inst = instance_of(group)
    deck = {"instance": inst} if inst else {}
    if key == "play":
        return ("transport.play_toggle", deck)
    if key in ("rate", "rateRange"):
        return ("tempo.master", deck)
    if key in ("rate_temp_up", "rate_perm_up", "rate_temp_up_small"):
        return ("tempo.nudge", {**deck, "param": "up"})
    if key in ("rate_temp_down", "rate_perm_down", "rate_temp_down_small"):
        return ("tempo.nudge", {**deck, "param": "down"})
    if key == "volume":
        return ("instance.volume", deck)
    if key == "pregain":
        return ("mixer.channel", {**deck, "param": "level", "instrument": "focused"})
    if key == "cue_set":
        return ("instrument.pattern_on_off", deck)
    if key in ("back", "SelectPrevTrack"):
        return ("instance.load_prev", deck or {"instance": "focused"})
    if key in ("fwd", "SelectNextTrack"):
        return ("instance.load_next", deck or {"instance": "focused"})
    if key in ("filterLow", "filterMid", "filterHigh"):
        return ("instrument.param",
                {**deck, "instrument": "focused",
                 "param": key[len("filter"):].lower()})
    if key in ("filterLowKill", "filterMidKill", "filterHighKill"):
        return ("mixer.mute_focused",
                {**deck, "param": key[len("filter"):-len("Kill")].lower()})
    if key == "bpm_tap":
        return ("transport.tap_tempo", {})
    if key in ("start_play", "start_stop"):
        return ("transport.play_toggle", deck)
    if key == "stop":
        return ("transport.stop", deck)
    if key in ("reloop_exit", "reloop_andstop"):
        return ("transport.retrigger", deck)
    if key in ("loop_enabled", "loop_in", "loop_out", "loop_remove"):
        return ("loop.toggle", deck)
    m = re.fullmatch(r"hotcue_(\d+)_activate", key)
    if m:
        return ("pattern.select", {**deck, "index": int(m.group(1)) - 1})
    m = re.fullmatch(r"beatloop_([\d.]+)_toggle", key)
    if m:
        return ("loop.toggle", deck)
    if key in ("jog", "wheel", "scratch", "jog_touch"):
        return ("jog", deck)
    if key == "super1" and "QuickEffect" in group:
        return ("instrument.param",
                {**deck, "instrument": "focused", "param": "filter"})
    if "Equalizer" in group:
        param = {"parameter1": "low", "parameter2": "mid",
                 "parameter3": "high"}.get(key)
        if param:
            return ("instrument.param",
                    {**deck, "instrument": "focused", "param": param})
    if "EffectUnit" in group:
        m = re.fullmatch(r"parameter(\d+)", key)
        if m:
            return ("fx.data", {"index": int(m.group(1)) - 1})
        if key in ("enabled", "mix"):
            return ("fx.toggle", {})
    if group == "[Master]":
        if key == "gain":
            return ("mixer.master", {})
        if key == "headGain":
            return None  # headphones: DJ pre-listen, unbound
    if group == "[Library]":
        if key in ("MoveUp", "MoveVertical"):
            return ("instance.load_prev", {"instance": "focused"})
        if key in ("MoveDown",):
            return ("instance.load_next", {"instance": "focused"})
        if key in ("LoadSelectedTrack", "LoadSelectedTrackAndPlay"):
            return ("instance.load_next", {"instance": "focused"})
    if re.fullmatch(r"sampler_?\d*_activate|Sampler\d+", key) or \
            re.fullmatch(r"\[Sampler\d+\]", group) and key == "play":
        return ("live_notes", {"instrument": "707"})
    # DJ-only or unknown: cue/pre-listen, crossfader, sync, key lock,
    # pitch bend of a deck, effects meta, script bindings, ...
    return None


MANUFACTURERS = [
    "Allen and Heath", "American Audio", "DJ TechTools", "DJ-Tech",
    "Native Instruments", "Pioneer DJ", "Reloop", "Hercules", "Behringer",
    "Numark", "Denon", "Akai", "Arturia", "Novation", "Korg", "Roland",
    "Yamaha", "M-Audio", "Gemini", "Electrix", "FaderFox", "Icon",
    "Intech", "Evolution", "Stanton", "Vestax", "Traktor", "Pioneer",
]


def split_name(name):
    for maker in MANUFACTURERS:
        if name.lower().startswith(maker.lower()):
            return maker, name[len(maker):].strip(" -") or name
    parts = name.split(None, 1)
    return parts[0], parts[1] if len(parts) > 1 else name


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def kind_of(name):
    low = name.lower()
    if any(k in low for k in ("keylab", "launchkey", "oxygen", "keystation",
                              "minilab", "keyboard", "komplete kontrol")):
        return "keyboard"
    if any(k in low for k in ("mpd", "lpd", "midi fighter", "launchpad",
                              "maschine", "pad")):
        return "pads"
    return "controller"


def parse_int(text):
    text = (text or "").strip()
    return int(text, 16) if text.lower().startswith("0x") else int(text)


def convert(path):
    tree = ET.parse(path)
    root = tree.getroot()
    info = root.find("info")
    name = (info.findtext("name") or path.stem.replace(".midi", "")).strip()
    author = (info.findtext("author") or "the Mixxx community").strip()
    manufacturer, model = split_name(name)
    patterns = []
    controls = []
    seen_bound = set()
    used_ids = set()
    stats = {"bound": 0, "unbound": 0, "script": 0, "skipped": 0}

    for controller in root.findall("controller"):
        cid = controller.get("id", "")
        if cid:
            patterns.append(cid.lower())
        # LED outputs first, so play buttons can carry their LED.
        leds = {}
        outputs = controller.find("outputs")
        if outputs is not None:
            for out in outputs.findall("output"):
                try:
                    status = parse_int(out.findtext("status"))
                    midino = parse_int(out.findtext("midino"))
                except (TypeError, ValueError):
                    continue
                group = (out.findtext("group") or "").strip()
                key = (out.findtext("key") or "").strip()
                leds[(group, key)] = (status, midino)

        controls_el = controller.find("controls")
        if controls_el is None:
            continue
        for el in controls_el.findall("control"):
            try:
                status = parse_int(el.findtext("status"))
                midino = parse_int(el.findtext("midino"))
            except (TypeError, ValueError):
                stats["skipped"] += 1
                continue
            group = (el.findtext("group") or "").strip()
            key = (el.findtext("key") or "").strip()
            options = [o.tag for o in el.find("options")] \
                if el.find("options") is not None else []
            channel = (status & 0x0F) + 1
            kind_byte = status & 0xF0
            if kind_byte == 0xB0:
                midi = {"type": "cc", "channel": channel, "number": midino}
            elif kind_byte in (0x90, 0x80):
                midi = {"type": "note", "channel": channel, "number": midino}
            elif kind_byte == 0xE0:
                midi = {"type": "pitch_bend", "channel": channel}
            else:
                stats["skipped"] += 1
                continue
            if not (0 <= midino <= 127):
                stats["skipped"] += 1
                continue

            if "button" in options or kind_byte in (0x90, 0x80):
                ctype, behavior = "button", "momentary"
            elif any(o in options for o in ("rot64", "rot64inv", "spread64")):
                ctype, behavior = "jog", "relative"
            elif "rotary" in options:
                ctype, behavior = "encoder", "relative"
            else:
                ctype, behavior = "knob", "absolute"

            label = (el.findtext("description") or "").strip() \
                or f"{group} {key}".strip()
            base_id = slug(f"{group}-{key}") or "control"
            cid2, n = base_id, 2
            while cid2 in used_ids:
                cid2 = f"{base_id}-{n}"
                n += 1
            used_ids.add(cid2)

            control = {"id": cid2, "label": label, "type": ctype, "midi": midi}
            if behavior != "absolute":
                control["behavior"] = behavior
            if behavior == "relative":
                control["relative"] = "offset64"
            if "soft-takeover" in options:
                control["takeover"] = True

            target = None
            if "script-binding" in options:
                stats["script"] += 1
            else:
                target = target_for(group, key)
            if target:
                function, extra = target
                msg_key = json.dumps(midi, sort_keys=True)
                if msg_key in seen_bound:
                    target = None  # a second bound control would fight
                else:
                    seen_bound.add(msg_key)
                    control["target"] = {"function": function, **extra}
                    stats["bound"] += 1
            if not target:
                stats["unbound"] += 1

            led = leds.get((group, key))
            if led and key == "play":
                lstatus, lmidino = led
                lchannel = (lstatus & 0x0F) + 1
                ltype = "cc" if (lstatus & 0xF0) == 0xB0 else "note"
                if 0 <= lmidino <= 127:
                    control["led"] = {
                        "midi": {"type": ltype, "channel": lchannel,
                                 "number": lmidino},
                        "on": 127, "off": 0,
                    }
            controls.append(control)

    if not controls:
        return None, stats
    # Port patterns: the preset's controller id(s) and the device
    # name, normalized the way operating systems show them. A
    # pattern must identify the model: brand-only or family-only
    # ids from the preset ("Pioneer", "DJ", "Mixtrack") are dropped,
    # or an unknown device of a known brand would download this
    # map instead of taking the generic path.
    family_only = {"dj", "cmd", "mixtrack", "djcontrol", "djconsole",
                   "kaoss", "network", "usb audio device",
                   "usb audio device (2)"}
    patterns.append(name.lower())
    patterns.append(slug(name).replace("-", " "))
    patterns = sorted({p.strip() for p in patterns if p.strip()
                       and p.strip() != manufacturer.strip().lower()
                       and p.strip() not in family_only})
    device_id = slug(name)
    return {
        "format": "reborn-controller-map",
        "version": 1,
        "id": device_id,
        "name": name,
        "manufacturer": manufacturer,
        "model": model,
        "kind": kind_of(name),
        "match": {"port_patterns": patterns},
        "source": {
            "name": f"Mixxx mapping preset ({path.name})",
            "url": "https://github.com/mixxxdj/mixxx/tree/main/res/controllers",
            "license": "GPL-2.0-or-later",
            "credit": f"Mixxx mapping by {author}; mapping data converted, "
                      "no Mixxx code copied",
            "confidence": "community",
        },
        "controls": controls,
    }, stats


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    total = {"maps": 0, "bound": 0, "unbound": 0, "script": 0, "skipped": 0}
    names = []
    for path in sorted(src.glob("*.midi.xml")):
        try:
            device_map, stats = convert(path)
        except ET.ParseError as e:
            print(f"SKIP {path.name}: {e}")
            continue
        if device_map is None:
            print(f"SKIP {path.name}: no controls")
            continue
        (out / f"{device_map['id']}.json").write_text(
            json.dumps(device_map, indent=1, ensure_ascii=False) + "\n")
        total["maps"] += 1
        for k in ("bound", "unbound", "script", "skipped"):
            total[k] += stats[k]
        names.append(device_map["name"])
    print(json.dumps(total, indent=1))
    print("\n".join(names))


if __name__ == "__main__":
    main()
