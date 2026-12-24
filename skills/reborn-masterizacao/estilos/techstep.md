# Preset master — Techstep / Darkstep

Criado 14/12/2026 da análise completa da coleção (censo músicas/mods/kits +
amostra renderizada por estilo/Camelot; método em `reborn-masterizacao` §6.4).

Medido na coleção (39 renders, estilo-base drum & bass): BPM mediano 143.0, LUFS cru mediano -11.07, TP mediano 0.42 dBTP, crest 13.61 dB, centroide 461 Hz, Camelot topo [('5A', 14), ('8B', 12), ('8A', 3)].

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **-6.5** |
| True peak | **-1.0 dBTP club / -2.0 streaming** |
| Streaming | −14 LUFS / −1 dBTP (segundo master) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz abaixo do fundamental da raiz; peak 350 Hz -3 dB; shelf de ar 0.5 dB @ 12 kHz |
| 2 | Glue | Ratio 2.0:1; attack 20–30 ms; GR 1–2 dB |
| 3 | Multibanda | Crossovers 120 Hz / 2 kHz; ratio 2:1 por banda |
| 4 | Saturação | Drive 2.0 dB |
| 5 | Clipper | Drive 2.0 dB |
| 6 | Imager | Mono abaixo de 180 Hz; width 1.05 |
| 7 | Limiter | Teto -1.0 dBTP club / -2.0 streaming; entrada calibrada +4.5 dB (alvo − LUFS cru mediano, teto +5) |

## Camelot / roda de produção

Lado A (menor) miolo 4A–9A salvo house/latin/jazz (lado B aparece); HPF abaixo
do fundamental da raiz, mono acima dele (§6.2). Master não corrige kit/mod
fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
Erro típico: aplicar o preset fora do BPM do estilo e culpar o master.
