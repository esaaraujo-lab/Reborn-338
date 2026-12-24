---
name: reborn-masterizacao-voz-kits-mods
description: "Masterização por voz dos kits 808/909 e dos mods: comparar som do kit (sample do pack + treatment) com o som do mod cru, medir por papel (BD/SD/CP/hats/toms), aplicar gain/HPF/drive por voz sem trocar kit nem apagar lane, e transformar mods antigos em peças masterizadas (kit tratado, .rbm original intacto). Usar antes de masterizar kit/mod antigo, mexer no índice drum-kits ou assar treatment em sample."
---

# Masterização por voz — kits 808/909 e mods

Ramo de `reborn-masterizacao` (três camadas; detalhe de strip em
`vozes/808-909.md`), ligado a `reborn-kits-808-909` (kit = metade do mod
por máquina, RKIT/GLOB), `reborn-samples` (mapa de 46 slots, teto −6 dBFS
na criação) e `reborn-correcao-masterizacao-rbs` (faixa inteira: kits
diferentes são de propósito, resolver na mix/voz, nunca trocar kit).

## 1. Onde o som mora

- **Mod (.rbm)**: samples crus, originais intactos — nunca reescrever mod
  antigo no lugar; peça masterizada é derivada (kit), não substituição.
- **Kit de samples** (`reborn-338-samples/drum-kits/`): índice v2 com
  `treatment: [gain_db, hpf_hz, drive]` por slot + sample AIFF cru no
  `pack/<sha256>.aif`. O treatment é **parâmetro**, não está assado no
  sample do pack (medido 20/12/2026: pico cru do CH mediana −1,5 dB com
  gain mediano −4,5 dB — se estivesse assado, o pico já seria ≈ −6).
  Quem toca aplica o treatment; assar de novo por cima = tratamento dobrado.
- 303 fica fora (não é sample). 707 tem biblioteca própria
  (`reborn-707-kits-biblioteca`), afinada por lane.

## 2. Algoritmo por voz (o do índice, medido por slot)

Medir peak/RMS/crest/centroide/sub-60/DC de cada slot presente
(peak > −60 dB) e derivar:

- **gain_db** = alvo de peak do papel − peak medido, clamp [−12, +12].
  Alvos: BD −1, SD/CP −2, toms −3, hats/cymbals −6, resto −3 dB.
  Crest < 8 dB reduz o ganho em `(8 − crest) × 0,5` (sample denso/clipado
  não é empurrado).
- **hpf_hz**: BD 25, SD/CP 80, toms 60, hats/cymbals 250; resto pelo
  espectro (sub60 > 0,15 → 40; centroide < 500 → 60; < 2000 → 100; senão
  180). |DC| > 0,01 eleva o mínimo a 60 (exceto BD). Clamp [20, 400].
- **drive** 0..0,5: crest ≥ 14 → `min(0,5, (crest−14) × 0,03)`; clipado
  (peak ≥ −0,1 e crest ≤ 6) → 0,15; senão 0. Soft-clip, teto −0,3 dBFS.

## 3. O que a medição mostrou (20/12/2026, índice v2, 764 kits)

- **Mods antigos (317 kits)**: quentes e desbalanceados — peak mediano
  por máquina −2,3/−2,2 dB, hats/cymbals altos demais (gain mediano CH
  −4,5, CY −5,8, OH −4,1 dB), BD já no alvo (gain +0,1). O tratamento
  deles é sobretudo **domas**: baixar metal, HPF 250 nos hats, drive leve
  onde o crest é alto.
- **Mods novos Black Tie/DnB (447 kits)**: já nascem com headroom
  (peak −6,5 dB, teto de criação) — gain mediano BD +4,7, SD +4,5,
  CP +4,0 dB só devolve o nível ao alvo do papel. Não é defeito: é a
  margem que permite o kit tocar alto sem clipar.
- **A/B cru → tratado** (amostra 60 kits): CH antigo −0,2 → −6,0 dB
  (alvo exato), BD novo −6,0 → −1,1 dB (alvo −1), sub-60 do SD/CP
  zerado pelo HPF, centroide sobe levemente (lama fora). Crest cai
  1–3 dB com drive — dose, não esmagamento.
- Relatório completo e script: `~/workspace/mods-kits-masterizacao/`
  (`analisar_e_masterizar.py`, `relatorio.md`).

## 4. Transformar mod antigo em peça masterizada

1. Extrair os slots 808/909 do mod (sample cru, como no pack).
2. Medir por slot e derivar o treatment (§2) — ou reusar o do índice
   quando o kit já existe lá (não recalcular divergente).
3. Assar **uma vez**: gain → HPF → drive soft-clip → teto −0,3 dBFS,
   AIFF puro (nunca AIFC), um arquivo por slot/máquina + manifesto com
   peak antes/depois por voz.
4. Original `.rbm` intacto; a peça masterizada vive como kit. Se um dia
   entrar no pack publicado, o slot passa a `treatment: [0, 0, 0]` —
   nunca treatment assado **e** parâmetro ativo juntos.
5. QC: medir antes/depois por papel contra os alvos (§2), conferir que
   nenhuma lane sumiu e nenhum kit foi trocado; ouvido no app é o QC
   final (render de prova pode não reproduzir a cadeia real).

Piloto 20/12/2026: 12 mods antigos, 536 samples. **Aplicado a todos
20/12/2026 (ordem expressa)**: 764 kits 808/909 (317 antigos + 447
novos), 30.419 slots, 10.833 samples únicos assados e publicados no
pack (9 lotes + índice, commit final `78e2f15`), `treatment [0,0,0]`
em todo slot, crus removidos do pack, índice ao vivo conferido
(raw + jsDelivr). DSP idêntico ao `treat_audio` do app (DC fora, HPF
1 polo alpha=rc/(rc+dt), gain, tanh k=1+3·drive/tanh(k), teto
−0,3 dBFS) e só bytes do SSND mudam — COMM/INST/MARK (loop) e bytes
após o FORM intactos; script `mods-kits-masterizacao/assar_todos.py`
(shards + `--merge`). Peak mediano −5,03 → −1,71 dB, máximo −0,3.
707 fora: já masterizada/afinada por lane na criação (BD −3, hats
−9..−10,5 dB medianos medidos) — retratar destruiria o headroom dela.
Cuidado provado: escrita concorrente do mesmo hash entre shards gerou
19 arquivos zerados — QC de tamanho/sha de TODOS os refs antes de
publicar, reparo a partir do cru.

**Mods existentes masterizados no lugar 20/12/2026 (ordem expressa)**:
845 mods do `rb-mods` — 836 alterados, 9 só-painel sem sample intactos;
30.374 slots com o sample assado do pack + 4.464 slots fora do índice
derivados pelo algoritmo §2 e assados no SSND (25 silenciosos intactos),
mesmo nome/arquivo/tamanho, Startup/painel/303/mod.toml intactos, cada
`.rbm` verificado por unpack+hash. Script
`~/workspace/mods-masterizados/masterizar_mods.py` (manifesto.json +
manifesto2.json). Lições: mods 1.x têm COMM de 12 bytes (taxa 80-bit
truncada `400eac44`=44100) — parse precisa aceitar; nome de slot varia
de caixa (`.AIF`, minúsculo) — casar case-insensitive; mod novo que já
nasce assado (Hard Drum & Bass) NÃO entra em retratamento. Ressalva:
índice embutido offline dos apps (`assets/drum-kits-index.tsv`, gerado
15/12) ainda tem treatments antigos — com o índice v2 online
(`treatment [0,0,0]`) não dobra, mas o fallback embutido precisa ser
zerado nos dois repos para o mod assado não receber treatment de novo
offline.

## 5. Regras que não quebram

- Kits diferentes numa faixa são de propósito: baixar/medir e resolver
  por voz, nunca trocar kit nem apagar lane para resolver briga.
- FX/masterização por máquina e por voz; nada de FX no Master geral
  para corrigir um tambor.
- Só mods próprios/livres viram kit publicado; sample de fábrica
  (Ableton/Kontakt/BFD/Reason/Roland) nunca vai para repo/índice.
- Nome do kit = INFO name do mod; nome curto de música pode não casar
  (caso Storm Sound) — alias no índice ou busca tolerante a prefixo.
