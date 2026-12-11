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

> **Limitação do Serato (importante):** o Serato trata um controlador
> MIDI genérico como a BCD3000 como dispositivo **secundário**. A aba
> MIDI só aparece quando o Serato DJ Pro está desbloqueado — por um
> hardware Serato primário conectado (controlador, interface ou
> mixer) ou por uma assinatura paga do Pro. Só a BCD3000 plugada não
> desbloqueia a aba MIDI e o mapa não pode ser carregado. É
> comportamento do Serato, não defeito da BCD nem do Mac: no Traktor
> qualquer MIDI funciona como primário. Fontes: Serato Support,
> "MIDI Overview" e "MIDI mapping with Serato DJ Pro" — "connected
> along-side your primary hardware".

## O que está mapeado

- Transporte: Play (`<play>`), Cue (`<cue>`), Sync (`<sync>`), Bend
  (`<pitch_bend>` momentâneo — só dobra enquanto segura, não trava),
  Tempo (`<pitch>`), Set Cue como hotcue 1 (`<cue_point slot_id="0">`
  com LED por `<cue_point_set>`), Set Loop (`<auto_loop_enable>`),
  Scratch (`<platter_touch>`), jogs (`<platter_move>` com
  `Relative Binary Offset`, range −5..+5: o jog da BCD manda 59–69,
  ou seja offset −5..+5 em torno de 64, verificado no hardware em
  10 dez 2026; o range 1536/1546 do DJ TechTools é para jog de 14
  bits e deixava o jog da BCD quase sem resposta).
- Mixer: volume, crossfader, gain, EQ low/mid/high, Phones Mix.
- FX: FX On (`<djfx_enable>`). Key (`<key_lock>`), Tap (`<tap>`),
  Cue Select A como cue do deck A e Cue Select B como cue do deck B.
- LEDs: Play/Cue/Sync/Scratch/Loop/FX/Key/Action com saída em CC
  (alias on 127 / off 0), no padrão do DJ TechTools. Os LEDs do
  FX ▲/▼ (CC 4/5) seguem o FX On, igual à v3 do Traktor (o trio
  acende com a unidade ligada); o LED do Action (CC 3) segue o Tap
  e o do Key (CC 25) segue o Key Lock.

## Validação — ler antes de usar em show

Revisado em 10 dez 2026: Bend passou de toggle para momentâneo
(antes travava o bend ligado a cada aperto); Cue Select B era cue
do deck A por engano e passou para o deck B; o range do jog passou
de 1536/1546 para −5..+5, conforme os valores 59–69 medidos no
hardware; LEDs do Action (CC 3), FX ▲/▼ (CC 4/5) e Key (CC 25)
adicionados. Testar no Serato antes de usar em show, principalmente
os jogs: se o jog não mover ou mover demais, ajustar o `range` do
`<platter_move>` no painel MIDI (aumentar o in_max deixa mais lento,
diminuir deixa mais rápido).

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
