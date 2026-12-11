//! Help > Tutorial Ableton (Enviar notas), and File > Tutorial: enviar notas no Ableton
//! (Elton, 2026-12-11): the click-by-click guide to recording the plugin's notes in
//! Ableton with "Enviar notas p/ faixa", in a scrollable window of the plugin's editor
//! (the standalone app has no such item, as it sends no notes to a DAW track).
//!
//! The text is `docs/tutorial_ableton.md`, embedded and drawn with the same Markdown
//! subset as Help > Plugin Usage ([`crate::plugin_usage::parse`]): the page and the
//! file cannot differ, because the page is the file. It works offline and needs no
//! external file or network.

use egui::{self, Context, Key, Modifiers};

use crate::app::App;
use crate::plugin_usage::{draw, parse};

/// The page, `docs/tutorial_ableton.md`.
pub const TEXT: &str = include_str!("../../../docs/tutorial_ableton.md");

/// The id of the window of an open (`App::ableton_tutorial_serial`).
pub fn window_id(serial: u32) -> egui::Id {
    egui::Id::unique(("orb_ableton_tutorial_window", serial))
}

impl App {
    /// Help > Tutorial Ableton (Enviar notas), File > Tutorial: enviar notas no Ableton.
    pub fn show_ableton_tutorial(&mut self) {
        if !self.ableton_tutorial_open {
            // a new id: no stored place, so the window opens at its default, the center
            self.ableton_tutorial_serial += 1;
        } else {
            self.raise_window(self.ableton_tutorial_id());
        }
        self.ableton_tutorial_open = true;
    }

    /// The id of the window now (for tests, to look its place up).
    pub fn ableton_tutorial_id(&self) -> egui::Id {
        window_id(self.ableton_tutorial_serial)
    }

    /// Whether the window is open.
    pub fn ableton_tutorial_is_open(&self) -> bool {
        self.ableton_tutorial_open
    }

    /// Draws the window when it is open. The close button closes it, and Escape, as the
    /// other windows (the plugin's window passes keys to the host, so the mouse is the
    /// way).
    pub fn ableton_tutorial_ui(&mut self, ctx: &Context) {
        if !self.ableton_tutorial_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ableton_tutorial_open = false;
            return;
        }
        let mut open = true;
        let screen = ctx.content_rect();
        let size = egui::vec2(
            (screen.width() - 24.0).clamp(200.0, 580.0),
            (screen.height() - 40.0).clamp(150.0, 520.0),
        );
        let blocks = ctx.memory_mut(|m| {
            m.data
                .get_temp_mut_or_insert_with(
                    egui::Id::unique("orb_ableton_tutorial_blocks"),
                    || std::sync::Arc::new(parse(TEXT)),
                )
                .clone()
        });
        // centered the way Help > Plugin Usage is: pivot, default place, an id per open
        egui::Window::new("Tutorial Ableton — Enviar notas p/ faixa")
            .id(self.ableton_tutorial_id())
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .default_size(size)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| draw(ui, &blocks));
            });
        if !open {
            self.ableton_tutorial_open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_usage::{Block, numbered, plain};

    /// The text of the page.
    fn all_text() -> String {
        let mut s = String::new();
        for b in parse(TEXT) {
            match b {
                Block::Heading(_, t) | Block::Para(t) => s += &plain(&t),
                Block::List(_, v) => v.iter().for_each(|t| s += &plain(t)),
                Block::Table(h, r) => {
                    h.iter().for_each(|t| s += &plain(t));
                    r.iter().flatten().for_each(|t| s += &plain(t));
                }
                Block::Logo => {}
            }
            s.push('\n');
        }
        s
    }

    /// The page is the file: every word of the file's text lines is on the page, and the
    /// file uses only the drawn Markdown subset (no blockquote or link markup left as
    /// literal text, one table: the channels).
    #[test]
    fn the_page_shows_the_whole_file() {
        let blocks = parse(TEXT);
        assert!(blocks.len() >= 30, "{} blocks", blocks.len());
        let shown = all_text();
        for line in TEXT.lines() {
            if line.trim_start().starts_with('|') {
                continue;
            }
            assert!(
                !line.starts_with('>') && !line.contains("]("),
                "markup the page does not draw, in {line:?}"
            );
            let body = line.trim_start_matches('#').trim();
            let body = body
                .strip_prefix("- ")
                .or_else(|| numbered(body))
                .unwrap_or(body);
            for w in plain(body).split_whitespace() {
                assert!(shown.contains(w), "{w:?} of {line:?} is not on the page");
            }
        }
        assert!(!blocks.iter().any(|b| matches!(b, Block::Logo)));
        let tables = blocks.iter().filter(|b| matches!(b, Block::Table(..)));
        assert_eq!(tables.count(), 1, "the channels table");
    }

    /// Every list item of the file starts its own line, and the page has exactly one
    /// item per such line (a wrapped item would split into a stray paragraph).
    #[test]
    fn every_list_item_is_a_line_of_its_own() {
        let items = TEXT
            .lines()
            .filter(|l| l.starts_with("- ") || numbered(l).is_some())
            .count();
        let drawn: usize = parse(TEXT)
            .iter()
            .map(|b| {
                if let Block::List(_, v) = b {
                    v.len()
                } else {
                    0
                }
            })
            .sum();
        assert!(items > 30, "{items} items");
        assert_eq!(drawn, items);
    }

    /// The page covers what the tutorial must not get wrong (Elton's order of
    /// 2026-12-11): VST3 not AU, the status line and its messages, Note Output not
    /// Post FX, one single per track, the channels, 707/sampler silent, notes only
    /// live and CC automation in the exported file.
    #[test]
    fn the_page_covers_its_subjects() {
        let shown = all_text();
        for s in [
            "VST3",
            "AU não manda MIDI",
            "Note Output",
            "Post FX",
            "um plugin de uma máquina só por faixa",
            "linha de status",
            "Enviar notas ligado (N notas preparadas) — dê Play no Ableton",
            "o Play do painel não envia",
            "sem música .rbs carregada",
            "Enviando notas p/ faixa (N notas preparadas)",
            "o host descartou K eventos",
            "707",
            "Sampler",
            "só notas, sem automação",
            "Converter para MIDI...",
            "canal 16",
        ] {
            assert!(shown.contains(s), "{s:?} missing from the page");
        }
        // the pre-fix manual's stale claims are gone: the button exists and the
        // singles send
        for gone in ["ainda não tem esse botão", "sendo implementado"] {
            assert!(!shown.contains(gone), "{gone:?} on the page");
        }
    }

    /// The README links the page.
    #[test]
    fn the_readme_links_the_page() {
        let readme = include_str!("../../../README.md");
        assert!(readme.contains("docs/tutorial_ableton.md"));
    }
}
