# Preset master — Hardgroove

Criado 14/12/2026 da análise completa da coleção (censo músicas/mods/kits +
amostra renderizada por estilo/Camelot; método em `reborn-masterizacao` §6.4).

Medido na coleção (38 renders, estilo-base hard techno): BPM mediano 155.0, LUFS cru mediano -11.61, TP mediano 0.43 dBTP, crest 12.59 dB, centroide 593.0 Hz, Camelot topo [('8B', 9), ('5A', 9), ('8A', 6)].

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **-6.5** |
| True peak | **-0.3 dBTP club / -1.0 streaming** |
| Streaming | −14 LUFS / −1 dBTP (segundo master) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz abaixo do fundamental da raiz; peak 300 Hz -2.5 dB; shelf de ar 1.0 dB @ 12 kHz |
| 2 | Glue | Ratio 1.75:1; attack 20–30 ms; GR 1–2 dB |
| 3 | Multibanda | Crossovers 120 Hz / 2 kHz; ratio 2:1 por banda |
| 4 | Saturação | Drive 2.0 dB |
| 5 | Clipper | Drive 2.0 dB |
| 6 | Imager | Mono abaixo de 120 Hz; width 1.07 |
| 7 | Limiter | Teto -0.3 dBTP club / -1.0 streaming; entrada calibrada +5.0 dB (alvo − LUFS cru mediano, teto +5) |

## Camelot / roda de produção

Lado A (menor) miolo 4A–9A salvo house/latin/jazz (lado B aparece); HPF abaixo
do fundamental da raiz, mono acima dele (§6.2). Master não corrige kit/mod
fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
Erro típico: aplicar o preset fora do BPM do estilo e culpar o master.
