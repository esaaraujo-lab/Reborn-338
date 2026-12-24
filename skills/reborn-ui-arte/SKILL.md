---
name: reborn-ui-arte
description: "Como a interface é desenhada. Nada é recortado de mockup: tudo é vetor (SVG) gerado por código Rust. Nunca editar SVG ou layout.tsv à mão."
---

# UI e arte do Reborn 338 (orb-ui-art)

Como a interface é desenhada. **Nada é recortado de mockup: tudo é vetor (SVG) gerado por código Rust.** Nunca editar SVG ou `layout.tsv` à mão.

## O pipeline de arte

- Gerador: `crates/orb-ui-art/src/` — `parts.rs` (arte), `svg.rs` (gradientes/filtros), `text.rs` (rótulos), `layout.rs` (posições), `font.rs`, `lib.rs` (`generate()` escreve `*.svg` + `panel.svg` + `layout.tsv`), `main.rs` (subcomandos).
- Tudo em `assets/ui/` (411 arquivos no Reborn) é **gerado** — ver `assets/ui/README.md`.
- Comandos (a partir da raiz do repo):
  - `cargo run --release -p orb-ui-art -- gen` — escreve `assets/ui/*.svg`, `panel.svg`, `layout.tsv`
  - `cargo run --release -p orb-ui-art -- check` — renderiza tudo em 1x/2x/3x (resvg) em `preview/`
  - `cargo test -p orb-ui-art` — arquivos commitados = gerador; checks de render

## `layout.tsv` — o mapa

- Tabela do painel **624×740 px** (5 fileiras: 303, 303, 808, 909, sampler), colunas `id section kind part x y w h params`.
- Cada controle é uma entrada própria com id/posição/valor. O app rasteriza as partes com resvg e as posiciona com o `layout.tsv`.
- `panel.svg` é o painel composto (preview); as partes individuais são os `*.svg` em `assets/ui/`.

## Anatomia das partes

- **Knob** = corpo + ponteiro separado (o ponteiro gira). Estilos de corpo: `knob_303`, `knob_808_red`, `knob_808_white`, `knob_909`, `knob_gray`, `knob_909s`. Ponteiros: 303/909 laranja `#ff7a1c`, 808 vermelha `#210403`, 808 branca `#101112`.
- **LED** = círculo com gradiente radial. **Botão** = arquivos `_off`/`_on`. **Fader** = trilho + alça. **Painel** = fundos `bg_*`.
- **Labels NÃO são `<text>`**: são paths vetoriais (outlines Inter) — `grep "<text" assets/ui/*.svg` tem que dar zero.
- Runtime (egui, `crates/orb-ui`): arte estática + bits dinâmicos no código (ângulo do ponteiro, LED on/off, troca de botão, alça do fader, dígitos 7-seg).

## Geometria (clonada do ORB-338X)

- Painel do ORB: **624×510 px** (4 fileiras). Fundos de seção: `bg_tb303.svg` / `bg_tr808.svg` / `bg_tr909.svg` = **366×115**; `bg_pattern.svg` / `bg_mixer.svg` = **70×115**; fundos de efeito = **82×90**.
- 303 (painel-local = conteúdo −90/−50): 6 knobs com centros x = 29, 89, 149, 209, 269, 329, y = 22.5; mini-knobs LFO 12×12; step LEDs 8×8; "EDIT STEP" DENTRO do bloco preto dos LEDs, abaixo da linha LFO.
- 808 (painel-local = conteúdo −90/−280): LEVEL y=289, FLIP (102, 310.5), steps y=369, espaçamento 22. **A 808 do ORB NÃO tem placa ReBirth.**
- 909 (painel-local = conteúdo −90/−395): knobs y=423.5/450.5, FLIP (96.5, 450), FLAM (98.5, 475.5), steps y=484. Cores creme `#dcd9d0`, laranja `#f08a24`.
- Preview do ORB: `~/workspace/src/ORB-338X/assets/ui/preview/panel_2x.png` (1248×1020).
- Fundos do ORB são recortes do mockup: `assets/mockup/panel_1.svg` e `panel_2.svg`, cortados por `crates/orb-ui-art/src/mockup.rs` + `cuts.rs`.

## Skins (Reborn)

- `?skin=classic` = skin antiga renomeada (sem fileira de sampler); `?skin=modern` = interface nova com sampler. `Theme::default()` é Modern.
- **Classic congelada no commit `15b3197`** — só a moderna muda, salvo ordem contrária.
- Fundos industriais (gunmetal + malha + grade perfurada + rebites): 303 (`fundo-painel-303-industrial.svg`, EDIT STEP laranja), 808 e 909 (scripts em `~/workspace/tools/reborn-rack-pillow/`).
- Regra: nada de SVG esticado; erros de rótulo da IA nos mockups NUNCA vão para a tela real.

## Modo foco no mobile — a lição da margem (06/12/2026)

- **Causa (06/12/2026):** o fit do foco (`crates/orb-ui/src/app.rs`,
  `View::fit_size(area, ppp, layout.size)`) enchia a área de ponta a
  ponta, sem margem. Medido no screenshot do dono: fileira do sampler
  592×115, borda direita em ~2052 px numa tela de 2048; o canvas começa
  ~36 pontos dentro da borda esquerda (inset do viewport, recorte da
  câmera em paisagem) — o módulo saía deslocado para a direita, com a
  coluna MIX colada/cortada na borda. A página é inocente (canvas 100%,
  viewport correto).
- **Fix:** `FOCUS_MARGIN = 16.0` pontos (a margem de mesa do plugin,
  `embed::MARGIN_X`) — o fit do foco é
  `fit_size(area.shrink(FOCUS_MARGIN), ...)`; escala continua uniforme,
  sem deformar. `interaction.rs: focus_center` atualizado para o mesmo
  fit. Teste novo `crates/orb-ui/tests/focus_mobile.rs` (3 testes:
  paisagem 914×411 e retrato 390×844 — módulo inteiro com mesa e o knob
  EQ LO, o mais à direita, aceita arrasto no lugar calculado).
- **Regra que fica:** toda visão em tela cheia (foco, DJ) nasce com
  margem — o fit nunca encosta na borda. Branch `fix-focus-mobile`,
  commit `a419ef2`, QC APROVADO, lib 246/0/1, 9 conhecidos idênticos à
  base. **Merge no main `969f797`** (rebase sobre `2f8bd4d`, conflito
  trivial de `state.md`, novo HEAD `fecab7c` + registro `969f797`;
  Pages run `47704889635` concluído). Verificação ao vivo no celular
  lançada (retrato e paisagem): dois toques na fileira — o módulo
  inteiro cabe, com o EQ LO e o botão "C" da MIX visíveis e com mesa à
  direita.

## Comandos

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo run -p orb-ui-art -- gen
cargo run -p orb-ui-art -- check
cargo test -p orb-ui-art
cargo check -p orb-ui
```

## Relacionadas

- `reborn-design-audio` — design.
- `reborn-usabilidade-audio` — UX.
- `reborn-707-skin-sampler` — skin 707.
