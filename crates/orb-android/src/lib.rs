//! Reborn 338 native Android: the same standalone panel, player (cpal/AAudio)
//! and MIDI runtime (midir/AMidi) as the desktop app, in a NativeActivity.
//! No WebView, no web app: the Rust engine runs on the phone.

#[cfg(target_os = "android")]
use std::sync::Arc;

#[cfg(target_os = "android")]
use orb_engine::tables::Tables;
#[cfg(target_os = "android")]
use orb_ui::app::App;
#[cfg(target_os = "android")]
use orb_ui::link::Link;
#[cfg(target_os = "android")]
use orb_ui::model::Panel;
#[cfg(target_os = "android")]
use orb_ui::settings::Settings;
#[cfg(target_os = "android")]
use winit::platform::android::EventLoopBuilderExtAndroid;
#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    // Settings, autosave and caches live under $HOME: point it at the app's
    // private data dir before anything reads it.
    if let Some(dir) = app.internal_data_path() {
        // SAFETY: single-threaded at process start, before other threads.
        unsafe { std::env::set_var("HOME", &dir) };
    }
    let panel = Panel::new();
    let samples = Some(rbm::standard::builtin_samples());
    let app_samples = samples.clone();
    let (link, audio) = Link::new(Arc::new(Tables::new()), samples);
    let settings = Settings::load();
    let (controller, events) =
        orb_player::control::Controller::start(audio, settings.audio.request());
    let mut start_errors: Vec<String> = Vec::new();
    for e in events {
        if let orb_player::control::Event::Error(e) = e {
            start_errors.push(e);
        }
    }
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_fullscreen(true),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    options.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));
    let result = eframe::run_native(
        "Reborn 338",
        options,
        Box::new(move |cc| {
            cc.egui_ctx
                .set_theme(eframe::egui::ThemePreference::Dark);
            let mut app = App::with_link(panel, link, None);
            app.samples = app_samples;
            app.audio = Some(controller);
            app.menu = true;
            app.enable_logo_anim();
            app.settings = settings;
            let mut midi = orb_ui::midi::MidiRuntime::new();
            midi.configure(&app.settings.midi);
            app.midi = Some(midi);
            app.action(|app| {
                app.start(None);
                for e in start_errors {
                    app.fail(e);
                }
            });
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );
    if let Err(e) = result {
        eprintln!("Reborn 338 Android: {e}");
    }
}
