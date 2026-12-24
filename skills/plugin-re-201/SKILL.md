---
name: plugin-re-201
description: "Referência interna para trazer o som do eco de fita para o rack de efeitos do Reborn. Tudo aqui foi levantado do código interno do plugin (nomes de classe do DSP, Script UI, tabelas de texto e o banco de presets) e reescrito com as nossas palavras — sem citação de manual e sem código copiado. O…"
---

# Plugin RE-201 — eco de fita + reverb de mola (Roland Cloud) — Reborn 338

Referência interna para trazer o som do eco de fita para o rack de efeitos do
Reborn. Tudo aqui foi levantado do código interno do plugin (nomes de classe
do DSP, Script UI, tabelas de texto e o banco de presets) e reescrito com as
nossas palavras — sem citação de manual e sem código copiado. O material
original é privado e fica só em `~/workspace/tools/roland-vst3/RE-201/`
(nunca no repo, nunca no backup). Análise completa em
`~/workspace/research_notes/plugins-roland/re-201/analise.md`; skin ramificada
em `SKIN.md` ao lado.

## Quando usar

- Para desenhar ou melhorar o Delay do Reborn (`crates/orb-engine/src/delay.rs`,
  `rack.rs`): modos multi-tap, filtro na realimentação, instabilidade de fita,
  sync por nota, reverb de mola.
- Para criar presets de eco no Reborn inspirados nos 59 do plugin (§6).
- Para desenhar a UI de um módulo de eco no `orb-ui-art` — ver `SKIN.md`.

## 0. O que é

Um efeito, não um instrumento: emula um eco de fita com três cabeçotes de
leitura mais um reverb de mola, com um pré de entrada que faz parte do som.
Serve tanto como insert (seco misturado na saída) quanto como retorno de send
(só o molhado). Quatro blocos de DSP em cadeia: entrada → eco → saída → mola.

## 1. Cadeia de sinal

1. **Entrada** — três entradas com ganho próprio: microfone (ganho alto),
   PA (para uso em retorno) e instrumento (ganho normal). Um seletor escolhe
   qual entra; uma chave liga/desliga o eco só na entrada de instrumento.
2. **Eco** — o sinal é gravado na fita (o VU mostra esse nível) e lido por
   até três cabeçotes a distâncias diferentes. A taxa é a velocidade da fita.
3. **Saída** — mistura seco + eco, com ganho de saída em três degraus
   (baixo/médio/alto) e uma chave que cancela eco e reverb, deixando só o seco.
4. **Mola** — reverb de mola em paralelo, com volume próprio; entra junto nos
   modos que o incluem.

O diagrama de fluxo que o plugin desenha muda conforme a pista é mono ou
estéreo, a entrada escolhida, o modo e o cancelamento de eco.

## 2. Parâmetros — painel principal (o aparelho original)

Todos os valores de áudio vão de 0 a 255 (centro 128, salvo indicação).
Defaults entre parênteses.

| Parâmetro | Faixa | Default | O que faz |
|---|---|---|---|
| Power | 0–1 | 1 | Liga/desliga; reproduz o comportamento da chave original |
| Mic Volume | 0–255 | 0 | Nível de gravação da entrada de microfone |
| PA Volume | 0–255 | 0 | Nível de gravação da entrada de PA |
| Instrument Volume | 0–255 | 0 | Nível de gravação da entrada de instrumento |
| Input Select | 0–2 | 0 | Mic / PA / Instrumento |
| Instrument (ECHO/NORMAL) | 0–1 | 0 | Liga/desliga o eco na entrada de instrumento |
| Output Gain (H/M/L) | 0–2 | 0 | Ganho de saída; M é o padrão |
| Echo Cancel | 0–1 | 0 | Cancela eco e reverb; só o seco passa; o VU apaga |
| Mode Selector | 0–11 | 0 | 12 modos de cabeçote + reverb (§3) |
| Repeat Rate | 0–255 | 128 | Velocidade da fita = intervalo entre ecos; centro é o normal |
| Intensity | 0–255 | 128 | Nº de repetições (realimentação) |
| Echo Volume | 0–255 | 75 | Volume do eco contra o seco; não mexe no seco |
| Bass | 0–255 | 128 | Graves só do eco, nunca do seco |
| Treble | 0–255 | 128 | Agudos só do eco, nunca do seco |
| Reverb Volume | 0–255 | 75 | Profundidade da mola (só nos modos que têm reverb) |

Medidores: VU do sinal que entra no cabeçote de gravação (faixa útil entre
−3 e 0) e lâmpada de pico que acende com sinal forte e pisca sem parar em
sobrecarga. Ajustar os três volumes de entrada para o VU ficar na faixa sem
a lâmpada piscar direto — é assim que se acerta o ponto entre ruído e
distorção do pré.

## 3. Os 12 modos (o coração do som)

Três cabeçotes a 0.5 / 1.0 / 1.5 do tempo base. O modo escolhe quais soam e
se a mola entra junto. Contagem: 4 só-eco, 7 eco-com-reverb, 1 só-reverb.

| # | Sem sync (cabeçotes) | Com sync (multiplicadores) |
|---|---|---|
| 0 | Cabeçote 1 | x0.5 |
| 1 | Cabeçote 2 | x1.0 |
| 2 | Cabeçote 3 | x1.5 |
| 3 | Cabeçotes 2 + 3 | x1.0 + x1.5 |
| 4 | Cabeçote 1 + reverb | x0.5 + reverb |
| 5 | Cabeçote 2 + reverb | x1.0 + reverb |
| 6 | Cabeçote 3 + reverb | x1.5 + reverb |
| 7 | Cabeçotes 1 + 2 + reverb | x0.5 + x1.0 + reverb |
| 8 | Cabeçotes 2 + 3 + reverb | x1.0 + x1.5 + reverb |
| 9 | Cabeçotes 1 + 3 + reverb | x0.5 + x1.5 + reverb |
| 10 | Cabeçotes 1 + 2 + 3 + reverb | x0.5 + x1.0 + x1.5 + reverb |
| 11 | Só reverb | Só reverb |

O modo mais usado nos presets de fábrica é o 2 (só o terceiro cabeçote);
o só-reverb aparece em 6 dos 59.

## 4. Parâmetros — painel expandido (só no plugin)

| Parâmetro | Faixa | Default | O que faz |
|---|---|---|---|
| Tempo Sync | 0–1 | 0 | Trava taxa de repetição e taxa do LFO no tempo do host |
| Rate Range | 0–2 | 1 | Slow / Normal / Fast — desloca a grade de tempo (§5) |
| Stereo Mode | 0–1 | 0 | Single (como o original) / Dual (L e R independentes) |
| Condition | 0–255 | 128 | Idade do aparelho: para um lado mais degradado/quente/impreciso, para o outro mais ideal e limpo |
| W/F (wow/flutter) | 0–255 | 128 | Instabilidade da rotação do motor; positivo acentua, negativo suaviza |
| Motor Torque | 0–255 | 128 | Resposta do motor ao girar a taxa: positivo mais lento, negativo mais rápido; no mínimo desliga (muda na hora) |
| Low Cut | 0–255 | 128 | Corte de graves na saída dos cabeçotes; positivo corta mais |
| High Cut | 0–255 | 128 | Corte de agudos na saída dos cabeçotes; positivo corta mais |
| LFO Waveform | 0–5 | 0 | SINE, TRIANGLE, SAWTOOTH, SAWTOOTH (INV), SAMPLE & HOLD, RANDOM |
| LFO Rate | 0–255 | 0 | Taxa da modulação da velocidade da fita (com sync vira nota) |
| LFO Depth | 0–255 | 0 | Profundidade da modulação; no mínimo o LFO desliga |
| Master | 0–255 | 128 | Volume geral |

Os controles de tom (graves, agudos, cortes, condition, wow/flutter,
torque) são bipolares em torno do centro 128: o valor de display é
`valor − 128` (ex.: torque mostra OFF / −127…+127). O LFO tem LED próprio
que pisca no ritmo.

## 5. Sync por nota

Com sync ligado, a taxa de repetição (e a taxa do LFO) deixa de ser contínua
e passa a seguir uma grade de notas do host, de 2/1 até 1/128, com variantes
pontuadas (D) e tercinas (T). Três faixas:

- **Slow**: 2/1 → 1/8
- **Normal**: 1/1 → 1/16
- **Fast**: 1/2 → 1/32

Cada faixa é a mesma grade deslocada uma oitava de tempo. O modo com sync
mostra multiplicadores (x0.5 / x1.0 / x1.5) em vez de cabeçotes.

## 6. Presets de fábrica (59, decodificados do banco)

Formato: cabeçalho com assinatura e contador (59) + 1024 bytes por patch
(nome em 16 caracteres + 128 valores, na ordem do §2/§4). Famílias:

- **Base** (5): Default Setting, RE-201 ECHO, RE-201 ECHO+REV, RE-201 REVERB,
  RE-201 PREAMP.
- **PA: (só molhado, para retorno)** (10): PA:ECHO (Wet), PA:ECHO+REV(Wet),
  PA:REVERB (Wet), PA:Dub Plate/16D, PA:UK Mod Echo, PA:Self Lp Echo,
  PA:Snare Fun /8D, PA:DrRefractor/8, PA:MelodicEcho/4, PA:MaximumReverb.
- **Bateria/ritmo** (11): Snare Fun /8D, Percussion /8, Drm Refractor /8,
  Bts Dissector/16, Drum Echo /16D, Cloud Cover /8T, Rhythm Echo /16,
  Hi Hat Dance /32, Stereo Run /16D, Amb LoFi Echo/8D, Loop Berserker/4.
- **Melódicos** (13): Melodic Echo /4, Cinematic Amb /4, Synth Bass /4,
  Dirty Synth Bass, Guitar Solo Echo, OD Guitar Delay, Amb Guitar World,
  Magnetic Lead, EP Wash Out, Crystalized Keys, Slap Back, Plucker,
  Cosmic Strings.
- **Voz/pad/ambiente** (13): Pad Zone, LoFi Space Flute, Vocal Madness,
  Choir Space, Junkyard Crushr, Direct Dimension, Space Jet, Mod Ghost,
  Fast Echo Reverb, Warm Echo Reverb, OD Vocal Reverb, Self Loop Reverb,
  Maximum Reverb.
- **Efeitos extremos** (7): Dub Plate /16D, UK Mod Echo, Mid Short,
  Self Loop Echo, Fade Echo, FX Generater, FX CrazyFeedback.

Receitas que os números revelam (valores 0–255):

- **Eco de fita clássico**: modo 2, taxa no centro, intensidade ~160,
  eco 75, reverb 90, todo o resto no centro.
- **Dub sincronizado**: sync ligado, modo 2, taxa alta (~244), intensidade
  ~221, eco ~239, condition baixa (~68, aparelho novo), wow/flutter baixo.
- **Modulação pesada** (`UK Mod Echo`): condition 154, wow/flutter 206,
  torque 178, LFO no máximo, faixa Fast, graves cortados (40), agudos no
  máximo (255).
- **Só reverb pesado** (`Maximum Reverb`): modo 11, condition/wow/torque no
  máximo (255), graves e agudos no máximo, reverb 217, estéreo Dual.
- **Auto-oscilação** (`FX CrazyFeedback`): modo 4, intensidade 254, eco
  baixo (65), wow/flutter e torque em 192, LFO com profundidade 220.
- **Slapback**: taxa baixa (~82), intensidade zerada (uma repetição só),
  eco ~69.
- Reverb tem dois patamares dominantes: 90 (um toque de mola, 20 patches)
  e 217 (reverb pesado, 8 patches). Intensidade típica fica entre 150 e 221.

## 7. O que o Reborn já tem e o que falta

Hoje (`crates/orb-engine/src/delay.rs`, `rack.rs`, `dist.rs`, `comp.rs`,
`docs/standard_midi_mapping.md`):

- Delay de **um tap só**, send, 5 controles: enable, passos 1–32, modo
  tercina/semicolcheia, feedback, pan. Defaults `[1, 3, 1, 80, 64, 0]`.
  Feedback com escala 1/127 e suavização; comprimento limitado a 0x1FFFF
  amostras; MIDI CC 100–103 (passos, tercina, pan, feedback) e CC 75
  (enable); send por instrumento nos CC 11–22.
- Dist (enable/amount/shape) e Comp (enable/amount/threshold + medidores)
  como inserts por instrumento; Delay como send.

Falta, em ordem de impacto para o som:

1. **Multi-tap**: 3 cabeçotes (0.5 / 1.0 / 1.5) com os 12 modos — é o que
   dá o ritmo ao eco.
2. **Filtro na realimentação**: graves/agudos + cortes nos cabeçotes, para
   o eco escurecer a cada repetição em vez de repetir limpo.
3. **Instabilidade**: wow/flutter + LFO de velocidade (6 formas) + slew
   do motor ao mudar a taxa.
4. **Mola**: reverb de mola no mesmo módulo (ou um send de mola no rack) —
   metade dos modos depende dele.
5. **Sync por nota** com pontuadas/tercinas + faixa Slow/Normal/Fast — hoje
   só temos passos.
6. **Pré com ganho por entrada + VU de gravação** — a saturação da entrada
   faz parte do som.
7. **Condition como macro** — um knob que empurra degradação, instabilidade
   e tom juntos.

## 8. Cabeçalho e extras (para a UI)

- Nome do patch, anterior/próximo, menu, desfazer/refazer, **A/B** (dois
  ajustes completos com cópia entre eles), medidores de entrada/saída,
  bypass.
- Menu: aparência Pristine (limpa) / Aged (desgastada), salvar como padrão,
  mapeamento MIDI CC, limpar mapeamento, ajuda, sobre, autenticação.
- Janela com zoom 12–200% (padrão 37); painel principal 2342×1253 px;
  com o expandido, 2342×1973 px.
- Fontes da UI: Roboto Regular/Bold (pasta Fonts do material).

## 9. O que só dá para confirmar rodando no Windows do dono

- A taxa em milissegundos por valor de repeatRate e as frequências dos
  cortes de graves/agudos.
- O quanto o wow/flutter e o LFO desafinam (em cents ou ms) e o tempo do
  slew do motor.
- A curva de saturação do pré e o decaimento da mola.
- Os limites exatos da grade de sync (qual valor vira cada nota).
- A ordem dos parâmetros VST3 exposta ao host (automação) e o mapa MIDI CC
  de fábrica.
- Como soa cada um dos 59 presets — os números acima descrevem os ajustes,
  não o som.

## Relacionadas

- `manuais-roland` — manuais Roland.
- `reborn-design-audio` — rack de FX.
- `reborn-masterizacao` — master/FX.
