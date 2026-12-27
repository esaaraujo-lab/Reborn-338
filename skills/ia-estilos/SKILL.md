---
name: ia-estilos
description: "Taxonomia profunda de música eletrônica do Reborn 338: catalogar RBS/mods e gerar patterns por estilo/subestilo — BPM, groove/bumbo, baixo, papel da 303, harmonia/Camelot, sinais de catalogação (pasta/USRI/nome/sinal do mod), armadilhas, confiança e resíduo. Famílias: house, techno, trance, DnB/jungle, breakbeat/big beat, electro, IDM/ambient/downtempo, hardcore/gabber/hardstyle, hard techno/schranz, dubstep/riddim, UK garage/2-step, hip-hop/trip-hop, synthwave/EBM/industrial, disco/funk edits."
---

# ia-estilos — Taxonomia de estilos (Reborn AI)

Skill-mapa dos estilos: serve a dois usos — **catalogar** RBS/mods da coleção
(estilo + subestilo + confiança) e **gerar** patterns no motor (`ia-patterns`:
preset de escala, densidade, swing, padrão de bumbo, papel da 303; o prompt
leva estilo + BPM + artistas — `ia-arquitetura`). Aprofundamentos sem duplicar:
techno → `ia-techno`; hard techno/schranz/hardcore → `ia-hard-techno`;
DnB/jungle (14 subestilos, sound design, checklist por slot) →
`ia-drum-and-bass`; escalas/modos/Camelot → `reborn-teoria-musical` §10;
cadeias de master por estilo → `reborn-masterizacao` (`estilos/`); síntese/mix
→ `reborn-musica-eletronica`.

## Regras de catalogação (valem antes das tabelas)

1. **BPM nunca atribui estilo sozinho** — é apoio, nunca prova. Faixas se
   sobrepõem (quase tudo vive entre 120–150) e há ambiguidade metade/dobro
   (DnB 174 = 87; dubstep 140 = 70; downtempo 90 = 180). Quem decide é o
   **groove do bumbo + desenho do baixo**; BPM só confirma ou levanta dúvida.
2. **Ordem de evidência:** pasta da coleção → USRI (nome/autor/comentário do
   arquivo) → nome do arquivo → sinal do mod (samples, kits, patterns,
   densidade, distorção) → BPM como apoio. Sinal forte de groove vence
   keyword fraca de nome; keyword explícita de subestilo ("schranz", "goa",
   "jungle") vence BPM fora da faixa típica.
3. **Schranz é Hard Techno** (decisão do dono): catalogar como
   `hard techno / schranz`, nunca como família separada.
4. **Confiança:** **alta** = 2+ sinais independentes concordam (ex.: pasta +
   groove, ou keyword + baixo característico); **média** = 1 sinal forte ou
   2 fracos; **baixa** = só BPM/keyword genérica ("techno", "dance", "rave").
   **Resíduo** = não fecha: registrar como resíduo com o motivo (sinais
   conflitantes, groove ambíguo, arquivo corrompido/sem USRI) — **nunca
   chutar** para fechar a conta. Resíduo relatado > estilo inventado.
5. **Harmonia/Camelot é tendência, não sinal de catalogação:** lado A (menor,
   miolo 4A–9A) domina techno/hard/DnB/acid/trance; lado B (maior) e o
   relativo A↔B aparecem em house/Detroit/disco. Registrar código Camelot +
   modo ao catalogar kit/mod (método: `reborn-teoria-musical` §10); tonalidade
   sozinha não classifica nada.
6. **Papel da 303** (vocabulário fixo p/ geração): **protagonista** (linha é a
   track), **co-protagonista** (riff que responde ao baixo), **apoio** (riffs
   curtos/percussivos), **textura** (poucas notas, filtro manda), **ausente**
   (não forçar 303 onde o estilo não pede — liquid, deep, ambient).

## Árvore de decisão rápida (pelo bumbo)

- **4 no chão** → house / techno / trance / hard / disco (separa pelo baixo e
  pela densidade: ver armadilhas).
- **Break quebrado** (amens, loops cortados) → jungle/DnB (170+) ou
  breakbeat/big beat (110–140).
- **Two-step / kick sincopado com snare no 2 e 4** → DnB moderno (174),
  UK garage/2-step (130–140), dubstep half-time (140, snare no 3).
- **Kick eletro sincopado + snare seco** → electro / EBM / synthwave.
- **Boom-bap / swing pesado** → hip-hop / trip-hop (80–100).
- **Sem bumbo ou bumbo esparso** → ambient / downtempo / chillout / IDM.

## 1. House — 118–130, 4 no chão, clap 2/4, hats no contratempo

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia/Camelot |
|---|---|---|---|---|---|
| Chicago/classic | 118–126 | 4x4 seco, caixa 909, piano stabs | linha funk curta, oitavas | apoio (acid nasceu aqui) | maior/menor 7, lado B frequente |
| Deep house | 118–124 | 4x4 macio, hats shuffle, muito espaço | notas longas e redondas, poucas/compasso | ausente/apoio discreto | acordes 7ª/9ª, relativo A↔B |
| Tech house | 122–128 | 4x4 + percussão latina/tribal, hats abertos contratempo | groove repetitivo, notas curtas sincopadas | riffs curtos percussivos | menor, 1 acorde pedal |
| Progressive house | 120–128 | 4x4 hipnótico, builds longos, sem drop seco | rolling/off-beat suave, arpejos | textura melódica | menor melódico, progressões i–VI–III–VII |
| Afro house | 118–124 | 4x4 + percussão africana ao vivo, shakers | sub redondo, frases curtas | ausente | menor dórico, vocais/cantos |
| Future house | 124–128 | 4x4 com drop de baixo metálico (donk/fm) | baixo FM que "fala" no drop | ausente | menor, drop manda |
| Acid house | 120–135 | 4x4 cru, caixa simples | a própria 303 é o baixo | **protagonista**, slides longos, acentos fora do tempo, cutoff subindo | 1 nota/escala menor, ressonância alta |

Sinais: keywords `house, deep, tech-house, prog, afro, future, acid house`;
samples de piano/strings disco, vocal soul/diva, kit 909 limpo. Armadilhas:
progressive house × progressive trance (trance tem rolling bass semicolcheia e
build eufórico; prog house é contido) e × melodic techno (techno é mais escuro
e percussivo); tech house × minimal techno (tech house tem groove funk e
vocal/percussão latina; minimal é esqueleto).

## 2. Techno — 120–145, 4 no chão pesado (detalhe: `ia-techno`)

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia/Camelot |
|---|---|---|---|---|---|
| Detroit | 120–135 | 4x4 quente, snare/clap com groove, strings | funk melódico, acordes | linhas melódicas | maior/menor soul, lado B |
| Berlin | 128–140 | 4x4 cavernoso, reverb de galpão, hats metálicos | nota única/off-beat, rumble | textura escura | menor, 4A–9A |
| Minimal | 122–132 | esqueleto: kick, click, micro-sons | quase nada, 1–2 notas | textura, poucas notas, muito filtro | pedal menor |
| Dub techno | 118–128 | 4x4 macio afogado em delay/reverb | sub profundo e lento | ausente (acorde dub é o riff) | acorde menor 7ª com eco |
| Industrial techno | 130–145 | 4x4 com ruído, metal, distorção | distorcido, repetitivo | ácida agressiva | menor/atonal |
| Acid techno | 130–145 | 4x4 duro, hats abertos | off-beat curto | **protagonista** rápida e ácida | menor, 1 escala |
| Hypnotic | 128–140 | loop que gira, percussão tribal sutil | rolling grave contínuo | textura hipnótica | pedal, variação mínima |

Sinais: `techno, detroit, berlin, minimal, dub techno, industrial, acid,
hypnotic, raw, warehouse`; kit 909 pesado, sem vocal melódico, arranjo por
camadas. Armadilhas: dub techno × deep house (dub = acorde com delay e
escuridão, sem groove funk); hypnotic × trance (sem rolling bass de
semicolcheia nem euforia); industrial techno × EBM (EBM tem baixo sequenciado
de 16avos e estrutura de canção/voz).

## 3. Trance — 132–150, 4 no chão, rolling bass de semicolcheias

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia/Camelot |
|---|---|---|---|---|---|
| Uplifting | 136–142 | 4x4 + clap, breakdown pianístico | rolling off-beat | arpejo co-protagonista | menor→relativo maior no breakdown |
| Progressive trance | 130–138 | 4x4 contido, groove prog | rolling suave | textura melódica | menor, progressão longa |
| Psytrance | 140–148 | 4x4 seco e preciso, hats fechados | rolling KBBB (kick + 3 baixos) | linhas rápidas hipnóticas, squelch | menor/frígio, 1 nota pedal |
| Goa | 140–150 | 4x4 orgânico, percussão tribal | rolling melódico | **protagonista** melódica, escalas exóticas | frígio dominante/harmônica menor |
| Full-on | 142–148 | 4x4 enérgico, drops claros | rolling com paradas | riffs melódicos de festival | menor melódico |
| Dark psy | 148–160 | 4x4 sombrio, sons de floresta/FX | rolling rápido e grave | textura atonal/FX | menor/atonal |

Sinais: `trance, uplifting, psy, goa, full-on, darkpsy, forest`; supersaw,
arpejo, breakdown longo. Armadilhas: **trance × techno** (ambos 135–140 4x4:
trance tem rolling bass semicolcheia + melodia/breakdown; techno tem baixo
mínimo/off-beat e arranjo por camadas sem euforia); psy × hard trance/hard
techno (psy mantém KBBB limpo e FX psicodélicos; hard distorce o kick);
goa × psy moderno (goa é melódico/orgânico anos 90).

## 4. Drum & Bass / Jungle — 160–180 (174), break/two-step (detalhe: `ia-drum-and-bass`)

Resumo (14 subestilos, sound design e checklist por slot na skill irmã):
jungle (160–170, amen cortado, ragga/sub 808), liquid (170–176, soul/jazz,
sub melódico), neurofunk (172–178, reese técnico), jump up (172–176, baixo
wobble cômico), rollers (deep groove contínuo), dancefloor, deep, halftime
(170/85, half-time), techstep/darkstep (sombrio, industrial), drumfunk
(breaks editados), atmospheric (pads), ragga jungle, hardstep.
Baixo: sub grave longo + reese (ver "Baixo arrasador" abaixo). 303: rara —
quando entra, linha curta e agressiva. Harmonia: menor, 4A–9A; liquid usa
relativo maior. Sinais: `dnb, d&b, jungle, liquid, neuro, jump up, amen,
ragga`; break ou two-step é o sinal-mestre.
Armadilha-mãe: **DnB 170 × hard techno/schranz 160–170** — mesmo BPM, mundos
opostos: DnB quebra o bumbo (two-step/break, snare forte no 2/4 a 174) e o
baixo é sub/reese longo; hard techno é 4 no chão com kick distorcido/rumble
contínuo. Ouvir o kick resolve em 2 compassos. Jungle × DnB moderno: amen
fatiado + sub 808 + sample ragga = jungle; two-step limpo = DnB.

## 5. Breakbeat / Big Beat — 110–140, break funk/rock em loop

Bumbo: break quebrado (não 4x4), caixa forte. Baixo: linha funk/rock
sampleada ou synth curto. 303: apoio ácido ocasional (nu-skool breaks).
Harmonia: menor funk/dórico. Sinais: `breaks, breakbeat, big beat, nu skool`;
samples de guitarra/vocal rock, sirenes. Armadilhas: breakbeat 130 × house
(mesmo BPM, bumbo quebrado decide); big beat × electro (big beat é rock/funk
pesado; electro é máquina 808 sincopada).

## 6. Electro — 110–135, máquina sincopada

Bumbo: padrão eletro (kick sincopado, snare seco no 2/4, kit 808). Baixo:
linha funk com slides/oitavas, vocoder/voz robô. 303: linhas melódicas com
slides (electro-acid). Harmonia: menor funk. Sinais: `electro, electro funk,
miami bass, freestyle`; 808 crua. Armadilhas: electro × UK garage (garage tem
shuffle e sub senoidal; electro é seco e reto); electro × synthwave
(synthwave é melódico/nostálgico com gated reverb).

## 7. IDM / Ambient / Downtempo / Chillout — 60–120 (ou sem grade)

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia |
|---|---|---|---|---|---|
| IDM | 90–140 irregular | glitch, cortes, métrica torta | sub fragmentado | textura experimental | qualquer, dissonância ok |
| Ambient | sem pulso | ausente/esparso | drone grave | ausente | pads, modo lídio/dórico |
| Downtempo | 80–105 | beat lento com swing, trip-hop vizinho | sub redondo lento | ausente/apoio | menor/maior jazzy 7ª/9ª |
| Chillout | 90–115 | 4x4 macio ou beat leve | quente e simples | ausente | maior relativo, relaxado |

Sinais: `idm, ambient, downtempo, chill, chillout, lounge`; pads longos, sem
drop. Armadilhas: BPM metade/dobro (downtempo 90 pode ser lido 180 — groove
lento decide); ambient × dub techno (dub mantém 4x4); IDM × DnB (IDM quebra a
grade, não sustenta two-step).

## 8. Hardcore / Gabber / Hardstyle — kick distorcido manda (detalhe: `ia-hard-techno`)

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia |
|---|---|---|---|---|---|
| Hardcore (early/rave) | 150–180 | 4x4 com hoover/stabs | curto distorcido | ácida rápida | menor, stabs |
| Gabber | 170–200 | kick gabber (distorcido, pitch no ataque) 4x4 | o kick É o baixo | apoio agressivo | menor/atonal |
| Hardstyle | 148–155 | kick com punch + tail distorcida, reverse bass | reverse bass entre kicks | ausente (lead supersaw) | menor melódico eufórico |

Sinais: `hardcore, gabber, hardstyle, rawstyle, frenchcore`; kick clipado é o
sinal-mestre. Armadilhas: gabber 180 × DnB 174 (4x4 distorcido × break);
hardstyle × hard trance (reverse bass + tail = hardstyle); hardcore × hard
techno (hardcore é mais rápido e rave/stab; hard techno é groove/rumble).

## 9. Hard Techno / Schranz — 140–165, 4 no chão distorcido (detalhe: `ia-hard-techno`)

Hard techno: kick pesado + rumble (o kick vira baixo), hats abertos,
percussão industrial; schranz: 150–165, loop de percussão metálica
repetitiva e crua, quase sem melodia; hardgroove: groove tribal/funk a
135–145. Baixo: notas curtas agressivas distorcidas sobre sub limpo. 303:
linhas ácidas rápidas por cima. Harmonia: menor pedal, 4A–9A. Sinais:
`hard techno, schranz, hardgroove, industrial hard, peak time`. Armadilhas:
ver DnB × hard (§4); schranz × industrial techno (schranz é loop percussivo
cru e mais rápido); peak-time techno × hard techno (fronteira fina: distorção
do kick e rumble decidem — na dúvida, confiança média e anotar).
Fronteira zaag/uptempo emotiva (kick com cauda saw = baixo, variantes
de kick por seção, 150–160 com rampa até 180): assinatura hard-zaag em
`producao-hard-zaag` — declarar mistura hardstyle/zaag, não schranz puro.

## 10. Dubstep / Riddim — 138–142 (half-time 70), snare no 3

Bumbo: half-time espaçado, muito silêncio entre hits. Baixo: wobble/LFO
(UK dubstep: sub profundo e espaço; riddim: baixo repetitivo minimalista com
pausas; brostep: mid-bass agressivo). 303: ausente (o wobble ocupa o papel).
Harmonia: menor, intervalos de trítono no baixo. Sinais: `dubstep, riddim,
brostep, wobble`. Armadilhas: dubstep 140 × trap/hip-hop (trap tem hi-hats
rolando e 808 melódico; dubstep tem snare no 3 e wobble); riddim × DnB
halftime (halftime é 170/85 com estética DnB).

## 11. UK Garage / 2-Step — 128–140, shuffle e sub

Bumbo: two-step sincopado com swing/shuffle nos hats, snare 2/4. Baixo: sub
senoidal que desliza (warping bass), frases curtas. 303: ausente. Harmonia:
menor/maior soul, acordes Rhodes. Sinais: `uk garage, ukg, 2-step, speed
garage, bassline` (bassline: 135–142, baixo 4x4 warping). Armadilhas: UKG ×
house (shuffle + kick quebrado × 4x4 reto); 2-step garage × two-step DnB
(130–140 e sub soul × 174 e reese — BPM aqui apoia bem, groove confirma).

## 12. Hip-Hop / Trip-Hop — 70–105, boom-bap e swing

Hip-hop: 80–100 (trap 130–150/65–75), bumbo boom-bap ou 808 trap, hats com
rolls no trap, baixo 808 melódico ou sample de jazz/funk; 303 ausente.
Trip-hop: 70–95, beat lento e pesado, samples de filme/jazz, baixo profundo,
clima sombrio; 303 ausente. Harmonia: menor jazzy. Sinais: `hip hop, boom
bap, trap, trip hop, lo-fi` (lo-fi: 70–90, vinil, Rhodes). Armadilhas:
trip-hop × downtempo (trip-hop é mais sombrio/sampleado; fronteira fina —
confiança média ok); trap × dubstep (§10).

## 13. Synthwave / EBM / Industrial — 100–140, sequenciador e máquina

| Subestilo | BPM | Groove/bumbo | Baixo | 303 | Harmonia |
|---|---|---|---|---|---|
| Synthwave | 100–125 | 4x4 ou half-time, gated reverb, toms anos 80 | oitavas de synth | apoio melódico | menor/maior nostálgico, i–VI–III–VII |
| EBM | 115–135 | 4x4 marcial, caixa seca | sequenciado em 16avos, 1 nota | apoio sequenciado | menor pedal |
| Industrial (clássico) | 90–130 | metal, ruído, samples de fábrica | distorcido esparso | textura | atonal/menor |

Sinais: `synthwave, retrowave, ebm, industrial, darkwave`. Armadilhas: EBM ×
industrial techno (EBM tem baixo de 16avos e voz/estrutura; techno é loop de
pista); synthwave × electro (§6); darkwave × EBM (darkwave é canção gótica).

## 14. Disco / Funk Edits — 108–128, groove humano sampleado

Bumbo: 4 no chão com hats abertos no contratempo (disco) ou break funk;
baixo: linha funk tocada/sampleada, oitavas e ghost notes; 303: ausente
(edição moderna pode ter apoio). Harmonia: maior/menor 7 funk, cordas e
metais. Sinais: `disco, funk, edit, nu-disco, boogie`; sample de banda real
decide. Armadilhas: nu-disco × deep house (sample disco evidente × produção
deep original); disco edit × house classic (estrutura da música original
preservada = edit).

## Baixo arrasador (do Drum and Bass)

O peso devastador vem do DnB: duas camadas. (1) Sub: seno limpo e mono nas
notas graves — sente-se mais do que se ouve, nível estável, sem efeitos
estéreo, com ducking sob o bumbo; high-cut ~125 Hz. (2) Mid bass: o caráter —
reese (duas ou mais serras desafinadas, ±25–38 cents, batendo uma contra a
outra; o batimento acelera quando a nota sobe), com filtro notch varrendo
(200 Hz–2 kHz), glide 100–300 ms, voz mono, distorção só nos médios; low-cut
~90 Hz para não brigar com o sub; baixo mono abaixo de 200 Hz. Origem: Kevin
Saunderson, "Just Want Another Chance" (1988, alias Reese). No hard techno
(160 BPM): a linha de baixo usa notas curtas e agressivas distorcidas por cima
do sub limpo — o sub dá o peso, o reese dá o movimento rolante e rosnado, a
303 fica ácida por cima.

## Como o motor usa

- Cada (sub)estilo é um preset de (faixa de BPM, escala/modo, densidade,
  swing, padrão de bumbo, desenho do baixo, papel da 303). Gerar fora da
  faixa típica é permitido como variação declarada, nunca como padrão.
- O estilo escolhido também seleciona a família de preset de masterização
  (`reborn-masterizacao` `estilos/`) e a tonalidade Camelot declarada do mod,
  com slots afinados na roda (mesmo código, ±1 ou relativa —
  `reborn-teoria-musical` §10).
- Ao catalogar: registrar `estilo / subestilo / confiança / sinais usados`;
  resíduo vai para a lista de resíduo com motivo, sem estilo forçado.

## Leitura de notação — classificar pelo som escrito (16/12/2026)

Ordem do dono: **não mexer nas já catalogadas**; aprofundar estilos para
catalogar as **futuras** pelo tipo de som — mod carregado, BPM e bassline.
Convenção: compasso 4/4 = steps 1–16; tempos 1,5,9,13; offbeats 3,7,11,15.
Classificar pelo trecho principal (kick+bass), nunca intro/breakdown.

Assinaturas na grade (BPM é faixa típica, nunca decide sozinho):

| Estilo | Kick/Snare/Hats | Bassline/303 | Discriminador |
|---|---|---|---|
| House 118–128 | K 1,5,9,13; clap 5,13; OH offbeat; swing | offbeat ou groove, raiz/5ª/♭7/oitava | backbeat claro + swing |
| Techno 125–140 | K pesado; clap fraco/ausente; ride 16ths retos | rumble ou rolling `.xxx`, raiz pedal | kick/rumble domina |
| Minimal 120–132 | K seco; click/rim 5,13; hats esparsos, shuffle | sub curto entre kicks, 1–2 notas | densidade baixa, silêncio |
| Trance 132–142 | K+clap+OH offbeat, grade reta | offbeat/rolling seguindo acordes 1–2 compassos | bass segue harmonia |
| Goa/Psy 135–150 | K 1,5,9,13; OH no fim do tempo (psy) | rolling estrito `.xxx`, raiz pedal 8–32 compassos; 303 modal/frígia | intertravamento kick-bass |
| Acid (camada) | herda gênero-base | 303 16ths, raiz–♭3–4–5–♭7–oitava, ♭2 frígio; accent em step fraco, slides, saltos de oitava | articulação 303; tag secundária (`techno+acid`) |
| DnB 160–180 | two-step K 1,11; S 5,13; ghosts | sub/reese longo na raiz | esqueleto + half-time ~87 |
| Jungle 155–175 | break picotado, ghosts densos | sub dub longo, pausas | irregularidade do break |
| Electro 110–140 | K sincopado (sem four-on-floor), S/C 808 5,13, grade reta | bass sincopado raiz–oitava–♭7 | kick quebrado + 808 |
| Ambient/Downtempo | sem backbeat estável / snare só no 9, swing | drone/sub longo | ausência de grade de pista |
| Hard Techno 140–160 | K distorcido, OH offbeat forte | rumble/offbeat/16ths raiz | kick distorcido = baixo |
| Schranz 145–165 | hats em quase todo step, rolls | quase sem bassline separada | densidade extrema de loop |
| Hardcore/Gabber 160–190 | K clipado idêntico por tempo | cauda do kick = nota na raiz | kick tonal domina |
| Hip-Hop 80–100 | K sincopado, S 5,13, swing MPC | sub curto raiz–5ª–♭7 | backbeat + swing |
| Trap (escrito 130–160) | snare só no 9, rolls de hat | 808 longo afinado com slide | half-time explícito |

Features que o classificador lê da notação (`classificar3.py`): four-on-floor
ratio, backbeat 5+13 vs half-time (só 9), síncope do kick, ghost snare,
OH offbeat vs fim-de-tempo, densidade/shuffle; da bassline: dominância da
raiz, histograma de intervalos (♭2/♭3/4/5/♭7), saltos de oitava, repetição,
onset offbeat/rolling, slide/accent (accent em step fraco pesa mais),
cromatismo; do som do mod/kit: header de vozes 808/909 (level/tune/decay),
FX (DIST/PCF/COMP/DELY) e sends, afinidade mod→estilo aprendida; BPM com
half/double-time dobrado. Armadilhas: house×techno×minimal (decidir por
clap/swing/densidade), trance×goa (acordes vs pedal), electro×hip-hop
(reto 808 vs swing), hard techno×schranz×hardcore (densidade vs kick tonal),
DnB 174 × boom bap 87 (grade/ghosts/bass longo), acid não é padrão de
bateria. Treino só em rótulos originais — nunca nas faixas que o próprio
classificador moveu (auto-reforço proibido). Referências de produção:
DnB Academy (two-step), teoria acid 303, guias de gênero Ableton/Sonaa
(house/techno/trance/psy/electro/minimal/hardcore) — método adaptado,
nada copiado.

Protocolo futuro: faixa nova entra por keyword explícita → senão
`classificar3.py` com margem; margem baixa = resíduo declarado, não chute;
registrar estilo/confiança/sinais. Já catalogadas não se movem por
reclassificação.

## Reclassificação por tipo de batida medido (20/12/2026)

Ordem do dono: algumas de Hard não são Hard Techno e estão na pasta com
170 BPM ou mais — reclassificar analisando o tipo de batida. Método
reproduzível: histograma de steps ponderado por compassos de uso de cada
pattern (timeline de pattern select), lanes bd/sd/ch/oh das 808+909
combinadas por máximo, só patterns de length 16; features four =
média bd em 0/4/8/12, bd0, bd10, snare_back = média sd em 4/12,
densidades. Regras de alta confiança aplicadas (71 movimentos):

- **Two-step/halftime → Drum & Bass**: BPM ≥160, bd0 ≥0,6, bd10 ≥0,4,
  snare_back ≥0,6, four <0,5 (ou halftime 80–95 com snare_back ≥0,5).
  Resultado: 59 para DnB (41 Schranz, 14 Trance, 2 Hardcore, 1 Electro,
  1 Minimal).
- **Four-floor ≥185 BPM → Hardcore/Gabber**: four ≥0,7 e densidade bd
  ≥4,5. Resultado: 9 (3 Schranz, 2 Trance, 1 Acid, 1 Ambient, 1 DnB,
  1 Techno). Four-floor 170–184 em pasta Hard = limítrofe schranz
  rápido × hardcore, não mover no chute.
- **Four-floor ≥170 na pasta DnB → Hard Techno Schranz**: 3 (sem
  two-step não é DnB, por mais que o BPM seja de DnB).
- Limítrofes declarados, sem mover: 99 (four-floor 170–184, sem drums
  mensuráveis, BPM <120 em pasta Hard, e Reason/MIDI SysEx ≥170).
- **519 arquivos da pasta Schranz são songs Reason/MIDI** (MThd + dump
  SysEx, sem notas): batida não mensurável pelo parser RB40 — ficam,
  declarados. Escopo medido: 2.043 (Hard Techno 9 + Schranz 1.747 +
  BPM ≥170 nas demais pastas), 1.524 parseáveis RB40.
- BPM nunca decide sozinho; schranz é Hard Techno; reverse bass =
  Hardstyle só como proposta (sem pasta); four-floor 170+ melódico só
  vira Trance/Goa com sinal explícito, não por BPM. catálogo próprio e demos da casa fora do escopo. Commits rb-songs: 4ce60a2, 8c83a80,
  e463952, INDICE bed276c/fd62381 (6.735 = disco).

## Relacionadas

- `ia-techno` — aprofundamento techno (subestilos, sound design, checklist).
- `ia-hard-techno` — hard techno, schranz, hardgroove, hardcore/gabber.
- `ia-drum-and-bass` — DnB/jungle, 14 subestilos.
- `ia-patterns` / `ia-pattern` — motor que consome estes presets.
- `reborn-teoria-musical` — escalas, modos, Camelot §10.
- `reborn-masterizacao` — presets de master por estilo.
- `reborn-colecoes` — catalogação da coleção (pasta/USRI/nome/sinal).
- `reborn-musica-eletronica` — síntese/mixagem.

Validação v3 (16/12, amostra estratificada 813 rótulos originais, CV 5-fold):
música/notação só 25,0% (14 classes, rótulos herdados ruidosos), texto+notação
53,6% (centróide), afinidade mod→estilo piorou (51,0%) e ficou desligada —
mod se reusa entre estilos (pureza mod→estilo 44,1%). Som do kit testado
sobre `tools/mods-catalogo-proprio/analise-808/medidas.jsonl` (845 mods × 46
slots, já medidos): GroupKFold por mod, agregado por grupo de voz ≈40 dims
= 27,4% vs maioria 29,5% — kit sozinho não classifica estilo; valor é prior
fraco/desempate p/ mod raro ou novo, com peso pequeno e validação
GroupKFold-by-mod (CV aleatório vaza identidade). Excluir o catálogo próprio do
treino de som (estilo puro por construção).

## Segunda passada — pontuação cruzada (20/12/2026)

Ordem do dono: cruzar todos os dados dos estilos para reclassificação
mais fiel; batida estilo DnB com BPM baixo entra em Rap/Hip-Hop
(interpretação registrada: "bom baixo" = BPM baixo); buscar amen break
para catalogar DnB; Hard Techno com BPM baixo não é Hard.

**Pesos (reusar na próxima catalogação):** batida medida 40 (four-floor /
two-step / halftime / break-amen), BPM na faixa do estilo 20, INFO/USRI/
nome 20, mod/kit e família dos samples 10, baixo 303 10 (pedal raiz /
acid slides / melódico / ausente). Nenhum sinal sozinho decide, exceto
evidência inequívoca: amen break explícito, hip-hop/trap explícito com
BPM baixo, hardcore/gabber explícito com BPM alto. Move só com vencedor
≥45 e margem ≥15 sobre a pasta atual; empate/margem curta fica e entra
nos limítrofes com a pontuação dos dois primeiros. Pastas hard irmãs
(Hard Techno × Schranz) não se movem entre si por margem.

**Regras novas:** (1) batida DnB (two-step/halftime/break) com BPM <120
→ Hip-Hop (pasta existente `songs/Hip-Hop/`, destino Rap/Hip-Hop);
120–139 divide DnB/Hip-Hop pela pontuação. (2) BPM <130 em pasta Hard
penaliza Hard −25: não é Hard salvo assinatura inequívoca declarada;
reclassifica pela batida+kit+INFO (house/techno/acid/hip-hop/electro).
Corte declarado: 130 BPM. (3) **Amen break detectável:** explícito no
nome/INFO/mod (raro: 0 no escopo) ou assinatura de break fatiado nos
patterns — sd_dens ≥3,2, bd_dens ≥2,5, four <0,6, hats ≥6 (ghost snares
densas, kick sincopado, sem four-floor): 97 no escopo, evidência forte
de DnB/jungle a BPM ≥140, de Hip-Hop a BPM baixo. Sampler/break sample
não é legível no RB40 clássico — declarar, não inventar.

**Resultado:** escopo 2.234 (Hard 1.714 + DnB <140 + BPM ≥170 nas
demais), 519 Reason/MIDI sem batida (só texto; 1 movida por lo-fi
explícito), **216 movidas**: Schranz→House 57, Schranz→DnB 42,
DnB→Hip-Hop 38, Schranz→Hip-Hop 16, Schranz→Trance 16, Schranz→Electro
13, demais 34. Limítrofes 892 com top-2 pontuado no mapa. Pasta DnB só
saiu pela regra Hip-Hop (não reclassificar a pasta inteira). Mapa
máquina-legível p/ remasterização: `songs/CLASSIFICACAO-FINAL.json` no
rb-songs (estilo vencedor, pontuação completa, path final). Commits
rb-songs: lotes 9e29147..649d989 + INDICE/mapa a0c56ea.

## Autoalimentacao diaria (o dono, 21/12/2026)
Esta skill de estilos e a `skill-master-reborn` sao autoalimentadas:
toda musica/mod/kit/desenvolvimento consulta o ramo certo antes e
devolve aprendizado novo depois. Na madrugada diaria: buscar artistas
novos de Techno/Hard/DnB, catalogar por artista/DJ/estilo, gerar stems
MIDI por maquina (303-2/303-1/808/909/707) e registrar aqui e na master,
publicando sanitizado no reborn-338-samples. Ramo pesado novo:
`producao-dnb-pesado`.

**Autorizacao permanente (o dono, 21/12/2026 00:25):** "Sempre permitir
commitar as novas skills e midis" — commit/push de skills e MIDIs novos
no reborn-338-samples e espelhos sem confirmacao a cada vez.

## Rodada madrugada 22/12/2026
Hardgroove (138–144, percussão swingada/toms) e peak-time/hipnótico
(134–140, rolling offbeat) ganham 16 atos e receita em
`producao-techno-classico`; DnB pesado ganha neuro técnico × jump-up
foghorn (8 atos) em `producao-dnb-pesado`. 120 stems novos; banco Midi
941 .mid, stems-midi 723, 169 produtores.

## Rodada madrugada 23/12/2026
Hard-atual pesado (150–158) e industrial/hipnótico (134–141) ganham 16
atos e receita em `producao-hard-150-158`; DnB pesado ganha crossbreed/
PRSPCT (8 atos, 174–177) em `producao-dnb-pesado`. 120 stems novos;
banco Midi 1061 .mid, stems-midi 843, 193 produtores.

## Subestilos de drums DnB dos três reels (23/12/2026)

Expansão da seção 4 com três fontes lidas em grade 16 steps; detalhe
de produção e fusão em `producao-dnb-two-step` §7, modelo "Club Loop
175" (175 BPM, C menor). Classificar pelo snare, não só pelo BPM:

- **Club 175 snare deslocado** (@gauravgjr "CLUB READY LOOP 175",
  175 BPM): snare steps **6/9/12/15** (síncope de semicolcheia ímpar),
  hats offbeat constantes steps pares 2–14, kick esparso, 3 camadas
  enxutas. Sinal-mestre: snare fora do 2/4 clássico sem virar break.
  Não confundir com two-step (âncora 4/12) nem com halftime (snare
  único no 3): aqui são 4 snares deslocados por compasso.
- **Two-step clássico em camadas 174** (@youniquemusicnet "BEAT
  BASICS - DNB"): kick **0/10**, snare **4/12** (beats 2/4), hats
  offbeat entre beats com velocity forte/fraco alternando, ghost
  snare quieto + ride por cima. É o esqueleto-base do DnB moderno
  limpo (≠ jungle amen, ≠ neuro reese técnico): camadas entram uma
  a uma, groove enxuto.
- **Fusão club × two-step** (nossa, declarada): base two-step 4/12
  no 909 + assinatura club 6/9/15 como ghost/camada no 808 e seção
  club dedicada + hats offbeat constantes 175 + ghost/ride/velocity
  do two-step. Clímax junta os dois snares (4/6/9/12/15).
- **Tabela de mix / gain staging** (@freakaholics): não é estilo de
  pattern, é hierarquia de mix que atravessa estilos — kick −10 >
  baixo −12 > snare/lead −14 > hats −18 > pad −20 > FX −22, master
  −6/−3. No rack: 909 topo, 303-2 baixo um plano abaixo, 303-1 lead
  no plano do snare, 808 hats/ghost abaixo, delay send fundo.
  Medir por stems solo do clímax e declarar no QC.
- **Regra permanente (23/12/2026): cada RBS novo vira kit 808/909**
  próprio "Especial <faixa> 808/909" (slots completos, listed:true,
  índice drum-kits do reborn-338-samples) e entra no RKIT/GLOB da
  faixa — o kit é parte do estilo/identidade da faixa na biblioteca.
  Cruzamento: `producao-dnb-two-step` §7 (fusão+mix+kit),
  `producao-dnb-pesado`, `producao-drums-808-909`,
  `producao-estrutura-automacao`, `ia-producao-musical` §6,
  `ia-drum-and-bass`.

## Expansão 23/12/2026 16:55 — kit por RBS + biblioteca de samples do Drive

Ordem do dono: "Expande a skill de estilo". Esta seção amarra estilo,
biblioteca de samples e kit numa regra só; detalhe de produção em
`ia-producao-musical` §6.7, master em `skill-master-reborn`,
masterização por voz em `reborn-masterizacao-voz-kits-mods`, sistema
de kits em `reborn-kits-808-909`.

### Regra permanente: cada RBS novo vira um kit 808+909

- Toda faixa nova nossa gera o kit próprio do par 808+909 dela
  ("Especial <faixa> 808" + "Especial <faixa> 909", slots completos),
  publicado no índice drum-kits do `esaaraujo-lab/reborn-338-samples`
  com `listed: true`, masterizado por voz, RKIT certo/GLOB sem banner
  (gate E-KIT-11) — entra sozinho nos apps pelo índice online, sem
  release nova. Commit/push sob autorização permanente (21/12/2026).
- O kit é a identidade sonora do estilo da faixa: quem abrir a faixa
  ouve o kit dela; quem procurar kit por estilo encontra o kit da
  faixa. Estilo sem kit próprio é estilo pela metade — a classificação
  desta skill (família, BPM, Camelot, função por voz) é o que nomeia e
  agrupa o kit no índice.
- Kits de faixa e kits de biblioteca (abaixo) seguem o mesmo formato:
  um por máquina, nunca kit único misturando 808+909; um kick dono por
  seção continua valendo dentro do par.

### Biblioteca de samples do Drive, analisada por papel

Inventário do Drive: **1.006 arquivos de áudio** catalogados
(`~/workspace/drive-samples-lote1/drive-audio.json`); o lote 1
analisou **27 samples medidos** (duração, pico/RMS dB, crest,
centroide, energia sub-60, nota fundamental, % de clip —
`analise-lote1.json`). Os lotes seguintes alimentam esta seção:
cada lote novo entra aqui com papéis, agrupamento e kits gerados,
sem apagar os anteriores.

Papéis medidos no lote 1 (agrupamento por função, não por nome):

- **Kick/sub dono do grave**: Sub Kick dry/wet (sub-60 ≈ 0,98–0,99,
  nota G), Intro kick (sub-60 0,66, G#), FX Impact Kick (sub-60 0,43,
  C, clip 7,3% — domar na masterização por voz). FX Sub down é
  queda de sub (sub-60 1,0, D#, clip 19,9%): efeito de transição,
  não kick de grade.
- **Snare/clap/rim**: Hi Snare (centroide ~4 kHz), Lo Mid Snare
  (~5,5 kHz, clip 2%), Clap (~4,2 kHz), Rimshot (57 ms, ataque puro),
  Hey (vocal percussivo, papel de clap/shout).
- **Metal/hats/ride**: Ride (centroide ~10 kHz, baixo RMS — camada,
  não esqueleto), Click (~4,9 kHz, ghost/percussão fina),
  Percussion (corpo médio ~2,1 kHz).
- **FX de transição/estrutura**: sweeps up/down/rev, whoosh, swirl,
  build-up hits, white noise longo — papéis de intro/break/clímax,
  mapeados em `producao-estrutura-automacao`; nunca ocupam slot de
  voz de grade sem função declarada.
- **Tonal/melódico**: Arp unproc (G, 7,6 s), Feel Drop proc/unproc
  (D/D#) — referência de motif/pattern via `ia-mp3-midi`, com nota
  fundamental catalogada para casar Camelot com kit/303.
- **Descartar ou tratar**: BV 2_02 silencioso (pico −99 dB) não entra;
  samples com pico acima de 0 dB/clip alto só entram depois da
  masterização por voz (teto e treatment, nunca assar duas vezes).

### Agrupamento: kits e faixas por estilo

- Agrupar por **papel × família de estilo × Camelot**: kick/sub,
  snare/clap, metal e FX da mesma família (hard 150–158, DnB
  two-step/club 175, DnB pesado, fusão Hard DnB, techno clássico)
  formam o par 808+909 da família; sample tonal só entra no kit se a
  nota fundamental casa com o Camelot do kit.
- Lote 1 já gerando os primeiros pares da biblioteca (em construção,
  declarar publicado só com commit no índice): **Especial
  Subterraneo Drive 808/909** (lado grave/sub) e **Especial Arp de
  Vidro Drive 808/909** (lado tonal/metal), slots completos por
  máquina.
- Faixa nova puxa o kit da família dela como ponto de partida e
  devolve o kit próprio "Especial <faixa>" — a biblioteca cresce nos
  dois sentidos: estilo → kit → faixa → kit novo → estilo refinado
  aqui.

### Tudo masterizado, sempre

- Nenhum sample da biblioteca e nenhum kit de faixa entra cru:
  masterização por voz (`reborn-masterizacao-voz-kits-mods`) —
  treatment [gain/HPF/drive] como parâmetro sobre o sample cru do
  pack, teto −6 dBFS de referência, clip domado, headroom devolvido
  ao alvo; assar de novo dobra o tratamento e é proibido.
- QC medido antes de publicar: pico/RMS/crest por voz, sub-60 só no
  dono do grave, nota fundamental × Camelot, RKIT/GLOB sem banner
  (E-KIT-11), `listed: true` conferido no índice servido — índice
  atrasado é defeito, não espera.

### Cruzamentos obrigatórios

`producao-drums-808-909` (esqueleto×camada, um kick dono),
`producao-estrutura-automacao` (FX de transição por seção; §6
drop pelo vazio — riser, grave some, caixa acelera, 1 compasso
vazio, retorno escalonado; caso Puta (Drop) 25/12/2026),
`producao-dnb-two-step` §7 e `producao-dnb-pesado` (famílias DnB),
`producao-hard-150-158` (família hard), `producao-techno-classico`,
`ia-hard-drums-bass` (fusão), `ia-producao-musical` §6 (produção e
entrega), `skill-master-reborn` (regra e espelhos). Estilo novo ou
kit novo sem cruzamento registrado aqui é órfão — não publicar.

### Lote 1 executado (23/12/2026, noite) — resultados medidos

Inventário Drive (listagem paginada completa): **22.693 arquivos**;
áudio 1.006 (767 mp3/20,2 GB, 196 wav/10,5 GB, 42 ogg) — a imensa
maioria é aula/curso e stems longos de mix (CLA/EDMWorkFiles), **não**
biblioteca de one-shots; pasta Muse só tem backups .tar.zst, sem
samples; pasta "Hard" citada em 09/12 não existe mais no Drive atual.
One-shots curtos utilizáveis concentrados em
`Project files/EDMWorkFiles/Audio`: corte do lote 1 = 27 arquivos
≤3,2 MB (15,9 MB), 26 úteis + `BV 2_02.wav` silencioso.

Papéis medidos (duração/centroide/f0/clip): kicks Sub wet (0,47s,
sub60 0,99, G 49Hz, crest 4,9 = corpo saturado), Sub dry (crest 16,
ataque), Intro kick (G# 52Hz), Impact kick (C 64Hz, clip 7,3% =
declipar); snares Lo Mid (D 149Hz, clip 2%) e Hi (C# 283Hz, centroide
4k); Clap (0,48s, 4,2k), Rimshot (0,06s), Percussion (0,34s, 2,1k,
curinga/tom/cowbell por pitch), Ride (centroide 10k = hat/cymbal),
Click (hat curto), Hey (stab vocal 0,37s), Arp (7,6s, G — fatias =
stab tonal), Feel Drop (stab), FX sweeps/whoosh/sub-down/white-noise
(1,8–17,7s, vários com pico float >0dBFS e clip até 19,9% no
Sub down = só fatia declipada em slot curinga/cymbal).

Agrupamento por caráter: **lado grave/sub** (Sub wet/dry, Impact,
Lo snare, clap) → hard techno; **lado tonal/metal** (Intro kick,
Hi snare, Ride/Click, Hey/Arp/Feel) → techno festival. Slots sem
fonte direta (hats, toms, cowbell, SDN, cymbals) derivados por
pitch/filtro/envelope das fontes do lote — declarado, nunca sample
de fora. Masterização por voz assada no pack (DC fora, declip tanh,
alvo de pico BD −1/SD-CP −2/tom −3/hat-cy −6, teto −0,3dBFS),
treatment [0,0,0], listed:true.

Publicado: **Especial Subterraneo Drive 808/909** e **Especial Arp
de Vidro Drive 808/909** (24/21 slots, índice 808→812 kits, commit
239e5de em reborn-338-samples). Faixas próprias de cada kit:
*Subterraneo* (hard 152, Sol menor, 266 compassos/7:00, clímax
escalonado 223–226) e *Arp de Vidro* (techno 140, Sol menor, 245
compassos/7:00, clímax 205–208); gaps múltiplos de 8 = 0, sincronia
total = 0, gate check-demo-kit PASS, RKIT/GLOB sem banner (E-KIT-11),
provas MP3 −11,1/−10,2 LUFS, TP −0,69/−0,78. Próximos lotes:
stems longos EDMWorkFiles/CLA (extrair one-shots de KICK/HH/Sn/Toms),
5_PRACTICE STEMS, e só depois mp3 de curso (não é sample).

## Big beat — Chemical Brothers "It Doesn't Matter" (fontes, 23/12/2026)

Fontes identificadas por tutoriais/créditos/Whosampled: (1) Lothar and the
Hand People — "It Comes On Anyhow" (1968): chant vocal, theremin, bleeps/
swoops, piano preparado (único crédito oficial em Dig Your Own Hole);
(2) 2nd Chapter of Acts — "The Devil's Lost Again" (1974): break de
bateria acústica funky (drums); (3) George Harrison — "No Time or Space"
(1969, Electronic Sound/Moog): FX de ruído Moog (~5:44 da faixa).
Método do kit Especial It Doesn't Matter v3: mapear por elemento —
drums acústicos/funky do break nos slots de bateria, FX theremin/Moog
nos slots de stab/cowbell/maraca/claves — com samples reais da biblioteca
selecionados por medição e masterizados por voz. Áudio das gravações
originais não é baixado/extraído/publicado; chant não reproduzido; nada
é chamado de "original". Tabela fonte por slot em
`~/workspace/your_files/Kit v3 Especial It Doesnt Matter - fonte por slot.md`.
Cruza com `producao-drums-808-909` e `ia-producao-musical`.

## Hard 4-decks, biblioteca Drive 23/12/2026 (23:03)
Pack do Drive "Definition Of Hard Techno DOHT Hardtechno Resistance by
pacote WAV/MIDI" (653 arquivos; 305 shots analisados, fonte clipando
+3 dBFS) virou **kits Especial 4-decks Drive 808/909** (nome no índice mantido) (24/21 slots,
masterização por voz, índice 812→814, commit 4508a44 em
reborn-338-samples). Kick dono 61,9 Hz = Si1. Faixa-prova 155 BPM
Si menor frígio, 271 compassos. Detalhe/fonte por slot:
`ia-hardtechno-4decks` §Kits hard 4-decks Drive.

## Rodada madrugada 24/12/2026 — autoalimentação
24 atos novos catalogados com stems por máquina (120 arquivos):
hard-atual/schranz bounce 150–158 (Vendex, Airod, Jacidorex, Cloudy,
Sikoti, Omaks, XRTM, Schacke), industrial/hipnótico 135–141 (Dasha
Rush, Adriana Lopez, Kr!z, Zadig, Marcal, Arnaud Le Texier, Henning
Baer, Jeroen Search) e DnB neuro pesado 172–175 (Buunshin, IMANU,
gyrofield, L33, Bredren, Arkaik, Fre4knc, Waeys). Banco Midi: 1181
.mid, stems-midi 963, 217 produtores. Detalhe/receitas:
`ia-hard-techno-produtores`, `producao-hard-150-158`,
`ia-dnb-artistas-djs`, `producao-dnb-pesado`.

## Rodada madrugada 25/12/2026 — autoalimentação
24 atos novos catalogados com stems por máquina (120 arquivos):
hard-atual/hard rave 152–160 (Novah, Vieze Asbak, Raxeller, Holy
Priest, KUKO, Nicolas Julian, KLOFAMA, Toxic Machinery),
industrial/hipnótico 134–141 (Ancient Methods, Ansome, UVB, Inhalt der
Nacht, Claudio PRC, Kangding Ray, Svreca, Scalameriya) e DnB neuro
pesado/techstep 172–176 (Merikan, Agressor Bunx, Synergy, Magnetude,
QZB, Visages, Monty, Screamarts). Banco Midi: 1301 .mid, stems-midi
1083, 241 produtores. Detalhe/receitas: `ia-hard-techno-produtores`,
`producao-hard-150-158`, `ia-dnb-artistas-djs`, `producao-dnb-pesado`.

## Perfil 25/12/2026 — hard zaag (sem nome de artista)
Auditoria de 23 reels (sem escuta direta, limites declarados):
schranz/industrial x hardstyle/uptempo zaag, remix melódico emotivo
com kick industrial protagonista (variantes Stomper/Puncher/Jumper
por seção), cauda zaag saw saturada como baixo sem stem separado,
150–160 núcleo, 168/180 extremos, rampa 160→180, drop 8 compassos
sem hats. Skill de estilo `producao-hard-zaag`; stems hard-zaag 160 BPM
(vertente schranz) no banco. Banco Midi: 1306 .mid, stems-midi
1088, 242 produtores.

**Regra permanente (25/12/2026): skill nova sem nome de artista, só estilo** — nome, título e referências pelo estilo/assinatura (ex. producao-hard-zaag, ia-hardtechno-4decks, producao-hipnotico-seco, producao-sampler-techno, producao-catalogo-proprio); assinatura técnica preservada, stems/geradores renomeados, grep zero do nome.

## Rodada madrugada 26/12/2026 — autoalimentação
24 atos novos catalogados com stems por máquina (120 arquivos):
schranz clássico/atual 150–160 (PETDuo, Jason Little, Golpe, DJ Lukas,
Waldhaus, Withecker, Leo Laker, Fatima Hajji), acid techno de Londres
143–149 (Chris/Aaron/Julian Liberator, D.A.V.E. The Drummer, The
Geezer, Sterling Moss, DDR, Rowland The Bastard) e DnB
rollers/jump-up 174–175 (Serum, Voltage, Bladerunner, T>I, Upgrade,
A.M.C, Dutta, Basslayerz). Banco Midi: 1426 .mid, stems-midi 1208,
266 produtores. Detalhe/receitas: `ia-hard-techno-produtores`,
`producao-schranz`, `producao-acid-303`, `ia-dnb-artistas-djs`,
`producao-dnb-pesado`.

## Rodada madrugada 27/12/2026 — autoalimentação
24 atos novos catalogados com stems por máquina (120 arquivos):
hard-atual neo-rave/trance 148–158 (Restricted, blk., Odymel,
Mischluft, Funk Tribu, Narciss, In Verruf, Alt8), schranz clássico
alemão 148–155 (DJ Amok, Weichentechnikk, Tomash Gee, Chris Noise,
Felix Kröcher, Klaudia Gawlas, Linda Pearl, Greg Notill) e DnB
jump-up atual 174–176 (Mozey, Simula, SOTA, K Motionz, Disrupta,
Annix, AC13, skantia). Banco Midi: 1546 .mid, stems-midi 1328,
290 produtores. Detalhe/receitas: `ia-hard-techno-produtores`,
`producao-hard-150-158`, `producao-schranz`, `ia-dnb-artistas-djs`,
`producao-dnb-pesado`.
