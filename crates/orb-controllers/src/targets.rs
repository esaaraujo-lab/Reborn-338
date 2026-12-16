//! The canonical target registry: what a map target *means* in every
//! app, resolved once, the same way (Elton, 11/12 23:20: the library
//! linked into standalone, Live PA and plugin with one vocabulary).
//!
//! A map target names a function, an instance, an instrument and a
//! named parameter. Before this registry the parameter was a free
//! string and only the DJ EQ names (`low`/`mid`/`high`/`filter`) and
//! the mixer `level`/`pan` appeared in the shipped maps — a knob
//! named cutoff or a drum voice's decay was not reachable at all
//! (~22 of the plugin's 250 parameters). [`resolve`] turns a target
//! into a [`Resolved`]: the concrete parameter (device controller
//! number, mixer field, FX unit knob, studio knob) or the concrete
//! performance function, with its value range. Every app translates
//! `Resolved` into its own command/parameter space, so a map means
//! the same thing everywhere; a target that does not resolve is
//! reported as having no function in that app, never guessed.
//!
//! Parameter names are stable, like [`super::FUNCTIONS`]: adding one
//! is compatible (an old app leaves the control to Learn), renaming
//! one is not. The DJ EQ names keep working as aliases of the
//! focused instrument's timbre (the ideal BCD layout): on a 303
//! `high` is cutoff, `mid` resonance, `low` decay and `filter`
//! cutoff; on a drum machine `low`/`mid`/`high` are the BD/SD/hat
//! levels and `filter` is the dedicated PCF frequency.

use super::{Instance, Instrument, Target};

/// Every canonical parameter name a target may carry. Validation
/// accepts a name outside this list (a newer map on an old app
/// leaves the control to Learn); resolution reports it unresolved.
pub const PARAMS: &[&str] = &[
    // 303 (and the focused instrument generally)
    "on",
    "pattern",
    "tune",
    "cutoff",
    "resonance",
    "env_mod",
    "decay",
    "accent",
    "waveform",
    // DJ EQ aliases of the focused instrument
    "low",
    "mid",
    "high",
    "filter",
    // mixer channel / sampler bus
    "level",
    "pan",
    "delay_send",
    "distortion",
    "reverb_send",
    // drum voices (808/909/707), `<voice>_<field>` and the bare
    // fields of the selected voice
    "bd_level",
    "bd_tone",
    "bd_tune",
    "bd_attack",
    "bd_decay",
    "sd_level",
    "sd_tone",
    "sd_tune",
    "sd_snappy",
    "lt_level",
    "lt_tuning",
    "lt_tune",
    "lt_decay",
    "mt_level",
    "mt_tuning",
    "mt_tune",
    "mt_decay",
    "ht_level",
    "ht_tuning",
    "ht_tune",
    "ht_decay",
    "rs_level",
    "cp_level",
    "cb_level",
    "cy_level",
    "cy_tone",
    "cy_decay",
    "oh_level",
    "oh_decay",
    "ch_level",
    "ch_decay",
    "hh_level",
    "cc_level",
    "cc_tune",
    "rc_level",
    "rc_tune",
    "flam",
    "tone",
    "snappy",
    "tuning",
    "attack",
    // master FX units
    "steps",
    "sixteenths",
    "feedback",
    "amount",
    "shape",
    "frequency",
    "wave",
    "ratio",
    "threshold",
    // dedicated FX rack of one instrument
    "pcf_freq",
    "pcf_amt",
    "delay_feedback",
    "dist_amount",
    // studio: bitcrusher and convolution reverb
    "bits",
    "rate",
    "mix",
    "return_gain",
    "predelay",
    "low_cut",
    "high_cut",
    "width",
    // tempo nudge direction / pattern bank direction / jog
    "up",
    "down",
    "scratch",
    // macro button flavor (momentary/toggle)
    "toggle",
];

/// A master FX unit a parameter belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxUnit {
    Delay,
    Distortion,
    Pcf,
    Compressor,
    Bitcrusher,
    Reverb,
}

/// What a target resolves to: the same meaning in every app. The
/// value an action carries is read against `min..=max` for the
/// parameter forms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// A device controller byte (303/808/909 controller, 707
    /// sampler parameter in the 909 layout, or a master FX unit's
    /// controller when `fx` is set).
    Param {
        instrument: Instrument,
        fx: Option<FxUnit>,
        ctrl: u8,
        min: u8,
        max: u8,
    },
    /// A mixer channel field (0 on, 1 level, 2 pan, 3 delay send,
    /// 4 distortion, 5 reverb send) of the instrument's channel;
    /// the 707's level/pan/reverb send are its sampler bus.
    Mixer { instrument: Instrument, field: u8 },
    /// The mixer's master level.
    Master,
    /// The song shuffle.
    Shuffle,
    /// One dedicated-FX knob of an instrument (0 pcf freq, 1 pcf
    /// amount, 2 delay feedback, 3 distortion amount), 0..=127.
    Dedicated { instrument: Instrument, knob: u8 },
    /// A studio knob by canonical name (bitcrusher/reverb), 0..=127.
    Studio { param: &'static str },
    /// A performance function with no parameter byte: transport,
    /// tempo, pattern, focus, loop, live playing, jog, macro. The
    /// app routing owns its exact command; `index` is the target's
    /// slot (pattern number, FX slot, macro number).
    Function {
        function: &'static str,
        instance: Instance,
        instrument: Instrument,
        index: Option<u8>,
        param: Option<&'static str>,
    },
}

/// The mixer channel an instrument plays through.
pub fn mixer_channel(instrument: Instrument) -> Option<u8> {
    match instrument {
        Instrument::Tb303_1 => Some(0),
        Instrument::Tb303_2 => Some(1),
        Instrument::Tr808 => Some(2),
        Instrument::Tr909 => Some(3),
        Instrument::Tr707 | Instrument::Focused => None,
    }
}

fn param_name(name: &str) -> Option<&'static str> {
    PARAMS.iter().copied().find(|p| *p == name)
}

fn function_name(name: &str) -> Option<&'static str> {
    super::FUNCTIONS.iter().copied().find(|f| *f == name)
}

/// The 303's controllers by canonical name.
fn tb303_ctrl(param: &str) -> Option<(u8, u8, u8)> {
    Some(match param {
        "on" => (0, 0, 1),
        "pattern" => (1, 0, 31),
        "tune" => (2, 0, 127),
        "cutoff" | "high" | "filter" => (3, 0, 127),
        "resonance" | "mid" => (4, 0, 127),
        "env_mod" => (5, 0, 127),
        "decay" | "low" => (6, 0, 127),
        "accent" => (7, 0, 127),
        "waveform" => (8, 0, 1),
        _ => return None,
    })
}

/// The 808's controllers by canonical name (voice fields included).
fn tr808_ctrl(param: &str) -> Option<(u8, u8, u8)> {
    Some(match param {
        "on" => (0, 0, 1),
        "pattern" => (1, 0, 31),
        "accent" => (2, 0, 127),
        "bd_level" | "low" => (3, 0, 127),
        "bd_tone" => (4, 0, 127),
        "bd_decay" => (5, 0, 127),
        "sd_level" | "mid" => (6, 0, 127),
        "sd_tone" => (7, 0, 127),
        "sd_snappy" => (8, 0, 127),
        "lt_level" => (9, 0, 127),
        "lt_tuning" | "lt_tune" => (10, 0, 127),
        "mt_level" => (12, 0, 127),
        "mt_tuning" | "mt_tune" => (13, 0, 127),
        "ht_level" => (15, 0, 127),
        "ht_tuning" | "ht_tune" => (16, 0, 127),
        "rs_level" => (18, 0, 127),
        "cp_level" => (20, 0, 127),
        "cb_level" => (22, 0, 127),
        "cy_level" => (23, 0, 127),
        "cy_tone" => (24, 0, 127),
        "cy_decay" => (25, 0, 127),
        "oh_level" | "high" => (26, 0, 127),
        "oh_decay" => (27, 0, 127),
        "ch_level" => (28, 0, 127),
        // The bare fields act on the hat, the drum EQ's top.
        "decay" => (27, 0, 127),
        "tone" => (24, 0, 127),
        _ => return None,
    })
}

/// The 909's controllers by canonical name; the 707 sampler shares
/// this layout for its per-lane parameters.
fn tr909_ctrl(param: &str) -> Option<(u8, u8, u8)> {
    Some(match param {
        "on" => (0, 0, 1),
        "pattern" => (1, 0, 31),
        "accent" => (2, 0, 127),
        "bd_level" | "low" => (3, 0, 127),
        "bd_tune" => (4, 0, 127),
        "bd_attack" => (5, 0, 127),
        "bd_decay" => (6, 0, 127),
        "sd_level" | "mid" => (7, 0, 127),
        "sd_tune" => (8, 0, 127),
        "sd_tone" => (9, 0, 127),
        "sd_snappy" => (10, 0, 127),
        "lt_level" => (11, 0, 127),
        "lt_tune" => (12, 0, 127),
        "lt_decay" => (13, 0, 127),
        "mt_level" => (14, 0, 127),
        "mt_tune" => (15, 0, 127),
        "mt_decay" => (16, 0, 127),
        "ht_level" => (17, 0, 127),
        "ht_tune" => (18, 0, 127),
        "ht_decay" => (19, 0, 127),
        "rs_level" => (20, 0, 127),
        "cp_level" => (21, 0, 127),
        "hh_level" | "high" => (22, 0, 127),
        "ch_decay" => (23, 0, 127),
        "oh_decay" | "decay" => (24, 0, 127),
        "cc_level" => (25, 0, 127),
        "cc_tune" => (26, 0, 127),
        "rc_level" => (27, 0, 127),
        "rc_tune" => (28, 0, 127),
        "flam" => (29, 0, 127),
        _ => return None,
    })
}

/// A master FX unit's controller by canonical name.
fn fx_ctrl(unit: FxUnit, param: &str) -> Option<(u8, u8, u8)> {
    Some(match (unit, param) {
        (FxUnit::Delay, "on") => (0, 0, 1),
        (FxUnit::Delay, "steps") => (1, 1, 32),
        (FxUnit::Delay, "sixteenths") => (2, 0, 1),
        (FxUnit::Delay, "feedback") => (3, 0, 127),
        (FxUnit::Delay, "pan") => (4, 0, 127),
        (FxUnit::Distortion, "on") => (0, 0, 1),
        (FxUnit::Distortion, "amount") => (1, 0, 127),
        (FxUnit::Distortion, "shape") => (2, 0, 127),
        (FxUnit::Pcf, "on") => (0, 0, 1),
        (FxUnit::Pcf, "frequency" | "cutoff" | "filter") => (1, 0, 127),
        (FxUnit::Pcf, "resonance") => (2, 0, 127),
        (FxUnit::Pcf, "amount") => (3, 0, 127),
        (FxUnit::Pcf, "wave") => (4, 0, 54),
        (FxUnit::Pcf, "decay") => (5, 0, 127),
        (FxUnit::Compressor, "on") => (0, 0, 1),
        (FxUnit::Compressor, "ratio") => (1, 0, 127),
        (FxUnit::Compressor, "threshold") => (2, 0, 127),
        _ => return None,
    })
}

fn dedicated_knob(param: &str) -> Option<u8> {
    match param {
        "pcf_freq" => Some(0),
        "pcf_amt" => Some(1),
        "delay_feedback" => Some(2),
        "dist_amount" => Some(3),
        _ => None,
    }
}

/// Resolve a map target against the canonical registry. `focused`
/// is the app's currently focused instrument, for targets that act
/// on it. `None` means the target has no function under this
/// registry (an unknown function or parameter name): the control
/// stays available for Learn and the app lists it as unbound.
pub fn resolve(target: &Target, focused: Instrument) -> Option<Resolved> {
    let function = function_name(&target.function)?;
    let instrument = match target.instrument {
        Some(Instrument::Focused) | None => focused,
        Some(i) => i,
    };
    let param = target.param.as_deref();
    let param = match param {
        Some(p) => Some(param_name(p)?),
        None => None,
    };
    let plain = |index, param| {
        Some(Resolved::Function {
            function,
            instance: target.instance,
            instrument,
            index,
            param,
        })
    };
    match function {
        "instrument.param" => {
            let param = param?;
            // The mixer fields of the instrument's channel.
            let field = match param {
                "level" => Some(1),
                "pan" => Some(2),
                "delay_send" => Some(3),
                "distortion" => Some(4),
                "reverb_send" => Some(5),
                _ => None,
            };
            if let Some(field) = field {
                return Some(Resolved::Mixer { instrument, field });
            }
            if let Some(knob) = dedicated_knob(param) {
                return Some(Resolved::Dedicated { instrument, knob });
            }
            if param == "filter" && !matches!(instrument, Instrument::Tb303_1 | Instrument::Tb303_2)
            {
                // A drum machine has no filter knob of its own: the
                // DJ filter is its dedicated PCF frequency.
                return Some(Resolved::Dedicated {
                    instrument,
                    knob: 0,
                });
            }
            if instrument == Instrument::Tr707 && matches!(param, "cutoff" | "resonance") {
                // The sampler has no filter of its own and no
                // dedicated rack: its EQ page sweeps the master
                // PCF (frequency/resonance), declared in
                // docs/controllers.md.
                let (ctrl, min, max) = fx_ctrl(FxUnit::Pcf, param)?;
                return Some(Resolved::Param {
                    instrument,
                    fx: Some(FxUnit::Pcf),
                    ctrl,
                    min,
                    max,
                });
            }
            let (ctrl, min, max) = match instrument {
                Instrument::Tb303_1 | Instrument::Tb303_2 => tb303_ctrl(param)?,
                Instrument::Tr808 => tr808_ctrl(param)?,
                Instrument::Tr909 | Instrument::Tr707 => tr909_ctrl(param)?,
                Instrument::Focused => return None,
            };
            Some(Resolved::Param {
                instrument,
                fx: None,
                ctrl,
                min,
                max,
            })
        }
        "mixer.channel" => {
            let field = match param? {
                "on" => 0,
                "level" => 1,
                "pan" => 2,
                "delay_send" => 3,
                "distortion" => 4,
                "reverb_send" => 5,
                _ => return None,
            };
            Some(Resolved::Mixer { instrument, field })
        }
        "mixer.master" => Some(Resolved::Master),
        "shuffle" => Some(Resolved::Shuffle),
        "fx.data" | "fx.toggle" => {
            // The FX slots of the shipped maps: 0..3 the master
            // units' main knob, 4..7 the dedicated rack of the
            // focused instrument, 8 the bitcrusher, 9 the reverb.
            // A named param wins over the slot when both are given.
            if let Some(param) = param {
                if let Some(knob) = dedicated_knob(param) {
                    return Some(Resolved::Dedicated { instrument, knob });
                }
                let studio = match param {
                    "bits" | "rate" | "mix" | "return_gain" | "predelay" | "low_cut"
                    | "high_cut" | "width" => Some(param),
                    _ => None,
                };
                if let Some(param) = studio {
                    return Some(Resolved::Studio { param });
                }
                for unit in [
                    FxUnit::Delay,
                    FxUnit::Distortion,
                    FxUnit::Pcf,
                    FxUnit::Compressor,
                ] {
                    if let Some((ctrl, min, max)) = fx_ctrl(unit, param) {
                        return Some(Resolved::Param {
                            instrument,
                            fx: Some(unit),
                            ctrl,
                            min,
                            max,
                        });
                    }
                }
                return None;
            }
            if function == "fx.toggle" {
                // A toggle button switches the unit on/off (ctrl 0),
                // never slams its main knob to 127.
                let unit = match target.index {
                    None | Some(0) => FxUnit::Pcf,
                    Some(1) => FxUnit::Delay,
                    Some(2) => FxUnit::Distortion,
                    Some(3) => FxUnit::Compressor,
                    _ => return None,
                };
                return Some(Resolved::Param {
                    instrument,
                    fx: Some(unit),
                    ctrl: 0,
                    min: 0,
                    max: 1,
                });
            }
            match target.index {
                Some(0) => Some(Resolved::Param {
                    instrument,
                    fx: Some(FxUnit::Pcf),
                    ctrl: 1,
                    min: 0,
                    max: 127,
                }),
                Some(1) => Some(Resolved::Param {
                    instrument,
                    fx: Some(FxUnit::Delay),
                    ctrl: 3,
                    min: 0,
                    max: 127,
                }),
                Some(2) => Some(Resolved::Param {
                    instrument,
                    fx: Some(FxUnit::Distortion),
                    ctrl: 1,
                    min: 0,
                    max: 127,
                }),
                Some(3) => Some(Resolved::Param {
                    instrument,
                    fx: Some(FxUnit::Compressor),
                    ctrl: 1,
                    min: 0,
                    max: 127,
                }),
                Some(i @ 4..=7) => Some(Resolved::Dedicated {
                    instrument,
                    knob: i - 4,
                }),
                Some(8) => Some(Resolved::Studio { param: "mix" }),
                Some(9) => Some(Resolved::Studio {
                    param: "return_gain",
                }),
                _ => plain(target.index, param),
            }
        }
        _ => plain(target.index, param),
    }
}

/// Whether a target resolves under the registry (with any focused
/// instrument): the coverage check the shipped maps are held to.
pub fn resolves(target: &Target) -> bool {
    [
        Instrument::Tb303_1,
        Instrument::Tr808,
        Instrument::Tr909,
        Instrument::Tr707,
    ]
    .iter()
    .any(|f| resolve(target, *f).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Instance;

    fn target(function: &str, instrument: Option<Instrument>, param: Option<&str>) -> Target {
        Target {
            function: function.into(),
            instance: Instance::Focused,
            instrument,
            param: param.map(str::to_string),
            index: None,
        }
    }

    #[test]
    fn named_knobs_resolve_on_every_instrument() {
        // The ideal BCD EQ on the focused 303.
        let t = target("instrument.param", Some(Instrument::Focused), Some("high"));
        assert_eq!(
            resolve(&t, Instrument::Tb303_1),
            Some(Resolved::Param {
                instrument: Instrument::Tb303_1,
                fx: None,
                ctrl: 3,
                min: 0,
                max: 127
            })
        );
        for (param, ctrl) in [("cutoff", 3), ("resonance", 4), ("decay", 6), ("tune", 2)] {
            let t = target("instrument.param", Some(Instrument::Tb303_2), Some(param));
            assert!(matches!(
                resolve(&t, Instrument::Tb303_1),
                Some(Resolved::Param { ctrl: c, .. }) if c == ctrl
            ));
        }
        // Drum voices by name, on 808, 909 and the 707 layout.
        for (inst, param, ctrl) in [
            (Instrument::Tr808, "bd_decay", 5),
            (Instrument::Tr808, "oh_level", 26),
            (Instrument::Tr909, "sd_snappy", 10),
            (Instrument::Tr707, "bd_decay", 6),
            (Instrument::Tr707, "flam", 29),
        ] {
            let t = target("instrument.param", Some(inst), Some(param));
            assert!(matches!(
                resolve(&t, Instrument::Tb303_1),
                Some(Resolved::Param { ctrl: c, .. }) if c == ctrl
            ));
        }
        // Level/pan are the instrument's mixer channel; the 707's
        // are its sampler bus (the app's translation).
        let t = target("instrument.param", Some(Instrument::Tr909), Some("level"));
        assert_eq!(
            resolve(&t, Instrument::Tb303_1),
            Some(Resolved::Mixer {
                instrument: Instrument::Tr909,
                field: 1
            })
        );
        // FX by name and by slot, dedicated and studio.
        let t = target("fx.data", Some(Instrument::Focused), Some("bits"));
        assert_eq!(
            resolve(&t, Instrument::Tb303_1),
            Some(Resolved::Studio { param: "bits" })
        );
        let mut t = target("fx.data", Some(Instrument::Focused), None);
        t.index = Some(5);
        assert_eq!(
            resolve(&t, Instrument::Tr808),
            Some(Resolved::Dedicated {
                instrument: Instrument::Tr808,
                knob: 1
            })
        );
        // Unknown names do not resolve: no guessing.
        let t = target(
            "instrument.param",
            Some(Instrument::Tb303_1),
            Some("wobble"),
        );
        assert_eq!(resolve(&t, Instrument::Tb303_1), None);
        assert!(!resolves(&t));
    }
}
