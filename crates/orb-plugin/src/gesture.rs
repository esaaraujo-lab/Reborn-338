//! The host gestures of the editor (docs/plugin.md section 10, "Host gestures"): the rack
//! plugin's and the single-machine plugins', which share this editor and these parameters.
//!
//! A drag of a knob or fader is one gesture: begin at the press ([`Gestures::hold`]), a set
//! for each value ([`Gestures::set`]), end at the release. A begin/set/end for every value
//! looks to the host like many short touches, and in a touch automation mode it returns to
//! the old curve after each (spikes in Cubase). Every other change is a complete gesture of
//! its own, also inside a drag of another parameter (a song loaded in mid-drag): a gesture
//! is per parameter in VST3, and never nested for the same one.
//!
//! **The parameter holds the value before the host hears of it.** While the host processes,
//! nice-plug's setter calls `performEdit` and leaves the parameter as it was until the host
//! sends the change back, so a host that asks (`getParamNormalized`) during the edit got the
//! old value. Steinberg's own editor binding sets the controller first, so the parameter is
//! written here first ([`crate::instance::HostParam::write`]).
//!
//! **The user's hand wins over automation played back.** The host may write its old curve
//! into the parameter at each buffer of a drag. The process side therefore plays the value
//! of the open gesture ([`Held`]) whatever the parameter holds, and the parameter is
//! written again at each frame and before the end of the gesture ([`Gestures::hold`]).
//!
//! Ported from OpenRB-338 upstream (pingw33n, GPL-3.0), commit 6325b6e, adapted: there is
//! no separate effect plugin here, the rack and the singles share `OrbParams`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use nice_plug::context::gui::GuiContext;

use crate::editor::guard;
use crate::instance::{HostParam, OrbParams};

/// The value the user gives a parameter in the gesture going on: the process side plays it
/// instead of the parameter's own (`OrbParams::values`). One atomic word.
#[derive(Default)]
pub struct Held(AtomicU64);

impl Held {
    /// Parameter `i` at `v`, or none.
    fn put(&self, held: Option<(usize, i32)>) {
        let w = held.map_or(0, |(i, v)| (i as u64 + 1) << 32 | u64::from(v as u32));
        self.0.store(w, Ordering::Release);
    }

    pub fn get(&self) -> Option<(usize, i32)> {
        let w = self.0.load(Ordering::Acquire);
        (w != 0).then(|| ((w >> 32) as usize - 1, w as u32 as i32))
    }

    /// Puts the held value into `values`, the parameters' (no lock, no allocation).
    pub fn apply(&self, values: &mut [i32]) {
        if let Some((i, v)) = self.get()
            && let Some(x) = values.get_mut(i)
        {
            *x = v;
        }
    }
}

/// The way of an open editor to its host's parameters. At most one drag's gesture is open (a
/// complete one of another parameter may come inside it); dropping this (the editor closes,
/// or its frame panicked) ends it.
pub struct Gestures {
    params: Arc<OrbParams>,
    gui: GuiContext,
    /// The parameter whose gesture is open. Never locked during a call to the host, which
    /// may call the plugin back.
    open: Mutex<Option<usize>>,
}

impl Gestures {
    pub fn new(params: Arc<OrbParams>, gui: GuiContext) -> Self {
        Gestures {
            params,
            gui,
            open: Mutex::new(None),
        }
    }

    /// The user has hold of the control of parameter `i`, or of none: ends the gesture of
    /// another one and begins this one's. When it is so already, the parameter takes the
    /// drag's value again where the host's playback replaced it.
    pub fn hold(&self, i: Option<usize>) {
        let was = std::mem::replace(&mut *self.open.lock().unwrap_or_else(|e| e.into_inner()), i);
        if was == i {
            i.into_iter().for_each(|p| self.keep(p));
            return;
        }
        if let Some(p) = was {
            self.end(p);
        }
        if let Some(p) = i {
            self.begin(p);
        }
    }

    /// Sets parameter `i` to `v` (a continuous one to the float of the integer). In its
    /// open gesture the value always goes to the host: the parameter's own value may be the
    /// host's playback. Else a complete gesture, and nothing when it holds `v`.
    pub fn set(&self, i: usize, v: i32) {
        let open = *self.open.lock().unwrap_or_else(|e| e.into_inner()) == Some(i);
        if open {
            self.value(i, v);
        } else if self.params.param_at(i).value() != v {
            // (it may come in mid-drag of another parameter, whose value stays held
            // throughout)
            self.begin(i);
            self.perform(i, v);
            // the host may have written its own value during the call
            self.params.param_at(i).write(v);
            self.end_edit(i);
        }
    }

    /// Writes the value of the gesture of parameter `i` into it again, if it has one yet.
    fn keep(&self, i: usize) {
        if let Some((p, v)) = self.params.held.get()
            && p == i
        {
            self.params.param_at(i).write(v);
        }
    }

    fn begin(&self, i: usize) {
        let s = self.gui.param_setter();
        match self.params.param_at(i) {
            HostParam::Stepped(p) => s.begin_set_parameter(p),
            HostParam::Continuous(p, _) => s.begin_set_parameter(p),
        }
    }

    /// A value of the open gesture.
    fn value(&self, i: usize, v: i32) {
        self.params.held.put(Some((i, v)));
        self.perform(i, v);
    }

    /// Writes the parameter, then tells the host.
    fn perform(&self, i: usize, v: i32) {
        self.params.param_at(i).write(v);
        let s = self.gui.param_setter();
        match self.params.param_at(i) {
            HostParam::Stepped(p) => s.set_parameter(p, v),
            HostParam::Continuous(p, _) => s.set_parameter(p, v as f32),
        }
    }

    /// Ends the open gesture.
    fn end(&self, i: usize) {
        /// Lets go of the held value, also when the host call panics (see `drop`).
        struct Release<'a>(&'a Held);
        impl Drop for Release<'_> {
            fn drop(&mut self) {
                self.0.put(None);
            }
        }
        let _release = Release(&self.params.held);
        self.keep(i);
        self.end_edit(i);
    }

    fn end_edit(&self, i: usize) {
        let s = self.gui.param_setter();
        match self.params.param_at(i) {
            HostParam::Stepped(p) => s.end_set_parameter(p),
            HostParam::Continuous(p, _) => s.end_set_parameter(p),
        }
    }
}

impl Drop for Gestures {
    fn drop(&mut self) {
        // nice-plug's context panics when the plugin itself is gone (a host that destroys it
        // without closing the window first): there is no host to tell then
        let _ = guard("last gesture", || self.hold(None));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{OnceLock, Weak};

    use nice_plug::prelude::*;

    use super::*;

    /// A host that calls the editor back from inside every call; `gone`: the plugin is
    /// destroyed, and a call panics as nice-plug's context does.
    #[derive(Default)]
    struct Host {
        log: Mutex<Vec<&'static str>>,
        back: OnceLock<Weak<Gestures>>,
        gone: bool,
        /// The held value at each call.
        held: Mutex<Vec<Option<(usize, i32)>>>,
    }

    impl Host {
        fn call(&self, what: &'static str) {
            self.log.lock().unwrap().push(what);
            assert!(!self.gone, "the plugin is gone");
            if let Some(g) = self.back.get().and_then(Weak::upgrade) {
                self.held.lock().unwrap().push(g.params.held.get());
                let open = *g.open.try_lock().expect("not locked during a host call");
                g.hold(open);
            }
        }
    }

    impl GuiContextInner for Host {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Vst3
        }
        unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {
            self.call("begin");
        }
        unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {
            self.call("set");
        }
        unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {
            self.call("end");
        }
        fn get_state(&self) -> PluginState {
            unimplemented!()
        }
        fn set_state(&self, _: PluginState) {}
        fn request_restart(&self) {}
    }

    fn gestures(host: &Arc<Host>) -> Arc<Gestures> {
        let params = Arc::new(OrbParams::new());
        Arc::new(Gestures::new(params, GuiContext::new(host.clone())))
    }

    #[test]
    fn a_drag_is_one_gesture_and_dropping_ends_once() {
        let host = Arc::new(Host::default());
        let g = gestures(&host);
        let _ = host.back.set(Arc::downgrade(&g));
        g.hold(Some(0));
        g.hold(Some(0));
        g.set(0, 5);
        g.set(0, 6);
        g.set(0, 7);
        // another control: the first one's gesture ends
        g.hold(Some(1));
        drop(g);
        let log = host.log.lock().unwrap().clone();
        assert_eq!(log, ["begin", "set", "set", "set", "end", "begin", "end"]);
    }

    /// Another parameter set in mid-drag: its complete gesture is inside the drag's, whose
    /// value the process side plays at every moment of it.
    #[test]
    fn another_parameters_gesture_leaves_the_drags_value_held() {
        let host = Arc::new(Host::default());
        let g = gestures(&host);
        let _ = host.back.set(Arc::downgrade(&g));
        g.hold(Some(0));
        g.set(0, 5);
        let other = g.params.param_at(1).value() + 1;
        g.set(1, other);
        assert_eq!(g.params.held.get(), Some((0, 5)));
        assert_eq!(g.params.param_at(1).value(), other);
        assert_eq!(g.params.values()[0], 5, "the process side plays the drag");
        g.hold(None);
        let log = host.log.lock().unwrap().clone();
        assert_eq!(log, ["begin", "set", "begin", "set", "end", "end"]);
        let held = host.held.lock().unwrap().clone();
        assert_eq!(held[0], None);
        assert_eq!(held[1..], [Some((0, 5)); 5]);
        assert_eq!(g.params.held.get(), None);
    }

    #[test]
    fn dropping_after_the_plugin_is_gone_does_not_panic() {
        let host = Arc::new(Host {
            gone: true,
            ..Host::default()
        });
        let g = gestures(&host);
        let params = g.params.clone();
        *g.open.lock().unwrap() = Some(0);
        params.held.put(Some((0, 5)));
        drop(g);
        assert_eq!(*host.log.lock().unwrap(), ["end"]);
        assert_eq!(params.held.get(), None, "the parameter is the host's again");
    }
}
