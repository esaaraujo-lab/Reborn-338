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

/// The Master Rack window's width for a screen: fits portrait phones
/// with the dialog margin on both sides, never wider than desktop.
fn master_window_width(screen_width: f32) -> f32 {
    (screen_width - 2.0 * DIALOG_MARGIN).clamp(200.0, 620.0)
}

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

/// One channel strip's controls (the mastering suite's machine and voice
/// strips): EQ, compressor and saturator, each with its bypass. The labels
/// are built before the slider borrows the setting mutably.
/// Named strip preset selector (303/voice/707 library, 18/12/2026):
/// choosing one copies its settings onto this strip; manual edits after
/// that are just the strip's values and save with the song (MSTR/VSTR).
fn strip_preset_ui(
    ui: &mut egui::Ui,
    salt: &str,
    role: orb_engine::mastering::StripRole,
    s: &mut orb_engine::mastering::ChannelStripSettings,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Preset");
        egui::ComboBox::from_id_salt(salt)
            .selected_text("Escolher\u{2026}")
            .show_ui(ui, |ui| {
                for preset in orb_engine::mastering::strip_presets(role) {
                    if ui
                        .selectable_label(false, preset.name)
                        .on_hover_text(preset.description)
                        .clicked()
                    {
                        *s = preset.settings;
                    }
                }
            });
    });
}

fn strip_ui(ui: &mut egui::Ui, s: &mut orb_engine::mastering::ChannelStripSettings) {
    ui.checkbox(&mut s.enabled, "Ligado");
    ui.label("EQ");
    let hpf = "HPF".to_string();
    ui.add(
        egui::Slider::new(&mut s.eq_hpf_hz, 0.0..=500.0)
            .logarithmic(true)
            .text(hpf),
    );
    let f1 = "Pico 1 freq".to_string();
    ui.add(
        egui::Slider::new(&mut s.eq_peak1_freq_hz, 40.0..=8000.0)
            .logarithmic(true)
            .text(f1),
    );
    let g1 = "Pico 1 ganho".to_string();
    ui.add(egui::Slider::new(&mut s.eq_peak1_gain_db, -12.0..=12.0).text(g1));
    let f2 = "Pico 2 freq".to_string();
    ui.add(
        egui::Slider::new(&mut s.eq_peak2_freq_hz, 40.0..=8000.0)
            .logarithmic(true)
            .text(f2),
    );
    let g2 = "Pico 2 ganho".to_string();
    ui.add(egui::Slider::new(&mut s.eq_peak2_gain_db, -12.0..=12.0).text(g2));
    let sh = "Agudos ganho".to_string();
    ui.add(egui::Slider::new(&mut s.eq_shelf_gain_db, -12.0..=12.0).text(sh));
    let lpf = "LPF".to_string();
    ui.add(
        egui::Slider::new(&mut s.eq_lpf_hz, 0.0..=20000.0)
            .logarithmic(true)
            .text(lpf),
    );
    ui.checkbox(&mut s.eq_bypass, "Ignorar EQ");
    ui.label("Compressor");
    let th = "Limiar".to_string();
    ui.add(egui::Slider::new(&mut s.comp_threshold_db, -60.0..=0.0).text(th));
    let ra = "Razão".to_string();
    ui.add(
        egui::Slider::new(&mut s.comp_ratio, 1.0..=20.0)
            .logarithmic(true)
            .text(ra),
    );
    let at = "Ataque".to_string();
    ui.add(
        egui::Slider::new(&mut s.comp_attack_ms, 0.1..=100.0)
            .logarithmic(true)
            .text(at),
    );
    let re = "Liberação".to_string();
    ui.add(
        egui::Slider::new(&mut s.comp_release_ms, 10.0..=1000.0)
            .logarithmic(true)
            .text(re),
    );
    ui.checkbox(&mut s.comp_bypass, "Ignorar compressor");
    ui.label("Saturador");
    let dr = "Intensidade".to_string();
    ui.add(egui::Slider::new(&mut s.sat_drive_db, 0.0..=12.0).text(dr));
    let mx = "Mistura".to_string();
    ui.add(egui::Slider::new(&mut s.sat_mix, 0.0..=1.0).text(mx));
    ui.checkbox(&mut s.sat_bypass, "Ignorar saturador");
}

/// One EQ cut filter's controls (low cut = high-pass, high cut =
/// low-pass): on/off, log frequency, 12/24 dB/oct steepness.
fn cut_ui(
    ui: &mut egui::Ui,
    cut: &mut orb_engine::master_rack::CutSettings,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
    pt: bool,
) {
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut cut.enabled, label);
        ui.checkbox(&mut cut.steep, if pt { "24 dB/oit" } else { "24 dB/oct" });
    });
    ui.add_enabled(
        cut.enabled,
        egui::Slider::new(&mut cut.freq, range)
            .logarithmic(true)
            .text(label)
            .custom_formatter(|v, _| hz(v)),
    );
}

/// The rack EQ's controls: on/off, low/high cuts, the 6 bands (on/off,
/// log freq, gain, Q, Stereo/Mid/Side target) and the output gain.
/// Ranges are `MasterRackSettings::sanitize`'s.
fn eq_ui(ui: &mut egui::Ui, eq: &mut orb_engine::master_rack::MasterEqSettings, pt: bool) {
    use orb_engine::master_rack::EqTarget;
    ui.checkbox(&mut eq.enabled, if pt { "EQ ligado" } else { "EQ on" });
    cut_ui(
        ui,
        &mut eq.low_cut,
        20.0..=400.0,
        if pt { "Corte grave" } else { "Low cut" },
        pt,
    );
    cut_ui(
        ui,
        &mut eq.high_cut,
        3_000.0..=20_000.0,
        if pt { "Corte agudo" } else { "High cut" },
        pt,
    );
    for (i, band) in eq.bands.iter_mut().enumerate() {
        let name = match (i, pt) {
            (0, true) => "Banda 1 · prateleira grave".to_string(),
            (0, false) => "Band 1 · low shelf".to_string(),
            (5, true) => "Banda 6 · prateleira aguda".to_string(),
            (5, false) => "Band 6 · high shelf".to_string(),
            (_, true) => format!("Banda {} · pico", i + 1),
            (_, false) => format!("Band {} · bell", i + 1),
        };
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut band.enabled, name);
            ui.radio_value(&mut band.target, EqTarget::Stereo, "Stereo");
            ui.radio_value(&mut band.target, EqTarget::Mid, "Mid");
            ui.radio_value(&mut band.target, EqTarget::Side, "Side");
        });
        ui.add_enabled(
            band.enabled,
            egui::Slider::new(&mut band.freq, 20.0..=20_000.0)
                .logarithmic(true)
                .text(if pt { "FREQUÊNCIA" } else { "FREQUENCY" })
                .custom_formatter(|v, _| hz(v)),
        );
        ui.add_enabled(
            band.enabled,
            egui::Slider::new(&mut band.gain_db, -12.0..=12.0)
                .text(if pt { "GANHO" } else { "GAIN" })
                .custom_formatter(|v, _| db(v)),
        );
        ui.add_enabled(
            band.enabled,
            egui::Slider::new(&mut band.q, 0.3..=10.0)
                .logarithmic(true)
                .text("Q")
                .custom_formatter(|v, _| format!("{v:.2}")),
        );
    }
    ui.add(
        egui::Slider::new(&mut eq.output_db, -12.0..=12.0)
            .text(if pt { "SAÍDA DO EQ" } else { "EQ OUTPUT" })
            .custom_formatter(|v, _| db(v)),
    );
}

/// The L/R correlation meter (-1..+1, from the snapshot's LUFS reading):
/// a bar growing from the center, green in phase, red out of phase.
fn correlation_ui(ui: &mut egui::Ui, correlation: Option<f64>, pt: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label(if pt { "Correlação" } else { "Correlation" });
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2((ui.available_width() - 130.0).clamp(60.0, 180.0), 10.0),
            egui::Sense::hover(),
        );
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
                    // chunk MBUS v2 e a música soa sem rede depois. O
                    // caráter do rack (deenbee) reaplica por cima: o
                    // estilo online não apaga o glue/sat escolhido.
                    self.master_bus = orb_engine::master_rack::reapply_character(
                        self.master_rack,
                        got.master_bus,
                        true,
                    );
                    self.master_bus.preset = orb_engine::mastering::MasterPreset::None;
                    // adoção sanitiza (C-05): nem o caráter reaplicado
                    // nem strip extremo chegam crus ao DSP
                    self.master_bus.sanitize();
                    if let Some(mut ms) = got.machine_strips {
                        ms.sanitize();
                        self.machine_strips = ms;
                    }
                    if let Some(mut vs) = got.voice_strips {
                        vs.sanitize();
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
        // Vinyl and the rear patch left the GUI (Elton, 16/12/2026): the
        // style presets already cover mastering, the rack stays simple.
        // The engine/chunk keep the fields for old songs; opening the
        // panel neutralizes them so nothing invisible colors the sound.
        mr.vinyl.enabled = false;
        mr.patch = orb_engine::master_rack::PatchSettings::default();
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
        egui::Window::new("Master")
            .id(master_window_id(self.master_serial))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .constrain(true)
            .fixed_size(egui::vec2(
                master_window_width(screen.width()),
                (screen.height() - 2.0 * DIALOG_MARGIN).clamp(200.0, 900.0),
            ))
            .max_width(screen.width() - 2.0 * DIALOG_MARGIN)
            .max_height((screen.height() - 2.0 * DIALOG_MARGIN).max(200.0))
            .show(ctx, |ui| {
                let inner = (master_window_width(screen.width()) - 24.0).clamp(176.0, 596.0);
                ui.set_width(inner);
                ui.set_max_width(inner);
                // Portrait phones: a slider plus its long PT label must
                // fit the window, or egui grows it past the screen edge
                // and the centered window is cut on the left (Elton's
                // APK screenshot, 16/12/2026).
                // Rail + value box + short label must fit `inner` even at the
                // Android zoom (1.3: a 412pt phone is ~317pt logical,
                // inner ~269): a wider row expands the content past the
                // fixed window and the centered pivot displaces it left
                // (Elton's APK screenshot, 16/12/2026 17:28; render gate
                // `the_master_window_fits_a_portrait_phone`).
                ui.spacing_mut().slider_width = (inner - 190.0).clamp(60.0, 320.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .max_width(inner)
                    .max_height((screen.height() - 2.0 * DIALOG_MARGIN - 50.0).max(60.0))
                    .show(ui, |ui| {
                        // Master Rack front layer (Elton, 15/12/2026
                        // 22:01; concept Danubio/deenbee, GPL-3.0):
                        // Trim/Sub Clean/EQ6/Stereo/Vinyl before the
                        // BCSH below and the master bus. His factory
                        // presets set rack + character, interconnecting
                        // with the style axis instead of erasing it; the
                        // EQ and vinyl presets replace only their unit.
                        ui.heading("Master");
                        ui.checkbox(&mut mr.enabled, if pt { "Ligado" } else { "On" });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(if pt {
                                "Preset do rack (deenbee)"
                            } else {
                                "Rack preset (deenbee)"
                            });
                            // o caráter atual (eixo persistido no MRCK);
                            // escolher um preset não apaga o estilo
                            // nosso/online: ele fica e recebe o overlay
                            // glue+sat do caráter (apply_factory_preset)
                            let character_name = orb_engine::master_rack::factory_presets()
                                .get(usize::from(mr.character))
                                .map(|preset| preset.name)
                                .unwrap_or(if pt { "Escolher…" } else { "Choose…" });
                            egui::ComboBox::from_id_salt("rack_preset")
                                .selected_text(character_name)
                                .show_ui(ui, |ui| {
                                    for (i, preset) in orb_engine::master_rack::factory_presets()
                                        .into_iter()
                                        .enumerate()
                                    {
                                        if ui
                                            .selectable_label(false, preset.name)
                                            .on_hover_text(preset.description)
                                            .clicked()
                                        {
                                            // estilo escolhido mas desligado também
                                            // é preservado (enabled fica como está)
                                            let preserve_style = mb.preset
                                                != orb_engine::mastering::MasterPreset::None
                                                || !self.master_preset_name.is_empty();
                                            (mr, mb) =
                                                orb_engine::master_rack::apply_factory_preset(
                                                    mr,
                                                    mb,
                                                    i,
                                                    preserve_style,
                                                );
                                            mr.vinyl.enabled = false;
                                            mr.patch =
                                                orb_engine::master_rack::PatchSettings::default();
                                        }
                                    }
                                });
                        });
                        ui.add(
                            egui::Slider::new(&mut mr.trim_db, -24.0..=24.0)
                                .text("TRIM")
                                .custom_formatter(|v, _| db(v)),
                        );
                        ui.checkbox(
                            &mut mr.sub_clean.enabled,
                            if pt {
                                "Sub Clean (24 dB/oit)"
                            } else {
                                "Sub Clean (24 dB/oct)"
                            },
                        );
                        ui.add(
                            egui::Slider::new(&mut mr.sub_clean.cutoff_hz, 20.0..=40.0)
                                .text("SUB CLEAN")
                                .custom_formatter(|v, _| format!("{v:.0} Hz")),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.label(if pt { "Preset de EQ" } else { "EQ preset" });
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
                        ui.checkbox(
                            &mut mr.stereo.enabled,
                            if pt {
                                "Estéreo (largura + grave mono)"
                            } else {
                                "Stereo (width + bass mono)"
                            },
                        );
                        ui.add(
                            egui::Slider::new(&mut mr.stereo.width, 0.0..=2.0)
                                .text(if pt { "LARGURA" } else { "WIDTH" })
                                .custom_formatter(|v, _| percent(v)),
                        );
                        ui.add(
                            egui::Slider::new(&mut mr.stereo.bass_mono_freq, 60.0..=150.0)
                                .text(if pt { "GRAVE MONO" } else { "BASS MONO" })
                                .custom_formatter(|v, _| format!("{v:.0} Hz")),
                        );
                        ui.checkbox(
                            &mut mr.stereo.bass_mono_enabled,
                            if pt {
                                "Grave mono ligado"
                            } else {
                                "Bass mono on"
                            },
                        );
                        // Bitcrusher (best-of-three P0-7)
                        ui.heading("Bitcrusher");
                        ui.checkbox(&mut bc.enabled, "On");
                        ui.horizontal_wrapped(|ui| {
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
                        ui.horizontal_wrapped(|ui| {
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
                            ui.horizontal_wrapped(|ui| {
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
                        ui.horizontal_wrapped(|ui| {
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
                        if mb.preset != orb_engine::mastering::MasterPreset::None {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Variante");
                                for (variant, label) in [
                                    (
                                        orb_engine::mastering::StyleVariant::Transparente,
                                        "Transparente",
                                    ),
                                    (orb_engine::mastering::StyleVariant::Quente, "Quente"),
                                    (orb_engine::mastering::StyleVariant::Alto, "Alto"),
                                ] {
                                    if ui.button(label).clicked() {
                                        mb = orb_engine::master_rack::reapply_character(
                                            mr,
                                            orb_engine::mastering::preset_variant(
                                                mb.preset, variant,
                                            ),
                                            true,
                                        );
                                    }
                                }
                            });
                        }
                        if preset != mb.preset {
                            // o estilo novo entra e o caráter do rack
                            // reaplica por cima (estilo None + caráter
                            // ativo = bus do caráter)
                            mb = orb_engine::master_rack::reapply_character(
                                mr,
                                orb_engine::mastering::MasterBusSettings::preset(preset),
                                preset != orb_engine::mastering::MasterPreset::None,
                            );
                            self.master_preset_name.clear();
                        }
                        ui.label("EQ");
                        let hpf = "HPF".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.eq_hpf_hz, 0.0..=500.0)
                                .logarithmic(true)
                                .text(hpf),
                        );
                        let f1 = "Pico 1 freq".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.eq_peak_freq_hz, 40.0..=8000.0)
                                .logarithmic(true)
                                .text(f1),
                        );
                        let g1 = "Pico 1 ganho".to_string();
                        ui.add(egui::Slider::new(&mut mb.eq_peak_gain_db, -12.0..=12.0).text(g1));
                        let f2 = "Pico 2 freq".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.eq_peak2_freq_hz, 40.0..=8000.0)
                                .logarithmic(true)
                                .text(f2),
                        );
                        let g2 = "Pico 2 ganho".to_string();
                        ui.add(egui::Slider::new(&mut mb.eq_peak2_gain_db, -12.0..=12.0).text(g2));
                        let sf = "Agudos freq".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.eq_shelf_freq_hz, 8000.0..=16000.0)
                                .logarithmic(true)
                                .text(sf),
                        );
                        let sg = "Agudos ganho".to_string();
                        ui.add(egui::Slider::new(&mut mb.eq_shelf_gain_db, -12.0..=12.0).text(sg));
                        ui.checkbox(&mut mb.eq_bypass, "Ignorar EQ");
                        ui.label("Cola (compressor de barramento)");
                        let th = "Limiar".to_string();
                        ui.add(egui::Slider::new(&mut mb.glue_threshold_db, -60.0..=0.0).text(th));
                        let ra = "Razão".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.glue_ratio, 1.0..=10.0)
                                .logarithmic(true)
                                .text(ra),
                        );
                        let at = "Ataque".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.glue_attack_ms, 0.1..=100.0)
                                .logarithmic(true)
                                .text(at),
                        );
                        let re = "Liberação".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.glue_release_ms, 10.0..=1000.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        let mk = "Compensação".to_string();
                        ui.add(egui::Slider::new(&mut mb.glue_makeup_db, 0.0..=12.0).text(mk));
                        ui.checkbox(&mut mb.glue_bypass, "Ignorar cola");
                        ui.label("Multibanda");
                        let xl = "Corte graves".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.mb_xover_low_hz, 40.0..=800.0)
                                .logarithmic(true)
                                .text(xl),
                        );
                        let xh = "Corte agudos".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.mb_xover_high_hz, 800.0..=12000.0)
                                .logarithmic(true)
                                .text(xh),
                        );
                        for (band, name) in ["Graves", "Médios", "Agudos"].iter().enumerate() {
                            let t = format!("{name} limiar");
                            ui.add(
                                egui::Slider::new(&mut mb.mb_threshold_db[band], -60.0..=0.0)
                                    .text(t),
                            );
                            let r = format!("{name} razão");
                            ui.add(
                                egui::Slider::new(&mut mb.mb_ratio[band], 1.0..=10.0)
                                    .logarithmic(true)
                                    .text(r),
                            );
                            let g = format!("{name} ganho");
                            ui.add(
                                egui::Slider::new(&mut mb.mb_gain_db[band], -12.0..=12.0).text(g),
                            );
                        }
                        let at = "Ataque".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.mb_attack_ms, 0.1..=100.0)
                                .logarithmic(true)
                                .text(at),
                        );
                        let re = "Liberação".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.mb_release_ms, 10.0..=1000.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        ui.checkbox(&mut mb.mb_bypass, "Ignorar multibanda");
                        ui.label("Saturador");
                        let dr = "Intensidade".to_string();
                        ui.add(egui::Slider::new(&mut mb.sat_drive_db, 0.0..=12.0).text(dr));
                        let mx = "Mistura".to_string();
                        ui.add(egui::Slider::new(&mut mb.sat_mix, 0.0..=1.0).text(mx));
                        ui.checkbox(&mut mb.sat_bypass, "Ignorar saturador");
                        ui.label("Ceifador (clipper)");
                        let dr = "Intensidade".to_string();
                        ui.add(egui::Slider::new(&mut mb.clip_drive_db, 0.0..=12.0).text(dr));
                        let kn = "Joelho".to_string();
                        ui.add(egui::Slider::new(&mut mb.clip_knee_db, 0.0..=6.0).text(kn));
                        ui.checkbox(&mut mb.clip_bypass, "Ignorar ceifador");
                        ui.label("Imagem estéreo");
                        let mo = "Mono abaixo".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.img_mono_hz, 20.0..=500.0)
                                .logarithmic(true)
                                .text(mo),
                        );
                        let wd = "Largura".to_string();
                        ui.add(egui::Slider::new(&mut mb.img_width, 0.0..=2.0).text(wd));
                        ui.checkbox(&mut mb.img_bypass, "Ignorar imagem estéreo");
                        ui.label("Limitador");
                        let cc = "Teto clube".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.lim_ceiling_club_db, -12.0..=0.0).text(cc),
                        );
                        let cs = "Teto streaming".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.lim_ceiling_stream_db, -12.0..=0.0).text(cs),
                        );
                        ui.horizontal_wrapped(|ui| {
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
                        let re = "Liberação".to_string();
                        ui.add(
                            egui::Slider::new(&mut mb.lim_release_ms, 10.0..=500.0)
                                .logarithmic(true)
                                .text(re),
                        );
                        let inp = "Entrada".to_string();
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
                                let role = match m {
                                    0 | 1 => orb_engine::mastering::StripRole::Tb303,
                                    4 => orb_engine::mastering::StripRole::Sampler707,
                                    _ => orb_engine::mastering::StripRole::Percussion,
                                };
                                strip_preset_ui(
                                    ui,
                                    &format!("machine_strip_preset_{m}"),
                                    role,
                                    &mut ms.strips[m],
                                );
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
                                let role = match v % 4 {
                                    0 => orb_engine::mastering::StripRole::Kick,
                                    1 => orb_engine::mastering::StripRole::Snare,
                                    2 => orb_engine::mastering::StripRole::Clap,
                                    _ => orb_engine::mastering::StripRole::Hats,
                                };
                                strip_preset_ui(
                                    ui,
                                    &format!("voice_strip_preset_{v}"),
                                    role,
                                    &mut vs.strips[v],
                                );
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
            // opening alone (vinyl/patch neutralization) is not an edit:
            // it silences the invisible fields in the session without
            // marking the song modified (a later save migrates the MRCK)
            let mut neutral = self.master_rack;
            neutral.vinyl.enabled = false;
            neutral.patch = orb_engine::master_rack::PatchSettings::default();
            let only_neutralized = mr == neutral;
            mr.sanitize();
            self.master_rack = mr;
            if !only_neutralized {
                self.doc.modified = true;
            }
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
    fn the_master_window_fits_a_portrait_phone() {
        // 360pt portrait: margin both sides, content inside the window
        assert_eq!(master_window_width(360.0), 336.0);
        assert!(master_window_width(360.0) - 24.0 <= 360.0 - 2.0 * DIALOG_MARGIN);
        assert_eq!(master_window_width(1920.0), 620.0);
    }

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
