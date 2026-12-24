---
name: reborn-github-actions
description: "Workflows do repo esaaraujo-lab/Reborn-338 (fork de pingw33n/openrb-338), em .github/workflows/. Tudo abaixo foi conferido nos arquivos em 06/12/2026."
---

# GitHub Actions — Reborn 338

Workflows do repo `esaaraujo-lab/Reborn-338` (fork de `pingw33n/openrb-338`), em `.github/workflows/`. Tudo abaixo foi conferido nos arquivos em 06/12/2026.

## Os 4 workflows

| Workflow | Dispara quando | Faz |
|---|---|---|
| `ci.yml` | push em `main` e PRs | fmt (nightly), clippy + testes em Linux/Windows/macOS, orb-cli sem áudio, validadores do plugin, wasm |
| `pages.yml` | release **publicada** ou manual | Builda o site + web app e deploya no GitHub Pages |
| `release.yml` | tag `v*`, manual ou PR com label `build-release` | Pacotes dos 6 targets + draft release |
| `standalone.yml` | todo push em `main` (+ manual) | Standalone Windows/macOS → rolling release `standalone-latest` |

### `ci.yml` — triggers e jobs

- `push: branches: [main]` + `pull_request`, ambos com `paths-ignore`: `backlog/**`, `docs/**`, `.claude/**`, `**.md`, `LICENSE`, `assets/readme/**`. Um commit que só muda esses arquivos não roda nada.
- `permissions: contents: read`. `concurrency: ci-<ref>`, cancela o run anterior do mesmo ref.
- Jobs: `fmt` (rustfmt com nightly pinado `nightly-2026-10-18`, `--check`); `test` (clippy `--workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked --no-fail-fast` em `ubuntu-latest`, `windows-latest`, `macos-latest`; Linux instala `libasound2-dev`, Windows x64 instala LLVM via `scripts/install-llvm-windows.sh`, Linux libera disco apagando dotnet/GHC/Android/CodeQL); `cli` (orb-cli sem bibliotecas de áudio, sem `libasound2-dev`); `plugin` (`cargo xtask bundle orb-plugin --release` + `scripts/validate-plugin.sh`, só Linux e macOS — Windows não tem script validador); `wasm` (build wasm32 + `scripts/wasm-check.sh`); `experimental` (todas as build flags ligadas, só Ubuntu).
- Testes que precisam de `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR` ou `ORB_THIRDPARTY_SONGS_DIR` pulam sozinhos quando as variáveis não existem — o CI não tem segredo nem arquivo da Propellerhead.

### `pages.yml` — triggers e deploy

- `on: release: types: [published]` + `workflow_dispatch` (input opcional `tag`: qual release usar para os downloads; vazio = a release publicada mais recente).
- **Não dispara em push.** Uma tag só cria um draft (assets ainda não públicos); o deploy só acontece quando a release é **publicada**.
- Job `build` (ubuntu-latest, timeout 45 min): escolhe a tag, builda o web app (com a versão da tag só quando o HEAD é o commit da tag; senão, versão = hora do build, UTC — task-333), indexa as coleções `rb-songs`/`rb-mods` (com cache; entrada sem uso por 7 dias é descartada pelo GitHub), builda o site com `python3 tools/build_site.py --tag <TAG> --out _site --release-sizes --check-urls --web dist/web`, confere o tamanho (< 400 MiB; o Pages publica no máximo 1 GB) e sobe o artefato.
- Job `deploy`: `environment: name: github-pages`, `permissions: pages: write, id-token: write`, `actions/deploy-pages`.
- Pré-requisitos únicos (cabeçalho do arquivo): Settings > Pages > Source: **GitHub Actions** (sem isso o deploy falha com "Pages site not found / not enabled") e o environment `github-pages` precisa permitir a regra de tag `v*` (Settings > Environments).
- **Branch policy do environment `github-pages` (verificado via API em 06/12/2026): só `main` deploya** — `deployment_branch_policies` tem uma única regra, branch `main`.
- Site: `https://esaaraujo-lab.github.io/Reborn-338/` (app em `/web/`).

### `release.yml` — triggers e jobs

- `on: push: tags: ["v*"]` + `workflow_dispatch` (input `pr`: número de um PR para buildar o head dele) + `pull_request: types: [labeled]`.
- Um PR só é buildado quando recebe o label `build-release` (ou via `workflow_dispatch` com `pr`); é buildado do head, nunca lançado.
- `permissions: contents: read` no workflow; só o job `release` tem `contents: write`.
- Jobs: `prepare` (uma hora de build + flag main/não-main para todos os pacotes, via `scripts/release-env.sh`; **uma tag que não seja `v<YYYY.MMDD.HHMM>` ou com data inexistente falha aqui e nada é buildado**); `package` (6 targets em runners nativos — Linux x64/arm64 `ubuntu-22.04`, Windows x64 `windows-latest` / arm64 `windows-11-arm`, macOS x64 `macos-15-intel` / arm64 `macos-15`; `scripts/package.sh`); `dmg` (`.dmg` por arquitetura, assinatura ad hoc, sem Developer ID e sem notarização); `installer` (NSIS, `makensis` no Linux, instaladores **não assinados**); `appimage` (Linux, com smoke test em container `ubuntu:22.04`); `release` (o draft).
- Artefatos intermediários `bin-<target>` (retenção 1 dia) alimentam dmg/installer/appimage.

### `standalone.yml` — triggers e jobs

- `on: push: branches: [main]` + `workflow_dispatch`. `permissions: contents: write`.
- Job `build`: 3 targets — `x86_64-pc-windows-msvc` (windows-latest), `aarch64-apple-darwin` e `x86_64-apple-darwin` (macos-latest). Builda os 3 binários standalone (`orb`, `orb-play`, `OpenRB-338`, sem plugin VST3) em perfil estável e depois o app com todas as flags ligadas (`-p orb-ui --features rack-modular,skin-nova,fx-dedicado,vst-host`) como pacote `-experimental`. Um `SOURCE_DATE_EPOCH` só para os dois perfis compartilharem a versão.
- Windows x64 builda cpal com ASIO (`asio-sys` via bindgen → instala LLVM; SDK vendado em `third_party/asiosdk`); macOS e Windows arm64 não precisam disso.
- Job `release` (sempre roda, `if: always()`): publica na rolling release **`standalone-latest`** — criada com `--latest=false` (nunca ocupa o slot "latest", para uma futura release `v*` poder ocupá-lo), assets substituídos com `--clobber`, poda para um asset por (target, perfil); um target que falhou mantém o asset anterior.
- O release completo (6 targets, plugin, `.dmg`, NSIS) continua sendo o `release.yml` na tag `v*`.

## Formato de versão

- **Versão = hora UTC do build, formato `YYYY.MMDD.HHMM`** (`scripts/version.sh`, `SOURCE_DATE_EPOCH`). Ex.: `2026.1028.1930`. A tag é `v` + versão (`v2026.1028.1930`). O `version` do `Cargo.toml` não aparece em lugar nenhum.
- `scripts/release-env.sh [TAG]`: com TAG, o epoch é a hora da tag (segundos 0); sem TAG, o epoch do ambiente ou agora. Também imprime `ORB_BUILD_BRANCH=main` quando o HEAD está em `origin/main`, senão `other`.

## Como deployar cada coisa

- **Pages (manual):** `gh workflow run pages.yml --repo esaaraujo-lab/Reborn-338` (opcional `-f tag=<tag>`). Também roda sozinho quando uma release é publicada. Cache do Pages ~10 min.
- **Standalone:** automático — todo push em `main` republica o `standalone-latest`. Nada a fazer à mão.
- **Release completa:** criar a tag e empurrar: `git tag vYYYY.MMDD.HHMM && git push origin vYYYY.MMDD.HHMM` (a data/hora da tag é a versão; tem que ser uma data válida). O workflow cria a release **sempre como DRAFT** (`gh release create "$TAG" --draft --verify-tag`); re-rodar substitui o draft da tag; uma release já publicada **nunca é tocada** (o job falha em vez de mexer nela). **Publicação só à mão, na interface do GitHub. Nunca publicar por script.**
- **Não disparar `release.yml` antes da suíte VST3 estar pronta** (ver `memory/vst-plugin-suite-plano.md`, citado em `reborn-deploy`).

## OOM do Windows no rustc

- O runner Windows dá OOM no rustc compilando o `orb-engine` em opt-level 3: `rustc-LLVM ERROR: out of memory`, run `47661856098` (commit `a8bcec6`).
- Tentativa 1 — serializar o build Windows (`CARGO_BUILD_JOBS=1` nos dois passos de build): **continuou dando OOM**, run `47663801923`. O log prova que o OOM é **dentro do processo único do rustc** (linhas `Compiling` seriais, codegen do `orb-engine` sozinho por ~3,5 min antes de morrer) — não é pressão de builds em paralelo.
- Tentativa 2 — somar `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256` (módulos LLVM menores; o default de release é 16): fix no commit `2039baa`.
- **Estado em 06/12/2026: os dois commits estão na branch `standalone-windows-oom-fix`, NÃO mergeados no `main`** (HEAD `4fc1405`; `git merge-base --is-ancestor 2039baa HEAD` = não). O `standalone.yml` atual do `main` não tem nenhuma mitigação de OOM. O macOS nunca foi mexido (paralelo, 16 unidades).
- Regra da VM que vale junto: nunca dois builds cargo em paralelo (a VM mata por SIGTERM/OOM sob carga) — ver `reborn-deploy`.

## Ver / acompanhar

- `gh run list --repo esaaraujo-lab/Reborn-338 --workflow <arquivo>` e `gh run view <id> --log --repo esaaraujo-lab/Reborn-338`.
- Arquivos-fonte: `.github/workflows/*.yml`, `scripts/release-env.sh`, `scripts/version.sh`, `scripts/package-standalone.sh`.

## Relacionadas

- `reborn-deploy` — deploy.
- `qc-reborn-338` — CI/gates.
- `reborn-mobile-android` — build APK.
