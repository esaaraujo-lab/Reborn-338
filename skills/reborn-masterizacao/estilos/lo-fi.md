# Preset master — Lo-fi / chill

Adaptado 14/12/2026 (ordem do dono: biblioteca ampla). Valores adaptados ao motor do Reborn a partir de fontes auditadas — nenhum material proprietário copiado. Fonte: mastering.to (lo-fi −14 a −18). Base: `reborn-masterizacao` §6/§6.2.

## Alvos

| Medida | Alvo |
|---|---|
| BPM | 70–90 |
| LUFS integrado (club) | **−16 a −14** |
| True peak | **−1,0 dBTP** |
| PLR / crest | **10–14 dB** |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz 12 dB/oct (abaixo do fundamental da raiz, §6.2); corte lama 250–400 Hz −1–3 dB se houver; shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 10–30 ms; release auto/no BPM; GR 0–1 dB |
| 3 | Multibanda | Crossovers ~120–150 Hz / ~2 kHz; grave ratio 2:1 attack 30–50 ms GR 1–2 dB; médio/agudo só onde o estilo pede |
| 4 | Saturação | 0–1 (fita é do arranjo) dB |
| 5 | Clipper | 0–1 dB — compra loudness antes do limiter |
| 6 | Imager | Mono abaixo de 100 Hz; width 95–110% |
| 7 | Limiter | Teto −1,0 dBTP; GR 1–2 dB; lookahead 1,5–3 ms |
| 8 | Dither | Só ao reduzir para 16-bit |

## Camelot / roda de produção

- Maior/menor jazz, lado B e relativo (`reborn-teoria-musical` §10). Mesma chave, ±1 ou relativo; master não corrige kit fora da roda.

## Erro típico

- master limpo demais apagando o artefato; limiter audível.
