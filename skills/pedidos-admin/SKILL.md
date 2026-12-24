---
name: pedidos-admin
description: "O que é: todos os pedidos, ordens e decisões do dono (admin) neste chat do Reborn 338, de 03/12/2026 a 06/12/2026, reorganizados por tema. Fonte: 359 mensagens dele lidas na íntegra (~/workspace/research_notes/pedidos-admin/user-msgs.jsonl, seq 6681–16234). Só conta o que ELE disse;…"
---

# Pedidos do Admin — Reborn 338

**O que é:** todos os pedidos, ordens e decisões do dono (admin) neste chat do Reborn 338, de 03/12/2026 a 06/12/2026, reorganizados por tema. Fonte: 359 mensagens dele lidas na íntegra (`~/workspace/research_notes/pedidos-admin/user-msgs.jsonl`, seq 6681–16234). Só conta o que ELE disse; interpretação minha só vale quando ele confirmou ("Tá correto", "Prossiga", "Aprovo").

**Como ler:** cada pedido tem a **citação original** dele (voz, com garble) e a **versão canônica** — a mesma ordem reescrita sem ambiguidade, com objetivo + escopo + critério de aceite. Um agente LLM/MCP que ler SÓ a versão canônica tem que executar sem adivinhar nada. Nada aqui muda o sentido do pedido — só clarifica. Quando não dá para clarificar sem adivinhar, o item está marcado **AMBÍGUO** e só a citação original vale (ver § Não interpretado).

**Status:** `CONCLUÍDO` (com evidência: commit/merge/live) · `EM ANDAMENTO` (frente ativa) · `PENDENTE` (na fila, sem frente ativa) · `AGUARDANDO ELE` (Decide — precisa da decisão dele). Nada marcado como concluído sem evidência. Fonte de verdade de status: `~/workspace/src/OpenRB-338/memory/plano-sequencial.md` + `memory/state.md` + `~/MEMORY.md` + git log do main (HEAD `90d7d66`, 06/12/2026 12:04).

**Resumo:** 142 pedidos catalogados — 108 CONCLUÍDO · 24 EM ANDAMENTO · 10 PENDENTE. Nenhum pedido aguardando ele no momento. + 6 mensagens não interpretadas + 2 mensagens de MiMi fora do escopo (ver fim do arquivo). Os 9 pedidos superados/cancelados foram removidos desta skill em 06/12/2026 por ordem dele; o histórico está preservado no git (commit `9ff9dad`).

**Atualizar:** quando um status mudar, atualizar ESTE arquivo e commitar no repo `esaaraujo-lab/reborn-dev-skills`. Não duplicar planos inteiros aqui — referenciar (`plano-sequencial.md`, skill, branch, commit).

## Glossário — as palavras dele

o dono dita por voz; o texto sai truncado. Expansões usadas nas versões canônicas:

- **303 / TB-303** — o sintetizador de baixo (o projeto tem dois: 303-1 em cima, 303-2 embaixo). **88 / 898 / TR-808** — a bateria 808. **99 / TR-909** — a bateria 909. **3-M4T1C / sampler / "Ematic"** — o sampler do projeto (a 5ª máquina); "ematic" (voz de "temático") = o tema/skin.
- **.rbs** — arquivo de música do ReBirth original. **.rbse** — nosso formato: um `.rbs` válido + um pedaço extra (chunk) com módulos, mods e sampler; abre no ReBirth comum só com o padrão. **.rbsx** — formato de música do ORB-338X. **.rbm / "Tbm"** — mod/kit (sons) carregável por instrumento.
- **Skin clássica** — visual da build original (`?skin=classic`, sem sampler). **Skin moderna** — interface nova (`?skin=modern`, com sampler). **Rack** — a estante vertical com as máquinas empilhadas. **FX rack / rack de efeitos** — faixa horizontal de efeitos no topo (Master, Mixer, PCF, Delay, Dist, Comp). **Rack dedicado** — rack de efeitos próprio de um instrumento (sem ele, o instrumento vai direto ao Master). **MIX** — coluna de mixagem à direita de cada fileira (PAN, fader LEVEL, EQ). **PATTERN** — coluna de seleção de patterns à esquerda de cada fileira.
- **Frente** — agente (ou coordenador + agentes) dedicado a uma tarefa, com branch e worktree próprios. **Merge** — integrar a branch no `main`. **Deploy / "depkoyar"** — publicar no site (GitHub Pages). **Pages** — o site `https://esaaraujo-lab.github.io/Reborn-338/`. **QC** — certificação pela skill `qc-reborn-338` (roadmap + plano + gates). **Standalone** — app de desktop (Windows/macOS/Linux). **APK** — app Android. **VST3 / plugin** — plugin para DAW. **DJ / Traktor** — versão para tocar ao vivo em software de DJ.
- **Outros garbles:** "patern" = pattern; "samplere" = sampler; "lopos" = loops; "simples / zamplea" = samples; "Back" = black (preto); "PCR" = PCF (efeito); "moço / modo" = modo; "nonparter" = no seu lugar; "esforços" = espaços; "Mar" = mas; "co." = com; "vós" = VM (máquina virtual); "Deum machine" = drum machine; "nãoajustoi" = não ajustou; "Ade o apk" = cadê o APK; "aokyé" = APK é; "viver" = você (ex.: "viver nas deploya" = "você deploya"); "T9 / T10 / T11" = tarefas do roadmap (T9 rack, T10 sampler/DAW, T11 suíte VST); "z.ai" = provedor de IA usado como motor de agente.
- **"Ouro skin"** — termo não interpretado (ver § Não interpretado).

## 1 — Nome, marca e logo

### R-001 — Nome novo do projeto + logos por sugestão — CONCLUÍDO — 03/12 20:23
- **Ele disse:** "Na Serigrafia onde tá o openrb-338 em ambas as skins Deve Ter o novo nome do projeto. Preciso de Ideia soara o nome. A Junção de Reason Rebirth Rebirthe RB 338. E crie logos para cada sugestão" + "Reborn 338" (20:26).
- **Versão canônica:** Objetivo: dar ao projeto um nome próprio e um logo, substituindo "OpenRB-338" na serigrafia das duas skins. Escopo: criar sugestões de nome a partir de Reason + ReBirth + RB-338, com um logo para cada sugestão; o nome escolhido pelo dono é "Reborn 338". Aceite: nome "Reborn 338" aplicado na serigrafia das duas skins, no site, na janela do app e no plugin; repo renomeado.
- **Evidência:** nome escolhido por ele (20:26); repo `esaaraujo-lab/Reborn-338`; logo fênix aprovado (R-007); site com o nome novo (deploy run 47230565094).

### R-002 — Logo tem que servir nas duas skins — CONCLUÍDO — 03/12 20:29
- **Ele disse:** "Cria um logo, veja como o openrb-338 está gravado na tela. Criar os logos para eu aplicar. O logo deve se encaixar nas duas skins. Deve seguir o padrão que vamos aplicar na versão moderna e se encaixa bem na clássica".
- **Versão canônica:** Objetivo: criar o logo do "Reborn 338" no mesmo lugar e estilo da gravação "OPENRB-338" na tela. Escopo: versões que funcionem na skin moderna (metal escuro, âmbar) e na clássica (metal claro, prata). Aceite: logo aprovado pelo dono e aplicável nas duas skins sem releitura.
- **Evidência:** 3 versões entregues; a placa com fênix foi a aprovada (R-007); logo em `site/img/logo-reborn-338-phoenix.webp` (+ `.png`, `-2x.png`, `icon-fenix.webp`).

### R-003 — Logo "grudado" também no app — PENDENTE — 04/12 12:39
- **Ele disse:** "O logo deve estar grudado também no app".
- **Versão canônica:** Objetivo: o logo aprovado (placa Reborn 338 com fênix) ficar fixo e visível dentro do app, não só na tela de carregamento (~4 s). Escopo: pintar a placa do logo na área de transporte do app, nas duas skins. Aceite: abrir o app (web e standalone) e ver a placa do logo fixa na tela, nas duas skins.
- **Evidência:** frente `web-front` HEAD `2cf45ce` (placa 134×48 no transporte, nas duas skins) — pronta, NÃO certificada, fora do main. Falta: testes + `build-web.sh` + checagem no navegador + revisor + merge. Plano: "Depois da fila — rebase + re-gates + re-revisão".

### R-004 — Placa do logo no app web + corrigir a faixa do logo — PENDENTE — 04/12 08:29 / 18:45
- **Ele disse:** "Você esqueceu de colocar a logo lá no app. Hj vc substituiu o nome mas na logo dele quero a placa do Reborn 338 que já aprovamos no QC" + "Manda corrigir a faixa do logo".
- **Versão canônica:** Objetivo: colocar a placa do logo já aprovada no QC dentro do app web e corrigir a faixa onde ela fica. Escopo: app web, placa aprovada (R-007). Aceite: placa visível no app web, alinhada, sem distorção.
- **Evidência:** mesma frente de R-003 (`web-front`, `2cf45ce`), fora do main.

### R-005 — Rename completo no GitHub — CONCLUÍDO — 03/12 20:35–20:46
- **Ele disse:** "Essa tá aprovada. Aumentar a qualidade da imagem e aplica no projeto. Ir no gh e alterar o nome do projeto e substituir o nome logo cria um ícone com a fênix" + "Descrição na página do gh" + "O título e outras coisas ainda tá com nome antigo. Deve estar tudo com nome novo" + "A PG ainda tá com o logo antigo".
- **Versão canônica:** Objetivo: aplicar o nome e o logo aprovados em tudo. Escopo: (a) aumentar a qualidade da imagem do logo e aplicar no projeto; (b) renomear o projeto no GitHub; (c) criar um ícone com a fênix; (d) atualizar descrição da página, título do site e logo da landing page. Aceite: nada com o nome ou logo antigo em nenhuma superfície (repo, site, título, descrição, ícone).
- **Evidência:** logo em alta qualidade aplicado; repo renomeado; ícone fênix criado; deploy run 47230565094 — título "Reborn 338" no ar; logo novo na página.

### R-006 — Endereço antigo dá 404 — CONCLUÍDO — 03/12 20:38
- **Ele disse:** "Deu 404 https://esaaraujo-lab.github.io/OpenRB-338/web/?song=...&skin=modern&radio=true".
- **Versão canônica:** Objetivo: entender e resolver o 404 no endereço antigo. Escopo: o endereço mudou com a renomeação do repo. Aceite: o endereço novo (`.../Reborn-338/...`) responde 200; o antigo 404 é esperado, não é defeito.
- **Evidência:** endereço novo verificado 200; antigo 404 confirmado como consequência do rename.

### R-007 — Placa parafusada alinhada + variações; placa clara escolhida — CONCLUÍDO — 03/12 20:33 / 04/12 17:04
- **Ele disse:** "Gostei dessa placa parafusada, mas ela está meio deitada não? Deve estar alinhado, gera essa alinhada e mais variações" + "Placa clara alinhada" (04/12 17:04) + "Com a fênix" (04/12 17:04).
- **Versão canônica:** Objetivo: ter a placa do logo alinhada (de frente, sem perspectiva/inclinação), com variações para escolher. Escopo: gerar a versão alinhada + variações; a escolha dele é a placa clara alinhada, com a fênix. Aceite: placa alinhada aprovada e aplicada como logo do projeto.
- **Evidência:** placa alinhada aprovada 03/12 20:35 ("Essa tá aprovada"); placa clara + fênix confirmadas 04/12 17:04; arquivos em `site/img/`.

### R-008 — Serigrafia com o novo nome nas duas skins — CONCLUÍDO — 03/12 20:23
- **Ele disse:** "Na Serigrafia onde tá o openrb-338 em ambas as skins Deve Ter o novo nome do projeto" + "Deve Serigrafar na próxima build depois dessa que vc tá fazendo" (03/12 18:15).
- **Versão canônica:** Objetivo: o nome novo do projeto aparecer serigrafado no painel, no lugar de "openrb-338", nas duas skins. Escopo: serigrafia nas duas skins, a partir da próxima build após a que estava em andamento. Aceite: abrir o app nas duas skins e ler "Reborn 338" serigrafado no painel.
- **Evidência:** nome "Reborn 338" na serigrafia das duas skins (parte do rename, R-001/R-005).

## 2 — Skins e visual

### R-010 — Clássica e moderna: moderna original vira clássica, nova vira moderna — CONCLUÍDO — 03/12 19:40–19:46
- **Ele disse:** "A moderna da build original será a clássica" + "A atual moderna terá a mesma padrão horizontal... Só muda o nome. E a nova clássica não terá o sampler" + "Correto, e ambas devem ter a opção modular de ADC mais instrumentos e a moderna é a nova skin com novo layout".
- **Versão canônica:** Objetivo: definir as duas skins. Escopo: (a) a skin moderna da build original passa a se chamar clássica, mantém o padrão horizontal e NÃO tem a fileira do sampler; (b) a interface nova passa a se chamar moderna, com layout novo e sampler; (c) as duas têm a opção modular de adicionar instrumentos. Aceite: `?skin=classic` mostra o visual original sem sampler; `?skin=modern` mostra a interface nova com sampler.
- **Evidência:** implementado (`Theme::default()` = Modern; classic sem sampler). A ideia intermediária "remover a clássica da build" (19:40) foi SUPERADA por esta decisão final (19:42–19:46). Nota: "adicionar instrumentos" foi depois SUPERADO pelo rack fixo (R-038).

### R-012 — 303, 808 e 909 preencherem a vertical — CONCLUÍDO — 03/12 19:57
- **Ele disse:** "Fanta ajustar os 303 para preencher a vertical" + "E a 808 e 909 também..." + "E os instrumentos, agora não tá ocupado toda vertical. Já ajusta isso na web".
- **Versão canônica:** Objetivo: os instrumentos ocuparem toda a altura vertical do rack/web, sem faixas vazias. Escopo: 303-1, 303-2, 808 e 909. Aceite: no site, cada fileira encosta na próxima e no MIX, sem vão vazio; em tela cheia, escala uniforme sem deformar.
- **Evidência:** merge `090e2b8` (layout) + `4425be0` (808 até o MIX) + `e5f33ae` (tela cheia sem deformar); verificação ao vivo OK 05:21 e 11:47. Nota: a primeira solução (esticar anisotrópico) foi SUPERADA pela ordem de 05/12 16:30 (escala uniforme, R-014).

### R-013 — Modo paisagem + modo foco (dois toques) — PENDENTE — 04/12 09:58–09:59
- **Ele disse:** "Lembrando que como tem vários módulos um módulo por vez preenche a tela toda e e posso rolar para baixo ou para cima para mostrar o próximo instrumento" + "Isso tudo no modo paisagem. No modo foco abre só o instrumento que dar dois toques" + "Seria interessante se eu quiser dar ênfase em um dos módulos dois toques abre só aquele módulo no mobile... Dando dois cliques por exemplo no 303 abre ele em tela grande deitado" + "Essa função também deve ter no APK" + "Faz junto com o fit".
- **Versão canônica:** Objetivo: dois modos de uso no celular. Escopo: (a) MODO PAISAGEM: com o celular deitado, um módulo por vez preenche a tela toda; rolar para cima/baixo mostra o próximo instrumento; (b) MODO FOCO: dois toques num módulo abrem só aquele módulo em tela grande (deitado), para tocar/manipular; sair com dois toques ou botão Voltar; (c) o modo foco também existe no APK. Aceite: no celular deitado, cada módulo preenche a tela e a rolagem troca de módulo; dois toques isolam um módulo em tela grande no web e no APK.
- **Evidência:** frentes PAUSADAS, fora do main: `web-modern-landscape` HEAD `1b987ce` (paisagem) e `web-focus-fullscreen` HEAD `133a726` (foco, relatório final pendente). Plano: "Depois da fila — rebase + re-gates + re-revisão".

### R-014 — Tela cheia no APK não pode deformar os instrumentos — CONCLUÍDO — 05/12 16:30
- **Ele disse:** "Deve preencher os esforços vazios. E o moço tela cheia no APK não pode deformar os instrumentos. Hj deforma para baixo. Corrigir agora o webapp. E já coloca o motor novo do sampler co. A 909".
- **Versão canônica:** Objetivo: corrigir a deformação vertical em tela cheia. Escopo: webapp e APK (o APK é um WebView do webapp); escala uniforme (mesma escala nos dois eixos, sem alongar), painel centralizado, sobra preenchida com o fundo do app; e confirmar o motor novo do sampler com a 909. Aceite: em viewport alta, os instrumentos mantêm proporção (knobs redondos, sem alongamento vertical); sampler com o motor 909.
- **Evidência:** merge `e5f33ae` (uniform fit; `Layout::stretched` removido); verificação ao vivo OK 11:47 (viewport 500×927, painel centrado, PCF 0→24); motor 909 do sampler já estava no main (`2c919a1`).

### R-015 — Clássica: largura completa sem espaços + modularizar — PENDENTE — 04/12 08:45
- **Ele disse:** "A clássica quero que corrija a largura para ocupar a largura completa sem os espaços, e tem que ter a opção de modularizar tambem".
- **Versão canônica:** Objetivo: a skin clássica ocupar a largura completa, sem espaços vazios nas laterais, e aceitar modularização. Escopo: skin clássica. Aceite: clássica sem vãos laterais, com a opção modular.
- **Evidência:** frente PAUSADA `web-classic-wide` HEAD `90c2e56`, fora do main. Plano: "Depois da fila — rebase + re-gates + re-revisão".

### R-016 — Clássico: inverter a faixa (efeitos ao lado das máquinas, volume na ponta direita) — PENDENTE — 04/12 11:15–11:17
- **Ele disse:** "Retornar os dispositivos de efeitos para a lateral direita mas vamos inverter a ordem os efeitos ficam ao lado das maquinas e os controles de volume na ponta direita" + "isso que pedi é para o modo classico so o moderno permanece".
- **Versão canônica:** Objetivo: no modo clássico, inverter a ordem da faixa superior. Escopo: SÓ o clássico (o moderno permanece como o mockup, MASTER à esquerda); no clássico os efeitos ficam ao lado das máquinas e os controles de volume (MASTER) na ponta direita. Aceite: no clássico, efeitos junto às máquinas e MASTER à direita; no moderno, nada muda.
- **Evidência:** decisão registrada; implementação só na frente PAUSADA `web-classic-wide` HEAD `90c2e56` ("inverted strip"), fora do main.

### R-017 — 303 com a cara do 303, nas cores/botões do tema — CONCLUÍDO — 03/12 17:51
- **Ele disse:** "Quero que o 303 tenha a cara do 303 mas nessa pegada de cores botões e estilos.. a cara deve ter essa aparência, mas deve ter os botões knobs da 303 estilizada desse jeito".
- **Versão canônica:** Objetivo: a 303 manter a cara (layout e controles) da TB-303 original, com as cores, botões e estilo do tema novo. Escopo: as duas 303. Aceite: 303 reconhecível como 303, com knobs e estilo do tema.
- **Evidência:** clone ORB da 303, merge `0d7d8ea` (05/12 01:26), + fundo industrial `260b241`; ao vivo OK.

### R-018 — Clonar o ORB-338X (estilo/layout da 303, depois a 303 completa) — CONCLUÍDO — 04/12 20:43–21:24
- **Ele disse:** "Vamos usar outra skin... https://github.com/lovkov-ops/ORB-338X" + "Só o estilo dele no nosso layout" + "Peuse o layout dele nas 303" + "Deixa os botões da 303 igual a donorb" + "Copiar o 303 completo do orbe colocar no nosso" + "Essa interface ficou horrível. Clone a 303 do ORB E COLOQUE NO NOSSO PROJETO" + "A única mudança vai ser ele todo na vertical".
- **Versão canônica:** Objetivo: abandonar a skin desenhada no Pillow e clonar a 303 do ORB-338X. Escopo: estilo, layout, botões e painel completo da 303 do ORB, adaptados ao nosso layout; as duas 303 empilhadas na vertical, como o nosso rack; manter o nosso nome. Aceite: as duas 303 no ar iguais às do ORB (só com o nosso nome), empilhadas na vertical.
- **Evidência:** merge `0d7d8ea` (05/12 01:26); deploy + verificação ao vivo OK.

### R-019 — Todas as funções do ORB no nosso projeto — EM ANDAMENTO — 04/12 21:17
- **Ele disse:** "Quero todas as funções donorb no nosso projeto..." + "Gostei das funções que não tem. No nosso, vamos implantar" (04/12 20:59).
- **Versão canônica:** Objetivo: trazer as 10 funções do ORB-338X para o Reborn (GENERATE, LFO, LEDs de step, waveform, pitch preview, persistir GENERATE/LFO/FLIP/efeitos com a música, fonte Inter, baterias no volume das 303 em músicas novas, SOLO/MUTE por canal do mixer, settings unificados pattern/song). Escopo: todo o projeto. Aceite: cada função do README do ORB presente e funcionando no Reborn, sem quebrar compatibilidade com músicas antigas.
- **Evidência:** plano `memory/best-of-three-plano.md` (aprovado 05/12 13:31); GENERATE + `.rbsx` no main (`f2315ee`); bitcrusher+medidores = item 8 do plano, integração EM ANDAMENTO (agente `6ba02a2e`); demais P0 = item 12 da fila.

### R-020 — Painel metálico com redes metálicas / fundo do painel — CONCLUÍDO — 04/12 21:55–21:58
- **Ele disse:** "Quero um painel metálico com redes metalicas" + "O painel é um único svg?" + "Eu falo do do fundo do painel" + "Cria o fundo do painel do jeito que levo e mostra aqui".
- **Versão canônica:** Objetivo: criar um fundo de painel metálico com redes metálicas (malha/perfurado) para os instrumentos. Escopo: fundo do painel (não os controles); mostrar antes de aplicar. Aceite: fundo metálico com malha, compatível com as cores do tema, aplicado nos painéis.
- **Evidência:** fundos industriais criados (303/808/909); 303 aplicado no merge `260b241`, ao vivo OK 11:46; 808/909 no merge `197b566`.

### R-021 — Clonar painel da 808 (preto metálico brilhante) e da 909 (cores originais) — CONCLUÍDO — 04/12 22:07
- **Ele disse:** "Clona também o painel da 808 num preto metálico brilhante e da 909 usando as cores originais e cria um fundo de painel de instrumentos modernos compatível com as cores do ORB e manda para o agente".
- **Versão canônica:** Objetivo: clonar os painéis da 808 e da 909 do ORB. Escopo: 808 em preto metálico brilhante; 909 nas cores originais (creme + laranja); fundo de painel moderno compatível com as cores do ORB. Aceite: 808 e 909 no ar com os painéis clonados e o fundo moderno.
- **Evidência:** merge `197b566` (05/12 13:45); ao vivo OK.

### R-022 — Clonar 808 e 909 do ORB — CONCLUÍDO — 05/12 03:23
- **Ele disse:** "Clonar o 808 909 e alterar o fundo do painel para painéis metálicos industriais, coisa de homem bruto. Estilo hard techno.. deve ficar igual ao 303 alinhado completamente...".
- **Versão canônica:** Objetivo: clonar a 808 e a 909 do ORB com fundos metálicos industriais (estilo hard techno), alinhados com a 303. Escopo: 808 + 909. Aceite: 808 e 909 no ar, fundos industriais, alinhados com a 303.
- **Evidência:** merge `197b566` (05/12 13:45); ao vivo OK. (A parte do sampler desta mesma mensagem virou R-049.)

### R-023 — Spec por máquina (05/12 13:30) — CONCLUÍDO — 05/12 13:30–13:31
- **Ele disse:** "Vamos fazer assim, a moderna do 303 só projeto original com as melhorias dos forks. A 808 em Back sem a tela dos MoDs A 909 original padrão Roland E a nossa 909 padrão sampler. Rack de efeitos superior no nosso padrão Paterns e Mixer lateral direito padrão de skin no skin moderna adondepo original, mas com as funções do ORB Sampler no padrão de skin que já usamos. 909 com as nossas cores..." + "Aprovo a paleta e o plano" + "Com as funções Midi que pedi neTa madrugada".
- **Versão canônica:** Objetivo: fixar o visual de cada máquina. Escopo: 303 moderna = projeto original + melhorias dos forks; 808 em preto (black), sem a tela dos mods; 909 = padrão original Roland (creme + laranja); sampler = padrão 909 com as nossas cores; rack de efeitos superior no nosso padrão; PATTERN + mixer lateral direito no padrão da skin moderna original, com as funções do ORB; incluir as funções de MIDI pedidas de madrugada. Aceite: cada máquina no ar com o seu padrão; MIDI incluído.
- **Evidência:** todos os padrões no main e ao vivo: 303 `0d7d8ea`+`260b241`; 808 `197b566`+`4425be0`+`5bf57c5`; 909 `197b566`+`090e2b8`; sampler `2c919a1`+`fc6d30c`+`090e2b8`+`8403a3e`; MIDI `ad157d5`.

### R-025 — 808 final: igual à nossa, MIX à direita, sem os FX do rack superior — CONCLUÍDO — 05/12 16:28
- **Ele disse:** "Mar igual ao nosso só com o Mixer do lado direito, sem os efeitos que já tem no rack superior".
- **Versão canônica:** Objetivo: a 808 ficar igual à nossa (clone ORB, painel industrial), com a coluna MIX à direita, sem os módulos de FX por fileira (PCF/DELAY/DIST/COMP), porque esses efeitos já existem no rack superior; sem placa (nem Pitch Black, nem ReBirth). Escopo: fileira da 808. Aceite: 808 no ar com PATTERN à esquerda + painel + MIX à direita (só PAN, fader LEVEL, EQ HI/MID/LO, LEDs solo/medidor, sem botão "C"); sem DELAY/DIST/PCF/COMP na fileira; sem placa.
- **Evidência:** merge `5bf57c5` (06/12 06:57); verificação ao vivo OK 11:45 (5 pontos).

### R-026 — Tirar a placa da 808 agora — CONCLUÍDO — 05/12 14:36
- **Ele disse:** "Tira a placa da 808 agora".
- **Versão canônica:** Objetivo: remover a placa (retângulo preto "mod view" / ReBirth plaque) da fileira da 808. Escopo: só a 808. Aceite: lado direito da 808 sem a placa, no ar.
- **Evidência:** merge `466ec3b` (06/12 03:09); ao vivo OK 03:14 (placa sumiu).

### R-027 — Fundo único industrial para as 303 — CONCLUÍDO — 05/12 14:53
- **Ele disse:** "Você consegue criar um fundo único em estilo industrial para os 303? O que tá lá eu acho que não combina com o meu" (substituindo "Quero opções de fundo da tampa frontal do 303", 14:52).
- **Versão canônica:** Objetivo: UM único fundo em estilo industrial para as duas 303 (não várias opções). Escopo: fundo das duas 303, metal escuro escovado + malha + perfurado + filete laranja + "EDIT STEP" laranja + rebites. Aceite: as duas 303 no ar com o fundo industrial único.
- **Evidência:** fundo criado (`~/workspace/your_files/fundo-painel-303-industrial.svg`); merge `260b241` (06/12 08:16); ao vivo OK 11:46.

### R-028 — Sem espaços vazios; dois vazios nas máquinas; seguir o padrão da 808 — CONCLUÍDO — 05/12 14:50–14:51
- **Ele disse:** "Não deve ter espaços..." + "Vazios nas máquinas vc deixou dois" + "Seguir o padrão da 808".
- **Versão canônica:** Objetivo: zero espaços vazios no rack inteiro. Escopo: as duas máquinas com vazio (909 à direita do RC; 808 com o retângulo da placa); o padrão a copiar é a fileira da 808 (controles até a coluna MIX). Aceite: nenhuma fileira com vão vazio; tudo encostado no MIX.
- **Evidência:** merge `090e2b8` (909 até o MIX; ao vivo OK 04:05) + `4425be0` (808 preenchida nas duas faces; ao vivo OK 05:21). Correção de rota registrada: a 808 também tinha vão (conteúdo até 358,6, MIX em 538) — o padrão copiado foi o ORB 808.

### R-029 — Sampler cópia fiel com botões, sem efeitos laterais, visual interligado — CONCLUÍDO — 05/12 14:38
- **Ele disse:** "E ficou espaços vazios. O sampler tá ainda no modelo antigo, deve ser a cópia fiel com os botões vc não removeu os efeitos do lado direito e esquerdo os paterns ficam no painel direito e todo deve ter um visual interligados e consistente" + "Lance o agente que revisa o layout e compara com os layouts dos dois para corrigir".
- **Versão canônica:** Objetivo: refazer o sampler como cópia fiel da 909, com os botões, sem os painéis de efeitos laterais (S·DLY à esquerda, S·PCF à direita), com visual interligado e consistente com o resto do rack. Escopo: fileira do sampler; lançar um agente de revisão de layout comparando com os dois layouts (ORB e nosso). Aceite: sampler no ar como cópia fiel da 909 (PATTERN + painel + MIX), sem flancos de efeitos, visual consistente.
- **Evidência:** merge `090e2b8` (06/12 03:59); ao vivo OK 04:05 (sampler PATTERN + MIX sem DELAY/PCF, sem S·DLY/S·PCF). Nota: o trecho "os paterns ficam no painel direito" é AMBÍGUO frente à ordem de 04/12 (PATTERN na coluna esquerda de cada fileira, inclusive o sampler) — registrado como Decide em aberto (ver § Decides); o layout manteve PATTERN à esquerda.

### R-033 — Criar skill de QC — CONCLUÍDO — 04/12 08:29
- **Ele disse:** "E um outro agente na frente do rebirn web. Você esqueceu de colocar a logo lá no app hj vc substituiu o nome mas na logo dele quero a placa do Reborn 338 que já aprovamos no QC. Crie uma skill de QC para certificar que todas as etapas estão de acordo com o roadmao e o plano de implantação, e usar sempre que terminar uma tarefa".
- **Versão canônica:** Objetivo: criar uma skill de QC que certifique cada tarefa terminada contra o roadmap e o plano de implantação, e usá-la sempre ao terminar uma tarefa. Escopo: skill + uso obrigatório no fim de cada tarefa. Aceite: skill criada; toda tarefa passa por ela antes de ser reportada como pronta.
- **Evidência:** `~/workspace/custom-skills/qc-reborn-338/SKILL.md`; usada em todas as frentes desde então (veredito APROVADO/REPROVADO com defeitos arquivo:linha).

### R-034 — Otimizar a velocidade: reduzir agentes na VM, acelerar a 303 — CONCLUÍDO — 04/12 18:10–18:19
- **Ele disse:** "E a skin, como tá está sentando muito para criar a skin moderna" + "Quem a forma de otimizar isso? Diminuir o número de agentes na VM?" + "Sim, reduz e acelera a 303".
- **Versão canônica:** Objetivo: acelerar a criação da skin moderna, que estava lenta. Escopo: reduzir o número de agentes rodando na VM e priorizar/acelerar a 303. Aceite: menos agentes concorrentes; 303 priorizada.
- **Evidência:** agentes reduzidos na época; 303 priorizada e entregue via clone ORB (R-018).

### R-035 — Foco um por vez: iterar, deploy, ir para o próximo — CONCLUÍDO — 04/12 18:28
- **Ele disse:** "Foco um por vez iterar, deply e ir para o próximo".
- **Versão canônica:** Objetivo: trabalhar com foco total em um item por vez (iterar, deployar, só então ir para o próximo), sem paralelizar o mesmo item. Escopo: todo o projeto. Aceite: sequência de um item por vez com deploy verificado entre itens.
- **Evidência:** virou o plano sequencial (`memory/plano-sequencial.md`, 05/12 21:18, R-130); fila única de integração.

## 3 — Rack, FX e modularização

### R-036 — Plano modular (PDF) + baixar o projeto e implementar — CONCLUÍDO — 03/12 15:57–15:59
- **Ele disse:** "OpenRB-338. Modular." + "https://github.com/esaaraujo-lab/OpenRB-338" + "[PDF Plano_OpenRB-338_Modular.pdf] Plano para implementar essas funçoes" + "quero que vc baixe o projeto no nosso sandobox e implemente o que for necessario. vc ja tem os dados das conversas anteriores, vamos implementar isso agora".
- **Versão canônica:** Objetivo: implementar a modularização do OpenRB-338 conforme o plano em PDF. Escopo: baixar o projeto (`esaaraujo-lab/OpenRB-338`) no sandbox e implementar o necessário, usando o contexto das conversas anteriores. Aceite: projeto no sandbox; plano implementado (módulos/rack).
- **Evidência:** projeto baixado; modularização implementada (chunks `RACK`/`RPLG`/`RFXD`, Módulo 5 passos 1–5 no main).

### R-037 — Começar o T9.1 (rack slots) — CONCLUÍDO — 03/12 15:58
- **Ele disse:** "Começar o T9.1 no z.ai".
- **Versão canônica:** Objetivo: começar a tarefa T9.1 do roadmap (slots do rack na engine) usando o z.ai como motor de agente. Escopo: T9.1. Aceite: T9.1 implementado e commitado.
- **Evidência:** rack implementado — Módulo 5 passos 1–5 no main (layout dinâmico `b5032a5`, menus+`+` `34096b2`, collapse `b4f9d32`, slot genérico `c0ad9da`, FX dedicado `1d0cfc5`).

### R-038 — Modularização: instrumentos extras compatíveis com .rbs; mod por 808/909 — CONCLUÍDO — 03/12 17:03
- **Ele disse:** "e ja implementar o plano de modularização para adicionar mais instrumentos extras. compativeis com os rbs e e se abrir no rebirth comun, ele abre com os padroes sem dar erro. tambem adicionar a opção de carregar um mod especifico na 808 e outro na 909 e se tiver outra 808 ou 909 tambem carregar um mod separado nelas, e o rbs salva essas informaçoes. e se abrir num rebirth normal abre o padrao." + "E o sistema de modularizacao? Adicionar mais módulo de 303 ou 808 ou 909 cada qual com rack de efeitos? E carregar mods independentes nos 808 e 909?" (03/12 22:32).
- **Versão canônica:** Objetivo: rack modular compatível com o ReBirth original. Escopo: (a) instrumentos extras compatíveis com `.rbs`; abrir no ReBirth comum abre só com os padrões, sem erro; (b) cada 808 e cada 909 (inclusive extras) pode carregar um mod (`.rbm`) separado, salvo no `.rbs` por instância; abrir no ReBirth normal usa o padrão. Aceite: `.rbs` com módulos/mods abre no ReBirth comum sem erro, só com o padrão; no Reborn, cada instância usa o seu mod.
- **Evidência:** chunks `RKIT`/`RACK` + mods por instância no motor e no player (merge `7f2c4a0` e Módulo 5). Nota: "adicionar mais instrumentos extras ao rack" foi SUPERADO pelo rework do sampler (merge `2c919a1`) — o rack ficou fixo (2×303, 808, 909, sampler); `rack.add` removido.

### R-039 — Um só arquivo .rbse compatível + exportar .rbs padrão — CONCLUÍDO — 03/12 17:05–17:22
- **Ele disse:** "ttalvez salvar uma versão rbs padrao e uma versão padrao novo, o que vc acha? .rbse que tambem pode ser lido pelo rebirth padrao" + "Um só arquivo .rbse, compatível" + "E para abrir ele abre os dois".
- **Versão canônica:** Objetivo: um só arquivo oficial `.rbse`, compatível com o ReBirth comum, que abre tanto `.rbs` quanto `.rbse`. Escopo: `.rbse` = `.rbs` válido + chunk extra; exportar `.rbs` padrão limpo quando precisar mandar para o ReBirth comum. Aceite: abrir `.rbs` e `.rbse` no Reborn; `.rbse` abre no ReBirth comum com o padrão (renomeando para `.rbs` se o seletor filtrar); exportação de `.rbs` padrão existe.
- **Evidência:** `.rbse` implementado (merge `2c919a1`); "File > Export Standard .rbs" criado no mesmo merge. A ideia de "salvar as duas versões em toda gravação" foi SUPERADA pela decisão do arquivo único.

### R-040 — Rack de efeitos dedicado por instrumento — CONCLUÍDO — 03/12 18:01
- **Ele disse:** "Quero também um rack independente de efeitos na horizontal que eu posso adicionar um rack para cada instrumento. Por exemplo um rack d defeitos para 1 303 e um rack para a 808 se eu adicionar um rack de efeitos para a 808 ele roteia para o rack dedicado e não mais ao rack Master. Se eu não criar um rack dedicado ele usa o rack Master. O rack de efeitos dedicado não precisa ter o master outlet e nem faz sentido pois a saída do rack dedicado vai para o master e do é que importamos a música completa".
- **Versão canônica:** Objetivo: cada instrumento poder ter seu próprio rack de efeitos horizontal. Escopo: com rack dedicado, o instrumento roteia para ele e depois para o Master; sem rack dedicado, vai direto ao Master; o rack dedicado NÃO tem saída master (a saída dele é o Master, de onde sai a música completa/export). Aceite: instrumento com rack dedicado soa via dedicado → Master; sem dedicado, direto ao Master; músicas antigas (sem dedicado) soam byte-idênticas.
- **Evidência:** Módulo 5 passo 5, merge `1d0cfc5` no main.

### R-041 — Rack em cima, na horizontal — CONCLUÍDO — 03/12 17:58
- **Ele disse:** "Rack em cima, na horizontal" + "Ou ele fica também na horizontal como os instrumentos junto com a master, etc acho legal ele ficar na horizontal logo em cima".
- **Versão canônica:** Objetivo: o rack de efeitos ficar na horizontal, logo em cima, junto com Master e Mixer. Escopo: faixa única no topo (Master, Mixer, PCF, Delay, Distortion, Compressor) e as máquinas embaixo, uma embaixo da outra. Aceite: faixa de efeitos no topo da tela, máquinas embaixo.
- **Evidência:** faixa no topo no main (Módulo 5); visível no site desde 03/12.

### R-042 — Lógica de adicionar: botão direito + botão +; VSTi no slot; pattern editor por plugin — EM ANDAMENTO — 03/12 18:10
- **Ele disse:** "Só não pensei qual a lógica para adicionar o rack e os instrumentos adicionais... Qual a sua sugestão? Clique direito do mouse abre? E só rê o motor Vst Vsti o plugin Vst Vsti também deve ocupar um lugar no rack e se ajustar a largura? E a altura ele ocupa o tamanho necessário. Deve ter uma opção de recolher o plugin. E deve ter um patern editor para cada plugin de instrumento chamado pelo botão direito? Como pode os fazer isso funcionar com vst para implementar no futuro?" + "Aprova, passa pra implementação" (18:12).
- **Versão canônica:** Objetivo: definir e implementar a interação do rack. Escopo aprovado: (a) botão direito no rack abre o menu (adicionar instrumento/rack); botão `+` no fim do rack; (b) o VSTi ocupa um slot no rack como qualquer instrumento, largura ajustada à do editor (com limite/rolagem), altura = tamanho necessário do editor, com opção de recolher (recolhido fica só o cabeçalho); (c) pattern editor por plugin de instrumento, chamado pelo botão direito; as notas viram MIDI para o plugin e o áudio volta pelo canal do módulo (rack dedicado, se houver, depois Master). Aceite: menu de botão direito + botão `+` funcionais; VSTi no slot com recolher; pattern editor por plugin via botão direito.
- **Evidência:** menus + botão `+` no main (`34096b2`); slot genérico + `Command::ModuleMidi` no main (`c0ad9da`); host VST3 Fase 0 no main (`7f2c4a0`). PENDENTE: pattern editor por plugin (Módulo 5 passo 6, fila). Nota: o menu "Add instrument" foi SUPERADO/REMOVIDO pelo rework do sampler (`2c919a1`, rack fixo) — reavaliar no passo 6/7.

### R-043 — Flags de build — CONCLUÍDO — 03/12 18:47
- **Ele disse:** "Vamos criar Flags para entrar nas buids" + "Cria essas flags".
- **Versão canônica:** Objetivo: criar flags (recursos de build) para ligar/desligar cada novidade na hora de gerar a build. Escopo: `rack-modular`, `skin-nova`, `fx-dedicado`, `vst-host`; build estável (só o pronto) e experimental (todas ligadas). Aceite: builds geradas com as flags; tudo desligado = build estável.
- **Evidência:** flags criadas no commit `4514cb2`; CI estável + experimental.

### R-044 — Limpar releases antigas, só a última de cada sistema — CONCLUÍDO — 03/12 18:38
- **Ele disse:** "Limpa as antigas, deixa só a última de cada sistema".
- **Versão canônica:** Objetivo: limpar os arquivos antigos da release, deixando só a última build de cada sistema. Escopo: release `standalone-latest` (Windows, Mac Intel, Mac ARM). Aceite: só 3 arquivos na release, um por sistema, da build mais recente.
- **Evidência:** limpeza feita na época (118 arquivos removidos, ficaram 3). Nota: a limpeza automática no workflow foi oferecida, não ordenada — não implementada.

### R-046 — Lado esquerdo seguir a largura dos patterns — CONCLUÍDO — 03/12 16:57
- **Ele disse:** "o do lado esquero deve seguir o padrão de largura dos paterns".
- **Versão canônica:** Objetivo: a coluna da esquerda seguir a largura das colunas de pattern (70 px), não a da coluna de efeitos (82 px). Escopo: layout do rack. Aceite: coluna esquerda alinhada com as seções de pattern, sem passar da coluna.
- **Evidência:** largura aplicada no layout (coluna esquerda = 70, padrão dos patterns).

### R-047 — "Prossiga até finalizar o projeto principal" — EM ANDAMENTO — 03/12 22:51
- **Ele disse:** "Prossiga até finalizar o projeto principal que é a finalização das skins clássica e moderna como pedi e a modularizacao".
- **Versão canônica:** Objetivo: ordem permanente — prosseguir sem parar entre os passos até finalizar o projeto principal. Escopo: finalização das skins clássica e moderna + modularização. Aceite: skins + modularização finalizadas, com deploys verificados.
- **Evidência:** ordem permanente em vigor; skins e modularização avançaram (clones no main, Módulo 5 no main); projeto segue na fila sequencial (itens 8–13 + 14–21).

### R-048 — "E os plugins VST para windows e Mac" — EM ANDAMENTO — 03/12 22:51
- **Ele disse:** "E os plugins VST para windows e Mac".
- **Versão canônica:** Objetivo: os plugins VST para Windows e Mac fazem parte do projeto principal. Escopo: plugins VST3 para Windows e macOS. Aceite: plugins VST3 funcionais em Windows e Mac.
- **Evidência:** suíte VST3 = item 13 da fila; frente de implementação rodando (agente `853f9b42`, desde 06/12 12:38). Ver Tema 6.

## 4 — Sampler, kit e biblioteca de samples

### R-049 — Sampler 3-M4T1C: motor do 909, um sample por lane, samples embutidos — CONCLUÍDO — 05/12 03:23
- **Ele disse:** "Clonar o 808 909 e alterar o fundo do painel para painéis metálicos industriais, coisa de homem bruto. Estilo hard techno.. deve ficar igual ao 303 alinhado completamente... O sampler vamos usar uma outra abordagem. O que você acha de ondamoler usar a mesmo motor do 909 mas que eu consiga carregar cada instrumento com um sample nele. Carrego um kick um SNARE e assim por diante. Ele vai funcionar exatamente como o 909, descartamos o sampler atual criamos uma identidade visual diferente para ele, para ficar diferenciado do 909 comum, remove a adição de novas máquinas... Ele se comporta exatamente como o 909 com paternos controláveis e salva a track x com os simples embutidos nela. E ainda é compatível com as outras versões donorb e openrb se alguém baixar a música salva no Reborn ele força o novo 909 mas o nome desse simples será o 3-M4T1C" + "Da pra fazer isso? E ficar totalmente funcional? Em qualquer versão do Open e donOrb? Talvez salvar o ematic no nosso RBS proprio" + "Se for possível clona e já implementar" + "Pode fazer".
- **Versão canônica:** Objetivo: refazer o sampler como uma máquina 909. Escopo: (a) usar o mesmo motor da 909; (b) carregar um sample por lane (kick, snare, etc.); (c) funcionar exatamente como a 909, com patterns controláveis; (d) descartar o sampler atual e criar identidade visual diferente da 909 comum; (e) remover a adição de novas máquinas (rack fixo); (f) salvar a track com os samples embutidos nela; (g) compatível com ORB/OpenRB (quem baixar a música no Reborn usa o novo 909); nome "3-M4T1C". Aceite: sampler no ar como 909 com samples por lane, track salva com samples embutidos, compatível.
- **Evidência:** merge `2c919a1` (05/12 11:36); chunk `SMPL` v1 no `.rbse`; ao vivo OK.

### R-050 — "Integra o sampler no main" — CONCLUÍDO — 05/12 11:28
- **Ele disse:** "Integra o sampler no main".
- **Versão canônica:** Objetivo: integrar o sampler refeito (R-049) no `main`. Escopo: merge da branch do sampler. Aceite: sampler no `main` e no ar.
- **Evidência:** merge `2c919a1` (05/12 11:36); deploy Pages run 47543926081 SUCCESS.

### R-051 — Sampler clone do 909, toda a extensão do rack, Mixer na faixa — CONCLUÍDO — 05/12 12:46
- **Ele disse:** "Mas eu pedi que o sampler fosse o clone do 909, pegasse toda a extensão do rack, ter o Mixer na faixa.. Você também não xxkounou o 808 e 0 909 do Orb como pedi".
- **Versão canônica:** Objetivo: o sampler ser o clone da 909, ocupando toda a extensão do rack, com a coluna Mixer na faixa. Escopo: fileira do sampler (PATTERN + painel + MIX, largura total). Aceite: sampler no ar ocupando toda a largura do rack, com MIX à direita.
- **Evidência:** merges `fc6d30c` (sampler MIX) + `090e2b8` (layout); ao vivo OK 04:05.

### R-053 — Sampler sem janela de wave — CONCLUÍDO — 05/12 14:56
- **Ele disse:** "O Sampler não precisa da janela de Wave pq se não não cabe os botões".
- **Versão canônica:** Objetivo: sampler SEM janela de wave, porque com ela não cabem os botões. Escopo: fileira do sampler; o espaço vai para os botões. Aceite: sampler no ar sem janela de wave, com todos os botões cabendo.
- **Evidência:** merge `090e2b8`; ao vivo OK 04:05 (sem janela de wave).

### R-054 — Sampler sem delay e sem PCF — CONCLUÍDO — 05/12 13:39
- **Ele disse:** "A Nova Sampler 909 não é para ter o delay e o PCR é para seguir o padrão da 909 mas com nossas alterações e podemos carregar os simples manualmente nela".
- **Versão canônica:** Objetivo: o sampler 909 NÃO ter delay nem PCF; seguir o padrão da 909 com as nossas alterações; carregar os samples manualmente em cada lane. Escopo: fileira e MIX do sampler (MIX mantém PAN, fader, DIST/COMP). Aceite: sampler no ar sem DELAY e sem PCF, com LOAD manual por lane.
- **Evidência:** merges `fc6d30c` + `090e2b8`; ao vivo OK 04:05 (MIX sem DELAY/PCF).

### R-055 — Knobs por lane para carregar cada sample (BD, SD, snare, CH, OH...) — CONCLUÍDO — 05/12 15:03
- **Ele disse:** "Knobs. Pois é uma réplica fiel com a função de carregar cada sample no seu lugar BD SD snare ch etc".
- **Versão canônica:** Objetivo: o sampler, como réplica fiel da 909, ter knobs por lane (TUNE/LEVEL e DEC) COM a função de carregar cada sample no seu lugar (BD, SD, snare, CH, OH...). Escopo: todas as lanes do sampler. Aceite: cada lane com seus knobs e com LOAD do seu sample.
- **Evidência:** merge `2c919a1` (knobs por lane + LOAD) + `8403a3e` (kit); ao vivo OK 11:50 (11 lanes com FLAM/TUNE/DEC e LOAD).

### R-056 — Testar o sampler com WAV, REX, AIFF, MP3 e outros — CONCLUÍDO — 04/12 08:14
- **Ele disse:** "Preciso também que vc teste o sampler carregando simples de wave rex aiff mp3 e outros formatos".
- **Versão canônica:** Objetivo: testar o sampler carregando samples em vários formatos. Escopo: WAV, REX, AIFF, MP3 e outros formatos. Aceite: relatório de quais formatos carregam e quais não.
- **Evidência:** loaders implementados: WAV (PCM/float), AIFF, MP3, FLAC, OGG Vorbis, AIFF-C. **REX2 NÃO suportado** (documentado no merge `2c919a1`).

### R-057 — Biblioteca de samples (Drive Hard Techno) + kit inicial — CONCLUÍDO — 05/12 15:07–15:28
- **Ele disse:** "Tenho uma biblioteca de simples meus que quero usar para minhas produções" + "No Pc e no meu Google drive" + "Monta um kit inicial com os samples daí" + "Deixa embutido no sampler como padrão" + "E continua a o projeto".
- **Versão canônica:** Objetivo: usar a biblioteca de samples dele (pasta "Hard Techno" no Drive compartilhado) para montar um kit inicial e deixá-lo embutido no sampler como padrão. Escopo: localizar a biblioteca (PC + Google Drive); montar o kit inicial com os samples dela; embutir como padrão; continuar o projeto. Aceite: kit inicial montado a partir da biblioteca dele e embutido no sampler.
- **Evidência:** biblioteca localizada (pasta Hard Techno, id `1uS2u481x7dNXnS0x39K_HGvrG4KQ2ZDM`, 69 packs); kit 11/11 montado; embutido no merge `8403a3e`; ao vivo OK 11:50.

### R-058 — Kit embutido no sampler como padrão — CONCLUÍDO — 05/12 15:28
- **Ele disse:** "Deixa embutido no sampler como padrão."
- **Versão canônica:** Objetivo: o kit inicial ficar embutido no sampler como padrão (toda abertura já vem com o kit carregado). Escopo: sampler 3-M4T1C, 11 lanes. Aceite: abrir o app e o sampler já estar com o kit padrão carregado, sem LOAD manual.
- **Evidência:** merge `8403a3e` (`App::fresh()` carrega o kit; 11 WAVs em `assets/samples/default-kit/`); ao vivo OK 11:50.

### R-059 — Completar o kit com toms e rimshot — CONCLUÍDO — 05/12 19:51
- **Ele disse:** "Completa o kit com toms e rimshot".
- **Versão canônica:** Objetivo: completar o kit inicial com os toms (LT, MT, HT) e o rimshot (RS) que faltavam. Escopo: 4 lanes (LT, MT, HT, RS), escolhidas por duração (toque mais longo = tom mais grave). Aceite: kit com 11 de 11 lanes.
- **Evidência:** LT/MT/HT/RS adicionados (`KIT.md` "11 de 11"); repo `reborn-338-samples` commit `85e1564`; app merge `8403a3e`; ao vivo OK 11:50.

### R-060 — Loops (synth loops) no repositório — CONCLUÍDO — 05/12 15:36
- **Ele disse:** "Use lopos" + pasta "8. Synth Loops" (link do Drive).
- **Versão canônica:** Objetivo: usar os loops da pasta "8. Synth Loops" (13 loops de synth a 160 BPM, wet + dry + MIDI). Escopo: loops no repositório de samples, por estilo/tipo. Aceite: loops disponíveis no repositório, listados no `index.json`.
- **Evidência:** 116 loops no repo `reborn-338-samples` (~190 MB); pasta "8. Synth Loops" id `12XELQm8lSom0jgqQzgrxYP_6QGfLFkkr`.

### R-061 — "Dry tbm" (usar também as versões dry dos loops) — PENDENTE — 05/12 15:47
- **Ele disse:** "Dry tbm".
- **Versão canônica:** Objetivo: usar também as versões dry (sem efeito) dos loops, junto com as wet. Escopo: loops dry da pasta "8. Synth Loops" (subpasta "1. Dry", 13 WAVs). Aceite: versões dry disponíveis no repositório, ao lado das wet.
- **Evidência:** dry FORA do repo (822 MB, além dos tetos da população); documentado no README do repo `reborn-338-samples` como "deixado de fora". Nenhuma frente ativa.

### R-062 — Loop slicer: cortar loops / cut na 909 — PENDENTE — 05/12 15:38
- **Ele disse:** "Corte diversos loops e use em partes. Ou um cutof na 909 onde eu posso selecionar virar um botão para tocar só uma parte e mas outro Knob eu escolho onde do loop vou usar...".
- **Versão canônica:** Objetivo: cortar loops em partes e usá-las em partes — OU um controle de corte na fileira da 909/sampler: um botão toca só uma parte do loop e outro knob escolhe em que ponto do loop usar. Escopo: sampler/909. Aceite: conseguir tocar só uma parte escolhida de um loop, com o ponto selecionável por knob.
- **Evidência:** ideia registrada, frente NÃO lançada; conecta com o plano item 18 (port do WARP/markers do Acid para o sampler). Ver § Decides (tensão com a ordem que descartou warp).

### R-063 — Repo no GH só para os samples — CONCLUÍDO — 05/12 15:57
- **Ele disse:** "Cria um repositório no gh só para linkar os simples no nosso Reborn".
- **Versão canônica:** Objetivo: criar um repositório no GitHub só para os samples, que o Reborn referencia (linka) em tempo de execução. Escopo: repo público, sem código do app. Aceite: repo criado; app lê os samples dele sem novo deploy.
- **Evidência:** repo `esaaraujo-lab/reborn-338-samples` (criado 05/12 15:57); app lê `index.json` via raw.githubusercontent.

### R-064 — Samples por estilo/tipo, sem nomes de pacotes, master que lista sozinho — CONCLUÍDO — 05/12 16:02
- **Ele disse:** "Suba os zamplea por tipo sem criar pastas por nome dos pacotes, separar por estilo e por tIPO de sample mas sem citar nomes dos pacotes... Quando eu for carregar um o Reborn vai ter os endereços por estilo e tipo de sample se é só os shots lopos synths etc cria um master que lista sozinho as pastas e quando eu adicionar mais pastas não precisa deploy um novo Reborn".
- **Versão canônica:** Objetivo: organizar os samples por estilo e por tipo, sem citar nomes de pacotes, com um índice master que lista as pastas sozinho. Escopo: estrutura `samples/<estilo>/<tipo>/` (tipos: one-shots, loops, synths, midi); `index.json` master na raiz, gerado por script; o app busca o `index.json` em tempo de execução — adicionar pastas NÃO exige novo deploy do Reborn. Aceite: samples organizados sem nomes de pacotes; `index.json` lista tudo; nova pasta aparece sem deploy.
- **Evidência:** repo `reborn-338-samples` (3.709 arquivos); `scripts/build_index.py` + workflow `update-index.yml` (regenera o `index.json` a cada push — verificado funcionando).

### R-065 — Popular o repo com a biblioteca — CONCLUÍDO — 05/12 16:08
- **Ele disse:** "Popular o repositório com os zamplea da minha biblioteca só os zamplea e os mídis separados por estilo e tipo de sample".
- **Versão canônica:** Objetivo: popular o repositório de samples com a biblioteca dele — só samples e MIDIs, separados por estilo e tipo. Escopo: one-shots, loops e MIDIs da pasta Hard Techno. Aceite: repo populado por estilo/tipo, com `index.json` atualizado.
- **Evidência:** população completa (agente `822809df`, 05/12 18:15): HEAD `3c46f60`, 3.709 arquivos, ~830 MB (2.075 one-shots, 116 loops, 1.514 MIDIs). Deixados de fora (documentado no README): ~8.100 one-shots além dos tetos, ~8.500 loops, dry dos loops, renders de presets, stems, pasta celta/folk.

## 5 — MIDI

### R-066 — MIDI no standalone: revisar funções + melhorias — CONCLUÍDO — 04/12 11:30
- **Ele disse:** "Revisar para adicionar as funçoes midi ao StandAlone e melhorias https://github.com/gitribs/OpenRB-PCF https://github.com/gitribs/OpenRB-Distort https://github.com/gitribs/OpenRB-Delay https://github.com/Kyoaikun/openrb-338-android https://github.com/pingw33n/nice-plug https://github.com/gitribs/OpenRB-ModLoader analisar e fazer correçoes e fixes dos nosso projeto. adicionar ao planejamento plano de engenharia dev e roadmap com um historico completo do que ja foi feito e validado. e como foi feito para as proximas rodadas".
- **Versão canônica:** Objetivo: revisar e adicionar as funções de MIDI ao standalone, com melhorias, analisando os repositórios indicados (efeitos gitribs, Android, nice-plug, ModLoader) e fazendo correções/fixes no nosso projeto. Escopo: também adicionar ao planejamento o plano de engenharia + roadmap com o histórico completo do que já foi feito e validado e como foi feito, para as próximas rodadas. Aceite: MIDI no standalone funcionando; plano de engenharia e roadmap atualizados com o histórico.
- **Evidência:** MIDI standalone no main (merge `ad157d5` + hotfix `a39d37b`); plano de engenharia (`eng-plan`, branch `2623a90`); ROADMAP atualizado; skill `reborn-midi`.

### R-067 — MIDI Sync master/slave, teclados nativos, mapeamento adaptativo — CONCLUÍDO — 05/12 04:00
- **Ele disse:** "A versão stand Aline deve ter midinsync master salve e ainda ler nativamente os teclados Midi conectados ou podemos mapear tudo também, se eu mapear as teclas ele já me as demais teclas para eu não precisar mapear teclanpor tecla. Deve ser adaptativo 303!mapeia para funções de teclas no teclado e 909 e 808 aciona as batidas".
- **Versão canônica:** Objetivo: o standalone ter MIDI Sync (master/slave) e ler nativamente os teclados MIDI conectados, com mapeamento adaptativo. Escopo: (a) Sync master e slave; (b) detecção automática dos teclados/dispositivos MIDI plugados; (c) MIDI Learn/mapa adaptativo — mapear algumas teclas e o resto se deduz sozinho, sem mapear tecla por tecla; (d) 303 mapeia funções nas teclas; 808 e 909 acionam as batidas. Aceite: teclado plugado é detectado sozinho; Sync master/slave funciona; mapear poucas teclas preenche o resto; 303/808/909 respondem ao teclado.
- **Evidência:** merge `ad157d5`: slave clock, auto-detect + re-scan de portas, MIDI Learn + mapa adaptativo (âncora + faixa contígua), canais 1–5 (303-1/303-2/808/909/sampler).

### R-068 — MIDI antes do VST, depois de clones+sampler; frente MIDI pode correr junto — CONCLUÍDO — 05/12 04:04–04:15
- **Ele disse:** "Implementar o Midi antes do vst e depois da tarefa das dia afrente são clone 898 909 e sampler" + "A frente Midi pode correr junto afinal ela não depende das skins e layout né?" + "Pode ficar a modo então junto".
- **Versão canônica:** Objetivo: ordenar o MIDI — implementar o MIDI antes do VST e depois das tarefas da frente (clones 808/909 + sampler); a frente MIDI pode correr em paralelo, pois não depende de skins/layout. Escopo: ordem de execução. Aceite: clones + sampler primeiro, MIDI depois, VST por último; frentes em paralelo onde independentes.
- **Evidência:** ordem seguida: clones (`197b566`) + sampler (`2c919a1`) → MIDI (`ad157d5`) → VST3 (item 13, em andamento).

### R-069 — "Prossiga e já aprovo o midi standalone" — CONCLUÍDO — 05/12 21:24
- **Ele disse:** "Prossiga e já aprovo onmidi standalone".
- **Versão canônica:** Objetivo: aprovar o MIDI standalone e autorizar o prosseguimento (integração). Escopo: MIDI standalone. Aceite: MIDI standalone integrado no main e no ar.
- **Evidência:** merge `ad157d5` (06/12 01:15) + hotfix `a39d37b`; deploy Pages run 47610088975 SUCCESS; ao vivo OK 01:54.

### R-070 — MIDI → patterns na 303 (MIDIs do Hard Techno) — EM ANDAMENTO — 05/12 15:38
- **Ele disse:** "Usa o MIDI para fazer pattern na 303" + "Buscar todos os mídis na pasta do hardtechno para embutir paterns prontos o 303" + "Veja qual a melhor plano de ação para essa frente." (15:40).
- **Versão canônica:** Objetivo: usar os arquivos MIDI da pasta Hard Techno para criar patterns prontos na 303. Escopo: todos os MIDIs da pasta; melódicos → 303 (16 passos/barra, quantizar em 16avos, transpor oitavas para o alcance da 303, accent por velocidade, slide em legato); apresentar o melhor plano de ação antes. Aceite: patterns prontos embutidos (banco de fábrica); demo que toca.
- **Evidência:** frente `c5458ac1`, branch `midi-to-303-patterns` HEAD `7b7e3e5`: 1.501/1.501 MIDIs convertidos, 7.354 patterns 303 + 43 por drum machine, banco curado de 107 entradas, demo `assets/demo-hard-techno.rbse` que toca (pico 0,698). Plano item 9 — falta: gates com VM quieta → revisor → merge + deploy.

### R-071 — MIDIs para patterns nos 808/909/sampler — EM ANDAMENTO — 05/12 15:41
- **Ele disse:** "Usa também os mídis para criar paterns programados nos 808 909 e no meu 909".
- **Versão canônica:** Objetivo: usar os MIDIs também para criar patterns programados na 808, na 909 e no sampler (3-M4T1C). Escopo: MIDIs de bateria (canal 10/GM) → patterns nas três máquinas (mapa GM → lanes; accent por velocidade; flam onde fizer sentido). Aceite: patterns de bateria prontos nas três máquinas.
- **Evidência:** mesma frente de R-070 (branch `midi-to-303-patterns`): 43 patterns por drum machine; plano item 9 — falta gates → revisor → merge + deploy.

### R-072 — Editor de pattern MIDI para todos os instrumentos — EM ANDAMENTO — 05/12 15:42
- **Ele disse:** "Busca na pasta hardtechno para buscar os mídis para embutir nos paterns o editor de patern Midi para todos os instrumentos".
- **Versão canônica:** Objetivo: editor de pattern MIDI para todos os instrumentos, alimentado pelos MIDIs da pasta Hard Techno. Escopo: importar `.mid` para o pattern atual, editar (303: piano-roll/steps com pitch/accent/slide; bateria: grade por lane com accent/flam) e exportar o pattern como `.mid`. Aceite: importar, editar e exportar patterns MIDI em todos os instrumentos.
- **Evidência:** frente `f959f212`, branch `midi-pattern-editor`, commit `dcc0714` (13 testes passando); plano item 10 — falta: corrigir o teste de smart-import (Purgatory 12), remover 2 testes debug, notas de modo no `state.md`; depois revisor → merge + deploy.

### R-073 — Smart import de MIDI (lê partes, distribui, lê o modo?) — EM ANDAMENTO — 05/12 15:45
- **Ele disse:** "Deve ter a opção de eu importar um Midi e o Reborn adapta esse Midi lê o que é cada um e criar as faixas com o Midi distribuindo nos seus devidos lugares e nas notas no local correto e por tipo. Da pra fazer ele ler o modo e importar corretamente também?".
- **Versão canônica:** Objetivo: importar um MIDI e o Reborn adaptar sozinho — ler o que é cada parte, criar as faixas e distribuir cada parte no seu lugar, com as notas no local correto, por tipo; e ler o modo (tom/modo) e importar corretamente. Escopo: leitura automática do arquivo (tipo, tracks, canais, tempo, compasso, meta); detecção de tom/modo pela key signature ou, sem ela, por histograma de pitch classes; importação PRESERVA o modo (só transpõe oitavas); mostrar tom/modo detectado na UI; parte não classificável vai para a 303 como melódica + flag na UI (nunca inventar bateria). Aceite: importar um MIDI e ver as faixas criadas nos lugares certos, no tom/modo original.
- **Evidência:** confirmado a ele que SIM, dá para ler o modo (05/12 15:45); implementado na frente `f959f212` (`dcc0714`); plano item 10 — 1 teste falhando (smart-import do Purgatory 12: linha monofônica fragmentada pela regra de split).

### R-074 — Detecção de partes + automação total — EM ANDAMENTO — 05/12 15:46
- **Ele disse:** "Ele acha synths melodias scraches etc e monta nas 303 cada parte nonparter e automatizar tudo".
- **Versão canônica:** Objetivo: o importador achar cada TIPO de parte (synth, melodia, scratch etc.) e montar cada parte nas 303, automatizando tudo (um clique: ler → classificar → distribuir → patterns criados + resumo). Escopo: heurísticas documentadas (nome da track, faixa de pitch, densidade, caráter); partes incertas marcadas na UI; só há 2 303s — as 2 partes principais vão para 303-1/303-2 (melodia/lead primeiro, depois baixo/synth); as demais viram patterns adicionais no banco (32 slots) — nada descartado sem registro. Aceite: importar um MIDI com várias partes e ver cada parte na sua 303, com resumo; extras registrados no banco.
- **Evidência:** implementado na frente `f959f212` (`dcc0714`); plano item 10 — mesmo follow-up de R-072/R-073.

### R-075 — MIDI embutido no motor sem third-party; Sync/controllers/Learn; varredura completa — CONCLUÍDO — 06/12 12:41
- **Ele disse:** "No que dizer sentindo coloca as outras funções no planejamento do standalone e web. No que vou er. Para isso volte a analisar os repositórios para extrair completamente todo o desenvolvimento de todos os firmes e ramificação direto do openrb338 mesmo que não estejam em fork e adicionar mais funções. Integradas a Midi Sync controladores Midi learn. Midi embutido no motor sem precisar instalar third parte Midi,".
- **Versão canônica:** Objetivo: colocar as demais funções no planejamento do standalone e da web; para isso, voltar a analisar os repositórios e extrair COMPLETAMENTE todo o desenvolvimento de todos os forks e ramificações direto do OpenRB-338 (mesmo o que não está em fork) e adicionar mais funções — integradas a MIDI Sync, controladores MIDI e MIDI Learn; MIDI embutido no motor, sem precisar instalar programa MIDI de terceiros. Escopo: todos os forks do upstream + todas as branches do upstream (não só main) + repos não-fork; relatório completo + proposta de planejamento (NÃO editar `plano-sequencial.md` nem `vst-plugin-suite-plano.md`); lista de skills a criar/atualizar (sem criar skills nesta frente). Aceite: relatório com inventário completo (evidência repo+branch+arquivo:linha ou commit, status no Reborn, prioridade, esforço) + arquivo de proposta de planejamento.
- **Evidência:** varredura COMPLETA entregue 06/12 12:56: relatório em `~/workspace/research_notes/forks-completo-20261206/report.md` + proposta em `~/workspace/src/OpenRB-338/memory/plano-standalone-web-midi-proposta.md` (Fases M/W/S; itens 22+). Achados: 43 forks (novo: ORB-338X como fork); iOpenRB-338 404 (3ª vez); web completa do ORB como ref P0; Learn/mapa adaptativo/escravo/auto-detect/live notes JÁ estão no main (`ad157d5`) — gap real é só o sampler sem `midi_event` (canal 5); 12 gaps (P0 NVDA; P1 levels do ORB/TR-606/multi-toque/Devil Fish/verso do rack com cabos; P2 splash/TEXTURE/export vídeo/FX avulsos/orb-ffi/snaps/firmware FM-1). Nota: `midir` é crate compilado, não programa a instalar (só loopMIDI no Windows para porta virtual).

### R-076 — MIDI pronto para teclados/periféricos/mesas/map (futuro) — CONCLUÍDO — 03/12 17:26
- **Ele disse:** "E deixa pronto para adicionar mais instrumentos novos e mais efeitos e compatível com vst e vsti. Configurar o Midi para reconhecer teclados e periféricos Midi mesas controladoras Midi map etc para futuras atualização".
- **Versão canônica:** Objetivo: deixar a base pronta para o futuro — adicionar instrumentos/efeitos novos, compatibilidade VST/VSTi, e MIDI configurado para reconhecer teclados, periféricos MIDI, mesas controladoras e mapa MIDI. Escopo: base (não a implementação completa futura). Aceite: base pronta (slot genérico + host + MIDI com detecção e mapa).
- **Evidência:** slot genérico no main (`c0ad9da`); host VST3 Fase 0 no main (`7f2c4a0`); MIDI standalone com auto-detect + Learn + mapa adaptativo (`ad157d5`). Nota: "adicionar instrumentos novos" foi SUPERADO pelo rack fixo (R-038).

## 6 — VST3, plugins e DJ

### R-077 — Buscar DAWs no GH para o VST3 + renomear para Reason 338 — CONCLUÍDO — 03/12 18:14
- **Ele disse:** "Buscar daws no gh para implementar a função VST3 ver como funciona e como podemos implementar e fazer funcionar no nosso projeto. E vamos alterar o nome. O Nosso software será o Reason 338".
- **Versão canônica:** Objetivo: pesquisar DAWs no GitHub para entender como implementar a função VST3 no nosso projeto; e renomear o software para "Reason 338". Escopo: pesquisa de DAWs/hosts VST3 + rename do produto (janela, painel, site, docs; nomes técnicos ficam). Aceite: relatório de pesquisa com recomendação + nome "Reason 338" aplicado.
- **Evidência:** pesquisa em `memory/vst3-host-pesquisa.md` (recomendação: crate `vst3-host` 0.11.2); rename "Reason 338" aplicado na época. Nota: o nome "Reason 338" foi depois SUPERADO por "Reborn 338" (R-001); aviso registrado na época: Reason é marca da Reason Studios.

### R-078 — Plano VST commitado no roadmap — CONCLUÍDO — 03/12 18:24
- **Ele disse:** "Criar o plano e commitar no roadmap com as especificações completa para. Aproxima fase de implementar o Vst".
- **Versão canônica:** Objetivo: criar o plano da próxima fase do VST com as especificações completas e commitar no roadmap. Escopo: plano a partir da pesquisa, fases 0–4. Aceite: plano no roadmap e no GitHub.
- **Evidência:** `memory/vst3-plano.md` + ROADMAP (T10/T11); commitado.

### R-079 — Suíte VST: 5 plugins, um instalador, .RBS nos dois, botão de trilha MIDI — EM ANDAMENTO — 03/12 18:55
- **Ele disse:** "E vamos criar os plugins VST de cada instrumento, num único instalador. Um plugins com o rack completo e os plugins separados, o 808 909 303 todos com o rack Master com os efeitos. E consigo carregar o RBS no rack completo e nos módulos separados. Um botão para ele criar a trilha Midi completa na daw. Um único clique no botão de import do instrumento separado, já cria a trilha Midi já desenhada... Se abrir o rack completo no Vst na daw e eu arrastar um instrumento ele se destaca e arrastonoara uma faixa Midi e vai o rack de efeitos colado nele e aí é só clicar no botão para exportar a Midi com o botão...".
- **Versão canônica:** Objetivo: criar os plugins VST de cada instrumento num único instalador. Escopo: (a) um plugin com o rack completo + plugins separados (303, 808, 909, sampler), todos com o rack Master com os efeitos; (b) carregar `.rbs` no rack completo e nos módulos separados (o separado carrega só a sua máquina); (c) botão que cria a trilha MIDI completa na DAW (um clique no import do separado já cria a trilha desenhada); (d) no rack completo, arrastar um instrumento destaca-o para uma faixa MIDI com o rack de efeitos colado, e o botão exporta o MIDI. Aceite: 5 plugins instaláveis; `.rbs` carrega nos dois lados; botão cria/exporta a trilha MIDI completa.
- **Evidência:** plano item 13 da fila; plano `memory/vst-plugin-suite-plano.md`; fundação VST3 branch `vst-plugin-4-canais` HEAD `e04b115`; frente de implementação rodando (agente `853f9b42`, desde 06/12 12:38). Ver R-083/R-088 (specs atualizadas).

### R-080 — "Isso para qualquer um dos instrumentos" — EM ANDAMENTO — 03/12 18:55
- **Ele disse:** "Isso para qualquer um dos instrumentos".
- **Versão canônica:** Objetivo: tudo o que foi pedido para a suíte VST (R-079) vale para qualquer um dos instrumentos (303, 808, 909, sampler e os que entrarem depois), não só para um deles. Escopo: suíte VST. Aceite: cada instrumento separado tem o mesmo comportamento (rack Master, `.rbs`, botão MIDI).
- **Evidência:** plano item 13; especificação 12:32 cobre cada máquina (R-088).

### R-081 — Compatível com .rbm; carregar qualquer .rbm — EM ANDAMENTO — 03/12 18:57–19:06
- **Ele disse:** "E compatível com os rbm" + "Pode carregar qualquer Tbm que eu escolher" + "Qualquer rbm que escolher".
- **Versão canônica:** Objetivo: os plugins serem compatíveis com `.rbm` e carregarem QUALQUER `.rbm` que o dono escolher, sem lista fechada. Escopo: cada plugin separado carrega o seu `.rbm`; se abrir numa máquina sem aquele mod, cai para o Standard com aviso. Aceite: qualquer `.rbm` válido carrega no instrumento escolhido.
- **Evidência:** decisão D8 no plano da suíte (`memory/vst-plugin-suite-plano.md`); motor já carrega qualquer `.rbm` (standalone/plugin atual); carregar `.rbm` por plugin separado = parte do item 13 (frente rodando).

### R-082 — "Adicionar ao roadmap" (T11, suíte de plugins) — CONCLUÍDO — 03/12 19:08
- **Ele disse:** "Adicionar ao roadmap".
- **Versão canônica:** Objetivo: adicionar a suíte de plugins (T11) ao roadmap, incluindo a decisão D8 (carregar qualquer `.rbm`). Escopo: ROADMAP + GitHub. Aceite: T11 no roadmap e commitada.
- **Evidência:** T11 no ROADMAP §5.8/§6 (item 9) e no GitHub.

### R-083 — VST3 com specs 03:52 (máquinas isoladas + rack completo arrastável + botão MIDI) — EM ANDAMENTO — 05/12 03:52
- **Ele disse:** "Após terminar revise o plano de implantação e crie o plugin vst3 com as especificações que pedi, o plugin vst3 deve ter tudo non queb pedi.. Instrumentos máquinas isoladas só bcom o 303 o 808 outra son009 e um ASO com o novo samplere que pedi. E um com o rack completo que eu posso clicar deslocar e arrastar para uma outra faixa midinxom o botão que vai criar o modo commpleonco todas as automações no modo Os plugins separados também vem com o rack de efeitos e todos tem um. Botão para jogar a faixa para a Midi com as suas automações dobrebirrhbe as automações dobracknde efeitos e eu posso carregar um RBS que ele vai carregar só o que tem. Naquela máquina.".
- **Versão canônica:** Objetivo: criar o plugin VST3 com todas as especificações pedidas. Escopo: (a) máquinas isoladas — um plugin só com a 303, outro só com a 808, outro só com a 909, outro com o novo sampler; (b) um plugin com o rack completo, que dá para clicar, deslocar e arrastar para outra faixa MIDI, com o botão que cria o modo completo com todas as automações; (c) os plugins separados também vêm com o rack de efeitos; (d) todos têm um botão para jogar a faixa para o MIDI com as suas automações (do instrumento + do rack de efeitos); (e) carregar um `.rbs` carrega só o que tem naquela máquina. Aceite: 5 plugins com essas capacidades; `.rbs` filtrado por máquina; botão MIDI com automações.
- **Evidência:** plano item 13; plano da suíte atualizado 06/12 (R-088); frente rodando (`853f9b42`). Nota: honestidade técnica registrada no plano — o `.rbs` não tem automação por passo; gravador de automação não existe (Decide D9, ver § Decides).

### R-084 — Como deployar o plugin (ver repo original) — CONCLUÍDO — 05/12 03:53
- **Ele disse:** "Para entender como desligar o plugin, vai no repoboriginal para vc entender xomondeploya onpugin.".
- **Versão canônica:** Objetivo: entender como o plugin é deployado, estudando o repositório original (upstream). Escopo: modelo de deploy do plugin do upstream. Aceite: modelo de deploy documentado e aplicável ao nosso plugin.
- **Evidência:** modelo do upstream documentado: crate `orb-plugin` (cdylib) + nice-plug 0.4.2 + `cargo xtask bundle`, validação pluginval 1.0.4, `release.yml` (6 targets, DRAFT, publicação manual); skill `reborn-deploy`.

### R-085 — Máquinas separadas compatíveis com MIDI + versão Traktor/DJ só após o VST3 — EM ANDAMENTO — 05/12 03:56
- **Ele disse:** "As máquinas separadas devem ser compatíveis com midone eu posso tocar no teclado ou mais oad e criar uma música do zero. E posso mapear os knobs e ele também enxerga os teclados e dispositivos plugados ne liga sozinho nos botões knobs etc Também quero que vc crie uma versão para eu colocar no Traktor e tocar direto no motor do Traktor e outros softwares de DJ. E compatíveis com os knobs e mapear também.. posso carregar um 303 e tocar e mir ao vivo... Essa dos DJs vc só inicia após terminar o vts3".
- **Versão canônica:** Objetivo: (a) máquinas separadas compatíveis com MIDI — tocar por teclado MIDI ou pads e criar uma música do zero; mapear os knobs; o plugin enxerga os teclados/dispositivos plugados e liga sozinho nos botões/knobs; (b) versão DJ para carregar no Traktor e outros softwares de DJ, tocando direto no motor deles, com knobs mapeáveis — carregar uma 303 e tocar/mixar ao vivo. Escopo: (a) parte da suíte VST3; (b) versão DJ SÓ começa após o VST3 terminar. Aceite: (a) tocar e mapear via MIDI nos plugins; (b) 303 carregada no Traktor tocando ao vivo (depois do VST3).
- **Evidência:** (a) parte do item 13 (frente rodando); (b) DJ = último item da fila, nada construído; caminho estratégico: C ABI `orb-ffi` (skottieb).

### R-086 — Buscar projetos tipo Reaper no GH (DAWs) — CONCLUÍDO — 05/12 01:00
- **Ele disse:** "Eu quero que você busque no GitHub projetos de digital audio workstation pra pra ver como é como que eles realmente funcionam. Busque projetos similares a ao Reaper, que fazem a mesma coisa, ou muito parecido, pra pra gente não ter erro na hora de na hora de deployar o nosso projeto, pra ele ficar cem por cento funcional..".
- **Versão canônica:** Objetivo: buscar no GitHub projetos de DAW (similares ao Reaper) para entender como funcionam de verdade, e não errar no deploy do nosso projeto. Escopo: pesquisa, não implementação. Aceite: relatório com o que aprender com as DAWs e o que aplicar no nosso deploy.
- **Evidência:** relatório em `~/workspace/research_notes/daw-github-reaper-similares-20261205-0400/report.md` (só inspiração, por ordem dele 01:08; a página feita a partir dele foi CANCELADA — não reconstruir).

### R-087 — "Não é pra montar página, é pra pegar inspiração... quatro canais independentes" — EM ANDAMENTO — 05/12 01:08
- **Ele disse:** "Não é pra montar página, é pra pegar inspiração, ver como que funciona, e, se precisar, eh fazer funcionar. E converter o nosso o nosso Rebird em, em plugin VST, ele já tem uma versão VST mas eu quero uma versão melhor, mais funcional, com as com as coisas que eu pedi ontem pra você, pra ser VST. com com com, canais separados quando abrir ele abre quatro canais independentes com os efeitos em cada um dos canais.".
- **Versão canônica:** Objetivo: NÃO montar página — só pegar inspiração nas DAWs, ver como funcionam e, se precisar, fazer funcionar; converter o nosso ReBirth num plugin VST melhor e mais funcional (já existe uma versão VST, mas fraca), com o que foi pedido no dia anterior; ao abrir, 4 canais independentes, com os efeitos em cada canal. Escopo: plugin VST com 4 canais independentes + efeitos por canal. Aceite: plugin VST abre com 4 canais independentes, cada um com seus efeitos.
- **Evidência:** fundação VST3 branch `vst-plugin-4-canais` HEAD `e04b115` (4 canais); item 13 (frente rodando).

### R-088 — Modularização do VST3 12:32 (pergunta qual 303, segundo plugin, botão MIDI) — EM ANDAMENTO — 06/12 12:32
- **Ele disse:** "Cada máquina 303 separados por máquina e com os racks de efeitos interligados, ou seja, se eu carregar um RBS ele vai carregará música no 303, no caso do 303 as RBS tem dois 303 então ao abrir um RBS ele deve perguntar em qual 303 vou carregar o RBS. Aí eu abro um segundo e carrego de novo o mesmo RBS e escolho o segundo 303. Abri um 808 e carrego o 808 e o mesmo com 909. Precisamos que haja um botão para converter a música em trilha Midi. Ou seja uma faixa completa com suas automações completas em Midi." + "Tá correto" (12:35, confirmando a interpretação) + "Se ainda não começou a trabalhar no Midi e já terminou, vamos prosseguir. Adicionar ao plano, buscar as referências Vst e Midi e prosseguir.." (12:34).
- **Versão canônica:** Objetivo: especificar a modularização da suíte VST3. Escopo: (a) cada máquina no seu plugin (um tipo de plugin 303 instanciado duas vezes, não dois bundles), cada um com seu rack de efeitos dedicado interligado (o mesmo rack no plugin separado e no rack completo, lido do mesmo `.rbse`); (b) ao abrir um `.rbs` num plugin 303, PERGUNTAR em qual 303 carregar (o `.rbs` tem dois 303s); abrir um segundo plugin 303 e carregar o mesmo `.rbs` de novo → o segundo 303; o mesmo para 808 e 909; (c) botão "Converter para MIDI" — converte a música numa faixa MIDI completa, com todas as automações. Aceite: pergunta qual 303 ao abrir `.rbs`; segundo plugin + mesmo `.rbs` = segundo 303; botão gera a faixa MIDI completa.
- **Evidência:** interpretação confirmada por ele ("Tá correto", 12:35); registrado em `~/MEMORY.md` e no plano item 13 (06/12 12:34); plano da suíte atualizado com D7 (perguntar SEMPRE quando a música tem 2+ instâncias do tipo; sem duas, carrega direto); frente de implementação rodando (`853f9b42`). Nota: D9/D10 em aberto (ver § Decides).

### R-089 — Skills de VST3 e modularização do VST3 — CONCLUÍDO — 06/12 12:32
- **Ele disse:** "E as skills de upgrades com as novas funções que pedi? Preciso também das skills de VST3 e a nodularizacao do VST3 conforme eu pedi.".
- **Versão canônica:** Objetivo: criar as skills de upgrades com as funções novas pedidas, incluindo as skills de VST3 e da modularização do VST3 conforme a spec de 12:32. Escopo: skills em português, só fatos verificados; registrar no master. Aceite: skills criadas, registradas e commitadas no repo de dev-skills.
- **Evidência:** skill `reborn-vst3-suite` criada; plano da suíte atualizado; commit `e6b6815` no repo `esaaraujo-lab/reborn-dev-skills`; master com 33 skills.

### R-090 — Upstream PR #8 (vst instruments) — CONCLUÍDO — 04/12 11:21
- **Ele disse:** "vst instruments https://github.com/pingw33n/OpenRB-338/pull/8/changes/31f4aa3366fd4a70d1c123fcf390e221ea022e1f".
- **Versão canônica:** Objetivo: decidir o que fazer com o PR #8 do upstream ("vst instruments"). Escopo: portar o instrumento VST3 do PR ou só comparar com o nosso. Aceite: decisão registrada (portar ou comparar) e executada.
- **Evidência:** DECIDIDO em 06/12 13:27 — "Só comparar, não portar". PR verificado aberto (97 arquivos, +26.842/−58, atualizado 12/11): crate novo `orb-vst`, nih-plug vendado, clock/MIDI do host, painel como UI, parâmetros automatizáveis, música salva no projeto da DAW; sem MIDI preciso por sample e sem testes. Comparação com o nosso `orb-plugin`/suíte em andamento (frente lançada 13:27, nota em `memory/vst-pr8-comparacao.md`, branch `docs/pr8-comparacao`); nada do PR será portado.

## 7 — Standalone, instaladores e mobile

### R-091 — "Deploy agora os apps standalone" — EM ANDAMENTO — 06/12 11:50
- **Ele disse:** "Deploy agora os apps standalone".
- **Versão canônica:** Objetivo: deployar os apps standalone (desktop) agora. Escopo: Windows, macOS (Intel + ARM) e Linux, via `standalone.yml` (rolling release) e depois release. Aceite: builds dos 3 sistemas publicadas e atuais.
- **Evidência:** Mac publica (rolling release com macOS 2026.1206.1437); Linux passou a buildar na branch de correção; **Windows segue vermelho após 5 tentativas** (runs 47663801923, 47664463145, 47666060596, 47667246389 — OOM do rustc/LLVM compilando `orb-engine`, invariante a jobs/codegen-units/opt-level; tentativa 5, cross-build via cargo-xwin em runner Linux, run 47669007875, morreu com SIGTERM exit 143 ~35 s após começar o `orb-engine` — NÃO é o ambiente Windows, é o motor que estoura a memória no codegen do LLVM). Branch `standalone-windows-oom-fix` HEAD `03957eb`. **Decisão do dono 06/12 13:03: mergear o PARCIAL (Linux + Mac) agora** — preparo pronto 13:06 (rebase HEAD `fc256c9`, gates OK, QC APROVADO; merge em espera pelo item 8, revisor pendente); Windows continua vermelho até o fix do motor. **Ordem nova 13:06: analisar os Actions dos OUTROS repos (upstream/ORB/F38/Acid etc.) para deployar Windows/Linux/macOS, apagar as Actions com falha e iterar até entregar os executáveis** — frente lançada 13:06 sobre o mesmo branch. `.zip` Windows no rolling release segue velho (2026.1205.0427).

### R-092 — "Corrigir e deployar os zip os instaladores" — EM ANDAMENTO — 06/12 12:11
- **Ele disse:** "Corrigir e deployar os zip os instaladores,".
- **Versão canônica:** Objetivo: corrigir o build Windows e deployar os zips e os instaladores. Escopo: 6 pacotes + `.dmg` + `.pkg` + instaladores NSIS + AppImages, via `release.yml` (tag `v<AAAA.MMDD.HHMM>`), release sempre DRAFT (publicação manual dele); o conserto do OOM do Windows vale também para o `release.yml`; Linux (x86_64/aarch64) entra no release contínuo para a aba Linux ter downloads; o plugin dentro continua o atual (a suíte de 5 vem depois). Aceite: release DRAFT publicada com todos os instaladores; `.zip` Windows atual na página; aba Linux com downloads.
- **Evidência:** depende de R-091 (Windows vermelho); nada despachado (`release.yml` não rodado, nenhuma tag, nada publicado). Quando o fix ficar verde: criar tag → DRAFT → ele publica.

### R-093 — Versão Android mobile — CONCLUÍDO — 03/12 18:31
- **Ele disse:** "Quero uma versão para android mobile.".
- **Versão canônica:** Objetivo: ter uma versão do Reborn para celular Android. Escopo: APK instalável. Aceite: APK instalado no celular dele e funcionando.
- **Evidência:** APK híbrido (WebView) v1.0.2; o dono confirmou "O APK funcionou" em 04/12 17:49.

### R-094 — APK misto instalável — CONCLUÍDO — 04/12 08:37
- **Ele disse:** "Quero uma versão mista num APK instalavel".
- **Versão canônica:** Objetivo: uma versão mista (híbrida) num APK instalável. Escopo: APK híbrido — casca nativa + app web. Aceite: APK instalável funcionando.
- **Evidência:** APK híbrido v1.0.2 (`android/build-apk.sh`, sem Gradle); funcionou (04/12 17:49); rebuildado e verificado 06/12 (255.457 bytes, `apksigner verify` OK) — NÃO publicado.

### R-095 — "Ade o apk pra eu testar" — CONCLUÍDO — 04/12 12:02
- **Ele disse:** "Ade o apk pra eu testar".
- **Versão canônica:** Objetivo: receber o APK para testar no celular. Escopo: APK online. Aceite: APK entregue e instalado por ele.
- **Evidência:** APK entregue; "O APK funcionou" (04/12 17:49).

### R-097 — Embutir o motor no APK + lançar no site (só GH) as duas versões — EM ANDAMENTO — 04/12 17:59–18:00
- **Ele disse:** "Embute o motor no APK" + "E lança no site só gh as duas versões".
- **Versão canônica:** Objetivo: embutir o motor no APK (versão offline) e lançar no site (só no GitHub, sem Play Store) as duas versões — online e offline. Escopo: APK offline (motor embutido, carrega de `file:///android_asset/`, congelado na build) + APK online; publicação no GitHub. Aceite: as duas versões no site/GitHub; offline funciona sem internet.
- **Evidência:** APK online v1.0.2 pronto e verificado (não publicado); APK offline: branch `android-offline-apk` PAUSADA (`e20d5fd`, landing page pronta) — falta merge + `scripts/build-web.sh` + build offline + teste sem internet + release com os 2 APKs + seção de downloads no Pages.

### R-098 — "Não consegui instalar / nem abre / fecha rapidamente" — CONCLUÍDO — 04/12 10:56–10:58
- **Ele disse:** "Não consegui instalar" + "instalei, mas ele nem abre" + "abre mas fecha rapidamente sem carregar nada".
- **Versão canônica:** Objetivo: instalar e abrir o APK. Escopo: APK no celular dele. Aceite: APK instala, abre e carrega.
- **Evidência:** causa encontrada (NPE — `hideSystemBars()` antes de `setContentView`); corrigido; v1.0.2 funciona (confirmado 04/12 17:49).

### R-099 — Modo rádio no standalone — PENDENTE — 03/12 19:28
- **Ele disse:** "E os instrumentos, agora não tá ocupado toda vertical. Já ajusta isso na web. E a versão standalone deve ter a modo rádio".
- **Versão canônica:** Objetivo: a versão standalone ter o modo rádio. Escopo: standalone. Aceite: standalone com modo rádio funcionando (ver R-100/R-101).
- **Evidência:** branch `web-radio-fix` HEAD `392fef0` — QC REPROVADO-incompleto (testes escritos, NÃO rodados); plano: "Depois da fila — rebase + re-gates + re-revisão".

### R-100 — Rádio aleatório embutido com os mods — PENDENTE — 03/12 19:29
- **Ele disse:** "Embutido com os mods e modo rádio aleatório".
- **Versão canônica:** Objetivo: modo rádio aleatório embutido (no standalone), com os mods. Escopo: tocar músicas aleatórias com os mods, uma atrás da outra sem parar, como uma rádio; botões ligar/desligar/pular. Aceite: rádio toca músicas aleatórias com mods, sem repetição imediata, com controles.
- **Evidência:** branch `web-radio-fix` HEAD `392fef0` (fix: contador de loops no engine; style picker; catálogo `tools/rbs-catalog-by-style.json`, 6.496 músicas, 4.594 rádio-ok); QC REPROVADO-incompleto — falta verificação em VM quieta.

### R-101 — Rádio não toca a próxima; filtrar só techno; usuário escolhe o estilo — PENDENTE — 04/12 13:13
- **Ele disse:** "Prosseguir e descobri um erro. O modo rádio não está tocando a próxima música. Além disso quero que o modo rádio da minha build web filtre só as faixas de techno e suas vertentes. Ou melhor. O modo rádio, o user deve ter a opção de escolher qual estilo quer reproduzir".
- **Versão canônica:** Objetivo: corrigir o rádio (não toca a próxima música) e dar ao usuário a escolha do estilo. Escopo: build web; o usuário escolhe qual estilo reproduzir (o filtro padrão sugerido: só techno e suas vertentes). Aceite: rádio avança para a próxima música sozinho; usuário escolhe o estilo.
- **Evidência:** causa diagnosticada (loop-wrap detectado só pela posição do frame; fix = contador de loops no engine) na branch `web-radio-fix`; Decide aberto: rádio offline (índice buscado ao vivo em `.../web/index.json`).

### R-102 — Catalogar .RBS por estilo — CONCLUÍDO — 04/12 13:15
- **Ele disse:** "Vc deve commitar no gh a pasta de RBS e separar por estilo se for possível vc ler os RBS e catalogar. Vc cria um python para ler info do RBS e tentar catalogar corretamente por estilo".
- **Versão canônica:** Objetivo: commitar no GitHub a pasta de `.rbs` separada por estilo; criar um Python que lê as informações do `.rbs` e cataloga corretamente por estilo. Escopo: todos os `.rbs` da coleção. Aceite: catálogo por estilo commitado no GitHub.
- **Evidência:** `tools/rbs-catalog-by-style.json` (6.496 músicas, 4.594 rádio-ok); usado pelo modo rádio.

### R-103 — Expansão standalone: MIDI, instaladores, APK, skills mobile, Actions — EM ANDAMENTO — 06/12 12:18
- **Ele disse:** "Vamos analisar as skills e documentação, para expansão dos apps standalone, adicionar as funções Midi no standalone, instalador de desktop Mac Linux e windows e APK. Já tem um respositorio para APK windows e um opa, vamos transformar os respositorio de mobile APK e ipa e desenvolver a skills mobile e deployar tbm esses... Vai no repo principal e cria a skin do Github actions para usarmos no nosso projeto para deploy, talvez você esteja usando tentativa e erro. Commitar no gh as nossas skills de desenvolvimento. Leia nossa conversa desde o início para você pegar todos os repsoitorio e links que envie aqui... E pegar e transformar o repositório em skill" + "Como está as skills dos repositórios?" (11:52) + "Skill master e com a master as skills ramificadas" (12:20).
- **Versão canônica:** Objetivo: analisar skills e documentação para expandir os apps standalone (adicionar MIDI no standalone, instaladores desktop Mac/Linux/Windows e APK), transformar os repositórios mobile (APK e IPA) em skills, criar a skill de GitHub Actions para deploy, e commitar as skills de desenvolvimento no GitHub — lendo a conversa desde o início para pegar todos os repositórios e links enviados e transformar cada repositório em skill. Escopo: repos mobile (APK: `Kyoaikun/openrb-338-android`; IPA: `tocolo/iOpenRB-338`); skill de Actions; master com as skills ramificadas. Aceite: skills mobile + Actions criadas e commitadas; master ramificado; APK/IPA avaliados.
- **Evidência:** coordenador concluído 06/12 12:25 (skills `reborn-github-actions`, `reborn-mobile-android`, `reborn-mobile-ios`; master com 29 skills na época; commit `56c4215`); varredura completa entregue 12:56 (R-075). Falta: deploy dos mobile (IPA: gap total — repo 404, sem pipeline, sem código — decisão dele); APK offline (R-097); Windows (R-091).

## 8 — Web e deploy

### R-104 — Deploy no GH; site com nossas atualizações, não do original — CONCLUÍDO — 03/12 16:59 / 17:27
- **Ele disse:** "deploy no gh" + "O depkoy do site deve ter as nossas atualização e não a do original" + "Hj o Pages tá com o original" + "Askin mostra a versão original não?".
- **Versão canônica:** Objetivo: o deploy no GitHub Pages publicar as NOSSAS atualizações, não as do original (upstream). Escopo: site e downloads do nosso fork (`esaaraujo-lab/OpenRB-338`, depois `Reborn-338`); as coleções de músicas/mods vêm do upstream só como dados. Aceite: site construído com o nosso código; downloads da nossa release.
- **Evidência:** deploys Pages com o nosso fork desde 03/12; main atual `90d7d66`; site `https://esaaraujo-lab.github.io/Reborn-338/` no ar.

### R-105 — "Monta a interface com o que já tá pronto pra eu ver" — CONCLUÍDO — 03/12 19:12
- **Ele disse:** "Monta a interface com o que já tá pronto pra eu ver".
- **Versão canônica:** Objetivo: montar (deployar) a interface com o que já está pronto, para ele ver. Escopo: o que estiver pronto no momento (faixa de efeitos no topo + rename, na época). Aceite: site no ar com o que está pronto.
- **Evidência:** deploy feito na época (run 47214876600, site 200); regra repetida em cada item depois (R-109).

### R-106 — "Não mudou nada na página / Não consegui ver" — CONCLUÍDO — 03/12 19:16–19:23
- **Ele disse:** "Não mudou nada na página" + "Não consegui ver" + "Suba tá usando o padrão do rebirth e não esse novo padrão" + "Ainda".
- **Versão canônica:** Objetivo: entender por que a página não mostrava as mudanças. Escopo: cache do navegador (segura a versão velha ~10 min) + o que de fato tinha entrado (só a faixa no topo e as placas do sampler; cores e painéis novos ainda em andamento). Aceite: fechar a aba e abrir de novo mostra a versão nova; explicação do que entrou e do que falta.
- **Evidência:** explicado e verificado na época (cache); deploys seguintes com as cores/painéis novos.

### R-107 — "Com a nova interface não vai ter esses espaços né?" — CONCLUÍDO — 03/12 19:25
- **Ele disse:** "[imagem do site] https://esaaraujo-lab.github.io/OpenRB-338/web/?skin=modern Com a nova interface não vai ter esses espaços né?".
- **Versão canônica:** Objetivo: confirmar que a nova interface não terá os espaços vazios acima/abaixo do painel no celular. Escopo: app web no celular em pé. Aceite: sem espaços vazios — painel ajustado à tela.
- **Evidência:** respondido na época (o que tira os espaços é o ajuste à largura da tela); implementado: fit-to-width + `e5f33ae` (escala uniforme); ao vivo OK 11:47.

### R-108 — Preencher a tela do celular; web mobile auto-ajustar — CONCLUÍDO — 03/12 19:27 / 20:10
- **Ele disse:** "Ajusta pra preencher a tela do celular" + "A versão web em móbiles deve se auto ajustar a tela. Corrige isso já lança um agente para fazer isso e avisa aos outros dessa alteração".
- **Versão canônica:** Objetivo: a versão web no celular se auto-ajustar à tela (preencher a tela). Escopo: lançar um agente dedicado para o auto-ajuste e avisar os outros agentes da alteração (o fit saiu da fila do agente da skin). Aceite: no celular, o app escala para a largura da tela, sem distorcer e sem cortar os controles.
- **Evidência:** agente dedicado lançado; fit-to-width implementado; `e5f33ae` (escala uniforme); ao vivo OK.

### R-109 — Cada instrumento finalizado, deploy na web para testes — CONCLUÍDO — 03/12 19:50
- **Ele disse:** "Cada novo instrumento finalizado, viver nas deploya na versão web para testes. Se os 303 já estiverem nas vertical, já depkoy o site aí vivo".
- **Versão canônica:** Objetivo: regra permanente — cada instrumento finalizado vai para o ar na web para testes (se os 303 já estiverem na vertical, deployar o site com eles). Escopo: todo instrumento finalizado. Aceite: deploy na web a cada instrumento finalizado.
- **Evidência:** regra seguida em todos os itens (deploy por item no plano sequencial, com verificação ao vivo).

### R-110 — Deploy do que tá pronto + multi-agentes por módulo — CONCLUÍDO — 03/12 19:32
- **Ele disse:** "Deploy o que já tá pronto para eu ver. Lance multi agentes cada um para trabalhar num modulo".
- **Versão canônica:** Objetivo: deployar o que já está pronto para ele ver; e lançar vários agentes, um para cada módulo. Escopo: módulos (skin, flags, web, standalone+rádio, rack, host VST3, suíte). Aceite: deploy no ar + agentes por módulo trabalhando em paralelo, com integração um por vez.
- **Evidência:** deploy feito na época (run 47218529247); coordenador multi-agente lançado; modelo seguido até hoje (frentes por item + fila única de integração).

### R-111 — Agente dedicado por instrumento? / Divide em duas frentes — CONCLUÍDO — 03/12 20:49
- **Ele disse:** "Da pra agilizar isso adicionando um agente dedicado para cada instrumento?" + "Divide em duas frentes".
- **Versão canônica:** Objetivo: agilizar o preenchimento vertical, avaliando um agente por instrumento. Escopo: a resposta é não — o preenchimento é um mecanismo só, compartilhado; dividir em duas frentes: (A) escala da página web; (B) layout dos painéis para preencher a vertical. Aceite: duas frentes em paralelo, sem se atropelar.
- **Evidência:** dividido em duas frentes na época (frente A escala web, frente B layout vertical).

### R-112 — "Atualizar página do gh Pages com a nossa interface" — CONCLUÍDO — 06/12 11:51
- **Ele disse:** "Atualizar página do gh Pages com a nossa interface".
- **Versão canônica:** Objetivo: atualizar a landing page do GitHub Pages com a nossa interface (não a do upstream). Escopo: hero com o rack atual (render da arte real, sem mockup antigo, sem IA) + textos atualizados (kit 11 lanes, MIDI, tela cheia, MIX). Aceite: página no ar com o hero do rack atual e os textos novos; links Open/Downloads funcionando.
- **Evidência:** merge `90d7d66` (06/12 12:04); deploy Pages run 47664719325 SUCCESS; ao vivo OK 12:09 (hero = rack atual; Features com os 3 itens novos). Achados: `.zip` Windows velho (R-091); aba Linux sem download (Decide D12).

### R-113 — "Já deploy o webapp com o que já tá pronto e me mostra" — CONCLUÍDO — 05/12 16:15
- **Ele disse:** "Já deploy o webapp com o que já tá pronto e me mostra".
- **Versão canônica:** Objetivo: deployar o webapp com o que já está pronto e mostrar a ele. Escopo: estado atual do main. Aceite: site no ar com o conteúdo atual, mostrado a ele.
- **Evidência:** deploy feito na época (run 47558542917, mesmo conteúdo do main — nada novo mergeado).

### R-114 — "Commita no main e deploy" — CONCLUÍDO — 05/12 19:58
- **Ele disse:** "Commita no main e deploy".
- **Versão canônica:** Objetivo: commitar no `main` e deployar. Escopo: o que estiver pronto. Aceite: commit no main + deploy no ar.
- **Evidência:** executado na época (ordem de rotina, seguida em cada item do plano sequencial).

### R-115 — CLAP não suportado — "O que significa isso?" — CONCLUÍDO — 03/12 21:27
- **Ele disse:** "The CLAP plugin is no longer supported. The Windows installer and the macOS plugin .pkg delete the old OpenRB-338.clap when you upgrade. With the .dmg or on Linux, delete it by hand: /Library/Audio/Plug-Ins/CLAP (macOS), ~/.clap or /usr/lib/clap (Linux). A project saved with the CLAP plugin needs the VST3 loaded in its place. O que significa isso?" + "O que significa?" (21:31).
- **Versão canônica:** Objetivo: entender o aviso do upstream sobre o fim do suporte ao plugin CLAP. Escopo: explicação — o instalador Windows e o `.pkg` macOS apagam o `OpenRB-338.clap` antigo ao atualizar; no `.dmg`/Linux apaga-se à mão; projeto salvo com CLAP precisa carregar o VST3 no lugar. Aceite: explicação dada; CLAP descartado no nosso projeto (só VST3).
- **Evidência:** explicado na época; CLAP fora do escopo (decisão de 22/11, registrada no plano).

### R-116 — "Abri agora a versão web e ainda não tá com os módulos verticais..." — CONCLUÍDO — 03/12 22:28
- **Ele disse:** "Abri agora a versão web e ainda não tá com os módulos verticais preenchendo a tela inteira".
- **Versão canônica:** Objetivo: os módulos verticais preencherem a tela inteira na versão web. Escopo: app web. Aceite: módulos preenchendo a tela inteira, sem faixas vazias.
- **Evidência:** implementado via fills + `e5f33ae`; ao vivo OK 11:47 (tela cheia sem deformar).

### R-117 — "Pq tem tantas versões? ... monta ele de verdade... Qual é o site?" — CONCLUÍDO — 03/12 18:37
- **Ele disse:** "[imagem] Pq tem tantas versões? Agora que terminou de criar o layout, monta ele de verdade e como ele vai ficar. Qualné o site da versão web para eu ver como está?".
- **Versão canônica:** Objetivo: entender por que há tantas versões; montar o layout de verdade (não mockup), como ele vai ficar; e saber o endereço do site da versão web. Escopo: layout real + endereço do site. Aceite: layout real montado; endereço informado.
- **Evidência:** explicado na época (versões = builds); layout real implementado depois (clones ORB); site `https://esaaraujo-lab.github.io/Reborn-338/web/`.

### R-118 — "Hj o Pages tá com o original / A skin mostra a versão original não?" — CONCLUÍDO — 03/12 17:27–17:28
- **Ele disse:** "Hj o Pages tá com o original" + "Askin mostra a versão original não?".
- **Versão canônica:** Objetivo: confirmar se o Pages está mostrando a versão original (upstream) em vez da nossa. Escopo: site no ar. Aceite: site com o nosso código (as coleções de músicas/mods vêm do upstream só como dados).
- **Evidência:** verificado na época — downloads/links nossos; a página parecia igual porque nossas mudanças ainda não mexiam na página; deploys seguintes passaram a usar nosso código (R-104).

### R-119 — "Já deploy após corrigir" — CONCLUÍDO — 03/12 20:11
- **Ele disse:** "Já deploy após corrigir".
- **Versão canônica:** Objetivo: regra — assim que o ajuste entrar, deployar o site, sem esperar. Escopo: todo ajuste. Aceite: deploy imediato após cada correção.
- **Evidência:** regra seguida em todos os itens do plano sequencial.

## 9 — Reborn AI

### R-120 — Motor de IA para geração de patterns (API Python, APIs free sem login) — EM ANDAMENTO — 04/12 11:34
- **Ele disse:** "o que voce acha de incluirmos um motor de ia para geração de paterns. para o partenr editor. usando api python, nos ja remos um modelo que usa o python para gerar imagens, como poderiamos incluir um gerador de patern usando o modelo do python via apis free sem precisar fazer logins nem criar apis. Analisar e desenhar um plano de ação para implementar isso na versão stadalone, web e vst. sem esquecerrelembre como é o vst que pedi, leia o roadmap e crie a skill para cada tarefa e o que pedi..".
- **Versão canônica:** Objetivo: incluir um motor de IA para geração de patterns no editor de patterns, usando API Python (o projeto já tem um modelo Python que gera imagens) e APIs free, sem precisar de logins nem criar APIs. Escopo: analisar e desenhar um plano de ação para standalone, web e VST (lembrando como é o VST pedido); ler o roadmap e criar uma skill para cada tarefa pedida. Aceite: plano de ação + skills por tarefa; motor de IA gerando patterns.
- **Evidência:** 16 skills `ia-*` criadas (hub `ia-master`); arquitetura offline-first; motor Fase 1 PAUSADO (branch `ai-engine`, commit `9d12d47`); VST NÃO precisa de IA (R-121).

### R-121 — "O vst nem precisa de ia" — CONCLUÍDO — 04/12 11:39
- **Ele disse:** "o vst nem precisa de ia".
- **Versão canônica:** Objetivo: registrar que o VST NÃO precisa de IA. Escopo: suíte VST3 fora do escopo da Reborn AI; o fluxo do VST é carregar a faixa completa e exportar o MIDI para a track da DAW com um clique. Aceite: decisão registrada e respeitada (nada de IA no VST).
- **Evidência:** decisão registrada em `~/MEMORY.md` e no plano da suíte; fluxo VST = load da track completa → export MIDI (item 13).

### R-122 — Meggy no repo gdi_server → criar a Reborn AI — CONCLUÍDO — 04/12 11:39
- **Ele disse:** "https://github.com/esaaraujo-lab/gdi_server ve se nesse repo ta a Meggy ai vamos criar a Reborn AI".
- **Versão canônica:** Objetivo: verificar se a Meggy está no repo `esaaraujo-lab/gdi_server` e, a partir dela, criar a Reborn AI. Escopo: repo indicado como referência. Aceite: referência verificada; Reborn AI criada (skills + arquitetura).
- **Evidência:** Meggy localizada no `gdi_server` (referência da Reborn AI); skills `ia-*` criadas; repo `esaaraujo-lab/reborn-ai-skills`.

### R-123 — Patterns do 303, música completa; exportar com um clique para MIDI — EM ANDAMENTO — 04/12 11:41
- **Ele disse:** "para criar os paterns do 303. criar uma musica completa com as alternacoes dos paterns etc. da pra fazer isso? E quando eu vcarregar a faixa completa no vst eu exporto o que eu quiser com um clique e vai para o midi faixa e toca.".
- **Versão canônica:** Objetivo: a IA criar os patterns da 303 e uma música COMPLETA (com as alternâncias dos patterns etc.); e, ao carregar a faixa completa no VST, exportar o que quiser com um clique para a faixa MIDI, que toca. Escopo: geração de música completa (não só um pattern); export MIDI com um clique no VST. Aceite: música completa gerada (303 + arranjo); no VST, um clique exporta para a faixa MIDI.
- **Evidência:** motor `ia-patterns` (música completa, offline-first); export MIDI = parte do item 13 (botão "Converter para MIDI", R-088); motor Fase 1 pausado (`9d12d47`).

### R-124 — APIs free + MCPs + skills de estilos + manual ReBirth + TB-303 Roland — CONCLUÍDO — 04/12 11:43
- **Ele disse:** "seria interessante ter a opção de o usuario incluir as apis free do open api ter mcps integradas skills de estilos musicais, skills dos 303 completo com notaçoes musicais etc tudo embutido skills de todos os tipos de musica eletronica para linhas de baixo bass drum etc e uma skill completa baseada no manual de instruçoes do rebirth rb338 original de como ele funciona, tambem skill da tb303 o software ofocial da roland".
- **Versão canônica:** Objetivo: embutir na IA — opção de o usuário incluir APIs free; MCPs integradas; skills de estilos musicais; skill completa da 303 com notações musicais; skills de todos os tipos de música eletrônica (linhas de baixo, bass drum etc.); skill completa baseada no manual de instruções do ReBirth RB-338 original; skill da TB-303 oficial da Roland. Escopo: skills da Reborn AI. Aceite: skills criadas e ligadas ao hub.
- **Evidência:** skills criadas: `ia-apis-opcionais`, `ia-mcps`, `ia-estilos`, `ia-303-completa`, `ia-manual-rebirth`, `ia-tb303-roland`; repo `esaaraujo-lab/reborn-ai-skills`.

### R-125 — Skills no GH via jsDelivr, motor silencioso Python, .exe, MP3→MIDI, remix — EM ANDAMENTO — 04/12 11:47
- **Ele disse:** "a skill pode estar hospedadas diretono gh a ia embarcada no Reborn busca online as skills hospedadas por jsdelivery no gh e vai carregando a medida que precisar. deve ter um motor de ia rodando silenciosamente para criar buscar as skills usando o software python, pdoemos usar e criar o executavel igual o motor de audio, mas um motor de ia completo num .exe para o reborn carregar e abrir o motor de ia de criação de prompts com base no estilo bpm artistas daquele estilo, converter mp3 em mdi e aplicar e remixar musicas de outros artistas e fazer musicas inspiradas".
- **Versão canônica:** Objetivo: skills hospedadas direto no GitHub; a IA embarcada no Reborn busca online as skills via jsDelivr e vai carregando conforme precisar; motor de IA rodando silenciosamente (Python), como um `.exe` completo (igual ao motor de áudio), que o Reborn carrega; o motor cria prompts com base em estilo/BPM/artistas daquele estilo, converte MP3 em MIDI e aplica, remixa músicas de outros artistas e faz músicas inspiradas. Escopo: hospedagem + motor + prompts + MP3→MIDI + remix. Aceite: skills carregadas sob demanda via jsDelivr; motor `.exe` gerando por estilo/BPM/artista; MP3→MIDI e remix funcionando.
- **Evidência:** arquitetura documentada (`ia-arquitetura`); skills no GitHub via jsDelivr; MP3→MIDI em `ia-mp3-midi`. Motor Fase 1 PAUSADO (`ai-engine`, `9d12d47`) — falta o `.exe` + tela.

### R-126 — Master de skills de música no GH, sub-skills por slug, synths para qualquer timbre — CONCLUÍDO — 04/12 11:51
- **Ele disse:** "Criar um arquivo master com skills de musica e adiciona no github, a master estara ligada as sub skills que se ligarão por slug ao banco de conhecimento por estilo artista instrumento, aos equipamentos do reborn rebirth ao banco de conhecimento dos manuais dos equipamento e software, samples etc Um mega skill com suas sub skill ligadas diretamente e tambem por slug podendo criar qualquer timbre novo. Tem que ter tambem varias skills de synths para podermos reproduzir fielmente via ia qualquer timbre de qualquer teclado syntetizador no tb303, usando e controlando os efeitos knobs etc".
- **Versão canônica:** Objetivo: criar um arquivo master com as skills de música no GitHub, ligado às sub-skills por slug ao banco de conhecimento (por estilo, artista, instrumento; equipamentos Reborn/ReBirth; manuais; software; samples) — uma mega skill com sub-skills ligadas diretamente e por slug, podendo criar qualquer timbre novo; mais várias skills de synths para reproduzir fielmente via IA qualquer timbre de qualquer teclado sintetizador na TB-303, controlando efeitos e knobs. Escopo: master + sub-skills + banco de conhecimento + skills de synths. Aceite: master no GitHub; timbre novo criável a partir das sub-skills; synths reproduzíveis na 303.
- **Evidência:** `ia-master` (hub/roteador) + `index.json` com 42 slugs; 16 skills `ia-*` (incl. `ia-synth-303`, `ia-synth-analog-mono`, `ia-synth-analog-poly`, `ia-synth-digital`); repo `esaaraujo-lab/reborn-ai-skills` commit `9e76e2c`.

### R-127 — Criar o motor da IA + tela (Fase 1: 303; Fase 2: 808/909) — EM ANDAMENTO — 04/12 11:59
- **Ele disse:** "lance um agente para criar o motor da ia e uma tela para abrir a ia no equepamento que eu quizer e ele vai criar a faixa completa. veja qual a abordagem voce vai usar e certificar que tudo ira funcionar. COntinue rodando o plano principal e adicione um agente só para o motor de ia para cria-lo e testar aqui no sandbox na versão web daqui do sandbox se ele existir. e conectar ele a todos os controles das 303 e controle dos paterns e botoes efeitos volumes etc conseguindo testar e criar uma faixa completa na 303, vamos partir para a segunda fase que é as 808 e 909 para ele criar uma faixa completa das baterias uma por uma, e testar se a faixa ta coerente. funcionando, aplica nos programas junto com as demais melhorias dos outros projetos. criar um mockup da tela de ia e como ela deve se comportar, sem divagar gere o mockup dela do editor de patern para a ia e a faixa midi para ele conectada aos patern pode gerar o mockup com base no que vc ja sabe sobre musica eletrinica e daws de musica e aplicar o mockup dele no projeto do reborn e do reborn Ia" + "Sem atropelar ou atrapalhar as outras fases do desenvolvimento" (12:01).
- **Versão canônica:** Objetivo: criar o motor da IA + uma tela para abrir a IA no equipamento que ele quiser, que cria a faixa completa — sem atropelar as outras fases (plano principal continua; um agente só para o motor). Escopo: (a) Fase 1: motor + tela; conectar a todos os controles da 303 (patterns, botões, efeitos, volumes); testar no sandbox (versão web, se existir) criando uma faixa completa na 303; mockup da tela de IA (editor de pattern + faixa MIDI conectada aos patterns); (b) Fase 2: 808 e 909 — faixa completa das baterias, uma por uma, testando coerência; depois aplicar nos programas com as demais melhorias. Aceite: Fase 1 — faixa completa de 303 criada e testada no sandbox; Fase 2 — faixa completa de baterias coerente.
- **Evidência:** agente lançado; Fase 1 PAUSADA (branch `ai-engine`, commit `9d12d47`; mockup em `site/img/ai-screen-mockup.jpg` na branch); Fase 2 registrada no `state.md`, NÃO construída.

## 10 — Docs, skills e processo

### R-128 — Reorganizar o plano para maior efetividade — CONCLUÍDO — 03/12 19:47
- **Ele disse:** "Reorganizar o plano para maior efetividade".
- **Versão canônica:** Objetivo: reorganizar o plano para maior efetividade. Escopo: reordenar por dependências, vitórias visíveis primeiro, trilhas independentes em paralelo; commitar o roadmap novo. Aceite: plano reorganizado e commitado.
- **Evidência:** plano reorganizado na época (reorder `a6e787d` no main); depois substituído pelo plano sequencial (R-131).

### R-129 — Repassar o plano e onde estamos + prévia da interface moderna — CONCLUÍDO — 03/12 19:47
- **Ele disse:** "Repassar todo o plano e onde estamos no desenvolvimento até agora? Viver consegue dar uma prévia da nova interface moderna?".
- **Versão canônica:** Objetivo: repassar todo o plano e o ponto atual do desenvolvimento; e mostrar uma prévia da nova interface moderna. Escopo: relatório de status + prévia (mockup aprovado, alvo da interface nova). Aceite: relatório entregue; prévia mostrada.
- **Evidência:** relatório + mockup entregues na época; relatórios de status repetidos depois (R-142).

### R-130 — Revisar o plano, marcar o funcional e validado no web, commitar o roadmap — CONCLUÍDO — 03/12 22:38
- **Ele disse:** "Já revisa o plano, marcando o que já está funcional, e validado no app Web. E commita o roadmao completo do que já foi feito".
- **Versão canônica:** Objetivo: revisar o plano marcando o que já está funcional e validado no app web; commitar o roadmap completo do que já foi feito. Escopo: plano + ROADMAP + GitHub. Aceite: plano revisado com marcas de funcional/validado; roadmap commitado.
- **Evidência:** ROADMAP atualizado e commitado na época; plano sequencial mantém o registro (fonte de verdade).

### R-131 — Plano sequencial (criar, iterar, corrigir, iterar, deploy, próximo) — CONCLUÍDO — 05/12 21:18
- **Ele disse:** "Cria um plano sequêncial cria iterar corrigir iterar depkoy e parte pro próximo".
- **Versão canônica:** Objetivo: criar um plano sequencial com o loop criar → iterar → corrigir → iterar → deploy → partir para o próximo. Escopo: um item por vez, com revisor independente + QC antes de cada merge, deploy com verificação ao vivo antes do próximo. Aceite: plano criado, commitado e seguido.
- **Evidência:** `memory/plano-sequencial.md` (branch `docs/plano-sequencial`, `13edb32`; adaptado `2d5014d`, atualizado `4fc1405`); seguido desde 05/12.

### R-132 — Transformar repos/docs/manual em skills de desenvolvimento — CONCLUÍDO — 05/12 22:29
- **Ele disse:** "Transformar os dados dos repositórios, documentação. Userr manual. E todos os docs, tudo para virar skills de desenvolvimento. Criar uma skill com o openrb o ORB e o acid e criar skills com base nos códigos e Scripts de deploy actions etc".
- **Versão canônica:** Objetivo: transformar os dados dos repositórios, a documentação, o manual do usuário e todos os docs em skills de desenvolvimento. Escopo: skill com OpenRB + ORB + Acid; skills a partir dos códigos e dos scripts de deploy/Actions. Aceite: skills criadas (português, só fatos verificados), registradas e commitadas.
- **Evidência:** 9 skills criadas (05/12 22:29–23:07): `openrb-orb-acid`, `reborn-deploy`, `reborn-motor`, `reborn-ui-arte`, `reborn-docs`, `qc-reborn-338`, `reborn-como-foi-feito`, `reborn-codigo-master`, `skill-master-desenvolvimento`; repo `esaaraujo-lab/reborn-dev-skills`.

### R-133 — Skill de como o código foi desenvolvido + master de desenvolvimento — CONCLUÍDO — 05/12 22:36
- **Ele disse:** "Criar a skill de como o código de cada um foi desenvolvido e vamos criar a master skill de desenvolvimento. Entender como funciona cada função e cada função nova derivada do repositório principal. Sabendo como cada alteração e melhoria foi implementando, podemos melhorar nosso repositório.".
- **Versão canônica:** Objetivo: criar a skill de COMO o código de cada um foi desenvolvido + a master skill de desenvolvimento. Escopo: entender como funciona cada função e cada função nova derivada do repositório principal; saber como cada alteração/melhoria foi implementada, para melhorar o nosso repositório. Aceite: skill + master criadas.
- **Evidência:** `reborn-como-foi-feito` + `skill-master-desenvolvimento` criadas; registradas no master.

### R-134 — Buscar todos os forks e compilar master + outros 3 — CONCLUÍDO — 05/12 22:37
- **Ele disse:** "Buscar todos os forks e compilar o master e os outros 3 e se houver mais repositório que não estão ligados diretamente ao principal, não tem os códigos, vai também. Você pode buscar no gh por cópias dele".
- **Versão canônica:** Objetivo: buscar todos os forks e compilar (documentar) o master e os outros 3 codebases; incluir também repositórios não ligados diretamente ao principal (sem os códigos) e outras cópias encontradas no GitHub. Escopo: todos os forks + repos relacionados. Aceite: inventário compilado com o que cada um tem.
- **Evidência:** análise de 42 forks (05/12 13:12, `~/workspace/research_notes/forks-openrb-338-20261205/report.md`); varredura completa 06/12 12:56 (43 forks + 13 repos não-fork, R-075).

### R-135 — Documentar o código master e as ramificações — CONCLUÍDO — 05/12 22:39
- **Ele disse:** "Documentar completamente o código master e as ramificação dele para a skill de dev".
- **Versão canônica:** Objetivo: documentar completamente o código master e as ramificações dele para a skill de dev. Escopo: arquitetura do master + todas as branches. Aceite: skill criada com o mapa completo.
- **Evidência:** `reborn-codigo-master` (arquitetura + tabela das 40 branches).

### R-136 — Uma frente só para docs; dev em paralelo; salvar no GH o que estiver pronto — CONCLUÍDO — 05/12 22:43
- **Ele disse:** "Uma frente só para isso. E as que tá rodando o desenvolvimento prosseguir paralelamente. Se já houver coisas prontas, já salva no GH".
- **Versão canônica:** Objetivo: UMA frente só para a documentação/skills de dev; as frentes de desenvolvimento seguem em paralelo; o que já estiver pronto vai para o GitHub. Escopo: organização das frentes. Aceite: frente dedicada rodando; dev em paralelo; prontos salvos no GH.
- **Evidência:** frente dedicada executada (05/12 22:29–23:07); tudo o que estava certificado já estava no origin; plano sequencial pushado como `docs/plano-sequencial` (`13edb32`).

### R-137 — Adaptar o plano às skills de dev — CONCLUÍDO — 05/12 22:59
- **Ele disse:** "Após as skills de dev baseadas nos repôs, se precisar adaptar o plano para se adequar as skills de dev do repo. Prosseguir".
- **Versão canônica:** Objetivo: após as skills de dev baseadas nos repositórios, adaptar o plano sequencial para se adequar às skills de dev do repo, se precisar; e prosseguir. Escopo: `plano-sequencial.md`. Aceite: plano adaptado e commitado.
- **Evidência:** plano adaptado (itens 14–21; `2d5014d`, depois `4fc1405`).

### R-138 — Analisar todos os forks + skills do Claude — CONCLUÍDO — 05/12 13:07
- **Ele disse:** "https://github.com/pingw33n/OpenRB-338 Analisar todos os forks para ADC mais funções aí nosso... E veja oskills Claude para vixe postar de errar tanto".
- **Versão canônica:** Objetivo: analisar todos os forks do upstream para adicionar mais funções ao nosso; e ver as skills do Claude (`.claude/skills`) para parar de errar tanto (regra do revisor independente). Escopo: forks + skills Claude. Aceite: relatório de forks + skills aproveitadas.
- **Evidência:** relatório de 42 forks (20 itens P0/P1/P2); skill `release` do WebBuild na branch `skills-from-forks` HEAD `0e5fac7`; regra do revisor independente registrada em `~/AGENTS.md` (05/12 13:07). Merge da branch a oferecer após o item 21 do plano.

### R-139 — Ler skills dos forks, adicionar às nossas, salvar no repo — CONCLUÍDO — 05/12 13:09
- **Ele disse:** "Leia as skills dos outros forks e adiciona ao nossa skills e salva lá no nosso repsoitorio".
- **Versão canônica:** Objetivo: ler as skills dos outros forks, adicionar às nossas skills e salvar no nosso repositório. Escopo: skills dos forks. Aceite: skills adicionadas e salvas no repo.
- **Evidência:** só 1 skill nova nos 43 forks (a `release` do WebBuild); branch `skills-from-forks` HEAD `0e5fac7` pronta no GitHub; merge NÃO oferecido ainda (plano item 21: revisar à luz dos forks novos).

### R-140 — Unir o melhor dos três (skin mista) — CONCLUÍDO — 05/12 13:18
- **Ele disse:** "Vamos unir o melhor dos três. Com uma skin mista, o que vc acha? Unir as cores da nossa skin, com as outras duas? Clonar os motores e funções de cada e integrar tudo" + "Acid f e o Meu".
- **Versão canônica:** Objetivo: unir o melhor dos três (nossa skin + ORB + Acid) numa skin mista — unir as cores da nossa skin com as das outras duas; clonar os motores e funções de cada um e integrar tudo. Escopo: plano best-of-three (P0 = 13 itens). Aceite: plano aprovado; itens P0 integrados um por vez com deploy.
- **Evidência:** plano `memory/best-of-three-plano.md` (branch `best-of-three`, QC APROVADO 05/12 13:42); item 8 (bitcrusher+medidores) em integração; Fase 2 = item 12 da fila.

### R-141 — Ver skins do F38 / AfterBirth / outras builds com skin diferenciada — CONCLUÍDO — 05/12 13:19–13:24
- **Ele disse:** "Quero ver a skin do f38" + "Vc pode buscar também o AfterBirth" + "E a skin moderna dele?" + "Quais outras builds tem skin diferenciada?".
- **Versão canônica:** Objetivo: ver a skin do F38 (e a moderna dele), buscar o AfterBirth e listar quais outras builds têm skin diferenciada. Escopo: apresentação com imagens. Aceite: skins apresentadas com imagens.
- **Evidência:** apresentações entregues 05/12 13:20–13:24 (F38, F38 moderna, AfterBirth; só o Acid-Recall tem skin diferenciada além do F38).

### R-142 — "Me mostra o plano e o que falta e o que já foi feito" — CONCLUÍDO — 06/12 11:53
- **Ele disse:** "Me mostra o plano e o que falta e o que já foi feito".
- **Versão canônica:** Objetivo: mostrar o plano, o que falta e o que já foi feito. Escopo: relatório de status completo. Aceite: relatório entregue.
- **Evidência:** relatório entregue 06/12 11:53 (feitos/ao vivo + fila restante, com o plano linkado).

### R-143 — Espelho no Drive como repositório (sem zip) — CONCLUÍDO — 06/12 12:07
- **Ele disse:** "O espelho do projeto no drive não precisa ser zip, cria um script que commitar no drive atualizando o que tem lá" + "Como um repositório".
- **Versão canônica:** Objetivo: o espelho do projeto no Google Drive NÃO precisa ser zip — criar um script que "commita" no Drive, atualizando o que já tem lá, como um repositório. Escopo: script incremental (sobe só o novo/mudado, por sha256); nunca apagar nada no Drive; nunca enviar segredos. Aceite: script criado, testado e o espelho atualizado.
- **Evidência:** `~/workspace/tools/backup-drive/sync_repo.sh` (criado e testado 06/12 12:32; 9 skills de dev sincronizadas com sha256 verificado); full sync rodando em background (PID 73515); regra permanente em `~/AGENTS.md` (zip substituído).

### R-144 — Salvar scripts/skills na pasta Muse do Drive + backup e recuperação — CONCLUÍDO — 04/12 14:28
- **Ele disse:** "Salve todos os Scriots skills na pasta do Muse do meu drive para eu recuperar tudo. Crie um script de backup e recuperação".
- **Versão canônica:** Objetivo: salvar todos os scripts e skills na pasta "Muse" do Google Drive dele, para recuperar tudo; criar um script de backup e recuperação. Escopo: skills, regras, conectores, scripts, QC, catálogo, metas/crons, memória. Aceite: tudo no Drive; scripts de backup e recuperação funcionando.
- **Evidência:** backup no Drive (pasta "Muse", id `1tLgCOucVrMGvIPhsgMyCgPZlEurq6VMD`); `sync_repo.sh` (novo) + `restore_drive.sh` (recuperação); regra permanente: toda mudança de skill/agente/script é espelhada.

### R-145 — Commitar no GH à medida que cada passo/máquina finalizar — CONCLUÍDO — 04/12 17:44
- **Ele disse:** "A medida que passar commitar no gh para não perder omprogresso" + "Oia medida que cada passo e máquina dor finalizada commita no gh para não perdermos o progresso se a vós resetar" (05/12 16:12).
- **Versão canônica:** Objetivo: regra permanente — à medida que cada passo e cada máquina for finalizada, commitar e dar push no GitHub, para não perder o progresso se a VM resetar. Escopo: todo o projeto. Aceite: commit + push por passo/máquina.
- **Evidência:** regra seguida por todas as frentes (commit + push por passo; branches no origin).

### R-146 — Economizar tokens — CONCLUÍDO — 04/12 09:58
- **Ele disse:** "Precisamos também economizar tokens. Use estratégias para maximizarva economia de tokens".
- **Versão canônica:** Objetivo: economizar tokens ao máximo, em tudo. Escopo: respostas curtas; ler arquivos só quando necessário e só o trecho; não re-checar agentes a cada turno; briefs curtos; relatórios curtos de agentes. Aceite: regra registrada e seguida.
- **Evidência:** regra permanente em `~/AGENTS.md` (04/12/2026).

### R-147 — Revisar o plano e implantar item a item, deployando no web, testando no site — CONCLUÍDO — 04/12 11:37
- **Ele disse:** "e ainda não vi a placa do REBORN 338 na tela do app web, ja mandei a placa de metal para vc colocar lá, revisar o plano e ir implantando item a item e deployando no web para testes e validação, vc deploya entra no site testa as novas funçoes implantadas ve o layout verifica se esta como o mockup se a logo as funçoes e iterar cada fase até ficar perfeita".
- **Versão canônica:** Objetivo: ordem de verificação permanente — revisar o plano e implantar item a item, deployando no web para testes e validação; eu (agente) deployo, entro no site, testo as novas funções, vejo o layout, verifico se está como o mockup, se o logo e as funções estão certos, e itero cada fase até ficar perfeita. Escopo: todo item. Aceite: cada deploy verificado ao vivo no site antes do próximo item.
- **Evidência:** ordem seguida em todos os itens (verificação ao vivo registrada no plano sequencial para cada merge). Nota: "como o mockup" foi depois substituído pelo clone ORB como referência (R-018).

### R-148 — Aplicar o layout na 303 e implantar no web, uma etapa por vez com deploy — CONCLUÍDO — 04/12 13:08
- **Ele disse:** "Regra, aplicar o layout no 303 e já implantar no app Web e deploy. Unir forças para fazer em etapas, uma por vez e deploy no app Web. Já faz o 303 já na versayfinal na horizontal no painel todo na horizontal...".
- **Versão canônica:** Objetivo: regra — aplicar o layout na 303 e já implantar no app web com deploy; trabalhar em etapas, uma por vez, com deploy no app web a cada etapa; a 303 já na versão final, na horizontal, no painel todo na horizontal. Escopo: 303 primeiro, depois as demais. Aceite: 303 final no ar; demais máquinas uma por vez com deploy.
- **Evidência:** 303 clonada e deployada (merge `0d7d8ea`); demais máquinas uma por vez com deploy (plano sequencial).

### R-149 — "Skill master e com a master as skills ramificadas" — CONCLUÍDO — 06/12 12:20
- **Ele disse:** "Skill master e com a master as skills ramificadas".
- **Versão canônica:** Objetivo: apresentar a skill master com as skills ramificadas. Escopo: master do Reborn com os 6 ramos. Aceite: master apresentado.
- **Evidência:** `skill-master-reborn/SKILL.md` apresentado 06/12 12:19–12:21 (33 skills em 6 ramos; depois 34 com esta skill).

### R-150 — "Nosso sistema deve ser compatível com rbsx tambem" — CONCLUÍDO — 04/12 22:08
- **Ele disse:** "Nosso sistema deve ser compatível com rbsx tambem".
- **Versão canônica:** Objetivo: o nosso sistema também ser compatível com `.rbsx` (formato de música do ORB-338X). Escopo: ler e escrever `.rbsx`. Aceite: `.rbsx` abre e salva no Reborn.
- **Evidência:** merge `f2315ee` (04/12 23:25, `.rbsx` + GENERATE); testes `rbsx` 2/2.

### R-151 — Como a UI é construída (botões/knobs/painel, um SVG só?) — CONCLUÍDO — 04/12 20:14–21:57
- **Ele disse:** "Como são desenhados os botões leds e knobs deslizadores, o painel, etc? Como é montado no sistema?" + "Uma pergunta, cada botão Knob é é criado separadamente?" + "O painel é um único svg?" + "Eu falo do do fundo do painel" + "Como é feita a frente do 303, as cores etc?".
- **Versão canônica:** Objetivo: entender como a UI real é construída — como são desenhados botões, LEDs, knobs, deslizadores e painéis; se cada knob é criado separadamente; se o painel é um único SVG; como é feita a frente da 303 (cores etc.). Escopo: explicação da arquitetura real da UI. Aceite: explicação grounded (nada é recortado de mockup: tudo é vetor desenhado pela ferramenta Rust `orb-ui-art`; cada controle é uma "part"; `layout.tsv` é o mapa; o runtime pinta arte estática + partes dinâmicas em código).
- **Evidência:** explicado com evidência (arquivos e ferramenta); registrado na skill `reborn-ui-arte`.

## Decides — aguardando o dono

Decisões que só ele pode tomar (não decidir sozinho — viram proposta, não escolha do agente):

- **D1 `frame_cost`:** subir o teto do teste (re-baseline pós-clone) ou reduzir shapes — baseline 9 falhas conhecidas + `frame_cost` (10ª, 1018 shapes na base `197b566`). Os workers já elevaram os tetos sozinhos (1000→1100 shapes / 950→1000 meshes); o Decide em si continua aberto.
- **D2 Sampler compatibilidade B:** implementar B (espelhar o sampler na 909 no `.rbs` exportado, sacrificando a 909) ou manter A (implementada: sampler só no `.rbse`).
- **D3 PR #8 do upstream** (R-090): portar o instrumento VST3 ou só comparar.
- **D4 Rádio offline** (R-101): o índice do rádio é buscado ao vivo; ouvir offline exige outra solução.
- **D5 VST3 D9/D10:** D9 — construir o gravador de automação, ou exportar só valores estáticos na Fase 4 + gravador como Fase 4b? D10 — novos CCs para FX dedicado + Master (proposta: faixa livre acima de 82, registrar em `docs/midi.md` §5).
- **D6 Windows OOM** (R-091): merge parcial (Linux/Mac verdes, Windows vermelho) ou opt-level 1/0, runner maior (pago), ou investigar o motor.
- **D7 Destino das skills de dev:** repo próprio `reborn-dev-skills` (criado) ou dentro do repo principal (mover é trivial).
- **D8 "Patterns no painel direito"** (R-029): manter PATTERN à esquerda (ordem de 04/12) ou mover para a direita.
- **D9 Capacidade de FX dedicado da 808:** só os knobs foram removidos (R-025); remover a capacidade (banda opt-in + RFXD) é decisão do Módulo 5.
- **D10 Item 18 vs descarte do warp:** portar WARP/markers do Acid para o sampler, ou manter o descarte de warp/gater/sidechain (tensão registrada na varredura de 06/12 12:56).
- **D11 D-MIDI-2, D-MIDI-4, D-MIDI-6:** Decides da varredura completa (ver `memory/plano-standalone-web-midi-proposta.md`).
- **D12 Aba Linux sem download:** esconder a aba Linux da landing page ou aguardar o build Linux (achado de 06/12 12:09).
- **D13 Duplicata `COMANDOS-MiMi.md` no Drive** (id `1rc5J7jw…`): apagar à mão ou deixar (o script de sync nunca apaga).

## Não interpretado — AMBÍGUO (não inventar)

- **N-1** (seq 7501, 03/12 21:25): "A parte da ouro skin tá com a versão vertical, atualizar para a skin horizontal" — "ouro skin" não permite afirmar qual skin; AMBÍGUO.
- **N-2** (seq 7622/7624, 03/12 22:44): imagem + "Mas olha como ficou" — comentário sobre imagem, sem pedido explícito.
- **N-3** (seq 8808, 04/12 12:05): só 3 imagens, sem texto.
- **N-4** (seq 10134, 04/12 17:52): "Junta" — uma palavra, sem contexto aproveitável.
- **N-5** (seq 10962, 05/12 01:06): "No é o hiper, vamos, é o riso, o rebird," — truncado, sem conteúdo aproveitável.
- **N-6** (seq 12198, 05/12 13:01): só imagem (screenshot do site), sem texto — era evidência visual; o problema (sampler/clones) está em R-051.

## Fora do escopo — MiMi (não entram nesta skill)

Pedidos de MiMi que apareceram neste chat ficam FORA (o Reborn fica neste chat; a MiMi fica no chat principal): 2 mensagens — 04/12 14:31 (revisar os scripts instalados e informar a Meta que está tudo ok) e 04/12 16:51 ("Apagar o instagrapi").

## Manutenção desta skill

- Fonte: `~/workspace/research_notes/pedidos-admin/user-msgs.jsonl` (359 mensagens do dono, seq 6681–16234) + `~/workspace/research_notes/pedidos-admin/digest.txt`. A mensagem que criou esta skill (seq 16234, 06/12 12:44) não é um pedido catalogado — é a origem do arquivo.
- Quando um status mudar: atualizar o item aqui (data + nova evidência) e commitar no repo `esaaraujo-lab/reborn-dev-skills`; espelhar no Drive com `bash ~/workspace/tools/backup-drive/sync_repo.sh --only skills/pedidos-admin`.
- Criada 06/12/2026 por ordem do dono (12:44) + adendo dele 12:55 (citação original + versão canônica para agentes MCP/LLMs).

## Relacionadas

- `reborn-erros-acertos` — registro de erros/acertos.
- `qc-reborn-338` — QC.
- `reborn-desenvolvimento-continuo` — fluxo de dev.
