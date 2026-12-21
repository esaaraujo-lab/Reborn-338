//! O banner de erro único (item 3 da fila, 13/12/2026): todo erro que o app
//! reporta aparece num banner não-modal no topo, em português, com a causa
//! visível e as ações Copiar e Fechar. Substitui o modal de erro do
//! standalone (task-130) e a inconsistência modal vs. linha de status:
//! erro de ação única (`App::fail`) e erro que pode repetir
//! (`App::notify`) vão para o mesmo banner, na mesma fila. O banner não
//! bloqueia painel, menu, atalhos nem janelas, não rouba o foco e não
//! some sozinho: fica até Fechar, e o próximo da fila aparece. O que foi
//! feito (`App::status`) continua na linha de status.
//!
//! O mesmo desenho serve ao Live PA (`draw_banner`): standalone, web e
//! plugin usam o `App` daqui; o Live PA desenha o banner dele com esta
//! função. Erro fatal (panic, janela que não abre) não tem frame para
//! banner e segue o caminho próprio (`crash`, página web), também em PT.

use egui::{
    self, Align, Context, Frame, Id, Label, Layout, Margin, Order, RichText, Sense, Stroke, Ui,
};

use crate::app::App;
use crate::menu::MENU_H;
use crate::palette::{AMBER, INK, INK_DIM, SLATE_DARK};

/// O título do banner.
pub const TITLE: &str = "Erro";
/// O botão que fecha o banner (o próximo erro da fila aparece).
pub const CLOSE: &str = "Fechar";
/// O botão que copia a mensagem inteira (o banner fica).
pub const COPY: &str = "Copiar";
/// Altura aproximada do banner FLUTUANTE (overlay sobre a skin, sem
/// reservar faixa nem mover o fit: `app::rack_areas`, Elton 14/12).
pub const BANNER_H: f32 = 128.0;

/// Onde o banner foi desenhado e o que foi clicado nele.
#[derive(Default)]
pub struct BannerOutcome {
    /// O retângulo do banner inteiro.
    pub rect: Option<egui::Rect>,
    /// Onde o botão Fechar foi desenhado.
    pub close: Option<egui::Rect>,
    /// Onde o botão Copiar foi desenhado.
    pub copy: Option<egui::Rect>,
    /// Onde o texto da mensagem foi desenhado.
    pub text: Option<egui::Rect>,
}

/// Desenha o banner dentro de `ui` (largura toda do espaço dado): título,
/// causa (rola se longa), quantos esperam na fila e as ações
/// Copiar/Fechar. FLUTUANTE e click-through (14/12): fora dos botões
/// o clique atravessa para a skin embaixo. Sobre Copiar/Fechar vai um
/// overlay interativo do tamanho exato do botão
/// ([`consume_banner_buttons`]), então o clique/drag neles é
/// consumido e NÃO aciona o controle coberto (auditoria 20/12, B3) —
/// a área do banner em si continua não-interativa, senão ela bloquearia
/// o painel inteiro embaixo. A ação é conferida em [`banner_click`].
pub fn draw_banner(ui: &mut Ui, message: &str, queued: usize) -> BannerOutcome {
    // click-through: nenhum widget aqui sente clique (ver overlay)
    ui.style_mut().interaction.selectable_labels = false;
    let mut out = BannerOutcome::default();
    let frame = Frame::new()
        .fill(SLATE_DARK)
        .stroke(Stroke::new(1.0, AMBER))
        .inner_margin(Margin::same(10))
        .corner_radius(3.0);
    let shown = frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(TITLE).color(AMBER).strong().size(15.0));
            if queued > 0 {
                ui.label(
                    RichText::new(format!(
                        "+{queued} {} na fila",
                        if queued == 1 { "erro" } else { "erros" }
                    ))
                    .color(INK_DIM)
                    .small(),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add(
                    egui::Button::new(CLOSE)
                        .min_size(egui::vec2(72.0, 0.0))
                        .sense(Sense::hover()),
                );
                out.close = Some(r.rect);
                let c = ui.add(
                    egui::Button::new(COPY)
                        .min_size(egui::vec2(72.0, 0.0))
                        .sense(Sense::hover()),
                );
                out.copy = Some(c.rect);
            });
        });
        ui.add_space(4.0);
        // selecionável: o texto pode ser copiado; lista longa rola em vez
        // de crescer além da janela
        let max_h = 48.0;
        egui::ScrollArea::vertical()
            .max_height(max_h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let r = ui.add(
                    Label::new(RichText::new(message).color(INK))
                        .wrap()
                        .selectable(false),
                );
                out.text = Some(r.rect);
            });
    });
    out.rect = Some(shown.response.rect);
    out
}

/// O clique nos botões do banner click-through: Copiar copia a
/// mensagem inteira (o banner fica), Fechar devolve `true`. Qualquer
/// outro clique atravessa para a skin embaixo do overlay.
pub fn banner_click(ctx: &Context, outcome: &BannerOutcome, message: &str) -> bool {
    let (clicked, pos) = ctx.input(|i| {
        (
            i.pointer.any_click(),
            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
        )
    });
    if let Some(p) = pos {
        if outcome.close.is_some_and(|r| r.contains(p))
            || outcome.copy.is_some_and(|r| r.contains(p))
        {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if clicked {
            if outcome.copy.is_some_and(|r| r.contains(p)) {
                ctx.copy_text(message.to_owned());
            }
            return outcome.close.is_some_and(|r| r.contains(p));
        }
    }
    false
}

/// Overlay interativo só sobre Copiar/Fechar (B3): um widget
/// `click_and_drag` do tamanho exato de cada botão, em camada Middle,
/// para o clique/drag no botão ser consumido e não acionar o controle
/// da skin embaixo. Fora dos botões nada muda: o banner continua
/// click-through. `salt` separa superfícies no mesmo contexto
/// (standalone/plugin x Live PA).
pub fn consume_banner_buttons(ctx: &Context, outcome: &BannerOutcome, salt: &str) {
    for (name, rect) in [("copy", outcome.copy), ("close", outcome.close)] {
        if let Some(rect) = rect {
            egui::Area::new(Id::unique(("orb_banner_button", salt, name)))
                .order(Order::Middle)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
                });
        }
    }
}

impl App {
    /// Onde o botão Fechar foi desenhado por último (para testes).
    pub fn error_close_rect(&self) -> Option<egui::Rect> {
        self.error_close
    }

    /// Onde o texto da mensagem foi desenhado por último (para testes).
    pub fn error_text_rect(&self) -> Option<egui::Rect> {
        self.error_text
    }

    /// Onde o botão Copiar foi desenhado por último (para testes).
    pub fn error_copy_rect(&self) -> Option<egui::Rect> {
        self.error_copy
    }

    /// Onde o banner inteiro foi desenhado por último (para testes).
    pub fn error_banner_rect(&self) -> Option<egui::Rect> {
        self.error_banner
    }

    /// Reporta um erro: aparece no banner quando os anteriores forem
    /// fechados. É o erro de uma ação única que o usuário pediu (Abrir,
    /// Salvar, escolha de mod, Atualizar lista, música da inicialização).
    /// Mensagem já no banner ou na fila não entra de novo.
    pub fn fail(&mut self, message: impl Into<String>) {
        let message = message.into();
        // dentro de uma ação (`App::action`) os erros juntam num banner só
        if let Some(batch) = &mut self.batch {
            batch.push(message);
        } else if !self.errors.contains(&message) {
            self.errors.push_back(message);
        }
    }

    /// Roda uma ação que o usuário pediu. Os erros dela, quantos forem,
    /// viram um banner só quando ela termina ([`App::fail_many`]): um
    /// Abrir com mod ausente e carga recusada é um banner, não dois.
    /// Ação dentro de ação faz parte da de fora.
    pub fn action<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        if self.batch.is_some() {
            return f(self);
        }
        self.batch = Some(Vec::new());
        let r = f(self);
        let batch = self.batch.take().unwrap_or_default();
        self.fail_many(batch);
        r
    }

    /// Os erros de uma ação, num banner só: as mensagens distintas, uma
    /// por linha, cada uma com quantas vezes veio quando foi mais de uma.
    pub fn fail_many(&mut self, messages: impl IntoIterator<Item = String>) {
        let mut counted: Vec<(String, usize)> = Vec::new();
        for m in messages {
            match counted.iter_mut().find(|(k, _)| *k == m) {
                Some((_, n)) => *n += 1,
                None => counted.push((m, 1)),
            }
        }
        let lines: Vec<String> = counted
            .into_iter()
            .map(|(m, n)| if n > 1 { format!("{m} ({n} vezes)") } else { m })
            .collect();
        if !lines.is_empty() {
            self.fail(lines.join("\n"));
        }
    }

    /// Erro que pode repetir ou vir em segundo plano (saída de áudio
    /// falhando): o mesmo banner, nunca a linha de status. Um aviso por
    /// `kind`, atualizado no lugar com "(repetido N vezes)" para não
    /// empilhar; se o usuário já fechou, ele volta com a contagem.
    pub fn notify(&mut self, kind: &str, message: impl Into<String>) {
        let message = message.into();
        let (n, shown) = self
            .notified
            .entry(kind.to_owned())
            .or_insert((0, String::new()));
        *n += 1;
        let text = if *n > 1 {
            format!("{message} (repetido {n} vezes)")
        } else {
            message
        };
        if let Some(slot) = self.errors.iter_mut().find(|e| *e == shown) {
            *slot = text.clone();
        } else if !self.errors.contains(&text) {
            self.errors.push_back(text.clone());
        }
        *shown = text;
    }

    /// O erro que o banner mostra agora (o mais antigo não fechado).
    pub fn error(&self) -> Option<&str> {
        self.errors.front().map(String::as_str)
    }

    /// Se o banner está visível. Não bloqueia entrada nenhuma.
    pub fn error_open(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Fecha o banner (Fechar): o próximo erro, se houver, aparece.
    pub fn dismiss_error(&mut self) {
        self.errors.pop_front();
        self.clear_rects();
    }

    fn clear_rects(&mut self) {
        self.error_close = None;
        self.error_banner = None;
        self.error_copy = None;
        self.error_text = None;
    }

    /// Desenha o banner no topo (abaixo da barra de menu, quando há),
    /// acima do painel mas abaixo de dropdowns (Foreground) e sem cobrir
    /// janelas (Middle: a janela sobe ao interagir); sem backdrop,
    /// sem roubar foco, sem engolir tecla. Fecha só no Fechar.
    pub fn error_banner_ui(&mut self, ctx: &Context) {
        let Some(message) = self.error().map(str::to_owned) else {
            self.clear_rects();
            return;
        };
        let queued = self.errors.len() - 1;
        let content = ctx.content_rect();
        let top = content.min.y + if self.menu { MENU_H } else { 0.0 } + 8.0;
        // contido na tela mesmo estreita: sem piso de 120 (B4)
        let width = (content.width() - 24.0).clamp(40.0, content.width().max(40.0));
        let area = egui::Area::new(Id::unique("orb_error_banner"))
            .order(Order::Middle)
            .fixed_pos(egui::pos2(content.min.x + 12.0, top))
            .interactable(false);
        let mut outcome = BannerOutcome::default();
        area.show(ctx, |ui| {
            ui.set_width(width);
            outcome = draw_banner(ui, &message, queued);
        });
        self.error_banner = outcome.rect;
        self.error_close = outcome.close;
        self.error_copy = outcome.copy;
        self.error_text = outcome.text;
        // Ctrl/Cmd+C com o banner aberto copia a mensagem inteira
        // (o overlay click-through não tem seleção por arrasto)
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
            ctx.copy_text(message.clone());
        }
        consume_banner_buttons(ctx, &outcome, "app");
        if banner_click(ctx, &outcome, &message) {
            self.dismiss_error();
        }
    }
}
