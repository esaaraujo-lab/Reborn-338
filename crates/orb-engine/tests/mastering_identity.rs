//! The mastering suite's frame integration (D-MST-3/D-MST-7): a strip or a bus
//! that is on with every block bypassed renders byte-identically to the suite
//! being off, and a strip that actually cuts does change the audio (so the
//! identity is not vacuous — the strips really sit in the path).

mod common;

use std::sync::Arc;

use orb_engine::frame::export;
use orb_engine::frame::{Devices, Engine};
use orb_engine::mastering::{
    ChannelStripSettings, MachineStripSettings, MasterBusSettings, VoiceStripSettings,
};
use orb_engine::tables::Tables;

/// A strip that is on with every block bypassed.
fn bypassed_strip() -> ChannelStripSettings {
    ChannelStripSettings {
        enabled: true,
        eq_bypass: true,
        comp_bypass: true,
        sat_bypass: true,
        ..ChannelStripSettings::default()
    }
}

/// A bus that is on with every block bypassed.
fn bypassed_bus() -> MasterBusSettings {
    MasterBusSettings {
        enabled: true,
        eq_bypass: true,
        glue_bypass: true,
        mb_bypass: true,
        sat_bypass: true,
        clip_bypass: true,
        img_bypass: true,
        lim_bypass: true,
        ..MasterBusSettings::default()
    }
}

fn render(name: &str, setup: impl FnOnce(&mut Engine)) -> Vec<i16> {
    render_in("diag", name, setup)
}

fn render_in(set: &str, name: &str, setup: impl FnOnce(&mut Engine)) -> Vec<i16> {
    let m = common::manifest();
    let e = &m[set][name];
    let s = common::song(e);
    let mut eng = Engine::new(
        Arc::new(Tables::new()),
        Devices::implemented_rebirth(Some(common::samples())),
    );
    setup(&mut eng);
    export::export_song(&mut eng, &s, e["idle_blocks"].as_u64().unwrap() as u32).unwrap()
}

/// The suite on with every block bypassed renders byte-identically to the
/// suite off, on songs whose sound is the 808's snare and bass and the 909's
/// bass (so the voice strips' split path runs with real audio).
#[test]
fn bypassed_suite_is_bit_identical() {
    for name in ["808_snare", "808_bass", "909_bass"] {
        let base = render(name, |_| {});
        let stripped = render(name, |eng| {
            eng.frame.set_master_bus(bypassed_bus());
            eng.frame.set_machine_strips(MachineStripSettings {
                strips: [bypassed_strip(); 5],
            });
            eng.frame.set_voice_strips(VoiceStripSettings {
                strips: [bypassed_strip(); 8],
            });
        });
        assert_eq!(stripped, base, "{name}: a bypassed suite changed the audio");
    }
}

/// The strips are really in the path: an 808 BD voice strip with a 500 Hz
/// high-pass changes the 808 bass song's audio.
#[test]
fn a_voice_strip_that_cuts_changes_the_audio() {
    let base = render("808_bass", |_| {});
    let cut = render("808_bass", |eng| {
        let mut strips = VoiceStripSettings::default();
        strips.strips[0] = ChannelStripSettings {
            enabled: true,
            eq_hpf_hz: 500.0,
            ..ChannelStripSettings::default()
        };
        eng.frame.set_voice_strips(strips);
    });
    assert_ne!(cut, base, "the BD strip did not change the audio");
    assert_eq!(cut.len(), base.len());
}

/// The voice strips' identity with many voices sounding at once, on real
/// corpus songs: `full_mix` (every machine) and a shipped song. The split
/// render must not regroup the f32 voice sum: with every strip on and
/// every block bypassed, the audio is bit-identical to the suite off.
/// (One voice cannot prove this: regrouping only shows when several
/// voices sum in the same block.)
#[test]
fn bypassed_voice_strips_are_bit_identical_with_many_voices() {
    for (set, name) in [("diag", "full_mix"), ("shipped", "G-Spot")] {
        let base = render_in(set, name, |_| {});
        assert!(base.iter().any(|&x| x != 0), "{name}: silent base");
        let stripped = render_in(set, name, |eng| {
            eng.frame.set_voice_strips(VoiceStripSettings {
                strips: [bypassed_strip(); 8],
            });
        });
        assert_eq!(
            stripped, base,
            "{name}: bypassed voice strips changed the audio"
        );
    }
}
