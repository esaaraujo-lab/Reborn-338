//! The panel input for a live rack: one of the two Reborn instances, drawn
//! with the skin and driven by touch/mouse.
//!
//! This is the shared rack input the Live app uses for each instance: it
//! turns a [`Panel`] + [`Link`] into the pressed states the skin paints,
//! with the deck-salted input ids (the `deck` in the names is the A/B
//! slot — the audio slot + the egui id salt — not a DJ deck). The DJ view
//! is gone; this module is what survives of it, because a live rack is
//! drawn exactly the same way the DJ view drew its second rack.
//!
//! Touch selects the voice/lane: a tap on a rack row selects that row as
//! the instance's focus, and a tap on a drum legend selects that voice
//! ([`deck_panel_input`]).

use std::time::Duration;

use egui::{Pos2, Response, Sense, Ui};

use orb_player::live_mix::SideId;

use crate::app::View;
use crate::behavior;
use crate::link::Link;
use crate::model::Panel;
use crate::skin::{Ctl, Layout};

/// The A/B slot's name, for the egui id salt.
fn id_name(id: SideId) -> &'static str {
    match id {
        SideId::A => "A",
        SideId::B => "B",
    }
}

/// The kit list overlay's input: when open, a click on a row chooses
/// that kit, the wheel and a drag scroll the long catalog, and the
/// frame's other controls take nothing. Returns true when the input was
/// consumed. Geometry shared with the paint (`kit_list_window`).
pub fn kit_list_click(ui: &mut Ui, view: &View, layout: &Layout, panel: &mut Panel) -> bool {
    // the 808/909 kit list (Elton, 14/12) shares the 707's overlay input
    if let Some(machine) = panel.drum_kit_list {
        let catalog = crate::drum_kits::catalog_with(&[&panel.drum_kit[0], &panel.drum_kit[1]]);
        let names: Vec<&str> = catalog.iter().map(|e| e.name.as_str()).collect();
        return kit_rows_click(
            ui,
            view,
            layout,
            panel,
            &names,
            ["tr808.kit_name", "tr909.kit_name"][machine],
            true,
            machine,
        );
    }
    if !panel.sampler_kit_list {
        return false;
    }
    let catalog = crate::kit_library::catalog();
    let names: Vec<&str> = catalog.iter().map(|e| e.name.as_str()).collect();
    kit_rows_click(
        ui,
        view,
        layout,
        panel,
        &names,
        "ondamoler.kit_name",
        false,
        0,
    )
}

#[allow(clippy::too_many_arguments)]
fn kit_rows_click(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    catalog: &[&str],
    anchor: &str,
    drum: bool,
    machine: usize,
) -> bool {
    let scroll = if drum {
        panel.drum_kit_list_scroll
    } else {
        panel.sampler_kit_list_scroll
    };
    let Some((x, y, w, item_h, first, visible)) =
        crate::skin::svg::kit_list_window_at(layout, catalog.len(), scroll, anchor)
    else {
        return false;
    };
    if drum {
        panel.drum_kit_list_scroll = first;
    } else {
        panel.sampler_kit_list_scroll = first;
    }
    let rect = view.rect(x, y, w, item_h * visible as f32);
    // the wheel over the list scrolls it (rows, not pixels)
    let wheel = ui.input(|i| {
        i.pointer
            .hover_pos()
            .filter(|p| rect.contains(*p))
            .map(|_| i.smooth_scroll_delta.y)
            .unwrap_or(0.0)
    });
    if wheel != 0.0 {
        let rows = (wheel / (item_h * view.scale.max(0.1))).round() as i32;
        let rows = if rows == 0 {
            wheel.signum() as i32
        } else {
            rows
        };
        scroll_kit_rows(panel, catalog.len(), visible, -rows, drum);
        return true;
    }
    let list_id = egui::Id::unique(("kit_list", x as i32, y as i32));
    let r = ui.interact(rect, list_id, Sense::click_and_drag());
    // How far the finger travelled in this gesture, tracked here:
    // egui's `total_drag_delta` is None on the release frame (the
    // widget is no longer dragged and the press origin is cleared),
    // so reading it there always gave zero and EVERY scroll release
    // chose the row under the finger and closed the list — only the
    // first page could ever be chosen from (Elton, 17/12 09:23).
    let gid = list_id.with("travel");
    let mut gesture: (Pos2, f32, bool) = ui
        .data(|d| d.get_temp(gid))
        .unwrap_or((Pos2::ZERO, 0.0, false));
    ui.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } if rect.contains(*pos) => gesture = (*pos, 0.0, false),
                egui::Event::PointerMoved(pos)
                | egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } => gesture.1 = gesture.1.max(gesture.0.distance(*pos)),
                _ => {}
            }
        }
    });
    if r.dragged() {
        let total = ui
            .input(|i| i.pointer.total_drag_delta())
            .map(|d| d.length())
            .unwrap_or(0.0);
        gesture.1 = gesture.1.max(total);
        gesture.2 = true;
    }
    ui.data_mut(|d| d.insert_temp(gid, gesture));
    let travel = gesture.1;
    // a phone tap often moves a few pixels: egui calls it a drag and
    // clicked() never fires, so the kit choice did nothing (Elton,
    // 15/12). A short drag that stops chooses the row under the finger;
    // a long one was a scroll: lifting the finger keeps the list open
    // at the scrolled page, choosing nothing.
    if r.drag_stopped() && travel >= item_h * view.scale.max(0.1) {
        // a scroll batched into one frame (press+move+release) never
        // had a dragged frame to scroll in: apply it now, once
        if !gesture.2
            && let Some(pos) = r.interact_pointer_pos()
        {
            let rows =
                (-(pos.y - gesture.0.y) / view.scale.max(0.1) / item_h).round() as i32;
            scroll_kit_rows(panel, catalog.len(), visible, rows, drum);
        }
        return true;
    }
    if r.drag_stopped()
        && let Some(pos) = r.interact_pointer_pos()
    {
        let p = view.to_panel(pos);
        let i = first + ((p.y - y) / item_h).floor().max(0.0) as usize;
        if let Some(name) = catalog.get(i) {
            let name = (*name).to_string();
            if drum {
                panel.choose_drum_kit(machine, &name);
            } else {
                panel.choose_sampler_kit(&name);
            }
            // the choice is an event the next frame consumes: ask for
            // that frame, or a stopped rack on Android may not redraw
            // and the kit never starts loading
            ui.ctx().request_repaint();
            return true;
        }
    }
    if r.dragged() {
        // a touch drag scrolls by whole rows, the remainder kept
        let drag = if drum {
            &mut panel.drum_kit_list_drag
        } else {
            &mut panel.sampler_kit_list_drag
        };
        *drag -= r.drag_delta().y / view.scale.max(0.1);
        let rows = (*drag / item_h).trunc() as i32;
        if rows != 0 {
            *drag -= rows as f32 * item_h;
            scroll_kit_rows(panel, catalog.len(), visible, rows, drum);
        }
        return true;
    }
    if r.clicked() {
        if let Some(pos) = r.interact_pointer_pos() {
            let p = view.to_panel(pos);
            let i = first + ((p.y - y) / item_h).floor().max(0.0) as usize;
            if let Some(name) = catalog.get(i) {
                let name = (*name).to_string();
                if drum {
                    panel.choose_drum_kit(machine, &name);
                } else {
                    panel.choose_sampler_kit(&name);
                }
                // the choice is an event the next frame consumes: ask for
                // that frame, or a stopped rack on Android may not redraw
                // and the kit never starts loading
                ui.ctx().request_repaint();
                return true;
            }
        }
        close_kit_rows(panel, drum);
        return true;
    }
    // a press elsewhere closes the list and takes nothing else this
    // frame; the layer check stays outside `ui.input`: that closure
    // holds the Context's write lock, and `layer_id_at` takes a read
    // lock of the same parking_lot RwLock — reentrant, it parks, and
    // wasm cannot park ("Parking not supported on this platform",
    // the web crash of 13/12)
    let press = ui.input(|i| {
        i.pointer
            .button_pressed(egui::PointerButton::Primary)
            .then(|| i.pointer.press_origin())
            .flatten()
    });
    let pressed_outside =
        press.is_some_and(|p| !rect.contains(p) && ui.ctx().layer_id_at(p) == Some(ui.layer_id()));
    if pressed_outside {
        close_kit_rows(panel, drum);
        return true;
    }
    false
}

fn close_kit_rows(panel: &mut Panel, drum: bool) {
    if drum {
        panel.drum_kit_list = None;
    } else {
        panel.sampler_kit_list = false;
    }
}

/// Scroll the kit list by `rows` (positive: down the catalog), clamped.
fn scroll_kit_rows(panel: &mut Panel, total: usize, visible: usize, rows: i32, drum: bool) {
    let max = total.saturating_sub(visible) as i32;
    let scroll = if drum {
        &mut panel.drum_kit_list_scroll
    } else {
        &mut panel.sampler_kit_list_scroll
    };
    *scroll = (*scroll as i32 + rows).clamp(0, max.max(0)) as usize;
}

pub fn deck_panel_input(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    mut link: Option<&mut Link>,
    id: SideId,
) -> Vec<bool> {
    if kit_list_click(ui, view, layout, panel) {
        return vec![false; layout.controls.len()];
    }
    let now = ui.input(|i| i.time);
    let mut pressed = vec![false; layout.controls.len()];
    for (n, c) in layout.controls.iter().enumerate() {
        if !panel.hidden(c) {
            pressed[n] = deck_control(
                ui,
                view,
                Placed { c, n, deck: id },
                now,
                panel,
                link.as_deref_mut(),
            );
        }
    }
    deck_strips(ui, view, layout, panel, id);
    deck_instrument_selection(ui, view, layout, panel, id);
    deck_focus_tap(ui, view, layout, panel, link);
    pressed
}

/// A control of the deck's rack, in the layout's order (which is the
/// order egui hit-tests them in). Returns whether it shows pressed.
fn deck_control(
    ui: &mut Ui,
    view: &View,
    p: Placed,
    now: f64,
    panel: &mut Panel,
    link: Option<&mut Link>,
) -> bool {
    let c = p.c;
    match c.kind.as_str() {
        // o nome do kit (LCD) e a faixa de madeira abrem a lista ao
        // toque, igual ao botão V: no APK retrato o V fica fora do
        // corte do cover e tocar no nome não fazia nada (Elton,
        // 16/12 19:09, kits 808/909 "não abrindo")
        "lcd" | "kitstrip" if c.name().starts_with("kit_") => {
            let r = hit(ui, p, view);
            if first_press(ui, view, p, &r) {
                panel.press(&c.id, now);
            }
            r.is_pointer_button_down_on()
        }
        "area" | "steps" | "display" | "led" | "meter" | "modview" | "label" | "kit" | "lcd"
        | "kitstrip" => false,
        "knob" | "lfoknob" | "slider" => {
            deck_knob(ui, view, p, panel, link);
            false
        }
        "fader" => {
            deck_fader(ui, view, p, panel);
            false
        }
        // the menu's Collapse toggles the same way; the deck has no owner
        "collapse" => false,
        kind => {
            let r = hit(ui, p, view);
            let down = r.is_pointer_button_down_on();
            match kind {
                "repeat" | "wind" => deck_repeat(ui, p, &r, panel),
                // the MIX column's activity LED mutes its channel, the C
                // key flips its dedicated compressor (the ORB-338X fork's)
                "chanled" | "ccompkey" | "sololed" => {
                    if first_press(ui, view, p, &r) {
                        panel.press(&c.id, now);
                    }
                }
                // the LFO mode button's left half toggles the tempo sync,
                // the right half flips the wave (the ORB-338X fork's `lfo.rs`)
                "lfomode" => {
                    if first_press(ui, view, p, &r) {
                        let half = u8::from(
                            r.interact_pointer_pos()
                                .map(|pos| view.to_panel(pos).x)
                                .unwrap_or(0.0)
                                > c.x + c.w / 2.0,
                        );
                        panel.press_lfo_mode(&c.id, half);
                    }
                }
                // a step LED chooses the edit step (the ORB-338X fork's `model.rs`)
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
                        panel.synth[k].choose_edit_step(i - 1);
                    }
                }
                "switch" | "toggle" | "radio" | "trigger" | "grid" => {
                    if first_press(ui, view, p, &r) {
                        // the GENERATE menu stays with the main rack: here
                        // the button only flips the panel state
                        panel.press(&c.id, now);
                    }
                }
                // a click anywhere on a two-position switch flips the
                // position it shows
                "hswitch" | "vswitch" if first_press(ui, view, p, &r) => {
                    let v = 1 - panel.switch_position(&c.id);
                    panel.set_switch(&c.id, v);
                }
                _ => {}
            }
            down
        }
    }
}

/// A knob: a vertical drag over the skin's `span` for the full range (5
/// times with Shift held at mouse down), no jump; a double click resets
/// it to its value in a new empty song.
fn deck_knob(ui: &mut Ui, view: &View, placed: Placed, panel: &mut Panel, link: Option<&mut Link>) {
    let c = placed.c;
    let r = hit(ui, placed, view);
    let (id, mut g) = gesture(ui, placed);
    let down = r.is_pointer_button_down_on();
    if r.hovered() || down {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if down {
        // a MIX column knob holds its canonical id, so the engine's adopts
        // of it (which carry the canonical id) do not fight the drag
        panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
        if !g.down {
            // mouse down grabs the knob where it is (no jump); Shift now
            // means fine
            g.p0 = panel.knob(&c.id);
            g.y0 = press_origin(ui, view).map_or(0.0, |p| p.y);
            g.fine = ui.input(|i| i.modifiers.shift);
        }
        if let Some(p) = pointer(ui, view) {
            let v = behavior::knob_drag(g.p0, g.y0, p.y, c.knob_span(), g.fine);
            panel.set_knob(&c.id, v);
        }
    }
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
    if r.double_clicked()
        && let Some(v) = link.as_deref().and_then(|l| l.knob_default(&c.id))
    {
        panel.set_knob(&c.id, behavior::knob_from_engine(v as i32));
    }
}

/// A fader: a press off the handle jumps the handle's center to the
/// pointer, then the handle follows the drag (the skin's track and
/// handle).
fn deck_fader(ui: &mut Ui, view: &View, placed: Placed, panel: &mut Panel) {
    let c = placed.c;
    let r = hit(ui, placed, view);
    let (id, mut g) = gesture(ui, placed);
    let f = c.fader();
    let down = r.is_pointer_button_down_on();
    if down {
        // a MIX column fader holds its canonical id (see `deck_knob`)
        panel.held = Some(crate::model::mix_target(&c.id).unwrap_or_else(|| c.id.clone()));
        if !g.down {
            let y = press_origin(ui, view).map_or(0.0, |p| p.y) - c.y;
            let p = panel.fader(&c.id);
            if !behavior::fader_on_handle(p, y, &f) {
                panel.set_fader(&c.id, behavior::fader_jump(y, &f));
            }
            g.p0 = panel.fader(&c.id);
            g.y0 = y + c.y;
        }
        if let Some(p) = pointer(ui, view) {
            panel.set_fader(&c.id, behavior::fader_drag(g.p0, g.y0, p.y, &f));
        }
    }
    g.down = down;
    ui.data_mut(|d| d.insert_temp(id, g));
}

/// Repeat and wind buttons: one step at mouse down, then the held-button
/// schedule.
fn deck_repeat(ui: &Ui, p: Placed, r: &Response, panel: &mut Panel) {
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
            panel.arrow(&c.id);
            g.taken += 1;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
    ui.data_mut(|d| d.insert_temp(id, g));
}

/// The step strips of the two drum machines and the 3-M4T1C: press sets
/// the step to the opposite (808) or the cycled value (909, sampler) and
/// a drag paints every crossed step with that value.
fn deck_strips(ui: &mut Ui, view: &View, layout: &Layout, panel: &mut Panel, deck: SideId) {
    for (n, s) in layout.strips.iter().enumerate() {
        let is808 = s.section == "tr808";
        let is_sampler = s.section == "ondamoler";
        let rect = view.rect(s.x, s.y, s.w, s.h);
        // keyed by the deck too, so a skin may show a strip twice
        let r = ui.interact(
            rect,
            egui::Id::unique(("dj-hit", "strip", id_name(deck), &s.id, n)),
            Sense::click_and_drag(),
        );
        let gid = egui::Id::unique(("dj-gesture", "strip", id_name(deck), &s.id, n));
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
                        u8::from(!panel.steps808[panel.inst808][step as usize])
                    } else if is_sampler {
                        // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                        let m = ui.input(|i| behavior::step_mods(i.modifiers));
                        panel.step_sampler_new_value(step as usize, m)
                    } else {
                        // Cmd and Option on macOS, Ctrl and Alt elsewhere (task-281)
                        let m = ui.input(|i| behavior::step_mods(i.modifiers));
                        panel.step909_new_value(step as usize, m)
                    };
                    g.last_step = step;
                }
                // every step crossed since the last frame
                let (a, b) = (g.last_step.min(step), g.last_step.max(step));
                for s in a..=b {
                    if is808 {
                        panel.set_step808(s as usize, g.new_value != 0);
                    } else if is_sampler {
                        panel.set_step_sampler(s as usize, g.new_value);
                    } else {
                        panel.set_step909(s as usize, g.new_value);
                    }
                }
                g.last_step = step;
            }
        }
        g.down = down;
        ui.data_mut(|d| d.insert_temp(gid, g));
    }
}

/// The drum machines' legends and name rows select the instrument (D-BCD-1:
/// the voice/lane is chosen by touch in the live rack); dragging keeps
/// selecting, over all of the machine's hit areas.
fn deck_instrument_selection(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    deck: SideId,
) {
    for (n, a) in layout.selects.iter().enumerate() {
        let rect = view.rect(a.x, a.y, a.w, a.h);
        let r = ui.interact(
            rect,
            egui::Id::unique(("dj-hit", "select", id_name(deck), &a.id, n)),
            Sense::click_and_drag(),
        );
        if !r.is_pointer_button_down_on() {
            continue;
        }
        let Some(p) = pointer(ui, view) else {
            continue;
        };
        if let Some(i) = layout.select_hit(&a.section, p) {
            panel.select_instrument(a.section == "tr808", i);
        }
    }
}

/// A click anywhere inside a row gives the row the focus (D-BCD-1: the
/// voice/lane is chosen by touch in the live rack) — the deck's `focus_click`.
fn deck_focus_tap(
    ui: &Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    link: Option<&mut Link>,
) {
    let pressed = ui.input(|i| {
        i.pointer
            .button_pressed(egui::PointerButton::Primary)
            .then(|| i.pointer.press_origin())
            .flatten()
    });
    if let Some(p) = pressed {
        // a press on a window, a menu or any other layer over the panel is
        // not the panel's (task-235)
        if ui.ctx().layer_id_at(p).is_some_and(|l| l != ui.layer_id()) {
            return;
        }
        let p = view.to_panel(p);
        if let Some(r) = layout.row_at(p) {
            panel.focus = r;
        }
        // the logo plays the mod's startup sound, whatever the preference
        if layout.on_logo(p)
            && let Some(link) = link
        {
            link.startup_sound();
        }
    }
}

/// A control of the layout, with its index and its deck (the deck tags
/// the egui ids, so the two racks never collide).
#[derive(Clone, Copy)]
struct Placed<'a> {
    c: &'a Ctl,
    n: usize,
    deck: SideId,
}

/// A drag's state, kept in egui's temp data between frames.
#[derive(Clone, Copy, Default)]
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

fn gesture(ui: &Ui, p: Placed) -> (egui::Id, Gesture) {
    let id = egui::Id::unique(("dj-gesture", id_name(p.deck), &p.c.kind, &p.c.id, p.n));
    (id, ui.data(|d| d.get_temp(id)).unwrap_or_default())
}

fn hit(ui: &mut Ui, p: Placed, view: &View) -> Response {
    let c = p.c;
    // kit bar prev/next/list: 12-18x14 panel units is a fingertip
    // miss on the phone; the hit rect grows vertically over the
    // strip (paint unchanged), neighbours keep their own x range
    let grow = if c.name().starts_with("kit_") && c.kind == "trigger" {
        7.0
    } else {
        0.0
    };
    ui.interact(
        view.rect(c.x, c.y - grow, c.w, c.h + 2.0 * grow),
        egui::Id::unique(("dj-hit", id_name(p.deck), &c.kind, &c.id, p.n)),
        Sense::click_and_drag(),
    )
}

/// True on the frame the mouse goes down on the control (the action runs
/// at mouse down).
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

/// The pointer's position in panel coordinates, or nothing when it left
/// the window.
fn pointer(ui: &mut Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.latest_pos())
        .map(|p| view.to_panel(p))
}

/// The position the current press started at, in panel coordinates.
fn press_origin(ui: &mut Ui, view: &View) -> Option<Pos2> {
    ui.input(|i| i.pointer.press_origin())
        .map(|p| view.to_panel(p))
}
