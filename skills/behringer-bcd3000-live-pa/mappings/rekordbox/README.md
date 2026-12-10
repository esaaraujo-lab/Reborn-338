# rekordbox — BCD3000

- `BCD3000.midi.csv` — mapa no formato CSV do rekordbox (15 campos por
  linha, 14 vírgulas sempre). Primeira linha `@file,1,BCD3000`, depois o
  cabeçalho `#name,function,type,input,deck1,deck2,deck3,deck4,output,deck1,
  deck2,deck3,deck4,option,comment`.

## Como instalar

Copiar `BCD3000.midi.csv` para a pasta de mapas do rekordbox. No Windows,
a cópia que vale é a por aparelho em
`%APPDATA%\Pioneer\rekordbox6\MidiMappings\BCD3000.midi.csv` (o cabeçalho
`@file,1,BCD3000` tem que bater com o nome). No Mac, a pasta equivalente
fica em `~/Library/Pioneer/rekordbox/MidiMappings/`. Depois, no rekordbox,
clicar no botão MIDI no canto superior direito, escolher a BCD3000 na lista
de aparelhos e o mapa BCD3000.

Atenção: o rekordbox 7 precisa de plano pago para usar mapeamento MIDI
(um aparelho Hardware Unlock não destrava o MIDI no 7); no 6, precisa de
plano ou de aparelho Hardware Unlock ligado.

## O que está mapeado

- Transporte: Play, Cue, Sync (com `Blink=600`), Set Cue como HotCue1,
  Reloop como LoopHalf, Set Loop como LoopDouble, Scratch como JogTouch,
  Key como MasterTempo, Tap, Cue Select como HeadphoneCue.
- Mixer: ChannelFader, Crossfader, Trim (gain), EQ Low/Mid/High, Phones
  Mix como HeadphoneMix, Pitch como TempoSlider.
- FX: FX On como FX1-1On, FX ▲/▼ como FX1-1Select / FX1-1Select.Down,
  FX Data 1–4 como FX1Param1–4.
- Jogs como JogRotate (CC 18/19). LEDs: todos os 25 com saída em CC
  (ex.: Play A acende com CC 18 = `B012`).
- Não mapeado: Search e Bend. O rekordbox espera um rotary para Browse e
  não há rotary livre no BCD3000; navegar com mouse/teclado.
- Faders e knobs usam `KnobSlider` (7 bits, que é o que o BCD envia).
  `KnobSliderHiRes` (14 bits) precisa do par MSB+LSB e ignoraria o CC de
  7 bits sozinho.

## Validação — ler antes de usar

Formato verificado em guillain/DJ-MIDI-Studio
(`software/rekordbox/README.md`), alexrster/rekordbox-dj e no documento
Bunker do Moonwolf711/rekordbox-control-cpp (validado no rekordbox 7.2.8).

Comandos verificados nas fontes: `Play`, `Cue`, `Sync`, `TempoSlider`,
`Browse`, `Load`, `Master`, `MasterCue`, `LoopHalf`, `LoopDouble`,
`FX1-1Select`, `FX1-1Select.Down`, `FX1-1On`.

Comandos **não verificados em arquivo oficial** (nomes mais prováveis,
marcados para validar na janela MIDI do rekordbox): `HotCue1`, `JogTouch`,
`MasterTempo`, `Tap`, `HeadphoneCue`, `HeadphoneMix`, `Trim`, `EQLow`,
`EQMid`, `EQHigh`, `ChannelFader`, `Crossfader`, `Filter`, `FX1Param1–4`.

O rekordbox ignora comandos desconhecidos, então o arquivo carrega sem
erro mesmo se algum nome estiver errado — o que não pegar aparece vazio na
janela MIDI, e aí é só corrigir o nome da linha.

## Fontes

- https://github.com/guillain/DJ-MIDI-Studio/blob/HEAD/software/rekordbox/README.md
- https://github.com/alexrster/rekordbox-dj
- https://github.com/Moonwolf711/rekordbox-control-cpp/blob/HEAD/docs/research/02-midi-control-bunker.md
