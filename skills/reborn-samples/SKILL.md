---
name: reborn-samples
description: "Referência para analisar e corrigir mods .rbm e para criar demos RBS de cada mod. Um mod é um kit completo de 46 samples que tem que soar como um instrumento só, não como 46 arquivos soltos. Ordem do dono (09/12/2026 01:22): criar demo RBS para cada mod, analisar cada mod e entender cada tipo…"
---

# Samples — Reborn 338 (tipos de samples e harmonia dentro de um mod)

Referência para analisar e corrigir mods `.rbm` e para criar demos RBS de cada mod. Um mod é um kit completo de 46 samples que tem que soar como um instrumento só, não como 46 arquivos soltos. Ordem do dono (09/12/2026 01:22): criar demo RBS para cada mod, analisar cada mod e entender cada tipo de sample. Esta skill é a base dessa análise.

## Tipos de sample: o que cada um faz e onde vive

- Kick: o pulso da música. Vive em 40 a 120 Hz, com o ataque (o "click") em 2 a 4 kHz. No hard techno e no DnB ele marca o tempo e carrega o peso; todo o resto do mod se organiza em volta dele.

- Sub bass: o peso que se sente mais do que se ouve. Seno limpo e mono em 30 a 90 Hz, nível estável, sem efeitos estéreo e com high-cut perto de 125 Hz. Nunca divide a faixa com o kick.

- Snare: o estalo no contratempo. Corpo em 150 a 250 Hz mais ruído em 2 a 5 kHz. No DnB é o som que define o break; no hard techno divide o 2 e o 4 com o clap.

- Hihat fechado: o relógio da música. Ruído curto e metálico em 6 a 12 kHz, marca semicolcheias e dá a sensação de velocidade. Nunca briga com o kick porque vive no agudo.

- Hihat aberto: o mesmo metal do fechado, com decay longo. Entra no contratempo e nas viradas. Se o aberto for longo demais, ele suja o fechado seguinte; no mod, aberto curto combina com fechado.

- Clap: palmas em camada, corpo em 1 a 2 kHz mais ruído. Reforça o 2 e o 4 junto com a snare ou no lugar dela. Clap e snare no mesmo mod precisam ter caráter diferente, senão um engole o outro.

- Percussão (rim, cowbell, maraca, conga, toms): o tempero rítmico. Toms vivem em 100 a 400 Hz conforme o tamanho; rim e cowbell em 800 Hz a 2 kHz; shaker e maraca em 5 a 10 kHz. Preenchem os buracos entre kick e snare sem roubar o grave.

- Prato (crash e ride): o brilho e a marcação de seção. Crash em 5 a 10 kHz com decay longo marca virada; ride em 3 a 8 kHz marca o pulso em andamentos altos. Um crash por mod basta; dois crashes diferentes brigam.

- Bass mid (reese e mid bass): o caráter do grave. O reese é duas ou mais serras desafinadas batendo uma contra a outra, com filtro notch varrendo de 200 Hz a 2 kHz. Vive acima do sub, de 90 Hz para cima, e dá o movimento rolante e rosnado. Detalhe completo em `ia-estilos`, seção "Baixo arrasador".

- Synth lead: a melodia que fica na cabeça. Faixa larga, de 200 Hz a 5 kHz, quase sempre mono e com presença nos médios. Um lead por mod; dois leads desafinados entre si viram dissonância.

- Synth pad: o colchão harmônico. Notas longas, faixa larga e suave, preenche o fundo. Pad desafinado com o bass ou com o lead é a dissonância mais fácil de ouvir num mod.

- Riff de bassline synth: frase curta e repetitiva de synth grave, usada como baixo melódico. Vive de 60 a 500 Hz e precisa estar na mesma tonalidade do sub e do kick.

- Bassline da 303: nas demos do dono, a 303 toca o baixo profundo e grave, não o agudo fino. A 303 é o caráter grave da demo: notas baixas, cutoff contido, ressonância a serviço do peso. Uma 303 fina e aguda nas demos do dono é defeito, não estilo. Vale para hard techno e para DnB.

- Industrial: ruído metálico, impacto, sirene, som de máquina. Faixa larga e áspera, usado como acento, não como base. Um ou dois por mod; industrial em excesso cansa o ouvido e esconde a bateria.

- Efeitos (riser, downlifter, impacto, vinheta): sons de transição, não de ritmo. Marcam entrada e saída de seção. Na demo RBS, entram uma vez por seção, nunca em loop.

- Startup: o sample curto que toca ao carregar o mod. Precisa ser curto (até 0,5 s) e representativo do caráter do kit, nunca um loop nem um som longo.

## Regras de harmonia: o que faz os sons combinarem

- Separa as frequências antes de qualquer outra coisa. Kick e sub nunca ocupam a mesma faixa ao mesmo tempo: sub limpo em 30 a 90 Hz, mid bass com low-cut perto de 90 Hz, kick com o corpo em 40 a 120 Hz. Quando dois sons graves tocam juntos, um deles perde ou os dois somem.

- Afina synth e bass na mesma tonalidade. Riff, lead, pad e reese precisam compartilhar a nota raiz do kit. O reese usa serras desafinadas de propósito, de 25 a 38 cents para cada lado, e esse batimento é o caráter dele; desafinação fora dessa faixa vira desafinação de verdade.

- Mantém o grave mono abaixo de 200 Hz. Kick, sub e reese em mono; estéreo só acima de 200 Hz, nos hats, pads e efeitos. Grave estéreo some em mono e em pista.

- Respeita a coerência de estilo dentro do mod. Não mistura samples de estilos incompatíveis no mesmo kit: kick distorcido de hard techno com snare acústica de jazz, ou sub de DnB com hats de house, deixam o mod sem identidade. Cada estilo tem seu kit, e a demo RBS revela a mistura na primeira audição.

- Aplica o teto de dinâmica por sample. Cada sample tem pico máximo de menos 6 dBFS, com ganho igual a min(1.0, 16384 dividido pelo pico). Sample que já está abaixo de menos 6 dBFS não é tocado. O teto impede que a soma dos sons estoure, mas não desfaz distorção gravada na origem.

- Dá um papel para cada sample e cobra esse papel na demo. Kick pulsa, snare responde, hats marcam o tempo, bass dá o peso, synth dá a melodia. Sample sem papel claro é sample sobrando, e mod com sample sobrando soa aleatório.

## O que deixa um mod aleatório ou dissonante

- Kick e bass na mesma faixa: os dois somem ou um engole o outro, e o grave fica sem definição.

- Synth desafinado com o resto do kit: riff, lead ou pad fora da tonalidade do bass. É o defeito mais audível de um mod e o primeiro que a demo RBS denuncia.

- Mistura de estilos incompatíveis: samples de dois mundos no mesmo kit, sem um estilo dominante.

- Samples clipados na origem: o pico bateu em 0 dBFS na gravação e a onda foi cortada. Abaixar o ganho deixa o sample mais baixo, mas a distorção gravada continua lá. Na frente Black Tie, 339 samples clipavam na origem; a correção é trocar o sample, não só baixar o ganho.

- Slots duplos com sons que não fazem sentido juntos: os dois sons do mesmo botão precisam pertencer ao mesmo universo. Um tom grave com um riff de synth agudo no mesmo botão soa como erro de montagem.

- Excesso de sons na mesma faixa: dois snares, dois claps ou dois leads com caráter parecido brigam entre si e nenhum dos dois se destaca.

- Falta de um som de referência: mod sem kick forte, sem sub ou sem snare definida não tem centro, e a demo soa vazia mesmo com 46 samples.

## Como escolher samples para um mod por estilo

- Consulta `ia-estilos` antes de montar o kit. Cada estilo define BPM, papel do baixo, padrão do bumbo e papel da 303; o mod precisa servir a esse estilo, não o contrário.

- Hard techno, 140 a 160 BPM: kick distorcido e pesado em 4 no chão, baixo com notas curtas e agressivas por cima do sub limpo, 303 ácida e rápida por cima. Hats fechados em semicolcheias, clap no 2 e 4, industrial como acento. Riffs nos slots duplos: bassline synth distorcida, curta e na tonalidade do sub.

- Drum and Bass e Jungle, 160 a 180 BPM (174 de referência): sub grave longo com poucas notas, reese como mid bass, break quebrado em vez de 4 no chão, snare seca e presente. 303 é rara; quando entra, é linha curta e agressiva. Riffs nos slots duplos: reese curto, stab de synth ou som industrial seco, sempre com low-cut perto de 90 Hz. Aprofundamento por subestilo (14 subestilos, harmonia, checklist por slot): `ia-drum-and-bass`.

- Techno e minimal, 125 a 140 BPM: kick pesado em 4 no chão, baixo de nota única repetida fora do tempo ou linha mínima, 303 como textura com poucas notas e muito filtro. Pouco industrial, nada de lead melódico.

- Acid house e acid techno, 120 a 135 BPM: 303 protagonista com slides longos, ressonância alta e cutoff subindo; baixo é a própria 303. Kick redondo em 4 no chão, hats discretos.

- House e deep house, 120 a 126 BPM: baixo de notas longas e redondas, poucas notas por compasso, clap no 2 e 4. Samples suaves e quentes; nada distorcido.

- Trance e goa, 135 a 150 BPM: baixo corrido de semicolcheias fora do tempo, kick em 4 no chão, 303 em linhas rápidas e hipnóticas. Pads entram como colchão, afinados com o baixo.

- Em qualquer estilo, monta primeiro o trio kick, snare e sub. Se o trio não soa bem sozinho, nenhum synth salva o mod. Depois entram hats e percussão, e só no fim os riffs e efeitos.

## O mapa de 46 slots e os 5 slots duplos

- O mod `.rbm` tem 46 slots: 1 Startup mais 24 da TR808 mais 21 da TR909. A lista exata está em `~/workspace/tools/mods-o dono-matic/build_mods.py`, constante `SLOTS`, e o loader está em `crates/orb-engine/src/samples.rs`.

- Startup: `Startup.aif`, sample curto de até 0,5 s.

- TR808, 24 slots: BD (kick), CB (cowbell), CH (hihat fechado), CL (slot duplo), CP (clap), CY (prato), HC (slot duplo), HT (tom alto), LC (slot duplo), LT (tom baixo), MA (slot duplo), MC (slot duplo), MT (tom médio), N1 e N2 (outros), N3 e N4 (percussão), OH (hihat aberto), RS (rim), SD1 a SD5 (snares).

- TR909, 21 slots: BD1 a BD4 (kicks), CCY (crash), CHH (hihat fechado), HC (clap), HT, LT e MT (toms), OHH (hihat aberto), RCY (ride), RS (rim), SD1 a SD5 (snares) e SDN1 a SDN3 (snares com ruído).

- Os 5 slots duplos são botões que cabem dois sons, todos na 808: LT com LC, MT com MC, HT com HC, RS com CL e CP com MA. O primeiro som é o de bateria; o segundo som (LC, MC, HC, CL, MA) é onde entram os não-bateria: riffs de bassline synth, stabs, sons industriais e efeitos curtos.

- Regra dos slots duplos: os dois sons do mesmo botão precisam combinar em tonalidade e estilo, porque o músico pode disparar um ou outro no mesmo lugar do pattern. Riff desafinado com o tom do mesmo botão é dissonância garantida.

- Regra dos riffs: sample de riff tem no máximo 4 segundos, conforme `build_dnb_mods.py`. Loop longo não cabe no slot e não é one-shot.

- Regra dos kicks: o mod tem 5 slots de kick (808 BD mais 909 BD1 a BD4). Os 5 precisam ter o mesmo caráter de estilo e afinação compatível; kick de hard techno com kick de house no mesmo mod é mistura de estilos.

- Regra das snares: o mod tem 13 slots de snare (808 SD1 a SD5 mais 909 SD1 a SD5 e SDN1 a SDN3). Não precisa preencher todos com snares diferentes; slots repetidos com a mesma snare ou com variações sutis soam mais coesos do que 13 snares sem relação.

## Como analisar um mod com esta skill

- Ouve a demo RBS do mod e anota o que soa errado antes de abrir qualquer arquivo. A demo é o teste; a análise do arquivo só confirma o que o ouvido já achou.

- Confere cada sample contra o mapa de slots: o som no slot é do tipo que o slot espera, ou é um intruso.

- Mede o pico de cada sample e confere o teto de menos 6 dBFS. Marca como clipado na origem todo sample com pico em 0 dBFS; esse sample vai para troca, não para ajuste de ganho.

- Confere a afinação dos synths e riffs contra a nota raiz do kit. Um riff desafinado é defeito, não caráter, salvo o batimento do reese de 25 a 38 cents.

- Confere a coerência de estilo: todos os samples pertencem ao estilo declarado do mod, ou há intrusos de outro estilo.

- Registra cada defeito com slot, sample e motivo, e propõe a correção: trocar o sample, baixar o ganho, reafinar ou remover. Correção sem motivo registrado não entra no mod.


## Harmonia Camelot (ordem do dono, 13/12/2026)

- Tonalidade Camelot declarada e slots afinados na roda do mod
  (mesmo código, ±1 ou relativa): método em `reborn-teoria-musical` §10.

## Decides

- D-1: teto de menos 6 dBFS por sample, com ganho igual a min(1.0, 16384 dividido pelo pico). Estratégia Black Tie, o dono 09/12/2026 01:11. Sample clipado na origem não se conserta com ganho; vai para troca.

- D-2: riffs e não-bateria só nos 5 slots duplos (LC, MC, HC, CL, MA). Os demais slots de bateria recebem bateria, conforme `build_mods.py` e `build_dnb_mods.py`.

- D-3: a afinação de referência do kit é a do sub e do kick. Todo synth e riff do mod afina por eles.

- D-4: basslines da 303 GRAVES nas demos do dono (09/12/2026 01:24). O baixo do 303 tem que ser profundo e grave, nunca fino e agudo. A 303 aguda numa demo é defeito e volta para correção.

## O que ficou de fora (Decide)

- As faixas de frequência desta skill são valores típicos de produção musical, não medições dos samples do banco do dono. Se um sample real medir fora da faixa típica do seu tipo, vale a medição, não a faixa escrita aqui.

- Não foi verificado se o motor do Reborn aplica choke entre hihat fechado e aberto, nem como os dois sons de um slot duplo se comportam quando disparam juntos. Antes de afirmar qualquer um dos dois, medir no app ou no código em `crates/orb-engine/src/samples.rs`.

- A contagem de 339 samples clipados na origem veio da frente de correção Black Tie e não foi recontada aqui. A recontagem fica para a análise dos 200 mods.

- As demais especificações do dono para as demos (duração de 5 a 7 minutos por demo, hard techno 159 a 160 BPM, DnB 170 a 176 variando entre as demos) não entram nesta skill. Elas estão em `~/workspace/tools/mods-o dono-matic/demo-specs-o dono.md` e pertencem à skill de criação de mods e songs e ao agente das demos.

## Skills relacionadas

- `reborn-timbres` para o catálogo de timbres 808, 909 e 707 e os valores de fábrica extraídos dos plugins Roland.

- `ia-estilos` para BPM, papel do baixo, do bumbo e da 303 em cada estilo, incluindo a seção "Baixo arrasador" sobre sub e reese.
- `ia-techno` e `ia-hard-techno` para o aprofundamento de Techno e Hard Techno (subestilos, sound design, harmonia e melodia, checklist de harmonização por slot) — ler antes de trocar qualquer sample de um mod de techno/hard techno por harmonia.

- `reborn-colecoes` para os repositórios de mods e do banco de RBS e como eles são listados no app.

- `reborn-criacao-mods-songs` para o guia prático de criar um mod harmonioso e a demo RBS dele, do zero à validação (usa esta skill como base).
