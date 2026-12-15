//! A 303 piano key, heard (Elton, 15/12/2026): clicking a key of the 303's
//! piano plays the note it writes, as the ORB-338X fork does
//! (lovkov-ops/Minikod, GPL-3.0; adapted from its `audition.rs`, credit
//! lovkov-ops, Minikod and pingw33n for OpenRB-338). The original ReBirth
//! makes no sound when a key is pressed; the note is heard only when its
//! step plays.
//!
//! The song as the panel shows it is loaded into a second engine of its own,
//! the 303's selected pattern there gets the note on its first step and rests
//! after it, every other mixer channel is muted, and half a second of
//! pattern-mode playback is rendered. The player plays that as its preview
//! sample (the one the mod's startup sound uses), mixed after the song, so
//! the song, the running engine and the pattern are not touched: the only
//! pattern change is the note the key press itself writes. A step that is a
//! rest is heard as a note in the preview only; the pattern keeps its rest.
//!
//! Out of pitch mode the key is heard at any time, the song playing or not;
//! in pitch mode only while the song is stopped, so entering a line over a
//! playing pattern does not fight it.

use std::sync::{Arc, OnceLock};

use orb_engine::frame::export::REALTIME_FRAMES;
use orb_engine::frame::{Activation, Devices, Engine};
use orb_engine::song::{Device, Song};
use orb_engine::tables::Tables;

use crate::app::App;
use crate::model::Step303;

/// How long the heard note is, in frames (44100 a second): the step and the
/// tail of its decay.
pub const FRAMES: usize = 26_460;

/// The engine tables the heard notes render with, made once.
fn tables() -> Arc<Tables> {
    static TABLES: OnceLock<Arc<Tables>> = OnceLock::new();
    TABLES.get_or_init(|| Arc::new(Tables::new())).clone()
}

/// `engine`'s pattern-mode playback from the start, `frames` long, mono (left
/// and right averaged).
fn play_mono(engine: &mut Engine, frames: usize) -> Vec<i16> {
    engine.locate(0);
    engine.play();
    let mut buf = vec![0i16; 2 * REALTIME_FRAMES];
    let mut out = Vec::with_capacity(frames);
    while out.len() < frames {
        let n = REALTIME_FRAMES.min(frames - out.len());
        engine.render(&mut buf, n);
        out.extend(
            buf[..2 * n]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[l, r]| ((*l as i32 + *r as i32) / 2) as i16),
        );
    }
    engine.stop();
    out
}

/// Renders 303 `synth`'s `step` as the first step of its pattern `pattern` of
/// `song`, the other channels muted: mono int16 (left and right averaged),
/// [`FRAMES`] long. None when the engine refuses the song. `song` is only
/// read; the pattern the user edits is never touched.
pub fn render_note(song: &Song, synth: usize, pattern: u8, step: Step303) -> Option<Vec<i16>> {
    // a 303 plays no drum sample: the engine's silent placeholders are enough
    let mut engine = Engine::new(tables(), Devices::implemented(None));
    engine.load(song).ok()?;
    engine.activate(Activation::ReplacesCurrent {
        current_playing: false,
    });
    engine.stop();
    engine.set_song_mode(0);
    // a song file may hold a selection past 31 (the panel and the player keep
    // 31): the other rows tick too, and their arrays have 32 patterns
    for d in [
        Device::Tb303_1,
        Device::Tb303_2,
        Device::Tr808,
        Device::Tr909,
    ] {
        if song.device_payload(d)[1] > 31 {
            engine.device_param(d, 1, 31);
        }
    }
    let dev = if synth == 0 {
        Device::Tb303_1
    } else {
        Device::Tb303_2
    };
    // the note on step 1, rests after it, in a pattern long enough not to
    // repeat it; a rest step is heard as its note (the preview only)
    let bytes = |s: Step303, rest: bool| {
        [
            s.note,
            s.slide as u8,
            s.accent as u8,
            s.up as u8,
            s.down as u8,
            rest as u8,
        ]
    };
    for s in 0..16u8 {
        let b = if s == 0 {
            bytes(step, false)
        } else {
            bytes(Step303::default(), true)
        };
        engine.step(dev, pattern, s, &b);
    }
    engine.pattern_field(dev, pattern, 1, 16);
    engine.device_param(dev, 1, pattern);
    for c in 0..4u8 {
        engine.mixer_channel(c, 0, (c as usize == synth) as u8);
    }
    Some(play_mono(&mut engine, FRAMES))
}

/// The preview audio of a heard 303 key: `step` of 303 `synth`'s pattern
/// `pattern`, rendered from `song` (the song as the panel shows it). Shared
/// by the standalone/web/plugin app and the Live PA, so every app hears the
/// key the same way.
pub fn preview_audio(song: &Song, synth: usize, pattern: u8, step: Step303) -> Option<Vec<i16>> {
    render_note(song, synth, pattern, step)
}

impl App {
    /// A 303 piano key pressed this frame ([`crate::model::Panel::audition303`]):
    /// heard while there is a player; in pitch mode only while the song is
    /// stopped, out of it at any time. The standalone, the web app and the
    /// plugin editor all run this frame, so the key sounds in every one
    /// of them. (The native Android APK shares this frame too, but its
    /// branch is not merged yet, so no APK claim is made here.)
    pub(crate) fn audition_303(&mut self) {
        let Some((synth, pattern, step, any_time)) = self.panel.audition303.take() else {
            return;
        };
        if (self.panel.transport.playing && !any_time) || self.link.is_none() {
            return;
        }
        let note = self.panel.synth[synth].patterns[pattern as usize][step];
        let Ok(bytes) = self.song_bytes() else {
            return;
        };
        let Ok(parsed) = rbs::Song::parse(&bytes) else {
            return;
        };
        let Ok(song) = orb_engine::load::convert(&parsed) else {
            return;
        };
        if let (Some(audio), Some(link)) =
            (preview_audio(&song, synth, pattern, note), &mut self.link)
        {
            link.preview(&audio);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Song {
        let parsed = rbs::json::default_song();
        orb_engine::load::convert(&parsed).unwrap()
    }

    #[test]
    fn a_heard_303_key_renders_audible_audio() {
        let song = song();
        let step = Step303 {
            note: 0,
            ..Step303::default()
        };
        let audio = render_note(&song, 0, 0, step).expect("the default song renders");
        assert_eq!(audio.len(), FRAMES);
        let peak = audio.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 1000, "the heard note is audible, peak {peak}");
    }

    #[test]
    fn a_rest_step_is_heard_as_its_note_and_the_song_is_untouched() {
        let song = song();
        let before = format!("{:?}", song.tb303[0].payload());
        let step = Step303 {
            note: 7,
            rest: true,
            ..Step303::default()
        };
        let audio = render_note(&song, 0, 0, step).expect("the default song renders");
        let peak = audio.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 1000, "a rest's pitch is heard, peak {peak}");
        assert_eq!(format!("{:?}", song.tb303[0].payload()), before);
    }

    #[test]
    fn the_second_303_hears_its_own_note() {
        let song = song();
        let low = render_note(
            &song,
            1,
            0,
            Step303 {
                note: 0,
                ..Step303::default()
            },
        )
        .unwrap();
        let high = render_note(
            &song,
            1,
            0,
            Step303 {
                note: 12,
                ..Step303::default()
            },
        )
        .unwrap();
        assert_ne!(low, high, "the pitch follows the key");
    }
}
