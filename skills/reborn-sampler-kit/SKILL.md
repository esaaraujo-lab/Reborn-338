---
name: reborn-sampler-kit
description: "O sampler do Reborn: uma máquina 909 de samples, com o kit padrão de 11 lanes que toda música nova já traz carregado. Plano: ~/workspace/src/OpenRB-338/memory/sampler-909-plano.md."
---

# Sampler 3-M4T1C + kit padrão — Reborn 338

O sampler do Reborn: uma máquina 909 de samples, com o kit padrão de 11 lanes
que toda música nova já traz carregado. Plano:
`~/workspace/src/OpenRB-338/memory/sampler-909-plano.md`.

## A máquina 3-M4T1C (NO MAIN, merge `2c919a1`, 05/12/2026)

- **É uma 909 de samples:** 11 lanes + AC (BD, SD, LT, MT, HT, RS, CP, CH,
  OH, CC, RC), motor de steps idêntico ao da 909 (accent 0,8/2,0, flam),
  LOAD por lane, knobs por lane (FLAM/TUNE/DEC), coluna MIX **sem DELAY e
  sem PCF** (só PAN, fader, DIST/COMP) e **sem janela de wave** (o espaço é
  dos botões — ordem do dono 14:56). Painel escuro + wave verde, cópia fiel
  da 909 com as nossas cores.
- **Loaders:** WAV PCM/float, AIFF, MP3, FLAC, OGG Vorbis, AIFF-C.
  **REX2 NÃO suportado.** As samples carregam-se **MANUALMENTE**, lane a
  lane (ordem do dono 13:39).
- **Persistência:** chunk `SMPL` v1 no `.rbse` (32 patterns + parâmetros +
  samples embutidas, teto 16 MiB; parse mau → `Unknown`, a música abre na
  mesma). **O `.rbs` NÃO tem lugar para um 5º device** — o sampler vive só
  no `.rbse`. Compatibilidade A implementada (sampler só no `.rbse`); B
  (espelhar, sacrificando a 909 no `.rbs` exportado) continua opção do
  o dono. File > Export Standard `.rbs` existe.
- **Gaps registados:** o pattern selecionado não persiste no SMPL v1; o
  `adopt_as` do plugin retorna antes de aplicar o SMPL; o sampler NÃO tem
  `midi_event` (canal 5); o plugin não passa pelo `App::fresh()` (ver abaixo).

## Kit padrão — 11 lanes (NO MAIN, merge `8403a3e`, 06/12/2026)

- **Regra do dono (05/12): "música nova abre com o kit já carregado, sem
  LOAD".** Os 11 WAVs em `assets/samples/default-kit/` (4,31 MiB),
  embutidos por `include_bytes!` como o `Standard.rbm`, e carregados em
  `App::fresh()` (`crates/orb-ui/src/default_kit.rs`, `load_default_kit` +
  `Link::flush_backlog`). Músicas antigas sem SMPL abrem com o sampler
  vazio; músicas novas abrem com o kit.
- **As 11 lanes:** BD = Riemann Kollektion Hard Techno Kicks 2 `Kick_01`
  (0,41 s); SD/CP/CH/OH/CC/RC = Black Octopus Hard Groove Techno (snare
  Vresh 0,65 s; clap Formed 0,37 s; closed hat Faktum 0,14 s; open hat
  Lampah 0,51 s; crash Pret 3,43 s; ride Lettuce 1,71 s); LT/MT/HT =
  `kortex-tom-004/008/001` (3,44 s / 2,76 s / 1,55 s — escolhidos por
  **duração** (mais longo = mais grave), não por audição); RS =
  `rimshot-004` (1,28 s). Todos estéreo 24-bit 44,1 kHz.
- **Verificado ao vivo (06/12 11:50):** as 11 lanes ativas, bateria audível,
  sem erro. Nota: o rótulo "HH" lido no zoom é o cabeçalho — no código CH e
  OH são lanes separadas, ambas carregadas (`default_kit.rs`: `CH.wav` e
  `OH.wav`).
- **Origem do kit:** `~/workspace/samples/kit-inicial-hard-techno/` (`KIT.md`,
  "11 de 11") + repo `esaaraujo-lab/reborn-338-samples` (3.709 ficheiros:
  2.075 one-shots, 116 loops, 1.514 MIDIs; `kit.json` por pasta; o app lê
  o `index.json` em tempo de execução). O kit pode trocar-se lane a lane —
  o dono pode trocar qualquer uma.
- **Gap:** o plugin VST3 NÃO passa pelo `App::fresh()` — começa com o
  sampler vazio até a frente do VST3 ligar o kit lá (extensão do item 13).

## LED MIX do sampler — a lição da polaridade (06/12/2026)

- **Sintoma:** o sampler já inicia aberto com o kit padrão (certo),
  mas o LED indicador dele mostrava desativado enquanto ele estava
  ativo e tocando.
- **Correção de local:** o LED apagado NÃO era o da coluna PATTERN
  (`pattern_s3m.on`, aceso no screenshot) — era o activity da coluna
  MIX (`mixs3m.activity`), o pontinho no topo da coluna MIX da fileira
  do sampler.
- **Causa:** `Panel::channel_active` (`crates/orb-ui/src/model.rs:1969`)
  lia `toggle_on("mixer{c+1}.mute")` como "canal ligado" para todos os
  canais. Para 1–4 isso é certo (o flag nasce ON e vem do byte
  `enabled` do motor). Mas o sampler NÃO tem canal no mixer do `.rbs`
  (só 4 canais): `mixer5.mute` é um flag de mute da UI — sem controle
  no `layout.tsv`, nunca setado, sem fonte no motor — e o enable real do
  bus é `sampler_enabled && !toggle_on("mixer5.mute")` (`app.rs:1338`).
  `channel_active(4)` era sempre falso → LED sempre apagado. Pior: a
  polaridade era invertida — pressionar o LED fazia flip de
  `mixer5.mute`, o que no código antigo acenderia o LED com o bus
  mutado.
- **Fix (só `model.rs`):** canal 4 usa o enable real do bus
  (`sampler_enabled && !toggle_on("mixer5.mute")`), mantendo o solo;
  canais 0–3 intactos. Teste de regressão
  `the_sampler_mix_activity_led_follows_the_sampler_bus`. Branch
  `fix-sampler-led`, merge no main `e6f5ca4`, **verificação ao vivo OK**
  (06/12/2026 18:03: LED MIX aceso com os outros, apaga com PATTERN
  desligado, muta ao tocar).
- **Regra que fica:** `mixerN.mute` tem duas polaridades sob o mesmo
  nome — `mixer1-4.mute` = "canal ligado", `mixer5.mute` = "mutado".
  Quem ler `channel_active` tem que saber disso.


## Kit Camelot — procedimento (13/12/2026)

- Todo kit (707/sampler) cataloga: código Camelot + tônica + modo, e por sample tonal a nota fundamental medida + tuning em cents. Teoria e tabela: `reborn-teoria-musical` §10.
- Afinação: kick na tônica/quinta/oitava; toms LT/MT/HT como graus da escala (ex. tônica–quinta–b3 descendente); sample >~±20 cents fora da nota-alvo corrige tuning ou troca — não entra no kit "quase afinado".
- Compatibilidade com outro kit/mod/303: mesma chave, ±1 ou relativo; +2 só salto de energia deliberado.

## Onde está cada coisa

- Kit: `crates/orb-ui/src/default_kit.rs`, `assets/samples/default-kit/`,
  `~/workspace/samples/kit-inicial-hard-techno/KIT.md`.
- Máquina: `crates/orb-engine/src/` (motor 909), `crates/orb-ui/src/`
  (painel do sampler), chunk `SMPL` em `crates/rbs/src/lib.rs`.
- Biblioteca: repo `esaaraujo-lab/reborn-338-samples`
  (`samples/<estilo>/<tipo>/`, `kit.json`, `index.json`).
- Planos: `memory/sampler-909-plano.md`, `memory/plano-sequencial.md`
  (itens 1, 6, 12, 18 — loop slicer / WARP do Acid).

## Relacionadas

- `reborn-707-skin-sampler` — RBR 707.
- `reborn-samples` — samples.
- `plugin-tr-707` — plugin 707.
