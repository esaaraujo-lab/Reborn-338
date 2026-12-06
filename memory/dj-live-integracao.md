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
  (nunca deformar; a lição do foco cortado). **Pitch na lateral (decisão do
  Elton 06/12/2026 18:06): fader de pitch vertical na lateral externa de
  cada deck (A à esquerda, B à direita; no celular, espelhado), com o BPM
  efetivo e o compasso junto a ele — sai o slider horizontal embaixo de
  cada deck dos mockups** (spec §2.3 e §7 atualizados; mockups
  `dj-live-mockup*.jpg` regenerados). Gate: ao vivo no celular do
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

## P3 — visão DJ (frente própria, a partir de `31c2c8f`)

A frente anterior fez só o layout do pitch (§2.3/§7) + o rebase sobre o
main `e6f5ca4` e terminou; esta frente implementa a visão. Estado na
entrada: `dj-live` HEAD `31c2c8f`, `memory/dj-live-integracao.md`
modificado sem commitar (esta nota, a seção P3) — commitar junto com o
primeiro commit de código.

### P3.1 — ponte nativa: o `Output` mora no callback, a UI não o alcança

`Output` é criado dentro de `output::open` e movido para o closure do
stream cpal; o `Stream` não o guarda e o `Controller` não o alcança. A P0
deixou `Output::set_deck_b`/`set_dj_mix` sem chamador na UI. A ponte (sem
trava no caminho de áudio):

- `DjSlot` (novo, `output.rs`, `Arc`-compartilhado): o mix em átomos
  (`xfade`, `gain_a`, `gain_b`, `master` como `AtomicU32` de bits f32;
  `split_cue` `AtomicBool`; `cue_deck` `AtomicU8` 0/1/2) + uma geração
  (só aplica o mix quando a geração muda — o `set_dj_mix` direto dos
  testes P0 continua valendo) + `deck_b: Mutex<Option<Audio>>` com
  `take_back: AtomicBool` para a entrega/devolução do motor do deck B.
- `Output::fill`, por bloco: aplica o mix do slot quando a geração mudou;
  com `try_lock` (nunca bloqueia o áudio): se `deck_b` está vazio e o slot
  tem um `Audio`, assume-o (e monta `resampler_b`); se `take_back` está
  posto e há deck, devolve-o ao slot. `Output::with` cria o slot;
  `open()` devolve-o no `Stream`; o `Controller` guarda o estado DJ
  (`deck_b: Option<Audio>`, `dj_mix: DjMix`) e o reaplica a cada abertura
  de stream (o device perdido reconstrói o stream — o deck não some).
- `DjMix::deck_gains() -> (f32, f32)` (novo, `dj.rs`): os ganhos
  escalares por deck (ganho do deck × crossfader de potência igual ×
  master) — o mesmo número que `mix_in_place` aplica por amostra; o
  grafo web usa-o nos `GainNode`s.
- `Controller::set_deck_b` / `take_deck_b` (2 s de espera, como
  `Stream::stop`) / `set_dj_mix`.

### P3.2 — ponte web: segundo nó, sem fechar o contexto

`WebOutput` tem UM nó (`Inner`), e o `Drop` de `Inner` fecha o
`AudioContext` — um segundo `Inner` no mesmo contexto fecharia o
contexto ao sair do DJ. E `add_module` de novo registraria o processador
`"orb-engine"` duas vezes no mesmo contexto. Então:

- `DjGraph` (novo, `web/mod.rs`): o segundo nó (criado SEM `add_module`,
  o módulo já está registrado; sem `on_state`, só `on_message` para a sua
  mailbox) + `GainNode`s por deck. `WebOutput::dj_enter()` (síncrono):
  desliga o nó principal do destino, liga principal → ganho A → destino
  e segundo nó → ganho B → destino, e devolve o `WebTransport` do segundo
  nó. `dj_set_gains(a, b)` (de `DjMix::deck_gains()`), `dj_exit()`
  (religa o principal ao destino e derruba o segundo nó SEM fechar o
  contexto: só `disconnect` + fechar a porta + remover a mailbox).
- Rebuild: o grafo DJ morre com o contexto; `App::web_audio_frame` chama
  o re-enter do DJ (o segundo nó é refeito e a música do deck B é
  reenviada, como o rack já faz com a sua).

### P3.3 — os motores dos decks (`orb-ui/src/dj_audio.rs`, novo)

- `DjEngines`: o `Link` do deck B (+ o seu `Panel`, para o Modo Reborn)
  e o retrato do deck A na entrada (tempo, posição, tocando). Nativo: o
  `Audio` do deck B vai para o slot do `Controller`; web: o segundo
  `remote::Player` + `Link::with_port`.
- `enter` / `exit` / `frame`: `frame` drena os `pending_cmds` de cada
  deck para o seu motor (`Play`/`Stop`/`Tempo`/`Position` via
  `Port::send`; `LoadPrev`/`LoadNext` resolvem na coleção), lê os
  snapshots (tick, tocando, `master_peak`) para o `DjState` (posição,
  onda) e empurra o mix (`DjState::mix()`) para o slot nativo ou para os
  ganhos web. Na saída: para os dois decks, devolve o motor do deck B e
  restaura o tempo e a posição do motor do rack (o rack volta intocado).
- Deck A É o motor do rack (`App.link`): o LOAD no deck A abre a música
  no rack (o `open_song` de sempre, com o doc atualizado) — carregar em A
  é trocar a música do rack, como abrir um arquivo; o que NÃO vaza para o
  rack é o estado de performance (pitch, sync, crossfader). Deck B LOAD
  (arquivo ou coleção) só toca o `Link` do deck B.
- LOAD por deck: arquivo local (novo `Mode::OpenDeck(DeckId)` no
  `Browser`, com o `chosen()` despachando para o deck) + coleção
  (`LoadNext`/`LoadPrev` andam no `Index.songs` a partir do
  `collection_path` do deck; sem coleção, o status avisa). O deck B
  começa vazio (D-DJ-3).
- MIDI: na entrada o App põe o mapa de notas do controlador ativo
  (`DjState::note_map`, P1) no roteador e limpa na saída.

### P3.4 — a visão (`orb-ui/src/dj_view.rs`, novo)

- `App::dj_show(ui, area)`, chamada em `show()` no lugar do bloco do
  rack quando `dj.active` (o resto — menu, browser, janelas, `link.sync`,
  tick MIDI, status — continua igual). Entrada: View > DJ LIVE
  (novo `Cmd::DjToggle`, com marca quando ativo); saída: o botão
  `‹ Back` da visão (como o do foco) ou View > Rack. Em DJ, os comandos
  de trocar a música do rack (New/Open/OpenCollection/OpenRandom) avisam
  no status que é preciso sair do DJ; Save continua permitido.
- Layout próprio, sem deformar (a lição do foco): ondas em cima (duas
  fileiras A/B, 96 colunas, grade de compassos, playhead por deck, picos
  do `master_peak` dos snapshots); decks lado a lado no desktop e
  empilhados no celular (crossfader + master no meio); fader de pitch
  vertical na lateral externa de cada deck (A à esquerda, B à direita;
  no celular, nas bordas da tela) com BPM efetivo e compasso junto.
- Modo Simples: visor (título, BPM do arquivo/efetivo, compasso/total +
  progresso) + LOAD/PLAY/CUE/SYNC + GAIN + NUDGE — tudo funcional.
- Modo Reborn: o mesmo cabeçalho por deck + o rack completo do deck
  pintado ao vivo (o `Panel` do deck, com `link.sync` por quadro, na
  escala uniforme que cabe no rect do deck). A entrada nos racks é o
  manipulador focado `deck_panel_input` (knobs, faders, `chanled`,
  `sololed`, switches, `stepled`, tiras de passos) sobre o `Panel` + o
  `Link` do deck — o `panel_input` do App é acoplado demais ao rack
  (`self.panel`/`self.link`/teclado/editores) para generalizar nesta
  frente. **Escopo honesto da P3:** os racks do Modo Reborn são ao vivo
  e editáveis nos controles diretos; os editores de pattern, o menu
  GENERATE, o teclado e a edição de passos pelas tiras ficam para a
  frente seguinte (generalizar o `panel_input`); nada disso é decidido
  aqui sozinho — vira proposta no relatório.
- No celular, se os dois racks não couberem, o deck inativo colapsa para
  só visor + play (spec §7).
- Cores: gunmetal + laranja `#f08a24`; A laranja, B teal.

### P3.5 — gates

Os da P0–P2 nunca rodados + os da P3, na VM quieta, para o branch
inteiro: `cargo test -p orb-player -p orb-ui`, `cargo +nightly fmt
--all --check`, `cargo clippy --all-targets`, `scripts/qc.sh --ui`
(N/A nesta VM, sem ALSA — como nas outras frentes). Gate da spec: ao
vivo no celular do Elton (retrato e paisagem) sem nada cortado — fica
com o supervisor, após merge + deploy.

### P3.6 — implementado (esta frente)

Visão + fiação, sobre o `31c2c8f` (o núcleo P0–P2 + as pontes P3.1–P3.3,
que já estavam no worktree sem commitar).

- `orb-ui/src/dj_view.rs` (novo): `App::dj_frame` (snapshots, dreno,
  mix, transporte — chamado em `show()` antes da pintura),
  `App::dj_enter`/`dj_exit` (deck A copia o rack — os `TrackEvent`s do
  `Link` são `seq::Event`, convertidos para `song::TrackEvent`; mapa de
  notas do controlador na entrada, fora na saída; web: `enter_web`),
  `App::dj_show` (cabeçalho com ‹ Back, título, Simples/Reborn e o
  seletor de controlador None/BCD3000/BCD2000; ondas empilhadas A-sobre-B
  com grade de compassos e playhead por deck; decks lado a lado no
  desktop e empilhados no celular, com o crossfader + master no meio —
  no celular, entre os decks — e o fader de pitch vertical na lateral
  externa de cada deck, com BPM efetivo e compasso junto). Simples: visor
  (título, BPM do arquivo, estado playing/paused, SYNC e o mestre, barra
  de progresso) + LOAD/PLAY/CUE/SYNC + nudge + ‹ › coleção + ganho em
  arraste vertical. Reborn: a tira de transporte acima de cada rack + o
  rack ao vivo (`skin.paint` com o `Panel` do deck). No celular, em
  Reborn, o deck que não está tocando colapsa para visor + PLAY.
- `deck_panel_input` (novo, `dj_view.rs`): a entrada focada do rack do
  deck — knobs, faders, switches, `chanled`, `sololed`, `stepled`,
  `repeat`/`wind` e tiras de passos — os mesmos gestos do `panel_input`,
  com os ids egui marcados com o deck (os dois racks nunca colidem). O
  deck A usa o `panel_input` do App + `focus_click` (o `focus_click` do
  `show()` e o `focus_toggle` ficam desligados em DJ). **D-BCD-1**: a
  voz/lane é escolhida por toque — um toque na legenda do drum seleciona
  a voz (`deck_instrument_selection`), um toque na fileira seleciona o
  foco do deck (`deck_focus_tap`).
- Deck A após troca de música: o `frame` não detectava a troca — o deck
  A ficaria com título/compassos/onda velhos após LoadPrev/Next. O
  `dj_frame` compara a chave do rack (`doc.path` + `doc.name`,
  `DjEngines::last_rack_key`) e, quando muda, `refresh_deck_a` re-copia
  o deck A (título, tempo, compassos, onda e `collection_path` novos;
  pitch, ganho, cue e tocando ficam; o sync NÃO fica — uma música nova
  não está sincronizada até apertar SYNC de novo). É também a rede de
  segurança dos caminhos que o guarda não cobre (rádio, DemoSong).
- Fiação: `lib.rs` (`dj_audio`, `dj_view`); `App.dj_engines` + init;
  `show()` chama `dj_frame()` e desvia a região de pintura para
  `dj_show` quando `dj.active` (o resto do quadro — tick MIDI, `link.sync`,
  menu, janelas — continua igual); menu View > DJ LIVE (`Cmd::DjToggle`,
  com marca quando ativo; a saída é o ‹ Back ou desmarcar o item);
  `Mode::OpenDeck(DeckId)` no browser (título "Open song for deck…",
  botão "Open"); `chosen()` despacha deck A para o rack e deck B para
  `open_deck_b` (nativo: lê como `open_song`, kit como `adopt_as`,
  `load_deck_b`) ou `web_fetch_and_open_deck` (web: baixa da coleção ou
  do mod, depois `open_deck_b_now`); `kit_for`/`samples_for` viraram
  `pub(crate)` para o loader; web: `web_link` (o `Link` do segundo nó
  via `WebPort`), `with_output` (o `OUTPUT` thread-local),
  `collection_step` (o `INDEX` thread-local, com wrap-around),
  `Picked::DeckLoad` + `Pick::DeckSong` (o file picker web do LOAD do
  deck B, spec §5).
- Guarda (desenho §P3.4): em DJ, New/Open/OpenCollection/OpenRandom
  avisam no status que é preciso sair do DJ primeiro (o rack é o deck A);
  Save continua permitido.
- Cores (§7): onda A `#f08a24`, onda B teal `#2aa198` (sem teal na
  paleta; os controles usam o AMBER da paleta, `#ffb000`).

O que NÃO entrou (vira proposta, não decidido aqui): editores de
pattern, menu GENERATE (no deck, o RNDM só vira o estado do painel),
teclado e edição de passos pelas tiras nos racks do deck; medidores do
master na coluna central; click-to-seek na onda; LoadPrev/Next nativo
(sem índice de coleção no standalone, só o aviso no status); DemoSong /
UseKit / rádio em DJ (trocam a música do rack como New/Open — o guarda
não os cobre); saída de LED do BCD (P4, frente `bcd3000-live`).
