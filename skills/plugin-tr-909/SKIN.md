# Skin ramificada — TR-909 (adaptação da skin moderna do plugin para o Reborn)

Especificação para o `orb-ui-art` redesenhar em vetor. Base: a interface
do plugin Roland Cloud v1.1.3 (Script UI: `Script.xml` + `ScriptView*.xml`
+ PNGs de referência). **As imagens PNG da Roland são REFERÊNCIA apenas
— nunca copiar para o repo.** Tudo aqui é geometria, cor medida e
comportamento, descritos com as nossas palavras.

Referências de análise: `~/workspace/research_notes/plugins-roland/tr-909/analise.md`
(§2.9) e a skill `~/workspace/custom-skills/plugin-tr-909/SKILL.md`.

## 1. Princípios da ramificação

- Manter a **geometria e a hierarquia** do plugin (o usuário do 909
  reconhece o painel), mas redesenhar tudo em vetor no estilo do Reborn:
  painéis metálicos escuros da skin moderna do Reborn, não o cinza-bege
  claro do plugin.
- A paleta do plugin vira **referência de contraste e de função**, não de
  cor final: fundo claro com texto escuro no plugin → fundo escuro com
  texto claro no Reborn, mantendo os mesmos papéis (ver §2).
- Nenhum bitmap da Roland entra no repo: knobs, botões e painéis são
  redesenhados como vetor (formas, gradientes e sombras descritos aqui).

## 2. Paleta medida no plugin (referência)

Cores extraídas dos PNGs da interface (amostragem, não cópia):

| Papel | Cor medida | Uso no plugin |
|---|---|---|
| Base do painel | `#d8d9d3` (varia `#d1d2cb`–`#e9e9e6`) | fundo dos painéis superior e de opções |
| Moldura | `#6b6b52` / `#828263` / `#b9b98d` | bordas e cantos, verde-oliva acinzentado |
| Área de passos | `#000000` / `#010101` | fundo da grade de passos |
| Acento vermelho-escuro | `#400000` | detalhes da área de passos |
| Botões de variação (topo) | laranja | A–H no painel principal |
| Botões de variação (editor) | vermelho | A–H + CUR no editor de pattern |
| Botão FLAM ativo | amarelo | estado ligado |
| Sub-step | azul-claro (duplet) / verde (triplet) / azul-escuro (quadruplet) | cor do passo por tipo |
| Passo fraco (WEAK) | acende mais apagado | brilho reduzido, mesma cor |
| Passo em reprodução | branco | o passo acende branco ao tocar |
| Voz com LAST STEP diferente | contorno vermelho no nome | marca a voz que segue o TOTAL ACCENT |

Cores de slider por voz (índices 0–11 do modelo; os valores exatos de RGB
vivem nos PNGs — o `orb-ui-art` define os tons): BD 0, SD 1, LT/MT/HT 3,
RS/HC 1, CH/OH/CC/RC 2.

**Tradução para o Reborn:** manter o *papel* de cada cor (ex.: variação
sempre laranja no topo e vermelha no editor; flam sempre amarelo;
sub-step sempre nos três azuis/verdes; passo tocando sempre branco),
mas trocar os fundos claros por painéis escuros metálicos e o texto
escuro por texto claro. O contraste passo-aceso/fundo-escuro do editor
já é o do plugin (`#000000` com passos brancos) e pode ser mantido quase
como está.

## 3. Geometria — janela principal

- **Tamanhos (3):** 1600×940 (expandida), 1600×596 (compacta),
  1600×1170 (com o editor aberto). A janela é redimensionável por zoom
  (arrastar o canto inferior direito).
- **Painel superior:** ocupa a janela inteira no modo compacto
  (1600×596); no expandido (1600×940) o editor de pattern ocupa a
  parte de baixo.
- **Editor de pattern:** 1600×592, encaixado em y=578.

### 3.1 Topo (painel principal)

- **Nomes:** banco (linha superior), pattern e kit (linhas central e
  inferior, 16 caracteres cada), com setas anterior/próximo e botão
  WRITE para cada um; medidor de nível em barra fina (232×3, duas
  barras) abaixo do nome do banco.
- **Variação A–H:** 8 botões laranja em 2 fileiras de 4 (grade 81 px
  horizontal, ~2 fileiras); o botão da variação tocando pisca; Shift
  seleciona várias.
- **TOTAL ACCENT:** 1 knob pequeno.
- **KIT LEVEL:** 1 knob grande (posição ~965,327 na compacta;
  ~964,564 na expandida). **SHUFFLE geral:** 1 knob pequeno
  (~1106,344 / ~1106,581).
- **START/STOP:** 2 botões brancos grandes (~66,450 e ~147,450 na
  compacta; ~66,797 e ~147,797 na expandida). **EDIT:** 1 botão
  (~165,532 / ~165,879) que abre/fecha o editor.
- **Funções:** botão OPTION (abre o painel de opções), menu (setup,
  MIDI, DAW sync, drag&drop, auth, sub-out), HELP, ABOUT.
- **16 pads de preview** de instrumento em fileira (1316×80): clicar
  toca a voz.

### 3.2 Seção de instrumentos — vista clássica

Fileira de knobs pequenos, 2 linhas, 11 grupos (um por voz), passo
horizontal ~81–84 px entre grupos (o grupo do BD começa em x≈18):

| Voz | Linha 1 | Linha 2 |
|---|---|---|
| BD | TUNE, LEVEL | ATTACK, DECAY |
| SD | TUNE, LEVEL | DECAY, SNAPPY |
| LT / MT / HT | TUNE, LEVEL | DECAY |
| RS | LEVEL | — |
| HC | LEVEL | — |
| CH | LEVEL | DECAY |
| OH | LEVEL | DECAY |
| CC | LEVEL | TUNE |
| RC | LEVEL | TUNE |

O knob pequeno do plugin tem 50 px de diâmetro e 65 frames de rotação;
o grande, 84 px e 65 frames. No vetor: knob circular com indicador de
posição e arco de valor; rotação de ~270°.

### 3.3 Seção de instrumentos — vista expandida (botão PANEL)

Alterna a seção para, por voz: **BOOST (linha 1) + PAN (linha 2)**.
Os grupos mantêm as mesmas posições x da vista clássica; RS e HC, que
só tinham LEVEL, ganham BOOST+PAN como as outras.

### 3.4 Editor de pattern (1600×592)

- **Grade de passos:** 1024×420 em (534,125). 16 colunas de passos
  (64 px cada) × 12 linhas (35 px cada).
- **Linhas, de cima para baixo:** TOTAL ACCENT (y≈147), RC, CC, OH, CH,
  HC, RS, HT, MT, LT, SD, BD (o BD fica embaixo, y≈532). Cada linha tem
  botão com o nome da voz à esquerda (x=44, 184×26).
- **Por linha, à direita do nome:** botão MUTE (x=367) e SOLO (x=397),
  e um slider horizontal de SHUFFLE (106×32, x=427).
- **Indicador de variação por voz:** coluna 122×411 em (233,147) — 12
  indicadores (26 px de altura, passo 35 px) mostrando qual variação
  cada voz toca.
- **Seletor de variação do editor:** 344×110 em (58,12) — botões
  vermelhos A–H em 2 fileiras + botão CUR (variação corrente).
- **Modos de entrada (topo do editor):** botões LAST STEP, WEAK, FLAM
  + combo FLAM SPACING (9 tipos) + SUB STEP (liga/desliga + combo de
  tipo: duplet/triplet/quadruplet) + display de SCALE com botão
  incremental.
- **Botão de passo:** 48×22 px, 22 estados visuais (apagado, aceso,
  fraco, flam, sub-step ×3, tocando, último passo, fora do comprimento).
  O passo fora do LAST STEP da voz fica apagado/desabilitado.

### 3.5 Painéis secundários

- **Memory Select (bancos/patterns/kits):** 1328×1060, modal; lista de
  bancos à esquerda com NEW/DELETE/IMPORT/EXPORT; listas de kit e
  pattern (1020×928) com SAVE/RENAME/LOAD; abas KIT/PATTERN
  (514×92); atalhos de teclado completos (copiar/colar/cortar/
  colar-inserir, desfazer/refazer, renomear, etc.).
- **SUB OUTPUT:** 1207×220, modal; 11 botões em fileira (passo 100 px),
  um por voz, com o nome abaixo em 3 linhas.
- **Setup:** 800×700, modal, fundo `#202020`; botões de MIDI in/out,
  áudio, ASIO (Windows) e inversão de roda (Mac).
- **Autenticação:** 380×226, modal, fundo `#202020`; e-mail e senha.

## 4. Componentes (especificação vetorial)

- **Knob pequeno/grande:** círculo com anel de valor e ponteiro;
  65 posições; arrastar vertical (padrão do Reborn) e roda do mouse;
  botão direito = MIDI Learn (no futuro VST).
- **Botão de passo:** retângulo 48×22 com estados por cor/brilho
  (ver §2); o estado "tocando" é branco puro por cima do estado.
- **Botão de variação (topo):** retângulo laranja 28×28 com letra
  A–H; aceso = laranja forte, apagado = laranja escuro, tocando = pisca.
- **Botão de variação (editor):** retângulo vermelho, mesmo desenho;
  CUR é um botão separado.
- **Slider de shuffle:** trilho horizontal 106×32 com alça.
- **Botões MUTE/SOLO:** 22×22, MUTE e SOLO com rótulo; solo tem
  prioridade visual (aceso sobre o mute).
- **Display de nome:** texto em caixa alta, fonte condensada, 16
  caracteres; setas de navegação ao lado.
- **Medidor de nível:** 2 barras finas horizontais (232×3).

## 5. O que NÃO copiar

- Nenhum PNG da Roland (painéis de fundo, knobs, botões) entra no repo
  ou no backup — só as medidas e as cores acima.
- Não reproduzir textos do manual nem o código da interface; esta
  especificação é a fonte para o redesenho.
- O layout compacto/expandido do plugin é uma opção de exibição; o
  Reborn pode implementar só o expandido + editor se o compacto não
  couber no plano — decisão do dono.

## 6. Verificação (checklist para o QC da skin)

1. Os 11 grupos de knobs da vista clássica batem com a tabela do §3.2.
2. A vista expandida mostra BOOST+PAN nas mesmas posições x.
3. A grade tem 16 colunas × 12 linhas, BD embaixo, TOTAL ACCENT no topo.
4. MUTE/SOLO e shuffle por linha; indicador de variação por voz.
5. Flam amarelo, sub-step nos três tons, weak mais apagado, passo
   tocando branco, voz com LAST STEP diferente com contorno vermelho.
6. Nenhum arquivo `.png` da Roland no repo (só vetor).
