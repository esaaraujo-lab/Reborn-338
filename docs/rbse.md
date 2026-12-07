# The RBSE container: a song only the Reborn opens

Elton, 2026-12-06: the Elton Matic songs must open only in the Reborn, not in the other
OpenRB forks. The first attempt (`.rbse` as a plain RB40 file with the fork's chunks inside)
did not block anything: the upstream loader keeps unknown chunks under RB40 and plays the
song. So `.rbse` is now a different top-level catalog, not a different extension on the
same file. The evidence for the first attempt is `~/workspace/research_notes/rbse-bloqueio-upstream.md`.

## The format

An `.rbse` file is an RBS 4.2 song in a `CAT RBSE` catalog instead of `CAT RB40`:

```
CAT  + size + RBSE + HEAD GLOB USRI DEVL TRKL [fork chunks: RKIT RACK RFXD RGEN SMPL BCSH ...]
```

The chunk sequence inside is exactly the one an RB40 song holds, in the same order the
writer emits for RB40; only the catalog's four bytes change. A song converted RB40 → RBSE
is byte-identical apart from those four bytes, and converts back the same way.

## Who accepts what

| Reader | RB40 | RBSE |
| --- | --- | --- |
| Reborn (loader, `rbs::Song::parse`) | yes | yes, parsed identically |
| Upstream / other OpenRB | yes | **no**: "not an RB40 song" |
| Plain ReBirth 2.0 | yes | no (same gate: it wants RB40) |

This is a format block, not DRM: anyone can read this code and convert a song back to
RB40. It stops a casual open in another OpenRB, not a determined copy.

## The model

`crates/rbs/src/lib.rs`: `Song.container: Container` (`Rb40` | `Rbse`) is the catalog the
song was loaded from. `Song::parse` accepts both catalogs and records which one;
`Song::write` emits the recorded one, so a save never converts an RBSE song back to RB40;
`Song::write_as(container)` writes the other catalog from the same model. A new song is
RB40. The conversion goes through the model (parse, then a canonical write), never a byte
patch: `orb convert --to-rbse IN.rbs -o OUT.rbse`, which re-parses what it wrote and
requires the same song back.

## Where the container is chosen

- **Save / Save As** (`crates/orb-ui/src/menu.rs`, `save_to_inner`): the extension chooses
  the container — `.rbse` writes RBSE, any other extension writes RB40. A plain Save of an
  `.rbse` song keeps RBSE; Save As to `.rbs` is the explicit way back.
- **Export standard `.rbs`** (`crates/orb-ui/src/document.rs`, `standard_rbs`): always RB40,
  with every fork chunk stripped — a standard `.rbs` is, by definition, one another OpenRB
  opens.
- **Open / Save dialog** (`crates/orb-ui/src/browser.rs`): lists `rbs`, `rbse`, `rbsx`.
  A dropped `.rbse` opens (`crates/orb-ui/src/web.rs`).
- **`orb info`** (`crates/orb-cli/src/info.rs`): text prints `RBS 4.2 (RBSE container, Reborn
  only)`; `--json` reports `"format": "rbse"`.
- **Web index** (`crates/orb-cli/src/webindex.rs`): `orb web-index` walks `.rbs` and `.rbse`
  files; the song row's `format` is `"rbse"` for one (docs/web.md section 8).

## What is NOT converted here

The 68 songs of Elton Matic stay `.rbs` until the conversion step that follows this one
(the tool is ready; the conversion itself is a separate front, after review).
