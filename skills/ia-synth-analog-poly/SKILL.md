---
name: ia-synth-analog-poly
description: "Receitas para reproduzir timbres de sintetizadores analógicos polifônicos na TB-303 (1 voz — aproxima com linha + filtro)."
---

# ia-synth-analog-poly — Synths analógicos poly na TB-303 (Reborn AI)

Receitas para reproduzir timbres de sintetizadores analógicos polifônicos na TB-303 (1 voz — aproxima com linha + filtro).

## Roland Juno-106 (pad/brass suave)

- Original: 1 oscilador + chorus, som quente e redondo.
- Na 303: waveform SAW, cutoff 40–60%, reso 10–20%, env mod 20%, decay 80–90% (notas longas), sem accent forte, slide entre notas do acorde. FX: chorus/delay.

## Sequential Prophet-5 (brass/pad)

- Original: 2 osciladores, filtro 24 dB, brass encorpado.
- Na 303: waveform SAW, cutoff 50–70%, reso 20%, env mod 50%, decay 60%, accent nas notas de entrada do acorde, slide curto. FX: delay.

## Roland Jupiter-8 (pad brilhante)

- Original: 2 osciladores, som aberto e brilhante.
- Na 303: waveform SQUARE, cutoff 70–90%, reso 10%, env mod 20%, decay 80%, sem accent, slides longos. FX: delay longo.

## Como usar

- A 303 é mono: o timbre poly vira LINHA (a nota mais grave ou a melodia do acorde) + o caráter do filtro. Receitas: `synth:juno-106`, `synth:prophet-5`, `synth:jupiter-8`.
- Combine com o estilo (`ia-estilos`) e o motor (`ia-patterns`).

## Procedimento

1. Reduzir o acorde a uma linha (nota grave ou melodia) — a 303 é mono.
2. Aplicar a receita (cutoff baixo, decay longo, pouco accent) e o FX indicado.
3. Gerar no estilo (`ia-estilos`) com o motor (`ia-patterns`); conferir que soa como linha com caráter poly, não como tentativa de acorde.

## Relacionadas

- `ia-303-completa` — base 303.
- `plugin-jupiter-8` — JUPITER-8.
- `ia-estilos` — estilo.
- `ia-patterns` — motor.
