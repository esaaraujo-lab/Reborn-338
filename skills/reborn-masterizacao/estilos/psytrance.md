# Preset master — Psytrance / Goa Trance

Bassline rolante em semicolcheias, kick seco e dominante, leads ácidos/brilhantes — e o master protege o pump kick/bass, não o lift do breakdown. Base: `reborn-masterizacao` §6 e `loudness-metering.md`. Fontes: Mixgraph (psy −7,9 LUFS mediana), phaseforge (mastering psytrance), clearedtodrop, signr, uptrack.

## O som (o que o master tem que entregar)

- **Psytrance (138–150 BPM):** bassline rolante em semicolcheias (off-beat), kick seco e curto, leads ácidos/brilhantes em 2–6 kHz, FX psicodélicos largos no topo.
- **Goa trance:** o lado orgânico/ácido — entra no mesmo preset (mesmos alvos; só o timbre muda no mix, não no master).
- **Diferença vs. trance (mais próximo):** trance usa bass off-beat + supersaw + breakdown melódico longo; psy usa bass rolante contínuo + kick dominante + menos breakdown — o master do psy protege o **pump kick/bass**, o do trance protege o **lift do breakdown**.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−8** (mediana −7,9; faixa −7 a −9 medida em lançamentos reais) |
| True peak | **−1 dBTP** |
| PLR | 6–9 dB |
| LRA | 4–7 LU |
| Crest factor | 6–8 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HP 30 Hz; −1 dB 300 Hz; +1 dB 3–5 kHz (presença do lead) |
| 2 | Mono de graves | **Mono <150 Hz rigoroso** (checar fold-down: qualquer perda de energia = reprova) |
| 3 | Glue | Ratio 1,5:1–2:1; attack 10–30 ms; release auto; GR 1–2 dB |
| 4 | Sidechain | **Bass ao kick de 3–5 dB** (não 8–10 dB — pumping além disso soa amador) |
| 5 | Multibanda | Leve no low-mid; ratio 2:1, GR 1–2 dB |
| 6 | Saturação | 1–2 dB |
| 7 | Clipper | 1–2 dB |
| 8 | Imager | Mono <150 Hz; width 100–115% |
| 9 | Limiter (true-peak) | Release sincronizado ao BPM (138–150); GR 2–3 dB; teto −1 dBTP |
| 10 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Pump exagerado:** sidechain de 8–10 dB soa amador — 3–5 dB é o ponto; o pump tem que ser sentido, não ouvido como efeito.
- **Grave sumindo em mono:** mono <150 Hz rigoroso — se o fold-down perde energia, o grave some no PA. Checar sempre.
- **Bass rolante virando borrão:** o baixo corrido pede kick seco e curto por baixo — se o kick tem cauda longa, o grave borra.
- **Lead sem presença:** o lead ácido/brilhante vive em 2–6 kHz — o boost de +1 dB em 3–5 kHz é o que o coloca na frente sem subir o volume.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor/frígio, lado A; bassline rolante na tônica, kick seco afinado nela.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
