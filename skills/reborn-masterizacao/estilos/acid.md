# Preset master — Acid (house / techno / trance)

O squelch da TB-303: a 303 é o baixo E o ponto central. O master não pode afogar a 303 — e os picos de ressonância (1–4 kHz) têm que ser contidos antes do master, no strip da 303. Base: `ia-techno` (acid), `ia-estilos` (acid house/techno) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Acid house (120–135 BPM):** linha 303 com slides longos e acentos fora do tempo, cutoff subindo, ressonância alta — a 303 é a protagonista.
- **Acid techno (130–145 BPM):** 303 ácida e rápida por cima do kick redondo em 4 no chão; resto do kit discreto para a 303 brilhar.
- **Acid trance:** 303 rápida e hipnótica, arpejo — ver `estilos/trance.md` para o lado trance do preset.
- A 303 é o baixo e a melodia ao mesmo tempo. Não há baixo separado: a linha ácida faz os dois papéis.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−9 a −8** (acid trance −8 a −9 club; SONAA −8: "ficar em −8 LUFS sem limiter excessivo"; acid techno idem) |
| True peak | **−1,0 dBTP** |
| PLR / crest | **8–10 dB no drop** (trance) |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz, 12 dB/oct; **conter os picos de ressonância 1–4 kHz ANTES do master** — EQ dinâmico −3–6 dB no pico (o trabalho principal é no strip da 303, §3 da skill); shelf de ar +1 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 10–30 ms; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~2 kHz. Banda média controla a ressonância da 303: ratio 2:1, attack 10 ms, GR 2–3 dB. Banda grave: ratio 2:1, attack 30–50 ms, GR 1–2 dB |
| 4 | Saturação | 1–2 dB — a 303 já é distorcida por natureza; saturar mais embaça o squelch |
| 5 | Clipper | 1–2 dB dos picos mais altos |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–115% |
| 7 | Limiter | Teto −1,0 dBTP; GR 2–3 dB — sem limiter excessivo (SONAA: ficar em −8 LUFS sem esmagar) |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **303 afogada pelo master:** a 303 é a protagonista — se o master achatou o squelch, o glue e a multibanda estão pesados demais na banda média.
- **Pico de ressonância estourando no master:** o pico 1–4 kHz tem que ser contido no strip da 303 (§3 da skill: EQ dinâmico −3–6 dB no pico), não no master. O master não corrige ressonância.
- **Cutoff achatado:** o cutoff subindo ao longo da frase é o arco — a compressão demais achata o movimento do filtro. Um parâmetro por vez: se o cutoff se move, o resto fica parado.
- **Kick com cauda longa borrando o slide:** kick de acid tem cauda curta para não borrar o slide da 303.
- **303 fina e aguda:** nas demos do dono a 303 é GRAVE — notas baixas, cutoff contido. Uma 303 fina e aguda é defeito, e nenhum master corrige.

## Relação com os strips

- Strip da 303 (§3 da skill): HPF 30–40 Hz; EQ dinâmico −3–6 dB no pico de ressonância (1–3 kHz, até 4 kHz); FET 4:1, attack 1–3 ms, release ~50 ms, GR 3–6 dB; overdrive pós-303 mix 30–100%; cutoff 25–35%, ressonância 60–85%, env mod 50–70%, decay 30–50%, accent 50–80%.
- Strip do kick (§3): redondo em 4 no chão, cauda curta — para a 303 ter chão.

## Camelot / roda de produção (revisão 14/12/2026)

- Frígio/eólio, lado A; a 303 manda na chave — kit afina pela 303 (`reborn-teoria-musical` §10). Raiz grave da 303: HPF do master abaixo do fundamental dela.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
