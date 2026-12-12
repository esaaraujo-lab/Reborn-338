//! `live`: the Live PA standalone app (desktop).
//!
//! ```text
//! live
//! ```
//!
//! The window opens on the two Reborn instances; the catalog fetches in
//! the background, the learned map loads from `$LIVE_DIR` (else
//! `$HOME/.config/live`, else `%APPDATA%\live` on Windows).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use orb_live::app::LiveApp;

fn main() {
    // LIVE_PA_SIZE=390x844 opens at a phone size (Linux test evidence).
    let size = std::env::var("LIVE_PA_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        })
        .unwrap_or([1280.0, 800.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_title("Live PA"),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Live PA",
        options,
        Box::new(|cc| Ok(Box::new(LiveApp::new(cc)))),
    );
    if let Err(e) = result {
        eprintln!("Live PA: {e}");
        std::process::exit(1);
    }
}
