---
name: reborn-como-foi-feito
description: "O caminho da implementação de cada função — que arquivos, qual a ordem, o que veio de onde. Objetivo: sabendo COMO cada mudança foi feita, melhorar o nosso repositório. Base: código real + git log + diffs. Limite honesto: os clones locais do ORB e do Acid têm o histórico espremido em 1 único…"
---

# Como cada função foi desenvolvida (OpenRB, ORB, Acid, Reborn)

O caminho da implementação de cada função — que arquivos, qual a ordem, o que veio de onde. Objetivo: sabendo COMO cada mudança foi feita, melhorar o nosso repositório. Base: código real + `git log` + diffs. **Limite honesto: os clones locais do ORB e do Acid têm o histórico espremido em 1 único commit cada — não há `merge-base` nem commit introdutor por função neles.** A atribuição abaixo é por diff de snapshot + marcadores `(this fork)` no código + arquivos só existentes no fork. Onde o log não identifica, está escrito "não identificável" — não inventado.

## Padrão de trabalho do Reborn (o nosso)

Plano em `memory/*.md` → branch por frente → commits com seções Change/Result/Testing → revisor independente → merge no main (muitas vezes como merge commit). Um commit por tarefa; fixes de review amendam o mesmo commit. Ver `reborn-docs` (regras do repo) e `qc-reborn-338` (revisor).

## Reborn — como cada grande mudança foi feita

### Sampler 3-M4T1C (T8)
- **Origem:** port do motor "Studio sampler" do Acid-Recall: `051ed06` (módulo inerte), `8c36ff3` (core), `943bb83`/`105af8d` (fiação no Studio/bus), `a67faa0` (AutoCut chop), UI da fileira em `88f8c5b`/`ef6a230`. Arquivos: `crates/orb-engine/src/studio/sampler.rs`, `studio/mod.rs`, `crates/orb-ui/src/app.rs`.
- **Formatos:** `2787e38` — Symphonia (FLAC, OGG Vorbis, AIFF-C; `mp3.rs` vira `symphonia.rs`, `studio/audio_file.rs`), 26 fixtures em `crates/orb-engine/tests/fixtures/sampler/`. REX2 segue sem suporte (codec proprietário).
- **Rebuild sobre o motor da 909:** plano `memory/sampler-909-plano.md`, branch `sampler-909-engine`, passos 0–6: `962d5ef` (plano), `2787e38`, `c57086a` (reescrita: 11 lanes BD..RC + AC, banco 32×194 bytes e bloco de 33 params copiados de `tr909.rs`, accent/flam espelhando `Tr909::step`; `markers.rs` e `warp.rs` deletados), `59a4547` (tick com shuffle), `e7f4d92` (redesenho da fileira), merge no main em **`2c919a1`** (05/12). Persistência em chunk novo `SMPL` em `410e0db` (`crates/rbs/src/lib.rs`, `crates/orb-ui/src/document.rs`/`model.rs`/`menu.rs`); docs/teste save-reopen em `b0aa861`.

### Formato `.rbse`
- `.rbse` = RBS 4.2 no catálogo `RBSE` em vez de `RB40` (os mesmos chunks, na mesma ordem — só os quatro bytes do catálogo mudam; `docs/rbse.md`, branch `rbse-container`, commit `a630730`, merge pendente): o Reborn aceita os dois catálogos e parseia os chunks de forma idêntica; o upstream rejeita RBSE. Antes (até 06/12/2026) `.rbse` era o `.rbs` RB40 + chunks do fork diretamente sob `RB40` — e isso NÃO bloqueava o upstream, que guarda chunks desconhecidos e toca a música (evidência em `~/workspace/research_notes/rbse-bloqueio-upstream.md`). Os chunks do fork (documentado no cabeçalho de `crates/rbs/src/lib.rs`): `RGEN` (GENERATE, `098de50`), `RKIT`/`RACK` (rack e kits por instância, `feace3a`), `RFXD` (FX dedicado, `1d0cfc5`), `SMPL` (sampler, `410e0db`). Parse tolerante: chunk desconhecido é preservado; música antiga sem os chunks reescreve byte-idêntica. `6f57514` adiciona File > Export Standard .rbs (`document::standard_rbs` remove os 6 chunks do fork). O commit exato que introduziu a extensão `.rbse` **não foi identificado** (os chunks foram chegando um a um).
- O contêiner vive no código: `Container::{Rb40, Rbse}` em `crates/rbs/src/lib.rs` (`Song.container`, `parse` registra, `write` emite o registrado, `write_as` escreve o outro) + `orb convert --to-rbse` em `crates/orb-cli/src/convert.rs`.

### `.rbsx` + GENERATE (port do ORB-338X)
- Plano `memory/orb-338x-features-plano.md` e `orb-338x-features-plano-parte2.md` (itens 1–10 do README do ORB); decisão do dono em 04/12 22:08 revertendo o "não-.rbsx" anterior.
- `098de50`: port do GENERATE — `crates/orb-ui/src/generate.rs` (994 linhas), `random.rs`, `scale.rs` (37 escalas), `rng.rs`, `rgen.rs` (chunk `RGEN`), menu em `menu.rs`/`app.rs`.
- `49e1727`: abrir/salvar `.rbsx` — novo `crates/orb-ui/src/rbsx.rs` (chunk `OGEN`; o que o Reborn ainda não tem — LFO, sub, limit, mixer_fx, FLIP, lanes, solo/mute — viaja verbatim em `Ogen.extra`); merge no main em **`f2315ee`** (04/12 23:25), junto com o GENERATE.

### Duas skins (classic / modern)
- `7bd18f7`: classic = painel congelado do commit `15b3197` (624×625, sem fileira do sampler), SVGs em `assets/ui-classic` + tabela `assets/ui/classic.tsv`, via `skin::svg::classic`; o bitmap classic antigo foi removido. Modern: mockup como alvo de layout em `b56052d`/`907465d`/`a31af68`, plano em `memory/skin-topo-plano.md`.
- Flags de build em `4514cb2`: features Cargo `rack-modular`, `skin-nova`, `fx-dedicado`, `vst-host` em `crates/orb-ui/Cargo.toml` + job experimental no CI.

### Clones ORB 303 / 808 / 909
- Planos: `memory/orb-303-clone-plano.md`, `memory/orb-808-909-clone-plano.md`. Caminho repetido nas três: arte no gerador (`crates/orb-ui-art/src/`, SVGs `assets/ui/bg_tr808.svg`, `bg_tr909.svg`, `bg_mix*.svg`, faces FLIP) → layout (`assets/ui/layout.tsv`, `rack_layout.rs`) → fiação dos controles na UI (`crates/orb-ui/src/app.rs`, `controller.rs`).
- 303: branch `orb-303-clone`, merge **`0d7d8ea`** (05/12, 9 commits; inclui persistência de LFO e SOLO do mixer em `GenState`/RGEN/OGEN). 808/909: branch `orb-808-909-clone`, merge **`197b566`** = main atual (FLIP faces em `285067e`, fiação em `4d62e37`, persistência em `2618e37`).

### MIDI standalone (fora do main)
- Branch `midi-standalone`, 9 commits, HEAD `2d54b5e`. Plano `90b75ab`; `2708114` (fila MIDI nos módulos), `104e011` (notas device-canal → live play), `f4b468e` (MIDI Learn + mapa adaptativo), `7c19d54` (auto-detect de porta), `8be1490` (slave clock: para após 500 ms sem clock, offset/delay), `0bc8d40` (janela Options > MIDI), doc em `docs/midi.md` (`804c3b8`). Arquivos: `crates/orb-player/src/`, `crates/orb-ui/src/app.rs`, `crates/orb-engine/src/`. Aprovado pelo dono 21:24 — próximo após o sampler.

### Rack modular + FX dedicado por instrumento
- Plano: `memory/t9-rack.md` e `memory/rack-interaction-plano.md` (decisão 03/12). Módulo 5, Passos 1–5: `b5032a5` (layout dinâmico, `rack_layout::build`), `34096b2` (menus), `b4f9d32` (collapse), `c0ad9da` (slot genérico MIDI/áudio: `ModuleSlot`, `MidiEvent`, `VstiDevice` sobre `orb-vst3-host`, `RACK` kind byte 8), `1d0cfc5` (FX dedicado PCF→Delay→Dist→Comp por instrumento, `DedicatedFxState`, chunks `RACK` v2 + `RFXD` v1, banda 592×115). Kits por instância: `f504d95` + `feace3a`.

### Host VST3 (spike, T10)
- Pesquisa `memory/vst3-host-pesquisa.md` → plano `memory/vst3-plano.md` → spike fora do app em worktree separada (branch `vst3-host-spike`): `7813924` cria o crate novo `crates/orb-vst3-host` sobre `vst3-host` 0.11.2 (`HostedVsti`, `RealtimeVsti`, scan via `moduleinfo.json`, probe próprio fora de processo; Dexed 1.1.1 renderiza 1 s offline); merge no main em **`7f2c4a0`** (03/12, veredito GO). Fases 1–4 pendentes.

### Suíte de plugins VST3 (T11) — só plano + branch
- Plano `memory/vst-plugin-suite-plano.md`. Branch `vst-plugin-4-canais` não-mergida (ex.: `3968d7d` banda de FX dedicado por canal na coluna MIX, `b162262` `.rbsx` no plugin). O crate `crates/orb-plugin` em si vem do upstream (milestone m-7).

### Biblioteca de samples e Reborn AI (fora do main)
- Kit padrão: branch `sampler-default-kit` HEAD `919f9ab` (11 WAVs em `assets/samples/default-kit/` via `include_bytes!`; revisor MERGE 22:36). Biblioteca completa vive no repo `esaaraujo-lab/reborn-338-samples`, não no main.
- Reborn AI: branch `ai-engine`, um único commit `9d12d47` (04/12): motor duplo — Python `tools/ai_engine.py` (5 estilos, 12 escalas, Markov walk, arranjo A/B/F, escreve `.rbs` completo) e Rust `crates/orb-engine/src/ai.rs` (mesmas regras, RNG xorshift64 próprio, wasm-safe); tela em `crates/orb-ui/src/ai_screen.rs`, mockup `site/img/ai-screen-mockup.jpg`. Fase 2 (808/909) pendente.

## ORB-338X — como cada função foi feita

Padrão: **novo módulo em `orb-ui`/`orb-engine` + fiação na UI + persistência no `.rbsx` + arte recortada do mockup + teste**.

- **GENERATE:** novos `generate.rs` (menu), `scale.rs` (37 escalas, conjunto KORG Gadget), `random.rs` (RNG xorshift64*, `alter`/`rotate` = SHIFT). Fiação no botão RNDM (`app.rs`/`model.rs`/`layout.rs`); arte recortada de `assets/mockup/randomizer.svg`; teste `crates/orb-ui/tests/generate_menu.rs`. Nuance: o upstream JÁ tinha um randomizador (`randomizer.rs`, task-379, 11 escalas) — o GENERATE é uma reformulação dele, não uma adição sobre um upstream sem randomizador.
- **LFO:** novo `lfo.rs` (`PARAMS=[cutoff,reso,envmod,decay,accent]`, RATE/AMOUNT, SYNC_BEATS, seno vs seno aleatório). **Não há DSP de LFO no engine** — o valor modulado é calculado na UI e enviado como valor vivo do knob via `link.rs`; comentário em `frame/mod.rs:588`. Persistência em `rbsx.rs` (`GenState.lfo`). Teste `crates/orb-ui/tests/lfo.rs`.
- **Step LEDs:** novo `kind="stepled"` — `app.rs:1080`, `model.rs:2267` (`stepled_sel`/`stepled_play`/`stepled_on`), teste em `model.rs:2386`. Arte `stepled_*`/`stepnum_*`.
- **Waveform clicável:** troca de slider por duas figuras — `app.rs:1166`, `cuts.rs:797-839`, `parts.rs:541`, `layout.rs:316`. O controlador é o switch original (`behavior.rs:151`).
- **Pitch preview:** novo `audition.rs` — segundo engine próprio: carrega a música como o painel mostra, põe a nota no 1º step, silencia os outros canais, renderiza 0,5 s (`FRAMES=26_460`) e toca como preview. Mesmo mecanismo para o clique no nome do tambor (`render_drum`).
- **`.rbsx`:** novo `rbsx.rs` — chunk `OGEN` (`TAG=b"OGEN"`, cabeçalho `"ORB-338X GENERATE 2"`), corpo em texto `nome=valor` por linha. `GenState` guarda: escala/tom, LFOs, SOLO/MUTE, FLIP, `step_own`, sub-oscilador, limiter, `mixer_fx`, lanes de automação. `.rbs` salvo continua RBS 4.2 puro. Teste `crates/orb-ui/tests/rbsx.rs`.
- **Inter:** caminho duplo — `fonts.rs` (Inter-Medium via `include_bytes!` para menus/diálogos) + `orb-ui-art/src/font.rs` (Inter-SemiBold como outlines nos rótulos, sem `<text>` no SVG).
- **Volumes:** `frame/mod.rs:2420-2430` — `DRUM_GAINS=[1.79, 1.44]`, flag `FORK_DRUM_GAIN`, aplicada em `frame/mod.rs:2240`. **Não é default do engine:** ligada pelo app (`main.rs:229`, `web.rs:924`); com a flag off, o som é bit a bit o original.
- **SOLO/MUTE:** `model.rs:358-369` (`solo/mute: [bool;4]`, `drum_solo/drum_mute: [[bool;12];2]`), `apply_channels` (`:672-688`), `clear_channels` (`:723-728`). Persistência em `rbsx.rs`. Arte: mockups `solo_808.svg`/`solo_909.svg`.
- **Settings unificados:** `frame/mod.rs:1396-1398,2444-2454,2997` — flag `FORK_SHARED_MODES` / `set_fork_shared_modes(on)`, ligada em `main.rs:231` e `web.rs:925`. Não confundir com `settings.rs` (TOML de preferências do app).
- **Rack de 4 efeitos:** `frame/mod.rs:541-688` — `slots: [u8;4]`, `DEFAULT_SLOTS=[DELAY,DIST,PCF,RVRB]`. DSP novo (só no ORB): `reverb.rs` (Freeverb), `modfx.rs` (CHO/FLA/PHA), `dist_kinds.rs` (8 kinds), `tape.rs` (TAPE no delay), `ott.rs` (OTT no COMP). UI: menu de slot por seção + faces em `assets/mockup/panel_fx.svg`.
- **EQ por canal + LIMIT:** `eq.rs` (biquads RBJ, LO 100 Hz / MID 2,5 kHz / HI 8 kHz, ±12 dB; neutro = bit a bit original), `limiter.rs` (look-ahead, teto −0,3 dB).
- **FLIP 808/909:** `model.rs:12,1355-1470` — seções `tr808f`/`tr909f`, `flipped()`, `flip_lamp()`, PAN por som; motor `voices.rs` (`VoiceMix`/`GroupChain`) + `step_own.rs`. Arte: `flip_808.svg`/`flip_909.svg`.
- **KIT menu:** `kit_menu.rs` — kit próprio por drum machine; persistido em `rbsx.rs` (`kits: [Option<String>;2]`).
- **Copy/Cut/Paste de pattern:** `pattern_clip.rs` — texto `"ORB-338X pattern 1"` no clipboard do sistema; fiação em `cell_menu.rs` + menu Edit + atalhos Cmd/Ctrl+C/X/V. Testes `pattern_clip.rs`, `pattern_clipboard.rs`.
- **Arte (mockups → SVG):** fonte `assets/mockup/` (desenhos do usuário, 624×510); corte em `mockup.rs` (`Mockup::shapes`) + `cuts.rs` (controle = grupo por cadeia de índices de filhos; fundo da seção = o que sobra); geração em `orb-ui-art/src/lib.rs::generate()`. O logo continua gerado (`parts.rs`), não recortado.
- **Web (duas coisas):** (1) teste de som `crates/orb-web` — WASM sem glue (`orb_alloc`/`orb_load`/`orb_render`), `www/worklet.js`, build `scripts/web-build.sh`; (2) web app completa (`orb-ui/web` + `web.rs`) via Trunk (`web/Trunk.toml`), som por `web/fifo-worklet.js` (FIFO 70 ms), empacotada por `scripts/web-app.sh` → `dist/web/ORB-338X-web.zip`.
- **Atualização 05/12 22:48 (11 commits, quase todos web):** build web com LTO (download 9,4 → 6,7 MB gzip, `edaf3e0`); web app em retrato (`a27a17a`); som ao toque (`9d23fe3`); Save web em `.rbsx` / Export `.rbs` (`269fe96`, `58f661c`); OTT: THRES vira MIX (`b8de3b2`); lâmpada verde em parâmetro automatizado; diálogos Rename/Delete/Share.

## Acid-Recall — como cada função foi feita

Padrão recorrente: **novo módulo em `orb-engine`/`orb-ui` (ou `orb-player`) + fiação na UI/rack + persistência no projeto Studio + testes + commit `docs:` correspondente**. Commit introdutor não identificável para Graphite, GATER/SIDECHAIN, arpejadores, gerador e TRIM (consolidados antes do recorte de 60 commits do log, provavelmente em histórico squashado) — não inventado.

- **Graphite:** `graphite.rs:recolor()` substitui tokens `#hex` uma só vez; `surface_colors()` mapeia 17 cores legadas para Graphite; `flatten_headers()` remove overlay/bevel; `knob()`/`steps()` redesenham knobs e steps. Entra no binário pelo `build.rs`: chama `graphite::all()`, grava cada parte em `$OUT_DIR/graphite/<nome>.svg` e gera `parts_gen.rs` com `PARTS` via `include_bytes!`.
- **Medidores:** `studio/meter.rs` — só exibição, sem DSP/alocação no callback: `Meter::sample()` (não-finito vira 2.0, acende overload), `finish()` a cada 64 frames — release 24 dB/s, peak-hold 1 s, latch CLIP 3 s. Commits `14bba15`, `508a561`.
- **Sampler 8 lanes + WARP:** `studio/sampler.rs` (`LANES: 8`, modos OneShot/AutoCut/Gate/Loop, `warp`, `warp_bpm`, `warp_markers`), `sampler/warp.rs` (WSOLA — waveform-similarity overlap-add), `markers.rs`, UI em `studio/warp_editor.rs`, `transients.rs`, `history.rs` (undo/redo de load/unload). Commits: `de59dfb` (Warp), `4b6aad2`, `0a30647` (markers), `049b8b6`, `74723a4`, `26662db` (BPM), `218d95a` (playheads).
- **GATER/SIDECHAIN:** `sidechain.rs` (`Config { enabled, source Tr808/Tr909/Both, instrument 1–11 }`, `Ducker` attack 1 ms / hold 10 ms / slew 2 ms; fora do RBS), `orb-ui/src/sidechain.rs`, campos `gater_*` por lane no sampler. Caminho: ducking por contadores de triggers TR, sem mudar o DSP dos instrumentos originais.
- **Arpejadores:** `arpeggiator.rs` (+ `ui.rs`) — previews não-destrutivos aplicados como patterns TB comuns, 9 acordes, um por TB.
- **Gerador de patterns:** `generator.rs` (+ `rhythms.rs`, `ui.rs`) — gerador com seed, determinístico; só dados de pattern mudam, a síntese fica no engine. Escalas Minor/Dorian/Phrygian/Pentatonic/Major.
- **MIDI Learn + Clock:** `midi.rs` (backend Windows WinMM, sem dependência extra), `midi/context.rs`, `midi/preset.rs`, `midi/sync.rs` (`Mode { Off, Master, Slave }`, `Config { output_delay_ms: 30, input_offset_ms: 0 }`, 24 PPQN, SPP), `orb-player/src/clock.rs`. Learn: right-click → learn/remover, MAX 0–127, soft takeover. Commits `575b8b9`, `f995e38`, `859029d`.
- **Patterns TR 16/32/64:** `studio/drums.rs` — "Studio-only drum pattern tails. The native first sixteen steps and RBS bytes stay intact": `Pattern { length: 0|32|64, steps: Vec<[u8; 12]> }`, `EXTRA_STEPS: 48`. UI com páginas + COPY/PASTE/DUP/FOLLOW. Commits `a2ac5a9`, `6d366b0`.
- **TRIM:** não pinpointado com precisão — evidência parcial `studio/mod.rs:Settings.drum_gain_db: [f64; 2]` e commits `dff46ec`, `ef93c3a`. Não inventar a localização.
- **Projetos `.recall`:** `studio/project.rs` — container versionado, `MAGIC b"ORB338S2"`, teto 256 MiB, checksum FNV por seção; aceita `.recall` e `.orb338`; embute song + 8 samples + IR + `Settings` (nunca paths externos). Commits `0f1080c`, `3e59057`.
- **DX12 no Windows (1.1.0):** `graphics.rs:selected_backends()` escolhe o backend ANTES de criar a instância wgpu: `--graphics dx12|vulkan|auto` > `WGPU_BACKEND` > default (no Windows, DX12; Vulkan nem é enumerado — evita o crash `igvk64.dll`). HEAD `89e6057` (merge PR #10).
- **ASIO/WASAPI:** `orb-player/src/output.rs` (cpal) + `output/preferences.rs` (`Config { backend, device, sample_rate, buffer_frames, output_pair }`); UI em `audio.rs` (Preferences / Audio). ASIO chega como host do cpal; `scripts/setup-asio.ps1`.
- **Release 1.1.0:** `scripts/publish-acid-release.sh` — exige `GH_REPO` e `BUILD_SHA`; tag `acid-recall-v<versão>`; asset `ACID-RECALL-Windows-x64.zip`; se a release numerada já existe, **nunca sobrescreve** — só recupera upload falhado do mesmo SHA; depois atualiza a release rolante `windows-preview`.

## Upstream — como ele organiza o próprio desenvolvimento

- `backlog/` com 341 tarefas, milestones m-0–m-9, `backlog/docs/doc-001` (agent brief), regido por `backlog/config.yml` e `AGENTS.md`; trabalho via servidor MCP `backlog` ou CLI `backlog` no worktree — nunca editando `backlog/` à mão.
- Quatro agentes em `.claude/agents/`: `agent-worker` (Sonnet, trabalho delimitado), `agent-complex` (Opus, engenharia reversa em IDA + DSP bit-exato), `agent-chore` (Haiku, mecânico), `agent-reviewer` (Haiku, só leitura, veredito merge/send-back).
- O `@supervisor` orquestra: cada tarefa vira **um único commit** numa branch/worktree própria, passa obrigatoriamente pelo revisor independente (nunca auto-revisão), e só então entra no main via `merge --squash`/fast-forward. Decisão que a tarefa não resolve vira uma tarefa `Decide:` proposta (16 ocorrências em `memory/state.md` do Reborn).
- O motor é validado contra renders do ReBirth original rodado numa máquina de teste Windows, e os fatos sobre o original vão para `docs/`.

## Relacionadas

- `openrb-orb-acid` — codebases.
- `reborn-codigo-master` — mapa do código.
- `reborn-erros-acertos` — erros/acertos.
