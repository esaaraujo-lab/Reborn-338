//! One window/process for the studio and Live PA (Elton, 16/12/2026).
//!
//! Menu Live PA > Abrir Live PA switches this host to the internal
//! Live PA on desktop, Android and web — never a sibling `live` binary
//! (the APK looked for it in `/system/bin`), never another page. The
//! top strip's "← Reborn" switches back. Both sides keep their state;
//! the side left behind stops and releases audio/MIDI ports.

use orb_live::app::LiveApp;
use orb_ui::app::App;

pub struct HostApp {
    studio: App,
    live: Option<LiveApp>,
    in_live: bool,
    live_started: bool,
    studio_midi: bool,
}

impl HostApp {
    pub fn new(studio: App) -> Self {
        Self {
            studio,
            live: None,
            in_live: false,
            live_started: false,
            studio_midi: false,
        }
    }

    fn enter_live(&mut self, ctx: &egui::Context) {
        self.studio_midi = self.studio.suspend_for_live_pa();
        if self.live.is_none() {
            self.live = Some(LiveApp::new_with_ctx(ctx));
        }
        let live = self.live.as_mut().expect("live just made");
        LiveApp::apply_theme(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        if self.live_started {
            live.resume();
        }
        #[cfg(target_arch = "wasm32")]
        {
            match orb_ui::web::take_live_audio() {
                Ok((a, b, out)) => {
                    if let Err(e) = live.enter_web(a, b, out) {
                        live.report_error(e);
                    }
                }
                Err(e) => live.report_error(e),
            }
        }
        self.live_started = true;
        self.in_live = true;
        ctx.request_repaint();
    }

    fn exit_live(&mut self, ctx: &egui::Context) {
        if let Some(live) = &mut self.live {
            #[cfg(target_arch = "wasm32")]
            let out = live.take_web_output();
            live.suspend();
            #[cfg(target_arch = "wasm32")]
            if let Some(out) = out {
                orb_ui::web::restore_live_audio(out);
            }
        }
        self.studio.resume_from_live_pa(self.studio_midi);
        self.in_live = false;
        ctx.set_theme(egui::ThemePreference::Dark);
        ctx.request_repaint();
    }
}

#[cfg(target_arch = "wasm32")]
impl orb_ui::web::BackgroundTick for HostApp {
    fn background_tick(&mut self) {
        // the studio's radio keeps advancing in the background; in Live PA
        // the studio is suspended and its radio waits with it
        if !self.in_live {
            orb_ui::web::BackgroundTick::background_tick(&mut self.studio);
        }
    }
}

impl eframe::App for HostApp {
    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(&mut *self)
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if self.in_live {
            // Unsaved studio changes still guard the window close in Live:
            // cancel + switch back so the prompt is visible.
            let ctx = ui.ctx().clone();
            self.studio.close_check(&ctx);
            if self.studio.prompt_rect().is_some() {
                self.exit_live(&ctx);
                eframe::App::ui(&mut self.studio, ui, frame);
                return;
            }
            self.studio.close_if_allowed(&ctx);
            let live = self.live.as_mut().expect("in live");
            eframe::App::ui(live, ui, frame);
            if live.take_return_request() {
                self.exit_live(&ui.ctx().clone());
            }
        } else {
            eframe::App::ui(&mut self.studio, ui, frame);
            if self.studio.take_live_pa_request() {
                self.enter_live(&ui.ctx().clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_live_pa_is_an_internal_request_never_a_spawn() {
        let mut app = App::new(orb_ui::model::Panel::new(), None);
        app.command(orb_ui::menu::Cmd::OpenLivePa);
        assert!(app.take_live_pa_request());
        assert!(!app.take_live_pa_request());
        let had_midi = app.suspend_for_live_pa();
        app.resume_from_live_pa(had_midi);
    }
}
