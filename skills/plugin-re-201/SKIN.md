# SKIN — RE-201 ramificada para o Reborn

Especificação para o `orb-ui-art` redesenhar em vetor. Adaptação da skin
moderna do plugin para o Reborn — **as imagens PNG da Roland são referência
apenas: nunca copiar para o repo**. Tudo abaixo vem das medidas da Script UI
(`Script.xml`, `ScriptEdit.xml`, `ScriptResource.xml`) e das imagens
inspecionadas por dimensões e paleta. Análise em
`~/workspace/research_notes/plugins-roland/re-201/analise.md`; parâmetros em
`SKILL.md` ao lado.

## 1. Formato geral

- **Painel principal**: 2342 × 1253 px (proporção ~1.87:1, bem horizontal).
  Unidade de referência: dividir por 2 para uso em tela (1171 × 627) ou
  manter a grade original e escalar — todas as posições abaixo estão na
  grade 2342 × 1253.
- **Com o painel expandido aberto**: 2342 × 1973 px (o expandido tem
  2342 × 720 e desliza abaixo do principal).
- **Zoom da janela**: 12–200%, padrão 37. O grip de zoom fica no canto
  inferior direito (2282, 1193, 40 × 40).
- **Duas variantes de acabamento** (menu Pristine/Aged): a limpa e a
  desgastada/desbotada. Mesma geometria, só muda a arte de fundo.
- **Cabeçalho** (fora do painel, acima dele): nome do patch, anterior/
  próximo, menu, desfazer/refazer, A/B, medidores IN/OUT, bypass.
  O painel principal começa em y=142 dentro da janela de edição.

## 2. Paleta (medida nas imagens do painel)

| Uso | Cor aproximada | Nota |
|---|---|---|
| Fundo do painel | preto `#000000` e carvão `#202020` / `#404040` | chassi escuro, quase preto |
| Verde de destaque | verde escuro `#206000`–`#2B6400` | anéis dos jacks selecionados, LEDs, detalhes |
| Letreiro / textos | prata `#A0A0A0`–`#E0E0E0` | tipografia clara sobre o escuro |
| Knobs | corpo escuro com marcador claro | filmstrips de 101 frames |
| VU | fundo claro com agulha escura | medidor analógico clássico |

Tipografia: **Roboto Regular/Bold** (a mesma da UI do plugin). Textos em
caixa alta, pequenos, em prata sobre o preto. Nada de cores vivas: o
painel é preto + prata + verde escuro.

## 3. Layout do painel principal (posições x,y na grade 2342×1253)

Fileira de volumes de entrada (y ≈ 698, knobs de 152×152):

| Controle | Posição |
|---|---|
| Mic Volume | 218, 698 |
| PA Volume | 439, 698 |
| Instrument Volume | 662, 698 |

Bloco de tom e eco (knobs de 152×152):

| Controle | Posição |
|---|---|
| Mode Selector (rotativo, 185×185, 12 posições) | 920, 560 |
| Bass | 1240, 496 |
| Treble | 1428, 496 |
| Reverb Volume | 1644, 496 |
| Repeat Rate | 1240, 698 |
| Intensity | 1428, 698 |
| Echo Volume | 1644, 698 |

Medidores e chave de força (lado esquerdo e direito):

| Elemento | Posição / tamanho |
|---|---|
| VU (agulha) | 375, 439 — 286 × 158 |
| Pico (lâmpada) | 263, 472 — 62 × 62 |
| LED de power | 1886, 744 — 62 × 62 |
| Power (knob/chave) | 2027, 730 |

Faixa inferior (y ≈ 898–1011):

| Controle | Posição |
|---|---|
| Seletor de entrada (3 botões latch) | 249 / 471 / 695, 901 |
| Chave Instrument (ECHO/NORMAL) | 903, 906 (+ display 903, 1011, 97 × 31) |
| Slider Input Select | 1139, 898 — 85 × 90 |
| Slider Output Gain (H/M/L) | 1517, 898 — 85 × 90 |
| Echo Cancel | 1870, 906 (+ display 1870, 1011, 97 × 31) |

Leitura do layout: entradas à esquerda, modo no centro-esquerda, tom/eco
em duas fileiras à direita do modo, força no canto direito. O seletor de
modo é o maior controle do painel (185×185) — é o protagonista visual.

## 4. Controles — como desenhar em vetor

- **Knobs do painel principal**: filmstrip de **101 frames**, cada frame
  152×152 (imagem 15352×152). Giram ~300° (do mínimo ao máximo), com
  marcador radial claro. Nove variantes (S0–S8) + Power + alavancas.
- **Mode Selector**: filmstrip de **12 frames** (um por modo), 185×185
  (imagem 2220×185). Cada posição tem o número/marca do modo; o giro é
  por cliques (12 detentes), não contínuo.
- **Repeat Rate com sync**: 4 estados visuais (sem sync + Normal/Slow/Fast)
  — o mostrador muda para a nota (ex.: 1/8D) quando o sync liga.
- **Sliders**: trilho vertical 46×90 com alavanca; dois no painel (entrada
  e ganho de saída).
- **Botões latch**: retangulares, com estado aceso/apagado; os 6 de forma
  de onda do LFO ficam em fileira no expandido.
- **LEDs**: 32×32, verde; o do LFO pisca no ritmo; o de power indica ligado.
- **VU**: mostrador analógico 286×158 com agulha; escala com a zona −3…0
  marcada; a lâmpada de pico fica ao lado.
- **Displays pequenos** (97×31): mostram o estado das chaves Instrument e
  Echo Cancel.

## 5. Painel expandido (2342×720, abaixo do principal)

Fileira superior — sync e faixa de taxa:

| Controle | Posição |
|---|---|
| Tempo Sync (botão latch) | 1251, 110 |
| Rate Range (arcKnob + 3 botões Slow/Normal/Fast) | 1566, 290 / botões 1501–1634, 164–213 |

Fileira de caráter da fita (arcKnobs, y ≈ 510):

| Controle | Posição |
|---|---|
| Condition | 1272, 510 |
| W/F (wow/flutter) | 1418, 510 |
| Motor Torque | 1566, 510 |
| Low Cut | 1785, 510 |
| High Cut | 1931, 510 |
| Master | 2147, 510 |

Bloco do LFO (canto direito, y ≈ 110–290):

| Controle | Posição |
|---|---|
| Waveform (6 botões em fileira) | 1853–2199, 162 |
| Waveform (arcKnob) | 1998, 290 |
| LFO Depth | 2147, 290 |
| LFO Rate | 1848, 242 — 126 × 276 |

**Diagrama de fluxo** (81, 62 — 1090×600): desenho do caminho do sinal que
muda conforme mono/estéreo, entrada, modo e echo cancel. No Reborn, desenhar
como diagrama vetorial vivo (não imagem fixa): mostrar seco → pré → fita →
cabeçotes → mola → saída, acendendo só o caminho ativo.

## 6. Regras de adaptação para o Reborn

1. **Manter a identidade**: painel escuro horizontal, modo como protagonista,
   VU à esquerda, força à direita, prata + verde escuro. É um eco de fita —
   tem que parecer hardware, não plugin genérico.
2. **Trocar a arte, não a geometria**: redesenhar tudo em vetor nas posições
   acima; não reutilizar nenhum PNG da Roland.
3. **Simplificar onde o Reborn não tem o recurso**: se o módulo implementado
   não tiver as 3 entradas físicas, o seletor de entrada vira
   Insert/Send (seco junto / só molhado); se não houver mola, o knob de
   reverb e os modos com reverb saem do seletor (o seletor passa a ter só
   os modos implementados).
4. **Sync visível**: quando o sync liga, o mostrador da taxa mostra a nota
   (1/4, 1/8D, 1/16T…) e o seletor de modo mostra os multiplicadores
   (x0.5/x1.0/x1.5) — igual ao plugin.
5. **Bipolares no centro**: condition, wow/flutter, torque, cortes e
   graves/agudos têm o centro marcado (detente visual + valor 0 no display).
6. **VU funcional**: medir o sinal que entra no eco (não a saída), com a
   zona −3…0 marcada e a lâmpada de pico — é o instrumento de ajuste do pré.
7. **Aged como variante**: a versão desgastada é só uma variação de textura/
   cor do mesmo vetor (fundo mais acinzentado/amarelado, letras mais
   apagadas), sem mudar nenhuma posição.
8. **Responsivo**: a grade 2342×1253 escala inteira; em telas pequenas,
   permitir recolher o expandido (o botão fica na borda inferior do painel
   principal, 796, 1205 — 750×46).

## 7. O que NÃO fazer

- Não copiar nenhum PNG, fonte de bitmap ou trecho de Script XML da Roland
  para o repo — só as medidas e os nomes de parâmetros desta spec.
- Não inventar controles fora desta spec sem passar pelo plano do dono.
- Não usar o verde vivo de plugin moderno: o verde aqui é escuro e contido.
- Não colocar o seletor de modo pequeno: ele é o maior controle e o centro
  da interação.
