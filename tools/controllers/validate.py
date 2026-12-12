#!/usr/bin/env python3
"""Validate every controller map against the format rules.

The Python mirror of `orb_controllers::ControllerMap::validate`:
plausible channels/numbers, unique control ids, no two bound
controls on one MIDI message, known target functions, source credit
and confidence present. This is the consistency check an unverified
(forum) map must pass before it enters the library.

Usage: validate.py [controllers_dir]   (exit 1 on any problem)
"""

import json
import sys
from pathlib import Path

FUNCTIONS = {
    "transport.play", "transport.stop", "transport.play_toggle",
    "transport.record", "transport.retrigger", "transport.tap_tempo",
    "tempo.master", "tempo.nudge", "shuffle",
    "instance.volume", "instance.focus",
    "instance.load_prev", "instance.load_next",
    "instrument.focus_next", "instrument.focus_prev",
    "instrument.focus_home", "instrument.pattern_on_off",
    "instrument.param", "pattern.bank", "pattern.select",
    "voice.select", "mixer.master", "mixer.channel",
    "mixer.mute_focused", "fx.data", "fx.toggle", "loop.toggle",
    "live_notes", "live_transpose_latch", "macro",
    "live_bend", "live_mod", "live_sustain", "jog",
}
CONFIDENCE = {"verified", "community", "unverified"}

# Patterns that name a brand family, not a model: a specific map
# carrying one claims every unknown device of that family. Only the
# generic maps (manufacturer "Generic") keep family patterns; an
# unknown device of a known brand must fall to the generic path.
FAMILY_ONLY = {"dj", "cmd", "mixtrack", "djcontrol", "djconsole",
               "kaoss", "network", "usb audio device",
               "usb audio device (2)"}


def check_binding(where, midi, problems):
    channel = midi.get("channel", 0)
    if not 1 <= channel <= 16:
        problems.append(f"{where}: channel {channel} outside 1..=16")
    for field in ("number", "low", "high"):
        if field in midi and not 0 <= midi[field] <= 127:
            problems.append(f"{where}: {field} outside 0..=127")
    if midi.get("type") == "note_range" and midi["low"] > midi["high"]:
        problems.append(f"{where}: note range low > high")


def validate(m):
    problems = []
    if m.get("format") != "reborn-controller-map":
        problems.append(f"{m.get('id')}: bad format")
    if m.get("version", 99) > 1:
        problems.append(f"{m['id']}: version newer than 1")
    if not m["match"]["port_patterns"]:
        problems.append(f"{m['id']}: no port patterns")
    if m["manufacturer"].strip().lower() != "generic":
        for p in m["match"]["port_patterns"]:
            q = p.strip().lower()
            if q == m["manufacturer"].strip().lower() or q in FAMILY_ONLY:
                problems.append(
                    f"{m['id']}: port pattern {p!r} names the "
                    f"brand/family, not the model")
    src = m["source"]
    for field in ("name", "url", "license", "credit"):
        if not src.get(field):
            problems.append(f"{m['id']}: source.{field} missing")
    if src.get("confidence") not in CONFIDENCE:
        problems.append(f"{m['id']}: bad source.confidence")
    ids, bound = set(), {}
    setters = {c["sets_modifier"] for c in m["controls"]
               if c.get("sets_modifier")}
    for c in m["controls"]:
        where = f"{m['id']}/{c['id']}"
        for name in (c.get("modifier"), c.get("sets_modifier")):
            if name is not None and not name.strip():
                problems.append(f"{where}: empty modifier name")
        if c.get("modifier") and c["modifier"] not in setters:
            problems.append(
                f"{where}: modifier layer {c['modifier']!r} "
                f"has no setter control")
        if c.get("sets_modifier"):
            if c.get("target") or c.get("modifier"):
                problems.append(
                    f"{where}: a modifier setter has no target "
                    f"and no layer")
            if c.get("behavior", "absolute") not in ("momentary",
                                                     "toggle"):
                problems.append(
                    f"{where}: a modifier setter is momentary "
                    f"or toggle")
        where = f"{m['id']}/{c['id']}"
        if c["id"] in ids:
            problems.append(f"{where}: duplicate control id")
        ids.add(c["id"])
        check_binding(where, c["midi"], problems)
        if m["match"].get("any_channel") and c["midi"]["channel"] != 1:
            problems.append(f"{where}: any_channel map off channel 1")
        if "led" in c:
            check_binding(where, c["led"]["midi"], problems)
        target = c.get("target")
        if target:
            if target["function"] not in FUNCTIONS:
                problems.append(f"{where}: unknown function {target['function']}")
            if c["midi"]["type"] != "note_range":
                # Same message, different layer: the second
                # page. Same message, same layer: a fight.
                key = json.dumps([c["midi"], c.get("modifier")],
                                 sort_keys=True)
                if key in bound:
                    problems.append(
                        f"{where}: shares one MIDI message with {bound[key]}")
                bound[key] = c["id"]
    return problems


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("controllers")
    problems, count = [], 0
    # One exact pattern, one owner: two specific maps claiming the
    # same port pattern make recognition depend on tie-breaking
    # instead of the device (the variant map keeps its own name,
    # the base map owns the default port name).
    pattern_owner = {}
    for path in sorted((root / "maps").glob("*.json")):
        m = json.loads(path.read_text())
        if m["id"] != path.stem:
            problems.append(f"{path}: id != file name")
        problems += validate(m)
        if m["manufacturer"].strip().lower() != "generic":
            for p in m["match"]["port_patterns"]:
                q = p.strip().lower()
                if q in pattern_owner and pattern_owner[q] != m["id"]:
                    problems.append(
                        f"{m['id']}: port pattern {p!r} already "
                        f"claimed by {pattern_owner[q]}")
                pattern_owner.setdefault(q, m["id"])
        count += 1
    for p in problems:
        print("PROBLEM", p)
    print(f"validated {count} maps, {len(problems)} problems")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
