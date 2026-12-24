# Preset master — Dubstep / brostep

Half-time 140 BPM, sub sine sustentado e melódico, growl/reese distorcido — e o clipper é obrigatório aqui (a snare chega 6 dB acima do resto; sem clipper o limiter bombeia a faixa inteira). Base: `reborn-masterizacao` §6 e `loudness-metering.md`. Fontes: Mixgraph (900 lançamentos, dubstep −6,0 LUFS mediana), clearedtodrop (bass music), signr, uptrack, artefactfx, edmtemplates.

## O som (o que o master tem que entregar)

- **Tempo 140 BPM, half-time:** a bateria sente ~70 BPM; o sub é sustentado e melódico (não pulso curto); o drop é construído no growl.
- **Sub sine 40–60 Hz é o centro emocional;** mid-bass growl/reese distorcido em 100–300 Hz; topo arejado, snare estalada em 2–4 kHz.
- **Diferença vs. DnB (mais próximo):** half-time 140 BPM (não break 174), sub sustentado e melódico (não pulso curto), drop construído no growl — o DnB preserva break/snare; o dubstep preserva sub/growl. O clipper é obrigatório aqui, opcional no DnB.
- **Brostep / tearout (o lado agressivo):** mais alto e mais distorcido — LUFS no teto da faixa (−5 a −4).

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−6** (mediana −6,0; faixa −9 a −6 em guias conservadores, −5 a −4 em tearout/brostep agressivo ⚠️ divergência de 2 LU entre fontes — usar −6 como centro, −5 como teto) |
| True peak | **−1,0 dBTP club / < −2 dBTP streaming** (sub sustentado gera ISP) |
| PLR | 5–9 dB |
| LRA | 3–8 LU |
| Crest factor | 5–8 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HP 25–30 Hz; corte 300–500 Hz boxiness; +1 dB ar 10–12 kHz |
| 2 | Clipper (soft, ANTES do limiter) | **2–3 dB** — a snare chega 6 dB acima do resto; sem clipper o limiter bombeia a faixa inteira |
| 3 | Glue | Ratio 1,5:1–2:1; attack 20–30 ms; release auto; GR 1–2 dB |
| 4 | Multibanda | Leve — só banda grave, 2:1, GR 1–2 dB |
| 5 | Saturação | 1–2 dB — o growl já é distorcido por natureza; não empilhar |
| 6 | Imager | Mono <150 Hz, side ≥12 dB abaixo do mid |
| 7 | Limiter (true-peak) | Release médio; GR 2–3 dB; teto −2 dBTP |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Limiter bombeando a faixa inteira:** a snare escapa do controle — o clipper antes do limiter é obrigatório, não opcional.
- **Sub sem peso:** o sub sine 40–60 Hz é o centro emocional — se o sub some, o drop não existe. Checar em mono: o sub tem que estar lá.
- **Growl sem definição:** o mid-bass distorcido em 100–300 Hz precisa de espaço — o corte de 300–500 Hz no EQ corretivo é o que abre esse espaço.
- **Brostep com master de dubstep comum:** o tearout aceita LUFS no teto (−5 a −4) e mais distorção — mas o clipper continua sendo o que compra loudness, não o limiter sozinho.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor/frígio, lado A, raiz grave; sub melódico segue a tônica — mono <150 Hz cobre o fundamental.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
