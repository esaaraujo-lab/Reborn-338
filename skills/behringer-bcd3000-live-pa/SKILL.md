# Behringer BCD3000 no Live PA

Use esta skill quando o usuario quer usar a Behringer BCD3000 (ou a BCD2000) com o Live PA, o app standalone `live` do Reborn-338. Ela cobre o mapa que ja vem embutido no app, o que o MIDI Learn pode e nao pode acrescentar, os LEDs e o mapa Traktor `.tsi` que o usuario ja tem.

## Identificar o software e o aparelho

- Confirme que o software e o Live PA (`live`, crates `orb-live` e `orb-live-pa` do Reborn-338), nao o Traktor nem o Ableton Live. O binario que o usuario mandou, `live_0_o4s3.bin`, e um Mach-O x86_64 de 19 MB com as strings `Live PA`, `crates/orb-live-pa/src/midi.rs`, `crates/orb-player/src/midi.rs` e os nomes `bcd3000` e `Behringer BCD3000`.
- Confirme o modelo pelo nome da porta MIDI. O app identifica a porta por substring, sem diferenciar maiusculas: `bcd3000` ou `bcd 3000` vira BCD3000, `bcd2000` ou `bcd 2000` vira BCD2000. Um BCD2000 sozinho troca o mapa para o dele. Sem nenhum BCD, o mapa padrao continua o da 3000.
- Trate o BCD3000 como o aparelho do usuario, salvo prova em contrario. Os dois modelos compartilham quase todo o mapa e so trocam PLAY e CUE entre si.

## Usar o mapa embutido antes de aprender qualquer coisa

- Nao mapeie nada a mao antes de ler o mapa embutido em `references/bcd3000-live-pa-map.md`. Ele ja cobre os 20 CCs, as 37 notas e os 25 LEDs, e e o que o app faz sem nenhum `learn.json`.
- Lembre que no Live PA nao ha decks nem crossfader de DJ. Os faders PITCH viram tempo master (A) e shuffle (B), os rotativos e o banco FX Data agem no instrumento em foco, e os botoes viram foco, cue, loop, kill e scratch. O crossfader (CC 1) nao tem funcao no mapa embutido e o PHONES MIX (CC 17) tambem nao faz nada sozinho.
- Lembre que PLAY e CUE sao trocados entre os modelos. Na 3000, PLAY A e a nota 18 e CUE A e a nota 19; PLAY B e a nota 26 e CUE B e a nota 27. Na 2000, os pares sao 19/18 e 27/26. Errar aqui inverte os botoes.
- Verifique o foco antes de culpar um knob. Os rotativos LOW, MID, HIGH e GAIN e o banco FX Data 1 a 4 agem na instancia (A ou B) do lado do controle e no instrumento em foco daquela instancia. A ordem do foco e 303-1, 303-2, 808, 909 e 707, sem volta no fim. FX seta para cima (nota 33) avanca, FX seta para baixo (nota 32) volta, ACTION (nota 34) volta para a 303-1 e tambem faz TAP de tempo.
- Explique o soft takeover quando um knob parecer morto. Os rotativos e o banco FX so passam a valer quando o controle fisico alcanca o valor que o software ja tem. Mexer o knob ate cruzar o valor atual destrava. Isso nao e defeito do mapa.
- Trate o jog pelo modo em que ele esta. Sem SCRATCH segurado, o jog A escolhe pattern (303) ou voz e lane (808, 909 e 707) e o jog B faz o mesmo na instancia B. Com SCRATCH segurado, o jog rola a posicao, um beat por passo. Os jogs mandam CC relativo, 63 para tras e 65 para frente, e a aceleracao do jog liga com CC 99.

## Completar o mapa com o MIDI Learn

- Use o Learn so para o que o mapa embutido nao cobre. O Learn liga um CC a um alvo: um knob ou botao de um aparelho da instancia em foco, ou um controle de transporte ou de playlist. Os alvos de transporte ficam em `references/bcd3000-live-pa-map.md`.
- Respeite o limite duro do BCD3000 no Learn. O Learn so liga CCs, nunca notas. Os botoes do BCD mandam notas, entao nenhum botao novo entra pelo Learn. So sobram CCs livres, e sao poucos.
- Nao aprenda por cima de um CC que o mapa embutido ja usa. Um CC ligado aos dois dispara os dois ao mesmo tempo, e o proprio painel do app avisa isso. Os CCs 3 a 10 e 13 a 17 sao o mapa padrao do BCD, e os CCs 0, 2, 11, 12, 18 e 19 tambem ja tem funcao no Live PA.
- Use os dois CCs reaproveitaveis. O CC 1 (crossfader) e o unico CC sem funcao no Live PA, e o CC 17 (PHONES MIX) e consumido pelo mapa mas nao faz nada, entao pode ser reaproveitado. O `learn.json` pronto em `~/workspace/your_files/BCD3000-Live-PA/learn.json` usa exatamente esses dois: CC 1 para Master e CC 17 para PlaylistNext.
- Avise como o CC 17 se comporta como botao. Um alvo de botao dispara quando o valor passa de 64. Girar o PHONES MIX para cima de 64 avanca uma faixa da playlist, e so dispara de novo depois de voltar para baixo de 64 e subir outra vez. Se isso for incoveniente, troque o alvo do CC 17 por PlaylistPrev ou apague essa linha do arquivo.
- Instale o `learn.json` pronto no diretorio de dados do app e so depois abra o app. No macOS e `$HOME/.config/live/learn.json`, ou `$LIVE_DIR/learn.json` quando a variavel `LIVE_DIR` existe. Feche o app antes de copiar, copie o arquivo, e abra de novo. O app carrega o arquivo na abertura e grava de volta toda vez que o mapa aprendido muda.
- Prefira fazer o Learn na tela quando o usuario quiser outro alvo. Abra o painel Learn, escolha Knob, Button ou Anchor, escolha o aparelho e o controle, aperte Learn e mova o controle. Para transporte, use os botoes de Learn por instancia (Play, Cue, Re-sync, Tempo, Volume, EQ low, mid e high, Prev song e Next song) e os botoes Next e Prev da playlist.
- Nao use os botoes do BCD para aprender anchors. Um anchor se aprende com um note-on, e qualquer nota do BCD tambem dispara a acao embutida daquele botao. Anchors sao para teclado, nao para os botoes do BCD.
- Lembre que o Learn do Live PA escuta o canal 1. O roteador do Live PA nunca recebe outra configuracao de canal, entao o canal de mapeamento fica em 0, que e o canal MIDI 1, o mesmo canal padrao do BCD. Nao mande o usuario trocar o canal do aparelho para 16: isso vale para o app principal, nao para o Live PA. Se uma versao futura passar a configurar o canal, revise este ponto no codigo antes de orientar.

## Acender os LEDs e conectar o aparelho

- Diga que o app ja cuida dos LEDs sozinho ao abrir. Na abertura ele envia CC 99 com valor 127 (aceleracao do jog ligada) e CC 100 com valor 127 (data request, o aparelho devolve o estado dos knobs e faders). Depois ele envia so o que mudou nos 25 LEDs, com throttle de 30 ms. Valor 64 a 127 acende, 0 a 63 apaga.
- Nao prometa o significado impresso no painel para todos os LEDs. No Live PA varios LEDs foram remapeados e a tabela em `references/bcd3000-live-pa-map.md` mostra o significado real no codigo atual, incluindo CUE SELECT B como gravacao e CUE SELECT A como modo song.
- Oriente a ligacao fisica antes de qualquer diagnostico. Use porta USB 2.0 direta ou hub USB 2.0 com alimentacao, nunca USB 3.0 sozinho quando houver escolha, porque aparelhos antigos como o BCD3000 costumam falhar em USB 3.0. No Hackintosh do usuario o BCD3000 esta na porta 2 do controlador EHC1 (0x1a), traseira, e o mapa USBPorts v3 ja cobre essa porta.
- Quando nada responder, peca para verificar nesta ordem: o app mostra `BCD3000` no cabecalho, o aparelho aparece como porta MIDI no sistema, o canal esta em 1, e o CC 100 foi enviado ao conectar. Um knob que so mexe depois de cruzar o valor atual e soft takeover, nao falha de ligacao.

## Reaproveitar o mapa Traktor sem misturar com o Live PA

- Trate o `.tsi` como referencia de Traktor, nunca como arquivo que o Live PA le. O Live PA nao importa `.tsi`. O arquivo do usuario, `Behringer_-_BCD3000.tsi`, e um `Generic MIDI` versao 1.2.0 (C7414), com 131 entradas, 95 de entrada e 36 de saida, e roteamento interno Master nas saidas 0 e 1 e Monitor nas saidas 2 e 3, a 44,1 kHz.
- Use a tabela decodificada em `~/workspace/your_files/BCD3000-Live-PA/bcd3000-traktor-tsi-decodificado.csv` quando precisar do detalhe, e o resumo em `references/bcd3000-live-pa-map.md` quando bastar o essencial. A decodificacao foi feita com a biblioteca `py-ni-traktor-tsi`, ligando cada entrada `CMAI` ao nome MIDI da entrada `DCBM` pelo campo `midi_idx`.
- Nao invente nomes para os comandos que a tabela moderna nao conhece. Os IDs 129, 225, 330, 331, 332, 340 a 347, 350 a 355 e 360 nao constam na lista moderna usada na decodificacao. Pelo contexto, os de 340 a 347 e 350 a 355 sao quase certamente knobs e botoes de FX Units do Traktor 3 LE, condicionados pelo Modifier 1 ao deck A ou B, mas isso precisa de confirmacao no Controller Manager do Traktor antes de virar afirmacao.
- Compare os mapas pelo numero MIDI, nao pelo nome do botao. O mesmo CC 13, por exemplo, e FX Data 1 no manual, Play no `.tsi` antigo com Modifier, e banco de FX do instrumento em foco no Live PA. Sao tres mapas diferentes sobre o mesmo aparelho.

## Verificar antes de entregar

- Confira cada numero MIDI contra o manual oficial, capitulo 6, tabelas 6.1 a 6.8, e contra o documento `memory/dj-live-bcd.md` do repositorio, antes de afirmar que um controle faz algo.
- Confira cada acao do Live PA contra o codigo em `crates/orb-live-pa/src/midi.rs` (funcao `bcd_action`), `crates/orb-live-pa/src/bcd.rs` (banco FX e LEDs) e `crates/orb-live-pa/src/performance.rs` (funcao `apply_live`), e cada acao aprendida contra `crates/orb-live/src/learn.rs` e `crates/orb-live/src/app.rs`.
- Valide um `learn.json` antes de entregar. Ele precisa ter `anchors` com 5 entradas, `cc` como lista, `kind` 0 para knob, 1 para botao e 2 para DJ, `device` de 0 a 8, e `dj` preenchido quando `kind` e 2, com codigos como `Master`, `PlaylistNext`, `Play:A` e `EqLow:B`.
- Diga o que nao foi testado com o aparelho. O mapa embutido foi verificado no codigo e nos testes do repositorio, e o `learn.json` pronto foi validado contra o formato de `load_learn`, mas nenhum dos dois foi testado com um BCD3000 fisico ligado nesta sessao.

## Available connectors

- Nenhum conector e necessario para este trabalho. O mapa vive no codigo do Reborn-338 e no arquivo `learn.json`, e a decodificacao do `.tsi` usa a biblioteca Python `py-ni-traktor-tsi`.
