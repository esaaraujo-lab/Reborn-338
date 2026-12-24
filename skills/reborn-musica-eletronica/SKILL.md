---
name: reborn-musica-eletronica
description: "Teoria aplicada ao eletrônico para criar mods PERFEITOS e songs que LEVANTAM A PISTA. Esta é a sub-skill de música eletrônica do ramo Reborn, criada por ordem do dono (09/12/2026 01:26): a skill de Samples e músicas deve ser EXTENSA e cobrir toda a teoria musical, música eletrônica e psicologia…"
---

# Música Eletrônica — Reborn 338 (síntese, sound design e mixagem para pista)

Teoria aplicada ao eletrônico para criar mods PERFEITOS e songs que LEVANTAM A PISTA. Esta é a sub-skill de música eletrônica do ramo Reborn, criada por ordem do dono (09/12/2026 01:26): a skill de Samples e músicas deve ser EXTENSA e cobrir toda a teoria musical, música eletrônica e psicologia musical. As outras duas sub-skills (teoria e psicologia) vivem no mesmo ramo. A base é `reborn-samples`: esta skill não repete o mapa de 46 slots, as faixas de frequência de cada tipo de sample nem as regras de harmonia do mod. Lê `reborn-samples` antes de montar qualquer kit.

## Especificações do dono para as demos (valem para TODA demo RBS futura)

- Basslines da 303 GRAVES: o baixo do 303 nas demos é profundo e grave, nunca fino e agudo. Uma 303 fina e aguda numa demo é defeito e volta para correção.
- Duração de 5 a 7 minutos por demo song.
- Hard techno: 159 a 160 BPM.
- DnB: dentro do padrão (170 a 176; jungle clássico 160 a 170), VARIANDO entre as demos. Não fixar um só BPM para todas.
- Fonte: `~/workspace/tools/mods-o dono-matic/demo-specs-o dono.md`.

## 1. Síntese: como o som nasce

### Subtrativa: a base de quase tudo no eletrônico

- Começa com um oscilador rico em harmônicos (serra ou quadrada) e tira o que sobra com um filtro. O som final é o que o filtro deixa passar, não o que o oscilador gera.
- Serra: brilhante e cheia, a matéria-prima do reese, do lead e do baixo distorcido. Quadrada: oca e grave, a base da 303 e do sub quadrado. Seno: puro e sem harmônicos, o sub limpo. Triângulo: suave, entre o seno e a quadrada.
- O filtro low-pass é o controle mais importante do eletrônico: cutoff define até onde o som vai, ressonância reforça a frequência do cutoff e cria o pico que grita. Cutoff baixo com ressonância alta é o som ácido; cutoff aberto com ressonância baixa é o som cheio.
- O filtro ladder da 303 é um low-pass de 4 polos (24 dB por oitava) com um high-pass no caminho de realimentação, no modelo do Open303 que o Reborn usa como base (`reborn-timbres`, D-2). Esse high-pass no feedback é o que deixa o ácido da 303 diferente de um low-pass comum: o grave não some quando a ressonância sobe, o som rosna em vez de afundar.
- Envelope de filtro: o ataque do envelope abre o cutoff e o decay fecha. Decay curto no filtro é o "pluck" do baixo; decay longo é o sweep que abre. Envelope de amplitude: ataque define se o som entra seco ou suave, decay e sustain definem se ele é curto ou longo, release define a cauda.
- LFO: oscilador lento que move um parâmetro em ciclo. LFO no cutoff é o wobble; LFO no pitch é o vibrato; LFO no volume é o tremolo. Velocidade do LFO sincronizada ao tempo (1/4, 1/8, 1/16) mantém o movimento grudado no groove; LFO livre desafina o movimento do resto da música.
- Regra prática: um parâmetro se move por vez. Cutoff se movendo junto com ressonância e LFO ao mesmo tempo vira barulho sem direção. Escolhe o movimento principal da seção e deixa o resto parado.

### FM: o metal e o sino

- FM usa um oscilador (modulador) para vibrar a frequência de outro (portadora). O resultado tem harmônicos que a subtrativa não faz: sino, metal, baixo oco e texturas frias.
- Índice de modulação alto é som áspero e metálico; índice baixo é som quase senoidal. Envelope no modulador faz o som começar metálico e terminar redondo, que é o truque do baixo FM e do sino.
- FM pede afinação exata: razão entre modulador e portadora fora de número inteiro vira dissonância. Razão 1:1 é o baixo oco; 2:1 é o sino; 3:1 ou mais é o metal agressivo.
- No mod, FM serve para industrial, sino, baixo oco e efeitos metálicos. Não é a rota do sub limpo nem do reese: esses são subtrativos.

### Wavetable: o movimento dentro do som

- Wavetable varre uma tabela de formas de onda. A posição na tabela é um parâmetro que se move com envelope ou LFO, e o som muda de caráter sem trocar de nota.
- Serve para pads que evoluem, leads que abrem e baixos que mudam de textura ao longo da nota. Posição parada é som estático; varredura lenta é evolução; varredura rápida é agressão.
- No contexto do Reborn, wavetable é referência de sound design para escolher e desenhar samples: um sample de pad ou de lead bom já carrega essa evolução gravada. Não é um parâmetro do motor do Reborn.

## 2. Sound design: como criar cada som

### Kicks

- Um kick é três partes: o click do ataque (2 a 4 kHz, curto), o corpo (40 a 120 Hz, o soco) e a cauda (o decay do grave). Click sem corpo é estalo vazio; corpo sem click some na mixagem.
- Kick sintetizado: seno com pitch caindo rápido (de 150 Hz para 50 Hz em poucos milissegundos) mais um click de ruído no ataque. Pitch envelope rápido é soco; pitch envelope lento é baixo redondo.
- Kick em camadas: camada de sub (seno puro, o peso), camada de corpo (o soco em 100 Hz) e camada de click (ruído curto). Cada camada tem seu papel e sua faixa; camada sem papel é camada sobrando. Detalhe de layering e distorção na seção 4.
- Kick de hard techno: distorcido, com a cauda longa e o corpo saturado. A distorção nasce na saturação do grave, não no agudo: distorcer o click deixa o kick áspero sem peso.

### Basses

- Sub limpo: seno puro, mono, 30 a 90 Hz, nível estável, sem estéreo e com high-cut perto de 125 Hz. É o peso que se sente. Qualquer harmônico acima disso é outro som, não sub.
- Reese: duas ou mais serras desafinadas de ±25 a 38 cents, batendo uma contra a outra, com filtro notch varrendo de 200 Hz a 2 kHz. O batimento é o caráter; fora de ±25 a 38 cents vira desafinação. Low-cut perto de 90 Hz para não brigar com o sub, glide de 100 a 300 ms, voz mono, distorção só nos médios. Detalhe completo em `ia-estilos`, seção "Baixo arrasador".
- Acid 303: quadrada ou serra, cutoff contido, ressonância a serviço do peso, slides ligando as notas e acentos marcando o groove. Nas demos do dono a 303 é GRAVE: notas baixas, cutoff sem abrir para o agudo. Uma 303 fina e aguda é defeito.
- Mid bass: o caráter entre o sub e o lead. Vive de 90 Hz para cima, com distorção nos médios e filtro em movimento. É o som que o ouvinte lembra do baixo quando o sub só pesa.

### Leads

- Um lead por mod. Faixa larga, de 200 Hz a 5 kHz, quase sempre mono e com presença nos médios. Lead é melodia que fica na cabeça: poucas notas, frase curta, repetição com variação.
- Lead bom tem ataque definido e release curto o bastante para não borrar a próxima nota. Reverb no lead é tempero, não banho: reverb demais afasta o lead da pista.
- Dois leads desafinados entre si viram dissonância. Se o mod precisa de dois sons melódicos, um é lead e o outro é riff ou pad, em papel diferente.

### Pads

- Colchão harmônico: notas longas, faixa larga e suave, ataque lento e release longo. O pad preenche o fundo e dá a tonalidade da seção.
- Pad desafinado com o bass ou com o lead é a dissonância mais fácil de ouvir num mod. Afina o pad na mesma nota raiz do kit antes de qualquer outra coisa.
- Pad estéreo é permitido e desejado, porque ele vive acima de 200 Hz. Grave do pad corta abaixo de 200 Hz para não sujar o sub.

### Efeitos

- Riser: som que sobe em pitch, volume ou cutoff e anuncia a virada. Dura 1 a 4 compassos e termina no impacto.
- Downlifter: o contrário, desce e esvazia para a quebra.
- Impacto: pancada grave com cauda longa que marca a entrada da seção. Um impacto por entrada de seção basta.
- Vinheta e som industrial: acento curto, não base. Um ou dois por mod; industrial em excesso cansa o ouvido e esconde a bateria.
- Na demo RBS, efeito de transição entra uma vez por seção, nunca em loop. Efeito em loop vira ritmo e perde a função.

## 3. Basslines: o baixo que carrega a pista

- O baixo tem duas camadas com papéis separados: o sub dá o peso e o mid bass (reese ou 303) dá o caráter e o movimento. Uma camada só fazendo os dois papéis soa magra ou suja.
- Sub: notas longas e poucas, na raiz da tonalidade, seno limpo e mono. O sub não faz melodia complicada: ele sustenta. Nota de sub que muda a cada semicolcheia vira borrão grave.
- Reese: notas com glide, o notch varrendo devagar, o batimento das serras dando o movimento rolante. O reese é o baixo do DnB e do jungle: poucas notas, muito movimento interno.
- Acid 303: notas curtas com slides ligando algumas, acentos fora do tempo, cutoff subindo ao longo da frase. A frase da 303 respira: sobe o cutoff no fim da frase, volta contido no começo da próxima.
- Regra do dono, inegociável nas demos: 303 GRAVE. Notas baixas, cutoff contido, ressonância a serviço do peso. A 303 aguda e fina numa demo volta para correção, em hard techno e em DnB.
- O baixo afina pela nota raiz do kit (`reborn-samples`, D-3). Riff, lead e pad afinam pelo baixo, nunca o contrário.
- Baixo de hard techno (159 a 160 BPM): notas curtas e agressivas distorcidas por cima do sub limpo. O sub pesa, o mid bass rosna, a 303 ácida entra por cima, grave.
- Baixo de DnB (170 a 176, variando entre as demos): sub grave longo com poucas notas, reese como mid bass. O espaço entre as notas do baixo é o que deixa o break respirar.
- Baixo de techno e minimal: nota única repetida fora do tempo ou linha mínima. Menos nota, mais peso.
- Baixo de trance e goa: semicolcheias corridas fora do tempo, o "rolling bass". O baixo corrido pede sub estável por baixo, senão o grave vira borrão.

## 4. Kicks: o pulso e a briga com o baixo

- O kick é o pulso: todo o resto do mod se organiza em volta dele. Se o trio kick, snare e sub não soa bem sozinho, nenhum synth salva o mod.
- Kick em 4 no chão: um kick por tempo, igual e firme. É o pulso do hard techno, do techno, do house e do trance. A regularidade é a força: variação de kick no 4 no chão é exceção, não regra.
- Layering: sub (seno puro), corpo (soco em 100 Hz) e click (ruído curto em 2 a 4 kHz). As camadas se somam na mesma faixa de tempo, cada uma no seu pedaço do espectro. Duas camadas brigando na mesma frequência somem uma com a outra em vez de somar.
- Distorção no hard techno: o kick distorcido é saturação do grave com a cauda longa. Distorção demais achata o soco: o kick vira ruído contínuo e perde o ataque. O teste é ouvir o click: se o click sumiu, passou da distorção.
- Kick e bass não brigam na mesma faixa: sub limpo em 30 a 90 Hz, mid bass com low-cut perto de 90 Hz, kick com o corpo em 40 a 120 Hz. Quando os dois tocam juntos no mesmo instante, um deles perde.
- Ducking e sidechain: o baixo abaixa no instante do kick e volta logo depois. É o que deixa o kick socar e o baixo pesar ao mesmo tempo. Sem ducking, kick e sub se somam e o grave estoura ou some.
- No Reborn, o ducking entre kick e bass é decisão de arranjo e de escolha de samples: notas de baixo fora do tempo do kick, sub curto quando o kick é longo, e o teto de menos 6 dBFS por sample (`reborn-samples`, D-1) impedindo que a soma estoure. Antes de afirmar que o motor aplica sidechain automático, medir no app ou no código.
- Kick de DnB: não é 4 no chão. O kick entra no break, sincopado, e divide o pulso com a snare. Kick de DnB é seco e curto, para não borrar o break.

## 5. Breaks: o breakbeat picotado (jungle e DnB)

- Break é um loop de bateria acústica picotado e rearranjado. O break original dá o swing e o caráter; o corte dá a energia nova.
- Cortar o break: divide o loop em fatias por batida (kick, snare, hat) e reordena as fatias. A ordem nova mantém o swing do original e muda o desenho rítmico.
- Regras do corte: a snare do break fica no lugar dela (2 e 4 do compasso) ou o break perde o chão. O kick rearranjado entra nos espaços entre as snares. Hats picotados marcam as semicolcheias e dão a sensação de velocidade.
- A snare é o som que define o break no DnB: seca, presente, no contratempo. Break sem snare definida é break sem cara.
- O papel da snare no break: ela responde ao kick e marca a volta do compasso. No jungle, a snare picotada em rajadas curtas é o que acelera a música sem mudar o BPM.
- Break e sub andam juntos: o break quebrado pede sub longo com poucas notas. Sub corrido por cima de break picotado vira borrão grave.
- No mod, o break vive nos slots de bateria (snares, hats, percussão) e nos 5 slots duplos entram os stabs e riffs que respondem ao break. O mapa de slots está em `reborn-samples`.
- Velocidade: DnB 170 a 176 BPM variando entre as demos, jungle clássico 160 a 170. O break picotado a 174 BPM soa rápido porque as fatias são curtas, não porque o BPM subiu.

## 6. Automação: o movimento que levanta a pista

- Automação é parâmetro mudando ao longo do tempo: cutoff subindo, ressonância abrindo, volume crescendo, filtro varrendo. Sem automação a música é estática; com automação demais ela não tem direção.
- Sweeps de filtro: o movimento mais importante do eletrônico. Cutoff subindo por 4 a 8 compassos e abrindo na virada é o que levanta a pista. Cutoff descendo esvazia para a quebra. Um sweep por seção basta; dois sweeps juntos brigam.
- Automação de parâmetros no Reborn: os movimentos de controle gravados vivem na track TRAK, e o controle gravado volta para a automação da track ao fim do trecho gravado. O tempo é global do song e não tem automação de tempo. Verificado no código em `crates/orb-engine/src/song.rs` e `crates/orb-engine/src/compare.rs`.
- Como a automação cria movimento: ela transforma um som parado num som que viaja. Um baixo com cutoff parado é um baixo; o mesmo baixo com cutoff subindo por 8 compassos é uma subida. A automação é o arco da seção.
- Onde automatizar: cutoff da 303, ressonância, volume da seção, abertura do filtro do pad, decay do reverb. Um parâmetro por vez, com começo e fim claros.
- Onde não automatizar: afinação do sub, nível do kick, BPM. Sub que muda de afinação desafina o kit; kick que muda de nível perde o pulso; tempo que muda no meio da música quebra o DJ.
- Automação e MIX: a coluna MIX do Reborn controla o nível por passo nas máquinas. Antes de afirmar como a automação interage com a coluna MIX, medir no app ou no código.
- Na demo, a automação marca a estrutura: intro com filtro fechado, desenvolvimento abrindo, quebra esvaziando, fim fechando. Quem ouve a demo sem olhar a tela tem que sentir onde está na música só pela automação.

## 7. Mixagem para pista: o som que funciona no som grande

- Separação de frequências: cada som tem sua faixa e não invade a do outro. Kick e sub no grave, snare e clap nos médios, hats e pratos no agudo, lead nos médios-altos. Dois sons na mesma faixa ao mesmo tempo é briga, e a briga se resolve tirando um deles, não subindo o volume dos dois.
- Grave mono abaixo de 200 Hz: kick, sub e reese em mono. Estéreo só acima de 200 Hz, nos hats, pads e efeitos. Grave estéreo some em mono e some na pista, que é mono em grande parte dos sistemas.
- Teto de menos 6 dBFS por sample, com ganho igual a min(1.0, 16384 dividido pelo pico). Sample que já está abaixo de menos 6 dBFS não é tocado. O teto impede que a soma dos sons estoure, mas não desfaz distorção gravada na origem: sample clipado na origem vai para troca, não para ajuste de ganho. (`reborn-samples`, D-1.)
- Loudness: a demo tem que soar forte sem estourar. O volume vem da soma controlada dos sons, não de um som só no máximo. Se um som precisa estar no máximo para aparecer, o problema é a separação de frequências, não o volume.
- Headroom: deixa espaço no topo. A soma de kick, sub, snare e hats no mesmo instante é o pico da música; se cada um já está perto do teto, a soma clipa. O teto por sample existe para isso.
- Arranjo pensando no DJ: intro com poucos elementos para a mixagem de entrada, seção principal com tudo, quebra com espaço para respirar, outro com poucos elementos para a mixagem de saída. Demo de 5 a 7 minutos tem intro e outro de pelo menos 16 compassos cada.
- Arranjo pensando na pista: a energia sobe e desce em arcos. Subida longa, pico curto, quebra, subida de novo. Pico o tempo todo não é pico, é cansaço. O silêncio e o espaço entre os sons fazem parte da música.
- Teste de pista: ouve a demo em volume baixo e em mono. Se o kick e o baixo somem em volume baixo, o grave está fraco. Se o som some em mono, o grave está estéreo. Os dois defeitos se corrigem na separação de frequências, não no volume.

## 8. Como montar um mod eletrônico coeso e a demo dele

- Monta primeiro o trio kick, snare e sub. Se o trio não soa bem sozinho, nenhum synth salva o mod. O trio é o teste: ouve só os três por 16 compassos e decide se o mod tem centro.
- Depois entram hats e percussão: hihat fechado marcando as semicolcheias, aberto no contratempo, percussão preenchendo os buracos entre kick e snare sem roubar o grave.
- Depois o baixo de caráter: reese ou 303, afinado na nota raiz do kit, com low-cut perto de 90 Hz quando for mid bass para não brigar com o sub.
- Depois os riffs e efeitos: riffs de bassline synth, stabs e sons industriais só nos 5 slots duplos (LC, MC, HC, CL, MA), com no máximo 4 segundos por riff, na tonalidade do sub e do kick do mesmo botão.
- Por último o lead e o pad, se o estilo pedir: um lead por mod, pad afinado com o baixo, os dois em papéis diferentes.
- Coerência de estilo: todos os samples pertencem ao estilo declarado do mod. Kick distorcido de hard techno com snare acústica de jazz, ou sub de DnB com hats de house, deixam o mod sem identidade. Consulta `ia-estilos` antes de montar o kit: cada estilo define BPM, papel do baixo, padrão do bumbo e papel da 303.
- A demo RBS: 5 a 7 minutos, hard techno 159 a 160 BPM, DnB 170 a 176 variando entre as demos. Estrutura intro, desenvolvimento, quebra, fim, com automação marcando cada seção e efeitos de transição uma vez por seção.
- A demo é o teste do mod: ouve a demo e anota o que soa errado antes de abrir qualquer arquivo. Sample desafinado, kick sem soco, grave brigando, estilo misturado: tudo aparece na primeira audição da demo.
- Catálogo de timbres: os valores de fábrica das máquinas (808, 909, 707) e os presets de 303 estão em `reborn-timbres`. Usa os presets como ponto de partida e ajusta para o estilo, em vez de começar do zero.
- O motor de geração (`ia-patterns`) gera patterns e a música completa offline: Markov, ritmos euclidianos, 37 escalas, GENERATE, ALTER e SHIFT, com seed determinística. O motor gera o esqueleto; o ouvido e esta skill decidem se o resultado levanta a pista.


## Harmonia Camelot (ordem do dono, 13/12/2026)

- Tonalidade Camelot declarada e slots afinados na roda do mod: método em `reborn-teoria-musical` §10; aplicação prática (análise sample a sample, reorganização por troca) em `reborn-criacao-mods-songs` §"Harmonia Camelot".


- Compatibilidade harmônica entre kits/mods/303 (Círculo de Quintas, Roda de Camelot, ±1/relativo/+2) e afinação de kick/toms na tônica: `reborn-teoria-musical` §10 — esta skill não repete a tabela.

## Decides

- D-1: especificações do dono para as demos (09/12/2026 01:24): 303 GRAVE, 5 a 7 minutos por demo, hard techno 159 a 160 BPM, DnB 170 a 176 variando entre as demos. Fonte: `~/workspace/tools/mods-o dono-matic/demo-specs-o dono.md`.
- D-2: o sub é seno limpo e mono em 30 a 90 Hz, e o reese usa serras desafinadas de ±25 a 38 cents com notch varrendo de 200 Hz a 2 kHz. Valores herdados de `reborn-samples` e de `ia-estilos`, seção "Baixo arrasador".
- D-3: automação gravada vive na track TRAK e o controle volta para a automação da track ao fim do trecho gravado; o tempo é global e não tem automação. Verificado no código em `crates/orb-engine/src/song.rs` e `crates/orb-engine/src/compare.rs`.
- D-4: teto de menos 6 dBFS por sample, com ganho igual a min(1.0, 16384 dividido pelo pico). Herdado de `reborn-samples`, D-1, estratégia Black Tie, o dono 09/12/2026 01:11.

## O que ficou de fora (Decide)

- As faixas de frequência desta skill são valores típicos de produção musical, não medições dos samples do banco do dono. Se um sample real medir fora da faixa típica do seu tipo, vale a medição, não a faixa escrita aqui.
- Não foi verificado como a automação interage com a coluna MIX do Reborn, nem se o motor aplica sidechain automático entre kick e baixo. Antes de afirmar qualquer um dos dois, medir no app ou no código em `crates/orb-engine/src/`.
- Não foi verificado se o motor do Reborn aplica choke entre hihat fechado e aberto, nem como os dois sons de um slot duplo se comportam quando disparam juntos. Antes de afirmar qualquer um dos dois, medir no app ou no código em `crates/orb-engine/src/samples.rs`. Herdado de `reborn-samples`.
- Os detalhes de FM (razões de modulação) e de wavetable são teoria geral de síntese, não parâmetros do motor do Reborn. Servem para escolher e desenhar samples, não para ajustar o motor.

## Skills relacionadas

- `reborn-samples` para os tipos de sample, as regras de harmonia do mod, o mapa de 46 slots e como analisar um mod. É a base; esta skill não repete o que está lá.
- `ia-estilos` para BPM, papel do baixo, do bumbo e da 303 em cada estilo, incluindo a seção "Baixo arrasador" sobre sub e reese.
- `reborn-timbres` para o catálogo de timbres 808, 909 e 707, os presets de fábrica da 303 e os valores extraídos dos plugins Roland.
- `ia-patterns` para o motor de geração de patterns e música completa (Markov, euclidiano, escalas, GENERATE, ALTER, SHIFT).

- `reborn-criacao-mods-songs` para o guia prático de criar um mod harmonioso e a demo RBS dele, do zero à validação (usa esta skill como base).
