//! Options > Master... (best-of-three P0-7/P0-8): the Master Rack's window —
//! the bitcrusher unit and the peak meters. The window is the Master Rack's
//! home until its skinned panel (P0-2) exists; the controls here are the same
//! settings the `BCSH` chunk carries, and the meters read the player's
//! snapshot.

use std::time::Duration;

use egui::{self, Context, Key, Modifiers};
use orb_engine::bitcrush::CrushMode;

use crate::app::App;
use crate::layout::DIALOG_MARGIN;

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
fn rate_text(hz: f64) -> String {
    if hz >= 1000.0 {
        format!("{:.1} kHz", hz / 1000.0)
    } else {
        format!("{hz:.0} Hz")
    }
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
        let mut open = true;
        let mut bc = self.bitcrush;
        let mut rv = self.reverb;
        let snapshot = self.link.as_mut().map(|link| link.player().snapshot());
        let crush_peak = snapshot.map(|s| s.crush_peak).unwrap_or(0.0);
        let meters = snapshot.map(|s| (s.master_peak, s.channel_peak));
        let screen = ctx.content_rect();
        egui::Window::new("Master")
            .id(master_window_id(self.master_serial))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .max_width(screen.width() - 2.0 * DIALOG_MARGIN)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([true, true])
                    .max_height((screen.height() - 2.0 * DIALOG_MARGIN - 50.0).max(60.0))
                    .show(ui, |ui| {
                        // Bitcrusher (best-of-three P0-7)
                        ui.heading("Bitcrusher");
                        ui.checkbox(&mut bc.enabled, "On");
                        ui.horizontal(|ui| {
                            ui.label("Mode");
                            for mode in CrushMode::ALL {
                                ui.radio_value(&mut bc.mode, mode, mode.name());
                            }
                        });
                        // The slider labels are built before the slider
                        // borrows the setting mutably.
                        let rate_label = format!("RATE ({})", rate_text(bc.rate_hz()));
                        ui.add(egui::Slider::new(&mut bc.rate, 0.0..=1.0).text(rate_label));
                        let bits_label = format!("BITS ({:.1})", bc.bits);
                        ui.add(egui::Slider::new(&mut bc.bits, 1.0..=16.0).text(bits_label));
                        let mix_label = format!("MIX ({:.0}%)", bc.mix * 100.0);
                        ui.add(egui::Slider::new(&mut bc.mix, 0.0..=1.0).text(mix_label));
                        let level_label = format!("LEVEL ({:.1} dB)", bc.level_db);
                        ui.add(egui::Slider::new(&mut bc.level_db, -24.0..=6.0).text(level_label));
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
                        // Reverb (suite plan T-CUR-RV, the D10-RV decide): the
                        // unit's on switch, the four channels' sends and the
                        // return level. The values ride the settings box like
                        // the bitcrusher's do; the save writes them back as
                        // the song's `RVRB` chunk.
                        ui.heading("Reverb");
                        ui.checkbox(&mut rv.enabled, "On");
                        let channel_labels = ["303-1 send", "303-2 send", "808 send", "909 send"];
                        for (label, send) in channel_labels.iter().zip(&mut rv.sends) {
                            let send_label = format!("{label} ({:.0}%)", *send * 100.0);
                            ui.add(egui::Slider::new(send, 0.0..=1.0).text(send_label));
                        }
                        let return_label = format!("RETURN ({:.0}%)", rv.return_gain * 100.0);
                        ui.add(
                            egui::Slider::new(&mut rv.return_gain, 0.0..=1.0).text(return_label),
                        );
                        // the peak meters (best-of-three P0-8): master L/R
                        // and one per channel, each 10 segments over -60 dB
                        // to 0 dB with a CLIP latch. The held peak drives
                        // the segments.
                        ui.heading("Meters");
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
                        // the LEDs move while the window is open
                        ctx.request_repaint_after(REPAINT_EVERY);
                    });
            });
        if !open {
            self.master_open = false;
        }
        if bc != self.bitcrush {
            bc.sanitize();
            self.bitcrush = bc;
            self.doc.modified = true;
            self.studio_start();
        }
        if rv != self.reverb {
            rv.sends = rv.sends.map(|v| v.clamp(0.0, 1.0));
            rv.return_gain = rv.return_gain.clamp(0.0, 1.0);
            self.reverb = rv;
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
