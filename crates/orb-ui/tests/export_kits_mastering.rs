//! Export renders what plays (Elton, 18/12): a different mod kit on
//! the 808 and on the 909 exports as the two halves composed (never
//! the single GLOB mod on both), and the chosen mastering chain —
//! estilo + rack + caráter, machine/voice strips — is in the file,
//! never an unmastered render.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use orb_engine::mastering::{ChannelStripSettings, MasterBusSettings, MasterPreset};
use orb_engine::tables::Tables;
use orb_ui::app::App;
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::session;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn make_app() -> App {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    let dir = DIR.get_or_init(|| tempfile::tempdir().unwrap());
    // SAFETY: set once, as in drum_kits.rs.
    unsafe { std::env::set_var("ORB_UI_CONFIG", dir.path().join("ui.toml")) };
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    let tables = T.get_or_init(|| Arc::new(Tables::new())).clone();
    let samples = rbm::standard::builtin_samples();
    let (link, _audio) = Link::new(tables, Some(samples.clone()));
    std::mem::forget(_audio);
    let mut app = App::with_link(Panel::new(), link, None);
    app.disable_mod_downloads();
    app.disable_kit_library();
    app.samples = Some(samples);
    app
}

fn open(app: &mut App) {
    let song = std::fs::read(root().join("tests/songs/shipped/A Taste of Haste.rbs")).unwrap();
    let opened = session::open_bytes(&song, "test song").unwrap();
    app.adopt(Path::new("test.rbs"), opened);
}

fn export(app: &mut App, path: &Path) -> Vec<u8> {
    let ctx = egui::Context::default();
    app.export_to(path);
    // the drum_kits.rs deadline: a full-song DW-303 render in a debug
    // test binary on a CI runner passes 60 s (experimental flags,
    // 2026-12-19); 2400 polls was 10x too short
    for _ in 0..24000 {
        if !app.exporting() {
            break;
        }
        app.poll_export(&ctx);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert!(!app.exporting(), "export never landed: {:?}", app.status);
    std::fs::read(path)
        .unwrap_or_else(|e| panic!("{}: {e}, status {:?}", path.display(), app.status))
}

fn pump(app: &mut App) {
    for _ in 0..1200 {
        if !app.drum_kit_loading() {
            return;
        }
        app.pump_drum_kit_apply();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("kit load never landed");
}

/// Estilo + rack + caráter + strips chosen in the session change the
/// exported file; without them the same song exports unmastered.
#[test]
fn export_carries_the_chosen_mastering_chain() {
    let dir = tempfile::tempdir().unwrap();
    let mut plain = make_app();
    open(&mut plain);
    let unmastered = export(&mut plain, &dir.path().join("plain.wav"));
    assert!(unmastered.len() > 44, "silent/empty export");

    let mut app = make_app();
    open(&mut app);
    // estilo: Hard Techno; rack+caráter: factory preset 2 over it
    let style = MasterBusSettings::preset(MasterPreset::HardTechno);
    let (rack, bus) =
        orb_engine::master_rack::apply_factory_preset(app.master_rack, style, 2, true);
    app.master_rack = rack;
    app.master_bus = bus;
    assert!(app.master_bus.enabled && app.master_rack.character == 2);
    // strips: a machine strip and a voice strip that really cut
    app.machine_strips.strips[2] = ChannelStripSettings {
        enabled: true,
        eq_hpf_hz: 300.0,
        ..ChannelStripSettings::default()
    };
    app.voice_strips.strips[0] = ChannelStripSettings {
        enabled: true,
        eq_hpf_hz: 500.0,
        ..ChannelStripSettings::default()
    };
    let mastered = export(&mut app, &dir.path().join("mastered.wav"));
    assert_eq!(mastered.len(), unmastered.len());
    assert_ne!(
        mastered, unmastered,
        "export ignored estilo+rack+caráter+strips"
    );
}

/// Two different mod kits (808 one, 909 the other) export as neither
/// kit alone. Needs real mods: `ORB_THIRDPARTY_MODS_DIR` plus
/// `ORB_TEST_DRUM_KIT` / `ORB_TEST_DRUM_KIT2` naming two of them.
#[test]
fn export_carries_each_machines_own_kit() {
    let Some(dir) = std::env::var_os("ORB_THIRDPARTY_MODS_DIR") else {
        eprintln!("skipped: ORB_THIRDPARTY_MODS_DIR not set");
        return;
    };
    let name_a = std::env::var("ORB_TEST_DRUM_KIT").unwrap_or_else(|_| "Anomaly 2.0".into());
    let name_b = std::env::var("ORB_TEST_DRUM_KIT2").unwrap_or_else(|_| "AXIOM peace".into());
    assert_ne!(name_a, name_b);
    let mods_dir = PathBuf::from(dir);
    let out_dir = tempfile::tempdir().unwrap();
    let run = |kits: [&str; 2], file: &str| -> Vec<u8> {
        let mut app = make_app();
        app.settings.mods_dir = Some(mods_dir.clone());
        open(&mut app);
        app.apply_drum_kit(0, kits[0]);
        pump(&mut app);
        app.apply_drum_kit(1, kits[1]);
        pump(&mut app);
        assert!(
            app.doc
                .kits
                .iter()
                .all(|k| matches!(k, orb_cli::mods::Kit::Mod(_))),
            "kits did not load: {:?} status {:?}",
            app.doc.kit_names,
            app.status
        );
        export(&mut app, &out_dir.path().join(file))
    };
    let ab = run([&name_a, &name_b], "ab.wav");
    let aa = run([&name_a, &name_a], "aa.wav");
    let bb = run([&name_b, &name_b], "bb.wav");
    assert_ne!(aa, bb, "the two kits render the same: pick other mods");
    assert_ne!(ab, aa, "export used kit A on both machines");
    assert_ne!(ab, bb, "export used kit B on both machines");
}

/// The Circuit 303 SUB that plays is in the export: SUB on exports a
/// different file than SUB off, same song and length.
#[test]
fn export_carries_the_circuit_303_sub() {
    let dir = tempfile::tempdir().unwrap();
    let mut plain = make_app();
    open(&mut plain);
    plain.panel.dw_sub303 = false;
    let off = export(&mut plain, &dir.path().join("sub-off.wav"));
    assert!(off.len() > 44, "silent/empty export");

    let mut app = make_app();
    open(&mut app);
    app.panel.dw_sub303 = true;
    let on = export(&mut app, &dir.path().join("sub-on.wav"));
    assert_eq!(on.len(), off.len());
    assert_ne!(on, off, "export ignored the Circuit 303 SUB");
}
