---
name: mixxx-controlling
description: "Como se controla o Mixxx — e como isso vira o controle do Live PA. Fonte: Mixxx v2.5.6, manual cap. 7 (\"Controlling Mixxx\"). Doc convertido em ~/workspace/tools/pdf-to-md/converted/controlling-mixxx.md. Regra: estudar o comportamento e reimplementar em Rust; não copiar C++ (ver mixxx)."
---

# Mixxx — Controlando (mouse, teclado, MIDI, controladoras)

**Como se controla o Mixxx — e como isso vira o controle do Live PA.**
Fonte: Mixxx v2.5.6, manual cap. 7 ("Controlling Mixxx"). Doc
convertido em `~/workspace/tools/pdf-to-md/converted/controlling-mixxx.md`.
Regra: estudar o comportamento e reimplementar em Rust; **não copiar
C++** (ver `mixxx`).

## Mouse e touchpad

- **Clique esquerdo:** ação padrão do controle; clicar num valor da
  track list permite editar (ex.: o ano da faixa).
- **Duplo clique / botão direito num knob ou fader:** volta ao valor
  padrão (útil em touchscreen, onde botão direito é chato).
- **Arrastar:** muda o valor do controle; arrastar faixas da lista para
  decks, crates, playlists.
- **Roda do mouse:** muda o valor do controle sob o cursor.
- **Dica:** passar o mouse sobre um controle mostra o tooltip com as
  ações de clique esquerdo/direito (e os atalhos de teclado).
- **No waveform:** arrastar/roda ajusta zoom e taxa de reprodução.

## Teclado

- **Mapeamento padrão (teclado en-us):** lado esquerdo para o deck 1,
  lado direito para o deck 2. Permite ações simultâneas (ex.: dar play
  no deck 1 enquanto para o deck 2) — coisa que o mouse não faz.
- **Liga/desliga em tempo de execução:** Options → Enable Keyboard
  Shortcuts (útil para quem usa controladora ou vinil).
- **Personalizar:** dá para criar um mapeamento próprio de teclado.
- **No Live PA:** atalhos de teclado existem (P1). Ver `reborn-dj-live`
  para o mapa atual.

## Controladores MIDI/HID

- **Qualquer controlador MIDI/HID reconhecido pelo SO funciona** — desde
  que exista um arquivo de mapeamento dizendo ao Mixxx como entendê-lo.
- **Dois níveis de mapeamento:**
  - **Mixxx Certified:** verificados pela equipe do Mixxx, distribuídos
    com o Mixxx (ex.: Pioneer DDJ-SB2, Numark Mixtrack Pro 3, Allen &
    Heath Xone K2, Hercules DJ Console Series).
  - **Community Supported:** verificados pela comunidade; a equipe não
    tem os aparelhos para verificar — podem ter bugs.
- **Carregar um mapeamento:** conectar a controladora → abrir o Mixxx →
  Preferences → Controllers → selecionar o aparelho → escolher o mapa em
  Load Mapping → marcar Enabled → Apply. Repetir por aparelho.
- **Instalar um mapa do fórum:** colocar o `.xml` (e o `.js`, se houver)
  na pasta User Mappings (Preferences → Controllers → Open User Mapping
  Folder); fechar e reabrir as preferências para atualizar a lista.
- **Mapear a própria controladora:** Controller Wizard (assistente) ou
  MIDI Scripting total (JavaScript, biblioteca Components-JS — blocos
  para units/decks inteiros ou controles isolados).

## MIDI Clock sync

- O Mixxx sincroniza por MIDI Clock (relógio externo vira o tempo).
- **No Live PA: MIDI Clock sync real** — o clock vira o master tempo
  (`ClockSync` em `midi.rs`). Sync automático, sem botão Sync morto.

## Controller Wizard / MIDI Learn (P3)

- **Wizard:** assistente que guia o mapeamento de um controlador novo
  (aprender cada controle por toque).
- **MIDI Learn:** tocar um controle físico e atribuir a função na hora.
- **Soft takeover:** o controle físico só assume o valor quando passa
  pelo valor atual do software (evita saltos ao trocar de deck/foco).
- **No Reborn:** MIDI Learn genérico já existe no DJ
  (`LearnedTarget::Dj` + `Action::Dj`, persistência `cc:dj:...`); a UI
  de Wizard/Learn + soft takeover é P3.

## Timecode (vinil/CD) — fora de escopo

- **Vinyl control / DVS:** tocar a faixa com turntable ou CDJ via vinil
  ou CD timecode — simula o vinil com a coleção digital. O Mixxx é o
  único software livre de timecode para Windows, macOS e Linux.
- **Fora de escopo no Reborn.** Não há DVS no Live PA.

## Adaptação Reborn (controladoras do Live PA)

- **Controladora do dono: BCD3000** (a BCD2000 também listada). Mapa
  completo: **20 CCs, 37 botões, 25 LEDs** (`memory/dj-live-bcd.md`) —
  cada um com função no modo DJ e no modo live, com o banco do
  instrumento em foco e feedback de LED.
- **Correção (06/12/2026) dos CCs de LED PLAY/CUE:** valores certos e contexto em `reborn-dj-live` (dona do mapa BCD3000 no Live PA).
- **Mapa no Live PA** (`midi.rs`, `bcd_action`): PLAY/CUE trocados entre
  os modelos, pitch CC 11/12, gain, xfade, jog, LOAD/NUDGE/SYNC;
  testes cobrindo os dois modelos.
- **Mapas MIDI convertidos (06/12/2026): 53 mapas, 50 modelos únicos**
  (Mixxx 22, Traktor `.tsi` 15, VirtualDJ 3, Serato 2 parciais, djay 11),
  em `memory/dj-live-midi-maps.md` — valores dos arquivos, não medidos
  no hardware; confirmar no aparelho antes de virar mapa padrão.
- **Sem Web MIDI na web** (gap conhecido, igual ao app principal) —
  controladora só no standalone. **O mapa MIDI ignora o canal** (Decide
  registrado: se deve respeitar um canal).
- Rotaries de EQ / botões FX / loop / scratch sem função na v1 do Live
  PA (Mixxx P2, documentado em `midi.rs`).
- **Navegação de instrumentos pela controladora:** foco em 5 instrumentos
  (303-1 → 303-2 → 808 → 909 → sampler); FX ▲/▼ navega, ACTION volta
  para 303-1; banco FX Data 1–4 segue o foco. Ver `reborn-dj-live`.

## Relacionadas

- `mixxx` — master.
- `reborn-controladoras` — mapas de controladoras.
- `reborn-dj-live` — Live PA/BCD3000.
- `reborn-midi` — MIDI do app.
