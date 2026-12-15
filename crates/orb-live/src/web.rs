//! The Live PA web entry: the separate web route's runner.
//!
//! The page (`live.html`, wired by the Pages integration) calls
//! `start_live(canvas, worklet_url)`: the worklet starts the audio, the app
//! runs in the canvas. The audio context stays suspended until the first
//! user gesture, as the main app's does; the performance frame names a
//! suspended/interrupted context in the status line and rebuilds a broken
//! one on the next gesture, reloading both instances (task-329 parity).
//!
//! The web route itself (the `/live/` page on the site, the worklet URL
//! it passes) is Pages integration work, not this crate's: this file is
//! the entry the page calls.

use wasm_bindgen::prelude::*;

use crate::app::LiveApp;
use orb_player::live_mix::LiveMix;

/// Start the Live PA app in `canvas`, with the worklet's wasm module at
/// `worklet_url` for the audio.
///
/// The name is `start_live`, not `start`: the old DJ app's `/live-pa/`
/// page used to export a `#[wasm_bindgen] start` too, and wasm-bindgen
/// refuses two `start` exports in one build — the deploy of the Live PA
/// merge failed on exactly that collision. The old page is gone, but the
/// name stays (the page calls `start_live`).
#[wasm_bindgen]
pub async fn start_live(
    canvas: web_sys::HtmlCanvasElement,
    worklet_url: String,
) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&format!("Live PA panic: {info}").into());
        // o banner da página (#live-error, Recarregar/Copiar/Fechar): sem
        // frame do app, é o caminho fatal — nunca só o console
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(t) = doc.get_element_by_id("live-error-text") {
                t.set_text_content(Some(&format!(
                    "O Live PA parou por um erro interno. O console do navegador tem os \
                     detalhes.\n\n{info}\n\nRecarregue a página para começar de novo."
                )));
            }
            if let Some(b) = doc.get_element_by_id("live-error") {
                let _ = b.class_list().add_1("shown");
            }
        }
    }));
    // the page's output: start the worklet, enter the two-node mix (the
    // main transport for A, the second node for B), and lend the two
    // transports to the performance mode
    let mut output = orb_player::web::WebOutput::start(&worklet_url)
        .await
        .map_err(|e| JsValue::from_str(&format!("saída de áudio: {e:?}")))?;
    // iOS/iPadOS WebKit stops the song when the page is hidden, as the
    // main web app does (task-329); the next gesture rebuilds it.
    let ios = web_sys::window().is_some_and(|w| {
        let n = w.navigator();
        orb_player::recovery::ios_webkit(&n.user_agent().unwrap_or_default(), n.max_touch_points())
    });
    output.set_stop_on_hidden(ios);
    // The performance mix at a fixed center, both instances audible:
    // `LiveMix::default()` is the Live start (xfade 0, instance B silent).
    output
        .live_enter(&LiveMix {
            xfade: 0.5,
            ..LiveMix::default()
        })
        .map_err(|e| JsValue::from_str(&format!("saída de áudio: {e:?}")))?;
    let transport_a = Box::new(output.transport()) as Box<dyn orb_player::remote::Transport>;
    let transport_b = output
        .dj_transport()
        .ok_or_else(|| JsValue::from_str("a segunda instância não tem saída de áudio"))?;
    let transport_b = Box::new(transport_b) as Box<dyn orb_player::remote::Transport>;
    let runner = eframe::WebRunner::new();
    runner
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(move |cc| {
                let mut app = LiveApp::new(cc);
                app.enter_web(transport_a, transport_b, output)
                    .map_err(|e| e.to_string())?;
                Ok(Box::new(app))
            }),
        )
        .await
        .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
    Ok(())
}
