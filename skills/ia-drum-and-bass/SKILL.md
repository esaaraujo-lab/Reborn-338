---
name: ia-drum-and-bass
description: "Conhecimento profundo de Drum and Bass para harmonizar os 250 mods DnB do o produtor e criar demos RBS que soam como DnB de verdade. Criada 09/12/2026 por ordem do dono (\"pesquisa extensa para os Drum and Bass e harmonias nos mods de Drum\"), como base da verificação de harmonia dos 250 mods…"
---

# ia-drum-and-bass — Drum and Bass (Reborn AI)

Conhecimento profundo de Drum and Bass para harmonizar os 250 mods DnB do o produtor e criar demos RBS que soam como DnB de verdade. Criada 09/12/2026 por ordem do dono ("pesquisa extensa para os Drum and Bass e harmonias nos mods de Drum"), como base da verificação de harmonia dos 250 mods DnB. Não repete `ia-estilos` (que dá o resumo de 1 linha por estilo), `reborn-samples` (tipos de sample e regras de harmonia do mod), `reborn-teoria-musical` (escalas e modos em geral) nem `reborn-musica-eletronica` (síntese e mixagem) — esta skill é o DnB em profundidade: os 14 subestilos dos nossos mods, o sound design de cada um, a harmonia que cada um usa e o checklist de harmonização por slot.

## O chassi: o que todo DnB tem

- Tempo 170–176 BPM, padrão 174. Um compasso de 4/4 a 174 BPM dura 1,38 s; uma semicolcheia dura ~86 ms. Frases de DJ em 16 e 32 compassos (32 compassos ≈ 44 s).
- Two-step: kick no tempo 1, snare no 2, segundo kick logo antes do 4, snare no 4. Hats em colcheias ou semicolcheias, ghost snares entre os hits principais (na metade da velocidade da snare principal — fantasma que compete com a snare vira bagunça).
- O contraste que define o estilo: a bateria corre rápida (174) enquanto o baixo e a harmonia se movem na metade da velocidade. A cabeça balança a ~87 BPM enquanto os hats correm a 174.
- Break picado: um break de funk/soul (o Amen, 6 segundos de "Amen, Brother", The Winstons, 1969, é o mais famoso) cortado em hits e rearranjado, nunca o loop tocando reto. Camada de break sob a bateria programada, com high-pass a partir de ~200 Hz para o kick programado ser dono do grave. Break clássico é referência de sensação, não sample para levantar — usa break regravado, royalty-free ou limpo.
- Grave em duas camadas: sub limpo (seno, mono, abaixo de ~100 Hz, o peso) + reese/mid bass (o caráter, acima do sub). Low-cut no reese perto de 90 Hz para não brigar com o sub; grave mono abaixo de 200 Hz; confere o grave inteiro em mono antes de fechar.
- Regra do dono para as demos DnB: BPM dentro do padrão (170–176; jungle clássico 160–170), VARIANDO entre as demos, nunca um só BPM para todas. Duração 5–7 minutos. Fonte: `~/workspace/tools/mods-o dono-matic/demo-specs-o dono.md`.

## Os 14 subestilos dos nossos 250 mods

Distribuição dos 250 mods DnB Black Tie (nomes em `~/workspace/tools/mods-o dono-matic/nomes-dnb.txt`, build em `build_dnb_mods.py`). BPM típico de cada um, bateria, baixo, humor e o que muda no kit.

### Jungle (60 mods) — a raiz

- BPM 160–175 (clássico 160–170). Breaks picados e rearranjados (Amen, Think, Funky Drummer), baixo profundo estilo dub/reggae, samples de dancehall e rave antiga. Cru, orgânico, energético. A bateria é complexa (mais que o two-step limpo do DnB moderno); o baixo costuma ser montado com kicks 808. Riffs nos slots duplos: stab de synth antigo de rave, som dub, sempre curto e na tonalidade do sub. Referências: Goldie, LTJ Bukem (lado atmospheric), Congo Natty, Shy FX (lado ragga).

### Liquid (30 mods) — o lado melódico

- BPM 170–176 (174 comum). Acordes exuberantes, piano, Rhodes, cordas, pads e vocais soul sobre two-step rolante e baixo quente e redondo. O sub CANTA: segue a raiz de cada acorde em vez de ficar numa nota só. Harmonia é o centro — acordes de sétima menor e nona (m7, m9, maj9), progressões i–VI–III–VII e i–v–VI–III, mudanças a cada 1–2 compassos. Bateria nítida com swing e ghost notes. Nada de baixo distorcido agressivo aqui; o mid bass é quente e segue os acordes. Referências: High Contrast, London Elektricity, Calibre, Hospital Records.

### Neurofunk (30 mods) — o lado técnico e escuro

- BPM 172–176 (174 comum). Baixo complexo, reamostrado, processado pesado — o neuro bass muda de forma a cada 2 compassos. Bateria firme, dura, clínica. Atmosfera sci-fi/cyberpunk, harmonia reduzida ao mínimo (pedal de tônica + células de semitom). Escalas: frígio e menor natural; trítono como cor de horror. Referências: Noisia, Phace, Mefjus, Black Sun Empire, Spor, Current Value, Billain (RAM, Vision, Critical).

### Ragga Jungle (20 mods) — jungle + dancehall

- BPM 160–170. Jungle com vocais ragga/dancehall e MC. Baixo com ritmos mais complexos (influência reggae), breaks picados, samples de dancehall. O vocal é parte do kit: sample de MC/ragga desafinado com o baixo estraga o mod. Referências: Rebel MC, General Levy ("Incredible"), Shy FX ("Original Nuttah"), 1994.

### Jump Up (20 mods) — o lado divertido e saltitante

- BPM 172–176 (às vezes até 180). Riffs de baixo saltitantes e caricatos, com movimento de pitch — o baixo é o gancho. Bateria simples e direta (o riff carrega a track, não a bateria). Humor e energia alta; hoje mais agressivo e escuro que o jump-up original. Riffs nos slots duplos: o riff saltitante VIVE aqui — curto, melódico, na tonalidade do sub, com pitch que sobe e desce. Referências: DJ Hazard, Original Sin, Taxman, Playaz.

### Rollers (20 mods) — o groove hipnótico

- BPM 170–176. Um groove, uma bassline, 16 compassos por vez. Baixo rolante e hipnótico, poucas viradas, a track gira sem trocar de ideia. O sub segue a harmonia devagar; a bateria é estável e repetitiva. É o subestilo mais fácil de harmonizar (poucas notas, um acorde ou nenhum) e o mais fácil de estragar com sample fora da tonalidade — num roller, uma nota errada repete 16 compassos. Referências: DJ Marky, V Recordings, Calibre (lado rollers).

### Dancefloor (15 mods) — o lado grande e eufórico

- BPM 172–176. Polido, alto, com fills grandes e ganchos. Baixo grande, em camadas, distorcido, mas afinado. Estrutura de build-up e drop, vocais e melodias que ficam na cabeça. Progressões menores i–VI–III–VII sob o vocal. Referências: Pendulum, Chase & Status, Sub Focus (RAM, Mercury).

### Deep (15 mods) — o lado profundo e minimalista

- BPM 170–176. Poucos hits, muito espaço: 170 sentido como 85. Sub profundo e lento, pads longos, bateria esparsa. A harmonia é mínima (uma nota ou um acorde por seção); cada som precisa ter espaço. Excesso de samples no mesmo mod mata o deep — menos é mais. Referências: dBridge, Instra:mental, Autonomic (Exit Records, 1985 Music).

### Halftime (10 mods) — pesado e lento

- BPM 170–175, mas SENTE ~85–87. A snare vai para o tempo 3 (um snare por compasso), o groove balança como hip-hop/trap com sound design de DnB. Espaçoso, pesado, escuro. O baixo é pesado e lento; os hats trap/808 entram. Na demo, o halftime é a quebra de ritmo antes do drop em two-step. Referências: Ivy Lab, Alix Perez, 1985 Music.

### Techstep (10 mods) — o frio e mecânico

- BPM 170–180 (174 comum). Bateria rígida, dura, mecânica, pouco swing. Baixo reese desafinado e distorcido, atmosferas sci-fi e industrial. É o ancestral do neurofunk — o neuro é o techstep com sound design levado ao extremo. Harmonia: frígio, pedal de tônica, células de semitom. Referências: Ed Rush & Optical, Dom & Roland, Bad Company UK, Metalheadz.

### Darkstep (5 mods) — o mais intenso

- BPM 170–176. Breaks agressivos, baixo distorcido, atmosferas sinistras. Mistura DnB com industrial e hardcore; melodias dissonantes e paisagens de horror. A dissonância aqui é intencional — trítono e b2 são cor, não defeito — mas precisa ser UMA dissonância por vez: duas dissonâncias juntas viram barulho. Referências: Dylan, Technical Itch, Freak Recordings.

### Drumfunk (5 mods) — o break como instrumento

- BPM 170–175. Breaks editados à mão, complexos, quase ao vivo. O foco é a bateria, não o baixo: sub simples e profundo, baixo sem firula. Samples de breaks novos (não só os clássicos). A bateria precisa soar tocada, não programada — ghost notes e variações de velocidade são obrigatórias. Referências: Paradox, Seba, Drumfunk (o próprio nome do estilo vem daqui).

### Atmospheric (5 mods) — o lado jazz e ambiente

- BPM 160–175. Pads longos, influência de jazz e ambient, breaks leves. É o ancestral do liquid: o atmospheric/inteligente dos anos 90 (LTJ Bukem, Good Looking Records) virou liquid nos anos 2000. Sub profundo e lento, acordes jazz (sétimas e nonas), samples de jazz. Nada de baixo agressivo; o pad é o centro. Referências: LTJ Bukem, Photek (lado atmospheric), Good Looking Records.

### Hardstep (5 mods) — o agressivo e direto

- BPM 170–176. Batidas secas e pesadas, baixo pesado, kicks e snares que batem sem parar. Mistura hip-hop e ragga com o ritmo do DnB. Simples e intenso: poucos elementos, cada um com peso máximo. Referências: Ray Keith (box set 1996), John B.

## Sound design por parte (o que cada som precisa ser no mod DnB)

- Sub: seno limpo e mono, 30–90 Hz, high-cut ~125 Hz, notas longas que mudam 1–2 vezes por compasso. A raiz do sub fica entre E1 e A1 (41–55 Hz) nas tonalidades de clube — é onde o sub soa cheio sem embaralhar. Ducking sob o bumbo.
- Reese: duas ou mais serras desafinadas de ±25–38 cents, batendo uma contra a outra (o batimento acelera quando a nota sobe), filtro notch varrendo 200 Hz–2 kHz, glide 100–300 ms, voz mono, distorção só nos médios, low-cut ~90 Hz. O reese é o centro harmônico e emocional de quase todo DnB — ele dá o peso do sub E o rosnado do médio. Fora de ±25–38 cents vira desafinação de verdade, não caráter.
- Break: cortado em hits e rearranjado; snare nos tempos 2 e 4; ghost snares na metade da velocidade; high-pass ~200 Hz quando há kick programado por baixo. Camada de kick e snare próprios por baixo do break para dar peso.
- Snare: seca, presente, brilhante — muitas vezes 2–3 camadas. É o som que ancora o break; no DnB ela define o ritmo. Corpo 150–250 Hz + ruído 2–5 kHz.
- Kick: curto e socado, com pouco sub (o baixo é dono do grave). Click 2–4 kHz, corpo 40–120 Hz, cauda curta — a 174 BPM uma semicolcheia dura ~86 ms, então cauda longa de kick borra o próximo hit.
- Hats: fechado em semicolcheias (6–12 kHz), aberto no contratempo; ride 3–8 kHz marca o pulso. No halftime entram hats estilo trap/808.
- 303 no DnB: RARA. Quando entra, é linha curta e agressiva, grave (nunca fina e aguda — regra do dono para as demos), cutoff contido. Não é protagonista como no acid; é acento.
- Riffs nos slots duplos: bassline synth curta (máx. 4 s, conforme `build_dnb_mods.py`), stab de synth ou som industrial seco — sempre com low-cut ~90 Hz e na tonalidade do sub. O riff é o gancho do jump-up e o tempero do rollers; nos outros subestilos ele é discreto ou ausente.
- Pads e chords: liquid e atmospheric vivem deles (sétimas e nonas, vozes próximas, raiz grave). Neuro/techstep/darkstep usam pads sem terça (quintas nuas) ou com segundos e semitons (Fm(addb9)), registro médio-agudo, longos — harmonia reduzida, não acordes cheios.
- Industrial: acento, não base. Um ou dois por mod; em excesso cansa e esconde a bateria.

## Harmonia do DnB: escalas, tonalidades e progressões

- DnB é esmagadoramente MENOR. As tonalidades de clube põem a raiz do sub entre E1 e A1 (41–55 Hz): E, F, F#, G e A menor. Exemplos abaixo em F para comparar.
- Menor natural (Eólio): 1 2 b3 4 5 b6 b7. Em F: F G Ab Bb C Db Eb. A base de quase tudo — dancefloor, rollers, liquid (progressões i–VI–III–VII e i–v–VI–III).
- Dórico: 1 2 b3 4 5 6 b7. Em F: F G Ab Bb C D Eb. O acorde assinatura é o IV maior (Bb/Bb7) depois do i menor. Liquid soulful, rollers com Rhodes, progressão típica Fm9–Bb13 (i9–IV13), 2 compassos cada. A 6ª maior aparece como nota de passagem para a b7.
- Frígio: 1 b2 b3 4 5 b6 b7. Em F: F Gb Ab Bb C Db Eb. O modo do techstep, neurofunk e darkstep: riffs que oscilam entre F e Gb, stabs bII–i (Gb–Fm), sirenes que sobem meio tom. O b2 é o intervalo mais tenso da música ocidental e é a mordida do frígio.
- Menor harmônica: 1 2 b3 4 5 b6 7. Em F: F G Ab Bb C Db E. O 7º subido pede resolução na tônica; usa para tensão no breakdown e para o acorde V maior (C) que lança o drop.
- Pentatônica menor: 1 b3 4 5 b7. Em F: F Ab Bb C Eb. Sem semitons, quase nada dissona — a escolha segura para riffs rápidos e percussivos. O preço é a previsibilidade.
- Lócrio e trítono: 1 b2 b3 4 b5 b6 b7. O b5 (trítono) é o som mais instável; usa como célula (F–B no baixo ou em stabs para momentos de horror), nunca como tonalidade da track.
- Octatônica (meio-tom/tom): F Gb Ab A B C D Eb. Contém 4 tríades maiores e 4 menores a terça menor de distância — stabs mecânicos de 1 compasso cada (Fm Abm Bm Dm). Neurofunk.
- Regra de ouro da harmonia DnB: quanto mais rico em harmônicos e distorção o baixo, MENOS notas são necessárias. Um baixo neuro distorcido precisa de uma tônica e uma dissonância no agudo (b2 ou b5) — mais que isso vira barulho. No liquid, ao contrário, a harmonia pode andar (3–4 acordes em 8 compassos) porque o baixo é limpo.
- Progressões por subestilo:
  - Liquid: i–VI–III–VII e i–v–VI–III (menor natural); dórico i9–IV13; acordes com 7ª e 9ª, mudanças a cada 1–2 compassos, vozes próximas com raiz grave.
  - Rollers e neuro: um acorde ou nenhum — o riff de baixo carrega a harmonia. Pedal de tônica + células de semitom.
  - Dancefloor e vocal: i–VI–III–VII sob o vocal.
  - Neuro escuro: pedal frígio Fm–Gb/F–Fm–Gb/F (i–bII/1), descida cinematográfica Fm–Db–Bbm–C (i–VI–iv–V, com o C maior da menor harmônica lançando o drop), trítono Fm–B/F (i–bV/1).
- Dissonância intencional vs defeito: b2 e trítono SÃO cor no techstep/neuro/darkstep (uma dissonância por vez, no agudo, sobre pedal de tônica). Riff/lead/pad FORA da tonalidade do kit é defeito em qualquer subestilo — é o erro mais audível do mod e o primeiro que a demo denuncia. Reese fora de ±25–38 cents é desafinação, não caráter.


### Camelot no DnB (13/12/2026)

- Tabela e regras: `reborn-teoria-musical` §10. Específico: liquid/atmospheric andam de acorde — relativo A↔B e ±1 são as transições seguras entre mods; neuro/techstep/darkstep de pedal frígio combinam pela tônica do reese/sub (código+modo, ex. 4A frígio). Reese fora da tônica do kit é defeito mesmo se o código do mod estiver certo no papel: quem vale é a nota medida.

## Arranjo e energia (a demo de 5–7 minutos)

- Frases de 16 e 32 compassos; o drop costuma cair no compasso 33 (depois de 32 compassos de intro/build, ~44 s a 174 BPM). Estrutura do template: intro → build → drop → breakdown → drop2 → outro, com o pico no segundo drop (ver `reborn-psicologia-musical` e `reborn-criacao-mods-songs`).
- Tensão e liberação: o breakdown tira a bateria e deixa pads/acordes (liquid) ou drones (neuro); o drop traz kick + snare + baixo cheio juntos. No halftime, a quebra de ritmo (snare no tempo 3) é a liberação.
- A bateria corre e o baixo anda devagar: o contraste é o motor da track. Se o baixo tentar acompanhar a velocidade da bateria nota por nota, a track vira correria sem peso.
- No liquid, escreve primeiro os acordes e a melodia e confere que soam bem SEM bateria nem baixo — se a harmonia não segura sozinha, nenhum drop salva.

## Checklist de harmonização do mod DnB (para a frente de verificação)

Usa este checklist slot a slot. Um item falho é um sample sinalizado para troca (mesmo slot/tipo, mesma tonalidade do kit, mesmo subestilo, limpo, teto −6 dBFS).

- [ ] Trio kick + snare + sub soa bem sozinho, sem nenhum outro sample. Se o trio não soa bem, nenhum synth salva o mod.
- [ ] Sub na tonalidade do kit, raiz entre E1 e A1 (41–55 Hz), mono, notas longas. Sub fora da tonalidade ou estéreo é defeito.
- [ ] Reese com desafinação entre ±25 e ±38 cents, low-cut ~90 Hz, glide 100–300 ms, mono. Fora dessa faixa é desafinação.
- [ ] Riff/lead/pad na mesma tonalidade do sub e do kick. Riff desafinado é o defeito mais audível do mod.
- [ ] Kick curto (cauda não borra o próximo hit a 174 BPM) e com pouco sub — o baixo é dono do grave.
- [ ] Break picado e rearranjado (não loop reto), high-pass ~200 Hz se há kick programado por baixo, ghost snares na metade da velocidade.
- [ ] Snare seca e presente, nos tempos 2 e 4 (ou no tempo 3, só no halftime).
- [ ] Slots duplos: os dois sons do mesmo botão no mesmo universo (tonalidade + subestilo). Riff desafinado com o tom do mesmo botão é dissonância garantida.
- [ ] Um lead por mod; dois leads desafinados entre si viram dissonância. Um crash por mod; dois crashes brigam.
- [ ] Coerência de subestilo: todos os samples pertencem ao subestilo declarado do mod. Kick de hard techno com snare de jazz, ou sub de liquid com hats de jump-up, deixam o mod sem identidade.
- [ ] 303, se houver, grave e curta — nunca fina e aguda (regra do dono).
- [ ] Teto de −6 dBFS por sample (ganho min(1.0, 16384/pico)); sample clipado na origem vai para troca, não para ajuste de ganho.
- [ ] Nenhum sample estoura no mod (ordem do dono, 09/12 19:39 -03): além do teto −6 dBFS, confere o volume de cada sample contra os mods Rebirth e da comunidade e equaliza para o mesmo nível. Sample que estoura na soma vai para troca ou ganho menor, não fica como está.
- [ ] Sem repetição de samples entre os mods DnB (ordem do dono, 09/12 19:39 -03): cada mod usa seus próprios samples; sample que aparece igual em vários mods vai para troca por um equivalente do mesmo slot/tipo/tonalidade. Os samples novos vêm da pasta DnB do Drive (descompactados pelo dono), não de reaproveitar os mesmos de outro mod.
- [ ] Por subestilo: liquid precisa de acordes/pads afinados e sub que segue a harmonia; neuro/techstep/darkstep precisam de pedal de tônica e NO MÁXIMO uma dissonância por vez; rollers precisam de UMA bassline repetida sem nota errada; jungle/ragga precisam de breaks picados e baixo dub; jump-up precisa do riff saltitante afinado; halftime precisa da snare no tempo 3; drumfunk precisa de breaks editados à mão com velocidade variada; atmospheric precisa de pads longos e nada agressivo; hardstep precisa de poucos elementos, cada um com peso máximo; dancefloor precisa de gancho afinado e fills grandes; deep precisa de espaço (menos samples, não mais).


## Harmonia Camelot (ordem do dono, 13/12/2026)

- Tonalidade Camelot declarada e slots afinados na roda do mod
  (mesmo código, ±1 ou relativa): método em `reborn-teoria-musical` §10.

## Decides

- D-1: a afinação de referência do kit DnB é a do sub e do kick (D-3 de `reborn-samples`). Todo synth e riff do mod afina por eles.
- D-2: BPM das demos DnB varia entre as demos (170–176; jungle clássico 160–170) — nunca um só BPM para todas (spec do dono, `demo-specs-o dono.md`).
- D-3: os 14 subestilos acima são a taxonomia dos 250 mods DnB Black Tie (60 Jungle, 30 Liquid, 30 Neurofunk, 20 Ragga Jungle, 20 Jump Up, 20 Rollers, 15 Dancefloor, 15 Deep, 10 Halftime, 10 Techstep, 5 Darkstep, 5 Drumfunk, 5 Atmospheric, 5 Hardstep). Um mod novo de DnB escolhe UM subestilo desta lista e segue o kit dele.

## O que ficou de fora

- As faixas de frequência e as regras de harmonia do mod estão em `reborn-samples`; as escalas e os modos em geral estão em `reborn-teoria-musical`; a síntese está em `reborn-musica-eletronica`. Esta skill não repete o que está lá — ela diz o que cada subestilo de DnB precisa.
- Referências de artistas e tracks são guias de escuta, não regras: o ouvido do dono é o QC final, e a demo RBS é o teste.
- A contagem dos 250 mods e a distribuição por subestilo vieram do build (`build_dnb_mods.py`, `nomes-dnb.txt`); se um mod novo mudar de subestilo, a contagem muda.

## Ver também / Combina com

- `ia-estilos` — o resumo de 1 linha por estilo (DnB: 170–180 BPM, sub grave longo, reese, break quebrado) e a seção "Baixo arrasador" (sub + reese). Esta skill aprofunda o DnB dela.
- `reborn-samples` — tipos de samples, frequências e regras de harmonia do mod; a base desta skill.
- `reborn-teoria-musical` — escalas, modos, acordes e progressões em geral; esta skill diz quais cada subestilo de DnB usa.
- `reborn-musica-eletronica` — síntese, sound design e mixagem; o reese e o sub em detalhe.
- `reborn-criacao-mods-songs` — guia prático de criar um mod harmonioso e a demo dele; usa esta skill para o kit DnB.
- `reborn-psicologia-musical` — tensão, drops e arco de energia; o arranjo da demo DnB.

- `ia-dnb-artistas-djs` — artistas/DJs/sets por familia; `ia-dnb-kits` — 250 kits individuais; `ia-hard-drums-bass` — estilo novo fundindo DnB com hard techno (tres marchas, um kick dono, climax empilhado).

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

## RAMO C — DnB (artistas, corpus, stems)

Maiores artistas/DJs/produtores por subestilo em `produtores-dnb.md`
(nesta pasta). Corpus songs/Drum & Bass 605 únicos medido; kits
`ia-dnb-kits` 250; stems por máquina em reborn-338-samples Midi/midi/.
Fusão: `ia-hard-drums-bass` sem fundir ramos.

## Amen break como sinal de catálogo (20/12/2026)

Assinatura detectável nos patterns 808/909 (histograma ponderado por
compassos): sd_dens ≥3,2 + bd_dens ≥2,5 + four-floor <0,6 + hats ≥6 =
break fatiado tipo amen (ghost snares densas, kick sincopado). A BPM
≥140 é evidência forte de DnB/jungle; com BPM baixo (<120) a mesma
batida cataloga Rap/Hip-Hop (regra do dono). Amen explícito no
nome/INFO/mod é inequívoco. Pesos e método completos em `ia-estilos`
§ Segunda passada.

## Ramo massivo DnB (21/12/2026)

Ordem 21/12/2026 00:12/00:16: artistas DnB com faixas mais bem
avaliadas como base de remix + artista original da Circuito Fechado,
adicionados a esta skill como arquivos ramificados (sem duplicar
`ia-dnb-artistas-djs`, `ia-dnb-kits`, `producao-dnb-pesado`,
`producao-dnb-two-step`, `producao-halftime-85`):

- `faixas-bem-avaliadas.md` — âncoras avaliadas por subestilo
  (darkstep/neurofunk/techstep/jungle/liquid/halftime +
  dancefloor/jump-up): Let It Roll Top 100 (UKF), Magnetic 27
  rollers, consenso "The Nine" melhor DnB; assinatura traduzível
  (timing drums, drop/estrutura, tensão reese, kits) e QC de remix.
- `corpus-circle-humanmistake.md` — Circuito Fechado =
  bLADErUNNER.rbs, -==-cIRCLE-==-, hUMANmISTAKE (Davey), 166 BPM
  shuffle 108, 909 bd 0/6/10/13 sd 4/12, ghost rim/ride/crash
  denso, 808 toms/cowbell sem kick, trocas 1–4 compassos; receita
  e QC cIRCLE.
- `kits-midi-patterns-dnb.md` — mapa kits (drum-kits index 804/487
  listed, Especiais ramo C, Especial Eb@ss Circuito 909/808 publicado,
  commit 8eb2d7c) × MIDI stems × patterns, fluxo âncora→faixa e QC de
  conexão. Lição medida do remix v2 (anti-padrão + receita + gates):
  `producao-dnb-pesado` § Caso medido Eb@ss Circuito.
