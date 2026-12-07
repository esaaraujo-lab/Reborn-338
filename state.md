# state.md — formato novo só-Reborn: contêiner CAT RBSE

Branch: `rbse-container` (base `0fb500d`).
Worktree: `~/workspace/src/Reborn-338-rbse-container`.
Ordem do Elton (06/12 20:44): "Criar o formato novo" — contêiner novo (ex. CAT RBSE)
que o Reborn aceita e o upstream rejeita. Retomada 06/12 ~21:00 após restart do
runtime interromper a frente antes do commit; o código já estava escrito, sem commit.

## Design (Decide proposto, o QC valida)

- Contêiner = `CAT ` + size + `RBSE` + a MESMA sequência de chunks do RB40.
- Loader aceita RB40 e RBSE e parseia os chunks de forma idêntica
  (`crates/rbs/src/lib.rs`: `Song.container: Container`, `parse` registra o
  contêiner, `write` emite o registrado, `write_as` escreve o outro).
- Writer preserva o contêiner carregado: um save nunca converte RBSE de volta
  para RB40; a extensão do save escolhe (`menu.rs save_to_inner`:
  `.rbse` → RBSE, outra → RB40; Save As para `.rbs` é o caminho de volta).
- Extensão `.rbse`; conversão RB40 → RBSE pelo modelo (parse + write canônico):
  `orb convert --to-rbse IN.rbs -o OUT.rbse`, com re-parse de validação.
- Evidência da premissa em `~/workspace/research_notes/rbse-bloqueio-upstream.md`
  (o `.rbse` antigo, RB40 + chunks do fork, NÃO bloqueava o upstream).
- Bloqueio por formato, não DRM — qualquer um pode ler o código e converter de volta.

## Onde o contêiner aparece

- `rbs`: `Container::{Rb40,Rbse}`, `is_rbse_path`, `of_save_path`, testes novos.
- `orb info`: texto `RBS 4.2 (RBSE container, Reborn only)`; `--json` `"format": "rbse"`.
- `orb web-index`: caminha `.rbs` e `.rbse`; a linha da música traz `"rbse"`.
- `orb-ui` browser: Open/Save lista `rbs`, `rbse`, `rbsx`; drop de `.rbse` abre
  (`web.rs`); `standard_rbs` força RB40 com os chunks do fork removidos.
- Docs: `docs/rbse.md` (novo, o formato) + `docs/web.md` (format `rbse`).

## Progresso

- [x] Revisão do diff inteiro: completo e correto; `compose` clona a base, então
      o `container` sobrevive ao save; `save_to_inner` sobrescreve pela extensão.
- [x] Correção 1 — teste `parse_rejects_what_is_neither_rb40_nor_rbse`
      (`rbs/src/lib.rs`): `b"this is not a song"` morre no `read_chunks`
      (size overrun) antes do check de catálogo; o teste agora usa um chunk
      bem-formado não-catalogo para a mensagem e só exige erro para o lixo.
- [x] Correção 2 — fmt pinado: `webindex.rs`, `convert.rs`, `main.rs` (doc).
- [x] Correção 3 — contagem em `docs/rbse.md`: 64 → 65 músicas na Elton Matic
      (Visceral entrou 06/12 21:02).
- [x] Correção 4 — defeito PRÉ-EXISTENTE na base `0fb500d`, fora do diff:
      `orb-ui/src/collection.rs:833` construía `webindex::Options` sem os campos
      `owner`/`exclude_dirs` (commit `3233e8f`); o alvo lib test nem compilava.
      Fix idêntico ao da frente elton-matic-first (já no main `474384c`):
      `owner: "pingw33n"`, `exclude_dirs: &[]` — o rebase sobre o main novo
      resolve sem conflito.
- [x] Gates (VM carregada, `CARGO_BUILD_JOBS=1`, um alvo por vez):
      `cargo test -p rbs` 43 passed, 0 failed (incl. 2 testes novos de RBSE);
      `cargo test -p orb-cli` 111 passed, 0 failed (incl. 2 testes de convert);
      fmt `nightly-2026-10-18` limpo; clippy `-p rbs -p orb-cli -p orb-ui
      --all-targets -D warnings` limpo; `cargo check -p orb-ui --lib
      --target wasm32-unknown-unknown` limpo (20m38s).
- [x] Verificação de rejeição (empírica, harness avulso `/tmp/rbse-reject`,
      dep por caminho do `rbs` do upstream, checkout do upstream NÃO modificado,
      limpo): upstream rejeita `/tmp/Silent.rbse` com
      "chunk file at offset 0: not an RB40 song"; o mesmo harness aceita o
      `.rbs` original (controle, título "" tempo 140000). `orb info` no
      `.rbse` abre: `RBS 4.1 (RBSE container, Reborn only)`, 140.000 BPM.
- [x] `cargo test -p orb-engine --test corpus_golden`: **4/4** — músicas antigas
      byte-idênticas (o caminho RB40 do parse não mudou, só a mensagem de erro).
- [ ] `cargo test -p orb-ui --lib` NÃO rodado: compilação do binário de teste
      (opt-level 3 + winit/wgpu) ainda em andamento após ~85 min sob carga da VM;
      morto por SIGTERM para não travar a frente — os artefatos ficam no cache e
      o re-run retoma. Evidência de compilação no lugar: clippy `--all-targets`
      (que compila o mesmo alvo de teste, incl. o fix de `collection.rs`) limpo.
- [x] QC (`qc-reborn-338` + `skill-master-desenvolvimento` → `reborn-qc-gates`):
      **APROVADO com ressalvas** — ver abaixo.
- [ ] Commit + push do branch. SEM merge, SEM deploy, SEM converter as 65 músicas
      (a conversão é o passo seguinte, depois do revisor).

## QC — veredito APROVADO com ressalvas (06/12)

- Gates com evidência: rbs 43/0, orb-cli 111/0, corpus_golden 4/4, fmt pinado
  limpo, clippy `-p rbs -p orb-cli -p orb-ui --all-targets -D warnings` limpo,
  wasm lib check limpo. Rejeição empírica: upstream rejeita o `.rbse` com
  "not an RB40 song", controle `.rbs` aceito; `orb info`/`orb convert` ao vivo.
- Ressalva 1: `cargo test -p orb-ui --lib` não rodado (acima); a lista das 9
  falhas conhecidas (+ `frame_cost`) não foi re-verificada nesta frente — o
  revisor/integrador re-roda do cache quente.
- Ressalva 2: `qc-reborn-338` item 4 e `reborn-qc-gates` (compatibilidade)
  ainda descrevem o `.rbse` ANTIGO (".rbse é um `.rbs` válido + chunk extra");
  o design novo (contêiner CAT RBSE) o substitui por ordem do Elton
  (06/12 20:44) — as skills precisam de atualização, não é defeito do código.
  "Exportar .rbs padrão" existe (`standard_rbs`, força RB40).
- Ressalva 3: `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA) — já
  registrado. Skins não tocadas. Um commit por tarefa; assunto ≤72; sem `#N`;
  sem push no main; sem deploy (ordem do brief).
- Observação de processo (regra do `reborn-qc-gates`): o QC cita a skill de
  dev (`skill-master-desenvolvimento` → `reborn-qc-gates`), além da
  `qc-reborn-338` — citação feita aqui.
- Sem `Task: task-NNN` no commit: o brief desta frente não trouxe número de
  tarefa do backlog.

## Notas

- Main andou durante a frente: `0fb500d` → `474384c` (Elton Matic em primeiro
  mergeado 21:49). O branch precisa de rebase no merge; o fix de `collection.rs`
  já está no main, sem conflito esperado.
- `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA) — já registrado.
- QC skill `qc-reborn-338` item 4 ainda descreve o `.rbse` antigo (".rbse é um
  `.rbs` válido + chunk extra"); o design novo (contêiner CAT RBSE) o substitui
  por ordem do Elton (06/12 20:44) — caveat do QC, não defeito.
- Restart do runtime no meio da frente matou o 1º `cargo clippy` sem deixar
  resultado (log vazio); re-rodado do zero e passou.
