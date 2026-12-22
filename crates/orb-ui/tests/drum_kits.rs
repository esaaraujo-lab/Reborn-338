//! The 808/909 kit bars (Elton, 14/12): a kit choice per machine
//! persists in the song (`RKIT`, GLOB referencing a mod for stock
//! ReBirth), restores on reopen, never inherits the previous song's
//! kit, falls back to Standard with a warning when the mod is absent,
//! and deforms nothing — patterns, mix and effects are byte-identical
//! across a kit change (the preservation gate).

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use orb_cli::mods::STANDARD;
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
    // SAFETY: set once; the Reborn mods folder is the empty temp dir,
    // and downloads are off, so a missing mod is the Standard fallback.
    unsafe { std::env::set_var("ORB_UI_CONFIG", dir.path().join("ui.toml")) };
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    let tables = T.get_or_init(|| Arc::new(Tables::new())).clone();
    let samples = rbm::standard::builtin_samples();
    let (link, _audio) = Link::new(tables, Some(samples.clone()));
    // the audio side lives in the link's player for the test's life
    std::mem::forget(_audio);
    let mut app = App::with_link(Panel::new(), link, None);
    app.disable_mod_downloads();
    app.disable_kit_library();
    app.samples = Some(samples);
    app
}

fn open(app: &mut App, bytes: &[u8]) {
    let opened = session::open_bytes(bytes, "test song").unwrap();
    app.adopt(Path::new("test.rbs"), opened);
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

fn shipped() -> Vec<u8> {
    std::fs::read(root().join("tests/songs/shipped/Silent Default Song.rbs")).unwrap()
}

/// Save -> close -> reopen: the per-machine kits (and the 707's, in
/// SMPL) come back; opening another song takes that song's kit or
/// Standard, never the previous one.
#[test]
fn kit_choice_persists_reopens_and_never_inherits() {
    let mut app = make_app();
    open(&mut app, &shipped());
    assert_eq!(app.doc.kit_names, [STANDARD, STANDARD]);
    // choose a kit per machine (mods not installed here: Standard
    // plays meanwhile, with the warning on the status line)
    app.apply_drum_kit(0, "Hard Techno 8A");
    assert!(
        app.status
            .as_deref()
            .is_some_and(|s| s.contains("Hard Techno 8A")),
        "status: {:?}",
        app.status
    );
    app.apply_drum_kit(1, "DnB 12B");
    pump(&mut app);
    assert_eq!(app.doc.kit_names, ["Hard Techno 8A", "DnB 12B"]);
    assert_eq!(app.panel.drum_kit, app.doc.kit_names);
    // the 707's kit name rides in SMPL as before
    app.panel.sampler_kit = "Techno 8A 01".into();
    app.panel.sampler_samples[0] = Some(orb_ui::model::SampleRef {
        name: "BD.aif".into(),
        format: "aif".into(),
        bytes: Arc::new(vec![1, 2, 3, 4]),
    });

    let bytes = app.song_bytes().unwrap();
    let saved = rbs::Song::parse(&bytes).unwrap();
    assert_eq!(
        saved.rkit,
        Some(rbs::Rkit {
            tr808: rbs::KitRef::Mod {
                name: "Hard Techno 8A".into()
            },
            tr909: rbs::KitRef::Mod {
                name: "DnB 12B".into()
            },
        })
    );
    // stock ReBirth opens it on a referenced mod (the GLOB name)
    assert_eq!(saved.glob.mod_name, "Hard Techno 8A");
    assert_eq!(saved.smpl.as_ref().unwrap().kit, "Techno 8A 01");

    // reopen in a fresh app: the kits restore from the song
    let mut app2 = make_app();
    open(&mut app2, &bytes);
    assert_eq!(app2.doc.kit_names, ["Hard Techno 8A", "DnB 12B"]);
    assert_eq!(app2.panel.drum_kit, ["Hard Techno 8A", "DnB 12B"]);
    assert_eq!(app2.panel.sampler_kit, "Techno 8A 01");

    // opening another (Standard) song: no inheritance
    open(&mut app2, &shipped());
    assert_eq!(app2.doc.kit_names, [STANDARD, STANDARD]);
    assert_eq!(app2.panel.drum_kit, [STANDARD, STANDARD]);

    // a song naming an absent mod: Standard plays, warning shown,
    // the name is kept so the download can apply it when it lands
    let mut song = rbs::Song::parse(&shipped()).unwrap();
    song.glob.mod_name = "Mod Ausente".into();
    song.rkit = None;
    open(&mut app2, &song.write().unwrap());
    assert_eq!(app2.doc.kit_names, ["Mod Ausente", "Mod Ausente"]);
    assert_eq!(
        app2.doc.kits,
        [orb_cli::mods::Kit::Standard, orb_cli::mods::Kit::Standard]
    );
}

/// The preservation gate: a kit change touches only the kit
/// assignment (RKIT + the GLOB reference) — patterns, mixer, effects,
/// tracks and every device block are byte-identical before and after.
#[test]
fn kit_change_preserves_patterns_mix_and_effects_exactly() {
    let mut app = make_app();
    open(&mut app, &shipped());
    // some state worth preserving: a knob, the mixer, a pattern step
    app.panel.press("tr808.kit_next", 0.0);
    app.panel.events.clear();
    let before = rbs::Song::parse(&app.song_bytes().unwrap()).unwrap();
    app.apply_drum_kit(0, "Kit Novo 8A");
    app.apply_drum_kit(1, "Outro Kit");
    pump(&mut app);
    let after = rbs::Song::parse(&app.song_bytes().unwrap()).unwrap();
    assert_eq!(before.tb303, after.tb303);
    assert_eq!(before.tr808, after.tr808);
    assert_eq!(before.tr909, after.tr909);
    assert_eq!(before.mixer, after.mixer);
    assert_eq!(before.delay, after.delay);
    assert_eq!(before.pcf, after.pcf);
    assert_eq!(before.dist, after.dist);
    assert_eq!(before.comp, after.comp);
    assert_eq!(before.tracks, after.tracks);
    assert_eq!(before.usri, after.usri);
    // only the kit assignment moved
    assert_ne!(before.rkit, after.rkit);
    assert_eq!(after.glob.mod_name, "Kit Novo 8A");
    // field by field: Glob equality also compares the raw chunk, whose
    // mod-name bytes are exactly what the kit change rewrites
    let (b, a) = (&before.glob, &after.glob);
    assert_eq!(
        (
            b.song_mode,
            b.loop_on,
            b.tempo,
            b.loop_start,
            b.loop_end,
            b.shuffle,
            b.vintage
        ),
        (
            a.song_mode,
            a.loop_on,
            a.tempo,
            a.loop_start,
            a.loop_end,
            a.shuffle,
            a.vintage
        )
    );
}

/// The bar itself: prev/next cycle the catalog, the list opens, and
/// choosing from it emits the DrumKit event — panel state only.
#[test]
fn kit_bar_cycles_and_lists_like_the_707() {
    let mut panel = Panel::new();
    assert_eq!(panel.drum_kit, [STANDARD, STANDARD]);
    panel.press("tr808.kit_next", 0.0);
    assert_ne!(panel.drum_kit[0], STANDARD);
    assert_eq!(panel.drum_kit[1], STANDARD);
    assert!(
        panel
            .events
            .iter()
            .any(|e| matches!(e, orb_ui::model::Event::DrumKit { machine: 0, .. }))
    );
    panel.press("tr909.kit_list", 0.0);
    assert_eq!(panel.drum_kit_list, Some(1));
    // tocar no nome/faixa abre a lista igual ao V (APK retrato: o V
    // fica fora do corte do cover; Elton, 16/12 19:09)
    panel.press("tr909.kit_name", 0.0);
    assert_eq!(panel.drum_kit_list, None);
    panel.press("tr808.kit_strip", 0.0);
    assert_eq!(panel.drum_kit_list, Some(0));
    panel.press("tr808.kit_name", 0.0);
    assert_eq!(panel.drum_kit_list, None);
    panel.press("ondamoler.kit_name", 0.0);
    assert!(panel.sampler_kit_list);
    panel.choose_drum_kit(1, STANDARD);
    assert_eq!(panel.drum_kit_list, None);
    // every skin carries both bars (parity: Modern, Classic Modern,
    // Classic — the Live PA's skin)
    for table in [
        orb_ui::layout::LAYOUT_TSV,
        orb_ui::skin::svg::CLASSIC_MODERN_TSV,
        orb_ui::skin::svg::CLASSIC_TSV,
    ] {
        for id in [
            "tr808.kit_prev",
            "tr808.kit_name",
            "tr808.kit_next",
            "tr808.kit_list",
            "tr909.kit_prev",
            "tr909.kit_name",
            "tr909.kit_next",
            "tr909.kit_list",
        ] {
            assert!(table.contains(id), "{id} missing from a skin table");
        }
    }
}

/// A real installed mod chosen on the bar loads its samples (Elton,
/// 15/12: "escolheu kit dos mods e não funcionou") and persists:
/// `ORB_THIRDPARTY_MODS_DIR` points at a folder of recrypted mods,
/// `ORB_TEST_DRUM_KIT` names the mod (default "Anomaly 2.0").
#[test]
fn a_real_mod_kit_loads_and_persists() {
    let Some(dir) = std::env::var_os("ORB_THIRDPARTY_MODS_DIR") else {
        eprintln!("skipped: ORB_THIRDPARTY_MODS_DIR not set");
        return;
    };
    let name = std::env::var("ORB_TEST_DRUM_KIT").unwrap_or_else(|_| "Anomaly 2.0".into());
    // índice de kits tratados publicado (quando presente): o seletor
    // carrega o kit masterizado por voz
    if let Ok(index) = std::env::var("ORB_DRUM_KIT_INDEX")
        && let Ok(text) = std::fs::read_to_string(&index)
    {
        orb_ui::drum_kit_mastering::publish_for_test(&text).unwrap();
        assert!(orb_ui::drum_kit_mastering::known() > 700);
    }
    let mods_dir = PathBuf::from(dir);
    let mut app = make_app();
    app.settings.mods_dir = Some(mods_dir.clone());
    open(&mut app, &shipped());
    // the catalog lists the mod from the scanned folder; then the
    // settings folder goes away, as on the Mac DMG where the Mods
    // folder is implicit and no settings folder is set — choosing
    // the listed kit must still load it (Elton, 15/12 23:30)
    app.refresh_mods();
    app.settings.mods_dir = None;
    app.apply_drum_kit(0, &name);
    pump(&mut app);
    assert_eq!(app.doc.kit_names[0], name, "status: {:?}", app.status);
    assert!(
        matches!(app.doc.kits[0], orb_cli::mods::Kit::Mod(_)),
        "kit did not load: status {:?}",
        app.status
    );
    assert!(
        app.status.as_deref().is_some_and(|s| {
            s == format!("Kit {name} cru na 808")
                || s == format!("Kit {name} masterizado por voz na 808")
        }),
        "status: {:?}",
        app.status
    );
    let bytes = app.song_bytes().unwrap();
    let saved = rbs::Song::parse(&bytes).unwrap();
    assert_eq!(
        saved.rkit.map(|r| r.tr808),
        Some(rbs::KitRef::Mod { name: name.clone() })
    );
    // reopen: the same mod loads again from the song
    let mut app2 = make_app();
    app2.settings.mods_dir = Some(mods_dir);
    open(&mut app2, &bytes);
    assert_eq!(app2.doc.kit_names[0], name);
    assert!(matches!(app2.doc.kits[0], orb_cli::mods::Kit::Mod(_)));
}

/// Escolher de novo o mesmo kit emite de novo: é o retry quando a
/// carga falhou ou o download caiu (Elton, 15/12).
#[test]
fn choosing_the_same_kit_again_retries() {
    let mut panel = Panel::new();
    panel.choose_drum_kit(0, "Anomaly 2.0");
    panel.choose_drum_kit(0, "Anomaly 2.0");
    let n = panel
        .events
        .iter()
        .filter(|e| matches!(e, orb_ui::model::Event::DrumKit { machine: 0, .. }))
        .count();
    assert_eq!(n, 2);
}

/// Export renders what plays (Elton, 18/12): with a different mod kit
/// on each machine, the exported file carries the 808 half of one kit
/// and the 909 half of the other — not the single GLOB mod on both.
/// `ORB_THIRDPARTY_MODS_DIR` plus `ORB_TEST_DRUM_KIT` /
/// `ORB_TEST_DRUM_KIT2` name the two mods.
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
    let song = std::fs::read(root().join("tests/songs/shipped/A Taste of Haste.rbs")).unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let export = |kits: [&str; 2], file: &str| -> Vec<u8> {
        let mut app = make_app();
        app.settings.mods_dir = Some(mods_dir.clone());
        open(&mut app, &song);
        // a full mods folder scan under load outlasts `pump`
        let pump_long = |app: &mut App| {
            for _ in 0..12000 {
                if !app.drum_kit_loading() {
                    return;
                }
                app.pump_drum_kit_apply();
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            panic!("kit load never landed");
        };
        app.apply_drum_kit(0, kits[0]);
        pump_long(&mut app);
        app.apply_drum_kit(1, kits[1]);
        pump_long(&mut app);
        assert!(
            app.doc
                .kits
                .iter()
                .all(|k| matches!(k, orb_cli::mods::Kit::Mod(_))),
            "kits did not load: {:?} status {:?}",
            app.doc.kit_names,
            app.status
        );
        let path = out_dir.path().join(file);
        app.export_to(&path);
        for _ in 0..24000 {
            if !app.exporting() {
                break;
            }
            app.poll_export(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(!app.exporting(), "export never landed: {:?}", app.status);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{file}: {e}, status {:?}", app.status))
    };
    let ab = export([&name_a, &name_b], "ab.wav");
    let aa = export([&name_a, &name_a], "aa.wav");
    let bb = export([&name_b, &name_b], "bb.wav");
    assert_ne!(aa, bb, "the two kits render the same: pick other mods");
    assert_ne!(ab, aa, "export used kit A on both machines");
    assert_ne!(ab, bb, "export used kit B on both machines");
}
