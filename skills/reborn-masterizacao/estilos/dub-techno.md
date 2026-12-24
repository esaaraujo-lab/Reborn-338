# Preset master — Dub Techno

Criado 14/12/2026 da análise completa da coleção (censo músicas/mods/kits +
amostra renderizada por estilo/Camelot; método em `reborn-masterizacao` §6.4).

Medido na coleção (14 renders, estilo-base dub techno): BPM mediano 115.0, LUFS cru mediano -12.34, TP mediano 0.26 dBTP, crest 14.62 dB, centroide 612.5 Hz, Camelot topo [('5A', 8), ('8B', 2), ('10B', 1)].

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **-10** |
| True peak | **-1.0 dBTP club / -1.0 streaming** |
| Streaming | −14 LUFS / −1 dBTP (segundo master) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz abaixo do fundamental da raiz; peak 300 Hz -2 dB; shelf de ar 0.5 dB @ 12 kHz |
| 2 | Glue | Ratio 1.5:1; attack 20–30 ms; GR 1–2 dB |
| 3 | Multibanda | Crossovers 100 Hz / 2 kHz; ratio 2:1 por banda |
| 4 | Saturação | Drive 0.75 dB |
| 5 | Clipper | Drive 0.5 dB |
| 6 | Imager | Mono abaixo de 100 Hz; width 1.2 |
| 7 | Limiter | Teto -1.0 dBTP club / -1.0 streaming; entrada calibrada +2.5 dB (alvo − LUFS cru mediano, teto +5) |

## Camelot / roda de produção

Lado A (menor) miolo 4A–9A salvo house/latin/jazz (lado B aparece); HPF abaixo
do fundamental da raiz, mono acima dele (§6.2). Master não corrige kit/mod
fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
Erro típico: aplicar o preset fora do BPM do estilo e culpar o master.
