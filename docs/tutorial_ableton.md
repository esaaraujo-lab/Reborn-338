# Tutorial — Enviar notas p/ faixa no Ableton (e no Reaper)

Este tutorial é para quem é leigo no Ableton. Ele explica, clique a clique, como gravar as notas do Reborn 338 numa faixa do Ableton com o botão **"Enviar notas p/ faixa"** do plugin. Este mesmo texto abre dentro do plugin, no menu **Help** > **"Tutorial Ableton (Enviar notas)..."** — não precisa de internet nem de arquivo externo.

## 1. O que é MIDI, em linguagem simples

MIDI **não é som**. MIDI é uma partitura: ele só diz **qual nota**, **quando ela começa**, **quanto tempo dura** e **com que força** ela é tocada. O som vem do instrumento que toca essas notas. A mesma nota pode tocar num piano, num baixo, num sintetizador, numa bateria.

Pense numa partitura de papel: ela não faz som nenhum, só diz as notas, e qualquer músico pode tocar a mesma partitura no instrumento dele. O MIDI é a partitura do computador. Por isso você grava as notas **uma vez só** e depois troca o instrumento, o som e o efeito sem gravar de novo.

## 2. O que o botão "Enviar notas p/ faixa" faz

O plugin do Reborn tem uma **saída MIDI** chamada **"Note Output"**. Com o **"Enviar notas p/ faixa"** ligado, enquanto a música toca as notas saem **ao vivo** por essa saída, e a faixa que você preparar no Ableton grava essas notas num clipe.

- Ligue e desligue no plugin, no menu **File** > **"Enviar notas p/ faixa"** (fica logo depois de "Converter para MIDI..."). Ligado, o item fica marcado; clique de novo para desligar.
- Ao ligar, aparece uma **linha de status** no plugin dizendo quantas notas estão preparadas e o que falta para enviar. Ela é o seu termômetro: se algo estiver errado, ela diz o quê (a seção 8 explica cada mensagem).
- O que sai é a mesma nota que o plugin toca: a altura da nota, a força (o acento do 303 vira uma nota mais forte) e o slide (o 303 deslizando de uma nota para outra, sem atacar de novo).
- **As notas só saem com o Play do Ableton.** O Play de dentro do painel do plugin serve para ouvir e testar, mas **não envia** — a linha de status avisa isso na hora.
- A saída ao vivo manda **só notas, sem automação** (sem os giros de cutoff e afins). A automação vai no arquivo: menu **File** > **"Converter para MIDI..."** exporta a música inteira como arquivo `.mid`, com notas e automação. Os dois caminhos convivem: ao vivo para gravar na faixa, arquivo como reserva e para levar a automação.

Cada plugin tem **uma saída MIDI só** ("Note Output"). O rack manda todas as máquinas por essa saída, cada uma no seu canal:

| Máquina | Canal MIDI |
|---|---|
| 303-1 | 1 |
| 303-2 | 2 |
| 808 | 3 |
| 909 | 4 |
| Master (liga/desliga efeitos) | 16 |
| 707 | não manda nada nesta versão |
| Sampler | não manda nada nesta versão |

No Ableton, o canal sozinho **não separa** as máquinas: tudo que vem do rack cai junto num clipe só. Por isso, para ter uma máquina por faixa, use **um plugin de uma máquina só por faixa** (o single 303, o single 808, o single 909 — cada um tem a sua própria saída "Note Output" e envia as notas daquela máquina). É o jeito da seção 5. No Reaper dá para separar por canal (seção 7).

## 3. Ableton: onde fica cada coisa

- **Navegador (Browser)**: o painel da esquerda, onde você acha os plug-ins. Clique em **"Plug-ins"** e procure por **"Reborn"**. Carregue sempre a versão **VST3** do plugin, **não a AU**: no Ableton, a versão AU não manda MIDI para outra faixa. A VST3 manda.
- **Entrada/saída (I/O)**: a seção onde fica o **"MIDI From"** de cada faixa. Se ela não estiver aparecendo, mostre: menu **View** (no topo) > **"In/Out"**. Sem isso, o "MIDI From" não aparece.
- **Transporte**: a barra no topo da tela, com **Play** (triângulo), **Stop** (quadrado) e **Record** (botão redondo). É esse Play, o do Ableton, que faz as notas saírem.
- **Arm (armar)**: o botão redondo com um círculo, na faixa. Clicado, ele fica vermelho e a faixa está pronta para gravar.
- **Ativador da faixa**: o número da faixa. Clicar nele desliga a faixa (ela fica cinza) — é assim que você silencia a faixa do plugin depois de gravar.
- **Session e Arrangement**: as duas telas do Ableton. Session é a dos quadradinhos (clipes); Arrangement é a da linha do tempo. O passo a passo funciona nas duas, com os mesmos nomes de botão.

## 4. Passo a passo — um 303 só

1. **Abra o Ableton Live** e um projeto: menu **File** > **New Live Set** (projeto novo) ou **File** > **Open Live Set** (projeto que já existe).
2. **Mostre a seção de entrada/saída**: menu **View** > **"In/Out"**. Se o "MIDI From" já estiver aparecendo nas faixas, pule este passo.
3. **Crie uma faixa MIDI**: menu **Create** > **"Insert MIDI Track"** (ou **Ctrl+Shift+T** no Windows, **Cmd+Shift+T** no Mac). Essa é a **faixa do plugin**.
4. **Carregue o plugin do 303 nessa faixa**: no navegador (painel da esquerda), clique em **"Plug-ins"**, procure por **"Reborn"**, ache o **303** na versão **VST3** e **arraste** para a faixa. Também dá para clicar duas vezes nele com a faixa selecionada. A janela do plugin abre.
5. **No plugin, abra a música `.rbs`** que você quer gravar. Sem música carregada não há nota para enviar — a linha de status avisa. Se quiser, aperte o Play do painel só para conferir o som, e pare depois (esse Play não envia).
6. **Crie outra faixa MIDI**: menu **Create** > **"Insert MIDI Track"**. Essa é a **faixa que recebe as notas**. Ela não precisa ter instrumento nenhum para gravar — você ouve o som do plugin enquanto grava.
7. **Na faixa que recebe, diga de onde vêm as notas**: na seção de entrada/saída (I/O) dela, no primeiro menu **"MIDI From"**, escolha a **faixa do plugin** (por exemplo "1-Reborn 303"). No **segundo menu**, logo abaixo, escolha a saída MIDI do plugin, **"Note Output"**. **Não deixe em "Post FX"** — tem que ser a saída do plugin, senão as notas não chegam.
8. **Arme a faixa que recebe**: clique no botão **Arm** dela. Ele fica vermelho. O Monitor pode ficar no padrão ("Auto").
9. **No plugin, ligue o "Enviar notas p/ faixa"**: menu **File** > **"Enviar notas p/ faixa"**. Confira a **linha de status**: ela deve dizer **"Enviar notas ligado (N notas preparadas) — dê Play no Ableton"**. Se disser outra coisa, a seção 8 explica.
10. **No topo do Ableton, aperte Record e depois Play.** A linha de status do plugin muda para **"Enviando notas p/ faixa (N notas preparadas)"** e as notas vão aparecendo no clipe da faixa que recebe, enquanto a música toca.
11. **Deixe tocar até o fim da parte que você quer** e aperte **Stop** no topo. As notas estão gravadas no clipe.
12. **Clique duas vezes no clipe** para ver as notas no piano roll, embaixo.
13. **Para ouvir só a faixa gravada**: clique no **número da faixa do plugin** (o ativador) para desligar ela — fica cinza. Coloque o instrumento que quiser na faixa das notas: elas tocam nesse instrumento.

## 5. Passo a passo — máquinas separadas (um single por faixa)

Cada single (303, 808, 909) tem a sua própria saída "Note Output". Carregando um single por faixa, cada máquina cai na sua faixa, separada, numa gravação só:

1. **Crie uma faixa MIDI para cada máquina** que você quer gravar (por exemplo, uma para o 303 e uma para o 808): menu **Create** > **"Insert MIDI Track"**. Dê um nome a cada uma clicando duas vezes no nome da faixa.
2. **Carregue o single daquela máquina em cada faixa**: navegador > **"Plug-ins"** > procure **"Reborn"** > arraste o single da máquina, versão **VST3**, para a faixa dela. Abra a **mesma música `.rbs`** em cada single.
3. **Crie uma faixa MIDI para receber cada máquina**. No **"MIDI From"** de cada faixa que recebe, escolha a **faixa do single daquela máquina**; no segundo menu, **"Note Output"** (nunca "Post FX").
4. **Arme todas as faixas que recebem**: o botão **Arm** de cada uma, todos vermelhos.
5. **Em cada single, ligue o "Enviar notas p/ faixa"** (menu **File**) e confira a linha de status de cada um: **"Enviar notas ligado (N notas preparadas) — dê Play no Ableton"**.
6. **No topo, aperte Record e depois Play.** Cada máquina cai na sua faixa, ao mesmo tempo.
7. **Aperte Stop** quando terminar. Depois desligue as faixas dos singles (o número de cada uma) e trabalhe cada faixa gravada com seus instrumentos e efeitos.

## 6. Passo a passo — o rack completo (tudo junto num clipe só)

Se você carregar o rack completo numa faixa só, ele manda 303-1, 303-2, 808 e 909 pela mesma saída "Note Output", cada um no seu canal (1, 2, 3 e 4), e o Ableton junta tudo no mesmo clipe. Não é erro: é assim que o Ableton trata uma saída só. Para sair separado, use a seção 5 ou o Reaper (seção 7).

1. **Carregue o rack numa faixa MIDI**: como nos passos 1 a 5 da seção 4, mas com o plugin **"Reborn 338"** (o rack completo, versão **VST3**), e abra a música `.rbs`.
2. **Crie uma faixa MIDI para receber**: menu **Create** > **"Insert MIDI Track"**. No **"MIDI From"** dela, escolha a **faixa do rack**; no segundo menu, **"Note Output"** (não "Post FX").
3. **Arme a faixa que recebe** e **ligue o "Enviar notas p/ faixa"** no rack (menu **File**), conferindo a linha de status.
4. **No topo, aperte Record e depois Play.** Todas as máquinas caem juntas no mesmo clipe, cada uma no seu canal. Depois você separa por canal na mão, se quiser.
5. **Aperte Stop** quando terminar e desligue a faixa do rack (o número dela) para ouvir só a faixa gravada.

## 7. Reaper (resumo)

No Reaper o caminho é parecido: crie uma faixa, ponha a entrada MIDI dela como a saída da faixa do plugin ("Note Output"), arme e grave com o Play do Reaper. A diferença é que o Reaper **filtra por canal MIDI na entrada** — com o rack, dá para criar uma faixa por máquina e filtrar cada uma pelo canal dela (303-1 canal 1, 303-2 canal 2, 808 canal 3, 909 canal 4), sem precisar de um single por faixa. O detalhe passo a passo do Reaper está na documentação do plugin.

## 8. Problemas comuns — leia a linha de status

Quando o "Enviar notas p/ faixa" está ligado, a linha de status do plugin diz exatamente em que pé está. Cada mensagem:

- **"Enviar notas ligado (N notas preparadas) — dê Play no Ableton"**: está tudo pronto, só falta o Play do Ableton (com Record, para gravar). Se mesmo assim nada cair na faixa, confira o "MIDI From" da faixa que recebe (faixa do plugin + **"Note Output"**, não "Post FX"), se ela está armada (Arm vermelho) e se o plugin é a versão **VST3**, não AU.
- **"mas o Play do painel não envia — dê Play no Ableton"**: você apertou o Play de dentro do plugin. Esse Play é só para ouvir; para enviar, pare ele e dê Play **no Ableton**.
- **"mas sem música .rbs carregada — abra uma música"**: o plugin está sem música. Abra a música `.rbs` no plugin e a linha passa a mostrar as notas preparadas.
- **"mas nenhuma nota preparada"**: a música carregada não tem notas para enviar (ou a máquina deste single não toca nela). Confira se abriu a música certa e se o single é da máquina que toca nela. Lembre que o **707 e o sampler não enviam** nesta versão.
- **"não deu para preparar as notas"**: algo na música impediu preparar o envio; a mensagem traz o motivo. Tente abrir a música de novo.
- **"Enviando notas p/ faixa (N notas preparadas)"**: está enviando agora, com o Play do Ableton. Se a faixa não grava mesmo assim, o problema está no lado do Ableton: "MIDI From", segundo menu em "Note Output", Arm ligado.
- **"o host descartou K eventos"** no fim da linha: o Ableton recusou algumas notas. A gravação pode ficar faltando notas; pare, confira a faixa que recebe e grave de novo.
- **Não aparece linha de status nenhuma**: o "Enviar notas p/ faixa" está desligado. Ligue no menu **File** do plugin.
- **"O MIDI From não aparece"**: a seção de entrada/saída está escondida. Menu **View** > **"In/Out"**.
- **"Todas as máquinas caíram juntas numa faixa só"**: com o rack é assim mesmo no Ableton (uma saída só). Para separar: um single por faixa (seção 5) ou Reaper com filtro por canal (seção 7).
- **"As notas vieram, mas o som é outro"**: normal. MIDI é só a nota; o som é do instrumento da faixa. Troque o instrumento.
- **"O plugin continua tocando junto"**: depois de gravar, desligue a faixa do plugin clicando no número dela.
- **"As notas vieram fora do tempo"**: use o quantizar do Ableton para alinhar as notas na grade.
- **"Cadê a automação do cutoff?"**: a saída ao vivo manda só notas. A automação vai no arquivo: menu **File** > **"Converter para MIDI..."** exporta a música com notas e automação em `.mid`; importe o arquivo na faixa e mapeie os controles no instrumento.

## 9. Depois de gravar

- As notas são suas: mover, apagar, copiar, quantizar e trocar o instrumento, sem perder o ritmo.
- O plugin não precisa mais tocar; as notas já estão na DAW.
- Troque o som de cada máquina por qualquer instrumento (um 808 de verdade, um baixo, um synth) e monte seu arranjo e efeitos em cima.

## 10. Glossário

- **MIDI**: a "partitura" digital. Notas, não som.
- **Note Output**: o nome da saída MIDI do plugin, que aparece no segundo menu do "MIDI From". É por ela que as notas saem ao vivo.
- **Canal MIDI**: um dos 16 caminhos de notas dentro de uma saída. No rack, cada máquina manda no seu (303-1 canal 1, 303-2 canal 2, 808 canal 3, 909 canal 4, Master canal 16).
- **Single**: o plugin de uma máquina só (303, 808 ou 909), com a sua própria saída "Note Output". Um por faixa separa as máquinas no Ableton.
- **Rack**: o Reborn completo (303-1, 303-2, 808, 909 e 707 juntos), uma saída só para todas as máquinas.
- **Clipe**: o bloquinho com as notas, dentro de uma faixa do Ableton.
- **MIDI From**: de onde a faixa recebe as notas. Primeiro menu: a faixa do plugin. Segundo menu: **"Note Output"**.
- **Post FX**: as notas depois dos efeitos da faixa. Não é o que você quer aqui — escolha **"Note Output"**.
- **Arm (armar)**: deixar a faixa pronta para gravar; o botão fica vermelho.
- **Monitor**: se a faixa deixa passar as notas ao vivo. O padrão ("Auto") já serve para gravar.
- **Linha de status**: a frase que o plugin mostra com o envio ligado, dizendo quantas notas estão preparadas e o que falta. Se nada acontece, leia ela primeiro.
- **Velocity (velocidade)**: a força da nota. O acento do 303 vira uma nota mais forte.
- **Slide**: o 303 desliza de uma nota para outra, sem atacar de novo.
- **Quantizar**: alinhar as notas na grade do tempo.
- **DAW**: o programa de produção musical (Ableton, Reaper).
- **VST3 e AU**: os dois formatos de plugin no Mac. Para enviar MIDI no Ableton, use **VST3**.
