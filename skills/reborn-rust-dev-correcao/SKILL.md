---
name: reborn-rust-dev-correcao
description: "Pesquisa por ordem do dono (12/12/2026 12:35 -03): skills de Rust dev e correção + análise do projeto completo. Fontes externas auditadas abaixo; síntese própria, sem copiar texto de fonte sem licença verificada. Relacionadas: skill-master-desenvolvimento, qc-reborn-338,…"
---

# Rust dev/correção — Reborn 338 (RT, debug, performance, gates)

Pesquisa por ordem do dono (12/12/2026 12:35 -03): skills de Rust dev e
correção + análise do projeto completo. Fontes externas auditadas abaixo;
síntese própria, sem copiar texto de fonte sem licença verificada.
Relacionadas: `skill-master-desenvolvimento`, `qc-reborn-338`,
`qc-reborn-338`, `reborn-motor` (f64/corpus), `reborn-vst-rust-docs`,
`reborn-plugins-opensource`, `reborn-erros-acertos`.

## Fontes auditadas (licença / risco / uso)

| Fonte | Licença | O que aproveitar |
|---|---|---|
| BeautifulRust — https://github.com/morganlinton/BeautifulRust | MIT | revisão em 3 tiers citando regra; lints clippy testados (unwrap fora de teste, unsafe sem SAFETY, allow sem razão). NÃO executar scripts/mcp/instalador |
| leonardomso/rust-skills — https://github.com/leonardomso/rust-skills | MIT | formato: índice 1 linha/regra + arquivo por regra (economia de tokens); categorias memory/unsafe/clippy/testing |
| po4yka/rust-skills — https://github.com/po4yka/rust-skills | BSD-3 | árvore de decisão de correção por risco + cadência de testes + performance com baseline |
| Rust Performance Book — https://nnethercote.github.io/perf-book/introduction.html | MIT/Apache | measure-first, profiling, alocações |
| Rustonomicon — https://doc.rust-lang.org/nomicon/safe-unsafe-meaning.html | MIT/Apache | contrato safe/unsafe, FFI |
| Microsoft Pragmatic Guidelines — https://microsoft.github.io/rust-guidelines/agents/all.txt | MIT | arquivo único p/ agentes |
| truce rt-paranoid — https://truce.audio/docs/guide/rt-paranoid/ | não verificada | só conceito: checker de alocação no process cobrindo caminhos condicionais |
| assert_no_alloc — https://docs.rs/assert_no_alloc/1.1.1/assert_no_alloc/ | conferir antes de usar | allocator contador p/ gate RT (dev-dependency) |

Nenhuma fonte maliciosa/ofuscada; risco real = executar instalador/script
de terceiro (`npx skills add`) — nunca; ler e adaptar com crédito.

## Regras RT (thread de áudio)

1. `process` não aloca, não trava lock, não faz IO/log/syscall. Alocar em
   `activate()`/setup conforme layout do host.
2. **Gate RT cobre caminho condicional**, não só bloco estacionário:
   troca de pattern, mudança de parâmetro/automação, load de song,
   transpose, mapa de controladora, captura Learn, MIDI out, nota de
   módulo. Alocação escondida mora no caminho condicional.
3. Descarte fora da thread de áudio (garbage ring): dropar o último
   `Arc`/`Vec` no callback é alloc/free disfarçado.
4. UI→áudio por SPSC wait-free (rtrb) + atomics; mutex = inversão de
   prioridade. Mapa compilado publicado via triple-buffer/ArcSwap,
   nunca `try_lock` por bloco (contenção faz nota cair no roteamento
   errado e soar).
5. Orçamento pior-caso bem abaixo da metade do deadline do bloco;
   medir com tudo ligado (todas máquinas/vozes/buses), não média.
6. Denormals: flush de estado recursivo < ~1e-30 no engine (wasm-safe,
   paridade total — já feito); guard FTZ/DAZ RAII opcional só no
   wrapper nativo, restaurando a palavra de controle.
7. Feature desligada não custa RT: early-out por flag atômica antes de
   snapshot/tick/varredura.
8. `nice_debug_assert!` p/ invariante no caminho quente (não panica em
   release); unwrap/expect/panic zero em core/params/process.

## Correção/debug por risco (árvore de decisão)

- unsafe puro → **Miri** (`-Zmiri-tree-borrows -Zmiri-strict-provenance`)
- unsafe + FFI/syscall → **sanitizers ASan/TSan + cargo-careful**
  (Miri não modela FFI) — ponte VST3
- sincronização manual/atomics → **loom** (Mutex padrão não precisa)
- parser de bytes não confiáveis → **proptest + cargo-fuzz**, roundtrip
  como invariante — `.rbs/.rbse/.rbm`, MIDI, WAV/AIFF, JSON de estado/mapa
- refactor → cargo-mutants; dependências → cargo-audit/deny + machete
  (dependência morta), sobretudo fork git pinado e vendor patch
- Cadência: nextest `--locked` + doctests no PR; Miri/fuzz curto/
  sanitizers em lane separada. Teste de unsafe roda em debug ao menos
  uma vez (std checa pré-condições com debug assertions).
- **Baseline vermelho crônico é defeito de processo nº 1**: teste RT
  vermelho normalizado treina ignorar regressão. Baseline só com dono,
  causa e task; teste stale se corrige na hora.

## Performance

- Métrica nomeada + baseline antes de mudar (µs/bloco a 512/48k);
  profile `profiling` (release + símbolos) no workspace; Criterion
  `--save-baseline before`; samply/flamegraph/perf; DHAT/heaptrack p/
  alocação. Otimizar sem tocar aritmética do corpus (f64, sem FMA,
  ordem dos operandos — `reborn-motor`).

## Clippy/fmt de workspace

- `[workspace.lints]` na raiz + `[lints] workspace = true` em cada
  crate (crate sem isso não herda — grep de ausência no checklist);
  grupos com `priority = -1` p/ allow-list vencer; `unsafe_code =
  "deny"` com escape no item mais estreito + `// SAFETY:`; nunca
  `restriction` inteiro (lints se contradizem) — ligar individualmente
  (`unwrap_used`, `indexing_slicing`); `#[expect]` > `#[allow]`;
  `-D warnings` na CI, não `#![deny(warnings)]` no fonte.
- Casts f64→f32/byte são onipresentes em DSP: allow-list com razão,
  não proibição cega.
- Gate local = CI: mesmo fmt pinado (nightly) e mesmos testes; qc.sh
  divergente do CI passa local e falha lá.

## FFI/panic

- Toda entrada FFI do plugin com `catch_unwind` — editor **e process**
  (panic através de `extern "C"` aborta a DAW; custo zero no caminho
  feliz). Validar/clamp na carga do arquivo, não no render.
- Logger/panic hook global opt-in captura log alheio em DAW com outros
  plugins Rust — conhecido, só p/ diagnóstico.

## egui

- Repaint sob demanda / `request_repaint_after(duração)` p/
  medidor/playhead com taxa limitada; nunca loop contínuo sem motivo.
  Pesado fora do `update()` (thread + canal + request_repaint).
  Interação que só muda estado interno (abrir menu) precisa gerar
  request — testar clique → request com delay finito.

## Auditoria do projeto (main c555fcf, 12/12/2026) — issues priorizadas

Veredito: acima da média (unwrap zero no caminho quente, denormals
tratados, IDs append-only com golden, estado versionado+SHA). Problemas
concentrados em RT do plugin + baseline vermelho.

**P0 RT plugin:** (1) `no_alloc` falha com **409 alloc/free no process**
e virou "baseline conhecido" enquanto doc afirma "nothing allocates" —
diagnosticar com backtrace e zerar/documentar cada uma; (2) alloc por
nota no single de módulo (`core.rs:1365` vec! + drop na thread de
áudio `orb-player/lib.rs:1284`) → evento inline/pool; (3) MIDI out
aloca por bloco (`live_out.rs:151-156`) → buffer reutilizável;
(4) clone de `Vec` a cada StudioParam (`orb-player/lib.rs:1332,1264,
1276`) → só quando dedicated/bitcrush; (5) controladora `try_lock`
por bloco + String no process (`core.rs:1114,1125,1176,1440`) →
triple-buffer/ArcSwap; estender `no_alloc` aos 4 caminhos novos
(mapa, captura, módulo, MIDI out — hoje nenhum coberto).

**P0 RESOLVIDO (12/12, branch `plugin-rt-no-alloc`, task-409):** os
409 eram UMA criação: a primeira caixa de settings construía o
Studio inteiro (convolver da sala sintética, ~409 alloc/free) na
thread de áudio. Correção: Studio sobressalente construído na
thread principal (`Player::new`), instalado pelo callback e reposto
via comando `StudioSpare` quando o callback pede (flag atômica,
`Player::send` constrói antes do próximo comando); mesma rota para
wave antes de settings. Junto: clone de dedicated por StudioParam
eliminado (sync in-place, validação iteradora sem Vec, pool de 12
estados de rack pré-construídos no Frame — rack criado por
automação não aloca a linha de delay; custo ~17 MB/engine), nota de
módulo inline (`ModuleEvents` fixo 16), MIDI out com buffer
reutilizável, mapa da controladora em triple-buffer (sem try_lock;
contenção não desvia nota), anel de captura lock-free SPSC (cheio
descarta o novo), smoother pré-reservado, reserva da lista
dedicated na thread que envia. Gate estendido
(`conditional_paths_do_not_allocate`: mapa BCD + captura + Learn +
Enviar notas + StudioParam criando racks + single de módulo) e
sessões 44.1/48/44.101 kHz: **0 eventos**. Diagnóstico que
funcionou: instrumentar segmentos do teste, depois backtrace no
alocador contador (desarmar ao imprimir).

**P1 RESOLVIDO (13/12, branch `plugin-crash-guard`, item 9):**
guard catch_unwind no process inteiro (`OrbPlugin::process_host`:
collect+áudio+MIDI out, rack e singles pela mesma rota; custo zero no
caminho feliz, `no_alloc` 5/5), activate/filter_state/editor e
serialize/deserialize do estado guardados; panic contido silencia
main+aux, latch até reativação (buffers de evento re-reservados na
main thread), contador atômico + status visível no editor. Bytes
.rbs fora da faixa já estavam clamp/modelados (task-340/341,
OB-29); rede nova: `byte_overrun` 4/4 com cada byte do arquivo em
255 (parse/convert/load/render sem panic) + probe 128/0 e 3000
mutações multibyte, 0 panics. Docs: `docs/plugin.md` §15.
Ressalva: teste exports do single (build aninhado) não rodou —
disk quota da VM, não falha de código. **P1 restante:** 2 falhas player são
teste stale (CC 8/9/10 viraram REVERB_CCS `midi.rs:974` vs teste
`midi.rs:1302`) — corrigir apaga baseline vermelho; `qc.sh` não roda
testes plugin/player e usa fmt estável ≠ CI nightly; sem fuzz/bench/
audit no CI (parser Song::read + render 1 bloco é o fuzz target).

**P2:** resampler buses aux 64 taps f64 × 26 buses ≈86M MAC/s a 48k
(`resample.rs:196-232`; pular tap silencioso/transpor ring; f32 aux =
decisão do dono, não muda corpus); controller/learn block rodam sem
mapa (early-out); dependência morta `orb-cli` no plugin
(`orb-plugin/Cargo.toml:37`); automação sample-accurate opt-in ligada
mas valores lidos 1×/chamada — verificar fatiamento do nice-plug;
contínuos sem smoother (zipper do modelo de bytes; smoother só host
não muda corpus); E-VST-20 repaint de menu sem teste do caminho real.

**Não mexer:** RT standalone (rtrb+triple-buffer+garbage queue),
denormals, smoothing Learn/controladora, timing MIDI com split de
bloco, estado versionado, unsafe concentrado com SAFETY, CI clippy
multi-OS. Não verificado: fatiamento de automação do framework,
fatiamento de automação do framework, código Win/Mac.

## Fuzz + auditoria implementados (item 12, 13/12/2026, branch fuzz-audit-ci)

- `fuzz/` (6 targets: rbs_song, song_json, rbm_mod, controller_map,
  midi_message, samples_aiff_pe) + `fuzz-state/` (plugin_state;
  orb-plugin puxa egui/wgpu — crate separado p/ os outros não pagarem
  o build; cargo-fuzz acha `fuzz/` subindo diretórios, então o script
  usa `--fuzz-dir`). Sementes commitadas em `corpus/<target>/`,
  geradas por `fuzz/examples/gen_seeds.rs`. `scripts/fuzz.sh [seg]
  [target]`, nightly pinado 2026-10-18, max_len 1MiB, timeout 10s.
- CI `.github/workflows/fuzz-audit.yml`: PR/push audit + fuzz 30s/
  target; semanal audit + 10min/target com corpus em cache; crash =
  artefato + job vermelho, timeout-minutes limita.
- `deny.toml` (cargo-deny 0.22: unmaintained/unsound = escopo "all"
  + `-W unmaintained -W unsound` na CLI p/ virar warning; licenças
  OFL-1.1/Ubuntu-font-1.0/CDLA-Permissive-2.0 são dados/fonte) +
  `cargo audit`. Política: vulnerabilidade/yanked/licença fora da
  lista/fonte desconhecida falham; resto avisa. Achou 4 vuln
  (serde_json, url) corrigidas no Cargo.lock.
- qc.sh --full espelha audit+deny+fuzz 30s. Docs: docs/fuzz-audit.md.
- VM: quota de disco estoura com fronts paralelas; target do
  fuzz-state ~1,9G — apagar target dos outros crates antes de rodar.

## Relacionadas

- `qc-reborn-338` — gates.
- `reborn-vst-rust-docs` — VST/Rust.
- `reborn-motor` — motor RT.
- `reborn-erros-acertos` — lições.
