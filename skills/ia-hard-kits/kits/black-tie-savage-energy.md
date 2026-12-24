# Kit Hard — Black Tie - Savage Energy

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **schranz** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** schranz · **BPM de trabalho:** 155-165 · **Peso:** 5/5 · **Camelot do kit:** 8A
- **Arquivo/mod:** `Black Tie - Savage Energy.rbm` · **Slots:** 45 · **Tamanho total:** 2.62 MB
- **Metricas por maquina:** 808: peak -1.58 dB, RMS -16.87 dB, crest 13.87, centroide 1868 Hz, sub60 0.0508; 909: peak -1.19 dB, RMS -16.3 dB, crest 14.74, centroide 1277 Hz, sub60 0.0945
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
kick em loop saturado e a faixa, sem melodia, textura de maquina. Referencia: schranz (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 8A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 43 KB | ~0.50 s |
| 808 | CB | 138 KB | ~1.60 s |
| 808 | CH | 17 KB | ~0.19 s |
| 808 | CL | 33 KB | ~0.39 s |
| 808 | CP | 40 KB | ~0.46 s |
| 808 | CY | 155 KB | ~1.80 s |
| 808 | HC | 123 KB | ~1.43 s |
| 808 | HT | 46 KB | ~0.54 s |
| 808 | LC | 98 KB | ~1.13 s |
| 808 | LT | 39 KB | ~0.45 s |
| 808 | MA | 43 KB | ~0.49 s |
| 808 | MC | 105 KB | ~1.22 s |
| 808 | MT | 94 KB | ~1.10 s |
| 808 | N1 | 35 KB | ~0.40 s |
| 808 | N2 | 138 KB | ~1.60 s |
| 808 | N3 | 86 KB | ~0.99 s |
| 808 | N4 | 40 KB | ~0.46 s |
| 808 | OH | 42 KB | ~0.48 s |
| 808 | RS | 23 KB | ~0.26 s |
| 808 | SD1 | 138 KB | ~1.60 s |
| 808 | SD2 | 35 KB | ~0.41 s |
| 808 | SD3 | 23 KB | ~0.27 s |
| 808 | SD4 | 16 KB | ~0.19 s |
| 808 | SD5 | 40 KB | ~0.46 s |
| 909 | BD1 | 38 KB | ~0.44 s |
| 909 | BD2 | 38 KB | ~0.44 s |
| 909 | BD3 | 33 KB | ~0.39 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 94 KB | ~1.09 s |
| 909 | CHH | 19 KB | ~0.23 s |
| 909 | HC | 35 KB | ~0.40 s |
| 909 | HT | 44 KB | ~0.51 s |
| 909 | LT | 58 KB | ~0.67 s |
| 909 | MT | 79 KB | ~0.92 s |
| 909 | OHH | 76 KB | ~0.88 s |
| 909 | RCY | 148 KB | ~1.71 s |
| 909 | RS | 8 KB | ~0.10 s |
| 909 | SD1 | 40 KB | ~0.46 s |
| 909 | SD2 | 41 KB | ~0.48 s |
| 909 | SD3 | 40 KB | ~0.46 s |
| 909 | SD4 | 19 KB | ~0.22 s |
| 909 | SD5 | 40 KB | ~0.46 s |
| 909 | SDN1 | 33 KB | ~0.39 s |
| 909 | SDN2 | 42 KB | ~0.49 s |
| 909 | SDN3 | 138 KB | ~1.60 s |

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
- Black Tie - Brutal Explosion
- Black Tie - Brutal Power
- Black Tie - Savage Chain

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
