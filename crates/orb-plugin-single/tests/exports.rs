//! The single-machine plugin library exports a VST3 entry with the plugin's identity (its own
//! name and class id, never the rack's), and an instance of it creates, loaded through the VST3
//! C API.
//!
//! The test builds the library (`cargo build -p orb-plugin-single --lib --features
//! <kind>,orb-ui/app`, the cdylib the bundles hold; `cargo xtask bundle orb-plugin-single
//! --features <kind>` lays out the bundles from the same file) and loads it with the dynamic
//! loader. It is a minimal host of its own; loading in Reaper and the validators is task-204's.

use std::ffi::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::{Mutex, OnceLock};

use nice_plug::prelude::Vst3Plugin;
use orb_plugin_single::{NAME, SinglePlugin, VST3_CLASS_ID};

/// The feature this test build enables (exactly one).
fn feature() -> &'static str {
    if cfg!(feature = "303") {
        "303"
    } else if cfg!(feature = "808") {
        "808"
    } else if cfg!(feature = "909") {
        "909"
    } else if cfg!(feature = "sampler") {
        "sampler"
    } else {
        panic!("orb-plugin-single needs exactly one of the features 303, 808, 909, sampler");
    }
}

/// The plugin library, built once per test process.
fn library() -> &'static PathBuf {
    static LIB: OnceLock<PathBuf> = OnceLock::new();
    LIB.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let release = !cfg!(debug_assertions);
        let mut cmd = std::process::Command::new(env!("CARGO"));
        // `orb-ui/app` (eframe): the plugin depends on orb-ui with default features off, but
        // orb-ui cannot build without eframe — `generate.rs` and `app.rs` use it
        // unconditionally — so the library only builds when something else unifies the feature
        // in (the app, `-p orb-ui`, the release build "in Docker with the app"). The isolated
        // `-p orb-plugin-single` build has nothing to unify it, hence the extra feature here.
        cmd.args([
            "build",
            "-p",
            "orb-plugin-single",
            "--lib",
            "--features",
            &format!("{},orb-ui/app", feature()),
        ])
        .current_dir(&root);
        if release {
            cmd.arg("--release");
        }
        assert!(
            cmd.status().unwrap().success(),
            "cargo build -p orb-plugin-single"
        );
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("target"));
        target
            .join(if release { "release" } else { "debug" })
            .join(format!(
                "{}orb_plugin_single{}",
                std::env::consts::DLL_PREFIX,
                std::env::consts::DLL_SUFFIX
            ))
    })
}

fn load() -> libloading::Library {
    unsafe { libloading::Library::new(library()) }.expect("the plugin library loads")
}

/// A new instance of class `cid` of factory `f` with interface `iid`, created one at a time in
/// the process, as on a host that creates them on one main (UI) thread (task-302).
///
/// The tests run in parallel threads, and nice-plug's VST3 `createInstance` registers a window
/// class for its Windows event loop named `nice-event-loop-{QueryPerformanceCounter ticks}`
/// (nice-plug 0.4.2 `src/event_loop/windows.rs:78-94`). The counter runs at 10 MHz, so two
/// threads that create an instance in the same 100 ns register the same name; the second
/// `RegisterClassExA` fails with ERROR_CLASS_ALREADY_EXISTS (1410), and nice-plug's
/// `assert_ne!` inside the `extern "system"` entry aborts the process. The threads leave
/// `library()`'s `OnceLock` (the in-test cargo build) together, so their calls come within
/// microseconds of each other. On the test machine, 6 runs in 100 aborted this way.
unsafe fn create_instance(
    f: *mut vst3::Steinberg::IPluginFactory,
    cid: &vst3::Steinberg::TUID,
    iid: &vst3::Steinberg::TUID,
) -> *mut c_void {
    static MAIN_THREAD: Mutex<()> = Mutex::new(());
    let _main = MAIN_THREAD.lock().unwrap_or_else(|e| e.into_inner());
    let mut obj: *mut c_void = null_mut();
    unsafe {
        let vt = &*(*f).vtbl;
        assert_eq!(
            (vt.createInstance)(f, cid.as_ptr(), iid.as_ptr(), &mut obj),
            vst3::Steinberg::kResultOk
        );
    }
    obj
}

fn chars(b: &[c_char]) -> String {
    let bytes: Vec<u8> = b
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(bytes).expect("the name is UTF-8")
}

#[test]
fn the_vst3_factory_has_the_single_plugin_identity() {
    use vst3::Steinberg::{
        IPluginFactory, IPluginFactory2, IPluginFactory2_iid, PClassInfo2, PFactoryInfo, kResultOk,
    };
    let lib = load();
    let get: libloading::Symbol<unsafe extern "system" fn() -> *mut IPluginFactory> =
        unsafe { lib.get(b"GetPluginFactory\0") }.unwrap();
    unsafe {
        let f = get();
        assert!(!f.is_null());
        let vt = &*(*f).vtbl;
        let mut fi: PFactoryInfo = std::mem::zeroed();
        assert_eq!((vt.getFactoryInfo)(f, &mut fi), kResultOk);
        assert_eq!(chars(&fi.vendor), "Rebirth Curereca");
        assert_eq!(chars(&fi.url), "https://pingw33n.github.io/OpenRB-338/");
        assert!((vt.countClasses)(f) >= 1);
        let mut f2: *mut c_void = null_mut();
        assert_eq!(
            (vt.base.queryInterface)(f as *mut _, &IPluginFactory2_iid, &mut f2),
            kResultOk
        );
        let f2 = f2 as *mut IPluginFactory2;
        let mut ci: PClassInfo2 = std::mem::zeroed();
        assert_eq!(((*(*f2).vtbl).getClassInfo2)(f2, 0, &mut ci), kResultOk);
        let cid: Vec<u8> = ci.cid.iter().map(|&c| c as u8).collect();
        assert_eq!(cid, <SinglePlugin as Vst3Plugin>::PLATFORM_VST3_CLASS_ID);
        assert_eq!(cid, VST3_CLASS_ID.to_vec());
        // never the rack's GUID
        assert_ne!(
            cid,
            orb_plugin::VST3_CLASS_ID.to_vec(),
            "the single plugin is not the rack"
        );
        assert_eq!(chars(&ci.name), NAME);
        assert_eq!(chars(&ci.category), "Audio Module Class");
        assert_eq!(chars(&ci.subCategories), "Instrument|Synth");
        assert_eq!(chars(&ci.vendor), "Rebirth Curereca");
        // the About box's version string, not Cargo's 0.1.0 (task-291). The date and minute are
        // not compared with the About box's: the cdylib and this test binary are built at
        // different times, so their build minutes differ. The shape and the git part are.
        let v = chars(&ci.version);
        let shape = |s: &str| {
            let (n, g) = s.split_once(" (")?;
            let d: Vec<&str> = n.split('.').collect();
            let ok = d.len() == 3 && d.iter().all(|x| x.chars().all(|c| c.is_ascii_digit()));
            (ok && g.ends_with(')')).then(|| g.to_string())
        };
        let about = shape(orb_ui::about::VERSION).expect("the About box string has its shape");
        assert_eq!(shape(&v), Some(about), "{v}");
        ((*(*f2).vtbl).base.base.release)(f2 as *mut _);
        (vt.base.release)(f as *mut _);
    }
}

#[test]
fn an_instance_of_the_single_plugin_creates() {
    use vst3::Steinberg::Vst::IComponent_iid;
    use vst3::Steinberg::{IPluginFactory, IPluginFactory2, IPluginFactory2_iid};
    let lib = load();
    let get: libloading::Symbol<unsafe extern "system" fn() -> *mut IPluginFactory> =
        unsafe { lib.get(b"GetPluginFactory\0") }.unwrap();
    unsafe {
        let f = get();
        let mut f2: *mut c_void = null_mut();
        assert_eq!(
            ((*(*f).vtbl).base.queryInterface)(f as *mut _, &IPluginFactory2_iid, &mut f2),
            vst3::Steinberg::kResultOk
        );
        let f2 = f2 as *mut IPluginFactory2;
        let mut ci: vst3::Steinberg::PClassInfo2 = std::mem::zeroed();
        assert_eq!(
            ((*(*f2).vtbl).getClassInfo2)(f2, 0, &mut ci),
            vst3::Steinberg::kResultOk
        );
        let obj = create_instance(f, &ci.cid, &IComponent_iid);
        assert!(!obj.is_null());
        let obj = obj as *mut vst3::Steinberg::Vst::IComponent;
        ((*(*obj).vtbl).base.base.release)(obj as *mut _);
        ((*(*f2).vtbl).base.base.release)(f2 as *mut _);
        ((*(*f).vtbl).base.release)(f as *mut _);
    }
}

#[test]
fn the_default_instance_is_the_feature_kind() {
    use orb_plugin::single::Kind;
    let want = match feature() {
        "303" => Kind::Tb303,
        "808" => Kind::Tr808,
        "909" => Kind::Tr909,
        "sampler" => Kind::Sampler,
        _ => unreachable!(),
    };
    assert_eq!(SinglePlugin::kind(), want);
}
