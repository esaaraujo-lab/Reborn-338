# Rebirth Curereca — documentação do desenvolvimento (frente `rebirth-curereca`)

Data: 2026-12-09. Branch da frente: `rebirth-curereca` (PR #3 → `vst3-suite`). Repo
renomeado: **esaaraujo-lab/Reborn-338** (URLs antigas de OpenRB-338 redirecionam).
Este documento vive na pasta de conhecimento do agente (`memory/`), ao lado dos planos,
e é o ponto de partida do agente local nesta frente. O log corrido é o
`memory/state.md` (lido no início de cada sessão — não re-derivar o que está lá). O
documento de produto (visão, identidade, fluxos, receita do Ableton Live Mac/Win,
testes, roadmap) é o `docs/suite.md`; a especificação do export é a
`memory/rbs-para-midi-ableton.md` e o `docs/plugin.md` §14.

## 1. Estado da frente (o que está pronto)

A suíte completa existe e está no PR #3, aguardando decisão de merge do dono. Os cinco
plugins compilam, passam nos gates da frente e carregam no host:

- `83af3cc` — a identidade: rack "Rebirth Curereca Rack", singles "Rebirth Curereca
  303/808/909/3-M4T1C", vendor "Rebirth Curereca", 5 GUIDs novos (uuidgen, 2026-12-08).
  Instala ao lado dos builds Reborn 338 antigos; nenhum projeto antigo quebra.
- `2374693` — os quatro singles por máquina + o rack, canal próprio por instância
  (`single_channel_of`): 303-1 = ch 1, 303-2 = ch 2, 808 = ch 3, 909 = ch 4, sampler
  só nomeada, Master no canal remoto (16).
- `b3e6ccd` — o export MIDI tipo 1 pela spec `.RBS` (Fluxo A, `clip::full_song`):
  notas, CCs do Standard Mapping, mixer level/pan/delay send, performance TRAK como
  lanes, gate por `enabled`, flam do 909 como graça DEPOIS do hit (o motor), repetidor
  de pattern curto, toggles §4 no canal remoto, Set Tempo + marcadores de loop.
- `fd585d3` — o export por máquina no single (`FullSong.only`): conductor + a track da
  própria máquina + a Master. É o que permite a mescla modular na DAW.
- `57c39f2` — a sugestão pós-load (`parallel_hint`, função pura com teste): carregada
  uma instância, o editor abre "Rebirth Curereca — as outras instâncias" e manda abrir
  outra faixa MIDI com o mesmo ficheiro escolhendo a outra instância (o pedido literal
  do Elton: carrega o primeiro, sugere o segundo noutra faixa MIDI).
- `c11bc9a` — o nome do ficheiro do Converter segue a suíte (`Rebirth-Curereca-full.mid`).
- CI (2026-12-08): workspace exclui o single e o job `single` roda clippy+exports por
  feature (verde nos 4); validators passam `--features orb-ui/app`; headers X11 nos
  jobs Linux; dívida de UI herdada documentada (4 testes `wired.rs` da frente).

## 2. Mapa pedido → implementado → pendente

| Pedido (Elton) | Estado | Onde |
| --- | --- | --- |
| Abrir um 303 e carregar um .rbs → carrega os racks de efeito daquela faixa | **Feito** | picker filtra o song para a máquina (SMPL + RFXD/RACK); `docs/suite.md` §4.1 |
| Exportar para a faixa MIDI com TODAS as automações do equipamento e dos Patterns, como no rack | **Feito com limites documentados** | notas + CCs + TRAK + toggles §4; NÃO viajam: kits/mods, outros knobs dos racks dedicados, vintage, reverb send — `docs/plugin.md` §14 |
| Indicar/sugerir carregar o segundo 303 noutra faixa MIDI, configurações completas e funções iguais | **Feito** | `parallel_hint` + janela pós-load; segunda instância = mesma lógica do picker |
| Abrir mais um 303 / demais dispositivos com a mesma lógica | **Feito** | módulos do chunk RACK acrescentam instâncias a 808/909/sampler; a janela lista os módulos |
| Mods por instância (um mod por máquina na mesma sessão) | **Feito** | estado por instância; *Mods → Load* no editor dela |
| Mesclar 2+ .rbs numa música nova | **Feito** | *File → Mesclar .rbs...* (2026-12-09): janela no editor do plugin, `rbs::Song::merge_machines` + `Song::write`, salva como música nova (`A + B.rbs`); a mescla na DAW continua valendo — `docs/suite.md` §4.4 |
| Reverb send no export (Reverb/Delay completos) | **Feito** | T-CUR-RV (2026-12-09): o motor já tapava os 4 canais no bus (`Studio::channel`); faltava a fonte — chunk `RVRB`, `document::ReverbState`, janela Master (On + 4 sends + RETURN), CCs D10-RV (8/9/10/1, um por canal, raw) no export e no input (wire 39) — `docs/suite.md` §7, `docs/standard_midi_mapping.md` §11 |
| D9 (performance nova gravada dentro do plugin) | **Pendente** | Fase 4b do plano (`memory/vst-plugin-suite-plano.md`) |
| Editor de fileira única no single; instalador 5 componentes + pluginval | **Pendente** | Fase 1b e Fase 5 do plano |

## 3. As skills do agente local e quem pega o quê

As skills vivem em `.claude/agents/` (definições) e `memory/` (planos, qc, este doc).
As regras de conduta estão no `AGENTS.md` raiz (backlog, formato de commit, rebase,
review). O formato de commit: seções Change/Result/Testing/Task; uma tarefa = um
commit (To Do → Done nele); o revisor é sempre passado antes do merge.

- **@agent-complex** (Opus): engenharia reversa, DSP/numerics bit-exact. Pega: o fio do
  reverb send no motor (campo na mixer channel do song, ponto do process), se o Decide
  do packed-CC confirmar; qualquer trabalho no sequenciador do export que precise de
  julgamento contra o disassembly.
- **@agent-worker** (Sonnet): trabalho delimitado com spec clara. Pega: as lanes novas
  no export, testes do clip lib, ajustes no `docs/standard_midi_mapping.md` §11; fez o
  Mesclar .rbs (T-CUR-M1).
- **@agent-chore** (Haiku): mecânico com texto pronto. Pega: atualizações de
  docs/status, entradas do state, fixtures RPP regeneradas após renames.
- **@agent-reviewer** (Haiku, read-only): veredito merge/send-back por tarefa, sempre
  antes do merge; nunca é assignee.

## 4. As próximas tarefas (ordem, escopo e aceitação)

1. ~~**T-CUR-M1 · File → Mesclar .rbs...**~~ — **feito** (2026-12-09): `rbs::Song::merge_machines`
   (`rbs::MergeMachines`) + a janela no editor do plugin (begin_merge/show_merge/save_merge)
   + testes (rbs 46 lib, plugin 49 lib, ui 246 lib, clippy workspace, fmt pinado).
2. ~~**T-CUR-RV · Reverb send com fio completo**~~ — **feito** (2026-12-09): descoberta
   que poupou o motor — o Studio do sampler arc JÁ acumula o áudio pós-fader dos 4
   canais no bus do reverb (`Studio::channel`, `Settings.sends`) e roda predelay →
   convolver → return; faltava só a fonte dos valores. Entregue em 4 commits: `RVRB`
   no rbs (`a7ad586` + o byte enabled `58c57aa`, o mesclar leva o send com a máquina),
   o wire da UI (`da08614`: `ReverbState`, janela Master On + 4 sends + RETURN, compose/
   load, plugin `studio_of_doc`) e os CCs (`e22a5d3`). O Decide D10-RV passou por uma
   **redecisão**: o packed-CC de nibbles é impossível (CC tem 7 bits; o teste do export
   pegou o writer mascarando 0x80→0) — valeram **CC 8 = 303-1, CC 9 = 303-2, CC 10 =
   808, CC 1 = 909**, um por canal raw 0..127 (o binário não age em 0..6, §3 do
   mapping; CC 1 era reserva por convenção), return sem CC (chunk + janela Master).
   Dívida: o knob do send na fileira do mixer precisa de arte de skin (orb-ui-art); a
   janela Master cobre o ajuste.
3. **T-CUR-D9 · Performance nova dentro do plugin** (Fase 4b). Aceitação: gravar TRAK
   ao tocar no editor e exportar as lanes novas.
4. **T-CUR-UI1 · Editor de fileira única no single** (Fase 1b). Aceitação: o single
   abre no painel da própria máquina; os testes `wired.rs` da dívida herdada voltam.
5. **T-CUR-P5 · Instalador + pluginval** (Fase 5). Aceitação: os 5 .vst3 num
   instalador por SO; pluginval verde no release.

Regra da frente: mexer só no que a tarefa pede; um commit por passo lógico; push
imediato; atualizar `memory/state.md` antes de responder; os gates que a sandbox não
roda (cdylib exports/reaper/ui, validators) ficam para o CI do PR.

## 5. Testar no Ableton Live (Mac e Windows) — o resumo

A receita completa está em `docs/suite.md` §5. Resumo: os cinco `.vst3` vão para
`/Library/Audio/Plug-Ins/VST3` (Mac; `xattr -cr` nos bundles caseiros antes do rescan)
ou `C:\Program Files\Common Files\VST3` (Windows); *Preferences → Plug-Ins → Rescan*;
faixa MIDI por instância, *Load* → `.rbs` → responder o picker; seguir a janela de
sugestão para o 303-2 numa faixa duplicada; *File → Converter para MIDI...* e arrastar
o `.mid` ao arranjo do Live cria as tracks com notas e CCs como envelopes de clip; o
plugin segue o transport do host (deadband de 48 ticks), então tudo fica no tempo do
Live. Windows é a mesma receita, sem Gatekeeper.

## 6. Referências

- `docs/suite.md` — o documento de produto desta frente.
- `memory/state.md` — o log corrido (entradas 2026-12-08 e 2026-12-06).
- `memory/vst-plugin-suite-plano.md` — o plano original (T11, fases, decisões fechadas).
- `memory/rbs-para-midi-ableton.md` — a spec do export .RBS→MIDI.
- `docs/plugin.md` §14 e `docs/standard_midi_mapping.md` §11 — o Converter e os CCs.
- PR #3 — `rebirth-curereca` → `vst3-suite` (o CI roda os gates de cdylib).
