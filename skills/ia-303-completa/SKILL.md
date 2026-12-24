---
name: ia-303-completa
description: "Tudo sobre a TB-303 para o motor gerar e o usuário programar: síntese, sequenciador e notação musical."
---

# ia-303-completa — TB-303 completa (Reborn AI)

Tudo sobre a TB-303 para o motor gerar e o usuário programar: síntese, sequenciador e notação musical.

## Síntese (o som)

- Oscilador: serra (saw) ou quadrada (square), 1 voz, mono.
- Filtro: passa-baixa 18 dB/oitava com ressonância (CUTOFF = brilho, RESO = pico do filtro, o "grito" ácido).
- Envelope: ENV MOD (quanto o envelope abre o filtro), DECAY (tempo de queda).
- ACCENT: nota acentuada — mais volume, filtro mais aberto, decay mais curto. SLIDE: liga duas notas (portamento, sem novo ataque).

## Sequenciador (o pattern)

- 16 passos por pattern; cada passo tem: nota (pitch), gate (toca ou pausa), accent (sim/não), slide (liga com o próximo).
- Bancos de patterns; cada pattern tem o seu patch (TUNING, CUTOFF, RESO, ENV MOD, DECAY, ACCENT, WAVEFORM).
- Notas: 6 oitavas (C0–C6 no software Roland); a 303 clássica cobre ~C2–C5.

## Notação musical (como ler e escrever)

- Nota = letra + oitava: `C2 D2 D#2 E2 F2 G2 A2 B2 C3` (sustenido `#`, bemol `b`).
- Passo = posição 1–16; `-` = pausa (gate off); `>` depois da nota = accent; `~` depois da nota = slide para a próxima.
- Exemplo (acid menor, 16 passos): `C2 - D#2 > F2 ~ G2 - D#2 - C2 > D#2 - F2 ~ G2 - A#2 -`
- Escalas úteis: menor natural (C D D# F G G# A#), menor pentatônica (C D# F G A#), dórica, frígia (som ácido).
- Regras de ouro do acid: slides nos contratempos, acentos no tempo forte, cutoff subindo ao longo da faixa, poucas notas diferentes (3–5) com muito filtro.

## Programação clássica

- Comece com 3–5 notas da escala menor; coloque slides entre notas vizinhas; acentue 2–3 passos por compasso.
- Varie só o filtro (CUTOFF/RESO) entre repetições — o pattern pode ser o mesmo, o som muda.

## Procedimento de uso

1. Escolher escala e 3–5 notas; escrever os 16 passos na notação acima.
2. Marcar accent nos tempos fortes e slide nos contratempos entre notas vizinhas.
3. Ajustar o patch (waveform/cutoff/reso/env mod/decay) e variar só o filtro entre repetições.
4. Conferir: 16 passos, notas na escala, slide só ligando nota a nota. Timbre: `ia-synth-303`; geração automática: `ia-patterns`.

## Relacionadas

- `ia-synth-303` — variantes acid.
- `ia-tb303-roland` — software oficial.
- `plugin-tb-303` — parâmetros do plugin.
- `ia-patterns` — motor que gera os patterns.
