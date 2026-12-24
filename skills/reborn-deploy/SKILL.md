---
name: reborn-deploy
description: "Como buildar, empacotar, publicar e deployar o Reborn. Repos e scripts são SÓ LEITURA para esta skill — o deploy em si roda pelos comandos abaixo."
---

# Deploy do Reborn 338

Como buildar, empacotar, publicar e deployar o Reborn. Repos e scripts são SÓ LEITURA para esta skill — o deploy em si roda pelos comandos abaixo.

## Regras do ambiente (VM)

- `export PATH="$HOME/.cargo/bin:$PATH"` — Cargo não está no PATH.
- `CARGO_INCREMENTAL=0` em builds longos; **nunca dois builds cargo em paralelo** (a VM mata por SIGTERM/OOM sob carga).
- Toolchain pinada em `rust-toolchain.toml` (Rust 1.99.1); fmt usa nightly pinado `nightly-2026-10-18` (CI).
- Versão = hora UTC do build, formato `YYYY.MMDD.HHMM` (`scripts/version.sh`, `SOURCE_DATE_EPOCH`).

## Scripts (`~/workspace/src/OpenRB-338/scripts/`)

| Script | O que faz |
|---|---|
| `build.sh TARGET` | Build de um target em `dist/<target>/bin`. |
| `build-all.sh [targets...]` | Todos os 6 targets (aarch64/x86_64 × darwin/windows-msvc/linux-gnu); Linux fora do Linux exige Docker, Windows fora do Windows exige `cargo-xwin`; lista os pulados. |
| `build-web.sh` | Página web em `dist/web/` (wasm32-unknown-unknown + wasm-bindgen 0.2.129 + wasm-opt binaryen v133). |
| `package.sh TARGET` | Chama `build.sh` e empacota `dist/<target>/OpenRB-338-<versão>-<target>.tar.gz` (`.zip` no Windows). |
| `package-dmg.sh TARGET` | `.dmg` macOS por arquitetura (via `hdiutil`). |
| `package-pkg.sh` | `.pkg` macOS. |
| `package-installer.sh` | Instalador Windows NSIS (`makensis`, `scripts/installer/openrb.nsi`). |
| `package-appimage.sh` / `appimage-pack.sh` | AppImage (appimagetool, base `scripts/docker/linux-build.Dockerfile`). |
| `package-standalone.sh TARGET` | Arquivo standalone; usado pelo CI do fork. |
| `qc.sh [--ui]` | Gates (ver skill `qc-reborn-338`); escreve `docs/status.json`. |
| `validate-plugin.sh [bundles]` | Valida o bundle VST3 com pluginval 1.0.4 pinado (SHA-256, strictness 5). |
| `wasm-check.sh` | Check wasm-vs-native (task-169, baixa wasmtime v51.0.0). |
| `web-demo.sh` | Build da demo web (`orb-worklet` + `orb-web-demo`). |
| `version.sh` | Versão = horário do build (UTC). |
| `changelog.sh` | Changelog a partir dos commits por área. |
| `release-assets.sh DIR TAG` | Assets do release (tag `vYYYY.MMDD.HHMM`). |
| `macos-app.sh` / `macos-dev-app.sh` | Empacota `target/OpenRB-338.app`. |

## Plugin VST3 — bundle e validação

- Bundle: `cargo xtask bundle orb-plugin --release` → `target/bundled/OpenRB-338.vst3` (nomes em `bundler.toml`).
- Stack: nice-plug 0.4.2, `vst3` 0.3.0, editor nice-plug-egui 0.6.0. CLAP foi descartado em 22/11/2026 — só VST3.
- Validação: `scripts/validate-plugin.sh` (default `target/bundled`); sob Linux roda sob `xvfb-run`; no Windows, rodar pluginval à mão. Não usa o validador VST3 da Steinberg.
- Doc: `docs/plugin.md` (decisões, parâmetros, editor, FX, drag-out) e `docs/plugin_usage.md` (uso na DAW).

## GitHub Actions (`.github/workflows/`)

| Workflow | Dispara | Faz |
|---|---|---|
| `ci.yml` | push em `main` e PRs (ignora só `backlog/`/`docs/`) | nightly rustfmt, clippy e testes em Linux/Windows/macOS. |
| `pages.yml` | release publicado ou manual (`workflow_dispatch`) | Builda `site/` com `tools/build_site.py` + web app, deploy no GitHub Pages. |
| `release.yml` | tag `v*`, manual ou PR com label `build-release` | Pacotes dos 6 targets em runners nativos + draft release, instaladores, `.dmg`, AppImages. |
| `standalone.yml` | todo push em `main` (+ manual) | 3 binários standalone (orb, orb-play, OpenRB-338) p/ Windows e macOS → rolling release `standalone-latest`. |

## Modelo de release (herdado do upstream)

- Tag `v<YYYY.MMDD.HHMM>`; 6 targets (linux x64/arm64 `.tar.gz`+AppImage, windows x64/arm64 `.zip`, macOS x64/arm64 `.tar.gz`+`.dmg`); pacotes com `orb`, `orb-play`, `OpenRB-338`, plugin em `plugins/`.
- **Release sempre DRAFT** (`gh release create --draft --verify-tag`); re-rodar substitui o draft da tag; release já publicada nunca é tocada; **publicação manual**. Nada assinado (macOS só ad hoc).
- **Pages NÃO deploya no push** — manual: `gh workflow run pages.yml --repo esaaraujo-lab/Reborn-338`. Site: `https://esaaraujo-lab.github.io/Reborn-338/` (app em `/web/`). Cache do Pages ~10 min.
- **A release do plugin completo espera a suíte VST3** — não disparar `release.yml` antes dela (ver `memory/vst-plugin-suite-plano.md`).

## Android (APK)

- Build manual: `android/build-apk.sh` (Gradle daemon quebrado nesta VM; SDK `~/Android/Sdk`, build-tools 34.0.0, JDK 17 `~/Android/jdk-17`).
- Saída: `android/app/build/outputs/apk/debug/app-debug.apk`. O APK é um WebView que carrega o web app ao vivo (`?skin=modern`).
- Publicação (quando houver): release no GitHub com os 2 APKs (online + offline), sem Play Store.

## Ordem de deploy (regra do projeto)

- Um item por vez no main → deploy por item → verificação ao vivo no site antes do próximo (ver `memory/plano-sequencial.md`).
- Agentes nunca disparam deploy do Pages; só o agente principal (ou ordem direta do dono).

## Relacionadas

- `reborn-github-actions` — workflows.
- `qc-reborn-338` — gates antes do deploy.
- `reborn-mobile-android` — APK.
