//! The one controller of the panel (task-266, docs/ui_spec.md section 22): all the input of
//! the main window's panel, run on whatever layout the current skin gives (`skin::Layout`, in
//! the skin's units), with the original's interaction (docs/ui_spec.md section 2): the hit
//! tests and gestures of every control kind, knob and fader drags (Shift: fine), the fader's
//! jump, the repeat and wind buttons, the drum machines' step strips and instrument selection,
//! the rows' focus, the logo, the cursor and the computer keyboard. A skin has no input code.

use std::time::Duration;

use egui::{Key, Pos2, Response, Sense, Ui};

use crate::app::{App, View};
use crate::behavior;
use crate::keys::{self, Action};
use crate::skin::{Ctl, Layout};

/// Per-control gesture state, kept in egui's memory.
#[derive(Clone, Default)]
struct Gesture {
    down: bool,
    p0: i32,
    y0: f32,
    fine: bool,
    t0: f64,
    taken: u32,
    new_value: u8,
    last_step: i32,
}

/// A computer key that is down: it acts as a mouse press on its button.
pub(crate) struct Hold {
    /// The physical key (`keys::position`).
    key: Key,
    /// The layout id of the button shown pressed.
    id: Option<String>,
    /// A repeat or wind button: its id, when the key went down, the steps taken.
    arrow: Option<(&'static str, f64, u32)>,
}

/// Where the pointer is, in skin units.
fn pointer(ui: &Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.latest_pos())
        .map(|p| view.to_panel(p))
}

fn press_origin(ui: &Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.press_origin().or(i.pointer.latest_pos()))
        .map(|p| view.to_panel(p))
}

/// The hover text of the sampler's FLAM knob: the active flam type, with the
/// delay in ms for types 1..=9 (type 0 is the legacy FLAM knob, type 1 is 0 ms).
fn flam_type_tip(flam_type: u8) -> String {
    if flam_type == 0 {
        "FLAM TYPE 0: legacy FLAM knob".to_string()
    } else {
        let ms = rbs::FLAM_MS[usize::from(flam_type.min(9)) - 1];
        format!("FLAM TYPE {flam_type}: {ms} ms")
    }
}

/// The ticks per step of a 707 scale value (0..=3): 96, 64, 48 (the 16th-note
/// grid), 24 — the same table as `scale_ticks_per_step` in the engine.
fn scale_ticks(scale: u8) -> u32 {
    match scale.min(3) {
        0 => 96,
        1 => 64,
        3 => 24,
        _ => 48,
    }
}

/// The hover text of the sampler's LAST STEP knob: the selected lane's last
/// step (0..=15); 15 is the full row of 16 steps.
fn last_step_tip(last_step: u8) -> String {
    if last_step >= 15 {
        "LAST STEP 15: full row".to_string()
    } else if last_step == 0 {
        "LAST STEP 0: 1 step".to_string()
    } else {
        format!("LAST STEP {last_step}: {} steps", last_step + 1)
    }
}

/// The hover text of the sampler's per-lane SCALE knob: 0 inherits the common
/// scale, 1..=4 are the 96/64/48/24 ticks-per-step divisions.
fn scale_lane_tip(scale: u8) -> String {
    if scale == 0 {
        "SCALE 0: inherits the common".to_string()
    } else {
        format!("SCALE {scale}: {} ticks/step", scale_ticks(scale - 1))
    }
}

/// The hover text of the sampler's per-lane SHUFFLE knob: 255 is the global
/// shuffle, 0 is no swing.
fn shuffle_lane_tip(shuffle: u8) -> String {
    if shuffle == 255 {
        "SHUFFLE 255: global shuffle".to_string()
    } else if shuffle == 0 {
        "SHUFFLE 0: no swing".to_string()
    } else {
        format!("SHUFFLE {shuffle}")
    }
}

/// The hover text of the sampler's common SCALE knob: the 96/64/48/24
/// ticks-per-step divisions; 2 is the 16th-note grid.
fn scale_common_tip(scale: u8) -> String {
    let ticks = scale_ticks(scale);
    if scale == 2 {
        format!("SCALE {scale}: {ticks} ticks/step (16th-note grid)")
    } else {
        format!("SCALE {scale}: {ticks} ticks/step")
    }
}

/// A control of the layout: its row and its place in the layout (`n`). The place is part of
/// its egui ids, so that a skin may show one control twice; the kind is too: the accent knob
/// and accent flag button share the id `tb303_N.accent` (the flag is `tb303_N.accent_flag`).
#[derive(Clone, Copy)]
struct Placed<'a> {
    c: &'a Ctl,
    n: usize,
}

fn gesture(ui: &Ui, p: Placed) -> (egui::Id, Gesture) {
    let id = egui::Id::unique(("gesture", &p.c.kind, &p.c.id, p.n));
    (id, ui.data(|d| d.get_temp(id)).unwrap_or_default())
}

fn hit(ui: &mut Ui, p: Placed, view: &View) -> Response {
    let c = p.c;
    // kit bar prev/next/list: 12-18x14 panel units is a fingertip
    // miss on the phone; the hit rect grows over the strip on both
    // axes (paint unchanged). The overlap into the LCD/list is
    // settled by interact order: the later control wins its edge,
    // so prev keeps its left growth and next/list theirs
    // (Elton, 16/12 22:58: arrow tap, no feedback).
    // growth is one-sided per button: expanding both sides put the
    // next button's center on the list button's expanded edge, and
    // egui gave the tap to the later widget (the list) — the arrow
    // seemed dead. Prev/next grow left into the strip/LCD edge,
    // list grows right; centers stay their own.
    let (grow_l, grow_r, grow_y) = match c.name() {
        "kit_prev" if c.kind == "trigger" => (10.0, 0.0, 7.0),
        "kit_next" if c.kind == "trigger" => (6.0, 0.0, 7.0),
        "kit_list" if c.kind == "trigger" => (0.0, 10.0, 7.0),
        _ => (0.0, 0.0, 0.0),
    };
    ui.interact(
        view.rect(
            c.x - grow_l,
            c.y - grow_y,
            c.w + grow_l + grow_r,
            c.h + 2.0 * grow_y,
        ),
        egui::Id::unique(("hit", &c.kind, &c.id, p.n)),
        Sense::click_and_drag(),
    )
}

/// True on the frame the mouse goes down on the control (the action runs at mouse down).
fn first_press(ui: &Ui, view: &View, p: Placed, r: &Response) -> bool {
    let (id, mut g) = gesture(ui, p);
    let down = r.is_pointer_button_down_on();
    // a quick touch tap can press and release inside one frame (the web
    // page queues both between animation frames): `down` is already
    // false, so the press would be lost and the button would seem stuck
    // (the kit list's V, Elton 14/12) — the click still counts, once:
    // a normal press already fired on its down frame (`g.down`), so its
    // release click must not fire again
    // a finger tap that moves a few pixels is a drag to egui:
    // `clicked()` never fires, and when Android batches press+move+
    // release into one frame `down` is already false too, so the
    // press was lost and the kit arrows seemed dead with no feedback
    // (Elton, 16/12 23:55, APK 2.0.20). A short drag that stops on
    // the control still counts as its tap; a long one is a pan.
    // egui registers no drag either when press and release batch
    // into one frame, so the press origin is the only witness left.
    // Scoped to the kit bar (the strip under it is excluded: it
    // overlaps the whole cluster and would fire with the arrow).
    let batched_tap = p.c.name().starts_with("kit_")
        && p.c.name() != "kit_strip"
        && ui.input(|i| {
            // `press_origin` is already cleared by the batched
            // release; the raw events still carry the press
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    // the control's own rect, not the grown hit rect:
                    // the grown edge overlaps the kit LCD, and a batched
                    // tap there fired both the arrow and the list
                    } if view.rect(p.c.x, p.c.y, p.c.w, p.c.h).contains(*pos)
                )
            })
        });
    let first = (down || r.clicked() || batched_tap) && !g.down;
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
    first
}

impl App {
    /// The computer keyboard (`keys`): a key press acts like a mouse press on its button, a
    /// held repeat button keeps repeating, and the button shows pressed while the key is down.
    /// Auto-repeat events and keys with Ctrl or Cmd (the menu's shortcuts) are ignored, as the
    /// original's handlers do. The keys act on the model's controls by id, whatever the skin
    /// shows.
    pub(crate) fn keyboard(&mut self, ui: &Ui) {
        let (events, now, focused) = ui.input(|i| (i.events.clone(), i.time, i.focused));
        if !focused {
            self.holds.clear();
        }
        for ev in events {
            let egui::Event::Key {
                key,
                physical_key,
                pressed,
                repeat,
                modifiers,
            } = ev
            else {
                continue;
            };
            let k = keys::position(key, physical_key);
            if !pressed {
                self.holds.retain(|h| h.key != k);
                continue;
            }
            if repeat || modifiers.command || modifiers.ctrl {
                continue;
            }
            if let Some(a) = keys::map(k, modifiers.shift, self.key_mode, self.panel.focus) {
                self.act(k, a, now);
            }
        }
        // The held repeat buttons: the held-button schedule of the mouse.
        let mut holds = std::mem::take(&mut self.holds);
        for h in &mut holds {
            if let Some((id, t0, taken)) = &mut h.arrow {
                let total = 1 + behavior::repeat_extra_steps(((now - *t0) * 1000.0) as u32);
                while *taken < total {
                    self.panel.arrow(id);
                    *taken += 1;
                }
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }
        }
        self.holds = holds;
    }

    fn act(&mut self, k: Key, action: Action, now: f64) {
        // (a press without the release before it, e.g. after the window lost the focus)
        self.holds.retain(|h| h.key != k);
        let mut hold = Hold {
            key: k,
            id: None,
            arrow: None,
        };
        match action {
            Action::PlayStop => {
                let id = if self.panel.transport.playing {
                    "transport.stop"
                } else {
                    "transport.play"
                };
                self.panel.press(id, now);
                hold.id = Some(id.into());
            }
            Action::Press(id) => {
                self.panel.press(&id, now);
                hold.id = Some(id);
            }
            Action::Arrow(id) => {
                self.panel.arrow(id);
                hold.id = Some(id.into());
                hold.arrow = Some((id, now, 1));
            }
            Action::Locate(end) => self.panel.locate_loop(end),
            // Up from row 1 goes to row 4 and Down from row 4 to row 1 (`sub_42D1D3`).
            Action::Focus(d) => {
                // five focus rows: the four machines' and the 3-M4T1C row's (the layout's
                // fifth focus bar, row=4); up from the first wraps to the sampler's
                self.panel.focus = (self.panel.focus as i32 + d).rem_euclid(5) as usize
            }
            Action::Tap303(rest) => self.panel.tap_303(self.panel.focus, rest),
            Action::TapDrum(i) => self.panel.tap_drum(self.panel.focus == 2, i),
        }
        self.holds.push(hold);
    }

    /// Whether a computer key that is down holds the button `id` pressed.
    pub fn key_held(&self, id: &str) -> bool {
        self.holds.iter().any(|h| h.id.as_deref() == Some(id))
    }

    /// A click anywhere inside a row gives the row the focus (`sub_42ADBB`); a click on the
    /// logo plays the mod's startup sound.
    pub(crate) fn focus_click(&mut self, ui: &Ui, view: &View, layout: &Layout) {
        let pressed = ui.input(|i| {
            i.pointer
                .button_pressed(egui::PointerButton::Primary)
                .then(|| i.pointer.press_origin())
                .flatten()
        });
        if let Some(p) = pressed {
            // A press on a window, a menu or any other layer over the panel is not the
            // panel's (task-235): a window's close button over the logo played the startup
            // sound, and a click on an Edit menu item moved the focus to the row under it.
            if ui.ctx().layer_id_at(p).is_some_and(|l| l != ui.layer_id()) {
                return;
            }
            let p = view.to_panel(p);
            // a press on the panel takes the focus from the pattern editors (task-290)
            if p.x >= 0.0 && p.y >= 0.0 && p.x < layout.size.x && p.y < layout.size.y {
                self.editor_focus = None;
            }
            if let Some(r) = layout.row_at(p) {
                // a collapsed row takes no focus: its bar has no plate to edit
                // (Module 5, Passo 3; without the flag no row collapses)
                #[cfg(feature = "rack-modular")]
                if self.is_collapsed_row(r) {
                    return;
                }
                self.panel.focus = r;
            }
            // the logo (`sub_42A799`) plays the mod's startup sound, whatever the preference
            // (it sends msg 58 without testing it, 0x42A7D3..0x42A7F1)
            if layout.on_logo(p)
                && let Some(link) = &mut self.link
            {
                link.startup_sound();
            }
        }
    }

    /// The pointer's input on the panel's controls, step strips and instrument hit areas of
    /// `layout` at `view`, in the layout's order (which is the order egui hit-tests them in).
    /// Returns, per control of the layout, whether it shows pressed (the mouse or a computer
    /// key holds it). The plugin's hidden controls take nothing.
    pub(crate) fn panel_input(&mut self, ui: &mut Ui, view: &View, layout: &Layout) -> Vec<bool> {
        if crate::panel_input::kit_list_click(ui, view, layout, &mut self.panel) {
            return vec![false; layout.controls.len()];
        }
        let now = ui.input(|i| i.time);
        let mut pressed = vec![false; layout.controls.len()];
        for (n, c) in layout.controls.iter().enumerate() {
            if !self.hidden(&c.id) && !self.panel.hidden(c) {
                pressed[n] = self.control(ui, view, Placed { c, n }, now);
            }
        }
        self.drum_strips(ui, view, layout);
        self.instrument_selection(ui, view, layout);
        pressed
    }

    /// One control's input; whether it shows pressed.
    fn control(&mut self, ui: &mut Ui, view: &View, p: Placed, now: f64) -> bool {
        let c = p.c;
        match c.kind.as_str() {
            // o nome do kit (LCD) e a faixa de madeira abrem a lista
            // ao toque, igual ao botão V: no APK retrato (cover) o V
            // fica fora do corte e tocar no nome não fazia nada —
            // kits 808/909 "não abrindo" (Elton, 16/12 19:09)
            "lcd" | "kitstrip" if c.name().starts_with("kit_") => {
                let r = hit(ui, p, view);
                if first_press(ui, view, p, &r) {
                    self.panel.press(&c.id, now);
                }
                r.is_pointer_button_down_on()
            }
            // display only; the 808's mod window takes no input of its own (its press gives the
            // row the focus, as any press in a row does)
            "area" | "steps" | "display" | "led" | "meter" | "modview" | "label" | "kit"
            | "lcd" | "kitstrip" => false,
            "knob" | "lfoknob" | "slider" => {
                self.knob(ui, view, p);
                false
            }
            "fader" => {
                self.fader(ui, view, p);
                false
            }
            // A collapsed bar's button (Module 5, Passo 3): a primary click expands
            // the row or module again (the menu's Collapse toggles the same way).
            // Never `Panel::press`: the button is not a machine control, and the
            // press would have nowhere to go (the row's controls are not in the
            // layout while it is collapsed).
            "collapse" => {
                #[cfg(feature = "rack-modular")]
                {
                    let r = hit(ui, p, view);
                    if r.clicked()
                        && let Some(owner) = self.owner_for_section(&c.section)
                    {
                        self.toggle_collapse(owner);
                    }
                }
                false
            }
            kind => {
                let r = hit(ui, p, view);
                let down = r.is_pointer_button_down_on() || self.key_held(&c.id);
                match kind {
                    "repeat" | "wind" => self.repeat(ui, p, &r),
                    // The MIX column's activity LED mutes its channel, the C key flips
                    // its dedicated compressor (the ORB-338X fork's).
                    "chanled" | "ccompkey" => {
                        if first_press(ui, view, p, &r) {
                            // The RNDM button opens the GENERATE menu, not a panel control:
                            // `Panel::press` has nothing for it. Works as soon as the button
                            // exists in the layout (post-merge); until then the menu anchors
                            // to the `edit_step` display.
                            if let Some(k) = crate::generate::synth_of(&c.id) {
                                self.toggle_generate(Some(k));
                            } else {
                                self.panel.press(&c.id, now);
                            }
                        }
                    }
                    // A sound's SOLO or MUTE lamp: a click flips it (the ORB-338X
                    // fork's drum lamps).
                    "sololed" => {
                        if first_press(ui, view, p, &r) {
                            self.panel.press(&c.id, now);
                        }
                    }
                    // The LFO mode button's left half toggles the tempo sync, the right
                    // half flips the wave (the ORB-338X fork's `lfo.rs`).
                    "lfomode" => {
                        if first_press(ui, view, p, &r) {
                            let half = u8::from(
                                r.interact_pointer_pos()
                                    .map(|pos| view.to_panel(pos).x)
                                    .unwrap_or(0.0)
                                    > c.x + c.w / 2.0,
                            );
                            self.panel.press_lfo_mode(&c.id, half);
                        }
                    }
                    // A step LED chooses the edit step (the ORB-338X fork's `model.rs`).
                    "stepled" => {
                        if first_press(ui, view, p, &r)
                            && let Some(i) = c
                                .name()
                                .strip_prefix("stepled")
                                .and_then(|n| n.parse::<usize>().ok())
                                .filter(|&i| (1..=16).contains(&i))
                        {
                            let k = crate::model::index_of(&c.section, "tb303_")
                                .unwrap_or(0)
                                .min(1);
                            self.panel.synth[k].choose_edit_step(i - 1);
                        }
                    }
                    "switch" | "toggle" | "radio" | "trigger" | "grid" => {
                        if first_press(ui, view, p, &r) {
                            // RNDM opens the GENERATE menu of its 303 (the hook; the
                            // menu is the other front's — here the state only flips).
                            if c.name() == "generate" {
                                self.toggle_generate(crate::model::index_of(&c.section, "tb303_"));
                            } else {
                                self.panel.press(&c.id, now);
                            }
                        }
                        // a plugin's pattern drag-out (task-203); nothing in the standalone app
                        if kind == "grid" {
                            self.drag_out(ui, c, &r);
                        }
                    }
                    // A click anywhere on a two-position switch flips the position it shows.
                    "hswitch" | "vswitch" if first_press(ui, view, p, &r) => {
                        let v = 1 - self.panel.switch_position(&c.id);
                        self.panel.set_switch(&c.id, v);
                    }
                    _ => {}
                }
                down
            }
        }
    }

    /// Repeat and wind buttons: one step at mouse down, then the held-button schedule.
    fn repeat(&mut self, ui: &Ui, p: Placed, r: &Response) {
        let c = p.c;
        let (id, mut g) = gesture(ui, p);
        let down = r.is_pointer_button_down_on();
        let time = ui.input(|i| i.time);
        if down && !g.down {
            g.t0 = time;
            g.taken = 0;
        }
        g.down = down;
        if down {
            let t = ((time - g.t0) * 1000.0) as u32;
            let total = 1 + behavior::repeat_extra_steps(t);
            while g.taken < total {
                self.panel.arrow(&c.id);
                g.taken += 1;
            }
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
        ui.data_mut(|d| d.insert_temp(id, g));
    }

    /// The MIDI Learn right-click menu of a knob or fader (the plugin's
    /// editor; the standalone's embed has no learn, so no menu): Learn
    /// arms the capture, the binding shows, and it can be removed.
    /// True when the control has a learn menu.
    fn learn_menu(&mut self, r: &egui::Response, id: &str) -> bool {
        let Some(embed) = self.embed() else {
            return false;
        };
        let Some(control) = embed.learn_control(id) else {
            return false;
        };
        let id = id.to_string();
        r.context_menu(|ui| {
            ui.label(&control.name);
            if control.armed {
                ui.label("Mova um controle MIDI…");
                if ui.button("Cancelar").clicked() {
                    if let Some(embed) = self.embed() {
                        embed.learn_disarm();
                    }
                    ui.close();
                }
            } else {
                if ui.button("MIDI Learn").clicked() {
                    if let Some(embed) = self.embed() {
                        embed.learn_arm(&id);
                    }
                    ui.close();
                }
                if let Some((channel, cc)) = control.bound {
                    ui.label(format!("CC {cc} no canal {channel}"));
                    if ui.button("Remover MIDI Learn").clicked() {
                        if let Some(embed) = self.embed() {
                            embed.learn_clear(&id);
                        }
                        ui.close();
                    }
                }
            }
        });
        true
    }

    /// A knob: a vertical drag over the skin's `span` for the full range (5 times with Shift
    /// held at mouse down), no jump; a double click resets it.
    fn knob(&mut self, ui: &mut Ui, view: &View, placed: Placed) {
        let c = placed.c;
        let r = hit(ui, placed, view);
        let (id, mut g) = gesture(ui, placed);
        let down = r.is_pointer_button_down_on();
        if r.hovered() || down {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if down {
            // A MIX column knob holds its canonical id, so the engine's adopts of it
            // (which carry the canonical id) do not fight the drag.
            self.panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
            if !g.down {
                // Mouse down grabs the knob where it is (no jump); Shift now means fine.
                g.p0 = self.panel.knob(&c.id);
                g.y0 = press_origin(ui, view).map_or(0.0, |p| p.y);
                g.fine = ui.input(|i| i.modifiers.shift);
            }
            if let Some(p) = pointer(ui, view) {
                let v = behavior::knob_drag(g.p0, g.y0, p.y, c.knob_span(), g.fine);
                self.panel.set_knob(&c.id, v);
            }
        }
        g.down = down;
        ui.data_mut(|d| d.insert_temp(id, g));
        // A double click sets the knob to its value in a new empty song (docs/ui_spec.md
        // section 2); the demo panel has no link and no such song.
        if r.double_clicked()
            && let Some(v) = self.link.as_ref().and_then(|l| l.knob_default(&c.id))
        {
            self.panel
                .set_knob(&c.id, behavior::knob_from_engine(v as i32));
        }
        // The 707's FLAM TYPE selector: a right-click on the sampler's FLAM knob
        // cycles the pattern's flam type (0 = the legacy FLAM knob, 1..=9 the ms
        // table), so the type is reachable without a new control. In the
        // plugin the right-click is the MIDI Learn menu instead (the flam
        // type stays reachable in the standalone).
        if !self.learn_menu(&r, &c.id) && c.id == "ondamoler.flam" && r.secondary_clicked() {
            self.panel.cycle_sampler_flam_type();
        }
        // The flam type has no knob of its own, so hovering the FLAM knob shows
        // the active type (QC D2: the type was invisible anywhere on screen).
        // The F2 knobs have no printed label, so hovering each shows its name
        // and the selected lane's value (the per-lane knobs follow the selected
        // lane, as the drag does; the live verification found them unlabeled).
        // One `if` chain: `on_hover_text` takes the response by value, so only
        // one tooltip may be set per knob (a knob has exactly one id).
        if c.id == "ondamoler.flam" {
            r.on_hover_text(flam_type_tip(self.panel.sampler_flam_type()));
        } else if c.id == crate::model::SAMPLER_LAST_STEP {
            let lane = self.panel.sampler_inst.saturating_sub(1);
            r.on_hover_text(last_step_tip(self.panel.sampler_last_step(lane)));
        } else if c.id == crate::model::SAMPLER_SCALE_LANE {
            let lane = self.panel.sampler_inst.saturating_sub(1);
            r.on_hover_text(scale_lane_tip(self.panel.sampler_scale_lane(lane)));
        } else if c.id == crate::model::SAMPLER_SHUFFLE_LANE {
            let lane = self.panel.sampler_inst.saturating_sub(1);
            r.on_hover_text(shuffle_lane_tip(self.panel.sampler_shuffle_lane(lane)));
        } else if c.id == crate::model::SAMPLER_SCALE_COMMON {
            r.on_hover_text(scale_common_tip(self.panel.sampler_scale_common()));
        }
    }

    /// A fader: a press off the handle jumps the handle's center to the pointer, then the
    /// handle follows the drag (the skin's track and handle).
    fn fader(&mut self, ui: &mut Ui, view: &View, placed: Placed) {
        let c = placed.c;
        let r = hit(ui, placed, view);
        let (id, mut g) = gesture(ui, placed);
        let f = c.fader();
        let down = r.is_pointer_button_down_on();
        if down {
            // A MIX column fader holds its canonical id (see `knob`).
            self.panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
            if !g.down {
                let y = press_origin(ui, view).map_or(0.0, |p| p.y) - c.y;
                let p = self.panel.fader(&c.id);
                if !behavior::fader_on_handle(p, y, &f) {
                    self.panel.set_fader(&c.id, behavior::fader_jump(y, &f));
                }
                g.p0 = self.panel.fader(&c.id);
                g.y0 = y + c.y;
            }
            if let Some(p) = pointer(ui, view) {
                self.panel
                    .set_fader(&c.id, behavior::fader_drag(g.p0, g.y0, p.y, &f));
            }
        }
        g.down = down;
        ui.data_mut(|d| d.insert_temp(id, g));
        self.learn_menu(&r, &c.id);
    }

    /// The step strips of the two drum machines and the 3-M4T1C: press sets the step to
    /// the opposite (808) or the cycled value (909, sampler) and a drag paints every
    /// crossed step with that value.
    fn drum_strips(&mut self, ui: &mut Ui, view: &View, layout: &Layout) {
        for (n, s) in layout.strips.iter().enumerate() {
            let is808 = s.section == "tr808";
            let is_sampler = s.section == "ondamoler";
            let rect = view.rect(s.x, s.y, s.w, s.h);
            // keyed by the place in the layout too, so that a skin may show a strip twice
            let r = ui.interact(
                rect,
                egui::Id::unique(("hit", "strip", &s.id, n)),
                Sense::click_and_drag(),
            );
            let gid = egui::Id::unique(("gesture", "strip", &s.id, n));
            let mut g: Gesture = ui.data(|d| d.get_temp(gid)).unwrap_or_default();
            let down = r.is_pointer_button_down_on();
            if down {
                let Some(p) = (if g.down {
                    pointer(ui, view)
                } else {
                    press_origin(ui, view)
                }) else {
                    continue;
                };
                if let Some(step) = behavior::strip_step(s.x, s.cell(), p.x) {
                    let step = step as i32;
                    if !g.down {
                        g.new_value = if is808 {
                            u8::from(!self.panel.steps808[self.panel.inst808][step as usize])
                        } else if is_sampler {
                            // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                            let m = ui.input(|i| behavior::step_mods(i.modifiers));
                            self.panel.step_sampler_new_value(step as usize, m)
                        } else {
                            // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                            let m = ui.input(|i| behavior::step_mods(i.modifiers));
                            self.panel.step909_new_value(step as usize, m)
                        };
                        g.last_step = step;
                    }
                    // Every step crossed since the last frame.
                    let (a, b) = (g.last_step.min(step), g.last_step.max(step));
                    for s in a..=b {
                        if is808 {
                            self.panel.set_step808(s as usize, g.new_value != 0);
                        } else if is_sampler {
                            self.panel.set_step_sampler(s as usize, g.new_value);
                        } else {
                            self.panel.set_step909(s as usize, g.new_value);
                        }
                    }
                    g.last_step = step;
                }
            }
            g.down = down;
            ui.data_mut(|d| d.insert_temp(gid, g));
            // The 707's right-click on a sampler step cycles its sub-step type
            // (plain -> doubles -> triples -> quadruples -> plain), colored by
            // type; the left-click drag above keeps painting hit values.
            if is_sampler
                && r.secondary_clicked()
                && let Some(p) = r.interact_pointer_pos().map(|p| view.to_panel(p))
                && let Some(step) = behavior::strip_step(s.x, s.cell(), p.x)
            {
                self.panel.cycle_sampler_sub_step(step);
            }
        }
    }

    /// The drum machines' legends and name rows select the instrument; dragging keeps
    /// selecting, over all of the machine's hit areas.
    fn instrument_selection(&mut self, ui: &mut Ui, view: &View, layout: &Layout) {
        for (n, a) in layout.selects.iter().enumerate() {
            let rect = view.rect(a.x, a.y, a.w, a.h);
            let r = ui.interact(
                rect,
                egui::Id::unique(("hit", "select", &a.id, n)),
                Sense::click_and_drag(),
            );
            if !r.is_pointer_button_down_on() {
                continue;
            }
            let Some(p) = pointer(ui, view) else {
                continue;
            };
            if let Some(i) = layout.select_hit(&a.section, p) {
                self.panel.select_instrument(a.section == "tr808", i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flam_type_tip_names_the_type_and_its_ms() {
        assert_eq!(flam_type_tip(0), "FLAM TYPE 0: legacy FLAM knob");
        assert_eq!(flam_type_tip(1), "FLAM TYPE 1: 0 ms");
        assert_eq!(flam_type_tip(2), "FLAM TYPE 2: 20 ms");
        assert_eq!(flam_type_tip(9), "FLAM TYPE 9: 48 ms");
    }

    #[test]
    fn f2_knob_tips_name_the_knob_and_its_value() {
        assert_eq!(last_step_tip(15), "LAST STEP 15: full row");
        assert_eq!(last_step_tip(4), "LAST STEP 4: 5 steps");
        assert_eq!(last_step_tip(0), "LAST STEP 0: 1 step");
        assert_eq!(scale_lane_tip(0), "SCALE 0: inherits the common");
        assert_eq!(scale_lane_tip(2), "SCALE 2: 64 ticks/step");
        assert_eq!(scale_lane_tip(3), "SCALE 3: 48 ticks/step");
        assert_eq!(shuffle_lane_tip(255), "SHUFFLE 255: global shuffle");
        assert_eq!(shuffle_lane_tip(0), "SHUFFLE 0: no swing");
        assert_eq!(shuffle_lane_tip(128), "SHUFFLE 128");
        assert_eq!(
            scale_common_tip(2),
            "SCALE 2: 48 ticks/step (16th-note grid)"
        );
        assert_eq!(scale_common_tip(0), "SCALE 0: 96 ticks/step");
    }
}
