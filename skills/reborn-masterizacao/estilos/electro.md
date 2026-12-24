# Preset master — Electro (electro house / big-room)

Kick enorme, supersaw largo, loudness muito alta. O electro é o estilo onde o clipper faz o punch — e onde o limiter sozinho esmaga tudo. Base: `ia-estilos` (electro) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Electro (110–130 BPM):** baixo com linhas funk, slides e acentos marcados; bumbo com padrão eletro sincopado; 303 em linhas melódicas com slides.
- **Electro house / big-room (126–132 BPM):** kick enorme, supersaw largo, loudness muito alta — o som grande de festival.
- O kick enorme não pode engolir o baixo; o supersaw largo pede largura, mas o centro (kick/baixo) fica mono.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−7** (SIGNR; EDM/big-room −6,7 medido MasterBar) |
| True peak | **−1,0 dBTP** |
| LRA | — (usar 4–7 LU, faixa EDM) |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 2:1; attack 10–20 ms; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~1 kHz / ~6 kHz. Banda grave: ratio 2:1–3:1, GR 2–3 dB — o kick enorme precisa de controle. Banda aguda: ratio 2:1, GR máx. 3 dB |
| 4 | Saturação | 2–3 dB — presente, o som é grande |
| 5 | Clipper | **2–3 dB no kick** — o clipper é o punch do electro |
| 6 | Imager | Mono abaixo de 120 Hz; width 110–130% — o supersaw pede largura |
| 7 | Limiter | Teto −1,0 dBTP; GR 2–3 dB — clipper + limiter, nunca limiter sozinho |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Kick engolindo o baixo:** o kick enorme e o baixo brigam no grave — ducking (§4 da skill) ou o baixo fora do tempo do kick.
- **Supersaw engolindo o centro:** o supersaw largo pede largura, mas se a largura vazar para o grave, o kick some em mono. Mono abaixo de 120 Hz com rigor.
- **Limiter sozinho a 6+ dB:** o som esmagado de festival é clipper + limiter — o limiter sozinho bombeia e mata o transiente do kick.
- **Electro com master de house:** o electro pede mais saturação e clipper que o house — o som é grande por escolha, não por acidente.
- **Baixo funk sem groove:** no electro o baixo tem slides e acentos marcados — se o master achatou o baixo, o funk some.

## Relação com os strips

- Strip do kick (§3 da skill): enorme — corpo 50–60 Hz, click 3–5 kHz, clipper 2–3 dB no bus.
- Strip do baixo (§3): linhas funk com slides e acentos — o baixo é melódico, não só peso.
- Strip do lead/supersaw (§3): HPF 150–300 Hz, "money freq" 2–3 kHz boost +2–4 dB, presença 2–5 kHz, de-esser 7–9 kHz.
- Strip da 303 (§3): linhas melódicas com slides — a 303 apoia o baixo funk, não briga com ele.

## Variantes — Breaks / breakbeat (não justifica preset próprio)

- **Breaks (130–140 BPM):** usa o **preset de electro** (ou de techno) com limiter mais leve (GR máx. 1–2 dB), ataque do limiter mais lento e clipper **só no snare**, nunca no break inteiro — o break é a identidade do estilo e o limiter pesado o achata.
- Não justifica preset próprio: o que muda é o peso do limiter e o clipper localizado — o resto da cadeia é electro/techno.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor/maior conforme linha funk; relativo A↔B comum. Kick sincopado afinado na tônica.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
