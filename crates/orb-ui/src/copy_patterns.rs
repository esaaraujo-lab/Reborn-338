//! File > Merge .rbs...: the patterns of other songs into the open one
//! (the user's approval of 2026-12-06, Decides D-CP-1..6, and Elton's merge
//! refinements of 2026-12-08): each destination machine takes its patterns from a
//! source machine of a source song it names, so one merge can mix machines from
//! several files, and a drum machine can be fed by the other drum machine. The
//! source songs are parsed, never loaded ([`crate::session::open_bytes`]), and each
//! chosen machine's data block (patterns + params, as song msg 41) and, with the
//! sequence on, its whole track go to the open song
//! ([`orb_player::Command::CopyMachine`], [`orb_engine::frame::Engine::copy_machine`]).
//! The destination song's other machines, mixer, FX, tempo, shuffle and loop do not
//! change unless the tempo option is on, and nothing is saved alone. Undo is one level
//! ([`crate::menu::Undo`]): the engine swaps its kept track lists back, the machines'
//! former blocks go back as `DeviceData`, and the former tempo and shuffle go back as
//! commands when the tempo was copied. The three Curereca merge items (from commit
//! `66ed7aa`, ported logic-only) ride along: a merged machine's dedicated rack (RFXD)
//! follows it both ways, an explicit kit (RKIT) comes only when the other song has
//! one, and the master FX (delay, PCF, distortion, compressor) come as an option from
//! the first source. A 1.x source is refused with a message, and the merge can save as
//! a new `A + B.rbs` instead of in place.

use std::path::Path;

use egui::{
    Align, ComboBox, Context, Frame, Id, Key, Layout, Margin, Modal, Modifiers, RichText, Stroke,
};
use orb_engine::seq::{LAST_EVENT_TICK, POOL_NODES, Pool};
use orb_engine::song::{Device, Song, TrackEvent};

use crate::app::App;
use crate::link::{ROW_DEVICES, is_empty_pattern};
use crate::menu::Undo;
use crate::palette::{INK, INK_DIM, SLATE_DARK, SLATE_LINE};

/// One source song of a merge: its file name and its parsed song, plus the file's
/// dedicated racks (RFXD) and explicit kit (RKIT) for the Curereca merge items.
struct SourceSong {
    name: String,
    song: Song,
    /// The source's dedicated racks; only read with the rack-modular feature.
    #[allow(dead_code)]
    rfxd: Option<rbs::Rfxd>,
    rkit: Option<rbs::Rkit>,
}

/// The kind of a pattern machine, for the merge's compatibility: a 303 takes only a
/// 303 (its patterns are 98-byte `Pattern303`), and the two drum machines share the
/// 194-byte `DrumPattern`, so 808 and 909 can feed each other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Tone,
    Drum,
}

fn kind(row: usize) -> Kind {
    if row < 2 { Kind::Tone } else { Kind::Drum }
}

/// The source rows a destination row can take (D-CP-6, generalized to a mapping):
/// a 303 takes a 303, a drum machine takes either drum machine.
fn compatible_sources(dst: usize) -> &'static [usize] {
    match dst {
        0 | 1 => &[0, 1],
        2 | 3 => &[2, 3],
        _ => unreachable!("merge has four destination rows"),
    }
}

/// The 303 index of a 303 device.
fn tb303_idx(d: Device) -> usize {
    match d {
        Device::Tb303_1 => 0,
        Device::Tb303_2 => 1,
        _ => unreachable!("a 303 device"),
    }
}

/// The payload of the source machine's patterns with the destination machine's params
/// (the knobs stay as the open song has them). The payload is the params block first,
/// then the 32 patterns, and the two drum machines share the pattern format, so this
/// also serves an 808 fed by a 909 and the other way round: the destination's params
/// and payload length stay, the source's patterns go in.
fn payload_patterns_only(source: &Song, src: Device, dest: &Song, dst: Device) -> Vec<u8> {
    use Device::*;
    match (src, dst) {
        (Tb303_1 | Tb303_2, Tb303_1 | Tb303_2) => {
            let mut dev = source.tb303[tb303_idx(src)].clone();
            dev.params = dest.tb303[tb303_idx(dst)].params;
            dev.payload()
        }
        (Tr808, Tr808) => {
            let mut dev = source.tr808.clone();
            dev.params = dest.tr808.params;
            dev.payload()
        }
        (Tr909, Tr909) => {
            let mut dev = source.tr909.clone();
            dev.params = dest.tr909.params;
            dev.payload()
        }
        (Tr808, Tr909) => {
            let mut dev = dest.tr909.clone();
            dev.patterns = source.tr808.patterns;
            dev.payload()
        }
        (Tr909, Tr808) => {
            let mut dev = dest.tr808.clone();
            dev.patterns = source.tr909.patterns;
            dev.payload()
        }
        _ => unreachable!("merge only maps a machine to one of its own kind"),
    }
}

/// Whether the mapping feeds a drum machine from the other drum machine: the knobs
/// cannot cross kits, and only the arrangement (the pattern-selection events) crosses.
fn cross_drum(src_row: usize, dst_row: usize) -> bool {
    kind(dst_row) == Kind::Drum && src_row != dst_row
}

/// The payload to send for destination row `dst_row` from source row `src_row` of
/// `source`: the source's block whole when the knobs go too, the patterns-only block
/// otherwise. A drum machine fed by the other drum machine always takes the
/// patterns-only block.
fn merge_payload(
    source: &Song,
    src_row: usize,
    dest: &Song,
    dst_row: usize,
    knobs: bool,
) -> Vec<u8> {
    let src = ROW_DEVICES[src_row];
    let dst = ROW_DEVICES[dst_row];
    if knobs && !cross_drum(src_row, dst_row) {
        source.device_payload(src)
    } else {
        payload_patterns_only(source, src, dest, dst)
    }
}

/// The track events to send for a destination from a source track: the whole track
/// when the machines are the same machine, only the pattern-selection events (ctrl 1,
/// the arrangement) when a drum machine is fed by the other drum machine — the knob
/// automation belongs to the other kit's controllers.
fn merge_events(track: &[TrackEvent], cross: bool) -> Vec<TrackEvent> {
    if cross {
        track.iter().filter(|e| e.ctrl == 1).copied().collect()
    } else {
        track.to_vec()
    }
}

/// The default name for a merge saved as new: `{stem(current)} + {stem(other)}.rbs`.
fn merge_new_name(current: &str, other: &str) -> String {
    fn stem(name: &str) -> &str {
        name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name)
    }
    format!("{} + {}.rbs", stem(current), stem(other))
}

/// Reads and parses a source song: its file name and its song, never loaded. A
/// ReBirth 1.x song is refused: the merge needs an `.rbs`, and 1.x songs do not
/// merge yet (the Curereca's message, verbatim).
fn read_source(path: &Path) -> Result<SourceSong, String> {
    let bytes = orb_cli::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if rbs::rb1x::is_1x(&bytes) {
        return Err(
            "a mescla precisa de um .rbs; músicas do ReBirth 1.x não mesclam ainda".to_string(),
        );
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let opened = crate::session::open_bytes(&bytes, &name)?;
    let (rfxd, rkit) = (opened.source.rfxd.clone(), opened.source.rkit.clone());
    Ok(SourceSong {
        name,
        song: opened.engine,
        rfxd,
        rkit,
    })
}

/// The dedicated racks (RFXD) after a merge (the Curereca's rule, both ways): for
/// each merged owner, the source's rack replaces ours when it has one, and ours is
/// dropped when it has none. The other owners keep their racks. Only called with the
/// rack-modular feature (and in tests).
#[allow(dead_code)]
fn merged_rfxd(
    current: &Option<rbs::Rfxd>,
    per_row: &[(usize, &Option<rbs::Rfxd>)],
) -> Option<rbs::Rfxd> {
    let mut map: std::collections::BTreeMap<u8, rbs::DedicatedFx> = current
        .as_ref()
        .map(|r| r.entries.iter().map(|e| (e.owner, e.fx)).collect())
        .unwrap_or_default();
    for &(row, source) in per_row {
        let owner = row as u8;
        match source
            .as_ref()
            .and_then(|r| r.entries.iter().find(|e| e.owner == owner))
        {
            Some(entry) => {
                map.insert(owner, entry.fx);
            }
            None => {
                map.remove(&owner);
            }
        }
    }
    if map.is_empty() {
        None
    } else {
        Some(rbs::Rfxd {
            entries: map
                .into_iter()
                .map(|(owner, fx)| rbs::RfxdEntry { owner, fx })
                .collect(),
        })
    }
}

/// The merge dialog: the source songs and what of them goes into the open song.
pub struct CopyDialog {
    /// The source songs, in the order added; index 0 is the first picked.
    sources: Vec<SourceSong>,
    /// Per destination row: the source (index into `sources`, source row) or None
    /// (do not merge this machine). The default is every machine from the first
    /// source, 1:1 (D-CP-6).
    mapping: [Option<(usize, usize)>; 4],
    /// Copy the sequence too (each machine's whole track: the arrangement and the
    /// automation); on (D-CP-3).
    sequence: bool,
    /// Copy the knobs too (the source machine's live params); on. A drum machine fed
    /// by the other drum machine always keeps this song's knobs (the two kits' knobs
    /// differ), whatever this says.
    knobs: bool,
    /// Copy the tempo and shuffle too, from the first source; off (D-CP-4, now an
    /// option instead of a rule).
    tempo: bool,
    /// Bring the master FX too (delay, PCF, distortion, compressor, with their tracks
    /// and the master level and ids), from the first source; off. The Curereca's
    /// third merge item, as an option.
    master_fx: bool,
    /// Save the merge as a new song instead of in place; off. In place stays the
    /// default, with Undo.
    save_as_new: bool,
    /// The new song's file name when `save_as_new` is on; the default is
    /// `{stem(current)} + {stem(first source)}.rbs`.
    save_name: String,
}

impl CopyDialog {
    fn new(src: SourceSong, save_name: String) -> Self {
        Self {
            sources: vec![src],
            mapping: [Some((0, 0)), Some((0, 1)), Some((0, 2)), Some((0, 3))],
            sequence: true,
            knobs: true,
            tempo: false,
            master_fx: false,
            save_as_new: false,
            save_name,
        }
    }

    /// Adds another source song; the mapping does not change (it names sources by
    /// index, and sources are only appended).
    fn add_source(&mut self, src: SourceSong) {
        self.sources.push(src);
    }
}

/// What the dialog's buttons do: merge, cancel, or add another source song (the file
/// browser opens over the dialog, which stays put and comes back when it closes).
enum DialogAction {
    Merge,
    Cancel,
    AddSource,
}

impl App {
    /// File > Merge .rbs... of the song at `path`: the file is read and parsed, never
    /// loaded, and the dialog opens on it; a failure goes to the message box and
    /// leaves the song open as it was.
    pub fn copy_patterns_from(&mut self, path: &Path) {
        if self.link.is_none() {
            self.fail("There is no song to merge patterns into.");
            return;
        }
        match read_source(path) {
            Ok(src) => {
                let save_name = self.merge_default_name(&src.name);
                self.copy_dialog = Some(CopyDialog::new(src, save_name));
            }
            Err(e) => self.fail(e),
        }
    }

    /// A further source song for the open merge dialog: the file is read and parsed,
    /// never loaded, and appended to the dialog's sources; the mapping does not
    /// change. Without an open dialog it opens a fresh one on the file, as
    /// [`App::copy_patterns_from`] does.
    pub fn add_merge_source(&mut self, path: &Path) {
        match read_source(path) {
            Ok(src) => {
                if let Some(d) = self.copy_dialog.as_mut() {
                    d.add_source(src);
                } else if self.link.is_some() {
                    let save_name = self.merge_default_name(&src.name);
                    self.copy_dialog = Some(CopyDialog::new(src, save_name));
                } else {
                    self.fail("There is no song to merge patterns into.");
                }
            }
            Err(e) => self.fail(e),
        }
    }

    /// The default name for a merge saved as new (the Curereca's `merge_default_name`):
    /// `{stem(current)} + {stem(other)}.rbs`.
    fn merge_default_name(&self, other: &str) -> String {
        merge_new_name(&self.doc.name(), other)
    }

    /// The dialog's conflict preview: one line per warning, and whether the node pool
    /// holds the new sequence. The pool count is an estimate: the destination's tracks
    /// as loaded ([`crate::link::Link::loaded_tracks`]), not the engine's lists with
    /// the recording since; the engine still refuses a track the pool cannot hold,
    /// whole, and leaves the machine as it was
    /// ([`orb_engine::frame::Engine::copy_machine`]).
    fn copy_preview(&self, d: &CopyDialog) -> (Vec<String>, bool) {
        let Some(link) = &self.link else {
            return (Vec::new(), false);
        };
        let mut lines = Vec::new();
        let mut new_events = 0usize;
        // the pool, machine by machine as the engine's guard sees it: a machine's old
        // track frees its nodes before its new events are counted
        let loaded = link.loaded_tracks();
        let total: usize = loaded.iter().map(|t| t.len()).sum();
        let mut free = POOL_NODES - total;
        let mut fits = true;
        let mut cross = false;
        for dest in 0..4 {
            let Some((si, sr)) = d.mapping[dest] else {
                continue;
            };
            let src = &d.sources[si];
            let is_cross = cross_drum(sr, dest);
            cross |= is_cross;
            let lost = (0..32)
                .filter(|&p| !is_empty_pattern(dest, link.pattern(dest, p)))
                .count();
            if lost > 0 {
                lines.push(format!(
                    "{}: {lost} pattern{} of the open song will be replaced",
                    crate::menu::ROW_NAMES[dest],
                    if lost == 1 { "" } else { "s" },
                ));
            }
            if d.sequence {
                let track = &src.song.tracks[ROW_DEVICES[sr] as usize];
                let events = merge_events(track, is_cross);
                let old = loaded[ROW_DEVICES[dest] as usize].len();
                new_events += events.len();
                if events.len() + 1 > free + old {
                    fits = false;
                } else {
                    free = free + old - events.len();
                }
                let end = if self.panel.transport.looping {
                    self.panel.transport.loop_end.max(0) as u32
                } else {
                    LAST_EVENT_TICK as u32
                };
                let past = events.iter().filter(|e| e.tick > end).count();
                if past > 0 {
                    lines.push(format!(
                        "{}: {past} sequence event{} past the end will not play",
                        crate::menu::ROW_NAMES[dest],
                        if past == 1 { "" } else { "s" },
                    ));
                }
            }
        }
        if d.master_fx {
            // the master FX tracks (delay, distortion, PCF, compressor) from the
            // first source, counted against the pool like the machines' tracks
            let src = &d.sources[0];
            for dev in [
                Device::Delay,
                Device::Distortion,
                Device::Pcf,
                Device::Compressor,
            ] {
                let track = &src.song.tracks[dev as usize];
                let old = loaded[dev as usize].len();
                new_events += track.len();
                if track.len() + 1 > free + old {
                    fits = false;
                } else {
                    free = free + old - track.len();
                }
            }
        }
        if cross {
            lines.push(
                "A drum machine fed by the other drum machine keeps this song's knobs \
                 and copies only the arrangement (the knob automation belongs to the \
                 other kit)."
                    .into(),
            );
        }
        if d.sequence {
            lines.push(format!(
                "Pool: {new_events} new events, about {free} nodes free",
            ));
            if !fits {
                lines.push("Not enough room in the node pool for the sequence.".into());
            }
        }
        (lines, fits)
    }

    /// The dialog, when open: per destination machine the source file and the source
    /// machine (or "Don't merge"), the sequence, knobs and tempo options, the
    /// conflict preview, and Merge or Cancel. While the file browser is open to add
    /// another source the dialog stays put and does not draw over it.
    pub(crate) fn copy_patterns_ui(&mut self, ctx: &Context) {
        if self.browsing() {
            return;
        }
        let Some(dialog) = self.copy_dialog.as_ref() else {
            return;
        };
        let (lines, fits) = self.copy_preview(dialog);
        let can_merge = (dialog.mapping.iter().any(|m| m.is_some()) || dialog.master_fx) && fits;
        let Some(d) = self.copy_dialog.as_mut() else {
            return;
        };
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let mut action = None;
        if key(Key::Enter) && can_merge {
            action = Some(DialogAction::Merge);
        } else if key(Key::Escape) {
            action = Some(DialogAction::Cancel);
        }
        let frame = Frame::new()
            .fill(SLATE_DARK)
            .stroke(Stroke::new(1.0, SLATE_LINE))
            .inner_margin(Margin::same(12))
            .corner_radius(3.0);
        Modal::new(Id::unique("orb_merge_rbs"))
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(480.0);
                ui.label(RichText::new("Merge .rbs").color(INK).strong().size(15.0));
                ui.label(
                    RichText::new(
                        "Each machine below takes its patterns from the source file and \
                         machine it names. The rest of the song does not change.",
                    )
                    .color(INK_DIM),
                );
                ui.add_space(8.0);
                for dest in 0..4 {
                    let (mut file, mut machine) = match d.mapping[dest] {
                        Some((si, sr)) => (Some(si), sr),
                        None => (None, dest),
                    };
                    ui.horizontal(|ui| {
                        ui.label(format!("{} ←", crate::menu::ROW_NAMES[dest]));
                        ComboBox::from_id_salt(format!("merge_src_file_{dest}"))
                            .selected_text(match file {
                                Some(i) => d.sources[i].name.clone(),
                                None => "Don't merge".to_string(),
                            })
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut file, None, "Don't merge");
                                for (i, s) in d.sources.iter().enumerate() {
                                    ui.selectable_value(&mut file, Some(i), &s.name);
                                }
                            });
                        if file.is_some() {
                            ComboBox::from_id_salt(format!("merge_src_machine_{dest}"))
                                .selected_text(crate::menu::ROW_NAMES[machine])
                                .width(90.0)
                                .show_ui(ui, |ui| {
                                    for &sr in compatible_sources(dest) {
                                        ui.selectable_value(
                                            &mut machine,
                                            sr,
                                            crate::menu::ROW_NAMES[sr],
                                        );
                                    }
                                });
                        }
                    });
                    d.mapping[dest] = file.map(|si| (si, machine));
                }
                ui.add_space(4.0);
                if ui.button("Add source file...").clicked() {
                    action = Some(DialogAction::AddSource);
                }
                ui.add_space(4.0);
                ui.checkbox(
                    &mut d.sequence,
                    "Copy the sequence too (arrangement + automation)",
                );
                ui.checkbox(&mut d.knobs, "Copy the knobs too");
                ui.checkbox(
                    &mut d.tempo,
                    format!(
                        "Copy the tempo and shuffle too (from {})",
                        d.sources[0].name
                    ),
                );
                ui.checkbox(
                    &mut d.master_fx,
                    format!(
                        "Bring the master FX too (delay, PCF, distortion, compressor, \
                         from {})",
                        d.sources[0].name
                    ),
                );
                ui.checkbox(&mut d.save_as_new, "Save as a new song instead of in place");
                if d.save_as_new {
                    ui.horizontal(|ui| {
                        ui.label("New song:");
                        ui.text_edit_singleline(&mut d.save_name);
                    });
                }
                if !lines.is_empty() {
                    ui.add_space(8.0);
                    for line in &lines {
                        ui.label(RichText::new(line).color(INK_DIM));
                    }
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Cancel").clicked() {
                        action = Some(DialogAction::Cancel);
                    }
                    let merge = ui.add_enabled(can_merge, egui::Button::new("Merge"));
                    if merge.clicked() {
                        action = Some(DialogAction::Merge);
                    }
                });
            });
        match action {
            Some(DialogAction::Merge) => {
                let d = self.copy_dialog.take().unwrap();
                self.apply_copy(d);
            }
            Some(DialogAction::Cancel) => {
                self.copy_dialog = None;
            }
            Some(DialogAction::AddSource) => {
                // the dialog stays; the browser opens over it and the dialog comes
                // back when a file is picked or the browser is cancelled
                #[cfg(not(target_arch = "wasm32"))]
                self.open_browser(crate::browser::Mode::AddMergeSource);
                #[cfg(target_arch = "wasm32")]
                crate::web::pick(crate::web::Pick::AddMergeSong);
            }
            None => {}
        }
    }

    /// The dialog's Merge: one [`orb_player::Command::CopyMachine`] per mapped
    /// machine, the Undo snapshot on the first when the sequence goes too, then the
    /// mirror ([`crate::link::Link::set_machine_payload`]) and one level of Undo.
    /// The tempo and shuffle go from the first source when asked, and their former
    /// values go into the Undo.
    fn apply_copy(&mut self, d: CopyDialog) {
        // the former blocks for Undo, from the song as Save would write it; the
        // file song is kept too, for the former explicit kit (the engine song has
        // no RKIT)
        let saved = match self.song_for_save(false) {
            Ok(s) => s,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let former = match orb_engine::load::convert(&saved)
            .map_err(|e| format!("cannot load the song: {e:?}"))
        {
            Ok(f) => f,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let former_rkit = saved.rkit.clone();
        // the former dedicated racks (RFXD) for Undo, from the live racks
        #[cfg(feature = "rack-modular")]
        let former_dedicated = crate::document::rfxd_of(&self.dedicated_pairs());
        #[cfg(not(feature = "rack-modular"))]
        let former_dedicated = None;
        // the dedicated racks the merge leaves (the Curereca's RFXD rule, both
        // ways), per merged row from that row's source file; the settings box is
        // built from the panel after the racks are applied, and sent with the
        // commands so the engine hears the new racks at once
        #[cfg(feature = "rack-modular")]
        let mut rfxd_rows: Vec<(usize, &Option<rbs::Rfxd>)> = Vec::new();
        let mut snapshot = d.sequence.then(|| Box::new(Pool::new()));
        let mut commands = Vec::new();
        let mut machines = Vec::new();
        let mut payloads = Vec::new();
        let mut fx = Vec::new();
        // the names of the source files the merge used, for the status line
        let mut used: Vec<&str> = Vec::new();
        for (dest, &device) in ROW_DEVICES.iter().enumerate() {
            let Some((si, sr)) = d.mapping[dest] else {
                continue;
            };
            let src = &d.sources[si];
            if !used.contains(&src.name.as_str()) {
                used.push(&src.name);
            }
            #[cfg(feature = "rack-modular")]
            rfxd_rows.push((dest, &src.rfxd));
            let src_dev = ROW_DEVICES[sr];
            machines.push((dest, former.device_payload(device)));
            let payload = merge_payload(&src.song, sr, &former, dest, d.knobs);
            let events = d.sequence.then(|| {
                let track = &src.song.tracks[src_dev as usize];
                merge_events(track, cross_drum(sr, dest))
            });
            payloads.push((dest, payload.clone()));
            commands.push(orb_player::Command::CopyMachine {
                machine: orb_player::CopyMachine {
                    device,
                    payload: payload.into(),
                    events,
                },
                snapshot: snapshot.take(),
            });
        }
        // the master FX, from the first source, when asked: the four FX units whole
        // (with their tracks, when the sequence goes too) and the mixer's master
        // level and ids over the destination's channels
        if d.master_fx {
            let src = &d.sources[0];
            if !used.contains(&src.name.as_str()) {
                used.push(&src.name);
            }
            for dev in [
                Device::Delay,
                Device::Distortion,
                Device::Pcf,
                Device::Compressor,
            ] {
                fx.push((dev, former.device_payload(dev)));
                let events = d.sequence.then(|| src.song.tracks[dev as usize].clone());
                commands.push(orb_player::Command::CopyMachine {
                    machine: orb_player::CopyMachine {
                        device: dev,
                        payload: src.song.device_payload(dev).into(),
                        events,
                    },
                    snapshot: snapshot.take(),
                });
            }
            let mut mix = former.device_payload(Device::Mixer);
            mix[0] = src.song.mixer.master;
            mix[1] = src.song.mixer.comp_id;
            mix[2] = src.song.mixer.pcf_id;
            fx.push((Device::Mixer, former.device_payload(Device::Mixer)));
            commands.push(orb_player::Command::CopyMachine {
                machine: orb_player::CopyMachine {
                    device: Device::Mixer,
                    payload: mix.into(),
                    events: None,
                },
                snapshot: snapshot.take(),
            });
        }
        if commands.is_empty() {
            return;
        }
        // the tempo and shuffle, from the first source, when asked (D-CP-4, now an
        // option instead of a rule)
        let (tempo, shuffle) = if d.tempo {
            let g = &d.sources[0].song.globals;
            commands.push(orb_player::Command::Tempo(g.tempo));
            commands.push(orb_player::Command::Shuffle(g.shuffle));
            (Some(former.globals.tempo), Some(former.globals.shuffle))
        } else {
            (None, None)
        };
        // the explicit kit (RKIT), only when a merged drum machine's source has one:
        // the first such source wins, and the live kits are reloaded for it
        let mut new_rkit = None;
        for dest in [2, 3] {
            let Some((si, _)) = d.mapping[dest] else {
                continue;
            };
            if let Some(rkit) = &d.sources[si].rkit {
                new_rkit = Some(rkit.clone());
                break;
            }
        }
        let new_samples = new_rkit.as_ref().and_then(|rkit| {
            let mut probe = rbs::Song::empty();
            probe.rkit = Some(rkit.clone());
            let (_, samples) = self.samples_for(&probe, self.doc.kit.clone());
            samples
        });
        if let Some(rkit) = &new_rkit {
            self.doc.source.rkit = Some(rkit.clone());
        }
        // whether the merge wrote a kit, for Undo: a merged drum machine's
        // source with an explicit kit is the only case that touches it
        let rkit_changed = new_rkit.is_some();
        // the dedicated racks (RFXD), both ways, into the panel and the set
        #[cfg(feature = "rack-modular")]
        let (settings, dedicated_changed) = {
            let new_rfxd = merged_rfxd(&former_dedicated, &rfxd_rows);
            let dedicated_changed = new_rfxd != former_dedicated;
            if dedicated_changed {
                self.apply_merged_rfxd(&new_rfxd);
            }
            (self.sampler_settings(), dedicated_changed)
        };
        #[cfg(not(feature = "rack-modular"))]
        let dedicated_changed = false;
        let Some(link) = self.link.as_mut() else {
            return;
        };
        link.send(commands);
        for (dest, payload) in &payloads {
            link.set_machine_payload(*dest, payload, &mut self.panel);
        }
        for (dev, payload) in &fx {
            link.set_device_payload(*dev, payload, &mut self.panel);
        }
        if let Some(samples) = new_samples {
            link.set_mod(samples, &mut self.panel);
        }
        // the settings box, so the engine hears the merged dedicated racks at once
        #[cfg(feature = "rack-modular")]
        link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
        self.undo = Some(Undo {
            what: "Merge .rbs",
            row: usize::MAX,
            pattern: 0,
            bytes: Vec::new(),
            select: None,
            tracks: true,
            machines,
            tempo,
            shuffle,
            fx,
            rkit: former_rkit,
            rkit_changed,
            dedicated: former_dedicated,
            dedicated_changed,
        });
        self.doc.modified = true;
        self.status = Some(format!("Merged patterns from {}", used.join(", ")));
        if d.save_as_new {
            self.save_merged_as(&d.save_name);
        }
    }

    /// The dedicated racks (RFXD) a merge leaves, into the panel and the set: each
    /// rack in the new RFXD is applied to its owner's panel controls and the owner
    /// joins the set; an owner the new RFXD drops leaves the set (its panel values
    /// stay, unused). The save writes the racks from the set.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn apply_merged_rfxd(&mut self, new_rfxd: &Option<rbs::Rfxd>) {
        use crate::rack_layout::Owner;
        for row in 0..4 {
            let owner = Owner::Fixed(row);
            let entry = new_rfxd
                .as_ref()
                .and_then(|r| r.entries.iter().find(|e| e.owner == row as u8));
            match entry {
                Some(entry) => {
                    if let Some(prefix) = self.dedicated_prefix(owner) {
                        self.panel.apply_dedicated(&prefix, &entry.fx);
                    }
                    self.dedicated_fx.insert(owner);
                }
                None => {
                    self.dedicated_fx.remove(&owner);
                }
            }
        }
    }

    /// Save the merged song as a new file, under the dialog's name: the browser (or
    /// the web picker) opens with the name filled in, and the in-place merge stays
    /// as the Undo.
    fn save_merged_as(&mut self, name: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        self.open_browser_named(crate::browser::Mode::SaveSong, name);
        #[cfg(target_arch = "wasm32")]
        crate::web::pick_save(crate::web::SaveFor::Song, name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_engine::song::Song as EngineSong;
    use rbs::{Event, Song as RbsSong, Step303};

    /// An engine song from an `.rbs` song: the test songs are built in the file
    /// format, as [`crate::session::open_bytes`] builds them.
    fn engine_song(b: &RbsSong) -> EngineSong {
        orb_engine::load::convert(b).unwrap()
    }

    /// The open song: empty, so anything the merge brings is visible.
    fn open() -> EngineSong {
        engine_song(&RbsSong::empty())
    }

    /// A source song with a 303 that has notes and knobs, and an 808 with hits.
    fn source_a() -> EngineSong {
        let mut b = RbsSong::empty();
        b.tb303[0].params = [64, 3, 200, 90, 70, 60, 50, 40, 30];
        b.tb303[0].patterns[3].steps[0] = Step303 {
            note: 5,
            slide: 0,
            accent: 1,
            up: 0,
            down: 0,
            rest: 0,
            flags_hi: 0,
        };
        b.tr808.patterns[2].steps[0][0] = 1;
        b.tracks[1].events = vec![Event {
            pos: 0,
            ctrl: 1,
            value: 3,
        }];
        engine_song(&b)
    }

    /// A second source song: a 909 with hits and a different tempo.
    fn source_b() -> EngineSong {
        let mut b = RbsSong::empty();
        b.tr909.patterns[4].steps[0][0] = 1;
        b.tr909.patterns[4].steps[8][1] = 1;
        b.glob.tempo = 150_000;
        b.glob.shuffle = 40;
        engine_song(&b)
    }

    /// The patterns-only payload keeps the destination's knobs and takes the
    /// source's patterns, for the same machine and across the drum machines.
    #[test]
    fn patterns_only_payload_keeps_the_dest_knobs() {
        let src = source_a();
        let dst = open();
        // a 303 fed by a 303: the params are the open song's, the patterns the source's
        let p = payload_patterns_only(&src, Device::Tb303_1, &dst, Device::Tb303_1);
        assert_eq!(&p[..12], &dst.tb303[0].params);
        assert_eq!(
            p.len(),
            EngineSong::device_payload(&src, Device::Tb303_1).len()
        );
        // the source's pattern 3 survives in the payload, after the params block
        let pat3 = &p[12 + 3 * 98..12 + 4 * 98];
        assert_eq!(pat3[2], 5);
        // an 808 fed by a 909: the payload is 808-shaped, the patterns are the 909's
        let b = source_b();
        let p = payload_patterns_only(&b, Device::Tr909, &dst, Device::Tr808);
        assert_eq!(
            p.len(),
            EngineSong::device_payload(&dst, Device::Tr808).len()
        );
        assert_eq!(&p[..32], &dst.tr808.params);
        let pat4 = &p[32 + 4 * 194..32 + 5 * 194];
        assert_eq!(pat4[2], 1);
    }

    /// The cross-drum events are the arrangement only: the knob automation of the
    /// other kit does not cross.
    #[test]
    fn cross_drum_events_are_the_arrangement_only() {
        let track = vec![
            TrackEvent {
                tick: 0,
                ctrl: 1,
                value: 2,
            },
            TrackEvent {
                tick: 24,
                ctrl: 3,
                value: 200,
            },
            TrackEvent {
                tick: 48,
                ctrl: 1,
                value: 4,
            },
        ];
        let kept = merge_events(&track, true);
        assert_eq!(kept.len(), 2);
        assert!(kept.iter().all(|e| e.ctrl == 1));
        let whole = merge_events(&track, false);
        assert_eq!(whole.len(), 3);
    }

    /// The mapping only offers machines of the destination's kind.
    #[test]
    fn compatible_sources_are_same_kind() {
        assert_eq!(compatible_sources(0), &[0, 1]);
        assert_eq!(compatible_sources(1), &[0, 1]);
        assert_eq!(compatible_sources(2), &[2, 3]);
        assert_eq!(compatible_sources(3), &[2, 3]);
    }

    /// The dedicated racks (RFXD) follow the merged machine both ways: a merged
    /// machine takes the source's rack, and loses ours when the source has none;
    /// the unmerged machines keep theirs.
    #[test]
    fn merged_rfxd_follows_the_machine_both_ways() {
        fn fx(pcf_freq: u16) -> rbs::DedicatedFx {
            rbs::DedicatedFx {
                pcf_freq,
                ..rbs::DedicatedFx::default()
            }
        }
        let current = Some(rbs::Rfxd {
            entries: vec![
                rbs::RfxdEntry {
                    owner: 0,
                    fx: fx(100),
                },
                rbs::RfxdEntry {
                    owner: 2,
                    fx: fx(200),
                },
                rbs::RfxdEntry {
                    owner: 3,
                    fx: fx(300),
                },
            ],
        });
        let source0 = Some(rbs::Rfxd {
            entries: vec![rbs::RfxdEntry {
                owner: 0,
                fx: fx(400),
            }],
        });
        let none: Option<rbs::Rfxd> = None;
        let merged = merged_rfxd(&current, &[(0, &source0), (2, &none)]).unwrap();
        let by_owner = |o: u8| {
            merged
                .entries
                .iter()
                .find(|e| e.owner == o)
                .map(|e| e.fx.pcf_freq)
        };
        assert_eq!(by_owner(0), Some(400));
        assert_eq!(by_owner(2), None);
        assert_eq!(by_owner(3), Some(300));
    }

    /// The dedicated racks go away entirely when the merge drops the last one.
    #[test]
    fn merged_rfxd_empty_when_nothing_left() {
        let current = Some(rbs::Rfxd {
            entries: vec![rbs::RfxdEntry {
                owner: 0,
                fx: rbs::DedicatedFx::default(),
            }],
        });
        let none: Option<rbs::Rfxd> = None;
        assert_eq!(merged_rfxd(&current, &[(0, &none)]), None);
        assert_eq!(merged_rfxd(&None, &[(0, &none)]), None);
    }

    /// The master FX payloads are the source's whole FX blocks, and the mixer patch
    /// is the destination's channels with the source's master level and ids.
    #[test]
    fn master_fx_payloads_and_mixer_patch() {
        let mut b = RbsSong::empty();
        b.mixer.master = 200;
        b.mixer.comp_id = 3;
        b.mixer.pcf_id = 2;
        let src = engine_song(&b);
        let mut d = RbsSong::empty();
        d.mixer.channels[0].level = 100;
        d.mixer.channels[0].enabled = 1;
        let dst = engine_song(&d);
        for dev in [
            Device::Delay,
            Device::Distortion,
            Device::Pcf,
            Device::Compressor,
        ] {
            let p = EngineSong::device_payload(&src, dev);
            assert_eq!(p.len(), dev.data_len());
        }
        let mut mix = EngineSong::device_payload(&dst, Device::Mixer);
        assert_eq!(mix.len(), Device::Mixer.data_len());
        mix[0] = src.mixer.master;
        mix[1] = src.mixer.comp_id;
        mix[2] = src.mixer.pcf_id;
        assert_eq!(&mix[..3], &[200, 3, 2]);
        assert_eq!(mix[5], 1);
        assert_eq!(mix[6], 100);
    }

    /// A ReBirth 1.x source is refused with the Curereca's message.
    #[test]
    fn read_source_refuses_a_1x_song() {
        let path = std::env::temp_dir().join("orb_merge_1x_test.mid");
        std::fs::write(&path, b"MThd\x00\x00\x00\x06").unwrap();
        let err = match read_source(&path) {
            Ok(_) => panic!("a 1.x song should be refused"),
            Err(e) => e,
        };
        assert_eq!(
            err, "a mescla precisa de um .rbs; músicas do ReBirth 1.x não mesclam ainda",
            "unexpected refusal: {err}"
        );
        let _ = std::fs::remove_file(&path);
    }

    /// The save-as-new default name is `{stem(current)} + {stem(other)}.rbs`.
    #[test]
    fn merge_new_name_is_current_plus_other() {
        assert_eq!(merge_new_name("A.rbs", "B.rbs"), "A + B.rbs");
        assert_eq!(
            merge_new_name("My Song.rbse", "Other"),
            "My Song + Other.rbs"
        );
    }
}
