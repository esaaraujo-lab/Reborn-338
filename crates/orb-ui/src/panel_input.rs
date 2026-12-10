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

use orb_player::dj::DeckId;

use crate::app::View;
use crate::behavior;
use crate::link::Link;
use crate::model::Panel;
use crate::skin::{Ctl, Layout};

/// The A/B slot's name, for the egui id salt.
fn id_name(id: DeckId) -> &'static str {
    match id {
        DeckId::A => "A",
        DeckId::B => "B",
    }
}

pub fn deck_panel_input(
    ui: &mut Ui,
    view: &View,
    layout: &Layout,
    panel: &mut Panel,
    mut link: Option<&mut Link>,
    id: DeckId,
) -> Vec<bool> {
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
        "area" | "steps" | "display" | "led" | "meter" | "modview" | "label" | "kit" => false,
        "knob" | "lfoknob" => {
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
                    if first_press(ui, p, &r) {
                        panel.press(&c.id, now);
                    }
                }
                // the LFO mode button's left half toggles the tempo sync,
                // the right half flips the wave (the ORB-338X fork's `lfo.rs`)
                "lfomode" => {
                    if first_press(ui, p, &r) {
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
                    if first_press(ui, p, &r)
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
                    if first_press(ui, p, &r) {
                        // the GENERATE menu stays with the main rack: here
                        // the button only flips the panel state
                        panel.press(&c.id, now);
                    }
                }
                // a click anywhere on a two-position switch flips the
                // position it shows
                "hswitch" | "vswitch" if first_press(ui, p, &r) => {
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
fn deck_strips(ui: &mut Ui, view: &View, layout: &Layout, panel: &mut Panel, deck: DeckId) {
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
    deck: DeckId,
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
    deck: DeckId,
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
    ui.interact(
        view.rect(c.x, c.y, c.w, c.h),
        egui::Id::unique(("dj-hit", id_name(p.deck), &c.kind, &c.id, p.n)),
        Sense::click_and_drag(),
    )
}

/// True on the frame the mouse goes down on the control (the action runs
/// at mouse down).
fn first_press(ui: &Ui, p: Placed, r: &Response) -> bool {
    let (id, mut g) = gesture(ui, p);
    let down = r.is_pointer_button_down_on();
    let first = down && !g.down;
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
