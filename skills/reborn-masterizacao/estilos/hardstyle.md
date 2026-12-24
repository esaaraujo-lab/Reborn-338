# Preset master — Hardstyle (não é techno)

Um instrumento tonal distorcido que ocupa todo o espectro: kick com cauda afinada na tonalidade, reverse bass, leads/screeches. O master precisa proteger a afinação da cauda do kick e o espaço do lead — e aceita o menor PLR do catálogo. Base: `reborn-masterizacao` §6 e `loudness-metering.md`. Fontes: Mixgraph, clearedtodrop (hardstyle), hardwavestudios (hard dance), artefactfx, vixsound, signr, uptrack.

## O som (o que o master tem que entregar)

- **Hardstyle (145–155 BPM):** kick distorcido tonal é a faixa inteira (30 Hz–10 kHz, cauda afinada na tonalidade); reverse bass; leads/screeches em 2–4 kHz; sub e bass acima da média, low-mid cheio.
- **Diferença vs. hard techno (mais próximo):** hard techno é parede de kick + ruído industrial (o master é densidade); hardstyle é **um instrumento tonal distorcido** que ocupa todo o espectro — o master precisa proteger a afinação da cauda do kick e o espaço do lead, e aceita o menor PLR do catálogo.
- **Erro fatal específico:** distorcer o kick *de novo* no master bus — o kick já vem distorcido do mix; o master controla, não distorce de novo.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−7** (faixas: −8 a −5 clearedtodrop; −7 a −9 hardwave; −6 a −5 artefactfx ⚠️ divergência de ~2 LU — centro −7, teto −5) |
| True peak | **−1,0 dBTP club / < −2 dBTP streaming** (cauda tonal gera ISP) |
| PLR | **4–8 dB** (o menor do catálogo) |
| LRA | **2–6 LU** |
| Crest factor | 5–7 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | Checar cauda do kick vs. tonalidade (encurtar se borrar); HP 30 Hz |
| 2 | Multibanda | 200–500 Hz controla boxiness do kick; 2–4 kHz doma harshness do lead; ataque rápido, release no BPM 145–155 |
| 3 | Glue | 2:1, GR 1–3 dB |
| 4 | Clipper (soft, ANTES do limiter) | **1–2 dB** (o kick já clipado no mix não deixa margem; o clipper no master é o que compra loudness sem matar o lead) |
| 5 | Saturação | Leve, 1 dB — o kick já é distorção; saturar de novo no master é o erro fatal |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–110% |
| 7 | Limiter (true-peak, com oversampling) | GR 2–4 dB; teto −2 dBTP |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Cauda do kick desafinada:** a cauda do kick é tonal — se está fora da tonalidade do kit, o master não corrige; volta para o sample/kit.
- **Lead sem espaço:** o lead/screech em 2–4 kHz precisa da multibanda domando o harshness sem matar a presença — se o lead sumiu, a banda 2–4 kHz está pesada demais.
- **Distorcer o kick de novo no master:** o erro fatal — o kick já vem distorcido; o master controla com multibanda + clipper leve, não com saturação pesada.
- **Reverse bass brigando com o kick:** o reverse bass é a melodia do grave — se ele briga com o kick, o problema é o arranjo (o reverse entra entre os kicks, não em cima deles).

## Camelot / roda de produção (revisão 14/12/2026)

- Menor, lado A; cauda do kick afinada na tônica — master não pode desafinar nem mascarar a cauda.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
