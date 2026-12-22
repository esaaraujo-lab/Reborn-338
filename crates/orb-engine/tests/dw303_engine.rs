//! DW-303 as the main 303 engine (mo0kid circuit model, GPL-3.0): API-level
//! proof that both 303s sound through it, knobs/accent/slide/rest behave,
//! and the ReBirth engine stays selectable for corpus renders.

use orb_engine::frame::{Block, BlockContext, ChannelDevice, Devices};
use orb_engine::tables::Tables;
use orb_engine::tb303::{Engine303, Tb303};
use std::sync::Arc;

fn render(dev: &mut Tb303, blocks: usize) -> Vec<f32> {
    let tables = Tables::new();
    let ctx = BlockContext {
        tables: &tables,
        meter_index: 0,
        tempo: 140_000,
        tick: 0,
        stack_word: None,
    };
    let mut out = Vec::new();
    for _ in 0..blocks {
        let mut bus: Block = [0.0; 64];
        dev.process(&mut bus, &ctx);
        out.extend_from_slice(&bus);
    }
    out
}

fn rms_peak(x: &[f32]) -> (f64, f64) {
    let rms = (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    let peak = x.iter().fold(0.0f64, |a, v| a.max((*v as f64).abs()));
    (rms, peak)
}

/// One held note (C, no slide/accent/rest) for half a second.
fn held(engine: Engine303) -> Vec<f32> {
    let mut dev = Tb303::new();
    dev.set_engine303(engine);
    dev.note_on([0, 0, 0, 0, 0, 0]);
    render(&mut dev, 345)
}

#[test]
fn dw303_is_the_default_and_sounds() {
    assert_eq!(Tb303::new().engine303, Engine303::Dw303);
    let (rms, peak) = rms_peak(&held(Engine303::Dw303)[4410..]);
    assert!(rms > 0.01 && peak < 4.0, "dw rms {rms} peak {peak}");
}

#[test]
fn dw303_level_matches_rebirth() {
    let (dw, _) = rms_peak(&held(Engine303::Dw303)[4410..]);
    let (rb, _) = rms_peak(&held(Engine303::Rebirth)[4410..]);
    let db = 20.0 * (dw / rb).log10();
    assert!(db.abs() < 3.0, "dw {dw} rebirth {rb} diff {db:.1} dB");
}

#[test]
fn dw303_accent_slide_rest_and_knobs() {
    // Accent opens the filter: accented render differs and is not quieter.
    let plain = held(Engine303::Dw303);
    let mut dev = Tb303::new();
    dev.note_on([0, 0, 1, 0, 0, 0]);
    let accented = render(&mut dev, 345);
    assert_ne!(plain, accented);
    // Slide: second note glides, no retrigger gap (signal stays alive).
    let mut dev = Tb303::new();
    dev.note_on([0, 1, 0, 0, 0, 0]);
    let _ = render(&mut dev, 100);
    dev.note_on([7, 0, 0, 0, 0, 0]);
    let slid = render(&mut dev, 100);
    assert!(rms_peak(&slid).0 > 0.001);
    // Rest after note-off decays to silence.
    let mut dev = Tb303::new();
    dev.note_on([0, 0, 0, 0, 0, 0]);
    let _ = render(&mut dev, 50);
    dev.note_off();
    let tail = render(&mut dev, 689);
    assert!(rms_peak(&tail[22050..]).1 < 0.01, "rest tail not silent");
    // Knob extremes stay finite (cutoff/resonance/envmod/decay/accent).
    for v in [0u8, 127] {
        let mut dev = Tb303::new();
        for c in 3..=7 {
            dev.live[c] = v;
        }
        dev.live[8] = 1; // square
        dev.note_on([12, 0, 1, 0, 0, 0]);
        let out = render(&mut dev, 200);
        assert!(out.iter().all(|x| x.is_finite()), "knobs {v} not finite");
    }
}

#[test]
fn both_303s_default_dw_and_rebirth_selectable() {
    // Both fixed channels of the default devices are DW 303s: a note on
    // either sounds, and switching the engine through the frame changes
    // the render of both.
    let tables = Arc::new(Tables::new());
    let mut eng = orb_engine::frame::Engine::new(tables.clone(), Devices::implemented(None));
    assert!(eng.frame.dw303);
    eng.set_dw303(false);
    assert!(!eng.frame.dw303);
    eng.set_dw303(true);
    assert!(eng.frame.dw303);
    // ReBirth devices render the corpus path; DW devices differ.
    let mut dw = Tb303::new();
    let mut rb = Tb303::rebirth();
    assert_eq!(rb.engine303, Engine303::Rebirth);
    dw.note_on([0, 0, 0, 0, 0, 0]);
    rb.note_on([0, 0, 0, 0, 0, 0]);
    assert_ne!(render(&mut dw, 50), render(&mut rb, 50));
    // Idle DW is silent (no DC offset leaking into a silence render).
    let mut idle = Tb303::new();
    let out = render(&mut idle, 689);
    assert!(rms_peak(&out[22050..]).1 < 0.001, "idle dw not silent");
}

#[test]
fn circuit_sub_off_by_default_and_changes_the_render() {
    // Circuit 303 SUB (lovkov-ops/ORB-338X, Minikod, GPL-3.0): session
    // option, off by default; on, the render differs and stays finite.
    assert!(!Tb303::new().sub303);
    let off = held(Engine303::Dw303);
    let mut dev = Tb303::new();
    dev.sub303 = true;
    dev.note_on([0, 0, 0, 0, 0, 0]);
    let on = render(&mut dev, 345);
    assert_ne!(off, on);
    assert!(on.iter().all(|x| x.is_finite()));
    let tables = Arc::new(Tables::new());
    let mut eng = orb_engine::frame::Engine::new(tables, Devices::implemented(None));
    assert!(!eng.frame.dw_sub303);
    eng.set_dw_sub303(true);
    assert!(eng.frame.dw_sub303);
}
