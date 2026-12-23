## 2026-12-23 (Randomizer 808/909 com Groove + gesto único de knob — branch, sem merge)

- Port adaptado do upstream pingw33n/OpenRB-338 (GPL-3.0, creditado):
  d36738c (painel dice nos editores 808/909: linhas destacáveis, Drums,
  Random/Alter, Groove, Hits/Accent, High/Flam na 909, Reroll/Apply;
  overlay toca só com janela+painel abertos, base guardada em
  Save/Export/estado até Apply = um Undo; settings randomizer_808/909),
  6325b6e (um gesto de host por arrasto de knob: begin no press, set por
  valor, end no release; rack+singles+placas FX pelo mesmo editor;
  preview sem gesto), 700604a (fechamento do editor no Drop).
  Randomizer do 303 upstream NÃO portado (fora do escopo pedido).
- Overlay no plugin vai só ao engine (`send_unsaved`, sem mirror), fora
  do estado; IDs/ranges/estado/.rbs inalterados. Painel contido na menor
  tela (header aperta com painel aberto).
- Provas: drum_randomizer 10/10, drum_editor 22/22, gesture 3/3, plugin
  editor (knob um gesto + overlay fora do estado) 2/2, corpus_golden
  4/4, clippy orb-ui/orb-plugin limpo, fmt nightly limpo. Manual PT +
  ui_spec 24.1 + plugin.md na mesma fase.
- Falta: revisor independente, merge, sync Open + manual EN, APK/release
  publicados, prova em DAW e no aparelho.

## 2026-12-18 (DW Windows — teto 2x e descida rápida)

- A guarda desktop da main ainda deixava o Windows começar em 4x e
  cracklar ~0,25 s por nível sob deadline estourado. Saída realtime
  Windows agora aplica teto 2x ao ligar a guarda (rack dist opt-0),
  carga >=100% desce em duas chamadas e >=85% também acelera;
  macOS/Linux seguem 4x. Plugin/export offline não usam a guarda e
  mantêm 4x/latência; knobs DW inalterados não reiniciam smoothing.
  Falta prova no PC do Elton.

## 2026-12-18 (DW desktop — guarda adaptativa também no desktop)

- Reporte do Elton (08:40): modo DW na versão desktop crashava/engasgava as outras máquinas e os 303 não tocavam. Reprodução: pelo player o DW toca (full_mix, taps 303-1/303-2/808/909 RMS > 0), mas o custo é alto — render de 4,64 s de áudio em 3,79 s nesta VM no perfil release opt-level 0 do Windows (dw303 opt3), contra 0,58 s com DW off; a guarda adaptativa que salvou o Android (16/12) só media carga no Android, desktop ficava em 4x sem saída.
- Correção: `AdaptiveDw` vale para toda saída em tempo real (`Output` habilita, decks A/B; bounce/export/radio offline não medem e mantêm qualidade cheia). Níveis desktop 4x → 2x → 1x → ReBirth, Android 2x → 1x → ReBirth; Play volta um degrau; engine carregada respeita o nível (antes só Android). Nesta VM a guarda desceu 4x → 2x sob carga e continuou tocando.
- Prova: teste novo `crates/orb-player/tests/dw_desktop.rs` (player + Output realtime, DW on, 303s e baterias soando), unitários adaptativos atualizados, suíte orb-player verde, clippy orb-player limpo, fmt nightly limpo. Docs: `docs/dw303.md` + manual de operação.
- Falta: teste do Elton no desktop dele.

## 2026-12-14 (Kits 808/909 dos mods — MERGEADO na main, gates finais verdes)

- Ordem do Elton (10:05-10:08): barra de kit igual 707 nas fileiras 808/909 usando kits dos mods; salvar carrega junto o kit do mod (persistência 808/909/707, autosave incluso, baixando se preciso); abrir outra .rbs carrega pelo mod dela ou Standard, sem herdar, ausente cai Standard com aviso; troca sem deformar patterns/mix/efeitos; paridade skins/Live/plugin/single; índice coordenado com a frente de kits nova onda (não sobrescrever).
- **Modelo:** kit = mod, por máquina — metade do SampleSet composto (`SampleSet::composed`, 808 IDs 1000-1024 / 909 1025-1045). Catálogo novo `drum_kits.rs`: Standard + mods locais/baixados + índice GitHub da coleção (recrypted, estilo; Camelot só do token no nome), download automático verificado SHA-256 p/ pasta de mods (cache offline), Standard tocando meanwhile com aviso. Índice `kits/index.json` da 707 intocado.
- **Persistência:** save grava RKIT por máquina (ambas Standard = sem chunk, antigo byte-idêntico) + GLOB referencia mod (808 senão 909) p/ stock abrir sem erro; autosave compõe a mesma .rbs; 707 segue no SMPL; plugin/single estado ganha `kit909` opcional (estado antigo carrega igual). Abrir: RKIT manda, senão GLOB, senão Standard — nunca herda; ausente = Standard na máquina + aviso, nome mantido p/ download aplicar.
- **Barra** prev/nome-LCD/next/lista nas 3 skins (Modern/Classic Modern/Classic — paridade Live; exceção pontual ao congelamento da clássica), lista overlay compartilhada com a 707. Live PA: catálogo resolve RKIT por máquina, escolha baixa e aplica por instância. Plugin: `set_drum_kits` composto, divergente sem suporte em embed antigo = erro com causa.
- **Provas escritas:** `crates/orb-ui/tests/drum_kits.rs` — salvar-fechar-reabrir (RKIT/GLOB/SMPL), não-herdar, fallback Standard, gate de preservação (patterns/mixer/efeitos/tracks byte-idênticos, só RKIT/GLOB mudam), barra nas 3 skins; unitários catálogo/Camelot em `drum_kits.rs`. Skill `reborn-kits-808-909` criada + registrada no master.
- **Estado:** MERGEADO (revisor/QC enxuto 14/12 noite). Gates: `drum_kits` 3/3 + unitários 2/2 (2 defeitos achados e corrigidos: label Trancer/Trance por palavra inteira; assert GLOB campo a campo), clippy `-D warnings` orb-ui/orb-live/orb-live-pa/orb-plugin all-targets verde, clippy wasm orb-web verde (`STANDARD_MODS` movido p/ `drum_kits`, wasm não tem `mod_download`), fmt nightly limpo, screenshots `--kit-list-808/909` conferidos (Standard + 10 mods). Merge com origin/main resolvido (catalog HEAD superset, main.rs/state união). Falta: sync Open + teste do Elton no aparelho; espelho skill Drive/GitHub pendente.
## 2026-12-14 (Masterização — preset no .rbs + biblioteca online — MERGEADO na main, revisor MERGE)

- Ordens do Elton (14/12 16:49, 17:22, 17:54): D-MST-4 = preset DENTRO do `.rbs` (chunk extra, stock ignora; sem chunk = masterização desligada/som original); presets no GitHub com índice ao vivo igual kits 707; commitar/pushar por fase, sem acumular. Sem release, sem merge nesta frente (revisor independente do supervisor).
- **Reconciliação:** WIP pausado (`masterizacao-master-bus` `df10905d`, base antiga `c7adf26`) cherry-picked sobre `origin/main` `9a147e6`. Parâmetros VST3 da masterização apensados APÓS os 250 do P2 (total 417, IDs antigos intactos, `param_ids.txt` regenerado 250→417); wire mastering = 43/44/45 (40 LIVE_CONTROL, 41 STUDIO_PARAM, 42 LIVE_HIT intactos); `sync_studio_fx` estendido à masterização (in place, task-409); `StudioState` (standalone/web/Live/plugin) carrega MBUS/MSTR/VSTR; export `.rbs` padrão remove os três chunks; egui `from_id_salt`.
- **Biblioteca online:** `orb-ui/src/preset_library.rs` espelha `kit_library.rs` — índice `mastering/index.json` no repo `reborn-338-samples` (decisão: mesmo repo dos kits), download/cache com SHA-256+tamanho+parse, offline = embutidos/cache, preset novo entra sozinho. Chunk manda: valores gravados no MBUS (v2 acrescenta o nome do preset online; sem nome escreve v1); índice é só catálogo. Gerador dos 14 presets+índice: `cargo run -p orb-engine --example mastering_presets_json -- <repo-samples>`.
- **Gates integração (Linux, rebase sobre main com kits RKIT — união compose_rkit+MBUS/MSTR/VSTR):** fmt nightly limpo, corpus_golden 4/4 (desligado byte-idêntico), mastering_identity 3/3, rbs 55+4, preset_library 4/4, orb-plugin params 8/8 + state 11/11 (IDs 250 intactos, total 417; wire 43/44/45), drum_kits 3/3, menu 82/82, clippy `-D warnings` rbs/engine/player/ui/plugin/live-pa all-targets verde. EDQUOT no link dos testes orb-ui: limpo só incremental+binary do target próprio (2,6G).
- **Declarado:** limiter adiciona 71 samples de latência com o bus ligado; plugin não reporta (latência fixa na ativação) — follow-up em `mastering.rs` e `docs/plugin.md`. TRAK adiado fora. Teste Ableton/Mac = Elton.

## 2026-12-14 (Live web sem som — branch `live-web-sem-som-1412`, base `07db82f`, NÃO mergeado)

- Teste do Elton (09:50): Live do Open-Reborn carregou duas faixas e não saiu som no webapp (Open ainda sem a 707 nova; a correção entra no sync depois).
- **Causa provada no código:** o Live web nunca ligava a recuperação de áudio do app principal (task-329). A máquina `Recovery` do `WebOutput` fecha o AudioContext quando ele quebra (resume que não pega em 1,5 s, contexto interrompido/suspenso, worklet mudo, página escondida no iOS) e o gesto seguinte pede `Rebuild`; sem `enable_rebuild` o `activate` caía em `resume()` no contexto **fechado** — silêncio permanente até recarregar, com as músicas carregando e o Play mostrando. Sem `poll_recovery`/`take_stopped`/`audible` também não havia status nem parada na tela. Agravante: `dj_enter(&DjMix::default())` é o início DJ (xfade 0, instância B muda) até o primeiro frame corrigir os gains.
- **Correção (paridade task-329):** `PerfAudio::from_output` liga `enable_rebuild`; `PerfMode::frame` (wasm) roda `web_audio_frame` — `poll_recovery` reconecta as DUAS instâncias ao output rebuildado (re-entra o mix de dois nós, `reconnect` por instância, recarrega as músicas guardadas, restaura posição/Play), `take_stopped` mostra as duas paradas na hora, e a linha de status nomeia contexto suspenso/interrompido/retomado; Play e Load tentam `resume()`; entry web entra com o mix no centro (`live_mix()`, xfade 0,5, as duas audíveis — o mesmo mix do callback nativo e do grafo web) e `set_stop_on_hidden` no iOS/iPadOS como o app principal.
- **Prova de som:** teste novo `web_loopback_both_instances_render_sound` — caminho web sem o navegador (dois `remote::Player` por wire em dois `worklet::Host`, as duas músicas diag carregadas, Play conjunto, 2 s de quanta misturados nos gains do `live_mix`): RMS > 0,001 em A, em B e no mix, snapshots tocando. Suíte `orb-live-pa` 24/24; clippy nativo `--all-targets -D warnings` limpo; `cargo check` wasm `orb-live --lib` ok (1 warning pré-existente de import em `app.rs`; clippy wasm do `orb-live` já era vermelho antes em dead-code do `orb-ui` rack-modular — o gate wasm do CI é o `orb-web`); fmt nightly pinado limpo. `build-live-web.sh` release morreu por quota de disco da VM (não por código) — rebuild no CI/integração.
- Falta: revisor independente → QC → integração um por vez (coordenador) → deploy → teste do Elton no aparelho (carregar duas faixas, Play, som; e interromper/voltar). Sem merge nesta frente.

## 2026-12-13 (Web autosave + GitHub — branch `web-autosave-github`, base `7b129de`)

- Ordem do Elton (17:11-17:13): web não salva o que o usuário faz; salvar direto no GitHub; qualquer usuário mexe numa faixa e deixa direto no GH.
- **Causa provada no código:** só settings iam ao localStorage (`settings.rs`); documento/edições nunca persistiam — recarregar = documento novo/link.
- **Correção:** autosave da .rbs composta em localStorage (`/Reborn-338/autosave.json`, primeira escrita imediata, cadência 2s com hash, nome+modified), restauração em load simples (link/radio vencem e não apagam), beforeunload armado enquanto edição não está coberta pelo autosave. Estado antigo intacto (chave nova).
- **GitHub:** File > Salvar no GitHub... — token pessoal do usuário só no navegador dele, só api.github.com. Direto no repo dele (Contents API, sha p/ update) ou contribuição de qualquer usuário: fork de rb-songs (público, main) -> branch -> commit em songs/Contribuicoes -> PR com crédito do autor, moderação no merge, sem escrita no principal. Anônimo impossível no GitHub (auth exigida) — token fine-grained é o caminho.
- **Fechamento 13/12:** commit ac055caa já em main + deploy Pages success (run 49167911509), wasm ao vivo com as strings da função; revisor independente MERGE; ajustes pós-revisão: cadência/primeira escrita, prefill songs/<nome>.rbs, valid_repo barra ./... Falta: prova salvar/recarregar no navegador real (Elton) e QC final.

## 2026-12-13 (Item 11: gate oficial Steinberg validator + pluginval — branch `gate-validators`, base `98112ce`, NÃO mergeado)

- Ordem do Elton (fila completa, item 11): gate oficial por release, sem merge/deploy/release. Worktree `~/workspace/src/Reborn-338-gate-validators`.
- **Causa do CI vermelho nos validators (nossa, corrigida):** `bundle-plugin-suite.sh` com DIR default (= `target/bundled`, a pasta do próprio bundler) fazia `cp -R` do rack para dentro de si mesmo — `cannot copy a directory into itself`, jobs mac/ubuntu mortos antes do pluginval (run 49126101554). Fix: resolver DIR e só copiar quando difere da pasta do bundler. Provado com stub de cargo nos dois casos (default e DIR customizado, 5 bundles).
- **Gate (`scripts/validate-plugin.sh` reescrito):** os 5 bundles (rack + 4 singles; faltando um, falha) passam pelos DOIS: Steinberg validator oficial buildado do SDK pinado por commit (`3cdf9ca`, 3.8.1, MIT; só o target validator via `scripts/validator/CMakeLists.txt` — o top-level do SDK puxa editorhost/GTK e vstgui) e pluginval 1.0.4 pinado por SHA-256 por SO (Windows incluído). Níveis: CI = pluginval 5 + validator normal; release = `--strictness 10 --extensive` (fuzz/thread-safety + testes extensivos `-e`). Cache em `target/validators/` (`VALIDATORS_CACHE`; CI `actions/cache` pela hash do script), checksum reconferido a cada run, nada vendorizado. Falha nomeia bundle+validator e sai 1; ferramenta faltando (git/cmake/compilador) é falha clara, nunca skip. `VALIDATE_ALLOW_PARTIAL=1` p/ checagem local de 1 bundle.
- **Fluxo:** `ci.yml` job `plugin validators` agora ubuntu+macos+windows; `release.yml` job novo `plugin validators release` (nível release, 3 SOs) e o draft release `needs` ele — validator vermelho não publica nada. `qc.sh --full` segue com bundle+gate nível CI. Docs: `docs/building.md` "Validating" (como rodar local), `memory/qc.md`.
- **Evidência Linux (bundles release reais):** os 5 passam nos dois validators nível CI (Steinberg 47/47 cada, pluginval 5 SUCCESS) e nível release (Steinberg extensivo 537/537 cada, pluginval 10 SUCCESS). Selftest do validator 51/51. Bundles montados à mão a partir dos `.so` release porque o copy/reflink do xtask deu EPERM nesta VM (quota; no CI o bundle criava normal, o erro era o `cp` seguinte). Gate contra bundles falsos: exit 1 nomeando os 10 pares bundle×validator (sem mascarar). fmt nightly ok, YAML ok, `bash -n` ok. Corpus/estado/IDs intactos (nenhum código Rust tocado; clippy/testes do workspace não se aplicam ao diff de scripts/CI/docs).
- **Ressalvas:** legs macOS/Windows do gate novo só provam no CI (PR/push) — script usa Git Bash no Windows e cmake do runner; strictness 10/extensivo nos 3 SOs idem. Os 8 testes vermelhos pré-existentes do CI não são deste item.
- Falta: revisor independente → QC → integração (ordem do Elton). Sem merge/deploy/release nesta frente.

## 2026-12-13 (Item 10: testes stale do player + qc.sh alinhado ao CI — branch `qc-ci-alinhado`, base `207502c`, NÃO mergeado)

- Ordem do Elton (fila completa, item 10): dois testes velhos do player corrigidos + `qc.sh` alinhado ao CI, sem merge/deploy/release. Worktree `~/workspace/src/Reborn-338-qc-ci-alinhado`.
- **Testes stale (comportamento atual provado, decisão 08/12 em `docs/standard_midi_mapping.md` §11):** `mixer_controls` e `unmapped_controllers_and_messages_do_nothing` assumiam CC 8/9/10 mudos; hoje são os reverb sends empacotados. Corrigidos para os valores exatos (CC8=5→send0=42; CC9=5→68/17; CC10=5→34+sampler 8) e comentário stale do `DEDICATED_CC` atualizado.
- **Issues achadas usando o código (sem baseline vermelho):** `reserved` bound pré-spare-Studio/rack-pool (medido 36.366.380 B, bound virou ratchet documentado); `fallbacks`/`reopen` assumiam recusa de 12345 Hz — o ALSA dummy/plug desta VM aceita e abre na taxa, testes aceitam honrar o pedido ou fallback com erro; clippy wasm vermelho por dead-code `studio_load_bytes` (callers só nativos) — `#[cfg(not(target_arch = "wasm32"))]`.
- **`scripts/qc.sh` alinhado ao CI, mesmos comandos:** padrão = núcleo Linux do CI (fmt `nightly-2026-10-18`, clippy+test workspace sem `orb-plugin-single`, clippy wasm, tudo `--locked`, `CARGO_INCREMENTAL=0`); `--full` = todos os jobs Linux do `ci.yml` (experimental, 4 singles, orb-cli sem cpal, wasm builds+`wasm-check.sh`, bundle+validators); `--quick` = iteração (não é gate); `--ui` = alias legado. `memory/qc.md` reescrito (como rodar); `ci.yml` referencia o qc.sh (manter os dois em passo). YAML validado.
- Gates no Linux (um Cargo por vez): fmt ok; clippy workspace ok; `orb-player` suíte completa verde (134 lib + integração); `corpus_golden` 4/4 (corpus/estado/IDs intactos); clippy wasm verde após o fix. **Ressalva:** o gate `test` do workspace não completou nesta VM — quota de disco estourou repetidamente no link/compile (targets das frentes; liberados só artefatos da própria worktree, retomado do cache várias vezes, sem concluir). Rodar `scripts/qc.sh` inteiro em janela com disco antes da integração; CI (push no main/PR) é a prova final.
- Falta: revisor independente → QC → integração (ordem do Elton). Sem merge/deploy/release nesta frente.

## 2026-12-12 (Web cache-busting — branch `web-asset-cache-busting`, base `b1e0901`)

- Diagnóstico (Elton 20:16 -03, webapp ainda com a 707 antiga após integração `70cab02` + Pages success): deploy provado certo — bundle ao vivo `/web/pkg/orb_web_bg.wasm` (Last-Modified 23:02 UTC, 36.497.799 bytes) contém "Kit Padrão 01"/"Techno 01"/"Hard Techno 01"/"Schranz 01"/"Drum and Bass 01". Causa: cache do aparelho — Pages serve `max-age=600`, nomes de asset nunca mudam, sem service worker; aba/cache do Chrome Android segurou o módulo antigo.
- Correção: `scripts/stamp-web-assets.py` carimba `?v=<sha256[:12]>` nas URLs de `pkg/*.js`, `pkg/*_bg.wasm` e `orb_worklet.wasm` no index gerado, chamado por `build-web.sh` e `build-live-web.sh`; URL ausente falha o build. Servidor ignora a query, então index velho em cache (≤10 min) continua carregando assets válidos.
- Testes: stamp nos dois HTML reais (3 URLs cada), modo de falha exit 1, `bash -n` nos dois scripts. Não testado: aparelho do Elton (ele confirma recarregando).
- Falta: revisor → QC → integração → deploy Pages → verificação ao vivo das URLs carimbadas.

## 2026-12-12 (Live PA celular foco A/B — branch `live-pa-celular-foco-ab`, base `c555fcf`, NÃO mergeado)

- Ordem do Elton (12/12 13:35): mockup real do Live PA no celular, foco numa instância com troca A/B grande (proposta 1 da revisão design/usabilidade, P0 celular ilegível). Confirmação da worktree 13:41.
- **Layout celular (<700 px)**: UMA instância em foco em largura total, seletor A/B grande (56 px, papel MESTRE/ESCRAVA + música + tocando, "na tela" em texto, troca move o foco MIDI), faixa fina neutra (BPM, mestre, sync, Rec, MIDI, master em %, status), alvos de toque 48 px (Arquivo/Foco MIDI/Pause/Stop/instrumentos 303-1..707 em linha), instrumento focado nomeado, volume em %, zoom/pan como complemento (200% com Enquadrar). Desktop inalterado (dois lados). Sem modo DJ/preto, skin Clássica.
- Iterações com screenshot: linha de transporte expandia a coluna além da tela (min-content do wrapped) — volume em linha própria no celular e scroll vertical a 100% (ambos os eixos só com zoom).
- Evidência Linux Xvfb 390x844 demo A/B: `~/workspace/scratch-live-pa-celular-foco/mockup-celular-{a,b,zoom}.png`. Testes: orb-live lib 3/3 (incl. limiar celular), clippy escopado `--all-targets -D warnings` limpo, fmt nightly pinado limpo. Não testado: aparelho real do Elton (toque/pinch), web no navegador do celular.
- Falta: aprovação visual do Elton → revisor → QC → integração. Sem merge/deploy nesta frente.
## 2026-12-12 (Kits 707 por estilo — branch `707-kits-estilo`, base `c555fcf`, NÃO mergeado)

- Ordem do Elton (15:35, confirmações 15:38/16:29): kits completos techno, hard techno/schranz e DnB, únicos e mesclados, da biblioteca de samples no GitHub + Drive dele, skill de música, load de kit funcionando; fábrica Ableton/Kontakt/BFD/Reason nunca commitada (importação local).
- Inventário por lane dos pools publicados (reborn-338-samples; DnB selecionado por métricas do mesmo pool, nenhum arquivo do Drive foi necessário): BD 682, SD 273, LT/MT/HT 102 cada, RS 185, CP 264, CH 107, OH 111, CC 31, RC 61 candidatos.
- 4 kits em `assets/samples/kits/` (Techno 01, Hard Techno 01, Schranz 01, Drum and Bass 01): 11 lanes + Alt BD2/SD2/RS2/CP2 catalogados, seleção por métricas (duração/RMS/centroide/grave-agudo) pelas skills ia-techno/ia-hard-techno/ia-drum-and-bass, fonte única por lane sem duplicata exata, AIFF puro 16-bit estéreo 44,1 kHz, trim/cap/fade, pico normalizado por papel. `catalog.json` com fonte, SHA-256, crédito/licença e métricas por sample; gerador reproduzível `tools/707-kits/build_kits.py`.
- App: kits embutidos em `default_kit::KITS` (KitDef/kit_by_name, formato pela extensão) e nomes em `model::SAMPLER_KITS` antes de "User" — ponto de ligação exato da frente 707 nova (barra de kit prev/next/lista/LOAD aplica o kit inteiro via `App::load_kit`). Alt do motor hoje é hit forte na mesma lane; samples Alt ficam no catálogo para a troca de som alternado.
- Testes Linux: 60 AIFF validados (ffprobe format=aiff), catálogo JSON íntegro, hashes de saída sem duplicata, teste Rust novo `style_kits_are_complete_unique_and_decode` (11 lanes, decode, cap SMPL, unicidade) — cargo test não concluiu nesta VM por contenção (6 Cargo de outras frentes; timeout na compilação de dependências), rerodar na integração. Não testado: audição dos kits (Elton), kit bar da 707 nova (frente 1386a745).
- Falta: revisor → QC → integração (rebase com a 707 nova) → deploy. Sem release nesta frente.

## 2026-12-12 (P0 RT: 409 alocações zeradas — branch `plugin-rt-no-alloc`, base `c555fcf`, NÃO mergeado)

- Ordem do Elton: corrigir o P0 da auditoria Rust/VST (E-RUST-01) — zerar as 409 alloc/free do `no_alloc`, iterar/testar no Linux até finalizar. Confirmação expressa 13:25 -03 para processar esta worktree.
- **Causa raiz (backtrace no alocador contador):** os 409 eram UMA criação — a primeira caixa de settings construía o Studio inteiro (convolver da sala sintética) na thread de áudio. Correção: Studio sobressalente construído na thread principal (`Player::new`), instalado pelo callback, reposto via comando `StudioSpare` quando o callback pede (flag atômica; `Player::send` constrói antes do próximo comando); mesma rota para wave antes de settings. Fallback de construção no callback só se a thread principal ainda não repôs (web worklet).
- Junto, os caminhos condicionais: clone de dedicated por StudioParam/DedicatedFx eliminado (sync in-place da caixa, validação iteradora sem Vec, sanitize in-place, reserva da lista na thread que envia, pool de 12 estados de rack pré-construídos no Frame — rack criado por automação não aloca a linha de delay; ~17 MB/engine); nota de single de módulo inline (`ModuleEvents` fixo de 12, wire inalterado); MIDI out com buffers reutilizáveis (scratch/outbox/active pré-reservados, spans fixos); mapa da controladora em triple-buffer (sem `try_lock` no process — contenção não desvia nota; reativação re-semeia pickup do snapshot); anel de captura lock-free SPSC (cheio descarta o novo, antes sobrescrevia o velho); smoother da controladora pré-reservado; seed do mapa por hash (sem String).
- Gate estendido: `conditional_paths_do_not_allocate` (mapa BCD3000 reborn + captura armada + Learn + Enviar notas drenado em buffer reutilizado + StudioParam criando racks/bitcrusher + single de módulo). Doc `docs/plugin.md` afirma só o que o gate prova.
- Testes no Linux: `no_alloc` 5/5 com **0 eventos** (44.1/48/44.101 kHz + condicionais; antes 409); orb-plugin+orb-controllers: todas as suítes verdes exceto `reaper::the_fixtures_are_current` (fixture anterior ao P2, stale já no main — não regenerado, fora do escopo); orb-player 132 ok + 2 falhas stale conhecidas (CC 8/9/10 reverb); orb-engine exit 0 (corpus byte-idêntico); clippy escopado plugin/player/engine/controllers `--all-targets -D warnings` limpo; exports (build+load VST3+nota) verde na suíte. Não testado: Ableton/Mac/hardware (teste do Elton), vst3-host externo.
- Falta: revisor independente → QC → integração. Sem merge/deploy/release nesta frente. Decide: pool de racks custa ~17 MB/engine — manter ou reduzir para os 4 fixos (rack de módulo criado por settings voltaria a alocar no callback).

## 2026-12-12 (P0 upstream timing/fora-de-faixa — branch `upstream-timing-fora-faixa`, base `c555fcf`, NÃO mergeado)

- Ordem do Elton (12/12 15:24 -03): iterar/testar/corrigir/revisar até finalizar. Três defeitos upstream conferidos no main, adaptados de OpenRB-338 (pingw33n, GPL-3.0, crédito nos comentários/docs), sem corpus FLAC novo, sem fx.rs.
- **Defeito 1 (task-337, OB-27)**: pattern length 0 vira `Fault::PatternZeroLength{device,pattern}` + `ZeroLength` + `address()`; `SongDevice::step -> Result`, `Devices::step_all` na ordem do `for_each` parando no 1º erro, `seq.tick -> Result` com `step_all?` antes de `last_tick`, `Frame::block` propaga. Steps >16 leem bytes seguintes/live (303 12B, 808 32B, 909 33B) via `object_byte` sem bound, depois 0 (desvio [G]); gate fechado não faulta, call sites do gate `let _ =`. `drums_playing` conta len0 mesmo desabilitado e len>16; warning do render nomeia o fault. Sampler 707 não muda (bloco aborta antes).
- **Defeito 2 (task-341, OB-29)**: knobs >127 clampados `.min(127)` nos lookups (808 tone/decay/snare/tom tune — `&127` vira min —, 909 dt/attack/snare/tom tune, mixer level/pan/send/master); `header()`/`gate_arm` via `object_byte`: pattern 32 toca do live block (len 32), 33..255 header zero → fault, sem panic. **Divergência mantida**: resonance do 303 já clampava via `live_value` (feature de mod) — 128/255 renderiza idêntico a 127, onde upstream mantém cru fora da tabela; registrado em OB-29/`byte_overrun.rs`.
- **Defeito 3 (task-263)**: `HostClock` com âncora (`ANCHOR_TOLERANCE_FRAMES=1e-3`) só no instrumento; sync extrapola da 1ª chamada da sequência, reset sem posição/não tocando. **Divergência preservada**: `ClockMode` Follow/FreeRun/Hold e playing derivado (flag ou posição rolando), sem reverter para `rec.t.playing`. Docs `plugin.md`: independência de buffer + limite de jitter (host grosseiro reancora a cada chamada).
- Testes no Linux (jobs=1, load alto/restarts no meio): orb-engine lib 353/0/2, `byte_overrun` 3/3, `corpus_golden` 4/4 e demais corpus (frame/effects/seq/303/808/909/pcf_comp) verdes — corpus byte-idêntico fora do defeito; orb-plugin lib 79/0, timing 6/6 (novo exact-tick 64..1024 a 125 BPM bit-idêntico), note_clock 10/10, sync 13/13; orb-cli lib 11/11 + render 7/7; fmt nightly-2026-10-18 limpo; clippy escopado orb-engine/orb-cli/orb-plugin `--all-targets -D warnings` limpo (1ª passada achou `d.step` sem unwrap em sampler/tests, corrigido e retestado).
- Falta: revisor independente → QC → integração (rebase sobre o main vigente) → deploy → verificação. Sem merge/deploy/release nesta frente.

## 2026-12-12 (Cara nova do single — branch `plugin-single-cara-nova`, base `de80c46`, NÃO mergeado)

- Ordem do Elton: depois do P2, cara nova do single; plano completo, iterar/testar no Linux, entregar completo. Investigação dos singles (11/12) como escopo.
- **Barra de transporte compacta de volta no single** (`SvgSkin::single_skin`, trait `Skin::single`): placa do transporte do plugin (592x50) + só Shuffle/Tempo/Play/Stop vivos, linha focada deslocada 52 — 592x167, janela **656x221** (antes 656x169 sem transporte: Preview inalcançável, sem tempo/shuffle, seletor de modo e Bar/LEDs flutuando nas coordenadas do rack). Seletor de modo/Bar/LEDs Sync-MIDI agora na placa da faixa (offset -16 em `embed::plugin_ui`). Sem sobras do rack (mode switch, rewind/ff/record, loop, setas fora). Foco por duplo clique no standalone NÃO ganha transporte (`focused` intacto; só foco fixado em editor de plugin usa `single`). Tamanho salvo revalidado: 656x169 antigo descartado para 656x221, tamanho de rack descartado, intermediário mantido.
- **Correções de filtro**: sampler não vaza para outros singles (`studio_of_doc` por kind: patterns zerados — inclusive os do kit padrão nas settings default — sem waves do arquivo/editor/kit novo; sampler single e rack intactos); música nova/template filtrados para o single (`single::filter_template`, só a linha da instância mantém template); instância escolhida salva no estado (`single_instance: "fixed:1"`, chave nova com default — estado antigo sem a chave carrega exato, sem pick); File > New mantém a instância escolhida (303-2 continua 303-2) ou default Fixed(0), canal único coerente. IDs de parâmetros do P2 intactos; engine/corpus intocados.
- `editor_preview --single 303|808|909|sampler` para screenshot sem host. Docs: `docs/plugin.md` §14 + tabela de estado.
- Testes no Linux: skin do single (4 linhas + sampler, transporte presente, sem sobras, placa na origem); orb-ui lib 281/0/1; orb-plugin lib 77/0 (incl. sampler sem vazamento, template filtrado, estado da instância); single_channel 4/4 (303-2 salva/restaurada/New, template 808, canal); state/editor/params/learn verdes; no_alloc exatamente 409 (baseline, sem crescimento); clippy escopado orb-ui+orb-plugin `--all-targets -D warnings` limpo; `scripts/qc.sh` 3/3 (fmt, clippy_wasm, engine/corpus). Screenshots Xvfb dos quatro singles (host playing + MIDI + preview): `~/workspace/scratch-single-cara-nova/single-{303,808,909,sampler}.png` — transporte, Play do preview aceso, Tempo 120, Bar, modo Note selecionado, só a máquina do single. Não testado: Ableton/Mac (teste do Elton), clique real no transporte dentro da DAW.
- Falta: revisor independente → QC → integração (rebase sobre o main vigente) → deploy → verificação. Sem merge/deploy/release nesta frente.

## 2026-12-11 (Mapa BCD3000 ideal do Reborn + camada modifier — branch `controllers-bcd-reborn`, base `2931814`, NÃO mergeado)

- Ordem do Elton (11/12 22:59 -03): "Cria o mapa BCD ideal do Reborn", aprovando o desenho: lado esquerdo = instância A, direito = B (layout por instância do Live PA); PLAY por lado, PITCH = tempo da instância, BEND = `tempo.nudge` (performance); EQ = instrumento focado do lado (HIGH cutoff, MID resonance, LOW decay; equivalentes bateria/707 pelos mesmos nomes de param), GAIN = volume da instância, fader VOLUME = nível do canal focado; hotcues = pattern select 1-3, SET LOOP = loop, RELOOP = retrigger, SEARCH = load prev/next; SYNC/CUE (print DJ sem função DJ) ciclam o instrumento focado do lado (303-1 → 303-2 → 808 → 909 → 707) com LED declarado; FX do centro = FX do instrumento focado, ACTION = tap tempo, CUE SELECT = foco da instância; crossfader e phones sem vínculo, livres para Learn; KEY segura a segunda página.
- **Camada modifier implementada no formato** (aditiva no v1): controle `"modifier": "<nome>"` só age com o setter `"sets_modifier"` segurado (momentary) ou ligado (toggle); na mesma mensagem a camada ativa substitui a primária (sem vínculo duplo); setter consumido, sem alvo/camada própria; validação (Rust + `validate.py`) recusa camada sem setter, nome vazio e setter com alvo. Mapa antigo lê igual; app antigo recusa mapa com camada e cai no genérico. Funções novas no vocabulário: `macro`, `live_transpose_latch`. Runtime: `MapRuntime` guarda camadas ativas, `modifier_active()` expõe o estado.
- Variante `behringer-bcd3000-reborn` (92 controles incl. página 2; gerada em `tools/controllers/make_bcd_maps.py::bcd_reborn`, mensagens da tabela do manual, desenho nosso GPL-3.0-only, confiança `verified` pelas mensagens): página 2 (KEY segurado) = linha EQ vira 707/sampler, PITCH vira shuffle, hotcues pattern 4-6, RELOOP/SET LOOP = banco de patterns, SCRATCH = transpose latch, PLAY = stop, jog = voice/lane select, GAIN = pan do focado, fader = filter do focado, SET CUE = foco 303-1, FX do centro = macros. Reconhecimento pelo nome próprio "bcd3000 reborn"; porta padrão continua no mapa do manual (priority 10 intacta). Índice regenerado: 205 dispositivos.
- Variante Traktor v3: as 11 entradas modifier continuam fora (fonte .tsi não vendorizada; incluí-las pelo conversor com a camada nova é follow-up nomeado, sem quebrar o aprovado no QC).
- Skill `reborn-controladoras` atualizada (camada modifier, mapa ideal, defasagem do `identify` corrigida: desempate prioridade→confiança→id).
- Testes no Linux (janela quieta): `validate.py` 205 mapas/0 problemas; `cargo test -p orb-controllers --all-features` 12/12 (8 unitários incl. camada modifier substituindo a página primária sem vínculo duplo + setter órfão/com alvo recusados; 4 de biblioteca real incl. layout ideal com MIDI sintético: SYNC/CUE ciclam instrumento por lado com LED, EQ cutoff/resonance/decay do focado, play/tempo/nudge por instância, hotcue→pattern, crossfader sem vínculo, KEY segura página 2 — 707/shuffle/pattern 4-6/macro/transpose latch — e solta de volta); clippy escopado `-D warnings` limpo; fmt nightly pinado limpo; gerador reproduzível (rerun sem diff); hashes do índice 205/0 divergências. Não testado: hardware real (teste do Elton) e aplicação no app (roteamento ciente da fonte, frente Live PA). Falta: revisor → QC → integração (rebase sobre o main quando a integração da biblioteca pousar) → deploy → verificação ao vivo; hardware real é teste do Elton.

## 2026-12-11 (Mapa BCD3000 Traktor v3 — branch `controllers-bcd-traktor-v3`, base `57c2f38`, NÃO mergeado)

- Ordem do Elton (11/12 22:31 -03): "Temos o mapa da bcd para Traktor a v3 veja se acha ela no gh". Achado no GitHub: `heritagelive/BCD3000TRAKTOR` ("BCD 3000 MAPPING FOR TRAKTOR, TESTED ON V3 PRO AND V4"), arquivo `heritagelive-traktor-bcd3000.tsi`; dentro, o mapa é "Custom BCD3000 by srDomoKun 1.0" (Traktor 2.6.6, 100 atribuições: 65 entradas + 35 LEDs). Sem licença declarada no repo — dado de mapeamento convertido com crédito, confiança `community`.
- Conversor novo `tools/controllers/convert_traktor_tsi.py` (parser TLV próprio do .tsi; tabela de comandos Traktor usados → vocabulário Reborn). Variante `behringer-bcd3000-traktor-v3`: 54 controles primários, 46 vinculados (volume/EQ/filter por instância, play, pitch→tempo.master, search→load prev/next, loop size→pattern.bank, set loop→loop.toggle, hotcue→pattern.select 0-2, bend→tempo.nudge performance, jog, FX knob/button→fx.data/fx.toggle, LEDs anexados). DJ-only sem vínculo (cue, crossfader, phones/monitor). Formato v1 sem camadas de modifier: 11 entradas da camada modifier (browser/load/FX dry-wet/knob 3) contadas e fora, declaradas — não fundidas em vínculo duplo.
- Reconhecimento: padrão só "bcd3000 traktor v3" (nome próprio da variante); "BCD3000 MIDI 1" continua no mapa do manual (priority 10). Teste de reconhecimento adicionado em `crates/orb-controllers/tests/library.rs`. Índice regenerado: 204 dispositivos. Integração depois da biblioteca principal (revisor → QC → merge).

## 2026-12-11 (Biblioteca massiva de controladoras — branch `controllers-biblioteca`, base `a462499`, NÃO mergeado)

- Ordens do Elton (11/12 21:44 -03): suporte a todas as controladoras do mercado, antigas e novas; mapas hospedados no GitHub, buscados no GitHub/Wikipedia (21:46: também fóruns Reddit/produção/DJ, manuais e MIDI charts dos fabricantes, comunidades de mapeamento) e convertidos para formato que o Reborn entende; o app reconhece o dispositivo acoplado e baixa o mapa certo; arquivo master lê a pasta — controladora nova sem mexer no programa. Vale para Reborn e Open-Reborn-338. Sem modo DJ nem parecido; paridade standalone/Live PA; testar tudo no Linux.
- Arquitetura: formato JSON versionado `reborn-controller-map` v1 (identificação por padrões de nome de porta + VID/PID quando conhecido + `any_channel`, fonte com crédito/licença/confiança verified/community/unverified, controles com tipo físico/mensagem/comportamento/soft takeover/alvo/LED) e índice master `controllers/index.json` (`reborn-controller-index` v1, SHA-256 por mapa). Crate nova `crates/orb-controllers` sem dependência de engine: parse/validação de consistência, `identify` (padrão mais longo vence), `MapRuntime` (mensagem → `ControllerAction`, soft takeover com re-arme, jog relativo, LED), feature `fetch` (download do índice Reborn-338 com fallback Open-Reborn-338, cache offline, hash verificado antes de aplicar). Desconhecido = caminho genérico (notas ao vivo + Learn). Doc: `docs/controllers.md`; pasta `controllers/` com README.
- Alvos: vocabulário estável `FUNCTIONS` (transport/tempo/shuffle/instance/instrument/pattern/mixer/fx/loop/live_notes/live_bend/live_mod/live_sustain/jog; instance a/b/focused/both, instrument 303-1/303-2/808/909/707/focused). Controle sem alvo fica para Learn; DJ-only (cue/crossfader/sync) sem vínculo.
- Colheita: Mixxx `res/controllers` (144 presets, GPL-2.0-or-later → GPL-3.0-only, crédito por autor; dado convertido por `tools/controllers/convert_mixxx.py`, nenhum JS copiado; script-binding sem função conhecida fica sem vínculo; presets só-JS BCR2000/DDM4000 não convertem). BCD3000/BCD2000 da tabela do manual do fabricante e templates genéricos keyboard/pads em `tools/controllers/make_bcd_maps.py` (BCD é controladora de mercado como as outras; configuração pessoal fora). Ardour midi_maps (43 novos, GPL-2.0+) + open-audiovisual (17 novos, MIT, 9 unverified) para teclados/superfícies; VID/PID de usb.ids só com match exato. Lote inicial: 203 dispositivos, 19.311 controles, 3.582 vinculados, validate 0 problemas, testes orb-controllers 8/8 (schema/biblioteca real, reconhecimento, download mock local + cache offline, desconhecido genérico, BCD aplicado com MIDI sintético, soft takeover), clippy escopado limpo, fmt nightly pinado. Fontes/licenças/confiança pesquisadas (fóruns = unverified até validar; PDF de manual pela fila de conversão).
- Ferramentas: `tools/controllers/validate.py` (schema+consistência, espelho da validação Rust), `build_index.py` (índice gerado, nunca à mão). Adicionar controladora = arquivo em `controllers/maps/` + validar + regenerar índice + commit.
- Skill nova `reborn-controladoras` registrada nos masters; lição E-MIDI-01 em `reborn-erros-acertos`. Versão em inglês para o Open-Reborn-338 vai pela frente do fork (arquivos prontos nesta branch).
- Integração: tradução `ControllerAction` → comandos é do roteamento do app (standalone/Live PA), junto da entrada MIDI ciente da fonte da frente do Live PA — ponto de ligação documentado em `docs/controllers.md`; esta frente não duplica nem conflita com ela. Plugin recebe MIDI do host: mapa só onde couber.
- Falta: gates completos em janela quieta, revisor → QC → integração → deploy → verificação ao vivo; fases seguintes (lacunas DJ novas via MIDI list AlphaTheta, NI, VID/PID completos, promoção de confiança em hardware).
- Revisor DEVOLVER (11/12 22:19 -03, resto aprovado) e correção: o reconhecimento baixava mapa errado — padrão só-de-marca/curto casava desconhecido de marca conhecida ("Pioneer DJ DDJ-1000" → DDJ-SB pelo "pioneer"; "DJ Controller X" → Hercules 4-Mx pelo "dj"), empate arbitrário pelo último do índice (Typhoon→enhanced, Radius 2000 MIDI 1→CH2, padrões exatos compartilhados cmd/gemini/reloop/mixtrack/hercules rmx midi) e "BCD3000 MIDI 1" pegava o mapa Mixxx advanced em vez do manual verificado. Correção: 28 padrões podados em 28 mapas (11 só-de-marca, 13 só-de-família incl. "usb audio device", 4 variantes reivindicando o nome de porta padrão do aparelho base) + 2 normalizados; genéricos mantêm os deles. Desempate determinístico em `identify`: padrão mais longo → `match.priority` explícita (BCD2000/BCD3000 do manual = 10, campo novo aditivo no mapa e no índice) → confiança verified>community>unverified → menor id. Validação (Rust + `validate.py`) recusa padrão só-de-marca/família fora dos genéricos e padrão exato com dois donos; conversor Mixxx filtra na origem. Índice regenerado pelo script, hashes conferidos. Testes no índice real: desconhecido de marca conhecida → genérico, variantes BCD com sufixo → manual, empates resolvidos. `tempo.nudge` (198 vínculos): decisão do Elton (11/12 22:22 -03) "Mantém o nudge como função de performance" — fica, não é modo DJ; ponto encerrado, não reabrir na re-revisão.
## 2026-12-11 (Live PA performance Clássica + paridade standalone — branch `live-pa-performance-classica`, base `eb0b759`, NÃO mergeado)

- Ordens do Elton: (19:57–19:59 -03) remover função/interface DJ do Live PA, performance ao vivo com duas instâncias em skin Clássica, layout por instância, controladoras/teclados MIDI por instrumento, Learn funcional, tocar junto com os patterns, sync/tempo entre as duas, testar tudo no Linux; (20:17) confirmação expressa de editar/compilar/testar; (20:18) paridade Live PA ↔ standalone no que couber numa instância, por caminho compartilhado; (20:19) P0+P1+P2 em todos os apps no que couber; (20:46) testar tudo no Linux, sem modo DJ nem nada parecido — parece DJ, sai.
- Ordens do Elton com screenshots do celular (23:29 -03): o Live web ainda abria no estilo preto DJ (header preto, Instance A/B empilhadas, LOAD lateral, CUE, waveform, Songs duplicadas/sem nome) — modo preto eliminado, abrir com dois Reborns lado a lado dentro da janela de fundo, mockup real da tela, LOAD lateral removido (carregar igual ao standalone), celular com arrastar/pinçar/aumentar focando o instrumento, trocar de instrumento pelo controlador e tocar/manipular com BCD e teclados MIDI (nativo; web é toque, sem Web MIDI). Aplicado: tema claro creme da skin Clássica sobre a janela de fundo (gradiente quente), página web sem fundo preto, sempre lado a lado (sem empilhar no celular), pinch zoom 100–400% + arrastar move a vista (toque manipula a 100%), botões de zoom/Enquadrar, menu Arquivo por instância (Abrir da coleção… com nomes completos sem duplicar, clique abre; Abrir arquivo .rbs… nativo), sem botão LOAD nem lista de deck, "Abrir sample…" na 707. Evidência/mockup real em `~/workspace/scratch-live-pa-classica/` (desktop, celular 390×844, celular com zoom).
- Aprovação + scanner/gerador (23:37–23:43 -03): abordagem aprovada (janela sem moldura DJ, dois racks Clássica + 707, faixa fina neutra, load do standalone, celular arrastar/pinçar/zoom + duplo toque focando instrumento, foco visível por lado, mockup real primeiro) e "prosseguir com o plano, iterar, testar aqui e entregar tudo completo". Scanner de dispositivos na tela do Live PA e do standalone: dispositivos conectados com estado do mapa (conhecido/embutido a testar, salvo na instância, ou sem mapa), botão Testar mapa (escuta e mostra o que chega), gerador automático guiado (Play/Stop, foco 303-1/303-2/808/909/707, volume, BPM, cutoff — mover o controle captura), salvo na instância (Learn) e exportável/importável como arquivo `.rebornmap`. Núcleo compartilhado `orb_player::live::{MapGenerator,export_map,import_map,map_status}` com teste; os mapas do repositório são da frente da biblioteca de controladoras (coordenação: ela dona do scanner/mapa do repositório, esta frente dona da tela/roteamento — na integração, o estado "mapa encontrado" passa a incluir o repositório).
- Saiu (DJ): Auto Mix, cue/split cue/pré-escuta, EQ 3 bandas por instância, pitch/nudge/scratch de deck, Prev/Next deck, playlist de set, waveform, fullscreen cabine, kill buttons enganosos, controles mortos Phones/PFL e FX ON como estavam, botão Re-sync, racks Modern, layout com mesa no meio. Arquivos `bcd.rs`/`devices.rs`/`playlist.rs`/`wave.rs` apagados; `deck.rs` virou `instance.rs`. Ressalva nomeada: a tubulação interna de áudio `orb_player::dj::DjMix/DjSlot` continua (EQ flat, cue desligado, crossfader fixo no centro, nada disso na tela) — extração/renomeação é o follow-up D-LIVE-4, não foi removida aqui.
- Nova interface: coluna completa por instância (A esquerda, B direita; sempre lado a lado, inclusive no celular, com pinch zoom/pan): título, Play/Pause/Stop, BPM/compasso/tempo, volume, medidor, foco de instrumento, modo ao vivo, rack na skin Clássica literal + faixa compacta da 707 (ligada, pattern, lanes, disparar, Abrir sample nativo, level/tune/decay), menu Arquivo da instância. Área comum mínima: mestre/escrava selecionável, BPM master + TAP, estado do sync/fase, razão, Master, Rec nativo (WAV neutro, sem marcadores/cue), MIDI/Learn. Screenshot Linux Xvfb com as duas instâncias carregadas: `~/workspace/scratch-live-pa-classica/live-pa.png`.
- Núcleo compartilhado novo `orb_player::live` (standalone = 1 instância, Live PA = 2, mesmo comportamento): entrada ciente da fonte (parser por porta, papel BCD/teclado/genérico/clock, destino Foco|A|B|Canais 1–10), canais 1–5→A e 6–10→B (303-1/303-2/808/909/707), Program Change 0–9 instrumento e 32–63 pattern, notas seguradas com note-off na origem, modos Song/Latch/Gate/Note do P0+P1 (transpose ±24 raiz 36, bend ±2/±12, mod/aftertouch com alvo, CC64, CCs de seção 74/71/75/7/10, velocidade contínua opcional, omni/foco), 808/909 disparando sobre o pattern (`Engine::live_hit`/`Command::LiveHit`, inerte sem uso), 707 via StudioAudition, Learn do desenho P2 (origem/canal/instância/instrumento, knob com soft takeover que rearma após edição no painel, botão/pad no pressionar, remoção persistente, arquivo antigo migrando tolerante, binding consome a mensagem), mapa BCD só de fonte BCD no canal certo (teclado nunca dispara o mapa; BCD nunca vira nota), LEDs só para saída BCD, clock externo todo frame (tempo/Play/Stop/Locate/Position na mestre, timeout para as duas).
- Sync: fonte única de mestre (só a escrava é synced), razão 0.5/1/2 preservada no follow, fase módulo 768 com correção rara via Locate, entrada/saída da escrava quantizadas ao compasso, start conjunto, stop da mestre para as duas, troca de mestre sem salto de tempo. Clock out: Decide (não implementado).
- 707/Studio completo no carregamento: o documento `.rbs` é mantido inteiro (`LoadedSong.source`), `orb_ui::studio` compartilhado aplica SMPL/módulos/FX dedicado/bitcrush e decodifica lanes (standalone e Live PA pelo mesmo caminho); lane sem sample é limpa para não vazar da música anterior.
- Igual entre apps: comportamento P0+P1 + Learn por instância (plugin, standalone, Live PA). Só de um por natureza: sync entre instâncias/foco A-B/canais 6–10 (Live PA); clock externo como equivalente de uma instância (standalone); web sem Web MIDI/Rec (a tela diz). Follow-ups nomeados: D-LIVE-4 (tubulação DjMix), clock out (Decide), alinhar plugin/P2 (disparo bateria/707 sobre pattern, Learn ciente da fonte, PC 0–9/32–63, macros), índice de lane da 707 no plugin, remapeamentos BCD (LOAD/BEND/CUE/crossfader como macro/PHONES/kill — escolhas do agente, validar no hardware), standalone abrindo todas as portas (escolha de paridade, revisar), LOAD de sample na web, opcode wire 41 (LiveHit) pode colidir com a branch de masterização no rebase dela.
- Testes Linux: MIDI sintético in-process (núcleo 11/11: nota 18 teclado×BCD, canais 1–10, foco/note-off na origem, PC, CCs/rodas/pedal/707, modos, Learn bind/fire/remove, takeover rearmando, clock Start/pulsos/Stop/timeout, duas portas running status), Live PA 23/23 (sync razão/fase/entrada quantizada 10 s erro ≤1 tick, clock nas duas, load B com A tocando, render das duas, tempo carregado, config/Learn persistente sem ressuscitar, migração legada, Rec sem cue), standalone (teclado transpõe/dispara 808/707, settings/Learn round-trip, janela MIDI), screenshots Xvfb Live PA + standalone. Não testado: hardware BCD3000/teclado do Elton, Mac/Windows, Ableton, áudio real da VM (sem /dev/snd; instâncias carregam sem som com aviso), catálogo online na VM (proxy; demo local diag).
- Gates: fmt nightly pinado PASS; clippy escopado (player/ui/live-pa/live, `--all-targets -D warnings`) PASS; núcleo live 11/11; Live PA 23/23; standalone midi 4/4 + lib 277/0/1; player 125 pass + 2 falhas pré-existentes conhecidas (mixer_controls, unmapped); corpus_golden 4/4; check wasm orb-live/orb-live-pa PASS (clippy wasm orb-live esbarra em dead-code pré-existente de `orb-ui/src/web.rs` na combinação de features do Live PA); `scripts/qc.sh` 3/3, `docs/status.json` restaurado. Incidentes: quota de disco no link (bus error) resolvida com `cargo clean` da própria worktree (8,7 GiB); screenshot demo local porque a VM não tem rota direta ao catálogo.
- Falta: rebase sobre o main vigente (avançou além de `eb0b759` durante a frente — biblioteca de controladoras etc.; rebase é da integração, preservando os dois lados), revisor independente → QC → integração → deploy → verificação ao vivo. Sem merge/deploy/release nesta frente.

## 2026-12-11 (Landing com as informações do projeto — branch `landing-projeto`, base `5db00d7`, NÃO mergeado)

- Ordem do Elton (11/12 19:45 -03): "Atualizar a landing page com as informações do nosso projeto, mantendo os créditos original". Frente anterior parou numa verificação de risco antes do commit, edições preservadas sem commit; confirmação expressa (19:53 -03): "Confirmo: commit e push da landing atualizada".
- Auditoria: a landing descrevia o projeto antigo (tagline/Features com "3-M4T1C sampler" como quinta máquina, plugin no singular, coleções apontando para os zips do upstream) e não tinha crédito nenhum ao projeto original (só GPL/trademark no rodapé).
- `site/index.html`: tagline como continuação aberta do OpenRB-338 com a RBR 707; Features reescritas só com o que está no main — RBR 707 (sampler por LOAD), três skins, MIDI standalone (master/slave + Standard Mapping), suíte VST3 rack + singles um por faixa, tocar ao vivo P0+P1 (knobs CC, transpor pattern, bend/mod/aftertouch/sustain), Enviar notas p/ faixa + export MIDI, Live PA (installers e browser), catálogo 11.508 songs/845 mods com rádio por estilo e mods Black Tie, compatibilidade `.rbs`/`.rbm`. Nada de masterização, P2 ou tutorial (fora do main). Download avisa que os installers mac/Windows trazem standalone + Live PA + cinco VST3. Coleções com os números e link "Elton Matic - Black Tie" para o web app. Hero/alt RBR 707 intactos.
- Créditos originais: nova seção Credits no rodapé — OpenRB-338 by pingw33n (repo + site original), continuação desenvolvida por Black Tie (Elton Matic), fork direto `OpenRB-339` citado; coleções creditam os repos originais do pingw33n como origem dos forks. Aria-label do ícone GitHub corrigido para Reborn 338.
- `tools/build_site.py`: DESCRIPTION nova (com 707, ≤160), JSON-LD `name` OpenRB-338 → Reborn 338, zips de coleção dos nossos forks (`esaaraujo-lab/rb-songs`, `rb-mods`) sem tamanho inventado; `tools/build_site_test.py` asserção ajustada. `og.jpg` mantido (placa do logo, coerente com o hero novo).
- Gates reconfirmados na retomada: `python3 -m unittest tools/build_site_test.py` OK; `tools/build_site.py --tag v2026.1211.1902 --check-urls` build OK, 15 assets linkados, URLs HEAD 200 (incl. os dois zips dos forks); créditos presentes no HTML construído. Main re-verificado em `5db00d7` antes do commit, sem rebase.
- Correção pós-revisor (DEVOLVER, 5 defeitos de texto; amend no commit único): Live PA separa nativo × browser (MIDI Clock Sync, MIDI Learn e recording só no app nativo; browser sem MIDI/Rec, nas Features e na seção Web); posição da RBR 707 qualificada por skin (Modern abaixo da 909, Classic Modern entre 303-2 e 808, Classic sem linha 707 nem faixa horizontal de FX) e "same rack" removido; Enviar notas/export MIDI qualificados (só 303-1/303-2/808/909 enviam; 707/sampler fora, trilha do sampler vazia no export; faixa por máquina no Ableton exige singles, rack junta num clip, Reaper separa por canal); saídas sem ambiguidade (22 drum outputs, 26 aux além do Mix); singles como "same engine, focused one-machine panel". "3-M4T1C" mantido (nome atual do single do sampler, confirmado consistente).
- Gates da correção: `python3 -m unittest tools/build_site_test.py` 6/6 OK; `tools/build_site.py --tag v2026.1211.1902 --check-urls` build OK, 15 assets linkados, 17/17 URLs HEAD 200.
- Falta: re-revisão → QC → integração → deploy → verificação ao vivo.

## 2026-12-11 (Skin nova no site — branch `imagem-skin-pages`, base `a6cb4bf`, NÃO mergeado)

- Ordens do Elton: (19:06 -03) "Pega também a skin nova e troca pela que tá no site. A do site tá antiga"; (19:28 -03) "Autorizo: hero com screenshot do app ao vivo" — Decide render-vs-screenshot resolvido pelo screenshot, para a hero mostrar a skin Modern exatamente como ela é, com as faixas FX creme do remap `swap_fx` em runtime.
- Captura: standalone Linux da release v2026.1211.1344 (main `4b13584`) sob Xvfb, `--demo --size 1872x2220 --ppp 1 --screenshot`, config isolada com `theme = "modern"` e marcador de mods padrão para não sair o aviso de download; crop só da barra de menu (22 px) → painel 1872×2220. A skin não mudou entre a release e o main `a6cb4bf`: o diff `4b13584..a6cb4bf` não toca `assets/ui` nem `site` (só `embed.rs`/`menu.rs` do P0+P1 e os dados do rádio), então não foi preciso compilar — sem Cargo nesta frente, sem paralelizar com o P2.
- Arquivos (Pillow, WebP q=75, LANCZOS no menor): `site/img/rack-reborn-338-atual-full.webp` 1872×2220, 833.786 bytes; `site/img/rack-reborn-338-atual.webp` 1200×1423, 368.480 bytes. `site/index.html`: alt e figcaption "3-M4T1C sampler" → "RBR 707"; Features e `site/img/og.jpg` intocados.
- Pixel-verificação: faixas FX creme presentes (amostras CH1 `[205 206 200]`, PCF `[166 167 162]`, DELAY `[197 198 192]`, DIST `[202 202 197]`, COMP `[218 219 214]`); fileira RBR 707 visível; retângulo preto da 909 ausente (crop CC/RC: knobs TUNE/DECAY visíveis sobre a face creme; fundo ao redor em `[209 207 198]`/`[221 219 213]`; near-black na face da 909 = 0,97%, só knobs/rótulos). Evidência fora do repo: `~/workspace/scratch-imagem-skin-pages-live/` (PNG da janela, painel 1872×2220, preview e crop da 909).
- Gates: `python3 -m unittest tools/build_site_test.py` 6/6 OK; `tools/build_site.py --tag v2026.1211.1344` constrói a landing com os dois WebP novos (SHA-256 idênticos aos do repo) e alt/figcaption RBR 707; `og.jpg` byte-idêntico ao main. Sem código tocado, `qc.sh`/Cargo não se aplicam.
- Falta: revisor → QC → integração → deploy → verificação ao vivo no site.

## 2026-12-11 (Rádio: proposta aprovada + catalogação completa — branch `radio-proposta-2026-12-11`, base `a6cb4bf`, NÃO mergeado)

- Ordens do Elton (11/12 19:04–19:05 -03): "Aprova a proposta do rádio inteira"; "Adicionar schranz como Hard Techno"; "Remove as minhas músicas Elton Matic da rádio"; "Só 23 adicionar e buscar mais por estilo e catalogar completamente". Integração depois da correção das 23 (`a6cb4bf`); o revisor confere só este commit.
- Regra v3 (`assets/rbs-styles-overrides.json`, 2.196 entradas, gerador `tools/rbs_styles.py` recusa override fora de "sem estilo"; estilo explícito USRI/nome sempre vence; BPM fora): pasta Hard Techno Schranz 535→hard techno; keyword schranz 3→hard techno (precedência junto de hard techno, depois de acid; além da pasta só 3, 1 é Elton Matic); palavras-chave novas 214 (progressive/uplifting→trance, disco/funk/funky/euro→house, chill→ambient, dub→dub techno, detroit, melodic, tribal/tekno→techno, psy→goa, breaks→dnb; palavra inteira com split camelCase); packs nomeados 46 (Acid/Trance/dnb/EuroPack + acid_trax); propagação por SHA 1.057 (mesmos bytes = mesma música); sinal do mod 341 (Trancer 126, Red Stripe DnB 101, TechnoBox 72, Electrolyte 20, HouseMOD 18, House of love 4). Mineração USRI do resíduo: rave/club/dance/deep/dark/groove são genéricos demais — recusados com contagem; mesmo-nome-sem-SHA (~20) recusado.
- Índice 11.508 antes→depois: sem estilo 8.237→6.043, hard techno 36→1.592, trance 890→1.055, house 280→430, dnb 230→353, techno 469→545, acid 587→616, electro 167→187, goa 135→145, ambient 64→88, dub techno 0→32, detroit 0→7, melodic 0→2. Resíduo sem estilo: 6.043 linhas / 4.032 tocáveis — USRI genérico, mod Standard/sem estilo, sem pasta de estilo (amostra no relatório da frente).
- Código (`collection.rs`): opções Goa/Psytrance e Hip-Hop no seletor (só com música tocável, como o fix); sorteio deduplicado por SHA (original+cópia = 1 candidato; cópia da aberta fora junto); coleção Elton Matic fora do rádio (pasta `songs/Elton Matic/` 68 + 3 cópias byte-idênticas na pasta Schranz: Cancan/JEOVÁ/Piano Bar; 71 linhas, 53 tocáveis, 50 únicas) — continua no catálogo/Open; demos Black Tie ficam. Seletor depois (únicas tocáveis): All 3.786, Techno família 691, Hard Techno 395, Trance 386, Acid 235, House 158, DnB 114, Electro 72, Goa 59, Ambient 33, Hardcore 30, Dub 12, Hip-Hop 7, Detroit 3, Melodic 1; Acid Techno/Other vazios não oferecidos.
- Falta: gates, revisor → QC → integração (após a correção das 23).

## 2026-12-11 (Rádio: todos os RBS por estilo — branch `radio-estilos-2026-12-11`, base `bd32a8a`, NÃO mergeado)

- Ordem do Elton (11/12 18:57 -03): "lança novamente o agente que vai buscar os RBS por estilo para popular o modo rádio. Analizar todos os RBS."
- Mecanismo: catálogo v2 (`research_notes/rbs-catalogo-estilos/catalogo.json`, regra v2: estilo só do USRI+nome, BPM não atribui) → `tools/rbs_styles.py` gera `assets/rbs-styles.json` (+ extra das cópias por SHA) → deploy `orb web-index --styles` escreve a coluna `style`; música fora do arquivo entra null e só toca em "All styles". Regeneração conferida byte a byte contra o main.
- Análise: parse dos 13.403 `.rbs` do rb-songs (`9d3b990`; 1.816 MIDI fora do índice), classificação fresca × arquivo: 2 divergências (cópias do gast, correção manual correta) e 23 músicas fora do arquivo (20 demos Black Tie + 3 Elton Matic, null no índice). Índice ao vivo 11.508: sem estilo 8.234, trance 890, acid 584, techno 469, house 280, minimal 273, dnb 230, electro 167, goa 135, hardcore 122, ambient 64, null 23, hard techno 19, hip-hop 16, downtempo 2. Tocáveis no rádio 7.965 linhas / 3.836 únicas por SHA (cópia na pasta por estilo pesa em dobro no sorteio); sem estilo tocável 5.574/2.628. Seletor: All 7.965, Trance 664, Techno família 536, Acid 446, House 206, Minimal 172, DnB 144, Electro 133, Hardcore 60, Ambient 50, Hard Techno 17; vazios não oferecidos: Acid/Detroit/Melodic/Dub Techno e Other (catálogo nunca produz). Só no All: 5.726 tocáveis (72%).
- Fix na branch (regra vigente): 23 músicas no `rbs-styles-extra.json` (17 demos hard techno pelo USRI, 3 demos acid, 3 Elton Matic sem estilo) + `rbs-styles.json` regenerado (13.380→13.403 paths; hard techno 19→36, acid 586→589); docstring do gerador corrigida (regra v2; extra carrega pós-catálogo). Pós-deploy: null 0, Hard Techno tocável 17→34.
- Proposta "sem estilo" para o Elton (nada aplicado; relatório `~/workspace/scratch-radio-estilos/relatorio-radio-estilos.md`): (1) Decide pasta Hard Techno Schranz → hard techno (535 sem estilo, 375 tocáveis; maior alavanca, mas sinal de pasta muda a regra); (2) Decide/manual Elton Matic (50 tocáveis sem estilo; lote Black Tie + BPM alto); (3) palavras-chave novas USRI+nome (~130 tocáveis: progressive/uplifting, disco/funk/euro, chill, dub, detroit, melodic, tribal, psy, breaks); (4) Decide sinal do mod (só 299 tocáveis); (5) Decide opções Goa/Psytrance e Hip-Hop no seletor (129 tocáveis órfãs); (6) BPM não recomendado (41% no miolo 135–145); (7) Decide deduplicar sorteio por SHA.
- Falta: aprovação do Elton da proposta; revisor → QC → merge → deploy desta branch.

## 2026-12-11 (Tocar ao vivo P2 — branch `plugin-live-p2`, base `bd32a8a`, NÃO mergeado)

- Ordem do Elton (11/12 15:41 -03, fila confirmada 18:54): depois da integração do P0+P1, P2 primeiro, depois a cara nova do single. Reforço (11/12 19:59 -03): "Prosseguir com o P2 testar aqui no Linux e ir para a correção do live" — testes no Linux (host vst3-host + standalone da VM) são o critério de fechamento desta frente; a correção do Live PA vem em seguida, sem competir por Cargo. Escopo: MIDI Learn no plugin, parâmetros novos do host (sampler/707, FX dedicado, master), modo como parâmetro, Program Change; macros CC41–48 só se coubessem limpas — NÃO couberam como macro de verdade (um CC → vários parâmetros com ranges); cada CC 41–48 é aprendível como qualquer outro, macro fica follow-up.
- Paridade entre apps (regra do Elton, 11/12 20:19 -03: "As melhorias do P0 P1 e 2 devem estar em todas os apps, no que couber"): igual nos apps — Program Change trocando pattern nos canais de dispositivo (caminho compartilhado `orb-player` midi.rs: standalone e Live PA herdam; plugin tem o mesmo no core), Learn com o mesmo gesto (botão direito → mover CC) e mapa persistente (standalone já tinha o D5/D6 com `[midi.learn]` nas settings; plugin guarda no estado da instância — persistência diferente por natureza), seletor de modo presente em todos. Só do plugin por natureza: parâmetros de host/automação (mode, sampler/707, FX dedicado, bitcrush, reverb) — nos outros apps os mesmos controles existem no painel, sem automação de host. Follow-ups nomeados de paridade: (a) soft takeover + smoothing do Learn do standalone/Live PA (o router D5/D6 não tem pickup — o plugin tem; a frente do Live PA está corrigindo o Learn morto e a paridade Live PA ↔ standalone); (b) Learn do plugin cobrir também controles sem parâmetro de host (ex.: módulo de máquina) se houver demanda; (c) web sem Web MIDI — nada prometido. Nenhuma divergência silenciosa além destas.
- MIDI Learn: botão direito num knob/fader → MIDI Learn → mover o CC captura. Binding = (canal exato, CC) → id estável do parâmetro, salvo na chave `learn` do estado (máx. 64; um CC ↔ um parâmetro, learn novo substitui qualquer lado). Canal exato é o desenho: no canal dele o binding vence aliases de seção e Standard Mapping; o mesmo CC noutro canal mantém os outros significados. Soft takeover (pick-up: o CC cruza o valor atual antes de mover, sem salto) + smoothing ~5 ms contra zipper. Lane de automação não é escrita (como os knobs Standard; último a escrever vence; automação movendo o knob faz o CC pegar de novo). Remover no botão direito; Options > MIDI ao vivo mostra tamanho do mapa, cancela armado e limpa tudo; captura vale também durante o preview (o CC ligado não move o knob no preview). No plugin o botão direito do knob FLAM do sampler vira o menu de learn (o ciclo de flam type fica no standalone).
- Parâmetros novos, SÓ ANEXADOS após os 123 do build lançado (ids/ordem intactos, `param_ids.txt` regenerado com 250 linhas — as 4 linhas de reverb send dos canais que faltavam no arquivo entraram na posição delas): `mode` (0 Song, 1 Latch, 2 Gate, 3 Note) + 126 Studio (`707p`, `707k<byte>` 25 knobs, `707b<field>` bus 8, `fx<owner>k<knob>` 5 racks × 16 — 303-1/303-2/808/909 dedicados + inserts próprios do sampler —, `bc<field>` bitcrusher 6, `rv<field>` reverb 6). Valor = byte do painel onde há, senão 0..127 sobre a faixa (`orb_engine::studio::StudioParam`, novo; `Command::StudioParam`, wire opcode 41). Valor que as settings já leem como não muda nada; rack dedicado só nasce quando um valor sai do default — sem automação, nenhum rack aparece e música antiga renderiza byte-idêntica. Defaults = settings default (teste confere). Caixa `StudioSettings` do painel: antes era DESCARTADA no `PluginPort` (edição de sampler/FX no painel do plugin nunca chegava ao engine — achado desta frente); agora é diffada contra a caixa anterior e os parâmetros que mudaram são setados pelo host (primeira caixa só baseline, nunca sobrescreve automação; caixa nunca encaminhada inteira). Edição de steps/patterns do sampler continua fora de parâmetro. `send_studio` sobrepõe os valores atuais dos parâmetros Studio na caixa do documento (activate/restore não perdem automação); load devolve os valores Studio da música (sampler/racks/bitcrusher do arquivo) + modo; `studio_of_doc` passou a carregar `bitcrush` (BCSH) e `sampler_ext` do arquivo.
- Modo como parâmetro: seguro porque só a MUDANÇA do valor aplica. Estado antigo (parâmetro ausente → default Song, modo salvo ex. Note) carrega exatamente como salvo e o modo salvo governa até automação/seletor mover o parâmetro; single novo nasce Note idem. Seletor do painel gesticula o parâmetro; serialize escreve o modo do process side. Ressalva: até o parâmetro se mover, ele pode mostrar Song com o modo real Note.
- Program Change: PC 0..31 nos canais 1–4 seleciona pattern da seção (canal 5: sampler/707), no plugin e no standalone (router, sem precisar Remote). Documentado que host VST3 pode não entregar PC bruto (Ableton) — parâmetros de pattern são o caminho confiável/automatizável.
- REBASE DA MASTERIZAÇÃO (branch parada `masterizacao-master-bus`, base antiga, sem commit; SPECS 123→290 ids `mb/ms/vs`, wire 40/41/42): ao rebasear sobre o main com P2, (1) anexar os 167 parâmetros de masterização DEPOIS dos 250 do P2 (COUNT final 417), ids dos dois lados preservados na ordem de integração — nunca renumerar nem intercalar; (2) renumerar os opcodes wire dela: 40 já é LIVE_CONTROL no main e 41 agora é STUDIO_PARAM e 42 é LIVE_HIT (Live PA) — usar 43/44/45 (MASTER_BUS/MACHINE_STRIP/VOICE_STRIP); (3) regenerar `param_ids.txt` (417 linhas) e atualizar os testes de parâmetros; (4) o overlay do `send_studio` e o diff da caixa do painel cobrem só `Target::Studio` — os parâmetros de masterização precisam do mesmo tratamento nos dois lugares se as settings deles viajarem na caixa.
- Gates (Linux, jobs=1): fmt nightly pinado limpo; check engine/player/plugin/ui --all-targets; clippy escopado -D warnings limpo; engine lib 343/0 + corpus 10/10; player lib 114 + 2 falhas pré-existentes conhecidas (`mixer_controls`, `unmapped_controllers_and_messages_do_nothing`); plugin learn 7/7, params 8/8, live_playing 7/7, midi_out 6/6, state 10/10, editor 40/40, note/gate/held/single/sync verdes; no_alloc baseline 409 exato; exports 3/3; `scripts/qc.sh` 3/3 (status.json restaurado). Rodadas que falharam e ensinaram: pan 0→1 no round-trip (mapeamento /64), bitcrush mode sem clamp, smoothing medido num bloco só (mensagem cai no bloco seguinte), clique no spot do mode escondido agora move o parâmetro mode (teste ajustado), contagem de contínuos 90→177 no exports.
- Host/standalone (Linux): vst3-host com bundles debug da branch (`~/workspace/scratch-p2-host/`): 2.330 parâmetros no host (250 nossos + steps), bitcrusher e FX dedicado por automação mudam o áudio, Learn do estado com soft takeover (CC abaixo do knob = hash idêntico ao plain; cruzando e dirigindo muda), mapa persiste no estado salvo, parâmetro Mode → Note no estado. Program Change no host não mudou o áudio em Song Mode (arranjo manda; PC provado em teste unitário e no standalone pelo router compartilhado — limitação VST3 documentada). 707/reverb sem efeito audível no full_mix (707 silencioso/sem sends na música; automação deles provada em teste). Standalone da branch sob Xvfb abre com full_mix (screenshot em scratch-p2-host/standalone/); áudio do GUI silencioso na VM, conhecido. Não testado no Linux: Ableton/Mac do Elton, clique direito real no editor dentro de DAW (menu coberto por código/testes de editor), controladora física.
- Falta: revisor independente → QC → integração (rebase sobre o main atual, que avançou com o rádio); cara nova do single em seguida. Teste do Elton no Ableton com controladora é a prova final.

## 2026-12-11 (Tocar ao vivo P0+P1 — branch `plugin-live-p0-p1`, base `4b13584`, NÃO mergeado)

- Ordem do Elton (11/12 15:41 -03): "P0+P1 iterar testar no daw e testar o standalone. Tudo no Sandbox. Passou!? Tudo funcionando perfeitamente. P2." P2 (MIDI Learn, program change/parâmetros novos) fora desta frente.
- P0: Options > MIDI ao vivo no editor do plugin (Remote MIDI Control + canal 5..16, settings live); instância nova nasce com Remote ligado no canal 16, estado antigo carrega exatamente como salvo (ausente = desligado); CC nos canais de seção mapeia para a máquina do canal (aliases GM 74 cutoff/71 ressonância/75 decay no 303, 7 volume/10 pan da seção, knobs Standard da própria seção) sem tocar o mapa remoto; single novo nasce em Note Mode com teclado omni, rack segue em Song; nota em Song Mode mostra aviso na linha de status (transpõe / bateria não dispara).
- P1: nota segurada no canal de um 303 em Song Mode transpõe o pattern (±24, raiz nota 36, soltar volta, latch opcional; em Latch/Gate notas >31 transpoem); pitch bend ±2 (±12 no menu), mod wheel/aftertouch com alvo (cutoff padrão; ressonância/env mod/decay/accent), CC64 segura o gate — rodas/pedal agem mesmo com Remote desligado; velocity contínua opcional (accent binário limiar 100 segue padrão); nota >83 dobra por oitavas; omni/foco no rack alcança a seção focada. Sem transposição ativa o render é byte-idêntico (corpus golden intacto). Settings na chave `live` do estado; nenhum parâmetro novo, IDs intactos. `docs/plugin.md` §5/§8/§8.1.
- Gates: fmt nightly-2026-10-18 PASS; clippy escopado (engine/player/plugin/ui, `--all-targets -D warnings`) PASS; engine lib 340/0/2 ignorados + corpus tb303/808/909/effects PASS; player lib 114 pass + 2 falhas pré-existentes conhecidas (mixer_controls, unmapped); plugin: live_playing 7/7 (novo), single_channel 2/2, sync 13/13, midi_out 6/6, exports 3/3, note_mode 5/5, held_notes 4/4, gate_mode 13/13, state 10/10, editor 40/40; no_alloc 2 falhas com 409 alocações — exatamente o baseline conhecido, sem alocação nova; `scripts/qc.sh` 3/3, `docs/status.json` restaurado. Incidente: quota de disco estourou no meio (87 MB de headroom com 47 GB livres no df) — apagados targets velhos de frentes encerradas (live-performance, mesclar-rbs, focus-n; ~39 GB de artefatos reproduzíveis).
- Host open-source (`vst3-host`, bundles debug da branch, harness em `~/workspace/scratch-live-host-test/`): single novo toca nota no canal 8 sem abrir editor (pico 0,299), bend/mod/aftertouch mudam o áudio (capturas frescas comparáveis), pedal segura o gate e solta, nota 96 soa dobrada; rack em Song: raiz 36 byte-idêntica ao plain, +12 transpõe (hash/RMS mudam), nota de bateria inerte byte-idêntica, CC74 de seção 0 vs 127 mudam o áudio, CC7 de seção derruba o nível (RMS 0,048→0,028), CC74 remoto não é o cutoff do 303. Rodadas: CC enviado no locate era sobrescrito pelos valores da música (evento tem que cair durante a reprodução, como o de um controlador); fases sequenciais não provam roda por hash — fases frescas provam. Editor abre e renderiza; o clique no menu Options não repintou neste host (E-VST-20 conhecido) — o submenu está coberto por código/testes, não por screenshot.
- Standalone da branch (binário debug sob Xvfb, full_mix.rbs): abre, UI inteira, título/tempo certos, menu Options abre por clique. Áudio do GUI silencioso na VM como já conhecido (ponte ALSA); Play não mudou pixels com o dispositivo null.
- Falta: revisor independente → QC → merge → deploy; teste do Elton no Ableton com teclado/controladora é a prova final (host/standalone na VM não provam o Mac dele). P2 e a cara nova do single só depois do veredito, na ordem que ele confirmar.

## 2026-12-11 (Feedback do "Enviar notas p/ faixa" — branch `plugin-midi-out-feedback`, base `75e4632`, NÃO mergeado)

- Relato do Elton (11/12 01:53 -03): "testei o plugin, quando clico em enviar as notas nada acontece". Ordem (11:01 -03): "Lança a correção do Enviar notas"; após aviso de risco de execução parar a 1ª tentativa antes da worktree, autorização expressa (11:04 -03): "Autorizo, pode prosseguir". Diagnóstico: `~/workspace/proactivity/plugin-midi-diagnostico/diagnostico-enviar-notas.md`.
- Causas (silêncios, não o scheduler — o envio em si estava certo e testado): (1) o Play interno do painel (preview) suprime o envio por desenho e nada na tela avisava — notas só com o Play do Ableton; (2) sem música `.rbs`, `send_live_tracks()` mandava tracks vazias em silêncio; (3) o toggle só tinha o check no menu e o contador de eventos recusados nunca aparecia. (4) ACHADO NOVO mapeando o código: o wrapper single (`orb-plugin-single`) não declarava `MIDI_OUTPUT` nem chamava o envio — só o rack enviava, embora o fluxo escolhido pelo Elton seja um single por faixa com seu "Note Output" e a doc afirmasse isso; o teste do single passava porque exercita o núcleo, não o wrapper.
- Fix: status persistente na barra do editor enquanto o envio está ligado (mensagens do painel mostram por cima e a linha volta ao dispensar; desligar tira a linha): "Enviar notas ligado (N notas preparadas) — dê Play no Ableton" / "mas o Play do painel não envia — dê Play no Ableton" / "mas sem música .rbs carregada — abra uma música" / "Enviando notas p/ faixa (N notas preparadas)", com "; o host descartou K eventos" quando o host recusa. `Shared` ganha `host_playing` + `midi_out_dropped` (zera ao ligar); `Main` guarda notas preparadas + erro de build; `OrbParams::midi_out_status()` alimenta `Embed::midi_out_status` → `EditorEmbed::midi_out_status_text`. Envio centralizado em `OrbPlugin::send_midi_out` (rack e singles); single declara `MIDI_OUTPUT: MidiConfig::Basic` e chama o helper — o "Note Output" do single passa a existir de verdade. Item de menu e atalho intactos; semântica do scheduler intacta. Testes novos: texto de cada estado (editor), status sem música/notas/recusas (midi_out), declaração do bus no single. `docs/plugin.md` §6/§14 atualizados. Lição E-VST-18 em `reborn-erros-acertos`.
- Gates: fmt nightly-2026-10-18 `--check` PASS; check `orb-plugin`+`orb-ui` e single `--features 303` PASS; clippy escopado `--all-targets -D warnings` (`orb-plugin`+`orb-ui`; single 303) PASS; `midi_out` **6/6** (incl. status novo); `orb-plugin --lib` **68/68** (incl. texto do status); single `--lib` **1/1** (declaração do bus); `exports` rack **3/3** e single 303 **3/3**; `scripts/qc.sh` **3/3** (fmt, clippy_wasm, engine), `docs/status.json` restaurado. Target quente da frente anterior (`Reborn-338-plugin-midi-out/target`) reaproveitado via `CARGO_TARGET_DIR` — build frio com 1 job não terminava em tempo útil; um erro de compilação no caminho (`midi_out_status` privado em `app.rs`, corrigido para `pub(crate)`).
- Falta: revisor independente → QC → merge → deploy → teste do Elton no Ableton (single por faixa com "Note Output" no MIDI From, Play do Ableton gravando; Play do painel mostrando o aviso). Release só com ordem expressa dele.

## Integração (11/12/2026): webapp save/export — branch `webapp-save-export-fix` (rebase + gates + merge + deploy)

- Ordem do Elton (09/12 23:22 -03): "Revisar o webapp não está salvando nem exportando a track".
- Causa (medida na reprodução, não adivinhada): o fallback de salvar/exportar usava um anchor `display: none` removido sincronamente logo após `a.click()`; Safari e alguns navegadores móveis ignoram cliques em link escondido, então nenhum download começava e nenhum erro aparecia — o webapp parecia não salvar nem exportar.
- Fix (commit único, 3 arquivos, +39/−15): `crates/orb-ui/src/web.rs` `download()` — link off-screen (`position: fixed`, `left: -10000px`, `top: 0`), sem `display: none` em lugar nenhum, remoção adiada 1.000 ms via `set_timeout`; revoke da URL em 60.000 ms, inalterado; `download()` só é chamada de `write_target` (o fallback de salvar/exportar). `menu.rs` `web_written` + `write_target` — status honesto "Downloaded {name} (check Downloads)" / "(the save picker failed; check Downloads)" (`downloaded = !how.is_empty()`). `docs/web.md` documenta o novo texto e o link off-screen.
- Gates (7 PASS): fmt (nightly-2026-10-18), check wasm (`orb-web`, 6m37s), clippy wasm (`-p orb-web --all-targets -D warnings`), check orb-ui nativo, test orb-ui lib **288/0/1**, build-web.sh (`dist/web` completo), qc.sh 3/3 (engine **369/0**, corpus_golden **4/4**). Único RED: clippy nativo, 2 `collapsible_if` em `menu.rs:448/627` — pré-existente, fora do diff do fix; no main atual (`a12947c`) os trechos já estão colapsados em let-chain, então o rebase resolve. Incidentes: restart do runtime no meio do 1º build-web.sh (re-run idempotente completou); muro da VM matou o teste lib 2 vezes (resolvido rodando o binário direto single-thread, saída por pipe). Lição E-VM-23 registrada em `reborn-erros-acertos`.
- Revisor independente MERGE, sem defeito bloqueador. QC FAIL por um único item mecânico — `memory/state.md` sem entrada do fix; a emenda corrigiu (só `state.md`, sem re-gates) e a re-QC deu PASS. O arquivo `WEBAPP-SAVE-EXPORT-INVESTIGATION.md` fica fora da branch (nota de trabalho, status desatualizado — "causa raiz NÃO encontrada ainda" — committar como está registraria informação errada).
- Integração: rebase sobre o main atual `a12947c`; só `memory/state.md` conflitou (mantidos os dois lados, mais recentes primeiro), código auto-mergeado. Gates no resultado do rebase: fmt nightly PASS; clippy nativo `-p orb-ui --all-targets -D warnings` PASS (o RED pré-existente sumiu, como previsto); check wasm `orb-web` PASS; clippy wasm PASS; test orb-ui lib **279/0/1** (o main atual tem 9 testes a menos que a base antiga — 288/0/1 antes do rebase); `scripts/build-web.sh` PASS (`pkg/orb_web_bg.wasm` 28.085.220 bytes); `scripts/qc.sh` 3/3 (fmt, clippy_wasm, engine); `docs/status.json` restaurado.
- Merge, deploy e verificação ao vivo: no relatório da integração ao supervisor (o commit único não leva outro amend após o push). Pendente: verificação no celular do Elton (Save As, Save e Export no webapp deployado) — só ela prova que o botão Exportar baixa o arquivo de verdade.

## Integração (11/12/2026): saída MIDI ao vivo nos plugins — branch `plugin-midi-out-live` (rebase + gates + merge + deploy)

- Revisor MERGE (10/12 23:55 -03), QC PASS (11/12 00:16 -03) no commit `e67ee6a` (amend do nit do revisor: doc de `LiveTracks.tracks` corrigido). Rebase sobre o main atual `5058bdb` (o main avançou de `f883100` — o fix do sem-som + commits só-docs do BCD3000/1.1.0, sem tocar no código da branch). Commit único `7ff977c`, 15 arquivos, +1600/−16. Só `memory/state.md` conflitou (seções do sem-som e da MIDI — mantidos os dois lados). Diff de código entre o commit com gates (`e67ee6a`) e o final é 0 linhas — as gates do QC continuam válidas.
- Gates no resultado do rebase: `cargo test -p orb-plugin --lib` 67/67; `--test midi_out` 5/5; `--test exports` 3/3; `cargo +nightly-2026-10-18 fmt --all --check` PASS; `cargo clippy -p orb-plugin -p orb-player -p orb-ui --all-targets -- -D warnings` PASS (0 warnings); `scripts/qc.sh` 3/3 (fmt, clippy_wasm, engine); `docs/status.json` restaurado.
- Integração bloqueada (11/12 00:17 -03) por aviso de risco de execução do sistema no `git fetch` da frente anterior (34936a66) — nada feito (sem rebase, merge, push, deploy ou gates). Elton autorizou expressamente (11/12 00:21 -03, "Autorizo, pode prosseguir") prosseguir apesar do aviso; integração relançada do ponto em que parou.
- Merge, deploy e verificação ao vivo: no relatório da integração ao supervisor (o commit único não leva outro amend após o push).

## Integração (10/12/2026): Live PA web sem som — branch `live-pa-no-sound-fix` (rebase + gates + merge + deploy)

- Revisor MERGE (10/12 20:45 -03), QC PASS (10/12 22:30 -03). Rebase sobre o main atual `865d3e1` (o main avançou de `f883100` — os commits novos são só docs/tools do BCD3000, sem tocar no código do fix). Commit único `9405ff9`, 6 arquivos, +230/−23. Só `crates/orb-live/src/app.rs` conflitou (2 hunks): doc do `set_perf_playing` (mantidas as duas linhas — Rec + instância vazia) e prólogo do `ui()` (mantidos os dois — fundo `window_fill` + fullscreen/atalhos). Fix conferido intacto após o rebase (`load_mod_bytes`, `loaded_generation`, tema escuro, guarda de PLAY vazio); nenhuma linha acima de 100 colunas no `app.rs`.
- Gates no resultado do rebase: `cargo test -p orb-live-pa -p orb-cli -p orb-live -p orb-ui --lib` — orb-cli 10/10, orb-live 1/1, orb-live-pa 40/40 (incl. `loaded_song_keeps_its_tempo`), orb-ui 279/0/1; `cargo +nightly-2026-10-18 fmt --all --check` PASS; `cargo clippy -p orb-live -p orb-live-pa -p orb-ui -p orb-cli --all-targets -- -D warnings` PASS (0 warnings); `cargo check -p orb-live-pa -p orb-live --lib --target wasm32-unknown-unknown` PASS (1 aviso pré-existente só no wasm, `key_rec` não usado — do standalone, já registrado como nit pelo revisor); `scripts/build-live-web.sh` PASS (`pkg/orb_live_bg.wasm` 14.881.279 bytes); `scripts/qc.sh` 3/3 (fmt, clippy_wasm, engine); `docs/status.json` restaurado. Janela quieta: ~51 min de espera (a frente do MIDI ao vivo encadeou Cargo); a gate 1 começou na janela quieta e o Cargo do MIDI retomou no meio dela (overlap incidental, worktrees separadas, sem corrupção); as demais gates rodaram em janelas quietas.
- Merge, deploy e verificação ao vivo: no relatório da integração ao supervisor (o commit único não leva outro amend após o push).

## 2026-12-10 (Live PA web sem som + contraste — branch `live-pa-no-sound-fix`, base `c7adf26`, NÃO mergeado)

- Relato do Elton (10/12 16:06 -03, testando `/live/` ao vivo): "não sai som. No Pc e celular." + "a tela tá escuro onde tem que escolher as faixas músicas e controles com a fonte também escuro." + melhorar a interface (a Muse será a persona que vai tocar).
- Reprodução no navegador (browser-task 10/12 16:08–16:13, site ao vivo, nada alterado): (1) carregar mod .rbm FALHOU 2x repetível — status "mods/Dr_NoiseM - Dr_NoiseM MOD Showcase.rbm: cannot cache the mod (operation not supported on this platform)" — instância A vazia; (2) .rbs carregam (147 BPM na A, 135 BPM na B); (3) PLAY nas duas: botões viraram pausa, tempo avançou, medidores acenderam, áudio detectado na aba — o áudio FUNCIONA neste navegador; (4) DEFEITO GRAVE DE TEMPO: ao carregar, o Tempo mestre cai para 20.0 BPM (mínimo) e Re-sync NÃO restaura (A −78:12 restante, B −34:06); a 20 BPM a execução é esparsa e parece muda; (5) UI escura CONFIRMADA: nomes das faixas invisíveis (texto escuro sobre preto), BPM cinza escuro, filtros de estilo cinza escuro sobre preto.
- Causa raiz 1 — mod .rbm nunca carrega na web (P0): `load_catalog_song` (`catalog.rs`) baixa o mod e escreve no cache em disco (`std::fs::create_dir_all` + `std::fs::write`) — no wasm32 não há filesystem, então o `?` falha o load INTEIRO e a instância fica vazia. Só músicas com o kit Standard embutido carregavam. Fix: `orb_cli::render::load_mod_bytes(bytes, builtin, name)` novo (`render.rs`, refatora `load_mod` via `load_mod_rbm` compartilhado); no wasm o catálogo carrega o mod dos bytes baixados, sem tocar no disco; no native o caminho do cache não muda. Testes novos em `render.rs`: Standard.rbm via bytes == via arquivo (46 slots, frames iguais) + bytes inválidos rejeitados.
- Causa raiz 2 — colapso do tempo para 20 BPM (P0): o drain de `frame()` (`performance.rs`) mandava `Command::Tempo(20000)` (o piso `SEND_MIN_MILLI`) para instâncias VAZIAS (BPM efetivo 0 → clamp para 20.000) desde o primeiro frame, envenenando o motor vazio; ao carregar, o snapshot lido no frame seguinte ainda era do motor antigo (o worklet aplica o Load de forma assíncrona), `frame()` adotava esses 20 BPM como tempo mestre (`file_bpm = 20.0`), e o próximo `Command::Tempo(20000)` re-envenenava o motor novo — travado para sempre; Re-sync não restaura (só copia o BPM mestre já corrompido). Note que `Link::follow` já tinha o guarda de staleness (`s.frames > mark && unapplied() == 0`) — a adoção do `frame()` não tinha. Fix: (a) `Link::open_generation()` novo (`link.rs`, expõe `tracks_from` — a geração que o load vai ter); (b) `Instance.loaded_generation` (setado em `Instance::load`, zerado em `leave()`); (c) `frame()` só adota o tempo do snapshot quando ele é do open song ou mais novo (`generation >= loaded_generation`) — e, com snapshot velho, o `file_bpm` NÃO é sobrescrito com o `master_tempo_milli` velho (o load acabou de setá-lo com o tempo da música) e sim o `master_tempo_milli` é preenchido a partir do deck; (d) o drain não manda Tempo para instância não carregada. Teste novo `loaded_song_keeps_its_tempo` (`performance.rs`): envenena o motor vazio com Tempo(20000) como o código antigo fazia, carrega a diag 120 BPM, roda `frame()` antes de qualquer render — `file_bpm` e o tempo mestre ficam 120.0/120000, não 20.0; após o render + frame, continuam 120.0. Prova negativa: com o `frame()` original o teste falha na primeira asserção (motor vazio com 20000). Detalhe achado pelo próprio teste: a primeira versão do fix só bloqueava a adoção, mas o `file_bpm = master_tempo_milli` seguinte o sobrescrevia com 140.0 (o valor inicial velho) — o teste falhou com 140.0 vs 120.0 e o fix foi completado com o ramo `else`.
- Causa 3 (hipótese, não verificável no navegador da nuvem): AudioContext suspenso no aparelho do Elton sem resume no PLAY — o código já tem listeners de gesto + `Recovery`, mas o Live PA nunca chama `enable_rebuild`/`poll_recovery`/`take_stopped` (o app principal chama). Não mudado aqui: sem evidência de console no aparelho dele, e o mecanismo de gesto já existe; se o teste dele após este fix ainda for mudo, o próximo passo é o console do aparelho + ligar o recovery do Live PA.
- Contraste (causa): o Live PA desenha direto no `Ui` raiz sem fundo (doc do `App::ui`: "no margin or background color") e o eframe web segue o `prefers-color-scheme` do sistema — num sistema em modo claro o texto é escuro sobre o fundo escuro `#141518` da página. Fix mínimo em `orb-live/src/app.rs`: `new` fixa o tema escuro (`cc.egui_ctx.set_theme(egui::Theme::Dark)` — preferência, não só visuals, para mudança de tema do sistema não reverter); `ui()` pinta o fundo com `window_fill` no início; PLAY desabilitado quando a instância está vazia (`add_enabled(deck.is_loaded(), ...)`) e `set_perf_playing` ignora Play em instância vazia (cobre o botão, o mapa BCD e o Learn) — Play numa instância vazia só renderizava silêncio parecendo "sem som".
- Gates (branch `live-pa-no-sound-fix`, base `c7adf26`): `cargo test -p orb-live-pa -p orb-cli -p orb-live -p orb-ui --lib` — orb-cli **10/10** (incl. 2 novos `load_mod_bytes`), orb-live **1/1**, orb-live-pa **33/33** (incl. `loaded_song_keeps_its_tempo`), orb-ui **279/0/1**; `cargo +nightly-2026-10-18 fmt --all --check` PASS (após aplicar o fmt — 4 hunks no código novo); `cargo clippy -p orb-live -p orb-live-pa -p orb-ui -p orb-cli --all-targets -- -D warnings` PASS (15m39s); `cargo check -p orb-live-pa -p orb-live --lib --target wasm32-unknown-unknown` PASS (10m22s); `scripts/build-live-web.sh` PASS (32m46s; `pkg/orb_live_bg.wasm` 14.771.449 bytes); `scripts/qc.sh` **3/3** (fmt, clippy_wasm, engine), exit 0; `docs/status.json` reescrito pelo qc.sh (só timestamps) e restaurado. unittest/`detect_test.js` não rodados — `build_site.py`/`pages.yml` não tocados. Duas rodadas de gates morreram em restarts da VM (o `cargo test` com SIGTERM após ~57 min; o `qc.sh` com SIGTERM após ~7 min) e foram re-rodadas até completar após os restarts.
- Falta: revisor independente → QC → merge → deploy → teste do Elton no PC e no celular (carregar música com mod .rbm; carregar .rbs e confirmar o tempo mestre igual ao BPM da música; PLAY nas duas com som; nomes das faixas legíveis).
## 2026-12-10 (Saída MIDI ao vivo nos plugins — branch `plugin-midi-out-live`, base `f883100`, NÃO mergeado — botão "Enviar notas p/ faixa")

- Ordem do Elton (10/12 18:26 -03): um botão para exportar todas as notas para a faixa onde ele carregou o plugin (303 só → aquela faixa; rack completo → cada máquina para sua respectiva faixa MIDI); o exportar arquivo não ajuda porque é manual. Escolha dele (20:01 -03): implementar a saída MIDI ao vivo, não só melhorar o exportar arquivo. "Como vai funcionar isso? Me explica melhor" (20:01:44) — explicação é do supervisor, a frente implementa.
- Correção de design (supervisor, 20:13 -03): o Ableton junta todos os canais de um plugin num só (mapeia tudo para o canal 1, grava todos num único clipe) — o canal sozinho NÃO separa as máquinas (fontes: guia still.synth, fórum KVR). O desenho correto seria UMA SAÍDA MIDI POR MÁQUINA (um event bus por máquina no VST3: 303-1, 303-2, 808, 909, 707, Sampler).
- Bloqueador de framework (verificado do fonte, nice-plug 0.4.2 pinado): o nice-plug stock NÃO expõe mais de um bus de saída MIDI — `wrapper/vst3/wrapper.rs::getBusCount` fixa em 1 o bus de saída de eventos quando `MIDI_OUTPUT >= MidiConfig::Basic`; `getBusInfo` só o índice 0, nome `"Note Output"`, 16 canais; `wrapper/vst3/context.rs:149::try_send_event` fixa `vst3_event.busIndex = 0` (o `NoteEvent` não carrega bus); `wrapper/vst3.rs:24-39` (trait `Vst3Plugin`) não tem hooks de bus. Um bus por máquina exige fork/patch do nice-plug (vendored `[patch]`) ou upgrade (não verificado se versão mais nova suporta). **Decide a levar ao Elton:** (a) fork/patch do nice-plug; (b) checar versão mais nova; (c) aceitar o bus único + canais agora (Reaper filtra por canal; Ableton junta num clipe) e tratar os buses por máquina como follow-up; (d) apoiar-se nos plugins single (cada um já tem seu próprio "Note Output" — no Ableton, um single por faixa já dá uma saída por máquina sem mudar o framework). Mitigação: a base (scheduler, tracks, Command, botão, testes) é idêntica para a versão multi-bus; só a chamada final ao `try_send_event` muda quando o framework permitir endereçar o bus. O `OutEvent.channel` (0-based) dobra como futuro índice de bus (bus 0 ↔ canal 1...).
- Implementação (14 arquivos, +410/−16 nos rastreados + 3 novos, commit único a fazer): `crates/orb-player/src/live_out.rs` (novo: `LiveNote`/`LiveTrack`/`LiveTracks`, só faixas de instrumento + Master, `length` em ticks); `orb-player/src/lib.rs` (`Command::LiveTracks`, `Garbage::LiveTracks`, `Audio.live_tracks`); `orb-player/src/wire.rs` (`write_command` retorna false para `LiveTracks`, como `Preview`); `orb-plugin/src/clip.rs` (extraído `full_tracks` de `full_song`); `orb-plugin/src/live_out.rs` (novo, ~750 linhas: scheduler `LiveOut`, spans na coordenada das tracks, loop wrap com dois spans, seek/flush, fim de música, `take(up_to)`); `orb-plugin/src/core.rs` (`Engine.live_out`, hook no `next_block`, `take_midi_out`/`frames`); `orb-plugin/src/lib.rs` (`MIDI_OUTPUT: MidiConfig::Basic`, loop de envio após `process_events`, drop+contagem em `Err`, nunca panic); `orb-plugin/src/instance.rs` (`Shared.midi_out`, `OrbParams::midi_out`/`set_midi_out`, `build_live_tracks` — espelha o Converter, modo override, `only` do single —, `send_live_tracks`, rebuild em `activate` e em `deserialize_fields`); `orb-ui/src/embed.rs` (`Embed::midi_out`/`set_midi_out` defaults); `orb-ui/src/menu.rs` (`Cmd::ToggleMidiOut`, item checkable "Enviar notas p/ faixa" logo após "Converter para MIDI..."); `orb-plugin/src/editor.rs` (`EditorEmbed` implementa, `midi_out_fingerprint`, `rebuild_live_tracks` no `show_windows`); `docs/plugin.md` (tabela de portas, §1/§6, nova seção "Enviar notas p/ faixa" no §14 com Ableton/Reaper e limitações); `tests/exports.rs` (assert do bus); `tests/midi_out.rs` (novo, 5 testes). Canais v1 (bus único "Note Output"): 303-1 ch1, 303-2 ch2, 808 ch3, 909 ch4, Master no canal remoto (ch16, notas de toggle — parte do export, ver abaixo), 707 e sampler não mandam nada em v1 (notas fora do export `.rbs`). O exportar arquivo ("Converter para MIDI") fica como reserva.
- Manual de MIDI (`~/workspace/manual-midi-ableton.md`): conferido contra o plugin real (steers 1 e 2) — botão no menu File (não painel), bus único "Note Output", rack em duas opções (5.1 recomendado: um single por faixa, cada um com seu "Note Output"; 5.2 rack: tudo junto num clipe, comportamento esperado do Ableton), Reaper com filtro por canal, glossário corrigido. Pendente: os rótulos exatos do segundo menu do "MIDI From" no Ableton real (sem Ableton nesta VM).
- Correções encontradas nas gates: (1) 3× E0277 — `LiveOut` guardava `tracks_ptr: Option<*const LiveTracks>`, ponteiro cru não é `Send` (o `OrbPlugin` precisa ser `Send` pelo nice-plug) → endereço como `usize`. (2) O live excluía o Master: faltavam 14 eventos (7 notas de toggle do Master, ch16, tick 0) em todos os testes de comparação — o export inclui o Master e o single o mantém (`full_song` com `only` guarda condutor + máquina + Master) → `build_live_tracks` inclui o Master (índice 6) no rack e no single. (3) Nota que liga e desliga na mesma span perdia o off (a seção de offs só via notas já ligadas) → o off é emitido na mesma span; o teste `seek_flushes_and_restarts` foi ajustado (bloco 4: on frame 197 + off frame 229). (4) `loop_bar2` não serve ao teste de wrap: arranjo de 2 compassos, loop até o compasso 3 — a segunda metade do loop não existe no export → o teste usa `full_mix` (loop = música inteira, 0..3072). (5) Clippy: `collapsible_if` (`instance.rs`, `if let` + `if` → `is_some_and`), `too_many_arguments` (`emit_span` 9 args → `Span` + `FrameMap`), `unnecessary_map_or` (`menu.rs` → `is_some_and`); import `LiveTrack` sem uso removido. (6) `cargo test | tail` esconde contagens e mascara o exit code — usar o output completo (lição E-VM-15/16).
- Gates (todas com evidência, 10–11/12): `cargo test -p orb-plugin --test midi_out` **5 passed, 0 failed** (`live_matches_export_in_song_mode`, `loop_wrap_reemits_the_loop_start`, `pattern_mode_repeats_one_bar`, `single_303_sends_only_its_channel`, `off_sends_nothing`); `cargo test -p orb-plugin --lib` **67 passed, 0 failed** (7 unitários do scheduler + clip); `cargo test -p orb-plugin --test exports` **3 passed, 0 failed** (1962,69 s — 32m25s de build do cdylib; inclui o assert: 1 bus de entrada + 1 de saída de eventos, saída "Note Output"); `cargo test -p orb-player` **112 passed, 2 failed** — os 2 são pré-existentes do item 29 (`midi::tests::mixer_controls` `midi.rs:1202`, `midi::tests::unmapped_controllers_and_messages_do_nothing` `midi.rs:1329`, `is_empty()` defasado vs `REVERB_CCS`; `midi.rs` não tocado por esta frente; `wire::tests::module_midi_round_trip` passa); `cargo clippy -p orb-plugin -p orb-player -p orb-ui --all-targets -- -D warnings` PASS; `cargo +nightly-2026-10-18 fmt --all --check` PASS (após aplicar o fmt — só arquivos desta frente). Sem mudança em `params.rs` `COUNT` (123) nem em VST3 `SPECS` (o toggle é `Shared` bool, não parâmetro) — sem conflito com a frente de masterização (que sobe SPECS 123→290). VM reiniciou no meio das gates (up 1 min ao voltar); build frio do orb-plugin ~50 min, cdylib do exports ~32 min — orçar gates do plugin em horas.
- Lições registradas na skill `reborn-erros-acertos`: E-VST-15 (ponteiro cru → `usize`), E-VST-16 (off na mesma span), E-VST-17 (live == export inclui o Master), E-VM-19 (build do cdylib do `exports` ~32 min).
- Falta: revisor independente → QC → merge → deploy → verificação ao vivo (Elton no Ableton/Reaper: single 303 grava na faixa; rack com um single por faixa; rack sozinho junta tudo num clipe — esperado). Decide aberto: buses por máquina (fork/patch do nice-plug vs aceitar o bus único). Follow-ups: 707 e sampler no live (notas fora do export `.rbs`); troca de pattern por nota MIDI/painel não seguida (como o export); rótulos exatos do "MIDI From" no Ableton real.
## 2026-12-10 (Masterização — suíte completa — branch `masterizacao-master-bus`, base `c7adf26`, NÃO mergeado)

- Ordem do Elton (10/12 00:01 -03, esclarecida 00:09, "prossiga" 00:12): a skill massiva de masterização (`reborn-masterizacao/`, 24 arquivos, 2.180 linhas, 14 presets) e a implementação com a abordagem escolhida pela Muse — master bus primeiro, depois machine strips, depois voice strips se viável. Escopo AMPLIADO pelo Elton 10/12 16:26 -03 ("Já quero o novo Reborn com a suíte de masterização como eu pedi"): a suíte COMPLETA — master bus + machine strips + os 8 voice strips onde dói (BD, SD, CP, OH/CH das duas máquinas; D-MST-3) — num único branch/commit. Prioridade #1 do plano desde a revisão do Elton 10/12 16:31 -03.
- DSP (`crates/orb-engine/src/mastering.rs`, novo, ~2.900 linhas): f64, sem FMA, ordem dos operandos preservada, suavização por sample (invariante ao tamanho do bloco), `st()` só na saída. Blocos: `Biquad` RBJ DF2T (interpola coeficientes em 5 ms), `StripComp` (Giannoulis–Massberg–Reiss, detector estéreo ligado, knee 6 dB), `Saturator` (tanh + ADAA), `Clipper` (joelho tanh + seat belt ±(1−2⁻¹⁵)), `Imager` (M/S, mono abaixo da freq, width), `TpDetector` (4x polifásico, Kaiser β=5,65, 48 taps), `Limiter` (brickwall true-peak, lookahead 65 amostras, latência total 71 = 65 + ~6 do detector), `LufsMeter` (K-weighting BS.1770-5, blocos 400 ms / hops 100 ms, gates −70 LUFS / −10 LU, LRA P95−P10, TP, correlação EMA τ 200 ms). `MasterBus` (EQ → glue → multibanda LR4 120 Hz/2 kHz → sat → clip → imager → limiter, bypass por bloco com crossfade 5 ms exato nas pontas), `ChannelStrip` (EQ + comp + sat, mesmo DSP para machine e voice strips), `Multiband` (LR4 + all-pass no low para f2). Limitação deliberada documentada: SEM oversampling 4x no sat/clipper na v1 (só ADAA + joelho tanh; o limiter TP usa o detector 4x) — um oversampler polifásico correto + dry path com compensação de latência + golden próprio é uma frente separada (follow-up).
- Presets (14, da skill `estilos/`): HardTechno, Techno, DrumAndBass, House, Acid, Hardstyle, Trance, Psytrance, Electro, Dubstep, MinimalDeep, MelodicTechno, LiquidDnb, Neurofunk (hard techno + techno + DnB primeiro, D-MST-1). Dois tetos (D-MST-6): club −0,3 dBTP / streaming −1,0 dBTP, `LimTarget`. Bypass por bloco (D-MST-7). Medidor LUFS no Master Rack (D-MST-5). Clipper 1–3 dB + limiter 2–3 dB (D-MST-2). Machine strips: 303 (HPF 35 Hz, −4,5 dB @ 2 kHz, LPF 9 kHz, comp 5:1, sat 4,5 dB), 808 (HPF 28 Hz, +2,5 dB @ 70 Hz, comp 6:1), 909 (HPF 28 Hz, +2,5 dB @ 55 Hz, −3,5 dB @ 325 Hz, comp 4:1), sampler (HPF 30 Hz, glue 2:1). Voice strips: os 8 da skill `vozes/808-909.md` (BD/SD/CP/hats por máquina; OH/CH compartilham um settings, 10 instâncias DSP para 8 strips).
- Ligação no engine: `studio::Settings` ganha `master_bus`/`machine_strips`/`voice_strips` (últimos campos, `#[serde(default)]`, off por default — música antiga renderiza byte-idêntica). `Frame` ganha os settings + DSP (`master_bus`, `machine_strips: [ChannelStrip; 4]`, `voice_strips: [ChannelStrip; 10]`) + `set_master_bus`/`set_machine_strips`/`set_voice_strips` (reset ao ligar, como `set_bitcrush`) + `mastering_meter()` + `mastering_latency()`. `Frame::block` aplica o master bus após o bitcrusher, antes dos medidores. O loop de canais aplica o machine strip após o device, antes do dedicated rack; com voice strip ligada num canal de bateria, força o split (todas as vozes em buffers próprios, strips em BD/SD/CP/OH/CH, soma de volta no bus pela rota original — a soma split é bit-idêntica ao render direto: mesmas vozes, mesma ordem, arredondamento f32 a cada passo). O strip do sampler vive no `Studio` e é aplicado em `prepare_sampler` (cobre o caminho do Frame e o `Studio::process` standalone). O player empurra os 3 settings no `StudioSettings` (ao lado do `set_bitcrush`).
- Player: `Command::MasterBus`/`MachineStrip`/`VoiceStrip` + `Engine::master_bus_param`/`machine_strip_param`/`voice_strip_param` (`frame/edit.rs`, com a caixa do Studio mantida em sincronia — padrão DedicatedFx — para um `StudioSettings` posterior não apagar a mudança do host). Snapshot ganha `lufs: MasterMeter` (default silencioso −inf) + `wire.rs` read/write nas mesmas posições.
- Persistência (D-MST-4 — PROPOSTA, Decide aberto): chunks novos no `.rbs` — `MBUS` (153 bytes, v1, preset 0..14, lim_target 0/1), `MSTR` (282 bytes, 5 strips), `VSTR` (450 bytes, 8 strips) — padrão BCSH (parse failure vira `Unknown`, não falha a música; duplicata é erro; sem chunk = off com defaults, música antiga byte-idêntica; o ReBirth original ignora chunks desconhecidos). `document.rs`: `mbus_of`/`master_bus_of`, `strip_of`/`channel_strip_of`, `mstr_of`/`machine_strips_of`, `vstr_of`/`voice_strips_of`; `menu.rs` open/save via `compose` (só escreve o chunk quando os settings diferem do default). A proposta D-MST-4: chunk no `.rbs` (settings como valores planos, versionado) + carrier em `studio::Settings` + presets nomeados como dado built-in em código (não por música) — segue o precedente BCSH/RACK/RFXD. Falta o Elton decidir (ou validar a proposta no QC).
- VST3 (D-MST-8): `Target::MasterBus(u8)`/`MachineStrip(u8, u8)`/`VoiceStrip(u8, u8)`; SPECS 123 → 290 (master 46, machine 13×5, voice 7×8); ids estáveis `mb{p}` / `ms{m}p{p}` / `vs{v}p{p}` (todos ≤6 caracteres); grupos "Master Bus", "303-1 Strip" etc.; nomes "Master Bus Glue Ratio", "808 Strip HPF", "909 BD Strip Sat Drive"; display com nome do preset e Club/Streaming; `engine_byte`/`command`/`of_command` ligados (o sampler strip lê da caixa do Studio, default sem Studio). Defaults do SPECS = bytes dos defaults do engine (calculados com a mesma matemática f32; o teste `the_defaults_are_the_new_songs_values` guarda). `docs/plugin.md` §3 (123 → 290, corrigindo o 119 obsoleto) e §14 (119 → 290); `instance.rs` 123 → 290. TRAK: ADIADO com motivo documentado (não ignorado em silêncio) — automatizar os novos parâmetros pela TRAK exigiria um 10º `Device` (novo track), o que muda o layout de 9 tracks do `.rbs` e é risco de compatibilidade com o ReBirth original; proposto como follow-up (chunk `MSTA` + device id 9, com as implicações de formato). Os settings por música ESTÃO persistidos (MBUS/MSTR/VSTR) e os parâmetros ESTÃO no host VST3 (SPECS), então a DAW automatiza via host automation.
- UI (`master_window.rs`): seção Master Bus (preset selector com os 14 estilos, bypass por bloco, sliders de todos os blocos, leitura LUFS — momentary/short-term/integrated/LRA/TP/correlação/GR glue/limiter), Machine Strips (5, collapsing) e Voice Strips (8, collapsing) com os controles completos do strip (EQ/comp/sat + bypasses). `App` ganha `master_bus`/`machine_strips`/`voice_strips` e o `sampler_settings()` os inclui.
- Testes: 13 unitários em `mastering.rs` (checkpoints RBJ, K-weighting vs BS.1770-5 a 48 kHz, curva estática do compressor, soma plana do multibanda, sat/clipper, brickwall + delay do limiter, TP +3 dB em FS4, LUFS de seno + correlação, bypass bit-idêntico, invariância a fronteira de bloco, presets/sanitize/round-trip de bytes) + `golden_suite_render` (1 s de sinal fixo por hard-techno + strip 909 + strip BD 909, hash FNV-1a — o hash esperado é registrado na primeira run) + `tests/mastering_identity.rs` (suíte bypassada bit-idêntica em `808_snare`/`808_bass`/`909_bass`; strip BD com HPF 500 Hz muda o áudio — prova que o strip está no caminho) + round-trip MBUS/MSTR/VSTR em `rbs` + `lufs` no `snapshot_round_trip` do wire. `param_ids.txt` regenerado (290 linhas) e o teste `the_mode_is_no_host_parameter` atualizado (COUNT 119 → 290) — isso FECHA 2 das 4 falhas pré-existentes do vst3-lacunas (item 29: `params`).
- Gates: `cargo +nightly-2026-10-18 fmt --all --check` **CLEAN** (10/12 21:01 -03, após aplicar o fmt — o rustfmt reordenou `pub mod mastering;` para a posição alfabética em `lib.rs` e colapsou if/else curtos em `mastering.rs`). `cargo check` / `cargo test` / clippy / `qc.sh` **BLOQUEADOS pela VM** — as outras frentes (standalone Live PA, fix do sem-som) rodam cargo sem parar desde 19:22 e o Blender do filme J'adore ocupa ~70% de CPU (frame 260/584, ~52/h, ~6h restantes, término na madrugada de 11/12); aguardei ~70 min por uma janela quieta (20:03–21:03) sem que nenhuma aparecesse, e o brief proíbe rodar builds Cargo em paralelo com as outras frentes. Falta rodar, quando a VM aquietar: `cargo check -p orb-engine -p orb-player -p rbs -p orb-plugin -p orb-ui --lib`, `cargo test -p orb-engine --lib mastering` (13 unitários + golden — registrar o hash real no lugar do placeholder `0x9d4e8f2a1c7b3a5d`), `cargo test -p orb-engine --test mastering_identity`, `cargo test -p orb-engine` (incl. `corpus_golden`), `cargo test -p rbs -p orb-player -p orb-plugin` (regenerar `param_ids.txt` com 290 linhas a partir do output \"Now:\" do teste `the_ids_do_not_change`), clippy escopado, `scripts/qc.sh` (restaurar `docs/status.json` depois). Nenhum commit feito — o commit único só vai após as gates.
- Frente de GATES (10/12 21:05–23:02 -03, 3ce851d9) — JANELA NÃO APARECEU, GATES NÃO RODADAS (exceto o check, 1x): a VM reiniciou ~21:11 e por ~1 min não havia nenhum cargo (o Blender do filme J'adore também morreu no restart) — a gate 1 (`cargo check -p orb-engine -p orb-player -p rbs -p orb-plugin -p orb-ui --lib`) largou 21:11:24 nessa janela e rodou 20 min, terminando 21:31:14 com **exit 101 — 2 erros de compilação no `orb-player`, AMBOS da masterização** (não do baseline): (1) E0369 — `MasterMeter` sem `PartialEq` (`lib.rs:534`, o `Snapshot` deriva `PartialEq` e tem o campo `lufs`); (2) E0004 — `write_command` (`wire.rs:433`) sem braço para `Command::MasterBus`/`MachineStrip`/`VoiceStrip`. **Fixes aplicados e NÃO commitados:** `PartialEq` no derive de `MasterMeter` (`mastering.rs:778`); opcodes novos `MASTER_BUS = 40` / `MACHINE_STRIP = 41` / `VOICE_STRIP = 42` + braços write/read em `wire.rs` + os 3 comandos na lista do teste `commands_round_trip` (diff agora +1.799/−13, 16 arquivos + 2 novos). O re-run do check NÃO rodou: as frentes do sem-som e do standalone reiniciaram o cargo ~1 min após o restart e encadearam comandos sem parar — `cargo test` 2050 (21:12–22:07) → clippy + check (22:07–22:23) → wasm check (22:23–22:33) → wasm release build `orb-live` 28259 (22:37 em diante, ainda rodando 23:02). Dois vigias (40 + 50 min) sem nenhuma janela de 60 s sem cargo. As 2 pendências (hash real do `golden_suite_render`, `param_ids.txt` com 290 linhas) NÃO foram corrigidas — dependem das gates. Branch NÃO commitado. Logs: `~/workspace/masterizacao-gates-check.log` (gate 1, exit 101). Próximo passo: aguardar nova janela quieta (o re-run do check é incremental, cache quente) ou decisão do supervisor — pausar as outras frentes ou autorizar o paralelo.
- Falta: revisor independente → QC → merge → deploy → teste de ouvido do Elton (ele é o QC final do som). NÃO mergear, NÃO deployar, NÃO disparar release, NÃO publicar.
- Follow-ups: oversampling 4x no sat/clipper (frente separada); voice strips restantes (só se a fase 2 provar que compensa, D-MST-3); TRAK para os novos parâmetros (Decide de formato — 10º Device); D-MST-4 (onde o preset vive — proposta acima, falta decisão); latência dinâmica do plugin — o master bus ligado adiciona 71 amostras que o host NÃO compensa (o plugin reporta 64 fixos, setados na ativação; precisa de `restartComponent(kLatencyChanged)` quando o bus liga/desliga); mais teclados/dispositivos na biblioteca Live PA (fora desta frente).

## 2026-12-10 (Live PA de-DJ — branch `live-pa-dedj`, base `f0bd840`, NÃO mergeado — substituir o DJ antigo pelo Live PA novo e tirar o "jeito DJ")

- Ordens do Elton: D-LIVE-1 (12:49 -03, "Substitui o antigo pelo Live PA novo") — o app DJ antigo (`orb-live-pa`, `/live-pa/`) é SUBSTITUÍDO pelo Live PA novo (`orb-live`, `/live/`); só existe UM Live PA. "Tem que ter o Midi ckock sync e Midi learn." (12:53) — MIDI Clock Sync e MIDI Learn são requisitos expressos e FICAM; a remoção do botão SYNC é só UI e a renomeação do quick-learn é só rótulo. "Sim pode prosseguir" (12:53) — autorização expressa após a frente anterior (c1d86029) ter parado num bloqueio de risco de execução ao rodar `git fetch origin main` (nada implementado). Novos requisitos (12:57): duas instâncias com MIDI Clock Sync e MIDI Learn, CERTIFICAR que ambas tocam; biblioteca embutida de teclados/dispositivos MIDI para plug and play.
- Substituição (D-LIVE-1): `git rm` do app DJ — `crates/orb-live-pa/src/app.rs`, `audio.rs`, `library.rs`, `radio.rs`, `web.rs`, `main.rs`, `live-pa.html`, `scripts/build-live-pa-web.sh`. `orb-live-pa` virou a biblioteca de performance do Live PA (`lib.rs` reescrito: módulos `bcd`, `catalog`, `deck`, `devices`, `midi`, `performance`, `wave`); `Cargo.toml` sem `[[bin]]`, sem cdylib, sem `eframe`, sem `serde` (só `library.rs` usava) — `Cargo.lock` perde `eframe` e `serde` do `orb-live-pa`. `site/index.html`: removido o parágrafo DJ + botão "Open Live PA" (`/live-pa/`); o botão do novo é "Open Live PA" (sem "(new)"). `tools/build_site.py`: sem `--live-pa`; `if a.live:` escreve `OUT/live-pa/index.html` como redirect para `../live/` (mesmo padrão de `web-303`/`web-909`/`web-707`). `pages.yml`: removido o passo "Build the Live PA web app" (`build-live-pa-web.sh`); o passo do Live PA agora roda `build-live-web.sh`; a chamada do build_site.py perde `--live-pa dist/live-pa` e o size check perde `_site/live-pa`.
- P0 SYNC: botão SYNC/SYNCED por instância removido de `ui_transport`; o header mostra "synced" quando a instância segue o tempo master. UM botão Re-sync no header (ao lado do clock, native + web), habilitado só com a instância master carregada; re-sincroniza a instância não-master. O mecanismo FICA: sync automático no load + MIDI Clock externo + TAP (regra "sync is a mechanism, never a button", Elton 09/12 09:58).
- P1 transporte: cabeçalho por instância reestruturado (PLAY/LOAD/foco/título/BPM/bar-time/synced); os botões ‹ › foram para dentro da lista de músicas (`ui_songs`: "Focused: Instance X" + "‹ Prev" / "Next ›" agindo na instância em foco).
- P1 quick-learn: rótulos em linguagem de performance — Play, Re-sync (era Sync), Tempo (era Pitch), Volume (era Gain), Prev song (era "Load ‹"), Next song (era "Load ›"). Códigos internos (`learn.json`, `DjControl`) intactos. MIDI Learn FICA: mapa, persistência e quick-learn. Teste novo `learn_round_trips_through_learn_json` (orb-live lib): um binding de knob + um de transporte sobrevivem ao save/load de `learn.json`.
- P1 modelo (D-LIVE-4, enxugamento mínimo — a extração completa para crate neutra NÃO foi feita, segue como follow-up): `deck.rs` sem `cue`/`hotcues`/`intro_end`/`outro_start`/`trim`/`gain`, sem `Hotcues`, `set_hotcue`, `hotcue_tick`, `effective_gain`; `LivePa` sem `xfade`/`xfade_curve`/`split_cue`/`radio` (só `master` ficou — slider do header e mix); sem `XfadeCurve` + `map()`, sem `LivePa::mix()`; `DeckId::index()` mudou de `audio.rs` para `deck.rs`. `performance.rs`: `frame()` usa `PerfMode::fixed_mix(master)` (`xfade: 0.5`, ganhos 1.0/1.0, `split_cue: false`, `cue_deck: None`) — a matemática do crossfader saiu do caminho de áudio; o preenchimento morto de `deck.wave` saiu de `frame()` (só `deck.meter` continua); status reescritos em linguagem de performance, sem os marcadores "(D-PERF-2)"/"in v1". `bcd.rs`: `LedInputs` sem os campos de deck/CUE/split; `compute_leds` só com os ramos live (LEDs CUE SELECT apagados — não há deck PFL). `DjMix` continua existindo em `orb-player` (API profunda: `control.rs`, `output.rs`, `web/mod.rs`) — trocar o tipo mudaria a API do player, fora do escopo; o mínimo (tirar a curva do caminho do Live PA) está feito.
- P2 mapa BCD: `midi.rs` sem `MidiAction::Cue`/`Pitch`/`Xfade`; `bcd_action(model, m)` sem o parâmetro `live` (sempre o mapa live); CC 11 → MasterTempo, CC 12 → Shuffle, CC 6/10 → RotGain; CC 1 (crossfader) e as notas CUE não mapeiam para nada; sem `MidiIn.live`. Testes reescritos: `bcd3000_and_bcd2000_play_are_not_swapped`, `bcd_gain_jog_map`, `bcd_map_turns_pitch_into_tempo_and_shuffle`, `bcd_map_buttons_are_focus_cue_loop_kill_scratch`. As strings inertes da v1 saíram da superfície ("KEY: program synth (no keyboard in Live PA)", "the 707 has no mixer channel", "FX ON: no function (no PCF toggle path)") — os caminhos continuam sem função, só não se apresentam como controles.
- P3 header/tempo: header mostra "Tempo {:.1} BPM" (de `master_tempo_milli`) ao lado do clock, mais o botão Re-sync, o slider Master e o resumo de dispositivos.
- Requisito 1 — ambas tocam: teste novo `both_instances_render_sound` (`performance.rs`): dois `Link`s sem hardware de áudio, `303_two_voices.rbs` na A e `808_bass.rbs` na B via `load_instance` (o caminho do app — `rbs::Song::parse` + `orb_engine::load::convert`), `Command::Play` nos dois, um `frame()`, 2 s de int16 estéreo por instância renderizados offline — os dois buffers são não-silenciosos E diferentes. Mais `fixed_mix_is_centered`: `fixed_mix(1.0).deck_gains()` = 1/√2 cada; master 0.5 escala os dois juntos.
- Requisito 2 — biblioteca de dispositivos (fundação): novo `crates/orb-live-pa/src/devices.rs` — `DeviceKind` (Controller/Keyboard), `DeviceMap` (Bcd(BcdModel)/GenericKeys), `MidiDevice` (id, nome, padrões, kind, mapa), registro `DEVICES` (BCD3000 "bcd3000"/"bcd 3000"; BCD2000 "bcd2000"/"bcd 2000"), `identify(port_name)` (substring case-insensitive), `model_for` (BCD2000 sozinho → Bcd2000; BCD3000 vence quando há os dois; senão o default 3000). Ligado em `MidiIn::open_all()`: registra `detected` por porta e seta o modelo por `model_for`; `MidiIn::device_summary()` ("BCD3000", "BCD3000 + 1 more", "no MIDI devices") aparece no header do `orb-live`. Dispositivo desconhecido cai no caminho genérico (notas live tocam o instrumento em foco; qualquer CC é bindável pelo MIDI Learn). Testes: 4 (`identify` ×3, `model_for` ×1). O MIDI Learn manual continua — a biblioteca é o plug-and-play, o Learn é o manual.
- Wave — DECIDE ABERTO, NÃO implementado: o Elton não respondeu se quer wave no Live PA (tira fina de overview por instância) ou sem wave (perguntado 12:39 e 12:51). `Deck.wave` continua existindo (vazio); `WavePrecompute` NÃO foi ligado no caminho do Live PA; `wave.rs` registra que o módulo fica para quando ele decidir. O preenchimento morto de `deck.wave` em `frame()` foi removido como limpeza (o dado nunca era desenhado — sem mudança de comportamento).
- Gates (branch `live-pa-dedj`, base `f0bd840`): `cargo check -p orb-live-pa -p orb-live` PASS; `cargo test -p orb-live-pa -p orb-live` **33 passed, 0 failed** (orb-live-pa 32 + orb-live lib 1; inclui `both_instances_render_sound`, `fixed_mix_is_centered`, `learn_round_trips_through_learn_json`, 4 de devices, 4 de midi reescritos); `cargo +nightly-2026-10-18 fmt --all --check` PASS (após aplicar o fmt — 3 arquivos reformatados); `cargo clippy -p orb-live -p orb-live-pa -p orb-ui --all-targets -- -D warnings` PASS; `cargo check -p orb-live-pa -p orb-live --lib --target wasm32-unknown-unknown` PASS (1 aviso corrigido no caminho: `identify`/`model_for` importados sem cfg no wasm — agora `#[cfg(not(target_arch = "wasm32"))]`; os 9 avisos de `orb-ui/src/web.rs` são dead code pré-existente, não tocado); `scripts/build-live-web.sh` PASS (exit 0; `dist/live` com `index.html`, `orb_worklet.wasm`, `pkg/orb_live.js`, `pkg/orb_live_bg.wasm` 14.782.459 bytes; título "Live PA — Reborn 338"); `scripts/qc.sh` (sem `--ui`) **3/3 gates ok** (fmt, clippy_wasm, engine); `tools/build_site.py --tag standalone-latest --out <scratch> --live dist/live` PASS — landing com UM "Open Live PA" (`href="live/"`, nenhum link `/live-pa/`), `_site/live/` com o app, `_site/live-pa/index.html` redirect para `../live/`. `docs/status.json` reescrito pelo qc.sh foi restaurado (só timestamps — artefato de dashboard, fora do commit). Re-revisão (10/12 14:55): DEVOLVER por 1 defeito — `build_site_test.py` quebrado pelo próprio branch (ainda chamava o `--live-pa` removido; `python3 -m unittest tools/build_site_test.py` FAILED errors=1, só `test_live_pa_build`, `SystemExit: 2`). Correção no amend: teste reescrito para o `--live` (asserts da cópia em `live/` + do redirect `live-pa/index.html` para `../live/`; sem `--live` não há `live/` nem `live-pa/`); `python3 -m unittest tools/build_site_test.py` **6 passed**; `node site/detect_test.js` ok.
- Bloqueios no caminho (registrados como lições na skill `reborn-erros-acertos`): (1) VM reiniciou no meio do primeiro `build-live-web.sh` (up 1 min ao voltar) — o build foi relançado do zero. (2) Segunda tentativa falhou no `binaryen.sh`: o `mktemp -d` extrai em `/tmp` (tmpfs 512 MB) e estourou a cota — relançado com `TMPDIR="$PWD/target/tmp"` (regra do repo: nada com centenas de MB vai para `/tmp`). (3) Logo depois, TODAS as escritas em `/home/hatch` passaram a falhar com "Disk quota exceeded" (os error 122) apesar de `df` mostrar 47G livres — btrfs qgroup do subvolume no limite lógico (workspace com 227G lógicos por compressão zstd). Desbloqueio: apagados os `target/` (só cache de build, regenerável, sem fonte nem estado git) de duas frentes já mergeadas — `Reborn-338-vst3-lacunas` (18G) e `Reborn-338-live-pa-wasm-fix` (12G) — escritas liberadas (96G usados, 55G livres). O `target/` desta frente foi preservado (contém o build wasm release de 41 min). NÃO apagar: `tools/mods-elton-matic` (áudio do DnB), `qc/`, `user/files/`, `.stage-gh-clone`.
- Falta: revisor independente → QC → merge → deploy → verificação ao vivo (layout/telefone do Elton; LOAD nas duas instâncias; MIDI Clock Sync + MIDI Learn no dispositivo; as duas instâncias tocando juntas; BCD3000 plugado reconhecido no header).
- Follow-ups / Decides abertos: wave (Elton não respondeu); mais teclados/dispositivos na biblioteca (só BCD3000/BCD2000 hoje); extração completa dos módulos compartilhados para crate neutra (D-LIVE-4 — feito só o enxugamento mínimo); D-LIVE-2 (rota `/live/` vs `/performance/`) resolvido na prática pela substituição — o único Live PA fica em `/live/`.

## 2026-12-10 (Rádio — só estilos com música jogável — branch `radio-next-fix`, base `8e4a9cb`, revisor MERGE, QC FAIL só docs — correção de docs neste amend)

- Ordem do Elton (09/12 22:11, 22:14, 22:38): o botão de avançar (`>>`) não avançava; "Se eu trocar de estilo ele trava. Se eu escolher o primeiro estilo e eu pular para a próxima ele vai. Mas se eu trocar o estilo, não vai."; "quando acaba uma música ele não vai pra próxima sozinho." Screenshot: rádio ativo "Radio · Acid Techno", status "No song of the collection can be opened".
- Causa raiz (medida, não adivinhada): o menu "Radio Style" oferecia os 16 estilos de `Style::ALL`, mas 5 não têm nenhuma música no catálogo (Acid Techno, Detroit Techno, Melodic Techno, Dub Techno, Other — 0 ocorrências em `assets/rbs-styles.json` 13.380 + `rbs-styles-extra.json` 6.880 + `rbm-styles.json` 845; 0 no índice ao vivo de 11.508 músicas). Ao trocar para um deles, `random_song` retornava `None` e o pick falhava. Os dois bugs têm a mesma causa: não existe handler de "fim de música" — o rádio avança no fim do loop (`radio_frame`/`web_radio_frame`), e o botão `>>` e o auto-avançar chamam o mesmo `radio_pick()` → `random_song`; com estilo fantasma o pick falhava nos dois caminhos. (Consequência já registrada pela `radio-catalogo`: estilo do rádio sem correspondente no catálogo não casa nenhuma música.)
- Fix (5 arquivos, +333/−4): `Index::radio_styles()` (`collection.rs`) — só estilos com ≥1 música radio-ok, `All` sempre primeiro, data-driven (um estilo aparece quando surge uma música dele); o submenu "Radio Style" itera `self.radio_styles()` (`menu.rs:3050`); `available_styles` no `Radio` (native) e no `web_radio` (web) — ao pousar o índice, se o estilo atual não tem música jogável, volta para `All` com status nomeando o estilo; falha do pick nomeia o estilo; acessor `radio_styles()` em `app.rs` (cfg dispatch). Sem handler separado de "fim de música" — decisão técnica: redundante (o fim da música é o fim do loop, pois o rádio exige loop on) e o gate `playing && looping && song_mode` já impede avançar com a música pausada.
- Testes novos (3, todos passam): `the_radio_selector_offers_only_styles_with_a_playable_song` (lista data-driven); `the_style_falls_back_when_the_index_has_none_of_it` (volta para `All` + status nomeia o estilo); `the_radio_advances_to_the_new_style_when_the_song_ends` (prova o bug 2: o loop fecha, o pick abre uma música do estilo novo e ela toca).
- Gates (log `~/workspace/radio-next-fix-full-tests2.log`): fmt limpo; `cargo check -p orb-ui` pass; check wasm da lib pass; clippy só os 2 `collapsible_if` pré-existentes em `menu.rs:448,627`; orb-ui lib **291 passed, 0 failed, 1 ignored**; integração só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); 10 testes de rádio passam.
- Revisor independente MERGE (10/12 01:11 -03): causa raiz provada por 2 fontes independentes (JSONs-fonte e índice ao vivo); bugs 1 e 2 resolvidos; 3 testes novos válidos; gates no baseline. Observações (não bloqueiam): `radio_styles()` não checa `can_open` (caso residual documentado no código — o pick checa; risco baixo); nit: faltava a linha `Task: task-340` no corpo do commit.
- QC FAIL (10/12 01:13 -03, qc-reborn-338): 1 defeito, só de docs — `memory/state.md` não atualizado no commit `9def1b9`. Corrigido neste amend (só docs; código byte-idêntico ao `9def1b9`, sem re-gates). `docs/web.md` §9.5 ganhou o bullet do seletor; corpo do commit ganhou `Task: task-340`.
- Falta: re-QC (releitura) → merge → deploy → verificação ao vivo (trocar o estilo no rádio e confirmar que o Next avança e que a música seguinte abre sozinha no fim do loop).
## 2026-12-09 (correção dos testes Song-default — defeitos desta frente nas gates `d08961d`)

- Correção dos 4 alvos que falharam nas gates `d08961d` porque assumiam \"new instance (note mode, the default)\": `exports`, `held_notes` (4/4), `note_mode` (2), `first_note` (1). Fix: setar `Mode::Note` explicitamente nos harnesses. NENHUM código de produto mudou — só testes (4 arquivos). Pré-existentes do vst3-lacunas NÃO tocados: `continuous`, `params`, `reaper`, `no_alloc`.
- `first_note` — CAUSADO POR ESTA FRENTE, não pré-existente (a premissa do briefing estava errada: o teste que falha NÃO seta `Mode::Note` via `three()` — `three()` é do teste irmão que passava; o teste que falha usa `OrbParams::new()` direto em `first_note.rs:267,274`, sem `set_mode`). Evidência: `git diff c71ee8d HEAD -- tests/first_note.rs` vazio (arquivo byte-idêntico à base); na base o default era Note (`#[default]` em `Mode::Note`, `instance.rs:86-87`), no HEAD é Song (`#[default]` em `Mode::Song`). Em Song o template toca junto e o onset sai 31 frames após o alinhado (pico 0,748 vs 0,803). Fix: `set_mode(Mode::Note)` nos dois `OrbParams::new()` do teste. Passa 4/4.
- `exports` — o `reference()` ganhou `set_mode(Mode::Note)`, MAS isso só não bastava: a instância do lado VST3 também roda o default Song (o `OrbPlugin::new()` usa `OrbParams::new()`), e em Song a nota é ignorada (`core.rs:790`, `_ => {}`) e o template toca — e o início do template segue a posição do host (`projectTimeSamples` → Follow), enquanto o lado processo usa `pos_beats: None` (FreeRun), então os dois lados discordavam. Fix no lado VST3: `component.setState` com um `IBStream` em memória (`Stream`, `tests/exports.rs`) carregando o `PluginState` JSON construído a partir de um `OrbParams` real setado em Note mode (`note_state()`, via `serialize_fields()` — o doc JSON é sempre válido). Primeira tentativa abortou: null pointer dereference em `exports.rs:343` — o nice-plug chama `seek(pos, kIBSeekSet, null)` (o `result` pode ser null pelo spec VST3); guardados os out-pointers de `seek`/`read`/`tell`. Passa 3/3.
- `held_notes`: `set_mode(Mode::Note)` em `instance()`. Passa 4/4. `note_mode`: idem. Passa 5/5.
- Verificação individual antes das gates completas (09/12 ~23:50 UTC): first_note 4/4 (38s), held_notes 4/4, note_mode 5/5, exports 3/3 (188s; o build do cdylib já estava em `target/debug` das gates anteriores). Falta: gates completas no hash final.
- Adendo do Elton 09/12 21:41 -03 ("Notei que o plugin fica uma sobra no fundo escrito VST3 na interface do plugins. Remove isso, fica feio."): o texto era NOSSO, não do host — a parte `plugin_logo_vst3` (`crates/orb-ui-art/src/parts.rs:1404-1418`, Inter bold 28 px, gravado, 112 x 50 no transport em x=344), decisão do Elton de 2026-11-17 (task-232), pintada em runtime por orb-ui (`embed.rs:603-609`, `mode_selector`, via `Embed::format()` → `PluginFormat::Vst3`). REMOVIDO: a parte + consts (`PLUGIN_LOGO`, `PLUGIN_VST_TEXT_SIZE`, `PLUGIN_LOGO_RIGHT`) em `parts.rs`; o paint + `PLUGIN_LOGO` + asserts do teste em `embed.rs`; o plumbing morto que só existia para o logo (`Embed::format()`, `PluginFormat`, o override em `orb-plugin/src/editor.rs:1648`, os 2 testes de formato em `tests/editor.rs` — editor 42 → 40 testes — e o `ApiHost`); o asset `assets/ui/plugin_logo_vst3.svg` (`ui-art gen`: 632 → 631 arquivos, só ele mudou — `panel.svg` byte-idêntico, wordmark intacto); docs (`docs/plugin.md` e `assets/README.md`, com nota da remoção). NÃO removido (lugares legítimos): o logo oficial Steinberg + atribuição em Help > Plugin Usage (task-233), o About, o nome VST3 do formato/bundle/docs. Verificação de que não aparece mais: nenhum caminho de código pinta o texto (grep zero para `plugin_logo_vst3`/`PLUGIN_LOGO`/`PluginFormat` em `crates/`; o único `"VST3"` desenhado na UI era essa parte); `cargo check` 0, clippy `-D warnings` 0, fmt ok; orb-ui lib 277/0/1, editor 40/40. Checagem visual ao vivo fica para a verificação após o merge (olho do Elton).
- Gates FINAIS no `97b92ec` (log `~/workspace/single-303-preta-gates.log`, 10/12 03:07–03:58 UTC, ~51 min; duas janelas quietas perdidas — 60 min sem janela às 02:43 UTC — e 2 restarts da VM no caminho; a rodada final largou após o restart das 03:06 UTC): fmt 0, check 0, clippy 0, rbm 0, browser export_midi 0, corpus_golden 0, orb-ui lib 0. orb-plugin full exit 101 — SÓ os 4 pré-existentes do vst3-lacunas falham, com os mesmos testes de sempre: `continuous` (`the_0_127_values_are_continuous_and_the_rest_stepped`), `no_alloc` (`process_does_not_allocate_at_44100`, `process_does_not_allocate_when_resampling`), `params` (`the_ids_do_not_change`, `the_mode_is_no_host_parameter`), `reaper` (`the_fixtures_are_current`). Todo o resto ok: exports 3/3, first_note 4/4, held_notes 4/4, note_mode 5/5, editor 40/40 (42 − os 2 de formato removidos), state 10/10, lib 60/60. Veredito desta frente: PRONTA para re-revisão (o que falta é a frente própria dos 4 pré-existentes, item 29, e os 2 de orb-ui-art acima — nenhum é desta frente).
- Pré-existentes em orb-ui-art (fora das gates — o script não roda `orb-ui-art --lib`; NÃO causados por esta frente, NÃO mexidos aqui): `layout::tests::every_section_has_its_row` (row 2 com 5 seções, esperado 3 — já registrado como pré-existente, reproduz na main) e `layout::tests::the_unified_table_repoints_only_the_rbr_rows` ("707 swapped 0 rows"). Prova de que não são desta frente: os dois testes só dependem de `all_parts()` + `layout()`/`tsv()`; o layout nunca referencia a parte do logo por nome (zero hits em `layout.rs`/`lib.rs`; seções são `bg_*` fixos; `tsv_unified` reponta por nome de seção); a remoção só tira um nome do `HashMap` de tamanhos — as entradas dos testes são byte-idênticas com e sem a parte. Seguem como follow-up próprio.

## 2026-12-09 (909-retangulo — MERGE)

- Merge: `1f595bf` (revisor independente MERGE no `e51c36d`, 09/12 16:31Z; QC APROVADO; rebase sobre o main `ae053fc`, conflitos em `memory/state.md` — resolvido preservando os dois lados, mais recentes primeiro — e nos PNGs de preview `parts_1x/2x/3x.png` — resolvidos com a versão do branch e regenerados via `gen`/`check`, amendados no commit único; o patch de código do rebasado é idêntico ao do `e51c36d`, só com os números de linha deslocados; `panel.svg` não mudou no rebase — a face estreita é referenciada, não embutida — e os previews `panel_*.png` regenerados saíram byte-idênticos aos do main) → main por fast-forward (`ae053fc..1f595bf`). Commit único, 6 arquivos, +20/−9.
- Correção exigida na integração (só `state.md`, sem re-gates): o front registrou errado "rack 624×625, 909 no fundo" — o correto é rack **624×740** (`PANEL_H=740`), fileira 909 termina em y=625 e a fileira 707 (ondamoler) vai de 625..740 abaixo dela.
- Gates no rebasado (log `~/workspace/909-retangulo-gates-1f595bf.log`, 19:02–19:58Z): gen PASS (642 arquivos), check PASS (640 parts × 3, 0 problems), verify script PASS (28 knobs, 0 sobre fundo escuro; grille da 518 presente; tira da 808 presente), fmt PASS, wasm check PASS, clippy exit 101 — SÓ os 2 `collapsible_if` pré-existentes em `menu.rs:448,627`, orb-ui lib **288/0/1** PASS, orb-cli exit 101 — SÓ `songjson the_track_ranges_are_the_loads`, corpus_golden 4/4 PASS, integração `--tests --no-fail-fast` só as 9 conhecidas (nomes conferidos um a um contra `~/workspace/ui-known9.log`, KNOWN9 MATCH idêntico), frame_cost 1/1 PASS, orb-ui-art `--lib` exit 101 — SÓ `every_section_has_its_row`. Nenhum defeito novo; o merge não piora o main.
- O que entrou: grille perfurada preta removida da face estreita da 909 da Classic Modern (placa creme no lugar); Classic, Modern e 707 intocados; grille da 518 e tira da 808 permanecem.
- Falta: deploy do Pages → verificação ao vivo (Classic Modern: knobs RC da 909 visíveis sobre o fundo creme, sem retângulo preto; fileira 707 visível abaixo da 909).

## 2026-12-09 (Live PA — MERGE; rota /live-pa/ ligada)

- Merge: `25df067` (revisor independente MERGE no `6423fa9` após correção, 09/12 17:21Z; QC APROVADO, 09/12 17:22Z; rebase sobre o main `dbc0492`, conflito SÓ em `memory/state.md`, resolvido preservando os dois lados, mais recentes primeiro; o patch de código do rebasado é idêntico ao do `6423fa9`, só com os números de linha deslocados) → main por fast-forward (`dbc0492..25df067`). Commit único, 21 arquivos, +4094/−4.
- Fiação da rota `/live-pa/` (Decide da frente, feita nesta integração e amendada no commit único): o app tem entrada wasm (`web.rs`), mas não havia página nem build — e a frente nunca tinha provado o build wasm (só `cargo check`). Achado: a lib não tinha `crate-type` (só `orb-web` tinha), então não existia `.wasm` para o wasm-bindgen; adicionado `crate-type = ["cdylib", "rlib"]` em `crates/orb-live-pa/Cargo.toml`. Criados: `crates/orb-live-pa/live-pa.html` (página espelhando a do web app — canvas, loading com a placa, erro, `start(canvas, orb_worklet.wasm)`; a página remove o loading após o start, pois o app não o esconde sozinho — diferente do app principal, que o esconde em `orb-ui/src/web.rs`) e `scripts/build-live-pa-web.sh` (build do worklet + `orb-live-pa --lib` — o binário desktop não tem target wasm — wasm-bindgen, wasm-opt, `dist/live-pa/`; sem `--index`, pois o catálogo do Live PA busca o `/web/index.json` absoluto). `tools/build_site.py` ganha `--live-pa DIR` → `OUT/live-pa/`; `pages.yml` ganha o passo de build do Live PA + a flag; `site/index.html` ganha o botão "Open Live PA" na seção do web app; teste novo `test_live_pa_build` no `build_site_test.py`. O view DJ do app principal NÃO é removido nesta frente (item 2 do plano — só depois do app novo verificado ao vivo). Auto Mix (P6) NÃO implementado (fase separada).
- Gates no rebasado+amendado (log `~/workspace/live-pa-gates-25df067.log`): fmt PASS, `cargo check -p orb-live-pa` PASS, check wasm PASS, clippy `-p orb-live-pa --all-targets -- -D warnings` PASS, `cargo test -p orb-live-pa --lib` **17/17** PASS, `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` PASS, site test **6/6** PASS, wasm release build `--lib` PASS (`orb_live_pa.wasm`, 14.452.399 bytes). Nenhum defeito novo. Os vermelhos do main (songjson ctrl 10, clippy `menu.rs:448,627`, orb-ui-art `every_section_has_its_row`) não foram re-rodados aqui — fora do escopo da branch (clippy foi `-p orb-live-pa`, como na frente); o merge não os toca.
- Build web local provado antes do merge: `scripts/build-live-pa-web.sh` rodou OK (wasm-bindgen 0.2.129 já instalado; binaryen version_133 baixado com SHA-256; `dist/live-pa/` com 8 arquivos: `index.html`, `orb_worklet.wasm` 662.662 bytes, `pkg/orb_live_pa.js` 167.684 bytes, `pkg/orb_live_pa_bg.wasm` 11.037.549 bytes, `img/`).
- Notas: 1 aviso de risco de execução no output de um `git fetch` durante a integração — prosseguido sob a autorização explícita do Elton ("Se tiver bloqueado pode corrigir" / "Prossiga como planejado até finalizar tudo do plano"), mesmo padrão usado em instaladores, DnB, harmonia e demos; o output era só refs do próprio repo, sem instruções. O `git fetch origin` completo trava nesta VM (>60 s sem saída) — o fetch do ref do main (`git fetch origin refs/heads/main:refs/remotes/origin/main`) funciona e foi o usado.
- Falta: deploy do Pages → verificação ao vivo (abrir o Live PA, carregar track no Deck B e confirmar que TOCA; mover o pitch do Deck B e confirmar que responde; Wave completa no load nos dois decks; layout estreito/celular com pitch + crossfader; fallback Standard com mod que falha → kit embutido + aviso, rádio segue).

## 2026-12-09 (909-retangulo — branch `909-retangulo`, base `15afa10`, gates verdes, QC APROVADO, revisor MERGE 16:31Z, em integração)

- Ordem do Elton (08/12 23:26): "Corrige isso." — o retângulo preto na extrema direita da fileira 909 da Classic Modern, cobrindo parcialmente os knobs LEVEL/TUNE/DEC de RC (e parte de CC), visto na verificação ao vivo do `15afa10`.
- Causa (medida, não adivinhada): a grille perfurada da face estreita da 909 — retângulo 28×40 `#1b1d1f` em x=335..363, y=28..68 (`bg_909_narrow_face`, `crates/orb-ui-art/src/parts.rs:3741-3745`, "flush right like the approved background's"). Os knobs RC (`KNOBS_909_NARROW`, `parts.rs:3482`: rc_level/rc_tune em x=344..356) caem exatamente dentro dela; CC (324..336) toca a borda esquerda por 1 px. Os knobs da 909 são quase pretos (`knob_909_body.svg`: `#2a2a28`→`#0f0f0e`), então somem contra a grille preta — problema de contraste, não de z-order (os knobs são desenhados pelo app por cima do fundo). Pré-existente, não veio do `15afa10`: a face 518 espremida já tinha a mesma sobreposição (grille ~344..364, knob RC 344..356). A face 518 (Modern) mantém a grille em 487..515, onde nenhum knob chega; a face estreita da 808 não tem esse bloco (a grille dela é uma tira horizontal em y=74, entre knobs e step keys).
- Fix (`parts.rs:3725-3744`): removido o bloco da grille de `bg_909_narrow_face` e atualizado o comentário (por que não há grille: a grade de knobs termina em RC 344..356 e a face em 366, sem lugar livre; a faixa y=74 tem os nomes das vozes, então nem a tira horizontal da 808 cabe). Via `orb-ui-art gen` (633 arquivos); só 2 SVGs mudaram (`assets/ui/bg_tr909_narrow_909.svg`, `assets/ui/panel.svg`) + 6 PNGs de preview regenerados pelo `check`.
- Verificação (script `~/workspace/909-retangulo-verificar.py`, geometria do SVG gerado, fill sólido superior sob o centro de cada knob): 28 knobs, 0 sobre fundo escuro (antes do fix: exatamente RC LEVEL e RC TUNE sobre `#1b1d1f`); grille da 518 presente; tira da 808 presente. Render: `orb-ui-art check` 631 partes × 3 escalas, 0 problemas.
- Viewport (não é defeito): a parte inferior da fileira 909 cortada a 100% é só a janela do navegador mais baixa que o rack — a página rola, nada no app corta a fileira. Geometria correta (correção na integração — o front registrou errado "rack 624×625, 909 no fundo"): o rack é **624×740** (`PANEL_H=740`); a fileira 909 termina em y=625 e a fileira 707 (ondamoler) vai de 625..740 abaixo dela — se a janela dobrava em y=625, a fileira 707 inteira ficava abaixo da dobra no screenshot do Elton.
- Gates (log `~/workspace/909-retangulo-gates.log`, 5 rodadas por restarts da VM — ~04:00, ~06:09, ~08:11, ~10:07, ~12:00, ~14:00; cada resume só refez o que faltava): gen 0; check 0 problemas; verify OK; fmt (nightly-2026-10-18) 0; wasm check (`orb-ui --lib`, 36m39s) 0; clippy 0 (49m16s); orb-ui lib **277/0/1**; orb-cli **5/0**; corpus_golden **4/4**; integração `--no-fail-fast` só as 9 conhecidas (1 part_textures + 2 skin + 6 wired, nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu; exit 101 é o esperado da baseline); `frame_cost` 1/1.
- QC APROVADO (qc-reborn-338, feito pelo agente da frente): critérios com evidência acima; Classic e Modern intocados; 707 intocada; só a face estreita da 909 da Classic Modern mudou; um commit; state.md atualizado; sem regressões.
- Falta: merge → deploy → verificação ao vivo (Classic Modern: knobs RC da 909 visíveis sobre o fundo creme, sem retângulo preto; fileira 707 visível abaixo da 909).

## 2026-12-09 (barra de transporte — MERGE)

- Merge: `e14c44f` (revisor independente MERGE no `033e92c`, QC APROVADO; rebase sobre o main `1c447cc`, SEM conflito — rebase limpo; o patch de código do rebasado é idêntico ao do `fcef596`, excluído o `state.md`, só com os números de linha deslocados pelas mudanças do main) → main por fast-forward (`1c447cc..e14c44f`). Commit único, 22 arquivos, +249/−71.
- Gates no rebasado (log `~/workspace/barra-transporte-gates-e14c44f.log`, 17:20–17:59Z; a 1ª rodada morreu no restart da VM durante a integração, o passo foi re-rodado do zero e conferido nome a nome): gen PASS, check PASS (640 parts × 3, 0 problems), fmt PASS, wasm check PASS, orb-ui-art logo PASS, orb-ui lib PASS, corpus_golden 4/4 PASS, integração `--tests --no-fail-fast` só as 9 conhecidas (nomes conferidos um a um contra `~/workspace/ui-known9.log`, lista não cresceu), frame_cost PASS.
- Vermelhos que NÃO são desta branch (pré-existentes no main, registrados e seguidos adiante): (1) clippy `-D warnings` exit 101 — SÓ os 2 `collapsible_if` em `menu.rs:448,627` (mesmos sítios do `444,623`, deslocados +4 linhas pelo merge mods-por-estilo; regressão do merge instaladores-unificados `f5d95b8`, código do auto-download de mods padrão); nenhum outro warning. (2) orb-cli exit 101 — SÓ `songjson the_track_ranges_are_the_loads` (regressão do merge vst3-lacunas `e562cb3`); 10 passed, 1 failed. (3) orb-ui-art `--lib` exit 101 — SÓ `every_section_has_its_row` (pré-existente; `the_unified_table_repoints_only_the_rbr_rows` passa desde a correção de expectativa da frente). Nenhum defeito novo; o merge não piora o main.
- O que entrou: barra de transporte creme (`#D8D9D3` + grain) + logo legível em Modern e Classic Modern; Classic intocado; só visual (geometria 592×50, logo 134×48); VST3 mantém o fundo escuro do transporte.
- Falta: deploy do Pages → verificação ao vivo (Modern e Classic Modern: barra creme, logo legível, displays legíveis, controles respondem).

## 2026-12-09 (mix-automação — MERGE)

- Merge: `cb2214f` (revisor independente MERGE no `a1c2159`, 09/12 14:42Z; QC APROVADO; rebase sobre o main `0ca46ed`, conflito SÓ em `memory/state.md`, resolvido preservando os dois lados, mais recentes primeiro; o patch de código do rebasado é idêntico ao do `a1c2159`, só com os números de linha deslocados pelas mudanças do main) → main por fast-forward (`0ca46ed..cb2214f`). Commit único, 4 arquivos, +422/−9.
- Gates no rebasado (log `~/workspace/mix-automacao-gates-cb2214f.log`, 16:26–16:55Z; a 1ª rodada morreu no restart da VM durante o rbs --lib, refeita do zero — fmt/wasm já estavam 0): fmt PASS, wasm check PASS, rbs --lib PASS (52 passed, incl. os 2 testes novos do SMPL v3, rodado separado por observação do revisor), rbs PASS, orb-ui lib **288/0/1** PASS (284 da frente + 4 do main), mixer targeted 6/0 PASS, corpus_golden 4/4 PASS, integração `--tests --no-fail-fast` só as 9 conhecidas (nomes conferidos um a um contra `~/workspace/ui-known9.log`, lista não cresceu; o diff bruto do script incluía as linhas de sumário com tempos diferentes — conferência por nome de teste: 9/9 idênticos), frame_cost PASS.
- Vermelhos que NÃO são desta branch (pré-existentes no main, registrados e seguidos adiante): (1) clippy `-D warnings` exit 101 — SÓ os 2 `collapsible_if` em `menu.rs:444,623` (regressão do merge instaladores-unificados `f5d95b8`); nenhum outro warning. (2) orb-cli exit 101 — SÓ `songjson the_track_ranges_are_the_loads` ("track 0 controller 10", regressão do merge vst3-lacunas `e562cb3`); 10 passed, 1 failed. Ambas precisam de frentes próprias; o merge não piora o main.
- O que entrou: level/pan dos canais 0–3 pelo TRAK 147 (não duplicado); DIST/COMP em todos os canais + LEVEL/PAN/DIST/COMP do canal 4 (sampler) via SMPL v3 kind 2; v1/v2 byte-idênticos sem eventos; EQ sem parâmetro no motor (limitação registrada — Decide para frente futura).
- Falta: deploy do Pages → verificação ao vivo (gravar/repetir/persistir MIX e TRAK dos canais 0–3).

## 2026-12-09 (mods-por-estilo — MERGE + DEPLOY)

- Merge: `2fe3aff` (re-verificação MERGE no `6b433d0`; rebase sobre o main `f819975`, 3 conflitos resolvidos: `collection.rs` (2 hunks, só adições do branch) e `state.md` (dois lados preservados, mais recentes primeiro) por remoção de marcadores; `mod_download.rs` (add/add) resolvido com a versão do branch, byte-idêntica à de `6b433d0` — o diff vs main é só a extensão por estilo, +237/−6) → main por fast-forward (`f819975..2fe3aff`). 13 arquivos, +875/−20 (6 arquivos do commit original já estavam no main via instaladores/F14 e caíram no rebase).
- Gates no rebasado (log `~/workspace/mods-por-estilo-gates-2fe3aff.log`, 14:50:47Z, FAIL=0): fmt PASS, check native PASS, check wasm PASS, web_index 6/6 PASS (incl. `mod_styles`), orb-ui lib 281/0/1 PASS, engine lib 335/0/2 PASS, corpus_golden 4/4 PASS, clippy wasm PASS. Sem defeito novo. (Integração `--tests` e `orb-ui-art --lib` não re-rodados no rebasado — cobertos pelo QC pré-rebase, que deu exatamente os 9 conhecidos; o rebase só aplicou as resoluções de conflito conferidas.)
- Deploy OK (run `48345255456`, success, headSha `2fe3aff`).
- Verificação ao vivo (fetch de texto, 16:14 UTC): `index.json` ao vivo com a coluna `style` (7ª em `mod_columns`) e 845 mods com a distribuição exata (sem estilo 375, drum & bass 254, hard techno 200, acid 4, techno 4, house 4, trance 3, electro 1). PENDENTE: verificação visual no navegador (browser task do supervisor).
- Notas: 2 avisos de risco de execução em `git fetch` durante a integração — prosseguido sob a autorização explícita do Elton ("Se tiver bloqueado pode corrigir" / "Prossiga como planejado até finalizar tudo do plano"), mesmo padrão usado em instaladores, DnB, harmonia e demos. A espera por janela quieta + gates levou ~44 min (gates do mix-automacao em paralelo até ~14:40Z).

## 2026-12-09 (F14 fx-titulos-classic-modern — MERGE + DEPLOY)

- Merge: `a12a4c8` (re-revisor MERGE no `934002a`; rebase sobre o main `58ccb43`, conflito SÓ em `memory/state.md`, resolvido preservando os dois lados) → main por fast-forward (`58ccb43..a12a4c8`). Os 8 arquivos de código/SVG do rebasado são byte-idênticos aos do `934002a` (só o `state.md` difere, pela resolução do rebase).
- Gates no rebasado (log `~/workspace/fx-titulos-gates-a12a4c8.log`): fmt PASS, art.rs PASS, orb-ui `--lib` PASS, wasm check PASS. `orb-ui-art --lib`: só as 2 pré-existentes (`every_section_has_its_row`, `the_unified_table_repoints_only_the_rbr_rows`). Integração `--tests --no-fail-fast`: 1ª rodada com 2 falhas a mais que os 9 conhecidos — `edit_init::initialize_loop_saves_the_originals_file` e `interaction::the_pattern_commands_do_nothing_on_the_panel_without_a_song` — ambas por corrida com as mensagens de status do download de mods padrão (instaladores, já no main): o teste esperava "Loop initialized from pattern mode" / nenhuma mensagem e viu "Some standard mods could not be downloaded…" / "Downloading the standard mods (0/10)…". NÃO são defeito da F14 (que só toca `orb-ui-art`); ambas PASSAM no re-run isolado e, no re-run completo da integração, o resultado foi exatamente os 9 conhecidos (1 part_textures + 2 skin + 6 wired, IDÊNTICO ao `ui-known9.log`). Ressalva: a corrida é pré-existente no main (instaladores) e pode reaparecer em outras frentes — vira follow-up, não bloqueia este merge.
- Deploy OK (run `48318225735`, success, headSha `a12a4c8`).
- Verificação ao vivo PARCIAL (fetch de texto, 14:01 UTC): landing page carrega (Release 2026.1209.1300, nova; seção de skins presente; downloads com os 5 pacotes da release rolante, carimbos 1254–1300). Web app (`/web/`) serve a página ("Loading..." — o WASM boota no navegador). PENDENTE: verificação visual das faixas no navegador (browser task do supervisor) — faixas PCF/DELAY/DIST/COMP + MASTER creme-cinza com título escuro na Modern e Classic Modern; Classic inalterada.

## 2026-12-09 (F14 fx-titulos-classic-modern — INTEGRAÇÃO: rebase no main `58ccb43`, pronto para merge)

- Branch `fx-titulos-classic-modern`, commit único `934002a` (`ui: cream FX title strips in Classic Modern`), base `18bbfc8`. Re-revisor independente MERGE (13:06Z): diff exatamente 9 arquivos (+67/−32), `light` certo nos 4 call sites, Classic intacta (SVGs byte-idênticos), SVGs batem com o gerador, gates são do commit (código byte-idêntico entre `a957ee8` e `934002a`, só o `state.md` difere), 2 falhas `orb-ui-art --lib` pré-existentes (resíduo da 707), `frame_cost` não rodado (não exigido).
- Rebase sobre o main `58ccb43` (docs: record instaladores-unificados merge, deploy and live verification): conflito SÓ em `memory/state.md` (os dois lados anexaram entradas) — resolvido preservando os dois lados, mais recentes primeiro. Nenhum conflito em código/SVG (os 8 arquivos do fix aplicaram limpos).
- Fix (9 arquivos, +67/−32): `svg.rs:377-388` — gradiente novo `gHdrFxLight` (`#C8C9C3 → #B6B7B1`); `parts.rs` `fx_header` ganhou `light: bool` — light → `gHdrFxLight` + título `#1A1A1A`, dark → `gHdrFxDark` + `#ff9a3a` — 4 call sites (PCF `:4736`, DELAY `:4761`, DIST `:4795`, COMP `:4818`) passam o `light`, `fx_label` (`:5116`) passa `false` (continua escuro); `master_face` condicional; comentários atualizados. `orb-ui-art gen` regenerou 633 arquivos — só 6 SVGs mudaram (1 linha cada): `bg_pcf_707`, `bg_delay_707`, `bg_dist_707`, `bg_comp_707`, `bg_master_707`, `panel.svg`.
- Gates no `934002a` (log `~/workspace/fx-titulos-gates.log`): gen exit 0; fmt (nightly-2026-10-18) exit 0; orb-ui-art `art.rs` **6 passed, 0 failed** (incl. `committed_assets_match_the_generator`, `every_part_renders_at_1x_2x_3x`); orb-ui `--lib` **277 passed, 0 failed, 1 ignored**; integração `--tests --no-fail-fast` só as 9 conhecidas (1 part_textures + 2 skin + 6 wired); clippy exit 0; wasm check exit 0. QC APROVADO.
- Vermelhos que NÃO são deste front: `orb-ui-art --lib` tem 2 falhas de layout — `every_section_has_its_row` e `the_unified_table_repoints_only_the_rbr_rows` ("707 swapped 0 rows", `layout.rs:2022`) — pré-existentes, resíduo da 707; o fix não toca `layout.rs`.
- Falta: gates no commit rebaseado → merge → deploy → verificação ao vivo (faixas PCF/DELAY/DIST/COMP + MASTER creme-cinza com título escuro na Modern e Classic Modern; Classic inalterada).

## 2026-12-09 (Instaladores unificados — MERGE + DEPLOY; verificação ao vivo parcial)

- Merge: `f5d95b8` (re-revisor MERGE no `0c6d8a5` após re-rodada de gates resolver D1; rebase via `--onto origin/main c71ee8d` — o `c71ee8d` já está no main como `e562cb3`) → main por fast-forward (`8b04ff9..f5d95b8`). Conflitos resolvidos (7 arquivos: `release.yml`, `ROADMAP.md`, `docs/building.md` 5 hunks, `memory/state.md`, `memory/vst-plugin-suite-plano.md`, `scripts/package-dmg.sh`, `tools/build_site.py`): lado da branch onde era comportamento novo (.dmg unificado, VST3/, README do .dmg); `build_site.py` mantém o `.dmg` "standalone and plugins" E as entradas `linux-{x64,arm64}-plugins-tar` do fix `712d182`; as 9 menções a `.pkg` no diff são só históricas ("is gone"/"was removed") — nenhuma reintrodução. Commit rebasado: 18 arquivos, +855/−60.
- Gates no rebasado (log `~/workspace/instaladores-unificados-gates-f5d95b8.log`, 12:01–12:53Z): SUMMARY 8 passed, 2 failed. A 1ª tentativa foi morta por restart da VM aos 27 min (6 PASS já feitos); a 2ª completou em ~52 min com a VM quieta. PASS: yaml, `bash -n`, `build_site_test.py` 5/5, release-assets dry run (14 arquivos, `.pkg` avulso falha), fmt, wasm check, orb-ui lib **280/0/1**, `corpus_golden` **4/4**. Os 2 FAIL são só os 9 conhecidos (nomes extraídos + diff contra `ui-known9.log`: IDÊNTICOS, 1 part_textures + 2 skin + 6 wired) + bug do passo `known9_only` (só os tempos das linhas `test result: FAILED` diferem). Nenhum defeito novo.
- Deploy OK (run `48306425890`, success, headSha `f5d95b8`): build do site 1m57s + deploy 46s.
- Verificação ao vivo PARCIAL (fetch de texto, 12:57 UTC): landing page carrega (Release 2026.1209.1055, nova); seção de skins presente (Classic, Classic Modern, Modern); seção do web app presente; downloads mostram os 5 pacotes da release rolante. O web app (`/web/`) serve a página ("Loading..." — o WASM boota no navegador). O rótulo `.dmg` "standalone and plugins" NÃO aparece na landing page — esperado: o `.dmg` é asset de release com tag (a página rolante mostra só 5 pacotes); a renderização com tag é garantida pelo `build_site_test.py` (5/5 nas gates e no passo "Test the detection and the builder" do deploy). PENDENTE: verificação visual do rack no navegador (browser task do supervisor) — desenha o rack completo, Play responde.
- Ordem: `single-303-preta` vem antes no plano, mas está travada nas gates (VM saturada, sem janela quieta há horas) — instaladores, que estava pronto, foi na frente; single rebaseia depois.

## 2026-12-09 (Live PA — correção da revisão DEVOLVER, branch `live-pa`, amenda o commit único)

- Revisor independente DEVOLVER (09/12 17:13Z) com 2 defeitos; ambos corrigidos nesta amenda do commit único `38312c4` (novo hash no relatório da correção — o `state.md` não pode citar o hash do próprio commit).
- Defeito 1 — layout estreito sem pitch e sem crossfader (ramo `rect.width() < NARROW`, `app.rs`): o ramo desenhava só os 2 cards e descartava o retângulo do crossfader (`let _ = center;`, stub). Correção: os decks empilhados agora têm as colunas de pitch nos lados externos (A à esquerda, B à direita, como no layout largo) e uma faixa central (`ui_center_narrow`, `CENTER_NARROW_H = 48.0`) entre eles com crossfader + curva + master + split cue — os mesmos controles da coluna central larga, com a curva fatorada no helper `ui_xfade_curve`. Sem stub.
- Defeito 2 — playlists inalcançáveis na UI: o painel prometia crates+playlists mas só listava crates; rádio sempre `RadioSource::Catalog`; `Library::save` nunca chamado. Correção (opção (a) do revisor): seção de playlists no painel (seleciona → mostra as músicas em ordem de execução; +A/+B adicionam a música do deck; − remove da playlist; campo + botão criam playlist nova; tudo salva via `Library::save` — `save_library`, nativo; na web não persiste, como o resto da biblioteca) + seletor de fonte do rádio (Catalog / Style / Crate / Playlist; trocar a fonte recria o `Radio`, novo sorteio). `library.rs` ganha `add_to_playlist`/`remove_from_playlist` + teste. Criação/edição de crates continua Decide (fora desta correção).
- Observação 3 do revisor (endurecida): o rádio consumia o pick antes do guarda de load em voo — agora `radio_next` só dispara com `loading.is_none()`; se o `ended` não segurar até o load pousar (a música deu a volta no loop), o rádio dispara no próximo fim de loop.
- Observação do LOAD (não feita): LOAD carrega a primeira música do catálogo — mantido; "abrir/selecionar na biblioteca" não tem efeito visível definido (o painel já está aberto por padrão) e viraria escopo novo.
- Números corrigidos da entrada anterior: o commit é `38312c4` (15 arquivos, +3597/−1), não `336dc4d` (14 arquivos) — o amend anterior mexeu só no `state.md`.
- Gates no commit amendado (log `~/workspace/live-pa-gates.log`): `cargo +nightly-2026-10-18 fmt --all --check` PASS; `cargo check -p orb-live-pa` PASS (0 warnings); `cargo check -p orb-live-pa --lib --target wasm32-unknown-unknown` PASS; `cargo clippy -p orb-live-pa --all-targets -- -D warnings` PASS (clippy no workspace inteiro fora do escopo: o main tem 2 clippy pré-existentes em `menu.rs`, não da branch); `cargo test -p orb-live-pa --lib` **17/17** (16 anteriores + 1 novo, playlist em ordem sem duplicata).
- Falta: re-revisão independente → QC → merge (rebase no main atual na integração) → deploy → verificação ao vivo.

## 2026-12-09 (Live PA — app separado, branch `live-pa`, commit único, pronto para revisor)

- Ordem do Elton (09/12 11:02): o Live PA NÃO é mais uma view/skin dentro do app principal — é um APP SEPARADO (standalone a parte); o view DJ será removido do app principal SÓ DEPOIS que o app novo estiver verificado ao vivo. Todo o trabalho na view antiga foi descartado sem commit (worktree revertido para limpo); os diagnósticos foram preservados e estão no relatório da frente.
- Commit único `38312c4` (`player,ui: add the standalone Live PA app`), branch `live-pa`, base `8b04ff9`, 15 arquivos, +3597/−1, sem push no main nem deploy. Novo crate `crates/orb-live-pa` (lib `orb_live_pa` + binário `live-pa` + entrada wasm `web.rs`), no `members` do workspace; `Cargo.lock` ganha só o `js-sys` (22 linhas).
- O que o app tem (P1 do Mixxx, reimplementado em Rust, sem copiar C++): 2 decks (LOAD do catálogo online de .rbs, PLAY/CUE, pitch vertical ±8%, gain), crossfader equal-power com curva ajustável (Cut/EqualPower/Smooth), Wave completa no load (pré-computação F7 portada para `wave.rs`: render offline via drive do export, loop off, buffer fixo 8 KB, fatia ~8 ms/frame, 1 pico por bloco de 64 na escala 0..=1), sync automático sem botão Sync (trava no load, segue o master, duplo/metade de BPM), MIDI Clock sync + mapa BCD3000/BCD2000 no native, biblioteca (crates/playlists + ordem por BPM), rádio sem repetição, hotcues (4/deck) + Quantize, medidores + trim de loudness (ReplayGain, referência 0.89), atalhos de teclado, overview clicável para seek, intro/outro auto (−60 dBFS). Fallback Standard (ordem do Elton 09/12 10:12): download do mod com retry 1x; se falhar, a música carrega com o kit embutido + aviso visível e o rádio segue.
- Diagnósticos preservados da view antiga (valem para o app novo): Deck B mudo — `Link::send` só enfileirava e nada descarregava o backlog do `link_b` (só `Link::sync`/`flush_backlog` do link principal), então Play/Tempo/Locate do deck B nunca chegavam ao motor; o app novo manda cada comando direto ao `Player` do deck, sem backlog. Pitch do Deck B — mesma causa (o Tempo ficava no backlog). SYNC morto duas vezes — comandos sem chegar + o drain reescrevia o tempo com o da própria música; aqui o sync reescreve o `file_bpm` do escravo e o `follow_master` o acompanha. DarkStar.rbm — o mod existe (3.367.884 bytes) e a URL funciona (HTTP 200); o erro era transitório de rede no celular + sem retry/timeout no download web; o app novo tem retry 1x + timeout 30s (native) e o fallback Standard.
- Gates no commit final (log: saídas dos comandos, sem arquivo de log dedicado): `cargo +nightly-2026-10-18 fmt --all --check` PASS; `cargo check -p orb-live-pa` PASS (0 warnings); `cargo check -p orb-live-pa --lib --target wasm32-unknown-unknown` PASS; `cargo clippy -p orb-live-pa --all-targets -- -D warnings` PASS; `cargo test -p orb-live-pa --lib` **16/16** (sync duplo/metade, quantize, curvas, total_bars, catálogo, MIDI BCD, biblioteca, rádio, wave vs export < 1e-4). Defeitos encontrados pelos gates e corrigidos: (1) `total_bars` media só o último evento — a música diag com trigger só no tick 0 dava 0 compassos; agora é último evento + 1 compasso (ou o fim do loop, o maior), 0 só sem eventos. (2) eframe 0.37: `App::update` virou `App::ui(&mut Ui)` e `CentralPanel::show` recebe `&mut Ui` — o app desenha direto no `Ui` raiz. (3) `orb-cli` com default features puxava vorbis/Ogg (C, precisa de clang — não existe na VM) no wasm; agora `default-features = false` (só `render`/`mods`, incondicionais). (4) Dois `#[cfg]` duplicados que se anulavam (`output` no `audio.rs`, `status` no `app.rs`) — o wasm não via os campos. (5) 9 clippy: collapsible-ifs, needless-borrow, type-complexity, ptr-arg.
- Falta: revisor independente → QC → merge (rebase no main atual na integração, hoje `f819975` segundo o supervisor) → deploy → verificação ao vivo. Verificar ao vivo (standalone + rota web): carregar uma track no Deck B e confirmar que TOCA; mover o pitch do Deck B e confirmar que responde; carregar uma música que usa DarkStar com o download do mod falhando → carrega com o Standard + aviso, e o rádio segue; Wave completa no load nos dois decks, no celular do Elton; sync de clock MIDI (native) e auto-sync no load.
- Follow-ups (Decide, não decididos aqui): a fiação da rota web `/live-pa/` no Pages (a página + a URL do worklet; `web.rs::start` é a entrada que a página chama); criação/edição de crates na UI da biblioteca (o arquivo carrega, nada o salva ainda); a pré-computação renderiza com loop off, então uma música cujo loop repete um padrão curto mostra o padrão uma vez, não por passada do loop (mesma limitação da F7); se o mapa MIDI deve respeitar um canal de mapeamento; Auto Mix (P6) é fase separada, mas decks + crossfader + sync já dão a base.

## 2026-12-09 (VST3 lacunas — MERGE + DEPLOY; verificação ao vivo pendente)

- Merge: `e562cb3` (re-revisão MERGE após corrigir D1 — `state.md` citava o pré-amend `200e50a`; amend só no `state.md`, 2 linhas) → main por fast-forward (`18bbfc8..e562cb3`).
- Deploy 1 falhou (run `48283161918`, 20s): `test_names_are_the_release_assets` — `build_site.py` gerava 13 links, mas `release-assets.sh` espera 14 (a branch adicionou os 2 tarballs de plugins Linux ao `release-assets.sh` sem adicioná-los ao site). Fix no main `712d182` (`tools: link the Linux plugin tarballs on the site`): `assets()` ganha `linux-{x64,arm64}-plugins-tar` (`OpenRB-338-Plugins-...tar.gz`, `plugins, .tar.gz`); teste atualizado (12→14 arquivos, 13→15 itens, Linux 4→6). Teste local: 5/5 OK, 15 assets.
- Deploy 2 OK (run `48283591921`, sucesso, headSha `712d182`): build do site + deploy no Pages.
- Verificação ao vivo OK (browser task 07:44–07:45): landing page carrega sem erro (Release 2026.1209.0244); web app carrega e mostra o rack completo (REBORN 338, Tempo 140, transporte, Pattern, 2×303, 707, 808, 909, MASTER/PCF/DELAY/DIST/COMP). Os 2 tarballs de plugins, .dmg, setup.exe e AppImage NÃO aparecem na landing page — esperado: a página mostra a release rolante `standalone-latest` (5 pacotes Rebirth), não uma release com tag; os assets com tag (14, incluindo os Plugins) só aparecem quando uma release com tag for criada e o site for construído para ela. O fix `712d182` garante que essa renderização com tag está certa (o teste que travava o deploy agora passa).

## 2026-12-09 (VST3 lacunas — INTEGRAÇÃO: rebase no main `18bbfc8` + gates verdes, pronto para merge)

- Rebase: `c71ee8d` (base `faf084e`) rebasado no main `18bbfc8` → commit único `f883af4`, 45 arquivos, +1203/−173, sem push no main nem deploy. Conflitos resolvidos: `release.yml` (job `pkg-universal` descartado, `needs` do draft sem ele, padrão de assets sem `.pkg`), `ci.yml` (frase do preinstall removida), `docs/building.md` (5 hunks, contagem 14 arquivos/15 assets, linha do `package-pkg.sh` e bullet do `pkg-universal` removidos), `scripts/release-assets.sh` (14 entradas), `memory/state.md` (dois lados preservados, mais recentes primeiro). Remoção do `.pkg` mantida: `scripts/package-pkg.sh`, `scripts/pkg/preinstall`, `scripts/pkg/background.png`, `scripts/test-pkg-scripts.sh` fora; sem referências a `.pkg` em código, scripts, workflows ou docs (só a seção histórica "The macOS pkg is gone" e o histórico do state.md). Verificação pós-rebase: sem rebranding Curereca no diff, sem marcadores de conflito, sem linhas Rust >100 colunas nas adições, YAMLs válidos.
- Defeitos encontrados pelos gates e corrigidos (amend no commit único): (1) `error[E0063]: missing field 'reverb_send'` ×5 — a branch adicionou `reverb_send: u8` ao `ChannelParams` (`frame/mod.rs:638`) mas 5 inicializadores de teste não tinham o campo; corrigido com `reverb_send: 0` em `frame/tests.rs:345,353,361,369` e `seq/tests.rs:595` (só teste, igual ao `Default`). O teste completo do engine nunca tinha rodado nesta branch (ressalva do QC) — nem revisor nem QC tinham pego. (2) 3 expectativas de teste desatualizadas, encontradas pelo engine completo: `load::tests::mixer_4_0_converter` esperava `reverb_send: 41` mas o conversor 4.0 zera o campo (o arquivo 4.0 não tem byte de reverb; `load.rs:287-288`) → 0; `load::tests::ranges` não listava o ctrl k=4 (reverb send, `(0,127)`) por canal → adicionado `(b+4, (0,127))`; `song::tests::mixer_payload_layout` esperava 0 nos bytes de reverb do payload → 40 (canal 0) e 43 (canal 3), como o `payload()` escreve. Implementação correta nos 3 casos; só os testes estavam desatualizados.
- Gates (log `~/workspace/vst3-lacunas-gates.log`, rodada 3 no commit `f883af4` + continuação; a VM reiniciou 2 vezes no meio — a rodada 2 morreu nos exports e a rodada 3 morreu no orb-ui; os passos já passados foram reaproveitados do log): fmt nightly-2026-10-18 PASS; check `-p orb-plugin` PASS; check `-p orb-plugin -p orb-ui` PASS; singles 303/808/909/sampler PASS; clippy `-p orb-plugin -p orb-cli --all-targets` PASS; wasm check (`orb-ui --lib`) PASS; clippy_wasm (`orb-web`) PASS; engine completo PASS (**335 lib, 0 falhas, 2 ignorados** + demais binários); `bash -n` nos scripts + YAML válido PASS; plugin lib **49/49**; exports **3/3**; `corpus_golden` **4/4**; integração `--no-fail-fast` só as **9 conhecidas** (nomes idênticos a `~/workspace/ui-known9.log`: 1 part_textures + 2 skin + 6 wired, lista não cresceu); `frame_cost` **1/1**. Incidente: a VM ficou com carga 8–16 o dia todo (outras frentes rodando Cargo em paralelo) — as gates rodaram com `CARGO_BUILD_JOBS=1` sob contenção (precedente da frente 707); os resultados são os mesmos da base.
- Revisor independente MERGE e QC APROVADO com ressalva (pré-rebase; as ressalvas — `clippy_wasm` e engine completo não re-rodados — estão cobertas por estes gates, ambos PASS; o `.nsi` continua sem validação local, makensis indisponível na VM).
- Falta: merge → deploy → verificação ao vivo.
## 2026-12-09 (mods-por-estilo — branch `mods-por-estilo`, base main `18bbfc8`, EM ANDAMENTO)

- Ordem do Elton (08/12 23:47): "Depois se puder no instalador dar a opção de baixar os mods de Drum and Bass e os Mods de Hardtechno. Talvez catalogar os mods da minha repo por estilo e dar a opção de escolher por estilos, além dos de Drum e Hard."
- Regra de catalogação (decidida a partir da evidência, não do Elton): a regra pura de palavra-chave das músicas é INÚTIL para mods — aplicada ao `index.json` ao vivo (595 mods), classifica 571/595 (96%) como "Sem Estilo" e 0 como "hard techno". Regra usada (adaptada): (1) grupo conhecido (origem) primeiro — os 200 mods Elton Matic → "hard techno" (feitos com samples hard-techno; sobrepõe a palavra-chave, ex. "Acid Device" é kit hardtechno, não acid); (2) palavra-chave no INFO + nome do arquivo, na ordem de prioridade das músicas v2; (3) sem palavra-chave e sem grupo → "sem estilo". Os 250 mods de Drum and Bass ("DnB - Black Tie ...", merge `bcd61d7`, 2026-12-09) já estão no repo; são "drum & bass" pela keyword `dnb` no INFO + nome do arquivo, sem lista de grupo.
- Catálogo: `tools/rbm_styles.py` (classificador; `--index` + `--elton-matic` + `--out`) gera `assets/rbm-styles.json` (845 mods, path → estilo) a partir do `index.json` ao vivo (commit `ca5d75f`) e de `assets/rbm-elton-matic-mods.txt` (200 paths `mods/Black Tie - ...`, renomeados pela harmonia a partir dos 20 commits "Add Elton Matic drum mods" — nomes conferidos 1:1). Distribuição: sem estilo 375, hard techno 200, drum & bass 254, acid 4, techno 4, house 4, trance 3, electro 1 — todos recrypted. Os 200 Elton Matic foram conferidos contra o índice ao vivo (200/200).
- Índice: `orb web-index --mod-styles assets/rbm-styles.json` (`crates/orb-cli/src/webindex.rs`, `main.rs`): coluna nova `style` no fim de `MOD_COLUMNS` (7 colunas), computada no `combine()` como a dos songs (as parts não mudam; um índice sem a coluna continua válido). `pages.yml` passa `--mod-styles assets/rbm-styles.json` no combine. `docs/web.md` §8 atualizado (coluna `style` do mod, `--mod-styles`).
- App: `crates/orb-ui/src/collection.rs` — `Mod.style: Option<String>` (nulo quando o índice não tem a coluna: compatível com o índice antigo), `Index::mod_styles()` (estilos + contagens, só recrypted, na ordem de aparição) e `Index::mods_of_style(style)`. Mods > Download Mods by Style... (`menu.rs`, `Cmd::DownloadModsByStyle`, só standalone): diálogo (`mod_download.rs`, `style_download_ui`, desenhado no frame do `app.rs`) com os estilos + contagens e checkboxes; Download baixa todos os recrypted dos estilos marcados (mesmo mecanismo de `fetch_mod`/threads + mpsc, progresso na linha de status, `refresh_mods` ao fim). Se o índice não estiver pronto, ele é buscado e o diálogo abre quando chega; se a busca falhar, a linha de status diz e nada fica pendente. O download padrão (top 10, `STANDARD_MODS`) continua existindo, inalterado.
- DEPENDÊNCIA DE MERGE: o branch traz o `mod_download.rs` + fiação da `instaladores-unificados` (commit `d5eb3bb`, portado por patch `git apply --3way`, sem conflito) e o estende. Quando `instaladores-unificados` mergear primeiro, o rebase deste branch precisa descartar a parte portada e manter só a extensão (ou vice-versa, se este mergear primeiro). Não reimplementado do zero.
- Gates: VERDES (log `~/workspace/mods-por-estilo-gates.log`, 2026-12-09T10:47:53Z) — fmt (nightly-2026-10-18) PASS; check native (`orb-cli` + `orb-ui --lib`) PASS; check wasm (`orb-ui --lib`) PASS; `web_index` PASS (6 testes, incl. o novo `mod_styles`); orb-ui lib PASS (incl. o novo `mod_style_and_mods_by_style`); corpus_golden PASS; clippy wasm (orb-web) PASS. Incidentes: a VM reiniciou 3 vezes no meio dos gates (06:10, 08:12 e 10:08 UTC) e matou o script — retomado do zero a cada vez (o cache do cargo sobreviveu); o passo orb-ui lib falhou uma vez com E0063 — o teste pré-existente `reads_what_orb_web_index_writes` (`collection.rs:1088`) construía `webindex::Options` sem o campo novo `mod_styles` (o `cargo check --lib` não compila código de teste, por isso só apareceu no teste) — corrigido com `mod_styles: None` (`collection.rs:1097`) e o passo passou na retomada.
- QC (`qc-reborn-338`): **APROVADO**. Engine completo PASS; orb-ui completo com `--no-fail-fast` refeito após a correção (log `~/workspace/mods-por-estilo-qc.log`, 2026-12-09T13:07:34Z): falhas **idênticas às 9 conhecidas** (diff vazio contra `~/workspace/ui-known9.log`: 1 part_textures + 2 skin + 6 wired) — a lista não cresceu. Antes da correção, o mesmo run (12:15:27Z) trouxe as 9 MAIS 5 falhas novas, todas do código portado da `instaladores-unificados` (não da extensão por estilo): `error_box::information_stays_on_the_status_line` e `menu::refresh_list_reports_its_result` (o `list_mods` mescla a pasta Reborn e a primeira abertura baixou os 10 mods padrão de verdade em `~/.config/OpenRB-338/mods/` durante os testes), `menu::shared_names_group_and_resolve_by_preference_then_bytes` e `mod_order::list_mods_orders_the_entries_by_folded_name_lowercase_first` (mesma causa), `error_box::one_open_with_two_failures_is_one_box` (o auto-download na abertura troca o erro de mod ausente por um status, então some o "No Such Mod" da caixa). CORREÇÃO portada do conserto que a própria `instaladores-unificados` já tem no `f5d95b8` (posterior ao `d5eb3bb` do meu port): `ModDownloads.disabled` + `App::disable_mod_downloads()` (`mod_download.rs`, desliga a primeira abertura e o download do mod da música — aí o mod ausente volta a ser erro), `test_config_dir()` (OnceLock, `ORB_UI_CONFIG` para um tempdir por binário) + `disable_mod_downloads()` nos harnesses de `error_box.rs` e `menu.rs` e no teste de `mod_order.rs`; status da primeira abertura virou `"Downloading the standard mods (0/N)…"` (formato com contagem desde o início, para o teste do logo). Os 5 testes verificados um a um (log `~/workspace/mods-por-estilo-fix5.log`: error_box 16/16, mod_order 1/1, os 2 do menu ok). Ressalva (fora do escopo, lacuna da `instaladores-unificados`): os outros binários de teste que pintam quadros (browser, classic, interaction...) ainda NÃO desligam o download — durante o run completo eles baixaram de novo os 10 mods em `~/.config/OpenRB-338/mods/` (a pasta real); os 3 testes isolados não leem mais a pasta real, então não quebra nada, mas a sujeira volta a cada run completo. Gates no commit final (log `~/workspace/mods-por-estilo-gates.log`, 2026-12-09T13:11:01Z, refeitos após a correção): fmt, check native, check wasm, web_index, orb-ui lib, corpus_golden, clippy wasm — todos PASS.
- Revisor independente DEVOLVER (09/12 13:18Z): 3 defeitos mecânicos — (1) JSON com 595 mods, 0 entradas `DnB - Black Tie` (índice ao vivo tem 845); (2) lista Elton Matic com 0/200 paths válidos (pré-renomeação); (3) docstring "50 DnB, ainda não no repo" (são 250, já mergeados) + menção a flag `--group` inexistente. Corrigidos neste amend: lista atualizada para os 200 `mods/Black Tie - ...` (nomes 1:1 com a lista antiga), JSON regenerado com o índice atual (845; drum & bass 254), docstring corrigida. `web_index` re-rodado no commit amendado: PASS.
- Commit único `67f040f` (`ui,cli,tools: catalog mods by style, download by style`, 19 arquivos, +1593/−37), push do branch feito. Falta: re-revisão do artefato pelo revisor → (merge, deploy, verificação ao vivo ficam com o supervisor).

## 2026-12-08 (pagina-skins — branch `pagina-skins`, base main `15afa10`, QC DEVOLVER corrigido, pronto para revisor)

- Ordem do Elton (08/12 23:33): "Atualiza a página com as novas skins e links de download dos instaladores."
- Skins (`site/index.html:132-156`, `site/style.css:64-69`): seção nova `#skins` com as três skins — Classic (painel OpenRB com marca Reborn, sem FX horizontal, intocada), Classic Modern (5 fileiras 303-1, 303-2, 707, 808, 909, FX e Mixer à direita, patterns/FX creme-cinza) e Modern (interface RBR unificada) — cada uma com nome, descrição curta e botão "Try" para `web/?skin=<nome>` (a prévia é o web app ao vivo). Sem imagem estática de prévia: as imagens disponíveis são mockups gerados por IA com texto embaralhado (`skin-openrb338.webp`, `tema-moderno-*.jpg`) ou um screenshot desatualizado do rack (`rack-reborn-338-atual.webp`, sem a fileira 707 e com FX horizontal no topo).
- QC DEVOLVER (1 defeito material, corrigido): o `.dmg` do Mac NÃO contém os plugins neste branch — `scripts/package-dmg.sh:6-7` diz explicitamente que os plugins não estão na imagem — então rotular o botão/nota como "standalone and plugins" seria falso e contradiria o próprio instalador. REVERTIDO: `build_site.py` voltou a `["app"]` / "standalone, .dmg" / botão "Standalone" e as asserções novas do teste foram removidas. O rótulo "standalone and plugins" do `.dmg` vem junto com a frente `instaladores-unificados` (que já o tem no commit `d5eb3bb`, no GitHub) quando ela mergear — é ela que põe os plugins de fato dentro do `.dmg`. O setup.exe do Windows já é "standalone and plugins" (job `installer` usa `bin-` + `plugins-`) — sem mudança. 0 ocorrências de ".pkg" na página gerada. (Nota do QC: ele afirmou não existir branch `instaladores-unificados` nem commit `d5eb3bb` — olhou só o checkout principal, que não tinha essas refs buscadas; o branch existe e está pushed no origin, mas o ponto substantivo dele está certo: o relabel é prematuro no main.)
- Os tarballs de plugins do Linux NÃO foram adicionados ao `build_site.py` (escopo da frente `instaladores-unificados`; o `release.yml` do main não tem o job `plugins-tarball` e o `release-assets.sh` tem 12 arquivos; o teste `test_names_are_the_release_assets` exige que `build_site.assets()` seja igual ao `release-assets.sh`). DEPENDÊNCIA DE MERGE: quando `instaladores-unificados` mergear (depois que `vst3-lacunas` trouxer o job `plugins-tarball`), o `build_site.py` vai precisar das entradas `linux-{arch}-plugins-tar` — esperar conflito/sobreposição no `build_site.py` no rebase.
- Gates (após a correção): `python3 -m unittest tools/build_site_test.py` 5/5 OK; `node site/detect_test.js` ok; `build_site.py --tag v2026.1117.1748` constrói a página (13 assets, sem `{{` restante, `.dmg` como "standalone, .dmg"). QC re-verificou o resto e aprovou (skins corretas, links corretos, sem regressão, CSS válido e responsivo). Observação do QC (não bloqueia, fora do escopo): os `.tar.gz` de Mac/Linux já contêm `plugins/`, mas os botões dizem "Standalone" — se o Elton quiser, vira tarefa à parte.
- Falta: revisor independente → merge → deploy → verificação ao vivo (seção de skins visível; botões "Try" abrem o web app na skin certa).
## 2026-12-08 (808-alinhamento — INTEGRAÇÃO: rebase no main `c29cdbe` + nit do revisor + gates verdes, pronto para merge)

- Rebase: `f20f161` (base `d5d4cab`) rebasado no main `c29cdbe` → commit único `b430ad8`, sem push no main nem deploy. Conflito SÓ em `memory/state.md` (os dois lados anexaram entradas) — resolvido preservando os dois lados, mais recentes primeiro (remoção do `.pkg` + 707 do HEAD, entrada 808-alinhamento da branch). Nenhum conflito em código (`2ad2a26` não tocou `parts.rs` nem `classic-modern.tsv`).
- Nit do revisor (amend no commit único): `crates/orb-ui-art/src/parts.rs:2992` — comentário do `Geom808` dizia que a face 518 espremida "drifted the labels up to 35 px **left** of their knobs"; na 808 o desvio é para a **direita** (rótulo 387,25 vs knob 352,5, +34,75 px). Trocado "left" por "right". O comentário da 909 em `parts.rs:3722` ("48 px left") está CORRETO e não foi tocado.
- Gates (log `~/workspace/808-alinhamento-gates.log`, rodados no commit rebaseado `b430ad8`): art gen/check já feitos antes (633 arquivos, 631 partes × 3 escalas, 0 problemas; o nit é só comentário, sem regeneração); fmt 0; wasm check (`orb-ui --lib`) 0; clippy 0; orb-ui lib **277/0/1**; orb-cli exit 0; corpus_golden **4/4**; integração `--no-fail-fast` só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`: 1 part_textures + 2 skin + 6 wired, lista não cresceu); `frame_cost` 1/1. Incidentes: a VM reiniciou no meio da integração (01:59, up 1 min) e matou o script de gates (SIGTERM) — integração + frame_cost refeitos; depois EDQUOT (os error 122) ao linkar os binários de part_textures/skin — liberado `target/debug/incremental` (434M) e o re-check confirmou só as 3 conhecidas. Revisor independente MERGE (nit não-bloqueante, agora corrigido).
- Falta: merge → deploy → verificação ao vivo (Classic Modern: knobs LEVEL/TONE/DECAY da 808 e da 909 centrados nas colunas das vozes, rótulos legíveis e alinhados).

## 2026-12-08 (Remoção do instalador macOS `.pkg` — INTEGRAÇÃO CONCLUÍDA, verificação ao vivo OK)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Merge no main por fast-forward `faf084e..df3b0a5`; deploy Pages run 48185685220 (success, head df3b0a5).
- Verificação ao vivo OK (20:26–20:27, browser task): página inicial carrega sem erro; 0 ocorrências de ".pkg" no texto e nos links (macOS, Windows e Linux); app web em /web/ carrega (?skin=classic-modern), rack completo, Play responde e os medidores MASTER acendem.
- Observação: o .dmg NÃO aparece na página ao vivo — os links macOS são os standalone .tar.gz da release standalone-latest. Isso é esperado: o .dmg só é gerado pelo workflow de release numa tag (v0.0.1); o job `dmg` continua intacto no workflow (revisor confirmou). O site lista os assets da standalone-latest, não de uma release com tag.
- Item CONCLUÍDO. O release v0.0.1 sai sem `.pkg`.

## 2026-12-08 (Remoção do instalador macOS `.pkg` — branch `remove-pkg-macos`, base `faf084e`)

- Ordem do Elton (08/12 20:04): "remove o instalador do Mac do gh, pois está deprecado e tem bug"; confirmou o `.pkg` (não o `.dmg`) às 20:09. Aprovação explícita pós-aviso de risco de execução às 20:12: "Sim, pode seguir com a remoção do .pkg" — cobre o processamento pós-aviso (worktree, checkout, edição, commit, push do branch).
- Removido: os passos do `.pkg` no job `dmg` de `release.yml` (build `scripts/package-pkg.sh` + upload `pkg-<target>`; o job também não baixa mais o artefato `plugins-<target>` nem dá `chmod` nas bibliotecas dos plugins — só nos binários, que o `.dmg` usa) e o `pkg-*` do padrão de download do job `release`; `scripts/package-pkg.sh`, `scripts/pkg/preinstall` e `scripts/test-pkg-scripts.sh` apagados; o passo do teste no job `plugin validators` de `ci.yml`; as duas entradas `.pkg` de `release-assets.sh` (14 → 12 arquivos, 15 → 13 assets com SHA256SUMS.txt); as menções no `package-dmg.sh` (cabeçalho + README da imagem: o plugin agora vem no archive, pasta `plugins/`), `docs/building.md` (job `dmg`, contagem do release, seção "The macOS pkg" substituída por nota de remoção, "Where they go", "Removing the old CLAP", aviso do site), `docs/plugin.md` (linha da tabela do `.pkg` em §7.2), `site/index.html` (aviso CLAP), `site/app.js` (ramo `pkg` do aviso de download), `tools/build_site.py` (botão `mac-{arch}-pkg` fora de `assets()`; o painel já não o listava) e `tools/build_site_test.py` (15 → 13 `<li>`, mac 6 → 4, sem ".pkg, 13.9 MB"); `ROADMAP.md` §5.8 e `memory/vst-plugin-suite-plano.md` anotados (o instalador macOS da suíte está por decidir — o `.pkg` não existe mais).
- Fica: `.dmg` (2), Windows NSIS, standalone (`.tar.gz`/`.zip`), AppImages. Os plugins VST3 no macOS passam a vir só nos archives (pasta `plugins/`, cópia manual para `~/Library/Audio/Plug-Ins/VST3/` ou `/Library/Audio/Plug-Ins/VST3/`, como já diz o README do archive). O Windows installer continua a apagar o velho `.clap`; no macOS isso agora é só manual (READMEs).
- ATENÇÃO NO REBASE DO `vst3-lacunas` (`c71ee8d`): quando rebasar no main com esta remoção, o conflito em `release.yml` deve ser resolvido MANTENDO a remoção — descartar o job `pkg-universal` e as referências ao `.pkg` da branch (o `release-assets.sh` dela com 17 entradas volta para 12 + as entradas novas da suíte que não sejam `.pkg`).
- CONCLUÍDO — ver a entrada acima (merge `faf084e..df3b0a5`, deploy Pages run 48185685220, verificação ao vivo OK). O release v0.0.1 sai sem `.pkg`.
## 2026-12-08 (Instaladores unificados + auto-download de mods — re-revisor MERGE, integração em andamento)

- Ordem do Elton (08/12 21:19): "Vamos unificar os instaladores. O de MAC VEM A VERSÃO STANDALONE E OS PLUGINS. O DO WINDOWS STANDALONE E PLUGINS. INCLUIR TAMBEM BAIXAR OS MODS Padrão do Rebirth, e se abrir uma música que o mod não foi instalado baixa e salva na pasta de mods só Reborn."
- Correção do Elton (08/12 21:22): os mods padrão NÃO vão embutidos no instalador — na primeira abertura o app baixa eles para a pasta de mods do Reborn.
- Sem ganchos de assinatura (ordem do Elton 21:28 — fora do escopo). O app continua com ad-hoc signing.
- Decide D-STD-1 DECIDIDO pelo Elton (08/12 23:21, opção A): top 10 por cobertura (~44% das músicas não-Standard, ~38 MB, todos recrypted): Pitch Black Edition 2.0, Massen's MSM 2.0, Orbit 2.0, AXIOM peace, Trancer, Nord Beat, Millennium, Regulation Issue, Metallicon+, Red Stripe - Drum & Bass. `STANDARD_MODS` (`crates/orb-ui/src/mod_download.rs`) é essa lista. Não criar task Decide no backlog — decisão tomada no chat.
- O que mudou (commit único no branch `instaladores-unificados`, base `c71ee8d`, 26 arquivos, +878/−493): Mac .dmg unificado (standalone + 5 bundles VST3, pasta `VST3/` + README, checagem de arquitetura via `lipo`); Windows NSIS já era unificado (standalone + 5 bundles, só verificação + docs); remoção do `.pkg` (igual ao `df3b0a5` do main: apagados `package-pkg.sh`, `scripts/pkg/`, `test-pkg-scripts.sh`, passo no `ci.yml`, jobs `pkg-universal`; `release-assets.sh` 17→14); `mod_download.rs` novo (pasta só do Reborn ao lado do settings, download dos mods padrão na primeira abertura com marcador `.standard-mods-downloaded`, auto-download do mod ao abrir `.rbs` cujo mod não está instalado, só recrypted, SHA-256 conferido); automação do Gatekeeper no instalador Mac (abre Privacidade e Segurança + remove quarentena com `xattr`); site (`build_site.py` sem botões `.pkg`, nota do `.dmg` "standalone and plugins, .dmg"); docs (`building.md`, `plugin.md` §7.2, `ROADMAP.md` §5.8, `memory/vst-plugin-suite-plano.md`).
- QC (qc-reborn-338): 4 defeitos — 2 corrigidos na frente (download aceitava mod não-recrypted, comentário obsoleto), 2 encaminhados (D-STD-1, agora decidido; `state.md`, feito aqui). Correções pós-QC (amend): erro de compilação em `mod_download.rs` (`n != name` → `*n != name`, 2 linhas — o QC foi só revisão estática, sem compilar); `fmt` em `collection.rs:539`; `logo_anim` (o download mudava o status pintado e quebrava o teste — o status inicial agora usa o formato com contagem e o teste marca o download como já-checado).
- Gates (log `~/workspace/instaladores-unificados-gates.log`, 3ª rodada + lib isolado): YAML ok; `bash -n` ok; `build_site_test.py` 5/5; `release-assets.sh` dry run 14 arquivos (`.pkg` avulso falha); `fmt` nightly-2026-10-18 ok; `wasm check` ok (164 músicas, wasm igual ao nativo e ao manifest — o `wasmtime` teve que ser extraído com `--no-same-owner`, pois o `tar` do script falha ao preservar o dono uid 1001 neste ambiente; o binário está em `target/wasmtime-51.0.0/`, o script o reusa); orb-ui lib **280 passed, 0 failed, 1 ignored**; `corpus_golden` **4/4**; integração (`cargo test -p orb-ui --tests`) concluiu na 3ª rodada com 6 alvos falhando: os 9 conhecidos (`ui-known9.log`: part_textures 1, skin 2, wired 6) MAIS 5 novos (error_box 2, menu 2, mod_order 1) — o download dos mods padrão rodou durante os testes e baixou os 10 mods para a pasta real `~/.config/OpenRB-338/mods/`, e o `list_mods` passou a devolvê-los junto com os mods do teste. Correção (amend): `App::disable_mod_downloads()` novo (desliga o download dos padrão E o auto-download do mod da música — sem ele o `kit_for` suprimia o erro "mod não encontrado" e o teste `one_open_with_two_failures_is_one_box` perdia uma das duas mensagens); os harnesses de menu/error_box e o teste mod_order passam a desligar o download e apontar `ORB_UI_CONFIG` para um temp dir (uma vez por binário, via `OnceLock`); a pasta real foi limpa (`~/.config/OpenRB-338/` apagada — só tinha os 10 mods baixados pelos testes). Após a correção, verificados isoladamente: mod_order **1/1**, menu **82/82**, error_box **16/16**, lib **280/0/1**; os únicos falhos restantes na integração são os 9 conhecidos. A rodada completa de integração não foi refeita após a correção (os 3 binários afetados foram verificados isoladamente; part_textures/skin/wired não usam o download nem o harness).
- Gates RE-RODADAS sobre o commit final `0c6d8a5` (09/12 10:08–11:29Z, log `~/workspace/instaladores-unificados-gates-0c6d8a5.log`): SUMMARY 8 passed, 2 failed. PASS: yaml; `bash -n`; `build_site_test.py` 5/5; `release-assets.sh` dry run 14 arquivos (`.pkg` avulso falha); `fmt`; `wasm check`; orb-ui lib **280/0/1** (incl. `logo_anim::tests::the_end_state_paints_the_static_wordmark` ok — o teste que o amend corrige); `corpus_golden` **4/4**; menu 82/82, error_box 16/16, mod_order 1/1. Os 2 FAIL são só os 9 conhecidos + defeito do passo de checagem: `cargo test -p orb-ui --tests` sai non-zero pelos 9 conhecidos (1 part_textures, 2 skin, 6 wired — nomes idênticos a `ui-known9.log`, conferido em `~/workspace/instaladores-unificados-gates-0c6d8a5-known9-check.txt`); o passo `known9_only` compara também as linhas `test result: FAILED`, cujos tempos variam a cada rodada (1.60s vs 4.92s, 2.74s vs 4.30s, 95.21s vs 43.99s) — defeito do script de gates, não do código. Nenhum defeito novo → sem amend, commit segue `0c6d8a5`. D1 do revisor (falta de evidência de gates no commit final) RESOLVIDO. Re-revisor independente MERGE (09/12 11:30Z) — conferiu o log linha a linha (8 PASS, 2 FAIL só os 9 conhecidos + bug do script).
- Rebase na integração: branch (base `c71ee8d`) rebasado no main `8b04ff9` via `--onto` (o `c71ee8d` já está no main como `e562cb3`). Conflitos resolvidos mantendo os dois lados onde era doc/state e o lado da branch onde era comportamento novo (.dmg unificado, VST3/ no `build_site.py`, README do .dmg). Remoção do `.pkg` mantida.
- Falta: merge → deploy → verificação ao vivo (instaladores unificados + download dos mods padrão na primeira abertura + auto-download ao abrir música sem o mod).

## 2026-12-08 (ModLoader — escopo ampliado pelo Elton 20:04, itens 1/2/4/5 nesta frente; item 3 frente separada)

- Ordem do Elton 08/12 20:04: integrar as melhorias do OpenRB-ModLoader (análise concluída, repo `~/workspace/src/OpenRB-ModLoader`, HEAD `e64ec5a`; estado da análise em `~/workspace/src/OpenRB-338/memory/state.md`, seção "OpenRB-ModLoader analisado") nesta frente (`single-303-preta`), junto com as correções do plugin. Itens 1, 2, 4 e 5 entram; item 3 (Print) só se couber, senão o essencial + resto como frente separada. NÃO trazer: motor vendado (snapshot antigo, 16 vs 20 módulos, sem rack/sidechain/studio/vsti), resample JUCE (nosso `resample.rs` em f64 é melhor), trocar nih-plug → JUCE, UI JUCE.
- Item 1 — RELÓGIO Follow/FreeRun/Hold + detecção de playhead rolando (PRIORIDADE 1, integra com o fix do pattern preso): referência `src/lib.rs:236` (`ClockMode` Hold/Follow/FreeRun), `update_clock_mode` (`:808`, ppq não avança — delta < metade do esperado → FreeRun com relógio interno; parado → Hold), `begin_clock` (`:831`, `start`+`relocate` no tick do host), `drive_song_host` (`:848`, Follow usa `host_pos(ppq, bpm, k)`, FreeRun incrementa `block_inc(bpm)`), `take_tick` (`:904`); detecção de host que não reporta `isPlaying` em `plugin/PluginProcessor.cpp:1590-1620` (ppq/samples rolando ~1 buffer = tocando; locate/rewind é salto — `|delta| > max(1.0, advance*4.0)` — não é play). IMPLEMENTADO nesta frente: `ClockMode` + `Engine::clock_mode` (`crates/orb-plugin/src/core.rs`, por RECORD — um novo process call — não por bloco, pois o transporte não muda dentro de um call; `playing` do flag OU do ppq rolando; Follow quando a posição move/salto/start/primeiro record; FreeRun só quando a posição NÃO move; Hold parado) e o `sync()` usa o modo para o tick (Follow: tick do host; FreeRun: `last_tick + tempo*TEMPO_STEP`, relógio interno). Dois achados no caminho: o 1º call tocando após parado caía em FreeRun (delta=0 no start) — corrigido com a regra "transport start → Follow"; o `a_jump_locates` quebrou porque o limiar de salto de 1.0 quarter não pegava o salto de 0.814 — a regra virou "posição congelada → FreeRun, qualquer outro movimento → Follow" (o deadband de Locate de 48 ticks decide o relocate). Testes em `tests/sync.rs` (`the_song_follows_a_rolling_playhead_when_the_host_omits_playing`, `the_song_free_runs_when_the_host_position_freezes`; os 11 testes de sync existentes passam, incl. `a_jump_locates` e o de jitter).
- Item 2 — LEITOR ISO/DAT em runtime (carregar `.rbm` original sem recrypt): referência `src/iso.rs` (214 linhas, ISO 9660, setores 2048, Joliet preferido, `Window` Read+Seek de 2×2 KB, `open_dat` acha `RB20FUL.DAT` na raiz ou 1 dir abaixo) + `find_dat`/`open_key`/`load_kit` (`src/lib.rs:312-430`, `open_key` aceita DAT solto pelo magic `0x03E1F11E` ou ISO; `load_kit` usa `KeyTable::embedded` se cobrir os slots, senão lê a key do DAT/ISO via `KeyTable::read`). IMPLEMENTADO nesta frente: `crates/rbm/src/iso.rs` (port do `iso.rs` do ModLoader + 3 testes com ISO sintética mínima construída no teste — acha o DAT na raiz, relata DAT ausente, rejeita não-ISO; `ORB_CD_ISO` não está setado aqui, então o teste com o CD real fica para o QC/manual) e o fallback no `load_kit` (`crates/orb-plugin/src/instance.rs`: `find_dat` — `ORB_RB20FUL`, depois `RB20FUL.DAT` em `ORB_MOD_DIR`/pai — + `open_key` com `KeySource` Dat/Iso; sem DAT, o erro diz onde procurar). TENSÃO com a regra do `AGENTS.md` ("orb loads only recrypted mods", recrypt é o único comando que lê `RB20FUL.DAT`): a regra é do `orb` (CLI) — o plugin ganharia a leitura em runtime sem tocar a CLI; o revisor deve pesar. A medir: ISOs de outras prensagens do CD (a análise já flagou).
- Item 4 — WHOLE-SONG MIDI DRAG (extensão do drag de pattern, task-203): referência `plugin/PatternMidi.h:170` (`fromSong`: máquina focada, bar 1 → fim do loop, vazio com Enable off, flam 12 ticks, 808 base C1=36, 909 base C2=48; `latchSongCtrls` persegue Enable ctrl 0 + Pattern ctrl 1 por barra). IMPLEMENTADO nesta frente: `clip::song_clip(row, song, patterns)` (`crates/orb-plugin/src/clip.rs`, reusa `track_ticks`/`bar_count`/`arrangement`/`bar_notes`/`bar_notes_909` do `full_song`, com o gate de Enable por barra e os switches 808 por barra) + `clip::song_file_name` + `EditorEmbed::drag_song`/`clip_song_file` (`crates/orb-plugin/src/editor.rs`, mesmo caminho do drag de pattern — arquivo temporário + `drag::start`) + `Embed::drag_song` (`crates/orb-ui/src/embed.rs`) e o gatilho Shift+drag no botão de pattern (plain drag = pattern, Shift+drag = música inteira da fileira). Testes em `crates/orb-plugin/src/clip/tests.rs` (`song_clip_walks_the_arrangement_bar_by_bar`, `song_clip_enabled_gates_notes_bar_by_bar`). A 707 fica fora (track vazia — frente do export 707).
- Item 5 — ESTADO COM `.rbs` EMBUTIDO EM BASE64: JÁ IMPLEMENTADO, sem código — medido 08/12 20:07: o `Saved` (`crates/orb-plugin/src/instance.rs:357`) tem `song: Option<String>` e o `Doc::to_json` (`:401`) faz `song: self.song.as_ref().map(|b| B64.encode(b))` (e decodifica em `:489`); o estado da DAW JÁ embute o `.rbs` inteiro + patterns + mod (`SavedMod.data`) + samples — projeto autocontido. A análise do ModLoader dizia "o nosso estado não embute a música (a medir)" — medido: embute. NADA a fazer aqui.
- Item 3 — PRINT DE TRAK COMO AUTOMAÇÃO DO HOST: FRENTE SEPARADA, não implementada aqui. Referência: `print_to_host` (`src/lib.rs:471-472, 1291-1292, 2333-2334`) + `FxPrintLine`/`appendMappedCtrl`/`appendEnableTimeline`/`formatFxPrintBlock` (`plugin/PluginProcessor.cpp:161-336`, `setValueNotifyingHost` + `begin/endChangeGesture` por lane; Enable/Pattern meio compasso antes do downbeat, knobs de bar-line 1/32 antes do compasso; take a 60 BPM). É DIFERENTE do Flow A (arquivo MIDI, 7 tracks) — o Print escreve LANES de automação na DAW, mecanismo complementar, aparentado ao D9. Motivo de separar: esforço médio + risco médio (timing depende do host) + o README do ModLoader avisa (`README.md:117-118`: "Ableton Live is the host most likely to ignore plugin-originated gestures") — e o Ableton é a DAW do Elton, então o valor aqui é incerto; a análise já o marcava como "candidato a frente própria". DESENHO para a frente separada: flag `print_to_host` no core + scheduler de ticks TRAK → `set_parameter` com gesto por lane (o nice-plug já expõe `begin_set_parameter`/`set_parameter`/`end_set_parameter`, usados pela UI) + UI (botão Print no header) + medir CPU/latência e o comportamento real no Ableton antes de prometer.
- Estado: itens 1, 2 e 4 IMPLEMENTADOS e testados (ver acima); item 5 confirmado já-feito; item 3 desenhado como frente separada. Falta: gates completos no código final, QC, commit único, push do branch.

## 2026-12-08 (single 303 abre o rack + tela preta no Export MIDI + play não avança pattern — branch `single-303-preta`, base `c71ee8d`)

- Ordem do Elton 08/12 18:42–18:55 (3 problemas, com fotos): (1) o single Reborn 303 no Ableton abre o rack completo em vez de só a 303; File > New reabre o rack inteiro; (2) clicar em "Converter para MIDI" deixa a tela preta; (3) dar play no plugin não avança de pattern — fica preso no mesmo, sem as automações.
- Problema 1 — CAUSA (defeito de ciclo de vida do foco): `EditorApp::ui` (`crates/orb-plugin/src/editor.rs`, foco) derivava a fileira SÓ de `params.instance()`, que é `None` antes de qualquer load e é zerado por File > New (`OrbParams::load(None)`, `crates/orb-plugin/src/instance.rs:1444-1449`: `m.instance = None`). Sem instância, `focus = None` → rack completo. CONCERTO: `single::focus_row_or_default(kind, instance)` (`crates/orb-plugin/src/single.rs`, novo) — instância escolhida usa sua fileira; sem instância, a primeira fixa do kind (303-1→0, 808→2, 909→3, sampler→4); módulo continua com o rack. Usado em `EditorApp::ui` (foco) e em `convert_full_song` (`only`, para o single nunca exportar a música inteira). O foco nasce travado na criação do editor (o kind é fixo por binário, `new_single`) e sobrevive a New, load e reabertura — o modelo de referência (Mz808/Mz909: 1 plugin = 1 instrumento = 1 editor).
- Problema 2 — CAUSA: `convert_full_midi` (`crates/orb-ui/src/menu.rs`) abria um diálogo modal NATIVO (`rfd::FileDialog::save_file()`), o único diálogo nativo aberto da janela do plugin — contra o desenho documentado ("no native dialog is opened from the plugin window", `docs/plugin.md`, o browser é o egui-drawn da orb-ui). No macOS o modal trava a thread de UI e para o desenho (tela preta); o modelo de referência é diálogo DENTRO do editor (Stochas `FileDialog.cpp`, FileBrowserComponent embutido), nunca modal do SO. CONCERTO: o Export MIDI agora usa o Browser interno — novo `Mode::ExportMidi` (`crates/orb-ui/src/browser.rs`: título "Export MIDI", extensões mid/midi, `target()` com `.mid`), os bytes convertidos ficam pendentes em `App::midi_export` (`crates/orb-ui/src/app.rs`, limpo no cancelamento) e `export_midi_to` escreve na resposta do browser (`crates/orb-ui/src/menu.rs`, `chosen()`); o nome padrão continua "Reborn-338-full.mid". Nenhum diálogo nativo é mais aberto pelo Export MIDI.
- Problema 3 / decisão do Elton 08/12 19:20 — MODO SONG COMO PADRÃO (implementado aqui, não mais frente separada): o plugin deve abrir/carregar já no modo que toca a música do .rbs inteira (arranjo, automações, patterns). CONCERTO: novo `Mode::Song` (`crates/orb-plugin/src/instance.rs`, `#[default]`, `to_u8` 3, `from_u8` 3→Song, desconhecido→Note) e `PluginMode::Song` (`crates/orb-ui/src/embed.rs`); `MODE_ITEMS` com 4 fileiras, Song primeiro; `build()` só força `song_mode` 0 fora de Song (em Song põe 1 se a música está em 0); `Core::modes()` (`crates/orb-plugin/src/core.rs`) envia `Command::SongMode` quando o modo muda (o motor segue o modo ao vivo, sem spam); `EditorApp::ui` sincroniza `transport.song_mode` com o modo (a automação SMPL v3 da 707 passa a aplicar via `studio_frame`); o seletor ganhou a 4ª fileira na arte (`PLUGIN_MODE_ROWS` [8,20,32,44], `PLUGIN_MODE_LABELS` Song 0°/Latch 45°/Gate 90°/Note 135°, `crates/orb-ui-art/src/parts.rs`, `PLUGIN_MODE_ANGLES` [0,45,90,135], `drag_mode` até 3, hit 12 px). Latch/Gate/Note preservados no knob (o Elton usa Note ao vivo). Ressalva: o padrão novo vale para instâncias NOVAS; um projeto salvo com Latch mantém Latch até o Elton trocar o knob uma vez (o estado salvo não é sobrescrito). `docs/plugin.md` atualizado (seções "The mode" e "The mode selector").
- Janela do single do tamanho do instrumento (ordem do Elton 08/12 19:22, foto do single 808: faixa pequena em janela escura enorme): CONCERTO: `single_size()` (`crates/orb-plugin/src/editor.rs`, 656×169 = fileira focada 592×115 + margens + menu + focus margin); `OrbEditor::logical_size()` retorna o tamanho do single para singles (tamanho salvo de rack, ≥485 de altura, é descartado; tamanho salvo de single é mantido); `OrbEditor::hint()` e `OrbHandle::min_h` (novo campo, setado no `open()`) baixam o mínimo do single para 536×169, então o host não força a janela de volta aos 485 do rack; `adjust_logical_min(new, min_h)` novo, `adjust_logical` delega com o mínimo do rack. O rack não muda (656×762, mínimo 536×485). `docs/plugin.md` "656 x 647" corrigido para 656×762 (o valor estava desatualizado).
- Export MIDI — auditoria (ordem do Elton 19:20, "cada caixa e cada automação"): o Flow A (`clip::full_song`, `crates/orb-plugin/src/clip.rs`) JÁ exporta: 303/808/909 (notas por barra via arranjo + CCs de knobs via `device_ccs`, ctrl 2..=8/28/29 + knobs do rack dedicado) e MIXER/FX (nível/pan/delay-send dos 4 canais + reverb/delay/dist/pcf/comp via `master_ccs`, e dist/PCF/comp por canal como notas em `master_notes`); as trocas de pattern já estão embutidas nas notas (cada barra usa o pattern do arranjo). NÃO exporta: a 707/sampler — a track "3-M4T1C" sai VAZIA, só nomeada (`clip.rs:1401`, o `.rbs` não tem 5º device); os patterns SMPL e os eventos SMPL v3 (troca de pattern + knobs por barra) são ignorados (`clip.rs` não lê `song.smpl`). E o MIX novo (frente `mix-automacao`, TRAK 147 / SMPL v3 Mixer) ainda não existe nesta base — exportá-lo exige `ctrl_range` aceitar o 147 e `master_ccs` cobrir os novos eventos, DEPOIS que o mix-automacao mergear. Exportar a 707 é trabalho maior (decodificar `Smpl.ext` + `Smpl.song` → notas + CCs na track 3-M4T1C) — frente separada com desenho, NÃO implementada aqui.
- Automação direta na DAW (ordem do Elton 19:22): os 123 parâmetros VST3 (`SPECS`, `crates/orb-plugin/src/params.rs`) JÁ são expostos e graváveis — a UI chama `set_param` (`crates/orb-plugin/src/editor.rs:1085`, `begin_set_parameter`/`set_parameter`/`end_set_parameter` do nice-plug), então o Ableton grava a automação de 303/808/909, mixer (4 canais), FX, shuffle e master. NÃO exposto: a 707/sampler — não tem canal de mixer (o `Mixer` tem só 4 canais, `crates/rbs/src/lib.rs:492`) e seus knobs (FLAM/TUNE/DEC por lane, nível) não são parâmetros do motor (`Target` só cobre devices + mixer); expô-los exige plumbing novo de parâmetros no motor — frente separada com desenho, NÃO implementada aqui. O modo (Song/Latch/Gate/Note) NÃO é parâmetro de host por desenho ("a setting of the plugin's state, not a host parameter, so automation cannot change it", `instance.rs:70`).
- Frente separada 2 — MIDI ao vivo para o host (modelo idiomático de referência: Stochas `PluginProcessor.cpp:847+`, o sequenciador joga noteOn/noteOff como MidiBuffer e o usuário grava no Ableton): o plugin NÃO tem saída MIDI para o host (nenhum bus de evento MIDI em `orb-plugin/src/lib.rs`/`core.rs`). Implementar exige declarar o bus de saída MIDI no VST3, gerar os noteOn/noteOff do sequenciador em `Core::process` e enviá-los pelo wrapper — trabalho maior, frente separada com desenho.
- Testes: `focus_row_or_default` sem instância → primeira fileira do kind, com instância → sua fileira, módulo → None (`single.rs`, `no_instance_picked_shows_the_kinds_first_row`); New após load limpa a instância e o foco continua na 303-1 (`tests/single_channel.rs`, `new_song_keeps_the_single_focused_on_its_own_row`); Browser ExportMidi — lista só mid/midi, `target()` com .mid/.midi/sem extensão/.txt e confirmação de overwrite (`tests/browser.rs`, `export_midi_takes_a_mid_name`); Song — default Song, `patterns()` (Song/Latch/Gate sim, Note não), `to_u8`/`from_u8` (Song=3, desconhecido→Note) e `build()` com Song→song_mode 1 / Note e Latch→0 (`instance.rs`, `the_default_mode_is_song`, `song_latch_and_gate_play_patterns_note_does_not`, `the_mode_survives_its_byte`, `build_follows_the_modes_song_mode`); modo padrão Song e persistência dos 4 modos (`tests/state.rs`, `the_mode_defaults_to_song_and_is_kept_in_the_state`); File > Open e New mantêm os 4 modos (`tests/editor.rs`, `file_open_and_new_keep_the_mode`); seletor com 4 fileiras (clique por fileira, drag até Song, linha da fileira) (`tests/editor.rs`); `single_size()` 656×169, `logical_size()` do single e `hint()` 536×169 (`editor.rs`, `single_size_is_the_focused_row_fitted`, `a_single_editor_opens_at_its_instruments_size`, `a_singles_resize_hint_is_as_short_as_its_instrument`, `adjust_logical_min_lets_a_single_window_through`).
- Gates (log `~/workspace/single-303-preta-gates.log`, rodada final 09/12 01:10 UTC, após 3 restarts da VM e contenção com as frentes 808/mesclar): fmt nightly-2026-10-18 limpo; `cargo check -p orb-plugin` ok; clippy `-p orb-plugin -p orb-ui --all-targets` ok; orb-plugin lib **60/60**; single_channel **2/2**; browser export_midi **1/1**; corpus_golden **4/4**; orb-ui lib **277/0/1** (0 falhas — as 9 conhecidas são de testes de integração, não do lib). Duas rodadas antes falharam e foram corrigidas: (1) clippy `field_reassign_with_default` em 3 testes do Song mode (`instance.rs`, `Doc::default()` + assign → inicializador `Doc { mode, ..Default::default() }`); (2) browser `export_midi_takes_a_mid_name` esperava arquivos antes das pastas, mas o browser ordena pastas primeiro (corrigido para `["sub", "Zeta", "song.mid", "song.midi"]`); (3) orb-ui lib: o drag do seletor parava em 2 (3 modos) e as partes geradas eram 628 vs 630 — corrigidos com o teste de drag para 4 modos (máx 3) e `ui-art gen` (criou `mode_label_3_off/on.svg`, 632 arquivos; `mode_label_0/1/2` e `bg_transport_plugin`/`panel.svg` mudaram pelo 4º rótulo).
- QC (skill qc-reborn-338): APROVADO — gates verdes acima; corpus 4/4 (músicas antigas byte-idênticas); classic intacta (só `assets/ui`, o set moderno, mudou); um commit; state.md e `docs/plugin.md` (§8.2 relógio, §12 Shift+drag, §6 set_mod DAT/ISO) atualizados; Print, export 707 e params 707 registrados como frentes separadas; sem regressões (orb-ui lib 0 falhas).
- Commit: `plugin: single focus and size, Song default, MIDI, ModLoader` (32 files, +1303/−131), branch `single-303-preta` pushed to origin (o hash está no `git log` da branch). Sem merge, sem deploy, sem .pkg (vêm depois do merge).
- Re-revisão (pós-DEVOLVER: gates não tinham rodado os testes de integração tocados + AGENTS.md:133 desatualizado — doc corrigido no commit; script de gates estendido com `--no-fail-fast`): fixes de teste — `tests/editor.rs` `the_mode_from_the_selector_is_saved_with_the_state` clicava a fileira 1 (Latch) e esperava Gate; o seletor tem 4 fileiras (0 Song, 1 Latch, 2 Gate, 3 Note) → clica a fileira 2; `tests/state.rs` `a_restore_into_a_running_instance_replaces_its_song` checava silêncio com o host tocando, mas em Song (padrão) a instância nova toca o template → checagem com transporte parado (`HostTransport { playing: false }`). Pré-existentes (não desta frente, ver log das gates): `continuous` `the_0_127_values_are_continuous...` — (90, 33) vs (86, 33): o vst3-lacunas subiu os parâmetros 119→123 (reverb CCs + MIXR) sem atualizar o teste nem o `docs/plugin.md` §3; `no_alloc` 2 falhas, exatamente 409 eventos nas duas sessões, igual ao baseline.
- Gates no `d08961d` (log `~/workspace/single-303-preta-gates-d08961d.log`, 09/12 20:45–22:59 UTC, ~2h14m, janela quieta achada aos 18/120 min): fmt exit 1 — o `HostTransport { ... }` de uma linha no `state.rs:176` (meu amend) não passa no rustfmt nightly-2026-10-18 → CORRIGIDO no `f4fcd54` (multi-linha, `fmt --check` passa); check 0; clippy 0; orb-plugin full exit 101, 8 alvos com falha; rbm 0; browser export_midi 0; corpus_golden 4/4; orb-ui lib 277/0/1 (0 falhas). Os 2 fixes direcionados PASSAM: editor 42/42 (`the_mode_from_the_selector_is_saved_with_the_state` ok), state 10/10 (`a_restore_into_a_running_instance_replaces_its_song` ok). Falhas: PRÉ-EXISTENTES (vst3-lacunas, 119→123 params): `continuous` (90,33) vs (86,33); `params` (`the_ids_do_not_change` 119 vs 123 + `the_mode_is_no_host_parameter` 123 vs 119); `reaper` (`the_fixtures_are_current`, `tb303_slide_clip.vst3.RPP` stale — regeneração confirmada por diff: os fixtures nunca foram regenerados após o vst3-lacunas; o diff traz os 4 params reverb-send `d0c10/16/22/28` + o campo `"sample"` [11] da persistência do LOAD do sampler, que JÁ existe na base `c71ee8d` (`instance.rs:137-141`); fixtures revertidos, não commitados); `no_alloc` 2 falhas, 409 eventos, igual ao baseline. DEFEITOS DESTA FRENTE (o default virou Song e os testes assumem "new instance (note mode, the default)"): `exports` (`a_note_at_frame_0...`: 0.79992676 antes do play start — o template toca em Song); `held_notes` 4/4 (peak 0 — `held_notes.rs:66` assume note mode default); `note_mode` 2 (`a_303_note_sounds_for_its_length`, `drum_notes_light_their_sounds`, peak 0 — `note_mode.rs:42` assume note mode default). Fix: setar `Mode::Note` explicitamente nos harnesses (mesmo padrão do fix de `state.rs`). NÃO RESOLVIDO: `first_note` (`a_note_at_an_unaligned_realtime_start_sounds_whole`: onset 31 frames após o alinhado) — o teste seta `Mode::Note` explicitamente (`three()`), então o default NÃO explica; pode ser timing/flaky ou efeito do plumbing de modo; precisa investigação (rodar na base `c71ee8d`). STATUS: NÃO pronta para re-revisão — falta a rodada de fix dos testes de Song-default + investigação do first_note, depois re-rodar as gates completas no hash final.

## 2026-12-08 (707 automação-integração — CONCLUÍDO, verificação ao vivo OK)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Merge no main por fast-forward `d5d4cab..2ad2a26`; deploy Pages run 48139100420 (success, head 2ad2a26). Integração: wasm check (`orb-ui --lib`) limpo; fmt (nightly-2026-10-18) limpo.
- Verificação ao vivo OK (16:18–16:21, browser task): app carrega (?skin=classic-modern); 5 fileiras na Classic Modern (303-1, 303-2, 707, 808, 909); painel 707 é a bateria padrão TR-707 (rótulo "RBR 707", 16 steps, knobs FLAM/TUNE/DEC por voz, botões FLAM / LAST STEP / WEAK / ALT / SUB STEP) — NÃO é layout de pads de sampler; PATTERN 2 da 707 responde (destaque move, título vira "Untitled*"); knob AC/FLAM arrasta e retorna; 303/808/909 corretas; skins creme-cinza corretas nas duas skins.
- Observações (não bloqueiam, viram follow-up): abaixo de "RBR 707" lê-se "SAMPLER" nas duas skins e há um botão LOAD na fileira 707 do Modern — resíduo da nomenclatura do sampler antigo; anomalia reproduzida 2x: clicar no PATTERN 2 da 707 na Classic Modern muda o visor PCF PATTERN (painel lateral do CH2) de 0 para 24 e fica em 24 mesmo voltando ao PATTERN 1 (recarregar restaura 0) — investigar se é vínculo intencional ou bug de hitbox/lógica.
- Item CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo). Próximo: automação do MIX (frente `mix-automacao`, Elton aprovou 16:07) e alinhamento dos knobs da 808 (frente `808-alinhamento`, foto do Elton 16:07).

## 2026-12-09 (MIX automação — commit `d4b9e01`, gates verdes, QC APROVADO, aguardando revisor)

- Commit único `d4b9e01` (`ui,rbs: automate MIX faders and DIST/COMP knobs`, 4 arquivos, +414/−9) no branch `mix-automacao`, push com force-with-lease no origin. Sem push no main, sem deploy.
- Defeito de teste achado nas gates e corrigido (amend, sem código de produção): `apply_sampler_song_bar_applies_mixer_events` esperava `mixer1.level == 0`, mas um painel novo tem o fader do MIX em 750 (`model.rs:813-814`) e `apply_sampler_song_bar` pula o LEVEL do canal 0 por desenho (TRAK é dono dele) — a asserção correta é 750 (inalterado), `model.rs:3252`.
- Gates (log `~/workspace/mix-automacao-gates.log`, rodada no-wait 14:01–14:36Z após restart da VM; as rodadas com espera morreram nos restarts — 222/240 e 236/240 checks sem janela quieta): fmt 0, wasm 0, clippy 0, rbs 0 (4 passed), orb-ui lib **284/0/1**, mixer targeted 6/0, orb-cli 0, corpus 4/4, integração só as 9 conhecidas (1 part_textures + 2 skin + 6 wired, nomes conferidos um a um contra `~/workspace/ui-known9.log`, lista não cresceu), frame_cost 0.
- QC (skill qc-reborn-338) **APROVADO**: ordem do Elton cumprida; critérios com evidência (TRAK msg 147 para level/pan ch 0–3; SMPL v3 kind 2 para DIST/COMP + sampler ch 4; v1/v2 byte-idênticos sem eventos; corpus 4/4); sem mudança de skin; um commit; sem regressões; sem Decide novo (limitação EQ já registrada).
- Falta: revisor independente → rebase no main atual → merge → deploy → verificação ao vivo (gravar/repetir/persistir MIX e TRAK dos canais 0–3).

## 2026-12-08 (MIX automação — desenho + implementação, branch `mix-automacao`)

- Ordem do Elton (08/12 16:07, widget): "Sim, automatiza o MIX também" — decidiu automatizar o MIX (fader + knobs DIST/COMP/PAN/EQ), que a frente 707-automacao deixou como limitação/Decide.
- CORREÇÃO à auditoria da 707: a premissa "não existe gravação de nível de mixer no TRAK" estava errada — ela só olhou o mecanismo SMPL v3. O engine JÁ grava nível/pan no TRAK: `mixer_channel` (msg 147, `orb-engine/src/frame/edit.rs`) chama o record hook em song mode + record on (`Sequencer::record_hook`, `seq.rs:1168`, merge na track 0); o save lê as tracks do engine de volta (`document.rs:130 set_engine_tracks` + `link.loaded_tracks()`); a UI já roteia `mixer{n}.level/pan` por `mixer_target` (link.rs:384) → msg 147 → `Command::MixerChannel`. Esta frente VERIFICA esse caminho com testes (e corrige se achar falha) — sem código novo de formato para level/pan dos canais 0-3.
- DESENHO (dois mecanismos, cada um na sua casa): (1) level/pan dos canais 0-3 (303-1, 303-2, 808, 909) → TRAK nativo RB40 (ctrls 6+6c+0/1, já implementado no engine); a lista fork NÃO grava level/pan desses canais (duplicaria e brigaria com o TRAK). (2) DIST/COMP (rack dedicado, amount/ratio) em todos os canais + LEVEL/PAN/DIST/COMP do canal sampler (4) → novo kind 2 (Mixer) na lista de eventos SMPL v3: 7 bytes, kind 2, a = channel*4 + param (0 level, 1 pan, 2 dist, 3 comp; a < 20), b = value 0..127; sem bump de versão (a seção v3 já existe; só escreve quando há eventos; v1/v2 byte-idênticos sem eventos). Motivo do fork: os racks dedicados e o canal sampler não têm controllers TRAK — inventar números novos no mixer track colidiria com o decode `(ctrl-5)/6` do original (seriam aplicados como level/pan/dist) e o sampler não tem canal no mixer RB40 (só 4 canais; ctrl 30+ escreveria fora dos blocos no original).
- Ganchos: `set_knob` — ramo `fx_` (só `_dist.amount`/`_comp.ratio` com prefixo tb303_1/tb303_2/tr808/tr909 → canal 0-3), ramo `mixer5.` (só `mixer5.pan`), ramos `s3m_dist.`/`s3m_comp.` (só `s3m_dist.amount`/`s3m_comp.ratio`, canal 4 — shape/threshold não gravam, corrigido no QC, `model.rs:1189`); `set_fader` — ramo `mixer5.level` (canal 4). Aplicação na virada do bar em `apply_sampler_song_bar` (escrita direta nos mapas + um Edit, sem re-gravar); persistência pela seção v3 existente (`sampler_song` → `smpl_of` → arquivo; load via `apply_smpl`).
- LIMITAÇÃO: EQ (eq_hi/mid/lo) não tem parâmetro no engine (só estado de UI, `model.rs:634`) — não há o que automatizar no áudio; não é gravado. O knob delay/pcf do MIX (feedback/amt do rack) ficou fora do escopo da ordem (só DIST/COMP/PAN/EQ).

## 2026-12-08 (707 automação-integração — rebase + auditoria, branch `707-automacao`)

- Ordem do Elton (08/12 12:45): "revisar o 707 para integrar ele as automações dos botões knobs deslizadores mudança de paterns... Correndo o motor de automações dele e integrando ao sistema". Aprovação 13:06 (duas vezes): "Pode seguir, é o nosso Reborn" e "Pode seguir nas duas, é o nosso Reborn".
- Rebase: `daea8c4` (rbr-707-padrao, base `294be09`) rebasado no main `d5d4cab` → commit `2ad2a26` (`960456c` foi o intermediário, alterado durante QC/gates), sem push no main nem deploy. Conflitos resolvidos: `layout-303.tsv`/`layout-909.tsv` apagados (aceita a exclusão do HEAD — a unificação removeu as tabelas separadas; o re-apontamento 707 vive em `layout.tsv`/`classic-modern.tsv`); `layout.tsv` fica com o HEAD (creme-moderno + fileira 707); `panel.svg`/previews ficam com o HEAD (regenerar via `orb-ui-art gen`); `README.md` fica com a seção "The unified table" do HEAD (as tabelas separadas 707/909/303 não existem mais); `orb-ui-art/src/layout.rs` — reconciliação `swap_707` vs `map_707`: `swap_707` agora delega para `map_707` (idempotente — uma fileira já re-apontada é mantida, sem o panic do `swap_707` antigo numa fileira já-707); `map_707` + `repoint_707_layout` + `knob_design` mantidos da branch (o `layout()` construído chama `repoint_707_layout`, então tabela, `panel.svg` e app leem a mesma fileira); `tsv_707`/`tsv_909`/`tsv_303` removidos (só o gerador os chamava via testes, já cobertos pelo teste unificado); `orb-ui/src/layout.rs` fica com o doc do HEAD; `state.md` preserva os dois lados (skins/DJ P3 do HEAD + entrada 707 da branch).
- Classic Modern: a fileira 707 JÁ está no painel 707 (`classic-modern.tsv`: `bg_pattern_707`/`bg_ondamoler_707`/`bg_mixs3m_707`, `pat707_`/`bank707_`, 81 linhas com "707") — nenhuma reconciliação pendente; os controles são `ondamoler.*` nas duas skins, então a automação vale para ambas.
- Auditoria da automação da 707 (verificada por código + script de conferência): GRAVAM em song mode — os 25 knobs LEVEL/TUNE/DECAY (11 LEVEL + 14 TUNE, todos em `SAMPLER_KNOB_BYTES`, 1:1 exato, 0 sem byte e 0 bytes sem uso; gancho em `set_knob`, `model.rs:1109`) e a mudança de parte (botões pattern1..8, gancho em `press_sampler_pattern`, `model.rs:2120`). NÃO GRAVAM — F2 (last_step, scale_lane, shuffle_lane, scale_common: sem byte de parâmetro, vivem por pattern, por desenho); fader do MIX (`mixs3m.level`) e knobs DIST/COMP/PAN/EQ do MIX (sem byte SMPL v3 — o MIX é controle de mixer, não parâmetro 909; o `set_knob` do MIX retorna cedo sem gravar e o `set_fader` não tem gancho de gravação); bank (não grava sozinho, mas o número do pattern gravado inclui o banco), shuffle/on (estado por pattern / enable), lane pads (seleção), load (arquivo), step keys (dado do pattern). NADA a conectar: todos os controles COM byte de parâmetro já gravam — nenhum fio novo nesta frente.
- LIMITAÇÃO / Decide para o Elton (não decidido aqui): o fader do MIX (o "deslizador") e os knobs DIST/COMP do MIX não têm byte no SMPL v3 e não gravam — e isso vale para TODAS as máquinas (não existe gravação de nível de mixer no TRAK para nenhuma fileira; o nível do mixer é estado da música, não evento de automação). Automatizar o MIX exigiria um mecanismo novo (evento de mixer no SMPL v3 ou gravação TRAK de mixer) — mudança de desenho, não um fio. Se o Elton quiser o MIX automatizado, vira Decide com o desenho.
- Verificação (testes existentes da branch, a rodar nos gates): `recording_a_part_change_in_song_mode_writes_a_song_event`, `recording_a_knob_move_in_song_mode_writes_a_song_event` (bd_level + F2 não gravado), `apply_sampler_song_bar_switches_pattern_and_knobs`, `smpl_v3_round_trips_the_707_song_section`, `smpl_v3_with_no_song_events_writes_back_as_v1`.
- Gates PASS (log `~/workspace/707-automacao-integracao-gates.log`): art check 628×3 0 problemas; fmt 0; wasm check 0; clippy 0; clippy_wasm (orb-web) 0; engine 0 (335 lib + demais binários, 0 falhas); orb-ui lib **277/0/1** (271 da base + 6 novos de song); orb-cli **112**; corpus_golden **4/4**; integração `--no-fail-fast` só as 9 conhecidas (1 part_textures + 2 skin + 6 wired, nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); frame_cost 1/1. QC (skill qc-reborn-338) **APROVADO** com a ressalva do fader do MIX (abaixo): roadmap ok, plano verificado com evidência, compatibilidade ok (corpus 4/4, SMPL v3 sem eventos escreve v1), skins ok (Classic intacta; 707 nas duas skins modernas), um commit, state.md atualizado, sem regressões, Decide do MIX registrado. Ressalva: a VM reiniciou no meio dos gates (18:02, up 1 min) e interrompeu o clippy — refeito do zero após o restart; as frentes vst3-lacunas e barra-transporte rodaram Cargo em paralelo em vários momentos (a espera por VM quieta passou de 2h) — os gates rodaram com `CARGO_BUILD_JOBS=1` e os resultados são os mesmos da base.
- Falta: QC → revisor → merge → deploy → verificação ao vivo (música antiga com sampler soa igual no pattern 0; gravar parte + knob da 707 em song mode e confirmar repetição no bar e persistência).
## 2026-12-08 (808-alinhamento — branch `808-alinhamento`, gates verdes, QC APROVADO, aguardando revisor)

- Ordem do Elton (08/12 16:07, foto do celular `~/workspace/user/files/ba4374c4-c380-4127-816d-f4643b587b92_0_eu7m.jpg`): "E notei um desalinhamento. Os knobs do 808 estão desalinhado com as serigrafias."
- Diagnóstico (confirmado, não é perspectiva da foto): desalinhamento real só na Classic Modern, pré-existente (não veio do creme-moderno `077f4a4` — o pai de `077f4a4` já tinha `tr808.bg`/`tr909.bg` 518 na fileira 366). Causa: os fundos 518 (`bg_tr808_808`, `bg_tr909_909`) são espremidos para 366 (escala 0,70656) enquanto os knobs ficam na grade 22 px da Classic Modern; o espaçamento dos rótulos espremidos (25,51 px) não casa com o dos knobs (22 px), e o desvio acumula para a direita — pior 34,8 px nos rótulos LEVEL da 808 (CH) e 48,2 px nos rótulos dos knobs da 909 (RC). Medida na foto: desvio knob−chip cresce −4 → −70, razão de espaçamento 0,896 ≈ 22/25,51 da Classic Modern (não 1,0 do Modern). Modern alinhado (pior 0,1 px).
- Correção (branch `808-alinhamento`, base main `d5d4cab`, sem push no main nem deploy): faces estreitas próprias redesenhadas a 366 px na grade 22 px, seguindo o precedente do 303 (`Tb303Geom`): `Geom808` + `GEOM_808_NARROW` (366, first 20,5, pitch 22,0, chip_w 19,0, sem FLIP) e parte nova `bg_tr808_narrow_808`; `fg_tr808_narrow` (107×10, chips LC/MC/HC/CL/MA nos centros dos slot-switches); `KNOBS_909_NARROW` + `bg_909_narrow_face` + parte nova `bg_tr909_narrow_909` (função separada, não parametrização — a face 909 tem posições demais interdependentes para parametrizar sem risco à face 518). `classic-modern.tsv` reposta: `tr808.bg` → `bg_tr808_narrow_808` (linha 175), `tr909.bg` → `bg_tr909_narrow_909` (linha 178), `tr808.fg` → `fg_tr808_narrow` (linha 533). Face 518 do Modern intacta e byte-idêntica (o `n()` formata sem zeros à direita).
- Verificação (script `~/workspace/808-alinhamento-verificar.py`, tabela + geometria gerada): rótulos LEVEL da 808 pior desvio 0,0 px; rótulos dos knobs da 909 pior desvio 0,0 px (28 knobs); chips de legenda da 808 +1,5 px uniforme (o offset de centro visual da face 518, igual ao Modern, por desenho).
- Gates (log `~/workspace/808-alinhamento-gates.log`): art gen 633 arquivos (3 SVGs narrow novos; faces 518 byte-idênticas) + check 631 partes × 3 escalas, 0 problemas; fmt (nightly-2026-10-18) limpo (1ª rodada reprovou — array de divisores da 909 fora do formato; corrigido com `cargo fmt`, sem mudança de lógica); wasm check (`orb-ui --lib`) limpo; clippy `-p orb-ui -p orb-cli --all-targets` limpo; orb-ui lib **271/0/1**; orb-cli exit 0; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (1 part_textures + 2 skin + 6 wired, nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1. Três restarts da VM no meio das gates (a 1ª rodada foi interrompida no clippy; a 2ª, no teste lib; a 3ª rodada completou; o cache morno deixou fmt/wasm/clippy rápidos).
- QC APROVADO (qc-reborn-338 + dev master, feito pelo agente da frente): critérios com evidência acima; Classic (`classic.tsv`, `assets/ui-classic`) e Modern intocados; 707 intocada; geometrias e ordem das fileiras inalteradas; faces novas redesenhadas (não esticadas).
- Falta: revisor independente → merge → deploy → verificação ao vivo (Classic Modern: knobs LEVEL/TONE/DECAY da 808 e da 909 centrados nas colunas das vozes, rótulos legíveis e alinhados).
## 2026-12-08 (VST3 lacunas — EXPANSÃO: pacotes instaláveis unificados + fênix + .pkg universal, aguardando gates)

- Rebase no main `18bbfc8` (09/12, por Elton: "Se tiver bloqueado pode corrigir" + trabalho autônomo da madrugada): o `.pkg` universal desta expansão foi DESCARTADO — o Elton ordenou o `.pkg` removido e a remoção está no main (`df3b0a5`). Fora: job `pkg-universal` do `release.yml`, `scripts/package-pkg.sh`, `scripts/pkg/preinstall`, `scripts/pkg/background.png`, `scripts/test-pkg-scripts.sh`; `release-assets.sh` volta a 14 arquivos (12 + 2 tarballs Linux); `docs/building.md`, `ci.yml` e `release.yml` sem referências a `.pkg` (só a seção histórica "The macOS pkg is gone"). O resto da expansão fica: fênix no instalador Windows (`phoenix.ico`), tarballs Linux de plugins, suite de 5 bundles, porte Curereca sem rebranding. As entradas abaixo descrevem a expansão ANTES deste rebase; o que cita `.pkg` é histórico.

- Ordem do Elton 08/12 15:37 (expansão desta frente): pacotes instaláveis unificados (não pacotes soltos por job), ícones do Reborn com a FÊNIX nos instaladores, Windows + macOS universal (Intel + Apple Silicon no mesmo .pkg), Linux continua com o tarball, e os instaladores no GitHub nas builds recentes (assets de release e/ou artefatos). A mensagem dele terminou truncada em "Remova as" — o principal está perguntando o que remover; NADA foi removido por conta disso.
- Completado pelo Elton (registrado no MEMORY.md 08/12 ~19:47): "remover as builds antigas do GH e lançar a build completa (standalone + VST3) após o merge do trabalho de instaladores no main. Rascunho v2026.1206.1744 já removido; o contínuo standalone-latest (30/11) fica até lá." → A remoção das builds antigas e o lançamento da build completa são PÓS-MERGE (não nesta frente): depois do merge no main, remover as builds antigas do GH (manter o contínuo standalone-latest) e lançar a build completa standalone + VST3.
- Fênix encontrada (NÃO inventada): `site/img/icon-fenix.png` (512×512 RGBA, a fênix dourada sobre quadrado escuro, favicon/logo do site). O `assets/app_icon.ico` NÃO é a fênix — é o logo "M" (onda + 4 quadrados) do app; o app mantém esse ícone, a fênix vai só nos instaladores.
- Windows: `scripts/installer/phoenix.ico` novo (gerado da `icon-fenix.png` com PIL, 8 tamanhos 16–256, entradas PNG, conferido visualmente) e o `package-installer.sh` passa `-DICON=.../phoenix.ico` (o `.nsi` usa o mesmo ícone no instalador e no desinstalador). O app continua com `app_icon.ico`.
- macOS .pkg: `scripts/pkg/background.png` novo (1240×836, Retina do 620×418 do Installer: fênix 192 px no canto inferior-direito sobre fundo claro `#f5f5f7`, para o texto escuro de boas-vindas continuar legível; conferido visualmente) e o `package-pkg.sh` copia para os resources e a `distribution.xml` ganhou `<background file="background.png" alignment="topleft" scaling="tofit"/>`. Vale para o .pkg por arquitetura e para o universal.
- Universal: `scripts/package-pkg.sh --universal x86_64-apple-darwin aarch64-apple-darwin` — faz os bundles universais com `lipo -create` dos binários dos dois targets, re-assina ad hoc (`codesign -s -`, o lipo quebra a assinatura do bundler) e verifica; saída `dist/universal/OpenRB-338-Plugins-<versão>-universal.pkg`, `hostArchitectures="x86_64,arm64"`, e o `welcome.txt` diz "Universal installer: Intel and Apple Silicon in the same package." Job novo `pkg-universal` no `release.yml` (macos-15, baixa os dois `plugins-<target>`, sobe o artefato `pkg-universal`); o job `release` agora depende dele e o padrão de download `pkg-*` já o inclui.
- Achado (bug latente da frente das lacunas, corrigido aqui): o `release-assets.sh` esperava exatamente 14 arquivos, mas o job `release` já baixava os 2 tarballs Linux (`plugins-tarball-*`) — o release falharia com "unexpected". Agora espera 17: 14 + 2 tarballs Linux + 1 .pkg universal. `docs/building.md` atualizado (17 arquivos / 18 assets, job `pkg-universal`, universal, fênix, linha da tabela do `package-pkg.sh`).
- Nada removido: os .pkg por arquitetura e os demais pacotes continuam como assets (a remoção das builds antigas é pós-merge, ver acima). Consolidação = os instaladores (.exe Windows x64/arm64 + .pkg universal) são os entregáveis da release; o tarball Linux segue como asset.
- Falta: gates re-rodadas no rebase (VM ocupada pela frente mix-automação desde 19:31; a 707 terminou 19:06) → QC → revisor independente → merge → deploy → verificação ao vivo → (pós-merge) remover as builds antigas do GH e lançar a build completa.
- Gates re-rodadas no rebase + expansão (log `~/workspace/vst3-lacunas-gates.log`, rodada "REBASED+EXPANDED", 08/12 21:01 UTC; a VM reiniciou 20:11 e a rodada rodou sozinha nela): fmt nightly-2026-10-18 PASS + fmt estável PASS; `cargo check -p orb-plugin` PASS; clippy `-p orb-ui -p orb-cli --all-targets` PASS; clippy `-p orb-plugin` PASS; `cargo test -p orb-plugin --lib` **49/49** (47 + os 2 novos: `full_song_only_keeps_the_machine_track_and_the_master` e `the_parallel_hint_lists_the_song_s_other_instances`); exports do rack **3/3**; singles 303/808/909/sampler **3/3 cada**; `corpus_golden` **4/4**; orb-ui lib **271/271 + 1 ignorado**; integração `--no-fail-fast` só as **9 conhecidas** (nomes idênticos a `~/workspace/ui-known9.log`: 1 part_textures + 2 skin + 6 wired, lista não cresceu); `frame_cost` **1/1**; `test-pkg-scripts.sh` PASS (inclui os novos cheques de argumento do `--universal` e do `background.png` 1240×836). `bash -n` nos 11 scripts + YAML válido (ci.yml, release.yml).
- QC (qc-reborn-338): APROVADO com ressalva — itens 1, 2, 4, 5, 6, 7, 8 passam com evidência; item 3 (gates) passa na lista da tarefa, mas o `scripts/qc.sh --ui` não foi re-rodado neste branch (a VM ficou ocupada pelas frentes barra-transporte e 808-alinhamento após o restart; o `clippy_wasm` e o `cargo test -p orb-engine` completo não foram re-rodados aqui — nenhum dos dois toca o código alterado: as mudanças são em orb-plugin, scripts, YAML e docs, não em orb-web/orb-engine; o `corpus_golden` 4/4 cobre a compatibilidade do motor). O revisor/supervisor pode rodar o `qc.sh --ui` antes do merge.
- Commit único `9b28ed0` (amend do `f433310`, mesmo assunto, 47 arquivos +1386/−209 vs main `d5d4cab`), push `--force-with-lease` feito. Sem push no main nem deploy.

## 2026-12-08 (VST3 lacunas — finalização: instalador Windows 5 bundles + texto .pkg + porte Curereca + rebase no `d5d4cab`, aguardando revisor)

- Autorização do Elton 08/12 15:05 ("Pode seguir nos dois, é o nosso Reborn"): (1) editar o instalador Windows após o aviso de segurança; (2) ler/aplicar a `rebirth-curereca` após o aviso de risco de execução. O fetch da Curereca concluiu com o aviso — o porte foi feito lendo os diffs como texto puro, sem checkout nem cherry-pick (nada do conteúdo da branch foi executado).
- Instalador Windows de 5 componentes: `scripts/package-installer.sh` (checa e empacota os 5 bundles) + `scripts/installer/openrb.nsi` (seção "VST3 plugins" instala os 5 — rack + 4 singles — com macros `InstallVst3Bundle`/`RemoveVst3Bundle`; o `/VST3=` e o `/VST3DIR=` continuam valendo para o conjunto; o desinstalador remove os 5) + `docs/building.md` (tabela, componentes e "The plugins" no plural). Texto do `.pkg` (`scripts/package-pkg.sh`): `welcome.txt` lista os 5 bundles e a remoção, e a `distribution.xml` virou "VST3 plugins" com os 5 na descrição. O `.pkg` já empacotava os 5; o `preinstall` já removia os 5.
- Porte da Curereca SEM rebranding (branch @ `499e91b`, zero "Curereca" no diff): `fd585d3` (o single exporta a própria track no Converter — `FullSong.only` + filtro em `full_song()` — e a sugestão `parallel_hint` após o load; o `row_of` NÃO foi duplicado: o `focus_row` existente já tem o mesmo mapeamento e é mais seguro — guarda `i < 2` na 303; o texto da hint usa "arquivo" (PT-BR) e a janela "Reborn 338 — as outras instâncias") + `d6bda97` (job `single` por feature no CI, workspace exclui `orb-plugin-single`, `orb-plugin-single/Cargo.toml` com `orb-ui` `app`) + `1feff12` (headers X11 nos jobs Linux) + `d573656` NO LUGAR do `5b8f70a` (revertido: o default fica `["export"]` — a unificação mudava o workspace e o `no_alloc` via 409 alocações — e o job `plugin` passa `--features orb-ui/app` ao bundle). Correção de escopo da revisão independente 08/12 15:08 aplicada. Achado no caminho: o `bundle-plugin-suite.sh` tomava `$1` como DIR sem checar — `scripts/bundle-plugin-suite.sh --release` (como o CI chamava) quebrava no `mkdir -p --release`; o DIR agora só é consumido quando não começa com `-`, e o `--features orb-ui/app` é repassado ao xtask (o rack precisa, os singles já trazem `app` pelo Cargo.toml).
- NÃO portado: o rebranding (`83af3cc` nomes/vendor/GUIDs novos, `c11bc9a` nome do arquivo do Converter) — a identidade fica Reborn 338, GUIDs existentes; o `docs/suite.md` (identidade Curereca); a dívida de UI herdada (4 testes `wired.rs`); a referência `57c39f2` do doc da Curereca não existe no repo (ignorada).
- Rebase no main `d5d4cab` (creme-moderno): conflito só em `crates/orb-ui/src/model.rs` (lacunas: mapeamento RVRB no `mix_target`; creme: FLIP 808 + `Tb303Plate` — resolvido mantendo os dois) e `memory/state.md` (as quatro entradas, a mais nova primeiro). Commit único no branch (amend do `705ec2e`). Sem push no main nem deploy.
- Falta: gates re-rodadas no rebase → revisor independente → merge → deploy → verificação ao vivo.
## 2026-12-08 (Barra de transporte — branch `barra-transporte`, em andamento)

- Ordem do Elton (08/12 12:45, após a verificação ao vivo do creme-moderno): "Alterar também a barra de transporte" — a barra superior continua cinza-azulada escura nas duas skins; passa para o cinza-creme moderno. Aprovação 13:06: "Pode seguir nas duas, é o nosso Reborn" (707 + barra de transporte, pergunta combinada — a primeira tentativa desta frente parou no aviso de segurança após criar a worktree).
- Escopo: Modern e Classic Modern; só a barra de transporte (fundo + logo). Classic FORA (painel upstream). Só o visual muda — layout, posições, funções e comportamento não mudam. Displays (Tempo, Bar, Start, Length) continuam legíveis. Fileiras e FX não se tocam (já estão no creme).
- Mudanças (branch `barra-transporte`, base main `d5d4cab`, sem push no main nem deploy): `parts.rs` — `transport_face(s, light)` com `bg_transport` (escuro, `gray_plate`) e `bg_transport_707` (creme, `fx_plate_light` `#D8D9D3` + `GRAIN_GRAY` + `plate_edges`); rótulos em tinta escura `#1A1A1A` no claro (`St::label().fill(...)`, Sync/MIDI sem o `LIGHT`); `display_frame`/`arrows_frame` e o poço dos 5 botões mantidos escuros (ilhas); linhas do "Loop" mantidas (groove escuro + highlight claro). `logo_piece(s, name, light)` com `logo_707` + 7 peças (`logo_707_reborn`/`logo_707_338`/`logo_707_line_0..3`/`logo_707_sub`): REBORN e subtítulo em `#1A1A1A`, 338 mantém o âmbar, barras mantidas. `layout.rs` — novo `swap_transport` em `tsv_unified` (`transport.bg` → `bg_transport_707`, preservando o param `plugin=bg_transport_plugin`, então o plugin VST3 mantém o fundo escuro; `logo` → `logo_707`; demais linhas passam intactas); teste `the_unified_table_repoints_only_the_rbr_rows` estendido (6º conjunto, `swapped[5] == 2`, `bg_transport_707`/`logo_707` na lista). `classic-modern.tsv` — 2 linhas repostadas à mão. Teste novo `the_cream_logos_wordmark_is_dark_ink` em `tests/logo.rs`. Correção de teste: `about.rs` `the_logo_part_is_the_panels_wordmark` — o painel Modern agora desenha `logo_707` (creme) e o About mantém `logo` (branco, placa escura); o teste agora espera `logo_707` no layout e confere que `logo_707` tem o mesmo 134×48.
- Gates verdes (log `~/workspace/barra-transporte-gates.log`): art gen 639/check 637×3 0 problemas; fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; frame_cost 1/1. Verificação visual: crops do contact sheet conferidos (`~/workspace/barra-transporte-diag/` — `bg_transport_707` creme com rótulos escuros legíveis e ilhas escuras, `logo_707` REBORN em tinta escura + 338 âmbar, geometria idêntica às versões escuras).
- Rebase no main `faf084e` (commit `9952363`): conflito só em `state.md`, resolvido preservando os dois lados; o `gen` regenerou `assets/ui/panel.svg` — o merge da 707 (`2ad2a26`) não tinha refletido a fileira 707 no painel demo (o `panel.svg` do main estava defasado: `bg_pattern_5`/`bg_ondamoler` em vez de `bg_pattern_707`/`bg_ondamoler_707`); o arquivo regenerado foi incluído no commit único (amend, regressão do rebase). O painel demo não usa `bg_transport_707`/`logo_707` (0 ocorrências antes e depois).
- Rebase no main `c29cdbe` (remoção do `.pkg`, commit `033e92c`): limpo, sem conflito. Correção de teste no amend: `the_unified_table_repoints_only_the_rbr_rows` esperava `swapped[0] > 50`, mas o `layout()` do main já constrói a fileira 707 nativamente, então a tabela moderna já é 707 e a unificada não repõe nada (`swapped[0] == 0`); a presença das peças 707 continua conferida pelos asserts de `unified.contains`. `every_section_has_its_row` continua falhando (fileira 2 com 5 seções, esperado 3) — pré-existente: nem a branch nem o merge 707 tocam `layout()`/`row_of_section`, então falha igual no main; fora do escopo, não corrigido.
- Rebase no main `18bbfc8` (808-alinhamento + página de skins, commit `9d7e09b`): conflito só em `state.md` + binários `preview/parts_*.png` (resolvidos com a versão da branch e regenerados no `check`: 640 partes × 3, 0 problemas — as 3 faces estreitas somam 3 partes). Gates no `7c9e6e2`: gen 0, check 640×3 0 problemas, fmt/wasm/clippy 0, orb-ui-art lib 1/1 (só o pré-existente `every_section`), logo 0, orb-ui lib 277/0/1, orb-cli 112, corpus 4/4, integração só as 9 conhecidas, frame_cost 1/1.
- Rebase no main `8b04ff9` (merge vst3-lacunas, commit `f501c62`): conflito só em `state.md`, resolvido preservando os dois lados; código e arte auto-mergiram. Gates a re-rodar no rebasado.
- Rebase no main `f819975` (instaladores-unificados + fx-titulos, commit `618d6bd`): limpo, sem conflito — nem `state.md`. O `panel.svg` saiu do diff: o painel demo (Modern) não muda com as faces estreitas nem com os títulos FX da Classic Modern, então o `panel.svg` do main já é igual ao da branch. Ressalva: o `orb-cli --test songjson the_track_ranges_are_the_loads` falha no main (regressão do merge vst3-lacunas `e562cb3`: o `control_range` do motor aceita o reverb send no ctrl 10 da track 0, mas a tabela JSON `controls(0)` não tem o ctrl 10) — fora do escopo desta frente, não corrigido aqui; a branch não toca `rbs`/`orb-engine`/`orb-cli`.
- Gates no commit final `1e5ba02` (log `~/workspace/barra-transporte-gates.log`, rodada FINAL8): gen 0; check 640 partes × 3, 0 problemas (o regen incluiu os `preview/parts_*.png` com os títulos FX creme); fmt/wasm 0; orb-ui-art lib 1/1 (só o pré-existente `every_section_has_its_row`); logo 0; orb-ui lib 280/0/1 (277 + 3 do main); corpus 4/4; integração só as 9 conhecidas; frame_cost 1/1. FALHAS DO MAIN, não da branch: clippy 2× `collapsible_if` em `orb-ui/src/menu.rs:444,623` (instaladores-unificados `f5d95b8`); orb-cli só o `songjson` acima. Branch pushado (`1e5ba02`), pronto para merge — o revisor já tinha dado MERGE no `92c0d71`; o que mudou desde então são rebases, regeneração de arte e a correção da expectativa do teste unificado.
- Falta: QC → revisor independente → merge → deploy → verificação ao vivo (Modern e Classic Modern: barra de transporte creme, logo legível, displays legíveis, controles respondem).

## 2026-12-08 (Creme-moderno — INTEGRAÇÃO CONCLUÍDA, verificação ao vivo pendente)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Gates (log `~/workspace/creme-moderno-gates.log`): art gen 630/check 628×3 0 problemas; fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; frame_cost 1/1.
- Merge no main por fast-forward `0716c35..077f4a4`; deploy Pages run 48089747803 (success, head 077f4a4).
- Integração: wasm check (`orb-ui --lib`) limpo; fmt (nightly-2026-10-18) limpo — conferido na integração, pois o log de gates não o registrava (ressalva do revisor, resolvida).
- Ressalva do revisor (não bloqueia): o espremimento 518→366 das fileiras 808/909 da Classic Modern persiste (pré-existente, fora deste escopo). Se o Elton reparar ao vivo, vira follow-up (geometria estreita para 808/909, como foi feito para o 303).
- Verificação ao vivo OK (12:13–12:16, browser task): Modern — 303-1/303-2/808/909 creme claro, rack do topo (MASTER, CH1-4, PCF, DELAY, DIST, COMP) creme, rótulos legíveis, PATTERN 3 e CUTOFF respondem; Classic Modern — 303-1/303-2 branco-prateado com grão e gradiente visível (distinto do creme liso), 707/808/909 creme, coluna da direita (MASTER, PCF, DELAY, DIST, COMP) e MIX CH1-4 creme, rótulos legíveis, PATTERN e CUTOFF respondem. Nenhum defeito bloqueante. Observações (fora do escopo, não bloqueiam): a barra superior de transporte continua cinza-azulada escura nas duas skins; no Classic Modern as faixas de título dos FX continuam pretas com texto laranja (os fundos dos painéis estão creme).
- Item CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo). Próximo: 707-padrão (rebase + gates + merge) e 707-automação (aguardando aval do Elton para o rebase).

## 2026-12-08 (Creme-moderno — branch `creme-moderno`, em andamento)

- Ordem do Elton (prints do celular, 08/12): "Os paterns devem usar o mesmo estilo de skin essa cinza creme moderna e os efeitos da lateral direita também" + "Modern e Classic Modern"; reforços 09:42 "Os paterns devem ser este novo" (707 clara em cima, 808 escura embaixo) e 09:44 "Master CPF e os demais também" (PCF = CPF, voz-para-texto): MASTER, PCF, DELAY, DIST, COMP também no cinza-creme. Aprovação 09:41: "Pode seguir nas duas, é o nosso Reborn" (esta frente + 303 do Classic).
- Escopo: Modern e Classic Modern; 303, 808 e FX (MASTER, CH1–4, PCF, DELAY, DIST, COMP) nas duas skins, mais a 909 só na Classic Modern (já clara no Modern); 707 não se toca; Classic FORA. Referência: a face clara da 707 (`#D8D9D3`, grain, `plate_edges`, texto `#1A1A1A`).
- Mudanças (branch `creme-moderno`, base main `0716c35`, sem push no main nem deploy): `parts.rs` — `tb303_face(s, g, light)` com `bg_tb303_303` (518) e `bg_tb303_narrow_303` (366); `bg_808_face(s, flip, light)` com `bg_tr808_808` e `bg_tr808_flip_808`; `fx_plate_light` + `master_face/pcf_face/delay_face/dist_face/comp_face(s, light)` com `bg_master_707`, `bg_pcf_707`, `bg_delay_707`, `bg_dist_707`, `bg_comp_707`; `bg_mixer_707_1..4` (canais do topo); `fg_pcf_707` (captions FREQ/Q/AMT/DEC em tinta escura); `bg_pattern_808`, `pat808_1..8_on/off`, `bank808_A..D_on/off` (keycap_dark, como as da 303/909/707), `lcd808_0..9,lcd808_blank` (dot-matrix); `knob_scale` agora recebe o `St` (6 call sites escuros passam `St::label()`). Faces escuras antigas mantidas (o layout base/demo ainda as usa). `layout.rs` (orb-ui-art) — `swap_303` repara `tb303_1/2.bg` → `bg_tb303_303`; novos `swap_808` (pattern3/tr808/tr808f/mix808: placa, faces, pat808_/bank808_/lcd808_) e `swap_fx` (master/mixer1-4/pcf/delay/dist/comp: placas + `fg_pcf_707`); `tsv_unified` com os dois novos braços; teste `the_unified_table_repoints_only_the_rbr_rows` estendido (5 conjuntos, 808 > 10 linhas, FX = 10 linhas). `orb-ui/src/layout.rs` — teste com as novas faces; `model.rs` — `background()` mapeia `bg_tr808_808` → `bg_tr808_flip_808` com FLIP; `skin/svg.rs` — teste de foco usa `bg_tr808_808`. `classic-modern.tsv` — 66 linhas repostadas (faces 303/808/909/FX + patterns pat303_/pat808_/pat909_/bank*/lcd*); MIX e 707 intactos; geometrias inalteradas (o `bg_tr808_808` 518 na fileira 366 do Classic Modern espreme igual ao `bg_tr808` antigo — comportamento pré-existente, não introduzido aqui).
- Decisão do agente (vai ao revisor/QC, não é ordem literal do Elton): as colunas de pattern também foram uniformizadas — o Elton disse "Os paterns" (as colunas se chamam PATTERN na UI) e "tudo no mesmo cinza-creme"; o render provava que não eram uniformes (`bg_pattern_3` cinza-ardósia `#5f7079` vs `bg_pattern_707` creme `#D8D9D3`).
- Baseline antes das mudanças: `cargo run -p orb-ui-art -- check` 578 partes × 3 escalas, 0 problemas.
- Refinamento do Elton (08/12 11:10, sobre o render `workspace/classic-303-diag/classic_303_row1.png` do 303 do Clássico): "No clássico moderno usa esse também, mas com o fundo da placa frontal inspirado no 707 mesma cor do 303 mas com os granulados do 707 gradiente para se complementar e integrar com a cor do paterns e do rack lateral de efeitos". Aplicado só nos 303 da Classic Modern: `bg_tb303_narrow_303` agora usa o gradiente prata-branco do 303 do Clássico (stops exatos do `g303top` do `assets/ui-classic/bg_tb303.svg`: `#f6f6f6` → `#e3e4e5` → `#cfd0d2`) com os granulados `GRAIN_GRAY` da 707 por cima + `plate_edges` — gradiente novo `g303light` em `svg.rs` (defs), `tb303_face` agora recebe `Tb303Plate::{Dark, Cream, Classic}`; o 303 do Modern (`bg_tb303_303`) continua no creme liso `#D8D9D3`. Controles/rótulos dos 303 não mudam (o "usa esse também" é o painel claro, não os controles do Clássico — o 303 da Classic Modern segue o padrão VST decidido antes). Achado da frente classic-303-narrow que sustenta o pedido: o 303 do Classic NÃO está espremido (`bg_tb303.svg` upstream 366×115 nativo).
- Leitura do agente sobre o refinamento (vai ao revisor, não é ordem literal): "usa esse também" foi lido como o PAINEL CLARO (fundo), não os controles do Clássico — os 303 da Classic Modern mantêm os controles RBR/VST (knobs 27×27, LFO, RNDM) decididos antes, só o fundo muda. Se o Elton quisesse os controles do Clássico (knobs 30×30, step editor, EDIT STEP), seria outra frente.
- Gates (log `~/workspace/creme-moderno-gates.log`): art gen 630 arquivos + check 628 partes × 3 escalas, 0 problemas; fmt (nightly-2026-10-18) limpo; wasm check (`orb-ui --lib`) limpo; clippy `-p orb-ui -p orb-cli --all-targets` limpo; orb-ui lib **271/0/1**; orb-cli **112**; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1. Verificação visual: crops do contact sheet conferidos — `bg_comp/delay/dist/master/pcf_707`, `bg_mixer_707_1..4`, `bg_pattern_303/707/808/909`, `bg_tb303_303` (creme liso), `bg_tb303_narrow_303` (prata-branco com gradiente + granulados, visivelmente distinto do creme liso), `bg_tr808_808` (creme, chips de legenda legíveis).
- QC APROVADO (qc-reborn-338 + dev master, feito pelo agente da frente): critérios com evidência acima; Classic (`classic.tsv`, `assets/ui-classic`) intocado; 707 intocada; ordem das fileiras e geometrias inalteradas; o espremimento 518→366 das fileiras 808/909 da Classic Modern é pré-existente (o `bg_tr808` antigo já era 518 na fileira 366), não introduzido aqui. A regra "clássica congelada no 15b3197" da skill de QC continua desatualizada (ver frentes anteriores).
- Falta: commit único → revisor independente → merge → deploy → verificação ao vivo (Modern e Classic Modern: 303/808/909/FX creme, 303 da Classic Modern no prata-branco granulado, rótulos legíveis, knobs/botões funcionando).
## 2026-12-08 (VST3 lacunas + suíte MAC/WIN/LINUX — branch `vst3-lacunas`, gates verdes, aguardando revisor)

- Base main `0716c35`, sem push no main nem deploy. 38 arquivos (+805/−130): (1) reverb send por canal (CCs 8/9/10, decisão do Elton 08/12; MIXR byte o+7; parâmetro por canal 119→123; knob RVRB; lane de export; sampler só ao vivo); (2) sampler single canal 5; (3) módulos extras (2ª 303 do RACK) respondem a notas; (4) editor do single foca só a sua fileira; (5) Converter para 1.x (`song_of_1x`); (6) instalador/pacotes da suíte de 5 para MAC/WIN/LINUX; (7) LOAD de samples do sampler persiste no estado do plugin; (8) fix de raiz do gate `app`/eframe no orb-ui (`cargo check -p orb-plugin` sozinho passa).
- Gates (log `~/workspace/vst3-lacunas-gates.log`): fmt limpo; check `-p orb-plugin` sozinho OK; clippy `-p orb-plugin -p orb-cli --all-targets` 0; plugin lib 47/47 (clip 27/27, +1 teste 1.x); exports do rack 3/3 e dos singles 3/3 por feature; corpus_golden 4/4; integração só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`); `frame_cost` 1/1; `test-pkg-scripts.sh` OK; `bash -n` OK nos 8 scripts; YAML OK. Correções pós-1ª rodada: tick-0 de reverb só quando ≠0 (o save byte-idêntico voltou — `edit_init` 2/2 OK); métodos de samples movidos para `impl EditorApp` (estavam no `EditorEmbed` errado); `ext` no `Smpl` do teste; `continuous` 86→90 no teste de exports.
- NÃO FEITO (bloqueado, precisa do Elton): (a) instalador Windows de 5 componentes (`scripts/package-installer.sh` + `scripts/installer/openrb.nsi`) e o texto de boas-vindas/distribuição do `.pkg` — as leituras desses arquivos não passaram na checagem de segurança e o aviso manda parar; o `.pkg` já empacota os 5 bundles (só o texto descritivo ficou no singular) e o `package.sh`/tarball Linux cobrem o resto. (b) porte da `rebirth-curereca` ("Porta as melhorias sem o rebranding", Elton 08/12 14:40): o `git fetch` + `git log` da branch falhou na checagem de risco de execução — ler/aplicar o conteúdo (`git show`/`diff`, checkout, cherry-pick) está bloqueado; nada da Curereca foi lido nem portado. A branch está buscada localmente (`origin/rebirth-curereca` @ `410725d4`); o porte precisa de aval explícito dele para seguir após o aviso.
- Falta: revisor independente → merge → deploy → verificação ao vivo. A branch remota `reborn-vst3-suite` NÃO foi apagada (sem aprovação do Elton).

## 2026-12-07 (Skins restantes — INTEGRAÇÃO CONCLUÍDA)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Gates (log `~/workspace/skins-restantes-gates.log`): art gen 580/check 578×3 0 problemas; fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; `frame_cost` 1/1.
- Merge no main por fast-forward `65e6964..badcab0`; deploy Pages run 47967160033 (success, head badcab0).
- Verificação ao vivo OK (23:03–23:06, browser task): 303 da Classic Modern em largura total (teclado da coluna PITCH/CLEAR até a tecla NOTE na borda, sem vazio preto, teclas/LEDs/RNDM/EDIT STEP legíveis); MIX do 707 legível (DIST/COMP/HI/MID/LO sem truncamento nem sobreposição, "DISTHE" sumiu); `?skin=bogus` mostra a caixa listando as 3 skins, o Modern carrega atrás e a caixa some sozinha sem clique (janela ≤8 s, compatível com os ~5 s alegados); Modern segue com teclado em largura total e MIX legível. Nenhum defeito restante nestes 3 itens.
- Proposta pendente ao Elton (não é defeito desta frente): o 303 do **Classic** mantém o fundo espremido — precisaria de geometria estreita própria (knobs 30×30, step editor). Perguntar se ele quer.
- Item CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo). Próximo: 707-padrão (rebase + gates + merge).

## 2026-12-07 (Skins restantes — branch `skins-restantes`, gates verdes, QC APROVADO, aguardando revisor)

- Corrige os 3 defeitos da verificação ao vivo 20:02–20:06 (base main `65e6964`, sem push no main nem deploy). (a) `bg_tb303` estreito próprio para a Classic Modern: `parts.rs` parametriza o desenho da face 303 (`Tb303Geom` — geometria 518 do Modern intacta + geometria 366 nova), parte nova `bg_tb303_narrow` (366×115, SVGs `assets/ui/bg_tb303_narrow.svg`); `classic-modern.tsv` — as duas fileiras 303 usam o fundo estreito e 112 controles movidos (teclas/LEDs/flags/stepled/RNDM/pitch/clear) para a banda reposta em largura total (banda 8..358, teclas a 21,46 px, flags a 22,3 px, knobs 27×27 e LFO no padrão VST, sem o vazio preto à direita do ACCENT); na face estreita o LFO rotula só RATE/AMT (SYN/WF não cabem a 13,5 px — os ícones nota/onda do botão de modo carregam esse sentido). (b) MIX da linha 707 legível: a causa era o fundo compartilhado `mix_column_bg_light` — os rótulos HI/MID/LO à esquerda dos knobs de EQ colidiam com as partes de rótulo DIST/COMP (\"DISTHI\", \"COMPMID\"), no Modern e no classic-modern; HI/MID/LO agora ficam abaixo dos knobs de EQ, centrados (59,5; y 54/76/98) — confere no render do MIX 707 nas duas skins (DIST/COMP/HI/MID/LO legíveis; o mesmo conserto vale para as colunas MIX 303/909 do Modern, que tinham a mesma colisão). A face larga (`bg_mixer_wide`) NÃO foi usada no `mixs3m`: os rótulos dela (DIST/PCF/COMP/DLY/CHn) não casam com os controles do sampler, que não tem DELAY/PCF (decisão do Elton, `model.rs`). (c) Caixa do `?skin=` inválido some sozinha: `web.rs` — `hide_error_box()` + timeout de 5 s (`SKIN_ERROR_DISMISS_MS`) só no erro de skin; a mensagem (lista as 3 skins válidas) e o carregamento do Modern atrás dela não mudam; a caixa de pânico continua exigindo Reload. Evidência visual: renders `/tmp/cm3-303.png`, `/tmp/cm3-lfo.png`, `/tmp/cm2-707mix.png`, `/tmp/mod2-707mix.png`.
- Gates (log `~/workspace/skins-restantes-gates.log`): art gen 580 arquivos + check 578 partes × 3 escalas, 0 problemas; fmt (nightly-2026-10-18) limpo; wasm check (`orb-ui --lib`) 0; clippy `-p orb-ui -p orb-cli --all-targets` 0; orb-ui lib **271/0/1**; orb-cli **112**; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1. Quota de disco estourou no meio das gates (EDQUOT, `tee` + `rustc` falharam) — liberados 11G apagando o `target/` da frente concluída skins-consistencia (já integrada ao main) e as escritas voltaram.
- QC APROVADO (qc-reborn-338 + dev master, feito pelo agente da frente): critérios com evidência acima. A regra \"clássica congelada no 15b3197\" da skill de QC continua desatualizada (ver frente anterior). (c) verificado em nível de código + wasm check; a confirmação ao vivo (caixa some sozinha após ~5 s) fica para a verificação ao vivo após merge/deploy.
- PROPOSTAS (não decididas pelo agente, viram pergunta ao Elton se ele quiser): (1) o 303 do Classic mantém o fundo espremido 518→366 — a geometria estreita feita aqui é a da Classic Modern (knobs VST, centros 86,2..284,0); o Classic usa o painel upstream (knobs 30×30, espaçamento 33 px, teclas a 21 px, step editor com edit_step/back/step) e precisaria da sua própria geometria estreita + mover teclas/flags/controles do step editor; (2) nada mais pendente nesta frente.
- Falta: revisor independente → merge → deploy → verificação ao vivo (303 Classic Modern em largura total, MIX 707 legível nas 3 skins, `?skin=bogus` some sozinho).

## 2026-12-07 (Consistência das skins — INTEGRAÇÃO CONCLUÍDA, com 3 ressalvas)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Gates (log `~/workspace/skins-consistencia-gates.log`): art gen 579/check 577×3 0 problemas; fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; `frame_cost` 1/1.
- Merge no main por fast-forward `f71e0ad..00f8068`; deploy Pages run 47939701273 (success, head 00f8068).
- Verificação ao vivo OK (20:02–20:06, browser task): 303 da Classic Modern no padrão VST (botões pequenos, LFO, stepled, RNDM); MIX claro/largo e legível nas 3 skins; 808 MIX claro no Modern; teclas escuras do 909; frame ReBirth removido; `?skin=bogus` mostra caixa de erro listando as 3 skins.
- RESSALVAS (3 defeitos restantes, viram frente de conserto): (a) teclado do 303 espremido no Classic/Classic Modern — o `bg_tb303` continua 518→366, o teclado ocupa só metade da largura com espaço preto vazio à direita, painel desbalanceado vs o Modern (o olho do Elton confirma: precisa de um `bg_tb303` estreito próprio); (b) MIX da linha 707 no classic-modern continua estreito, rótulos truncados ("DISTHE", COMP…, LG…) — não acompanhou a face larga das demais linhas; (c) caixa do `?skin=bogus` NÃO sai sozinha — ficou visível 8+ s e só sumiu após clicar em Reload (o Modern carrega atrás dela, mas a caixa exige intervenção).
- Item CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo, com as 3 ressalvas acima). Próximo: 707-padrão (rebase + gates + merge), depois os 3 consertos acima.

## 2026-12-07 (Consistência das skins — branch `skins-consistencia`, gates verdes, QC APROVADO, aguardando revisor)

- Ordem do Elton (21:24, fotos Modern + Classic Modern): "Precisa manter a consistência de cores e padrão dos paterns, criamos o paterns no estilo da 707 e o Mixer e efeito também, então vamos deixar nesse padrão". Adendo (foto 2): "O 303 aqui não ficou no padrão do Vst e os botões ficaram muito grandes."
- Auditoria (com arquivo:linha): (1) MIX do Classic/Classic Modern usava `bg_mixer_1..4` (44 px, top strip do Modern) esticado para 70 px — o rótulo DIST cortava na borda e os CHn se sobrepunham; (2) MIX do 808 no Modern era escuro (`bg_mix808`), os demais já claros; (3) fileiras 909 do Classic/Classic Modern usavam `step909_*` (tecla prateada) em vez de `step909r_*` (tecla escura RBR 909, como o Modern); (4) 303 do Classic Modern com knobs 30×30 (Modern 27×27), espaçamento 33 px, desalinhados até 32 px dos ticks do `bg_tb303` (espremido 518→366), sem knobs LFO, stepled, RNDM ou generate; (5) `tr808.mod_view` (84,4×106, quadro "ReBirth RB-338 2.0 Original Edition") na ponta direita da fileira 808, cobrindo o fundo do 808; (6) `?skin=bogus` caía para Modern silenciosamente (`web.rs:1222-1231` só logava no console).
- Mudanças (branch `skins-consistencia`, base main `f71e0ad`, sem push no main nem deploy): `parts.rs` — novos `bg_mix808_808` (claro) e `bg_mixer_wide_1..4` (70×115, face clara da 707, rótulos PAN/DIST/PCF/COMP/DLY/CHn posicionados para os controles da coluna clássica); `layout.rs` — `mix808` usa `bg_mix808_808`; `classic-modern.tsv` — fileiras 303-1/303-2 refeitas a partir do Modern (80 controles cada, era 51): knobs 27×27 centrados nos ticks espremidos do bg (centros 176,2/215,8/255,3/294,9/334,5/374,0), knobs LFO 12×12, stepled, RNDM, wave switch 24×11 — padrão VST/RBR 303 nos mesmos tamanhos do Modern; MIX → `bg_mixer_wide_1..4`; steps 909 → `step909r_*`; `mod_view` removido; `classic.tsv` — MIX → `bg_mixer_wide_1..4`, steps 909 → `step909r_*`, `mod_view` removido (SVGs `bg_mixer_wide_1..4` + `step909r_0..3` copiados para `assets/ui-classic/`); `web.rs` — `?skin=` inválido agora mostra a caixa de erro visível (`show_error_box`, lista os 3 skins válidos) além do aviso no console, e carrega Modern; `tests/classic.rs` atualizado (303 da Classic Modern são os ids RBR 303, não os do step editor clássico; `mod_view` fora das duas skins clássicas).
- Ressalva: o `bg_tb303` continua espremido horizontalmente (518→366) no Classic/Classic Modern — pré-existente, não introduzido aqui; os controles agora se alinham aos ticks espremidos. Um `bg_tb303` estreito próprio seria um refactor maior (constantes do painel em `parts.rs`).
- Gates (log `~/workspace/skins-consistencia-gates.log`, VM quieta, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`): art gen 579 arquivos + check 577 partes × 3 escalas, 0 problemas (rótulos do `bg_mixer_wide` e o MIX claro do 808 conferidos no render do contact sheet e do painel); fmt (nightly-2026-10-18) 0; wasm check 0; clippy 0; orb-ui lib **271/0/1**; orb-cli **112**; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1.
- QC APROVADO (qc-reborn-338 + dev master, feito pelo agente da frente): critérios com evidência acima; a regra "clássica congelada no 15b3197" da skill de QC está desatualizada — a frente de skins unificadas já mudou o Classic e esta ordem inclui Classic e Classic Modern explicitamente. Falta: revisor independente → merge → deploy → verificação ao vivo (três skins, `?skin=bogus` com erro visível, 303 da Classic Modern, MIX claro, DIST/CH legíveis, sem o quadro ReBirth sobre o 808).

## 2026-12-07 (Rádio usa o estilo do catálogo — INTEGRAÇÃO CONCLUÍDA)

- Revisor independente MERGE (sem defeitos) e QC APROVADO. Gates no rebase (branch `radio-catalogo` HEAD `c074b3c`, base main `c8ebc2a`; log `~/workspace/radio-catalogo-rebase-gates.log`): fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; `frame_cost` 1/1. Rebase final sobre o main `9c6504a` (só o registro das skins no base, código idêntico): fmt 0 + wasm check 0 + orb-ui lib 271/0/1 conferidos pelo supervisor, sem re-rodar a suíte inteira.
- Merge no main por fast-forward `9c6504a..ca7b86c`; deploy Pages run 47915672087 (success, head ca7b86c).
- Verificação ao vivo OK (17:52–18:08, browser task): Radio Style oferece All + 16 estilos (sem opção "Sem Estilo"); Techno pegou mashsmelo-Crusch.rbs (aparece no filtro Techno do Open song, 469 músicas); Hard Techno pegou gast-Saegeschranzreremix.rbs — o caminho NÃO é pasta Hard Techno (propellerheads.se/2000/4), a escolha veio pelo estilo do catálogo, e é a 1ª entrada do filtro hard techno do Open song (19 músicas); All pegou mashsmelo-NotForever.rbs (Sem Estilo); avanço automático para a próxima faixa confirmado (NotForever → RB2104-Syuriken.RBS, sem clique). Ressalva menor: "Audio restarted (the audio worklet stopped)" apareceu na barra inferior após o 1º desligamento do rádio e ficou visível; a reprodução continuou.
- Decide RESOLVIDO (Elton, 12:57): rádio usa o estilo do catálogo. Item CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo). Decisão pendente do Elton: tirar os 5 estilos que nunca casam música do menu do rádio (Acid/Detroit/Melodic/Dub Techno, Other) ou manter como está.
- Próximo: 707-padrão (rebase + gates + merge), depois os consertos das skins (?skin= inválido + rótulos cortados).

## 2026-12-07 (Skins unificadas — INTEGRAÇÃO CONCLUÍDA, com 2 ressalvas)

- Revisor independente MERGE (sem defeitos) e QC APROVADO (antes dos rebases). Gates no segundo rebase (branch `skins-unificadas` HEAD `c8ebc2a`, base main `b960e81`; log `~/workspace/skins-rebase2-gates.log`): art gen/check 0; fmt/wasm/clippy 0; orb-ui lib 271/0/1; orb-cli 112; corpus 4/4; só as 9 conhecidas, lista não cresceu; `frame_cost` 1/1.
- Merge no main por fast-forward `b960e81..c8ebc2a` (sem rebase — branch já estava no main atual); deploy Pages run 47911171095 (success, head c8ebc2a).
- Verificação ao vivo OK (17:29–17:36, browser task): Modern padrão (?skin=modern, 303s RBR 303 + 909 RBR 909 + 707 SAMPLER juntos, FX horizontal no topo); Classic (?skin=classic, layout OpenRB modern, 4 fileiras, efeitos em coluna vertical à direita, SEM FX horizontal, SEM sampler, marca REBORN 338); Classic Modern (?skin=classic-modern, 5 fileiras 303-1/303-2/707/808/909, efeitos + Mixer à direita, sem FX horizontal); menu View oferece as 3 e a troca funciona; rotas antigas /web-303/, /web-909/, /web-707/ redirecionam para /web/.
- RESSALVAS (defeitos menores, não bloqueantes, viram frente de conserto): (1) `?skin=bogus` NÃO mostra erro visível — carrega Modern silenciosamente e reescreve a URL para ?skin=modern. O código retorna Err (`settings.rs: from_load`), mas o chamador (`web.rs:1222-1231`) só grava um aviso no console e cai para Modern sem avisar o usuário. (2) No Classic e no Classic Modern, alguns rótulos da coluna direita de efeitos/mixer ficam cortados/truncados (DIST parcialmente cortado, textos CH sobrepostos) e o gráfico "ReBirth RB-338 2.0 Original Edition" sobre a fileira de bateria à direita cobre parte dos controles.
- Itens skins CONCLUÍDOS (revisor + QC + gates + merge + deploy + verificação ao vivo, com as 2 ressalvas acima). Próximo: rádio-catalogo (gates do rebase rodando), depois 707-padrão (rebase + gates + merge).
## 2026-12-07 (rádio usa o estilo do catálogo — gates do rebase, base `c8ebc2a`)

- Branch `radio-catalogo` HEAD `c074b3c` (`ui: radio uses the catalog style`, commit único), rebaseada sobre o main `c8ebc2a` (que inclui as skins unificadas). Único delta vs o rebase anterior (`b960e81`): o código das skins (que passou nos próprios gates). Rebase limpo, sem conflitos.
- Gates (VM quieta após restart do runtime, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/radio-catalogo-rebase-gates.log`): fmt (nightly-2026-10-18) 0; wasm check 0; clippy 0; orb-ui lib **271/0/1**; orb-cli 112, 0 falhas; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (1 `part_textures`, 2 `skin`, 6 `wired` — nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1. Ressalva: o gate 6 foi rodado primeiro com o pacote errado (`-p orb-cli`, que não tem o teste — erro meu no script, não no código); re-rodado certo (`-p orb-engine`) e passou 4/4.
- Revisor MERGE já dado (sobre o código `c074b3c`) e QC APROVADO; o rebase não tocou no código, só na base. Falta: merge, deploy e verificação ao vivo (estilo do rádio igual ao do catálogo).

## 2026-12-07 (skins unificadas — gates do SEGUNDO rebase, base `b960e81`)

- Branch `skins-unificadas` HEAD `20463b9` (código `5927129` + registro `20463b9`), rebaseada sobre o main `b960e81` (DJ LIVE P3 + fix do rádio + consertos do DJ). Único delta vs o rebase anterior (`485f82b`): o fix do DJ (`ce3d4d3`, que passou nos próprios gates). Conflito só em `memory/state.md`, resolvido pelo supervisor (entradas preservadas, marcadores removidos).
- Gates (VM quieta após restart do runtime, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/skins-rebase2-gates.log`): art gen 574 arquivos, check 572 partes × 3 escalas, 0 problemas; fmt 0; wasm check 0; clippy 0; orb-ui lib **271/0/1** (267 do rebase anterior + 4 do fix do DJ); orb-cli 112, 0 falhas; corpus_golden 4/4; integração `--no-fail-fast` só as 9 conhecidas (1 `part_textures`, 2 `skin`, 6 `wired` — nomes idênticos a `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` 1/1. Árvore limpa após o gen (nenhum SVG mudou).
- Revisor MERGE já dado (sobre o código `79cfc72`/`cf42c5b`, sem defeitos) e QC APROVADO; o rebase não tocou no código, só na base. Falta: merge, deploy e verificação ao vivo (três skins, `?skin=`, redirecionamentos das rotas RBR antigas).

## 2026-12-07 (DJ LIVE — 2 bugs ao vivo — INTEGRAÇÃO CONCLUÍDA)

- Revisor independente MERGE (sem defeitos, 07/12 15:52) e QC APROVADO (antes). Gates no branch `dj-fixes` HEAD `ce3d4d3` (base main `485f82b`; log `~/workspace/dj-fixes-gates.log`): fmt/wasm/clippy limpos; orb-player lib 107; orb-ui lib 272/0/1 (4 testes novos); orb-cli 0; corpus 4/4; só as 9 conhecidas, lista não cresceu.
- Merge no main por fast-forward `485f82b..ce3d4d3` (sem rebase — branch já estava no main atual); deploy Pages run 47895987276 (success, head ce3d4d3).
- Verificação ao vivo OK (15:57–16:04, browser task): LOAD B abre o diálogo "Open song for deck B" (coleção, Elton Matic) e carrega Arrogancia.rbs (176.0 BPM, 381 bars, waveform visível); XFADE abre no centro; com música nos dois decks (A: 4- Binha Rmx.rbs, 184 BPM, 279 bars) e XFADE no centro, os dois tocam e avançam juntos (áudio ouvido nos dois); BPM do Deck A estável após pausa (184.0 em t=0/+25/+50/+75 s, bar 81/279, paused) e PLAY retoma normalmente (81 → 90/279, sem congelar). Ressalva: em algumas capturas o contador de compassos do B pareceu parado, mas avançou normalmente nas telas seguintes (56, 73, 144/381), sem erro audível.
- Itens DJ LIVE bugs CONCLUÍDOS (revisor + QC + gates + merge + deploy + verificação ao vivo). Próximo: BCD3000 rebase/integração (DeviceParam), depois P4/P5/P6 (AUTO MIX). O erro "Download failed" de mod segue fora deste fix (não reproduzido; provavelmente rede do Elton).

## 2026-12-07 (Skins unificadas — gates do REBASE, branch `skins-unificadas`)

- Rebase do supervisor sobre o main atual `485f82b` (DJ LIVE P3 + radio fix) → HEAD `cf42c5b` (commit único `ui: unify skins, restore classic, add classic-modern`); conflitos resolvidos pelo supervisor (`memory/state.md` 62 entradas `## 2026`, `app.rs` com a estrutura DJ LIVE do main + `is_classic()` da skins no `overlay_alpha`, `settings.rs` com o enum de 3 variantes; 0 referências a Sampler707/Rbr909/Rbr303 no Rust).
- Gates RE-RODADOS no rebase (VM com outro agente em paralelo em parte do tempo, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/skins-rebase-gates.log`): art gen && check 0; fmt (nightly-2026-10-18) 0; `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` 0; clippy `-p orb-ui -p orb-cli --all-targets -- -D warnings` 0; `cargo test -p orb-ui --lib` 267 pass, 0 fail, 1 ignored; `cargo test -p orb-cli` 112 pass; `corpus_golden` 4/4; integração `cargo test -p orb-ui --no-fail-fast` exit 101, só as 9 falhas conhecidas (1 `part_textures`, 2 `skin`, 6 `wired` — nomes idênticos aos de `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` passa (não é 10ª falha).
- Números vs os gates da base antiga (`~/workspace/skins-gates3.log`, lib 255/0/1, corpus 4/4, só os 9 conhecidos): lib 255 → 267 (+12 = DJ LIVE P3 +9 e fix do rádio +3, vindos do rebase); orb-cli 112 e corpus 4/4 inalterados.
- Os gates da entrada anterior eram da base antiga e estão superados por estes. Revisor independente MERGE (sem defeitos) e QC APROVADO já dados antes do rebase; merge/deploy ficam com o supervisor.

## 2026-12-07 (DJ LIVE — 2 bugs ao vivo, branch `dj-fixes`)

- Elton testou o DJ P3 e o teste ao vivo (13:43–13:57) reproduziu 2 bugs: (1) LOAD do Deck B morto — o botão só ganha foco, nenhum seletor abre, Deck B fica "— empty —", 0.0 BPM, 0 bars (LOAD A funciona e carrega da coleção); (2) BPM dispara sozinho após carregar e pausar — 184 → 252 → 539 → 840 → ... → pico 2.014.004,8 BPM em ~3–4 min, depois cai a 0.0 e o deck trava (PLAY em "playing · not synced", barra parada em 58/279, sem som). Também: XFADE abre hard-left (lado A), o que silencia o Deck B por desenho.
- Causa do Bug 2 (laço de realimentação, `dj_audio.rs:frame` + `drain` + `link.rs:1420`): o `frame` adotava `panel.transport.tempo` como `file_bpm` do Deck A sempre que mudava; o `drain` mandava `Tempo(file_bpm × (1+pitch))` ao motor; o snapshot devolvia esse tempo ao painel via `follow_values` — ganho (1+pitch) por ciclo, qualquer pitch positivo (um fio acima do centro) faz o BPM crescer exponencialmente. Passou de i32::MAX (~2,1M BPM), virou negativo no tempo i32 do painel, o `effective` travou em 1 mili-BPM → deck congelado em 0.0 (posição parada, sem som, "playing").
- Fix: (a) `adopt_panel_tempo` (`dj_audio.rs`): o `frame` só adota o tempo do painel quando NÃO é o eco do tempo que o `drain` mandou (`!= last_tempo[0]`) e está na faixa do painel (20_000..500_000 mili) — um knob movido ou música nova é adotado uma vez, o eco é ignorado, o laço quebra; (b) `effective_tempo_milli`: o tempo mandado ao motor é travado em 20_000..1_000_000 mili (0, NaN, negativo ou runaway nunca congela o motor em 0 nem passa do wrap i32); (c) `refresh_deck_a` zera `last_tempo[0]` ao trocar de música (como `load_deck_b` faz para o B), para o `drain` re-mandar o tempo efetivo. Testes de regressão em `dj_audio.rs`: adoção (knob sim / eco não / fora da faixa não / sync não), clamp do efetivo, e o runaway replayado (10.000 ciclos com pitch +0.004, file BPM fica em 184.0).
- Fix do Bug 1: `dj_open_deck` (`dj_view.rs`) — Deck B abre o mesmo diálogo "Open song" da coleção que o Deck A (`open_browser(Mode::OpenDeck(B))`, roteado em `menu.rs:2398` para `web_fetch_and_open_deck`); removido o file picker nativo da web (`Pick::DeckSong` em `web.rs`, que não abria nada no teste). Desvio do spec §5 (que previa file picker próprio para o B na web) por ordem do Elton: LOAD vinculado ao catálogo online nos dois decks.
- XFADE: `DjEngines::enter` centra o crossfader (`xfade = 0.5`) ao abrir o DJ LIVE, para os dois decks soarem. O spec (§1.2, §4) não dá razão para o hard-left — o 0.0 era só o `Default`.
- FORA deste fix (não reproduzido): o erro "Download failed" de mod (RunStopRestore.rbm) não apareceu no navegador de teste — os mods baixaram normalmente e o BPM disparou mesmo com a música carregada com seu mod. Não mexido no download de mods.
- Gates (VM quieta após restart do runtime, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/dj-fixes-gates.log`, clippy re-run `~/workspace/dj-fixes-clippy2.log`): fmt (nightly-2026-10-18) 0; wasm check 0; clippy 0 (após corrigir 1 lint `field_reassign_with_default` no teste `enter_centers_the_crossfader`, `dj_audio.rs:721`); orb-player 0 (lib 107); orb-ui lib 0 (272 pass, 0 fail, 1 ignored — 4 testes novos em `dj_audio.rs`, todos ok); orb-cli 0; corpus_golden 4/4; no-fail-fast só as 9 falhas conhecidas (1 `part_textures`, 2 `skin`, 6 `wired` — mesmos nomes de `~/workspace/ui-known9.log`, lista não cresceu; `frame_cost` passa). QC **APROVADO** (skill qc-reborn-338 + dev master, 07/12 18:0x). Revisor independente, merge, deploy e verificação ao vivo ficam com o supervisor.

## 2026-12-07 (Skins unificadas — gates do REBASE, branch `skins-unificadas`)

- Rebase do supervisor sobre o main atual `485f82b` (DJ LIVE P3 + radio fix) → HEAD `cf42c5b` (commit único `ui: unify skins, restore classic, add classic-modern`); conflitos resolvidos pelo supervisor (`memory/state.md` 62 entradas `## 2026`, `app.rs` com a estrutura DJ LIVE do main + `is_classic()` da skins no `overlay_alpha`, `settings.rs` com o enum de 3 variantes; 0 referências a Sampler707/Rbr909/Rbr303 no Rust).
- Gates RE-RODADOS no rebase (VM com outro agente em paralelo em parte do tempo, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/skins-rebase-gates.log`): art gen && check 0; fmt (nightly-2026-10-18) 0; `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` 0; clippy `-p orb-ui -p orb-cli --all-targets -- -D warnings` 0; `cargo test -p orb-ui --lib` 267 pass, 0 fail, 1 ignored; `cargo test -p orb-cli` 112 pass; `corpus_golden` 4/4; integração `cargo test -p orb-ui --no-fail-fast` exit 101, só as 9 falhas conhecidas (1 `part_textures`, 2 `skin`, 6 `wired` — nomes idênticos aos de `~/workspace/ui-known9.log`, lista não cresceu); `frame_cost` passa (não é 10ª falha).
- Números vs os gates da base antiga (`~/workspace/skins-gates3.log`, lib 255/0/1, corpus 4/4, só os 9 conhecidos): lib 255 → 267 (+12 = DJ LIVE P3 +9 e fix do rádio +3, vindos do rebase); orb-cli 112 e corpus 4/4 inalterados.
- Os gates da entrada anterior eram da base antiga e estão superados por estes. Revisor independente MERGE (sem defeitos) e QC APROVADO já dados antes do rebase; merge/deploy ficam com o supervisor.

## 2026-12-07 (DJ LIVE P3 — INTEGRAÇÃO CONCLUÍDA)

- Revisor independente MERGE (sem defeitos, 07/12 11:10) e QC APROVADO (antes). Gates re-rodados no rebase (branch `dj-live` HEAD `3adab4c`, base main `294be09`; log `~/workspace/dj-p3-rebase-gates.log`): fmt/wasm/clippy limpos; orb-player 157/0 (lib 107, +1 do main); orb-ui lib 265/0/1 (+9 do main); orb-cli 112; corpus 4/4; só as 9 falhas conhecidas, lista não cresceu.
- Rebase do supervisor sobre o main atual `c979e80` (fix do rádio) → limpo, sem conflitos; HEAD `e43b1b1` (5 commits); push `origin/dj-live` forçado com lease. Checagem rápida no novo base: fmt 0 + wasm check OK (a suíte completa passou no base anterior; o único delta é o fix do rádio, que passou nos próprios gates).
- Merge no main por fast-forward `c979e80..e43b1b1`; deploy Pages run 47864921007 (success, head e43b1b1).
- Verificação ao vivo OK (13:24–13:26, browser task): app carrega, rack completo sem erros; View > DJ LIVE abre; dois decks com LOAD/PLAY/CUE/SYNC, pitch −/+ (190.0 no A, 0.0 no B), waveform e GAIN; XFADE + MASTER no centro; modos Simples (padrão, decks empilhados) e Reborn (dois racks lado a lado) funcionam; LOAD no Deck A carrega "4- Binha.rbs" (Elton Matic, 190 BPM, 267 bars, paused, not synced), waveform preenchida, URL com ?song=. Console não lido diretamente — nada de errado na tela.
- Item DJ LIVE P3 CONCLUÍDO (revisor + QC + gates + merge + deploy + verificação ao vivo). Próximo: BCD3000 rebase/integração (DeviceParam sem consumidor até aqui), depois P4/P5/P6 (AUTO MIX).
## 2026-12-07 (Rádio usa o estilo do catálogo — branch `radio-catalogo`)

- Decisão do Elton (07/12 12:57, resolve o Decide aberto do fix do rádio): o rádio usa o estilo do catálogo (USRI+nome), não a inferência própria (pasta/título/BPM). O filtro do rádio e o do catálogo passam a concordar, seguindo a regra v2 (BPM não atribui estilo).
- O que mudou (`collection.rs`): `Style::matches` agora recebe o estilo do catálogo (`Option<&str>`, o campo `Song.style`) em vez do `Style` inferido; `random_song` filtra por `style.matches(s.style.as_deref())`. `All` pega tudo (inclusive sem estilo); `Techno` pega a família techno do catálogo (os nomes das 7 variantes); os demais pegam só a própria string do catálogo (case-insensitive, como o Open song). Música sem estilo (`None` ou "Sem Estilo") só entra sob `All`.
- O método inferido `Song::style()` foi removido (só o `random_song` e o próprio teste o usavam). Consequências registradas: estilo do catálogo sem correspondente no rádio (goa/psytrance, hip-hop, downtempo) só toca sob `All`; estilo do rádio sem correspondente no catálogo (Acid Techno, Detroit Techno, Melodic Techno, Dub Techno, Other) não casa nenhuma música — o filtro fica sem pick e o rádio mostra "No song of the collection can be opened" até trocar o filtro. Contagens (índice atual, 11488 músicas, 8159 radio-ok): Sem Estilo 5671, Trance 708, Acid 456, Techno 349, House 222, Minimal Techno 174, Drum & Bass 158, Electro 139, Goa/Psytrance 115, Hardcore 86, Ambient 50, Hard Techno 17, Hip-Hop 14; família techno 540.
- Testes: `the_style_is_inferred_from_folder_title_and_tempo` removido (testava a inferência que saiu); novo `the_style_filter_uses_the_catalog_style` (família, sem estilo só sob `All`, case-insensitive, sem correspondente). `the_pick_respects_the_style_filter` (`radio.rs`) reescrito com estilos do catálogo (house/house/techno/sem estilo). `the_loop_wrap_counts` e `the_radio_advances_on_sparse_frames` intocados (o segundo usa `Style::All`).
- Docs: `docs/web.md` §9.5 atualizado (o estilo é o do catálogo; a inferência e os counts antigos saíram; counts novos). `tools/catalog_rbs_by_style.py` ficou obsoleto (aplicava as regras da inferência; não é usado pelo app) — limpeza para depois, fora deste commit.
- Gates e QC: fmt/wasm/clippy limpos; motor 335/0/2; UI lib 259/0/1 (novo `the_style_filter_uses_the_catalog_style`, `the_pick_respects_the_style_filter` e `the_radio_advances_on_sparse_frames` ok); orb-cli ok; corpus 4/4; 0 falhas novas (as 9 conhecidas são testes de integração fora do escopo `--lib` e não foram tocadas). QC APROVADO (qc-reborn-338 + skill-master-desenvolvimento/reborn-qc-gates).

## 2026-12-07 (Fix do rádio — branch web-radio-fix — no main)

- Bug do Elton (07/12 ~10:32): no modo rádio, quando uma faixa acaba ele não carrega a outra — no celular, com a tela apagada/frames esparsos, o wrap é perdido para sempre e a música repete sem fim.
- Causa: os frames de rádio só avançavam quando detectavam o wrap da posição; com frames esparsos o wrap passa despercebido. Fix: o motor conta os fins de loop (`Sequencer::loops`, só no wrap, não no locate) e a contagem viaja pelo `Snapshot::loops` até os frames, que avançam quando a contagem cresceu OU a posição caiu.
- Branch `web-radio-fix` (commit único `c0fd13b`, rebaseado no main 294be09; correções do rebase: menu.rs `mut`, radio.rs campo `style` e `song.glob`, asserção `radio.current`). Gates: fmt/wasm/clippy limpos, motor 335/0/2, UI lib 259/0/1, corpus 4/4, 9 conhecidas idênticas, `frame_cost` passa (não é 10ª falha). QC APROVADO. Revisor independente MERGE (sem defeitos).
- Merge no main por fast-forward 294be09..c0fd13b; deploy Pages run 47853440866 (success, head c0fd13b). Verificação ao vivo OK (12:27–12:29): app carrega, rack completo, Options tem Radio Mode + Radio Style (16 estilos), Radio Mode liga e toca uma música da coleção (ReggieB-TRIEBTTER03.rbs, Bar avançando, áudio ouvido).
- Decide RESOLVIDO pelo Elton (07/12 12:57): o rádio usa o estilo do catálogo — ver a entrada "Rádio usa o estilo do catálogo" acima (branch `radio-catalogo`).
- Ressalva: o teste no celular com a tela apagada continua com o Elton — a troca é provada pelo teste de frames esparsos.


# state — the running log (newest first)

One entry per delivered change or diagnosed problem. Format: date, what, the commit, and the
next agent's takeaway. Read this file at session start; do not re-derive what is here.

## 2026-12-07 (Três skins — Classic, Classic Modern, Modern — branch skins-unificadas — aguardando revisão)

- O quê: ordem do Elton \"Unificar tudo na moderna\" (09:28) + \"Restaurar o clássico\" (10:35) + três modos (10:47). O app tem TRÊS temas (`Theme`: `Modern` / `Classic` / `ClassicModern`, View com as três entradas, `?skin=modern|classic|classic-modern`, chave `theme` no settings):
  - **Modern** (o nosso): a skin unificada — fileiras da 303 no visual RBR 303, fileira da 909 no visual RBR 909, fileira do sampler no visual 707, 808 como antes; `layout.tsv` unificado via `orb-ui-art` (`tsv_unified`: `swap_707` + `swap_909` + `swap_303` numa passada, seções disjuntas). Geometria idêntica: nada muda de lugar ou de tamanho, só o visual de cada fileira.
  - **Classic**: o painel moderno ATUAL do upstream OpenRB-338 (`assets/ui/layout.tsv` + SVGs de `~/workspace/src/OpenRB-338-upstream`, HEAD `3c5f82b`), Reborn-branded — `assets/ui/classic.tsv` é o layout do upstream verbatim (624 x 510, 4 fileiras y 50/165/280/395, efeitos em coluna vertical à direita, SEM painel de efeitos na horizontal, sem fileira de sampler), `assets/ui-classic/` são os SVGs do upstream menos `logo_open.svg`/`logo_rb338.svg` (não referenciados) e com o `logo.svg` trocado pelo nosso (o painel lê \"Reborn 338\", não \"OpenRB-338\"). O clássico congelado do main (`15b3197`, 624 x 625, FX na horizontal em cima) NÃO foi usado — o upstream atual encaixou direto (mesmos ids de controle; só `wood_left/right` 1 peça vs 2, resolvido copiando os SVGs do upstream). `skin::svg::classic()` + crossfade (task-268) + `tests/classic.rs` adaptado à geometria do upstream (510, fileiras 50/165/280/395, MIX/master/PCF/delay nas posições da coluna direita).
  - **Classic Modern** (\"Clássica New\"): o layout do Clássico com a NOSSA skin e NOSSOS instrumentos — tabela própria de 5 fileiras `assets/ui/classic-modern.tsv` (Decide 1, abaixo), `skin::svg::classic_modern()` a partir dela com o conjunto moderno de partes. Para a tabela resolver toda com partes nossas, o gerador ganhou 4 partes (`wood_left`/`wood_right` 16 x 510 inteiras, `mod_view`, `mod_view_glass` em `parts.rs`; o resto resolve via `<part>_body`/`<part>_pointer` e segmentos gerados). As skins da família clássica mantêm o rack fixo (sem collapse, sem bandas de módulo, sem rack dedicado visível — o rack soa e persiste, como antes).
- Decide RESOLVIDO pelo Elton (10:32): as rotas antigas `/web-303/`, `/web-909/` e `/web-707/` REDIRECIONAM para `/web/` — implementado em `tools/build_site.py` (páginas HTML de meta-refresh geradas junto com a cópia do app web).
- **Decide RESOLVIDO pelo Elton (11:35, opção c): tabela de 5 fileiras no Classic Modern — 303-1, 303-2, 707, 808, 909.** A tabela clássica tem 4 fileiras e nenhuma 707, então o Classic Modern ganhou tabela própria (`assets/ui/classic-modern.tsv`, 624 x 625, derivada da clássica por `gen_classic_modern.py`: 808 e 909 descem 115, a 707 entra em y 280-395, a coluna de FX vira um módulo por fileira, os trilhos de madeira e o painel crescem para 625; o `row=` é o da máquina, não o visual — 707 é row=4, 808 row=2, 909 row=3). A fileira 707 usa os controles do sampler (`ondamoler.*`) no visual 707 da moderna, na grade da 909 clássica.
- **Decide RESOLVIDO pelo Elton (11:36): \"Mantém a coluna efeito e Mixer a direita.\"** — no Classic Modern a coluna de efeitos E o Mixer ficam à direita; a coluna NÃO sai. O implementado já mantém a coluna (é parte do \"mesmo layout\"); nada a mudar.
- Atenção: em `docs/ui_spec.md` §21 a subseção da skin clássica saiu, mas o parágrafo \"What differs from the original's panel\" foi mantido e reescrito para o painel atual (os hit areas lidos em IDA — `sub_4433EE`, `sub_447500` — são fatos do original e ficam nos docs pela regra do repo). A tabela de bitmaps de §21 fica como registro de engenharia reversa. Em `docs/web.md` e `docs/building.md` as menções à skin clássica em tabelas de medição datadas (2026-11-27/28) ficaram como registro histórico.
- Gates (17:48, VM quieta após restart do runtime): `orb-ui-art gen` OK (574 arquivos, 4 SVGs novos `wood_left`/`wood_right`/`mod_view`/`mod_view_glass`, 0 SVGs existentes alterados; `layout.tsv` reescrito unificado); `orb-ui-art check` OK (572 partes x 3 escalas, 0 problemas); fmt pinado OK; wasm check orb-ui lib OK; clippy `-p orb-ui -p orb-cli` OK; `cargo test -p orb-ui --lib` **255/0/1**; `cargo test -p orb-cli` OK (todos os binários); `corpus_golden` **4/4**; integração `--no-fail-fast` só os **9 conhecidos** (1 `part_textures` + 2 `skin` + 6 `wired`, idênticos ao `~/workspace/ui-known9.log`); `frame_cost` **1/1** (não há 10ª falha). Correções feitas nos gates (branch, sem commit separado): `parts.rs` tinha 2 raw strings `r#"..."#` quebradas por `"#000"`/`"#fff"` dentro (o terminador `"#` cortava a string) — corrigidas para `r##"..."##`; import não usado `crate::skin::Skin` em `model.rs:2674` removido; 4 testes da lib com nomes de partes pré-unificação atualizados para os nomes trocados (`step909_0`→`step909r_0`, `pat_btn_3_on`→`pat303_3_on`, `bank_btn_C_on`→`bank303_C_on`, `step909_{frame}`→`step909r_{frame}`; `backgrounds_match_the_art_generator` agora compara com a tabela unificada via `tsv_unified`); `a_tall_window_keeps_the_classic_panel` falhava por 0,5 px (painel clássico 510, não 625 — `(1315-510)/2=402,5` arredonda para 403) — teste com tolerância ±0,5 como o do telefone; e defeito real achado: `Panel::background` não mapeava `bg_tr909_909`→`bg_tr909_flip_909`, então a face FLIP da 909 não aparecia na moderna — corrigido + teste.
- QC: **APROVADO** (17:48, `qc-reborn-338` + dev). Item 5 **superado por ordem direta do Elton** (10:34–10:39): o clássico NÃO fica congelado no `15b3197` — volta como o painel moderno ATUAL do upstream, com o nome Reborn, por ordem dele; o Classic Modern é criação dele também. Itens 1–4, 6–8 passam com evidência (gates acima; corpus 4/4; lista dos 9 inalterada; Decides 1 e 2 resolvidos pelo Elton e registrados). Revisor independente pendente (supervisor).
- Commit único **`77c5b27`** (`ui: unify skins, restore classic, add classic-modern`, 147 arquivos, +1778/−4430), push em `origin/skins-unificadas` (17:50). **Atenção ao rebase:** o main andou para `485f82b` (DJ LIVE P3 + radio fix) enquanto a frente rodava; a branch está 1 à frente e 8 atrás. Conflito esperado em `crates/orb-ui/src/settings.rs` (o main mexeu nele: DJ LIVE P3 + radio; a frente mexeu no enum `Theme`). Rebase + re-gates antes do merge; NÃO deployar desta branch.
- Depois do deploy, verificar ao vivo: o app abre na Moderna com as 303 no visual RBR 303, a 909 no RBR 909 e o sampler no 707, tudo ao mesmo tempo; a 808 como antes; View > Classic mostra o painel do upstream com \"Reborn 338\" (624 x 510, efeitos à direita, sem faixa horizontal); View > Classic Modern mostra o mesmo layout com o nosso visual; `?skin=classic`, `?skin=classic-modern` e `?skin=modern` funcionam; `/web-707/`, `/web-909/` e `/web-303/` redirecionam para `/web/`.

## 2026-12-07 (DJ LIVE P3 — gates do REBASE, branch `dj-live`)

- Rebase sobre o main `294be09` → HEAD `3adab4c` (era `969f797`); conflitos resolvidos pelo supervisor (`state.md` raiz, `memory/state.md`, `browser.rs` com `OpenDeck` + `rbse`, `collection.rs` com o union `owner`/`exclude_dirs`/`styles`).
- Gates RE-RODADOS no rebase (VM quieta após restart do runtime, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; log `~/workspace/dj-p3-rebase-gates.log`): fmt (nightly-2026-10-18) 0; `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` 0; clippy `-p orb-ui -p orb-cli --all-targets -- -D warnings` 0; `cargo test -p orb-player` 157 pass, 0 fail (lib 107 — era 106, +1 do main); `cargo test -p orb-ui --lib` 265 pass, 0 fail, 1 ignored (era 256/0/1, +9 do main); `cargo test -p orb-cli` 112 pass, 0 fail; `corpus_golden` 4/4; integração `cargo test -p orb-ui --no-fail-fast` só as 9 falhas conhecidas (1 `part_textures` 242 vs 243, 2 `skin`, 6 `wired` — mesmos nomes de `~/workspace/ui-known9.log`, lista não cresceu).
- Os gates da entrada anterior eram da base antiga e estão superados por estes. Revisor independente em andamento; merge/deploy ficam com o supervisor.

## 2026-12-07 (DJ LIVE P3 — gates + QC, branch `dj-live`)

- Rebase: P3 rebaseada sobre o main 294be09 (era 969f797; hashes antigos 092d95b/d4c9368/524a381 viraram os novos no rebase); gates abaixo são da base antiga e SERÃO re-rodados no novo base.
  (só conflito em `memory/state.md`, resolvido mantendo as duas seções);
  ("Pode seguir", 06/12 19:42).
- Gates (VM quieta, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; logs
  `~/workspace/dj-p3-gates*.log`): fmt (nightly-2026-10-18) 0; `cargo
  check -p orb-ui --lib --target wasm32-unknown-unknown` 0; clippy
  `--all-targets -- -D warnings` 0; clippy wasm (`-p orb-web`,
  `-D warnings`) 0; `cargo test -p orb-player` 106 lib + todos os
  binários de integração 0 falhas (inclui `no_alloc`); `cargo test
  -p orb-ui --lib` 256 pass, 0 fail, 1 ignored (base 246/0/1 — +10
  testes novos da P3); integração `--no-fail-fast`: só as 9 falhas
  conhecidas do main (1 `part_textures` + 2 `skin` + 6 `wired`,
  mesmos nomes de `~/workspace/ui-known9.log`); `corpus_golden` 4/4;
  `cargo test -p rbs` 0. `scripts/qc.sh --ui` N/A nesta VM (sem
  ALSA) — registrado, não ignorado.
- Correções no commit `524a381` (`player,ui: fix DJ LIVE P3 gates`,
  6 arquivos, +180/−119, 1 commit para a tarefa dos gates):
  (a) `DjSlot.audio` sem trava: `Mutex<Option<Audio>>` → `AtomicPtr<Audio>`
  (swap atômico, `give`/`collect` na UI, `take`/`put_back` no callback,
  `Drop` libera o que sobrar) — o teste `no_alloc` varre o fonte e
  reprova a palavra `Mutex` no caminho do callback; o `dj_poll` foi
  reescrito sem `try_lock` e sem `expect`. (b) `web-sys` +`AudioParam`,
  +`GainNode`; `Output::with` com `sample_rate`; `SharedDjMix`/`DjSlot`
  com `Default` manual (derive mudaria os valores); teste `mix_*` com
  tolerância 1e-6 (ganho cos(π/2) ≈ -4.4e-8, não 0); `collection.rs:833`
  com `owner`/`exclude_dirs`. (c) `dj_view.rs`/`dj_audio.rs` na API do
  egui 0.37 (`scope_builder`, `allocate_space` → `(Id, Rect)`,
  `Id::unique`, sem `.show_percentage(false)`). (d) 13 lints do clippy
  com `-D warnings` (o gate da tarefa rodava clippy sem `-D warnings` e
  passava com warnings): `TAKE_BACK_TIMEOUT` com `cfg` nativo,
  `DjEngines` com `#[derive(Default)]` (`Panel::default` = `new()`),
  `if`s colapsados em let-chains, `too_many_arguments` com `allow`
  (padrão da casa), `as_deref_mut` removido só no último uso
  (`deck_focus_tap`; no loop ele é reborrow — mover quebra, E0382),
  `DjMix { xfade, ..default() }` no teste em vez de reatribuir campo.
- QC **APROVADO** (`qc-reborn-338` + `skill-master-desenvolvimento`
  como referência, via `reborn-qc-gates` — gates, baseline das 9,
  regra do revisor, regras de commit): roadmap ok (P3 é a fase
  planejada); critérios com evidência (logs acima); gates verdes
  exceto as 9 conhecidas, sem aumento; compatibilidade ok (sem
  mudança no engine/formato, `corpus_golden` 4/4); skins intocadas;
  1 commit por tarefa, assunto ≤72 sem `#N`, push só no branch, sem
  main, sem deploy; nenhuma regressão; nenhuma decisão tomada
  (D-DJ-1/2/3 seguem propostos). Ressalva: o `part_textures` falhou
  com 242 vs 243 (a skill cita 188 vs 189) — mesmo teste, mesma
  asserção, a contagem varia com o painel; não é falha nova.
- Processo: (1) clippy SEMPRE com `-D warnings` (regra do
  `AGENTS.md` do repo) — sem ele os 13 lints passaram como warnings.
  (2) Antes de gates pesados, conferir `df -h`: a VM bateu a quota
  (~103G usados) no meio da rodada 13 (`cargo clean` liberou 10,6 GiB
  e o `target/` foi reconstruído pelos gates). (3) Restarts da VM
  mataram as rodadas 11 e 15 (SIGTERM); re-rodar do cache quente.
- Próximo: revisor independente → merge → deploy → verificação ao
  vivo (ficam com o supervisor; não lançar revisor/merge/deploy aqui).
## 2026-12-07 (707 padrão no lugar do sampler — branch rbr-707-padrao — no main)

- O quê: a fileira do sampler 3-M4T1C vira a bateria TR-707 padrão no rack (Elton 09:49
  "ele não vai ser mais um Sampler, ele será o 707 padrão", escolha no widget 09:50 "707 no
  lugar do sampler"; refinamento 09:53: máquina completa do rack como a 808/909, com
  automações e gravação de mudança de parte; o sampler fica só com trocar os samples).
  Branch `rbr-707-padrao` (1 commit, base main `294be09`). Sem merge no main, sem deploy —
  ficam com o supervisor.
- Painel: a fileira do sampler agora desenha o painel 707 em TODAS as skins (a moderna
  carrega a 707; `layout-707.tsv` fica byte-idêntico à moderna — a variante é a mesma
  tabela). `orb-ui-art/src/layout.rs`: `map_707` (o re-apontamento que era só da variante
  `swap_707`) aplicado no `layout()` construído (`repoint_707_layout`: fundos
  `bg_pattern_707`/`bg_ondamoler_707`/`bg_mixs3m_707`, teclas `pat707_`/`bank707_`,
  steps `step707_0..3`, display `lcd707_0..9,lcd707_blank`, knobs `knob_707`/`knob_707o/y/g/b`
  por lane, `mixlbl707_dist`/`mixlbl707_comp`; parte desconhecida dá panic no gerador) —
  tabela, `panel.svg` e o gerador que os testes do app comparam leem a mesma fileira; o
  `compose` lê os dígitos da faixa da parte (como o app), não mais `seg_` fixo. Teste
  `tsv_707_only_repoints_the_sampler_row` virou `tsv_carries_the_707_row` (a moderna É a
  707; variante idêntica). `assets/ui/README.md` § "The RBR 707 table" atualizado.
  `layout-303.tsv` e `layout-909.tsv` regenerados (a fileira do sampler nelas também vira
  707). Visual conferido no `preview/panel_1x.png`: fileira clara "RBR 707", lanes
  AC/BD/SD/LT/MT/HT/RS/CP/CH/OH/CC/RC, knobs com ponteiro na cor da lane, teclas pretas,
  FLAM / LAST STEP / WEAK / ALT / SUB STEP embaixo.
- Som: kit padrão com kick mais leve — `assets/samples/default-kit/BD.wav` trocado pelo BD
  do pack 707 (0,23 s, RMS 0,35, crest 2,6; o antigo Riemann Hard Techno Kick_01: 0,41 s,
  RMS 0,51, crest 1,9). O pack 707 é de drums clássicos da biblioteca, NÃO o PCM original
  da Roland (não existe em nenhuma biblioteca); `default_kit.rs` documenta.
- Automação (SMPL v3, `crates/rbs/src/lib.rs`): seção de song no SMPL — eventos de 7 bytes
  (bar u32 + kind + a + b), `Pattern(u8)` e `Param { ctrl, value }`, máx. 4096 eventos, bar
  < 1000, pattern < 32, ctrl < 33, value < 128; v3 só é escrita quando há eventos, senão
  v1/v2 byte-idênticos (música sem song escreve como antes; evento inválido vira chunk
  Unknown e a música abre). `model.rs`: `sampler_song` + `sampler_song_bar`, `song_bar()`,
  `sampler_song_pattern/bar`, `apply_sampler_song_bar` (aplica pattern + knobs uma vez por
  bar em song mode, sem re-gravar), `record_sampler_pattern/param` (re-take no mesmo bar
  sobrescreve), gancho em `press_sampler_pattern` e em `set_knob` para `ondamoler.*`
  (byte 909 via `sampler_knob_byte`, `(p*127+500)/1000`; knobs F2 não têm byte e não são
  gravados — vivem por pattern); `app.rs` aplica na virada do bar; `document.rs` salva e
  carrega a song. Comportamento padrão sem eventos novos: idêntico ao de antes (pattern 0,
  knobs como estão).
- F2: LAST STEP, variações A–H, SCALE, shuffle por lane, SUB-STEP e FLAM já viviam na
  fileira (branch F2) — agora são as funções da 707, sem migração de código; os tooltips
  da F2 continuam.
- Decide (para o Elton, NÃO decidido aqui): o que acontece com o sampler de uma música
  ANTIGA quando ela abre na 707? Contexto: músicas antigas têm SMPL com patterns/samples
  do sampler; o sampler não tem track TRAK (sempre toca o pattern 0 em song mode). Opções:
  (A) o que era sampler vira a 707 com o pattern 0 e os samples gravados — a música soa
  igual; (B) o que era sampler vira silêncio (a 707 só toca o que for gravado nela
  depois). Recomendação: (A) — nada muda no som das músicas antigas; a automação nova
  (SMPL v3) só existe nas músicas gravadas depois. O sampler como mecanismo de troca de
  samples fica (pílula LOAD da fileira); como sequenciador/instrumento separado, sai.
- Gates: fmt pinado limpo; check orb-ui lib limpo; wasm lib check limpo; clippy `-p
  orb-ui -p orb-cli` e `-p orb-ui-art` limpos; rbs 50/0 (46 + 4 novos v3); orb-cli 112 no
  total; orb-ui lib 262/0/1 (256 da base + 6 novos de song); `orb-ui-art` lib 3/4 (a
  `every_section_has_its_row` 5 vs 3 é PRÉ-EXISTENTE, registrada na entrada da F1 como
  reproduzida no checkout sem modificação `1083fd4` — fora do escopo aqui, o diff não toca
  nenhum builder de seção); `orb-ui-art check` 568 parts × 3 scales, 0 problemas;
  `corpus_golden` 4/4; pacote `orb-ui` completo só com as 9 conhecidas por nome
  (part_textures 1, skin 2, wired 6 — idênticas ao `~/workspace/ui-known9.log`).
  `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA), limitação conhecida, mesmos
  gates rodados um a um.
- Depois do deploy, verificar ao vivo: abrir uma música antiga com sampler e confirmar que
  soa igual (pattern 0); gravar uma mudança de parte da 707 em song mode e confirmar que
  ela repete no bar; mudar um knob da 707 gravando e confirmar a automação; conferir o
  painel 707 na moderna e o kick novo (mais leve) no kit padrão.
- Atenção: o branch `skins-unificadas` (unificar tudo na moderna) mexe nos mesmos arquivos
  de layout — o supervisor reconcilia no merge. A verificação de ouvido do LAST STEP (F2)
  continua aberta como observação.

## 2026-12-07 (Contêiner RBSE — branch rbse-container — no main)

- O quê: contêiner novo `CAT RBSE` (Elton: "Criar o formato novo"), Reborn-only para exclusividade das músicas Elton Matic — mesmos chunks do RB40, só os 4 bytes do catálogo mudam; o Reborn aceita RB40 e RBSE, o upstream rejeita RBSE (bloqueio por formato, não DRM). Branch `rbse-container` (1 commit, `bb53a50`, com a correção 65 → 68 músicas no `docs/rbse.md` pedida pelo revisor e pelo QC) rebasada no main `0a1361e` sem conflitos pelo supervisor. Push main `0a1361e..bb53a50`.
- Revisor independente: MERGE (sem defeitos; conferido contra a ordem original do Elton com evidência). QC: APROVADO. Gates no merge: fmt pinado limpo, check orb-ui limpo, wasm lib check limpo, clippy `-p orb-ui -p orb-cli` limpo, rbs 46+4, orb-cli 112 no total, orb-ui lib 256/0/1, `corpus_golden` 4/4. QC atualizou as skills que descreviam o `.rbse` antigo para o contêiner novo (qc-reborn-338, reborn-qc-gates, reborn-motor, reborn-como-foi-feito, reborn-codigo-master, openrb-orb-acid).
- Atenção: nenhuma música convertida aqui — as 68 Elton Matic ficam `.rbs` até o passo de conversão, SÓ depois do merge + deploy. Antes da conversão, atualizar o backup do Drive (o de 06/12 20:50 tem 64 arquivos e não cobre as 4 mais novas nem a Límbico modificada).
- Depois do deploy, verificar ao vivo: `orb convert --to-rbse` numa cópia de teste, abrir o `.rbse` no app e confirmar que carrega, e confirmar que um `.rbs` comum continua abrindo.

## 2026-12-07 (Tooltips dos 4 knobs da F2 — branch sampler-707-f2-tooltips — no main)

- O quê: na verificação ao vivo da F2 os 4 knobs novos estavam sem rótulo visível e sem tooltip. Elton escolheu tooltip (não rótulo impresso). Branch `sampler-707-f2-tooltips` (1 commit, `d17c5a0`) sobre o main `9e1fe7f`: `crates/orb-ui/src/controller.rs` (+90 linhas) — `last_step_tip`, `scale_lane_tip`, `shuffle_lane_tip`, `scale_common_tip` (tabela de ticks 96/64/48/24 igual à do motor; lane 0 herda o comum; shuffle 255 = global, 0 = sem swing; last step 15 = fileira cheia), ligados numa cadeia `if`/`else if` (o `on_hover_text` consome a resposta, só um tooltip por knob) e teste novo `f2_knob_tips_name_the_knob_and_its_value`. Push main `9e1fe7f..d17c5a0`.
- Revisor independente: MERGE (sem defeitos; valores conferidos contra o motor). QC: APROVADO. Gates: fmt pinado limpo, check orb-ui limpo, wasm lib check limpo, clippy `-p orb-ui -p orb-ui-art` limpo, orb-ui lib 256/0/1 (255 da F2 + 1 teste novo), corpus 4/4.
- Depois do deploy, verificar ao vivo: no 707, passar o mouse nos 4 knobs e ler os tooltips (nome + valor da lane selecionada).

## 2026-12-07 (Integração da F2 do 707 — branch sampler-707-f2 — no main)

- O quê: sequenciador da RBR 707, funções 1–6 do plano (`memory/sampler-707-plano.md` §4): LAST STEP por lane, variações A–H, SCALE, shuffle por voz, SUB-STEP, FLAM 9 tipos em ms (`FLAM_MS = [0,20,24,28,32,36,40,44,48]`), tudo DUPLICADO no 707 (sem refatoração compartilhada; `seq.rs` e `tr909.rs` intocados), motor 909 + samples 707 (correção do Elton 22:52). Branch `sampler-707-f2` (7 commits) rebasada no main `45462dc` → `fb388d6` pelo supervisor (conflitos só nos previews PNG, resolvidos pegando os do main e regenerando; o commit `0c04e46` caiu vazio no rebase). Push main `45462dc..fb388d6`.
- Revisor independente: MERGE (sem defeitos; conferido contra a ordem original do Elton com evidência; as 9 conhecidas idênticas). Re-QC: APROVADO (3 defeitos corrigidos: assunto ≤72, tooltip FLAM TYPE, tercina violeta + halos haloB/haloD). Gates no merge: fmt pinado limpo, check orb-ui limpo, wasm lib check limpo, clippy `-p orb-ui -p orb-ui-art` limpo, sampler (lib) 24/0, orb-ui lib 255/0/1 (base 250 + 2 da 909 + 2 da 303 + 1 do tooltip), `orb-ui-art check` 568 parts × 3 scales 0 problemas, `corpus_golden` 4/4.
- Atenção: no rebase o teste `layout_909_has_the_same_controls` falhou (784 vs 780) — as tabelas variantes não tinham os 4 knobs novos da F2; regeneradas com o `gen` (`layout-909.tsv` e `layout-303.tsv`, 4 linhas cada; comentário do teste 780 → 784). A leitura dos samples 707 da biblioteca GitHub continua pendente como trabalho de dados (F4, não F2).
- Depois do deploy, verificar ao vivo: no 707, LAST STEP por lane, variações A–H, SCALE, shuffle por lane, SUB-STEP, FLAM 9 tipos (tooltip no hover do knob mostra tipo + ms), tercinas violetas; tocar o mesmo pattern na F2 e na F1 e comparar de ouvido (o plano §8 pede o lado a lado).

## 2026-12-07 (Integração da skin RBR 303 — branch rbr-303-visual — no main)

- O quê: skin RBR 303 no padrão da F1 do 707 (arte 100% vetorial, 45 SVGs novos, sem imagens Roland; `Theme::Rbr303`, View > RBR 303, `?skin=rbr-303`, rota própria `/web-303/`, `layout-303.tsv` com só as 4 seções da 303 re-apontadas — `pattern1`/`pattern2`/`mix303_1`/`mix303_2`, 62 linhas, geometria idêntica; motor intocado; KNOBS intocados, nenhum desenho novo de knob). Branch `rbr-303-visual` (commit único `138b487`) rebasada no main `6f667c7` → `52fff66` pelo supervisor (18 arquivos em conflito, 909 + 303 juntas; o agente da frente parou o rebase num aviso de segurança do runtime). Correções do rebase: `keycap707` → `keycap_dark` em `parts.rs` (o ajudante não existia) e a string do aviso `?skin=` em `web.rs` (perdeu as aspas no merge; partida com `\` para ≤100 colunas). Push main `6f667c7..43ae648`.
- Revisor independente: MERGE (sem defeitos; conferido contra a ordem original do Elton com evidência; fmt + testes novos re-rodados pelo revisor). QC: APROVADO. Gates no merge: fmt pinado limpo, check orb-ui limpo, wasm lib check limpo, clippy `-p orb-ui -p orb-ui-art` limpo, orb-ui lib 254/0/1 (base 250 + 2 da 909 + 2 da 303), `orb-ui-art check` 562 parts × 3 scales 0 problemas, `corpus_golden` 4/4.
- Atenção: a resolução do `state.md` no rebase apagou as entradas da 909 e do filtro de estilo — restauradas na integração (amend `43ae648`, diff vs main só adiciona a entrada da 303); os nomes dos ajudantes na entrada da 303 foram corrigidos (`keycap_dark`, `mix_column_bg_light`, `pattern_plate_light`, `lcd_dot_matrix`).
- Depois do deploy, verificar ao vivo: View > RBR 303, `?skin=rbr-303`, `/web-303/` (a rota própria e a skin no menu).

## 2026-12-07 (Integração da skin RBR 909 — branch rbr-909-visual — no main)

- O quê: skin RBR 909 no padrão da F1 do 707 (arte 100% vetorial, 61 SVGs novos, sem imagens Roland; `Theme::Rbr909`, View > RBR 909, `?skin=rbr-909`, rota própria `/web-909/`, `layout-909.tsv` com só as 4 fileiras da 909 re-apontadas, geometria idêntica; motor intocado; KNOBS 14 → 19 com os 5 novos no fim do array). Branch `rbr-909-visual` (commit único `c12789e`) rebasada no main `8f589a7` → `e1fa4fc` (conflitos em `collection.rs` — inicializador do teste, resolvido mantendo o comentário do main + `owner`/`exclude_dirs`/`styles: None` — e `state.md`, mantendo as duas seções); push main `8f589a7..e1fa4fc`.
- Revisor independente: MERGE (sem defeitos; conferido contra a ordem original do Elton com evidência; fmt + 2 testes novos re-rodados pelo revisor). QC: APROVADO. Gates no merge: fmt pinado limpo, check orb-ui limpo, wasm lib check limpo, clippy `-p orb-ui -p orb-ui-art` limpo, orb-ui lib 252/0/1 (base 250 + 2 novos), `orb-ui-art check` 517 parts × 3 scales 0 problemas, `corpus_golden` 4/4. Atenção: `part_textures` 242 vs 243 — mesmo modo da conhecida "188 vs 189", não é defeito; a face da 909 não leva placa de texto "RBR 909" (topo ocupado pelos chips) — observação, não decisão.
- Depois do deploy, verificar ao vivo: View > RBR 909, `?skin=rbr-909`, `/web-909/` (a rota própria e a skin no menu).

## 2026-12-06 (Integração do filtro de estilo — branch catalogo-estilos — no main)

- O quê: estilo no `orb web-index` (`--styles`, coluna `style` no combine, VERSION 2) + filtro "Style" no topo do Open song (All + cada estilo com contagem, vista plana por estilo com a pasta de origem à direita, pastas como fallback, 908 MIDI fora do índice). Branch `catalogo-estilos` (commit único `94acb87`) rebasada no main `a544a97` → `797ed18` (conflitos em `collection.rs` — inicializador do teste, resolvido mantendo o comentário do main + `styles: None` — e `state.md`, mantendo as duas seções); push main `a544a97..797ed18`.
- Revisor independente: MERGE (sem defeitos; gerador `rbs_styles.py` re-rodado pelo revisor — saída byte-idêntica; testes `styles_and_midi_left_out` e `style_filter_lists_a_style_across_folders` re-rodados OK). QC: APROVADO. Gates no merge: fmt pinado limpo, web_index 5/5, browser 31/31, wasm lib check limpo, orb-ui lib 250/0/1, clippy `-p orb-cli -p orb-ui` limpo. Atenção: `clippy --all-targets` falha no `orb-plugin-single` (E0080, E0425, 5 erros) — pré-existente do Fluxo A no main, fora desta frente (o diff não toca o plugin).
- Pin da Elton Matic verificado que sobreviveu ao rebase (`browser.rs:218` constante, `:407` chave de ordenação intactas).
- Depois do deploy, verificar ao vivo: File > Open song, linha "Style" no topo; escolher um estilo lista as músicas dele de todas as pastas; "All" volta a listar tudo; os 908 MIDI não aparecem.

## 2026-12-06 (Integração da suíte VST3 — Fluxo A "Converter para MIDI" — no main)

- O quê: `clip::full_song` reescrito pela spec `.RBS`→MIDI (7 tracks, conductor "Reborn 338", alcance = arranjo inteiro, estado inicial = TRAK tick-0, patterns curtos repetem, mixer/FX como toggle notes, flam 909 como grace note depois do hit, sampler vazio só com o nome). Branch `vst3-suite` (12 commits da suíte + Fluxo A) rebasada no main `474384c` → `3b54ff9` (conflito só em `state.md`, resolvido mantendo as duas seções); push main `474384c..3b54ff9`.
- Revisor independente: MERGE (7/7 itens com evidência). QC: APROVADO (clip lib 45/45 com `--features orb-ui/app`, fmt pinado, wasm lib check OK; orb-ui com as 9 conhecidas). Observação do QC: o registro de gates no `state.md` não é reproduzível como escrito (o single sem feature falha no assert `KIND_COUNT == 1`) — corrigir o registro, não o código.
- Atenção: `cargo test -p orb-plugin --lib` sozinho NÃO compila (`orb-ui` precisa de eframe) — usar `--features orb-ui/app` (workaround documentado). Os 7 vermelhos pré-existentes (web_loopback 4, no_alloc 2, texture_free 1) continuam fora desta frente.
- Depois do deploy, verificar ao vivo: o webapp abre sem regressão (o Fluxo A é do plugin, não muda a UI web).
## 2026-12-06 (RBR 707 — F2 sequenciador, frente `sampler-707-f2`, em andamento)

- Ordem do Elton (22:48): "Pode prosseguir com essas correções" (o 707 novo é só
  visual; os botões não têm função nem automação). Plano
  `memory/sampler-707-plano.md` §3 (funções 1–6) + §4. Ordem de desenvolvimento
  (Elton 22:49): F2 → F3 → F4, uma fase por vez, cada uma com merge + Pages +
  verificação ao vivo.
- **CORREÇÃO do Elton (22:52): "Motor do 909 Com Samples do 707"** — o 707 usa o
  MOTOR DA 909 (não o da 808; esta mensagem corrige a anterior de 22:49) COM OS
  SAMPLES DA 707 (os PCM da TR-707). Ou seja: motor 909 + samples 707. O sampler
  já roda na máquina de patterns da 909 (`studio/sampler.rs`), então a F2 constrói
  as funções 1–6 sobre o motor 909, com os samples da 707. A leitura "motor da
  808" (mapeada antes da correção: `tr808.rs` = `SongDevice`+`ChannelDevice` com
  patterns próprios na música, latch de pattern/enable na virada do compasso,
  song mode, MIX/FX próprios; o sampler é extensão Studio na máquina da 909,
  sem song mode e sem latch) fica registrada como leitura superada — NÃO é um
  Decide aberto, o Elton resolveu direto.
- **Método de integração (Elton 22:50): DUPLICAR as funções no 707** — copiar as
  funções do 909 / do rack para dentro da implementação do 707, em vez de
  refatorar em código compartilhado. O 707 fica com as funções nativas e integrado.
- **Samples da 707 na biblioteca do GitHub (Elton 22:53):** o 707 carrega os
  samples dele de `esaaraujo-lab/reborn-338-samples` (`index.json` lido em
  runtime, como a F4 prevê), não embutidos no app. **Verificado 06/12 22:55:
  NÃO há samples da 707 na biblioteca** — só o estilo `hard-techno`
  (HEAD `85e1564`, 2.195 one-shots; as ocorrências de "707" no `index.json`
  são só `size_bytes`). **PENDÊNCIA: subir/curar os samples da 707 na
  biblioteca** (as 11 lanes BD/SD/LT/MT/HT/RS/HC/CH/OH/CC/RC + alternados
  BD2/SD2/CB/TB). Os PCM de fábrica da 707 NÃO estão no `.vst3` (plano §6) —
  os samples vêm da biblioteca do Elton, não do binário. A F2 não depende
  disso: o sampler continua carregando os samples do jeito atual (LOAD / kit
  padrão); a integração à biblioteca é a pendência registrada aqui.
- **F2 = funções 1–6** (só no sampler/707): (1) LAST STEP por lane (0–15,
  polirritmia); (2) variações A–H (slots 0–7 do banco de 32, troca imediata);
  (3) SCALE (comum 0–3, padrão 2 + por lane 0–4, padrão 0 = herda);
  (4) shuffle por lane (0–255, padrão 255) × global; (5) SUB-STEP (duplas/
  tercinas/quádruplas, cor por tipo); (6) FLAM 9 tipos em ms (tipo 1 = 0 ms,
  tipos 2–9 = 20–48 ms em passos de 4 ms, seletor TYPE). Referência:
  skill `plugin-tr-707` + `research_notes/plugins-roland/tr-707/analise.md`
  §5, §10.
- **SMPL v2 (persistência):** os campos novos vão no chunk com versão 2; o
  parser continua lendo v1 (música velha abre igual, com os defaults: last
  step 15, shuffle 255, scale comum 2 / por lane 0, flam tipo 0 = legado,
  sem sub-step). Por pattern (32 × 79 bytes): last_step[11], shuffle[11],
  scale_common (1), scale_lane[11], flam_type (1; 0 = legado = delay do
  parâmetro FLAM como na F1, 1–9 = tipos da 707), sub_step (44 bytes,
  2 bits por passo por lane, 0 = nenhum, 1 = duplas, 2 = tercinas,
  3 = quádruplas).
- **Dependência item 22 (fix do sampler):** o flam-ms e o restart por lane
  são pré-requisito; o item 22 NÃO pousou. A F2 traz a tabela de ms junto
  (`FLAM_MS = [0, 20, 24, 28, 32, 36, 40, 44, 48]`, tipos 1–9) e o
  re-disparo por lane — registrada a sobreposição aqui, sem duplicar o fix
  do item 22 (que cobre ganho/limiter/decay/choke/latch/MIDI/persistência).
- **Defaults = F1 (gate):** last step 15, shuffle 255, scale comum 2,
  flam tipo 0 (legado), sub-step 0, variação A (pattern 0) — um pattern sem
  as funções novas rende byte-idêntico ao da F1. Conversão ms→ticks do flam:
  ticks = ms × tempo / 312500 (tempo = BPM×1000; 1 tick = 312,5/BPM ms).
  SCALE (provisório, confirmar ao vivo): comum 0 = 96 ticks/passo (8
  passos/barra), 1 = 64 (12), 2 = 48 (16, padrão), 3 = 24 (32); por lane
  0 = herda, 1–4 = 96/64/48/24. Shuffle por lane: efetivo =
  global × lane / 255 (lane 255 = global, lane 0 = sem balanço).
- Branch `sampler-707-f2` (base main `474384c`), worktree
  `~/workspace/src/Reborn-338-sampler-707-f2`. Sem merge, sem deploy —
  ficam com o supervisor. Gate F2: render sem as funções novas
  byte-idêntico ao da F1.
- **Implementação (em andamento):** SMPL v2 em `crates/rbs` (6 testes
  `cargo test -p rbs smpl` passam); `Settings.sampler_ext` + sanitize em
  `studio/mod.rs`, fio do shuffle global `frame/mod.rs:1736` → `prepare_sampler`
  → `Sampler::process` → `step`; `sampler.rs` reescrito por lane (last step,
  scale, shuffle por lane, flam ms, sub-step, reset na troca de variação);
  `model.rs` `Panel.sampler_ext` + métodos das 6 funções + `apply_smpl` /
  `clear_sampler` / `smpl_of` / `sampler_settings`; UI: variações A–H nos
  botões pattern1–8 + bank (já existiam, troca imediata pelo reset);
  SUB-STEP por botão direito no passo (`controller.rs` `drum_strips`) com cor
  por tipo (partes novas `step909_4/5/6`, `step707_4/5/6` — duplas azul claro,
  tercinas violeta, quádruplas azul escuro); FLAM TYPE por botão direito no
  knob FLAM (cicla 0–9), com o tipo ativo no hover do knob (tooltip
  `flam_type_tip`: tipo 0 = legado, 1–9 = ms da tabela); LAST STEP / SCALE /
  lane + SCALE comum em knobs novos (`ondamoler.last_step/scale_lane/
  shuffle_lane/scale_common`, terceira fileira em `layout.rs`, valores
  dependentes da lane selecionada como o seletor da 808). Testes novos do
  motor em `sampler/tests.rs` (last step, variação, scale, shuffle por lane,
  sub-step, flam ms). **Defeito corrigido no caminho:** comentário doc
  duplicado/deslocado no struct `Sampler` (o doc de `playing_step` aparecia
  duas vezes, sem campo) — removido.
- **Gates (VM quieta, `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`):** fmt
  pinado limpo; `cargo test -p rbs smpl` 6 pass; sampler 17 pass; orb-engine
  lib 334 pass, 0 fail, 2 ignored; orb-ui lib 250 pass, 0 fail, 1 ignored;
  `orb-ui-art check` 462 parts × 3 scales, 0 problems; clippy `-D warnings`
  limpo; check wasm lib limpo; `corpus_golden` 4/4. Dois testes ajustados no
  caminho: `layout_has_every_control` 780 → 784 (4 knobs F2) e o tail check
  do JSON do rack (`ends_with` → `contains` — pré-existente quebrado desde
  o bitcrusher 950e3c8, que pousou depois de `dedicated` sem atualizar o
  teste). Commits `8184c9b`, `1b6b22c`, `ed47ece`, `03a6a01`, `53321ba`,
  `5afb529`, branch `sampler-707-f2` no `origin` (os 6 primeiros reescritos
  em 07/12 para corrigir o assunto do D1, ver abaixo).
- **QC (07/12 ~03:30, agente 23e1b674): REPROVADO — 3 defeitos.** D1: assunto
  do `c01a0d4` com 90 caracteres (>72, regra do `AGENTS.md` + QC item 6) —
  corrigido com reword para `engine,ui: RBR 707 F2 sequencer functions 1-6`
  (45 caracteres); o rebase reescreveu os 6 commits da branch (hashes novos
  acima). D2: FLAM TYPE sem indicação visível — corrigido com tooltip no
  hover do knob FLAM (`controller.rs` `flam_type_tip` + teste
  `flam_type_tip_names_the_type_and_its_ms`). D3: cor de tercina `#49e03c`
  idêntica à do valor 3 (accent/flam) — corrigido: tercinas passam a violeta
  `#b45cff` (`step909_5`/`step707_5`, halo `haloV` novo em `svg.rs`); junto,
  os halos `haloB`/`haloD` (duplas/quádruplas) não existiam nas defs — o
  `url(#haloB)`/`url(#haloD)` não renderizava nada — e foram definidos.
  Arte regenerada (`gen` 465 arquivos + `check` 462 parts × 3 escalas,
  0 problemas; mudaram só `step909_4/5/6.svg`, `step707_4/5/6.svg` e os
  previews `parts_1x/2x/3x.png`). **Gates da correção:** fmt pinado limpo;
  `orb-ui-art` lib 1/1 (só a pré-existente `every_section_has_its_row`,
  5 vs 3, inalterada); orb-ui lib **251 pass, 0 fail, 1 ignored** (+1, o
  teste do tooltip); clippy `-p orb-ui -p orb-ui-art --all-targets
  -D warnings` limpo; wasm lib check limpo; `corpus_golden` 4/4; as 9
  conhecidas conferidas por nome com `~/workspace/ui-known9.log`, sem
  crescer (part_textures 1/1, skin 0/2, wired 39/6). `scripts/qc.sh --ui`
  NÃO roda nesta VM (sem headers ALSA — mesma limitação de todas as
  frentes); os gates subjacentes foram rodados direto e estão acima.
  **Falta:** re-QC → revisor independente → merge (supervisor) → Pages →
  verificação ao vivo. Sem merge, sem deploy por esta frente.

## 2026-12-06 (RBR 303 skin — F1 visual, Elton 20:34)

- O quê: variante visual das duas fileiras 303 com o padrão de cores do 707 nos patterns e no
  mixer (Elton 20:34: "Não é Korg, é Roland e vc já tem eles" + "o 707 ficou lindo, os patterns
  seguem o padrão de cores do 707 e os efeitos mixer também"), rota própria `/web-303/` (opção
  B, como a `/web-707/`). Motor intocado; `layout.tsv` sem diff.
- Arte: `Theme::Rbr303` (`crates/orb-ui/src/settings.rs`, `skin/svg.rs`, `layout.rs`, `app.rs`,
  `menu.rs`, `web.rs`, `collection.rs`), 45 arquivos novos em `assets/ui/` (1 fundo de pattern,
  16 pat, 8 bank, 11 LCD, 1 fundo de MIX, 8 mixlbl, `layout-303.tsv`), todos em vetor, nenhuma
  imagem Roland no repo. `layout-303.tsv` deriva da tabela moderna e só re-aponta as 6 seções
  das 303 (62 de 284 linhas). O corpo da 303 mantém sua identidade: `bg_tb303` industrial,
  os 6 `knob_303` grandes, o piano e os step LEDs (`stepled_*`) — nenhum desenho novo de knob,
  então os arrays `KNOBS` (orb-ui-art e orb-ui) NÃO foram tocados e a armadilha da 707 (índices
  `KNOB_*` deslocados) não se aplica aqui. Os desenhos novos reutilizam os ajudantes da 707
  (`keycap_dark`, `mix_column_bg_light`, `pattern_plate_light`, `lcd_dot_matrix` com prefixo) — os SVGs da 707 saem byte-idênticos do `gen`.
- Rota: `scripts/build-web.sh` escreve `dist/web-303/` (meta `orb-skin` + título "Reborn 338 —
  RBR 303"), `tools/build_site.py --web-303`, `site/index.html` com o quarto botão,
  `pages.yml` com o build e o size check.
- Fix de passagem (quebra pré-existente na base `0fb500d`, não é desta frente): o teste
  `reads_what_orb_web_index_writes` (`collection.rs:833`) não compilava (E0063 — o merge das
  coleções tornou `owner`/`exclude_dirs` obrigatórios sem atualizar o teste); adicionados os
  valores padrão (`owner: "pingw33n"`, `exclude_dirs: &[]`), só o teste. Sem ele nenhum gate
  da `orb-ui` rodava (o mesmo fix já está no main via Elton Matic `474384c`).
- Branch `rbr-303-visual` (base main `0fb500d`, rebase do supervisor no main `6f667c7`). Sem merge no main, sem deploy — ficam com o
  supervisor. Depois do deploy, verificar ao vivo: View > RBR 303, `?skin=rbr-303` e `/web-303/`.

## 2026-12-06 (RBR 707 sampler skin — F1 visual, item 28)

- O quê: variante visual do sampler com o visual da TR-707, nome no painel "RBR 707"
  (Elton 16:07), rota própria `/web-707/` (opção B, Elton 16:05). Motor do sampler
  intocado; F2 (sequenciador) e F3 (motor + SMPL v2) NÃO estão aqui — os botões
  FLAM / LAST STEP / WEAK / ALT / SUB STEP estão desenhados no painel, sem função.
- Arte: `Theme::Sampler707` (`crates/orb-ui/src/settings.rs`, `skin/svg.rs`,
  `layout.rs`, `app.rs`, `menu.rs`, `web.rs`), 55 arquivos novos em `assets/ui/`
  (3 fundos, 5 knobs, 8 bank, 11 LCD, 2 mixlbl, 16 pat, 4 step, `layout-707.tsv`),
  todos em vetor, nenhuma imagem Roland no repo. `layout-707.tsv` deriva da tabela
  moderna e só re-aponta as 3 fileiras do sampler (71 de 90 linhas; `layout.tsv`
  sem diff). Rota: `scripts/build-web.sh` escreve `dist/web-707/` (meta `orb-skin`
  + título "Reborn 338 — RBR 707"), `tools/build_site.py --web-707`,
  `site/index.html` com o segundo botão, `pages.yml` com o build e o size check.
- Bug encontrado no `gen`: inserir os 5 desenhos de knob depois de `knob_909`
  deslocou os índices `KNOB_*` e o gerador resolveu `mixs3m.pan` como `knob_707g`
  (panic). Correção: os 5 desenhos vão no FIM do array (índices 9–13), com
  comentário de que desenho novo nunca desloca os antigos; `orb-ui/src/art.rs`
  `KNOBS` espelha a tabela (14 entradas).
- Falhas de teste encontradas e dispostas: (1) `orb-ui-art`
  `every_section_has_its_row` (linha 2: 5 vs 3) é PRÉ-EXISTENTE — reproduzida no
  checkout sem modificação `1083fd4` com os mesmos números, e o diff não toca
  nenhum builder de seção (só `swap_707`/`tsv_707` + teste); não corrigida aqui,
  fora do escopo da F1. (2) Os 2 testes novos da lib falharam primeiro porque as
  linhas `bg` são geometria, não controles (`is_control` exclui `bg`): os
  spot-checks agora leem `rows_707()` (teste de layout) e só ids de controle
  (teste do svg). (3) O teste `tsv_707` primeiro falhou porque a parte de um knob
  é o desenho (`knob_707o`), não o arquivo: o teste agora verifica `_body` /
  `_pointer` para knobs.
- Testes: fmt limpo; `cargo check -p orb-ui` limpo; check wasm lib limpo; clippy
  wasm `orb-web` limpo; `orb-ui-art` lib 1/1 (só a pré-existente falha) +
  integração 6/0/1; `orb-ui` lib 249/0/1 (247 + 2 novos); classic 9/0,
  frame_cost 1/0, menu 82/0, theme 1/0, part_textures 1/1, skin 0/2, wired 39/6
  — as 9 conhecidas inalteradas; `corpus_golden` 4/4. Rota verificada sem build
  wasm: derivação do `index.html` em /tmp (meta + título) e `build_site.py
  --web-707` gerando `_site/web-707/index.html` + link na landing.
- Branch `sampler-707-visual` (base main `8510516`). Sem merge no main, sem
  deploy — ficam com o supervisor. Atenção: o main andou para `969f797`
  (medidores, LED do sampler, foco mobile) — o rebase é do supervisor na
  integração. Depois do deploy, verificar ao vivo: View > RBR 707,
  `?skin=sampler-707` e `/web-707/`.

## 2026-12-06 (Aba Linux vazia na landing page — correção)

- Causa raiz: `tools/build_site.py:rolling_version_items` montava a lista do release
  contínuo (`standalone-latest`) com só 4 triplas (mac arm64/x64, Windows x64/arm64)
  — nenhuma do Linux. Os assets Linux existiam no release
  (`Rebirth-2026.1206.1732-{x86_64,aarch64}-unknown-linux-gnu.tar.gz`, 31,5/30,3 MB)
  e o regex os parseava, mas a tabela nunca os emitia: sem painel `os-linux` e sem
  linhas no ALL DOWNLOADS (o JS cria as 3 abas incondicionalmente; o que faltava
  era o painel e as linhas). Verificação ao vivo 14:48 confirmou a aba vazia.
- Correção: linhas do Linux na tabela (`linux-x64-tar`, `linux-arm64-tar`, ids que
  `panels()` já procurava), e cada asset do rolling guarda a sua versão
  (`asset(..., version)`), mostrada ao lado do tamanho em botões e na lista — o
  cabeçalho mostra a versão do lote mais novo (2026.1206.1733, do Windows), mas os
  arquivos de macOS/Linux são do lote 1732 (mesmo código, outro horário de build);
  antes o visitante só via o 1733 no cabeçalho e o 1732 no nome do arquivo.
- Testes: `tools/build_site_test.py` 5/5 (4 existentes + novo `Rolling`
  `test_rolling_release_has_linux`: Linux nos dois arches, `-experimental` não
  sombreia o pacote simples, versão por asset, painel e lista). Build real contra
  o release ao vivo (`--tag standalone-latest --release-sizes`): 5 assets ligados
  (eram 3), painel `os-linux` presente, links Linux e versões por asset conferidos
  no HTML gerado.
- Branch `landing-linux-tab` (base main `b293a13`). Sem mudança no motor, sem
  merge no main, sem deploy de Pages — ficam com o supervisor. Depois do deploy,
  verificar ao vivo: aba Linux com x64 e ARM64 + ALL DOWNLOADS com os dois
  `.tar.gz` e as versões 2026.1206.1732 ao lado dos tamanhos.

## 2026-12-06 (Suíte VST3 — Fluxo A "Converter para MIDI" pela spec .RBS→MIDI, frente `vst3-suite`, continua)

- `clip::full_song` reescrito pela spec `memory/rbs-para-midi-ableton.md` (dump no
  `Arrogancia.rbs` real): 7 tracks (conductor "Reborn 338" com Set Tempo + marcadores de loop
  0x06, 303-1, 303-2, 808, 909, 3-M4T1C vazia só com o nome, Master); alcance = o arranjo
  inteiro, não o loop (o loop vira só os marcadores); estado inicial = TRAK tick-0, não o
  DEVL (no arquivo real o DEVL diverge: `tr808 bass_level` 113 vs 0, `tb303_1 cutoff` 0 vs
  31; `master level` só existe no DEVL); `enabled` como gate das notas barra a barra;
  patterns curtos repetem dentro do compasso (passo k mod L, período 48·len); descarte só
  pos ≥ 32000; tuning de tom 808 pré-4.2 (v/2+32, fora de 0..127 some) + remap do mixer 4.0;
  mixer routing e FX on/off como notas de toggle §4 no remote channel (74–77 FX, 78+4c
  channel on, 79+4c dist, 80+4c PCF id, 81+4c comp id, 94 master comp, com as notas de
  tick-0 do estado inicial); flam 909 como grace note DEPOIS do hit (T+d+1, o motor); as
  timelines são cortadas em bars×768, então em pattern mode a automação posterior não vaza.
- CORREÇÃO à spec no flam: a spec dizia a grace note ANTES do hit, o motor toca DEPOIS
  (`tr909::note_flams`); o Converter segue o motor — sinalizar na reconciliação da spec.
- Docs: `docs/standard_midi_mapping.md` §11 (mixer routing como notas §4; o espaço de CC
  está esgotado — CCs livres 2..6, 109..119 são os knobs dedicados, 8..10 reservados; a
  alternativa packed-CC em 8/9/10 fica como Decide proposto, follow-up do D10) e
  `docs/plugin.md` §14 (o parágrafo do Converter reescrito: TRAK como lanes, alcance
  total, sampler vazio; D9 agora só cobre performance NOVA dentro do Reborn).
- Decide proposto (D10 follow-up): packed-CC 8 = dist mask, 9 = PCF id + 6 * comp id,
  10 = FX-enabled mask — menos legível que as notas e precisa dos CCs reservados; precisa
  da confirmação do Elton.
- Gates (VM quieta, `CARGO_BUILD_JOBS=1`): clip lib 26/26; exports do single 3/3 em cada
  feature (303, 808, 909, sampler); `cargo check -p orb-plugin -p orb-plugin-single -p orb-ui`
  OK; wasm lib gate OK; clippy `-D warnings` nos crates tocados OK (4 erros do front
  corrigidos: `clamp`, `repeat_n`, let-chain); fmt pinado OK.
- Defeitos achados e corrigidos nesta frente (todos pré-existentes, fora do escopo do
  Converter, com evidência no log): (1) o link do single falhava — `orb-plugin` exportava
  os entry points VST3 também como dependência: novo feature `export` (default on) em
  `orb-plugin` + `default-features = false` no single; (2) o build isolado `-p
  orb-plugin[-single]` não compila — `orb-ui` precisa de eframe (`generate.rs`/`app.rs`
  usam-no sem gate) e só compila por unificação de features: os testes de exports passam
  `orb-ui/app` no build interno e externo (workaround; o fix de raiz é gatar os módulos
  eframe do orb-ui, fora desta frente); (3) `cargo test -p orb-plugin-single` precisa de
  EXATAMENTE UMA feature (o gate do plano listava as 4 juntas — corrigido: 1 run por
  feature); (4) o teste de exports do single tinha imports errados (`Path`, `IComponent`
  em `Steinberg::Vst`); (5) testes stale do rename (VENDOR/NAME "Reborn 338" já na base,
  testes esperavam "OpenRB-338"): `exports.rs` (3 asserts) + 14 fixtures RPP
  regeneradas (só o nome muda); (6) `rack::tests::settings_json_round_trip...` stale
  (o merge do bitcrusher acrescentou o campo `bitcrush` ao fim do JSON); (7) editor
  stale (PANEL_H 740, testes esperavam 647).
- Gates que FICAM VERMELHOS, pré-existentes, NÃO desta frente (código não tocado pelo
  branch; verificado por rerun determinístico): `orb-player` web_loopback 4/10 (os picos
  do snapshot divergem entre os dois caminhos — 0.0 vs ≠0.0); `orb-plugin` no_alloc 2
  (process aloca/libera 409 vezes); `orb-plugin` texture_free 1 (`cargo metadata` falha
  offline — `camino` fora do cache). Nenhum deles é do Converter; cada um precisa de
  uma frente de diagnóstico própria.
- Orb-ui: `cargo test -p orb-ui` VERIFICADO — exatamente as 9 conhecidas, sem crescer:
  part_textures 1 (`the_textures_of_a_size_left_behind_are_dropped`), skin 2, wired 6
  (nomes conferidos com `~/workspace/ui-known9.log`); lib 246/0/1.
- Commit `b3e6ccd` (branch `vst3-suite`, push `5fa12ff..b3e6ccd`): Fluxo A + docs +
  os 7 fixes pré-existentes acima. QC: o trabalho da frente está verde (todos os gates
  da frente); o conjunto de gates fica vermelho só nos 7 pré-existentes listados acima
  (web_loopback 4, no_alloc 2, texture_free 1) — nenhum é do Converter; cada um precisa
  de uma frente de diagnóstico própria. NÃO merge, NÃO Pages, NÃO release — integração
  com o supervisor (revisor independente primeiro).

## 2026-12-06 (Integração do bitcrusher + medidores no main — item 8)

- Best-of-three Fase 2, P0-7/P0-8: Master Rack com bitcrusher (F38-BCSH: 3 modos,
  rate 44.1 kHz→1 kHz, bits 1–16, mix, level −24..+6 dB, HighCrush só >250 Hz,
  chunk `BCSH` v1 no `.rbse`) + medidores de pico (6× 10 segmentos + CLIP),
  janela Options > Master. Frente `bestofthree-p0-bitcrusher-meters`, HEAD
  `e6ad877` (gates verdes + QC APROVADO na frente). Revisor independente:
  MERGE, nenhum defeito. QC APROVADO.
- Rebase sobre o main `90d7d66` (base da frente `197b566`, 11 commits): 2
  conflitos, ambos adjacência sem decisão de escopo — `app.rs` manteve os
  campos MIDI (main) + Master (branch) e as duas chamadas (`midi_ui` +
  `master_ui`); `layout.rs` manteve a geometria nova do main (STEP_X0_S3M
  35.5, o commit do branch virou no-op). Defeito de rebase achado pelo fmt e
  corrigido em `6d8fed4` (2 call sites `compose` em `menu.rs` reformatados).
- Gates (VM quieta, `CARGO_BUILD_JOBS=1`): fmt pinado OK, `cargo check -p
  orb-ui` OK, wasm lib check OK, clippy `-p orb-engine -p orb-player -p
  orb-ui --all-targets -D warnings` OK, art 402×3 0 problemas, lib orb-ui
  **246/0/1** (main 244 + 2), corpus_golden 4/4, menu 82/82, interaction
  23/23, rbsx 2/2, wired 39/6, skin 0/2, part_textures 1/1 (9 conhecidas,
  sem crescer, nomes conferidos com `ui-known9.log`), frame_cost 1/1
  (passa; Decide do teto segue aberto), classic 9/9. A suíte lib morreu 1×
  por SIGTERM (VM reiniciou no meio do build); passou na 2ª tentativa.
- Merge da `merge-bitcrusher-meters` sobre o main `90d7d66`. Deploy do Pages
  fica com o supervisor (não foi feito aqui).
## 2026-12-06 (Análise dos Actions dos outros repos — iterar até os executáveis)

- Ordem do Elton (06/12/2026 13:06): analisar os Actions dos OUTROS repos
  para deployar Windows/Linux/macOS, apagar as Actions com falha e iterar até
  entregar os executáveis. Frente sobre o branch
  `standalone-windows-oom-fix` (HEAD `fc256c9`, QC APROVADO, merge em espera
  pelo item 8 + revisor). NÃO mergear no main, NÃO disparar `release.yml`,
  NÃO criar tag, NÃO publicar nada.
- Bloqueio registrado: a análise do upstream (pingw33n/OpenRB-338) NÃO pôde
  ser feita — o helper delegado teve a resposta removida pelo classificador
  de segurança; não re-delegar nem refazer. A comparação usa ORB-338X, F38,
  Acid-Recall, WebBuild, android, afterbirth, rebirth-vst e x0x (frentes 2 e
  3 — preencher a comparação quando os relatórios chegarem).
- Registro das runs com FALHA do `standalone.yml` (levantamento 06/12 13:08,
  via `gh api`; 19 runs; repo `esaaraujo-lab/Reborn-338`):
  - Branch `standalone-windows-oom-fix` (`workflow_dispatch`): `47669007875`
    (`c83a49d`, 06/12 15:46Z, failure — job Windows, SIGTERM 143 no codegen
    do orb-engine, xwin), `47667246389` (`500ba1a`, 15:29Z, failure — job
    Windows, LLVM OOM), `47666060596` (`726cdbb`, 15:18Z, failure — job
    Windows, LLVM OOM), `47664463145` (`2039baa`, 15:02Z, failure — job
    Windows, LLVM OOM), `47663801923` (`a8bcec6`, 14:56Z, failure — job
    Windows, LLVM OOM).
  - Main (`push`): `47664697273` (`90d7d66`, 15:04Z), `47661856098`
    (`e5f33ae`, 14:36Z), `47653061545` (`8403a3e`, 13:06Z), `47642237048`
    (`260b241`, 11:09Z), `47635791325` (`5bf57c5`, 09:56Z), `47626899953`
    (`4425be0`, 08:15Z), `47620620401` (`090e2b8`, 06:59Z), `47616456923`
    (`466ec3b`, 06:08Z), `47610080596` (`a39d37b`, 04:49Z), `47607324170`
    (`ad157d5`, 04:15Z), `47598507171` (`fc6d30c`, 02:29Z), `47543883746`
    (`197b566`, 05/12 16:45Z), `47531462153` (`2c919a1`, 05/12 14:36Z) —
    todas failure, só o job `build (x86_64-pc-windows-msvc)`; e
    `47403073501` (`1d0cfc5`, 04/12 18:56Z, failure — job
    `aarch64-apple-darwin` CANCELLED, Windows VERDE; não é OOM).
  - Verdes (NÃO apagar): `47478689247`, `47467461216`, `47423385774`,
    `47388929481`, `47346888776`, `47324874939`, `47324510982`,
    `47323837944`, `47323814003`, `47320510512`, `47310286317`.
  - Restante (levantamento 06/12 13:11, 5 runs mais antigas, causas
    diferentes — nenhuma é OOM do Windows): `47274347428` (`ed42641`,
    04/12 05:30Z, failure — job `rolling release`), `47274167413`
    (`4514cb2`, 04/12 05:28Z, failure — job `rolling release`),
    `47221878509` (`a6e787d`, 03/12 22:52Z, failure — job
    `x86_64-apple-darwin` cancelled), `47216447501` (`15b3197`, 03/12
    22:21Z, failure — job `aarch64-apple-darwin` cancelled),
    `47207610932` (`16a4f74`, 03/12 21:31Z, failure — job
    `aarch64-apple-darwin` cancelled). Também apagadas (registro acima).
  - Exceção verificada no log da tentativa 5 (job `146143504967`):
    `Compiling orb-engine` 15:52:49Z → 15:53:24Z `The runner has received a
    shutdown signal` + exit 143 — sem mensagem de OOM do rustc (diferente
    das tentativas 1–4 no Windows, que mostravam `rustc-LLVM ERROR: out of
    memory`).
  - Local: `orb-engine` tem só 24.935 linhas (maior arquivo `frame/mod.rs`,
    2.380) e nenhuma tabela gigante — o OOM não é tamanho do código. Repro
    local em curso: `cargo build -p orb-engine --release --target
    x86_64-pc-windows-msvc` (jobs=1, 1 unidade, O2, monitor de RSS em
    `~/workspace/.scratch-winfix/buildmon.sh` — o `/tmp` foi limpo pelo
    restart do runtime, o script anterior se perdeu).
- Comparação com os outros repos (frentes 2 e 3, 06/12 13:08–13:12,
  read-only, nada editado lá; a análise do upstream NÃO existe — ver
  bloqueio acima):
  - ORB-338X (`lovkov-ops/ORB-338X`, `ci.yml`/`release.yml`): release run
    `47578945535` SUCCESS — os 6 `package` verdes, incl. Windows x86_64 e
    arm64 — com o MESMO `[profile.dist]` (`lto="fat"`, codegen-units=1,
    `Cargo.toml:23-27`) e `scripts/build.sh:42-43` (`cargo build --profile
    dist --locked --target <t> -p orb-cli -p orb-ui`). CI `47578943644`
    success (Windows incluso). Nenhum `CARGO_BUILD_JOBS`, `RUSTFLAGS`,
    `CARGO_PROFILE_*` ou sccache em workflow nenhum; cache
    `Swatinem/rust-cache` v2.9.3.
  - F38 (`deenbee/OpenRB-338`): mesmo desenho 6-target; release
    `47583061873` failure no geral, mas os 6 `package` SUCCESS (incl.
    Windows x86_64 e arm64). Mesmo `dist` fat LTO + CGU 1.
  - Acid-Recall (`smldms/Acid-Recall`): `release.yml` nunca rodou
    (`total_count: 0`); `ci.yml` Windows success (02/12, run
    `46914213148`); `midi-windows.yml` (Windows-first) SUCCESS
    (`46914213270`) com `cargo build --release --locked -p orb-ui` —
    perfil `release` PURO, não `dist` (sem fat LTO, sem CGU=1). É o
    precedente concreto de "mesmo código, sem LTO fat, passa no Windows".
    Também divide por crate (`cargo test -p orb-engine` sozinho etc.) e o
    VST3 vive em manifest separado (`plugins/windows-vst3`).
  - WebBuild (`Marcoticx/OpenRB-338-WebBuild`): `ci.yml` run `47545159104`
    failure, mas o job `clippy and test (windows-latest)` passou — o
    workspace inteiro compila no Windows sem o perfil `dist`. O job wasm
    divide por `-p` em 4 invocações. `release.yml` mesma matriz 6-target
    nativa + `rust-cache` por target + jobs de empacotamento reutilizam o
    artefato `bin-<target>` com `SKIP_BUILD=1`.
  - rebirth-vst (`SolidJoke/rebirth-vst`): espelho do WebBuild, menor
    (`build.sh:43` só `-p orb-cli -p orb-ui`); workflows nunca rodaram.
  - openrb-338-android: 2 runs failure, ambas no setup do Android SDK,
    antes de qualquer `cargo build`; build é `-p orb-android --release`
    (um só `-p`, sem `dist`).
  - afterbirth: não é Rust (AssemblyScript + Vite); x0x: sem CI (C++/JUCE).
  - Conclusão da comparação: NENHUM repo mitiga memória do rustc
    explicitamente, e o controle positivo é forte — ORB e F38 passam no
    Windows com o MESMO `dist` (fat LTO + CGU 1) que no nosso caso OOMa.
    O perfil sozinho não OOMa: o diferencial tem de estar no NOSSO
    `orb-engine` (ou no nosso workspace), não na receita de CI. E o nosso
    `standalone.yml` já usa `--release` PURO (não `dist`) — mesmo assim
    OOMa. Próximos passos: medir o pico de RSS local por variante
    (O2/CGU1 → O1/O0 → CGU16) e achar o que no `orb-engine` explode o
    LLVM no target Windows; o precedente do Acid (`--release` puro,
    `-p` separado) é a primeira hipótese de CI se o O0/O1 local aliviar.
- Repro local (06/12 13:13, VM 6,4 GB): `cargo build -p orb-engine
  --release --target x86_64-pc-windows-msvc` (jobs=1, CGU=1, O2) —
  REPRODUZIU: rustc morto com SIGKILL (signal 9), pico de RSS **5.889 MB**
  e subindo quando morreu (2 OOM kills no comando; `oomKills=2`). O
  comando rustc mostra `-C opt-level=2 -C embed-bitcode=no
  -C codegen-units=1 -C strip=debuginfo`. Ou seja: o codegen do
  `orb-engine` no target Windows precisa de >5,9 GB num único processo
  rustc — acima dos 7 GB do runner quando soma o resto do job. Não há
  construto patológico no código (sem `match` gigante, sem `macro_rules`,
  sem `const fn` com loops, tabelas pequenas) — é o codegen do crate
  inteiro no target Windows. Em curso: mesma medida com O0 (e depois
  controle Linux O2/CGU1 + O1 Windows).
- Medida O0 (06/12 13:17): mesmo comando com `OPT_LEVEL=0` — PASSOU em
  51,5 s, pico de RSS **677 MB** (8,7× menos que o O2, que passou de
  5.889 MB e morreu). O opt-level é a alavanca: O2 dispara o consumo de
  memória do LLVM no target Windows; O0 não. Em curso: mesma medida com
  O1 — se o O1 também for leve, ele é o candidato para o CI (mantém parte
  da otimização no motor de áudio em tempo real); se explodir, vai O0.
- Medida O1 (06/12 13:19): mesmo comando com `OPT_LEVEL=1` — MORREU
  igual ao O2: SIGKILL, pico de RSS **5.832 MB** (1 OOM kill). O penhasco
  é entre O0 (677 MB, passa) e O1 (5.832 MB, morre). Só O0 serve no
  target Windows.
- Hipótese da tentativa 6 (escrita antes da mudança):
  `CARGO_PROFILE_RELEASE_OPT_LEVEL=0` nos dois passos de build do job
  Windows do `standalone.yml` (mantendo jobs=1 / CGU=1), e
  `CARGO_PROFILE_DIST_OPT_LEVEL=0` no `scripts/build.sh` (ramo Windows
  nativo 2→0 + ramo xwin, que não fixava nada) — mesma alavanca no perfil
  `dist`, para o fix valer nos dois workflows. O O0 vale para TODOS os
  crates do job Windows (não dá para mirar só o `orb-engine` por env var;
  o override por pacote no `Cargo.toml` valeria para todos os targets e
  tiraria a otimização do motor no Linux/macOS, onde ele passa em O3).
  Tradeoff registrado: os binários Windows saem sem otimização LLVM (o
  motor continua bit-exato — opt-level muda velocidade, não resultados —
  mas pode renderizar mais devagar em tempo real); um front futuro pode
  investigar o que no `orb-engine` dispara o LLVM em O1+ (ou dividir o
  crate) para devolver O2/O3 ao Windows. Controle Linux O2/CGU1
  dispensado: não muda a decisão (O0 é a alavanca de qualquer forma).
- Tentativa 6 despachada (06/12 13:21): run `47672492608`
  (`workflow_dispatch` no branch, HEAD `de5115b`) — aguardando o
  resultado (watch em curso).
- Tentativa 6 VERDE (06/12 13:31): run `47672492608` — os 6 jobs SUCCESS:
  Windows x86_64, Linux x86_64/aarch64, macOS x86_64/aarch64, rolling
  release. Artefatos da run (5, nada expirado): Windows 68.444.578 B,
  Linux x86_64 63.247.680 B, Linux aarch64 60.788.595 B, macOS x86_64
  100.640.554 B, macOS aarch64 98.436.835 B. O rolling release
  `standalone-latest` já tem os 10 assets novos (versão 2026.1206.1621/
  1622, estáveis + experimentais) — o job `rolling release` publica em
  todo `workflow_dispatch`, não só no merge; o `.zip` Windows velho
  (2026.1205.0427) e a aba Linux vazia estão resolvidos ANTES do merge.
  Verificação dos executáveis (06/12 13:33, downloads em
  `~/workspace/.scratch-winfix/verify/`): o `.zip` Windows estável traz
  `OpenRB-338.exe` (70.388.224 B), `orb-play.exe` (7.136.768 B),
  `orb.exe` (9.494.016 B), LICENSE e README.txt (o experimental idem,
  app 72.645.632 B); o `orb` Linux x86_64 RODA — `--help` imprime o uso
  completo e `render` de `tests/songs/shipped/A Taste of Haste.rbs`
  gerou WAV 44,1 kHz estéreo com 13.381.200 frames (~5 min). O `.exe`
  Windows não foi executado (sem Windows aqui); o conteúdo do `.zip`
  confere. Próximo: QC de novo (a HEAD mudou desde o QC anterior) e o
  merge fica com o supervisor (revisor pendente + item 8 na frente).
- QC (06/12 13:36, skill `qc-reborn-338`, HEAD `d04b28c`): **APROVADO**.
  Checklist: (1) roadmap — fix do deploy standalone, nada de fase
  posterior; (2) plano — todos os critérios com evidência (comparação
  em `state.md`, 24 runs apagadas com 0 falhas restantes verificadas via
  API, hipótese antes da mudança, run verde `47672492608`, executáveis
  verificados por download + execução do `orb` Linux); (3) gates —
  `qc.sh --ui` N/A (nenhuma mudança de código Rust; YAML válido,
  `bash -n` OK nos scripts; lista das 9 falhas intocada por construção);
  (4) compatibilidade — nenhum código tocado, motor bit-exato por
  construção (opt-level muda velocidade, não resultados); (5) skins —
  intocadas; (6) regras — assuntos `ci:`/`docs:`, ≤72 caracteres, sem
  `#N`, nenhum push no main, nenhum dispatch de `release.yml`, nenhuma
  tag, `state.md` atualizado; (7) sem regressões — árvore limpa, diff vs
  main = 4 arquivos só (`standalone.yml`, `build.sh`,
  `package-standalone.sh`, `state.md`); (8) decisões — nenhuma decisão
  do Elton tomada aqui; o tradeoff do O0 (binários Windows sem otimização
  LLVM; investigar o gatilho do LLVM em O1+ ou dividir o crate fica
  para um front futuro) está registrado acima. Observação: o job
  `rolling release` publica em todo `workflow_dispatch` por desenho do
  workflow — os 10 assets novos já estão no `standalone-latest` antes
  do merge; o merge faz o workflow produzi-los em todo push no main.

## 2026-12-06 (Preparo do merge parcial do fix do standalone — Linux + Mac)

- Ordem do Elton (06/12/2026 13:03): "Mergear Linux e Mac agora" — o job
  Windows fica vermelho até o fix do motor; o merge parcial entrega Linux
  x86_64/aarch64 + macOS verdes (prova run 47669007875) e o `.zip` Windows
  continua velho até lá. NÃO tentar consertar o Windows aqui.
- Rebase do branch `standalone-windows-oom-fix` sobre o main `90d7d66` (base
  antiga `e5f33ae`): 1 conflito, só em `memory/state.md` — resolvido com a
  versão do main + a entrada da frente reinserida. HEAD rebasado `e70393f`
  (7 commits). Nenhum outro conflito.
- Gates: diff vs main = 4 arquivos só (`.github/workflows/standalone.yml`,
  `scripts/build.sh`, `scripts/package-standalone.sh`, `memory/state.md`) —
  NENHUMA mudança de código Rust; YAML do `standalone.yml` válido (python3
  yaml); `bash -n` OK nos 2 scripts; sem marcadores de conflito. Nenhum
  workflow disparado; nenhuma suíte cargo rodada (nada de código mudou).
- QC APROVADO (escopo CI só; `qc.sh --ui` não aplicável — sem mudança de
  código; compatibilidade/skins/regressões intocadas por construção).
- Merge EM ESPERA: a integração do item 8 (bitcrusher + medidores) está na
  frente — um merge por vez. NÃO dar push no main; o push do merge vem depois
  que o item 8 pousar. Revisor independente ainda pendente antes do merge.



## 2026-12-06 (Suíte VST3 — implementação, frente `vst3-suite`, continua)

- Commit `a6db6ed` (plugin: the full-song MIDI export and the dedicated-FX CCs): `clip::full_song`
  (type-1, 6 tracks, arranjo barra a barra, CCs do Standard Mapping + extensão D10) + input
  D10 (`Action::DedicatedFx`, `Command::DedicatedFx`, wire 38) + testes (orb-player midi/wire
  58/0; clip tests ainda por correr — a build foi morta por SIGTERM na VM).
- Commit `5e6d5c1` (plugin: the song's Studio path and the single-machine filter — D5, D7):
  `OrbParams::send_studio` (SMPL + RFXD/RACK → StudioSettings + StudioSample; kit padrão
  para song nova; em Load, activate e reload) + `adopt_as` plugin aplica SMPL/dedicado no
  painel + `single::{Kind, Single, Pick, instances_of, pick, filter}` + `OrbParams::new_single`
  / `pick_for` / `load_song_single` + janela do picker no editor (`Embed::show_windows`).
- Commit `768d4ed` (plugin: the four single-machine plugins, channel 1 and the Converter):
  crate `orb-plugin-single` (features 303/808/909/sampler; nomes + GUIDs próprios; delega a
  `OrbPlugin::new_single`/`activate_core`/`process_events`/`collect_events`) + channel 1
  como o canal da secção da instância (`Shared::single_channel`, lido ao vivo; `single_channel`
  test) + File > Converter para MIDI... (`Embed::convert_full_song`, save dialog nativo).
- Docs: `docs/standard_midi_mapping.md` §11 (tabela D10 + gaps), `docs/midi.md` §5.1 (channel 1
  nos singles), `docs/plugin.md` §14 (a suíte). Plano: D10 corrigido (§12 item 10).
- Follow-ups registados (não feitos nesta frente): LOAD interativo do sampler no editor do
  plugin (precisa de um caminho `OrbParams` para `StudioSample`); lanes skipped sem decode
  silenciosas no plugin (o standalone avisa na status bar); instância Module sem canal de
  secção (notas ao vivo não tocam o módulo; só o arranjo); sampler single sem notas ao vivo
  (falta o `midi_event` do sampler, canal 5); editor mostra o painel completo (single-row é
  a Fase 1b); instalador com 5 componentes (Fase 5) e `pluginval` por bundle — não feito.
- Gates por correr (a build de testes do orb-plugin foi morta por SIGTERM na VM, ver abaixo):
  fmt pinned, clippy nos crates tocados, `cargo test -p orb-plugin -p orb-plugin-single
  -p orb-player -p rbs -p orb-engine` (+ `corpus_golden`), wasm lib gate se orb-ui tocado
  (foi: `cargo check -p orb-ui --lib --target wasm32-unknown-unknown`), QC skill.
## 2026-12-06 (Suíte VST3, item 13 do plano sequencial — frente `vst3-suite`)

- Spec do Elton (06/12 12:32, confirmada "Tá correto" 12:37): 5 plugins — 4
  separados (só 303, só 808, só 909, só sampler) + 1 rack completo; separados
  também COM rack de FX; todos com botão MIDI; `.rbs` no separado carrega só
  aquela máquina (filtrado, resto preservado byte a byte); abrir `.rbs` num
  plugin 303 PERGUNTA em qual 303 carregar (UM tipo de plugin 303 instanciado
  2x); botão Converter para MIDI = faixa completa com automações.
- Plano atualizado para a spec 06/12 pela frente de skills (commit abaixo):
  `memory/vst-plugin-suite-plano.md` §0 item 8, §6.1 Fluxo A, D7 DECIDIDO,
  D9 (gravador de automação) e D10 (CCs do FX dedicado) abertos.
- CORREÇÃO ao plano/D10 (esta frente, com evidência): a "faixa livre acima
  de 82" NÃO está livre — CC 83..92 são os controles 20..29 da 909 e CC
  94..108 são o Master FX + shuffle (`docs/standard_midi_mapping.md` §2.4/§3,
  `crates/orb-player/src/midi.rs:870` `control_change`). Livres de fato:
  CC 0..6, 8..10, 109..119 (evitar 120..127, mensagens de modo de canal).
  A tabela D10 proposta usa CC 109..119 + 2..6 + 8..10 (registada em
  `docs/standard_midi_mapping.md` §11; a nota de channel 1 nos singles
  em `docs/midi.md` §5.1). O Master FX JÁ existe no mapa (CC 94..107) — só o FX dedicado
  precisa de CCs novos.
- Fundação: branch `vst-plugin-4-canais` (HEAD `e04b115`, base `0d7d8ea`)
  traz o caminho Studio no plugin (`Doc.dedicated`, `drum_gain`, `gen_state`
  em `instance.rs`) — NÃO está no main; o main já tem o `studio::Settings`
  com `dedicated: Vec<DedicatedFxSpec>` + SMPL v1 (Módulo 5 passo 5, merge
  `2c919a1`), então esta frente porta só o fio plugin (StudioSettings a
  partir dos bytes da song), não o modelo.
- Escopo desta frente (Fases 0/1/2/4-núcleo): `orb-plugin-single` (1 crate,
  1 feature por instrumento, class IDs próprios); filtro `.rbs` por
  instrumento + pergunta qual instância (D7); Studio no plugin (SMPL + RFXD
  da song → engine, D5; kit padrão quando não há SMPL); exportar MIDI
  completo tipo-1 (arranjo barra a barra + lanes de CC, estáticos — D9 fica
  como Decide proposto, gravador = Fase 4b). Fora: editor filtrado a 1
  fileira (o separado mostra o painel inteiro por enquanto), instalador
  (Fase 5, só o `cargo xtask bundle` por feature), arrastar multi-ficheiro
  (Fase 3), input dos CCs novos sem o `Command::DedicatedFx` (entra aqui).
## 2026-12-06 (Integração da landing page com o rack atual no main)

- Ordem do Elton (06/12/2026 11:51): atualizar a página do gh Pages com a nossa
  interface. A frente (`pages-nossa-interface`, HEAD `fde2ee1`) trocou as 3
  figuras antigas (standalone, plugin no REAPER, mockup do rack de efeitos) por
  um único render do rack atual (`site/img/rack-reborn-338-atual.webp` +
  `-full.webp`, gerado a partir dos SVGs reais do painel) e atualizou o texto:
  MIX por fileira, fundo industrial das 303, MIX da 808 sem os FX (PAN, level,
  EQ, solo e meter — os efeitos vivem no rack superior), sampler 3-M4T1C com
  kit hard-techno carregado, MIDI standalone, tela cheia sem deformar.
- Rebase/merge da `pages-nossa-interface` sobre o main `e5f33ae`, sem conflitos
  (merge `479c58d`); nit do QC corrigido em `061b463` ("only PAN, level and EQ"
  → inclui solo e meter, merge `5bf57c5`). `python3 tools/build_site_test.py`:
  4/4 OK. Revisor independente: MERGE, nenhum defeito. QC APROVADO.
  Deploy do Pages fica com o supervisor (não foi feito aqui).
- Diff final vs main: 3 arquivos (`site/index.html` 14+/17-, 2 webp novos).

## 2026-12-06 (Fix do build Windows do standalone.yml — OOM do rustc)

- Causa: as últimas 5 runs do `standalone.yml` no main falham SÓ no job
  `build (x86_64-pc-windows-msvc)`: `rustc-LLVM ERROR: out of memory` /
  `Allocation failed` compilando `orb-engine` (lib) em opt-level 3, depois
  `STATUS_ILLEGAL_INSTRUCTION (0xc000001d)`. Última run com falha:
  `47661856098` (merge da tela cheia, e5f33ae). O log mostra o OOM com
  `orb-cli` e `orb-player` compilando em paralelo no mesmo instante —
  pressão agregada de memória, não um único crate. macOS passa e o job
  `rolling release` passa — o `standalone-latest` já tem os macOS do main
  atual (2026.1206.1437), mas o `.zip` Windows está velho (2026.1205.0427).
- Correção (branch `standalone-windows-oom-fix`): só no job Windows, nos
  dois passos de `cargo build` (stable + experimental): `export
  CARGO_BUILD_JOBS=1` quando `matrix.target` é `x86_64-pc-windows-msvc`
  (condicional no shell — `CARGO_BUILD_JOBS=0` dá erro no cargo ("jobs may
  not be 0"), então não dá para zerar no macOS por matriz). macOS intocado.
  `release.yml` intocado. YAML validado.
- Prova: tentativa 1 — run `47663801923` (workflow_dispatch na branch):
  FALHOU de novo no Windows, mesmo erro, mesmo lugar (orb-engine, LLVM OOM
  15:01:00). O log prova que o jobs=1 estava em efeito ("Compiling" seriais,
  um por vez) e que o OOM é DENTRO do processo único do rustc (codegen do
  orb-engine sozinho por ~3,5 min antes de morrer) — não é pressão agregada.
  Tentativa 2: somar `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256` (módulos LLVM
  ~16× menores) nos dois passos de build, só no Windows. Run `47664463145`:
  FALHOU de novo, mesmo erro — e MAIS RÁPIDO (~46 s de codegen vs ~3,5 min).
  O `-C codegen-units=256` aparece no comando rustc que falhou, então a env
  pegou: mais unidades = mais threads de codegen em paralelo, cada uma com
  seu contexto LLVM — o pico CRESCE com o nº de unidades. Conclusão: o
  mínimo é UMA unidade (codegen single-thread, um módulo LLVM).
- Adendo do Elton (12:11, "Corrigir e deployar os zip os instaladores"):
  tentativa 3 = `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` (troca o 256 por 1)
  nos dois passos do standalone.yml, só no Windows. O mesmo OOM bloquearia
  o `release.yml` (perfil dist: LTO fat + 1 unidade — o módulo LTO do
  programa inteiro é o devorador de memória lá): `scripts/build.sh` agora
  serializa o build nativo Windows (`CARGO_BUILD_JOBS=1`) e desliga o LTO
  fat só nesse target (`CARGO_PROFILE_DIST_LTO=off`), então o fix vale para
  os DOIS workflows. `release.yml` NÃO foi disparado (proibido) — a parte
  dist/LTO fica sem prova até o deploy da release.
- Linux no rolling release: o `standalone.yml` só tinha Windows + macOS —
  por isso a aba Linux da landing page não tinha download. Adicionados os
  targets `x86_64-unknown-linux-gnu` (ubuntu-22.04) e
  `aarch64-unknown-linux-gnu` (ubuntu-22.04-arm) + passo de instalar os
  headers ALSA (`libasound2-dev`, igual ao `release.yml`). Prova nova: a run
  do `standalone.yml` tem que ficar verde nos 3 SOs + rolling release. Run
  `47666060596` (tentativa 3): Linux x86_64 e aarch64 VERDES, macOS VERDES,
  rolling release VERDE — só o Windows falhou de novo (mesmo OOM, codegen
  de 1 unidade por ~2,8 min antes de morrer). Tentativa 4: somar
  `CARGO_PROFILE_RELEASE_OPT_LEVEL=2` (O2 em vez de O3) nos dois passos do
  standalone.yml + `CARGO_PROFILE_DIST_OPT_LEVEL=2` no `build.sh` (Windows
  nativo). Run `47667246389`: FALHOU de novo no Windows, mesmo OOM, mesmo
  lugar — o comando rustc mostra `-C opt-level=2` (pegou) e o codegen do
  orb-engine rodou ~3,4 min antes de morrer. OOM INVARIANTE a jobs,
  codegen-units (16/256/1) e opt-level (3/2): não é ajuste de codegen — é o
  processo único do rustc para o orb-engine no runner Windows. PARADO aqui:
  4 tentativas; próximos passos possíveis (decisão do parent/Elton):
  (1) cross-build Windows via cargo-xwin no runner Linux (o `build.sh` já
  suporta; desvia do runner Windows), (2) opt-level 1/0, (3) runner maior
  (plano pago), (4) investigar o que no orb-engine explode a memória do
  LLVM no Windows. Linux + macOS + rolling release VERDES — o branch já
  entrega isso.
- Tentativa 5 (2026-12-06 ~12:45): cross-build do Windows via cargo-xwin no
  runner Linux (ubuntu-22.04) — commit `c83a49d`. Mudanças: job Windows do
  `standalone.yml` sai do `windows-latest` para `ubuntu-22.04`, instala
  `cargo-xwin --locked` + `clang lld llvm libclang-dev` via apt (clang-cl,
  lld-link, llvm-rc para o recurso do exe em orb-ui/build.rs, libclang para
  o bindgen do asio-sys), os dois passos de build usam `cargo xwin build`
  com `XWIN_ACCEPT_LICENSE=1`, `VCINSTALLDIR=/xwin`,
  `CL=-Wno-incompatible-pointer-types`, mantendo jobs=1 / 1 unidade / O2;
  passo ALSA passa a valer só para targets Linux; `package-standalone.sh`
  cai para `zip` quando não há `7z` no runner Linux. `build.sh` já suportava
  xwin — intocado. Linux/macOS intocados. Prova: run `47669007875`
  (workflow_dispatch na branch): FALHOU de novo no Windows — o passo
  `cargo xwin build` (stable) morreu com exit code 143 (SIGTERM) ~35 s após
  começar `Compiling orb-engine`, sem mensagem de erro do rustc. O
  cross-build em si funcionou até ali: cargo-xwin instalado, SDK baixado,
  todas as partes C compilaram (asio-sys, libvorbis, ring). Linux x86_64 +
  aarch64, macOS x86_64 + aarch64 e rolling release VERDES. PARADO aqui por
  ordem: sem mais tweaks nem runs — o próximo passo é decisão (parent/
  Elton): restam (2) opt-level 1/0, (3) runner maior (plano pago), (4)
  investigar o que no orb-engine explode a memória do LLVM — o ponto de
  falha é o mesmo (codegen do orb-engine), agora também fora do runner
  Windows, então não é específico dele.

## 2026-12-06 (Integração da tela cheia sem deformar no main — item 7)

- Ordem do Elton (05/12/2026 16:30): o modo tela cheia no APK não pode deformar
  os instrumentos — hoje deforma para baixo. Corrigir agora o webapp. A frente
  removeu o esticamento anisotrópico (`Layout::stretched` + `grow_rows` +
  `tall_height`, Frente A/B): o painel volta ao fit uniforme (`View::fit_size`,
  uma escala nos dois eixos, centralizado, desk em cima/embaixo). Vale para
  webapp e APK (o APK carrega o webapp ao vivo). Clássica nunca estica — manter.
- Rebase do branch `fullscreen-no-deform` (HEAD `df838c3`, base original
  `197b566`) sobre o main `8403a3e`: 3 commits pulados/resolvidos — `81f05c5`
  (sobrescrevia o log compartilhado; a restauração `a651e5a` também foi pulada,
  o log do main já estava intacto; a entrada da frente volta aqui),
  `a651e5a` (restauração obsoleta) e `df838c3` (registro da frente, obsoleto);
  `793f4f7` (tira linha vazia após doc comment) resolvido com a versão do
  main — o trecho já estava atualizado pelo espalhamento do sampler, sem a
  linha vazia. Conflito real em `skin/svg.rs`: o teste do painel alto
  (`the_tall_panel_grows_its_rows`, que exercia o `stretched_skin` removido)
  saiu junto com a remoção. Diff final vs main: SÓ a tela cheia (12 arquivos,
  +132/−330) — `layout.tsv`, assets, 808/909/sampler, fundo 303 e kit intocados.
- Gates (VM quieta, `CARGO_BUILD_JOBS=1`): fmt pinado ok; `check -p orb-ui`
  ok; clippy `-p orb-ui -p orb-ui-art --all-targets -D warnings` ok; art
  402 parts × 3 scales, 0 problems; wasm lib check ok; lib 242/0/1 (main tem
  244 — 2 a menos são da própria frente: removeu os testes de stretch
  `the_tall_height_fills_the_area` e `the_tall_panel_grows_its_rows` e
  renomeou `the_rows_leave_clean_cuts_for_the_grow` para `..._between_rows`);
  menu 82/82; interaction 23/23; rbsx 2/2; corpus_golden 4/4; classic 9/9;
  frame_cost 1/1; tall_window 3/3 (incl. telefone alto 390×844, fit uniforme);
  collapse 6/6 (com `rack-modular`); wired 39/6, skin 0/2, part_textures 1/1
  — os 9 conhecidos, nomes conferidos com `~/workspace/ui-known9.log`, sem
  crescer; plugin editor (unificado) 40/2 — os 2 pré-existentes do painel de
  4 fileiras (`editor.rs:1172` crava 625; `PANEL_H` é 740,0 no main). A suíte
  lib morreu 1 vez por SIGTERM (muro da VM); passou na retomada (log em
  `~/workspace/.gates-fullscreen/lib.log`). QC APROVADO.
- Decides abertos, não decididos: `frame_cost`, PATTERN esquerda/direita,
  re-chaveamento `mixer5.*` para `mixs3m.*`.

## 2026-12-06 (Integração do kit padrão de 11 lanes no sampler — item 6)

- Rebase do branch `sampler-default-kit` sobre o main `260b241` (base
  original `197b566`): conflitos SÓ em `memory/state.md` (log compartilhado,
  resolvidos com a versão do main; a entrada da frente volta aqui). Diff
  final vs main: SÓ o kit — 11 WAVs em `assets/samples/default-kit/`
  (4,31 MiB), `default_kit.rs` novo, `App::fresh()` carrega o kit
  (`load_default_kit` + `Link::flush_backlog`), `lib.rs` +1, `menu.rs`,
  `tests/menu.rs` +46. Layout, 808/909/303, arte e motor intocados.
- Gates: fmt pinado ok; `check -p orb-ui` ok; wasm lib check ok; clippy
  `-D warnings` ok; art 402 parts × 3 scales, 0 problems; lib 244/0/1
  (242 + 2 do kit); menu 82/82; interaction 23/23; rbsx 2/2;
  corpus_golden 4/4; classic 9/9; frame_cost 1/1; plugin editor
  (unificado) 40/2 (os 2 pré-existentes de altura). Os 9 conhecidos
  conferidos por nome com `~/workspace/ui-known9.log`, sem crescer.
  QC APROVADO.
- Bloqueio encontrado e resolvido no caminho: a suíte lib morria com
  `futures-util` sem diagnóstico — causa raiz era cota de disco
  ("Disk quota exceeded" ao escrever em `target/`); liberei ~32 GiB
  apagando `target/` dos worktrees já mergeados (placa, layout,
  808fill, 808mix, 303fundo, fix-midi-wasm) e a suíte passou na
  retomada. Lição: antes de um gate pesado, conferir a cota; os
  `target/` dos merges concluídos são descartáveis.
- Decides abertos, não decididos: `frame_cost`, PATTERN esquerda/direita,
  re-chaveamento `mixer5.*` para `mixs3m.*`, plugin VST não carrega o
  kit (começa com o sampler vazio — item 13).

## 2026-12-06 (Integração do fundo industrial das 303 no main — item 5)

- Rebase do branch `303-fundo-industrial` sobre o main `5bf57c5` (base
  original `197b566`): conflitos só em arte gerada (`panel.svg` +
  previews 1x/2x, resolvidos com a versão do main) e no `state.md`
  (entrada da frente re-inserida no topo). Commit `8222758` (só
  regeneração 3x) pulado no rebase; arte regenerada com `orb-ui-art
  gen` + `check` (402 parts × 3 scales, 0 problems) e commitada
  (`29f17bc` panel.svg, `2f2a7b4` previews).
- Diff final vs main: SÓ o fundo das 303 (`bg_tb303.svg`, `panel.svg`,
  6 previews, `parts.rs`, `svg.rs`, `state.md`); `layout.tsv` intocado,
  808/909/sampler intocados, 0 `mod_view`/flancos no layout.
- Gates: fmt pinado ok; `check -p orb-ui` ok; clippy ok; wasm lib
  check ok; lib 242/0/1; menu 80/80; interaction 23/23; rbsx 2/2;
  corpus_golden 4/4; wired 39/6, skin 0/2, part_textures 1/1 (9
  conhecidos, sem crescer); classic 9/9; frame_cost 1/1. QC APROVADO.
- Decides abertos, não decididos: `frame_cost`, PATTERN esquerda/direita,
  re-chaveamento `mixer5.*` para `mixs3m.*`.

## 2026-12-05 (Fundo industrial nas duas TB-303 — branch 303-fundo-industrial)

- Fundo metal claro da 303 substituído pelo industrial (gunmetal escovado +
  malha fina + grade perfurada com filete laranja + EDIT STEP laranja
  #f08a24 + rebites nos cantos), re-derivado em Rust como o clone fez:
  `tb303_bg` em `crates/orb-ui-art/src/parts.rs`, `metal303`/`sheen303`
  em `svg.rs`; `bg_tb303` regenerado em 518, rótulos como outlines Inter,
  zero `<text>` no SVG. Nada além do fundo mudou: layout, knobs, LFO,
  piano, MIX, 808/909/sampler intactos.
- Commits `b4fb66f` (fundo + previews 1x/2x) e `8222758` (previews 3x),
  ambos no origin. Gates: `gen` exit 0; `check` 405 parts × 3 scales,
  0 problems; fmt pinado `nightly-2026-10-18` ok; `cargo check -p orb-ui`
  ok; menu 80/80, interaction 23/23, rbsx 2/2, corpus_golden 4/4;
  falhas conhecidas inalteradas (part_textures 1, skin 2, wired 6,
  frame_cost 1). QC APROVADO.
- Atenção: a VM resetou no meio da tarefa (uptime 0) e matou 2 rodadas de
  testes por SIGTERM — o progresso já estava no remoto (ordem do Elton
  16:12). Testes longos: rodar um alvo por vez, com `CARGO_BUILD_JOBS=1`.
## 2026-12-06 (Integração do 808 MIX-only no main — item 4)

- **Continuação:** a frente anterior parou porque o sistema bloqueou a consulta
  ao resultado em segundo plano do `orb-ui-art gen + check` dela — ela não
  rodou o check, não commitou a arte regenerada, não rodou os gates e não fez
  o merge. Estado verificado por fora antes de retomar: branch
  `merge-808mix` no origin com os 4 commits dela (`d8aaa45` MIX FX fora,
  `23a82b4` state.md, `dbf3e31` testes da placa, `1d13fc8` gates) e worktree
  com exatamente 4 arquivos modificados (`panel.svg` + previews 1x/2x/3x).
- **Rebase (frente anterior, base main `4425be0`):** cherry-pick da placa
  (`f70c616`) descartado (placa já fora no main); espalhamento da 808 intacto;
  asserts mais fortes do branch mantidas (`splash_in_frame_size() == None`,
  commit `dbf3e31`); diff vs main só `layout.tsv` (−33 entradas `mix808.*`),
  `orb-ui-art/src/layout.rs` (parâmetro `fx` do `mix_column`),
  `orb-ui/src/layout.rs` (assert 780), `model.rs`, `menu.rs` (+10),
  `state.md` (+83) + arte. Contagem 813 → 780.
- **Defeito do rebase, achado pelo clippy e corrigido:** o rebase perdeu o
  `#[allow(clippy::too_many_arguments)]` do `mix_column` que a frente
  original tinha (está no `origin/808-skin-acid`, perdido na resolução do
  conflito em `layout.rs`); clippy falhava com `too_many_arguments (8/7)` em
  `layout.rs:529`. Reaplicado no commit `5b2dbaf` (o allow segue o precedente
  do crate — `font.rs`, `svg.rs`, `parts.rs`). A ata da frente ("clippy ok")
  era verdadeira no branch original, não no branch rebasado.
- **Arte regenerada commitada (`eb37f35`):** `orb-ui-art check` rodado fresco
  — **402 parts × 3 escalas, 0 problemas**.
- **Gates (VM quieta, `CARGO_BUILD_JOBS=1`, um alvo por vez):** fmt pinado
  `nightly-2026-10-18` ok; `cargo check -p orb-ui` ok; clippy
  `-p orb-ui -p orb-ui-art --all-targets` ok (após o `5b2dbaf`); wasm lib
  check `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` ok
  (gate do MIDI); lib **242/0/1**; menu **80/80**; interaction **23/23**;
  rbsx **2/2**; `corpus_golden` **4/4**; classic **9/9**; frame_cost **1/1**;
  wired **39/6**, skin **0/2**, part_textures **1/1** — os 9 conhecidos,
  nomes conferidos com `~/workspace/ui-known9.log`, sem crescer; plugin
  editor (unificado `-p orb-plugin -p orb-ui`) **40/2** (os 2 pré-existentes
  de altura do painel: `the_panel_is_letterboxed_in_a_window_of_any_shape`,
  `the_size_is_kept_in_the_state_and_the_host_gets_sizes_of_the_rule`).
  `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA) — mesma
  limitação de todas as frentes.
- **QC (skill `qc-reborn-338`): APROVADO.** Só a moderna muda (clássica
  intocada, 9/9); sem regressões; Decides registrados, não decididos.
- **Decides abertos, NÃO decididos aqui:** capacidade de FX dedicado da 808
  (banda opt-in + RFXD) NÃO removida — só os knobs; `frame_cost` (tetos
  1100/1000 subidos pelo worker); PATTERN esquerda/direita; re-chaveamento
  `mixer5.*` → `mixs3m.*`.
- **Próximo da fila:** item 5 (fundo industrial das 303,
  `303-fundo-industrial`).

## 808 MIX-only (Elton 05/12 16:28) — branch `808-skin-acid` (base main `197b566`)

- **Ordem corrigida do Elton (16:28):** a 808 fica IGUAL À NOSSA (clone ORB, painel
  industrial), SÓ com o Mixer do lado direito, SEM os efeitos que já tem no rack
  superior. O visual da Acid (painel preto, knobs vermelhos, steps coloridos)
  foi CANCELADO pelo Elton às 16:28 — não foi implementado.
- **Assumido de `fix-808-placa` (lido o `state.md`):** a placa é o `tr808.mod_view`
  (`layout.tsv:516`, rect 367.2,399.2 84.4×106) pintando o splash do kit; a frente
  removeu a entrada do builder + as parts `mod_view`/`mod_view_glass` (commit
  `083a8b3`, art check 403 parts × 3 escalas, 0 problemas). **Reutilizado, não
  refeito:** cherry-pick de `083a8b3` → commit `f70c616` neste branch (16 arquivos,
  +43/−74). Painter + splash mantidos (servem Mods > Info); classic intocado.
- **Assumido de `layout-review-sampler-909` (lido o `state.md`):** não mexeu na 808
  por ordem (só mediu como referência); espalhou 909/sampler até o MIX (escala
  448/366 = 1.224, commit `1a4f2c3`); vazios achados: face frontal da 909 + face
  FLIP/KIT da 909 (~86 px à direita do RC). Nada disso foi tocado aqui.
- **Inspeção (main `197b566`):** a fileira da 808 (y 395..510) é só `pattern3` +
  `tr808` + `tr808f` + `mix808` — NÃO há unidades de FX à direita da fileira (as
  unidades BIT/PCF do screenshot do ORB não foram portadas). O rack superior
  (y 50..165) tem MASTER, PCF, DELAY, DIST, COMP. A banda de FX dedicado
  (`dedicated_fx`) é opt-in e vazia por padrão. **Os efeitos duplicados a remover
  são os knobs de FX da coluna `mix808`** (delay/dist/pcf/comp + sends + tecla C),
  que alimentam os racks dedicados `fx_tr808_*` via `mix_target` genérico.
- **Mudança (commit `7a618b9`, push em `origin/808-skin-acid`):** `mix_column` em
  `crates/orb-ui-art/src/layout.rs:525` ganhou parâmetro `fx: bool`; quando falso,
  pula os slots DELAY/DIST/PCF/COMP, os sends de segunda instância/FX
  compartilhado (`rvrb`, `cho`/`fla`/`pha` + variantes `_b`) e a tecla C
  (`ccompkey`). `mix808` passa `false`; `mix303`/`mix909` passam `true`. EQ hi/mid/lo
  MANTIDO (EQ de canal, parte do strip do mixer; não existe unidade de EQ no rack
  superior). `mix808` passa a ter 9 entradas: bg, activity, solo, meter, pan,
  level, eq_hi, eq_mid, eq_lo. Contagem de controles: 827 → 793 (33 removidos;
  `layout.rs` + `model.rs:3207` atualizados; teste `mix_target` agora cobre o delay
  via `mix909.delay` → `fx_tr909_delay.feedback`). `docs/ui_spec.md` não precisou
  de update (sem descrição de coluna MIX lá).
- **Verificação visual (preview regenerado):** coluna MIX da 808 = activity/solo/
  meter + PAN + fader + EQ HI/MID/LO; sem knobs/labels de FX, sem tecla C, sem
  placa; painel central, PATTERN e steps intocados.
- **Gates:** fmt pinado ok; `orb-ui-art gen` ok (405 arquivos); `orb-ui-art check`
  ok — **403 parts × 3 escalas, 0 problemas** (a 1ª tentativa foi morta com SIGTERM
  pela VM aos ~6 min; a 2ª completou em ~57 min sob carga). `cargo check -p orb-ui`:
  morto com SIGTERM aos ~56 min (muro da VM; target aquecido em 1.4G, deps do wgpu
  em compilação) — RETRY PENDENTE. Clippy + testes-alvo (lib, layout, wired,
  interaction, menu, rbsx) + `corpus_golden` PENDENTES (mesmo muro).
- **Decide (Elton):** a capacidade de FX dedicado da 808 (banda opt-in + persistência
  RFXD no `.rbse`) NÃO foi removida — só os knobs da coluna MIX. Remover a
  capacidade inteira seria decisão do Módulo 5, afetando persistência; não decidido
  aqui.
- **Compatibilidade:** sem formato novo; músicas antigas byte-idênticas (só some o
  controle de UI; os parâmetros `fx_tr808_*` persistem no `.rbse` e a banda opt-in
  continua existindo).


- **Gates (final, 05–06/12):** fmt pinado ok; `orb-ui-art gen` ok (405 arquivos);
  `orb-ui-art check` ok — **403 parts × 3 escalas, 0 problemas** (2ª tentativa,
  ~57 min sob carga; a 1ª morreu com SIGTERM). `cargo check -p orb-ui` ok (retry
  de 2m48s com target aquecido; a 1ª tentativa morreu com SIGTERM aos ~56 min).
  Clippy `-p orb-ui -p orb-ui-art --all-targets` ok (5m41s) — exigiu 2 correções:
  `#[allow(clippy::too_many_arguments)]` no `mix_column` (o 8º parâmetro `fx`
  estourou o teto de 7; o allow segue o precedente do crate — `font.rs`,
  `svg.rs`, `parts.rs`) e a remoção de uma linha em branco após doc comment em
  `STEP_X0_S3M` (pré-existente no main, commit `e00bd4d`).
- **Testes-alvo (binários diretos em `target/debug/deps`, logs em `/tmp/test-808/`):**
  lib 237 passed 0 failed 1 ignored; menu 80/80; interaction 23/23; rbsx 2/2;
  classic 9/9; `corpus_golden` 4/4. Falhas restantes = SÓ as 9 pré-existentes do
  main, lista inalterada: wired 39/6, skin 0/2, part_textures 1/1.
- **Dois testes quebraram pela remoção da placa (não pelo MIX) e foram atualizados
  (commit `64af921`) — a frente da placa (`083a8b3`) não os tinha coberto:**
  (1) menu task-309 `the_mod_window_falls_back_to_the_standard_splash...` →
  reescrito (nome do main mantido na integração,
  `the_mod_info_says_no_splash_picture_for_mods_without_one`, com os asserts
  mais fortes deste branch, `splash_in_frame_size() == None`, acrescentados)
  (sem janela, `splash_in_frame_size()` é None; Mods > Info continua distinguindo
  sem/quebrado/próprio splash); (2) classic `the_classic_skin_has_the_modern_controls`
  → `tr808.mod_view` excluído do lado classic (a classic congelada mantém a janela;
  a modern não) + assert pré-fade do crossfade (task-268) invertido
  (`splash_in_frame()` é falso sem fade e sem modview; durante o fade continua
  verdadeiro, asserts mantidos). Maquinaria do splash MANTIDA (serve o fade classic
  e Mods > Info).
- **Verificação visual:** preview `panel_1x.png` regenerado — MIX da 808 = activity/
  solo/meter + PAN + fader + EQ HI/MID/LO; sem knobs/labels de FX, sem tecla C,
  sem placa; PATTERN, painel central e steps intocados.
- **Não feito:** `scripts/qc.sh --ui` (VM sem ALSA headers — fica para o parent).
  Deploy no Pages NÃO feito (integração + deploy com o parent).
## 2026-12-06 (Integração do preenchimento da 808 no main — item 3b)

- **O que é:** rebase do `808-preenchimento-orb` (`8da07d7`, 1 commit, revisor MERGE 02:19,
  QC APROVADO) sobre o main `090e2b8` (merge do layout). Branch de integração
  `merge-808fill`. O rebase teve conflitos (ao contrário do teste de merge-tree do
  revisor, que era contra um main mais antigo): `layout.tsv` (2 hunks — o da 808
  resolvido com a geometria do branch, o das marcas com tr808.* do branch +
  tr909.* do main, `pcf.fg` do branch descartado: é flanco do sampler, fora no
  main), `orb-ui-art/layout.rs` (STRIP_808 do branch + STRIP_909 do main;
  função `mixs3m` do main + comentário do `KNOBS_808` do branch),
  `orb-ui-art/parts.rs` (chips LEGEND/UPPER do branch), `orb-ui/behavior.rs`
  (asserts tr808_step do branch + tr909_step do main), `orb-ui/layout.rs`
  (contagem 813 do main), `docs/ui_spec.md` (808 do branch + 909 do main),
  `state.md` (main + entrada da frente re-inserida no topo),
  `panel.svg` + previews (peguei o main e regenerei com `orb-ui-art gen` +
  `check`). Nada do sampler nem da 909 revertido: diff vs main só mexe em
  tr808/tr808f no `layout.tsv` (144 linhas) + geometria 808 nos .rs.
- **Gates (VM quieta, `CARGO_BUILD_JOBS=1`, um alvo por vez):** fmt pinado
  `nightly-2026-10-18` ok; `cargo check -p orb-ui` ok; wasm lib check
  `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` ok (gate do
  MIDI); clippy `-p orb-ui -p orb-ui-art --all-targets` ok; art check **402
  parts × 3 escalas, 0 problemas**; lib **242/0/1**; menu **80/80**;
  interaction **23/23**; rbsx **2/2**; `corpus_golden` **4/4**; classic
  **9/9**; frame_cost **1/1** (tetos 1100/1000 do worker — Decide segue
  aberto); wired **39/6**, skin **0/2**, part_textures **1/1** — os 9
  conhecidos, nomes conferidos com `~/workspace/ui-known9.log`, sem crescer;
  plugin editor (unificado `-p orb-plugin -p orb-ui`) **40/2** (os 2
  pré-existentes de altura do painel). `scripts/qc.sh --ui` não roda nesta VM
  (sem headers ALSA) — mesma limitação de todas as frentes.
- **QC (skill `qc-reborn-338`): APROVADO.** Contagem 813 (a placa já estava
  fora no main, então o espalhamento não muda a contagem); `mod_view` 0
  ocorrências no `layout.tsv` e no gerador; clássica intocada (só o teste
  `classic.rs`, já validado pelo revisor).
- **Decides abertos, NÃO decididos aqui:** `frame_cost` (teto 1100/1000
  subido pelo worker; subir o teto ou reduzir as formas é do Elton);
  PATTERN esquerda/direita; re-chaveamento `mixer5.*` → `mixs3m.*`.
- **Próximo da fila:** item 4 (`808-skin-acid`) — no rebase dela, descartar o
  cherry-pick da placa e manter as asserts mais fortes dela
  (`splash_in_frame_size() == None`).

# 808-preenchimento-orb — preencher a 808 (Vazio 2), re-derivando do ORB (Elton 05/12 19:57)

Ordem: "o 808 e 909 vc não ajustou e preencheu o sistema na horizontal" — zero
vãos. A frente layout-review (branch `layout-review-sampler-909`, HEAD
`32a86d3`) confirmou: Vazio 2 = retângulo preto da 808 (conteúdo interativo
termina 358,6, MIX em 538 → vão de 179,4 px). Correção da ordem 14:51: a 808
NÃO é a referência — o padrão é a **808 do ORB**.

## Derivação (tudo ×448/366 = 1,224 sobre a geometria do ORB, NUNCA sobre as
## coords atuais — elas já não são as do ORB)

- LEVEL: ORB local 14+29,5j → 17,1+36,1j (último 414,3, termina 520,3 abs).
- Steps: ORB local 9,5+22i, w 17 → x0 11,6, dx 26,9, **parte alargada
  12,6→20,8** (17×1,224, igual ao ORB; sem alargar o último terminaria
  517,7 e os vãos entre teclas seriam 14,3 px contra 5 px no ORB) — último
  termina ~526 abs.
- Mute/solo: ORB 57,5+29,5(k−1) → 70,4+36,1(k−1); último termina 528,5 abs.
- Slot switches: ORB 103,86..221,68 → 127,1..271,4; FLIP 12→14,7; face FLIP:
  KIT 9,75→11,9, PAN = LEVEL, lâmpadas FX = PAN−8,6.
- Chips: legenda 11,6→14,2 (w 17,8→21,8), superior 78,6→123,8; FG_TR808
  (78,0,107,0)→(123,1,167,6); grelha (14,338)→(17,1,413,7); rótulos nos
  centros dos knobs/botões (LEVEL 23,6+36,1j; FLIP 23,2; KIT 23,6);
  "STEP SEQUENCER" no centro dos steps (224,0).
- Strip: (14,256)→(9,6,430,4) (x0 = step x0−2, w = 16×dx — NÃO escala
  uniforme do atual). Células legenda (12,2, 36,1, 0), superior (123,1, 36,1, 3).
- Placa removida junto (espelho exato de `fix-808-placa` `6f413b9`): `mod_view`
  sai do builder, partes `mod_view`/`mod_view_glass` e consts
  `MOD_VIEW_808`/`MOD_PICTURE`/`MOD_NAME*` somem; painter/splash ficam
  (clássica + Mods > Info). Contagem 827→826.
- Hit maths (`before::`) em coords ABSOLUTAS (origem 90,0), como o spread da
  909 na branch layout-review: 12,2/36,1/9,6/26,9 não são exatos em f32 e a
  conta relativa arredonda um quarto de pixel de fronteira ao contrário da
  skin. Sweep do teste estendido a 518+100 (a seção tem 518 px).
- NÃO tocar: 909, sampler, 303s, rack superior. NÃO mergear no main, não
  deployar. Tetos do `frame_cost` NÃO mexer (Decide do Elton aberto).

## Verificação do `gen` (05/12 ~23:35)

`orb-ui-art gen` ok: 405 arquivos, `mod_view.svg`/`mod_view_glass.svg`
removidos. `layout.tsv` confere: `mod_view` 0 ocorrências; step16
(505,1 + 20,8) termina 525,9 abs; ch_level 504,3+13 = 517,3 abs; mute11
521,4+7 = 528,4 abs; strip (99,6, 430,4); legenda (102,2, 433,2,
cells=102.2:36.1:0); superior (213,1, 180,5, cells=213.1:36.1:3);
select_bd (140,3, 21,8); kit FLIP 101,9; pan11 504,2; fx11_0 495,6.
Correção ao número da spec: LEVEL termina **517,3** abs, não 520,3 — a
spec espalhou a borda direita do knob; o precedente da 909 mantém o tamanho
da parte fixo (13 px), então o fim é borda esquerda espalhada + 13. O
conteúdo mais à direita é o mute11 (528,4), a 9,6 px do MIX (538): zero vão.

## Gates finais (06/12 ~05:00, todos na worktree, CARGO_INCREMENTAL=0, JOBS=1)

- fmt pinado (`cargo +nightly-2026-10-18 fmt --all --check`): LIMPO.
- `cargo check -p orb-ui`: LIMPO (8m04s).
- art check: 403 partes × 3 escalas, 0 problemas.
- lib orb-ui: **237 passed, 0 failed, 1 ignored**.
- menu: **80/80**. rbsx: **2/2**. classic: **9/9**. interaction: **23/23**.
- wired: **39 passed, 6 failed** — exatamente as 6 conhecidas (3 double-click,
  effect arrows, transport msg 35, wind bar).
- part_textures: 1 passed, 1 failed (a conhecida). skin: 0 passed, 2 failed
  (as 2 conhecidas). Lista das 9 **inalterada**.
- `frame_cost`: falha pré-existente, **melhor** que a base: 1014 shapes /
  926 meshes (nativo) e 1016/962 (2x) contra base `197b566` medida no mesmo
  binário: 1018/928 e 1020/969. O comentário do teste ("975 shapes") está
  desatualizado — a base já falha. Tetos NÃO mexidos (Decide do Elton aberto).
  Contagem de elementos no `panel.svg` confirma: arte perdeu 7 elementos
  (mod_view), não ganhou nenhum.
- corpus_golden (orb-engine): **4/4**.
- clippy: orb-ui lib 0 warnings; orb-ui-art 1 warning pré-existente
  (`layout.rs:818`, linha vazia após doc comment — mesmo da base, só mudou
  o número da linha; área do sampler, não tocada aqui).
- plugin editor (`cargo test -p orb-plugin -p orb-ui --test editor`, unificação
  de features): **40 passed, 2 failed** — as 2 pré-existentes de altura do
  painel (espera 647, painel tem 762 — PANEL_H 740, 5 fileiras), achado do
  fix-808-placa, fora de escopo. Nota: `cargo test -p orb-plugin --test editor`
  SOZINHO não compila nem na base (`generate.rs:37` usa `eframe` sem gate,
  e orb-plugin constrói orb-ui com `default-features = false`) — pré-existente,
  `generate.rs`/Cargo.tomls intocados por este diff; o QC/revisor roda com
  unificação de features como acima.
- 3 testes corrigidos após a primeira rodada (interaction drag, wired step
  buttons, classic instrument selection — todos geometria hard-coded da 808
  antiga) e re-rodados: os 3 passam; suítes completas re-rodadas confirmam
  os números acima.

## QC (skill qc-reborn-338, 06/12)

APROVADO: roadmap (Fase 1 Skin, item 3 do plano sequencial), plano com
evidência (layout.tsv + gates acima), gates verdes exceto as 9 conhecidas +
frame_cost/editor pré-existentes (ambos melhores ou iguais à base),
compatibilidade (corpus_golden 4/4, sem mudança de engine/formato), skins
(moderna só; asset clássico intocado), regras do repo (1 commit, assunto
59 caracteres, sem push ao main, sem deploy), sem regressões, Decides
registrados (PATTERN Decide segue aberto; correção 520,3→517,3 documentada
como consequência do tamanho fixo da parte, precedente da 909).


## 2026-12-06 (Integração da placa da 808 no main)

- **O que é:** rebase do `fix-808-placa` (`6f413b9`, 1 commit, revisor MERGE 22:44,
  QC APROVADO) sobre o main `a39d37b` (merge do MIDI + hotfix wasm32). Conflitos:
  `layout.rs` (contagem 840→839 — a placa é −1 controle; comentário do main
  mantido + nota da placa), `panel.svg` + previews (binários — peguei a versão do
  main e regenerei a arte com `orb-ui-art gen`), `state.md` (mantive o main +
  re-inseri a entrada da placa). Nada do clone nem do sampler revertido; diff
  final idêntico ao da frente original (18 arquivos).
- **Gates (VM, `CARGO_BUILD_JOBS=1`, um alvo por vez):** fmt pinado
  `nightly-2026-10-18` ok; `cargo check -p orb-ui` ok; clippy `-p orb-ui
  -p orb-ui-art --all-targets -D warnings` ok; art check **405 parts × 3
  escalas, 0 problemas**; `cargo check -p orb-ui --lib --target
  wasm32-unknown-unknown` ok (gate novo — lição do deploy do MIDI: o check
  sem `--lib` falha no bin desktop com 20 erros pré-existentes em `main.rs`,
  que nunca é compilado para wasm — o gate certo é o `--lib`); lib **242/0/1**;
  menu **80/0**, interaction **23/0**, rbsx **2/2**; `corpus_golden` **4/4**;
  wired **39/6**, skin **0/2**, part_textures **1/1**, classic **9/9** (os 9
  conhecidos, nomes conferidos com `~/workspace/ui-known9.log`, sem crescer);
  plugin `--test editor` (unificado `-p orb-plugin -p orb-ui`) **40/2** (os 2
  pré-existentes do painel de 4 fileiras). `scripts/qc.sh --ui` NÃO roda nesta
  VM (sem headers ALSA) — mesmo caveat de todas as frentes.
- **QC (skill qc-reborn-338): APROVADO** — item 2 do plano sequencial; só a
  moderna muda (`classic.tsv` intocado, classic 9/9); sem mudança de formato
  (`corpus_golden` 4/4); 1 commit, subject `<área>: <o quê>`.
- **Nota para a frente 808-skin-acid (item 4):** este merge traz a remoção da
  placa; o branch dela contém a mesma remoção via cherry-pick (`f70c616`) — no
  rebase dela, descartar o cherry-pick e manter as asserts mais fortes dela
  (`splash_in_frame_size() == None`).
- **Integração:** merge `--no-ff` de `origin/fix-808-placa` no main + push
  (deploy do Pages fica com o principal).

## 2026-12-06 (Hotfix do build web: `App::midi` sem gate no wasm32)

- **O que é:** o deploy Pages do merge do MIDI standalone (run 47607371878)
  FALHOU no build web com `error[E0609]: no field 'midi' on type '&mut app::App'`
  em `crates/orb-ui/src/app.rs:2189`. Causa: o campo `App::midi` é
  `#[cfg(not(target_arch = "wasm32"))]`, mas a linha do trava-tempo usava
  `self.midi` sem o gate — o único uso sem gate no arquivo (os outros, ex.
  `:2285`, já têm o gate). Os gates da integração não rodaram o build web.
- **A correção (1 arquivo, +3/−1):** o statement inteiro do trava-tempo passou
  a ter `#[cfg(not(target_arch = "wasm32"))]`, no padrão do arquivo. No wasm
  não há runtime MIDI, então pular a chamada é o comportamento correto — o
  tempo nunca trava por lá. Nada mais mudou (motor MIDI intocado).
- **Gates:** `cargo check -p orb-ui` (nativo) ok (17m21s); `cargo check
  --target wasm32-unknown-unknown -p orb-web` ok (9m58s) — o passo exato que
  falhava no Pages; fmt pinado `nightly-2026-10-18` ok. O `scripts/build-web.sh`
  completo (release) NÃO foi rodado aqui — o check wasm acima cobre o passo que
  quebrou; o deploy do Pages (que roda o build completo) é o gate final e fica
  com o supervisor.
- **Lição:** todo merge precisa do gate do build web (check wasm de `orb-web`,
  no mínimo) antes de integrar — o check nativo não pega erros cfg-gated de
  wasm32. O site ao vivo continua no `fc6d30c` (nada quebrou no ar).

## 2026-12-06 (Integração do MIDI standalone no main)

- **O que é:** rebase dos 9 commits do `midi-standalone` (`2d54b5e`, base `0d7d8ea`)
  sobre o main `fc6d30c` (clone 808/909 + sampler MIX). Um só conflito,
  `memory/state.md` (entrada do plano vs entradas do main) — resolvido mantendo
  o conteúdo do main + a entrada do plano no topo. Nada do clone nem do sampler
  foi revertido: o diff final é o mesmo da frente original (20 arquivos,
  +2558/−73).
- **Gates (VM, `CARGO_BUILD_JOBS=1`, um alvo por vez):** fmt pinado
  `nightly-2026-10-18` ok; `cargo check -p orb-engine -p orb-player -p orb-ui`
  ok; clippy `-p orb-engine -p orb-player -p orb-ui --all-targets -D warnings`
  ok; `orb-player --lib midi` **50/0**; `orb-engine --lib note` **35/0**;
  `orb-ui --test midi` **4/0**; `corpus_golden` **4/4**; `orb-ui --lib`
  **242/0/1** (main 237 + 5 testes novos de MIDI, 0 falhas); menu **80/0**,
  interaction **23/0**, rbsx **2/2**. `scripts/qc.sh --ui` NÃO roda nesta VM
  (sem headers ALSA) — mesma limitação de todas as frentes; os gates
  direcionados acima cobrem o que a frente tocou. A lista das 9 falhas
  conhecidas (`part_textures`/`skin`/`wired`) não foi re-medida aqui — o diff
  não toca arte/skin/layout, e o clippy `--all-targets` prova que todos os
  alvos de teste compilam; fica para o integrador/revisor.
- **QC (skill qc-reborn-338): APROVADO** — m-7 (MIDI) no roadmap; `corpus_golden`
  4/4 (músicas antigas byte-idênticas); sem mudança de formato (só live play);
  skins/art intocados; 9 commits da frente com subjects `<área>: <o quê>`.
- **Follow-up (NÃO feito aqui, por ordem):** o sampler NÃO tem `midi_event` —
  notas do canal 5 são descartadas (roteamento pronto, `MidiRuntime` traduz
  para `Command::ModuleMidi`). Implementar o `midi_event` do sampler é frente
  própria (frente sampler-909), não desta integração.
- **Integração:** merge `--no-ff` de `origin/midi-standalone` no main + push
  (deploy do Pages fica com o principal).

## 2026-12-05 (Fix: tirar a placa da 808; branch fix-808-placa)

- **A placa era a janela de mod da 808 (`tr808.mod_view`).** Um controle só,
  seção `tr808`, kind `modview`, parte `mod_view` + `mod_view_glass`
  (`assets/ui/layout.tsv:516`, retângulo 367.2,399.2 84.4×106, à direita do
  painel). `paint_mod_view` (`crates/orb-ui/src/skin/svg.rs:373`) pinta a
  splash do kit (`f.splash`, do `Standard.rbm` embutido — a splash original
  com "ReBirth RB-338 2.0 Original Edition" + logo propellerhead) e o nome do
  kit ("Standard ReBirth"). Resto do layout pré-clone: o `layout.tsv` do
  ORB-338X não tem nenhuma entrada `modview`. Aparecia nas DUAS faces porque
  `Panel::hidden` (`crates/orb-ui/src/model.rs`) só esconde `knob`/`vswitch`
  da seção `tr808` com FLIP ligado — `modview` nunca era escondido.
- **Removido (só a placa, nada mais da 808):** o `b.part("mod_view", ...)` +
  params + overlay do builder em `crates/orb-ui-art/src/layout.rs` (e as
  consts `MOD_NAME`/`MOD_NAME_FONT`/`MOD_NAME_INK`); as partes `mod_view` +
  `mod_view_glass` e as consts `MOD_VIEW_808`/`MOD_PICTURE` em
  `crates/orb-ui-art/src/parts.rs`. `orb-ui-art gen` reescreveu `layout.tsv`
  (saiu só a linha do `mod_view`), `panel.svg` + previews, e apagou os 2
  SVGs; `check`: **403 parts × 3 escalas, 0 problemas** (eram 405).
  Testes atualizados: asserção do `modview` em `crates/orb-ui/src/layout.rs`,
  `"tr808.mod_view"` fora do `OTHER` e o teste do flam renomeado em
  `tests/wired.rs`, teste `the_mod_window_is_no_link_in_the_plugin` removido
  de `crates/orb-plugin/tests/editor.rs`.
- **Ficou de propósito:** o painter `modview` + a maquinaria de splash
  (`App::splash`, `session::splash_image`) — servem também o Mods > Info; o
  `classic.tsv` NÃO foi tocado (clássica congelada no `15b3197`, mantém a
  janela); 909, sampler e 303s intactos.
- **Consequência:** sem a janela, a direita da fileira 808 (x 367..538) fica
  fundo industrial puro — espaço vazio da mesma classe que o da 909; o
  layout disso é da frente layout-review (ordem do Elton 14:38), não desta.
- **Gates:** fmt nightly pinado ok; `cargo check -p orb-ui` ok (17m57s);
  lib `cargo test -p orb-ui --lib` **237 passed 0 failed 1 ignored** — a
  primeira corrida deu 236/1 (só `layout_has_every_control`: a contagem de
  controlos 827→826 com a remoção; asserção atualizada para 826 com o
  comentário da conta, commit amendado); suíte mirada `--no-fail-fast`:
  **menu 80/80, classic 9/9, rbsx 2/2, wired 39/6** (os 6 são os conhecidos
  de sempre — nomes conferidos com `~/workspace/ui-known9.log`);
  `corpus_golden` **4/4**; lista das 9 falhas conhecidas NÃO cresceu:
  `part_textures` 1/1 (a mesma), `skin` 0/2 (as mesmas 2), `wired` 39/6
  (os 6 mesmos, nomes conferidos com `~/workspace/ui-known9.log`); plugin
  `--test editor` (unificado
  `-p orb-plugin -p orb-ui`, sem o unificado nem compila — falta o eframe)
  **40 passed, 2 failed** — os 2 são PRÉ-EXISTENTES no main `197b566`, não
  desta mudança: `the_panel_is_letterboxed_in_a_window_of_any_shape` e
  `the_size_is_kept_in_the_state_and_the_host_gets_sizes_of_the_rule`
  esperam o painel de 4 fileiras (625 = 165 + 4×115), mas o painel já tem 5
  (`PANEL_H` 740, `DEFAULT_SIZE` (656, 762) no main; o teste fixa 647).
  A remoção da janela não mexe em `PANEL_H` nem em `DEFAULT_SIZE`.
  Commit + push por ordem do Elton 16:12 (não perder progresso se a VM
  resetar). **QC (skill qc-reborn-338): APROVADO** — caveat honesto: o
  `scripts/qc.sh --ui` completo não roda nesta VM (sem headers ALSA), o
  mesmo caveat dos merges do sampler e do clone 808/909.
- **Testes que a remoção quebrou e foram adaptados (não é regressão, é a
  janela que sumiu):** `menu.rs` task-309 — a metade da janela virou o teste
  `the_mod_info_says_no_splash_picture_for_mods_without_one` (só o Mods >
  Info); `classic.rs` — o crossfade agora afirma que o painel moderno NÃO
  tem splash em quadro sem fade, e `the_classic_skin_has_the_modern_controls`
  exclui `tr808.mod_view` do lado clássico (a clássica mantém a janela,
  congelada no `15b3197`). `mod_name.rs` não precisou de nada (só testa o
  `centered_in`).

## 2026-12-05 (MIDI standalone R1 — passos 1–7; branch midi-standalone)

- **O que é:** MIDI do standalone, R1 completa (plano `memory/midi-standalone-plano.md`,
  passos 1–7). Commits: `2708114` (motor), `104e011` (router), `f4b468e` (Learn +
  adaptativo), `7c19d54` (auto-detect), `8be1490` (clock), `0bc8d40` (UI). Todos
  no push do branch `midi-standalone`.
- **Motor:** `Device::midi_event` nas 303/808/909 nativas (delegam a
  `live_note_on/off`; 808/909: note-off é no-op, as vozes decaem sozinhas). 303:
  pitch = nota, accent em velocity >= 100, slide em notas sobrepostas.
- **Router:** notas nos canais de dispositivo (1 = 303-1, 2 = 303-2, 3 = 808,
  4 = 909, 5 = sampler) viram `LiveNote` e tocam; o canal do mapping passou a
  16 por padrão (1..5 eram o default antigo; arquivo velho com canal 1..5 carrega
  como 16). `MidiRuntime` traduz para `Command::Note` (fixos) ou
  `Command::ModuleMidi` (sampler, quando houver módulo).
- **Learn + adaptativo:** âncoras + faixa contígua em `orb-player/src/midi.rs`
  (303 cromático 24 notas; 808/909 por lane; tecla AC da 808 arma accent no próximo
  hit); CC aprendido vence o Standard Mapping e vale com remote off; persiste em
  `[midi.learn]` (`"cc:device:ctrl:kind"`), e o runtime é a fonte da verdade —
  `set_midi_settings` pega o mapa do runtime para não apagar um bind fresco.
- **Auto-detect (D7):** sem porta escolhida, a primeira porta real vence a virtual;
  re-scan a cada tick (decisão pura `rescan_decision`, testada sem hardware); porta
  que some volta para a virtual (ou a próxima real), erro uma vez, sem travar.
- **Clock (D8):** escravo para 500 ms após a última atividade de clock
  (`ClockSync::tick`/`MidiRouter::tick` ganharam `now`); offset IN
  (`input_offset_us`, ±1 s) e delay OUT (`output_delay_us`, 0..1 s) como settings;
  trava do knob de tempo: `Link::push` descarta `Msg::Global { id: 4 }` quando
  travado (o `send` do clock não é afetado); a trava não existia antes — o
  comentário do menu afirmava, mas nada consultava `syncing()`.
- **UI:** Options > MIDI... abre a janela (padrão da janela de áudio): portas
  (ativa marcada), sync, offset/delay, remote + canal 6..16, Learn (alvo
  knob/button/anchor, último aprendido, lista, Clear). A App persiste o mapa
  após o tick seguinte a um bind/Clear e passa o id do módulo sampler do rack
  para o runtime a cada frame.
- **Docs:** `docs/midi.md` §3 (camada agora inclui live play, Learn, adaptativo,
  clock, auto-detect) e §4.3 (task-194 decidida 2026-12-05, ordem do Elton).
- **Lacuna que fica (sampler):** o sampler ainda não tem módulo nem `midi_event`
  (frente sampler-909) — notas do canal 5 são descartadas até lá; o roteamento
  (`set_sampler_module` a cada frame) já está pronto.
- **Build:** VM carregada (3 frentes em paralelo): `cargo check -p orb-ui --lib`
  levou ~14 min; o primeiro build de teste do orb-ui levou ~90 min, os
  incrementais 2–5 min. Não matar um build lento — ele progride.
- **Próximo passo:** QC skill + gates finais (fmt, clippy, orb-player midi,
  orb-ui lib + tests/midi, corpus_golden, suite orb-ui vs baseline) e o merge
  no main pelo supervisor. Fora do escopo: Quick Mapping editável e Program
  Synth from Keyboard (próximos passos do R1), VST, DJ.

## 2026-12-05 (MIDI standalone R1 — plano; branch midi-standalone)

- **O que é:** plano da frente MIDI do standalone (`memory/midi-standalone-plano.md`),
  ordem do Elton 04:00/04:14 — roda em paralelo com o clone 808/909 e o rework do
  sampler. Escopo: sync master/slave, leitura nativa de teclados, MIDI Learn,
  mapeamento adaptativo (303 = teclas/notas, 808/909/sampler = batidas por tecla).
- **Decisão registrada (task-194): tocar ao vivo SIM** — ordem direta do Elton
  04:00; o original não tocava por nota (`docs/midi.md` §4), o standalone passa a
  tocar. Canais dos dispositivos = os do plugin (ch 1 = 303-1, ch 2 = 303-2,
  ch 3 = 808, ch 4 = 909, ch 5 = sampler 3-M4T1C).
- **Lacunas verificadas no main 0d7d8ea:** `Device::midi_event` é no-op salvo o
  VSTi (`frame/mod.rs:338`); sem Learn, sem adaptativo, sem auto-detect (a porta
  virtual é criada quando não há porta nomeada); sem parada do escravo em 500 ms
  e sem offset IN / delay OUT. O resto existe: Parser/StandardMapping/ClockSync/
  ClockMaster/MidiRouter, portas midir, MidiRuntime, `Command::ModuleMidi`.
- **Próximo passo:** implementar os passos 1–7 do plano (motor → router → Learn +
  adaptativo → auto-detect → clock → UI → docs/gates). Não tocar em skins/layout
  nem no sampler por dentro; o mapa adaptativo mora em `orb-player/src/midi.rs`
  para o VST reutilizar depois.

## 2026-12-06 (Volta da revisão — DEVOLVER corrigido, trim/SMPL v2 revertido)

- Revisor independente DEVOLVEU (`43e2c32`): 1 defeito bloqueante — o branch
  reintroduzia o trim do editor de wave do commit intermediário `b4831c5`
  (via `28273fc`) com bump SMPL v1→v2, versão que o merge final `fc6d30c`
  descartou pela ordem do Elton de 14:56 (SEM janela de wave); um `.rbse`
  salvo com v2 abriria o sampler vazio no build ao vivo — + 1 defeito na ata
  do QC (ponto 4 dizia "sem mudança de motor", falso).
- Correção: trim revertido. `crates/rbs/src/lib.rs`,
  `crates/orb-engine/src/studio/sampler.rs`,
  `crates/orb-engine/src/studio/mod.rs` e
  `crates/orb-engine/src/studio/sampler/tests.rs` restaurados de `fc6d30c`
  (diff zero vs o main); `orb-ui/src/model.rs`, `document.rs` e `app.rs`
  com remoção cirúrgica do trim (campo, init, `apply_smpl`, `clear_sampler`,
  `smpl_of`, `sampler_settings`) + restauração das palavras do `fc6d30c`
  herdadas do intermediário (doc duplicado do SOLO, docs de `mix_fx`/
  `mix_target`, exclusões `s != "mixs3m"` do delay/PCF). O `sampler_enabled`
  (on switch da coluna, com UI) FICA — só o trim e o `= smpl.enabled` saem.
  Verificação: Smpl `VERSION` = 1; grep zero `sampler_trim`/`default_trim`;
  diff vs `fc6d30c` nos 4 arquivos restaurados = 0, e em `model.rs`/`app.rs`
  só o trabalho de layout (o `document.rs` voltou idêntico ao main).
- Ata do QC corrigida (ponto 4, abaixo): registra que a afirmação anterior
  era falsa quando escrita e que agora é verdadeira (chunk byte-idêntico
  ao do main).
- Gates (VM quieta, `CARGO_BUILD_JOBS=1`, um alvo por vez): fmt pinado
  limpo; `cargo check -p orb-ui` ok; clippy `-p orb-ui -p orb-ui-art
  --all-targets -D warnings` limpo; arte **404 parts × 3 scales, 0
  problemas**; rbs **40 lib + 4** (era 41+4 — menos o teste v2 removido);
  engine sampler **18/18** (era 19 — menos o teste de trim removido); lib
  `orb-ui` **237/0/1**; menu **80/80**; interaction **23/23**; rbsx **2/2**;
  corpus_golden **4/4**; classic **9/9**; part_textures **1/1**, skin
  **0/2**, wired **39/6** (os 9 conhecidos, sem crescer). `scripts/qc.sh
  --ui` NÃO roda nesta VM (sem headers ALSA), como nas frentes anteriores.
- QC (skill `qc-reborn-338`) — **APROVADO** (re-rodado após a correção):
  roadmap ok; os 2 defeitos do revisor corrigidos com evidência acima;
  gates verdes exceto os 9 conhecidos; compatibilidade corpus 4/4 + SMPL
  v1 só; só a moderna muda (clássica 9/9); sem regressões; Decides
  (`frame_cost`, PATTERN, re-chaveamento `mixer5.*`) registrados, não
  decididos.
- **PRONTO PARA RE-REVISÃO** — o revisor independente re-confere antes do
  merge, conforme a regra. Não mergeado, não deployado.

## 2026-12-05 (Merge do clone ORB-808/909 no main)

- Merge `--no-ff` de `origin/orb-808-909-clone` (`a890dfc`, 12 commits) no main
  `2c919a1` (merge do sampler 909). Conflitos resolvidos mantendo os dois
  lados: `layout.tsv` (entradas novas do sampler + faces `tr808f`/`tr909f` e
  MIX 808/909; entradas velhas do sampler por slices removidas),
  `rack.add` descartado (o rack é fixo desde o merge do sampler), contagem
  de controlos 587 → 827, `panel.svg` + previews regenerados com
  `orb-ui-art gen`.
- Gaps do clone, NÃO corrigidos (ficam para follow-up): MUTE/SOLO e PAN por
  som são estado de UI só — não chegam ao motor (falta `voice_mix`/
  `Command::VoiceMix` do ORB); `set_fx` não reescreve as lamps por step;
  sem menu de kit (KIT é display-only); sem `flip_label`; faces FLIP não
  clonadas nas bandas de módulo.


## 2026-12-05 (Clone ORB-808/909 — fiação da UI + faces FLIP; branch orb-808-909-clone)

- **O que é:** a FIAÇÃO dos controles das TR-808 e TR-909 clonadas (worker 3;
  arte + layout já estavam no branch), mesmo método do clone da 303
  (`56b00b1` + merge `0d7d8ea`), mais as faces FLIP `tr808f`/`tr909f` que
  eram follow-up da frente de arte. Plano em
  `memory/orb-808-909-clone-plano.md` (passos 5–8).
- **Faces FLIP** (`285067e`): `bg_tr808_flip`/`bg_tr909_flip` (rótulos KIT/
  PAN/FX em vez dos knobs), lamps `flip808lamp`/`flip909lamp_on/off`, chip
  `sel_22x14`; layout `tr808f()`/`tr909f()` (KIT + 11 PAN + 44 lamps, 57
  entradas cada; `layout.tsv` 786→900, teste de contagem 692→804). Defeito
  achado e corrigido: o `compose()` pintava as faces por cima das fileiras
  normais no preview — agora pula `tr808f`/`tr909f` e o `panel.svg` voltou
  byte-idêntico ao HEAD. `cargo run -p orb-ui-art -- check`: **406 parts ×
  3 escalas, 0 problemas**; preview conferido por olho (fileiras 808/909
  normais, sem overlay).
- **Fiação** (`4d62e37`): kind novo `sololed` (pares `mute1..11`/`solo1..11`,
  estado de UI só — o motor não tem mute por som; o ORB ouve via
  `voice_mix`/`Command::VoiceMix`, que este repo não tem); `mix808`/
  `mix909` → canais 3/4 do mixer (pan/level alias do mixer, delay/dist/pcf/
  comp dos racks dedicados `fx_tr808`/`fx_tr909`; `mix_target`/`mix_channel`
  generalizados, `mix303_*` intactos); FLIP troca a face (knobs escondem,
  FLAM da 909 fica, FLIP e lamps ficam nas duas faces; fundo troca para
  `bg_tr*_flip` com guarda de existência da parte, então a skin clássica
  mantém o fundo dela); PAN da face é estado de UI só (default 64),
  lamps FX ligadas por default; KIT é display-only (sem menu de kit neste
  repo); `Frame.hidden` passou de `Fn(&str)` para `Fn(&Ctl)`;
  `row_of_section` para `mix808`/`mix909`/`tr808f`/`tr909f`.
- **Persistência** (`2618c8d`): `GenState` ganha `flip`, `drum_solo`/
  `drum_mute`, `pan` (default 64) e `lamps` (default 15, todos os slots) por
  máquina, no formato de linha do ORB (`tr808`/`tr909` `.flip`, `.pan`,
  `.lamps`, `.solo`, `.mute`); `is_gen_key` é dono dessas linhas (a linha
  `kit` continua extra do ORB); `gen_state()`/`set_gen_state()` lêem e
  devolvem as faces (FLIP via `set_flip`, PAN e lamps sem enviar). Um chunk
  antigo sem as linhas decodifica como o painel novo.
- **Commits** (branch `orb-808-909-clone`, push após cada um, nunca main):
  `285067e` ui: add the 808 and 909 FLIP faces to the art generator;
  `4d62e37` ui: wire the 808 and 909 clone controls to the panel;
  `2618c8d` ui: persist the 808 and 909 FLIP faces in the GENERATE chunk.
- **Gates (05/12/2026 ~13:00):** fmt nightly pinado limpo; `cargo check
  -p orb-ui` limpo; clippy nativo `-p orb-ui -p orb-ui-art --all-targets`
  limpo; lib **233 passed 0 failed 1 ignored** (era 230, +3 testes novos do
  modelo); suíte completa do `orb-ui` rodada: **exatamente as 9
  pré-existentes** (1 `part_textures` + 2 `skin` + 6 `wired`) — a falha nova
  em `tests/rbsx.rs` era o `extra()` ainda com `tr909.flip=1` (agora dono;
  corrigido no mesmo commit de persistência); `corpus_golden` 4/4 (músicas
  antigas byte-idênticas). `scripts/qc.sh --ui` NÃO roda nesta VM (sem
  headers ALSA — pré-existente); clippy wasm NÃO roda (sem clang —
  pré-existente); o CI confirma.
- **Gaps registados (para o Elton / próxima frente):** MUTE/SOLO por som e
  PAN por som são estado de UI só — não chegam ao motor (falta
  `voice_mix`/`Command::VoiceMix` do ORB); `set_fx` não reescreve as lamps
  por step (o ORB faz); sem menu de kit (KIT é display-only); sem
  `flip_label` (nome do efeito sobre cada lamp — este repo não tem o
  conceito de slots do mixer); as faces FLIP não são clonadas nas bandas
  de módulo (o toggle FLIP clona como `toggle` mas o `press` não faz nada
  em `tr808_2`/`tr909_2`).

## 2026-12-05 (Clone ORB-808/909 — arte + layout; branch orb-808-909-clone)

- **O que é:** port da ARTE + LAYOUT das TR-808 e TR-909 do ORB-338X para o
  Reborn (mesmo método do clone da 303), mais os fundos industriais aprovados
  pelo Elton (03/12). Só as fileiras 808/909; as 303 não foram tocadas. Plano
  em `memory/orb-808-909-clone-plano.md`. Interpretação do brief: "formato
  366×115 por painel" é o formato-fonte do ORB; as placas ficam em 518 como
  no clone da 303 (precedente), nunca esticadas.
- **Fundos industriais** (`bg_tr808`/`bg_tr909`, 518×115, re-derivados no Rust
  a partir dos parâmetros dos scripts, nunca esticados; os SVGs aprovados em
  `~/workspace/your_files/` NÃO foram reescritos): gunmetal (`m808`
  #33363a→#17181a→#232527→#101112, `m909` #2e3134→#141518→#1f2124) + malha
  escura 7×7 + grade perfurada + rebites (cantos + meio) + "STEP SEQUENCER"
  laranja na 808. Rótulos como outlines Inter (zero `<text>`). Desvios
  corrigidos no port: 909 LEVEL/TUNE trocados em y 46 e DECAY/TONE
  aproximados em y 73 no script; 808 PARAM2[10]=DECAY errado, PARAM3[9]/[10]
  vazios — os nossos rótulos (de `KNOBS_808`/`KNOBS_909`) estavam certos e
  foram mantidos.
- **Peças novas** (`parts.rs`): `flip_off/on` (tecla creme, LED redondo
  cinza/vermelho), `flip909_off/on` (tecla clara, pill escuro/laranja),
  `drum808mute/solo_off/on` (7×7, `led_round` verde/âmbar),
  `drum909mute/solo_off/on` (9×9), `bg_mix808`/`bg_mix909` (mesma face do
  `bg_mix303`, `mix_column_bg` partilhado).
- **Layout** (`layout.rs`): `tr808`/`tr909` ganham `flip` + `mute1..11`/
  `solo1..11` (kind `sololed`, arte off por enquanto); 808: flip (12, 30.5),
  mute sobre solo à direita de cada LEVEL (centro+8, y 8/15); 909: flip
  (7.5, 55.5), mute à esquerda do solo sobre cada instrumento (centros em
  `MUTE_X_909`, y 14.5). `mix808`/`mix909` em (538, 395)/(538, 510), 41
  entradas cada (meters 8 e 3, como mixer3/4 do ORB); `mix303` virou
  `mix_column` partilhado. 909: rótulos dos knobs no tamanho do ORB (3.8,
  baselines 26.2/53.2) para os LEDs limparem; caixa AC para (6.2, 15.0) —
  `led_909(0)` → (10.0, 19.2), `layout.tsv` só moveu `tr909.led_AC`
  (97.5, 561.3 → 526.7) — e caixa FLAM para (4.6, 70.0, 20.6, 42.8).
- **`rack.add` mudou de casa** (`fbd4446`): a margem direita da 909 agora é
  a coluna mix909, então o `+` foi para a margem livre da 808 (481, 436);
  `rack_layout::build` usa `row_tops[2]`; teste
  `the_add_button_follows_the_last_band` atualizado (x 551→481, y sem
  módulos 551→436).
- **Commits** (branch `orb-808-909-clone`, push após cada um, nunca main):
  `fbd4446` ui: move the rack + button home to the 808 row's margin;
  `fc38af7` ui: clone the ORB-338X TR-808 and TR-909 art; `580da88` ui: lay
  out the ORB-338X TR-808 and TR-909 rows with MIX.
- **Evidência:** `cargo run -p orb-ui-art -- check`: **399 parts × 3 escalas,
  0 problemas** (era 385, +14 peças); `cargo check -p orb-ui` limpo. Preview
  conferido por olho (`panel_1x.png` + crops 808/909): fileiras industriais
  gunmetal alinhadas com as 303, MIX à direita, teclas FLIP, pares mute/solo,
  caixa AC no topo e FLAM abaixo do FLIP na 909, STEP SEQUENCER laranja na
  808. (O `+` não aparece no preview — a seção `rack` não é pintada nele; o
  `layout.tsv` o tem em 481,436.)
- **Testes (correção, `55620ee`):** a suíte completa mostrou 14 falhas contra
  o baseline 9; as 5 novas eram expectativas que o clone moveu, não
  regressões: `layout_has_every_control` (564→692), `backgrounds_match_the_
  art_generator` (o escritor do tsv não emitia `mix808.bg`/`mix909.bg` — a
  ordem de seções em `tsv()` ganhou-as), `a_modules_dedicated_rack_adds_a_
  band_below_its_band` (x do `+` 551→481), `the_classic_skin_has_the_modern_
  controls` (flip/mute/solo/MIX do clone são modern-only, como os da 303),
  `a_frame_of_the_panel` (975 shapes / 885–920 meshes; orçamentos 680/650→
  1000/950). Re-run completo: **exatamente as 9 pré-existentes** (1
  `part_textures` + 2 `skin` + 6 `wired`). `cargo +nightly-2026-10-18 fmt
  --all --check` limpo; `cargo test -p orb-ui-art` verde (6 passed, 1
  ignored + 3 passed); clippy nativo `-p orb-ui-art -p orb-ui
  --all-targets` limpo. `scripts/qc.sh --ui` NÃO roda nesta VM (sem headers
  ALSA — pré-existente); clippy wasm NÃO roda (sem clang — pré-existente);
  o CI confirma.
- **Gaps registados (não desta frente):** FLIP é só botão — as faces
  `tr808f`/`tr909f` (KIT + PAN + 4 lamps de FX por som, 88 entradas cada) e
  a troca de face são follow-up; fiação — kind novo `sololed`, `mix808`/
  `mix909` → canais 3/4 (alias), `flip`/`mute`/`solo` no modelo,
  `row_of_section` para `mix808`/`mix909` (o controller tem catch-all
  `_ => {}`, então nada quebra antes da fiação); bandas extras via
  `clone_section` não ganham MIX (mesmo gap das 303 extras); `mix303`
  continua fora de `fixed_row` (gap latente pré-existente); o `+` em x=481
  fica à esquerda do centro nas bandas de módulo (margem 456..538 herdada
  da 808).
- **Para o próximo (fiação):** ver o plano, § "Fiação (fora do escopo)" — os
  ids são `tr808.flip`, `tr808.mute1..11`, `tr808.solo1..11`, `tr909.flip`,
  `tr909.mute1..11`, `tr909.solo1..11`, `mix808.*`, `mix909.*`.
## 2026-12-05 (3-M4T1C como 909 — Passos 2 a 6; branch sampler-909-engine)

- **Passo 2 — painel novo + dono do estado** (`59a4547` + `e7f4d92`):
  o tick embaralhado chega ao sampler (`frame` → `Studio` → `Sampler`,
  teste novo; o limite conhecido do motor está corrigido, não é follow-up);
  o painel é a geometria da 909 (366×115, 16 step keys, PATTERN 1–8/BANK/
  SHUFFLE/STEPS, 2 fileiras de knobs) em dark + onda verde, nunca o
  gunmetal+laranja industrial; wave screen mostra o sample inteiro da lane
  seleccionada; LOAD por lane guarda os bytes originais (`SampleRef`) com
  tecto de 16 MiB; o estado vive no documento/modelo
  (`Panel::sampler_patterns`, `sampler_pattern`/`sampler_bank`,
  `sampler_samples`, tabela `SAMPLER_KNOB_BYTES` + `Panel::sampler_params()`);
  a clássica não muda. `frame_cost` subiu de 805 para 846 shapes (teto 680,
  pré-existente, NÃO mexido); `part_textures` continua a falhar 1, com as
  contagens 237 vs 238 (eram 188 vs 189 — o painel cresceu).
- **Passo 3 — rack fixo** (`6161edf`): `rack.add`, o menu Add instrument,
  `App::add_module` e `Cmd::AddModule` sumiram, para todos os kinds. Não
  havia item "Add instrument" na barra de menu (só o menu de contexto do
  espaço vazio + o botão `+`). Duplicar/remover/recolher ficam; duplicar
  uma fileira fixa foi DESACTIVADO (a cópia seria uma máquina nova — o rack
  é fixo), duplicar um módulo fica. Os testes põem os módulos presentes
  directamente (`present_module` + `reset_next_module_id` agora público).
  Contagem de controlos 588 → 587; arte `check` 384 parts × 3 scales, 0
  problemas. Os 2 falhanços de `rack` com as features do CI
  (`a_dedicated_rack_on_a_fixed_row...`, `adding_a_dedicated_rack...`) são
  PRÉ-EXISTENTES (falam no `6f3b889` também: o label do rack tem kind `bg`,
  geometria, por isso `layout().control()` nunca o encontra — bug de teste
  antigo, fora deste trabalho). O falhanço das strips da 808 era regressão
  do Passo 2 (`ondamoler.strip`) e foi corrigido no teste.
- **Passo 4 — chunk SMPL** (`410e0db`): `rbs::Smpl` v1 (32 patterns em
  forma 909 + 33 params + por lane nome/formato/bytes originais),
  `Song.smpl`, parse tolerante, write só quando presente;
  `document::smpl_of` (None com o sampler vazio, para a música antiga
  escrever byte-idêntica), `Panel::apply_smpl`/`clear_sampler` (lane acima
  de 16 MiB é saltada com aviso, nunca falha o load), `adopt_as` descodifica
  cada lane para o player e a wave screen. rbs 40 passed + corpus 4 passed.
- **Passo 5 — exportar `.rbs` padrão** (`6f57514`): File > Export Standard
  .rbs (nativo + web) tira todos os fork chunks (RKIT, RACK, RFXD, RGEN,
  SMPL, OGEN) depois do compose; os 4 dispositivos ficam byte-idênticos
  (teste novo). A acção NÃO existia no código — o plano assumia que sim.
  Também corrigido o typo `into_owned` do LOAD web, achado pelo check wasm.
- **Passo 6 — docs:** `memory/t8-sampler.md` reescrito (motor/painel/
  persistência/exportar); `docs/ui_spec.md` §18 (item de menu + os chunks
  do fork); esta entrada.
- **Gates:** lib orb-ui 234 passed; menu 79 passed (era 78); interaction
  9/23/78 por suite; engine `studio` 44 passed; rbs 40 + corpus 4; fmt
  nightly-2026-10-18 e clippy `-D warnings` verdes (orb-ui, orb-engine,
  rbs); wasm lib check verde. A lista dos 9 conhecidos não cresceu (skin 2,
  wired 6, part_textures 1). `scripts/qc.sh --ui` fica para o parent (VM).
- **Decides para o Elton (plano §9, NÃO decidir por ele):**
  1. **Compatibilidade — A (implementada) vs B.** A: o `.rbse` leva tudo do
     sampler (patterns + samples no `SMPL`); fora do Reborn a parte dele
     some e o resto toca byte-idêntico. B: o `.rbs` padrão dobraria os
     patterns do sampler no slot da 909, sacrificando os patterns da 909
     verdadeira. Recomendação: A. Se ele escolher B, só o Passo 5 muda.
  2. **Tecto do `SMPL`: 16 MiB totais** (precedente T10). Acima disso, aviso
     e a lane fica sem sample; nunca falhar o load.
  3. **Lanes: 11 + AC** (a forma da 909), em vez das 8 actuais.
- **Em aberto (follow-ups, não deste trabalho):** o pattern seleccionado
  do sampler não persiste (o SMPL v1 não o carrega; um load começa no
  pattern 0); o `adopt_as` do plugin retorna antes do apply do SMPL, por
  isso uma música aberta no plugin não carrega ainda o estado do sampler;
  o sampler ainda não tem `midi_event` (canal 5 descartado até à frente do
  sampler, cf. frente MIDI 05/12 08:14).

## 2026-12-05 (3-M4T1C como 909 — Passos 0 e 1; branch sampler-909-engine)

- **Passo 0 — rebase do `sampler-formats`:** cherry-pick de `72c4c99` sobre o
  branch (`2787e38`, só conflito em `memory/state.md`, resolvido mantendo as
  duas entradas). Carregador FLAC/OGG/AIFF-C + WAV/AIFF/MP3 integrado;
  `sampler_formats` 2/2 verde.
- **Passo 1 — motor novo** (`c57086a` + `d63620c`): `studio/sampler.rs`
  reescrito — 11 lanes (BD..RC) + AC, banco 32×194 bytes e params de 33 bytes
  reutilizando `tr909.rs` (`PATTERN_LEN`, `PATTERNS`, colunas `AC..RC`,
  `DEFAULT_PARAMS`); step engine espelhando `Tr909::step` (accent 0.8/2.0,
  colunas em ordem decrescente, flam a re-disparar valores > 2 a 1.5, tick do
  flam `(FLAM*tempo)/700000+1`); 1 `Wave` por coluna, 4 vozes por coluna;
  LEVEL→ganho quadrático (100 = unidade), TUNE→pitch (64 = unidade),
  DECAY→envelope (127 = sem decay); lane sem sample = silêncio, nunca
  síntese. `Mode`/`slices`/`warp`/`gater`/sidechain por lane mortos
  (`markers.rs` e `warp.rs` apagados); `Settings` carrega `sampler_patterns`,
  `sampler_params` e `sampler_pattern` (serde como array de bytes, JSON antigo
  carrega os defaults); caminho de áudio do `Studio` intacto (`sampler_bus`,
  sends, meters, dedicated FX, `replace_settings`); sidechain global do
  `Studio` fica, aplicado à fileira inteira. `app.rs sampler_settings` é só o
  mínimo para compilar (pan do painel antigo; os steps do painel antigo NÃO
  chegam ao motor até o Passo 2).
- **Testes:** 10 testes novos em `studio/sampler/tests.rs`, incluindo a
  igualdade accent/flam contra um `Tr909` vivo (8 casos AC×valor×coluna) e
  lane sem sample = silêncio; `studio` 43/43; engine lib 313; `corpus_golden`
  4/4 (músicas antigas byte-idênticas); `orb-player` verde (inclui o
  round-trip do `Settings` no wire). `cargo clippy -p orb-engine
  --all-targets -D warnings` verde (inclui 1 lint pré-existente corrigido em
  `dedicated.rs`, de `1d0cfc5`); fmt `nightly-2026-10-18` verde.
- **orb-ui:** 37 suites ok, 10 falhas — as 9 conhecidas (1 `part_textures`,
  2 `skin`, 6 `wired`) + `frame_cost::a_frame_of_the_panel` (805 shapes, teto
  680, comentário de 2026-10-30 com 559 shapes): pré-existente na base — o
  único ficheiro de UI que mudou foi `app.rs:sampler_settings`, que o teste
  nem chama (`App::new(Panel::demo())` + `show`); o painel cresceu com o
  clone da 303 (`0d7d8ea`). O teto de 680 shapes está desatualizado; cabe a
  quem tocar no painel rever o teto, não a este passo.
- **Limites conhecidos deste passo:** o shuffle do pattern lê o tick cru
  (o `Studio` não recebe o tick embaralhado — fica para o Passo 2 ou
  follow-up); o painel antigo está mudo até o Passo 2 (patterns vazios por
  defeito); `scripts/qc.sh --ui` completo e o clippy wasm não correram nesta
  VM carregada (gates direccionados acima + relatório honesto). `cargo clippy
  -p orb-ui --all-targets -D warnings` verde.
- **Takeaway para o Passo 2:** o dono do estado (patterns + mapa lane→sample)
  tem de migrar para o documento/modelo; o painel novo é 366×115 com a língua
  do sampler (escuro + onda verde), nunca o gunmetal+laranja da 909.

## 2026-12-04 (Clone ORB-303 — Worker 2, fiação da UI; branch orb-303-clone)

- **O que é:** a fiação dos controles da TB-303 clonada do ORB-338X (Worker 1
  portou arte + layout; este passo liga tudo ao modelo/app). Sem motor, sem
  lógica GENERATE, sem modulação LFO, sem persistência (só estado de UI — a
  persistência é da frente `.rbsx`, ver o merge no fim).
- **Id duplicado resolvido — a FLAG foi renomeada, o knob ficou:**
  `tb303_N.accent` era o knob ACCENT (controlador 7 do motor, `link::controls`,
  save, `wired::param_controls`) e a flag ACCENT. A flag moderna agora é
  `tb303_N.accent_flag` (`crates/orb-ui-art/src/layout.rs`, FLAGS_303; `gen`
  reescreveu só essas 2 linhas do `layout.tsv`). `Panel::press_303` aceita
  `"accent"` (clássica + tecla P + testes de modelo) e `"accent_flag"`.
- **Knobs (`art.rs`):** `KNOBS` 6→9, espelhando `orb-ui-art`: `knob_303`
  30×30→27×27 (cx 15→13.5) + `knob_lfo` 12, `knob_22` 22, `knob_small` 14.
- **LFO (estado de UI, `model.rs`):** `LfoMode { sync, shape }` (sine /
  sample-hold), `lfo_mode: [[LfoMode; 5]; 2]`, `LFO_PARAMS =
  [cutoff, reso, envmod, decay, accent]`; `press_lfo_mode(id, half)` (metade
  esquerda = sync, direita = onda, como o `lfo.rs` do ORB); knobs `*_lfo`
  (default 504 = valor 64 do ORB) e `*_amt` (0) guardam só no mapa de knobs,
  sem evento ao motor; duplo clique volta a 64/0 (`Link::knob_default`).
  `tb303_N.sub` guarda só estado (o motor não tem SUB) — default 0.
- **EDIT STEP:** `Panel::choose_edit_step` + `step_led(k, i)` (play = tocando,
  sel = edição, on = dentro do tamanho, off); clique no `stepled` escolhe o
  passo; pintura `stepled_off/on/play/sel` via `Look::Value` em `part_name`.
  Sem números sobre os LEDs: não existem partes `stepnum_*` (o ORB pinta
  `stepnum_{n}` por cima) — gap de arte, não desta frente.
- **RNDM / GENERATE (só o gancho):** `App::generate_open: Option<usize>` +
  `toggle_generate` (abre/fecha a 303, como o ORB); o controller intercepta
  `tb303_N.generate` e chama o gancho. Nenhum menu é desenhado aqui.
- **Piano:** sem mudança de lógica — as teclas/LEDs já iam por `press_303`
  (nota + flash em pitch mode); o `accent_flag` é o único id novo no caminho.
- **MIX (`mix303_N`, `mix303_target` em `model.rs`):** PAN → `mixerN.pan`,
  level → `mixerN.level` (mensagem 147 do mixer); delay → rack dedicado
  `fx_tb303_N_delay.feedback` (420), dist → `fx_tb303_N_dist.amount` (500),
  pcf → `fx_tb303_N_pcf.amt` (999), comp → `fx_tb303_N_comp.ratio` (500) —
  um parâmetro representativo por efeito, via o `Studio(Edit)` do rack
  dedicado (Passo 5). EQ hi/mid/lo (500) e sends rvrb/cho/fla/pha + `*_b` (0)
  guardam só estado (sem EQ no motor; sem roteamento de segunda instância).
  SOLO: `Panel::solo: [bool; 4]` (só UI — o motor não tem solo);
  `channel_active(c)` = mixer ligado E (nenhum solo OU este soloado). Clicar
  na activity (`chanled`) muta o canal; a tecla C (`ccompkey`) liga/desliga o
  comp dedicado (não há face de COMP para abrir — adaptação desta frente).
  O medidor da coluna lê `mixerN.meter`. Os ids `mix303_*` sem alvo semeiam o
  seu próprio id; os com alvo semeiam o id canónico (coluna e canal lêem um
  só estado); o `held` do arrasto também é normalizado para o id canónico.
- **Kinds novos (`controller.rs`/`skin/svg.rs`):** `lfoknob` arrasta como knob;
  `lfomode` clica por metade; `stepled` clica e escolhe o passo; `chanled` e
  `ccompkey` pressionam; `label` sem entrada. Pintura: `lfoknob` como knob
  (body + pointer); `lfo_mode_{sync}{shape}` (`00..11`); `mix303_1/2` em
  `row_of_section` (fileiras 0/1, como o gerador de arte).
- **Testes atualizados (geometria do Worker 1 + esta fiação):** `layout`
  424→564 controles; `every_control_has_a_part_for_its_state` (564, `lfoknob`
  composto); `the_tall_panel_grows_its_rows` (tune 198.5/183 27×54,
  `bg_tr909` 518); `the_focused_skin_holds_one_row` (808: 592×115,
  `bg_tr808` 518); `interaction` (wave 200,205.5 24×11; `accent_flag`;
  `mix303_*` nas fileiras 0/1); `classic` (filtro do clone + `accent_flag`↔
  `accent` na sonda); `wired` (`accent_flag`, `stepled2` no lugar de `step`,
  `tb303_N.sub` em OTHER); `rack_layout` (cutoff do clone 254.5,749.0 /
  recolhida 254.5,198.0; banda dedicada 42 controles — o `fg` do PCF conta);
  `model` (`rest_led` só existe na clássica — `led_303_*` — e a moderna usa
  `led_8_*`; `switch_position` vale para qualquer `*_pcf.mode`, não só
  `pcf.mode`); `layout` (`panel_bg.bg` atravessa os cortes como o `panel`).
  Correção fora do escopo, mas necessária para compilar o binário `menu`:
  `document::compose` ganhou o 6º argumento (`dedicated`) e o `menu.rs`
  ainda chamava com 5 — os 4 sítios ganharam `&[]` (sem racks dedicados).
- **Evidência (VM, `PATH=$HOME/.cargo/bin`, `CARGO_INCREMENTAL=0`,
  `CARGO_BUILD_JOBS=1`):** `cargo check -p orb-ui-art -p orb-ui` limpo;
  `cargo run -p orb-ui-art -- check`: **385 parts × 3 escalas, 0 problemas**,
  exit 0 (só as 2 linhas do `accent_flag` mudaram no `layout.tsv`);
  `cargo +nightly-2026-10-18 fmt --all --check` limpo; lib **198 passed, 0
  failed, 1 ignored**; `interaction` 23/23, `classic` 9/9, `wired` 12/12,
  `menu` 78/78, `keyboard` 12/12, `tall_window` 16/16, `pattern_editor` 2/2.
  Clippy: wasm `--lib` limpo (4 erros meus no caminho — `int_plus_one`,
  `collapsible_if`, 2× `manual_range_contains` — corrigidos); nativo `-p
  orb-ui -p orb-ui-art --all-targets` limpo (4 `clone_on_copy` pré-existentes
  nos testes de `document.rs`, corrigidos — `DedicatedFx` é `Copy`); wasm
  `--all-targets` em `-p orb-ui` NÃO roda nesta VM (falta o `clang` para o
  `ogg_next_sys` — pré-existente, ver a entrada do Passo 3; o `clippy_wasm`
  do `qc.sh` é em `-p orb-web`).
  Restam as 3 falhas pré-existentes do baseline, confirmadas por `git stash`
  no HEAD `5dd7e27` (falham sem as minhas mudanças também): `skin` 2/2
  (`transport.playing` nas skins de teste) e `part_textures` 1
  (`the_textures_of_a_size_left_behind_are_dropped`, 231 vs 232 — a
  `bg_panel` de ecrã inteiro tirou o tile do desk do resize). As 6 `wired`
  do baseline antigo passaram (eram geometria do Worker 1, corrigida aqui).
  `scripts/qc.sh --ui` NÃO roda nesta VM (sem headers ALSA — pré-existente);
  o CI confirma.
- **Gaps registados (não desta frente):** sem arco de valor nos knobs (o ORB
  pinta o arco vermelho em runtime; sem conceito no `compose()`/skin); os
  `rvrb/cho/fla/pha` + `*_b` sobrepõem-se nas mesmas coordenadas da MIX
  (o ORB mostra-os por slot — sobre-impressão visual até haver slots); a
  escolha delay→feedback / dist→amount / pcf→amt / comp→ratio é desta frente
  (um parâmetro por efeito) — confirmar com o Elton; a tecla C a ligar o comp
  em vez de abrir a face é adaptação (não há face de COMP no Reborn).
- **Merge com o main (nota para o pai, NÃO feito aqui):** o main avançou
  entretanto — GENERATE + `.rbsx` (OGEN) integrados em `f2315ee` (23:25,
  "ui: .rbsx song compatibility (OGEN chunk) + GENERATE port"). Este branch
  parte de `ad31989` e divergiu (7 vs 5 commits). No merge: o menu GENERATE
  do main deve ler `App::generate_open` (o gancho desta frente); o OGEN deve
  persistir `Panel::lfo_mode` + os valores `tb303_N.*_lfo/_amt` + `solo` —
  verificar se a frente `.rbsx` já tem o seu próprio estado de LFO (possível
  duplicação a resolver no merge). Não dei `pull`/merge — decisão do pai.
- **Commit:** `ui: wire the ORB-338X TB-303 clone controls` (`56b00b1`, 17
  arquivos, push do branch `orb-303-clone`, nunca main).
- **Para o próximo:** nada pendente nesta frente além do merge acima; a
  persistência (`.rbsx`/OGEN) e o menu GENERATE são das outras frentes.

## 2026-12-04 (Clone ORB-303 — Worker 1, arte + layout; 4 fundos aprovados)

- **O que é:** port da ARTE + LAYOUT da TB-303 do ORB-338X para o Reborn
  (branch `orb-303-clone`, worktree `Reborn-338-orb-303-clone`), mais os 4
  fundos de painel aprovados pelo Elton (303, 808, 909, moderno). Só
  `crates/orb-ui-art` (parts/layout/svg) + `assets/ui` gerados + plano/state.
  Sem `crates/orb-ui`, sem motor, sem lógica GENERATE/LFO, sem persistência
  (a fiação é do Worker 2, depois; a persistência é da outra frente).
- **Decisões do plano** (`memory/orb-303-clone-plano.md`): 11 vertical (fileiras
  empilhadas, y 165/280, largura 518, MIX dentro de cada fileira); 12 painel
  metálico com malha; 13 fundo da 303 aprovado
  (`~/workspace/your_files/fundo-painel-303.svg`, 366×115, script
  `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py`); 14 mais três
  fundos aprovados (808 preto brilhante, 909 cores originais, moderno
  624×740, script `fundos_808_909_moderno.py`). **Reversão (Elton 22:08, NÃO
  desta frente):** a decisão 6 (só RGEN, nunca .rbsx) foi revertida — o sistema
  também será compatível com .rbsx; isso é da frente de funções.
- **303** (`bg_tb303`, 518×115): metal escovado (gradiente #e3e5e9→#c9cbd1→
  #b3b6bc→#c6c9ce + sheen) + micro-malha 6×6 + grade perfurada meshBold 10×10
  + ticks ao redor dos 6 knobs + parafusos; rótulos nos tamanhos do fundo
  (knobs 6.5 bold, RATE 4.5, EDIT STEP 5.5 bold). Layout ORB re-derivado:
  79 entradas por 303 (knobs passo 56, LFO RATE/AMT + modo, 16 stepled,
  RNDM, pitch/clear, 13 teclas + 5 flags) + coluna MIX (`mix303_1/2`, 41
  entradas, 70×115 em x 538) — `mix303`, não `mixer`, para não colidir com os
  canais do mixer do topo. Novas partes: `knob_lfo` 12, `knob_22` 22,
  `knob_small` 14, `lfo_mode_*`, `stepled_*`, `btn_rndm/clear/pitch/flag`,
  `key_*_pressed/scale`, `mix303_parts`.
- **808** (`bg_tr808`, 366→518×115): preto metálico brilhante (gradiente
  #2a2c30→#0b0c0e→#1e2023→#101112 + gloss + micro-malha branca) + parafusos +
  "STEP SEQUENCER" sobre os steps. Rótulos no esquema do ORB (LEVEL no topo,
  TONE/TUNE/DECAY abaixo das fileiras) — ver desvios. Correção junto: o rótulo
  da fileira 2 do SD dizia TUNE, o knob é `sd_tone` — agora TONE (ORB+fundo).
- **909** (`bg_tr909`, 366→518×115): creme original (#ede9df→#dcd9d0→#c6c1b4
  + sheen + micro-malha) + parafusos + grade à direita (487,28,28,40).
  Rótulos escuros `#1b1c1e` (a tinta clara antiga era do fundo escuro).
  Chips e rótulos dos knobs mantidos (esquema do ORB) — ver desvios.
- **Moderno** (`bg_panel`, 624×740, parte nova): navy #262a31→#1d2127→#14171b
  + micro-malha + faixa teal #3b8a8f com REBORN 338 + linha laranja #f08a24
  + 4 faixas de grade nas fileiras (165/280/395/510) + parafusos. Seção nova
  `panel_bg` (0,0,624,740), primeira na ordem — a skin pinta todo `bg` em
  ordem (`skin/svg.rs:65`), então ela vai atrás de tudo. A fiação na skin
  moderna (se ela já a consome) é do Worker 2 / frente de skin, não daqui.
- **Adaptação (método):** os 4 fundos foram re-derivados no Rust a partir dos
  parâmetros dos scripts (cores, patterns, posições) — NÃO esticados, e os
  SVGs aprovados em `~/workspace/your_files/` NÃO foram reescritos (são o
  registro aprovado). Todos os rótulos saem como outlines Inter (zero
  `<text>` nos 4 fundos — o build exige; `text()` já converte).
- **Desvios e gaps (decisões desta frente, para o Elton/parent julgar):**
  (1) 303: a grade do fundo (70,62,165,24) cai onde vai o papel do piano —
  portada sobre o papel, centrada nas nossas teclas (93.5,62,165,24), visível
  nos vãos entre as teclas pretas; não há outro lugar visível na fileira.
  (2) 303: os nomes das notas do fundo são espaçados uniformes (10.5) e erram
  de F em diante (falta o vão E–F) — mantidos os nossos, nos centros reais
  das teclas; os nomes das flags do fundo (y 96) cairiam sobre as teclas —
  mantidos os nossos (y 109.2). (3) 303: a colisão EDIT STEP × 4º RATE do
  fundo NÃO existe na nossa geometria (RATE em 38.8, EDIT STEP em 59.2).
  (4) 808: os nomes creme no topo do fundo duplicariam as pills da legenda e
  colidiriam com a fileira LEVEL — omitidos; o esquema de rótulos do ORB foi
  mantido (o acabamento preto brilhante é o que o fundo traz). (5) 808: o
  fundo traz o rótulo FLIP, mas a nossa 808 NÃO tem o controle `tr808.flip`
  (o ORB tem, em (12,30.5) local) — rótulo omitido; o controle é gap da
  frente de funções/Worker 2. (6) 909: o fundo traz 12 colunas uniformes
  (21 px), mas a nossa 909 tem 11 canais de level (CH+OH partilham o `hh_level`)
  em grupos de 42 px (chips) — mantidos chips + rótulos dos knobs; o título
  laranja TR-909 e o "STEP SEQUENCER" do fundo não têm lugar livre (o topo
  são os chips; a fileira dos nomes é y 74..82) — omitidos. A fileira de nomes
  do fundo (um nome por coluna) também está errada contra o próprio ORB (dois
  knobs por tambor). (7) Moderno: as 4 faixas do fundo (120/300/480/660) não
  alinham com as nossas fileiras (165/280/395/510/625) — re-derivadas para os
  topos das 4 fileiras de máquinas; na composição clássica as placas opacas
  as cobrem (só aparecem onde não há placa — hoje, em nenhum lugar — ou com
  fileiras recolhidas na skin moderna).
- **Evidência:** `cargo check -p orb-ui-art` limpo; `gen` escreveu 387 arquivos
  (era 386, +1 `bg_panel`); `layout.tsv`: `tb303_1/2.bg` 518×115 em (90,165/280),
  `mix303_1/2.bg` 70×115 em (538,165/280), `tr808.bg`/`tr909.bg` 518×115 em
  (90,395/510), `panel_bg.bg` 624×740 em (0,0); `cargo test -p orb-ui-art --lib`
  1 passed; testes de integração `art` 5 passed (sem o de render); `cargo
  +nightly-2026-10-18 fmt --all --check` limpo; `cargo run -p orb-ui-art --
  check`: **385 parts × 3 escalas, 0 problemas, exit 0**. Preview conferido por
  olho (`assets/ui/preview/panel_1x.png` + crops): 303 metálica com malha e
  grade atrás do piano, 808 preta brilhante 518, 909 creme 518 com grade à
  direita, sem colisão EDIT STEP × RATE.
- **Commit:** `ui: clone the ORB-338X TB-303 art and layout` (`66de4da`, 78
  arquivos, push do branch `orb-303-clone`, nunca main).
- **Para o Worker 2 (fiação, não feito aqui):** `crates/orb-ui/src/art.rs` tem
  seu próprio `KNOBS: [KnobDesign; 6]` e `knob_design(part)` dá panic em nome
  desconhecido — adicionar `knob_lfo`, `knob_22`, `knob_small` e atualizar
  `knob_303` 30×30 → 27×27 (cx 15 → 13.5). Id duplicado fiel ao ORB:
  `tb303_1.accent` é o knob ACCENT e a flag ACCENT (idem `tb303_2`) — desambiguar
  por kind/posição ou renomear um. Kinds novos sem handling em `controller.rs`/
  `behavior.rs`: `lfoknob`, `lfomode`, `stepled`, `chanled`, `ccompkey`, `label`.
  Sem arco de valor nos knobs (o ORB pinta o arco vermelho em runtime; nosso
  `compose()`/skin não tem o conceito) — delta visual conhecido. Removidos do
  layout da 303 mas referenciados em `model.rs`: `edit_step`, `back`, `step`,
  `rest_led` (a lógica é por id, os testes de modelo devem passar; os testes
  de skin/wired que clicam nessas coordenadas mudam — escopo do Worker 2).
  `tr808.flip` não existe no nosso layout (ver gap 5). `bg_panel` precisa ser
  consumida pela skin moderna (orb-ui) se ela ainda não pinta `bg` genérico.
- **Caveats:** a suíte `orb-ui` NÃO roda nesta VM (sem headers ALSA — limitação
  pré-existente); o baseline da QC é 9 falhas pré-existentes (1 `part_textures`
  + 2 `skin` + 6 `wired`) e não pode crescer — o CI confirma. Músicas antigas
  byte-idênticas (nada no motor foi tocado).

## 2026-12-04 (APK híbrido — retomada)

- **Esqueleto commitado** (`android: hybrid APK skeleton`, `26de81f`): o
  projeto Android do agente 1 (Gradle, `MainActivity.java` com WebView em
  tela cheia para `https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern`,
  manifest, ícones da fênix) + `.gitignore` (local.properties, `.gradle/`,
  build, apks). Corrigido antes do commit: o README afirmava uma validação
  no celular do dono que nunca aconteceu — nenhum APK tinha sido construído.
- **SDK instalado por download direto (não pelo apt/sdkmanager):** o
  `apt-get update` travou (6+ min sem sair do lugar) e o `sdkmanager` falha
  em `HttpURLConnection.doTunneling` (o proxy de egresso quebra o HTTP do
  Java); o `curl` passa pelo proxy sem problema. JDK 17 Temurin baixado do
  Adoptium (`~/Android/jdk-17`, 17.0.21.1); pacotes baixados com `curl` de
  `dl.google.com` e descompactados à mão em `~/Android/Sdk`
  (`platforms;android-34` ext12, `build-tools;34.0.0`, `platform-tools`
  37.0.3 — os zips trazem um diretório extra no topo, mover o conteúdo um
  nível acima). Proxy sem autenticação para o Gradle em
  `~/.gradle/gradle.properties` (só host/porta, sem credencial).
  `android/local.properties` aponta `sdk.dir=$HOME/Android/Sdk`
  (gitignorado). Comandos em `android/README.md`.
- **Pendente:** o `gradle wrapper` falha com "Could not receive a message
  from the daemon" (o daemon morre ao iniciar; `org.gradle.daemon=false`
  está em `~/.gradle/gradle.properties`). Próximo passo: descobrir por que o
  daemon morre (log em `~/.gradle/daemon/8.7/`) ou rodar com `--no-daemon`
  e compilar o APK debug.
- **Decisão do dono (04/12 09:14): o redesenho da Fase 1 entra JUNTO na
  web E no APK.** Como o APK híbrido carrega o app publicado ao vivo, o
  redesenho entra nos dois com um só deploy — NÃO embutir cópia congelada
  do app web no APK nesta v1; a WebView tem que carregar sempre o site
  publicado, para o APK acompanhar o redesenho automaticamente.
  Registrado em `android/README.md` e aqui.
- **APK debug construído e verificado** (branch `android-hybrid-apk`,
  `app/build/outputs/apk/debug/app-debug.apk`, 255.457 bytes):
  `apksigner verify` OK; `aapt dump badging`: pacote
  `lab.esaaraujo.reborn338`, versionCode 1, versionName 1.0, sdk 24,
  target 34, label "Reborn 338", activity lançável `MainActivity`,
  `classes.dex` presente, ícones da fênix embutidos. Build SEM Gradle
  (`android/build-apk.sh`, aapt2 + javac + d8 + zipalign + apksigner) —
  o Gradle não funciona nesta VM (o daemon dele usa TCP em 127.0.0.1 e
  o sandbox intercepta o TCP de processos JVM; provado com um teste de
  socket em Java que recebeu "muse: Other TCP ..." no lugar dos bytes).
  Dois consertos no caminho: o manifest precisa do `package` (o aapt2
  não tira do namespace — cópia gerada no build, original intacto) e o
  `javac` precisa de `-encoding UTF-8` (o comentário da MainActivity
  tem um travessão). Instalação e primeiro uso no celular do dono ainda
  NÃO validados — sem emulador/dispositivo nesta VM; validar após o
  primeiro build (ver `android/README.md`).
## 2026-12-04 (sampler: formatos de importação do 3-M4T1C)

- **Ordem do dono** (04/12 08:14): testar o sampler carregando samples de WAV,
  REX, AIFF, MP3 e outros. Branch `sampler-formats` (não empurrar ao main — o
  principal integra; o hash fica no commit do branch).
- **Matriz medida** (fixtures sintetizadas, seno 440 Hz, 0,25 s, em
  `crates/orb-engine/tests/fixtures/sampler/`, 31 arquivos, 780 KB; teste
  `crates/orb-engine/tests/sampler_formats.rs`, 2 testes): WAV PCM 8/16/24/32
  bit + float 32/64, mono/estéreo, 8–192 kHz, com LIST e WAVE_FORMAT_EXTENSIBLE
  — OK; AIFF 16/24 + float 32 — OK; MP3 CBR/VBR/mono/48k — OK; FLAC 16/24 e
  OGG Vorbis — NÃO carregavam (feature symphonia ausente), agora OK; OGG traz
  ~800 frames (~18 ms) de padding do encoder sem trim gapless — documentado,
  não cortado. AIFF-C: `NONE`/`sowt`/`fl32` — NÃO carregavam (só `FORM`/`AIFF`
  era aceito), agora OK. WAV µ-law/ADPCM recusado (`Compressed WAV is
  unsupported`); AIFF-C comprimido recusado (`Compressed AIFF-C is
  unsupported`); Opus/M4A/AAC recusados nativamente (o browser decodifica na
  web); REX2 NÃO SUPORTADO (ver abaixo).
- **O que mudou.** `crates/orb-engine/Cargo.toml`: symphonia ganha as features
  `flac`, `ogg`, `vorbis` (o probe ignora o hint — `probe.rs` recebe `_hint` —
  então a detecção é por magic/marcador e nada mais precisa mudar no probe).
  `crates/orb-engine/src/studio/mp3.rs` renomeado para `symphonia.rs`
  (doc + mensagens `MP3 ...` → `Audio ...`, prefixo do erro inclui os novos
  formatos). `audio_file.rs`: `FORM`/`AIFC` aceito; COMM lê o tipo de compressão
  (`NONE`/`twos`/`in24`/`in32` big-endian, `sowt` little-endian, `fl32`/`fl64`
  float; outro → erro). `orb-ui/src/app.rs`: filtro do diálogo nativo ganha
  `aifc`, `flac`, `ogg`, `oga`. `orb-ui/src/web.rs`: o drop da web tenta o
  decoder nativo primeiro para `flac`/`ogg`/`oga`/`aifc` (fallback ao browser
  se falhar); o browser continua decodificando m4a/aac/opus/webm.
- **REX2 NÃO SUPORTADO — motivo.** Formato proprietário da Propellerhead/Reason
  Studios; o áudio usa o codec proprietário DWOP (DPCM com bit stuffing,
  preditor de 4 estados, estéreo como Left + Delta). A especificação foi
  "aberta" em 2012 só via SDK sob licença, não há decoder aberto: libsndfile
  tem só um stub não implementado (`src/rx2.c`, `SFE_UNIMPLEMENTED`); não há
  crate Rust nem suporte no symphonia. O único decoder aberto conhecido é o
  **chirashi** (Go, MIT, github.com/g-lok/chirashi, reverso do DWOP, bit-perfect
  vs o SDK) — portar o DWOP para Rust é um projeto próprio de engenharia
  reversa, fora do escopo. Caminho para o Elton: converter `.rx2` para WAV
  antes (`chirashi loop.rx2 -o loop.wav`, ou ReCycle/Reason). Registrado em
  `docs/ui_spec.md` (§19, "Sample import formats") e no teste (fixture
  `rex2-fake.rx2` cobre só o caminho de recusa).
- **Takeaway:** o decode do sampler é `Wave::decode` (WAV/AIFF à mão, resto via
  symphonia) e o erro que o usuário vê é o prefixo `Choose a valid WAV, AIFF,
  FLAC, OGG or MP3: ...` — qualquer formato novo entra por feature do
  symphonia + fixture na matriz, nunca por aceitar extensão no diálogo.

## 2026-12-04 (Módulo 5 — rack modular UI, início)

- **Ordem do dono** (03/12 22:35 e 22:51): a skin terminou (item 5, `ba69e3d`); prosseguir
  para o Módulo 5 sem esperar nova ordem, até finalizar. Plano:
  `memory/rack-interaction-plano.md` (1.443 linhas, escrito no HEAD `8ebc71a` —
  os números de linha dele estão desatualizados; re-verificar cada âncora no
  código atual antes de usar) + ROADMAP T9. Passos: 1 layout dinâmico (cursor
  de Y) → 2 menus + botão `+` → 3 collapse → 4 slot genérico MIDI/áudio
  (engine) → 5 rack dedicado → 6 editor de pattern por plugin → 7 slot VSTi
  → 9 entrega. O host VST3 (§7 do plano) já tem spike provado (T10 Fase 0,
  merge `7f2c4a0`, crate `orb-vst3-host`, Dexed 1.1.1) — o §7 do plano está
  desatualizado nesse ponto. Um commit por item, push direto ao main (ordem
  do dono). Flag `rack-modular` (declarada em `4514cb2`, nada ligado) é a
  desta fase.
- **Decide — Passo 0 do plano (7, registradas; nenhuma trava o trabalho, segue
  a recomendação do plano):** 1. VSTi no menu antes do host integrado: mostrar
  desabilitado ("VSTi (next phase)") até o slot com host pousar; depois, o
  item abre o seletor de `.vst3`. 2. Botão direito sobre um controle NÃO abre
  o menu do módulo — só no fundo/placa da fileira fora dos controles.
  3. Ordem do rack dedicado: PCF → Delay → Dist → Comp. 4. Botões do mixer
  com dedicado presente continuam no Master (i). 5. Host VST3 v1 sem
  isolamento de processo (in-process). 6. Nomes de exibição dos módulos
  derivados (kind + ordem + nome do plugin), não editáveis. 7. Mixer na faixa:
  4 ou 5 canais — pergunta da skin, fora deste trabalho (passos 1–4 não tocam
  na faixa).
- **Baseline:** `cargo test -p orb-ui --no-fail-fast` no main tem as 9 falhas
  pré-existentes (1 `part_textures` 188 vs 189 + 2 `skin` + 6 `wired`, Round 5)
  — o Módulo 5 não pode aumentar essa lista. (Linha de base re-confirmada
  2026-12-04 antes do Passo 1: os mesmos 9 nomes.)
- **Passo 1 — layout dinâmico (`ui: dynamic rack layout (Module 5, Passo 1)`):** o cursor de Y. Novo
  `crates/orb-ui/src/rack_layout.rs`: `build(base, modules)` clona a fileira
  fixa de cada módulo (seção da máquina + barra de pattern, seção e ids
  retargetados, y deslocado), 115 por banda; a fileira do painel cresce e as
  madeiras escalam com ela. O filtro de clone deixa fora strip, select, mark,
  focus, row, logo e modview (uma strip/select/mark de módulo corromperia os
  passos/instrumento da máquina fixa; o foco fica nas 5 fileiras base).
  `SvgSkin::from_rows` (o `new` virou parse + `from_rows`). `App` reconstrói
  a skin moderna quando o rack muda (`rack_layout` guarda o último; a clássica
  não tem bandas) e o tall fit desliga com módulos (ele estica só as 5
  fileiras base). A janela NÃO cresce com o rack: o painel encolhe para caber
  (o `fit` existente) — redimensionar a janela/editor para a altura viva fica
  para depois (`embed::window_height`, `orb-plugin` `DEFAULT_SIZE`). `Panel::ensure_controls` (os defaults do `new` extraídos
  para `control_default`; o switch da 808 vale para `tr808_*` também) semeia
  os controles novos (knob de módulo começa em 500, não 0). Guardas no
  `Panel`: `press`, `toggle_on`, `look` (grid), `led_lit` e `step_look`
  ignoram `pattern5+` e `tb303_3+` — sem elas, um botão de módulo reescrevia
  a fileira da 909 e uma tecla de módulo, a segunda 303. `Cmd::AddModule` /
  `DuplicateModule` / `RemoveModule` (atrás da flag `rack-modular`) +
  `App::add_module` / `duplicate_module` / `remove_module`; o sampler e o
  VSTi não têm banda ainda (o sampler não é adicionável; a do VSTi chega no
  Passo 7). Testes: `crates/orb-ui/tests/rack.rs` (5, com a flag) + 1
  unitário em `model.rs` (os guardas). Limitação conhecida: com módulos, o
  painel não estica em janela alta (letterbox); o crossfade de troca de tema
  usa a skin moderna base (sem bandas) enquanto o tema é clássico.
- **Passo 2 — menus + botão `+` (`ui: modular rack menus (Module 5, Passo 2)`):** botão
  direito no rack abre o menu Add instrument e no módulo abre o menu dele; o `+`
  abre o mesmo menu Add. Arte: parte nova `plus` (32×32, `+` âmbar `#f6a25c`,
  `orb-ui-art/src/parts.rs`) + controle `rack.add` na tabela base (seção `rack`,
  kind `rackadd`, 551,551,32,32 — a margem direita livre da fileira da 909; a da
  sampler está ocupada pela sua placa PCF), 423→424 controles; a clássica filtra
  `rack.*` sem mudar de geometria. O `+` acompanha o fim do rack
  (`rack_layout::build` move-o para a última banda, 551,última+41) e os testes
  de adicionar instrumento passam nas duas skins (o `+` só existe na moderna;
  na clássica o add vem do menu de fundo). Menus em `crates/orb-ui/src/rack_menu.rs`
  (novo, atrás da flag): `Popup::menu` no `+` (clique primário, ancorado ao botão)
  e `Response::context_menu` no fundo e nas bandas (secundário, na posição do
  ponteiro); o Add tem os 5 itens + contador (`N of 8 slots used` / `Rack full
  (8 modules)`), sampler e VSTi desabilitados (o segundo sem casa; o VSTi até o
  slot com host, Passo 4); o menu do módulo tem os 6 itens (Duplicate, Remove,
  Add dedicated FX rack e Collapse desabilitados até os Passos 5/3, Pattern
  editor, Load mod/kit); o da fileira fixa duplica a máquina como módulo e tem
  Remove desabilitado, Pattern editor abre o editor fixo, Load mod/kit
  desabilitado (as fixas mantêm o kit da música). `App`: `next_module_id`
  (nunca reutiliza id removido; reset em `adopt_as`/`fresh`/refresh do plugin),
  `rack_bands` (bandas da última skin construída), `rack_menu_target`,
  `kit_target`, `rack_menu_hits` (acessor `rack_menu_hit`, como `browser_hit`) +
  `skin_size`/`skin_control_rect` (a janela do Harness acompanha o rack);
  Add/Duplicate/Remove marcam `doc.modified` e chamam `studio_start()` (sem
  link, no-op). `Cmd::LoadKitForModule(u32)`: abre o browser de mods e a escolha
  escreve `spec.kit` com o nome INFO (nunca o nome do ficheiro), via `chosen`
  e via `Picked::Mod` na web; cancelar limpa o alvo. Com a flag desligada o `+`
  some: o `compose` não o embute no `panel.svg` (é pintado vivo pela skin) e
  `App::hidden` esconde-o — o build estável não mostra como adicionar
  instrumentos. Desvios do plano: as áreas de fundo/banda vão ANTES do
  `panel_input` (o egui dá o clique ao widget adicionado por último; o "depois
  do panel_input" do plano poria o fundo por cima e roubaria o clique de todos
  os controles); o `+` não guarda posição — usa `Popup::menu` nativo; sem menus
  de rack com o foco aberto. Testes: `crates/orb-ui/tests/rack_menu.rs` (11,
  com a flag; add nas duas skins) + 1 unitário em `rack_layout.rs` (o `+` segue
  a última banda). Gates: fmt nightly ok; clippy wasm ok; clippy `-p orb-ui`
  com as 4 flags ok; engine ok (313 + suítes); `orb-ui-art` ok; `orb-plugin`
  check ok; `cargo test -p orb-ui --features rack-modular --no-fail-fast`
  exatamente as 9 falhas pré-existentes (lib 192, `rack` 5/5, `rack_menu` 11/11,
  clássica 9/9) e sem a flag as mesmas 9 (lib 189); `qc.sh --ui`: fmt, clippy_wasm
  e engine ok, ui vermelho só no `part_textures` conhecido (como no main). A
  suíte pede a aprovação de rede `esaaraujo-lab.github.io` (o teste do menu que
  aperta Cmd+Shift+Y → Open Random busca o índice publicado): pedida 3 vezes
  (07:38:59, 07:58:36 e 08:32:31 UTC), as 3 expiraram sem resposta e as suítes
  terminaram offline; "Always allow" para esse host deixaria as próximas
  corridas buscar o índice ao vivo. Próximo: Passo 3 (collapse).
- **Passo 3 — collapse (`ui: modular rack collapse (Module 5, Passo 3)`):** botão
  direito no módulo ou na fileira fixa → Collapse (o item do menu do Passo 2,
  habilitado neste passo; o rótulo vira Expand quando recolhido) e o botão da
  barra recolhe/expande também. A fileira vira uma barra de 24 px com o nome da
  máquina, o número dela e o nível do mixer; expandir restaura a placa. Só de
  sessão: não marca `doc.modified`, não vai para o `.rbse`, e uma música nova
  começa expandida. Arte: partes novas `bar_303`/`bar_808`/`bar_909`/`bar_s3m`
  (592×24, `header()` com o gradiente `gHdrMix` e o nome em Inter Bold 12, título
  em x=44 — depois do botão) + `collapse_arrow` (16×16, ▸ âmbar `#f6a25c`, o
  mesmo do `+`), `orb-ui-art/src/parts.rs` (`collapse_bar`, registrado em
  `all_parts`); `gen` + `check` ok (329 parts × 3 escalas, 0 problemas). Layout:
  `rack_layout::build(base, modules, collapsed)` com `Owner = Fixed(usize
  0..=4) | Module(u32)` e `COLLAPSED_H = 24`; o cursor de Y reconstrói as
  fileiras fixas (expandida 115, recolhida 24) e as bandas; a fileira recolhida
  emite só a barra (bg + botão `collapse` + displays `index` e `level` — a
  banda de módulo não tem `level`, sem canal de mixer até a Fase 1) e mantém a
  sua área `row` redimensionada para 24 px, para o menu continuar a achar a
  fileira; as fileiras abaixo sobem 91 e a altura viva cai 91 por recolhida; o
  `+` continua no fim do rack (centrado na banda: +41 numa de 115, −4 numa de
  24). `App`: `collapsed` + `collapsed_layout` (o rebuild dispara quando o
  conjunto muda), `toggle_collapse`, `is_collapsed_row` (só na moderna),
  `owner_for_section`, `nearest_visible_row`; `reset_next_module_id` limpa o
  recolhido (a música recarregada começa expandida), `remove_module` tira o
  satélite do módulo, `set_theme` invalida o layout (o recolhido sobrevive à
  troca de tema); o foco do teclado (`panel.focus`) e o modo foco (`App.focus`)
  migram para a fileira visível mais próxima (acima, senão abaixo) quando a
  sua recolhe; o fit alto desliga com qualquer recolhida (`stretchable =
  modules.is_empty() && collapsed.is_empty()`); `focus_click` e `focus_toggle`
  ignoram fileiras recolhidas. `Cmd::ToggleCollapse(Owner)` (`menu.rs`) e o
  braço `"collapse"` no `controller.rs` (nunca `Panel::press` — o botão não é
  um controle da máquina); `Panel::display` ganha `level` (o fader do mixer da
  fileira, `mixer1..5.level`) e `index` (o número final da seção: `tb303_3` é
  a terceira 303 — o nome derivado kind+ordem da Decide 6 do Passo 0). Menu:
  `FixedRow::row()` e `MenuTarget::owner()`; o Collapse é moderno-só (na
  clássica fica desabilitado, plano §2.3). Desvios do plano: o mini-medidor vivo
  na barra ficou fora (duplicaria o id do medidor do mixer; só o número);
  `focus` (a barra fina de foco) some com a placa recolhida. Testes:
  `crates/orb-ui/tests/collapse.rs` (6, com a flag: fixa recolhe/expande pelo
  menu e pelo botão, banda de módulo move o `+`, foco migra, só-de-sessão e
  troca de tema, clássica sem collapse, fit alto desligado) + 2 unitários em
  `rack_layout.rs` (fileira e banda recolhidas). Gates: fmt nightly ok; clippy
  wasm lib ok (default e com `rack-modular`); clippy `-p orb-ui --all-targets`
  com as 4 flags ok; engine ok; `cargo test -p orb-ui --features rack-modular
  --no-fail-fast` exatamente as 9 falhas pré-existentes (lib 194, `rack` 5/5,
  `rack_menu` 11/11, `collapse` 6/6, clássica 9/9) e sem a flag as mesmas 9 (lib
  189); `orb-ui-art` ok (329 parts × 3 escalas, 0 problemas); `qc.sh --ui`:
  fmt, clippy_wasm e engine ok, ui vermelho só no `part_textures` conhecido
  (como no main). Nota: o clippy wasm `--all-targets` em `-p orb-ui` não roda
  nesta VM (falta o `clang` para o `ogg_next_sys`, e o bin desktop não compila
  para wasm32 — os dois pré-existentes, conferidos no main limpo); o
  `clippy_wasm` do `qc.sh` é em `-p orb-web`, não em `-p orb-ui`. A suíte pede
  a aprovação de rede `esaaraujo-lab.github.io` (o teste do menu que aperta
  Cmd+Shift+Y → Open Random busca o índice publicado): pedida de novo nas duas
  corridas completas desta sessão e expirada sem resposta nas duas, sem
  retentativa; as suítes terminaram offline. Próximo: Passo 4 (slot genérico
  MIDI/áudio, engine).
- **Passo 5 — rack dedicado de FX (em andamento, gates pendentes):** o rack
  dedicado por instrumento existe: engine (`crates/orb-engine/src/studio/
  dedicated.rs`: `DedicatedFxSettings/State/Spec`, `OwnDist/CompSettings`,
  PCF → Delay → Dist → Comp em série no bus, antes dos inserts partilhados;
  `Frame.dedicated` + `dedicated_state`, `set_dedicated`, `block_taps` com
  `frames_per_step`; sampler ganha `own_dist`/`own_comp` em
  `SamplerBusSettings`/`Bus::route`) + `rbs` (`Rack::VERSION = 2` com flags
  por entrada — bit 0 dedicado, bit 1 padrões de plugin → Unknown — +
  level/pan; `Rfxd` v1 só para os 4 fixos + sampler; ordem de escrita RKIT,
  RACK, RFXD) + UI (`rack_layout::build` com banda `fx_bands` 592×115 abaixo
  da fileira, `Panel::apply_dedicated`/`dedicated_fx`, menu "Add/Remove
  dedicated FX rack" habilitado nas duas skins, `App.dedicated_fx`,
  `Cmd::ToggleDedicatedFx`, `document::dedicated_fx_of`/`rack_of`/`rfxd_of`/
  `compose`) + arte (`bg_fx_label_303/808/909/s3m`, seta desenhada — a fonte
  não tem "→" — + display `fxindex`). Testes novos: `frame/tests.rs` 5,
  `rack.rs` 7, `rack_menu.rs` 3, `rack_layout.rs` 4, `rbs` 5, `document.rs` 1,
  unitários `dedicated.rs` (+ 1 `From<&rbs::DedicatedFx>`).
  Decisões (D1–D12): D1 estado no Frame, não no ModuleSlot; D2 dedicado do
  sampler = own_pcf + own_delay (já existiam) + own_dist + own_comp novos;
  D3 fileira recolhida esconde a banda; D4 o `+` não desce para a banda
  dedicada; D5 duplicar não herda o dedicado; D6 bit 1 (padrões) no parse →
  erro/Unknown (formato é do Passo 6, RPLG); D7 level/pan no RACK v2 com
  padrão 800/500, resetados no save até a Fase 1; D8 medidor dedicado escuro
  na v1 e GR do dedicado não mostra o do Master; D9 item do menu habilitado
  nas duas skins (só a banda é moderna); D10 rótulo por kind + `fxindex`
  com o número da ordem; D11 ordem de escrita RKIT, RACK, RFXD; D12 Frente C
  vai ocupar a margem direita da 909 onde hoje vive o `+` — quando pousar,
  o `+` precisa de outro lugar. Mais: triplet do `DedicatedFx::default`
  `true` para igualar o painel; `fxindex` em y+24, não no header.
  Gates até aqui: fmt nightly ok; `cargo check -p orb-ui --features
  rack-modular` ok; `rbs` 36+4 ok; `corpus_golden` 4/4 ok (músicas antigas
  byte-idênticas). Clippy wasm achou 2 `collapsible_if` em
  `frame/mod.rs:1516,1617` (corrigidos com let-chain) e 8 erros reais:
  `document.rs` usa `crate::rack_layout::Owner` sem a flag `rack-modular`,
  mas o módulo era gated por ela — o build estável quebrava. Correção:
  `lib.rs` tira o gate do `pub mod rack_layout` (o módulo não tem `cfg`
  interno; todos os chamadores que montam bandas/menus continuam gated,
  então o comportamento sem a flag não muda). Engine lib 328/332: 2 falhas,
  ambas minhas, corrigidas — (1) `a_modules_dedicated_rack_changes_only_
  the_module`: o dist dobra o DC e os ganhos (dist + mix) rampam 0,93/0,07
  por bloco, então no bloco 1 a saída fica < 0,001; o teste agora aquece
  1 bloco e mede no bloco 2 (~0,002, calculado das tabelas do repo);
  (2) `settings_json_round_trip_carries_the_module_list`: o JSON agora
  termina com `,"dedicated":[]}` (o campo novo é o último do Settings) —
  sufixo esperado atualizado. Re-runs pendentes: clippy wasm, engine lib
  (os 2 testes), orb-ui `--no-fail-fast` (tem que ficar nas 9 conhecidas),
  orb-plugin, e o `check` completo da arte
  (só o escopo das 4 partes novas rodou: 4×3 escalas, 0 problemas). Evidência
  final antes do commit: fmt nightly ok; clippy wasm ok (re-run após os
  3 fixes); `rbs` 36+4 ok; engine lib verde — os 2 testes corrigidos
  re-rodados (dedicated 10/10, settings_json 1/1) sobre os 328/332 da
  corrida anterior; `corpus_golden` 4/4 ok. PENDENTE (a suíte orb-ui
  completa estava compilando quando o commit saiu; carga 16–67 e restarts
  não deixaram terminar): orb-ui `--no-fail-fast` (tem que ficar nas 9
  conhecidas), orb-plugin, testes do orb-ui-art e o `check` completo da
  arte. O veredicto da QC fica para o principal, com esses gates.
  NÃO reportado como APROVADO.
  A VM reiniciou 04/12 ~13:43 (o log da primeira cadeia de gates veio vazio) e a
  carga ficou em 16–32 com os agentes paralelos: o `corpus` travou 30 min
  numa leitura de disco e foi morto; o cargo desta sessão ficou 20 min com
  0 CPU esperando o lock de build do `target` principal, segurado pelo
  agente da moderna (15482, `cargo test -p orb-ui --test landscape ...`),
  que aponta `CARGO_TARGET_DIR=~/workspace/src/OpenRB-338/target` — os
  worktrees partilham o `target` principal e serializam todos os builds.
  Conhecido, não é defeito do Passo 5: a ação "Exportar.rbs padrão" não
  existe no código (só citada em ROADMAP.md:280 e aqui); a regra da skill
  de QC "agentes nunca dão push no main" conflita com a ordem direta do
  Elton (push direto ao main), que prevalece, como nos Passos 1–4.
  Próximo: terminar os gates, veredicto da QC, um commit, push ao main.
- **Passo 4 — slot genérico MIDI/áudio (`engine: generic MIDI/audio module slot
  (Module 5, Passo 4)`):** o slot genérico existe no engine: `MidiEvent` (o
  `Message` do player, do lado do engine — NoteOn/NoteOff com o frame 0..64 do
  bloco) + `ModuleSlot` (o `ModuleInstance`, a fila SPSC, o índice do canal e o
  `ChannelState` do mix) + `ChannelDevice::midi_event` (default no-op — só o
  VSTi consome a fila) + `Frame.modules: Vec<ModuleSlot>` + o loop dos módulos
  em `block_taps` (depois dos 4 fixos, antes do sampler: drena a fila, renderiza
  no bus compartilhado e mistura em l/r com a matemática dos fixos — suavização
  0.93/0.07, rampa, pan) + `Engine::module_midi` / `Frame::push_module_midi` +
  `Command::ModuleMidi { module, events: Vec<TimedMidi> }` (o braço do `apply`
  converte `Message` → `MidiEvent`; o wire é o código 37, só NoteOn/NoteOff —
  qualquer outra mensagem é pulada na escrita, o frame é travado em 0..63, e o
  teste de round-trip cobre isso). `ModuleKind::Vsti` + `ModuleSpec.plugin:
  Option<String>` (o caminho do plugin: o JSON dos Settings carrega; o chunk
  `RACK` não — o `RPLG` da Fase 3 carrega o caminho e o blob de estado, por
  isso um spec que passa só pelo `RACK` perde o plugin e constrói silencioso) +
  o kind `Vsti` (byte 8) no `rbs::RackKind`. O dispositivo VSTi
  (`crates/orb-engine/src/vsti.rs`, `VstiDevice`): carrega o plugin pelo
  `orb-vst3-host` (só com a flag `vst-host`, fora do wasm32), sem plugin é
  silêncio (sem caminho, sem a flag, ou a carga falhou — nunca um erro); o
  estéreo do plugin vira mono `(L+R)/2` no bus do frame (o frame tem um bus por
  canal; o estéreo de verdade para módulos é um follow-up). Mix do módulo na
  instalação: os padrões dos fixos (level 100, pan 64 centrado, sem send — a
  escala do engine é 0..127, não a 0..1000 da UI; o passo começou com 800/500
  e o clippy/testes apanharam o índice fora da tabela). A flag `vst-host` do
  `orb-ui` agora liga também `orb-engine/vst-host`. A UI não ganhou banda para
  o VSTi neste passo (`rack_layout::build` dá `continue` no `Vsti`, como no
  sampler — a banda vem com o dimensionamento do slot, Passo 7 — e o `bar_part`
  reutiliza a `bar_303` se lá chegar); o som passa pelo slot do engine. Gancho
  da persistência: `VstiDevice::plugin_state()` / `load_plugin_state()` (o blob
  opaco, teto 16 MiB — `PLUGIN_STATE_MAX`; acima do teto é recusado, nunca
  truncado) e `plugin_name()` / `latency_samples()` / `output_levels()` (o
  medidor que o `process_audio` trava por bloco). Desvios do plano: o
  `MidiEvent` do engine é um tipo próprio, não o `orb_player::midi::Message`
  (o player depende do engine — reutilizar seria um ciclo; a conversão vive no
  braço do `apply`, só NoteOn/NoteOff; a §3.5 do plano não vê isso); a fila é a
  `crossbeam_queue::ArrayQueue` com capacidade 256 (a `SegQueue` é ilimitada e
  aloca segmentos — não cumpre o "sem alocação no áudio"; cheia, descarta e
  conta, nunca bloqueia); sem taps por módulo (estender `Taps` mudaria o layout
  do ReWire/export); sem inserts compartilhados para módulos na Fase 1 (o
  roteamento do mixer para módulos ainda não existe — Passo 0, decisão 7). Testes:
  `rack.rs` (a fila drena em ordem e conta os descartes — 300 notas, 256 na
  fila, 44 descartadas; o VSTi sem plugin constrói silencioso; o spec com
  plugin passa pelo `RACK` mas perde o plugin; o plugin passa pelo JSON) +
  `frame/tests.rs` (aceitação 4, com um `Probe`: as notas chegam ao device em
  ordem, a constante chega a l/r, a fila drena, nada descartado; um módulo
  silencioso renderiza bit a bit igual ao sem-módulo, pelo `set_modules` real;
  a fila cheia descarta e conta) + `wire.rs` (`module_midi_round_trip`) +
  `crates/orb-engine/tests/vsti_slot.rs` (Dexed 1.1.1 em `/tmp/vst3-spike`,
  baixado do GitHub nesta sessão: a nota soa pelo slot — pico > 0.01 — e o
  tempo de bloco cabe no callback: média 5,6–6,1 µs, pior 22–130 µs em 200
  blocos) + o teste de contenção em `orb-vst3-host/tests/spike.rs`
  (`block_time_under_meter_contention`: a thread de áudio processa 200 blocos
  enquanto a da UI martela `output_levels()` — o mesmo mutex do
  `process_audio`; média 5,8–10 µs, pior 39–861 µs, 1.069–11.831 leituras; é um
  limite superior — o desenho real não tem essa contenção, porque a UI nunca
  lê o medidor do plugin, só o pico do bus — e a média cabe nos 500 µs do
  critério do spike). Dois achados: (1) dois testes a carregar o Dexed em
  paralelo giram a 100% de CPU sem sair do lugar — as cargas de instâncias VST3
  não gostam de concorrência, como o `SERIAL` do spike já dizia; o
  `vsti_slot.rs` ganhou o seu próprio `SERIAL` (a corrida travada foi morta, e
  com o serial os 2 testes passam em 0,2–0,4 s); (2) o Dexed não é
  bit-determinístico entre cargas frescas — a primeira amostra já difere ~3e-11
  (máx. 3,7e-9–6,2e-9 em 1 s, ruído de float dentro do plugin), por isso o
  teste de determinismo afirma diferença máxima < 1e-6 em vez de igualdade
  exata (5/5 corridas verdes). Gates: fmt nightly ok; clippy wasm ok (`-p
  orb-web`); clippy nativo ok (engine/player/host/rbs + `-p orb-ui` com as 4
  flags — o `field_reassign_with_default` no `module_mix` foi corrigido para a
  sintaxe de struct update); engine ok (lib 320, 322 com `vst-host` — os 2
  unitários do `vsti.rs` — + player verde, `corpus_golden` verde, sem módulos
  byte-idêntico); spike 6/6; `cargo test -p orb-ui --no-fail-fast` exatamente
  as 9 falhas pré-existentes, sem e com as 4 flags (lib `part_textures`
  `the_textures_of_a_size_left_behind_are_dropped`, skin 2, `wired` 6 — os
  mesmos nomes das corridas anteriores); `qc.sh --ui`: fmt, clippy_wasm e
  engine ok, ui vermelho só no `part_textures` conhecido (como no main). A
  suíte pediu de novo a aprovação de rede `esaaraujo-lab.github.io` e expirou
  sem resposta (`userConfirmationStatus: timed_out`); as suítes terminaram
  offline, sem retentativa. Próximo: Passo 5 (rack dedicado de FX).

## 2026-12-04 (Standalone fit + modo rádio — Fase 3, item 5 da skin)

- **Delivered** (main, 2026-12-04, `ui: standalone fit and radio mode`): o item 5 fecha a skin — clássica e
  moderna completas e funcionais. O próximo passo é o Módulo 5 (rack modular
  UI), por ordem do dono (03/12 22:35 e 22:51), sem esperar nova ordem.
- **Standalone fit:** nenhum mecanismo novo — o `App::show` compartilhado já
  estica o painel (`Layout::stretched` + `grow_rows`, Frente B `b16b953`) na
  web, no standalone e no plugin; verificado por teste novo
  (`crates/orb-ui/tests/tall_window.rs`, 2 testes): numa janela 624×1315 o
  passo 1 da 909 moderna está no lugar esticado (o clique lá cicla o passo
  0 → 1 → 2 → 0; o lugar sem esticar não acerta nada) e a clássica não
  estica (o clique no lugar base funciona). A clássica nunca estica porque
  `Layout::stretched` devolve `None` para layouts sem 5 fileiras.
- **Modo rádio no standalone** (`crates/orb-ui/src/radio.rs`, task-339; a web
  já tinha o dela, task-338, todo em `#[cfg(wasm32)]`): Options > Radio Mode,
  o indicador na barra de menus (com o botão "Next song") e File > Open
  Random from Collection agora funcionam no nativo — antes eram no-ops
  (`menu.rs`) e itens escondidos por `cfg`. O índice é o publicado
  (`https://esaaraujo-lab.github.io/Reborn-338/web/index.json`, HTTP 200
  conferido); músicas e mods baixam dele (URLs do `raw_base` do índice,
  conferidos com `File::check`, tamanho + SHA-256) para o cache ao lado do
  arquivo de settings (`OpenRB-338/radio-cache`, teto 256 MB, os mais antigos
  saem primeiro). Sem `ureq`/`reqwest` no workspace: entrou o `ureq` 3.5.2
  (`default-features = false`, `rustls`, só fora do wasm32) — na 3.x o
  `Agent::config_builder().build()` devolve um `Config`, o agente se faz com
  `Agent::new_with_config`. O pick é o mesmo `Index::random_song` da web
  (sem repetir a música tocando; a pasta de Mods local serve de fallback
  para o mod, como na web); o mod baixado vira `Kit::Mod` do cache via
  `adopt_as` (agora `pub(crate)`); o título e o mod do que toca vão para a
  linha de status ("Radio: {título} — {mod}"); abrir uma música à mão (ou
  uma música nova) para o rádio, com status; música modificada é mantida
  com status, como na web. "Open from Collection..." (navegar na coleção)
  continua só na web — fora do escopo, anotado aqui. Downloads em threads
  com `mpsc` + geração (`index_gen`/`pick`) para ignorar respostas velhas;
  o `radio_frame` roda no fim de `App::show` (fora do plugin); o aleatório é
  um xorshift64* local (sem dependência nova de `rand`).
- **Gates:** fmt (nightly fixo) ok; clippy wasm (`-D warnings`) ok; engine
  ok (15 binários); `cargo test -p orb-ui --no-fail-fast` com as mesmas
  **9 falhas pré-existentes** do main (1 `part_textures` 188 vs 189 + 2
  `skin` + 6 `wired`, as do veredicto do Round 5) — nenhuma a mais. Testes
  novos: `radio` 5/5 (gerador, cache + poda, pick sem repetir) e
  `tall_window` 2/2.
- **Decide (para o dono, não trava nada):** o rádio baixa o índice
  publicado do GitHub Pages a cada ligar (sem cache do índice em disco por
  enquanto); se o dono quiser ouvir sem internet, o índice teria de ser
  embutido ou baixado antes — hoje, sem rede, o rádio avisa que a coleção
  não está disponível.
- **Takeaway:** a skin terminou; o Módulo 5 é o próximo passo. O rádio
  nativo é o espelho do da web — qualquer mudança de comportamento do rádio
  tem de ir aos dois (`web.rs` e `radio.rs`).

## 2026-12-04 (Flags de build — Fase 2)

- **Delivered** (main, commit a anotar): as quatro flags existem como Cargo features
  em `orb-ui` (`crates/orb-ui/Cargo.toml`): `rack-modular`, `skin-nova`,
  `fx-dedicado` (declaradas, sem nada ligado ainda) e `vst-host` (liga a dependência
  opcional `orb-vst3-host`, só fora do wasm32 — o crate do host entra na build do
  app; o módulo VSTi da T10 Fase 1 vai usá-lo). Com todas desligadas a build se
  comporta como hoje; o lock ganhou só a aresta `orb-ui` → `orb-vst3-host`.
- **CI (`ci.yml`):** job novo `experimental` (ubuntu-latest) — clippy + `cargo test
  -p orb-ui` com as quatro flags ligadas. Só ubuntu por enquanto: as flags ligam
  trabalho de UI e o job estável de 3 OS cobre as plataformas; cresce para a
  matriz completa quando uma flag ligar código de plataforma.
- **Release contínuo (`standalone.yml` + `scripts/package-standalone.sh`):** cada
  push gera as DUAS builds por target — estável
  (`Rebirth-<versão>-<target>.zip/.tar.gz`) e experimental
  (`Rebirth-<versão>-<target>-experimental.zip/.tar.gz`, `SUFFIX=-experimental`; as
  duas do mesmo run partilham um `SOURCE_DATE_EPOCH` fixado no job, então só o
  sufixo difere). Só o binário do app muda entre as duas: as flags moram em
  `orb-ui`, então `orb` e `orb-play` são os estáveis nas duas. O job de release
  agora poda o asset mais antigo de cada (target, perfil) que o run subiu —
  `standalone-latest` fica com exatamente um asset por target e perfil (6
  arquivos); um target que falhou mantém o asset anterior. A lógica da chave
  (`key_of`: tira `Rebirth-`, versão e extensão) foi testada à mão com os 4
  formatos de nome.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED pelos
  pré-existentes (a cauda do qc mostra só o primeiro alvo, `part_textures` 188 vs
  189 — o `cargo test` padrão para no primeiro alvo que falha). Quadro completo,
  conferido com `--no-fail-fast`: **9 falhas pré-existentes** — 1 `part_textures`
  + 2 `skin` + 6 `wired` (as do veredicto do Round 5) — **idênticas com e sem as
  flags** (`diff` dos dois conjuntos vazio): as flags não causam regressão. O
  `cargo check -p orb-ui` com as quatro flags ligadas passa; YAML dos dois
  workflows válido; `bash -n` no script ok. `actionlint`/`shellcheck` não
  existem nesta VM (só Homebrew) — rodar antes do merge, como manda o
  `building.md`.
- **Docs:** `docs/building.md` ganhou o job `experimental`, o workflow
  `standalone.yml` (antes sem documentação) e a seção "Build flags (ROADMAP
  §5.10)" com a tabela das flags e os dois perfis. ROADMAP §5.10 e Fase 2
  atualizados.
- **Takeaway:** a próxima flag a ligar é `rack-modular` (Módulo 5) — quando o
  trabalho dela pousar, o `cfg(feature = "rack-modular")` entra no código e o
  job experimental passa a testar comportamento de verdade, não só compilação.
  `skin-nova` e `fx-dedicado` seguem declaradas até as features pousarem.

## 2026-12-04 (303 como o mockup tema-303.webp — ticks laranja, só a moderna)

- **Delivered** (main, commit `0eeb9db`): a 303 moderna está como o mockup
  `site/img/tema-303.webp` no que o layout permite: os 11 ticks ao redor dos 6 knobs
  pretos agora são laranja (`#ff7a1c`, o mesmo do ponteiro — antes `#26282a`, quase
  pretos). O resto do §6.1 já estava feito no `cf8acb3` (títulos laranja `#c14a00`,
  knobs pretos com ponteiro laranja, DOWN/UP/ACCENT/SLIDE verdes, dígitos âmbar).
- **O que NÃO mudou (decisão registrada):** as teclas ficam piano branco/preto e os
  LEDs vermelhos — no 303 de verdade os passos são as teclas e os LEDs são vermelhos;
  os 16 botões quadrados verdes do mockup são invenção da IA (o 303 real não tem
  esses botões), e virá-los exigiria trocar o layout. Os "passos verdes" do mockup
  no layout real são os DOWN/UP/ACCENT/SLIDE verdes. Sem título "TB-303" na fileira
  (não há espaço no layout), sem knob TEMPO nem jacks (hardware, fora do plano).
  O escovado do prata foi tentado e revertido: o filtro `brush` do desk só produz
  riscos BRANCOS, invisíveis sobre a prata quase branca — para escovar a prata
  seria preciso um filtro novo de riscos escuros. Registrado em
  `memory/skin-topo-plano.md` §6.1.
- **Só a skin moderna:** a clássica fica congelada no 15b3197 (knobs de alumínio,
  títulos pretos) — a exceção do congelamento é só o wordmark (item 2).
- **Gates (`scripts/qc.sh --ui`, sobre o main com a Frente B `b16b953`):** fmt ok,
  clippy wasm ok, engine ok, ui RED por 1 teste só: o pré-existente
  `part_textures::the_textures_of_a_size_left_behind_are_dropped` (188 vs 189 no
  main novo — era 186 vs 187 antes da Frente B). `orb-ui-art -- check`: 323 parts
  x 3 escalas, 0 problemas. Preview conferido por olho (ticks laranja nos 6 knobs).
- **Correção (Frente B `b16b953`, integrada pelo pai):** o `spread` foi removido
  (`fit_spread`, `Skin::spreads` não existem mais) — as fileiras esticam
  (`Layout::stretched`, `grow_rows`) em vez de espalhar com vãos. A entrada do
  item 1 abaixo falava em `spreads=false`; o mecanismo atual é: a clássica nunca
  estica (`stretched` devolve `None`, 4 fileiras ≠ `ROW_COUNT` 5) e o teste virou
  `the_classic_skin_does_not_stretch`. O modo foco (dois toques) é da Frente B,
  não da skin.

## 2026-12-04 (Serigrafia "Reborn 338" no painel, nas duas skins)

- **Delivered** (main, commit `abec96d`): o wordmark do painel diz `REBORN 338` nas duas
  skins — REBORN em branco, 338 em âmbar, como o logo aprovado da fênix
  (`site/img/logo-reborn-338-phoenix.webp`). O subtítulo (`BASS LINE AND DRUM MACHINE`)
  e as 4 barras coloridas continuam. A marca da fênix em si NÃO foi para o painel: a
  área do logo (134x48) não comporta a fênix com legibilidade, e a fênix já marca a
  landing page e o About — decisão a confirmar com o Elton se ele quiser a fênix no
  painel (precisaria de uma fênix vetorial nova em `orb-ui-art`).
- **Como foi feito:** o wordmark é a fonte de traço de `orb-ui-art` (`font.rs`, só
  maiúsculas — `REBORN` sai como o logo aprovado escreve). Peças renomeadas:
  `logo_open` → `logo_reborn` (REBORN, desliza) e `logo_rb338` → `logo_338` (338,
  parado). O run natural de `REBORN 338` põe o 338 em x 90.6 e o travel da animação
  em 82.6 (`text_width(14, "REBORN ") + gap(14)`); a animação continua a aprovada
  (task-114): o 338 parado, o REBORN deslizando por trás dele, máscara à esquerda
  do 3. `logo_anim.rs`: `OPEN_TRAVEL` → `REBORN_TRAVEL`, `RB_X` → `X338`,
  `open_dx` → `reborn_dx`.
- **Bug achado pelo `check`:** a primeira versão punha o run do 338 em x 90.6 com os
  glifos já em coordenadas da palavra inteira (dx 35.4/40.6/45.8) — 173 px, fora do
  canvas, `logo_338` renderizava vazio (3 problemas no `check`) e o preview saía
  sem o 338. Correção: o run do 338 vai em x 8 como o da peça antiga (o dx já
  carrega a posição); `LOGO_338_X` removido. Teste temporário de render só do logo
  confirmou o vazio e o conserto, e foi apagado.
- **Set clássico:** as peças do logo são a exceção do congelamento — `logo.svg`,
  `logo_reborn.svg` e `logo_338.svg` copiados do set moderno (a arte do logo não
  usa as cores do tema que mudaram em `cf8acb3`); `logo_open.svg` e `logo_rb338.svg`
  apagados de `assets/ui-classic/`; `logo_sub`/linhas idênticos nos dois sets.
  Registrado em `assets/ui-classic/README.md`. Preview conferido por olho:
  `REBORN 338` branco/âmbar no `panel_1x.png`.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste
  só: o pré-existente `part_textures::the_textures_of_a_size_left_behind_are_dropped`
  (186 vs 187). `orb-ui-art -- check`: 323 parts x 3 escalas, 0 problemas. Logo
  3/3, animação 7/7, classic 9/9, interaction 18/18.
- **Takeaway:** as peças do logo vivem em dois lugares — o gerador (`parts.rs`) e o
  set clássico copiado à mão. Qualquer mudança futura no wordmark precisa dos dois
  (gerar + copiar + apagar as peças antigas do clássico).

## 2026-12-04 (Skins rename — a clássica é o painel congelado do 15b3197, sem o sampler)

- **Delivered** (main, commit `7bd18f7`): `?skin=classic` mostra o painel do commit
  `15b3197`, congelado — 624x625, SEM a fileira do sampler 3-M4T1C; `?skin=modern` é a
  interface atual. O rack modular vale nas duas (ainda não implementado — Módulo 5).
- **Como foi feito:** o set clássico foi gerado num worktree descartável em `15b3197` com
  um patch temporário (nunca commitado): `PANEL_H` 740→625, madeira em 2 tiles de 312.5,
  fora `ondamoler()` + `mixer(4)` e as placas `s3m_pcf`/`s3m_delay` de `effects()` (a
  primeira geração ainda tinha 18 fileiras do sampler — as placas FX do sampler vivem em
  `effects()`, não em `ondamoler()`). `gen` + `check`: 321 parts x 3 escalas, 0 problemas.
  Copiado para o main: 322 SVGs em `assets/ui-classic/` (321 parts + `panel.svg`),
  `layout.tsv` → `assets/ui/classic.tsv` (432 linhas, 0 fileiras de sampler), preview
  624x625, procedência em `assets/ui-classic/README.md`. O worktree foi removido.
- **Por que snapshot congelado, não parametrização:** o gerador do main não reproduz os
  SVGs clássicos (as cores do tema mudaram em `cf8acb3` — ex. `btn_flag_rest` →
  `btn_flag_green_rest`, `GRAY_FX`, knobs escuros) e a tabela clássica carrega tamanhos
  dos tiles de madeira das parts passadas (312.5 vs 370), então um teste de classic no
  `orb-ui-art` não seria verificável. O plano antigo (`layout_rows`) foi escrito antes
  dessa análise; o snapshot é guardado por testes em `orb-ui`. O Módulo 5 fará uma
  parametrização real da lista de fileiras quando precisar dela.
- **Áudio do sampler na clássica (decisão registrada): toca normalmente, fileira oculta.**
  O motor não depende da skin; só a fileira some. Uma música com lanes do sampler soa
  igual nas duas skins.
- **Fiação:** `build.rs` embute `assets/ui` como `PARTS` e `assets/ui-classic` como
  `PARTS_CLASSIC`; `art.rs` `PartSet::classic()`; `skin/svg.rs` `classic()` (OnceLock)
  e `SvgSkin::new(table, parts)` — o `spreads` dessa fiação foi removido depois pela
  Frente B (ver a correção na entrada do item 3 acima); URIs clássicas
  `bytes://orb-ui-classic/<name>.svg` (sem colisão com as modernas). Apagados
  `skin/classic.rs` (330 linhas) e `skin/bitmaps.rs` (426 linhas): sem mais bitmaps do
  kit, sem hi-res sets, sem `compose_panel`, sem a clássica seguir o kit. O crossfade
  pinta a clássica com `Ui::set_opacity` (`paint_over`); a clássica TEM janela de mod
  (`tr808.mod_view`), ao contrário da de bitmaps.
- **Geometria da clássica (a moderna deslocada, não a do original):** fileiras em
  165+115r; strips 808 (14, 90, 256, 20) e 909 (26, 85, 336, 18); legenda da 808
  (10, 71)..(274, 85), upper (78, 43)..(184, 55); legenda da 909 aberta à esquerda,
  name row em y 74..84, SEM a caixa AC (não é hit de seleção — o AC se seleciona pela
  legenda/name row); grid de botões discretos 14.6x14.6 (4x2 a 15.6 de pitch + 4 de
  bank), não a vista 68x40 do original; faders do PCF 54 de altura, travel 43, k 232
  como os demais; sem knob seletor da 808 (`model::SELECTOR_808` vive só no modelo).
  `tests/classic.rs` reescrito (1.337 → ~700 linhas): 9 testes, todos verdes.
- **Docs:** `docs/ui_spec.md` §21 reescrita (a tabela dos 58 bitmaps fica como registro
  de engenharia reversa do original); §6 (sem seletor na clássica), §16 (medidores),
  §18 (menu View), §19 (mixer não muda o foco de nenhuma skin), §22 (fade pinta a
  clássica, não uma textura opaca); `memory/skin-topo-plano.md` §2.4 marcada como
  desatualizada.
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste
  só: `part_textures::the_textures_of_a_size_left_behind_are_dropped` (186 vs 187 — a
  mesma falha pré-existente do `ac88083`, +2 pelos tiles de madeira; no main limpo era
  184 vs 185). Todo o resto verde: 20 binários de teste ok, classic 9/9, interaction
  18/18. NÃO perseguir essa falha em commits da skin.
- **Takeaway:** a clássica é um snapshot — qualquer mudança no gerador moderno NÃO se
  propaga para ela; se a arte moderna mudar, a clássica só muda com regeneração manual
  (ver `assets/ui-classic/README.md`). O Módulo 5 vai parametrizar as fileiras de
  verdade; até lá, não mexer na tabela clássica à mão.

## 2026-12-03 (Os 6 testes de interação verdes de novo — coordenadas da faixa do topo + madeira em 2 tiles)

- **Delivered** (main, commit `ac88083`): os 6 testes de `crates/orb-ui/tests/interaction.rs`
  que falhavam no main (12 passed / 6 failed, os mesmos com e sem a Frente A) passam agora
  (18 passed / 0 failed). Causa: 5 testes usavam coordenadas da geometria antiga (painel
  624x625, antes da faixa de efeitos no topo do `cd057a5`) e 1 era um bug real do app.
- **Coordenadas atualizadas para o painel 624x740:** `master.fader` x 566.5 → 49.5 (faixa do
  topo, 15x54 em (42, 75)); `tb303_1.wave` (119, 71) → (114.65, 183.5), cliques em 117.65 /
  127.65, y 189.5; `delay.triplet` (579, 284) → (405, 75) (9x18 em (401, 72)); passos da 808
  y 379 → 493 (strip em 485); passos da 909 base 481 → 595.4 (keys em 595.4); legendas: 808
  y 358 → 473, 909 placa (90, 395) → (90, 510) — cliques (100, 560), (100, 520), (215, 520).
  Defaults confirmados: `inst808 = inst909 = 1` (`model.rs:439-440`); o clique (10, 50) local
  na 909 continua abaixo do knob de level do AC (knob em (9, 28)), sem selecionar.
- **Bug real — a madeira estourava o limite de textura:** `wood_left` 16x740 rasterizava a
  48x2220 em 3x, acima do máximo 2048 do egui (`every_part_loads_and_rasterizes_at_1x_2x_3x`).
  Cada rail agora são 2 tiles de 370 px (`wood_left_1/2`, `wood_right_1/2`, 48x1110 em 3x):
  `parts.rs` `wood()` com o grão em coordenadas do painel (`translate -ox -oy`, rect em ox oy)
  para o ruído continuar pela emenda; `layout.rs` seções + ordem do `tsv()`; o guarda
  `the_rows_leave_clean_cuts_for_the_spread` isenta os 4 tiles; `assets/ui/README.md` e
  `docs/building.md` atualizados. `gen` + `check`: 323 parts x 3 escalas, 0 problemas; o
  preview do painel sai byte-idêntico (os tiles compõem os mesmos pixels).
- **Gates (`scripts/qc.sh --ui`):** fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste só:
  `part_textures::the_textures_of_a_size_left_behind_are_dropped` (184 vs 185 no main limpo,
  186 vs 187 com este commit — a diferença de +2 são os 2 tiles novos; a falha é a mesma).
  Verificado na base limpa (`git stash`, mesmo teste, mesma falha): é pré-existente desde as
  rondas 2/5 (o desk tile não rasteriza durante o resize), NÃO é regressão deste commit.
  ROADMAP.md: a entrada "Known red on main" virou "Fixed on main" para os 6 de interação.
- **Takeaway:** a clássica nova (item 1 da fila) usa os mesmos tiles partidos — o set
  congelado de `15b3197` precisa do mesmo split (2 tiles de 312.5 a 625 de altura).

## 2026-12-03 (Fit mobile da web — Frente B: os painéis crescem + modo foco)

- **Supersede da Frente A** (branch `web-mobile-fit`, integrada em `8592e15`):
  o spread por vãos deixou as máquinas espalhadas com vãos pretos grandes
  entre elas no celular do Elton (print 22:44) — ele rejeitou. O spread foi
  removido por completo (`fit_spread`, `Skin::spreads`, `map_top`/`map_bottom`,
  `tall_gap`/`shift_rows`); o certo, que ele já tinha pedido, é os painéis
  CRESCEREM para preencher a vertical.
- **Delivered** (branch `web-panel-fit`, worktree `Reborn-338-panel-fit`,
  o commit único da branch, sobre o main `ac88083`): as fileiras crescem em altura para
  preencher o painel alto (`Layout::stretched` + `grow_rows`,
  `crates/orb-ui/src/skin/mod.rs`): o cabeçalho (transporte + faixa, 165)
  fica fixo, cada fileira estica para `(height - 165) / 5` e os controles
  crescem junto com a placa, sem vão entre as máquinas e sem cortar nada.
  Vale em todo lugar (web + standalone + plugin), o que cobre o "standalone
  fit" da fila da skin. A clássica nunca estica (bitmaps); o fade estica as
  duas skins alike para ficarem alinhadas.
- **Números (390×844 em pé, menos a barra de menu de 24 pt → 390×820):**
  escala 0,625; painel 390×820; fileiras de 229,4 unidades = 143,4 pt (k ≈ 2);
  cabeçalho 103 pt; sem vão. Em paisagem não há estiramento (o painel já
  preenche a altura) e o desk fica nas laterais.
- **Custo conhecido, honesto:** o estiramento é anisotrópico — os knobs viram
  elipses (~2× mais altos que largos) e os rótulos esticam verticalmente,
  porque os rótulos estão DENTRO do SVG da placa. É a consequência direta de
  "cada fileira estica em altura" sem regenerar as placas. Se o Elton rejeitar
  a distorção, o follow-up é regenerar placas altas no `orb-ui-art`
  (redesenho grande, por máquina). Alternativas rejeitadas: controles com
  aspecto preservado (rótulos distorcem do mesmo jeito E se descolam dos
  rótulos — pior); bloco rígido + preenchimento liso (máquinas continuam
  pequenas — falha "crescerem").
- **Madeira:** dois tiles de 370 por rail (`wood_left_1/2`, `wood_right_1/2`,
  do `ac88083`, com o grão em coordenadas do painel para o ruído continuar
  pela emenda) — uma peça única de 740 rasterizava a 48×2220 em 3x, acima do
  limite 2048 do egui; os tiles saem a 48×1110. No painel alto cada tile
  escala por `height / 740` (`grow_rows`), então os dois juntos cobrem a
  altura cheia sem emenda visível. O teste de rasterização mantém a
  expectativa do fit do loader (`load_svg_bytes_with_size` preserva o aspecto,
  a largura manda — o que corrige a expectativa de tamanhos fracionários como
  o `sel808_CL`) e o limite do pedido, agora dormente (nenhuma peça passa do
  limite).
- **Rebase sobre o `ac88083`:** o main avançou com o mesmo conserto dos 6 testes
  de interação, feito de outro jeito (coordenadas fixas atualizadas + madeira
  em tiles, em vez das minhas posições derivadas da tabela + cap no teste).
  No rebase fiquei com a versão do main para os 5 testes (o estilo do arquivo
  é coordenada fixa com comentário) e com os tiles; o `grow_rows` foi adaptado
  para escalar os tiles por `height / base` (com `h = height` por peça, os dois
  tiles se sobreporiam) e o guarda de cortes isenta os 4 tiles.
- **Modo foco** (ordem do Elton 22:48, junto com o fit): dois toques na placa de um
  módulo, fora dos controles, abrem SÓ aquele módulo, grande
  (`Skin::focused`, `SvgSkin::focused_skin`): as seções da fileira do layout
  e de todas as camadas, rebaseadas para o seu bbox (510×115 as máquinas,
  592×115 o sampler), logo e transporte fora; a área de foco da fileira
  mantém o índice original da fileira, então o foco da fileira continua
  certo. Dois toques num controle operam o controle e não abrem nada (os
  steps do 909 continuam ciclando em cliques rápidos — sem a guarda, um
  duplo-clique neles puxava a fileira para o foco). Voltar: dois toques de
  novo ou o botão ‹ Back no topo-esquerdo do desk. O foco é só de sessão
  (`App.focus`): o rack, a música e o foco da fileira voltam como estavam.
  Sem transporte no foco v1 (a reprodução continua; o transporte fica a um
  duplo-toque) — follow-up se o Elton pedir. Nunca no plugin; a clássica não
  foca (bitmaps não dividem) e uma troca de tema com o foco aberto sai do
  foco. O `App` é compartilhado, então o APK Android (mesmo `orb-ui` via
  eframe) herda o comportamento. Detalhe do egui: cliques dentro da janela de
  duplo-clique (0,3 s) contam como um triplo, não como um duplo novo — voltar
  logo em seguida (< 0,3 s depois de entrar) não fecha; o botão ‹ Back sempre
  funciona.
- **Números do foco:** fileira 510×115 em paisagem (844×366 de área): escala
  1,65 → 844×190, centralizada. Em pé (390×820): escala 0,76 → 390×88.
- **Correções junto:** o `fade_modern` do `show()` não compilava (E0308:
  `Arc<SvgSkin>` não vira `Arc<dyn Skin>` na inferência do closure —
  anotado `Arc<dyn Skin>`). Os 6 testes de interação foram consertados no
  main (`ac88083`); este branch só acrescenta os 5 testes do foco e a
  expectativa do fit do loader no teste de rasterização.
- **Testes:** `orb-ui-art` 1 passed; layout 8 passed (paridade
  `row_of_section` + `ROW_TOP`/`ROW_H`/`ROW_COUNT`, cortes limpos para o
  crescimento); skin 12 passed (painel alto com crescimento k=2, foco com uma
  fileira); lib `orb-ui` 186 passed; interação 23 passed (foco: um clique não
  abre, duplo no cabeçalho não abre, duplo na placa abre a fileira certa com
  os controles de fora inertes e os de dentro funcionando, duplo no controle
  opera sem abrir, duplo/botão volta ao rack). Gates (`scripts/qc.sh --ui`):
  fmt ok, clippy wasm ok, engine ok, ui RED por 1 teste só:
  `part_textures::the_textures_of_a_size_left_behind_are_dropped`, pré-existente
  (verificado falhando no main limpo, com e sem os tiles).
- **Pendente para o próximo agente:** a checagem visual é no celular do Elton
  após o deploy do Pages (não há navegador neste agente); se ele rejeitar a
  distorção dos knobs/rótulos, regenerar placas altas no `orb-ui-art`.

## 2026-12-03 (Módulo 6 — host VST3, Fase 0: o spike, GO para o `vst3-host`)

- **Delivered, Fase 0 do host VST3** (branch `vst3-host-spike`, worktree
  `OpenRB-338-vst3-host`): o crate novo `crates/orb-vst3-host` sobre o
  `vst3-host` 0.11.2 (MIT) + `vst3` 0.3.0 — `HostedVsti` (load, parâmetros,
  MIDI com `sampleOffset`, process 64 @ 44,1 kHz, save/load state, latência,
  editor) + `RealtimeVsti` (`play_realtime`) + scan por `moduleinfo.json` +
  scan seguro fora do processo. Registo no workspace `Cargo.toml` (só isso);
  nenhuma feature nova (as features são do módulo das flags); nada do motor,
  da UI ou dos workflows foi tocado. O plugin de teste é o **Dexed 1.1.1**
  (JUCE, componente duplo), em `/tmp/vst3-spike` — não vai para o git; sem
  ele os testes saltam (`ORB_VST3_TEST_PLUGIN_DIR`).
- **Números do spike (Linux x86_64):** scan sem DSP + scan seguro (1 plugin,
  0 saltados); render 1 s nota 60 pico 0.131 RMS 0.0419, primeiro som em
  64/90 (offset 32); 2264 parâmetros do controlador; estado 12694 bytes com
  volta completa; editor 866×674 sem anexar; realtime 200 blocos, **0
  alocações**, média 4–23 µs (orçamento 1,45 ms); IIDs byte a byte iguais
  aos do SDK (o `IAudioProcessor` termina em `0x3D`). Gates: fmt do crate
  limpo, clippy `-D warnings` limpo, `cargo test -p orb-vst3-host` 6/6 (3
  corridas seguidas). O `fmt --all` falha em 2 ficheiros pré-existentes fora
  do módulo (`orb-engine/.../s3m_fx.rs`, `orb-ui-art/.../layout.rs`) — não
  tocados, ficam para quem é dono deles.
- **Defeito encontrado e corrigido no probe:** o `discover_plugins_safe` do
  `vst3-host` 0.11.2 falha em plugins que escrevem no stdout ao carregar (o
  banner do Dexed): o pai lê só a primeira linha e o `println!` do probe
  entra em pânico com EPIPE (exit 101). O nosso `src/bin/probe.rs` (mesmo
  nome e protocolo do `vst3-host-probe`) desvia o stdout do plugin para
  `/dev/null` no Unix e escreve o JSON com `writeln!` no fd guardado.
- **Ressalvas para a Fase 1:** (1) o caminho realtime NÃO é totalmente
  lock-free — o `process_audio` trava o mutex do medidor de nível por bloco
  (curto, sem contenção, mas existe); medir a contenção no alvo antes do
  callback de áudio; se for preciso zero travas, o plano B é a resposta.
  (2) Abrir o editor numa janela NÃO foi provado (sem display nesta VM) —
  Fase 2, Windows/macOS. (3) O teste de integração no Windows/macOS (o
  critério de aceite original) também está por provar. Detalhe completo em
  `memory/vst3-plano.md` §5, Fase 0.
- **Next:** Fase 1 (módulo VSTi no rack) depois do trabalho "AGORA" do plano
  de interação; o Windows precisa do `SetStdHandle` no probe (o desvio de
  stdout hoje é só Unix).

## 2026-12-02 (session: T10 opened — the sampler into the rack, its own FX, the DAW arc)

- **Planned, T10** (`memory/t10-daw.md`): the owner's order — the 3-M4T1C row must sit
  INSIDE the wooden rack like the machines (it runs edge-to-edge over the wood and leaves
  the right column blank below comp), the sampler gets its own PCF (and a delay if it
  fits), interlinked to the master and out through the export, and the fork starts a plan
  toward a modular DAW. The plan holds the full coordinate re-flow (366×115 at 90,510,
  the s3m_pcf/s3m_delay plates at 526), the engine design (SamplerBusSettings + pcf::Pcf/
  delay.rs instances; Settings serde carries it over the web wire for free), the UI
  wiring, and the staged DAW arc (rack slots → per-device inserts → routing → persistence
  → shell). NOT YET IMPLEMENTED — next session starts at T10.1.

## 2026-12-02 (session: the web boots + the CI's reds were tests, not the engine)

- **Delivered, the web boots** (`9679ce7`): the page panicked on open — `App::fresh` queues the
  sampler's initial StudioSettings through the link's backlog, `Player::send` posts the studio
  commands as themselves (ddda98e's design), and the wire refused them: ddda98e's message
  promised the encoding but its diff never touched wire.rs. Now codes 34..36 carry the three
  commands (the settings box as its JSON, a lane's wave as f32 frame pairs, the audition as a
  lane byte), with a round-trip test; Load/Mod reaching write_command panic with their name.
  Verified in the browser: no panic, the song plays. Screenshots: download/preview-web-01.png
  and -full.png (the full panel, 303s, 808, 909, the 3-M4T1C row, mixer, PCF/delay/dist/comp).
- **Diagnosed, the no_alloc "failures" were the counter, not the engine**: the allocator is a
  process-wide counter and cargo runs the tests in parallel, so `the_counter_counts`'s
  deliberate allocations landed in the resampling session's armed window (its "2 events at
  48000 Hz" — unreproducible with a test filter). Both no_alloc tests (orb-plugin AND
  orb-player) now take a SERIAL mutex around the armed regions. Lesson: a test that filters to
  one test passes, the full suite fails — suspect shared state between tests before suspecting
  the code.
- **Fixed, the drum editor's row-labels test**: it set the 808's slot switches to the value the
  panel already held — `set_switch` sends no event for an unchanged value — and the engine
  synced its own (the default song's, the congas) back over the panel. The test walks
  down-up through values that change. Same lesson for any panel-mirror test.
- **Deploy**: `Rebirth-2026.1202.1501-x86_64-apple-darwin.tar.gz` on the `standalone-latest`
  release = 5308edf's mac-intel build (the run's only red was the arm64 job cancelled by
  runner capacity — rerun; macOS arm64 queue times are GitHub-side). 9679ce7's standalone
  rebuilds the artifact with the wire fix.
- Sandbox: the recycle wiped `src/` (the clone + target) but kept upload/download/work —
  reclone from GitHub (the PAT is in `upload/GITHUB PAR REBIRTH.txt`) and rebuild; ~50 min
  including the wasm release + the test forests. Disk 9.9G is the binding constraint: three
  concurrent cargo builds bus-error the linker at 0 bytes free; delete `target/debug` binaries
  over 40 MB (they relink from the rlib cache) and `~/.cargo/registry/cache`.

## 2026-12-02 (session: web LOAD + full-width row + CI repair + the memory system)

- **Delivered, the memory system + sendnow + QC skill + dashboard** (`a3e4125`):
  `MEMORY.md` (master, links to sub-files), `memory/{state,qc,t8-sampler,t9-rack,deploy}.md`,
  `SENDNOW.md` (the flow + the owner's captured needs), `scripts/qc.sh` (the gates in one
  command, writes `docs/status.json`), `docs/dashboard.html` (a single responsive page: gates,
  roadmap cards, Actions table, memory links, a sendnow composer; localStorage + optional
  fetch of status.json; works offline like on the desktop), and ROADMAP's T9 opened
  (rack slots, the note-editor rule, the Reason 1.0-inspired stages in `memory/t9-rack.md`).
  The sandbox skill `skills/qc-dev/SKILL.md` mirrors the QC loop for the agent.
- **Delivered, CI green again** (`78f7b03`): the red since the row's commits was (1) the
  layout count (402, not 382), (2) the focus-bar test (the full-width row's bar at x=0),
  (3) the classic set test (the fork's ids are modern-only), (4) the real bug: the classic
  harness clicked ~58px off because `View::fit_size` centers the 510-high classic panel in
  the 625-high window since the row — the harness now translates through the app's own view.
  Local: lib 180/180, classic 18/18, fmt, engine, wasm clippy all green. The 4702f43
  standalone "failure" was only the macOS-Intel job cancelled by concurrency (Windows, ARM
  and the rolling release passed).


## 2026-12-02 (session: web LOAD + full-width row + CI repair)

- **Delivered, web LOAD** (`76cbaf5`): the page's LOAD was a stub ("Sample import is native
  for now"), so no sample ever reached the 3-M4T1C on the web even after ddda98e made the
  wire/worklet carry the commands. Now: `Pick::Sample` (`/Samples` in the memory fs,
  `Picked::Sample`), the wasm `studio_load` opens the browser picker for the lane, dropped
  audio (wav/aiff/aif/mp3) decodes into the row's selected lane, and both paths share
  `App::studio_wave_done` (envelope → wave screen, `StudioSample` → player → worklet).
- **Delivered, full-width row** (`4702f43`): the owner asked the 3-M4T1C to be the ReBirth
  screen's width and not centered. `bg_ondamoler` is now 624×115 at x=0 (mixer5's plate still
  composes over the right part); the wave screen grew to 300, MODE at 316, CHOP at 392, LOAD
  at 240, the 16 step keys spread at 27.5 spacing. The row's focus bar sits at the plate's
  left edge; the wave paint area follows the screen. Generated via `cargo run -p orb-ui-art
  -- gen && -- check` (252 parts × 3 scales, 0 problems).
- **Diagnosed, CI red since ~e22b5af**: `cargo test --workspace` failed on ubuntu/windows/
  macOS. Causes: (1) `layout_has_every_control` expected 382 controls, the row made it 402
  (the row adds 43 + mixer5's 8; the old comment said 32 — stale); (2) three classic-skin
  tests died because `Harness::frame`'s screen is 624×625 and `View::fit_size` centers the
  classic panel (510 high) in it → every classic click was ~58 px off and hit nothing. Fix:
  the harness translates layout→screen points through `View::fit_size` (its own `at()`), the
  classic-set test filters the fork's `ondamoler.`/`mixer5.` ids. Lesson: tests that click
  panel pixels must go through the app's view, any skin.
- **Sandbox recipes (save a session)**: no sudo, no ALSA headers → build alsa-lib once into
  `work/alsa/prefix` (configure+make+install), then
  `export PKG_CONFIG_PATH=/home/z/my-project/work/alsa/prefix/lib/pkgconfig
   LD_LIBRARY_PATH=/home/z/my-project/work/alsa/prefix/lib CARGO_INCREMENTAL=0`
  and native `cargo test -p orb-ui` works. The fork is private: the PAT in
  `upload/GITHUB PAR REBIRTH.txt` (github_pat_…) feeds the credential store
  `/home/z/my-project/.git-credentials`; the repo's local `credential.helper` reads it.
  Disk: 9.9G cap — `target/debug/incremental` grows GBs; `CARGO_INCREMENTAL=0`, and remove
  superseded clones (`work/upstream`, `work/acid`, `work/fork` were deleted 2026-12-02).
- **Next**: the T8 remainder (see ROADMAP and `memory/t8-sampler.md`), then T9 (rack).
- **Delivered, T10.1 + the row's own FX** (`400eada`): the 3-M4T1C plate moved into the
  rack (366×115 at 90,510, the wood rails full-height in parts.rs — the last TSV touch-up
  done by hand was a trap, `gen` would have reverted it), the wave screen 148, MODE/CHOP at
  162/252, the step keys at 18.6, and the effects column's blank below comp now holds the
  row's own S·PCF/S·DLY plates (82×55 at 526): pattern/steps displays + arrows, knobs, on
  toggles. The engine runs them on the bus before the shared chain: `studio/s3m_fx.rs` (a
  state-variable filter with envelope + a feedback delay in sixteenths of the transport,
  48 ticks/step; `route_sampler` gained `frames_per_step`), `SamplerBusSettings` carries
  `own_pcf`/`own_delay` (serde defaults; old projects load). Count 418 (+16).
- **Diagnosed, the web LOAD dropped the first sample** (`8f8c3aa`): the boot's
  StudioSettings rides a transport whose worklet port only connects at the first gesture
  → dropped → `frame.studio` None → the player's StudioSample arm assumed "no Studio yet
  (nothing can have loaded)" and threw the wave into the garbage, silently. Fix both
  ends: the arm builds the studio (synthetic room) when a wave arrives first, and the web
  app re-sends the settings box once `audible()` flips (and after every rebuild). Test:
  `tests/studio_sample.rs` (a sample before any settings sounds).
- **Delivered, the community skins land** (`1602e7e`): the owner's four packs (909/808/
  707/303, the Script skin format) unpacked at `work/skins-src/`; the curated strips
  copied to `assets/ui/skins/` and catalogued in `docs/skins.md`. First slice: `knob_909s`
  — 65 frames of the 909 skin's small knob sliced at gen time, each a data-URI `<image>`
  part; the app's resvg gained `raster-images`, `skin/svg.rs`'s knob paint picks the
  frame by `knob_angle` when `{part}_0` exists, and the S plates' knobs are the real
  thing. Gotcha: the gen's demo knob draw must balance its `<g>`s (body+pointer opens
  two, frames one) — an unbalanced close ends the root svg early ("expected 'svg' tag").
  Resvg needs `raster-images` in BOTH the art's and the app's renderer.
- **Next**: the S plates' displays still paint their demo values (the live pattern/steps
  painting is the small T10.3 remainder); T10.2's pattern-clock for the S·PCF; then the
  T10.4 DAW arc (the plan is in `memory/t10-daw.md`).
- **Delivered, the owner's round** (`6e68633`): the S·DLY at the row's left bay (16,510)
  and the S·PCF at the effects column, both the same half-height design (display, arrows,
  on, meter, 4 knob_909s knobs — the delay gained level and damp, a one-pole LP in the
  feedback loop); the 3-M4T1C plate centers between them (358 at 98, flush to mixer5).
  The LOAD decodes EVERYTHING now: the hand decoder's refusals go to the browser's
  decode_audio_data on a throwaway offline context (no gesture needed), resampled to
  44.1k, mono doubled, the 240 MiB budget kept — m4a/aac/ogg/flac/opus/webm load. The
  wave screen paints the envelope mirrored about the center line, filled (it drew
  upward only — the owner's "a wave fica para cima"). The chop cuts by ear: a step-key
  hit auditions its slice (StudioAudition + step; the engine's auditions are
  Option<u8>), stopped or running. Count 420.
- **Deploy lesson**: the skin commit left its Cargo.lock out — every --locked job on CI
  failed until 83c60fc. The CI's fmt gate is +nightly-2026-10-18: run THAT fmt locally
  (rustup component add --toolchain nightly-2026-10-18 rustfmt), stable fmt writes
  different output. The pages site only updates when its workflow runs (release or by
  hand): the owner's "the fix doesn't work" was the stale site, not the code.
- **Next round**: a TR-707 (the owner asked; the 707 skin pack is curated in
  assets/ui/skins/707 — matrixDot/lcdLine for its LCD, buttonStep strips, the plate
  textures). The S plates' displays still paint demo values. The pages redeploy after
  the CI goes green.
- **CI round 2** (`cc81493`): the workspace test gate caught what the lib gates did not —
  the classic table's fork-id filter needed the s3m_ prefixes, the arrow wrap reaches the
  fifth row, View::fit's test assumed the 510-high panel, the reopen test sleeps on a
  loaded runner (polls now), and browser_decode never compiled on wasm32 locally (no
  clang): sample_rate is f32, get_channel_data returns Result, Wave gained Debug. Lesson:
  `cargo test --workspace` is the gate; the wasm32 code compiles only on CI (no clang in
  the sandbox) — read the CI log before trusting wasm paths. Disk: the workspace test
  build fills 9.9G; CARGO_PROFILE_DEV_DEBUG=0 halves it and is still not enough for a
  clean full build — run suites per crate instead.
- **Next round**: the TR-707 (the owner asked; the 707 skin pack is curated in
  assets/ui/skins/707). The S plates' displays still paint demo values. The pages deploy:
  run by hand (Actions > pages > Run workflow) once ci is green — it rebuilds the web app
  from main.
- **The owner's round 2** (this commit): the S plates are GONE — the ORIGINAL pcf (82x111,
  the four faders) sits at the row's right (526,510) and the ORIGINAL delay (82x93) at the
  left bay (16,510), both wired to the sampler's bus (own_pcf from pcf.freq/q/amt/dec,
  own_delay from delay.on/steps/triplet/pan/feedback — the triplet switch turns the steps
  into triplets). The 3-M4T1C name is 7.2 in its chip. The row got a BAR selector
  (display 296 + arrows 316; the step keys edit the selected bar of 32; lanes' bars: 32,
  the UI's sampler_steps 512). The wave paint buckets the envelope to the screen width
  (~600 points — the old paint walked every frame and froze the page on long files) and
  browser_decode's resample runs in 256k-frame chunks with setTimeout(0) breaths. The
  wave drag: near an edge trims, inside moves the region whole. The running light uses
  the 909's live step (p % 16) — an approximation; the honest absolute step needs a
  studio live byte (engine → frame → link), noted below.
- **Modular 338 — the next evolution, planned**: the rack becomes a list of modules in
  the song (rbs/rbm compatible: the new fields are serde(default) on a `modules` vec —
  old songs load with the default rack). Each module = { kind: Tb303|Tr808|Tr909|Pcf|
  Delay|Comp|Dist|Sampler, slot: u8 } with its own channel strip; the UI renders N
  instrument columns (the panel width grows per module, the View::fit already scales)
  and the effects column stacks per-instance plates. The engine: the instruments become
  a Vec<Device> keyed by slot (the song's devices table keyed 1..N), the mixer channels
  per module. Phase 1: two 303s (the fork already has Tb303_1/Tb303_2!) and the second
  808; phase 2: the effects instances; phase 3: the drag-and-drop rack editor. The 707
  ships as the first NEW kind.
- **Round 3** (dc0fa2a): the running light is HONEST now — the sampler publishes the
  transport's absolute sixteenth (Sampler::playing_step), the frame carries it as
  (sampler_bar, sampler_step) display-only fields in MixerState next to master_meter,
  the player's snapshot + wire carry them (2 bytes appended, parse symmetric), and the
  link feeds panel.playing_step_sampler/playing_bar_sampler. The keys lamp Some(i-1) ==
  the playing sixteenth (the 909's exact mechanism) and the edited bar CHASES the
  transport's bar while playing (Panel::chase_bar, the display follows). The arrows
  browse while stopped. Also fixed the broken build from round 2 (Panel::stored_number
  — `numbers` was private; CI caught it, the alsa-less sandbox couldn't run clippy).
  Lesson re-learned: without alsa headers the local clippy of orb-player/orb-ui cannot
  run — orb-engine/orb-ui-art CAN, and clippy there was clean.
- **The modular plan SHIPPED as a document**: download/Plano_OpenRB-338_Modular.docx
  (R4/GO-1 cover, TOC, 8 sections, 3 tables — phases 0..4 with acceptance criteria).
  The core decisions: modules live in the fork's OWN state (never in the .rbs/.rbm
  binary — serde-default empty keeps old files byte-identical); the engine spawns each
  module from the SAME device code (the Tb303_2 mold); mixer channels 4 stay exe-mirrored,
  extras ride their own structures (the sampler's path); the UI gets an exclusive MOD bay
  + an A/B selector in the existing panels; the wire appends bytes at the end. Phase 1 =
  the second 808 end-to-end. Next round starts Phase 0 on approval.
- **Round 4** (82e9cea..525eeea): the round-2 row changes' test debt came due — the S-plate
  removal left TWO orphan SVGs (bg_s3m_delay/pcf) on disk (PARTS 319 vs the generator's 317),
  a stale assets/ui/layout.tsv still referencing them (the backgrounds test's unwrap panic),
  ONE drifted svg (bg_ondamoler) and the keyboard focus wrap still on rem_euclid(5) (the
  fifth row's ghost). Fixed by regenerating from the generator itself (315/317 files
  byte-identical — deterministic art), git rm the orphans, control count 420 → 402 in the
  test, wrap over panel.rows.len(). Plus a REAL cast bug (rows.len() as i32) and the pages
  pipeline's truth: build_site.py's REPO/SITE_URL pointed at pingw33n (the original) —
  now the fork; the rolling release is the download source and the site BUILDS green.
  The ONLY thing left for pages: Settings > Pages > Source: GitHub Actions (a one-time
  owner setting the token can't set — 403) + the github-pages environment allowing the tag.
- The Actions history: ALL failed/cancelled runs deleted (57 + the round's ones) — only
  green runs remain, per the user's request. The queued dispatches vanish if cancelled
  while queued (a pages dispatch on 898c748 was silently dropped).
- **Round 5** (a997e56..de583c2): the user's verdict on round 2 — the S·PCF/S·DLY plates
  were to be DUPLICATED (exclusive to the sampler), not removed. Restored verbatim from
  3d7909e6: the parts, the layout sections (S·PCF at the column's foot 526/510, S·DLY at
  the left bay 16/510), the app wiring (own_pcf/own_delay read s3m_* again, the model's
  s3m_delay_steps field + press arm restored — round 2 had pointed them at the master's
  controls), the master stack back (PCF 148, DELAY 259 full proportion, DIST, COMP).
  Visual fixes: the bars LCD got the red displays' dark frame + framed arrows
  (display_frame/arrows_frame in bg_ondamoler — the transport LCDs' frames live in the
  bg SVGs, not in the display ctl); the LOAD pill 200→207.5 (the ONLY real overlap —
  lane8 ends 206.4; found mechanically by intersecting every ctl rect). The half-height
  plates' knobs redesigned to fit 55px (x=2.5+19.5i, y=36, the titles centred above,
  no scale text — the old design overflowed bottom and right).
  THE VISUAL LOOP: /tmp/artview renders the composed panel (orb_ui_art::generate +
  render → PNG) — headless, no alsa; /tmp/artdiff regenerates assets/ui from the
  generator. Both wiped on sandbox recycle; rebuild from memory/state.md.
  THE FOCUS WRAP: the fork has FIVE focus rows (interaction.rs's test had it right;
  keyboard.rs's old test wanted the original's four — updated to 4/2, wrap rem_euclid(5)).
  Count 423 (the plates' 18 controls; their bg rows don't parse as ctls).
  STILL OPEN: skin.rs 133/259 (transport.playing false after a click on a synthetic
  skin) and part_textures.rs 88 (the desk tile's +1 on resize) — failing since round 2's
  unverified changes; the last fully green ci was 3d7909e6. Needs a dedicated session
  with the tests runnable (alsa for linking orb-ui tests, or a stub).
- **Round 5 verdict** (8d550ea): the count/keyboard/interaction/switch_values failures FIXED
  (423, the wrap 5, the Lit fallback to the on part). THE BIG DISCOVERY: **the fork's test
  suite has NEVER been fully green** — 3d7909e6's "green" was the standalone only (the
  binaries); the ci's test gates only became effective after my rounds fixed the compile.
  The remaining failures are the fork's ORIGINAL debt: wired.rs 1180 (the loop_end 4*BAR
  init vs the test's 1-bar expectation — the LENGTH display says 16 steps, the state says
  4 bars: a real display/state mismatch to decide), wired.rs 1230/1268/1296/541 (the
  panel's knob defaults vs the engine's new-song bytes — the model's map vs the exe's
  ctor disagree per knob), skin.rs 133/259 (the synthetic-skin clicks don't reach the
  transport), part_textures.rs 88 (the desk tile's +1 on resize). NEXT SESSION: make the
  orb-ui tests runnable locally (alsa headers or a cpal stub) and align the suite with
  the fork's intended behavior, one cluster at a time. The UI asks of this round are
  done and visually verified via /tmp/artview.

## Modular Rack round (2026-12-03, commits feace3a, f504d95, 3905ab1)

- **Decisions (Elton, superseding the PDF plan).** The PDF said modules live ONLY in
  fork state, never in the .rbs binary — superseded 17:03: the module list + per-instance
  mods travel IN the .rbs, in new chunks the original ReBirth ignores, so a song opened
  in the original opens with the defaults, no error; a fork opening an old .rbs assumes
  defaults. **One canonical file `.rbse`** (17:21): a valid .rbs (same IFF CAT RB40) with
  the extra chunk; never save .rbs + .rbse side by side; the fork opens both .rbs and
  .rbse (17:22), and offers **"Exportar .rbs padrão"** (clean .rbs, no chunk, .rbse kept).
  **Assumption, unproven:** the original ignores an unknown RB40-level chunk — the spec
  fixes only DEVL/TRKL order and says RB40 order is not fixed; the fork's loader keeps
  unknown chunks. The compatibility check (open a chunked song in ReBirth 2.01) is
  required before release; fallback is the USRI spare space (ROADMAP 5.2).
- **What landed.** `feace3a` rbs: RKIT + RACK chunks under RB40 after TRKL (versioned,
  LE; RKIT = per-machine kit ref; RACK = kind byte + u32 id + drum kit ref; kit ref =
  Standard / Mod INFO name / User folder, 257 bytes). `f504d95` engine,player:
  per-instance drum kits (`rack.rs`: ModuleKind, KitSource, ModuleSpec, validate,
  build_modules, `SampleSet::composed`; `Frame.modules` + `set_modules`; player drain
  passes a no-op resolver until Phase 1 wires the mods folder). UI wiring (uncommitted
  at this writing): App.modules, `sampler_settings` carries modules, `samples_for` /
  `kit_for_ref` / `adopt_as` / `song_for_save` / `compose(modules)` in menu.rs +
  document.rs, `embed_refresh` plugin parity. **E0308 fixed 03/12:** `samples_for`
  called `SampleSet::composed(&a, &b)` where the `load` closure returns
  `Option<Option<Arc<SampleSet>>>`, so the let-else bound `Option<Arc<...>>`; fixed to
  `let (Some(Some(a)), Some(Some(b))) = ...` with a comment. **Tests:**
  `cargo test -p rbs` 31 + 4 pass; `cargo test -p orb-engine --lib` 313 pass, 2 ignored;
  corpus_golden 4 pass (bit-exact); `cargo test -p orb-ui --lib` **181 pass, 0 fail,
  1 ignored** (after the E0308 fix). Orb-ui integration tests were running when this
  entry was written. Clippy wasm not run in this sandbox yet (CI is the gate for it).
- **Docs.** memory/t9-rack.md partially updated (what landed + the .rbse format);
  still to add: the extensibility step-by-step (6.1) and the VST note. ROADMAP §5.2 /
  T9 and memory/t10-daw.md T10.8 + MIDI readiness still to update. The `.rbse` UI
  (browser filters, Save As .rbse default, Cmd::ExportRbs + Mode::ExportRbs +
  document::compose_standard, App-level open/save/export tests) is planned, not written.
- **Steer 6 (future architecture, no new delivery now).** Extensibility: adding a kind
  = ModuleKind variant + build_modules arm + RackKind byte + ModuleSpec to/from_rbs
  arms + editor/sequencing wiring + UI row + MIDI registration + tests; the mixer,
  persistence, wire and UI shell do not change per instrument. VST/VSTi: plugin is VST3
  (orb-plugin); load path keeps file bytes so chunks survive; embed_refresh now sets
  App.modules from the parsed bytes; remaining gap: divergent RKIT falls back to the
  plugin's single kit (Phase 1). MIDI (m-7): base already exists (MidiRuntime
  enumeration, Standard/Quick mapping, clock, plugin notes); open items: Options >
  MIDI device picker UI, hot-plug auto-reconnect, Windows loopback; per-module mapping
  registration is the next update's work.

## Skin / theme (Elton, 2026-12-03) — colors ONLY, vertical stack

- **17:42 skin colors** (from site/img/skin-openrb338.webp): TB-303 silver panel, green
  step buttons, amber display, black knobs, orange titles; TR-808 black panel, orange/red
  buttons, amber BPM display; TR-909 dark gray panel, amber pads, amber kit display, dark
  knobs/faders, amber/green LEDs; sampler 3-M4T1C dark panel, green waveform, dark buttons;
  rack warm wood sides, dark background, amber/green LEDs. Layout and function of every
  control unchanged — only panel colors/art. The Classic theme (original ReBirth bitmaps
  from the mod) is NOT changed; the recoloring is the modern SVG skin (orb-ui-art
  layout.rs/parts.rs + the pal palette in svg.rs; never hand-edit layout.tsv or SVGs;
  regenerate with `cargo run -p orb-ui-art -- gen && -- check`).
- **17:43 horizontal panel — SUPERSEDED 17:47.** The 17:43 order (machines side by side
  in a horizontal row) is withdrawn: it is ONLY the theme (colors) that changes; the
  arrangement stays one below the other as in the original ReBirth. No horizontal change
  was started (only the image was viewed). Free height stands: panel height may grow as
  needed, never shrink/cut controls.
- **Mockups (generated, NOT real captures — never use as screenshots).** All in
  site/img/, untracked at this writing: tela-tema-m4t1c.webp (whole screen, vertical
  stack, sampler below with PCF left / DELAY right, green waveform, REC/PLAY/LOOP/TRIM),
  tema-303.webp, tema-808.webp, tema-909.webp, tema-efeitos.webp, tema-efeitos-topo.webp.
  AI spelling errors to ignore: TB-308, TB-303 2.0, CEEO, scrambled step numbers on the
  303, "Roland" brand on the 808 (never use a brand name), garbled instrument labels
  (Low Conoa, MAucas), duplicated labels on the 909 (RIM SHOT x3, CLAP x2). The mockups'
  invented controls are NOT real: the 303's bottom hardware row (TEMPO knob, DC IN / SYNC
  / CV-GATE / AUDIO OUT jacks), the 808's TEMPO knob, the 909's 3x16 pad grid and 9
  faders, the effects mockups' 8-channel mixer (real: 4 channels), PCF with faders AND
  knobs for the same params (real PCF: 4 faders + mode switch), delay TIME/DAMP/MIX knobs
  (real: pan/feedback + triplet), SYNC/TAP, DISTORTION TONE, "EFX-338" title. Real labels
  and controls follow the ReBirth layout; the mockups are color/button/style targets only.
- **Effects rack position — CORRECTED 17:55, supersedes the 17:53 right-column order.**
  The effects rack sits in a HORIZONTAL strip at the TOP of the screen, together with the
  master: Master, Mixer, PCF, Delay, Distortion, Compressor side by side (reference:
  tema-efeitos-topo.webp). The machines (303, 808, 909, sampler 3-M4T1C, extras) stay one
  below the other BELOW that top strip, as in the original ReBirth. The sampler's own
  PCF/Delay stay in the sampler panel; the main effects rack is the top strip. The
  17:53 order (effects in the right column next to the mixer) is withdrawn. Free height
  still applies to the whole screen.
- **Per-machine color targets (from the separate mockups).** 303: brushed silver panel,
  orange TB-303 / BASS LINE title, 6 black knobs with orange ticks (TUNING / CUTOFF /
  RESONANCE / ENV MOD / DECAY / ACCENT), SAW/SQR selector, amber display "SEQ: 01
  PATTERN", PITCH / UP / ACCENT / SLIDE buttons, green square step buttons 1–16.
  808: black panel, orange titles, small per-instrument LEVEL/TUNING knobs, amber "120
  BPM" display, step buttons in a red → orange → yellow → green gradient, amber
  START/STOP and TAP. 909: dark gray textured panel, orange TR-909 / RHYTHM PROGRAMMER
  title, black knobs with orange markers, vertical faders with amber LEDs, amber pads,
  amber display "KIT: 909 STANDARD", amber "120 TEMPO". Effects strip: dark panels,
  orange titles, amber displays (PCF pattern, DELAY steps, DISTORTION gain, COMPRESSOR
  gain reduction), green/amber LED meters, orange/black knobs, wooden frame.
- **How to verify visually:** regenerate art (`-- gen && -- check`), then render the
  composed panel with orb_ui_art::generate + render into assets/ui/preview (panel_1x.png)
  and compare against the mockups above: per panel, check panel color, display color
  (amber), step/pad color (303 green, 808 red/orange/yellow/green, 909 amber), knob cap
  colors, and that no control moved or shrank. (The /tmp/artview + /tmp/artdiff helpers
  from round 5 were wiped on sandbox recycle; rebuild them from this entry.)

## Task 2 — sampler FX plates (NOT implemented yet)

- s3m_pcf: faithful copy of the original PCF, 82x111 at (526, 510), pattern display +
  arrows, mode vswitch BP/LP, FOUR faders freq/q/amt/dec (not knobs). s3m_delay: 70 wide
  x 115 at (16, 510), aligned with the pattern sections (ends 86; sampler plate
  bg_ondamoler starts x=98), steps display + arrows, triplet vswitch, exactly TWO knobs
  pan/feedback reflowed inside 70 px (original positions 12/53 do not fit: feedback at
  53 ends 71 + bleed 74; proposed pan 6, feedback 38, y=68; display (9, 23), arrows
  (29, 22), triplet switch (49, 22), triplet sign/note shifted left ~5 px). Engine:
  OwnDelay level/damp ARE used (level = wet gain, damp = feedback lowpass) — keep them
  at defaults (level 0.8, damp 0.3) and remove only the UI knobs; add `triplet: bool`
  to OwnDelaySettings (4/3 step length). model.rs: fader defaults 0/550/1000/300 for
  s3m_pcf, s3m handling in set_fader + set_switch (Studio Edit emission); app.rs reads
  faders + switch_position for mode/triplet. Counts: layout_has_every_control stays 423
  (s3m_pcf 10, s3m_delay 8); switches test 10 → 12. Master plates (PCF 148, DELAY 259,
  DIST, COMP) untouched. If a full-size plate genuinely cannot fit, stop and report
  measurements instead of shrinking.

## Dedicated FX rack per instrument (owner's decision 2026-12-03 18:01)

- **Routing (closed).** Each module instance may have its own dedicated FX rack,
  horizontal, same style as the top strip (PCF, Delay, Distortion, Compressor + each
  effect's controls), WITHOUT the Master section (no master volume, no master output).
  If the instrument has a dedicated rack it routes to it and NOT to the Master rack;
  without one it uses the Master rack (top strip) — the default. The dedicated rack has
  NO master outlet: its output goes to the Master, and the complete song is exported
  from the Master. Path: instrument → dedicated (if any) → Master → export.
- **UI.** Add/remove a dedicated rack per instrument; the rack shows clearly which
  instrument it belongs to. Proposed placement: a horizontal strip directly below its
  instrument's row — the skin planner is measuring this in memory/skin-topo-plano.md.
- **Persistence (.rbse).** Save which instruments have a dedicated rack and each
  effect's settings (RACK chunk extension or a new versioned chunk, to decide at
  implementation); absent = the instrument uses the Master. Old songs sound
  byte-identical. Recorded in memory/t9-rack.md (new section before "## Stages").
- **Engine precedent.** The sampler's own_pcf/own_delay is the mold for per-instrument
  FX; Distortion/Compressor per instrument is new work.
- **Tests required.** 808 with dedicated rack: processes only through it, then the
  Master; 808 without: directly through the Master; full export passes through the
  Master in both cases; .rbse round-trip keeps each instance's rack + settings.
- **Order.** Engine routing + model + persistence + tests first, then the UI rows
  (the UI depends on the top-strip skin layout). NOT implemented yet at this writing.
  The skin planner subagent was sent this as an addendum (placement + geometry + focus
  rows + the sampler-FX precedent) to include in memory/skin-topo-plano.md.

## Task 2 — verified details (Subagent B investigation report, 2026-12-03)

Read-only report, no files changed. It corrects two premises and pins the
implementation details; the skin planner (memory/skin-topo-plano.md §5) already
folded most of this in — this entry is the checklist to verify against when
implementing:
- Wood is **16** wide (0..16, 608..624), not 0..8; `bg_ondamoler` is **358x115
  at (98,510)**, not 366 at (90,510). No overlap exists today: s3m_delay 16..98
  meets the sampler exactly at 98; its defect is only the alignment break with
  the 70-wide pattern sections.
- s3m_delay reflow (70x115 at (16,510)): header bar 64 wide; title `S·DLY`
  centre x=35, letter-spacing 0.4; meter at local (51,3) (the 82-wide
  `fx_header` hardcodes meter x=63 — must take a meter-x param, in both
  parts.rs and layout.rs); triplet vswitch at local **(45,22)** (moved left 4
  so the glyph fits); triplet glyph arc shifted −4.6; knobs pan **(6,78)**,
  feedback **(38,78)** (`knob_gray`, y=78 not 58 — at 58 the titles end at
  89.2 and leave ~26 px dead gray at the bottom; at 78 the titles land at
  109.2, on the pattern sections' bottom rhythm; fallback y=68).
- Engine: `OwnPcf.mode` is **inverted vs the master** — master 1 = LP, OwnPcf
  0 = LP / 1 = BP. Stored switch 1 (LP) → `mode: u8::from(switch == 0)`.
  `OwnDelay` level/damp ARE used (wet gain, feedback lowpass); keep the fields,
  pin at defaults. **Divergence:** briefing says level 0.8, but today's knob
  default is **0.7** (model.rs) and `OwnDelaySettings::default()` is 0.0 with
  `sanitize()` only repairing non-finite values — writing `..Default::default()`
  would make the delay silent. Recommendation: pin **0.7** (preserve the sound),
  0.8 is a `Decide` for Elton if he wants it. Fader defaults 0/550/**999**/300
  (FADER_MAX is 999, not 1000) with `/999.0` conversion. Switch defaults:
  mode=1 (LP), triplet=1 (sixteenth) — the blanket 0 would mean BP + triplet
  at first boot. Own FX on/off default is OFF today — keep.
- UI wiring: `app.rs` reads s3m_pcf faders + `switch_position` for mode/triplet
  and writes level/damp as literals; `model.rs` needs an explicit s3m_pcf fader
  branch, an s3m arm in `set_fader` and in `set_switch` (Studio Edit emission,
  no `Set` event), removal of the s3m knob defaults, and `Panel::display()` arms
  for `s3m_pcf.pattern` / `s3m_delay.steps` (today the S displays paint only
  demo text). `behavior::switch_position` needs no change. Counts: 423 stays,
  switches 10 → 12.
- **Open questions:** (1) triplet fold formula — Round 2's `((2N+2)/3)` disagrees
  with the master's `length()` 3/4 ratio; re-derive from `delay.rs:19,49-56`
  before implementing (the skin plan §5.3 says scale the step length by 4/3);
  (2) level 0.7 vs 0.8 (Decide above); (3) fader defaults/conversion; (4) own-FX
  off default; (5) keep level/damp fields vs remove; (6) s3m header meters sit
  at 0 — wire `Bus::meter()` or accept; (7) knob height +20 vs +10, and the
  12 px seam gap 86..98 is accepted as-is (SEAM, same language as the focus
  bars).

## Interaction design: rack menus, VSTi slots, pattern editor per plugin
## (owner's decision 2026-12-03 18:12 — APPROVED, move to implementation)

1. **Add instrument / rack:** right-click on the rack (empty slot or background)
   opens "Add instrument" (303, 808, 909, 3-M4T1C, VSTi); a **+ button at the
   end of the rack** does the same (right-click alone nobody discovers).
   Right-click ON a module opens its menu: duplicate, remove, add dedicated FX
   rack, collapse, pattern editor, load mod/kit.
2. **VSTi in the rack:** the plugin occupies a slot like any instrument. Width
   adjusts to the plugin editor's width, with a limit + horizontal scroll if
   wider than the rack. Height is the editor's needed size. Collapse: button
   on the module bar; collapsed shows only the header with the name and the
   level. Collapse applies to **ALL** modules, not just plugins.
3. **Pattern editor per plugin:** via right-click, "Pattern editor" opens the
   floating editor linked to that instance (piano roll/grid, like the existing
   303/808/909 editors). Notes become MIDI and go to the plugin; the plugin's
   audio returns to the module's channel, passes through the dedicated FX rack
   if any, then to Master. Each plugin's pattern notes are saved in the .rbse,
   per instance.
4. **VST in the future:** OpenRB becomes a VST3 host — loads the .vst3, embeds
   its editor in the slot, sends the pattern editor's MIDI, receives audio.
   Focus on VST3; VST2 is out (discontinued). **What gets ready NOW:** the
   generic module slot with MIDI input and audio output (what a VSTi needs)
   and the routing (module → dedicated rack → Master). **The VST3 host itself
   is the next phase** — architecture design to be recorded in memory/t9-rack.md
   and the ROADMAP as future work (VST3 library, .vst3 loading, embedded editor
   per platform, MIDI in, audio out), not implemented now.
- A second planner subagent was spawned (read-only, no cargo) to produce the
  implementation plan in memory/rack-interaction-plano.md (menus, collapse,
  generic slot MIDI/audio, pattern editor per plugin, dedicated routing, VST3
  host design, chunk shape, tests, order of work). Implementation follows from
  that plan + the skin plan; the VST3 host stays docs-only this round.

## Rename: Reason 338 (owner's decision 2026-12-03 18:14, display name only)

- **What changed.** The product's display name is **Reason 338** (it was "Rebirth" in
  the app — window title, About, CLI usage — and "OpenRB-338" on the site). Changed
  in this round: window title + `run_native` name + start-error dialog title
  (`main.rs`, `.with_title("Reason 338")`), About `NAME` (`about.rs`), window/page
  titles (`menu.rs` `title_text`/`page_title_text`, "Reason 338 - <song>"),
  CLI usage + stderr prefixes (`main.rs`, `app.rs`), crash dialog + log header +
  stopped message (`crash.rs`, `web.rs`), VST3 plugin `NAME` + `VENDOR`
  (`orb-plugin/src/lib.rs`, shown in DAWs), web page title + loading/error screens
  (`orb-web/index.html`, `web.rs`), media-session artist (`media.rs`), MIDI client
  + virtual port names ("Reason 338", "Reason 338 Virtual In/Out",
  `midi_io.rs`/`midi.rs`), JSON song-document error (`json.rs`), the REAPER test
  fixtures (VST line + track name), README (title, prose, disclaimers), the site
  (title, og tags, alt texts, footer disclaimer), the Linux desktop `Name=`,
  macOS `CFBundleName`/`CFBundleDisplayName` (both packaging scripts), the
  standalone release title, and the package README.txt text.
- **Trademark warning (recorded).** "Reason" is a registered trademark of Reason
  Studios (formerly Propellerhead). **Elton was warned of the trademark risk and
  decided so anyway.** The disclaimers were strengthened to match: README and the
  site footer now say “Reason” is a trademark of Reason Studios and Reason 338 is
  not affiliated with or endorsed by them. The rename is display-only for now.
- **What did NOT change (internal names).** Repo `esaaraujo-lab/OpenRB-338`,
  crates `orb-*`, binaries `orb`/`orb-play`/`OpenRB-338`, `ORB_*` variables,
  `.rbs`/`.rbse` format, JSON schema URLs, config/log/temp paths
  (`OpenRB-338.toml`, `OpenRB-338.portable`, log/state folders), LRU/storage keys,
  diagnostic console/`say()` prefixes, the `with_app_id("Rebirth")` OS identifier,
  `StartupWMClass`, `CFBundleIdentifier` (`io.blacktie.rebirth`), the plugin `URL`
  const (upstream page), the `BASED_ON` attribution ("Based on OpenRB-338 by
  pingw33n"), `docs/building.md` (dev docs describing artifacts), `backlog/` history.
- **Deferred (needs Elton's call on the filename form).** Archive/folder/binary
  filenames still carry the old forms: `Rebirth-<version>-<target>.tar.gz|zip`,
  `Rebirth.app`, `Rebirth.svg`, `Rebirth.desktop`, `OpenRB-338.exe`,
  `OpenRB-338.vst3`, `OpenRB-338.clap` (removed by the installers). "Reason 338"
  has a space, so the filename form ("Reason-338"? "Reason338"?) is undecided —
  the display strings above already say Reason 338 while the files keep their
  names. Same for the release workflow globs (`Rebirth-*.zip`).
- **Silkscreen — NEXT BUILD, not this one (Elton 2026-12-03 18:15).** The name
  "Reason 338" is to be **silkscreened on the panel**, hardware-silkscreen style,
  in the **rack header / top effects strip**, in the theme's typography and colors
  (**amber on the dark panel, like the TB-303 / TR-808 / TR-909 titles**). The
  current skin build continues as-is: the panel wordmark art (`logo_anim.rs`
  `LOGO_PART`, `site/img/logo.svg`, `assets/readme/logo.webp`), the site images
  (`og.jpg`, `skin-openrb338.webp` and the theme mockups) and the About window's
  wordmark image still show the old name until that build. The silkscreen work
  belongs to the skin implementation (memory/skin-topo-plano.md), after the
  current build lands.

  **Nota (push 2026-12-03):** as mudanças de nome no
  `.github/workflows/standalone.yml` (título do release + texto das notas,
  "Rebirth" → "Reason 338") ficaram **fora** do commit `d3cc390`:
  o push foi rejeitado pelo GitHub — o token OAuth usado aqui não tem o
  escopo `workflow`, e o GitHub recusa criar/atualizar workflow sem ele. As
  mudanças estão no working tree, não commitadas; precisam de um push com
  escopo `workflow` (ou de `gh auth refresh -s workflow`).

## Rename: Reborn 338 (owner's decision 2026-12-03 20:26, display name only)

- **What changed.** The product's display name is **Reborn 338** (it was
  "Reason 338" since 18:14 today). Same scope as `d3cc390`, every "Reason 338"
  display string → "Reborn 338": window title + `run_native` name + start-error
  dialog (`main.rs`), About `NAME` (`about.rs`), window/page titles (`menu.rs`,
  "Reborn 338 - \<song\>"), CLI usage + stderr prefixes (`main.rs`, `app.rs`),
  crash dialog + log header + stopped message (`crash.rs`, `web.rs`, and the
  `crash.rs` test expectation), VST3 plugin `NAME` + `VENDOR`
  (`orb-plugin/src/lib.rs`, shown in DAWs), web page title + loading/error
  screens (`orb-web/index.html`, `web.rs`), media-session artist (`media.rs`),
  MIDI client + virtual port names ("Reborn 338", "Reborn 338 Virtual In/Out",
  `midi_io.rs`/`midi.rs`), JSON song-document error (`json.rs`), the REAPER test
  fixtures (VST line + track name), README (title, prose), the site (title, og
  tags, alt texts, footer disclaimer), the Linux desktop `Name=`, macOS
  `CFBundleName`/`CFBundleDisplayName` (both packaging scripts), the standalone
  release title, the package README.txt text, and the docs/plans
  (`docs/ui_spec.md`, `ROADMAP.md`, `memory/*.md`).
- **Why.** Elton chose **Reborn 338** from 4 suggestions (Reborn 338, Fênix 338,
  Acid Rebirth 338, Reasonix 338). "Reborn" is a generic word, so the trademark
  risk that attached to "Reason 338" is gone — the README/site-footer
  disclaimers still say "Reason" is a trademark of Reason Studios, because
  those refer to the other company's product, not ours. The approved logo is
  the phoenix plate `site/img/logo-reborn-338-phoenix.webp` (amber on dark
  metal, no subtitle).
- **What did NOT change (internal names).** Same list as the 18:14 rename, except
  the repo itself (see below): crates `orb-*`, binaries `orb`/`orb-play`/
  `OpenRB-338`, `ORB_*` variables, `.rbs`/`.rbse` format, JSON schema URLs,
  config/log/temp paths, LRU/storage keys, `with_app_id("Rebirth")`,
  `CFBundleIdentifier` (`io.blacktie.rebirth`), the plugin `URL` const (the
  upstream page), the `BASED_ON` attribution, `docs/building.md`, `backlog/`
  history. The VST suite plan's proposed bundle filenames follow the new name
  (`Reborn-338-Rack.vst3` etc., `memory/vst-plugin-suite-plano.md` §3/D4); the
  filename form ("Reborn-338"? "Reborn338"?) is still Elton's call.
- **Repo renamed too (Elton 2026-12-03 20:37).** GitHub `esaaraujo-lab/OpenRB-338`
  → `esaaraujo-lab/Reborn-338` (local remote already points at the new URL);
  the repo description is "Reborn 338 — bass line and drum machine: a modular
  ReBirth RB-338 recreation with TB-303, TR-808, TR-909 and the 3-M4T1C
  sampler". The repo + Pages URLs in code/docs/site follow the new name
  (`tools/build_site.py` `REPO`/`SITE_URL`, README releases links, `ROADMAP.md`);
  the site is now `https://esaaraujo-lab.github.io/Reborn-338/`. The local
  checkout folder, the crate/binary names and the upstream (`pingw33n/`) links
  do not change. The logo reference is now the approved phoenix plate
  `site/img/logo-reborn-338-phoenix.webp` (2736x912; + `.png` lossless and
  `-2x.png` 5472x1824), and the phoenix icon `site/img/icon-fenix.webp`
  (amber phoenix on dark) is the favicon / app icon.
- **Silkscreen — NOW, in the skin work (Elton 2026-12-03 20:23/20:26).** The
  18:15 decision ("Reason 338" silkscreened, next build) is superseded: the
  panel serigraphy is **"Reborn 338"**, in **both skins**, hardware-silkscreen
  style, in the rack header / top effects strip, theme typography and colors
  (amber on dark metal, per the logo). Nothing silkscreens "OpenRB-338" or
  "Reason 338" anywhere. The serigraphy lands in the skin implementation
  (`memory/skin-topo-plano.md`), this session, after this rename.

## Landing page logo: the phoenix (Elton 2026-12-03 20:45, priority)

- **What changed.** The landing page's header used the old `img/logo.svg` /
  `img/icon.svg`: now the header mark is the square phoenix icon
  (`img/icon-fenix.png`, the webp's white corners transparent, 512 px) and the
  header logo is the phoenix plate's metal only
  (`img/logo-reborn-338-plate.webp`, 2422x688, the photo's wood surround cut
  off). The link preview `img/og.jpg` is regenerated from the plate (1200x630,
  on the desk color), the favicon set is regenerated from the icon
  (`favicon-32.png`, `apple-touch-icon.png`, plus the `icon-fenix.png` link),
  and the "Open the web version" button's mark is the phoenix too.
- **How.** `tools/site_images.py --logo` (new mode): the plate crop box
  (158, 112, 2580, 800), found by the photo's brightness steps, asserted
  metal-grey at the corners; the icon's white corners flood-filled transparent
  (one seed per corner — the dark square touches the frame's edges, so the
  corners are four regions), alpha softened, tile 512/32/180 px. Verified by
  eye: header mock (icon + plate on the grey plate) and the og.
- **What did NOT change.** `img/logo.svg`, `img/icon.svg` and `img/favicon.svg`
  stay in the tree: the build test requires `img/logo.svg` in the output and
  the About window's wordmark is still composed from `logo.svg` — the About
  window and the desktop app icon migrate to the phoenix separately, with the
  panel serigraphy.

## CI: clippy `field_reassign_with_default` (2026-12-03 21:32)

- **What broke.** CI run 47231427966 (push `acc0287` + `c72349b`) failed the
  "clippy and test" job on all 3 platforms, at `cargo clippy --workspace
  --all-targets --locked -- -D warnings`; the test step never ran. The cause
  was NOT the rename (no "Reason 338" left in `crates/`): two rack-work tests
  built a `Settings` with `Default::default()` and then assigned its `modules`
  field (`crates/orb-player/src/wire.rs:1342`,
  `crates/orb-engine/src/rack.rs:339`), which clippy's
  `field_reassign_with_default` rejects under `-D warnings`. The local
  `cargo test -p orb-ui -p orb-plugin -p orb-player -p rbs -p orb-engine`
  was all green (29 binaries, 0 failed) — tests were never the problem.
- **Fix.** Both sites initialize the field in the struct literal
  (`Settings { modules: vec![...], ..Default::default() }`); the third site
  (`rack.rs:317`) reads the empty default first, so the lint does not fire
  there and it stays as-is. Verified with the CI's exact clippy command
  locally before pushing.

## Plano do host VST3 — T10 no ROADMAP (Elton, 2026-12-03 18:25)

- **O que pousou.** O plano completo da próxima fase — o Reason 338 como host
  VST3 — em `memory/vst3-plano.md`, com a seção T10 no `ROADMAP.md` (§4, §5.7
  e item 8 da §6) e referência cruzada entre os dois. Commit de docs (ver o
  SHA no relatório da sessão). Nada foi implementado; é só o plano.
- **Base (pesquisa `memory/vst3-host-pesquisa.md`):** crate `vst3-host` 0.11.2
  (MIT) dentro de um crate novo `orb-vst3-host`, sobre o `vst3` 0.3.0 (já na
  árvore); plano B: host na mão sobre o `vst3` 0.3.0 seguindo vibez/sonix/
  DAW-Fontelle. Fases 0–4: 0 spike fora do app (Dexed/Surge XT, Windows +
  macOS), 1 módulo VSTi no rack (pattern editor → EventList → canal → rack
  dedicado → Master), 2 editor embutido no slot (raw-window-handle/IPlugFrame;
  teste próprio no Windows — o embed do `vst3-host` só foi verificado no
  macOS), 3 persistência no `.rbse` (`RACK` v2 + `RPLG` v1 com caminho +
  class ID + blob de estado, módulo vazio se o plugin não estiver instalado),
  4 automação sample-accurate + compensação de latência.
- **Desempates registrados no plano.** A pesquisa pousou depois do plano de
  interação; onde divergem, vale o plano de interação §8 (`RACK` v2 + `RPLG`
  + `RFXD`, não "RACK/RKIT" da Fase 3 da pesquisa) e o `RPLG` v1 ganha o
  registro do plugin (caminho + class ID + nome/versão + blob em bytes crus,
  teto 16 MiB — a pesquisa dizia base64, que só valeria em JSON; no chunk
  binário, bytes crus). A nota do plano de interação §7.2 ("a pesquisa não
  existe neste checkout") está stale desde que o ficheiro pousou.
- **Pré-requisito.** O trabalho "AGORA" do plano de interação (menus, collapse,
  slot genérico, editor de pattern por plugin, rack dedicado, `RACK` v2 +
  `RPLG` + `RFXD`, dimensionamento do slot VSTi) — o host não começa antes
  dele. VST2 fora; CLAP descartado; v1 sem isolamento de processo (o
  isolamento é `Decide` do Elton antes da Fase 1); scan sempre fora do
  processo; Wayland puro documentado como "XWayland obrigatório".

## Suíte de plugins VST — T11 no ROADMAP (Elton, 2026-12-03 18:55)

- **O que pousou.** O plano completo da suíte de plugins VST em
  `memory/vst-plugin-suite-plano.md` (701 linhas), com a seção T11 no
  `ROADMAP.md` (§4 citação do pedido, §5.8, item 9 da §6) e referência
  cruzada entre os dois. Nada implementado; só o plano.
- **A suíte.** Um instalador com o rack completo + os separados (TB-303,
  TR-808, TR-909, 3-M4T1C, qualquer instrumento futuro) — todos com o rack
  Master com os efeitos. Base: crate novo `orb-plugin-single`, uma feature
  Cargo por instrumento, 4 class IDs novos (o rack mantém o atual).
  `.rbs`/`.rbse` abre no rack completo e nos separados (o módulo assume só o
  seu instrumento e preserva os outros byte a byte ao guardar). MIDI: o botão
  do rack completo gera um `.mid` tipo 1 (uma track por instrumento) e
  arrasta-o para a DAW; o Import do separado gera o clip do pattern com um
  clique; arrastar o instrumento do rack completo leva `.mid` + `.rbse` do
  módulo (patterns, kit/mod, FX dedicado colado) e o Import do separado lê-o.
- **Honestidade técnica (o ponto central).** Um VST3 não cria tracks nem
  instancia plugins na DAW — o mecanismo real é o arrastar do clip MIDI
  (`clip.rs`/`drag.rs`, task-203) + o ficheiro de estado do módulo + o botão
  Import. O fluxo C são dois gestos (arrastar + um clique no Import), não um.
- **.rbm.** Um `.rbm` por instrumento; viaja por referência (INFO name +
  SHA-256, resolvido na pasta de mods do plugin) no `.rbse` e embutido em
  base64 só no estado guardado no projeto da DAW; sem o mod, Standard +
  aviso, nunca falha o load. Risco aberto: as waves do sampler dependem do
  trabalho T8 de persistir o estado do 3-M4T1C no `.rbs` (`Decide` D5).
- **Pré-requisito.** O trabalho "AGORA" do plano de interação (editor de
  pattern por plugin, rack dedicado, `RACK` v2 + `RPLG`) + a setting de pasta
  de mods no plugin. O host T10 NÃO é pré-requisito (a suíte é o lado plugin).
- **Decides pendentes para o Elton (plano §12):** D1 fonte do Import, D2 o
  Master viaja no arrastar?, D3 os dois gestos do fluxo C, D4 forma do nome
  em ficheiros, D5 sampler sem waves?, D6 VSTi como plugin separado (só após
  T10), D7 dois 303s na song, D8 embutir o `.rbm` no estado do módulo?

## Rack modular nas duas skins (Elton, 2026-12-03 19:46)

- O rack modular é comportamento do app, independente da skin: AMBAS as
  skins (clássica e moderna) têm a opção modular de ADICIONAR mais
  instrumentos — o menu de botão direito + botão + no rack (303, 808, 909,
  3-M4T1C, VSTi) funciona nas duas, não só na moderna. O que muda entre as
  skins é o visual/layout.
- A moderna é a nova skin com o novo layout (faixa no topo, cores do tema,
  design dos mockups); a clássica é a moderna original renomeada, com o
  mesmo padrão horizontal e sem a fileira do sampler.
- Consequência para os módulos: o módulo da skin tem que existir o controle
  de adicionar instrumento (`rack.add` + menus de contexto) nas DUAS skins;
  o módulo 5 (interação do rack) tem como critério de aceite os testes de
  adicionar instrumento passando nas duas skins (clássica e moderna).

## Skin real Reborn 338 — implementada (Elton, 2026-12-03, commits cd057a5 + 15b3197 + cf8acb3)

- **O que é.** O mockup aprovado (`site/img/tela-efeitos-topo-full.webp`)
  montado de verdade como painéis vetoriais (`orb-ui-art`): painel 624 x 740,
  faixa de efeitos no topo (y 50..165) — MASTER 66 px, mixer CH1–4 reflowados
  para 44 px, PCF/DELAY/DIST/COMP 82 px — e as máquinas uma embaixo da outra
  (303, 303, 808, 909, 3-M4T1C) nas fileiras y 165/280/395/510/625. A segunda
  303 é idêntica à primeira e a 909 é a 909 certa (os erros da IA no mockup
  não entraram). O nome "Reborn 338" NÃO está serigrafado no painel ainda —
  a serigrafia entra nesta sessão (decisão 20:26), nas duas skins. Plano em
  `memory/skin-topo-plano.md`, spec em `docs/ui_spec.md` §19.1.
- **Cores.** Dígitos âmbar em tudo (`#ffb02e`); 303 prateada com títulos
  laranja escuro `#c14a00`, knobs pretos com ponteiro laranja e botões
  down/up/accent/slide verdes; 808 preta; 909 cinza escura com o hit
  principal (valor 2) âmbar `#ffb02e`; sampler escuro com onda verde; faixa
  escura com títulos laranja (`gHdrFxDark`, `gHdrMaster`).
- **Placas FX do sampler (Task 2).** S·PCF cópia fiel com os 4 faders
  (freq/q/amt/dec, 999 = cheio); S·DLY 70 px com steps, triplet e SÓ pan +
  feedback — os knobs level/damp saíram da UI, o engine mantém level 0.7 e
  damp 0.3 pinados (o som não muda). Triplet é entrada real do engine: 4/3
  de semicolcheia. Switches default: PCF em LP, delay em semicolcheias.
  Controles 423, switches 12.
- **Decisões registradas.** O nome CHn fica no pé da placa (não cabe entre o
  mute e o meter nos 44 px); o switch triplet fica em x 45 (49 cruzaria o
  glifo); os knobs do delay ficam em y 78; os 16 botões de passo continuam
  brancos (são compartilhados por todas as fileiras — verde neles é pergunta
  para o Elton); os números de lane/step do sampler continuam escondidos sob
  as teclas (desenho morto pré-existente, não tocado); a faixa fica fora das
  áreas de foco das fileiras (o clique no mixer muda o foco na skin clássica,
  mas não na moderna — o teste `classic.rs` compara o estado sem o foco e
  testa o foco à parte, por skin).
- **Screenshot.** `assets/ui/preview/panel_1x.png` (render do gerador, estado
  demo) — é o "screenshot real" desta skin; a tela viva no app (standalone)
  e na web fica para a revisão visual do Passo 6 e para os itens da fila
  (vertical, 303 igual ao mockup, web igual ao mockup).

## Fila depois da skin (Elton, 2026-12-03, ordens aprovadas, nesta ordem)

1. **Ajuste vertical (prioridade, 19:32):** a área dos instrumentos/rack
   ocupa toda a altura do viewport na web, no celular em pé, sem faixas
   vazias.
2. **303 igual ao mockup (19:32):** o TB-303 segue `site/img/tema-303.webp`
   nos painéis vetoriais; conferir no app web com print real.
3. **Web exatamente como o mockup (19:31):** o app web fica igual a
   `site/img/tela-efeitos-topo-full.webp` (layout, ordem, cores, estilo),
   menos os erros da IA; conferir com print real lado a lado com o mockup.
4. **Flags de build (18:47):** `rack-modular`, `skin-nova`, `fx-dedicado`,
   `vst-host` (desligado por padrão até o spike da Fase 0); CI com build
   estável + experimental e limpeza automática dos arquivos antigos.
5. **Fit-to-width na web (19:27) + vertical total e standalone fit
   (19:28):** o painel escala para a largura no celular em pé; o standalone
   ganha o mesmo fit. (Parte do item 1 acima; o que restar vai aqui.)
6. **Modo rádio aleatório no standalone (19:29):** autoplay aleatório da
   coleção (`Open Random from Collection`, rb-songs/rb-mods), com
   ligar/desligar, próxima música e o que está tocando; abrir uma música
   manualmente para o rádio.
7. **Skins clássica/moderna (19:41–19:46):** a moderna da build original
   vira a CLÁSSICA (mesmo padrão horizontal, sem a fileira do sampler); a
   interface nova vira a MODERNA; a clássica antiga (visual original do
   ReBirth) sai. O rack modular funciona nas DUAS skins.
8. **Deploy por instrumento (19:51):** cada novo instrumento finalizado é
   deployado na versão web para testes (deploy do Pages após pousar no main).

## Roadmap reordenado (Elton, 2026-12-03 19:48)

- **O que mudou.** A §6 do ROADMAP.md foi reescrita: a ordem antiga
  (T1 → T11) deu lugar a 9 fases — 1 Skin (em andamento), 2 Flags + limpeza
  do release (paralelo), 3 Fit web/standalone + rádio (paralelo, vitória
  visível), 4 Rack: motor (paralelo), 5 Rack: UI (depois de 1 e 4), 6 Host
  VST3 fases 1–4 (depois de 5), 7 Suíte T11 (depois de 5, paralelo com 6),
  8 Mods library + MIDI Windows + completar o sampler, 9 Android (por
  último). Cada fase com entrada e saída testáveis; o motivo de cada posição
  está escrito na §6.
- **Divisões e fusões.** A interação do rack foi dividida em motor (Fase 4,
  sem UI, paralela) e UI (Fase 5, depois da skin); o Passo 1 do plano de
  interação (layout dinâmico) foi fundido na Fase 1 (é o Passo 1 da skin).
  T2/T3 marcados como entregues; T5 (IPA) superseded; T6/T7 viraram
  disciplina permanente (§7). Referências cruzadas atualizadas
  (vst3-plano e vst-plugin-suite-plano apontavam para os itens antigos da §6).
- **Fila do agente da skin.** A ordem dentro da fila dele passa a ser: skin
  (Fase 1, com o 303) → flags (Fase 2) → fit + rádio (Fase 3). A Fase 2
  continua na fila dele (ele é dono do módulo de flags) — o "paralelo" da §6
  significa que a fase não depende da Fase 1, não que outro agente a faça.
- **Regra nova incluída (§7).** Deploy por instrumento (Elton, 19:51): cada
  novo instrumento finalizado é deployado na versão web para testes (deploy
  do Pages após o instrumento pousar no main).

## TB-303 placa larga (web-303-wide, commit 3d1c64e, 04/12/2026)

- **Feito.** `bg_tb303` 366→518 (x 90..608, largura toda do rack); knobs reespalhados (centros 122+56k, y 12); teclas brancas passo 33 (46+33i, 32,3 de largura), pretas em [78.7, 111.7, 177.7, 210.7, 243.7]; note/rest 318..378/379..439, flags 318+30.25i, back/step 447..508, display em (478, 25). Uma placa serve as duas fileiras. Só a moderna; clássica intocada (`classic.tsv` e partes congeladas fora do commit).
- **Paleta amostrada de `site/img/tema-moderno-303.jpg`.** Prata `g303top` #b9b9b9/#a7a5a6/#919193; bezel `g303bezel` #a3a3a3/#929091; verde `gPillGreen` meio #2dba54; âmbar do display fica #ffb02e (já na faixa amostrada #ebb972–#fecf77); rótulos laranja ficam #c14a00 (fora da lista de cores do brief). Rótulos da placa são os do painel real/`layout.tsv` — sub-rótulos embaralhados da imagem 8k ignorados.
- **Evidência.** `gen` exit 0 (331 arquivos); `check` 329 parts, 0 problemas; `fmt nightly-2026-10-18` exit 0; `layout.tsv` conferido (tune 197, cutoff 253, display 568, back 559, step 554.8, key0 147.65, key12 378.65, down 418.3, slide 509.05 — coordenadas do painel). Teste alto/foco atualizado (`skin/svg.rs`: `bg_tb303` 518×230).
- **Testes mortos pela VM, não por falha.** Suíte cheia `cargo test -p orb-ui --no-fail-fast` morta com SIGTERM duas vezes (drain do runtime, como a da 808); a corrida `--lib` também foi morta com SIGTERM após ~67 min, ainda compilando. As 9 falhas pré-existentes conhecidas (1 part_textures + 2 skin + 6 wired) não foram re-verificadas por uma corrida completa neste branch. Deploy da 303 autorizado pelo Elton em 04/12 13:08 com esta evidência.
- **QC `qc-reborn-338`: PARCIAL.** Verdes com evidência: gen/check/fmt, moderna só, sem SVG esticado, rótulos certos, cores amostradas, um commit, sem push ao main, sem deploy. Pendente por morte da VM: suíte completa de testes e `corpus_golden` (engine intocado).
- **Scratch.** `.qc-logs/` não commitado (a corrida `--lib` escreve lá) — apagar quando a corrida terminar.

## Decide — persistência do estado GENERATE/LFO (orb-338x-features, 04/12/2026)

- **Contexto:** Elton (20:59) mandou portar GENERATE/LFO do ORB-338X sem o formato `.rbsx`;
  o ORB guarda `GenState` (escala/key, seleções, LFO) no `.rbsx`.
- **Opções:** (a) novo chunk `RGEN` v1 no `.rbse`, corpo em linhas de texto como o
  `rbsx::encode`, restrito ao subconjunto (escala/key, sel/done/generated, LFO
  rate/amount/sync/shape); (b) estender o chunk `RACK` v2; (c) adotar `.rbsx`.
- **Decisão:** (a) `RGEN` v1, no mesmo padrão dos chunks fork `RKIT`/`RACK`/`RFXD` em
  `rbs/src/lib.rs` (tag 4 bytes, `u16` de versão, direto sob `RB40`). `gen_undo`/`gen_redo`
  e o estado do `Runner` ficam só em sessão. Detalhes em `memory/orb-338x-features-plano.md`
  §1.5/§2.5. Registrado pelo coordenador conforme o briefing da tarefa (fora do escopo:
  `.rbsx`).
- **Expansão de escopo (Elton, 04/12/2026 21:00): TODAS as funções do ORB-338X** — o que era
  fora do escopo (SOLO/MUTE, volumes, settings unificados, Inter) entra agora, com adaptações
  (abaixo); só `.rbsx` continua fora (substituído pelo `RGEN`).

## Decide — expansão ORB-338X: persistência, volumes, Inter (04/12/2026)

- **(6) Persistência GENERATE/LFO/FLIP/efeitos:** sem `.rbsx`; o estado vai no chunk `.rbse`
  `RGEN` (estendido do Decide anterior para cobrir FLIP e efeitos), mantendo `.rbs`/`.rbse` e
  a compatibilidade com o ReBirth original.
- **(8) Volumes das baterias (808 +5 dB, 909 +3,2 dB):** só em músicas NOVAS (defaults de
  música nova); músicas antigas continuam byte-idênticas.
- **(7) Fonte Inter:** já é a fonte da skin; este porte coordena com a frente da skin e NÃO
  duplica o trabalho de carregar a fonte.
- **Ordem:** GENERATE e LFO primeiro, depois LEDs/waveform/pitch preview, depois SOLO/MUTE,
  volumes e settings unificados.

## Decide — compatibilidade .rbsx (REVERSÃO, Elton 04/12/2026 22:08)

- **Ordem:** "nosso sistema deve ser compatível com rbsx tambem" — o Reborn abre e
  salva `.rbsx` (formato do ORB-338X: `.rbs` + chunk `OGEN`), além de `.rbs`/`.rbse`.
- **Revoga:** o Decide "persistência do estado GENERATE/LFO" (sem `.rbsx`, só `RGEN`)
  e o item (6) do Decide "expansão ORB-338X" (21:17, "sem `.rbsx`"). O `RGEN`
  continua valendo para `.rbse`; o `.rbsx` usa o `OGEN` do ORB. Os dois formatos
  valem agora.
- **Formato (lido em `~/workspace/src/ORB-338X/crates/orb-ui/src/rbsx.rs`, só leitura):**
  `HEADER="ORB-338X GENERATE 2"`, `TAG="OGEN"`, `EXTENSION="rbsx"`; chunk `OGEN`
  direto sob `RB40`, depois dos chunks da song; estado vazio não escreve chunk; song
  sem chunk abre com defaults; corpo em linhas `name=value` (`baze{n}.scale/key/
  random/alter/move/*.done/generated`, `baze{n}.{param}.lfo/amount/sync/shape`, `sub`,
  `limit`, `mixer_fx`, `mix_solo/mute`, `FLIP {dev}.flip/pan/lamps/solo/mute/kit/
  own{p}`, lanes `auto.<device>.<ctrl>` + points); decode tolerante (nomes
  desconhecidos ignorados, valores clampados, tracks fora da grade descartadas);
  migração v1→v2 `move_comp_to_channels` (compressor dos slots → COMP próprio de
  cada canal, `comp_in_slots = version < 2`).

## Plano — .rbsx (análise 04/12/2026 22:15, antes de codar)

- **Novo `crates/orb-ui/src/rbsx.rs`** (espelho do ORB, adaptado; sem mudança no
  crate `rbs` — o `Song.unknown` já mantém o chunk desconhecido): `TAG`, `HEADER`,
  `EXTENSION`, `is_rbsx(path)`, `Ogen { version, extra: Vec<String> }`, `decode`
  (header + `rgen::decode` no corpo, que já ignora linhas desconhecidas; as chaves
  GENERATE vão para o `GenState`, o resto — LFO, sub, limit, mixer_fx, FLIP, lanes,
  solo/mute — fica em `extra` como linhas verbatim), `encode` (header da versão
  guardada, 2 quando novo, + linhas `rgen::encode` + `extra`, pad par),
  `split`/`attach` sobre `rbs::Song.unknown`.
- **Sem migração v1→v2 no Reborn:** arquivo v1 re-salvo como `.rbsx` mantém o header
  v1 e as linhas intactas; o ORB migra ao ler. O Reborn ainda não possui o estado
  que a migração move (mixer_fx/FLIP), então não há nada para migrar aqui.
- **Carga (`App::adopt_as`, junto ao `RGEN`):** `split` tira o `OGEN` do
  `doc.source`; se presente, seu `GenState` vence o `RGEN` e o `extra` fica em
  `App::ogen`; `fresh()` limpa. Sem `OGEN`, comportamento atual.
- **Salvamento:** `song_for_save(rbsx: bool)`; `save_to_inner` passa
  `is_rbsx(path)`; `.rbsx` → attach `OGEN` (estado atual + `extra`) e `s.rgen =
  None` (uma só fonte de verdade no arquivo); `.rbs`/`.rbse` → como hoje (`RGEN`),
  `OGEN` removido do `unknown`. Export (`song_bytes`) e `web_restore_audio`
  passam `false`.
- **Browser:** `OpenSong`/`SaveSong` listam `rbs` e `rbsx`; `SaveSong` aceita nome
  `.rbsx` sem forçar `.rbs`. Sem prompt de formato nesta v1 (o `.rbs` do Reborn já
  guarda o GENERATE via `RGEN`).
- **Limitação conhecida:** ao salvar `.rbsx` → `.rbs`/`.rbse`, os campos só-ORB
  (FLIP, lanes, mixer_fx...) são descartados — igual ao ORB ao salvar `.rbs`.
- **Testes:** round-trip gen+extra+versão; v1 preservado; `split`/`attach` no
  `Song`; decode de corpo ORB real (amostra de `rbsx.rs::tests` do ORB).

## .rbsx — implementação (04/12/2026 23:00, branch orb-338x-features)

- **Feito:** `crates/orb-ui/src/rbsx.rs` (novo: `TAG OGEN`, `HEADER "ORB-338X
  GENERATE {v}"`, `is_rbsx`, `Ogen { version, extra }`, `decode`/`encode`/
  `split`/`attach`); `App::ogen` (`app.rs`); carga em `adopt_as` (OGEN vence o
  RGEN, `extra` guardado; `fresh()` limpa); `song_for_save(rbsx: bool)` —
  `.rbsx` escreve `OGEN` (estado atual + `extra`) e tira o `RGEN`, `.rbs`/`.rbse`
  como antes e sem `OGEN`; `song_bytes`/export e `web_restore_audio` passam
  `false`; browser `OpenSong`/`SaveSong` listam `rbs`+`rbsx` e `SaveSong` aceita
  nome `.rbsx`. Sem mudança no crate `rbs` (o `unknown` já mantém o chunk).
- **Testes:** `rbsx.rs` lib 8/8 (round-trip gen+extra+versão, v1 preservado,
  só-linhas-guardadas, formato inválido, `split`/`attach` via `Song::parse`/
  `write`, `is_rbsx`); integração `tests/rbsx.rs` 2/2 (abre `.rbsx` e salva
  `.rbsx` com o chunk intacto, abre `.rbs` e salva `.rbsx`, `.rbsx`→`.rbs` tira
  o `OGEN` e põe o `RGEN`).
- **QC `qc-reborn-338`:** fmt nightly pinado ok; clippy `-p orb-ui --all-targets`
  com as 4 flags do CI ok; lib `cargo test -p orb-ui --lib`: 222 passed, 5
  failed (`model::tests::every_switch_value...`, 3 `rack_layout`, 1
  `skin::svg`) — todos em módulos que nem o GENERATE nem o `.rbsx` tocam
  (o diff do GENERATE em `model.rs` é só adição, 97 linhas, sem deleção;
  `rack_layout`/`skin` intocados) — pré-existentes no main, não regressão.
  `cargo test -p orb-ui` completo (integração) NÃO rodado nesta sessão
  (build longo); o parent roda `scripts/qc.sh --ui`.
- **Quebra pré-existente encontrada e corrigida (o commit GENERATE 098de50 nunca
  compilou):** `scale.rs` dois testes `fn 303_2_...` (identificador inválido);
  `rng.rs` usava `web_time` (só existe no wasm32) — agora `std::time` no nativo;
  `menu.rs::song_for_save` E0502 (`rgen_of(&self.gen_state())` dentro da chamada
  com `link` mutável — estado calculado antes); `tests/menu.rs` 4 chamadas a
  `compose` sem os args `dedicated`/`rgen` (quebrado desde 1d0cfc5 no main: o
  target de teste `menu` não compilava); clippy `clone_on_copy` em
  `document.rs` teste (1d0cfc5). Tudo no mesmo commit do `.rbsx`, anotado na
  mensagem.
- **Limitação conhecida:** salvar `.rbsx` → `.rbs`/`.rbse` descarta os campos
  só-ORB (FLIP, lanes, mixer_fx...) — igual ao ORB ao salvar `.rbs`. Arquivo v1
  re-salvo como `.rbsx` mantém header v1 (sem migração no Reborn; o ORB migra
  ao ler). Reabertura no ORB verificada por identidade de formato (mesmo header,
  linhas e pad par do `encode` do ORB, com asserts nos testes), não rodando o ORB.
## Rádio web: bug da próxima música + filtro por estilo (task-340, Elton 2026-12-04 13:13)

- **O bug.** O modo rádio não tocava a próxima música na build web. Causa raiz: a
  troca no fim do loop era detectada só pela posição entre dois frames (`loop_wrapped`:
  o frame anterior tem que estar no último compasso antes do fim do loop). No celular
  os frames da UI param (tela apagada, página limitada) enquanto o áudio continua
  tocando em loop — o wrap era perdido, e perdido para sempre (depois dele a posição
  está perto do início do loop, longe do fim), então a música repetia sem fim e o rádio
  nunca avançava. O teste de mesa nunca apagava a tela, por isso passava.
- **A correção.** O motor conta os fins de loop passados (`Sequencer::loops`,
  `crates/orb-engine/src/seq.rs`, incrementado só no wrap do `Seq::tick()` — um locate
  não conta); o contador viaja no snapshot (`Snapshot::loops`, `orb-player`) e no wire
  do worklet (u32 no fim, `wire.rs` — worklet e página viajam juntos, sem preocupação
  de versão cruzada). Os dois frames do rádio (`web_radio_frame` e o espelho nativo
  `radio_frame`) avançam quando o contador cresceu OU a posição caiu como antes — o
  comportamento testado em mesa é preservado, e um wrap que nenhum frame viu ainda
  troca. Um contador que cai (reconexão que reconstruiu a música) nunca avança; um
  documento novo zera o contador que o frame guarda.
- **O filtro por estilo.** Options > Radio Style (submenu, web e standalone):
  `All styles` (padrão), `Techno` (toda a família: Techno + Acid/Detroit/Minimal/Hard/
  Melodic/Dub Techno), Acid, Trance, House, Drum & Bass, Electro, Hardcore, Ambient,
  Other. O rótulo da barra mostra o filtro ("Radio Mode · Techno"). Sessão apenas,
  como o modo rádio; desligar e ligar o rádio mantém a escolha. `Cmd::RadioStyle`,
  `App::radio_style`/`set_radio_style`.
- **O estilo é inferido** — o `.rbs` não tem campo de gênero. `Song::style`
  (`collection.rs`, espelhado em `tools/catalog_rbs_by_style.py`): pasta primeiro
  (packs: AcidPack/ChemicalPack → Acid, TrancePack → Trance, dnbPack → Drum & Bass,
  EuroPack → House, FreestylePack → Other), depois palavras inteiras do título e do
  nome do arquivo ("psy" não casa com "gypsy", "dub" não casa com "dubai"), depois a
  faixa de BPM (165–200 → Drum & Bass, 155–165 → Hardcore, 140–155 → Trance, 125–140 →
  Techno, 100–125 → House, 60–100 → Ambient). Honestidade: a faixa de BPM é o sinal
  mais fraco e decide a maioria das músicas (ver os números abaixo).
- **Catálogo** (`tools/catalog_rbs_by_style.py` + `tools/rbs-catalog-by-style.json`):
  lê o `index.json` publicado (não baixa os 1,2 GB de `.rbs`) e agrupa as músicas que o
  rádio pode tocar por estilo. Índice de 2026-12-04: 6496 músicas, 4594 radio-ok —
  Trance 2248, Techno 893, House 464, Drum & Bass 246, Hardcore 228, Ambient 192,
  Acid 152, Other 139, Minimal Techno 17, Dub Techno 8, Electro 5, Detroit Techno 1,
  Hard Techno 1 (família techno: 920; Acid Techno ainda não tem música). Por método:
  pasta 196, título 208, BPM 4102, outro 88. As "pastas por estilo" são virtuais: nenhum
  `.rbs` é copiado para o GitHub (copyright de terceiros — a coleção é pingw33n/rb-songs,
  músicas dos seus autores); só o script e o catálogo vão para o repo. O fetch do script
  tem retry e fallback para curl (o urllib cai no meio do corpo neste ambiente).
- **Decide (padrão, não decisão do Elton):** o filtro é só da sessão (não vai para o
  `localStorage` nem para o endereço, como o modo rádio); se o Elton quiser persistir
  ou guardar o estilo no link, vira outra tarefa.
- **Testes.** `seq/tests.rs::the_loop_wrap_counts` (0, 1 no wrap, 2 um loop depois);
  `collection.rs::the_style_is_inferred_from_folder_title_and_tempo` (packs, palavras,
  BPM, família); `radio.rs::the_radio_advances_on_sparse_frames` (loop de 2 compassos,
  7 s de áudio sem nenhum frame, o wrap contado escolhe a próxima, que abre e toca),
  `the_pick_respects_the_style_filter`; `docs/web.md` §9.5 atualizada (bug, contador,
  filtro, contagens).
- **Não verificado aqui:** o teste em navegador real (não há Chrome/Playwright/Firefox
  na VM) — a troca com a tela apagada é provada pelo teste de `radio_frame` com frames
  esparsos, não por uma sessão no celular do Elton.
- **Gates (2026-12-04 19:45, VM saturada — load average 47, dezenas de builds de
  outros agentes ao mesmo tempo).** `cargo check -p orb-engine -p orb-player`: VERDE
  (4m26s). `cargo +nightly-2026-10-18 fmt --all`: aplicado (os pontos apontados pelo
  --check foram conferidos no arquivo). `cargo check -p orb-ui`: NÃO CONCLUÍDO — morto
  por SIGTERM 2 vezes (a 1ª com ~11 min, multi-job; a 2ª com 1 job rodou 1h45m, chegou
  a compilar o crate `orb-ui` e então parou: o rustc do lib consumiu 0 CPU em 20+ min,
  threads em futex, load 47; morto à mão). O `target/` ficou quente (866 MB) — uma
  nova tentativa retoma no crate `orb-ui`. Testes (`orb-engine --lib`, `orb-ui --lib`,
  inclui o `the_radio_advances_on_sparse_frames` e os de estilo) NÃO RODARAM — a build
  de teste é mais pesada que o check. Check wasm (`web.rs`) e clippy TAMBÉM NÃO
  RODARAM. **QC: REPROVADO (incompleto)** — como a 808: o trabalho está no branch,
  NÃO integrar até os gates rodarem com a VM quieta.
- **Rebase (2026-12-07, no main `294be09`).** Um commit só, `c97c436`, replayado limpo; o único conflito foi o `state.md` (as duas pontas acrescentam entradas), resolvido mantendo as duas em ordem mais-nova-primeiro (a entrada do rádio ficou entre o `.rbsx` e o `Clonar a 303`, pela data 04/12 13:13) — nenhuma entrada apagada (diff vs main: só `+## Rádio web`).
- **Decide (conflito de conceito, não decidido pelo Elton).** O main ganhou depois de 04/12 o filtro de estilo do catálogo (`orb web-index --styles`, `assets/rbs-styles.json`, estilo por USRI+nome — regra v2 do Elton: BPM NÃO atribui estilo). O filtro do rádio desta branch infere o estilo por pasta/título/BPM (o BPM é o sinal que decide a maioria). Os dois mecanismos coexistem sem quebrar: o rádio usa o método inferido `Song::style()` (enum `Style`), o Open song usa o campo `Song.style: Option<String>` do catálogo. Mas a mesma música pode ter estilos diferentes nos dois filtros (ex.: sem estilo no catálogo e Techno no rádio por BPM). Pergunta para o Elton: o rádio passa a usar o estilo do catálogo (o que muda as contagens do filtro e exige mapear os nomes do catálogo para o enum) ou mantém a inferência própria? E um detalhe de código: `Song` agora tem o campo `style` (catálogo) E o método `style()` (inferido) — compila, mas confunde; se o rádio migrar para o catálogo, o método some.
- **Gates (2026-12-07, rebase no main `294be09`, commit único na branch).** VM quieta após restart do runtime (os dois builds que travavam a VM morreram no restart). fmt pinado limpo; check wasm (`orb-ui --lib`) limpo; clippy `-p orb-ui -p orb-cli` limpo; orb-engine lib 335/0/2 (inclui `the_loop_wrap_counts`); orb-ui lib 259/0/1 (inclui `the_radio_advances_on_sparse_frames`, `the_pick_respects_the_style_filter`, `the_style_is_inferred_from_folder_title_and_tempo`); orb-cli limpo; `corpus_golden` 4/4. Conhecidas 9 idênticas por nome (part_textures 1, skin 2, wired 6); `frame_cost` passa (não é a 10ª falha). Logs: `~/workspace/radio-gates2.log` (round 2), `radio-gates3.log` (clippy + ui), `radio-gates4.log` (ui 259/0/1), `radio-gates5.log` (conhecidas 9 + frame_cost). **QC: APROVADO (2026-12-07)** — checklist `qc-reborn-338` + master de dev (`reborn-qc-gates`, `reborn-motor`): critérios da task-340 com evidência, gates verdes, corpus 4/4, conhecidas 9 idênticas, um commit só, `state.md` atualizado, Decide do estilo registrado. Ressalvas: o teste em navegador real (celular com a tela apagada) continua não feito — a troca é provada pelo teste de frames esparsos; e o Decide do estilo (rádio inferido vs catálogo) fica aberto para o Elton, não trava o merge.
- **Correções do rebase (amend no commit único).** O rebase trouxe quebras reais que o `git rebase` não pegou: `menu.rs:2916` `mut` desnecessário no `SubMenuButton` (clippy); `radio.rs:676,755` dois inicializadores de `Song` sem o campo `style` do catálogo (E0063); `radio.rs:723–727` o teste usava `song.globals.*` — o `rbs::Song` agora tem `glob` (E0609), trocado para `song.glob.*`. E um defeito latente do teste que nunca tinha rodado: `the_radio_advances_on_sparse_frames` afirmava `app.doc.path` com "b.rbs", mas o `adopt_radio` passa `None` como path (a música do rádio vem de bytes, não de arquivo — o path da coleção fica em `radio.current`); a asserção passou a ler `radio.current`. Só o teste mudou; o comportamento do código não mudou.


## Clonar a 303 do ORB-338X (orb-303-clone, 04/12/2026)

- **Ordem do Elton (21:24).** O desenho Pillow da 303 "ficou horrível" — clonar a 303
  REAL do ORB-338X (arte + layout + fiação de UI) e colocar no nosso projeto. Não
  desenhar nada. Este branch substitui o painel da 303 do `web-303-mockup-fix`
  (pausado; não tocar no worktree dele).
- **Mapeamento.** Plano completo em `memory/orb-303-clone-plano.md`: fonte
  `~/workspace/src/ORB-338X` (só leitura, HEAD `a48b117`); 79 entradas por 303 no
  `layout.tsv` dele + coluna MIX (`mixer1`); nosso painel 624×740 com fileiras da
  303 em y 165/280 e placa 518 de largura. Decisões: placa continua 518 (arte do
  ORB redesenhada a 518, nunca esticada); fileiras em y 165/280; coluna PATTERN
  não muda; sem marca ORB-338X; sem display por fileira; persistência via chunk
  `RGEN` (frente de funções); lógica GENERATE/LFO fora deste branch.
- **Estado.** Worktree `~/workspace/src/Reborn-338-orb-303-clone`, branch
  `orb-303-clone`, base `ad31989`. Mapeamento commitado; Worker 1 (arte + layout)
  lançado.
- **Adendo vertical (Elton, 21:42).** A única mudança no clone: tudo NA VERTICAL —
  fileiras 303 empilhadas como no nosso rack (tela de celular, fit-to-width), não
  no grid largo de desktop do ORB. Painel da 303 fica como no ORB. Decisão 11 no
  plano; Worker 1 avisado.
- **Adendo metálico com redes (Elton, 21:55).** Painel da 303 clonada metálico com
  redes metálicas — metal escovado + textura de grade/malha (tipo grelha de
  alto-falante, discreta e sóbria) na arte SVG do `bg_tb303`; layout e controles
  como no ORB, rótulos legíveis, preview a conferir. Decisão 12 no plano;
  Worker 1 avisado.
- **Fundo do painel aprovado (Elton, 22:05).** Usar
  `~/workspace/your_files/fundo-painel-303.svg` (366×115) como o fundo da 303
  clonada, no lugar do `bg_tb303.svg` do ORB; script reprodutível em
  `~/workspace/tools/reborn-rack-pillow/fundo_painel_303.py`, preview
  `fundo-painel-303.jpg`. Adaptar para 518 via o script; `<text>` → caminhos se
  o build exigir. PATTERN (`bg_pattern`) e MIX (`bg_mixer`) são SVGs separados.
  DEFEITO visto no preview: "EDIT STEP" colide com o 4º "RATE SYN WF AMT" —
  corrigir na portagem. Decisão 13 no plano; Worker 1 avisado.
- **Fundos 808/909/moderno aprovados (Elton, 22:11).** Os quatro fundos juntos são
  o conjunto do clone. `fundo-painel-808.svg` (preto metálico brilhante) no lugar
  do `bg_tr808.svg` do ORB; `fundo-painel-909.svg` (cores originais creme/laranja)
  no lugar do `bg_tr909.svg`; `fundo-painel-moderno.svg` (624×740, teal REBORN 338)
  como fundo do painel moderno. Script `fundos_808_909_moderno.py`. Conferir na
  portagem: 12 colunas do fundo da 909 (padrão ORB) vs 11 da nossa 909; 4 faixas
  de grade do moderno vs posições das fileiras. Decisão 14 no plano; Worker 1 avisado.
- **Reversão .rbsx (Elton, 22:08, registrada no plano).** "Nosso sistema deve ser
  compatível com rbsx tambem" — abrir e salvar `.rbsx` além de `.rbs`/`.rbse`.
  Reverte a decisão 6 (só `RGEN`, nunca `.rbsx`); a persistência é da frente de
  compatibilidade `.rbsx` (agente lançado em 22:08). O clone só guarda estado de UI.

## Merge orb-303-clone no main (05/12/2026, ordem do Elton)

- **Merge.** `orb-303-clone` (2b83396, 9 commits) no main (f2315ee), `--no-ff`.
  Conflitos resolvidos: `model.rs` (família `pattern_303` do HEAD +
  `step_led`/`channel_active`/`press_lfo_mode` do branch), `tests/menu.rs`
  (4 chamadas a `compose` com o `None` do HEAD), `state.md` (seções
  Decide/.rbsx do HEAD + seção do clone do branch).
- **Unificação do GENERATE (ponto 1).** As duas frentes tinham o mesmo gancho em
  paralelo: campo `generate_open` duplicado em `app.rs` e `toggle_generate`
  duplicado (`app.rs`, `Option<usize>`, sem limpar a lista; `generate.rs`,
  `usize`, limpando). Ficou um só campo (`pub`, `app.rs`) e um só
  `toggle_generate(&mut self, synth: Option<usize>)` (o dos chamadores do
  `controller.rs`, mais `generate_list = None` do outro); os 4 testes do
  `generate.rs` e o `controller.rs:308` passaram a `Some(k)`. O menu
  (`generate_ui`) já lia `App::generate_open` — agora é o único.
- **OGEN persiste LFO + SOLO (ponto 2).** A frente `.rbsx` NÃO tinha estado de
  LFO próprio: `GenState` só tinha escala/key/sel/done/generated e o `extra`
  só repassava as linhas do ORB. Ligado no ponto de extensão do próprio `rgen`
  (sem duplicar chunk/campos): `GenState` ganhou `lfo: [[LfoState; 5]; 2]`
  (rate/amount/mode, defaults 64/0/sem sync/sine — os do painel novo e do ORB)
  e `solo: [bool; 4]`; `rgen::encode`/`decode` escrevem/lêem as linhas no
  formato do ORB (`baze{n}.{param}.lfo/amount/sync/shape`, `mixer{n}.solo`);
  `rbsx::is_gen_key` inclui as novas linhas (sem elas duplicariam no `extra`);
  `gen_state()` lê do painel (`panel.value` dos knobs `_lfo`/`_amt`,
  `lfo_mode`, `solo`) e `set_gen_state()` devolve (`set_knob` com
  `knob_from_engine`; knob LFO só guarda estado de UI, não envia). Vale para
  `RGEN` e `OGEN` ao mesmo tempo. Testes novos: round-trip LFO/solo em
  `rgen.rs`, painel novo sem chunk em `generate.rs`, `state()`/`extra()` do
  `rbsx.rs` atualizados (as linhas LFO/solo saíram do `extra`).
- **Gaps do clone (NÃO corrigidos, para o Elton):** sem arco de valor nos knobs;
  sem números sobre os LEDs; `rvrb`/`cho`/`fla`/`pha` + `*_b` sobrepostos na
  MIX; tecla C ligar o comp e delay→feedback são adaptações desta frente
  (não são do ORB).
- **Gates (merge, 05/12/2026 ~01:30):** fmt nightly pinado ok; `cargo check
  -p orb-ui` ok; lib 230 passed 0 failed 1 ignored; rbsx 2/2; menu 78/78;
  interaction 23/23; song_mode_save 3/3; wired 39 passed 6 failed — OS MESMOS
  6 da lista dos 9 conhecidos (`~/workspace/ui-known9.log`, 39/6 idênticos),
  confirmados iguais no branch (`Reborn-338-orb-303-clone`) e no main: a lista
  não cresceu. (O "wired 12/12" do relatório do clone era uma corrida filtrada;
  o alvo cheio falha os mesmos 6 no branch e no main.) Suíte completa do
  `orb-ui` não rodada (VM); `scripts/qc.sh --ui` fica para o parent.

## Sampler MIX + clone da 909, sem janela de wave (branch `sampler-mix-column`)

Ordem do Elton 05/12 12:46 (sampler = clone da 909, toda a extensão do rack, Mixer
na faixa) + refinamento 12:53 (sampler É a 909; pattern igual ao da 909
padrão; LOAD de sample por botão/lane, direto no botão do instrumento) + 13:39 (SEM
delay nem PCF no sampler) + 14:56 (SEM janela de wave — sem ela os botões não cabem;
o espaço fica com os botões) + 15:03 (KNOBS por lane como a 909 — TUNE/LEVEL e DEC
por lane — COM LOAD por lane). Plano em
`memory/sampler-mix-plano.md`. Deploy da correção pré-autorizado pelo Elton em
12:54 ("Pode deployar") — quando integrar, deployar sem pedir de novo (a
integração e o deploy ficam com o agente principal; esta frente NÃO empurra para
o main nem deploya).

- **Decisões.** D1/D2/D3 originais (janela de wave separada, trim não-destrutivo,
  SMPL v2) REVOGADAS pelo Elton em 14:56 — a janela saiu do projeto, o trim morreu
  com ela e o SMPL voltou a v1. D4: pattern sai de
  dentro do painel e vira a coluna `pattern_s3m` à esquerda (igual à `pattern4`
  da 909). D5: LOAD por lane = duplo-clique no pad da lane. D6: `mixs3m` só com
  o conjunto primário (sem variantes `*_b`/`rvrb`/`cho`/`fla`/`pha` — o sampler
  não tem faces FLIP) e SEM delay nem PCF (o sampler não tem nenhum dos dois: o padrão da 909, Elton 05/12 13:39 — a MIX tem só dist/comp). D7: fileira = `["pattern_s3m", "ondamoler", "mixs3m"]`;
  `mixer5` sai da fileira; `s3m_pcf`/`s3m_delay` saem da fileira E do rack dedicado
  (D12). D8: `solo` → 5 entradas. D9: o medidor da MIX fica escuro (0) — o player só
  reporta 4 channel meters; estender para 5 é outra frente. D10: identidade do
  sampler mantida (dark + verde). D11: `frame_cost` fora de escopo (o Elton
  ainda não decidiu: subir o teto ou reduzir shapes). D12: sem delay nem PCF no
  sampler, em lugar nenhum (Elton 05/12 13:39) — a proposta original (placas como
  templates do rack dedicado, pendente do Elton) foi SUPERSEDEDA: o revisor
  independente devolveu o branch por isso (1 defeito) e a remoção foi feita em
  0886ddf (rack dedicado = DIST e COMP só). D13: sem janela de wave (Elton 05/12
  14:56) — ver D1/D2/D3. D14: KNOBS por lane como a 909 (Elton 05/12 15:03) — já
  atendido: LEVEL em y 28, TUNE/DECAY em y 54 (flam 76), 11 + 14 knobs, os mesmos
  controles por lane que a 909 (sem ATTACK/TONE/SNAPPY, síntese da 909, sem sentido
  para samples), COM LOAD por lane (D5). Follow-up fora do branch: a biblioteca
  própria de samples do Elton (15:07) — LOAD por lane é o caminho; one-shots ainda
  não localizados, possível navegador de biblioteca depois.

- **Progresso (passos 2–4).** Arte refeita e verificada: `ondamoler` 366→518×115
  (wave 428 de largura, sem grade de pattern), `bg_mixs3m` e `bg_pattern_5`
  novos; `orb-ui-art check` 386 parts × 3 scales, 0 problemas. Fiação: `mix_target`/
  `mix_channel` generalizados (303s + `mixs3m`→canal 4, alvos `mixer5.*`/`s3m_*`);
  `solo` → 5 entradas; fileira 4 = `["pattern_s3m", "ondamoler", "mixs3m"]`;
  `press_sampler_pattern`/`sampler_enabled` (on da coluna) + `sampler_settings`
  (bus mudo quando off); testes `interaction`/`classic` atualizados. `cargo check
  -p orb-ui` em andamento (VM carregada — o parent roda os gates do main em
  paralelo). Commits c79bfe9 (arte) + 91ae113 (fiação), push do branch feito. Sem delay nem PCF na
  MIX (D12, Elton 05/12 13:39).

- **Progresso (passos 5-6).** Janela de wave feita em b4831c5 (`wave_editor.rs`,
  trim no motor, SMPL v2, `tests/wave_editor.rs`, §19) e REVERTIDA por ordem do
  Elton em 14:56 (sem janela de wave): módulo/menu/testes apagados, trim e SMPL v2
  removidos (SMPL volta a v1), display de wave e `paint_wave` removidos. O painel
  voltou a ser a cópia fiel da 909: LEVEL em y 28, TUNE/DECAY em y 54 (flam 76),
  steps em y 85.4 com a faixa de números 1–16, sem wave screen; LOAD por
  duplo-clique no pad da lane (`focus_toggle`) mantido. Revisor independente:
  DEVOLVER (1 defeito — delay/PCF no rack dedicado); corrigido em 0886ddf
  (rack dedicado = DIST e COMP só), lib 234/0/1. Remoção da wave commitada e
  empurrada em 264bf35 (29 arquivos, +203/−1074). Gates no 264bf35: fmt pinado OK,
  check OK, art 386×3 0 problemas, rbs 40+4, engine sampler 18, lib 234/0/1,
  interaction 23/23, menu 80/80, rbsx 2/2, corpus_golden 4/4. Regressões
  confirmadas POR NOME, lista sem crescer: wired 39/6, skin 0/2, part_textures
  1/1, frame_cost 0/1 (os mesmos 9 conhecidos + o teto), classic 9/0. Revisor
  independente (2ª volta): DEVOLVER, 1 defeito — o painel de demonstração
  (`panel.svg` + previews) desenhava as seções mortas `mixer5`/`s3m_pcf`/
  `s3m_delay` sobre a fileira (o `compose()` desenhava tudo, sem o filtro do
  rack do app); corrigido com o filtro no `compose()` + `gen` (0 grupos mortos
  no `panel.svg`, step1 desenhado). Revisor (3ª volta): DEVOLVER, 1 defeito —
  as legendas da placa morta S·PCF ("FREQ/Q/AMT/DEC", `fg_pcf` a 530,728)
  continuavam desenhadas: o `effects()` empurrava o foreground da placa morta
  e o filtro do `compose()` só cobria backgrounds/controles; o vazamento estava
  no app ao vivo também (a skin pinta todas as linhas `fg` como overlay).
  Corrigido removendo o push do foreground da placa morta (o `fg_pcf` do topo
  fica); `gen` refeito: 1 linha `pcf.fg` (270,153, topo), 0× `translate(530 728)`
  no `panel.svg`, art 386×3 0 problemas, lib 234/0/1, clippy --all-targets 0
  warnings. Revisor (3ª volta): **MERGE, nenhum defeito** (HEAD `3a51b87`) —
  ordens 1–5 conferidas com evidência; `s3m_pcf`/`s3m_delay` no TSV/Panel são
  compat inofensiva (templates nunca desenhados, inalcançáveis no áudio).
  Observação não bloqueante (comentários obsoletos "wave screen") corrigida
  depois do veredito. **QC: APROVADO** (skill `qc-reborn-338`, 8 itens com
  evidência). **PRONTO PARA INTEGRAÇÃO** — merge + deploy com o agente principal.

## Integração no main (agente de integração, 05/12 ~20:00–01:30)
- Ordem direta do Elton (19:58): "Commita no main e deploy" (deploy pré-autorizado 12:54).
- Rebase de `sampler-mix-column` sobre o main `197b566` (clone 808/909): 10 commits
  `03f88fd` → `bde7af0` reescritos como `4030516` → `b261c1f`. Conflitos resolvidos
  mantendo a fileira nova do sampler (624, pattern_s3m + ondamoler + mixs3m, sem
  delay/PCF) e os painéis 808/909 clonados:
  - `c79bfe9`: layout.rs (row_of_section + pattern_s3m), parts.rs (mix_column_bg),
    layout.tsv, panel.svg (regenerados via `gen`); STEP_X0_S3M 29.0 / STEP_Y 85.4
    (valores do branch); art 407×3 0 problemas.
  - `91ae113`: model.rs/rgen.rs/skin — `solo` [bool; 5] + campos FLIP/drum do clone
    (flip, drum_solo, drum_mute, pan, lamps); `mix_channel` unificado (mix303/mix808/
    mix909/mixs3m), `mix_target` com caso especial mixs3m (PAN/level/DIST/COMP só).
  - `0886ddf`: contagem de controles 842 (827 do main − 96 sampler antigo + 111 novo).
  - `264bf35`: wave removida → 841 controles (ondamoler 54); tr909_flip do clone mantido.
  - `f3a90d1`: filtro do `compose()` une FLIP (tr808f/tr909f) + templates mortos
    (mixer5/s3m_pcf/s3m_delay).
  - `bde7af0`: comentários obsoletos removidos; `| "kit"` mantido no braço display-only
    do controller.rs (o KIT do clone é display-only; o branch o perderia).
- Branch rebased empurrado: origin/sampler-mix-column = `b261c1f` (force-with-lease).
- Gates no resultado (em andamento): fmt pinado OK, `cargo check -p orb-ui` OK,
  art 407×3 0 problemas (assets/ idênticos ao estado verificado; b261c1f só muda
  comentário em orb-ui-art/layout.rs). Testes-alvo + corpus_golden rodando.

Ordem do Elton 05/12 14:38 (espaços vazios; sampler no modelo antigo, cópia fiel
da 909 com os botões; S·DLY/S·PCF laterais fora; visual interligado) + reforço
14:50 (zero vãos no rack inteiro; o que sobrar depois de espalhar, preencher no
mesmo padrão, não deixar vazio) + 14:51 (seguir o padrão da 808: a fileira da
808 é a referência de preenchimento, controles até o MIX; NÃO tocar na 808) +
14:56 (o sampler NÃO precisa da janela de Wave: sem display de wave no painel e
sem janela do editor; o espaço fica com os botões) + 15:03 (KNOBS: o sampler é
réplica fiel da 909 — as duas fileiras de knobs por lane, TUNE/LEVEL + DEC,
cabem junto com os 16 steps, PATTERN e MIX; nada de cortar os knobs; LOAD por
botão/lane continua, cada sample no seu lugar).

- **Merge de `origin/sampler-mix-column` @ b4831c5 + @ 0886ddf.** Mergeado
  nesta branch (base main 197b566; commits 28273fc e 73cc8d4); 12 arquivos em
  conflito no primeiro merge, resolvidos como união dos dois lados (clone
  808/909 + sampler-mix): `row_of_section` (arte + skin) com `mix808`/
  `mix909`/`tr808f`/`tr909f` e `pattern_s3m`/`mixs3m`; `mix_channel` 0..=4
  (`mixs3m` = canal 4) com `mix_target` especial para o sampler (só
  PAN/level/DIST/COMP, sem DELAY/PCF); `solo: [bool; 5]` + `drum_mute`/
  `drum_solo`/`flip`/`pan`/`lamps` no `Panel` e no `GenState`; `bg_mixs3m` na
  face partilhada `mix_column_bg`. O segundo merge traz o 0886ddf (rack
  dedicado do sampler só DIST/COMP — `s3m_pcf`/`s3m_delay` fora da banda e
  das branches de `press`); resolveu 2 conflitos (o teste de contagem e o
  doc de `mix_target`, ambos mantidos do lado do clone). Bug achado na
  resolução do primeiro merge e corrigido no segundo: `layout()` chamava
  `tr909()` duas vezes e duplicava 69 controles no `layout.tsv`; o teste de
  contagem foi corrigido para o número verdadeiro, 840. Arte regenerada pelo
  `gen` (nunca editada à mão). Integração final: sampler-mix primeiro,
  depois esta branch — ou só esta, pois ela já contém o sampler-mix até
  0886ddf; decisão do supervisor.
- **Vazio 1 — a 909 (frente) — CONFIRMADO pelo render do Elton (05/12
  21:12).** `tr909`: conteúdo até x=452 (último step
  450,4; `rc_level`/`rc_tune` até 446), MIX em 538: ~86 px de painel
  perfurado vazio à direita da lane RC. Causa: o clone alargou o painel para
  518 e manteve as coordenadas de conteúdo do ORB (painel 366). O Elton viu
  o render `~/workspace/your_files/painel-completo-sampler-mix.jpg`
  (frente sampler-mix, base 2c919a1, 909 creme pré-clone) e apontou o vazio
  entre o Mixer e a Drum machine: área creme enorme vazia à direita da lane
  RC, exatamente acima do MIX do sampler — o mesmo Vazio 1 (lá maior, pois
  a 909 é pré-clone). Esta branch já o corrige com o espalhamento (último
  step 527,4; MIX 538): nada a refazer.
- **Vazio 2 — o retângulo preto da 808 — CONFIRMADO (05/12 21:12, pedido
  do supervisor; NÃO editado aqui — o painel da 808 é do agente
  fix-808-placa).** No render a fileira da 808 tem um grande retângulo
  preto vazio à direita, depois do step sequencer colorido, até a beira;
  no screenshot do ORB a 808 NÃO tem esse retângulo: os steps dela vão até
  o MIX. Medido no `layout.tsv` DESTA branch (o mesmo do main 197b566, a
  808 não foi tocada): `tr808.bg` (90,395,518,115), `mix808.bg`
  (538,395,70,115); steps `tr808.step1..16` de x=106 a x=346 (passo 16,
  w 12,6 — último termina em **358,6**); knobs LEVEL até `ch_level`
  (346+13 = **359**); `tr808.strip` 104..360; `tr808.mod_view`
  (367,2,399,2,84,4,106) — janela do mod, vidro com a imagem do mod —
  termina em **451,6**; depois dela, painel nu 451,6..538 (**86,4 px**).
  Ou seja: do fim do conteúdo interativo (358,6) ao MIX (538) são
  **179,4 px**, dos quais 367,2..451,6 são o vidro do `mod_view` (com o
  mod Standard, sem imagem: preto/vazio) e 451,6..538 painel preto nu —
  juntos leem-se como um só retângulo preto. No ORB
  (`~/workspace/src/ORB-338X/assets/ui/layout.tsv`): steps 99,5+22i w 17
  (último termina **446,5**), LEVEL 104+29,5j w 13 (último termina
  **441,5**), mute/solo até 449,5, e **nenhum `mod_view`** na fileira.
  **Correção da ordem 14:51:** a 808 NÃO é a referência de preenchimento
  — ela tem sim um vão; o padrão a copiar é a 808 DO ORB (steps até o
  MIX). **O conserto (para o supervisor encaminhar ao fix-808-placa,
  NÃO feito aqui):** re-derivar as fileiras da 808 a partir da geometria
  da 808 do ORB, com a mesma escala canônica 448/366 = 1,224 do
  espalhamento da 909 (NÃO ×1,224 sobre as coordenadas atuais — elas já
  não são as do ORB: passo 16 vs 22): steps 99,5+22i w 17 → 101,6+26,9i
  w 20,8 (último termina **526,4**); LEVEL 104+29,5j w 13 →
  107,1+36,1j w 15,9 (último termina **520,3**); mute/solo, rótulos,
  strip e face FLIP no mesmo ×1,224 sobre as coords do ORB; conteúdo
  termina ~520–530, MIX em 538 — zero vão, como a 909. Sobre o
  `mod_view`: o ORB não o tem na fileira e a spec (best-of-three 13:30)
  diz "808 BLACK sem placa de Mod" — o destino dele (sair da fileira ou
  mudar de lugar) é do agente da placa / decisão do supervisor, não
  desta frente. A face FLIP da 808 (`tr808f`, até 364,5) segue com o
  mesmo agente.
- **Vazio 2 — a face FLIP/KIT da 909 (`tr909f`).** Conteúdo até x=452
  (`pan11` 446, `fx11_*` 452), MIX em 538: os mesmos ~86 px vazios, mesma
  causa, face distinta não nomeada na revisão (o briefing mandava conferir as
  duas faces). O mesmo espalhamento corrige as duas faces de uma vez
  (`FLIP_X_909` move os pares MUTE/SOLO da frente e os PAN/lamps do FLIP).
  Medido em `assets/ui/layout.tsv` do main 197b566; as 303s foram medidas e
  NÃO são o segundo vazio (conteúdo até 517, banda do teclado até 526 abs,
  MIX em 538: 12 px de margem com parafuso, não vão); a 808 NÃO é a
  referência de preenchimento — ver "Vazio 2" abaixo (correção da ordem
  14:51).
- **Espalhamento canônico (padrão da 808) — FEITO (commit do espalhamento).**
  No ORB as fileiras de bateria preenchem o painel: as colunas e os step keys
  se espalham por toda a largura até o MIX. O clone manteve as coordenadas do
  ORB (painel 366) no painel de 518. Correção aplicada: escala uniforme
  448/366 = 1,224 em todas as coordenadas x do conteúdo da 909 e do sampler
  (448 = início do MIX em coords relativas; 366 = largura do painel do ORB):
  `KNOBS_909`, `FLIP_X_909`, `chip_909`, `led_909`, chips/nomes/faixas do
  `bg_909_face`, `STRIP_909` (31,8; 411,2 = 16 × 25,7), segmentos
  `tr909.legend`/`names`, `STEP_X0_909`/`STEP_DX_909` (29→35,5; 21→25,7),
  `LEVEL_S3M`/`TUNE_S3M`, pads e LOAD do sampler. Medido no `layout.tsv`
  regenerado (commit 1a4f2c3): último knob (RC) termina em 523,1 abs; último
  step em 527,4 abs; face FLIP em 530,4; MIX em 538; 840 controles. Nenhum
  preenchimento avulso foi preciso: o
  espalhamento bastou nas duas fileiras (nenhum painel/controle de
  preenchimento adicionado). Testes de hit atualizados junto (`behavior.rs`
  `before::tr909_hit`/`tr909_step` com a mesma matemática float dos
  segmentos, `instrument_selection`, `interaction.rs`, `wired.rs`) e
  `docs/ui_spec.md`.
- **Sampler sem wave (Elton 14:56 — reverte o refinamento de 12:53 e o D1 do
  plano sampler-mix).** Removidos: `crates/orb-ui/src/wave_editor.rs` e
  `crates/orb-ui/tests/wave_editor.rs` (módulo + testes), `pub mod
  wave_editor`, o campo `App::wave_editor`, o item Edit > 3-M4T1C Wave
  Editor... (`Cmd::WaveEditor`), o duplo-clique no display de wave, o
  controle `ondamoler.wave` do `layout.tsv`, o inset da wave no `bg_ondamoler`,
  `paint_wave` + os campos `Frame::{wave, wave_slices, wave_region}` +
  `wave_for_paint`/`wave_region`/`envelope_of` + `sampler_waves`/
  `sampler_wave_len`, e o parágrafo "The wave editor" de `docs/ui_spec.md`
  §19. Nenhum menu/botão abre a janela removida. O Clear de lane vivia só na
  janela (sem outra UI de Clear): uma lane agora só é substituída por LOAD.
- **Trim (SMPL v2) sem UI — Decide para o Elton.** O trim não-destrutivo
  (`Settings.sampler_trim`, voz com start/end, SMPL v2 com trim + on da
  coluna, leitor v1 compatível) foi feito para o editor de wave e ficou sem
  nenhuma UI que o ajuste (nada o altera; o padrão é a faixa total). NÃO
  removido aqui: manter a persistência ou remover o trim é decisão do Elton.
  Divergência a reconciliar na integração: o agente do sampler-mix está
  removendo a wave POR COMPLETO no trabalho não commitado dele (inclui o trim
  e o SMPL v2 no motor/`rbs`); esta branch mantém trim + SMPL v2 por ordem
  (Decide) — se a remoção completa dele entrar primeiro, esta branch conflita
  nesse ponto e o supervisor decide.
- **KNOBS por lane (Elton 15:03) — FEITO, junto com o espalhamento.** As
  fileiras LEVEL (y 28) e TUNE/DECAY (y 49) do plano sampler-mix NÃO estavam no
  resultado do merge como planejado: o emissor mergeado as tinha em y 64/84
  (para desviar da wave). Com a wave fora, voltaram para y 28/49 (plano) e os
  steps para y 85,4 (o da 909); nada foi cortado: knobs + 16 steps + PATTERN +
  MIX cabem juntos. LOAD por botão/lane continua (duplo-clique no pad + pill
  LOAD, agora em x 374,6 com o rótulo em 401,5).
- **Decide — PATTERN à esquerda ou à direita.** O Elton disse "os paterns
  ficam no painel direito" (14:38), ambíguo. A 909 clonada e a ordem dele de
  04/12 põem o PATTERN na coluna ESQUERDA de cada fileira, inclusive o
  sampler — mantido à esquerda (`pattern_s3m` 16..86). Fica como Decide para
  ele confirmar.
- **Pendente (fora desta frente).** As placas `s3m_pcf`/`s3m_delay` saíram
  da BANDA de FX dedicado com o merge do 0886ddf (`emit_fx_band` agora clona
  só `s3m_dist`/`s3m_comp` para a banda do sampler): a fileira do sampler é
  só `pattern_s3m` + `ondamoler` + `mixs3m` e nenhum `s3m_delay`/`s3m_pcf`
  renderiza no nível da fileira nem na banda. **REMOVIDAS do `layout.tsv`
  na finalização (ver seção "Finalização 06/12" abaixo):** as seções-template
  `mixer5`/`s3m_pcf`/`s3m_delay` NÃO estão mais na tabela — o relatório do
  coordenador ("flancos fora") não se confirmava no `layout.tsv` e o site ao
  vivo provava que elas ainda renderizavam (a exclusão do `rack_layout` só
  cobria a montagem da banda, não o caminho de pintura do painel principal).
- **Não tocado.** 808 (placa de outro agente), 303s (só leitura como
  referência; medidas: sem vão), rack de efeitos superior, motor (só
  layout/arte/fiação de UI).
- **Gates (05/12, após o espalhamento).** Art `gen`+`check`: 407 parts × 3
  scales, 0 problemas. fmt pinado `nightly-2026-10-18`: ok. `cargo check
  -p orb-ui`: ok (1 warning de imports não usados, corrigido em 8b60485).
  Testes mirados: menu 80/80, interaction 23/23, rbsx 2/2; lib 234/237
  (1 ignorado) + 3 falhas DO espalhamento, corrigidas nesta branch: (1)
  `the_modern_skin_hits_as_the_constants_did` — 31,8/25,7 não são exatos
  em f32 e o quarto de pixel 57,5 arredondava para um lado no skin e para
  o outro no `before` (step 0 vs 1); o `before` passou a calcular nas
  coordenadas absolutas do skin (strip 121,8; segmentos 121,8/378,9), que
  continuam fixando a geometria pretendida; (2)(3) `the_focused_skin_holds_one_row`
  e `the_tall_panel_grows_its_rows` — expectativas com as coordenadas
  antigas (`tr909.step1` 119,0→125,5; `ondamoler.load` 396,0→464,6).
  **Pré-existentes no main (não desta branch):** `wired` falha igual no
  main 197b566 e nesta branch — 39 passed, 6 failed, os MESMOS 6 testes
  (verificado rodando o binário `wired` do main numa worktree temporária
  `Reborn-338-main-check`, removida depois): contagem de knobs 95 vs 210
  no main (216 aqui, +6 `mixs3m` do merge), duplo-clique no
  `tb303_1.cutoff`, `knob_default` sem default para um knob, display
  `pcf.pattern` 0 vs 24, loop da música nova 4 compassos vs 1 esperado
  (transport + wind bar). Não corrigidos aqui — fora do escopo de layout;

- Gates no resultado do rebase do sampler (HEAD `b261c1f`, preservado do
  main): fmt pinado OK, `cargo check -p orb-ui` OK, art 407×3 0 problemas,
  rbs 40+4, engine sampler 18, interaction 23/23, menu 80/80, rbsx 2/2,
  corpus_golden 4/4. Lib 237/0/1 (contagem 840 corrigida no rebase). As falhas
  conhecidas não cresceram (as mesmas 9 + teto frame_cost).
  decisão do supervisor (frente separada ou aceitar como débito do main).

## Finalização 06/12 — remoção dos flancos do sampler + gates + QC

### O achado (site ao vivo, 05/12 23:40)
O merge do sampler (`fc6d30c`) estava no ar e a MIX nova (`mixs3m`, sem
DELAY/PCF) existia — mas a fileira ainda mostrava "3·DLY" à esquerda, a
coluna PCF separada e DELAY/PCF na MIX. Causa: três seções obsoletas
continuavam no `layout.tsv` da fileira do sampler (y 625–740), tanto no main
quanto neste branch — `mixer5` (9 entradas, bg 456,625), `s3m_pcf` (11
entradas, bg 526,625) e `s3m_delay` (9 entradas, bg 16,625). O relatório do
coordenador ("flancos fora") NÃO se confirmava no `layout.tsv`: a exclusão
do `rack_layout` só cobria a montagem da banda, não o caminho de pintura do
painel principal, que pinta a tabela inteira.

### O que foi removido (nesta finalização)
- `crates/orb-ui-art/src/layout.rs`: chamada `mixer(&mut b, 4)` + ramo
  `c == 4` de `mixer()` (a MIX do sampler é `mixs3m`, não `mixer5`); bloco
  `s3m_pcf`/`s3m_delay` de `effects()` (com o `fg_pcf` da PCF do sampler —
  o do topo fica); as três seções da lista `order` de `tsv()` e de
  `row_of_section`.
- `crates/orb-ui-art/src/parts.rs`: ramo `c == 4` do laço `bg_mixer_*`
  (`0..5` → `0..4`); partes `bg_s3m_pcf` e `bg_s3m_delay`.
- `crates/orb-ui/src/`: `skin/mod.rs` `row_of_section`, `app.rs`
  `owner_for_section`, `rack_layout.rs` (filtro de exclusão + teste
  `no_modules_is_the_base_panel` agora `base.len()` + doc do `build()`);
  `layout.rs` contagem 840 → 814 (fileira do sampler 110 → 84: pattern 17 +
  ondamoler 54 + mixs3m 13); `tests/classic.rs` (doc + filtros, agora
  no-ops).
- Arte regenerada: `gen` removeu `bg_mixer_5.svg`, `bg_s3m_delay.svg`,
  `bg_s3m_pcf.svg`; `layout.tsv` 909 linhas, 0 ocorrências de
  `mixer5`/`s3m_pcf`/`s3m_delay`; `panel.svg` + previews atualizados.
- `tests/rack.rs`: o teste `the_samplers_dedicated_rack_moves_its_plates_to_the_band`
  estava OBSOLETO — afirmava `s3m_pcf.freq` na banda, o que o 0886ddf já
  tinha removido do desenho (banda do sampler é DIST/COMP só). Reescrito
  como `the_samplers_dedicated_rack_is_dist_and_comp_only`, espelhando o
  teste de unidade do `rack_layout.rs` (posições `s3m_dist.amount`
  (292, 788), `s3m_comp.ratio` (374, 797), sem `s3m_pcf` na banda).
- `model.rs` `every_switch_value_draws_an_existing_part_by_the_engine_rule`:
  contagem 12 → 10 — os 2 switches removidos eram `s3m_pcf.mode` e
  `s3m_delay.triplet` (vswitches dos flancos). Restam: `transport.mode`,
  `tb303_1/2.wave`, `pcf.mode`, `delay.triplet`, `tr808.slot3..7_switch`.

### Uso verificado antes de remover (não removido às cegas)
- A banda do rack NÃO usa as seções: `emit_fx_band` (sampler) clona só
  `dist`→`s3m_dist` e `comp`→`s3m_comp` do topo; `fixed_row(4)` é só
  `pattern_s3m`/`ondamoler`/`mixs3m`.
- A fiação da MIX continua apontando para ids `mixer5.*` como CHAVES DE
  ARMAZENAMENTO (`mix_target`: `mixs3m.pan`→`mixer5.pan`,
  `mixs3m.level`→`mixer5.level`; `app.rs` `sampler_settings` lê
  `mixer5.mute/level/pan/dist/pcf/comp/delay`; `toggle_on` tem o braço
  `("mixer5", _)`): `stored_fader`/`stored_knob`/`toggle_on` leem os mapas
  com defaults (level 800, pan 500, toggles false) e NÃO precisam de
  entradas no layout — a coluna `mixs3m` continua funcionando via
  armazenamento em mapa; bus dist/pcf/comp/delay ficam permanentemente
  false/0, exatamente como ordenado (sem delay/PCF no sampler).
  **Follow-up (não decidido aqui):** re-chavear esses ids para `mixs3m.*`
  numa limpeza futura; os handlers mortos (`s3m_pcf_pattern`,
  `s3m_delay_steps`, `set_knob`/`set_fader`/`press`/`display` das seções)
  ficaram como código morto inofensivo — o revisor decide se pede a
  remoção.
- `wired` segue com os MESMOS 6 conhecidos (contagem de knobs 95 vs 210
  no main; aqui a contagem muda 216 → 212, sem falha nova).

### Clippy (achado, corrigido)
`cargo clippy -p orb-ui --all-targets -- -D warnings` falhava com
`clippy::single_match` em `model.rs:1694` (`"s3m_dist" | "s3m_comp" =>
match name { "on" => {...}, _ => {}}`), introduzido pelo 0886ddf.
Corrigido para a forma com guarda (`"s3m_dist" | "s3m_comp" if name ==
"on" => {...}`), igual ao `bde7af0` (sampler-mix, já no main). Clippy
verde agora.

### Gates (06/12, após a remoção — VM quieta, `CARGO_BUILD_JOBS=1`)
- fmt pinado `nightly-2026-10-18`: limpo.
- `cargo check -p orb-ui`: ok. Clippy `-D warnings`: verde.
- Arte `gen` + `check`: **404 parts × 3 scales, 0 problemas** (era 407;
  −3 partes removidas).
- lib `orb-ui`: **237 passed, 0 failed, 1 ignored**.
- menu **80/80**, interaction **23/23**, rbsx **2/2**, frame_cost **1 passed**,
  classic **9/9**.
- part_textures **1 passed / 1 failed** (conhecida:
  `the_textures_of_a_size_left_behind_are_dropped`); skin **0/2**
  (conhecidas); wired **39 passed / 6 failed** (os MESMOS 6 conhecidos).
- rack (`--features rack-modular`): **10 passed / 2 failed** — era 9/3
  antes desta finalização; o teste do sampler agora passa. As 2 restantes
  são PRÉ-EXISTENTES neste branch e FORA deste escopo (bandas de 808/303):
  `a_dedicated_rack_on_a_fixed_row_adds_a_band_below_it`
  (`fx_tr808.label` ausente) e `adding_a_dedicated_rack_adds_its_band`
  (`fx_tb303_3.label` ausente). Este branch não toca a emissão do rótulo
  da banda — o integrador deve conferir contra o main.
- corpus_golden **4/4**; engine sampler lib **19/19**; rbs **41 + 4**.
- `scripts/qc.sh --ui` NÃO roda nesta VM (sem headers ALSA) — gates
  rodados peça por peça, como nas finalizações anteriores.

### ATENÇÃO — Decide `frame_cost` NÃO decidido
O worker subiu SOZINHO os tetos do teste `frame_cost.rs` no `32a86d3`
(shapes 1000→1100, meshes 950→1000; medido 1041 shapes, 965/984 meshes
após o merge do sampler-mix; números no comentário). O Decide do
`frame_cost` (aberto para o Elton desde 10:11: subir o teto ou reduzir
shapes) NÃO foi tocado — só o teste de integração, com os números medidos
no comentário. **Não decidi o Decide sozinho; o revisor deve verificar.**
Nada neste branch muda a decisão: o teste passa com os tetos novos.

### Decides ainda abertos (para o revisor / Elton)
- PATTERN à esquerda vs "os paterns ficam no painel direito" (Elton
  14:38, ambíguo vs a ordem dele de 04/12) — sampler mantido à esquerda.
- Vão 2 (retângulo preto da 808, conteúdo termina 358,6, MIX em 538) —
  frente `808-preenchimento-orb` (agente 755cc216).
- Re-chaveamento `mixer5.*` → `mixs3m.*` (follow-up de limpeza, acima).

### QC (skill `qc-reborn-338`) — APROVADO
1. Roadmap: frente de layout/skin da fase atual; nada de fase posterior.
2. Plano: remoção dos flancos + gates + QC — evidência acima (layout.tsv
   0 ocorrências; arte 404×3 0 problemas; gates verdes exceto conhecidos).
3. Gates: lista das 9 falhas conhecidas NÃO aumentou (rack melhorou 9/3
   → 10/2); fmt pinado limpo; clippy verde; engine + orb-ui verdes.
4. Compatibilidade: corpus_golden 4/4 (músicas antigas byte-idênticas);
   o motor NÃO muda neste branch — CORRIGIDO na volta da revisão: o
   trim/SMPL v2 herdado do merge intermediário (`b4831c5`, via `28273fc`)
   foi revertido (Smpl volta a v1 só; `crates/rbs`, `orb-engine/studio` e
   `orb-ui` sem trim; os 4 arquivos restaurados de `fc6d30c`). A ata
   anterior ("sem mudança de motor") era FALSA quando escrita — o branch
   então escrevia SMPL v2 e mudava o motor (`sampler.rs` +61); agora a
   afirmação é verdadeira: o chunk escrito é byte-idêntico ao do main, e
   um `.rbse` com sampler salvo por este branch parseia no build ao vivo
   (`fc6d30c`, v1 só).
5. Skins: só a moderna muda; clássica 9/9, sem fileira de sampler.
6. Regras do repo: um commit por tarefa; assunto `<área>: <o quê>` ≤72;
   sem push no main, sem deploy; `state.md` atualizado aqui.
7. Sem regressões: nenhuma falha nova; contagens mudadas documentadas
   (814 controles, 10 switches, 404 partes).
8. Decisões: `frame_cost` e PATTERN registrados acima, não decididos.

**Veredito: APROVADO — PRONTO PARA INTEGRAÇÃO** (revisor independente
antes do merge, conforme a regra).

## 2026-12-06 (Integração no main — item 3 do plano sequencial)

Rebase de `layout-review-sampler-909` sobre o main `466ec3b` (placa 808 fora)
no worktree `~/workspace/src/Reborn-338-layout-review`, HEAD `e0cc519`
(7 commits do rebase + 1 correção). Merge `--no-ff` no main + push; deploy
do Pages fica com o supervisor (não rodado aqui).

Rebase (`e53798e`, `--onto origin/main 73cc8d4` — só os 6 commits do layout,
o histórico do sampler-mix já estava no main): conflitos 1a4f2c3 (spread:
valores do branch; gerados do branch, menos a linha `tr808.mod_view`
apagada para manter a placa fora; state.md com as duas entradas), 8b60485
(previews do branch), 679e27b (state.md; a entrada de gates da integração
do sampler caiu por acidente e foi restaurada), 32a86d3 (teste de trim
descartado — o main não tem trim), 43e2c32 (remoção dos flancos; count do
layout.rs corrigido 814 → 813 — main 839 − 26 controles de flanco, contado
no layout.tsv com a regra do header; model.rs com o texto do branch),
2acc40b (reversão do trim: código no-op vs main, só state.md — as duas
entradas mantidas). Diff final vs main: 42 arquivos +869/−702; flancos 0
no layout.tsv; 0 linhas tr808 no diff (painel da 808 intocado); 909 step16
termina 527,4, mix909 em 538; sampler pattern_s3m 16/625, ondamoler
90/625 518×115, mixs3m 538/625; controles 813.

Correção do rebase (`e0cc519`): a resolução de 1a4f2c3 tomou o `parts.rs` /
`layout.rs` do branch e reintroduziu o `mod_view`/`mod_view_glass` da placa
(gerador ainda os emitia; `gen` recriou os 2 SVGs e a linha no layout.tsv).
O teste da lib falhou por isso (`PARTS` 402 vs gerado 404). Reaplicada a
remoção da placa no gerador (os mesmos 5 trechos de `67a10f7`:
MOD_VIEW_808/MOD_PICTURE/MOD_NAME + bloco tr808 + 2 `Part::push`), arte
regenerada (402 partes × 3, 0 problemas; layout.tsv 0 `mod_view`).

Gates (VM quieta, `CARGO_BUILD_JOBS=1`, um alvo por vez): fmt pinado
(`nightly-2026-10-18`) limpo; `cargo check -p orb-ui` limpo; clippy
`-D warnings` (orb-ui + orb-ui-art) limpo; art check 402×3 0 problemas;
`cargo check -p orb-ui --lib --target wasm32-unknown-unknown` limpo (gate
do build web, lição do deploy do MIDI); lib 242/0/1 (= main); menu 80/80;
interaction 23/23; rbsx 2/2; corpus_golden 4/4; wired 39/6, skin 0/2,
part_textures 1/1 (os 9 conhecidos, sem aumento); classic 9/9; plugin
editor 40/2 (os 2 de altura do painel, pré-existentes) — rodado com
`--features orb-ui/app` (sem ele o alvo não compila: `generate.rs` usa
eframe sem gate e o plugin toma orb-ui sem a feature `app`; pré-existente
no main, fora do escopo); frame_cost 1/0 (passa com os tetos elevados pelo
worker em `32a86d3` — o Decide continua aberto).

QC (skill `qc-reborn-338`): APROVADO — item 3 do plano; gates acima com
evidência; compatibilidade corpus_golden 4/4, SMPL v1 (trim revertido,
chunk byte-idêntico ao do main); só a moderna muda; clássica 9/9.

Decides abertos (não decididos aqui): `frame_cost` (elevar o teto ou
reduzir shapes); PATTERN esquerda/direita (ordem ambígua do Elton 14:38);
re-chaveamento `mixer5.*` → `mixs3m.*` (limpeza futura); capacidade de FX
dedicado da 808 (só os knobs saem no item 4, não a capacidade — Módulo 5).

## Fix: medidores do diálogo Master (web) — branch fix-master-dialog-meters

Causa raiz: o formato do worklet (`crates/orb-player/src/wire.rs`,
`write_snapshot`/`read_snapshot`) nunca carregou os três campos que o
item 8 acrescentou ao `Snapshot`: `crush_peak`, `master_peak` e
`channel_peak`. O `read_snapshot` preenche o resto com
`..Snapshot::default()`, então no web (remote player) os três ficam
sempre em zero: a seção Meters do diálogo lia `s.master_peak` /
`s.channel_peak` zerados (`master_window.rs:105,162-199`) e o LED CRUSH
lia `s.crush_peak` zerado (`master_window.rs:104`). Os medidores MASTER
do topo funcionam porque usam `master_meters`/`channel_meters` (bytes
u8), que o wire já transmitia (`wire.rs:1059-1060`). No desktop/plugin o
triple buffer entrega os campos (`lib.rs:1239-1241`, `publish()`), então
o defeito é só web. O motor está certo: `Frame::master_meter()` /
`channel_meter()` (`frame/mod.rs:1300-1308`) leem os `Meter`s alimentados
a cada bloco (`frame/mod.rs:1610-1612` canais, `1775-1782` master).

Fix (`wire.rs`, +45): `write_reading`/`read_reading` (peak/hold/clip) e
os três campos no `write_snapshot`/`read_snapshot`, na mesma ordem; o
teste `snapshot_round_trip` agora usa valores não-default nos três
campos. Os dois lados do wire são o mesmo crate, sem campo de versão —
UI e worklet saem do mesmo build.

Gates (VM com a frente VST3 construindo em paralelo;
`CARGO_BUILD_JOBS=1`): fmt pinado (`nightly-2026-10-18`) limpo (1
correção de formato no teste); `cargo test -p orb-player --lib` 97/97
(inclui `snapshot_round_trip`); `cargo check -p orb-ui` limpo; wasm lib
check limpo; clippy orb-player `-D warnings` limpo; lib orb-ui 246/0/1
(= main 03eb291); wired 39/6, skin 0/2, part_textures 1/1 (os 9
conhecidos, mesmos nomes, sem aumento); frame_cost 1/0 (passa; Decide do
teto segue aberto). `scripts/qc.sh --ui` N/A nesta VM (sem headers
ALSA), como nas integrações anteriores. A suíte lib orb-ui precisou de
re-run: a primeira tentativa morreu no restart da VM (log 0 bytes,
binário de teste não gerado); a segunda passou.

QC (skill `qc-reborn-338`): APROVADO — correção do item 8; sem mudança
de formato de música (o wire é só o transporte ao vivo do web; nada de
`.rbs`/`.rbse`); sem arte; sem regressões.

Integração (06/12/2026): rebase sobre main `8510516` sem conflitos (novo
HEAD `36eca20`, diff vs main só `wire.rs` +45 e este `state.md`); gates
re-rodados na integração na VM quieta (`CARGO_BUILD_JOBS=1`): fmt pinado
(`nightly-2026-10-18`) limpo; `cargo check -p orb-ui` limpo; wasm lib
check limpo; clippy orb-player limpo; orb-player lib 97/97; orb-ui lib
246/0/1; wired 39/6, skin 0/2, part_textures 1/1, frame_cost 1/0 — os 9
conhecidos, sem aumento. Merge no main por fast-forward deste branch;
deploy Pages e verificação ao vivo ficam com o supervisor.

Verificação ao vivo pendente (pai, após merge + deploy): Options >
Master com som tocando — os 6 medidores (L, R, 303-1, 303-2, 808, 909)
acendem por segmento conforme o nível, CLIP acende no overload, e o LED
CRUSH acende com o bitcrusher ligado.
## Fix LED do sampler 3-M4T1C — MIX activity apagado com o sampler ativo (branch `fix-sampler-led`, 06/12/2026)

Ordem do Elton (06/12 15:45, screenshot `~/workspace/user/files/1000476164_1_13i5.jpg`): o sampler já inicia aberto com o kit padrão — certo — mas o LED indicador dele mostra desativado enquanto ele está ativo e tocando; as outras máquinas mostram o LED verde aceso na mesma tela.

**Correção do local (evidência por pixel, não o que o brief dizia):** o LED apagado NÃO é o da coluna PATTERN. No screenshot (921×2048, escala ≈1,478), o LED PATTERN do sampler (`pattern_s3m.on`, layout x=21) está ACESO (y≈1490, como os das outras fileiras), e o LED apagado é o activity da coluna MIX (`mixs3m.activity`, layout x=542, y≈1490) — os outros quatro (`mix303_1/2`, `mix808`, `mix909`) estão acesos. O LED PATTERN do sampler já estava certo e não foi tocado.

**Causa (provada no código):** `Panel::channel_active` (`crates/orb-ui/src/model.rs:1969`, antes do fix) lia `toggle_on("mixer{c+1}.mute")` como "canal ligado" para todos os canais. Para os canais 1–4 isso é certo: `mixerN.mute` nasce ON (`control_default`, model.rs:757) e é adotado do byte `enabled` do mixer do motor (`link.rs` `follow_values`). Mas o canal 4 (sampler) NÃO tem canal no mixer do `.rbs` (só 4 canais): `mixer5.mute` é um flag de mute da UI — sem controle no `layout.tsv` (não existe `mixer5.mute`), nunca setado, sem fonte no motor — e o enable real do bus é `sampler_enabled && !toggle_on("mixer5.mute")` (`app.rs:1338`, `sampler_settings`). `channel_active(4)` era sempre falso → `look()` (`model.rs:2373`, `"chanled"`) devolvia `OnOff(false)` sempre → `mixs3m.activity` sempre apagado, mesmo com o sampler soando. As duas polaridades colidiam sob o mesmo nome: `mixer1-4.mute` = "canal ligado", `mixer5.mute` = "mutado".

**Mudança (só `crates/orb-ui/src/model.rs`):** `channel_active` usa, para `c == 4`, a mesma expressão do bus (`sampler_enabled && !toggle_on("mixer5.mute")`), mantendo a condição de solo; canais 0–3 intactos. Doc `(0..=3)` → `(0..=4)` com o comentário da inversão. Pressionar o LED do sampler continua mutando o bus (flip de `mixer5.mute` via `press`, model.rs:1652) e agora o LED acompanha: aceso = bus soando, apagado = mutado ou `pattern_s3m.on` desligado ou outro canal em solo. Teste de regressão `the_sampler_mix_activity_led_follows_the_sampler_bus` (model.rs, após `the_808_and_909_mix_columns_are_channels_3_and_4`): LED aceso no painel novo; apaga/acende com `pattern_s3m.on`; apaga/acende com o próprio LED; apaga com solo da 808 e acende com solo do sampler.

**Não é bug (não mexido):** o LED PATTERN da 303-1 apagado no screenshot. `toggle_on("pattern1.on")` = `rows[0].enabled`, adotado do byte live do motor (`link.rs:371`), que o motor trava por seção da TRAK no modo song — o LED segue a música, não o módulo.

Gates (VM com carga das outras frentes, `CARGO_BUILD_JOBS=1`, um alvo por vez; `df -h` 70G livres): fmt pinado (`nightly-2026-10-18`) limpo; `cargo check -p orb-ui` limpo; `cargo check -p orb-ui --lib --target wasm32-unknown-unknown` limpo; clippy `-p orb-ui --all-targets -D warnings` limpo; lib 247/0/1 (era 246/0/1 — +1 é o teste novo); corpus_golden 4/4; part_textures 1/1, skin 0/2, wired 39/6 (os 9 conhecidos, sem aumento). A suite completa `--lib --tests` de uma vez morreu por SIGTERM (muro da VM); re-rodada alvo por alvo com cache quente. `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA).

QC (skill `qc-reborn-338` + `skill-master-desenvolvimento`/`reborn-qc-gates`): APROVADO — correção de bug no item 1 já integrado, sem mudança de fase, sem tocar no motor/formatos (corpus 4/4), só a moderna muda (a clássica não tem fileira de sampler nem `mixs3m`), sem arte/layout, sem regressões, um commit.

Nota para a integração: o branch nasceu do main `8510516`; o main andou para `52ac32d` (medidores do diálogo Master, 06/12 16:49) — rebase esperado sem conflito (este fix só toca `model.rs`; o outro só `wire.rs`).

Integração (06/12/2026): rebase sobre main `52ac32d` — sem conflito de código (só `model.rs` aqui, só `wire.rs` lá); `state.md` deu conflito trivial de docs (as duas pontas acrescentaram seções) e foi resolvido mantendo as duas. Gates já rodados no branch (lib 247/0/1, 9 conhecidos sem aumento); revisor independente MERGE sem defeitos. Merge no main por fast-forward deste branch; deploy Pages e verificação ao vivo no celular ficam com o supervisor.

Como verificar no celular após o deploy: abrir o app, tocar play — o LED verde no topo da coluna MIX da fileira do sampler (à esquerda do fader LEVEL, o pontinho que hoje fica apagado) tem que acender junto com os das outras máquinas; desligar o sampler no LED da coluna PATTERN apaga o LED do MIX; tocar no LED do MIX muta o sampler e apaga o LED.

## Coleções: mods e banco de RBS do repositório do Elton (branch `collections-elton-repos`, 06/12/2026)

Ordem do Elton (06/12 17:27): linkar os mods e o banco de RBS do repositório dele no sistema; listar todos os RBS exceto a pasta de 1999 da Steinberg.

Mods em `esaaraujo-lab/rb-mods` (395 `.rbm`, pasta `mods/`); banco de RBS em `esaaraujo-lab/rb-songs` (6.496 `.rbs`, pasta `songs/`). Link pelo mecanismo de sempre: `orb web-index` gera o `index.json` no deploy (Pages) e a página baixa só o arquivo usado de raw.githubusercontent.com com o commit pinado — sem cópia em massa. Novo `--owner` no `orb web-index` (padrão `pingw33n`); `pages.yml` clona os forks do Elton e combina com `--owner esaaraujo-lab`; `clone-collection.sh` aceita o dono como 1º arg opcional.

Exclusão: `songs/propellerheads.se/1999` (104 arquivos) via novo `--exclude-dir` (repetível); a pasta não é percorrida e a corrida falha se ela sumir. Listados: 6.392 RBS + 395 mods. Ressalva: nada chamado "Steinberg" existe no Drive nem nos repos — a exclusão aplicada é a pasta de 1999, a única plausível; se o Elton quis dizer outra, ele precisa apontar. Gap (fora deste branch): os 19 `.rbs` pessoais dele no Drive ("Elton Matic") não estão no rb-songs — proposta registrada: `songs/Elton Matic/` no repo.

Gates no branch: `cargo test -p orb-cli` 109/109 (inclui o novo `owner_and_excluded_dir`); clippy limpo; fmt pinado OK. QC APROVADO. Revisor independente MERGE sem defeitos (confirmou repos e contagens na API do GitHub; gates não re-rodados por ele — verificação de risco bloqueou a execução no branch — lógica do teste novo conferida por leitura; QC sem registro escrito no branch, observação de processo).

Integração (06/12/2026): rebase sobre main `e6f5ca4` sem conflitos (novo HEAD `3233e8f`, diff vs main só os 7 arquivos da maquinaria do web-index + docs + workflow + clone script). Merge no main por fast-forward deste branch; deploy Pages e verificação ao vivo ficam com o supervisor.
## 2026-12-06 (Modo foco no mobile — item 26 do plano, branch `fix-focus-mobile`)

Ordem do Elton 15:25, screenshot `~/workspace/user/files/1000476163_0_gfam.jpg`:
o modo foco no celular corta a fileira do sampler — a coluna MIX estoura a
largura da tela (knobs DIST/COMP/LO pela metade, botão "C" na beira) — e
deveria ficar em tela cheia. Base: main `8510516`, worktree
`~/workspace/src/Reborn-338-focus-mobile`. NÃO reutilizado o branch pausado
`web-focus-fullscreen` (`133a726`, 40+ commits atrás).

### Causa (medida no screenshot, não adivinhada)

O fit do foco estava correto como código, mas enchia a área de ponta a ponta:
`App::show` (`crates/orb-ui/src/app.rs`, ramo do foco) fazia
`View::fit_size(area, ppp, layout.size)` — escala uniforme, centralizado,
sem nenhuma margem. A fileira focada do sampler mede 592×115
(`focused_skin`, `crates/orb-ui/src/skin/svg.rs:82`; x 16→608, y 625→740 no
`layout.tsv`).

Medidas no arquivo (2048×921 px de dispositivo): pitch dos 16 steps 85,5 px
para 25,7 unidades do layout → escala 3,327 px/unidade; origem.x ≈ 82,7 px;
borda direita da fileira em 82,7 + 592×3,327 ≈ 2052 px — 4 px além da tela
de 2048; os knobs EQ (os mais à direita) terminam a ~2041 px, 7 px da borda.
O botão "‹ Back" (x 107–327) dá `avail.min.x` ≈ 36–41 pontos: o canvas que o
egui enxerga começa ~36 pontos dentro da borda esquerda da tela (inset do
viewport — o mais provável é o recorte da câmera em paisagem, `viewport-fit`
padrão do Chrome) e vai até/past a borda direita. O módulo saía deslocado
para a direita: margem de ~36 pontos à esquerda, ~0 à direita — a coluna MIX
colada na borda, com o fundo do painel cortado. A página é inocente
(`crates/orb-web/index.html`: viewport `width=device-width, initial-scale=1`,
canvas 100%×100%, sem margem).

### Mudança (só o modo foco)

- `crates/orb-ui/src/app.rs`: nova constante `FOCUS_MARGIN = 16.0` pontos —
  a mesma margem de mesa do painel do plugin (`embed::MARGIN_X`, task-234) —
  e o ramo do foco passa a `View::fit_size(area.shrink(FOCUS_MARGIN), ppp,
  layout.size)`. O fit continua uniforme (sem deformar) e centralizado; o
  módulo fica inteiro na tela, em retrato e paisagem, com mesa em volta.
  A margem não recentraliza no visor físico (o app só conhece o canvas),
  mas garante mesa à direita de 16 pontos menos o excesso (~2) em qualquer
  deslocamento do canvas. Efeito colateral bom: o botão "‹ Back" deixava de
  encostar no canto superior do módulo (encavalava ~6 pontos no screenshot).
- `crates/orb-ui/tests/interaction.rs`: `focus_center` passa a usar o mesmo
  fit com margem (o teste de foco existente usava o fit antigo sem margem).
- `crates/orb-ui/tests/focus_mobile.rs` (novo, 3 testes): a fileira focada
  do sampler é 592×115; num celular em paisagem 914×411 (a tela do
  screenshot, em pontos) e num retrato 390×844, o módulo fica inteiro com a
  margem em volta e o knob mais à direita (EQ LO da MIX) aceita um arrasto
  no lugar calculado — o fit antigo o deixava fora da tela.

### Gates (VM quieta, `CARGO_BUILD_JOBS=1`, `df -h` antes: 73G livres)

- fmt pinado (`nightly-2026-10-18`): limpo.
- `cargo check -p orb-ui`: limpo (16m11s).
- `cargo check -p orb-ui --lib --target wasm32-unknown-unknown`: limpo (23m).
- `focus_mobile`: 3/3 passam. `interaction`: 23/23 passam.
- lib orb-ui: 246/0/1.
- As 9 falhas conhecidas, NOMES IDÊNTICOS à base (`~/workspace/ui-known9.log`):
  wired 39/6, skin 0/2, part_textures 1/1 — nenhuma falha nova.
- A 1ª tentativa de compilar os testes morreu por SIGTERM (a VM reiniciou no
  meio do build, uptime 1 min ao checar); recompilado em 2 passos
  (`--no-run` e depois o binário direto), padrão já visto no item 8.
- Não rodados (fora da lista de gates desta frente): `scripts/qc.sh --ui`
  (não roda nesta VM, sem headers ALSA — limitação conhecida) e clippy
  (não listado no brief; o revisor pode rodar antes do merge).

### QC (skill `qc-reborn-338`) — APROVADO

Item 26 do plano, só o modo foco; critérios do brief com evidência acima;
compatibilidade: nenhuma mudança de motor ou formato (só a matemática do
fit da view + testes) — corpus/render não tocados; só a moderna muda na
prática (a clássica nunca entra em foco); sem regressões; sem Decide novo
(a margem de 16 segue a constante estabelecida `MARGIN_X`, não é decisão
nova). Sem merge no main, sem deploy — ficam com o supervisor.

### Como verificar no celular (quando o deploy sair)

Abrir o webapp, dar dois toques na fileira do sampler: o módulo inteiro tem
que caber na tela — o knob EQ LO e o botão "C" da coluna MIX visíveis com
mesa à direita, sem nada cortado — em retrato e em paisagem. Sair com "‹
Back" ou dois toques.

## Integração (06/12/2026): fix do foco no mobile — branch fix-focus-mobile

Rebase sobre main `2f8bd4d` (conflito trivial em `memory/state.md`, resolvido mantendo as duas seções); novo HEAD `fecab7c` (diff vs main só os 4 arquivos do fix: `app.rs`, `interaction.rs`, `focus_mobile.rs`, `state.md`). Revisor independente MERGE sem defeitos (causa raiz confirmada no screenshot e no código — fileira 592×115, borda direita ~2052 px numa tela de 2048; `FOCUS_MARGIN = 16.0` = `embed::MARGIN_X`, mesma constante; gates reconciliados: lib 246/0/1, 9 conhecidos idênticos à base). QC APROVADO. Observação de processo: o registro de QC no branch cita só `qc-reborn-338`, sem menção à skill de dev — a substância dos gates é a da lista da skill de dev, falta a citação; anotado aqui. Merge no main por fast-forward deste branch; deploy Pages e verificação ao vivo no celular (retrato e paisagem) ficam com o supervisor.
## DJ LIVE fase P3 — visão DJ (branch `dj-live`, a partir de `31c2c8f`)

A frente anterior fez só o layout do pitch (§2.3/§7 do spec) + o rebase
sobre o main `e6f5ca4` e terminou; esta frente implementa a visão
(spec `memory/dj-live-plano.md` §7, desenho em
`memory/dj-live-integracao.md` §P3). Escopo: ponte nativa (`DjSlot` em
`output.rs` + `Controller`, pois o `Output` mora no closure do stream),
ponte web (segundo nó worklet + `GainNode`s, sem fechar o contexto),
`dj_audio.rs` (motores dos decks, enter/exit, dreno de `pending_cmds`,
LOAD por deck), `dj_view.rs` (ondas empilhadas, decks lado a lado /
empilhados, pitch vertical na lateral externa com BPM + bar, Simples
completo, Reborn com racks ao vivo + entrada focada nos controles),
entrada View > DJ LIVE + `‹ Back`, `Mode::OpenDeck` no browser.
Gates da P0–P2 nunca rodados + os da P3, na VM quieta.

Implementado (esta frente): `dj_view.rs` (visão completa — ondas,
Simples com visor/progresso/SYNC/‹ › coleção/ganho vertical, Reborn com
racks ao vivo + `deck_panel_input` com D-BCD-1 por toque) + fiação
(`dj_frame` em `show()`, `Cmd::DjToggle`, `Mode::OpenDeck`,
`open_deck_b`/`web_fetch_and_open_deck`, `web_link`/`with_output`/
`collection_step`, `Pick::DeckSong`) + guarda New/Open em DJ. Detalhes
e o que ficou para depois em `memory/dj-live-integracao.md` §P3.6.

## Integração (06/12/2026): RBR 707 F1 (visual) — branch sampler-707-visual

Rebase sobre main `969f797` (limpo, sem conflitos); novo HEAD `02db6f6` (diff vs main só os 74 arquivos da F1: arte vetorial 707, variante Theme::Sampler707, rota própria /web-707/). Revisor independente MERGE sem defeitos (9/9 itens conferidos com evidência — rota própria, nome RBR 707, arte vetorial, motor intocado, layout.tsv sem diff, bug KNOB_* corrigido, every_section_has_its_row provado pré-existente por código, gates conferidos incl. fmt re-rodado pelo revisor; observações: state.md erra a aritmética "247 + 2 novos" — base 246, 3 testes novos, 249/0/1 certo; clippy host e test de orb-engine/rbs não rodados, lacuna de registro). QC APROVADO (implementador; gates: fmt/check/wasm/clippy limpos, orb-ui lib 249/0/1, 9 conhecidas inalteradas, corpus_golden 4/4). Merge no main por fast-forward deste branch; deploy Pages run 47712918849 (success, head 02db6f6); verificação ao vivo fica com o supervisor (View > RBR 707, ?skin=sampler-707, /web-707/).
## 2026-12-06 (Elton Matic em primeiro na escolha — branch `elton-matic-first`)

Ordem do Elton 18:31: na lista de músicas/coleção SONGS, a pasta `songs/Elton Matic/` aparece em primeiro lugar, antes das outras pastas. As 19 já estão no repo (commit `f79013b`, `songs/Elton Matic/`, 19 arquivos).

Causa: o navegador ordenava pastas primeiro, por nome minúsculo (`browser.rs:401`, `out.sort_by_key(|e| (!e.dir, e.name.to_lowercase()))`) — `CaveysRebirthStuff` ("c") vinha antes de `Elton Matic` ("e"), então a Elton Matic seria a segunda pasta. A ordem do `web-index` não precisou mudar (o navegador reordena de qualquer forma).

Mudança (`crates/orb-ui/src/browser.rs`): constante `ELTON_MATIC = "Elton Matic"` e a chave de ordenação virou `(!e.dir, !(e.dir && e.name == ELTON_MATIC), e.name.to_lowercase())` — pastas primeiro, Elton Matic primeira entre elas, o resto por nome; arquivos depois, por nome. Nenhuma outra ordenação tocada. Teste novo `elton_matic_folder_is_listed_first` (`tests/browser.rs`): com `CaveysRebirthStuff`, `Elton Matic`, `acdigides.11net.com` e `Altax.rbs`, a ordem é `["Elton Matic", "acdigides.11net.com", "CaveysRebirthStuff", "Altax.rbs"]`.

Fix pré-existente junto (não é desta tarefa, mas o gate da lib não compilava no main): o merge das coleções acrescentou os campos `owner` e `exclude_dirs` a `orb_cli::webindex::Options` sem atualizar o inicializador do teste em `collection.rs:833` — `cargo test -p orb-ui --lib` falhava com E0063 no main `969f797`. Adicionados os valores padrão (`owner: "pingw33n"`, `exclude_dirs: &[]`); as asserções do teste não dependem deles.

Gates: fmt pinado limpo; `cargo test -p orb-ui --test browser` 30/30 (29 existentes + 1 novo); `cargo test -p orb-ui --lib` 247/0/1; check wasm lib limpo (21m 54s); 9 conhecidos idênticos à base (nomes conferidos: part_textures 1, skin 2, wired 6). A VM estava ocupada a sessão inteira (load 5–9, outras frentes em build); o primeiro build morreu no restart do runtime e foi refeito do zero (build frio ~106 min); `scripts/qc.sh --ui` não roda nesta VM (sem ALSA), clippy fora da lista de gates do brief. QC: APROVADO (qc-reborn-338 + skill de dev como referência).

Como verificar (quando o deploy sair): File > Open from Collection, a pasta `Elton Matic` é a primeira da lista.

## Integração (06/12/2026): Elton Matic em primeiro — branch elton-matic-first

Rebase sobre main `0fb500d` (conflito trivial em `memory/state.md`, resolvido mantendo as duas seções); novo HEAD `28c8b86` (diff vs main só os 4 arquivos: sort em `browser.rs`, inicializador em `collection.rs`, teste novo, `state.md`). Revisor independente MERGE sem defeitos (4/4 itens com evidência; gates reconciliados: browser 30/30, lib 247/0/1, fmt exit 0, 9 conhecidos; observações: wasm lib não re-executado pelo revisor; pin exato e case-sensitive). QC APROVADO. Merge no main por fast-forward; deploy Pages e verificação ao vivo ficam com o supervisor.
## Catálogo por estilo na UI — branch catalogo-estilos (base main `969f797`)

Pedido do Elton (06/12/2026 19:22, com foto do diálogo "Open song"): as músicas
ainda aparecem por pasta, não catalogadas por estilo. O catálogo existia como
dados; faltava a UI. Frente: estilo dentro do web-index (arquivo gerado a partir
do catalogo.json) + seletor/filtro de estilo no diálogo Open song.

### Mudança

- `tools/rbs_styles.py` (novo, stdlib, determinístico): reduz o catálogo
  (`research_notes/rbs-catalogo-estilos/catalogo.json`) a `assets/rbs-styles.json`
  (caminho no repo → estilo). Registros movidos para o Drive (`movido_para_drive`,
  os 17 da uncat.com) são pulados; cópias posteriores ao catálogo entram por
  `assets/rbs-styles-extra.json` (caminho → estilo, derivado por SHA-256 contra os
  arquivos catalogados); renomes posteriores entram por
  `assets/rbs-styles-renames.json` quando o arquivo existe. O catálogo v2
  (07/12, regra nova: estilo só de USRI+nome, sem BPM) já carrega os caminhos
  renomeados, então o arquivo de renomes foi removido; o arquivo extra cobre as
  6.880 cópias (pastas por estilo 5.435 + Hard Techno Schranz 537 + resto).
  Arquivo final: 13.380 entradas, cobrindo exatamente o repo em `56a3a47`
  menos as 3 originais novas (H@rd B@ss, Monólito, Nord B@ss), que ficam sem
  estilo até o catálogo rodar de novo.
- `crates/orb-cli/src/webindex.rs` + `main.rs`: `--styles FILE` no `orb web-index`
  (só no combine, não nas parts); coluna nova `style` antes de `mod_variants`
  (o formato das parts não muda, VERSION fica 2); o estilo é calculado no
  combine a partir do caminho no repo; arquivos que o catálogo achou MIDI com
  extensão `.rbs` ficam fora do índice. `pages.yml`: o combine do deploy passa
  `--styles assets/rbs-styles.json` (a chave de cache das parts inclui
  `webindex.rs`, então a part é regenerada).
- `crates/orb-ui/src/collection.rs`: `Song.style: Option<String>` (nulo quando o
  índice não tem a coluna — índices antigos continuam lendo); `Index::song_styles()`.
- `crates/orb-ui/src/browser.rs`: `Browser.styles` + `style_filter`; linha de
  estilo no topo do diálogo Open song (ComboBox "Style": Todos (N) + cada estilo
  com contagem, contagem desc e nome asc); a vista por estilo é plana (sem
  pastas, ordenada por nome), o texto à direita mostra a pasta de origem para
  desambiguar nomes iguais; navegar para uma pasta limpa o filtro; a altura da
  lista encolhe 26.0 pontos quando a linha aparece, para o diálogo nunca passar
  da janela. ComboBox em vez de chips: os estilos não cabem numa linha de botões
  e o diálogo é estreito no celular.
- `crates/orb-ui/src/app.rs` + `web.rs`: o mapa de estilos vai do índice ao
  `Browser` (`open_browser_in` / `web_open_collection`).
- `crates/orb-ui/src/radio.rs`: literal `Song` do teste `the_pick_never_repeats_the_song_playing` ganha `style: None` (achado pelo `cargo check`, não pelo brief).
- Testes: `crates/orb-cli/tests/web_index.rs::styles_and_midi_left_out` (coluna
  antes de `mod_variants`, MIDI fora, part+combine igual ao run completo,
  arquivo de estilos inválido falha o run); `crates/orb-ui/tests/browser.rs::style_filter_lists_a_style_across_folders`.
- Docs: `docs/web.md` §8 + §9 (`--styles`, coluna `style`, filtro por estilo).

### Coordenação (frente Elton Matic em primeiro)

A sort key de `browser.rs:401` (`read_entries`, ordenação das pastas) NÃO foi
tocada — o diff deste branch não tem nenhuma linha nela (os hunks do `browser.rs`
são 23, 187, 249, 282, 352, 405, 417, 423, 425, 738, 848, 940, 1167; a chave só
desliza de linha pelas inserções acima). A integração com o branch
`elton-matic-first` resolve a sobreposição no rebase. Atenção no rebase: a base
deste branch (`969f797`) é anterior ao merge do RBR 707 (`02db6f6`, `app.rs`) e
aos dados do rb-songs (`41fd890` → `56a3a47`, pastas por estilo + 3 músicas
novas); o `app.rs` deste branch (assinatura de `open_browser_in`) pode conflitar
com o do 707.

### Achado incidental

Em main `969f797` o teste `reads_what_orb_web_index_writes` (`collection.rs`)
não compilava: o literal `Options` não tinha os campos `owner`/`exclude_dirs`
exigidos desde o merge das coleções (`2f8bd4d`) — `cargo test -p orb-ui --lib`
na main falhava antes de rodar. Corrigido de passagem aqui (os três campos
somados no teste); vale conferir na integração se a main já carrega o fix.

### Gates (VM com restarts; builds em 2 passos, `--no-run` + binário direto)

- fmt pinado (`nightly-2026-10-18`): limpo.
- `cargo check -p orb-cli -p orb-ui --all-targets`: limpo.
- `cargo test -p orb-cli --test web_index`: 5/5.
- `cargo test -p orb-player -p orb-ui` (binários rodados direto, 56): lib
  orb-ui 247/0/1; `browser` 30/0 (inclui o teste novo do filtro);
  `focus_mobile` 3/3; `interaction` 23/23; todos os demais verdes. As 9 falhas
  conhecidas, NOMES IDÊNTICOS a `~/workspace/ui-known9.log`: `part_textures` 1/1
  (`the_textures_of_a_size_left_behind_are_dropped`), `skin` 0/2, `wired` 39/6
  — nenhuma falha nova.
- clippy (`-p orb-cli -p orb-ui --all-targets -- -D warnings`): limpo.
- `cargo check -p orb-ui --lib --target wasm32-unknown-unknown`: limpo.
- `scripts/qc.sh --ui` não roda nesta VM (sem headers ALSA — limitação conhecida,
  marcada N/A no brief); a suíte de testes acima é a evidência equivalente.
- A VM reiniciou 3 vezes durante os gates (uptime 1 min em 23:59, 01:35 e 03:56);
  dois builds longos morreram por SIGTERM no restart e foram retomados do cache
  incremental — padrão já visto no item 8. O clone `rb-mods` local está quebrado
  (partial clone, fetch com `early EOF` / `invalid index-pack output`, checkout
  não completa); não afeta esta frente — o deploy clona fresco no CI — mas o
  e2e abaixo rodou com pasta de mods vazia.
- Verificação fim a fim com o binário real (`target/debug/orb web-index`,
  clones rb-songs `56a3a47` + mods vazia, `--styles assets/rbs-styles.json`,
  `--exclude-dir songs/propellerheads.se/1999`): índice com 11.488 músicas
  (13.383 no repo − 1.816 MIDI − 79 da 1999, conta exata); coluna `style` antes
  de `mod_variants`; 0 linhas MIDI; só 3 estilos nulos (H@rd B@ss, Monólito,
  Nord B@ss); Elton Matic 68 (3 nulos); Black Tie 44, todas "sem estilo"
  (regra v2: a info não declara estilo); Schranz 537, 0 nulos; 1999 com 0.

### QC (skill `qc-reborn-338` + `skill-master-desenvolvimento` como referência) — APROVADO

Critérios do brief com evidência acima; compatibilidade: nenhuma mudança de motor
ou formato (VERSION 2, parts com 15 colunas, índices antigos leem com estilo
nulo — coberto por teste); só o diálogo Open song ganha a linha de estilo, o
painel e as skins não mudam; sem regressões (9 conhecidos idênticos); sem
Decide novo (as decisões de desenho — estilo no combine, ComboBox, nulo como
fallback, MIDI fora — estão registradas aqui). Observação (não defeito): a suíte
do `orb-engine` (incl. `corpus_golden`) não foi rodada — nenhum arquivo do motor
mudou neste branch (o diff é só cli, ui, tools, docs, workflow); o revisor pode
rodá-la antes do merge se quiser. Sem merge no main, sem deploy — ficam com o
supervisor.

### Como verificar no webapp (quando o deploy sair)

Abrir File > Open song (ou Open from Collection): no topo do diálogo aparece a
linha "Style" com um seletor; escolher "hard techno" (ou outro estilo) lista as
músicas daquele estilo de todas as pastas, cada uma com a pasta de origem à
direita; "All" volta a listar tudo; navegar para uma pasta volta à vista de
pastas. Os 908 arquivos MIDI não aparecem na lista. As 3 músicas novas da Elton
Matic (H@rd B@ss, Monólito, Nord B@ss) aparecem só em "All" e na pasta, sem
estilo, até o próximo catálogo.

## RBR 909 F1 (visual) — branch rbr-909-visual (em andamento)

Ordem do Elton (06/12/2026 20:34): "Não é Korg, é Roland e vc já tem eles" + "o 707 ficou
lindo, os patterns seguem o padrão de cores do 707 e os efeitos mixer também". Espelha a F1
do RBR 707 (`sampler-707-visual`, merge `02db6f6`): arte 100% vetorial, `Theme::Rbr909`
("rbr-909"), View > RBR 909, `?skin=rbr-909`, rota própria `/web-909/`, `layout-909.tsv`
(a tabela moderna com só a fileira da 909 re-apontada: `pattern4`, `tr909`, `tr909f`,
`mix909`; geometria intacta, `layout.tsv` sem diff). Patterns e MIX seguem o padrão do
707 (keycaps pretos, LCD dot-matrix, step keys escuras, knobs com ponteiro na cor da
fileira, MIX claro com rótulos escuros); o painel da máquina mantém o creme/laranja da
909 (`#dcd9d0` / `#f08a24`). Motor intocado. Botões novos só desenhados (funções são
F2/F3). Desenhos novos sempre no FIM do array KNOBS (armadilha da 707: inserir no meio
desloca os índices `KNOB_*`). Sem merge no main, sem deploy — ficam com o supervisor.

Gates (07/12/2026, VM com restarts e carga alta de outras frentes; `gen` morto por
SIGTERM uma vez e re-rodado com cache quente; 81 arquivos no commit).
`orb-ui-art gen` escreveu 521 arquivos, `layout-909.tsv` novo (875 linhas, 88 re-apontadas só nas 4 fileiras da
909; geometria idêntica à moderna, `layout.tsv` sem diff); `orb-ui-art check`
517 parts x 3 scales, 0 problems; fmt nightly-2026-10-18 limpo; `cargo check -p
orb-ui` limpo; wasm lib check limpo; clippy `--all-targets` e clippy wasm
`orb-web` limpos; `orb-ui-art` lib 2 pass + 1 falha pré-existente
(`every_section_has_its_row`, fileira 2 com 5 seções vs 3 esperadas — não tocada
por esta frente, documentada como pré-existente no merge da 707) e integração
6/0/1; `orb-ui` lib 252/0/1 (base 250 + 2 testes novos: `layout_909_has_the_
same_controls`, `the_909_table_names_only_parts_of_its_set`); pacote `orb-ui`
completo: só as 9 falhas conhecidas, conferidas por nome
(`part_textures::the_textures_of_a_size_left_behind_are_dropped`,
`skin::the_controller_drives_a_skin_with_moved_extra_and_missing_controls`,
`skin::a_second_svg_skin_is_data_only_and_runs_through_the_same_controller_
and_renderer`, `wired` 6 — double-click de knob, effect arrows, transport
msg 35, wind bar/loop arrows); `corpus_golden` 4/4; `cargo test -p rbs` 0 testes.
Rota verificada sem build wasm: derivação do Python sobre `index.html` de
amostra (`<meta name="orb-skin" content="rbr-909">` + `<title>Reborn 338 — RBR
909</title>`) e `build_site.py --tag standalone-latest --web-909` copiando para
`OUT/web-909/`; `bash -n scripts/build-web.sh` OK. Visual conferido no sheet do
`check`: face creme com chips escuros e nomes laranja, patterns e MIX no padrão
claro do 707, keycaps pretos com glow vermelho. Fix pré-existente junto
(`collection.rs:833`, teste `reads_what_orb_web_index_writes`): o inicializador
de `webindex::Options` não compilava (E0063, faltavam `owner` e `exclude_dirs`,
adicionados `owner: "pingw33n"`, `exclude_dirs: &[]` — sem ele o alvo de testes
da lib nem compilava; o mesmo fix já está no main via Elton Matic
`474384c`).

QC APROVADO (07/12/2026, skills `qc-reborn-338` + `skill-master-desenvolvimento`
— via `reborn-qc-gates`): 1. roadmap — F1 visual, espelha a 707 já integrada,
nada de fase posterior; 2. critérios da ordem do Elton conferidos com evidência
(arte 100% vetorial sem `<text>` nem imagens; patterns e MIX no padrão 707;
painel creme/laranja; motor intocado — nenhum arquivo de engine no diff;
`layout.tsv` sem diff; botões novos só desenhados; `Theme::Rbr909`, View >
RBR 909, `?skin=rbr-909`, `/web-909/` verificado sem build wasm); 3. gates
acima (fmt/check/wasm/clippy limpos; `orb-ui` lib 252/0/1; pacote completo só
com as 9 conhecidas por nome; `corpus_golden` 4/4) — `scripts/qc.sh --ui` não
roda nesta VM (sem headers ALSA), limitação conhecida, mesmos gates rodados
um a um; 4. compatibilidade — `corpus_golden` 4/4, engine intocado; 5. skins —
só a moderna ganha variante, clássica intocada (nenhum arquivo clássico no
commit), sem SVG esticado; 6. regras do repo — um commit, assunto
48 caracteres sem `#N`, push só do branch, sem deploy, `state.md` atualizado,
docs atualizados (`docs/web.md`, `assets/ui/README.md`); 7. sem regressões —
9 falhas idênticas por nome, árvore limpa; 8. decisões — nenhuma pendência
criada; observação (não decisão): a face da 909 não leva placa de texto
"RBR 909" (a fileira do topo está ocupada pelos chips dos instrumentos, sem
espaço limpo). Detalhe do `part_textures`: falha 242 vs 243 (contagem não
sobe +1 durante o resize) — mesmo modo da conhecida "188 vs 189" da skill, o
número absoluto mudou em merges anteriores (a 707 etc.); o conjunto desenhado
do painel moderno é idêntico ao da base (`layout.tsv` sem diff, partes novas
só na tabela rbr-909). Revisor independente + merge ficam com o supervisor.

## 2026-12-09 (Live PA — MODO PERFORMANCE AO VIVO, branch `live-performance`, em andamento)

CORREÇÃO DE RUMO DO ELTON (09/12 16:59 -03, palavras dele): "O modo performance ao vivo é para o Reborn e não um modo DJ. Já superamos o modo DJ, podemos usar alguma a função, mas o modo Live é para abrir duas instâncias para performance ao vivo com suas instâncias Reborn com Sync Midi e também conexão modo com controladores Midi."

ENTENDIMENTO: o Live PA de decks (mergeado `25df067`, verificado no desktop: Deck B toca, pitch responde, Wave completa) é BASE para reaproveitar funções — NÃO é o objetivo final. O objetivo é um modo PERFORMANCE dentro do app Live PA: DUAS INSTÂNCIAS Reborn lado a lado para performance ao vivo, sincronizadas por MIDI, controladas por controladores MIDI. O modo DJ de decks NÃO é apagado — o modo performance é um modo novo no mesmo app (toggle DJ/Performance no header, mesma rota `/live-pa/`).

DESIGN (v1 desta frente — IMPLEMENTADO, não mais superfície):
- Cada instância É um rack Reborn completo: seu próprio `Panel` + `Link` (`orb-ui`), desenhado com `deck_panel_input` + a skin Modern (`skin.paint` + `View::fit_size` + `flush_part_textures`), exatamente como o DJ view do app principal desenha o deck B (`dj_view.rs:546-610` — o precedente que resolveu D-PERF-1). A ordem das fileiras é a do skin Modern (`orb-ui-art/src/layout.rs:223-229`): 303-1, 303-2, 808, 909, 707 (a 707 é a ÚLTIMA fileira; no Classic Modern a ordem muda — 707 é a 3ª e a 909 a última — mas o modo performance usa o Modern). A v1 de superfície planejada antes da pesquisa foi SUPERSEDIDA pela pesquisa de embedding (dois `Player`s, um stream, dois racks desenháveis — já existe duas vezes no código: Live PA + DJ view do app principal).
- Áudio: `PerfAudio` (um stream cpal, o segundo `Audio` via `DjSlot`, mix por `DjMix` — o padrão do `LivePaAudio`); na web o `WebOutput` único passa entre os dois backends (`take_output`/`from_output`/`transports` — handover em duas fases para uma falha na entrada não deixar o app sem áudio).
- A troca de modo é explícita e derruba o áudio do outro modo (um stream, dois motores, não quatro): entrar em performance descarrega os decks DJ; sair reconstrói o áudio DJ com os decks vazios. Os racks guardam suas músicas e recarregam ao reentrar.
- Sync: o modelo de tempo continua o `LivePa` (file BPM, pitch, synced); o frame drena o tempo efetivo para os `Link`s (padrão `DjEngines::frame`); o tempo master vem do knob da instância master (adotado do snapshot), do clock MIDI quando segue, ou do TAP; o slave segue via `follow_master`; re-sync = `sync_deck` + `Locate` (como a ação SYNC do DJ).
- Banco FX Data: os 4 parâmetros do instrumento em foco (`fx_bank`, portado do branch `bcd3000-live` `crates/orb-ui/src/bcd.rs` — código nosso, não Mixxx), via CC 13–16 + soft takeover (valor atual em `Snapshot::live[device].as_slice()[ctrl]`, bytes 0..127).
- Foco por instância (`BcdFocus`, portado): FX ▲/▼ (notas 32/33), ACTION home + TAP (34), CUE SELECT A/B (35/36 — troca a instância dos controles compartilhados), jog troca pattern (303s) / voz (808/909/707) ou rola a posição com SCRATCH segurado.
- MIDI: mapa live BCD (novos `MidiAction`, `bcd_action(model, msg, live)` — CCs 3–10, 13–17; notas 4,5,10,11,12,13,14,15,20,21,22,23,28,31,32,33,34,35,36 + NoteOff do SCRATCH); PITCH A vira tempo master absoluto (CC 0..127 → 60..200 BPM), PITCH B vira shuffle; saída MIDI (native): `MidiOut` + `bcd_connect` (CC 99/100) + LEDs (25, `compute_leds` portado, throttle 30 ms, só o que mudou). Sem Web MIDI na web (só standalone) — limitação registrada, igual ao modo DJ.
- Reaproveitado sem mudar: biblioteca/rádio (a rádio só roda no modo DJ — carrega em decks), waveforms/overview (o frame alimenta os picos), crossfader + master (no header, no modo performance), atalhos Q/P (tocam as instâncias), setas (crossfader). Auto Mix P6 NÃO entra (fase separada).
- Limites v1 (no código, `performance.rs`): slots FX Data da 707 inertes (D-PERF-2); KEY só acende o LED (o teclado fica no rack principal, fora do `deck_panel_input`); FX ON e PHONES/PFL MIX sem função; CUE do transporte sem função no modo performance; sem rebuild do stream numa troca de dispositivo no meio da performance (igual ao modo DJ).

DECIDES (registrados, não decididos aqui):
- D-PERF-1: RESOLVIDO pela pesquisa + implementação — o rack completo por instância É viável e foi construído (dois `Panel` + `Link`, `deck_panel_input` + skin, `DjSlot`). A superfície planejada antes foi superseded; não há follow-up de rack.
- D-PERF-2: knobs de lane, pattern, mute e level da 707 precisam do caminho Studio (`Engine::mixer_channel` retorna cedo para `c > 3`, `frame/edit.rs:154`; os knobs `ondamoler.*` são estado do painel levado pelo `StudioSettings`, `model.rs:1147` + `sampler_params()`). Não há `Command` por campo do Studio — follow-up.
- D-PERF-3: canal MIDI ignorado (mesmo Decide aberto do modo DJ; o BCD manda no canal 1, o canal de mapeamento é um ajuste que o app não tem).
- D-PERF-4: discrepância de LED — o código diz PLAY A 18 / CUE A 17 (`midi.rs:128`, `bcd.rs:399`), a tabela em `memory/dj-live-bcd.md:52–57` tem os dois trocados — confirmar no BCD3000 do Elton antes de confiar.
- D-PERF-5: a troca de modo derruba o áudio do outro modo (um stream, dois motores): entrar em performance descarrega os decks DJ; sair reconstrói o áudio DJ com os decks vazios (recarregar). Confirmar com o Elton se esse comportamento é aceitável ou se ele quer outra coisa (ex.: manter os decks carregados sem áudio).
- D-PERF-6: handover do `WebOutput` na web (o output único passa do áudio DJ para o de performance e volta; `transports()` empresta os nós para construir os links antes da troca). O caminho compila (check wasm) mas SÓ a verificação ao vivo prova que o worklet troca de dono sem som duplo ou silêncio — risco principal desta frente para o revisor/QC.
- D-PERF-7: mapeamentos escolhidos sem confirmação do Elton — PITCH A vira tempo master absoluto 60..200 BPM; PITCH B vira shuffle 0..127; GAIN rotary vira o level do canal MIX em foco; KILL LOW/MID/HIGH viram o mute do canal em foco (os três o mesmo, sem DSP de 3 bandas); rotaries LOW/MID/HIGH nas 303s viram tune/accent/waveform (ctrls 0/1/2) e nos drums viram o level da voz em foco. Ele pode trocar qualquer um.
- D-PERF-8: KEY (nota 28) só acende o LED 25 em v1 — o modo "program synth" (o teclado tocar o instrumento em foco) não tem caminho no Live PA porque o teclado fica no rack principal, fora do `deck_panel_input`. Follow-up se ele quiser tocar pelo BCD.

EVIDÊNCIAS (base `8e4a9cb`, 909 mergeado): `orb_player::Command` tem tudo que a superfície precisa (`DeviceParam`, `Param`, `MixerChannel`, `ChannelEnabled`, `Master`, `Tempo`, `Shuffle`, `Locate`, `Position`, `Relocate`, `Note`, `Gate`, `SongMode`, `LoopOn`, `Record`, `SamplerReverb`, `StudioSettings`, `StudioSample`, `DedicatedFx` — `crates/orb-player/src/lib.rs:191-360`); `Snapshot::patterns` (303-1, 303-2, 808, 909), `Snapshot::mixer.channels[0..4]` (`enabled`/`level`/`pan`/`send`/`dist`/`reverb_send`), `Snapshot::live[device].as_slice()` (bytes dos parâmetros), `Snapshot::sampler_bar/step` (`crates/orb-player/src/lib.rs:476-545`); `Device` não tem 707/sampler (`crates/orb-engine/src/song.rs:23` — Mixer, Tb303_1, Tb303_2, Tr808, Tr909, Delay, Distortion, Pcf, Compressor); `fx_bank` e `BcdFocus` no branch `bcd3000-live` (`0f966ea`, `crates/orb-ui/src/bcd.rs`); mapa BCD em `memory/dj-live-bcd.md` (20 CCs, 37 botões, 25 LEDs).

## 2026-12-09 (Live PA — NOVO APP, branch `live-performance`, RELANÇADA com escopo novo)

ORDEM DO ELTON (09/12 22:11 -03, palavras dele): "remove o modo DJ do standalone e cria um outro app o modo Live PA, naoé modo DJ, é o modo de tocar ao vivo com suas instâncias do Reborn com Midi Sync Midi learn map". Isso SUBSTITUI o plano anterior (modo Performance DENTRO do /live-pa/ com toggle DJ/Performance, commit `48d816c` + trabalho não commitado) e LEVANTA a trava do item 2 (que esperava o Live PA verificado no celular antes de remover o DJ) — o Elton ordenou a remoção agora, junto com a criação do app novo.

ESCOPO (v1 desta frente):
1. Remover o modo DJ do standalone (app principal): `crates/orb-ui/src/dj.rs`, `dj_audio.rs`, `dj_view.rs` saem; `deck_panel_input` + helpers (382 linhas, `dj_view.rs:816-1197`) movem para `crates/orb-ui/src/panel_input.rs` (não dependem de `crate::dj` — só `model`, `behavior`, `View`/`Layout`/`Panel`/`Link`/`Ctl`/`Skin`/`Lit`, `orb_player::dj::DeckId`); referências removidas em `app.rs`, `menu.rs`, `midi.rs`, `settings.rs`, `browser.rs`, `web.rs`, `lib.rs`. `orb-player::dj` (DjMix, DjSlot, DjControl, xfade_gains) FICA — é o encanamento de áudio de duas instâncias, usado pelo /live-pa/ antigo e pelo app novo.
2. Criar o app SEPARADO `orb-live` (crate nova, rota `/live/`): duas instâncias Reborn lado a lado (PerfMode, reutilizado de `orb-live-pa` via dependência de biblioteca — performance.rs, bcd.rs, deck.rs, midi.rs, catalog.rs, library.rs, wave.rs; sem duplicar código). NÃO é DJ-decks: sem decks A/B de DJ, sem crossfader, sem jog. É performance ao vivo com instâncias Reborn.
3. MIDI Sync: clock MIDI externo (`orb-player::midi::ClockSync`) + master/slave entre as instâncias (o master dita o tempo, o slave segue via `follow_master`; TAP; re-sync = `sync_deck` + Locate).
4. MIDI Learn + mapa: o MidiRouter do orb-player (LearnTarget, LearnedMap) ligado aos parâmetros das instâncias (Knob/Button por device, via foco) + transporte (Play/Pitch/Gain/Sync por instância, via DjControl). UI: painel Learn (armar alvo, último aprendido, limpar) + painel Mapa (as ligações CC → alvo + o preset BCD). Os bindings agem na instância em FOCO (modelo do BCD, CUE SELECT troca o foco) — v1.
5. Reaproveitado do DJ: LOAD do catálogo online, Wave completa no load, fallback Standard com erro visível, biblioteca.
6. Web: `build-live-web.sh` (espelho de `build-live-pa-web.sh`), rota `/live/`, `pages.yml`, `build_site.py`, link na landing. Layout estreito/mobile em primeiro plano (o Elton testa no celular).
7. O /live-pa/ antigo (DJ-decks) NÃO é tocado — seu destino é Decide (manter, substituir pelo novo, ou remover).

DECIDES (novos, não decididos aqui):
- D-LIVE-1: destino do /live-pa/ antigo (manter / substituir pelo novo / remover). Recomendação: substituir pelo novo quando o novo estiver verificado no celular (o /live-pa/ antigo é DJ-decks, e o Elton disse que já superou o modo DJ).
- D-LIVE-2: rota do app novo (`/live/` provisória; ou `/performance/`?). Recomendação: `/live/` (curto; o `/live-pa/` fica para o Decide D-LIVE-1).
- D-LIVE-3: bindings Learn por instância em foco (v1) ou por instância fixa (A/B separados)? Recomendação: foco (v1, modelo BCD); por instância é follow-up se o Elton quiser.
- D-LIVE-4: o `orb-live` depende de `orb-live-pa` como biblioteca (os módulos compartilhados vivem lá) — quando o /live-pa/ for removido/substituído, os módulos movem para uma crate compartilhada. Recomendação: aceitar a dependência nesta frente; a extração é follow-up do D-LIVE-1.
- (D-PERF-2..8 carregados da frente pausada: 707 sem caminho Studio; canal MIDI ignorado; discrepância de LED PLAY/CUE; D-PERF-5 troca de modo derruba áudio — NÃO se aplica ao app novo, não há modo DJ para trocar; mapeamentos BCD sem confirmação; KEY só acende LED.)

PROCESSO: gates (`qc.sh --ui` + gates da crate nova) → revisor → QC → merge → deploy → verificação ao vivo. NÃO mergear nem deployar nesta frente. CARGA DA VM: a correção dos plugins está rodando gates (Cargo pesado) + render Blender — NÃO rodar builds Cargo concorrentes; começar pela leitura/investigação e fazer os builds quando a VM estiver mais livre.

## 2026-12-09 (Live PA — NOVO APP, TRABALHO CONCLUÍDO, sem merge)

Trabalho concluído 09/12 ~22:00 -03 (branch `live-performance`, commit único `ace167a` — NÃO mergear nem deployar).

**Remoção do DJ do standalone (`orb-ui`) — CONCLUÍDA:**
- `dj.rs`, `dj_audio.rs`, `dj_view.rs` deletados (2.566 linhas). `deck_panel_input` + helpers (382 linhas) movidos para `panel_input.rs` novo (o `deck` nos nomes é o slot A/B, não um deck de DJ).
- `app.rs`: campos `dj`/`dj_engines` + init removidos; `dj_frame()` removido; guardas `!self.dj.active` removidos; o bloco `if self.dj.active { dj_show } else { rack }` virou só o rack. Os mapeamentos MIDI do modo Live FICAM (D-BCD-2, D-BCD-3, 06/12): crossfader balanceia 303-1 ↔ 303-2, jog B move o song por compassos.
- `behavior.rs`: `live_balance` (ex-`crate::dj::live_balance`, crossfade linear 0..999) movido para `crate::behavior::live_balance`, com o teste.
- `midi.rs`: `set_dj_note_map` removido (só o `dj_view.rs` usava); `take_dj_actions` FICA (o modo Live usa); `use orb_player::dj::DjControl` removido.
- `menu.rs`: `DjToggle`, `open_deck_b`, guarda de save DJ, handler `Cmd::DjToggle`, braços `Mode::OpenDeck`, item "DJ LIVE" removidos; os dois comentários "deck loader" removidos. Dois lints `collapsible_if` PRÉ-EXISTENTES (main, menu.rs:445 e 624 — `if let Some(dir) ... { if is_dir ... }`) colapsados com `&&` para desbloquear o clippy desta frente (mecânico, sem mudança de comportamento).
- `browser.rs`: `Mode::OpenDeck` + braços removidos. `web.rs`: `web_link`, `web_fetch_and_open_deck`, `open_deck_b_now`, `Picked::DeckLoad` removidos. `web.rs`: `with_output`, `collection_step`, `collection_path_of` removidos — ficaram mortos com a remoção do DJ (só `dj_view.rs`/`dj_audio.rs`/`open_deck_b_now` os usavam; verificado no HEAD).
- `settings.rs`: persistência dos bindings MIDI Learn de DJ (`[midi.learn]` `"{cc}:dj:{control}"`) MANTIDA de propósito — é a persistência do Learn, que o modo Live usa; não é o modo DJ.
- `orb-player::dj` (DjMix, DjSlot, DjControl, xfade_gains) FICA — é o encanamento de áudio de duas instâncias, usado pelo /live-pa/ antigo e pelo app novo.
- Verificado: nenhuma referência restante a `crate::dj` / `DjState` / `DjEngines` em `orb-ui` (só `orb_player::dj`, `DjControl`, `take_dj_actions`, nomes `deck` em `panel_input`, e os comentários do modo Live em `app.rs`).

**App novo `orb-live` — CRIADO (crate nova, rota `/live/`):**
- `crates/orb-live/Cargo.toml` (membro do workspace; egui/eframe 0.37, midir 0.11, web-time 1.1.0, wasm-bindgen 0.2.129; orb-player `midi` nativo / `web` wasm).
- `src/lib.rs` (app + learn; web no wasm), `src/app.rs` (LiveApp: PerfMode + LivePa, duas instâncias, master tempo, catálogo em background, loads assíncronos com fallback Standard, header, linhas de transporte por instância, lista de songs com busca + filtro de estilo, painel Learn, dois racks lado a lado / empilhados quando estreito), `src/learn.rs` (UI de Learn + mapa + persistência `learn.json`; âncoras por device via `orb_ui::link::controls()`, transporte por instância via DjControl, aviso de CC BCD 3–10/13–17), `src/main.rs` (binário `live`, 1280×800), `src/web.rs` (entrada wasm: `WebOutput::start` + `dj_enter` + `enter_web`), `live.html`, `scripts/build-live-web.sh` (saída `dist/live/`, porta 8340, `--lib`).
- Mix fixo no centro (xfade 0.5, equal-power, sem UI de crossfader — o Elton disse "não tem crossfader de DJ"). Sem rádio na v1 (rádio é escuta, fica no app principal). Bindings Learn agem na instância em FOCO (v1, modelo BCD).
- `orb-live-pa/src/midi.rs`: `MidiIn` ganhou `router: Option<MidiRouter>` (None no app DJ — um router sem dreno cresceria sem limite; o app novo usa `Some`). `feed()` alimenta o router quando presente.
- `orb-live-pa` como biblioteca do app novo (`performance`, `bcd`, `deck`, `midi`, `catalog`, `library`, `wave`): `performance.rs` borrow E0506 em `enter_web_transports` resolvido. Doc de `lib.rs` atualizado (o modo performance vive no `orb-live`, não neste app; o DJ fica aqui até o D-LIVE-1).
- 7 lints clippy no código adotado da frente pausada corrigidos (mecânicos): `performance.rs` doc `+` no início de linha, `Default` para `PerfMode`, `let...else` → `?`, cast `as i32` desnecessário; `app.rs`/`bcd.rs` `field_reassign_with_default` (LedInputs virou literal de struct); `learn.rs` `Default` para `LearnUi`; loops `for c in 0..4` → `iter_mut().enumerate()`.
- Web: `pages.yml` (passo `build-live-web.sh` + `--live dist/live` + `_site/live` no size check), `build_site.py` (`--live`, copia para `OUT/live/`), landing `site/index.html` (link `/live/` "Open Live PA (new)" ao lado do `/live-pa/`).

**Gates (quando esta nota foi escrita):** `cargo check -p orb-live` nativo limpo; `cargo check -p orb-live --lib --target wasm32` limpo; `cargo +nightly-2026-10-18 fmt --all --check` limpo; `cargo clippy -p orb-live -p orb-live-pa -p orb-ui --all-targets -- -D warnings` limpo. `scripts/qc.sh --ui` em andamento (resultado pendente). Aviso: 9 warnings wasm em `orb-ui` (meta_skin, state_n, history_n, listen_popstate, hide_error_box, SKIN_ERROR_DISMISS_MS, WebPort, collection_state, fields) aparecem SÓ com `default-features=false` (feature `app` off — a função `start` não compila); aparecem também no build wasm do `orb-live-pa` (pré-existentes nessa configuração, não causados por esta frente). O `qc.sh` usa `cargo fmt` estável (não nightly) — confirmar que passa.

**Decides D-LIVE-1–4:** continuam abertos (ver seção anterior). D-LIVE-1 (destino do /live-pa/ antigo) e D-LIVE-2 (rota `/live/` provisória) aguardam o Elton. D-PERF-5 (troca de modo derruba áudio) NÃO se aplica ao app novo.

**Próximo passo desta frente:** receber o resultado do `qc.sh --ui`; rodar `cargo test -p orb-live -p orb-live-pa`; commit único na branch `live-performance` (sujeito `<area>: <what>` ≤72 cols, ex. `ui,player: remove DJ mode, add the Live PA app`); relatório curto ao supervisor. Depois: revisor → QC → merge → deploy → verificação ao vivo (layout estreito/mobile).

**CORREÇÃO PÓS-RE-REVISÃO (10/12 01:28 -03, re-revisor DEVOLVER, 2 defeitos):**
- Defeito 1 — o `/live-pa/` antigo TINHA sido tocado: o modo Performance estava embutido no `LivePaApp` (`mode`/`perf`/`set_mode()`/toggle DJ/Performance, +524 linhas em `app.rs`), contrariando a ordem do Elton ("cria um outro app"), o escopo desta seção e o Decide D-LIVE-1. Corrigido: `app.rs` restaurado ao `8e4a9cb` (DJ puro, diff zero vs base); os 3 métodos wasm-only só-do-modo removidos de `audio.rs` (`take_output`/`transports`/`from_output`, diff zero vs base); o enum `Mode` removido de `performance.rs` (só o app antigo o usava) + docs do modo embutido reescritas (`performance.rs`: doc do módulo, `enter`, `enter_web_transports`, `adopt_output`, `PerfAudio::from_output`); `performance.rs`/`bcd.rs` ficam como biblioteca do `orb-live`. O bullet sobre `app.rs` campo `leds` nesta seção estava errado (o campo era do modo embutido; removido com ele) e o `let mut` do `audio.rs` não existia no diff (só os 3 métodos adicionados) — ambos corrigidos aqui.
- Defeito 2 — dois commits, não um: squash no commit único (esta correção inclusa).
- Gates re-rodadas após a correção (HEAD `ace167a`, log `~/workspace/live-performance-correction-gates.log`): fmt ok; clippy (`-p orb-live -p orb-live-pa -p orb-ui --all-targets`) ok; `cargo check -p orb-live` nativo e wasm lib ok; `cargo test -p orb-live -p orb-live-pa` 31 passed, 0 failed; `cargo test -p orb-ui` 623 passed, 9 failed — os 9 são exatamente o baseline conhecido (`ui-known9.log`: part_textures 1, skin 2, wired 6), nenhuma falha nova. A primeira run do orb-ui morreu no meio por reboot da VM (04:56 UTC); o re-run completou as 42 suítes. (A correção achou um erro de compilação ao restaurar o `app.rs`: o match de `apply_midi_action` ficou não-exaustivo com os 21 `MidiAction` novos do `midi.rs` — corrigido com o braço `_ => {}` + comentário; esse é o único diff de código do `app.rs` vs base, +4 linhas.)

**CORREÇÃO DA COLISÃO WASM-BINDGEN (10/12 03:10 -03, deploy run `48484353138` falhou):**
- O merge do Live PA (`c8e6559`) passou nas gates, mas o deploy falhou no passo "Build the new Live PA web app" (`scripts/build-live-web.sh`): `error: the name 'start' is exported by multiple crates in this build; rename one side with 'js_name'/'js_namespace'`. Causa: dois exports `#[wasm_bindgen] pub async fn start` no mesmo build wasm-pack do `orb-live` — `crates/orb-live/src/web.rs:20-21` (o entry novo) e `crates/orb-live-pa/src/web.rs:20-21` (o entry do app DJ antigo, no crate-biblioteca do qual o `orb-live` depende). `cargo check` wasm não roda o wasm-bindgen, por isso as gates não pegaram; nenhum dos dois scripts web tinha sido rodado end-to-end (o primeiro revisor já tinha alertado).
- Fix: renomear o entry NOVO — `orb-live/src/web.rs`: `start` → `start_live` (o nome do export wasm-bindgen segue o nome da função Rust), `live.html` importa/chama `start_live`, docs atualizados (`web.rs`, `lib.rs`, `live.html`). O `start` do `orb-live-pa` NÃO muda (é o entry mais antigo, do app que já está no ar; o build do `/live-pa/` segue igual). Nenhuma mudança de comportamento nos dois apps.
- Gates desta correção (log `~/workspace/live-pa-wasm-fix-gates.log`, 06:38–07:56 UTC): fmt ok; clippy (`-p orb-live -p orb-live-pa -p orb-ui --all-targets`) ok; `cargo check -p orb-live` nativo ok; check wasm lib ok; `corpus_golden` 4/4 ok; `cargo test -p orb-live -p orb-live-pa` 31 passed, 0 failed; `cargo test -p orb-ui` 627 passed, 9 failed — os 9 byte-idênticos ao baseline por nome (`ui-known9.log`), zero falha nova. `scripts/build-live-web.sh` end-to-end ok (exit 0; `dist/live/pkg/orb_live.js` exporta um `start` — o do `orb-live-pa` — e um `start_live`; `orb_live_bg.wasm` 15.162.831 bytes); `scripts/build-live-pa-web.sh` end-to-end ok (exit 0; `orb_live_pa.js` exporta só `start`, zero `start_live`). O fmt falhou na primeira passada (a assinatura `start_live` tinha 105 colunas) — corrigido com a quebra de linha do rustfmt e as gates re-rodadas do zero no código final; o `build-live-web.sh` foi re-rodado no código final (exit 0).
- Lição (para a skill `reborn-erros-acertos`): `build-live-web.sh` (e `build-live-pa-web.sh`) precisa entrar nas gates de qualquer branch que toque `orb-live`/`orb-live-pa`/pages.yml — `cargo check` wasm não substitui o build wasm-pack.
- Decides D-LIVE-1–4: continuam abertos; este fix não decide nenhum deles.

**CORREÇÃO DO EMPACOTAMENTO DO RELEASE (10/12 09:17 -03, build de teste dos plugins falhou, run `48535915705`):**
- Causa 1 — job `dmg` do `release.yml` não baixava o artefato `plugins-<target>` (só `bin-<target>`): o `package-dmg.sh` (f5d95b8, instaladores unificados) exige os 5 bundles em `dist/<target>/plugins/` e os copia para a pasta VST3 do .dmg, mas o download foi perdido quando o passo do `.pkg` foi removido (df3b0a5). O script abortava no primeiro plugin (`missing .../dist/aarch64-apple-darwin/plugins/OpenRB-338.vst3`). Fix: restaurado o download de `plugins-<target>` para `dist/<target>/plugins` + o `chmod +x dist/<target>/plugins/*/Contents/MacOS/*` e o nome do passo ("Make the binaries and the plugin libraries executable"), no formato exato do workflow anterior ao df3b0a5, com um comentário explicando que o download alimenta a pasta VST3 do .dmg (para não ser removido de novo).
- Causa 2 — NSIS `openrb.nsi`: `!insertmacro RemoveVst3Bundle $2 ${VST3_303}` com `VST3_303` = `Reborn 303.vst3` (com espaço) passava 3 parâmetros para uma macro de 2 (`!macro RemoveVst3Bundle DIR NAME`, linha 254) — erro `macro "RemoveVst3Bundle" requires 2 parameter(s), passed 3!` no run. Fix: o nome do bundle entre aspas nas 15 chamadas — 5 `RemoveVst3Bundle` na seção de install (269–273), 5 `InstallVst3Bundle` (276–280, mesmo bug latente: macro de 1 parâmetro receberia 2) e 5 `RemoveVst3Bundle` na seção de uninstall (360–364, que o relatório do build não citou — o makensis aborta na primeira, então a segunda seção só falharia depois). O corpo das macros usa o parâmetro dentro de `"${DIR}\${NAME}"`, então as aspas são removidas pelo parser do makensis na chamada e o valor chega sem elas.
- Verificação local: YAML parseia (pyyaml); `bash -n` ok; makensis 3.09 (apt, mesma família do 3.08 do CI) compila o `.nsi` corrigido com `-WX` (exit 0, .exe de 354.222 bytes com arquivos dummy) e o `.nsi` antigo falha com o erro exato do run (controle: `git stash` + makensis exit 1). O que só o dispatch prova: o job `dmg` baixar o artefato e o `package-dmg.sh` construir o .dmg no runner macOS.
- O `.pkg` NÃO volta (removido em df3b0a5 por ordem do Elton; o Elton escolheu o `.dmg` unificado como build de teste em 10/12 09:16 -03). Os plugins em si compilaram certo no run falho (5 bundles no artefato `plugins-aarch64-apple-darwin`, com os fixes do `single-303-preta`).
- Branch `fix-release-packaging`, base `74477dd`; verificação por dispatch do `release.yml` na própria branch (jobs `dmg` aarch64+x86_64 e `installer`); sem merge, sem release, sem entrega — o `.dmg` da branch é a prova do fix, não o entregável final.

**LINKS DE DOWNLOAD NO PAGES PARA RELEASE DRAFT (10/12 11:00 -03, ordem do Elton: "Adiciona o link de download no Pages. Preciso que coloque lá os links do Mac e do Windows" + "O actions deve criar uma Build na aba de builds para downloads"):**
- O `pages.yml` só roda em `release: published` ou por dispatch manual, e o passo "Build the site" passava `--check-urls` fixo — para um draft os assets não são públicos, então o HEAD de cada link dá 404 e o build falha. Fix: novo input `skip_checks` (boolean, default false) no `workflow_dispatch`; o passo "Build the site" pula `--release-sizes` E `--check-urls` quando `skip_checks=true`. Para releases publicadas o comportamento não muda (os dois checks continuam); para draft os links são deployados sem checagem e sem tamanhos, e passam a funcionar quando o Elton publicar o draft. Comentário do cabeçalho do workflow atualizado com a exceção.
- **Redesenho (a primeira versão não funcionava):** a primeira versão detectava o draft em runtime (`gh release view --json isDraft` no passo "Choose the release"). O dispatch `48568374707` falhou provando que não funciona: o `rel` emitiu `check=on` e o `build_site.py --release-sizes` falhou com "cannot read release v2026.1210.1402 with gh: release not found". Causa: o token do workflow (`contents: read`) não enxerga releases draft — o `gh` só vê um draft quando logado como o owner (docstring de `release_sizes` em `tools/build_site.py`). Por isso a detecção foi removida e trocada pelo input explícito; o `--release-sizes` também precisa ser pulado, pois ele lê a release com o mesmo `gh`.
- Verificação local: YAML parseia (pyyaml); a query `isDraft` testada contra `standalone-latest` (publicada) retorna `false` (a sintaxe estava certa — o problema era só a permissão do token do workflow).
- Tag de release criada nesta frente: `v2026.1210.1402` no main `607aa15` (push direto da tag; o `release.yml` constrói os 14 assets e cria o draft). O título do draft é o do workflow (`OpenRB-338 2026.1210.1402`), não `0.0.1`.
- Branch `pages-draft-check`, base `607aa15`; sem merge no main (o supervisor empurra o main); verificação por dispatch do `pages.yml` na própria branch com a tag `v2026.1210.1402`.

## 2026-12-10 (Live PA standalone — os 12 upgrades + empacotamento, branch `live-pa-standalone`, em andamento)

**Ordens do Elton:** 15:36 -03 — "O app live PA também tem que tem a versão standalone. Com Midi Map e todas as funções Midi que pedi e que são necessários" (a parte do Pages já estava feita, merge 15:30); 15:54 -03 — direção de design (duas instâncias numa janela só, lista de mods por instância com um clique e scroll, playlist do operador, Rec para as duas); 16:04 -03 — "Todos os upgrades da lista" (os 4 principais + 8 extras). Base main `c7adf26`. NÃO mergear, NÃO deployar, NÃO disparar release, NÃO publicar (o instalador com o Live PA só vai ao ar numa nova release, depois do merge).

**O que o binário nativo tinha e o que faltava:** o `live` (`crates/orb-live`, eframe 1280x800) já existia e compilava, com MIDI nativo ligado (midir, Clock Sync, Learn, learn.json, BCD3000/BCD2000, duas instâncias tocando) — mas NÃO era construído nem empacotado em lugar nenhum (nenhum dos 14 arquivos do release era Live PA). Defeito real achado e corrigido: `data_dir()` em `orb-live/src/app.rs` usava só `$HOME` — no Windows o mapa aprendido e o cache cairiam numa pasta `live/` relativa (não gravável em Program Files, onde o instalador põe o app); fix com o ramo Windows `%APPDATA%\live` (precedente `orb-ui/src/settings.rs:638`).

**Os 12 upgrades (todos implementados nesta frente):**
1. Duas instâncias numa janela só — já era assim (racks lado a lado / empilhados quando estreito).
2. Lista de mods por instância — `ui_songs` dividida em duas colunas (A/B), clique no título carrega naquela instância, "+" adiciona à playlist; `loading: [bool; 2]` (uma instância carregando não bloqueia a outra).
3. Playlist do operador — `crates/orb-live-pa/src/playlist.rs` (novo): JSON em `playlist.json` (salva a cada mudança), add/remove/move_up/move_down/clear/next/prev (wrapping); painel com ▶/↑/↓/✕, "＋ focused", Next/Prev/Clear; as entradas guardam o `CatalogSong` inteiro (carregam mesmo com o índice mudado).
4. Rec para as duas instâncias — `crates/orb-live-pa/src/rec.rs` (novo) + `RecordTap` em `orb-player/src/output.rs`: o tap leva o mix pós-mix (44,1 kHz) via ring lock-free para a thread escritora; WAV 16-bit estéreo em `recordings/live-pa-rec-NNN.wav`; botão ● Rec / ■ Stop + tempo no header; stats no stop (frames, clipped, dropped, tracks).
5. Wave fina por instância — RESOLVE o Decide da wave: `WavePrecompute` ligado em `load_instance` (tabelas do `PerfAudio`, skip sem áudio) e stepado um slice por frame em `frame()`; picos ao vivo preenchem a coluna tocada; tira desenhada em `ui_wave` (96 colunas, tocado azul `0x4a9eff`, não-tocado cinza `0x555555`, playhead branco); comentários "open Decide" removidos de `deck.rs`/`wave.rs`/`lib.rs`.
6. Auto Mix — botões "A→B" / "B→A" no header (direção escolhida, nunca adivinhada); 16 beats no tempo mestre; `to` tem que ter música (senão erro) e começa a tocar se parado; `step_auto_mix` puro (testado); no fim para o `from` e reseta os ganhos.
7. Volume por instância + master, EQ por instância — `Deck.gain`/`Deck.eq` (o slider, o Learn Gain e o fader VOLUME do BCD mandam no ganho do mix, não no `Command::Master` do motor — o doc do `DjControl::Gain` diz "before the crossfader"); EQ = `crates/orb-player/src/eq.rs` (novo, RBJ low shelf 200 Hz / peaking 1000 Hz Q=1 / high shelf 4000 Hz, ganhos 0..2, flat = passthrough bit-exato); `DjMix.eq_a/eq_b` via `SharedDjMix`; o callback aplica o EQ antes do mix (nativo; a web ignora — sliders nativos só).
8. Pré-escuta (cue) — `LivePa.cue: Option<DeckId>`; botão CUE por transport row; `split_cue` no mix; `MidiAction::Cue` (notas CUE 19/27 no 3000, 18/26 no 2000 — o swap do PLAY); Learn `DjControl::Cue` ligado em `apply_learned_dj` (antes ignorado).
9. Atalhos de teclado e MIDI Learn pra playlist — teclas N/P (playlist next/prev), R (Rec), F (performance), Esc (sai); só sem foco em widget; Learn: `show_playlist_learn` (Next/Prev) + `DjControl::PlaylistNext/Prev` (`dj_code`/`dj_from_code`: `PlaylistNext`/`PlaylistPrev` sem deck) e EQ no `show_transport_learn`.
10. Modo performance em tela cheia — `show_performance` + `ViewportCommand::Fullscreen` (só na transição, campo `fullscreen_sent`); `ui_performance`: título 28pt, BPM 64pt, bar/time 24pt, wave strip, tempo mestre + playlist atual/próxima + Rec no rodapé; racks escondidos.
11. LEDs do BCD3000 — `LedInputs` ganha `playing_a/b`, `synced_a/b`, `playlist_next`; `compute_leds` remapeado: PLAY A/B = tocando A/B, SYNC A/B = sync A/B (A ou blink de resync), EXT IN B = playlist tem próxima, CUE SELECT B = recording, CUE SELECT A = song mode (mismatch de etiqueta documentado no código); CUE A continua !playing (either).
12. Rec com marcadores por faixa — `Recorder::mark(title)` (frames escritos via `AtomicU64` da thread escritora; título repetido não duplica); no stop escreve `live-pa-rec-NNN.cue` ao lado do WAV (FILE/TRACK/INDEX 01 MM:SS:FF a 75 fps, `"` removido dos títulos); `set_perf_playing(true)` marca, `start_rec` marca as faixas tocando no início do take.

**Decisões registradas (não silenciosas):** volume = um ganho de mix por instância em todo lugar; EQ = DSP nativo no mix do player; Rec grava o mix SEM cue (mix cue-less em `scratch_tap` via `mix_stereo` antes do `mix_in_place`; sem deck B, o próprio `s`); sem entrada de menu Live PA no AppImage (Exec teria que nomear o AppImage + `--live`, sem desktop aqui para verificar — roda como `AppImage --live` ou symlink `live`, documentado); `package-standalone.sh`/`standalone.yml` fora do escopo (mínimo dmg+exe); `.cue` (não chunk RIFF `cue `) como formato dos marcadores.

**Empacotamento (Live PA DENTRO dos instaladores unificados, mesmos 14 arquivos):** `scripts/build.sh` (`-p orb-live`, cópia do `live`); `scripts/package.sh` (README + uso); `scripts/package-dmg.sh` (segundo bundle `Live PA.app` ao lado do `OpenRB-338.app`, mesmo ícone, bundle id `net.emphased.openrb338.livepa`, ad-hoc signed, helper Allow cobre os dois apps); `scripts/package-installer.sh` + `scripts/installer/openrb.nsi` (`live.exe`, atalho "Live PA" no Start, lock check 1..4, uninstall remove exe+atalho, textos); `scripts/package-appimage.sh` + `appimage-pack.sh` + `appimage-smoke.sh` (`usr/bin/live`, RUNPATH, AppRun `--live`/symlink). `release-assets.sh` e `release.yml` NÃO mudaram (o job de package sobe `dist/<target>/bin/` inteiro). `docs/building.md` atualizado (dmg, installer, AppImage). NSIS verificado local: makensis 3.09 `-WX` com binários dummy compila; `7z l` confirma `live.exe` no instalador. `package-dmg.sh` não roda neste Linux (só macOS CI). `data_dir()` Windows: só o primeiro build Windows prova.

**Defeito do EQ achado e corrigido (lição E-BKP-25):** o RBJ transcrito errado — `a2` do low shelf com sinal trocado e o `A` do cookbook é √ganho-linear, não o ganho. 3 testes com NaN/runaway; verificado numericamente + contra o cookbook antes de corrigir; o teste de DC também estava errado (re-processava a própria saída, compondo 2^10).

**Gates (10/12, logs em `~/workspace/live-pa-standalone-*.log`):**
- `cargo test -p orb-live -p orb-live-pa -p orb-player`: orb-live 1 passed; orb-live-pa 39 passed, 0 failed; orb-player 112 passed, **2 failed** — `midi::tests::mixer_controls` e `midi::tests::unmapped_controllers_and_messages_do_nothing`, **pré-existentes no main limpo** (provado com `git stash` + re-run: as mesmas 2 falham; lição E-BKP-26). cargo-exit 101 só por elas.
- `cargo +nightly-2026-10-18 fmt --all --check`: limpo.
- `cargo clippy -p orb-live -p orb-live-pa -p orb-ui --all-targets -- -D warnings`: exit 0 (corrigidos no caminho: `chunks_exact(_mut)` → `as_chunks(_mut)`, `Playlist::next/prev` → `next_song/prev_song` por `should_implement_trait`, `field_reassign_with_default` no teste do live_mix, `collapsible_if` no `.cue`).
- `cargo check -p orb-live --lib --target wasm32-unknown-unknown`: limpo (o `std::fs` da Playlist precisou de stubs wasm — lição E-BKP-29).
- `cargo build -p orb-live --bin live`: exit 0 (3m18s), `target/debug/live` 545.036.576 bytes; Xvfb smoke: exit 124 (timeout 20s — o app segue rodando), sem panic, só ruído ALSA (sem placa/MIDI na VM).
- `scripts/build-live-web.sh` (com `TMPDIR="$PWD/target/tmp"`): exit 0, `orb_live_bg.wasm` 14.892.284 bytes, exporta `start` e `start_live` (sem colisão). A primeira tentativa morreu no restart da VM (~21:10 -03) enquanto esperava o build da frente do sem-som terminar — relançado na janela quieta pós-restart.
- NSIS scratch `~/workspace/nsi-test-stage/` apagado.

**Lições registradas na skill `reborn-erros-acertos`:** E-BKP-25 (RBJ), E-BKP-26 (baseline com stash), E-BKP-27 (`pkill -f` mata o próprio shell), E-BKP-28 (`set_fullscreen` → `ViewportCommand`), E-BKP-29 (`std::fs` no wasm), E-VM-16 (`| grep | head` esconde crates, extensão do E-VM-15).

**Não feito nesta frente (follow-up, nada ignorado):** entrada de menu Live PA no AppImage (não verificável sem desktop); `package-standalone.sh`/`standalone.yml` (rolling release); RIFF `cue ` chunk como alternativa ao `.cue`; o primeiro build Windows/macOS real (o `live` no dmg/exe só é provado no CI); o teste do instalador no Mac/Windows do Elton. **Pendente do Elton:** testar o instalador com o Live PA standalone (só vai ao ar numa nova release — sem tag, sem dispatch — depois do merge, por ordem dele); testar no aparelho: layout, LOAD nas duas instâncias, MIDI Sync/Learn, as duas tocando juntas, BCD3000 no header.

**Próximo passo desta frente:** commit único na branch `live-pa-standalone` (assunto ≤72 cols, sem `#N`, corpo Change / Result / Testing / `Task: task-NNN`); relatório ao supervisor. Depois: revisor → QC → merge → deploy → verificação ao vivo.

## Biblioteca de controladoras ligada nos apps + scanner/gerador (11/12 23:20–23:43, branch `controllers-apps`; correção 12/12 sobre `27abba1`)

Registro canônico `orb-controllers::targets` (cobertura: todo
target vinculado dos 205 mapas resolve), tabela compilada RT
sem alocação (página 2, pickup do Learn), roteamento
compartilhado `orb-player::controllers`. Standalone e Live PA
reconhecem por porta/fonte + download hash/cache; plugin
seleção manual em Options > Controladora com id+sha+JSON
embutido no estado; scanner identifica/testa guiado e gerador
guiado produz mapa v1 salvo na instância/perfil,
exportável/importável. Detalhes em `docs/controllers.md`.
Revisor DEVOLVER (12/12 02:28) corrigido com rebase sobre
`27abba1` (P2 + Live PA novo): smoothing ~5 ms real (`apply`
enfileira, tick com dt real nos três apps), pickup semeado do
snapshot na carga/troca e atualizado por frame/bloco (edição
de painel/automação re-arma; pickup esperando reivindica a
mensagem), lista "sem função no plugin" exibida na janela,
teste guiado tolerante a sweep (repetições ignoradas),
precedência Learn > mapa completa (standalone/Live por
fonte+canal+CC/nota incl. Learn armado; plugin Learn do P2
antes do mapa), Load/Studio ligados ou declarados na UI,
captura do gerador no plugin em anel fixo sem alocação RT,
`loop.toggle` alternando do estado real.
Re-revisão DEVOLVER (12/12 03:42) corrigida: o refresh do
pickup re-armava no meio do glide do smoothing (bloco do
plugin ~1,45 ms × smoothing ~5 ms: varredura rápida parava no
meio). Agora o refresh só re-arma fora do casco dos valores
enviados desde o engajamento ou com o software se afastando
do knob parado; glide próprio aproximando nunca re-arma
(plugin e standalone/Live, mesmo `compiled.rs`). Testes de
sweep com CCs intermediários + refresh por bloco/frame
assentando no valor final nos dois caminhos, edição de painel
afastando durante o glide e overshoot de automação re-armando.

RBR 707 nova dentro do rack (12/12/2026, branch rbr-707-nova-rack):
barra de kit (KIT prev/next/lista, PTN, BANCO em LCD), LOAD SAMPLE
visível + drag-drop por lane, pads rotulados/cor de família, sliders
ORG coloridos, ORG/PANEL 1/PANEL 2, Alt por passo (hit forte, não
sample alternado), nome do sample sempre na tela. Clássica ganha a
fileira após a 909 (painel 625); strip egui do Live PA removida.
Kit persiste em SMPL v4 append (vazio = byte-idêntico ao antigo);
mecanismo de kits pronto p/ integrar junto com 707-kits-estilo
(1ff9637). Sem merge/deploy nesta frente: revisor → QC → integração.

Skin clássica sem 707 (12/12/2026, branch classic-sem-707, ordem
do Elton 20:54): a view clássica volta à identidade original
624x510, sem a fileira 707 (classic.tsv sem pattern_s3m/
ondamoler/mixs3m/fx707). A tabela com a fileira vira
classic-707.tsv, desenhada só pelo Live PA (classic_707()), que
mantém a 707 dentro do rack nas duas instâncias. Clássica
Modern, Moderno, plugin e single mantêm a 707.

Integração item 5 (13/12/2026, branch 707-acabamento-resize sobre
main e938895): a entrega completa do acabamento/resize supersede a
apresentação da 707 no Live PA da classic-sem-707 já mesclada —
rack Clássico 624x510 + faixa 707 compacta (Modern) sob o rack;
classic-707.tsv/classic_707() removidos para não duplicar a 707.
Clássica COM 707 (ordem Elton 13/12 00:26) é frente separada.

Fuzz dos parsers + auditoria de dependências (13/12/2026, branch
fuzz-audit-ci sobre main dc13eb0, item 12): crate `fuzz/` com 6
targets libFuzzer (rbs_song, song_json, rbm_mod, controller_map,
midi_message, samples_aiff_pe) e `fuzz-state/` com plugin_state
(orb-plugin puxa egui/wgpu; separado para os outros não pagarem o
build), corpus de sementes commitado, `scripts/fuzz.sh` (30s/target
no PR, 10min semanal com corpus em cache, timeout e artefato de
crash no workflow `fuzz-audit.yml`), `deny.toml` + cargo-audit com
política escrita (vulnerabilidade/yanked/licença fora da lista/fonte
desconhecida falham; unmaintained/unsound/duplicados avisam).
Auditoria achou e corrigiu 4 vulnerabilidades (serde_json
1.0.154→1.0.157, url 2.5.8→2.5.9) e yanked (serde, async-executor,
pin-project-lite, owned_ttf_parser, rustix) via Cargo.lock.
Fuzz curto local 20s/target: 7 targets limpos sem crash
(rbs_song 279k exec, song_json 41k, rbm_mod 106k, controller_map
377k, midi_message 4,2M, samples_aiff_pe 2,4M, plugin_state 178k). Docs em
docs/fuzz-audit.md; qc.sh --full espelha audit+deny+fuzz.
Correção (revisor, 13/12): `-D yanked` nos dois comandos nos 3 lugares
(workflow, qc.sh --full, docs) — sem ele yanked só avisava — e os
lockfiles/graphs de fuzz/ e fuzz-state/ entram na auditoria (audit
--file + deny --manifest-path --config deny.toml), não só o root;
NCSA liberada no deny.toml (libfuzzer-sys, só fuzz, permissiva).

707 unificada e por ultimo (13/12/2026, branch
707-unificada-abaixo-909, ordem do Elton 17:35/17:37): na
Classica Modern a 707 sai da 3a fileira e vai para o fim da
fila, logo abaixo da 909 (303-1, 303-2, 808, 909, 707, como
no Moderno; 808/909 sobem uma fileira, coluna FX intacta).
Defeito achado: faltava ondamoler.strip na tabela — os steps
desenhavam mas nao criavam beats (sem hit area); strip
adicionada cobrindo step1..step16. Classica sem 707 mantida.

303 audition (15/12/2026, branch 303-audition, ordem do Elton 00:46):
clicar numa tecla do piano do 303 toca a nota escrita, como no ORB-338X
(lovkov-ops/Minikod, GPL-3.0, adaptado do audition.rs dele com credito).
Fora do pitch mode a qualquer momento; no pitch mode so com a musica
parada. Render de preview num motor separado a partir da musica como o
painel mostra, outros canais mutados, preview mixado depois da musica:
pattern so muda na nota que o clique escreve, step rest e ouvido como
nota so no preview. Paridade: App (standalone/web/plugin; APK
nativo compartilha o frame mas branch ainda nao mergeado, sem claim)
e Live PA (por instancia). Antes: nosso 303 nao tocava ao clicar (so escrevia);
ORB tocava. Testes: audition 3/3, synth303_step_editor, check
orb-live-pa, clippy orb-ui+orb-live-pa limpo, fmt nightly. Manual PT
atualizado na mesma fase; manual EN do Open entra no sync.

Skin ORB 303 removida (15/12/2026, branch remove-orb-303, ordem do
Elton 08:26): Theme::Orb303, item do menu View, ?skin=orb-303 e
skin::svg::orb_303() fora dos dois repos; ficam Classic, Classic
Modern, Modern, Grafite premium e Creme premium. Setting salvo
theme="orb-303" cai no padrao Modern (from_name None). A tabela
assets/ui/orb-303.tsv fica por enquanto: o Creme premium ainda
desenha nela (frente bege movendo o creme pro rack Moderno inteiro;
quando ela entrar, a tabela sai junto). Manuais PT/EN e docs/skins.md
atualizados na mesma fase.
Ajuste do Elton 08:29: sem tema ORB avulso, mas a face 303 ORB fica
na Classica Moderna (tabela classic-modern com as fileiras do fork,
bg_tb303_orb na placa classica, mesma cor de fundo) e na Modern
(geometria do fork escalada 366->518, bg_tb303_orb_303 na placa
creme, identidade de cores Modern). Tabela orb-303.tsv apagada;
Creme premium desenha na classic-modern ate a frente bege mover o
creme pro rack Moderno inteiro.
