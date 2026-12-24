---
name: reborn-midi
description: "Tudo o que o Reborn faz com MIDI: tocar ao vivo, converter MIDIs em patterns, editar patterns como MIDI, e o MIDI no plugin VST3. Docs do repo: docs/midi.md, docs/standard_midi_mapping.md."
---

# MIDI — Reborn 338

Tudo o que o Reborn faz com MIDI: tocar ao vivo, converter MIDIs em patterns,
editar patterns como MIDI, e o MIDI no plugin VST3. Docs do repo:
`docs/midi.md`, `docs/standard_midi_mapping.md`.

## MIDI no standalone (NO MAIN, merge `ad157d5` + hotfix `a39d37b`, 06/12/2026)

- **Canais 1–5** = 303-1, 303-2, 808, 909, sampler (`Device::midi_event` na
  303/808/909; delega para `live_note_on/off`). **Gap: o sampler NÃO tem
  `midi_event`** — as notas do canal 5 são descartadas (o roteamento está
  pronto); frente própria futura.
- **MIDI Learn + mapa adaptativo** (`crates/orb-player/src/midi.rs`): âncora
  + faixa contígua; detecção automática da porta de entrada + re-scan +
  fallback para virtual.
- **Relógio escravo (slave clock):** escravo 500 ms após o último clock,
  offset de entrada ±1 s, atraso de saída 0–1 s, trava do knob de tempo
  enquanto sincroniza.
- **Janela Options > MIDI.** Desktop TEM MIDI (`cfg(not(target_arch =
  "wasm32"))`); o web (wasm) NÃO — o `App::midi` não existe no wasm
  (o merge quebrou o deploy do Pages por uma linha sem gate, `app.rs:2189`;
  hotfix com o gate — lição: **todo merge roda o check wasm32 da lib**).
- **Standalone vs plugin:** no standalone o MIDI chega direto do dispositivo
  (teclado/pads ligados); no plugin chega pela DAW, que roteia o teclado
  para a faixa do plugin. A detecção direta dos dispositivos é trabalho do
  standalone, não do plugin.

## Núcleo live compartilhado + paridade (11/12/2026, branch `live-pa-performance-classica`)

- Regras do dono: toda função do Live PA que couber numa instância
  existe também no standalone (e vice-versa), por caminho
  compartilhado; P0+P1+P2 com o mesmo comportamento em plugin,
  standalone e Live PA (web sem Web MIDI).
- `crates/orb-player/src/live.rs`: fonte ciente (parser por porta,
  papel BCD/teclado/genérico/clock, destino Foco|A|B|Canais), canais
  1–5→A / 6–10→B, PC 0–9 instrumento / 32–63 pattern, note-off na
  origem, Song/Latch/Gate/Note (transpose, bend/mod/aftertouch/CC64,
  CCs de seção), disparo 808/909 sobre pattern (`Command::LiveHit`),
  707 StudioAudition, Learn com soft takeover/persistência/migração,
  BCD só de fonte BCD, clock externo todo frame.
- Standalone: `orb-ui/src/midi.rs` (1 instância) + janela em português;
  Live PA: `orb-live`/`orb-live-pa` (2 instâncias, sync razão/fase,
  entrada quantizada). Studio compartilhado: `orb-ui/src/studio.rs`.
- Testes Linux sintéticos + Xvfb; hardware do dono é a prova final.

## MIDI → patterns (branch, item 9 da fila)

- Branch `midi-to-303-patterns`, HEAD `7b7e3e5`. **CONCLUÍDO 05/12/2026:**
  1501/1501 MIDIs convertidos (1418 ok; 7 erros de parse; 76 pulados — o
  conversor só faz 4/4): **7.354 patterns 303 + 43 por drum machine**.
- Melódico → 303 (16 passos/compasso, quantize em 16avos, transpõe oitavas
  para o alcance da 303, accent com velocity ≥ ~100, slide no legato).
  Bateria (canal 10/GM) → 808, 909 e sampler 3-M4T1C (mapa GM → lanes;
  accent por velocity, flam na 909/sampler onde faz sentido).
- Banco de fábrica `assets/patterns/factory-bank.json` (**107 entradas**:
  303-1 32, **303-2 só 11** — só há 11 patterns de baixo na biblioteca
  inteira, 808 32, 909 32) + banco completo (7.440 entradas) com origem por
  pattern; músicas novas carregam o banco via `crates/orb-ui/src/template.rs`.
- Demo `assets/demo-hard-techno.rbse` (160 BPM, song mode, 32 compassos,
  **TOCA** — pico 0,698, RMS 0,0762, 59/59 janelas com som).
- QC REPROVADO-incompleto SÓ pelos gates (suíte lib morta por SIGTERM ×3 na
  VM) — gates com VM quieta na integração. Decides abertos: banco do sampler
  em músicas novas, onde o demo `.rbse` vive no site, os 76 ficheiros 4/2 +
  7 erros de parse (frente futura).

## Editor de patterns MIDI (branch, item 10 da fila)

- Branch `midi-pattern-editor`, WIP `dcc0714`. Importar `.mid` para o
  pattern atual, editar (303: piano-roll/passos com pitch/accent/slide;
  bateria: grelha por lane com accent/flam), exportar o pattern como `.mid`.
- **Smart import (o dono, 05/12 15:45):** lê o ficheiro (tipo 0/1, tracks,
  canais, tempo, compasso, meta), classifica as partes (bateria = canal
  10/GM; melódico = com pitch), CRIA as tracks e distribui (melodia → 303-1,
  segunda melodia → 303-2; bateria → 808/909/sampler pelo mapa GM), notas no
  lugar certo (quantize em 16avos no BPM do MIDI).
- **Lê o MODO — sim:** do meta evento key signature, ou sem ele, pelo
  histograma de pitch classes; a importação PRESERVA o modo (só transpõe
  oitavas); mostra tom/modo na UI; o que não se classifica vai para a 303
  como melódico + flag na UI, nunca inventa bateria.
- **Detecção de partes + automação total (o dono, 05/12 15:46):** o importador
  acha cada tipo de parte (synth, melodia, scratch…) e monta cada parte nas
  303, automatizando tudo (um clique: ler → classificar → distribuir →
  patterns criados + resumo). **Só há 2 303s:** as 2 partes principais vão
  para 303-1/303-2 (melodia/lead primeiro, depois baixo/synth); as demais
  viram patterns adicionais no banco (32 slots) — nada descartado sem registo.
- **Falta (follow-up, item 10):** corrigir o teste de smart-import do
  Purgatory 12 (linha monofónica fragmentada pela regra de split), remover 2
  testes debug, notas de detecção de modo no `state.md`. Depois: revisor →
  merge + deploy.

## MIDI no plugin VST3 (o que já existe)

- **Note mode:** canais 1–4 = 303-1, 303-2, 808, 909; 303 pitch = nota
  (36 = C), accent = velocity ≥ 100; bateria em notas GM (36 BD, 38 SD,
  42 CH…). O clip solto numa track só soa certo se a track tiver o plugin
  (completo ou separado) em note mode.
- **Standard Mapping** (`docs/standard_midi_mapping.md`, o do ReBirth
  original): CC 7 Master level; CC 14–22 level/pan/delay por instrumento;
  CC 23–36 as 303s (waveform, tune, cutoff, reso, env mod, decay, accent);
  CC 37–63 a 808; CC 65–82 a 909; CC 64 Instrument Selection; CC 120/123
  All Sound/Notes Off. **Desligado por defeito** no plugin; ligado, ouve
  num canal remoto. As notas do remote só selecionam patterns.
- **119 parâmetros como automação do host** (`docs/plugin_usage.md`): todos
  os controlos do painel são parâmetros VST3 (automatizáveis; mexer no
  painel é gravado pelo host como automação). **NÃO são parâmetros:** o modo,
  o Preview e as mudanças lá feitas, e os dados do pattern (os passos) — o
  pattern guarda-se no projeto, não se automatiza.
- **Clip/drag-out** (`crates/orb-plugin/src/clip.rs`, task-203): pattern →
  MIDI tipo 0, 192 ticks por semínima, shuffle embutido, nome da track
  `303-1 A1` / `808 C2`; arrastar do botão do pattern para a track da DAW.
- **Botão Converter para MIDI (plano, não implementado):** a música completa
  em ficheiro tipo 1 + lanes de CC (valores da song + performance gravada) —
  ver a skill `reborn-vst3-suite` (§6.1 do plano da suíte). A automação do
  host NÃO se exporta (é da DAW); a performance ao vivo precisa de um
  gravador de automação (não existe — `Decide` D9).

## Biblioteca de MIDIs

- Repo `esaaraujo-lab/reborn-338-samples`: **1.514 MIDIs** (0,6 MB), por
  estilo/tipo, sem nomes de pacotes. `index.json` na raiz, lido pelo app em
  tempo de execução. Origem: pasta "Hard Techno" no Drive partilhado
  (69 packs). Os loops de synth têm os MIDIs emparelhados por **tom/modo,
  não por número** (MIDI 11 = E ↔ loop 12; MIDI 12 = D# Phrygian ↔ loop 13;
  MIDI 13 = D# minor ↔ loop 11).

## Onde está cada coisa

- Standalone: `crates/orb-player/src/midi.rs`, `crates/orb-ui/src/app.rs`
  (`App::midi`, `midi_event`), `docs/midi.md` §§3–4.3.
- Conversão: branch `midi-to-303-patterns` (`crates/orb-ui/src/template.rs`,
  `assets/patterns/factory-bank.json`, `assets/demo-hard-techno.rbse`).
- Editor: branch `midi-pattern-editor` (`crates/rbs/src/midi.rs`).
- Plugin: `crates/orb-plugin/src/clip.rs` + `drag.rs`,
  `docs/standard_midi_mapping.md`, `docs/plugin.md` §§8–9, 12.
- Suíte/conversor: skill `reborn-vst3-suite`; fila: `memory/plano-sequencial.md`
  (itens 9, 10, 13).

## Scanner de dispositivos + gerador automático de mapa (o dono, 11/12 23:37)

- Live PA e standalone escaneiam os dispositivos conectados e mostram o
  estado do mapa de cada um: conhecido/embutido (BCD; repositório quando
  a biblioteca ligar), salvo na instância, ou sem mapa.
- **Testar mapa**: escuta o dispositivo e mostra o que chega.
- Problema no mapa ou dispositivo desconhecido → **gerador automático
  guiado** (`orb_player::live::MapGenerator`): Play/Stop, foco
  303-1/303-2/808/909/707, volume, BPM master, cutoff 303-1; mover o
  controle captura CC/nota. Salva na instância (mapa do Learn) e
  exporta/importa arquivo `.rebornmap` (texto, `export_map`/`import_map`,
  importação tolerante).
- Coordenação: frente da biblioteca dona dos mapas do repositório;
  frente Live PA dona da tela/roteamento. Na integração, "mapa
  encontrado" inclui o repositório.
- Live PA sem modo preto (23:29): dois Reborns lado a lado na janela de
  fundo, load pelo menu Arquivo igual ao standalone, celular com
  pinch zoom/pan e duplo toque focando instrumento.

## Relacionadas

- `reborn-controladoras` — controladoras.
- `reborn-dj-live` — Live PA.
- `reborn-vst3-suite` — MIDI no plugin.
- `ia-mp3-midi` — MP3→MIDI.
