//! The resize matrix (item 5 of the 12/12/2026 queue): the rack fit never
//! cuts the panel — the RBR 707's ORG sliders included — at small, medium
//! and large window sizes, in every skin, at any pixel density. The fit
//! is uniform (one scale, no deformation), the panel stays inside the
//! area with the desk margin ([`PANEL_MARGIN`]) around it, and the exact
//! fit (the plugin's) clamps its snapped origin inside the area, so an
//! exact-fit height cannot push the bottom row past the edge (the
//! vertical fit that cut the 707's sliders on the desktop).
//!
//! Parity, declared: the standalone, the web page and the Live PA fit
//! with [`View::fit_size_margined`]; the plugin (rack and singles) fits
//! the host window's area (`embed::panel_area`: 16 points of desk left
//! and right, flush under the menu bar and at the bottom by the exact-fit
//! contract) with [`View::fit_size`]'s no-cut clamp; messages FLOAT
//! (Elton 14/12): the status pill and the error banner overlay the skin
//! and reserve no strip, so showing/closing one never moves the fit
//! (`app::rack_areas` ignores them);
//! the focus mode keeps its larger `FOCUS_MARGIN`. The Classic keeps its original
//! identity: no 707 row at all (Elton 12/12 20:54); the Classic Modern
//! wears the compact narrow 707 strip inside the rack, the Modern the
//! wide row, and the Live PA the compact strip under its Classic rack
//! (the same controls in all three).

use std::path::Path;
use std::sync::Arc;

use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_ui::app::{App, PANEL_MARGIN, View, rack_areas};
use orb_ui::embed::{Embed, SongView, window_height};
use orb_ui::link::Link;
use orb_ui::settings::Settings;
use orb_ui::skin::Skin;

/// Small, medium and large windows, portrait and landscape, the phone
/// sizes of the usability review and the desktop ones (points).
const SIZES: [(f32, f32); 10] = [
    (390.0, 844.0),   // phone portrait
    (844.0, 390.0),   // phone landscape
    (536.0, 485.0),   // the smallest main window
    (624.0, 762.0),   // the native panel under the menu bar
    (800.0, 600.0),   // small desktop
    (1024.0, 768.0),  // medium desktop
    (1280.0, 800.0),  // the review's desktop
    (1600.0, 1000.0), // large desktop
    (1920.0, 1080.0), // full HD
    (2560.0, 1440.0), // larger still
];

fn skins() -> [(&'static str, std::sync::Arc<dyn Skin>); 3] {
    [
        ("modern", orb_ui::skin::svg::modern()),
        ("classic", orb_ui::skin::svg::deenbee_classic()),
        ("classic-modern", orb_ui::skin::svg::classic_modern()),
    ]
}

/// The margined rack fit: the whole panel inside the window with the desk
/// margin on every side, one uniform scale, and every 707 control — the
/// ORG sliders with their handles' overhang included — inside too.
#[test]
fn the_resize_matrix_fits_with_margin_and_never_cuts() {
    for (name, skin) in skins() {
        let layout = skin.layout();
        let sliders: Vec<_> = layout
            .controls
            .iter()
            .filter(|c| c.kind == "slider")
            .collect();
        // the Classic has no 707 (original identity); the others carry
        // the 12 ORG sliders
        let want = if name == "classic" { 0 } else { 12 };
        assert_eq!(sliders.len(), want, "{name}: the 707's ORG sliders");
        for (w, h) in SIZES {
            for ppp in [1.0, 1.5, 2.0] {
                let avail = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let view = View::fit_size_margined(avail, ppp, layout.size);
                let panel = view.rect(0.0, 0.0, layout.size.x, layout.size.y);
                let ctx = format!("{name} {w}x{h} ppp {ppp}: panel {panel:?}");
                // uniform: the panel keeps the skin's aspect exactly
                let aspect = panel.width() / panel.height();
                assert!(
                    (aspect - layout.size.x / layout.size.y).abs() < 1e-5,
                    "{ctx} deformed"
                );
                // inside, with the desk margin (the snap may eat half a
                // physical pixel of it, never more)
                let margin = PANEL_MARGIN - 0.5 / ppp - 0.01;
                assert!(panel.min.x >= margin, "{ctx} left margin");
                assert!(panel.min.y >= margin, "{ctx} top margin");
                assert!(panel.max.x <= w - margin, "{ctx} right margin");
                assert!(panel.max.y <= h - margin, "{ctx} bottom margin");
                // the 707's sliders, handles overhanging the track by 2
                // skin units a side, whole inside the window
                for c in &sliders {
                    let r = view.rect(c.x - 2.0, c.y, c.w + 4.0, c.h);
                    assert!(
                        avail.contains_rect(r),
                        "{ctx}: slider {} cut at {r:?}",
                        c.id
                    );
                }
                // and every control of the rack, not only the 707's
                for c in &layout.controls {
                    let r = view.rect(c.x, c.y, c.w, c.h);
                    assert!(avail.contains_rect(r), "{ctx}: {} cut at {r:?}", c.id);
                }
            }
        }
    }
}

/// The exact fit's no-cut clamp, swept over odd sizes: the snapped origin
/// never pushes the panel past any edge (the regression: at exact-fit
/// heights the bottom row — the 707 and its sliders — went up to half a
/// point past the bottom).
#[test]
fn the_exact_fit_never_cuts_at_any_size() {
    for (name, skin) in skins() {
        let size = skin.layout().size;
        for w in (300..=1700).step_by(37) {
            for h in (300..=1300).step_by(29) {
                for ppp in [1.0, 2.0] {
                    let avail = Rect::from_min_size(Pos2::ZERO, Vec2::new(w as f32, h as f32));
                    let view = View::fit_size(avail, ppp, size);
                    let panel = view.rect(0.0, 0.0, size.x, size.y);
                    // a hundredth of a point of float dust is not a cut;
                    // the snap used to push half a point past the edge
                    assert!(
                        avail.expand(0.01).contains_rect(panel),
                        "{name} {w}x{h} ppp {ppp}: panel {panel:?} cut"
                    );
                }
            }
        }
    }
}

/// The Classic keeps its original identity (624 x 546, no 707 row, no
/// sampler control); the Classic Modern's declared compact strip carries
/// the same 707 controls as the Modern's wide row, on the narrow plate
/// inside the rack.
#[test]
fn the_classic_has_no_707_and_the_compact_strip_keeps_the_controls() {
    let modern = orb_ui::skin::svg::modern();
    let classic = orb_ui::skin::svg::deenbee_classic();
    let classic_modern = orb_ui::skin::svg::classic_modern();
    assert_eq!(classic.layout().size, Vec2::new(624.0, 546.0));
    assert!(
        classic
            .layout()
            .controls
            .iter()
            .all(|c| !c.id.starts_with("ondamoler.")
                && !c.id.starts_with("pattern_s3m.")
                && !c.id.starts_with("mixs3m."))
    );
    let ids = |skin: &dyn Skin| {
        let mut v: Vec<String> = skin
            .layout()
            .controls
            .iter()
            .filter(|c| c.section == "ondamoler")
            .map(|c| c.id.clone())
            .collect();
        v.sort();
        v
    };
    assert_eq!(ids(&*classic_modern), ids(&*modern));
    // the 707 is the last row, below the 909, in both skins (Elton
    // 13/12 17:35), and its step strip — the beat buttons' hit area —
    // covers step1..step16 in both: the Classic Modern strip was missing,
    // so its steps drew but never took a click
    for skin in [&*modern, &*classic_modern] {
        let layout = skin.layout();
        let top = |section: &str| {
            layout
                .controls
                .iter()
                .filter(|c| c.section == section)
                .map(|c| c.y)
                .fold(f32::INFINITY, f32::min)
        };
        assert!(top("tb303_1") < top("tb303_2"));
        assert!(top("tb303_2") < top("tr808"));
        assert!(top("tr808") < top("tr909"));
        assert!(top("tr909") < top("ondamoler"), "707 below the 909");
        let strip = layout
            .strips
            .iter()
            .find(|s| s.section == "ondamoler")
            .expect("the 707 step strip");
        for n in 1..=16 {
            let step = layout
                .control(&format!("ondamoler.step{n}"))
                .expect("707 step");
            assert!(
                strip.x <= step.x
                    && step.x + step.w <= strip.x + strip.w
                    && strip.y <= step.y
                    && step.y + step.h <= strip.y + strip.h,
                "step{n} inside the strip"
            );
        }
    }
    // compact: every 707 control ends before the MIX/FX columns (x 456)
    for c in classic_modern
        .layout()
        .controls
        .iter()
        .filter(|c| c.section == "ondamoler")
    {
        assert!(c.x + c.w <= 456.0, "{} past the strip", c.id);
    }
    // the Live PA strip's skin: the Modern sampler row alone, same ids
    let strip = modern.focused(4).expect("the sampler row focuses");
    assert_eq!(ids(&*strip), ids(&*modern));
}

/// FLUTUANTE (Elton 14/12): status e banner são overlay — as áreas e o
/// fit são IDÊNTICOS com e sem mensagens, em todo produto/skin/tamanho.
/// Antes a faixa reservada (22 + 128) encolhia e movia a skin a cada
/// mensagem ("no PC move a interface").
#[test]
fn messages_float_and_never_move_the_fit() {
    for (name, skin) in skins() {
        let layout = skin.layout();
        for (w, h) in SIZES {
            let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
            for plugin in [false, true] {
                let base = rack_areas(win, true, plugin, false, false);
                for (status, banner) in [(true, false), (false, true), (true, true)] {
                    assert_eq!(
                        rack_areas(win, true, plugin, status, banner),
                        base,
                        "{name} {w}x{h} plugin={plugin} status={status} banner={banner}:                          a mensagem moveu o fit"
                    );
                }
                for ppp in [1.0, 2.0] {
                    let view = View::fit_size(base.1, ppp, layout.size);
                    let panel = view.rect(0.0, 0.0, layout.size.x, layout.size.y);
                    assert!(base.1.expand(0.01).contains_rect(panel), "{name}: cut");
                }
            }
        }
    }
}

/// A plugin whose live MIDI output is already on when the editor opens:
/// its status line is pending before the first frame.
struct LiveOut;

impl Embed for LiveOut {
    fn revision(&self) -> u64 {
        0
    }
    fn view(&mut self) -> SongView {
        SongView {
            song: None,
            kit: None,
            kits: [None, None],
            kit_packs: [None, None],
            patterns: [
                vec![0; 32 * 98],
                vec![0; 32 * 98],
                vec![0; 32 * 194],
                vec![0; 32 * 194],
            ],
            snapshot: Default::default(),
        }
    }
    fn load_song(&mut self, _: Option<Vec<u8>>) -> Result<(), String> {
        Ok(())
    }
    fn set_mod(&mut self, _: Option<&Path>) -> Result<(), String> {
        Ok(())
    }
    fn midi_out_status(&self) -> Option<String> {
        Some("Enviar notas: ligado".into())
    }
}

/// The plugin's pending status line shows in the first frame as a
/// FLOATING pill: the panel keeps the exact no-status fit (nothing
/// reserved, nothing moved) and the pill overlays the bottom edge.
#[test]
fn the_plugins_first_frame_floats_the_pending_status() {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    let (link, _audio) = Link::new(Arc::new(Tables::new()), None);
    let mut app = App::embedded(Box::new(LiveOut), link, Settings::default());
    assert_eq!(app.status, None, "the line is pending, not yet read");
    let w = 656.0;
    let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, window_height(w)));
    let input = RawInput {
        screen_rect: Some(win),
        time: Some(0.016),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| app.show(ui));
    out.textures_delta.clear();
    assert_eq!(app.status.as_deref(), Some("Enviar notas: ligado"));
    // the floating pill: inside the window, anchored at the bottom
    let pill = app.status_rect().expect("a pílula flutuante foi desenhada");
    assert!(win.contains_rect(pill), "pill {pill:?} fora da janela");
    assert!(pill.max.y <= win.max.y - 6.0, "pill {pill:?} sem margem");
    fn rects(shape: &egui::Shape, into: &mut Vec<(Rect, egui::Color32)>) {
        match shape {
            egui::Shape::Rect(r) => into.push((r.rect, r.fill)),
            egui::Shape::Vec(v) => v.iter().for_each(|s| rects(s, into)),
            _ => {}
        }
    }
    let mut painted = vec![];
    for clipped in &out.shapes {
        rects(&clipped.shape, &mut painted);
    }
    let unit = painted
        .iter()
        .filter(|(r, fill)| *fill == orb_ui::backdrop::SEAM && r.height() > 600.0)
        .map(|(r, _)| *r)
        .next()
        .expect("the panel's seam rectangle in the first frame");
    // the fit is the no-message fit, byte for byte: nothing reserved
    let (_, area) = rack_areas(win, true, true, false, false);
    let layout = orb_ui::skin::svg::modern().layout().clone();
    let view = View::fit_size(area, 1.0, layout.size);
    assert_eq!(unit, view.rect(0.0, 0.0, layout.size.x, layout.size.y));
    // banner + status together still move nothing
    app.fail("erro de prova");
    let input = RawInput {
        screen_rect: Some(win),
        time: Some(0.032),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| app.show(ui));
    out.textures_delta.clear();
    assert!(
        app.error_banner_rect().is_some(),
        "banner flutuante desenhado"
    );
    let mut painted = vec![];
    for clipped in &out.shapes {
        rects(&clipped.shape, &mut painted);
    }
    let unit2 = painted
        .iter()
        .filter(|(r, fill)| *fill == orb_ui::backdrop::SEAM && r.height() > 600.0)
        .map(|(r, _)| *r)
        .next()
        .expect("seam with banner+status");
    assert_eq!(unit2, unit, "banner+status moveram a skin");
}
