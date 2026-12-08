# A suíte Rebirth Curereca — documento do desenvolvimento

O que a suíte é, como cada comportamento pedido funciona, como testar no Ableton Live
(Mac e Windows) e o que fica para as próximas frentes. Este documento acompanha os
commits da frente `rebirth-curereca` (PR #3) e a memória do projeto (`memory/state.md`,
2026-12-08). O repositório foi renomeado: **esaaraujo-lab/Reborn-338** (as URLs antigas
de OpenRB-338 redirecionam).

## 1. A visão (o pedido)

A Rebirth Curereca é a suíte **completa e modularizada** do ReBirth: vários instrumentos
e efeitos **independentes** (cada um um plugin próprio) que **conversam entre si** e
**trabalham juntos** ao carregar um `.rbs`. Cada instância pode vir de um `.rbs`
diferente — mesclar dois ou mais `.rbs` cria uma música completa e nova. Cada instância
carrega o **próprio mod** da biblioteca (um mod para o 808, outro para o 909, outro para
o 707/sampler, na mesma sessão da DAW). O nome da suíte é o pedido do Elton (08/12).

Dois princípios guiaram a implementação:

1. **A DAW é o sequenciador.** A suíte não tenta ser o host: cada instância segue o
   transport da DAW e as faixas tocam juntas no tempo do host. A mescla acontece na DAW.
2. **O `.rbs` é a fonte.** Carregar um `.rbs` num instrumento traz os dados daquela
   máquina (padrões, knobs, mixer, racks de efeito dedicados, performance TRAK); o
   Converter para MIDI leva as automações para as faixas da DAW quando o usuário quiser
   editar fora do plugin.

## 2. Identidade (commit 83af3cc)

| Plugin | Nome | VST3 class id (GUID) |
| --- | --- | --- |
| Rack | Rebirth Curereca Rack | `F1427895-0925-41F8-9E71-2F6C2BB817D2` |
| 303 | Rebirth Curereca 303 | `BEE4EDF9-5B05-4F77-852F-D7A8BE8127D5` |
| 808 | Rebirth Curereca 808 | `0DACD4A4-84F6-44B2-BCB7-C62601222BB1` |
| 909 | Rebirth Curereca 909 | `AEB61975-A1DB-42B3-A2BE-C5C2D57CBA49` |
| Sampler | Rebirth Curereca 3-M4T1C | `9073B98B-07DC-4E46-8B36-CC5E48C3AAD3` |

- Vendor: **Rebirth Curereca**. URL do projeto inalterada.
- **GUIDs novos em todos os cinco** (uuidgen, 2026-12-08): a suíte instala **ao lado**
  dos builds antigos Reborn 338/OpenRB-338 — o host trata como plugins diferentes, e
  nenhum projecto antigo quebra.
- Strings de marca que seguem a suíte: o item *About Rebirth Curereca Rack...*, os
  títulos da janela e da página (`Rebirth Curereca Rack - <música>`), as portas MIDI
  virtuais (`Rebirth Curereca Virtual In/Out`), o erro do documento json, a track
  conductor do export (`Rebirth Curereca`) e o nome do ficheiro do Converter
  (`Rebirth-Curereca-full.mid`).

## 3. Os componentes e os canais

- **Rack**: a estação completa (os 4 instrumentos + master FX + mixer), um único plugin.
- **Singles**: um plugin por máquina, com o rack de efeitos dedicado daquela máquina
  (o 303 tem o seu delay dedicado; 808/909/3-M4T1C idem, pela spec `.RBS`: SMPL +
  RFXD/RACK → StudioSettings + StudioSample).
- **Canais** (0-based no export, 1-based no MIDI): 303-1 = ch 1, 303-2 = ch 2,
  808 = ch 3, 909 = ch 4; a track do sampler (3-M4T1C) existe só nomeada (o `.rbs` não
  tem 5º dispositivo — as lanes do sampler são áudio, não notas); a Master usa o canal
  remoto (padrão 16). Um single escuta **o canal da sua secção** (`single_channel_of`) —
  por isso as tracks exportadas e os clips da DAW tocam na instância certa sem roteamento
  extra.

## 4. Fluxos implementados

### 4.1 Abrir um 303 e carregar um `.rbs` (D5 + D7)

1. *Load* escolhe o ficheiro `.rbs`.
2. O single **filtra o song para a sua máquina** e carrega tudo: padrões, knobs, mixer
   da faixa e **os racks de efeito dedicados daquela faixa** (SMPL + RFXD/RACK).
3. Quando o `.rbs` tem duas ou mais instâncias do tipo (o 303 **sempre** tem as duas;
   módulos extra do chunk RACK acrescentam instâncias aos outros), o **picker** pergunta
   qual carregar (a primeira pré-selecionada; *Cancelar* mantém o que toca).
4. **Mods por instância**: cada instância guarda o próprio mod (*Mods → Load* no editor
   dela); o estado é por instância, então três mods diferentes (808, 909, 707) vivem na
   mesma sessão sem interferir.

### 4.2 A sugestão do segundo 303 (commit 57c39f2)

Após carregar uma instância, se o `.rbs` tiver **outras** instâncias do tipo ainda não
carregadas, o editor abre a janela *"Rebirth Curereca — as outras instâncias"*:

> "O ficheiro também tem 303-2. Abra outra faixa MIDI com este plugin, carregue o mesmo
> ficheiro e escolha 303-2 na pergunta: as faixas tocam juntas, no tempo do host."

É a lógica pedida — **carrega o primeiro, sugere o segundo noutra faixa MIDI** — e vale
para os demais (808/909/sampler com módulos RACK: a mesma janela lista os módulos). A
função é pura (`parallel_hint`, com teste unitário) e a janela fecha com *Ok*.

### 4.3 Exportar para a faixa MIDI com todas as automações (Fluxo A + `only`)

*File → Converter para MIDI...* escreve um MIDI tipo 1 (`Rebirth-Curereca-full.mid`):

- **Rack**: 7 tracks — conductor `Rebirth Curereca` (Set Tempo do `.rbs`, marcadores de
  loop), uma track por instrumento, 3-M4T1C (nomeada, vazia) e a **Master**.
- **Single**: **só a sua máquina** — conductor + a track da máquina + a Master (com os
  CCs dos FX master da própria instância). É o que permite a mescla modular: cada faixa
  da DAW leva um instrumento e a automação dele; o rack continua exportando tudo.
- O que viaja: notas nos canais das máquinas, **CCs do Standard Mapping** (knobs por
  CC, mixer level/pan/delay send em CC 11..22, knobs dedicados da seção 11 do mapping,
  e os **sends do reverb** — CC 8/9/10/1, um por canal, quando a unidade está on),
  a **performance TRAK gravada** (os eventos de tick 0 viram o estado inicial; os demais
  viram as lanes), o gate por `enabled`, o flam do 909 como graça, o repetidor de padrão
  curto, e **mixer routing e FX on/off como notas de toggle §4 no canal remoto**.
- O que não viaja (documentado em `docs/plugin.md` §14): kits e mods, os outros knobs
  dos racks dedicados e o vintage. O reverb send viaja desde 2026-12-09 (T-CUR-RV:
  chunk `RVRB`, CCs 8/9/10/1, knob na janela Master — ver §7).

### 4.4 Mesclar dois ou mais `.rbs` (a mescla modular)

Na DAW, hoje, sem nada além da suíte: cada faixa recebe uma instância, cada instância
carrega o `.rbs` que quiser (os 303 do song A, o 808 do song B, o 909 do song C), as
faixas tocam no mesmo transport. Para consolidar num ficheiro novo, o Converter de cada
instância exporta a máquina dela e o arranjo da DAW se torna a música nova.

E dentro do plugin, o comando **File → Mesclar .rbs...** (2026-12-09): escolhe um
ficheiro, a janela "Rebirth Curereca — mesclar .rbs" oferece as máquinas dele (303 1,
303 2, 808, 909; o sampler só quando o ficheiro traz SMPL; os FX master), e "Mesclar e
salvar..." escreve a música nova como `.rbs` (`A + B.rbs` por omissão). A máquina
mesclada traz padrões, knobs, canal do mixer, track de automação, rack dedicado (RFXD
segue a máquina nos dois sentidos) e kit explícito (RKIT, só quando a outra música tem
um); o conductor (tempo, loop, song mode, mod), o Rack e o bitcrusher ficam os da
música que toca, que não é recarregada — o resultado é um ficheiro novo.
(`rbs::Song::merge_machines`; a janela no editor do plugin; 1.x é recusado.)

## 5. Testar no Ableton Live (Mac e Windows)

1. **Instalar**: os cinco `.vst3` → Mac: `/Library/Audio/Plug-Ins/VST3`; Windows:
   `C:\Program Files\Common Files\VST3`. Builds caseiros não são assinados: no Mac,
   `xattr -cr` sobre os bundles antes do rescan.
2. **Rescan**: *Preferences → Plug-Ins* → ativar *"Use VST3 Plug-In System Folders"* →
   *Rescan*. Os cinco aparecem pelo nome Rebirth Curereca.
3. **Sessão modular**: faixa MIDI → arrastar o plugin → *Load* → o `.rbs` → responder o
   picker → seguir a sugestão para o 303-2 numa faixa duplicada. Repetir para 808/909/
   sampler, cada um com o `.rbs` que quiser (é a mescla). Clipes de MIDI na faixa tocam
   a máquina nos canais corretos sem roteamento manual.
4. **Converter → faixa MIDI**: no plugin, *File → Converter para MIDI...* → arrastar o
   `.mid` para a área de arranjo do Live: ele cria uma track por track do ficheiro, com
   notas e **CCs como envelopes de clip**; mover os clips para as faixas dos plugins.
   Os canais já correspondem; os toggles §4 chegam pelo canal remoto.
5. **Tempo**: o `.mid` traz o BPM do `.rbs` como Set Tempo — alinhar o BPM do projecto
   do Live quando fizer sentido. O plugin segue o transport do host (deadband de
   48 ticks), então tudo fica no tempo do Live.
6. **Windows**: mesma receita, sem Gatekeeper; o rescan é o mesmo menu.

## 6. Testes e QC

- `crates/orb-plugin/src/clip/tests.rs`: o parse-back do tipo 1 (padrões, arranjo, CCs
  dedicados, sampler vazio, cap de loop-end, lanes TRAK, gate `enabled`, repetidor,
  tempo/marcadores, toggles de mixer, flam do 909, descarte pos ≥ 32000, tuning do 808
  pré-4.2) + o novo **export por máquina** (`full_song_only_keeps_the_machine_track_and_
  the_master`).
- `crates/orb-plugin/src/editor.rs` (unit): a sugestão (`the_parallel_hint_...`).
- `crates/orb-plugin/tests/single_channel.rs`: ch 1 toca o single 808, ch 2 silêncio.
- `crates/orb-plugin{-single}/tests/exports.rs`: a identidade da fábrica por feature
  (nome e GUID próprios, nunca o do rack).
- **Loop qc-dev** (`memory/qc.md`): fmt nightly-2026-10-18 (o mesmo do CI), testes do
  crate tocado, commit por mudança lógica, push imediato, state.md antes de responder.
  Builds isolados de `-p orb-plugin[-single]` precisam do workaround `--features
  orb-ui/app` (dívida conhecida: eframe ungated). Na sandbox: toolchain 1.99.1 em
  `work/` (sobrevive a reciclagem) e ALSA em `work/alsa/prefix`. Os gates de cdylib
  (exports/reaper/ui nativos, clippy wasm) rodam no **CI do PR #3** — a sandbox esgotou
  o disco de 9.9G antes deles.

## 7. Roadmap (as próximas frentes)

1. ~~**Reverb send com fio completo**~~ — **feito** (2026-12-09, T-CUR-RV): o motor já
   recebia o áudio pós-fader dos 4 canais no bus do reverb (`Studio::channel`) — faltava
   a fonte dos valores. Agora: chunk `RVRB` no `.rbs` (a unidade on/off, os 4 sends e o
   return, parse leniente), `document::ReverbState` ida e volta com o chunk, a janela
   Master com On + 4 send sliders + RETURN (o padrão do bitcrusher; o box de settings
   leva ao motor, que já roda predelay → convolver → return), o plugin honors o chunk
   no `studio_of_doc`, e os CCs do Decide D10-RV — um por canal, raw 0..127: CC 8 o
   303-1, CC 9 o 303-2, CC 10 o 808 e CC 1 o 909 (o binário não age em nenhum de 0..6,
   §3 do mapping) — no export (tick 0, só com a unidade on) e no input side (wire 39;
   um CC movido liga a unidade). A dívida do knob na fileira do mixer (arte de skin,
   via orb-ui-art) fica para depois; a janela Master cobre o ajuste.
2. ~~**File → Mesclar .rbs...**~~ — **feito** (2026-12-09, ver §4.4): escolhe um
   ficheiro, substitui as máquinas escolhidas do song atual (padrões, knobs, mixer,
   racks, kit), mantém o conductor e salva como música nova via `rbs::Song::write` +
   `rbs::Song::merge_machines` (o send do reverb segue a máquina mesclada).
3. **D9**: o gravador de performance *nova* dentro do plugin (Fase 4b do plano).
4. **Fase 1b**: o editor de fileira única no single (hoje mostra o painel completo).
5. **Fase 5**: instalador dos 5 componentes + pluginval no release.

## 8. As skills do agente local

- `.claude/agents/` — `agent-worker` (tarefa de backlog com worktree e 1 commit por
  tarefa), `agent-reviewer` (revisão read-only antes do merge), `agent-chore`,
  `agent-complex`: o sistema de backlog do motor.
- Skill `qc-dev` (sandbox): o loop de QC da suíte — gates mínimos, commit estilo repo,
  push imediato, state.md. Foi o fluxo usado na frente `rebirth-curereca`.

## 9. Referências

- `docs/plugin.md` §14 — o Converter, o export por máquina e os testes.
- `docs/standard_midi_mapping.md` §11 — os CCs dos racks dedicados e o espaço de CC.
- `memory/state.md` (2026-12-08) — o registro desta frente.
- PR #3 — `rebirth-curereca` → `vst3-suite` (o CI do PR roda os gates de cdylib).
