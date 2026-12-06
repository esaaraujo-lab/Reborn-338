# Plano sequencial — Reborn 338

Criado 05/12/2026 21:18, por ordem do Elton: "cria, iterar, corrigir, iterar, deploy e parte pro próximo".

Adaptado 06/12/2026 às skills de dev (ordem do Elton 22:59): 9 skills de dev criadas (`openrb-orb-acid`, `reborn-deploy`, `reborn-motor`, `reborn-ui-arte`, `reborn-docs`, `reborn-qc-gates`, `reborn-como-foi-feito`, `reborn-codigo-master`, `skill-master-desenvolvimento`), master do Reborn agora com 26 skills. Frentes novas reveladas pelas skills estão na seção própria abaixo.

Fonte de verdade de status: ESTE plano. O `state.md` de worktree pode ficar defasado (caso sampler-mix-column) — o que vale é o que está registrado aqui.

## O loop (vale para CADA item)

1. **CRIAR** — a frente implementa na branch dela, commit + push por passo (ordem do Elton, 16:12).
2. **ITERAR** — revisor independente (só leitura) confere o branch contra a ordem ORIGINAL do Elton, com evidência, + QC skill (`qc-reborn-338`).
3. **CORRIGIR** — defeitos do revisor voltam para a frente (quantas voltas precisar).
4. **ITERAR** — re-verificação: gates verdes + revisor MERGE + QC APROVADO.
5. **DEPLOY** — merge no main + push + Pages + verificação ao vivo no site (eu entro e confiro).
6. **PRÓXIMO** — só depois do deploy verificado o próximo item entra na integração.

## Regras da fila

- **Fila única de integração**: um item por vez no main. Dois merges ao mesmo tempo, nunca.
- Nada entra na integração sem revisor MERGE + QC APROVADO.
- Deploy por item, com verificação ao vivo antes do próximo.
- Frente parada sem atividade por mais de 2h: resume ou re-dispatch.
- Se o Elton reprovar no site, o item volta para CORRIGIR — não avança.
- O Elton testa cada deploy no site; o veredito dele é o QC final.
- **Baseline de falhas: 9 + `frame_cost` (10ª, Decide pendente do Elton — subir o teto ou reduzir shapes).** Nenhum item pode crescer essa lista.
- **Gates com VM quieta**: todo item que toca `orb-ui` tem passo explícito de gates com a VM quieta (`CARGO_BUILD_JOBS=1`, um alvo por vez) — a suíte lib morre por SIGTERM sob carga e o `qc.sh --ui` não roda nesta VM.

## A fila (ordem)

1. **Sampler MIX** — CONCLUÍDO. Merge `fc6d30c` no main (23:34), deploy Pages run `47598514193` SUCCESS (headSha `fc6d30c`). Controles 840 (correção do integrador: a fileira antiga tinha 97, não 96). Verificação ao vivo no site em andamento.
2. **Placa da 808** — frente 38ab1847, branch `fix-808-placa`, HEAD `6f413b9`. CONCLUÍDO 22:42, QC APROVADO (placa removida, gates verdes, 9 falhas conhecidas sem crescer). Revisor independente: **MERGE, nenhum defeito (22:44)**. Pronto para integrar na fila. Achado fora do escopo: 2 testes do editor do plugin esperam painel de 4 fileiras (625) e o main já tem 5 (740) — fica para outra frente. Nota do revisor: sem a placa, a direita da 808 (x 367..538) é vazio — fica com o layout-review.
3. **Layout — vazios 909/808** — frente 13b2e499, branch `layout-review-sampler-909`, HEAD `32a86d3`. Trabalhador morreu por drenagem no meio dos gates; o que estava pronto foi commitado. Vazio 1 (909) corrigido pelo espalhamento; Vazio 2 (retângulo preto da 808) CONFIRMADO com medidas. NÃO está pronto: falta re-run da lib + QC + revisor (frente de finalização ad412ff5 lançada 22:57).
3b. **808 preenchimento (Vazio 2)** — frente nova 755cc216, branch sugerida `808-preenchimento-orb`: re-derivar as fileiras da 808 da geometria do ORB na escala 1,224 (steps até 526,4, LEVEL até 520,3), sem reintroduzir a placa. Merge + deploy após pronta.
4. **808 MIX-only** — frente 0093c898, branch `808-skin-acid`, HEAD `5c59060`. CONCLUÍDO 23:25, QC APROVADO (MIX sem DELAY/DIST/PCF/COMP, 827→793 controles, placa via cherry-pick, lib 237/0/1). Revisor independente: **MERGE, nenhum defeito (23:28)**. Pronto para integrar na fila. Nota: contém placa + MIX — rebase após o item 2, manter as asserts mais fortes. Decide: capacidade de FX dedicado da 808 (banda opt-in + RFXD) NÃO removida — só os knobs.
5. **Fundo industrial das 303** — frente 05762979, branch `303-fundo-industrial`, HEAD `1e5b3f3`. CONCLUÍDO 22:14, QC APROVADO. Revisor independente: **MERGE, nenhum defeito (22:17)**. Pronto para integrar na fila (após o sampler).
6. **Kit padrão 11 lanes no sampler** — frente 0eb6ba2a, branch `sampler-default-kit`, HEAD `919f9ab`. CONCLUÍDO 22:34, QC APROVADO. Revisor independente: **MERGE, nenhum defeito (22:36)**. Pronto para integrar (rebase após o merge do sampler, item 1).
7. **Tela cheia sem deformar** — frente 4b50821e, branch `fullscreen-no-deform`, HEAD `df838c3`. CONCLUÍDO 22:56, QC APROVADO (escala uniforme, lib 235/0/1, corpus_golden 4/4). Revisor independente: **MERGE, nenhum defeito (23:01)**. Pronto para integrar na fila. (Prioridade alta, ordem 16:30.)
8. **Bitcrusher + medidores (P0-7/P0-8)** — frente 19636b71, branch `bestofthree-p0-bitcrusher-meters`, 5 commits. Falta rodar os gates com a VM quieta (teste orb-ui `master_window` morto por SIGTERM) → revisor → merge + deploy.
9. **MIDI → patterns** — frente c5458ac1, branch `midi-to-303-patterns`, HEAD `7b7e3e5`. CONCLUÍDO 21:59 (1501 MIDIs, banco 107, demo que toca). QC REPROVADO-incompleto só pelos gates (VM) — rodar gates com VM quieta na integração → revisor → merge + deploy.
10. **MIDI pattern editor — follow-up** — frente f959f212 concluída (WIP `dcc0714`). Falta: corrigir o teste de smart-import (Purgatory 12), remover 2 testes debug, notas de detecção de modo no `state.md`. Depois: revisor → merge + deploy.
11. **MIDI standalone** — branch `midi-standalone` HEAD `2d54b5e`, QC APROVADO. **APROVADO pelo Elton (21:24)** e promovido para logo após o sampler: é o próximo item certificado e pronto, enquanto os itens 2–10 ainda precisam de revisão/trabalho. Integração: merge no main (base `0d7d8ea`, esperar conflitos com o main novo) + deploy.
12. **Best-of-three Fase 2** — P0 na ordem do plano: Tracker, Master Rack, Piano Roll + autoplay, patterns 32/64 + COPY/PASTE/DUP/FOLLOW, arpegiadores, sampler playheads + BPM + markers, WAV stems + master, UP/DN por step, GENERATE melhorado, MIDI clock, CI/Pages. Um por vez, cada um com deploy.
13. **VST3 suite** (5 plugins: 303, 808, 909, sampler + rack completo) → **DJ/Traktor** por último. Extensões vindas das skills de dev: import `.rbs` + export MIDI no VST3 (Yakobo1970/x0x); ligar o kit padrão no plugin (gap do sampler-default-kit — plugin não passa por `App::fresh()`).

## Frentes novas reveladas pelas skills de dev (ordem do Elton 22:59)

Depois da fila, nesta ordem sugerida (o Elton confirma a ordem quando chegar a vez):

14. **Corrigir os 2 testes do editor do plugin** — esperam painel de 4 fileiras (625), main já tem 5 (740). Frente pequena, pode ir a qualquer momento após o item 2.
15. **Manual do usuário** — não existe em nenhum dos 4 repos; frente de docs (base: `plugin_usage.md` + README + docs do Acid).
16. **`docs/composing.md` do upstream** — não existe no Reborn; frente de docs.
17. **Avaliar o ORB-TKR novo do F38 antes do Tracker (P0-1)** — push 06/12 00:11 (displays 7-seg, VU por canal, fullscreen, page-follow, Song view com páginas). O item 12 começa pelo Tracker — avaliar o ORB-TKR primeiro.
18. **Port do WARP/markers do Acid para o sampler** — o rebuild descartou `markers.rs`/`warp.rs`; o Acid tem WARP com 16 anchors + markers + BPM estimate. Conecta com a ideia do loop slicer do Elton (15:38).
19. **LTO no build web** — ORB `edaf3e0`: download 9,4 → 6,7 MB gzip. Melhoria de deploy, fora do plano original.
20. **Web app em retrato + som ao toque** (ORB `a27a17a`, `9d23fe3`) — as frentes web do plano assumem paisagem; retrato muda o fit.
21. **Revisar `skills-from-forks` à luz dos forks novos** — a branch só traz a skill `release` do WebBuild; F38/ORB-web e os 13 repos não-forks dão mais itens.

Registro (sem mudança no plano): a correção "Pitch Black é mod `.rbm`, não skin" confirma a spec da 808 (placa não entra).

## Depois da fila (não entram no loop agora)

- Android offline: retomar, review, release no GitHub com os 2 APKs (online v1.0.2 + offline).
- Skills-from-forks: branch `skills-from-forks` HEAD `0e5fac7`, merge a oferecer (ver item 21 antes).
- Radio (`web-radio-fix`), eng-plan (`eng-plan`), focus (`133a726`), web-front: **rebase + re-gates + re-revisão antes do merge** — têm 40–53 commits de atraso e `state.md` defasados; "verificar e integrar" não basta.
- Loop slicer no sampler (ideia do Elton, 15:38): frente futura, fora da fila (ver item 18).
