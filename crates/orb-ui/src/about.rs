//! Help > About (task-102, laid out in task-115): the icon, the wordmark, the version and the
//! project link in a small centered window. The version string is computed by `build.rs`
//! (`crate::version`).

use egui::{self, Context, Key, Modifiers, RichText};

use crate::app::{self, App};
use crate::logo_anim::{self, LOGO_H, LOGO_W};
use crate::palette::INK_DIM;

/// The wordmark part of the panel (`logo_anim::LOGO_PART`) is shown at this scale.
const LOGO_SCALE: f32 = 2.0;
/// The app icon part and the size it is shown at.
pub const ICON_PART: &str = "app_icon";
const ICON_SIZE: f32 = 64.0;
/// The content area below the title bar and the x of the version and the link. The mockup's
/// window is 360 wide; the link lines need about 90 more at this alignment.
/// Widened from 380 to 450 (task-138): "Song collection: <link>" ends at about 434 pt (x 108 + 326)
/// and with 380 the line grew the window or touched its edge.
const CONTENT_W: f32 = 450.0;
/// 156 with one link line (task-115), plus two lines at the same 22 pt spacing (task-138),
/// plus 6 since the text rows moved down to clear the wordmark's plate (task-179).
const CONTENT_H: f32 = 314.0;
const TEXT_X: f32 = 108.0;
/// The gray plate under the wordmark (task-179): the part and its place in the content (the
/// logo canvas at 2x, 4 less below); the icon is centered on it.
const PLATE_PART: &str = "about_plate";
const PLATE: (f32, f32, f32, f32) = (92.0, 14.0, 268.0, 92.0);
const ICON_Y: f32 = 28.0;
/// The first text row's top: 6 below task-138's, so the version line clears the plate.
const ROW0: f32 = 110.0;

/// The mockup is 450 wide; on a portrait phone (360, or ~317 logical
/// points at the APK zoom) that fixed content made the window wider
/// than the screen, so constrain pushed it left and cut it off
/// (Elton, 21/12). The whole content scales down to fit instead,
/// like the panel cover; desktop keeps 1.0.
fn about_scale(screen: egui::Vec2) -> f32 {
    // 16 of screen margin (the window max_width) + 16 of frame;
    // height leaves room for the title bar too (landscape phone)
    let w = (screen.x - 32.0) / CONTENT_W;
    let h = (screen.y - 56.0) / CONTENT_H;
    w.min(h).clamp(0.4, 1.0)
}

/// The name of the app.
pub const NAME: &str = "Reborn 338";
/// Attribution: this fork keeps the original authors credited while the MIDI work is Black
/// Tie's (Options > MIDI: Clock sync and the Standard Mapping).
pub const BASED_ON: &str = "Based on OpenRB-338 by pingw33n";
/// The MIDI improvements' copyright holder.
pub const MIDI_CREDIT: &str = "MIDI Clock sync & Standard Mapping  © 2026 Black Tie";
/// Danubio's finish system + Classic/Modern variants (GPL-3.0).
pub const DEENBEE_CREDIT: &str = "Temas/acabamento Classic+Modern © Danubio (deenbee, GPL-3.0)";
/// DW-303 circuit engine, the main 303 engine (GPL-3.0).
pub const DW303_CREDIT: &str = "Motor 303 DW-303 © mo0kid (GPL-3.0)";
/// The version: `YYYY.MMDD.HHMM (<[dev-]hash[-dirty]>)` (`src/version.rs`).
pub const VERSION: &str = env!("ORB_UI_VERSION");

/// What this build brings, PT + EN (Elton, 15/12): every new version
/// of every app (standalone, Live PA, web, plugin, APK) carries the
/// same bilingual description — the About window shows both, the
/// Live PA drawer repeats them, and the update manifest's
/// `notes_pt`/`notes_en` carry them to the update prompt. Updated
/// in the same phase as the manual, whenever functions change.
pub const BUILD_NOTES_PT: &str = "Nesta versão: motor DW-303 (circuito, mo0kid GPL-3.0) como motor principal dos dois 303; ReBirth selecionável em Options. Classic, Classic Modern e Modern com o mesmo acabamento.";
pub const BUILD_NOTES_EN: &str = "In this version: DW-303 circuit engine (mo0kid, GPL-3.0) as the main engine of both 303s; ReBirth selectable in Options. Classic, Classic Modern and Modern with the same finish.";

/// The side of the copy button, a text line's height.
const COPY_SIZE: f32 = 14.0;
/// How long the check mark shows after a copy.
const COPIED_FOR: f64 = 1.5;

fn copy_data_id() -> egui::Id {
    egui::Id::unique("orb_about_copy_version")
}

/// Where the copy button was drawn last frame (for tests to click it).
pub fn copy_button_rect(ctx: &Context) -> Option<egui::Rect> {
    ctx.data(|d| d.get_temp::<egui::Rect>(copy_data_id()))
}

/// Seconds since the last copy while its confirmation (the check mark, "Copied") still shows.
fn copied_since(ctx: &Context, now: f64) -> Option<f64> {
    let t = ctx.data(|d| d.get_temp::<f64>(copy_data_id().with("at")))?;
    Some(now - t).filter(|s| (0.0..COPIED_FOR).contains(s))
}

/// Whether the copy button shows its confirmation now (for tests).
pub fn copy_confirmation_shows(ctx: &Context) -> bool {
    copied_since(ctx, ctx.input(|i| i.time)).is_some()
}

/// The icon-only copy button (task-279): two overlapping sheets, a check mark for 1.5 s after a
/// click, a "Copy version" tooltip. A click copies `VERSION` through `ctx.copy_text`, which
/// egui-baseview also writes to the system clipboard in the plugin.
fn copy_button(ui: &mut egui::Ui) {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(COPY_SIZE, COPY_SIZE), egui::Sense::click());
    let ctx = ui.ctx().clone();
    ctx.data_mut(|d| d.insert_temp(copy_data_id(), rect));
    let now = ctx.input(|i| i.time);
    let at_id = copy_data_id().with("at");
    if resp.clicked() {
        ctx.copy_text(VERSION.to_string());
        ctx.data_mut(|d| d.insert_temp(at_id, now));
    }
    let since = copied_since(&ctx, now);
    let copied = since.is_some();
    if let Some(s) = since {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(COPIED_FOR - s));
    }
    let color = if resp.hovered() || copied {
        egui::Color32::WHITE
    } else {
        INK_DIM
    };
    let p = ui.painter();
    let stroke = egui::Stroke::new(1.2, color);
    if copied {
        let c = rect.center();
        p.add(egui::Shape::line(
            vec![
                c + egui::vec2(-4.5, 0.5),
                c + egui::vec2(-1.5, 3.5),
                c + egui::vec2(4.5, -3.5),
            ],
            egui::Stroke::new(1.8, color),
        ));
    } else {
        // the back sheet up left, the front one down right
        let s = 8.5;
        let back = egui::Rect::from_min_size(rect.min + egui::vec2(1.5, 1.5), egui::vec2(s, s));
        let front = back.translate(egui::vec2(3.0, 3.0));
        p.rect_stroke(back, 1.0, stroke, egui::StrokeKind::Inside);
        p.rect_filled(front, 1.0, ui.visuals().window_fill);
        p.rect_stroke(front, 1.0, stroke, egui::StrokeKind::Inside);
    }
    resp.on_hover_text(if copied { "Copied" } else { "Copy version" });
}

/// The id of the About window of an open (`App::about_serial`).
pub fn about_window_id(serial: u32) -> egui::Id {
    egui::Id::unique(("orb_about_window", serial))
}

impl App {
    /// Help > About.
    pub fn show_about(&mut self) {
        if !self.about_open {
            // a new id: no stored place, so the window opens at its default, the center
            self.about_serial += 1;
            // the logo animation starts with the window's first frame (`about_ui`)
            self.about_start_due = true;
        } else {
            self.raise_window(self.about_id());
        }
        self.about_open = true;
    }

    /// The id of the About window now (for tests, to look its place up).
    pub fn about_id(&self) -> egui::Id {
        about_window_id(self.about_serial)
    }

    /// Whether the About window is open.
    pub fn about_is_open(&self) -> bool {
        self.about_open
    }

    /// Draws the About window when it is open. Escape and the close button close it.
    pub fn about_ui(&mut self, ctx: &Context) {
        if !self.about_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.about_open = false;
            return;
        }
        let now = ctx.input(|i| i.time);
        if std::mem::take(&mut self.about_start_due) {
            self.about_start = Some(now);
        }
        let t = logo_anim::time_now(now, self.about_start.filter(|_| self.logo_anim));
        let mut open = true;
        // centered the way File > Info is (info.rs): pivot, default place, an id per open
        egui::Window::new(format!("About {NAME}"))
            .id(self.about_id())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(ctx.content_rect().center())
            .constrain(true)
            .max_width((ctx.content_rect().width() - 16.0).max(200.0))
            .max_height((ctx.content_rect().height() - 16.0).max(200.0))
            // the default frame, like every other window (task-235): a zero inner margin
            // made the title bar flat and tight against the edge
            .show(ctx, |ui| {
                let s = about_scale(ctx.content_rect().size());
                // The layout of the mockup session (task-115), points from the top left of
                // the content: the icon, the wordmark at 2x, and under its subtitle the
                // version and the link, left-aligned. The images are SVG, so the loader
                // rasterizes them at the window's pixel density.
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(CONTENT_W * s, CONTENT_H * s),
                    egui::Sense::hover(),
                );
                let at = |x: f32, y: f32| rect.min + egui::vec2(x * s, y * s);
                // the icon fades in with the logo's animation (task-114)
                let icon_a = t.map_or(1.0, |t| logo_anim::Frame::at(t).icon);
                app::paint_part_tinted(
                    ui,
                    ICON_PART,
                    egui::Rect::from_min_size(
                        at(18.0, ICON_Y),
                        egui::vec2(ICON_SIZE * s, ICON_SIZE * s),
                    ),
                    egui::Color32::WHITE.gamma_multiply(icon_a),
                );
                // only the wordmark sits on the panel's gray (task-179); the rest of the
                // window keeps its own colors
                let (px, py, pw, ph) = PLATE;
                app::paint_part_tinted(
                    ui,
                    PLATE_PART,
                    egui::Rect::from_min_size(at(px, py), egui::vec2(pw * s, ph * s)),
                    egui::Color32::WHITE,
                );
                let logo_size = egui::vec2(LOGO_W, LOGO_H) * LOGO_SCALE * s;
                logo_anim::paint_logo(ui, egui::Rect::from_min_size(at(92.0, 14.0), logo_size), t);
                let line_at = |ui: &mut egui::Ui, x: f32, y: f32, f: &dyn Fn(&mut egui::Ui)| {
                    let r = egui::Rect::from_min_size(
                        at(x, y),
                        egui::vec2((CONTENT_W - x) * s, 18.0 * s),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(r), f);
                };
                let line = |ui: &mut egui::Ui, y: f32, f: &dyn Fn(&mut egui::Ui)| {
                    line_at(ui, TEXT_X, y, f);
                };
                line(ui, ROW0, &|ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(
                            RichText::new(format!("Versão / Version {VERSION}"))
                                .color(INK_DIM)
                                .size(13.0 * s),
                        );
                        copy_button(ui);
                    });
                });
                line(ui, ROW0 + 22.0, &|ui| {
                    ui.label(RichText::new(BASED_ON).color(INK_DIM).size(13.0 * s));
                });
                line(ui, ROW0 + 44.0, &|ui| {
                    ui.label(RichText::new(MIDI_CREDIT).color(INK_DIM).size(13.0 * s));
                });
                line(ui, ROW0 + 66.0, &|ui| {
                    ui.label(RichText::new(DEENBEE_CREDIT).color(INK_DIM).size(13.0 * s));
                });
                line(ui, ROW0 + 88.0, &|ui| {
                    ui.label(RichText::new(DW303_CREDIT).color(INK_DIM).size(13.0 * s));
                });
                // The bilingual build description (PT then EN),
                // wrapped inside the content width.
                let pt_first =
                    crate::locale::device_language() == crate::locale::Language::Portuguese;
                let notes_order = if pt_first {
                    [BUILD_NOTES_PT, BUILD_NOTES_EN]
                } else {
                    [BUILD_NOTES_EN, BUILD_NOTES_PT]
                };
                for (i, notes) in notes_order.iter().enumerate() {
                    let r = egui::Rect::from_min_size(
                        at(18.0, ROW0 + 114.0 + 42.0 * i as f32),
                        egui::vec2((CONTENT_W - 36.0) * s, 40.0 * s),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(*notes).color(INK_DIM).size(12.0 * s))
                                .wrap(),
                        );
                    });
                }
            });
        if !open {
            self.about_open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art;
    use crate::logo_anim::LOGO_PART;

    /// The About window shows the panel's own wordmark part, at its aspect ratio.
    /// The panel (Modern skin) draws the cream wordmark (`logo_707`) over its
    /// cream transport plate, while About keeps the dark wordmark (`logo`) on
    /// its dark plate — same wordmark, same size, the variant of its plate.
    #[test]
    fn the_logo_part_is_the_panels_wordmark() {
        let part = art::part(LOGO_PART).expect("the logo part");
        let svg = std::str::from_utf8(part.svg).unwrap();
        let want =
            format!("width=\"{LOGO_W}\" height=\"{LOGO_H}\" viewBox=\"0 0 {LOGO_W} {LOGO_H}\"");
        assert!(svg.contains(&want), "{want} in the part's header");
        // the panel draws its cream wordmark over its transport background
        let skin = crate::skin::svg::modern();
        let logo = crate::skin::Skin::layout(&*skin).logo.clone();
        assert_eq!(logo.map(|l| l.part), Some("logo_707".to_string()));
        // the cream wordmark has the same size as the dark one
        let cream = art::part("logo_707").expect("the cream logo part");
        assert_eq!((cream.w, cream.h), (LOGO_W, LOGO_H));
    }

    #[test]
    fn the_about_window_fits_a_portrait_phone() {
        // Elton, 21/12: About displaced left on the APK — the fixed
        // 450-wide content overflowed the phone and constrain cut it.
        for screen in [317.0, 360.0, 412.0] {
            let s = about_scale(egui::vec2(screen, 800.0));
            assert!(s < 1.0, "{screen}: scales down");
            assert!(
                CONTENT_W * s + 32.0 <= screen + 0.01,
                "{screen}: content + frame + margin fits"
            );
        }
        assert_eq!(about_scale(egui::vec2(1920.0, 1080.0)), 1.0);
        assert_eq!(about_scale(egui::vec2(482.0, 800.0)), 1.0);
    }

    #[test]
    fn build_notes_are_bilingual_and_fit() {
        assert!(BUILD_NOTES_PT.starts_with("Nesta versão"));
        assert!(BUILD_NOTES_EN.starts_with("In this version"));
        // both rows end inside the content area
        assert!(ROW0 + 92.0 + 42.0 + 40.0 <= CONTENT_H);
    }

    /// The wordmark's plate (task-179) is the art generator's, under the logo at 2x, and the
    /// text rows start below it.
    #[test]
    fn the_plate_is_under_the_wordmark() {
        let (x, y, w, h) = PLATE;
        assert_eq!(PLATE, orb_ui_art::parts::ABOUT_PLATE);
        let p = art::part(PLATE_PART).expect("the plate part");
        assert_eq!((p.w, p.h), (w, h));
        assert_eq!((x, y), (92.0, 14.0));
        assert_eq!(w, LOGO_W * LOGO_SCALE);
        assert!(ROW0 > y + h, "the version line clears the plate");
        assert_eq!(ICON_Y + ICON_SIZE / 2.0, y + h / 2.0);
    }
}
