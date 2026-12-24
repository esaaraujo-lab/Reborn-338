# SKIN — TB-303 do plugin, ramificada para o Reborn

Especificação para o `orb-ui-art` redesenhar em vetor. Adaptação da interface do
plugin da Roland para o nosso 303 — mesma organização, geometria nossa.
**As imagens PNG da Roland são referência apenas: nunca copiar nenhum arquivo
para o repo.** Tudo aqui é medido do arquivo de interface (`Script.xml`) e das
dimensões das imagens — nenhuma imagem foi reutilizada.

## 1. Caráter visual

- **Dois tons, sem cor quente:** topo prateado claro, área de edição cinza bem
  escuro, quase preto. Nada de vermelho/laranja — o destaque vem do contraste
  prata × preto e dos LEDs.
- Paleta medida no painel-base: prata `#b7b5bb`, prata-claro `#caccd6`, cinza
  escuro `#303030` / `#2e2e2e`, preto `#000000`. Texto escuro sobre prata,
  texto claro sobre escuro.
- Acabamento: painéis planos, cantos retos, botões retangulares com letra
  (A–H) ou símbolo, knobs redondos com indicador de posição.

## 2. Janela e grade

- Janela do plugin: 1600×690 (detalhes fechados) / 1600×1140 (detalhes abertos),
  zoom 25–200% (padrão 62%). **Não copiar as dimensões** — nosso 303 vive num
  painel de 518×115 por instância no rack; usar a grade abaixo como proporção.
- Grade do plugin (origem no canto superior esquerdo, em px, base 1600×1140):
  - Faixa de som: y 0–200 (onda, afinação, 6 knobs de filtro, volume).
  - Faixa de sequência: y 200–390 (variações, shuffle/escala/modo, displays,
    teclado de preview, botões de aleatório).
  - Faixa de edição: y 690–1140 (grade de passos, teclado de edição).
  - Painel de detalhes: 511×145 no canto superior direito (x 1080–1591, y 0–145),
    abre/fecha com o botão PANEL.

## 3. Controles — tipo, tamanho, posição (base 1600×1140)

Knobs são sprites de 61 estados (giro ~270°): grande 86×86, médio 60×60,
pequeno 48×48. Seletores de 8 estados, 86×86.

**Fileira de som (knobs médios 60×60, y=54, passo horizontal 103):**

| x | Controle |
|---|---|
| 165 | Seletor de onda (slider vertical pequeno) |
| 474 | Afinação (TUNING) |
| 577 | Corte do filtro |
| 680 | Ressonância |
| 783 | Modulação do envelope |
| 886 | Decaimento |
| 989 | Accent |
| 1442 | Volume (knob grande 86×86, y=215) |

**Sequência:**

| Posição | Controle |
|---|---|
| (314,215) | SHUFFLE, knob grande 86×86 |
| (447,215) | SCALE, seletor 86×86 (4 posições) |
| (580,215) | PLAY MODE, seletor 86×86 (5 posições) |
| (33–222, 241 e 276) | Variações 1–8, botões 366×33 em duas fileiras de 4, com letras A–H; a variação em execução pisca |
| (755,220) e (755,279) | Displays de pattern (linha de cima) e patch (linha de baixo), 225×42, com setas anterior/próximo ao lado |
| (755,325) e (755,333) | Medidor de nível, duas barras 337×8 |
| (362,391) | Teclado de preview 688×204 |
| (1070,373) | Display de escala 329×74 |
| (1083,523) / (1169,523) | Accent e Slide do preview (botões verticais) |
| (1255,523) / (1341,523) | Oitava − / + do preview |
| (67,492) | RUN/STOP, botão grande |
| (81,425) | Trava de posição com a DAW |
| (247,425) | Teclado liga/desliga (notas tocam × notas trocam variação) |
| (1454,425) | GENERATE; (1440,524) MODIFY (botões de aleatório) |
| (142, 849/879/909/939) | Barras de taxa do aleatório (nota, gate, acento, slide), 140×16, com liga/desliga em x=105 |

**Painel de detalhes (511×145, relativo a (1080,0), knobs pequenos 48×48):**

| Posição relativa | Controle |
|---|---|
| (0,60) | VCF TRIM |
| (76,28) | MASTER TUNE |
| (76,89) | CONDITION |
| (166,28) | DRIVE TYPE (seletor, com rótulo curto ao lado: OD/DS/MT/FZ/DRV/COMP) |
| (283,28) | DRIVE TONE |
| (352,28) | DRIVE DEPTH |
| (166,89) | DELAY TYPE (rótulo curto: DLY/PAN/CH1/CH2/FL/DL+CH) |
| (283,89) | DELAY TIME (com SYNC ligado mostra o valor rítmico; desligado, só o knob) |
| (352,89) | DELAY LEVEL |
| (443,89) | TEMPO SYNC (chave) |

**Edição (faixa inferior, y 690–1140):**

| Posição | Controle |
|---|---|
| (44–315, 698 e 733) | Seleção da variação em edição (A–H + CURRENT) |
| (521,725) | Grade de passos 1024×287 (linha do baixo arrastável) |
| (591,697) / (655,697) | ROTATE − / + |
| (847,697) / (911,697) | TRANSPOSE − / + |
| (1423,697) / (1487,697) | LAST STEP − / + |
| (25,1016) | Teclado de edição / SCALE SETTING 1548×103 |

## 4. O que adaptar (não copiar)

1. **Escala:** o plugin é uma janela grande (1600 px); nosso 303 é um módulo de
   rack. Manter a ordem — som em cima, sequência no meio, edição embaixo,
   detalhes no canto superior direito — e re-mapear para a nossa grade.
2. **Detalhes recolhíveis:** o painel de detalhes (afinação geral, condição,
   saturação, atraso) abre/fecha; no nosso rack, vira a seção expansível do 303.
3. **Variações A–H sempre visíveis**, com a em execução piscando — nosso painel
   hoje não mostra as 8 variações.
4. **Displays de pattern/patch + setas** no lugar do nosso seletor numérico.
5. **Medidor de nível** em duas barras finas sob os displays.
6. **Teclado de preview** com accent/slide/oitava ao lado — hoje não existe no
   nosso 303.
7. Não trazer: janela de autenticação, Memory Select (nossa gestão de bancos é
   outra), nem o estilo de botão com sombra pesada do plugin — usar o nosso
   sistema de botões do rack.
