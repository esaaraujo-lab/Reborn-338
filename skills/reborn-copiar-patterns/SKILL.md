---
name: reborn-copiar-patterns
description: "File > Copy Patterns from Another Song... — carregar uma música .rbs copiando os patterns (e a automação) dela na música aberta. Pedido do dono (06/12/2026 17:52): \"pego o patterns e a automação de um 303 e jogo toda aquela automação na outra 303 de outra música?\" — a ideia dele está certa, em…"
---

# Copiar patterns entre músicas RBS — Reborn 338

File > Copy Patterns from Another Song... — carregar uma música `.rbs`
copiando os patterns (e a automação) dela na música aberta. Pedido do
o dono (06/12/2026 17:52): "pego o patterns e a automação de um 303 e jogo
toda aquela automação na outra 303 de outra música?" — a ideia dele está
certa, em duas camadas. Design completo:
`~/workspace/src/OpenRB-338/memory/rbs-copiar-patterns-design.md`.

## Pattern e automação são duas coisas diferentes

| Camada | O que copia | Semântica |
|---|---|---|
| **A — slots de pattern** | Os 32 patterns origem → destino | Sem tempo; mesma struct, cópia direta |
| **B — automação (TRAK)** | Os eventos da trilha origem → destino | Em tempo ABSOLUTO: um sweep no compasso 17 cai no compasso 17 do destino |
| **C — som ao vivo** | Os params atuais da origem | Para a máquina destino soar como a origem |

- **Pattern = os slots de notas (32 por máquina, sem knobs):** 303 =
  `Pattern303` (`song.rs:298`: shuffle, length, 16 steps de nota/slide/
  accent/oitava); 808/909 = `DrumPattern` (`song.rs:346`); sampler = 32
  patterns no chunk `SMPL` (`lib.rs:1374`).
- **Knobs = UM conjunto de valores ao vivo por máquina, não por
  pattern:** 303 = controllers 0..8 (enabled, pattern, tune, cutoff,
  resonance, envmod, decay, accent, waveform, `song.rs:317-330`).
- **Automação = eventos TRAK em tempo absoluto:** 9 trilhas
  (`TRACK_NAMES`, `lib.rs:39`); cada evento = `{pos em 32avos, ctrl,
  value}`. Na 303: **ctrl 1 = "pattern" (a SELEÇÃO de pattern — o
  arranjo É esses eventos; não existe lista separada de arranjo)**,
  ctrl 2–8 = tune/cutoff/resonance/envmod/decay/accent/waveform
  (`controller_name`, `lib.rs:1845`). O sequenciador aplica quando o
  tempo passa (`seq.rs:904`).
- **Estratégia recomendada:** copiar **1:1 por índice de slot + a
  trilha inteira (ctrl 1..8) + os params ao vivo**. Zero remapeamento —
  patterns, arranjo e automação ficam consistentes. Remapeamento de
  slots fica para uma segunda fase.

## O que acontece com a música aberta

- Hoje, carregar uma música **substitui tudo** (`Engine::load`,
  `frame/mod.rs:1865`). A função nova **não** chama `load` na origem:
  faz `rbs::Song::parse` na origem e copia cirurgicamente os pedaços.
- **Por máquina copiada:** os 32 slots do destino viram os da origem; a
  trilha destino é substituída pela da origem; os knobs destino passam a
  ser os da origem. **As outras máquinas, o mixer, os FX e os globais
  (BPM/shuffle/loop/modo) não mudam** — ficam os do destino.
- **Nada é salvo sozinho** — a música destino fica "modificada" e o save
  normal grava o resultado.
- **Undo:** pelo padrão de snapshot dos comandos Initialize
  (`Engine::undo_init`) — a cópia é uma operação de trilha inteira.
- Já existe copiar/colar pattern **dentro** da música aberta (clipboard
  de texto, `clipboard.rs`) — a função nova é **entre músicas**; o
  formato de clipboard não carrega eventos TRAK.

## Implementação (branch `rbs-copy-patterns`, commit `7fedb28`, 06/12/2026)

- **Engine** — `Sequencer::replace_track` (`seq.rs`): troca a trilha
  inteira (lista velha toda, incl. tick-0; novos eventos pelo insert,
  como o load). `Engine::copy_machine` (`frame/mod.rs`): guarda do pool
  antes de tocar em nada (trilha que não cabe é recusada inteira,
  `load_refused`), depois `device_data` + `replace_track` + `relocate()`.
- **Player** — `Command::CopyMachine` + `CopyMachine` (`lib.rs`): um
  comando por máquina, snapshot de Undo só no primeiro; `send()` valida
  máquina e payload; o drain devolve no máximo 2 caixas, sem alocar no
  callback.
- **Wire web** — tag 38 `COPY_MACHINE` (`wire.rs`), snapshot vira `Pool`
  vazio no worklet; caso novo no `commands_round_trip`.
- **Teste** — `tests/copy_machine.rs`: copiar traz patterns + trilha +
  params ao vivo (oráculo: engine carregado com a origem); sem trilha a
  trilha não muda; trilha que não cabe é recusada inteira; Undo repõe as
  trilhas.
- **UI** — diálogo novo `copy_patterns.rs` (4 máquinas, sequência, troca
  dos 303s, **prévia de conflitos**: patterns sobrescritos, eventos além
  do fim, estimativa do pool — o Copy desabilita sem room); File > Copy
  Patterns from Another Song... (`Cmd::CopyPatterns`,
  `Mode::CopyPatterns` nativo, `Pick::CopySong` na web);
  `Link::set_machine_payload`; `menu::Undo` com os blocos anteriores.
- **Gates NÃO rodados** (VM ocupada, load 7–9) — sem veredito de QC,
  sem merge: `cargo test -p orb-engine --test copy_machine`,
  `cargo test -p orb-player --lib`, `cargo test -p orb-ui --lib`,
  wasm lib check, clippy.
- **Ressalva:** o Undo do engine repõe só as trilhas (o snapshot é do
  pool); os patterns/params voltam pelo `DeviceData` do `menu::Undo` —
  documentado no teste e no código.

## Decides — APROVADOS (o dono, 06/12/2026 18:00, "Aprovar e implementar")

- **D-CP-1 — substituir ou mesclar?** Substituir por máquina.
- **D-CP-2 — só 303 ou 808/909 também na v1?** As 4 máquinas, mesmo
  mecanismo, o usuário marca quais.
- **D-CP-3 — o arranjo (eventos ctrl=1) vai junto ou só os patterns?**
  Junto, com checkbox separado ("copiar a sequência").
- **D-CP-4 — BPM/shuffle da origem junto?** Não — ficam os da música
  destino (são da música, não da máquina).
- **D-CP-5 — sampler na v1 ou v2?** V2 — patterns + lanes/samples.
- **D-CP-6 — mapeamento 303-1→303-1 fixo ou o usuário escolhe?** O
  usuário escolhe, com default 1→1 e 2→2.

## Onde está cada coisa

- Design: `memory/rbs-copiar-patterns-design.md` (§1–§5).
- Código: `crates/orb-engine/src/seq.rs` (`replace_track`),
  `crates/orb-engine/src/frame/mod.rs` (`copy_machine`, `undo_init`),
  `crates/orb-player/src/lib.rs` (`CopyMachine`),
  `crates/orb-player/src/wire.rs` (tag 38), `crates/orb-ui/src/copy_patterns.rs`.
- Teste: `crates/orb-engine/tests/copy_machine.rs`.

## Relacionadas

- `ia-patterns` — patterns.
- `reborn-midi` — MIDI.
- `reborn-colecoes` — músicas/.rbs.
