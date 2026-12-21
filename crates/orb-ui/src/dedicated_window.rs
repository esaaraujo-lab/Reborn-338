//! The dedicated FX rack's window (Elton, 20/12/2026): adding a rack opens
//! it, and the row menu's "Open dedicated FX rack" button reopens it — in
//! every skin. The classic skins build no rack band, so without this window
//! the added rack had no visible controls at all; on a portrait phone the
//! modern band sits below the fold. The sliders write the same panel
//! controls the band's plates do (`fx_<owner>_<plate>.*`), so song-mode
//! recording captures DIST amount / COMP ratio exactly as the MIX column
//! does, and the settings box carries every value to the engine.

use egui::{Context, Ui};

use crate::app::App;
use crate::rack_layout::Owner;

impl App {
    /// Opens `owner`'s dedicated FX rack window (adding the rack first when
    /// it has none is the caller's choice; the menu button only shows with
    /// a rack, and adding one opens the window right away).
    pub fn open_dedicated_fx(&mut self, owner: Owner) {
        self.dedicated_open = Some(owner);
    }

    pub(crate) fn dedicated_window_ui(&mut self, ctx: &Context) {
        let Some(owner) = self.dedicated_open else {
            return;
        };
        if !self.has_dedicated_fx(owner) {
            self.dedicated_open = None;
            return;
        }
        let Some(prefix) = self.dedicated_prefix(owner) else {
            self.dedicated_open = None;
            return;
        };
        let pt = crate::locale::device_language() == crate::locale::Language::Portuguese;
        let name = match owner {
            Owner::Fixed(0) => "303-1",
            Owner::Fixed(1) => "303-2",
            Owner::Fixed(2) => "808",
            Owner::Fixed(3) => "909",
            Owner::Fixed(_) => "707",
            Owner::Module(_) => "Module",
        };
        let screen = ctx.content_rect();
        let width = (screen.width() - 16.0).clamp(260.0, 420.0);
        let mut open = true;
        let mut changed = false;
        egui::Window::new(format!("FX {name}"))
            .id(egui::Id::unique(("orb_dedicated_fx", prefix.clone())))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .constrain(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .fixed_size([width, (screen.height() - 16.0).clamp(300.0, 640.0)])
            .max_width(width)
            .show(ctx, |ui| {
                ui.set_max_width(width - 16.0);
                ui.label(if pt {
                    "Efeitos só desta máquina, antes do Master. Em Song + Record, DIST e COMP gravam automação."
                } else {
                    "This machine's own effects, before the Master. In Song + Record, DIST and COMP record automation."
                });
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        changed |= self.dedicated_plates(ui, &prefix, pt);
                    });
            });
        if changed {
            self.doc.modified = true;
            self.studio_start();
        }
        if !open {
            self.dedicated_open = None;
        }
    }

    fn dedicated_plates(&mut self, ui: &mut Ui, prefix: &str, pt: bool) -> bool {
        let mut changed = false;
        let sampler = prefix == "s3m";
        if !sampler {
            changed |= self.plate(
                ui,
                &format!("{prefix}_pcf"),
                "PCF",
                pt,
                &[
                    ("freq", if pt { "Frequência" } else { "Frequency" }, true, 0),
                    ("q", "Q", true, 550),
                    ("amt", if pt { "Quantidade" } else { "Amount" }, true, 999),
                    ("dec", "Decay", true, 300),
                ],
            );
            changed |= self.plate(
                ui,
                &format!("{prefix}_delay"),
                "Delay",
                pt,
                &[
                    ("pan", "Pan", false, 500),
                    ("feedback", "Feedback", false, 420),
                ],
            );
        }
        changed |= self.plate(
            ui,
            &format!("{prefix}_dist"),
            "DIST",
            pt,
            &[
                (
                    "amount",
                    if pt { "Quantidade" } else { "Amount" },
                    false,
                    500,
                ),
                ("shape", if pt { "Forma" } else { "Shape" }, false, 500),
            ],
        );
        changed |= self.plate(
            ui,
            &format!("{prefix}_comp"),
            "COMP",
            pt,
            &[
                ("ratio", if pt { "Razão" } else { "Ratio" }, false, 500),
                ("threshold", "Threshold", false, 500),
            ],
        );
        changed
    }

    /// One plate: its on toggle and one slider per knob/fader (0..=1000,
    /// the panel's own scale and defaults).
    fn plate(
        &mut self,
        ui: &mut Ui,
        plate: &str,
        title: &str,
        pt: bool,
        rows: &[(&str, &str, bool, i32)],
    ) -> bool {
        let mut changed = false;
        ui.separator();
        ui.horizontal(|ui| {
            ui.strong(title);
            let id = format!("{plate}.on");
            let mut on = self.panel.toggle_on(&id);
            if ui
                .checkbox(&mut on, if pt { "Ligado" } else { "On" })
                .changed()
            {
                self.panel.set_toggle(&id, on);
                changed = true;
            }
        });
        for (name, label, fader, default) in rows {
            let id = format!("{plate}.{name}");
            let mut v = if *fader {
                self.panel.stored_fader(&id, *default)
            } else {
                self.panel.stored_knob(&id, *default)
            };
            ui.spacing_mut().slider_width = (ui.available_width() - 150.0).clamp(70.0, 220.0);
            if ui
                .add(egui::Slider::new(&mut v, 0..=1000).text(*label))
                .changed()
            {
                if *fader {
                    self.panel.set_fader(&id, v);
                } else {
                    self.panel.set_knob(&id, v);
                }
                changed = true;
            }
        }
        changed
    }
}
