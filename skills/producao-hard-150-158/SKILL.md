---
name: producao-hard-150-158
description: "Hard 150–158 BPM medido (Black Tie, n=16, 20/12/2026): 909 four-floor dono, 808 oh 16avos, 303-2 pedal, 303-1 acid, estrutura DJ e QC de gaps por máquina."
---

# producao-hard-150-158 — Hard techno 150–158 BPM medido

Skill de produção do Reborn 338 a partir de análise medida
(20/12/2026) do repertório Black Tie (aka de artista), n=16.
Estilo e regra de ouro vêm de `ia-hard-techno`,
`ia-hardtechno-4decks` e `ia-producao-musical` §6; geração de
patterns, de `ia-patterns`. Irmãs: `producao-drums-808-909`,
`producao-dnb-two-step`, `producao-halftime-85`,
`producao-four-floor-melodico`, `producao-pedal-grave-303`,
`producao-estrutura-automacao`. Contexto vizinho:
`ia-hard-drums-bass` e `ia-drum-and-bass` (não é DnB: é four-floor).
Estilo vizinho 150–160: `producao-hard-zaag` (schranz x zaag,
kick em variantes Stomper/Puncher/Jumper, cauda = baixo).

## Números medidos (base, não teto)

- Andamento: faixa 150–158 BPM, mediana 155 BPM.
- Duração DJ: mediana de 272 compassos.
- Shuffle: 0–56 (varia por faixa; não fixar um valor "da casa").
- Master: 92 (referência medida; conferir de ouvido por faixa).

## Receita de bateria (detalhe em producao-drums-808-909)
- 909 four-floor dono do bd: `X...X...X...X...` (15/16 faixas).
- sd da 909 vazio (15/16); ch da 909 denso, 12 hits.
- 808 dobra o bd four-floor (12/16) como camada, sd deslocado
  `..x.....x.......` e oh em 16avos contínuos.
- Um kick dono por seção; a dobra da 808 não vira segundo desenho.

## Receita das 303s: pedal × acid

### 303-2 — pedal grave
- Pedal em C em 64% das notas: a 303-2 ancora a tonalidade.
- Slides em 44%: o pedal se move por slide, não por salto de nota.
- Cutoff mediano 46: fechado, grave, corpo — não brilha.
- Aprofundamento: `producao-pedal-grave-303`.

### 303-1 — acid por cima
- Accents em 41% das notas: a 303-1 fala por acento.
- Cutoff mediano 84 / reso mediano 94: aberta e ressonante,
  o contraste com a 303-2 (cutoff 46) é o arranjo.
- Papéis fixos por faixa: pedal não vira acid no meio sem virada
  de seção; trocar papéis é evento, não deriva.

### Automação dos knobs
- Assimétrica, a cada 1–3 compassos, nunca as duas 303s juntas
  no mesmo compasso por padrão (regra de ouro,
  `ia-producao-musical` §6; método em
  `producao-estrutura-automacao`).

## Exceção medida: Atomic Cannon (esparsa)
- 303s com só 26 + 15 notas: quase silêncio melódico, a bateria
  e o espaço carregam a faixa.
- Centro tonal em G (não o pedal em C dominante do repertório).
- ch da 808 com length 8: polimetria curta no metal
  (`producao-drums-808-909` §6).
- Lição: esparso é opção dentro do hard, não erro de densidade;
  usar quando o drop precisa de ar antes do clímax.

## Frases irregulares × anti-padrão dos 8

### Leave My Body (versão PETDuo) — o modelo
- Frases irregulares de 3/5/7/11/13 compassos, dessincronizadas
  por máquina: cada máquina troca em seu próprio compasso.
- É a regra de ouro aplicada (`ia-producao-musical` §6,
  `ia-hardtechno-4decks`): produção perfeita que nunca soa
  escrita por IA.

### Versões antigas — anti-padrão medido, não repetir
- Gaps de troca em múltiplos de 8 e máquinas trocando juntas:
  previsível, mecânico, rejeitado de ouvido.
- Se o mapa de trocas mostrar 8/16/24 religiosamente, reescrever
  o mapa antes de renderizar — não é detalhe de mixagem.

## Estrutura DJ
- Intro longa e outro longo para mixar dentro/fora; corpo com
  um clímax único, não picos iguais repetidos.
- Mediana de 272 compassos na versão DJ é referência de escala,
  não meta: a frase irregular decide onde cada seção termina.
- Duas versões sempre: DJ (intro/outro de mixagem) e normal
  (direta), mesmo desenho musical, nome de arquivo completo com
  autoria e tipo (DJ Mix) — sem rótulo curto.
- Arco tensão/respiro/drop e mapa de trocas:
  `producao-estrutura-automacao`.

## QC antes de entregar
- [ ] BPM dentro de 150–158 ou desvio justificado; shuffle
      escolhido por faixa dentro de 0–56, não herdado.
- [ ] 909 dono do bd four-floor; 808 camada (dobra + oh 16avos).
- [ ] 303-2 pedal (referência: C 64%, slides 44%, cutoff ~46) e
      303-1 acid (accents ~41%, cutoff ~84, reso ~94) — ou
      exceção esparsa declarada, tipo Atomic Cannon.
- [ ] Gaps de troca medidos por máquina: nenhum múltiplo de 8
      religioso, nenhuma troca sincronizada de todas as máquinas.
- [ ] Automação assimétrica 1–3 compassos, dessincronizada.
- [ ] Clímax único identificável; intro/outro DJ mixáveis.
- [ ] Versões DJ e normal entregues, arquivos com nome completo.
- [ ] Master conferido de ouvido a partir da referência 92;
      LUFS/TP medidos no render final
      (`producao-estrutura-automacao`).

## Referências cruzadas
`ia-producao-musical` §6 · `ia-hard-techno` ·
`ia-hardtechno-4decks` · `ia-patterns` · `ia-hard-drums-bass` ·
`ia-drum-and-bass` · `producao-drums-808-909` ·
`producao-pedal-grave-303` · `producao-four-floor-melodico` ·
`producao-dnb-two-step` · `producao-halftime-85` ·
`producao-estrutura-automacao`.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).


## Autoalimentação — madrugada 21/12/2026
Novos atos catalogados (P71–P82 em `ia-hard-techno-produtores`, stems
por máquina no banco): hard atual KØZLØV, Lessss, Cassie Raptor,
Caravel, Hadone, Anetha (rolling offbeat 303-2 + stab rave 303-1,
150–158); industrial/EBM Vatican Shadow, Orphx, Phase Fatale, Silent
Servant, Tommy Four Seven, Shifted (132–150, kick quebrado, metal
707, pedal esparso distorcido — peso sem velocidade).

## Autoalimentação — madrugada 23/12/2026
- **Hard-atual pesado (Shlømo, Trym, Parfait, Dyen, Basswell, Alignment,
  Azyr, Fantasm; 150–158):** 303-2 rolling offbeat grave (densidade
  ~0,55, antecipação nos steps 4/8/12/16), 303-1 acid/stab densa (~0,45)
  em resposta; 909 kick dono + clap 5/13 + hats 16avos acentuados no
  offbeat, ghost de virada no 4º compasso; 808 ghost/tom esparso sem
  dobrar o kick; 707 open hat offbeat + crash no ciclo de 4.
- **Industrial/hipnótico (Oscar Mulero, Rrose, Blawan, Function, Mike
  Parker, Donato Dozzy, Sigha, Karenn; 134–141):** 303-2 pedal frígio
  com slide (~0,30 de slides), 303-1 blip raro (~0,25); 909 kick seco e
  hats pares esparsos; 808 cowbell/rim metálico nos steps 4/12; 707
  hats ímpares contidos. Hipnose por repetição com micro-variação,
  nunca grade mecânica de 8 compassos.
- 80 stems novos (8 compassos, parse validado), vertentes
  hard-atual/industrial em `Midi/stems-midi.json`.

## Autoalimentação — madrugada 24/12/2026
- **Hard-atual/schranz bounce (Vendex, Airod, Jacidorex, Cloudy, Sikoti,
  Omaks, XRTM, Schacke; 150–158):** mesma receita hard-atual (303-2
  rolling offbeat grave, 303-1 acid/stab em resposta, 909 kick dono +
  hats 16avos acentuados, 808 ghost sem dobrar kick, 707 open hat
  offbeat). Variações de assinatura: bounce/groove dentro do schranz
  (Cloudy) pede swing no hat sem afrouxar o kick; trance-acid (Schacke)
  declara a mistura e mantém o baixo rolante na raiz.
- **Industrial/hipnótico (Dasha Rush, Adriana Lopez, Kr!z, Zadig,
  Marcal, Arnaud Le Texier, Henning Baer, Jeroen Search; 135–141):**
  pedal frígio com slide, blip raro, metal 808 cowbell/rim, hats
  esparsos; EBM/marcha metálica (Dasha Rush) e groove torto (Marcal)
  como tempero, hipnose por micro-variação.
- 80 stems novos (8 compassos, parse validado), vertentes
  hard-atual/industrial em `Midi/stems-midi.json`.

## Autoalimentação — madrugada 25/12/2026
- **Hard-atual/hard rave (Novah, Vieze Asbak, Raxeller, Holy Priest,
  KUKO, Nicolas Julian, KLOFAMA, Toxic Machinery; 152–160):** mesma
  receita hard-atual (303-2 rolling offbeat grave, 303-1 acid/stab em
  resposta, 909 kick dono + hats 16avos acentuados, 808 ghost sem dobrar
  kick, 707 open hat offbeat). Variações: bounce tekno (Vieze Asbak)
  pede bass emborrachado no offbeat sem afrouxar o kick; acid de pista
  (Nicolas Julian) sobe a 303-1 para protagonista com cutoff alto;
  industrial cinematográfico (Raxeller, KLOFAMA, Toxic Machinery)
  mantém textura metálica no 808 e teto 160 BPM.
- **Industrial/hipnótico (Ancient Methods, Ansome, UVB, Inhalt der
  Nacht, Claudio PRC, Kangding Ray, Svreca, Scalameriya; 134–141):**
  pedal frígio com slide, blip raro, metal 808 cowbell/rim, hats
  esparsos; EBM/war funk (Ancient Methods) e hardware pots-and-pans
  (Ansome) como tempero, hipnose profunda/clínica (Claudio PRC, Svreca)
  por micro-variação.
- 80 stems novos (8 compassos, parse validado), vertentes
  hard-atual/industrial em `Midi/stems-midi.json`.

## Autoalimentação — madrugada 27/12/2026
- **Hard-atual neo-rave/trance (Restricted, blk., Odymel, Mischluft,
  Funk Tribu, Narciss, In Verruf, Alt8; 148–158):** kick saturado dono,
  303-2 rolling offbeat 2/6/10/14 (cutoff 48/reso 72), 303-1 stab/blip
  eufórico em resposta, 909 hats 16avos parede, 808 ghost/tom, 707 open
  hat offbeat. Variações: rawstyle/industrial/hardcore (Restricted) =
  kick de parede e drops múltiplos, cauda do kick vira baixo; rave
  romântica/trance (Odymel, Funk Tribu, Mischluft, Narciss) = melodia
  luminosa por cima sem afrouxar a base; acid de rave (Alt8) sobe a
  303-1 rasgada. Euforia nunca troca o dono do bumbo.
- 40 stems novos (8 compassos, parse validado), vertente hard-atual em
  `Midi/stems-midi.json`.
