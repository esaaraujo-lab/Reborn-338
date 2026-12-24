# Forks OpenRB-338 — UI / Mobile / Acessibilidade / Hardware

Levantamento 15/12/2026, só leitura via `gh api` (metadados, README/docs,
compare/commits). Nenhum código externo executado/baixado. Upstream:
`pingw33n/OpenRB-338`, GPL-3.0, 54 forks. Foco: modificações **além de skin**.
"Aproveitar?" julgado contra o Reborn 338 atual (já tem: Android nativo,
focus mode, temas/skins, 707 sampler, controller library/MIDI, GENERATE/LFO
estilo ORB, FX rack, Live PA).

## Tabela-resumo

| repo | melhoria (além de skin) | licença | aproveitar? |
|---|---|---|---|
| dengopaiv/accessible-openrb-338 | Screen reader NVDA completo: árvore de acessibilidade, foco por seção, valores falados em unidade física, leitura de pattern/transport/meters | GPL-3.0 | **SIM — maior ganho, nada equivalente no Reborn** |
| smldms/Acid-Recall | 2 arpeggiadores, sampler 8 lanes/64 bars c/ WARP+gater+sidechain, MIDI Learn no rack c/ MAX por controle, patterns TR 32/64, Sampler Focus, meters peak-hold/clip | GPL-3.0-only | **SIM (seletivo)** — arp + WARP/gater + MIDI Learn MAX |
| lovkov-ops/ORB-338X | GENERATE 37 escalas c/ compat. entre 303s, LFO por knob, step LEDs, FLIP 808/909 (pan+FX por som), rack FX 4 slots, solo/mute, copy/cut/paste, `.rbsx`, dialog styling do usuário, Inter | GPL-3.0-only (+Inter OFL-1.1) | Parcial — quase tudo já incorporado; restam dialog styling, escala compatível, hear-note |
| KazMace/afterbirth-km41 | Android: pinch-zoom 1–4x, pan 2 dedos, double-tap reset, 5 temas, abre zoomado c/ música carregada, Songs/Mods via USB, zero permissões | GPL-3.0 | Parcial — gestos pinch/pan/reset p/ Android/web mobile |
| tocoloro/iOpenRB-338 | iPad landscape, multitouch simultâneo, Large panel 2x c/ pan, background audio, MIDI Clock in (USB/BT/rede/AUM), export WAV/FLAC, Files app | GPL-3.0-only | Referência — só se houver frente iOS; multitouch+large panel valem p/ mobile em geral |
| stevexfer/openrb-338 (FM1-RB338) | Firmware M-VAVE FM-1: engine C++, UI 1 módulo/página desenhada em código, step-edit nas teclas, upload song/kit USB, flash map | GPL-3.0 (HAL Felucca GPL-3.0-only) | Referência de hardware — modelo de paginação p/ telas pequenas/controladoras |
| peterswimm/snd-move-openrb-338 | Nenhuma: `main` 0 commits à frente do upstream (31 atrás); nome sugere Ableton Move/Schwung, sem código | GPL-3.0 (upstream) | NÃO — fork vazio |
| Kyoaikun/openrb-338-android | Esqueleto Android (Gradle+MainActivity+crate vazia), README: "APK not yet compiled or verified" | **nenhuma** (sem LICENSE) | NÃO — sem licença, não copiar |

## Detalhe por repo

### 1. dengopaiv/accessible-openrb-338 — acessibilidade (fork direto, +115/−148)
Objetivo declarado: OpenRB-338 usável com leitor de tela, NVDA/Windows primeiro.
Estado 30/11/2026: construído e **ouvido com NVDA por usuário cego** (passagens
07, 28, 29, 30/11), engine de áudio intocado (saída idêntica).
- **Screen Reader Mode** (Options): Automatic (liga quando o Windows reporta
  leitor rodando) / On / Off. Com Off = upstream, salvo exceções pontuais.
- **Árvore de acessibilidade**: todo controle com nome, papel (role) e valor;
  todo Tab stop nomeado, medido também na janela real.
- **Foco por seção**: painel = 9 seções (Transport, 303-1, 303-2, 808, 909,
  Master/comp, PCF, Delay, Distortion); F6/Shift+F6 troca de seção,
  Tab/Shift+Tab controle a controle com wrap; F10/Alt menu. Entrar na seção
  dá o "row focus" (destino das teclas de pitch/drum); Ctrl+↑/↓ move row focus
  sem sair do lugar e **fala a linha**.
- **Valores falados em unidade física** ("350 milliseconds", "−6.5 decibels");
  opção Speak Raw Values acrescenta 0–127. ↑/↓ anda até o próximo valor que
  soa diferente; PgUp/PgDn salto maior; Home/End extremos.
- **Leitura sob demanda** (nada fala sozinho durante o play): F2 lê o pattern
  da seção (steps do 303 / por instrumento nas drums), F3 lê transport
  (bar/tempo/modo/loop/record), F4 lê master + gain reduction do compressor.
  Mensagens ("Saved…", "Exported…") faladas ao ocorrer.
- **Programação sem mouse**: step editor 303 falado ("Step 1 of 16: rest, C"),
  pitch keys, accent/slide/oitava, cada tecla responde com o novo estado;
  grid de drums falado por célula ("Bass drum, step 1, off"), Space cicla
  off/note/accent, Ctrl/Shift/Ctrl+Alt+Space = note/accent/flam (909).
  Opções: Step Editor Follows Playback, Pitch Keys Make Notes.
- **Janelas acessíveis**: pattern editors (Ctrl+E) com mesmos nomes/teclas,
  Choose Mod (Ctrl+M) com filtro digitável + variantes ←/→, diálogos de
  arquivo do sistema, Help/Info/About lidos linha a linha com Tab, Audio
  Output com listas nomeadas, perguntas abrem com foco na resposta padrão e
  devolvem o foco ao fechar.
- Extras fora do modo: MIDI input Windows (Remote MIDI Control + Program
  Synth), DX12 preferido, run log, numpad com teclas originais.
- Pendência declarada: 1 item (anúncio ao reconectar device de áudio).
  Só testado NVDA/Windows; docs em `docs/accessibility*.md` (plan/done/todo).
- **Crédito**: fork de pingw33n; manter GPL-3.0 e crédito ao autor do fork
  ao portar (commits/backlog dele documentam cada item ouvido).

### 2. smldms/Acid-Recall — performance/sampler (fork direto, +100/−375, 77★)
Fork "performance-focused" (autor smldms, direção musical dele, implementação
assistida por IA — declarado no README). Release 1.1 Windows x64; macOS/Linux
só source-build; sem Android/iPad.
- **Arpeggiadores**: 1 por TB-303, acorde escolhido ou notas do pattern
  existente, comprimentos independentes (ex. 8 vs 16 steps), ARP aplica
  settings na hora; config em Options > Arpeggiator (`docs/arpeggiator.md`).
- **Sampler integrado**: 8 lanes, sequências até 64 bars, WAV/AIFF/MP3,
  trim IN/OUT, Reverse, audition, unload por botão direito; **UNDO/REDO**
  de edições/WARP/load (Ctrl+Z etc., drag = 1 passo, histórico 64).
- **WARP**: fit do sample a N beats preservando pitch, até 16 âncoras de
  stretch numa grade bar/beat/16th numerada, snap ou livre, zoom 16x,
  **ANALYZE BPM/TRANSIENTS** com ÷2/×2 e sugestão de beats/âncoras;
  playheads ao vivo (posição na fonte e na grade musical).
- **GATER/SIDECHAIN por lane**: gater disparado por instrumento escolhido do
  808/909 (inclusive flam), sidechain independente com fonte própria;
  TBs também têm sidechain (depth 65%, release compartilhado).
- **Sampler Focus** (modo foco): waveform/playback maiores, WARP dedicado,
  GATER/SIDECHAIN expansíveis, AUTO CUT, MIX strip igual às 4 máquinas
  (fader + meter 10 segmentos), pitch/level/reverb por lane em knobs
  (Shift = fino).
- **MIDI Learn no rack**: botão direito no controle → MIDI LEARN, de novo
  remove; **MAX pessoal 0–127 por controle contínuo** (curso total do fader
  até o teto; mouse sem limite), soft takeover, calibração por device,
  mappings import/export, múltiplas entradas. Botões absolutos 0/127.
- **MIDI Clock IN/OUT** (Windows): 24 PPQN, Start/Continue/Stop, Song
  Position Pointer, delay OUT 30 ms, offset IN com sinal, clock-loss stop,
  display de tempo nominal estável separado da correção de fase.
- **Patterns TR estendidos**: 16 default, 32/64 com páginas de 16,
  COPY/PASTE/DUP/FOLLOW, rack fixo em qualquer comprimento; Groove
  Generator segue o comprimento; geradores Techno/IDM/Break p/ TBs+TRs.
- **UI graphite**: rack grafite+verde ácido, FX column permanente, parâmetros
  de voz TR visíveis, grid de nomes de nota no menu de botão direito do TB,
  indicadores A/S independentes, delay STEPS 1–32 + STRAIGHT/TRIPLET no rack.
- **Meters confiáveis**: peak por sample, laranja −6 dBFS, vermelho 0,
  peak-hold 1 s, CLIP latch 3 s, master com dBFS numérico.
- Áudio ASIO/WASAPI c/ device/sample-rate/buffer sem perder song/samples;
  projeto `.recall` (legado `.orb338` abre), export com sampler+reverb.
- **Licença/crédito**: GPL-3.0-only; créditos a pingw33n/contribuidores e
  Matth23d (UC-33e). Cuidado: assets de marca (logo AR, graphite) são do
  fork — aproveitar conceito/código GPL, não a identidade visual.

### 3. lovkov-ops/ORB-338X — UI/geração (fork direto, +198/−375, 16★)
Autor lovkov-ops (commits todos dele; sem menção a Minikod no repo atual —
crédito de UI a confirmar fora do GitHub antes de citar).
- **GENERATE** por 303: 37 escalas × todas as keys, teclas da escala acendem
  verde, **2º synth só recebe escalas compatíveis com o 1º**; GENERATE
  (down/up/accent/slide/note+rests), ALTER, SHIFT ±1/±2/aleatório,
  RESET/UNDO/REDO do menu; cinza/branco/verde = indisponível/disponível/escolhido.
- **LFO** em CUTOFF/RESO/ENV MOD/DECAY/ACCENT: RATE+AMOUNT, sync ao tempo
  (botão de nota), sine/random-sine, arco do knob mostra valor móvel.
- **Step LEDs** (16): verde=step em edição, vermelho=dentro do length,
  amarelo=tocando. Waveform como 2 figuras clicáveis; TUNE knob grande.
- **Hear note**: parado, em pitch mode, tecla toca a nota com o som atual.
- **FLIP 808/909**: verso com PAN + 4 lâmpadas FX por som (1/slot), duplo
  clique aplica a todos; KIT menu por máquina. **Rack FX 4 slots**
  (RVRB/DELAY/DIST/PCF/CHO/FLA/PHA/SHIFT/GLTCH/COMP, máx. 2 iguais),
  GLTCH com 16/32 steps próprios, SHIFT pitch-shifter 2 vozes, 7 DIST
  extras, TAPE no delay, OTT no comp; EQ HI/MID/LO por canal, LIMIT no master.
- **SOLO/MUTE** por canal (vários; duplo clique limpa), LED de atividade;
  settings únicos pattern/song; copy/cut/paste de pattern (teclado, menu,
  botão direito; 303↔303); clique no nome do drum toca o som; drums mais
  altos por default (+5/+3.2 dB, `orb render --original` mantém bit-exact).
- **Dialog styling do usuário** (commits recentes): diálogos/menus/drop
  menus adotam o estilo de diálogo configurado; duplo clique numa song abre
  no app; topo web nítido no iOS 26 (crédito "by 3ranis" no commit).
- `.rbsx` = .rbs + GENERATE/LFO/FLIP/FX; Inter (OFL-1.1) nos labels/logo;
  logo animado + startup sound próprios.
- **Licença**: GPL-3.0-only, copyright "OpenRB-338 authors"; Inter OFL-1.1
  (manter `fonts/Inter-LICENSE.txt` se usar a fonte).

### 4. KazMace/afterbirth-km41 — Android touch (fork direto, branch `android`, +8/−373)
Autor Kaz Mace (harrowtech.ai). Só 8 commits, mas completos: crate
`orb-android`, `scripts/android-apk.sh`, release APK, Android 8+ ARM64,
sem ads, **zero permissões**.
- **Touch**: pinch-zoom 1–4x no painel inteiro, pan com 2 dedos,
  double-tap no fundo = painel inteiro de novo; abre já zoomado no celular
  (parte fora da tela, por design) com dica de primeiro uso.
- **Temas**: Classic, Spider, Purple Haze, Acid, Arctic (Options > Theme) —
  implementados em `crates/orb-ui/src/theme.rs` + SVGs `assets/ui/`.
- Abre com música carregada (Play soa de imediato); `.rbs`/`.rbm` do usuário
  via USB em `Android/data/app.afterbirth.km41/files/{Songs,Mods}` aparecem
  nos menus File/Mods; build público 1 song/kit built-in, mods bundled só
  atrás de feature privada.
- **Licença/crédito**: GPL-3.0; README credita pingw33n (engine/painel) e
  Kaz Mace (port/touch/temas). Base antiga (−373): portar gesto/tema, não merge.

### 5. tocoloro/iOpenRB-338 — iPad (indireto: não é fork no GitHub, GPL-3.0-only)
Autor tocoloro; mesmo programa empacotado p/ iPad, iOS 15+, testado só num
iPad 7ª gen/iPadOS 18.7.3. Sem App Store: IPA é artefato de CI, certificado
grátis de 7 dias. Audio Unit foi tentado (host AUM, segue play/tempo) e
**removido do pacote final** — app standalone.
- **Touch**: landscape travado, máquina inteira na tela, status bar oculta,
  painel elevado p/ a fileira de steps do 909 ser apertável; **multitouch
  real** (vários dedos seguram controles ao mesmo tempo); **Large panel**
  opcional 2x com pan de 2 dedos no vazio sem soltar os controles.
- **Background audio**: tocando continua ao sair do app.
- **MIDI Clock in**: porta virtual própria (p/ AUM), porta física USB/BT,
  porta de rede (Wi-Fi); Start=começo+play, Stop=para onde está,
  Continue=segue; tempo do clock 24 PPQN; som fica no iPad (host só marca).
- Export WAV/FLAC no iPad; songs via Documents/Files app.
- **Licença/crédito**: GPL-3.0-only, copyright OpenRB-338 authors; README
  separa crédito (engine/painel upstream; empacotamento iPad dele).

### 6. stevexfer/openrb-338 — hardware FM-1 (fork direto, 1 commit, +1/−412)
Engine portado p/ C++ rodando como **firmware do M-VAVE FM-1** (JieLi AC79),
pacote `.fwsc` identidade `FM-1_338`; HAL/loader/packaging do Felucca
(Hügelton Instruments, GPL-3.0-only, headers creditam).
- **UI de tela pequena**: rack desenhado em código (sem bitmaps), 1 módulo
  por página — HOME (tempo/transport/patterns/steps/meters/FX), TB-303 #1/#2,
  TR-808, TR-909, MIXER, EFFECTS; SELECT pagina, HOME/GLO/FX saltam.
- **Mapeamento físico**: K1–K4 = banco de knobs do rodapé (ALGORITHM troca
  banco), PRESETS troca pattern na barra, teclas brancas = pattern/banco ou
  mute/power conforme página, pretas = instrumento 808/909, EDIT entra em
  step-edit (brancas togglam steps; 303 escreve nota e avança, ENV=accent,
  LFO=slide, SCL=rest), SAVE×2 grava song no slot (sobrevive power-off).
- Upload de song/kit por USB; flash map documentado; kit FLAC com
  arredondamento controlado (≥51 dB); CPU 10–20% em emulador, SNR 52–62 dB
  vs renders de referência.
- **Licença**: GPL-3.0; creditar Felucca/Hügelton pelo HAL se reaproveitar.

### 7. peterswimm/snd-move-openrb-338 — vazio
Fork direto, mas `main` está **0 à frente / 31 atrás** do upstream, sem
branches nem commits do autor. Nome + repos do autor (`schwung` = framework
p/ Ableton Move) sugerem intenção de port p/ Ableton Move, **sem código**.
Nada a aproveitar; só monitorar.

### 8. Kyoaikun/openrb-338-android — esqueleto sem licença
Repo independente (não-fork), 9 commits, só scaffold: Gradle, Manifest,
MainActivity, crate `orb-android` mínima, workflow Android. README admite
APK não compilado/verificado. **Sem LICENSE** → não copiar código; no máximo
ideia genérica de estrutura (que o afterbirth já faz melhor e com GPL).

## Recomendações p/ o Reborn 338 (ordem de valor)
1. **Acessibilidade NVDA** (accessible): portar o modelo — seções F6, árvore
   nome/papel/valor, valores em unidade física, F2/F3/F4 leitura, row focus
   falado. Diferencial real, GPL, autor p/ creditar. Começar pelo standalone
   Windows; web/Android depois (TalkBack/VoiceOver não cobertos lá).
2. **Arpeggiador por 303 + MIDI Learn MAX/soft-takeover** (Acid-Recall):
   encaixa no Live PA/controller library; MAX por controle é barato e útil.
3. **Sampler WARP/gater/sidechain + undo** (Acid-Recall) se o 707/sampler
   for crescer p/ lanes de loop — conceito, não identidade graphite.
4. **Gestos mobile** (afterbirth/iOpenRB): pinch-zoom+pan+double-tap reset e
   multitouch simultâneo no Android/web; large-panel 2x como alternativa ao
   focus mode em tablet.
5. **Detalhes ORB restantes**: dialog styling do usuário, escalas
   compatíveis entre os 303s no GENERATE, hear-note em pitch mode.
6. **Hardware**: FM-1 como referência de paginação 1-módulo/página p/
   controladoras com tela pequena; snd-move só observar (Move/Schwung).

Licença geral: tudo GPL-3.0(-only) exceto Kyoaikun (nenhuma — excluir) e
Inter OFL-1.1. Ao portar: manter GPL, crédito ao autor do fork + pingw33n,
não usar marcas/logos dos forks (Afterbirth KM41, ACID RECALL, ORB-338X).
