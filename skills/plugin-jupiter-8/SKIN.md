# SKIN.md — Skin ramificada do JUPITER-8 para o Reborn

Especificação para o `orb-ui-art` redesenhar em **vetor (SVG)** a pele do
JUPITER-8 adaptada ao Reborn. Os PNGs da Roland em
`~/workspace/tools/roland-vst3/JUPITER-8/Script/` são **referência apenas —
nunca copiar para o repo** (nem pixels, nem arquivos). Tudo abaixo foi medido
na Script UI (`Script.xml` + `ScriptEdit.xml`) e nos fundos `pnOriginal.png` /
`pnPatch.png`.

## 1. Canvas e escala

- Painel de edição: **3940 × 1800 px** (coordenadas da Script UI, origem no
  canto superior esquerdo).
- Área útil interna: **3780 × 1680**, origem em (80, 60).
- Faixa de cabeçalho acima do painel: o painel começa em y = 204 na janela.
- Zoom da janela: 12–200%.
- Para o Reborn: usar o canvas como referência proporcional — dividir todas
  as coordenadas por 2 para trabalhar em 1970 × 900, ou manter 3940 × 1800 e
  escalar por SVG. Manter a proporção 3940:1800 (≈ 2,19:1).

## 2. Paleta (medida nos fundos)

| Papel | Cor medida | Uso |
|---|---|---|
| Fundo do painel | #2A2A2A – #303030 (grafite escuro) | base de todas as seções |
| Faixa superior / divisórias | #363636 – #373737 | separadores entre seções |
| Texto e etiquetas | branco/cinza claro sobre grafite | etiquetas dos controles |
| Acento principal | laranja, matiz ≈ 19° (saturação alta) | o laranja clássico do hardware: faixas de seção, marcadores, LED |
| Teclas brancas | #E0E0E0 | teclado |
| Teclas pretas | #000000 | teclado |
| Fundo do teclado | #131313 – #242424 | área do teclado |
| Botões | 7 cores: azul, verde, marinho, laranja, pálido, branco, amarelo | seletores de modo/alcance; cada cor tem variante "acesa" (U) |
| LED do LFO | vermelho | pisca no ritmo do LFO |

Regra de adaptação ao Reborn: manter o grafite escuro + laranja como identidade
do instrumento (é o que distingue o Júpiter do 303/808/909 no rack), mas seguir
o sistema de tipografia e grade do `orb-ui-art` — não importar a fonte Roboto
da Roland; usar a fonte do Reborn.

## 3. Zonas do painel (layout JUPITER-8, origem 80,60)

Fileira principal de controles (y ≈ 512–700 na área interna):

| Zona | X (área interna) | Conteúdo |
|---|---|---|
| LFO | 36–300 | LED, slider de delay, knob de onda, key-trig, trig-env |
| Modulador VCO | 400–600 | sliders LFO-mod / ENV-mod, seletor VCO-1/VCO-2 |
| VCO-1 | 650–1250 | PWM, fonte de PWM, cross-mod, oitava, onda |
| VCO-2 | 1300–1800 | low-freq, sync, oitava, sub, fine, onda |
| Mixer | 1900–2030 | knobs VCO-1 / VCO-2 |
| Filtro | 2035–2700 | HPF, VCF, ressonância, slope, env-mod, fonte, LFO-mod, key-follow |
| VCA | 2770–3050 | nível, LFO-mod, tone, vel-sens |
| ENV-1 | 3055–3320 | ADSR em 4 sliders + key-follow |
| ENV-2 | 3404–3700 | ADSR em 4 sliders + key-follow |

Fileira inferior (y ≈ 819–1022): portamento (x 34–401), assign
MONO/UNI/POLY-1/POLY-2 (x 404–843), arpejador — 4 botões de alcance + 4 de
modo (x 865–1450), key hold + octave shift (x 1449–1715), CIRCUIT MOD
(x ≈ 1785), faixa de patch/nome e botões (x 1922–3401).

Faixa mais inferior (y ≈ 1153–1664): bend/mod sens à esquerda
(x 17–514: chaves de bend por VCO, alcance, ganho, 4 sliders de sensibilidade)
e **teclado** à direita (x 517–3397, 2880 × 509).

Faixa superior (y ≈ 0–314): CONDITION e TUNE no topo direito
(x ≈ 2525 e 2673).

Efeitos (canto inferior direito da fileira principal, x ≈ 3423–3750,
y ≈ 1248–1560): três colunas — EFFECT (tipo, controle, nível), DELAY
(tipo, nível) e REVERB (tipo, tempo, nível) — cada coluna com um pequeno
display de texto (95 × 28) mostrando o tipo selecionado.

## 4. Controles — geometria medida

| Tipo | Tamanho (px) | Comportamento |
|---|---|---|
| Knob grande (`knL`) | 69 × 69 por quadro, sprite 6969 × 69 com 101 quadros | giro 120°–270°, 101 estados; variantes azul, verde e amarelo para destaque |
| Knob pequeno (`knS`) | 49 × 49 por quadro, sprite 4949 × 49 com 101 quadros | mesmo giro, 101 estados |
| Slider grande (`slL`) | trilho 59 × 177 (vertical) | arraste vertical; capa 59 × 52 |
| Slider pequeno (`slS`) | trilho 31 × 142/160 | capa 31 × 52 |
| Botão 4 estados (`bt4*`) | sprite 268 × 101, 4 estados lado a lado (67 × 101 cada) | cores: azul, verde, marinho, laranja, pálido, branco, amarelo; variante U = aceso |
| Toggle 2/3 estados | `knToggle2` (2 estados), `knToggle3` (3 estados) | seletores rotativos de 2–3 posições (ex.: slope, fonte de PWM) |
| Botão trava (latch) | — | modo de arpejo, assign, key hold, tempo sync |
| LED do LFO | 31 × 31, sprite 744 × 31 com 24 quadros | anima no ritmo do LFO (vermelho) |
| Display de texto | 95 × 28 (efeitos), 113 × 24 (layout SYSTEM-8) | mostra o tipo selecionado (ex.: nome do efeito) |
| Nome do patch | 557 × 103 | campo editável na faixa inferior |
| Teclado | 2880 × 509 | clique toca; altura do clique = velocidade (alto = suave, baixo = forte); roda do mouse muda a oitava |

Em vetor: knobs viram círculo + marcador radial com rotação por valor
(101 passos → mapear 0–100%); sliders viram trilho + capa retangular;
botões de 4 estados viram 4 células com a cor da família e estado aceso
preenchido; o LED vira círculo com 24 níveis de brilho (ou 2 estados:
aceso/apagado com pulsação).

## 5. Segundo layout (SYSTEM-8)

O plugin tem um segundo arranjo dos **mesmos controles** na grade do hardware
SYSTEM-8: tudo em knobs (sem sliders longos), 3 fileiras de knobs
(y ≈ 447/584/721) + envelopes em sliders verticais 59 × 214 + arpejador
compacto. Para o Reborn, o layout JUPITER-8 (seção 3) é o principal; o layout
SYSTEM-8 serve como variante compacta se o rack precisar de grade uniforme —
não desenhar os dois, escolher um por instrumento.

## 6. Telas além do painel

- **BROWSE**: lista de patches (banco / nome / avaliação / nota), filtro por
  texto, ordenação por coluna, lista de bancos à esquerda (multisseleção).
  Fundo `pnPatch.png` (3228 × 1436, grafite #312C2C).
- **TWEAK**: painel compacto com 8 controles — VCF (corte/ressonância), VCA
  (nível), delay/chorus, reverb e ADSR do amp. É o "modo rápido" do
  instrumento; no Reborn pode virar a vista resumida do instrumento.
- **Cabeçalho**: banco/patch, avaliação (estrelas), nota, undo/redo,
  anterior/próximo, medidor de saída em 3 modos (barras digitais, agulha
  analógica, osciloscópio), botões PLUG-OUT/SEND/GET (só fazem sentido com o
  hardware — **não** incluir no Reborn), EDIT/BROWSE, gerenciador, menu.
- **Gerenciador de patches**: vistas de detalhes e de lista, 64 patches por
  banco, importar/exportar, escrever patch, avaliação e nota por patch.

## 7. O que adaptar (e o que descartar)

Manter:
- Painel grafite escuro + laranja; fileira de controles na ordem
  LFO → VCO-1 → VCO-2 → mixer → HPF/VCF → VCA → ENV-1 → ENV-2 → efeitos.
- Knobs grandes para corte/ressonância/níveis; sliders verticais para ADSR.
- LED do LFO, displays de tipo de efeito, teclado com velocidade por altura.
- TWEAK como vista resumida.

Descartar / não trazer:
- Tudo que é PLUG-OUT/SYSTEM-8 (SEND/GET, autenticação, MIDI do hardware).
- Os PNGs da Roland (referência apenas).
- Fonte Roboto (usar a fonte do Reborn).
- Botões de menu do plugin (About/Setup/Auth) — o Reborn tem os seus.

## 8. Referências de arquivos (privados, não copiar)

- `~/workspace/tools/roland-vst3/JUPITER-8/Script/ScriptEdit.xml` — geometria
  completa (posições de todos os 169 controles).
- `~/workspace/tools/roland-vst3/JUPITER-8/Script/pnOriginal.png` — fundo do
  painel (3940 × 1800) para conferir cores e proporções.
- `~/workspace/tools/roland-vst3/JUPITER-8/Script/pnPatch.png` — fundo da
  tela de patches.
- `~/workspace/tools/roland-vst3/JUPITER-8/Script/knL.png`, `knS.png`,
  `slL.png`, `slS.png`, `bt4Orange.png`, `lfoLedRed.png` — sprites medidos.
- `kb.png` (teclado) não foi baixado com sucesso (arquivo vazio) — geometria
  do teclado já está na seção 4; re-baixar se o `orb-ui-art` precisar da
  referência visual das teclas.
