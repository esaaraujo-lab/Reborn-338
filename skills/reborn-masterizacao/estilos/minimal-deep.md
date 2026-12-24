# Preset master — Deep House / Minimal / Deep Tech

Poucos elementos, espaço, micro-variações, groove profundo. O master mais leve do Reborn — a dinâmica É o estilo, e o espaço vazio é o som. Base: `ia-techno` (minimal, dub) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Deep house (120–126 BPM):** groove e sutileza — poucos elementos, baixo redondo, pads e vocais soul.
- **Minimal (120–128 BPM):** kit enxuto — kick, hats, uma linha de synth; cada som tem que ser perfeito porque nada esconde erro; variação de filtro e ritmo, não de notas.
- **Deep tech (120–128 BPM):** o lado tech do deep — groove profundo e hipnótico, micro-variações.
- **Dub (115–125 BPM):** lento e espaçoso — um acorde em eco e reverb infinitos, sub-bass em destaque, a mesa de mixagem como instrumento.
- O master adiciona nível aos hits, não ao silêncio entre eles.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−10 a −9** (medido: −10,3 MixGraph minimal/deep tech e deep house; alvos: −10 DeepClass, mediana de 21 faixas, LRA 1,5–8,1 LU, TP −1,3 a −0,5; −9 ZERRRO minimal, −8 para deep tech lado tech-house) |
| True peak | **−1,0 dBTP** |
| LRA | **até 8 LU** |
| Crest | **9,5–12,5 dB** (o mais alto dos estilos — transiente vivo) |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 20–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1 dB @ 12–16 kHz — contido |
| 2 | Glue | Ratio 1,5:1; attack 30 ms — o mais lento, preservar o transiente do groove; release auto; GR 1 dB |
| 3 | Multibanda | Só se houver problema por faixa — geralmente não precisa. Se precisar: banda grave só, crossover ~120 Hz, attack lento, GR 1–2 dB |
| 4 | Saturação | 0,5–1 dB — mínima; o espaço é o som |
| 5 | Clipper | 0,5–1 dB — mínimo |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–110% — discreto |
| 7 | Limiter | Teto −1,0 dBTP; GR 1–2 dB — o limiter quase não trabalha |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Master pesado no minimal:** o erro mais comum — no minimal não há nada para esconder, e o processamento aparece. Menos é mais: se o master está fazendo mais de 1–2 dB em qualquer bloco, o problema está no canal ou no sample.
- **Eco achatado no dub:** o eco é o som — se a compressão achata o delay e o reverb, o dub morre. O dub pede o limiter mais leve de todos.
- **Espaço preenchido:** o silêncio entre os hits faz parte da música. Se o master subiu o ruído de fundo e o espaço sumiu, o glue e o limiter estão pesados.
- **Deep house endurecido:** o deep house é groove e sutileza — o master de techno aplicado no deep tira o calor.
- **Cada som tem que ser perfeito:** no minimal, um hat errado aparece porque não há mais nada na mixagem. O master não corrige sample errado — volta para o kit.

## Relação com os strips

- Strip do kick (§3 da skill): preciso e limpo, quase clínico — qualquer sujeira no kick aparece.
- Strip do baixo (§3): quase ausente ou de uma nota só — o grave é o kick e o sub.
- Strip do pad (§3): no deep, o pad é o acorde — HPF 100–250 Hz, corte 300–500 Hz, largura 50–70%.
- No minimal: sem pads — o espaço vazio é o som.

## Camelot / roda de produção (revisão 14/12/2026)

- Menor dórico/eólio, lado A; dub = pedal de um acorde — sub é a harmonia.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
