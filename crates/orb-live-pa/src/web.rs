//! The Live PA web entry: the separate web route's runner.
//!
//! The page (`live-pa.html`, wired by the Pages integration) calls
//! `start(canvas, worklet_url)`: the worklet starts the audio, the app
//! runs in the canvas. The audio context stays suspended until the first
//! user gesture, as the main app's does; LOAD before that gesture does
//! nothing until the audio is up.
//!
//! The web route itself (the `/live-pa/` page on the site, the worklet
//! URL it passes) is Pages integration work, not this crate's: this file
//! is the entry the page calls.

use wasm_bindgen::prelude::*;

use crate::app::LivePaApp;
use crate::audio::LivePaAudio;

/// Start the Live PA app in `canvas`, with the worklet's wasm module at
/// `worklet_url` for the audio.
#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement, worklet_url: String) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&format!("Live PA panic: {info}").into());
    }));
    let runner = eframe::WebRunner::new();
    let audio = LivePaAudio::new(&worklet_url)
        .await
        .map_err(|e| JsValue::from_str(&e))?;
    runner
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(move |cc| {
                let mut app = LivePaApp::new(cc);
                app.set_audio(audio);
                Ok(Box::new(app))
            }),
        )
        .await
        .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
    Ok(())
}
