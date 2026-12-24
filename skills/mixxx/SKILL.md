---
name: mixxx
description: "Mixxx é o software de DJ livre (gratuito, open source) que o Live PA do Reborn usa como referência de comportamento. Fonte: mixxxdj/mixxx, versão estável 2.5.6 (lançada 2026-03-27), licença GPL-2.0, ~7.500 estrelas, roda em GNU/Linux, Windows e macOS. Site: https://mixxx.org · Manual 2.5:…"
---

# Mixxx — skill master (DJ)

**Mixxx é o software de DJ livre (gratuito, open source) que o Live PA do
Reborn usa como referência de comportamento.** Fonte: `mixxxdj/mixxx`,
versão estável **2.5.6** (lançada 2026-03-27), licença **GPL-2.0**, ~7.500
estrelas, roda em GNU/Linux, Windows e macOS. Site: https://mixxx.org ·
Manual 2.5: https://manual.mixxx.org/2.5/en/ · Repo:
https://github.com/mixxxdj/mixxx

## Regra de licença — ler antes de qualquer coisa

- **Estudar o comportamento e reimplementar em Rust. NÃO copiar código
  C++ do Mixxx.** O que se aproveita é a ideia, o comportamento e a
  interface — nunca o fonte.
- Onde copiar/adaptar trecho GPL for inevitável: manter o cabeçalho de
  licença e a atribuição, e o trecho copiado segue GPL (autorização do
  o dono, 06/12/2026, "Se necessário copia e adapta para nossos
  projetos", para os projetos de DJ pesquisados).
- Docs convertidos (fonte desta família, lidos em 09/12/2026):
  `~/workspace/tools/pdf-to-md/converted/` — `readme-md.md`,
  `mixxx-org-features.md`, `djing-with-mixxx.md`, `effects.md`,
  `library.md`, `controlling-mixxx.md`.

## A diferença central (não esquecer)

- **Mixxx toca arquivos de áudio** (MP3, FLAC, WAV, AIFF, Ogg, Opus).
  **O Live PA toca músicas `.rbs` no motor ReBirth** — o deck renderiza
  o arranjo da música, não reproduz um arquivo.
- **BPM é parâmetro da música `.rbs`, não precisa detectar.** Não existe
  detecção de BPM/key/beatgrid no Reborn — nem análise de arquivo.
- **Waveform vem do áudio renderizado** (F7 / `WavePrecompute`: render
  offline no load, loop off, 1 pico por bloco de 64 frames, escala
  0..=1), não de análise de arquivo de áudio.
- **O motor Reborn não é um mixer de arquivos.** Cada deck é um `Engine`
  independente; a mistura é soma de dois motores com ganhos
  (ver `reborn-dj-live`).

## Arquitetura do Mixxx (o mapa mental)

- **4 decks** (2 visíveis por padrão em algumas skins) — cada um carrega
  uma faixa e tem PLAY/CUE, pitch, jog, sync, gain, EQ, key lock.
- **Biblioteca** (SQLite): Tracks, Auto DJ, Playlists, Crates, Computer,
  Recordings, History, Analyze; busca, ordenação por várias tags,
  MusicBrainz, integração com bibliotecas externas.
- **Unidades de efeito:** 4 units, até 3 efeitos em cadeia cada; roteamento
  para decks, micros, aux, main, PFL e buses do crossfader.
- **Controladores:** MIDI/HID com mapas (Certified e Community), MIDI
  Scripting em JavaScript (biblioteca Components-JS), Controller Wizard.
- **Vinyl/DVS (timecode):** controle por vinil/CD timecode — **fora de
  escopo no Reborn**.
- **Gravação e broadcast:** grava o mix (WAV/FLAC/Ogg), transmite por
  Shoutcast/Icecast — **fora de escopo no Reborn** (gravação de set é P2,
  sem broadcast).
- **Skins:** 4 skins, layout configurável — **não se aplica** (o Live PA
  tem visual próprio, escuro estilo Traktor/Serato/Rekordbox).

## Sub-skills (esta família)

- **mixxx-djing** — `custom-skills/mixxx-djing/SKILL.md` — decks,
  PLAY/CUE, pitch, sync/beatmatching, waveform (rolante + overview),
  loops, hotcues, quantize, crossfader e curvas, intro/outro, gravação.
- **mixxx-effects** — `custom-skills/mixxx-effects/SKILL.md` — FX units,
  EQ 3 bandas, filter, metaknobs, medidores e normalização de loudness.
- **mixxx-library** — `custom-skills/mixxx-library/SKILL.md` — biblioteca:
  crates, playlists, ordem por BPM, rádio/Auto DJ (referência do Auto
  Mix P6), intro/outro.
- **mixxx-controlling** — `custom-skills/mixxx-controlling/SKILL.md` —
  MIDI Clock sync, MIDI Learn/Controller Wizard, mapa BCD3000/BCD2000,
  atalhos de teclado, mouse.
- **reborn-dj-live** — `custom-skills/reborn-dj-live/SKILL.md` — o lado
  Reborn: dois motores, Live PA (app separado, crate `orb-live-pa`),
  diagnósticos e lições. Ler junto com esta família.

## Priorização já decidida (o dono, 09/12/2026)

- **P1 — núcleo:** Sync Lock sem botão manual (sync automático), waveform
  rolante + overview, crossfader com curva, medidores + normalização,
  hotcues + quantize, crates/playlists + ordem por BPM.
- **P2 — próximo:** beat loop, beat roll/censor, EQ 3 bandas + filter por
  deck, Auto DJ como referência direta do Auto Mix P6 (intro/outro e
  transição Full Intro+Outro), atalhos de teclado, gravação de set.
- **P3 — depois:** key lock / Master Tempo (difícil: time-stretch sobre
  áudio renderizado), FX units (começar com 1 FX por deck, não o rack
  inteiro), Controller Wizard / MIDI Learn UI + soft takeover, sampler
  decks.
- **Fora de escopo:** 4 decks, DVS/timecode, broadcasting, microfone/aux,
  importar bibliotecas de outros DJs, MusicBrainz, grades de BPM variável,
  skins do Mixxx.
- **Não se aplica ao Reborn:** detecção de BPM/key, MusicBrainz, importar
  biblioteca de outro DJ — o BPM é parâmetro da `.rbs` e a biblioteca é
  o catálogo online de `.rbs`/`.rbm`.

## Onde está cada coisa

- Docs convertidos: `~/workspace/tools/pdf-to-md/converted/` (ver acima).
- App Live PA: `crates/orb-live-pa` (branch `live-pa`, commit `6423fa9`,
  revisor MERGE + QC APROVADO, 09/12/2026).
- Relatório F7 (waveform): `~/workspace/dj-wave-load-relatorio-live-pa.md`.
- Planos: `~/workspace/memory/plano-acao-prioridades.md` (P0: Live PA).

## Relacionadas

- `mixxx-djing` — decks/sync.
- `mixxx-controlling` — controle/MIDI.
- `mixxx-effects` — FX.
- `mixxx-library` — biblioteca.
- `reborn-dj-live` — Live PA.
