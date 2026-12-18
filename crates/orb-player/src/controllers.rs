//! Controller-map routing: a resolved map target becomes engine
//! commands, the same translation in standalone, Live PA and the
//! plugin (Elton, 11/12 23:20: the library linked into every app,
//! one vocabulary, parity where it fits).
//!
//! [`ControllerRouting`] holds the per-instance performance state a
//! map acts on — the focused instrument, the pattern bank, the
//! current tempo/position the app reports — and turns one
//! [`Resolved`] target plus its action value into [`Routed`]
//! outputs: engine [`Command`]s where the engine has the function,
//! and named app-level outputs where it does not (load prev/next,
//! instance focus/volume, tap tempo, macros, studio knobs the app
//! patches into its settings box). Nothing is guessed: a function
//! with no equivalent in an app is reported by that app as having
//! no function there, never silently bound to something else.
//!
//! Absolute parameter values are smoothed (~5 ms one-pole, the
//! plugin Learn's smoothing) so a knob sweep glides instead of
//! stepping: [`ControllerRouting::apply`] queues the target value
//! and [`ControllerRouting::tick`] emits the smoothed commands for
//! the elapsed time. With no map active nothing here runs, so the
//! corpus is untouched.

use orb_controllers::targets::{FxUnit, Resolved};
use orb_controllers::{ActionKind, Instance, Instrument};
use orb_engine::frame::{LiveControl, LiveModTarget};
use orb_engine::song::Device;
use orb_engine::studio::{DedicatedKnob, DedicatedOwner};

use crate::Command;

/// What one mapped control asks the app to do.
pub enum Routed {
    /// An engine command, ready to send.
    Command(Command),
    /// The focused instrument changed (the app shows it; LEDs
    /// follow from here).
    Focus(Instrument),
    /// Load the previous/next song of the instance (-1/+1).
    Load(i32),
    /// Focus this instance (Live PA; the standalone has one).
    InstanceFocus(Instance),
    /// The instance's volume, 0..=127 (Live PA gain; the
    /// standalone maps it to the mixer master instead).
    InstanceVolume(u8),
    /// A tap-tempo press (the app owns the tap clock).
    TapTempo,
    /// A macro knob/button (index, value 0..=127). No macro system
    /// exists in any app yet: the app lists it as unbound until it
    /// does, instead of the map silently doing nothing.
    Macro {
        index: u8,
        value: u8,
    },
    /// A studio knob the app patches into its settings box
    /// (bitcrusher/reverb by canonical name, 0..=127), or a 707
    /// sampler parameter (909-layout controller) / pattern.
    Studio {
        param: &'static str,
        value: u8,
    },
    StudioParam {
        ctrl: u8,
        value: u8,
    },
    StudioPattern(u8),
    /// The transpose latch flipped (the app shows it).
    TransposeLatch(bool),
    /// Voice/lane selected on an instrument (jog page 2).
    Voice {
        instrument: Instrument,
        voice: u8,
    },
}

impl std::fmt::Debug for Routed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Command(_) => write!(f, "Command(..)"),
            Self::Focus(i) => write!(f, "Focus({i:?})"),
            Self::Load(d) => write!(f, "Load({d})"),
            Self::InstanceFocus(i) => write!(f, "InstanceFocus({i:?})"),
            Self::InstanceVolume(v) => write!(f, "InstanceVolume({v})"),
            Self::TapTempo => write!(f, "TapTempo"),
            Self::Macro { index, value } => write!(f, "Macro({index},{value})"),
            Self::Studio { param, value } => write!(f, "Studio({param},{value})"),
            Self::StudioParam { ctrl, value } => write!(f, "StudioParam({ctrl},{value})"),
            Self::StudioPattern(p) => write!(f, "StudioPattern({p})"),
            Self::TransposeLatch(on) => write!(f, "TransposeLatch({on})"),
            Self::Voice { instrument, voice } => {
                write!(f, "Voice({instrument:?}, {voice})")
            }
        }
    }
}

/// A fixed routed-output buffer: applying a map allocates
/// nothing (the plugin's process side).
pub struct RoutedBuf {
    items: [Option<Routed>; 16],
    len: usize,
}

impl Default for RoutedBuf {
    fn default() -> Self {
        Self::new()
    }
}

impl RoutedBuf {
    pub fn new() -> Self {
        Self {
            items: std::array::from_fn(|_| None),
            len: 0,
        }
    }

    pub fn push(&mut self, r: Routed) {
        if self.len < self.items.len() {
            self.items[self.len] = Some(r);
            self.len += 1;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn drain(&mut self) -> impl Iterator<Item = Routed> + '_ {
        let len = self.len;
        self.len = 0;
        self.items[..len].iter_mut().filter_map(|i| i.take())
    }

    #[cfg(test)]
    fn as_slice(&self) -> Vec<&Routed> {
        self.items[..self.len]
            .iter()
            .filter_map(|i| i.as_ref())
            .collect()
    }
}

const INSTRUMENTS: [Instrument; 5] = [
    Instrument::Tb303_1,
    Instrument::Tb303_2,
    Instrument::Tr808,
    Instrument::Tr909,
    Instrument::Tr707,
];

fn device(instrument: Instrument) -> Option<Device> {
    Some(match instrument {
        Instrument::Tb303_1 => Device::Tb303_1,
        Instrument::Tb303_2 => Device::Tb303_2,
        Instrument::Tr808 => Device::Tr808,
        Instrument::Tr909 => Device::Tr909,
        Instrument::Tr707 | Instrument::Focused => return None,
    })
}

fn fx_device(unit: FxUnit) -> Option<Device> {
    Some(match unit {
        FxUnit::Delay => Device::Delay,
        FxUnit::Distortion => Device::Distortion,
        FxUnit::Pcf => Device::Pcf,
        FxUnit::Compressor => Device::Compressor,
        FxUnit::Bitcrusher | FxUnit::Reverb => return None,
    })
}

/// The `fx.toggle` slot of a master FX unit (the index order
/// `targets::resolve` assigns), `None` for the studio units.
fn fx_slot(unit: FxUnit) -> Option<usize> {
    Some(match unit {
        FxUnit::Pcf => 0,
        FxUnit::Delay => 1,
        FxUnit::Distortion => 2,
        FxUnit::Compressor => 3,
        FxUnit::Bitcrusher | FxUnit::Reverb => return None,
    })
}

/// The master FX units' on/off bytes from a snapshot, in
/// `fx.toggle` slot order — what the apps seed
/// [`ControllerRouting::set_fx_on`] with, beside `set_loop_on`.
pub fn fx_on(snap: &crate::Snapshot) -> [bool; 4] {
    [
        Device::Pcf,
        Device::Delay,
        Device::Distortion,
        Device::Compressor,
    ]
    .map(|dev| {
        snap.live[dev.id() as usize]
            .as_slice()
            .first()
            .copied()
            .unwrap_or(0)
            != 0
    })
}

fn dedicated_owner(instrument: Instrument) -> Option<DedicatedOwner> {
    // The fixed instruments' channels: 303-1, 303-2, 808, 909.
    let channel = orb_controllers::targets::mixer_channel(instrument)?;
    Some(DedicatedOwner::Fixed(channel))
}

/// One smoothed absolute parameter: where it is, where the knob
/// wants it, and the command that sets it.
struct Smoothed {
    key: (u8, u8, u8),
    current: f32,
    target: f32,
    dirty: bool,
    make: fn(u8, u8, u8, Option<&'static str>) -> Routed,
    a: u8,
    b: u8,
    param: Option<&'static str>,
}

/// The per-instance routing state. The standalone has one; the
/// Live PA has one per instance (a map's `instance: a/b` picks the
/// routing, `focused`/`both` are the app's to fan out); the plugin
/// has one and ignores instance-level outputs it has no equivalent
/// for, listing them as without function.
pub struct ControllerRouting {
    focused: Instrument,
    bank: u8,
    voice: u8,
    tempo: u32,
    playing: bool,
    tick: i32,
    pattern_on: [bool; 5],
    transpose_latch: bool,
    loop_on: bool,
    /// Master FX on/off by `fx.toggle` slot (0 PCF, 1 Delay,
    /// 2 Distortion, 3 Compressor), so a toggle button alternates
    /// instead of only switching on. Seeded from the snapshot
    /// ([`Self::set_fx_on`]) like `loop_on`.
    fx_on: [bool; 4],
    smoothed: Vec<Smoothed>,
}

impl Default for ControllerRouting {
    fn default() -> Self {
        Self::new()
    }
}

impl ControllerRouting {
    pub fn new() -> Self {
        Self {
            focused: Instrument::Tb303_1,
            bank: 0,
            voice: 0,
            tempo: 140_000,
            playing: false,
            tick: 0,
            pattern_on: [true; 5],
            transpose_latch: false,
            loop_on: false,
            fx_on: [false; 4],
            // reserved up front: a knob's first move must not
            // allocate on the audio thread (task-409)
            smoothed: Vec::with_capacity(256),
        }
    }

    pub fn focused(&self) -> Instrument {
        self.focused
    }

    pub fn set_focused(&mut self, instrument: Instrument) {
        if instrument != Instrument::Focused {
            self.focused = instrument;
        }
    }

    /// The app's current transport state, for play_toggle, tempo
    /// and jog targets.
    pub fn set_context(&mut self, tempo: u32, playing: bool, tick: i32) {
        self.tempo = tempo;
        self.playing = playing;
        self.tick = tick;
    }

    /// The app's loop state, so `loop.toggle` alternates from
    /// the truth instead of always switching on.
    pub fn set_loop_on(&mut self, on: bool) {
        self.loop_on = on;
    }

    /// The app's master FX on/off state (slot order as
    /// `fx.toggle`'s index), so `fx.toggle` alternates from the
    /// truth instead of always switching on.
    pub fn set_fx_on(&mut self, on: [bool; 4]) {
        self.fx_on = on;
    }

    fn smooth(
        &mut self,
        key: (u8, u8, u8),
        value: u8,
        make: fn(u8, u8, u8, Option<&'static str>) -> Routed,
        a: u8,
        b: u8,
    ) {
        self.smooth_param(key, value, make, a, b, None);
    }

    fn smooth_param(
        &mut self,
        key: (u8, u8, u8),
        value: u8,
        make: fn(u8, u8, u8, Option<&'static str>) -> Routed,
        a: u8,
        b: u8,
        param: Option<&'static str>,
    ) {
        match self.smoothed.iter_mut().find(|s| s.key == key) {
            Some(s) => {
                s.target = value as f32;
                s.make = make;
                s.a = a;
                s.b = b;
                s.param = param;
            }
            None => self.smoothed.push(Smoothed {
                key,
                current: value as f32,
                target: value as f32,
                dirty: true,
                make,
                a,
                b,
                param,
            }),
        }
    }

    /// Emit the smoothed parameter commands for `dt_ms` elapsed
    /// (~5 ms one-pole: a sweep glides, a settled knob is silent).
    pub fn tick(&mut self, dt_ms: f32, out: &mut RoutedBuf) {
        let k = 1.0 - (-dt_ms.max(0.0) / 5.0).exp();
        for s in &mut self.smoothed {
            let before = s.current.round() as i32;
            s.current += (s.target - s.current) * k;
            if (s.target - s.current).abs() < 0.5 {
                s.current = s.target;
            }
            let now = s.current.round() as i32;
            if now != before || s.dirty {
                s.dirty = false;
                out.push((s.make)(s.a, s.b, now.clamp(0, 127) as u8, s.param));
            }
        }
    }

    /// Apply one resolved target with its action value. Absolute
    /// parameters go through the smoother (call [`Self::tick`] to
    /// emit them; a first value emits at once through the same
    /// path), everything else answers immediately.
    pub fn apply(&mut self, resolved: Resolved, kind: ActionKind, out: &mut RoutedBuf) {
        let value = match kind {
            ActionKind::Absolute(v) | ActionKind::Press(v) => Some(v),
            _ => None,
        };
        let pressed = matches!(kind, ActionKind::Press(_));
        match resolved {
            Resolved::Param {
                instrument,
                fx,
                ctrl,
                min,
                max,
            } => {
                // A master FX unit's on/off byte (ctrl 0, 0..=1 —
                // `fx.toggle`, or `fx.data` param "on"): a button
                // press alternates the unit, an absolute switch
                // sets it; the release does nothing. Without this
                // a press only ever scaled to 1 (on).
                if let Some(unit) = fx
                    && ctrl == 0
                    && max == 1
                    && let Some(slot) = fx_slot(unit)
                {
                    let on = match kind {
                        ActionKind::Press(_) => {
                            self.fx_on[slot] = !self.fx_on[slot];
                            self.fx_on[slot]
                        }
                        ActionKind::Absolute(v) => {
                            self.fx_on[slot] = v >= 64;
                            self.fx_on[slot]
                        }
                        _ => return,
                    };
                    if let Some(dev) = fx_device(unit) {
                        out.push(Routed::Command(Command::DeviceParam {
                            device: dev,
                            ctrl: 0,
                            value: on as u8,
                        }));
                    }
                    return;
                }
                let Some(v) = value else { return };
                let v = scale(v, min, max);
                if instrument == Instrument::Tr707 && fx.is_none() {
                    self.smooth(
                        (210, ctrl, 0),
                        v,
                        |c, _, value, _| Routed::StudioParam { ctrl: c, value },
                        ctrl,
                        0,
                    );
                    return;
                }
                let dev = match fx {
                    Some(unit) => fx_device(unit),
                    None => device(instrument),
                };
                let Some(dev) = dev else { return };
                self.smooth(
                    (dev.id(), ctrl, 0),
                    v,
                    |d, c, value, _| {
                        Routed::Command(Command::DeviceParam {
                            device: device_by_id(d),
                            ctrl: c,
                            value,
                        })
                    },
                    dev.id(),
                    ctrl,
                );
            }
            Resolved::Mixer { instrument, field } => {
                let Some(v) = value else { return };
                if instrument == Instrument::Tr707 {
                    // The sampler bus: level/pan/reverb send patch
                    // the settings box; the reverb send has its own
                    // command.
                    match field {
                        1 | 2 => {
                            let param = if field == 1 {
                                "sampler_level"
                            } else {
                                "sampler_pan"
                            };
                            self.smooth_param(
                                (211, field, 0),
                                v,
                                |_, _, value, param| Routed::Studio {
                                    param: param.unwrap_or("sampler_level"),
                                    value,
                                },
                                field,
                                0,
                                Some(param),
                            );
                        }
                        5 => self.smooth(
                            (211, 5, 0),
                            v,
                            |_, _, value, _| Routed::Command(Command::SamplerReverb(value)),
                            5,
                            0,
                        ),
                        _ => {}
                    }
                    return;
                }
                let Some(channel) = orb_controllers::targets::mixer_channel(instrument) else {
                    return;
                };
                self.smooth(
                    (200, channel, field),
                    v,
                    |c, f, value, _| {
                        Routed::Command(Command::MixerChannel {
                            channel: c,
                            field: f,
                            value,
                        })
                    },
                    channel,
                    field,
                );
            }
            Resolved::Master => {
                if let Some(v) = value {
                    self.smooth(
                        (201, 0, 0),
                        v,
                        |_, _, value, _| Routed::Command(Command::Master(value)),
                        0,
                        0,
                    );
                }
            }
            Resolved::Shuffle => {
                if let Some(v) = value {
                    self.smooth(
                        (202, 0, 0),
                        v,
                        |_, _, value, _| Routed::Command(Command::Shuffle(value)),
                        0,
                        0,
                    );
                }
            }
            Resolved::Dedicated { instrument, knob } => {
                let (Some(v), Some(owner)) = (value, dedicated_owner(instrument)) else {
                    return;
                };
                let channel = match owner {
                    DedicatedOwner::Fixed(c) => c,
                    DedicatedOwner::Module(_) => return,
                };
                self.smooth(
                    (212, channel, knob),
                    v,
                    |c, k, value, _| {
                        let knob = [
                            DedicatedKnob::PcfFreq,
                            DedicatedKnob::PcfAmt,
                            DedicatedKnob::DelayFeedback,
                            DedicatedKnob::DistAmount,
                        ][k as usize];
                        Routed::Command(Command::DedicatedFx {
                            owner: DedicatedOwner::Fixed(c),
                            knob,
                            value: value as f64 / 127.0,
                        })
                    },
                    channel,
                    knob,
                );
            }
            Resolved::Studio { param } => {
                if let Some(v) = value {
                    self.smooth_param(
                        (213, studio_param_index(param), 0),
                        v,
                        |_, _, value, param| Routed::Studio {
                            param: param.unwrap_or("mix"),
                            value,
                        },
                        0,
                        0,
                        Some(param),
                    );
                }
            }
            Resolved::Function {
                function,
                instance,
                instrument,
                index,
                param,
            } => self.function(
                function, instance, instrument, index, param, kind, value, pressed, out,
            ),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn function(
        &mut self,
        function: &'static str,
        instance: Instance,
        instrument: Instrument,
        index: Option<u8>,
        param: Option<&'static str>,
        kind: ActionKind,
        value: Option<u8>,
        pressed: bool,
        out: &mut RoutedBuf,
    ) {
        match function {
            "transport.play" if pressed => out.push(Routed::Command(Command::Play)),
            "transport.stop" if pressed => out.push(Routed::Command(Command::Stop)),
            "transport.play_toggle" if pressed => out.push(Routed::Command(if self.playing {
                Command::Stop
            } else {
                Command::Play
            })),
            "transport.record" if pressed => {
                out.push(Routed::Command(Command::Record(true)));
            }
            "transport.retrigger" if pressed => {
                let bar = (self.tick.max(0) / 768) * 768;
                out.push(Routed::Command(Command::Locate(bar as u32)));
            }
            "transport.tap_tempo" if pressed => out.push(Routed::TapTempo),
            "tempo.master" => {
                if let Some(v) = value {
                    // The knob sweeps 60..200 BPM.
                    let bpm = 60.0 + v as f64 / 127.0 * 140.0;
                    self.tempo = (bpm * 1000.0) as u32;
                    out.push(Routed::Command(Command::Tempo(self.tempo)));
                }
            }
            "tempo.nudge" => {
                // A performance push: while held, the tempo bends
                // by up to 4%; released, it returns. The app's
                // context tempo is the base.
                let dir = match param {
                    Some("down") => -1.0,
                    _ => 1.0,
                };
                if pressed {
                    let bent = self.tempo as f64 * (1.0 + dir * 0.04);
                    out.push(Routed::Command(Command::Tempo(bent as u32)));
                } else if matches!(kind, ActionKind::Release) {
                    out.push(Routed::Command(Command::Tempo(self.tempo)));
                }
            }
            "instance.volume" => {
                if let Some(v) = value {
                    self.smooth(
                        (214, 0, 0),
                        v,
                        |_, _, value, _| Routed::InstanceVolume(value),
                        0,
                        0,
                    );
                }
            }
            "instance.focus" if pressed => out.push(Routed::InstanceFocus(instance)),
            "instance.load_prev" if pressed => out.push(Routed::Load(-1)),
            "instance.load_next" if pressed => out.push(Routed::Load(1)),
            "instrument.focus_next" | "instrument.focus_prev" | "instrument.focus_home"
                if pressed =>
            {
                let at = INSTRUMENTS
                    .iter()
                    .position(|i| *i == self.focused)
                    .unwrap_or(0);
                let next = match function {
                    "instrument.focus_next" => (at + 1) % INSTRUMENTS.len(),
                    "instrument.focus_prev" => (at + INSTRUMENTS.len() - 1) % INSTRUMENTS.len(),
                    _ => 0,
                };
                self.focused = INSTRUMENTS[next];
                out.push(Routed::Focus(self.focused));
            }
            "instrument.pattern_on_off" if pressed => {
                let at = INSTRUMENTS
                    .iter()
                    .position(|i| *i == instrument)
                    .unwrap_or(0);
                self.pattern_on[at] = !self.pattern_on[at];
                let on = self.pattern_on[at] as u8;
                if instrument == Instrument::Tr707 {
                    out.push(Routed::StudioParam { ctrl: 0, value: on });
                } else if let Some(dev) = device(instrument) {
                    out.push(Routed::Command(Command::DeviceParam {
                        device: dev,
                        ctrl: 0,
                        value: on,
                    }));
                }
            }
            "pattern.bank" => {
                let next = match (index, param, kind) {
                    (Some(b), _, ActionKind::Press(_)) => Some(b.min(3)),
                    (_, Some("up"), ActionKind::Press(_)) => Some((self.bank + 1).min(3)),
                    (_, Some("down"), ActionKind::Press(_)) => Some(self.bank.saturating_sub(1)),
                    (_, _, ActionKind::Relative(step)) => {
                        Some((self.bank as i32 + step).clamp(0, 3) as u8)
                    }
                    _ => None,
                };
                if let Some(bank) = next {
                    self.bank = bank;
                }
            }
            "pattern.select" if pressed => {
                // Index 0..=7 selects inside the current bank
                // (`pattern.bank` moves it); index 8..=31 is the
                // pattern itself (the best-patch queue numbers a
                // pad grid 0..=31) and re-aims the bank at it, so
                // a later 0..=7 press stays in that bank. Clamping
                // 8..=31 to 7 collapsed ~1,100 bindings onto
                // pattern 7.
                let index = index.unwrap_or(0);
                let pattern = if index >= 8 {
                    index.min(31)
                } else {
                    self.bank * 8 + index
                };
                self.bank = pattern / 8;
                if instrument == Instrument::Tr707 {
                    out.push(Routed::StudioPattern(pattern));
                } else if let Some(dev) = device(instrument) {
                    out.push(Routed::Command(Command::DeviceParam {
                        device: dev,
                        ctrl: 1,
                        value: pattern,
                    }));
                }
            }
            "voice.select" => {
                // Jog page 2 sends Relative; buttons send Press.
                let next = match kind {
                    ActionKind::Relative(step) => (i32::from(self.voice) + step).clamp(0, 10) as u8,
                    ActionKind::Press(_) => index.unwrap_or(0).min(10),
                    _ => return,
                };
                self.voice = next;
                out.push(Routed::Voice {
                    instrument,
                    voice: next,
                });
            }
            "mixer.mute_focused" => {
                // The kill switches: held mutes the focused
                // instrument's channel, released brings it back.
                if let Some(channel) = orb_controllers::targets::mixer_channel(instrument) {
                    let on = !pressed;
                    out.push(Routed::Command(Command::ChannelEnabled { channel, on }));
                }
            }
            "loop.toggle" if pressed => {
                self.loop_on = !self.loop_on;
                out.push(Routed::Command(Command::LoopOn(self.loop_on)));
            }
            "live_notes" => {
                if let ActionKind::LiveNote { note, velocity } = kind {
                    if instrument == Instrument::Tr707 {
                        if velocity > 0
                            && let Some(lane) = orb_engine::tr909::gm_note(note)
                        {
                            out.push(Routed::Command(Command::StudioAudition {
                                lane: lane as u8,
                                step: 0,
                            }));
                        }
                    } else if let Some(dev) = device(instrument) {
                        out.push(Routed::Command(Command::Note {
                            device: dev,
                            note,
                            velocity,
                        }));
                    }
                }
            }
            "live_bend" => {
                if let (Some(v), Some(dev)) = (value, device(instrument)) {
                    let semis = (v as f32 / 127.0 - 0.5) * 4.0;
                    out.push(Routed::Command(Command::LiveControl {
                        device: dev,
                        control: LiveControl::PitchBend(semis),
                    }));
                }
            }
            "live_mod" => {
                if let (Some(v), Some(dev)) = (value, device(instrument)) {
                    out.push(Routed::Command(Command::LiveControl {
                        device: dev,
                        control: LiveControl::ModWheel {
                            target: LiveModTarget::Cutoff,
                            value: v,
                        },
                    }));
                }
            }
            "live_sustain" => {
                if let Some(dev) = device(instrument) {
                    out.push(Routed::Command(Command::LiveControl {
                        device: dev,
                        control: LiveControl::Sustain(pressed),
                    }));
                }
            }
            "live_transpose_latch" if pressed => {
                self.transpose_latch = !self.transpose_latch;
                out.push(Routed::TransposeLatch(self.transpose_latch));
            }
            "macro" => {
                out.push(Routed::Macro {
                    index: index.unwrap_or(0),
                    value: value.unwrap_or(if pressed { 127 } else { 0 }),
                });
            }
            "jog" => {
                if let ActionKind::Relative(step) = kind {
                    // The jog scrubs by sixteenths (48 ticks).
                    let at = (self.tick + step * 48).max(0);
                    out.push(Routed::Command(Command::Locate(at as u32)));
                }
            }
            _ => {}
        }
    }
}

/// A stable small index per studio knob name (smoothing keys).
fn studio_param_index(param: &str) -> u8 {
    match param {
        "bits" => 0,
        "rate" => 1,
        "mix" => 2,
        "return_gain" => 3,
        "predelay" => 4,
        "low_cut" => 5,
        "high_cut" => 6,
        "width" => 7,
        "sampler_level" => 8,
        "sampler_pan" => 9,
        _ => 15,
    }
}

/// A studio knob as an engine command (bitcrusher/reverb/sampler
/// bus), so no app discards it: the value is the physical 0..=127,
/// scaled to the setting's own range where it has one.
pub fn studio_command(param: &str, value: u8) -> Option<Command> {
    use orb_engine::studio::StudioParam;
    let (param, value) = match param {
        "bits" => (StudioParam::Bitcrush(3), 1 + i32::from(value) * 15 / 127),
        "rate" => (StudioParam::Bitcrush(2), i32::from(value)),
        "mix" => (StudioParam::Bitcrush(4), i32::from(value)),
        "return_gain" => (StudioParam::Reverb(1), i32::from(value)),
        "predelay" => (StudioParam::Reverb(2), i32::from(value)),
        "low_cut" => (StudioParam::Reverb(3), i32::from(value)),
        "high_cut" => (StudioParam::Reverb(4), i32::from(value)),
        "width" => (StudioParam::Reverb(5), i32::from(value)),
        "sampler_level" => (StudioParam::SamplerBus(1), i32::from(value)),
        "sampler_pan" => (StudioParam::SamplerBus(2), i32::from(value)),
        _ => return None,
    };
    Some(Command::StudioParam { param, value })
}

/// The software's current value for a resolved target, in the
/// physical knob's 0..=127 scale — what soft takeover must catch.
/// Read from the app's snapshot (device live blocks, mixer,
/// shuffle, tempo) and the 707's parameter bytes. `None` where
/// the snapshot does not carry it (dedicated FX, studio knobs):
/// those entries engage on first move instead of guessing.
pub fn software_value(
    resolved: Resolved,
    snap: &crate::Snapshot,
    studio_params: &[u8; 33],
    studio_level: u8,
    studio_pan: u8,
    gain: f32,
) -> Option<u8> {
    match resolved {
        Resolved::Param {
            instrument,
            fx,
            ctrl,
            min,
            max,
        } => {
            let byte = if instrument == Instrument::Tr707 && fx.is_none() {
                *studio_params.get(ctrl as usize)?
            } else {
                let dev = match fx {
                    Some(unit) => fx_device(unit)?,
                    None => device(instrument)?,
                };
                *snap.live[dev.id() as usize].as_slice().get(ctrl as usize)?
            };
            // Inverse of the apply-time scale: the physical
            // position that produces this software byte.
            if max <= min {
                return Some(0);
            }
            let physical =
                (f32::from(byte.clamp(min, max) - min) / f32::from(max - min) * 127.0).round();
            Some(physical.clamp(0.0, 127.0) as u8)
        }
        Resolved::Mixer { instrument, field } => {
            if instrument == Instrument::Tr707 {
                return match field {
                    1 => Some(studio_level),
                    2 => Some(studio_pan),
                    _ => None,
                };
            }
            let channel = orb_controllers::targets::mixer_channel(instrument)?;
            let ch = snap.mixer.channels[channel as usize];
            Some(match field {
                0 => ch.enabled.saturating_mul(127),
                1 => ch.level,
                2 => ch.pan,
                3 => ch.send,
                4 => ch.dist,
                5 => ch.reverb_send,
                _ => return None,
            })
        }
        Resolved::Master => Some(snap.mixer.master),
        Resolved::Shuffle => Some(snap.shuffle),
        Resolved::Function { function, .. } => match function {
            "tempo.master" => Some(
                (((snap.tempo as f32 - 60_000.0) / 140_000.0).clamp(0.0, 1.0) * 127.0).round()
                    as u8,
            ),
            "instance.volume" => Some((gain.clamp(0.0, 1.0) * 127.0).round() as u8),
            _ => None,
        },
        Resolved::Dedicated { .. } | Resolved::Studio { .. } => None,
    }
}

/// One routed output as a live-rig effect for instance `i` (the
/// standalone's one instance, the Live PA's A/B): the same
/// conversion in both apps. `None` for the outputs the app itself
/// owns (load prev/next, macro, transpose latch, instance focus
/// in the standalone) — the caller handles or declares them,
/// never drops them silently.
pub fn to_live_effect(routed: Routed, i: usize) -> Option<crate::live::LiveEffect> {
    use crate::live::{LiveEffect, LiveInstrument};
    let instrument = |inst: Instrument| match inst {
        Instrument::Tb303_1 => LiveInstrument::Tb303_1,
        Instrument::Tb303_2 => LiveInstrument::Tb303_2,
        Instrument::Tr808 => LiveInstrument::Tr808,
        Instrument::Tr909 => LiveInstrument::Tr909,
        Instrument::Tr707 | Instrument::Focused => LiveInstrument::Tr707,
    };
    Some(match routed {
        Routed::Command(command) => LiveEffect::Command {
            instance: i,
            command,
        },
        Routed::Focus(inst) => LiveEffect::FocusInstrument {
            instance: i,
            instrument: instrument(inst),
        },
        Routed::InstanceVolume(v) => LiveEffect::Gain {
            instance: i,
            value: f32::from(v) / 127.0,
        },
        Routed::TapTempo => LiveEffect::Status("Tap tempo".into()),
        Routed::Studio { param, value } => LiveEffect::Command {
            instance: i,
            command: studio_command(param, value)?,
        },
        Routed::StudioParam { ctrl, value } => {
            if ctrl == 0 {
                LiveEffect::StudioEnabled {
                    instance: i,
                    on: value != 0,
                }
            } else {
                LiveEffect::StudioKnob {
                    instance: i,
                    byte: ctrl as usize,
                    value,
                }
            }
        }
        Routed::StudioPattern(pattern) => LiveEffect::StudioPattern {
            instance: i,
            pattern,
        },
        Routed::Voice {
            instrument: inst,
            voice,
        } => LiveEffect::Voice {
            instance: i,
            instrument: instrument(inst),
            voice,
        },
        Routed::Load(_)
        | Routed::InstanceFocus(_)
        | Routed::Macro { .. }
        | Routed::TransposeLatch(_) => return None,
    })
}

fn scale(value: u8, min: u8, max: u8) -> u8 {
    if max <= min {
        return min;
    }
    let v = min as f32 + value as f32 / 127.0 * (max - min) as f32;
    v.round().clamp(min as f32, max as f32) as u8
}

fn device_by_id(id: u8) -> Device {
    match id {
        1 => Device::Tb303_1,
        2 => Device::Tb303_2,
        3 => Device::Tr808,
        4 => Device::Tr909,
        5 => Device::Delay,
        6 => Device::Distortion,
        7 => Device::Pcf,
        8 => Device::Compressor,
        _ => Device::Mixer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orb_controllers::Target;
    use orb_controllers::targets::resolve;

    fn routed(function: &str, param: Option<&str>, kind: ActionKind) -> RoutedBuf {
        let t = Target {
            function: function.into(),
            instance: Instance::A,
            instrument: Some(Instrument::Focused),
            param: param.map(str::to_string),
            index: None,
        };
        let mut r = ControllerRouting::new();
        let mut out = RoutedBuf::new();
        r.apply(resolve(&t, r.focused()).unwrap(), kind, &mut out);
        // Absolute parameters emit through the smoother's tick.
        r.tick(1000.0, &mut out);
        out
    }

    #[test]
    fn eq_knobs_move_the_focused_303() {
        // HIGH = cutoff, MID = resonance, LOW = decay (the ideal
        // BCD layout), as device parameter commands.
        for (param, ctrl) in [("high", 3), ("mid", 4), ("low", 6), ("cutoff", 3)] {
            let out = routed("instrument.param", Some(param), ActionKind::Absolute(100));
            let items = out.as_slice();
            assert!(
                matches!(
                    items.as_slice(),
                    [Routed::Command(Command::DeviceParam {
                        device: Device::Tb303_1,
                        ctrl: c,
                        value: 100
                    })] if *c == ctrl
                ),
                "{param}"
            );
        }
    }

    #[test]
    fn focus_cycles_and_pattern_selects() {
        let mut r = ControllerRouting::new();
        let mut out = RoutedBuf::new();
        let t = Target {
            function: "instrument.focus_next".into(),
            instance: Instance::A,
            instrument: None,
            param: None,
            index: None,
        };
        r.apply(
            resolve(&t, r.focused()).unwrap(),
            ActionKind::Press(127),
            &mut out,
        );
        assert!(matches!(
            out.as_slice().as_slice(),
            [Routed::Focus(Instrument::Tb303_2)]
        ));
        let t = Target {
            function: "pattern.select".into(),
            instance: Instance::A,
            instrument: Some(Instrument::Focused),
            param: None,
            index: Some(2),
        };
        out.drain().for_each(drop);
        r.apply(
            resolve(&t, r.focused()).unwrap(),
            ActionKind::Press(127),
            &mut out,
        );
        assert!(matches!(
            out.as_slice().as_slice(),
            [Routed::Command(Command::DeviceParam {
                device: Device::Tb303_2,
                ctrl: 1,
                value: 2
            })]
        ));
    }

    #[test]
    fn smoothing_glides_and_settles() {
        // Through the public path only: apply queues, tick(dt)
        // emits the ~5 ms glide. A jump must not land in one
        // step, and must settle exactly.
        let mut r = ControllerRouting::new();
        let mut out = RoutedBuf::new();
        let t = Target {
            function: "instrument.param".into(),
            instance: Instance::A,
            instrument: Some(Instrument::Tb303_1),
            param: Some("cutoff".into()),
            index: None,
        };
        let res = resolve(&t, r.focused()).unwrap();
        r.apply(res, ActionKind::Absolute(0), &mut out);
        assert!(out.is_empty(), "apply alone emits no parameter");
        r.tick(16.0, &mut out);
        assert_eq!(out.drain().count(), 1, "first value emits on tick");
        r.apply(res, ActionKind::Absolute(127), &mut out);
        assert!(out.is_empty(), "the jump is queued, not emitted");
        let mut values = Vec::new();
        for _ in 0..50 {
            r.tick(1.0, &mut out);
            for item in out.drain() {
                if let Routed::Command(Command::DeviceParam { value, .. }) = item {
                    values.push(value);
                }
            }
        }
        assert!(values.len() > 1, "glided in steps: {values:?}");
        assert!(
            values.iter().all(|v| *v <= 127) && values.windows(2).all(|w| w[1] >= w[0]),
            "monotone glide: {values:?}"
        );
        assert_eq!(values.last(), Some(&127), "settles exactly");
        // A settled knob is silent.
        r.tick(16.0, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn loop_toggle_alternates() {
        let mut r = ControllerRouting::new();
        r.set_loop_on(true);
        let mut out = RoutedBuf::new();
        let t = Target {
            function: "loop.toggle".into(),
            instance: Instance::A,
            instrument: None,
            param: None,
            index: None,
        };
        let res = resolve(&t, r.focused()).unwrap();
        r.apply(res, ActionKind::Press(127), &mut out);
        assert!(matches!(
            out.as_slice().as_slice(),
            [Routed::Command(Command::LoopOn(false))]
        ));
        out.drain().for_each(drop);
        r.apply(res, ActionKind::Press(127), &mut out);
        assert!(matches!(
            out.as_slice().as_slice(),
            [Routed::Command(Command::LoopOn(true))]
        ));
    }

    #[test]
    fn fx_toggle_alternates_and_release_is_silent() {
        // Slot 1 = Delay. Seeded on (the snapshot truth), so the
        // first press switches it off, the next back on; the
        // release between presses emits nothing.
        let mut r = ControllerRouting::new();
        r.set_fx_on([false, true, false, false]);
        let mut out = RoutedBuf::new();
        let t = Target {
            function: "fx.toggle".into(),
            instance: Instance::A,
            instrument: Some(Instrument::Focused),
            param: None,
            index: Some(1),
        };
        let res = resolve(&t, r.focused()).unwrap();
        for want in [0u8, 1] {
            r.apply(res, ActionKind::Press(127), &mut out);
            assert!(
                matches!(
                    out.as_slice().as_slice(),
                    [Routed::Command(Command::DeviceParam {
                        device: Device::Delay,
                        ctrl: 0,
                        value
                    })] if *value == want
                ),
                "want {want}: {:?}",
                out.as_slice().len()
            );
            out.drain().for_each(drop);
            r.apply(res, ActionKind::Release, &mut out);
            assert!(out.is_empty(), "release is silent");
        }
        // Another slot alternates independently (0 = PCF, seeded
        // off, so its first press switches it on).
        let t = Target {
            index: Some(0),
            ..t
        };
        let res = resolve(&t, r.focused()).unwrap();
        r.apply(res, ActionKind::Press(127), &mut out);
        assert!(matches!(
            out.as_slice().as_slice(),
            [Routed::Command(Command::DeviceParam {
                device: Device::Pcf,
                ctrl: 0,
                value: 1
            })]
        ));
    }

    #[test]
    fn pattern_select_index_past_7_is_the_pattern_itself() {
        // A pad grid numbered 0..=31: index 20 selects pattern
        // 20 (not bank*8+7), re-aims the bank at 2, so the next
        // in-bank index 2 selects 18; index past 31 clamps.
        let mut r = ControllerRouting::new();
        let mut out = RoutedBuf::new();
        let select = |r: &mut ControllerRouting, out: &mut RoutedBuf, index: u8| {
            let t = Target {
                function: "pattern.select".into(),
                instance: Instance::A,
                instrument: Some(Instrument::Tb303_1),
                param: None,
                index: Some(index),
            };
            r.apply(
                resolve(&t, r.focused()).unwrap(),
                ActionKind::Press(127),
                out,
            );
            let value = match out.as_slice().as_slice() {
                [Routed::Command(Command::DeviceParam { ctrl: 1, value, .. })] => *value,
                _ => panic!("one pattern command"),
            };
            out.drain().for_each(drop);
            value
        };
        assert_eq!(select(&mut r, &mut out, 20), 20);
        assert_eq!(select(&mut r, &mut out, 2), 18);
        assert_eq!(select(&mut r, &mut out, 31), 31);
        assert_eq!(select(&mut r, &mut out, 40), 31);
        assert_eq!(select(&mut r, &mut out, 0), 24);
    }
}

/// One device's compiled map with a routing per instance: the
/// standalone uses routing 0 (a two-instance map's B side has no
/// second rack there), the Live PA uses both, and a target naming
/// instance A/B lands on that side. The same application point in
/// every app, so a map means the same everywhere.
pub struct InstanceMaps {
    compiled: Option<orb_controllers::compiled::CompiledMap>,
    routings: [ControllerRouting; 2],
}

impl Default for InstanceMaps {
    fn default() -> Self {
        Self::new()
    }
}

impl InstanceMaps {
    pub fn new() -> Self {
        Self {
            compiled: None,
            routings: [ControllerRouting::new(), ControllerRouting::new()],
        }
    }

    pub fn from_compiled(compiled: orb_controllers::compiled::CompiledMap) -> Self {
        Self {
            compiled: Some(compiled),
            routings: [ControllerRouting::new(), ControllerRouting::new()],
        }
    }

    /// Set (or clear) the map, compiled by the caller on a
    /// non-real-time thread. The routings reset: a new map starts
    /// with fresh focus/bank/smoothing, and the caller seeds the
    /// pickup from the current snapshot ([`Self::seed_software`]).
    pub fn set_map(&mut self, map: Option<orb_controllers::compiled::CompiledMap>) {
        self.compiled = map;
        self.routings = [ControllerRouting::new(), ControllerRouting::new()];
    }

    pub fn has_map(&self) -> bool {
        self.compiled.is_some()
    }

    pub fn routing(&mut self, i: usize) -> &mut ControllerRouting {
        &mut self.routings[i.min(1)]
    }

    /// Focus changed: focused-target pickup entries re-arm, so an
    /// engaged knob never jumps the next machine's parameter.
    pub fn set_focused(&mut self, i: usize, instrument: Instrument) {
        let i = i.min(1);
        if self.routings[i].focused() != instrument {
            self.routings[i].set_focused(instrument);
            if let Some(compiled) = &mut self.compiled {
                compiled.rearm_focused(i);
            }
        }
    }

    /// Seed the pickup from each instance's snapshot (map load /
    /// switch): `value_of` resolves a target against that
    /// instance's focus and reads its software value.
    pub fn seed_software(
        &mut self,
        mut value_of: impl FnMut(usize, &orb_controllers::Target, Instrument) -> Option<u8>,
    ) {
        let focused = [self.routings[0].focused(), self.routings[1].focused()];
        if let Some(compiled) = &mut self.compiled {
            compiled.seed_software(|target| {
                let i = match target.instance {
                    orb_controllers::Instance::B => 1,
                    _ => 0,
                };
                value_of(i, target, focused[i])
            });
        }
    }

    /// Refresh the pickup from the snapshots (panel edit /
    /// automation / load), per frame.
    pub fn refresh_software(
        &mut self,
        mut value_of: impl FnMut(usize, &orb_controllers::Target, Instrument) -> Option<u8>,
    ) {
        let focused = [self.routings[0].focused(), self.routings[1].focused()];
        if let Some(compiled) = &mut self.compiled {
            compiled.refresh_software(|target| {
                let i = match target.instance {
                    orb_controllers::Instance::B => 1,
                    _ => 0,
                };
                value_of(i, target, focused[i])
            });
        }
    }

    /// Feed one message from this device. Outputs are tagged by
    /// instance through `out[i]`. `learned` is the Learn override
    /// check (channel+CC / channel+note): a learned control is
    /// never claimed by the map. `false`: not claimed (generic
    /// live notes / Learn / Standard on that source).
    pub fn feed(
        &mut self,
        msg: orb_controllers::MidiMessage,
        learned: impl Fn(orb_controllers::MidiMessage) -> bool,
        out: &mut [RoutedBuf; 2],
    ) -> bool {
        use orb_controllers::compiled::{MAX_ACTIONS, RtAction};
        if learned(msg) {
            return false;
        }
        let Some(compiled) = self.compiled.as_mut() else {
            return false;
        };
        let mut actions = [RtAction::default(); MAX_ACTIONS];
        let n = compiled.feed(msg, &mut actions);
        if !compiled.last_consumed() {
            return false;
        }
        for action in &actions[..n] {
            let Some(target) = compiled.target(action.entry) else {
                continue;
            };
            let dest = match target.instance {
                orb_controllers::Instance::B => 1,
                _ => 0,
            };
            let focused = self.routings[dest].focused();
            let Some(resolved) = orb_controllers::targets::resolve(target, focused) else {
                continue;
            };
            self.routings[dest].apply(resolved, action.kind, &mut out[dest]);
        }
        true
    }

    /// Emit the smoothed parameter outputs for `dt_ms` elapsed
    /// (the apps call this per frame/block with the real dt).
    pub fn tick(&mut self, dt_ms: f32, out: &mut [RoutedBuf; 2]) {
        for (routing, out) in self.routings.iter_mut().zip(out.iter_mut()) {
            routing.tick(dt_ms, out);
        }
    }
}

#[cfg(test)]
mod instance_maps_tests {
    use super::*;
    use orb_controllers::{ControllerMap, MidiMessage};

    #[test]
    fn live_pa_two_instances_apply_the_ideal_bcd_map() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../controllers/maps/behringer-bcd3000-reborn.json");
        let map = ControllerMap::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut maps =
            InstanceMaps::from_compiled(orb_controllers::compiled::CompiledMap::compile(&map));
        // Left EQ HIGH = instance A focused cutoff; right EQ HIGH
        // = instance B. Find both bindings from the map itself.
        let eq = |inst| {
            map.controls
                .iter()
                .find(|c| {
                    c.target.as_ref().is_some_and(|t| {
                        t.function == "instrument.param"
                            && t.param.as_deref() == Some("high")
                            && t.instance == inst
                            && c.modifier.is_none()
                    })
                })
                .unwrap()
        };
        let (a, b) = (
            eq(orb_controllers::Instance::A),
            eq(orb_controllers::Instance::B),
        );
        let cc = |c: &orb_controllers::Control, v| match c.midi {
            orb_controllers::MidiBinding::Cc { channel, number } => MidiMessage::ControlChange {
                channel,
                number,
                value: v,
            },
            _ => panic!("EQ is a CC"),
        };
        let mut out = [RoutedBuf::new(), RoutedBuf::new()];
        assert!(maps.feed(cc(a, 100), |_| false, &mut out));
        maps.tick(1000.0, &mut out);
        assert!(out[0].drain().any(|r| matches!(
            r,
            Routed::Command(Command::DeviceParam {
                ctrl: 3,
                value: 100,
                ..
            })
        )));
        assert!(out[1].is_empty());
        assert!(maps.feed(cc(b, 90), |_| false, &mut out));
        maps.tick(1000.0, &mut out);
        assert!(out[1].drain().any(|r| matches!(
            r,
            Routed::Command(Command::DeviceParam {
                ctrl: 3,
                value: 90,
                ..
            })
        )));
        // Unknown message: not claimed, generic path.
        assert!(!maps.feed(
            MidiMessage::NoteOn {
                channel: 16,
                number: 60,
                velocity: 100
            },
            |_| false,
            &mut out
        ));
        // Learn override: a learned control is never claimed,
        // by channel+CC and by channel+note alike.
        assert!(!maps.feed(cc(a, 50), |_| true, &mut out));
    }

    #[test]
    fn standalone_sweep_refresh_per_frame_settles_on_final_value() {
        // Standalone/Live PA path: seed the pickup, sweep the EQ
        // knob with intermediate CCs, tick the ~5 ms smoother and
        // refresh from the (lagging) software value every frame.
        // The refresh must not re-arm mid-glide.
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../controllers/maps/behringer-bcd3000-reborn.json");
        let map = ControllerMap::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut maps =
            InstanceMaps::from_compiled(orb_controllers::compiled::CompiledMap::compile(&map));
        let eq = map
            .controls
            .iter()
            .find(|c| {
                c.target.as_ref().is_some_and(|t| {
                    t.function == "instrument.param"
                        && t.param.as_deref() == Some("high")
                        && t.instance == orb_controllers::Instance::A
                        && c.modifier.is_none()
                })
            })
            .unwrap();
        let cc = |v| match eq.midi {
            orb_controllers::MidiBinding::Cc { channel, number } => MidiMessage::ControlChange {
                channel,
                number,
                value: v,
            },
            _ => panic!("EQ is a CC"),
        };
        let mut out = [RoutedBuf::new(), RoutedBuf::new()];
        let mut software = 64u8;
        maps.seed_software(|_, _, _| Some(64));
        let frame = |maps: &mut InstanceMaps, out: &mut [RoutedBuf; 2], software: &mut u8| {
            // One fast frame: tick the smoother, adopt what it
            // emitted as the software value, refresh the pickup.
            maps.tick(1.45, out);
            for r in out[0].drain() {
                if let Routed::Command(Command::DeviceParam { ctrl: 3, value, .. }) = r {
                    *software = value;
                }
            }
            let current = *software;
            maps.refresh_software(|_, _, _| Some(current));
        };
        assert!(maps.feed(cc(63), |_| false, &mut out));
        frame(&mut maps, &mut out, &mut software);
        for knob in [90u8, 100, 110, 127] {
            assert!(
                maps.feed(cc(knob), |_| false, &mut out),
                "claimed at {knob}"
            );
            frame(&mut maps, &mut out, &mut software);
            assert!(
                software < knob,
                "software {software} still gliding behind knob {knob}"
            );
        }
        // Let the glide settle: refresh keeps agreeing, the final
        // value lands and the knob stays engaged.
        for _ in 0..60 {
            frame(&mut maps, &mut out, &mut software);
        }
        assert_eq!(software, 127, "settled on the final value");
        assert!(maps.feed(cc(120), |_| false, &mut out));
        frame(&mut maps, &mut out, &mut software);
        assert!(software < 127, "still engaged after settling: {software}");
    }
}
