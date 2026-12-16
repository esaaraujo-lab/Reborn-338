#!/usr/bin/env python3
"""Best Reborn patch for keyboard/pad/knob-surface maps.

Converters know the hardware messages but often cannot know what a
generic knob/button should do in Reborn.  This deterministic pass
keeps every curated/semantic binding, recovers converter-generated
duplicate ``fx.data`` bindings, and fills still-unbound controls in
physical order with the most useful Reborn functions: both complete
303 knob rows first, then tempo/shuffle/master, mixer, drum voices,
dedicated/master FX and studio knobs; pads/buttons get patterns,
transport, focus and toggles.  DJ-only labels stay unbound (no DJ
mode), duplicate messages keep at most one bound control, and any
surplus stays available for Learn.  Idempotent.

Usage: best_patch.py CONTROLLERS_DIR [--check]
"""
import json
import re
import sys
from pathlib import Path

INSTRUMENTS = ("303-1", "303-2", "808", "909", "707")
DJ_WORDS = ("crossfader", "cue", "sync", "phones", "headphone",
            "head gain", "keylock", "scratch", "vinyl", "brake")
PLACEHOLDER = re.compile(r"-midi-0x[0-9a-f]+-", re.I)


def target(function, instrument=None, param=None, index=None,
           instance=None):
    t = {"function": function}
    if instance:
        t["instance"] = instance
    if instrument:
        t["instrument"] = instrument
    if param:
        t["param"] = param
    if index is not None:
        t["index"] = index
    return t


def continuous_queue():
    q = []
    for inst in ("303-1", "303-2"):
        for p in ("cutoff", "resonance", "env_mod", "decay", "accent",
                  "tune"):
            q.append(target("instrument.param", inst, p))
    q += [target("tempo.master"), target("shuffle"),
          target("mixer.master")]
    for field in ("level", "pan", "delay_send", "distortion",
                  "reverb_send"):
        for inst in INSTRUMENTS:
            q.append(target("mixer.channel", inst, field))
    voices = {
        "808": ("bd_level", "sd_level", "oh_level", "accent",
                "bd_decay", "sd_snappy", "sd_tone", "cy_level",
                "ch_level", "cp_level", "rs_level", "cb_level"),
        "909": ("bd_level", "sd_level", "hh_level", "accent",
                "bd_decay", "sd_snappy", "bd_tune", "sd_tone",
                "oh_decay", "ch_decay", "cp_level", "rs_level"),
        "707": ("bd_level", "sd_level", "hh_level", "accent",
                "bd_decay", "sd_snappy", "bd_tune", "sd_tone",
                "oh_decay", "ch_decay", "cp_level", "rs_level"),
    }
    for inst, params in voices.items():
        for p in params:
            q.append(target("instrument.param", inst, p))
    for inst in INSTRUMENTS[:4]:
        for p in ("pcf_freq", "pcf_amt", "delay_feedback",
                  "dist_amount"):
            q.append(target("instrument.param", inst, p))
    for i in range(10):
        q.append(target("fx.data", index=i))
    for p in ("bits", "rate", "mix", "return_gain", "predelay",
              "low_cut", "high_cut", "width"):
        q.append(target("fx.data", param=p))
    return q


def discrete_queue():
    q = [target("transport.play_toggle"), target("transport.stop"),
         target("transport.record"), target("transport.retrigger"),
         target("transport.tap_tempo"), target("loop.toggle"),
         target("instrument.focus_next"),
         target("instrument.focus_prev"),
         target("instrument.focus_home")]
    for inst in INSTRUMENTS:
        q.append(target("instrument.pattern_on_off", inst))
    for i in range(16):
        q.append(target("pattern.select", "focused", index=i))
    q += [target("pattern.bank", param="down"),
          target("pattern.bank", param="up")]
    for i in range(10):
        q.append(target("fx.toggle", "focused", index=i))
    q += [target("live_transpose_latch"),
          target("instance.load_prev"), target("instance.load_next")]
    for inst in ("303-1", "303-2"):
        q.append(target("instrument.param", inst, "waveform"))
        q.append(target("instrument.param", inst, "on"))
    for i in range(16, 32):
        q.append(target("pattern.select", "focused", index=i))
    return q


def key(t):
    return json.dumps(t, sort_keys=True)


def message_key(c):
    return (json.dumps(c["midi"], sort_keys=True), c.get("modifier"))


def physical_key(item):
    i, c = item
    text = f"{c.get('id','')} {c.get('label','')}".lower()
    # Explicit control ordinal (knob_3, k3, strip 2, pad 5) wins;
    # otherwise MIDI channel+number is the stable physical order.
    m = re.search(r"(?:knob|encoder|fader|pad|button|strip|channel|"
                  r"column|row|k|a|b|c)[ _-]?(\d+)\b", text)
    ordinal = int(m.group(1)) if m else 999
    midi = c["midi"]
    return (c.get("modifier") or "", ordinal,
            midi.get("channel", 0), midi.get("number", 0), i)


def eligible(m):
    if m["id"].startswith("behringer-bcd"):
        return False
    if m.get("kind") in ("keyboard", "pads", "surface"):
        return True
    types = [c["type"] for c in m["controls"]]
    return types.count("knob") + types.count("encoder") >= 8 \
        and "jog" not in types


def patch_map(m):
    if not eligible(m):
        return 0
    controls = m["controls"]
    # Recover converter duplicates: repeated fx.data slots beyond the
    # first are not a real patch (24 knobs -> 3 functions).
    seen_fx = set()
    for c in controls:
        t = c.get("target") or {}
        if t.get("function") == "fx.data" and "index" in t:
            k = (t.get("instance"), t.get("instrument"), t["index"],
                 c.get("modifier"))
            if k in seen_fx:
                c.pop("target", None)
            else:
                seen_fx.add(k)
    occupied = {key(c["target"]) for c in controls if c.get("target")}
    bound_messages = {message_key(c) for c in controls if c.get("target")}
    cont = [t for t in continuous_queue() if key(t) not in occupied]
    disc = [t for t in discrete_queue() if key(t) not in occupied]
    changed = 0
    ordered = sorted(enumerate(controls), key=physical_key)
    # Continuous first in physical order, then discrete: a keyboard's
    # knob row must become the 303 rows even if buttons precede it.
    for kinds, queue in ((("knob", "fader", "encoder"), cont),
                         (("button", "pad"), disc)):
        for _, c in ordered:
            if c.get("target") or c["type"] not in kinds:
                continue
            if c.get("sets_modifier") or PLACEHOLDER.search(c["id"]):
                continue
            label = f"{c['id']} {c.get('label','')}".lower()
            if any(w in label for w in DJ_WORDS):
                continue
            # Mixxx script placeholders can classify a CC button as
            # a knob; never put a continuous 303 target on it.
            if c["type"] in ("knob", "fader", "encoder") and any(
                    w in label for w in ("button", "press", "stopbutton",
                                         "playbutton", "forwardbutton",
                                         "backbutton", "toggle")):
                continue
            if message_key(c) in bound_messages:
                continue
            if not queue:
                break
            c["target"] = queue.pop(0)
            if c["type"] in ("knob", "fader") \
                    and c.get("behavior") != "relative":
                c["takeover"] = True
            bound_messages.add(message_key(c))
            changed += 1
    return changed


def main():
    root = Path(sys.argv[1])
    check = "--check" in sys.argv
    total_maps = total_changed = bound = controls = 0
    for path in sorted((root / "maps").glob("*.json")):
        m = json.loads(path.read_text())
        before = json.dumps(m, sort_keys=True)
        changed = patch_map(m)
        bound += sum(bool(c.get("target")) for c in m["controls"])
        controls += len(m["controls"])
        if changed:
            total_maps += 1
            total_changed += changed
            if not check and json.dumps(m, sort_keys=True) != before:
                path.write_text(json.dumps(
                    m, indent=1, ensure_ascii=False) + "\n")
    print(f"best_patch: {total_changed} controls in {total_maps} maps; "
          f"{bound}/{controls} bound")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
