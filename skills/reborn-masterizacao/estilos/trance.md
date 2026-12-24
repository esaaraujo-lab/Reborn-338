# Preset master — Trance (uplifting)

Supersaw largo, rolling bass corrido, kick 60–80 Hz — e o contraste é o impacto: o breakdown tem que estar quieto para o drop bater. Base: `ia-estilos` (trance/goa) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Uplifting trance (135–150 BPM):** baixo de semicolcheias corridas fora do tempo (rolling bass), kick em 4 no chão, supersaw largo e brilhante, synths 2–6 kHz.
- **Goa:** o lado hipnótico — 303 rápida, arpejo, baixo corrido.
- O arco é tudo: breakdown quieto → build → drop forte. Se o master nivela tudo, o trance morre.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−9 a −8** (−9 a −10 streaming-first) |
| LUFS short-term | Drop **−6 a −7**; breakdown **−14 a −16** (contraste 6–9 LU é o impacto) |
| True peak | **−1,0 dBTP** |
| PLR / crest | **8–10 dB no drop**; <6 dB = kick morto |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 20–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz — o brilho do supersaw |
| 2 | Glue | Ratio 1,5:1–2:1; attack 20–30 ms; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~2 kHz. Banda grave controla o rolling bass: ratio 2:1, attack 30–50 ms, GR 1–2 dB. Banda aguda controla o supersaw: ratio 2:1, GR máx. 3 dB |
| 4 | Saturação | 1–2 dB — calor no supersaw, não agressão |
| 5 | Clipper | 1–2 dB dos picos mais altos |
| 6 | Imager | Mono abaixo de 120 Hz; width **110–130%** — o supersaw pede largura; mas o kick e o baixo ficam mono |
| 7 | Limiter | Teto −1,0 dBTP; GR 2–3 dB — preservar o contraste breakdown→drop |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Contraste morto:** o erro mais grave — se o breakdown está no mesmo volume que o drop, o drop não bate. O limiter não pode nivelar a track inteira: o breakdown tem que estar em −14 a −16 LUFS (short-term) e o drop em −6 a −7.
- **Kick morto (PLR < 6 dB):** o kick 60–80 Hz foi engolido pelo supersaw ou pelo limiter. Volta para o strip do kick (§3 da skill) e alivia o limiter.
- **Supersaw áspero:** synths 2–6 kHz brilhantes sem aspereza — se o agudo dói, tira 1–2 dB em 3–5 kHz no EQ corretivo, não aperta o limiter.
- **Rolling bass virando borrão:** o baixo corrido pede sub estável por baixo, senão o grave vira borrão — o sub não faz melodia complicada, ele sustenta.
- **Goa sem hipnose:** o arpejo e o baixo corrido precisam de espaço — compressão demais tira o movimento.

## Relação com os strips

- Strip do kick (§3 da skill): corpo 60–80 Hz, click 2–4 kHz — o kick tem que sobreviver ao supersaw.
- Strip do baixo (§3): semicolcheias corridas fora do tempo (rolling bass) + sub estável por baixo.
- Strip do lead/supersaw (§3): HPF 150–300 Hz, "money freq" 2–3 kHz boost +2–4 dB, presença 2–5 kHz, de-esser 7–9 kHz.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor, lado A, relativo B no breakdown; rolling bass na tônica/quinta.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
