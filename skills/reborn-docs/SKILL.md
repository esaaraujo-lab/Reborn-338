---
name: reborn-docs
description: "Onde está cada documento do projeto, e o que existe (e o que NÃO existe) de manual do usuário. Docs são editados como código: um fato novo vai para o documento a que pertence, no mesmo commit do trabalho."
---

# Docs e manual do Reborn 338

Onde está cada documento do projeto, e o que existe (e o que NÃO existe) de manual do usuário. Docs são editados como código: um fato novo vai para o documento a que pertence, no mesmo commit do trabalho.

## Não existe manual do usuário dedicado

- Nenhum dos 4 repos (Reborn, upstream, ORB, Acid) tem um `docs/manual*.md` ou `USER*.md`.
- O mais próximo no Reborn: `docs/plugin_usage.md` (como pilotar o plugin na DAW, também em Help > Plugin Usage) e o `README.md` da raiz (157 linhas, visão geral).
- No Acid, os docs mais próximos de manual são `docs/acid-recall.md`, `docs/studio.md`, `docs/sampler-drums.md`, `docs/midi-controller.md` e `docs/pattern-generator.md`.

## `docs/` do Reborn (1 linha cada)

| Arquivo | O que documenta |
|---|---|
| `building.md` (1606 linhas) | Build, empacotamento, CI, variáveis `ORB_*`, wasm, web, plugin, instaladores, AppImage, landing page. |
| `RBS42.txt` | Formato oficial RBS 4.2 (não é .md). |
| `export_state.md` | Estado do engine no início do export e como o app o pilota. |
| `initial_investigation.md` | Levantamento do engine ReBirth 2.01; `[C]` confirmado, `[G]` chutado. |
| `midi.md` | MIDI no ReBirth 2.01 e no orb (escopo m-7). |
| `standard_midi_mapping.md` | Tabela Standard MIDI Mapping (task-182). |
| `original_bugs.md` | Defeitos do original (o quê, endereços, gatilho, efeito, músicas do corpus, modelo do orb, `[C]`/`[G]`). |
| `plugin.md` | Plugin VST3 (`crates/orb-plugin`). |
| `plugin_usage.md` | Uso do plugin na DAW. |
| `rbm.md` | Mods: container, key table, lookup de samples, recrypt (12.4), kit embutido (13). |
| `rewire.md` | ReWire (TopHat) do original — fora de escopo por enquanto. |
| `skins.md` | Sprites das skins da comunidade (`assets/ui/skins`). |
| `song_json.md` | SONG-JSON: músicas/patterns como JSON editável à mão. |
| `song_load.md` | Carga de `.rbs` → mensagens do motor. |
| `test_machine.md` (+ `docs/test_machine/*.png`) | Máquina de testes e o ReBirth instalado. |
| `ui_spec.md` (+ `docs/ui_spec/*.png`, `docs/ui_app/*.png`) | Spec da UI: painel ReBirth RB-338 2.01. |
| `web.md` | Caminho de áudio do web player (duas instâncias, worklet, página, índice de coleção). |
| `dashboard.html` / `status.json` | Status dos gates (gerado por `scripts/qc.sh`). |

## Docs que só existem no upstream / ORB / Acid

- Upstream: `docs/rewire.md` (igual), `docs/song_json.md`, `docs/composing.md` (como compor músicas que soam bem) — o Reborn não tem `composing.md`.
- ORB: `docs/ui_spec.md` (+ `docs/ui_spec/`), `docs/building.md`, `docs/export_state.md`, `docs/song_load.md` — e o README com as 10 funções.
- Acid: `docs/acid-recall.md`, `docs/studio.md`, `docs/sampler-drums.md`, `docs/midi-controller.md`, `docs/pattern-generator.md`, `docs/graphite.md`, `docs/building.md`, `docs/rbm.md`.

## Regras do repo (`AGENTS.md`)

- **Backlog:** tarefas/milestones vivem em `backlog/` e só mudam via MCP `backlog` ou CLI `backlog` — nunca editar arquivos sob `backlog/` à mão. Decisão = task `Decide: <título>`. Ordem: menor milestone aberto, depois prioridade/ordinal.
- **Um commit por tarefa**; assunto `<area>: <what>`, ≤72 caracteres; áreas `engine,player,cli,ui,tools,tests,docs,backlog`; sem `#N` (só p/ issue/PR do GitHub); corpo na ordem Change / Result / Testing / `Task: task-NNN` / atribuição. Fixes de review amendam o mesmo commit; merge via `git merge --squash`.
- **Reviewer:** `agent-reviewer` (só leitura) revisa toda tarefa antes do merge; o supervisor NUNCA se auto-revisa; re-review retoma a mesma sessão. Agentes nunca dão push no main; só o supervisor pusha e roda `backlog doctor`.
- **ROADMAP.md fases (§6):** 1 Skin (em andamento) → 2 Flags (concluída 04/12) → 3 Fit web/rádio (concluída 04/12) → 4 Rack motor → 5 Rack UI → 6 Host VST3 (T10) → 7 Suíte de plugins (T11) → 8 Infra → 9 Android (por último).

## Planos do Reborn (`memory/`)

- `ROADMAP.md` (raiz) — fases e ordem. `memory/plano-sequencial.md` — fila sequencial atual (loop criar → iterar → corrigir → iterar → deploy → próximo). `memory/state.md` — log corrido, estado e decisões.
- Planos por frente: `sampler-909-plano.md`, `t8-sampler.md`, `t10-daw.md`, `t9-rack.md`, `rack-interaction-plano.md`, `vst3-plano.md`, `vst3-host-pesquisa.md`, `vst-plugin-suite-plano.md`, `orb-303-clone-plano.md`, `orb-808-909-clone-plano.md`, `orb-338x-features-plano.md` (+ `parte2`), `skin-topo-plano.md`, `deploy.md`, `qc.md`.

## Relacionadas

- `reborn-codigo-master` — código.
- `reborn-como-foi-feito` — histórico.
- `openrb-orb-acid` — codebases.
