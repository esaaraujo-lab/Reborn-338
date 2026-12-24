---
name: reborn-bitcrusher-meters
description: "O bitcrusher do Master Rack (F38-BCSH) + os medidores com CLIP. Item 8 da fila (best-of-three Fase 2, P0-7/P0-8). Branch bestofthree-p0-bitcrusher-meters, HEAD e6ad877."
---

# Bitcrusher + medidores — Reborn 338

O bitcrusher do Master Rack (F38-BCSH) + os medidores com CLIP. Item 8 da
fila (best-of-three Fase 2, P0-7/P0-8). Branch
`bestofthree-p0-bitcrusher-meters`, HEAD `e6ad877`.

## Bitcrusher (F38-BCSH)

- **3 modos** (`crates/orb-engine/src/bitcrush.rs:18-32`, `CrushMode::ALL`):
  `Bitcrush` (o sinal inteiro: sample-and-hold no RATE, escada dura de
  2^BITS degraus — o default), `HighCrush` (só o que está acima de 250 Hz —
  o grave fica limpo e sólido), `SineCrush` (escada arredondada,
  `x - sin(2πx/step)·step/2π` — mais suave, menos harmónicos duros).
- **Controlos:** RATE 44,1 kHz → 1 kHz exponencial (`rate_hz()`, teste
  `rate_spans_44k1_to_1k_exponentially`); BITS 1–16 (`levels = 2^bits`);
  MIX 0–1; LEVEL −24..+6 dB (`level_gain()`). HighCrush só acima de 250 Hz
  (`HIGH_CRUSH_HZ: f64 = 250.0`, split one-pole; teste
  `high_crush_leaves_the_bass_clean`).
- **Janela:** Options > Master (`master_window.rs`): On, 3 rádios de modo,
  sliders RATE/BITS/MIX/LEVEL, display CRUSH de 8 LEDs.
- **Comportamento:** default **desligado** (`enabled: false`); com ele
  desligado o `process()` devolve o bloco sem tocar, e o frame só chama com
  `enabled` (depois do master gain). **Música antiga byte-idêntica** (o
  teste de frame afirma `plain == off` byte a byte).
- **Persistência:** chunk `BCSH` v1 no `.rbse` (`crates/rbs/src/lib.rs`,
  `SIZE: 20`); ausente → `bcsh: None`; versão ou modo inválido → mantido
  como `Unknown` (a música abre, o chunk sobrevive ao save).

## Medidores

- **6 colunas × 10 segmentos, −60..0 dB** (`master_window.rs`,
  `METER_SEGMENTS = 10`): L, R, 303-1, 303-2, 808, 909. Topo vermelho,
  −6 dB laranja. **+ CLIP por coluna.**
- **Motor** (`crates/orb-engine/src/studio/meter.rs`): release 24 dB/s
  (`RELEASE` por bloco de 64 frames), hold 1 s (44100 frames), latch do CLIP
  3 s (3×44100). Só display (`sample`/`finish`) — **nunca toca o áudio**.
  Teste de frame `meters_clip_and_release` confere CLIP/hold/latch no tempo.
- `lit_segments(peak)`: 0 abaixo de −60 dB, 10 a 0 dB (fórmula
  `ceil((db + 60) / 6)`, clamp 0..10).

## Medidores do diálogo Master na web — a lição do wire (06/12/2026)

- **Sintoma:** os medidores do diálogo Options > Master liam zero na
  web (só na web — no desktop funcionavam).
- **Causa:** o formato do worklet (`crates/orb-player/src/wire.rs`,
  `write_snapshot`/`read_snapshot`) nunca carregou os três campos que
  o item 8 acrescentou ao `Snapshot`: `crush_peak`, `master_peak` e
  `channel_peak`. O `read_snapshot` preenche o resto com
  `..Snapshot::default()`, então no web (remote player) os três ficam
  sempre em zero: a seção Meters lia `s.master_peak` /
  `s.channel_peak` zerados (`master_window.rs:105,162-199`) e o LED
  CRUSH lia `s.crush_peak` zerado (`master_window.rs:104`). Os
  medidores MASTER do topo funcionavam porque usam
  `master_meters`/`channel_meters` (bytes u8), que o wire já transmitia.
- **Fix (`wire.rs`, +45):** `write_reading`/`read_reading`
  (peak/hold/clip) e os três campos no `write_snapshot`/`read_snapshot`,
  na mesma ordem; o teste `snapshot_round_trip` agora usa valores
  não-default nos três campos. Merge no main `52ac32d`,
  **verificação ao vivo OK** (06/12/2026 17:39: os 6 acendem por
  segmento, CLIP acende, CRUSH varia com o bitcrusher ligado).
- **Regra que fica:** todo campo novo do `Snapshot` tem que viajar no
  wire — o `read_snapshot` com `..Default::default()` esconde o campo
  esquecido (ele vira zero em silêncio). O teste `snapshot_round_trip`
  tem que usar valores não-default em TODOS os campos.
- **Observação aberta:** na verificação ao vivo, L, R, 303-1, 303-2 e
  909 ficaram cravados no topo da escala em todos os quadros (só a 808
  variou) — pode ser o volume da música ou a escala do medidor; vale
  olhar a calibração.

## Estado e gates (verificado 06/12/2026)

- Gates na VM quieta (`CARGO_BUILD_JOBS=1`): fmt/check/wasm lib/clippy
  limpos, art 405 parts × 3 escalas 0 problemas, lib orb-ui **241/0/1**,
  `master_window` **4/4**, bitcrush **9/9** + meters **1/1**, `corpus_golden`
  **4/4**, menu **80/80**, interaction **23/23**, rbsx **2/2**, classic
  **9/9**, 9 falhas conhecidas sem crescer. QC **APROVADO**, revisor
  **MERGE, nenhum defeito**. Integração no main em andamento (item 8).
- **4 defeitos achados pelos gates e corrigidos:** fmt dos sliders da
  Master; blank line em `orb-ui-art/layout.rs:838`; 6 call sites de
  `compose` em `tests/menu.rs` sem o 9º arg `bcsh` — o alvo menu NEM
  COMPILAVA (`None` nos 6, a unidade desligada nesses testes); literal f32
  com precisão excessiva em `bitcrush.rs:331` + boundary do teste do medidor
  (f32 0,001 está acima de −60 dB, `lit_segments` devolve 1, não 0).
- **Caveats:** `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA);
  `frame_cost` falha com 1018 shapes — **pré-existente na base `197b566`**,
  `Decide` aberto do dono (subir o teto ou reduzir shapes); o main já tem
  os tetos elevados, o rebase reconcilia.

## Onde está cada coisa

- Engine: `crates/orb-engine/src/bitcrush.rs`,
  `crates/orb-engine/src/studio/meter.rs`.
- UI: `crates/orb-ui/src/master_window.rs` (janela + display CRUSH +
  medidores).
- Formato: `crates/rbs/src/lib.rs` (chunk `BCSH` v1).
- Origem: plano best-of-three (`memory/best-of-three-plano.md`, P0-7/P0-8);
  fila: `memory/plano-sequencial.md` (item 8).

## Relacionadas

- `reborn-design-audio` — design de áudio.
- `reborn-masterizacao` — master/medidores.
- `reborn-usabilidade-audio` — UX de áudio.
