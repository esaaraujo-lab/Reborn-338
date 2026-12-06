# state.md — Modo DJ LIVE (P0–P2)

Branch: `dj-live` (base main `52ac32d`).
Worktree: `~/workspace/src/Reborn-338-dj-live`.
Ordem do Elton (06/12 17:25): quer baixar e testar o modo DJ com o
controlador BCD dele. Hoje só existiam spec + mockups.
Aval geral do Elton (06/12 17:20, "Tudo aprovado, se passar pela qc") cobre
as decisões do DJ LIVE registradas na spec (sync de um toque, EQ, fontes,
deck B). Controlador do Elton: **BCD3000** (principal); **BCD2000 também
listada/suportada** (06/12 17:28).

## Spec e mapas

- Spec: `~/workspace/src/OpenRB-338/memory/dj-live-plano.md` (331 linhas,
  no checkout principal — untracked lá; NÃO está neste worktree).
- Mapas BCD: `memory/dj-live-bcd.md` (neste branch) — BCD2000 e BCD3000,
  dos manuais oficiais; PLAY/CUE trocados entre os modelos.
- Desenho da integração: `memory/dj-live-integracao.md` (neste branch) —
  como P0–P2 se ligam ao código, o que fica para a P3, Decides propostos
  D-DJ-1 (passo do nudge), D-DJ-2 (Learn de botão por nota), D-DJ-3 (deck B
  vazio, coberto pelo aval).

## O que foi implementado (P0–P2)

- **P0 — player com dois motores (nativo):** `crates/orb-player/src/dj.rs`
  (`DjMix`, `mix_stereo`, `mix_in_place`, crossfader de potência igual,
  split cue) + `crates/orb-player/src/output.rs` (`Output` com `deck_b:
  Option<Audio>`, segundo `Resample`, `set_deck_b`, `set_dj_mix`; sem deck
  B o caminho de áudio é o de antes). Web (dois nós worklet + ganhos) é P3.
- **P1 — decks:** `crates/orb-ui/src/dj.rs` (`Deck`, `DjState`, `Waveform`
  96 colunas, `DjEngineCmd` — a fila de comandos que a visão P3 drena
  para o motor do deck; total de compassos do FIM DO CONTEÚDO, não do loop).
- **P2 — sync:** `sync_target` (copia o BPM efetivo + alinha ao próximo
  compasso), `sync_deck`, nudge (1 passo = 32 ticks), pitch ±8%.
- **MIDI Learn genérico:** `LearnedTarget::Dj(DjControl)` +
  `Action::Dj` em `crates/orb-player/src/midi.rs` (o roteador não descarta
  mais ações aprendidas sem comando; `take_dj_actions`; mapa de notas DJ
  desviado em `feed` no canal de mapeamento); persistência
  `"{cc}:dj:{controle}:knob|button"` em `crates/orb-ui/src/settings.rs`;
  `MidiRuntime::take_dj_actions` / `set_dj_note_map`; `App.dj: DjState`
  + dreno das ações DJ no tick MIDI (com o DJ ativo); mapas padrão BCD
  (`bcd_note_map`, `bcd_cc_defaults`).

## Gates

- Testes novos: `dj.rs` (orb-player, mistura + nomes de controle),
  `dj.rs` (orb-ui, total de compassos, pitch, sync, play, jog/nudge,
  troca PLAY/CUE por modelo, waveform). NÃO RODADOS: a frente da suíte
  VST3 está rodando — nenhum build cargo em paralelo (regra da frente).
  Rodar antes do QC: `cargo test -p orb-player -p orb-ui` +
  `cargo +nightly fmt --all --check` + `cargo clippy --all-targets`.
- QC (`qc-reborn-338` + skill de dev) e revisor independente: PENDENTES
  (o revisor é o pai, antes de qualquer merge).

## Fica para depois

- P3 — visão DJ (Modo Simples/Reborn, entrar/sair, LOAD por deck,
  segundo `Audio`/nó worklet, dreno de `pending_cmds`).
- P4 — master e cue (split cue na UI), EQ por deck, Learn de botão por nota.
- P5 — set ao vivo 15 min com dois `.rbs` do Elton. P6 — AUTO MIX.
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

## Copiar patterns entre músicas RBS (branch `rbs-copy-patterns`, base main `e6f5ca4`)

Ordem do Elton (06/12 18:00): "Aprovar e implementar" — os 6 Decides com os propostos
(D-CP-1 substituir; D-CP-2 as 4 máquinas; D-CP-3 arranjo junto com checkbox;
D-CP-4 sem BPM/shuffle; D-CP-5 sampler na v2; D-CP-6 escolha do usuário, default
1→1, 2→2). Design em `memory/rbs-copiar-patterns-design.md` (checkout principal,
§5 com os Decides aprovados). NENHUM merge no main, nenhum deploy.

- [x] `Sequencer::replace_track` (`crates/orb-engine/src/seq.rs`): troca a trilha
      inteira — a lista velha vai toda (incl. os nós tick-0), os eventos novos entram
      pelo insert da trilha (reproduz o comportamento do load, quant incluído).
- [x] `Engine::copy_machine` (`crates/orb-engine/src/frame/mod.rs`): guarda (trilha
      que não cabe no pool é recusada inteira, nada muda, `load_refused`) antes de
      tocar em nada, depois `device_data`, `replace_track` quando há eventos e
      `relocate()` (o chase aplica a trilha copiada, como no load).
- [x] `Command::CopyMachine` + `CopyMachine` (`crates/orb-player/src/lib.rs`): um
      comando por máquina (o snapshot de Undo vai só no primeiro); `send()` valida
      máquina (só as 4 de patterns) e tamanho do payload; o drain devolve no máximo
      2 caixas (o payload + o snapshot substituído), sem alocar no callback.
- [x] Wire web (`crates/orb-player/src/wire.rs`): tag 39 `COPY_MACHINE` (device,
      payload, track opcional, flag de snapshot; o snapshot vira um `Pool` vazio no
      worklet, como `InitSong`); caso novo no `commands_round_trip`.
- [x] Teste do engine (`crates/orb-engine/tests/copy_machine.rs`): copiar traz
      patterns + trilha + params ao vivo (oráculo: um engine carregado com a origem);
      sem trilha a trilha destino não muda; trilha que não cabe é recusada inteira;
      Undo repõe as trilhas (os patterns precisam do `DeviceData` da UI).
- [x] UI: `Link::set_machine_payload` (`link.rs`, espelha o load para a linha);
      diálogo novo `crates/orb-ui/src/copy_patterns.rs` (4 máquinas, sequência,
      troca dos 303s, prévia de conflitos: patterns sobrescritos, eventos além do
      fim, estimativa do pool — o Copy desabilita sem room); File > Copy Patterns
      from Another Song... (`Cmd::CopyPatterns`, `Mode::CopyPatterns` nativo,
      `Pick::CopySong`/`Picked::CopySong` na web); `App::copy_dialog` + render em
      `show()`; `menu::Undo` com os blocos anteriores (`machines`) — o Undo manda
      `UndoInit` + `DeviceData` por máquina + restaura o espelho.
- [ ] Gates (VM ocupada pelas outras frentes em 06/12 ~21:20 — NÃO rodar em paralelo):
      fmt nightly-2026-10-18, clippy, `cargo test -p orb-engine --test copy_machine`,
      `cargo test -p orb-player --lib` (wire), `cargo test -p orb-ui --lib`,
      wasm lib check. QC skill (`qc-reborn-338` + skill de dev) antes de reportar.
