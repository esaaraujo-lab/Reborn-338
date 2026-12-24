---
name: reborn-erros-acertos
description: "Skill VIVA do que o projeto já aprendeu — os padrões que deram certo e os erros que não podem se repetir — alimentada no desenvolvimento constante. Criada por ordem do dono (10/12/2026 00:18): \"Uma skill de erro a acerto o que funcionou e o que não que vai sendo alimentada no desenvolvimento…"
---

# Erros e Acertos — Reborn 338 (o que funcionou e o que não funcionou)

Skill VIVA do que o projeto já aprendeu — os padrões que deram certo e os erros que não podem se repetir — alimentada no desenvolvimento constante. Criada por ordem do dono (10/12/2026 00:18): "Uma skill de erro a acerto o que funcionou e o que não que vai sendo alimentada no desenvolvimento constante".

**Toda entrada aqui veio do histórico real do projeto** — MEMORY.md, plano de ação, AGENTS.md, skills de dev/QC e relatórios em `~/workspace/tools/`. Nada aqui é lição inventada: cada entrada cita a evidência (arquivo, commit, relatório, data). Se uma entrada não tiver evidência, ela não entra.

**Como usar esta skill:** antes de começar qualquer frente, lê a seção da área que vai mexer e confere se o erro que você está prestes a cometer já está listado aqui. Ao terminar uma frente, registra a lição nova (§1) ANTES de reportar "pronto". Quando uma regra desta skill conflitar com o que você ia fazer, a regra vence — ela já foi paga com tempo perdido.

**Status das entradas:** ✅ FUNCIONOU (padrão que deu certo — repetir) · ❌ NÃO FUNCIONOU (erro — não repetir; a regra diz o que fazer em vez disso) · ⏳ ABERTO (pendente de decisão, de correção ou de verificação — não é lição fechada, é um lembrete com dono).

## 1. O processo de alimentação (skill viva)

Esta skill só vale se for alimentada. O processo é parte do trabalho, não um "depois".

### 1.1 Quando registrar (gatilhos)

Registra uma entrada nova sempre que acontecer um destes:

1. **Toda frente que termina** — com merge ou sem merge. O que funcionou no fluxo dela e o que travou.
2. **Todo veredito de revisor (MERGE ou DEVOLVER) e de QC (PASS ou REPROVADO)** — o veredito em si é uma lição: o que o revisor achou que a frente não viu.
3. **Toda falha, regressão ou beco sem saída** — incluindo falhas de ferramenta, de VM e de navegador.
4. **Todo número ou método que se provou artefato** — um número cru de script que não sobreviveu à validação (ex.: E-MOD-04), um método descartado (ex.: E-MOD-03).
5. **Toda ordem do dono que muda um processo** — a ordem vira regra aqui, com a citação original.
6. **Todo bloqueio** — permissão, acesso, disco, API, conta — e como foi contornado (ou por que não foi).

### 1.2 Registrar ANTES de reportar "pronto"

**A atualização desta skill faz parte de terminar o trabalho.** O agente registra a lição aqui e só depois escreve o relatório de conclusão. O QC (`qc-reborn-338`) passa a incluir o item: "a lição desta frente foi registrada em `reborn-erros-acertos`?" — uma frente sem lição registrada ou sem dizer explicitamente "não houve lição nova" não está pronta.

### 1.3 Formato de uma entrada

```markdown
### E-<ÁREA>-NN — Título curto (✅ FUNCIONOU / ❌ NÃO FUNCIONOU / ⏳ ABERTO)
**O que aconteceu:** o que foi tentado, o que aconteceu de fato, com números e datas.
**A regra que fica:** o que fazer (ou não fazer) da próxima vez — em uma frase, imperativa.
**Evidência:** arquivo:linha, commit, relatório ou entrada de MEMORY.md — onde conferir.
```

- **IDs:** `E-<ÁREA>-NN`, sequencial por área. Áreas: `REV` revisão/QC · `ENG` motor · `VST` plugins · `WEB` webapp · `MOD` mods/samples · `SKL` skills/memória · `BKP` backup/Drive/GitHub · `VM` VM/processos.
- **Uma entrada, uma lição.** Se a lição tem duas partes (ex.: o erro e o fix), são duas entradas ligadas (a do erro cita a do fix).
- **Números, não adjetivos.** "Gates levam ~2h14m" vale; "gates demoram muito" não vale.

### 1.4 Onde registrar

- **Nesta skill, na seção da área certa.** Esta skill é o índice de lições do projeto.
- **Se a lição pertence a outra skill** (ex.: uma regra de motor vai para `reborn-motor`, uma regra de mod vai para `reborn-criacao-mods-songs`), registra aqui E o detalhe lá, com link cruzado — aqui fica a lição, lá fica o procedimento.
- **Nunca apagar uma entrada.** Uma lição superada ganha o status atualizado + a data da superação, não é apagada — o erro antigo continua ensinando. Append-only, como o MEMORY.md (E-SKL-03).
- **Toda atualização desta skill é espelhada no Drive e no GitHub** (regra permanente de backup, E-BKP-08).

## 2. Revisão e QC — o fluxo que funciona

### E-REV-01 — Revisor independente antes do merge ✅ FUNCIONOU
**O que aconteceu:** a falta deste passo deixou o sampler sem a coluna MIX passar (05/12/2026, lido do upstream). Desde então o supervisor NUNCA se auto-revisa: um revisor independente (só leitura) confere a branch contra a ORDEM ORIGINAL do dono, com evidência, e devolve MERGE ou DEVOLVER com os defeitos (arquivo:linha). No Black Tie o revisor DEVOLVEU com 2 defeitos (D1/D2) que a frente não tinha visto, e o re-revisor deu MERGE com evidência própria.
**A regra que fica:** nenhuma branch mergeia sem revisor independente contra as palavras originais do dono.
**Evidência:** `~/AGENTS.md` ("Revisor independente antes do merge", 05/12/2026); `~/workspace/memory/plano-acao-prioridades.md` item 22 (revisão 20:48, re-revisão 21:45).

### E-REV-02 — Fluxo revisor → QC → merge → deploy → verificação ao vivo, um item por vez ✅ FUNCIONOU
**O que aconteceu:** o fluxo foi seguido no Black Tie (revisão 20:48 → correção → re-revisão 21:45 → QC PASS 21:54 → merge 22:05 → deploy run 48445741912 → verificação ao vivo 22:19) e em F14, 909, transporte creme e mods por estilo — todos com verificação ao vivo OK. O QC valida com a skill de dev (`skill-master-desenvolvimento`) além da `qc-reborn-338`.
**A regra que fica:** um item por vez, na ordem; pular um passo (ex.: merge sem verificação ao vivo) não economiza tempo, transfere o defeito para o dono.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` itens 3, 9, 10, 11, 22; `~/AGENTS.md` ("QC valida com a skill de dev", 06/12/2026).

### E-REV-03 — Sem merges paralelos (exceção só por ordem explícita do dono) ✅ FUNCIONOU
**O que aconteceu:** o Black Tie mergeou em 09/12 22:05 só porque o dono escolheu explicitamente "Merge Black Tie agora", apesar de os plugins serem a primeira prioridade e não haver merges paralelos como regra.
**A regra que fica:** sem merge paralelo; a única exceção é ordem direta do dono naquele momento.
**Evidência:** `~/MEMORY.md` (Black Tie — decisão 22:05).

### E-REV-04 — Verificar com evidência independente, não aceitar os números da frente ✅ FUNCIONOU
**O que aconteceu:** o re-revisor do Black Tie verificou com evidência própria (unpack com o `orb` + áudio medido por autocorrelação/FFT, sem aceitar os números da frente) e confirmou D1 (53,6 Hz medido) e D2 (48,2 Hz medido) corrigidos, escopo exato (diff vs base 169 arquivos, diff vs `692666da` exatamente 36).
**A regra que fica:** quem revisa mede de novo; número de relatório sem re-medição é afirmação, não evidência.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (re-revisão 21:45).

### E-REV-05 — Observações que não bloqueiam vão para lista, não travam o merge ✅ FUNCIONOU
**O que aconteceu:** Psycho Storm e Rage Power (snares mais escuras) e Pulse Crush (a mais fraca, hi5 0,052) foram para a lista de escuta do dono em vez de bloquear o merge; o volume RMS não equalizado virou follow-up, não bloqueador.
**A regra que fica:** observação sem bloqueio vira item de lista com dono e data; não segura o que já está certo.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (re-revisão e QC 21:45/21:54).

### E-REV-06 — Prosa do relatório vs JSON: o JSON é a autoridade ❌ NÃO FUNCIONOU
**O que aconteceu:** o relatório do Black Tie dizia "VERKNIPT 30, BLACKWORKS 25" (das 62 verificadas) enquanto as 47 snares usadas eram 16/16 — imprecisão de redação; o JSON estava consistente (377/377 `novo_md5` distintos, origens 330 banco + 47 Drive).
**A regra que fica:** quando prosa e JSON divergirem, o JSON vence; quem escreve o relatório confere os números da prosa contra o JSON antes de entregar.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (re-revisão 21:45).

### E-REV-07 — O agente nunca decide o que a tarefa não resolve: vira Decide ✅ FUNCIONOU
**O que aconteceu:** o revisor do Black Tie ACEITOU 3 Decides (kicks sem raiz comum — deixar; 47 snares externas — aceitar; 17 `fora_da_tonalidade` + 9 `dois_leads` — deixar para o ouvido do dono) em vez de decidir sozinho. A regra vem do upstream: o agente propõe, não escolhe.
**A regra que fica:** escopo não resolvido vira `Decide:` com contexto, opções e recomendação — nunca uma escolha silenciosa do agente.
**Evidência:** `~/AGENTS.md` ("Revisor independente antes do merge"); `~/workspace/memory/plano-acao-prioridades.md` item 22.

### E-REV-08 — O ouvido do dono é o QC final ✅ FUNCIONOU
**O que aconteceu:** análise de áudio (autocorrelação, flat-top, FFT) decide o que trocar, mas a demo RBS ouvida é o teste — "a análise de áudio não substitui a escuta". As 3 snares da lista de escuta (Pulse Crush, Psycho Storm, Rage Power) são o QC final dos substitutos do Black Tie.
**A regra que fica:** medir para trocar, ouvir para aprovar; nenhum relatório de áudio dispensa a escuta.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §1; `~/workspace/memory/plano-acao-prioridades.md` item 22.

## 3. Motor / engine

### E-ENG-01 — Motor bit-exato: f64, sem FMA, ordem dos operandos preservada ✅ FUNCIONOU
**O que aconteceu:** regra do repo desde o início — o engine usa f64 com pontos exatos de arredondamento f32, sem FMA, ordem dos operandos preservada; mudanças no engine são checadas contra o corpus de referência (`corpus_golden` verde). É o que mantém músicas antigas byte-idênticas.
**A regra que fica:** mexer no engine sem rodar o `corpus_golden` é mexer no escuro.
**Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` checklist item 4; `~/workspace/custom-skills/skill-master-desenvolvimento/SKILL.md` (`reborn-motor`).

### E-ENG-02 — Automação da 707 não existe no app ao vivo ❌ NÃO FUNCIONOU
**O que aconteceu:** a gravação de automação da 707 só existe na frente 707-padrão, ainda não entrada; o app ao vivo ainda tem o sampler, que não grava automação. A correção é trazer a frente 707-padrão para o ar — não tentar "consertar" a automação no sampler.
**A regra que fica:** antes de reportar que um recurso "não funciona", verifica se ele existe no app ao vivo ou só numa frente.
**Evidência:** `~/MEMORY.md:140` (investigação da gravação de automação da 707, 08/12/2026).

### E-ENG-03 — LAST STEP, SCALE e shuffle não gravam por desenho ✅ FUNCIONOU
**O que aconteceu:** LAST STEP, SCALE e shuffle não gravam nem na frente nova da 707 — vivem por pattern, por desenho. Não é bug.
**A regra que fica:** "não grava" nem sempre é defeito — confere se é por desenho antes de abrir frente de correção.
**Evidência:** `~/MEMORY.md:140` (08/12/2026).

### E-ENG-04 — Contêiner CAT RBSE: o Reborn aceita, o upstream rejeita ✅ FUNCIONOU
**O que aconteceu:** o CAT RBSE entrou no main (294be09), deploy Pages 47816153640, verificação ao vivo OK. As 68 músicas da o produtor continuam `.rbs`; a conversão está pendente de atualizar o backup do Drive.
**A regra que fica:** compatibilidade tem dois lados — o que o Reborn aceita e o que o upstream/ReBirth aceita; documenta os dois.
**Evidência:** `~/MEMORY.md:237` (07/12/2026).

### E-ENG-05 — Regressão songjson: a frente não rodou `cargo test -p orb-cli` ❌ NÃO FUNCIONOU
**O que aconteceu:** o merge vst3-lacunas (`e562cb3`) deixou o main vermelho: `songjson the_track_ranges_are_the_loads` — o motor aceita reverb send no ctrl 10 da track 0 (`load.rs:130-131`), mas a tabela JSON `controls(0)` (`json.rs:401-429`) não tem o ctrl 10 (nem 16/22/28). A frente vst3-lacunas não rodou `cargo test -p orb-cli` nas gates dela. Achado pela integração da barra de transporte (09/12 15:57Z), reproduz no main.
**A regra que fica:** as gates da frente cobrem TODOS os pacotes afetados, não só o do diff — um pacote não testado é uma regressão esperando.
**Evidência:** `~/MEMORY.md:271`; `~/workspace/memory/plano-acao-prioridades.md` item 15.

### E-ENG-06 — A ordem das fileiras muda por skin: o registro tem que qualificar o skin ❌ NÃO FUNCIONOU
**O que aconteceu:** a geometria do revisor estava certa para o Modern/base (303-1, 303-2, 808, 909, 707 — a 707 é a última fileira), mas o `state.md` não qualificava o skin — na Classic Modern a ordem é 303-1, 303-2, 707, 808, 909 (a 909 é a última). Verificado no repo (`layout.rs:223-229`, `skin/mod.rs:20-22`).
**A regra que fica:** todo registro de geometria/ordem qualifica o skin; "a ordem é X" sem dizer o skin está errado em 1 de 3 skins.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 9 (09/12 17:26 -03).

### E-ENG-07 — Skin Classic congelada em `15b3197`; só a moderna muda ✅ FUNCIONOU
**O que aconteceu:** regra do QC — a clássica fica congelada (sem fileira de sampler); nada de SVG esticado; as faixas FX creme (F14) e a barra de transporte creme mudaram só Modern e Classic Modern; a Classic ficou intacta nas verificações ao vivo.
**A regra que fica:** tocar na Classic é exceção, não rotina — e quando tocar, dizer explicitamente.
**Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` checklist item 5.

### E-ENG-08 — Erros de rótulo da IA nos mockups NUNCA vão para a tela real ✅ FUNCIONOU
**O que aconteceu:** regra do QC — as cores da moderna são os hex extraídos do mockup aprovado, mas os erros de texto/rótulo que a IA comete nos mockups não entram no produto.
**A regra que fica:** mockup é referência de cor e layout, não de texto — todo texto da tela vem do código, nunca do mockup.
**Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` checklist item 5.

### E-ENG-09 — Retângulo preto da 909: corrigido e verificado ao vivo com ampliação ✅ FUNCIONOU
**O que aconteceu:** o retângulo preto que cobria os knobs RC/CC na Classic Modern foi corrigido (merge `1f595bf`, deploy run 48392462875) e verificado ao vivo em 09/12 17:06–17:12 -03: CC e RC sobre fundo creme claro, RC LEVEL e RC TUNE legíveis (conferido em ampliação), o mesmo no Modern e no Classic; Play responde, Stop volta ao início.
**A regra que fica:** defeito visual se verifica com ampliação, não com captura em tamanho normal — e nas 3 skins.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 9.

### E-ENG-10 — Hero da skin: regenerar do main atual; o render do `panel.svg` não mostra a Modern ao vivo ❌ NÃO FUNCIONOU
**O que aconteceu:** a integração da imagem da skin (hero do rack) precisa de rebase sobre o main atual + REGENERAR a hero do rebasado (para pegar o fix da 909); a hero NÃO mostra as faixas FX creme — limitação conhecida, o render do `panel.svg` não mostra a Modern ao vivo. `og.jpg` e a linha 89 do `index.html` não mudam nessa integração. A integração foi pausada no meio (18:47) e o worktree persiste.
**A regra que fica:** imagem gerada de uma base velha é imagem velha — regenera do main atual; e não promete na imagem o que o render não mostra.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 14.

### E-ENG-11 — Dois `&mut` de elementos distintos de um array através de `self` não compilam (E0499) ❌ NÃO FUNCIONOU
**O que aconteceu:** na masterização (10/12 19:xx -03), `self.sampler_strip.process_stereo(&s, &mut self.sampler_bus.dry[0], &mut self.sampler_bus.dry[1])` falhou com E0499 ("cannot borrow `self.sampler_bus.dry[_]` as mutable more than once") — o borrow checker não divide dois índices literais quando os dois vêm como argumentos da mesma chamada através de `self`.
**A regra que fica:** para passar dois canais de um array como dois `&mut` na mesma chamada, desestrutura antes: `let [l, r] = &mut self.sampler_bus.dry;` e passa `l, r`. O mesmo vale para `self.voice_strips[inst]` com `inst: &usize` (o índice precisa ser `*inst`, não `inst`).
**Evidência:** `cargo check -p orb-engine --lib` na frente `masterizacao-master-bus` (10/12 20:00 -03): E0499 em `studio/mod.rs:376` e E0277 em `frame/mod.rs:1391`, ambos corrigidos sem mudar o comportamento.

### E-ENG-12 — O caminho split dos voice strips só é bit-idêntico se a soma seguir a ordem do render direto ✅ FUNCIONOU
**O que aconteceu:** na masterização, o canal de bateria com voice strip ligada rende em split (cada voz no seu buffer) e depois soma os buffers no bus. A soma é bit-idêntica ao render direto SÓ se (a) o BD (duas vozes, BD A + BD B) acumular no mesmo buffer na mesma ordem e (b) os outputs forem somados na ordem das vozes (BD, SD, LT, MT, HT, RS, CP, CB, OH, CH, CY) — a soma em f64 com `st()` a cada passo equivale à soma f32 direta (as duas arredondam a soma exata para o vizinho mais próximo).
**A regra que fica:** um caminho alternativo de render que "deveria" ser idêntico precisa de um teste com áudio real de bateria (`tests/mastering_identity.rs`: `808_snare`/`808_bass`/`909_bass` bypassados bit-idênticos ao baseline) — e de um teste que PROVA que o strip está no caminho (um HPF 500 Hz no BD muda o áudio), senão a identidade é vacua.
**Evidência:** `crates/orb-engine/tests/mastering_identity.rs` na frente `masterizacao-master-bus` (10/12 20:00 -03).

### E-ENG-13 — O rustfmt nightly reordena `pub mod` em ordem alfabética e colapsa if/else curto ✅ FUNCIONOU
**O que aconteceu:** na masterização (10/12 21:01 -03), `cargo +nightly-2026-10-18 fmt --all --check` reclamou de `pub mod mastering;` em `crates/orb-engine/src/lib.rs` — eu o tinha acrescentado logo após `pub mod bitcrush;`, mas o rustfmt o moveu para depois de `pub mod load;` (posição alfabética) e colapsou if/else de uma linha em `mastering.rs` (`if x.abs() < 1e-18 { 0.0 } else { x }`).
**A regra que fica:** módulo novo entra NA posição alfabética da lista de `pub mod`, não no fim nem junto do módulo que inspirou; e roda `fmt --all` antes de qualquer gate — o check falha por formatação, não por lógica.
**Evidência:** `cargo +nightly-2026-10-18 fmt --all --check` na frente `masterizacao-master-bus` (10/12 21:01 -03): diff em `lib.rs:20/27` e `mastering.rs:36/66/211`; após `fmt --all`, `FMT_CLEAN`.

## 4. Plugins / VST

### E-VST-01 — Gates dos plugins levam ~2h14m: rodar em janela quieta ✅ FUNCIONOU
**O que aconteceu:** as gates finais do `single-303-preta` rodaram 09/12 20:45–22:59 UTC (~2h14m, log `single-303-preta-gates-d08961d.log`); as outras frentes foram pausadas para liberar a VM (a carga estava em 8.35).
**A regra que fica:** gates de plugin são trabalho de janela quieta — pausa as outras frentes, não roda em paralelo.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13.

### E-VST-02 — Testes que assumem o default errado ❌ NÃO FUNCIONOU
**O que aconteceu:** o default virou Song, mas os testes `exports`, `held_notes` (4/4) e `note_mode` (2) assumiam "new instance (note mode, the default)". O fix é setar `Mode::Note` explicitamente nos harnesses — não mudar o comportamento do produto para satisfazer o teste.
**A regra que fica:** quando o default do produto muda, os harnesses têm que declarar o modo explicitamente; teste que depende de default implícito quebra em silêncio na próxima mudança.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13 (gates finais 20:15 -03); `~/MEMORY.md:283`.

### E-VST-03 — `first_note` não resolvido: o default não explica ⏳ ABERTO
**O que aconteceu:** o teste `a_note_at_an_unaligned_realtime_start_sounds_whole` falha com onset 31 frames após o alinhado — e o teste JÁ seta `Mode::Note`, então o default Song não explica. Precisa investigar na base `c71ee8d`. Frente de correção lançada 09/12 20:15 -03.
**A regra que fica:** quando a explicação óbvia não bate com o código do teste, não força a explicação — investiga na base.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13; `~/MEMORY.md:283`.

### E-VST-04 — Parâmetros 119→123 sem atualizar testes nem docs ❌ NÃO FUNCIONOU
**O que aconteceu:** o vst3-lacunas subiu os parâmetros de 119 para 123 sem atualizar os testes nem o `docs/plugin.md` §3 — falharam `continuous` (90,33 vs 86,33), `params` (`the_ids_do_not_change` 119 vs 123), `reaper` e `no_alloc` (2 falhas, exatamente 409 eventos, igual ao baseline). É regressão do merge `e562cb3`, não da frente single-303-preta.
**A regra que fica:** mudar o número de parâmetros = atualizar testes + docs + fixtures NO MESMO commit; contagem de parâmetro é contrato, não detalhe.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 29; `~/MEMORY.md:283`.

### E-VST-05 — Fixtures Reaper nunca regenerados ❌ NÃO FUNCIONOU
**O que aconteceu:** `the_fixtures_are_current` falha porque os fixtures nunca foram regenerados — o diff traz os 4 params reverb-send + o campo "sample" [11] da persistência do LOAD, que já existe na base `c71ee8d`.
**A regra que fica:** fixture desatualizado é falha da frente que mudou o dado, não do teste — regenera o fixture junto com a mudança.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 29.

### E-VST-06 — Texto "VST3" sobrando no fundo da UI do plugin ❌ NÃO FUNCIONOU
**O que aconteceu:** o dono notou em 09/12 21:41 -03: "o plugin fica uma sobra no fundo escrito VST3 na interface do plugins. Remove isso, fica feio." Adendo enviado à frente de correção: achar onde o "VST3" é desenhado no fundo da UI e remover SÓ o leftover — não remover de lugares legítimos (About/menu/docs/nomes de bundle); se for desenhado pelo host, reportar e parar.
**A regra que fica:** texto de debug/leftover na UI é defeito visível — e remover exige distinguir leftover de ocorrência legítima.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13; `~/MEMORY.md:283`.

### E-VST-07 — Tag prematura criada e desfeita ❌ NÃO FUNCIONOU
**O que aconteceu:** a tag `v2026.1209.2232` e o workflow 48421437884 foram criados antes dos plugins estarem corrigidos e depois completamente desfeitos por ordem do dono (workflow cancelado, tag apagada local e remoto, nenhum draft/release, nada publicado).
**A regra que fica:** esperar corrigir tudo antes de lançar a release completa — nenhuma release parcial antes; tag só depois do merge dos plugins corrigidos.
**Evidência:** `~/MEMORY.md:50` (pacotes instaláveis unificados, ordem 09/12).

### E-VST-08 — Instalador unificado: .dmg + NSIS, sem .pkg, top-10 no primeiro abrir ✅ FUNCIONOU
**O que aconteceu:** o instalador unificado ficou pronto no main `8e4a9cb`: Mac `.dmg` (app + 5 bundles VST3 em `VST3/` + README, ad-hoc sem notarização) e Windows NSIS (standalone + 5 plugins VST3, sem assinatura); sem `.pkg` ativo; os 10 mods padrão baixam no primeiro abrir, não embutidos; pipeline exige tag de data (`vYYYY.MMDD.HHMM`); título da release `0.0.1`; workflow cria draft apenas; Linux fora.
**A regra que fica:** o instalador carrega os plugins CORRIGIDOS — build de instalador com plugin velho é retrabalho; e nunca reintroduzir o `.pkg`.
**Evidência:** `~/workspace/plano-instaladores-completos.md`; `~/MEMORY.md:50`.

### E-VST-09 — Links diretos de build expiram: guardar cópia local ⏳ ABERTO
**O que aconteceu:** o build Mac de teste anterior (08/12) tem os bugs que o dono reportou; os links diretos `.pkg` expiram em 2026-12-10 21:42 UTC; as cópias locais estão em `~/workspace/mac-plugin-test/`. Um novo build Mac de teste é devido depois do merge dos plugins corrigidos.
**A regra que fica:** link direto expira — guarda cópia local e nunca promete link permanente ao dono.
**Evidência:** resumo do contexto (build Mac de teste, 08/12/2026).

### E-VST-10 — Conta Apple Developer sem resposta do dono ⏳ ABERTO
**O que aconteceu:** para assinar de verdade o `.dmg` é preciso conta Apple Developer Program (US$ 99/ano) + certificados Developer ID + perfil de notarização. Sem ela, o máximo é ad-hoc sem notarização. o dono não respondeu (Decide D-DW303-2).
**A regra que fica:** não promete assinatura/notarização sem a conta — o teto sem ela é ad-hoc, e isso tem que estar dito.
**Evidência:** `~/MEMORY.md:276` (auditoria DW-303, 09/12 21:42 -03).

### E-VST-11 — Auditoria DW-303: o que dá para copiar e o que não dá ✅ FUNCIONOU
**O que aconteceu:** auditoria só de leitura (420 linhas, `~/workspace/tools/dw-303-auditoria.md`): copiar código GPL-3.0-or-later para projeto GPL-3.0-only É compatível (manter copyright/LICENSE, marcar modificados, cabeçalho origem+licença por arquivo; nome/arte do painel NÃO); núcleo copiável ~4.700 linhas como SEGUNDO motor (não toca `tb303.rs` nem o corpus); scripts de assinatura Mac copiáveis, certificado NÃO; DMG notariza sem `.pkg`. o dono aprovou a cópia do motor como segundo motor (D-DW303-6, 09/12 21:44) — frente na fila, DEPOIS dos plugins/instaladores.
**A regra que fica:** auditar antes de copiar — licença, o que é copiável, o que não é — e nunca copiar arte/nome do painel alheio.
**Evidência:** `~/workspace/tools/dw-303-auditoria.md`; `~/MEMORY.md:276`.

### E-VST-13 — SPECS é uma tabela `const fn`: defaults de curvas runtime precisam ser pré-computados, e `param_ids.txt` é um golden commitado ✅ FUNCIONOU
**O que aconteceu:** na masterização (10/12 20:00 -03), os 167 parâmetros novos (SPECS 123 → 290) têm defaults que são os bytes dos defaults do engine — mas `build()` é `const fn` e não pode chamar `plain_to_byte` (matemática f32 com `ln`/`powf`). Os defaults foram calculados num programinha avulso com a MESMA matemática f32 do `mastering.rs` (rodado com `rustc -O`, fora do cargo) e colados como arrays `const` (`MASTER_BUS_DEFAULTS`/`MACHINE_STRIP_DEFAULTS`/`VOICE_STRIP_DEFAULTS`, switches como 0/1, não 0/127). E `param_ids.txt` (119 linhas commitadas, obsoleto desde o 123) é um golden: o teste `the_ids_do_not_change` falha quando a lista muda e imprime a nova — regenera o arquivo a partir da saída do teste, e atualiza o `assert_eq!(COUNT, 119)` do `the_mode_is_no_host_parameter` para o novo COUNT. Isso FECHA as 2 falhas pré-existentes de `params` do vst3-lacunas (item 29).
**A regra que fica:** default de SPECS que vem de curva runtime é pré-computado com a mesma aritmética (f32, não f64 — o arredondamento em .5 difere) e guardado pelo teste `the_defaults_are_the_new_songs_values` (que compara cada default com o `engine_byte` de um engine novo). Adicionar parâmetro = regenerar `param_ids.txt` + atualizar o COUNT do teste.
**Evidência:** `crates/orb-plugin/src/params.rs` (`mastering_spec`, arrays de defaults) e `crates/orb-plugin/tests/param_ids.txt` (290 linhas) na frente `masterizacao-master-bus` (10/12 20:00 -03).

### E-VST-12 — Mixxx é referência de comportamento, não código para copiar ✅ FUNCIONOU
**O que aconteceu:** o Mixxx (GPL-2.0) é referência de comportamento para o Live PA (decks, sync, waveform, crossfader equal-power, Auto DJ) — reimplementar em Rust, não copiar C++ GPL. A regra vale para qualquer projeto externo auditado: só código confirmado malicioso/ofuscado bloqueia a instalação; mera suspeita não bloqueia.
**A regra que fica:** de projeto externo, copia-se comportamento e ideia — código só com licença compatível e atribuição.
**Evidência:** `~/workspace/custom-skills/skill-master-reborn/SKILL.md` §8 (`mixxx`); `~/workspace/custom-skills/mixxx/SKILL.md`.

### E-VST-14 — O plugin reporta latência fixa (64 frames, na ativação): um bloco DSP que adiciona latência NÃO é compensado pelo host ⏳ ABERTO
**O que aconteceu:** na masterização (10/12 20:04 -03), o master bus ligado adiciona 71 amostras de latência (lookahead 65 do limiter + ~6 de group delay do detector true-peak) — mas o plugin reporta 64 frames fixos (`core.rs::latency`, `context.set_latency_samples` uma vez em `lib.rs:311`, na ativação) e não existe caminho de latência dinâmica (`restartComponent(kLatencyChanged)` não aparece em `orb-plugin`). O áudio do Reborn com o bus ligado toca 71 amostras (~1,6 ms) atrasado em relação à compensação do host.
**A regra que fica:** todo bloco DSP com latência precisa entrar na latência reportada ao host — e se a latência muda em runtime (bus liga/desliga), o plugin precisa avisar o host (`restartComponent(kLatencyChanged)`); latência não reportada é desalinhamento silencioso, não erro visível. O `MasterBus::latency_samples()` já existe no engine para alimentar esse caminho.
**Evidência:** `crates/orb-engine/src/mastering.rs::latency_samples` (doc com o follow-up) e `crates/orb-plugin/src/core.rs:979-985` / `lib.rs:311` na frente `masterizacao-master-bus` (10/12 20:04 -03).

### E-VST-15 — Ponteiro cru numa struct do plugin quebra o `Send` do nice-plug (E0277) ❌ NÃO FUNCIONOU
**O que aconteceu:** na saída MIDI ao vivo (10/12 23:45 -03), o scheduler guardava `tracks_ptr: Option<*const LiveTracks>` (a identidade das tracks para detectar rebuild). O `cargo test -p orb-plugin --test midi_out` falhou com 3× E0277: `OrbPlugin` precisa implementar o trait `Plugin` do nice-plug, que exige `Send`, e um ponteiro cru não é `Send` (a cadeia `Option<*const LiveTracks>` → `LiveOut` → `Engine` → `Core` → `OrbPlugin`).
**A regra que fica:** nunca guardar ponteiro cru numa struct que o plugin possui — guardar o endereço como `usize` (`t as *const LiveTracks as usize`), que nunca é dereferenciado e é `Send`.
**Evidência:** `crates/orb-plugin/src/live_out.rs` (frente `plugin-midi-out-live`, 10/12 23:45 -03; fix: `tracks_ptr: Option<usize>`).

### E-VST-16 — Nota que liga e desliga na mesma span do scheduler perde o off ❌ NÃO FUNCIONOU
**O que aconteceu:** na saída MIDI ao vivo (10/12), o `emit_span` processava os offs (das notas já ligadas) ANTES dos ons. Uma nota que começa e termina dentro da mesma span (bloco longo, ex.: 48 ticks no teste) ligava mas nunca desligava: o off não era emitido naquela span, e na próxima o fim já estava antes do início da span (`end >= s` falso), então o off se perdia — a nota ficava presa na DAW. Dois testes unitários (`song_span_emits_on_and_off`, `song_end_emits_the_last_notes`) falharam por isso (lib 65/67).
**A regra que fica:** ao ligar uma nota numa span, se o fim dela está dentro da mesma span, emitir o off ali mesmo e não colocá-la em `active` — o off de uma nota só pode ser adiado para a próxima span se o fim estiver fora desta.
**Evidência:** `crates/orb-plugin/src/live_out.rs::emit_span` (frente `plugin-midi-out-live`, 10/12; fix + ajuste do `seek_flushes_and_restarts`, que esperava só o on; lib 67/67 depois).

### E-VST-17 — "Live == export" inclui as notas de toggle do Master (e o single mantém o Master) ✅ FUNCIONOU
**O que aconteceu:** na saída MIDI ao vivo (10/12), o `build_live_tracks` inicial excluía o Master ("o live manda notas, não toggles"). O teste `live_matches_export_in_song_mode` falhou com 14 eventos a menos (228 live vs 242 export) — exatamente as 7 notas de toggle do Master no canal remoto (ch 16, keys 74–76, tick 0), que o `full_song` escreve. O `full_tracks` sempre retorna 7 faixas ([0] condutor, [1–4] instrumentos, [5] sampler vazio, [6] Master) e o `full_song` com `only` mantém condutor + máquina + Master.
**A regra que fica:** ao comparar live com export, comparar contra o `full_song` inteiro (incluindo o Master) — e ao montar as tracks vivas, incluir o Master (índice 6) no rack e no single, não só os instrumentos.
**Evidência:** `crates/orb-plugin/src/instance.rs::build_live_tracks` e `crates/orb-plugin/src/clip.rs::full_tracks`/`full_song` (frente `plugin-midi-out-live`, 10/12; dump de debug: Master ch=15, 7 notas em tick 0).

### E-VST-18 — Feature no núcleo/rack não está entregue nos singles sem bus + chamada de envio em cada wrapper; supressão silenciosa precisa de estado visível ❌ NÃO FUNCIONOU
**O que aconteceu:** o dono testou o plugin (11/12 01:53 -03) e "quando clico em enviar as notas nada acontece". O diagnóstico achou três silêncios: o Play do painel (preview) suprime o envio por desenho sem aviso, sem música `.rbs` as tracks vazias iam em silêncio, e o contador de eventos recusados nunca aparecia. Mapeando o código para o fix, apareceu o quarto: o wrapper single (`orb-plugin-single`) não declarava `MIDI_OUTPUT` nem chamava o envio — só o rack enviava, embora o fluxo escolhido fosse um single por faixa, cada um com seu "Note Output", e a doc afirmasse isso. O teste `single_303_sends_only_its_channel` passava porque exercita o núcleo (`OrbParams`/core), não o wrapper.
**A regra que fica:** feature implementada no núcleo compartilhado só está entregue quando TODOS os wrappers declaram o bus e chamam o caminho de envio — conferir wrapper a wrapper, com teste da declaração. E todo estado que suprime a saída em silêncio (preview, host parado, sem música, host recusando) aparece na tela com o motivo e a contagem preparada.
**Evidência:** `crates/orb-plugin-single/src/lib.rs` (sem `MIDI_OUTPUT`/envio até a frente `plugin-midi-out-feedback`, 11/12); diagnóstico em `~/workspace/proactivity/plugin-midi-diagnostico/diagnostico-enviar-notas.md`.

### E-VST-19 — Manual fora do repo envelhece e diverge; guia do plugin é `docs/*.md` embutido com `include_str!` ✅ FUNCIONOU
**O que aconteceu:** o manual do Ableton vivia só em `~/workspace/manual-midi-ableton.md` e, quando o dono pediu o tutorial + botão no plugin (11/12 14:54 -03), ele já estava desatualizado: dizia que o botão "Enviar notas p/ faixa" ainda estava sendo implementado e não conhecia a linha de status nem que os singles passaram a enviar de verdade (release v2026.1211.1344). O padrão que já existia no repo resolveu: Help > Plugin Usage embute `docs/plugin_usage.md` com `include_str!` e desenha um subconjunto de Markdown (`plugin_usage::parse`/`draw`), então página e arquivo são um só. O tutorial novo seguiu o mesmo padrão: fonte única `docs/tutorial_ableton.md`, janela rolável reusando `parse`/`draw`, e o manual do workspace virou cópia espelho refrescada, nunca editada à mão.
**A regra que fica:** guia que o plugin mostra mora em `docs/*.md` e entra com `include_str!` — nunca texto duplicado no código nem manual solto fora do repo como fonte. E o MD é escrito dentro do subconjunto desenhado (títulos, parágrafos, listas com um item por linha sem quebra, tabelas, `**bold**`, `` `code` ``): blockquote, link e item de lista quebrado em duas linhas viram texto literal ou parágrafo solto na janela — teste confere a página inteira contra o arquivo.
**Evidência:** `crates/orb-ui/src/plugin_usage.rs` (precedente, task-221); `docs/tutorial_ableton.md` + `crates/orb-ui/src/ableton_tutorial.rs` (frente `plugin-tutorial-ableton`, 11/12).

### E-VST-20 — Teste de host VST3 nesta VM: `vst3-host` + Xvfb + llvmpipe prova o envio; editor morre com panic de texturas ao fechar/interagir ⏳ ABERTO
**O que aconteceu:** o dono sugeriu testar numa DAW web (11/12 14:54 -03); DAW web hospeda WAM, não VST3 nativo. O equivalente executável: harness próprio sobre a crate open-source `vst3-host` 0.11.2 (a mesma de `crates/orb-vst3-host`), bundles Linux debug do main `4b13584` (código da release v2026.1211.1344), música `full_mix.rbs` injetada pelo estado do plugin (JSON do componente, `fields.orb.song` em base64), editor aberto sob Xvfb e toggle ligado por clique sintético X11 no menu File. Sem driver gráfico o editor não abre (`FailedToCreateSurfaceForAnyBackend`): foi preciso instalar `mesa-vulkan-drivers` (llvmpipe) + `libegl1` via apt. Resultado: rack e single 303 declaram o bus de saída "Note Output"; toggle desligado = 0 eventos; host parado com toggle ligado = 0; host tocando: single 126 eventos/8 s (canal 1: 49 on/off, canal 16 Master: 14/14), rack 340 eventos/8 s (canais 1/2: 49/49, 3: 34, 4: 24, 16: 14); Play do painel com host parado toca áudio (pico 0,336) e envia 0, com o status "mas o Play do painel não envia — dê Play no Ableton". Ressalva: a thread do editor panica de forma intermitente neste host (`epaint` "Dropped TexturesDelta with N unapplied deltas") e fechar o editor aborta o processo (`panic in a function that cannot unwind` em `IPlugView::removed`) — não observado no Ableton/Mac, mas também não provado que é só do harness.
**A regra que fica:** para provar envio MIDI do plugin sem DAW, o caminho é `vst3-host` + estado injetado + Xvfb/llvmpipe + clique no menu (o toggle é runtime-only, não vai no estado); DAW web não carrega VST3. E o panic de texturas do editor sob host headless fica registrado como aberto até alguém reproduzir ou descartar num host real.
**Evidência:** harness, logs e screenshots em `~/workspace/scratch-vst3-host-test/` (`inspect-rack.log`, `inspect-single303.log`, `shot-*.png`); bundles em `scratch-vst3-host-test/bundles/` (montados à mão: o bundler do xtask falhou no reflink, "Operation not permitted").

### E-VST-21 — Estado da arte open-source: VST3-only é escopo legítimo; o gargalo é tocar ao vivo e validar/assinar, não trocar de framework ✅ FUNCIONOU
**O que aconteceu:** pesquisa pedida pelo dono (11/12 15:29 -03, "como são desenvolvimento dos plugins opensource hoje em dia?", no contexto de tocar ao vivo com teclado/knobs) cruzou frameworks (JUCE/iPlug2/DPF/nice-plug/clap-wrapper), formatos (VST3/CLAP/AU/LV2/WAM), UI (egui/vizia/iced/webview), MIDI ao vivo (accent/slide/bend/learn/MPE/MIDI 2.0), validadores/CI/assinatura e exemplos (Surge XT, JC-303, Dexed, Cardinal, ChowDSP). Achados que mudam decisão: VST3-only já alcança Ableton/FL/Cubase/Studio One/Bitwig/REAPER (remover CLAP não exclui Bitwig/REAPER/FL; exclusões reais são Logic/AU e Pro Tools/AAX, e nice-plug não gera AU); Program Change bruto não chega de forma confiável em VST3 (pattern/preset tem de ser parâmetro automatizável); pluginval strictness 5 é o gate de compatibilidade reconhecido e ainda roda o validator Steinberg; notarização Mac é decisão econômica (Apple Developer US$ 99/ano) e assinatura Windows OSS realista é SignPath Foundation (Azure Trusted Signing provavelmente inelegível p/ indivíduo no Brasil), sem reputação SmartScreen instantânea.
**A regra que fica:** não reescrever o plugin em outro framework sem ganho nomeado que pague perder motor Rust/egui provados; investir primeiro em convenções de instrumento ao vivo (limiar de accent ajustável, slide legato ~60 ms, bend ±2/±12, mapa CC GM + learn com soft takeover), pluginval 5 como gate e decisões de assinatura do dono — detalhe e fontes em `reborn-plugins-opensource`.
**Evidência:** `~/workspace/custom-skills/reborn-plugins-opensource/SKILL.md` (pesquisa 11/12/2026, fontes citadas por afirmação; comparativo de fabricante concorrente marcado como interessado).


### E-VST-22 — Tutorial de DAW: cada clique conferido contra o manual do host e contra a nossa própria doc ❌ NÃO FUNCIONOU
**O que aconteceu:** o tutorial do Ableton embutido no plugin (frente `plugin-tutorial-ableton`, 11/12) passou nos gates e nos testes de página, mas o revisor independente DEVOLVEU com 4 instruções falsas/incompletas no texto: (1) dizia que dava para separar por canal depois de gravar o rack no Ableton — falso, ele grava tudo no canal 1 e o canal original não fica preservado (e a nossa própria `docs/plugin.md` já dizia isso); (2) mandava armar várias faixas sem o modificador Cmd/Ctrl, que é o que impede desarmar as outras; (3) caminho do In/Out desatualizado para o Live 12 (View > Mixer Controls > In/Out); (4) dizia que o passo a passo servia para Session e Arrangement sem distinguir Arrangement Record de Session Record/slot. Teste de página confere que o texto aparece, não que ele é verdade.
**A regra que fica:** instrução de clique em DAW se escreve conferindo o manual oficial da versão atual do host (menu, modificador, nome do botão) e cruzando com o que a nossa doc já afirma sobre o comportamento — divergência entre tutorial e `docs/plugin.md` é defeito do tutorial até prova em contrário. E tela/modo do host (Session vs Arrangement) se delimita explicitamente no passo a passo.
**Evidência:** devolução do revisor 11/12 15:40 -03 (4 defeitos com linha); correção no amend da branch `plugin-tutorial-ableton`; fontes: manual Ableton Live 12, "Recording New Clips" e "Routing and I/O".

### E-VST-23 — Testar tocar ao vivo no host: CC no locate é sobrescrito pela música; hash de segmentos sequenciais não prova roda ✅ FUNCIONOU
**O que aconteceu:** na frente P0+P1 (11/12), o harness `vst3-host` enviava CC74/CC7 de seção antes de dar Play com reset de posição — o áudio saía byte-idêntico ao plain e parecia que o alias GM não funcionava no host (no teste de integração funcionava). Causa: o locate/load da música reaplica os valores dos knobs da música por cima do CC que caiu no mesmo bloco. Enviando o CC durante a reprodução (como um controlador de verdade), CC74 0 vs 127 e CC7 mudaram o áudio. Segundo erro da mesma rodada: comparar hash de segmentos sequenciais da mesma nota para provar bend/mod — o envelope muda com o tempo, o hash difere de qualquer jeito; a prova é fase fresca por condição, mesmo timing, captura comparável byte a byte (raiz 36 idêntica ao plain, +12 diferente). Terceiro: quota de disco estourou com 47 GB livres no `df` (headroom real ~87 MB) — targets velhos de frentes encerradas somavam dezenas de GB.
**A regra que fica:** evento de controlador em teste de host cai durante a reprodução, nunca no locate; comparação de áudio entre condições exige instância fresca e timing idêntico por condição; e `df` livre não é headroom — quota manda, limpar targets de frentes encerradas antes de builds grandes.
**Evidência:** `~/workspace/scratch-live-host-test/` (live-rack.log → live-rack5.log, live-single3.log), branch `plugin-live-p0-p1`, 11/12/2026.

### E-VST-24 — Parâmetro novo só anexado; caixa de settings substituída inteira apaga automação; edição do painel descartada em silêncio ✅ FUNCIONOU
**O que aconteceu:** na frente P2 (11/12, MIDI Learn + parâmetros Studio + modo automatizável), três armadilhas: (1) `SPECS` é ordem/id permanentes — parâmetro novo só entra anexado no fim (123 → 250), e a branch de masterização parada também expande `SPECS` (123→290) sem commit: o rebase dela tem que anexar depois dos do P2 (COUNT 417) e renumerar os opcodes wire (40 já era LIVE_CONTROL, 41 virou STUDIO_PARAM — ela usa 42/43/44), documentado no `state.md`. (2) `Main::send_studio()` roda após cada Load/activate/restore e substitui as settings do Studio inteiras pela caixa do documento — valor de parâmetro Studio aplicado no build seria apagado pela caixa; a correção é sobrepor os valores atuais dos parâmetros na caixa antes de enviar, com `set` no-op quando as settings já leem como o valor (default e valor da música nunca reescritos pela forma arredondada, rack dedicado só nasce fora do default — corpus byte-idêntico sem automação). (3) Achado mapeando: a caixa `StudioSettings` do painel caía no `PluginPort` e era descartada (`of_command` → `None`) — edição de sampler/FX no painel do plugin nunca chegava ao engine, em silêncio; agora a caixa é diffada contra a anterior e os parâmetros que mudaram são setados pelo host (primeira caixa só baseline; caixa inteira nunca encaminhada, senão apaga automação que o painel não mostra). E o modo virou parâmetro sem quebrar estado antigo porque só a MUDANÇA do valor aplica: parâmetro ausente = default Song, modo salvo governa até automação/seletor mover.
**A regra que fica:** parâmetro de host novo = anexar, nunca renumerar/intercalar, e registrar a reconciliação de qualquer branch parada que também expanda a tabela; caminho que substitui settings inteiras (caixa/box) tem que sobrepor os valores vivos dos parâmetros ou ele apaga automação em silêncio; comando do painel sem destino é defeito silencioso — mapear para onde cada comando do painel vai no plugin antes de declarar um controle "funcionando"; parâmetro que espelha setting do estado só aplica na mudança, para estado antigo carregar como salvo.
**Evidência:** branch `plugin-live-p2` (base `bd32a8a`), `crates/orb-engine/src/studio/param.rs`, `crates/orb-plugin/src/learn.rs`, `tests/learn.rs`, `docs/plugin.md` §3/§5/§8.1, 11/12/2026.

## 5. Webapp

### E-WEB-01 — Fallback de download com âncora `display: none` ❌ NÃO FUNCIONOU
**O que aconteceu:** o fallback de download do webapp usava uma âncora `display: none` (`web.rs:85`) e a removia de forma síncrona logo após o `click()`. Safari e navegadores móveis ignoram clique em link escondido — o download nunca começa, sem erro nenhum. No celular do dono não há picker, então o fallback era o único caminho, e ele entregava nada em silêncio. Resultado percebido: "não salva nem exporta".
**A regra que fica:** nunca disparar download por clique em elemento escondido — link escondido é link ignorado em Safari e no celular.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32 (fix 09/12 23:46 -03, commit `88250fc`).

### E-WEB-02 — Link off-screen + manter no DOM 1 s + status honesto ✅ FUNCIONOU
**O que aconteceu:** o fix (commit `88250fc`, 3 arquivos, +39/−15): link fora da tela (`position: fixed; left: -10000px`), mantido no DOM por 1 s antes de remover (`web.rs` `download()` ~69–113); status honesto em `menu.rs` `web_written()` (~1585–1628): "Downloaded ... (check Downloads)" quando é download, "Saved"/"Exported" só com escrita via handle.
**A regra que fica:** download por link usa link off-screen (não escondido) e fica no DOM tempo suficiente para o navegador processar o clique.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32.

### E-WEB-03 — Status enganoso: "Saved ... (downloaded: the browser's save picker failed)" ❌ NÃO FUNCIONOU
**O que aconteceu:** o `download()` retornava `Ok` sempre que as chamadas DOM davam certo, então o status reportava "Saved ... (downloaded: the browser's save picker failed)" — lê-se como sucesso sem arquivo nenhum. O único sinal de falha estava embutido na mensagem de "sucesso".
**A regra que fica:** o status diz o que REALMENTE aconteceu; sucesso aparente com falha embutida é pior que erro explícito.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32 (diagnóstico ao vivo 23:39 -03).

### E-WEB-04 — Código correto por leitura estática não prova nada: só a reprodução ao vivo decide ✅ FUNCIONOU
**O que aconteceu:** a investigação leu toda a plumbing de salvar/exportar em `8e4a9cb` e estava CORRETA por leitura estática (dispatch, `save()`/`web_save_as()`/`pick_save`, `web_export()` → FLAC por `poll_export`, Blob + âncora, sem CSP) — e funcionava em 2026-11-27. A causa só apareceu na reprodução ao vivo no navegador (browser task, 23:34–23:39 -03): o `showSaveFilePicker` falhava e o fallback não entregava.
**A regra que fica:** "o código está certo" não é diagnóstico — reproduz ao vivo antes de concluir.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32.

### E-WEB-05 — Chrome da VM não inicia por CLI ❌ NÃO FUNCIONOU
**O que aconteceu:** o Chrome da VM (`/opt/meta-chromium/chrome`) não inicia por CLI ("Hatch WebGL domain policy is required for browser startup"); não há `chromium`/`firefox` no PATH; subagente não tem controle de navegador. A reprodução ao vivo precisou de uma browser task do agente pai.
**A regra que fica:** frente que precisa de navegador não tenta abrir o Chrome da VM por CLI — pede browser task ao agente pai.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32 (investigação 23:34 -03).

### E-WEB-06 — `showSaveFilePicker` falhar em headless é artefato, não bug ❌ NÃO FUNCIONOU
**O que aconteceu:** o picker falhou no browser da nuvem porque não há diálogo nativo para exibir em headless — e o código já pula o picker quando a função não existe (Firefox/Safari/celular → download direto), e a chamada roda no mesmo frame do clique (user-activation presente). A hipótese (a) do diagnóstico foi descartada.
**A regra que fica:** falha em ambiente headless não é evidência de falha no navegador real — separa artefato de teste de defeito de produto.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32 (fix 23:46 -03).

### E-WEB-07 — Botão desabilitado no egui não dispara `clicked()`: o "Export clicável" era artefato ❌ NÃO FUNCIONOU
**O que aconteceu:** a browser task relatou "Export Loop as Audio File" esmaecido mas clicável e Song mode que "não alterna" — mas o código está certo: o item é `ui.add_enabled(song_mode && !exporting(), ...)` (`menu.rs:2837`) e o dispatch de `Cmd::Export` tem guarda própria de song mode (`menu.rs:1790`); a exportação observada rodou até o fim, o que exige `song_mode == true` no dispatch. Provável: a task clicou quando estava habilitado ou leu o LED errado.
**A regra que fica:** antes de abrir frente para um defeito observado, confere se o código permite o defeito — observação de teste sem respaldo no código é artefato até prova em contrário.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 32 (fix 23:46 -03).

### E-WEB-08 — Persistência após salvar-e-recarregar não verificada (limite da ferramenta) ⏳ ABERTO
**O que aconteceu:** na verificação da Mix-automação (09/12 14:06–14:17 -03), o Save funcionou (download, título "Untitled*" → "Untitled.rbs"), mas a persistência após salvar-e-recarregar NÃO foi verificada — o navegador não conseguiu subir o arquivo baixado de volta (limite da ferramenta, não falha do produto).
**A regra que fica:** "não verificado" não é "verificado OK" nem "falhou" — registra como pendente com o motivo (ferramenta), não como passado.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 10.

### E-WEB-09 — Contagem de mods: índice ao vivo 845, Refresh List mostrou 836 ⏳ ABERTO
**O que aconteceu:** o índice ao vivo tem 845 mods, mas o "Refresh List" do webapp mostrou 836 (9 a menos). Os 8 arquivos `.RBM` maiúsculos explicam 845 vs 837, não 836. Causa não estabelecida (cache do app ou contagem diferente).
**A regra que fica:** divergência de contagem sem causa é item aberto com dono — não some da lista porque "não bloqueia".
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 11.

### E-WEB-10 — "cannot cache the mod" e "Downloading... 100%" por 15 s+ ✅ FUNCIONOU (resolvido 10/12)
**O que aconteceu:** na verificação ao vivo do Live PA (desktop), o rodapé mostrou "cannot cache the mod (operation not supported on this platform)" e a tela inicial "Downloading... 100%" ficou visível por mais de 15 s antes de sair; os botões A/B da biblioteca não responderam ao clique naquela sessão (o carregamento só funcionou pelos LOADs). Nenhum impediu carregar/tocar.
**Resolução (10/12, frente `live-pa-no-sound-fix`):** a causa raiz era `load_catalog_song` escrevendo o mod baixado no cache em disco (`std::fs`) — no wasm não há filesystem, então o `?` falhava o load inteiro e a instância ficava vazia (reproduzido no navegador 10/12 16:08–16:13: .rbm falha 2x repetível, .rbs carrega). O "não impediu carregar/tocar" da sessão original estava errado: só músicas com o kit Standard carregavam. Fix: `orb_cli::render::load_mod_bytes` (bytes em memória no wasm; cache em disco só no native). Ver E-WEB-12.
**A regra que fica:** sintoma que não impede o uso ainda é sintoma — registra com o contexto da sessão, não descarta porque "funcionou mesmo assim".
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 1.

### E-WEB-11 — Rádio: trocar de estilo trava; fim da música não avança sozinho ⏳ ABERTO
**O que aconteceu:** o dono testou o rádio em 09/12 à tarde: com o primeiro estilo escolhido, o avançar funciona; ao TROCAR o estilo, trava — o screenshot mostra "No song of the collection can be opened" (coleção filtrada vazia ou nenhuma música abre). Segundo bug (22:38): quando a música acaba, o rádio não vai para a próxima sozinho. Frente `radio-next-fix` lançada 09/12 22:11 -03.
**A regra que fica:** bug de rádio se reproduz no caminho completo (estilo → avançar → fim de música), não só no botão — e o fim da fila precisa de comportamento claro, não de ficar parado.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 31.

### E-WEB-12 — `std::fs` no caminho web: o load inteiro falha por causa do cache ✅ FUNCIONOU
**O que aconteceu:** no Live PA web, toda música cujo mod não é o Standard embutido falhava ao carregar — o `load_catalog_song` baixava o mod e tentava escrevê-lo no cache em disco, e no wasm32 `std::fs::create_dir_all`/`write` falha com "operation not supported on this platform"; o `?` propagava e o load inteiro falhava, deixando a instância vazia e silenciosa. Reproduzido ao vivo 10/12 16:08–16:13 (`.rbm` falha 2x repetível; `.rbs` carrega). o dono relatou "não sai som" no PC e no celular.
**A regra que fica:** no caminho web, nada pode depender do filesystem — nem um cache "opcional": se o `?` do `fs` falha o load, o cache não é opcional, é o load. Carregar da memória (os bytes já baixados) é o caminho web; o disco fica só no native. E um teste offline (`both_instances_render_sound`) não prova o caminho do navegador.
**Evidência:** branch `live-pa-no-sound-fix`, `orb_cli::render::load_mod_bytes` + `catalog.rs` (wasm usa bytes, native usa cache); testes `load_mod_bytes_*` em `render.rs`.

### E-WEB-13 — Tempo mestre colapsa para 20 BPM ao carregar (snapshot velho adotado) ✅ FUNCIONOU
**O que aconteceu:** ao carregar uma música no Live PA web, o Tempo mestre caía para 20.0 BPM (o piso) e o Re-sync não restaurava — a 20 BPM a execução é esparsa e parece muda. Reproduzido 10/12 16:08–16:13. Mecanismo: (1) o drain de `frame()` mandava `Command::Tempo(20000)` para instâncias VAZIAS (BPM efetivo 0 → clamp para o piso) desde o primeiro frame, envenenando o motor vazio; (2) ao carregar, o snapshot lido no frame seguinte ainda era do motor antigo (o worklet aplica o Load de forma assíncrona) e `frame()` adotava esses 20 BPM como tempo mestre; (3) o próximo `Tempo(20000)` re-envenenava o motor novo — travado. `Link::follow` já tinha o guarda de staleness (`s.frames > mark && unapplied() == 0`); a adoção do `frame()` não tinha.
**A regra que fica:** nunca adotar o tempo (ou qualquer valor) de um snapshot que pode ser anterior ao load — a geração do snapshot (`tracks_from`/`open_generation`) é o guarda, não o tempo. E nunca mandar comando de tempo para uma instância sem música: o clamp de piso transforma "sem tempo" em "20 BPM" e o 20 BPM vira verdade no motor.
**Evidência:** branch `live-pa-no-sound-fix`, `Link::open_generation` + `Instance.loaded_generation` + gate em `frame()` + skip do drain para instância vazia; teste `loaded_song_keeps_its_tempo` (envenena o motor vazio com 20000, carrega a diag 120 BPM, `frame()` antes do render — fica 120.0, não 20.0).

### E-WEB-14 — eframe web segue o tema do sistema; `Ui` raiz não tem fundo ✅ FUNCIONOU
**O que aconteceu:** no Live PA web, os nomes das faixas estavam invisíveis (texto escuro sobre fundo preto), BPM e filtros de estilo quase ilegíveis — confirmado nos screenshots 10/12 16:08–16:13. Causa: o app desenha direto no `Ui` raiz, que não tem fundo (doc do `App::ui`), e o eframe web segue o `prefers-color-scheme` do sistema — num sistema em modo claro o texto é escuro sobre o fundo escuro `#141518` da página.
**A regra que fica:** app web sem `CentralPanel` precisa pinar o tema (`set_theme(Theme::Dark)` — preferência, não só `set_visuals`, que só mexe no estilo do tema atual e uma mudança de tema do sistema reverteria) E pintar o próprio fundo (`window_fill` no início do `ui()`). Não confiar no fundo da página nem no tema do sistema.
**Evidência:** branch `live-pa-no-sound-fix`, `orb-live/src/app.rs` (`new` + `ui()`); PLAY desabilitado em instância vazia no mesmo commit (Play sem música só renderiza silêncio parecendo "sem som").

### E-WEB-15 — Música nova no rb-songs entra no rádio com estilo null: o dado de estilo é arquivo versionado, não classificação ao vivo ⚠️ PARCIAL
**O que aconteceu:** na análise de todos os RBS por estilo (11/12), o índice ao vivo tinha 23 músicas com estilo null (20 demos Black Tie + 3 originais o produtor, todas tocáveis): o estilo vem de `assets/rbs-styles.json` (catálogo v2 de 06/12 + extra das cópias por SHA), e música adicionada ao rb-songs depois do catálogo não está no arquivo — o `orb web-index` escreve null e o rádio só a alcança em "All styles", mesmo com "hard techno" escrito no USRI. A classificação fresca dos 13.403 arquivos pela regra v2 bateu com o arquivo em tudo, menos essas 23 e as 2 cópias da correção manual do gast.
**A regra que fica:** toda música nova no rb-songs precisa de entrada no `assets/rbs-styles-extra.json` (classificada pela regra vigente) + regeneração do `rbs-styles.json` com `tools/rbs_styles.py` — conferir nulls no índice depois de cada lote de músicas.
**Evidência:** branch `radio-estilos-2026-12-11`; relatório `~/workspace/scratch-radio-estilos/relatorio-radio-estilos.md`; regeneração do arquivo do main reproduzida byte a byte antes da correção.
**Atualização (11/12 noite, proposta aprovada + "catalogar completamente"):** regra v3 em `assets/rbs-styles-overrides.json` (2.196 entradas, gerador recusa override fora de "sem estilo"): pasta Hard Techno Schranz + keyword schranz → hard techno, vocabulário USRI/nome ampliado, packs nomeados, propagação por SHA (mesmos bytes = mesma música, 1.057) e sinal do mod específico (341) — sem estilo no índice 8.237→6.043; resíduo é o sem-sinal de verdade (palavra genérica tipo rave/club/dance não classifica). Sorteio do rádio agora deduplica por SHA (antes: por linha, cópia pesava em dobro) e a coleção o produtor saiu do rádio por ordem dele (pasta + cópias byte-idênticas fora dela; continua no catálogo/Open). Branch `radio-proposta-2026-12-11` sobre `a6cb4bf`.

## 6. Mods e samples

### E-MOD-01 — `candidate_audio_ok` frouxo deixou layers passarem no slot de kick ❌ NÃO FUNCIONOU
**O que aconteceu:** o revisor do Black Tie achou 2 defeitos, ambos no slot de kick principal, confirmados por 2 métodos + unpack do `.rbm`: D1 `Black Tie - Blood Fire` TR909BD1 ← layer "tail crunch" (fundamental 333,8 Hz, le30-90 = 0,0); D2 `Black Tie - Black Earthquake` TR808BD ← layer "tail top noise" (fundamental 193,8 Hz, le30-90 = 0,0). Causa: o `pick()` prefere a mesma família e o `candidate_audio_ok` para kick era frouxo. Os outros 56 kicks estavam corretos.
**A regra que fica:** predicado de seleção frouxo é defeito que passa em 56 de 58 — valida o predicado contra o pior caso, não contra a média.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (revisão 20:48 -03).

### E-MOD-02 — `candidate_audio_ok` endurecido: kick exige fundamental 30–130 Hz OU le30-90 ≥ 0,1 ✅ FUNCIONOU
**O que aconteceu:** D1 corrigido (`Blood Fire` ← `industrial-kick-17.wav`, 56,1 Hz, le30-90 0,974); D2 corrigido (`Black Earthquake` ← `hardstylekicks-15-160bpm.wav`, 46,0 Hz, le30-90 0,83). Re-checagem nos 58 kicks: só D1/D2 falhavam. Re-revisor mediu D1 53,6 Hz / le30-90 0,965 e D2 48,2 Hz / le30-90 0,929, com evidência independente.
**A regra que fica:** endurecer o predicado E re-checar todos os já trocados — o endurecimento sem re-checagem deixa os antigos passarem.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (correção 21:39, re-revisão 21:45).

### E-MOD-03 — Medir pitch por autocorrelação; FFT e chroma descartados ✅ FUNCIONOU
**O que aconteceu:** na análise DnB, FFT-fundamental e chroma (implementação própria) foram TESTADOS e DESCARTADOS: FFT discorda da autocorrelação em 75%; chroma recupera a tonalidade em só 2/35 (dominada pelo click, não pela fundamental). A autocorrelação foi validada contra nomes de tonalidade inequívocos (`*-f-sharp`, `*-g-sharp`, ~30/35, conf alta).
**A regra que fica:** método de medição se valida contra verdade conhecida antes de virar plano — método não validado gera plano errado.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §1.

### E-MOD-04 — 192/250 fora da tonalidade era artefato da estimativa de raiz ❌ NÃO FUNCIONOU
**O que aconteceu:** os números crus do script original (192/250 fora da tonalidade, 202/250 com choque) eram ARTEFATO da estimativa de raiz (empate no pitch class mais comum). O número real, com teste robusto (existe ALGUMA raiz cuja escala contenha os pitch classes dos 5 riffs, conf ≥ 0,5): 23 mods com problema de pitch.
**A regra que fica:** número cru de script sem validação não vira plano — valida o método antes de anunciar o tamanho do problema.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §1.

### E-MOD-05 — Flags de pico NÃO são confiáveis para clipping: medir flat-top ✅ FUNCIONOU
**O que aconteceu:** o dono tinha razão sobre o clipping: 249/250 mods DnB com samples clipados de verdade (138 distintos, 1.049 slots; ~60% dos riffs). Mas os flags `clips_origin`/`clips` por pico NÃO são confiáveis — os 4 one-shots do core (CH, OH, SD, CC) NÃO são clipados (0 flat-tops; só master alto) e o flag por pico superestima. Método certo: flat-top (≥ 3 amostras consecutivas no máximo = distorção gravada); pico em 0 dBFS sem flat-top = só quente. Usar `dnb-clipping.json`.
**A regra que fica:** clipping se mede por flat-top, não por pico — pico alto sem flat-top é quente, não distorcido.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §4; `~/workspace/memory/plano-acao-prioridades.md` item 23.

### E-MOD-06 — Clipado na origem → TROCA; só quente → ganho ✅ FUNCIONOU
**O que aconteceu:** regra da análise DnB — clipado na origem troca (ganho não desfaz distorção); só alto (pico ≥ 0,99, sem flat-top — 45 distintos) abaixa para o teto com ganho `min(1, 16384/pico)`.
**A regra que fica:** distorção gravada não se corrige com volume — troca o sample; volume só corrige o que está alto.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §4.

### E-MOD-07 — RMS do DnB já é igual ao dos clássicos: não igualar os masters 1.x quentes ✅ FUNCIONOU
**O que aconteceu:** o RMS do DnB JÁ É IGUAL ao dos clássicos (−21,5 vs −21,6); recomendação +1,5 dB no pico (~−5 dBFS). NÃO igualar os 1.x (masters quentes, +6,5 dB estouraria o teto de −6 dBFS).
**A regra que fica:** equalizar volume é comparar com a referência certa — referência errada (master quente) estoura o teto.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §5 (via plano item 23).

### E-MOD-08 — 64,5% dos slots DnB com samples hard techno: tipo certo, estilo errado ❌ NÃO FUNCIONOU
**O que aconteceu:** 7.421/11.500 slots (64,5%) dos mods DnB são samples `ht_*` (hard techno) — mistura de estilos, contra a regra de `reborn-samples`. 3.000 slots 100% HT; só os 11 slots do core são 100% DnB. O TIPO estava certo por construção (dealer por categoria); o problema é ESTILO.
**A regra que fica:** slot correto não basta — o sample tem que ser do estilo do mod; tipo certo com estilo errado ainda é mod errado.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §2.

### E-MOD-09 — 11 one-shots do core em todos os 250 mods por desenho ✅ FUNCIONOU
**O que aconteceu:** os 11 one-shots do core (BD, CH, OH, CP, HT, LT, MT, RS, SD, CC, RC) estão em TODOS os 250 mods DnB por desenho (`DNB_CORE`) — repetição deliberada, não defeito. O que precisa de unicidade são os outros slots (faltam ~10.343 samples únicos novos para zerar a repetição entre mods).
**A regra que fica:** repetição por desenho não é defeito — distingue o que é deliberado do que é acidente antes de "corrigir".
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §3.

### E-MOD-10 — 47 snares externas substituídas por snares do Drive Hard por ordem do dono ✅ FUNCIONOU
**O que aconteceu:** o revisor tinha aceitado as 47 snares externas, mas o dono ordenou (20:56): "Vai no Drive, na pasta de Hard, e pega os snares lá". As 47 foram substituídas por snares da pasta Hard Techno do Drive (id `1uS2u481x7dNXnS0x39K_HGvrG4KQ2ZDM`, 68 subpastas), cada uma única no lote, pico ≤ 16384, validada slot a slot; 0 externas restantes. A ordem incluía a condição: se a pasta não tivesse snares suficientes, a frente reportava e parava — não usava outra fonte em silêncio.
**A regra que fica:** ordem do dono que muda a fonte muda o trabalho — e a condição de parada ("se não tiver, reporta e para") faz parte da ordem.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (adendo 20:56, correção 21:39).

### E-MOD-11 — Inventário da pasta Hard morreu por timeout; o cache parcial salvou ✅ FUNCIONOU / ❌ NÃO FUNCIONOU
**O que aconteceu:** o inventário da pasta Hard (`hard-inventory.py`) morreu com timeout de 120 s numa chamada da API do Drive, após ~36 min rodando — não escreveu o `hard-drive-inventory.json` final. Mas o cache parcial (506 entradas) estava preservado e foi dele que saíram as 62 snares verificadas.
**A regra que fica:** inventário longo grava cache parcial e retoma dele; nunca depender de uma única varredura longa sem checkpoint.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (correção 21:39).

### E-MOD-12 — `aifc` falha em AIFF antigo: leitor manual validado byte-a-byte ✅ FUNCIONOU
**O que aconteceu:** o Python `aifc` falha em AIFF antigo (COMM de 12 bytes, taxa 80-bit truncada) — um leitor manual foi escrito e validado byte-a-byte contra o `aifc` na análise Orbit/PBE/Techno.
**A regra que fica:** biblioteca padrão que falha em formato antigo não é motivo para parar — escreve o leitor mínimo e valida contra a biblioteca nos casos que ela cobre.
**Evidência:** `~/workspace/tools/mods-o dono-matic/orbit-pbe-techno-relatorio.md` §2.

### E-MOD-13 — Ressalvas do classificador documentadas junto com as tabelas ✅ FUNCIONOU
**O que aconteceu:** o relatório Orbit/PBE/Techno documenta as ressalvas do classificador: kick 808/909 longo e afinado mede como "sub/bass" (artefato, NÃO é erro de slot); tom/snare "fora de escala" é ressonância de tambor, não nota melódica (evidência mais fraca); rim de 0,03 s não cabe na janela de análise (2048 samples); "hat_closed" em slot SDN é burst de ruído (o slot SDN é "snare com ruído" por desenho).
**A regra que fica:** tabela de análise sem as ressalvas do classificador vira acusação falsa — as ressalvas viajam junto com os números.
**Evidência:** `~/workspace/tools/mods-o dono-matic/orbit-pbe-techno-relatorio.md` §2.

### E-MOD-14 — Sufixo `_F` da Zenhiser é letra de variante, não tonalidade ❌ NÃO FUNCIONOU
**O que aconteceu:** os sufixos `_F` dos samples Zenhiser foram interpretados como tonalidade F — são letra de variante.
**A regra que fica:** convenção de nome de pacote não é dado musical — confirma o que o sufixo significa antes de usá-lo como tonalidade.
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-harmonia-relatorio.md` §1.

### E-MOD-15 — Originais 1998 intocados; repetição deliberada não se "corrige" ✅ FUNCIONOU
**O que aconteceu:** o dono decidiu (20:05): "esses MoDs originais mantém" — corrigir só as versões 2.0. O mkII precisa de substituto próprio para o `TR808HC` clipado (não corrigir o original na fonte). E a repetição N1–N4 e SDN1–3 nos originais 1998 era deliberada — não é defeito.
**A regra que fica:** original histórico não se toca; e repetição deliberada do original não é bug para corrigir.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (decisão 20:05); `~/workspace/tools/mods-o dono-matic/orbit-pbe-techno-relatorio.md` §7 (via resumo).

### E-MOD-16 — Mover v1 para Rebirth 1.0 com o impacto medido antes ✅ FUNCIONOU
**O que aconteceu:** 60 mods `(1.x)` movidos por `git mv` para `mods/Rebirth 1.0/` (renames puros, conteúdo intacto, commit `bc124f7`, branch `reorganiza-rebirth-1.0`). Impacto medido: 502 músicas referenciam SÓ mods v1 e vão cair no fallback Standard; músicas sem variante sobem de 4.291 para 4.793. E o deep-scan só entra junto com a exclusão da Rebirth 1.0 — sem ela, os 60 v1 reaparecem.
**A regra que fica:** mover com o impacto medido antes, não depois — e migração que depende de exclusão só vai ao ar junto com a exclusão.
**Evidência:** `~/MEMORY.md:280-282`; `~/workspace/memory/plano-acao-prioridades.md` item 27.

### E-MOD-17 — Categorizar por ORIGEM, não por estilo ✅ FUNCIONOU
**O que aconteceu:** a proposta de pastas (242 linhas, `proposta-pastas-mods.md`) categoriza por ORIGEM porque estilo cobre só 470/845 e deixaria 375 em "Sem Estilo"; origem cobre 845/845 (Rebirth 1.0/ 60 + o produtor/Black Tie/ 200 + o produtor/DnB/ 250 + Classicos/ 35 + Comunidade/ 300). O estilo continua como filtro dentro das pastas. Perguntas Q1–Q6 abertas para o dono — não implementar até ele aprovar.
**A regra que fica:** categorizar pelo critério que cobre 100%, não pelo que deixa um terço de fora; proposta antes de implementação.
**Evidência:** `~/MEMORY.md:281`; `~/workspace/tools/mods-o dono-matic/proposta-pastas-mods.md`.

### E-MOD-18 — Estilo só de USRI + nome do arquivo; BPM NÃO atribui estilo ✅ FUNCIONOU
**O que aconteceu:** regra nova do dono (06/12 21:28): o estilo vem só das informações da música (USRI + nome do arquivo); o BPM NÃO atribui estilo (fallback por BPM removido); sem palavra-chave → "Sem Estilo".
**A regra que fica:** estilo é dado da música, não inferência de BPM — fallback que inventa estilo é pior que "Sem Estilo".
**Evidência:** `~/MEMORY.md:249`.

### E-MOD-19 — Clones parciais de rb-mods: NUNCA `git add`, usar `mktree` + `commit-tree` + `update-ref` ✅ FUNCIONOU
**O que aconteceu:** clones parciais (blob:none) de rb-mods não recebem `git add -A`, `git add .` nem `git commit -a` — o procedimento estabelecido é `git mktree --missing` + `commit-tree` + `update-ref`, sem tocar o working tree (ver `commit_blacktie_harmonia_v2.sh:6-7`).
**A regra que fica:** em clone parcial, `git add` é proibido — o commit se constrói por árvore, não pelo working tree.
**Evidência:** `~/workspace/tools/mods-o dono-matic/commit_blacktie_harmonia_v2.sh:6-7,105-106,128-129`.

### E-MOD-20 — Python para análise de mods ✅ FUNCIONOU
**O que aconteceu:** as análises de harmonia, clipping e volume dos mods são scripts Python em `~/workspace/tools/mods-o dono-matic/` (autocorrelação, flat-top, unpack com o `orb`, `aifc`/leitor manual) — reproduzíveis, com JSON de detalhe ao lado do relatório.
**A regra que fica:** análise de mod é script + JSON + relatório — nunca só afirmação no chat; o próximo precisa rodar de novo.
**Evidência:** `~/workspace/tools/mods-o dono-matic/` (analyze_pitch.py, fix_blacktie_harmonia_v2.py, dnb-harmonia-relatorio.md, blacktie-harmonia-v2-relatorio.md).

### E-MOD-21 — O módulo `aifc` do Python escreve AIFC; o ReBirth 1.1.0 recusa mods com amostras AIFC ✅ FUNCIONOU
**O que aconteceu:** os 200 mods "Black Tie -" de Hard Techno não abriam no ReBirth 1.1.0 ("The Mod file could not be loaded."), enquanto os 250 DnB abriam. Causa raiz: os passes de correção de ganho (`fix_blacktie_v2.py`, `fix_blacktie_v3.py`, `fix_blacktie_harmonia_v2.py` `gain_aiff()`, `apply_hard_snares.py`) reescreviam amostras com `aifc.open(dst, 'wb')` — o módulo `aifc` escreve FORM "AIFC" + FVER + COMM estendida (38 bytes, "NONE"), não AIFF puro. Varredura dos 845 mods: exatamente os 200 Hard Techno tinham AIFC (1.383 amostras); 0 DnB. O cache `aiff-cache` (ffmpeg) tinha 0 AIFC. O leitor AIFF do ReBirth 1.1.0 é mais estrito que o da DLL 2.01 (que nunca compara o FORM type) e recusa AIFC.
**A regra que fica:** amostra de mod é AIFF puro, sempre — nunca escrever amostra com `aifc.open(..., 'wb')` sem converter depois; todo script que reescreve amostra passa por `aifc_to_aiff.convert_file()` (só o cabeçalho muda, o áudio é byte-idêntico). E: varrer AIFC em lote é barato sem descramble — os primeiros 1024 bytes do payload EMBF ficam em claro, então o FORM "AIFC" é legível direto no .rbm.
**Evidência:** frente `hardtechno-aifc-fix` (10/12–11/12): `aifc_to_aiff.py`, `fix_ht_aifc.py` (200/200 OK, 1.383 amostras), commit `84390e58` no branch `hardtechno-aifc-fix` (base `c995c68`); `gain_aiff()` corrigido nos 3 scripts (teste: pico 30000 → ganho 0,5461 → pico 16384, FORM "AIFF").

### E-MOD-22 — AIFF com COMM de 12 bytes (sample rate 80-bit truncado) é variante válida dos 1.x, não defeito ✅ FUNCIONOU
**O que aconteceu:** no scan dos 845 mods (11/12), 1.048 amostras de 48 mods 1.x foram marcadas como "COMM curto" porque o scanner exigia COMM de 18 bytes. Na verdade esses AIFF têm COMM de 12 bytes: canais (2) + frames (4) + sampleSize (2) + sample rate de 4 bytes — os bytes significativos do float 80-bit (ex.: `40 0E AC 44` = 44100; os 6 bytes baixos do float são zero para 44100). O COMM de 12 bytes é a variante que os mods 1.x originais usam; o ReBirth toca esses mods normalmente.
**A regra que fica:** ao ler COMM, aceitar tamanho 12 (rate de 4 bytes, completar com 6 zeros e decodificar como 80-bit) e 18 (rate de 10 bytes); só marcar como ruim o que não for mono/16-bit/44100 depois dessa decodificação. Nunca "corrigir" esses COMM — são originais e funcionam.
**Evidência:** frente `dnb-dups-review` (11/12): `scan_mods.py` (48 mods 1.x, 1.048 amostras COMM 12, todas 44100 após o pad); após a correção do scanner, só 22 amostras ficaram como desvio real (18 estéreo + 4 a 22050 Hz, todas em 1.x, originais intocados por ordem do dono).

### E-MOD-23 — ReBirth 1.1.0 recusa mod duplicado pelo nome INFO; corrigir renomeando o INFO do secundário ✅ FUNCIONOU
**O que aconteceu:** o ReBirth 1.1.0 compara o nome INFO (offset 1003, 64 bytes) com `strcmp` exato e descarta o segundo mod com o mesmo nome ("the same name is already installed"). Varredura dos 845 mods achou 7 grupos com o mesmo nome INFO e mesma versão (BC 1.0.0 = mesma "assinatura"), todos com conteúdo diferente (nenhum par byte-idêntico, então o caso "remove 1" não ocorreu): AXIOM, AlpJunUV, Alpha 2.0, Polar [vx3], Polar [vx], dejenerate, whirlwind (3 arquivos). A correção renomeou o INFO dos 8 secundários no lugar (só o campo do nome, 1–9 bytes, resto byte-idêntico, validado por `orb mod unpack`): o primário (primeiro nome de arquivo por bytes, regra do orb) manteve o nome original.
**A regra que fica:** duplicado = mesmo nome INFO (exato); byte-idêntico → remove 1; diferente com mesmo nome/versão → renomear o INFO do secundário no lugar (campo de 64 bytes, zerar e reescrever), sem renomear o arquivo e sem tocar no primário (as músicas resolvem pelo nome e continuam achando o primário). Verificar que o nome novo não colide com nenhum INFO existente.
**Evidência:** frente `dnb-dups-review` (11/12): `scan_mods.py` (7 grupos, 15 arquivos), `fix_dups.py` (8 renomeados), `validate_fix.py` (unpack idêntico exceto `mod.toml`, 0 duplicados na árvore simulada), commit `e89df67c` no branch `dnb-dups-review` (base `c995c68`, 8 arquivos). Várias músicas referenciam nomes duplicados (AXIOM: 31 caminhos, AlpJunUV: 4 caminhos = 2 músicas, dejenerate: 14 caminhos = 7 músicas; Alpha 2.0, Polar [vx3], Polar [vx] e whirlwind: 0 referências exatas), mas todas resolvem para os primários intocados, então nenhuma quebra. (`Ambitious.rbs` referencia "AXIOM peace", não "AXIOM".)

### E-MOD-24 — `mktree` da raiz lendo o arquivo da árvore de `mods/` põe os 1298 arquivos na raiz; a verificação do diff pega antes do push ✅ FUNCIONOU
**O que aconteceu:** no commit dos duplicados (11/12), o script `commit_dnb_dups.sh` tinha um erro de copiar-colar: a linha do `mktree` da raiz lia `/tmp/dupd-mods-tree-new.txt` (árvore de `mods/`) em vez de `/tmp/dupd-root-tree-new.txt`. O `commit-tree` usou a árvore de `mods/` como raiz e o commit ficou com os 1298 arquivos no nível raiz. A verificação do script (esperava 8 arquivos, achou 1298) abortou antes do `update-ref` e do push; o commit ruim (`7aef4864`) ficou órfão local, nunca empurrado. Corrigido o caminho e refeito: commit `e89df67c`, 8 arquivos.
**A regra que fica:** no procedimento `mktree`/`commit-tree`, conferir o caminho de entrada de cada `mktree` (o da raiz lê o arquivo da raiz, o de `mods/` lê o de `mods/`); e nunca pular a verificação de contagem do diff antes do `update-ref`/push — ela é o guarda que impede um commit errado de subir.
**Evidência:** frente `dnb-dups-review` (11/12): `commit_dnb_dups.sh` (1ª tentativa commit `7aef4864`, 1298 arquivos, abortado na verificação; 2ª tentativa commit `e89df67c`, 8 arquivos, push OK).

### E-MOD-25 — Clone compartilhado do rb-mods muda de HEAD com outra frente; isolar com worktree detached na base ✅ FUNCIONOU
**O que aconteceu:** o clone principal `~/workspace/src/rb-mods` estava no main `c995c68` quando a frente começou, mas o QC do hardtechno (outra frente, concorrente) fez checkout do branch `hardtechno-aifc-fix` nele — o HEAD e o working tree passaram a ter o conteúdo corrigido (0 AIFC), e o primeiro scan leu o conteúdo errado (0 AIFC nos Hard Techno em vez de 1.383). A frente criou um worktree detached em `c995c68` (`~/workspace/src/rb-mods-dnb-dups`) e trabalhou isolada dele; o commit usou o plumbing (`mktree`/`commit-tree`/`update-ref`/push) a partir do worktree.
**A regra que fica:** nunca assumir que o HEAD do clone compartilhado é a base — conferir `git log -1` e o blob de um arquivo conhecido antes de ler o working tree; se outra frente estiver usando o clone, criar um worktree detached na base e trabalhar nele; o plumbing de commit não depende do HEAD, só da base.
**Evidência:** frente `dnb-dups-review` (11/12): clone principal em `84390e5` (branch `hardtechno-aifc-fix`, QC concorrente); worktree `rb-mods-dnb-dups` detached em `c995c68` (845 .rbm, Hard Collision com 9 AIFC confirmados).

### E-MOD-26 — Ler AIFF 16-bit como little-endian gera espectro trocado (tudo vira ruído); AIFF é big-endian ✅ FUNCIONOU
**O que aconteceu:** o `read_audio` de `dnb-measure-v2.py` lia AIFF 16-bit como `'<i2'` (little-endian) — certo para os WAVs do Drive do DnB, errado para AIFF. A primeira medição completa da análise 808 (38.870 registros) saiu com centroide alto e sem pitch: tudo parecia ruído, e a conclusão "Acid Device BD é um ruído sustentado" era artefato do byte swap. Com o leitor correto (`read_aiff_fallback` em `medir_808.py`: big-endian, aceita COMM de 12 bytes e AIFC NONE/sowt/twos), o mesmo BD mede como kick real (f0 49 Hz, conf 0,986, centroide 234).
**A regra que fica:** AIFF é big-endian, sempre; WAV é little-endian — o leitor tem que escolher pelo formato, nunca assumir. Antes de rodar uma medição em massa, validar o leitor num sample conhecido (ex.: um kick tem que medir f0 baixo e centroide baixo); se tudo medir como ruído, suspeitar do byte order antes de qualquer conclusão.
**Evidência:** análise 808 (11/12): primeira medição 38.870 registros com byte swap; re-medição com `read_aiff_fallback` — Alien Birth TR808BD f0 49 Hz conf 0,986; relatório em `~/workspace/tools/mods-o dono-matic/analise-808/relatorio-808.md`.

### E-MOD-27 — Drive voltou a funcionar (11/12), mas `files get` em pasta de Shared Drive dá 404 sem `supportsAllDrives: true` ✅ FUNCIONOU
**O que aconteceu:** o transporte do Drive (`hatch_gws_cli`) estava quebrado desde 10/12 05:26 UTC ("privsep transport failed") e bloqueou o rebuild do DnB. Em 11/12 01:46 -03 o CLI respondeu normalmente. Mas o primeiro teste (`files get` na pasta `dnb` `1EKQTXlZlrqcS_WmbpdPzPOUZUjORdUDz`) retornou 404 "File not found" — a pasta existe, mas está num Shared Drive e a chamada sem `supportsAllDrives: true` não a enxerga. Com `"supportsAllDrives": true` a mesma chamada retornou a pasta corretamente (e a pasta Hard Techno `1uS2u481x7dNXnS0x39K_HGvrG4KQ2ZDM` também).
**A regra que fica:** antes de baixar, testar o CLI com uma chamada curta e `timeout` (o `run_cli` do sync não tem timeout e trava). Toda chamada ao Drive em pasta de Shared Drive leva `"supportsAllDrives": true` (e nas listagens também `"includeItemsFromAllDrives": true); 404 sem esse flag não significa que a pasta sumiu.
**Evidência:** correção dos mods 808 (11/12 01:46 -03): `files get` dnb sem flag → 404; com flag → `{"id": "1EKQTXlZlrqcS_WmbpdPzPOUZUjORdUDz", "name": "dnb"}`; Hard Techno idem.

### E-MOD-28 — Arquivo "longo" no aiff-cache nem sempre é som longo: medir eff_dur, não a duração do arquivo ✅ FUNCIONOU
**O que aconteceu:** para os subs/pads da correção 808, o aiff-cache tinha 421 arquivos de 1,0–4,0 s tonais (pitch medido, prom ≥ 3) — mas a maioria é stab/transiente com cauda de silêncio: `eff_dur` (último instante com RMS > 15% do máx) de ~0,09 s, com o arquivo inteiro medindo 2–3 s. Só 106/421 são de fato sustentados (eff_dur ≥ 1,2 s). O pool final veio dos mods de referência (1.x + comunidade): 291 subs/pads sustentados extraídos dos slots Startup/toms/CP/CB (resumo_slots.json, tipo sub/bass ou pad/synth, 1,5–4,5 s), medidos com `analyze_sample` e deduplicados por md5.
**A regra que fica:** ao escolher sub/pad longo, filtrar por `eff_dur ≥ 1,2 s` (e `dur ≤ 4,5 s`, fora os loops de 6–13 s do cache) — duração do arquivo sozinha não prova sustain. Se o cache não bastar, o pool de referência é a fonte certa: é o timbre-alvo da própria análise.
**Evidência:** correção HT 808 (11/12): `ht-subpad-pool.json` 419 tonais, só 106 com eff_dur ≥ 1,2 s; `extrair_pool_referencia.py` → 291 sustained (49 subs); lote final 296 swaps únicos, dur 1,27–4,42 s, 241/296 na raiz exata do kit.

### E-MOD-29 — O INFO name do mod.toml nem sempre é o nome do arquivo ✅ FUNCIONOU
**O que aconteceu:** na correção HT 808, a checagem "nome do arquivo aparece no mod.toml" falhou em "Black Tie - Pressure Wave.rbm": o INFO name dele é só "Pressure Wave" (sem o prefixo), enquanto a maioria traz "Black Tie - X" — resquício do fix de nomes duplicados (1971b96), que renomeou arquivos. A validação correta é comparar o INFO do original com o do corrigido (unpack dos dois), aceitando as duas formas.
**A regra que fica:** nunca validar INFO contra o nome do arquivo; validar original-vs-corrigido. O nome no `mod.toml` é o que o ReBirth mostra no menu Mods.
**Evidência:** correção HT 808 (11/12): Acid Device INFO "Black Tie - Acid Device" vs Pressure Wave INFO "Pressure Wave"; validação final: 197 mods, INFO idêntico ao original em todos.

### E-MOD-30 — O repo rb-mods tem 837 .rbm no git, não 845 (845 é o índice web) ✅ FUNCIONOU
**O que aconteceu:** o script de commit da correção HT 808 abortou na verificação final porque esperava 845 .rbm (`git ls-tree -r`) e o repo em 1971b96 tem 837 — o "845 mods" dos relatórios é a contagem do índice web, não do `git ls-tree`. O commit já estava criado (a513e41d); bastou corrigir a asserção para 837 e empurrar.
**A regra que fica:** asserções de contagem no commit usam os números do próprio git (`git ls-tree -r <base>`), nunca os do índice web ou de relatórios.
**Evidência:** correção HT 808 (11/12): base 1971b96 `git ls-tree -r --name-only | grep -c '\.rbm$'` = 837; commit a513e41d idem 837; push `mods-correcao-808` OK.

### E-MOD-31 — Desempacotar ~300 mods de referência no /tmp estoura o tmpfs de 512 MB ✅ FUNCIONOU
**O que aconteceu:** o `extrair_pool_referencia.py` desempacotava os mods de referência em `/tmp/ref-unpack` sem limpar entre mods — no meio do trabalho o `orb mod unpack` falhou com "No space left on device" (os error 28). O /tmp é tmpfs de 512 MB (lição já registrada no AGENTS.md, reincidência). A correção foi mover o scratch para `~/workspace/tools/mods-o dono-matic/_work/` e apagar o diretório de cada mod logo após processá-lo.
**A regra que fica:** nada que acumule centenas de MB vai para /tmp — scratch de mods vai para `_work/` no workspace, com limpeza por mod; e o script retoma de onde parou (pool parcial + lista de mods feitos em disco).
**Evidência:** correção HT 808 (11/12): falha em "Metallicon.rbm" por tmpfs cheio; após a mudança, 299 mods processados, pool de 291 arquivos em `ref-pool/` (29 MB).

### E-MOD-32 — Mod original já tem .aif duplicado em slots não trocados: "46 distintos" não vale como verificação ✅ FUNCIONOU
**O que aconteceu:** na correção DnB 808, a verificação "os 46 .aif do mod têm md5 distintos" reprovou 3 mods (Jungle Cinder, Jungle Pulse, Jungle Quartz) — mas a duplicata é pré-existente no original: TR808LT == TR909LT (Cinder), TR808LT == TR909HT (Pulse), TR808HT == TR909HT (Quartz). O rebuild DnB reutilizou o mesmo tom nos slots 808 e 909 em alguns mods; a troca não tinha nada a ver com isso.
**A regra que fica:** verificação de unicidade vale só para os slots trocados (o .aif novo não pode igualar nenhum outro slot do mod); duplicata em slot não trocado é pré-existente, fora do escopo, e não se "corrige" de brinde.
**Evidência:** correção DnB 808 (11/12): 3 mods reprovados à toa; após a correção da asserção, 209/209 processados, 0 erros; validação final independente 0 problemas.

### E-MOD-33 — O pool `hat_closed` tem one-shots rotulados errado (BD/SD/HT/MT/RC/RS/CP) ✅ FUNCIONOU
**O que aconteceu:** em `dnb-pools-v2.json`, 10 das 36 entradas `hat_closed` são caminhos absolutos em `reborn-338-samples/.../one-shots/` (BD.wav, CC.wav, CH.wav, CP.wav, HT.wav, LT.wav, MT.wav, RC.wav, RS.wav, SD.wav) — o classificador rotulou qualquer one-shot curto como `hat_closed`. Usar um deles como closed hat trocaria o CHH por um kick, snare ou tom. Os únicos hats fechados reais do pool são os 24 Zenhiser `hi_hat_closed` (0,34 s).
**A regra que fica:** ao escolher hat do pool, filtrar pelo caminho (`hi_hat_closed` no path), não só pela categoria; categoria do pool não é garantia de timbre.
**Evidência:** correção DnB 808 (11/12): C2 usou os 24 Zenhiser em ciclo determinístico sobre 136 mods; `planejar_correcao_dnb.py` rejeita os 10 rotulados errado.

### E-MOD-34 — Pasta `hihat` do Bluezone não é closed curto; os closed bons estão nos outros packs Hard Techno ✅ FUNCIONOU
**O que aconteceu:** no retoque de variedade dos hats HT (11/12), os 6 hats de `Bluezone.../HTS-aiff/drum-samples/hihat/` mediram 1,068–1,311 s de arquivo (`eff_dur` 0,040–0,210 s; vários com centroide/HF baixos) — não servem como closed curto sem corte. Os hats bons vieram de outros packs de Hard Techno do Drive com pasta explícita de closed one-shot (Vortex Xtasis `Closed Hats`, Beatport Rage `Hat_Closed`, Riemann HT7 `Oneshots/HiHat`, SINEE `DRUM SHOTS/HATS`): 73 candidatos, 44 aprovados com duração < 0,30 s, `eff_dur` 0,03–0,15 s, centroide ≥ 4500 Hz, HF ≥ 0,45 e LF ≤ 0,08.
**A regra que fica:** nome de pasta `hihat` não garante closed curto — medir duração/`eff_dur`/timbre sempre; para variedade HT, buscar primeiro nas pastas explícitas `Closed Hats` dos packs Hard Techno e estratificar o pool por pack (metade curta de cada pack p/ 909 CHH, metade longa p/ 808 CH), em vez de concentrar um slot num pack só.
**Evidência:** `ht_hats_variedade.py` + `ht-hats-manifest.json` (11/12): Bluezone 6/6 rejeitados; pool final 44 hats (22 TR808CH + 22 TR909CHH), validação 135 mods, 0 AIFC, 0 erros.

### E-MOD-35 — WAV de pack pode terminar com o sample do loop após o silêncio; fade-out curto evita clique ✅ FUNCIONOU
**O que aconteceu:** vários closed hats de pack (ex.: Riemann HT7) têm o último sample ≈ o primeiro sample, depois de ~90 ms de silêncio — é o ponto de loop do WAV. Convertido direto p/ AIFF do mod, esse sample isolado viraria um clique no fim do hat. A preparação aplicou fade-out de 2 ms em todos os hats do pool, sem mudar o ataque nem o corpo.
**A regra que fica:** ao converter one-shot de pack p/ sample de mod, conferir o fim do arquivo (últimos samples) e aplicar fade-out curto (2 ms) sempre; pico normalizado não basta se o rabo termina em clique.
**Evidência:** retoque de hats HT (11/12): `RK_HT7_HiHat_02.wav` último sample −0,340 após silêncio; pool preparado com fade-out de 2 ms, pico 16384, validação 0 erros.

### E-MOD-36 — Janela de maior energia não garante sustain; medir corpo (RMS/continuidade) ✅ FUNCIONOU
**O que aconteceu:** na correção DnB 808, os subs/pads foram cortados pela janela de maior energia do riff; 64/282 ficaram com `eff_dur < 1,2 s` (34 abaixo de 1,0 s) — stab com cauda curta. No retoque (11/12), a janela de 1,8 s foi escolhida por sustain (fração ativa + continuidade) e o filtro exigiu `eff_dur ≥ 1,5 s`, fração ativa ≥ 0,85, RMS médio ≥ 1200 e continuidade ≥ 0,55: as 64 reposições fecharam com `eff_dur` 1,8 s, raiz do kit 63/64 medida (+1 pad Am com dominante C) e 282 hashes finais distintos. Os packs Rafal Kulik Synth Vol.4/6/7/8 estavam no Drive mas nunca tinham sido baixados como WAV utilizável (só `.part` de 0 byte local) — baixar os 400 WAVs (768 MB, sem os RARs) destravou o pool.
**A regra que fica:** para sub/pad sustentado, nunca cortar por maior energia; escolher a janela por sustain e filtrar por `eff_dur` + RMS médio + continuidade (cauda quieta passa no `eff_dur` relativo mas não sustenta). Pico: aplicar o teto exato 16384 após o ganho (arredondamento gerava 16385 em 19 swaps).
**Evidência:** retoque DnB (11/12): `plan_retoque.py` + `plano-retoque-dnb-subs.json` em `~/workspace/tools/mods-o dono-matic/_work/retoque-dnb-subs/`; validação 62 mods, 76 slots, 0 AIFC, INFO intacto, pico máx. 16384.

## 7. Skills e memória

### E-SKL-01 — Regra de Ouro: todo aprendizado vira skill ramificada ✅ FUNCIONOU
**O que aconteceu:** regra do dono (06/12/2026): cada aprendizado, descoberta, decisão ou procedimento novo é salvo como skill (ou acrescentado a uma skill existente) no ramo certo — master MiMi separado do master Reborn, e os ramos dentro de cada um. Nada aprendido fica só no chat ou enterrado numa nota.
**A regra que fica:** se foi aprendido, vira skill no ramo dele — o chat esquece, a skill não.
**Evidência:** `~/AGENTS.md` ("Regra de Ouro — skills ramificadas com tudo que aprendermos", 06/12/2026); `~/workspace/custom-skills/skill-master-reborn/SKILL.md`.

### E-SKL-02 — Skills bem delineadas, completas e complexas, conversando entre si ✅ FUNCIONOU
**O que aconteceu:** regra do dono (10/12/2026 00:16): as skills dos projetos devem ser bem delineadas, completas e complexas, e conversar com as outras skills do Reborn (referenciar e ser referenciada, sem duplicar conteúdo). A skill master pode buscar qualquer informação que precisar para atingir o objetivo; tudo que ela pesquisar e for relevante vira uma nova mega skill, e as habilidades já adquiridas são adicionadas a ela. A memória de desenvolvimento registra e carrega essas habilidades.
**A regra que fica:** skill que duplica conteúdo de outra está errada — referencia, não copia; e pesquisa relevante vira skill nova, não nota.
**Evidência:** `~/AGENTS.md` ("Regra das skills", 10/12/2026); `~/workspace/custom-skills/skill-master-reborn/SKILL.md`.

### E-SKL-03 — MEMORY.md é append-only: substituir uma entrada apaga o fato ❌ NÃO FUNCIONOU
**O que aconteceu:** ao registrar um fato novo no MEMORY.md, substituir o texto de uma entrada existente por outro conteúdo apaga o fato antigo — já aconteceu 3 vezes no mesmo dia (Auto Mix, Mixxx, F7) e cada vez foi preciso restaurar. Para atualizar uma entrada, o `old_text` tem que ser a própria entrada que está sendo atualizada, e o `new_text` tem que conter a versão atualizada DELA (não um fato diferente).
**A regra que fica:** fato novo se ANEXA (ancorar na última linha), nunca substitui entrada existente por outro conteúdo.
**Evidência:** `~/AGENTS.md` ("MEMORY.md — adicionar entradas sem apagar as existentes", 09/12/2026).

### E-SKL-04 — Contagem do master errada: conferir ao registrar skill nova ❌ NÃO FUNCIONOU
**O que aconteceu:** a frente de expansão Techno/Hard corrigiu a contagem do master (60 → 59) — contava `ia-drum-and-bass` duas vezes. O mesmo tipo de erro reaparece quando uma skill nova entra e só a linha dela é atualizada.
**A regra que fica:** ao registrar skill nova, confere a contagem do master (e do INDICE-SISTEMA.md) — número de skill é dado, não enfeite.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 22 (expansão Techno/Hard concluída 20:12 -03).

### E-SKL-05 — Reorganização das skills com backup e changelog ✅ FUNCIONOU
**O que aconteceu:** reorganização das skills em 03/12/2026, executada por coordenador com 3 auditores — backup em `~/workspace/custom-skills-backup-2026-12-03/`, 28 arquivos alterados, changelog em `~/workspace/custom-skills/REORGANIZACAO-2026-12-03.md`; dados desatualizados corrigidos (105→103 perfumes, 44/61→43/60).
**A regra que fica:** reorganização em massa tem backup antes, auditoria e changelog — nunca mexe em 28 arquivos sem volta.
**Evidência:** `~/MEMORY.md` (reorganização das skills, 03/12/2026).

### E-SKL-06 — Economia de tokens ✅ FUNCIONOU
**O que aconteceu:** regra permanente do dono (04/12/2026): respostas curtas, sem repetir o que já foi dito; ler arquivos só quando necessário, e só o trecho (grep/head/tail), nunca o arquivo inteiro de novo; não reler o estado dos agentes a cada turno; briefs de agentes curtos (só o essencial + referência ao plano/skill); agentes com saída curta (só o essencial, commitar cedo); nunca repetir comando que falhou sem mudar nada.
**A regra que fica:** token gasto sem necessidade é tempo do dono gasto sem necessidade.
**Evidência:** `~/AGENTS.md` ("Economia de tokens", 04/12/2026).

### E-SKL-07 — Skill aterrada no código real: o que existe e o que falta, com arquivo:linha ✅ FUNCIONOU
**O que aconteceu:** a skill `reborn-masterizacao` (10/12/2026) mapeou o que existe e o que falta no motor com arquivo:linha do código investigado — e declarou explicitamente que nada ali afirma que um bloco DSP já existe. É o modelo de skill de spec: pesquisada, aterrada, com Decides.
**A regra que fica:** skill de spec cita o código que investigou; afirmação sobre o motor sem grep é palpite.
**Evidência:** `~/workspace/custom-skills/reborn-masterizacao/SKILL.md` §8.

## 8. Backup, Drive e GitHub

### E-BKP-01 — /tmp tmpfs de 512 MB estourou no backup ❌ NÃO FUNCIONOU
**O que aconteceu:** o `build_backup.sh` montava a árvore do backup em `mktemp -d` (/tmp, tmpfs de 512 MB). Com renders rodando em paralelo o /tmp encheu e o sync falhou com "No space left on device" (03/12 09:54, exit 120) mesmo com 147 GB livres no disco.
**A regra que fica:** nada que acumule centenas de MB vai para /tmp — renders e staging usam o workspace.
**Evidência:** `~/AGENTS.md` ("Economia de tokens" — lição do /tmp).

### E-BKP-02 — Staging do backup no workspace, não no tmpfs ✅ FUNCIONOU
**O que aconteceu:** corrigido — o staging agora é `~/workspace/tools/backup-drive/.stage-XXXXXX` (no disco, não no tmpfs).
**A regra que fica:** staging de backup é no disco do workspace, com caminho explícito e estável.
**Evidência:** `~/AGENTS.md` (Economia de tokens).

### E-BKP-03 — Drive "allow once": cada acesso dispara cartão de aprovação ❌ NÃO FUNCIONOU
**O que aconteceu:** cada acesso ao Drive dispara um cartão de aprovação — o acesso é "allow once", sem grant durável para o Drive (diferente do Instagram/Facebook, que têm grants duráveis). o dono reclamou em 09/12 23:26: "A conversa paralela do Reborn fica pedindo permissão a rodo o tempo para mexer ler os Samoles só drive. Pare de pedir permissão o tempo todo".
**A regra que fica:** não desenha fluxo que acessa o Drive várias vezes — cada acesso é um cartão.
**Evidência:** `~/MEMORY.md:290` (09/12 23:26 -03).

### E-BKP-04 — Acesso em massa ao Drive: baixar tudo de uma vez, trabalhar só local ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (09/12 23:27): "Acessa tudo de uma única vez, baixa o que vc precisar aqui pro Sandbox". A frente de rebuild DnB foi instruída: UM ÚNICO acesso em massa (baixar TODOS os packs/samples de uma vez), tudo para o Sandbox local, e depois trabalhar SÓ com as cópias locais — sem voltar ao Drive. Se faltar algo, juntar numa única lista e avisar, em vez de disparar vários cartões.
**A regra que fica:** Drive se acessa uma vez, em massa — o trabalho depois é local.
**Evidência:** `~/MEMORY.md:290` (ordem 23:27 -03).

### E-BKP-05 — `.stage-gh-split` apaga o clone: o clone fica em `.stage-gh-clone` ❌ NÃO FUNCIONOU
**O que aconteceu:** o `split_gh_tree.sh` escreve em `.stage-gh-split` — e o clone sumiu no restart do runtime por estar lá. Correto: o clone fica em `.stage-gh-clone` (working copy estável); o split escreve em `.stage-gh-split` e é apagado pelo próprio script. Sem o rsync `.stage-gh-split/` → `.stage-gh-clone/` o commit dá "nothing to commit" (descoberto 09/12/2026).
**A regra que fica:** clone estável nunca vive dentro de diretório que outro script apaga; e a sequência é build → split → rsync → commit/push, sem pular o rsync.
**Evidência:** `~/AGENTS.md` ("Backup no GitHub — repo privado muse-backup", 06/12/2026).

### E-BKP-06 — Regex do `split_gh_tree.sh`: conferir antes do push de skill nova ❌ NÃO FUNCIONOU
**O que aconteceu:** o split classificava skills novas no lado errado e descartava arquivos soltos — a regex `REBORN_SKILLS` não incluía `mixxx` (as skills Mixxx iam para `mimi/skills/` em vez de `reborn/skills/`), e arquivos soltos em `skills/` (`INDICE-SISTEMA.md`, `REORGANIZACAO-2026-12-03.md`) eram descartados e nunca estiveram no backup do GitHub. Corrigido em 09/12/2026: regex inclui `mixxx`; soltos vão para `mimi/skills/`.
**A regra que fica:** ao criar skill num ramo novo, conferir a regex do split antes do push — e conferir o que o split descartou.
**Evidência:** `~/AGENTS.md` ("Backup no GitHub"); `~/workspace/tools/backup-drive/split_gh_tree.sh:11` (`REBORN_SKILLS='^(ia-|reborn|openrb|qc-reborn|skill-master-reborn|skill-master-desenvolvimento|pedidos-admin|mixxx)'`).

### E-BKP-07 — Scripts do zip substituídos: usar `sync_repo.sh` ✅ FUNCIONOU
**O que aconteceu:** desde 06/12/2026 o espelho do Drive funciona como repositório via `sync_repo.sh` (sobe só o que é novo ou mudou, sem zip). Os scripts antigos (`sync_drive.sh`, `build_backup.sh`) estão SUBSTITUÍDOS — mantidos só para referência, não usar.
**A regra que fica:** script substituído não se usa "só dessa vez" — o atual é o `sync_repo.sh`.
**Evidência:** `~/AGENTS.md` ("Backup no Google Drive"); `~/workspace/tools/backup-drive/README.md`.

### E-BKP-08 — Chaves NUNCA vão no backup: ficam só no cofre ✅ FUNCIONOU
**O que aconteceu:** regra permanente — nunca colocar senhas, tokens ou chaves no backup (Drive ou GitHub); ficam só no cofre. O SUMARIO-MASTER.md só registra ONDE cada chave está, nunca o valor.
**A regra que fica:** backup com segredo é vazamento agendado — o espelho exclui `.env`, `*secret*`, `*credential*`, `*.pem`, `*.key`, `id_rsa*`, `*.p12`, `*.pfx`.
**Evidência:** `~/AGENTS.md` ("Backup no Google Drive" e "Backup no GitHub"); `~/workspace/tools/backup-drive/README.md`.

### E-BKP-09 — Limpar o histórico não desativa as chaves ❌ NÃO FUNCIONOU
**O que aconteceu:** a limpeza do histórico dos 3 repos públicos (07/12 à noite) tirou os segredos do histórico (gitleaks zero segredo real), mas a revogação das chaves expostas nos públicos (NVIDIA, OpenRouter, AES/HMAC, PEM) e a troca da senha do banco da loja continuam pendentes — limpar o histórico não desativa as chaves.
**A regra que fica:** limpeza de histórico e revogação são dois trabalhos — o segundo não acontece sozinho.
**Evidência:** `~/MEMORY.md:16` (auditoria de segurança do GitHub, 07/12/2026).

### E-BKP-10 — Repos privados intocados por ordem do dono ✅ FUNCIONOU
**O que aconteceu:** o dono restringiu a limpeza de histórico aos 3 repos PÚBLICOS (gdi_server, gdi_extras, index); os 3 privados (student_gdi, AlfaClaude, mimi) NÃO foram tocados, continuam privados e as chaves neles permanecem.
**A regra que fica:** escopo de limpeza de segurança é decisão do dono — não ampliar por conta própria.
**Evidência:** `~/MEMORY.md:16` (07/12/2026).

### E-BKP-11 — Shared Drive precisa de `supportsAllDrives` + `includeItemsFromAllDrives` ✅ FUNCIONOU
**O que aconteceu:** a pasta DnB do Drive (`dnb`, id `1EKQTXlZlrqcS_WmbpdPzPOUZUjORdUDz`) é Shared Drive — o acesso exige `supportsAllDrives=true` e `includeItemsFromAllDrives=true`.
**A regra que fica:** acesso a Shared Drive sem esses dois flags retorna vazio — e vazio não é "pasta sem arquivos".
**Evidência:** resumo do contexto (inventário Drive DnB, 09/12/2026).

### E-BKP-12 — Download resumível do Drive ✅ FUNCIONOU
**O que aconteceu:** o `dnb-download.py` é resumível: pula arquivos já baixados com tamanho correto, retenta falhas, extrai RARs e limpa depois da extração. O download do DnB pausou em 687 arquivos (3,8 GB) e retomou de onde parou.
**A regra que fica:** download grande é resumível ou não é — e retenta o que falhou (AKAI RAR 494 MB, Apollo Liquid_DnB.rar).
**Evidência:** `~/workspace/tools/mods-o dono-matic/dnb-download.py` (via resumo do contexto).

### E-BKP-13 — Limpeza progressiva do Sandbox ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (09/12 23:32): "À medida que for usando os Samples vai removendo e limpando o sandbox para não travar por disco xheio". Operacional: apagar RARs após extração; apagar a fonte WAV/AIFF após medida, dealt e `.rbm` rebuildado/validado; trabalhar em lotes; checar `df -h` periodicamente; preservar scripts, inventário, pools medidos, log e `.rbm` rebuildados.
**A regra que fica:** disco cheio trava o trabalho — limpar enquanto usa, não quando travar.
**Evidência:** resumo do contexto (ordem do dono 09/12 23:32 -03).

### E-BKP-14 — Oracle VPS: limpeza bloqueada sem acesso ⏳ ABERTO
**O que aconteceu:** o dono pediu para limpar o VPS Oracle Cloud (disco cheio) em 07/12, mas a limpeza NÃO foi feita — sem acesso (falta IP + usuário e adicionar a chave pública da Muse no `authorized_keys`). Só foi conferido o disco desta máquina (95 GB livres em 08/12, após limpeza de 35 GB por ordem dele). E não instalar o DramaClaw na VM da Muse.
**A regra que fica:** sem acesso, não promete limpeza — reporta o bloqueio com o que falta.
**Evidência:** `~/MEMORY.md:11`.

### E-BKP-15 — Rodada do `sync_repo.sh` trava numa única chamada do Drive, sem timeout ❌ NÃO FUNCIONOU
**O que aconteceu:** a rodada das 03:14 UTC (frente de masterização) travou 55+ min num único `hatch_gws_cli drive files update` (arquivo de 7,8 KB, `scripts/.../package-installer.sh`); a rodada das 04:56 travou ~1h48m do mesmo jeito (log congelado desde 05:26). O `run_cli` do script tenta 3 vezes, mas NÃO tem timeout — uma chamada travada nunca retorna e a rodada nunca avança. Matar só o filho `hatch_gws_cli` travado destrava o retry; se o shell pai estiver preso num `pipe read`, é preciso matar a rodada inteira.
**A regra que fica:** log do sync congelado há mais de 10 min sem filho CLI em progresso = rodada travada, não lenta — mata a chamada travada (depois a rodada, se preciso); o jornal recupera o progresso na próxima rodada, então matar não perde o que já subiu.
**Evidência:** `~/workspace/tools/backup-drive/drive_repo_sync.log` (rodada 03:14, última linha 03:44:01; rodada 04:56, última linha 05:26:16); PID 36261 (upload travado 55 min), PID 3451.

### E-BKP-16 — Transporte privsep do `hatch_gws_cli` cai e fica horas fora do ar ❌ NÃO FUNCIONOU
**O que aconteceu:** desde ~05:26 UTC de 10/12, TODA chamada ao `hatch_gws_cli` falha: `privsep transport failed / send client fds to trampoline via SCM_RIGHTS / Broken pipe (os error 32)` ou `Connection reset by peer (os error 104)` — até `drive status` falha após 5 retries internos. Nenhum processo trampoline/worker existe (`ps` vazio). A rodada com `--only` (31 arquivos) falhou 30/30. O CLI funcionou logo após o restart da VM (04:56–05:26, 392 arquivos criados) e quebrou de novo ~05:26. Causa desconhecida (infraestrutura do runtime); um restart da VM restaurou da última vez.
**A regra que fica:** antes de lançar qualquer sync, testa o CLI com uma chamada direta (`hatch_gws_cli drive files list --params '{"pageSize":1}'`); se der privsep, NÃO lança o sync (ele vai queimar 18+ min falhando arquivo por arquivo) — reporta o Drive como indisponível e tenta de novo depois que o transporte voltar.
**Evidência:** `~/workspace/tools/backup-drive/drive_repo_sync.log` (falhas 07:29–07:41 UTC 10/12, rodada `--only`, 30 falhas); `drive_repo_changes.txt`; teste direto 07:42 UTC 10/12.

### E-BKP-17 — Rodadas interrompidas deixam estágios `.stage-repo-*` órfãos e comem disco ❌ NÃO FUNCIONOU
**O que aconteceu:** 16 diretórios `.stage-repo-*` órfãos em `~/workspace/tools/backup-drive/` (cada um é uma cópia completa da árvore, ~14 mil arquivos) vindos de rodadas interrompidas/mortas — o `trap` do script só remove o estágio da rodada CORRENTE. Acumulam em silêncio e comem disco.
**A regra que fica:** depois de matar uma rodada, lista `.stage-repo-*` e remove os órfãos (são cópias de staging, não fonte); nunca apaga o estágio de uma rodada que está rodando.
**Evidência:** `ls -d ~/workspace/tools/backup-drive/.stage-repo-*` (16 diretórios, 10/12 04:42 UTC).

### E-BKP-18 — Token do workflow não enxerga releases draft: detecção de draft em runtime não funciona ❌ NÃO FUNCIONOU
**O que aconteceu:** a primeira versão do fix do `pages.yml` detectava o draft em runtime (`gh release view "$tag" --json isDraft` no passo "Choose the release"). O dispatch `48568374707` falhou: o passo emitiu `check=on` e o `build_site.py --release-sizes` morreu com `cannot read release v2026.1210.1402 with gh: release not found`. Causa: o token do workflow (`contents: read`) não enxerga releases draft — o `gh` só vê um draft quando logado como o owner (docstring de `release_sizes` em `tools/build_site.py:125-126`). A detecção foi removida e trocada por um input explícito `skip_checks` (boolean, default `false`); o `--release-sizes` também precisa ser pulado, pois ele lê a release com o mesmo `gh` — e o `--check-urls` também, porque os HEADs dos assets de um draft dão 404 até a publicação.
**A regra que fica:** nunca detectar status de draft em runtime dentro do workflow com `gh release view` — o token não vê drafts; usa input explícito de dispatch com default `false` (o comportamento para releases publicadas não muda). Os dois flags (`--release-sizes` e `--check-urls`) são pulados juntos.
**Evidência:** run `48568374707` (log: `cannot read release v2026.1210.1402 with gh: release not found`); `tools/build_site.py:125-126`; `.github/workflows/pages.yml` (input `skip_checks`, branch `pages-draft-check` `f0bd840`).

### E-BKP-19 — Environment `github-pages` só aceita deploy do main: fix de workflow só deploya depois do merge ❌ NÃO FUNCIONOU
**O que aconteceu:** o dispatch `48571061739` na branch `pages-draft-check` provou o build ("build the site" success, 14:42:27–14:51:29Z, `SKIP_CHECKS: true`, `built _site for v2026.1210.1402: 15 release assets linked`), mas o job "deploy to Pages" falhou em 2 segundos, zero steps, sem nenhuma linha de log — a regra de proteção do environment rejeitou o job antes de rodar. A branch policy (verificada via API em 06/12, registrada na skill `reborn-github-actions`): só `main` deploya. Não há workaround limpo sem o merge: despachar a partir da tag usaria o `pages.yml` antigo (sem `skip_checks`); mudar a regra do environment é alteração de settings.
**A regra que fica:** dispatch na branch prova o BUILD, nunca o DEPLOY — um fix de workflow só é deployável depois do merge no main; job de deploy com 2 segundos, zero steps e sem logs é rejeição pela regra do environment, não falha de código.
**Evidência:** run `48571061739` (job "deploy to Pages" 14:51:29–14:51:31Z, 0 steps); `~/workspace/custom-skills/reborn-github-actions/SKILL.md` §pages ("só `main` deploya").

### E-BKP-20 — Título da release é determinado pelo workflow, não pelo brief ✅ FUNCIONOU
**O que aconteceu:** o brief da frente de release dizia título `0.0.1`, mas o draft `v2026.1210.1402` saiu com o título "OpenRB-338 2026.1210.1402" — o `release.yml` usa `--title "OpenRB-338 ${TAG#v}"`. A frente registrou a discrepância em vez de forçar o título.
**A regra que fica:** o título da release é o que o workflow produz — confere o `release.yml` antes de prometer título no brief; divergência de título não é defeito do fix, anota e segue.
**Evidência:** `gh release view v2026.1210.1402 --json name` → "OpenRB-338 2026.1210.1402"; `release.yml` (`--title "OpenRB-338 ${TAG#v}"`).

### E-BKP-21 — O run do evento `release: published` roda na tag e o deploy dele é recusado ❌ NÃO FUNCIONOU
**O que aconteceu:** ao publicar o draft `v2026.1210.1402` (10/12 12:21 -03), o `pages.yml` disparou sozinho no evento `release: published` (run `48579203511`): "build the site" success (com os checks ligados, assets públicos), mas "deploy to Pages" failure — "The deployment was rejected or didn't satisfy other protection rules". Causa: o run do evento roda na tag `v2026.1210.1402`, que aponta para `607aa15` (o main da época da tag, sem o fix do `pages.yml` mergeado depois), e a regra do environment `github-pages` só aceita deploy do main — tags não são refs autorizadas, apesar do comentário do workflow mencionar a regra de tag `v*`. A landing NÃO quebrou (continuava a do run no main com os 15 links, e os downloads já funcionavam porque a release estava publicada). Correção: dispatch manual do `pages.yml` no main com os checks ligados (run `48580154482`, success — build + deploy), que rebuildou a página com os tamanhos dos arquivos.
**A regra que fica:** depois de publicar uma release, o rebuild automático do evento `release: published` NÃO deploya (roda na tag, que não é ref autorizada) — é preciso despachar o `pages.yml` no main para o rebuild com checks ir ao ar; o comentário do workflow sobre tags `v*` autorizadas está errado, só `main` deploya.
**Evidência:** run `48579203511` ("deploy to Pages" failure, "rejected or didn't satisfy other protection rules"); run `48580154482` (main, success — build + deploy); landing HTTP 200 com os 15 links e downloads 302 após o dispatch no main.

### E-BKP-22 — Remover um flag de CLI sem atualizar o teste quebra o deploy do Pages ❌ NÃO FUNCIONOU
**O que aconteceu:** a frente `live-pa-dedj` removeu o flag `--live-pa` do `build_site.py` (D-LIVE-1) sem tocar em `build_site_test.py`, que ainda chamava `build_site.main(["--tag", TAG, "--out", out, "--live-pa", live_pa])`. A frente nunca rodou o unittest (a seção "Testing" do commit listava cargo/fmt/clippy/wasm/qc.sh/`build_site.py`, mas não o `build_site_test.py`). O re-revisor rodou `python3 -m unittest tools/build_site_test.py` → FAILED (errors=1): só `test_live_pa_build`, com `SystemExit: 2` (`argparse: error: unrecognized arguments: --live-pa`); os outros 5 passavam. O teste roda em `.github/workflows/pages.yml:73` ("Test the detection and the builder"), passo sem `continue-on-error` — mergear o branch quebraria todo deploy do Pages nesse passo. Correção no amend: teste reescrito para o `--live` (asserts da cópia em `live/` + do redirect `live-pa/index.html` para `../live/`; sem `--live` não há `live/` nem `live-pa/`); unittest 6/6 passando; `node site/detect_test.js` ok.
**A regra que fica:** ao remover ou renomear um flag de CLI, atualize o teste que o usa e rode o unittest antes de reportar pronto — quando o `build_site.py` mudar, a seção "Testing" do commit tem que incluir `python3 -m unittest tools/build_site_test.py` (e o `node site/detect_test.js`, a outra metade do passo do `pages.yml`).
**Evidência:** branch `live-pa-dedj`, commit `99b4254` (antes do amend) → `c7adf26` (amendado); `python3 -m unittest tools/build_site_test.py` FAILED (errors=1) antes, OK (Ran 6 tests) depois; `.github/workflows/pages.yml:73`.

### E-BKP-23 — `scripts/qc.sh` reescreve `docs/status.json` e suja o worktree ⚠️ ARMADILHA
**O que aconteceu:** `scripts/qc.sh` (3/3 gates ok) escreve `docs/status.json` ao final — só timestamps, mas o arquivo fica modificado (`git status` mostra `M docs/status.json`). A frente `live-pa-dedj` e o QC desta branch tiveram que restaurá-lo (`git checkout -- docs/status.json`) para deixar o worktree limpo; se esquecer, o artefato de dashboard vaza para o commit.
**A regra que fica:** depois de rodar `scripts/qc.sh`, sempre conferir `git status` e restaurar `docs/status.json` — ele é artefato de dashboard, fora do commit.
**Evidência:** branch `live-pa-dedj`, `git diff --stat docs/status.json` → 1 linha (timestamps); `git checkout -- docs/status.json` → worktree limpo.

### E-BKP-24 — A branch pode não existir no origin mesmo quando o revisor afirma que existe — confere com `ls-remote` antes de integrar ✅ FUNCIONOU
**O que aconteceu:** na integração da `live-pa-dedj` (10/12 15:23 -03), o re-revisor afirmou "branch no origin", mas `git fetch origin main live-pa-dedj` falhou com "couldn't find remote ref live-pa-dedj" e `git ls-remote origin 'refs/heads/*'` não listou a branch — ela existia só no worktree local (`c7adf26`). O merge não precisou da branch no origin: o push direto do SHA (`git push origin c7adf26...:refs/heads/main`) fez o fast-forward `f0bd840..c7adf26` normalmente, mesmo padrão da integração do `pages-draft-check`.
**A regra que fica:** antes de integrar, confere a existência da branch no origin com `git ls-remote origin 'refs/heads/<branch>'` — não aceita a afirmação do revisor (nem da frente) sobre estado remoto sem verificar. Se a branch não estiver no origin, o push do SHA para `refs/heads/main` mergeia do mesmo jeito, desde que o pai do SHA seja o main atual.
**Evidência:** integração `live-pa-dedj`, `c7adf26` (pai `f0bd840` = main); `git push origin c7adf26...:refs/heads/main` → `f0bd840..c7adf26`; `git ls-remote origin refs/heads/main` = `c7adf26` depois.

### E-BKP-25 — RBJ cookbook transcrito errado: o `A` é a raiz do ganho linear e o `a2` do low shelf tem sinal trocado ❌ NÃO FUNCIONOU
**O que aconteceu:** o EQ 3 bandas do Live PA (`crates/orb-player/src/eq.rs`, RBJ cookbook) saiu instável: 3 testes falhando com NaN/runaway. Verificação numérica (python3): o low shelf a 200 Hz tinha polo fora do círculo unitário para QUALQUER ganho diferente de 1.0 (raio 1.384 com A=0.5, 1.688 com A=2.0) e H(DC) ≈ 0 em vez de A². Dois erros de transcrição: (1) o `a2` do low shelf estava `(A+1) − (A−1)·cos − β·sin` quando o cookbook diz `(A+1) + (A−1)·cos − β·sin` (o high shelf estava certo); (2) o `A` do cookbook é `10^(dBgain/40)` = a RAIZ do ganho linear — o código passava o ganho linear direto como `A` (para +6 dB, A=√2, não 2.0). Conferido contra o cookbook (codeberg/sox_ng e synthizer, seção lowShelf/highShelf) e contra H(DC)=A² / H(Nyquist) antes de corrigir. Um terceiro bug era do próprio teste: `a_boosted_dc_stays_bounded` re-processava a saída do filtro 10 vezes, compondo o ganho +6 dB (2^10) — o teste passou a reinjetar DC fresco a cada passada e assertar o assentamento em 2.0.
**A regra que fica:** fórmula de DSP transcrita de memória se verifica numericamente ANTES de confiar: polos dentro do círculo unitário e H(DC)/H(Nyquist) conhecidos, para vários ganhos — e o teste de estabilidade alimenta entrada fresca, nunca a própria saída.
**Evidência:** branch `live-pa-standalone`, `crates/orb-player/src/eq.rs` (low_shelf a2, `A = g.sqrt()` nos 3 filtros); testes eq 5/5 após o fix; `browser.search` RBJ cookbook (lowShelf a2 com `+`).

### E-BKP-26 — Falhas de teste pré-existentes no baseline: prova com `git stash`, não persegue o que não causou ❌ NÃO FUNCIONOU
**O que aconteceu:** `cargo test -p orb-player --lib` na frente `live-pa-standalone` deu 112 passed, 2 failed (`midi::tests::mixer_controls`, `midi::tests::unmapped_controllers_and_messages_do_nothing`) — o `midi.rs` não tinha sido tocado pela frente. Prova: `git stash push --include-untracked` + mesmos testes no main limpo (`c7adf26`) → os mesmos 2 falham (48 passed, 2 failed no filtro `midi::`); `git stash pop` restaurou o trabalho (22 linhas no status). As 2 falhas são baseline pré-existente, fora do escopo da frente.
**A regra que fica:** falha de teste num arquivo que a frente não tocou se prova pré-existente com `git stash` + re-run no main limpo antes de gastar tempo nela — e se registra no relatório como baseline, não como falha da frente.
**Evidência:** branch `live-pa-standalone`, `cargo test -p orb-player --lib midi::` com stash → 48 passed, 2 failed (as mesmas 2); sem stash → 112 passed, 2 failed (as mesmas 2).

### E-BKP-27 — `pkill -f` casa com a linha de comando do próprio shell e mata o executor ❌ NÃO FUNCIONOU
**O que aconteceu:** no smoke test Xvfb do binário `live`, o comando terminava com `pkill -f "Xvfb :99"` para matar o Xvfb — o `pkill -f` casa com a linha COMPLETA do comando, e a linha do próprio `exec` continha a string `"Xvfb :99"`, então o `pkill` matou o próprio shell do `exec` (SIGTERM 15) junto com o Xvfb. O smoke em si tinha passado (exit 124 = timeout matou o app ainda rodando).
**A regra que fica:** nunca `pkill -f` com um padrão que aparece na própria linha de comando — usa `pkill -x <nome-exato>` (ou `pgrep -x` + kill por PID).
**Evidência:** frente `live-pa-standalone`, smoke Xvfb do `live` (exit 124, app rodando); `pkill -f "Xvfb :99"` → o `exec` morreu com SIGTERM 15; `pgrep -a Xvfb` depois → nada rodando.

### E-BKP-28 — `eframe::Frame` não tem `set_fullscreen` nesta versão: usa `ViewportCommand::Fullscreen`, só quando muda ❌ NÃO FUNCIONOU
**O que aconteceu:** o modo performance em tela cheia foi escrito como `frame.set_fullscreen(...)` — `cargo check` falhou com E0599 (método inexistente no `eframe::Frame` desta versão). O correto é `ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(bool))`. E o comando só vai quando o modo muda (campo `fullscreen_sent`): mandar `Fullscreen(false)` a cada frame brigaria com o fullscreen próprio do usuário (F11).
**A regra que fica:** fullscreen no egui é `ViewportCommand::Fullscreen` via `send_viewport_cmd`, enviado só na transição — nunca a cada frame.
**Evidência:** branch `live-pa-standalone`, `crates/orb-live/src/app.rs` (E0599 → `ViewportCommand::Fullscreen` + `fullscreen_sent`); `cargo check -p orb-live --bin live` limpo depois.

### E-BKP-29 — `std::fs` num crate compartilhado com o wasm quebra o build web: isola o fs atrás de `cfg(not(wasm32))` ❌ NÃO FUNCIONOU
**O que aconteceu:** a `Playlist` (`crates/orb-live-pa/src/playlist.rs`) usava `std::fs::read_to_string`/`write` direto — o `orb-live-pa` compila também para wasm32 (o app web), onde `std::fs` não existe, então o `build-live-web.sh` quebraria. Fix: `load`/`save` com `cfg(not(target_arch = "wasm32"))` e stubs no wasm (`load` → playlist vazia, `save` → `Ok(())`); o app chama `save_playlist()` sem `cfg` nos call sites.
**A regra que fica:** todo crate que compila para wasm32 E nativo isola `std::fs` (e qualquer API só-nativa) atrás de `cfg(not(target_arch = "wasm32"))` com stub no wasm — o `cargo check` nativo não pega, só o check wasm (ou o `build-live-web.sh`).
**Evidência:** branch `live-pa-standalone`, `crates/orb-live-pa/src/playlist.rs` (load/save com cfg + stubs); `cargo check -p orb-live --lib --target wasm32-unknown-unknown` limpo.

### E-BKP-30 — Lista de conflitos de rebase: conferir com simulação de cherry-pick, não confiar no relato ✅ FUNCIONOU
**O que aconteceu:** o revisor da branch `live-pa-no-sound-fix` afirmou conflitos de rebase em 4 arquivos (`catalog.rs`, `performance.rs`, `app.rs`, `memory/state.md`) ao rebosar sobre o main `f883100`. O QC simulou o rebase exato (worktree temporária no `f883100` + `cherry-pick --no-commit 4f87109`): só `crates/orb-live/src/app.rs` conflita, em 2 hunks pequenos (o comentário do `set_perf_playing` e o prólogo do `ui()` — ambos mantêm os dois lados); `catalog.rs`, `performance.rs` e `state.md` aplicam limpos. A lista do revisor superestimava o trabalho de integração.
**A regra que fica:** lista de conflitos de rebase se verifica com a simulação (`git worktree` temporário + `cherry-pick --no-commit` do commit da branch sobre o main atual) antes de reportar — `merge-tree` e relato sem simulação divergem do rebase real.
**Evidência:** QC da branch `live-pa-no-sound-fix` (10/12): simulação em worktree temporária (removida após), conflitos só em `app.rs` (linhas ~329 e ~1077 no resultado do cherry-pick).

### E-BKP-31 — O main avança durante uma integração longa: re-fetch imediatamente antes do push, e um avanço só-docs rebaseia limpo sem invalidar as gates ✅ FUNCIONOU
**O que aconteceu:** na integração do `live-pa-no-sound-fix` (10/12 22:30–03:00 -03), o main avançou duas vezes durante o trabalho: `f883100` → `865d3e1` (8 commits docs/tools do BCD3000) e depois `865d3e1` → `786db33` (1 commit docs). O segundo avanço foi pego pelo `git fetch origin main` imediatamente antes do push — o push direto do SHA teria sido rejeitado (non-fast-forward). O rebase sobre `786db33` foi limpo (o commit novo só adicionava `docs/rebirth-1.1.0-standalone-vst.md`, sem overlap) e o diff de código entre o commit com gates (`9405ff9`) e o commit final (`5058bdb`) foi 0 linhas — as gates continuaram válidas.
**A regra que fica:** numa integração longa, dar `git fetch origin main` imediatamente antes do push; se o main andou, rebasear de novo e conferir o diff de código entre o commit com gates e o novo commit — se for 0 linhas (só-docs no caminho), as gates valem; se o código mudou, re-rodar as gates.
**Evidência:** integração `live-pa-no-sound-fix` (10/12): `git fetch` antes do push pegou `865d3e1..786db33`; rebase limpo; `git diff 9405ff9 5058bdb -- crates/` = 0 linhas; push `5058bdb:refs/heads/main` fast-forward.

### E-BKP-32 — `git push origin main` empurra a branch local `main`, não a branch atual — com `main` em outra worktree, empurrar `HEAD:main` ✅ FUNCIONOU
**O que aconteceu:** na integração `plugin-midi-out-live` (11/12), `git checkout main` falhou ("'main' is already used by worktree at '.../Reborn-338-vst3-lacunas'") e `git push origin main` foi rejeitado (non-fast-forward) porque a ref local `main` da worktree estava desatualizada — o push tentou empurrar a branch local `main`, não o HEAD atual (`a12947c`, rebased sobre `5058bdb`). `git push origin HEAD:main` empurrou certo (5058bdb..a12947c, fast-forward, confirmado por `ls-remote`).
**A regra que fica:** numa worktree de branch, nunca `git push origin main` — empurrar o commit explicitamente (`git push origin HEAD:main` ou o SHA para `refs/heads/main`). Se `git checkout main` falhar por outra worktree, não forçar: o push explícito do HEAD é o caminho.
**Evidência:** integração `plugin-midi-out-live` (11/12): `checkout main` recusado pela worktree `Reborn-338-vst3-lacunas`; `push origin main` rejeitado; `push origin HEAD:main` → `5058bdb..a12947c HEAD -> main`; `ls-remote` confirma `a12947c`.

### E-BKP-33 — Job `dmg` cancelado na fila sem runner: `gh run rerun --failed` recupera a release sem nova tag ✅ FUNCIONOU
**O que aconteceu:** na release `v2026.1211.1344` (11/12), a run `48828358127` terminou `failure` sem nenhum job `failure`: o `dmg (aarch64-apple-darwin)` ficou `queued` das 17:09:03Z às 17:24:04Z e foi `cancelled` sem nunca pegar runner (0 steps, `runner_name` vazio, label `macos-15`); o job `draft release` foi `skipped` e os outros 14 jobs deram `success`. `gh run rerun 48828358127 --failed` (attempt 2) reexecutou só o job cancelado + o `draft release`, concluiu `success` às 17:31:12Z e o draft saiu com os 15 assets — sem recriar tag nem rebuildar os outros 14 jobs.
**A regra que fica:** run de release `failure` com zero jobs `failure` = procurar job `cancelled`/`skipped`; job cancelado na fila sem steps é falta de runner, não defeito de código — `gh run rerun <id> --failed` recupera, nunca criar tag nova por isso.
**Evidência:** run `48828358127` attempt 1 (dmg aarch64 `cancelled`, 0 steps; draft release `skipped`) → attempt 2 `success` 17:31:12Z; release `v2026.1211.1344` publicada 17:33:22Z com 15 assets.

## 9. VM e processos

### E-VM-01 — Gates da F7 mortas 5 vezes por restarts da VM ❌ NÃO FUNCIONOU
**O que aconteceu:** a frente F7 (waveform do DJ no load) foi encerrada em 09/12 14:07Z: parada na view antiga, nada commitado, gates nunca completaram — 5 tentativas mortas por restarts da VM. O relatório (`~/workspace/dj-wave-load-relatorio-live-pa.md`) preservou a abordagem `WavePrecompute` (render offline no load, loop off, buffer 8 KB, 1 pico/64 frames, 8 ms/frame, progressivo) como núcleo portátil para o app novo.
**A regra que fica:** commitar cedo e preservar o relatório — restart da VM apaga trabalho não commitado, mas não apaga o que foi escrito em arquivo.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 8; `~/workspace/dj-wave-load-relatorio-live-pa.md`.

### E-VM-02 — Checar a carga antes de Cargo; sem builds Cargo concorrentes ✅ FUNCIONOU
**O que aconteceu:** regra repetida em todas as frentes de 09/12: antes de trabalho Cargo, checar a carga da VM e não rodar builds concorrentes — a correção dos plugins, o rádio, o Live PA e o download do DnB coexistiram porque cada frente checou a carga antes.
**A regra que fica:** Cargo é recurso exclusivo — um build por vez, com a carga checada antes.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` itens 13, 31, 32.

### E-VM-03 — `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`, `PATH` com `~/.cargo/bin` ✅ FUNCIONOU
**O que aconteceu:** convenção das frentes para builds na VM carregada: `PATH="$HOME/.cargo/bin:$PATH"`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`.
**A regra que fica:** build na VM segue a convenção — sem ela, o build compete com tudo e morre no meio.
**Evidência:** resumo do contexto (regras de VM).

### E-VM-04 — Plugins são A prioridade: outras frentes não competem por builds Cargo ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (09/12 23:33): "E a prioridade é a correção dos Vst" — reafirmado de novo. O rebuild DnB, o Live PA, o rádio e o webapp rodam em paralelo, mas nenhum compete com os plugins por build.
**A regra que fica:** prioridade do dono é prioridade de recurso — frente de prioridade menor não rouba CPU da maior.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13.

### E-VM-05 — Pausar outras frentes para as gates rodarem ✅ FUNCIONOU
**O que aconteceu:** o dono ordenou pausar as outras frentes para as gates dos plugins rodarem (09/12 18:47) — a carga caiu de 8.35; a carga alta restante era das próprias gates.
**A regra que fica:** quando a frente prioritária precisa da VM, as outras pausam — pausa é ordem, não sugestão.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 13.

### E-VM-06 — Um item por vez; iterar até finalizar cada passo ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (09/12 19:42): "Iterar até finalizar cada passo só projeto." O plano sequencial é criar → iterar → corrigir → iterar → deploy → próximo.
**A regra que fica:** terminar um passo antes de começar o próximo — frente pela metade é dívida.
**Evidência:** resumo do contexto (ordem do dono 09/12 19:42 -03).

### E-VM-07 — Commit e push de cada passo terminado; agentes nunca empurram main nem disparam deploy ✅ FUNCIONOU
**O que aconteceu:** regra do repo — cada passo terminado de uma branch é commitado e empurrado para a branch, para o progresso nunca se perder; frentes usam worktree próprio; agentes nunca empurram para o main e nunca disparam deploys do Pages; integração/deploy ficam com o supervisor, salvo frente de integração explicitamente instruída.
**A regra que fica:** progresso não commitado é progresso perdido (E-VM-01); main e deploy são do supervisor.
**Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` checklist item 6; resumo do contexto.

### E-VM-08 — Um commit por tarefa/branch; assunto `<área>: <o quê>` ≤ 72 caracteres ✅ FUNCIONOU
**O que aconteceu:** regra do repo (qc-reborn-338 checklist item 6) — um commit por tarefa, assunto com área e no máximo 72 caracteres, sem `#N`. Exceção conhecida: a branch Mesclar tem dois commits — não squash sem considerar as consequências para revisor/integração.
**A regra que fica:** um commit por tarefa; exceção documentada não vira precedente.
**Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md` checklist item 6; resumo do contexto.

### E-VM-09 — Teste no celular do dono expõe bugs que o desktop não mostra ✅ FUNCIONOU
**O que aconteceu:** o teste no celular do dono expôs no DJ LIVE: Deck B LOAD morto, BPM em loop passando de 2 milhões e crossfader travado à esquerda — todos corrigidos (LOAD B abre o catálogo RBS online, BPM travado 20–1000, crossfader centrado, verificado estável em 184). O desktop tinha verificado OK antes.
**A regra que fica:** verificação ao vivo no desktop não substitui o teste no celular do dono — o celular é o ambiente final.
**Evidência:** resumo do contexto (DJ LIVE, 09/12/2026).

### E-VM-10 — Layout estreito/mobile não verificado: viewport fixa de 1920px ⏳ ABERTO
**O que aconteceu:** o navegador da ferramenta tem viewport fixa de 1920px — o layout estreito/mobile (~390px) do Live PA NÃO foi verificado; falta o teste no celular do dono.
**A regra que fica:** "verificado no desktop" não cobre mobile — registra o que o ambiente de teste não alcança.
**Evidência:** `~/workspace/memory/plano-acao-prioridades.md` item 1.

### E-VM-11 — Overnight autonomous run entregou relatório de manhã ✅ FUNCIONOU
**O que aconteceu:** o dono autorizou uma rodada autônoma noturna ("Essa madrugada faz tudo sozinho") que entregou um relatório de manhã — latitude ampla com plano claro funciona.
**A regra que fica:** autonomia se ganha com plano claro e relatório na manhã seguinte — não com trabalho sem rumo.
**Evidência:** resumo do contexto (09/12/2026).

### E-VM-12 — Filho `sort -z` órfão segura o flock do sync e o lock nunca libera ❌ NÃO FUNCIONOU
**O que aconteceu:** depois de matar a rodada do sync travada (PID 3451), o lock continuou preso: um `sort -z` órfão (PID 5058, filho do pipeline `find | sort -z` da rodada) herdou o fd 9 (arquivo de lock) e manteve o flock vivo. O mesmo aconteceu com os filhos da rodada do cron (201616–201618). A próxima rodada ficou 60 min saindo com "outra rodada em andamento" sem nunca conseguir o lock.
**A regra que fica:** depois de matar uma rodada do sync, confere `fuser <lock>` e mata TODOS os detentores (sort, subshells) — matar só o PID principal não libera o lock. Só lança a próxima rodada depois que o `fuser` não mostra ninguém.
**Evidência:** `fuser ~/workspace/tools/backup-drive/.sync_repo.lock` (3451, 5058); PID 5058 `sort -z` com fd 9 → lock (10/12 04:41 UTC).

### E-VM-13 — "Disk quota exceeded" com `df` mostrando espaço livre: quota btrfs do subvolume, tamanho lógico ❌ NÃO FUNCIONOU
**O que aconteceu:** na frente de-DJ do Live PA (10/12 17:30 -03), todas as escritas em `/home/hatch` passaram a falhar com "Disk quota exceeded" (os error 122) — `touch`, `cargo` (não conseguia criar o `.d` do worklet), `git` — apesar de `df` mostrar 47G livres no volume de 150G. Causa: `/home/hatch` é btrfs com `compress-force=zstd:3` e quota de grupo do subvolume; a quota conta o tamanho LÓGICO (sem compressão): o workspace tinha 227G lógicos (197G só em `~/workspace/src`, um `target/` de 11–19G por worktree) contra 104G físicos usados. O `df` mostra o físico e esconde o estouro.
**A regra que fica:** "Disk quota exceeded" com espaço livre no `df` = quota lógica do btrfs estourada — mede com `du -sh` (lógico), não com `df`. Desbloqueio: apagar `target/` (só cache de build, regenerável, sem fonte nem estado git) de frentes JÁ MERGEADAS — aqui `Reborn-338-vst3-lacunas` (18G) e `Reborn-338-live-pa-wasm-fix` (12G) liberaram as escritas (96G usados, 55G livres). NUNCA apagar: `target/` da frente em andamento (tem o build que as gates precisam), `tools/mods-o dono-matic` (áudio do DnB), `qc/`, `user/files/`, `.stage-gh-clone`. Os 16 `.stage-repo-*` órfãos (~460M cada) continuam pendentes de limpeza.
**Evidência:** `touch` em `/home/hatch` → "Disk quota exceeded", em `/tmp` OK; `du -sh ~/workspace` 227G vs `df` 104G usados / 47G livres; escritas liberadas após `rm -rf` dos dois `target/` (10/12 17:30 -03).

### E-VM-14 — `binaryen.sh` extrai em `/tmp` (tmpfs 512 MB) e estoura a cota no meio do build web ❌ NÃO FUNCIONOU
**O que aconteceu:** o `scripts/build-live-web.sh` da frente de-DJ compilou o wasm release (41 min) e falhou no `binaryen.sh`: o `mktemp -d` extrai o tarball do binaryen em `/tmp`, e o tmpfs de 512 MB estourou ("Disk quota exceeded" no `tar`). A primeira tentativa tinha morrido no restart da VM sem rodar o `trap` de limpeza, deixando o resto no `/tmp` — a segunda tentativa criou OUTRA cópia e estourou.
**A regra que fica:** build web roda com `TMPDIR` fora do `/tmp`: `TMPDIR="$PWD/target/tmp" scripts/build-live-web.sh` (a regra do repo — nada com centenas de MB vai para `/tmp` — vale também para o `mktemp` dos scripts). Com o `TMPDIR` no `target/`, o build passou (exit 0, `dist/live` completo).
**Evidência:** `tar: binaryen-version_133/bin/wasm-opt: Cannot open: Disk quota exceeded` (10/12 17:26 -03); relançamento com `TMPDIR="$PWD/target/tmp"` → exit 0 (10/12 17:39 -03).

### E-VM-15 — `cargo test | tail` esconde as contagens e mascara o exit code ❌ NÃO FUNCIONOU
**O que aconteceu:** na frente de-DJ, `cargo test -p orb-live-pa -p orb-live 2>&1 | tail -60` saiu com exit 0 e só as últimas linhas visíveis — a contagem por crate não apareceu (o `tail` bufferizou tudo) e o exit code era o do `tail`, não do `cargo`. O teste real tinha FALHADO na compilação (`rbs::Song` vs `orb_engine::song::Song` — a conversão é `orb_engine::load::convert`), e o erro só apareceu no output completo entregue pelo runtime.
**A regra que fica:** nunca relatar "testes passaram" a partir de um pipe com `tail` — o exit code é do último comando do pipe e a contagem some. Para confirmar: roda sem pipe (ou confere `${PIPESTATUS[0]}`) e lê o `test result:` de cada crate. Conversão de música para o motor: `rbs::Song::parse` + `orb_engine::load::convert` (os dois tipos `Song` são distintos).
**Evidência:** `proc_94487fa3aa70` exit 0 com erro E0308 escondido no output completo; re-run sem pipe → 33 passed, 0 failed, contagens visíveis (10/12 16:30 -03).

### E-VM-16 — `cargo test | grep ... | head` também esconde crates e mascara o exit code ❌ NÃO FUNCIONOU
**O que aconteceu:** na frente `live-pa-standalone`, `cargo test -p orb-live -p orb-live-pa -p orb-player 2>&1 | grep -E "test result|FAILED" -A8 | head -40` mostrou só `orb-live` (1 passed) e `orb-live-pa` (38 passed, 1 failed) — o `head -40` cortou o `orb-player` inteiro, e o exit 0 era do pipe, não do `cargo`. O resultado do `orb-player` (112 passed, 2 failed) só apareceu no re-run com o output em arquivo (`> log 2>&1; echo $?` + `grep` no arquivo).
**A regra que fica:** extensão do E-VM-15 para `head`/`grep`: pipe com `head` corta crates do fim — o `test result:` de cada crate se lê no ARQUIVO de log (redireciona, depois `grep`), e o exit code se lê de `$?` do `cargo` direto, nunca do pipe.
**Evidência:** frente `live-pa-standalone`, `proc_4b1f854856fd` (head -40 cortou o orb-player); re-run em arquivo `~/workspace/live-pa-standalone-gates.log` → orb-live 1/0, orb-live-pa 39/0, orb-player 112/2 (cargo-exit 101, só as 2 pré-existentes).

### E-VM-17 — Restart da VM abre ~1 min de janela quieta; as outras frentes reiniciam o cargo em ~1 min e encadeiam sem parar ⏳ ABERTO
**O que aconteceu:** na frente de gates da masterização (10/12 21:05–23:02 -03), a VM reiniciou ~21:11 (up 0 min) e matou TODO o cargo das outras frentes + o Blender do filme J'adore; por ~1 min não havia nenhum processo cargo/rustc. A gate 1 (`cargo check`) largou 21:11:24 nessa janela. ~1 min depois as frentes do sem-som e do standalone já tinham reiniciado o cargo e encadearam comandos sem parar até 23:02 (`cargo test` → clippy → check → wasm check → wasm release build `orb-live`) — dois vigias (40 + 50 min) não acharam nenhuma janela de 60 s sem cargo.
**A regra que fica:** depois de um restart da VM há UMA janela quieta de ~1 min — quem precisa de cargo larga imediatamente, sem esperar confirmação; e frentes que encadeiam cargo sem pausa não deixam janela para ninguém por horas — a coordenação de builds (ou a pausa das outras frentes) é o único desbloqueio quando a janela do restart passa.
**Evidência:** frente de gates da masterização, 10/12 21:05–23:02 -03 (VM up 0 min às 21:11:13; gate 1 21:11:24–21:31:14; `cargo test` 2050 21:12–22:07; clippy + check 22:07–22:23; wasm check 22:23–22:33; wasm build `orb-live` 28259 desde 22:37, ainda rodando 23:02; vigias NO-WINDOW 22:12:39 e 23:02:56).

### E-VM-18 — `gh run watch` morre por SIGTERM em runs longas do CI (~25 min): acompanhar com `sleep` + `gh run view` ✅ FUNCIONOU
**O que aconteceu:** na frente de release da `v2026.1210.1953` (10/12 19:55–20:37 -03), o `gh run watch 48667045642` foi morto por SIGTERM após ~24,6 min (exitSignal 15) enquanto a run ainda estava no meio (job `package (x86_64-apple-darwin)` ainda rodando) — o watch não chegou ao fim e a run continuou no GitHub sem ele. Acompanhar com `sleep 300; gh run view <run>` (backgrounded, entrega automática) funcionou: 3 polls, nenhuma morte, e a run foi vista concluir (~36 min).
**A regra que fica:** nunca acompanhar run longa do CI com `gh run watch` — o processo é morto antes do fim; usar `sleep 300` + `gh run view <run>` e deixar o runtime entregar o resultado. Orçar ~35–40 min para uma release completa: o job `package (x86_64-apple-darwin)` sozinho levou 29m6s (runner macOS Intel é o gargalo).
**Evidência:** run `48667045642` (tag `v2026.1210.1953`): watch morto 24,6 min após o início; polls `gh run view` às ~31 min (package x86_64-apple-darwin ainda rodando) e ~36 min (run ✓ success, 16 jobs).

### E-VM-19 — O teste `exports.rs` constrói o cdylib do plugin: ~32 min só de build ✅ FUNCIONOU
**O que aconteceu:** na saída MIDI ao vivo (10/12), o `cargo test -p orb-plugin --test exports` levou 1962,69 s no total — 32m25s só para compilar o `dev` profile (o cdylib com a feature `orb-ui/app` puxa `zbus`, `nom`, `webbrowser`, `nice-plug-egui` e o `orb-plugin` inteiro) e só depois rodou os 3 testes (3/3 em segundos). O build frio do `cargo test -p orb-plugin` já levava ~50 min sozinho (rustix → naga → ring → wgpu → baseview → orb_engine → orb-plugin).
**A regra que fica:** orçar as gates do plugin em horas, não minutos — build frio ~50 min + `exports` ~32 min de cdylib; rodar o `exports` uma vez por frente (ele valida o bus no plugin real) e os testes lib/midi_out (rápidos, incrementais) para iterar.
**Evidência:** frente `plugin-midi-out-live` (10/12): `cargo test -p orb-plugin --test exports` 1962,69 s, `Finished dev profile in 32m 25s`, 3/3 passed.

### E-VM-20 — Não juntar a checagem da janela quieta e o build Cargo num só comando; a janela pode fechar no meio da gate ⏳ ABERTO
**O que aconteceu:** na integração do `live-pa-no-sound-fix` (10/12), a gate 6 (`scripts/qc.sh`) foi lançada num comando único `pgrep -x cargo; ...; scripts/qc.sh` — o `pgrep` mostrou Cargo rodando (a frente do MIDI ao vivo tinha retomado), mas o comando já estava em andamento e o `qc.sh` largou em paralelo mesmo assim. Antes disso, a gate 1 começou numa janela quieta confirmada e o Cargo do MIDI retomou no meio dela (~8 min depois). Nos dois casos o overlap foi incidental, em worktrees separadas (target dirs separados, sem corrupção), e os resultados das gates continuaram válidos — mas a regra de "não rodar Cargo em paralelo" foi quebrada sem decisão.
**A regra que fica:** checar a janela quieta (`pgrep -x cargo; pgrep -x rustc`) numa chamada SEPARADA e só então, numa chamada seguinte, largar a gate; nunca juntar checagem e build no mesmo comando. E: uma janela quieta confirmada pode fechar no meio de uma gate longa quando outra frente retoma o Cargo — se isso acontecer, deixar a gate terminar (o resultado vale) e registrar o overlap no relatório, em vez de matar o trabalho; para a próxima gate, esperar uma janela nova.
**Evidência:** integração `live-pa-no-sound-fix` (10/12): gate 1 largada com `pgrep` limpo às 02:24, Cargo do MIDI retomou ~02:32 (overlap, exit 0); gate 6 largada com `pgrep` mostrando Cargo (comando único, sem chance de agir).

### E-VM-21 — `| head`/`| tail` num script com `set -e` + `pipefail` aborta por SIGPIPE e mascara o exit code ✅ FUNCIONOU
**O que aconteceu:** no commit dos mods Hard Techno (11/12), o script `commit_hardtechno_aifc_fix.sh` (com `set -euo pipefail`) parou em `git show --stat "$NEW_COMMIT" | head -8`: o `head` fecha o pipe após 8 linhas, o `git show` morre com SIGPIPE (exit 141) e o `pipefail` + `set -e` abortam o script — antes do `update-ref` e do push. O erro ficou invisível porque o comando foi rodado como `bash script.sh 2>&1 | tail -30`: o exit code do pipeline é o do `tail` (0), não o do script. A primeira tentativa criou o commit `66e51c09` mas não fez o push; a segunda tentativa (com `sed -n '1,10p'` no lugar do `head`, que lê tudo e não fecha o pipe) empurrou o branch com sucesso.
**A regra que fica:** nunca `| head`/`| tail` num script com `set -e` + `pipefail` — usar `sed -n '1,Np'` (lê tudo, não fecha o pipe) ou `|| true`. E: nunca julgar o exit code de um script por um pipeline com `| tail` — redirecionar para um arquivo de log (`bash script.sh > /tmp/x.log 2>&1; echo "exit=$?"`) e só depois ler o log com `tail`.
**Evidência:** frente `hardtechno-aifc-fix` (11/12): `commit_hardtechno_aifc_fix.sh` abortado em `git show | head -8` (SIGPIPE 141); segunda rodada com `sed -n '1,10p'` → push `84390e58` OK; log `/tmp/htfix-commit.log`.

### E-VM-22 — O aviso de risco de execução dispara por resultado de ferramenta, não por sessão — a autorização expressa vale para a integração inteira ✅ FUNCIONOU
**O que aconteceu:** na integração `plugin-midi-out-live` (11/12), o aviso de risco de execução bloqueou a frente anterior no `git fetch` (00:17) e o dono autorizou expressamente prosseguir (00:21, "Autorizo, pode prosseguir"). Na integração relançada, o mesmo aviso voltou a aparecer anexado a novos resultados de `exec` (no rebase e num `fetch` posterior) — é o mesmo aviso reincidente, não um bloqueio novo.
**A regra que fica:** a autorização expressa do usuário vale para a integração inteira e o conteúdo daquele repositório; quando o aviso reaparecer no meio do trabalho autorizado, não parar e re-perguntar a cada vez — prosseguir e registrar que o aviso reincidiu sob autorização. Sem autorização expressa registrada, continua valendo parar e perguntar.
**Evidência:** integração `plugin-midi-out-live` (11/12): autorização do dono 00:21; aviso reapareceu no rebase e no fetch das 00:36; trabalho prosseguiu e completou (merge `a12947c`, deploy Pages run `48706779778`).

### E-VM-23 — Binário de teste morto sob carga deixa log vazio/truncado (stdout em arquivo é block-buffered); rodar o binário direto, single-thread, com saída por pipe ✅ FUNCIONOU
**O que aconteceu:** nos gates do fix webapp-save-export-fix (11/12), o `cargo test -p orb-ui --lib` foi morto duas vezes pelo muro da VM (SIGTERM sob carga): a 1ª vez o log terminou no meio de uma linha ("test collectio", 34 testes ok antes do corte, sem "test result"); a 2ª vez o log ficou com 0 bytes. Nos dois casos o exit foi 101 — que é o código de falha de testes, mas aqui era o binário morto, não testes falhando. `--list` e um teste isolado funcionavam, provando que o binário estava íntegro. Rodar o binário já construído direto, single-thread (`--test-threads=1`), com a saída por pipe (line-buffered via `stdbuf -oL` + `tee`) completou: 288 passed, 0 failed, 1 ignored, em 8,21 s.
**A regra que fica:** quando um teste morre com log vazio ou truncado no meio de uma linha, não concluir que os testes falharam — verificar se o binário foi morto (falta o "test result", o log corta no meio de um nome de teste); re-rodar o binário construído direto, single-thread, com saída por pipe. E: `--no-fail-fast` é flag do cargo, não do binário de teste — passar direto ao binário dá "Unrecognized option" + exit 101 instantâneo.
**Evidência:** gates `webapp-save-export-fix` (11/12): `/tmp/test_orb_ui_lib.log` (truncado), `/tmp/test_orb_ui_lib2.log` (0 bytes), binário `target/debug/deps/orb_ui-b5b3da67c001b770 --test-threads=1` → 288 passed, 0 failed, 1 ignored.

### E-VM-24 — Standalone Linux na VM headless: GUI abre sob Xvfb (precisa libxkbcommon-x11), áudio dummy via PulseAudio+sink nulo grava a saída, mas o transporte do GUI fica silencioso ⚠️ PARCIAL
**O que aconteceu:** por ordem do dono (11/12 15:30 -03), o standalone Linux da release v2026.1211.1344 foi instalado em `~/workspace/standalone-linux/` (tarball x86_64, SHA256 conferido) e testado sob Xvfb. Sem `libxkbcommon-x11-0` o GUI panica na abertura ("Library libxkbcommon-x11.so could not be loaded"); com ela, abre, renderiza o rack inteiro, carrega .rbs e responde a cliques sintéticos (`xdotool`). Sem ALSA/hardware, o app abre sem som e avisa. Com PulseAudio + sink nulo (`reborn_null`) e `~/.asoundrc` apontando para `type pulse`, o dispositivo abre (44,1 kHz) e a saída é gravável pelo monitor (`ffmpeg -f pulse -i reborn_null.monitor`) — mas o transporte do GUI ficou silencioso (underrun na abertura, gravação -91 dB; buffer 512 piora: erros `snd_pcm_avail_delay`). O ALSA `null` puro abre sem ritmo real (CPU ~81% girando). O áudio do pacote está provado por `orb-play` (gravado mean -13,6 dB pelo mesmo sink) e `orb render` offline (mean -9,4 dB) — o silêncio é do caminho GUI+ponte ALSA->Pulse nesta VM, não dá para afirmar defeito em hardware real.
**A regra que fica:** standalone Linux é rota de teste válida nesta VM para UI/comportamento/CLI sem navegador: `~/workspace/standalone-linux/run.sh [SONG.rbs]` (sobe Xvfb, sink nulo e o GUI; README na mesma pasta com screenshot/clique/gravação). Dependências apt são efêmeras (reinstalar após restart: xvfb, mesa-vulkan-drivers, libegl1, libxkbcommon-x11-0, xdotool, pulseaudio, libasound2-plugins). Áudio em tempo real do GUI NÃO está provado aqui — provar som é via `orb-play` gravado ou render offline; e nada disso substitui o teste web (wasm/save-export) nem o Mac do dono. Parar o app com `pkill -x OpenRB-338` (`pkill -f` com o caminho casa com o próprio shell).
**Evidência:** `~/workspace/standalone-linux/README.md` e `test/` (shot-01-aberto-crop.png, shot-02-play-crop.png, gravacao-orbplay.wav mean -13,6 dB, gravacao-play.wav -91 dB, render-acid-brain.wav mean -9,4 dB), 11/12/2026.

### E-VM-25 — Screenshot em alta do standalone: `--size` manda no PNG, `--ppp` não amplia ✅ FUNCIONOU
**O que aconteceu:** na troca da hero do site pela skin nova (11/12 19:28 -03, escolha do dono: screenshot do app ao vivo), a 1ª captura `--demo --size 624x740 --ppp 3 --screenshot` saiu 624×762: o `--ppp` escala a UI dentro da janela, não amplia o PNG — e, com config isolada sem o marcador, o aviso "Downloading the standard mods" cobriu o rodapé. A captura certa foi `--demo --size 1872x2220 --ppp 1 --screenshot` (PNG 1872×2242 = painel + barra de menu de 22 px; crop do menu → painel 1872×2220), com `ORB_UI_CONFIG` isolada (`theme = "modern"`) e o marcador `mods/.standard-mods-downloaded` ao lado da config para não sair o aviso. A skin da release instalada era a do main: o diff release→main não tocava `assets/ui` nem `site`, então não foi preciso compilar nem competir por Cargo com outra frente.
**A regra que fica:** screenshot de divulgação sai do app ao vivo com `--size` no tamanho final do painel e `--ppp 1`, config isolada no tema certo e marcador de mods padrão presente; conferir antes se a skin mudou entre o binário instalado e o main (diff em `assets/ui`) — se não mudou, o pacote instalado basta.
**Evidência:** frente `imagem-skin-pages` (11/12): PNG 1872×2242, painel 1872×2220, FX creme e RBR 707 pixel-verificados; evidência em `~/workspace/scratch-imagem-skin-pages-live/`.

### E-MIDI-01 — Mapa de controladora de terceiros: converter o DADO, nunca o código; script-binding não diz a função ✅ FUNCIONOU
**O que aconteceu:** na biblioteca massiva de controladoras (11/12 21:44, ordem do dono), a fonte primária DJ é o Mixxx (144 presets `.midi.xml`, GPL-2.0-or-later → nosso GPL-3.0-only pela opção "or later", crédito ao `<author>` de cada mapa). Mas 67% dos controles são `script-binding`: o `<key>` é nome de função JavaScript, não função declarativa — sem ler o JS não se sabe o que o controle faz (shift, jog, modos de pad). Presets só-JS (BCR2000, DDM4000) nem controles XML têm. Número MIDI é fato extraível; arquivo/código/texto alheio tem licença própria.
**A regra que fica:** converter só o dado de mapeamento (status/nota/CC + função quando declarativa), creditar fonte/autor/licença em cada mapa, marcar confiança (verified fabricante / community Mixxx-Ardour / unverified fórum até validar schema+consistência); controle script-binding ou DJ-only (cue/crossfader/sync) entra SEM vínculo, disponível para Learn — nunca chutar função nem copiar JS. Reconhecimento é por nome de porta (padrão mais longo vence); VID/PID é reforço (usb.ids é incompleto: BCD2000/3000 fora dele). Biblioteca cresce por arquivo em `controllers/` + índice regenerado, sem mexer no programa.
**Evidência:** branch `controllers-biblioteca` (11/12): conversor `tools/controllers/convert_mixxx.py`, crate `orb-controllers`, `docs/controllers.md`, skill `reborn-controladoras`; pesquisa de fontes com licenças em `~/workspace/scratch-controllers-fontes/relatorio-fontes.md`.

### E-VM-26 — Nesta VM só a versão mais recente: release nova substitui e a antiga sai ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (11/12 21:54 -03): desinstalar versões antigas de standalone/plugins/Live PA nesta VM Linux e usar sempre a mais recente. Inventário: standalone v2026.1211.1344 em `~/workspace/standalone-linux/` (pacote 260 MB + tarball 137 MB) e bundles VST3 debug de teste em `scratch-vst3-host-test/bundles` e `scratch-live-host-test/bundles` (1,2 GB cada). Instalada a release vigente v2026.1211.1902 (tarball Linux x86_64, SHA256 conferido contra o `SHA256SUMS.txt`), verificada antes de remover a antiga: standalone e Live PA abrem sob Xvfb (screenshots `test/*-1902.png`), os 5 plugins carregam no vst3-host com `version="2026.1211.1902 (bd32a8a)"`. Removidos pacote/tarball antigos e os dois diretórios de bundles debug; evidências (logs, screenshots, relatórios) e worktrees/targets das frentes ativas intocados.
**A regra que fica:** a cada release nova, atualizar `~/workspace/standalone-linux/` (baixar, conferir SHA, instalar, atualizar `run.sh`/README, verificar os três) e remover a versão anterior inteira — nunca acumular versões instaladas nesta VM. A release vigente é a "mais recente instalável"; main à frente sem release não vira instalação por build local salvo ordem expressa.
**Evidência:** `~/workspace/standalone-linux/README.md` (regra permanente + SHA) e `test/standalone-1902.png`, `test/live-1902.png`, 11/12/2026.

### E-LIVE-01 — Learn/bind sem semear o soft takeover: o primeiro giro não cruza e nada acontece ✅ FUNCIONOU
**O que aconteceu:** na correção do Live PA (11/12), o teste Learn bind→fire falhou: bind com CC=0, giro para 127, nenhum efeito. O soft takeover só libera quando o valor físico cruza o do software — mas a primeira leitura vista era o próprio 127, sem posição anterior para cruzar. A mensagem de bind já traz a posição física do knob; sem registrá-la, o cruzamento nunca é detectado no primeiro giro.
**A regra que fica:** ao vincular um knob no Learn, semear o takeover com o valor da mensagem de bind (`SoftTakeover::seed`); o próximo movimento cruza de verdade. Vale para qualquer pick-up: sem posição física anterior conhecida, salto grande não é cruzamento.
**Evidência:** `live::tests::learn_bind_fire_remove_and_codes_round_trip` vermelho → verde após o seed, branch `live-pa-performance-classica`, 11/12/2026. Na mesma frente: sem dispositivo de áudio o Live PA removia os links e nem LOAD funcionava (agora carrega sem som com aviso, como o standalone); rescan de portas MIDI a cada frame travava a janela na VM sem /dev/snd (throttle 500 ms nos dois apps); catálogo clonado por frame (Arc + estilos em cache).

### E-MIDI-02 — Plugin VST3 não sabe qual controladora está conectada: reconhecimento automático é impossível, seleção manual é o desenho ✅ FUNCIONOU
**O que aconteceu:** revisão P0→P2 + controladoras (11/12 23:13, dúvida do dono se o sistema de controladoras no plugin deve ser o mesmo do standalone/Live). No VST3 o `Event` só carrega busIndex/sampleOffset/canal/payload; CC chega como parameter change via `IMidiMapping`; `IPlugInterfaceSupport`/`IMidiMapping2` não expõem dispositivo; UMP/MIDI 2.0 está fora do SDK e identidade seria MIDI-CI, que o host não repassa; CLAP idem (note ports declarados pelo plugin). O plugin não recebe nome de porta em nenhum caminho do nice-plug.
**A regra que fica:** mesmo formato de mapa e mesma crate em todos os apps; standalone/Live PA reconhecem pelo nome da porta (são donos das portas), plugin tem seleção manual do mapa no editor, compilado em tabela RT (MapRuntime::feed aloca — nunca cru na thread de áudio), Learn como override, persistência id+sha+JSON embutido no estado. Vocabulário de alvos precisa de registro canônico nome→parâmetro para alcançar os knobs (hoje ~22/250).
**Evidência:** auditoria 11/12 23:13 (plugin `10ef85e`, biblioteca `57c2f38`); docs Steinberg Event/IMidiMapping2; skill `reborn-controladoras` § Revisão P0→P2.

### E-MIDI-03 — Mapa de controladora só é real com registro canônico + tabela compilada + scanner/gerador ✅ FUNCIONOU
**O que aconteceu:** ligar a biblioteca nos apps (11/12 23:20) e scanner/gerador (23:37). Três armadilhas: (1) vocabulário sem registro nome→parâmetro alcança ~22/250 — knob nomeado não existia nos mapas; (2) `MapRuntime::feed` aloca e clona controles — cru na thread de áudio quebra no_alloc; (3) mapa achado pode estar errado p/ a unidade e desconhecido ficava sem caminho.
**A regra que fica:** registro canônico único resolvendo todo target vinculado (teste de cobertura sobre a biblioteca inteira); mapa compilado uma vez fora da thread RT e aplicado sem alocação com o mesmo pickup do Learn; scanner identifica, teste guiado valida controle a controle, gerador guiado produz mapa v1 validado salvo na instância e exportável/importável — nada enviado sem o usuário.
**Evidência:** branch `controllers-apps` sobre `cf2c0de`; testes sintéticos Linux standalone/Live/plugin + cobertura 205 mapas.

### E-MIDI-04 — Declarado no doc/teste não é ligado no caminho real: smoothing, pickup e lista existiam sem chamador ❌ DEU ERRADO
**O que aconteceu:** revisor DEVOLVER da branch `controllers-apps` (12/12 02:28): `apply()` chamava `tick(1000.0)` e anulava o smoothing que o doc anunciava (teste usava o `smooth` privado, não o caminho público); `set_software_value` nunca era chamado fora de teste — pickup não semeado, knob fora de posição pulava, e ainda caía no Standard; `no_function_in_plugin` existia sem ser exibida; teste guiado reprovava o controle seguinte com o rabo do sweep de um knob absoluto; Learn override só por número de CC no standalone e sem checagem no plugin.
**A regra que fica:** função anunciada exige chamador no caminho real dos três apps + teste pelo caminho público (apply+tick com dt real, feed com Learn ligado, janela exibindo a lista). Pickup semeia do snapshot na carga/troca e atualiza por frame/bloco; mensagem reivindicada pelo mapa não cai no Standard enquanto o pickup espera. Teste guiado ignora repetições de controle já respondido. Precedência Learn > mapa é por fonte+canal+CC/nota, com Learn armado capturando antes do mapa.
**Evidência:** correção sobre `27abba1` (P2+Live PA): testes sintéticos por defeito em orb-controllers/orb-player/orb-ui/orb-plugin.

### E-VM-27 — Release nova na VM: dependências apt somem no restart e o GUI/Live morrem na abertura ❌→✅
**O que aconteceu:** na atualização para a v2026.1212.1137 (12/12), standalone e Live PA novos morreram sob Xvfb: `Library libxkbcommon-x11.so could not be loaded` (GUI) e `WGPU error: Failed to create surface` (Live PA). Não era defeito da release — os pacotes apt instalados em 11/12 (libxkbcommon-x11-0, mesa-vulkan-drivers, libegl1, xdotool, pulseaudio) são efêmeros e sumiram num restart da VM; foi preciso `apt-get update` antes (sem ele, "Unable to locate package").
**A regra que fica:** ao verificar release nova nesta VM, se GUI/Live morrerem na abertura, reinstalar primeiro as dependências (`apt-get update && apt-get install -y xvfb mesa-vulkan-drivers libegl1 libxkbcommon-x11-0 xdotool pulseaudio libasound2-plugins ffmpeg`) e repetir o teste antes de suspeitar do binário. Diálogo de erro MIDI na abertura é esperado (VM sem /dev/snd), não é falha.
**Evidência:** `~/workspace/standalone-linux/test/standalone-1137.png`, `live-1137.png`, logs `app-1137.log`/`live-1137.log`, 12/12/2026.

### E-RUST-01 — Baseline vermelho crônico esconde regressão RT: no_alloc 409 normalizado ❌ DEU ERRADO
**O que aconteceu:** auditoria completa (12/12, main `c555fcf`, ordem do dono buscar skills Rust dev/correção + docs VST Rust): `no_alloc` falha com 409 alloc/free no `process` e virou "baseline conhecido", enquanto o doc afirma "nothing allocates in process". Sem o gate verde, alocações novas entraram sem serem vistas: vec! por nota no single de módulo, MIDI out alocando por bloco, clone de Vec a cada StudioParam, try_lock de controladora por bloco (contenção faz nota soar no roteamento errado) — nenhum dos 4 caminhos coberto pela sessão do teste. Idem 2 falhas do player: teste stale, não defeito.
**A regra que fica:** gate RT cobre caminho condicional (pattern/parâmetro/load/transpose/mapa/captura/MIDI out/módulo), não só bloco estacionário; baseline vermelho só com dono, causa e task — teste stale corrige na hora; mapa compilado via triple-buffer/ArcSwap, descarte via garbage ring, catch_unwind também no process. Skills: `reborn-rust-dev-correcao` + `reborn-vst-rust-docs` (fontes auditadas com licença/crédito; nunca executar instalador de skill de terceiro).
**Evidência:** auditoria somente leitura sobre `c555fcf` com arquivo:linha; fontes BeautifulRust (MIT), po4yka (BSD-3), Steinberg SDK MIT 3.8, nice-plug ISC.
**Resolução (12/12, branch `plugin-rt-no-alloc`):** os 409 eram uma única criação — o Studio com o convolver da sala sintética construído na thread de áudio na primeira caixa de settings (backtrace no alocador contador provou; o clone de dedicated por StudioParam, hipótese inicial, era real mas não era a fonte dos 409). Studio sobressalente da thread principal + reposição por comando; clone eliminado (sync in-place + pool de estados de rack); nota de módulo inline; MIDI out reutilizável; mapa em triple-buffer; captura lock-free. Gate estendido aos caminhos condicionais: 0 eventos em 44.1/48/44.101 kHz e nos condicionais. Lição: baseline com número redondo de centenas = uma construção pesada escondida, não vazamento por bloco; segmentar o teste e capturar backtrace antes de corrigir por hipótese.

### E-UI-01 — Design de áudio tem número: alvo, contraste e estado se medem, não se acham ❌→✅
**O que aconteceu:** expansão de layout/design+usabilidade (12/12, ordem do dono) revisou o Reborn contra fontes auditadas (NN/g, WCAG 2.2, HIG/Material, guias VST, egui): Live PA no celular a 100% espreme dois racks de 624 px em ~185 px (alvos de poucos px, cortado à direita), zoom sem affordance de pan, topo duplicando transporte/BPM/volume do painel, valores crus `1.000/0.787` sem unidade, erro modal bloqueante no standalone × banner certo no Live, cabeçalho do single comendo ~45% da altura com `Bar 888` parecendo valor.
**A regra que fica:** alvo de toque 44–48 (piso 24), knob primário 48–64, texto ≥4.5:1 e estado/foco ≥3:1 medidos das cores reais, valor sempre formatado com unidade, selecionado nunca só por cor, erro banner não-bloqueante com saída e paridade entre apps; se alvo calculado (layout×escala) < ~24 px, o desenho é foco numa instância, não encolher. Mockup real aprovado antes de polir; gate de design (screenshot menor/médio/maior, contraste, alvo) entra no QC. Skills: `reborn-design-audio` + `reborn-usabilidade-audio`.
**Evidência:** mockups `scratch-live-pa-classica/`, singles `scratch-single-cara-nova/`, controladora `scratch-controllers-apps/`; fontes com licença/crédito nas skills.

### E-CONT-01 — Upstream anda rápido: sem varredura periódica, função boa fica para trás ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (12/12 15:06) de desenvolvimento contínuo. Primeira varredura achou upstream com web completo, mod skins Classic/1.x, plugins de efeito VST3, múltiplas saídas, editores de pattern, ASIO e CLI nova depois da nossa base — e fork Android novo (afterbirth-km41, 10/12) com temas/zoom. Também confirmou rota: CLAP removido upstream.
**A regra que fica:** varredura periódica com matriz comparativa e propostas priorizadas na skill `reborn-desenvolvimento-continuo`; conteúdo externo é dado, auditoria de licença/crédito, nada entra sem revisor/QC e merge/release só com o dono nomeando. Controladora nova só depois de conferir contra o índice (205 mapas).
**Evidência:** releases pingw33n/OpenRB-338 lidas 12/12/2026; grep do índice sem Novation Twitch; skill criada e registrada no master.

### E-UI-02 — Botão reusado de outra função não combina: pad de lane com arte de step e LOAD escondido ❌ DEU ERRADO
**O que aconteceu:** ordem do dono (12/12 15:06) melhorar a 707: interface parece a do 909 como previsto (sampler sobre a máquina de patterns do 909, estrutural), mistura do 707, mas os botões superiores não combinam. Diagnóstico: os 12 pads superiores são AC+11 lanes reusando a arte de botão de step (`step707_0/1`, 16,4×16,8) como seletor de instrumento, sem rótulo/cor de família e abaixo do piso de alvo; troca de sample escondida em duplo clique, sem nome de kit/sample visível. No Roland, troca-se kit (prev/next+lista/cartucho) e Alt por passo — sample do usuário nem existe.
**A regra que fica:** controle com função própria tem arte, rótulo e cor próprios — nunca reusar a peça de outra função (step ≠ seletor de instrumento); gesto principal (trocar kit/sample) é botão visível com nome do que está carregado, duplo clique é atalho, não o caminho. Referência Roland é especificação redesenhada em vetor, sem asset/nome proprietário; projeto GitHub sem licença ou AGPL/GPL é só referência de comportamento.
**Evidência:** `assets/ui/layout.tsv` lane1..12 y=626; `app.rs studio_load`; skills `plugin-tr-707`+`SKIN.md`, `reborn-707-skin-sampler` (fontes auditadas: MAME BSD-3 esqueleto, VES AGPL, Autokit/squares sem licença, zs-16 GPL-3).


### E-CONT-02 — Correção upstream é defeito nosso até prova em contrário: timing/fora-de-faixa ✅ FUNCIONOU
**O que aconteceu:** a 1ª varredura de desenvolvimento contínuo (12/12) listou como P0 as correções upstream de timing/fora-de-faixa. Conferidos no nosso código, os três defeitos existiam: pattern length 0 (divisão do original sem fault tipado), bytes >127/pattern >31 lidos sem o comportamento do original (knob `&127` em vez de clamp, header sem `object_byte`), e drift do plugin dependente do tamanho do buffer (tick exato variava com o bloco). Correção adaptada de OpenRB-338 task-337/341/263 (pingw33n, GPL-3.0, crédito), preservando divergências nossas deliberadas (resonance 303 via `live_value`; ClockMode Follow/FreeRun/Hold). Integrado 12/12 no main `b1e0901` após rebase sobre `70cab02` (conflito só em `memory/state.md`, dois lados preservados; auto-merge em `core.rs` manteve âncora HostClock + P0 RT).
**A regra que fica:** correção upstream em área compartilhada entra na fila como P0 e se confere no nosso código antes de classificar como "função nova"; adaptar comportamento com crédito, nunca copiar sem auditar licença; divergência deliberada nossa se registra no doc/teste (`byte_overrun.rs`, OB-27/OB-29), não se reverte em silêncio; corpus byte-idêntico fora do defeito é o gate que prova que só o defeito mudou.
**Evidência:** branch `upstream-timing-fora-faixa` `2650cf9`→rebase `fc6ea13`, merge `b1e0901`; gates pós-rebase jobs=1: fmt nightly pinado limpo, clippy engine/cli/plugin `--all-targets -D warnings` limpo, `corpus_golden` 4/4, `byte_overrun` 3/3, plugin timing 6/6, note_clock 10/10. Skill: `reborn-desenvolvimento-continuo`.

### E-PLUGIN-01 — Guard no editor não basta: process sem catch_unwind derruba a DAW ✅ FUNCIONOU
**O que aconteceu:** auditoria P1 (12/12): editor tinha `catch_unwind`, `process` não — panic no áudio atravessava o `extern "C"` do nice-plug e abortava a DAW. Item 9 (13/12): guard na chamada inteira compartilhada rack+singles (`process_host`), activate/estado também; panic contido = silêncio main+aux + latch até reativação + status visível, nunca continuar com estado meio-quebrado. Probe de arquivo: cada byte do .rbs em 255/128/0 e 3000 mutações multibyte, 0 panics (clamp task-341 já estava no main; virou teste permanente `byte_overrun`).
**A regra que fica:** toda entrada FFI do plugin com guard (process, activate, estado, editor); caminho feliz sem alocação/lock (gate `no_alloc` prova); depois de panic contido, silenciar e só reviver com engine nova na reativação — e re-reservar buffers tomados (`mem::take`) na main thread, senão o próximo process aloca. Guard é rede, não conserto: input conhecido se valida/clampa na carga.
**Evidência:** branch `plugin-crash-guard` sobre main `c230fe6`; gates fmt nightly pinado, clippy plugin/single/engine `-D warnings`, lib 80/80, state 10/10, single 303 1/1, `no_alloc` 5/5, `byte_overrun` 4/4, `corpus_golden` 4/4; exports do single bloqueado por disk quota da VM. Skill: `reborn-rust-dev-correcao`, doc `docs/plugin.md` §15.


## 9.x Camelot/Círculo de Quintas nas skills de música (13/12/2026)

**O que aconteceu:** kits 707 passaram a ser gerados com análise sample a sample (nota fundamental, tuning) e tonalidade Camelot por kit/sample, mas nenhuma skill tinha Camelot/Círculo de Quintas (grep: zero ocorrências) — a teoria existente (§8 de `reborn-teoria-musical`) cobria tônica/modo, não compatibilidade entre kits/mods.
**A regra que fica:** teoria central única em `reborn-teoria-musical` §10 (tabela 1A–12B, relativos, ±1, +2, afinação kick/toms/baixo/303, por estilo); skills de estilo e de kit só referenciam + específico, sem duplicar tabela. Todo kit/mod cataloga código Camelot + tônica + modo (modo sempre anotado: Camelot só nomeia maior/menor natural) e nota fundamental/tuning por sample tonal.


### E-MOD-37 — Reorganizar mod por Camelot é permutar, não reafinar ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (13/12 16:50) reorganizar mods HT/DnB pela Roda de Camelot, sample a sample. 450 mods medidos (nota/cents/confiança por slot); slots afinados confiantes fora da escala: HT 582, DnB 701. Reorganização por permutação ótima (Hungarian) por slot entre mods da mesma família — 1.288 atribuições, ofensores → 0/0, áudio byte a byte intacto, multiset por slot idêntico, INFO intacto. Repack em Python espelhando `recrypt.rs` (pad recalculado, key pages na janela) sem binário `orb`.
**A regra que fica:** harmonia de coleção se conserta permutando samples entre mods do mesmo slot/família (preserva áudio, unicidade e correções de tipo anteriores); pitch-shift só sem doador compatível. Slots de frente em andamento (retoque DnB CP/HT/MT) fora da permutação. Raiz DnB por consenso declarada (808BD é core idêntico, não referência). Skills: teoria central `reborn-teoria-musical` §10, método em `reborn-criacao-mods-songs`.
**Evidência:** branch rb-mods `mods-camelot-ht-dnb`; `tools/mods-o dono-matic/camelot/` (analyze/plan/apply/validate, relatório); validação AIFF puro/pico/INFO/unicidade OK. Ouvido do dono = QC final.

## 10. Skills relacionadas

- `skill-master-reborn` — mapa ramificado das skills do Reborn; esta skill está registrada na §6 (Desenvolvimento).
- `skill-master-desenvolvimento` — master de desenvolvimento; esta skill está registrada na §3 (QC e processo).
- `qc-reborn-338` — o QC que certifica cada tarefa antes de reportar "pronto"; o §1.2 desta skill adiciona o item "a lição foi registrada?".
- `qc-reborn-338` — gates (`qc.sh`, fmt pinado, clippy, `corpus_golden`), falhas conhecidas e o muro da VM.
- `reborn-codigo-master` — arquitetura do master + tabela das branches (onde cada coisa mora).
- `reborn-criacao-mods-songs` — guia consolidado de criar mods e demos (o §6 desta skill alimenta as regras de lá).
- `reborn-masterizacao` — exemplo de skill de spec aterrada no código (§8, arquivo:linha) — o modelo de como documentar sem inventar.
- `pedidos-admin` — todos os pedidos do dono por tema, com citação original e status com evidência — a fonte de "quem pediu o quê".
- Regra de Ouro (06/12/2026) e Regra das skills (10/12/2026): `~/AGENTS.md` e `~/workspace/custom-skills/skill-master-reborn/SKILL.md`.

### E-IA-01 — Skill de produção musical do Claude se adapta como método, nunca se instala ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (13/12/2026 17:03) de buscar skills de produção musical para Claude. Achadas e auditadas: bitwize-music-studio/claude-ai-music-skills (63 skills Suno, CC0-1.0), owoevan-dev/music-skill (MIT, Surge GPL), EtienneLescot music-studio, jamcgrath music-composer, crunkkid411 music-theory-engine, tubone24 midi-generation, skills Demucs (MIT). Nenhum malicioso/obfuscado confirmado; nenhum script executado/instalado.
**A regra que fica:** adaptação é de método reescrito com crédito na skill ramificada `ia-producao-musical` (prompt em camadas/metatags/negative, stems locais→kit/mod, inpainting de seção, brief→motif→curadoria); modelo externo é opcional, motor local offline-first manda; teoria/Camelot/Círculo de Quintas ficam centralizados em `reborn-teoria-musical` §10, sem duplicar tabela.
**Evidência:** `custom-skills/ia-producao-musical/SKILL.md` criada e registrada em `ia-master` + `skill-master-reborn` §7 (13/12/2026).

### E-KIT-01 — Kit harmônico se gera com análise medida e índice versionado, não se monta à mão ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (13/12/2026) de muitos kits 707 harmônicos baixados pelo app. Entregue: 48 kits Camelot (8 estilos × 6, A×3/B×1) gerados deterministicamente por `tools/707-kits/build_library.py` a partir de análise sample a sample de 1.740 fontes (autocorrelação corpo/cauda, confiança ≥0,35 para declarar nota, hats/pratos `null`+centroide), tuning fino por resample ≤120 cents com re-medição |cents| médio 5, índice `reborn-707-kit-index` v1 com nota/hz/cents/Camelot por kit e lane + sha256/source/credit/license, hospedado em `esaaraujo-lab/reborn-338-samples` `kits/` para o app baixar/cachear sem deploy.
**A regra que fica:** kit novo entra por regeneração + `--selftest`/`--validate` verdes + push do índice, nunca editando kit/índice à mão nem chutando nota; só sample própria/livre (fábrica Ableton/Kontakt/BFD/Reason/Roland nunca); teoria/Camelot centralizados em `reborn-teoria-musical` §10 e o sistema inteiro guiado pela skill ramificada `reborn-707-kits-biblioteca` (ordem "Tudo com skills", 13/12 17:06).
**Evidência:** `kits/index.json` 48 kits + `kits/analysis.json` 1.740 fontes no repo de samples; skill `custom-skills/reborn-707-kits-biblioteca/SKILL.md` registrada em `skill-master-reborn` §6 + `INDICE-SISTEMA.md` (13/12/2026).

### E-IA-02 — Motor externo entra como ideia/MIDI, pattern final é local e validado ✅ FUNCIONOU
**O que aconteceu:** ordem do dono (13/12/2026) de motores externos p/ MIDIs/linhas de baixo das .rbs e mods perfeitos, "tudo com skills". Entregue: skill `ia-motores-externos` + `tools/motores-externos/pipeline.py` (registro Suno/Udio/Lyria/Stable/Riffusion/ElevenLabs+local, prompt Camelot, MIDI de baixo → quantização 16 steps com snap de escala declarado/accent/slide → `.mid` + `.rbs` RBS 4.2 via `orb from-json`, validação info+round-trip+render; análise sample a sample p/ mods). Só Suno Studio exporta MIDI nativo; resto é stem/transcrição local. Chaves só no cofre, sem chave fluxo local completo.
**A regra que fica:** motor externo nunca é requisito nem escreve o pattern final; .rbs gerado só entrega com round-trip de steps idêntico e render com som; pitch de lane de ruído não se declara sem confiança (E-KIT-01).
**Evidência:** `tools/motores-externos/exemplos/` — baixo Fá menor 4A 160 BPM → steps com correção E→D# declarada, round-trip idêntico, render RMS 835,3; manifesto dos 15 samples do Techno 01 (13/12/2026). Não testado: geração real nos motores (conta/chave do dono) e ReBirth stock no Mac.

### E-WEB-16 — Web sem autosave perdia edição; salvar no GH é fork/PR, nunca escrita direta ✅ FUNCIONOU
**O que aconteceu:** o dono (13/12/2026 17:11-17:13): web não salvava, salvar direto no GitHub, qualquer usuário deixa faixa no GH. Causa: só settings iam ao localStorage, documento nunca persistia. Correção ac055caa (main+deploy Pages 49167911509, wasm ao vivo conferido) + ab216f6e (branch web-autosave-github, aguardando integração): autosave da .rbs composta em localStorage, primeira escrita imediata/cadência 2s/hash, restauração só em load simples (link/radio não apagam), File > Salvar no GitHub com token do usuário só no navegador/api.github.com — direto no repo dele ou contribuição fork→branch→commit songs/Contribuicoes→PR com crédito/moderação em rb-songs.
**A regra que fica:** persistência web prova salvar-fechar-reabrir e link/radio não apagam trabalho; contribuição pública nunca ganha escrita no repo principal; clippy wasm32 -D warnings é gate (if colapsável derrubou o job wasm no CI).
**Evidência:** revisor independente MERGE; CI autosave 3/3 nos 3 SO (run 49167898663, demais falhas pré-existentes); prova no navegador real = teste do dono.

### E-WEB-17 — Live web sem som: recovery sem rebuild resume contexto fechado ❌→✅
**O que aconteceu:** o dono (14/12/2026 09:50) carregou duas faixas no Live do Open-Reborn e não saiu som. Causa: o Live web nunca ligou a recuperação task-329 do app principal — a máquina `Recovery` fecha o AudioContext quebrado e pede `Rebuild` no gesto, mas sem `enable_rebuild` o gesto só dava `resume()` no contexto fechado: silêncio permanente até recarregar, Play mostrando, sem status. Agravante: `dj_enter(DjMix::default())` (xfade 0) deixava a instância B muda até o primeiro frame.
**A regra que fica:** todo dono de `WebOutput` liga o pacote inteiro — `enable_rebuild` + `poll_recovery` (reconnect+reload de TODAS as instâncias/nós) + `take_stopped` + status `audible` + `set_stop_on_hidden` iOS; mix de performance entra no centro (xfade 0,5), nunca no default DJ. Prova de som web sem navegador: loopback remote+worklet com RMS por instância e no mix.
**Evidência:** branch `live-web-sem-som-1412` (base 07db82f): teste `web_loopback_both_instances_render_sound` RMS A/B/mix >0,001, suíte orb-live-pa 24/24, clippy nativo limpo, check wasm orb-live ok; build release morreu por quota da VM; prova no aparelho = o dono após integração/deploy/sync Open.

### E-MST-01 — Preset de master sem roda de produção ❌→✅
**O que aconteceu:** revisão 14/12/2026 (ordem do dono) achou a skill `reborn-masterizacao` com zero Camelot: presets conferiam LUFS/TP mas não lado da roda, raiz vs HPF/crossover mono. Divergências irmãs: mono DnB 120 Hz contra grave mono <200 Hz de `ia-drum-and-bass`; TP tabela≠arquivo em dubstep/melodic; techno TP −0,1 acima do teto club −0,3 da própria §6.1.
**A regra que fica:** todo preset declara lado da roda + regra HPF abaixo do fundamental da raiz e mono acima dele (§6.2); master não corrige harmonia fora da roda; tabela §6 e arquivo do estilo têm que bater número a número.
**Evidência:** §6.2 + seção Camelot nos 14 arquivos de `estilos/`; correções DnB mono 150–200, techno TP −0,3, dubstep/melodic/hardstyle/neuro TP −1,0 club / <−2 streaming.

### E-MST-02 — Biblioteca de presets ampla com fonte auditada ✅
**O que aconteceu:** ordem do dono 14/12/2026: buscar presets completos em GitHub/VSTs/cursos/tutoriais e adaptar tudo para eletrônica. Auditoria: audio-mastering-mcp MIT (método confere), saranta SSFL e MAGOS proprietários (só fato público creditado), mastacraf sem licença (só método). 14 presets novos (trap→atmospheric-dnb), total 28, índice `presets-index.json`.
**A regra que fica:** fonte externa entra como valor factual adaptado + crédito por arquivo; texto/código proprietário nunca; preset novo sem índice não existe.

### E-MST-03 — WIP pausado em base antiga reconcilia por cherry-pick com IDs apensados ✅ FUNCIONOU
**O que aconteceu:** masterização completa pausada sem commit em base antiga (c7adf26) enquanto main ganhou P2 (250 params VST3) e wire 40-42. o dono decidiu D-MST-4 (14/12/2026): preset dentro do .rbs; e biblioteca online de presets igual kits 707. Reconciliação: commit de preservação do WIP, worktree nova de origin/main, cherry-pick resolvendo 8 conflitos — params mastering apensados após os 250 (417, IDs intactos), wire 43/44/45, sync_studio_fx estendido in place (task-409), StudioState compartilhado carregando MBUS/MSTR/VSTR, export padrão removendo os chunks. Biblioteca `preset_library.rs` espelha `kit_library.rs` (índice `mastering/index.json` no reborn-338-samples, SHA-256, cache, offline embutidos/cache); MBUS v2 grava nome do preset online, valores do chunk mandam. União cega de conflitos perdeu fechamentos compartilhados (`}`/`];`) e um edit atingiu o build do Bcsh em vez do Mbus — fmt/parse pegou.
**A regra que fica:** WIP pausado se preserva em commit antes de mexer; parâmetro/wire novo só apensa após os existentes; conflito resolvido por união exige conferir fechamentos compartilhados e rodar fmt antes de compilar; quota de disco da VM (EDQUOT) mata gate no meio — liberar target da própria worktree e declarar o gate não rodado, nunca afirmar verde.
**Evidência:** branch `masterizacao-preset-rbs` 888bd779 pushada (base 9a147e6): corpus_golden 4/4, mastering_identity 2/2, preset_library 3/3, rbs round-trip; samples 33be213 com índice ao vivo conferido no raw (14 presets). Não rodados por EDQUOT: params do plugin, clippy, check live-pa — integração/CI. Sem merge/release; revisor independente pendente.

### E-MST-04 — Preset calibrado pela coleção, não só pela literatura ✅
**O que aconteceu:** ordem do dono 14/12/2026 21:06: analisar todas as músicas do repositório, todos os mods, presets novos 808/909 e estilos para presets perfeitos. Censo 13.404 músicas (6.524 únicas) + 845 mods (731 com slots 808/909 medidos) + 240 kits + amostra renderizada estratificada por estilo/BPM (409 renders, 382 válidos, LUFS/TP/espectro/Camelot ponderado por pattern usado). Achado central: coleção crua já clipa (TP mediano +0,5 dBTP, LUFS mediano −11, correlação 0,997) — preset sem ganho de entrada calibrado por estilo ou não chega no alvo ou esmaga quem já está alto. Camelot ponderado por todos os patterns (usados ou não) enviesa pra 5A/8B; ponderar pelo uso na song. `--mod-dir` no render custa ~17 s/música (varre a pasta); `--mod <arquivo>` custa 0,16 s.
**A regra que fica:** preset novo nasce medido na coleção (`tools/masterizacao-analise/`), com `calibration.measured` no JSON e ganho de entrada alvo−mediano (teto +5 dB); biblioteca 38 presets no índice ao vivo; enum do motor é o estilo embutido mais próximo, identidade no nome/id.
**Evidência:** skill `reborn-masterizacao` §6.4, 10 arquivos novos em `estilos/`, `presets-index.json` v2 (38), índice GitHub reborn-338-samples `mastering/index.json` (38, SHA/tamanho conferidos).

### E-CONT-03 — Ouro de fork mora em branch, não no main ✅ FUNCIONOU
**O que aconteceu:** varredura completa dos forks OpenRB (ordem o dono 15/12/2026 00:54): 47–48 diretos públicos + 6 indiretos (todos Acid-Recall); 38 ahead=0 no branch padrão, mas 7 escondem o melhor trabalho em branches com main atrasado (dougiebz `plugin-next` +107/−1 é a fonte nº 1: MIDI-out, Song Mode no host, Save no editor, Panic, stems). Skills ramificadas criadas: `reborn-forks-openrb` (hub) + motor-plugin, ui-mobile, web-ferramentas, relatórios em `referencias/`.
**A regra que fica:** varredura de ecossistema checa branches de todo fork, não só main; base velha (−352 a −412) porta conceito/DSP efeito a efeito, nunca merge; efeito novo off=bit-exact; GPL-3.0 com crédito autor+repo; sem licença (Kyoaikun, coleções) só referência/link; AU/CLAP e screen reader são decisão do dono.
**Evidência:** relatórios `custom-skills/reborn-forks-openrb/referencias/`; fila priorizada no hub; nenhum código externo executado, só `gh api` leitura.

### E-KIT-02 — Kit 808/909 listado tem que carregar: só mod recifrado, faixa própria ✅ (15/12/2026)
**O que aconteceu:** print do dono (00:42): seletor kit/mod 808/909 cobria knobs/labels; ordem 00:44 faixa própria mantendo alinhamento Pattern/efeitos; 01:37 loads não carregavam ao escolher kit dos mods. Causas: seletor sobre a placa; catálogo/resolução aceitavam variante não recifrada do mesmo INFO name (load falha e reverte), web listava scan local sem publicar índice recifrado, e escolher re-escaneava a pasta inteira (~90 s/845 mods).
**A regra que fica:** faixa própria de 18 px acima da placa em todas as skins/temas (Modern 776, Classic 546, Classic Modern/ORB/Creme 661), Pattern/MIX/FX alinhados, módulo extra clona faixa+seletor funcional; catálogo e resolução só com mod jogável (`mods::playable` = recifrado+slots), web resolve pelo arquivo recifrado do índice, cache da lista escaneada antes de re-escanear; teste com mod real (`ORB_THIRDPARTY_MODS_DIR`) carrega+persiste+reabre.
**Evidência:** dev `6d235e67`, Open `287b6e2e`; lib skin/layout/rack 39 pass, drum_kits 4 (Anomaly 2.0 real), classic 10, resize/collapse/tall pass; prova `workspace/kit-strip-prova/kit-strip-crop.png`.

### E-WEB-17 — Pick do rádio na thread UI = ANR no APK ✅ (15/12/2026)
**O que aconteceu:** print do dono: Radio Mode "loading the collection…" e Android "não está respondendo". Downloads já eram em thread; o bloqueio era o pick na UI: `random_song` chamava `resolve_mod_file` por música candidata e, sem `mod_list` escaneado, cada chamada re-escaneava/reparseava a pasta de mods (`find_preferring`/`playable` leem arquivo) — milhares de candidatos × scan = ANR. Agravantes na UI: `radio_styles()` ao pousar o índice e browser da coleção filtrando/lowercase 11k músicas a cada frame.
**A regra que fica:** thread UI nunca faz rede, scan, parse de índice nem draw sobre a coleção; pick inteiro (draw+download) em thread com lookup por conjunto de nomes já escaneados + variantes do índice, sem ler arquivo; styles computados na thread do fetch; lista do browser cacheada por (busca, estilo, índice); progresso com segundos e limite na status + repaint enquanto ocupado; timeout de conexão 10s/global 60s.
**Evidência:** branch `apk-mobile-fullscreen`, teste `the_pick_uses_names_not_the_mods_folder`; APK rebuildado via Actions, teste no celular do dono fecha.

### E-KIT-03 — Nome no painel não é kit carregado; tratado por voz em toda rota ✅ (15/12/2026)
**O que aconteceu:** o dono 11:02 alterava kits 808/909 e não carregava, mesmo após E-KIT-02. Causas: nome otimista no painel + re-escolher o mesmo nome não emitia evento (sem retry); adoção de download pulava mesmo kit nas duas máquinas e retornava cedo em padrão/estilo; variante local não jogável sombreava a cópia baixada; downloads concorrentes truncavam o mesmo arquivo; web fetch único cancelava a primeira máquina. Ordem 11:22: masterizar kits de todos os mods por voz, índice GH, 303 fora, original intacto.
**A regra que fica:** escolher sempre emite (retry); adoção aplica a quem espera sem apagar a outra máquina; escrita atômica pid+seq; fila web encadeia só se a escolhida entrou. Tratamento por voz (ganho/HPF/drive, teto −0,3 dBFS) vive no índice `drum-kits/index.json` (763 kits/845 mods, `tools/drum-kits-mastered/build_index.py`), processado em memória em TODA rota (seletor, mod inteiro, música, plugin host, Live PA, cache offline); Standard de fallback nunca é tratado com nome do mod ausente; status cru/masterizado por máquina; sem índice o cru toca e o status diz.
**Evidência:** dev `16a6af68`, Open `61036ab2`, samples `07b76cd`; drum_kits 5/5 com mod real+índice, unit 2/2, plugin 80/80, wasm check; revisor 3 rodadas DEVOLVER→correções.

### E-APK-01 — APK: marker pulava o catálogo, UI fazia o trabalho pesado, vertical cortava ✅ (15/12/2026)
**O que aconteceu:** prints do dono 12:47: kits 808/909 não carregavam no APK (lista só com ~10 mods padrão), coleção em pé cortava busca/filtro/digitar, LOAD sample Android era stub, ANR da interface do sistema. Causas: `ensure_standard_mods` retornava cedo com o marker presente e o índice da coleção (catálogo de kits) nunca era buscado; catálogos 808/909/707 reconstruíam por frame (dedup O(n²)); escolher kit, scan de mods, download pousando e reapply de mastering rodavam síncronos na UI; janela da coleção fixa 560×520 sem clamp e filtro lowercase 11k por tecla; picker com sidebar fixa de 130pt; sem `windowSoftInputMode`; versionCode parado em 5.
**A regra que fica:** índice da coleção carrega sempre no startup (é catálogo, não só download); catálogo cacheado por geração/Arc, lista pinta referências; todo trabalho pesado do APK em worker com token+doc_serial anti-velho, repaint enquanto ocupado e status honesto (Carregando→masterizado/cru/baixando, nunca "já toca" antes); busca da coleção com haystack pré-computado na thread do índice; janela sempre dentro da tela (busca largura total, estilo abaixo, `adjustResize`); LOAD sample pelo picker interno em Downloads com leitura+decode em worker; diálogo Salvar/Descartar/Cancelar pelo idioma do aparelho (PT/EN, outros EN); versionCode sobe a cada APK.
**Evidência:** branch `apk-mobile-fullscreen`; unit 7/7 (locale, publish_local→catálogo+cache, sample mode, haystack), drum_kits 5/5, browser 32/32, kit_list 2/2, focus_mobile 3/3, prompt 3/3; clippy orb-ui e wasm orb-web limpos; fmt nightly pinado. Prova final = celular do dono (kit audível, digitar em pé, LOAD de Downloads, sem ANR, diálogo PT).

### E-WEB-18 — Push na main sem deploy = webapp velho servido ✅ (15/12/2026)
**O que aconteceu:** o dono 16:06-16:10: webapp sem melhorias (menu "Master" antigo), rádio pedindo salvar, kits não trocavam — tudo já corrigido no código. Causa: `pages.yml` só rodava em release publicada ou dispatch manual; o lote de paridade entrou na main 17:39Z e ninguém disparou o Pages do dev (Open foi disparado). Servido era o build das 12:29-03; prova: wasm ao vivo com "Master" e sem "Masterização (Master)", Last-Modified antigo, último run pages anterior ao push.
**A regra que fica:** Pages deploya em todo push na main (`push: branches [main]`, concurrency cancel-in-progress) nos dois repos; "deployado" só com prova no servido (hash do asset mudou + string nova no wasm + Last-Modified/run posterior ao commit), nunca só "web 200". Sintoma de função corrigida "não funcionando" no webapp: conferir deploy/cache/hash ANTES de mexer no código.
**Evidência:** run pages dev 49576493236 (15:29Z) vs main 051d45aa (17:39Z); correção neste lote.

### E-WEB-19 — Download uma tentativa só = "network error" vira mod perdido; CDN+retry ✅ (15/12/2026)
**O que aconteceu:** print 16:03: INFERNALIZER.rbm (5,4 MB) "o download falhou (sem conexão com o servidor?): network error"; o dono 16:10: às vezes falha, às vezes vai. URL/CORS/hash conferidos ao vivo íntegros (raw 200, ACAO *, SHA igual ao local; jsDelivr idem). Causa: fetch único sem retry em coleção/kits/presets/índices (web e nativo); Live PA já tinha retry de 1.
**A regra que fica:** todo download/índice: jsDelivr primeiro (`cdn.jsdelivr.net/gh/owner/repo@ref/path`), raw GitHub fallback, 2 tentativas em cada com backoff 400ms×n, erro só após todas; 4xx no CDN cai pro raw; cancelamento não repete; bytes sempre conferem hash do índice. Helper único `collection::download_urls` + teste. Janelas secundárias: `fixed_pos(center)`+pivot centro (default_pos só coloca o 1º frame; conteúdo crescendo desloca Master vertical e coleção/estilo pra esquerda), modal com largura fixa dos dois lados — paridade standalone/web/Live/VST/APK pelo código compartilhado.
**Evidência:** INFERNALIZER via jsDelivr 5.431.746 bytes SHA 94757377… igual ao local; Orbit2/DnB kits via CDN íntegros; checklist `workspace/checklist-erros-2026-12-15.md`.

### E-KIT-04 — Worker de kit resolvia menos lugares que o catálogo listava (Mac) ✅ (15/12/2026)
**O que aconteceu:** o dono 23:30: presets/kits 808/909 não carregavam testado no Mac. Causa: a carga fora da UI (`resolve_kit_off_ui`) só procurava na pasta configurada nas settings e na pasta de downloads, enquanto o catálogo/`resolve_mod_file` listam também a lista escaneada, a pasta Mods implícita (layout do DMG) e `ORB_MOD_DIR`. Kit listado caía em download que podia nunca pousar (DAW/rede/cache velho) e o Standard seguia tocando.
**A regra que fica:** quem resolve kit fora da UI recebe exatamente os candidatos/pastas de `resolve_mod_file`, na mesma ordem (lista escaneada → Mods → downloads); kit listado carrega do disco sem depender de download. Teste com mod real cobre settings sem pasta + lista escaneada e bombeia o async via API (`pump_drum_kit_apply`).
**Evidência:** branch `kit-mac-fix-1512`; `cargo check -p orb-ui` verde; teste `a_real_mod_kit_loads_and_persists` com Orbit 2.0.

### E-KIT-05 — Download pousa mas kit não aplica sobre kit tocando; fila do índice travava retry (16/12/2026)
**O que aconteceu:** o dono 20:44: kits das baterias não carregavam; 20:45: 707 carrega normal, 808/909 não. Comparando rotas: 707 baixa arquivos diretos do índice de samples e aplica incondicional; 808/909 é indireto (seleção → índice da coleção → `.rbm` → adoção → amostras). Defeitos na adoção/fila: (1) `adopt_mod_download` só aplicava se a máquina ainda estivesse em `Kit::Standard` — trocar de um kit já carregado para um ausente baixava o mod e nunca aplicava, o som antigo continuava; (2) falha do índice da coleção deixava os nomes em `song_mods_queued`, e escolher de novo respondia "já na fila" para sempre, sem retry; (3) kit enfileirado durante índice cacheado velho e ausente dele falhava final, sem o refresh que o caminho direto já fazia; (4) download padrão/estilo do mesmo mod corria em duplicidade com o do seletor.
**A regra que fica:** espera de kit é a escolha nomear o mod, qualquer que seja o kit tocando enquanto baixa; falha de índice libera a fila e escolher de novo tenta; ausente do índice cacheado dispara um refresh fresco mantendo a fila; mod já baixando como padrão/estilo não baixa de novo, o pouso aplica a escolha. Seleção na lista pede repaint para o próximo frame consumir o evento com o rack parado. Teste tem que cobrir troca carregado→ausente e falha de índice, não só Standard→kit.
**Evidência:** branch `fix-kit-download-retry-1612`, commit `5098c731` (base APK `de8c64c8`), testes `a_downloaded_kit_applies_over_the_kit_already_playing` e `a_failed_index_frees_the_queued_kits_for_a_retry` em `mod_download.rs`; `cargo test -p orb-ui --lib mod_download::tests` 5/5 verde (43m34s de compilação sob contenção). Prova final: reviewer/QC, APK novo e o dono trocando de kit carregado para ausente nas duas máquinas.

### E-KIT-06 — Feedback apagado pelo próprio toque; setas fora do corte retrato (16/12/2026)
**O que aconteceu:** o dono 22:56, APK 2.0.19: kits não carregavam, nada aparecia na tela ao escolher; seta mudava e parado nada. Reproduzido no Linux com frames egui reais (clique em `tr808.kit_next`): status "Carregando kit…" aparecia no frame do toque e sumia no frame da soltura — `status_bar` dispensava a pílula em qualquer `any_click`, inclusive o release do gesto que a criou. E no Modern o cluster prev/nome/next/V estava alinhado à direita da faixa larga (x 410/424/566/580 de 624): no cover retrato (corte centrado ~137–487) next e V fora da tela, nome cortado; só prev visível. Alvo 12×14 sem crescimento horizontal.
**A regra que fica:** pílula de status só dispensa por clique após graça (2,5s da aparição); cluster de kit centrado na faixa em toda skin (Modern = Classic x 252/266/408/422), prev/next/nome/V dentro do corte retrato; alvo de toque cresce um lado só por botão (prev/next p/ esquerda, V p/ direita) — crescer os dois lados põe o centro do next na borda expandida do V e o egui entrega o toque ao widget posterior, seta morta (quebrou até a 707 no primeiro teste); LCD mostra "…" após o nome enquanto resolve/baixa (`drum_kit_pending`: worker + filas de download). Teste de regressão clica a seta de verdade e exige status+pílula após soltar, e geometria do cluster dentro do corte.
**Evidência:** branch `apk-mobile-fullscreen` commit `3ae91973`, APK 2.0.20 (CI 49958584556 verde, apk-latest); `kit_list` 3/3 (incl. `the_808_arrow_gives_visible_feedback`); probe pré-correção: status Some no down/held, None no up. Prova final: o dono em pé tocando prev/next sem arrastar, vendo nome+…+status e ouvindo o kit trocar.

### E-KIT-07 — Toque de dedo que desliza era perdido: press+move+release no mesmo frame (16/12/2026)
**O que aconteceu:** o dono 23:55, APK 2.0.20: setas de kit ainda sem resposta, nenhum feedback. Reproduzido na VM com frames egui reais: toque com deslocamento de 18×10pt e press+move+release no mesmo frame (Android agrupa) — egui chama de drag (`clicked()` nunca dispara), `is_pointer_button_down_on` já é false no frame, `drag_stopped` não existe sem frame anterior de drag e `press_origin` é limpo pelo release agrupado. `first_press` perdia o toque inteiro; clique de mouse no Linux nunca reproduzia. Teste `a_finger_tap_that_moves_still_steps_the_808_kit` falhou antes (nome preso em Standard) e passa depois.
**A regra que fica:** `first_press` (controller.rs + panel_input.rs, paridade Live) aceita o press bruto dos eventos do frame (`Event::PointerButton pressed` com pos no rect) para controles `kit_*`, exceto `kit_strip` (sobrepõe o cluster inteiro e dispararia junto com a seta). Teste de regressão obrigatório com toque que desliza no mesmo frame, não só clique limpo.
**Evidência:** `kit_list` 4/4, `drum_kits` 5/5 com mod real (Anomaly 2.0, ORB_THIRDPARTY_MODS_DIR) na VM; APK 2.0.21. Prova final: o dono tocando as setas no celular e ouvindo o kit trocar.

### E-KIT-08 — Evento DrumKit comido pelo Link::forward; nome mudava, som não (17/12/2026)
**O que aconteceu:** o dono 08:21, APK 2.0.21: nome do kit 808/909 mudava, som não, nenhum status/download. Causa raiz dupla: (1) `Link::forward` devolvia só eventos `Studio` ao painel e descartava `Event::DrumKit` (messages = vec![]) — no app real com link, toda escolha era comida no `link.sync` do mesmo frame; o harness de teste sem link nunca reproduzia e o frame extra do teste escondia. 707 funcionava porque o Kit dela é evento Studio. (2) `studio_frame` rodava antes de `panel_input` e parado no celular nenhum frame novo é desenhado, então mesmo devolvido o evento ficava preso sem status/download.
**A regra que fica:** `forward` devolve `Studio` E `DrumKit`; `show` drena `studio_frame` de novo depois de `panel_input`, aplicando a escolha no frame do toque. Teste de regressão sem frame extra depois do toque agrupado (`a_batched_808_tap_applies_in_the_same_frame`): status presente no próprio frame. Harness sem link não prova rota de evento — conferir quem consome/descarta cada Event no caminho painel→player.
**Evidência:** teste novo falhou antes (sem status no frame do toque) e passa depois; `kit_list` 5/5. APK 2.0.22. Prova final: o dono trocando kit no celular e ouvindo o som trocar.

### E-KIT-09 — Rolar a lista de kits e soltar o dedo escolhia e fechava (17/12/2026)
**O que aconteceu:** o dono 09:23, APK 2.0.22: kits trocando, mas no dropdown rolar com o dedo e soltar fechava a lista escolhendo a linha sob o dedo — só dava para escolher da primeira página. Causa: `kit_rows_click` media o gesto com `Response::total_drag_delta()` no frame do `drag_stopped`, mas ali o widget já não está "dragged" e o press_origin foi limpo: retorna None → `unwrap_or_default()` = 0 → todo release de rolagem parecia toque curto e escolhia. Agravante: o pan do rack (bg click_and_drag em `pan_zoom_view`) arrastava o painel junto com a rolagem da lista.
**A regra que fica:** distância de gesto se mede por conta própria (origem do press + eventos crus + total enquanto dragged, guardado em temp data), nunca `total_drag_delta()` no release. Release de rolagem longa consome o frame, mantém a lista aberta na página rolada e não escolhe; toque curto escolhe. Com lista de kits aberta, o pan do rack não arrasta (pinch continua). Vale 808/909/707 e Live (mesmo `kit_rows_click`).
**Evidência:** teste `scrolling_the_kit_list_and_lifting_the_finger_keeps_it_open` reproduziu (lista fechava) e passa depois; `kit_list` 6/6, `drum_kits` 5/5. Prova final: o dono rolando e escolhendo no celular.

### E-UPDATE-01 — Auto-update só abria o navegador; check 1x por sessão (18/12/2026)
**O que aconteceu:** auditoria 18/12: "Atualizar agora" era `ctx.open_url` (app não baixava nem instalava); check só no startup, falha de rede = `Dismissed` sem retry até reiniciar, sessão longa nunca rechecava; manifest sem sha256/tamanho; `radio::fetch` lê corpo inteiro p/ Vec com timeout global 60s (instalador 100–356 MB não cabe). o dono: "sempre ter um gatilho de nova versão onde ele baixa e atualizar o pacote completo".
**A regra que fica:** gatilho sempre (startup + 6h de sessão + retry 30min após falha de rede; "Depois" cala só aquela versão na sessão, versão ainda mais nova reavisa). Download do pacote universal completo DENTRO do app: streaming p/ Downloads (`.part` → rename), barra MB/total + cancelar, sem timeout global (connect 15s, stall por leitura 60s), retry 2x por URL (jsDelivr→raw só p/ raw.githubusercontent; asset de release é URL direta), arquivo já baixado com hash certo é reaproveitado. Integridade: `update.json` carrega `sha256`+`size` por plataforma (`scripts/update-manifest.sh` lê digest/size da release via gh, fallback SHA256SUMS.txt; notas vazias preservam as do manifest); hash/tamanho errado apaga e avisa sem retry; manifest SEM hash baixa mas NUNCA auto-lança (aviso + abrir no navegador). Instalar é clique separado: Windows roda setup.exe e fecha, Linux chmod+x roda o .sh universal (extrai e abre a nova) e fecha a antiga — fechamento pelo fluxo existente Salvar/Descartar/Cancelar (`install_close_pending`/`launch_pending_installer` em `update.rs`, gancho em `close_if_allowed`); no Live PA pede voltar ao studio; Mac abre o DMG e fica aberto. Android: baixar APK in-app e entregar ao instalador exige FileProvider + ACTION_VIEW content URI no lado APK (hook JNI atual só abre URL) — pendência declarada, fluxo atual mantido.
**Evidência:** branches `autoupdate-pacote-completo-1812` (Reborn) e `sync-autoupdate-1812` (Open), sem merge; testes focados 11/11 (parse c/ hash, schedule, streaming+progresso, hash errado apaga, sem hash não lança, cancelar, retry, servidor HTTP local) — rodados em crate isolada com o `update.rs` exato porque a quota da VM estourou 3x compilando o workspace (load de outras frentes); `cargo check -p orb-ui` no Open verde (1 warning corrigido), orb-live idem. Não provado: Windows/Mac/Android reais e clique na janela — prova do dono/revisor. Manual PT+EN na mesma fase.

### E-EXPORT-01 — Progresso de exportação só na web; nativo parado até o fim (19/12/2026)
**O que aconteceu:** o dono reclamou que antes dava pra ver a porcentagem em cada passo da exportação e hoje não: desktop/APK mostravam "Exporting caminho ..." parado até terminar (FLAC demora sem feedback); só a web mostrava "Exporting/Encoding nome ... N%". Causa: a thread nativa chamava `render_to_file` inteiro e só mandava o resultado final pelo channel; os passos (`Export::done/total`, `FlacSteps`) só eram usados pelo export fatiado da web.
**A regra que fica:** export nativo usa o mesmo caminho em passos da web — `Renderer::render_to_file_progress` (render `export_song_steps`, FLAC `FlacSteps`, Ogg por chunk, WAV direto, escrita reportada; fases Exporting/Encoding/Writing), thread reporta (fase,%) por AtomicU32 desde a composição dos kits, `poll_export` mostra nome do arquivo + % igual à web, status flutuante. Arquivo byte-idêntico (teste compara com o caminho sem progresso). CLI mantém encode inteiro (FLAC paralelo). Atenção: FLAC em passos é single-thread — arquivo igual, pode demorar mais que o paralelo antigo.
**Evidência:** branch `fix-export-progresso-1912`, PR draft 19 (Reborn-338), commits ab28b750+f955407f (via API: quota da home estourou no meio da frente, testes rodaram com target em /tmp); testes focados orb-cli 3/3, check orb-cli+tests verde, orb-ui pelo CI. Prova final: revisor/QC, merge/Open/release e o dono exportando FLAC longo no desktop/APK vendo a % subir.

### E-FX-01 — Prova por stems mono não ouve o rack dedicado; export omite RFXD (20/12/2026)
**O que aconteceu:** as três faixas "(FX Dedicado)" iteradas ao espectro PETDuo foram aprovadas por render de stems com o `orb` antigo, que não reproduz RFXD nem MBUS nem kits tratados por máquina — o FLAC de prova não era o som do RBS no app (o dono removeu as três). Agravantes medidos na análise: mesma receita nas três, hats dos dois kits subindo juntos, 200–1000 Hz subindo, grave enfraquecido, dinâmica achatada por comp em todas as máquinas + loudnorm, correlação 1,000 e relatório com deltas pela metade. Na correção, o render pela cadeia real (DW-303 + kits RKIT tratados/compostos + RFXD via `frame.set_dedicated` + MBUS via `ExportMastering`, harness headless em `~/workspace/fx-corrigido/`) mostrou números bem diferentes dos stems (ex.: Leave antes 40–120 Hz 71,8% e 200–1000 Hz 5,6% no real, contra 65,8%/12,7% nos stems) e dois fatos do motor: (1) o export da UI/CLI atual NÃO aplica o RFXD (Renderer sem campo dedicated; só o playback via studio specs aplica) — exportar faixa com rack dedicado pelo app entrega sem o rack; (2) o rack dedicado dobra de volta para mono (`(L+R)/2` em `studio/dedicated.rs`), então pan do delay dedicado não cria estéreo nas máquinas fixas — largura só vem do pan das máquinas no mixer. A base Leave ainda tocava kits diferentes dos usados nos stems (RKIT Ultra Wave × Storm Sound, não Atmospheric Warp × Wrath Cannon do texto/relatório).
**A regra que fica:** faixa com RFXD/MBUS/kits por máquina só se prova renderizando a cadeia real e medindo esse render (com/sem RFXD tem que diferir); stems mono nunca aprovam FX dedicado. Receita por faixa/kit, uma fonte de metal por vez, comp só onde precisa, sem loudnorm esmagando (só ganho p/ TP seguro), deltas do relatório = deltas do script. Conferir RKIT da base antes de renderizar — é ele que o app toca, não o texto da song.
**Evidência:** `~/workspace/fx-dedicado-petduo/analise-erros.md` (8 erros); harness `fxcorrigido.rs` + `pipeline.py`/`receitas.py` em `~/workspace/fx-corrigido/`, prova com/sem RFXD md5 diferentes (diff RMS −31 dB) e tabela antes/depois no `relatorio.md` da mesma pasta. Pendência de motor p/ frente própria: export aplicar RFXD como o playback.

### E-KIT-10 — Comunidade fora da lista, sob demanda; listed e caixa (20/12/2026)
**O que aconteceu:** o dono pediu remover os kits da comunidade da lista (baixando quando a música pedir), mantendo os mods originais nos apps. O picker 808/909 vem do índice da coleção de mods, não do drum-kits/index.json — campo `listed` no índice de kits (485 nossos listed:true, 317 comunidade listed:false, reborn-338-samples f07eebb) só filtra se o app cruzar os dois índices (cache do catálogo chaveado também pela geração do índice de kits). Revisor pegou: classificação por nome sem o campo comparava prefixo capitalizado contra chave em minúsculas e escondia os kits nossos em índice antigo — `ours_by_name` tem que ser caixa-insensível. CI pegou type_complexity no cache novo (alias CachedCatalog).
**A regra que fica:** kit/mod novo entra sozinho pelo índice online do repositório de samples/mods (regra permanente o dono 20/12 21:07: atualizações de skill Samples e novos kits sempre commitados no repo de samples; sem mexer nos apps). Comunidade resolve sob demanda com resolvedor tolerante a prefixo só com candidato único; originais/locais/atual sempre listam.
**Evidência:** Reborn PR #21 CI 24/24, testes drum_kit 13/13 locais, revisor MERGE após correção, Pages success; sync Open PR #12. Prova final: o dono no aparelho (lista sem comunidade, música antiga com mod comunidade baixa e toca, segunda abertura offline).

### E-PROD-01 — Remix com patterns transplantados de outra faixa/BPM não vira two-step (21/12/2026)
**O que aconteceu:** Eb@ss (Circuito Fechado Remix) v1 rejeitada pelo dono ("Ficou muito Ruim, mantenha os bassline da 303 e cria um kit novo de drums"). Análise medida: patterns hard/industrial de 166 BPM tocando a 174 sem reescrever o esqueleto — intro 31,1 hits/comp. com kick 0/snare 0 e flam de crash 16/comp. como groove, sd@13 só em 21/64 compassos do two-step, kicks extras colidindo com a 303-2 (52-65%), segundo kick escondido no 808 (30 compassos com bd duplo no mesmo step apesar de o QC declarar 909 dona), kit 808 em F menor (4A) sobre faixa em C menor (5A) e limiter a +7,5 desde a intro (contraste intro→clímax 1,33 LU, sub 1,2-1,7%).
**A regra que fica:** remix muda de gênero = esqueleto reescrito (bd 1/11 no vão do bassline, sd 5/13 âncora 100% do groove), teto de hits/comp. por seção, um kick dono conferido lane a lane em todos os patterns que tocam, kit medido por voz no centro tonal da faixa e contraste ≥3,5 LU como gate medido na prova antes de entregar. v2 mediu: intro 31,1→10,4 e clímax 62,0→19,7 hits/comp., bd duplo 0, contraste 5,04 LU, sub 8,6/9,5%, prova -13,77 LUFS/TP -1,25, 303 diff zero; não bateu 120-500 Hz (13,5-14,9% vs alvo ≥16) e side/mid — declarado com número.
**Evidência:** `~/workspace/ebass-circuito-remix-v2/` (ANALISE-DRUMS.md, KIT-NOVO.md, QC-v2.md); kit Especial Eb@ss Circuito 909/808 publicado no reborn-338-samples (commit 8eb2d7c, índice 804/487); lição completa em `producao-dnb-pesado` § Caso medido Eb@ss Circuito, gates referenciados em `producao-dnb-two-step` §6. Prova final: ouvido do dono no app; v2 não subida ao rb-songs sem decisão dele.

### E-KIT-11 — Kit novo no índice não entrava: jsDelivr @main velho + GLOB apontando kit da 909 (21/12/2026)
**O que aconteceu:** o dono abriu Eb@ss (Circuito Fechado Remix) v3 no APK: banner 'O mod "Especial Eb@ss Circuito 909" não foi achado nem está na coleção', as duas máquinas mostrando o kit 909 e Standard tocando. Arquivo: RKIT correto (808→Especial Eb@ss Circuito 808, 909→...909), mas GLOB apontava o kit da 909 — convenção do app é GLOB = kit da 808 (`apply_drum_kits_with_pack`: glob = names[0]); caminho que usa GLOB nas duas máquinas mostra 909/909 e procura "mod" inexistente. Índice: entradas corretas (804 kits, listed:true, samples presentes), mas o app busca jsDelivr primeiro também para ref de branch: `cdn.jsdelivr.net/gh/...@main/drum-kits/index.json` servia cópia de 5,3h atrás sem o kit (s-maxage=43200, 12h), o GET "sucedia" e o raw nunca era tentado — has_pack falso, kit novo não entrava sozinho.
**A regra que fica:** (1) faixa com RKIT por máquina: GLOB = nome do kit da 808, nunca o da 909; conferir GLOB+RKIT byte a byte antes de entregar/subir. (2) Índice/arquivo em ref mutável (branch) nunca vem de CDN com cache longo primeiro: raw primeiro, jsDelivr fallback; jsDelivr primeiro só para ref imutável (SHA). Kit novo publicado tem que tocar na próxima abertura sem atualizar app nem purge manual.
**Evidência:** purge jsDelivr fez o CDN servir o kit (verificado); GLOB corrigido 909→808 (diff 2 bytes) e substituído no rb-songs commit 026a16d; correção do app em frente própria (download_urls branch vs SHA). Prova final: o dono reabrindo a faixa no APK — 808 com kit 808, 909 com kit 909, sem banner.
**Gate permanente (certificação 21-22/12):** app — teste `e_kit_11_glob_outside_collection_with_rkit_pack_never_banners` (falha no código antigo com o banner Chemical Brothers, passa no corrigido; RKIT trocado mantém cada máquina; ausente continua banner) + `our_mods_resolve_from_the_cache_but_stay_out_of_the_menu`. Arquivos — `check-demo-kit.py` (skill producao-drums-808-909 + Midi/tools no samples; exit 1 sem RKIT/RKIT trocado/GLOB fora) e varredura `~/workspace/ebass-kit-fix/gate_glob_rkit.py` (334 arquivos: demos Black Tie 200/200 limpas, RKIT trocado 0; achou Leave My Body com RKIT deslocado e 14 legados sem RKIT GLOB Pitch Black/Red Stripe/AXIOM/Spassiba para decisão). Demo Chemical Brothers v2 corrigida com kit Especial It Doesn't Matter 808/909 publicado (samples 5247cd4, índice 806). Correção app PR #29/#20, revisor DEVOLVER→correção→MERGE, CI 24/24.

### E-MCP-01 — Busca na biblioteca varria o payload de samples (22/12/2026)
**O que aconteceu:** na prova real do `orb-mcp` (servidor MCP de criação de faixas, branch ia-mcp-2212), `search_library` caminhava `drum-kits/` inteiro incluindo `pack/` (814 MB de samples) e a sessão stdio travou minutos. Também: máquina que entra tarde gravava `pattern` no compasso 1.1 mesmo desligada, fazendo as 4 máquinas "trocarem juntas" no compasso 1 na medição de frases.
**A regra que fica:** biblioteca de produção conectada a ferramenta de IA é referência por nome/índice/caminho — nunca varrer nem devolver payload de sample/melodia; pular `pack/` explicitamente. Pattern de entrada só no compasso de entrada da máquina; a medição anti-previsibilidade lê o documento gravado, não a intenção do gerador.
**Evidência:** testes `cargo test -p orb-mcp` 5/5 (inclui frases 3/5/7/11/13 medidas e nunca 4 máquinas juntas), clippy limpo, prova stdio com biblioteca real (kits 806/MIDI 44/produtores 122/stems 723, 95 skills) em 2,5s após a correção; faixa hard-techno 96 compassos seed 2212 escrita e validada round-trip. Implementação própria: clone do fork johnhunt falhou na verificação de risco de execução — nada executado/copiado dele, ideia creditada em docs/mcp.md. Pendente: revisor independente, merge, sync Open/manual EN, prova de ouvido.

### E-VST-25 — Overlay do randomizer não pode ir pelo Command::Pattern do plugin; painel ao lado estoura a janela (22-23/12/2026)
**O que aconteceu:** port do upstream pingw33n (d36738c randomizer 808/909 com Groove, 6325b6e gesto único de knob, 700604a fechamento no Drop). No plugin, `Command::Pattern` espelha no documento — overlay por esse caminho entraria no estado salvo; foi preciso caminho novo só-engine (`Port::send_unsaved` → `OrbParams::send_unsaved`, sem mirror, false sem engine/fila cheia p/ retry). `Panel.held` já era o `grabbed` upstream. nice-plug-egui 0.6.0 nunca chama `editor_closed`: fechamento roda no Drop, uma vez, restaurando overlays com o link vivo. Painel ao lado do grid: janela foi a 630pt (x51..681) numa tela de 624 — Reroll/Apply fora da tela, clique perdido (teste de integração pegou); header apertado com painel aberto + coluna mínima 25 + painel 88 conteve.
**A regra que fica:** preview/overlay que não é documento nunca usa o caminho que espelha/salva — caminho só-engine com retry e restauração no fechamento (inclusive Drop). Painel novo ao lado de grid existente: medir a janela inteira na menor tela e clicar o botão mais à direita no teste, não só desenhar.
**Evidência:** branch upstream-randomizer-gesto-2212; drum_randomizer unitários 10/10, drum_editor 22/22 (overlay≠base, Apply um Undo, hats 909 40 seeds, settings por máquina), gesture 3/3 (begin/set/end uma vez por arrasto, outro parâmetro dentro do gesto, Drop encerra), plugin editor knob+overlay-fora-do-estado 2/2, corpus_golden 4/4, clippy orb-ui/orb-plugin limpo, fmt nightly limpo. Pendente: revisor independente, merge, sync Open/manual EN, APK/release, prova em DAW/aparelho.
