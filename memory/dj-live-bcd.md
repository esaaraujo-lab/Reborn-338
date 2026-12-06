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
| Deck A CUE | 18 | 19 | CC 18 (A) |
| Deck A PLAY | 19 | 18 | CC 17 (A) |
| Deck B CUE | 26 | 27 | CC 10 (B) |
| Deck B PLAY | 27 | 26 | CC 9 (B) |

LEDs: o app devolve o estado por CC no mesmo número do LED — valor 0..63
apaga, 64..127 acende. (Os LEDs de PLAY/CUE usam os CCs 17/18 no deck A e
9/10 no deck B; as notas de PLAY/CUE usam os mesmos números, trocados por
modelo — não confundir nota com CC.)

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
