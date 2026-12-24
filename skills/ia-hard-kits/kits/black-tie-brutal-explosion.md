# Kit Hard — Black Tie - Brutal Explosion

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **schranz** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** schranz · **BPM de trabalho:** 155-165 · **Peso:** 5/5 · **Camelot do kit:** 8A
- **Arquivo/mod:** `Black Tie - Brutal Explosion.rbm` · **Slots:** 45 · **Tamanho total:** 2.51 MB
- **Metricas por maquina:** 808: peak -1.63 dB, RMS -17.32 dB, crest 15.29, centroide 2492 Hz, sub60 0.0455; 909: peak -1.6 dB, RMS -15.93 dB, crest 13.22, centroide 1561 Hz, sub60 0.1773
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
kick em loop saturado e a faixa, sem melodia, textura de maquina. Referencia: schranz (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 8A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 32 KB | ~0.38 s |
| 808 | CB | 83 KB | ~0.96 s |
| 808 | CH | 8 KB | ~0.10 s |
| 808 | CL | 67 KB | ~0.78 s |
| 808 | CP | 138 KB | ~1.60 s |
| 808 | CY | 113 KB | ~1.32 s |
| 808 | HC | 69 KB | ~0.80 s |
| 808 | HT | 89 KB | ~1.03 s |
| 808 | LC | 138 KB | ~1.60 s |
| 808 | LT | 159 KB | ~1.85 s |
| 808 | MA | 116 KB | ~1.35 s |
| 808 | MC | 69 KB | ~0.80 s |
| 808 | MT | 91 KB | ~1.06 s |
| 808 | N1 | 9 KB | ~0.10 s |
| 808 | N2 | 45 KB | ~0.52 s |
| 808 | N3 | 31 KB | ~0.36 s |
| 808 | N4 | 69 KB | ~0.80 s |
| 808 | OH | 54 KB | ~0.62 s |
| 808 | RS | 98 KB | ~1.13 s |
| 808 | SD1 | 19 KB | ~0.22 s |
| 808 | SD2 | 19 KB | ~0.22 s |
| 808 | SD3 | 16 KB | ~0.18 s |
| 808 | SD4 | 43 KB | ~0.50 s |
| 808 | SD5 | 35 KB | ~0.40 s |
| 909 | BD1 | 33 KB | ~0.39 s |
| 909 | BD2 | 33 KB | ~0.39 s |
| 909 | BD3 | 49 KB | ~0.57 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 167 KB | ~1.94 s |
| 909 | CHH | 12 KB | ~0.14 s |
| 909 | HC | 38 KB | ~0.44 s |
| 909 | HT | 21 KB | ~0.24 s |
| 909 | LT | 33 KB | ~0.38 s |
| 909 | MT | 32 KB | ~0.37 s |
| 909 | OHH | 73 KB | ~0.85 s |
| 909 | RCY | 138 KB | ~1.60 s |
| 909 | RS | 25 KB | ~0.29 s |
| 909 | SD1 | 44 KB | ~0.52 s |
| 909 | SD2 | 19 KB | ~0.22 s |
| 909 | SD3 | 40 KB | ~0.46 s |
| 909 | SD4 | 65 KB | ~0.75 s |
| 909 | SD5 | 24 KB | ~0.27 s |
| 909 | SDN1 | 25 KB | ~0.29 s |
| 909 | SDN2 | 19 KB | ~0.22 s |
| 909 | SDN3 | 34 KB | ~0.39 s |

Lane longa (>1 s) = textura/loop: esparsa, high-pass se houver kick dono. Lane curta = hit: pode repetir em 16os.

## Como usar no Reborn
1. Faixa KIT da 808/909; kits diferentes por maquina sao de proposito — nunca trocar kit para resolver briga, resolve na mix/master por voz.
2. Um kick dono por secao; 303-2 pedal grave na tonica, 303-1 resposta acid esparsa.
3. FX dedicado por maquina, nunca FX geral no Master; distorcao em dose baixa; PCF em drums suave/leve.
4. Regra de ouro: nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas; frases 3/5/7/11/13 dessincronizadas, knobs 303 assimetricos a cada 1-3 compassos, QC medindo trocas.

## Fusao Hard Drums & Bass
Par DnB natural: **ragga jungle/hardstep**. Kit hard como lado hard (909 kick dono/metal) + kit DnB do mesmo Camelot (8A) como lado DnB (808 break/sub/vocal), ou inverso declarado; 707 so FX/blips/vocais de cola. Marchas 155-160 (hard) / ponte halftime / 170-176 (DnB) sem trocar o centro tonal; climax unico empilhando as duas com break em high-pass. Mods prontos dessa fusao: familia `Hard Drum & Bass - ...` (manifesto em `hard-drum-bass/manifesto-mods.json`).

## Irmaos do mesmo subestilo
- Black Tie - Brutal Circuit
- Black Tie - Brutal Power
- Black Tie - Savage Chain
- Black Tie - Savage Energy

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
