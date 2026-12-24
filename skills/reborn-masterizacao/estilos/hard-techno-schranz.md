# Preset master — Hard Techno / Schranz

O extremo da fábrica: kick distorcido + rumble, repetição hipnótica, quase nada melódico. O master mais agressivo do Reborn — e o que mais depende do clipper. Base: `ia-hard-techno` (subestilos, o kick como baixo, harmonia no extremo) e `reborn-masterizacao` §6.

## O som (o que o master tem que entregar)

- **Hard techno moderno (145–160 BPM):** implacável e industrial — kick distorcido + rumble, percussão ocupada fora do tempo, atmosfera metálica, stabs de rave. O kick faz ritmo E baixo.
- **Schranz (150–160 BPM, 170+ no pico):** o extremo — kick em loop saturado é o track; sem melodia; a harmonia é a afinação do kick e a textura do loop. Sem medição separada de schranz: usa os valores de hard techno e anota que schranz é o extremo superior da faixa.
- **Hardgroove (135–145 BPM):** o hard mais dançante — groove tribal, percussão rolante, menos distorção, mais groove. Usa o mesmo preset com o clipper e a saturação um degrau abaixo.
- O rumble vive em 40–120 Hz, na mesma nota raiz do kick. Rumble fora da tonalidade do kick é dissonância no grave — o defeito mais audível do estilo.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−6 a −4** (medido: −6,7 MasterBar, −7,3 MixGraph; alvos: −6/−4 Armon, −6 a −4 njoerd) |
| True peak | **−0,3 dBTP club / −1,0 dBTP streaming** |
| LRA | **4–8 LU** |
| Crest / PSR | **4–6 dB** (o mais baixo de todos os estilos — é o som esmagado por escolha) |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3 da skill) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HPF 25–30 Hz, 12 dB/oct; corte cirúrgico 2–4 dB em ressonância (geralmente 200–350 Hz); shelf de ar +1 dB @ 12–16 kHz — contido: agudos agressivos, mas não doloridos |
| 2 | Glue | Ratio 2:1; attack 10–20 ms; release auto; GR 1–2 dB |
| 3 | Multibanda | Crossovers ~120 Hz / ~2 kHz. Banda grave: ratio 2:1, attack 30–50 ms, release 300–500 ms, GR 1–2 dB — controlar o rumble sem matar o soco. Banda média: ratio 2:1, GR máx. 3 dB. Banda aguda: ratio 2:1–3:1, GR máx. 3 dB |
| 4 | Saturação | Serial overdrive → clipper; drive 2–3 dB, mix 70–100%. A distorção nasce na saturação do grave, não no agudo |
| 5 | Clipper | **2–4 dB** — o mais pesado dos estilos. O clipper faz o trabalho de loudness aqui, não o limiter |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–110% (o som é centrado no kick — largura demais tira o peso) |
| 7 | Limiter | Teto −0,3 dBTP club / −1,0 dBTP streaming; GR 2–3 dB nas partes mais altas. Nunca deixar o limiter fazer o trabalho do clipper |
| 8 | Dither | Só ao reduzir para 16-bit |

## Balanço tonal

- **Grave (20–120 Hz):** dominante — o rumble 40–120 Hz na raiz do kit é o som. Mono sempre.
- **Low-mid (120–500 Hz):** controlado — é onde a lama mora; o corte de 200–350 Hz no EQ corretivo é o que deixa o kick respirar.
- **Médios (500 Hz–2 kHz):** o rosnado do reese e o corpo do kick distorcido.
- **Agudos (2–12 kHz):** agressivos — click do kick (2–4 kHz) e hats (6–12 kHz) — mas sem dor: se o agudo dói, tira 1–2 dB em 3–5 kHz, não aperta o limiter.

## Por subestilo — ajustes na cadeia

Um subestilo por mod (`ia-hard-techno` D-1). O preset acima é o de hard techno moderno; cada subestilo muda um degrau da cadeia:

| Subestilo | Ajuste na cadeia master |
|---|---|
| Hard techno moderno (145–160 BPM) | O preset base desta página, sem ajuste |
| Schranz (150–160, 170+ no pico) | Extremo superior da faixa de LUFS (−5 a −4); clipper 3–4 dB; saturação mix 100%; quase nada melódico — o master não precisa preservar lead nem pad, só o loop do kick. A harmonia é a afinação do kick: se o kick está desafinado, nenhum master corrige |
| Hardgroove (135–145 BPM) | Um degrau abaixo em tudo: clipper 1–2 dB, saturação drive 1–2 dB mix 50–70%, LUFS −7 a −6. O groove tribal e a percussão rolante pedem transiente — o limiter trabalha leve (GR ≤ 2 dB) para o swing sobreviver |
| Industrial hard techno (130–150 BPM) | Saturação um degrau acima no grave (o metal é textura principal); banda aguda da multibanda com ratio 2:1–3:1 para domar o metal sem matar o ataque; dissonância intencional nos metais — o master não "corrige" dissonância de metal |
| Hardcore / gabber (160–200 BPM, fronteira) | Kick tonal superdistorcido — o clipper pode ir a 4 dB; LUFS no extremo superior (−5 a −4); acima disto já não é techno, é hardcore — o preset é o mesmo, só mais pesado. Se o kick perder o click, volta a distorção (o teste é ouvir o click) |
| Hardstyle (vizinho, NÃO é techno) | Não usa este preset: o hardstyle é kick + reverse-bass (o baixo reverso é a melodia) e leads eufóricos — o reverse-bass pede controle de banda grave diferente (a multibanda segura o reverse sem matar o kick). Um mod de hard techno com reverse-bass é mistura de estilos |

## O que observar (erros típicos)

- **O click do kick sumiu:** passou da distorção. O teste é ouvir o click: se o click sumiu, volta a saturação e o clipper um degrau.
- **Rumble fora da tonalidade do kick:** o defeito mais audível — a distorção amplifica a desafinação e o grave vira lama. Volta para o sample, não para o master.
- **Limiter respirando a cada kick:** o limiter está fazendo o trabalho do clipper. Sobe o clipper (2–4 dB) e alivia o limiter (GR ≤ 3 dB).
- **Schranz com lead melódico:** deixa de ser schranz. O master não corrige mistura de estilos — volta para o kit (`ia-hard-techno` D-3).
- **Hardgroove com o mesmo clipper do schranz:** o groove morre. No hardgroove, clipper 1–2 dB e saturação um degrau abaixo.

## Relação com os strips

- Strip da 303 (§3 da skill): grave, cutoff contido — a 303 ácida entra por cima do kick, não briga com ele.
- Strip do kick (§3 + `vozes/808-909.md`): o kick distorcido em três camadas (click 2–4 kHz, corpo 40–120 Hz, cauda/rumble) já chega com o caráter — o master só empurra.
- Ducking (§4 da skill): sub limpo por baixo do kick distorcido, notas fora do tempo do kick — sem ducking, kick e sub se somam e o grave estoura.

## Camelot / roda de produção (revisão 14/12/2026)

- Eólio/frígio, raiz grave 4A–6A típico; código do kit = código do kick/sub. Rumble na mesma raiz (40–120 Hz).
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
