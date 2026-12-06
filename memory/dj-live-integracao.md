# Modo DJ LIVE — desenho da integração (frente `dj-live`, P0–P2)

Spec: `memory/dj-live-plano.md` (no checkout principal). Mapas BCD:
`memory/dj-live-bcd.md`. Esta nota registra COMO as fases P0–P2 se ligam ao
código existente, o que ficou para a P3 e os Decides propostos (não decididos
aqui — o aval geral do Elton cobre as opções registradas na spec; o resto é
proposta para ele ou para o QC).

## P0 — player com dois motores (nativo)

- `crates/orb-player/src/dj.rs` (novo): `DjMix` + `mix_stereo` — a mistura
  pura, sem áudio: por deck, ganho do deck × ganho do crossfader (potência
  igual: A = cos(x·π/2), B = sin(x·π/2), x = posição 0..1); master no fim;
  split cue (P4, ver abaixo) troca a saída: L = master, R = deck em cue.
  Função pura sobre fatias `[f32]` intercaladas, testada com buffers
  sintéticos. O callback continua em f32, como já é (`Output::fill`).
- `crates/orb-player/src/output.rs`: `Output` ganha `deck_b: Option<Audio>`
  + `dj_mix: DjMix` + um segundo `Resample`. Com deck B presente, `fill`
  renderiza os dois motores no mesmo bloco (um só stream, um só relógio — sem
  drift entre decks) e mistura com `mix_stereo`. Sem deck B, o caminho é o
  de antes, byte a byte: nada muda no áudio do rack.
- Web (P3): dois nós `AudioWorkletNode "orb-engine"` + dois `GainNode` (ganho
  por deck) + crossfader (dois ganhos complementares) até o destino — o grafo
  do Web Audio mistura; ver `web/mod.rs:242`, `remote.rs` (`RECIPES = 8`,
  `KITS = 4` — dois decks cabem). Não implementado nesta frente.
- Memória/CPU: 2× o render de um motor (f64, bit-exato). Risco registrado na
  spec §1.4: o build Windows do standalone hoje é O0 — dois motores em O0
  precisam de teste real no aparelho do Elton, não nesta VM.

## P1 — decks (modelo + LOAD + transporte por deck)

- `crates/orb-ui/src/dj.rs` (novo): `DeckId` (A/B), `Deck`, `DjState`.
  - `Deck`: a música carregada (título, BPM do arquivo, total de compassos
    do FIM DO CONTEÚDO — maior tick dos tracks ÷ 768 + 1, não o fim do loop;
    `Song::tracks: [Vec<TrackEvent>; 9]`, `TrackEvent.tick`), pitch ±8%
    (BPM efetivo = BPM do arquivo × (1 + pitch)), ganho, tocando/pausado,
    cue, sync, e a fila `pending_cmds: Vec<DjEngineCmd>` — os comandos que o
    motor do deck precisa receber (`Play`, `Stop`, `Locate(tick)`,
    `Tempo(bpm_x1000)`, `LoadNext`, `LoadPrev`).
  - Por que a fila: o `DjState` é modelo puro (testável sem áudio); quem
    tem o motor do deck (a visão P3, com o segundo `Audio` nativo ou o
    segundo nó worklet na web) drena a fila e envia cada comando ao motor
    certo (`Engine::play` / `stop` / `locate` / `set_tempo` /
    `set_position` / `relocate`). O `App.doc` do rack NÃO é tocado: ao
    entrar no DJ, o deck A copia a música atual do rack; ao sair, o rack
    volta intocado e os decks são descartados.
  - `Waveform`: 96 colunas sobre a música inteira; cada coluna guarda o pico
    máximo visto enquanto o playhead passa por ela (alimentada pelos `taps`
    do `Audio` de cada deck — o pico do bloco renderizado). O playhead é a
    coluna do tick atual. A grade de compassos vem de `tick / 768`.
  - `DjState`: decks A/B, crossfader 0..1, master, `split_cue: bool`, modo
    Simples/Reborn, `active: bool`, controlador selecionado (BCD3000 /
    BCD2000 / nenhum), e o mapa de notas do controlador ativo.
- LOAD por deck: arquivo local (o abrir que já existe) + coleção/rádio
  (`collection.rs`, `radio.rs`) — a execução do LOAD (abrir o arquivo,
  `Engine::load`) é P3; nesta frente o deck só registra o pedido
  (`LoadNext`/`LoadPrev` na fila) e o estado `Empty`/`Loaded`.
- Deck B começa vazio (Decide 3 da spec, coberto pelo aval: arquivo local +
  coleção/rádio; deck B vazio até o DJ carregar).

## P2 — sync (pitch ±8% + SYNC de um toque + nudge)

- `sync_deck(mestre, escravo) -> (tempo_bpm_x1000, tick_alinhado)` (puro, em
  `dj.rs`): o escravo copia o BPM EFETIVO do mestre (`set_tempo`) e alinha a
  posição ao PRÓXIMO COMPASSO do mestre (`set_position`/`relocate`).
  Próximo compasso = `((tick_mestre / 768) + 1) * 768`. Depois do alinhamento
  o escravo segue no seu próprio tempo, igualado — NÃO é trava contínua
  (Decide 1 da spec: SYNC de um toque na v1, coberto pelo aval).
- `nudge`: `Jog` (CC relativo 63 = −1, 65 = +1) e `NudgeBack`/`NudgeFwd`
  (botões BEND) deslocam a posição em fração de compasso via `set_position`:
  um passo = 1/24 de compasso (32 ticks — um 16º a 4/4). O valor exato é
  detalhe de implementação, não Decide.
- Gate P2 (spec): dois `.rbs` de BPMs diferentes casados e alinhados, medido
  no render. Nesta frente o gate é o teste de `sync_deck` (tempo copiado +
  tick no próximo compasso) + o teste de mistura; o render com dois `.rbs`
  reais é P5 (set ao vivo).

## MIDI Learn genérico nos controles DJ

- `crates/orb-player/src/dj.rs`: `DjControl` — o alvo do Learn e do mapa BCD:
  `Play/Cue/Sync/Pitch/Gain/Jog/NudgeBack/NudgeFwd/LoadPrev/LoadNext` por
  deck, `Xfade`, `Master`. (EQ por deck NÃO entra: o DSP da EQ por deck não
  existe — ver "Fica para depois".)
- `crates/orb-player/src/midi.rs`:
  - `LearnedTarget::Dj(DjControl)` — o mapa aprendido (`LearnedMap.cc`)
    aceita alvos DJ; `LearnedTarget::action` devolve `Action::Dj`.
  - `Action::Dj { control, value }` — ação de visão (`command()` = `None`,
    como `Bank`/`Focus`): o roteador não manda nada ao motor do rack; quem
    aplica é o `DjState`.
  - `MidiRouter::tick`: uma ação aprendida SEM comando ia para o vazio
    (o `drain` só empurrava `Some(c)`); agora vai para `self.actions`, a
    mesma fila que `take_actions` drena — sem isso o Learn de DJ seria
    aprendido e descartado.
  - `MidiRouter::take_dj_actions()`: drena só `Action::Dj` de `self.actions`
    e deixa as demais (Bank/Focus/...) na fila.
  - Mapa de notas DJ no roteador (`dj_note_map`, `set_dj_note_map`): em
    `feed`, uma nota no canal de mapeamento que bata no mapa DJ vira
    `Action::Dj` (note-on = valor 127, note-off = 0) e NÃO segue para as
    notas ao vivo nem para o Standard Mapping. O mapa vazio desliga o
    desvio (o rack não muda). O App põe o mapa do controlador ativo ao
    entrar no modo DJ e limpa ao sair (P3).
  - Canal: o DJ escuta no canal de mapeamento (o mesmo do Learn) — o BCD
    precisa estar nesse canal (ver `dj-live-bcd.md`).
- `crates/orb-ui/src/settings.rs`: o `[midi.learn]` persiste alvos DJ como
  `"{cc}:dj:{controle}:knob|button"` (ex.: `11:dj:pitch_a:knob`). Entrada
  malformada é ignorada, como as demais. O nome do controle é estável
  (`pitch_a`, `gain_b`, `xfade`, …) — renomear quebra arquivos antigos.
- `crates/orb-ui/src/midi.rs`: `MidiRuntime::take_dj_actions()` delega ao
  roteador.
- `crates/orb-ui/src/app.rs`: o `App` ganha o campo `dj: DjState`
  (inativo por padrão); no trecho do tick MIDI, com o DJ ativo, drena as
  ações DJ e aplica em `self.dj` (`DjState::apply_action`). As ações que
  precisam do motor viram `DjEngineCmd` na fila do deck — a visão P3 drena.
- Mapas padrão BCD (`bcd3000_map`, `bcd2000_map`, em `dj.rs`): notas →
  `DjControl` e CCs → `LearnedTarget::Dj`, com a troca PLAY/CUE por modelo
  (ver `dj-live-bcd.md`). O Learn genérico vale por cima: um CC reaprendido
  substitui o padrão.
- Learn de BOTÃO DJ por nota (apertar PLAY e ele virar o alvo): NÃO nesta
  frente — o Learn hoje só liga CC a alvo e nota a âncora de dispositivo.
  Proposta (P4): `LearnTarget::DjNote(DjControl)` + persistência
  `dj_notes` no `[midi.learn]`. Até lá, os botões usam o mapa padrão do
  modelo escolhido.

## Fica para depois (P3–P6, não decidir sozinho)

- **P3 — visão DJ** (§7 da spec): entrar/sair (§6), Modo Simples/Reborn,
  ondas em cima, decks lado a lado / empilhados no celular, layout próprio
  (nunca deformar; a lição do foco cortado). Gate: ao vivo no celular do
  Elton sem nada cortado.
- **P4 — master e cue**: medidor master do mix + split cue (`DjMix` já tem
  o caminho: `split_cue` troca a saída para L = master, R = deck em cue;
  falta a UI do botão e o segundo par de canais, quando houver) + EQ por
  deck (reaproveitar `eq_hi/eq_mid/eq_lo` da MIX como DSP pós-render por
  deck) + Learn de botão por nota (acima).
- **P5 — verificação**: set ao vivo de 15 min com dois `.rbs` do Elton.
- **P6 — AUTO MIX** (§9 da spec).
- Futuro (§8 da spec): scratch, loops por deck, FX por deck, gravação do
  set, trava contínua de sync, cue por segunda saída, seletor do Drive,
  Traktor/plugin DJ.

## Decides propostos (viram Decide formal se o Elton não cobrir com o aval)

- D-DJ-1 — passo do nudge: 1/24 de compasso (32 ticks) por passo de jog.
  Proposta acima; o ouvido do Elton no teste P5 confirma ou ajusta.
- D-DJ-2 — Learn de botão DJ por nota (P4): `LearnTarget::DjNote` +
  `dj_notes` persistido. Proposta acima.
- D-DJ-3 — deck B vazio ao entrar (Decide 3, coberto pelo aval — registrado
  aqui só para constar: vazio, não "próxima da coleção").
