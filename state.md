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
