# VirtualDJ — BCD3000

Dois arquivos, no modelo em duas camadas do VirtualDJ 8:

- `BCD3000-Device.xml` — definição do aparelho: 37 botões (notas 0–36),
  18 sliders (CCs 0–17), 2 encoders de jog (CC 18/19, `zero="0x40"`, que
  é o centro 64 do relativo 63/65 do BCD) e 25 LEDs (CCs 1–25).
- `BCD3000-Mapper.xml` — o mapper: cada controle ligado a uma ação
  VDJScript (`play_pause`, `cue_stop`, `sync`, `pitch_slider`, `jogwheel`,
  `scratch`, `volume`, `crossfader`, `gain`, `eq_low/mid/high` com kill,
  `loop`, `reloop`, `key_lock`, `effect_active`, `effect_select`,
  `effect_slider 1–4`, `tap`, `phones_mix`, `seek`, `pitch_bend`, `set_cue`).

## Como instalar

Copiar os dois arquivos para `Documentos/VirtualDJ/Devices/` (definição) e
`Documentos/VirtualDJ/Mappers/` (mapper) — no Mac,
`~/Documents/VirtualDJ/Devices/` e `~/Documents/VirtualDJ/Mappers/`.
Abrir o VirtualDJ com a BCD3000 ligada; o aparelho aparece como BCD3000.

## Observações

- Formato verificado na documentação oficial (VDJPedia
  ControllerMappingFile v8 e ControllerDefinitionMIDI). **Não testado no
  VirtualDJ.**
- Ext In A/B (notas 29/30) não têm ação no mapper: não há equivalente
  direto em VDJScript para o seletor phono/mic do aparelho.
- O VirtualDJ não envia CC 99 (aceleração do jog) nem CC 100 (data request)
  sozinho; os knobs começam na posição física só depois do primeiro
  movimento (soft takeover do próprio VDJ).
- LEDs de Play/Cue/Sync/Scratch/Loop seguem o estado da função; os LEDs de
  Kill, FX, Key e Cue Select não têm estado equivalente no mapper e ficam
  sem retorno (o hardware aceita CC 1–25, então dá para ligar depois).
