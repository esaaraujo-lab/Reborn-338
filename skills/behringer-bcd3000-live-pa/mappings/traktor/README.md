# Traktor — `.tsi` do Elton

- `Behringer_-_BCD3000.tsi` — o arquivo original (Generic MIDI 1.2.0,
  C7414, era Traktor 3 LE, vinha no CD do aparelho). Nao mexer.
- `BCD3000-Traktor-v2.tsi` — a primeira versão atualizada, gerada por
  `scripts/build_tsi_v2.py` a partir do original. Superada pela v3.
- `BCD3000-Traktor-v3.tsi` — a v2 com os LEDs corrigidos, gerada por
  `scripts/build_tsi_v3.py`. Superada pela v4.
- `BCD3000-Traktor-v4.tsi` — a versão atual, gerada por
  `scripts/build_tsi_v4.py`: a v3 com navegação no browser (ver
  abaixo). Importar esta.
- `bcd3000-traktor-tsi-decodificado.csv` / `.json` — as 131 entradas do
  original decodificadas (95 IN + 36 OUT), pareadas corretamente por
  `midi_idx` (ver `scripts/parse_tsi.py`). A primeira decodificacao,
  por posicao na lista, estava errada.
- `bcd3000-traktor-tsi-v2-decodificado.csv` / `.json` — as 141 entradas
  da v2 decodificadas do mesmo jeito, para conferir o que mudou.
- `bcd3000-traktor-tsi-v3-decodificado.csv` / `.json` — as 139 entradas
  da v3 (105 IN + 34 OUT).
- `bcd3000-traktor-tsi-v4-decodificado.csv` / `.json` — as 141 entradas
  da v4 (107 IN + 34 OUT).

## Como importar

Traktor → Preferences → Controller Manager → Add → Import → escolher o
`BCD3000-Traktor-v4.tsi`. Audio: BCD3000 (4 In, 4 Out), Master 1–2,
Monitor 3–4, 44,1 kHz. Manter o original guardado: se alguma coisa da
v4 se comportar estranho, voltar para ele e avisar qual linha.

## O que a v2 muda

Os 56 comandos da era Traktor 3 LE que nao existem nas tabelas modernas
(129, 225, 330–332, 340–347, 350–355, 360) viraram os equivalentes
atuais. So o comando muda; endereco MIDI, deck, condicoes de Modifier
e o resto ficam iguais:

- Jog Turn 225 → 120 (o Jog Touch 2187 ja estava certo).
- Ext In A/B 129 → 2302 Deck Flavor (troca Track/Remix/Stem/Live Input).
- FX Data 1–4 → Knob 1/2/3 (366–368) + Dry/Wet (365), nas duas unidades.
- FX On 347 → 369 FX Unit On.
- FX ▲/▼ 345/346 → 362 Effect 1 Selector, Inc/Dec.
- Action/Tap 344 → 2240 Beat Tap.
- FX Data 2/3/4 com FX On solto 330–332 → 362/363/364 Effect 1/2/3
  Selector (inferencia — conferir no Controller Manager).
- FX ▼/▲/Tap com FX On segurado 353/354/355 → 2380 Beatjump Dec/Inc
  e 2313 Quantize On.

A traducao dos FX e inferencia a partir do proprio arquivo (o original
nao diz o nome do comando, so o numero). Se um knob fizer a coisa
errada no Traktor, o numero certo esta no CSV da v2: e a linha que tem
aquele CC e aquele Modifier.

## O que a v3 muda (LEDs)

A v3 não muda nenhum IN: são os mesmos 105 da v2. Só os OUTs (LEDs):

- Os LEDs do FX ▲/▼ (CC 4/5) eram comandados por Effect Selector
  (362) e Beatjump (2380). O OUT de um comando seletor no Traktor
  devolve a posição da seleção (índice do efeito / tamanho do salto),
  não o estado do botão: o LED ficava aceso ou apagado conforme o
  efeito selecionado, sem relação com o botão. Na v3 os 4 OUTs de
  cada um desses LEDs viraram 2 OUTs com FX Unit On (369), iguais
  aos do LED do FX On (CC 6): o trio FX ▲/▼/On acende junto quando
  a unidade de FX está ligada e apaga quando está desligada. O botão
  continua trocando o efeito mesmo com a unidade desligada, só sem
  acender o LED.
- O Flux On (2350), que é toggle, ganhou LED: o LED do Sync
  (CC 20/12) agora segue também o Flux — acende com Sync ou com Flux.
- Load Prev/Next e Loop In/Out não ganharam LED porque os botões
  Search, Set Cue e Reloop não têm LED físico na BCD3000. O LED do
  Loop (CC 21/13) continua seguindo o Loop Active.
- Os outros 21 LEDs não mudaram: Play/Cue/Sync/Kill/Loop/Key/
  Jog Touch/Cue Select seguem o estado liga/desliga da função, como
  no original. Os LEDs do Ext In (CC 7/8) seguem o Deck Flavor:
  apagados em Track, acesos em Live Input; em Stem acendem também,
  porque o Traktor devolve o índice da seleção (0–3) escalado.

## O que a v4 muda (browser)

Segurar o FX On e girar um jog, sem soltar o FX On:

- **Jog A → rola a lista de músicas** (Browser List Select, 3200).
  Devagar anda uma por uma; girando rápido anda mais, porque o jog
  manda passos maiores com a aceleração.
- **Jog B → navega nas pastas** (Browser Tree Select, 3328). Muda a
  pasta/playlist selecionada na árvore da esquerda e a lista mostra
  as músicas dela.
- **Search << / >> → carrega a música selecionada** (Load Selected,
  3076): Search do lado A carrega no deck A, do lado B no deck B.

O Load Prev/Next da v2 virou Load Selected: com o Browse, o certo é
rolar até a música e carregar a selecionada, em vez de carregar a
próxima da lista sem ver. Sem segurar o FX On, os jogs fazem o que
sempre fizeram (Jog Turn / scratch) e o Search faz Seek. Para o jog
não fazer as duas coisas ao mesmo tempo, o Jog Turn só dispara com
o Modifier 2 em 0.

## Funcoes novas (segurar FX On = shift)

Segurar o botao FX On e apertar outro botao, sem soltar o FX On:

- Jog A → Browser List Select (rola a lista); Jog B → Browser Tree
  Select (navega nas pastas).
- Search << / >> → Load Selected (3076), por deck.
- Set Cue → Loop In (2392), Reloop → Loop Out (2393), por deck.
- Sync → Flux On (2350), por deck.

Sem segurar o FX On, esses botoes fazem o que sempre fizeram (Jog
Turn, Seek, Monitor Cue, Loop Size, Sync). Os LEDs sao os mesmos 25
do original; as funcoes novas nao ganharam LED porque nao sobrou
nenhum livre.

## Conferir depois de importar

No Controller Manager, abrir o device BCD3000 v4 e olhar as colunas
Assignment e Modifier de algumas linhas:

- Jog A/B tem que mostrar Jog Turn (120), nao um numero sem nome.
- FX Data 1–4 tem que mostrar Knob 1/2/3 e Dry/Wet.
- As 10 linhas novas (Load, Loop In/Out, Flux) tem que mostrar
  Modifier 2 = 1 na condicao; sem isso elas disparam junto com a
  funcao normal do botao. Se alguma disparar junto, apagar so ela
  no Controller Manager e avisar.
- Ext In A/B tem que mostrar Deck Flavor (2302).
- Browser: segurar FX On e girar o jog A tem que rolar a lista de
  músicas; girar o jog B tem que mudar a pasta na árvore. Se girar o
  jog com o FX On segurado e a música buscar junto (o Jog Turn
  disparando junto), a trava Modifier 2 = 0 não foi respeitada —
  avisar. Se a lista não rolar, olhar a coluna Assignment das linhas
  Browser List/Tree Select: tem que ser Global. Se rolar rápido
  demais, baixar a sensibilidade dessas duas linhas no Controller
  Manager.
- LEDs: apertar FX On tem que acender juntos os LEDs do FX ▲, FX ▼
  e FX On; apertar de novo apaga os tres. Segurar FX On e apertar
  Sync tem que acender o LED do Sync (Flux ligado); apertar de novo
  apaga. Se um LED ficar aceso parado ou nao acompanhar o botao,
  anotar qual CC (o numero do LED) e o que ele faz de errado.

## Firmware e sonda

Nao existe firmware atualizavel para a BCD3000, nem ferramenta de
flash, nem versao documentada — ver
`references/bcd3000-firmware-drivers.md`. O mapa MIDI e fixo no
hardware. O que da para fazer com ela ligada e rodar
`scripts/bcd3000_probe.py` no Mac (ver o cabecalho do script): ele
lista as portas, manda CC 99/100, mostra tudo que o aparelho envia
ao vivo e testa os 25 LEDs um por um. Nao e backup de firmware; e o
dump do estado ao vivo + a prova de que cada controle manda o que o
mapa diz. CC 99 e CC 100 nunca podem estar num `.tsi`: o app tem que
envia-los.
