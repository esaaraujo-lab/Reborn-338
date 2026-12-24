---
name: ia-synth-digital
description: "Receitas para reproduzir timbres digitais e FM na TB-303."
---

# ia-synth-digital — Synths digitais/FM na TB-303 (Reborn AI)

Receitas para reproduzir timbres digitais e FM na TB-303.

## Yamaha DX7 (baixo FM / e.piano)

- Original: FM de 6 operadores — baixo FM (firme, com ataque metálico) e e.piano.
- Na 303 (baixo FM): waveform SQUARE, cutoff 50–70%, reso 30–40%, env mod 60%, decay 30–40% (ataque curto), accent nas notas do tempo, sem slide. FX: sem distorção.
- Na 303 (e.piano): waveform SAW, cutoff 60%, reso 10%, env mod 10%, decay 90%, sem accent, slide longo. FX: delay.

## Wavetable (PPG Wave / Waldorf)

- Original: varredura de tabelas de onda, som em movimento.
- Na 303: waveform SAW, cutoff varrendo 30→80% ao longo da faixa (automação), reso 40%, env mod 50%, decay 60%, accent ritmado, slide médio. FX: delay.

## Como usar

- Receitas: `synth:dx7-bass`, `synth:dx7-epiano`, `synth:wavetable`.
- O caráter digital vem do envelope curto + cutoff fixo; o movimento vem da automação do cutoff (não do oscilador).

## Procedimento

1. Escolher a receita (`synth:dx7-bass`, `synth:dx7-epiano`, `synth:wavetable`) e aplicar knobs/envelope.
2. Caráter digital = envelope curto + cutoff fixo; movimento = automação de cutoff, não do oscilador.
3. Gerar o pattern (`ia-patterns`) no estilo (`ia-estilos`) e conferir ataque/slide da receita.

## Relacionadas

- `ia-303-completa` — base 303.
- `plugin-jv-1080` — JV-1080.
- `ia-estilos` — estilo.
- `ia-patterns` — motor.
