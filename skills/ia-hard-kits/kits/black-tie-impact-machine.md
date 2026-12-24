# Kit Hard — Black Tie - Impact Machine

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **industrial** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** industrial · **BPM de trabalho:** 145-155 · **Peso:** 5/5 · **Camelot do kit:** 1A
- **Arquivo/mod:** `Black Tie - Impact Machine.rbm` · **Slots:** 45 · **Tamanho total:** 2.60 MB
- **Metricas por maquina:** 808: peak -2.25 dB, RMS -16.82 dB, crest 13.94, centroide 2545 Hz, sub60 0.0897; 909: peak -1.38 dB, RMS -15.4 dB, crest 14.03, centroide 1263 Hz, sub60 0.1332
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
metal como musica, kick duro, baixo minimo, dissonancia nos metais. Referencia: industrial (Regis/Surgeon como referencia de timbre) (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 1A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 33 KB | ~0.39 s |
| 808 | CB | 102 KB | ~1.19 s |
| 808 | CH | 9 KB | ~0.10 s |
| 808 | CL | 67 KB | ~0.77 s |
| 808 | CP | 97 KB | ~1.13 s |
| 808 | CY | 107 KB | ~1.24 s |
| 808 | HC | 33 KB | ~0.38 s |
| 808 | HT | 69 KB | ~0.80 s |
| 808 | LC | 25 KB | ~0.29 s |
| 808 | LT | 142 KB | ~1.65 s |
| 808 | MA | 25 KB | ~0.29 s |
| 808 | MC | 26 KB | ~0.30 s |
| 808 | MT | 19 KB | ~0.22 s |
| 808 | N1 | 82 KB | ~0.95 s |
| 808 | N2 | 8 KB | ~0.10 s |
| 808 | N3 | 89 KB | ~1.03 s |
| 808 | N4 | 35 KB | ~0.40 s |
| 808 | OH | 48 KB | ~0.56 s |
| 808 | RS | 154 KB | ~1.79 s |
| 808 | SD1 | 74 KB | ~0.86 s |
| 808 | SD2 | 25 KB | ~0.29 s |
| 808 | SD3 | 138 KB | ~1.60 s |
| 808 | SD4 | 22 KB | ~0.25 s |
| 808 | SD5 | 18 KB | ~0.20 s |
| 909 | BD1 | 39 KB | ~0.45 s |
| 909 | BD2 | 32 KB | ~0.38 s |
| 909 | BD3 | 35 KB | ~0.40 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 138 KB | ~1.60 s |
| 909 | CHH | 19 KB | ~0.23 s |
| 909 | HC | 34 KB | ~0.39 s |
| 909 | HT | 46 KB | ~0.53 s |
| 909 | LT | 147 KB | ~1.71 s |
| 909 | MT | 18 KB | ~0.21 s |
| 909 | OHH | 60 KB | ~0.69 s |
| 909 | RCY | 162 KB | ~1.88 s |
| 909 | RS | 69 KB | ~0.80 s |
| 909 | SD1 | 25 KB | ~0.29 s |
| 909 | SD2 | 19 KB | ~0.22 s |
| 909 | SD3 | 34 KB | ~0.39 s |
| 909 | SD4 | 22 KB | ~0.26 s |
| 909 | SD5 | 108 KB | ~1.25 s |
| 909 | SDN1 | 22 KB | ~0.26 s |
| 909 | SDN2 | 22 KB | ~0.26 s |
| 909 | SDN3 | 138 KB | ~1.60 s |

Lane longa (>1 s) = textura/loop: esparsa, high-pass se houver kick dono. Lane curta = hit: pode repetir em 16os.

## Como usar no Reborn
1. Faixa KIT da 808/909; kits diferentes por maquina sao de proposito — nunca trocar kit para resolver briga, resolve na mix/master por voz.
2. Um kick dono por secao; 303-2 pedal grave na tonica, 303-1 resposta acid esparsa.
3. FX dedicado por maquina, nunca FX geral no Master; distorcao em dose baixa; PCF em drums suave/leve.
4. Regra de ouro: nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas; frases 3/5/7/11/13 dessincronizadas, knobs 303 assimetricos a cada 1-3 compassos, QC medindo trocas.

## Fusao Hard Drums & Bass
Par DnB natural: **neurofunk/darkstep**. Kit hard como lado hard (909 kick dono/metal) + kit DnB do mesmo Camelot (1A) como lado DnB (808 break/sub/vocal), ou inverso declarado; 707 so FX/blips/vocais de cola. Marchas 155-160 (hard) / ponte halftime / 170-176 (DnB) sem trocar o centro tonal; climax unico empilhando as duas com break em high-pass. Mods prontos dessa fusao: familia `Hard Drum & Bass - ...` (manifesto em `hard-drum-bass/manifesto-mods.json`).

## Irmaos do mesmo subestilo
- Black Tie - Atomic Synth
- Black Tie - Bass Volcano
- Black Tie - Blood Fire
- Black Tie - Chaos Module

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
