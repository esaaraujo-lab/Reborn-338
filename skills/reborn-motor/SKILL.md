---
name: reborn-motor
description: "Regras e arquivos do motor de áudio. O motor reimplementa o ReBirth RB-338 2.01 sample por sample — nunca \"melhorar\" o DSP: novidades ficam ao lado do modelo, nunca dentro dele."
---

# Motor do Reborn 338 (engine bit-exact)

Regras e arquivos do motor de áudio. O motor reimplementa o ReBirth RB-338 2.01 sample por sample — **nunca "melhorar" o DSP**: novidades ficam ao lado do modelo, nunca dentro dele.

## Regras de ferro (`AGENTS.md` — Standing rules)

- Engine calcula em **f64**, arredonda para **f32 exatamente onde o original guarda float**, **sem FMA**, mantendo a **ordem dos operandos** do original.
- Toda mudança de engine é checada contra o corpus de referência.
- Fatos sobre o original carregam endereços e são checados contra o disassembly, não só contra o Hex-Rays.
- Ortografia americana ("color"). Linhas de Rust com no máximo 100 colunas (nightly rustfmt).
- Nunca commitar `Rebirth.exe` / `ReBirth.dll`, bancos IDA ou imagem do CD. Testes que precisam deles pulam quando `ORB_CD_ISO` não está setado.

## Crates do motor

| Crate | O que faz |
|---|---|
| `crates/orb-engine` | Motor de áudio (TB-303 ×2, TR-808, TR-909, sampler 3-M4T1C, FX, mixer). |
| `crates/rbs` | Leitor/escritor do formato RBS 4.2; espelha `tools/rbs.py`. |
| `crates/rbm` | Mods `.rbm`: container, key table, descrambling, 46 slots de samples; inclui `recrypt`. |
| `crates/orb-player` | Player em tempo real (engine em callback de áudio, 44.1 kHz); inclui `midi.rs` / `midi_io.rs`. |
| `crates/orb-testkit` | Inputs externos dos testes gated: `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR`, `ORB_THIRDPARTY_SONGS_DIR`. |

## Formatos de música

- **`.rbs` (RBS 4.2)** — formato oficial, documentado em `docs/RBS42.txt` (`CAT RB40` → `HEAD`, `GLOB`, `USRI`, `DEVL`, `TRKL`). Chunks desconhecidos diretamente sob `RB40` são preservados e reescritos — é o gancho de extensão. 32 pattern slots por dispositivo por música (`crates/orb-engine/src/song.rs`: `patterns: [Pattern303; 32]`, `[DrumPattern; 32]`); pattern 303 = 98 bytes, drum pattern = 194 bytes.
- **`.rbse`** — o contêiner `CAT RBSE` (a mesma sequência de chunks do RB40, só o catálogo de quatro bytes muda — `docs/rbse.md`): o Reborn aceita RB40 e RBSE e parseia os chunks de forma idêntica; o upstream rejeita RBSE ("not an RB40 song"); bloqueio por formato, não DRM. Chunks do fork: `RACK` (módulos), `RFXD` (FX fixos), `SMPL` v1 (sampler: 32 patterns + parâmetros + samples embutidos, teto 16 MiB). Parse ruim → chunk vira `Unknown`, a música ainda abre. `Song.container` guarda o catálogo carregado e `write` o emite — um save nunca converte RBSE de volta para RB40. Conversão RB40 → RBSE pelo modelo: `orb convert --to-rbse IN.rbs -o OUT.rbse` (com re-parse de validação). File > Export Standard `.rbs` existe para exportar sem os chunks (RB40).
- **`.rbsx`** — `.rbs` + chunk `OGEN` (settings GENERATE do ORB: escala/key por 303, GENERATE/ALTER/SHIFT, LFOs, SOLO/MUTE, FLIP/kits). O Reborn tem o subconjunto GENERATE + LFOs + SOLO no chunk `RGEN` (`crates/orb-ui/src/rgen.rs`); o resto viaja verbatim em `Ogen::extra`. Código: `crates/orb-ui/src/rbsx.rs`.
- **Compatibilidade:** músicas antigas abrem byte-idênticas; `.rbs` abre no ReBirth comum; o sampler vive SÓ no `.rbse` (o `.rbs` não tem slot para um 5º dispositivo).
- **Kit embutido:** `assets/Standard.rbm` (46 samples do `ReBirth.dll` + painel do CD) — o app não precisa de kit externo.

## Corpus golden (o teste que decide)

- `crates/orb-engine/tests/corpus_golden.rs` — renderiza cada entrada do corpus (diag, app, shipped) e imprime a primeira diferença de cada música que falha.
- Manifesto: `tests/refs/manifest.json` (+ `tests/refs/app/`, `diag/`, `modapp/`).
- Comandos:
  - `cargo test -p orb-engine --test corpus_golden` (tem que ficar 4/4 no resumo)
  - `cargo run --release -p orb-cli -- compare --manifest tests/refs/manifest.json` (por música: `EQUAL` ou primeira diferença)
- Outros testes do motor em `crates/orb-engine/tests/`: `corpus_effects.rs`, `corpus_frame.rs`, `corpus_pcf_comp.rs`, `corpus_seq.rs`, `corpus_tb303.rs`, `corpus_tr808.rs`, `corpus_tr909.rs`, `sampler_formats.rs`, `samples.rs`, `vsti_slot.rs`, `edit_init.rs`, `rb1x_messages.rs`, `rbsmsg_corpus.rs`.

## Docs do motor (ler antes de mexer)

- `docs/initial_investigation.md` — levantamento do motor; itens `[C]` confirmados, `[G]` chutados.
- `docs/RBS42.txt` — formato oficial do `.rbs`.
- `docs/original_bugs.md` — defeitos do original reproduzidos pelo orb (o quê, endereços, gatilho, efeito, músicas do corpus, modelo do orb).
- `docs/song_load.md` — carga de `.rbs` → mensagens do motor.
- `docs/export_state.md` — estado do motor no início do export.
- `docs/rbm.md` — container `.rbm`, key table, recrypt (12.4), kit embutido (13).
- `docs/midi.md` + `docs/standard_midi_mapping.md` — MIDI no ReBirth 2.01 e no orb (escopo m-7).

## Comandos

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
cargo test -p orb-engine --test corpus_golden
cargo test -p orb-engine
cargo test -p rbs
cargo clippy --all-targets -- -D warnings
cargo +nightly-2026-10-18 fmt --all --check
```

## Relacionadas

- `manuais-roland` — referência Roland.
- `reborn-codigo-master` — crates.
- `qc-reborn-338` — corpus/gates.
- `qc-reborn-338` — QC/compatibilidade.
