# SKIN.md — Pele ramificada do TR-808 para o Reborn

> Especificação para o `orb-ui-art` redesenhar em vetor. Adaptação da pele
> moderna do plugin TR-808 da Roland para o Reborn — layout, cores,
> controles e geometria medidos na Script UI do plugin. As imagens PNG da
> Roland são REFERÊNCIA apenas: nunca copiar para o repo, nunca redistribuir.
> Medidas em pixels do espaço do plugin (base 1600); o redesenho em vetor
> deve preservar proporções, não copiar os bitmaps.

## 1. Princípio da adaptação

O plugin é uma janela própria escura (1600×940); o Reborn é um rack claro
com fileiras de 115 px de altura. A pele ramificada mantém a **identidade
visual do plugin** (fundo escuro grafite, botões de giro brancos/laranja,
botões de passo coloridos, variações A–H em verde/vermelho) e a **geometria
do Reborn** (fileira de 518×115 por instrumento, fileiras empilhadas,
madeira nas laterais). Ou seja: cores e controles do plugin, formato do
Reborn. Onde os dois conflitam, o formato do Reborn vence e a cor do plugin
vence.

## 2. Paleta (medida nos painéis do plugin)

| Uso | Cor | Nota |
|---|---|---|
| Fundo do painel | `#1D1E1E`–`#232424` (granulado sutil) | quase preto, não preto chapado; `#000000` só nas margens |
| Texto principal | branco `#FFFFFF` | etiquetas das vozes e valores |
| Texto secundário | cinza claro `#B8B8B8` | legendas pequenas |
| Botão de giro grande | branco com marcador laranja | `knobWhite` / `knobOrange` |
| Botão de giro médio | branco | `knobM` |
| Botão de giro pequeno | branco | `knobS` |
| Botão de giro de 11 passos | branco, 11 posições | `knob11steps` (para seletores) |
| Botão de giro grande de edição | branco, maior | `knobL` |
| Variação ativa | verde | botões A–H (`buttonGreen*`) |
| Variação a gravar / corrente | vermelho | botões A–H (`buttonRed*`, `buttonRedCur`) |
| Passo aceso (fraco) | branco suave | passo com batida fraca |
| Passo aceso (flam) | amarelo | passo com flam |
| Passo aceso (sub-passo duplo) | azul claro | |
| Passo aceso (sub-passo tercina) | verde | |
| Passo aceso (sub-passo quádruplo) | azul escuro | |
| Passo aceso (normal) | laranja | `buttonStepOrange` / `buttonStepLightorange` |
| Passo aceso (branco) | branco | `buttonStepWhite` |
| Botão iniciar | vermelho | `buttonStart` |
| Mostrador (LCD) | fundo escuro, texto claro | `displayNote` |
| Acento total | laranja | linha própria no topo da grade |

Cores dos LEDs dos sliders por voz (12 cores, 0–11): o plugin deixa cada
voz com a sua cor. Na pele do Reborn, usar: BD vermelho, SD laranja,
LT/MT/HT amarelo, RS rosa, HC verde, CH ciano, OH azul, CY violeta,
CB branco. (A atribuição exata por voz é configurável no plugin; a lista
acima é a proposta para o Reborn.)

## 3. Geometria — janela do plugin (referência)

| Tela | Tamanho (px) |
|---|---|
| Principal expandida | 1600 × 940 |
| Principal compacta | 1600 × 596 |
| Edição de pattern | 1600 × 604 (painel) / 1600 × 1170 (janela) |
| Lista de memórias (modal) | 1328 × 1060 |
| Escala (painel auxiliar) | 1024 × 1748 |

O layout compacto encolhe tudo que não é botão/controle; o original mostra
tudo. Zoom arrastando o canto inferior direito — no Reborn, o zoom é o da
janela do app, não um controle próprio.

## 4. Geometria — fileira do 808 no Reborn (onde a pele pousa)

A fileira atual do Reborn (`assets/ui/layout.tsv`): painel 518×115 em
(90,395) no rack de 624×740. Botões 13×13, passo de 22 px entre vozes,
três fileiras de controles:

| Fileira | y | Controles |
|---|---|---|
| 1 (vermelha) | 404 | nível de cada voz |
| 2 (branca) | 426 | tom / afinação |
| 3 (branca) | 449 | decaimento / snappy |
| chaves | 450 | seletores de slot (LT/LC, MT/MC, HT/HC, RS/CL, CP/MA) |

Colunas (x do centro do botão, passo 22): AC 104, BD 126, SD 148, LT 170,
MT 192, HT 214, RS 236, CP 258, CB 280, CY 302, OH 324, CH 346. Botão de
virar (flip) em (102, 425.5), 17×14. LEDs de mudo/solo 7×7 ao lado de cada
coluna (x +14.5, y 403 e 410).

**Adaptação proposta (a desenhar em vetor):**

1. Manter a grade 12 colunas × 3 fileiras e o passo de 22 px — é a
   identidade do rack do Reborn.
2. Trocar o fundo claro da fileira pelo grafite do plugin (`#202121` com
   granulado sutil), com as etiquetas das vozes em branco.
3. Botões de giro: redesenhar em vetor no desenho do plugin — corpo branco,
   marcador laranja, 65 quadros de rotação (o plugin usa tiras de 65
   quadros: grande 8710×134, médio 5980×92, pequeno 3250×50). No vetor,
   um arco de 270° com o marcador girando; o tamanho em tela continua
   13×13 na fileira do rack.
4. Nível em vermelho (fileira 1), tom/afinação/decaimento em branco
   (fileiras 2–3), como hoje — mas no desenho do plugin, não no desenho
   atual do Reborn.
5. Chaves de slot: redesenhar como as do plugin (11×17, duas posições).
6. Mudo/solo: LEDs 7×7, mudo vermelho, solo amarelo.
7. Acento total: manter o botão vermelho AC na primeira coluna.

## 5. Grade de passos (tela de edição — nova no Reborn)

O plugin tem uma tela própria de edição de pattern; o Reborn hoje edita os
passos nos botões da fileira. A pele ramificada especifica a grade como
**painel expansível** abaixo da fileira, nas proporções do painel de edição
do plugin (1600×604 → proporção 2,65:1; no rack, 518×195):

- 12 linhas (acento total no topo + 11 vozes na ordem BD, SD, LT, MT, HT,
  RS, HC, CH, OH, CY, CB) × 16 colunas de passos.
- Botão de passo 48×48 no espaço do plugin (22 quadros de animação);
  no vetor, quadrado com canto levemente arredondado, aceso conforme §2.
- Listras verticais de fundo a cada 4 passos (intervalo de semínima).
- Coluna da esquerda com o nome da voz + botões M (mudo) e S (solo) por voz.
- Indicador de variação por voz (A–H) na linha de cada voz.
- Controles no topo da grade: escala, último passo, fraco, flam (+ tipo),
  sub-passo (+ tipo), shuffle por voz (slider vertical por voz).
- O passo que está a tocar acende em branco.

## 6. Mostrador e medidor

- Mostrador de duas linhas (banco na linha de cima; pattern e kit nas de
  baixo), fundo escuro, texto claro — no Reborn, vai no painel de transporte
  ou acima da fileira do 808, com a mesma tipografia sem serifa do plugin.
- Medidor de nível de saída: barra horizontal fina (o plugin usa uma tira
  de 249×3 px como base do medidor); no Reborn, barra vertical no mixer.

## 7. Botões de transporte e variação

- Variação A–H: botões 48×132 no plugin (tira de 3 estados: apagado, verde,
  vermelho). No Reborn, fileira de 8 botões pequenos sob a grade; o que
  está a tocar pisca; Shift+clique seleciona várias.
- Iniciar/parar: botão grande vermelho (134×192 no plugin → 17×14 na
  fileira do rack, ou botão próprio no transporte).
- Editar / Lista / Escrever: botões de ação 48×88 no plugin; no Reborn,
  botões de texto no cabeçalho da grade.

## 8. Lista de memórias (bancos)

Janela modal 1328×1060 no plugin: nome do banco, lista de 128 patterns e
128 kits, botões ler/escrever/renomear/novo/apagar, importar/exportar
banco. No Reborn, adaptar como painel lateral ou diálogo próprio, com a
mesma pele escura e os mesmos botões — sem copiar o bitmap de fundo.

## 9. O que NÃO copiar

- Nenhum PNG da Roland vai para o repo — tudo é redesenhado em vetor a
  partir das medidas desta especificação.
- Não copiar o logótipo nem o nome "TR-808" como marca no painel do
  Reborn; a fileira continua a chamar-se 808 como hoje.
- Não copiar o layout de janela própria 1600×940 — o Reborn é um rack;
  a pele pousa na fileira de 518×115 e no painel de grade expansível.
- Não copiar os textos do manual; as etiquetas seguem os nomes que o
  Reborn já usa (BD, SD, LT, MT, HT, RS, CP, CB, CY, OH, CH, AC).

## 10. Checklist de implementação (para a frente de UI)

1. [ ] Fundo grafite `#202121` na fileira do 808 + etiquetas brancas.
2. [ ] Botões de giro em vetor (branco/laranja, 270°, 3 tamanhos).
3. [ ] Chaves de slot redesenhadas (11×17).
4. [ ] LEDs de mudo/solo por voz (7×7).
5. [ ] Grade de passos expansível 12×16 com cores de flam/sub-passo/fraco.
6. [ ] Indicador de variação por voz na grade.
7. [ ] Mostrador de banco/pattern/kit + medidor de nível.
8. [ ] Botões A–H com estados verde/vermelho.
9. [ ] Painel de lista de memórias (bancos) na pele escura.
10. [ ] Revisão visual contra esta especificação (sem comparar com os PNGs
    da Roland lado a lado no repo — a referência fica fora do repo).
