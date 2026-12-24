# Kit Hard — Black Tie - Savage Volcano

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **schranz** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** schranz · **BPM de trabalho:** 155-165 · **Peso:** 5/5 · **Camelot do kit:** 10A
- **Arquivo/mod:** `Black Tie - Savage Volcano.rbm` · **Slots:** 45 · **Tamanho total:** 2.63 MB
- **Metricas por maquina:** 808: peak -1.69 dB, RMS -16.98 dB, crest 14.75, centroide 1567 Hz, sub60 0.0641; 909: peak -1.82 dB, RMS -16.3 dB, crest 14.1, centroide 4453 Hz, sub60 0.1018
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
kick em loop saturado e a faixa, sem melodia, textura de maquina. Referencia: schranz (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 10A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 33 KB | ~0.39 s |
| 808 | CB | 43 KB | ~0.50 s |
| 808 | CH | 8 KB | ~0.10 s |
| 808 | CL | 47 KB | ~0.55 s |
| 808 | CP | 26 KB | ~0.30 s |
| 808 | CY | 131 KB | ~1.52 s |
| 808 | HC | 138 KB | ~1.60 s |
| 808 | HT | 48 KB | ~0.56 s |
| 808 | LC | 69 KB | ~0.80 s |
| 808 | LT | 36 KB | ~0.42 s |
| 808 | MA | 153 KB | ~1.78 s |
| 808 | MC | 28 KB | ~0.32 s |
| 808 | MT | 35 KB | ~0.40 s |
| 808 | N1 | 39 KB | ~0.45 s |
| 808 | N2 | 251 KB | ~2.91 s |
| 808 | N3 | 52 KB | ~0.60 s |
| 808 | N4 | 17 KB | ~0.19 s |
| 808 | OH | 41 KB | ~0.48 s |
| 808 | RS | 25 KB | ~0.29 s |
| 808 | SD1 | 16 KB | ~0.19 s |
| 808 | SD2 | 27 KB | ~0.31 s |
| 808 | SD3 | 26 KB | ~0.30 s |
| 808 | SD4 | 24 KB | ~0.28 s |
| 808 | SD5 | 30 KB | ~0.35 s |
| 909 | BD1 | 55 KB | ~0.64 s |
| 909 | BD2 | 35 KB | ~0.40 s |
| 909 | BD3 | 35 KB | ~0.40 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 35 KB | ~0.41 s |
| 909 | CHH | 8 KB | ~0.10 s |
| 909 | HC | 105 KB | ~1.22 s |
| 909 | HT | 222 KB | ~2.57 s |
| 909 | LT | 138 KB | ~1.60 s |
| 909 | MT | 56 KB | ~0.65 s |
| 909 | OHH | 76 KB | ~0.88 s |
| 909 | RCY | 138 KB | ~1.60 s |
| 909 | RS | 29 KB | ~0.33 s |
| 909 | SD1 | 27 KB | ~0.32 s |
| 909 | SD2 | 29 KB | ~0.33 s |
| 909 | SD3 | 43 KB | ~0.50 s |
| 909 | SD4 | 153 KB | ~1.78 s |
| 909 | SD5 | 19 KB | ~0.23 s |
| 909 | SDN1 | 41 KB | ~0.48 s |
| 909 | SDN2 | 19 KB | ~0.22 s |
| 909 | SDN3 | 54 KB | ~0.62 s |

Lane longa (>1 s) = textura/loop: esparsa, high-pass se houver kick dono. Lane curta = hit: pode repetir em 16os.

## Como usar no Reborn
1. Faixa KIT da 808/909; kits diferentes por maquina sao de proposito — nunca trocar kit para resolver briga, resolve na mix/master por voz.
2. Um kick dono por secao; 303-2 pedal grave na tonica, 303-1 resposta acid esparsa.
3. FX dedicado por maquina, nunca FX geral no Master; distorcao em dose baixa; PCF em drums suave/leve.
4. Regra de ouro: nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas; frases 3/5/7/11/13 dessincronizadas, knobs 303 assimetricos a cada 1-3 compassos, QC medindo trocas.

## Fusao Hard Drums & Bass
Par DnB natural: **ragga jungle/hardstep**. Kit hard como lado hard (909 kick dono/metal) + kit DnB do mesmo Camelot (10A) como lado DnB (808 break/sub/vocal), ou inverso declarado; 707 so FX/blips/vocais de cola. Marchas 155-160 (hard) / ponte halftime / 170-176 (DnB) sem trocar o centro tonal; climax unico empilhando as duas com break em high-pass. Mods prontos dessa fusao: familia `Hard Drum & Bass - ...` (manifesto em `hard-drum-bass/manifesto-mods.json`).

## Irmaos do mesmo subestilo
- Black Tie - Brutal Circuit
- Black Tie - Brutal Explosion
- Black Tie - Brutal Power
- Black Tie - Savage Chain

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
