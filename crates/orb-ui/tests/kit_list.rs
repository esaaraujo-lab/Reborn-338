//! The 707 kit bar's list button (the "V"): a click opens the kit list
//! overlay and it stays open after the release; a second click closes it.
//! Regression (Elton 14/12): the arrows switched kits but the list button
//! seemed stuck and no menu opened — a quick touch tap presses and
//! releases inside one frame on the web page, and the press was lost.

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, View, rack_areas};
use orb_ui::layout::{self, PANEL_H, PANEL_W};
use orb_ui::model::Panel;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    /// The kit list plate was painted in the last frame.
    plate_painted: bool,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
            plate_painted: false,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(PANEL_W + 16.0, PANEL_H + 16.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        // the overlay plate's fill (`paint_kit_list`): the list is not
        // only open in state, it is painted
        self.plate_painted = out.shapes.iter().any(|s| {
            matches!(&s.shape, egui::Shape::Rect(r)
                if r.fill == egui::Color32::from_rgb(0xdf, 0xe0, 0xdb)
                    && r.rect.width() > 100.0 && r.rect.height() > 50.0)
        });
        out.textures_delta.clear();
    }

    fn center(&self, id: &str) -> Pos2 {
        // the panel's real fit this frame (messages float, fit imóvel)
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W + 16.0, PANEL_H + 16.0));
        let (_, area) = rack_areas(
            win,
            self.app.menu,
            false,
            self.app.status.is_some(),
            self.app.error_open(),
        );
        View::fit_size_margined(area, 1.0, Vec2::new(PANEL_W, PANEL_H))
            .rect(c.x, c.y, c.w, c.h)
            .center()
    }

    fn panel_pos(&self, x: f32, y: f32) -> Pos2 {
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W + 16.0, PANEL_H + 16.0));
        let (_, area) = rack_areas(
            win,
            self.app.menu,
            false,
            self.app.status.is_some(),
            self.app.error_open(),
        );
        View::fit_size_margined(area, 1.0, Vec2::new(PANEL_W, PANEL_H))
            .rect(x, y, 0.0, 0.0)
            .min
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// A normal click: press and release in separate frames.
    fn click(&mut self, id: &str) {
        let pos = self.center(id);
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![Self::button(pos, true)]);
        self.frame(vec![Self::button(pos, false)]);
        self.frame(vec![]);
    }

    /// A quick touch tap: press and release queued in the same frame.
    fn tap(&mut self, id: &str) {
        let pos = self.center(id);
        self.frame(vec![
            Event::PointerMoved(pos),
            Self::button(pos, true),
            Self::button(pos, false),
        ]);
        self.frame(vec![]);
    }
}

#[test]
fn the_list_button_opens_the_kit_list_and_it_stays_open() {
    let mut h = Harness::new();
    assert!(!h.app.panel.sampler_kit_list);
    h.click("ondamoler.kit_list");
    assert!(
        h.app.panel.sampler_kit_list,
        "the V button must open the kit list"
    );
    // a second click on the V closes it again, exactly once
    h.click("ondamoler.kit_list");
    assert!(
        !h.app.panel.sampler_kit_list,
        "the V button must close the kit list"
    );
}

#[test]
fn a_quick_tap_in_one_frame_opens_the_kit_list() {
    let mut h = Harness::new();
    h.tap("ondamoler.kit_list");
    assert!(
        h.app.panel.sampler_kit_list,
        "a same-frame tap on the V must open the kit list"
    );
    assert!(h.plate_painted, "the open kit list must be painted");
    // a same-frame tap on the V closes it and does not reopen it
    h.tap("ondamoler.kit_list");
    assert!(!h.app.panel.sampler_kit_list);
    // the arrows take the same quick tap
    let before = h.app.panel.sampler_kit_name().to_string();
    h.tap("ondamoler.kit_next");
    assert_ne!(
        h.app.panel.sampler_kit_name(),
        before,
        "the arrow must step"
    );
    // and a normal click still toggles it exactly once each way
    h.click("ondamoler.kit_list");
    assert!(h.app.panel.sampler_kit_list);
    h.click("ondamoler.kit_list");
    assert!(!h.app.panel.sampler_kit_list);
}

/// Elton, 16/12 22:56 (APK 2.0.19): choosing an 808/909 kit showed
/// nothing — the status pill ("Carregando kit…") was dismissed by
/// the release of the very tap that created it, and in portrait
/// cover the Modern cluster sat right-aligned with next/list off
/// the crop (x 566/580 of 624). The cluster is centered now (like
/// Classic) and the pill survives its own gesture.
#[test]
fn the_808_arrow_gives_visible_feedback() {
    // geometry: the whole Modern cluster inside the portrait crop
    for id in [
        "tr808.kit_prev",
        "tr808.kit_name",
        "tr808.kit_next",
        "tr808.kit_list",
        "tr909.kit_prev",
        "tr909.kit_name",
        "tr909.kit_next",
        "tr909.kit_list",
    ] {
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        assert!(
            c.x >= 200.0 && c.x + c.w <= 460.0,
            "{id} at x {}..{}: outside the portrait cover crop",
            c.x,
            c.x + c.w
        );
    }
    let mut h = Harness::new();
    h.app.disable_mod_downloads();
    h.app.disable_kit_library();
    let before = h.app.panel.drum_kit[0].clone();
    h.click("tr808.kit_next");
    assert_ne!(
        h.app.panel.drum_kit[0], before,
        "the arrow must step the kit"
    );
    assert!(
        h.app.status.is_some(),
        "the kit choice must leave visible feedback after the tap is released"
    );
    assert!(
        h.app.status_rect().is_some(),
        "the status pill must be drawn"
    );
}

/// Elton, 16/12 23:55 (APK 2.0.20): arrow tap on the phone still did
/// nothing, no feedback. A real finger tap moves a few pixels and
/// Android can batch press+move+release into one frame: egui then
/// calls it a drag, `clicked()` never fires and the button is no
/// longer down, so `first_press` lost the press entirely.
#[test]
fn a_finger_tap_that_moves_still_steps_the_808_kit() {
    let mut h = Harness::new();
    h.app.disable_mod_downloads();
    h.app.disable_kit_library();
    let before = h.app.panel.drum_kit[0].clone();
    let pos = h.center("tr808.kit_next");
    let moved = pos + Vec2::new(18.0, 10.0);
    h.frame(vec![
        Event::PointerMoved(pos),
        Harness::button(pos, true),
        Event::PointerMoved(moved),
        Harness::button(moved, false),
    ]);
    h.frame(vec![]);
    assert_ne!(
        h.app.panel.drum_kit[0], before,
        "a finger tap that moves must still step the kit"
    );
    assert!(h.app.status.is_some(), "and leave visible feedback");
}

/// Elton, 17/12 (APK 2.0.21): name changed, sound did not. The tap
/// frame is the only frame (stopped, batched press+release): the
/// choice must apply in that same frame — no extra frame may be
/// needed for the status/download to start.
#[test]
fn a_batched_808_tap_applies_in_the_same_frame() {
    let mut h = Harness::new();
    h.app.disable_mod_downloads();
    h.app.disable_kit_library();
    let before = h.app.panel.drum_kit[0].clone();
    let pos = h.center("tr808.kit_next");
    let moved = pos + Vec2::new(18.0, 10.0);
    h.frame(vec![
        Event::PointerMoved(pos),
        Harness::button(pos, true),
        Event::PointerMoved(moved),
        Harness::button(moved, false),
    ]);
    // no h.frame(vec![]) here: the phone draws nothing more stopped
    assert_ne!(h.app.panel.drum_kit[0], before, "the arrow must step");
    assert!(
        h.app.status.is_some(),
        "the choice must apply (status/download) in the tap frame itself"
    );
}

/// Elton, 17/12 09:23 (APK 2.0.22): kits swap now, but scrolling the
/// dropdown with a finger and lifting it closed the list (choosing
/// the row under the finger), so only the first page could ever be
/// chosen from. A scroll release must keep the list open at the
/// scrolled page; a tap after that chooses.
#[test]
fn scrolling_the_kit_list_and_lifting_the_finger_keeps_it_open() {
    let mut h = Harness::new();
    h.app.disable_mod_downloads();
    h.app.disable_kit_library();
    h.click("tr808.kit_list");
    assert_eq!(h.app.panel.drum_kit_list, Some(0), "the list must open");
    let scroll0 = h.app.panel.drum_kit_list_scroll;
    // finger down in the middle of the list, drag up in steps
    // (scrolling down the catalog), then lift
    let start = h.panel_pos(336.0, 525.0);
    h.frame(vec![
        Event::PointerMoved(start),
        Harness::button(start, true),
    ]);
    for i in 1..=6 {
        h.frame(vec![Event::PointerMoved(
            start + Vec2::new(0.0, -20.0 * i as f32),
        )]);
    }
    let end = start + Vec2::new(0.0, -120.0);
    h.frame(vec![Harness::button(end, false)]);
    h.frame(vec![]);
    assert_eq!(
        h.app.panel.drum_kit_list,
        Some(0),
        "lifting the finger after scrolling must not close the list"
    );
    assert!(
        h.app.panel.drum_kit_list_scroll > scroll0,
        "the drag must have scrolled the list ({} -> {})",
        scroll0,
        h.app.panel.drum_kit_list_scroll
    );
    // a tap on a row of the scrolled page chooses it and closes
    let before = h.app.panel.drum_kit[0].clone();
    let row = h.panel_pos(336.0, 445.0);
    h.frame(vec![Event::PointerMoved(row), Harness::button(row, true)]);
    h.frame(vec![Harness::button(row, false)]);
    h.frame(vec![]);
    assert_eq!(h.app.panel.drum_kit_list, None, "choosing closes the list");
    assert_ne!(h.app.panel.drum_kit[0], before, "the tapped kit is chosen");
}
