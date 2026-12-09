//! `live-pa`: the Live PA standalone app (desktop).
//!
//! ```text
//! live-pa
//! ```
//!
//! The window opens on the two decks; the catalog fetches in the
//! background, the library loads from `$LIVE_PA_DIR` (else
//! `$HOME/.config/live-pa`).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use orb_live_pa::app::LivePaApp;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("Live PA"),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Live PA",
        options,
        Box::new(|cc| Ok(Box::new(LivePaApp::new(cc)))),
    );
    if let Err(e) = result {
        eprintln!("Live PA: {e}");
        std::process::exit(1);
    }
}
