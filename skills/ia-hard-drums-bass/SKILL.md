---
name: ia-hard-drums-bass
description: "Hard Drums & Bass: estilo novo fundindo Hard Techno e Drum and Bass no Reborn 338 — chassis de BPM, kick dono unico, kits mesclados 808/909/707, 303 pedal + reese, climax, espectro-alvo, arranjo anti-mecanico e QC medido."
---

# ia-hard-drums-bass — o estilo novo (Hard Techno x Drum and Bass)

Ordem 20/12/2026: estudar hard techno e Drum and Bass, mesclar elementos e kits dos dois e criar estilo totalmente novo e inovador — **Hard Drums & Bass**.

**Opiniao sincera: acho que funciona, e o lugar certo nao e a media dos dois — e a tensao entre os dois.** Hard techno e parede reta (four-on-floor, kick = baixo, 155 BPM PETDuo); DnB e corrida quebrada (two-step/break, sub+reese, 174). Misturar tudo ao mesmo tempo vira lama. O estilo nasce de **alternar os dois chassis na mesma faixa, no mesmo centro tonal, com um kick dono so** — a pista sente a troca de marcha como climax. A Terracotta x 4-Binha (170 BPM, 303s de um aka + drums DnB de outro) ja e o embriao: faltava climax e PCF de drum suave — os dois viram regra aqui.

## O chassi: tres marchas, um centro tonal
- **Marcha HARD (155-160 BPM):** four-on-floor, kick dono com rumble, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% da energia 40-120 Hz, medios 200-1000 vazios ~5,2%, centroide ~362 Hz).
- **Marcha DnB (170-176 BPM):** two-step/break picado, snare 2 e 4, sub+reese andando na metade da velocidade, ghost snares.
- **Marcha PONTE (160-170 jungle/halftime):** jungle 160-170 ou halftime (snare no 3, sente 85) — e onde a troca de marcha acontece sem quebrar a pista. Fracture/Om Unit sao a referencia de ponte; PETDuo e a referencia de energia do lado hard.
- **Um centro tonal so:** mesmo Camelot (ou relativo/+-1) nas tres marchas; kit DnB declara o Camelot em `ia-dnb-kits`, kit hard entra afinado nele. Trocar BPM sem trocar tom = a faixa acelera sem desafinar.
- **Um kick dono so:** na secao hard, kick 909/808 hard manda e o break DnB entra com high-pass ~200 Hz; na secao DnB, kick curto DnB manda e o rumble hard sai. Dois kicks donos brigando = o erro classico ja visto nas faixas.

## Kits mesclados (a inovacao esta aqui)
- **808 = lado DnB** (kit `DnB - Black Tie ...` de `ia-dnb-kits`: break, snare, sub, vocal) + **909 = lado hard** (kit hard techno/schranz: kick dono, metal, clap) — ou o inverso, declarado na faixa. Kits diferentes por maquina sao de proposito; nunca trocar kit para resolver briga, resolve na mix/master por voz.
- **707 = cola e assinatura:** FX/synth/blips hard techno + vocais DnB (chops afinados ao Camelot), nenhum sample de bateria nela — ela costura as marchas.
- **303-2 = pedal hard** (grave, antecipacao 3/7/11/15, slide) · **303-1 = resposta acid/reese** (esparsa, oitava acima, delay dedicado so nela). No DnB a 303 e rara e grave; aqui ela e protagonista do lado hard e acento do lado DnB.
- Pares naturais por subestilo estao em cada arquivo de `ia-dnb-kits/kits/` (ex.: Neurofunk x industrial, Ragga x schranz, Liquid x neo-rave, Halftime x hard quebrado).

## Arranjo: onde mora o climax
Estrutura de referencia (5-7 min, DJ intro/outro quando for versao DJ):
1. **Intro ponte:** pad/vocal DnB + hats hard esparsos, sem kick dono — apresenta o tom.
2. **Marcha DnB:** two-step entra, sub+reese, 303 so acento. Energia sobe pelo break.
3. **Troca de marcha (o truque do estilo):** halftime de 4-7 compassos (snare no 3) -> four-on-floor hard no mesmo tom. A pista sente acelerar sem o BPM precisar saltar de uma vez; se saltar, salta na troca, nao no meio da frase.
4. **Marcha HARD:** kick dono + pedal 303 + metal; break DnB vira camada com high-pass.
5. **Breakdown curto fora da grade:** vocal/pad + chord, retorno imediato (PETDuo) — nunca breakdown longo de festival.
6. **CLIMAX (o que faltava):** as duas marchas empilhadas por 8-16 compassos — four-on-floor hard POR BAIXO do two-step/break DnB com high-pass, reese + pedal 303 juntos afinados, 707 blips/vocal no topo, filtro abrindo. E a unica secao onde tudo toca; antes dela, sempre falta alguma coisa de proposito.
7. **Outro DJ:** strip ate so kick+hats (hard) ou break+sub (DnB), para mixar.

Regra de ouro da producao vale dobrado: **nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas**; frases 3/5/7/11/13 dessincronizadas por maquina, troca de marcha fora da grade, knobs 303 assimetricos a cada 1-3 compassos, QC medindo gaps de troca por maquina (zero multiplos de 8). Producao perfeita sem soar escrita por IA.

## Som: espectro e FX
- Alvo hibrido medido: grave 40-120 Hz dominante (60-70%), medios 200-1000 controlados (vazio PETDuo no hard; no DnB o reese mora ai — cortar lama 200-400 na fonte, nao no master), centroide subindo no climax, master -8,5 a -9,5 LUFS, sem clipping, dinamica nao achatada.
- **FX dedicado por maquina, nunca FX geral no Master.** Distorcao em dose baixa por maquina (dose alta estoura harmonico e deixa feio — licao medida 20/12); comp em todas as maquinas achata — comp so onde precisa.
- **PCF em drums suave e leve** (ressonancia baixa, amount baixo): PCF forte em drum foi o defeito da Terracotta (ressonancia 124 -> 35 resolveu). PCF e tempero de 303/stab, nao de bateria.
- Masterizacao por voz nos kits ja assada no pack; nao retratar.

## Harmonia
- Menor sempre: frigio para neuro/techstep/hard (pedal + b2), menor natural/dorico para liquid/rollers. Reese +-25-38 cents, sub mono raiz E1-A1, 303 pedal na tonica do kit.
- Camelot manda na troca de marcha e no double drop (Live PA: duas instancias, uma em cada marcha, mesmo tom).

## QC do estilo (antes de entregar)
- [ ] Um kick dono por secao; break com high-pass quando o hard manda.
- [ ] Troca de marcha audivel e no mesmo tom; climax empilhado existe e e unico.
- [ ] Espectro/dinamica medidos vs alvo; PCF de drum suave; sem FX no Master geral.
- [ ] Gaps de troca por maquina medidos: zero multiplos de 8; knobs assimetricos.
- [ ] Render de prova pela cadeia real (DW-303 + kits + RFXD + MBUS), nao stems que nao ouvem o rack dedicado.
- [ ] Ouvido final no app/APK.

## Mods Hard Drum & Bass (kits de mod do estilo novo)
Opiniao: sim, criar — e o kit de mod e onde o estilo vira tocavel sem montar par na mao. Desenho (20/12/2026): lote de **24 mods** `Hard Drum & Bass - <nome>`, 12 Camelot (1A-12A) x 2 orientacoes (808 DnB x 909 hard e inverso), pareando kit DnB (`ia-dnb-kits`) com kit hard (`ia-hard-kits`) do **mesmo Camelot**, sem reusar kit pai no lote. Os samples vem do pack ja masterizados por voz (assado, treatment [0,0,0]) — **mod novo ja nasce masterizado** nos kits e no .rbm, sem retratar. Integracao automatica nos apps: entrada no indice `drum-kits/index.json` do repo de samples (cache-pack le sample a sample, sem precisar do .rbm) + .rbm no repo de mods. Publicado em 20/12/2026: os 24 `.rbm` no repo de mods e os 24 kits no indice `drum-kits/index.json` (788 kits) — app/APK/web/plugin/Live PA baixam os samples do pack e tocam sem atualizar o programa; ouvido no aparelho e o QC final.

## Ver tambem
`ia-drum-and-bass` · `ia-dnb-artistas-djs` · `ia-dnb-kits` (250 kits) · `ia-hard-kits` (196 kits) · `ia-hard-techno` · `ia-hard-techno-produtores` · `ia-pet-duo-hardtechno` · `ia-producao-musical` (regra de ouro) · `reborn-masterizacao-voz-kits-mods`.

## Achados medidos (20/12/2026 — Terracotta x Eb@ss + faixa nova Terracota)
Procedimento completo em `ia-producao-musical` §6; aqui só o que o estilo aprendeu:
- **K's Groove DnB = 4/21** (Terracotta 170 + Spatial Reality/Snowfall halftime 85 + Eden's Secret mod DnB); as outras 17 são 100–142 BPM four-on-floor. Referência DnB se declara por critério (BPM ≥160 / halftime two-step / mod DnB), nunca por nome de pasta.
- **Esqueleto que se repete** em Eb@ss/4-Binha/Terracotta: 909 two-step bd steps 0/10 + sd beats 2/4, 808 camada hats/ghost, pedal C com slides ~50%, 303-2 grave segura a harmonia e 303-1 responde oitava acima.
- **Um kick dono provado nas duas faixas:** 808 lado DnB × 909 lado hard; no clímax a 808 vira break sem bd sob o four-on-floor da 909 (Terracota, clímax único 219–232, entradas escalonadas 219/220/221/222) e na seção DnB a 909 só faz metal, sem kick.
- **Clímax escalonado, nunca tudo junto:** respiro 130 → drop 131 (909 hard + break 808) → 132 (303-1 ácido), clímax 131–143 (Terracotta x Eb@ss). RMS sobe build → respiro cai → clímax é a seção mais alta medida nas duas.
- **Length de pattern de drum ≠ 16 = polimetria** contra o compasso (909 antiga length 10); recriar length 16, auditar a máquina que fica e não mexer se estiver provada no tempo.
- QC das duas: zero gaps múltiplos de 8 por máquina, zero trocas coincidentes; render `orb` sem RKIT/MBUS é limite declarado, ouvido no app é o QC final.
