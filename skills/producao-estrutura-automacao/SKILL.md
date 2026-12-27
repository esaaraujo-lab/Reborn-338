---
name: producao-estrutura-automacao
description: "Estrutura e automação comparadas no Reborn 338 (20/12/2026): mapa de trocas, frases 3/5/7/11/13, automação assimétrica 1–3 compassos, fill sem repetir e QC medido anti-mecânico."
---

# producao-estrutura-automacao — Estrutura e automação

Skill de produção do Reborn 338 a partir de análise medida
comparada (20/12/2026). A regra de ouro é de
`ia-producao-musical` §6; aqui ela vira método: mapa de compassos,
frases irregulares e automação assimétrica. Estilos:
`ia-hard-techno`, `ia-hardtechno-4decks`, `ia-hard-drums-bass`,
`ia-drum-and-bass`; geração: `ia-patterns`. Irmãs:
`producao-drums-808-909`, `producao-hard-150-158`,
`producao-dnb-two-step`, `producao-halftime-85`,
`producao-four-floor-melodico`, `producao-pedal-grave-303`.

## Três modelos medidos de estrutura

### KS — fill constante, troca a cada 1–2 compassos
- Pattern de drum troca a cada 1–2 compassos: a bateria nunca
  assenta, o fill é o estado normal.
- Seleções (sel) de pattern: 909 com mediana 67; 303s com sel
  ~90–125. Muitos patterns curtos, não poucos patterns longos.
- Automação de knobs na track (trak): centenas a milhares de
  eventos — ex. Dolphin com 6864 eventos, Magneto com 1849.
- Receita: densidade de troca alta pede patterns simples; quem
  carrega a complexidade é a frequência da troca + automação.

### Eb@ss — pattern único, automação é a estrutura
- sel da 303-2 = 1: um único pattern a faixa inteira.
- A estrutura vem da automação (knobs/PCF), não da troca de notas.
- Receita: pattern único só funciona se a automação tiver arco
  desenhado (tensão/respiro/drop); sem arco, vira loop morto.

### Black Tie — sel esparso, trak contida
- sel esparso: mediana 22–31 seleções por máquina.
- trak ~55–60 eventos: automação pontual, em eventos escolhidos,
  não varredura contínua.
- Receita: poucas trocas, cada uma em frase irregular e audível;
  entre trocas, quem se move é o knob, pouco e no lugar certo.
- Contexto hard: `producao-hard-150-158`.

### Terracotta (nova) — clímax escalonado
- Clímax nos compassos 219–232 com entradas escalonadas por
  máquina, uma de cada vez.
- Gaps de troca sem múltiplo de 8: a irregularidade é medida,
  não impressão.
- Receita: clímax se constrói por entrada escalonada, não por
  todas as máquinas ligando juntas no mesmo compasso.

## Receitas reutilizáveis

### 1. Mapa de compassos de troca (antes de escrever pattern)
- Tabela por máquina: compasso de cada troca de pattern/sel.
- Preencher o mapa inteiro antes de compor; pattern sem lugar no
  mapa não entra. O mapa é onde a regra de ouro se prova.

### 2. Frases 3/5/7/11/13 dessincronizadas
- Comprimentos de frase ímpares e primos (3/5/7/11/13), cada
  máquina com seu próprio ciclo, dessincronizadas entre si.
- Nunca troca religiosa a cada 8, nunca todas as máquinas juntas
  (`ia-producao-musical` §6; caso em `producao-hard-150-158`).

### 3. Automação assimétrica a cada 1–3 compassos
- Knob de 303 se move a cada 1–3 compassos, assimétrico: sobe
  num ritmo, desce noutro, pausa sem aviso.
- Escala conforme o modelo: varredura densa (KS, milhares de
  eventos), arco sobre pattern único (Eb@ss) ou eventos pontuais
  (Black Tie, trak ~55–60). Escolher um modelo por faixa.

### 4. Fill sem repetir
- Fill constante (KS) exige biblioteca de fills: nenhum fill
  idêntico duas vezes seguidas; variar voz, posição ou length.
- Fill que muda o esqueleto é troca de pattern e entra no mapa
  (`producao-drums-808-909` §4).

### 5. Arco tensão / respiro / drop
- Desenhar o arco no mapa: onde acumula, onde respira (metal
  para, máquina cala), onde cai o drop e onde é o clímax único.
- Entradas escalonadas no clímax (Terracotta 219–232), saídas
  também escalonadas no respiro — nada liga/desliga em bloco.

### 6. Drop pelo vazio (reel @enxame_school, 25/12/2026)
- O drop não começa no drop: riser sobe (303 filtrada entrando
  no break, cutoff/level assimétricos a cada 1–3 compassos),
  o grave some (level do 303-2 caindo, 909 sem bd, 808 sem a
  parede de ch), a caixa acelera (fill → roll flam no último
  compasso do build) e por **1 compasso não sobra nada**
  (todas as máquinas off).
- É o vazio que faz o grave bater forte na volta: retorno
  escalonado no compasso seguinte (909+303s, 808 um compasso
  depois), timbres/levels restaurados aos valores originais.
- Tirar antes de colocar: aplicar sobre faixa existente sem
  deslocar compassos nem reescrever bassline/kit — só
  enabled/pattern livre/level/cutoff na janela do build.
- Caso medido: Puta (Drop), build 163–167, vazio 168, drop
  169 (808 em 170), kit Especial Puta Drop 808/909.
- Revisão 25/12/2026 contra o vídeo (@enxame_school
  DhViytXJSju, 46 s): a legenda é a fonte da técnica — riser
  sobe, grave some, caixa acelera, 1 compasso de nada, vazio
  faz o grave bater na volta, "tirar antes de colocar".
  Sem transcrição do áudio falado (mídia não exposta pela
  API); nada além da legenda foi atribuído ao vídeo.
- Receita em compassos relativos ao drop D: D−6..D−3 riser
  (cutoff/level sobem, grave começa a cair), D−4..D−2 grave
  some de vez (bd fora, level do baixo →0), D−2 caixa
  acelera (fill), D−1 roll flam, **D−1..D vazio total de
  1 compasso**, D retorno do grave+909+303s, D+1 camada
  restante (808). Janela total 5–7 compassos, frases
  irregulares — nunca build de 8/16 religoso.
- Erros que matam o drop: vazio com delay/PCF vazando alto
  (baixar send ou aceitar cauda curta declarada), retorno
  com tudo junto no mesmo compasso, riser sem tirar o grave
  (só somar = platô), caixa acelerando sem o vazio depois
  (roll vira fill comum), drop repetido idêntico na faixa.
- QC do drop: energia RMS do compasso vazio ≪ build e drop
  (medir no render), grave presente em D e ausente em
  D−2..D−1, roll só em D−1, retorno escalonado conferido
  no mapa de eventos.

## 7. Vida anti-quadrado (caso Puta, 26/12/2026)
Diagnóstico medido do RB "sem vida": shuffle global parado
(64) com 0/120 patterns com a flag ligada, accent lane XXXX em
tudo (velocity máxima sempre), trocas em 16/32 compassos,
retorno do drop quadrado no tempo 1. Receita sem quebrar o 4x4:
- Shuffle global ~42 (s=7 ticks, ~15% do 16th) com flag ligada
  nas baterias e no 303-1; 303-2/bassline reta como âncora —
  kick/snare nos tempos não movem, offbeat atrasa = contratempo.
- Accent dinâmico: accent só nos tempos e ghost escolhido,
  variante diferente por pattern, nunca XXXX.
- Ghost/contratempo: sd ghost steps 8/15, cp step 11, respiro
  tirando rs/oh de um tempo — esqueleto four-floor intacto.
- Drop com antecipação: compasso vazio vira silêncio + cp
  step 11 + bd antecipado step 15 + sd flam step 16 da 909;
  retorno escalonado dentro do compasso (808 no tempo 3).
- Frases vivas: variante/fill 1 compasso antes da troca
  quadrada, sem mover a grade nem o bassline do autor.
QC: RMS por step do compasso de antecipação (silêncio ≪ step 15),
bassline byte-idêntico quando é do autor, TP sem clipping.

## QC medido antes de entregar
- [ ] Gaps de troca por máquina medidos no mapa: sem múltiplos
      de 8 religiosos, frases 3/5/7/11/13 presentes.
- [ ] Sincronia conferida: nenhuma troca com todas as máquinas
      no mesmo compasso sem intenção declarada de virada.
- [ ] Modelo de automação nomeado (densa KS / arco Eb@ss /
      pontual Black Tie) e trak coerente com ele.
- [ ] Automação assimétrica 1–3 compassos nas 303s.
- [ ] Fills sem repetição idêntica consecutiva.
- [ ] Arco tensão/respiro/drop legível no mapa; clímax único,
      entradas escalonadas.
- [ ] Render final medido: LUFS e TP (true peak) conferidos,
      não só "soou alto" — número registrado na entrega.
- [ ] Anti-mecânico final: ouvir procurando o 8; se dá para
      contar 8 e prever a troca, o mapa volta para revisão.

## Referências cruzadas
`ia-producao-musical` §6 · `ia-patterns` · `ia-hard-techno` ·
`ia-hardtechno-4decks` · `ia-hard-drums-bass` ·
`ia-drum-and-bass` · `producao-drums-808-909` ·
`producao-hard-150-158` · `producao-dnb-two-step` ·
`producao-halftime-85` · `producao-four-floor-melodico` ·
`producao-pedal-grave-303`.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

