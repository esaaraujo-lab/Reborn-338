# SKIN — JV-1080 ramificada para o Reborn

Especificação para o `orb-ui-art` redesenhar em vetor. Adaptação da
interface moderna do plugin JV-1080 para o Reborn — layout, cores,
controles e geometria levantados da Script UI (`Script.xml` + PNGs).
As imagens PNG da Roland são REFERÊNCIA apenas: nunca copiar para o repo,
nunca redistribuir; tudo aqui é redesenho vetorial com as nossas medidas.

## 1. Estrutura geral (medidas do XML)

- Janela total: 1976 × 1380.
- Faixa superior (base): 1976 × 260 — barra principal com nome do patch,
  nível mestre, navegação de memória, efeitos e botões de modo.
- Coluna de navegação: 396 × 1120, à esquerda, abaixo da faixa superior.
- Área de edição: 1580 × 1120, à direita da navegação, em (396, 260).
- Teclado virtual: faixa de 1976 × 152 na base (opcional no Reborn).
- Janela de memórias (bancos): 1329 × 1120; lista de patches 1329 × 1060.
- Painéis de edição: quase todos com 1580 de largura; alturas típicas
  184 (envelopes), 234–268 (tom, LFO, MFX), 324, 564 (patch common),
  até 1120 (edição completa).
- Painel de setup: 1976 × 1380 (tela cheia).

## 2. Paleta (cores do XML + conferidas nas imagens)

- Fundo dos painéis: preto-quase — `#151515` a `#1C1C1C`, com leve
  textura escovada vertical (linhas finas, quase invisíveis).
- Divisórias e linhas de grupo: cinza escuro `#404040`.
- Texto principal: branco/cinza claro `#E8E8E8`; rótulos secundários
  `#B0B0B0`.
- Campos de valor e seleção: azul profundo `#1B2A8C` (fundo) com texto
  branco — é a cor de destaque da interface, usada em nome do patch,
  categoria, onda L/R e valores numéricos.
- Acentos de interface: azul médio `#2060A0` e azul claro `#55AECF`
  (indicadores, seleções, links de ajuda).
- Indicador do knob: laranja `#F5A623` (ponto no botão giratório).
- Botões de alternância ativos: cinza claro com borda; inativos: preto.
- Vermelho só para seleção de tom ativo e avisos (o botão do tom
  selecionado acende em vermelho).

## 3. Tipografia

- Fonte sem serifa condensada, caixa alta, rastreada, branca sobre
  preto. Títulos de painel grandes (ex.: "PATCH COMMON", ~28 px em
  1580 de largura); rótulos de controle pequenos (~11–13 px).
- Grupos de controles têm título centralizado com colchetes laterais
  (ex.: ┌ TUNE ┐, ┌ PITCH BEND RANGE ┐, ┌ OFFSET ┐, ┌ LEGATO ┐,
  ┌ PORTAMENTO ┐) — linha fina cinza com o nome no meio.
- Valores numéricos dentro de campos azuis, alinhados à esquerda ou
  centro conforme o controle.

## 4. Controles (tipos e contagem no XML)

- Slider vertical (1015 ocorrências): trilho fino vertical com marcas
  de escala laterais (traços curtos), campo azul de valor embaixo.
- Knob (98): botão redondo escuro com brilho superior, ponto laranja
  indicando a posição; tamanhos: grande (nível mestre, pan) e pequeno
  (afinação, master tune).
- Botão com trava (163): quadrado pequeno, cinza quando ligado, preto
  quando desligado; rótulo de estado embaixo (ex.: LOUDEST/LAST,
  POLY/MONO, LEGATO/NORMAL).
- Display (263): campo azul retangular com texto branco; setas de
  incremento nas bordas para listas (nome, categoria, onda).
- Combo (75): campo azul com seta de dropdown à direita.
- Editor de envelope (15): gráfico de 5 pontos (T1–T4, L0–L4) sobre
  grade, com alças arrastáveis; um por envelope (pitch, filtro, volume).
- Seletor de tons 1–4: quatro botões quadrados; o tom em edição acende
  em vermelho; Shift seleciona vários, Ctrl/Cmd seleciona todos.
- Faixas de tecla/velocidade: barras horizontais com alças de limite
  inferior/superior e fade nas bordas.
- Medidor de nível: barra vertical fina (10 × 154) com gradiente.
- Botões de navegação: anterior/próximo de memória (H/I), EDIT,
  UTILITY, KEYBOARD, OPTION, HELP, ABOUT.

## 5. Telas (o que cada uma mostra)

1. **Principal**: nome do patch + categoria, nível mestre, botões de
   memória, efeitos (MFX/chorus/reverb) liga/desliga, mono/poly,
   legato, portamento, medidor de nível, chave de tons 1–4.
2. **Patch Common**: nome, categoria, level, pan, saída, oitava,
   afinação (grosso/fino), stretch, bend up/down, master tune,
   keyshift, offsets (corte, ressonância, ataque, release, velocidade),
   prioridade, mono/poly, legato, analog feel, portamento.
3. **WG + Pitch (por tom)**: onda L/R com número e nome, ganho, FXM
   (on/cor/depth), tempo sync, atraso do tom, afinação, pitch KF.
4. **TVF (por tom)**: tipo de filtro, corte, ressonância, envelope do
   filtro (gráfico), viés, sensibilidade à velocidade.
5. **TVA (por tom)**: nível, pan, envelope de volume (gráfico),
   envios (seco/chorus/reverb), saída.
6. **LFO 1/2 (por tom)**: forma de onda, taxa, atraso, fade, profundidade
   para pitch/filtro/volume/pan, passos 1–16.
7. **TMT / estrutura**: diagrama dos 4 tons (tipo de estrutura 01–10,
   booster), faixas de tecla e velocidade por tom com fades.
8. **Matriz de controle**: 4 matrizes, cada uma com fonte + 4 destinos
   com sensibilidade.
9. **Efeitos**: seletor de tipo MFX (79 tipos) com painel próprio por
   tipo; chorus (3 modos); reverb (5 modos); roteamento de envios.
10. **Rhythm**: grade de 64 teclas com nome, onda, nível, afinação, pan,
    grupo de mudo e envelope por tecla.
11. **Banco/memória**: grade 128 memórias com nome, categoria e número;
    trocar ordem por arraste; renomear; ler/escrever.
12. **Setup**: tela cheia com afinação mestra, escala por nota, canais
    MIDI e fontes de controle do sistema.

## 6. Adaptação para o Reborn (o que muda)

- O Reborn não tem 4 tons nem 1.083 ondas: a skin JV vira um **modo
  "polifônico"** futuro, não a skin da 303. Para a 303, aproveitar só
  o vocabulário visual (painel preto, campo azul, knob com ponto
  laranja, grupos com colchete) — já é o estilo industrial escuro que
  o Reborn usa.
- Manter a grade de 1580 de largura como referência de proporção
  (16:9 larga), mas o Reborn pode cortar a coluna de navegação de
  396 px quando só houver um instrumento.
- Envelopes: o gráfico de 5 pontos do JV é o modelo para os nossos
  editores de envelope (atualmente só temos sliders); adotar o mesmo
  desenho quando o motor ganhar envelope de filtro/volume.
- Seletor de tons 1–4 vira seletor de instância/parte no Reborn
  multi-instrumento.
- Não copiar: logotipo, nome "JV-1080", imagens de fundo, ícones
  proprietários nem a fonte exata do plugin. Tudo redesenhado.

## 7. Checklist para o `orb-ui-art`

- [ ] Painel preto `#151515` com divisória `#404040` e campo azul
      `#1B2A8C` como tokens de cor.
- [ ] Knob vetorial com ponto laranja + brilho superior.
- [ ] Slider vertical com marcas de escala + campo de valor azul.
- [ ] Grupo com título em colchete (linha + texto centralizado).
- [ ] Editor de envelope de 5 pontos com grade.
- [ ] Grade de memórias 128 com nome + categoria.
- [ ] Layout em 1976 × 1380 com faixas 260 / 1120 / 152.
