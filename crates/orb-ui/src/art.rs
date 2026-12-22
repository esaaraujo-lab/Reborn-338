//! The panel's SVG parts (`assets/ui`), embedded by `build.rs`, and the knob designs.

include!(concat!(env!("OUT_DIR"), "/parts_gen.rs"));

/// A part: its URI for egui's loaders, its SVG bytes and its bleed: how far, in panel pixels,
/// the art reaches beyond its control's rectangle on every side (shadows, halos, glows;
/// task-179). The SVG's canvas is the rectangle grown by the bleed.
#[derive(Clone, Copy)]
pub struct Part {
    pub name: &'static str,
    pub uri: &'static str,
    pub svg: &'static [u8],
    pub bleed: f32,
    /// The control's rectangle (panel pixels) the part is drawn for.
    pub w: f32,
    pub h: f32,
}

impl Part {
    fn from_row(row: &PartRow) -> Self {
        let &(name, uri, svg, bleed, w, h) = row;
        Self {
            name,
            uri,
            svg,
            bleed,
            w,
            h,
        }
    }
}

/// The part called `name` of the embedded set (`PARTS` is sorted by name).
pub fn part(name: &str) -> Option<Part> {
    let i = PARTS.binary_search_by(|p| p.0.cmp(name)).ok()?;
    Some(Part::from_row(&PARTS[i]))
}

/// A part set: the SVG parts one SVG skin draws with (docs/ui_spec.md section 22). The modern
/// skin's is the embedded `assets/ui` ([`PartSet::embedded`]); another set is made at run time
/// from SVG files ([`PartSet::from_svgs`]).
pub struct PartSet {
    /// Sorted by name.
    parts: Vec<Part>,
}

impl PartSet {
    /// The embedded parts of `assets/ui`.
    pub fn embedded() -> &'static std::sync::Arc<PartSet> {
        static SET: std::sync::OnceLock<std::sync::Arc<PartSet>> = std::sync::OnceLock::new();
        SET.get_or_init(|| {
            std::sync::Arc::new(PartSet {
                parts: PARTS.iter().map(Part::from_row).collect(),
            })
        })
    }

    /// The embedded parts of `assets/ui-classic` (the classic skin's set).
    pub fn classic() -> &'static std::sync::Arc<PartSet> {
        static SET: std::sync::OnceLock<std::sync::Arc<PartSet>> = std::sync::OnceLock::new();
        SET.get_or_init(|| {
            std::sync::Arc::new(PartSet {
                parts: PARTS_CLASSIC.iter().map(Part::from_row).collect(),
            })
        })
    }

    /// Danubio's Modern variant parts (`assets/ui-deenbee-modern`,
    /// deenbee/OpenRB-F38, GPL-3.0; no logo/app_icon — Reborn's stay).
    pub fn deenbee_modern() -> &'static std::sync::Arc<PartSet> {
        static SET: std::sync::OnceLock<std::sync::Arc<PartSet>> = std::sync::OnceLock::new();
        SET.get_or_init(|| {
            std::sync::Arc::new(PartSet {
                parts: PARTS_DEENBEE_MODERN.iter().map(Part::from_row).collect(),
            })
        })
    }

    /// This set with `pairs` (target, source) laid over it: target
    /// draws source's art under target's name and own URIs (`set`).
    /// The deenbee variants' name mapping (wood tile -> cheeks,
    /// one mixer/pattern plate -> the four rows, wood variants).
    pub fn aliased(&self, set: &str, pairs: &[(&str, &str)]) -> PartSet {
        let mut parts: Vec<Part> = self
            .parts
            .iter()
            .copied()
            .filter(|p| !pairs.iter().any(|(target, _)| *target == p.name))
            .collect();
        for (target, source) in pairs {
            if let Some(src) = self.part(source) {
                parts.push(Part {
                    name: Box::leak(target.to_string().into_boxed_str()),
                    uri: Box::leak(format!("bytes://orb-ui-{set}/{target}.svg").into_boxed_str()),
                    ..src
                });
            }
        }
        parts.sort_by(|a, b| a.name.cmp(b.name));
        PartSet { parts }
    }

    /// A set of the SVG files `files` (part name, SVG bytes) named `set` (for the parts'
    /// URIs). Each part's rectangle and bleed are read from its `viewBox`
    /// (`-b -b w+2b h+2b`, assets/ui/README.md), as `build.rs` reads the embedded ones. The
    /// names and bytes live as long as the process (the part textures are keyed by them, as
    /// the embedded parts' are): a set is made once per skin.
    pub fn from_svgs(set: &str, files: Vec<(String, Vec<u8>)>) -> Result<PartSet, String> {
        let mut parts = Vec::with_capacity(files.len());
        for (name, svg) in files {
            let text = std::str::from_utf8(&svg).map_err(|_| format!("{name}: not UTF-8"))?;
            let vb: Vec<f32> = text
                .split("viewBox=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .ok_or_else(|| format!("{name}: no viewBox"))?
                .split([' ', ','])
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<f32>())
                .collect::<Result<_, _>>()
                .map_err(|_| format!("{name}: a malformed viewBox"))?;
            if vb.len() != 4 {
                return Err(format!("{name}: a viewBox of {} numbers", vb.len()));
            }
            let b = -vb[0];
            let uri = format!("bytes://orb-ui-{set}/{name}.svg");
            parts.push(Part {
                name: Box::leak(name.into_boxed_str()),
                uri: Box::leak(uri.into_boxed_str()),
                svg: Box::leak(svg.into_boxed_slice()),
                bleed: b,
                w: vb[2] - 2.0 * b,
                h: vb[3] - 2.0 * b,
            });
        }
        parts.sort_by(|a, b| a.name.cmp(b.name));
        Ok(PartSet { parts })
    }

    /// This set with `over`'s parts laid over it: a part `over` names
    /// replaces this set's part of the same name, the rest stay. A
    /// fork's theme is a base set plus the fork's differing parts (its
    /// own URIs, so no texture collides with the base's), not a second
    /// copy of the whole set; the table that names the parts is the
    /// theme's own (`skin::svg`).
    pub fn overlay(&self, over: &PartSet) -> PartSet {
        let mut parts: Vec<Part> = self
            .parts
            .iter()
            .copied()
            .filter(|p| over.part(p.name).is_none())
            .collect();
        parts.extend(over.parts.iter().copied());
        parts.sort_by(|a, b| a.name.cmp(b.name));
        PartSet { parts }
    }

    /// This set with parts recolored by `map` (name, rgb) -> rgb:
    /// `only` names the parts, or `None` recolors every plate
    /// part (`bg_`/`logo_`/`fg_`/`wood_`: Grafite and Creme premium
    /// over the whole Modern rack, Elton 15/12/2026). Every other part
    /// keeps its art byte for byte; saturated accents are the
    /// map's to keep. Own URIs (`set`), leaked like `from_svgs`:
    /// made once per theme.
    pub fn recolored(
        &self,
        set: &str,
        only: Option<&[&str]>,
        map: impl Fn(&str, [u8; 3]) -> [u8; 3],
    ) -> PartSet {
        let parts = self
            .parts
            .iter()
            .map(|part| {
                let plate = part.name.starts_with("bg_")
                    || part.name.starts_with("logo_")
                    || part.name.starts_with("fg_")
                    || part.name.starts_with("wood_");
                if !only.map_or(plate, |only| {
                    only.iter().any(|prefix| part.name.starts_with(prefix))
                }) {
                    return *part;
                }
                let text = String::from_utf8_lossy(part.svg);
                let mut out = String::with_capacity(text.len());
                let bytes = text.as_bytes();
                let mut i = 0;
                while i < bytes.len() {
                    if bytes[i] == b'#'
                        && i + 7 <= bytes.len()
                        && bytes[i + 1..i + 7].iter().all(|b| b.is_ascii_hexdigit())
                    {
                        let hex = &text[i + 1..i + 7];
                        let rgb = [
                            u8::from_str_radix(&hex[0..2], 16).unwrap_or(0),
                            u8::from_str_radix(&hex[2..4], 16).unwrap_or(0),
                            u8::from_str_radix(&hex[4..6], 16).unwrap_or(0),
                        ];
                        let [r, g, b] = map(part.name, rgb);
                        out.push_str(&format!("#{r:02x}{g:02x}{b:02x}"));
                        i += 7;
                    } else {
                        out.push(bytes[i] as char);
                        i += 1;
                    }
                }
                Part {
                    name: part.name,
                    uri: Box::leak(
                        format!("bytes://orb-ui-{set}/{}.svg", part.name).into_boxed_str(),
                    ),
                    svg: Box::leak(out.into_bytes().into_boxed_slice()),
                    bleed: part.bleed,
                    w: part.w,
                    h: part.h,
                }
            })
            .collect();
        PartSet { parts }
    }

    /// A copy of this set (same parts and URIs).
    pub fn clone_parts(&self) -> PartSet {
        PartSet {
            parts: self.parts.clone(),
        }
    }

    /// Every part of the set, sorted by name.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The part called `name`.
    pub fn part(&self, name: &str) -> Option<Part> {
        let i = self.parts.binary_search_by(|p| p.name.cmp(name)).ok()?;
        Some(self.parts[i])
    }

    /// Every part, by name.
    pub fn all(&self) -> impl Iterator<Item = Part> + '_ {
        self.parts.iter().copied()
    }
}

/// The part names asked for that no art has, in this process.
static MISSING: std::sync::Mutex<std::collections::BTreeSet<String>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Records that the part `name` is missing; true the first time it is.
pub fn report_missing(name: &str) -> bool {
    let mut m = MISSING.lock().unwrap_or_else(|e| e.into_inner());
    m.insert(name.to_owned())
}

/// The part names drawn as nothing because no art has them, in this process (task-156).
pub fn missing() -> Vec<String> {
    let m = MISSING.lock().unwrap_or_else(|e| e.into_inner());
    m.iter().cloned().collect()
}

/// Every part.
pub fn all() -> impl Iterator<Item = Part> {
    PARTS.iter().map(Part::from_row)
}

/// A knob design: the layers are `<name>_body` (static) and `<name>_pointer`, rotated about
/// `(cx, cy)` (assets/ui/README.md). The knobs have no value arc since task-179.
pub struct KnobDesign {
    pub name: &'static str,
    pub w: f32,
    pub h: f32,
    pub cx: f32,
    pub cy: f32,
}

pub const KNOBS: [KnobDesign; 19] = [
    KnobDesign {
        // the ORB-338X 303's knob (27 px, a light cap on a dark rim, the pointer
        // black): ported from the ORB clone, not the mockup's black machined knob
        name: "knob_303",
        w: 27.0,
        h: 27.0,
        cx: 13.5,
        cy: 13.5,
    },
    KnobDesign {
        name: "knob_808_red",
        w: 13.0,
        h: 13.0,
        cx: 6.5,
        cy: 6.5,
    },
    KnobDesign {
        name: "knob_808_white",
        w: 13.0,
        h: 13.0,
        cx: 6.5,
        cy: 6.5,
    },
    KnobDesign {
        name: "knob_909",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_gray",
        w: 18.0,
        h: 19.0,
        cx: 9.0,
        cy: 9.5,
    },
    // The 3-M4T1C row's own FX plates' knob: the community 909 skin's sprite, its state
    // in the frames `knob_909s_0..64` (svg.rs paints the frame, no pointer turn).
    KnobDesign {
        name: "knob_909s",
        w: 19.0,
        h: 19.0,
        cx: 9.5,
        cy: 9.5,
    },
    // The ORB-338X 303's LFO knobs (12 px) and the mixer's PAN (22 px) and small
    // effect/EQ knobs (14 px): the clone's port, same sizes as the art generator.
    KnobDesign {
        name: "knob_lfo",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_22",
        w: 22.0,
        h: 22.0,
        cx: 11.0,
        cy: 11.0,
    },
    KnobDesign {
        name: "knob_small",
        w: 14.0,
        h: 14.0,
        cx: 7.0,
        cy: 7.0,
    },
    // The RBR 707's knobs (12 px): the 909's dark body, the pointer in the lane's
    // color (the neutral one white); the same order as the art generator's.
    KnobDesign {
        name: "knob_707",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_707o",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_707y",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_707g",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_707b",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    // The RBR 909's knobs (12 px): the 909's dark body, the pointer in the lane's
    // color (the neutral one white); the same order as the art generator's.
    KnobDesign {
        name: "knob_909w",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_909o",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_909y",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_909g",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
    KnobDesign {
        name: "knob_909b",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
    },
];

/// The design of a knob control, by its layout part name.
pub fn knob_design(part: &str) -> &'static KnobDesign {
    KNOBS
        .iter()
        .find(|k| k.name == part)
        .unwrap_or_else(|| panic!("no knob design {part}"))
}

/// The canonical app icon bytes: the phoenix, dark full-bleed, no white
/// border (`assets/app-icon.png`, generated by `tools/app_icons.py`). The
/// window icon and the About box draw this one file, like every other
/// surface (macOS `.icns`, Windows `.ico`, Linux, web, Android launcher).
const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/app-icon.png");

fn app_icon_rgba(size: u32) -> image::RgbaImage {
    image::load_from_memory(APP_ICON_PNG)
        .expect("app-icon.png decodes")
        .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
        .to_rgba8()
}

/// The window's icon: the canonical phoenix at `size` x `size` pixels.
pub fn app_icon(size: u32) -> egui::IconData {
    egui::IconData {
        rgba: app_icon_rgba(size).into_raw(),
        width: size,
        height: size,
    }
}

/// Paints the canonical phoenix into `rect` (the About box), faded by
/// `alpha`. The texture is uploaded once and cached in the context.
pub fn paint_app_icon(ui: &egui::Ui, rect: egui::Rect, alpha: f32) {
    let id = egui::Id::unique("reborn app icon texture");
    let handle = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id));
    let handle = match handle {
        Some(h) => h,
        None => {
            let img = app_icon_rgba(256);
            let color = egui::ColorImage::from_rgba_unmultiplied([256, 256], img.as_raw());
            let h = ui
                .ctx()
                .load_texture("reborn-app-icon", color, egui::TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(id, h.clone()));
            h
        }
    };
    let tint = egui::Color32::WHITE.gamma_multiply(alpha);
    ui.painter().image(
        handle.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        tint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knob_designs_match_the_art_generator() {
        assert_eq!(KNOBS.len(), orb_ui_art::parts::KNOBS.len());
        for (a, b) in KNOBS.iter().zip(orb_ui_art::parts::KNOBS.iter()) {
            assert_eq!(a.name, b.name);
            assert_eq!((a.w, a.h, a.cx, a.cy), (b.w, b.h, b.cx, b.cy));
            // the pointer turns about the canvas's center: the art centers the knob
            assert_eq!((a.cx * 2.0, a.cy * 2.0), (a.w, a.h), "{}", a.name);
        }
    }

    #[test]
    fn all_generated_parts_are_embedded_and_sorted() {
        let generated = orb_ui_art::parts::all_parts();
        assert_eq!(PARTS.len(), generated.len());
        assert!(PARTS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(part("btn_play_lit").is_some());
        assert!(part("panel").is_none());
        assert!(part("nope").is_none());
        // the bleed read from each file is the generator's
        for g in generated {
            let p = part(&g.name).unwrap();
            assert_eq!(p.bleed, g.bleed, "{}", g.name);
            assert!(
                (p.w - g.w).abs() < 1e-4 && (p.h - g.h).abs() < 1e-4,
                "{}",
                g.name
            );
        }
    }

    /// An overlay replaces the parts it names and keeps the rest: a
    /// fork theme's set over a base set.
    #[test]
    fn an_overlay_replaces_only_the_parts_it_names() {
        let over = PartSet::from_svgs(
            "fork-test",
            vec![(
                "bg_tb303".to_string(),
                br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 366 115"></svg>"#.to_vec(),
            )],
        )
        .unwrap();
        let set = PartSet::embedded().overlay(&over);
        let replaced = set.part("bg_tb303").unwrap();
        assert_eq!(replaced.uri, "bytes://orb-ui-fork-test/bg_tb303.svg");
        assert_eq!((replaced.w, replaced.h), (366.0, 115.0));
        // a part the overlay does not name is the base's own
        assert_eq!(
            set.part("bg_tb303_303").unwrap().uri,
            PartSet::embedded().part("bg_tb303_303").unwrap().uri
        );
        assert_eq!(set.all().count(), PartSet::embedded().all().count());
    }

    /// The classic set is `assets/ui-classic`: every file there (but the
    /// composed `panel.svg`) is embedded, sorted, and under its own URIs, so no texture
    /// collides with the modern set's.
    #[test]
    fn the_classic_parts_are_embedded_and_sorted() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui-classic");
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| {
                let name = e.unwrap().file_name().into_string().unwrap();
                let stem = name.strip_suffix(".svg")?;
                (stem != "panel").then(|| stem.to_string())
            })
            .collect();
        files.sort();
        let embedded: Vec<&str> = PARTS_CLASSIC.iter().map(|p| p.0).collect();
        assert_eq!(embedded, files);
        assert!(PARTS_CLASSIC.windows(2).all(|w| w[0].0 < w[1].0));
        for p in PARTS_CLASSIC {
            assert!(p.1.starts_with("bytes://orb-ui-classic/"), "{}", p.0);
            assert!(!PARTS.iter().any(|m| m.1 == p.1), "{}", p.0);
        }
    }
}
