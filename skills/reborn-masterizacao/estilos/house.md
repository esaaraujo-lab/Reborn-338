# Preset master — House

Groove acima de densidade: o swing da bateria é o que faz o gênero funcionar. Menos saturação que o techno, menos limiting que o techno — o groove pede dinâmica. Base: `ia-estilos` (house/deep house, tech house) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **House (120–126 BPM):** baixo de notas longas e redondas, 4 no chão + clap no 2 e 4, 303 de apoio com linhas curtas e discretas.
- **Tech house (122–128 BPM):** groove repetitivo, notas curtas e sincopadas, hats abertos no contratempo, 303 em riffs curtos e percussivos.
- **Deep house (120–126 BPM):** groove e sutileza — ver `estilos/minimal-deep.md` para o preset deep dedicado (LUFS mais baixo, menos processamento).
- O house tem menos sub que o techno (28% vs 37% da energia abaixo de 60 Hz) — o grave é redondo, não pesado.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−9 a −7** (medido: −8,2 MasterBar, −9,2 MixGraph; alvos: −9 SIGNR, −7 Brizm, −7 a −5 BornCreative house/tech-house club) |
| True peak | **−1,0 dBTP** |
| LRA | **~6 LU** (5,8 medido) |
| PSR / crest | **~8 dB** (8,1 medido — mais transiente que o techno) |
| Correlação | > 0 (ideal +0,4 a +1,0); medido +0,90 |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 20–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 20–30 ms — preservar o groove/transiente; release auto; GR 1–2 dB |
| 3 | Multibanda | Leve — só se houver problema por faixa; crossovers ~120 Hz / ~2 kHz; GR máx. 2 dB por banda |
| 4 | Saturação | Leve, 1 dB — menos saturação que o techno; o groove vem da dinâmica, não da densidade |
| 5 | Clipper | 1 dB — pouco; o transiente do groove não pode ser cortado |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–115% — o groove pede estéreo nos hats e pads |
| 7 | Limiter | Teto −1,0 dBTP; GR 2 dB — não esmagar o swing |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Groove esmagado:** o erro mais comum — o master de techno aplicado no house mata o swing. Se o groove sumiu, o limiter e o glue estão pesados demais.
- **Clap sem crack:** o clap no 2 e 4 é o marcador do compasso — preservar 2–4 kHz e o reverb curto (hall/plate 1,2–2 s, pre-delay 10–20 ms).
- **Baixo redondo virando sub pesado:** o baixo do house é redondo e melódico, não sub de techno — se o grave ficou pesado demais, o problema está no strip do baixo (§3 da skill), não no master.
- **Tech house com master de house comum:** o tech house aceita um degrau a mais de saturação e clipper (1–2 dB) que o house — o groove é mais percussivo.
- **Hats retos demais:** no house os hats abertos no contratempo marcam o groove — se o master achatou os hats, o swing some junto.

## Relação com os strips

- Strip do kick (§3 da skill): 909 redondo, corpo 50–60 Hz, click 3–5 kHz — o pulso, não o baixo.
- Strip do baixo (§3): notas longas e redondas, poucas notas por compasso — o baixo conversa com os pads.
- Strip do clap (`vozes/808-909.md`): HPF 150–200 Hz, corpo 200–250 Hz, crack 2–4 kHz — o clap é o marcador do compasso.
- Strip dos hats (`vozes/808-909.md`): fechado em semicolcheias 6–12 kHz, aberto no contratempo — o swing vive nos hats.

## Variantes — UK garage e bassline (não justificam preset próprio)

- **UK garage (2-step, 130–140 BPM):** baixo sincopado e vocal — usa **este preset de house** com 2 ajustes: limiter mais leve (GR máx. 1–2 dB) e ataque do compressor mais lento (para o groove sincopado respirar).
- **Bassline / speed garage:** o lado quente do UKG — mesmo preset, com alvos mais quentes: **I −8** (vs. −9 a −7 do house), mais presença de sub (o baixo é o centro), limiter GR até 2–3 dB.
- Não justificaram preset próprio: o que muda é o peso do limiter e a velocidade do ataque — o resto da cadeia é house.

## Camelot / roda de produção (revisão 14/12/2026)

- Maior/mixolídio e menor dórico, lado B aparece; relativo A↔B é a transição clássica.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
