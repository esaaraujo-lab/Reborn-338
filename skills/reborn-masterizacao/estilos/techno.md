# Preset master — Techno (peak-time / driving)

Escuro e funcional: energia implacável, kick duro e direto, o groove carrega. O techno tem mais sub que o house (37% vs 28% da energia abaixo de 60 Hz). Base: `ia-techno` (Detroit, Berlin, minimal, dub, industrial, acid) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Peak-time / driving (125–140 BPM):** kick pesado em 4 no chão, baixo de nota única ou linha mínima, quase nada melódico — o groove carrega.
- **Detroit (120–135 BPM):** quente e melódico — strings, acordes e melodias sobre drum machines. O master é mais leve aqui.
- **Berlin (125–135 BPM):** escuro e funcional — sets longos, pouca melodia, o kick é o metrônomo.
- **Minimal (120–128 BPM):** poucos elementos, micro-variações — cada som tem que ser perfeito porque nada esconde erro.
- **Dub (115–125 BPM):** lento e espaçoso — um acorde em eco e reverb infinitos, sub-bass em destaque.
- **Industrial (130–145 BPM):** metálico e abrasivo — distorção, ruído e atmosfera opressiva.
- **Acid (130–145 BPM):** a 303 protagonista — ver `estilos/acid.md` para o preset acid dedicado.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−8 a −6** (medido: −6,5 MasterBar, −8,6 MixGraph peak-time; Burnish club −7,0; alvos −8 v-rma/BornCreative/SIGNR) |
| True peak | **−0,3 dBTP club (teto, §6.1) / −1,0 dBTP streaming** |
| LRA | **~5 LU** (4,7 medido) |
| PSR / crest | **~6,6 dB**; crest alvo 9 dB (Burnish) |
| Correlação | > 0 (ideal +0,4 a +1,0); medido +0,87 |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 20–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Glue | Ratio 1,5:1–2:1; attack 10–30 ms; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~1 kHz / ~6 kHz (4 bandas) ou ~200 Hz / ~2 kHz (3 bandas). Banda grave: ratio 2:1, attack 30–50 ms, release 300–500 ms, GR 1–2 dB. Demais bandas: ratio 2:1, GR máx. 3 dB |
| 4 | Saturação | **3,2 dB drive / 45% blend** (perfil techno Burnish) — presença sem agressão |
| 5 | Clipper | 1–2 dB dos picos mais altos |
| 6 | Imager | Mono abaixo de **130 Hz** (Burnish techno); width 100–115% |
| 7 | Limiter | Teto −1,0 dBTP streaming, −0,8 a −0,1 dBTP club; GR 2–3 dB nas partes mais altas |
| 8 | Dither | Só ao reduzir para 16-bit |

## Por subestilo (o alvo muda dentro da faixa)

| Subestilo | Nota de master |
|---|---|
| Detroit | Mais quente, pads e acordes soul são o coração — saturação e clipper um degrau abaixo; o master não pode endurecer o Detroit |
| Berlin | Escuro e funcional — o grave é o centro; mono abaixo de 130 Hz com rigor; o kick é o metrônomo, não deixar o limiter respirar a cada kick |
| Minimal | Poucos elementos — cada som tem que ser perfeito; menos processamento (a multibanda só se houver problema por faixa); o espaço vazio é o som |
| Dub | Espaço e eco — preservar o reverb e o delay; o sub é a harmonia; não achatar o eco com compressão demais |
| Industrial | Metal e dissonância — saturação mais presente; a raiz do kick e do sub segura o centro |

## Por subestilo — ajustes na cadeia

| Subestilo | Ajuste na cadeia master |
|---|---|
| Detroit (120–135 BPM) | Mais quente: saturação drive 2 dB mix 50% (calor, não agressão); clipper 1 dB; LUFS −8 a −7. Pads e acordes soul são o coração — o master não pode endurecer o Detroit |
| Berlin (125–135 BPM) | O preset base desta página. Mono abaixo de 130 Hz com rigor; o kick é o metrônomo — não deixar o limiter respirar a cada kick |
| Minimal (120–128 BPM) | Menos processamento: multibanda só se houver problema por faixa (geralmente não precisa); saturação 0,5–1 dB; clipper 0,5–1 dB; LUFS −9 a −8. O espaço vazio é o som — o master pesado é o erro |
| Dub (115–125 BPM) | O eco é o som: glue com attack 30 ms e GR 1 dB para não achatar o delay; limiter GR 1–2 dB; LUFS −10 a −9. Se a compressão achata o delay, o dub morre |
| Industrial (130–145 BPM) | Saturação um degrau acima no grave; banda aguda da multibanda ratio 2:1–3:1 para domar o metal; LUFS −8 a −6. A dissonância dos metais é intencional — o master não "corrige" dissonância |
| Acid (130–145 BPM) | Ver `estilos/acid.md` — preset acid dedicado (a 303 é a protagonista e os picos de ressonância 1–4 kHz se controlam antes do master) |

## O que observar (erros típicos)

- **Limiter respirando a cada kick:** o kick é o metrônomo da pista — igual e firme, sem variação. Se o limiter bombeia a cada kick, o clipper tem que fazer mais trabalho (sobe o clipper, alivia o limiter).
- **Kick e sub na mesma faixa no mesmo instante:** um deles perde. Ducking (§4 da skill) ou arranjo — notas de baixo fora do tempo do kick.
- **Minimal com master pesado:** no minimal, o master pesado é o erro — não há nada para esconder, e o processamento aparece. Menos é mais.
- **Dub com o eco achatado:** o eco é o som — se a compressão achata o delay, o dub morre.
- **Detroit endurecido:** o Detroit é quente e soul — o master de peak-time aplicado no Detroit tira o calor.

## Relação com os strips

- Strip do kick (§3 da skill): redondo e socado, corpo 40–120 Hz, click 2–4 kHz, cauda curta; distorção leve ou nenhuma (exceto industrial).
- Strip do sub (§3): seno limpo e mono 30–90 Hz, high-cut ~125 Hz — o peso que se sente.
- Strip da 303 (§3): por subestilo — Detroit melódica, Berlin textura, minimal evento, acid protagonista (`estilos/acid.md`).

## Camelot / roda de produção (revisão 14/12/2026)

- Menor natural/dórico, miolo 5A–9A; Detroit pode ir ao B (maior, lado soul).
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
