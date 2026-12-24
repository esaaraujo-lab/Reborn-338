---
name: ia-synth-303
description: "A 303 reproduzindo ela mesma e as suas variantes — a referência de timbre ácido."
---

# ia-synth-303 — TB-303 em si + variantes acid (Reborn AI)

A 303 reproduzindo ela mesma e as suas variantes — a referência de timbre ácido.

## TB-303 clássica (acid)

- Waveform SAW, cutoff 40–70% subindo, reso 60–80%, env mod 60%, decay 40%, accent em 2–3 passos por compasso, slides nos contratempos. O som ácido de referência (`ia-303-completa`).

## TB-303 suave (deep acid)

- Waveform SQUARE, cutoff 30–50%, reso 30%, env mod 30%, decay 70%, pouco accent, slides longos. Para deep house e techno melódico.

## TB-303 agressiva (hard acid)

- Waveform SAW, cutoff 60–90%, reso 90%, env mod 80%, decay 20%, accent em quase tudo, slides curtos e muitos. FX: distorção. Para hard techno e hardcore.

## TB-303 Roland Cloud (software oficial)

- Igual à clássica, com os extras do software Roland (`ia-tb303-roland`): 5 play modes (Forward/Reverse/FWD&REV/Invert/Random), RANDOMIZE (generate/modify), 8 variações por pattern, SHUFFLE.
- Na 303 do Reborn: play modes viram SHIFT/ALTER do motor; RANDOMIZE vira GENERATE do `ia-patterns`.

## Como usar

- Receitas: `synth:tb-303-classic`, `synth:tb-303-deep`, `synth:tb-303-hard`, `synth:tb-303-roland`.

## Procedimento

1. Escolher a variante pelo estilo (clássica/suave/agressiva/Roland) e aplicar waveform + knobs da receita.
2. Gerar o pattern (`ia-patterns`) na escala do estilo (`ia-estilos`).
3. Conferir accent/slide conforme a variante; FX só o indicado na receita.

## Relacionadas

- `ia-303-completa` — 303 completa.
- `ia-tb303-roland` — Roland oficial.
- `plugin-tb-303` — plugin.
- `ia-patterns` — motor.
