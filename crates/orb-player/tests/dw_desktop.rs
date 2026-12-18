//! DW-303 on the desktop path (Elton 18/12: DW on desktop crackled the
//! other machines and the 303s did not sound): the player with DW on
//! (the default) sounds both 303s and the drum machines together, and
//! the realtime `Output` enables the adaptive DW guard that steps the
//! oversampling down under sustained load instead of starving the
//! callback.

mod common;

use common::{manifest, samples, send, song, tables};
use orb_player::output::Output;
use orb_player::{Command, Player};

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

#[test]
fn dw_on_desktop_player_sounds_303s_and_drums() {
    // full_mix: both 303s + 808 + 909 playing together.
    let s = song(&manifest()["diag"]["full_mix"]);
    let (mut p, mut a) = Player::new(tables(), Some(samples()));
    a.enable_taps();
    assert!(p.load(&s, Some(samples())).is_ok());
    send(&mut p, Command::Dw303(true));
    send(&mut p, Command::Play);
    let mut chan = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut mix = Vec::new();
    for _ in 0..200 {
        let mut out = vec![0i16; 2 * orb_player::CALL_FRAMES];
        a.render_i16(&mut out);
        mix.extend(out.iter().map(|&v| v as f32 / 32768.0));
        let taps = a.taps().expect("taps enabled");
        for (c, buf) in chan.iter_mut().enumerate() {
            buf.extend(taps.chunks(orb_engine::frame::TAP_WIDTH).map(|f| f[c]));
        }
    }
    assert!(p.snapshot().playing);
    // No realtime Output enabled the guard in this offline render.
    assert_eq!(p.snapshot().dw_level, 0);
    assert!(rms(&chan[0][4410..]) > 0.001, "303-1 silent with DW on");
    assert!(rms(&chan[1][4410..]) > 0.001, "303-2 silent with DW on");
    assert!(rms(&chan[2][4410..]) > 0.001, "808 silent with DW on");
    assert!(rms(&chan[3][4410..]) > 0.001, "909 silent with DW on");
    assert!(rms(&mix[4410..]) > 0.001, "mix silent with DW on");
}

#[test]
fn realtime_output_sounds_with_dw_on() {
    // The desktop callback body: an `Output` at 44.1 kHz filling device
    // buffers with DW on sounds (and carries the adaptive guard).
    let s = song(&manifest()["diag"]["full_mix"]);
    let (mut p, a) = Player::new(tables(), Some(samples()));
    assert!(p.load(&s, Some(samples())).is_ok());
    send(&mut p, Command::Dw303(true));
    send(&mut p, Command::Play);
    let mut out = Output::new(a, 2, 44_100).expect("output");
    let mut buf = vec![0f32; 2 * 1024];
    let mut all = Vec::new();
    for _ in 0..200 {
        out.fill(&mut buf);
        all.extend_from_slice(&buf);
    }
    assert!(rms(&all[4410..]) > 0.001, "output silent with DW on");
}
