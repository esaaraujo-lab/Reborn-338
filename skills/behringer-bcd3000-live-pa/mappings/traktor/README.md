# Traktor — `.tsi` do Elton

- `Behringer_-_BCD3000.tsi` — o arquivo original (Generic MIDI 1.2.0,
  C7414, era Traktor 3 LE, vinha no CD do aparelho). Nao mexer.
- `BCD3000-Traktor-v2.tsi` — a versao atualizada, gerada por
  `scripts/build_tsi_v2.py` a partir do original. Importar esta.
- `bcd3000-traktor-tsi-decodificado.csv` / `.json` — as 131 entradas do
  original decodificadas (95 IN + 36 OUT), pareadas corretamente por
  `midi_idx` (ver `scripts/parse_tsi.py`). A primeira decodificacao,
  por posicao na lista, estava errada.
- `bcd3000-traktor-tsi-v2-decodificado.csv` / `.json` — as 141 entradas
  da v2 decodificadas do mesmo jeito, para conferir o que mudou.

## Como importar

Traktor → Preferences → Controller Manager → Add → Import → escolher o
`BCD3000-Traktor-v2.tsi`. Audio: BCD3000 (4 In, 4 Out), Master 1–2,
Monitor 3–4, 44,1 kHz. Manter o original guardado: se alguma coisa da
v2 se comportar estranho, voltar para ele e avisar qual linha.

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

## Funcoes novas (segurar FX On = shift)

Segurar o botao FX On e apertar outro botao, sem soltar o FX On:

- Search << / >> → Load Previous / Next (2177/2176), por deck.
- Set Cue → Loop In (2392), Reloop → Loop Out (2393), por deck.
- Sync → Flux On (2350), por deck.

Sem segurar o FX On, esses botoes fazem o que sempre fizeram (Seek,
Monitor Cue, Loop Size, Sync). Os LEDs sao os mesmos 25 do original;
as funcoes novas nao ganharam LED porque nao sobrou nenhum livre.

## Conferir depois de importar

No Controller Manager, abrir o device BCD3000 v2 e olhar as colunas
Assignment e Modifier de algumas linhas:

- Jog A/B tem que mostrar Jog Turn (120), nao um numero sem nome.
- FX Data 1–4 tem que mostrar Knob 1/2/3 e Dry/Wet.
- As 10 linhas novas (Load, Loop In/Out, Flux) tem que mostrar
  Modifier 2 = 1 na condicao; sem isso elas disparam junto com a
  funcao normal do botao. Se alguma disparar junto, apagar so ela
  no Controller Manager e avisar.
- Ext In A/B tem que mostrar Deck Flavor (2302).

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
