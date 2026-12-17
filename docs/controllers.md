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
`fx.toggle` alternates its unit on each press (release is silent,
state seeded from the snapshot); `pattern.select` index 0–7 selects
inside the current bank, index 8–31 is the pattern itself and
re-aims the bank.
A target may carry `instance`, `instrument`, a named `param`
("cutoff", "resonance", "low", "level", "pan", ...) and an `index`
(FX data slot, pattern bank). Adding a function is compatible (old
apps leave the control to Learn); renaming one is not.

## The master index

`controllers/index.json` (`reborn-controller-index`, version 1)
lists every device: id, name, manufacturer, model, kind, port
patterns, map file, the map's SHA-256, control count, source
confidence, and the source name, license and credit line copied
from the map (additive: an older index without them still parses,
and the dialog then says the credit/license live in the map file).
It is generated, never hand-edited:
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
  recognition name; the default BCD3000 port name lands on the
  full Reborn patch below.
- Generic templates (keyboard/pads) and the BCD3000/BCD2000 maps
  (manufacturer manual table) are authored in
  `tools/controllers/make_bcd_maps.py`. The BCDs are ordinary market
  controllers in the library; no personal configuration is stored.
- The ideal BCD3000/BCD2000 layouts for the Reborn
  (`behringer-bcd3000-reborn` / `behringer-bcd2000-reborn`, Elton
  11/12 22:59 -03, same generator; 94 controls, 93 bound, KEY is
  the page setter): left side = instance A, right side = instance B, as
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
  instance; crossfader = focused 303 env mod and phones =
  focused 303 accent (page 2: delay/reverb sends) — no DJ job.
  KEY holds the `page2` layer: the EQ row becomes the
  707/sampler row, PITCH becomes shuffle, hotcues select patterns
  4–6, RELOOP/SET LOOP step the pattern bank, SCRATCH toggles the
  transpose latch, PLAY stops, the jog selects voice/lane, and
  the FX knobs complete the focused 303 row
  (tune/env_mod/accent/waveform beside EQ decay/resonance/cutoff).
  Messages are the manual table (`verified`); the layout is the
  project's own (GPL-3.0-only). Automatic recognition lands here
  (priority 20); the 55-control manual maps stay selectable.
- **Best patch** (`tools/controllers/best_patch.py`, Elton
  16/12): keyboard/pad/surface and knob-surface maps keep curated
  bindings; converter-duplicate `fx.data` slots and unbound
  controls are filled deterministically in physical order — both
  complete 303 rows first, tempo/shuffle/master, mixer, drum
  voices, dedicated/master FX, studio; buttons/pads get
  transport/focus/patterns/toggles. DJ labels and script
  placeholders stay unbound for Learn. Library: 206 maps,
  10,468/19,553 controls bound.

## In the apps (Elton, 11/12 23:20 + 23:37)

The library is linked into standalone, Live PA and the plugin
with one vocabulary:

- **Canonical target registry** (`orb-controllers::targets`): a
  map target resolves the same way everywhere — named knobs
  (cutoff, resonance, decay, env_mod, accent, drum voices, FX
  units, dedicated racks, 707/sampler, bitcrusher, reverb) are
  reachable, not only the DJ EQ aliases. A shipped-map coverage
  test holds every bound target to resolving. The 707 has no
  filter or dedicated rack: its EQ-page cutoff/resonance sweep
  the master PCF. `fx.data` slots: 0 PCF frequency, 1 delay
  feedback, 2 distortion amount, 3 compressor ratio, 4–7 the
  focused instrument's dedicated knobs, 8 bitcrusher mix, 9
  reverb return.
- **Compiled table** (`orb-controllers::compiled`): the map
  compiles once (editor/UI thread) into a fixed table the
  MIDI/audio thread applies without allocating — modifier layers
  (page 2), scaled soft takeover: before crossing, each physical
  delta moves the software proportionally to the remaining
  ranges, so a parked 303 knob answers at once in the right
  direction, never jumps, and converges exactly at the crossing.
  Unbound controls are reported for Learn. The pickup is seeded
  from the app snapshot when a map loads/switches and refreshed
  per frame/block, so a panel edit or automation move re-arms it
  — but the software gliding toward
  the knob under the smoothing never does, however far behind a
  fast sweep it still is at a ~1.45 ms plugin block (the glide
  stays inside the hull of the values sent since engagement and
  approaches the knob; only a value outside that hull, or
  moving away with the knob still, re-arms). A scaled pickup
  claims its message (no Standard fall-through jump). Absolute values are
  smoothed ~5 ms in the shared routing
  (`orb-player::controllers`): `apply` queues, each app ticks
  with its real dt (standalone/Live PA frame, plugin block).
- **Standalone**: every open real port is recognized by name,
  the index/map download from GitHub (SHA-256 checked) on a
  worker thread and cache for offline use; unknown = generic +
  Learn. Precedence: Learn (source+channel+CC/note, armed learn
  included) > map > Standard Mapping/aliases. The MIDI window
  shows device + active map. One instance: a map's B side has
  no second rack there. Load prev/next is declared in the
  status line (no prev/next collection navigation standalone);
  studio outputs (707 knobs/bus/pattern, bitcrusher, reverb)
  apply as studio commands/effects.
- **Live PA**: recognition per source port, one compiled map
  with a routing per instance
  (`orb-player::controllers::InstanceMaps`); a two-instance
  map's A/B sides land on their instance, Learn precedence and
  pickup/smoothing as in the standalone. Load prev/next is
  declared (load from the instance catalog); macros declared.
- **Plugin (rack + singles)**: VST3 host MIDI carries no device
  identity, so recognition is manual — Options > Controladora
  lists the library, downloads/caches on the editor thread, and
  the choice (id + sha256 + embedded JSON) persists in the
  plugin state, reopening offline/on another machine.
  Precedence: the P2 Learn (channel+CC) checks before the map.
  Actions with no plugin equivalent (transport, load, macros,
  transpose latch, instance focus, B side, unbound hardware)
  are listed in the window as "sem função no plugin", never
  guessed. Studio outputs apply as studio commands. LED
  feedback is not sent (it would fight "Enviar notas"). The
  guided test/generator capture is a fixed ring: no allocation
  on the process side.
- **Scanner + generator** (Options > Controladora): scans the
  connected devices, identifies each against the index, tests a
  found map control by control (guided, tolerant of an absolute
  knob's sweep stream — repeats of an answered control are
  ignored), and — unknown device or a problem — opens the
  guided generator: move each control when asked, get a
  validated `reborn-controller-map` v1 file, saved in the
  profile/instance and exported to the cache folder for
  keeping/sharing (nothing is sent anywhere; offering it to the
  public library is the user's move). Import of an existing map
  file is in the same window.
- **The dialog itself** (item 6, 13/12): one window shared by
  standalone, Live PA and plugin (`orb-ui::controller_window`),
  with its own light cream palette in every app — the dark chrome
  made it near-black with weak text. Every text/background pair
  measures at least 4.5:1 (WCAG ratio, unit-tested). Each device
  and library entry is one full-width clickable row (48 px);
  selection is border + fill + marker, never color alone; a map
  that matches a connected device wears the badge "casou com seu
  dispositivo" and is pre-selected. Both lists carry counters
  (devices found; "X de Y mapas", naming the 40-row cap), each
  library row shows controls, confidence, credit and license,
  and the actions (use/test/generate) live once in the detail
  panel under the lists — no repeated per-row button. Double
  click on a library row uses that map. The plugin never shows
  the badge (the host hides device identity); the web build has
  no MIDI ports and says so in the window, library for reference.

Declared divergences/follow-ups: Program Change still differs
(plugin 0–31 on device channels; standalone/Live PA 32–63
pattern, 0–9 focus) — unifying changes saved behavior, so it
waits for Elton's decision. Macros have no system in any app
yet and are declared where they would act. Dedicated-FX and
studio-knob pickup cannot seed from the snapshot (the settings
are not in it), so those entries engage on first move.
