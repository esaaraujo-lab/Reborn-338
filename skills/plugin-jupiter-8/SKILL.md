---
name: plugin-jupiter-8
description: "Referência interna do sintetizador polifônico JUPITER-8 em sua versão de plugin (PLUG-OUT, compatível com o hardware SYSTEM-8). Tudo aqui foi levantado do modelo de dados do próprio plugin e da sua interface — com as nossas palavras, sem citação de manual e sem código copiado. Arquivos originais…"
---

# plugin-jupiter-8 — JUPITER-8 (Roland, plugin VST3 v2.0.3)

Referência interna do sintetizador polifônico JUPITER-8 em sua versão de plugin
(PLUG-OUT, compatível com o hardware SYSTEM-8). Tudo aqui foi levantado do modelo
de dados do próprio plugin e da sua interface — com as nossas palavras, sem
citação de manual e sem código copiado. Arquivos originais PRIVADOS em
`~/workspace/tools/roland-vst3/JUPITER-8/` — nunca no repo, nunca no backup.

## Para que serve esta skill

- Consultar qualquer parâmetro do JUPITER-8 com faixa e valor inicial.
- Reproduzir os timbres dele na Reborn AI (que aproxima timbres na TB-303) e
  planejar um instrumento polifônico futuro no Reborn.
- Especificar a skin ramificada (`SKIN.md` nesta mesma pasta).

## Visão geral da arquitetura

Polifônico, 2–8 vozes (padrão 8). Cada voz: 2 osciladores + sub-oscilador +
ruído → misturador → passa-altas → passa-baixas → amplificador. Dois envelopes
ADSR (um para o filtro, um para o volume), um LFO com 6 formas, portamento,
arpejador, memória de acordes, sequenciador de passos de 64 passos e três
blocos de efeito (distorção, delay/chorus/flanger, reverb) mais um multi-efeito.

Não há samples: todo o som nasce de osciladores. Não há loops nem ritmos
pré-gravados — o movimento rítmico vem do arpejador e do sequenciador.

## Osciladores

### VCO-1
| Parâmetro | Faixa | Padrão | Notas |
|---|---|---|---|
| Forma de onda | 0–5 | 0 (serra) | serra, pulso assimétrico, triângulo, seno, quadrada, ruído |
| Oitava | 0–5 | 3 (16′) | 64′, 32′, 16′, 8′, 4′, 2′ |
| Modulação cruzada (pelo VCO-2) | 0–255 | 0 | sobe e o som fica metálico/complexo |
| Largura de pulso | 0–255 | 0 | manual ou modulada (ver abaixo) |
| Fonte da largura de pulso | 0–5 | 0 (manual) | manual, LFO, ENV-1 (+), ENV-1 (−), ENV-2 (+), ENV-2 (−) |

### VCO-2
| Parâmetro | Faixa | Padrão | Notas |
|---|---|---|---|
| Forma de onda | 0–5 | 0 (serra) | mesmas 6 do VCO-1 |
| Oitava | 0–5 | 3 (16′) | 64′–2′ |
| Afinação fina | 0–255 | 128 (centro) | desafina contra o VCO-1 — o coro do som |
| Sub-oitava | 0–72 | 36 | em semitons |
| Sync | 0–1 | 0 (desligado) | reinicia o ciclo do VCO-2 junto com o VCO-1 — onda complexa |
| LOW FREQ | 0–1 | 0 (desligado) | ligado, o VCO-2 vira um segundo LFO (afinação livre, igual em qualquer tecla) |

### Modulação dos osciladores
| Parâmetro | Faixa | Padrão |
|---|---|---|
| Profundidade do LFO no VCO | 0–255 | 128 (zero) |
| Profundidade do ENV-1 no VCO | 0–255 | 128 (zero) |
| Alvo da modulação (VCO-1/VCO-2) | 0–8 | 0 |
| Afinação grossa do VCO-1 | 0–22 | 11 (centro) |
| Afinação fina do VCO-1 | 0–255 | 128 (centro) |
| Forma de onda do OSC-3 | 0–5 | 1 |
| Afinação do OSC-3 | 0–255 | 128 (centro) |

### Misturador (4 fontes, 0–255 cada)
| Fonte | Padrão |
|---|---|
| VCO-1 | 128 |
| VCO-2 | 0 |
| Sub-oscilador / OSC-3 | 0 |
| Ruído | 0 |

Tipo de sub: 0–3 (padrão 0). Tipo de ruído: 0–3 (padrão 1).

## Filtro

| Parâmetro | Faixa | Padrão | Notas |
|---|---|---|---|
| Corte do passa-altas (HPF) | 0–255 | 0 | corta graves abaixo do corte |
| Corte do passa-baixas (VCF) | 0–255 | 255 (aberto) | corta agudos acima do corte |
| Ressonância | 0–255 | 0 | realça a região do corte |
| Inclinação do passa-baixas | 0–5 | 2 (−12 dB/oit) | −24, −18 ou −12 dB por oitava |
| Modulação do corte pelo envelope | 0–255 | 128 (zero) | profundidade |
| Fonte do envelope do filtro | 0–8 | 0 | ENV-1 (+/−), ENV-2 (+/−) e outras |
| Modulação do corte pelo LFO | 0–255 | 128 (zero) | |
| Key follow (tecla → corte) | 0–255 | 128 (centro) | abaixo do centro o corte cai nas notas agudas |
| Sensibilidade à velocidade (filtro) | 0–255 | 0 | |

## Envelopes (ADSR, 0–255 por estágio)

| Envelope | Ataque | Decaimento | Sustain | Release | Uso |
|---|---|---|---|---|---|
| ENV-1 | 0 | 0 | 255 | 0 | filtro |
| ENV-2 | 0 | 0 | 255 | 0 | volume |

Padrão de fábrica: ataque e decaimento em zero, sustain cheio, release zero
(nota sustenta enquanto a tecla está pressionada e corta ao soltar).

Key follow liga/desliga por envelope: ligado, ataque/decaimento/release
alongam nas notas graves e encurtam nas agudas (como instrumento de decaimento).

## Amplificador (VCA)

| Parâmetro | Faixa | Padrão |
|---|---|---|
| Nível | 0–255 | 128 |
| Modulação pelo LFO (tremolo) | 0–255 | 128 (zero) |
| Tonalidade | 0–255 | 128 (centro) |
| Sensibilidade à velocidade | 0–255 | 0 |
| Nível fixo (chave) | 0–1 | 1 (ligado) |

## LFO

| Parâmetro | Faixa | Padrão | Notas |
|---|---|---|---|
| Forma de onda | 0–5 | 0 (seno) | seno, triângulo, serra, quadrada, aleatória 1, aleatória 2 |
| Velocidade | 0–255 | 175 | sincronizável ao tempo |
| Atraso de entrada | 0–255 | 0 | tempo até atingir amplitude máxima |
| Disparo por tecla | 0–1 | 0 | ligado: o ciclo recomeça a cada nota |
| Disparo repetido do envelope | 0–1 | 0 | ligado: o envelope re-dispara a cada ciclo do LFO |
| Variação do LFO | 0–8 | 0 | |
| Profundidade no VCO / VCF / VCA | 0–255 | 128 (zero) | uma por destino |

## Performance

| Parâmetro | Faixa | Padrão | Notas |
|---|---|---|---|
| Portamento (tempo) | 0–255 | 0 | deslize de pitch entre notas |
| Tipo de portamento | 0–1 | 0 | 1 = tempo fixo por salto; 2 = velocidade fixa por salto |
| Legato | 0–1 | 0 | portamento só tocando legato |
| Modo de atribuição | 0–3 | 0 | MONO, UNI (uníssono), POLY-1, POLY-2 |
| Alcance do bend | 0–23 | 2 | semitons |
| Ganho do bend (multiplicador) | 0–3 | 0 | x1, x2, x3, x4 |
| Bend liga/desliga por VCO | 0–1 | 1 | um por oscilador |
| Sensibilidade de bend (VCO / VCF) | 0–255 | 255 | uma por destino |
| Sensibilidade de modulação (VCO / VCF) | 0–255 | 128 | uma por destino |
| Afinação geral | 0–200 | 100 | 430,0–450,0 Hz em passos de 0,1 (440,0 no centro) |
| Transpose | 0–11 | 0 | semitons |
| Tempo | 0–2600 | 880 | 40,0–300,0 BPM (88,0 no padrão) |
| Sincronia de tempo | 0–1 | 0 | trava LFO e delay no tempo |
| Key hold | 0–1 | 0 | segura as notas |
| Deslocamento de oitava | −3…+3 | 0 | botões de oitava do teclado |
| Volume geral | 0–255 | 128 | |

## Envelhecimento analógico (CONDITION + CIRCUIT MOD)

Dois controles que só este plugin tem e que são o coração do caráter dele:

- **CONDITION (0–255, centro 128)**: simula a degradação do circuito analógico
  ao longo de décadas. Abaixo do centro o som fica mais "ideal" e preciso;
  acima, mais quente e impreciso.
- **CIRCUIT MOD (0–255, padrão 0)**: simula o trimpot de calibração da placa.
  Quanto maior, mais diferença de calibração **entre as vozes** — cada voz
  desafina e responde um pouco diferente, dando irregularidade e expressão.
  O ponto zero dele muda conforme o CONDITION.

Para o Reborn: CONDITION vira desafinação global + leve instabilidade;
CIRCUIT MOD vira variação por voz/nota (detune e filtro ligeiramente
diferentes a cada voz).

## Arpejador, scatter, memória de acordes

| Recurso | Parâmetros |
|---|---|
| Arpejador | liga/desliga; modo UP, DOWN, UP&DOWN, RANDOM; alcance 1–4 oitavas; fonte e destino |
| Scatter | 10 tipos; profundidade −5…+5 — remixa o fraseado em tempo real |
| Memória de acordes | liga/desliga; 11 formatos; até 16 notas por acorde (padrão: dó/mi/sol nas vozes 1–3) |

## Sequenciador de passos

- 64 passos × 8 vozes. Por passo e por voz: nota (0–127, padrão 36),
  velocidade (0–127) e gate (0–99, padrão 49) + flag de nota.
- Controles globais: comprimento (0–63, padrão 15), primeiro e último passo,
  escala (0–5), modo de execução (0–5), gate ratio (0–255, padrão 128),
  shuffle (0–255, padrão 128), suavização (0–2).

## Efeitos

### EFFECT (distorção) — 6 tipos
Overdrive, distorção, metal, fuzz, crusher, phaser. Controles: tipo, caráter
(0–255, padrão 128) e nível (0–255, padrão 0).

### DELAY — 6 tipos
Delay, pan-delay, chorus 1, chorus 2, flanger, delay+chorus.
Controles: tipo, tempo (0–255, padrão 128, sincronizável), nível, feedback
(0–255, padrão 120), tempo de tap (0–100, padrão 50), pré-delay, corte de
graves/agudos, amortecimento de graves/agudos com frequência própria.

### Chorus / flanger (detalhes)
Pré-delay (0–80, padrão 20), corte de graves (0–17, padrão 2) e de agudos
(0–14, padrão 13); fonte de LFO interna ou externa, ganho e offset do LFO
externo. Flanger: manual (0–255, padrão 128), ressonância (0–255, padrão 230),
separação estéreo (0–255, padrão 128).

### REVERB — 6 tipos
Ambience, room, hall 1, hall 2, plate, modulation.
Controles: tipo (padrão hall 1), tempo (0–255, padrão 128), nível, pré-delay
(0–100, padrão 20), cortes de graves/agudos, densidade (0–10, padrão 10),
nível direto (0–255, padrão 255).

### MFX (multi-efeito genérico)
Tipo (0–255) + 16 parâmetros livres (0–255) + 2 atribuições (alvo 0–15 com
faixa mínima/máxima) + fonte de LFO externa com ganho/offset.

### Matriz de modulação (patch bay virtual)
14 entradas × 13 saídas. Entradas: LFO (CV, ring, pitch, filter, amp),
cross-mod do OSC-1, sync e ring do OSC-2, entrada externa do OSC-3, gates e
saídas dos 3 envelopes (pitch, filtro, amp). Saídas: CV, gate, LFO e LFO A/B,
saídas dos 3 envelopes, OSC-1 (e sync), OSC-2, OSC-3 e mix.

## Patches e bancos

- **Banco = 64 patches**. Nome de patch com 64 caracteres; cada patch guarda
  avaliação (0–3 estrelas) e nota de texto (até 40 caracteres).
- Formato de banco: `KoaBankFile` v3, modelo `PG-JP8`; registro de patch com
  236 bytes. Dois bancos de usuário acompanham o material: "Jupiter Glide" e
  "Lifeline" — ambos quase vazios (a maioria dos slots traz só os caracteres
  de lugar `$` e `1`).
- Presets de fábrica vivem dentro da DLL (dumps de 2016) — os nomes não são
  legíveis sem rodar o plugin.
- A interface tem gerenciador de patches (vista de detalhes e de lista),
  importação/exportação de banco, envio/recebimento dos 64 patches para o
  SYSTEM-8, undo/redo de edição e busca por texto com ordenação por coluna.

## Famílias de timbre (para a Reborn AI)

O instrumento é famoso por pads brilhantes e abertos, metais encorpados,
cordas e baixos redondos. Como o motor da 303 é mono, cada timbre polifônico
vira **linha** (nota mais grave ou melodia do acorde) + caráter do filtro.

| Família | Receita no plugin | Na 303 (Reborn AI) |
|---|---|---|
| Pad brilhante | 2 osciladores (serra + quadrada), desafinação fina leve, corte alto, ressonância baixa, envelope de filtro suave, chorus 1/2 | SQUARE, cutoff 70–90%, reso 10%, env mod 20%, decay 80%, sem accent, slides longos, delay longo |
| Brass / metais | 2 serras, corte médio, env mod alto, ataque curto, sustain cheio | SAW, cutoff 50–70%, reso 20%, env mod 50%, decay 60%, accent na entrada do acorde, slide curto, delay |
| Cordas suaves | 1 oscilador + chorus, ataque lento, filtro quase aberto | SAW, cutoff 40–60%, reso 10–20%, env mod 20%, decay 80–90%, chorus |
| Baixo redondo | quadrada + sub-oscilador, HPF cortando sub-graves, filtro médio | SQUARE, cutoff 40–60%, reso 15%, env mod 30%, decay 50%, accent leve |
| Solo com portamento | serra, portamento tipo 2, legato, bend x2, LFO lento no VCO | SAW, cutoff 60–80%, slide entre notas, accent nas notas de entrada |
| Efeito metálico | cross-mod alto, sync ligado, ressonância alta | SAW, cutoff 80%+, reso 40–60%, env mod alto, decay curto, accent forte |
| Som "envelhecido" | CONDITION acima do centro + CIRCUIT MOD alto | desafinação por nota + variação de cutoff por nota (pequena, aleatória) |

Regras de tradução (sempre):
- 2 osciladores desafinados → 1 linha com slide + coro/delay por fora.
- PWM do plugin → variar o cutoff ou o env mod ao longo da frase.
- HPF do plugin → cortar o grave do pad (não deixar o filtro fechar demais).
- Slope −12 (padrão do plugin) → o filtro da 303 já é suave; não forçar
  ressonância alta para imitar o brilho — abrir o cutoff.
- CONDITION/CIRCUIT MOD → nunca afinar tudo igual: variar levemente
  desafinação e cutoff entre notas.

## O que o plugin tem e o Reborn ainda não tem (fila de ideias)

1. Segundo oscilador com desafinação fina, sync e cross-mod.
2. Passa-altas antes do passa-baixas + inclinação selecionável (−24/−18/−12).
3. Polifonia 2–8 vozes com variação por voz (CIRCUIT MOD).
4. Chorus / delay / reverb como efeitos do motor (hoje só há delay no estúdio).
5. Arpejador (UP/DOWN/U&D/RND, 1–4 oitavas) + scatter.
6. Sequenciador de passos 64 × 8 vozes com gate e velocidade por passo.
7. CONDITION (envelhecimento global) como parâmetro de timbre.
8. Memória de acordes (1 tecla → acorde de até 16 notas).

## Limites conhecidos (só rodando no Windows se confirma)

- Nomes e som dos presets de fábrica; mapeamento do corte em Hz; se a
  ressonância auto-oscila; som exato de CONDITION/CIRCUIT MOD, cross-mod,
  sync, chorus 1 vs 2 e reverb plate/modulation; CPU por voz; conteúdo dos
  3 blobs `Code8_*.Dat` (motor de som cifrado, só o plugin decodifica).

## Relacionadas

- `manuais-roland` — manuais Roland.
- `ia-synth-analog-poly` — receita na 303.
- `reborn-timbres` — timbres.
