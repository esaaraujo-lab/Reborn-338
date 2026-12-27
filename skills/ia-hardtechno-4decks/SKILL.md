---
name: ia-hardtechno-4decks
description: "Assinatura sonora hard 4-decks medida em áudio (14 faixas + 3 sets do canal oficial, 20/12/2026, ordem do dono) e adaptação completa ao Reborn 338: BPM por era, espectro-alvo, perfil de steps, tipos de som exatos (kick tonal+rumble, bass rolante, percussão metálica, stab/sirene, vocal chop, acid grave), arranjo de pista, técnica 4 decks como camadas no Live PA, receitas por máquina 303/808/909/707, masterização por voz e checklist QC. Usar ao criar/corrigir música hard techno/schranz do dono mirando a pista 2027. Não copiar melodias/samples do hard 4-decks: reproduzir o TIPO de som e a função, com material próprio."
---

# hard 4-decks — assinatura hard techno/schranz adaptada ao Reborn 338

Skill monstruosa criada por ordem do dono (20/12/2026): analisar as músicas e
sets de referência, extrair o áudio,
medir as faixas e os sets, e transformar a assinatura em procedimento Reborn.
**Regra de ouro:** os tipos de som e as funções são reproduzidos com precisão;
melodias, samples e gravações do hard 4-decks NÃO são copiados nem redistribuídos.
Áudio extraído é só para medição local e é apagado depois (quota da VM);
nunca entra em repo, kit ou release. Medições ficam em
`~/workspace/hard-4decks-analise/`.

Ler junto: `ia-hard-techno` (subestilos/kick/rumble),
`ia-hard-techno-midi-db` (banco MIDI/stems executável desta assinatura),
`ia-estilos` (resumo),
`reborn-teoria-musical` §10 (Camelot), `reborn-correcao-masterizacao-rbs`
(procedimento de correção das músicas do dono — esta skill dá o ALVO sonoro,
aquela dá o MÉTODO), `reborn-masterizacao` (cadeias), `reborn-samples`
(slots/afinação), `dj-dnb-psicologia-pista` (energia, adaptando o gênero).

## 1. Quem são e por que a assinatura é essa

- Assinatura de duo hard techno/schranz em 4 decks, influências
  EBM/industrial/rock experimental.
- Performance-assinatura: **4 decks simultâneos** (antes 6, dois mixers):
  faixas são sobrepostas, cortadas e reconstruídas ao vivo — não é mixagem
  de transição, é **camada sobre camada com cortes secos**. Isso explica a
  produção deles: cada faixa é feita para ser empilhada com outra sem brigar
  (grave mono e dominante, médios vazios, percussão contínua, breakdown
  curto). Quem produz mirando esse som produz **peça de empilhar**, não
  peça de ouvir sozinha no fone.
- Consequência direta no Reborn: a unidade de composição é a **camada**
  (kick+rumble / bass rolante / percussão metálica / stab / acid), e o
  Live PA de duas instâncias é o equivalente aos 4 decks (§9).

## 2. Corpus medido (20/12/2026)

Método: yt-dlp do canal oficial, áudio opus local; BPM pelo intervalo mediano
dos picos do kick (banda 35–130 Hz); espectro Welch; cromagrama 40 Hz–2 kHz;
energia RMS por blocos de 16 compassos; perfil de onset por step (16 steps,
fase alinhada no kick) nas 9 faixas a 155 BPM. Dados brutos:
`~/workspace/hard-4decks-analise/analise-faixas.json`, `analise-sets.json`,
`perfil-steps-155.json`, `videos200.txt` (200 vídeos catalogados).

### 2.1 Faixas (14)

| BPM | Faixa | Duração | Grave dominante |
|---|---|---|---|
| 155 | Overdrive / Voltage (Cause 116) | 4:13 / 4:34 | 59 / 54 Hz |
| 155 | Underground Pulse / Raving Heart (Cause 100) | 5:26 / 5:00 | 94 / 62 Hz |
| 155 | Robolution / Neuroflux (Cause 101) | 4:39 / 5:41 | 62 / 57 Hz |
| 155 | Triumph / Dance With The Devil (Cause 95) | 5:19 / 5:36 | 70 / 94 Hz |
| 155 | W1tchcr4ft (Tholos) | 5:13 | 70 Hz |
| 158 | Orbitron | 6:32 | 67 Hz |
| 150 | Together As One | 5:50 | 70 Hz |
| 146 | We've Got The Guns | 5:58 | 54 Hz |
| 148 | Future Music V3.0 (Cause 55) | 7:11 | 59 Hz |
| 133 | Dance Mode Activated (Resistohr) | 7:13 | 75 Hz |

### 2.2 Sets (3, áudio completo medido em janelas de 4 min)

| Set | Duração | BPM início→fim | Leitura |
|---|---|---|---|
| Eco Festival, 4 decks (2022) | 95,5 min | 151→155,6 | rampa lenta de +4,6 BPM no set inteiro |
| We Are One Vol. 17 (2021) | 71,7 min | 146,9→154,8 | rampa +7,9 BPM, começa techno e termina hard |
| Hard Education Class 156 | 60,4 min | 160 cravado (pico 164) | schranz de podcast: teto desde o início |

RMS por janela quase constante (Eco −13,8 a −16,1 dB): **não há arco de
volume, há arco de BPM e de densidade**. A pista nunca "respira" por queda
de nível; respira por breakdown curto dentro da faixa e volta no mesmo nível.

## 3. As eras e o BPM-alvo (decisão antes de compor)

| Era/modo | BPM | Caráter | Quando usar no Reborn |
|---|---|---|---|
| Resistohr (techno) | 130–135 | groove, espaço, hipnose | abertura de set, faixa de transição |
| Transição | 146–150 | hard com groove, bass mais presente | pista aquecendo; o hard da casa a 150 mora aqui |
| **Hard 4-decks moderno** | **155 cravado** | assinatura atual: 9/9 faixas recentes exatamente 155 | **alvo padrão pista 2027** |
| Schranz/Hard Education | 158–164 | loop industrial, melodia mínima | pico de set, faixa-ferramenta |

- 155 não é "mais ou menos": é o centro gravitacional. Faixa nova mirando a
  assinatura nasce a **155**; 150 é a versão groove; 160 é a versão schranz.
  (Spec antiga do dono 159–160 continua válida como teto, não como padrão.)
- Set inteiro sobe 4–8 BPM do início ao fim. No Live PA, programar a rampa
  por faixa (±2 BPM por troca), nunca salto seco de 150→160.

## 4. Espectro-alvo medido (mediana das 13 faixas hard)

| Banda | % da energia | Função |
|---|---|---|
| 20–40 Hz | 1,1 | quase nada: sem sub-infrassom desperdiçado |
| 40–60 Hz | 19,2 | fundo do kick/rumble |
| 60–90 Hz | 30,5 | **coração: fundamental do kick tonal** |
| 90–120 Hz | 16,9 | corpo do kick + bass |
| 120–200 Hz | 12,4 | bass rolante / low-mid percussivo |
| 200–400 Hz | 2,3 | **vazio deliberado** (lama fora) |
| 400–1000 Hz | 2,9 | stab/voz quando entra, senão vazio |
| 1–2 kHz | 2,6 | ataque do stab, clap, metal |
| 2–4 kHz | 1,9 | click do kick, presença |
| 4–8 kHz | 2,0 | hats |
| 8–11 kHz | 0,5 | ar mínimo, sem brilho de EDM |

- **66,6% da energia em 40–120 Hz.** Grave dominante mediano 62 Hz
  (≈ Si1); faixa útil 54–70 Hz (Lá1–Dó2). Kick afinado na tônica, sempre.
- Centróide espectral mediano **362 Hz**: som escuro, físico, sem agudo
  decorativo. Se a faixa do dono soa "brilhante", está fora da assinatura.
- Correlação estéreo mediana **0,94**: praticamente mono. Grave, kick, bass
  e percussão principal no centro; estéreo só em delay/reverb/hats finos.
  Faixa que desmorona em mono está errada para esse som.
- Crest factor mediano 9,1 dB; LUFS integrado medido −5,7 a −10,4 (YouTube,
  já limitado). Alvo Reborn sem clipping: **−8,5 a −9,5 LUFS, TP −0,8 dB**
  (o ponto das correções das faixas da casa), não perseguir −6 à custa de
  estourar — loudness vem da densidade do grave, não do limiter esmagando.

## 5. Perfil de steps medido (a grade rítmica da assinatura)

Onset médio por step (0–15), 9 faixas a 155 BPM, normalizado:

```
step:        0    1    2    3    4    5    6    7    8    9   10   11   12   13   14   15
kick 35-130  .93  .28  .15  .35  .97  .25  .14  .32  .96  .26  .12  .37  .93  .28  .12  .34
bass 60-250  .75  .26  .16  .51  .75  .31  .15  .49  .74  .30  .14  .51  .74  .30  .12  .46
mid 0.8-4k   .51  .66  .53  .33  .55  .58  .65  .47  .46  .60  .44  .44  .48  .67  .57  .41
hat 6-10.5k  .41  .66  .53  .58  .46  .56  .63  .64  .41  .60  .54  .58  .42  .67  .52  .57
```

Leitura (isto é a receita rítmica, não opinião):

1. **Kick four-on-the-floor absoluto** (steps 0/4/8/12 ≈ 0,95), com respiro
   residual nos steps 3/7/11/15 (0,32–0,37) = cauda/rumble chegando no
   próximo kick, não segundo kick.
2. **Bass antecipa**: pico secundário nos steps **3/7/11/15** (0,46–0,51) —
   o baixo rolante incha no último 16º antes do beat (rumble + nota de
   passagem), criando o empurrão "para frente" do schranz. Bass reto só no
   offbeat (2/6/10/14 ≈ 0,14) é o ponto MAIS FRACO da grade: **offbeat
   clássico de house/techno não é a assinatura**; quem manda é a
   antecipação do 16º.
3. **Percussão média contínua e sincopada**: mid nunca zera (0,33–0,67),
   acentos em 1/6/13 — loop industrial/percussivo de 16ºs com acento
   deslocado, não clap reto em 4/12.
4. **Hats em 16ºs contínuos**, mais fracos no beat (0,41, mascarados pelo
   kick) e fortes entre beats (0,53–0,67): a máquina de costura que cola
   as camadas quando empilhada nos 4 decks.
5. Shuffle ≈ 0. A grade é reta e mecânica; o groove vem da antecipação do
   bass e do acento deslocado da percussão, não de swing.

## 6. Os tipos de som exatos (receitas)

Cada som abaixo é um TIPO com função, faixa e receita Reborn. "Exatamente
igual" = mesmo tipo, mesma faixa, mesma função na grade — material próprio.

### 6.1 Kick tonal distorcido + rumble (o dono da faixa)
- Fundamental 54–70 Hz afinada na tônica (medir o BD do kit antes de
  compor; kit cuja raiz não é a tônica troca de papel, nunca força).
- Três camadas num sample só: click 2–4 kHz curto, corpo 60–90 Hz, cauda
  rumble 40–120 Hz sustentando até o próximo kick (steps 3/7/11/15).
- Distorção no corpo/cauda, nunca no click. Se o click sumiu, passou.
- Reborn: 909 BD como dono (decay longo), DIST 24–48 sobre a máquina do
  kick ou kit já distorcido; 808 BD só como camada baixa complementar
  (corpo/clique 120–250 Hz) quando os kits são de propósito diferentes —
  regra do dono: **não trocar kit, resolver na mix** (nível/PCF/decay).
- Um kick dono por faixa. Dois kicks four-on-the-floor em 127 = lama
  (defeito nº 1 das correções das faixas da casa).

### 6.2 Bass rolante (rolling bass / rumble bass)
- Nota pedal na tônica, ritmo de antecipação (steps 3/7/11/15 + sustento),
  60–200 Hz, mono, distorção leve de médios (reese contido ou 303 grave
  com cutoff fechado).
- Reborn: 303-2 GRAVE (tune no centro, cutoff baixo, resonance média,
  accent nos steps de antecipação, slide curto ligando ao beat) OU lane
  grave do kit. Nunca as duas coisas brigando na mesma oitava.
- Harmonia: pedal + vizinhos frígios (♭2) e quinta; centro menor/frígio
  (cromagramas medidos concentram tônica + ♭2/♭3 — ex.: Lá/Sol#/Mi,
  Si/Lá#/Mi, Dó/Sol#). Camelot 5A/6A/8A típicos; declarar o centro.

### 6.3 Percussão metálica contínua (a cola)
- Loop de 16ºs: hats fechados + ride/metal + rim/shaker, acento deslocado
  (steps 1/6/13), 4–10 kHz hats, 0,8–4 kHz metal.
- Reborn: 909 CH/OH/RC + 707 lanes metálicas (CH/OH/CC/RC) com levels por
  voz domados (§10 — blip alto é defeito, não caráter); PCF bandpass na
  máquina de percussão para separar do sub.
- Função: preencher o espectro que o kick não ocupa para a faixa aceitar
  outra camada por cima sem buraco.

### 6.4 Stab de rave / sirene / hoover (a melodia)
- Acorde curto percussivo ou sirene de 1–2 notas, 400 Hz–4 kHz, entra em
  frase de 2–4 compassos, some por 8–16. É o único elemento "melódico"
  além do acid; pad longo não existe neste som.
- Reborn: 303-1 com cutoff alto/resonance alta em notas curtas com accent,
  ou lane de stab do kit 707; delay curto sincronizado (3/16) só nela.
- Dissonância controlada (♭2, trítono de passagem) é caráter; desafinação
  do grave é defeito. Não confundir os dois.

### 6.5 Acid grave (303-1)
- Linha curta, grave, slides e accents fora do beat, cutoff automatizado
  por seção (sobe no build, fecha no breakdown). Pattern gira: nunca o
  mesmo pattern >32 compassos (platô = defeito medido nas correções).
- DW-303 é o motor; tune no centro (64), resonance/decay sãos. 303 fina e
  aguda reprova (spec do dono).

### 6.6 Vocal chop / shout (o tempero humano)
- Fragmento vocal curto, ritmado, tratado (pitch/formante/distorção leve),
  como percussão melódica — nunca vocal cantado longo, nunca letra inteira.
- Reborn: lane 707 com sample próprio/livre do dono; sem sample, omitir —
  não sintetizar voz falsa nem usar vocal de terceiro.

### 6.7 FX de transição (a tesoura dos 4 decks)
- Noise riser curto, impacto reverso, corte de silêncio de 1 step a 1
  compasso antes do drop, fill de toms de 1 compasso a cada 16/32.
- O corte seco é assinatura: drop entra sem aviso longo; breakdown dura
  8–16 compassos, não 32+.

## 7. Arranjo medido (energia por blocos de 16 compassos)

Padrão recorrente nas faixas a 155 (energia normalizada por bloco):
começa alto (0,75–0,99 — kick cedo, intro curta de DJ), platô de pressão
0,85–1,0, **mergulho de breakdown 0,28–0,57 por volta de 1/3 e/ou 2/3**,
retorno imediato a 0,9+, bloco final no máximo (1,0). Duração mediana
5:26 ≈ 210 compassos a 155.

Template Reborn (versão normal, ~5:30 a 155 ≈ 212 compassos):
- 1–16: kick + hats (intro mixável, já com pressão)
- 17–48: + bass rolante + percussão metálica (groove completo)
- 49–80: + stab/acid em frases (identidade)
- 81–96: breakdown (sem kick, acid/stab + build de cutoff/noise)
- 97–144: drop completo, variação de pattern a cada 16–32
- 145–160: segundo breakdown curto ou corte seco + fill
- 161–196: drop final, tudo, pattern mais forte
- 197–212: strip para outro (kick+hats)

Versão DJ (padrão do dono, ~7 min): intro 48 compassos só kick/hats
(808 percussão entra no 33), outro 24–56 com strip progressivo, miolo
idêntico. Duas versões sempre: DJ + normal, nomes completos autorais.

Anti-padrões medidos como defeito: intro ambiente longa, breakdown de
32+ compassos, mesmo pattern >32 compassos, energia caindo no final,
fade-out (o fim é strip seco para o DJ virar a próxima).

## 8. Harmonia e tonalidade

- Centro menor/frígio, pedal na tônica; movimento máximo ♭2–1–5–♭7.
- Raiz do kick = tônica = pedal do bass = raiz dos toms que soam como
  blip (LT/MT/HT afinados ou domados por nível — blip fora do centro em
  nível alto reprova, §10).
- Camelot: declarar (ex.: Dó menor 5A, Sol menor 6A); faixa vizinha de set
  em ±1 ou relativo; salto +2 só com corte seco de 4 decks.
- 303-2 pedal grave; 303-1 frase ácida dentro da escala, transposição só
  por seção inteira, nunca nota solta fora do centro sem função de tensão.

## 9. Técnica 4 decks → Live PA Reborn (a camada é a unidade)

O set hard 4-decks é composição ao vivo por empilhamento. Tradução:
- Instância A = faixa principal (kick dono + bass). Instância B = camada
  (percussão metálica + stab/acid de outra faixa no mesmo BPM/Camelot).
- Nunca dois kicks donos ao mesmo tempo: ao empilhar, cortar o grave de
  uma instância (EQ/level da máquina de kick) — é o gesto que eles fazem
  no mixer, e o que a mix de dois kits diferentes exige dentro da faixa.
- Cortes secos em fronteira de 16 compassos; fill de 1 compasso anuncia.
- Rampa de BPM do set: +4 a +8 no total, por degraus de faixa.
- Patterns do Reborn pensados como camadas separáveis: cada máquina com
  papel único (§6) permite ligar/desligar camada sem desmontar a faixa —
  compor já pensando no empilhamento, não adaptar depois.

## 10. Masterização por voz para esta assinatura

Procedimento completo em `reborn-correcao-masterizacao-rbs`; alvos daqui:
- Medir cada voz isolada dos dois kits (pico, banda dominante, raiz).
  Blip = voz percussiva (clap/rim/tom/cowbell/ride) com pico acima do
  kick ou decay longo em nível alto. Caso medido em faixa da casa:
  clap −1,9 dB (+4,8 acima do kick) → level 84→44. Regra: **nenhuma voz
  percussiva acima do kick; tom com decay 127 só se for o blip-assinatura
  declarado e em nível domado** (ex.: LT do A3 que o dono aprovou —
  manter e até prolongar, sem estourar).
- Levels de partida (0–127): kick dono 88–96, camada 808 70–80, bass
  303-2 80–90, acid 303-1 70–84, hats 60–72, clap/rim 44–60, toms
  60–78, stab 70–84. Ajustar medindo, não no chute.
- Efeitos audíveis ou desligados: PCF amount/resonance >0 com automação,
  DIST 24–48, delay só nas 303/stab, comp do master como cola (não
  esmagar: comp 100 = defeito). Efeito fantasma (amount 0 com automação)
  reprova.
- Headroom: mix cru ≈ −17 a −18 LUFS / TP −5 dB; master −8,5 a −9,5
  LUFS / TP −0,8. Espectro final dentro da tabela §4 (±3 p.p. por banda
  grave). Mono-compatível (correlação ≥0,9).

## 11. Checklist QC pista 2027 (antes de entregar)

1. BPM declarado da era certa (155 padrão / 150 groove / 160 schranz).
2. Kick dono único, afinado na tônica medida do kit; rumble presente.
3. Bass antecipa nos steps 3/7/11/15; offbeat reto não é o groove.
4. Percussão contínua 16ºs com acento deslocado; hats entre beats.
5. Espectro §4: 40–120 Hz ≈ 2/3 da energia; 200–1000 Hz vazio; escuro.
6. 303s ligadas, graves, tune no centro, patterns girando ≤32 compassos.
7. Breakdown 8–16 compassos em 1/3 e/ou 2/3; drop sem aviso longo.
8. Nenhuma voz percussiva acima do kick; blips medidos e domados.
9. Efeitos audíveis; nenhum fantasma; comp cola, não esmaga.
10. Mono-compatível; LUFS/TP medidos sem clipping; infos limpas (nome
    autoral completo, sem site, sem mencionar correção, só o tipo).
11. Duas versões DJ + normal quando for música do dono; upload no catálogo próprio.
12. Prova final é o ouvido do dono exportando no app (DW-303 + MBUS);
    render por stems é prova de medição, declarar a diferença.

## 12. Fontes e limites

- Canal de referência (200 vídeos catalogados; 14 faixas + 3 sets com
  áudio extraído e medido localmente em 20/12/2026). Site oficial
  fonte oficial do setup 4 decks.
- Limites honestos: medição sobre opus do YouTube (loudness/espectro
  aproximados, não master); cromagrama indica centro provável, não
  transcrição; perfil de steps é média de 9 faixas (assinatura, não
  partitura de nenhuma faixa); sets medidos em janelas de 4 min.
- Atualizar esta skill quando nova era/BPM aparecer no canal: repetir o
  método do §2 e registrar a data — assinatura é medida, não memória.

## Anti-mecânico (regra permanente)
Nunca trocar pattern religiosamente a cada 8 compassos. Frases irregulares
3/5/7/11/13 compassos, durações diferentes por máquina (303-1, 303-2, 808,
909 dessincronizadas entre si), break curto fora da grade, retorno antecipado
ou atrasado 1-3 compassos. Knobs das 303 automatizados de forma assimétrica
a cada 1-3 compassos (cutoff/resonance/env_mod/decay/accent), trajetória por
energia da seção + variação, nunca degrau igual a cada 8. Micro-variação de
level das vozes de bateria. Intro/outro DJ longos continuam, mas por dentro
a frase respira irregular — previsibilidade mata a pista.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).


## Kits hard 4-decks (biblioteca Drive) — samples novos (23/12/2026 23:03, ordem do dono)

Pasta no Drive: **Definition Of Hard Techno DOHT Hardtechno Resistance by
pacote WAV/MIDI de hard techno** — 26 pastas, 653 arquivos (609 wav, 30 mid). Shots
baixados e analisados localmente (`~/workspace/hardtechno-4decks-drive/`,
`analise.json`): Kicks 76+15 distorcidos+7 longos+7 sub bass, Percs 30,
Rave Shots 20, Claps 15, Snares 32, Closed Hats 33, Open Hats 40,
Rides 30 (305 shots). Loops/synths/MIDI do pack não entraram nos kits.
Medição: fonte clipa (pico mediano +3,0 dBFS) — masterização por voz
obrigatória (DC fora, declip tanh, pico-alvo por papel: BD −1, SD/CP −2,
hat/cy −6 dB). Kick dono medido: Kickdrum Shot 28, fundamental 61,9 Hz
≈ Si1, 56% da energia em 60–120 Hz → tônica da faixa em Si menor/frígio.

Kits recriados e publicados (reborn-338-samples, commit 4508a44, índice
812→814, listed:true, jsDelivr purgado): **kit Especial 4-decks Drive 808** (nome no índice mantido)
(24 slots) e **kit Especial 4-decks Drive 909** (nome no índice mantido) (21 slots), kit completo com
samples novos, sem reuso dos kits Especial 155 antigos. Fontes por
slot: BD Kickdrum 28; 909 BD1 Distorted 10, BD3 Long 5, BD4 Distorted 9;
SD Snares 1/3/2/6; CP Clap 2, HC Clap 15; CH Closed Hat 15; OH Open
Hat 2; CY/CCY Ride 25, RCY Ride 3; perc/rim/cb Percs 14/19/11/2/7;
N1/MA/MC Rave Shots 17/16/11; N2/LC Sub Bass 6/3; LT Kickdrum 76
pitch 0,8 LP; toms de snare pitch/LP declarados. Slots derivados
(pitch/filter/mix) declarados em `build_kits.py` da pasta de trabalho.

Faixa-prova: **hard techno 4-decks (DJ Mix)**
155 BPM, Si menor frígio, 271 compassos, 6:59,6, intro/outro DJ.
QC arranjo: gaps múltiplos de 8 = 0 nas 4 máquinas, trocas totais
sincronizadas = 0, clímax único escalonado (303-1 227, 303-2 228,
808 229, 909 230), automação 303 assimétrica 1–3 compassos.
RKIT com os dois kits + MBUS/MSTR/VSTR, INFO sem links. Render ORB com
.rbm do kit real: −9,48 LUFS / TP +3,16 (clipa — prova MP3 limitada).
Prova final é o ouvido do dono no app; não subiu para rb-songs.
