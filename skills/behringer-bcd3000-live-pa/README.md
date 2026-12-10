# Behringer BCD3000 — skill e mapas

Skill completa do BCD3000 para o Reborn-338: mapa MIDI do aparelho, uso no
Live PA, o `.tsi` do Traktor decodificado e mapas prontos para outros
softwares de DJ. Tudo gerado a partir do manual oficial (cap. 6) e
verificado contra o código do Live PA e contra o `.tsi` do Elton.

## O que tem aqui

- `SKILL.md` + `skill.yaml` — a skill (uso no Live PA, canal 1, CCs livres).
- `references/bcd3000-live-pa-map.md` — o mapa completo no Live PA
  (o que cada botão/knob faz no código, LEDs, soft takeover, Learn).
- `references/bcd3000-firmware-drivers.md` — firmware (não existe atualização),
  drivers e o mapa completo do hardware, com o que falta no `.tsi`.
- `references/plugin-frameworks-forks.md` — nice-plug hoje, JUCE, Steinberg
  VST3 SDK, nih-plug, CLAP/clap-wrapper, e os forks do OpenRB-338.
- `references/tb303-dsp-pesquisa.md` — emulações do circuito da TB-303
  (Open303, jc303, x0xb0x, Squelchbox, DW-303) e melhorias de DSP.
- `scripts/parse_tsi.py` — decodifica um `.tsi` (pareamento correto por
  `midi_idx`, não por posição na lista).
- `scripts/generate_dj_maps.py` — gera os três mapas de DJ abaixo a partir
  de uma única tabela. Rode de novo depois de editar a tabela.
- `mappings/live-pa/learn.json` — CC 1 (crossfader) → Master, CC 17
  (Phones Mix) → PlaylistNext. Ver `mappings/live-pa/README.md`.
- `mappings/traktor/` — o `.tsi` original + a decodificação completa
  (CSV e JSON, 131 entradas).
- `mappings/virtualdj/` — definição do aparelho + mapper (VDJ 8).
- `mappings/serato/` — mapa XML do Serato DJ Pro.
- `mappings/rekordbox/` — `BCD3000.midi.csv`.

## Estado de validação (honesto)

- **Live PA / `.tsi`**: verificado contra o código e contra o arquivo real.
  O `learn.json` foi validado contra as regras de `load_learn`, mas **não**
  foi testado com o aparelho nem rodando o app.
- **VirtualDJ**: formato verificado na documentação oficial (VDJPedia
  ControllerMappingFile v8 + ControllerDefinitionMIDI). Ações VDJScript
  padrão. **Não testado no VirtualDJ.**
- **Serato**: formato e tags de jog/modifier/cue/FX verificados nos artigos
  do DJ TechTools e no fórum Serato. Tags de mixer (volume, EQ, crossfader,
  pitch, sync) seguem o mesmo padrão de nomes simples, mas **não foram
  vistas numa fonte — validar no Serato antes de usar em show**.
- **rekordbox**: formato CSV de 15 campos verificado (guillain/DJ-MIDI-Studio
  + alexrster/rekordbox-dj + Bunker, validado no rekordbox 7.2.8). Comandos
  `Play`, `Cue`, `Sync`, `TempoSlider`, `Browse`, `Load`, `Master`,
  `MasterCue`, `LoopHalf`, `LoopDouble` verificados nas fontes; os demais
  nomes são os mais prováveis e estão marcados no README da pasta. O
  rekordbox ignora comandos desconhecidos, então o arquivo carrega sem erro.
- **Firmware**: não existe firmware atualizável para a BCD3000 — ver
  `references/bcd3000-firmware-drivers.md`. Não procurar mais.

## Regras do aparelho (resumo)

- Canal MIDI **1**. Botões = Note On/Off, contínuos = CC 0–19, LEDs = CC 1–25
  (0–63 apaga, 64–127 acende). Jog relativo: 63 = −1, 65 = +1.
- **CC 100** (para o aparelho) = Data Request, **CC 99** = aceleração do jog.
  O Live PA já envia os dois ao conectar; Traktor/Serato/rekordbox/VirtualDJ
  não enviam sozinhos.
- Play A/B = notas 18/26, Cue A/B = notas 19/27 (na BCD2000 é o contrário).
