# The skins: the RBR 707's finish and the resize fit

The RBR 707 lives in the skin's own finish (the light `#D8D9D3` plate
family, grain and plate edges shared with the neighbouring rows, kit bar
framed on the plate, ORG sliders skin-painted in the lane colours) —
never an egui block bolted under the rack. The Modern wears the wide
row inside the rack (448 useful units, the MIX column over the plate's
last 70); the Classic Modern wears the declared compact strip inside
the rack (the narrow 366 plate between the pattern column and the
MIX/FX columns, the same controls). The Classic keeps its original
identity (624 x 510, no 707 row at all, Elton 12/12 20:54); the Live PA
draws the literal Classic, so its 707 is the compact strip under each
rack (the Modern sampler row alone, in the same finish).

The rack fit is uniform at any window shape (one scale, the panel never
deforms) and never cuts: the standalone, the web page and the Live PA
fit with a desk margin of 8 points on every side
(`View::fit_size_margined`), so the bottom row — the 707 and its ORG
sliders — never touches the window's edge; the focus mode keeps its
larger 16-point margin. The plugin (rack and singles) keeps the host
window's exact fit (`embed::panel_area`: 16 points of desk left and
right, flush under the menu bar and at the bottom), and every fit
clamps its snapped origin inside the area, so an exact-fit height cannot
push the panel past an edge. While the status line shows, every
product's fit area ends its 22 points (`STATUS_H`) above the window's
bottom (`app::rack_areas`): the plugin's flush area shrinks by the same
strip, so the bar never covers the 707's bottom row (steps and
buttons). The matrix is proved by
`crates/orb-ui/tests/resize_matrix.rs` (small/medium/large windows,
portrait and landscape, the three skins, pixel densities 1/1.5/2, plus
a sweep of odd sizes for the exact fit).

# The community skins' sprites (assets/ui/skins)

The four skin packs the owner uploaded on 2026-12-03 (ReBirth community skins in the
`Script` skin format: one `Script.xml`/`ScriptViewCommon.xml` per machine plus PNG sprite
strips) live unpacked at `work/skins-src/{909,808,707,303}` (not in the repo) — the packs
hold the 909, the 808, a TR-707 and a TB-303 set. The strips the fork curates are copied
here, under `assets/ui/skins/<machine>/`, and slice into panel parts through the art
generator (`orb-ui-art`).

## What the pipeline does with them

- The app's SVG rasterizer (resvg) gained the `raster-images` feature: a part may embed a
  raster frame as a data URI (`<image href="data:image/png;base64,...">`).
- `orb-ui-art` slices a strip into frame parts at generation time (PNG in, one part per
  frame, re-encoded): the first of these is `knob_909s` — 65 frames of the 909 skin's
  small knob (`assets/ui/skins/909/knobS.png`, 3250x50). The frame index follows
  `behavior::knob_angle` (frame 0 at the full left, 32 up, 64 full right), the paint is
  `skin::svg.rs`'s knob branch: frames when `{part}_0` exists, body+pointer otherwise.
- The 3-M4T1C row's own FX plates (S·PCF, S·DLY) use the design `KNOB_909S`.

## The full strip inventory (what each pack offers, by its best use)

| Material | Frames | Best use |
| --- | --- | --- |
| `knobS` (all packs) | 61-65 x 32-50px | the small knobs (the S plates today) |
| `knobM`/`knobL` | 61-65 x 60-134px | the 303/808/909s' big knobs |
| `knob11steps` (808) | 11 x 72px | the instrument selector knob |
| `buttonStep` (909) | 22 x 48px | the step keys with their lights |
| `buttonStep{White,Orange,Yellow,Lightorange}` (808) | 8 x 64px | the 808's step keys |
| `buttonStep{D,L,S,U}` (303) | runs x 18-26px | the 303's small step keys |
| `buttonRed/Green/Orange A..H` | 4-6 x 28-48px | the run/bank buttons |
| `buttonStart` | 134x192 / 404x102 | START/STOP |
| `matrixDot`, `lcdDot`, `lcdLine` (707) | dots | LCD displays |
| `panelBase{Compact,Expand}` | 1600x596-940 | the machines' full plate textures |
| `panel707Base{Original,Aged}` | 1600x930 | the 707's plate, with an aged variant |
| `slider`, `sliderS`, `level` | tracks/thumbs | faders |

The whole packs are the owner's material; the curated copies in `assets/ui/skins` are the
only ones the build reads. The `Script.xml` files (317KB each) are the skins' own layout
definitions — reference material, not used by the generator.

# Selectable themes

View > Classic / Classic Modern / Modern / Grafite premium / Creme premium (`settings::Theme`,
stored as `theme`, the web page's `?skin=` takes the same names): a theme is
a layout table plus a part set drawn by the generic SVG renderer, so a new
theme is a table and parts, not renderer code. The Classic keeps its
original identity with no 707 row. There is no standalone ORB theme
(Elton, 15/12/2026): the ORB-338X fork's 303 face lives in Classic
Modern on the Classic plate (same background color) and in Modern
scaled to the wide plate keeping the Modern identity colors. Grafite premium
(proposal C, Elton 15/12/2026: brushed graphite, warm silver, lit amber)
and Creme premium (proposal D: warm ivory, bronze, contained wine) are
recolored at run time (`art::PartSet::recolored`): Grafite over the whole
Modern rack (modular rebuild included), Creme on the classic-modern table
adjusting only the two 303 rows' faces (the rest of the rack does not
change); same geometry and controls, saturated
accents kept, stored as `grafite-premium` / `creme-premium`. A fork theme reuses a
base part set with the fork's differing parts overlaid
(`art::PartSet::overlay`) when the geometry mostly matches, or embeds its
own set through `crates/orb-ui/build.rs` when it does not. The standalone
app and the web page take every theme; the plugin editor stays Modern, the
Live PA keeps the Classic racks with the Modern 707 strip, and the APK is a
WebView on the web page (`?skin=modern` forced at load, the View menu then
switches like the page). Detail: `assets/ui/README.md`, "Selectable themes".
