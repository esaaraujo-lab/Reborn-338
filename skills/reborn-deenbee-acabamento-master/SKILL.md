---
name: reborn-deenbee-acabamento-master
description: "Conceitos deenbee/OpenRB-F38 (Danubio, GPL-3.0) p/ Reborn: acabamento configurável de skin (Grain Tone/Desk Texture/Wood Border) e Master Rack modular de masterização — análise 15/12/2026, mockup antes de aplicar, port por fases com paridade e crédito."
---

# deenbee — acabamento configurável + Master Rack (15/12/2026)

Ordem o dono 21:49: gostou do sistema de skins dele (mais simples) e do
Master Rack (mais elaborado). Mockup antes de aplicar skin:
`~/workspace/deenbee-conceitos/mockup-acabamento-master-rack.png`
(gerador `gerar_mockup.py`). Fonte: clone local
`~/workspace/src/OpenRB-338-F38` (só leitura; nada executado dele).
Hub: `reborn-forks-openrb`; motor: `reborn-forks-motor-plugin`;
layout: `reborn-layout-anti-overflow`; masterização nossa:
`reborn-masterizacao`. Crédito obrigatório: Danubio (deenbee),
GPL-3.0, commit + About/manual. Histórico reescrito, sem ancestral
comum = port manual conceito a conceito, nunca cherry-pick.

## 1. Sistema de skins dele — por que é simples

Não são N skins: é **1 painel + 3 eixos independentes** em Options,
persistidos em settings, sem asset novo por combinação
(8×7×5 = 280 looks de 3 enums):

- **Grain Tone** (`settings::GrainColor`, só skin classic):
  Classic/Purple/Pink/Brown/Green/Gray/Black/Custom(hue 0–360°).
  Implementação: transform por pixel na textura já rasterizada
  (`app.rs rotate_hue/desaturate`, matriz hue-rotate de SVG filter,
  neutros intactos), aplicado **só às placas grainy** (lista de
  nomes de parte), com cache por (uri,w,h,tag do tom). Zero SVG novo.
- **Desk Texture** (`art::DeskTexture`): Fine/Coarse/Brushed/Carbon/
  Dots/Houndstooth/Clean — troca 1 tile 256px do fundo ao redor do
  painel (ou nenhum). Vale nas duas variantes.
- **Wood Border** (`art::WoodBorder`): Original/Oak/Walnut/Cherry/
  Ebony — troca o par de partes `wood_left/right[_sufixo]`; laterais
  também enquadram as janelas editoras.
- Variantes classic/modern = 2 conjuntos de partes SVG
  (`assets/ui` 222, `assets/modern_ui` 178) servidos por tabela
  (`art::parts_table`), build.rs embute.

Contraste nosso: 3 skins (Clássico sem 707, Clássico Modern,
Moderno=creme + Grafite alternativa) com recolor de placas por tema
— cada look novo tende a virar tema/asset. O eixo dele compõe com
o nosso: tema define layout/placas, acabamento define tom/mesa/madeira.

### Port proposto (após aprovação do mockup)

1. `Finish { grain, desk, wood }` em settings compartilhado
   (standalone/web/Live/VST/APK — paridade), defaults = look atual
   bit-idêntico visual.
2. Grain: recolor por pixel só nas placas `bg_/fg_` do tema ativo,
   cache por tag; **não** recolorir displays/LEDs/labels (contraste
   grafite já foi defeito — gate anti-overflow + contraste).
   Clássico: grain cheio; Moderno/creme/grafite: só placas neutras
   ou eixo desabilitado com explicação (decisão no mockup).
3. Desk: tile de fundo ao redor do rack (web/APK: fundo da página/
   letterbox; VST: fundo do editor). Clean = padrão atual.
4. Wood: laterais do rack + moldura das janelas secundárias
   (centradas/contidas, regra vigente). 5 madeiras geradas por
   recolor da atual, sem asset proprietário.
5. Menu Options/View PT/EN pelo idioma do aparelho; persistência
   settings (não vai no .rbs — é gosto do usuário, não da música).
6. QC: screenshot por eixo × tema, gate layout, contraste displays.

## 2. Master Rack dele — o que é

Cadeia de masterização pós-master, janela própria (botão na barra
ou clique direito no master fader), **bypass por padrão = bit-exact**
(`master_rack.rs` 1994 linhas + testes 1162; UI `masterrack.rs`
2779). Ordem fixa de módulos ligáveis, sem alocação no RT,
parâmetros suavizados por amostra:

Trim → Sub Clean (HP 24dB/oct 20–40Hz) → ORB-EQ1 (6 bandas
paramétricas stereo/mid/side, curva viva arrastável, LP/HP) →
Stereo (bass-mono 24dB/oct + width 0–200%) → ORB-Vinyl (wow/flutter/
crackle/hiss/rumble seed fixa = render repetível, 4 cápsulas) →
F38-BCSH bitcrusher (3 modos, mix/level) → saturação tape/
transformer (ADAA, nível compensado) → comp bus VCA (log detector,
soft knee, auto-release, SC HP, parallel mix) → ORB-LIMAX limiter
lookahead 64 samples true-peak + soft clip → ORB-METER 9700
(picos in/out, GR, LUFS momentary/short, correlação de fase).
Latência declarada por módulo (limiter 64 + vinyl). Presets de
fábrica + `.rbr` ao lado do `.rbs` (o .rbs nunca muda). Export
24-bit WAV 44.1/48k através do rack. **FLIP RACK**: verso com
cabos de patch na ordem do sinal (Tab).

Correção à auditoria anterior: não é patch modular livre nem CV —
é cadeia fixa de módulos com verso ilustrado. CV/LFO2000/ClassComp/
Rotary/sidechain citados na varredura não estão neste clone
(7124997); tratar como não-verificado até conferir upstream dele.

### Port proposto (fases, paridade, off=bit-exact)

Nosso estado: 38 presets calibrados + preset no .rbs (MBUS/MSTR/
VSTR), limiter 71 samples já reportado dinamicamente (branch
`latencia-dinamica-deenbee`, crédito dado). O rack dele entra como
**camada editável** sobre isso, não substitui presets:

- **Fase 1 (DSP)**: módulos que faltam — EQ 6 bandas M/S editável,
  stereo width+bass-mono, sub-clean, meter LUFS/correlação,
  export 24-bit. Settings no chunk MSTR estendido (append-only,
  stock ignora; sem chunk = off/original). VST: parâmetros novos
  apensados após 417, latência re-reportada ao ligar/desligar.
- **Fase 2 (UI)**: janela Master Rack centrada/contida, módulos em
  coluna/grade conforme largura (mobile: scroll vertical, sem
  overflow — gate layout), curva EQ arrastável, presets nossos
  preenchem os módulos (preset = ponto de partida editável).
- **Fase 3 (caráter)**: Vinyl + BCSH + saturação tape, off por
  padrão, seed fixa; FLIP RACK verso com cabos (visual, ordem do
  sinal) se o dono aprovar no mockup.
- Live PA: rack por instância ou só no master da soma — decisão
  o dono (paridade no que couber; hoje Live não tem painel próprio
  de masterização, pendência conhecida).
- Não portar: `.rbr` (nosso preset mora no .rbs), formato dele,
  nomes ORB-* como marca (renomear RBR-*, crédito no About/manual).

## Decisões do dono (mockup)

1. Acabamento: eixos valem em todos os temas ou só Clássico?
2. Master Rack: fases 1–2 já, Vinyl/BCSH/FLIP entram?
3. Live PA: rack por instância ou na soma?


## Decisão o dono 21:51 15/12/2026
Desk textures aprovadas também; **Houndstooth fora** ('hoindstotth').
Implementado eixo Desk Texture (Fine/Coarse/Brushed/Carbon/Dots/Clean,
sem Houndstooth): settings `desk_texture`, View > Textura da mesa/Desk
Texture PT/EN, fundo procedural em backdrop.rs, paridade pelo código
compartilhado. Grain/Wood e Master Rack seguem fases seguintes.

## Decisão o dono 22:01–22:02 15/12/2026 + fase 1 (branch master-rack-deenbee)
Master Rack adaptado, presets nossos+dele; BCSH já temos (não
duplicar); Live PA desk texture + **1 master rack na soma**.
Análise: nossos 38 são gênero calibrado (LUFS/TP, multiband/clipper),
os dele caráter/função — eixo ortogonal, somam. Acid Club Punch é
oposto complementar do nosso Acid (realça presença × contém
ressonância); Wide & Loud traz EQ M/S que não tínhamos; 12 EQ e
9 Vinyl são novos. Fase 1: rack = camada frontal (Trim/SubClean/
EQ6 M/S/Stereo/Vinyl) antes do BCSH+master bus existentes, chunk
MRCK no .rbs, off=bit-exact, presets dele traduzidos (perdas: warmth,
knee/mix paralelo, auto-release→250ms), janela Master com seletores,
Live soma com preset + desk texture persistidos. Detalhe e tabela:
`docs/master-rack.md` no repo. Fase 2: knobs por banda/curva
arrastável, FLIP, params VST após 417, rack na soma web, export 24-bit.

## Fechado 16/12/2026 — live-dentro-master-visivel → main 50c1fd49, tag v2026.1216.0618
Menu **Master Rack** na barra (painel + presets deenbee/nossos) e menu
**Live PA** dentro do Reborn (abre binário irmão/web live/; Live mantém
particularidades, 1 rack na soma + desk texture). Patch traseira
plugável de verdade: ordem das 4 unidades + LFO (alvo/rate/depth) criam
sons novos; default = ordem antiga + LFO off, bit-exato (golden test).
Params VST do rack/patch, export WAV 24-bit, manual atualizado.
Crédito Danubio/deenbee GPL-3.0 no About/manual. Teste Linux focado
(engine/ui/plugin/cli, filtros master_rack/patch/wav24/preset/menu/live):
verde exceto 1 pré-existente de rede (índice de kits indisponível no
teste editor do plugin). Build local sofreu disk-quota: liberar
incremental/targets velhos e usar opt-level 0 + CARGO_INCREMENTAL=0.

## Design dele no painel (o dono 16/12 08:35)
o dono cobrou: ao abrir, Master Rack deve ser o design dele, não lista
de sliders nossa. Branch `master-rack-design-dele`: placas escuras por
unidade (TRIM/SUB CLEAN/ESTÉREO/RBR-EQ1/VINIL), LED liga/desliga,
knobs redondos escala âmbar (arrastar vertical, Shift fino, roda,
clique duplo reset), curva EQ arrastável por pontos coloridos,
FLIP RACK vira para traseira patch com cabos desenhados na ordem.
Flag `--master-rack` abre a janela p/ screenshot. Print real:
`~/workspace/master-rack-design/master-rack-janela.png`.
