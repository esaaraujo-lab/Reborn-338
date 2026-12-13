#!/usr/bin/env python3
"""Build the massive harmonic RBR 707 kit library, hosted on GitHub.

Elton's order (13/12/2026): many kits (not just the 4 embedded ones),
linked from GitHub and downloaded by the app on their own, with a
sample-by-sample analysis: the fundamental of every sample, kits tuned
to each other so they sound harmonic with the 303, note/tuning recorded
in the index. Kits are declared in the Camelot wheel (the circle-of-
fifths adaptation of Mixed In Key / Rekordbox / Serato / Traktor /
VirtualDJ): each kit has a Camelot key (8A = A minor, 8B = C major),
the kit root is that key's tonic, and every tuned lane records its own
Camelot code (the key whose tonic is the lane's note, choosing the
A/B variant closest on the wheel to the kit key -- same key, +/-1 on
the wheel, or relative major/minor). Inharmonic lanes (hats, cymbals)
record note/camelot = null plus their spectral centroid.

Sources (never factory Ableton/Kontakt/BFD/Reason content):
  * author's own library: ~/workspace/src/reborn-338-samples
    samples/hard-techno/one-shots + samples/<style>/one-shots
  * wave 3 only, CC0 GitHub libraries audited file by file
    (~/workspace/scratch-kits-gh): Boochi44/free-drum-samples
    (README: CC0 1.0; some derived from Edward Loveall's TR-808
    set, CC0) and august-byrne/phazite-sounds (LICENSE.txt:
    CC0 1.0; sources.json provenance per sound). External
    candidates are eligible ONLY for wave-3 styles, so waves
    1-2 stay byte-identical; credit/license recorded per lane.

Pipeline, deterministic (no randomness anywhere):
  1. Analyze every candidate sample per lane group: duration, RMS,
     peak, spectral centroid, low-energy ratio, and pitch -- the
     fundamental from normalized autocorrelation of the body/tail
     (attack skipped, low-passed per lane), nearest note, deviation
     in cents, periodicity confidence. Cached in kits/analysis.json.
  2. Generate 144 kits: 24 styles x 6 in three waves (wave 2 styles
     from ia-estilos, wave 3 other styles from CC0 GitHub libraries;
     each wave generated after the previous so earlier kits stay
     byte-identical), distributed over the Camelot
     wheel (every A key 6x, every B key 2x; minor keys predominate
     for techno/hard/DnB). Harmonic layout per kit, root = tonic:
     BD on the root; LT root+12; MT minor/major third or fifth above
     that; HT fifth/octave; SD/RS/CP bodies on compatible scale
     degrees when tonal. Samples are chosen whose measured note is
     near the target and fine-tuned by resampling when the deviation
     is within ~120 cents (tune_cents recorded).
  3. Write pure AIFF 16-bit stereo 44.1 kHz to
     reborn-338-samples/kits/<id>/<LANE>.aif (+ BD2/SD2/RS2/CP2 alt)
     and kits/index.json in the exact format the app reads.
     A source file is used once when the pool allows it; scarce lanes
     (crash/ride) reuse a source with distinct tuning/processing,
     documented per lane in the index ("reused": true).

Usage:
  build_library.py [--samples-repo PATH] [--analyze-only]
                   [--validate] [--no-cache] [--selftest]
Rerunning reproduces the same kits and index (only the index
"generated" timestamp changes).
"""
import argparse
import hashlib
import json
import math
import os
import re
import struct
import sys
import wave
from collections import Counter, defaultdict
from datetime import datetime, timezone
from fractions import Fraction

import numpy as np
from scipy import signal as sig

HOME = os.path.expanduser("~")
DEFAULT_SAMPLES = os.path.join(HOME, "workspace/src/reborn-338-samples")
SR = 44100

LANES = ["BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC"]
ALT_LANES = ["BD", "SD", "RS", "CP"]
TONAL_LANES = {"BD", "SD", "LT", "MT", "HT", "RS", "CP"}
# lane -> (max seconds kept, peak target dBFS)
LANE_CAP = {
    "BD": (0.80, -3.0), "SD": (0.80, -4.0), "LT": (1.20, -6.0),
    "MT": (1.00, -6.0), "HT": (0.80, -6.0), "RS": (0.50, -8.0),
    "CP": (0.80, -5.0), "CH": (0.25, -10.0), "OH": (0.80, -9.0),
    "CC": (2.20, -7.0), "RC": (1.80, -8.0),
}
# analysis group per lane (toms share one pool/analysis)
GROUP = {"BD": "BD", "SD": "SD", "LT": "TOM", "MT": "TOM", "HT": "TOM",
         "RS": "RS", "CP": "CP", "CH": "CH", "OH": "OH", "CC": "CC", "RC": "RC"}
# group -> (pitch range Hz or None if inharmonic, body start s, body len s, lowpass Hz)
PITCH_CFG = {
    "BD": ((30, 95), 0.045, 0.32, 400),
    "TOM": ((45, 420), 0.030, 0.42, 900),
    "SD": ((90, 420), 0.020, 0.22, 700),
    "RS": ((180, 1300), 0.012, 0.16, 2200),
    "CP": ((140, 900), 0.030, 0.26, 1400),
    "CH": (None, 0, 0, 0), "OH": (None, 0, 0, 0),
    "CC": (None, 0, 0, 0), "RC": (None, 0, 0, 0),
}
POOL_RE = {
    "BD": r"(kick|bd[-_])", "SD": r"snare", "TOM": r"(tom|perc)",
    "RS": r"(rim|perc)", "CP": r"clap",
    "CH": r"closed-(hi-)?hat", "OH": r"open-(hi-)?hat",
    "CC": r"crash", "RC": r"ride",
}
BAD_RE = re.compile(
    r"loop|reverse|triplet|bass|stab|screech|synth|vocal|fx-|texture|"
    r"found|destroyer|fill|plus|kick.*clap|clap.*kick", re.I)
PITCH_CFG_VERSION = 2
CONF_NOTE = 0.35      # min periodicity confidence to declare a note
TUNE_MAX_CENTS = 120  # fine-tuning correction window

# ---------------------------------------------------------------- Camelot
# Standard wheel: 1A Abm ... 12A C#m; B = relative major (+3 semitones).
CAMELOT_MINOR_PC = {1: 8, 2: 3, 3: 10, 4: 5, 5: 0, 6: 7,
                    7: 2, 8: 9, 9: 4, 10: 11, 11: 6, 12: 1}  # Ab Eb Bb F C G D A E B F# C#
NOTE_NAMES = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"]


def camelot_tonic_pc(code):
    num, letter = int(code[:-1]), code[-1]
    pc = CAMELOT_MINOR_PC[num]
    return pc if letter == "A" else (pc + 3) % 12


def camelot_for_note(pc, kit_code):
    """Camelot code whose tonic is pitch class pc, A/B variant closest
    on the wheel to the kit key (same number = relative, +/-1 = fifth)."""
    kit_num, kit_letter = int(kit_code[:-1]), kit_code[-1]
    best = None
    for num in range(1, 13):
        for letter in "AB":
            if camelot_tonic_pc(f"{num}{letter}") != pc % 12:
                continue
            dnum = min(abs(num - kit_num), 12 - abs(num - kit_num))
            dist = dnum + (0 if letter == kit_letter else 0.5)
            if best is None or dist < best[0]:
                best = (dist, f"{num}{letter}")
    return best[1]


def root_midi_for_pc(pc):
    """BD root: the tonic in the kick octave (Eb1=27 .. D2=38)."""
    m = 24 + pc  # octave 1
    if m < 27:
        m += 12
    return m


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def midi_name(m):
    return f"{NOTE_NAMES[m % 12]}{m // 12 - 1}"


# ------------------------------------------------------------------ styles
# style -> display, bpm, preferred BD root midi, note, ideal (dur, centroid)
# per lane, filename bonus/avoid. Character per ia-techno / ia-hard-techno /
# ia-drum-and-bass / ia-estilos skills.
def _ideal(bd, sd, lt, mt, ht, rs, cp, ch, oh, cc, rc):
    return dict(zip(LANES, [bd, sd, lt, mt, ht, rs, cp, ch, oh, cc, rc]))


STYLES = {
    "techno": {
        "name": "Techno", "bpm": "125-140", "root_midi": 31,
        "note": "round kick, short tail, discreet hats; the 303 carries",
        "ideal": _ideal((0.40, 900), (0.35, 3500), (0.80, 300), (0.60, 450),
                        (0.45, 650), (0.20, 2500), (0.40, 3000), (0.08, 9000),
                        (0.45, 8000), (1.60, 7000), (0.95, 7500)),
        "bonus": r"909|classic|round|deep",
        "avoid": r"schranz|hardstyle|rumble|distort|industrial",
    },
    "hard-techno": {
        "name": "Hard Techno", "bpm": "145-160", "root_midi": 30,
        "note": "distorted long kick is the bass, busy hats, industrial accent",
        "ideal": _ideal((0.65, 700), (0.45, 3200), (0.90, 280), (0.70, 420),
                        (0.50, 620), (0.25, 2800), (0.45, 3200), (0.10, 9500),
                        (0.50, 8500), (2.00, 7200), (1.20, 7800)),
        "bonus": r"rumble|industrial|kortex|hard|punchy|distort",
        "avoid": r"schranz|hardstyle|soft|deep-house",
    },
    "schranz": {
        "name": "Schranz", "bpm": "150-160", "root_midi": 29,
        "note": "loop kick saturated, factory texture, almost no melody",
        "ideal": _ideal((0.75, 600), (0.40, 3400), (0.80, 260), (0.60, 400),
                        (0.45, 600), (0.22, 3000), (0.60, 3400), (0.09, 10000),
                        (0.50, 9000), (1.60, 7500), (0.95, 8000)),
        "bonus": r"schranz|industrial|rumble|raw|hard",
        "avoid": r"hardstyle|soft|round",
    },
    "hardgroove": {
        "name": "Hardgroove", "bpm": "135-145", "root_midi": 32,
        "note": "percussive groove, tribal toms and rims carry the rhythm",
        "ideal": _ideal((0.45, 850), (0.35, 3400), (0.70, 320), (0.55, 480),
                        (0.40, 700), (0.18, 2700), (0.40, 3100), (0.08, 9200),
                        (0.40, 8200), (1.50, 7100), (1.00, 7600)),
        "bonus": r"perc|kortex|groove|tribal|909",
        "avoid": r"schranz|hardstyle|rumble|soft",
    },
    "acid": {
        "name": "Acid", "bpm": "130-145", "root_midi": 33,
        "note": "909-leaning kit tuned for the 303 line to sit on the root",
        "ideal": _ideal((0.42, 950), (0.38, 3600), (0.75, 320), (0.55, 470),
                        (0.42, 680), (0.18, 2600), (0.42, 3200), (0.08, 9300),
                        (0.48, 8300), (1.60, 7200), (1.00, 7700)),
        "bonus": r"909|acid|classic",
        "avoid": r"schranz|hardstyle|rumble|industrial",
    },
    "house": {
        "name": "House", "bpm": "120-130", "root_midi": 34,
        "note": "deep round kick, open hats breathing, warm clap",
        "ideal": _ideal((0.48, 800), (0.38, 3300), (0.85, 300), (0.62, 440),
                        (0.45, 640), (0.20, 2400), (0.48, 2900), (0.09, 8800),
                        (0.55, 7800), (1.70, 6900), (1.05, 7400)),
        "bonus": r"deep|round|909|classic|warm",
        "avoid": r"schranz|hardstyle|rumble|distort|industrial",
    },
    "electro": {
        "name": "Electro", "bpm": "125-140", "root_midi": 34,
        "note": "punchy synthetic kit, bright rims, tight hats",
        "ideal": _ideal((0.38, 1000), (0.34, 3800), (0.70, 340), (0.52, 500),
                        (0.38, 720), (0.16, 3000), (0.38, 3400), (0.07, 9600),
                        (0.38, 8600), (1.40, 7300), (0.85, 7900)),
        "bonus": r"electro|909|punchy|tight|synth-drum",
        "avoid": r"schranz|hardstyle|rumble",
    },
    "drum-and-bass": {
        "name": "Drum and Bass", "bpm": "170-176", "root_midi": 35,
        "note": "short punchy kick, dry bright snare, very short hats, two-step",
        "ideal": _ideal((0.32, 1100), (0.28, 4200), (0.70, 320), (0.50, 480),
                        (0.35, 700), (0.15, 3200), (0.30, 3600), (0.06, 10000),
                        (0.30, 9000), (1.30, 7600), (0.70, 8200)),
        "bonus": r"punchy|tight|dry|crisp|dnb|drum",
        "avoid": r"schranz|rumble|hardstyle|industrial",
    },
}
STYLE_ORDER = list(STYLES)
KITS_PER_STYLE = 6

# Wave 2 (Elton, 13/12/2026 20:19: "monta mais kits com a skill de
# musica"): 8 more styles from ia-estilos / ia-techno / ia-hard-techno /
# ia-drum-and-bass character, 6 kits each = 48 new, 96 total. Wave 2 is
# planned and generated AFTER wave 1 so the original 48 kits stay
# byte-identical (same plan order, same source picks).
WAVE2_STYLES = {
    "deep-house": {
        "name": "Deep House", "bpm": "118-124", "root_midi": 33,
        "note": "warm round kick, soft clap, hats breathing; long bass notes",
        "ideal": _ideal((0.52, 750), (0.36, 3100), (0.90, 290), (0.66, 430),
                        (0.48, 620), (0.20, 2400), (0.50, 2700), (0.09, 8600),
                        (0.58, 7500), (1.80, 6600), (1.10, 7200)),
        "bonus": r"deep|round|warm|classic|909",
        "avoid": r"schranz|hardstyle|rumble|distort|industrial|hard",
    },
    "tech-house": {
        "name": "Tech House", "bpm": "122-128", "root_midi": 32,
        "note": "tight groove kick, offbeat open hats, percussive rims",
        "ideal": _ideal((0.40, 900), (0.34, 3500), (0.72, 330), (0.55, 470),
                        (0.42, 680), (0.17, 2700), (0.42, 3000), (0.08, 9200),
                        (0.46, 8200), (1.50, 7000), (0.95, 7600)),
        "bonus": r"perc|groove|tight|909|classic",
        "avoid": r"schranz|hardstyle|rumble|industrial",
    },
    "minimal": {
        "name": "Minimal", "bpm": "122-130", "root_midi": 31,
        "note": "sparse dub-leaning kit, few hits, lots of space and filter",
        "ideal": _ideal((0.44, 820), (0.30, 3200), (0.85, 300), (0.62, 440),
                        (0.46, 640), (0.16, 2600), (0.36, 2900), (0.07, 9000),
                        (0.50, 7900), (1.70, 6800), (1.05, 7400)),
        "bonus": r"deep|dub|round|classic|909",
        "avoid": r"schranz|hardstyle|rumble|distort|industrial|hard",
    },
    "trance": {
        "name": "Trance", "bpm": "135-145", "root_midi": 33,
        "note": "bright driving kit for rolling offbeat bass and arpeggios",
        "ideal": _ideal((0.40, 950), (0.36, 3800), (0.72, 330), (0.54, 480),
                        (0.42, 700), (0.18, 2800), (0.44, 3300), (0.08, 9600),
                        (0.48, 8600), (1.80, 7300), (1.10, 7900)),
        "bonus": r"909|classic|bright|punchy",
        "avoid": r"schranz|hardstyle|rumble|industrial",
    },
    "breakbeat": {
        "name": "Breakbeat", "bpm": "130-140", "root_midi": 34,
        "note": "broken-beat kit, punchy kick and snare carry the break",
        "ideal": _ideal((0.36, 1000), (0.34, 3900), (0.68, 340), (0.52, 500),
                        (0.40, 720), (0.16, 3000), (0.38, 3200), (0.07, 9500),
                        (0.40, 8500), (1.40, 7200), (0.85, 7800)),
        "bonus": r"punchy|tight|crisp|909|classic",
        "avoid": r"schranz|rumble|hardstyle|industrial",
    },
    "jungle": {
        "name": "Jungle", "bpm": "160-175", "root_midi": 34,
        "note": "fast chopped-break kit, dry snare, short hats, deep sub space",
        "ideal": _ideal((0.30, 1050), (0.26, 4300), (0.64, 330), (0.48, 490),
                        (0.34, 710), (0.14, 3300), (0.28, 3700), (0.06, 10200),
                        (0.28, 9200), (1.20, 7400), (0.65, 8300)),
        "bonus": r"punchy|tight|dry|crisp|dnb|drum",
        "avoid": r"schranz|rumble|hardstyle|industrial",
    },
    "industrial": {
        "name": "Industrial", "bpm": "135-150", "root_midi": 29,
        "note": "factory-metal kit, distorted kick, harsh rims and claps",
        "ideal": _ideal((0.62, 680), (0.44, 3400), (0.86, 270), (0.66, 410),
                        (0.48, 610), (0.26, 3000), (0.52, 3400), (0.10, 9800),
                        (0.50, 8700), (1.90, 7400), (1.15, 8000)),
        "bonus": r"industrial|metal|raw|distort|hard|kortex",
        "avoid": r"hardstyle|soft|deep-house|round",
    },
    "hardcore": {
        "name": "Hardcore", "bpm": "160-180", "root_midi": 28,
        "note": "gabber-leaning saturated kick is the bass, relentless hats",
        "ideal": _ideal((0.72, 580), (0.38, 3500), (0.78, 250), (0.58, 390),
                        (0.44, 590), (0.22, 2900), (0.58, 3500), (0.09, 10200),
                        (0.48, 9200), (1.60, 7700), (0.95, 8200)),
        "bonus": r"hard|distort|raw|rumble|industrial",
        "avoid": r"soft|round|deep-house",
    },
}
WAVE2_ORDER = list(WAVE2_STYLES)

# Wave 3 (Elton, 13/12/2026 20:29: "busca biblioteca de Samples no
# Github para os outros estilos"): 8 styles the author's pool does not
# cover, from CC0 GitHub libraries (see docstring). Generated after
# waves 1-2; external candidates eligible only here.
WAVE3_STYLES = {
    "trap": {
        "name": "Trap", "bpm": "130-150", "root_midi": 30,
        "note": "808 bass on the root is the bassline, crisp snare, tight hats",
        "ideal": _ideal((0.60, 700), (0.32, 4000), (0.70, 320), (0.55, 470),
                        (0.42, 680), (0.16, 3000), (0.40, 3300), (0.06, 10000),
                        (0.40, 8800), (1.40, 7200), (0.85, 7900)),
        "bonus": r"01-hard-trap|808|hard-kick|hard-snare",
        "avoid": r"soulful|vintage|acoustic|bongo|conga",
    },
    "hip-hop": {
        "name": "Hip-Hop", "bpm": "85-100", "root_midi": 32,
        "note": "round 808 and punchy kick, snappy clap, bounce groove",
        "ideal": _ideal((0.50, 800), (0.36, 3600), (0.75, 320), (0.58, 460),
                        (0.44, 660), (0.18, 2800), (0.44, 3100), (0.08, 9200),
                        (0.45, 8200), (1.50, 7000), (0.95, 7600)),
        "bonus": r"02-bounce|bounce|808-round|punchy",
        "avoid": r"soulful|vintage|acoustic|industrial",
    },
    "lo-fi": {
        "name": "Lo-Fi", "bpm": "70-90", "root_midi": 33,
        "note": "vinyl-warm downsampled drums, soft kick, dusty hats",
        "ideal": _ideal((0.48, 650), (0.40, 2600), (0.85, 280), (0.65, 420),
                        (0.50, 600), (0.22, 2200), (0.48, 2500), (0.10, 7000),
                        (0.50, 6500), (1.70, 5800), (1.05, 6400)),
        "bonus": r"soulful|vintage|lofi|lo-fi",
        "avoid": r"hard-trap|electronic hard|industrial",
    },
    "idm-glitch": {
        "name": "IDM Glitch", "bpm": "120-160", "root_midi": 34,
        "note": "electronic and foley hits, metallic rims, broken accents",
        "ideal": _ideal((0.36, 1000), (0.30, 4200), (0.62, 360), (0.50, 520),
                        (0.38, 740), (0.14, 3400), (0.34, 3600), (0.06, 10200),
                        (0.36, 9000), (1.30, 7600), (0.80, 8300)),
        "bonus": r"electronic|foley|metal|tin hit|anvil|coins|latch",
        "avoid": r"soulful|vintage|acoustic|bongo|conga",
    },
    "dubstep": {
        "name": "Dubstep", "bpm": "140-150", "root_midi": 29,
        "note": "heavy electronic kick and snare crack, sub space below",
        "ideal": _ideal((0.55, 750), (0.40, 3800), (0.80, 300), (0.60, 450),
                        (0.45, 650), (0.20, 2900), (0.46, 3200), (0.08, 9500),
                        (0.48, 8500), (1.70, 7200), (1.00, 7800)),
        "bonus": r"electronic hard|808|impact|hard-trap|snare crack",
        "avoid": r"soulful|vintage|acoustic|soft",
    },
    "synthwave": {
        "name": "Synthwave", "bpm": "100-120", "root_midi": 33,
        "note": "analog gated-style kit, bright hats, dark cinematic drive",
        "ideal": _ideal((0.46, 900), (0.42, 3600), (0.80, 320), (0.60, 470),
                        (0.46, 680), (0.18, 2800), (0.52, 3200), (0.08, 9400),
                        (0.52, 8400), (1.80, 7200), (1.05, 7800)),
        "bonus": r"analog|808|electronic",
        "avoid": r"soulful|vintage|acoustic|bongo|conga",
    },
    "latin-afro": {
        "name": "Latin Afro", "bpm": "100-130", "root_midi": 34,
        "note": "bongos, congas, cowbell and shaker carry the groove",
        "ideal": _ideal((0.44, 850), (0.34, 3400), (0.70, 340), (0.55, 500),
                        (0.42, 700), (0.16, 3000), (0.40, 3000), (0.08, 9200),
                        (0.45, 8200), (1.50, 7000), (0.95, 7600)),
        "bonus": r"bongo|conga|cowbell|claves|shaker|tambourine|maraca|percussion",
        "avoid": r"hard-trap|electronic hard|industrial",
    },
    "acoustic-jazz": {
        "name": "Acoustic Jazz", "bpm": "90-140", "root_midi": 35,
        "note": "acoustic kit, ride-led, warm toms and rim side stick",
        "ideal": _ideal((0.45, 800), (0.38, 3400), (0.90, 300), (0.70, 440),
                        (0.55, 620), (0.18, 2700), (0.40, 2800), (0.09, 8800),
                        (0.55, 7800), (1.90, 6800), (1.30, 7400)),
        "bonus": r"acoustic|ride|tom floor|rim side",
        "avoid": r"hard-trap|electronic|808|industrial",
    },
}
WAVE3_ORDER = list(WAVE3_STYLES)
ALL_STYLES = {**STYLES, **WAVE2_STYLES, **WAVE3_STYLES}
ALL_STYLE_ORDER = STYLE_ORDER + WAVE2_ORDER + WAVE3_ORDER


def kit_plan(styles=None, order=None):
    """8 styles x 6, Camelot keys distributed over the wheel
    (each A key 3x, each B key 1x), assigned to styles by how close
    the key's tonic sits to the style's preferred kick root.
    Default = wave 1; wave 2 passes its own styles/order and is
    generated after wave 1, so wave-1 kits stay byte-identical."""
    styles = STYLES if styles is None else styles
    order = STYLE_ORDER if order is None else order
    # assign keys to styles: each style 6 distinct keys, each A key in
    # 3 styles, each B key in 1, minimizing |style root preference -
    # key tonic| (integer program, HiGHS via scipy; deterministic)
    from scipy.optimize import Bounds, LinearConstraint, milp
    codes = [f"{n}A" for n in range(1, 13)] + [f"{n}B" for n in range(1, 13)]
    ns, nk = len(order), len(codes)
    cost = np.zeros(ns * nk)
    for si, style in enumerate(order):
        for ki, code in enumerate(codes):
            rm = root_midi_for_pc(camelot_tonic_pc(code))
            cost[si * nk + ki] = abs(styles[style]["root_midi"] - rm) \
                + 0.01 * si + 0.001 * ki  # deterministic tie-break
    rows, lb, ub = [], [], []
    for si in range(ns):  # 6 kits per style
        row = np.zeros(ns * nk); row[si * nk:(si + 1) * nk] = 1
        rows.append(row); lb.append(KITS_PER_STYLE); ub.append(KITS_PER_STYLE)
    for ki, code in enumerate(codes):  # A x3, B x1
        row = np.zeros(ns * nk); row[ki::nk] = 1
        want = 3 if code.endswith("A") else 1
        rows.append(row); lb.append(want); ub.append(want)
    res = milp(cost, integrality=np.ones(ns * nk), bounds=Bounds(0, 1),
               constraints=LinearConstraint(np.array(rows), lb, ub))
    assert res.success, res.message
    x = np.round(res.x).reshape(ns, nk)
    assigned = {}
    for si, style in enumerate(order):
        chosen = [codes[ki] for ki in range(nk) if x[si, ki] > 0.5]
        # slot order within the style: by wheel number, A before B
        chosen.sort(key=lambda c: (int(c[:-1]), c[-1]))
        for i, code in enumerate(chosen):
            assigned[(style, i)] = code
    plan = []
    for style in order:
        for i in range(KITS_PER_STYLE):
            code = assigned[(style, i)]
            pc = camelot_tonic_pc(code)
            root = root_midi_for_pc(pc)
            num = i + 1
            plan.append({
                "id": f"{style}-{code.lower()}-{num:02d}",
                "name": f"{styles[style]['name']} {code} {num:02d}",
                "style": style, "bpm": styles[style]["bpm"],
                "camelot": code, "root_midi": root,
                "root_note": midi_name(root),
                "root_hz": round(midi_hz(root), 2),
                "minor": code.endswith("A"),
                "slot": i,
                "note": styles[style]["note"],
            })
    # interleave styles for generation so scarce lanes spread evenly;
    # the index itself is sorted by style/slot afterwards
    plan.sort(key=lambda k: (k["slot"], order.index(k["style"])))
    return plan


def lane_targets(kit):
    """Target midi note per tonal lane, harmonic with the root.
    Two tom layouts alternate by slot: third-based (compact) and
    fifth/octave (open)."""
    r = kit["root_midi"]
    third = 3 if kit["minor"] else 4
    if kit["slot"] % 2 == 0:
        lt, mt, ht = r + 12, r + 12 + third, r + 19
    else:
        lt, mt, ht = r + 12, r + 19, r + 24
    return {"BD": r, "LT": lt, "MT": mt, "HT": ht,
            "SD": r + 24 + third, "RS": r + 31, "CP": r + 36}


# ------------------------------------------------------------------- audio
def decode(path):
    """WAV/FLAC -> float32 stereo 44.1k, or None. FLAC (phazite
    pack) is decoded with ffmpeg to raw f32le; no code from the
    external repos is ever executed, only audio is read."""
    if path.lower().endswith(".flac"):
        import subprocess
        try:
            raw = subprocess.run(
                ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le",
                 "-ac", "2", "-ar", str(SR), "pipe:1"],
                capture_output=True, timeout=60, check=True).stdout
        except Exception:
            return None
        a = np.frombuffer(raw, dtype="<f4").astype(np.float32)
        if len(a) < 2:
            return None
        return a.reshape(-1, 2).copy()
    try:
        with wave.open(path) as w:
            n, ch, sw, fr = w.getnframes(), w.getnchannels(), w.getsampwidth(), w.getframerate()
            raw = w.readframes(n)
    except Exception:
        try:
            from scipy.io import wavfile
            fr, data = wavfile.read(path)
            a = data.astype(np.float32)
            if data.dtype == np.int16:
                a /= 32768.0
            elif data.dtype == np.int32:
                a /= 2147483648.0
            if a.ndim == 1:
                a = a[:, None]
            ch, n = a.shape[1], len(a)
            if ch not in (1, 2) or n == 0:
                return None
            if ch == 1:
                a = np.repeat(a, 2, axis=1)
            return _resample_to_sr(a, fr)
        except Exception:
            return None
    if n == 0 or ch not in (1, 2) or sw not in (1, 2, 3, 4):
        return None
    if sw == 1:
        a = (np.frombuffer(raw, dtype=np.uint8).astype(np.float32) - 128) / 128.0
    elif sw == 2:
        a = np.frombuffer(raw, dtype="<i2").astype(np.float32) / 32768.0
    elif sw == 3:
        b = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3)
        v = b[:, 0].astype(np.int32) | (b[:, 1].astype(np.int32) << 8) | (b[:, 2].astype(np.int32) << 16)
        v = np.where(v >= 1 << 23, v - (1 << 24), v)
        a = v.astype(np.float32) / 8388608.0
    else:
        a = np.frombuffer(raw, dtype="<i4").astype(np.float32) / 2147483648.0
    a = a.reshape(-1, ch)
    if ch == 1:
        a = np.repeat(a, 2, axis=1)
    return _resample_to_sr(a, fr)


def _resample_to_sr(a, fr):
    if fr == SR:
        return a
    m = int(round(len(a) * SR / fr))
    x = np.linspace(0, len(a) - 1, m)
    return np.stack([np.interp(x, np.arange(len(a)), a[:, c])
                     for c in range(2)], axis=1).astype(np.float32)


def onset_trim(a):
    mono = np.abs(a).max(axis=1)
    idx = np.where(mono > 0.001)[0]
    if len(idx):
        return a[max(idx[0] - 64, 0):]
    return a


def metrics(a):
    mono = a.mean(axis=1)
    peak = float(np.abs(a).max()) if len(a) else 0.0
    rms = float(np.sqrt((mono ** 2).mean())) if len(mono) else 0.0
    seg = mono[:8192] * np.hanning(min(len(mono), 8192))
    spec = np.abs(np.fft.rfft(seg, 16384))
    freqs = np.fft.rfftfreq(16384, 1 / SR)
    total = spec.sum()
    centroid = float((spec * freqs).sum() / total) if total > 0 else 0.0
    low = float(spec[freqs < 150].sum() / total) if total > 0 else 0.0
    return {"duration_s": round(len(a) / SR, 3), "peak": round(peak, 4),
            "rms": round(rms, 4), "centroid_hz": int(centroid),
            "low_ratio": round(low, 3)}


def detect_pitch(a, group):
    """Fundamental of the body/tail via normalized autocorrelation.
    Returns (hz, confidence) or (None, confidence)."""
    cfg = PITCH_CFG[group]
    if cfg[0] is None:
        return None, 0.0
    (fmin, fmax), start_s, len_s, lp_hz = cfg
    x = onset_trim(a).mean(axis=1).astype(np.float64)
    start = int(start_s * SR)
    if len(x) - start < int(0.03 * SR):
        start = min(int(0.01 * SR), max(len(x) // 4, 0))
    x = x[start:start + int(len_s * SR)]
    if len(x) < int(0.025 * SR):
        return None, 0.0
    # low-pass to emphasize the fundamental over click/noise
    sos = sig.butter(4, lp_hz, btype="low", fs=SR, output="sos")
    x = sig.sosfilt(sos, x)
    x = x - x.mean()
    if np.sqrt((x ** 2).mean()) < 1e-5:
        return None, 0.0
    x = x * np.hanning(len(x))
    nfft = 1 << int(np.ceil(np.log2(2 * len(x))))
    spec = np.fft.rfft(x, nfft)
    ac = np.fft.irfft(spec * np.conj(spec), nfft)[:len(x)]
    if ac[0] <= 0:
        return None, 0.0
    ac = ac / ac[0]
    lag_min, lag_max = int(SR / fmax), min(int(SR / fmin), len(x) - 1)
    if lag_max <= lag_min:
        return None, 0.0
    seg = ac[lag_min:lag_max + 1]
    # local peaks in the lag range
    peaks = [i for i in range(1, len(seg) - 1)
             if seg[i] >= seg[i - 1] and seg[i] >= seg[i + 1] and seg[i] > 0.2]
    if not peaks:
        return None, round(float(max(seg.max(), 0.0)), 3)
    best_val = max(seg[i] for i in peaks)
    # earliest peak within 92% of the best: avoids the sub-octave lag
    chosen = next(i for i in peaks if seg[i] >= 0.92 * best_val)
    lag = lag_min + chosen
    # parabolic interpolation around the peak
    if 0 < lag < len(ac) - 1:
        y0, y1, y2 = ac[lag - 1], ac[lag], ac[lag + 1]
        denom = y0 - 2 * y1 + y2
        shift = 0.5 * (y0 - y2) / denom if denom != 0 else 0.0
        shift = float(np.clip(shift, -1, 1))
    else:
        shift = 0.0
    hz = SR / (lag + shift)
    conf = float(np.clip(seg[chosen], 0.0, 1.0))
    if not (fmin * 0.94 <= hz <= fmax * 1.06):
        return None, round(conf, 3)
    return hz, round(conf, 3)


def analyze(a, group):
    m = metrics(a)
    hz, conf = detect_pitch(a, group)
    rec = dict(m)
    rec["confidence"] = conf
    if hz is not None and conf >= CONF_NOTE:
        midi_f = 69 + 12 * math.log2(hz / 440.0)
        nearest = int(round(midi_f))
        rec.update({"hz": round(hz, 2), "note": midi_name(nearest),
                    "midi": nearest, "cents": int(round((midi_f - nearest) * 100))})
    else:
        rec.update({"hz": None, "note": None, "midi": None, "cents": None})
    return rec


# ------------------------------------------------------------------ pools
EXTERNAL_ROOT = os.path.join(HOME, "workspace/scratch-kits-gh")
# source id -> (credit, license) for external CC0 candidates
SOURCE_META = {}


def external_candidates(pool):
    """Add CC0 GitHub one-shots (wave-3 styles only) to the pool.
    Mapping is by folder/filename, audited file by file: loops, FX
    sweeps/risers and piano are excluded; only drum one-shots enter."""
    boochi = os.path.join(EXTERNAL_ROOT, "boochi/drum-samples")
    phazite = os.path.join(EXTERNAL_ROOT, "phazite/pack")
    b_credit = ("Boochi44/free-drum-samples (some derived from Edward "
                "Loveall TR-808 set), via GitHub")
    b_license = "CC0 1.0 (repository README licensing section)"
    p_credit = "august-byrne/phazite-sounds, via GitHub"
    p_license = "CC0 1.0 (LICENSE.txt; provenance in pack/sources.json)"

    def add(group, path, source, credit, license_):
        if os.path.exists(path):
            pool[group].append((path, source))
            SOURCE_META[source] = (credit, license_)

    if os.path.isdir(boochi):
        for kit in sorted(os.listdir(boochi)):
            base = os.path.join(boochi, kit)
            if not os.path.isdir(base):
                continue
            for sub, group in (("kicks", "BD"), ("808s", "BD"),
                               ("snares", "SD"), ("claps", "CP"),
                               ("hi-hats", "CH"), ("open-hats", "OH")):
                d = os.path.join(base, sub)
                if os.path.isdir(d):
                    for f in sorted(os.listdir(d)):
                        if f.lower().endswith(".wav"):
                            add(group, os.path.join(d, f),
                                f"github:Boochi44/free-drum-samples/drum-samples/{kit}/{sub}/{f}",
                                b_credit, b_license)
            for sub in ("percs", "fx"):
                d = os.path.join(base, sub)
                if not os.path.isdir(d):
                    continue
                for f in sorted(os.listdir(d)):
                    if not f.lower().endswith(".wav"):
                        continue
                    low = f.lower()
                    if "tom" in low or low.startswith(("lt", "ht")):
                        group = "TOM"
                    elif "rim" in low or "cowbell" in low or "maraca" in low:
                        group = "RS"
                    elif "cymbal" in low or low.startswith("cy"):
                        group = "CC"
                    else:
                        continue
                    add(group, os.path.join(d, f),
                        f"github:Boochi44/free-drum-samples/drum-samples/{kit}/{sub}/{f}",
                        b_credit, b_license)
    if os.path.isdir(phazite):
        rules = [
            ("808s", "BD", None), ("Drums/Kicks", "BD", None),
            ("Drums/Snares", "SD", None), ("Drums/Claps", "CP", None),
            ("Drums/Toms", "TOM", None),
            ("Drums/Percussion", None, None),
            ("Foley", "RS", r"metal|tin|anvil|coins|latch|wood knock"),
        ]
        for sub, group, keep in rules:
            d = os.path.join(phazite, sub)
            if not os.path.isdir(d):
                continue
            for f in sorted(os.listdir(d)):
                if not f.lower().endswith(".flac"):
                    continue
                low = f.lower()
                if keep and not re.search(keep, low):
                    continue
                g = group
                if sub == "Drums/Snares" and "rim side" in low:
                    g = "RS"
                elif sub == "Drums/Percussion":
                    g = "TOM" if re.search(r"bongo|conga", low) else "RS"
                add(g, os.path.join(d, f),
                    f"github:august-byrne/phazite-sounds/pack/{sub}/{f}",
                    p_credit, p_license)
        for f in sorted(os.listdir(os.path.join(phazite, "Drums/Hats"))):
            if not f.lower().endswith(".flac") or "pedal" in f.lower():
                continue
            g = "OH" if "open" in f.lower() else "CH"
            add(g, os.path.join(phazite, "Drums/Hats", f),
                f"github:august-byrne/phazite-sounds/pack/Drums/Hats/{f}",
                p_credit, p_license)
        for f in sorted(os.listdir(os.path.join(phazite, "Drums/Cymbals"))):
            if not f.lower().endswith(".flac"):
                continue
            g = "RC" if "ride" in f.lower() else "CC"
            add(g, os.path.join(phazite, "Drums/Cymbals", f),
                f"github:august-byrne/phazite-sounds/pack/Drums/Cymbals/{f}",
                p_credit, p_license)


def candidates(samples_repo):
    """group -> [(abs path, repo-relative source)] from the published pool."""
    pool = {g: [] for g in POOL_RE}
    hard = os.path.join(samples_repo, "samples/hard-techno/one-shots")
    for f in sorted(os.listdir(hard)):
        if not f.lower().endswith(".wav") or BAD_RE.search(f):
            continue
        for group, rx in POOL_RE.items():
            if re.search(rx, f, re.I):
                pool[group].append((os.path.join(hard, f),
                                    f"samples/hard-techno/one-shots/{f}"))
    for style in ("techno", "schranz", "drum-and-bass", "707",
                  "acid", "electro", "house", "hard-techno"):
        d = os.path.join(samples_repo, "samples", style, "one-shots")
        if not os.path.isdir(d):
            continue
        for lane in LANES:
            p = os.path.join(d, lane + ".wav")
            if os.path.exists(p):
                pool[GROUP[lane]].append(
                    (p, f"samples/{style}/one-shots/{lane}.wav"))
    external_candidates(pool)
    # dedupe identical paths within a group (hard-techno starter lanes)
    for group in pool:
        seen, uniq = set(), []
        for item in pool[group]:
            if item[0] not in seen:
                seen.add(item[0])
                uniq.append(item)
        pool[group] = uniq
    return pool


def load_analysis(samples_repo, pool, use_cache=True):
    """Analyze every candidate; cache in kits/analysis.json (keyed by
    source + sha256 + group) so reruns are fast and reproducible."""
    kits_dir = os.path.join(samples_repo, "kits")
    cache_path = os.path.join(kits_dir, "analysis.json")
    cache = {}
    if use_cache and os.path.exists(cache_path):
        try:
            old = json.load(open(cache_path))
            assert old.get("pitch_cfg_version") == PITCH_CFG_VERSION
            for entry in old.get("sources", []):
                for group, rec in entry.get("groups", {}).items():
                    cache[(entry["source"], entry["sha256"], group)] = rec
        except Exception:
            cache = {}
    sources = {}   # source -> {sha256, groups:{group:rec}, path}
    audio = {}     # path -> decoded array (only kept for chosen later? no: drop)
    total = sum(len(v) for v in pool.values())
    done = 0
    for group in sorted(pool):
        for path, source in pool[group]:
            done += 1
            if done % 400 == 0:
                print(f"  analysis {done}/{total}", flush=True)
            entry = sources.get(source)
            if entry is None:
                sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
                entry = {"source": source, "sha256": sha, "groups": {}, "_path": path}
                sources[source] = entry
            key = (source, entry["sha256"], group)
            if key in cache:
                entry["groups"][group] = cache[key]
                continue
            if path not in audio:
                audio[path] = decode(path)
            a = audio[path]
            if a is None:
                rec = {"duration_s": 0, "peak": 0, "rms": 0, "centroid_hz": 0,
                       "low_ratio": 0, "confidence": 0.0, "hz": None,
                       "note": None, "midi": None, "cents": None,
                       "unreadable": True}
            else:
                rec = analyze(a, group)
            entry["groups"][group] = rec
        audio.clear()
    return sources


def write_analysis(samples_repo, sources):
    kits_dir = os.path.join(samples_repo, "kits")
    os.makedirs(kits_dir, exist_ok=True)
    entries = []
    for source in sorted(sources):
        e = sources[source]
        entries.append({"source": source, "sha256": e["sha256"],
                        "groups": {g: e["groups"][g] for g in sorted(e["groups"])}})
    doc = {"format": "reborn-707-sample-analysis", "version": 1,
           "pitch_cfg_version": PITCH_CFG_VERSION,
           "method": "fundamental by normalized autocorrelation of the "
                     "low-passed body/tail (attack skipped); note = nearest "
                     "equal-tempered note; cents = deviation; confidence = "
                     "autocorrelation peak; hats/cymbals inharmonic (null)",
           "sources": entries}
    with open(os.path.join(kits_dir, "analysis.json"), "w") as f:
        json.dump(doc, f, indent=1, ensure_ascii=False, sort_keys=False)
        f.write("\n")
    return len(entries)


# --------------------------------------------------------------- selection
def style_score(style, lane, source_name, rec):
    ideal_d, ideal_c = ALL_STYLES[style]["ideal"][lane]
    d, c = rec["duration_s"], max(rec["centroid_hz"], 1)
    s = -abs(math.log2(max(d, 0.01) / ideal_d)) * 2.0
    s += -abs(math.log2(c / ideal_c)) * 1.5
    s += min(rec["rms"] * 4, 1.0)
    if rec["peak"] >= 0.999:
        s -= 0.3
    name = source_name.lower()
    if re.search(ALL_STYLES[style]["bonus"], name):
        s += 1.0
    if re.search(ALL_STYLES[style]["avoid"], name):
        s -= 1.2
    if lane == "BD":
        s += rec["low_ratio"] * 1.5
    elif lane in ("CH", "OH", "CC", "RC", "CP", "SD", "RS"):
        s -= rec["low_ratio"] * 2.0
    return s


def pitch_score(lane, target_midi, rec):
    """(score, tune_cents, declared) for a tonal lane candidate."""
    if rec["hz"] is None:
        # unknown pitch: bad for kick/toms, tolerable for noise bodies
        return (-2.5 if lane in ("BD", "LT", "MT", "HT") else -0.4), 0, False
    midi_f = 69 + 12 * math.log2(rec["hz"] / 440.0)
    dev = (midi_f - target_midi) * 100.0
    if abs(dev) <= TUNE_MAX_CENTS:
        tune = -int(round(dev)) if abs(dev) >= 5 else 0
        return 2.0 - abs(dev) / TUNE_MAX_CENTS * 0.5 + rec["confidence"], tune, True
    # outside the correction window: steep penalty, no tuning applied
    return 0.2 - (abs(dev) - TUNE_MAX_CENTS) / 60.0 + rec["confidence"] * 0.5, 0, True


def usable(rec):
    return (not rec.get("unreadable") and 0.03 <= rec["duration_s"] <= 4.0
            and rec["rms"] >= 0.01 and rec["peak"] >= 0.05)


# -------------------------------------------------------------- processing
def tune_resample(a, tune_cents):
    if tune_cents == 0:
        return a
    ratio = 2 ** (tune_cents / 1200.0)  # pitch multiplier
    frac = Fraction(ratio).limit_denominator(400)
    # resample_poly(up, down) multiplies length by up/down; pitching up
    # by `ratio` means shortening by ratio -> up/down = 1/ratio
    up, down = frac.denominator, frac.numerator
    out = sig.resample_poly(a, up, down, axis=0)
    return out.astype(np.float32)


def process(a, lane, tune_cents, gain_db=0.0):
    cap_s, peak_db = LANE_CAP[lane]
    a = onset_trim(a.copy())
    a = tune_resample(a, tune_cents)
    a = a[:int(cap_s * SR)]
    fade = min(len(a), int((0.020 if lane in ("CC", "RC", "OH") else 0.005) * SR))
    if fade:
        a[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None]
    peak = float(np.abs(a).max()) or 1.0
    a = a * (10 ** ((peak_db + gain_db) / 20) / peak)
    return np.clip(a, -1, 1)


def write_aiff(path, a):
    """Pure AIFF (FORM/COMM/SSND), 16-bit big-endian stereo 44.1 kHz."""
    pcm = (a * 32767).astype(">i2").tobytes()
    frames = len(a)

    def chunk(tag, body):
        return tag + struct.pack(">I", len(body)) + body + (b"\0" if len(body) % 2 else b"")

    rate = bytes.fromhex("400eac44000000000000")  # 44100, 80-bit extended
    comm = struct.pack(">hIh", 2, frames, 16) + rate
    ssnd = struct.pack(">II", 0, 0) + pcm
    form_body = b"AIFF" + chunk(b"COMM", comm) + chunk(b"SSND", ssnd)
    data = b"FORM" + struct.pack(">I", len(form_body)) + form_body
    # skip the write when identical: reruns stay cheap and earlier
    # waves are literally untouched on disk
    if not (os.path.exists(path) and open(path, "rb").read() == data):
        with open(path, "wb") as f:
            f.write(data)
    return data


REUSE_TUNE_CYCLE = [-150, 100, -75, 150, -100, 75, -50, 50]


def build(samples_repo, use_cache=True):
    pool = candidates(samples_repo)
    print("inventory per group:", {g: len(pool[g]) for g in sorted(pool)})
    sources = load_analysis(samples_repo, pool, use_cache)
    n = write_analysis(samples_repo, sources)
    print(f"analysis: {n} unique sources -> kits/analysis.json")

    # group -> list of candidate dicts
    by_group = defaultdict(list)
    for source, entry in sources.items():
        for group, rec in entry["groups"].items():
            if usable(rec):
                by_group[group].append({"source": source, "path": entry["_path"],
                                        "sha256": entry["sha256"], "rec": rec,
                                        "external": source in SOURCE_META})
    for group in by_group:
        by_group[group].sort(key=lambda c: c["source"])
        print(f"  usable {group}: {len(by_group[group])}")

    plan = (kit_plan() + kit_plan(WAVE2_STYLES, WAVE2_ORDER)
            + kit_plan(WAVE3_STYLES, WAVE3_ORDER))
    used = Counter()          # source sha256 -> times used (global)
    output_hashes = set()
    kits_out = []
    audio_cache = {}

    for kit in plan:
        targets = lane_targets(kit)
        kit_dir = os.path.join(samples_repo, "kits", kit["id"])
        os.makedirs(kit_dir, exist_ok=True)
        entry = {"id": kit["id"], "name": kit["name"], "style": kit["style"],
                 "bpm": kit["bpm"], "camelot": kit["camelot"],
                 "root_note": kit["root_note"], "root_hz": kit["root_hz"],
                 "note": kit["note"] + f"; root {kit['root_note']} = Camelot "
                 f"{kit['camelot']} tonic; BD on root, toms/SD/RS/CP tuned "
                 f"to compatible degrees (same key, +/-1, relative)",
                 "lanes": {}, "alt": {}}
        in_kit = set()
        for lane_key in LANES + [l + "2" for l in ALT_LANES]:
            lane = lane_key.rstrip("2")
            group = GROUP[lane]
            ranked = []
            wave3 = kit["style"] in WAVE3_STYLES
            for cand in by_group[group]:
                if cand["sha256"] in in_kit:
                    continue
                if cand["external"] and not wave3:
                    continue  # external CC0 pool: wave-3 styles only
                rec = cand["rec"]
                match_name = cand["source"] if wave3 else os.path.basename(cand["source"])
                s = style_score(kit["style"], lane, match_name, rec)
                if wave3 and cand["external"]:
                    s += 8.0  # new styles carry the new libraries' character
                tune, declared = 0, False
                if lane == "BD":
                    # kick must sit on the kit root: only candidates
                    # inside the fine-tune window of the target note
                    if rec["hz"] is None:
                        continue
                    dev = abs((69 + 12 * math.log2(rec["hz"] / 440.0)
                               - targets[lane]) * 100.0)
                    if dev > TUNE_MAX_CENTS:
                        continue
                if lane in TONAL_LANES:
                    ps, tune, declared = pitch_score(lane, targets[lane], rec)
                    s += ps
                    if lane in ("LT", "MT", "HT") and "perc" in os.path.basename(cand["source"]).lower() \
                            and "tom" not in os.path.basename(cand["source"]).lower():
                        s -= 0.4  # prefer real toms, tonal perc fills in
                s -= used[cand["sha256"]] * (6.0 if lane in TONAL_LANES else 14.0)  # unique source strongly preferred
                ranked.append((s, cand["source"], cand, tune, declared))
            ranked.sort(key=lambda t: (-t[0], t[1]))
            if not ranked:
                raise SystemExit(f"no candidate for {kit['id']} {lane_key}")
            _s, _src, cand, tune, declared = ranked[0]
            rec = cand["rec"]
            reused = used[cand["sha256"]] > 0
            if reused and lane not in TONAL_LANES:
                # scarce inharmonic lane: distinct tuning per reuse
                tune = REUSE_TUNE_CYCLE[(used[cand["sha256"]] - 1) % len(REUSE_TUNE_CYCLE)]
            used[cand["sha256"]] += 1
            in_kit.add(cand["sha256"])
            if cand["path"] not in audio_cache:
                if len(audio_cache) > 60:
                    audio_cache.clear()
                audio_cache[cand["path"]] = decode(cand["path"])
            a = audio_cache[cand["path"]]
            # render; guarantee no duplicate output anywhere
            gain_db = -0.5 * (used[cand["sha256"]] - 1) if reused else 0.0
            for _attempt in range(20):
                data = write_aiff(os.path.join(kit_dir, lane_key + ".aif"),
                                  process(a, lane, tune, gain_db))
                h = hashlib.sha256(data).hexdigest()
                if h not in output_hashes:
                    break
                gain_db -= 0.37
            output_hashes.add(h)
            if lane in TONAL_LANES and declared:
                midi_f = 69 + 12 * math.log2(rec["hz"] / 440.0)
                final_midi_f = midi_f + tune / 100.0
                final_note_midi = int(round(final_midi_f))
                lane_rec = {
                    "note": midi_name(final_note_midi),
                    "hz": round(midi_hz(final_midi_f), 2),
                    "cents": int(round((final_midi_f - final_note_midi) * 100)),
                    "camelot": camelot_for_note(final_note_midi % 12, kit["camelot"]),
                }
            else:
                lane_rec = {"note": None, "hz": None, "cents": None, "camelot": None}
            lane_rec = {
                "file": f"kits/{kit['id']}/{lane_key}.aif",
                "sha256": h, "size": len(data),
                **lane_rec,
                "tune_cents": tune,
                "centroid_hz": rec["centroid_hz"],
                "confidence": rec["confidence"],
                "source": cand["source"],
                "credit": SOURCE_META.get(
                    cand["source"],
                    ("author sample library (Elton), via reborn-338-samples",
                     "author's own library; no factory library content"))[0],
                "license": SOURCE_META.get(
                    cand["source"],
                    ("author sample library (Elton), via reborn-338-samples",
                     "author's own library; no factory library content"))[1],
            }
            if reused:
                lane_rec["reused"] = True
            if lane_key.endswith("2"):
                entry["alt"][lane] = lane_rec
            else:
                entry["lanes"][lane] = lane_rec
        kits_out.append(entry)
        print(kit["id"], kit["camelot"], kit["root_note"],
              "BD", entry["lanes"]["BD"]["source"].split("/")[-1],
              entry["lanes"]["BD"]["note"], entry["lanes"]["BD"]["tune_cents"])

    kits_out.sort(key=lambda k: (ALL_STYLE_ORDER.index(k["style"]), k["id"].rsplit("-", 1)[-1]))
    index = {"format": "reborn-707-kit-index", "version": 1,
             "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
             "kits": kits_out}
    with open(os.path.join(samples_repo, "kits", "index.json"), "w") as f:
        json.dump(index, f, indent=1, ensure_ascii=False)
        f.write("\n")
    update_readme(samples_repo, kits_out)
    print(f"kits: {len(kits_out)} -> kits/index.json")
    return kits_out


def update_readme(samples_repo, kits):
    path = os.path.join(samples_repo, "README.md")
    text = open(path).read() if os.path.exists(path) else "# reborn-338-samples\n"
    by_style = Counter(k["style"] for k in kits)
    by_camelot = Counter(k["camelot"] for k in kits)
    styles_line = ", ".join(f"{ALL_STYLES[s]['name']} {by_style[s]}" for s in ALL_STYLE_ORDER if by_style[s])
    camelot_line = ", ".join(f"{c}×{by_camelot[c]}" for c in
                             sorted(by_camelot, key=lambda c: (int(c[:-1]), c[-1])))
    section = f"""<!-- kits:start -->
## 707 kit library — harmonic kits on the Camelot wheel

`kits/` holds **{len(kits)} complete RBR 707 kits** ({styles_line}), each with
11 lanes (BD SD LT MT HT RS CP CH OH CC RC) plus alt sounds (BD2 SD2 RS2 CP2)
as pure AIFF 16-bit stereo 44.1 kHz, generated by
`tools/707-kits/build_library.py` in the Reborn 338 repo from the one-shot
pool above plus, for the wave-3 styles (trap, hip-hop, lo-fi, IDM glitch,
dubstep, synthwave, latin/afro, acoustic jazz), CC0 GitHub libraries
Boochi44/free-drum-samples and august-byrne/phazite-sounds — credit and
license recorded per lane in the index.

Every kit is declared in the **Camelot wheel** (the circle-of-fifths
adaptation used by Mixed In Key / Rekordbox / Serato / Traktor / VirtualDJ:
8A = A minor, 8B = C major) and distributed over the whole wheel
({camelot_line} — minor keys predominate, as techno/hard/DnB live there).
The kit root is the tonic of its Camelot key: the kick is tuned to the root,
toms to the octave/third/fifth above it, and snare/rim/clap bodies to
compatible degrees — same key, ±1 on the wheel, or relative major/minor — so
the kit sounds harmonic with a 303 line in that key. Each sample was analyzed
individually (fundamental, nearest note, deviation in cents, periodicity
confidence; hats/cymbals are inharmonic and record `null` plus centroid) and
fine-tuned by resampling when within ~120 cents of its target.

The app fetches the kit index at runtime — no app deploy needed:

```
https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/kits/index.json
```

`kits/index.json` records per kit: id, name (style + Camelot, e.g.
"Hard Techno 8A 01"), style, bpm, camelot, root note/Hz; and per lane: file,
sha256, size, note, Hz, cents, camelot, tune_cents applied, centroid,
confidence, source, credit and license. `kits/analysis.json` is the full
sample-by-sample analysis cache the kits were built from.
<!-- kits:end -->
"""
    if "<!-- kits:start -->" in text:
        text = re.sub(r"<!-- kits:start -->.*?<!-- kits:end -->\n?", section, text, flags=re.S)
    else:
        text = text.rstrip() + "\n\n" + section
    with open(path, "w") as f:
        f.write(text)


# -------------------------------------------------------------- validation
def read_aiff(path):
    data = open(path, "rb").read()
    assert data[:4] == b"FORM" and data[8:12] == b"AIFF", path
    pos, frames, pcm = 12, None, None
    while pos + 8 <= len(data):
        tag, size = data[pos:pos + 4], struct.unpack(">I", data[pos + 4:pos + 8])[0]
        body = data[pos + 8:pos + 8 + size]
        if tag == b"COMM":
            ch, frames, bits = struct.unpack(">hIh", body[:8])
            assert (ch, bits) == (2, 16), (path, ch, bits)
        elif tag == b"SSND":
            pcm = body[8:]
        pos += 8 + size + (size % 2)
    assert frames is not None and pcm is not None and len(pcm) == frames * 4, path
    a = np.frombuffer(pcm, dtype=">i2").astype(np.float32).reshape(-1, 2) / 32768.0
    return a, data


def validate(samples_repo):
    index = json.load(open(os.path.join(samples_repo, "kits", "index.json")))
    assert index["format"] == "reborn-707-kit-index" and index["version"] == 1
    kits = index["kits"]
    hashes, total_size, lane_count = set(), 0, 0
    cents_after, tune_abs = [], []
    reused = Counter()
    for kit in kits:
        assert set(kit["lanes"]) == set(LANES), kit["id"]
        assert set(kit["alt"]) == set(ALT_LANES), kit["id"]
        assert camelot_tonic_pc(kit["camelot"]) == NOTE_NAMES.index(
            re.match(r"([A-G]#?b?)", kit["root_note"]).group(1)), kit["id"]
        for lane_key, rec in list(kit["lanes"].items()) + \
                [(k + "2", v) for k, v in kit["alt"].items()]:
            lane = lane_key.rstrip("2")
            path = os.path.join(samples_repo, rec["file"])
            a, data = read_aiff(path)
            assert hashlib.sha256(data).hexdigest() == rec["sha256"], rec["file"]
            assert len(data) == rec["size"], rec["file"]
            assert rec["sha256"] not in hashes, f"duplicate output {rec['file']}"
            hashes.add(rec["sha256"])
            total_size += len(data)
            lane_count += 1
            if rec.get("reused"):
                reused[lane] += 1
            if rec["tune_cents"]:
                tune_abs.append(abs(rec["tune_cents"]))
            if lane in ("BD", "LT", "MT", "HT") and rec["note"]:
                hz, conf = detect_pitch(a, GROUP[lane])
                if hz and conf >= CONF_NOTE:
                    midi_f = 69 + 12 * math.log2(hz / 440.0)
                    cents_after.append(abs((midi_f - round(midi_f)) * 100))
    print(f"kits {len(kits)}  lanes {lane_count}  total {total_size/1e6:.1f} MB")
    print("by style:", dict(Counter(k["style"] for k in kits)))
    print("by camelot:", dict(sorted(Counter(k["camelot"] for k in kits).items(),
                                     key=lambda kv: (int(kv[0][:-1]), kv[0][-1]))))
    print("roots:", dict(Counter(k["root_note"] for k in kits)))
    print("reused lanes:", dict(reused), "total reused", sum(reused.values()))
    if tune_abs:
        print(f"tuning applied on {len(tune_abs)} lanes, |tune_cents| "
              f"mean {np.mean(tune_abs):.0f} max {max(tune_abs)}")
    if cents_after:
        c = np.array(cents_after)
        print(f"post-tuning re-measure BD/toms n={len(c)} |cents| "
              f"mean {c.mean():.0f} p90 {np.percentile(c, 90):.0f} max {c.max():.0f}")
    print("VALIDATION OK")


def selftest():
    # synthetic kick-like tone: pitch sweep settling on F1, plus click
    t = np.arange(int(0.5 * SR)) / SR
    freq = 43.65 + 120 * np.exp(-t * 60)
    phase = 2 * np.pi * np.cumsum(freq) / SR
    x = np.sin(phase) * np.exp(-t * 9)
    a = np.stack([x, x], axis=1).astype(np.float32)
    hz, conf = detect_pitch(a, "BD")
    print(f"synthetic F1 kick -> hz={hz:.2f} conf={conf}")
    assert hz and abs(1200 * math.log2(hz / 43.65)) < 60
    # synthetic tom A2 = 110 Hz
    x = np.sin(2 * np.pi * 110 * t) * np.exp(-t * 7)
    a = np.stack([x, x], axis=1).astype(np.float32)
    hz, conf = detect_pitch(a, "TOM")
    print(f"synthetic A2 tom -> hz={hz:.2f} conf={conf}")
    assert hz and abs(1200 * math.log2(hz / 110)) < 30
    # camelot sanity
    assert camelot_tonic_pc("8A") == 9 and camelot_tonic_pc("8B") == 0
    assert camelot_tonic_pc("4A") == 5 and camelot_tonic_pc("1A") == 8
    assert camelot_for_note(5, "4A") == "4A"      # F in Fm
    assert camelot_for_note(0, "4A") == "5A"      # C = fifth, +1 wheel
    assert camelot_for_note(8, "4A") == "4B"      # Ab = relative major
    plan = (kit_plan() + kit_plan(WAVE2_STYLES, WAVE2_ORDER)
            + kit_plan(WAVE3_STYLES, WAVE3_ORDER))
    assert len(plan) == 144, len(plan)
    assert len({k["id"] for k in plan}) == 144
    cc = Counter(k["camelot"] for k in plan)
    assert all(cc[f"{n}A"] == 9 for n in range(1, 13))
    assert all(cc[f"{n}B"] == 3 for n in range(1, 13))
    assert Counter(k["style"] for k in plan) == Counter(
        {s: KITS_PER_STYLE for s in ALL_STYLE_ORDER})
    print("camelot plan:", dict(sorted(cc.items(), key=lambda kv: (int(kv[0][:-1]), kv[0][-1]))))
    for k in plan:
        print(k["id"], k["name"], k["root_note"], k["root_hz"])
    print("SELFTEST OK")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--samples-repo", default=DEFAULT_SAMPLES)
    ap.add_argument("--analyze-only", action="store_true")
    ap.add_argument("--validate", action="store_true")
    ap.add_argument("--no-cache", action="store_true")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()
    if args.selftest:
        selftest()
    elif args.validate:
        validate(args.samples_repo)
    elif args.analyze_only:
        pool = candidates(args.samples_repo)
        print("inventory per group:", {g: len(pool[g]) for g in sorted(pool)})
        sources = load_analysis(args.samples_repo, pool, not args.no_cache)
        print("sources:", write_analysis(args.samples_repo, sources))
    else:
        build(args.samples_repo, not args.no_cache)


if __name__ == "__main__":
    main()
