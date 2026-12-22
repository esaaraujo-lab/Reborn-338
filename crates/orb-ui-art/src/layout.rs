//! Where every control sits, and the composition of the full panel from the parts. The list is
//! written to `layout.tsv` and drawn into `panel.svg`. The sections and the controls' places
//! are the original's (docs/ui_spec.md sections 3 to 9) as the redesign of task-179 draws them
//! (the approved mockup; docs/ui_spec.md section 19 lists where it leaves the spec's tables).
//! A control's rectangle is its hit area; its part may draw beyond it (`Part::bleed`).

use std::collections::HashMap;

use crate::parts::{
    BANK_Y, CLEAR_Y_303, FG_PCF, FG_TR808, FLIP_X_909, GR_COLORS, KEY_ROWS_303, KEY_X, KEY_Y,
    KEYCAP, KNOB_SWEEP, KNOBS, KNOBS_909, LEGEND_808, LFO_KNOB_CY_303, LFO_MODE_W, LFO_MODE_Y_303,
    LOGO_X, LOGO_Y, NAMES_808, NAMES_909, ORB_BLACK_303, ORB_FLAGS_303, ORB_KEY_X_303,
    ORB_KNOB_X_303, ORB_LEFT_X_303, ORB_LFO_DX_303, ORB_RNDM_X_303, ORB_STEP_LED_PITCH_303,
    ORB_STEP_LED_X_303, ORB_SUB_X_303, ORB_WAVE_X_303, PILL_W_303, PITCH_LED_Y_303, PITCH_Y_303,
    SEAM, STEP_LED_Y_303, UPPER_808, UPPER_CHIP_808, WAVE_Y_303, WHITE_303, chip_909, led_909,
};
use crate::svg::{Part, Svg, defs_for, n};

pub const PANEL_W: f32 = 624.0;
pub const PANEL_H: f32 = 776.0;

/// The drum rows' own kit strip (Elton 15/12): 18 px above each drum
/// machine's plate, the selector's own band — it covers no knob or
/// label, and the Pattern and MIX columns shift with the machine.
pub const KIT_STRIP_H: f32 = 18.0;

/// A fixed row's content top: the 808 and 909 contents sit below
/// their kit strip, the 707 below both strips.
pub fn row_content_top(r: usize) -> f32 {
    [165.0, 280.0, 413.0, 546.0, 661.0][r]
}

/// A fixed row's band top (the kit strip's top on the drum rows).
pub fn row_band_top(r: usize) -> f32 {
    [165.0, 280.0, 395.0, 528.0, 661.0][r]
}

/// A fixed row's band height: a drum row carries its kit strip.
pub fn row_band_h(r: usize) -> f32 {
    if r == 2 || r == 3 { 133.0 } else { 115.0 }
}

/// How a control is composed from parts.
pub enum Extra {
    /// One part at (x, y).
    Plain,
    /// `<knob>_body` and `<knob>_pointer` rotated by the value.
    Knob { design: usize, v: f32 },
    /// `fader_track` and `fader_handle` at `(1 - v) * 43` px from the top.
    Fader { v: f32 },
    /// `n` digit frames, centered in the display rectangle.
    Digits { n: usize, text: String },
}

pub struct Ctl {
    pub id: String,
    pub section: String,
    pub kind: &'static str,
    pub part: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub extra: Extra,
    /// The row's parameters in `layout.tsv` (`key=value`, space-separated; empty for none):
    /// the geometry and the state parts the app's skin reads (assets/ui/README.md).
    pub params: String,
}

pub struct Layout {
    /// Section backgrounds: part name and panel position.
    pub backgrounds: Vec<(String, f32, f32)>,
    /// The section of each background, in the same order (`logo` for the wordmark).
    pub sections: Vec<String>,
    pub ctls: Vec<Ctl>,
    /// What the app lays over the controls in the demo state: the selected instruments' marks
    /// and the glass over the mod's picture (part, panel position).
    pub overlays: Vec<(String, f32, f32)>,
    /// Static art drawn over the controls (part, panel position): `fg_tr808`, `fg_pcf`.
    pub foregrounds: Vec<(String, f32, f32)>,
}

struct Builder<'a> {
    sizes: &'a HashMap<String, (f32, f32)>,
    layout: Layout,
    section: String,
    ox: f32,
    oy: f32,
}

impl Builder<'_> {
    fn section(&mut self, name: &str, bg: &str, ox: f32, oy: f32) {
        self.section = name.to_string();
        self.ox = ox;
        self.oy = oy;
        self.layout.backgrounds.push((bg.to_string(), ox, oy));
        self.layout.sections.push(name.to_string());
    }

    /// Sets the parameters of the control pushed last.
    fn params(&mut self, params: String) {
        self.layout.ctls.last_mut().expect("a control").params = params;
    }

    fn size(&self, part: &str) -> (f32, f32) {
        *self
            .sizes
            .get(part)
            .unwrap_or_else(|| panic!("layout names a missing part {part}"))
    }

    fn push(&mut self, id: &str, kind: &'static str, part: &str, x: f32, y: f32, extra: Extra) {
        let (w, h) = match &extra {
            Extra::Knob { design, .. } => (KNOBS[*design].w, KNOBS[*design].h),
            _ => self.size(part),
        };
        self.layout.ctls.push(Ctl {
            id: format!("{}.{id}", self.section),
            section: self.section.clone(),
            kind,
            part: part.to_string(),
            x: self.ox + x,
            y: self.oy + y,
            w,
            h,
            extra,
            params: String::new(),
        });
    }

    fn part(&mut self, id: &str, kind: &'static str, part: &str, x: f32, y: f32) {
        self.push(id, kind, part, x, y, Extra::Plain);
    }

    /// A part drawn at a given size (the 808/909 kit bar's buttons: the
    /// 707's parts at 14 high, the drum rows' top strip).
    #[allow(clippy::too_many_arguments)]
    fn part_rect(
        &mut self,
        id: &str,
        kind: &'static str,
        part: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) {
        self.rect(id, kind, x, y, w, h);
        self.layout.ctls.last_mut().unwrap().part = part.to_string();
    }

    /// A control of a given size with no part of its own (the 707's LCD
    /// text and ORG sliders, painted by the skin from the panel state).
    fn rect(&mut self, id: &str, kind: &'static str, x: f32, y: f32, w: f32, h: f32) {
        self.layout.ctls.push(Ctl {
            id: format!("{}.{}", self.section, id),
            section: self.section.clone(),
            kind,
            part: "-".into(),
            x: self.ox + x,
            y: self.oy + y,
            w,
            h,
            extra: Extra::Plain,
            params: String::new(),
        });
    }

    fn knob(&mut self, id: &str, design: usize, x: f32, y: f32, v: f32) {
        self.knob_of("knob", id, design, x, y, v);
    }

    /// A knob of kind `kind`: "knob" for the engine's controls, "lfoknob" for the
    /// 303's LFO knobs (drawn and turned the same, but no engine control of their own).
    fn knob_of(&mut self, kind: &'static str, id: &str, design: usize, x: f32, y: f32, v: f32) {
        self.push(
            id,
            kind,
            KNOBS[design].name,
            x,
            y,
            Extra::Knob { design, v },
        );
        let span = knob_span(&self.section);
        self.params(format!("span={}", n(span)));
    }

    fn fader(&mut self, id: &str, x: f32, y: f32, v: f32) {
        self.push(id, "fader", "fader_track", x, y, Extra::Fader { v });
        let (_, handle) = self.size("fader_handle");
        self.params(format!("handle={}", n(handle)));
    }

    /// A seven-segment display: the rectangle holds `digits` cells of 9 x 16, centered.
    fn display(&mut self, id: &str, x: f32, y: f32, w: f32, digits: usize, text: &str) {
        self.layout.ctls.push(Ctl {
            id: format!("{}.{id}", self.section),
            section: self.section.clone(),
            kind: "display",
            part: "seg_0..9,seg_blank".into(),
            x: self.ox + x,
            y: self.oy + y,
            w,
            h: 16.0,
            extra: Extra::Digits {
                n: digits,
                text: text.to_string(),
            },
            params: String::new(),
        });
    }

    /// The up and down arrows of a display, at (x, y) and (x, y + 9).
    fn arrows(&mut self, id: &str, kind: &'static str, x: f32, y: f32) {
        self.part(&format!("{id}_up"), kind, "arrow_inc_rest", x, y);
        self.part(&format!("{id}_down"), kind, "arrow_dec_rest", x, y + 9.0);
    }

    /// A part laid over the controls in the demo (section coordinates).
    fn overlay(&mut self, part: &str, x: f32, y: f32) {
        self.layout
            .overlays
            .push((part.to_string(), self.ox + x, self.oy + y));
    }
}

pub const KNOB_303: usize = 0;
pub const KNOB_808_RED: usize = 1;
pub const KNOB_808_WHITE: usize = 2;
pub const KNOB_909: usize = 3;
pub const KNOB_GRAY: usize = 4;
/// The community 909 skin's small knob sprite (the frames `knob_909s_0..64`), the
/// 3-M4T1C row's own FX plates' knob.
pub const KNOB_909S: usize = 5;
/// The ORB-338X 303's LFO knobs, the mixer's PAN knob and the mixer's small knobs.
pub const KNOB_LFO: usize = 6;
pub const KNOB_22: usize = 7;
pub const KNOB_SMALL: usize = 8;

/// The pixels of vertical drag for a knob's full range, by section: the original's (the
/// knob ctor's fourth argument, docs/ui_spec.md section 2): TB-303 62, TR-808 36, TR-909 41,
/// the others 64. Written to `layout.tsv` as the knobs' `span`.
pub fn knob_span(section: &str) -> f32 {
    match section {
        "tb303_1" | "tb303_2" => 62.0,
        "tr808" => 36.0,
        "tr909" => 41.0,
        "ondamoler" => 41.0,
        _ => 64.0,
    }
}

/// The header meters' part (0..=4 segments lit) for each of the meter's 11 states: state 1
/// (byte 2) lights the first segment, the amber third from 7 and the red top one from 9, where
/// the master's 10-segment meters light their amber and red segments (task-179; docs/ui_spec.md
/// section 19). Written to `layout.tsv` as the header meters' `map`.
pub const HEADER_METER_MAP: [u8; 11] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4];

/// The drum machines' step strips, the hit areas of the step keys' row (section pixels, x y w
/// h): 16 cells of 26.9 px from x 9.6 (808) and of 25.7 px from x 31.8 (909), both spread by
/// 448/366 from the ORB's, so their keys run to the MIX column (docs/ui_spec.md sections 6 and 7).
pub const STRIP_808: (f32, f32, f32, f32) = (9.6, 90.0, 430.4, 20.0);
pub const STRIP_909: (f32, f32, f32, f32) = (31.8, 85.0, 411.2, 18.0);

/// The rows' focus click areas: x 16..526, y 165 + 115 r, 115 high (`sub_42ADBB`).
pub const ROW_AREA: (f32, f32, f32, f32) = (16.0, 165.0, 510.0, 115.0);

/// The rows' geometry: the first row's top, the height of a machine row's band, and
/// how many rows the panel has: the transport and the top strip (165 px), then the
/// two 303s, the 808, the 909 and the 3-M4T1C.
pub const ROW_TOP: f32 = 165.0;
pub const ROW_H: f32 = 115.0;
pub const ROW_COUNT: usize = 5;

/// The row a section belongs to, for the focus mode and the rack layout: the
/// header's sections (the transport, the top strip, the wood cheeks) belong to
/// no row. None for a section that is not a row's.
pub fn row_of_section(section: &str) -> Option<usize> {
    match section {
        "pattern1" | "focus1" | "tb303_1" | "mix303_1" => Some(0),
        "pattern2" | "focus2" | "tb303_2" | "mix303_2" => Some(1),
        "pattern3" | "focus3" | "tr808" | "mix808" | "tr808f" => Some(2),
        "pattern4" | "focus4" | "tr909" | "mix909" | "tr909f" => Some(3),
        "pattern_s3m" | "focus_s3m" | "ondamoler" | "mixs3m" => Some(4),
        _ => None,
    }
}

/// The control rectangles of the whole panel, with the demo state of the mockup (song mode,
/// playing, loop on, tempo 140, bar 9; row 1 has the focus; README.md of assets/ui).
pub fn layout(parts: &[Part]) -> Layout {
    let sizes: HashMap<String, (f32, f32)> =
        parts.iter().map(|p| (p.name.clone(), (p.w, p.h))).collect();
    let mut b = Builder {
        sizes: &sizes,
        layout: Layout {
            backgrounds: Vec::new(),
            sections: Vec::new(),
            ctls: Vec::new(),
            overlays: Vec::new(),
            foregrounds: Vec::new(),
        },
        section: String::new(),
        ox: 0.0,
        oy: 0.0,
    };
    // the modern panel's background, first so it paints behind every section
    b.section("panel_bg", "bg_panel", 0.0, 0.0);
    b.section("wood_left_1", "wood_left_1", 0.0, 0.0);
    b.section("wood_left_2", "wood_left_2", 0.0, 388.0);
    b.section("wood_right_1", "wood_right_1", 608.0, 0.0);
    b.section("wood_right_2", "wood_right_2", 608.0, 388.0);
    transport(&mut b);
    // the top effects strip (the Master rack): master, mixer channels 1..4, the four
    // effects; the rows follow below it, shifted down one band (115 px)
    master(&mut b);
    for c in 0..4 {
        mixer(&mut b, c);
    }
    effects(&mut b);
    for r in 0..4 {
        pattern(&mut b, r);
    }
    tb303(&mut b, 0);
    mix303(&mut b, 0);
    tb303(&mut b, 1);
    mix303(&mut b, 1);
    tr808(&mut b);
    tr808_flip(&mut b);
    mix808(&mut b);
    tr909(&mut b);
    tr909_flip(&mut b);
    mix909(&mut b);
    // the 707's row: its own pattern column (like the 909's), its machine,
    // and its MIX column at the row's right end
    pattern_named(&mut b, 4, "pattern_s3m");
    ondamoler(&mut b);
    mixs3m(&mut b);
    // the sampler's row is the 707's row: repoint its parts at the 707's, so
    // the table, the composed panel and the app all read the same row
    let mut l = b.layout;
    repoint_707_layout(&mut l);
    l
}

fn transport(b: &mut Builder) {
    b.section("transport", "bg_transport", 16.0, 0.0);
    // the wordmark over the transport background (its pieces are not drawn here)
    b.layout
        .backgrounds
        .push(("logo".to_string(), LOGO_X, LOGO_Y));
    b.layout.sections.push("logo".to_string());
    b.knob("shuffle", KNOB_GRAY, 11.0, 13.0, 0.35);
    b.display("tempo", 44.0, 27.0, 27.0, 3, "140");
    b.arrows("tempo", "repeat", 73.0, 26.0);
    b.part("mode", "switch", "switch_mode_1", 161.0, 2.0);
    b.part("play", "trigger", "btn_play_lit", 96.0, 21.0);
    b.part("stop", "trigger", "btn_stop_rest", 128.0, 21.0);
    b.part("rewind", "wind", "btn_rewind_rest", 160.0, 21.0);
    b.part("ff", "wind", "btn_ff_rest", 192.0, 21.0);
    b.part("record", "toggle", "btn_record_rest", 224.0, 21.0);
    b.display("bar", 271.0, 27.0, 27.0, 3, "  9");
    b.arrows("bar", "wind", 300.0, 26.0);
    b.display("loop_start", 329.0, 27.0, 27.0, 3, "  1");
    b.arrows("loop_start", "repeat", 358.0, 26.0);
    b.display("loop_length", 372.0, 27.0, 27.0, 3, " 16");
    b.arrows("loop_length", "repeat", 401.0, 26.0);
    b.part("loop", "toggle", "toggle_loop_on", 317.0, 3.0);
}

fn pattern(b: &mut Builder, r: usize) {
    pattern_named(b, r, &format!("pattern{}", r + 1));
}

/// A pattern column, named `section` (the fixed rows' `patternN`, the sampler's
/// `pattern_s3m` — never `pattern5`, which the module bands already use for
/// their first extra pattern bar, and which `Panel::press` rejects for that
/// reason).
fn pattern_named(b: &mut Builder, r: usize, section: &str) {
    let oy = row_content_top(r);
    b.section(section, &format!("bg_pattern_{}", r + 1), 16.0, oy);
    let on = if r == 1 { "off" } else { "on" };
    b.part("on", "toggle", &format!("power_pat_{on}"), 5.0, 4.0);
    let lit = if r == 3 { 1 } else { 0 };
    let half = KEYCAP / 2.0;
    for i in 0..8 {
        let state = if i == lit { "on" } else { "off" };
        b.part(
            &format!("pattern{}", i + 1),
            "grid",
            &format!("pat_btn_{}_{state}", i + 1),
            KEY_X[i % 4] - half,
            KEY_Y[i / 4] - half,
        );
    }
    for (i, name) in ["A", "B", "C", "D"].into_iter().enumerate() {
        let state = if i == 0 { "on" } else { "off" };
        b.part(
            &format!("bank{name}"),
            "grid",
            &format!("bank_btn_{name}_{state}"),
            KEY_X[i] - half,
            BANK_Y - half,
        );
    }
    let shuffle = if r == 1 { "on" } else { "off" };
    b.part(
        "shuffle",
        "toggle",
        &format!("toggle_shuffle_{shuffle}"),
        4.5,
        94.7,
    );
    b.display("steps", 36.0, 95.0, 19.0, 2, "16");
    b.arrows("steps", "repeat", 56.0, 94.0);
    b.section(
        &section.replacen("pattern", "focus", 1),
        if r == 0 { "focus_on" } else { "focus_off" },
        86.0,
        oy,
    );
}

fn tb303(b: &mut Builder, r: usize) {
    let oy = 165.0 + 115.0 * r as f32;
    b.section(&format!("tb303_{}", r + 1), "bg_tb303", 90.0, oy);
    let first = r == 0;
    // The waveform: the saw and the square on one frame over the pitch/clear block,
    // under the label; a click on either chooses it.
    b.part(
        "wave",
        "hswitch",
        if first {
            "switch_wave_1"
        } else {
            "switch_wave_0"
        },
        ORB_WAVE_X_303,
        WAVE_Y_303,
    );
    // The sub-oscillator's level: the LFO rows' small knob right of the waveform,
    // level with it
    b.knob("sub", KNOB_LFO, ORB_SUB_X_303, WAVE_Y_303 - 0.5, 0.0);
    // TUNE over the waveform in its column; the other five spread along the paper
    let tune = if first { 0.42 } else { 0.5 };
    let vals = [tune, 0.35, 0.6, 0.45, 0.4, 0.55];
    for (k, name) in ["tune", "cutoff", "reso", "envmod", "decay", "accent"]
        .into_iter()
        .enumerate()
    {
        b.knob(name, KNOB_303, ORB_KNOB_X_303[k], 9.0, vals[k]);
    }
    // Each large knob's LFO: the RATE knob up left of it, under its label, the AMOUNT
    // knob down right of it, and the mode buttons under it.
    let half = KNOBS[KNOB_LFO].w / 2.0;
    for (k, name) in ["cutoff", "reso", "envmod", "decay", "accent"]
        .into_iter()
        .enumerate()
    {
        let cx = ORB_KNOB_X_303[k + 1] + KNOBS[KNOB_303].w / 2.0;
        b.knob_of(
            "lfoknob",
            &format!("{name}_lfo"),
            KNOB_LFO,
            cx - ORB_LFO_DX_303 - half,
            LFO_KNOB_CY_303 - half,
            0.5,
        );
        b.knob_of(
            "lfoknob",
            &format!("{name}_amt"),
            KNOB_LFO,
            cx + ORB_LFO_DX_303 - half,
            LFO_KNOB_CY_303 - half,
            0.0,
        );
        b.part(
            &format!("{name}_lfo_mode"),
            "lfomode",
            "lfo_mode_00",
            cx - LFO_MODE_W / 2.0,
            LFO_MODE_Y_303,
        );
    }
    // The step LEDs (instead of the edit step display and its arrows): a click
    // chooses the edit step; and the GENERATE menu's button, RNDM, right of them.
    for i in 0..16 {
        let (x, y) = (
            ORB_STEP_LED_X_303 + ORB_STEP_LED_PITCH_303 * (i % 8) as f32,
            STEP_LED_Y_303 + 9.0 * (i / 8) as f32,
        );
        b.part(&format!("stepled{}", i + 1), "stepled", "stepled_on", x, y);
    }
    b.part(
        "generate",
        "trigger",
        "btn_rndm_rest",
        ORB_RNDM_X_303,
        STEP_LED_Y_303 + 1.0,
    );
    // Pitch mode and clear, centered in the band's left block.
    b.part(
        "pitch_led",
        "led",
        "led_8_off",
        ORB_LEFT_X_303 - 4.0,
        PITCH_LED_Y_303,
    );
    b.part(
        "pitch_button",
        "trigger",
        "btn_pitch_rest",
        ORB_LEFT_X_303 - PILL_W_303 / 2.0,
        PITCH_Y_303,
    );
    b.part(
        "clear",
        "trigger",
        "btn_clear_rest",
        ORB_LEFT_X_303 - PILL_W_303 / 2.0,
        CLEAR_Y_303,
    );
    // The keys, in the rows of `KEY_ROWS_303`: each LED above its key.
    let [black_led_y, black_y, white_led_y, white_y] = KEY_ROWS_303;
    for (i, note) in WHITE_303.into_iter().enumerate() {
        let x = ORB_KEY_X_303[i];
        b.part(
            &format!("key{note}"),
            "trigger",
            "key_white_rest",
            x,
            white_y,
        );
        let led = if note == 0 { "led_8_on" } else { "led_8_off" };
        b.part(&format!("key{note}_led"), "led", led, x + 1.0, white_led_y);
    }
    for (cx, note) in ORB_BLACK_303 {
        // the part is whole pixels wide, the key centered in it
        let x = cx - 5.0;
        b.part(
            &format!("key{note}"),
            "trigger",
            "key_black_rest",
            x,
            black_y,
        );
        b.part(
            &format!("key{note}_led"),
            "led",
            "led_8_off",
            x + 1.0,
            black_led_y,
        );
    }
    // The flags and note/rest (its LED lit = note) in one row, LEDs like the keys'.
    // The flag button is `accent_flag`: the accent knob already owns `tb303_N.accent`
    // (the engine's controller 7), so the two cannot share the id.
    for (x, (name, led, lit)) in ORB_FLAGS_303.into_iter().zip([
        ("down", "down_led", false),
        ("up", "up_led", false),
        ("accent_flag", "accent_led", true),
        ("slide", "slide_led", false),
        ("note_pause", "note_led", true),
    ]) {
        b.part(name, "trigger", "btn_flag_rest", x, white_y);
        b.part(
            led,
            "led",
            if lit { "led_8_on" } else { "led_8_off" },
            x + 1.0,
            white_led_y,
        );
    }
}

/// A row's MIX column (the ORB-338X mixer's channel at the row's right end,
/// decision 11: vertical, inside each row): the channel's activity/solo LEDs and
/// meter, PAN and the level fader, a small knob per effects slot under its label,
/// then the EQ's HI, MID and LO knobs.
///
/// `fx` is false for the 808 (Elton 05/12): its MIX column is the mixer only —
/// no DELAY/DIST/PCF/COMP knobs, no second-instance or shared-FX sends, no C
/// key — those effects already live in the top FX rack.
#[allow(clippy::too_many_arguments)]
fn mix_column(
    b: &mut Builder,
    section: &str,
    bg: &str,
    oy: f32,
    meter: u8,
    delay: f32,
    pcf: f32,
    fx: bool,
) {
    b.section(section, bg, 538.0, oy);
    // The header: the green LED (green while the channel sounds; a click mutes the
    // channel), the amber SOLO LED, MIX and the meter.
    b.part("activity", "chanled", "power_14x14_off", 4.0, 3.0);
    b.part("solo", "toggle", "solo_14x14_off", 15.0, 3.0);
    b.part("meter", "meter", &format!("meter_8x12_{meter}"), 58.0, 4.0);
    // PAN and the fader on the left; on the right a small knob per effects slot under
    // its label, then the EQ's HI, MID and LO knobs. The slots hold DELAY, DIST, PCF
    // and COMP: DELAY's knob is the send, DIST's, PCF's and COMP's are on above 0.
    b.knob("pan", KNOB_22, 8.0, 26.0, 0.5);
    b.fader("level", 11.5, 58.0, 0.7);
    if fx {
        for (k, (id, v)) in [("delay", delay), ("dist", 0.0), ("pcf", pcf), ("comp", 0.0)]
            .into_iter()
            .enumerate()
        {
            b.part(
                &format!("{id}_label"),
                "label",
                &format!("mixlbl_{id}"),
                31.5,
                40.0 + 22.0 * k as f32,
            );
            b.knob(id, KNOB_SMALL, 34.5, 25.0 + 22.0 * k as f32, v);
        }
    }
    // the EQ's HI, MID and LO knobs, 0 dB in the middle
    for (k, band) in ["hi", "mid", "lo"].into_iter().enumerate() {
        b.knob(
            &format!("eq_{band}"),
            KNOB_SMALL,
            52.5,
            35.42 + 22.0 * k as f32,
            0.5,
        );
    }
    if fx {
        // the second effects' knobs (the delay's send, the others' wet amounts, 0 off),
        // shown when two slots hold the effect
        for id in ["rvrb", "rvrb_b"] {
            b.part(&format!("{id}_label"), "label", "mixlbl_rvrb", 31.5, 40.0);
            b.knob(id, KNOB_SMALL, 34.5, 25.0, 0.0);
        }
        // the chorus's, the flanger's and the phaser's sends, shown when a slot holds the
        // effect
        for id in ["cho", "fla", "pha", "cho_b", "fla_b", "pha_b"] {
            b.part(
                &format!("{id}_label"),
                "label",
                &format!("mixlbl_{}", id.trim_end_matches("_b")),
                31.5,
                84.0,
            );
            b.knob(id, KNOB_SMALL, 34.5, 69.0, 0.0);
        }
    }
    // the C key under LO: opens the channel's COMP face, lit while its compressor is on
    if fx {
        b.part("c", "ccompkey", "mixc_off", 54.5, 100.0);
        for (k, id) in ["delay", "dist", "pcf", "comp"].into_iter().enumerate() {
            b.part(
                &format!("{id}_b_label"),
                "label",
                &format!("mixlbl_{id}"),
                31.5,
                40.0 + 22.0 * k as f32,
            );
            b.knob(
                &format!("{id}_b"),
                KNOB_SMALL,
                34.5,
                25.0 + 22.0 * k as f32,
                0.0,
            );
        }
    }
}

/// A 303 row's MIX column (the ORB-338X mixer's channel 1 or 2).
fn mix303(b: &mut Builder, r: usize) {
    mix_column(
        b,
        &format!("mix303_{}", r + 1),
        "bg_mix303",
        165.0 + 115.0 * r as f32,
        [6, 5][r],
        [0.0, 0.25][r],
        if r == 1 { 1.0 } else { 0.0 },
        true,
    );
}

/// The 808 row's MIX column (the ORB-338X mixer's channel 3, meter 8 like the
/// ORB's mixer3): the mixer only, no effects slots (Elton 05/12 — the effects
/// already live in the top FX rack). The light face, like the 303s' and the
/// 909's: the mixer follows the 707's color standard in every row.
fn mix808(b: &mut Builder) {
    mix_column(b, "mix808", "bg_mix808_808", 413.0, 8, 0.0, 0.0, false);
}

/// The 909 row's MIX column (the ORB-338X mixer's channel 4, meter 3 like the
/// ORB's mixer4; no slot engaged by default).
fn mix909(b: &mut Builder) {
    mix_column(b, "mix909", "bg_mix909", 546.0, 3, 0.0, 0.0, true);
}

fn mixs3m(b: &mut Builder) {
    // the 3-M4T1C's MIX column, at the row's right end: the 303s' MIX face and
    // controls, wired to the sampler's mixer channel (see `model::mix_target`)
    // and its dedicated FX rack. Only the primary set: the sampler has no FLIP
    // faces, so the second effects' knobs and their alternates stay out — and
    // no DELAY or PCF at all (the sampler has neither: the 909's pattern,
    // Elton 05/12 13:39).
    b.section("mixs3m", "bg_mixs3m", 538.0, 661.0);
    // The header: the green LED (green while the channel sounds; a click mutes the
    // channel), the amber SOLO LED, MIX and the meter.
    b.part("activity", "chanled", "power_14x14_off", 4.0, 3.0);
    b.part("solo", "toggle", "solo_14x14_off", 15.0, 3.0);
    b.part("meter", "meter", "meter_8x12_2", 58.0, 4.0);
    // PAN and the fader on the left; on the right a small knob per effects slot under
    // its label, then the EQ's HI, MID and LO knobs. The slots hold DIST and COMP
    // only: DIST's and COMP's knobs are on above 0.
    b.knob("pan", KNOB_22, 8.0, 26.0, 0.5);
    b.fader("level", 11.5, 58.0, 0.7);
    for (k, (id, v)) in [("dist", 0.0), ("comp", 0.0)].into_iter().enumerate() {
        b.part(
            &format!("{id}_label"),
            "label",
            &format!("mixlbl_{id}"),
            31.5,
            40.0 + 22.0 * k as f32,
        );
        b.knob(id, KNOB_SMALL, 34.5, 25.0 + 22.0 * k as f32, v);
    }
    // the EQ's HI, MID and LO knobs, 0 dB in the middle
    for (k, band) in ["hi", "mid", "lo"].into_iter().enumerate() {
        b.knob(
            &format!("eq_{band}"),
            KNOB_SMALL,
            52.5,
            35.42 + 22.0 * k as f32,
            0.5,
        );
    }
    // the C key under LO: opens the channel's COMP face, lit while its compressor is on
    b.part("c", "ccompkey", "mixc_off", 54.5, 100.0);
}

/// (x, y, design, id) of the 808's knobs.
/// (x, y, design, id) of the 808's knobs: the ORB's 14 + 29.5 j spread by 448/366, so the
/// LEVEL row runs to the MIX column.
const KNOBS_808: [(f32, f32, usize, &str); 22] = [
    (17.1, 9.0, KNOB_808_RED, "ac_level"),
    (53.2, 9.0, KNOB_808_RED, "bd_level"),
    (53.2, 31.0, KNOB_808_WHITE, "bd_tone"),
    (53.2, 54.0, KNOB_808_WHITE, "bd_decay"),
    (89.4, 9.0, KNOB_808_RED, "sd_level"),
    (89.4, 31.0, KNOB_808_WHITE, "sd_tone"),
    (89.4, 54.0, KNOB_808_WHITE, "sd_snappy"),
    (125.5, 9.0, KNOB_808_RED, "lt_level"),
    (125.5, 31.0, KNOB_808_WHITE, "lt_tuning"),
    (161.6, 9.0, KNOB_808_RED, "mt_level"),
    (161.6, 31.0, KNOB_808_WHITE, "mt_tuning"),
    (197.7, 9.0, KNOB_808_RED, "ht_level"),
    (197.7, 31.0, KNOB_808_WHITE, "ht_tuning"),
    (233.8, 9.0, KNOB_808_RED, "rs_level"),
    (269.9, 9.0, KNOB_808_RED, "cp_level"),
    (306.0, 9.0, KNOB_808_RED, "cb_level"),
    (342.1, 9.0, KNOB_808_RED, "cy_level"),
    (342.1, 31.0, KNOB_808_WHITE, "cy_tone"),
    (342.1, 54.0, KNOB_808_WHITE, "cy_decay"),
    (378.2, 9.0, KNOB_808_RED, "oh_level"),
    (378.2, 54.0, KNOB_808_WHITE, "oh_decay"),
    (414.3, 9.0, KNOB_808_RED, "ch_level"),
];

/// The 808's step keys: their left edges are 11.6 + 26.9 i, their tops 90.2 — the ORB's
/// 9.5 + 22 i spread by 448/366, so the keys run to the MIX column.
pub const STEP_X0_808: f32 = 11.6;
pub const STEP_DX_808: f32 = 26.9;
pub const STEP_Y_808: f32 = 90.2;

fn tr808(b: &mut Builder) {
    b.section("tr808", "bg_tr808", 90.0, 413.0);
    let level = [
        0.62, 0.78, 0.66, 0.7, 0.7, 0.7, 0.72, 0.68, 0.64, 0.7, 0.66, 0.7,
    ];
    for &(x, y, design, id) in KNOBS_808.iter() {
        let col = ((x - 17.1) / 36.1) as usize;
        let v = match y as i32 {
            9 => level[col],
            31 => 0.5,
            _ => [0.45, 0.55, 0.3, 0.6][(col * 7) % 4],
        };
        b.knob(id, design, x, y, v);
    }
    for (i, x) in [127.1, 163.2, 199.2, 235.3, 271.4].into_iter().enumerate() {
        let pos = if i < 3 { 1 } else { 0 };
        b.part(
            &format!("slot{}_switch", i + 3),
            "vswitch",
            &format!("switch_808_{pos}"),
            x,
            55.0,
        );
    }
    // FLIP in the AC column, in the second knobs' row (the ORB's place)
    b.part("flip", "toggle", "flip_off", 14.7, 30.5);
    // each sound's MUTE over its SOLO, right of its LEVEL knob (the ORB's place:
    // the knob center + 8, at y 8 and 15)
    for k in 1..12 {
        let x = 70.4 + 36.1 * (k - 1) as f32;
        b.part(&format!("mute{k}"), "sololed", "drum808mute_off", x, 8.0);
        b.part(&format!("solo{k}"), "sololed", "drum808solo_off", x, 15.0);
    }
    let (fx, fy, _, _) = FG_TR808;
    b.layout
        .foregrounds
        .push(("fg_tr808".into(), b.ox + fx, b.oy + fy));
    // BD selected: its legend chip's mark
    let (lx, ly, _, _) = LEGEND_808;
    b.part("select_bd", "area", "sel808_BD", lx + 36.1, ly);
    b.overlay(&format!("sel808_{}", NAMES_808[1]), lx + 36.1, ly);
    let colors = ["red", "orange", "yellow", "white"];
    for i in 0..16 {
        let on = i % 4 == 0;
        b.part(
            &format!("step{}", i + 1),
            "steps",
            &format!(
                "step808_{}_{}",
                colors[i / 4],
                if on { "on" } else { "off" }
            ),
            STEP_X0_808 + STEP_DX_808 * i as f32,
            STEP_Y_808,
        );
    }
    kit_bar(b, "808");
}

/// The drum kit strip (Elton 14/12, own band 15/12): the plate across
/// Pattern, machine and MIX, KIT prev/name/next/list at its right,
/// the keys at 14 high — above the machine's plate, covering
/// no knob or label. Each machine's own key colors (Elton 21/12):
/// the 808's dark keys, the 909's cream keys.
fn kit_bar(b: &mut Builder, machine: &str) {
    // aligned to the machine's own plate (Elton 15/12 23:47)
    b.rect(
        "kit_strip",
        "kitstrip",
        0.0,
        -KIT_STRIP_H,
        518.0,
        KIT_STRIP_H,
    );
    b.part_rect(
        "kit_prev",
        "trigger",
        &format!("btn{machine}_prev_rest"),
        162.0,
        -16.0,
        12.0,
        14.0,
    );
    b.rect("kit_name", "lcd", 176.0, -16.0, 140.0, 14.0);
    b.part_rect(
        "kit_next",
        "trigger",
        &format!("btn{machine}_next_rest"),
        318.0,
        -16.0,
        12.0,
        14.0,
    );
    b.part_rect(
        "kit_list",
        "trigger",
        &format!("btn{machine}_list_rest"),
        332.0,
        -16.0,
        18.0,
        14.0,
    );
}

/// The 808's FLIP face (the ORB-338X fork's): its own section over the 808's, which
/// the app shows instead of the 808's knobs while FLIP is on: KIT (the kit menu)
/// in the AC column, a PAN knob and four effects lamps in every sound's column
/// (pan`k`, fx`k`_`i`: the sound's index, the effects slot).
fn tr808_flip(b: &mut Builder) {
    b.section("tr808f", "bg_tr808_flip", 90.0, 413.0);
    b.part("kit", "kit", "sel_22x14", 11.9, 1.0);
    for c in 1..12 {
        let x = 17.1 + 36.1 * c as f32;
        b.knob(&format!("pan{c}"), KNOB_808_RED, x, 9.0, 0.5);
        for i in 0..4 {
            let y = 32.5 + 7.0 * i as f32;
            let id = format!("fx{c}_{i}");
            b.part(&id, "toggle", "flip808lamp_on", x - 8.6, y);
        }
    }
}

/// The 909's step keys: their left edges are 35.5 + 25.7 i, their tops 85.4 —
/// the ORB's 29 + 21 i spread by 448/366, so the keys run to the MIX column.
pub const STEP_X0_909: f32 = 35.5;
pub const STEP_DX_909: f32 = 25.7;
pub const STEP_Y_909: f32 = 85.4;
/// The 909's flam button.
pub const FLAM_909: (f32, f32) = (9.3, 92.6);
/// The 909's mute/solo pairs sit over each instrument's knobs: the centers of
/// the eleven instruments' knob columns (the pairs of `KNOBS_909`, then the
/// singles), the pair 9 + 9 wide around each center — the FLIP face's PAN knobs
/// and FX lamps sit on the same centers (`parts::FLIP_X_909`).
fn tr909(b: &mut Builder) {
    b.section("tr909", "bg_tr909", 90.0, 546.0);
    let r1 = [
        0.5, 0.74, 0.5, 0.66, 0.5, 0.66, 0.5, 0.66, 0.5, 0.66, 0.66, 0.66, 0.66, 0.66, 0.66,
    ];
    for (i, (x, y, id, label)) in KNOBS_909.into_iter().enumerate() {
        let v = match id {
            "ac_level" => 0.5,
            "flam" => 0.75,
            _ if y < 50.0 => r1[i - 1],
            _ if label == "DEC" && x < 250.0 => 0.86,
            _ => 0.5,
        };
        b.knob(id, KNOB_909, x, y, v);
    }
    b.part(
        "flam_button",
        "toggle",
        "toggle_flam_on",
        FLAM_909.0,
        FLAM_909.1,
    );
    // FLIP under the lower knobs (the ORB's place)
    b.part("flip", "toggle", "flip909_off", 9.2, 55.5);
    // each sound's MUTE left of its SOLO, over its LEVEL label (the ORB's place)
    for (k, x) in FLIP_X_909.into_iter().enumerate() {
        b.part(
            &format!("mute{}", k + 1),
            "sololed",
            "drum909mute_off",
            x - 9.0,
            14.5,
        );
        b.part(
            &format!("solo{}", k + 1),
            "sololed",
            "drum909solo_off",
            x,
            14.5,
        );
    }
    // BD selected: its chip's label lit and its name label's LED
    let (cx, _, _) = chip_909(1);
    b.part("select_bd", "area", "sel909_BD", cx, 4.6);
    b.overlay(&format!("sel909_{}", NAMES_909[1]), cx, 4.6);
    let (lx, ly) = led_909(1);
    b.overlay("led909_on", lx - 2.5, ly - 2.5);
    for i in 0..16 {
        let value = match i {
            0 | 4 | 8 | 12 => 2,
            14 => 1,
            10 => 3,
            _ => 0,
        };
        b.part(
            &format!("step{}", i + 1),
            "steps",
            &format!("step909_{value}"),
            STEP_X0_909 + STEP_DX_909 * i as f32,
            STEP_Y_909,
        );
    }
    kit_bar(b, "909");
}

/// The 909's FLIP face (the ORB-338X fork's), as the 808's: KIT in the AC column,
/// a PAN knob and four effects lamps in the middle of every sound's group.
fn tr909_flip(b: &mut Builder) {
    b.section("tr909f", "bg_tr909_flip", 90.0, 546.0);
    b.part("kit", "kit", "sel_22x14", 4.9, 2.0);
    for g in 1..12 {
        let x = FLIP_X_909[g - 1];
        b.knob(&format!("pan{g}"), KNOB_909, x - 6.0, 28.0, 0.5);
        for i in 0..4 {
            let y = 41.5 + 7.0 * i as f32;
            let id = format!("fx{g}_{i}");
            b.part(&id, "toggle", "flip909lamp_on", x - 12.0, y);
        }
    }
}

/// The 3-M4T1C's step keys: their left edges are 35.5 + 25.7 i, their tops
/// 85.4 — the 909's keys, spread like the 909's so the row runs to the MIX
/// column (no wave screen anymore: the knobs took the wave's band).
pub const STEP_X0_S3M: f32 = 152.0;
/// The 3-M4T1C's step keys' spacing (the 909's keys, spread: 21 * 448/366).
pub const STEP_DX_S3M: f32 = 18.1;
pub const STEP_Y_S3M: f32 = 95.6;

/// The 3-M4T1C's lane pads: AC and the 11 instruments, 23.3 apart from x 80.8.
pub const PAD_X0_S3M: f32 = 5.3;
pub const PAD_DX_S3M: f32 = 36.7;
pub const PAD_Y_S3M: f32 = 34.0;

/// The 3-M4T1C's LEVEL row: (id, x, demo value) — one knob per lane, except the
/// hi-hats, which share the 909's single `hh_level` between the CH and OH places.
/// The x are the 909's LEVEL columns, so the row reads as its sibling. The values
/// are the 909's parameter defaults (LEVEL 100, ACCENT 32) on 0..1.
pub const LEVEL_S3M: [(&str, f32, f32); 11] = [
    ("accent", 11.0, 0.25),
    ("bd_level", 61.2, 0.79),
    ("sd_level", 112.6, 0.79),
    ("lt_level", 164.0, 0.79),
    ("mt_level", 215.4, 0.79),
    ("ht_level", 266.8, 0.79),
    ("rs_level", 293.8, 0.79),
    ("cp_level", 318.3, 0.79),
    ("hh_level", 369.7, 0.79),
    ("cc_level", 396.6, 0.79),
    ("rc_level", 421.1, 0.79),
];

/// The 3-M4T1C's second knob row: (id, x, demo value) — TUNE and DECAY where the
/// 909 gives the instrument one (a lane with both has its tune left and its decay
/// right of its level knob's x), the flam at AC's place. The x are the 909's
/// second-row columns. The values are the 909's parameter defaults (TUNE 64,
/// DECAY 127, CH's decay 32, FLAM 64) on 0..1.
pub const TUNE_S3M: [(&str, f32, f32); 14] = [
    ("flam", 11.0, 0.5),
    ("bd_tune", 36.7, 0.5),
    ("bd_decay", 61.2, 1.0),
    ("sd_tune", 88.1, 0.5),
    ("lt_tune", 139.5, 0.5),
    ("lt_decay", 164.0, 1.0),
    ("mt_tune", 191.0, 0.5),
    ("mt_decay", 215.4, 1.0),
    ("ht_tune", 242.4, 0.5),
    ("ht_decay", 266.8, 1.0),
    ("ch_decay", 345.2, 0.25),
    ("oh_decay", 369.7, 1.0),
    ("cc_tune", 396.6, 0.5),
    ("rc_tune", 421.1, 0.5),
];

/// The 3-M4T1C's third knob row (F2): the selected lane's LAST STEP, SCALE and
/// SHUFFLE, plus the pattern's common SCALE — (id, x, demo value). The values
/// follow the selected lane, like the 808's selector knob: the knob reads the
/// lane's value and writes it back on drag. The x are the 909's second-row
/// columns; the row sits between the TUNE row and the step keys.
pub const F2_S3M: [(&str, f32, f32); 4] = [
    ("last_step", 11.0, 1.0),
    ("scale_lane", 36.7, 0.0),
    ("shuffle_lane", 61.2, 1.0),
    ("scale_common", 88.1, 0.5),
];

fn ondamoler(b: &mut Builder) {
    // The RBR 707's new row (approved 12/12/2026): kit bar with LCDs,
    // labeled lane pads, colored ORG sliders / PANEL 1 / PANEL 2 knobs,
    // page + ALT toggles and the step keys — inside the rack in the old
    // row's place, PATTERN and MIX columns untouched. Useful width 448
    // (the MIX column covers the plate's last 70 px).
    b.section("ondamoler", "bg_ondamoler_707", 90.0, 661.0);
    // the kit bar: KIT prev/name/next/list, PTN, BANCO, LOAD SAMPLE
    b.part("kit_prev", "trigger", "btn707_prev_rest", 24.0, 4.0);
    b.rect("kit_name", "lcd", 38.0, 4.0, 78.0, 16.0);
    b.part("kit_next", "trigger", "btn707_next_rest", 118.0, 4.0);
    b.part("kit_list", "trigger", "btn707_list_rest", 132.0, 4.0);
    b.part("ptn_prev", "trigger", "btn707_prev_rest", 174.0, 4.0);
    b.rect("ptn_name", "lcd", 188.0, 4.0, 58.0, 16.0);
    b.part("ptn_next", "trigger", "btn707_next_rest", 248.0, 4.0);
    b.part("bank_prev", "trigger", "btn707_prev_rest", 296.0, 4.0);
    b.rect("bank_name", "lcd", 310.0, 4.0, 52.0, 16.0);
    b.part("bank_next", "trigger", "btn707_next_rest", 364.0, 4.0);
    b.part("load", "trigger", "btn707_load_rest", 380.0, 4.0);
    // the selected lane + sample name, always on screen
    b.rect("sample_name", "lcd", 4.0, 23.0, 440.0, 10.0);
    b.params("font=7".into());
    // the lane pads, label + family color
    let lanes = [
        "ac", "bd", "sd", "lt", "mt", "ht", "rs", "cp", "ch", "oh", "cc", "rc",
    ];
    for (i, lane) in lanes.into_iter().enumerate() {
        let x = 4.0 + (440.0 / 12.0) * i as f32 + 1.3;
        b.part(
            &format!("lane{}", i + 1),
            "toggle",
            &format!("pad707_{lane}_off"),
            x,
            34.0,
        );
    }
    // ORG: one colored level slider per pad column (CH/OH share the HH
    // byte through the oh_level alias)
    let sliders = [
        ("accent", "#8a8d84"),
        ("bd_level", "#e8641e"),
        ("sd_level", "#e8b81e"),
        ("lt_level", "#3fa34d"),
        ("mt_level", "#3fa34d"),
        ("ht_level", "#3fa34d"),
        ("rs_level", "#e8b81e"),
        ("cp_level", "#e8b81e"),
        ("hh_level", "#2e7fc2"),
        ("oh_level", "#2e7fc2"),
        ("cc_level", "#2e7fc2"),
        ("rc_level", "#2e7fc2"),
    ];
    for (i, (id, ink)) in sliders.into_iter().enumerate() {
        let cx = 4.0 + (440.0 / 12.0) * i as f32 + 440.0 / 24.0;
        b.rect(id, "slider", cx - 7.0, 54.0, 14.0, 36.0);
        b.params(format!("page=0 span=36 ink={ink}"));
    }
    // PANEL 1: tune/decay/flam knobs, two rows in the same band
    for (j, (id, _, v)) in TUNE_S3M.into_iter().enumerate() {
        let (row, col) = (j / 7, j % 7);
        let x = 30.0 + 58.0 * col as f32;
        let y = 53.0 + 20.0 * row as f32;
        b.knob(id, KNOB_909, x, y, v);
        let p = b.layout.ctls.last().unwrap().params.clone();
        b.params(format!("{p} page=1"));
    }
    // PANEL 2: the sequencer knobs (last step, scale, shuffle, common)
    for (j, (id, _, v)) in F2_S3M.into_iter().enumerate() {
        let x = 60.0 + 90.0 * j as f32;
        b.knob(id, KNOB_909, x, 62.0, v);
        let p = b.layout.ctls.last().unwrap().params.clone();
        b.params(format!("{p} page=2"));
    }
    // page + ALT toggles and the step keys
    b.part("page_org", "toggle", "btn707_org_off", 4.0, 96.0);
    b.part("page_panel1", "toggle", "btn707_panel1_off", 34.0, 96.0);
    b.part("page_panel2", "toggle", "btn707_panel2_off", 74.0, 96.0);
    b.part("alt_mode", "toggle", "btn707_alt_off", 114.0, 96.0);
    for i in 0..16 {
        b.part(
            &format!("step{}", i + 1),
            "steps",
            "step707_0",
            STEP_X0_S3M + STEP_DX_S3M * i as f32,
            STEP_Y_S3M,
        );
    }
}

fn mixer(b: &mut Builder, c: usize) {
    // channels 1..4 live in the top strip, 44 px wide each
    let (ox, oy) = (86.0 + 44.0 * c as f32, 50.0);
    b.section(
        &format!("mixer{}", c + 1),
        &format!("bg_mixer_{}", c + 1),
        ox,
        oy,
    );
    b.part("mute", "toggle", "power_mix_on", 2.0, 4.0);
    b.part(
        "meter",
        "meter",
        &format!("meter_14x14_{}", [2, 2, 3, 1][c]),
        28.0,
        4.0,
    );
    b.params(header_meter_params());
    b.knob("pan", KNOB_GRAY, 2.0, 24.0, 0.5);
    b.knob("delay", KNOB_GRAY, 24.0, 24.0, 0.2);
    b.fader("level", 2.0, 50.0, 0.72);
    let dist = if c == 1 { "mixsw_on" } else { "mixsw_off" };
    b.part("dist", "toggle", dist, 19.0, 50.0);
    b.part("pcf", "radio", "mixsw_off", 19.0, 68.0);
    b.part("comp", "radio", "mixsw_off", 19.0, 86.0);
}

fn master(b: &mut Builder) {
    // the master's strip section, 66 px wide: the two meters flank the fader, the comp
    // radio below them (the old 82 px plate's side scales do not fit and are gone)
    b.section("master", "bg_master", 16.0, 50.0);
    b.part("meter_l", "meter", "meter_15x56_6", 5.0, 24.0);
    b.part("meter_r", "meter", "meter_15x56_6", 46.0, 24.0);
    b.fader("fader", 26.0, 25.0, 0.8);
    b.part("comp", "radio", "mixsw_on", 21.0, 92.0);
}

/// An effect's header lamp and meter, the header at `y` of the section; the meter's x
/// (the 70 px S·DLY plate's meter sits left of the 82 px plates' 63).
fn fx_header(b: &mut Builder, y: f32, on: bool, level: u8, meter_x: f32) {
    let state = if on { "on" } else { "off" };
    b.part("on", "toggle", &format!("power_fx_{state}"), 3.0, y - 0.5);
    b.part(
        "meter",
        "meter",
        &format!("meter_14x14_{level}"),
        meter_x,
        y + 0.5,
    );
    b.params(header_meter_params());
}

/// A header meter's `map` parameter ([`HEADER_METER_MAP`]).
fn header_meter_params() -> String {
    let map: Vec<String> = HEADER_METER_MAP.iter().map(|v| v.to_string()).collect();
    format!("map={}", map.join(","))
}

fn effects(b: &mut Builder) {
    // the top strip's effects, 82 px wide each, at the strip's y: same locals as the
    // old column, only the origins move (and the distortion's knobs rise to center
    // them in the 115 px band); their backgrounds grow to the band's height
    b.section("pcf", "bg_pcf", 266.0, 50.0);
    fx_header(b, 2.5, true, 0, 63.0);
    b.display("pattern", 10.0, 23.0, 18.0, 2, "25");
    b.arrows("pattern", "repeat", 29.0, 22.0);
    b.part("mode", "vswitch", "switch_fx_1", 49.0, 21.0);
    for (i, (id, v)) in [("freq", 0.0), ("q", 0.55), ("amt", 1.0), ("dec", 0.3)]
        .into_iter()
        .enumerate()
    {
        b.fader(id, 4.0 + 19.0 * i as f32, 50.0, v);
    }
    let (fx, fy, _, _) = FG_PCF;
    b.layout
        .foregrounds
        .push(("fg_pcf".into(), b.ox + fx, b.oy + fy));

    b.section("delay", "bg_delay", 352.0, 50.0);
    fx_header(b, 3.0, true, 4, 63.0);
    b.display("steps", 9.0, 23.0, 19.0, 2, " 3");
    b.arrows("steps", "repeat", 29.0, 22.0);
    b.part("triplet", "vswitch", "switch_fx_1", 49.0, 22.0);
    b.knob("pan", KNOB_GRAY, 12.0, 58.0, 0.5);
    b.knob("feedback", KNOB_GRAY, 53.0, 58.0, 0.42);

    b.section("dist", "bg_dist", 438.0, 50.0);
    fx_header(b, 3.0, true, 1, 63.0);
    b.knob("amount", KNOB_GRAY, 12.0, 48.0, 0.5);
    b.knob("shape", KNOB_GRAY, 53.0, 48.0, 0.36);

    b.section("comp", "bg_comp", 524.0, 50.0);
    fx_header(b, 3.0, true, 3, 63.0);
    for (i, color) in GR_COLORS.into_iter().enumerate() {
        // the demo: the idle compressor at unity gain, LEDs 1 to 5 lit, as the app lights them
        let state = match (i < 5, color) {
            (true, "g") => "green".to_string(),
            (true, "y") => "amber".to_string(),
            (true, _) => "red".to_string(),
            (false, c) => format!("off_{c}"),
        };
        b.part(
            &format!("gr{}", i + 1),
            "meter",
            &format!("gr_led_{state}"),
            8.0 + 7.0 * i as f32,
            26.5,
        );
        // lit in the color of its place (green, amber, red), or dark
        let lit = match color {
            "g" => "green",
            "y" => "amber",
            _ => "red",
        };
        b.params(format!("on=gr_led_{lit} off=gr_led_off_{color}"));
    }
    b.knob("ratio", KNOB_GRAY, 12.0, 57.0, 0.52);
    b.knob("threshold", KNOB_GRAY, 53.0, 57.0, 0.5);
}

/// The `layout.tsv` text, the modern skin's layout table (assets/ui/README.md): the panel's
/// size, the backgrounds and the wordmark in drawing order, the row focus bars and click
/// areas, one line per control, the foregrounds, the drum machines' step strips and
/// instrument hit areas, and the selection marks; panel pixel rectangles.
pub fn tsv(parts: &[Part], l: &Layout) -> String {
    let size = |name: &str| {
        let p = parts
            .iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("missing part {name}"));
        (p.w, p.h)
    };
    let mut s = String::from("id\tsection\tkind\tpart\tx\ty\tw\th\tparams\n");
    let mut row =
        |id: &str, sec: &str, kind: &str, part: &str, r: (f32, f32, f32, f32), p: &str| {
            let (x, y, w, h) = r;
            s.push_str(&format!(
                "{id}\t{sec}\t{kind}\t{part}\t{}\t{}\t{}\t{}",
                n(x),
                n(y),
                n(w),
                n(h)
            ));
            if !p.is_empty() {
                s.push('\t');
                s.push_str(p);
            }
            s.push('\n');
        };
    row("panel", "-", "panel", "-", (0.0, 0.0, PANEL_W, PANEL_H), "");
    // the backgrounds in the app's drawing order: the cheeks, the transport and the wordmark,
    // then the top strip (master, mixer channels 1..4, the four effects), then each row's
    // pattern section and instrument, then the sampler's row, its mixer channel and its
    // own FX plates
    let mut order = vec![
        "panel_bg",
        "wood_left_1",
        "wood_left_2",
        "wood_right_1",
        "wood_right_2",
        "transport",
        "logo",
        "master",
        "mixer1",
        "mixer2",
        "mixer3",
        "mixer4",
        "pcf",
        "delay",
        "dist",
        "comp",
    ];
    let rows: Vec<Vec<String>> = (0..4)
        .map(|r| {
            let mut v = vec![format!("pattern{}", r + 1)];
            match r {
                0 | 1 => {
                    v.push(format!("tb303_{}", r + 1));
                    v.push(format!("mix303_{}", r + 1));
                }
                2 => {
                    v.push("tr808".into());
                    v.push("tr808f".into());
                    v.push("mix808".into());
                }
                _ => {
                    v.push("tr909".into());
                    v.push("tr909f".into());
                    v.push("mix909".into());
                }
            }
            v
        })
        .collect();
    for r in &rows {
        order.extend(r.iter().map(String::as_str));
    }
    order.extend(["pattern_s3m", "ondamoler", "mixs3m"]);
    for sec in order {
        let i = l
            .sections
            .iter()
            .position(|s| s == sec)
            .unwrap_or_else(|| panic!("no section {sec}"));
        let (part, x, y) = &l.backgrounds[i];
        let (w, h) = size(part);
        // the wood cheeks stretch over the kit strips' added height
        let h = if sec.starts_with("wood") {
            388.0
        } else if sec == "panel_bg" {
            PANEL_H
        } else {
            h
        };
        if sec == "logo" {
            row("logo", "transport", "logo", part, (*x, *y, w, h), "");
        } else {
            // the plugin's transport has its own background (task-201)
            let p = if sec == "transport" {
                "plugin=bg_transport_plugin"
            } else {
                ""
            };
            row(&format!("{sec}.bg"), sec, "bg", part, (*x, *y, w, h), p);
            // the drum rows' Pattern plate extends up through the kit
            // strip band as breathing plate (Elton 15/12)
            if sec == "pattern3" || sec == "pattern4" {
                row(
                    &format!("{sec}.ext"),
                    sec,
                    "plateext",
                    "-",
                    (*x, *y - KIT_STRIP_H, w, KIT_STRIP_H),
                    "color=2e3438",
                );
            }
        }
    }
    let (fw, fh) = size("focus_off");
    let (ax, _ay, aw, _ah) = ROW_AREA;
    for r in 0..4 {
        let i = l
            .sections
            .iter()
            .position(|s| *s == format!("focus{}", r + 1))
            .expect("a focus bar");
        let (_, x, y) = l.backgrounds[i];
        let sec = format!("pattern{}", r + 1);
        let p = format!("row={r} on=focus_on");
        row(
            &format!("{sec}.focus"),
            &sec,
            "focus",
            "focus_off",
            (x, y, fw, fh),
            &p,
        );
        let rect = (ax, row_band_top(r), aw, row_band_h(r));
        row(
            &format!("{sec}.row"),
            &sec,
            "row",
            "-",
            rect,
            &format!("row={r}"),
        );
    }
    // the 3-M4T1C row's focus bar and row area; the row has its own pattern column
    // now, so its focus bar sits at the pattern column's right edge, like the
    // other rows'
    let i = l
        .sections
        .iter()
        .position(|s| *s == "focus_s3m")
        .expect("a focus bar");
    let (_, fx, fy) = l.backgrounds[i];
    row(
        "pattern_s3m.focus",
        "pattern_s3m",
        "focus",
        "focus_off",
        (fx, fy, fw, fh),
        "row=4 on=focus_on",
    );
    row(
        "ondamoler.row",
        "ondamoler",
        "row",
        "-",
        (ax, row_band_top(4), aw, row_band_h(4)),
        "row=4",
    );
    // the 3-M4T1C's step strip, the hit area of its step keys' row: 16 cells of
    // 25.7 px from x 35.5, the 909's strip geometry spread, in the sampler's plate
    row(
        "ondamoler.strip",
        "ondamoler",
        "strip",
        "-",
        (
            90.0 + STEP_X0_S3M,
            661.0 + STEP_Y_S3M,
            16.0 * STEP_DX_S3M,
            16.8,
        ),
        "cells=16",
    );
    for c in &l.ctls {
        row(
            &c.id,
            &c.section,
            c.kind,
            &c.part,
            (c.x, c.y, c.w, c.h),
            &c.params,
        );
    }
    for (part, x, y) in &l.foregrounds {
        let (w, h) = size(part);
        let sec = part.strip_prefix("fg_").unwrap_or(part);
        row(&format!("{sec}.fg"), sec, "fg", part, (*x, *y, w, h), "");
    }
    // the drum machines: their step strips, instrument hit areas and selection marks
    let (o8, o9) = ((90.0, 413.0), (90.0, 546.0));
    let at = |o: (f32, f32), (x, y, w, h): (f32, f32, f32, f32)| (o.0 + x, o.1 + y, w, h);
    row(
        "tr808.strip",
        "tr808",
        "strip",
        "-",
        at(o8, STRIP_808),
        "cells=16",
    );
    row(
        "tr909.strip",
        "tr909",
        "strip",
        "-",
        at(o9, STRIP_909),
        "cells=16",
    );
    // the 808: the legend row (12 cells of 36.1 from x 12.2) and the upper labels (the slots
    // 3..7 from x 123.1); the 909: the legend row and the name row, AC to x 26, then BD..HT
    // 42 apart and RS..RC 21 apart (docs/ui_spec.md sections 6 and 7)
    let cells = |o: (f32, f32), segs: &[(f32, f32, u32)]| {
        let v: Vec<String> = segs
            .iter()
            .map(|(x, w, first)| format!("{}:{}:{first}", n(o.0 + x), n(*w)))
            .collect();
        format!("cells={} count=12", v.join(","))
    };
    let legend808 = cells(o8, &[(12.2, 36.1, 0)]);
    row(
        "tr808.legend",
        "tr808",
        "select",
        "-",
        at(o8, (12.2, 71.0, 433.2, 14.0)),
        &legend808,
    );
    let upper808 = cells(o8, &[(123.1, 36.1, 3)]);
    row(
        "tr808.upper",
        "tr808",
        "select",
        "-",
        at(o8, (123.1, 43.0, 180.5, 12.0)),
        &upper808,
    );
    let segs909 = format!(
        "{} open=1",
        cells(o9, &[(4.9, 26.9, 0), (31.8, 51.4, 1), (288.9, 25.7, 6)])
    );
    row(
        "tr909.legend",
        "tr909",
        "select",
        "-",
        at(o9, (4.9, 4.0, 438.2, 14.0)),
        &segs909,
    );
    row(
        "tr909.names",
        "tr909",
        "select",
        "-",
        at(o9, (31.8, 74.0, 411.3, 10.0)),
        &segs909,
    );
    let (lx, ly, lw, lh) = LEGEND_808;
    for (k, name) in NAMES_808.into_iter().enumerate() {
        let r = at(o8, (lx + 36.1 * k as f32, ly, lw, lh));
        let p = format!("slot={k} lit=lit808_{name} litsel=litsel808_{name}");
        row(
            &format!("tr808.mark_{name}"),
            "tr808",
            "mark",
            &format!("sel808_{name}"),
            r,
            &p,
        );
    }
    let (ux, uy, uw, uh) = UPPER_CHIP_808;
    for (k, name) in UPPER_808.into_iter().enumerate() {
        let r = at(o8, (ux + 36.1 * k as f32, uy, uw, uh));
        let p = format!("slot={k} upper=1 lit=lit808_{name} litsel=litsel808_{name}");
        row(
            &format!("tr808.mark_{name}"),
            "tr808",
            "mark",
            &format!("sel808_{name}"),
            r,
            &p,
        );
    }
    // the 909's chip labels show the selection only; its LEDs the selection and the lit voices
    for (i, name) in NAMES_909.into_iter().enumerate() {
        let (x, w, _) = chip_909(i);
        let sel = format!("sel909_{name}");
        let p = format!("slot={i} lit=- litsel={sel}");
        row(
            &format!("tr909.mark_{name}"),
            "tr909",
            "mark",
            &sel,
            at(o9, (x, 4.6, w, 9.2)),
            &p,
        );
    }
    for (i, name) in NAMES_909.into_iter().enumerate() {
        let (cx, cy) = led_909(i);
        let led = if i == 0 { "led909ac" } else { "led909" };
        let p = format!("slot={i} lit={led}_lit litsel={led}_lit");
        let r = at(o9, (cx - 2.5, cy - 2.5, 5.0, 5.0));
        row(
            &format!("tr909.led_{name}"),
            "tr909",
            "mark",
            &format!("{led}_on"),
            r,
            &p,
        );
    }
    // the sampler's row is the 707's row: its controls point at the 707's
    // parts (the standard 707 panel), not the 909's — the 707 is a rack
    // machine now, not a sampler dressed as one. The repoint happens in
    // `layout`, so the table below already carries it.
    s
}

/// The unified table, `layout.tsv`: the modern table with the sampler's row
/// repointed at the 707's parts, the 909's row at the 909's and the two 303
/// rows at the 303's — every machine in its RBR look at once, the geometry
/// the modern table's, so the app reads it the same way. A row whose part is
/// neither swapped nor kept fails loudly here, so a new control cannot slip
/// into the table unpainted. The 808's row stays the modern row's (there is
/// no RBR 808 yet).
pub fn tsv_unified(parts: &[Part], l: &Layout) -> String {
    let modern = tsv(parts, l);
    let mut out = String::with_capacity(modern.len());
    for (i, line) in modern.lines().enumerate() {
        if i == 0 {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let mut cols: Vec<String> = line.split('\t').map(str::to_string).collect();
        match cols[1].as_str() {
            "pattern_s3m" | "ondamoler" | "mixs3m" => swap_707(&mut cols),
            "pattern4" | "tr909" | "tr909f" | "mix909" => swap_909(&mut cols),
            "pattern1" | "pattern2" | "tb303_1" | "tb303_2" | "mix303_1" | "mix303_2" => {
                swap_303(&mut cols)
            }
            "pattern3" | "tr808" | "tr808f" | "mix808" => swap_808(&mut cols),
            "master" | "mixer1" | "mixer2" | "mixer3" | "mixer4" | "pcf" | "delay" | "dist"
            | "comp" => swap_fx(&mut cols),
            "transport" => swap_transport(&mut cols),
            _ => {}
        }
        out.push_str(&cols.join("\t"));
        out.push('\n');
    }
    out
}

/// Repoint one sampler row at the 707's parts (in place: the part column and
/// the `on`/`off` parameters). Delegates to `map_707`, so it is idempotent:
/// a row already at the 707's parts is kept. Panics on a sampler part the
/// unified table does not know, so the generator fails loudly instead of
/// shipping an unpainted row.
fn swap_707(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    let params = cols.get(8).cloned().unwrap_or_default();
    let (new_part, new_params) = map_707(&id, &part, &params);
    cols[3] = new_part;
    if new_params.is_empty() {
        cols.truncate(8);
    } else if cols.len() < 9 {
        cols.push(new_params);
    } else {
        cols[8] = new_params;
    }
}

/// Map one sampler control at the 707's parts: (part, params) in, (part,
/// params) out. A part the 707 does not know panics, so the generator fails
/// loudly instead of shipping an unpainted row. A part already at the 707's
/// is kept: the map is idempotent.
fn map_707(id: &str, part: &str, params: &str) -> (String, String) {
    if part.contains("707") {
        return (part.to_string(), params.to_string());
    }
    match (id, part) {
        ("pattern_s3m.bg", "bg_pattern_5") => ("bg_pattern_707".into(), String::new()),
        ("ondamoler.bg", "bg_ondamoler") => ("bg_ondamoler_707".into(), String::new()),
        ("mixs3m.bg", "bg_mixs3m") => ("bg_mixs3m_707".into(), String::new()),
        (_, "seg_0..9,seg_blank") => ("lcd707_0..9,lcd707_blank".into(), String::new()),
        ("mixs3m.dist_label", "mixlbl_dist") => ("mixlbl707_dist".into(), String::new()),
        ("mixs3m.comp_label", "mixlbl_comp") => ("mixlbl707_comp".into(), String::new()),
        (_, "step909_0") => {
            let p = params
                .replace("step909_1", "step707_1")
                .replace("step909_0", "step707_0");
            ("step707_0".into(), p)
        }
        (_, "knob_909") => {
            // the LEVEL row's pointer in the lane's color, the TUNE/DEC/FLAM
            // rows' white
            let knob = match id {
                "ondamoler.accent" | "ondamoler.bd_level" => "knob_707o",
                "ondamoler.sd_level" | "ondamoler.rs_level" | "ondamoler.cp_level" => "knob_707y",
                "ondamoler.lt_level" | "ondamoler.mt_level" | "ondamoler.ht_level" => "knob_707g",
                "ondamoler.hh_level" | "ondamoler.cc_level" | "ondamoler.rc_level" => "knob_707b",
                _ => "knob_707",
            };
            (knob.into(), params.to_string())
        }
        _ if let Some(rest) = part.strip_prefix("pat_btn_") => {
            (format!("pat707_{rest}"), params.to_string())
        }
        _ if let Some(rest) = part.strip_prefix("bank_btn_") => {
            (format!("bank707_{rest}"), params.to_string())
        }
        _ if [
            "-",
            "focus_off",
            "power_pat_on",
            "toggle_shuffle_off",
            "arrow_inc_rest",
            "arrow_dec_rest",
            "btn_pill_17x10_rest",
            "knob_22",
            "fader_track",
            "knob_small",
            "power_14x14_off",
            "solo_14x14_off",
            "meter_8x12_2",
            "mixc_off",
        ]
        .contains(&part) =>
        {
            (part.to_string(), params.to_string())
        }
        _ => panic!("the 707 map does not know the sampler part {part} ({id})"),
    }
}

/// The knob design index for a design name: the `KNOBS` table has no by-name
/// lookup (panics on an unknown name).
fn knob_design(name: &str) -> usize {
    KNOBS
        .iter()
        .position(|k| k.name == name)
        .unwrap_or_else(|| panic!("unknown knob design {name}"))
}

/// Repoint the sampler's rows (`pattern_s3m`, `ondamoler`, `mixs3m`) at the
/// 707's parts, in place over a built layout: the 707 is a rack machine now,
/// so the modern panel carries its parts everywhere — the layout table, the
/// composed `panel.svg`, and the generator the app's layout tests compare
/// against all read the same row.
fn repoint_707_layout(l: &mut Layout) {
    for (i, (name, _, _)) in l.backgrounds.iter_mut().enumerate() {
        let sec = l.sections[i].clone();
        if matches!(sec.as_str(), "pattern_s3m" | "ondamoler" | "mixs3m") {
            let (mapped, _) = map_707(&format!("{sec}.bg"), name, "");
            *name = mapped;
        }
    }
    for c in &mut l.ctls {
        if !matches!(c.section.as_str(), "pattern_s3m" | "ondamoler" | "mixs3m") {
            continue;
        }
        let (part, params) = map_707(&c.id, &c.part, &c.params);
        c.part = part;
        c.params = params;
        if let Extra::Knob { design, .. } = &mut c.extra {
            *design = knob_design(&c.part);
        }
    }
}

/// Repoint one 909 row at the 909's parts (in place: the part column and the
/// `on`/`off` parameters). Panics on a 909 part the unified table does not know, so
/// the generator fails loudly instead of shipping an unpainted row.
fn swap_909(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    let params = cols.get(8).cloned().unwrap_or_default();
    let set = |cols: &mut Vec<String>, part: &str, params: &str| {
        cols[3] = part.to_string();
        if params.is_empty() {
            cols.truncate(8);
        } else if cols.len() < 9 {
            cols.push(params.to_string());
        } else {
            cols[8] = params.to_string();
        }
    };
    match (id.as_str(), part.as_str()) {
        ("pattern4.bg", "bg_pattern_4") => set(cols, "bg_pattern_909", ""),
        ("tr909.bg", "bg_tr909") => set(cols, "bg_tr909_909", ""),
        ("tr909f.bg", "bg_tr909_flip") => set(cols, "bg_tr909_flip_909", ""),
        ("mix909.bg", "bg_mix909") => set(cols, "bg_mix909_909", ""),
        (_, "seg_0..9,seg_blank") => set(cols, "lcd909_0..9,lcd909_blank", ""),
        (_, "knob_909") => {
            // the LEVEL row's pointer in the lane's color, the TUNE/DEC/FLAM
            // rows' and the FLIP face's PAN knobs' white; the FLIP PAN knobs
            // (pan1..pan11, BD..RC) take their voice's color
            let knob = match id.as_str() {
                "tr909.ac_level" | "tr909.bd_level" | "tr909f.pan1" => "knob_909o",
                "tr909.sd_level" | "tr909.rs_level" | "tr909.cp_level" | "tr909f.pan2"
                | "tr909f.pan6" | "tr909f.pan7" => "knob_909y",
                "tr909.lt_level" | "tr909.mt_level" | "tr909.ht_level" | "tr909f.pan3"
                | "tr909f.pan4" | "tr909f.pan5" => "knob_909g",
                "tr909.hh_level" | "tr909.cc_level" | "tr909.rc_level" | "tr909f.pan8"
                | "tr909f.pan9" | "tr909f.pan10" | "tr909f.pan11" => "knob_909b",
                _ => "knob_909w",
            };
            set(cols, knob, &params);
        }
        _ if let Some(rest) = part.strip_prefix("step909_") => {
            let p = params
                .replace("step909_1", "step909r_1")
                .replace("step909_0", "step909r_0");
            set(cols, &format!("step909r_{rest}"), &p);
        }
        _ if let Some(rest) = part.strip_prefix("pat_btn_") => {
            set(cols, &format!("pat909_{rest}"), &params);
        }
        _ if let Some(rest) = part.strip_prefix("bank_btn_") => {
            set(cols, &format!("bank909_{rest}"), &params);
        }
        _ if let Some(rest) = part.strip_prefix("mixlbl_") => {
            set(cols, &format!("mixlbl909_{rest}"), &params);
        }
        _ if part.strip_prefix("sel909_").is_some() => {}
        _ if [
            "-",
            "focus_off",
            "power_pat_on",
            "toggle_shuffle_off",
            "arrow_inc_rest",
            "arrow_dec_rest",
            "btn909_prev_rest",
            "btn909_next_rest",
            "btn909_list_rest",
            "knob_22",
            "fader_track",
            "knob_small",
            "power_14x14_off",
            "solo_14x14_off",
            "meter_8x12_3",
            "mixc_off",
            "toggle_flam_on",
            "flip909_off",
            "flip909lamp_on",
            "drum909mute_off",
            "drum909solo_off",
            "led909_on",
            "led909ac_on",
            "sel_22x14",
        ]
        .contains(&part.as_str()) => {}
        _ => panic!("the unified table does not know the 909 part {part} ({id})"),
    }
}

/// Repoint one 303 row at the RBR 303 skin's parts (in place: the part column
/// and the `on`/`off` parameters). Panics on a 303 part the unified table
/// does not know, so the generator fails loudly instead of shipping an unpainted row.
fn swap_303(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    let params = cols.get(8).cloned().unwrap_or_default();
    let set = |cols: &mut Vec<String>, part: &str, params: &str| {
        cols[3] = part.to_string();
        if params.is_empty() {
            cols.truncate(8);
        } else if cols.len() < 9 {
            cols.push(params.to_string());
        } else {
            cols[8] = params.to_string();
        }
    };
    match (id.as_str(), part.as_str()) {
        ("pattern1.bg", "bg_pattern_1") | ("pattern2.bg", "bg_pattern_2") => {
            set(cols, "bg_pattern_303", "")
        }
        ("tb303_1.bg", "bg_tb303") | ("tb303_2.bg", "bg_tb303") => {
            set(cols, "bg_tb303_orb_303", "");
            // the ORB face ends at the MIX column (x=538), not under it
            cols[6] = "448".to_string();
        }
        ("mix303_1.bg", "bg_mix303") | ("mix303_2.bg", "bg_mix303") => {
            set(cols, "bg_mix303_303", "")
        }
        (_, "seg_0..9,seg_blank") => set(cols, "lcd303_0..9,lcd303_blank", ""),
        _ if let Some(rest) = part.strip_prefix("pat_btn_") => {
            set(cols, &format!("pat303_{rest}"), &params);
        }
        _ if let Some(rest) = part.strip_prefix("bank_btn_") => {
            set(cols, &format!("bank303_{rest}"), &params);
        }
        _ if let Some(rest) = part.strip_prefix("mixlbl_") => {
            set(cols, &format!("mixlbl303_{rest}"), &params);
        }
        // the 303's body keeps its knobs, LFO, wave switch, step LEDs, piano keys
        // and their LEDs, the RNDM / pitch / clear pills; its face is the ORB
        // 303 face on the Modern cream plate (the repoint above), keeping the
        // Modern identity colors. The pattern plates'
        // power and shuffle toggles and arrows, the MIX columns' LEDs, meter, pan
        // knob, fader, small knobs and C key
        _ if [
            "-",
            "focus_off",
            "power_pat_on",
            "power_pat_off",
            "toggle_shuffle_off",
            "toggle_shuffle_on",
            "arrow_inc_rest",
            "arrow_dec_rest",
            "switch_wave_0",
            "switch_wave_1",
            "knob_lfo",
            "knob_303",
            "lfo_mode_00",
            "stepled_on",
            "btn_rndm_rest",
            "led_8_off",
            "led_8_on",
            "btn_pitch_rest",
            "btn_clear_rest",
            "key_white_rest",
            "key_black_rest",
            "btn_flag_rest",
            "power_14x14_off",
            "solo_14x14_off",
            "meter_8x12_5",
            "meter_8x12_6",
            "knob_22",
            "fader_track",
            "knob_small",
            "mixc_off",
        ]
        .contains(&part.as_str()) => {}
        _ => panic!("the unified table does not know the 303 part {part} ({id})"),
    }
}

/// Repoint one 808 row at the 808's parts (in place: the part column and the
/// `on`/`off` parameters). Panics on a 808 part the unified table does not know, so
/// the generator fails loudly instead of shipping an unpainted row.
fn swap_808(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    let params = cols.get(8).cloned().unwrap_or_default();
    let set = |cols: &mut Vec<String>, part: &str, params: &str| {
        cols[3] = part.to_string();
        if params.is_empty() {
            cols.truncate(8);
        } else if cols.len() < 9 {
            cols.push(params.to_string());
        } else {
            cols[8] = params.to_string();
        }
    };
    match (id.as_str(), part.as_str()) {
        ("pattern3.bg", "bg_pattern_3") => set(cols, "bg_pattern_808", ""),
        ("tr808.bg", "bg_tr808") => set(cols, "bg_tr808_808", ""),
        ("tr808f.bg", "bg_tr808_flip") => set(cols, "bg_tr808_flip_808", ""),
        (_, "seg_0..9,seg_blank") => set(cols, "lcd808_0..9,lcd808_blank", ""),
        _ if let Some(rest) = part.strip_prefix("pat_btn_") => {
            set(cols, &format!("pat808_{rest}"), &params);
        }
        _ if let Some(rest) = part.strip_prefix("bank_btn_") => {
            set(cols, &format!("bank808_{rest}"), &params);
        }
        // the 808's body keeps its knobs, step keys, switches, selectors, lamps
        // and its MIX column's face (already the light one): only the pattern
        // plate, the machine's faces and the steps display change
        _ if part.starts_with("step808_")
            || part.starts_with("sel808_")
            || part.starts_with("drum808")
            || part.starts_with("switch_808_")
            || part.starts_with("flip808")
            || [
                "-",
                "focus_off",
                "power_pat_on",
                "toggle_shuffle_off",
                "arrow_inc_rest",
                "arrow_dec_rest",
                "btn808_prev_rest",
                "btn808_next_rest",
                "btn808_list_rest",
                "bg_mix808_808",
                "knob_808_red",
                "knob_808_white",
                "flip_off",
                "fg_tr808",
                "sel_22x14",
                "power_14x14_off",
                "solo_14x14_off",
                "meter_8x12_8",
                "knob_22",
                "fader_track",
                "knob_small",
            ]
            .contains(&part.as_str()) => {}
        _ => panic!("the unified table does not know the 808 part {part} ({id})"),
    }
}

/// Repoint the top strip's effects at the cream faces (in place: the part
/// column). Panics on an effects part the unified table does not know, so the
/// generator fails loudly instead of shipping an unpainted effect.
fn swap_fx(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    // the effects' repoints are all backgrounds and captions: no parameters
    // to carry, so the row truncates to its eight columns
    let set = |cols: &mut Vec<String>, part: &str| {
        cols[3] = part.to_string();
        cols.truncate(8);
    };
    match (id.as_str(), part.as_str()) {
        ("master.bg", "bg_master") => set(cols, "bg_master_707"),
        ("mixer1.bg", "bg_mixer_1") => set(cols, "bg_mixer_707_1"),
        ("mixer2.bg", "bg_mixer_2") => set(cols, "bg_mixer_707_2"),
        ("mixer3.bg", "bg_mixer_3") => set(cols, "bg_mixer_707_3"),
        ("mixer4.bg", "bg_mixer_4") => set(cols, "bg_mixer_707_4"),
        ("pcf.bg", "bg_pcf") => set(cols, "bg_pcf_707"),
        ("pcf.fg", "fg_pcf") => set(cols, "fg_pcf_707"),
        ("delay.bg", "bg_delay") => set(cols, "bg_delay_707"),
        ("dist.bg", "bg_dist") => set(cols, "bg_dist_707"),
        ("comp.bg", "bg_comp") => set(cols, "bg_comp_707"),
        // the effects keep their controls, meters, switches, lamps and
        // displays: only the plates and the PCF's fader captions change
        _ if part.starts_with("meter_")
            || part.starts_with("mixsw_")
            || part.starts_with("gr_led_")
            || [
                "-",
                "fader_track",
                "knob_gray",
                "power_mix_on",
                "power_fx_on",
                "switch_fx_1",
                "seg_0..9,seg_blank",
                "arrow_inc_rest",
                "arrow_dec_rest",
            ]
            .contains(&part.as_str()) => {}
        _ => panic!("the unified table does not know the effects part {part} ({id})"),
    }
}

/// Repoint the transport at the cream faces (in place: the part column and the
/// `on`/`off` parameters). Panics on a transport part the unified table does
/// not know, so the generator fails loudly instead of shipping an unpainted bar.
fn swap_transport(cols: &mut Vec<String>) {
    let id = cols[0].clone();
    let part = cols[3].clone();
    let params = cols.get(8).cloned().unwrap_or_default();
    let set = |cols: &mut Vec<String>, part: &str, params: &str| {
        cols[3] = part.to_string();
        if params.is_empty() {
            cols.truncate(8);
        } else if cols.len() < 9 {
            cols.push(params.to_string());
        } else {
            cols[8] = params.to_string();
        }
    };
    match (id.as_str(), part.as_str()) {
        // the plugin keeps the dark background: the param carries it
        ("transport.bg", "bg_transport") => set(cols, "bg_transport_707", &params),
        ("logo", "logo") => set(cols, "logo_707", ""),
        // the transport keeps its knob, displays, arrows, switch, keys and loop
        // toggle: only the plate and the wordmark change
        _ if [
            "knob_gray",
            "seg_0..9,seg_blank",
            "arrow_inc_rest",
            "arrow_dec_rest",
            "switch_mode_1",
            "btn_play_lit",
            "btn_stop_rest",
            "btn_rewind_rest",
            "btn_ff_rest",
            "btn_record_rest",
            "toggle_loop_on",
        ]
        .contains(&part.as_str()) => {}
        _ => panic!("the unified table does not know the transport part {part} ({id})"),
    }
}

/// The whole panel as one SVG (the demo state), 624 x 776 panel pixels.
pub fn compose(parts: &[Part], l: &Layout) -> String {
    let by: HashMap<&str, &Part> = parts.iter().map(|p| (p.name.as_str(), p)).collect();
    let get = |name: &str| {
        *by.get(name)
            .unwrap_or_else(|| panic!("missing part {name}"))
    };
    let mut s = Svg::new();
    s.rect(0.0, 0.0, PANEL_W, PANEL_H, 0.0, SEAM);
    // the demo panel shows FLIP off: a FLIP face's background and controls never
    // compose over its machine's (the app swaps the background and hides the
    // face's controls while FLIP is on)
    for ((name, x, y), sec) in l.backgrounds.iter().zip(&l.sections) {
        if sec == "tr808f" || sec == "tr909f" {
            continue;
        }
        s.g_at(*x, *y).raw(&get(name).body).end_g();
    }
    for c in &l.ctls {
        if c.section == "tr808f" || c.section == "tr909f" {
            continue;
        }
        match &c.extra {
            Extra::Plain => {
                // `area` is the click area, not a part; the 707's `lcd`
                // and `slider` are painted by the skin, no part either
                if c.kind == "kitstrip" {
                    s.rect(c.x, c.y, c.w, c.h, 0.0, "#3a3f3d");
                } else if c.kind != "area" && c.kind != "lcd" && c.kind != "slider" {
                    s.g_at(c.x, c.y).raw(&get(&c.part).body).end_g();
                }
            }
            Extra::Knob { design, v } => {
                let k = &KNOBS[*design];
                s.g_at(c.x, c.y);
                // the sprite knobs carry their pointer in the 65 frames (knob_909s): the
                // frame index follows the same sweep the app paints by
                if k.name == "knob_909s" {
                    // the frame's native 50 x 50 scales to the knob's rectangle
                    let i = (v * 64.0).round().clamp(0.0, 64.0) as usize;
                    s.raw(&format!(
                        r#"<g transform="scale({})">{}"#,
                        n(k.w / 50.0),
                        get(&format!("knob_909s_{i}")).body
                    ));
                    s.raw("</g>");
                    s.end_g();
                } else {
                    s.raw(&get(&format!("{}_body", k.name)).body);
                    let a = -KNOB_SWEEP + v * 2.0 * KNOB_SWEEP;
                    s.g_rotate(a, k.cx, k.cy);
                    s.raw(&get(&format!("{}_pointer", k.name)).body);
                    s.end_g().end_g();
                }
            }
            Extra::Fader { v } => {
                s.g_at(c.x, c.y).raw(&get("fader_track").body).end_g();
                s.g_at(c.x, c.y + (1.0 - v) * 43.0)
                    .raw(&get("fader_handle").body)
                    .end_g();
            }
            Extra::Digits { n: count, text } => {
                // the digit frames come from the control's part range
                // (`seg_0..9,seg_blank`, the 707's `lcd707_0..9,lcd707_blank`),
                // the same range the app's display reads
                let mut spec = c.part.split(',');
                let prefix = spec.next().unwrap_or("").trim_end_matches("0..9");
                let blank = spec.next().unwrap_or("-");
                let chars: Vec<char> = text.chars().collect();
                let x0 = c.x + (c.w - 9.0 * *count as f32) / 2.0;
                for i in 0..*count {
                    let ch = chars.get(i).copied().unwrap_or(' ');
                    let name = if ch == ' ' {
                        blank.to_string()
                    } else {
                        format!("{prefix}{ch}")
                    };
                    s.g_at(x0 + 9.0 * i as f32, c.y)
                        .raw(&get(&name).body)
                        .end_g();
                }
            }
        }
    }
    for (name, x, y) in l.foregrounds.iter().chain(&l.overlays) {
        s.g_at(*x, *y).raw(&get(name).body).end_g();
    }
    let (w, h) = (n(PANEL_W), n(PANEL_H));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
         viewBox=\"0 0 {w} {h}\">{}{}</svg>\n",
        defs_for(&s.s),
        s.s
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 707 variant's table: the same controls in the same places, only the
    /// sampler's row repointed at the 707's parts, and every part it names
    /// exists.
    /// The unified table: the same controls in the same places, only the
    /// 909's row at the 909's and the two 303 rows at the 303's, the 808's
    /// row at the 808's, the top strip's effects at the cream faces and the
    /// transport at the cream faces, and every part it names exists.
    /// The 707's row is already the 707's in the modern table (the
    /// 707-padrão merge builds it natively in `layout()`), so the unified
    /// table repoints nothing there — `swapped[0]` must be 0, and the 707
    /// parts are still asserted present below.
    /// The 303's body keeps its six big knobs and its piano (its plate is the
    /// cream one now, not the industrial one).
    #[test]
    fn the_unified_table_repoints_only_the_rbr_rows() {
        let parts = crate::parts::all_parts();
        let l = layout(&parts);
        let modern = tsv(&parts, &l);
        let unified = tsv_unified(&parts, &l);
        let names: std::collections::HashSet<&str> =
            parts.iter().map(|p| p.name.as_str()).collect();
        let expand = |part: &str| -> Vec<String> {
            part.split(',')
                .flat_map(|item| {
                    if let Some((prefix, _)) = item.split_once("..") {
                        let base = &prefix[..prefix.len() - 1];
                        (0..=9).map(|d| format!("{base}{d}")).collect()
                    } else {
                        vec![item.to_string()]
                    }
                })
                .collect()
        };
        assert_eq!(modern.lines().count(), unified.lines().count());
        let mut swapped = [0; 6];
        for (m, v) in modern.lines().zip(unified.lines()) {
            let mc: Vec<&str> = m.split('\t').collect();
            let vc: Vec<&str> = v.split('\t').collect();
            assert_eq!(mc.len(), vc.len(), "{m} vs {v}");
            let set = match mc[1] {
                "pattern_s3m" | "ondamoler" | "mixs3m" => Some(0),
                "pattern4" | "tr909" | "tr909f" | "mix909" => Some(1),
                "pattern1" | "pattern2" | "tb303_1" | "tb303_2" | "mix303_1" | "mix303_2" => {
                    Some(2)
                }
                "pattern3" | "tr808" | "tr808f" | "mix808" => Some(3),
                "master" | "mixer1" | "mixer2" | "mixer3" | "mixer4" | "pcf" | "delay" | "dist"
                | "comp" => Some(4),
                "transport" => Some(5),
                _ => None,
            };
            if let Some(set) = set {
                assert_eq!(mc[..3], vc[..3], "{m} vs {v}");
                if mc[0].starts_with("tb303") && mc[0].ends_with(".bg") {
                    assert_eq!(vc[6], "448", "{m} vs {v}");
                } else {
                    assert_eq!(mc[4..8], vc[4..8], "{m} vs {v}");
                }
                if mc[3] != vc[3] {
                    swapped[set] += 1;
                }
                // a knob's part is its design: the set holds `<part>_body` and
                // `<part>_pointer` (the LFO knobs too); a display's part is a
                // range of digit frames
                match mc[2] {
                    "knob" | "lfoknob" => {
                        for suffix in ["_body", "_pointer"] {
                            let p = format!("{}{suffix}", vc[3]);
                            assert!(names.contains(p.as_str()), "{p} in {v}");
                        }
                    }
                    "display" => {
                        for p in expand(vc[3]) {
                            assert!(names.contains(p.as_str()), "{p} in {v}");
                        }
                    }
                    _ => {
                        if vc[3] != "-" {
                            assert!(names.contains(vc[3]), "{} in {v}", vc[3]);
                        }
                    }
                }
            } else {
                assert_eq!(m, v, "{m} vs {v}");
            }
        }
        // the 707's row is already the 707's in the modern table, so the
        // unified table repoints nothing there (see the doc above)
        assert_eq!(swapped[0], 0, "707 swapped {} rows", swapped[0]);
        assert!(swapped[1] > 50, "909 swapped {} rows", swapped[1]);
        assert!(swapped[2] > 50, "303 swapped {} rows", swapped[2]);
        assert!(swapped[3] > 10, "808 swapped {} rows", swapped[3]);
        assert!(swapped[4] > 5, "effects swapped {} rows", swapped[4]);
        assert!(swapped[5] == 2, "transport swapped {} rows", swapped[5]);
        for part in [
            "bg_pattern_707",
            "bg_ondamoler_707",
            "bg_mixs3m_707",
            "knob_707",
            "step707_0",
            "pat707_1_on",
            "bank707_A_on",
            "lcd707_0..9,lcd707_blank",
            "bg_pattern_909",
            "bg_tr909_909",
            "bg_tr909_flip_909",
            "bg_mix909_909",
            "knob_909o",
            "knob_909w",
            "step909r_0",
            "pat909_2_on",
            "bank909_A_on",
            "lcd909_0..9,lcd909_blank",
            "mixlbl909_dist",
            "bg_pattern_303",
            "bg_tb303_orb_303",
            "bg_mix303_303",
            "pat303_1_on",
            "bank303_A_on",
            "lcd303_0..9,lcd303_blank",
            "mixlbl303_dist",
            "mixlbl303_rvrb",
            "bg_pattern_808",
            "bg_tr808_808",
            "bg_tr808_flip_808",
            "pat808_1_on",
            "bank808_A_on",
            "lcd808_0..9,lcd808_blank",
            "bg_master_707",
            "bg_mixer_707_1",
            "bg_pcf_707",
            "fg_pcf_707",
            "bg_delay_707",
            "bg_dist_707",
            "bg_comp_707",
            "bg_transport_707",
            "logo_707",
        ] {
            assert!(unified.contains(part), "{part} in the unified table");
        }
        // the 303's body is the unified table's too: the ORB face on the
        // Modern cream plate, the same six big knobs, the same piano
        for part in ["bg_tb303_orb_303", "knob_303", "key_white_rest"] {
            assert!(unified.contains(part), "{part} in the unified table");
        }
    }

    /// Every section the layout builds belongs to exactly one row or to the header.
    #[test]
    fn every_section_has_its_row() {
        let parts = crate::parts::all_parts();
        let l = layout(&parts);
        let mut sections: Vec<&str> = l.sections.iter().map(String::as_str).collect();
        sections.sort_unstable();
        sections.dedup();
        let rows: Vec<usize> = sections.iter().filter_map(|s| row_of_section(s)).collect();
        // the five rows, each with its pattern and focus sections and its MIX
        // column; the 808 and the 909 also have their flip (kit) sections
        assert_eq!(rows.iter().filter(|r| **r == 0).count(), 4);
        assert_eq!(rows.iter().filter(|r| **r == 1).count(), 4);
        assert_eq!(rows.iter().filter(|r| **r == 2).count(), 5);
        assert_eq!(rows.iter().filter(|r| **r == 3).count(), 5);
        assert_eq!(rows.iter().filter(|r| **r == 4).count(), 4);
        // the header: the wood (two 370 tiles per rail), the transport, the wordmark
        // and the top strip
        for s in [
            "wood_left_1",
            "wood_left_2",
            "wood_right_1",
            "wood_right_2",
            "transport",
            "logo",
            "master",
            "mixer1",
            "mixer2",
            "mixer3",
            "mixer4",
            "pcf",
            "delay",
            "dist",
            "comp",
        ] {
            assert_eq!(row_of_section(s), None, "{s}");
        }
        assert_eq!(ROW_TOP, 165.0);
        assert_eq!(ROW_COUNT, 5);
        assert_eq!(ROW_H, 115.0);
    }
    /// Anti-overflow gate (Elton, 15/12/2026, 303 buttons over the
    /// FX/Mixer column): no 303 control crosses into the MIX column
    /// (x=538) and nothing leaves the panel.
    #[test]
    fn no_control_overflows_its_column_or_the_panel() {
        let parts = crate::parts::all_parts();
        let l = layout(&parts);
        for line in tsv_unified(&parts, &l).lines().skip(1) {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 8 {
                continue;
            }
            let (x, w): (f32, f32) = (c[4].parse().unwrap(), c[6].parse().unwrap());
            assert!(x >= 0.0 && x + w <= 624.5, "{} ends at {}", c[0], x + w);
            if c[1].starts_with("tb303") {
                assert!(
                    x + w <= 538.5,
                    "{} crosses MIX column: ends {}",
                    c[0],
                    x + w
                );
            }
        }
    }
}
