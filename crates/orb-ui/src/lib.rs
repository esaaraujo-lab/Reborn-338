//! The bundled desktop UI (milestone m-3): the song window of the original, drawn from the
//! SVG art set `assets/ui` with egui, with the original's widget behavior
//! (docs/ui_spec.md). `model` holds the state and the events the engine must hear; `link`
//! turns them into the original panel's messages and the real-time player's commands and
//! takes the player's snapshot back into the panel (task-045); `session` opens songs and the
//! built-in kit; `behavior` is the widgets' interaction math; `skin` is the look of the panel
//! (its layout and renderer, `skin::svg::modern`); `controller` runs all the
//! panel's input on the current skin's layout; `app` is the window.

pub mod about;
pub mod app;
pub mod art;
#[cfg(not(target_arch = "wasm32"))]
pub mod audio_window;
pub mod audition;
pub mod autosave;
pub mod backdrop;
pub mod behavior;
pub mod browser;
pub mod clipboard;
pub mod collection;
pub mod controller;
/// The standalone app's MIDI runtime (input/output ports + router), native only (task-188/184).
/// The shared controller-library list (standalone window + Live PA).
#[cfg(not(target_arch = "wasm32"))]
pub mod controller_library;
#[cfg(not(target_arch = "wasm32"))]
pub mod controller_window;
#[cfg(not(target_arch = "wasm32"))]
pub mod controllers;
pub mod crash;
pub mod default_kit;
pub mod document;
pub mod drum_editor;
pub mod drum_kit_mastering;
pub mod drum_kit_pack;
pub mod drum_kits;
pub mod drum_randomizer;
pub mod editor_frame;
pub mod embed;
pub mod error_banner;
pub mod generate;
pub mod info;
pub mod key_help;
pub mod keys;
pub mod kit_library;
pub mod layout;
pub mod link;
pub mod locale;
pub mod logo_anim;
pub mod master_window;
pub mod menu;
#[cfg(not(target_arch = "wasm32"))]
pub mod midi;
#[cfg(not(target_arch = "wasm32"))]
pub mod midi_window;
#[cfg(not(target_arch = "wasm32"))]
pub mod mod_download;
pub mod mod_info;
pub mod model;
pub mod palette;
pub mod panel_input;
pub mod pattern_editor;
pub mod pattern_json;
pub mod plugin_usage;
pub mod portable;
pub mod preset_library;
/// The modular rack's runtime layout (Module 5, Passo 1). Ungated on purpose:
/// `document.rs` needs `rack_layout::Owner` for the dedicated-FX chunks in both
/// configurations; every caller that builds bands or menus stays behind
/// `rack-modular`, so a build without the flag behaves exactly as before.
pub mod rack_layout;
#[cfg(feature = "rack-modular")]
pub mod rack_menu;
#[cfg(not(target_arch = "wasm32"))]
pub mod radio;
pub mod random;
pub mod randomizer;
pub mod randomizer_panel;
pub mod rbsx;
pub mod rgen;
pub mod rng;
pub mod routing_window;
pub mod scale;
pub mod session;
pub mod settings;
pub mod shortcuts;
pub mod skin;
pub mod studio;
pub mod template;
/// Self-update prompt: Android APK + desktop standalone/Live PA;
/// the web build has no prompt (it is always the served build).
#[cfg(not(target_arch = "wasm32"))]
pub mod update;
pub mod value_format;
pub mod version;
#[cfg(target_arch = "wasm32")]
pub mod web;
