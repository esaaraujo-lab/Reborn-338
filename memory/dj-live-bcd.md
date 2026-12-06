# Modo DJ LIVE — mapas MIDI dos controladores BCD (BCD3000 + BCD2000)

Fontes: manual oficial do BCD2000 v1.0 (junho de 2005, via manualzilla) e manual
oficial do BCD3000 (via manua.ls, pp. 13–14). O PDF do BCD3000 no iFixit não
baixou (devolveu a landing page do site, não o manual) — os valores abaixo vêm
do manua.ls e batem com o BCD2000 onde os modelos compartilham o mapa.

Controlador do Elton: **BCD3000** (principal). **BCD2000 também suportada**
(na lista de controladores do modo DJ). Os dois modelos compartilham quase todo
o mapa; as diferenças estão marcadas.

## Canal MIDI

Os dois modelos enviam no canal 1 por padrão. O modo DJ escuta no **canal de
mapeamento** do app (Options > MIDI, padrão 16, o mesmo canal do MIDI Learn e
do Standard Mapping): antes de usar, pôr o BCD no canal de mapeamento. Trocar o
canal do BCD é ajuste único no aparelho.

## O que é igual nos dois modelos

| Controle | Deck A | Deck B | Tipo |
|---|---|---|---|
| Rotary LOW / MID / HIGH | CC 3, 4, 5 | CC 7, 8, 9 | CC absoluto 0..127 |
| Rotary GAIN | CC 6 | CC 10 | CC absoluto 0..127 |
| FX Data 1–4 | CC 13, 14, 15, 16 | — | CC absoluto 0..127 |
| PHONES / PFL MIX | CC 17 | — | CC absoluto 0..127 |
| Jog wheel | CC 19 | CC 18 | CC relativo: 63 = −1, 65 = +1 |
| Fader PITCH | CC 11 | CC 12 | CC absoluto 0..127 |
| Fader VOLUME | CC 0 | CC 2 | CC absoluto 0..127 |
| CROSSFADER | CC 1 | — | CC absoluto 0..127 |
| SEARCH < / > | nota 0, 1 | nota 6, 7 | nota (press = note-on) |
| BEND − / + | nota 2, 3 | nota 8, 9 | nota |
| SET CUE (3000) / BACK TO TOP (2000) | nota 4 | nota 10 | nota |
| RELOOP (3000) / LOOP OUT (2000) | nota 5 | nota 11 | nota |
| LOW / MID / HIGH CUT (2000) / KILL (3000) | nota 12, 13, 14 | nota 20, 21, 22 | nota |
| SET LOOP (3000) / LOOP IN/END (2000) | nota 15 | nota 23 | nota |
| SYNC | nota 16 | nota 24 | nota |
| SCRATCH | nota 17 | nota 25 | nota |
| Data request | CC 100, canal 1 | — | CC (pede o estado ao app) |

Aceleração do jog: CC 99, canal 1 — 0..63 desliga, 64..127 liga (padrão
ligado). Com a aceleração ligada, girar rápido manda passos maiores.

Seleção da entrada analógica: Program Change, canal 1 — PC 0 = PHONO A,
PC 1 = MIC. (Não é controle DJ; registrado para não confundir com nota.)

## O que muda: PLAY / CUE trocados

O BCD2000 e o BCD3000 trocam as notas de PLAY e CUE entre si. O mapa certo é
por modelo — errar aqui inverte os botões:

| Botão | BCD2000 (nota) | BCD3000 (nota) | LED (CC) — igual nos dois |
|---|---|---|---|
| Deck A CUE | 18 | 19 | CC 17 (A) |
| Deck A PLAY | 19 | 18 | CC 18 (A) |
| Deck B CUE | 26 | 27 | CC 9 (B) |
| Deck B PLAY | 27 | 26 | CC 10 (B) |

LEDs: o app devolve o estado por CC no mesmo número do LED — valor 0..63
apaga, 64..127 acende. (Os LEDs de PLAY/CUE usam os CCs 18 (PLAY) e 17 (CUE)
no deck A e 10 (PLAY) e 9 (CUE) no deck B; as notas de PLAY/CUE usam os
mesmos números, trocados por modelo — não confundir nota com CC.)

> **Correção (06/12/2026, deep dive BCD3000):** a versão anterior desta
> tabela trazia os CCs de LED de PLAY e CUE trocados (CUE 18 / PLAY 17 no
> deck A). O manual, tabela 6.5, diz PLAY 18 e CUE 17 (deck A), PLAY 10 e
> CUE 9 (deck B) — e o mapeamento oficial do Mixxx confirma (saídas `play`
> → CC 18/10, `cue_default` → CC 17/9). Ver `research_notes/bcd3000/manual.md`.

## Botões só de um modelo

| Botão | BCD2000 (nota) | BCD3000 (nota) |
|---|---|---|
| TALKOVER | 29 | — |
| ON AIR | 30 | — |
| FX A–D | 31, 32, 33, 34 | — |
| INPUT A / INPUT B | 35 / 36 | — |
| PHONES SPLIT | 28 | — |
| EXT IN A / EXT IN B | — | 29 / 30 |
| FX ON | — | 31 |
| FX ▼ / FX ▲ | — | 32 / 33 |
| ACTION / TAP | — | 34 |
| CUE SELECT A / CUE SELECT B | — | 35 / 36 |
| KEY | — | 28 |

## Comportamento dos botões

- Nota-on ao apertar, nota-off ao soltar.
- Modo B-DJ: momentâneo (só vale enquanto segurado). Modo ADVANCED: trava
  (apertar liga, apertar de novo desliga). O modo DJ do Reborn trata PLAY,
  CUE e SYNC no aperto (note-on, valor > 0); o modo do aparelho não muda o
  mapa, só o que o botão sustenta.

## Mapeamento para os controles do DJ (`DjControl`, frente `dj-live`)

| BCD | Controle DJ |
|---|---|
| Fader PITCH (CC 11/12) | `Pitch(A/B)` — 0..127 → −8%..+8% |
| Fader VOLUME (CC 0/2) | `Gain(A/B)` |
| CROSSFADER (CC 1) | `Xfade` |
| Jog wheel (CC 19/18, relativo) | `Jog(A/B)` — nudge fino |
| BEND −/+ (notas 2,3 / 8,9) | `NudgeBack` / `NudgeFwd(A/B)` |
| PLAY (nota, por modelo) | `Play(A/B)` |
| CUE (nota, por modelo) | `Cue(A/B)` |
| SYNC (nota 16/24) | `Sync(A/B)` |
| SEARCH < / > (notas 0,1 / 6,7) | `LoadPrev` / `LoadNext(A/B)` — anterior/próxima da coleção |
| Rotary LOW/MID/HIGH (CC 3,4,5 / 7,8,9) | EQ por deck — **P4** (o DSP da EQ por deck ainda não existe; ver `dj-live-integracao.md`) |
| Rotary GAIN (CC 6/10) | `Gain(A/B)` — mesmo que o fader VOLUME; o último a mexer vale |
| SET CUE / RELOOP / SET LOOP / CUT-KILL / SCRATCH | Sem função na v1 (loop por deck, scratch e kill são futuro, spec §8) |
| FX Data 1–4 (CC 13–16), PHONES MIX (CC 17) | Sem função na v1 (FX por deck e cue por segunda saída são futuro) |

Os mapas padrão dos dois modelos vivem em `crates/orb-ui/src/dj.rs`
(`bcd3000_map`, `bcd2000_map`): notas → `DjControl` (botões) e CCs →
`LearnedTarget::Dj` (Learn genérico). O usuário escolhe o modelo em Options >
DJ; o Learn genérico continua valendo por cima do mapa padrão (um CC
reaprendido substitui o padrão).


---

## Deep dive BCD3000 (06/12/2026) — mapa completo para o Reborn

Fontes: manual oficial, cap. 6 (`research_notes/bcd3000/manual.md` — tabelas
6.1–6.8) + mapeamento oficial do Mixxx (`mixxxdj/mixxx`,
`res/controllers/Behringer BCD3000.midi.xml` — todos os 20 CCs, as 37 notas e
os LEDs conferem com o manual) + `docs/standard_midi_mapping.md` (CCs e notas
do ReBirth original) + skills `plugin-tr-808` / `plugin-tr-909` (parâmetros por
voz) + `memory/sampler-909-plano.md` (knobs LEVEL/TUNE/DECAY por lane do
sampler).

**Estado da implementação:** `crates/orb-ui/src/dj.rs` hoje só tem os mapas
de ENTRADA (`bcd_note_map`, `bcd_cc_defaults` — 14 notas e 7 CCs). A saída de
LED, o banco do instrumento em foco e o modo live ainda não existem no código
— este documento é a especificação para implementá-los (P3/P4). Nada aqui
inventa valor MIDI: todo CC/nota vem do manual.

Contagem: **20 CCs** (0–19) + **37 botões** (notas 0–36) + **25 LEDs** (CCs
1–25) + CC 99 (aceleração do jog), CC 100 (data request) e PC 0/1 (entrada
analógica).

### Controles contínuos (20 CCs) — modo DJ x modo live

| CC | Controle | Modo DJ (v1) | Modo live (rack) |
|---|---|---|---|
| 0 | VOLUME fader A | Gain deck A | Nível MIX 303-1 |
| 1 | CROSSFADER | Crossfader A<>B | Balanço 303-1 ↔ 303-2 (ver D-BCD-2) |
| 2 | VOLUME fader B | Gain deck B | Nível MIX 303-2 |
| 3 | Rotary LOW A | EQ LOW deck A (P4 — DSP da EQ ainda não existe) | 303-1 Tune |
| 4 | Rotary MID A | EQ MID deck A (P4) | 303-1 Accent |
| 5 | Rotary HIGH A | EQ HIGH deck A (P4) | 303-1 Waveform (<64 serra, ≥64 quadrada) |
| 6 | Rotary GAIN A | Gain deck A (mesmo que VOLUME; o último a mexer vale) | 303-1 Level (canal MIX) |
| 7 | Rotary LOW B | EQ LOW deck B (P4) | 303-2 Tune |
| 8 | Rotary MID B | EQ MID deck B (P4) | 303-2 Accent |
| 9 | Rotary HIGH B | EQ HIGH deck B (P4) | 303-2 Waveform |
| 10 | Rotary GAIN B | Gain deck B | 303-2 Level |
| 11 | PITCH fader A | Pitch deck A (−8%..+8%) | BPM da música |
| 12 | PITCH fader B | Pitch deck B (−8%..+8%) | Shuffle |
| 13 | FX Data 1 | FX do deck (futuro) | Banco do instrumento em foco — parâmetro 1 |
| 14 | FX Data 2 | FX do deck (futuro) | Banco do foco — parâmetro 2 |
| 15 | FX Data 3 | FX do deck (futuro) | Banco do foco — parâmetro 3 |
| 16 | FX Data 4 | FX do deck (futuro) | Banco do foco — parâmetro 4 |
| 17 | PHONES MIX | Cue mix / PFL (P4 — segunda saída) | Sem função na v1 |
| 18 | Jog wheel B (relativo: 63 = −1, 65 = +1) | Jog deck B (nudge/scratch) | Seletor do foco / posição (ver navegação) |
| 19 | Jog wheel A (relativo) | Jog deck A (nudge/scratch) | Seletor do foco (ver navegação) |

No modo live os rotativos dos decks ficam fixos nas duas 303 (A = 303-1,
B = 303-2); só o banco FX Data 1–4 segue o foco. No modo DJ os rotativos
são do deck e o banco FX Data segue o foco do deck selecionado.

### Banco do instrumento em foco (FX Data 1–4, CC 13–16)

| Foco | Data 1 | Data 2 | Data 3 | Data 4 |
|---|---|---|---|---|
| 303-1 / 303-2 | Cutoff | Resonance | Env Mod | Decay |
| 808 (voz selecionada) | Level | Tune | Decay | Extra: BD Attack, SD Snappy, tons = Tone; demais vozes = reservado |
| 909 (voz selecionada) | Level | Tune | Decay | Extra: BD Attack, SD Snappy, SD Tone; demais vozes = reservado |
| Sampler (lane selecionada) | Level | Tune | Decay | Reservado (o sampler só tem LEVEL/TUNE/DECAY por lane) |

Tune/Accent/Waveform/Level da 303 ficam nos rotativos do deck correspondente
no modo live (tabela acima); no modo DJ são Learn (sem knob fixo na v1).

### Botões (37 notas) — modo DJ x modo live

Sem LED: SEARCH, BEND, SET CUE, SET LOOP (o manual não prevê LED para eles).

| Nota | Botão | Modo DJ (v1) | Modo live (rack) | LED (CC) |
|---|---|---|---|---|
| 0 | SEARCH << A | LoadPrev deck A | Pattern anterior do foco | — |
| 1 | SEARCH >> A | LoadNext deck A | Pattern seguinte do foco | — |
| 2 | BEND − A | NudgeBack deck A | Nudge para trás | — |
| 3 | BEND + A | NudgeFwd deck A | Nudge para frente | — |
| 4 | SET CUE A | Define o cue point do deck A | Liga/desliga o pattern do foco | — |
| 5 | RELOOP A | Reloop/exit (futuro, loop por deck, spec §8) | Retrigger do pattern do foco a partir do passo 1 | 21 |
| 12 | LOW CUT/KILL A | EQ kill LOW A (P4) | Liga/desliga canal MIX 303-1 | 24 |
| 13 | MID CUT/KILL A | EQ kill MID A (P4) | Liga/desliga canal MIX 303-2 | 23 |
| 14 | HIGH CUT/KILL A | EQ kill HIGH A (P4) | Liga/desliga canal MIX 808 | 22 |
| 15 | SET LOOP A | Loop in/out deck A (futuro §8) | Troca o banco de patterns A–D do foco | — |
| 16 | SYNC A | Sync deck A | Ressincroniza os patterns no próximo compasso | 20 |
| 17 | SCRATCH A | Scratch do jog A | Scratch do jog A (o jog passa a rolar a posição) | 19 |
| 18 | PLAY A | Play deck A | Transport Play | 18 |
| 19 | CUE A | Cue deck A | Transport Stop (volta ao início do loop / 0) | 17 |
| 6 | SEARCH << B | LoadPrev deck B | Pattern −8 do foco (salto) | — |
| 7 | SEARCH >> B | LoadNext deck B | Pattern +8 do foco (salto) | — |
| 8 | BEND − B | NudgeBack deck B | Nudge para trás | — |
| 9 | BEND + B | NudgeFwd deck B | Nudge para frente | — |
| 10 | SET CUE B | Define o cue point do deck B | Liga/desliga o pattern do foco | — |
| 11 | RELOOP B | Reloop/exit B (futuro §8) | Retrigger de TODOS os patterns a partir do passo 1 | 13 |
| 20 | LOW KILL B | EQ kill LOW B (P4) | Liga/desliga canal MIX 909 | 16 |
| 21 | MID KILL B | EQ kill MID B (P4) | Liga/desliga canal MIX sampler | 15 |
| 22 | HIGH KILL B | EQ kill HIGH B (P4) | Liga/desliga o PCF | 14 |
| 23 | SET LOOP B | Loop in/out deck B (futuro §8) | Liga/desliga o loop da música | — |
| 24 | SYNC B | Sync deck B | Alterna modo song ↔ pattern | 12 |
| 25 | SCRATCH B | Scratch do jog B | Scratch do jog B | 11 |
| 26 | PLAY B | Play deck B | Record (liga/desliga gravação, só em song mode) | 10 |
| 27 | CUE B | Cue deck B | Solo do instrumento em foco (liga/desliga) | 9 |
| 28 | KEY | Key lock A+B (futuro — sem time-stretch no Reborn) | Alterna o modo do teclado: Program Synth ↔ Select Patterns (standard mapping, notas 64/95/96) | 25 |
| 29 | EXT IN A | Seleção de entrada analógica (PC 0/1 — não é função DJ) | Sem função no Reborn | 8 |
| 30 | EXT IN B | Seleção de entrada analógica | Sem função no Reborn | 7 |
| 31 | FX ON | FX do deck (futuro) | Bypass do FX dedicado do foco (quando o rack existir; até lá, sem função) | 6 |
| 32 | FX ▼ | Preset de FX anterior (futuro) | Instrumento anterior | 5 |
| 33 | FX ▲ | Preset de FX seguinte (futuro) | Instrumento seguinte | 4 |
| 34 | ACTION / TAP | TAP tempo | TAP tempo | 3 |
| 35 | CUE SELECT A | PFL deck A (fone) | Foco pula para 303-1 | 2 |
| 36 | CUE SELECT B | PFL deck B (fone) | Foco pula para o sampler | 1 |

### LEDs — feedback completo (25 CCs)

Regra do manual (6.3): o app envia CC com valor 0–63 = apagado,
64–127 = aceso. LEDs de KILL: aceso = cortado/mudo (convenção do botão:
o LED mostra o estado do corte).

| CC | LED | Modo DJ: acende quando | Modo live: acende quando |
|---|---|---|---|
| 1 | CUE SELECT B | Deck B no fone (PFL) | Apagado |
| 2 | CUE SELECT A | Deck A no fone (PFL) | Apagado |
| 3 | ACTION | Pisca a cada TAP | Pisca a cada TAP |
| 4 | FX ▲ | Apagado (preset FX futuro) | Foco = 808 |
| 5 | FX ▼ | Apagado | Foco = 303-2 |
| 6 | FX ON | FX do deck ligado (futuro) | Foco = 303-1 |
| 7 | EXT IN B | Entrada B selecionada | Entrada B selecionada |
| 8 | EXT IN A | Entrada A selecionada | Entrada A selecionada |
| 9 | CUE B | Deck B em cue | Solo do foco ligado |
| 10 | PLAY B | Deck B tocando | Gravando |
| 11 | SCRATCH B | Scratch B ativo | Scratch B ativo |
| 12 | SYNC B | Deck B sincronizado | Modo song (aceso) / pattern (apagado) |
| 13 | RELOOP B | Loop B ativo (futuro) | Pisca ao disparar o retrigger geral |
| 14 | HIGH KILL B | Kill HIGH B (P4) | PCF desligado |
| 15 | MID KILL B | Kill MID B (P4) | Sampler mudo |
| 16 | LOW KILL B | Kill LOW B (P4) | 909 muda |
| 17 | CUE A | Deck A em cue | Transporte parado |
| 18 | PLAY A | Deck A tocando | Tocando |
| 19 | SCRATCH A | Scratch A ativo | Scratch A ativo |
| 20 | SYNC A | Deck A sincronizado | Pisca ao disparar a ressincronização |
| 21 | RELOOP A | Loop A ativo (futuro) | Pisca ao disparar o retrigger |
| 22 | HIGH KILL A | Kill HIGH A (P4) | 808 muda |
| 23 | MID KILL A | Kill MID A (P4) | 303-2 muda |
| 24 | LOW KILL A | Kill LOW A (P4) | 303-1 muda |
| 25 | KEY | Key lock ligado (futuro) | Modo Program Synth (aceso) / Select Patterns (apagado) |

### Troca de instrumento pela controladora (foco)

O foco é o instrumento que o banco FX Data 1–4 (CC 13–16) controla. Ordem do
foco: **303-1 → 303-2 → 808 → 909 → sampler**. Um foco por vez.

- **Navegar:** FX ▲ (nota 33) = próximo instrumento; FX ▼ (nota 32) =
  anterior; ACTION (nota 34) = volta para 303-1; CUE SELECT A/B (notas
  35/36) = no modo DJ escolhem o deck cujo rack o banco controla (o LED
  CC 2/1 mostra o deck); no modo live pulam o foco para 303-1 / sampler.
- **Ver o foco — faixa de 5 LEDs:** FX ON (CC 6) = 303-1, FX ▼ (CC 5) =
  303-2, FX ▲ (CC 4) = 808, ACTION (CC 3) = 909, KEY (CC 25) = sampler. Só
  um aceso por vez. A tela do app também destaca o instrumento em foco (no
  deck selecionado, no modo DJ; no rack, no modo live) e mostra o nome da
  voz/lane selecionada.
- **O que o foco controla:** o banco FX Data 1–4 (tabela acima) + os
  botões SEARCH (pattern do foco), SET CUE (pattern on/off do foco),
  SET LOOP A (banco de patterns do foco), RELOOP A (retrigger do foco) e
  CUE B no live (solo do foco).
- **Seletor por jog (modo live):** jog A (CC 19) = seletor do foco —
  303: pattern 1–32; 808/909: voz; sampler: lane. Jog B (CC 18) = posição
  da música, em compassos. No modo DJ os jogs são scratch/nudge e a
  voz/lane é escolhida na tela (toque) — ver D-BCD-1.
- **Modo DJ x modo live:** o foco existe nos dois; no modo DJ ele é por
  deck (o banco controla o rack do deck selecionado) e no modo live é
  global (um rack só). A troca de instrumento usa os mesmos botões nos
  dois modos — o que muda é só o alvo (deck selecionado vs rack único).

### Comandos especiais do aparelho (canal 1, fora do mapa de notas/CCs)

- **CC 100** (enviar): Data Request — o aparelho devolve o estado atual de
  todos os knobs e faders (não das wheels nem dos botões). O app deve
  enviar ao conectar, para sincronizar os controles com a posição real.
- **CC 99**: aceleração das wheels — 0–63 desliga, 64–127 liga (padrão
  ligado). Com o SCRATCH ativado a aceleração desliga sozinha.
- **Program Change 0/1**: entrada analógica A — PC 0 = PHONO A IN,
  PC 1 = MIC IN. (Não é controle DJ; não mapear como nota.)

### Decides (para o Elton)

- **D-BCD-1** — seleção de voz/lane no modo DJ: na tela, por toque
  (proposto) vs segurar SCRATCH + girar o jog (alternativa).
  **DECIDIDO (Elton, 06/12/2026 18:29, "Aprovar as três"): por toque na
  tela.** Na visão DJ, o toque na linha/voz seleciona a voz/lane do deck
  (o foco por deck); segurar SCRATCH + girar o jog NÃO seleciona no DJ
  (só no live o jog A é seletor do foco).
- **D-BCD-2** — crossfader no modo live: balanço 303-1 ↔ 303-2 (proposto)
  vs balanço bateria (808+909) ↔ sintetizadores (303s+sampler) (alternativa).
  **DECIDIDO (Elton, 06/12/2026 18:29): balanço 303-1 ↔ 303-2.** No modo
  live, o crossfader (CC 1) move o balanço entre os canais MIX da 303-1
  e da 303-2 (no centro os dois cheios; nas pontas só um soa).
- **D-BCD-3** — jog B no modo live: posição da música em compassos
  (proposto) vs em passos de pattern (alternativa).
  **DECIDIDO (Elton, 06/12/2026 18:29): posição em compassos.** No modo
  live, cada passo do jog B (CC 18) move a posição da música um compasso
  (768 ticks); no modo DJ o jog B é nudge fino (32 ticks).
