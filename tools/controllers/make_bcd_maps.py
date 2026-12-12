#!/usr/bin/env python3
"""Hand-authored maps: the Behringer BCD3000/BCD2000 (from the
manufacturers' manuals, the same table the app's built-in BCD map
uses) and the generic fallbacks (keyboard / pads / surface).

The BCDs are ordinary market controllers in the library; no personal
configuration is in these files. DJ-only hardware (CUE pre-listen,
crossfader, SYNC button) is listed unbound — no DJ mode.

Usage: make_bcd_maps.py OUT_MAPS_DIR
"""

import json
import sys
from pathlib import Path


def cc(number):
    return {"type": "cc", "channel": 1, "number": number}


def note(number):
    return {"type": "note", "channel": 1, "number": number}


def knob(cid, label, number, target=None, takeover=True):
    c = {"id": cid, "label": label, "type": "knob", "midi": cc(number)}
    if takeover:
        c["takeover"] = True
    if target:
        c["target"] = target
    return c


def button(cid, label, number, target=None, led_cc=None):
    c = {"id": cid, "label": label, "type": "button", "midi": note(number),
         "behavior": "momentary"}
    if target:
        c["target"] = target
    if led_cc is not None:
        c["led"] = {"midi": cc(led_cc), "on": 127, "off": 0}
    return c


def bcd(model):
    # PLAY/CUE swap between the models (the manuals' table).
    play = {"a": 18, "b": 26} if model == "BCD3000" else {"a": 19, "b": 27}
    cue = {"a": 19, "b": 27} if model == "BCD3000" else {"a": 18, "b": 26}
    controls = [
        knob("pitch_a", "PITCH A (master tempo)", 11,
             {"function": "tempo.master"}),
        knob("pitch_b", "PITCH B (shuffle)", 12, {"function": "shuffle"}),
        knob("volume_a", "VOLUME A", 0,
             {"function": "instance.volume", "instance": "a"}),
        knob("volume_b", "VOLUME B", 2,
             {"function": "instance.volume", "instance": "b"}),
        knob("crossfader", "CROSSFADER (unbound: no DJ mode)", 1,
             takeover=False),
        knob("gain_a", "GAIN A", 6,
             {"function": "mixer.channel", "instance": "a",
              "instrument": "focused", "param": "level"}),
        knob("gain_b", "GAIN B", 10,
             {"function": "mixer.channel", "instance": "b",
              "instrument": "focused", "param": "level"}),
    ]
    for side, base in (("a", 3), ("b", 7)):
        for i, param in enumerate(("low", "mid", "high")):
            controls.append(knob(
                f"rot_{param}_{side}", f"{param.upper()} {side.upper()}",
                base + i,
                {"function": "instrument.param", "instance": side,
                 "instrument": "focused", "param": param}))
    for i in range(4):
        controls.append(knob(f"fx_data_{i + 1}", f"FX DATA {i + 1}",
                             13 + i, {"function": "fx.data", "index": i}))
    controls.append(knob("phones_mix", "PHONES MIX (unbound)", 17,
                         takeover=False))
    for side, number in (("a", 19), ("b", 18)):
        controls.append({
            "id": f"jog_{side}", "label": f"JOG {side.upper()}",
            "type": "jog", "midi": cc(number), "behavior": "relative",
            "relative": "offset64",
            "target": {"function": "jog", "instance": side}})
    for side in ("a", "b"):
        controls.append(button(
            f"play_{side}", f"PLAY {side.upper()}", play[side],
            {"function": "transport.play_toggle", "instance": side},
            led_cc=18 if side == "a" else 10))
        controls.append(button(
            f"cue_{side}", f"CUE {side.upper()} (unbound: no DJ mode)",
            cue[side], led_cc=17 if side == "a" else 9))
    rows = [
        ("load_prev_a", "LOAD PREV A", 0, "instance.load_prev", "a"),
        ("load_next_a", "LOAD NEXT A", 1, "instance.load_next", "a"),
        ("load_prev_b", "LOAD PREV B", 6, "instance.load_prev", "b"),
        ("load_next_b", "LOAD NEXT B", 7, "instance.load_next", "b"),
        ("pattern_on_off_a", "SET CUE A (pattern on/off)", 4,
         "instrument.pattern_on_off", "a"),
        ("retrigger_a", "RELOOP A", 5, "transport.retrigger", "a"),
        ("loop_a", "SET LOOP A", 15, "loop.toggle", "a"),
        ("pattern_on_off_b", "SET CUE B (pattern on/off)", 10,
         "instrument.pattern_on_off", "b"),
        ("retrigger_b", "RELOOP B", 11, "transport.retrigger", "b"),
        ("loop_b", "SET LOOP B", 23, "loop.toggle", "b"),
    ]
    for cid, label, number, function, side in rows:
        controls.append(button(cid, label, number,
                               {"function": function, "instance": side}))
    for cid, label, number, side, direction in [
            ("nudge_down_a", "BEND - A", 2, "a", "down"),
            ("nudge_up_a", "BEND + A", 3, "a", "up"),
            ("nudge_down_b", "BEND - B", 8, "b", "down"),
            ("nudge_up_b", "BEND + B", 9, "b", "up")]:
        controls.append(button(cid, label, number,
                               {"function": "tempo.nudge", "instance": side,
                                "param": direction}))
    for side, base in (("a", 12), ("b", 20)):
        for i, param in enumerate(("low", "mid", "high")):
            controls.append(button(
                f"kill_{param}_{side}", f"KILL {param.upper()} {side.upper()}",
                base + i,
                {"function": "mixer.mute_focused", "instance": side,
                 "param": param}))
    controls += [
        button("sync_a", "SYNC A (unbound: sync is automatic)", 16),
        button("sync_b", "SYNC B (unbound: sync is automatic)", 24),
        button("scratch_a", "SCRATCH A", 17,
               {"function": "jog", "instance": "a", "param": "scratch"}),
        button("scratch_b", "SCRATCH B", 25,
               {"function": "jog", "instance": "b", "param": "scratch"}),
        button("key", "KEY (unbound)", 28),
        button("fx_on", "FX ON (unbound)", 31),
        button("focus_next", "FX DOWN (next instrument)", 32,
               {"function": "instrument.focus_next"}),
        button("focus_prev", "FX UP (previous instrument)", 33,
               {"function": "instrument.focus_prev"}),
        button("focus_home", "ACTION (303-1 / tap)", 34,
               {"function": "instrument.focus_home"}),
        button("focus_a", "CUE SELECT A (focus instance A)", 35,
               {"function": "instance.focus", "instance": "a"}),
        button("focus_b", "CUE SELECT B (focus instance B)", 36,
               {"function": "instance.focus", "instance": "b"}),
    ]
    return {
        "format": "reborn-controller-map", "version": 1,
        "id": f"behringer-{model.lower()}",
        "name": f"Behringer {model}",
        "manufacturer": "Behringer", "model": model, "kind": "controller",
        "match": {"port_patterns": [model.lower(),
                                    f"bcd {model[3:]}"],
                  # BCD3000 1397:00bf (Windows driver hardware id),
                  # BCD2000 1397:00bd (Linux kernel snd-bcd2000).
                  "usb": [{"vid": "0x1397",
                           "pid": "0x00bf" if model == "BCD3000"
                           else "0x00bd"}],
                  "any_channel": True,
                  # The manual-verified map wins any recognition
                  # tie over community variant maps.
                  "priority": 10},
        "source": {
            "name": f"Behringer {model} manual MIDI table",
            "url": "https://www.behringer.com/",
            "license": "manufacturer documentation (mapping data)",
            "credit": "Behringer manual; table as used by the app's "
                      "built-in BCD map",
            "confidence": "verified",
        },
        "controls": controls,
    }


def generic_keyboard():
    return {
        "format": "reborn-controller-map", "version": 1,
        "id": "generic-keyboard", "name": "Generic MIDI keyboard",
        "manufacturer": "Generic", "model": "Keyboard", "kind": "keyboard",
        "match": {"port_patterns": ["keyboard", "keystation", "oxygen",
                                    "launchkey", "keylab", "minilab",
                                    "komplete kontrol", "a-series",
                                    "v49", "v61", "impact"]},
        "source": {
            "name": "Reborn generic template",
            "url": "https://github.com/esaaraujo-lab/Reborn-338/tree/main/controllers",
            "license": "GPL-3.0-only",
            "credit": "Reborn 338 project",
            "confidence": "verified",
        },
        "controls": [
            {"id": "keys", "label": "KEYS", "type": "keys",
             "midi": {"type": "note_range", "channel": 1, "low": 0,
                      "high": 127},
             "target": {"function": "live_notes", "instrument": "focused"}},
            {"id": "pitch_bend", "label": "PITCH BEND", "type": "knob",
             "midi": {"type": "pitch_bend", "channel": 1},
             "target": {"function": "live_bend", "instrument": "focused"}},
            knob("mod_wheel", "MOD WHEEL", 1,
                 {"function": "live_mod", "instrument": "focused"},
                 takeover=False),
            knob("sustain", "SUSTAIN PEDAL", 64,
                 {"function": "live_sustain", "instrument": "focused"},
                 takeover=False),
            knob("volume", "VOLUME", 7,
                 {"function": "instance.volume", "instance": "focused"}),
        ],
    }


def generic_pads():
    controls = [{
        "id": "pads", "label": "PADS", "type": "pad",
        "midi": {"type": "note_range", "channel": 10, "low": 36, "high": 51},
        "target": {"function": "live_notes", "instrument": "909"},
    }]
    for i in range(8):
        controls.append(knob(
            f"knob_{i + 1}", f"KNOB {i + 1}", 16 + i,
            {"function": "fx.data", "index": i % 4}))
    return {
        "format": "reborn-controller-map", "version": 1,
        "id": "generic-pads", "name": "Generic pad controller",
        "manufacturer": "Generic", "model": "Pads", "kind": "pads",
        "match": {"port_patterns": ["mpd", "lpd", "pad", "maschine",
                                    "launchpad", "beatstep"]},
        "source": {
            "name": "Reborn generic template",
            "url": "https://github.com/esaaraujo-lab/Reborn-338/tree/main/controllers",
            "license": "GPL-3.0-only",
            "credit": "Reborn 338 project",
            "confidence": "verified",
        },
        "controls": controls,
    }


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for device_map in (bcd("BCD3000"), bcd("BCD2000"),
                       generic_keyboard(), generic_pads()):
        (out / f"{device_map['id']}.json").write_text(
            json.dumps(device_map, indent=1, ensure_ascii=False) + "\n")
        print(device_map["id"], len(device_map["controls"]), "controls")


if __name__ == "__main__":
    main()
