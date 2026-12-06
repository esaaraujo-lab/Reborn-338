# state.md — best-of-three Fase 2, abertura: bitcrusher (P0-7) + medidores (P0-8)

Branch: `bestofthree-p0-bitcrusher-meters` (base main `197b566`).
Worktree: `~/workspace/src/Reborn-338-bitcrusher-meters`.
Ordem do Elton (05/12 16:10): continuar o Reborn com as especificações pedidas;
abertura = recomendação do plano aprovado (commit `4252d87`): P0-7 + P0-8 primeiro.
Ordem do Elton (05/12 16:12): commit + push no branch a cada passo concluído
(bitcrusher, depois medidores) — não deixar tudo para o fim.

## Plano (de `memory/best-of-three-plano.md`, branch best-of-three 4252d87)

- **P0-7 Bitcrusher F38-BCSH**: DSP autocontido, 3 modos (Bitcrush / High Crush /
  Sine Crush), rate 0–1 → 44,1 kHz a 1 kHz exponencial, bits 1–16 contínuo,
  mix, level −24 a +6 dB. High Crush só acima de 250 Hz. UI: display de LEDs +
  knobs RATE/BITS + seletor + MIX + fader LEVEL. Vive como unidade do Master
  Rack (P0-2 — o DSP vai antes, sozinho). Aceitação: 3 modos soam diferentes;
  bypass = silêncio no efeito; salvo no `.rbse`.
- **P0-8 Medidores de pico + CLIP latch**: por sample, release 24 dB/s, hold de
  pico 1 s, latch CLIP 3 s, clip em 0 dBFS. UI: 10 segmentos, vermelho ≥0 dB,
  laranja ≥−6 dB, verde abaixo. Alimenta o medidor do Master Rack e a faixa MIX.
  Aceitação: pico/hold/clip com os tempos certos; NaN/Inf acende clip.

## Referências lidas

- F38 (deenbee/OpenRB-338, clone raso em /tmp/f38 — só leitura): `master_rack.rs`
  l. 407–478 (CrushMode, BitcrushSettings, crush_sample), l. 1281–1284 (estado),
  l. 1598–1604 + 1747–1773 (processamento), `docs/master_rack_dsp.md`.
  Algoritmo: sample-and-hold na RATE + quantização (dura ou seno); High Crush =
  split one-pole em 250 Hz (k = 1−exp(−2π·250/44100)), tritura só o agudo e
  soma o grave de volta; mix + level no fim; pico do sinal triturado por bloco
  para os LEDs.
- Acid `meter.rs` (93 linhas): NÃO re-lido aqui (está no branch `feat/studio-v2`
  do smldms/Acid-Recall, caminho exato não confirmado); implementação feita a
  partir da especificação completa do plano (§ P0-8). Se o revisor exigir a
  leitura do arquivo, é follow-up.
- Motor nosso: `Frame::block` (`crates/orb-engine/src/frame/mod.rs`) — o
  bitcrusher entra depois do ganho master, antes dos medidores master
  (0x10013960); os medidores medem por sample o master pós-crush e cada canal
  no ponto do `ch.peak` (0x100135FA). Desligado, nada muda no áudio.

## Decides (não decidir sozinho — registar aqui)

1. **Onde vivem os controles do bitcrusher na UI**: o Master Rack (P0-2) ainda
   não existe; o painel skinnado dele é outra frente. Nesta frente os controles
   vão numa janela egui "Master" (menu), com sliders/botões padrão + LEDs
   desenhados — funcional e testável no web; a frente P0-2 re-skinna depois.
2. **Chunk novo `BCSH` no `.rbse`**: segue o padrão dos chunks existentes
   (RFXD/SMPL — versão u16 + corpo binário, falha de parse vira `Unknown`, a
   música carrega). "Nada de formato novo" = nenhum formato de arquivo novo.
3. **Medidores MIX**: os 4 canais ganham PeakMeter próprio no motor e vão no
   Snapshot; a UI mostra na janela Master (a faixa MIX skinnada já tem os
   meter bytes originais — trocar o desenho dela é trabalho da frente P0-2).

## Progresso

- [x] Worktree + branch criados (197b566). Plano lido. Referência F38 lida.
- [x] PASSO 1 — Bitcrusher: `orb-engine/src/bitcrush.rs` + `Frame::set_bitcrush`
      + chunk `BCSH` (`rbs`) + `document.rs` + UI da janela Master + testes.
      → commit `e656ea0` + push no `origin/bestofthree-p0-bitcrusher-meters`
      (05/12 ~16:47). Rbs bcsh test: 1 passed.
      Teste engine 05/12 ~17:15 (após 2 builds mortos por SIGTERM na VM
      carregada): 8 passed, 1 failed — `high_crush_leaves_the_bass_clean`
      (0.347 vs 0.5). Causa: DEFEITO DO TESTE, não do DSP — o teste
      processava o mesmo buffer 4x in place, realimentando a rampa de
      assentamento do one-pole como entrada; o DSP (split one-pole 250 Hz,
      tritura só o alto, soma o grave) está certo per F38. Corrigido: refill
      de 0.5 a cada bloco. Re-teste 05/12 ~17:30: **9 passed, 0 failed**
      (8 unitários do bitcrusher + teste de frame; o 2º comando filtrou 0
      testes — o teste de frame vive em `frame::tests::routing::`, não em
      `frame::tests::`).
- [x] PASSO 2 — Medidores: rascunho de aplicação em `/tmp/step2/draft.md`
      APLICADO: `studio::meter::Meter` tornado `pub`; Frame ganha
      `master_meter` + `channel_meter` (feed por sample no `block()`, master
      pós-crush, canais no ponto do `ch.peak`); Snapshot ganha `master_peak`
      + `channel_peak`; janela Master ganha 6 medidores de 10 segmentos
      (L/R/303-1/303-2/808/909) + CLIP; teste `meters_clip_and_release`
      (CLIP em bloco 1.5, hold 1.5, latch solto após 3 s de silêncio).
      ACHADO DO CHECK (05/12 ~21:30): a UI do passo 1 NUNCA tinha compilado
      (o passo 1 só rodou `check -p orb-engine`) — 5 erros E0502/E0503/E0596
      em `master_window.rs` (labels dos sliders pegando `bc.*` emprestado
      junto com `&mut bc.*`; `link.player()` precisa de `&mut`) + 1 warning
      (import `BitcrushSettings` não usado). Corrigidos: labels pré-computados
      antes do slider, `as_ref()` → `as_mut()`, import removido.
      `cargo check -p orb-engine -p orb-player -p orb-ui`: OK (1m11s).
      Teste engine 05/12 ~21:55 (re-rodado após restart do runtime que
      interrompeu a 1ª tentativa sem deixar resultado; log vazio): **1 passed**
      — `meters_clip_and_release` OK.
      Teste orb-ui `master_window` (proc_8fb74e31037a): build do binário de
      teste MORTO por SIGTERM em 05/12 ~23:52, após 130 min (exit signal 15,
      oomKills 0 — o muro da VM, não OOM; último crate visto `moxcms`). O
      teste NUNCA rodou. Re-run necessário, retoma do cache quente (370+
      rlibs já compilados no target do worktree).
      → commit 44c3994 + push (passo 2).
- [ ] PENDENTE (bloqueio de VM, não de código): `cargo test -p orb-ui --lib
      master_window`, `cargo test -p orb-engine --test corpus_golden` (4/4),
      clippy. Comandos para o integrador, com a VM quieta, no worktree
      `~/workspace/src/Reborn-338-bitcrusher-meters` (branch
      `bestofthree-p0-bitcrusher-meters`): `CARGO_INCREMENTAL=0
      CARGO_BUILD_JOBS=1 cargo test -p orb-ui --lib master_window`,
      `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo test -p orb-engine
      --test corpus_golden`, `cargo clippy -p orb-engine -p orb-player
      -p orb-ui --all-targets -- -D warnings`. `scripts/qc.sh --ui` não
      roda nesta VM (sem headers ALSA) — já registrado.
- [x] GATES VERDES (06/12/2026, frente de gates, HEAD `2ee1392` — re-run no
      worktree original, cache quente, `CARGO_BUILD_JOBS=1`, um alvo por vez):
      fmt pinado limpo; `cargo check -p orb-ui` limpo; wasm lib check limpo
      (5m); clippy `-p orb-engine -p orb-player -p orb-ui --all-targets
      -D warnings` limpo; art check 405 parts × 3 escalas, 0 problemas;
      lib orb-ui **241 passed, 0 failed, 1 ignored**; `master_window` **4/4**;
      engine bitcrush 9/9 + meters 1/1; rbs bcsh 1/1; `corpus_golden` **4/4**;
      menu **80/80**, interaction **23/23**, rbsx **2/2**, classic **9/9**;
      wired **39/6**, skin **0/2**, part_textures **1/1** — exatamente as 9
      conhecidas, nomes conferidos com `~/workspace/ui-known9.log`, sem
      crescer. `frame_cost` falha com 1018 shapes — PRÉ-EXISTENTE na base
      `197b566` (mesmo número medido pelo revisor do 808-fill), Decide aberto;
      o main já tem os tetos elevados pelo layout, o rebase reconcilia.
      4 defeitos reais achados pelos gates e corrigidos (commits no branch):
      fmt dos sliders da Master (`dd8bf11`); blank line pós-doc-comment em
      `orb-ui-art/layout.rs:838` — pré-existente na base, diff zero do branch
      (`a5d9036`); 6 call sites de `compose` em `tests/menu.rs` sem o 9º arg
      `bcsh` — o alvo `menu` NEM COMPILAVA (`803b1dd`); literal `0.063_095_734`
      com precisão excessiva para f32 em `bitcrush.rs:331` (`1b37e47`); boundary
      do teste do medidor — f32 0.001 está acima de -60 dB, `lit_segments`
      devolve 1, não 0 (`2ee1392`). QC skill rodada: **APROVADO** (caveats:
      `qc.sh --ui` não roda nesta VM; `frame_cost` pré-existente na base).
      PRONTO PARA REVISÃO (o revisor independente vem depois, por mim).
      Nota: `studio/meter.rs` JÁ implementa a semântica do P0-8 (release
      24 dB/s, hold 1 s, latch CLIP 3 s, NaN/Inf acende clip) e o Studio já
      alimenta 8 medidores — mas só quando há Studio, e a UI nunca lê
      `meter_readings()`. O passo 2 REUSA `studio::meter::Meter` no Frame
      (tornar `pub`), para todo frame ter medidor, e expõe no Snapshot.
- [ ] Gates: fmt nightly-2026-10-18, clippy, testes-alvo, corpus_golden.
      QC skill antes de reportar.
