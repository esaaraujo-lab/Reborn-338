# Kit Hard — Black Tie - Electric Machine

Skill individual do kit (analise do indice drum-kits v2: slots/tamanhos/Camelot/metricas reais; subestilo inferido por nome do kit — ouvido no app e o QC final). Ramo: `ia-hard-kits` -> subestilo **industrial** em `ia-hard-techno` -> produtores em `ia-hard-techno-produtores` -> fusao em `ia-hard-drums-bass`.

- **Subestilo:** industrial · **BPM de trabalho:** 145-155 · **Peso:** 5/5 · **Camelot do kit:** 11A
- **Arquivo/mod:** `Black Tie - Electric Machine.rbm` · **Slots:** 45 · **Tamanho total:** 2.90 MB
- **Metricas por maquina:** 808: peak -1.84 dB, RMS -16.92 dB, crest 14.81, centroide 1782 Hz, sub60 0.0592; 909: peak -1.48 dB, RMS -16.95 dB, crest 15.59, centroide 1847 Hz, sub60 0.1965
- **Masterizacao por voz:** ja assada no sample do pack (treatment [0,0,0]; nao retratar — `reborn-masterizacao-voz-kits-mods`).

## Receita do subestilo neste kit
metal como musica, kick duro, baixo minimo, dissonancia nos metais. Referencia: industrial (Regis/Surgeon como referencia de timbre) (timbre/arranjo, nunca copiar melodia/sample). Kick e o baixo: four-on-floor distorcido + rumble afinado no Camelot 11A, bass 303 antecipando steps 3/7/11/15, hats metalicos, espectro PETDuo (66,6% 40-120 Hz, medios vazios, centroide ~362 Hz na faixa).

## Slots analisados (duracao estimada, 44,1 kHz/16-bit mono)
| Maquina | Lane | Tamanho | Duracao est. |
|---|---|---|---|
| 808 | BD | 40 KB | ~0.47 s |
| 808 | CB | 98 KB | ~1.13 s |
| 808 | CH | 12 KB | ~0.13 s |
| 808 | CL | 35 KB | ~0.40 s |
| 808 | CP | 19 KB | ~0.22 s |
| 808 | CY | 240 KB | ~2.78 s |
| 808 | HC | 27 KB | ~0.31 s |
| 808 | HT | 22 KB | ~0.26 s |
| 808 | LC | 31 KB | ~0.36 s |
| 808 | LT | 268 KB | ~3.11 s |
| 808 | MA | 38 KB | ~0.44 s |
| 808 | MC | 31 KB | ~0.36 s |
| 808 | MT | 84 KB | ~0.98 s |
| 808 | N1 | 35 KB | ~0.40 s |
| 808 | N2 | 16 KB | ~0.19 s |
| 808 | N3 | 69 KB | ~0.80 s |
| 808 | N4 | 98 KB | ~1.13 s |
| 808 | OH | 60 KB | ~0.69 s |
| 808 | RS | 33 KB | ~0.38 s |
| 808 | SD1 | 33 KB | ~0.39 s |
| 808 | SD2 | 162 KB | ~1.88 s |
| 808 | SD3 | 69 KB | ~0.80 s |
| 808 | SD4 | 24 KB | ~0.28 s |
| 808 | SD5 | 34 KB | ~0.40 s |
| 909 | BD1 | 31 KB | ~0.35 s |
| 909 | BD2 | 33 KB | ~0.39 s |
| 909 | BD3 | 35 KB | ~0.40 s |
| 909 | BD4 | 33 KB | ~0.39 s |
| 909 | CCY | 39 KB | ~0.46 s |
| 909 | CHH | 12 KB | ~0.14 s |
| 909 | HC | 155 KB | ~1.80 s |
| 909 | HT | 121 KB | ~1.41 s |
| 909 | LT | 95 KB | ~1.11 s |
| 909 | MT | 31 KB | ~0.36 s |
| 909 | OHH | 42 KB | ~0.49 s |
| 909 | RCY | 267 KB | ~3.10 s |
| 909 | RS | 25 KB | ~0.29 s |
| 909 | SD1 | 40 KB | ~0.46 s |
| 909 | SD2 | 80 KB | ~0.93 s |
| 909 | SD3 | 33 KB | ~0.39 s |
| 909 | SD4 | 35 KB | ~0.40 s |
| 909 | SD5 | 40 KB | ~0.46 s |
| 909 | SDN1 | 69 KB | ~0.80 s |
| 909 | SDN2 | 29 KB | ~0.34 s |
| 909 | SDN3 | 148 KB | ~1.71 s |

Lane longa (>1 s) = textura/loop: esparsa, high-pass se houver kick dono. Lane curta = hit: pode repetir em 16os.

## Como usar no Reborn
1. Faixa KIT da 808/909; kits diferentes por maquina sao de proposito — nunca trocar kit para resolver briga, resolve na mix/master por voz.
2. Um kick dono por secao; 303-2 pedal grave na tonica, 303-1 resposta acid esparsa.
3. FX dedicado por maquina, nunca FX geral no Master; distorcao em dose baixa; PCF em drums suave/leve.
4. Regra de ouro: nada muda religiosamente a cada 8 compassos nem todas as maquinas juntas; frases 3/5/7/11/13 dessincronizadas, knobs 303 assimetricos a cada 1-3 compassos, QC medindo trocas.

## Fusao Hard Drums & Bass
Par DnB natural: **neurofunk/darkstep**. Kit hard como lado hard (909 kick dono/metal) + kit DnB do mesmo Camelot (11A) como lado DnB (808 break/sub/vocal), ou inverso declarado; 707 so FX/blips/vocais de cola. Marchas 155-160 (hard) / ponte halftime / 170-176 (DnB) sem trocar o centro tonal; climax unico empilhando as duas com break em high-pass. Mods prontos dessa fusao: familia `Hard Drum & Bass - ...` (manifesto em `hard-drum-bass/manifesto-mods.json`).

## Irmaos do mesmo subestilo
- Black Tie - Atomic Synth
- Black Tie - Bass Volcano
- Black Tie - Blood Fire
- Black Tie - Chaos Module

## QC antes de entregar faixa com este kit
- [ ] Kick dono unico, rumble afinado, sub mono; espectro/dinamica medidos vs alvo, sem clipping.
- [ ] Trocas de pattern por maquina: zero gaps multiplos de 8; render pela cadeia real, nao stems.
