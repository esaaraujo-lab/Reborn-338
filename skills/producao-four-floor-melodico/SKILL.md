---
name: producao-four-floor-melodico
description: "Four-on-the-floor melódico 100–142 BPM no Reborn 338: três subfaixas medidas (house sincopado, trance/techno com shuffle, techno rápido de ch 16avos), 303 melódica sobre pedal, dono do bumbo 909/808 e clímax por filtro/automação."
---

# producao-four-floor-melodico — Four-on-the-floor melódico 100–142 BPM

Receita de produção do Reborn 338 (303-1, 303-2, 808, 909, 707) para a faixa
melódica de pista abaixo do hard: bumbo em quatro tempos, 303 cantando sobre
pedal e estrutura longa. Base: análise medida de 20/12/2026, corpus não-DnB
n=17, 100–142 BPM, mediana 125 BPM, compassos mediana 170. Números abaixo são
os medidos; não extrapolar para fora dessa faixa sem medir de novo.

## Regras-mãe (não duplicar, aplicar)

- Estrutura, frases irregulares e automação assimétrica: `ia-producao-musical`
  §6. Esta skill só fixa o que muda nesta faixa de BPM.
- Pedal grave das duas 303: `producao-pedal-grave-303` (percentuais, vizinhos,
  slides/accents). Aqui entra só o papel melódico sobre esse pedal.
- Bateria por máquina: `producao-drums-808-909`. Aqui entra só a divisão de
  dono do bumbo e das camadas entre 909 e 808.
- Geração de patterns/arranjo no motor: `ia-patterns`; taxonomia de estilo:
  `ia-techno`, `ia-hard-techno`, `ia-drum-and-bass`, `ia-hard-drums-bass`.

## Assinatura medida do corpus (n=17)

- 303-1: pedal em C mediana 33%, slides 45%, accents 34% — é a voz melódica.
- 303-2: pedal em C mediana 60%, slides 49% — é a âncora grave (ver irmã).
- 909: bumbo four-on-the-floor `X...X...X...X...` dominante, 8/17 faixas;
  caixa mediana de 2 hits por pattern; open hat no contratempo (offbeat).
- 808: bumbo vazio em 11/17; entra como camada, com closed hat mediana de
  6 hits. Ou seja: por padrão 909 é dona do bumbo, 808 é textura.
- Estrutura longa: mediana de 170 compassos — não é loop curto de 32/64;
  pensar em arco completo, com entrada, desenvolvimento e clímax tardio.

## Receita A — 100–124 BPM, house sincopado (n=7)

- 808 mais ativa nesta subfaixa: bumbo mediano de 4 hits, padrões do tipo
  `xx....xx....x...` e `x...x...x...x...` — bumbo sincopado, não só reforço.
- 909 pode sair do four-floor limpo para síncope do tipo
  `X..X..XXX..X..X.` (medido nas faixas Crimson a 101 BPM): o groove vem do
  deslocamento do bumbo, não de encher de percussão.
- 303 melódica com espaço: frases que respiram, pedal menos apertado, slides
  ligando notas vizinhas em vez de correria de 16avos contínuos.
- Exceção ambient a 100 BPM (Metro): 303 esparsa ancorada em D#/G#, sem
  obrigação de four-floor — usar como intro/breakdown, não como modelo de pista.
- Uso: abertura de set, warm-up, faixa melódica longa; clímax por entrada de
  camada (808 sincopada + open hat), não por aceleração.

## Receita B — 125–134 BPM, trance/techno com shuffle (n=6)

- Shuffle mediano 90: é a assinatura da subfaixa. Aplicar shuffle alto e
  consistente; sem ele a faixa cai em techno reto e perde a identidade medida.
- Four-on-the-floor limpo na 909 (`X...X...X...X...`), caixa enxuta
  (mediana 2 hits), open hat no offbeat marcando o contratempo.
- 808 recua: bumbo vazio em 5/6 faixas; manter só camada de closed hat
  (mediana 6 hits no corpus) e percussão leve. Não dobrar o bumbo aqui.
- 303-1 melódica sobre pedal da 303-2 (33% × 60%): motivo curto repetido com
  variação de filtro, não melodia nova a cada 8 compassos.
- Uso: faixa central melódica; energia vem do shuffle + filtro abrindo.

## Receita C — 135–145 BPM, techno rápido de ch 16avos (n=4, medido 138–142)

- 808 vira só closed hat em 16avos, mediana de 14 hits por pattern: é o motor
  de subdivisão; bumbo e caixa ficam com a 909.
- 303-2 com menos slides: caem para 40% (contra 49% no corpus) — grave mais
  reto e percussivo conforme o BPM sobe; não compensar com mais notas.
- Seleção de patterns 303 intensa: ~150 trocas de seleção ao longo da faixa.
  Variar por troca de pattern, não por reescrever a linha a cada seção.
- Four-floor firme, open hat offbeat, caixa mediana 2 hits: manter enxuto;
  a densidade mora no ch 16avos e nas trocas de pattern.
- Uso: transição para o hard; acima de ~145 BPM sair desta skill (ver ponte).

## 303 melódica sobre pedal (papel, não técnica)

- 303-2 segura o pedal (mediana 60%); 303-1 responde uma oitava acima com
  pedal de só 33% — o resto é melodia. Técnica completa em
  `producao-pedal-grave-303`.
- Slides altos nas duas (45% e 49%): a melodia é ligada, não picotada.
  Accents da 303-1 em 34% marcam os pontos da frase.
- Motivo melódico curto e reconhecível; variação por filtro, accent e troca
  de pattern — não por trocar de escala no meio da faixa.

## Quando a 808 vira dona do bumbo

- Regra: um dono do bumbo por seção. Padrão medido é 909 dona (8/17 com
  four-floor) e 808 camada (bumbo vazio 11/17).
- Exceção medida (Absolute Friday, 120 BPM): 808 dona do four-floor e 909
  vazia. Usar quando o timbre grave da 808 é o caráter da faixa (house
  profundo, subfaixa A) — e então a 909 sai de verdade, não dobra por baixo.
- Exceção de desenho (Magneto, 125 BPM): bumbo 909 em `X......xX.X.....`,
  quebrado, sem four-floor. Reservar para breakdown/virada, não para a seção
  principal de pista.
- Nunca os dois bumbos disputando o mesmo step com timbres diferentes sem
  intenção declarada: ou dono + camada, ou troca de dono por seção.

## Estrutura longa e clímax por filtro/automação

- Mediana de 170 compassos: planejar arco (intro esparsa → groove → melodia →
  breakdown → clímax → saída), frases irregulares conforme
  `ia-producao-musical` §6 e `producao-estrutura-automacao`.
- Clímax por abertura de filtro/cutoff e entrada de camadas (open hat, ch
  16avos, 808 sincopada), não por subir BPM nem por empilhar notas na 303.
- Automação assimétrica a cada 1–3 compassos, desincronizada entre máquinas;
  pattern muda em frase irregular, não religiosamente a cada 8.
- Breakdown pode usar a exceção ambient (303 esparsa) ou o bumbo quebrado;
  o retorno ao four-floor limpo é o evento, não um riser genérico.

## Pontes: o que muda para hard 150+ e para DnB

- Para hard 150–158 (`producao-hard-150-158`, `ia-hard-techno`): o shuffle
  alto da receita B sai, o ch 16avos da receita C vira padrão, slides da
  303-2 seguem caindo, pedal aperta e a antecipação em steps 3/7/11/15 entra
  (ver `producao-pedal-grave-303`). Four-floor continua, melodia encurta.
- Para DnB (`ia-drum-and-bass`, `producao-dnb-two-step`,
  `producao-halftime-85`, `ia-hard-drums-bass`): o four-floor acaba — bumbo
  e caixa viram two-step/halftime, o grave vira sub contínuo e a 303 deixa de
  ser melodia sobre pedal para virar textura/riser. Não transportar esta
  receita mudando só o BPM.

## QC antes de entregar

- BPM dentro de 100–142 e subfaixa declarada (A/B/C) com a receita aplicada.
- Um dono do bumbo por seção; 808 vazia ou camada, salvo exceção declarada.
- Shuffle ~90 na subfaixa B; ch 16avos (~14 hits) só na C; síncope só na A.
- Pedal 303-2 perto de 60% e 303-1 perto de 33%, slides ~45–49% (40% na C).
- Caixa enxuta (~2 hits), open hat no offbeat, nenhuma nota fora da escala.
- Estrutura longa com clímax por filtro/camada; frases não múltiplas de 8
  em todas as máquinas ao mesmo tempo (`ia-producao-musical` §6).

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

