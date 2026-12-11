//! The live MIDI output's tracks: what the plugin sends to the DAW while the song plays.
//!
//! The plugin's main thread builds them from the file export's tracks (`orb-plugin`'s
//! `clip::full_tracks`): the same notes, channels and timing as the "Converter para MIDI"
//! file, only sent live instead of written. The process side's scheduler (`orb-plugin`'s
//! `live_out::LiveOut`) walks them against the engine's position and emits the note-ons
//! and note-offs whose tick the block covers.

/// One note of a live track, as the file export writes it (`orb-plugin`'s `clip::Note`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveNote {
    /// The start tick, in the song's ticks (0..`LiveTracks::length`).
    pub start: u32,
    /// The end tick; the file export's note-off is at `end.max(start + 1)`.
    pub end: u32,
    /// The MIDI key.
    pub key: u8,
    /// The velocity; the 303's accent is a louder velocity, as in the export.
    pub velocity: u8,
}

/// One machine's live track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveTrack {
    /// The MIDI channel (0-based) of the track's notes: 303-1 channel 1, 303-2 channel 2,
    /// 808 channel 3, 909 channel 4. That is the channel on the plugin's one MIDI output
    /// bus; it is also the bus index the track takes when the plugin framework gains one
    /// MIDI output bus per machine (bus 0 is 303-1, bus 1 is 303-2, bus 2 is 808, bus 3
    /// is 909), so the scheduler needs no other machine identity.
    pub channel: u8,
    /// The notes, by start tick.
    pub notes: Vec<LiveNote>,
}

/// The tracks the plugin sends live.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveTracks {
    /// The instrument tracks (303-1, 303-2, 808, 909) and the Master: no conductor, no
    /// sampler track — the live output sends the export's notes, including the Master's
    /// toggle notes on the remote channel. A single-machine plugin has two tracks, its
    /// machine's and the Master's.
    pub tracks: Vec<LiveTrack>,
    /// The length in ticks (bars * 768); 768 in pattern mode.
    pub length: u32,
    /// Whether the tracks were built for song mode (the engine's song mode at build time).
    pub song_mode: bool,
}
