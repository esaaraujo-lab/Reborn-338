---
name: plugin-jv-1080
description: "Skill de referência interna do sintetizador polifônico JV-1080, levantada a partir do código interno do plugin (mapa de parâmetros, tabelas de nomes e bancos de presets) e da interface dele. Tudo com as nossas palavras; nada aqui é citação de manual nem código copiado. Arquivos-fonte privados em…"
---

# plugin-jv-1080 — JV-1080 (Roland Cloud VST3)

Skill de referência interna do sintetizador polifônico JV-1080, levantada a
partir do código interno do plugin (mapa de parâmetros, tabelas de nomes e
bancos de presets) e da interface dele. Tudo com as nossas palavras; nada
aqui é citação de manual nem código copiado. Arquivos-fonte privados em
`~/workspace/tools/roland-vst3/JV-1080/` — nunca no repo, nunca no backup.
Nota de análise: `~/workspace/research_notes/plugins-roland/jv-1080/analise.md`.

## 1. O que é, em uma frase

Um sintetizador polifônico por amostras: cada som tocável (patch) combina
até 4 tons; cada tom toca 1 ou 2 ondas PCM, passa por filtro e amplificador
com envelopes próprios, e soma efeitos. Um segundo modo (rhythm set) mapeia
um som de percussão diferente em cada tecla. Polifonia máxima: 128 vozes,
contadas como patches × tons × ondas — um patch de 4 tons estéreo gasta
8 vozes por nota. Quando passa de 128, a nota de menor prioridade é cortada
primeiro (a prioridade é um ajuste do patch).

## 2. Arquitetura do som

### 2.1 Patch = até 4 tons

- O patch é a unidade que se toca. Cada tom liga/desliga sozinho.
- Tons podem cobrir faixas diferentes de tecla e de velocidade, com
  transições suaves nas bordas (fade de tecla e de velocidade).
- Dois tons podem ser combinados de 10 maneiras (estruturas): em paralelo
  com filtros separados, em série (um tom alimenta o filtro do outro),
  ou com um reforço (booster) que distorce o sinal entre eles. O booster
  tem nível próprio e só existe em algumas estruturas.
- Afinação do patch: grosso (±4 oitavas em semitons), fino (±50 cents),
  oitava, afinação esticada (stretch, 4 níveis) e "analog feel"
  (desafinação aleatória leve entre vozes, 0–127).
- Modo mono/poly, legato (com ou sem retrigger), portamento (2 modos,
  2 tipos de início, tempo 0–127), bend para cima e para baixo
  (0–48 semitons cada), prioridade de voz.
- Quatro ajustes de compensação do patch inteiro: corte, ressonância,
  ataque e release (cada um desloca o valor dos tons, centro em 64).

### 2.2 Tom = onda + filtro + amplificador + 2 LFOs

Cada tom tem 142 parâmetros. A cadeia é:

**WG (gerador de onda)**
- Escolhe a onda PCM (1–1083, estéreo em pares L/R) e o ganho de entrada
  (−6/0/+6/+12 dB).
- Afinação própria (grosso, fino, aleatória 0–30), acompanhamento de tecla
  do pitch (−200% a +200%, centro 64) e do pan, pan aleatório e alternado.
- Atraso de início do tom (0–149, ou sincronizado ao tempo) e 4 modos de
  atraso.
- FXM (modulação cruzada de frequência): liga/desliga, 4 cores, profundidade
  0–16 — usa uma onda para modular a frequência da outra, som metálico.
- Envelope de pitch próprio: profundidade (−12 a +12 semitons), 4 tempos
  (T1–T4) e 5 níveis (L0–L4), com sensibilidade à velocidade e ao tempo
  por tecla.

**TVF (filtro variante no tempo)**
- 7 tipos de filtro (inclui passa-baixas, passa-banda, passa-altas e pico).
- Corte 0–127 (default 127, aberto), ressonância 0–127, acompanhamento
  de tecla do corte, 8 curvas de velocidade, sensibilidade à velocidade.
- Envelope de filtro: profundidade, 4 tempos, 5 níveis, sensibilidade à
  velocidade e ao tempo por tecla.
- Viés (bias): desloca o corte conforme a tecla (posição e direção).

**TVA (amplificador variante no tempo)**
- Nível do tom 0–127, pan, 8 curvas de velocidade, sensibilidade 0–127.
- Envelope de volume: 4 tempos, 3 níveis de sustain (L1–L3); ataque
  padrão rápido (T1 0, T2/T3 10, release 10).
- Envios por tom para seco, chorus e reverb, separados para quando o
  multi-efeito está ligado ou não; saída atribuível (14 destinos).

**LFO 1 e LFO 2 (iguais)**
- 13 formas de onda (inclui seno, triângulo, serra, quadrada, aleatória e
  passo), taxa 0–149 (ou sincronizada ao tempo), atraso, fade-in
  (4 modos), disparo por tecla ou livre, desafinação de taxa.
- Profundidade separada para pitch, filtro, volume e pan (centro 64).
- LFO por passos: 16 passos com nível cada (28–100), em 2 tipos.

### 2.3 Matriz de controle (modulação por MIDI)

- 4 matrizes no patch, cada uma com 1 fonte e 4 destinos com sensibilidade.
- Fontes: roda de pitch, aftertouch, pedais, CCs (109 fontes listadas).
- Destinos: 34 alvos (pitch, corte, ressonância, níveis de envelope,
  pan, envios de efeito, taxa de LFO etc.).
- 4 fontes de controle do sistema, independentes do patch.
- Cada tom ainda tem chaves liga/desliga por controle (4 controles × 4 tons).

## 3. Biblioteca de ondas: 1.083 ondas PCM

Contagem exata da tabela de nomes do plugin. Famílias (aproximadas):

- Piano e teclas: piano de cauda estéreo em camadas (suave/forte × 3
  tomadas × L/R), pianos elétricos (várias marcas de época), cravo,
  clavinet, celesta, caixinha de música, órgãos (jazz, rock, igreja,
  giratório lento/rápido).
- Cordas e orquestra: violinos, violas, cellos, contrabaixo, seções,
  pizzicato, metais orquestrais, harpa.
- Sopros e metais: trompete, trombone, sax (alto/tenor/soprano), flauta,
  oboé, clarinete, fagote, trompa, gaita, acordeão.
- Baixo e guitarra: baixo elétrico/acústico/synth, violão nylon/aço,
  guitarra limpa/distorcida, com palhetada e harmônicos.
- Voz e pads: coros, vozes soltas, pads claros e suaves.
- Síntese: serras, quadradas, pulsos, ondas digitais, varreduras, ruído,
  "wave table" e ondas de efeitos.
- Bateria e percussão: bumbos (acústico, 808, híbrido, com reverb),
  caixas (natural, 808, rolo), chimbau aberto/fechado, tons, pratos
  (crash, ride, china), congas, bongôs, timbales, agogô, cabasa,
  maracas, cuíca, claves, triângulo, pandeiro, palmas, metrônomo,
  cliques de máquina (R8) — dezenas de variantes de tom e chimbau.
- Efeito e ambiente: espectro, sinos de vento, chuva, vozes processadas.

Cada onda estéreo ocupa 2 vozes de polifonia; ondas mono, 1.

## 4. Rhythm set (kit de bateria): 64 teclas

- Cada tecla (nota 35–98) é um instrumento com nome próprio de 12 letras.
- Cada tecla tem 4 geradores de onda (cada um com onda L/R, ganho, FXM,
  afinação, pan, nível e faixa de velocidade próprios) — ou seja, um som
  de bateria pode empilhar até 4 amostras comutadas por velocidade.
- Sem LFO nas teclas; com envelope de pitch, filtro e volume próprios,
  modo one-shot e nível relativo.
- Grupo de mudo (mute group, 0–31): chimbau aberto corta o fechado, etc.
- 149 parâmetros por tecla; nível, afinação, pan e envios como no tom.
- Mapa de teclas do banco de fábrica (64 nomes): bumbo com reverb,
  bumbo híbrido, side stick, caixa natural, palmas 808, rolo de caixa,
  tons com reverb, chimbau fechado/aberto, crash, ride, china, sino de
  ride, pandeiro, cowbell, congas, timbales, agogô, cabasa, maracas,
  apitos, güiro, claves, blocos, cuíca, triângulo, espectro, sinos de
  vento, metrônomo 1/2, clique R8.

## 5. Efeitos — 3 blocos por patch

### 5.1 Multi-efeito (MFX): 79 tipos

Tipo 0 é passagem direta. Famílias:

- EQ e filtro: Equalizer, Spectrum, Isolator, Low Boost, Super Filter,
  Step Filter.
- Dinâmica: Compressor, Limiter, Gate.
- Modulação: Phaser (4 tipos), Chorus (8 tipos, inclui 3D e 2 bandas),
  Flanger (5 tipos), Tremolo, Auto Pan, Step Pan, Rotary (2 tipos),
  Slicer, Ring Modulator (2 tipos), Auto Wah, Humanizer, Enhancer,
  Speaker Simulator.
- Distorção: Overdrive, Distortion, VS Overdrive, VS Distortion,
  Guitar Amp Simulator.
- Delay: Delay, Long Delay, Serial Delay, Modulation Delay, 3/4-tap,
  Multi Tap, Reverse, Shuffle, 3D, Time Ctrl (2), Tape Echo.
- Lo-fi: Noise, Compress, Radio, Telephone, Phonograph.
- Pitch: Pitch Shifter, 2-voice, Step Pitch Shifter.
- Reverb dentro do MFX: Reverb, Gated Reverb.
- Combinados em série (12): Overdrive/Distortion/Enhancer → Chorus,
  Flanger ou Delay; Chorus → Delay; Flanger → Delay; Chorus → Flanger;
  mais Sympathetic Resonance.
- Cada tipo tem 4–34 parâmetros próprios; o patch guarda 32 slots
  genéricos de parâmetro + 4 controles externos com sensibilidade.
- Envios do MFX para chorus e reverb, e saída atribuível.

### 5.2 Chorus dedicado: 3 modos

Chorus (9 params), Delay (14 params) e GM2 Chorus (7 params).
Nível 0–127, saída atribuível e seletor de saída.

### 5.3 Reverb dedicado: 5 modos

Reverb (4 params), SRV Room, SRV Hall e SRV Plate (10 params cada) e
GM2 Reverb (5 params). Nível 0–127.

## 6. Sistema e memórias

- Afinação mestra (24–2024, centro 1024 = 440 Hz), transposição de tecla,
  nível mestre 0–127, afinação de escala por nota (12 notas, temperamentos
  incluindo justa e árabe), canais MIDI de performance/patch/rhythm,
  receber program change e bank select.
- Memória: 128 memórias por banco; 5 bancos no plugin — PR-A a PR-D com
  presets de fábrica (512 no total) e PR-E vazio (banco de usuário).
- Nome de patch com 12 caracteres; categoria em 38 classes (piano, EP,
  teclados, sino, órgão, guitarra, baixo, cordas, metais, sax, lead,
  pads, voz, étnico, percussão, bateria, combinação etc.).
- Banco de fábrica por tema: PR-A abre com pianos; PR-B abre com
  guitarras distorcidas; PR-C abre com metais e sopros; PR-D abre com
  pianos elétricos e fecha com ambientes. Lista completa dos 512 nomes em
  `~/workspace/research_notes/plugins-roland/jv-1080/preset-names.json`.
- `Initial.bin` é o banco inicial (mesmo formato dos PR-x).

## 7. O que levar para o Reborn e para a Reborn AI

### 7.1 Reborn AI: timbres JV → parâmetros da 303

A Reborn AI gera timbre só com o que a 303 tem: onda (serra/quadrada),
corte, ressonância, modulação de envelope, decaimento, accent e slide.
O JV serve como vocabulário de referência — mapear a família, não copiar:

- Baixo synth JV (baixo redondo, sub): serra, corte 30–50%, ressonância
  baixa, env mod médio, decay médio. É o parente mais próximo da 303.
- Lead suave / flauta / voz: quadrada, corte 40–60%, ressonância baixa,
  env mod baixo, decay longo, pouco accent.
- Lead duro / techno / distorcido: serra, corte alto, ressonância alta,
  env mod alto, decay curto, accent em quase tudo + distorção (o JV
  usa booster e overdrive para o mesmo fim).
- Pad claro / cordas: fora do alcance da 303 (precisa de 4 tons
  desafinados + chorus + reverb); na IA, aproximar com decay longo,
  corte médio e ressonância baixa — e sinalizar que é aproximação.
- Piano/EP/metal acústico: fora do alcance (são amostras PCM, não
  síntese); a IA não deve prometer esses timbres na 303.
- Efeito de referência: chorus + delay curto + reverb de sala é a
  "cola" de quase todos os patches JV; na 303, o equivalente prático é
  decay + accent + um delay externo.

### 7.2 Arquitetura aplicável ao nosso motor

- Empilhar tons com faixa de tecla/velocidade e fade nas bordas é o
  mecanismo mais barato para enriquecer timbre sem novas ondas.
- FXM (modulação cruzada entre duas ondas) e booster (distorção entre
  tons) são duas formas de "sujar" o som que o nosso motor ainda não
  tem; o booster é o mais simples de prototipar (ganho + dobra).
- Matriz de controle (fonte → até 4 destinos com sensibilidade) é o
  modelo a seguir quando o Reborn ganhar modulação por CC.
- MFX com 79 tipos é referência de catálogo, não de implementação:
  os tipos que valem a pena primeiro são compressor, delay com tempo,
  chorus e reverb de sala — os mesmos que o JV trata como blocos
  separados e reutilizáveis.
- Kit rítmico por tecla (4 ondas por tecla comutadas por velocidade +
  grupo de mudo) é o modelo certo para o nosso sampler/kit de bateria.

### 7.3 O que NÃO dá para trazer

- As 1.083 ondas PCM são amostras gravadas; não existem no nosso
  sistema e não podem ser extraídas do plugin (ficam dentro do .vst3 /
  dos bancos, sem acesso). Só os nomes e a organização são nossos.
- Polifonia de 128 vozes e 4 tons por patch não cabem no modelo atual
  da 303 (monofônica por instância); valem como referência para um
  instrumento futuro, não para a 303.

## 8. Só dá para confirmar rodando no Windows

- Como soam os 512 presets e as ondas (timbre real, não só nomes).
- Latência, uso de CPU e comportamento do MFX em tempo real.
- Se os bancos PR-A..E carregam como no hardware (ordem, categorias).
- Detalhes de UI que o XML não guarda (cores exatas renderizadas,
  comportamento do zoom e do teclado virtual).

## Relacionadas

- `manuais-roland` — manuais Roland.
- `ia-synth-digital` — receitas digitais.
- `reborn-timbres` — timbres.
