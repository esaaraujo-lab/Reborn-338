# Layout anti-overflow — Reborn 338 (software e páginas)

Regra (o dono, 15/12/2026, print botões 303 sobre FX/Mixer): nenhum
controle, janela ou texto ultrapassa a grade/coluna vizinha ou a tela,
em vertical ou horizontal, em nenhuma versão (standalone, web, Live PA,
plugin, APK).

## Causas clássicas
- Escalar geometria pela largura da placa inteira esquecendo colunas
  vizinhas (303 ORB: 366→518, mas utilizável 448 até a coluna MIX em
  x=538; botões iam a 588).
- `default_pos(screen.center())` sem pivot: canto no centro.
- Janela centrada mas conteúdo mais largo que a tela: constrain empurra
  e parece descentralizada.
- Lista/catálogo reconstruído por frame trava a tela (ANR).

## QC obrigatório antes de deploy
1. Geometria: para cada seção, max(x+w) <= início da coluna vizinha;
   nenhum controle fora do painel. Gate em teste, não olho.
2. Janelas secundárias: pivot CENTER_CENTER + constrain +
   max_width/max_height = tela-16; conteúdo com scroll.
3. Visual: screenshot/render vertical e horizontal conferido; print do
   o dono é defeito até prova contrária.
4. Páginas web: sem scroll horizontal, alvos >=44px no toque, busca/
   filtro utilizáveis com teclado aberto (adjustResize/recentrar).
5. Rótulo claro: função procurada (ex. Masterização) aparece no menu
   com esse nome PT/EN, não enterrada sob nome técnico.

## Aplicado 15/12
- 303 Modern reescalada 448/366, face 448, gate de layout.
- Janelas secundárias centradas e limitadas à tela.
- Menu/título "Masterização (Master)"/"Mastering (Master)", presets
  rotulados e anunciados no topo da janela.

## Paridade (regra o dono 15/12/2026)
Sempre paridade no que couber: standalone, web, Live PA, plugin e APK
— função, correção, lista, carregamento e rótulo iguais; exceção só
declarada no manual. Correção feita numa versão (ex. APK) porta pras
outras na mesma fase, deploy nos dois repos.
- Rádio ignora alterações e sempre vai pra próxima (15/12), todas versões.

## Anti-retrabalho (o dono 15/12 14:18)
Skills dev/interface/plugin/VST/DAW antes de mexer; não quebrar o que
funciona (gate + teste de regressão por defeito); layout conferido
constantemente (render/screenshot + gate geométrico); função pronta =
commit + merge main + deploy na mesma fase; branches obsoletos
(mergeados) removidos do GitHub.
- QC rápido sem tokens: `python3 ~/workspace/tools/qc-reborn/qc.py`
  (layout, rotas/API, APK nativo, repos limpos, conflitos; saída curta).

## Automação testes + economia tokens (15/12 15:10)
Fontes auditadas licença: denfry/claude-skills token-efficiency MIT; faizkhairi/claude-code-blueprint MIT (hooks zero tokens, regras path-scoped); conorluddy/ios-simulator-skill MIT (scripts Python, saída progressiva resumida, erro drill-down); grooownow/qa-pilot atual não-comercial — NÃO copiar, só conceito perfil persistente/budget.
Adaptado Reborn: script local `~/workspace/tools/qc-reborn/qc.py` roda layout/rotas/APK/worktrees, saída 13 linhas; agente lê só falhas; testes longos cargo em background/CI; brief curto; não reler arquivos; relatório só mudou/commit/prova.

## Lição 15/12 18:04 — janela desloca ao filtrar
Coleção: linha contagem+botão Limpar em `ui.horizontal` sem wrap
estourava a largura ao escolher estilo; janela centrada crescia e
cortava nomes à esquerda. Regra: conteúdo com `set_max_width`,
linha longa `horizontal_wrapped`, toda `Window::new` com
constrain+max_width+max_height (gate no qc.py "janelas contidas").
Assinatura APK: keystore fixo via secret CI, nunca gerar novo —
senão não instala por cima e auto-update quebra.

## Lição 15/12 23:44 — display fora da janela da placa
Classic DELAY: placa 93 de altura esticada pra 111 na grade; display
no offset sem escala (41) caía 13,5px abaixo da janela impressa
(23×111/93=27,5), dígitos sobre o rótulo STEP. Regra: controle sobre
arte esticada segue a janela escalada da placa, gate geométrico
(`classic_fx_displays_sit_in_their_plate_windows`). Faixa de kit
alinhada à placa da máquina; Pattern/Mixer estendem pela faixa como
placa de respiro (`plateext`), sem esticar arte.

## Lição 16/12 17:28 — slider com rótulo longo expande janela fixa
Master no APK vertical deslocado à esquerda mesmo com `fixed_size`:
egui Window segue o `min_size` do conteúdo; slider = trilho +
caixa de valor + texto, e rótulos longos com valor duplicado
("Prateleira de agudos: frequência (8000 Hz)") expandiam o
conteúdo pra ~497pt numa tela de 360 — pivô central desloca.
Regra: rótulo de slider curto (valor já está na caixa),
`slider_width = inner - 190`, ScrollArea `auto_shrink([false,true])`
+ `max_width(inner)`, janela `max_width` da tela. Gate de render:
`the_master_window_fits_a_portrait_phone` (360x640, 412x915,
zoom 1.3) assert rect dentro da margem e centrado; print via
`--demo --master --zoom 1.3 --size 412x915 --screenshot`.

## Lição 16/12 20:40 — faixa de kit é a madeira da borda, não veio novo
o dono rejeitou o veio procedural inventado da faixa de kit: "Usa a
mesma madeira da borda do rack. Não é para criar uma nova". Regra:
a faixa pinta a própria peça da borda (`wood_left`/`wood_left_1`,
a que a tabela desenha) girada 90° (`paint_border_wood`), então
veio, tom, acabamento e troca de madeira acompanham a borda
exatamente. Nada de textura/cor inventada ao lado de arte existente
— reusar a peça. Gate: `the_kit_strip_paints_the_border_wood_itself`.
