---
name: ia-tb303-roland
description: "O software oficial da Roland: TB-303 Software Bass Line (Roland Cloud, VST3/AU/AAX, manual 2019). Fonte convertida: ~/workspace/tools/pdf-to-md/converted/tb-303-roland-manual.md (rolandcloud.com)."
---

# ia-tb303-roland — TB-303 oficial da Roland (Reborn AI)

O software oficial da Roland: TB-303 Software Bass Line (Roland Cloud, VST3/AU/AAX, manual 2019). Fonte convertida: `~/workspace/tools/pdf-to-md/converted/tb-303-roland-manual.md` (rolandcloud.com).

## O que é

- A TB-303 oficial em plugin: modelagem Analog Circuit Behavior do hardware 1981–1984. 1 voz, mono, 6 oitavas (C0–C6).
- 64 patterns + 64 patches por banco; cada pattern tem 8 variações (botões 1–8, troca por MIDI).

## Motor de som

- Oscilador: serra (saw) ou quadrada (square). TUNING, CUTOFF FREQ, RESONANCE, ENV MOD, DECAY, ACCENT, MASTER TUNE, VCF TRIM, CONDITION.
- Efeitos: DRIVE (OVERDRIVE, DISTORTION, METAL, FUZZ, DRIVE, COMPRESSOR) + DELAY (tipo, tempo, level, sync).
- SHUFFLE (swing) e SCALE (alcance das notas do sequenciador).

## Sequenciador

- Pattern = 16 passos com pitch, slide e gate por passo; EDIT abre o editor; LAST STEP define o comprimento.
- **PLAY MODE:** Forward, Reverse, FWD&REV, Invert, Random — 5 modos de tocar o pattern.
- **RANDOMIZE:** GENERATE (gera pattern aleatório pela parametrização) e MODIFY (muda slides, acentos e oitavas do pattern atual), ambos com UNDO.
- **POSITION LOCK TO DAW:** sincroniza play/stop/posição com o transporte da DAW.
- Drag-and-drop de MIDI/áudio do pattern para a DAW.

## MIDI

- **MIDI Learn:** botão direito no knob → "Learn MIDI CC".
- CCs: 1 VCF BEND DOWN, 11 MASTER LEVEL, 12 ENV MOD (tabela completa p. 12 do manual).
- Teclado: toca notas (PREVIEW) ou troca variações 1–8.

## Para o motor (`ia-patterns`)

- O gerador usa este manual como referência de som e de sequenciamento: 5 play modes, RANDOMIZE (generate/modify), variações 1–8, 16 passos com slide/gate.
- O GENERATE do ORB-338X (`ia-patterns`) é o equivalente local do RANDOMIZE da Roland — mesma ideia, sem depender da Roland Cloud.

## Procedimento de consulta

1. Dúvida de som/sequenciador do software oficial → seções acima; tabela completa de CCs na fonte convertida citada no topo.
2. Para o motor: play modes e RANDOMIZE mapeiam para SHIFT/ALTER/GENERATE do `ia-patterns`, sem depender da Roland Cloud.
3. Inspeção do binário/parâmetros é da `plugin-tb-303`, não daqui (manual ≠ plugin).

## Relacionadas

- `plugin-tb-303` — inspeção do plugin.
- `ia-303-completa` — 303 completa.
- `manuais-roland` — manuais.
- `ia-patterns` — motor.
