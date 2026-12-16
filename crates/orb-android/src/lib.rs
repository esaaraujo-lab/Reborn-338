//! Reborn 338 native Android: the standalone panel/player/MIDI in a
//! NativeActivity. No WebView, no web app — the Rust engine runs on the
//! phone (cpal/AAudio, midir/AMidi). Entry-point design after
//! KazMace/afterbirth-km41 (GPL-3.0, Android port of OpenRB-338 by
//! Kaz Mace), adapted to Reborn's skins, 707 and controller library:
//! external Songs/Mods folders, touch pan/zoom, larger menus.
#![cfg(target_os = "android")]

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;
use orb_engine::tables::Tables;
use orb_ui::app::App;
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::settings::Settings;
use winit::platform::android::activity::AndroidApp;

/// VM/activity pointers for the file browser's grant button (set once in
/// android_main, before the UI thread can click anything).
static VM_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ACTIVITY_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Opens Settings > all-files access for this app, so the picker can list
/// Downloads/Documents. No result needed: the user grants and comes back.
fn open_storage_grant() {
    use std::sync::atomic::Ordering;
    let vm_ptr = VM_PTR.load(Ordering::SeqCst);
    let activity_ptr = ACTIVITY_PTR.load(Ordering::SeqCst);
    if vm_ptr == 0 || activity_ptr == 0 {
        return;
    }
    // SAFETY: pointers come from the live AndroidApp in android_main.
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity =
            unsafe { jni::objects::JObject::from_raw(env, activity_ptr as jni::sys::jobject) };
        let uri_class = env.find_class(jni::jni_str!("android/net/Uri"))?;
        let pkg = env.new_string("package:lab.esaaraujo.reborn338")?;
        let uri = env.call_static_method(
            &uri_class,
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[jni::JValue::Object(&pkg)],
        )?;
        let uri = uri.l()?;
        let action = env.new_string("android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION")?;
        let intent_class = env.find_class(jni::jni_str!("android/content/Intent"))?;
        let intent = env.new_object(
            &intent_class,
            jni::jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
            &[jni::JValue::Object(&action), jni::JValue::Object(&uri)],
        )?;
        env.call_method(
            &activity,
            jni::jni_str!("startActivity"),
            jni::jni_sig!("(Landroid/content/Intent;)V"),
            &[jni::JValue::Object(&intent)],
        )?;
        Ok(())
    });
}

/// Opens a URL in the browser (APK auto-update download; the system
/// installer then confirms and installs over, same signing key).
fn open_url(url: &str) {
    use std::sync::atomic::Ordering;
    let vm_ptr = VM_PTR.load(Ordering::SeqCst);
    let activity_ptr = ACTIVITY_PTR.load(Ordering::SeqCst);
    if vm_ptr == 0 || activity_ptr == 0 {
        return;
    }
    // SAFETY: pointers come from the live AndroidApp in android_main.
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity =
            unsafe { jni::objects::JObject::from_raw(env, activity_ptr as jni::sys::jobject) };
        let uri_class = env.find_class(jni::jni_str!("android/net/Uri"))?;
        let url = env.new_string(url)?;
        let uri = env.call_static_method(
            &uri_class,
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[jni::JValue::Object(&url)],
        )?;
        let uri = uri.l()?;
        let action = env.new_string("android.intent.action.VIEW")?;
        let intent_class = env.find_class(jni::jni_str!("android/content/Intent"))?;
        let intent = env.new_object(
            &intent_class,
            jni::jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
            &[jni::JValue::Object(&action), jni::JValue::Object(&uri)],
        )?;
        env.call_method(
            &activity,
            jni::jni_str!("startActivity"),
            jni::jni_sig!("(Landroid/content/Intent;)V"),
            &[jni::JValue::Object(&intent)],
        )?;
        Ok(())
    });
}

/// Publishes the device language (`Locale.getDefault().toLanguageTag()`)
/// as ORB_UI_LANGUAGE, so localized dialogs follow the phone (PT/EN,
/// others EN — Elton 15/12). Failure leaves the English fallback.
fn publish_device_language() {
    use std::sync::atomic::Ordering;
    let vm_ptr = VM_PTR.load(Ordering::SeqCst);
    if vm_ptr == 0 {
        return;
    }
    // SAFETY: pointer comes from the live AndroidApp in android_main.
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) };
    let tag = vm.attach_current_thread(|env| -> jni::errors::Result<String> {
        let locale_class = env.find_class(jni::jni_str!("java/util/Locale"))?;
        let locale = env.call_static_method(
            &locale_class,
            jni::jni_str!("getDefault"),
            jni::jni_sig!("()Ljava/util/Locale;"),
            &[],
        )?;
        let locale = locale.l()?;
        let tag = env.call_method(
            &locale,
            jni::jni_str!("toLanguageTag"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?;
        let tag = env.cast_local::<jni::objects::JString>(tag.l()?)?;
        tag.try_to_string(env)
    });
    if let Ok(tag) = tag
        && !tag.trim().is_empty()
    {
        // SAFETY: first thing in android_main, before our other threads.
        unsafe { std::env::set_var("ORB_UI_LANGUAGE", tag) };
    }
}

fn set_folders(app: &AndroidApp) -> Option<PathBuf> {
    let data = app.internal_data_path()?;
    let home = app.external_data_path().unwrap_or_else(|| data.clone());
    let _ = std::fs::create_dir_all(&home);
    // SAFETY: first thing in android_main, before our other threads.
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("ORB_UI_CONFIG", data.join("ui.toml"));
        std::env::set_var("ORB_UI_LOG_DIR", data.join("logs"));
        std::env::set_var("ORB_UI_NO_CRASH_DIALOG", "1");
    }
    Some(home)
}

/// Keeps the CPU awake and claims audio focus so playback does not
/// crackle when the screen turns off or the app is minimized (Elton
/// 16/12: few crackles screen-on, constant crackling screen-off).
/// Root cause: NativeActivity with no wake lock and no foreground
/// service — Android suspends/throttles the process, the AAudio
/// callback starves and underruns. The buffer was already 2048
/// frames; size was not the problem. The partial wake lock is held
/// for the app's lifetime (leaked global ref on purpose); the
/// tradeoff is battery while the app stays open.
fn acquire_wake_lock_and_audio_focus() {
    use std::sync::atomic::Ordering;
    let vm_ptr = VM_PTR.load(Ordering::SeqCst);
    let activity_ptr = ACTIVITY_PTR.load(Ordering::SeqCst);
    if vm_ptr == 0 || activity_ptr == 0 {
        return;
    }
    // SAFETY: pointers come from the live AndroidApp in android_main.
    let vm = unsafe { jni::vm::JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity =
            unsafe { jni::objects::JObject::from_raw(env, activity_ptr as jni::sys::jobject) };
        // PowerManager partial wake lock (PARTIAL_WAKE_LOCK = 1).
        let power_name = env.new_string("power")?;
        let power = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[jni::JValue::Object(&power_name)],
            )?
            .l()?;
        let tag = env.new_string("Reborn338:audio")?;
        let lock = env
            .call_method(
                &power,
                jni::jni_str!("newWakeLock"),
                jni::jni_sig!("(ILjava/lang/String;)Landroid/os/PowerManager$WakeLock;"),
                &[jni::JValue::Int(1), jni::JValue::Object(&tag)],
            )?
            .l()?;
        env.call_method(
            &lock,
            jni::jni_str!("setReferenceCounted"),
            jni::jni_sig!("(Z)V"),
            &[jni::JValue::Bool(false)],
        )?;
        env.call_method(&lock, jni::jni_str!("acquire"), jni::jni_sig!("()V"), &[])?;
        // Held for the process lifetime; never released on purpose.
        let global = env.new_global_ref(&lock)?;
        std::mem::forget(global);
        // Audio focus (STREAM_MUSIC = 3, AUDIOFOCUS_GAIN = 1) so the
        // system treats this as the playing app in the background.
        let audio_name = env.new_string("audio")?;
        let audio = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[jni::JValue::Object(&audio_name)],
            )?
            .l()?;
        let _ = env.call_method(
            &audio,
            jni::jni_str!("requestAudioFocus"),
            jni::jni_sig!("(Landroid/media/AudioManager$OnAudioFocusChangeListener;II)I"),
            &[
                jni::JValue::Object(&jni::objects::JObject::null()),
                jni::JValue::Int(3),
                jni::JValue::Int(1),
            ],
        );
        Ok(())
    });
}

#[unsafe(no_mangle)]
fn android_main(android_app: AndroidApp) {
    VM_PTR.store(
        android_app.vm_as_ptr() as usize,
        std::sync::atomic::Ordering::SeqCst,
    );
    ACTIVITY_PTR.store(
        android_app.activity_as_ptr() as usize,
        std::sync::atomic::Ordering::SeqCst,
    );
    acquire_wake_lock_and_audio_focus();
    orb_ui::browser::set_android_grant_hook(open_storage_grant);
    orb_ui::update::set_open_url_hook(open_url);
    publish_device_language();
    let home = set_folders(&android_app);
    let songs_dir = home.as_ref().map(|h| h.join("Songs"));
    let mods_dir = home.as_ref().map(|h| h.join("Mods"));
    for dir in [&songs_dir, &mods_dir].into_iter().flatten() {
        let _ = std::fs::create_dir_all(dir);
    }
    orb_ui::crash::install(orb_ui::about::VERSION);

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

    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        viewport: egui::ViewportBuilder::default().with_fullscreen(true),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Reborn 338",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
            // menus/dialogs sized for fingers, not a mouse (after KM41)
            cc.egui_ctx.set_zoom_factor(1.3);
            let mut app = App::with_link(panel, link, None);
            app.samples = app_samples;
            app.audio = Some(controller);
            app.menu = true;
            app.pan_zoom = true;
            app.enable_logo_anim();
            app.settings = settings;
            if app.settings.songs_dir.is_none() {
                app.settings.songs_dir = songs_dir;
            }
            if app.settings.mods_dir.is_none() {
                app.settings.mods_dir = mods_dir;
            }
            let mut midi = orb_ui::midi::MidiRuntime::new();
            midi.configure(&app.settings.midi);
            app.midi = Some(midi);
            app.action(|app| {
                app.start(None);
                for e in start_errors {
                    app.fail(e);
                }
            });
            Ok(Box::new(orb_host::HostApp::new(app)) as Box<dyn eframe::App>)
        }),
    );
    if let Err(e) = result {
        eprintln!("Reborn 338 Android: {e}");
    }
}
