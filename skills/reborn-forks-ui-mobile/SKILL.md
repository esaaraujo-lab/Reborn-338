---
name: reborn-forks-ui-mobile
description: "Forks OpenRB ramo UI/mobile/a11y/hardware: dengopaiv screen reader, Acid-Recall, ORB-338X, afterbirth, iOpenRB, FM-1 — melhorias e crédito."
---

# Forks OpenRB — UI / mobile / acessibilidade / hardware (15/12/2026)

Hub: `reborn-forks-openrb`. Relatório:
`~/workspace/forks-openrb/ui-mobile-hardware.md`. Skins:
`~/workspace/skins-inventario/inventario.md`. GPL-3.0, creditar autor.

## Maior ganho — dengopaiv/accessible-openrb-338
Screen reader NVDA completo: árvore nome/papel/valor, foco por 9 seções
(F6), valores falados em unidade física, F2/F3/F4 lê pattern/transport/
meters, row focus falado, testado por usuário cego. **Nada equivalente no
Reborn** — decisão de produto do dono, implementação portável. Crédito
dengopaiv.

## smldms/Acid-Recall
2 arpeggiadores (1/TB), sampler 8 lanes/64 bars c/ WARP+gater+sidechain+
undo, Sampler Focus, MIDI Learn no rack c/ MAX 0–127, TR patterns 32/64,
meters peak-hold/clip, interface Graphite. Seletivo: arp + MAX/soft-
takeover + WARP/gater. Crédito smldms.

## lovkov-ops/ORB-338X
GENERATE 37 escalas c/ compatibilidade entre 303s, LFO/knob, step LEDs,
FLIP 808/909, rack FX 4 slots, solo/mute, `.rbsx`, dialog styling do
usuário, pitch preview/audition na tecla. Maioria já no Reborn; restam
dialog styling, escala compatível, hear-note. Crédito lovkov-ops/Minikod.

## Mobile/hardware
- KazMace/afterbirth-km41: Android pinch 1–4x, pan 2 dedos, double-tap
  reset, 5 temas, Songs/Mods USB, zero permissões — base do nosso APK;
  portar gesto, não merge (base −373). Crédito Kaz Mace.
- tocoloro/iOpenRB-338: iPad multitouch, Large panel 2x c/ pan,
  background audio, MIDI Clock USB/BT/rede/AUM — referência se houver iOS.
- stevexfer: firmware M-VAVE FM-1, UI 1 módulo/página — tela pequena.
- peterswimm/snd-move: 0 commits, só monitorar.
- Kyoaikun/android: **sem licença, não copiar**.

## Backlog — funções ainda não implementadas (prioridade)
P1 dengopaiv screen reader/a11y completo (decisão o dono). P2 smldms arp/WARP/gater/Learn MAX/Sampler Focus/meters. P3 lovkov dialog styling, GENERATE escala compatível, hear-note/audition. P4 afterbirth gestos restantes Android, iOpenRB multitouch/large-panel (se iOS), FM-1 paginação tela pequena, jochenrieger marcador pattern usado/double-click reset knob.
