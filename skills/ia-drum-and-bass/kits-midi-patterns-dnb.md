# DnB massivo — kits × MIDI stems × patterns (mapa de conexão, 21/12/2026)

Como as três bibliotecas se ligam no ramo C (DnB) para produzir a
partir das faixas bem avaliadas (`faixas-bem-avaliadas.md`) e do
corpus cIRCLE (`corpus-circle-humanmistake.md`). Não duplica os
índices: aponta para eles. Regra permanente: kit/mod novo entra pelo
índice online (`listed:true`), sem mexer nos apps nem exigir release;
se algo exigir mexer no app, o desenho do índice está errado.

## 1. Kits (drum-kits index)

- Índice: reborn-338-samples `drum-kits/index.json` — **802 kits**
  (conferido 21/12/2026), pack sample-by-sample sem .rbm, treatment
  [gain/HPF/drive] como parâmetro (não assado — assar de novo dobra
  o tratamento; detalhe em `reborn-masterizacao-voz-kits-mods`).
- Kits DnB por subestilo: `ia-dnb-kits` — 250 kits, um arquivo por
  kit (`kits/<slug>.md`: subestilo, Camelot, slots reais, receita,
  par hard, QC) + `index.json` machine-readable. Distribuição:
  Jungle 60, Liquid 30, Neurofunk 30, Ragga 20, Jump Up 20,
  Rollers 20, Dancefloor 15, Deep 15, Halftime 10, Techstep 10,
  Darkstep 5, Drumfunk 5, Atmospheric 5, Hardstep 5.
- Kits Especiais do ramo C já no índice (`listed:true`):
  - `Especial DnB Two-Step 909` — esqueleto bd 0/10 sd 2/4
    (Terracotta/Eb@ss).
  - `Especial DnB Two-Step 808` — só hats/ghost, bd vazio no pattern.
  - `Especial Halftime 85 808` — halftime 85/60, respiro.
  - `Especial Hard DnB 909` / `Especial Hard DnB 808` — fusão hard
    (`ia-hard-drums-bass`), consenso dos 24 Hard Drum & Bass.
- **Especial Eb@ss Circuito: ainda NÃO existe no índice**
  (conferido 21/12/2026 — nenhum kit com Circuito/Eb@ss entre os
  802). Spec para criar quando ordenado, sem inventar sample:
  donors = mod bLADErUNNER (Circuito Fechado/cIRCLE) + Eb@ss
  two-step; 909 com bd 0/6/10/13 + rim/ride densos, 808 toms/
  cowbell sem kick; branch `C-dnb-circuito`, `listed:true`, uso
  declarado "166 shuffle, ghost metálico, trocas 1–4". Até lá, usar
  Especial DnB Two-Step 909/808 + kit Techstep/Jungle no Camelot.
- Regras de kit que valem sempre: kit diferente por máquina é de
  propósito (não trocar kit nem apagar lane para resolver briga —
  mix/master por voz); FX dedicado por máquina, nunca FX geral no
  Master; PCF em drums suave/leve; sem repetição de sample entre
  mods DnB; teto −6 dBFS por sample; CHH 909 quente conhecido
  (peak mediano −2,6 dB, alvo hats ~−6) — domar nos pais
  (`ia-dnb-kits` revisão 20/12/2026).

## 2. MIDI stems por máquina

- Banco: reborn-338-samples `Midi/midi/` — `bass/`, `blip/`,
  `drums/` + `bass-produtor/`, `blip-produtor/`, `drums-808/`,
  `drums-909/`, `drums-707/`. Índices: `Midi/index.json`,
  `Midi/produtores-midi.json`, `Midi/stems-midi.json`,
  `Midi/patterns.json`; índice master navegável `Midi/README.md`.
- Stems são **originais no estilo** (8 compassos, por máquina:
  303-2 grave, 303-1 stab/blip, drums 808/909/707), nunca
  transcrição de faixa alheia. Família `dnb-pesado`: 174 BPM, pedal
  72%, slide 58%, accent 38% (`producao-dnb-pesado`).
- Uso com as âncoras: escolher stem do produtor/subestilo da âncora
  (ex.: neuro → Noisia/Mefjus/Phace; techstep → Ed Rush & Optical/
  Bad Company; liquid → Calibre/High Contrast) e montar frases
  irregulares 3/5/7/11/13 — stem de 8 compassos é matéria-prima,
  não frase pronta em grade de 8.
- Lacuna registrada: não há família de stems cIRCLE/jungle-166 com
  shuffle no banco; gerar quando ordenado (bd 0/6/10/13, ghost
  rim/ride, 808 toms/cowbell) e catalogar em `stems-midi.json`.

## 3. Patterns e receitas

- Geração: `ia-patterns` (two-step/halftime). Receitas medidas:
  `producao-dnb-two-step` (170–190, esqueleto 909, 808 sem kick,
  pedal 62% mediano), `producao-halftime-85` (snare no 3, ponte
  85↔170), `producao-dnb-pesado` (peso 5), corpus cIRCLE neste ramo
  (166 shuffle 108, trocas 1–4).
- Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`,
  B `producao-techno-vertentes`, C DnB `ia-drum-and-bass` + este
  ramo massivo); fusão sem fundir ramos: `ia-hard-drums-bass`.
- Uso cruzado obrigatório: chassis de um ramo, baixo de outro,
  drums/clímax de outro — faixa inédita e inusitada, assinatura de
  estilo, nunca cópia.

## Fluxo de produção DnB massivo (âncora → faixa)

1. Âncora + subestilo em `faixas-bem-avaliadas.md` (ou cIRCLE).
2. Kit do subestilo no Camelot (`ia-dnb-kits` / Especial do índice)
   antes do pattern no lado escuro.
3. Stems do produtor/subestilo no banco MIDI; frases irregulares
   dessincronizadas, automação assimétrica 1–3 compassos.
4. Receita da máquina: two-step/halftime/pesado/cIRCLE conforme o
   andamento; um kick dono por seção.
5. Masterização por voz + preset Drum and Bass, teto −1,0 dBTP,
   sub mono; FX dedicado por máquina.
6. QC abaixo + QC do subestilo (`SKILL.md`) + regra de ouro
   (`ia-producao-musical` §6). Devolver o aprendizado ao ramo
   (autoalimentação): artista novo, kit que combinou, medida de QC
   entram aqui e na `skill-master-reborn`.

## QC de conexão (kits × MIDI × patterns)

- [ ] Kit existe no índice com `listed:true` e Camelot confere com
      a faixa; nenhum kit inventado fora do índice.
- [ ] Stem é original no estilo, catalogado no índice MIDI; frase
      montada irregular, sem grade de 8.
- [ ] Pattern segue a receita do andamento (two-step/halftime/
      pesado/cIRCLE) e o esqueleto não foi quebrado pelo ghost.
- [ ] Um kick dono; 808 bd vazio no two-step/cIRCLE; sub mono.
- [ ] Gaps de troca por máquina medidos; múltiplos de 8 = zero.
- [ ] Aprendizado devolvido à skill do ramo e à master.

## Ver também

`SKILL.md` · `faixas-bem-avaliadas.md` ·
`corpus-circle-humanmistake.md` · `produtores-dnb.md` ·
`ia-dnb-kits` · `ia-hard-kits` · `producao-dnb-pesado` ·
`producao-dnb-two-step` · `producao-halftime-85` ·
`ia-hard-drums-bass` · `reborn-masterizacao-voz-kits-mods` ·
`skill-master-reborn`.
