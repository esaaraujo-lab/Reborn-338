---
name: reborn-plugins-opensource
description: "Pesquisa criada por ordem do dono (11/12/2026 15:29 -03): *\"Como são desenvolvimento dos plugins opensource hoje em dia?\"* — no contexto de melhorar o nosso plugin para tocar ao vivo com teclado MIDI e knobs, como qualquer instrumento virtual."
---

# Plugins open-source hoje — estado da arte e leitura para o Reborn 338

Pesquisa criada por ordem do dono (11/12/2026 15:29 -03): *"Como são
desenvolvimento dos plugins opensource hoje em dia?"* — no contexto de
melhorar o nosso plugin para tocar ao vivo com teclado MIDI e knobs, como
qualquer instrumento virtual.

**Stack nosso na data:** Rust + nice-plug 0.4.2 (fork comunitário do
nih-plug), **VST3 apenas** (CLAP removido por decisão anterior), editor
egui, suíte rack + singles, saída MIDI ao vivo num único bus "Note
Output", releases GitHub (dmg Mac ad-hoc sem notarização, NSIS Windows
sem assinatura, Linux tar/AppImage) e Pages.

**Como usar esta skill:** antes de decidir formato novo, troca de
framework/UI, MIDI Learn, validador de CI ou assinatura de release, ler a
seção correspondente e conferir a fonte. Esta skill é **mapa e síntese**,
não implementação: o que o nosso plugin faz hoje está em
`reborn-vst3-suite` e `reborn-midi`; gates e processo em
`qc-reborn-338`, `reborn-deploy`, `reborn-github-actions` e
`skill-master-desenvolvimento`; lições pagas em `reborn-erros-acertos`
(§4, E-VST-*); comportamento das máquinas Roland em `plugin-tb-303`,
`plugin-tr-808`, `plugin-tr-909`, `plugin-tr-707` e `manuais-roland`.

**Ressalva de fonte:** a comparação mais completa de frameworks/formatos
encontrada é de um fabricante de framework concorrente (Sonore/Sonorie,
lançado em out/2026) — útil como mapa, **interessada** nas conclusões.
As afirmações centrais foram cruzadas com páginas oficiais/GitHub quando
possível. Abaixo, **[Fato]** = sustentado pela fonte citada;
**[Inferência]** = leitura nossa para o Reborn. Preços, versões e suporte
de DAW mudam: reconferir na fonte antes de gastar dinheiro ou prometer
compatibilidade.

---

## 1. Frameworks dominantes e trade-offs

| Framework | Linguagem | Licença | Formatos | UI embutida | Estado |
|---|---|---|---|---|---|
| **JUCE** | C++17 | AGPLv3 ou comercial (Starter grátis até US$ 20 mil/ano de receita; Indie/Pro pagos acima) | VST3, AUv2, AUv3, AAX, LV2, standalone; CLAP só via extensão de terceiros (`clap-juce-extensions`) | Components próprios + WebView desde o JUCE 8 | Incumbente, maior ecossistema |
| **iPlug2** | C++17 | zlib-like, permissiva, uso fechado livre | CLAP nativo, VST3, AUv2, AUv3, AAX, WAM, standalone (VST2 só p/ licença antiga) | IGraphics (NanoVG/Skia), WebView opcional, exemplos HTML/CSS e SwiftUI | Ativo, sem releases versionadas (segue-se o repo); Linux emergente/não consolidado |
| **DPF (DISTRHO)** | C++11 | ISC | LADSPA, DSSI, LV2, VST2, VST3, CLAP + standalone JACK; sem AAX; AU em progresso desde 2024 | DGL (OpenGL/Cairo/Vulkan), WebView, Dear ImGui via DPF-Widgets | Ativo, sem tags de release; nasceu do áudio Linux |
| **nih-plug → nice-plug** | Rust | ISC; nice-plug trocou os bindings VST3 GPLv3 do nih-plug por MIT/Apache-2.0 | VST3 + CLAP + standalone; **sem AU, AAX ou LV2** | Adaptadores egui e iced; vizia-plug e nice-plug-slint de terceiros | nih-plug em maintenance mode desde mai/2026, apontando para o fork nice-plug (0.4.2, ainda rotulado **experimental**) |
| **CLAP direto + clap-wrapper** | C (headers MIT) + C++ no wrapper | MIT | Escreve-se CLAP; o wrapper projeta p/ VST3, AUv2, AUv3, AAX, standalone e WebAssembly | Nenhuma — UI por conta do autor | Ativo; releases recentes adicionaram AAX e AUv3 |
| **VST3 SDK direto** | C++ | **MIT desde o VST 3.8 (out/2025)**, sem acordo p/ assinar | Só VST3 (AU exige SDK Apple à parte) | VSTGUI (BSD) opcional | Oficial Steinberg |
| **CPLUG** | C99 | Domínio público/MIT (exceto headers de formato) | VST3, AUv2, CLAP, standalone | Nenhuma ("bring your own") | Pequeno, binários mínimos; nicho |

Fontes: comparativo (interessado) https://sonore.dev/blog/audio-plugin-frameworks-compared/ ·
iPlug2 https://iPlug2.github.io/ · DPF https://raw.githubusercontent.com/DISTRHO/DPF/main/README.md ·
nice-plug https://fastly-app.crates.io/crates/nice-plug e https://codeberg.org/Sekwah/nice-plug ·
clap-wrapper https://github.com/free-audio/clap-wrapper/releases ·
VST3 MIT https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/VST3+License.html ·
CPLUG https://github.com/Tremus/CPLUG · JUCE https://en.wikipedia.org/wiki/JUCE

**[Inferência]** JUCE é o padrão de fato p/ produto comercial
multiplataforma (ecossistema, AAX/AUv3/mobile), pago em licença ou
copyleft. iPlug2 é a alternativa permissiva mais completa em formatos no
desktop Apple/Windows. DPF é a escolha Linux/LV2-first. Rust (nice-plug)
é viável e ativo, mas com cobertura de formatos estreita e selo
experimental — **o risco não é o DSP, é cobertura de host/formato e
maturidade do fork**. Nada disso, sozinho, justifica reescrever o Reborn
em C++: o ganho teria de ser nomeado (AU/AAX/LV2) e pesado contra perder
o motor Rust bit-exato e a base egui já provada nos hosts.

---

## 2. Formatos e adoção hoje

- **[Fato] VST3** alcança mais DAWs (Cubase, Ableton Live, FL Studio,
  Studio One, Bitwig, REAPER), mas **não** Logic Pro nem Pro Tools. SDK
  MIT desde out/2025, sem taxa nem acordo.
  https://sonore.dev/blog/plugin-formats-clap-vst3-au-aax-lv2/
- **[Fato] CLAP** (MIT, Bitwig + u-he, 2022) carrega em release estável
  em MultitrackStudio, Bitwig 4.3+, Qtractor, REAPER 6.71+, **FL Studio
  2024+** e Studio One Pro 7.0+. **Não** carrega em Cubase/Nuendo,
  **Ableton Live**, Logic Pro, Pro Tools, Ardour e Renoise (quadro de
  out/2026 na fonte). Catálogo citado: ~1.230 plugins CLAP vs. ~13.370
  VST3. Vantagens técnicas: modulação/expressão por nota, thread-pool do
  host, ABI C estável. Mesma fonte acima.
- **[Fato] AUv2** é o que Logic/GarageBand/MainStage carregam no Mac
  (Apple: "maintenance mode", sem deprecar). **AUv3** é extensão dentro
  de app, obrigatório no Logic iPad/iOS e recomendado p/ desenvolvimento
  novo; no desktop macOS, AUv2 segue o caminho prático.
  https://truce.audio/docs/formats/au/
- **[Fato] LV2** (ISC) é a base do áudio Linux (Ardour, Carla, Qtractor,
  LMMS, Zrythm, Audacity); REAPER carrega LV2 em todas as plataformas
  desde 6.24; Bitwig não carrega LV2. https://en.wikipedia.org/wiki/LV2
- **[Fato] AAX** só Pro Tools; exige licença/aprovação Avid + assinatura
  PACE/iLok em todo build.
- **[Fato] WAM 2.0/web** é o padrão de plugin p/ DAW de navegador
  (AudioWorklet), API ainda alpha desde 2023 na fonte; WebCLAP
  experimental. **DAW web não carrega VST3 nativo** — foi por isso que o
  teste do nosso plugin usou host VST3 local (E-VST-20).
- **[Fato] VST2** não é mais licenciável p/ produtos novos desde out/2018.

**Matriz "completa" open-source desktop em 2026 [exemplo + inferência]:**
o Surge XT entrega Windows: standalone + CLAP + VST3; macOS universal:
standalone + AU + CLAP + VST3; Linux: standalone + CLAP + LV2 + VST3
(https://surge-synth-team.org/surge-xt/nightly/). Ou seja: VST3 em tudo,
CLAP em tudo, AU só no Mac, LV2 só no Linux, standalone de bônus; AAX e
AUv3/iOS ficam fora do típico open-source (custo de aprovação/assinatura
e empacotamento).

**Leitura p/ nós [inferência]:** VST3-only alcança o alvo principal
(Ableton) e também FL/Cubase/Studio One/Bitwig/REAPER — remover o CLAP
**não exclui** Bitwig/REAPER/FL, só abre mão dos recursos CLAP e do
público que o prefere. As exclusões reais são **Logic/GarageBand (AU) e
Pro Tools (AAX)**, e AU é justamente o que o nice-plug não gera. Se AU
um dia virar requisito, as rotas documentadas são clap-wrapper a partir
de um núcleo CLAP (reintroduzir CLAP) ou framework C++ (JUCE/iPlug2) —
não há caminho AU dentro do nice-plug hoje. CLAP de volta é "barato de
exportar, caro de suportar": mais um formato p/ validar, empacotar e dar
suporte em hosts. Decisão de produto, não pré-requisito de qualidade.

---

## 3. UI: toolkits e tendências

- **[Fato] JUCE GUI:** Components maduros; desde o JUCE 8, WebView como
  alternativa (WKWebView/WebView2/WebKitGTK).
  https://mediacoding.dev/library/build-plugin-uis-with-juce-webview
- **[Fato] egui:** immediate-mode em Rust puro, pontos lógicos ×
  `pixels_per_point` (DPI), pré-1.0 com breaking changes entre versões;
  acessibilidade limitada frente a nativo/web, com convergência do
  ecossistema Rust p/ AccessKit (egui via eframe).
  https://rust.codeguides.io/desktop-gui/egui/ ·
  https://goldstrikearch.github.io/rust-gui-desktop-ecosystem-state/
- **[Fato] vizia:** declarativo/reativo, Skia, backend baseview pensado
  p/ plugins (vizia-plug). https://codeberg.org/Sekwah/vizia-plug
- **[Fato] iced:** arquitetura Elm, wgpu/tiny-skia, pré-1.0;
  acessibilidade é o ponto fraco (sem AccessKit na linha principal nas
  fontes). https://goldstrikearch.github.io/rust-gui-desktop-ecosystem-state/
- **[Fato] WebView (choc/JUCE/DPF/iPlug2):** UI HTML/CSS/JS com bridge
  p/ o DSP é tendência forte (choc: single-header ISC, Edge embutido no
  Windows). Custos documentados: sobe um motor de navegador por
  instância (lento, memória), foco de teclado pode ser capturado pela
  página (espaço não chega ao transporte), runtime ausente = janela em
  branco sem fallback, nunca emitir da thread de áudio (meters via
  timer na thread de mensagem). https://github.com/Tracktion/choc ·
  https://mediacoding.dev/library/build-plugin-uis-with-juce-webview
- **[Fato] baseview** (janela dos plugins Rust): abstrai winapi/cocoa/xcb,
  janela filha do host, DPI/scale factor com fallback onde a plataforma
  não informa escala precisa.

**Riscos transversais [inferência]:** (1) **thread de UI** — o editor vive
na thread de mensagem do host; comunicação com a thread de áudio tem de
ser lock-free/atomics e nunca bloquear nela (webview adiciona uma bridge
assíncrona a mais); (2) **resize/DPI** — hosts negociam tamanho/escala de
formas diferentes por formato/SO, e toolkit em pontos lógicos depende do
scale factor correto (erro = clique deslocado/texto borrado); (3)
**acessibilidade** — webview herda ARIA (melhor), egui/vizia dependem de
AccessKit + rotular widgets, iced atrás, JUCE consolidado; (4)
**tendência** — duas rotas vencendo: UI nativa GPU (Skia/wgpu) p/
performance/identidade e WebView p/ velocidade de iteração/layout
complexo; immediate-mode (egui/ImGui) domina ferramentas e utilitários.

**Leitura p/ nós:** egui é coerente com o stack e com a arte vetorial
existente (`reborn-ui-arte`); os pontos a vigiar são breaking changes
pré-1.0 (pinar versão, atualizar com gates), acessibilidade (rotular o
que der, AccessKit quando o caminho estiver pronto) e a camada
baseview/janela filha como ponto sensível (o panic de texturas do
E-VST-20 mora nessa fronteira). Trocar p/ webview só com ganho nomeado —
e pagando foco de teclado, memória por instância e bridge assíncrona.

---

## 4. MIDI ao vivo em instrumento virtual (o coração do pedido)

### 4.1 Teclado na 303: velocity→accent, legato→slide

- **[Fato]** Não há limiar único: JC-303 (clone open-source do Open303)
  grava accent com velocity **≥100** e slide ao tocar a segunda nota com
  a primeira segurada (legato). https://midilab.co/docs/dsp/jc303/
- **[Fato]** TT-303 usa default velocity **≥65** = accent, limiar
  ajustável nos presets **65/80/100/120** (convenção da entrada MIDI
  Devil Fish): velocity ≥ limiar = accent, overlap de alturas diferentes
  = slide, **última nota vence** numa pilha de até dez notas, re-disparo
  da mesma tecla soando é ignorado, CC64 mantém o gate aberto; knob
  Slide de **0–300 ms**. https://timtechlor.de/docs/TT-303_manual.html
- **[Fato]** O slide do 303 é transição de altura em tempo ~fixo de
  **~60 ms**, independente do intervalo, **sem re-disparar o envelope**
  (gate segue aberto, decay do filtro continua); receitas acid em synths
  genéricos convergem p/ glide legato de **50–100 ms** só em notas
  sobrepostas. https://sampledmusicblog.com/article/303-acid-sound-explained

**Proposta p/ nós:** accent binário com limiar ajustável (default 100;
presets 65/80/100/120 — cobre teclado leve e pesado) + camada contínua
opcional velocity→cutoff/volume abaixo do limiar; slide só em legato,
default ~60 ms ajustável (ex. 10–300 ms), sem re-trigger de envelope;
pilha last-note-priority com retorno à nota anterior ao soltar a última.

### 4.2 Pitch bend, mod wheel, aftertouch, sustain

- **[Fato]** Padrão MIDI/GM: bend **±2 semitons**, alterável via RPN 0
  (CC101=0, CC100=0, CC6=semitons); ±12 é comum em patch tipo guitarra;
  ±48 é o default MPE. JC-303 foge do padrão: bend **±12 fixo** e mod
  wheel (CC1) dirigindo o primeiro knob modulável atribuível, com o knob
  na tela seguindo a roda. https://midilab.co/docs/dsp/jc303/
- **[Fato]** CC1 é convencionalmente vibrato ou varredura de filtro; CC64
  é sustain (0–63 off, 64–127 on). https://inputconfig.com/tools/midi-cc
- **[Fato]** Surge XT trata velocity, release velocity, poly/channel
  aftertouch, bend, modwheel, breath, expression, sustain e timbre
  (MPE) como fontes de modulação roteáveis a qualquer parâmetro.

**Proposta p/ nós:** bend configurável ±2 (default GM) / ±12 (modo
performance acid), respeitando RPN 0 se o host repassar; mod wheel
default → cutoff ou env-mod, atribuível; channel aftertouch →
cutoff/env-mod com amount ajustável e default sutil/desligado (teclado
barato dispara AT sem querer); CC64 segura o gate da 303; poly AT
aceito e tratado como channel AT no mono.

### 4.3 Program change, transpose, canais, mono/poly

- **[Fato — crítico p/ VST3]** VST3 não entrega Program Change MIDI bruto
  como o VST2: troca de preset é do host, via lista de programas do
  plugin; hosts tratam de forma inconsistente e há relatos de PC não
  chegando ao plugin. https://forum.juce.com/t/midi-program-change-broken-solved/32266 ·
  https://forum.juce.com/t/midi-program-change-forwarding-for-vst3/47161
- **[Fato]** JC-303: transpose de pattern **−24 a +24 semitons**; notas
  do sequenciador saem ao host no canal 1. No GM, **canal 10 é bateria**
  e a nota escolhe o instrumento (kick 36, snare 38, clap 39, closed
  hat 42, open hat 46, crash 49…), velocity = força do golpe.

**Proposta p/ nós:** não depender de PC p/ trocar pattern/preset no
plugin — expor pattern/preset como **parâmetro automatizável** (o host
mapeia PC/botão p/ ele) e aceitar PC de verdade no standalone
(0–127 → pattern/banco). Transpose de performance ±24 por 303 como
offset não-destrutivo (não reescrever o pattern). Canais: single =
omni ou canal configurável (default 1); rack = mapa fixo configurável
(303-1 ch1, 303-2 ch2, baterias ch10 com mapa GM ou canais próprios por
máquina); omni como opção, nunca único. 303 sempre mono legato; drums
polifônicos por voz com choke (closed corta open hat).

### 4.4 MIDI Learn p/ knobs

- **[Fato]** UX consolidada (Surge XT): **botão direito no parâmetro →
  "MIDI Learn Parameter…" → mexer o knob físico**; de novo aborta; há
  "Assign to MIDI CC" e "Clear learned MIDI"; mapas nomeados salvos,
  mapa **default p/ novas instâncias**, mostrar/limpar mapa atual e
  **Soft Takeover** opcional (parâmetro não muda até o CC igualar o valor
  atual). https://surge-synth-team.org/surge-xt/manual/main-menu/
- **[Fato]** No host (Ableton), takeover: **None** (salta), **Pick-Up**
  (assume ao cruzar o valor), **Value Scaling** (converge suavemente);
  encoder relativo/endless evita o salto por natureza.
  https://www.ableton.com/en/manual/midi-and-key-remote-control/
- **[Fato]** Convenções GM de CC: **CC74 cutoff, CC71 resonance, CC72
  release, CC73 attack, CC75 decay, CC5 portamento time, CC7 volume,
  CC10 pan, CC11 expression, CC1 mod wheel, CC64 sustain, CC91 reverb
  send, CC93 chorus send, CC120 all sound off, CC123 all notes off**.
  Surge pré-mapeia macros 1–8 em **CC41–48**.
- **[Fato]** Suavização de CC de poucos ms evita zipper (TT-303: 5 ms
  nos knobs principais).

**Leitura p/ nós [inferência]:** dois níveis coexistem e não se
substituem — (a) **learn do host** sobre parâmetros VST3 automatizáveis
(grátis se todo knob for parâmetro de verdade; é onde pickup/value
scaling e feedback p/ LED/motor normalmente vivem, porque é o host quem
fala com a controladora) e (b) **learn interno** (right-click) com mapa
salvo no estado + default do usuário, necessário no standalone e p/ CC
fixo de teclado. Feedback MIDI-out do plugin p/ LED/motor é raro em
VST3 e arrisca loop com o Note Output: **não fazer no plugin**,
documentar o caminho via host. Mapa CC default por máquina funcionando
sem learn (74/71/75/5/1/7/10 + livres documentados p/ env-mod/accent/
tuning), soft takeover ligado por padrão no learn interno (o salto de
cutoff no meio do take é o defeito que se sente primeiro), smoothing
~5 ms.

### 4.5 MPE e MIDI 2.0 em 2026

- **[Fato]** MPE (2018, RP-053): um canal por nota, bend por nota
  (default ±48 nos canais membros, ±2 no manager), **CC74 = Slide
  (timbre)**, channel pressure = Press, velocity = Strike, release
  velocity = Lift; zonas via RPN 6. https://midi.community/docs/mpe/
- **[Fato]** MIDI 2.0 ratificado em 2020; em 2024 só Logic, Cubase e
  MultitrackStudio tinham suporte em DAW (muitas vezes atrás de
  preferência); o caminho p/ plugins é biblioteca open-source MIT de
  tradução MIDI-CI dos donos de formato, ainda em construção. Síntese de
  2026 relata Windows 11 com MIDI 2.0 nativo e tradução automática
  1.0↔2.0, concluindo que a maioria dos criadores ainda não precisa
  fazer nada. https://midi.org/tag/midi-apis

**Leitura p/ nós:** p/ mono 303 + drum machines, MPE é quase irrelevante
(expressão por nota pressupõe polifonia; no mono, bend/pressão/CC74 de
canal já são "por nota"). O ganho real é só **não quebrar** com
controlador MPE — resolve-se com omni + bend range configurável, sem
implementar zonas. **MIDI 2.0: não implementar agora** (host entrega
eventos traduzidos; velocity 16-bit/CC 32-bit não mudam accent binário
nem knob de cutoff). Revisitar quando Ableton/Bitwig e o ecossistema
Rust tiverem caminho pronto.

---

## 5. Qualidade, CI e release

### 5.1 Validadores

- **[Fato] pluginval** (Tracktion): multiplataforma, GUI ou headless,
  validação em processo separado (crash do plugin não derruba o
  validador); cobre VST/VST3/AU. Uso headless típico
  `./pluginval --strictness-level 5 <plugin>`, exit 0/1 feito p/ CI;
  strictness 1–10, **5 = mínimo geralmente reconhecido p/ compatibilidade
  com hosts**; níveis altos incluem parameter fuzz e restaurações
  múltiplas de estado. Opções: `--skip-gui-tests`, `--timeout-ms`,
  `--repeat`, `--randomise`/`--seed`, `--sample-rates`, `--block-sizes`.
  Em strictness ≥5 roda também o validator Steinberg e, no macOS, o
  auval. Há composite actions `Tracktion/pluginval/validate@v2`.
  https://github.com/tracktion/pluginval/blob/HEAD/CLAUDE.md
- **[Fato] Steinberg VST3 validator:** carrega o plugin e checa contra a
  spec (factory, classes, buses, block sizes, estado); `validator
  caminho/plugin.vst3`, `-e` extensivo. SDK MIT desde o 3.8.
  https://dev.classmethod.jp/en/articles/vst3-ci-using-validator-on-github-actions/
- **[Fato] clap-validator** (free-audio): lifecycle/parâmetros/estado/
  segurança, out-of-process, fuzzer com seed reproduzível — só entra se
  CLAP entrar. https://mediacoding.dev/library/validate-clap-plugins-with-clap-validator
- **[Fato] auval** é o validador Apple p/ AU (por códigos de 4
  caracteres, registro do sistema) — irrelevante sem AU.

**Proposta p/ nós:** pluginval **strictness 5 como gate** de PR/release
nos 3 SOs sobre rack + cada single, seed fixa, `--skip-gui-tests` onde o
egui headless for instável, **versão pinada** (teste novo não avermelha
PR alheio); **strictness 10 agendado** semanal pelo custo do fuzz.
Validator Steinberg como diagnóstico quando o pluginval falhar (isola
violação de spec vs. comportamento de host). Isso complementa — não
substitui — o harness `vst3-host` local (E-VST-20) e o teste do dono no
Ableton/Mac, que segue sendo a prova final de roteamento.

### 5.2 CI: matriz, cache, artefatos

- **[Fato]** Runners Mac: `macos-15`/`macos-26` = arm64;
  `macos-15-intel` = último Intel padrão, até ~ago/2027; `macos-latest`
  é label móvel — release deve pinar label explícita.
  https://github.com/swellweb/targetbridge/issues/14
- **[Fato]** Padrão de matriz: um job por SO, `fail-fast: false`,
  artefatos por plataforma; Release em tag, Debug em push/PR (ex.
  Dexed). Compatibilidade Linux é decisão de glibc: Dexed voltou p/
  ubuntu-22.04 "para glibc mais antiga"; Surge builda .deb em Ubuntu
  antigo p/ baixar o requisito de libc.
- **[Fato]** Rust em CI: `Swatinem/rust-cache` primeiro (salva ~/.cargo e
  dependências de `target/`, exclui crates do workspace, define
  `CARGO_INCREMENTAL=0`, chave por manifestos/lock); sccache quando
  muitos jobs constroem grafos sobrepostos.
  https://9apes.com/blog/speed-up-rust-ci/
- **[Fato]** Templates de referência (copiar o esqueleto, não adotar):
  pamplejuce (JUCE: Actions + pluginval + notarização + Azure Trusted
  Signing + `.pkg` por formato), iPlug2OOS (CI/CD + instaladores + WAM
  no Pages), DPF (`dpf-makefile-action`: matriz Linux/mac-universal/
  Windows cross + job pluginval).

**Proposta p/ nós:** matriz pinada e à prova de 2027 — `ubuntu-22.04`
(glibc velha roda em mais distros), Windows pinado, `macos-15` arm +
**universal via targets x86_64/aarch64 + `lipo`** em vez de depender do
runner Intel; `fail-fast: false`; rust-cache com shared-key por
SO/target e save só na main; job final de release baixa artefatos, gera
checksums e publica. Não cachear `target/` inteiro na mão.

### 5.3 Assinatura e instaladores

- **[Fato] Mac:** Apple Developer Program = **US$ 99/ano**; sem ele não
  há Developer ID nem notarização. Dois certificados distintos:
  `Developer ID Application` (binários/plugins) e `Developer ID
  Installer` (`.pkg`). Notarização exige assinatura em todo executável,
  hardened runtime (`--options runtime`), timestamp seguro; fluxo CI:
  importar `.p12` de secret → assinar → `notarytool submit --wait` →
  `stapler staple` (só em dmg/pkg/app). Sem notarização, o caminho OSS
  comum é ad-hoc + instruir `xattr -dr com.apple.quarantine`.
  https://melatonin.dev/blog/how-to-code-sign-and-notarize-macos-audio-plugins-in-ci/
- **[Fato] Windows:** Azure Trusted/Artifact Signing ~US$ 9,99/mês, mas
  **elegibilidade é o gargalo** (organizações US/Canadá/EU/UK com
  histórico; indivíduos só US/Canadá nas fontes) — provavelmente
  inviável p/ indivíduo no Brasil. **SignPath Foundation** assina
  **grátis p/ OSS qualificado** (licença OSI sem dual comercial, repo
  público, build verificável em CI, MFA da equipe, projeto já lançado,
  política publicada); publisher exibido = "SignPath Foundation", chave
  no HSM deles, aprovação por release. SmartScreen: desde 2024 nem EV dá
  reputação instantânea — reputação é volume/tempo; "assinou = sem aviso
  no dia 1" é falso. https://seed-lang.com/docs/code-signing/
- **[Fato] Instaladores:** o trabalho é pôr o bundle onde a DAW escaneia
  (Win `C:\Program Files\Common Files\VST3`; Mac
  `/Library/Audio/Plug-Ins/VST3`). Inno Setup e NSIS são os padrões
  gratuitos no Windows; Mac usa `.pkg` (pkgbuild/productbuild), muitas
  vezes dentro do dmg (Surge: Inno + dmg/pkg universal + deb/rpm).
  AppImage serve ao standalone, não ao plugin.

**Leitura p/ nós:** hoje estamos em ad-hoc/quarantine (Mac) e unsigned
(Windows). Mac é decisão econômica do dono (US$ 99/ano compra o fim do
ritual clique-direito/xattr e viabiliza `.pkg` assinado; atenção:
hardened runtime pode quebrar código não assinado/JIT — testar
mods/samples carregados em runtime depois de ligar). Windows: rota OSS
realista é SignPath Foundation. Manter NSIS e tar/AppImage; `.pkg` só
junto com notarização; `.deb` simples é o complemento Linux de maior
valor depois do tar. **Não prometer** que assinatura elimina
Gatekeeper/SmartScreen no dia 1.

### 5.4 Release/distribuição OSS

- **[Fato]** Estável em GitHub Releases + **nightly por commit** é padrão
  dos grandes (Surge XT, Cardinal via Actions artifacts, ChowDSP,
  Dexed), com aviso de risco.
- **[Fato]** `SHA256SUMS` + atestação de build provenance do GitHub
  (Sigstore, `gh attestation verify`) é prática corrente e barata.
- **[Fato]** Factory content vai no instalador (presets/wavetables) e
  conteúdo de usuário fica em pasta separada, nunca sobrescrita.
- **[Fato]** Manual web versionado junto do produto e/ou guia por
  release; telemetria: padrão defensável é **sem telemetria** e crash
  report opt-in inspecionável, sem identificadores.

**Proposta p/ nós:** SHA256SUMS + attestation em toda release (custo
~zero, compensa em parte a falta de assinatura); manual embutido no
plugin (botão de tutorial, fonte única em `docs/*.md` — E-VST-19) e a
mesma fonte no Pages versionada por release; factory (mods/songs) nunca
sobrescreve pasta do usuário; **nada de telemetria** — no máximo log
local + "exportar diagnóstico" anexado à mão numa issue; nightly público
só com demanda (draft→release manual já cumpre o papel).

---

## 6. Exemplos notáveis (e a lição de cada um)

| Projeto | Licença | O que ensina p/ nós |
|---|---|---|
| **Surge XT** | GPL-3.0 | Referência de learn (right-click, mapas salvos/default, soft takeover), macros CC41–48, MPE, matriz completa de formatos, nightly vs. estável, Linux como matriz de glibc/arquitetura. https://surge-synth-team.org/surge-xt/nightly/ |
| **JC-303 / Open303** | GPLv3 | O espelho direto: bend ±12, mod wheel→knob atribuível, accent ≥100/legato-slide, presets JSON/bancos, sequenciador enviando MIDI ch1 ao host. https://midilab.co/docs/dsp/jc303/ |
| **TT-303** (JSFX) | — | Limiares Devil Fish 65/80/100/120, pilha last-note, CC64 gate, slide 0–300 ms, smoothing 5 ms. https://timtechlor.de/docs/TT-303_manual.html |
| **Dexed** | GPL-3.0 | OSS pequeno/médio **notariza** no Mac — é US$ 99/ano + secrets no CI, não tamanho de equipe; glibc antiga no Linux. https://github.com/asb2m10/dexed/releases |
| **Cardinal** (DPF) | GPL-3.0 | Muitos formatos de uma base só — e o preço de manter todos. VST3-only é escolha legítima de escopo. https://raw.githubusercontent.com/DISTRHO/Cardinal/main/README.md |
| **ChowDSP** | GPL-3.0 | Pipeline de release compartilhado entre produtos + pluginval no CI + nightlies com instalador. https://chowdsp.com/nightly.html |
| **Vital** | GPLv3 (código; presets free com licença separada) | Open-source de verdade com MPE; atenção a licença de conteúdo ≠ licença de código. https://github.com/mtytel/vital/blob/main/README.md |
| **OB-Xd → OB-Xf** | GPL-3.0 | Compatibilidade de presets/estado com o antecessor é parte da qualidade de release — análogo ao nosso compromisso `.rbs`. |
| **Stochas** | GPL-3.0 | Sequenciador MIDI-out: troca de pattern/mute mapeáveis via MIDI ao vivo. |
| **Hydrogen / drumkv1 / Geonkick** | GPL-2.0/3.0 | Drum machine por patterns (standalone), kit sampler LV2, drum synth VST3/LV2 multiplataforma. |
| **ADLplug/OPNplug** | mista (Boost + GPL/LGPL) | Implementação rigorosa de MIDI/GM multicanal como modelo de tratar canal/programa a sério. https://github.com/jpcima/ADLplug |

---

## 7. Síntese p/ o Reborn: onde estamos e o que vale adotar

**Alinhado com o estado da arte:** Rust + framework de plugin com
bindings limpos de licença (ISC/MIT, sem copyleft nem taxa); VST3 como
formato de maior alcance desktop, incluindo o alvo Ableton; editor
immediate-mode coerente com a arte própria; suíte rack+singles com um
instalador; saída MIDI ao vivo com status visível (E-VST-18); manual
embutido de fonte única (E-VST-19); releases GitHub com checksums e
Pages atualizado a cada versão.

**Defasado / custo conhecido:** sem AU (Logic/GarageBand fora), sem AAX
(Pro Tools fora), sem LV2 (ecossistema Linux/Ardour fora), sem extras
CLAP (modulação por nota/thread-pool), framework experimental/fork jovem
com macOS pouco testado no upstream, egui pré-1.0, Mac sem notarização e
Windows sem assinatura (ritual de quarantine/SmartScreen p/ todo
usuário), e — o ponto do pedido — **tocar ao vivo ainda não é "como
qualquer instrumento virtual"** até teclado/knobs seguirem as convenções
do §4.

**Adotar, em ordem (sem reescrever o plugin):**

- **P0 — tocar de verdade:** 303 mono last-note-priority;
  velocity≥limiar ajustável (default 100; 65/80/100/120) = accent;
  legato = slide ~60 ms ajustável sem re-trigger; bend ±2/±12 (+RPN 0);
  mod wheel→env-mod/cutoff atribuível; CC64 segura gate; drums no mapa
  GM ch10 com velocity e choke de hat; canais configuráveis + omni
  opcional; transpose de performance ±24; CC120/CC123 e panic.
- **P0 — knobs:** todo knob = parâmetro VST3 automatizável (learn do host
  de graça); mapa CC default GM (74/71/75/5/1/7/10) sem learn; learn
  interno right-click com mapa salvo + default do usuário, soft takeover
  ligado, smoothing ~5 ms; pattern/preset como parâmetro (não depender
  de Program Change no VST3), PC aceito no standalone.
- **P0 — qualidade mensurável:** pluginval strictness 5 como gate
  (3 SOs, rack+singles, seed fixa, versão pinada) + strictness 10
  agendado; validator Steinberg como diagnóstico; matriz CI pinada
  (ubuntu-22.04, macos-15 + universal via lipo, rust-cache);
  SHA256SUMS + provenance attestation em toda release.
- **P1 — expressividade e confiança:** aftertouch→cutoff com amount;
  velocity contínua opcional além do accent binário; macros CC41–48
  estilo Surge p/ "performance knobs" do rack; tela de mapa MIDI
  (mostrar/limpar); decisões do dono: Apple Developer US$ 99/ano
  (notarização) e aplicação ao SignPath Foundation (Windows); `.deb`
  simples se houver demanda Linux.
- **Não agora:** MPE completo e MIDI 2.0 (só não quebrar com controlador
  MPE via omni); feedback LED/motor pelo plugin; CLAP/AU/AAX/LV2 sem
  demanda nomeada que pague o suporte; telemetria; trocar NSIS por Inno
  sem motivo; templates JUCE/iPlug2/DPF como base (só esqueleto de CI).

**Decides que esta pesquisa abre (p/ o dono, não decididos aqui):**
D-OSS-1 pagar Apple Developer e notarizar? · D-OSS-2 aplicar ao
SignPath Foundation? · D-OSS-3 algum formato além do VST3 (CLAP de
volta? AU via clap-wrapper?) com demanda nomeada? · D-OSS-4 limiar de
accent e bend default do modo ao vivo (proposta: 100 e ±2, com ±12 a um
clique).

## Relacionadas

- `reborn-vst3-suite` — suíte VST3.
- `reborn-vst-rust-docs` — docs VST/Rust.
- `reborn-rust-dev-correcao` — Rust RT.
