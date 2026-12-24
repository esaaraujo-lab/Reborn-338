---
name: openrb-orb-acid
description: "Mapa comparativo dos três forks do OpenRB-338 e do Reborn. Usar quando precisar saber onde fica cada coisa, o que cada codebase tem, e qual usar como referência. Todos os repos abaixo são SÓ LEITURA — nunca edite, nunca commite neles."
---

# OpenRB + ORB + Acid — os três codebases

Mapa comparativo dos três forks do OpenRB-338 e do Reborn. Usar quando precisar saber onde fica cada coisa, o que cada codebase tem, e qual usar como referência. **Todos os repos abaixo são SÓ LEITURA — nunca edite, nunca commite neles.**

## Os quatro repos (locais, verificados 05/12/2026)

| Repo | Local | Origem | HEAD |
|---|---|---|---|
| Reborn 338 (nosso) | `~/workspace/src/OpenRB-338` | `esaaraujo-lab/Reborn-338` | `197b566` |
| Upstream OpenRB-338 | `~/workspace/src/OpenRB-338-upstream` | `pingw33n/OpenRB-338` | `3c5f82b` |
| ORB-338X | `~/workspace/src/ORB-338X` | fork lovkov-ops de `pingw33n/OpenRB-338` | `a48b117` |
| Acid-Recall | `~/workspace/src/Acid-Recall` | `smldms/Acid-Recall` | `89e6057` |

## O que cada um é

- **Upstream (pingw33n/OpenRB-338):** a reimplementação em Rust do motor de áudio do ReBirth RB-338 2.01, bit-exata. É a base de todos os outros. Um único set SVG de painel, fiel ao original. Sem sampler, sem skins, sem MIDI pronto, sem VST no fork ORB.
- **ORB-338X:** fork do upstream com funções extras para as duas 303. Não tem MIDI, VST nem ReWire ("standalone application only"). Não tem sistema de skins — um mod muda os sons, não o visual.
- **Acid-Recall:** fork performance-oriented do upstream. Interface única Graphite (escura), sampler de 8 lanes com WARP, 2 arpejadores, gerador de patterns, MIDI Learn + Clock IN/OUT, patterns TR 16/32/64, projetos `.recall`, DX12 padrão no Windows, ASIO/WASAPI. Release 1.1.0 estável em 02/12/2026.
- **Reborn 338:** o nosso fork. Tudo do upstream + sampler 3-M4T1C (motor da 909), formatos `.rbse`/`.rbsx`, duas skins (classic/modern), clones ORB 303/808/909, MIDI standalone, Reborn AI, biblioteca de samples no GitHub.

## Crates — quem tem o quê

| Crate | Upstream | ORB | Acid | Reborn |
|---|---|---|---|---|
| `rbs` (formato `.rbs` 4.2) | sim | sim | sim | sim |
| `rbm` (mods `.rbm`) | sim | sim | sim | sim |
| `orb-engine` (motor bit-exato) | sim | sim | sim | sim |
| `orb-cli` (bin `orb`) | sim | sim | sim | sim |
| `orb-play` (toca sem UI) | sim | — | — | sim |
| `orb-player` (tempo real) | sim | sim | sim | sim |
| `orb-ui` (desktop egui) | sim | sim | sim | sim |
| `orb-ui-art` (gerador SVG) | sim | sim | sim | sim |
| `orb-plugin` (VST3) | sim | — | — | sim |
| `orb-testkit` (inputs externos) | sim | sim | sim | sim |
| `orb-web` / `orb-worklet` / `orb-web-demo` / `orb-wasm-check` | sim | `orb-web` só | — | sim |
| `orb-fs` | — | sim | — | — |
| `orb-vst3-host` (host VST3) | — | — | — | sim (spike) |

## As 10 funções do ORB-338X (README "New in ORB-338X")

1. **GENERATE** — menu no RNDM de cada 303: 37 escalas, GENERATE/ALTER/SHIFT/RESET, UNDO/REDO. `crates/orb-ui/src/generate.rs`, `scale.rs`, `random.rs`.
2. **LFO** — em CUTOFF, RESO, ENV MOD, DECAY, ACCENT: RATE/AMOUNT, sync, seno/seno aleatório. `crates/orb-ui/src/lfo.rs`.
3. **Step LEDs** — 16 LEDs: verde edita, vermelho dentro do comprimento, amarelo tocando. Partes `assets/ui/step*led_*.svg`.
4. **Waveform como 2 imagens** — saw/square clicáveis sob TUNE. `switch_wave_0/1.svg`.
5. **Pitch preview** — tecla em pitch mode toca a nota (render de 0,5 s num segundo engine). `crates/orb-ui/src/audition.rs`.
6. **`.rbsx`** — `.rbs` + chunk `OGEN` (GENERATE/LFO/FLIP/efeitos). `crates/orb-ui/src/rbsx.rs`.
7. **Inter** — labels, logo e janelas. `assets/fonts/Inter-Medium.ttf`, `crates/orb-ui/src/fonts.rs`.
8. **Volumes** — música nova: 808 +5 dB, 909 +3,2 dB. `crates/orb-engine/src/frame/mod.rs` (`DRUM_GAINS`).
9. **SOLO/MUTE** — por canal do mixer e por lane de bateria. `crates/orb-ui/src/model.rs:358-369`.
10. **Settings unificados pattern/song** — knobs/faders/EQ não mudam ao trocar de modo. (Localização exata no código não pinpointada.)
- Extras no mesmo README: copy/cut/paste de pattern, rack de 4 efeitos (RVRB, DELAY, DIST, PCF, CHO, FLA, PHA, COMP), EQ por canal + LIMIT no master, FLIP na 808/909, KIT menu.
- **Não implementado no ORB:** MIDI, VST, ReWire.

## Acid — o que só ele tem

- **Graphite:** a única interface, escura, embutida. `docs/graphite.md`; `crates/orb-ui-art/src/graphite.rs`; cores `BACKGROUND #0e0e10`, `SURFACE #202023`, `ACCENT #d5e786` (verde-lima).
- **Medidores:** `crates/orb-engine/src/studio/meter.rs` — pico por amostra, release 24 dB/s, peak-hold 1 s, latch CLIP 3 s, clip ≥ 1.0. Frames `assets/ui/meter_15x56_0..10.svg`.
- **Sampler 8 lanes + WARP** (até 16 anchors, snap, zoom 16×, ANALYZE BPM/TRANSIENTS), GATER/SIDECHAIN, 2 arpejadores (`crates/orb-ui/src/arpeggiator/`), gerador de patterns (`crates/orb-ui/src/generator/`, `docs/pattern-generator.md`), TRIM ±12 dB nas TRs, UNDO/REDO no sampler, projetos `.recall`.
- **Correção importante — "Pitch Black Edition" NÃO é skin do Acid.** É um mod do ReBirth original (`PBE2.rbm`, 3.623.024 bytes, sha256 `797ea0f74d6f…`): `docs/rbm.md:212`. Não existe arquivo de skin com esse nome no Acid.
- **Não tem:** VST, web, Android, `.rbse`/`.rbsx`, skins classic/modern.

## Upstream — o que só ele tem (e o Reborn não trouxe)

- Sistema de backlog próprio (`backlog/` + CLI/MCP, milestones m-0…m-7, tarefas `Decide:`) e os 4 agentes `.claude/agents/` (chore, complex, worker, reviewer — só leitura).
- Corpus de testes bit-exatos + `orb-testkit` + máquina Windows de teste (`docs/test_machine.md`).
- `docs/original_bugs.md`, `docs/rewire.md`, `docs/RBS42.txt`.
- Release madura: 6 targets, `.dmg`, AppImage, instaladores, modo portable (`.portable`), versão por build time, draft release.
- Plugin: 4 efeitos como plugins próprios, 22 saídas de bateria, drag-out de pattern como clip MIDI.

## Reborn — o que só ele tem

- Sampler 3-M4T1C (motor da 909, 11 lanes + AC, chunk SMPL v1 no `.rbse`).
- Formatos `.rbse` (contêiner `CAT RBSE` — os mesmos chunks do RB40, outro catálogo; o Reborn aceita, o upstream rejeita) e `.rbsx` (chunk `OGEN`; subconjunto GENERATE+LFO+SOLO no chunk `RGEN`).
- Duas skins (classic congelada no `15b3197`, modern padrão), painéis industriais, clones ORB 303/808/909.
- MIDI standalone (sync master/slave, MIDI Learn, mapa adaptativo, canais 1–5), conversão MIDI → patterns, editor de pattern MIDI.
- Reborn AI (skills `ia-*`, geração offline-first de música completa).
- Biblioteca de samples: repo `esaaraujo-lab/reborn-338-samples` (3.709 arquivos, `index.json` lido em tempo de execução).

## Quando usar cada um como referência

- **Motor/DSP bit-exato, formato `.rbs`, corpus:** upstream (`docs/initial_investigation.md`, `docs/RBS42.txt`, `docs/original_bugs.md`).
- **Funções de 303 (GENERATE, LFO, LEDs, pitch preview, .rbsx):** ORB (`crates/orb-ui/src/generate.rs`, `lfo.rs`, `audition.rs`, `rbsx.rs`).
- **Geometria e arte do painel (SVG, layout, Inter):** ORB (`assets/ui/`, `assets/mockup/`) — o Reborn clonou daqui.
- **Medidores, sampler com WARP, arpejadores, gerador de patterns, Graphite:** Acid (`crates/orb-engine/src/studio/meter.rs`, `crates/orb-ui/src/generator/`, `docs/graphite.md`).
- **Deploy/release/plugin (modelo maduro):** upstream (`docs/building.md`, `release.yml`, `scripts/validate-plugin.sh`).
- **Tudo do Reborn (rack, sampler, MIDI, skins, AI):** `~/workspace/src/OpenRB-338/memory/` + `ROADMAP.md`.

## Forks e repos extras (atualização 05/12 13:12 → 06/12 00:15)

Base: `~/workspace/research_notes/forks-openrb-338-20261205/report.md` (42 forks, 20 itens P0/P1/P2). **Nenhum fork novo criado desde 05/12 13:12** (o total foi 42 → 43 por contagem, sem `created_at` novo; upstream sem commits novos no período).

### Atualizações nos forks conhecidos
- **deenbee/OpenRB-338 (F38)** — push 06/12 00:11, 5 commits (evolução do item P0-1 ORB-TKR): displays de 7 segmentos + transporte + Maximize/Fullscreen + VU por canal + page-follow (`6638c1f`); Song view com páginas 4/8/16/All (`aa41c87`); README atualizado (`7124997`); snaps fora do release do GitHub (`c24e75c`, `9e75651` — revoga parcial do P2-20).
- **lovkov-ops/OpenRB-338x (ORB)** — push 05/12 22:48, 11 commits (quase todos web): LTO no build web, download 9,4 → 6,7 MB gzip (`edaf3e0`); web app em retrato (`a27a17a`); som ao toque (`9d23fe3`); Save web `.rbsx` + Export `.rbs` (`269fe96`, `58f661c`); OTT THRES→MIX (`b8de3b2`); lâmpada de automação; diálogos Rename/Delete/Share.

### Repos relacionados que NÃO são forks (origem de cada item)
| Item útil | Origem |
|---|---|
| Ponte wasm MOD LAB → motor OpenRB (pattern 303 + knobs via AudioWorklet) | Marcoticx/OpenRB-338-WebBuild (criado 05/12 13:27, não-fork) |
| Estágios PATTERNS/ARRANGE/AUTOMATE/MIX + rail por máquina com meters | varyform/re-rebirth (20★, Web Audio, abre `.rbs`) |
| Web+nativo em Rust, samples WAV por voz, MIDI nativo | IvRogoz/rb-338-Craft (Rust+WASM) |
| 606 como 3ª bateria; música em JSON | verytired/afterbirth (TS+Vite, Web Audio) |
| VST3 com import `.rbs` + export MIDI | Yakobo1970/x0x (VST3+standalone Windows) |
| Deploy web zero-build; teclado acessível | mattohara42/squelch (JS puro, GitHub Pages) |
| Motor C++ medido, `.rbsx` próprio, render headless (projeto parado) | ljferdinand/reborn338 (C++17, `docs/HANDOVER.md`) |
| Banco de mods para teste | peffre/ReBirth-RB-338 (30★, coleção de mods) |
| Mapeamento MIDI físico | gh0stless/Rebirth-RB338-Controller |
| Instalador Win64 do ReBirth 2.0.1 original (+ patch NOCD) | VitalOverdose/Rebirth-Rebirthed_2026 |
| iPad / Android / PCF / Distort / Delay / ModLoader | tocoloro/iOpenRB-338, Kyoaikun/openrb-338-android (vazio), gitribs/OpenRB-PCF/Distort/Delay/ModLoader (já conhecidos) |

Não li código além dos READMEs e mensagens de commit listados — para usar qualquer item acima, ler o repo de origem primeiro.

## Relacionadas

- `reborn-codigo-master` — crates do nosso código.
- `reborn-como-foi-feito` — como cada função foi feita.
- `ia-manual-rebirth` — manual original.
- `reborn-docs` — docs.
