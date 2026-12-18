//! One machine of a song: what a single-machine plugin loads (suite plan §2, D7).
//!
//! A single-machine plugin loads only its own machine from a song file: the other
//! machines' patterns are emptied (length 0, which the frame plays as silence) and
//! their mixer channels muted, and the file bytes are preserved — the filter applies
//! to the song the engine loads, never to the file (§4.3: the song round-trips byte
//! for byte). A 303 plugin asks which 303 to load when the song has two (D7: always
//! ask with two or more instances of the kind, the first pre-selected); a song with
//! one instance of the kind loads straight in.

/// The machine a single-machine plugin is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tb303,
    Tr808,
    Tr909,
    Sampler,
}

impl Kind {
    /// The kind's name in the picker and in the plugin's title.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Tb303 => "303",
            Kind::Tr808 => "808",
            Kind::Tr909 => "909",
            Kind::Sampler => "707",
        }
    }

    /// The kind as the song file's RACK chunk names it.
    fn rack(self) -> rbs::RackKind {
        match self {
            Kind::Tb303 => rbs::RackKind::Tb303,
            Kind::Tr808 => rbs::RackKind::Tr808,
            Kind::Tr909 => rbs::RackKind::Tr909,
            Kind::Sampler => rbs::RackKind::Sampler,
        }
    }
}

/// One instance of a kind: the song file's built-in machine, or an extra module of
/// that kind in the RACK chunk (its module id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Single {
    Fixed(usize),
    Module(u32),
}

impl Single {
    /// The instance as the state saves it (`fixed:1`, `module:7`): the picked
    /// 303-1/303-2 (or module) survives a state save and restore.
    pub fn to_state(self) -> String {
        match self {
            Single::Fixed(i) => format!("fixed:{i}"),
            Single::Module(id) => format!("module:{id}"),
        }
    }

    /// The instance a state saved ([`Single::to_state`]); `None` for anything
    /// else (an old state has no such key at all).
    pub fn from_state(s: &str) -> Option<Single> {
        if let Some(i) = s.strip_prefix("fixed:") {
            i.parse().ok().map(Single::Fixed)
        } else if let Some(id) = s.strip_prefix("module:") {
            id.parse().ok().map(Single::Module)
        } else {
            None
        }
    }

    /// The instance's name in the picker: `303-1`, `303-2`, or the module's id.
    pub fn name(self, kind: Kind) -> String {
        match self {
            Single::Fixed(i) => match kind {
                Kind::Tb303 => format!("303-{}", i + 1),
                _ => kind.name().to_string(),
            },
            Single::Module(id) => format!("{} (module {id})", kind.name()),
        }
    }
}

/// What loading `song` into a plugin of `kind` does (D7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Load this instance straight in: the song has one of the kind.
    Load(Single),
    /// Ask which instance, the first pre-selected: the song has two or more.
    Ask(Vec<Single>),
}

/// The instances of `kind` in `song`, in order: the 303 always has its two (the song
/// file's two 303s); the drums and the sampler have one, plus one per extra module of
/// that kind in the RACK chunk.
pub fn instances_of(kind: Kind, song: &rbs::Song) -> Vec<Single> {
    match kind {
        Kind::Tb303 => vec![Single::Fixed(0), Single::Fixed(1)],
        _ => {
            let mut instances = vec![Single::Fixed(0)];
            if let Some(rack) = &song.rack {
                for entry in &rack.entries {
                    if entry.kind == kind.rack() {
                        instances.push(Single::Module(entry.id));
                    }
                }
            }
            instances
        }
    }
}

/// What loading `song` into a plugin of `kind` does (D7): ask which instance when
/// the song has two or more of the kind, the first pre-selected; load straight in
/// otherwise.
pub fn pick(kind: Kind, song: &rbs::Song) -> Pick {
    let instances = instances_of(kind, song);
    if instances.len() > 1 {
        Pick::Ask(instances)
    } else {
        Pick::Load(instances[0])
    }
}

/// What loading a ReBirth 1.x song into a plugin of `kind` does (D7): a 1.x song has no
/// rack modules, so the fixed instances only — the 303 asks, the others load straight in.
pub fn pick_fixed(kind: Kind) -> Pick {
    match kind {
        Kind::Tb303 => Pick::Ask(vec![Single::Fixed(0), Single::Fixed(1)]),
        _ => Pick::Load(Single::Fixed(0)),
    }
}

/// The song row the instance plays: the panel row a fixed single-machine plugin shows
/// alone (Fase 1b) and the Converter's `only` (suite plan §6.1). The 303s are rows 0/1,
/// the drums row 2, the sampler row 4 (its track is named, with no device notes).
/// `None`: the full rack — the rack itself, and a module single, whose module is no
/// fixed row.
pub fn focus_row(kind: Kind, instance: Single) -> Option<usize> {
    match (kind, instance) {
        (Kind::Tb303, Single::Fixed(i)) if i < 2 => Some(i),
        (Kind::Tr808, Single::Fixed(_)) => Some(2),
        (Kind::Tr909, Single::Fixed(_)) => Some(3),
        (Kind::Sampler, Single::Fixed(_)) => Some(4),
        _ => None,
    }
}

/// The row a single-machine plugin of `kind` shows when its picked instance is
/// `instance`: the picked instance's row, or — with no instance picked yet (the
/// first open, and after File > New, which clears the pick) — the kind's first
/// fixed instance (303-1, the 808, the 909, the sampler). So the single shows
/// only its own machine from the first open and after New, not the full rack.
/// `None`: the full rack — a module single, whose module is no fixed row.
pub fn focus_row_or_default(kind: Kind, instance: Option<Single>) -> Option<usize> {
    match instance {
        Some(i) => focus_row(kind, i),
        None => focus_row(kind, Single::Fixed(0)),
    }
}

/// The new song's template patterns filtered to the single: only the picked
/// instance's row keeps its template, the other rows' arrays are emptied
/// (zeroed, length 0 = silence), so File > New in a single never sounds the
/// other machines. The rack (`kind` None) and a module single (no fixed row)
/// keep the template whole; the sampler single keeps no template row (the
/// template has no sampler patterns) and silences the four fixed rows.
pub fn filter_template(
    mut patterns: [Vec<u8>; 4],
    kind: Option<Kind>,
    instance: Option<Single>,
) -> [Vec<u8>; 4] {
    let Some(kind) = kind else {
        return patterns;
    };
    if matches!(instance, Some(Single::Module(_))) {
        return patterns;
    }
    let keep = focus_row_or_default(kind, instance);
    for (r, p) in patterns.iter_mut().enumerate() {
        if Some(r) != keep {
            p.iter_mut().for_each(|b| *b = 0);
        }
    }
    patterns
}

/// A pattern with no length: the frame plays it as silence (frame/mod.rs: the step
/// function also handles a pattern of no length).
fn empty_303() -> rbs::Pattern303 {
    rbs::Pattern303 {
        shuffle: 0,
        length: 0,
        steps: [rbs::Step303 {
            note: 0,
            slide: 0,
            accent: 0,
            up: 0,
            down: 0,
            rest: 1,
            flags_hi: 0,
        }; 16],
    }
}

/// A drum pattern with no length: silence, as above.
fn empty_drum() -> rbs::PatternDrum {
    rbs::PatternDrum {
        shuffle: 0,
        length: 0,
        steps: [[0; 12]; 16],
    }
}

/// The song with only `instance` of `kind` left in it: every other machine's patterns
/// are emptied and its mixer channel muted, so it neither sounds nor shows in the
/// editor; the sampler's patterns are emptied the same way when it is not the kind.
/// The file bytes are untouched — this is the song the engine loads, not the file.
/// A ReBirth 1.x song cannot be filtered this way (it has no `.rbs` to walk): it loads
/// whole in a single plugin, see `engine_song_of` — only the live notes are remapped there.
pub fn filter(song: &rbs::Song, kind: Kind, instance: Single) -> rbs::Song {
    let mut song = song.clone();
    let keep_303 = |i: usize| kind == Kind::Tb303 && instance == Single::Fixed(i);
    for (i, tb) in song.tb303.iter_mut().enumerate() {
        if !keep_303(i) {
            for p in tb.patterns.iter_mut() {
                *p = empty_303();
            }
            song.mixer.channels[i].enabled = 0;
        }
    }
    if !(kind == Kind::Tr808 && instance == Single::Fixed(0)) {
        for p in song.tr808.patterns.iter_mut() {
            *p = empty_drum();
        }
        song.mixer.channels[2].enabled = 0;
    }
    if !(kind == Kind::Tr909 && instance == Single::Fixed(0)) {
        for p in song.tr909.patterns.iter_mut() {
            *p = empty_drum();
        }
        song.mixer.channels[3].enabled = 0;
    }
    if kind != Kind::Sampler
        && let Some(smpl) = &mut song.smpl
    {
        smpl.patterns = [0; 32 * 194];
    }
    song
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song_with_module() -> rbs::Song {
        let mut song = rbs::Song::empty();
        song.tb303[0].patterns[0].length = 16;
        song.tb303[1].patterns[0].length = 16;
        song.tr808.patterns[0].length = 16;
        song.tr909.patterns[0].length = 16;
        song.rack = Some(rbs::Rack {
            entries: vec![rbs::RackEntry {
                kind: rbs::RackKind::Tr808,
                id: 7,
                kit: None,
                dedicated: None,
                level: 0,
                pan: 0,
            }],
        });
        song
    }

    #[test]
    fn the_303_always_has_two_instances_and_asks() {
        let song = song_with_module();
        assert_eq!(
            instances_of(Kind::Tb303, &song),
            [Single::Fixed(0), Single::Fixed(1)]
        );
        assert_eq!(
            pick(Kind::Tb303, &song),
            Pick::Ask(vec![Single::Fixed(0), Single::Fixed(1)])
        );
    }

    #[test]
    fn one_instance_loads_straight_in_extra_modules_ask() {
        let song = song_with_module();
        assert_eq!(instances_of(Kind::Tr909, &song), [Single::Fixed(0)]);
        assert_eq!(pick(Kind::Tr909, &song), Pick::Load(Single::Fixed(0)));
        assert_eq!(
            instances_of(Kind::Tr808, &song),
            [Single::Fixed(0), Single::Module(7)]
        );
        assert_eq!(
            pick(Kind::Tr808, &song),
            Pick::Ask(vec![Single::Fixed(0), Single::Module(7)])
        );
    }

    #[test]
    fn the_single_editor_focuses_only_its_own_row() {
        assert_eq!(focus_row(Kind::Tb303, Single::Fixed(0)), Some(0));
        assert_eq!(focus_row(Kind::Tb303, Single::Fixed(1)), Some(1));
        assert_eq!(focus_row(Kind::Tr808, Single::Fixed(0)), Some(2));
        assert_eq!(focus_row(Kind::Tr909, Single::Fixed(0)), Some(3));
        assert_eq!(focus_row(Kind::Sampler, Single::Fixed(0)), Some(4));
        // a module single is no fixed row: the full rack stays
        assert_eq!(focus_row(Kind::Tb303, Single::Module(7)), None);
    }

    #[test]
    fn no_instance_picked_shows_the_kinds_first_row() {
        // the first open and after File > New: no instance is picked, so the
        // single shows its kind's first fixed instance, not the full rack
        assert_eq!(focus_row_or_default(Kind::Tb303, None), Some(0));
        assert_eq!(focus_row_or_default(Kind::Tr808, None), Some(2));
        assert_eq!(focus_row_or_default(Kind::Tr909, None), Some(3));
        assert_eq!(focus_row_or_default(Kind::Sampler, None), Some(4));
        // a picked instance keeps its own row
        assert_eq!(
            focus_row_or_default(Kind::Tb303, Some(Single::Fixed(1))),
            Some(1)
        );
        // a module single is no fixed row: the full rack stays
        assert_eq!(
            focus_row_or_default(Kind::Tb303, Some(Single::Module(7))),
            None
        );
    }

    #[test]
    fn the_picked_instance_survives_its_state_string() {
        for s in [Single::Fixed(0), Single::Fixed(1), Single::Module(7)] {
            assert_eq!(Single::from_state(&s.to_state()), Some(s));
        }
        assert_eq!(Single::from_state("303-2"), None);
        assert_eq!(Single::from_state(""), None);
    }

    #[test]
    fn the_template_is_filtered_to_the_single() {
        let template = [vec![1; 4], vec![2; 4], vec![3; 4], vec![4; 4]];
        // the 303-2 single keeps only row 1
        let f = filter_template(template.clone(), Some(Kind::Tb303), Some(Single::Fixed(1)));
        assert_eq!(f[0], [0; 4]);
        assert_eq!(f[1], [2; 4]);
        assert_eq!(f[2], [0; 4]);
        assert_eq!(f[3], [0; 4]);
        // no pick yet: the kind's first row
        let f = filter_template(template.clone(), Some(Kind::Tr808), None);
        assert_eq!(f[2], [3; 4]);
        assert_eq!(f[0], [0; 4]);
        // the sampler silences the fixed rows; the rack keeps everything
        let f = filter_template(
            template.clone(),
            Some(Kind::Sampler),
            Some(Single::Fixed(0)),
        );
        assert!(f.iter().all(|p| p.iter().all(|b| *b == 0)));
        assert_eq!(filter_template(template.clone(), None, None), template);
    }

    #[test]
    fn the_filter_keeps_only_the_chosen_machine() {
        let song = song_with_module();
        let filtered = filter(&song, Kind::Tb303, Single::Fixed(1));
        assert_eq!(filtered.tb303[1].patterns[0].length, 16);
        assert_eq!(filtered.tb303[0].patterns[0].length, 0);
        assert_eq!(filtered.tr808.patterns[0].length, 0);
        assert_eq!(filtered.tr909.patterns[0].length, 0);
        assert_eq!(filtered.mixer.channels[0].enabled, 0);
        assert_eq!(filtered.mixer.channels[1].enabled, 1);
        assert_eq!(filtered.mixer.channels[2].enabled, 0);
        assert_eq!(filtered.mixer.channels[3].enabled, 0);
        // the file's song is untouched
        assert_eq!(song.tb303[0].patterns[0].length, 16);
    }

    #[test]
    fn the_filter_keeps_the_sampler_only_for_the_sampler() {
        let mut song = song_with_module();
        song.smpl = Some(rbs::Smpl {
            patterns: [1; 32 * 194],
            params: [0; 33],
            lanes: [const { None }; 11],
            ext: std::array::from_fn(|_| rbs::SmplPatternExt::default()),
            song: Vec::new(),
            kit: String::new(),
            alt: Default::default(),
        });
        let kept = filter(&song, Kind::Sampler, Single::Fixed(0));
        assert_eq!(kept.smpl.as_ref().unwrap().patterns[0], 1);
        assert_eq!(kept.tr808.patterns[0].length, 0);
        let dropped = filter(&song, Kind::Tr808, Single::Fixed(0));
        assert_eq!(dropped.smpl.as_ref().unwrap().patterns[0], 0);
    }
}
