---
name: producao-techno-classico
description: "Techno clássico medido no corpus 20/12/2026 (Techno n=393 + pasta Hard Techno n=29): 909 four-floor, 303 pedal/slides, traits detroit/dub/hardgroove/industrial e ponte para schranz/hard."
---

# producao-techno-classico — Techno clássico e pasta Hard Techno

Skill de produção do Reborn 338 a partir do corpus medido em
20/12/2026. Estilo vem de `ia-techno` e `ia-hard-techno`; regra de
ouro de produção, de `ia-producao-musical` §6; geração de patterns,
de `ia-patterns`. Árvore: `producao-techno-arvore`. Irmãs e pontes:
`producao-schranz`, `producao-acid-303`,
`producao-minimal-techno`, `producao-hard-150-158`,
`producao-drums-808-909`, `producao-estrutura-automacao`,
`producao-four-floor-melodico`.

Regra de leitura: BPM sozinho não define estilo. As vertentes
detroit, dub, industrial e hardgroove entram aqui só como leitura
de traits (traços medidos de shuffle, espaço, mod e groove) —
declarado: as pastas do corpus não as separam, não existe pasta
detroit/dub/industrial/hardgroove para citar como prova. Quem
classifica é o conjunto kick + hats + 303 + shuffle + mod.

## Números medidos — Techno (n=393)

- Composição: 388 arquivos RB40 + 5 MIDI.
- BPM mediano 140; duração mediana 199 compassos (bars).
- 303: notas medianas 268 (303-1) / 289 (303-2) por faixa —
  303 cheia, protagonista, não enfeite.
- Pedal (nota grave repetida): 47% (303-1) / 63% (303-2).
- Slides: 41% (303-1) / 44% (303-2) das notas.
- 909: kick four-floor em 47% dos casos — metade do corpus
  NÃO é four-floor estrito; não forçar.
- 808: kick four-floor dobrado com a 909 em 55 casos —
  reforço de sub/peso, não segunda bateria.
- Mods mais frequentes: Standard 110, TechnoBox 60.

## Números medidos — pasta Hard Techno (n=29)

- BPM mediano 159, faixa 138–160: teto encostado em 160,
  mediana alta — pasta de velocidade, mas ver regra acima.
- 909: kick four-floor em 93%; hats (ch) em 16avos,
  mediana 16 por pattern; snare (sd) nos tempos 2 e 4.
- 808 vazia em 86%: uma bateria só, a 909 manda.
- 303 esparsa: notas medianas 59 (303-1) / 14 (303-2);
  pedal da 303-2 em 93% — quando entra, é pedal grave.
- Seleção de patterns 303 (sel): 138/120 trocas — troca
  constante de pattern é a assinatura, não loop eterno.

## Leitura por traits (não por pasta)

- Clássico/detroit: shuffle presente, acordes/stabs como
  harmonia, 303 melódica com slides; groove acima de peso.
- Dub: espaço e delay — poucos elementos, cauda longa,
  303 esparsa, silêncio entre hits; menos notas, mais eco.
- Hardgroove: shuffle >= 80 em 10% do corpus Techno;
  percussão sincopada sobre four-floor, hats tortos.
- Industrial: mods Pitch Black / Plasmafire como cor;
  timbre áspero, ruído e distorção no lugar de melodia.

## Receita — clássico/detroit

1. BPM em torno de 140 (mediana), sem tratar como fronteira.
2. 909 four-floor OU kick sincopado (47% é four-floor);
   hats em 16avos com shuffle moderado.
3. 303-1 melódica (rumo a 268 notas), slides ~41%;
   303-2 em pedal (63%) respondendo, slides ~44%.
4. Acordes/stabs curtos como harmonia; baixo não compete
   com o pedal — escolher um dono do grave por seção.
5. Mod Standard ou TechnoBox como ponto de partida.

## Receita — dub

1. Reduzir: metade dos elementos do clássico, delay longo
   sincronizado, reverb como instrumento.
2. 303 esparsa, frases curtas com respiro; pedal só em
   trechos de tensão.
3. Kick four-floor macio ou meia-velocidade percebida;
   hats espaçados, nunca parede de 16avos.
4. Automação lenta de cutoff/delay (`producao-estrutura-automacao`).

## Receita — hardgroove

1. Four-floor firme + shuffle >= 80 como assinatura.
2. Percussão (909/707) sincopada: hits fora do tempo,
   hats abertos deslocados, clap fora do 2/4 ocasional.
3. 303 em pedal rítmico, pouca melodia; groove vem do
   deslocamento, não da velocidade.

## Receita — industrial

1. Mod Pitch Black ou Plasmafire; distorção no kick/303
   via FX dedicado por máquina, nunca master geral.
2. 303 áspera, cutoff alto, ressonância no limite;
   slides como grito, não como melodia.
3. Elementos metálicos/ruído em patterns próprios;
   estrutura por blocos de timbre, não por harmonia.

## Ponte para schranz / hard nosso

- Pasta Hard Techno (159 med., four-floor 93%, ch 16,
  sd 2/4, 808 vazia 86%) já é a ante-sala: acelerar e
  endurecer o kick leva a `producao-schranz`; manter
  150–158 com 303-2 pedal + 303-1 acid leva a
  `producao-hard-150-158`.
- O que muda na ponte: 303 cheia (268/289 notas) vira
  esparsa (59/14), troca de pattern vira constante
  (sel 138/120) e a 808 sai de cena.
- O que não muda: regra de ouro (`ia-producao-musical`
  §6) — frases irregulares por máquina, nunca troca
  religiosa a cada 8 compassos nem todas juntas.

## QC

- [ ] BPM citado com traits, nunca como prova de estilo.
- [ ] Trait declarado (detroit/dub/hardgroove/industrial)
      com evidência: shuffle, espaço, mod ou groove.
- [ ] 303 conferida: notas, pedal % e slides % na faixa
      do corpus ou desvio justificado por escrito.
- [ ] Four-floor: se ausente, é escolha (53% do Techno);
      se presente com 808 dobrada, conferir fase/peso.
- [ ] Pasta Hard Techno: ch 16avos, sd 2/4, 808 vazia,
      sel 303 trocando — ou declarar que é outra coisa.
- [ ] Gaps de pattern por máquina medidos (regra §6);
      automação de knobs assimétrica a cada 1–3 bars.
- [ ] Ouvir no standalone clicando nos controles reais;
      número de planilha não aprova faixa.

## Referências cruzadas

`ia-techno`, `ia-hard-techno`, `ia-producao-musical` §6,
`ia-patterns`, `producao-techno-arvore`, `producao-schranz`,
`producao-acid-303`, `producao-minimal-techno`,
`producao-hard-150-158`, `producao-drums-808-909`,
`producao-estrutura-automacao`, `producao-four-floor-melodico`.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).


## Rodada madrugada 22/12/2026 — receita hardgroove × peak-time
- **Hardgroove (138–144 BPM):** identidade na percussão, não no kick.
  909 four-floor dono + clap 2/4; hats do 909 swingados (acento nos
  16avos ímpares); 808 = toms rolando (41/43/45/47/50) nos ímpares como
  tema + rim/conga; 707 shaker ímpar + ride baixo. 303-2 pedal frígio
  (densidade ~0,50, antecipação 4/8/12/16), 303-1 stab curto uma oitava
  acima. Ghost de snare só na virada do 4º compasso.
- **Peak-time/hipnótico (134–140 BPM):** 303-2 rolling em offbeat
  (densidade ~0,60 + boost nos offbeats), open hat do 909 no offbeat,
  707 offbeat, 808 esparso (ghost 8/16, tom na virada). 303-1 stab em
  resposta, nunca tema contínuo; evolução por filtro/densidade, frases
  irregulares (regra de ouro, sem troca religiosa a cada 8).
- Atos e stems: DVS1, Samuel L Session, Developer, James Ruskin,
  DJ Rolando, ANNĒ, Regal86, Mark Williams (hardgroove); Joseph
  Capriati, Sam Paganini, Marco Faraone, Luigi Madonna, Gaetano
  Parisio, Psyk, Exium, Lewis Fautzi (peak-time). 80 stems, 8 compassos,
  parse validado. Não confundir hardgroove com schranz: groove swingado
  138–144 × parede reta 148–158 (`producao-schranz`).
