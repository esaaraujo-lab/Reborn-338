# Controller map library

Support for every MIDI controller on the market, old and new —
without changing the program. The maps live in the repository's
`controllers/` folder, hosted on GitHub; the app recognizes the
plugged device by its MIDI port name, downloads only that device's
map, and caches it for offline use. A new controller is a new file
plus an index entry (Elton, 11/12 21:44).

The same `controllers/` folder ships in Reborn-338 and
Open-Reborn-338. The code is `crates/orb-controllers`; this document
is the format and the integration contract.

## How the app uses it

1. On start (and on hot-plug, where the platform reports it), the
   app loads the master index — `controllers/index.json` from GitHub
   raw (`INDEX_URLS` in `orb-controllers`), cached on disk; offline
   it uses the cached index.
2. Each MIDI input port name is matched against the index
   (`identify`): the longest matching port pattern wins, so a
   specific model beats a generic family. Ties are deterministic,
   never index order: explicit `match.priority` first, then
   confidence (verified > community > unverified), then the
   smaller id. No match is not an error: the device takes the
   generic path (live notes on the focused instrument + MIDI
   Learn), exactly as an unknown keyboard does today. An unknown
   device of a known brand matches no specific map — a specific
   map's pattern must identify the model, and brand-only or
   family-only patterns ("pioneer", "dj", "mixtrack") are refused
   by validation; only the generic maps keep family patterns.
3. The matched device's map (`controllers/maps/<id>.json`) is
   downloaded — only that one — verified against the SHA-256 in the
   index, cached, and applied by `MapRuntime`: MIDI messages from
   that port become `ControllerAction`s (target function + value),
   which the standalone/Live PA routing translates into engine
   commands. LED feedback goes back through `led_message`.
4. The plugin receives MIDI from the DAW host, not from ports, so
   maps apply there only where the host passes a controller through;
   the library itself is host-independent.

Parity: standalone and Live PA share the library and the target
vocabulary. `instance` is `a`/`b`/`focused`/`both` (the standalone
has one instance, so `a` and `focused` coincide); `instrument` is
`303-1`/`303-2`/`808`/`909`/`707`/`focused`.

## The map format (version 1)

One JSON file per device. Required shape (see any file in
`controllers/maps/`):

- `format: "reborn-controller-map"`, `version: 1`
- `id` (the file name), `name`, `manufacturer`, `model`,
  `kind`: `controller` | `keyboard` | `pads` | `surface`
- `match.port_patterns`: substrings of the MIDI port name
  (case-insensitive) that identify the device — the model, never
  the brand or family alone (validation refuses those outside the
  generic maps, and one exact pattern has one owner: a variant map
  keeps its own name, the base map owns the default port name);
  optional `match.priority` (default 0) breaks recognition ties
  before confidence does — the manual-verified BCD maps carry 10;
  optional `match.usb`
  VID/PID pairs when known; optional `match.any_channel` for devices
  that send on a configurable channel (bindings are then written on
  channel 1 and matched on any channel — only safe with
  source-aware, per-port routing)
- `source`: `name`, `url`, `license`, `credit`, and `confidence` —
  `verified` (manufacturer chart/manual, official repository),
  `community` (maintained community mapping, e.g. Mixxx),
  `unverified` (a forum post; only enters after passing the schema
  and consistency validation, and stays marked until confirmed)
- `controls[]`: `id`, `label` (the printing on the hardware),
  `type` (`knob`/`fader`/`button`/`pad`/`jog`/`keys`/`encoder`),
  `midi` (`cc`/`note`/`note_range`/`pitch_bend` with channel and
  number), `behavior` (`absolute`/`relative`/`momentary`/`toggle`),
  `relative` encoding (`offset64`/`twos_complement`/`sign_magnitude`),
  `takeover: true` for soft takeover on absolute controls, optional
  `target`, optional `led` (message + on/off values), optional
  modifier layer (below)

A control with no `target` is known hardware with no Reborn function
yet: it stays available for MIDI Learn. DJ-only hardware (cue/
pre-listen, crossfader, sync button) is listed unbound — there is
no DJ mode. Two bound controls may not share one MIDI message on
the same layer; validation (`ControllerMap::validate`, mirrored by
`tools/controllers/validate.py`) refuses inconsistent maps instead
of half-applying them.

### Modifier layers (the second page)

A control may carry `"modifier": "<name>"`: it only acts while a
button with `"sets_modifier": "<name>"` is held (`momentary`) or
toggled on (`toggle`). While a layer control answers a message,
the primary-layer control on the same message stays silent — the
second page replaces the first, never double-binds. The setter
itself is consumed (it is a page key, not a performance control)
and has no target and no layer of its own. Validation refuses a
layer with no setter, an empty name, and a setter with a target.
This is additive in format v1: maps without layers read exactly as
before, and an old app reading a layered map refuses it (the
layers share MIDI messages) and falls back to the generic path —
safe, never half-applied.

### Target functions

The stable vocabulary is `FUNCTIONS` in `orb-controllers`:
`transport.play/stop/play_toggle/record/retrigger/tap_tempo`,
`tempo.master/nudge`, `shuffle`, `instance.volume/focus/load_prev/
load_next`, `instrument.focus_next/focus_prev/focus_home/
pattern_on_off/param`, `pattern.bank/select`, `voice.select`,
`mixer.master/channel/mute_focused`, `fx.data/toggle`,
`loop.toggle`, `live_notes/live_transpose_latch/macro`,
`live_bend/live_mod/live_sustain`, `jog`.
`tempo.nudge` is a performance function (a momentary tempo push
while playing live over the patterns), kept by Elton's decision
(11/12 22:22 -03: "Mantém o nudge como função de performance") —
it is not a DJ mode.
A target may carry `instance`, `instrument`, a named `param`
("cutoff", "resonance", "low", "level", "pan", ...) and an `index`
(FX data slot, pattern bank). Adding a function is compatible (old
apps leave the control to Learn); renaming one is not.

## The master index

`controllers/index.json` (`reborn-controller-index`, version 1)
lists every device: id, name, manufacturer, model, kind, port
patterns, map file, the map's SHA-256, control count and source
confidence. It is generated, never hand-edited:
`tools/controllers/build_index.py`.

## Adding a controller (no program change)

1. Get the mapping data: the manufacturer's MIDI implementation
   chart/manual, a community mapping repository (Mixxx presets are
   converted by `tools/controllers/convert_mixxx.py`), DJ TechTools,
   forums (Reddit, production/DJ forums) — credit the source, respect
   its license, convert the mapping *data* only, never copy code or
   protected text. Manual PDFs go through the conversion queue
   (`tools/pdf-to-md/convert.py`) before reading.
2. Write `controllers/maps/<manufacturer>-<model>.json` in the
   format above, with the source's confidence level. A forum map is
   `unverified` until validated and confirmed.
3. Validate: `python3 tools/controllers/validate.py controllers`
   (schema + consistency: plausible channels/numbers, no internal
   conflict).
4. Regenerate the index:
   `python3 tools/controllers/build_index.py controllers`.
5. Commit map + index. Every installed app recognizes the device on
   its next index refresh.

## Sources and licenses

- Mixxx mapping presets (`res/controllers/*.midi.xml`): mapping data
  converted by `convert_mixxx.py`; Mixxx is GPL-2.0-or-later, this
  project GPL-3.0-only; each map credits the preset and its author.
  No Mixxx JavaScript is copied or needed — script-bound controls
  whose function cannot be known from the data stay unbound.
- Ardour MIDI binding maps (`share/midi_maps/*.map`): keyboard/pad/
  surface mapping data converted by `convert_ardour.py`; Ardour is
  GPL-2.0-or-later, each map credits the .map author, `community`.
  Keyboards also get the standard keybed/pitch-bend/mod/sustain
  controls the .map does not list. Program-change, SysEx and
  system-realtime bindings have no format-v1 binding type and are
  skipped (counted in the converter report).
- open-audiovisual profiles (`packages/midi/profiles/*.json`, MIT):
  converted by `convert_openav.py` with credit; a profile control
  flagged unverified makes the whole map `unverified`, otherwise
  `community`.
- USB VID/PID pairs come from usb.ids (GPL-2.0-or-later or
  BSD-3-Clause) via the curated table in `tools/controllers/usb_ids.py`
  — exact model-name matches only, verified against the list;
  `enrich_usb.py` adds them to maps that lack them.
- Manufacturer manuals/MIDI charts: mapping data with credit,
  `verified`.
- Forums/communities: credit + `unverified`/`community` as above.
- Traktor .tsi community maps: mapping data converted by
  `convert_traktor_tsi.py` (primary layer only for now — the
  modifier-layer entries are counted and declared, not merged;
  including them through the new layer support is a named
  follow-up, since the .tsi source is not vendored). The BCD3000
  Traktor v3 variant ("Custom BCD3000 by srDomoKun 1.0", hosted at
  github.com/heritagelive/BCD3000TRAKTOR, tested on Traktor Pro 3
  and 4, no license stated) is `community` and keeps its own
  recognition name; the default BCD3000 port name stays with the
  manual-verified map.
- Generic templates (keyboard/pads) and the BCD3000/BCD2000 maps
  (manufacturer manual table) are authored in
  `tools/controllers/make_bcd_maps.py`. The BCDs are ordinary market
  controllers in the library; no personal configuration is stored.
- The ideal BCD3000 layout for the Reborn
  (`behringer-bcd3000-reborn`, Elton 11/12 22:59 -03, same
  generator): left side = instance A, right side = instance B, as
  on the Live PA screen. PLAY per side, PITCH = the instance's
  tempo, BEND = `tempo.nudge`; the EQ row is the side's focused
  instrument (HIGH `cutoff`, MID `resonance`, LOW `decay` — the
  drum/707 equivalents under the same param names), GAIN = the
  instance volume, the volume fader = the focused channel level;
  hotcues select patterns 1–3, SET LOOP loops, RELOOP retriggers,
  SEARCH loads prev/next song; SYNC/CUE — DJ print with no DJ job —
  cycle the side's focused instrument
  (303-1 → 303-2 → 808 → 909 → 707) with their LEDs declared for
  the app to light; the center FX knobs/buttons drive the focused
  instrument's FX, ACTION taps tempo, CUE SELECT focuses the
  instance; the crossfader and phones stay unbound, free for
  Learn. KEY holds the `page2` layer: the EQ row becomes the
  707/sampler row, PITCH becomes shuffle, hotcues select patterns
  4–6, RELOOP/SET LOOP step the pattern bank, SCRATCH toggles the
  transpose latch, PLAY stops, the jog selects voice/lane, and
  the FX section becomes macros. Messages are the manual table
  (`verified`); the layout is the project's own (GPL-3.0-only).
  It keeps its own recognition name ("bcd3000 reborn"); the
  default port name stays with the manual map.

## Integration point

`orb-controllers` is deliberately free of engine dependencies: it
recognizes, downloads, validates and applies maps into
`ControllerAction`s. The translation into engine commands belongs
to the app routing — standalone and Live PA share it — alongside
the source-aware MIDI input (per-port identity), MIDI Learn and
soft takeover. Until that routing lands, the library is tested
standalone (synthetic MIDI) and the built-in BCD map keeps working
as before.
