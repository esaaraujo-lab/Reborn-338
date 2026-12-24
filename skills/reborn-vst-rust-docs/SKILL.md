---
name: reborn-vst-rust-docs
description: "Pesquisa por ordem do dono (12/12/2026 12:35 -03): toda a documentação de plugins VST para Rust + skills de plugins Rust. Stack nosso: VST3 via nice-plug 0.4.2, egui/baseview, rack+singles, MIDI in/out, 250 parâmetros. Relacionadas: reborn-plugins-opensource (estado da arte/ decisões),…"
---

# Plugins VST em Rust — documentação mapeada (Reborn 338)

Pesquisa por ordem do dono (12/12/2026 12:35 -03): toda a documentação
de plugins VST para Rust + skills de plugins Rust. Stack nosso: VST3 via
nice-plug 0.4.2, egui/baseview, rack+singles, MIDI in/out, 250
parâmetros. Relacionadas: `reborn-plugins-opensource` (estado da arte/
decisões), `reborn-vst3-suite`, `reborn-midi`, `reborn-controladoras`,
`reborn-rust-dev-correcao`, `reborn-deploy`, `reborn-erros-acertos`.

## VST3 / Steinberg (fonte normativa)

- Portal: https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/API+Documentation/Index.html
  — processor × edit controller, threading, estado processor=DSP /
  controller=GUI.
- SDK: https://github.com/steinbergmedia/vst3sdk — **MIT desde 3.8**
  (out/2025); validator CLI + test host. Marca VST/logo é trademark
  separada da licença.
- Parâmetros: ID estável independente de posição, normalized 0–1,
  stepCount, filas `IParameterChanges` com sample offset, gesto
  begin/perform/endEdit, smoothing anti-zipper. **ParamID e class ID
  nunca mudam após release** — renomear quebra projeto/automação.
- **MIDI não é MIDI cru no VST3**: notas via `IEventList`; CC/pitch
  bend/aftertouch viram parâmetro via `IMidiMapping` (CC 0–127,
  aftertouch=128, bend=129); saída CC = evento legacy. Hosts variam e
  há host que nunca chama `getMidiControllerAssignment` — ponto mais
  frágil do formato; testar por DAW, não assumir. (É por isso que
  controladora no plugin é seleção manual: evento sem identidade.)
- Threading: process RT (sem lock/alloc/syscall); alocar em
  setupProcessing/setActive; estado salva/carrega com áudio rodando.

## nice-plug 0.4.2 (framework atual)

- https://codeberg.org/Sekwah/nice-plug (ISC; adapters MIT/Apache) e
  docs da versão: http://docs.rs/nice-plug/0.4.2/nice_plug/prelude/index.html
- Automação sample-accurate **opt-in** (`SAMPLE_ACCURATE_AUTOMATION`);
  note expression/CC/bend VST3+CLAP; background tasks RT-safe;
  `ParamSetter` só main thread; editor resize hint; bundler xtask.
- Parâmetros `#[id="..."]` estável, smoothers/callbacks,
  `#[persist="key"]` p/ estado não-parâmetro, migrações de estado,
  grupos nested e arrays — usar migração ao mudar formato persistido.
- Licença: nih-plug antigo tinha `vst3-sys` GPLv3; nice-plug usa
  bindings permissivos (`vst3` crate MIT/Apache). README de fork ainda
  diz GPLv3 = desatualizado. **Auditar Cargo.lock real** (com egui)
  sem GPL e incluir aviso MIT Steinberg + ISC na distribuição.
- Não gera AU/AAX/LV2; teste macOS limitado. CLAP sai por macro extra.

## Bindings Rust

- coupler-rs/vst3-rs (crate `vst3`, MIT/Apache): gerados dos headers,
  unsafe sem abstração — base permissiva; direto só p/ furar framework.
- RustAudio/vst3-sys: **GPLv3, evitar**.
- clap-sys (MIT/Apache) base do CLAP; Clack = wrappers seguros CLAP.

## CLAP

- https://github.com/free-audio/clap (MIT): ABI estável, extensões,
  thread spec por método. Ganha modulação poli + fila única de eventos.
- Carregado por REAPER/Bitwig/FL/Studio One; **não** Ableton/Logic/
  Pro Tools. VST3+CLAP cobre Ableton/REAPER/Bitwig/FL/Studio One/Cubase.

## Editor egui/baseview

- baseview (MIT/Apache) janela filha; forks proliferando — fixar
  versão/fork, não misturar.
- Resize/escala negociados com o host (`checkSizeConstraint` VST3);
  janela que redimensiona sozinha quebra em DAW. Tamanho persistido no
  estado. Testar abrir/fechar/reabrir + múltiplas instâncias
  (rack+singles) — vazamento de janela é falha clássica.

## Validação (gate por release)

- Steinberg validator (oficial) + pluginval ≥5, ideal 10 (fuzz de
  parâmetros, thread-safety, **alocação na thread de áudio**, checksum
  de estado) + clap-validator se CLAP + smoke manual Ableton/REAPER.
  Validador não substitui DAW real (MIDI CC só aparece em host real).
- Rodar validator em PR/CI p/ ordem de chamada/refcount/pré-condições.
- **Gate implementado (13/12/2026, item 11, branch `gate-validators`):**
  `scripts/validate-plugin.sh` roda os dois nos 5 bundles (rack+singles;
  faltando um, falha). Steinberg buildado do SDK pinado por commit
  (3.8.1 `3cdf9ca`, MIT; só o target validator via
  `scripts/validator/CMakeLists.txt` — top-level do SDK puxa
  editorhost/GTK+vstgui), pluginval 1.0.4 pinado SHA-256 por SO
  (incl. Windows/Git Bash). CI (ubuntu/mac/windows) = pluginval 5;
  release (`release.yml`, draft `needs` o job) = `--strictness 10
  --extensive` (Steinberg `-e`). Cache `target/validators/`, checksum
  reconferido, falha nomeia bundle+validator, ferramenta faltando =
  falha clara (nunca skip). Evidência Linux: 5/5 nos dois níveis
  (47/47 e extensivo 537/537; pluginval 5 e 10 SUCCESS). Doc:
  `docs/building.md` "Validating". Lição: bundle default =
  `target/bundled` fazia `cp` p/ dentro de si e matava o job CI antes
  do validator — gate vermelho pode ser o harness, não o plugin.

## Assinatura/instaladores/DAW

- macOS: Developer ID (~US$99/ano), codesign hardened runtime,
  notarytool, stapler, universal x86_64+arm64; sem isso, quarantine.
- Windows sem assinatura = SmartScreen (EV evita). Bundle .vst3 por
  plataforma, compilar nativo em cada SO. AAX exige PACE/iLok + SDK
  Avid + aprovação.
- Logic só AU, Pro Tools só AAX: fora de alcance do nice-plug —
  limite conhecido declarado, não bug. Decisão de produto separada.

## Skills de agente sobre plugins (auditadas)

- plugin-workflow release — https://github.com/yarinb/plugin-workflow/blob/HEAD/.claude/skills/plugin-release/SKILL.md
  (assinatura/notarização/bundle; mais útil direto)
- iPlug2 validate/pluginval — comandos reaproveitáveis fora do iPlug2.
- doublej/audio-effects: sem revisão de segurança — auditar antes.
- Agensi paga não auditável = risco. Nenhuma oficial do nice-plug.

## Lacunas/riscos do uso atual (priorizado)

1. ~~Gate automatizado validator+pluginval por release~~ FEITO 13/12 (item 11, acima); falta só a prova mac/windows no CI.
2. Auditoria de licença do Cargo.lock + avisos na distribuição.
3. IDs/persist como contrato permanente + migrações de estado.
4. MIDI CC/bend por DAW documentado (Ableton × REAPER diferem).
5. Sample-accurate: confirmar fatiamento do buffer pelo framework.
6. RT: background tasks p/ sample/preset, atomics p/ parâmetro
   (detalhe e issues do código em `reborn-rust-dev-correcao`).
7. Editor resize/multi-instância; latência/tail/bypass/bus layouts
   declarados + restartComponent ao mudar.
8. macOS: universal+assinatura+notarização como processo montado.

## Relacionadas

- `reborn-vst3-suite` — suíte.
- `reborn-plugins-opensource` — estado da arte.
- `reborn-rust-dev-correcao` — Rust RT.
