---
name: plugin-tr-707
description: "Referência interna da TR-707 para o Reborn 338: parâmetros, patches, amostras, estilos, ritmos e MIDI. Escrita com as nossas palavras, a partir do código interno do plugin (base de parâmetros, strings do binário, banco de presets). Sem citação de manual, sem código copiado. Arquivos do plugin…"
---

# plugin-tr-707 — TR-707 (Roland) — skill

> Referência interna da TR-707 para o Reborn 338: parâmetros, patches, amostras,
> estilos, ritmos e MIDI. Escrita com as nossas palavras, a partir do código
> interno do plugin (base de parâmetros, strings do binário, banco de presets).
> Sem citação de manual, sem código copiado. Arquivos do plugin são privados e
> nunca entram no repo nem no backup.

## O que é

A TR-707 é uma drum machine de amostras gravadas (PCM), lançada nos anos 80 e
recriada como plugin. No Reborn ela NÃO existe hoje — só 303, 808, 909 e sampler.
É a primeira máquina PCM do conjunto: o som vem de ondas gravadas, não de
circuitos analógicos modelados. Timbre seco, preciso, oitentista — o som de
muito pop, house e techno da época.

## Instrumentos — 11 trilhas, 15 sons

Quatro trilhas têm dois sons (normal + alternado, trocável passo a passo):

| Trilha | Som | Alternado | Saída indiv. |
|---|---|---|---|
| BD | Bass Drum 1 | Bass Drum 2 | Sub 1 |
| SD | Snare Drum 1 | Snare Drum 2 | Sub 2 |
| LT | Low Tom | — | Sub 3 |
| MT | Mid Tom | — | Sub 4 |
| HT | High Tom | — | Sub 5 |
| RS | Rim Shot | Cowbell | Sub 6 |
| HC | Hand Clap | Tambourine | Sub 7 |
| CH | Closed Hihat | — | Sub 8 |
| OH | Open Hihat | — | Sub 9 |
| CC | Crash Cymbal | — | Sub 10 |
| RC | Ride Cymbal | — | Sub 11 |

## Parâmetros por instrumento

Iguais nas 11 trilhas. Faixa 0–255 salvo indicação; padrão entre parênteses.

- **Tune** (128): afinação do instrumento.
- **Decay** (128): duração do som; para a esquerda mais seco, para a direita mais longo.
- **Level** (255): volume do instrumento.
- **Gain** 0–161 (81): ganho em dB (−40 a +40 dB em passos de 0,5 dB).
- **Pan** (128): posição estéreo; centro em 128.
- **Reverb Send** (128): quanto do instrumento vai para o reverb do kit.
- **Delay Send** (224): quanto vai para o delay do kit.
- **LFO Switch** (1, ligado), **LFO Dest** 0–62 (1), **LFO Depth** (128):
  o LFO do kit modula o destino escolhido, com essa profundidade.
- **Category Lock** (0): trava a categoria do tom.

Extras por família:

- **BD — Attack** 0–255 (128): ataque do bumbo.
- **SD — Snappy** 0–255 (128): tensão da esteira da caixa; para a esquerda mais solta.
- **Toms — Color** 0–255 (128): cor do tom.

Motor de amostra por instrumento (quando o instrumento usa onda gravada):

- Coarse Tune 0–48 (24), Rate 0–200 (200), Spread 0–100 (50), Bit Reduce 0–12 (0),
  Attack 0–255 (0), Hold Mode 0–2 (1), Hold Time 0–255 (0), Hold Step 0–255 (1),
  filtro: tipo 0–1 (0), Cutoff 0–255 (255), Reso 0–255 (0), Attack 0–255 (0),
  Decay 0–255 (32), Env 0–255 (0), Velo 0–255 (0).

## Parâmetros do kit

- **Kit Level** 0–127 (107): volume geral do kit.
- **PCM CLK**: relógio de leitura das ondas; mexe no tom de TODA a máquina de
  uma vez. Centro = relógio original; anti-horário abaixa, horário sobe.
- **Total Tune** 0–255 (128): afinação geral do kit, salva por kit.
- **Boost por instrumento** 0–255 (128) e **FX por instrumento** 0–255 (0, desligado),
  salvos por kit.
- **Accent** (slider AC): força do acento total (CC 71).

### Reverb do kit

Tipo 0–6 (padrão 2), tempo 0–255 (150), nível 0–255 (0), pré-atraso 0–100 (20),
corte grave 0–17 (2), corte agudo 0–14 (11), densidade 0–10 (10).

### Delay do kit

Tipo 0–3 (0), sync de tempo 0–1 (0), nível 0–255 (0), tempo 0–255 (104),
realimentação 0–255 (120), corte agudo 0–14 (7), amortecimento agudo/grave 0–81 (0)
com frequências próprias, tempo de tap 0–100 (50), modo eco 0–6 (1),
graves/agudos do eco 0–30 (15), pan S/M/L 0–255 (128), distorção de fita 0–8 (4),
taxa/profundidade de wow-flutter 0–255 (128), envio delay→reverb 0–255 (0),
pitch grosso 201–237 (224), pitch fino 1–201 (101).

### Efeito mestre (MFX)

Tipo 0–20 (padrão 11), com liga/desliga. Famílias disponíveis: compressor,
drive, overdrive, distorção, fuzz, crusher (redução de taxa de amostragem),
phaser, flanger, filtro por envelope (2 variantes), passa-baixas, passa-altas,
filtro, reforço grave, reforço agudo, reforço, isolador de 3 bandas,
filtro de banda e supressor de ruído. Cada tipo tem seus próprios controles
(limiar, ganho, razão, ataque, liberação, taxa, profundidade, ressonância, etc.).

### Efeito por instrumento

Mesmo conjunto do MFX, mais compressor duplo, thru, saturador, frequência,
ring e spread. Padrão desligado.

### LFO do kit

Forma 0–4 (0), taxa 0–255 (128), sync de tempo 0–1 (1, ligado).

### Saídas

Mix principal estéreo + 11 saídas individuais (uma por grupo de instrumento,
ver tabela de instrumentos). Cada instrumento escolhe sua saída (0–9).

## Patterns e variações

- **Banco**: 128 patterns + 128 kits; bancos ilimitados, salvos como arquivo.
- **Tempo**: 40,0–300,0 BPM (padrão 125,0). Cada pattern aponta para um kit
  (referência 1–128, com chave liga/desliga).
- **Variações A–H**: 8 por pattern. Troca em tempo real, imediata, sem esperar
  o compasso; botões A–H, Shift para múltipla seleção, ou nota MIDI.
- **Scale**: comum 0–3 (padrão 2) + por instrumento 0–4 (padrão 0 = herda a comum).
- **Last Step**: por variação E por instrumento (0–15, padrão 15 = 16 passos).
  Instrumentos com comprimentos diferentes tocam em polirritmia; o instrumento
  marcado segue o acento total nos passos acentuados.
- **Shuffle**: knob global (padrão 128) MULTIPLICA o shuffle de cada instrumento
  (0–255, padrão 255). Shuffle do instrumento em 0 = sem balanço, mesmo com o
  global alto. Há também shuffle do trigger.
- **Total Accent**: linha própria de 16 passos; o passo acentuado soa mais forte
  em todos os instrumentos que tocam nele. Força no slider AC.
- **Weak**: batida fraca — o passo acende fraco e soa mais baixo.
  Atalho: Shift+clique, sem ligar o botão.
- **Alt**: som alternado no passo (só BD, SD, RS/CB, HC/TB). A entrada é um ciclo:
  alternado → normal → desligado. Metade do passo acende em cor.
- **Flam**: 9 tipos por pattern. Tipo 1 = 0 ms; tipos 2–9 = 20–48 ms em passos
  de 4 ms. Combina com Weak. Botão direito alterna entre flam e sub-step.
- **Sub Step**: divide o passo — tipo 1 duplas, tipo 2 tercinas, tipo 3
  quádruplas; tipo diferente por passo; cores azul claro, verde e azul escuro.
  Serve para rolls e repetições.
- **Scatter**: tipo 0–9 (0), profundidade 0–9 (0), pattern de 16 passos +
  profundidade por passo 0–5 (0). Embaralha/repete o pattern ao vivo.
- **Auto Fill In**: liga/desliga (0), ciclo 0–5 (4), seleção 0–10 (10),
  last step dos fills 1 e 2 (15).
- **Motion**: liga/desliga (0) — automação de parâmetro por passo, 16 valores
  por instrumento (+ trilha de trigger de 16 passos).
- **Master Probability**: 1–201 (padrão 101) — probabilidade mestre dos passos.
- **Edição**: copiar/colar/limpar/trocar variação; por instrumento copiar/colar/
  limpar/inverter/tudo ligado. Mute/solo por instrumento (solo tem prioridade).

## Patches de fábrica (banco 1 Preset.bin — 43 kits + 43 patterns)

7 gêneros, com BPM no nome do pattern:

| Gênero | Kits | Patterns (BPM) |
|---|---|---|
| 80s Pop | 1–8 | 1: 120, 2: 125, 3: 100, 4: 113, 5: 118, 6: 117, 7: 115, 8: 117 |
| House | 1–4 | 1: 125, 2: 120, 3: 122, 4: 127 |
| Techno | 1–7 | 1: 123, 2: 122, 3: 120, 4: 130, 5: 128, 6: 127, 7: 122 |
| Reggaeton | 1–4 | 1: 90, 2: 95, 3: 100, 4: 100 |
| Afrobeats | 1–4 | 1: 104, 2: 100, 3: 104, 4: 102 |
| New Wave | 1–8 | 1: 120, 2: 131, 3: 122, 4: 120, 5: 122, 6: 123, 7: 122, 8: 106 |
| Hi-NRG | 1–8 | 1: 128, 2: 138, 3: 125, 4: 130, 5: 130, 6: 126, 7: 130, 8: 135 |

Os outros 85 slots de kits e patterns do banco vêm vazios.

## Amostras

- O som é PCM: ondas gravadas carregadas de arquivos externos na instalação
  (não há ondas dentro do binário do plugin). Cada tom tem endereço, tamanho,
  início, fim, taxa de amostragem, canal e ganho próprios; 53 categorias de tom.
- O relógio de leitura (PCM CLK) muda o tom de tudo ao mesmo tempo — é o
  "desafinar a máquina inteira" da 707.

## MIDI

### Notas

| Nota | Função | Nota | Função |
|---|---|---|---|
| 24–31 | Variação A–H | 41, 43 | Low Tom |
| 32 | Iniciar sequenciador | 42, 44 | Closed Hihat |
| 33 | Parar sequenciador | 45, 47 | Mid Tom |
| 35 | Bass Drum 1 | 46 | Open Hihat |
| 36 | Bass Drum 2 | 48, 50 | High Tom |
| 37 | Rim Shot | 49 | Crash Cymbal |
| 38 | Snare Drum 1 | 51 | Ride Cymbal |
| 39 | Hand Clap | 54 | Tambourine |
| 40 | Snare Drum 2 | 56 | Cowbell |

Canal de pattern padrão 10; canal de kit 1. Troca de variação por nota é imediata
e trava os botões de variação até parar a reprodução.

### CCs (padrão de fábrica)

| CC | Parâmetro | CC | Parâmetro |
|---|---|---|---|
| 7 | Volume | 58–60 | HC/TB tune, decay, level |
| 9 | Shuffle | 62 | HH closed decay |
| 19 | PCM CLK | 71 | Accent |
| 20–24 | BD tune, attack, decay, level | 80–82 | HH tune, open decay, level |
| 25–29 | SD tune, snappy, decay, level | 83–85 | Crash tune, decay, level |
| 46–48 | LT tune, decay, level | 86–88 | Ride tune, decay, level |
| 49–51 | MT tune, decay, level | 96–97 | BD FX, SD FX |
| 52–54 | HT tune, decay, level | 102–104 | LT, MT, HT FX |
| 55–57 | RS/CB tune, decay, level | 105–106 | RS/CB, HC/TB FX |
| | | 108–110 | HH, crash, ride FX |

MIDI Learn: botão direito no controle → aprender CC; um CC por controle, o
mais recente vale. O mapa pode ser reinicializado ou limpo.

### Integração

- Arrastar pattern para a DAW como MIDI ou como áudio.
- Enviar/receber patterns e kits do/para o TR-8S por MIDI.
- Position Lock to DAW: ligado, o pattern acompanha o transporte da DAW;
  desligado, os sons são disparados pela trilha da DAW.

## O que falta confirmar no Windows

- Nomes das listas: 21 tipos de MFX, 7 de reverb, 4 de delay, 6 modos de eco,
  5 formas de LFO, 53 categorias, 12 cores de slider.
- Curvas e extremos reais: PCM CLK em semitons, tune/decay em Hz/ms, flam em ms.
- Comportamento de scatter, auto fill-in, probabilidade e motion.
- Se os motores de síntese alternativos da base de parâmetros são acessíveis
  na 707 ou só restos da plataforma compartilhada com o TR-8S.
- Onde ficam os arquivos de onda e a taxa/duração de cada um.

## Arquivos de referência (privados)

- `~/workspace/tools/roland-vst3/TR-707/` — .vst3, 707.zip, manual E, Script, Patch
- `~/workspace/research_notes/plugins-roland/tr-707/analise.md` — análise completa
- `~/workspace/research_notes/plugins-roland/tr-707/script_params.json` — base de
  parâmetros extraída do Script.xml (nome, faixa, padrão por parâmetro)

## Relacionadas

- `manuais-roland` — manuais Roland.
- `reborn-707-kits-biblioteca` — kits 707.
- `reborn-707-skin-sampler` — RBR 707.
- `reborn-sampler-kit` — sampler/kit.
