//! The dev-only `REBORN_VST_SONG` environment variable (proposal 3 of the PR #8
//! comparison, `memory/vst-pr8-comparacao.md`): a plugin constructed with it set loads that
//! song; without it, a new song; a path that cannot be read, or bytes that do not parse,
//! are ignored. Its own test binary, so the variable cannot leak into another target's
//! tests (environment variables are process-global), and one lock serialises the tests
//! below (the threads of this binary share the one process variable).

mod common;

use std::sync::Mutex;

use common::song_bytes;
use orb_plugin::instance::OrbParams;

/// The one process variable, held while a test sets it, constructs and removes it.
static ENV: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    ENV.lock().unwrap_or_else(|e| e.into_inner())
}

/// The song `full_mix` as a file, for the variable to point at.
fn song_file() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("orb-plugin-env-song");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("full_mix.rbs");
    std::fs::write(&path, song_bytes("full_mix")).unwrap();
    path
}

#[test]
fn env_song_loads_at_construction() {
    let _guard = lock();
    let path = song_file();
    unsafe { std::env::set_var("REBORN_VST_SONG", &path) };
    let p = OrbParams::new();
    unsafe { std::env::remove_var("REBORN_VST_SONG") };
    let bytes = song_bytes("full_mix");
    assert!(
        p.main().doc.song.as_deref() == Some(bytes.as_slice()),
        "the env song did not load"
    );
}

#[test]
fn no_env_song_is_a_new_song() {
    let _guard = lock();
    unsafe { std::env::remove_var("REBORN_VST_SONG") };
    let p = OrbParams::new();
    assert!(p.main().doc.song.is_none());
}

#[test]
fn an_unreadable_env_song_is_ignored() {
    let _guard = lock();
    unsafe {
        std::env::set_var(
            "REBORN_VST_SONG",
            "/does/not/exist/reborn-vst-song.rbs",
        )
    };
    let p = OrbParams::new();
    unsafe { std::env::remove_var("REBORN_VST_SONG") };
    assert!(p.main().doc.song.is_none());
}

#[test]
fn an_unparsable_env_song_is_ignored() {
    let _guard = lock();
    let dir = std::env::temp_dir().join("orb-plugin-env-song");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("not-a-song.rbs");
    std::fs::write(&path, b"not a ReBirth song").unwrap();
    unsafe { std::env::set_var("REBORN_VST_SONG", &path) };
    let p = OrbParams::new();
    unsafe { std::env::remove_var("REBORN_VST_SONG") };
    assert!(p.main().doc.song.is_none());
}
