# Plano sequencial — Reborn 338

Criado 05/12/2026 21:18, por ordem do Elton: "cria, iterar, corrigir, iterar, deploy e parte pro próximo".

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

## A fila (ordem)

1. **Sampler MIX** — EM ANDAMENTO. Integração 58245d7b (rebase + merge + deploy), branch `sampler-mix-column` HEAD `bde7af0`, revisor MERGE, QC APROVADO.
2. **Placa da 808** — frente 38ab1847, branch `fix-808-placa`, HEAD `6f413b9`. CONCLUÍDO 22:42, QC APROVADO (placa removida, gates verdes, 9 falhas conhecidas sem crescer). Revisor independente em andamento — falta o veredito dele, depois merge + deploy. Achado fora do escopo: 2 testes do editor do plugin esperam painel de 4 fileiras (625) e o main já tem 5 (740) — fica para outra frente.
3. **Layout — vazios 909/808** — frente 13b2e499, branch `layout-review-sampler-909`. Vazio da 909 à direita do RC (confirmado no render 21:08) + retângulo preto da 808. Rebase sobre o main novo (808 já sem placa), merge + deploy.
4. **808 MIX-only** — frente 0093c898, branch `808-skin-acid`. Até agora só `state.md`. Ler placa + layout antes de implementar. Merge + deploy.
5. **Fundo industrial das 303** — frente 05762979, branch `303-fundo-industrial`, HEAD `1e5b3f3`. CONCLUÍDO 22:14, QC APROVADO. Revisor independente: **MERGE, nenhum defeito (22:17)**. Pronto para integrar na fila (após o sampler).
6. **Kit padrão 11 lanes no sampler** — frente 0eb6ba2a, branch `sampler-default-kit`, HEAD `919f9ab`. CONCLUÍDO 22:34, QC APROVADO. Revisor independente: **MERGE, nenhum defeito (22:36)**. Pronto para integrar (rebase após o merge do sampler, item 1).
7. **Tela cheia sem deformar** — frente 4b50821e, branch `fullscreen-no-deform`. Merge + deploy. (Prioridade alta, ordem 16:30.)
8. **Bitcrusher + medidores (P0-7/P0-8)** — frente 19636b71, branch `bestofthree-p0-bitcrusher-meters`, 5 commits. Falta rodar os gates com a VM quieta (teste orb-ui `master_window` morto por SIGTERM) → revisor → merge + deploy.
9. **MIDI → patterns** — frente c5458ac1, branch `midi-to-303-patterns`, HEAD `7b7e3e5`. CONCLUÍDO 21:59 (1501 MIDIs, banco 107, demo que toca). QC REPROVADO-incompleto só pelos gates (VM) — rodar gates com VM quieta na integração → revisor → merge + deploy.
10. **MIDI pattern editor — follow-up** — frente f959f212 concluída (WIP `dcc0714`). Falta: corrigir o teste de smart-import (Purgatory 12), remover 2 testes debug, notas de detecção de modo no `state.md`. Depois: revisor → merge + deploy.
11. **MIDI standalone** — branch `midi-standalone` HEAD `2d54b5e`, QC APROVADO. **APROVADO pelo Elton (21:24)** e promovido para logo após o sampler: é o próximo item certificado e pronto, enquanto os itens 2–10 ainda precisam de revisão/trabalho. Integração: merge no main (base `0d7d8ea`, esperar conflitos com o main novo) + deploy.
12. **Best-of-three Fase 2** — P0 na ordem do plano: Tracker, Master Rack, Piano Roll + autoplay, patterns 32/64 + COPY/PASTE/DUP/FOLLOW, arpegiadores, sampler playheads + BPM + markers, WAV stems + master, UP/DN por step, GENERATE melhorado, MIDI clock, CI/Pages. Um por vez, cada um com deploy.
13. **VST3 suite** (5 plugins: 303, 808, 909, sampler + rack completo) → **DJ/Traktor** por último.

## Depois da fila (não entram no loop agora)

- Android offline: retomar, review, release no GitHub com os 2 APKs (online v1.0.2 + offline).
- Skills-from-forks: branch `skills-from-forks` HEAD `0e5fac7`, merge a oferecer.
- Radio (`web-radio-fix`), eng-plan (`eng-plan`), focus (`133a726`): verificar e integrar.
- Loop slicer no sampler (ideia do Elton, 15:38): frente futura, fora da fila.
