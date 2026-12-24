---
name: qc-reborn-338
description: "Certifica que uma tarefa/etapa terminada está de acordo com o roadmap e o plano de implantação, antes de ser reportada como pronta. Usar SEMPRE que terminar uma tarefa — o agente roda esta skill antes de reportar \"pronto\", e o agente principal roda de novo no relatório de conclusão antes de…"
---

# QC Reborn 338

> Fusão de `qc-reborn-338` (certificação/checklist) + `reborn-qc-gates` (comandos/gates) por decisão do dono (13/12/2026); a skill de gates foi apagada e o conteúdo vive aqui.

Certifica que uma tarefa/etapa terminada está de acordo com o roadmap e o plano de implantação, antes de ser reportada como pronta. Usar SEMPRE que terminar uma tarefa — o agente roda esta skill antes de reportar "pronto", e o agente principal roda de novo no relatório de conclusão antes de integrar.

## Fontes (ler antes de certificar)

- `ROADMAP.md` na raiz do repo (marcos, fases, ordem) — `~/workspace/src/OpenRB-338/ROADMAP.md`
- `memory/state.md` (estado atual, decisões, vermelhos conhecidos)
- O plano da tarefa: `memory/t9-rack.md` (T9 modular), `memory/rack-interaction-plano.md` (Módulo 5), `memory/vst3-plano.md` + `memory/vst3-host-pesquisa.md` (T10 host VST3), `memory/vst-plugin-suite-plano.md` (T11 suíte VST), `memory/t10-daw.md`
- Os critérios de aceitação da tarefa (brief do agente / tarefa do backlog)

## Checklist

1. **Roadmap:** o trabalho corresponde ao marco/fase e à ordem do `ROADMAP.md`; nada de fase posterior foi contrabandeado; nada da fase atual ficou faltando.
2. **Plano:** cada critério de aceitação verificado COM EVIDÊNCIA (comando + saída), não afirmado. Um critério sem evidência é um critério não cumprido.
3. **Gates:** `scripts/qc.sh` verde (espelha o CI: fmt nightly pinado `nightly-2026-10-18`, clippy+test do workspace sem `orb-plugin-single`, clippy wasm; `--full` = todos os jobs Linux do CI). Sem baseline vermelho: gate vermelho é defeito a corrigir, não lista a comparar (item 10, 13/12/2026).
4. **Compatibilidade:** músicas antigas byte-idênticas (`corpus_golden` verde); `.rbs` abre no ReBirth comum com os padrões, sem erro; `.rbse` é o contêiner `CAT RBSE` (os mesmos chunks do RB40, outro catálogo — o Reborn aceita, o upstream rejeita com "not an RB40 song"; bloqueio por formato, não DRM, `docs/rbse.md`); um save nunca converte RBSE de volta para RB40 (Save As para `.rbs` é o caminho de volta); sem salvar `.rbs` + `.rbse` lado a lado; ação "Exportar .rbs padrão" existe (RB40, sem os chunks do fork).
5. **Skins:** só a moderna muda, salvo se a tarefa disser o contrário; a clássica fica congelada no `15b3197` (sem fileira de sampler); nada de SVG esticado; erros de rótulo da IA nos mockups NUNCA vão para a tela real; cores da moderna são os hex extraídos do mockup aprovado.
6. **Regras do repo:** um commit por tarefa; assunto `<área>: <o quê>` com no máximo 72 caracteres, sem `#N`; agentes nunca empurram para o main e nunca disparam deploys do Pages; `memory/state.md` atualizado; docs atualizados onde o plano exige.
7. **Sem regressões:** nenhuma falha nova (baseline é zero); nenhum arquivo não commitado deixado para trás (salvo os que a tarefa possui).
8. **Decisões:** qualquer `Decide` registrado em `state.md` com contexto, opções e recomendação — o agente NUNCA decide sozinho o que é do dono.

## Veredito

- **APROVADO:** todos os itens passam com evidência → pode reportar a tarefa como pronta.
- **REPROVADO:** listar cada defeito com arquivo:linha e corrigir antes de reportar. Um reprovado não é reportado como pronto.

## Quando rodar

No fim de CADA tarefa/etapa, antes do relatório de conclusão. Também vale para trabalho feito pelo agente principal: rodar a skill antes de dizer ao dono que algo está pronto.

## Procedimento (ordem de execução)

1. Ler as fontes (roadmap, state, plano, critérios) antes de olhar o diff.
2. Rodar os gates (seção Gates abaixo) e coletar evidência comando+saída de cada critério.
3. Conferir compatibilidade, skins e regras do repo item a item do checklist.
4. Emitir veredito: APROVADO só com tudo evidenciado; REPROVADO lista defeito com arquivo:linha e volta para correção — nunca reportar reprovado como pronto.

## Relacionadas

- `reborn-github-actions` — CI.
- `reborn-rust-dev-correcao` — correção.
- `reborn-erros-acertos` — erros/acertos.
- `reborn-deploy` — deploy.

## Gates — comandos e regras (ex-`reborn-qc-gates`)

## O script de gates

- `scripts/qc.sh` — gate de commit, espelha o CI (`ci.yml`) com os MESMOS comandos: fmt nightly pinado, clippy+test do workspace (sem `orb-plugin-single`), clippy wasm. `--full` = todos os jobs Linux do CI (experimental, singles, orb-cli, wasm builds/renders, plugin validators = Steinberg+pluginval 5 nos 5 bundles; release é 10+extensivo no `release.yml`); `--quick` = iteração (fmt, clippy wasm, engine), NÃO é gate; `--ui` = alias legado do padrão. Escreve `docs/status.json`. Doc: `memory/qc.md` no repo.
- Headers ALSA/X11 existem nesta VM; o muro é quota de disco (targets das frentes) — liberar artefatos da PRÓPRIA worktree (`target/debug/build`, `*.rmeta`) e retomar do cache; nunca apagar target alheio sem ordem.

## Comandos de gate (um por vez, VM quieta)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0
cargo +nightly-2026-10-18 fmt --all --check   # nightly pinado do CI; stable não impõe 100 colunas
cargo clippy --all-targets -- -D warnings
cargo check -p orb-ui
cargo test -p orb-engine --test corpus_golden  # tem que ficar 4/4
cargo test -p rbs
CARGO_BUILD_JOBS=1 cargo test -p orb-ui --lib <alvo>  # suíte lib da UI é a que mais sofre SIGTERM
```

## Sem baseline vermelho (item 10, 13/12/2026)

- **Não há lista de falhas conhecidas.** Gate vermelho = defeito a corrigir (teste stale se corrige para o comportamento provado; defeito real se corrige no código).
- Histórico: as 2 falhas stale do player (`mixer_controls`, `unmapped_*`: CC 8/9/10 viraram reverb sends empacotados), `reserved` (bound pré-spare-Studio/rack-pool), `fallbacks`/`reopen` (ALSA dummy aceita 12345 Hz) e o dead-code wasm `studio_load_bytes` foram corrigidos no branch `qc-ci-alinhado`.

## Muro da VM (limite conhecido, não é defeito do código)

- Builds completos de teste da `orb-ui` são mortos por SIGTERM/SIGKILL sob carga (1,5 CPU compartilhada, ~6 GB RAM). Mitigação: VM quieta, `CARGO_BUILD_JOBS=1`, um alvo por vez, retomar do cache quente.
- **Nunca dois builds cargo em paralelo.**

## Regra do revisor (inegociável)

- O supervisor NUNCA se auto-revisa. Antes de oferecer um merge, um **revisor independente (só leitura)** re-confere o branch contra a **ordem ORIGINAL do dono (as palavras dele)**, COM EVIDÊNCIA, e devolve veredito merge/devolver com os defeitos (arquivo:linha).
- Um agente nunca decide o que a tarefa não resolve — vira uma decisão proposta (`Decide`), não uma escolha dele.
- Nada entra na integração sem revisor MERGE + QC APROVADO.
- **QC valida com a skill de dev (o dono, 06/12/2026 16:53):** o QC
  usa a `skill-master-desenvolvimento` como referência, além desta skill (build, testes, gates). O veredito tem que CITAR a
  skill de dev — não basta a substância dos gates bater com a lista
  dela. Observação de um revisor (06/12/2026, fix do foco): o QC citou
  só a certificação, sem menção à skill de dev — a substância estava
  certa, mas a citação faltou; anotado no `state.md` como observação de
  processo, não defeito.

## Regras de commit e merge

- Um commit por tarefa; assunto `<area>: <what>`, ≤72 caracteres; áreas `engine,player,cli,ui,tools,tests,docs,backlog`; sem `#N`; corpo Change / Result / Testing / `Task: task-NNN` / atribuição.
- Agentes nunca dão push no main e nunca disparam deploys do Pages. Commit + push no branch após cada passo (ordem do dono, 16:12) para não perder progresso se a VM resetar.
- Integração: um item por vez no main → deploy por item → verificação ao vivo no site antes do próximo (ver `memory/plano-sequencial.md`).

## Gate de design QC (item 8, 13/12/2026)

`python3 tools/design_qc.py` (stdlib, sem display): contraste WCAG dos pares
reais de `palette.rs` (texto reprova <4.5:1), menor alvo interativo de
`layout.tsv` calculado em pt nos tamanhos menor/médio/maior pela escala real
do fit, e screenshots validados com `--shots DIR` (captura:
`scripts/design-qc-shots.sh`, Xvfb). Roda em `scripts/qc.sh` (gate `design`)
e no job `design-qc` do CI. Sem baseline vermelho: o piso do menor alvo
(7 unidades, toggles 24×7) é ratchet — só sobe; distância p/ meta WCAG 24 pt
e `SLATE_LINE` <3:1 ficam medidas no relatório como aviso, não normalizadas.
Doc: `docs/design-qc.md` no repo. Fixture ruim prova a falha:
`python3 -m unittest tools/design_qc_test.py`.

