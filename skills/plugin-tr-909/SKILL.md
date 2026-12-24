---
name: plugin-tr-909
description: "Referência viva do TR-909 em plugin, levantada por inspeção interna do .vst3, dos arquivos de interface (Script UI), do banco de fábrica (1 Preset.bin, decodificado) e do manual da versão de lançamento. Tudo aqui está escrito com as nossas palavras; valores numéricos, faixas e defaults vieram do…"
---

# Plugin TR-909 — Roland Cloud v1.1.3

Referência viva do TR-909 em plugin, levantada por inspeção interna do
`.vst3`, dos arquivos de interface (Script UI), do banco de fábrica
(`1 Preset.bin`, decodificado) e do manual da versão de lançamento.
Tudo aqui está escrito com as nossas palavras; valores numéricos,
faixas e defaults vieram do código interno do plugin (Script.xml e
banco), não do texto do manual.

> **Atenção:** o binário é a versão **1.1.3.22072** — mais nova que o
> manual de 2018. O que o manual descreve é a versão de lançamento; a
> 1.1.3 traz o motor de timbres do TR-8S (timbres FM e analógicos
> modelados, FX por voz, Scatter, Motion, delay/reverb/MFX). Onde os
> dois divergem, vale o binário. Os arquivos do plugin ficam PRIVADOS
> (`~/workspace/tools/roland-vst3/TR-909/`) — nunca no repo nem no
> backup. Análise completa em
> `~/workspace/research_notes/plugins-roland/tr-909/analise.md`.

## Quando usar

- Para corrigir o comportamento da 909 do Reborn contra a referência
  viva (motor `crates/orb-engine/src/tr909.rs`, painel
  `assets/ui/layout.tsv`).
- Para importar os kits/patterns de fábrica como referência de som e
  de groove.
- Para alinhar o MIDI do Reborn (notas, CCs, multi-out) com o do plugin.
- Para desenhar a skin da 909 — ver `SKIN.md` nesta mesma pasta.

## 1. As 11 vozes

Ordem fixa no painel e no MIDI: 1 BD (bombo), 2 SD (caixa), 3 LT, 4 MT,
5 HT (tons baixo/médio/alto), 6 RS (aro), 7 HC (palmas), 8 CH (chimbal
fechado), 9 OH (chimbal aberto), 10 CC (crash), 11 RC (ride).

Cada slot carrega um timbre com ID fixo: BD 27, SD 41, LT 31, MT 33,
HT 34, RS 35, HC 36, CH 37, OH 38, CC 39, RC 40. No arquivo do banco os
slots aparecem ordenados por ID crescente (o SD fica por último).

### 1.1 Controles por voz (modelo interno — escala 0–255 salvo indicação)

| Controle | Faixa | Default | No painel clássico |
|---|---|---|---|
| TUNE | 0–255 | 128 | BD, SD, LT, MT, HT, CC, RC |
| DECAY | 0–255 | 128 | BD, SD, LT, MT, HT, CH, OH |
| LEVEL | 0–255 | 255 | todas |
| GAIN | 0–161 | 81 | só no modelo (não é knob do painel) |
| PAN | 0–255 | 128 | vista expandida |
| REVERB SEND | 0–255 | 128 | só no modelo |
| DELAY SEND | 0–255 | 224 | só no modelo |
| LFO SWITCH | 0/1 | 1 | só no modelo |
| LFO DEST | 0–62 | 1 | só no modelo |
| LFO DEPTH | 0–255 | 128 | só no modelo |
| BOOST | 0–255 | 128 | vista expandida (ver §1.3) |
| FX (envio p/ o FX da voz) | 0–255 | 0 no Script / 128 nos kits de fábrica | só no modelo |

O terceiro knob de cada voz muda de função conforme a voz:

- **BD: ATTACK** (0–255, default 128) — o clique/ataque do bombo.
- **SD: SNAPPY** (0–255, default 128) — o ruído da esteira; para a
  esquerda o som fica mais seco, para a direita o decay estende.
- **Toms: COLOR** (0–255, default 128) — o caráter do tom.
- **CH/OH/CC/RC: controle PCM** — Coarse Tune 0–48 (default 24), Rate
  0–200 (default 200), Spread 0–100 (default 50), Bit Reduce 0–12
  (default 0), Attack, Hold (modo/tempo/passo) e um filtro com cutoff,
  ressonância, attack, decay, envelope e velocidade.

### 1.2 Motores de timbre por slot

O slot não é só "o som do 909": o plugin aceita três famílias de timbre
por voz, herdadas do motor do TR-8S:

- **Analógico modelado (ACB):** VCO com envelope/attack/decay, mistura
  de oscilador e ruído, passa-altas, filtro com tipo (6 opções), cutoff,
  ressonância, envelope, attack, decay, acompanhamento de tecla e
  velocidade, VCA com attack, e modulação (forma de onda, taxa, atraso,
  destinos VCO/VCF/VCA, disparo).
- **FM:** por voz, com profundidade, razão/frequência, decay, feedback,
  filtros passa-altas e passa-baixas com ressonância, envelope de pitch;
  o BD soma corpo e clique; o SD soma ruído; os tons somam ruído; as
  palmas têm número de palmas, intervalo entre elas e nuance; as vozes
  de percussão têm harmônicos; duas vozes têm dois operadores.
- **PCM (sample):** endereço, tamanho, início, fim, fim máximo,
  frequência de amostragem, canal (0–2) e ganho (0–36, default 18).
  Os dados de áudio vivem dentro do binário e não são extraíveis por
  inspeção — o banco guarda só os parâmetros.

### 1.3 FX por voz + BOOST

Cada voz tem um efeito próprio, com 17 tipos (o tipo é um número 0–16,
default 12 no Script; os kits de fábrica usam o tipo 0). Tipos
presentes no modelo: Boost, Comp+Drive, Comp, Crusher (redução de
bits/taxa), Drive, filtro por envelope, filtro, Hi-Boost, passa-altas,
isolador, Lo-Boost, passa-baixas, ring mod, saturador, Spread e Thru.

**Compressor por voz** (o mesmo bloco no Comp e no Comp+Drive): Attack
default 158, Release 49, Threshold 0–40 (default 8), Gain 0–80
(default 47), Ratio 0–13 (default 3), Knee 0–9 (default 0), Balance
default 128. O Comp+Drive soma: Drive default 192, Level 45, HP 64,
pré-EQ (freq 128, graves 214, agudos 174) e pós-EQ (freq 128, graves
214, agudos 214).

**BOOST** (0–255, default 128, knob da vista expandida): empurra o
som da voz. Nos kits de fábrica com drive, o BOOST sobe e o LEVEL cai
junto para compensar (ver §4). O que o BOOST alimenta exatamente
(ganho do compressor, drive ou volume) só se confirma rodando o plugin.

## 2. Kit

Um kit reúne as 11 vozes + os efeitos do kit. Nomes com até 16 caracteres.

- **KIT LEVEL** 0–127, default 107 (kits de fábrica: 108).
- **TOTAL TUNE** 0–255, default 128 — afinação global do kit.
- **Grupos:** kit e cada voz pertencem a grupos (máscaras de bits) para
  trocar de kit por grupo; cada voz tem uma cor de slider (0–11):
  BD 0, SD 1, LT/MT/HT 3, RS/HC 1, CH/OH/CC/RC 2.
- **Delay do kit:** tipo 0–3, sync de tempo, level, tempo (default 104),
  feedback (default 120), corte/amortecimento de agudos e graves, tap
  tempo; modo eco de fita (modo 0–6, graves/agudos 0–30, pans S/M/L,
  distorção de fita 0–8, wow/flutter); pitch shift (coarse 201–237,
  default 224; fine 1–201, default 101).
- **Reverb do kit:** tipo 0–6 (default 2), tempo (default 150), level
  (default 0), pré-delay 0–100 (default 20), corte de graves 0–17
  (default 2), corte de agudos 0–14 (default 11), densidade 0–10
  (default 10).
- **Multi-FX do kit:** tipo 0–20 (default 11), liga/desliga (default
  desligado). Cada tipo tem seus parâmetros (comp, drive, filtro,
  phaser, flanger etc.).
- **LFO do kit:** forma de onda 0–4, taxa (default 128), sync de tempo
  (default ligado).
- **Entrada externa:** ganho 0–161 (default 81), pan, envios de
  reverb/delay; sidechain com fonte 0–11, tipo 0–7 e profundidade.
- **Saídas:** cada voz e a entrada externa podem ir para uma de 10
  saídas (0–9) — mix principal + 11 sub-saídas, uma por voz
  (BD = sub 1 … RC = sub 11).
- **Referências de kit:** cada voz pode referenciar outro kit (KIT REF
  1–11); nos kits de fábrica só o OH referencia (REF 9 = 8).

## 3. Pattern e sequenciador

- **128 patterns × 8 variações (A–H) + 128 kits por banco; bancos
  ilimitados** (cada banco é um arquivo). Pattern e kit com nomes de até
  16 caracteres. Sem modo song/track — o arranjo fica para a DAW.
- **Tempo** 40,0–300,0 BPM (default 125,0). Cada pattern aponta para um
  kit (referência 1–128).
- **Passo com 3 estados:** apagado / fraco (WEAK, acende mais apagado)
  / forte. O fraco combina com flam e com sub-step. No banco, passo
  normal = valor 80, fraco = valor 50.
- **Accent total, só ele:** a linha do topo marca os passos acentuados;
  todas as vozes que tocam naquele passo recebem o accent, com a força
  do knob TOTAL ACCENT (0–255, default 0). **Não existe accent por voz
  no plugin** (o hardware tem, para 6 vozes).
- **Flam:** 9 tipos por pattern (FLAM SPACING 0–8, default 1):
  TYPE1 = 0 ms; TYPE2–9 = 20–48 ms em passos de 4 ms. O flam é por
  passo, em tempo absoluto (não escala com o BPM), e combina com weak.
- **Sub-step:** divide o passo em 2 (duplet), 3 (triplet) ou 4
  (quadruplet) repetições; pode ser diferente em cada passo; combina
  com weak.
- **LAST STEP por voz e por variação** (default 16): cada voz e cada
  variação pode ter seu próprio comprimento — permite polirritmia. Quando
  os comprimentos diferem, a voz marcada (contorno vermelho) segue os
  passos acentuados do TOTAL ACCENT; clicar noutra voz troca a marcada.
- **SCALE** comum 0–3 (default 2) + por voz 0–4; as listras verticais
  de fundo marcam os quartos.
- **Shuffle:** geral 0–255 (default 128) **multiplicado** pelo de cada
  voz (0–255, default 255); se o shuffle da voz é 0, não há shuffle
  nela mesmo com o geral alto. Há também shuffle do trigger.
- **MUTE/SOLO por voz** (solo tem prioridade).
- **Variação por voz independente:** cada voz pode estar tocando uma
  variação diferente; o indicador mostra qual variação cada voz toca.
  Trocar variação por nota MIDI é imediata (não espera a virada do
  compasso) e trava os botões A–H até parar.
- **Scatter:** tipo 0–9, profundidade 0–9, com padrão e profundidade
  por passo (16 passos) — embaralha o ritmo.
- **Auto Fill In:** liga/desliga, ciclo 0–5 (default 4), seleção 0–10
  (default 10), último passo dos fills 1 e 2.
- **Motion:** liga/desliga — grava automação de parâmetros por passo.
- **Probabilidade mestra** 1–201 (default 101).
- **Variação — edição:** copiar/colar/limpar/trocar variações; por
  instrumento: copiar/colar/limpar/inverter/tudo ligado.
- **Drag & drop** do pattern para a DAW como MIDI ou como áudio;
  Position Lock (segue o transporte da DAW); MIDI Learn por botão
  direito em qualquer knob; enviar/receber pattern do TR-8S.

## 4. Kits e patterns de fábrica (banco `1 Preset.bin`)

Banco com 128 kits (9 nomeados, 119 vazios) e 128 patterns (todos com
conteúdo, nomes genéricos `Preset 001`–`Preset 128`).

Base comum aos 9 kits: KIT LEVEL 108, reverb tipo 2 / tempo 150, delay
104 / feedback 120, MFX tipo 11 desligado, GAIN 81 em todas as vozes,
envios de reverb/delay 0, FX por voz tipo 0, ATTACK/SNAPPY/COLOR 128,
TOTAL TUNE 128.

| Kit | O que muda (TUNE/DECAY/LEVEL, escala 0–255) |
|---|---|
| 909 Basic Kit | Tudo 128/128; LEVEL BD 220, SD/LT/CH/OH/CC/RC 204, MT/HT/RS 180, HC 175; PAN BD 128, SD 98, LT 128, MT 98, HT 128, RS 158, HC 128, CH 128, OH 168, CC 168, RC 138 |
| 909 High Tuned | BD 180/173, SD 135, LT/MT/HT/RS 204, RC 135, LT DECAY 80 |
| 909 Low Tuned | BD 50, SD 80, LT 50, MT/HT/RS 70, RC 80; MT/HT/RS DECAY 180 |
| 909 Tight | BD 174/76, LT DECAY 73, MT/HT/RS DECAY 0, OH DECAY 45 LEVEL 230, CC DECAY 80 LEVEL 230 |
| 909 Long Decay | BD 100/220, SD 105, LT 101, MT/HT/RS DECAY 220, OH/CC DECAY 150, RC 105 |
| 909 Drive Kit 1–4 | BOOST 178→192→208→228 (BD/SD) com LEVEL caindo (BD 100→80→69→60; SD 80→65→40→30; OH/CC 80→65→35→25) |

Patterns de fábrica (variação A decodificada; tempos: 112 a 125,0 BPM,
10 a 128,0, 2 a 130,0, 1 a 90,0, 1 a 142,0, 1 a 175,0, 1 a 127,0):

- **Preset 001** (125,0 BPM, shuffle 190): BD 0/4/8/12, SD 4/12 (+ fracos
  11/15), CH em colcheias, OH 2/6/10/14 — o groove clássico quatro-no-chão.
- **Preset 002** (90,0 BPM, shuffle 163): BD 0/2/7/10/13, SD 4/12, CH
  0/1/4/5/8/9/12/13/14, OH 7/15.
- **Preset 003** (125,0 BPM, accent 50): LAST STEPs diferentes por voz
  (BD 3, SD 10, LT 12, MT 6, HT 9, RS 8, HC 7, CH 11, OH 11, CC 15,
  RC 15) — preset polirrítmico.

## 5. MIDI

- **Notas:** 24–31 variação A–H, 32 start, 33 stop, 35/36 BD, 37 RS,
  38/40 SD, 39 HC, 41/43 LT, 42/44 CH, 45/47 MT, 46 OH, 48/50 HT,
  49 CC, 51 RC — o mesmo mapa do hardware. Canal de pattern default 10;
  canal de kit default 1; 23 notas de instrumento atribuíveis (default
  desligadas).
- **CCs (mapa de 2018):** 7 VOLUME, 9 SHUFFLE, 20 BD TUNE, 21 BD ATTACK,
  23 BD DECAY, 24 BD LEVEL, 25 SD TUNE, 26 SD SNAPPY, 28 SD TONE,
  29 SD LEVEL, 46 LT TUNE, 47 LT DECAY, 48 LT LEVEL, 49 MT TUNE,
  50 MT DECAY, 51 MT LEVEL, 52 HT TUNE, 53 HT DECAY, 54 HT LEVEL,
  57 RS LEVEL, 60 CP LEVEL, 62 CH DECAY, 63 CH LEVEL, 71 TOTAL ACCENT,
  81 OH DECAY, 82 OH LEVEL, 83 CC TUNE, 85 CC LEVEL, 86 RC TUNE,
  88 RC LEVEL. **CC 22 e 27 não aparecem na tabela de 2018** — são os
  buracos do mapa compartilhado 808/909, onde fica o COMP (BD/SD).
  Confirmar na 1.1.3 rodando o plugin.
- **Sistema:** Device ID 0–15, Omni, USB MIDI Thru, Soft Thru, envio e
  recepção de Program Change, Bank Select, Edit Data, Nudge, Shuffle e
  FA/FC.

## 6. O que o nosso código tem / não tem (resumo)

Bate: painel clássico (mesmos knobs), accent total com ganhos 0,8/2,0/
1,5, passo de 3 estados, choke CH→OH (0,996), mapa de notas 35–51,
retrigger = restart.

Falta ou diverge (em ordem): flam calibrado em ms (nosso knob 0–127 dá
0–~57 ms lineares, 0,446 ms por unidade — os tipos do plugin são
0, 20, 24, 28, 32, 36, 40, 44, 48 ms → knob 0, 45, 54, 63, 72, 81, 90,
99, 108); LAST STEP por voz/variação; shuffle por voz; sub-step;
COMP/BOOST + GAIN/PAN por voz; verificar se o accent alonga o decay
(hoje o nosso só multiplica o ganho).

Extras do plugin que são funções novas (não correções): Scatter, Motion,
delay/reverb/MFX por kit, LFO por voz, sidechain, entrada externa,
multi-out por voz, probabilidade, TOTAL TUNE, timbres FM/ACB/PCM.

## 7. O que só confirma rodando o plugin no Windows

Choke CH→OH existe? Accent alonga o decay? O que o BOOST faz de fato
e o que é o FX Type 0? A DAW expõe quais parâmetros (nomes/faixas)?
CC 22/27 controlam o COMP na 1.1.3? SD TONE (CC 28) ainda existe?
Nomes dos 17 FX por voz e dos 21 MFX do kit. Curvas reais (decay em ms,
accent em dB, TUNE em cents). Como soam os timbres FM/ACB.

## Relacionadas

- `manuais-roland` — manuais Roland.
- `reborn-timbres` — timbres 909.
- `reborn-samples` — samples/mods.
