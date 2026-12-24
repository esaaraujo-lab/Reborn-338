---
name: producao-pedal-grave-303
description: "Pedal grave das duas TB-303 no Reborn 338, medido no corpus: 303-2 âncora ~60% e 303-1 resposta ~33% uma oitava acima, slides ~50%, receitas por intensidade 60/80/95%+, vizinhos de escala, cutoff como melodia e QC de nota fora da escala."
---

# producao-pedal-grave-303 — Pedal grave 303 medido

Como as duas 303 dividem o grave no Reborn 338: uma ancora no pedal, a outra
responde. Base: análise medida de 20/12/2026 sobre todo o corpus (four-floor
melódico, hard e extremos). Percentuais são os medidos; não inventar outros.

## Regras-mãe (não duplicar, aplicar)

- Estrutura, frases irregulares e automação: `ia-producao-musical` §6 e
  `producao-estrutura-automacao`. Aqui só a linha de baixo das 303.
- Contexto por faixa de BPM: `producao-four-floor-melodico` (100–142),
  `producao-hard-150-158` e `ia-hard-techno` (hard), `ia-drum-and-bass`,
  `producao-dnb-two-step`, `producao-halftime-85` e `ia-hard-drums-bass`
  (quando o grave deixa de ser pedal 303 e vira sub).
- Bateria que acompanha o pedal: `producao-drums-808-909`.
- Geração no motor: `ia-patterns`; síntese/knobs da 303: `ia-synth-303`.

## Assinatura medida do corpus

- 303-2 é a âncora: pedal (nota tônica repetida) em ~60% dos steps ativos.
- 303-1 é a resposta: pedal em ~33%, uma oitava acima da 303-2; o restante
  são notas melódicas/vizinhas. As duas não pedalam igual ao mesmo tempo.
- Slides ~50% nas duas (medido 49% na 303-2, 45% na 303-1 no four-floor
  melódico): a linha é ligada, o slide é o gesto principal, não enfeite.
- Accents: 303-1 ~34–38% contra 303-2 ~22–27%. Quem canta acentua mais;
  a âncora acentua menos e sustenta.
- Leitura prática: grave = pedal + slide + filtro. Melodia de verdade mora
  na 303-1 e nos vizinhos, não em trocar a tônica da 303-2.

## Extremo medido: pedal 94–99% (Eb@ss, 4-Binha, Nord)

- 303-2 com pattern único e pedal de 94–99%: praticamente uma nota só.
- Eb@ss usa tune −7 na 303: o caráter vem da afinação deslocada, não de
  notas novas. Registrar o tune no pattern/preset, não "corrigir" de ouvido.
- O movimento vem do cutoff: 829 + 620 eventos de automação de cutoff
  medidos nas faixas extremas. É o filtro que faz a frase; a nota fica.
- Usar como seção de pressão máxima ou faixa inteira de drone ácido; exige
  bateria e automação trabalhando, senão vira loop morto.

## Referências intermediárias e exceção

- Black Tie: pedal 64% na 303-2 e 42% na 303-1 — acima da mediana do corpus,
  ainda com resposta melódica audível. Modelo do hard bem ancorado.
- No hard, antecipação do pedal nos steps 3/7/11/15: o grave entra um step
  antes do tempo forte e empurra a frase (detalhe em `producao-hard-150-158`).
- Snowfall é a exceção melódica: pedal de só 20%. Linha cantada de verdade,
  pedal vira apoio. Usar quando a faixa pede melodia, não pressão — e então
  declarar a exceção, não fingir que é o padrão do corpus.
- Serendipity (140 BPM) confirma a tendência: 303-2 com pedal de só 43% e
  notas D/E/A — conforme o BPM sobe, o pedal afrouxa ou a linha simplifica.

## Receita por intensidade de pedal

### Pedal ~60% — padrão do corpus (default)

- 303-2: ~60% tônica, resto vizinhos curtos que voltam ao pedal.
- 303-1: ~33% tônica uma oitava acima, motivo melódico curto por cima.
- Slides ~50%, accents 303-1 ~34–38% e 303-2 ~22–27%.
- Default para four-floor melódico e hard; só sair daqui com intenção.

### Pedal ~80% — pressão

- 303-2 sobe para ~80% de tônica; vizinhos viram eventos raros e marcados
  (fim de frase, virada), não conversa constante.
- 303-1 mantém resposta, mas mais curta: menos notas, mais accent e slide.
- Compensar com automação de cutoff/resonância mais ativa; sem isso a
  seção perde movimento e parece pattern esquecido ligado.
- Uso: clímax, seção principal do hard, ponte antes do breakdown.

### Pedal 95%+ — extremo (modelo Eb@ss/4-Binha/Nord)

- 303-2 pattern único, pedal 94–99%; considerar tune deslocado (ex.: −7)
  como parte do timbre, registrado e reproduzível.
- Melodia = automação de cutoff (ordem de grandeza medida: centenas de
  eventos, 829+620). Desenhar a curva como frase: subida, respiro, pico.
- 303-1 ou sai, ou entra esparsa por cima; duas âncoras extremas ao mesmo
  tempo anulam o contraste e achatam o grave.
- Uso curto e intencional; QC de fadiga obrigatório (ouvir a seção inteira).

## Vizinhos do pedal (sair sem perder a tônica)

- b7: o vizinho mais seguro — desce um tom e volta; groove sem trocar acorde.
- b3: cor menor sobre o pedal; usar em fim de frase, não como nova tônica.
- 4 (quarta justa): suspensão que pede retorno ao pedal; bom antes da virada.
- b2 frígio: tensão máxima, um semitom acima; raro, curto e resolvendo no
  pedal — é tempero, não base. Abuso descaracteriza a tonalidade.
- Regra: vizinho é visita. Se a nota fora do pedal dura mais que o retorno,
  a seção trocou de tônica — ou assume a troca, ou volta para a receita.

## Slides e accents (gesto, não decoração)

- Slide liga o pedal ao vizinho e o vizinho de volta: é assim que 60% de
  pedal soa melódico em vez de metralhadora de tônica.
- Manter slides perto de ~50%; cair muito abaixo deixa a linha picotada e
  fora da assinatura medida (no techno rápido 138–142 caem para 40%, teto
  da queda aceitável nesta família).
- Accent marca a frase: mais na 303-1 (~34–38%), menos na âncora
  (~22–27%). Accent em tudo = accent em nada; reservar para os pontos
  que o ouvido deve seguir, combinando com a abertura do filtro.

## Um dono do grave por seção

- Por seção, uma máquina é dona do grave: normalmente a 303-2 no pedal.
  A 303-1 responde uma oitava acima; 808/909 cuidam de bumbo/camada
  (`producao-drums-808-909`), sem linha de baixo concorrente.
- Troca de dono é evento de estrutura (breakdown, clímax), declarada e
  audível — não duas âncoras disputando a tônica em oitavas vizinhas.
- Em DnB/halftime o dono vira o sub (`producao-dnb-two-step`,
  `producao-halftime-85`): a 303 sai do pedal grave e vira textura.

## Automação de cutoff como melodia

- Com pedal alto, quem canta é o filtro: desenhar cutoff (e ressonância)
  como frase com arco, não como LFO genérico ligado e esquecido.
- Automação assimétrica a cada 1–3 compassos, desincronizada da bateria e
  da outra 303 (`ia-producao-musical` §6, `producao-estrutura-automacao`).
- No extremo 95%+, a curva de cutoff é a composição: centenas de eventos
  medidos. Gravar a automação no projeto/.rbs, nunca depender de knob ao vivo.

## QC antes de entregar

- Percentual de pedal medido por 303 e dentro da receita declarada
  (60/80/95%+), ou exceção melódica declarada (modelo Snowfall, 20%).
- 303-1 uma oitava acima da âncora; um dono do grave por seção.
- Slides ~50% (mínimo ~40% no rápido), accents 303-1 > 303-2 nas faixas
  medidas (~34–38% contra ~22–27%).
- Nenhuma nota fora da escala: conferir vizinho a vizinho (b7, b3, 4, b2)
  contra a tonalidade; nota estranha sem função = corrigir ou remover.
- Tune deslocado (ex.: −7) registrado; automação de cutoff gravada e
  audível como frase, principalmente no pedal 80% e 95%+.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

