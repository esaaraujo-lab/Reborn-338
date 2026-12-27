---
name: producao-acid-303
description: "Produção acid centrada na TB-303 no Reborn 338, a partir do corpus de 20/12/2026 (n=583: 526 RB40 + 57 MIDI): linha esparsa, slide/accent, sweep de cutoff como melodia, duas 303 em pergunta/resposta, clímax por filtro. Receita completa e QC. BPM sozinho não define estilo."
---

# Produção Acid 303 — Reborn 338

Ramo da árvore massiva de produção techno (`producao-techno-arvore`), corpus
de 20/12/2026. Acid aqui não é "techno com 303 por cima": é a 303 como
instrumento principal, com espaço ao redor dela e o filtro fazendo o papel
de melodia. Quem define o estilo é a combinação linha esparsa + slide +
sweep + drums de apoio — **BPM sozinho não define estilo**: a mediana do
corpus é 140, a mesma faixa de vários ramos irmãos, e mesmo assim o acid se
reconhece de ouvido em dois compassos.

## 1. O corpus em números (n=583)

Amostra: 583 faixas — 526 em RB40 e 57 em MIDI. Leitura dos dois conjuntos
lado a lado; quando há dois valores, o primeiro é RB40 e o segundo é MIDI.

| Métrica | Valor mediano / distribuição |
|---|---|
| BPM | med 140; histograma 130:121, 140:251 |
| Duração | bars med 173 |
| Notas 303 | med só 162 / 119 |
| Slides 303 | 41–43% das notas |
| Accents 303 | baixos: 16–18% das notas |
| Pedal (nota raiz repetida) | 43% / 53% |
| Cutoff 303 | med 53 / 47 |
| Ressonância 303 | med 64 / 53 |
| 909 four-on-the-floor | 48% das faixas |
| 808 bd vazio | 60% das faixas |
| Automação de knobs (trak) | med 503 / 386 eventos |
| Mods mais usados | Standard 232, Plasmafire 23, Massen 21 |

## 2. O que os números dizem

- **Espaço é acid.** As 303 têm mediana de só 162/119 notas, contra 268/289
  no techno (`ia-techno`). A linha acid respira: poucas notas, muito slide,
  e o vazio entre elas é onde o filtro canta. Encher a linha até virar
  parede de notas sai do acid e entra no techno/hard techno.
- **Slide manda, accent pontua.** Slides em 41–43% das notas são a assinatura
  do gênero; accents ficam baixos, 16–18% — são exclamações, não o texto.
  Accent em toda nota achata a frase e mata o efeito do slide.
- **Pedal como âncora.** 43%/53% das notas na raiz (ver
  `producao-pedal-grave-303`): a linha sai, passeia uma oitava acima, volta
  para casa. Sem pedal, a linha vira melodia solta e perde a hipnose.
- **Cutoff é a melodia.** Automação de knobs com mediana de 503/386 eventos
  é a maior do corpus inteiro. A frase acid não está nas notas — está no
  sweep. Cutoff mediano 53/47 com ressonância 64/53: filtro nem fechado nem
  escancarado, sempre em movimento ao redor do meio.
- **Drums servem, não competem.** 909 four-on-the-floor em só 48% das faixas
  e 808 bd vazio em 60%: o bumbo nem sempre martela os quatro tempos, e a
  808 costuma ficar fora do caminho. Quem empurra a faixa é a 303.
- **Standard domina os mods** (232 de 583), com Plasmafire (23) e Massen
  (21) atrás: acid clássico não precisa de kit exótico; precisa de 303 bem
  tocada sobre drums limpos (ver `producao-drums-808-909`).

## 3. Receita — montar uma faixa acid

1. **Base primeiro, simples.** 909 com four-on-the-floor ou variação leve
   (lembrar: só 48% do corpus usa four-floor direto), hats fechados nos
   contratempos, clap/snare econômico. 808 só se acrescentar peso sem
   disputar o grave da 303 — no corpus, 60% deixam o bd da 808 vazio.
2. **Linha esparsa.** Escrever a 303 com poucas notas por pattern — mirar a
   ordem de grandeza do corpus (mediana 162/119 notas na faixa toda).
   Começar com 5–9 notas por compasso e resistir a preencher os buracos.
3. **Pedal na raiz.** Cerca de metade das notas na nota raiz, o resto em
   saltos de oitava e graus vizinhos. A tensão vem de sair e voltar, não de
   passear pela escala inteira.
4. **Slide em ~4 de cada 10 notas**, ligando principalmente as subidas para
   a oitava. Accent só nos pontos de exclamação: 1–3 por compasso, nunca em
   sequência longa.
5. **Duas 303 em pergunta/resposta.** 303-1 faz a frase curta e grave;
   303-2 responde deslocada (oitava acima, ou entrando meio compasso
   depois), com timbre diferente — uma mais fechada e redonda, outra mais
   aberta e ácida. Nunca as duas tocando a mesma frase ao mesmo tempo.
6. **Sweep como arranjo.** Programar a automação de cutoff/ressonância como
   se fosse a melodia principal: aberturas lentas de vários compassos,
   fechamentos bruscos antes da virada, ressonância subindo junto nos
   clímax. É aqui que mora a mediana de 503/386 eventos de trak — automação
   densa, contínua, assimétrica (ver `producao-estrutura-automacao` e a
   regra de ouro em `ia-producao-musical` §6: nada de mudança religiosa a
   cada 8 compassos nem todas as máquinas juntas).
7. **Delay na 303.** Eco sincronizado (colcheia pontuada funciona bem)
   preenchendo os espaços da linha esparsa — o delay é o parceiro do
   espaço, não um enfeite. Feedback moderado para não embolar os slides.
8. **Clímax por filtro, não por adição.** O pico da faixa é o cutoff
   abrindo com a ressonância alta sobre a mesma linha — não é empilhar mais
   máquinas. Se o clímax precisa de mais elementos para funcionar, a linha
   está fraca.
9. **Duração e arco.** Mediana de 173 compassos: faixa de pista, arco longo.
   Entrada com drums + 303 fechada, abertura gradual, quebra com a linha
   quase sozinha e filtro varrendo, retorno com tudo aberto, saída
   fechando o filtro antes de tirar os drums.

## 4. Erros que tiram a faixa do acid

- Linha cheia de notas (perto dos 268/289 do techno): vira techno com 303.
- Accent em tudo e slide raro: perde o "squelch", vira baixo sequenciado.
- Cutoff parado num valor fixo a faixa inteira: sem sweep não há acid,
  há só uma linha de baixo com ressonância.
- Duas 303 idênticas em uníssono: dobra o volume, mata a conversa.
- Bumbo e baixo disputando o grave: a 808 cheia por baixo da 303 pedal
  embaralha a raiz; o corpus prefere deixar esse espaço livre.
- Clímax por empilhamento (mais hats, mais percussão, mais tudo) em vez de
  abertura de filtro.
- Tratar 140 BPM como definição: schranz, minimal e techno clássico do
  corpus vivem na mesma faixa de BPM (ver `producao-schranz`,
  `producao-minimal-techno`, `producao-techno-classico`); o que separa é
  densidade, slide e automação — não o metrônomo.

## 5. QC — conferir antes de entregar

- [ ] Notas 303 na ordem esparsa do corpus (mediana 162/119), bem abaixo do
      techno (268/289)? Se a linha encheu, cortar notas, não adicionar.
- [ ] Slides entre ~41–43% das notas e accents baixos (16–18%)?
- [ ] Pedal presente (43%/53% na raiz) e audível como âncora?
- [ ] Automação de knobs densa e contínua (referência: med 503/386), com
      cutoff ao redor de 53/47 e ressonância 64/53 em movimento — nunca
      filtro parado por trechos longos?
- [ ] Duas 303 conversando (pergunta/resposta, timbres distintos), sem
      uníssono?
- [ ] 909 de apoio (four-floor é opção, 48% no corpus) e 808 sem disputar o
      grave (bd vazio em 60% do corpus)?
- [ ] Clímax acontece por abertura de filtro sobre a mesma linha?
- [ ] Delay preenchendo o espaço sem embolar os slides?
- [ ] Arco na ordem dos 173 compassos, com mudanças assimétricas por
      máquina (`ia-producao-musical` §6, `producao-estrutura-automacao`)?
- [ ] Teste de ouvido: tirar os drums por 8 compassos — a 303 sozinha, com
      o sweep, segura a faixa? Se não segura, não é acid ainda.

## 6. Referências cruzadas

- `producao-techno-arvore` — mapa da árvore e onde o acid se encaixa.
- `ia-techno` / `ia-hard-techno` — ramos vizinhos; contraste de densidade
  de notas (268/289) e de papel da 303.
- `ia-producao-musical` §6 — regra de ouro: frases irregulares, automação
  assimétrica, nada previsível a cada 8 compassos.
- `ia-patterns` — geração de patterns e música completa no motor.
- `producao-minimal-techno` — o outro extremo de espaço: pattern único.
- `producao-schranz`, `producao-techno-classico`,
  `producao-hardcore-electro` — mesmo BPM, outras densidades: prova de que
  BPM sozinho não define estilo.
- `producao-pedal-grave-303` — técnica do pedal que ancora a linha.
- `producao-drums-808-909` — drums de apoio sem competir com a 303.
- `producao-estrutura-automacao` — arco longo e automação como arranjo.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).


## Autoalimentação — madrugada 21/12/2026
Novos atos acid catalogados (P83–P88 em `ia-hard-techno-produtores`,
stems por máquina no banco): Luke Vibert e Ceephax Acid Crew (303 como
voz/melodia, slide fora da escala), DMX Krew (electro-acid funk),
Cristian Vogel e Neil Landstrumm (techno torto de Brighton, 303
deslocada), Jerome Hill (acid de squat). Na vertente acid a 303-1 é
protagonista densa e a 303-2 ancora o pedal na raiz.

## Autoalimentação — madrugada 26/12/2026
Novos atos acid catalogados (stems por máquina no banco): Chris,
Aaron e Julian Liberator, D.A.V.E. The Drummer, The Geezer, Sterling
Moss, DDR, Rowland The Bastard (143–149, escola londrina de squat).
Receita: 303-1 protagonista densa (slide/accent, cutoff 90/reso 96,
automação por frase irregular, nunca loop mecânico de 16), 303-2
pedal na raiz (cutoff 45/reso 75) ancorando sem competir, 909 kick
duro + clap 5/13 + hats 16avos, 808 ghost, 707 open hat offbeat.
Peso vem da engenharia do kick e da 303 suja, não de camadas extras.
