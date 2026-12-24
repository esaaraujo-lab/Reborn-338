# Forks OpenRB-338 — WEB / COLEÇÕES / FERRAMENTAS / CI / BUILD

Análise 15/12/2026, só leitura via `gh api` (nenhum código externo executado/clonado).
Base: `pingw33n/OpenRB-338` (GPL-3.0, main, pushed 08/12/2026).
Forks diretos listados pela API: 48 (contador do repo diz 54); 38 sem nenhum commit
próprio (ahead 0). Com commits próprios: KazMace, skottieb, tedbdd-ai, SolidJoke,
lovkov-ops, smldms, dengopaiv, stevexfer, deenbee (+ esaaraujo-lab, nosso).
Indiretos (fork=false, snapshot/vendored): WebBuild, gitribs, monovolt, Orb-Bass.

## Tabela-resumo

| repo | melhoria (escopo) | licença | aproveitar? |
|---|---|---|---|
| lovkov-ops/ORB-338X | Web completa: AudioWorklet FIFO, PWA offline, IndexedDB, FS local, touch, zip web no release | GPL-3.0 | **SIM — prioridade web** (portar conceito; base 375 atrás) |
| Marcoticx/OpenRB-338-WebBuild | Ponte MOD LAB→engine (pattern 98B) + página de teste + artifact web | GPL-3.0 | Parcial: ideia/teste; workflow não (upstream já tem pages/build-web) |
| gitribs/OpenRB-ModLoader (+PCF/Distort/Delay) | JUCE/CMake AU/VST3/standalone, loader mods/songs, drag-MIDI/print TRAK, DAT/ISO | GPL-3.0; JUCE AGPLv3 | Só ideias; não importar JUCE; sem CI/release |
| agentr303/monovolt | Plugin 1 voz: workflow macOS-arm, instalador NSIS Win, preview/screenshot sem host | GPL-3.0 | SIM packaging/preview; CLAP não (Reborn é VST3-only) |
| deenbee/Orb-Bass | Módulos VCV Rack, `tools/make_art.py`, plugin.json 2.12.0 | GPL-3.0-only | Se houver frente VCV; sem CI/release |
| deenbee/OpenRB-338 (=OpenRB-F38) | Rebrand F38, packaging release (exe solto, sem snap), master rack Vinyl/BCSH | GPL-3.0 | Cherry-pick manual só; histórico reescrito, CI falhando, sem web |
| smldms/Acid-Recall | `midi-windows.yml`, rolling Windows preview, publish script, setup ASIO | GPL-3.0 | SIM workflow Windows isolado |
| dengopaiv/accessible-openrb-338 | Diagnóstico Windows (win_diag, uia_tree, debug kit), portable zip, changelog no zip, manifests coleções | GPL-3.0 | SIM ferramentas Win; web foi recusada nesse fork |
| pingw33n/rb-songs + rb-mods (forks TheKikGen/twysto) | Coleções oficiais; forks 0 ahead (−18/−8) | **sem licença** (null) | Linkar/indexar só; nada dos forks |
| peffre/ReBirth-RB-338 | Fonte antiga de mods/songs creditada nas coleções | GPL-3.0 (rótulo) | Não redistribuir conteúdo de terceiros como próprio |

## Detalhes

### lovkov-ops/ORB-338X — melhor fonte web
198 ahead / 375 behind. Commits web: engine em AudioWorklet, painel completo no
browser com FIFO, disco em memória persistido em IndexedDB (upload/download/export/
autosave), PWA offline, atalhos protegidos do browser, abrir/salvar em pasta local
(File System Access), touch (tap/long-press=botão direito/2 dedos scroll/Zoom),
diálogos de song com Rename/Delete/Share, `ORB-338X-web.zip` no release
(`scripts/web-app.sh`, `web-build.sh`, `crates/orb-web/www/`).
CI+release verdes 14/12, releases frequentes. Risco: base antiga — portar por
conceito/cherry-pick revisado, não merge. Crédito: lovkov-ops (e conferir crédito
de UI do projeto ao importar arte).

### Marcoticx/OpenRB-338-WebBuild — snapshot, não fork
Criado 05/12, 6 commits, upload de fonte completa. Novidade real: adapter MOD LAB
em `crates/orb-web-demo` (`ModLabEngine`, pattern TB-303 de 98 bytes, tempo/play/
stop/master/state polling) + `modlab-engine-test.html` + `scripts/build-modlab.sh`.
Workflows `build-web.yml` (dispatch, Rust 1.99.1, wasm-bindgen 0.2.129, artifact zip
30d) e `main.yml` duplicam o `scripts/build-web.sh`/`pages.yml` do upstream.
Run do main verde 05/12, mas `ci.yml` falhando. Aproveitar: padrão de página de
teste isolada da engine; não adotar os workflows.

### gitribs — extrações JUCE, sem CI
`OpenRB-ModLoader` (808/909, carrega .rbm/.rbs, song mode segue host, drag MIDI
pra track, print de TRAKs em automação, efeitos-usados export, splash modal,
DAT/ISO sem extrair, paths lembrados) + `OpenRB-PCF`, `OpenRB-Distort`,
`OpenRB-Delay`. Build CMake+JUCE (`scripts/build.sh`, `package-macos.sh`,
entitlements), engine vendored em `third_party/`. Sem workflows nem releases.
Licença GPL-3.0-only, mas JUCE sob AGPLv3 — importar código arrasta obrigações;
usar só como referência de UX/ferramenta (print TRAK, drag-MIDI).

### agentr303/monovolt — packaging de plugin enxuto
Snapshot do upstream + `crates/monovolt` (voz 303 intacta, resample c/ latência
reportada). Só 4 commits próprios: plugin, `macos-arm.yml` (verde), instalador
NSIS Windows (`scripts/package-monovolt-installer.sh`), example `preview` que
gera screenshot do painel sem host. Release monovolt-v0.1.0; `ci.yml` falhando.
Aproveitar instalador/preview/workflow mac; ignorar CLAP.

### deenbee/Orb-Bass + F38
Orb-Bass: módulos VCV (Bass/FX/Mix/PCF/Vinyl/BCSH/Walk), `Makefile`+`build.sh`,
`tools/make_art.py` gera painéis/knobs, `plugin.json` GPL-3.0-only, sem CI/release.
**F38 = `deenbee/OpenRB-338` rebatizado OpenRB-F38** (README/logo), fork direto mas
com histórico reescrito ("reinicio limpio", compare = no common ancestor) — cherry-pick
manual apenas. Sem web/pages (só ci+release, CI falhando nas últimas runs);
packaging: exe solto no release, snaps removidos, release lista pacotes faltantes.
Vinyl/BCSH do master rack F38 são a origem dos módulos Orb-Bass. Crédito: deenbee.

### smldms/Acid-Recall — CI Windows
100 ahead/375 behind. `midi-windows.yml` ("Windows VST3", verde 13/12), rolling
`windows-preview` release, `scripts/publish-acid-release.sh`, `setup-asio.ps1`,
checks Windows independentes. `ci.yml` em action_required. Sem web. Aproveitar o
workflow Windows isolado e o preview rolante.

### dengopaiv/accessible-openrb-338 — ferramentas Windows
115 ahead/148 behind. Decisão explícita de **não** ter web (task-198). Útil:
`tools/win_diag.cmd`, `tools/uia_tree.ps1`, `scripts/win-debug-kit.ps1` (símbolos),
portable zip (settings/logs ao lado), changelog no repo e no zip, manifests das
coleções (326 mods/5685 songs), mod chooser com filtro, run log. Sem runs de
Actions listados; releases até 30/11. Aproveitar diagnóstico/portable.

### Coleções rb-songs / rb-mods
Oficiais do pingw33n, ligadas do README/site upstream; web upstream já indexa
(`tools/build_site.py`, `clone-collection.sh`, index v2, Pages pula clone se
commit igual). Forks TheKikGen/rb-songs e twysto/rb-mods: 0 ahead, só atrasados —
nada a aproveitar. **Sem arquivo de licença** e conteúdo de terceiros (créditos:
audiovst.mnx2010.nl, peffre, Reddit, archive.org): manter como link/índice com
crédito, não incorporar songs/mods ao repo como se fossem nossos. Idem peffre
(rótulo GPL-3.0 não limpa direito de songs/mods de terceiros).

### Fora do escopo, só registro
skottieb (orb-ffi C ABI/MPC), tedbdd-ai + stevexfer (FM-1 firmware),
SolidJoke (VST spike/xtask), KazMace (Android) — frentes próprias, nada de
web/coleções/CI aqui além do já conhecido.

## Recomendação (ordem)
1. Web: estudar/portar PWA+IndexedDB+FS local+touch do lovkov-ops.
2. CI/build: workflow Windows isolado (smldms), preview sem host + NSIS (monovolt),
   diagnóstico Windows (dengopaiv).
3. Referência apenas: gitribs (JUCE/AGPL), WebBuild (teste MOD LAB), F38/Orb-Bass.
4. Coleções: seguir upstream por índice/link; forks sem novidade.
