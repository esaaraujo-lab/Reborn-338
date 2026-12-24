---
name: plugin-tb-303
description: "Skill de referência do plugin da Roland (baixo virtual-analógico com sequenciador de passos). Levantada por inspeção interna do binário, do arquivo de interface e do banco de fábrica — escrita com as nossas palavras, sem transcrever o manual nem copiar código do plugin. Fonte completa da…"
---

# plugin-tb-303 — Roland TB-303 Software Bass Line

Skill de referência do plugin da Roland (baixo virtual-analógico com sequenciador de
passos). Levantada por inspeção interna do binário, do arquivo de interface e do banco
de fábrica — escrita com as nossas palavras, sem transcrever o manual nem copiar
código do plugin. Fonte completa da análise:
`~/workspace/research_notes/plugins-roland/tb-303/analise.md`
(arquivos do plugin são privados e ficam só em `~/workspace/tools/roland-vst3/TB-303/`).

## 1. O instrumento em uma frase

Um baixo monofônico de um oscilador com filtro passa-baixas ressonante e envelope,
tocado por um sequenciador de 16 passos com 8 variações por pattern, mais um bloco de
efeitos (saturação + atraso) e um gerador aleatório de patterns com ajuste de escala.

## 2. Arquitetura de memória

- **Pattern**: 16 passos; cada passo guarda nota, velocidade, gate (toca ou não) e
  slide (ligado). 8 variações por pattern. Comprimento ajustável (LAST STEP, 1–16).
- **Patch**: todos os ajustes de som e efeitos. O pattern toca com o patch selecionado.
- **Banco**: 64 patterns + 64 patches. Sem limite de bancos; banco inteiro exportável
  como arquivo. Nomes com até 16 caracteres.
- Não há samples: o som é síntese pura (oscilador + filtro + envelope + efeitos).

## 3. Parâmetros de som

Escala interna 0–255 na maioria; centro 128. Default = patch inicial vazio.

| Parâmetro | Faixa | Default | O que faz |
|---|---|---|---|
| Forma de onda | serra / quadrada | serra | base do timbre |
| Afinação (TUNING) | 0–255 | 128 | altura base do oscilador |
| Corte do filtro | 0–255 | 255 | brilho; totalmente aberto no início |
| Ressonância | 0–255 | 0 | caráter do filtro, pico na frequência de corte |
| Modulação do envelope | 0–255 | 0 | quanto o envelope move o filtro |
| Decaimento do filtro | 0–255 | 0 | tempo de queda do envelope do filtro |
| Accent | 0–255 | 128 | força do acento dos passos marcados |
| Volume | 0–255 | 128 | nível de saída |
| Afinação geral (MASTER TUNE) | 430,0–450,0 Hz, passo 0,1 | 440,0 Hz | referência de afinação |
| VCF TRIM | 0–255 | 128 | desloca a faixa inteira do knob de corte |
| CONDITION | 0–255 | 128 | envelhecimento simulado: desafina levemente as oitavas, altera o filtro e o corte de graves |
| TRANSPOSE | 0–11 | 0 | transpõe o pattern em semitons |
| OCTAVE SHIFT | −2 a +3 | 0 | desloca oitavas na execução |
| Tempo | 40,0–300,0 BPM, passo 0,1 | 128,0 BPM | andamento do sequenciador |

Parâmetros de dobra e modulação (sem knob na tela, via MIDI): alcance da dobra
0–23 (default 11), sensibilidade da dobra no oscilador 0–255 (default 255) e no
filtro (default 0), sensibilidade do mod no oscilador (default 0) e no filtro
(default 128).

## 4. Efeitos

**Saturação (DRIVE)** — tipo 0–5: overdrive, distorção, metal, fuzz, drive, compressor.
Tom 0–255 (default 128), profundidade 0–255 (default 0 = desligado).

**Atraso (DELAY)** — tipo 0–5: atraso simples, atraso com panorama, chorus 1,
chorus 2, flanger, atraso + chorus. Tempo 0–255 (default 128), nível 0–255
(default 0 = desligado).

**TEMPO SYNC (default ligado):** com ele ligado, o tempo do atraso trava no andamento
e o knob escolhe entre 16 valores rítmicos: 1/32, 1/16 com tercina, 1/32 pontuado,
1/16, 1/8 com tercina, 1/16 pontuado, 1/8, 1/4 com tercina, 1/8 pontuado, 1/4,
1/2 com tercina, 1/4 pontuado, 1/2, 1/1 com tercina, 1/2 pontuado, 1/1.
Com ele desligado, o tempo é livre.

Detalhes internos do atraso (sem controle na tela): realimentação 0–255 (default 120),
corte de agudos 0–14 (default 7), nível direto 0–255 (default 255), tempo de
derivação 0–100 (default 50), amortecimento de graves/agudos e suas frequências.

O modelo de dados do plugin ainda carrega blocos de reverb, chorus, flanger, multi-efeito
e memória de acordes herdados de outros instrumentos da mesma família — eles não têm
nenhum controle na tela desta 303 e não se confirmou que produzam som aqui.

## 5. Sequenciador

- **SCALE** (duração de cada passo): 1/8 com tercina, 1/16 com tercina, 1/16, 1/32.
  Default 1/16.
- **SHUFFLE**: 0–255, default 128 (centro = reto). Atrasa os passos pares.
- **PLAY MODE**: para frente, para trás, vai-e-volta, invertido, aleatório. Default
  para frente.
- **Variações 1–8**: botões na tela, seleção múltipla com Shift; o botão da variação
  em execução pisca. Troca também por nota MIDI (ver §7).
- **Edição de passos**: liga/desliga o som de cada passo, marca acento e slide por
  passo, arrasta a linha do baixo para mudar a altura, oitava por passo, gira o
  pattern (ROTATE, ±1 passo), transpõe (±1 semitom), define o último passo.
  Copiar / colar / apagar / trocar variações entre si.
- **Trava de posição com a DAW**: ligado (default), o pattern acompanha play/stop da
  DAW; desligado, o pattern só toca quando disparado (útil para tocar o som pela
  trilha MIDI da DAW).
- **Arrastar para a DAW**: arrasta a variação para a trilha como MIDI (default) ou
  como áudio renderizado.

## 6. RANDOMIZE (gerador de patterns)

Dois botões, com desfazer no botão direito:

- **GENERATE**: cria um pattern novo na variação em edição, conforme 4 taxas
  (0–100): nota 50, gate 75, acento 50, slide 50. Cada taxa tem seu liga/desliga.
- **MODIFY**: mexe só no acento, slide e oitava dos passos que já têm gate ligado —
  o ritmo e a tonalidade do pattern original se mantêm.
- **PITCH**: 0 = só a tônica; 100 = só as notas escolhidas na escala; 1–99 = mistura
  entre as duas.
- **SCALE SETTING**: define a tônica (padrão E1), o limite grave (E1) e o agudo (B2)
  e quais classes de nota entram no sorteio. Padrão de fábrica: classes D, E, F, G
  e B (máscara interna 2228). Dá para copiar as notas do pattern aberto para a
  escala com o botão direito no teclado.

## 7. MIDI

**Controles (CC):** 1 dobra do filtro para baixo, 11 nível geral, 12 modulação do
envelope, 16 accent, 17 profundidade da saturação, 18 tempo do atraso, 19 nível do
atraso, 64 pedal de sustain, 71 ressonância, 74 corte do filtro, 75 decaimento,
104 afinação. Variante para o controlador TB-3: sem 18/19, e o decaimento vai
para o CC 13. Qualquer knob aceita MIDI Learn (botão direito → aprender; um CC
por controle).

**Notas com o teclado interno desligado** (teclas brancas = variações 1–8, teclas
pretas = transporte e aleatório): o manual do plugin indica a faixa a partir do
C2 (variações 36–48; RUN 49, STOP 51, GENERATE 54, MODIFY 56, UNDO 58), mas outra
fonte interna da Roland indica a mesma sequência duas oitavas acima (60–72;
73, 75, 78, 80, 82). **O desenho é certo; a oitava base só se confirma rodando
o plugin** — não assumir nenhuma das duas sem testar.

Com o teclado interno ligado, as notas tocam o motor de som (com acento por
velocidade alta e slide conforme o passo).

## 8. Patches e patterns de fábrica

Banco de fábrica (`1 Preset.bin`): 47 patches nomeados + 17 vazios; 32 patterns
nomeados + 32 vazios.

**Patches (47):** 90's AcidDistSqr, Acid Clean Saw, Comp Square, OverDrive Saw,
Delay Sawz, LongDcy Cho Saw, OD+Dly Square, Acid WideOD Saw, Simple Saw,
Simple Square, Comp Saw, Dist+Dly Saw, Chorus Square, PanDly Saw, Comp Cho Saw,
OD+Dly Saw, Acid Clean Sqr, Acid ClnCho Saw, Acid ClnCho Sqr, LongDcy Cho Sqr,
Delay Squarz, Bossa303, OD+PanDly Saw, OD+PanDly Sqr, MetalAtk Square,
OverDrive Square, Acid Dist Saw, Acid Dist Square, Acid PanDly Saw,
Acid PanDly Sqr, Acid WideOD Sqr, Wanderer, FullDriveCho Sqr, Split303,
90's AcidDistSaw, Mini 303 DistSaw, Mini 303 DistSqr, Drive Saw, Drive Square,
Tailspin 303, Acid Metal Saw, Acid Metal Sqr, Metal+Cho Sqr, Fuzz Saw,
Fuzz Square, Bathroom 303 Sqr, OD+Flangr Saw, Flyby303.

Os nomes contam a receita: "Acid" = ressonância alta com acento; "OD/Dist/Fuzz/
Metal" = tipo de saturação; "Dly/PanDly/Cho/Flangr" = tipo de atraso; "Saw/Sqr" =
forma de onda; "LongDcy" = decaimento longo; "Clean/Simple" = sem efeito.

**Patterns (32):** Preset 001–017, Preset TB-3 A–H, Preset TB-03 A–G.

Os valores exatos de cada patch de fábrica não foram extraídos do arquivo de
banco (o layout interno dos registros não foi decodificado) — só os nomes.

## 9. Para o Reborn — o que aproveitar e o que corrigir

1. **RANDOMIZE com SCALE SETTING é o modelo a copiar**: 4 taxas + tônica + faixa
   grave/aguda + máscara de notas; GENERATE cria, MODIFY preserva ritmo e tom.
   Nosso motor não tem nada disso.
2. **PLAY MODE** (frente/trás/vai-e-volta/invertido/aleatório) e **SCALE**
   (1/8T, 1/16T, 1/16, 1/32) por pattern não existem no nosso sequenciador.
3. **CONDITION, DRIVE (6 tipos) e DELAY com TEMPO SYNC** (16 valores rítmicos)
   são o bloco de "extras" que falta no nosso 303.
4. **Mapa de notas de variação + transporte** (variações, RUN/STOP, GENERATE/
   MODIFY/UNDO por nota) é o comportamento a espelhar no modo teclado desligado —
   resolver a oitava base antes de implementar.
5. **Escalas e defaults divergem do ReBirth**: plugin 0–255 (corte default 255,
   ressonância 0, decaimento 0, acento 128, tempo 128 BPM); nosso motor 0–127
   (corte 20, ressonância 90, decaimento 100, acento 64, tempo 120 BPM).
   Ao importar patches do plugin, converter a escala e não copiar os defaults.
6. Não confundir os CCs do plugin (§7) com o mapa do ReBirth original
   (CCs 23–36 nos nossos 303s) — são dois mapas diferentes.

## Relacionadas

- `manuais-roland` — manuais Roland.
- `ia-tb303-roland` — manual oficial.
- `ia-303-completa` — 303 completa.
- `reborn-timbres` — timbres.
