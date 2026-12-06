//! File > Copy Patterns from Another Song...: the patterns of one song into the open one
//! (the user's approval of 2026-12-06, Decides D-CP-1..6): the source song is parsed, never
//! loaded ([`crate::session::open_bytes`]), and each chosen machine's data block (patterns +
//! params, as song msg 41) and, with the sequence on, its whole track go to the open song
//! ([`orb_player::Command::CopyMachine`], [`orb_engine::frame::Engine::copy_machine`]).
//! The destination song's other machines, mixer, FX, tempo, shuffle and loop do not change,
//! and nothing is saved alone. Undo is one level ([`crate::menu::Undo`]): the engine swaps
//! its kept track lists back, and the machines' former blocks go back as `DeviceData`.

use std::path::Path;

use egui::{Align, Context, Frame, Id, Key, Layout, Margin, Modal, Modifiers, RichText, Stroke};
use orb_engine::seq::{LAST_EVENT_TICK, POOL_NODES, Pool};
use orb_engine::song::Song;

use crate::app::App;
use crate::link::{ROW_DEVICES, is_empty_pattern};
use crate::menu::Undo;
use crate::palette::{INK, INK_DIM, SLATE_DARK, SLATE_LINE};

/// The destination row of source row `r`: the 303s swap when `swap` is on (D-CP-6).
fn dest_row(r: usize, swap: bool) -> usize {
    match (r, swap) {
        (0, true) => 1,
        (1, true) => 0,
        _ => r,
    }
}

/// The copy dialog: the source song and what of it goes into the open song.
pub struct CopyDialog {
    /// The source song's file name, for the title.
    name: String,
    /// The source song, converted (its patterns, tracks and params).
    song: Song,
    /// One checkbox per machine, in row order; all on.
    machines: [bool; 4],
    /// Copy the sequence (each machine's whole track: the arrangement and the automation)
    /// too; on (D-CP-3).
    sequence: bool,
    /// Swap the two 303s (D-CP-6).
    swap_303: bool,
}

impl CopyDialog {
    fn new(name: String, song: Song) -> Self {
        Self {
            name,
            song,
            machines: [true; 4],
            sequence: true,
            swap_303: false,
        }
    }
}

impl App {
    /// File > Copy Patterns from Another Song... of the song at `path`: the file is read and
    /// parsed, never loaded, and the dialog opens on it; a failure goes to the message box
    /// and leaves the song open as it was.
    pub fn copy_patterns_from(&mut self, path: &Path) {
        if self.link.is_none() {
            self.fail("There is no song to copy patterns into.");
            return;
        }
        let bytes = match orb_cli::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.fail(format!("{}: {e}", path.display()));
                return;
            }
        };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        match crate::session::open_bytes(&bytes, &name) {
            Ok(opened) => self.copy_dialog = Some(CopyDialog::new(name, opened.engine)),
            Err(e) => self.fail(e),
        }
    }

    /// The dialog's conflict preview: one line per warning, and whether the node pool holds
    /// the new sequence. The pool count is an estimate: the destination's tracks as loaded
    /// ([`crate::link::Link::loaded_tracks`]), not the engine's lists with the recording
    /// since; the engine still refuses a track the pool cannot hold, whole, and leaves the
    /// machine as it was ([`orb_engine::frame::Engine::copy_machine`]).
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
        for r in 0..4 {
            if !d.machines[r] {
                continue;
            }
            let dest = dest_row(r, d.swap_303);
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
                let track = ROW_DEVICES[r] as usize;
                let events = &d.song.tracks[track];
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

    /// The dialog, when open: the machines, the sequence and the 303 mapping, the conflict
    /// preview, and Copy or Cancel.
    pub(crate) fn copy_patterns_ui(&mut self, ctx: &Context) {
        let Some(dialog) = self.copy_dialog.as_ref() else {
            return;
        };
        let (lines, fits) = self.copy_preview(dialog);
        let can_copy = dialog.machines.contains(&true) && fits;
        let Some(d) = self.copy_dialog.as_mut() else {
            return;
        };
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let mut action = None;
        if key(Key::Enter) && can_copy {
            action = Some(true);
        } else if key(Key::Escape) {
            action = Some(false);
        }
        let frame = Frame::new()
            .fill(SLATE_DARK)
            .stroke(Stroke::new(1.0, SLATE_LINE))
            .inner_margin(Margin::same(12))
            .corner_radius(3.0);
        Modal::new(Id::unique("orb_copy_patterns"))
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.label(
                    RichText::new(format!("Copy Patterns from {}", d.name))
                        .color(INK)
                        .strong()
                        .size(15.0),
                );
                ui.label(
                    RichText::new(
                        "Replaces the patterns of the machines below in the open song. \
                     The rest of the song does not change.",
                    )
                    .color(INK_DIM),
                );
                ui.add_space(8.0);
                for r in 0..4 {
                    let dest = dest_row(r, d.swap_303);
                    let label = if r < 2 && d.swap_303 {
                        format!(
                            "{} patterns (to {})",
                            crate::menu::ROW_NAMES[r],
                            crate::menu::ROW_NAMES[dest]
                        )
                    } else {
                        format!("{} patterns", crate::menu::ROW_NAMES[r])
                    };
                    ui.checkbox(&mut d.machines[r], label);
                }
                ui.add_space(4.0);
                ui.checkbox(
                    &mut d.sequence,
                    "Copy the sequence too (arrangement + automation)",
                );
                ui.checkbox(&mut d.swap_303, "Swap the two 303s");
                if !lines.is_empty() {
                    ui.add_space(8.0);
                    for line in &lines {
                        ui.label(RichText::new(line).color(INK_DIM));
                    }
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Cancel").clicked() {
                        action = Some(false);
                    }
                    let copy = ui.add_enabled(can_copy, egui::Button::new("Copy"));
                    if copy.clicked() {
                        action = Some(true);
                    }
                });
            });
        if let Some(copy) = action {
            let d = self.copy_dialog.take().unwrap();
            if copy {
                self.apply_copy(d);
            }
        }
    }

    /// The dialog's Copy: one [`orb_player::Command::CopyMachine`] per chosen machine, the
    /// Undo snapshot on the first when the sequence goes too, then the mirror
    /// ([`crate::link::Link::set_machine_payload`]) and one level of Undo.
    fn apply_copy(&mut self, d: CopyDialog) {
        // the former blocks for Undo, from the song as Save would write it
        let former = match self.song_for_save(false).and_then(|s| {
            orb_engine::load::convert(&s).map_err(|e| format!("cannot load the song: {e:?}"))
        }) {
            Ok(f) => f,
            Err(e) => {
                self.fail(e);
                return;
            }
        };
        let Some(link) = self.link.as_mut() else {
            return;
        };
        let mut snapshot = d.sequence.then(|| Box::new(Pool::new()));
        let mut commands = Vec::new();
        let mut machines = Vec::new();
        for r in 0..4 {
            if !d.machines[r] {
                continue;
            }
            let dest = dest_row(r, d.swap_303);
            let device = ROW_DEVICES[dest];
            machines.push((dest, former.device_payload(device)));
            commands.push(orb_player::Command::CopyMachine {
                machine: orb_player::CopyMachine {
                    device,
                    payload: d.song.device_payload(ROW_DEVICES[r]).into(),
                    events: d
                        .sequence
                        .then(|| d.song.tracks[ROW_DEVICES[r] as usize].clone()),
                },
                snapshot: snapshot.take(),
            });
        }
        if commands.is_empty() {
            return;
        }
        link.send(commands);
        for r in 0..4 {
            if !d.machines[r] {
                continue;
            }
            let dest = dest_row(r, d.swap_303);
            link.set_machine_payload(
                dest,
                &d.song.device_payload(ROW_DEVICES[r]),
                &mut self.panel,
            );
        }
        self.undo = Some(Undo {
            what: "Copy Patterns",
            row: usize::MAX,
            pattern: 0,
            bytes: Vec::new(),
            select: None,
            tracks: true,
            machines,
        });
        self.doc.modified = true;
        self.status = Some(format!("Copied patterns from {}", d.name));
    }
}
