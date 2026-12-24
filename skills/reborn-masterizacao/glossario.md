# Glossário — masterização (Reborn 338)

Termos usados na skill `reborn-masterizacao`, em ordem alfabética. Quem ler só este arquivo entende o vocabulário; quem quiser o valor e o uso de cada termo vai para a seção indicada.

## A

- **A/B:** comparar duas versões (antes/depois, com/sem um bloco, mix vs. referência) alternando rápido, com o volume igualado (gain-match). Sem gain-match, a versão mais alta sempre "ganha" — a comparação é inválida.
- **Attack (compressor/limiter):** o tempo que o compressor leva para começar a agir depois que o sinal passa do threshold. Attack rápido (1–3 ms) segura o transiente; attack lento (10–30 ms) deixa o transiente passar e comprime o corpo.
- **Automação (TRAK):** parâmetro mudando ao longo do tempo, gravado na track TRAK do Reborn. Nem todo parâmetro é automatizável — ver §8.6 da skill.

## B

- **Ballistics:** o comportamento temporal de um detector/medidor — attack, release, hold. Dois medidores com ballistics diferentes mostram números diferentes do mesmo sinal.
- **Biquad:** filtro digital de 2ª ordem (2 polos, 2 zeros) — o bloco básico do EQ paramétrico. Um EQ paramétrico é uma cadeia de biquads (HPF, LPF, peaking, shelf). Coeficientes RBJ são a receita padrão.
- **Bypass:** desligar um bloco sem tirá-lo da cadeia — o sinal passa direto. Todo bloco da cadeia master tem bypass próprio (D-MST-7). O teste do bypass (tirar o bloco não pode piorar o som) é o teste de que o bloco está ajudando.
- **Brickwall limiter:** limiter de ratio infinito com lookahead — nada passa do teto. É o último bloco da cadeia master. Ver **limiter**.

## C

- **Cadeia master (master bus chain):** a sequência de blocos no master bus — EQ corretivo → glue → multibanda → saturação → clipper → imager → limiter → dither (§2.4 da skill).
- **Canal (channel strip / strip):** o conjunto EQ + compressor + saturação de um canal (uma máquina, ou uma voz). A clareza nasce no strip, não no master.
- **Clipper:** processo que corta amostra a amostra tudo acima de um teto (hard clip: achata; soft clip: arredonda). Tudo abaixo do teto passa intacto. Usado para tirar 1–3 dB de pico que o limiter teria que trabalhar.
- **Compressor:** reduz o ganho quando o sinal passa do threshold, na proporção do ratio. Parâmetros: threshold, ratio, attack, release, knee, makeup gain. O **glue** é um compressor leve no master bus (1,5:1–2:1, GR 1–2 dB) que cola a mix.
- **Correlação (estéreo):** medida de −1 a +1 de quanto os canais L e R se parecem. +1 = mono (idênticos); 0 = sem relação; −1 = invertidos (cancelam em mono). Manter > 0 sempre; ideal +0,4 a +1,0.
- **Crest factor / PSR (peak to short-term loudness ratio):** a diferença entre o pico e a loudness de curto prazo — o quanto de transiente sobrou. Crest baixo = som esmagado; crest alto = transiente vivo. No drop do trance, PLR 8–10 dB; abaixo de 6 dB o kick está morto.
- **Crossover:** a frequência onde uma banda da multibanda termina e a próxima começa (ex.: 120 Hz e 2 kHz). O tipo de crossover (Linkwitz-Riley) decide quanto de fase muda na transição.

## D

- **dBFS (decibels full scale):** a escala digital — 0 dBFS é o máximo que o arquivo comporta. Acima de 0 dBFS o sinal clipa. O teto por sample do Reborn é −6 dBFS.
- **dBTP (decibels true peak):** o pico real reconstruído, com detecção inter-amostra. Um limiter com teto em 0 dBFS não impede violação de true peak — é preciso detecção de true peak. Teto: −1,0 dBTP (streaming), −0,3 dBTP (club).
- **Decay:** o tempo que um som leva para cair depois do ataque (no envelope) ou o tempo que o compressor leva para voltar (ver **release**).
- **Detector:** a parte do compressor/limiter que mede o nível do sinal e decide quanto ganho tirar. Sidechain é quando o detector ouve outro sinal (ex.: o kick) em vez do próprio canal.
- **Dither:** ruído de baixo nível adicionado ao reduzir bit depth (ex.: 24-bit → 16-bit) para mascarar o erro de quantização. Só ao reduzir bit depth; TPDF + noise shaping; nunca duas vezes.
- **Ducking (sidechain):** o baixo abaixa no instante do kick e volta logo depois. No Reborn, o ducker já existe (`orb-engine/src/sidechain.rs`) — ver §4 da skill.

## E

- **EQ (equalizador):** ajuste de ganho por frequência. **Corretivo** (tirar o que sobra: HPF, cortes cirúrgicos) vem antes; **tonal/criativo** (dar caráter: boosts, shelf de ar) vem depois da saturação. **Paramétrico:** freq + ganho + Q ajustáveis por banda. **Q:** a largura da banda — Q alto = corte estreito e cirúrgico; Q baixo = ajuste largo e musical.
- **Envelope:** a forma do volume de um som no tempo (attack, decay, sustain, release). O envelope do filtro (cutoff) é o que dá o movimento ao som.

## F

- **Frequência (Hz):** grave 20–120 Hz, low-mid 120–500 Hz, médios 500 Hz–2 kHz, médios-altos 2–5 kHz, agudos 5–12 kHz, ar 12–20 kHz. Cada instrumento vive numa faixa (§2.2 da skill).

## G

- **Gain-match:** igualar o volume antes de comparar (A/B ou referência). Sem gain-match, a versão mais alta sempre soa "melhor" — a comparação é inválida.
- **Gain staging:** os níveis em cada estágio da cadeia. Cada bloco deve receber o sinal no nível certo — nem fraco demais (ruído) nem forte demais (clip entre blocos). Pré-master: pico −6 a −3 dBFS.
- **Glue (compressão):** compressor leve no master bus (ratio 1,5:1–2:1, attack 10–30 ms, release auto, GR 1–2 dB) que cola os instrumentos. Ver **compressor**.
- **Goniômetro:** medidor que mostra a imagem estéreo como uma nuvem (L/R e fase). Nuvem vertical = mono; nuvem horizontal larga = estéreo; nuvem para os lados = problema de fase.
- **GR (gain reduction):** quantos dB o compressor/limiter está tirando no momento. GR 1–2 dB no glue; GR 2–3 dB no limiter nas partes mais altas; GR > 6 dB no limiter = som esmagado.

## H

- **Hard clip:** clipper que achata o pico num ângulo reto. Mais agressivo que o soft clip; 0,5–1 dB de hard clip no kick = mais punch.
- **Headroom:** o espaço entre o nível do sinal e o teto (0 dBFS). Pré-master: pico −6 a −3 dBFS = 3–6 dB de headroom para o master trabalhar.
- **High-cut / low-pass (LPF):** filtro que tira o agudo acima de uma frequência. High-cut perto de 125 Hz no sub; LPF 8–10 kHz na 303 se a distorção gerar agudos demais.
- **HPF (high-pass filter):** filtro que tira o grave abaixo de uma frequência. HPF 20–30 Hz no master; HPF por voz/máquina no strip. O HPF é o primeiro gesto de clareza.

## I

- **Imager (estéreo):** bloco que controla a largura estéreo (width) e o mono de graves. Largura suave 100–115% para club; mono abaixo de 120 Hz.
- **Insert:** efeito ligado em série no canal (o sinal passa por ele), diferente de **send** (o sinal é copiado para o efeito e volta misturado). DIST/COMP/PCF do Reborn são inserts; Delay/Reverb são sends.
- **Inter-amostra (inter-sample peak):** o pico real da forma de onda reconstruída entre duas amostras — maior que o pico das amostras. Por isso o true peak (dBTP) é maior que o pico em dBFS, e por isso o teto do limiter é em dBTP.

## K

- **Knee:** o joelho da curva do compressor — como a compressão começa perto do threshold. Knee suave (soft knee) entra gradual; knee duro (hard knee) entra de uma vez.
- **K-weighting:** a curva de ponderação de frequência do LUFS (BS.1770) — imita como o ouvido percebe loudness por frequência. O medidor LUFS aplica K-weighting antes de medir.

## L

- **Latência:** o atraso que um bloco introduz (lookahead do limiter, oversampling, FIR). O host (VST3) precisa saber a latência para compensar — senão o som sai atrasado em relação ao resto.
- **Limiter:** compressor de ratio infinito com attack quase zero e lookahead — reduz o ganho de **todo** o sinal ao redor do pico. Último bloco da cadeia. Teto em dBTP; GR 2–3 dB nas partes mais altas.
- **Lookahead:** o limiter/limiter olha alguns milissegundos para frente antes de agir — assim ele começa a reduzir o ganho **antes** do pico chegar, sem distorcer o ataque. Custa latência.
- **Loudness:** a loudness percebida (como o ouvido ouve), medida em LUFS — não é o pico nem o RMS. Ver **LUFS**.
- **Low-mid:** a faixa 120–500 Hz — onde mora a lama. O corte cirúrgico de 200–350 Hz no EQ corretivo é o que mais limpa uma mix.
- **LRA (loudness range):** a diferença entre as partes mais altas e mais baixas da track, em LU. EDM: 4–7 LU. LRA pequeno = tudo no mesmo volume (cansativo); LRA grande = contraste.
- **LUFS (loudness units full scale):** a unidade de loudness com ponderação K. **Momentary** (400 ms), **short-term** (3 s) e **integrado** (a faixa inteira, com gating). Alvos por estilo no §6 da skill.
- **LUFs de referência:** streaming −14 LUFS (Spotify/YouTube/Tidal/Amazon), −16 LUFS (Apple Music). Club: por estilo (§6 da skill).

## M

- **Makeup gain:** o ganho que se repõe depois do compressor/limiter para compensar o que foi tirado. Sem makeup, tudo comprimido soa mais baixo — e a comparação A/B fica inválida.
- **Master bus:** o bus final — tudo passa por ele antes da saída. A cadeia master vive no master bus.
- **Masterização:** o último estágio — colar, nivelar e proteger a mix já pronta. Não corrige problema de mix: se o master precisa de mais de 3 dB de correção em qualquer banda, o problema está no canal ou no sample.
- **Mono (de graves):** somar L+R abaixo de uma frequência (120 Hz). Grave mono não some em sistemas mono e tem mais peso na pista.
- **Multibanda:** compressor dividido em 3–4 bandas de frequência, cada uma com seu threshold/ratio/attack/release. Serve para controlar uma faixa sem tocar as outras (ex.: só o grave, sem tocar o agudo).

## O

- **Oversampling:** processar internamente num sample rate maior (2x/4x/8x) para o saturador/clipper/limiter não gerar alias (distorção que volta como frequência errada). Custa CPU e latência.
- **Over-processing:** processar demais — cada bloco tira um pouco de vida do som, e a soma de muitos blocos pesados mata a dinâmica e o transiente. O sinal de over-processing é o som "cansado" sem motivo aparente.

## P

- **Pico (peak):** o valor máximo instantâneo do sinal. Pico de amostra ≠ true peak (ver **inter-amostra**).
- **Preset:** um conjunto salvo de parâmetros (por voz, por máquina, por estilo). Formato proposto na skill: JSON com três seções — `voices`, `channels`, `master` (§8.6 da skill).
- **PSR (peak to short-term loudness ratio):** ver **crest factor**.

## R

- **Ratio:** a proporção do compressor — 2:1 tira 1 dB para cada 2 dB acima do threshold; ∞:1 é limiter. Ratio baixo (1,5:1–2:1) = glue; ratio alto (4:1–8:1) = controle de pico.
- **Referência (track de referência):** uma track lançada do mesmo estilo, usada para comparar balanço tonal, loudness, estéreo e transiente — sempre com gain-match.
- **Release:** o tempo que o compressor leva para parar de agir depois que o sinal cai abaixo do threshold. Release rápido = o som "respira" a cada batida; release lento = som mais colado e estável. Release auto = o compressor escolhe sozinho.
- **Reese:** baixo de DnB/hard techno — duas ou mais serras desafinadas de ±25–38 cents, batendo uma contra a outra, com filtro notch varrendo 200 Hz–2 kHz. O mid bass que dá o rosnado por cima do sub limpo.
- **RMS:** o nível médio quadrático — uma medida de loudness mais antiga que o LUFS. O LUFS substitui o RMS porque pondera por frequência como o ouvido.
- **Rumble:** a cauda distorcida do kick no hard techno, sustentada entre os kicks (40–120 Hz, na nota raiz do kick). É o que dá o peso contínuo — o ouvido ouve o kick como baixo porque o rumble preenche o espaço entre os ataques.

## S

- **Saturação:** curva não-linear de joelho longo que adiciona harmônicos ao sinal — cor, densidade, calor. Dobra o sinal bem abaixo do teto, então adiciona densidade sem achatar o transiente. Drive 0,5–3 dB no master.
- **Send/return:** o efeito recebe uma cópia do sinal (send) e devolve misturado (return). Delay e Reverb do Reborn são sends; DIST/COMP/PCF são inserts.
- **Shelf:** filtro que levanta ou abaixa tudo acima (high shelf) ou abaixo (low shelf) de uma frequência. Shelf de ar +1–2 dB @ 12–16 kHz no master.
- **Sidechain:** o detector do compressor ouve outro sinal em vez do próprio canal. O ducking é sidechain do kick no baixo.
- **Soft clip:** clipper que arredonda o pico em vez de achatar. Mais suave que o hard clip; 1–2 dB de soft clip no master é inaudível como distorção.
- **Strip:** ver **canal**.
- **Sub:** o grave mais baixo (30–90 Hz) — seno limpo e mono. É o peso que se sente, não o que se ouve. Sub e kick não podem ocupar a mesma faixa no mesmo instante.
- **Supersaw:** lead de trance/electro — várias serras desafinadas em uníssono, som largo e brilhante (2–6 kHz).

## T

- **Threshold:** o nível a partir do qual o compressor/limiter começa a agir. Abaixo do threshold, nada acontece. Não se fixa em número absoluto — ajusta-se até o GR alvo.
- **Transiente:** o ataque inicial de um som (o click do kick, o crack da snare). É o que o ouvido usa para localizar cada tambor. Attack rápido demais no compressor, limiter empurrado demais e clipper pesado demais matam o transiente.
- **True peak:** ver **dBTP**.

## W

- **Waveshaper:** a curva que define a saturação/distorção — o formato da curva decide quais harmônicos aparecem. O DIST do Reborn é um waveshaper 5×5 (amount + shape).
- **Width (largura estéreo):** o quanto o som se espalha entre L e R. 100% = como veio; acima = mais largo; 0% = mono. Largura suave 100–115% para club; acima de 140% só para pad/synth isolado.

## Z

- **Zipper noise:** o ruído de "degraus" quando um parâmetro muda em passos audíveis em vez de suavemente. Resolve-se com suavização de parâmetro (parameter smoothing) — o valor muda aos poucos, amostra a amostra.
