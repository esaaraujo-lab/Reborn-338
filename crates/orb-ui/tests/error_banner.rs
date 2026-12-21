//! O banner de erro único, headless: um Abrir que falha mostra o banner em
//! PT, ele não bloqueia painel/menu/atalhos/janelas, só o Fechar fecha,
//! erros fazem fila, erro repetido vai para o mesmo banner e informação
//! fica na linha de status.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_ui::app::{App, View, rack_areas};
use orb_ui::browser::Mode;
use orb_ui::layout::{self, PANEL_H, PANEL_W};
use orb_ui::link::Link;
use orb_ui::menu::{Cmd, MENU_H};
use orb_ui::model::Panel;

/// A temp config dir shared by all tests in this binary, so the Reborn folder
/// (the mods the app downloaded) is empty and the first-run download goes
/// there, not to the real config dir. Set once; the download is off in the
/// harness too, so no test paints a download status.
fn test_config_dir() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        // SAFETY: set once, before any App is created; all tests share the dir.
        unsafe { std::env::set_var("ORB_UI_CONFIG", dir.path().join("ui.toml")) };
        dir
    })
    .path()
}

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    /// The player's audio side, kept alive for the link.
    _audio: Option<orb_player::Audio>,
    /// What the frames asked to put on the clipboard (`OutputCommand::CopyText`).
    copied: Vec<String>,
}

impl Harness {
    /// An app with the menu bar and no player, in a window as high as the panel and the bar.
    fn new() -> Self {
        test_config_dir();
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        app.disable_mod_downloads();
        app.disable_kit_library();
        app.menu = true;
        let mut h = Self {
            ctx,
            app,
            time: 0.0,
            _audio: None,
            copied: Vec::new(),
        };
        h.frame(vec![]);
        h
    }

    /// The same with the player the panel drives, as OpenRB-338 runs.
    fn with_player() -> Self {
        let mut h = Self::new();
        let tables = Arc::new(Tables::new());
        let (link, audio) = Link::new(tables, Some(rbm::standard::builtin_samples()));
        h.app.link = Some(link);
        h.app.samples = Some(rbm::standard::builtin_samples());
        h._audio = Some(audio);
        h.settle();
        h
    }

    /// A frame; the debug text of the shapes it painted (the labels drawn show in it).
    fn frame(&mut self, mut events: Vec<Event>) -> String {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(PANEL_W, PANEL_H + MENU_H),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        for c in &out.platform_output.commands {
            if let egui::OutputCommand::CopyText(t) = c {
                self.copied.push(t.clone());
            }
        }
        out.textures_delta.clear();
        format!("{:?}", out.shapes)
    }

    /// A few frames, so that the layers of the last one are known to the hit tests.
    fn settle(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }

    fn click(&mut self, p: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame(vec![ev(true)]);
        self.frame(vec![ev(false)]);
    }

    /// The center of the control `id` on screen, through the fit
    /// `App::show` uses (menu bar above, the banner's reserved strip
    /// while it shows, the status line's while it shows).
    fn center(&self, id: &str) -> Pos2 {
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H + MENU_H));
        let (_, area) = rack_areas(
            win,
            self.app.menu,
            self.app.is_plugin(),
            self.app.status.is_some(),
            self.app.error_open(),
        );
        let size = self.app.skin().layout().size;
        let view = View::fit_size_margined(area, 1.0, size);
        view.origin + Vec2::new(c.x + c.w / 2.0, c.y + c.h / 2.0) * view.scale
    }

    fn click_close(&mut self) {
        let ok = self.app.error_close_rect().expect("o banner é desenhado");
        self.click(ok.center());
    }
}

/// What reaches the panel of the app: the events its controls and keys made.
fn panel_events(h: &Harness) -> usize {
    h.app.panel.events.len()
}

/// Abre o banner com um Abrir que falha.
fn open_banner(h: &mut Harness) {
    h.app.open_song(Path::new("/no/such/dir/song.rbs"));
    h.settle();
}

#[test]
fn a_failed_open_shows_the_banner_with_the_message() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Harness::with_player();
    assert!(!h.app.error_open());
    assert!(h.app.error_close_rect().is_none());

    // a file that is not there
    let missing = dir.path().join("missing.rbs");
    h.app.open_song(&missing);
    assert!(h.app.error_open());
    h.settle();
    let shapes = h.frame(vec![]);
    let message = h.app.error().unwrap().to_owned();
    assert!(message.contains("missing.rbs"), "{message}");
    assert!(shapes.contains("Erro"), "o título em PT");
    assert!(
        shapes.contains("missing.rbs"),
        "the message is drawn: {shapes}"
    );
    assert!(shapes.contains("Fechar"), "o botão em PT");
    assert!(shapes.contains("Copiar"), "a ação de copiar");
    assert!(h.app.error_close_rect().is_some());
    assert_eq!(h.app.status, None, "não na linha de status");
    h.click_close();
    assert!(!h.app.error_open());

    // a file that is not a song: the same box, with the reader's message
    let bad = dir.path().join("bad.rbs");
    std::fs::write(&bad, b"this is not a song").unwrap();
    h.app.open_song(&bad);
    let message = h.app.error().unwrap().to_owned();
    assert!(message.contains("bad.rbs"), "{message}");
    h.settle();
    let shapes = h.frame(vec![]);
    assert!(shapes.contains("bad.rbs"), "{shapes}");
    // the song open as it was: the new empty one, still untitled
    assert_eq!(h.app.doc.path, None);

    // without a player there is nothing to open the song in: the same box
    let mut h = Harness::new();
    h.app.open_song(&missing);
    assert_eq!(h.app.error(), Some("Não há player para abrir a música."));
}

#[test]
fn the_banner_blocks_nothing_panel_menu_shortcuts_and_windows_work() {
    let mut h = Harness::new();
    open_banner(&mut h);
    assert!(h.app.error_open());
    h.app.panel.events.clear();
    // clique no painel chega ao painel e não fecha o banner
    h.click(h.center("transport.play"));
    assert!(
        panel_events(&h) > 0,
        "Play recebe o clique com o banner aberto"
    );
    assert!(h.app.error_open());
    let focus = h.app.panel.focus;
    h.key(Key::ArrowDown, Modifiers::NONE);
    assert_ne!(h.app.panel.focus, focus, "Down move a linha de foco");
    // menu abre com o banner aberto
    h.click(Pos2::new(14.0, MENU_H / 2.0));
    assert!(egui::Popup::is_any_open(&h.ctx), "o menu Arquivo abre");
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.error_open(), "Escape não fecha o banner");
    // atalho funciona
    let ctrl = Modifiers {
        command: true,
        ctrl: true,
        ..Modifiers::NONE
    };
    h.key(Key::O, ctrl);
    assert!(
        h.app.browsing(),
        "Ctrl+O abre o browser com o banner aberto"
    );
    assert!(h.app.error_open());

    // janela aberta recebe as teclas dela; o banner fica
    let mut h = Harness::new();
    h.app.command(Cmd::KeyHelp);
    h.settle();
    assert!(h.app.key_help_is_open());
    open_banner(&mut h);
    h.key(Key::Escape, Modifiers::NONE);
    assert!(!h.app.key_help_is_open(), "Escape fecha a janela");
    assert!(h.app.error_open(), "e não o banner");
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
}

#[test]
fn the_unsaved_prompt_keeps_its_keys_while_the_banner_is_open() {
    let mut h = Harness::new();
    h.app.doc.modified = true;
    assert!(!h.app.request_close());
    assert!(h.app.prompting());
    open_banner(&mut h);
    // Escape cancela o prompt, não o banner
    h.key(Key::Escape, Modifiers::NONE);
    assert!(!h.app.prompting(), "o prompt recebeu o Escape");
    assert!(h.app.error_open(), "o banner continua");
}

#[test]
fn only_fechar_closes_the_banner_and_advances_the_queue() {
    let mut h = Harness::new();
    open_banner(&mut h);
    // clique fora, Escape, Enter e Space não fecham
    for p in [
        Pos2::new(3.0, MENU_H + 3.0),
        Pos2::new(PANEL_W - 3.0, PANEL_H),
        h.center("transport.play"),
    ] {
        h.click(p);
        assert!(h.app.error_open(), "clique em {p:?} não fecha");
    }
    for key in [Key::Escape, Key::Enter, Key::Space] {
        h.key(key, Modifiers::NONE);
        assert!(h.app.error_open(), "{key:?} não fecha o banner");
    }
    // Fechar fecha só o primeiro da fila
    let mut h = Harness::new();
    h.app.fail("one");
    h.app.fail("two");
    h.settle();
    let close = h.app.error_close_rect().unwrap();
    let copy = h.app.error_copy_rect().unwrap();
    assert!(close.width() > 0.0 && copy.width() > 0.0);
    h.click_close();
    assert_eq!(h.app.error(), Some("two"));
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
    assert!(h.app.error_close_rect().is_none());
}

#[test]
fn the_banner_does_not_steal_focus() {
    let mut h = Harness::new();
    open_banner(&mut h);
    assert!(
        h.ctx.memory(|m| m.focused().is_none()),
        "o banner não rouba o foco"
    );
    assert!(h.app.error_open());
}

#[test]
fn errors_queue_one_banner_at_a_time_in_order() {
    let mut h = Harness::new();
    h.app.fail("first error");
    h.app.fail("second error");
    h.settle();
    assert_eq!(h.app.error(), Some("first error"));
    let shapes = h.frame(vec![]);
    assert!(shapes.contains("first error"));
    assert!(!shapes.contains("second error"), "one box at a time");
    assert!(
        shapes.contains("+1 erro na fila"),
        "a fila é mostrada em PT"
    );
    h.click_close();
    assert_eq!(h.app.error(), Some("second error"));
    let shapes = h.frame(vec![]);
    assert!(shapes.contains("second error"));
    assert!(!shapes.contains("first error"));
    assert!(!shapes.contains("na fila"));
    h.click_close();
    assert!(!h.app.error_open());
    let shapes = h.frame(vec![]);
    assert!(!shapes.contains("second error"));
    // an error that comes while one is shown waits for it
    h.app.fail("third error");
    h.app.fail("fourth error");
    h.settle();
    h.click_close();
    assert_eq!(h.app.error(), Some("fourth error"));
}

#[test]
fn information_stays_on_the_status_line() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("mods");
    std::fs::create_dir(&folder).unwrap();
    let mut h = Harness::new();
    h.app.settings.mods_dir = Some(folder.clone());
    h.app.command(Cmd::RefreshMods);
    let want = format!(
        "Mod list refreshed: 0 mods in {} (+0, -0)",
        folder.display()
    );
    assert_eq!(h.app.status.as_deref(), Some(want.as_str()));
    let shapes = h.frame(vec![]);
    assert!(
        shapes.contains("Mod list refreshed"),
        "the status line shows it"
    );
    assert!(!h.app.error_open(), "sem banner");
    assert!(h.app.error_close_rect().is_none());
    // a click dismisses the information once it has been up a while
    // (a fresh status survives the tap, Elton 16/12)
    h.settle();
    h.time += 3.0;
    h.click(Pos2::new(PANEL_W / 2.0, MENU_H + 3.0));
    assert_eq!(h.app.status, None);

    // com o banner aberto, clique no painel dispensa a informação e o
    // banner continua (são caminhos separados)
    h.app.status = Some("kept".into());
    h.app.fail("an error");
    h.settle();
    h.time += 3.0;
    h.click(Pos2::new(PANEL_W / 2.0, PANEL_H / 2.0));
    assert_eq!(h.app.status, None);
    assert!(h.app.error_open());
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
}

#[test]
fn every_failure_of_the_menu_commands_goes_to_the_banner() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Harness::with_player();
    // Save As to a folder that is not there
    h.app
        .chosen(Mode::SaveSong, dir.path().join("no/such/dir/x.rbs"));
    assert!(h.app.error().unwrap().contains("não consegui escrever"));
    h.app.dismiss_error();
    // Export with a wrong extension: PT in the banner, nothing on the status line
    h.app.chosen(Mode::Export, "/tmp/x.mp3".into());
    assert!(
        h.app
            .error()
            .unwrap()
            .contains("a extensão da exportação precisa ser .wav, .flac ou .ogg"),
        "{:?}",
        h.app.error()
    );
    assert!(h.app.status.is_none(), "{:?}", h.app.status);
    h.app.dismiss_error();
    // Export in pattern mode
    h.app.command(Cmd::Export);
    assert!(h.app.error().unwrap().contains("modo música"));
    h.app.dismiss_error();
    // a mod that is not there
    h.app
        .use_kit(orb_cli::mods::Kit::Mod(dir.path().join("no/such/mod.rbm")));
    assert!(h.app.error_open());
    h.app.dismiss_error();
    assert!(!h.app.error_open());
    assert_eq!(h.app.status, None);
}

/// Erro que repete vai para o mesmo banner (não para a linha de status):
/// um aviso por tipo, atualizado no lugar com a contagem em PT.
#[test]
fn a_repeated_audio_error_goes_to_the_same_banner() {
    let mut h = Harness::new();
    for _ in 0..50 {
        h.app.notify("audio", "Audio output: device lost");
        h.frame(vec![]);
    }
    assert!(h.app.error_open());
    assert_eq!(h.app.errors.len(), 1, "não empilha: {:?}", h.app.errors);
    assert_eq!(
        h.app.error(),
        Some("Audio output: device lost (repetido 50 vezes)")
    );
    assert_eq!(h.app.status, None, "não vai para a linha de status");
    let shapes = h.frame(vec![]);
    assert!(shapes.contains("device lost"), "o banner mostra a causa");
    assert!(shapes.contains("Erro"), "título em PT");
    // outro tipo entra na fila atrás
    h.app.notify("stream", "Stream error");
    assert_eq!(h.app.errors.len(), 2);
    // fechou e repetiu: volta com a contagem
    h.settle();
    h.click_close();
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
    h.app.notify("audio", "Audio output: device lost");
    assert_eq!(
        h.app.error(),
        Some("Audio output: device lost (repetido 51 vezes)")
    );
    // a primeira vez é plaina
    let mut h = Harness::new();
    h.app.notify("audio", "Audio output: no device");
    assert_eq!(h.app.error(), Some("Audio output: no device"));
}

#[test]
fn the_message_is_copyable_and_the_banner_clicks_through() {
    let mut h = Harness::new();
    h.app.fail("Cannot write /x/y.rbs: disk full");
    h.settle();
    assert!(h.app.error_text_rect().is_some(), "the text is drawn");
    // FLUTUANTE click-through (14/12): clique sobre o banner (fora dos
    // botões) atravessa para a skin e não fecha o banner
    let banner = h.app.error_banner_rect().expect("banner desenhado");
    h.app.panel.events.clear();
    h.click(banner.center());
    assert!(h.app.error_open(), "clique no banner não fecha");
    // o atalho de copiar (Ctrl/Cmd+C: Event::Copy) copia a mensagem
    let c = Modifiers {
        command: true,
        ctrl: true,
        ..Modifiers::NONE
    };
    h.frame(vec![
        Event::Copy,
        Event::Key {
            key: Key::C,
            physical_key: Some(Key::C),
            pressed: true,
            repeat: false,
            modifiers: c,
        },
    ]);
    assert_eq!(h.copied, ["Cannot write /x/y.rbs: disk full"]);
    assert!(
        h.app.error_open(),
        "the copy shortcut does not close the banner"
    );
    // e o botão Copiar também
    let copy = h.app.error_copy_rect().expect("botão Copiar desenhado");
    h.click(copy.center());
    assert_eq!(h.copied.len(), 2);
    assert!(h.app.error_open(), "Copiar não fecha o banner");
}

#[test]
fn one_open_with_two_failures_is_one_banner() {
    let events = |n: u32, ctrls: [u8; 2]| -> Vec<rbs::Event> {
        (0..n)
            .map(|i| rbs::Event {
                pos: i / 2,
                ctrl: ctrls[(i % 2) as usize],
                value: (i / 2 % 2) as u8 + 1,
            })
            .collect()
    };
    let mut big = rbs::Song::empty();
    big.glob.mod_name = "No Such Mod".into();
    big.tracks[5].events = events(60_000, [3, 4]);
    big.tracks[6].events = events(41_000, [1, 2]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.rbs");
    std::fs::write(&path, big.write().unwrap()).unwrap();
    // an empty Mods folder that exists
    let mods = dir.path().join("mods");
    std::fs::create_dir(&mods).unwrap();

    let mut h = Harness::with_player();
    h.app.settings.mods_dir = Some(mods);
    h.app.open_song(&path);
    assert_eq!(h.app.errors.len(), 1, "{:?}", h.app.errors);
    let m = h.app.error().unwrap();
    assert!(m.contains("No Such Mod"), "{m}");
    assert!(m.contains("memória suficiente"), "{m}");
    assert_eq!(m.lines().count(), 2, "{m}");
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
}

/// Falha ao gravar settings pelo browser vai para o banner.
#[test]
fn a_browser_settings_failure_gives_a_banner() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Harness::new();
    // a settings file that cannot be written: its parent is a file
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, b"x").unwrap();
    h.app.settings.file = Some(blocker.join("ui.toml"));
    h.app.open_browser(Mode::OpenSong);
    h.settle();
    let b = h
        .app
        .browser_hit("button:Use as songs folder")
        .expect("the button is drawn");
    h.click(b.center());
    assert!(h.app.error_open(), "the write failed");
    assert!(
        h.app.error().unwrap().contains("blocker"),
        "{:?}",
        h.app.error()
    );
    assert_eq!(h.app.errors.len(), 1);
}

/// A falha de áudio da inicialização vai para o banner; as seguintes,
/// que repetem, atualizam o mesmo banner.
#[test]
fn a_start_up_audio_failure_gives_a_banner() {
    let mut h = Harness::new();
    h.app.action(|app| {
        app.start(None);
        app.fail("Audio output: no device; the panel runs without sound");
    });
    assert_eq!(h.app.errors.len(), 1);
    assert!(h.app.error().unwrap().contains("Audio output"));
    h.settle();
    h.click_close();
    // os seguintes repetem: mesmo banner, atualizado no lugar
    h.app.notify("audio", "Audio output: stream error");
    h.app.notify("audio", "Audio output: stream error");
    assert!(h.app.error_open());
    assert_eq!(h.app.errors.len(), 1);
    assert_eq!(
        h.app.error(),
        Some("Audio output: stream error (repetido 2 vezes)")
    );
}

/// O banner não fecha menu aberto nem engole paste/cut do frame.
#[test]
fn an_open_menu_stays_open_with_the_banner() {
    let mut h = Harness::new();
    h.settle();
    h.click(Pos2::new(14.0, MENU_H / 2.0));
    assert!(egui::Popup::is_any_open(&h.ctx));
    h.app.fail("an error");
    h.settle();
    assert!(
        egui::Popup::is_any_open(&h.ctx),
        "o banner não fecha o menu"
    );
    assert!(h.app.error_open());
}

#[test]
fn a_burst_from_one_action_gives_one_banner() {
    let mut h = Harness::new();
    let burst = (0..40)
        .map(|i| {
            if i % 2 == 0 {
                "a.rbm: not recrypted".to_string()
            } else {
                format!("b{i}.rbm: cannot read")
            }
        })
        .chain(std::iter::repeat_n("c.rbm: not a mod".to_string(), 5));
    h.app.fail_many(burst);
    assert_eq!(h.app.errors.len(), 1, "{:?}", h.app.errors);
    let m = h.app.error().unwrap();
    assert!(m.contains("a.rbm: not recrypted (20 vezes)"), "{m}");
    assert!(m.contains("c.rbm: not a mod (5 vezes)"), "{m}");
    assert_eq!(m.lines().count(), 22, "{m}");
    // the same message, again and again, queues once
    for _ in 0..10 {
        h.app.fail("same");
    }
    assert_eq!(h.app.errors.len(), 2);
    h.settle();
    h.click_close();
    h.settle();
    h.click_close();
    assert!(!h.app.error_open());
}

/// Com o banner aberto os comandos de pattern chegam ao painel (o banner
/// não bloqueia); a causa continua visível até o Fechar.
#[test]
fn pattern_commands_reach_the_panel_with_the_banner_open() {
    let mut h = Harness::with_player();
    let link = h.app.link.as_mut().unwrap();
    let mut used = link.pattern(0, 0).to_vec();
    used[2..8].copy_from_slice(&[5, 0, 0, 0, 0, 0]);
    link.set_pattern(0, 0, &used, &mut h.app.panel);
    h.app.doc.modified = false;
    open_banner(&mut h);
    assert!(h.app.error_open());
    h.frame(vec![Event::Cut]);
    assert!(h.app.clipboard.read().is_some(), "o Cut cortou o pattern");
    assert_eq!(h.app.undo_name(), Some("Cut Pattern"));
    assert!(h.app.error_open(), "o banner continua visível");
}

/// O dropdown do menu fica ACIMA do banner onde os dois se sobrepõem
/// (banner em Order::Middle, popup em Foreground): o banner não cobre
/// dropdown nem janela levantada pelo usuário.
#[test]
fn the_menu_dropdown_is_above_the_banner() {
    let mut h = Harness::new();
    open_banner(&mut h);
    h.settle();
    let banner = h.app.error_banner_rect().expect("banner desenhado");
    h.click(Pos2::new(14.0, MENU_H / 2.0));
    assert!(egui::Popup::is_any_open(&h.ctx), "menu aberto");
    h.frame(vec![]);
    let overlap = Pos2::new(30.0, banner.min.y + 10.0);
    let top = h.ctx.layer_id_at(overlap).expect("camada no ponto");
    assert_eq!(
        top.order,
        egui::Order::Foreground,
        "o dropdown está acima do banner"
    );
    assert!(h.app.error_open(), "o banner continua aberto atrás");
}

/// A página web: banner fatal com Recarregar/Copiar/Fechar em PT, e o
/// timer da skin só esconde o próprio texto (nunca um crash posterior).
#[test]
fn the_web_page_fatal_banner_and_skin_timer() {
    let html = include_str!("../../orb-web/index.html");
    for needle in [
        "orb-error",
        "orb-error-text",
        "Recarregar",
        "Copiar",
        "Fechar",
        "O Reborn 338 não conseguiu iniciar",
    ] {
        assert!(html.contains(needle), "index.html: {needle}");
    }
    let web = include_str!("../src/web.rs");
    assert!(
        web.contains("hide_error_banner_if(&skin_error)"),
        "timer com trava"
    );
    assert!(
        !web.contains("Closure::once_into_js(hide_error_banner)"),
        "sem esconder incondicional"
    );
}

/// B3 (auditoria 20/12): clicar Fechar/Copiar consome o clique — o
/// controle da skin embaixo do botão não é acionado junto.
#[test]
fn fechar_e_copiar_nao_acionam_a_skin_embaixo() {
    let mut h = Harness::new();
    h.app.fail("boom");
    h.settle();
    let close = h.app.error_close_rect().unwrap().center();
    let copy = h.app.error_copy_rect().unwrap().center();
    // Copiar: copia, banner fica, painel não recebe evento
    h.app.panel.events.clear();
    h.click(copy);
    assert_eq!(h.copied, ["boom"]);
    assert!(h.app.error_open());
    assert_eq!(panel_events(&h), 0, "Copiar não aciona a skin embaixo");
    // Fechar: fecha, painel não recebe evento
    h.settle();
    h.app.panel.events.clear();
    h.click(close);
    assert!(!h.app.error_open());
    assert_eq!(panel_events(&h), 0, "Fechar não aciona a skin embaixo");
    // o overlay do botão é a camada de cima no ponto do Fechar
    // (Middle, acima do painel): é ele que consome o clique
    h.app.fail("de novo");
    h.settle();
    let close = h.app.error_close_rect().unwrap().center();
    let top = h.ctx.layer_id_at(close).expect("camada no Fechar");
    assert_eq!(top.order, egui::Order::Middle, "overlay sobre o botão");
    // e fora dos botões o banner continua click-through: Play embaixo
    // do banner recebe o clique (the_banner_blocks_nothing_... cobre)
}
