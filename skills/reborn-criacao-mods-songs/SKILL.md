---
name: reborn-criacao-mods-songs
description: "A skill mestra de criar mods .rbm e demos .rbs do jeito que o dono quer — todas as informações e todas as solicitações num só lugar. Criada por ordem do dono (09/12/2026 01:23, Regra de Ouro) e REESCRITA por ordem dele (09/12/2026 19:40): \"criar uma skill com todas as informações e…"
---

# Criação de mods e songs — Reborn 338 (a skill consolidada)

**A skill mestra de criar mods `.rbm` e demos `.rbs` do jeito que o dono quer — todas as informações e todas as solicitações num só lugar.** Criada por ordem do dono (09/12/2026 01:23, Regra de Ouro) e REESCRITA por ordem dele (09/12/2026 19:40): "criar uma skill com todas as informações e solicitação, reescrever e adicionar a skill de mods e estilos para criar os mods e música rbs". ("Moda" = mods.)

Decisão de formato (registrada): UMA skill só, não várias. O problema que ela resolve é justamente o de caçar as regras em 6 skills e em dezenas de mensagens: aqui estão TODAS as regras acionáveis — mapa de slots, slot correto, harmonia, volume, sem repetição, especificações por estilo, slots duplos, covers/nomes, demo RBS, fluxo de trabalho e fontes de samples. A teoria profunda continua nas sub-skills do mesmo ramo e NÃO é duplicada aqui: esta skill diz O QUE fazer e COMO verificar; a sub-skill diz POR QUE.

## Como usar esta skill (ordem de leitura)

1. **Lê esta skill primeiro, do início ao fim.** Ela é o roteiro completo e o checklist.
2. Depois lê a sub-skill do passo que vais executar (a lista abaixo). Não pula a leitura da sub-skill para trocar sample por harmonia ou por volume: o critério de "combina / não combina" vive lá.
3. Ouve a demo RBS do mod antes de abrir qualquer arquivo. A demo é o teste; a análise do arquivo só confirma o que o ouvido já achou.

## As sub-skills (ler antes do passo; não duplicadas aqui)

- `reborn-samples` — tipos de sample, faixas de frequência, regras de harmonia dentro do mod, como analisar um mod. É a base.
- `reborn-teoria-musical` — escalas e modos, acordes e progressões, harmonia, melodia, ritmo, estrutura de track, tonalidade do kit.
- `reborn-musica-eletronica` — síntese, sound design (kicks, basses, leads, pads, efeitos), basslines, breaks, automação e mixagem para pista.
- `reborn-psicologia-musical` — tensão e liberação, arco de energia, expectativa, drops, euforia, psicologia da repetição: QUANDO e POR QUE usar cada som.
- `ia-estilos` — o resumo por estilo (BPM, baixo, bumbo, 303) e a seção "Baixo arrasador" (sub + reese).
- `ia-techno` — Techno aprofundado (Detroit, Berlin, minimal, dub, industrial, acid; harmonização por slot).
- `ia-hard-techno` — Hard Techno aprofundado (hard techno, schranz, hardgroove, industrial hard techno, hardcore/gabber; o kick como baixo + rumble; harmonização por slot).
- `ia-drum-and-bass` — Drum and Bass aprofundado (14 subestilos dos 250 mods DnB; sound design de sub/reese/break; harmonia por subestilo; checklist por slot).

## Especificações do dono (valem para TODO mod e TODA demo — inegociáveis)

- **303 GRAVE nas demos:** o baixo do 303 é profundo e grave, nunca fino e agudo. Uma 303 fina e aguda numa demo é defeito e volta para correção.
- **Duração de 5 a 7 minutos por demo song.**
- **Hard techno: 159 a 160 BPM.** DnB: dentro do padrão (170 a 176; jungle clássico 160 a 170), VARIANDO entre as demos. Não fixar um só BPM para todas.
- **O ouvido do dono é o QC final.** Nada por metadados afirma que algo "soa bem" ou "soa mal": isso só ele julga, ouvindo a demo. A análise do arquivo só confirma o que o ouvido já achou.
- Fonte: `~/workspace/tools/mods-o dono-matic/demo-specs-o dono.md` (ordem do dono, 09/12/2026 01:24).

## 1. O mapa dos 46 slots e a regra do SLOT CORRETO

O mod `.rbm` tem 46 slots: 1 Startup + 24 da TR808 + 21 da TR909. A lista exata é a constante `SLOTS` em `~/workspace/tools/mods-o dono-matic/build_mods.py`, e o loader está em `crates/orb-engine/src/samples.rs`. O mapa abaixo É a constante, transcrita para esta skill não depender de abrir o arquivo.

### Startup (1 slot)

| Slot | Tipo esperado |
|---|---|
| `Startup.aif` | startup — sample curto de até 0,5 s, representativo do caráter do kit, nunca um loop nem um som longo |

### TR808 (24 slots)

| Slot | Tipo esperado | Slot | Tipo esperado |
|---|---|---|---|
| `TR808BD.aif` | kick | `TR808N1.aif` | other (curinga) |
| `TR808CB.aif` | cowbell | `TR808N2.aif` | other (curinga) |
| `TR808CH.aif` | hihat fechado | `TR808N3.aif` | percussão |
| `TR808CL.aif` | percussão (duplo com RS) | `TR808N4.aif` | percussão |
| `TR808CP.aif` | clap (duplo com MA) | `TR808OH.aif` | hihat aberto |
| `TR808CY.aif` | prato (cymbal) | `TR808RS.aif` | rim (duplo com CL) |
| `TR808HC.aif` | clap (duplo com HT) | `TR808SD1.aif` a `TR808SD5.aif` | snares |
| `TR808HT.aif` | tom alto (duplo com HC) | | |
| `TR808LC.aif` | percussão (duplo com LT) — 2º som: riff/stab/industrial | | |
| `TR808LT.aif` | tom baixo (duplo com LC) | | |
| `TR808MA.aif` | percussão (duplo com CP) — 2º som: riff/stab/industrial | | |
| `TR808MC.aif` | percussão (duplo com MT) — 2º som: riff/stab/industrial | | |
| `TR808MT.aif` | tom médio (duplo com MC) | | |

### TR909 (21 slots)

| Slot | Tipo esperado | Slot | Tipo esperado |
|---|---|---|---|
| `TR909BD1.aif` a `TR909BD4.aif` | kicks (4, distintos; a demo escolhe por `bass_tune >> 5`) | `TR909OHH.aif` | hihat aberto |
| `TR909CCY.aif` | crash | `TR909RCY.aif` | ride |
| `TR909CHH.aif` | hihat fechado | `TR909RS.aif` | rim |
| `TR909HC.aif` | clap | `TR909SD1.aif` a `TR909SD5.aif` | snares |
| `TR909HT.aif`, `TR909LT.aif`, `TR909MT.aif` | toms | `TR909SDN1.aif` a `TR909SDN3.aif` | snares com ruído |

### Regra do SLOT CORRETO (ordem do dono, 09/12/2026 19:39)

- **Cada sample vai para o slot certo para o tipo de som dele.** Ver os tipos de sons e onde eles estão, e colocar cada sample no lugar correto. Kick no slot de kick, snare no slot de snare, tom no slot de tom, hat no slot de hat, riff/industrial só nos 5 slots duplos (ver "Os 5 slots duplos" acima e §3).
- **Sample no lugar errado é defeito e vai para correção**, mesmo que o sample seja bom: um riff de bassline no slot de tom, ou um tom no slot de snare, é erro de montagem e a demo denuncia.
- **Como verificar:** confere cada sample contra o mapa acima (tipo de som no slot é o tipo que o slot espera?). Regista cada erro com slot atual → slot correto, e propõe a correção: mover o sample para o slot certo, ou trocar por um sample do tipo certo para aquele slot (mesma tonalidade, mesmo estilo, limpo, teto −6 dBFS).
- **Slots curinga (`other`, `startup`) aceitam intrusos de estilo:** na frente Black Tie, 121 one-shots de outros estilos estavam todos em slots curinga e foram mantidos — um clap 707 num slot curinga é diferença sutil de caráter, não conflito de estilo. O que não pode é intruso no NÚCLEO do kit (kick, snare, sub, hats, toms).
- **Nomes são rótulos, não descrição:** `Bass Crush`, `Bass Volcano` e `Bass Rocket` tinham 0 samples de bass; `Acid Device`, `Acid War` e `Acid Sword` tinham 0 synth. O nome nunca prometeu conteúdo — verifica o slot, não o nome do mod.

### Os 5 slots duplos

- São 5 botões que cabem dois sons, todos na 808: **LT com LC, MT com MC, HT com HC, RS com CL, CP com MA**. O primeiro som é o de bateria; o segundo som (LC, MC, HC, CL, MA) é onde entram os não-bateria: riffs de bassline synth, stabs, sons industriais e efeitos curtos.
- **Os dois sons do mesmo botão precisam combinar em tonalidade e estilo**, porque o músico pode disparar um ou outro no mesmo lugar do pattern. Riff desafinado com o tom do mesmo botão é dissonância garantida.
- **Riff tem no máximo 4 segundos.** Loop longo não cabe no slot e não é one-shot.
- **O que entra nos duplos por estilo (ver §3):** hard techno — riffs de bassline synth distorcida, curta e na tonalidade do sub; DnB — reese curto, stab de synth ou som industrial seco, sempre com low-cut perto de 90 Hz.

## 2. Escolher o estilo, o BPM e a tonalidade do kit

- Escolhe o estilo e o BPM em `ia-estilos` antes de qualquer som. O estilo define o papel do baixo, do bumbo e da 303, e o mod precisa servir a esse estilo, não o contrário. Um subestilo por mod: hard techno com kick de hardgroove e lead de hardstyle é mistura de três mundos.
- Escolhe a nota raiz antes de montar o kit. Prefere Fá, Sol, Lá e Dó para pista escura; evita Mi bemol para baixo (o sub some no sistema de som) e Si para cima (o baixo perde peso). Detalhe em `reborn-teoria-musical` §8.
- Escolhe o modo depois da raiz. Hard techno vai para Eólio ou Frígio; DnB vai para Eólio ou Dórico; house vai para Jônio ou Mixolídio; trance melódico vai para Jônio ou Lídio. Um modo por track e uma tonalidade por mod e por demo.
- Escreve a escala completa com as notas. Tudo o que o mod e a demo usarem de melódico sai desta lista; nota fora da lista precisa de motivo escrito.
- Afina o sub e o kick na nota raiz (ou na sua oitava). Só depois afina os synths, riffs e pads pela mesma raiz. A afinação de referência do kit é o sub e o kick (`reborn-samples` D-3).

### Especificações por estilo (resumo — o detalhe vive em `ia-estilos` + `ia-techno` / `ia-hard-techno` / `ia-drum-and-bass`)

| Estilo | BPM | Baixo | Bumbo | 303 | O que entra no kit |
|---|---|---|---|---|---|
| Hard Techno | 140–160 (demos 159–160) | distorcido, notas curtas e agressivas por cima do sub limpo | 4 no chão distorcido, kick como baixo + rumble | linhas ácidas e rápidas por cima, GRAVE | Kick distorcido + rumble, reese, hats em semicolcheias, clap no 2 e 4, industrial como acento. Subestilos: hard techno moderno, schranz, hardgroove, industrial hard techno, hardcore/gabber. Hardstyle é vizinho, NÃO é techno (reverse-bass + leads eufóricos não entram). |
| Drum and Bass | 170–180 (demos 170–176 variando; jungle 160–170) | sub grave longo, poucas notas + reese como mid bass | break quebrado (não 4 no chão), kick seco e sincopado | rara; quando entra, linha curta e agressiva | Sub longo, reese, break picotado, snare seca e presente, hats, riffs nos duplos (reese curto, stab, industrial seco, low-cut ~90 Hz). 14 subestilos nos 250 mods: Jungle 60, Liquid 30, Neurofunk 30, Ragga Jungle 20, Jump Up 20, Rollers 20, Dancefloor 15, Deep 15, Halftime 10, Techstep 10, Darkstep 5, Drumfunk 5, Atmospheric 5, Hardstep 5. |
| Techno / Minimal | 125–140 | nota única repetida (off-beat) ou linha mínima | 4 no chão, pesado | textura/efeito, poucas notas, muito filtro | Kick pesado, baixo mínimo, pouco industrial, nada de lead melódico. Subestilos: Detroit, Berlin, minimal, dub, industrial, acid. |
| Acid House / Acid Techno | 120–135 | a própria 303 | 4 no chão, redondo | protagonista, slides longos, ressonância alta, cutoff subindo | 303 como baixo e melodia; hats discretos. |
| House / Deep House | 120–126 | notas longas e redondas, poucas notas por compasso | 4 no chão + clap no 2 e 4 | apoio, linhas curtas e discretas | Samples suaves e quentes; nada distorcido. |
| Tech House | 122–128 | groove repetitivo, notas curtas e sincopadas | 4 no chão, hats abertos no contratempo | riffs curtos e percussivos | Groove e percussão rolante. |
| Trance / Goa | 135–150 | sequência corrida de semicolcheias (off-beat, "rolling bass") | 4 no chão | linhas rápidas e hipnóticas, arpejo | Pads como colchão, afinados com o baixo. |
| Electro | 110–130 | linhas funk com slides e acentos marcados | padrão eletro sincopado | linhas melódicas com slides | Baixo funk, hats e percussão eletro. |

- **Baixo arrasador (sub + reese):** duas camadas. (1) Sub: seno limpo e mono nas notas graves, high-cut ~125 Hz, ducking sob o bumbo. (2) Mid bass: reese (duas ou mais serras desafinadas, ±25–38 cents, batimento que acelera quando a nota sobe), filtro notch varrendo (200 Hz–2 kHz), glide 100–300 ms, voz mono, distorção só nos médios, low-cut ~90 Hz. No hard techno (159–160 BPM): o sub dá o peso, o reese dá o movimento rolante e rosnado, a 303 fica ácida por cima. Detalhe em `ia-estilos`, seção "Baixo arrasador".

## 3. Montar o kit de 46 slots (ordem de montagem)

- **Monta primeiro o trio kick, snare e sub.** Se o trio não soa bem sozinho, nenhum synth salva o mod. O trio é o teste: ouve só os três por 16 compassos e decide se o mod tem centro.
- **Depois entram hats e percussão:** hihat fechado marcando as semicolcheias, aberto no contratempo, percussão preenchendo os buracos entre kick e snare sem roubar o grave.
- **Depois o baixo de caráter:** reese ou 303, afinado na nota raiz do kit, com low-cut perto de 90 Hz quando for mid bass para não brigar com o sub.
- **Por último os riffs e efeitos, só nos 5 slots duplos** (LT com LC, MT com MC, HT com HC, RS com CL, CP com MA): riffs de bassline synth, stabs, sons industriais e efeitos curtos, com no máximo 4 segundos por riff, na tonalidade do sub e do kick do mesmo botão. Os dois sons do mesmo botão precisam combinar em tonalidade e estilo.
- **Por último o lead e o pad, se o estilo pedir:** um lead por mod, pad afinado com o baixo, os dois em papéis diferentes.
- **Coerência de estilo:** todos os samples pertencem ao estilo declarado do mod. Kick distorcido de hard techno com snare acústica de jazz, ou sub de DnB com hats de house, deixam o mod sem identidade.
- **Regras dos kicks:** os 5 slots de kick (808 BD + 909 BD1 a BD4) precisam ter o mesmo caráter de estilo e afinação compatível. Nas snares (13 slots) não precisa preencher todos com snares diferentes; variações sutis soam mais coesas que 13 snares sem relação. Startup é sample curto de até 0,5 s e representativo do caráter do kit.
- **Lembra o que o mod é:** um kit de bateria de 46 slots. No hard techno, o baixo e a melodia vêm da 303 e do arranjo da música, não do mod. Na frente Black Tie, os 200 mods tinham 18 samples de bass e 120 de synth em 9.016 samples, e isso é o caráter do estilo, não defeito. Mods com baixo melódico e riffs de synth são outra frente (rebuild com pool de bass/synth nos slots duplos e `other`), não correção.

## 4. Regras de volume: teto, clipping e volume igual

### Teto de −6 dBFS por sample

- Cada sample tem pico máximo de −6 dBFS, com ganho igual a min(1.0, 16384 dividido pelo pico). Sample que já está abaixo de −6 dBFS não é tocado, e o ganho nunca amplifica.
- Mede o pico de origem de cada sample antes de aplicar o ganho. O pico final tem que ser no máximo 16.384 em todos os samples do mod.
- Samples baixos na origem (abaixo de −12 dBFS) não são erro do mod: é som baixo na origem, e o ganho nunca amplifica, então continuam baixos. Na frente Black Tie eram 19 slots de 2 arquivos de origem. Não trocar por isso.
- Slots com pico 32.767 (1 LSB abaixo da escala cheia) são limítrofes: 474 no banco Black Tie. Não foram trocados (ver Decide D-6). Só o ouvido (ou análise de flat-top) decide se é clipagem leve ou só um sample alto normalizado.

### Sample clipado na origem PRECISA ser trocado

- Marca como clipado na origem todo sample com pico em 0 dBFS (32.768 em 16 bits). **Esse sample vai para TROCA, não para ajuste de ganho: abaixar o ganho deixa o sample mais baixo, mas a distorção gravada continua lá.**
- Na frente Black Tie, a contagem verdadeira foi 885 slots clipados na origem em 9.200 slots (9,6%), e só 1 mod tinha 0 clipados. O inventário inicial achou só 197 porque o `rebuild-report.json` cobria só 51 dos 200 mods: 197 era um piso, não o total. **Mede sempre o banco inteiro antes de afirmar um total.**
- Critério de reposição, nesta ordem (usado na correção Black Tie, 192 trocas em 27 mods, 0 falhas): mesmo slot e mesma categoria de slot; mesmo tipo inferido do nome do sample antigo (snare vira snare, tom vira tom, kick-rumble vira kick-rumble); origem do estilo do mod; pico de origem menor ou igual a 32.766 (limpo) e maior ou igual a 16.384 (cai exatamente no teto após o ganho); não estar já no mod (sem repetição dentro do mod); preferência por nome com token distintivo em comum com o antigo, desempate por pico maior.
- Se não houver substituto do mesmo subtipo, o som certo do slot vale mais que o subtipo do nome: na correção Black Tie houve 1 fallback assim (`Raw Explosion`, `TR909SD3`: entrou uma snare de verdade no lugar de um snare-percussão).
- Registra cada troca com slot, sample antigo, sample novo, pico de origem do novo e ganho aplicado, e o motivo (sempre `clipado_na_origem`). Correção sem motivo registrado não entra no mod.
- Se o `.rbm` estiver truncado (o cabeçalho CAT declara um tamanho maior que o arquivo em disco), refaz a correção a partir do original intacto em `staging/`, nunca do arquivo truncado. Na frente Black Tie, o passe de correção de 09/12 02:53 truncou 4 mods (Pressure Wave, Psycho Avalanche, Psycho Storm, Pulse Volcano); os 4 foram refeitos a partir de `staging/` com rebuild mais trocas e revalidados.

### NÃO pode estourar (ordem do dono, 09/12/2026 19:39)

- **Os mods não podem sair estourando (clipping).** o dono notou que todos ou quase todos os mods DnB estouram. Mede o pico de cada sample E do mod como um todo (a soma dos sons no mesmo instante é o pico da música; se cada um já está perto do teto, a soma clipa).
- O teto por sample existe para isso, mas não basta: sample clipado na origem precisa ser trocado, e sample só alto demais abaixa para o teto. Depois do teto, confere o render da demo: clip de 0,01 a 0,06% das amostras (transientes) é inaudível; acima disso, volta ao mod e cobra o trio kick, snare e sub.

### Volume IGUAL ao dos mods Rebirth e da comunidade (ordem do dono, 09/12/2026 19:39)

- **O volume dos samples dos mods novos/corrigidos tem que ficar IGUAL ao volume dos samples dos mods Rebirth (originais) e dos mods da comunidade.** Nem mais alto, nem mais baixo.
- Como medir: mede o pico e o RMS dos samples dos mods Rebirth e da comunidade (o conjunto de referência) e usa esse nível como referência; equaliza os samples dos mods novos/corrigidos para o mesmo nível de referência, sempre respeitando o teto de −6 dBFS (o teto é o limite máximo; a equalização é o nível-alvo dentro do teto).
- **Medição feita nos DnB (09/12/2026 19:49, relatório `dnb-harmonia-relatorio.md`): o RMS do DnB JÁ É IGUAL ao dos clássicos; recomendação de +1,5 dB no pico. NÃO igualar os mods 1.x (masters quentes).** Ou seja: equalizar não é subir tudo — é medir primeiro e só corrigir o que está fora da referência.
- A frente de análise Orbit/PBE + techno (plano item 24) compara o volume dos mods analisados com os Rebirth/comunidade e registra a diferença — usa essa medição como referência antes de equalizar um lote. Referência boa medida lá: Trancer, com kick em 16.417 (exatamente o teto).

### NÃO repetir samples entre os mods (ordem do dono, 09/12/2026 19:39)

- **Nenhum sample pode se repetir entre os mods de um lote.** o dono notou que vários mods DnB estão com os MESMOS samples. Cada mod tem samples únicos.
- Como verificar: confere por hash de conteúdo do AIFF em todo o lote (não só dentro do mod). Sample duplicado entre dois mods vai para troca num deles: substituto único, mesmo tipo, mesma tonalidade, mesmo estilo, limpo, teto −6 dBFS.
- Dentro do mod, a regra já valia: substituto não pode estar já no mod. A regra nova estende a unicidade para o lote inteiro.
- Na frente Black Tie, 1.909 samples de origem distintos serviam 9.016 slots (reutilização média de 4,72 mods por sample); os mais reutilizados são toms (17 mods cada). Reutilização de toms e percussão entre mods antigos existe e não é o alvo desta regra — o alvo é o lote novo/corrigido (DnB e Black Tie), onde cada mod tem que ter os seus samples.

## 5. Regras de harmonia (o que faz os sons combinarem)

- **Separa as frequências antes de qualquer outra coisa.** Kick e sub nunca ocupam a mesma faixa ao mesmo tempo: sub limpo em 30 a 90 Hz, mid bass com low-cut perto de 90 Hz, kick com o corpo em 40 a 120 Hz. Quando dois sons graves tocam juntos, um deles perde ou os dois somem.
- **Afina synth e bass na mesma tonalidade.** Riff, lead, pad e reese precisam compartilhar a nota raiz do kit. O reese usa serras desafinadas de propósito, de 25 a 38 cents para cada lado, e esse batimento é o caráter dele; desafinação fora dessa faixa vira desafinação de verdade.
- **Mantém o grave mono abaixo de 200 Hz.** Kick, sub e reese em mono; estéreo só acima de 200 Hz, nos hats, pads e efeitos. Grave estéreo some em mono e em pista.
- **Respeita a coerência de estilo dentro do mod.** Não mistura samples de estilos incompatíveis no mesmo kit: kick distorcido de hard techno com snare acústica de jazz, ou sub de DnB com hats de house, deixam o mod sem identidade. Cada estilo tem seu kit, e a demo RBS revela a mistura na primeira audição.
- **Dá um papel para cada sample e cobra esse papel na demo.** Kick pulsa, snare responde, hats marcam o tempo, bass dá o peso, synth dá a melodia. Sample sem papel claro é sample sobrando, e mod com sample sobrando soa aleatório.
- **Um lead por mod; dois leads desafinados entre si viram dissonância.** Um crash por mod basta; dois crashes diferentes brigam. Clap e snare no mesmo mod precisam ter caráter diferente, senão um engole o outro.
- **O que deixa um mod aleatório ou dissonante:** kick e bass na mesma faixa; synth desafinado com o resto do kit (o defeito mais audível, e o primeiro que a demo denuncia); mistura de estilos incompatíveis; samples clipados na origem; slots duplos com sons que não fazem sentido juntos; excesso de sons na mesma faixa; falta de um som de referência (mod sem kick forte, sem sub ou sem snare definida não tem centro, e a demo soa vazia mesmo com 46 samples).
- **Verificação por slot (checklist):** cada slot tem critério de "combina / não combina" e o que trocar quando não combina — o checklist detalhado por estilo vive em `ia-techno` §6, `ia-hard-techno` §6 e `ia-drum-and-bass` (checklist por slot). Lê o checklist do estilo antes de trocar qualquer sample por harmonia.
- **Metadados verificam:** pico e teto, tipo de sample por slot, origem por estilo, duração de riff (máx. 4 s), duração de Startup (máx. 0,5 s). **Metadados NÃO verificam:** afinação (pitch) dos synths, riffs e industriais contra a tonalidade do kick/sub; se dois sons combinam de ouvido; se um substituto tem o mesmo caráter do antigo; o peso relativo entre os 5 kicks e contra o sub. Nada por metadados afirma que algo "soa bem" — isso só o ouvido (o dono) julga.

## 6. Covers, nomes e descrições dos mods

- **Black Tie (200 mods hard techno):** nome `Black Tie - <nome>` no arquivo, no nome INFO interno e na descrição. Cover 1024×1024: cartoon/avatar de um homem de gravata preta (black tie), com "Black Tie" e o nome do mod escritos na capa. Cada mod tem a sua cover.
- **DnB - Black Tie (250 mods):** nome `DnB - Black Tie <Subestilo> <Nome>` (ex.: `DnB - Black Tie Jungle Fire`). Descrição: `DnB - Black Tie kit NNN/450. 46 samples: 11 Drum and Bass one-shots, bassline synth riffs on the dual-sound 808 buttons, and drums from the Drive DnB packs. Peak ceiling -6 dBFS.` (N é o número do kit no total de 450 mods: 200 Black Tie + 250 DnB.) Cover com o nome do mod, no mesmo padrão visual dos Black Tie.
- **Descrição do mod.toml:** nome, versão `1.0.0`, descrição (acima), `web = "https://github.com/esaaraujo-lab/rb-mods"`, lista de 46 arquivos.
- **Não inventa nome de mod que já existe:** confere o nome contra o `rb-mods` antes de criar (o build do DnB afirma que nenhum nome novo colide com os `Black Tie - ...` existentes).

## 7. Criar a demo RBS

- Ferramenta: `~/workspace/src/Reborn-338-mesclar-rbs/tools/rbs.py` (`build SPEC.json OUT` sobre o template `tests/songs/shipped/Silent Default Song.rbs`, RB40 4.2, stdlib only). Gerador do lote 1: `~/workspace/tools/mods-o dono-matic/gen_demos_lote1.py` (determinístico: seed `1000 + índice do mod`, mesmo mod, mesma demo).
- O mod entra pelo nome. O `.rbs` referencia o mod em `GLOB.mod_name` (string de 65 bytes) com o nome INFO do `.rbm` (conferir com `rbm.py info` por mod). O motor resolve o mod pelo nome, ignorando maiúsculas. Os samples do mod substituem os sons de 808/909: a demo toca os samples do mod, não um kit genérico.
- O kick 909 do mod é escolhido por `bass_tune >> 5` (BD1 tune 0 a 31, BD2 32 a 63, BD3 64 a 95, BD4 96 a 127). Roda os 4 kicks entre as demos (tune 16/48/80/112); os 4 são arquivos distintos em cada mod.
- Os slots duplos 808 entram por automação de track nos seletores (`low_tom_selector`, `rim_shot_selector`), só nos compassos do pattern industrial. Nos 20 do lote 1, o segundo som é percussão ou industrial conforme o mod.
- Loop da demo inteira ligado (`song_mode=1`, `loop=1`, `loop_start=0`, `loop_end=total_de_compassos*768`). Com loop desligado o motor toca até o compasso 999 repetindo o último pattern; o loop cobre a demo inteira e ela recomeça no fim (DJ-friendly). A duração de uma passada é `compassos × 240 / BPM`.
- USRI: título `Demo - <mod>`, texto com mod, BPM, compassos, estrutura e raiz, `web_page` = `https://github.com/esaaraujo-lab/rb-mods`.
- `rbs.py` não conhece o chunk SMPL do fork: as demos usam só 303/808/909 clássicos, então o `rbs.py` basta; o loader Rust (`crates/rbs/src/lib.rs`, `Song::parse`, usado pelo `orb`) trata o SMPL e valida as demos.
- Nome do arquivo: `Demo - <mod>.rbs`. Destino: `songs/Black Tie Demos/` no repo `rb-songs` (decisão do dono: "dentro da pasta Black Tie Demos").

### O template da demo: intro, build, drop, breakdown, drop 2, outro

- Estrutura (psicologia-musical D-1/D-3/D-4, teoria-musical §7/§9): intro, build, primeiro drop, breakdown, segundo build, segundo drop (o pico, com elemento novo), outro. A ordem nunca muda; o que muda é a duração de cada parte.
- Variantes de tamanho do lote 1, todas de 5 a 7 minutos:

| Variante | intro | build1 | drop1 | break | build2 | drop2 | outro | Total |
|---|---|---|---|---|---|---|---|---|
| V208 | 16 | 16 | 56 | 16 | 16 | 72 | 16 | 208 (5:12 a 5:14) |
| V224 | 16 | 16 | 64 | 16 | 16 | 80 | 16 | 224 (5:36 a 5:38) |
| V240 | 24 | 16 | 64 | 24 | 16 | 80 | 16 | 240 (6:00 a 6:02) |

- 303 grave (inegociável). 303_1 é o motivo acid (pergunta e resposta em blocos de 4 compassos, motivo repetido 3 vezes e variado na 4a); 303_2 é o sub em pedal na tônica (notas longas, off-beat nos drops). Notas de 0 a 10 semitons a partir da raiz; a raiz é realizada pelo `tune` (F1=20, G1=28, A1=36, C2=64; nota 0 é C2 a tune 64). Cutoff contido (40 na intro, 80 a 86 no build, 72 a 80 nos drops, 40 no outro, automatizado por track), ressonância 60 a 92, serra na 303_1 e quadrada na 303_2 (sub), decay 100/127.
- Bateria. 909 é kick em 4 no chão mais clap/snare no 2 e 4, CHH em semicolcheias, OHH no contratempo, crash nas viradas e ride no drop 2. 808 é toms, rim, cowbell, prato e acentos industriais (slots duplos). Fill de 1 compasso no fim de cada drop e build. Breakdown sem kick (só CHH e clap). Outro desmonta até só o kick.
- Mix v3 (medido no render): master 100, canais por seção (909 95 a 110 nos drops, 303_1 88 a 102, 303_2 78 a 90, 808 82 a 97), delay 4 passos, modo 16ths, feedback 55 a 75, dist 45, comp 55, PCF off. A v1 do mix clipava 14% das amostras (25% no drop 2); a v2 ficou baixa demais (RMS 0,12); a v3 é o equilíbrio.
- Por mod, o que muda: estilo vira raiz e modo (frígio é ameaçador, eólio é sério, dórico é groovy); BPM 159 ou 160 (hard techno) ou 170 a 176 variando (DnB); variante; kick 909 (BD1 a BD4); motivo 303 (seed); slots duplos industriais do mod.
- O pico de euforia fica no segundo drop, nunca no primeiro: o primeiro drop entrega energia, o segundo entrega a emoção. A surpresa guardada (riff dos slots duplos, 303 grave, industrial de caráter) entra no build do segundo drop ou no segundo drop, nunca antes. Mostrar tudo no primeiro drop tira o motivo do segundo.

### Validar a demo: 20/20 com prova de áudio

- Por demo, duas checagens independentes, e as duas têm que passar:
  1. `rbs.py check` (parse mais rebuild byte-idêntico do modelo RB40).
  2. `orb info --json --mod-dir <pasta-dos-mods>` (loader Rust `crates/rbs`, `Song::parse`): confere `format=rbs`, `version=4.2`, `mode=song`, `loop_on=true`, `loop_bars` igual aos compassos da demo, `tempo_bpm` igual a 159 ou 160 (hard techno) ou 170 a 176 (DnB), e `mod_resolution=file` com o `.rbm` certo.
- Prova de áudio por amostragem: `orb render` do loop inteiro com o mod. No lote 1, Acid Device (160 BPM, 224 bars) rendeu WAV de 336,0 s exatos e Final Comet (159 BPM, 208 bars) rendeu 313,96 s exatos, com o arco medido (RMS por 10 s): intro 0,18, build 0,54, drop 1 0,34, breakdown 0,05, build 2 0,25 a 0,54, drop 2 0,37 (pico, mais alto que o drop 1), outro 0,18. Clip de 0,01 a 0,06% das amostras (transientes, inaudível) e no máximo 0,21% no drop 2 do Final Comet.
- O que a validação NÃO prova: audição humana (o dono ouve e decide se a demo levanta a pista) e abertura no app/standalone. O render prova que o motor toca a demo inteira com o mod certo; o ouvido prova o resto.
- Lote 1: 20 de 20 demos validadas, em `~/workspace/tools/mods-o dono-matic/demos/` com o detalhe por demo em `lote1-validacao.json`. Todas hard techno, mods com 0 flags `clipado_na_origem`.

### Lotes e escala: do primeiro lote aos 200 (e aos 250 DnB)

- Primeiro lote de 20, depois os 176 restantes. Gera o lote, valida 20/20, ouve, e só então escala: se o dono pedir mudança de template (drop mais longo, outro motivo), muda-se o gerador e regenera-se tudo, porque as demos são derivadas, não peças únicas.
- Dos 176 restantes, 145 já estão mapeados como limpos; os 51 com flag `clipado_na_origem` dependem da frente de correção: demo só depois do mod corrigido, senão a demo mostra o defeito.
- Custo por lote de 20: cerca de 2 minutos de geração mais `orb info`; o gargalo é o render de conferência (cerca de 12 s por demo, só por amostragem).
- DnB precisa de um `plan_dnb` antes do lote DnB. O lote 1 é só hard techno; os mods DnB usam outro template (break quebrado, sub longo, 303 rara e curta, BPM 170 a 176 variando).
- Para 200 demos, varia também a densidade do motivo e os fills por estilo, senão 200 demos com o mesmo esqueleto soam iguais. O gerador já aceita isso: é só ampliar a tabela. O lote 1 usa 4 raízes vezes 3 modos.

## 8. Fluxo de trabalho: do mod novo à demo validada (e da correção ao merge)

- **Criar um mod novo:** escolhe estilo e subestilo (§2) → escolhe raiz e modo → monta o kit na ordem do §3 → mede pico e aplica o teto (§4) → verifica slot correto (§1) e harmonia (§5) → verifica sem repetição (§4) → verifica volume igual (§4) → rebuild com `orb mod pack` → recrypt → valida (`orb mod unpack`: 46 AIFFs + `mod.toml`, pico máximo 16.384, zero clipados) → cria a demo (§7) → valida a demo → ouvido do dono.
- **Corrigir um mod existente:** ouve a demo e anota o que soa errado antes de abrir qualquer arquivo → análise programática (pico, slot, tonalidade, duplicata, volume) → troca SÓ os samples sinalizados (mesmo slot/tipo, mesma tonalidade, mesmo estilo, limpo, teto −6 dBFS, sem repetir) → rebuild → recrypt → valida → commita num branch (ex.: `blacktie-harmonia-v2`, `dnb-harmonia-v2`) → revisão independente → merge → deploy → ouvido do dono. **Nunca commita correção direto no main; nunca faz merge sem revisão independente.**
- **Não recria o mod do zero para corrigir:** troca só os slots sinalizados. Os demais slots mantêm os AIFFs já corrigidos.
- **Iterar até finalizar cada passo (ordem do dono, 09/12/2026 19:42):** não parar no primeiro resultado. Cada passo (análise → troca → rebuild → validação → revisão → merge → ouvido) é iterado até estar FINALIZADO, com foco só no projeto. Se a validação reprovar, volta ao passo que falhou e itera; se a revisão devolver, corrige e itera; se o ouvido do dono reprovar, volta à análise com o que ele ouviu.
- **Em clone parcial do `rb-mods`, NUNCA usa `git add -A` / `git add .` / `git commit -a`:** commita com os comandos cirúrgicos do padrão (`git mktree --missing` + `commit-tree` + `update-ref` quando preciso) e push com `-c pack.window=0 -c pack.compression=0` quando preciso.
- **Antes de trabalho pesado de CPU, confere `ps`/`uptime`:** as gates dos plugins e outras frentes dividem a VM; não roda análise pesada em paralelo com as gates se a carga estiver alta.

## 9. Fontes de samples (de onde tirar substitutos)

- **Pools existentes:** `~/workspace/tools/mods-o dono-matic/` (cache de AIFFs do Black Tie, pools de build, `aiff-cache/` com os AIFFs distintos medidos) e `~/workspace/src/reborn-338-samples` (repo `esaaraujo-lab/reborn-338-samples`: hard-techno, techno, 707, schranz, acid, electro, house, drum-and-bass).
- **Pasta DnB do Drive:** pasta `dnb`, id `1EKQTXlZlrqcS_WmbpdPzPOUZUjORdUDz` (Shared Drive; acesso com `supportsAllDrives=true` e `includeItemsFromAllDrives=true`). o dono descompactou quase todos os samples lá para usar como fonte de substitutos DnB únicos e limpos. **Antes de usar um sample do Drive, verifica se ele está limpo (pico < 32.768) e no volume certo; sample do Drive também pode estar clipado na origem.**
- **Não inventa sample novo sem fonte.** Substituto sempre vem de um pool existente ou do Drive, com origem registrada.
- **Ferramentas, em `~/workspace/tools/mods-o dono-matic/`:** `build_mods.py` (builder e constante `SLOTS`), `build_dnb_mods.py` (builder DnB, nomes e descrições), `inventory_blacktie.py` (inventário e medição de pico), `fix_blacktie_v2.py` (rebuild mais trocas), `gen_demos_lote1.py` (gerador das demos), `measure_cache_peaks.py` e `analyze_harmonia.py` (picos de origem e análise de harmonia). Relatórios: `blacktie-inventory-resumo.md`, `blacktie-harmonia.md`, `demos-lote1.md`, `demo-specs-o dono.md`, `nomes-dnb.txt`, `dnb-pools.json`.

## 10. Aprendizados registrados (frentes Black Tie e DnB, 09/12/2026)

- 885 slots clipados na origem no banco Black Tie inteiro (9,6% de 9.200), não 197: o inventário via só o piso porque o `rebuild-report.json` cobria 51 de 200 mods. Mede o banco inteiro antes de afirmar um total.
- 4 mods truncados refeitos a partir de `staging/` (Pressure Wave, Psycho Avalanche, Psycho Storm, Pulse Volcano): o passe de correção de 09/12 02:53 escreveu arquivos truncados. Confere o tamanho em disco contra o tamanho declarado no cabeçalho CAT antes de confiar num `.rbm` corrigido.
- 693 slots clipados restam em 173 mods Black Tie, fora do escopo da correção (27 mods, 192 trocas). A correção total exige outra frente com o mesmo script e escopo `all`, com estimativa de cerca de 700 trocas.
- 474 slots limítrofes em 32.767 (1 LSB abaixo da escala cheia) não foram trocados; só o ouvido ou a análise de flat-top decide.
- 121 intrusos de estilo (one-shots 707, acid, house, DnB, electro, techno e schranz nos slots `other` e `startup`) foram mantidos: um clap 707 num slot curinga é diferença sutil de caráter, não conflito de estilo audível por metadados. Trocar 121 samples por pureza de pasta seria exagero sem ouvir.
- 19 samples baixos na origem (2 arquivos) continuam baixos depois do teto, porque o ganho nunca amplifica.
- 0 samples acima do teto de −6 dBFS em tudo que foi medido no banco (pico máximo 16.384), antes e depois da correção.
- 1.909 samples de origem distintos para 9.016 slots (reutilização média de 4,72 mods por sample); os mais reutilizados são toms (17 mods cada).
- DnB: 250 mods mergeados (`bcd61d7`), teto de −6,5 dBFS (pior pico 15.503, zero acima de 16.384), riffs de bassline synth nos 5 slots duplos do 808, descrição `kit N/450`. **Mas o dono ouviu que todos ou quase todos os DnB estouram** — o teto por sample não basta quando a soma estoura ou o sample já vem clipado da origem; ver §4 (não pode estourar, volume igual).
- **Harmonia DnB — relatório pronto (09/12/2026 19:49, `dnb-harmonia-relatorio.md`, NADA commitado):** (1) Harmonia: só 23 mods com problema de pitch (23 riffs), 222/250 consistentes — plano de troca pronto com 23 substitutos únicos e limpos. (2) Slot/estilo: tipo certo, mas 64,5% dos slots (7.421/11.500) são samples hard techno dentro de mods DnB — mistura de estilos. (3) Repetição: só 1.157 distintos para 11.500 slots; zerar exige ~10.343 samples únicos novos (Drive, 48 packs + 1 RAR, só 712 WAVs extraídos). (4) Clipping: o dono tinha razão — 249/250 mods com samples clipados de verdade (138 distintos, 1.049 slots; riffs ~60%); flags por pico não são confiáveis. (5) Volume: RMS do DnB JÁ É IGUAL ao dos clássicos; recomendação +1,5 dB no pico; NÃO igualar os 1.x (masters quentes). **DECISÃO do dono (09/12/2026 19:58): OPÇÃO B — rebuild completo dos 250 mods.** Frente de rebuild lançada: extrair os 48 packs do Drive, medir (flat-top para clipping, autocorrelação para tonalidade), categorizar por tipo/subestilo, dealing sem repetição (46 únicos por mod, 11.500 únicos no total — incluindo os 11 one-shots do core), volume +1,5 dB no pico, rebuild + validação, branch `dnb-harmonia-v2`, sem merge. Se faltar sample único de algum tipo, reportar e parar (não repetir em silêncio). A opção A fica subsumida.
- **Harmonia Black Tie — CONCLUÍDA (09/12/2026 20:37, sem merge):** 200 mods verificados (15 sem flag, 16 só "revisar", 169 com troca); **377 trocas, 0 falhas restantes** — 330 do banco (311 `slot_errado` + 19 `defeito_grave`) + 47 snares one-shot de fora do banco (verificadas por áudio como snares de verdade; o banco só tinha 175 snares limpos únicos e precisava de ~212). `clipado` 0; teto −6 dBFS confirmado (pico máximo 16.384). Branch `blacktie-harmonia-v2`, commit `692666da`, 169 arquivos só `.rbm` Black Tie, covers intactas. **Revisor independente DEVOLVEU (09/12/2026 20:48) — 2 defeitos:** D1 `Black Tie - Blood Fire` TR909BD1 ← layer "tail crunch" (fundamental 333,8 Hz); D2 `Black Tie - Black Earthquake` TR808BD ← layer "tail top noise" (fundamental 193,8 Hz) — ambos no slot de kick principal, confirmados por 2 métodos + unpack do `.rbm`. Causa: `candidate_audio_ok` para kick frouxo, layers passaram. Correção: trocar os 2 por kicks de verdade (fundamental 30–130 Hz, le30-90 ≥ 0,1) + endurecer o `candidate_audio_ok`. Os outros 56 kicks estão corretos. O revisor ACEITOU os 3 Decides: (1) kicks sem raiz comum — deixar; (2) 47 snares externas — aceitar; (3) 17 `fora_da_tonalidade` + 9 `dois_leads` — deixar para o ouvido do dono. **ADENDO do dono (09/12/2026 20:56) — origem das 47 snares: "Vai no Drive, na pasta de Hard, e pega os snares lá — tem várias pastas pra você escolher os novos samples." As 47 snares externas NÃO ficam — a frente de correção vai substituí-las por snares da pasta Hard do Drive (snares de verdade por áudio, hard-techno, limpas, únicas no lote). Adendo enviado à frente de correção (aplicação ainda não confirmada). Se a pasta Hard não tiver snares suficientes, a frente reporta e para.** Observação (não bloqueia): volume RMS não equalizado — follow-up. **Frente de correção lançada (09/12/2026 20:48):** trocar os 2 layers, endurecer o `candidate_audio_ok`, re-validar só os 2 mods. Depois: re-revisão → QC → merge → deploy. Relatório em `~/workspace/tools/mods-o dono-matic/blacktie-harmonia-v2/blacktie-harmonia-v2-relatorio.md`.
- **Análise Orbit/PBE + techno — relatório pronto (09/12/2026 19:53, `orbit-pbe-techno-relatorio.md`, NADA commitado):** "Orbit PBE" são DOIS mods (Orbit 2.0 e PBE 2.0); techno = 4 mods. (1) Volume/clipping: PBE2 é o pior — mediana 0,00 dBFS, 38/46 acima de −6 dB, 22 clipados (TR909BD3 com 1.035 samples em 32.767); Techno −2,81 (9 clipados, TR909HT = pad de 7,23 s clipado); TechnoBox mkII −3,42 (TR808HC 3.286, herdado do original 1998 que já é clipado); Millennium (comunidade) −1,01 (14 clipados); Trancer é a melhor referência (kick 16.417 = teto). (2) Samples no lugar errado: Orbit 2.0 não tem snare de verdade (SD1–SD5 são pads/synths), Startup = sub de 2,49 s; PBE2 sem snare/clap/toms/crash/ride reais, N1–N4 ~10 dB abaixo; Techno com pad de 7,23 s no slot de tom. (3) Harmonia: raízes consistentes (Orbit2 D#, PBE2 G#, Techno F#, Box II G, mkII G#), mas synths/pads fora de escala e pares duplos dissonantes. (4) Duplicatas: 43 grupos (N1–N4 e SDN1–3 repetem em todos; Orbit2 compartilha 9 samples 808 com o (1.x) orbit; família TechnoBox compartilha tudo) — nos originais de 1998 a repetição era deliberada. **DECISÃO do dono (09/12/2026 20:05): MANTER os originais de 1998 como estão — não corrigir na fonte, corrigir só os 2.0.** Ainda pendentes: (2) snares — manter o caráter original ou colocar snares reais?; (3) filler repetido — manter ou preencher com sons distintos?; (4) PBE2 e Millennium entram na correção agora?
- **Mover os v1 para "Rebirth 1.0" + categorizar por pastas (ordens do dono, 09/12/2026 20:05):** (1) mover os mods v1 para uma pasta "Rebirth 1.0"; de início NÃO aparecem no webapp nem no instalador — **CONCLUÍDO (09/12/2026 20:15, NADA mergeado): 60 mods movidos (git mv, renames puros, conteúdo intacto), commit `bc124f7`, branch `reorganiza-rebirth-1.0`, push confirmado. Índice regenerado: 785 mods, 0 `(1.x)`, 0 erros. Descoberto: 8 `.RBM` maiúsculos explicam a diferença 845 vs 837. Impacto: 502 músicas referenciam SÓ mods v1 e vão cair no fallback Standard até o deep-scan (top: `(1.x) TechnoBox` 111, `(1.x) pbe` 111, `(1.x) orbit` 45); 4.291 músicas já não têm variante hoje (4.291 → 4.793). Próximo: revisão + QC → merge → deploy.** (2) Revisar os de hard techno também — a frente de harmonia Black Tie já está revisando os 200 (harmonia + slot correto + volume/clipping). (3) Próxima atualização: categorizar os mods por pasta — **proposta pronta (09/12/2026 20:11, `proposta-pastas-mods.md`, NADA implementado nem movido): categorizar por ORIGEM (não por estilo — estilo cobre só 470/845; origem cobre 845/845; estilo continua como filtro dentro das pastas). Árvore: `Rebirth 1.0/` 60 + `o produtor/Black Tie/` 200 + `o produtor/DnB - Black Tie/` 250 + `Classicos/` 35 + `Comunidade/` 300 = 845. Migração em fases 0–6; deep-scan só entra junto com a exclusão da Rebirth 1.0.** Perguntas abertas para o dono: Q1 árvore certa?; Q2 `Comunidade` ou `Community.Mods`?; Q3 o produtor em 2 subpastas ou 450 soltos?; Q4 lista dos 35 Clássicos certa?; Q5 Rebirth 1.0 escondida para sempre ou só no início?; Q6 ordem da migração? para o dono aprovar antes de implementar. (4) Adaptar o Reborn para ler e carregar os mods por pasta, não tudo numa só pasta raiz — implementação espera a aprovação da proposta. Registrado no plano (itens 27, 28).
- **Ouvido do dono é o QC final de tudo:** só ele julga se os 885 substitutos soam bem, se os 250 DnB soam bem e se as demos levantam a pista.


## Harmonia Camelot (ordem do dono, 13/12/2026)

- Kit/mod deste estilo declara tonalidade na Roda de Camelot (menor = A:
  Fm 4A, Gm 6A, Am 8A, Cm 5A, Dm 7A, Em 9A) e cada slot afinado é
  analisado sample a sample (nota + cents) para cair na roda do mod:
  mesmo código, ±1 ou relativa. Fora disso, reorganizar por troca do
  mesmo slot/tipo. Tabela completa, movimentos e método:
  `reborn-teoria-musical` seção 10.
- Método provado (13/12/2026, mods HT/DnB): analisar sample a sample
  (`tools/mods-o dono-matic/camelot/analyze_camelot.py`, extração Python via
  `tools/rbm.py` + janela embutida, sem binário), raiz HT=TR808BD,
  DnB=consenso riffs+TR909BD1, permutação ótima por slot entre mods da
  família (`plan_camelot.py`, Hungarian), repack espelhando
  `crates/rbm/src/recrypt.rs` (`rbm_pack.py`: HEAD/INFO intactos, pad
  recalculado, key pages na janela), validação (`validate_camelot.py`:
  ofensores antes/depois, AIFF puro, pico, INFO, multiset por slot
  idêntico). Catálogo `camelot-catalog.json` no rb-mods com código por
  mod. Slots de frente em andamento fora da permutação.

## Decides

- D-1: teto de −6 dBFS por sample, com ganho igual a min(1.0, 16384 dividido pelo pico). Sample clipado na origem não se conserta com ganho; vai para troca. Estratégia Black Tie, o dono 09/12/2026 01:11. Herdado de `reborn-samples` D-1.
- D-2: 303 GRAVE nas demos do dono, 5 a 7 minutos por demo, hard techno 159 a 160 BPM, DnB 170 a 176 variando entre as demos. o dono 09/12/2026 01:24. Herdado de `reborn-samples` D-4 e `reborn-musica-eletronica` D-1.
- D-3: loop da demo inteira ligado (`loop=1`, `loop_start=0`, `loop_end=N*768`), seguindo a convenção das shipped songs com loop. Sem ele o motor toca até o compasso 999 repetindo o último pattern.
- D-4: mix v3 (master 100, comp 55, dist 45), medido no render: drops RMS 0,34 a 0,37, clip no máximo 0,21%. Se o dono achar baixo ou alto, ajusta só o gerador e regenera.
- D-5: escopo da correção Black Tie: 27 mods (união do top-10 do inventário com os mods com 8 ou mais clipados, mais os 4 truncados), 192 trocas. Restam 693 slots clipados em 173 mods.
- D-6: pico 32.767 conta como clipado? Não, pelo critério atual: só 32.768 foi trocado. 474 slots limítrofes aguardam o ouvido ou a análise de flat-top. Ver harmonia D-2.
- D-7: mods com baixo e synth de verdade? Hoje o mod é só bateria; baixo melódico e riffs de synth não existem no desenho (só industrial nos duplos). Quer uma variante de mods com bass/synth nos slots duplos e `other`, ou o kit de bateria está certo assim? Ver harmonia D-3. Só o dono resolve.
- D-8: destino das demos no repo (rb-songs, rb-mods ou outro) mais o nome final (`Demo - <mod>.rbs`): RESOLVIDO — demos em `songs/Black Tie Demos/` no `rb-songs` (o dono: "dentro da pasta Black Tie Demos"). Ver demos-lote1 D-1.
- D-9: destino dos 27 `.rbm` corrigidos em `blacktie-fixed-v2/`: substituem os 27 correspondentes em `blacktie-fixed/`? Vão para o `rb-mods`? RESOLVIDO — harmonia mergeada no `rb-mods` main (`ca5d75f`). Ver harmonia D-5.
- D-10: intrusos de estilo valem troca? 121 one-shots de outros packs nos slots curinga foram mantidos por esta frente; se o QC achar algum destoando, a troca é trivial (lista em `harmonia-analise.json`). Ver harmonia D-4.
- D-11: **SLOT CORRETO** (o dono, 09/12/2026 19:39): cada sample no slot certo para o tipo de som dele. Sample no lugar errado vai para correção, mesmo que o sample seja bom. Ver §1.
- D-12: **NÃO repetir samples entre os mods de um lote** (o dono, 09/12/2026 19:39): cada mod tem samples únicos; duplicata entre mods vai para troca. Ver §4.
- D-13: **NÃO pode estourar + volume IGUAL** (o dono, 09/12/2026 19:39): os mods não podem sair estourando; o volume dos samples tem que ficar igual ao volume dos mods Rebirth e da comunidade. Ver §4.
- D-14: **Iterar até finalizar cada passo** (o dono, 09/12/2026 19:42): não parar no primeiro resultado; cada passo é iterado até estar finalizado, com foco só no projeto. Ver §8.
- D-15: **Esta skill é a consolidada** (o dono, 09/12/2026 19:40): uma skill só com todas as informações e solicitações; a teoria profunda continua nas sub-skills do ramo, sem duplicação. Se uma regra nova aparecer, ela entra AQUI primeiro, e a sub-skill do ramo só se for teoria profunda.
- D-16: **Originais de 1998 ficam como estão** (o dono, 09/12/2026 20:05): não corrigir na fonte; corrigir só os mods 2.0 (Orbit 2.0, PBE 2.0). A repetição deliberada dos originais (N1–N4, SDN1–3) não é defeito.
- D-17: **Mods v1 vão para a pasta "Rebirth 1.0"** (o dono, 09/12/2026 20:05): de início não aparecem no webapp nem no instalador. Só mudança de pasta, conteúdo intacto. Ver §10.
- D-18: **Categorizar mods por pasta** (o dono, 09/12/2026 20:05): a próxima atualização categoriza por pasta, mas a forma de categorizar depende da proposta (`proposta-pastas-mods.md`) aprovada pelo dono; depois o Reborn passa a ler e carregar mods por pasta, não tudo numa só pasta raiz. Ver §10.

## O que ficou de fora (Decide)

- A contagem de 339 samples clipados na origem que aparece em `reborn-samples` foi superada pela recontagem da frente de harmonia: 885 slots, medidos pelo pico de origem de todos os 2.073 AIFFs distintos do `aiff-cache/`. Vale 885.
- As faixas de frequência por tipo de sample pertencem a `reborn-samples`; escalas, acordes, progressões e estrutura de track pertencem a `reborn-teoria-musical`; síntese, sound design, breaks, automação e mixagem pertencem a `reborn-musica-eletronica`; tensão, drops, euforia e o arco de energia pertencem a `reborn-psicologia-musical`. Esta skill não repete o conteúdo delas — ela consolida as REGRAS.
- Não foi verificado se o motor do Reborn aplica choke entre hihat fechado e aberto, nem como os dois sons de um slot duplo se comportam quando disparam juntos, nem se o motor aplica sidechain automático entre kick e baixo, nem como a automação interage com a coluna MIX. Antes de afirmar qualquer um dos quatro, medir no app ou no código em `crates/orb-engine/src/`. Herdado de `reborn-samples` e `reborn-musica-eletronica`.
- Não foi verificado como o motor do Reborn executa transições de seção (riser, filtro, automação) dentro de um arquivo RBS, nem quais automações o formato suporta. Antes de afirmar como automatizar um build no RBS, conferir `ia-patterns` e o código do motor. Herdado de `reborn-psicologia-musical`.
- Os números de trabalho das sub-skills (16 compassos de build, 32 de drop, limites de repetição) são valores de produção musical, não medições de demos do dono. Se uma demo real provar que outro tamanho funciona melhor para um estilo, vale a demo, não o número escrito aqui.

## Skills relacionadas

- `reborn-samples` para os tipos de sample, as regras de harmonia dentro do mod e como analisar um mod. É a base; esta skill consolida as regras dela.
- `reborn-teoria-musical` para escalas, acordes, harmonia, melodia, ritmo, estrutura de track e tonalidade do kit.
- `reborn-musica-eletronica` para síntese, sound design, basslines, kicks, breaks, automação e mixagem para pista.
- `reborn-psicologia-musical` para tensão e liberação, arco de energia, drops, euforia e como levantar a pista.
- `ia-estilos` para o resumo por estilo (BPM, baixo, bumbo, 303) e a seção "Baixo arrasador" (sub + reese).
- `ia-techno` para Techno aprofundado (Detroit, Berlin, minimal, dub, industrial, acid; harmonização por slot).
- `ia-hard-techno` para Hard Techno aprofundado (schranz, hardgroove, industrial, hardcore; kick como baixo + rumble; harmonização por slot).
- `ia-drum-and-bass` para Drum and Bass aprofundado (14 subestilos dos 250 mods DnB; harmonia por subestilo; checklist por slot).
- `ia-patterns` para o motor de geração de patterns e música completa (Markov, euclidiano, escalas, GENERATE, ALTER, SHIFT).
- `reborn-timbres` para o catálogo de timbres 808, 909 e 707 e os valores de fábrica extraídos dos plugins Roland.
- `reborn-colecoes` para os repositórios de mods e do banco de RBS e como eles são listados no app.
