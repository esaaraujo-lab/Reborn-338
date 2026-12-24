---
name: mixxx-djing
description: "Como se toca com o Mixxx — e como cada comportamento vira Live PA. Fonte: Mixxx v2.5.6, manual cap. 12 (\"DJing With Mixxx\") e página de features. Docs convertidos em ~/workspace/tools/pdf-to-md/converted/djing-with-mixxx.md e mixxx-org-features.md. Regra: estudar o comportamento e reimplementar…"
---

# Mixxx — DJing (decks, sync, waveform, loops, crossfader)

**Como se toca com o Mixxx — e como cada comportamento vira Live PA.**
Fonte: Mixxx v2.5.6, manual cap. 12 ("DJing With Mixxx") e página de
features. Docs convertidos em
`~/workspace/tools/pdf-to-md/converted/djing-with-mixxx.md` e
`mixxx-org-features.md`. Regra: estudar o comportamento e reimplementar
em Rust; **não copiar C++** (ver `mixxx`).

## O deck

- **Carregar:** arrastar uma faixa para o deck (ou LOAD). Começa a tocar
  na hora. No Live PA o LOAD vem do **catálogo online de `.rbs`**.
- **Controles por deck:** PLAY/PAUSE, CUE, SYNC, GAIN, jog/nudge
  (empurrão fino de posição), pitch.
- **Pitch:** ±8% (padrão CDJ). No Live PA o pitch é **fader vertical na
  lateral externa do deck** (A à esquerda, B à direita), com BPM efetivo
  e compasso junto — decisão do dono (06/12/2026).
- **BPM efetivo = BPM do arquivo × (1 + pitch).** No Reborn: BPM da
  música `.rbs` × (1 + pitch).

## Beatmatching — casar tempo e fase

Beatmatching é ajustar a taxa de reprodução para casar o **tempo** e
alinhar a **fase** dos beats. Duas coisas separadas:

- **Tempo:** igualar os BPMs (slider de pitch, ou SYNC).
- **Fase:** alinhar os beats — arrastar o waveform para acelerar/frear
  temporariamente, ou botões de pitch bend (empurrão momentâneo).
- O "beatmatch perfeito" não existe: sempre há uma diferença mínima e os
  beats derivam. O sinal é o "double bass kick" (o kick enfraquece e
  depois dobra). Realinha com alguns toques no pitch bend.
- **No Live PA:** o sync automático casa o tempo no load e segue o
  master; o nudge alinha a fase no ouvido.

## Sync Lock (o sync do Mixxx)

- **Ativar:** pressionar e segurar o botão SYNC — fica aceso enquanto a
  trava está ligada. Mudar o rate de qualquer deck com Sync aceso muda
  o rate de todos os outros com Sync aceso. Não precisa definir líder
  e seguidores: o Mixxx escolhe.
- **Duplo/metade de BPM:** o Sync Lock percebe quando uma faixa é o dobro
  do BPM da outra e casa certo — 140 BPM de drum & bass com 70 BPM de
  dubstep alinham.
- **Sync Lock com tempo dinâmico:** faixas com BPM variável têm grade
  variável; há botões de líder (Soft Leader / Follower). O líder toca as
  mudanças de tempo originais; o seguidor acompanha (o que pode mudar o
  pitch — key lock mitiga). Se o líder parar, o Mixxx elege outro.
  Modo "steady tempo" existe como opção (tudo seguidor na transição).
- **No Live PA: NÃO há botão Sync** (ordem do dono, 09/12/2026 — o botão
  não fazia nada). O sync é **automático**: trava no load, segue o
  master, duplo/metade de BPM (140 DnB com 70). O SYNC físico da
  controladora mapeia para ação real (`MidiAction::Sync` → `sync_deck`).

## Waveform — rolante + overview

- **Duas visões:** waveform rolante (scratchable, com grade de beats) +
  **overview da música inteira** para busca rápida. O kick é o pico mais
  alto; decks sincronizados têm os kicks nas mesmas colunas.
- **Zoom e rate:** arrastar/roda do mouse sobre o waveform ajusta zoom
  e taxa de reprodução.
- **Ganho visual ≠ ganho de áudio:** ajustar o ganho visual do display
  não muda o nível do áudio.
- **No Live PA:** a Wave completa aparece no load (F7 / `WavePrecompute`:
  render offline via drive do export, loop off, buffer 8 KB, fatia
  ~8 ms/frame, 1 pico por bloco de 64 frames, escala 0..=1). Waveform
  como herói (A laranja, B teal), overview clicável. No app antigo a
  onda era só uma barra fina até a música tocar.

## Gain staging (níveis)

- **Medidores:** o nível deve ficar no topo do verde; amarelo é headroom
  (os transientes entram brevemente no amarelo); **vermelho = clipping**
  — baixar o ganho. Clipping achata os picos, distorce e pode danificar
  equipamento.
- **Não deixar baixo demais:** perto do noise floor o ruído cresce a
  cada amplificação na cadeia. Ajustar o volume o mais perto possível
  das caixas, mantendo SNR alto.
- **No Live PA:** medidores por deck + master, trim de loudness.

## Hotcues, loops, quantize

- **Hotcues:** marcam pontos na faixa; disparo rápido e preciso, para
  remix/mashup ao vivo. Loops podem ser salvos em slots de hotcue.
- **Beat loop:** loop instantâneo de 4, 8 ou 16 beats — estende o mix
  enquanto a próxima faixa entra.
- **Beat roll / censor:** loops curtos e reverse momentâneo; a faixa
  continua no tempo, não se perde nenhum beat.
- **Quantize:** cue points e loops sempre exatamente no beat. No Mixxx
  o Sync Lock só acerta os sliders; com QUANTIZE os beats ficam
  perfeitamente alinhados.
- **No Live PA:** hotcues 4/deck + Quantize (P1). Beat loop e beat roll
  são P2.

## Crossfader

- **Equal-power** (ganho A = cos(x·π/2), B = sin(x·π/2)) — linear
  somaria +3 dB no meio.
- **Curva ajustável:** cortes rápidos ou crossfades longos e suaves.
- **Orientação do deck:** cada deck pode ir para o lado esquerdo,
  direito ou centro do crossfader; deck centrado não é afetado.
- **No Live PA:** crossfader equal-power com curva ajustável
  (Cut/EqualPower/Smooth), central, com master + split cue. No layout
  estreito (celular) o crossfader fica numa faixa entre os decks
  empilhados — sem ele o app não tem como misturar.

## Harmonic mixing (key lock)

- **Key lock:** mudar a velocidade sem mudar o tom. **Detecção de key:**
  o Mixxx detecta o tom e mostra na biblioteca e nos decks.
- **Não se aplica ao Reborn:** não há detecção de key (a música `.rbs`
  não tem tom detectável como arquivo) e key lock / Master Tempo é P3
  — difícil, porque exige time-stretch sobre áudio renderizado.

## Intro/outro cues

- **O que são:** seções, não pontos — cada uma definida por dois pontos
  (intro start/end, outro start/end). O analisador marca intro start no
  primeiro som e outro end no último som (primeira vez que o sinal passa
  de −60 dBFS, última vez que cai abaixo de −60 dBFS). Intro end e outro
  start o DJ marca.
- **Para que servem:** saber quando dar play na próxima (alinhar fim da
  intro com fim do outro, ou início com início) e deixar o Auto DJ
  calcular a duração do crossfade.
- **No Live PA:** intro/outro automático em −60 dBFS (mesmo limiar).

## Gravação do mix

- Grava a saída principal (WAV/FLAC/Ogg; MP3 com LAME separado), com
  arquivos cue, diretório próprio e metadados; gravações aparecem na
  biblioteca (view Recordings) e podem ser arrastadas para um deck.
- Gravar e ouvir depois é a ferramenta para melhorar (e pedir feedback).
- **No Live PA:** gravação de set é P2 (sem broadcast).

## O que NÃO está aqui

- Efeitos e EQ: ver `mixxx-effects`. Biblioteca, crates, playlists e
  Auto DJ: ver `mixxx-library`. Controladores, MIDI, teclado e mouse:
  ver `mixxx-controlling`. O lado Reborn (dois motores, Live PA, lições):
  ver `reborn-dj-live`.

## Relacionadas

- `mixxx` — master.
- `reborn-dj-live` — Live PA.
- `mixxx-effects` — FX/EQ.
