# Preset master — Melodic Techno / Progressive House (preset conjunto)

O preset mais dinâmico do catálogo: builds longos, pads/arps melódicos, brilho aberto — e o limiter quase não trabalha. Um arquivo para os dois estilos (números e cadeia idênticos; só BPM/arranjo mudam). Base: `reborn-masterizacao` §6 e `loudness-metering.md`. Fontes: Mixgraph (melodic −10,5 / prog −10,1 LUFS medianas), clearedtodrop (house and techno), signr, uptrack.

## O som (o que o master tem que entregar)

- **Melodic techno (120–130 BPM):** builds longos, pads/arps melódicos, brilho aberto em 8–12 kHz, grave redondo mas não dominante, voz/synth no centro.
- **Progressive house (120–128 BPM):** progressão longa, camadas que entram aos poucos, o build precisa de espaço para crescer.
- **Diferença vs. techno e vs. minimal/deep (mais próximos):** é o preset mais dinâmico do catálogo — o techno empurra densidade e o minimal empurra hipnose por repetição; aqui o limiter quase não trabalha e a LRA alta é *feature* (o build precisa de espaço para crescer).

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−10** (medianas −10,5 melodic / −10,1 prog; faixa −10 a −7) |
| True peak | **−1,0 dBTP club / < −2 dBTP streaming** |
| PLR | **7–11 dB** (o maior entre os dançantes) |
| LRA | **4–10 LU** (o maior entre os dançantes) |
| Crest factor | 7–10 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HP 30 Hz; EQ broad (+0,5–1 dB ar; −1 dB 250–400 Hz) |
| 2 | Glue (lento) | **2:1, ataque 30–100 ms, release 300–400 ms, 1–2 dB GR** — ataque lento preserva o swell do build |
| 3 | Multibanda | Mínimo — só sub, 2:1, GR 1–2 dB |
| 4 | Saturação | 0,5–1 dB — mínima; o espaço é o som |
| 5 | Clipper | 0,5–1 dB — mínimo |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–115% |
| 7 | Limiter (transparente) | Release lento; **GR 1–2 dB máx.**; teto −1 dBTP (streaming) / −0,5 club |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Build sem espaço para crescer:** se o limiter e o glue estão pesados, o build não sobe — a LRA alta é a característica do estilo, não um defeito a corrigir.
- **Master de techno aplicado aqui:** o techno empurra densidade; aqui a densidade mata a melodia. Se o pad sumiu, o master está pesado demais.
- **Brilho sem ar:** o brilho aberto em 8–12 kHz precisa do shelf de ar — mas sem dor: se o agudo dói, tira 1 dB em 3–5 kHz, não aperta o limiter.
- **Grave dominante:** o grave é redondo mas não dominante — se o grave engoliu o pad, o problema está no strip do baixo, não no master.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor melódico, lado A com relativo B nos builds; pads na escala do kit.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
