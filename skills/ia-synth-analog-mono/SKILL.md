---
name: ia-synth-analog-mono
description: "Receitas para reproduzir timbres de sintetizadores analógicos mono na TB-303 — waveform, cutoff, reso, env mod, decay, accent, slide + FX. Cada receita: o som original → os knobs da 303."
---

# ia-synth-analog-mono — Synths analógicos mono na TB-303 (Reborn AI)

Receitas para reproduzir timbres de sintetizadores analógicos mono na TB-303 — waveform, cutoff, reso, env mod, decay, accent, slide + FX. Cada receita: o som original → os knobs da 303.

## Minimoog (baixo gordo)

- Original: 3 osciladores serra, filtro 24 dB, baixo redondo e pesado.
- Na 303: waveform SAW, cutoff 30–50%, reso 20–30%, env mod 40%, decay 60–70%, accent nas notas do tempo forte, slide entre notas vizinhas. FX: leve drive. Notas longas, poucas por compasso.

## Roland SH-101 (baixo ácido/clean)

- Original: 1 oscilador, filtro ácido, baixo limpo e cortante.
- Na 303: waveform SAW (ou SQUARE para o som mais oco), cutoff 50–70%, reso 40–60%, env mod 50%, decay 40%, accent em 2–3 passos, slide curto. FX: delay curto.

## Korg MS-20 (baixo agressivo)

- Original: filtro com pico agressivo, som rasgado.
- Na 303: waveform SAW, cutoff 40–60%, reso 70–90% (pico alto), env mod 70%, decay 30%, accent em quase todas as notas, slide longo. FX: distorção leve.

## ARP Odyssey (lead/baixo)

- Original: 2 osciladores, som brilhante e presente.
- Na 303: waveform SQUARE, cutoff 60–80%, reso 30%, env mod 30%, decay 50%, accent nas notas longas, pouco slide. FX: delay.

## Como usar

- Escolha a receita (`synth:minimoog`, `synth:sh-101`, `synth:ms-20`, `synth:odyssey`), aplique os knobs, gere o pattern no estilo (`ia-estilos`) com o motor (`ia-patterns`).

## Procedimento

1. Escolher a receita pelo caráter (gordo/ácido/agressivo/brilhante) e aplicar os knobs na 303.
2. Gerar o pattern no estilo (`ia-estilos`) com o motor (`ia-patterns`), respeitando notas longas/curtas da receita.
3. FX só o da receita; se o caráter não aparece, ajustar cutoff/reso antes de trocar de receita.

## Relacionadas

- `ia-303-completa` — base 303.
- `ia-estilos` — estilo.
- `ia-patterns` — motor.
- `ia-synth-analog-poly` — receitas poly.
