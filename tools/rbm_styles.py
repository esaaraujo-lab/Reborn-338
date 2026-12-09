#!/usr/bin/env python3
"""Generate `assets/rbm-styles.json` from the mods of esaaraujo-lab/rb-mods.

The catalog classifies every `.rbm` by style, so `orb web-index` can carry
the style of each mod in `index.json` (like the songs carry theirs from
`assets/rbs-styles.json`) and the app can offer downloading mods by style
(Drum and Bass, Hardtechno, and the rest).

Style rule (adapted from the songs, Elton 06/12/2026 21:28 — the style comes
ONLY from the mod's INFO name + file name, normalized; mods have no BPM and
no USRI, so there is no BPM fallback; no keyword -> "sem estilo"):
- Known group first (origin beats the name): the 200 Elton Matic mods
  (the files the "Add Elton Matic drum mods" commits added, now at the top
  level of `mods/`) were built from hard-techno samples, so they are
  "hard techno" whatever their generated name says ("Acid Device" is a
  hardtechno kit, not an acid one). The list comes from `--elton-matic`
  (one repository path per line, `mods/<file>.rbm`).
- Then the songs' keyword rule, first match wins, on the INFO name +
  file name: hardcore/gabber/thunderdome/terror -> hardcore; jungle /
  drum'n'bass / drum & bass / dnb / breakbeat -> drum & bass; goa (with the
  songs' false-positive list) / psytrance / psychedelic -> goa/psytrance;
  trance; house; electro; ambient; minimal -> minimal techno; acid / tb-303
  / tb303 -> acid; hard techno / hardtechno / hard-techno -> hard techno;
  techno; hip-hop / hiphop / hip hop / whole-word rap -> hip-hop;
  downtempo / down tempo -> downtempo.
- No keyword and no known group -> "sem estilo" (the songs' string).

The 250 Drum and Bass mods ("DnB - Black Tie ...", merged 2026-12-09) are
already in the repository; they are "drum & bass" by the `dnb` keyword in
their INFO name + file name, so no group list is needed for them.

Usage (from the repository root):

    python3 tools/rbm_styles.py [--index PATH] [--elton-matic PATH]
        [--out PATH]

Defaults: `--index` the live `index.json` the page serves
(`https://esaaraujo-lab.github.io/Reborn-338/web/index.json`, downloaded),
`--elton-matic assets/rbm-elton-matic-mods.txt`, `--out assets/rbm-styles.json`.
The output is deterministic (sorted keys, compact JSON, one trailing
newline). A mod the index does not list is not in this file: `orb web-index`
writes its style as null.
"""

import argparse
import json
import re
import sys
import unicodedata
import urllib.request
from collections import Counter
from pathlib import Path

LIVE_INDEX = "https://esaaraujo-lab.github.io/Reborn-338/web/index.json"

# The songs' goa false positives (a word with "goa" in it that is not goa).
GOA_FALSOS = {
    "goal", "lagoa", "goat", "whoatemygoat", "whoatemygoatdig",
    "goahead", "goaway",
}


def norm(s):
    s = unicodedata.normalize("NFKD", (s or "").lower())
    return "".join(c for c in s if not unicodedata.combining(c))


def has(hay, *words):
    return any(w in hay for w in words)


def palavra(hay, word):
    """Whole word (a non-letter on both sides)."""
    return re.search(r"(?<![a-z])" + re.escape(word) + r"(?![a-z])", hay) is not None


def tem_goa(hay):
    palavras = set(re.findall(r"[a-z]+", hay))
    goa_words = [w for w in palavras if "goa" in w]
    return bool(goa_words) and not all(w in GOA_FALSOS for w in goa_words)


def classify(name, fname):
    """The style of a mod from its INFO name + file name. No known group."""
    hay = norm((name or "") + " " + (fname or ""))
    if has(hay, "hardcore", "gabber", "thunderdome", "terror"):
        return "hardcore", "palavra-chave hardcore/gabber"
    if has(hay, "jungle", "drum'n'bass", "drum & bass", "drum and bass",
           "dnb", "breakbeat"):
        return "drum & bass", "palavra-chave jungle/dnb/breakbeat"
    if tem_goa(hay) or has(hay, "psytrance", "psychedelic"):
        return "goa/psytrance", "palavra-chave goa/psytrance"
    if has(hay, "trance"):
        return "trance", "palavra-chave trance"
    if has(hay, "house"):
        return "house", "palavra-chave house"
    if has(hay, "electro"):
        return "electro", "palavra-chave electro"
    if has(hay, "ambient"):
        return "ambient", "palavra-chave ambient"
    if has(hay, "minimal"):
        return "minimal techno", "palavra-chave minimal"
    if has(hay, "acid", "tb-303", "tb303"):
        return "acid", "palavra-chave acid/303"
    if has(hay, "hard techno", "hardtechno", "hard-techno"):
        return "hard techno", "palavra-chave hard techno"
    if has(hay, "techno"):
        return "techno", "palavra-chave techno"
    if has(hay, "hip-hop", "hiphop", "hip hop") or palavra(hay, "rap"):
        return "hip-hop", "palavra-chave hip-hop/rap"
    if has(hay, "downtempo", "down tempo"):
        return "downtempo", "palavra-chave downtempo"
    return "sem estilo", "sem palavra-chave (so nome)"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--index", default=None,
                    help="index.json to read the mods from (default: the live one)")
    ap.add_argument("--elton-matic", default="assets/rbm-elton-matic-mods.txt",
                    help="one repository path per line (mods/<file>.rbm): hard techno")
    ap.add_argument("--out", default="assets/rbm-styles.json")
    args = ap.parse_args()

    if args.index:
        index = json.load(open(args.index))
    else:
        with urllib.request.urlopen(LIVE_INDEX) as r:
            index = json.load(r)
    cols = index["mod_columns"]
    i_file = cols.index("file")
    i_name = cols.index("name")
    i_rec = cols.index("recrypted")

    elton_matic = set()
    p = Path(args.elton_matic)
    if p.is_file():
        elton_matic = {l.strip() for l in p.read_text().splitlines() if l.strip()}
    else:
        print(f"{p}: no Elton Matic list, no known group", file=sys.stderr)

    out = {}
    counts = Counter()
    counts_rec = Counter()
    for row in index["mods"]:
        fname = row[i_file]
        name = row[i_name]
        path = f"mods/{fname}"
        if path in elton_matic:
            style, rule = "hard techno", "Elton Matic (origem: samples hard-techno)"
        else:
            style, rule = classify(name, fname)
        out[path] = style
        counts[style] += 1
        if row[i_rec] == 1:
            counts_rec[style] += 1
    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(
        json.dumps(out, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        + "\n"
    )
    print(f"{len(out)} mods -> {out_path}")
    for style, n in counts.most_common():
        print(f"  {style}: {n} (recrypted: {counts_rec[style]})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
