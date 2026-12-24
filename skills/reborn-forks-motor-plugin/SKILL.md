---
name: reborn-forks-motor-plugin
description: "Forks OpenRB ramo motor/áudio/plugin/MIDI: dougiebz, lovkov DSP, smldms, deenbee, gaolivaresm — melhorias, licença/crédito, como portar sem quebrar bit-exact."
---

# Forks OpenRB — motor / áudio / plugin / MIDI (15/12/2026)

Hub: `reborn-forks-openrb`. Relatório completo:
`~/workspace/forks-openrb/motor-audio-plugin.md`. Tudo GPL-3.0, creditar
autor+repo; port manual, efeito off=bit-exact, nunca merge de base velha.

## Prioridade 1 — dougiebz/OpenRB-338 `plugin-next` (+107/−1)
MIDI-out das notas dos sequencers; Song Mode no plugin sincronizado ao
host; Save/Save As no editor; Panic; grooves; gerador por estilo + pattern
library (scan .rbs/mods, key/BPM); remote HTTP/MCP; flush de subnormais
no PCF. Branch `engine-stem-taps`: stems por canal (commit isolado).
AU (clap-wrapper)/CLAP dele contrariam VST3-only — decisão do dono, resto
entra sem conflito. Crédito: dougiebz.

## Prioridade 2 — lovkov-ops/ORB-338X DSP (+198/−375)
Slots FX reordenáveis 2× (DELAY/DIST/PCF/COMP) + sends CHO/FLA/PHA/RVRB;
SHIFT (pitch 2 vozes 8–10ms), GLTCH c/ steps, TAPE/OTT; EQ HI/MID/LO e
compressor por canal; sidechain BD 808/909→303; sub-osc 303 −1 oitava
(off default); master limiter bit-exact quando off; FLIP pan/FX por som e
por step; solo/mute por som; arranger c/ automação desenhada. Portar
efeito a efeito p/ rack dedicado→Master; `.rbsx` e volume deles NÃO.
Crédito: lovkov-ops + Jochen Rieger + Minikod (UI), Inter OFL.

## Prioridade 3 — smldms/Acid-Recall restante (+100/−375)
Sampler/Warp e clock já portados. Falta: MIDI Learn contextual c/ pickup,
caps MAX e calibração por input, multi-controller; arpeggiadores
chord/pattern por TB; gating rítmico TB/sampler por bateria; kick ducking;
ASIO/WASAPI prefs; peak meters. Branches: `feat/windows-vst3` drag frase
MIDI p/ DAW (conceito, reimplementar), `linux-preview` ALSA MIDI (yumyo).
Crédito: smldms/Matthieu/MATTH23D, yumyo; Symphonia licença própria.

## Prioridade 4 — deenbee/OpenRB-F38 (histórico reescrito, Danubio)
Master Rack modular: patch model auto-route/swap, splitter/mixer,
**compensação de latência** onde caminhos se juntam, default bit-for-bit;
CV patching c/ registry de parâmetros (chaves estáveis); ClassComp,
Rotary, bitcrusher BCSH, limiter soft-clip, export 24-bit, tracker e
piano roll c/ autoplay. Conceito p/ rack/automação; `.rbr` não, sem plugin.

## IA/geração e menores
- gaolivaresm: `orb-mcp` + `orb_build` (música de spec JSON) + beats
  cookbook → Reborn AI offline. Crédito gaolivaresm.
- skottieb: `orb-ffi` C ABI staticlib (embutir motor; MPC fora de escopo).
- dengopaiv/ghstcoder47: fallback/recuperação de device de áudio.
- Não trazer: spikes VST SolidJoke/bpstudio (superados), FM-1
  stevexfer/tedbdd-ai (hardware), iOS kaicherry/Ninjathune-Human.

## Backlog — funções ainda não implementadas (prioridade)
P1 dougiebz plugin-next: MIDI-out sequencers, Song Mode host, Save editor, Panic, stems, grooves, gerador estilo+pattern library, remote MCP. P2 lovkov DSP: slots FX 2× reordenáveis, sends CHO/FLA/PHA/RVRB, SHIFT/GLTCH/TAPE/OTT, EQ/comp por canal, sidechain BD→303, sub-osc, FLIP por som/step, solo/mute por som, arranger automação. P3 smldms: Learn pickup/caps/calibração multi-controller, arpeggiadores, gating, kick ducking, ALSA Linux, drag-MIDI DAW (conceito). P4 deenbee: compensação latência, registry parâmetros/CV, ClassComp/Rotary/BCSH, export 24-bit, tracker/piano-roll. P5: gaolivaresm MCP/beats p/ Reborn AI, skottieb FFI C, fallback device dengopaiv/ghstcoder47. Decisão o dono: AU/CLAP.
