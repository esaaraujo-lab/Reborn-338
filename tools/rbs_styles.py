#!/usr/bin/env python3
"""Generate `assets/rbs-styles.json` from the RBS style catalog.

The catalog (`research_notes/rbs-catalogo-estilos/catalogo.json`) classifies every
`.rbs` of esaaraujo-lab/rb-songs by style (rule v2, 2026-12-06: style only from
the song's USRI title/text plus its file name; BPM assigns no style; no keyword
means `sem estilo` — see `catalogo.md` for the taxonomy). This script reduces
it to what `orb web-index` needs: one style per path in the repository, so the
deploy's `index.json` can carry the style of each song without reclassifying.

- Records moved to the Drive (`movido_para_drive`, the `uncat.com/` ones) are
  skipped: they are no longer in the repository.
- A rename inside the repository after the catalog was taken is applied from the
  renames file when it exists: the style follows the song to its new path, so a
  later regeneration does not silently lose it. The file is currently absent:
  catalog v2 (2026-12-07) already carries the renamed paths (the Black Tie
  lote 2, 25 songs renamed to `songs/Elton Matic/Black Tie - ...`, was the
  first such batch, applied under v1 and folded into v2).
- A copy inside the repository after the catalog was taken is added from the
  extra file: path to style, derived by matching the copy's bytes (SHA-256)
  against the catalogued files (the Hard Techno Schranz folder, 581 copies,
  was the first such batch; catalog v2 added the style folders, 6.346 copies,
  rebuilt from the same matching). The extra file also carries songs added to
  the repository after the catalog, classified by the same rule v2 (the 20
  Black Tie demos and 3 Elton Matic originals, 2026-12-11, were the first such
  batch): without an entry here their style is null in the index and the radio
  only reaches them under `All styles`.
- Files the catalog found to be MIDI with an `.rbs` extension keep their style
  string (`midi (não é .rbs)`): `orb web-index` reads that value and leaves them
  out of the index, so they never reach the browser's song list.
- A file the catalog does not list (added to the repository after the catalog)
  is not in this file: `orb web-index` writes its style as null.
- Rule v3 overrides (Elton, 2026-12-11: the approved radio proposal, then
  "buscar mais por estilo e catalogar completamente") live in the overrides
  file: path to style, applied after the extra file and only ever over
  `sem estilo` — an explicit style from USRI+name always wins, and this
  script refuses an override of anything else. The 2,196 entries, in
  precedence order: the `songs/Hard Techno Schranz/` folder signal (535
  songs the catalog left `sem estilo` become `hard techno`; the folder is
  declared curation), the keyword `schranz` in USRI+name (3 more, also
  `hard techno`, ordered by Elton the same day; in the v2 keyword order it
  sits with `hard techno`, after `acid`), the wider keyword vocabulary
  (progressive/uplifting -> trance, disco/funk/funky/euro -> house, chill
  -> ambient, dub -> dub techno, detroit -> detroit techno, melodic ->
  melodic techno, tribal/tekno -> techno, psy -> goa/psytrance, breaks ->
  drum & bass; whole words, camelCase split, so `euro` does not fire on
  Europe and `funk` not on Telefunken), the named style packs of
  `Battle of the Best` (AcidPack/TrancePack/dnbPack/EuroPack and
  `acid_trax`, 46), SHA-256 propagation (1,057 copies whose bytes are a
  song already styled elsewhere — the same matching the extra file was
  built with), and the mod signal (341 songs whose mod is style-specific
  in the mod catalog: Trancer, Red Stripe - Drum & Bass, TechnoBox,
  HouseMOD, Electrolyte and kin). BPM still assigns no style. What stays
  `sem estilo` after all of that is the residue with no defensible signal
  (generic USRI text, a Standard or unstyled mod, no style folder).

Usage (from the repository root):

    python3 tools/rbs_styles.py [--catalog PATH] [--out PATH] [--renames PATH]
        [--extra PATH] [--overrides PATH]

Defaults: `--catalog ../../research_notes/rbs-catalogo-estilos/catalogo.json`
`--out assets/rbs-styles.json` `--renames assets/rbs-styles-renames.json` (applied
when the file exists) `--extra assets/rbs-styles-extra.json` (merged when the file
exists) `--overrides assets/rbs-styles-overrides.json` (applied when the file
exists, only over `sem estilo`). The output is deterministic (sorted keys,
compact JSON, one trailing newline).
"""

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

MIDI_STYLE = "midi (não é .rbs)"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument(
        "--catalog",
        default="../../research_notes/rbs-catalogo-estilos/catalogo.json",
        help="the catalog JSON (default: %(default)s)",
    )
    ap.add_argument("--out", default="assets/rbs-styles.json",
                    help="the styles file to write (default: %(default)s)")
    ap.add_argument(
        "--renames",
        default="assets/rbs-styles-renames.json",
        help="old to new repository paths, applied when the file exists "
        "(default: %(default)s)",
    )
    ap.add_argument(
        "--extra",
        default="assets/rbs-styles-extra.json",
        help="extra paths to styles, merged when the file exists "
        "(default: %(default)s)",
    )
    ap.add_argument(
        "--overrides",
        default="assets/rbs-styles-overrides.json",
        help="rule v3 overrides, applied when the file exists (default: %(default)s)",
    )
    args = ap.parse_args()

    catalog = json.loads(Path(args.catalog).read_text(encoding="utf-8"))
    styles = {}
    counts: Counter[str] = Counter()
    skipped = 0
    for rec in catalog:
        if rec.get("movido_para_drive"):
            skipped += 1
            continue
        path = rec["caminho"]
        if path in styles:
            print(f"duplicate path: {path}", file=sys.stderr)
            return 1
        styles[path] = rec["estilo"]
        counts[rec["estilo"]] += 1
    renames_path = Path(args.renames)
    if renames_path.exists():
        renames = json.loads(renames_path.read_text(encoding="utf-8"))
        for old, new in sorted(renames.items()):
            if old not in styles:
                print(f"rename of an unknown path: {old}", file=sys.stderr)
                return 1
            if new in styles:
                print(f"rename onto an existing path: {new}", file=sys.stderr)
                return 1
            styles[new] = styles.pop(old)
        print(f"{len(renames)} renames applied")
    extra_path = Path(args.extra)
    if extra_path.exists():
        extra = json.loads(extra_path.read_text(encoding="utf-8"))
        for path, style in sorted(extra.items()):
            if path in styles and styles[path] != style:
                print(f"extra conflicts with the catalog: {path}", file=sys.stderr)
                return 1
            styles[path] = style
        print(f"{len(extra)} extra paths merged")
    overrides_path = Path(args.overrides)
    if overrides_path.exists():
        overrides = json.loads(overrides_path.read_text(encoding="utf-8"))
        for path, style in sorted(overrides.items()):
            if styles.get(path) != "sem estilo":
                print(f"override of a song that is not sem estilo: {path}",
                      file=sys.stderr)
                return 1
            styles[path] = style
        print(f"{len(overrides)} overrides applied")
    out = Path(args.out)
    out.write_text(
        json.dumps(styles, ensure_ascii=False, sort_keys=True,
                   separators=(",", ":")) + "\n",
        encoding="utf-8",
    )
    print(f"{len(styles)} paths -> {out} ({skipped} moved skipped)")
    for style, n in counts.most_common():
        print(f"  {style}: {n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
