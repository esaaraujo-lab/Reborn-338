#!/usr/bin/env python3
"""Curated USB VID/PID pairs for controller maps, from usb.ids.

Source: the usb.ids list (https://linux-usb.sourceforge.net/usb-ids.html,
GPL-2.0-or-later or BSD-3-Clause). Only pairs whose usb.ids device name
matches the map's model exactly are listed here — a VID alone, a sibling
model (KeyStep vs KeyStep 37, OP-1 vs OP-1 field, nanoKONTROL vs
nanoKONTROL Studio) or a generation the list does not name is *not*
enough, and nothing is guessed. Recognition in the app is by MIDI port
name; the USB ids are informational reinforcement (docs/controllers.md).

Each entry is (vid, pid, usb.ids device name). `verify()` checks the
table against a downloaded usb.ids file so a stale or mistyped pair is
caught instead of shipped.
"""

USB_IDS = {
    # New maps from the Ardour / open-audiovisual harvest.
    "akai-apc40-mk2": [("09e8", "0029", "APC40 mkII")],
    "akai-mpk-mini": [("09e8", "007c", "MPK Mini MIDI Controller")],
    "behringer-bcf2000": [("1397", "00bc", "BCF2000")],
    "m-audio-axiom-25": [("0763", "0198", "Axiom 25")],
    # usb.ids lists two PIDs under the same "Axiom 61" name.
    "m-audio-axiom-61": [("0763", "019a", "Axiom 61"),
                         ("0763", "202e", "Axiom 61")],
    "m-audio-oxygen-49": [("0763", "0196", "Oxygen 49")],
    "m-audio-oxygen-8-v2": [("0763", "0195", "Oxygen 8 v2")],
    "novation-impulse-49": [("1235", "001a", "Impulse 49")],
    "novation-impulse-61": [("1235", "001b", "Impulse 61")],
    "novation-launchkey-mini-mk3": [("1235", "0102", "LaunchKey Mini MK3")],
    # Pre-existing (Mixxx-era) maps enriched by enrich_usb.py. The
    # BCD2000/BCD3000 pairs are not in usb.ids and are handled by
    # make_bcd_maps.py, so they are deliberately absent here.
    "evolution-x-session": [("0a4d", "00f1", "X-Session Driver")],
    "gemini-firstmix": [("23c7", "1021", "FirstMix")],
    "hercules-dj-control-mp3-e2-mp3-le-glow": [
        ("06f8", "b105", "DJ Control MP3 e2 [Hercules DJ Control MP3 e2]")],
    "hercules-p32-dj": [("06f8", "b121", "Hercules P32 DJ")],
    # usb.ids names 0944:010f "nanoKONTROL studio controller"; that is
    # the original nanoKONTROL (the Studio model is a different device
    # and gets no pair here).
    "korg-nanokontrol": [("0944", "010f", "nanoKONTROL studio controller")],
    "korg-nanokontrol2": [("0944", "0117", "nanoKONTROL2 MIDI Controller")],
    "native-instruments-traktor-kontrol-x1": [
        ("17cc", "2305", "Traktor Kontrol X1")],
    "novation-dicer": [("1235", "0015", "Dicer")],
    "novation-launchpad": [("1235", "000e", "Launchpad")],
    "novation-launchpad-mk2": [("1235", "0069", "Launchpad MK2")],
    "numark-dj2go2-touch": [("15e4", "003c", "DJ2GO2 Touch")],
    "numark-mixtrack": [("15e4", "0024", "Mixtrack")],
}


def usb_match(map_id):
    """The `match.usb` list for a map id, or None when unknown."""
    pairs = USB_IDS.get(map_id)
    if not pairs:
        return None
    return [{"vid": f"0x{vid}", "pid": f"0x{pid}"} for vid, pid, _ in pairs]


def parse_usb_ids(path):
    """{(vid, pid): device name} from a usb.ids file."""
    import re
    devices, vid = {}, None
    for line in open(path, encoding="utf-8", errors="replace"):
        if re.match(r"^[0-9a-f]{4}  ", line):
            vid = line[:4]
        elif line.startswith("\t") and not line.startswith("\t\t") and vid:
            m = re.match(r"\t([0-9a-f]{4})  (.*)", line)
            if m:
                devices[(vid, m.group(1))] = m.group(2).strip()
    return devices


def verify(path):
    """Problems: curated pairs missing from, or renamed in, usb.ids."""
    devices = parse_usb_ids(path)
    problems = []
    for map_id, pairs in sorted(USB_IDS.items()):
        for vid, pid, name in pairs:
            found = devices.get((vid, pid))
            if found is None:
                problems.append(f"{map_id}: {vid}:{pid} not in usb.ids")
            elif found != name:
                problems.append(
                    f"{map_id}: {vid}:{pid} is {found!r}, table says {name!r}")
    return problems


if __name__ == "__main__":
    import sys
    if len(sys.argv) != 2:
        sys.exit("usage: usb_ids.py USB_IDS_FILE")
    found = verify(sys.argv[1])
    for problem in found:
        print("PROBLEM", problem)
    print(f"usb table: {sum(len(v) for v in USB_IDS.values())} pairs, "
          f"{len(found)} problems")
    sys.exit(1 if found else 0)
