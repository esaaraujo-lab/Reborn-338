# Loudness, metering e entrega

LUFS, true peak, LRA, PSR, PLR e crest factor em profundidade — como medir, como ler durante o trabalho e como entregar. Base: ITU-R BS.1770-5 (nov/2023), EBU R128 / Tech 3341/3342. Fontes: libsonare, wearethemusicmakers, freeaimastering, hardwavestudios, gazillionindustries, audiolab.tools, audioaudit.io, jsm-loudness, unveilmusic, mastering.to, larslentzaudio, clearedtodrop, numastudio, fasttool, thesoundgroup, soundbridge, orphiq, bchillmix, github-wiki tronador, weaponsounds, quantaramusic, musicproductionwiki, elstraymastering, edu.garnishmusicproduction, masteringthemix, aicreativa, evsrecords.

## 1. LUFS em profundidade

**Base:** ITU-R BS.1770 (vigente BS.1770-5, nov/2023) + EBU R128 / Tech 3341. K-weighting: high-pass que corta grave profundo + shelving ~+4 dB acima de ~1,5–2 kHz (cabeça/ouvido). Fórmula por bloco: `−0,691 + 10·log10(Σ mean-square)`. 1 LU = 1 dB. Um seno 1 kHz a 0 dBFS em mono lê ≈ −3,0 LUFS; em estéreo ≈ 0 LUFS (potências somam).

| Leitura | Janela | Gating | Para que serve na masterização |
|---|---|---|---|
| **Momentary (M)** | 400 ms deslizante, blocos a cada 100 ms (75% overlap) | **Não** | Seguir cada hit/drop em tempo real; Mmax = o 400 ms mais alto da faixa. Reage a kick/snare isolados |
| **Short-term (S)** | 3 s deslizante, atualizado ≥10×/s | **Não** | Comparar seções: drop vs. breakdown vs. intro. Smax = os 3 s mais altos. É a leitura de trabalho durante o ajuste do limiter |
| **Integrado (I)** | Faixa inteira | **Sim** | Único número que as plataformas normalizam e que vai na spec de entrega. Nunca julgar seção por ele |

**Gating do integrado (BS.1770):** blocos de 400 ms → **gate absoluto −70 LUFS** descarta silêncio → média dos sobreviventes → **gate relativo −10 LU** abaixo dessa média descarta o resto (era −8 LU até 2011). Consequência prática: intro/fade quieto quase não baixa o integrado; breakdown longo e audível (acima do gate relativo) baixa sim. **LRA usa outro gate relativo (−20 LU)** — confundir os dois é erro comum nas fontes.

**Como ler durante o trabalho:** ajuste com **S** (o drop tem que estabilizar no alvo; se S oscila >2 LU dentro do drop, o limiter está bombeando ou o arranjo é irregular); confira **M** só para picos de transiente (Mmax muito acima de Smax = kick/snare escapando do controle); valide no fim com **I** (faixa inteira, do início ao fim, sem loop de seção).

**M/S típicos — drop vs. breakdown (valores de referência, não norma):**

| Estilo (club master) | I alvo | S drop | S breakdown | Mmax drop |
|---|---|---|---|---|
| Hard techno / schranz | −7,5 | −6 a −5 | −11 a −14 | −4 a −3 |
| Hardstyle | −7 | −6 a −5 | −12 a −16 ⚠️ medido: hardwavestudios | −4 a −3 |
| DnB / neurofunk | −7 | −6 a −5 | −11 a −14 | −4 a −3 |
| Dubstep / brostep | −6 | −5 a −4 | −11 a −15 | −3 a −2 |
| Techno / trance | −8,5 | −7 a −6 | −10 a −13 | −5 a −4 |
| House / melodic techno | −9,5 | −8 a −7 | −9 a −12 | −6 a −5 |
| Minimal / deep | −10,5 | −9 a −8 | −10 a −13 | −7 a −6 |

Regra de bolso: **S(drop) ≈ I + 1 a 2 LU** em eletrônico denso; **S(breakdown) ≈ I − 4 a 8 LU**. Se S(breakdown) ≈ S(drop), a dinâmica entre seções morreu — o drop não "chega" (PSR baixo, §3). Se S(drop) oscila >3 LU, o limiter está trabalhando demais.

## 2. True peak em profundidade

**O que é:** o pico real da forma de onda contínua reconstruída pelo DAC, incluindo **entre amostras**. Pico de amostra (dBFS) é só o maior valor armazenado — mente sempre para o lado otimista: TP ≥ pico de amostra, nunca menor.

**Como se mede (BS.1770):** oversampling **mínimo 4×** (filtro FIR de interpolação, 48 taps / 4 fases no Anexo 2 da BS.1770-5) — insere 3 pontos entre cada par de amostras e lê o máximo. É uma **estimativa**, não o valor exato: um medidor 4× erra até **0,36 dB a 16 kHz, 0,56 dB a 20 kHz, 0,69 dB no Nyquist**; a 8× cai para 0,09 / 0,14 / 0,17 dB. É por isso que o teto recomendado é 1 dB inteiro, e não 0,3 dB. Caso patológico teórico: seno a fs/4 amostrado entre cristas — amostra lê 0 dBFS, onda real chega a **+3,01 dBTP**.

**Por que o pico de amostra mente mais no agudo:** o overshoot inter-amostra é `−20·log10(cos(πf/fs))` — abaixo de ~2 kHz é <0,1 dB; o problema é top-end (hats, stabs, leads, distorção sem oversampling). Master grave/escuro raramente surpreende; master brilhante e transiente sim: em material percussivo o TP fica tipicamente **1–2 dB acima** do pico de amostra.

**Quanto o TP sobe na codificação lossy:** o encoder não guarda a waveform, guarda uma aproximação — ao decodificar, os picos mudam de lugar e sobem. Ordem de grandeza: **MP3/AAC tipicamente +0,5 a +1 dB** (mais em bitrate baixo); **Opus 128 kbps (YouTube) é o pior: até +2,6 dBTP** medido num teste de 64 masters com teto −1 dBTP, enquanto AAC 256 e MP3 320 ficaram ≤ −0,5 dBTP no mesmo teste (freeaimastering). ⚠️ Esse +2,6 dB é de um único estudo (n=64); trate como teto pessimista, não como média — mas é o motivo de −1 dBTP não ser garantia absoluta no YouTube.

**Por que o teto é −1 dBTP:** EBU R128 e Spotify publicam −1 dBTP; Apple Digital Masters pede ≥1 dB de headroom. 1 dB cobre o erro do medidor 4× + a subida típica de AAC/MP3.

**Por que −2 dBTP acima de −14 LUFS (regra Spotify):** master mais alto que −14 LUFS será **baixado** na normalização — e, ao baixar, o Spotify só consegue subir (modo Loud / faixa quieta) até o TP bater −1 dBTP, deixando 1 dB de headroom para o encode. Num master já quente, os picos inter-amostra são maiores e o encode empurra mais; −2 dBTP dá margem dupla. Regra prática da skill: **I ≤ −14 LUFS → teto −1 dBTP; I > −14 LUFS (todo master de club) → teto −2 dBTP**. Para master de club WAV lossless que nunca será transcodificado, −0,5 a −0,3 dBTP é aceito na prática — mas só se houver certeza de que não vai para streaming.

**Como controlar:** só um **limiter true-peak / ISP** (com oversampling interno) controla TP — clipper/limiter por amostra não vê o overshoot. Ative o modo TP do limiter, não confie em teto em dBFS.

## 3. LRA, PSR, crest factor, dynamic range

| Métrica | Definição | Fórmula |
|---|---|---|
| **LRA** (EBU Tech 3342) | Spread **macro-dinâmico**: diferença entre percentil 95 e percentil 10 do loudness short-term ao longo da faixa, após gate absoluto −70 LUFS (gate relativo −20 LU na definição) | LRA = S(p95) − S(p10), em LU |
| **PLR** (peak-to-loudness ratio) | Headroom total acima da média: quanto o teto está acima do nível médio | PLR = TPmáx (dBTP) − I (LUFS), em dB |
| **Crest factor** | Punch de curto prazo: pico vs. nível médio (RMS) | Pico − RMS, em dB. Seno puro ≈ 3 dB |
| **DR / DRi** (Tischmeyer, apud Bob Katz) | Dinâmica por histograma pico-vs-RMS das seções altas; similar ao LRA mas usa toda a faixa, não só p10–p95 | Medidor dedicado (MAAT etc.); DR 8–14 típico em master moderno, 12+ audiófilo |
| **PSR** ⚠️ | **Duas definições incompatíveis circulam** (ver abaixo) | — |

**⚠️ DIVERGÊNCIA — PSR tem dois significados:**
- **(A) Ian Shepherd / AES 2017, adotado por Softube, MAAT, Lars Lentz:** PSR = **pico (TP) − loudness short-term**, medido ao longo do tempo; o valor que importa é o **PSR mínimo**, no drop — é ali que o limiter trabalha mais. Regra: **PSRmin ≥ 8** (repetidamente; drones/ambient são exceção legítima).
- **(B) JSM Loudness / vários medidores web:** PSR = **Smax − I** ("quanto os 3 s mais altos batem acima da média"). EDM drop: 6–9; pop chorus 4–7; podcast 3–5.
**Recomendação da skill: adotar (A) como PSR e chamar (B) de "Smax−I"** — nunca misturar os números: um PSR-(A) de 8 e um PSR-(B) de 8 são coisas diferentes.

**Faixas típicas por estilo eletrônico (club master):**

| Estilo | PLR | LRA | Crest factor (mix cheio) |
|---|---|---|---|
| Hardstyle / rawstyle | 4–8 | 2–6 LU | 5–7 dB |
| Dubstep / brostep | 5–9 | 3–8 LU | 5–8 dB |
| DnB (geral) / neurofunk | 5–9 / 5–7 | 3–8 / 3–5 LU | 6–8 dB |
| Hard techno | 6–8 | 3–5 LU | 6–8 dB |
| Techno / trance | 6–10 | 3–9 LU | 7–9 dB |
| House / melodic techno | 6–10 / 7–11 | 3–8 / 4–10 LU | 7–10 dB |
| Minimal / deep | 8–11 | 5–9 LU | 8–11 dB |
| Referência geral | pop/EDM 7–10; rock 8–12; jazz 15+ | música 4–9 LU; <3 = tijolo | mix sem processar 12–20 dB; master limitado 6–8 dB |

**O que cada um revela:**
- **PLR < 6 dB** (ou <5, segundo JSM): o limiter está fazendo dano estrutural — transientes achatados, pumping, risco de distorção inter-amostra mesmo com limiter TP. No Reborn: kick sem ataque, snare sem crack, "kick morto". PLR > 12–13 = dinâmico demais para o gênero (ou master que o Spotify consegue subir limpo até −14 — PLR ≤ 13 é o limite para o Spotify levantar uma faixa quieta sem bater no teto).
- **LRA < 2–3 LU** numa faixa com arranjo dinâmico = tudo no mesmo volume, sem respiro; LRA alto demais para o gênero (ex.: 12 LU num master pop) = provavelmente sub-comprimido — ou intencionalmente dinâmico, contexto decide.
- **Crest factor < 6 dB** no mix cheio = waveform achatada, limiting/clipping pesado; **>10 dB** no pré-master = headroom saudável para a masterização.
- **PSR-(A) mínimo < 8 no drop** = o limiter está comendo o transiente do kick/snare naquele trecho, mesmo que o integrado esteja "certo". **PSR-(B) < 3** = o drop não chega — a faixa é um platô.

## 4. Medidores — o que o medidor de masterização precisa mostrar

**Checklist mínimo (pós-limiter, fim da cadeia):**
1. **LUFS M / S / I + Mmax / Smax** — M e S com ballistics padrão (400 ms / 3 s); I acumulado da faixa inteira.
2. **True peak (dBTP) + sample peak (dBFS)** — TP com oversampling 4× no mínimo (8× preferível na verificação final); **hold de pico** (peak hold 3–10 s ou infinito) para o pior caso não escapar entre olhadas.
3. **LRA** (LU) + histograma/gráfico de S ao longo do tempo — o gráfico S-vs-tempo vale mais que o número: mostra onde o drop afunda ou o breakdown some.
4. **PSR** (definição A, §3) em tempo real + PSRmin com hold — vigiar o mínimo no drop.
5. **PLR / crest factor** — leitura única de densidade.
6. **Correlação de fase (+1 a −1) + goniômetro/vectorscópio** — correlação alvo **+0,5 a +1**; perto de 0 = muito largo; **negativo = cancelamento em mono** (some no club). Goniômetro: linha vertical fina = mono; elipse diagonal a 45° = estéreo saudável; forma horizontal/achatada = fora de fase. Checar **correlação por banda**: sub/grave deve ficar ≈ +1 (mono); perda >3 dB no fold-down mono abaixo de 150 Hz = grave some no PA.
7. **Espectro (FFT, média lenta + pico)** — julgar pelo **tilt** (queda suave do grave ao agudo), não por curva-alvo; comparar com referência no mesmo medidor, em loudness igualado. Serve para ver sub que o monitor não reproduz e ressonâncias.
8. **Balanço L/R + DC offset + contador de overs/clips** — offset DC < −60 dBFS; zero overs.

**Ballistics e hold — como ler durante o trabalho:**
- **M (400 ms):** segue o groove; use para sentir se o kick está "respirando" — se M pula >4 LU a cada batida, o sidechain/limiter está exagerado.
- **S (3 s):** a leitura de decisão; estabilize o drop nela antes de olhar o integrado.
- **I:** só no fim, faixa inteira, sem loop. Nunca ajuste o limiter olhando só I.
- **VU/RMS (~300 ms):** útil no pré-master para calibrar ganho de entrada (−18 dBFS = 0 VU).
- **Hold:** TP hold infinito na verificação final; Smax/Mmax com hold para registrar o pior caso da faixa.
- **Ordem de leitura num master:** TP (teto seguro?) → S no drop (alvo?) → PSRmin (transiente vivo?) → LRA/PLR (dinâmica certa para o gênero?) → correlação/gônio (mono-safe?) → espectro vs. referência (tom certo?) → I (entrega?).

## 5. Formatos de entrega

**Master principal: WAV 24-bit / 44,1 kHz** (ou 48 kHz se a sessão nasceu em 48 kHz — nunca fazer sample-rate conversion sem necessidade). 24-bit = ~144 dB de faixa dinâmica teórica; é o que os distribuidores pedem como fonte. 32-bit float só como arquivo de trabalho/arquivo interno (não é formato de entrega padrão).

**MP3/AAC para streaming — o que muda no som:** codec lossy descarta o que o modelo psicoacústico julga mascarado, corta o topo do espectro e **reconstrói a waveform com outra forma** — daí a subida de TP (§2) e, em bitrate baixo, artefatos (pre-echo em transientes, "swirl" no agudo, sub borrado). MP3 320 / AAC 256 são transparentes para a maioria dos ouvintes em material bem masterizado; MP3 128 (SoundCloud antigo) não é — é audível. **Nunca masterizar "para o MP3"** (ex.: cortar agudo preventivamente): entregue o WAV limpo e deixe o encode com o distribuidor; só confira o resultado codificado com um codec-check (ex.: Apple Digital Masters / afclip).

**Dither — quando aplicar:**
- **Só ao reduzir bit depth, uma única vez, por último** (depois do limiter, depois de qualquer ganho/fade/sample-rate conversion). Qualquer processo depois do dither destrói o padrão de bits que ele construiu.
- **TPDF (triangular) é o default seguro** para quase tudo: ruído branco uniforme, neutro, previsível.
- **Noise shaping** empurra o ruído para o topo do espectro (onde o ouvido é menos sensível) — melhor para material quieto/dinâmico/acústico; **evitar quando houver encode lossy a jusante** (o ruído moldado em HF interage mal com MP3/AAC).
- **Erro de dither duplo:** aplicar duas vezes (ex.: dither no limiter + dither no export) empilha camadas de ruído desnecessárias — eleva o noise floor sem benefício e, com noise shaping, pode somar artefato em HF. Não é catastrófico audivelmente em material alto, mas é erro de processo: **um único ponto de dither, verificado** (checar que limiter e export não tenham dither ligados ao mesmo tempo).
- ⚠️ **Divergência:** 32-bit float → 24-bit — Orphiq recomenda triangular ("há quantização"); BCHill diz "geralmente não" (24-bit tem resolução suficiente). **Recomendação da skill:** 32f→24-bit, sem dither na prática Reborn (erro de quantização a −144 dBFS é inaudível); **24→16-bit, TPDF uma vez, sempre**. Sem redução de bit depth (24→24, 32f→32f), **nunca** dither. Stems/bounces intermediários: sem dither.

**Specs por plataforma (tabela — ⚠️ só Spotify é oficial; o resto é consenso/medição comunitária):**

| Plataforma | Alvo integrado | Teto TP | Normalização | Codec/entrega |
|---|---|---|---|---|
| **Spotify** (oficial, Spotify for Artists) | **−14 LUFS** (Loud −11 / Quiet −19, Premium) | **−1 dBTP; −2 dBTP se I > −14** | Sobe e desce (sobe só até TP −1 dBTP); web player e TVs não normalizam | Ogg Vorbis / AAC |
| **Apple Music** ⚠️ sem nº oficial | −16 LUFS (medição comunitária; Sound Check sem nº publicado) | −1 dBTP (Apple Digital Masters: ≥1 dB headroom) | Sound Check, desce; subida sem teto publicado | AAC 256 / ALAC até 24-bit/192 kHz |
| **YouTube / YT Music** ⚠️ sem nº oficial | −14 LUFS (medição comunitária) | −1 dBTP | **Só desce** — faixa quieta nunca é levantada; undershoot custa loudness real | Opus 128 (o pior para TP, §2) |
| **Beatport** | **Sem normalização** | −1 dBTP (guia, não limite rígido) | Nenhuma — o que entrega é o que toca | WAV/AIFF 16–24-bit, 44,1 kHz+; MP3 320 |
| **SoundCloud** ⚠️ divergente | −14 LUFS (ajuda oficial) | −1 dBTP | ⚠️ Fontes divergem: mastering.to diz sobe-e-desce; musicproductionwiki diz só desce; uptrack (antigo) diz sem normalização. Tratar como **−14, só-desce, sem garantia** | MP3 128 (stream) — encode agressivo, TP crítico |
| **Bandcamp / Traxsource / Qobuz** | Sem normalização | −1 dBTP* | Nenhuma | FLAC / WAV |
| **Tidal / Deezer / Amazon** ⚠️ | −14 / −15 / −14 (comunitário) | −1 dBTP | Sobe e desce (Tidal/Deezer) | FLAC / AAC |

## 6. Dois masters (club + streaming)

**Por que dois:** club/DJ (Beatport, CDJ, PA) **não normaliza** — loudness entregue é loudness ouvida, e o DJ compara waveform com a faixa anterior; streaming **normaliza** (Spotify −14, Apple −16) — loudness extra é **desfeita** pelo ganho de playback, mas o dano do limiting (transiente morto, pumping) **fica**. Um master só perde nos dois lados: a −6 LUFS no Spotify toca no mesmo volume que a −14, só que esmagada; a −14 LUFS no club toca 6–8 dB mais baixo que as vizinhas.

**O que muda entre eles — não é só o limiter:**

| | **Club master** | **Streaming master** |
|---|---|---|
| Alvo I | −9 a −6 LUFS (por gênero, §1) | −14 LUFS (cobre Spotify; Apple baixa mais 2 dB sem dano) |
| Teto TP | −0,5 a −0,3 dBTP (WAV lossless, sem re-encode); −1 dBTP se for também para SoundCloud | −1 dBTP; −2 dBTP se I > −14 (não é o caso aqui) |
| Clipper | Entra mais (1–3 dB de corte em snare/kick) — o loudness vem daqui, não do limiter | Leve ou nenhum (0–1 dB) |
| Limiter | Trabalha 3–5 dB de redução; release mais rápido, caráter mais agressivo | Trabalha 1–3 dB; release mais lento, transparente |
| Multiband / saturação | Mais presente (densidade, cola, controle de 200–500 Hz) | Mais leve; preservar micro-dinâmica |
| EQ tonal | Mesmo (o tom não muda) | Mesmo |
| Formato | WAV 24-bit/44,1 kHz | WAV 24-bit/44,1 kHz (o distribuidor codifica) |

**Workflow recomendado:** **um mix final sem limiter** (bounce a ~−10 LUFS, picos −6 dBFS) → **duas cadeias de master em paralelo a partir dele** (não derive o streaming do club — re-limitar um master já limitado é o erro clássico). Nomeação: `Artista - Faixa (Club Master).wav` / `Artista - Faixa (Streaming Master).wav`. Se o distribuidor só aceita um arquivo, entregue o **streaming** (−14) e deixe o club para Beatport/Bandcamp/DJ pool.

⚠️ **Voz dissidente a registrar:** El Stray Mastering (2026) argumenta que masters separados só se justificam quando **formato/versão** muda, não por "personalidade de destino" — e que um único master bem feito a ~−9/−10 LUFS com TP −1 dBTP é defensável como compromisso. A skill apresenta o two-master como padrão Reborn, mas anota o compromisso de arquivo único (−9 a −10 LUFS, −1 dBTP) para lançamentos sem distribuição DJ. Ver Decide D-MST-6 em `reborn-masterizacao` §9.

## Caveats finais

1. Todas as faixas de gênero são de guias comerciais/medições, não de norma — a skill manda medir referências do subgênero exato em loudness igualada.
2. PSR tem duas definições — fixar a (A) e nomear a (B) (§3).
3. Apple/YouTube/SoundCloud −14/−16 são consenso comunitário, só Spotify −14 é oficial.
4. O +2,6 dBTP do Opus é de um estudo só (n=64) — usar como argumento para −2 dBTP em masters quentes, não como lei.
