# Preset master — Drum and Bass

O mais alto de todos os gêneros em LUFS medido — mas com o sub a carregar o peso e o break a respirar. A bateria corre a 174 enquanto o baixo anda na metade da velocidade. Base: `ia-drum-and-bass` (14 subestilos, sound design de sub/reese/break, harmonia por subestilo) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Tempo 170–176 BPM, padrão 174.** Two-step: kick no tempo 1, snare no 2, segundo kick logo antes do 4, snare no 4. Hats em colcheias ou semicolcheias, ghost snares entre os hits principais.
- **Grave em duas camadas:** sub limpo (seno, mono, abaixo de ~100 Hz, o peso) + reese/mid bass (o caráter, acima do sub). Low-cut no reese perto de 90 Hz; grave mono abaixo de 200 Hz.
- **Break picado:** o break de funk/soul cortado em hits e rearranjado, nunca o loop tocando reto. High-pass a partir de ~200 Hz para o kick programado ser dono do grave.
- **Energia por faixa (MasterBar):** DnB reparte sub/grave/low-mid quase por igual (28–29% cada) — diferente do techno, que concentra no sub (37%).

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−8 a −5** (medido: −5,3 MasterBar — o mais alto de todos os gêneros medidos — vs −6,5 MixGraph; alvos: −6 SIGNR, −7 MAGOS, −8 ±2 Unveil, −10 a −8 TrackScore) |
| True peak | **−1,0 dBTP** (−1,5 a −2,0 recomendado para streaming — sub + transientes geram ISP) |
| LRA | **3–6 LU** (Unveil) / 6,4 LU medido (MasterBar) |
| PLR / crest | **~7 dB**; breakdown→drop ≥4–6 dB de diferença (o contraste é o impacto) |
| Centroide espectral | ~2600 Hz (brilhante) |
| Correlação | > 0 (ideal +0,4 a +1,0); medido +0,84 |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 20–30 ms — preservar o transiente da snare; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~2 kHz. Banda grave: ratio 2:1, attack lento 30–50 ms, release 300–500 ms, GR 1–2 dB — controlar o sub sem tocar o break. Banda média: reese/neuro — ratio 2:1, GR máx. 3 dB. Banda aguda: hats/break — ratio 2:1, GR máx. 3 dB |
| 4 | Saturação | Leve, 1–2 dB — o baixo já é distorcido por natureza no neuro; não empilhar saturação sobre distorção |
| 5 | Clipper | 1–2 dB no master; **clip/limit no drum bus antes do master** (o bus de bateria leva o clipper, o master leva o resto) |
| 6 | Imager | Mono abaixo de 150–200 Hz (grave mono <200 Hz, `ia-drum-and-bass`); width 100–115% |
| 7 | Limiter | Teto −1,0 dBTP (−1,5 a −2,0 para streaming); GR 2–3 dB nas partes mais altas |
| 8 | Dither | Só ao reduzir para 16-bit |

## Por subestilo (o alvo muda dentro da faixa)

| Subestilo | LUFS (lado da faixa) | Nota de master |
|---|---|---|
| Liquid | −8 a −7 (lado baixo) | Menos agressivo; o sub CANTA e segue a harmonia; acordes com 7ª e 9ª — não esmagar a harmonia |
| Neurofunk / techstep / darkstep | −6 a −5 (lado alto) | Mais agressivo; baixo distorcido e reamostrado; pedal de tônica — o master pode pesar |
| Jungle / ragga jungle | −7 a −6 | Break orgânico, baixo dub — menos limiting, preservar o swing do break picado |
| Rollers | −7 a −6 | Um groove, uma bassline — uma nota errada repete 16 compassos; o master não esconde desafinação |
| Jump up / dancefloor | −6 a −5 | Riff saltitante e gancho — o baixo é o gancho, tem que estar na frente |
| Deep / halftime / atmospheric | −8 a −7 | Espaço e peso lento — menos denso, preservar o silêncio entre os hits |
| Drumfunk | −7 a −6 | O break é o instrumento — ghost notes e variações de velocidade não podem ser achatadas |
| Hardstep | −6 a −5 | Poucos elementos, cada um com peso máximo |

## O que observar (erros típicos)

- **O sub é dono do grave:** kick curto com pouco sub — o baixo é dono do grave. Kick de DnB com cauda longa borra o próximo hit a 174 BPM (uma semicolcheia dura ~86 ms).
- **O break precisa respirar:** não esmagar os ghost notes com compressão demais — o break picado vive das variações de velocidade.
- **A snare ancora o break:** preservar o crack 2–5 kHz e o corpo 150–250 Hz. Snare sem crack é break sem cara.
- **Sub fora da tonalidade:** o defeito mais audível do mod — o master não corrige. Volta para o kit (`ia-drum-and-bass` checklist).
- **Reese fora de ±25–38 cents:** desafinação, não caráter — o batimento vira erro.
- **Breakdown sem contraste:** se o breakdown está no mesmo volume que o drop, o drop não bate. O contraste breakdown→drop (≥4–6 dB) é o impacto.

## Relação com os strips

- Strip do sub (§3 da skill): seno limpo e mono 30–90 Hz, high-cut ~125 Hz, raiz entre E1 e A1 (41–55 Hz).
- Strip do reese (§3): serras desafinadas ±25–38 cents, notch varrendo 200 Hz–2 kHz, glide 100–300 ms, low-cut ~90 Hz, distorção só nos médios.
- Strip do break (`vozes/808-909.md`): snare seca e presente, hats em semicolcheias 6–12 kHz, break com high-pass ~200 Hz.
- Ducking (§4 da skill): sub com ducking sob o bumbo — o kick programado é dono do grave no instante do hit.

## Camelot / roda de produção (revisão 14/12/2026)

- Eólio/dórico/frígio por subestilo, miolo 4A–9A; raiz do sub E1–A1 (41–55 Hz). Grave mono abaixo de 200 Hz (`ia-drum-and-bass`), não 120.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
