---
name: producao-dnb-pesado
description: "DnB pesado (darkstep/neurofunk/techstep/hardstep) — corpus medido da colecao, artistas mais bem avaliados, stems MIDI por maquina e receita Reborn 338; ramo C pesado da arvore de producao, conectado a kits x MIDI x patterns."
---

# producao-dnb-pesado — darkstep / neurofunk / techstep

Ramo C (DnB) da arvore (`producao-techno-arvore`), lado peso 5.
Estilo em profundidade: `ia-drum-and-bass`; pessoas: `ia-dnb-artistas-djs`;
kits: `ia-dnb-kits`; fusao hard: `ia-hard-drums-bass`; metodo/regra de
ouro: `ia-producao-musical`. Assinatura de estilo, nunca copia de faixa.

## Corpus medido (colecao, 21/12/2026)
- 590 faixas DnB analisadas por todas as partes; BPM mediano 140,
  111 a 160+, 91 a 170+, **99 pesadas a 165+ BPM**, 27 halftime ~85.
- Mods dominantes do corpus pesado: Orbit 2.0, Pitch Black Edition 2.0,
  Red Stripe - Drum & Bass, INFERNALIZER — kit escuro e parte do genero,
  nao enfeite: escolher kit Darkstep/Neurofunk do indice antes do pattern.
- Amen break detectavel (assinatura sd/bd densas sem four-floor) e
  evidência forte de DnB/jungle a 140+ (regra em `ia-estilos`).

## Artistas de referencia (peso 5) e stems
Stems MIDI originais no estilo, 8 compassos, por maquina (303-2 grave,
303-1 stab/blip, drums 808/909/707) no banco `Midi/midi/` do
reborn-338-samples, indice `Midi/stems-midi.json`:
Noisia, Mefjus, Phace, Black Sun Empire, Ed Rush & Optical, Bad Company,
Dom & Roland, Dillinja (base) + **Technical Itch, Dylan, Limewax,
Current Value, Spor, Evol Intent, Counterstrike, Billain, Audio,
Dieselboy, Concord Dawn, State of Mind, Optiv & BTK, Maztek, Prolix,
Jade, Misanthrop, Neonlight, Katharsys, The Panacea, Forbidden Society,
Gydra, Pythius, The Upbeats** (madrugada 21/12/2026, 120 stems novos).
Familia `dnb-pesado`: 174 BPM, pedal 72%, slide 58%, accent 38%.

## Receita Reborn
- **909 dona do kick**: two-step bd 0/10 (+ sincope 6/13 com parcimonia),
  snare 4/12, hats retos; um kick dono do grave por secao.
- **808 camada**: ghost snare 7/15, hats contratempo, tom curto — nunca
  segundo kick brigando pelo sub.
- **707 cola/metal**: hats impares, tom/cowbell como percussao industrial.
- **303-2 grave**: pedal reese frigio, cutoff ~40, reso ~78, distorcao
  dedicada so nela; sub mono abaixo de 120 Hz na masterizacao DnB.
- **303-1**: stab bII-i uma oitava acima, resposta curta, delay dedicado.
- Estrutura: frases 3/5/7/11/13 dessincronizadas por maquina, respiro
  antes do drop, climax unico escalonado, knobs assimetricos 1-3
  compassos, QC medindo gaps multiplos de 8 por maquina (alvo zero).
- Masterizacao: preset Drum and Bass, teto -1,0 dBTP, strips por canal
  e por voz (909 BD punch/SD snap, 808 fora do sub com HPF).

## Kits x MIDI x patterns
Kits: indice `drum-kits/index.json` (Darkstep/Neurofunk/Hard DnB,
`listed:true`; kit novo entra pelo indice, sem mexer nos apps).
MIDI: stems acima + `Midi/produtores-midi.json`. Patterns: `ia-patterns`
(two-step/halftime) e `producao-dnb-two-step`.

## Caso medido: remix two-step rejeitado e corrigido (Eb@ss Circuito, 21/12/2026)
174 BPM, 304 compassos, C menor. Basslines das 303 mantidas (diff zero
provado em patterns/timeline/automacao), drums refeitos do zero + kit novo
Especial Eb@ss Circuito 909/808 (indice 804 kits/487 listed, commit
8eb2d7c no reborn-338-samples). Steps 1-indexados nesta secao
(bd 1/11 = 0/10, sd 5/13 = 4/12 na convencao 0-indexada das skills).

### Anti-padrao (v1 rejeitada: "muito ruim, manter os basslines, kit novo")
- **Transplantar patterns de outra faixa/BPM sem reescrever o esqueleto:**
  patterns hard/industrial de 166 BPM tocando a 174 nao viram two-step.
  Intro 31,1 hits/comp. com kick 0 e snare 0 (flam de crash 16/comp. +
  rimshot 9/comp. como "groove"); break 41,8 hits/comp., mais denso que
  o drop (39,1); climax 62,0 hits/comp. Energia invertida: respiro toca
  mais que impacto, e quando tudo e acento nada e acento.
- **Snare ancora faltando:** sd@13 so em 21/64 compassos do two-step,
  43/64 do drop, 23/48 do climax; cluster de ghost no fim do compasso
  (sd em 14/15) competindo com a ancora apaga o balanco a ~87 BPM que
  define o two-step. Ghost que compete com a snare vira bagunca.
- **Kick extra colidindo com o baixo:** bd em 1/7/11/14 em vez de 1/11;
  52% (two-step), 58% (drop) e 65% (climax) dos kicks sobre nota da
  303-2 (1,98/2,72/4,73 colisoes por compasso), sem ducking: o grave
  embaralha em vez de socar. O kick canonico do step 11, que cai no vao
  da 303-2, diluido entre tres outros.
- **Segundo kick escondido:** pattern herdado do 808 com bd+sd proprios
  gerou 30 compassos com bd das duas maquinas no mesmo step (18 no drop,
  12 no climax), apesar de o QC declarar "909 dona do kick" — conferir
  lane a lane TODOS os patterns que tocam, nao so os novos.
- **Kit fora da tonalidade da faixa:** 909 em C menor (5A) mas 808 em
  F menor (4A) tocando as vozes afinadas (toms/cowbell no step 1, level
  127) sobre pedal em C/Eb/Bb. E BDs antigos com sub<60 Hz de 0,83-0,98
  da energia brigando com o reese; SD sem corpo (120-500 Hz era a banda
  mais fraca do drop, 12,1%); CH sujo (centroide 1938 Hz, >6k so 0,01).
- **Limiter no teto desde a intro mata o contraste:** lim_input +7,5,
  TP -0,96 em todas as secoes, contraste intro->climax de so 1,33 LU;
  sub 20-60 Hz em 1,2-1,7% (drop/climax), 500-2k em 22-31% e 2k+ em
  17-27%: aspero, sem grave de clube. Agravantes: lanes longas
  retriggeradas como curtas (rimshot ~0,80 s e crash ~1,31 s a 7-16
  hits/comp.), decays/levels no teto, PCF bandpass com resonance 96
  sobre os drums e zero automacao de drum a faixa inteira.

### Receita que funcionou (v2, medida antes/depois)
- **Esqueleto unico, variacao de camada:** bd 1/11 (o 11 no vao da
  303-2, o 1 ancorando a entrada) e sd 5/13 em 100% dos compassos de
  groove; break halftime com sd unico no tempo 3. Um elemento muda por
  vez, frases irregulares dessincronizadas por maquina, gaps multiplos
  de 8 = 0 por maquina. Colisao kick x 303-2 caiu para 1,19/1,00/0,98
  por compasso (two-step/drop/climax; o kick do step 1 ancora com a
  nota de entrada por desenho).
- **Teto de hits por compasso como gate:** intro <=16 (medido 10,4),
  break <=12 (8,1/8,5), two-step/drop 16-24 (20,8/18,9), climax <=26
  (19,7, contra 62,0). Flam de prato = 0; rimshot/crash/clap fora do
  groove (0/comp. medido).
- **Um kick dono:** lane bd do 808 vazia em todos os patterns, zero
  compassos com bd duplo; ghost de sd do 808 so nos steps 8/16, level
  baixo (45), nunca dobrando 5/13 forte.
- **Kit medido por voz, mesmo centro tonal nas duas maquinas:** pool de
  486 kits / 9.482 pares slot-arquivo medidos (peak, RMS, decay ate
  -40 dB, centroide, energia por banda, fundamental 30-160 Hz) e
  selecao por papel. BD dono com punch em 60-120 Hz e pouco sub (909:
  sub<60 = 0,07, 88% em 60-120, fundamental 72 Hz, decay-40 0,39 s;
  808 de apoio: sub 0,11, fundamental 63 Hz ~ C2, decay 0,30 s); SD com
  corpo 120-250 + crack 2-6k; CH limpo (centroide >11 kHz, >6k >=0,86,
  decay 0,15 s). Treatment [0,0,0]: sem masterizacao assada dupla.
- **Contraste >=3,5 LU como gate, nao esperanca:** lim_input +3,5 e
  automacao de nivel de drum por secao escalonada (909 88 intro -> 104
  two-step -> 112 drop -> 116/120 climax; 808 56 -> 100), porque com
  niveis fixos o contraste medido foi so 2,2 LU — as 303 intactas
  dominam intro/break. Resultado: contraste intro->climax 5,04 LU,
  prova -13,77 LUFS / TP -1,25 dBTP, sub 20-60 Hz em 8,6% (drop) e
  9,5% (climax), 500-2k <=18% e 2k+ <=16% em todas as secoes.
- **QC numerico antes de entregar:** diff zero das 303 quando a ordem e
  manter; sd@5/13 = 100% do groove; bd duplo = 0; hits/comp. por secao
  dentro do teto; flam/rim/crash contados; gaps multiplos de 8 = 0;
  LUFS por secao + TP + bandas medidos na prova renderizada pela cadeia
  do app. Ouvido no app e o QC final; a prova nao substitui.
- **Nao bateu, declarado:** 120-500 Hz em 14,9% (drop) / 13,5%
  (climax) contra alvo >=16% — a banda 60-120 domina (~53%) e subir o
  corpo do snare pediria flood de percussao media (o defeito da v1) ou
  EQ agressivo na 303-2. side/mid -39,3 dB no drop e -29,8 no climax
  contra gate >-25: fontes mono + pan abrem pouco; largura maior pede
  FX estereo dedicado, fora do escopo de drums. Alvo nao batido se
  declara com o numero, nao se esconde.

## Autoalimentacao
Toda faixa/mod/kit novo neste ramo devolve o aprendizado para esta skill
(artista, kit que combinou, medida de QC) e registra na
`skill-master-reborn`; a madrugada diaria busca artistas novos, gera
stems e cataloga aqui e em `ia-dnb-artistas-djs`.

## Rodada madrugada 22/12/2026 — neuro técnico × jump-up foghorn
- **Neuro/roller técnico (Enei, Emperor, DLR, Sustance):** 303-2 pedal
  reese de notas longas (2–4 steps) casando com kick/snare (steps 1/7/11
  em 1-indexado), densidade ~0,38; 303-1 blip/stab em resposta. Drums:
  909 kick dono (1 e 11) + snare 5/13, hats 16avos; 808 sem bd, ghost de
  snare baixo em 8/16 (nunca dobrando 5/13 forte); 707 hats ímpares,
  crash só no início do ciclo de 4.
- **Jump-up foghorn (Hedex, Turno, Bou, Benny L):** 303-2 foghorn
  sustentado (3–6 steps, raiz/bII/oitava, densidade ~0,30) em
  chamada-resposta com 303-1 esparsa (~0,28); mesma bateria two-step,
  gancho cedo e repetição com micro-mudança, sem grade mecânica de 8.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.

## Rodada madrugada 23/12/2026 — crossbreed / PRSPCT
- **Crossbreed (DJ Hidden, Eye-D, Sinister Souls, Hallucinator, The
  Outside Agency, Deathmachine, Sei2ure, Mystification; 174–177):**
  mesma bateria two-step do neuro (909 kick 1/11 + snare 5/13, 808 ghost
  sem bd, 707 hats ímpares), mas 303-2 pedal reese mais presente e
  distorcido no timbre (cutoff 42, reso 78, notas 2–4 steps casando com
  kick/snare) e 303-1 blip/stab agressiva em resposta. Assinatura:
  hardcore empresta o kick e a distorção, DnB empresta o break e o sub;
  arranjo darkside com respiros cinematográficos, sem virar gabber.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.

## Rodada madrugada 24/12/2026 — neuro pesado atual
- **Neuro atual (Buunshin, IMANU, gyrofield, L33, Bredren, Arkaik,
  Fre4knc, Waeys; 172–175):** 303-2 pedal reese de notas longas
  (2–4 steps) casando com kick/snare, cutoff 42/reso 78 como ponto de
  partida do timbre modulado; 303-1 blip/stab em chamada-resposta
  (nunca dobrando o reese). Drums two-step: 909 kick 1/11 + snare 5/13
  + hats 16avos, 808 ghost sem bd, 707 hats ímpares. Assinatura:
  bass design mutante por frase curta (1–2 compassos), não loop de 16;
  respiro antes do drop seguinte é parte do peso.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.

## Rodada madrugada 25/12/2026 — neuro pesado × techstep preciso
- **Neuro/techstep (Merikan, Agressor Bunx, Synergy, Magnetude, QZB,
  Visages, Monty, Screamarts; 172–176):** 303-2 pedal reese de notas
  longas (2–4 steps) casando com kick/snare, cutoff 42/reso 78 como
  ponto de partida do timbre modulado; 303-1 blip/stab em
  chamada-resposta (nunca dobrando o reese). Drums two-step: 909 kick
  1/11 + snare 5/13 + hats 16avos, 808 ghost sem bd, 707 hats ímpares.
  Assinatura: Eatbrain/Blackout (Agressor Bunx, Screamarts, Magnetude)
  = bass distorcido e frase curta mutante; 1985/Critical (Visages,
  Monty, QZB) = precisão, arp/sub groove e peso pelo espaço.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.

## Rodada madrugada 26/12/2026 — rollers/jump-up × DJ tool
- **Rollers/jump-up (Serum, Voltage, Bladerunner, T>I, Upgrade, A.M.C,
  Dutta, Basslayerz; 174–175):** jump-up = 303-2 foghorn sustentado
  (3–6 steps, raiz/quinta) em chamada-resposta com 303-1 esparsa;
  roller de DJ tool (T>I) = 303-2 pedal reese longo casando kick/snare
  e groove de percussão antes do baixo. Drums two-step: 909 kick 1/11
  + snare 5/13 + hats 16avos, 808 ghost sem bd, 707 hats ímpares.
  Assinatura: gancho cedo e bassline como tema; peso pelo espaço entre
  foghorn e snare, nunca dobrando o baixo com a 303-1.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.

## Rodada madrugada 27/12/2026 — jump-up atual × dancefloor técnico
- **Jump-up atual (Mozey, Simula, SOTA, K Motionz, Disrupta, Annix,
  AC13, skantia; 174–176):** 303-2 foghorn sustentado (3–6 steps,
  raiz/quinta) em chamada-resposta com 303-1 esparsa; drums two-step
  909 kick 1/11 + snare 5/13 + hats 16avos, 808 ghost sem bd, 707 hats
  ímpares. Variações: melódico/de arena (Mozey, AC13) = gancho cedo e
  bass cantante; deep/minimal (Simula) = sub pesado e espaço; técnico
  (skantia) = minimalismo techy, peso pelo design, double-drop.
- 40 stems novos (8 compassos, parse validado); banco em
  `Midi/stems-midi.json`, vertente dnb.
