# Preset master — Detroit Techno

Criado 14/12/2026 da análise completa da coleção (censo músicas/mods/kits +
amostra renderizada por estilo/Camelot; método em `reborn-masterizacao` §6.4).

Medido na coleção (4 renders, estilo-base detroit techno): BPM mediano 140.0, LUFS cru mediano -8.47, TP mediano 2.5 dBTP, crest 11.09 dB, centroide 833.0 Hz, Camelot topo [('5A', 2), ('8A', 1), ('6B', 1)].

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **-8** |
| True peak | **-0.5 dBTP club / -1.0 streaming** |
| Streaming | −14 LUFS / −1 dBTP (segundo master) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz abaixo do fundamental da raiz; peak 300 Hz -2 dB; shelf de ar 1.5 dB @ 12 kHz |
| 2 | Glue | Ratio 1.5:1; attack 20–30 ms; GR 1–2 dB |
| 3 | Multibanda | Crossovers 110 Hz / 2 kHz; ratio 2:1 por banda |
| 4 | Saturação | Drive 1.5 dB |
| 5 | Clipper | Drive 1.0 dB |
| 6 | Imager | Mono abaixo de 110 Hz; width 1.15 |
| 7 | Limiter | Teto -0.5 dBTP club / -1.0 streaming; entrada calibrada +0.5 dB (alvo − LUFS cru mediano, teto +5) |

## Camelot / roda de produção

Lado A (menor) miolo 4A–9A salvo house/latin/jazz (lado B aparece); HPF abaixo
do fundamental da raiz, mono acima dele (§6.2). Master não corrige kit/mod
fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
Erro típico: aplicar o preset fora do BPM do estilo e culpar o master.
