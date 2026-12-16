//! Master Rack > Abrir painel Master Rack... (best-of-three P0-7/P0-8): the
//! Master Rack's window —
//! the bitcrusher unit and the peak meters. The window is the Master Rack's
//! home until its skinned panel (P0-2) exists; the controls here are the same
//! settings the `BCSH` chunk carries, and the meters read the player's
//! snapshot.

use std::time::Duration;

use egui::{self, Context, Key, Modifiers};
use orb_engine::bitcrush::{BitcrushSettings, CrushMode};

use crate::app::App;
use crate::layout::DIALOG_MARGIN;
use crate::value_format::{db, hz, percent};

/// How often the window repaints while open, so the LEDs and meters move.
const REPAINT_EVERY: Duration = Duration::from_millis(100);
/// The crush LED display's segments (F38's LED display, best-of-three P0-7).
const CRUSH_LEDS: usize = 8;
/// The peak meters' segments (best-of-three P0-8): 10 segments over -60 dB
/// to 0 dB, 6 dB each.
const METER_SEGMENTS: usize = 10;

/// The color of meter segment `i` (0 is the bottom): the top segment is the
/// 0 dB segment (red), the one below it the -6 dB segment (orange), the rest
/// green.
fn segment_color(i: usize) -> egui::Color32 {
    if i >= 9 {
        egui::Color32::from_rgb(255, 59, 48)
    } else if i == 8 {
        egui::Color32::from_rgb(255, 149, 0)
    } else {
        egui::Color32::from_rgb(48, 209, 88)
    }
}

/// How many of the meter's 10 segments a held peak (linear) lights: 0 below
/// -60 dB, 10 at 0 dB and above.
fn lit_segments(peak: f32) -> usize {
    if !peak.is_finite() || peak <= 0.0 {
        return 0;
    }
    let db = 20.0 * (peak as f64).log10();
    (((db + 60.0) / 6.0).ceil() as i32).clamp(0, METER_SEGMENTS as i32) as usize
}

/// The id of the window of an open (`App::master_serial`).
pub fn master_window_id(serial: u32) -> egui::Id {
    egui::Id::unique(("orb_master_window", serial))
}

/// The RATE knob's rate in Hz, as the window shows it.
fn rate_text(rate_hz: f64) -> String {
    hz(rate_hz)
}

/// A LUFS reading as the Master window shows it: "-inf" before any block
/// has run, one decimal otherwise.
fn lufs_text(v: f64) -> String {
    if v == f64::NEG_INFINITY {
        "-inf".to_string()
    } else {
        format!("{v:.1}")
    }
}

/// A rack unit's name in the Patch section, in the device language.
fn rack_unit_label(unit: &orb_engine::master_rack::RackUnit, pt: bool) -> &'static str {
    use orb_engine::master_rack::RackUnit;
    match unit {
        RackUnit::SubClean => "Sub Clean",
        RackUnit::Eq => "EQ",
        RackUnit::Stereo => {
            if pt {
                "Estéreo"
            } else {
                "Stereo"
            }
        }
        RackUnit::Vinyl => {
            if pt {
                "Vinil"
            } else {
                "Vinyl"
            }
        }
    }
}

// --- deenbee's rack design (Danubio, GPL-3.0), adapted: dark plates,
// cream silk, amber ticks/values, LED switches, round knobs dragged
// vertically (Shift fine, wheel, double click resets), FLIP RACK rear.
const RACK_BG: egui::Color32 = egui::Color32::from_rgb(0x14, 0x15, 0x17);
const RACK_PLATE: egui::Color32 = egui::Color32::from_rgb(0x26, 0x28, 0x2c);
const RACK_EDGE: egui::Color32 = egui::Color32::from_rgb(0x44, 0x47, 0x4d);
const RACK_WELL: egui::Color32 = egui::Color32::from_rgb(0x10, 0x11, 0x13);
const RACK_CREAM: egui::Color32 = egui::Color32::from_rgb(0xe9, 0xe2, 0xd0);
const RACK_LABEL: egui::Color32 = egui::Color32::from_rgb(0xa8, 0xa3, 0x96);
const RACK_AMBER: egui::Color32 = egui::Color32::from_rgb(0xe8, 0xa8, 0x4c);
const RACK_OFF: egui::Color32 = egui::Color32::from_rgb(0x2c, 0x2f, 0x33);
const BAND_COLORS: [egui::Color32; 6] = [
    egui::Color32::from_rgb(0xe2, 0x6a, 0x4c),
    egui::Color32::from_rgb(0xe8, 0xa8, 0x4c),
    egui::Color32::from_rgb(0xd4, 0xd0, 0x4c),
    egui::Color32::from_rgb(0x4c, 0xd0, 0x8c),
    egui::Color32::from_rgb(0x4c, 0xa8, 0xe8),
    egui::Color32::from_rgb(0xa0, 0x7c, 0xe8),
];

fn rack_plate<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(RACK_PLATE)
        .stroke(egui::Stroke::new(1.0, RACK_EDGE))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(10))
        .show(ui, add)
        .inner
}

/// A unit's silk title with its power LED switch (his led_switch).
fn unit_title(ui: &mut egui::Ui, title: &str, on: Option<&mut bool>) {
    ui.horizontal(|ui| {
        if let Some(on) = on {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
            let c = rect.center();
            if *on {
                ui.painter()
                    .circle_filled(c, 8.0, RACK_AMBER.gamma_multiply(0.25));
            }
            ui.painter()
                .circle_filled(c, 4.5, if *on { RACK_AMBER } else { RACK_OFF });
            if resp.clicked() {
                *on = !*on;
            }
            resp.on_hover_text(title);
        }
        ui.label(
            egui::RichText::new(title)
                .color(RACK_CREAM)
                .strong()
                .size(14.0),
        );
    });
}

/// His round knob: 270-degree scale, amber ticks lit to the value, the
/// 303 knob art turning, label and amber value under it.
#[allow(clippy::too_many_arguments)]
fn rack_knob(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    log: bool,
    default: f32,
    fmt: impl Fn(f32) -> String,
) {
    let (lo, hi) = (*range.start(), *range.end());
    let to_t = |v: f32| {
        if log && lo > 0.0 {
            ((v.max(lo).ln() - lo.ln()) / (hi.ln() - lo.ln())).clamp(0.0, 1.0)
        } else {
            ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
        }
    };
    let at = |t: f32| {
        if log && lo > 0.0 {
            (lo.ln() + t * (hi.ln() - lo.ln())).exp()
        } else {
            lo + t * (hi - lo)
        }
    };
    let (cell, resp) =
        ui.allocate_exact_size(egui::vec2(64.0, 86.0), egui::Sense::click_and_drag());
    let mut t = to_t(*value);
    let fine = ui.input(|i| i.modifiers.shift);
    if resp.dragged() {
        t -= resp.drag_delta().y * if fine { 1.0 / 800.0 } else { 1.0 / 160.0 };
    }
    if resp.hovered() {
        let wheel = ui.input(|i| i.smooth_scroll_delta.y);
        t += wheel * if fine { 0.0004 } else { 0.0016 };
    }
    if resp.double_clicked() {
        t = to_t(default);
    }
    t = t.clamp(0.0, 1.0);
    if (t - to_t(*value)).abs() > f32::EPSILON {
        *value = at(t);
    }
    let center = egui::pos2(cell.center().x, cell.top() + 26.0);
    let painter = ui.painter();
    let lit = (t * 10.0 + 0.001).floor() as i32;
    for i in 0..=10 {
        let a = (-135.0 + 27.0 * i as f32).to_radians();
        let dir = egui::vec2(a.sin(), -a.cos());
        let color = if i <= lit { RACK_AMBER } else { RACK_OFF };
        let width = if i == 0 || i == 10 { 2.0 } else { 1.2 };
        painter.line_segment(
            [center + dir * 22.0, center + dir * 25.5],
            egui::Stroke::new(width, color),
        );
    }
    let knob_rect = egui::Rect::from_center_size(center, egui::Vec2::splat(36.0));
    let design = crate::art::knob_design("knob_303");
    crate::app::paint_part(ui, &format!("{}_body", design.name), knob_rect);
    let angle = crate::behavior::knob_angle((t * crate::behavior::KNOB_MAX as f32).round() as i32);
    crate::app::paint_part_rotated(
        ui,
        &format!("{}_pointer", design.name),
        knob_rect,
        Some((
            angle.to_radians(),
            egui::vec2(design.cx / design.w, design.cy / design.h),
        )),
    );
    let painter = ui.painter();
    painter.text(
        egui::pos2(cell.center().x, cell.top() + 54.0),
        egui::Align2::CENTER_TOP,
        label,
        egui::FontId::proportional(10.0),
        RACK_LABEL,
    );
    painter.text(
        egui::pos2(cell.center().x, cell.top() + 68.0),
        egui::Align2::CENTER_TOP,
        fmt(*value),
        egui::FontId::monospace(10.5),
        RACK_AMBER,
    );
    resp.on_hover_text("Drag or wheel: turn. Shift: fine. Double click: reset.");
}

/// The EQ curve well (his ORB-EQ1 display): log frequency, amber curve,
/// one colored dot per band; drag a dot for freq/gain.
fn eq_curve_ui(ui: &mut egui::Ui, eq: &mut orb_engine::master_rack::MasterEqSettings) {
    let width = ui.available_width().clamp(240.0, 560.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 120.0), egui::Sense::drag());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, RACK_WELL);
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0, RACK_EDGE),
        egui::StrokeKind::Inside,
    );
    let x_of = |f: f32| {
        rect.left() + (f.max(20.0).ln() - 20f32.ln()) / (20000f32.ln() - 20f32.ln()) * rect.width()
    };
    let y_of = |g: f32| rect.center().y - g / 15.0 * (rect.height() / 2.0 - 6.0);
    painter.line_segment(
        [
            egui::pos2(rect.left(), y_of(0.0)),
            egui::pos2(rect.right(), y_of(0.0)),
        ],
        egui::Stroke::new(1.0, RACK_OFF),
    );
    for f in [100.0, 1000.0, 10000.0] {
        painter.line_segment(
            [
                egui::pos2(x_of(f), rect.top()),
                egui::pos2(x_of(f), rect.bottom()),
            ],
            egui::Stroke::new(1.0, RACK_OFF),
        );
        painter.text(
            egui::pos2(x_of(f) + 3.0, rect.bottom() - 16.0),
            egui::Align2::LEFT_TOP,
            if f >= 1000.0 {
                format!("{}k", f / 1000.0)
            } else {
                format!("{f:.0}")
            },
            egui::FontId::monospace(9.0),
            RACK_LABEL,
        );
    }
    let gain_at = |f: f32, eq: &orb_engine::master_rack::MasterEqSettings| {
        let mut g = eq.output_db;
        for band in &eq.bands {
            if band.enabled {
                let d = (f.ln() - band.freq.max(20.0).ln()) * band.q.max(0.3);
                g += band.gain_db * (-d * d).exp();
            }
        }
        g
    };
    let points: Vec<egui::Pos2> = (0..=96)
        .map(|i| {
            let f = (20f32.ln() + i as f32 / 96.0 * (20000f32.ln() - 20f32.ln())).exp();
            egui::pos2(x_of(f), y_of(gain_at(f, eq).clamp(-15.0, 15.0)))
        })
        .collect();
    painter.add(egui::Shape::line(
        points,
        egui::Stroke::new(2.0, RACK_AMBER),
    ));
    for (i, band) in eq.bands.iter().enumerate() {
        let c = egui::pos2(x_of(band.freq), y_of(band.gain_db));
        painter.circle_filled(
            c,
            6.0,
            if band.enabled {
                BAND_COLORS[i]
            } else {
                RACK_OFF
            },
        );
        painter.circle_stroke(c, 6.0, egui::Stroke::new(1.0, RACK_CREAM));
    }
    if resp.dragged()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        // nearest band dot follows the pointer: x = freq, y = gain
        let mut best = 0usize;
        let mut best_d = f32::MAX;
        for (i, band) in eq.bands.iter().enumerate() {
            let d = egui::pos2(x_of(band.freq), y_of(band.gain_db)).distance(pos);
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        eq.bands[best].freq = (20f32.ln() + t * (20000f32.ln() - 20f32.ln())).exp();
        eq.bands[best].gain_db =
            ((rect.center().y - pos.y) / (rect.height() / 2.0 - 6.0) * 15.0).clamp(-12.0, 12.0);
        eq.bands[best].enabled = true;
        eq.enabled = true;
    }
}

/// One channel strip's controls (the mastering suite's machine and voice
/// strips): EQ, compressor and saturator, each with its bypass. The labels
/// are built before the slider borrows the setting mutably.
fn strip_ui(ui: &mut egui::Ui, s: &mut orb_engine::mastering::ChannelStripSettings) {
    ui.checkbox(&mut s.enabled, "Ligado");
    ui.label("EQ");
    let hpf = format!("Passa-altas HPF ({:.0} Hz)", s.eq_hpf_hz);
    ui.add(
        egui::Slider::new(&mut s.eq_hpf_hz, 0.0..=500.0)
            .logarithmic(true)
            .text(hpf),
    );
    let f1 = format!("Pico 1: frequência ({:.0} Hz)", s.eq_peak1_freq_hz);
    ui.add(
        egui::Slider::new(&mut s.eq_peak1_freq_hz, 40.0..=8000.0)
            .logarithmic(true)
            .text(f1),
    );
    let g1 = format!("Pico 1: ganho ({:.1} dB)", s.eq_peak1_gain_db);
    ui.add(egui::Slider::new(&mut s.eq_peak1_gain_db, -12.0..=12.0).text(g1));
    let f2 = format!("Pico 2: frequência ({:.0} Hz)", s.eq_peak2_freq_hz);
    ui.add(
        egui::Slider::new(&mut s.eq_peak2_freq_hz, 40.0..=8000.0)
            .logarithmic(true)
            .text(f2),
    );
    let g2 = format!("Pico 2: ganho ({:.1} dB)", s.eq_peak2_gain_db);
    ui.add(egui::Slider::new(&mut s.eq_peak2_gain_db, -12.0..=12.0).text(g2));
    let sh = format!("Prateleira de agudos: ganho ({:.1} dB)", s.eq_shelf_gain_db);
    ui.add(egui::Slider::new(&mut s.eq_shelf_gain_db, -12.0..=12.0).text(sh));
    let lpf = format!("Passa-baixas LPF ({:.0} Hz)", s.eq_lpf_hz);
    ui.add(
        egui::Slider::new(&mut s.eq_lpf_hz, 0.0..=20000.0)
            .logarithmic(true)
            .text(lpf),
    );
    ui.checkbox(&mut s.eq_bypass, "Ignorar EQ");
    ui.label("Compressor");
    let th = format!("Limiar ({:.1} dB)", s.comp_threshold_db);
    ui.add(egui::Slider::new(&mut s.comp_threshold_db, -60.0..=0.0).text(th));
    let ra = format!("Razão ({:.1}:1)", s.comp_ratio);
    ui.add(
        egui::Slider::new(&mut s.comp_ratio, 1.0..=20.0)
            .logarithmic(true)
            .text(ra),
    );
    let at = format!("Ataque ({:.1} ms)", s.comp_attack_ms);
    ui.add(
        egui::Slider::new(&mut s.comp_attack_ms, 0.1..=100.0)
            .logarithmic(true)
            .text(at),
    );
    let re = format!("Liberação ({:.0} ms)", s.comp_release_ms);
    ui.add(
        egui::Slider::new(&mut s.comp_release_ms, 10.0..=1000.0)
            .logarithmic(true)
            .text(re),
    );
    ui.checkbox(&mut s.comp_bypass, "Ignorar compressor");
    ui.label("Saturador");
    let dr = format!("Intensidade ({:.1} dB)", s.sat_drive_db);
    ui.add(egui::Slider::new(&mut s.sat_drive_db, 0.0..=12.0).text(dr));
    let mx = format!("Mistura ({:.0}%)", s.sat_mix * 100.0);
    ui.add(egui::Slider::new(&mut s.sat_mix, 0.0..=1.0).text(mx));
    ui.checkbox(&mut s.sat_bypass, "Ignorar saturador");
}

/// The rack EQ's controls: on/off, low/high cuts, the 6 bands (on/off,
/// log freq, gain, Q, Stereo/Mid/Side target) and the output gain.
/// Ranges are `MasterRackSettings::sanitize`'s.
fn eq_ui(ui: &mut egui::Ui, eq: &mut orb_engine::master_rack::MasterEqSettings, pt: bool) {
    use orb_engine::master_rack::EqTarget;
    eq_curve_ui(ui, eq);
    ui.horizontal_wrapped(|ui| {
        rack_knob(
            ui,
            if pt { "CORTE GRAVE" } else { "LOW CUT" },
            &mut eq.low_cut.freq,
            20.0..=400.0,
            true,
            20.0,
            |v| hz(v as f64),
        );
        rack_knob(
            ui,
            if pt { "CORTE AGUDO" } else { "HIGH CUT" },
            &mut eq.high_cut.freq,
            3_000.0..=20_000.0,
            true,
            20_000.0,
            |v| hz(v as f64),
        );
        rack_knob(
            ui,
            if pt { "SAÍDA" } else { "OUTPUT" },
            &mut eq.output_db,
            -12.0..=12.0,
            false,
            0.0,
            |v| db(v as f64),
        );
        ui.vertical(|ui| {
            ui.checkbox(
                &mut eq.low_cut.enabled,
                if pt { "Corte grave" } else { "Low cut" },
            );
            ui.checkbox(&mut eq.low_cut.steep, "24 dB/oct");
            ui.checkbox(
                &mut eq.high_cut.enabled,
                if pt { "Corte agudo" } else { "High cut" },
            );
            ui.checkbox(&mut eq.high_cut.steep, "24 dB/oct");
        });
    });
    for (i, band) in eq.bands.iter_mut().enumerate() {
        ui.horizontal_wrapped(|ui| {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
            ui.painter().circle_filled(
                rect.center(),
                6.0,
                if band.enabled {
                    BAND_COLORS[i]
                } else {
                    RACK_OFF
                },
            );
            if resp.clicked() {
                band.enabled = !band.enabled;
            }
            ui.label(
                egui::RichText::new(format!("{}", i + 1))
                    .color(BAND_COLORS[i])
                    .strong(),
            );
            rack_knob(
                ui,
                if pt { "FREQ" } else { "FREQ" },
                &mut band.freq,
                20.0..=20_000.0,
                true,
                [60.0, 200.0, 800.0, 2500.0, 6000.0, 12000.0][i],
                |v| hz(v as f64),
            );
            rack_knob(
                ui,
                if pt { "GANHO" } else { "GAIN" },
                &mut band.gain_db,
                -12.0..=12.0,
                false,
                0.0,
                |v| db(v as f64),
            );
            rack_knob(ui, "Q", &mut band.q, 0.3..=10.0, true, 1.0, |v| {
                format!("{v:.2}")
            });
            ui.vertical(|ui| {
                ui.radio_value(&mut band.target, EqTarget::Stereo, "Stereo");
                ui.radio_value(&mut band.target, EqTarget::Mid, "Mid");
                ui.radio_value(&mut band.target, EqTarget::Side, "Side");
            });
        });
    }
}

/// The vinyl unit's controls beyond on/off and its preset: cartridge,
/// 33/45 rpm and the eight 0..1 amounts.
fn vinyl_ui(ui: &mut egui::Ui, v: &mut orb_engine::master_rack::VinylSettings, pt: bool) {
    use orb_engine::master_rack::Cartridge;
    ui.horizontal(|ui| {
        ui.label(if pt { "Cápsula" } else { "Cartridge" });
        for (cart, label) in [
            (
                Cartridge::MovingMagnet,
                if pt { "Ímã móvel" } else { "Moving magnet" },
            ),
            (
                Cartridge::MovingCoil,
                if pt { "Bobina móvel" } else { "Moving coil" },
            ),
            (Cartridge::Ceramic, if pt { "Cerâmica" } else { "Ceramic" }),
            (Cartridge::Shellac, if pt { "Goma-laca" } else { "Shellac" }),
        ] {
            ui.radio_value(&mut v.cartridge, cart, label);
        }
    });
    ui.checkbox(&mut v.rpm45, "45 rpm");
    ui.horizontal_wrapped(|ui| {
        for (amount, label) in [
            (&mut v.crackle, "CRACKLE"),
            (&mut v.density, if pt { "DENSIDADE" } else { "DENSITY" }),
            (&mut v.hiss, if pt { "CHIADO" } else { "HISS" }),
            (&mut v.rumble, "RUMBLE"),
            (&mut v.wow, "WOW"),
            (&mut v.flutter, "FLUTTER"),
            (&mut v.wear, if pt { "DESGASTE" } else { "WEAR" }),
            (&mut v.mix, if pt { "MISTURA" } else { "MIX" }),
        ] {
            rack_knob(ui, label, amount, 0.0..=1.0, false, 0.0, |x| {
                percent(x as f64)
            });
        }
    });
}

/// The L/R correlation meter (-1..+1, from the snapshot's LUFS reading):
/// a bar growing from the center, green in phase, red out of phase.
fn correlation_ui(ui: &mut egui::Ui, correlation: Option<f64>, pt: bool) {
    ui.horizontal(|ui| {
        ui.label(if pt { "Correlação" } else { "Correlation" });
        let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 10.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, 2.0, egui::Color32::from_rgb(48, 48, 48));
        let center = rect.center().x;
        if let Some(c) = correlation.filter(|c| c.is_finite()) {
            let c = c.clamp(-1.0, 1.0) as f32;
            let x = center + c * rect.width() / 2.0;
            let bar = egui::Rect::from_min_max(
                egui::pos2(center.min(x), rect.top()),
                egui::pos2(center.max(x), rect.bottom()),
            );
            let color = if c < 0.0 {
                egui::Color32::from_rgb(255, 59, 48)
            } else {
                egui::Color32::from_rgb(48, 209, 88)
            };
            ui.painter().rect_filled(bar, 2.0, color);
            ui.label(format!("{c:+.2}"));
        } else {
            ui.label("—");
        }
        // the center (0) tick, over the bar
        ui.painter().line_segment(
            [
                egui::pos2(center, rect.top()),
                egui::pos2(center, rect.bottom()),
            ],
            egui::Stroke::new(1.0, egui::Color32::from_gray(160)),
        );
    });
    ui.label("-1 · 0 · +1");
}

/// How many of the crush display's LEDs the peak lights: 8 segments over
/// -48 dB to 0 dB.
fn crush_lit(peak: f32) -> usize {
    if peak <= 0.0 {
        return 0;
    }
    let db = 20.0 * (peak as f64).log10();
    (((db + 48.0) / 6.0).ceil() as i32).clamp(0, CRUSH_LEDS as i32) as usize
}

impl App {
    /// Options > Master...
    pub fn show_master(&mut self) {
        if !self.master_open {
            // a new id: no stored place, so the window opens at its default, the center
            self.master_serial += 1;
        } else {
            self.raise_window(self.master_id());
        }
        self.master_open = true;
    }

    /// The id of the window now (for tests).
    pub fn master_id(&self) -> egui::Id {
        master_window_id(self.master_serial)
    }

    /// Whether the window is open.
    pub fn master_is_open(&self) -> bool {
        self.master_open
    }

    /// Draws the window when it is open. Escape and the close button close it.
    pub fn master_ui(&mut self, ctx: &Context) {
        if !self.master_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.master_open = false;
            return;
        }
        crate::preset_library::ensure_index();
        if let Some(token) = self.preset_download
            && let Some(result) = crate::preset_library::poll_preset(token)
        {
            self.preset_download = None;
            match result {
                Ok(got) => {
                    // o preset online aplica os valores; o nome grava no
                    // chunk MBUS v2 e a música soa sem rede depois
                    self.master_bus = got.master_bus;
                    self.master_bus.preset = orb_engine::mastering::MasterPreset::None;
                    if let Some(ms) = got.machine_strips {
                        self.machine_strips = ms;
                    }
                    if let Some(vs) = got.voice_strips {
                        self.voice_strips = vs;
                    }
                    self.master_preset_name = got.name;
                    self.preset_error = None;
                    self.doc.modified = true;
                    self.studio_start();
                }
                Err(e) => self.preset_error = Some(e),
            }
        }
        let mut open = true;
        let mut bc = self.bitcrush;
        let mut mr = self.master_rack;
        let mut mb = self.master_bus;
        let mut ms = self.machine_strips;
        let mut vs = self.voice_strips;
        let snapshot = self.link.as_mut().map(|link| link.player().snapshot());
        let crush_peak = snapshot.map(|s| s.crush_peak).unwrap_or(0.0);
        let meters = snapshot.map(|s| (s.master_peak, s.channel_peak));
        let lufs = snapshot.map(|s| s.lufs);
        let screen = ctx.content_rect();
        let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
        // "Master Rack" in both languages (Elton, 16/12/2026): the name he
        // looks for in the bar is the name on the window.
        egui::Window::new("Master Rack")
            .id(master_window_id(self.master_serial))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .constrain(true)
            .frame(
                egui::Frame::new()
                    .fill(RACK_BG)
                    .stroke(egui::Stroke::new(1.0, RACK_EDGE))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::same(12)),
            )
            .max_width((screen.width() - 2.0 * DIALOG_MARGIN).clamp(200.0, 720.0))
            .max_height((screen.height() - 2.0 * DIALOG_MARGIN).max(200.0))
            .show(ctx, |ui| {
                ui.set_max_width((screen.width() - 2.0 * DIALOG_MARGIN - 24.0).clamp(176.0, 696.0));
                ui.visuals_mut().override_text_color = Some(RACK_CREAM);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .max_height((screen.height() - 2.0 * DIALOG_MARGIN - 50.0).max(60.0))
                    .show(ui, |ui| {
                        // Master Rack front layer (Elton, 15/12/2026
                        // 22:01; concept Danubio/deenbee, GPL-3.0):
                        // Trim/Sub Clean/EQ6/Stereo/Vinyl before the
                        // BCSH below and the master bus. His factory
                        // presets apply rack + bus together; the EQ
                        // and vinyl presets replace only their unit.
                        // His design (Danubio/deenbee, GPL-3.0): a rack
                        // of dark plates, one per unit, LED + knobs;
                        // FLIP RACK turns it to the patch rear below.
                        let flip_id = master_window_id(self.master_serial).with("flip");
                        let mut flipped = ui.data(|d| d.get_temp::<bool>(flip_id)).unwrap_or(false);
                        rack_plate(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                unit_title(ui, "MASTER RACK", Some(&mut mr.enabled));
                                ui.label(
                                    egui::RichText::new(if pt {
                                        "Preset do rack (deenbee) + nossos"
                                    } else {
                                        "Rack preset (deenbee) + ours"
                                    })
                                    .color(RACK_LABEL),
                                );
                                egui::ComboBox::from_id_salt("rack_preset")
                                    .selected_text(if pt { "Escolher…" } else { "Choose…" })
                                    .show_ui(ui, |ui| {
                                        for preset in orb_engine::master_rack::factory_presets() {
                                            if ui
                                                .selectable_label(false, preset.name)
                                                .on_hover_text(preset.description)
                                                .clicked()
                                            {
                                                mr = preset.rack;
                                                mb = preset.bus;
                                                self.master_preset_name.clear();
                                            }
                                        }
                                    });
                                if ui
                                    .button(
                                        egui::RichText::new("FLIP RACK").color(RACK_AMBER).strong(),
                                    )
                                    .clicked()
                                {
                                    flipped = !flipped;
                                    ui.data_mut(|d| d.insert_temp(flip_id, flipped));
                                }
                            });
                        });
                        if !flipped {
                            ui.horizontal_wrapped(|ui| {
                                rack_plate(ui, |ui| {
                                    unit_title(ui, "TRIM", None);
                                    rack_knob(
                                        ui,
                                        "TRIM",
                                        &mut mr.trim_db,
                                        -24.0..=24.0,
                                        false,
                                        0.0,
                                        |v| db(v as f64),
                                    );
                                });
                                rack_plate(ui, |ui| {
                                    unit_title(ui, "SUB CLEAN", Some(&mut mr.sub_clean.enabled));
                                    rack_knob(
                                        ui,
                                        "24 dB/oct",
                                        &mut mr.sub_clean.cutoff_hz,
                                        20.0..=40.0,
                                        false,
                                        25.0,
                                        |v| format!("{v:.0} Hz"),
                                    );
                                });
                                rack_plate(ui, |ui| {
                                    unit_title(
                                        ui,
                                        if pt { "ESTÉREO" } else { "STEREO" },
                                        Some(&mut mr.stereo.enabled),
                                    );
                                    ui.horizontal(|ui| {
                                        rack_knob(
                                            ui,
                                            if pt { "LARGURA" } else { "WIDTH" },
                                            &mut mr.stereo.width,
                                            0.0..=2.0,
                                            false,
                                            1.0,
                                            |v| percent(v as f64),
                                        );
                                        rack_knob(
                                            ui,
                                            if pt { "GRAVE MONO" } else { "BASS MONO" },
                                            &mut mr.stereo.bass_mono_freq,
                                            60.0..=150.0,
                                            false,
                                            100.0,
                                            |v| format!("{v:.0} Hz"),
                                        );
                                    });
                                    ui.checkbox(
                                        &mut mr.stereo.bass_mono_enabled,
                                        if pt { "Grave mono" } else { "Bass mono" },
                                    );
                                });
                            });
                            rack_plate(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    unit_title(
                                        ui,
                                        if pt {
                                            "RBR-EQ1 · 6 BANDAS M/S"
                                        } else {
                                            "RBR-EQ1 · 6-BAND M/S"
                                        },
                                        Some(&mut mr.eq.enabled),
                                    );
                                    ui.label(
                                        egui::RichText::new(if pt {
                                            "Preset de EQ"
                                        } else {
                                            "EQ preset"
                                        })
                                        .color(RACK_LABEL),
                                    );
                                    egui::ComboBox::from_id_salt("rack_eq_preset")
                                        .selected_text(if pt { "Escolher…" } else { "Choose…" })
                                        .show_ui(ui, |ui| {
                                            for preset in orb_engine::master_rack::eq_presets() {
                                                if ui
                                                    .selectable_label(false, preset.name)
                                                    .on_hover_text(preset.description)
                                                    .clicked()
                                                {
                                                    mr.eq = preset.eq;
                                                    mr.enabled = true;
                                                }
                                            }
                                        });
                                });
                                eq_ui(ui, &mut mr.eq, pt);
                            });
                            rack_plate(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    unit_title(
                                        ui,
                                        if pt { "VINIL" } else { "VINYL" },
                                        Some(&mut mr.vinyl.enabled),
                                    );
                                    ui.label(
                                        egui::RichText::new(if pt {
                                            "Preset de vinil"
                                        } else {
                                            "Vinyl preset"
                                        })
                                        .color(RACK_LABEL),
                                    );
                                    egui::ComboBox::from_id_salt("rack_vinyl_preset")
                                        .selected_text(if pt { "Escolher…" } else { "Choose…" })
                                        .show_ui(ui, |ui| {
                                            for preset in orb_engine::master_rack::vinyl_presets() {
                                                if ui
                                                    .selectable_label(false, preset.name)
                                                    .on_hover_text(preset.description)
                                                    .clicked()
                                                {
                                                    mr.vinyl = preset.vinyl;
                                                    mr.enabled = true;
                                                }
                                            }
                                        });
                                });
                                vinyl_ui(ui, &mut mr.vinyl, pt);
                            });
                        } else {
                            // Patch (the rack's rear, deenbee's patchbay): the
                            // order the four units run in, and the LFO that
                            // moves one of them. `mr` differing from the app's
                            // rack below marks the song modified and restarts
                            // the studio, as every control here does.
                            ui.heading(if pt {
                                "Patch (traseira)"
                            } else {
                                "Patch (rear)"
                            });
                            // cables between the jacks, in signal order
                            {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width().clamp(240.0, 560.0), 64.0),
                                    egui::Sense::hover(),
                                );
                                let painter = ui.painter();
                                painter.rect_filled(rect, 4.0, RACK_WELL);
                                let n = mr.patch.order.len().max(1) as f32;
                                let jack = |i: usize| {
                                    egui::pos2(
                                        rect.left() + (i as f32 + 0.5) / n * rect.width(),
                                        rect.center().y,
                                    )
                                };
                                for i in 0..mr.patch.order.len() {
                                    let c = jack(i);
                                    painter.circle_filled(
                                        c,
                                        9.0,
                                        egui::Color32::from_rgb(0x0c, 0x0c, 0x0d),
                                    );
                                    painter.circle_stroke(
                                        c,
                                        9.0,
                                        egui::Stroke::new(2.0, RACK_CREAM),
                                    );
                                    painter.text(
                                        egui::pos2(c.x, rect.top() + 6.0),
                                        egui::Align2::CENTER_TOP,
                                        rack_unit_label(&mr.patch.order[i], pt),
                                        egui::FontId::proportional(10.0),
                                        RACK_LABEL,
                                    );
                                    if i + 1 < mr.patch.order.len() {
                                        let next = jack(i + 1);
                                        let mid =
                                            egui::pos2((c.x + next.x) / 2.0, rect.bottom() - 8.0);
                                        painter.add(egui::Shape::line(
                                            vec![c, mid, next],
                                            egui::Stroke::new(3.0, BAND_COLORS[i % 6]),
                                        ));
                                    }
                                }
                            }
                            ui.label(if pt {
                                "Ordem das unidades"
                            } else {
                                "Unit order"
                            });
                            for i in 0..mr.patch.order.len() {
                                let label = format!(
                                    "{}. {}",
                                    i + 1,
                                    rack_unit_label(&mr.patch.order[i], pt)
                                );
                                ui.horizontal(|ui| {
                                    ui.label(label);
                                    let up = ui
                                        .add_enabled(i > 0, egui::Button::new("↑"))
                                        .on_hover_text(if pt { "Subir" } else { "Move up" });
                                    if up.clicked() {
                                        mr.patch.order.swap(i, i - 1);
                                    }
                                    let down = ui
                                        .add_enabled(
                                            i + 1 < mr.patch.order.len(),
                                            egui::Button::new("↓"),
                                        )
                                        .on_hover_text(if pt { "Descer" } else { "Move down" });
                                    if down.clicked() {
                                        mr.patch.order.swap(i, i + 1);
                                    }
                                });
                            }
                            ui.checkbox(
                                &mut mr.patch.lfo.enabled,
                                if pt { "LFO ligado" } else { "LFO on" },
                            );
                            ui.horizontal(|ui| {
                                ui.label(if pt { "Alvo do LFO" } else { "LFO target" });
                                use orb_engine::master_rack::LfoTarget;
                                for (target, label) in [
                                    (LfoTarget::Trim, "Trim"),
                                    (LfoTarget::Width, if pt { "Largura" } else { "Width" }),
                                    (
                                        LfoTarget::EqOutput,
                                        if pt { "Saída EQ" } else { "EQ output" },
                                    ),
                                ] {
                                    let selected = std::mem::discriminant(&mr.patch.lfo.target)
                                        == std::mem::discriminant(&target);
                                    if ui.selectable_label(selected, label).clicked() {
                                        mr.patch.lfo.target = target;
                                    }
                                }
                            });
                            ui.add(
                                egui::Slider::new(&mut mr.patch.lfo.rate_hz, 0.01..=20.0)
                                    .logarithmic(true)
                                    .text(if pt { "TAXA DO LFO" } else { "LFO RATE" })
                                    .custom_formatter(|v, _| hz(v)),
                            );
                            ui.add(
                                egui::Slider::new(&mut mr.patch.lfo.depth, 0.0..=1.0)
                                    .text(if pt {
                                        "PROFUNDIDADE DO LFO"
                                    } else {
                                        "LFO DEPTH"
                                    })
                                    .custom_formatter(|v, _| percent(v)),
                            );
                        }
                        // Bitcrusher (best-of-three P0-7)
                        ui.heading("Bitcrusher");
                        ui.checkbox(&mut bc.enabled, "On");
                        ui.horizontal(|ui| {
                            ui.label("Mode");
                            for mode in CrushMode::ALL {
                                ui.radio_value(&mut bc.mode, mode, mode.name());
                            }
                        });
                        // The label names the control and the value beside
                        // the slider carries its unit; the raw 0..1 setting
                        // never shows.
                        ui.add(
                            egui::Slider::new(&mut bc.rate, 0.0..=1.0)
                                .text("RATE")
                                .custom_formatter(|v, _| {
                                    rate_text(BitcrushSettings::rate_hz_from(v))
                                }),
                        );
                        ui.add(
                            egui::Slider::new(&mut bc.bits, 1.0..=16.0)
                                .text("BITS")
                                .custom_formatter(|v, _| format!("{v:.1} bits")),
                        );
                        ui.add(
                            egui::Slider::new(&mut bc.mix, 0.0..=1.0)
                                .text("MIX")
                                .custom_formatter(|v, _| percent(v)),
                        );
                        ui.add(
                            egui::Slider::new(&mut bc.level_db, -24.0..=6.0)
                                .text("LEVEL")
                                .custom_formatter(|v, _| db(v)),
                        );
                        // the crushed signal's LED display
                        ui.horizontal(|ui| {
                            ui.label("CRUSH");
                            let lit = crush_lit(crush_peak);
                            for i in 0..CRUSH_LEDS {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(10.0, 10.0),
                                    egui::Sense::hover(),
                                );
                                let on = i < lit;
                                let color = if on {
                                    egui::Color32::from_rgb(255, 122, 28)
                                } else {
                                    egui::Color32::from_rgb(48, 48, 48)
                                };
                                ui.painter().rect_filled(rect, 2.0, color);
                            }
                        });
                        // the peak meters (best-of-three P0-8): master L/R
                        // and one per channel, each 10 segments over -60 dB
                        // to 0 dB with a CLIP latch. The held peak drives
                        // the segments.
                        ui.heading(if pt { "Medidores" } else { "Meters" });
                        if let Some((master, channels)) = meters {
                            let labels = ["L", "R", "303-1", "303-2", "808", "909"];
                            let readings = [
                                master[0],
                                master[1],
                                channels[0],
                                channels[1],
                                channels[2],
                                channels[3],
                            ];
                            ui.horizontal(|ui| {
                                for (label, reading) in labels.iter().zip(readings) {
                                    ui.vertical(|ui| {
                                        let lit = lit_segments(reading.hold);
                                        for i in (0..METER_SEGMENTS).rev() {
                                            let (rect, _) = ui.allocate_exact_size(
                                                egui::vec2(10.0, 6.0),
                                                egui::Sense::hover(),
                                            );
                                            let color = if i < lit {
                                                segment_color(i)
                                            } else {
                                                egui::Color32::from_rgb(48, 48, 48)
                                            };
                                            ui.painter().rect_filled(rect, 1.0, color);
                                        }
                                        ui.label(*label);
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(10.0, 10.0),
                                            egui::Sense::hover(),
                                        );
                                        let color = if reading.clip {
                                            egui::Color32::from_rgb(255, 59, 48)
                                        } else {
                                            egui::Color32::from_rgb(48, 48, 48)
                                        };
                                        ui.painter().rect_filled(rect, 2.0, color);
                                        ui.label("CLIP");
                                    });
                                }
                            });
                        }
                        correlation_ui(ui, lufs.map(|l| l.correlation), pt);
                        // Master Bus (the mastering suite, D-MST-1..7)
                        ui.heading("Barramento de masterização");
                        ui.checkbox(&mut mb.enabled, "Ligado");
                        // the preset selector: a choice applies the whole
                        // preset chain at once
                        let mut preset = mb.preset;
                        let mut remote_choice: Option<String> = None;
                        let shown = if !self.master_preset_name.is_empty() {
                            self.master_preset_name.clone()
                        } else if preset == orb_engine::mastering::MasterPreset::None {
                            "Nenhuma".to_string()
                        } else {
                            preset.name().to_string()
                        };
                        // a biblioteca online: preset novo no GitHub entra
                        // sozinho, sem mexer no app; um remoto com nome de
                        // embutido substitui o embutido (override), que
                        // some da lista
                        let remote = crate::preset_library::remote_presets();
                        ui.horizontal(|ui| {
                            ui.label(match crate::locale::device_language() {
                                crate::locale::Language::Portuguese => "Preset de masterização",
                                crate::locale::Language::English => "Mastering preset",
                            });
                            egui::ComboBox::from_id_salt("master_preset")
                                .selected_text(shown)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut preset,
                                        orb_engine::mastering::MasterPreset::None,
                                        "Nenhuma",
                                    );
                                    for p in crate::preset_library::visible_embedded(&remote) {
                                        ui.selectable_value(&mut preset, p, p.name());
                                    }
                                    if !remote.is_empty() {
                                        ui.separator();
                                        ui.label("Na internet (GitHub)");
                                        for r in &remote {
                                            if ui.selectable_label(false, &r.name).clicked() {
                                                remote_choice = Some(r.name.clone());
                                            }
                                        }
                                    }
                                });
                        });
                        if self.preset_download.is_some() {
                            ui.label("Baixando predefinição…");
                        }
                        if let Some(e) = &self.preset_error {
                            ui.label(format!("Predefinição online: {e}"));
                        }
                        if remote.is_empty()
                            && let Some(e) = crate::preset_library::index_error()
                        {
                            ui.label(format!("Biblioteca online indisponível: {e}"));
                        }
                        if let Some(name) = remote_choice {
                            self.preset_error = None;
                            self.preset_download = crate::preset_library::request_preset(&name);
                            if self.preset_download.is_none() {
                                self.preset_error = Some(format!("{name} não está mais no índice"));
                            }
                        }
                        if preset != mb.preset {
                            mb = orb_engine::mastering::MasterBusSettings::preset(preset);
                            self.master_preset_name.clear();
                        }
                        ui.label("EQ");
                        let hpf = format!("Passa-altas HPF ({:.0} Hz)", mb.eq_hpf_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.eq_hpf_hz, 0.0..=500.0)
                                .logarithmic(true)
                                .text(hpf),
                        );
                        let f1 = format!("Pico 1: frequência ({:.0} Hz)", mb.eq_peak_freq_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.eq_peak_freq_hz, 40.0..=8000.0)
                                .logarithmic(true)
                                .text(f1),
                        );
                        let g1 = format!("Pico 1: ganho ({:.1} dB)", mb.eq_peak_gain_db);
                        ui.add(egui::Slider::new(&mut mb.eq_peak_gain_db, -12.0..=12.0).text(g1));
                        let f2 = format!("Pico 2: frequência ({:.0} Hz)", mb.eq_peak2_freq_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.eq_peak2_freq_hz, 40.0..=8000.0)
                                .logarithmic(true)
                                .text(f2),
                        );
                        let g2 = format!("Pico 2: ganho ({:.1} dB)", mb.eq_peak2_gain_db);
                        ui.add(egui::Slider::new(&mut mb.eq_peak2_gain_db, -12.0..=12.0).text(g2));
                        let sf = format!(
                            "Prateleira de agudos: frequência ({:.0} Hz)",
                            mb.eq_shelf_freq_hz
                        );
                        ui.add(
                            egui::Slider::new(&mut mb.eq_shelf_freq_hz, 8000.0..=16000.0)
                                .logarithmic(true)
                                .text(sf),
                        );
                        let sg = format!(
                            "Prateleira de agudos: ganho ({:.1} dB)",
                            mb.eq_shelf_gain_db
                        );
                        ui.add(egui::Slider::new(&mut mb.eq_shelf_gain_db, -12.0..=12.0).text(sg));
                        ui.checkbox(&mut mb.eq_bypass, "Ignorar EQ");
                        ui.label("Cola (compressor de barramento)");
                        let th = format!("Limiar ({:.1} dB)", mb.glue_threshold_db);
                        ui.add(egui::Slider::new(&mut mb.glue_threshold_db, -60.0..=0.0).text(th));
                        let ra = format!("Razão ({:.1}:1)", mb.glue_ratio);
                        ui.add(
                            egui::Slider::new(&mut mb.glue_ratio, 1.0..=10.0)
                                .logarithmic(true)
                                .text(ra),
                        );
                        let at = format!("Ataque ({:.1} ms)", mb.glue_attack_ms);
                        ui.add(
                            egui::Slider::new(&mut mb.glue_attack_ms, 0.1..=100.0)
                                .logarithmic(true)
                                .text(at),
                        );
                        let re = format!("Liberação ({:.0} ms)", mb.glue_release_ms);
                        ui.add(
                            egui::Slider::new(&mut mb.glue_release_ms, 10.0..=1000.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        let mk = format!("Compensação ({:.1} dB)", mb.glue_makeup_db);
                        ui.add(egui::Slider::new(&mut mb.glue_makeup_db, 0.0..=12.0).text(mk));
                        ui.checkbox(&mut mb.glue_bypass, "Ignorar cola");
                        ui.label("Multibanda");
                        let xl = format!("Corte dos graves ({:.0} Hz)", mb.mb_xover_low_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.mb_xover_low_hz, 40.0..=800.0)
                                .logarithmic(true)
                                .text(xl),
                        );
                        let xh = format!("Corte dos agudos ({:.0} Hz)", mb.mb_xover_high_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.mb_xover_high_hz, 800.0..=12000.0)
                                .logarithmic(true)
                                .text(xh),
                        );
                        for (band, name) in ["Graves", "Médios", "Agudos"].iter().enumerate() {
                            let t = format!("{name}: limiar ({:.1} dB)", mb.mb_threshold_db[band]);
                            ui.add(
                                egui::Slider::new(&mut mb.mb_threshold_db[band], -60.0..=0.0)
                                    .text(t),
                            );
                            let r = format!("{name}: razão ({:.1}:1)", mb.mb_ratio[band]);
                            ui.add(
                                egui::Slider::new(&mut mb.mb_ratio[band], 1.0..=10.0)
                                    .logarithmic(true)
                                    .text(r),
                            );
                            let g = format!("{name}: ganho ({:.1} dB)", mb.mb_gain_db[band]);
                            ui.add(
                                egui::Slider::new(&mut mb.mb_gain_db[band], -12.0..=12.0).text(g),
                            );
                        }
                        let at = format!("Ataque ({:.1} ms)", mb.mb_attack_ms);
                        ui.add(
                            egui::Slider::new(&mut mb.mb_attack_ms, 0.1..=100.0)
                                .logarithmic(true)
                                .text(at),
                        );
                        let re = format!("Liberação ({:.0} ms)", mb.mb_release_ms);
                        ui.add(
                            egui::Slider::new(&mut mb.mb_release_ms, 10.0..=1000.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        ui.checkbox(&mut mb.mb_bypass, "Ignorar multibanda");
                        ui.label("Saturador");
                        let dr = format!("Intensidade ({:.1} dB)", mb.sat_drive_db);
                        ui.add(egui::Slider::new(&mut mb.sat_drive_db, 0.0..=12.0).text(dr));
                        let mx = format!("Mistura ({:.0}%)", mb.sat_mix * 100.0);
                        ui.add(egui::Slider::new(&mut mb.sat_mix, 0.0..=1.0).text(mx));
                        ui.checkbox(&mut mb.sat_bypass, "Ignorar saturador");
                        ui.label("Ceifador (clipper)");
                        let dr = format!("Intensidade ({:.1} dB)", mb.clip_drive_db);
                        ui.add(egui::Slider::new(&mut mb.clip_drive_db, 0.0..=12.0).text(dr));
                        let kn = format!("Joelho ({:.1} dB)", mb.clip_knee_db);
                        ui.add(egui::Slider::new(&mut mb.clip_knee_db, 0.0..=6.0).text(kn));
                        ui.checkbox(&mut mb.clip_bypass, "Ignorar ceifador");
                        ui.label("Imagem estéreo");
                        let mo = format!("Mono abaixo de ({:.0} Hz)", mb.img_mono_hz);
                        ui.add(
                            egui::Slider::new(&mut mb.img_mono_hz, 20.0..=500.0)
                                .logarithmic(true)
                                .text(mo),
                        );
                        let wd = format!("Largura ({:.2})", mb.img_width);
                        ui.add(egui::Slider::new(&mut mb.img_width, 0.0..=2.0).text(wd));
                        ui.checkbox(&mut mb.img_bypass, "Ignorar imagem estéreo");
                        ui.label("Limitador");
                        let cc = format!("Teto clube ({:.1} dBTP)", mb.lim_ceiling_club_db);
                        ui.add(
                            egui::Slider::new(&mut mb.lim_ceiling_club_db, -12.0..=0.0).text(cc),
                        );
                        let cs = format!("Teto streaming ({:.1} dBTP)", mb.lim_ceiling_stream_db);
                        ui.add(
                            egui::Slider::new(&mut mb.lim_ceiling_stream_db, -12.0..=0.0).text(cs),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Destino");
                            ui.radio_value(
                                &mut mb.lim_target,
                                orb_engine::mastering::LimTarget::Club,
                                "Clube",
                            );
                            ui.radio_value(
                                &mut mb.lim_target,
                                orb_engine::mastering::LimTarget::Streaming,
                                "Streaming",
                            );
                        });
                        let re = format!("Liberação ({:.0} ms)", mb.lim_release_ms);
                        ui.add(
                            egui::Slider::new(&mut mb.lim_release_ms, 10.0..=500.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        let inp = format!("Entrada ({:.1} dB)", mb.lim_input_db);
                        ui.add(egui::Slider::new(&mut mb.lim_input_db, 0.0..=24.0).text(inp));
                        ui.checkbox(&mut mb.lim_true_peak, "Pico verdadeiro (true peak)");
                        ui.checkbox(&mut mb.lim_bypass, "Ignorar limitador");
                        // the LUFS meter (D-MST-5): what is heard, post-limiter
                        ui.heading("Volume percebido (loudness)");
                        if let Some(l) = lufs {
                            ui.label(format!("Momentâneo: {} LUFS", lufs_text(l.momentary)));
                            ui.label(format!("Curto prazo: {} LUFS", lufs_text(l.short_term)));
                            ui.label(format!("Integrado: {} LUFS", lufs_text(l.integrated)));
                            ui.label(format!("LRA: {:.1} LU", l.lra));
                            ui.label(format!(
                                "Pico verdadeiro: {} dBTP",
                                lufs_text(l.true_peak_db)
                            ));
                            ui.label(format!("Correlação: {:.2}", l.correlation));
                            ui.label(format!("Redução da cola: {:.1} dB", l.glue_gr_db));
                            ui.label(format!("Redução do limitador: {:.1} dB", l.limiter_gr_db));
                        } else {
                            ui.label("Momentâneo: -inf LUFS");
                        }
                        // Machine strips (the mastering suite, phase 1)
                        ui.heading("Canais das máquinas");
                        for (m, name) in ["303-1", "303-2", "808", "909", "707 (amostrador)"]
                            .iter()
                            .enumerate()
                        {
                            ui.collapsing(*name, |ui| {
                                strip_ui(ui, &mut ms.strips[m]);
                            });
                        }
                        // Voice strips (the mastering suite, phase 2, D-MST-3)
                        ui.heading("Canais das vozes");
                        for (v, name) in [
                            "808 BD",
                            "808 SD",
                            "808 CP",
                            "808 chimbais",
                            "909 BD",
                            "909 SD",
                            "909 CP",
                            "909 chimbais",
                        ]
                        .iter()
                        .enumerate()
                        {
                            ui.collapsing(*name, |ui| {
                                strip_ui(ui, &mut vs.strips[v]);
                            });
                        }
                        // the LEDs move while the window is open
                        ctx.request_repaint_after(REPAINT_EVERY);
                    });
            });
        if !open {
            self.master_open = false;
        }
        if mr != self.master_rack {
            mr.sanitize();
            self.master_rack = mr;
            self.doc.modified = true;
            self.studio_start();
        }
        if bc != self.bitcrush {
            bc.sanitize();
            self.bitcrush = bc;
            self.doc.modified = true;
            self.studio_start();
        }
        if mb != self.master_bus || ms != self.machine_strips || vs != self.voice_strips {
            mb.sanitize();
            ms.sanitize();
            vs.sanitize();
            self.master_bus = mb;
            self.machine_strips = ms;
            self.voice_strips = vs;
            self.doc.modified = true;
            self.studio_start();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_reads_in_khz() {
        assert_eq!(rate_text(44_100.0), "44.1 kHz");
        assert_eq!(rate_text(1_000.0), "1.0 kHz");
    }

    #[test]
    fn the_crush_display_lights_from_minus_48db() {
        assert_eq!(crush_lit(0.0), 0);
        assert_eq!(crush_lit(0.004), 1); // about -48 dB
        assert_eq!(crush_lit(0.5), 7); // about -6 dB
        assert_eq!(crush_lit(1.0), 8);
        assert_eq!(crush_lit(2.0), 8);
    }

    #[test]
    fn the_meter_lights_from_minus_60db() {
        assert_eq!(lit_segments(0.0), 0);
        assert_eq!(lit_segments(0.0009), 0); // below -60 dB
        assert_eq!(lit_segments(0.0011), 1); // about -59 dB
        assert_eq!(lit_segments(0.5), 9); // about -6 dB
        assert_eq!(lit_segments(1.0), 10);
        assert_eq!(lit_segments(2.0), 10);
        assert_eq!(lit_segments(f32::NAN), 0);
    }

    #[test]
    fn the_meter_top_is_red_and_the_next_is_orange() {
        assert_eq!(segment_color(9), egui::Color32::from_rgb(255, 59, 48));
        assert_eq!(segment_color(8), egui::Color32::from_rgb(255, 149, 0));
        assert_eq!(segment_color(0), egui::Color32::from_rgb(48, 209, 88));
    }
}
