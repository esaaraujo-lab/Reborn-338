# Serato DJ Pro — BCD3000

- `BCD3000.xml` — mapa no formato XML do Serato: `<midi>` com uma lista de
  `<control channel="1" event_type="..." control="...">`, cada um com
  `<userio event="click">` (entrada) e `<userio event="output">` (LED).

## Como instalar

Copiar `BCD3000.xml` para `Música/_Serato_/MIDI/Xml/` (Mac:
`~/Music/_Serato_/MIDI/Xml/`). Abrir o Serato, ir em Setup → MIDI e
carregar o mapa. **Deixar o arquivo como somente leitura** depois de
carregar: se clicar em Save no painel MIDI, o Serato reescreve o XML e
desfaz o código de jog/modifier (dica do DJ TechTools).

## O que está mapeado

- Transporte: Play (`<play>`), Cue (`<cue>`), Sync (`<sync>`), Bend
  (`<pitch_bend>`), Tempo (`<pitch>`), Set Cue como hotcue 1
  (`<cue_point slot_id="0">` com LED por `<cue_point_set>`), Set Loop
  (`<auto_loop_enable>`), Scratch (`<platter_touch>`), jogs
  (`<platter_move>` com `Relative Binary Offset`, range 1536).
- Mixer: volume, crossfader, gain, EQ low/mid/high, Phones Mix.
- FX: FX On (`<djfx_enable>`). Key (`<key_lock>`), Tap (`<tap>`),
  Cue Select A/B como cue do deck.
- LEDs: Play/Cue/Sync/Scratch/Loop/FX com saída em CC (alias on 127 /
  off 0), no padrão do DJ TechTools.

## Validação — ler antes de usar em show

Tags verificadas nas fontes (DJ TechTools + fórum Serato): `play`,
`reverse`, `cue_point`, `cue_point_delete`, `cue_point_set`, `modifier_1`,
`platter_move`, `platter_touch`, `touch_seek`, `effect_1_enable`,
`djfx_enable`, `auto_loop_enable`, `auto_loop_specific_length`.

Tags de mixer/transporte **não vistas numa fonte** (seguem o mesmo padrão
de nomes simples, mas confirmar no Serato): `cue`, `sync`, `pitch`,
`pitch_bend`, `volume`, `crossfader`, `gain`, `eq_low`, `eq_mid`,
`eq_high`, `headphone_mix`, `key_lock`, `tap`.

Não mapeado (sem nome de comando verificado): Search (o Serato não expõe
seek pelo XML oficial), Reloop, Kill de EQ, FX Data 1–4, FX ▲/▼ e Ext In.
Esses dá para adicionar pelo painel MIDI do Serato ou descobrindo o nome
da tag no executável (hex editor, como ensina o artigo do DJ TechTools).

## Fontes

- https://djtechtools.com/2018/04/11/hacking-serato-djs-midi-mapping-jogwheels-touchstrips-and-modifiers/
- https://djtechtools.com/2018/10/29/even-more-serato-dj-pro-midi-hacking-deleting-cue-points-tone-play-multiple-modifiers/
- https://serato.com/forum/discussion/2004899
