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


def knob(cid, label, number, target=None, takeover=True, modifier=None,
         ctype="knob"):
    c = {"id": cid, "label": label, "type": ctype, "midi": cc(number)}
    if modifier:
        c["modifier"] = modifier
    if takeover:
        c["takeover"] = True
    if target:
        c["target"] = target
    return c


def button(cid, label, number, target=None, led_cc=None, modifier=None,
           sets_modifier=None):
    c = {"id": cid, "label": label, "type": "button", "midi": note(number),
         "behavior": "momentary"}
    if modifier:
        c["modifier"] = modifier
    if sets_modifier:
        c["sets_modifier"] = sets_modifier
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
        # Manual variant stays selectable by hand; automatic
        # recognition lands on the full Reborn patch below.
        "match": {"port_patterns": [f"{model.lower()} manual"],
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


def bcd_reborn(model="BCD3000"):
    """The ideal BCD3000 layout for the Reborn (Elton, 11/12 22:59):
    left side = instance A, right side = instance B, as on the
    Live PA screen. Messages from the manual table; the layout is
    ours. No DJ mode: SYNC/CUE cycle the side's focused instrument
    (303-1 -> 303-2 -> 808 -> 909 -> 707), the EQ row is the
    focused instrument (HIGH cutoff, MID resonance, LOW decay —
    the drum/707 equivalents by the same param names), hotcues
    select patterns, the crossfader stays free for Learn, and KEY
    holds the "page2" modifier layer (707 row, shuffle, pattern
    bank, transpose latch, macros).
    """
    controls = []
    # Per side: (volume fader, EQ base, gain, pitch, jog,
    #            play, cue, sync, scratch, bend-, bend+,
    #            search-, search+, set cue, reloop, set loop,
    #            hotcue base) and the LED CCs (play, cue, sync,
    #            scratch, set loop, hotcue).
    play = {"a": 18, "b": 26} if model == "BCD3000" else {"a": 19, "b": 27}
    cue = {"a": 19, "b": 27} if model == "BCD3000" else {"a": 18, "b": 26}
    sides = {
        "a": (0, 3, 6, 11, 19, play["a"], cue["a"], 16, 17, 2, 3, 0, 1, 4, 5, 15,
              12, (18, 17, 20, 19, 21, 24)),
        "b": (2, 7, 10, 12, 18, play["b"], cue["b"], 24, 25, 8, 9, 6, 7, 10, 11,
              23, 20, (10, 9, 12, 11, 13, 16)),
    }
    for side, (vol, eq, gain, pitch, jog, play, cue, sync, scratch,
               bend_down, bend_up, search_down, search_up, set_cue,
               reloop, set_loop, hotcue, leds) in sides.items():
        S = side.upper()
        led_play, led_cue, led_sync, led_scratch, led_loop, led_hot = leds
        focused = {"instance": side, "instrument": "focused"}
        controls += [
            knob(f"volume_{side}", f"VOLUME {S} (focused level)", vol,
                 {"function": "mixer.channel", "param": "level",
                  **focused}, ctype="fader"),
            knob(f"volume_{side}_page2", f"VOLUME {S} (focused filter)",
                 vol, {"function": "instrument.param", "param": "filter",
                       **focused}, modifier="page2", ctype="fader"),
            knob(f"gain_{side}", f"GAIN {S} (instance volume)", gain,
                 {"function": "instance.volume", "instance": side}),
            knob(f"gain_{side}_page2", f"GAIN {S} (focused pan)", gain,
                 {"function": "mixer.channel", "param": "pan",
                  **focused}, modifier="page2"),
            # The EQ row is the focused instrument: HIGH cutoff,
            # MID resonance, LOW decay (manual CCs low/mid/high).
            # Aliases resolve on every focused machine: 303
            # decay/resonance/cutoff, drum BD/SD/hat levels.
            knob(f"eq_low_{side}", f"LOW {S} (focused decay/BD)", eq,
                 {"function": "instrument.param", "param": "low",
                  **focused}),
            knob(f"eq_mid_{side}", f"MID {S} (focused resonance/SD)",
                 eq + 1, {"function": "instrument.param",
                          "param": "mid", **focused}),
            knob(f"eq_high_{side}", f"HIGH {S} (focused cutoff/hat)",
                 eq + 2, {"function": "instrument.param",
                          "param": "high", **focused}),
            # Page 2: the same row drives the 707/sampler row,
            # whatever instrument is focused.
            knob(f"eq_low_{side}_page2", f"LOW {S} (707 BD level)", eq,
                 {"function": "instrument.param", "instance": side,
                  "instrument": "707", "param": "low"},
                 modifier="page2"),
            knob(f"eq_mid_{side}_page2", f"MID {S} (707 SD level)",
                 eq + 1, {"function": "instrument.param",
                          "instance": side, "instrument": "707",
                          "param": "mid"}, modifier="page2"),
            knob(f"eq_high_{side}_page2", f"HIGH {S} (707 hat level)",
                 eq + 2, {"function": "instrument.param",
                          "instance": side, "instrument": "707",
                          "param": "high"}, modifier="page2"),
            knob(f"pitch_{side}", f"PITCH {S} (instance tempo)", pitch,
                 {"function": "tempo.master", "instance": side}),
            knob(f"pitch_{side}_page2", f"PITCH {S} (shuffle)", pitch,
                 {"function": "shuffle", "instance": side},
                 modifier="page2"),
            {"id": f"jog_{side}", "label": f"JOG {S}", "type": "jog",
             "midi": cc(jog), "behavior": "relative",
             "relative": "offset64",
             "target": {"function": "jog", "instance": side}},
            {"id": f"jog_{side}_page2",
             "label": f"JOG {S} (voice/lane select)", "type": "jog",
             "midi": cc(jog), "behavior": "relative",
             "relative": "offset64", "modifier": "page2",
             "target": {"function": "voice.select", **focused}},
            button(f"play_{side}", f"PLAY {S}", play,
                   {"function": "transport.play_toggle",
                    "instance": side}, led_cc=led_play),
            button(f"play_{side}_page2", f"PLAY {S} (stop)", play,
                   {"function": "transport.stop", "instance": side},
                   modifier="page2"),
            # SYNC/CUE are DJ print with no DJ job here: they cycle
            # the side's focused instrument, LED lit by the app.
            button(f"sync_{side}",
                   f"SYNC {S} (next instrument)", sync,
                   {"function": "instrument.focus_next",
                    "instance": side}, led_cc=led_sync),
            button(f"cue_{side}",
                   f"CUE {S} (previous instrument)", cue,
                   {"function": "instrument.focus_prev",
                    "instance": side}, led_cc=led_cue),
            button(f"scratch_{side}", f"SCRATCH {S} (focus 303-1)",
                   scratch,
                   {"function": "instrument.focus_home",
                    "instance": side}, led_cc=led_scratch),
            button(f"scratch_{side}_page2",
                   f"SCRATCH {S} (transpose latch)", scratch,
                   {"function": "live_transpose_latch",
                    "instance": side}, modifier="page2"),
            button(f"nudge_down_{side}", f"BEND - {S}", bend_down,
                   {"function": "tempo.nudge", "instance": side,
                    "param": "down"}),
            button(f"nudge_up_{side}", f"BEND + {S}", bend_up,
                   {"function": "tempo.nudge", "instance": side,
                    "param": "up"}),
            button(f"load_prev_{side}", f"SEARCH - {S} (load prev)",
                   search_down,
                   {"function": "instance.load_prev", "instance": side}),
            button(f"load_next_{side}", f"SEARCH + {S} (load next)",
                   search_up,
                   {"function": "instance.load_next", "instance": side}),
            button(f"pattern_on_off_{side}",
                   f"SET CUE {S} (pattern on/off)", set_cue,
                   {"function": "instrument.pattern_on_off",
                    "instance": side}),
            button(f"focus_home_{side}_page2",
                   f"SET CUE {S} (focus 303-1)", set_cue,
                   {"function": "instrument.focus_home",
                    "instance": side}, modifier="page2"),
            button(f"retrigger_{side}", f"RELOOP {S}", reloop,
                   {"function": "transport.retrigger",
                    "instance": side}),
            button(f"bank_down_{side}_page2",
                   f"RELOOP {S} (pattern bank down)", reloop,
                   {"function": "pattern.bank", "instance": side,
                    "param": "down"}, modifier="page2"),
            button(f"loop_{side}", f"SET LOOP {S}", set_loop,
                   {"function": "loop.toggle", "instance": side},
                   led_cc=led_loop),
            button(f"bank_up_{side}_page2",
                   f"SET LOOP {S} (pattern bank up)", set_loop,
                   {"function": "pattern.bank", "instance": side,
                    "param": "up"}, modifier="page2"),
        ]
        for i in range(3):
            controls.append(button(
                f"hotcue_{i + 1}_{side}",
                f"HOTCUE {i + 1} {S} (pattern {i + 1})", hotcue + i,
                {"function": "pattern.select", "instance": side,
                 "index": i}, led_cc=led_hot))
            controls.append(button(
                f"hotcue_{i + 4}_{side}_page2",
                f"HOTCUE {i + 1} {S} (pattern {i + 4})", hotcue + i,
                {"function": "pattern.select", "instance": side,
                 "index": i + 3}, modifier="page2"))
    # Center: FX section drives focused FX; page 2 completes the
    # focused 303 row (tune/env/accent/waveform beside EQ decay/
    # resonance/cutoff), instead of dead macros with no app system.
    for i, param in enumerate(("tune", "env_mod", "accent", "waveform")):
        controls.append(knob(
            f"fx_data_{i + 1}", f"FX DATA {i + 1} (focused FX)",
            13 + i, {"function": "fx.data", "instance": "focused",
                     "instrument": "focused", "index": i}))
        controls.append(knob(
            f"fx_data_{i + 1}_page2",
            f"FX DATA {i + 1} (focused 303 {param})",
            13 + i, {"function": "instrument.param",
                     "instance": "focused", "instrument": "focused",
                     "param": param}, modifier="page2"))
    for i, (number, led) in enumerate(((31, 6), (32, 5), (33, 4))):
        controls.append(button(
            f"fx_toggle_{i + 1}", f"FX BUTTON {i + 1} (focused FX)",
            number, {"function": "fx.toggle", "instance": "focused",
                     "instrument": "focused", "index": i}, led_cc=led))
        page2 = ({"function": "fx.toggle", "instance": "focused",
                  "instrument": "focused", "index": 3},
                 {"function": "instrument.pattern_on_off",
                  "instance": "focused", "instrument": "focused"},
                 {"function": "live_transpose_latch",
                  "instance": "focused"})[i]
        controls.append(button(
            f"fx_toggle_{i + 1}_page2",
            f"FX BUTTON {i + 1} (page 2)", number, page2,
            modifier="page2"))
    controls += [
        knob("crossfader", "CROSSFADER (focused filter)", 1,
             {"function": "instrument.param", "instance": "focused",
              "instrument": "focused", "param": "filter"}),
        knob("crossfader_page2", "CROSSFADER (focused delay send)", 1,
             {"function": "mixer.channel", "instance": "focused",
              "instrument": "focused", "param": "delay_send"},
             modifier="page2"),
        knob("phones_mix", "PHONES MIX (focused 303 accent)", 17,
             {"function": "instrument.param", "instance": "focused",
              "instrument": "focused", "param": "accent"}),
        knob("phones_mix_page2", "PHONES MIX (focused reverb send)", 17,
             {"function": "mixer.channel", "instance": "focused",
              "instrument": "focused", "param": "reverb_send"},
             modifier="page2"),
        button("key_page2", "KEY (hold: page 2)", 28,
               led_cc=25, sets_modifier="page2"),
        button("action_tap", "ACTION (tap tempo)", 34,
               {"function": "transport.tap_tempo"}, led_cc=3),
        button("focus_a", "CUE SELECT A (focus instance A)", 35,
               {"function": "instance.focus", "instance": "a"},
               led_cc=2),
        button("focus_b", "CUE SELECT B (focus instance B)", 36,
               {"function": "instance.focus", "instance": "b"},
               led_cc=1),
    ]
    return {
        "format": "reborn-controller-map", "version": 1,
        "id": f"behringer-{model.lower()}-reborn",
        "name": f"Behringer {model} Reborn",
        "manufacturer": "Behringer", "model": f"{model} Reborn",
        "kind": "controller",
        # Default recognition: plugging the BCD in must land on
        # the full Reborn patch, not the 55-control manual map
        # (still selectable by hand). Priority beats that map.
        "match": {"port_patterns": [model.lower(), f"bcd {model[3:]}"],
                  "usb": [{"vid": "0x1397",
                           "pid": "0x00bf" if model == "BCD3000"
                           else "0x00bd"}],
                  "any_channel": True, "priority": 20},
        "source": {
            "name": f"Reborn 338 ideal {model} layout (Elton, "
                    "11/12 22:59) on the Behringer manual MIDI table",
            "url": "https://github.com/esaaraujo-lab/Reborn-338/tree/main/controllers",
            "license": "GPL-3.0-only (layout); manufacturer "
                       "documentation (mapping data)",
            "credit": "Layout by the Reborn 338 project; messages "
                      f"from the Behringer {model} manual table",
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
    for i, (inst, param) in enumerate((
            ("303-1", "cutoff"), ("303-1", "resonance"),
            ("303-1", "env_mod"), ("303-1", "decay"),
            ("303-1", "accent"), ("303-1", "tune"),
            ("303-2", "cutoff"), ("303-2", "resonance"))):
        controls.append(knob(
            f"knob_{i + 1}", f"KNOB {i + 1} ({inst} {param})", 16 + i,
            {"function": "instrument.param", "instrument": inst,
             "param": param}))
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
    for device_map in (bcd("BCD3000"), bcd("BCD2000"), bcd_reborn("BCD3000"),
                       bcd_reborn("BCD2000"),
                       generic_keyboard(), generic_pads()):
        (out / f"{device_map['id']}.json").write_text(
            json.dumps(device_map, indent=1, ensure_ascii=False) + "\n")
        print(device_map["id"], len(device_map["controls"]), "controls")


if __name__ == "__main__":
    main()
