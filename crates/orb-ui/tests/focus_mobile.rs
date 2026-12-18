//! The focus mode on a phone: the focused module fits whole on the screen, in
//! portrait and landscape, with a margin of desk on every side ([`FOCUS_MARGIN`]).
//! The fit used to fill the area edge to edge, so on a landscape phone the sampler's
//! MIX column sat flush against the screen's right edge, its knobs cut (the owner's
//! screenshot `1000476163_0_gfam.jpg`: the canvas starts in from the screen's left
//! edge — the display cutout — and the module came out shifted right). This file
//! proves the fix: the rightmost knob (the sampler MIX's EQ LO, at the module's
//! right edge) still takes a drag at its fitted place, and the module's rect stays
//! inside the window with desk on every side.

use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, FOCUS_MARGIN, View};
use orb_ui::model::Panel;
use orb_ui::skin::Skin;

/// A landscape phone window: the owner's screenshot, 2048 x 921 device pixels, in
/// points (the screen the defect was photographed on).
const LANDSCAPE: Vec2 = Vec2::new(914.0, 411.0);

/// A portrait phone window: 390 x 844, about 19.5:9.
const PORTRAIT: Vec2 = Vec2::new(390.0, 844.0);

/// The sampler's row: the row the screenshot's focus was on.
const SAMPLER: usize = 4;

struct Harness {
    ctx: egui::Context,
    app: App,
    size: Vec2,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new(skin: Option<Arc<dyn Skin>>, size: Vec2) -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        if let Some(s) = skin {
            app.set_skin(s);
        }
        let mut h = Self {
            ctx,
            app,
            size,
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, mut events: Vec<Event>) {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The focused module's view: the fit the app uses, the module with its margin
    /// of desk, over the window (the menu is off in the harness).
    fn focus_view(&self) -> View {
        let focused = orb_ui::skin::svg::modern()
            .focused_skin(SAMPLER)
            .expect("the modern skin focuses the sampler row");
        View::fit_size(
            Rect::from_min_size(Pos2::ZERO, self.size).shrink(FOCUS_MARGIN),
            1.0,
            focused.layout().size,
        )
    }

    /// The screen place of a point of the focused module.
    fn at(&self, p: Pos2) -> Pos2 {
        let view = self.focus_view();
        Pos2::new(
            view.origin.x + p.x * view.scale,
            view.origin.y + p.y * view.scale,
        )
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        let at = self.at(p);
        self.frame(vec![Event::PointerMoved(at)]);
    }

    fn button(&mut self, pressed: bool) {
        let pos = self.at(self.pos);
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    /// A vertical drag on a knob, up `dy` points: the knob's value moves.
    fn drag_up(&mut self, p: Pos2, dy: f32) {
        self.move_to(p);
        self.button(true);
        let start = self.pos;
        self.move_to(start - Vec2::new(0.0, dy));
        self.button(false);
    }
}

/// The center of a control of the focused sampler row, in the module's own units.
fn focus_center(id: &str) -> Pos2 {
    let focused = orb_ui::skin::svg::modern()
        .focused_skin(SAMPLER)
        .expect("the modern skin focuses the sampler row");
    let c = focused.layout().control(id).unwrap();
    Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
}

/// The focused sampler row is 592 x 133 (its band, kit strip included): the pattern
/// column, the 3-M4T1C panel and the MIX column, no void at either end.
#[test]
fn the_focused_sampler_row_is_592_by_133() {
    let focused = orb_ui::skin::svg::modern()
        .focused_skin(SAMPLER)
        .expect("the modern skin focuses the sampler row");
    assert_eq!(focused.layout().size, Vec2::new(592.0, 133.0));
}

/// A landscape phone fits the focused sampler whole: the module's rect stays inside
/// the window with its margin of desk on every side, and the rightmost knob — the
/// MIX column's EQ LO, at the module's right edge — still takes a drag at its
/// fitted place (the old edge-to-edge fit cut it off the screen's right edge).
#[test]
fn a_landscape_phone_fits_the_focused_sampler_whole() {
    let mut h = Harness::new(None, LANDSCAPE);
    h.app.focus = Some(SAMPLER);
    h.app.panel.focus = SAMPLER;
    h.frame(vec![]);
    let view = h.focus_view();
    let size = Vec2::new(592.0, 115.0);
    assert!(view.origin.x >= FOCUS_MARGIN - 0.5, "desk on the left");
    assert!(view.origin.y >= FOCUS_MARGIN - 0.5, "desk above");
    assert!(
        view.origin.x + size.x * view.scale <= LANDSCAPE.x - FOCUS_MARGIN + 0.5,
        "desk on the right: the MIX column stays on screen"
    );
    assert!(
        view.origin.y + size.y * view.scale <= LANDSCAPE.y - FOCUS_MARGIN + 0.5,
        "desk below"
    );
    h.app.panel.set_knob("mixs3m.eq_lo", 0);
    h.drag_up(focus_center("mixs3m.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mixs3m.eq_lo") > 0,
        "the rightmost knob takes a drag at its fitted place"
    );
}

/// A portrait phone fits the focused sampler whole too: the same margin of desk,
/// and the rightmost knob takes a drag at its fitted place.
#[test]
fn a_portrait_phone_fits_the_focused_sampler_whole() {
    let mut h = Harness::new(None, PORTRAIT);
    h.app.focus = Some(SAMPLER);
    h.app.panel.focus = SAMPLER;
    h.frame(vec![]);
    let view = h.focus_view();
    let size = Vec2::new(592.0, 115.0);
    assert!(view.origin.x >= FOCUS_MARGIN - 0.5, "desk on the left");
    assert!(
        view.origin.x + size.x * view.scale <= PORTRAIT.x - FOCUS_MARGIN + 0.5,
        "desk on the right: the MIX column stays on screen"
    );
    h.app.panel.set_knob("mixs3m.eq_lo", 0);
    h.drag_up(focus_center("mixs3m.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mixs3m.eq_lo") > 0,
        "the rightmost knob takes a drag at its fitted place"
    );
}
