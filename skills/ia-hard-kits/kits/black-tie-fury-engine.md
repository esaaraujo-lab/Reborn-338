# Kit Hard — Black Tie - Fury Engine

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **industrial** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** industrial · **BPM de trabalho:** 145-155 · **Peso:** 5/5 · **Camelot do kit:** 3A
- **Arquivo/mod:** `Black Tie - Fury Engine.rbm` · **Slots:** 45 · **Tamanho total:** 2.44 MB
- **Metricas por maquina:** 808: peak -1.97 dB, RMS -16.25 dB, crest 14.42, centroide 2029 Hz, sub60 0.0711; 909: peak -1.49 dB, RMS -16.54 dB, crest 14.79, centroide 1470 Hz, sub60 0.1053
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
metal como musica, kick duro, baixo minimo, dissonancia nos metais. Referencia: industrial (Regis/Surgeon como referencia de timbre) (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 3A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 32 KB | ~0.38 s |
| 808 | CB | 9 KB | ~0.10 s |
| 808 | CH | 11 KB | ~0.13 s |
| 808 | CL | 98 KB | ~1.13 s |
| 808 | CP | 57 KB | ~0.67 s |
| 808 | CY | 187 KB | ~2.17 s |
| 808 | HC | 35 KB | ~0.41 s |
| 808 | HT | 48 KB | ~0.56 s |
| 808 | LC | 25 KB | ~0.29 s |
| 808 | LT | 36 KB | ~0.42 s |
| 808 | MA | 69 KB | ~0.80 s |
| 808 | MC | 33 KB | ~0.39 s |
| 808 | MT | 35 KB | ~0.40 s |
| 808 | N1 | 33 KB | ~0.39 s |
| 808 | N2 | 34 KB | ~0.39 s |
| 808 | N3 | 27 KB | ~0.31 s |
| 808 | N4 | 54 KB | ~0.62 s |
| 808 | OH | 76 KB | ~0.88 s |
| 808 | RS | 98 KB | ~1.13 s |
| 808 | SD1 | 23 KB | ~0.27 s |
| 808 | SD2 | 40 KB | ~0.47 s |
| 808 | SD3 | 20 KB | ~0.23 s |
| 808 | SD4 | 69 KB | ~0.80 s |
| 808 | SD5 | 92 KB | ~1.07 s |
| 909 | BD1 | 33 KB | ~0.39 s |
| 909 | BD2 | 29 KB | ~0.34 s |
| 909 | BD3 | 35 KB | ~0.40 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 276 KB | ~3.20 s |
| 909 | CHH | 11 KB | ~0.12 s |
| 909 | HC | 25 KB | ~0.29 s |
| 909 | HT | 182 KB | ~2.12 s |
| 909 | LT | 25 KB | ~0.29 s |
| 909 | MT | 56 KB | ~0.65 s |
| 909 | OHH | 88 KB | ~1.03 s |
| 909 | RCY | 138 KB | ~1.60 s |
| 909 | RS | 33 KB | ~0.39 s |
| 909 | SD1 | 34 KB | ~0.40 s |
| 909 | SD2 | 19 KB | ~0.22 s |
| 909 | SD3 | 70 KB | ~0.81 s |
| 909 | SD4 | 22 KB | ~0.26 s |
| 909 | SD5 | 34 KB | ~0.39 s |
| 909 | SDN1 | 43 KB | ~0.50 s |
| 909 | SDN2 | 33 KB | ~0.39 s |
| 909 | SDN3 | 39 KB | ~0.45 s |

Lane longa (>1 s) = textura/loop: esparsa, high-pass se houver kick dono. Lane curta = hit: pode repetir em 16os.

## Como usar no Reborn
1. Faixa KIT da 808/909; kits diferentes por maquina sao de proposito — nunca trocar kit para resolver briga, resolve na mix/master por voz.
2. Um kick dono por secao; 303-2 pedal grave na tonica, 303-1 resposta acid esparsa.
3. FX dedicado por maquina, nunca FX geral no Master; distorcao em dose baixa; PCF em drums suave/leve.
4. Regra de ouro: nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas; frases 3/5/7/11/13 dessincronizadas, knobs 303 assimetricos a cada 1-3 compassos, QC medindo trocas.

## Fusao Hard Drums & Bass
Par DnB natural: **neurofunk/darkstep**. Kit hard como lado hard (909 kick dono/metal) + kit DnB do mesmo Camelot (3A) como lado DnB (808 break/sub/vocal), ou inverso declarado; 707 so FX/blips/vocais de cola. Marchas 155-160 (hard) / ponte halftime / 170-176 (DnB) sem trocar o centro tonal; climax unico empilhando as duas com break em high-pass. Mods prontos dessa fusao: familia `Hard Drum & Bass - ...` (manifesto em `hard-drum-bass/manifesto-mods.json`).

## Irmaos do mesmo subestilo
- Black Tie - Atomic Synth
- Black Tie - Bass Volcano
- Black Tie - Blood Fire
- Black Tie - Chaos Module

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
