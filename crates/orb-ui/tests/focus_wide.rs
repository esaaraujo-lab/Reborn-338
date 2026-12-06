//! The focus mode on a wide screen: the focused module and its neighbours,
//! as many as fit side by side at a usable scale — one module on a phone (the
//! focus_mobile tests), two or three on a PC or notebook. The strip keeps
//! the desk margin on every side and between its modules ([`FOCUS_MARGIN`]),
//! the scale is uniform, and every visible module takes input: the drags below
//! land on the leftmost and the rightmost module of the strip, at their fitted
//! places.

use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, FOCUS_MARGIN, FOCUS_MIN_SCALE, View};
use orb_ui::model::Panel;
use orb_ui::skin::Skin;

/// A notebook window: 1366 x 768.
const NOTEBOOK: Vec2 = Vec2::new(1366.0, 768.0);

/// A wide PC window: 1920 x 1080.
const WIDE: Vec2 = Vec2::new(1920.0, 1080.0);

/// Every focused row is 592 x 115 (the pattern column, the machine and the MIX
/// column, no void at either end).
const MODULE: Vec2 = Vec2::new(592.0, 115.0);

fn sizes() -> [Option<Vec2>; 5] {
    [Some(MODULE); 5]
}

/// The area the strip fits in, from a window size (the menu is off in the harness).
fn avail(size: Vec2) -> Rect {
    Rect::from_min_size(Pos2::ZERO, size).shrink(FOCUS_MARGIN)
}

#[test]
fn a_phone_shows_one_module() {
    assert_eq!(
        App::focus_rows(4, &sizes(), avail(Vec2::new(390.0, 844.0))),
        vec![4]
    );
    assert_eq!(
        App::focus_rows(4, &sizes(), avail(Vec2::new(914.0, 411.0))),
        vec![4]
    );
}

#[test]
fn a_narrow_notebook_shows_one_module() {
    assert_eq!(
        App::focus_rows(0, &sizes(), avail(Vec2::new(1024.0, 768.0))),
        vec![0],
        "two modules need 1200 points of width"
    );
}

#[test]
fn a_notebook_shows_two_modules() {
    assert_eq!(
        App::focus_rows(0, &sizes(), avail(NOTEBOOK)),
        vec![0, 1],
        "the focused row and the next one"
    );
    assert_eq!(
        App::focus_rows(4, &sizes(), avail(NOTEBOOK)),
        vec![3, 4],
        "the last row takes the previous one"
    );
    assert_eq!(
        App::focus_rows(2, &sizes(), avail(NOTEBOOK)),
        vec![2, 3],
        "a middle row takes the next one"
    );
}

#[test]
fn a_wide_pc_shows_three_modules() {
    assert_eq!(
        App::focus_rows(0, &sizes(), avail(WIDE)),
        vec![0, 1, 2],
        "the focused row and the next two"
    );
    assert_eq!(
        App::focus_rows(4, &sizes(), avail(WIDE)),
        vec![2, 3, 4],
        "the last row takes the two before it"
    );
    assert_eq!(
        App::focus_rows(2, &sizes(), avail(WIDE)),
        vec![1, 2, 3],
        "a middle row sits between its neighbours"
    );
}

#[test]
fn the_thresholds_are_exact() {
    // two modules need 592 + 16 + 592 = 1200 points; three need 1808.
    let two_wide = Vec2::new(1200.0 + 2.0 * FOCUS_MARGIN, 800.0);
    assert_eq!(App::focus_rows(0, &sizes(), avail(two_wide)), vec![0, 1]);
    let two_narrow = Vec2::new(1200.0 + 2.0 * FOCUS_MARGIN - 1.0, 800.0);
    assert_eq!(App::focus_rows(0, &sizes(), avail(two_narrow)), vec![0]);
    let three_wide = Vec2::new(1808.0 + 2.0 * FOCUS_MARGIN, 1080.0);
    assert_eq!(
        App::focus_rows(0, &sizes(), avail(three_wide)),
        vec![0, 1, 2]
    );
    let three_narrow = Vec2::new(1808.0 + 2.0 * FOCUS_MARGIN - 1.0, 1080.0);
    assert_eq!(
        App::focus_rows(0, &sizes(), avail(three_narrow)),
        vec![0, 1]
    );
}

#[test]
fn a_row_without_a_focused_skin_never_joins() {
    let mut no_second = sizes();
    no_second[1] = None;
    assert_eq!(App::focus_rows(0, &no_second, avail(WIDE)), vec![0]);
    assert_eq!(App::focus_rows(2, &no_second, avail(WIDE)), vec![2, 3]);
    assert_eq!(
        App::focus_rows(1, &no_second, avail(WIDE)),
        Vec::<usize>::new(),
        "the focused row itself has no focused skin"
    );
}

#[test]
fn the_minimum_scale_is_one() {
    assert_eq!(
        FOCUS_MIN_SCALE, 1.0,
        "a module never shrinks below its own size"
    );
}

struct Harness {
    ctx: egui::Context,
    app: App,
    size: Vec2,
    rows: Vec<usize>,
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
            rows: vec![],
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

    /// The strip's view: the fit the app uses, the strip with its margin of desk,
    /// over the window (the menu is off in the harness).
    fn strip_view(&self) -> View {
        let strip = orb_ui::skin::svg::modern()
            .focused_strip(&self.rows)
            .expect("the modern skin focuses the strip");
        View::fit_size(
            Rect::from_min_size(Pos2::ZERO, self.size).shrink(FOCUS_MARGIN),
            1.0,
            strip.layout().size,
        )
    }

    /// The screen place of a point of the strip, in the strip's own units.
    fn at(&self, p: Pos2) -> Pos2 {
        let view = self.strip_view();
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

    /// The strip fits whole in the window, with its margin of desk on every side.
    fn assert_fits(&self) {
        let strip = orb_ui::skin::svg::modern()
            .focused_strip(&self.rows)
            .expect("the modern skin focuses the strip");
        let view = self.strip_view();
        let size = strip.layout().size;
        assert!(view.origin.x >= FOCUS_MARGIN - 0.5, "desk on the left");
        assert!(view.origin.y >= FOCUS_MARGIN - 0.5, "desk above");
        assert!(
            view.origin.x + size.x * view.scale <= self.size.x - FOCUS_MARGIN + 0.5,
            "desk on the right: the last module stays on screen"
        );
        assert!(
            view.origin.y + size.y * view.scale <= self.size.y - FOCUS_MARGIN + 0.5,
            "desk below"
        );
    }
}

/// The center of a control of the strip, in the strip's own units.
fn strip_center(rows: &[usize], id: &str) -> Pos2 {
    let strip = orb_ui::skin::svg::modern()
        .focused_strip(rows)
        .expect("the modern skin focuses the strip");
    let c = strip.layout().control(id).unwrap();
    Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
}

/// A notebook shows the focused 303 and the second 303 side by side: both take
/// input, the leftmost knob and the rightmost knob of the strip.
#[test]
fn a_notebook_shows_two_modules_side_by_side() {
    let mut h = Harness::new(None, NOTEBOOK);
    h.rows = vec![0, 1];
    h.app.focus = Some(0);
    h.app.panel.focus = 0;
    h.frame(vec![]);
    h.assert_fits();
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    h.drag_up(strip_center(&h.rows, "tb303_1.cutoff"), 62.0);
    assert!(
        h.app.panel.knob("tb303_1.cutoff") > 0,
        "the focused row's knob takes a drag"
    );
    h.app.panel.set_knob("mix303_2.eq_lo", 0);
    h.drag_up(strip_center(&h.rows, "mix303_2.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mix303_2.eq_lo") > 0,
        "the neighbour's rightmost knob takes a drag at its fitted place"
    );
}

/// A wide PC shows three modules side by side: the first, the second 303 and
/// the 808, all taking input.
#[test]
fn a_wide_pc_shows_three_modules_side_by_side() {
    let mut h = Harness::new(None, WIDE);
    h.rows = vec![0, 1, 2];
    h.app.focus = Some(0);
    h.app.panel.focus = 0;
    h.frame(vec![]);
    h.assert_fits();
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    h.drag_up(strip_center(&h.rows, "tb303_1.cutoff"), 62.0);
    assert!(
        h.app.panel.knob("tb303_1.cutoff") > 0,
        "the focused row's knob takes a drag"
    );
    h.app.panel.set_knob("mix808.eq_lo", 0);
    h.drag_up(strip_center(&h.rows, "mix808.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mix808.eq_lo") > 0,
        "the last module's rightmost knob takes a drag at its fitted place"
    );
}

/// A wide PC focused on the sampler shows the 808, the 909 and the sampler:
/// the sampler's rightmost knob takes a drag at its fitted place.
#[test]
fn a_wide_pc_focused_on_the_sampler_shows_the_last_three() {
    let mut h = Harness::new(None, WIDE);
    h.rows = vec![2, 3, 4];
    h.app.focus = Some(4);
    h.app.panel.focus = 4;
    h.frame(vec![]);
    h.assert_fits();
    h.app.panel.set_knob("mix808.eq_lo", 0);
    h.drag_up(strip_center(&h.rows, "mix808.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mix808.eq_lo") > 0,
        "the first module's rightmost knob takes a drag"
    );
    h.app.panel.set_knob("mixs3m.eq_lo", 0);
    h.drag_up(strip_center(&h.rows, "mixs3m.eq_lo"), 62.0);
    assert!(
        h.app.panel.knob("mixs3m.eq_lo") > 0,
        "the sampler's rightmost knob takes a drag at its fitted place"
    );
}
