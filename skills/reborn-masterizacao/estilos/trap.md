# Preset master — Trap / drill

Adaptado 14/12/2026 (ordem do dono: biblioteca ampla). Valores adaptados ao motor do Reborn a partir de fontes auditadas — nenhum material proprietário copiado. Fonte: mastering.to, saucemastering (tutoriais, valores factuais). Base: `reborn-masterizacao` §6/§6.2.

## Alvos

| Medida | Alvo |
|---|---|
| BPM | 130–160 (half-time 65–80) |
| LUFS integrado (club) | **−8 a −6 club; −9 a −12 streaming-first** |
| True peak | **−1,0 dBTP** |
| PLR / crest | **6–9 dB** |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz 12 dB/oct (abaixo do fundamental da raiz, §6.2); corte lama 250–400 Hz −1–3 dB se houver; shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 10–30 ms; release auto/no BPM; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120–150 Hz / ~2 kHz; grave ratio 2:1 attack 30–50 ms GR 1–2 dB; médio/agudo só onde o estilo pede |
| 4 | Saturação | 1–2 dB |
| 5 | Clipper | 2–3 no 808/transientes dB — compra loudness antes do limiter |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–115% |
| 7 | Limiter | Teto −1,0 dBTP; GR 2–4 dB; lookahead 1,5–3 ms |
| 8 | Dither | Só ao reduzir para 16-bit |

## Camelot / roda de produção

- Menor/frígio lado A; 808 é a tônica melódica (`reborn-teoria-musical` §10). Mesma chave, ±1 ou relativo; master não corrige kit fora da roda.

## Erro típico

- 808 bombeando o limiter inteiro; hats >10 kHz gerando ISP.
