---
name: plugin-tr-808
description: "Skill de referência do plugin TR-808 da Roland, escrita com as nossas palavras a partir da análise interna do binário e da sua base de parâmetros. Não cita manual nem reproduz código. Detalhe completo e evidências em ~/workspace/research_notes/plugins-roland/tr-808/analise.md. Os arquivos do…"
---

# plugin-tr-808 — Roland TR-808 (plugin) — parâmetros, timbres, kits e ritmos

> Skill de referência do plugin TR-808 da Roland, escrita com as nossas
> palavras a partir da análise interna do binário e da sua base de
> parâmetros. Não cita manual nem reproduz código. Detalhe completo e
> evidências em `~/workspace/research_notes/plugins-roland/tr-808/analise.md`.
> Os arquivos do plugin são privados e nunca vão para o repo.

## 1. O que o plugin é

Uma bateria eletrônica de 11 vozes com sequenciador de passos, em janela
própria (não em rack). Cada voz escolhe um timbre de uma biblioteca interna
e pode usar um de três motores de som. Um kit reúne as 11 vozes com os seus
efeitos; um pattern reúne a grade de passos com 8 variações; um banco reúne
128 patterns e 128 kits.

## 2. As 11 vozes

Ordem fixa: bumbo (BD), caixa (SD), tom grave (LT), tom médio (MT), tom
agudo (HT), rim shot (RS), palmas (HC), chimbal fechado (CH), chimbal aberto
(OH), prato (CY), cowbell (CB). Há ainda a linha de acento total no topo da
grade — o acento vale para todas as vozes que tocam naquele passo.

Cinco pares de vozes dividem o mesmo slot físico (só uma toca por vez):
LT/conga grave, MT/conga média, HT/conga aguda, RS/claves, HC/maracas.
A troca é feita por uma chave por par.

## 3. Parâmetros por voz (todas as 11)

Faixa 0–255 salvo indicação contrária. Default entre parênteses.

| Parâmetro | Faixa | Default | Nota |
|---|---|---|---|
| Timbre | restrito por voz (ver §4) | — | escolhe o som da voz |
| Afinação (TUNE) | 0–255 | 128 (centro) | todas as vozes, inclusive hats e cowbell |
| Decaimento (DECAY) | 0–255 | 128 | todas as vozes |
| Nível (LEVEL) | 0–255 | 255 (máximo) | volume da voz |
| Ganho (GAIN) | 0–161 | 81 | ≈ 0 dB; escala de −INF a +40 dB em passos de 0,5 dB |
| Panorama (PAN) | 0–255 | 128 (centro) | L128 … centro … R127 |
| Envio de reverb | 0–255 | 0 | quanto da voz vai ao reverb do kit |
| Envio de delay | 0–255 | 0 | quanto da voz vai ao delay do kit |
| LFO liga/desliga | 0–1 | 0 | liga o LFO do kit nesta voz |
| LFO destino | 0–62 | — | qual parâmetro o LFO move |
| LFO profundidade | 0–255 | 0 | quanto o LFO move |
| Trava de categoria | 0–1 | 0 | mantém o timbre ao trocar de kit |

Parâmetros só de algumas vozes:

| Voz | Parâmetro extra | Faixa |
|---|---|---|
| BD | Ataque (ATTACK) | 0–255 |
| BD | Afinação grossa do circuito | 0–48 |
| SD | Snappy (fios da caixa) | 0–255 |
| LT/MT/HT | Cor (COLOR) | 0–255 |

Afinação global do kit (TOTAL TUNE, 0–255) move todas as vozes juntas.

## 4. Timbres — os três motores e a biblioteca

Cada voz pode soar por um de três motores, conforme o timbre escolhido:

- **Circuito analógico**: oscilador com envelope, mistura de oscilador e
  ruído, filtro passa-altas, filtro com corte/ressonância/envelope/ataque/
  decaimento/resposta à tecla e à velocidade, amplificador e modulação
  (5 formas, taxa, atraso, destinos no oscilador, no filtro e no
  amplificador).
- **FM**: profundidade, razão, decaimento e feedback da modulação, cor,
  filtros, envelope de afinação, corpo e clique.
- **PCM (amostra)**: afinação grossa 0–48, taxa 0–200, espalhamento 0–100,
  redução de bits 0–12, ataque, sustentação (modo/tempo/passo), filtro com
  envelope e resposta à velocidade.

A faixa de timbre é restrita por voz — o bumbo só aceita timbre de bumbo,
o prato só timbre de prato, e assim por diante:

| Voz | Timbres permitidos |
|---|---|
| BD | 0 |
| SD | 4 |
| LT | 6–9 |
| MT | 7–10 |
| HT | 8–11 |
| RS | 15–16 |
| HC | 17–18 |
| CH | 21 |
| OH | 22 |
| CY | 23 |
| CB | 25 |

### 4.1 Os 26 timbres 808

Bumbo 1, bumbo 2, bumbo 1 longo, bumbo 2 longo, caixa 1, caixa 2, tom grave,
tom médio, tom agudo, conga grave, conga média, conga aguda, tom de ruído
grave/médio/agudo, rim shot, claves, palmas, maracas, finger snap, noise
clap, chimbal fechado, chimbal aberto, prato, prato com gate, cowbell.
Há ainda variantes de bumbo sustentado e com distorção.

### 4.2 Outras famílias na biblioteca (307 nomes no total)

A biblioteca interna inclui as famílias 606, 626, 707, 727 e 909 (bumbos,
caixas, tons, chimbais, pratos, congas, agogôs, cabasa, quijada, sinos),
mais sons sintetizados (serras, senos, quadradas, triangulares, formantes
de voz, pianos elétrico e acústico, cordas, órgãos, baixos), sons gravados
(palmas, shakers, pandeiros, palmas reais, ruídos, vinil), efeitos
(reversos, fita, modular, tubo, anel) e kits de estilo (EDM, hip hop,
dubstep, trap, big room, lo-fi, techno, samba, jazz).

## 5. Kit — estrutura e efeitos

Um kit é: as 11 vozes (§3) + nível do kit (0–127, default 107) + grupos de
kit (mestre/escravo, para trocar vários kits juntos) + cor de LED por voz
(12 cores) + efeitos + LFO + controles atribuíveis + saídas.

### 5.1 Reverb do kit

7 tipos, tempo, nível (default 0 = desligado), pré-atraso 0–100 (20),
corte grave 0–17 (2), corte agudo 0–14 (11), densidade 0–10 (10).

### 5.2 Delay do kit

4 tipos, sincronização ao tempo (liga/desliga), nível (0), tempo (104),
realimentação (120), amortecimento agudo/grave, tap time (50), modo eco
(7 modos, com grave/agudo/pan curto/médio/longo, distorção de fita e
wow/flutter), afinação do eco (grossa 201–237, fina 1–201).

### 5.3 Efeito master (MFX) — 21 tipos

Um efeito por kit, com o tipo escolhido entre 21. Compressor, drive,
overdrive, distorção, fuzz, crusher, phaser, flanger, enhancer, filtros
(passa-baixas, passa-altas e geral), boosters de grave/agudo, isolador,
sub-grave, supressor de ruído, saturador, entre outros. O tipo default é 11.

**Compressor (no kit e por voz — mesmos 8 controles):** controle, balanço,
ataque (10), liberação (20), limiar 0–40 (28), ganho 0–80 (46), razão
0–13 (11), joelho 0–9 (4).

### 5.4 Efeitos por voz

Cada voz pode ter o seu próprio efeito, do mesmo conjunto do efeito master
— incluindo compressor por voz. O saturador por voz tem 20 parâmetros.

### 5.5 LFO do kit

Forma (5 opções), taxa, sincronização ao tempo. Cada voz decide se usa o
LFO, para onde ele vai e com que profundidade (§3).

### 5.6 Saídas

Mix estéreo principal + 11 sub-saídas, uma por voz (BD, SD, LT/LC, MT/MC,
HT/HC, RS/CL, HC/MA, CH, OH, CY, CB). Cada voz escolhe a sua saída.

## 6. Pattern — sequenciador

- **Tempo:** 40,0–300,0 BPM (passo 0,1). Fonte interna ou do relógio da
  DAW; trava de posição ao transporte.
- **Variações:** 8 por pattern (A–H). Cada voz pode estar numa variação
  diferente ao mesmo tempo; a troca por nota MIDI é imediata.
- **Escala:** comum (4 opções) + por voz (5 opções).
- **Comprimento:** por variação e por voz, 1–16 passos (default 16).
- **Shuffle (swing):** global multiplicado pelo de cada voz (0–255) — se o
  da voz é 0, ela não balança mesmo com o global alto.
- **Acento total:** linha própria na grade + botão de nível; vale para
  todas as vozes do passo.
- **Flam por passo:** tipo 1 = 0 ms; tipos 2–9 = 20–48 ms em passos de 4 ms.
- **Sub-passos por passo:** duplos, tercinas ou quádruplos (cada tipo com
  a sua cor na grade).
- **Batidas fracas por passo:** o passo toca mais baixo (atalho Shift+clique).
- **Mudo/solo por voz** (solo tem prioridade).
- **Scatter:** tipo (10) e profundidade (10), com padrão e profundidade
  próprios por passo.
- **Auto fill-in:** liga/desliga, ciclo, seleção, comprimento dos dois fills.
- **Probabilidade master:** 1–201.
- **Motion:** grava o movimento dos controles dentro do pattern.
- **Referência de kit:** cada pattern aponta para um kit (1–128).
- **Exportar:** arrastar o pattern para a DAW como MIDI ou como áudio.
- **Edição:** copiar/colar/limpar/trocar variação inteira; por voz:
  copiar/colar/limpar/inverter/tudo.

## 7. Kits e presets de fábrica (banco `PG-TR808`)

**10 kits de usuário no banco:**

| # | Kit |
|---|---|
| 1 | 808 Basic Kit 1 |
| 2 | 808 Basic Kit 2 |
| 3 | 808 Drive Kit 1 |
| 4 | 808 Drive Kit 2 |
| 5 | 808 Long BD |
| 6 | 808 HighTuned |
| 7 | 808 HighTunedCng |
| 8 | 808 LowTunedCng |
| 9 | 808 Drive Kit 3 |
| 10 | 808 Drive Kit 4 |

**32 presets** (`Preset 001`–`Preset 032`), com nomes genéricos — o conteúdo
de cada um só se lê carregando o banco no plugin.

## 8. MIDI

### 8.1 Notas recebidas

| Notas | Função |
|---|---|
| 24–31 | Selecionar variação A–H (troca imediata) |
| 32 | Iniciar o sequenciador |
| 33 | Parar o sequenciador |
| 35, 36 | Bumbo |
| 37 | Rim shot / claves |
| 38, 40 | Caixa |
| 39 | Palmas / maracas |
| 41, 43 | Tom grave / conga grave |
| 42, 44 | Chimbal fechado |
| 45, 47 | Tom médio / conga média |
| 46 | Chimbal aberto |
| 48, 50 | Tom agudo / conga aguda |
| 49 | Prato |
| 51, 56 | Cowbell |
| 62 / 63 / 64 / 70 / 75 | Tom agudo / tom médio / tom grave / palmas / rim (faixa alta espelhada) |

### 8.2 CCs (default)

| CC | Parâmetro | CC | Parâmetro |
|---|---|---|---|
| 7 | Volume geral | 52 | HT afinação |
| 9 | Shuffle | 54 | HT nível |
| 20 | BD afinação | 57 | RS nível |
| 21 | BD tom | 60 | CP nível |
| 23 | BD decaimento | 63 | CH nível |
| 24 | BD nível | 71 | Acento total |
| 25 | SD tom | 81 | OH decaimento |
| 26 | SD snappy | 82 | OH nível |
| 29 | SD nível | 83 | CY tom |
| 46 | LT afinação | 84 | CY decaimento |
| 48 | LT nível | 85 | CY nível |
| 49 | MT afinação | 86 | CB afinação |
| 51 | MT nível | 88 | CB nível |

**MIDI Learn:** botão direito num controle → aprender CC (um CC por
controle; o mais recente vale). O mapa pode ser reiniciado ao default ou
apagado no menu de opções.

### 8.3 Sistema MIDI

ID de dispositivo 0–15, modo omni, canais separados para pattern e kit,
23 notas de voz configuráveis, thru USB e por software, envio e recepção
de program change, bank select, dados de edição e mensagens de transporte.

## 9. Integração e opções

- **TR-8S:** enviar e receber patterns e kits de usuário por MIDI.
- **DAW:** trava de posição ao transporte; arrastar pattern como MIDI ou
  áudio; modo de CPU reduzida.
- **Janela:** dois layouts (Original e Compacto); zoom arrastando o canto.
- **Banco:** 128 patterns + 128 kits por banco, bancos ilimitados,
  importar/exportar como arquivo; nomes com até 16 caracteres.
- **Sistema:** contraste do mostrador, brilho dos LEDs, modo dos botões,
  HH Link (chimbal fechado corta o aberto), pattern/kit inicial, trava de
  pattern, cores dos sliders, auto-save.

## 10. Diferenças para o nosso 808 (o que falta / diverge)

Lido em `crates/orb-engine/src/tr808.rs`, `docs/standard_midi_mapping.md`
§2.3 e `assets/ui/layout.tsv`. Para implementar, ver a análise (§10) e a
frente de implementação — aqui só o resumo:

1. **TUNE e DECAY por voz** — o nosso só tem afinação nos tons do ReBirth
   (que nem existe no painel: LT/MT/HT só têm nível); o plugin dá afinação
   e decaimento às 11 vozes.
2. **PAN e GAIN por voz** — não existem no nosso; o plugin tem os dois.
3. **BD ATTACK e COLOR dos tons** — não existem no nosso.
4. **Efeitos** — o nosso 808 não tem reverb, delay, MFX nem compressor
   (nem por voz nem por kit); o plugin tem os três níveis.
5. **Shuffle por voz** — o nosso é só liga/desliga por pattern; o plugin
   multiplica global × por voz.
6. **Flam no 808, sub-passos, batida fraca, scatter, probabilidade,
   motion** — não existem no nosso 808 (flam só existe no nosso 909).
7. **Comprimento por voz e variação por voz** — o nosso tem um comprimento
   por pattern e uma variação ativa; o plugin tem os dois por voz.
8. **Mapa de CCs e de notas diferente** do ReBirth (ver §8 contra
   `standard_midi_mapping.md` §2.3); o mapa do plugin é o da família
   TR-8S — confirmar com a análise do 909 se 808 e 909 partilham o mapa.
9. **Timbres ACB/FM/PCM** — o nosso usa amostras + bumbo/prato
   sintetizados; o plugin sintetiza ou amostra por slot, com 307 timbres.
10. **Sub-saídas por voz** — o nosso só tem o mix; o plugin tem 11 saídas.

## 11. O que só se confirma rodando o plugin no Windows

- Curvas reais (Hz, ms, segundos, dB) por trás das faixas 0–255.
- Nomes dos 21 tipos de MFX, 7 de reverb e 4 de delay (só os índices
  estavam na base de parâmetros).
- Conteúdo dos 32 presets e valores exatos dos 10 kits.
- Som dos motores ACB × FM × PCM por slot.
- Se o 909 partilha este mapa de CCs.
- Comportamento de scatter, auto fill-in e motion na reprodução.

## Relacionadas

- `manuais-roland` — manuais Roland.
- `reborn-timbres` — timbres 808.
- `reborn-samples` — samples/mods.
