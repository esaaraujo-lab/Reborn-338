---
name: reborn-mobile-android
description: "O APK do Reborn 338: o nosso (android/ do repo) e o repo Android indicado pelo dono. Tudo abaixo foi conferido nas fontes em 06/12/2026."
---

# Mobile Android (APK) — Reborn 338

O APK do Reborn 338: o nosso (`android/` do repo) e o repo Android indicado pelo dono. Tudo abaixo foi conferido nas fontes em 06/12/2026.

## O nosso APK — `android/` do repo `esaaraujo-lab/Reborn-338`

### O que é (v1, híbrido)

- Decisão do dono (04/12/2026): versão **mista** — o app web publicado dentro de uma casca nativa Android (WebView), distribuído como APK para instalar direto no celular. Nem PWA pura, nem nativo completo. O app nativo completo (eframe/NDK) fica para depois (Fase 9 do ROADMAP).
- `app/src/main/java/lab/esaaraujo/reborn338/MainActivity.java`: uma `Activity` com `WebView` em tela cheia que carrega o app publicado ao vivo. Sem motor de áudio nativo: o som sai do próprio app web (AudioWorklet) pela WebView.
- URL carregada: `https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern` — a URL força `?skin=modern` (o padrão do código é Modern, mas um tema gravado ou `?skin=classic` poderia deixar a clássica ativa; o APK sempre abre a moderna).
- JavaScript e DOM storage ligados; `setMediaPlaybackRequiresUserGesture(false)` (o áudio começa no toque, sem trava de gesto); `FLAG_KEEP_SCREEN_ON`; sem acesso a arquivos (`setAllowFileAccess(false)`).
- Se o WebView do sistema não abre ou a página falha, mostra uma tela de fallback com a causa e dois botões: "Abrir no navegador" e "Tentar de novo" (o crash da v1.0.1 — `hideSystemBars` antes do `setContentView` — está corrigido).
- Pacote `lab.esaaraujo.reborn338`; permissão só `INTERNET`; ícone da fênix (`site/img/icon-fenix.webp`, densidades `mipmap-*` + adaptativo); `minSdk 24` (Android 7.0+), `compileSdk`/`targetSdk 34`.

### Build — sem Gradle

- **O Gradle não funciona nesta VM**: o daemon fala com o cliente por TCP em `127.0.0.1` e o sandbox intercepta o TCP de processos JVM ("Could not receive a message from the daemon", mesmo com `--no-daemon`). O build é manual, só com ferramentas de arquivo (`aapt2`, `javac`, `d8`, `zipalign`, `apksigner`) — ver `android/build-apk.sh`.
- Pré-requisitos: JDK 17 Temurin em `$HOME/Android/jdk-17`, Android SDK em `$HOME/Android/Sdk` (`platforms;android-34`, `build-tools;34.0.0`). O `sdkmanager` falha no proxy de egresso e o `apt-get update` travou 6+ min — os pacotes foram baixados com `curl` + `unzip` à mão (ver `android/README.md`).
- Comando:

```sh
export JAVA_HOME=$HOME/Android/jdk-17 ANDROID_HOME=$HOME/Android/Sdk
cd android
sh build-apk.sh
```

- Saída: `android/app/build/outputs/apk/debug/app-debug.apk` — **versão 1.0.2, version-code 3** (passados ao `aapt2 link`: `--version-code 3 --version-name 1.0.2`). Atenção: `android/app/build.gradle.kts` ainda diz `versionCode 1` / `versionName "1.0"` — esse arquivo Gradle **não é usado** pelo build manual; a versão real é a do `build-apk.sh`.
- O script gera um `debug.keystore` se não existir e assina o APK como debug; `apksigner verify` no fim. APK debug, sem assinatura de release, sem Play Store.
- O manifest do repo não tem `package` (o AGP tira do namespace); o script gera uma cópia com o package injetado, sem tocar o original.

### Instalar (sideload)

1. Copiar o `.apk` para o celular (USB, Drive, WhatsApp — qualquer meio).
2. Tocar no arquivo e permitir "Instalar apps desconhecidos" quando o Android pedir.
3. Abrir o app **Reborn 338**. Para atualizar: instalar o APK novo por cima (mesmo pacote, versão sobe).

### Limitações conhecidas (v1)

- **Precisa de internet.** O bundle wasm NÃO vai embutido no APK; sem rede o app mostra a página de erro da WebView. O modo offline com o bundle embutido é follow-up registrado, **pendente** (ver `memory/state.md`).
- A WebView carrega sempre o app publicado ao vivo, sem cópia congelada — quando um redesenho pousar no site, o APK acompanha automaticamente no mesmo deploy (decisão do dono, 04/12/2026).
- **A instalação e o primeiro uso no celular do dono ainda NÃO foram validados** (registrado no `android/README.md`): o APK é verificado por `aapt dump badging` + inspeção do manifest. Validar após o primeiro build.
- Sem emulador/dispositivo nesta VM na v1.

## O repo Android indicado pelo dono — `Kyoaikun/openrb-338-android`

Verificado com `gh repo view` / `gh api` em 06/12/2026. **Existe e tem código — mas nunca gerou um APK verificado.**

- Criado em 07/11/2026, branch única `main`, **1 commit só**: `6a8e562` "Build OpenRB-338 Android APK in GitHub Actions" (07/11/2026 01:34). Último push na mesma data. **0 releases.** Descrição vazia.
- Conteúdo: `README.md`, `.github/workflows/android.yml`, `android/` (app Gradle, pacote `org.openrb.mobile`), `crates/orb-android` (crate Rust).
- README (texto integral): "Experimental Android port build workspace. The upstream project is https://github.com/pingw33n/openrb-338. **The APK is not yet compiled or verified.**"
- Abordagem **diferente da nossa**: motor nativo via JNI, não WebView. O `MainActivity` carrega `liborb_android` (`System.loadLibrary("orb_android")`), com métodos nativos (`nativeInit`, `nativeCommand`, `nativeParam`, `nativeLoad`, `nativeRender`) e UI própria (botões Play/Stop, abrir `.rbs`, sliders de tempo, shuffle, cutoff, ressonância e FX).
- Workflow `android.yml` (push em `main` + manual): faz checkout do port e do upstream `pingw33n/openrb-338`, copia `android/` e `crates/orb-android` para dentro do upstream, builda `liborb_android.so` para `aarch64-linux-android` (NDK `27.2.12479018`, SDK `android-35`, build-tools `35.0.0`, Gradle `8.10.2`, JDK 17 Temurin), roda `gradle assembleDebug` e publica o artefato `OpenRB-338-Android-arm64.apk`.
- **Estado real: as 2 runs do workflow (07/11/2026) terminaram em `failure`; não há nenhuma run com sucesso nem artefato.** Ou seja: referência de abordagem (motor nativo via JNI), não um APK funcionando. Não tratar como fonte de APK pronto.
- O arquivo `~/workspace/research_notes/repos-o dono-chat-20261206/repos.md` **não existia** quando esta skill foi escrita (06/12/2026) — nenhum outro repo Android indicado lá para conferir.

## Quando usar cada um

- O APK a distribuir hoje é o nosso (`android/build-apk.sh`, WebView, v1.0.2).
- O repo do Kyoaikun serve como referência para a Fase 9 (app nativo com o motor Rust via JNI) — e como prova de que essa rota ainda não foi validada por ninguém.

## Relacionadas

- `reborn-mobile-ios` — gap iOS.
- `reborn-deploy` — deploy/build.
- `reborn-github-actions` — workflows.

## APK NATIVO atual (14–15/12/2026) — substitui a v1 WebView acima

- NativeActivity + eframe/winit + wgpu, `crates/orb-android`, áudio cpal/AAudio, MIDI midir/AMidi, Android 10+ (minSdk 29), arm64, pacote `lab.esaaraujo.reborn338`, zero HTML/JS/WebView. Branch `apk-mobile-fullscreen`; **merge na main segurado até o dono testar no celular** ("Segura merge, vou testar no celular primeiro", 15/12 00:00). Build: workflow `apk.yml` (push main/`apk-mobile-fullscreen`) ou `sh android/build-native-apk.sh` (NDK local); artefato `reborn-338-apk-nativo`, nunca release sem ordem. versionCode sobe a cada entrega (6 / 2.0.1 em 15/12).
- Referências GPL-3.0 com crédito: KazMace/afterbirth-km41 (NativeActivity, pinch/drag/double-tap), lovkov-ops/ORB-338X + Minikod (skin 303). Kyoaikun sem licença = só referência.
- Enquadramento cover: mesma escala nos dois eixos, rack preenche a tela, excedente por arrastar/pinça; double-tap fundo alterna tela cheia/rack inteiro; double-tap módulo = foco sem menu; voltar sai do foco. Zoom de menus 1.3.
- Arquivos: Places Songs/Mods/Downloads/Documents + botão "Permitir acesso às pastas" (MANAGE_EXTERNAL_STORAGE via JNI); `Android/data` alheio inacessível por desenho; erro em português, nunca cru. Em pé: Places viram botões acima da lista em largura total.
- Biblioteca: File > Baixar músicas por estilo (SHA-256, cache, offline), Open from Collection (índice em cache, baixa só a faixa+mod; em pé busca largura total, estilo abaixo, teclado com `adjustResize` recentra), Radio com índice em cache e pick/download fora da UI.
- Kits 808/909: catálogo completo (763) vem do índice da coleção **sempre** no startup (marker de mods padrão não pode pular o índice); escolher resolve/carrega/masteriza por voz fora da UI, status "Carregando kit…" → masterizado/cru/baixando; scan de mods também fora da UI; catálogos cacheados por geração (nunca rebuild por frame).
- LOAD sample 707: seletor interno já em Downloads, só áudio, leitura+decode em worker (teto 64 MiB), lane recebe o sample; cancelar limpa a lane.
- Diálogo salvar/descartar segue o idioma do aparelho (`Locale.getDefault()` via JNI → `ORB_UI_LANGUAGE`; desktop LC_ALL/LANG; web navigator.language): PT = Salvar/Descartar/Cancelar, EN e outros = Save/Discard/Cancel (`crates/orb-ui/src/locale.rs`).
- Regra ANR: thread UI nunca faz rede/scan/parse/compose/mastering/filtro de coleção; worker + token anti-velho + repaint enquanto ocupado + status com progresso/limite.
