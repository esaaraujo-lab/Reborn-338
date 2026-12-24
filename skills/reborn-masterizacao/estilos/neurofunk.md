# Preset master — Neurofunk (variante do DnB geral)

O DnB em que o mid-bass é o lead: reese distorcido e modulado domina 100–500 Hz, sub sine limpo por baixo, snare cirúrgica. O master gerencia congestionamento de low-mid e protege o transiente da snare contra o reese. Base: `estilos/drum-and-bass.md` (preset DnB geral) e `reborn-masterizacao` §6. Fontes: Mixgraph, unveilmusic (DnB mix analysis), quantaramusic (mastering DnB), clearedtodrop.

## O som (o que o master tem que entregar)

- **Neurofunk (172–176 BPM, 174 comum):** baixo complexo, reamostrado, processado pesado — o neuro bass muda de forma a cada 2 compassos. Bateria firme, dura, clínica. Atmosfera sci-fi/cyberpunk, harmonia reduzida ao mínimo (pedal de tônica + células de semitom). Escalas: frígio e menor natural; trítono como cor de horror.
- **O mid-bass é o lead:** o reese distorcido e modulado domina 100–500 Hz (lê "quente" em bass/low-mid contra a curva geral de DnB); sub sine limpo por baixo; snare cirúrgica em 2–3 kHz; topo controlado.
- **Diferença vs. DnB geral e vs. liquid:** é o DnB em que o **mid-bass é o lead** — o master gerencia congestionamento de low-mid e protege o transiente da snare contra o reese; o liquid protege pads/vocal e o geral equilibra os dois. Os três compartilham sub-mono/Reese-split; divergem em loudness, LRA e onde o multiband trabalha.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−6,5** (o mais quente do DnB; faixa −7 a −5) |
| True peak | **−1,0 dBTP club / < −2 dBTP streaming** (sub/reese gera ISP) |
| PLR | **5–7 dB** |
| LRA | **3–5 LU** |
| Crest factor | 6–8 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HP 30 Hz; **corte cirúrgico 250–400 Hz** onde reese e corpo da snare se acumulam — o ponto de congestionamento do estilo |
| 2 | Glue | Ratio 2:1; attack 10–20 ms; release auto; GR 1–2 dB |
| 3 | Multibanda (low-mid) | **2–3:1, ataque rápido** na banda 100–500 Hz — controla o reese sem tocar o sub nem o topo |
| 4 | Clipper (no snare) | **1–2 dB** — o transiente da snare precisa sobreviver ao reese |
| 5 | Saturação | 1–2 dB — o baixo já é distorcido; não empilhar |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–110% |
| 7 | Limiter (true-peak) | GR 3–4 dB; teto −2 dBTP |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Congestionamento de low-mid:** o ponto do estilo — reese + corpo da snare em 250–400 Hz. Se a mix soa "cheia demais" sem definição, o corte cirúrgico é o primeiro gesto, não o limiter.
- **Snare sem crack:** o reese engole a snare — o clipper de 1–2 dB no snare e o corte de 250–400 Hz são o que a protege.
- **Reese fora de ±25–38 cents:** desafinação, não caráter — o batimento vira erro, e o master não corrige.
- **Topo sem controle:** o neuro é escuro — o topo tem que ser controlado, não brilhante. Se o agudo dói, o problema está no strip do reese, não no master.

## Camelot / roda de produção (revisão 14/12/2026)

- Frígio/menor natural, pedal de tônica + semitom; compatibilidade é a tônica do reese/sub.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
