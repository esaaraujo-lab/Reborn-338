//! The modern skin's layout table (`assets/ui/layout.tsv`, written by orb-ui-art): where its
//! controls sit, in panel pixels. The table also holds the skin's geometry (the backgrounds,
//! the focus bars and areas, the drum machines' strips and hit areas, the selection marks;
//! `skin::table`), which the modern skin reads (`skin::svg::modern`).

pub use crate::skin::Ctl;

/// The original panel's size: the modern skin's units, and the aspect every skin keeps.
pub const PANEL_W: f32 = 624.0;
pub const PANEL_H: f32 = 740.0;

/// The space the app's windows and dialogs keep between their frame and the window's edge.
pub const DIALOG_MARGIN: f32 = 12.0;

/// The smallest main window (inner size in points, the menu bar included; the standalone's
/// viewport minimum and the plugin editor's, task-297 and task-299; independent of the UI scale,
/// which sets pixels per point, and of the panel's own fit). Every window the user cannot
/// resize fits in it with [`DIALOG_MARGIN`] around: the widest are the 808 and 909 pattern
/// editors (512 wide), the highest the 303 pattern editor (461 high). The test
/// `tests/min_window.rs` measures them all and fails when a window outgrows this or the minimum
/// is larger than they need, so the numbers cannot drift.
pub const MIN_WINDOW_W: f32 = 536.0;
pub const MIN_WINDOW_H: f32 = 485.0;

/// The modern skin's layout table.
pub const LAYOUT_TSV: &str = include_str!("../../../assets/ui/layout.tsv");

/// The RBR 707 skin's layout table (`assets/ui/layout-707.tsv`, written by
/// orb-ui-art): the modern table with only the sampler's row repointed at the
/// 707's parts.
pub const LAYOUT_707_TSV: &str = include_str!("../../../assets/ui/layout-707.tsv");

/// The RBR 909 skin's layout table (`assets/ui/layout-909.tsv`, written by
/// orb-ui-art): the modern table with only the 909's row repointed at the
/// 909's parts.
pub const LAYOUT_909_TSV: &str = include_str!("../../../assets/ui/layout-909.tsv");

/// The RBR 303 skin's layout table (`assets/ui/layout-303.tsv`, written by
/// orb-ui-art): the modern table with only the two 303 rows repointed at the
/// 303's parts.
pub const LAYOUT_303_TSV: &str = include_str!("../../../assets/ui/layout-303.tsv");

/// The modern skin's layout table, every row (controls and geometry).
pub fn rows() -> Vec<Ctl> {
    crate::skin::table::parse(LAYOUT_TSV).expect("layout.tsv parses")
}

/// The RBR 707 skin's layout table, every row (controls and geometry).
pub fn rows_707() -> Vec<Ctl> {
    crate::skin::table::parse(LAYOUT_707_TSV).expect("layout-707.tsv parses")
}

/// The RBR 707 skin's controls (the table's rows that are controls, in its
/// order): the same ids as the modern skin's.
pub fn controls_707() -> Vec<Ctl> {
    rows_707()
        .into_iter()
        .filter(|c| crate::skin::table::is_control(&c.kind))
        .collect()
}

/// The RBR 909 skin's layout table, every row (controls and geometry).
pub fn rows_909() -> Vec<Ctl> {
    crate::skin::table::parse(LAYOUT_909_TSV).expect("layout-909.tsv parses")
}

/// The RBR 909 skin's controls (the table's rows that are controls, in its
/// order): the same ids as the modern skin's.
pub fn controls_909() -> Vec<Ctl> {
    rows_909()
        .into_iter()
        .filter(|c| crate::skin::table::is_control(&c.kind))
        .collect()
}

/// The RBR 303 skin's layout table, every row (controls and geometry).
pub fn rows_303() -> Vec<Ctl> {
    crate::skin::table::parse(LAYOUT_303_TSV).expect("layout-303.tsv parses")
}

/// The RBR 303 skin's controls (the table's rows that are controls, in its
/// order): the same ids as the modern skin's.
pub fn controls_303() -> Vec<Ctl> {
    rows_303()
        .into_iter()
        .filter(|c| crate::skin::table::is_control(&c.kind))
        .collect()
}

/// The modern skin's controls (the table's rows that are controls, in its order): the ids the
/// panel model knows.
pub fn controls() -> Vec<Ctl> {
    rows()
        .into_iter()
        .filter(|c| crate::skin::table::is_control(&c.kind))
        .collect()
}

/// The origins of the drum machine sections in the modern skin (panel pixels), for the tests'
/// pointer math (the table's `tr808.bg` and `tr909.bg`).
pub const TR808_ORIGIN: (f32, f32) = (90.0, 395.0);
pub const TR909_ORIGIN: (f32, f32) = (90.0, 510.0);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::Skin;

    fn rows() -> Vec<Ctl> {
        crate::skin::table::parse(LAYOUT_TSV).unwrap()
    }

    #[test]
    fn layout_has_every_control() {
        let c = controls();
        // 784: the transport (20), the master (4), the four pattern columns
        // (17 each), the two 303 rows (79 each) with their MIX columns (41
        // each), the 808 (67 — its mod window is gone, the plaque the ORB
        // layout never had) and 909 (69) rows with their FLIP faces (56
        // each) and MIX columns (8 for the 808 — mixer only, Elton 05/12:
        // the FX knobs live in the top rack — and 41 for the 909), the top
        // FX strip (comp 13, pcf 10, delay 8, dist 4) with its mixer strips
        // (8 each, mixer1-4), and the sampler row (88: pattern_s3m 17,
        // ondamoler 58 — no wave screen, plus the 707's 4 sequencer knobs —
        // mixs3m 13). The rack is fixed: no `+` button.
        assert_eq!(c.len(), 784);
        assert!(c.iter().all(|c| c.w > 0.0 && c.h > 0.0));
        let play = c.iter().find(|c| c.id == "transport.play").unwrap();
        assert_eq!((play.x, play.y, play.w, play.h), (112.0, 21.0, 32.0, 25.0));
        assert_eq!(play.family(), "btn_play_");
        assert_eq!(play.name(), "play");
    }

    /// The RBR 707 table is the modern table's geometry: the same 784 controls
    /// in the same places, only the sampler's row repointed at the 707's parts.
    #[test]
    fn layout_707_has_the_same_controls() {
        let modern = controls();
        let variant = controls_707();
        assert_eq!(modern.len(), variant.len());
        for (m, v) in modern.iter().zip(variant.iter()) {
            assert_eq!(m.id, v.id, "{}", m.id);
            assert_eq!((m.x, m.y, m.w, m.h), (v.x, v.y, v.w, v.h), "{}", m.id);
            if matches!(m.section.as_str(), "pattern_s3m" | "ondamoler" | "mixs3m") {
                assert!(
                    v.part.contains("707") || m.part == v.part,
                    "{}: {} -> {}",
                    m.id,
                    m.part,
                    v.part
                );
            } else {
                assert_eq!(m.part, v.part, "{}", m.id);
            }
        }
        // The spot checks read the table's rows, not its controls: the
        // backgrounds are geometry (`bg`), not controls.
        let rows = rows_707();
        let at = |id: &str| rows.iter().find(|c| c.id == id).unwrap().part.clone();
        assert_eq!(at("ondamoler.bg"), "bg_ondamoler_707");
        assert_eq!(at("ondamoler.step1"), "step707_0");
        assert_eq!(at("ondamoler.bd_level"), "knob_707o");
        assert_eq!(at("ondamoler.bd_tune"), "knob_707");
        assert_eq!(at("pattern_s3m.bg"), "bg_pattern_707");
        assert_eq!(at("pattern_s3m.steps"), "lcd707_0..9,lcd707_blank");
        assert_eq!(at("mixs3m.bg"), "bg_mixs3m_707");
        assert_eq!(at("mixs3m.dist_label"), "mixlbl707_dist");
    }

    /// The RBR 909 table is the modern table's geometry: the same 780 controls
    /// in the same places, only the 909's row repointed at the 909's parts.
    #[test]
    fn layout_909_has_the_same_controls() {
        let modern = controls();
        let variant = controls_909();
        assert_eq!(modern.len(), variant.len());
        for (m, v) in modern.iter().zip(variant.iter()) {
            assert_eq!(m.id, v.id, "{}", m.id);
            assert_eq!((m.x, m.y, m.w, m.h), (v.x, v.y, v.w, v.h), "{}", m.id);
            if matches!(
                m.section.as_str(),
                "pattern4" | "tr909" | "tr909f" | "mix909"
            ) {
                assert!(
                    v.part.contains("909") || m.part == v.part,
                    "{}: {} -> {}",
                    m.id,
                    m.part,
                    v.part
                );
            } else {
                assert_eq!(m.part, v.part, "{}", m.id);
            }
        }
        // The spot checks read the table's rows, not its controls: the
        // backgrounds are geometry (`bg`), not controls.
        let rows = rows_909();
        let at = |id: &str| rows.iter().find(|c| c.id == id).unwrap().part.clone();
        assert_eq!(at("tr909.bg"), "bg_tr909_909");
        assert_eq!(at("tr909f.bg"), "bg_tr909_flip_909");
        assert_eq!(at("tr909.step1"), "step909r_2");
        assert_eq!(at("tr909.bd_level"), "knob_909o");
        assert_eq!(at("tr909.bd_tune"), "knob_909w");
        assert_eq!(at("tr909f.pan1"), "knob_909o");
        assert_eq!(at("tr909f.pan2"), "knob_909y");
        assert_eq!(at("pattern4.bg"), "bg_pattern_909");
        assert_eq!(at("pattern4.steps"), "lcd909_0..9,lcd909_blank");
        assert_eq!(at("pattern4.pattern1"), "pat909_1_off");
        assert_eq!(at("mix909.bg"), "bg_mix909_909");
        assert_eq!(at("mix909.dist_label"), "mixlbl909_dist");
    }

    /// The RBR 303 table is the modern table's geometry: the same 780 controls
    /// in the same places, only the two 303 rows repointed at the 303's parts.
    #[test]
    fn layout_303_has_the_same_controls() {
        let modern = controls();
        let variant = controls_303();
        assert_eq!(modern.len(), variant.len());
        for (m, v) in modern.iter().zip(variant.iter()) {
            assert_eq!(m.id, v.id, "{}", m.id);
            assert_eq!((m.x, m.y, m.w, m.h), (v.x, v.y, v.w, v.h), "{}", m.id);
            if matches!(
                m.section.as_str(),
                "pattern1" | "pattern2" | "tb303_1" | "tb303_2" | "mix303_1" | "mix303_2"
            ) {
                assert!(
                    v.part.contains("303") || m.part == v.part,
                    "{}: {} -> {}",
                    m.id,
                    m.part,
                    v.part
                );
            } else {
                assert_eq!(m.part, v.part, "{}", m.id);
            }
        }
        // The spot checks read the table's rows, not its controls: the
        // backgrounds are geometry (`bg`), not controls.
        let rows = rows_303();
        let at = |id: &str| rows.iter().find(|c| c.id == id).unwrap().part.clone();
        assert_eq!(at("pattern1.bg"), "bg_pattern_303");
        assert_eq!(at("pattern1.pattern1"), "pat303_1_on");
        assert_eq!(at("pattern1.bankA"), "bank303_A_on");
        assert_eq!(at("pattern1.steps"), "lcd303_0..9,lcd303_blank");
        assert_eq!(at("tb303_1.bg"), "bg_tb303");
        assert_eq!(at("tb303_1.tune"), "knob_303");
        assert_eq!(at("tb303_2.bg"), "bg_tb303");
        assert_eq!(at("mix303_1.bg"), "bg_mix303_303");
        assert_eq!(at("mix303_1.dist_label"), "mixlbl303_dist");
        assert_eq!(at("mix303_2.bg"), "bg_mix303_303");
    }

    /// The rows meet after each row's top: no row but the panel's own and the
    /// wood rails may straddle a cut, or the focus mode would split the part
    /// across two rows. A part that ends exactly at a cut does not straddle it.
    #[test]
    fn the_rows_leave_clean_cuts_between_rows() {
        let rows = rows();
        let cuts: Vec<f32> = rows
            .iter()
            .filter(|r| r.kind == "row")
            .map(|r| r.y)
            .collect();
        for r in &rows {
            if r.kind == "panel"
                || r.id == "panel_bg.bg"
                || r.id == "wood_left_1.bg"
                || r.id == "wood_left_2.bg"
                || r.id == "wood_right_1.bg"
                || r.id == "wood_right_2.bg"
            {
                // the panel's own background spans the whole panel by design, as the
                // wood rails do (the ORB-338X clone's modern background)
                continue;
            }
            for c in &cuts {
                assert!(
                    !(r.y < *c && *c < r.y + r.h),
                    "{} straddles the cut at {c}",
                    r.id
                );
            }
        }
    }

    /// The backgrounds the modern skin draws, the foregrounds and the focus bars are the art
    /// generator's places, the parts' sizes.
    #[test]
    fn backgrounds_match_the_art_generator() {
        let parts = orb_ui_art::parts::all_parts();
        let l = orb_ui_art::layout::layout(&parts);
        let size = |name: &str| {
            let p = parts.iter().find(|p| p.name == name).unwrap();
            (p.w, p.h)
        };
        let rows = rows();
        let mut want: Vec<(String, f32, f32)> = l
            .backgrounds
            .into_iter()
            .filter(|(n, _, _)| !n.starts_with("focus_"))
            .collect();
        let mut got: Vec<(String, f32, f32)> = rows
            .iter()
            .filter(|r| r.kind == "bg" || r.kind == "logo")
            .map(|r| {
                assert_eq!((r.w, r.h), size(&r.part), "{}", r.id);
                (r.part.clone(), r.x, r.y)
            })
            .collect();
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        got.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(got, want);
        let fg: Vec<(String, f32, f32)> = rows
            .iter()
            .filter(|r| r.kind == "fg")
            .map(|r| {
                assert_eq!((r.w, r.h), size(&r.part), "{}", r.id);
                (r.part.clone(), r.x, r.y)
            })
            .collect();
        assert_eq!(fg, l.foregrounds);
        let bars: Vec<(f32, f32, f32, f32)> = rows
            .iter()
            .filter(|r| r.kind == "focus")
            .map(|r| (r.x, r.y, r.w, r.h))
            .collect();
        let want: Vec<_> = (0..5)
            // the machines' bars sit in the desk left of their plates (the 4 px gap
            // between the pattern column and the panel); the sampler's row has a
            // pattern column too, so its bar sits there like theirs
            .map(|r| (86.0, 165.0 + 115.0 * r as f32, 4.0, 115.0))
            .collect();
        assert_eq!(bars, want);
        // the drum machines' origins are their backgrounds'
        let bg = |id: &str| rows.iter().find(|r| r.id == id).map(|r| (r.x, r.y));
        assert_eq!(bg("tr808.bg"), Some(TR808_ORIGIN));
        assert_eq!(bg("tr909.bg"), Some(TR909_ORIGIN));
    }

    /// The rows' focus areas: x 16..526, y 165 + 115 r (`sub_42ADBB`).
    #[test]
    fn the_rows_focus_areas() {
        let skin = crate::skin::svg::modern();
        let l = skin.layout();
        let at = |x: f32, y: f32| l.row_at(egui::pos2(x, y));
        assert_eq!(at(100.0, 175.0), Some(0));
        assert_eq!(at(100.0, 279.9), Some(0));
        assert_eq!(at(100.0, 280.0), Some(1));
        assert_eq!(at(100.0, 624.0), Some(3));
        // the 3-M4T1C row is the fifth, then the panel ends
        assert_eq!(at(100.0, 625.0), Some(4));
        assert_eq!(at(100.0, 739.9), Some(4));
        assert_eq!(at(100.0, 740.0), None);
        assert_eq!(at(10.0, 175.0), None);
        assert_eq!(at(525.9, 175.0), Some(0));
        assert_eq!(at(526.0, 175.0), None);
        assert_eq!(at(100.0, 20.0), None);
        assert_eq!(l.size, egui::vec2(PANEL_W, PANEL_H));
    }

    /// The tall layout's row of a section is the art generator's: the two tables stay
    /// in step over every section of the table (the art generator owns the sections),
    /// and so do the rows' numbers.
    #[test]
    fn the_row_of_section_matches_the_art_generator() {
        let rows = rows();
        let mut sections: Vec<&str> = rows.iter().map(|r| r.section.as_str()).collect();
        sections.sort_unstable();
        sections.dedup();
        for s in sections {
            assert_eq!(
                crate::skin::row_of_section(s),
                orb_ui_art::layout::row_of_section(s),
                "{s}"
            );
        }
        assert_eq!(crate::skin::ROW_TOP, orb_ui_art::layout::ROW_TOP);
        assert_eq!(crate::skin::ROW_H, orb_ui_art::layout::ROW_H);
        assert_eq!(crate::skin::ROW_COUNT, orb_ui_art::layout::ROW_COUNT);
    }

    /// The logo: the hit rectangle of `sub_42A799` (`sub_479B06(458, 1, 608, 49)` in transport
    /// coordinates, clipped to the transport: panel x 474..607, y 1..48; docs/ui_spec.md
    /// section 3), which the logo part covers exactly.
    #[test]
    fn the_logo() {
        let skin = crate::skin::svg::modern();
        let l = skin.layout();
        let on_logo = |x: f32, y: f32| l.on_logo(egui::pos2(x, y));
        assert!(on_logo(474.0, 1.0) && on_logo(607.9, 48.9));
        assert!(!on_logo(473.9, 10.0) && !on_logo(608.0, 10.0));
        assert!(!on_logo(500.0, 0.9) && !on_logo(500.0, 49.0));
        use orb_ui_art::parts::{LOGO_H, LOGO_W, LOGO_X, LOGO_Y};
        assert_eq!((LOGO_X, LOGO_Y), (474.0, 1.0));
        assert!(on_logo(LOGO_X, LOGO_Y) && on_logo(LOGO_X + LOGO_W - 0.1, LOGO_Y + LOGO_H - 0.1));
        assert!(!on_logo(LOGO_X + LOGO_W, LOGO_Y) && !on_logo(LOGO_X, LOGO_Y + LOGO_H));
    }

    /// The selection marks' places are the art generator's.
    #[test]
    fn the_selection_marks_match_the_art() {
        use orb_ui_art::parts as art;
        let rows = rows();
        let mark = |id: &str| {
            rows.iter()
                .find(|r| r.id == id && r.kind == "mark")
                .unwrap()
        };
        let (o8, o9) = (TR808_ORIGIN, TR909_ORIGIN);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
        for (k, name) in art::NAMES_808.into_iter().enumerate() {
            let m = mark(&format!("tr808.mark_{name}"));
            let (x, y, w, h) = art::LEGEND_808;
            assert!(close(m.x, o8.0 + x + 36.1 * k as f32) && close(m.y, o8.1 + y));
            assert_eq!(
                (m.w, m.h, m.part.as_str()),
                (w, h, format!("sel808_{name}").as_str())
            );
        }
        for (k, name) in art::UPPER_808.into_iter().enumerate() {
            let m = mark(&format!("tr808.mark_{name}"));
            let (x, y, _, _) = art::UPPER_CHIP_808;
            assert!(close(m.x, o8.0 + x + 36.1 * k as f32) && close(m.y, o8.1 + y));
            assert_eq!(m.param("upper"), Some("1"));
        }
        for (i, name) in art::NAMES_909.into_iter().enumerate() {
            let (x, w, _) = art::chip_909(i);
            let m = mark(&format!("tr909.mark_{name}"));
            assert!(close(m.x, o9.0 + x) && close(m.w, w), "chip {i}");
            let sel = crate::art::part(&format!("sel909_{name}")).unwrap();
            assert!((sel.w - w).abs() < 1e-3, "sel909 {i}");
            let (cx, cy) = art::led_909(i);
            let m = mark(&format!("tr909.led_{name}"));
            assert!(
                close(m.x + 2.5, o9.0 + cx) && close(m.y + 2.5, o9.1 + cy),
                "led {i}"
            );
        }
        // the gain-reduction LEDs' colors
        for (i, color) in art::GR_COLORS.into_iter().enumerate() {
            let c = rows
                .iter()
                .find(|r| r.id == format!("comp.gr{}", i + 1))
                .unwrap();
            assert_eq!(c.param("off"), Some(format!("gr_led_off_{color}").as_str()));
        }
    }
}
