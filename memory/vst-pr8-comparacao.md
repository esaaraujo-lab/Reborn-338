# PR #8 do upstream × nosso plugin — só comparação (não portar)

Decisão do Elton (06/12/2026 13:27, R-090): **só comparar, não portar**.
Fontes: PR #8 `pingw33n/OpenRB-338` ("engine: add the OpenRB-338 VST3
instrument", ABERTO, head `31f4aa3`, 10/11–12/11/2026, 97 arquivos,
+26.842/−58 — dos quais ~22 mil linhas são o nih-plug vendado) × nosso
`crates/orb-plugin/` + `memory/vst-plugin-suite-plano.md` + `memory/vst3-plano.md`
(main `90d7d66`). O diff do PR não cabe na API (limite de 20 mil linhas):
lido o head do PR num clone temporário em `/tmp/pr8/upstream-repo`.

## O que o PR faz (deles — `crates/orb-vst`, 3.159 linhas próprias)

- Um plugin só, rack completo. Framework nih-plug vendado
  (`third_party/nih-plug`, commit `de42101`, só o recurso `vst3`).
  Editor: o próprio `App` do desktop dentro de `Arc<Mutex<App>>`, com menu,
  parentado via baseview + egui 0.37, sem loop winit (não rouba o delegate do
  host no macOS); pânico em `attached` abortaria o host, por isso há
  `catch_unwind` (`ui_host.rs`).
- Saídas: Mix + 6 aux — "303 1", "303 2", "808", "909", "Delay send",
  "Pre-master" (`lib.rs`, `AUDIO_IO_LAYOUTS`).
- Clock do host → tempo/play/locate (`clock.rs`): tempo vira BPM×1000; na
  borda de play, locate + play; na de stop, halt + locate; desvio maior que
  48 ticks (1 semicolcheia) relocaliza, desvio menor é ignorado; parâmetro
  "Follow host" — desligado, para o sequenciador para as notas ao vivo não
  serem cortadas. O próprio código diz: é o relógio do OpenRB, não o MIDI
  clock do ReBirth ("that path was not traced").
- MIDI próprio, **não** o do ReBirth ("that code ... was not traced",
  `midi.rs`): canais 1/2 → 303s (nota 36 = C grave, velocidade ≥ 100 =
  accent, legato = slide), canais 3/10 → 808, canais 4/11 → 909 (mapa
  parecido com GM); CCs só nas 303s (2 tune, 3 cutoff, 4 resonance, 5 env
  mod, 6 decay, 8 waveform, 77 accent) e CC 7 = master em todo canal.
  Sem sampler, sem CCs de 808/909, sem Learn, sem saída de clock, sem
  export de MIDI.
- Parâmetros: ~74 `IntParam` (bytes 0..127) — Mix, Strip, 303s, lanes de
  808/909, Delay/Dist/PCF/Comp (`params.rs`). `Gestures`: enquanto o painel
  arrasta um controle, a automação do host não o sobrescreve. `apply()`
  (automação → motor) e `follow()` (motor → host). Ordem no `process`:
  clock → automação → MIDI → render ("a automação primeiro, depois o MIDI,
  para o CC deste buffer ganhar"). `SAMPLE_ACCURATE_AUTOMATION = false`.
- Estado: um campo persistente `"rbs"` com os bytes do File > Save
  (`song.rs`); sem campo → música vazia; inválido → música vazia (com
  `eprintln`); env `ORB_VST_SONG` carrega uma song na inicialização. A
  captura roda na thread de save com `try_lock` — nunca trava a thread de
  áudio.
- Resample: fora de 44,1 kHz é interpolação linear — documentado como "não
  são os valores do motor" (`pull.rs`, `out.rs`). `Pull` está morto
  (`#![allow(dead_code)]`); quem roda é `Out`, que duplica a lógica.
- Testes: 10 unitários (clock 3, midi 3, pull 1, lib 3 — estado da song).
  O corpo do PR diz "Testing: tbd": sem validação em host (sem pluginval,
  sem teste no REAPER).
- Ganchos no código partilhado (o PR mexe no motor/player/UI): `BlockCapture`
  + `Frame::capture()` + `Engine::render_captured()` (cópias de valores que
  o mix já calculou — "not read by the mix"), downcasts
  `as_tb303/as_tr808/as_tr909` ("Not a slot"), `Tb303::live_note`
  (semitons limitados à tabela de pitch conforme o tune),
  `Tr808::hit`/`Tr909::hit` (velocidade alimenta a fórmula de accent; 909
  usa ganho 0,8/2,0 com velocidade ≥ 100), `Audio::render_f32_taps`,
  `App::open_unsaved()` e o atalho File > Info (Cmd/Ctrl+I).

## O que o nosso já tem (e o deles não)

- Framework nice-plug 0.4.2 (crates.io, não vendado) + nice-plug-egui 0.6.0
  (egui-baseview sobre wgpu); suíte de 5 plugins no plano (4 separados +
  rack completo).
- 119 parâmetros em tabela `const SPECS` (`params.rs`, `COUNT = 119`), ids
  estáveis derivados de device+controlador; contínuo (0..127) vs stepped.
- MIDI: o Standard Mapping **real** do ReBirth, lido do disassembly
  (`docs/standard_midi_mapping.md`); note mode (task-200); sync do host
  (`core.rs`: tempo/posição do host, locate em salto ≥ 1 tick, `Command::Position`,
  Gate, `NoteClock`); 4.096 eventos por chamada; CC 120/123; canais 1..4 +
  Standard Mapping no canal 16, desligado por padrão no plugin.
- Saídas: Mix + 26 aux (`routing.rs`: 4 devices + 11 vozes da 808 + 11 da
  909, cada voz somada, mono nos dois lados).
- Resample determinístico por windowed-sinc Blackman-Harris, com latência
  reportada (`resample.rs`).
- Estado: documento JSON (`instance.rs`, `Doc`/`Saved`, `STATE_KEY`): song,
  patterns, vintage, mod/kit (nome+sha256+dados), tamanho do editor, remote,
  mode, preview, routing.
- Export de MIDI: `clip.rs` (pattern → SMF tipo 0, 192 ticks, shuffle) +
  `drag.rs` (arrastar do SO: `NSDraggingItem` no macOS,
  `DoDragDrop`/`CF_HDROP` no Windows).
- Validação: `crates/orb-plugin/tests/` (sync, gate_mode, note_mode,
  note_clock, outputs, params, state, timing...), teste opt-in no REAPER
  (`reaper.rs`); pluginval é a task-204 (empacotamento, ainda não feita).
- O atalho File > Info já existe no nosso `shortcuts.rs:21`.

## Vale pegar emprestado (propostas — não decisões)

1. **Deadband de 48 ticks no relógio do host** (deles `clock.rs:14,48`):
   o nosso relocaliza com qualquer salto ≥ 1 tick (`core.rs`). Proposta:
   medir se hosts com jitter fazem o nosso relocalizar a cada buffer; se
   sim, adotar o deadband.
2. **`Gestures`** (deles `params.rs:62`): flag por controle arrastado em
   vez da janela fixa `FOLLOW_FRAMES = 8192` (186 ms) do nosso `editor.rs`.
   Proposta: avaliar trocar ou complementar.
3. **Env var para carregar uma song no plugin** (deles `ORB_VST_SONG`,
   `lib.rs`): equivalente dev no nosso `instance.rs` — só para dev/teste,
   sem passar pela UI.
4. **Checar a paridade do clamp de pitch**: o `live_note` deles limita os
   semitons à tabela conforme o tune (`tb303.rs`); conferir se o nosso
   `live_note_on` faz o mesmo (o nosso já tem `Engine::live_note` +
   `live_note_on/off`, `frame/mod.rs:2126,328`).

## Não vale pegar

- O crate `orb-vst` inteiro e o nih-plug vendado: segundo framework de
  plugin; um plugin único de rack completo, sem máquinas separadas, sem
  sampler, sem racks dedicados de FX, sem export de MIDI, sem Learn, sem
  Standard Mapping, sem saídas por voz, sem `.rbse`, resample linear, sem
  automação precisa por sample, sem validação em host.
- O mapa MIDI deles: inventado, não é o do ReBirth; o nosso Standard Mapping
  vem do disassembly.
- `Pull` morto e `Out` duplicado: não é referência de arquitetura.
- Nada no plano da suíte muda de direção: nice-plug continua; as 4 propostas
  acima são itens pequenos, a decidir pelo Elton.
