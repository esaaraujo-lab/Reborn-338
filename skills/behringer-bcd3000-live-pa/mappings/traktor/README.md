# Traktor — `.tsi` do Elton

- `Behringer_-_BCD3000.tsi` — o arquivo original (Generic MIDI 1.2.0,
  C7414, era Traktor 3 LE, vinha no CD do aparelho).
- `bcd3000-traktor-tsi-decodificado.csv` / `.json` — as 131 entradas
  decodificadas (95 IN + 36 OUT), pareadas corretamente por `midi_idx`
  (ver `scripts/parse_tsi.py`). A primeira decodificação, por posição na
  lista, estava errada.

## Como importar

Traktor → Preferences → Controller Manager → Add → Import → escolher o
`.tsi`. Áudio: BCD3000 (4 In, 4 Out), Master 1–2, Monitor 3–4, 44,1 kHz.

## Cobertura

20 de 20 CCs, 37 de 37 notas e 25 de 25 LEDs têm linha no arquivo. Nesse
sentido ele já é completo. O que falta está em
`references/bcd3000-firmware-drivers.md`:

- 56 linhas (43%) usam IDs de comando da era Traktor 3 LE que não existem
  nas tabelas modernas (340–347, 350–355, 360, 330–332, 225, 129). Por
  contexto são os knobs/botões das FX Units 1 e 2, o Jog Turn e o seletor
  de entrada — mas isso é inferência, não fato. Importar no Traktor Pro 3/4
  pode ignorar ou quebrar silenciosamente essas linhas de FX.
- Não há Load/navegação do browser, hotcues, Flux, Quantize, Key Adjust,
  Loop In/Out nem Beatjump. Proposta de IDs modernos no documento citado.
- Set Cue mapeia para Monitor Cue On (PFL), não para marcar cue point.
- CC 99 e CC 100 nunca podem estar num `.tsi`: o app tem que enviá-los.
