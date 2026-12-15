# Reborn 338 — Android (APK híbrido, v1.0.2)

Versão MISTA, por decisão do dono (04/12/2026): o app web publicado dentro
de uma casca nativa Android (WebView), distribuído como APK para instalar
direto no celular. Nem PWA pura, nem nativo completo agora — híbrido. O app
nativo completo (eframe/NDK) fica para depois (Fase 9 do ROADMAP).

Duas variantes, uma só fonte (`MainActivity.java` decide pelo pacote):
- **Online** (`lab.esaaraujo.reborn338`, "Reborn 338"): carrega o app
  publicado ao vivo, sempre atualizado; precisa de internet.
- **Offline** (`lab.esaaraujo.reborn338.offline`, "Reborn 338 Offline"):
  o build web vai embutido em `assets/web` e abre sem internet — mas o
  app fica congelado no build: um deploy da web não o atualiza, só um
  APK novo. As duas podem ficar instaladas lado a lado.

## O que é

- `app/` — um app Android mínimo (Java, sem Kotlin): uma `Activity` com
  `WebView` em tela cheia que carrega o app publicado. Sem motor de áudio
  nativo: o som sai do próprio app web (AudioWorklet) pela WebView.
- A URL força `?skin=modern`: o padrão do código é Modern, mas um tema
  gravado ou uma URL `?skin=classic` pode deixar a skin clássica ativa; o
  APK sempre abre a moderna.
- O modo foco (dois toques num módulo) é o do próprio app web — a WebView
  repassa os toques sem tocar neles.
- Ícone do app: a fênix (`site/img/icon-fenix.webp`), gerada para as
  densidades `mipmap-*` + ícone adaptativo.

## Build (reproduzível)

Sem Gradle: nesta VM o Gradle não funciona — o daemon dele fala com o
cliente por TCP em 127.0.0.1 e o sandbox intercepta o TCP de processos
JVM ("muse: Other TCP ...", tag 109 no protocolo do daemon); a saída é
sempre "Could not receive a message from the daemon", mesmo com
`--no-daemon`. O build é manual, só com ferramentas de arquivo (aapt2,
javac, d8, zipalign, apksigner) — ver `build-apk.sh`.

```sh
export JAVA_HOME=$HOME/Android/jdk-17 ANDROID_HOME=$HOME/Android/Sdk
cd android
sh build-apk.sh
# APK online: app/build/outputs/apk/debug/app-debug.apk
# APK offline (exige o build web pronto, com --index para a coleção listar):
cd ..
scripts/build-web.sh --index <index.json>
cd android
sh build-apk.sh offline
# APK offline: app/build/outputs/apk/debug/app-debug-offline.apk
```

Pré-requisitos (o que funcionou de fato nesta VM — o `apt-get update`
travou 6+ min sem sair do lugar e o `sdkmanager` falha no proxy de
egresso, `HttpURLConnection.doTunneling`):

```sh
# JDK 17 Temurin (o apt não instalou; download direto funciona)
curl -sL -o jdk17.tar.gz \
  "https://api.adoptium.net/v3/binary/latest/17/ga/linux/x64/jdk/hotspot/normal/eclipse"
mkdir -p $HOME/Android/jdk-17
tar -xzf jdk17.tar.gz -C $HOME/Android/jdk-17 --strip-components=1
# Pacotes do SDK com curl (o sdkmanager não passa pelo proxy) + unzip à
# mão em $ANDROID_HOME (os zips trazem um diretório extra no topo —
# mover o conteúdo um nível acima):
#   platforms;android-34 -> platform-34-ext12_r01.zip
#   build-tools;34.0.0   -> build-tools_r34-linux.zip
#   platform-tools       -> platform-tools_r37.0.3-linux.zip
# Proxy sem autenticação para downloads (se algum dia o Gradle voltar):
#   ~/.gradle/gradle.properties com systemProp.http(s).proxyHost=Port
```

Versões: build-tools 34.0.0, compileSdk/targetSdk 34, minSdk 24
(Android 7.0+), JDK 17 Temurin. Sem AGP/Gradle neste build.

## Instalar no celular (sideload)

1. Copie os dois `.apk` para o celular (USB, Drive, WhatsApp — qualquer meio).
2. No celular, toque em cada arquivo `.apk` e permita "Instalar apps
   desconhecidos" quando o Android pedir.
3. Abra o app **Reborn 338** (online) ou **Reborn 338 Offline**: o online
   abre o app web em tela cheia, na skin moderna, com som, e precisa de
   internet; o offline abre o app embutido, também com som, sem internet.
   Os dois podem ficar instalados juntos.
4. Para atualizar o online: nada — ele carrega o site ao vivo. Para
   atualizar o offline: instale o APK offline novo por cima (mesmo pacote
   `lab.esaaraujo.reborn338.offline`, a versão sobe).

## Limitações conhecidas (v1.0.2)

- **Online precisa de internet.** O bundle wasm NÃO vai embutido no APK
  online; sem rede o app mostra a página de erro da WebView.
- **Offline é congelado no build.** O app embutido não muda com deploy da
  web: cada redesenho ou correção precisa de um APK offline novo. O
  `index.json` embutido é um retrato da coleção na data do build.
- **Rádio e músicas precisam de internet nas duas variantes.** A coleção
  lista offline (o índice vai embutido no offline e vem do site no
  online), mas cada música é baixada do servidor quando aberta; sem rede
  o download falha com a mensagem "the browser is offline". Músicas já
  baixadas ficam no cache do app e tocam offline.
- **Redesenho da Fase 1 entra junto na web e no APK online.** A WebView
  do online carrega sempre o app publicado ao vivo, sem cópia congelada
  embutida — quando o redesenho pousar no site, o APK online acompanha
  automaticamente com o mesmo deploy. Por decisão do dono (04/12/2026).
  O offline NÃO acompanha: precisa de rebuild.
- APK debug, sem assinatura de release e sem Play Store.
- Sem emulador/dispositivo nesta VM na v1: os APKs são verificados por
  `aapt dump badging` + inspeção do manifest + `apksigner verify`; a
  instalação e o primeiro uso no celular do dono validam cada versão
  (v1.0.2 online validada em 04/12/2026; offline pendente de teste no
  celular).

## Follow-ups (não nesta v1.0.2)

- APK release assinado + publicação na Play Store.
- App nativo completo (eframe/NDK) — Fase 9.

## v1.1.0 (14/12/2026) — mobile fullscreen

- Landscape travado (`sensorLandscape`) + cutout (`shortEdges`) + barras
  imersivas que voltam a esconder ao recuperar o foco: tela cheia de
  verdade, skin adaptada ao celular (foco por dois toques do app web).
- Seletor de arquivos nativo (`onShowFileChooser`): abrir `.rbs`/sample
  pelo seletor do Android, inclusive múltiplos.
- Downloads pelo `DownloadManager` (exportar `.rbs`/`.mid` cai em
  Downloads com notificação).
- Foco de áudio nativo (`AudioFocusRequest`, mídia/música).
- MIDI nativo USB/Bluetooth (`MidiManager`): bytes do primeiro aparelho
  com porta de saída entram na página como evento `reborn-midi`. O app
  web ainda não tem Web MIDI — a ponte está pronta, o consumo é follow-up
  declarado, nada é fingido no caminho de áudio.
- Build via GitHub Actions (`.github/workflows/apk.yml`): artefatos
  online + offline a cada push em `android/`/web ou dispatch manual.
  Sem release. O offline do CI vai sem `index.json` de coleção embutido
  (app abre e toca; coleção/kits pedem rede).

## v2.0.0 (14/12/2026) — APK NATIVO (correção do dono)

Nada de WebView: `crates/orb-android` é o motor Rust nativo —
eframe/winit em `NativeActivity`, áudio cpal/AAudio, MIDI midir/AMidi,
mesmo painel/player do standalone, fullscreen com cutout nas duas
orientações: o rack abre cobrindo a tela toda sem deformar (mesma
escala nos dois eixos, excedente cortado e alcançado arrastando a
placa/dois dedos, pinça até o rack inteiro, dois toques no fundo
alternam tela cheia/rack inteiro, girar reenquadra) — desenho do
ReBirth de iPhone (interface escalável, dois toques no aparelho,
pinça, arrastar com dois dedos). Foco por dois toques em horizontal
cobre a tela sem menu; voltar ou dois toques saem.
Build: `sh android/build-native-apk.sh` (NDK + target
`aarch64-linux-android`) ou GitHub Actions workflow `apk` (artefato
`reborn-338-apk-nativo`). Pacote `lab.esaaraujo.reborn338`, versionCode
5 — instala por cima do híbrido e o substitui. minSdk 29 (Android 10+, libamidi), arm64.
O híbrido WebView acima fica como referência histórica.

Créditos do desenho mobile: entrada NativeActivity, pastas externas
Songs/Mods, pinch/double-tap e menus maiores adaptados de
KazMace/afterbirth-km41 (GPL-3.0, Kaz Mace); visual "Very modern"
(moldura slate, painéis creme, laranja/teal/azul, madeira) da
discussion #26 do OpenRB-338 (AndresOliver) e da interface vetorial
do ORB-338X de lovkov-ops com UI de Minikod (GPL-3.0) — recriado na nossa skin Modern,
sem copiar arte/logo de nenhum dos dois.

Diferença declarada de pattern: o "Very modern"/ORB-338X usa coluna
PATTERN à esquerda (1-8 + bancos A-D + shuffle/steps) e EDIT STEP à
direita do piano, sem 707 e sem coluna MIX/FX nossa. O tema mobile
respeita/adapta esse layout visual (moldura, cores, enquadramento
landscape) SEM trocar nosso pattern/steps: mantemos nossas linhas
303/303/808/909/707, steps clicáveis, kit bar e MIX/FX à direita —
pattern da música nunca deforma por tema.

Correção 23:20: nosso 303 foi copiado do ORB (OpenRB-338); o 303 do
"Very modern" é levemente diferente (piano/EDIT STEP e coluna PATTERN
em outra disposição). Tema mobile usa NOSSO 303 ORB como base — só
moldura/cores/enquadramento vêm da referência, diferença declarada.
