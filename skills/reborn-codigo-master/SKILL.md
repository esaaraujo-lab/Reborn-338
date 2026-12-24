---
name: reborn-codigo-master
description: "Arquitetura completa do código no main (197b566) e TODAS as branches do repo. Usar quando for melhorar o repositório: aqui se acha rápido onde cada função mora no master e o que cada branch fez. Só afirme o que foi lido no código — ver reborn-motor, reborn-ui-arte e reborn-docs para o detalhe de…"
---

# Código master do Reborn 338 + ramificações

Arquitetura completa do código no main (`197b566`) e TODAS as branches do repo. Usar quando for melhorar o repositório: aqui se acha rápido onde cada função mora no master e o que cada branch fez. Só afirme o que foi lido no código — ver `reborn-motor`, `reborn-ui-arte` e `reborn-docs` para o detalhe de cada área.

## 1 — Crates do master (16 members + `xtask`)

| Crate | Módulos principais | O que faz |
|---|---|---|
| `rbs` | `lib.rs` (modelo RBS 4.2), `json.rs` (song/pattern JSON), `rb1x.rs` (ReBirth 1.x via MIDI+sysex) | Formato de song `.rbs` 4.2, parse/write byte-exato. |
| `rbm` | `lib.rs` (container IFF `PRBM`, key table), `dat.rs`, `embedded.rs`, `recrypt.rs`, `pack.rs`, `standard.rs` | Mods `.rbm`, 46 slots, recrypt, kit padrão (`assets/Standard.rbm`). |
| `orb-engine` | `lib.rs`, `song.rs`, `load.rs`, `seq.rs`, `frame/mod.rs` (+ `edit.rs`, `export.rs`), `process.rs`, `tb303.rs`, `tr808.rs`, `tr909.rs`, `drums.rs`, `delay.rs`, `dist.rs`, `pcf.rs`, `comp.rs`, `sidechain.rs`, `rack.rs`, `samples.rs`, `tables/`, `studio/` | Motor bit-exato (f64, sem FMA), bloco de 64 frames, devices, efeitos, rack, Studio/sampler. |
| `orb-cli` | `main.rs` (subcomandos), `lib.rs`, `render.rs`, `compare.rs`, `encode.rs`, `info.rs`, `songjson.rs`, `mods.rs`, `recrypt.rs`, `cd.rs`, `webindex.rs` | Lib `orb_cli` + binário `orb` (`render`, `play`, `info`, `to-json`, `compare`, `mod`). |
| `orb-player` | `lib.rs` (`Player`/`Audio`), `output.rs` (cpal), `control.rs`, `devices.rs`, `midi.rs` (Standard Mapping), `midi_io.rs` (midir), `remote.rs`, `worklet.rs`, `wire.rs`, `web/` | Player em tempo real, 44,1 kHz, callback sem lock/alocação, snapshot via triple_buffer. |
| `orb-play` | `main.rs` | Binário `orb-play`: toca uma song no output default, sem UI. |
| `orb-ui` | `main.rs`, `lib.rs` (~50 módulos), `app.rs`, `model.rs`, `link.rs`, `controller.rs`, `session.rs`, `document.rs`, `layout.rs`, `skin/`, `art.rs`, `generate.rs`, `rgen.rs`, `rbsx.rs`, `midi.rs`, `rack_layout.rs`, `settings.rs` | App desktop `OpenRB-338` (egui/eframe). |
| `orb-ui-art` | `lib.rs` (`generate()`/`render()`), `parts.rs`, `layout.rs`, `svg.rs`, `text.rs`, `font.rs`, `main.rs` | Gerador da arte SVG do painel (`gen`/`check`/`iconset`/`ico`). |
| `orb-plugin` | `lib.rs`, `instance.rs`, `core.rs`, `params.rs`, `editor.rs`, `resample.rs`, `clip.rs`, `drag/`, `routing.rs` | VST3 "Reborn 338" (nice-plug), `VST3_CLASS_ID` fixo `EFAB08AF-…`, drag-out de pattern como clip MIDI. |
| `orb-testkit` | `lib.rs` | Inputs externos por env: `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR`, `ORB_THIRDPARTY_SONGS_DIR`. |
| `orb-web` | `lib.rs` | Página web (só wasm32): `start(canvas, worklet_url)`. |
| `orb-web-demo` | `lib.rs` | Página de teste web: 3 songs do corpus via `WebOutput`. |
| `orb-wasm-check` | `main.rs` | Renderiza o corpus e imprime `SHA256 equal|DIFF` (nativo e wasm, saídas idênticas). |
| `orb-worklet` | `lib.rs` | ABI C sem wasm-bindgen: `orb_init`, `orb_render`, `orb_outgoing`. |
| `orb-vst3-host` | `lib.rs`, `bin/probe.rs` | Host VST3 spike (Fase 0) sobre `vst3-host` 0.11.2. |
| `xtask` | `main.rs` | `cargo xtask bundle orb-plugin` → `.vst3` em `target/bundled/`. |

## 2 — Como se ligam (dependências lidas nos `Cargo.toml`)

```
rbs            (só serde/serde_json — base, sem deps internas)
rbm            → orb-engine, rbs
orb-engine     → rbs; [opt] orb-vst3-host; dev: rbm, orb-testkit
orb-cli        → rbs, orb-engine, rbm
orb-player     → orb-engine (+ cpal/rubato/rtrb/triple_buffer; feature midi→midir; feature web→wasm)
orb-play       → orb-cli, orb-engine, orb-player
orb-ui         → orb-engine, orb-player, rbs, rbm, orb-cli; [não-wasm] orb-player[midi], orb-vst3-host [opt]; [wasm] orb-player[web]
orb-ui-art     (só resvg/image/base64 — sem deps internas)
orb-plugin     → orb-engine, orb-player, rbs, rbm, orb-ui, orb-cli; nice-plug 0.4.2
orb-worklet    → orb-player
orb-web        → orb-ui [só wasm32]
orb-web-demo   → orb-player[web], orb-engine, rbs, rbm [só wasm32]
orb-wasm-check → orb-engine, rbs, rbm
orb-testkit    → orb-cli, rbm
orb-vst3-host  (só vst3-host/serde — sem deps internas)
xtask          → nice-plug-xtask
```

Caminho dos dados: `orb-engine` (`frame::Engine`, bloco 64) → `orb-player` (`Player`/`Audio`, callback cpal 1024 frames) → `orb-ui` (`model::Panel` → `link::Link` → `Command`s; `Snapshot` de volta) → web: `orb-ui::web` + `orb-web::start`, áudio em `orb-worklet` (`orb_player::worklet::Host`) → VST: `orb-plugin` (`instance::OrbParams` ↔ `core::Core`, editor = `orb-ui` via `embed.rs`).

## 3 — Onde mora cada função no master

- **Song/pattern:** `crates/orb-engine/src/song.rs`, `crates/rbs/src/json.rs`, `crates/orb-ui/src/pattern_json.rs`, `crates/orb-ui/src/document.rs`.
- **Sampler:** engine `crates/orb-engine/src/studio/sampler.rs` (+ `studio/mod.rs::Settings`); persistência no chunk `SMPL` (`document.rs:263,306,487`, `app.rs:403,1254`).
- **MIDI:** player `crates/orb-player/src/midi.rs` + `midi_io.rs`; UI `crates/orb-ui/src/midi.rs` (Options > MIDI); plugin recebe MIDI do host em `crates/orb-plugin/src/core.rs`.
- **FX/rack:** `RACK`/`RKIT` em `crates/orb-engine/src/rack.rs`; `RFXD` em `document.rs:188,213`; `RGEN` em `rgen.rs`; FX dedicado em `studio/dedicated.rs`.
- **GENERATE/LFO:** UI `generate.rs`, `random.rs`, `rgen.rs` (chunk `RGEN`: scale/key, LFOs `LfoState {rate, amount, mode}`, `LFO_PARAMS = [cutoff, reso, envmod, decay, accent]`); chunk ORB `OGEN` em `rbsx.rs`.
- **SOLO/MUTE:** só UI — `model.rs:405–413` (`solo: [bool; 4]`, `drum_mute/drum_solo: [[bool;12];2]`, "engine has no per-sound mute"); MIX do engine em `song.rs:162–193`.
- **FLIP:** `model.rs:628` (`FLIP_FACES = [tr808f, tr909f]`); estado em `generate.rs:429–515` / `rgen.rs`.
- **Skins:** `settings::Theme::{Modern, Classic}` (`settings.rs:147`); renderers `skin::svg::{modern, classic}`; arte em `crates/orb-ui-art` → `assets/ui`. (Não existe tipo `Theme` em `skin/`.)
- **Kit padrão:** `rbm::standard` (`assets/Standard.rbm`), `session.rs:124`.
- **`.rbse`/`.rbsx`:** `.rbsx` em `rbsx.rs` (chunk `OGEN`, v2). `.rbse` é o contêiner `CAT RBSE` (os mesmos chunks do RB40, outro catálogo — o Reborn aceita, o upstream rejeita): `Container::{Rb40, Rbse}` em `crates/rbs/src/lib.rs`, `orb convert --to-rbse` em `crates/orb-cli/src/convert.rs`, chunks do fork `RACK`/`RKIT`/`RFXD`/`RGEN`/`SMPL`/`OGEN`.

## 4 — Branches (inventário 05/12 ~22:40, main `197b566`)

40 branches locais (incl. main), 36 remotas. Locais sem remoto: `integrate-303`, `web-mobile-fit`, `web-panel-fit`, `web-wide-plates`. Bases velhas (40–53 commits atrás) precisam de rebase antes de qualquer merge.

### Integradas no main (diff 0) — 10
| Branch | HEAD | O que era |
|---|---|---|
| `android-hybrid-apk` | `141a4a0` | APK híbrido (WebView do app live) |
| `integrate-303` / `web-303-wide` | `39c7554` / `ff4db6e` | Alargar placas da 303 (mesmo conteúdo) |
| `orb-303-clone` | `2b83396` | Clone ORB-303; merge `f2315ee` |
| `orb-338x-features` | `49e1727` | 10 funções ORB (.rbsx, GENERATE/LFO) |
| `orb-808-909-clone` | `a890dfc` | Clone ORB-808/909; merge `2c919a1` |
| `sampler-909-engine` | `b0aa861` | Sampler 3-M4T1C no motor 909 |
| `web-mobile-fit` | `8592e15` | Ajuste mobile da web (local-only) |
| `web-panel-fit` | `b16b953` | Painéis preenchem janela alta (local-only) |
| `web-wide-plates` | `b56052d` | Mockup do rack moderno como alvo (local-only) |

### Fila de integração (plano-sequencial.md)
| Branch | HEAD | O que muda | Status |
|---|---|---|---|
| `sampler-mix-column` | `bde7af0` | MIX no sampler, cópia fiel da 909 | Em integração — revisor MERGE, QC APROVADO |
| `midi-standalone` | `2d54b5e` | MIDI standalone (sync, teclados, Learn) | Certificada — QC APROVADO, aprovado pelo dono 21:24; próximo após o sampler |
| `303-fundo-industrial` | `1e5b3f3` | Fundo industrial da 303 | Certificada — QC APROVADO, revisor MERGE 22:17 |
| `sampler-default-kit` | `919f9ab` | Kit 11 lanes embutido | Certificada — QC APROVADO, revisor MERGE 22:36 |
| `fix-808-placa` | `6f413b9` | Remove a janela de mod da 808 | Aguardando revisor — QC APROVADO 22:42 |
| `layout-review-sampler-909` | `679e27b` | Vazios da 909/808, sampler fiel à 909 | Em andamento |
| `808-skin-acid` | `e00bd4d` | 808 MIX-only | Em andamento |
| `fullscreen-no-deform` | `793f4f7` | Tela cheia sem deformar | Em andamento (prioridade alta) |
| `bestofthree-p0-bitcrusher-meters` | `cbe4816` | Bitcrusher + medidores | Aguardando gates (VM) |
| `midi-to-303-patterns` | `7b7e3e5` | MIDI → patterns (1501 MIDIs) | Aguardando gates (VM) |
| `midi-pattern-editor` | `dcc0714` | Core import/export MIDI de patterns | Em andamento (falta corrigir 1 teste) |

### Depois da fila / plano
| Branch | HEAD | O que muda | Status |
|---|---|---|---|
| `best-of-three` | `4252d87` | Spec best-of-three (só docs) | Plano item 12 (Fase 2) |
| `vst-plugin-4-canais` | `e04b115` | Suíte VST3 4 canais | Aguardando fila (item 13) |
| `skills-from-forks` | `0e5fac7` | Skill `release` do fork WebBuild | Aguardando — merge a oferecer |
| `android-offline-apk` | `e20d5fd` | APK offline + downloads | Aguardando — retomar e release |
| `eng-plan` | `2623a90` | Plano de revisão de engenharia | Aguardando — verificar e integrar |
| `web-radio-fix` | `392fef0` | Rádio avança em frames esparsos | Aguardando — QC REPROVADO (incompleto) |
| `web-front` | `2cf45ce` | Placa Reborn na linha do logo | Aguardando — QC REPROVADO (incompleto) |
| `web-focus-fullscreen` | `133a726` | Fullscreen com foco num módulo | Aguardando — verificar e integrar |

### Status desconhecido (sem veredito no plano nem no `state.md`)
| Branch | HEAD | O que muda |
|---|---|---|
| `ai-engine` | `9d12d47` | Gerador de track 303 da Reborn AI |
| `plan-deploy-revisao` | `4b5fd92` | Plano de deploy revisado (só docs) |
| `sampler-formats` | `72c4c99` | Sampler carrega FLAC/OGG/AIFF-C |
| `web-303-mockup-fix` | `a6df823` | Correção do mockup 303 |
| `web-808-wide` | `8cfa0e8` | Alargar placa da 808 |
| `web-909-wide` | `7a6b968` | Alargar placa da 909 |
| `web-classic-wide` | `90c2e56` | Skin classic wide/modular/landscape |
| `web-fx-wide` | `ffe1e6d` | Faixa FX no topo, skin moderna |
| `web-modern-landscape` | `1b987ce` | Pager landscape da skin moderna |
| `web-sampler-load` | `384cd30` | Placa do sampler no mockup v2 dark |

Caveat: os `state.md` das worktrees `web-*` são cópias do `state.md` do main (mesmo texto "Round 5"), sem veredito próprio — por isso essas branches ficam como "status desconhecido". A fonte de status é o `memory/plano-sequencial.md`.

## Relacionadas

- `openrb-orb-acid` — codebases.
- `reborn-motor` — motor.
- `reborn-como-foi-feito` — histórico.
- `reborn-docs` — docs.
