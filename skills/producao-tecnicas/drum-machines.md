# Drum machines 808/909/707 por ritmo — producao-tecnicas

Arquivo irmão de `producao-tecnicas/SKILL.md` (20/12/2026,
ampliação 9). Programação das três máquinas por ritmo dos ramos
A/B/C + Hard Drum & Bass. Esqueleto×camada e um kick dono:
`producao-drums-808-909`. Tom de toms/kick: `producao-roda-de-notas`
§4. Mix/master: irmãos `mixagem.md`/`masterizacao.md`.
Steps 1–16 = 16 avos de um compasso 4/4 (1,5,9,13 = tempos).

## Caráter das máquinas (escolher antes de programar)

- **808**: kick longo com pitch que cai (é nota de baixo — afinar
  na tônica), snare tonal, hats/cymbal metálicos de osciladores,
  cowbell/clave com altura. Dono natural do sub e do groove
  electro/DnB/break.
- **909**: kick curto com clique (punch 80–120 Hz), snare de
  ruído que corta, hats com ruído. Dono natural do four-floor
  techno/hard e do two-step apertado.
- **707**: samples curtos e secos, percussão precisa; no Reborn é
  também a máquina de samples (riff/stab/sub/loop tonal) — entra
  como camada e como instrumento melódico, afinada pela roda.
- Misturar máquinas é intencional (kit por máquina): um BD dono,
  as outras entram em função declarada (clique, corpo, topo,
  camada), resolvido na mix — nunca dois BD longos juntos.

## Ritmos

### Four-floor (techno/acid/minimal/hard, 125–160)
- BD 909 (ou 808 curto) em 1,5,9,13; open hat no offbeat
  3,7,11,15; closed hat 16 avos ou 8 avos com acento; clap/snare
  em 5,13 conforme o ramo (hard: camada fina ou nada; clássico:
  backbeat claro). Ride 909/707 em 8 avos para pressão hard.
- Variação sem quebrar o pulso: ghost de snare/rim em velocity
  baixa, fill de toms afinados na virada irregular
  (`producao-estrutura-automacao`), metal que para no respiro.

### Schranz (150–160)
- BD constante, quase nunca sai (break curto de poucos compassos);
  parede de topo: hats/ride/percussão 909+707 em 16 avos
  saturados/comprimidos como cama contínua (`mixagem.md` A).
  Fill é mudança de textura, não de esqueleto. Swing ~zero:
  a máquina é o metrônomo.

### Two-step DnB (170–176)
- Kick em 1 e no "e" do 3 (step 11, varia com o groove), snare
  em 5 e 13 (tempos 2 e 4) [solarheavy via busca]. 909 para
  aperto neuro/techstep, 808/707 para peso/liquid; hats 16 avos
  com acento no offbeat, ghost snare 30–40% da velocity entre
  backbeats para rolamento [audioscene via busca].
- Sub/reese cala ou encurta nos steps do kick (ducking por
  pattern, `mixagem.md` C).

### Halftime (~85, ou 170 com snare no 3)
- Snare única no step 9, kick em 1 e síncopes esparsas (7/11/14
  conforme groove); muito ar: hats espaçados, delay aparece.
  808 longo brilha (cauda preenche o vazio, afinada na tônica).

### Break / breakbeat (DnB/jungle/electro)
- Kick sincopado (ex. 1, 7, 11 — galope), snare backbeat +
  ghost em 32 avos antes do snare principal, hats 8 avos
  [audioscene via busca]. No Reborn: montar o break com
  808/707 + camada de loop tonal do 707 em volume baixo;
  não copiar break alheio — assinatura, não cópia.
- Breakdown: tirar kick, deixar hats/atmosfera; voltar com o
  esqueleto inteiro no drop.

### Hard Drum & Bass
- Esqueleto two-step/halftime com BD de caráter hard (909 com
  DIST, ou 808 distorcido curto) e topo schranz em camada fina;
  ou four-floor hard com snare two-step por cima em seção de
  fusão. Um esqueleto por seção, declarado no mapa. Estimativa
  declarada (sem fonte dedicada); base `ia-hard-drums-bass`.

## Swing, shuffle, ghost, fills

- **Swing** atrasa os 16 avos ímpares (offbeats): 50% = reto,
  55–60% empurrão sutil house/techno, 65–70% funky; em TR
  clássicas é global no pattern [audioscene via busca]. No
  Reborn: se o swing for global, aplicar ao pattern inteiro e
  compensar no desenho (kick reto por construção); declarar o
  valor usado — não assumir swing não medido no motor
  (`reborn-teoria-musical`, fora de escopo declarado).
- **Shuffle** é swing de 8 avos rumo a tercina (~66%): groove
  de dubstep/halftime e hardgroove.
- **Ghost**: snare/rim/hat em velocity 30–40% entre acentos;
  flam = dois hits a poucos ms (hat + open hat deslocado).
  Ghost é o que separa groove de grade.
- **Fills**: toms LT/MT/HT em graus da escala descendente
  (tônica–quinta–b3), snare roll com decay encurtando, ou corte
  seco de 1 tempo. Fill sem repetir idêntico duas vezes seguidas
  (`producao-estrutura-automacao`); fill que muda o esqueleto é
  troca de pattern e entra no mapa de compassos.
- **Velocity/acento** como desenho: hats com variação, acento no
  offbeat empurra; grade toda em velocity máxima = mecânica
  (regra de ouro, `ia-producao-musical` §6).

## Por máquina × função (resumo rápido)

| Função | 808 | 909 | 707 |
|---|---|---|---|
| BD dono sub | longo afinado | curto com clique | sample escolhido |
| Snare/clap | tonal, ghost | corte, backbeat | seco, camada |
| Hats/ride | metálico, groove | pressão four-floor | preciso, topo fino |
| Toms | graus graves | graus com ataque | fill seco |
| Camada tonal | cowbell/clave | — | riff/stab/sub/loop |

## QC drum machines
- [ ] Um BD dono, função das outras máquinas declarada?
- [ ] Esqueleto do ritmo certo (four-floor/two-step/halftime/
      break/schranz) e seção de fusão mapeada?
- [ ] Kick/toms afinados na roda, cauda cabendo no beat?
- [ ] Swing/shuffle declarado e medido, ghost/fill desenhados?
- [ ] Fill sem repetir, troca de esqueleto no mapa irregular?

## Fontes
- Via busca (snippet; audioscene retornou 403 na fila):
  audioscene.org (swing/ghost/breakbeat), attackmagazine.com
  (Spastik 707/808/909), solarheavystudios.com (two-step),
  meadowtools.com (grade 16 steps). Conferir na página antes de
  virar regra dura.
- Base interna: `producao-drums-808-909`, `producao-dnb-two-step`,
  `producao-halftime-85`, `producao-schranz`, `ia-dnb-kits`,
  `ia-hard-kits`.

## Bibliotecas conectadas (kits × MIDI stems × patterns)
1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (802 kits, especiais por ramo `listed:true`), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*`. Árvore: `producao-techno-arvore` (A `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`); teoria `producao-roda-de-notas`, técnicas `producao-tecnicas` (+ irmãos).
