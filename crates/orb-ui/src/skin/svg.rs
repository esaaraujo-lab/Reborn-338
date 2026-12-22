//! The generic SVG skin (task-266, docs/ui_spec.md section 22): one layout table and one part
//! set, drawn by this renderer. The modern panel ([`modern`]) is `assets/ui/layout.tsv` and the
//! embedded `assets/ui`: the sampler's row in the 707's look, the 909's row in the 909's and the
//! two 303 rows in the 303's, all at once (the skins unification); the 808's row stays the
//! modern row's. The classic panel ([`classic`]) is `assets/ui/classic.tsv` and the
//! `assets/ui-classic` parts (the upstream OpenRB-338's modern panel, Reborn-branded, no
//! sampler row and no horizontal effects strip).
//! Another SVG theme is another table and part set, no code.
//!
//! The renderer knows no part by name: every part it draws is named by the table (a row's
//! part, its parameters) or composed from a row's part by the naming rules of the part set
//! (assets/ui/README.md):
//! - a state part is the row's part's family (its name up to the last `_`) and the state:
//!   `on`/`off`, `rest`/`pressed`, `lit`, a value `0`, `1`, ...; a row's `on=` and `off=` name its
//!   parts outright (`-` for none); a held key shows `<family><on|off>_pressed` when the set has
//!   it;
//! - a meter's state 0..=10 is mapped through its `map=` to the part's number;
//! - a knob is `<part>_body` and `<part>_pointer`, turned about the rectangle's center;
//! - a fader is the row's part (the track) and `<family>handle`, the handle part's size;
//! - a display's part is `<prefix>0..9,<blank>`: a digit is `<prefix><d>`, its cell the size of
//!   `<prefix>0`;
//! - the wordmark (`logo`) animates when the set has its pieces (`logo_anim`).
//!
//! The colors the renderer draws itself (the mod window's name) are the table's too.

use std::sync::{Arc, OnceLock};

use egui::{Color32, Image, Ui, Vec2, pos2};

use super::{Ctl, Frame, Layout, Skin, table};
use crate::app::{View, centered_in, paint_part_in};
use crate::art::PartSet;
use crate::behavior;
use crate::model::{Look, Panel, meter_state};

/// An SVG skin: its table's rows by drawing layer, its layout and its part set.
pub struct SvgSkin {
    layout: Layout,
    parts: Arc<PartSet>,
    /// The backgrounds and the wordmark, in the table's order.
    under: Vec<Ctl>,
    /// The rows' focus bars.
    focus: Vec<Ctl>,
    /// The static art over the controls.
    over: Vec<Ctl>,
    /// The drum machines' selection marks.
    marks: Vec<Ctl>,
    /// The kit strip's plate color: follows the wood border tone
    /// (Elton 15/12 23:52).
    strip_color: Color32,
}

impl SvgSkin {
    /// The skin of the layout table `table` (the text of a `layout.tsv`) drawn with `parts`.
    pub fn new(table: &str, parts: Arc<PartSet>) -> Result<Self, String> {
        Self::from_rows(table::parse(table)?, parts)
    }

    /// The skin of the layout `rows` (parsed, or built at run time by the modular rack's
    /// layout), drawn with `parts`.
    pub fn from_rows(rows: Vec<Ctl>, parts: Arc<PartSet>) -> Result<Self, String> {
        let of = |kinds: &[&str]| -> Vec<Ctl> {
            rows.iter()
                .filter(|r| kinds.contains(&r.kind.as_str()))
                .cloned()
                .collect()
        };
        Ok(Self {
            layout: Layout::from_rows(&rows)?,
            parts,
            under: of(&["bg", "logo", "kitstrip", "plateext"]),
            focus: of(&["focus"]),
            over: of(&["fg"]),
            marks: of(&["mark"]),
            // the wood strip even at the default finish: base skins
            // (Modern/Grafite/Creme) never pass finish_skin, and the
            // strip came out graphite on the APK (Elton 16/12 08:39)
            strip_color: wood_strip_color(crate::settings::WoodBorder::Original),
        })
    }

    /// The part set.
    pub fn parts(&self) -> &PartSet {
        &self.parts
    }

    /// The skin of only the row `row` (None: no such row): the focus mode's one module
    /// alone — the row's sections of the layout and of every layer, rebased to their
    /// bounding box (the pattern bars and the row's focus area widen rows 0..=3 to
    /// 510, the sampler's mixer to 592), the logo left out. The row's focus area
    /// keeps the row's own index, so the controller's row focus stays the row.
    pub fn focused_skin(&self, row: usize) -> Option<Arc<SvgSkin>> {
        let keep = |c: &Ctl| super::row_of_section(&c.section) == Some(row);
        let all = self
            .layout
            .controls
            .iter()
            .chain(&self.layout.strips)
            .chain(&self.layout.selects)
            .chain(&self.layout.rows)
            .chain(&self.under)
            .chain(&self.focus)
            .chain(&self.over)
            .chain(&self.marks)
            .filter(|c| keep(c));
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut any = false;
        for c in all {
            any = true;
            min_x = min_x.min(c.x);
            min_y = min_y.min(c.y);
            max_x = max_x.max(c.x + c.w);
            max_y = max_y.max(c.y + c.h);
        }
        if !any {
            return None;
        }
        let origin = pos2(min_x, min_y);
        let size = Vec2::new(max_x - min_x, max_y - min_y);
        let rebase = |rows: &[Ctl]| -> Vec<Ctl> {
            rows.iter()
                .filter(|c| keep(c))
                .map(|c| {
                    let mut c = c.clone();
                    c.x -= origin.x;
                    c.y -= origin.y;
                    c
                })
                .collect()
        };
        Some(Arc::new(Self {
            layout: Layout {
                size,
                controls: rebase(&self.layout.controls),
                strips: rebase(&self.layout.strips),
                selects: rebase(&self.layout.selects),
                rows: rebase(&self.layout.rows),
                logo: None,
            },
            parts: self.parts.clone(),
            under: rebase(&self.under),
            focus: rebase(&self.focus),
            over: rebase(&self.over),
            marks: rebase(&self.marks),
            strip_color: self.strip_color,
        }))
    }
    /// The single-machine plugin's skin of row `row`: the focused row with the
    /// compact transport strip above it. The strip is the plugin transport's
    /// plate (`bg_transport_plugin`, 592 x 50: Shuffle, Tempo, Play/Stop well,
    /// Bar, the mode selector and the Sync/MIDI LEDs engraved on it) and only
    /// its live controls (`transport.shuffle`, `transport.tempo`,
    /// `transport.play`, `transport.stop`) — no rack leftovers (mode switch,
    /// rewind/ff/record, loop and the arrows stay out, as in the rack plugin).
    /// The row shifts down by the plate plus a 2-point gap: 592 x 167.
    pub fn single_skin(&self, row: usize) -> Option<Arc<SvgSkin>> {
        let focused = self.focused_skin(row)?;
        const STRIP_H: f32 = 52.0;
        // the transport plate and its live controls, rebased from the rack's
        // transport x (16) to the strip's own origin
        let live = [
            "transport.shuffle",
            "transport.tempo",
            "transport.play",
            "transport.stop",
        ];
        let mut controls: Vec<Ctl> = self
            .layout
            .controls
            .iter()
            .filter(|c| live.contains(&c.id.as_str()))
            .map(|c| {
                let mut c = c.clone();
                c.x -= 16.0;
                c
            })
            .collect();
        if controls.len() != live.len() {
            return None;
        }
        let mut under: Vec<Ctl> = self
            .under
            .iter()
            .filter(|c| c.id == "transport.bg")
            .map(|c| {
                let mut c = c.clone();
                c.x = 0.0;
                c.y = 0.0;
                c
            })
            .collect();
        if under.len() != 1 {
            return None;
        }
        let shift = |rows: &[Ctl]| -> Vec<Ctl> {
            rows.iter()
                .map(|c| {
                    let mut c = c.clone();
                    c.y += STRIP_H;
                    c
                })
                .collect()
        };
        controls.extend(shift(&focused.layout.controls));
        under.extend(shift(&focused.under));
        Some(Arc::new(Self {
            layout: Layout {
                size: Vec2::new(focused.layout.size.x, focused.layout.size.y + STRIP_H),
                controls,
                strips: shift(&focused.layout.strips),
                selects: shift(&focused.layout.selects),
                rows: shift(&focused.layout.rows),
                logo: None,
            },
            parts: self.parts.clone(),
            under,
            focus: shift(&focused.focus),
            over: shift(&focused.over),
            marks: shift(&focused.marks),
            strip_color: self.strip_color,
        }))
    }

    /// The part this skin draws for a control in its current state (`pressed`: the mouse or a
    /// computer key holds it; `now` the time in seconds). Not for knobs, faders and displays,
    /// which are composed (their row's part is returned).
    pub fn part_name(&self, panel: &Panel, c: &Ctl, pressed: bool, now: f64) -> String {
        let fam = c.family();
        match panel.look(c, now) {
            Look::Plain => c.part.clone(),
            Look::OnOff(on) => {
                let key = if on { "on" } else { "off" };
                if let Some(p) = c.param(key) {
                    return p.to_string();
                }
                let base = format!("{fam}{key}");
                // a routing key shows pressed while held, its lamp alone shows the state
                let held = format!("{base}_pressed");
                if pressed && self.parts.part(&held).is_some() {
                    held
                } else {
                    base
                }
            }
            Look::Push => format!("{fam}{}", if pressed { "pressed" } else { "rest" }),
            Look::Lit => {
                let lit = format!("{fam}lit");
                if self.parts.part(&lit).is_some() {
                    lit
                } else {
                    // no lit variant of this family: the on state is the lamp (the
                    // classic skin's Lit is its variant 1, the on part)
                    c.param("on").map_or(lit, |p| p.to_string())
                }
            }
            Look::Value(v) => match c.kind.as_str() {
                // The LFO mode button: the mode's state, sync then shape.
                "lfomode" => format!("lfo_mode_{}{}", v >> 1, v & 1),
                // A step LED: off, on, playing, or the edit step.
                "stepled" => format!("stepled_{}", ["off", "on", "play", "sel"][v as usize]),
                _ => format!("{fam}{v}"),
            },
            Look::Meter(byte) => {
                let state = meter_state(byte);
                let v = c
                    .params
                    .nums("map")
                    .and_then(|m| m.get(state as usize).copied())
                    .map_or(state, |v| v as u8);
                format!("{fam}{v}")
            }
        }
    }

    /// The part `name` (`-`: none) at `(x, y, w, h)` in skin units.
    fn paint_part(&self, ui: &Ui, name: &str, view: &View, (x, y, w, h): (f32, f32, f32, f32)) {
        if name != "-" {
            paint_part_in(
                ui,
                &self.parts,
                name,
                view.rect(x, y, w, h),
                None,
                Color32::WHITE,
            );
        }
    }

    fn paint_row(&self, ui: &Ui, name: &str, view: &View, c: &Ctl) {
        self.paint_part(ui, name, view, (c.x, c.y, c.w, c.h));
    }

    /// A control (not a step key): its parts in its state.
    fn paint_control(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl, pressed: bool) {
        match c.kind.as_str() {
            "area" | "steps" => {}
            "modview" => {
                self.paint_row(ui, &c.part, view, c);
                self.paint_mod_view(ui, view, f, c);
            }
            // A knob and the 303's LFO knobs: the same body and pointer, turned by
            // the value (the LFO knobs' parts are `knob_lfo_body`/`knob_lfo_pointer`).
            "knob" | "lfoknob" => {
                let p = f.panel.knob(&c.id);
                // The sprite knobs (the community 909 skin's, `knob_909s`) carry their
                // pointer in the 65 frames: the index follows knob_angle, no body/turn.
                if self.parts.part(&format!("{}_0", c.part)).is_some() {
                    let k = ((behavior::knob_angle(p) + 135.0) / 270.0 * 64.0)
                        .round()
                        .clamp(0.0, 64.0) as usize;
                    self.paint_row(ui, &format!("{}_{}", c.part, k), view, c);
                } else {
                    self.paint_row(ui, &format!("{}_body", c.part), view, c);
                    let angle = behavior::knob_angle(p).to_radians();
                    let rect = view.rect(c.x, c.y, c.w, c.h);
                    let pointer = format!("{}_pointer", c.part);
                    let pivot = Vec2::splat(0.5);
                    paint_part_in(
                        ui,
                        &self.parts,
                        &pointer,
                        rect,
                        Some((angle, pivot)),
                        Color32::WHITE,
                    );
                }
            }
            "fader" => {
                self.paint_row(ui, &c.part, view, c);
                let handle = format!("{}handle", c.family());
                let top = behavior::fader_handle_top(f.panel.fader(&c.id), &c.fader());
                if let Some(h) = self.parts.part(&handle) {
                    self.paint_part(ui, &handle, view, (c.x, c.y + top, h.w, h.h));
                }
            }
            "display" => self.paint_display(ui, view, c, f.panel.display(&c.id)),
            "lcd" => self.paint_lcd(ui, view, f, c),
            "slider" => self.paint_slider(ui, view, f, c),
            _ => {
                let name = self.part_name(f.panel, c, pressed, f.now);
                // a dark bezel behind the FX power LED: on the light
                // Classic Modern/Modern plates the lit green washed
                // out and read as off (Elton 15/12 23:53)
                if c.part.starts_with("power_fx") {
                    let r = view.rect(c.x, c.y, c.w, c.h);
                    ui.painter().circle_filled(
                        r.center(),
                        r.width().min(r.height()) * 0.52,
                        Color32::from_rgb(0x14, 0x18, 0x1b),
                    );
                }
                self.paint_row(ui, &name, view, c);
            }
        }
    }

    /// The Pattern/Mixer plate extension (Elton 15/12 23:47): the
    /// columns beside the kit strip extend up through its band as
    /// plain breathing plate, so the strip spans only the machine's
    /// own plate and no art stretches (labels stay aligned).
    fn paint_plate_ext(&self, ui: &mut Ui, view: &View, c: &Ctl, extended: bool) {
        let r = view.rect(c.x, c.y, c.w, c.h);
        // the menu variant (Elton 16/12 00:59): the wood strip
        // extends over Pattern/Mixer, texts and kit selector stay
        // under the machine; it follows the wood border tone
        if extended {
            self.paint_border_wood(ui, r);
            return;
        }
        // default: the extension is the column's own plate art
        // continued up through the strip band, clipped to the band —
        // same texture and tonality, following theme/finish color
        // changes, no invented tone (Elton 16/12 00:50-00:56)
        if let Some(bg) = self
            .under
            .iter()
            .find(|b| b.kind == "bg" && b.section == c.section && b.part != "-")
        {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            child.set_clip_rect(r);
            self.paint_part(&child, &bg.part.clone(), view, (bg.x, c.y, bg.w, bg.h));
            return;
        }
        let color = c
            .param("color")
            .and_then(hex_color)
            .unwrap_or(Color32::from_rgb(0x3a, 0x3f, 0x3d));
        let painter = ui.painter().with_clip_rect(r);
        painter.rect_filled(r, 2.0 * view.scale, color);
        painter.rect_stroke(
            r,
            2.0 * view.scale,
            egui::Stroke::new(view.scale.max(0.5), Color32::from_rgb(0x1a, 0x1a, 0x1a)),
            egui::StrokeKind::Inside,
        );
    }

    /// The rack border's own wood part (the cheek the table draws
    /// at the rack's edge), so the kit strip is the SAME wood as
    /// the border — never a new/invented grain (Elton 16/12 20:40).
    fn border_wood_part(&self) -> Option<String> {
        if let Some(r) = self
            .under
            .iter()
            .find(|r| r.kind == "bg" && r.part.starts_with("wood_"))
        {
            return Some(r.part.clone());
        }
        // focus/single skins drop the cheeks from `under`; the part
        // set still carries the border art
        ["wood_left", "wood_left_1", "wood"]
            .iter()
            .find(|n| self.parts.part(n).is_some())
            .map(|n| n.to_string())
    }

    /// Paint `r` with the border wood itself: the cheek part turned
    /// 90 degrees, so its grain runs along the strip and its tone,
    /// finish and wood choice follow the border exactly.
    fn paint_border_wood(&self, ui: &mut Ui, r: egui::Rect) {
        if let Some(name) = self.border_wood_part() {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            child.set_clip_rect(r);
            let turned =
                egui::Rect::from_center_size(r.center(), egui::vec2(r.height(), r.width()));
            paint_part_in(
                &child,
                &self.parts,
                &name,
                turned,
                Some((-std::f32::consts::FRAC_PI_2, Vec2::splat(0.5))),
                Color32::WHITE,
            );
            return;
        }
        ui.painter()
            .with_clip_rect(r)
            .rect_filled(r, 0.0, self.strip_color);
    }

    /// A drum row's own kit strip (Elton 15/12): aligned to the
    /// machine's plate (23:47), labeled at its left, so the selector
    /// covers no knob or label of the skin.
    fn paint_kit_strip(&self, ui: &mut Ui, view: &View, c: &Ctl) {
        let r = view.rect(c.x, c.y, c.w, c.h);
        let painter = ui.painter().with_clip_rect(r);
        self.paint_border_wood(ui, r);
        painter.rect_stroke(
            r,
            2.0 * view.scale,
            egui::Stroke::new(view.scale.max(0.5), Color32::from_rgb(0x1a, 0x1a, 0x1a)),
            egui::StrokeKind::Inside,
        );
        let label = match c.section.as_str() {
            s if s.starts_with("tr808") => "KIT 808",
            s if s.starts_with("tr909") => "KIT 909",
            _ => "KIT",
        };
        // laser-engraved silkscreen on the wood strip (Elton, 16/12
        // 01:13): uppercase cursive (italic serif) letters burnt into
        // the wood, a light lip below the cut; on the dark ebony
        // strip the cut reads light instead
        ensure_engraved_font(ui.ctx());
        let dark_wood = {
            let c = self.strip_color;
            0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * (c.b() as f32) < 90.0
        };
        let (cut, lip) = if dark_wood {
            (
                Color32::from_rgb(0xd8, 0xb8, 0x8a),
                Color32::from_rgb(0x10, 0x0a, 0x06),
            )
        } else {
            (
                Color32::from_rgb(0x2e, 0x1c, 0x0e),
                Color32::from_rgba_unmultiplied(0xf5, 0xe2, 0xc4, 0x99),
            )
        };
        let font = egui::FontId::new(
            10.5 * view.scale,
            egui::FontFamily::Name("kit-engraved".into()),
        );
        let galley = painter.layout(label.to_string(), font, cut, f32::INFINITY);
        let pos = egui::pos2(
            r.left() + 8.0 * view.scale,
            r.center().y - galley.size().y / 2.0,
        );
        let lip_galley = painter.layout(
            label.to_string(),
            egui::FontId::new(
                10.5 * view.scale,
                egui::FontFamily::Name("kit-engraved".into()),
            ),
            lip,
            f32::INFINITY,
        );
        painter.galley(
            pos + egui::vec2(0.0, 0.7 * view.scale),
            lip_galley,
            Color32::WHITE,
        );
        painter.galley(pos, galley, Color32::WHITE);
    }

    /// The 707 kit bar's LCD: dynamic text (kit, pattern, bank, sample)
    /// on the dark LCD the background art frames. Green on near-black,
    /// like the approved mockup; contrast measured in the design skill.
    fn paint_lcd(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        let panel = f.panel;
        let text = match c.name() {
            "kit_name" => match c.section.as_str() {
                s if s.starts_with("tr808") => {
                    let mut name = panel.drum_kit[0].clone();
                    if panel.drum_kit_loading[0] {
                        name.push_str(" …");
                    }
                    name
                }
                s if s.starts_with("tr909") => {
                    let mut name = panel.drum_kit[1].clone();
                    if panel.drum_kit_loading[1] {
                        name.push_str(" …");
                    }
                    name
                }
                _ => panel.sampler_kit_name().to_string(),
            },
            "ptn_name" => format!("Pattern {}", panel.sampler_pattern + 1),
            "bank_name" => format!("Banco {}", (b'A' + panel.sampler_bank.min(3)) as char),
            "sample_name" => {
                let lane = [
                    "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
                ][panel.sampler_inst.min(11)];
                let name = panel.sampler_sample_name();
                if name.is_empty() {
                    format!("{lane} · —")
                } else {
                    format!("{lane} · {name}")
                }
            }
            _ => String::new(),
        };
        let r = view.rect(c.x, c.y, c.w, c.h);
        let painter = ui.painter().with_clip_rect(r);
        painter.rect_filled(r, 2.0 * view.scale, Color32::from_rgb(0x20, 0x24, 0x1f));
        // one line, shrunk to fit the LCD (the narrow classic kit bar)
        let mut size = c.params.num("font").unwrap_or(8.0) * view.scale;
        let galley = loop {
            let g = painter.layout(
                text.clone(),
                egui::FontId::monospace(size),
                Color32::from_rgb(0xb8, 0xe6, 0xa0),
                f32::INFINITY,
            );
            if g.size().x <= r.width() - 6.0 * view.scale || size <= 4.0 * view.scale {
                break g;
            }
            size *= 0.9;
        };
        let pos = egui::pos2(
            r.left() + 4.0 * view.scale,
            r.center().y - galley.size().y / 2.0,
        );
        painter.galley(pos, galley, Color32::WHITE);
    }

    /// An ORG level slider: the track the background art frames, the
    /// handle in the lane family's color (`ink=`), value from the knob
    /// byte the slider shares with the old level knob (same id).
    fn paint_slider(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        let r = view.rect(c.x, c.y, c.w, c.h);
        let painter = ui.painter();
        painter.rect_filled(r, 3.0 * view.scale, Color32::from_rgb(0xb9, 0xba, 0xb2));
        painter.rect_stroke(
            r,
            3.0 * view.scale,
            egui::Stroke::new(view.scale.max(0.5), Color32::from_rgb(0x8a, 0x8d, 0x84)),
            egui::StrokeKind::Inside,
        );
        let v = (f.panel.knob(&c.id) as f32 / 1000.0).clamp(0.0, 1.0);
        let ink = c
            .param("ink")
            .and_then(hex_color)
            .unwrap_or(Color32::from_rgb(0xe8, 0x64, 0x1e));
        let hh = 7.0 * view.scale;
        let y = r.bottom() - hh - v * (r.height() - hh);
        let handle = egui::Rect::from_min_size(
            egui::pos2(r.left() - 2.0 * view.scale, y),
            egui::vec2(r.width() + 4.0 * view.scale, hh),
        );
        painter.rect_filled(handle, 2.0 * view.scale, ink);
        painter.rect_stroke(
            handle,
            2.0 * view.scale,
            egui::Stroke::new(view.scale.max(0.5), Color32::from_rgb(0x33, 0x33, 0x33)),
            egui::StrokeKind::Inside,
        );
    }

    /// The kit list overlay: the catalog (embedded, the GitHub library,
    /// "User") over the kit bar, the current kit highlighted, scrolled
    /// to the panel's first visible row. Geometry shared with the
    /// controllers' hit test ([`kit_list_window`]).
    fn paint_kit_list(&self, ui: &Ui, view: &View, f: &Frame) {
        // the 808/909 kit list (Elton, 14/12) shares the 707's overlay
        if let Some(machine) = f.panel.drum_kit_list {
            let catalog =
                crate::drum_kits::catalog_with(&[&f.panel.drum_kit[0], &f.panel.drum_kit[1]]);
            let rows: Vec<(&str, &str)> = catalog
                .iter()
                .map(|e| (e.name.as_str(), e.label.as_str()))
                .collect();
            self.paint_kit_rows(
                ui,
                view,
                &rows,
                &f.panel.drum_kit[machine],
                ["tr808.kit_name", "tr909.kit_name"][machine],
                f.panel.drum_kit_list_scroll,
            );
            return;
        }
        if !f.panel.sampler_kit_list {
            return;
        }
        let catalog = crate::kit_library::catalog();
        let rows: Vec<(&str, &str)> = catalog
            .iter()
            .map(|e| (e.name.as_str(), e.label.as_str()))
            .collect();
        self.paint_kit_rows(
            ui,
            view,
            &rows,
            f.panel.sampler_kit_name(),
            "ondamoler.kit_name",
            f.panel.sampler_kit_list_scroll,
        );
    }

    fn paint_kit_rows(
        &self,
        ui: &Ui,
        view: &View,
        catalog: &[(&str, &str)],
        current_name: &str,
        anchor: &str,
        scroll: usize,
    ) {
        let Some((x, y, w, item_h, first, visible)) =
            kit_list_window_at(&self.layout, catalog.len(), scroll, anchor)
        else {
            return;
        };
        let painter = ui.painter();
        // the overlay's plate, so rows read over whatever they cover
        let plate = view.rect(x, y, w, item_h * visible as f32);
        painter.rect_filled(plate, 3.0 * view.scale, Color32::from_rgb(0xdf, 0xe0, 0xdb));
        for (row, entry) in catalog.iter().skip(first).take(visible).enumerate() {
            let r = view.rect(x, y + item_h * row as f32, w, item_h);
            let current = current_name == entry.0;
            if current {
                painter.rect_filled(r, 2.0 * view.scale, Color32::from_rgb(0x1a, 0x1a, 0x1a));
            }
            painter.rect_stroke(
                r,
                2.0 * view.scale,
                egui::Stroke::new(view.scale.max(0.5), Color32::from_rgb(0x8a, 0x8d, 0x84)),
                egui::StrokeKind::Inside,
            );
            let galley = painter.layout(
                entry.1.to_string(),
                egui::FontId::proportional(9.0 * view.scale),
                if current {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(0x1a, 0x1a, 0x1a)
                },
                r.width() - 14.0 * view.scale,
            );
            painter.with_clip_rect(r).galley(
                egui::pos2(
                    r.left() + 6.0 * view.scale,
                    r.center().y - galley.size().y / 2.0,
                ),
                galley,
                Color32::WHITE,
            );
        }
        // the scrollbar, when the catalog is longer than the window
        if catalog.len() > visible {
            let track = view.rect(x + w - 5.0, y + 2.0, 3.0, item_h * visible as f32 - 4.0);
            painter.rect_filled(track, 1.5 * view.scale, Color32::from_rgb(0xb9, 0xba, 0xb2));
            let thumb_h =
                (track.height() * visible as f32 / catalog.len() as f32).max(10.0 * view.scale);
            let travel = track.height() - thumb_h;
            let thumb_y =
                track.top() + travel * first as f32 / (catalog.len() - visible).max(1) as f32;
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(track.left(), thumb_y),
                    egui::vec2(track.width(), thumb_h),
                ),
                1.5 * view.scale,
                Color32::from_rgb(0x55, 0x58, 0x52),
            );
        }
    }

    /// A seven-segment display: `n` cells, the width over a digit part's, centered.
    fn paint_display(&self, ui: &Ui, view: &View, c: &Ctl, value: Option<i32>) {
        let mut spec = c.part.split(',');
        let prefix = spec.next().unwrap_or("").trim_end_matches("0..9");
        let blank = spec.next().unwrap_or("-");
        let Some(cell) = self.parts.part(&format!("{prefix}0")) else {
            return;
        };
        let n = (c.w / cell.w) as usize;
        let x0 = c.x + (c.w - cell.w * n as f32) / 2.0;
        for (i, d) in behavior::digit_frames(value, n).into_iter().enumerate() {
            let name = d.map_or(blank.to_string(), |d| format!("{prefix}{d}"));
            let x = x0 + cell.w * i as f32;
            self.paint_part(ui, &name, view, (x, c.y, cell.w, cell.h));
        }
    }

    /// The 808's mod window: the kit's splash picture in `picture` (x y w h in the window)
    /// under the `glass` part, the kit's name in `name` in the `font` size and `ink` color.
    fn paint_mod_view(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        if let Some([px, py, pw, ph]) = c.params.nums("picture").as_deref().and_then(rect4) {
            let r = view.rect(c.x + px, c.y + py, pw, ph);
            if let Some(tex) = f.splash {
                Image::new((tex.id(), r.size())).paint_at(ui, r);
            }
            if let Some(glass) = c.param("glass") {
                self.paint_part(ui, glass, view, (c.x + px, c.y + py, pw, ph));
            }
        }
        if let Some([nx, ny, nw, nh]) = c.params.nums("name").as_deref().and_then(rect4) {
            let r = view.rect(c.x + nx, c.y + ny, nw, nh);
            let size = c.params.num("font").unwrap_or(nh / 3.0);
            let ink = c.param("ink").and_then(hex_color).unwrap_or(Color32::WHITE);
            let galley = ui.painter().layout(
                f.mod_name.to_string(),
                egui::FontId::proportional(size * view.scale),
                ink,
                r.width(),
            );
            let pos = centered_in(r, galley.size());
            ui.painter()
                .with_clip_rect(r)
                .galley(pos, galley, Color32::WHITE);
        }
    }

    /// A selection mark in its state: its part when its instrument is selected, `lit=` when
    /// its voice is lit, `litsel=` when both (`-` or none: nothing).
    fn paint_mark(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        let slot = c.params.num("slot").unwrap_or(0.0) as usize;
        let upper = c.param("upper") == Some("1");
        let m = super::mark(f.panel, f.lit, &c.section, upper, slot);
        let name = match (m.selected, m.lit) {
            (true, false) => Some(c.part.as_str()),
            (false, true) => c.param("lit"),
            (true, true) => c.param("litsel"),
            (false, false) => None,
        };
        if let Some(name) = name {
            self.paint_row(ui, name, view, c);
        }
    }
}

/// Four numbers as an array.
fn rect4(v: &[f32]) -> Option<[f32; 4]> {
    v.try_into().ok()
}

/// A color `rrggbb` (an optional `#`).
fn hex_color(s: &str) -> Option<Color32> {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

impl Skin for SvgSkin {
    fn layout(&self) -> &Layout {
        &self.layout
    }

    fn focused(&self, row: usize) -> Option<Arc<dyn Skin>> {
        self.focused_skin(row).map(|s| {
            let s: Arc<dyn Skin> = s;
            s
        })
    }

    fn single(&self, row: usize) -> Option<Arc<dyn Skin>> {
        self.single_skin(row).map(|s| {
            let s: Arc<dyn Skin> = s;
            s
        })
    }

    /// The crossfade's overlay: the whole skin painted with the fade's alpha (egui's
    /// opacity, restored after the paint).
    fn paint_over(&self, ui: &mut Ui, view: &View, frame: &Frame, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if alpha >= 1.0 {
            self.paint(ui, view, frame);
            return;
        }
        let old = ui.opacity();
        ui.set_opacity(alpha);
        self.paint(ui, view, frame);
        ui.set_opacity(old);
    }

    /// The layers: the backgrounds and the wordmark, the focus bars, the controls (each in its
    /// state), the static art over them, the step keys and the selection marks.
    fn paint(&self, ui: &mut Ui, view: &View, f: &Frame) {
        for r in &self.under {
            if r.kind == "kitstrip" {
                self.paint_kit_strip(ui, view, r);
                continue;
            }
            if r.kind == "plateext" {
                self.paint_plate_ext(ui, view, r, f.kit_strip_extended);
                continue;
            }
            if r.kind == "logo" {
                let rect = view.rect(r.x, r.y, r.w, r.h);
                crate::logo_anim::paint_logo_in(ui, &self.parts, &r.part, rect, f.logo_t);
                continue;
            }
            // a FLIP face's own background row never paints: the machine's row
            // draws its background, swapped to the FLIP face while FLIP is on
            if r.section == "tr808f" || r.section == "tr909f" {
                continue;
            }
            // the plugin's variant (its own transport background, task-201)
            let name: &str = r.param("plugin").filter(|_| f.plugin).unwrap_or(&r.part);
            // a drum machine's FLIP face, when it is on (the classic skin has no
            // FLIP part, so a missing swap keeps the machine's own background)
            let swapped = f.panel.background(name);
            let name = if self.parts.part(swapped).is_some() {
                swapped
            } else {
                name
            };
            self.paint_row(ui, name, view, r);
        }
        for r in &self.focus {
            let on = r.row() == Some(f.panel.focus);
            let name = r.param("on").filter(|_| on).unwrap_or(&r.part);
            self.paint_row(ui, name, view, r);
        }
        let controls = &self.layout.controls;
        for (i, c) in controls.iter().enumerate() {
            if !(f.hidden)(c) {
                let pressed = f.pressed.get(i).copied().unwrap_or(false);
                self.paint_control(ui, view, f, c, pressed);
            }
        }
        for r in &self.over {
            self.paint_row(ui, &r.part, view, r);
        }
        for c in controls.iter().filter(|c| c.kind == "steps") {
            if !(f.hidden)(c) {
                let name = self.part_name(f.panel, c, false, 0.0);
                self.paint_row(ui, &name, view, c);
            }
        }
        for m in &self.marks {
            self.paint_mark(ui, view, f, m);
        }
        self.paint_kit_list(ui, view, f);
    }
}

/// The kit list overlay's window in skin units: (x, y, w, item height,
/// first visible row, visible rows), anchored on the kit name LCD —
/// below it when the panel has room, above it when it has not (the
/// Modern 707 row sits low), at most 14 rows, wide enough for a kit's
/// name, Camelot code, style and root. None when the layout has no kit
/// bar (the Classic). Paint and hit test share this geometry.
pub fn kit_list_window(
    layout: &Layout,
    total: usize,
    scroll: usize,
) -> Option<(f32, f32, f32, f32, usize, usize)> {
    kit_list_window_at(layout, total, scroll, "ondamoler.kit_name")
}

/// [`kit_list_window`] anchored on another kit bar's LCD (the 808's
/// or the 909's, Elton 14/12).
pub fn kit_list_window_at(
    layout: &Layout,
    total: usize,
    scroll: usize,
    anchor: &str,
) -> Option<(f32, f32, f32, f32, usize, usize)> {
    let lcd = layout.controls.iter().find(|c| c.id == anchor)?;
    let item_h = 16.0;
    let w = (lcd.w + 150.0).min((layout.size.x - 8.0).max(lcd.w + 28.0));
    let x = (lcd.x - 14.0).clamp(4.0, (layout.size.x - w - 4.0).max(4.0));
    let want = total.min(14);
    let below = ((layout.size.y - (lcd.y + lcd.h + 2.0)) / item_h).floor();
    let above = ((lcd.y - 2.0) / item_h).floor();
    let (visible, y) = if below >= want as f32 || below >= above {
        let visible = (below.max(1.0) as usize).min(want).max(1);
        (visible, lcd.y + lcd.h + 2.0)
    } else {
        let visible = (above.max(1.0) as usize).min(want).max(1);
        (visible, lcd.y - 2.0 - item_h * visible as f32)
    };
    let first = scroll.min(total.saturating_sub(visible));
    Some((x, y, w, item_h, first, visible))
}

/// The classic skin's layout table: `assets/ui/classic.tsv` (the upstream
/// panel's table, 624 x 546, no sampler row — the Classic's original
/// identity, Elton 12/12 20:54; the 707 lives in the Modern and
/// Classic Modern rows and in the Live PA's compact strip).
pub const CLASSIC_TSV: &str = include_str!("../../../../assets/ui/classic.tsv");

/// The classic-modern skin's layout table: `assets/ui/classic-modern.tsv`
/// (five rows: 303-1, 303-2, 808, 909, 707 last below the 909, the
/// 303 rows the ORB-338X fork's on our Classic plate; the panel is
/// 661 high, the FX column one module per row).
pub const CLASSIC_MODERN_TSV: &str = include_str!("../../../../assets/ui/classic-modern.tsv");

/// The modern skin: `assets/ui/layout.tsv` in the cream/beige
/// whole-rack finish (Elton, 15/12/2026: Modern IS the cream;
/// Grafite premium is the alternative, no separate Creme theme).
pub fn modern() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(crate::layout::LAYOUT_TSV, creme_parts());
        Arc::new(skin.expect("the modern skin's layout.tsv"))
    })
    .clone()
}

/// The finish axes combine with ANY theme (Elton, 15/12/2026 22:03):
/// Grain Tone + Wood Border (+ Desk Texture around the rack) apply
/// over every theme's plates, geometry never moving. Cached per
/// (theme, grain, hue, wood).
fn finish_skin(
    tag: &str,
    table: &str,
    light_base: bool,
    exact_wood: bool,
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
    base: impl FnOnce() -> PartSet,
) -> Arc<SvgSkin> {
    use crate::settings::{GrainTone as G, WoodBorder as W};
    static CACHE: OnceLock<
        std::sync::Mutex<std::collections::HashMap<(&'static str, G, i32, W), Arc<SvgSkin>>>,
    > = OnceLock::new();
    let tag: &'static str = match tag {
        "modern" => "modern",
        "grafite-premium" => "grafite-premium",
        "creme-premium" => "creme-premium",
        "classic-modern" => "classic-modern",
        "deenbee-classic" => "deenbee-classic",
        _ => "deenbee-modern",
    };
    let cache = CACHE.get_or_init(Default::default);
    let key = (tag, grain, hue.rem_euclid(360), wood);
    if let Some(skin) = cache.lock().unwrap().get(&key) {
        return skin.clone();
    }
    let set_name = format!("{tag}-{}-{}-{}", grain.name(), key.2, wood.name());
    let parts = finish_parts(
        base(),
        &set_name,
        light_base,
        exact_wood,
        grain,
        key.2,
        wood,
    );
    let mut skin = SvgSkin::new(table, Arc::new(parts)).expect("the finish skin's table");
    skin.strip_color = wood_strip_color(wood);
    let skin = Arc::new(skin);
    cache.lock().unwrap().insert(key, skin.clone());
    skin
}

/// Registers the kit strip's engraved-label font (Liberation Serif
/// Bold Italic subset, OFL 1.1; `assets/kit-engraved-LICENSE.txt`)
/// in this context once.
fn ensure_engraved_font(ctx: &egui::Context) {
    let id = egui::Id::unique("kit-engraved-font");
    if ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "kit-engraved".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/kit-engraved.ttf"
        ))),
    );
    fonts.families.insert(
        egui::FontFamily::Name("kit-engraved".into()),
        vec!["kit-engraved".to_owned()],
    );
    ctx.set_fonts(fonts);
    ctx.data_mut(|d| d.insert_temp(id, true));
}

/// The kit strip's plate color for a wood border: the strip follows
/// the wood tone (Elton 15/12 23:52).
fn wood_strip_color(wood: crate::settings::WoodBorder) -> Color32 {
    use crate::settings::WoodBorder as W;
    match wood {
        W::Original => Color32::from_rgb(0x6b, 0x4a, 0x2f),
        W::Oak => Color32::from_rgb(0xa9, 0x7c, 0x50),
        W::Walnut => Color32::from_rgb(0x5a, 0x3d, 0x28),
        W::Cherry => Color32::from_rgb(0x7a, 0x3b, 0x2e),
        W::Ebony => Color32::from_rgb(0x2a, 0x23, 0x20),
    }
}

/// Grain over the plates (`bg_`/`fg_`), wood over the cheeks
/// (`wood_`): the deenbee variants pass wood=Original here and swap
/// in his exact wood parts instead (alias in their base builder).
pub fn finish_parts(
    base: PartSet,
    set_name: &str,
    light_base: bool,
    exact_wood: bool,
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> PartSet {
    use crate::settings::{GrainTone as G, WoodBorder as W};
    let grained = if grain == G::Classic {
        base
    } else {
        base.recolored(set_name, Some(&["bg_", "fg_"]), |name, rgb| {
            grain_rgb(grain, hue, light_base, name, rgb)
        })
    };
    if wood == W::Original || exact_wood {
        grained
    } else {
        grained.recolored(&format!("{set_name}-wood"), Some(&["wood_"]), |_, rgb| {
            wood_rgb(wood, rgb)
        })
    }
}

/// Wood palette over an existing cheek (themes without his exact
/// wood parts): oak lighter, walnut darker, cherry redder, ebony
/// near-black; grain shading (luminance) is kept.
fn wood_rgb(wood: crate::settings::WoodBorder, rgb: [u8; 3]) -> [u8; 3] {
    use crate::settings::WoodBorder as W;
    let [r, g, b] = rgb.map(f32::from);
    let luma = 0.213 * r + 0.715 * g + 0.072 * b;
    let clamp = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    match wood {
        W::Original => rgb,
        W::Oak => [
            clamp(luma * 1.45 + 30.0),
            clamp(luma * 1.12 + 18.0),
            clamp(luma * 0.72 + 8.0),
        ],
        W::Walnut => [
            clamp(luma * 0.72 + 6.0),
            clamp(luma * 0.50 + 3.0),
            clamp(luma * 0.34 + 2.0),
        ],
        W::Cherry => [
            clamp(luma * 1.05 + 22.0),
            clamp(luma * 0.42 + 4.0),
            clamp(luma * 0.30 + 3.0),
        ],
        W::Ebony => [clamp(luma * 0.22), clamp(luma * 0.20), clamp(luma * 0.19)],
    }
}

/// Modern (creme rack) with a finish.
pub fn modern_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    finish_skin(
        "modern",
        crate::layout::LAYOUT_TSV,
        true,
        false,
        grain,
        hue,
        wood,
        || (*creme_parts()).clone_parts(),
    )
}

/// Grafite premium with a finish (dark plates).
pub fn grafite_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    finish_skin(
        "grafite-premium",
        crate::layout::LAYOUT_TSV,
        false,
        false,
        grain,
        hue,
        wood,
        || (*grafite_parts()).clone_parts(),
    )
}

/// Creme premium with a finish.
pub fn creme_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    finish_skin(
        "creme-premium",
        crate::layout::LAYOUT_TSV,
        true,
        false,
        grain,
        hue,
        wood,
        || (*creme_parts()).clone_parts(),
    )
}

/// Classic Modern with a finish (light plates).
pub fn classic_modern_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    finish_skin(
        "classic-modern",
        CLASSIC_MODERN_TSV,
        true,
        false,
        grain,
        hue,
        wood,
        || (*PartSet::embedded()).clone_parts(),
    )
}

/// The modular rack's parts for a theme with a finish (the rebuild
/// draws with these, so grain/wood survive module bands).
pub fn rack_parts_finish(
    grafite: bool,
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<PartSet> {
    use crate::settings::{GrainTone as G, WoodBorder as W};
    static CACHE: OnceLock<
        std::sync::Mutex<std::collections::HashMap<(bool, G, i32, W), Arc<PartSet>>>,
    > = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let key = (grafite, grain, hue.rem_euclid(360), wood);
    if let Some(parts) = cache.lock().unwrap().get(&key) {
        return parts.clone();
    }
    let (tag, base, light) = if grafite {
        ("grafite-premium", grafite_parts(), false)
    } else {
        ("modern", creme_parts(), true)
    };
    let set_name = format!("{tag}-{}-{}-{}", grain.name(), key.2, wood.name());
    let parts = Arc::new(finish_parts(
        (*base).clone_parts(),
        &set_name,
        light,
        false,
        grain,
        key.2,
        wood,
    ));
    cache.lock().unwrap().insert(key, parts.clone());
    parts
}

/// The deenbee Classic variant with the default finish.
pub fn deenbee_classic() -> Arc<SvgSkin> {
    deenbee_classic_finish(
        crate::settings::GrainTone::Classic,
        0,
        crate::settings::WoodBorder::Original,
    )
}

/// Danubio's (deenbee/OpenRB-F38, GPL-3.0) Classic variant with a
/// finish: Grain Tone recolors only his grainy plates (hue-rotate
/// matrix / desaturate on the SVG hex colors, saturated detail and
/// bright lettering kept, as his per-pixel transform), Wood Border
/// swaps the cheek parts for his wood variants. Same classic layout
/// table: geometry, controls and hit areas never move. Cached per
/// finish (Custom hue included).
pub fn deenbee_classic_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    use crate::settings::WoodBorder as W;
    finish_skin(
        "deenbee-classic",
        CLASSIC_TSV,
        false,
        true,
        grain,
        hue,
        wood,
        || {
            let base = (*PartSet::classic()).clone_parts();
            match wood {
                W::Original => base,
                w => base.aliased(
                    "deenbee-classic-wood",
                    &[
                        ("wood_left", &format!("wood_left_{}", w.name())),
                        ("wood_right", &format!("wood_right_{}", w.name())),
                    ],
                ),
            }
        },
    )
}

/// The deenbee Modern variant with the default finish.
pub fn deenbee_modern() -> Arc<SvgSkin> {
    deenbee_modern_finish(
        crate::settings::GrainTone::Classic,
        0,
        crate::settings::WoodBorder::Original,
    )
}

/// Danubio's Modern variant: his `modern_ui` parts over the classic
/// set (fallback for parts he does not redraw, as upstream) on the
/// same classic layout table; his name mapping (one wood/mixer/
/// pattern tile for the rows, LED and selector aliases) and the
/// Wood Border axis. Grain Tone is Classic-only, as upstream. The
/// Reborn wordmark stays (his logo is not in the set).
pub fn deenbee_modern_finish(
    grain: crate::settings::GrainTone,
    hue: i32,
    wood: crate::settings::WoodBorder,
) -> Arc<SvgSkin> {
    use crate::settings::WoodBorder as W;
    finish_skin(
        "deenbee-modern",
        CLASSIC_TSV,
        true,
        true,
        grain,
        hue,
        wood,
        || {
            let wood_src = match wood {
                W::Original => "wood".to_string(),
                w => format!("wood_{}", w.name()),
            };
            let mut pairs: Vec<(&str, &str)> = vec![
                ("wood_left", &wood_src),
                ("wood_right", &wood_src),
                ("bg_pattern_1", "bg_pattern"),
                ("bg_pattern_2", "bg_pattern"),
                ("bg_pattern_3", "bg_pattern"),
                ("bg_pattern_4", "bg_pattern"),
                ("bg_mixer_wide_1", "bg_mixer"),
                ("bg_mixer_wide_2", "bg_mixer"),
                ("bg_mixer_wide_3", "bg_mixer"),
                ("bg_mixer_wide_4", "bg_mixer"),
                ("led_303_on", "led_8_on"),
                ("led_303s_on", "led_8_on"),
                ("led_303_off", "led_8_off"),
                ("led_303s_off", "led_8_off"),
            ];
            for n in [
                "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CB", "CY", "OH", "CH", "LC", "MC",
                "HC", "CL", "MA",
            ] {
                pairs.push((
                    Box::leak(format!("sel808_{n}").into_boxed_str()),
                    "sel_22x14",
                ));
            }
            for n in ["AC", "RS", "CP", "CH", "OH", "CC", "RC"] {
                pairs.push((
                    Box::leak(format!("sel909_{n}").into_boxed_str()),
                    "sel_21x14",
                ));
            }
            for n in ["BD", "SD", "LT", "MT", "HT"] {
                pairs.push((
                    Box::leak(format!("sel909_{n}").into_boxed_str()),
                    "sel_42x14",
                ));
            }
            PartSet::classic()
                .overlay(PartSet::deenbee_modern())
                .aliased("deenbee-modern-base", &pairs)
        },
    )
}

/// His grain transform on one color: hue-rotate matrix (neutrals
/// stay), Gray desaturates, Black desaturates darkened — except
/// the 303/909 plates keep brightness under Black (his rule).
/// Saturated detail and bright lettering keep their color.
fn grain_rgb(
    grain: crate::settings::GrainTone,
    custom: i32,
    light_base: bool,
    name: &str,
    rgb: [u8; 3],
) -> [u8; 3] {
    use crate::settings::GrainTone as G;
    let [r, g, b] = rgb.map(f32::from);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let chroma = high - low;
    let luma = 0.213 * r + 0.715 * g + 0.072 * b;
    // saturated detail always keeps its color; bright lettering
    // keeps it on dark plates (his guard) — on light plates the
    // bright color IS the plate, so it takes the tone
    if (chroma >= 36.0 && high >= 64.0)
        || (!light_base && luma >= 150.0 && chroma <= 28.0)
        || luma < 16.0
    {
        return rgb;
    }
    let clamp = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    match grain {
        G::Classic => rgb,
        G::Gray => [clamp(luma); 3],
        G::Black => {
            if light_base {
                // invert so dark labels stay readable on the
                // blackened light plate
                [clamp((255.0 - luma) * 0.9); 3]
            } else {
                let scale = if matches!(name, "bg_tb303" | "bg_tr909") {
                    1.0
                } else {
                    0.4
                };
                [clamp(luma * scale); 3]
            }
        }
        _ => {
            let degrees = grain.hue(custom).unwrap_or(0.0);
            let (cos, sin) = (degrees.to_radians().cos(), degrees.to_radians().sin());
            let m: [[f32; 3]; 3] = [
                [
                    0.213 + cos * 0.787 - sin * 0.213,
                    0.715 - cos * 0.715 - sin * 0.715,
                    0.072 - cos * 0.072 + sin * 0.928,
                ],
                [
                    0.213 - cos * 0.213 + sin * 0.143,
                    0.715 + cos * 0.285 + sin * 0.140,
                    0.072 - cos * 0.072 - sin * 0.283,
                ],
                [
                    0.213 - cos * 0.213 - sin * 0.787,
                    0.715 - cos * 0.715 + sin * 0.715,
                    0.072 + cos * 0.928 + sin * 0.072,
                ],
            ];
            // hue rotation alone is invisible on the near-gray
            // plates of Classic Modern/Modern (Elton 15/12 23:53:
            // finish colors did not apply there): tint toward the
            // tone's hue, scaled by luminance so labels stay dark
            let rotated = [
                m[0][0] * r + m[0][1] * g + m[0][2] * b,
                m[1][0] * r + m[1][1] * g + m[1][2] * b,
                m[2][0] * r + m[2][1] * g + m[2][2] * b,
            ];
            // the rotations are relative to the deenbee plate's
            // blue-gray hue (about 205 degrees: +65 purple, +110
            // pink, +190 brown, +250 green)
            let h = (205.0 + degrees).to_radians();
            let tint = [
                0.5 + 0.5 * h.cos(),
                0.5 + 0.5 * (h - 2.094).cos(),
                0.5 + 0.5 * (h + 2.094).cos(),
            ];
            [
                clamp(rotated[0] * 0.62 + tint[0] * luma * 0.76),
                clamp(rotated[1] * 0.62 + tint[1] * luma * 0.76),
                clamp(rotated[2] * 0.62 + tint[2] * luma * 0.76),
            ]
        }
    }
}

/// The classic-modern skin: the five-row classic-modern table
/// (`assets/ui/classic-modern.tsv`) drawn with the modern part set:
/// the 303 rows are the ORB-338X fork's (its controls' places, the
/// `bg_tb303_orb` face on our Classic plate, the same background
/// color as the Classic Modern plate — Elton, 15/12/2026: no
/// standalone ORB theme, the ORB 303 lives here and in Modern),
/// the 707 row in the 707's look, last below the 909. The modern
/// set carries the table's every part (the wood rails whole).
/// Luminance and saturation spread of an rgb, for the premium maps.
fn lum_sat([r, g, b]: [u8; 3]) -> (f32, u8) {
    let lum = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
    (lum, r.max(g).max(b) - r.min(g).min(b))
}

/// Grafite premium (proposta C): brushed graphite plate, warm silver
/// labels, lit amber accents. The base art is a light plate with dark
/// labels, so low-saturation colors invert onto a graphite scale
/// (light plate -> dark graphite, dark label -> warm silver);
/// saturated accents stay; wood rails go graphite too. It wears
/// the whole Modern rack (Elton, 15/12/2026).
fn grafite_map(name: &str, rgb: [u8; 3]) -> [u8; 3] {
    let (lum, spread) = lum_sat(rgb);
    if name.starts_with("wood_") {
        // rails: dark graphite scale, no inversion, browns included
        let v = 22.0 + lum * 90.0;
        return [v as u8, (v * 1.01) as u8, (v * 1.07) as u8];
    }
    if spread > 42 {
        return rgb;
    }
    // near-black stays near-black: display frames/faces (#0a0a0a,
    // #1c0505) inverted to light made tempo/bar/loop illegible on
    // graphite (Elton, 15/12/2026); labels (#1a1a1a) still invert
    if lum < 0.06 {
        return rgb;
    }
    let v = 20.0 + (1.0 - lum).powf(1.25) * 212.0;
    [v as u8, (v * 1.01) as u8, (v * 1.07) as u8]
}

/// Creme premium (proposta D): warm beige plate whole, bronze ink,
/// contained wine accents. Low-saturation colors keep their
/// luminance on a warm scale (light plate -> beige ivory, dark
/// label -> bronze-brown); saturated accents stay; wood rails go
/// beige too. It wears the whole Modern rack (Elton, 15/12/2026:
/// "a skin Premium bege deve ser toda bege").
fn creme_map(name: &str, rgb: [u8; 3]) -> [u8; 3] {
    let (lum, spread) = lum_sat(rgb);
    if name.starts_with("wood_") {
        // rails: warm beige scale, no inversion, browns included
        let v = 96.0 + lum * 150.0;
        return [
            v.min(255.0) as u8,
            (v * 0.90).min(255.0) as u8,
            (v * 0.74).min(255.0) as u8,
        ];
    }
    if spread > 42 {
        return rgb;
    }
    [
        (62.0 + lum * 198.0).min(255.0) as u8,
        (46.0 + lum * 196.0).min(255.0) as u8,
        (32.0 + lum * 190.0).min(255.0) as u8,
    ]
}

/// Grafite premium's part set: every plate part of the Modern
/// rack recolored (the modular rack rebuild draws with it too).
pub fn grafite_parts() -> Arc<PartSet> {
    static PARTS: OnceLock<Arc<PartSet>> = OnceLock::new();
    PARTS
        .get_or_init(|| {
            Arc::new(PartSet::embedded().recolored("grafite-premium", None, grafite_map))
        })
        .clone()
}

/// The Grafite premium theme: the Modern rack whole in graphite.
pub fn grafite_premium() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(crate::layout::LAYOUT_TSV, grafite_parts());
        Arc::new(skin.expect("the Grafite premium theme's layout.tsv"))
    })
    .clone()
}

/// Creme premium's part set: every plate part of the Modern
/// rack recolored beige (the modular rack rebuild draws with it too).
pub fn creme_parts() -> Arc<PartSet> {
    static PARTS: OnceLock<Arc<PartSet>> = OnceLock::new();
    PARTS
        .get_or_init(|| Arc::new(PartSet::embedded().recolored("creme-premium", None, creme_map)))
        .clone()
}

/// The Creme premium theme: the Modern rack whole in beige.
pub fn creme_premium() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(crate::layout::LAYOUT_TSV, creme_parts());
        Arc::new(skin.expect("the Creme premium theme's layout.tsv"))
    })
    .clone()
}

pub fn classic_modern() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(CLASSIC_MODERN_TSV, PartSet::embedded().clone());
        Arc::new(skin.expect("the classic-modern skin's classic-modern.tsv"))
    })
    .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The premium maps land on the approved mockups: base plate is
    /// light (#d8d9d3) with dark labels (#1a1a1a); Grafite (C) turns
    /// it dark graphite with silver labels, Creme (D) warm ivory
    /// with bronze labels. Accents stay.
    #[test]
    fn the_premium_maps_match_the_mockups() {
        let plate = [0xd8, 0xd9, 0xd3];
        let label = [0x1a, 0x1a, 0x1a];
        let g_plate = grafite_map("bg_tb303_orb", plate);
        let g_label = grafite_map("bg_tb303_orb", label);
        assert!(g_plate[0] < 70, "grafite plate dark: {g_plate:?}");
        assert!(g_label[0] > 180, "grafite label silver: {g_label:?}");
        let c_plate = creme_map("bg_tb303_orb", plate);
        let c_label = creme_map("bg_tb303_orb", label);
        assert!(
            c_plate[0] > 215 && c_plate[0] > c_plate[2],
            "creme plate ivory: {c_plate:?}"
        );
        assert!(
            c_label[0] < 110 && c_label[0] > c_label[2],
            "creme label bronze: {c_label:?}"
        );
        assert_eq!(grafite_map("bg_x", [0xf0, 0x73, 0x2a]), [0xf0, 0x73, 0x2a]);
    }

    /// Both premium themes recolor every plate part of the Modern
    /// rack (Creme beige whole, Grafite graphite whole) and
    /// nothing else.
    #[test]
    fn premium_themes_keep_their_scope() {
        for part in PartSet::embedded().parts() {
            let plate = ["bg_", "logo_", "fg_", "wood_"]
                .iter()
                .any(|p| part.name.starts_with(p));
            for (theme, skin) in [("creme", creme_premium()), ("grafite", grafite_premium())] {
                let themed = skin.parts().part(part.name).unwrap();
                if plate {
                    assert_ne!(themed.svg, part.svg, "{theme} {} recolored", part.name);
                } else {
                    assert_eq!(themed.svg, part.svg, "{theme} {} untouched", part.name);
                }
            }
        }
    }

    /// Every part a table names is in its skin's set.
    fn table_names_only_parts_of_its_set(skin: &SvgSkin, table: &str) {
        let rows = table::parse(table).unwrap();
        let has = |n: &str| n == "-" || skin.parts().part(n).is_some();
        for r in &rows {
            match r.kind.as_str() {
                "panel" | "row" | "strip" | "select" | "display" => {}
                "knob" | "lfoknob" => {
                    // the sprite knobs carry their state in the frames (`knob_909s_0..64`)
                    if has(&format!("{}_0", r.part)) {
                        assert!(has(&format!("{}_64", r.part)), "{}", r.id);
                    } else {
                        assert!(has(&format!("{}_body", r.part)), "{}", r.id);
                        assert!(has(&format!("{}_pointer", r.part)), "{}", r.id);
                    }
                }
                _ => assert!(has(&r.part), "{}: {}", r.id, r.part),
            }
            for key in ["on", "off", "lit", "litsel", "plugin", "glass"] {
                if let Some(p) = r.param(key) {
                    assert!(has(p), "{} {key}={p}", r.id);
                }
            }
        }
    }

    /// Every part the modern table names is in the embedded set.
    #[test]
    fn the_modern_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&modern(), crate::layout::LAYOUT_TSV);
        assert_eq!(
            hex_color("e8e2c2"),
            Some(Color32::from_rgb(0xe8, 0xe2, 0xc2))
        );
        assert_eq!(hex_color("e8e2c"), None);
    }

    /// Every part the classic table names is in the `assets/ui-classic` set.
    #[test]
    fn the_classic_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&deenbee_classic(), CLASSIC_TSV);
        table_names_only_parts_of_its_set(&deenbee_modern(), CLASSIC_TSV);
    }

    /// The classic FX displays sit in their plates' printed windows
    /// (Elton's print, 15/12/2026: the DELAY digits overlapped the
    /// STEP label). The delay plate is 93 high stretched to the
    /// table's 111, so its window (plate-local y 23) lands at
    /// 23 * 111 / 93; the display row must follow the window, not
    /// the unstretched offset.
    #[test]
    fn classic_fx_displays_sit_in_their_plate_windows() {
        let skin = deenbee_classic();
        let ctl = |id: &str| {
            skin.layout
                .controls
                .iter()
                .chain(skin.under.iter())
                .find(|c| c.id == id)
                .unwrap_or_else(|| panic!("{id} in the classic table"))
        };
        for (display, bg) in [("pcf.pattern", "pcf.bg"), ("delay.steps", "delay.bg")] {
            let (d, b) = (ctl(display), ctl(bg));
            let plate = skin.parts.part(&b.part).expect("the plate part");
            let window_y = b.y + 23.0 * b.h / plate.h;
            assert!(
                (d.y - window_y).abs() <= 1.0,
                "{display} at y {} but its plate window is at {window_y}",
                d.y
            );
        }
    }

    /// The FX power LEDs light in every theme and the finish
    /// actually tints the near-gray Classic Modern/Modern plates
    /// (Elton 15/12 23:53); the kit strip follows the wood tone
    /// (23:52).
    #[test]
    fn fx_leds_light_and_finish_tints_every_theme() {
        use crate::settings::{GrainTone, WoodBorder};
        // demo: pcf/comp/delay on; dist flips on by press
        let mut panel = Panel::demo();
        panel.press("dist.on", 0.0);
        for skin in [deenbee_classic(), classic_modern(), modern()] {
            for id in ["pcf.on", "delay.on", "dist.on", "comp.on"] {
                let c = skin
                    .layout
                    .controls
                    .iter()
                    .find(|c| c.id == id)
                    .unwrap_or_else(|| panic!("{id} in the table"));
                assert_eq!(skin.part_name(&panel, c, false, 0.0), "power_fx_on", "{id}");
                assert!(skin.parts.part("power_fx_on").is_some());
            }
        }
        // a hue tone visibly tints a near-gray plate color
        let gray = [0xd8, 0xd9, 0xd3];
        let tinted = grain_rgb(GrainTone::Purple, 0, true, "bg_delay_707", gray);
        assert!(
            i32::from(tinted[2]) > i32::from(tinted[1]) + 12,
            "purple grain tints gray plate: {tinted:?}"
        );
        // the kit strip follows the wood border tone
        let oak = classic_modern_finish(GrainTone::Classic, 0, WoodBorder::Oak);
        let ebony = classic_modern_finish(GrainTone::Classic, 0, WoodBorder::Ebony);
        assert_ne!(oak.strip_color, ebony.strip_color);
        assert_eq!(oak.strip_color, wood_strip_color(WoodBorder::Oak));
        // base skins at the default finish (Modern on the APK) also
        // get the wood strip, never graphite (Elton 16/12 08:39)
        assert_eq!(modern().strip_color, wood_strip_color(WoodBorder::Original));
        assert_eq!(
            grafite_premium().strip_color,
            wood_strip_color(WoodBorder::Original)
        );
    }

    /// The kit strip is the rack border's own wood part, never a
    /// new/invented grain (Elton 16/12 20:40): every skin resolves
    /// the cheek its table draws, and a finish's strip art is the
    /// border art of that finish (same bytes the cheek paints).
    #[test]
    fn the_kit_strip_paints_the_border_wood_itself() {
        for skin in [
            modern(),
            classic_modern(),
            deenbee_classic(),
            Arc::new(SvgSkin::new(CLASSIC_TSV, PartSet::classic().clone()).unwrap()),
        ] {
            let name = skin.border_wood_part().expect("border wood part");
            assert!(name.starts_with("wood"), "{name}");
            assert!(skin.parts.part(&name).is_some());
            // the strip paints the very part the border row paints
            let border = skin
                .under
                .iter()
                .find(|r| r.kind == "bg" && r.part.starts_with("wood_"))
                .map(|r| r.part.clone());
            assert_eq!(border.as_deref(), Some(name.as_str()));
        }
        // changing the wood changes the strip art with the border
        let oak = classic_modern_finish(
            crate::settings::GrainTone::Classic,
            0,
            crate::settings::WoodBorder::Oak,
        );
        let ebony = classic_modern_finish(
            crate::settings::GrainTone::Classic,
            0,
            crate::settings::WoodBorder::Ebony,
        );
        let art = |s: &SvgSkin| s.parts.part(&s.border_wood_part().unwrap()).unwrap().svg;
        assert_ne!(art(&oak), art(&ebony));
    }

    /// Every finish of both deenbee variants keeps the classic
    /// layout exactly (size and every control rectangle): grain and
    /// wood never move geometry (anti-overflow).
    #[test]
    fn deenbee_finishes_keep_the_classic_layout() {
        use crate::settings::{GrainTone, WoodBorder};
        let base = deenbee_classic();
        let rects = |s: &SvgSkin| {
            s.layout
                .controls
                .iter()
                .map(|c| (c.id.clone(), c.x, c.y, c.w, c.h))
                .collect::<Vec<_>>()
        };
        for g in GrainTone::ALL {
            for w in WoodBorder::ALL {
                let s = deenbee_classic_finish(g, 200, w);
                assert_eq!(s.layout.size, base.layout.size);
                assert_eq!(rects(&s), rects(&base));
                // wood cheeks resolve in every finish
                assert!(s.parts.part("wood_left").is_some());
                assert!(s.parts.part("wood_right").is_some());
            }
        }
        for w in WoodBorder::ALL {
            let s = deenbee_modern_finish(GrainTone::Purple, 0, w);
            assert_eq!(s.layout.size, base.layout.size);
            assert_eq!(rects(&s), rects(&base));
            assert!(s.parts.part("wood_left").is_some());
        }
        // finish combines with ANY theme, layout identical
        for (base_skin, finished) in [
            (
                modern(),
                modern_finish(GrainTone::Black, 0, WoodBorder::Ebony),
            ),
            (
                grafite_premium(),
                grafite_finish(GrainTone::Purple, 0, WoodBorder::Oak),
            ),
            (
                classic_modern(),
                classic_modern_finish(GrainTone::Green, 0, WoodBorder::Cherry),
            ),
        ] {
            assert_eq!(finished.layout.size, base_skin.layout.size);
            assert_eq!(rects(&finished), rects(&base_skin));
            assert_ne!(
                finished.parts.part("bg_tb303").unwrap().svg,
                base_skin.parts.part("bg_tb303").unwrap().svg
            );
        }
        // grain actually recolors a plate; classic finish is identity
        let purple = deenbee_classic_finish(GrainTone::Purple, 0, WoodBorder::Original);
        assert_ne!(
            purple.parts.part("bg_tb303").unwrap().svg,
            base.parts.part("bg_tb303").unwrap().svg
        );
    }

    /// Every part the classic-modern table names is in the embedded (modern)
    /// set too: the classic-modern skin draws the five-row table with our
    /// parts, the 707 row in the 707's look.
    #[test]
    fn the_classic_modern_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&classic_modern(), CLASSIC_MODERN_TSV);
    }

    /// The row order holds: the Classic has no 707 row, the
    /// Classic Modern (the ORB 303 rows on the Classic plate)
    /// keeps the 707 last, below the 909.
    #[test]
    fn the_classic_modern_table_keeps_the_707_last() {
        let rows_y = |table: &str| -> Vec<(String, f32)> {
            table::parse(table)
                .unwrap()
                .iter()
                .filter(|r| r.kind == "bg")
                .filter(|r| {
                    ["tb303_1", "tb303_2", "tr808", "tr909", "ondamoler"]
                        .contains(&r.section.as_str())
                })
                .map(|r| (r.section.clone(), r.y))
                .collect()
        };
        assert_eq!(
            rows_y(CLASSIC_TSV),
            [
                ("tb303_1".into(), 50.0),
                ("tb303_2".into(), 165.0),
                ("tr808".into(), 298.0),
                ("tr909".into(), 431.0),
            ]
        );
        {
            assert_eq!(
                rows_y(CLASSIC_MODERN_TSV),
                [
                    ("tb303_1".into(), 50.0),
                    ("tb303_2".into(), 165.0),
                    ("tr808".into(), 298.0),
                    ("tr909".into(), 431.0),
                    ("ondamoler".into(), 546.0),
                ]
            );
        }
        // the Classic Modern 303 rows wear the ORB fork's face on our plate
        let rows = table::parse(CLASSIC_MODERN_TSV).unwrap();
        for id in ["tb303_1.bg", "tb303_2.bg"] {
            let r = rows.iter().find(|r| r.id == id).unwrap();
            assert_eq!(r.part, "bg_tb303_orb");
        }
    }

    /// Every part the modern table names is in the embedded set, and its
    /// sampler row is the 707's, its 909 row the 909's and its 303 rows the
    /// 303's: the same controls in the same places, the RBR parts.
    #[test]
    fn the_707_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&modern(), crate::layout::LAYOUT_TSV);
        let skin = modern();
        // The spot checks are controls only: the backgrounds are geometry
        // (`bg`), which the skin's layout drops — their parts are checked
        // against the table in `layout_unified_has_the_rbr_rows`.
        let at = |id: &str| {
            skin.layout()
                .control(id)
                .map(|c| (c.part.clone(), c.x, c.y))
        };
        assert_eq!(
            at("ondamoler.bd_level"),
            Some(("-".to_string(), 142.0, 715.0)) // the ORG slider, skin-painted
        );
        assert_eq!(
            at("pattern_s3m.pattern1"),
            Some(("pat707_1_on".to_string(), 20.3, 684.6))
        );
        assert_eq!(
            at("pattern_s3m.steps"),
            Some(("lcd707_0..9,lcd707_blank".to_string(), 52.0, 756.0))
        );
    }

    /// Every part the modern table names is in the embedded set, and its
    /// 909 row is the 909's: the same controls in the same places, the 909's
    /// parts.
    #[test]
    fn the_909_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&modern(), crate::layout::LAYOUT_TSV);
        let skin = modern();
        // The spot checks are controls only: the backgrounds are geometry
        // (`bg`), which the skin's layout drops — their parts are checked
        // against the table in `layout_unified_has_the_rbr_rows`.
        let at = |id: &str| {
            skin.layout()
                .control(id)
                .map(|c| (c.part.clone(), c.x, c.y))
        };
        assert_eq!(
            at("tr909.bd_level"),
            Some(("knob_909o".to_string(), 151.2, 574.0))
        );
        assert_eq!(
            at("pattern4.pattern1"),
            Some(("pat909_1_off".to_string(), 20.3, 569.6))
        );
        assert_eq!(
            at("pattern4.steps"),
            Some(("lcd909_0..9,lcd909_blank".to_string(), 52.0, 641.0))
        );
    }

    /// Every part the modern table names is in the embedded set, and its
    /// 303 rows are the 303's: the same controls in the same places, the
    /// 303's parts.
    #[test]
    fn the_303_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&modern(), crate::layout::LAYOUT_TSV);
        let skin = modern();
        // The spot checks are controls only: the backgrounds are geometry
        // (`bg`), which the skin's layout drops — their parts are checked
        // against the table in `layout_unified_has_the_rbr_rows`.
        let at = |id: &str| {
            skin.layout()
                .control(id)
                .map(|c| (c.part.clone(), c.x, c.y))
        };
        assert_eq!(
            at("pattern1.pattern1"),
            Some(("pat303_1_on".to_string(), 20.3, 188.6))
        );
        assert_eq!(
            at("pattern1.steps"),
            Some(("lcd303_0..9,lcd303_blank".to_string(), 52.0, 260.0))
        );
        assert_eq!(
            at("tb303_1.tune"),
            Some(("knob_303".to_string(), 198.5, 174.0))
        );
        assert_eq!(
            at("mix303_1.dist_label"),
            Some(("mixlbl303_dist".to_string(), 569.5, 227.0))
        );
    }

    /// The focus mode's one row alone: only its sections, rebased to their bounding box
    /// (the pattern bars widen rows 0..=3 to 592, the sampler's mixer to 592), the
    /// logo left out, the row's focus area keeping the row's own index.
    #[test]
    fn the_focused_skin_holds_one_row() {
        let skin = modern();
        assert!(skin.focused_skin(5).is_none());
        let f808 = skin.focused_skin(2).expect("the 808 focuses");
        assert_eq!(f808.layout().size, egui::vec2(592.0, 133.0));
        assert!(f808.layout().logo.is_none());
        let at = |id: &str| f808.layout().control(id).map(|c| (c.x, c.y, c.w, c.h));
        assert_eq!(
            at("tr808.bd_level"),
            Some((143.2 - 16.0, 422.0 - 395.0, 13.0, 13.0))
        );
        assert_eq!(
            at("tr808.step1"),
            Some((101.6 - 16.0, 503.2 - 395.0, 20.8, 19.0))
        );
        assert_eq!(at("transport.play"), None);
        assert_eq!(at("tb303_1.tune"), None);
        let bg = |part: &str| {
            f808.under
                .iter()
                .find(|r| r.part == part)
                .map(|r| (r.x, r.y, r.w, r.h))
        };
        assert_eq!(bg("bg_tr808_808"), Some((90.0 - 16.0, 18.0, 518.0, 115.0)));
        assert_eq!(bg("wood_left_1"), None);
        assert_eq!(bg("wood_left_2"), None);
        // the row's focus area is the whole focused panel, and it still names row 2
        let l = f808.layout();
        assert_eq!(l.row_at(egui::pos2(100.0, 50.0)), Some(2));
        assert_eq!(l.row_at(egui::pos2(100.0, 133.0)), None);
        let f3m = skin.focused_skin(4).expect("the sampler focuses");
        assert_eq!(f3m.layout().size, egui::vec2(592.0, 115.0));
        assert_eq!(
            f3m.layout()
                .control("ondamoler.load")
                .map(|c| (c.x, c.y, c.w, c.h)),
            Some((470.0 - 16.0, 665.0 - 661.0, 64.0, 16.0))
        );
        // the trait path focuses the same skin
        assert!(skin.focused(2).is_some());
        assert!(skin.focused(5).is_none());
    }

    /// The drum kit selector's own strip (Elton 15/12): in every
    /// skin the strip sits above the machine's plate, the selector
    /// inside it, and the Pattern column top aligns the plate top —
    /// the selector covers no knob or label.
    #[test]
    fn the_kit_selector_has_its_own_strip() {
        for table in [crate::layout::LAYOUT_TSV, CLASSIC_TSV, CLASSIC_MODERN_TSV] {
            let rows = table::parse(table).unwrap();
            let at = |id: &str| rows.iter().find(|r| r.id == id).unwrap();
            for (machine, pattern) in [("tr808", "pattern3"), ("tr909", "pattern4")] {
                let strip = at(&format!("{machine}.kit_strip"));
                let plate = at(&format!("{machine}.bg"));
                assert_eq!(strip.kind, "kitstrip");
                assert_eq!(strip.y + strip.h, plate.y, "{machine} strip above plate");
                assert_eq!(
                    (strip.x, strip.w),
                    (plate.x, plate.w),
                    "{machine} strip aligned to the machine plate"
                );
                assert_eq!(
                    at(&format!("{pattern}.bg")).y,
                    plate.y,
                    "{machine} pattern aligns"
                );
                // Pattern (and Mixer, where it is its own column)
                // extend up through the strip band as breathing plate
                let ext = at(&format!("{pattern}.ext"));
                assert_eq!(
                    (ext.x, ext.y, ext.w, ext.h),
                    (
                        at(&format!("{pattern}.bg")).x,
                        strip.y,
                        at(&format!("{pattern}.bg")).w,
                        strip.h
                    ),
                    "{machine} pattern plate extended"
                );
                for name in ["kit_prev", "kit_name", "kit_next", "kit_list"] {
                    let c = at(&format!("{machine}.{name}"));
                    assert!(
                        c.y >= strip.y && c.y + c.h <= strip.y + strip.h,
                        "{machine}.{name} in strip"
                    );
                    assert!(
                        c.x >= strip.x && c.x + c.w <= strip.x + strip.w,
                        "{machine}.{name} in strip x"
                    );
                }
            }
        }
    }

    /// The single-machine plugin's skin: the compact transport strip (the
    /// plugin plate and only Shuffle/Tempo/Play/Stop) over the one row, no
    /// rack leftovers; the standalone focused skin keeps no transport.
    #[test]
    fn the_single_skin_holds_the_transport_and_one_row() {
        let skin = modern();
        assert!(skin.single_skin(5).is_none());
        for row in 0..=4 {
            let s = skin.single_skin(row).expect("the row singles");
            let h = if row == 2 || row == 3 { 185.0 } else { 167.0 };
            assert_eq!(s.layout().size, egui::vec2(592.0, h), "row {row}");
            let at = |id: &str| s.layout().control(id).map(|c| (c.x, c.y));
            // the strip's live controls, on the plate (x rebased from 16)
            assert!(at("transport.play").is_some(), "row {row}");
            assert!(at("transport.stop").is_some(), "row {row}");
            assert!(at("transport.tempo").is_some(), "row {row}");
            assert!(at("transport.shuffle").is_some(), "row {row}");
            assert_eq!(at("transport.play").unwrap().1, 21.0, "row {row}");
            // no rack leftovers on the strip
            for id in [
                "transport.mode",
                "transport.rewind",
                "transport.ff",
                "transport.record",
                "transport.loop",
                "transport.bar",
                "transport.tempo_up",
            ] {
                assert_eq!(at(id), None, "row {row} {id}");
            }
            // the plate is the strip's background, at its origin
            let bg = s.under.iter().find(|r| r.id == "transport.bg").unwrap();
            assert_eq!((bg.x, bg.y, bg.w, bg.h), (0.0, 0.0, 592.0, 50.0));
            // the row sits below the strip and still names itself
            assert_eq!(s.layout().row_at(egui::pos2(100.0, 100.0)), Some(row));
        }
        let s808 = skin.single_skin(2).unwrap();
        let bd = s808.layout().control("tr808.bd_level").unwrap();
        assert_eq!((bd.x, bd.y), (143.2 - 16.0, 422.0 - 395.0 + 52.0));
        assert!(s808.layout().control("tb303_1.tune").is_none());
        // the trait path singles the same skin
        assert!(skin.single(2).is_some());
    }
}
