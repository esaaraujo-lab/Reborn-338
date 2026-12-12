# Controller maps

One JSON map per MIDI controller, plus the master `index.json` the
app downloads to recognize a plugged device and fetch only its map.
New controller = new file here + regenerated index; the program
never changes.

- Format, target functions, sources/licenses, how to add a
  controller: [`docs/controllers.md`](../docs/controllers.md)
- Validate: `python3 tools/controllers/validate.py controllers`
- Regenerate the index:
  `python3 tools/controllers/build_index.py controllers`
- Convert Mixxx presets:
  `python3 tools/controllers/convert_mixxx.py <mixxx>/res/controllers controllers/maps`
- Hand-authored maps (BCD3000/BCD2000, generic templates):
  `python3 tools/controllers/make_bcd_maps.py controllers/maps`
