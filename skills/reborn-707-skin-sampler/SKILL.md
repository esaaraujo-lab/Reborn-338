---
name: reborn-707-skin-sampler
description: "Revisão/pesquisa 12/12/2026 (ordem do dono): melhorar a 707 — interface parece a do 909 como previsto, mistura com a 707, mas os botões superiores não combinam; rever os plugins Roland para design exatamente igual e a forma de trocar os samples; buscar projeto GitHub da 707 e projetos em Rust.…"
---

# reborn-707-skin-sampler — RBR 707 fiel ao Roland + troca de samples

> Revisão/pesquisa 12/12/2026 (ordem do dono): melhorar a 707 — interface
> parece a do 909 como previsto, mistura com a 707, mas os botões superiores
> não combinam; rever os plugins Roland para design exatamente igual e a forma
> de trocar os samples; buscar projeto GitHub da 707 e projetos em Rust.
> Relacionadas: `plugin-tr-707` (+ `SKIN.md`, paleta/geometria amostradas),
> `manuais-roland`, `reborn-design-audio`, `reborn-usabilidade-audio`,
> `reborn-ui-arte`. Plugins Roland comprados = só análise manual; nenhum
> asset/nome/fonte proprietária entra no app público — redesenho vetorial
> próprio a partir de especificação, como já manda o `SKIN.md`.

## 1. Referência Roland (plugin TR-707 Software Rhythm Composer)

Fontes: skill `plugin-tr-707` (parâmetros/patterns/MIDI escritos com nossas
palavras), `plugin-tr-707/SKIN.md` (paleta `#D8D9D3`, janela 1600×930/
compacta 1600×740, cores de slider por instrumento), manual público do
plugin e página do produto (15 sons originais, 64 patterns, skins
original/envelhecida, LCD de sequenciador).

- **11 trilhas, 15 sons**: BD1/2, SD1/2, LT, MT, HT, RS/Cowbell,
  HC/Tambourine, CH, OH, CC, RC. Quatro trilhas com som alternado (Alt por
  passo: alternado → normal → desligado, metade diagonal vermelha).
- **Painel ORG (original)**: sliders verticais AC, BD, SD, LT, MT, HT,
  RIM/COW, HCP/TAMB, HH, CRASH, RIDE, VOLUME — é a "mistura" da 707, com cor
  de slider por família (BD laranja, SD/RS/HC amarelo, toms verde,
  pratos azul). Botão PANEL alterna ORG / PANEL 1 / PANEL 2 (knobs:
  PCM CLK, tune, decay, attack BD, snappy SD, FX, gain, pan, level).
- **Barra superior do plugin**: LIST + nome do banco, PTN prev/next + nome +
  save, **KIT prev/next + nome + save**, cartucho M-64C (Memory Select),
  medidor de nível, POSITION LOCK TO DAW, PANEL, variações A–H,
  DRAG&DROP, SUB OUT, SHUFFLE, SCALE, START/STOP, EDIT, OPTION/ABOUT/HELP,
  pads de instrumento.
- **Troca de som no Roland NÃO é sample do usuário**: troca-se o **kit**
  inteiro (prev/next ou lista/cartucho), o pattern aponta para um kit
  (referência 1–128 liga/desliga), e dentro do kit o Alt troca o som
  alternado por passo. Sample é PCM de ROM; o que se edita é
  tune/decay/attack/snappy/PCM CLK/gain/pan/level por instrumento.
  Conclusão para o Reborn: "trocar sample igual ao Roland" = **kit
  prev/next + lista de kits nomeada e visível no topo da fileira** e Alt
  por passo — o LOAD de arquivo por lane é extensão nossa do sampler e
  precisa de gesto visível próprio, não escondido.

## 2. Diagnóstico da RBR 707 atual (main `c555fcf`)

- A fileira é o sampler 3-M4T1C sobre a máquina de patterns do 909
  (`crates/orb-engine/src/studio/sampler.rs:1-19`: 11 lanes, uma por coluna
  de instrumento + coluna AC; parâmetros no layout de 33 bytes do 909).
  Daí "parece o 909 como previsto" — é estrutural, não defeito.
- **Botões superiores que não combinam** = os 12 pads `ondamoler.lane1..12`
  no topo da fileira (`assets/ui/layout.tsv`, y=626; idem
  `classic-modern.tsv` y=281): reusam a arte de botão de step
  (`step707_0/1`, 16,4×16,8 px) como seletor de instrumento — mesmo desenho
  dos 16 steps abaixo, sem rótulo de instrumento, sem cor de família, alvo
  abaixo do piso de 24 px da revisão de design. O 1º pad é o AC (sem lane,
  não carrega sample) e os outros 11 selecionam a lane
  (`crates/orb-ui/src/model.rs` toggle `lane*` = `sampler_inst`).
- **Troca de sample escondida**: duplo clique no pad abre o diálogo de
  arquivo (`crates/orb-ui/src/app.rs` `studio_load`, decode fora da thread
  de UI, cap SMPL 16 MiB, status em inglês); no Live PA a faixa compacta
  só manda "carregue o sample pela faixa da 707". Não há nome do sample/kit
  visível na fileira, nem prev/next de kit, nem Alt por passo exposto como
  no Roland. Kit padrão embutido existe (`default_kit.rs`, 11 WAVs) mas só
  entra em música nova, sem seletor.
- Knobs da fileira com 12 px (`knob_707*`, span=41) — abaixo do primário
  48–64 e do piso 24 da `reborn-design-audio`; é o bloco egui "parafusado"
  e o fit que corta sliders (P0/P1 da revisão de design/usabilidade).
- Skin Clássica não tem fileira 707 (Live PA usa faixa compacta própria);
  Clássica Modern e Moderno têm a fileira com a mesma tabela/peças 707.

## 3. Projetos GitHub auditados (12/12/2026)

| Projeto | O que é | Licença | Uso permitido |
|---|---|---|---|
| mamedev/mame `roland_tr707.cpp` | driver esqueleto TR-707/727 (CPU HD6303X, PCM ROM) | BSD-3-Clause (arquivo) | referência de arquitetura/ROM map com crédito; não é UI nem som pronto |
| antoniograzioli/VintageEmulatorStudio | plugin JUCE que embute MAME (TR-707/727), ROM do usuário | AGPL-3.0 | só referência de comportamento; não copiar código/arte |
| eh2k/squares-and-circles | firmware O_C com engine TR707, mapa MIDI GM | sem licença declarada | só referência; não copiar |
| Hornfisk/autokit | drum machine Rust/nih-plug: classifica one-shots, mapa 2D, browse/drag-drop por pad, kit padrão embutido | sem licença declarada | só referência de UX de troca de sample; não copiar código |
| zerosize-audio/zs-16 | groovebox Rust/nih-plug, painel fiel, kits/samples/WAV do usuário | GPL-3.0 | referência de painel/kit em Rust; código só com obrigação GPL — não incorporar |

Conclusão: **não há projeto Rust de TR-707 reaproveitável**; o caminho é o
nosso — vetor próprio a partir da especificação do `SKIN.md` + comportamento
do manual/skill. Autokit valida a UX de troca (browse por pad + drag-drop +
kit padrão), que já temos pela metade (falta o gesto visível e o nome).

## 4. Plano de implantação (para aprovação, mockup antes de código)

1. **Mockup real da fileira nova** (screenshot da branch, 3 skins + single
   sampler + faixa Live PA): barra superior da fileira no desenho Roland —
   nome do kit + prev/next + lista, nome do sample da lane selecionada,
   botão LOAD visível; pads superiores redesenhados como seletores de
   instrumento com rótulo (AC BD SD LT MT HT RS HC CH OH CC RC) e cor de
   família do slider, arte própria (não step reusado), alvo ≥24 px.
2. **Troca igual ao Roland + extensão sampler**: kit prev/next e lista de
   kits (padrão embutido + kits do usuário salvos), Alt por passo nas 4
   trilhas duplas, LOAD por lane com botão e drag-drop, nome do sample
   sempre visível, status PT com saída. Kit é estado da música (chunk
   próprio ou SMPL existente — decidir sem quebrar `.rbs` antigo).
3. **ORG × PANEL**: sliders de mistura com cor por família como vista
   principal da fileira; knobs tune/decay/etc. em vista alternável, sem
   encolher alvo abaixo do piso; matriz de resize provando fit sem corte.
4. **Paridade**: mesma geometria de interação em Clássica (faixa Live PA),
   Clássica Modern, Moderno, single e web; plugin com os mesmos parâmetros
   (IDs existentes preservados; kit/Alt novos como parâmetros append).
5. **Impacto**: estado antigo carrega exato (kit ausente = kit atual),
   corpus byte-idêntico sem troca de kit, params só append, testes Linux
   sintéticos de troca de kit/sample/Alt + screenshots por skin.
6. Só depois do mockup aprovado: implementar um item por vez
   (revisor → QC → integração), como o resto da fila.

## Kits por estilo (12/12/2026, branch `707-kits-estilo`)

Techno 01, Hard Techno 01, Schranz 01 e Drum and Bass 01 em
`assets/samples/kits/` do Reborn-338: 11 lanes + Alt BD2/SD2/RS2/CP2,
seleção por métricas dos pools publicados (reborn-338-samples + Drive
DnB do dono) pelas skills de estilo, fonte única sem duplicata, AIFF
puro normalizado por papel, `catalog.json` com fonte/SHA/crédito.
Embutidos em `default_kit::KITS` + `model::SAMPLER_KITS` (antes de
"User") para a barra de kit da 707 nova. Fábrica
Ableton/Kontakt/BFD/Reason nunca no repo — importação local.
Gerador: `tools/707-kits/build_kits.py`.

## 6. Implementação (12/12/2026, branch `rbr-707-nova-rack`)

Fileira nova dentro do rack substituindo a atual na mesma posição:
Moderno última fileira, Clássica Modern 3ª, Clássica faixa após a 909
(painel 510→625, coluna FX preenchida com placa RBR 707, nunca
duplicada), standalone/Live PA A/B (strip egui removida)/plugin rack/
single sampler. Altura da fileira mantida (115): PATTERN/MIX/FX
alinhados, IDs/seções preservados.

- **Barra de kit**: KIT prev/next + nome em LCD + lista nomeada
  (overlay), PTN prev/next, BANCO prev/next em LCD, LOAD SAMPLE
  visível; lane selecionada + nome do sample sempre na tela (LCD).
  Kinds novos da skin: `lcd` (texto dinâmico, encolhe p/ caber) e
  `slider` (ORG colorido por família, mesmo id/byte do knob de level;
  OH é alias do HH). Páginas ORG/PANEL 1 (tune/decay/flam)/PANEL 2
  (last step/scale/shuffle) via param `page=` + `Panel::hidden`.
- **Pads** com rótulo e cor de família (AC BD SD LT MT HT RS CP CH OH
  CC RC), selecionado com contorno grosso.
- **Kit**: catálogo append-only `model::SAMPLER_KITS` +
  `default_kit::KITS`/`KitDef`/`kit_by_name`/`App::load_kit` — a frente
  de kits por estilo só acrescenta entradas (antes de "User") e assets;
  `samples()` deriva o formato da extensão. "User" mantém as lanes;
  LOAD/drag-drop de sample seleciona "User". Nome do kit persiste em
  SMPL v4 (append; kit vazio escreve v1/v2/v3 byte-idêntico) e no
  settings box (`sampler_kit`, skip se vazio). Sem params novos no host.
- **Alt** (14/12/2026, branch `707-alt-sample`): step valor 2 (4 com
  flam) em BD/SD/RS/CP toca o sample alternativo do kit
  (BD2/SD2/RS2/CP2) no ganho do hit normal (0.8×accent; loudness é a
  coluna AC), diagonal vermelha; flam/sub-step do ALT também alterna.
  Kits de estilo embutidos trazem os 4 alt (`KitDef.alt`); kits da
  biblioteca baixam/cacheiam 11+4 com sha256 (índice sem `alt` = kit
  legado sem alt; `alt` parcial = kit descartado). Sem alt carregado
  (kit default/User/música antiga) valor 2/4 segue hit forte 2.0 —
  compatível. LOAD do usuário numa lane BD/SD/RS/CP limpa o alt dela.
  Persistência: SMPL v5 (append dos 4 alt após o nome do kit; v1–v4
  lê alt=None e sem alt escreve byte-idêntico); plugin guarda
  `alt_samples` no estado. Kit nomeado incompleto ao abrir/autosave
  (salvo antes do alt) é restaurado inteiro: embutido na hora, remoto
  por download/cache — só com nome explícito ≠ "User".
  Prova: teste `an_alt_step_plays_the_alternate_sample` (render BD
  normal × ALT mesmo ganho, onda invertida; flam SD alt; sem alt forte).
- **Drag-drop nativo**: arquivo de áudio sobre o pad carrega aquela
  lane; sobre LOAD/resto do painel, a lane selecionada (standalone,
  plugin, Live PA por instância). Web mantém drop na lane selecionada.
- **Contraste medido**: LCD 11.15:1, rótulos 12.25:1, pad 18.88:1,
  LOAD 17.4:1. Alvos na escala 1: pad 34×18 (clássica 28×18), slider
  14×36, prev/next 12×16, step 16.4×16.8 — abaixo de 24px como o resto
  do painel; a 2× todos ≥24.
- Lição: controle novo de level precisa semear default em
  `control_default` (kind `slider` = knob), senão o sampler "vazio"
  deixa de ser vazio e o SMPL aparece em música antiga.

- Kits 707: cada kit cataloga código Camelot + tônica + modo e nota fundamental/tuning por sample tonal; procedimento em `reborn-sampler-kit`, teoria/tabela em `reborn-teoria-musical` §10 (13/12/2026).

## Relacionadas

- `plugin-tr-707` — referência Roland.
- `reborn-707-kits-biblioteca` — kits.
- `reborn-ui-arte` — arte/UI.
- `reborn-sampler-kit` — sampler.
