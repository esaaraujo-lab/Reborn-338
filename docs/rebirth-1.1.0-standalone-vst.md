# ReBirth RB-338 1.1.0 — standalone, VST2 e VST3

Documentação completa dos três builds 1.1.0 enviados pelo Elton em
10 de dezembro de 2026, levantada a partir dos binários (sem instalar
nem executar nada), mais a pesquisa da skin moderna do Reborn-338
para a troca de interface pedida. Nada aqui foi executado: tudo veio
de `unzip -l`, `Info.plist`, `file`, `strings` e do
`moduleinfo.json`. Onde algo não pôde ser verificado a partir dos
binários ou do código, está marcado como **não verificado**.

Data da apuração: 11 de dezembro de 2026 (madrugada, UTC-3).

## 0. Resumo

- Os três arquivos são o **ReBirth RB-338 1.1.0**, o ReBirth clássico
  da Propellerhead (1997) reimplementado em **C++ com JUCE 8.0.13**.
  **Não são** os builds Rust do Reborn-338: outro código, outro
  formato de plugin, outro bundle id.
- Há três builds do mesmo programa: standalone `.app`, plugin VST2
  `.vst` e plugin VST3 `.vst3`. O motor, a interface e as funções
  MIDI são os mesmos nos três; o que muda é só o invólucro
  (standalone JUCE, wrapper VST2, wrapper VST3).
- A interface é a clássica, desenhada em código (JUCE, sem nenhum
  asset de imagem no bundle). Não há sistema de skin no 1.1.0.
- A skin moderna do Reborn-338 existe e é reutilizável **em parte**:
  são 642 arquivos SVG + tabelas de layout TSV, mas o renderizador
  é código Rust/egui. Levar a skin para o 1.1.0 exige reescrever o
  renderizador em C++ sobre o parser SVG do JUCE — e exige o
  código-fonte JUCE do 1.1.0, que não está no GitHub nem nos zips
  (só binários). Ver seção 10.
- O inventário MIDI completo do 1.1.0 está na seção 6. Ele é a base
  para portar as funções MIDI para o Reborn-338.

## 1. Identificação dos arquivos

Arquivos recebidos em `~/workspace/user/files/`:

| Arquivo | Tamanho | MD5 do zip |
|---|---|---|
| `ReBirth_RB-338.app_0_cxwt.zip` | 12.470.632 bytes | `14ebcef3ae2f374b19992cbb56b14639` |
| `ReBirth_RB-338.vst_1_3gz7.zip` | 12.086.743 bytes | `03cc57a4cda5ef0deb1e92068df65e21` |
| `ReBirth_RB-338.vst3_2_b1sg.zip` | 12.196.525 bytes | `83e342bb39c19bee83b1f937e0b9b9e9` |
| `ReBirth_RB-338_3_7e2a.zip` | 12.471.513 bytes | `4510e65428813252e304344ae8702892` |

O quarto zip (`ReBirth_RB-338_3_7e2a.zip`, enviado às 01:47) é um
**reenvio do mesmo `.app`**: o binário dentro dele tem o mesmo MD5
do primeiro (`da5dd8540a65ce88c51b5ee4166ee00f`). Não é um build
diferente.

Binários extraídos (em `/tmp/rb338-check/`):

| Build | Binário | Tamanho | MD5 |
|---|---|---|---|
| Standalone | `ReBirth RB-338.app/Contents/MacOS/ReBirth RB-338` | 27.412.288 | `da5dd8540a65ce88c51b5ee4166ee00f` |
| VST2 | `ReBirth RB-338.vst/Contents/MacOS/ReBirth RB-338` | 26.389.744 | `5ce32cc027b66f3974c7db36eb5b72c3` |
| VST3 | `ReBirth RB-338.vst3/Contents/MacOS/ReBirth RB-338` | 26.698.800 | `1d00654ebdc57c854621de9ba646fba8` |

Os três são **binários universais Mach-O 64-bit com 2 arquiteturas:
x86_64 e arm64**. Datas no zip: binários de 11 de outubro de 2026,
23:08–23:09; `Info.plist` de 11 de outubro de 2026, 22:10. Ou seja,
builds de cerca de 2 meses antes desta documentação.

Identidade (igual nos três `Info.plist`):

- `CFBundleName` / `CFBundleDisplayName`: `ReBirth RB-338`
- `CFBundleIdentifier`: `com.propellerhead.rebirthrb338`
- `CFBundleShortVersionString` / `CFBundleVersion`: `1.1.0`
- `CFBundleSignature`: `ReBi`
- `CFBundleExecutable`: `ReBirth RB-338`
- `NSHighResolutionCapable`: `true`
- `CFBundleIconFile`: vazio (sem ícone no bundle — ver seção 7)
- `NSHumanReadableCopyright`: vazio

## 2. O que é o 1.1.0 (não é o Reborn Rust)

O 1.1.0 é uma implementação em **C++ com JUCE 8.0.13**
(`juce_version_8_0_13`, `JUCE v8.0.13` nas strings dos três
binários). Não é o Reborn-338 (Rust, crates `orb-*`): é outro
projeto, o ReBirth clássico reimplementado sobre JUCE.

Evidências nos binários:

- Namespaces C++ próprios: `rb` (motor), `rb7` (janela/sessão/mods),
  `rb10` (MIDI import/export, devices de pattern), `rbmm` (construção
  de mods), `rbp` (preferências), `rbsa` (aplicativo standalone).
- Classes do motor: `rb::Song` (`render64`), `rb::Tb303`,
  `rb::Tr808`, `rb::Tr909`, `rb::Mix`, `rb::Pcf`, `rb::Comp`,
  `rb::Dist`, `rb::FilterVoice`, `rb::PitchedVoice`,
  `rb::EngineShared`, `rb::MidiExport`, `rb::MidiImport`,
  `rb10::PatternDev<Tb303Dev/Tr808Dev/Tr909Dev>`,
  `rb10::k303Filter`, `rb10::k808SdTone`, `rb10::k909Attack`.
- UI/sessão: `rb7::SongWin`, `rb7::ModFile`, `rb7::ModList`,
  `rb7::ModPack`, `rb7::Session`, `rb7::CompDev`, `rb7::DistDev`,
  `rb7::MixXDev`, `rb7::SmfFile`, `rbp::Prefs`,
  `rbsa::RbController`, `rbsa::RbSongWindow`, `rbsa::SystemFontLook`.
- Mods: `rbmm::Project`, `rbmm::Slot`, `rbmm::build`,
  `rbmm::fillFromFolder`, `rbmm::canUseCdKeys`, `rbmm::to44100`
  (reamostra para 44.100 Hz).
- Marcas do original: `(c)1997 Propellerhead Software, all rights
  reserved`, `ReBirth RB-338 2.0 key data`, `RB20FUL.DAT`,
  `Demo.rbs`, `Welcome to ReBirth 2.0`.
- Frameworks macOS linkados (nomes de framework nas strings):
  Accelerate, AppKit, ApplicationServices, AudioToolbox, Cocoa,
  CoreAudio, CoreAudioKit, CoreFoundation, CoreGraphics, CoreImage,
  CoreMIDI, CoreServices, CoreText, CoreVideo, DiscRecording,
  Foundation, IOKit, ImageIO, Metal, MetalKit, QuartzCore, Security,
  WebKit.

## 3. Estrutura dos bundles

Os três `Info.plist` são **idênticos**, exceto `CFBundlePackageType`
(`APPL` no standalone, `BNDL` nos plugins).

### 3.1 Standalone `ReBirth RB-338.app`

```
ReBirth RB-338.app/
  Contents/
    Info.plist            (3.361 bytes)
    PkgInfo               ("APPL????")
    MacOS/ReBirth RB-338  (27.412.288 bytes, universal)
    Resources/
      RecentFilesMenuTemplate.nib   (único arquivo; artefato JUCE do menu de recentes)
    _CodeSignature/CodeResources    (2.476 bytes)
```

### 3.2 Plugin VST2 `ReBirth RB-338.vst`

```
ReBirth RB-338.vst/
  Contents/
    Info.plist            (3.361 bytes, igual ao do .app)
    PkgInfo               ("BNDL????")
    MacOS/ReBirth RB-338  (26.389.744 bytes, universal)
    _CodeSignature/CodeResources    (2.200 bytes)
```

Sem pasta `Resources`. O wrapper é JUCE VST2
(`JuceVSTWrapper`, `VSTPluginMain`, `_VSTPluginMain`,
`pluginEntryPoint`, `Vst2::AEffect`).

### 3.3 Plugin VST3 `ReBirth RB-338.vst3`

```
ReBirth RB-338.vst3/
  Contents/
    Info.plist            (3.361 bytes, igual ao do .app)
    PkgInfo               ("BNDL????")
    MacOS/ReBirth RB-338  (26.698.800 bytes, universal)
    Resources/
      moduleinfo.json     (1.034 bytes)
    _CodeSignature/CodeResources    (2.452 bytes)
```

O wrapper é JUCE VST3 (`JuceVST3Component`,
`JuceVST3EditController`, `Steinberg::IPluginFactory`,
`GetPluginFactory`). `moduleinfo.json` (conteúdo integral):

```json
{
  "Name": "ReBirth RB-338",
  "Version": "1.1.0",
  "Factory Info": {
    "Vendor": "Propellerhead",
    "URL": "",
    "E-Mail": "",
    "Flags": { "Unicode": true, "Classes Discardable": false,
               "Component Non Discardable": false }
  },
  "Classes": [
    { "CID": "ABCDEF019182FAEB50726F7052623338",
      "Category": "Audio Module Class",
      "Name": "ReBirth RB-338", "Vendor": "Propellerhead",
      "Version": "1.1.0", "SDKVersion": "VST 3.8.0",
      "Sub Categories": ["Instrument"], "Class Flags": 2,
      "Cardinality": 2147483647, "Snapshots": [] },
    { "CID": "ABCDEF011234ABCD50726F7052623338",
      "Category": "Component Controller Class",
      "Name": "ReBirth RB-338", "Vendor": "Propellerhead",
      "Version": "1.1.0", "SDKVersion": "VST 3.8.0",
      "Sub Categories": ["Instrument"], "Class Flags": 2,
      "Cardinality": 2147483647, "Snapshots": [] }
  ]
}
```

Ou seja: VST3 SDK 3.8.0, uma classe instrumento + uma classe
controller, sem snapshots. Parâmetros de áudio expostos ao host:
símbolos `juce::AudioParameterFloat/Int/Bool/Choice` estão presentes
(304 ocorrências de `AudioParameter*` nas strings do VST3) e nomes
de parâmetros (`tune`, `cutoff`, `envmod`, `decay`, `accent`,
`level`, `tempo`) aparecem como strings. **Não verificado**: a lista
exata de parâmetros e seus IDs — isso exigiria inspecionar o
`AudioProcessor` em execução ou o código-fonte.

### 3.4 Tipos de documento (os três bundles)

`CFBundleDocumentTypes` (idêntico nos três):

| Tipo | Papel | UTI |
|---|---|---|
| ReBirth Song | Editor (Owner) | `com.propellerhead.rebirthrb338.song` |
| ReBirth Mod | Viewer (Owner) | `com.propellerhead.rebirthrb338.mod` |
| MIDI File | Viewer (Alternate) | `public.midi-audio` |

`UTExportedTypeDeclarations`:

- Song: extensão `.rbs`, OSType `TSSQ`, conforma
  `public.data`, `public.content`.
- Mod: extensão `.rbm`, OSType `RBM `, conforma `public.data`.

## 4. Formatos de arquivo

- **`.rbs` (ReBirth Song)**: formato de música. O app é `Owner` e
  editor. Há `Demo.rbs` referenciado no binário (música de
  demonstração embutida ou esperada na instalação).
- **`.rbm` (ReBirth Mod)**: formato de mod. O app é `Owner` e
  viewer; mods vivem na pasta `Mods` dentro da pasta do ReBirth
  (`ModList::scan`, `ModFile::open/parse/scanChunks`,
  `ModFile::keysFrom(Rb20Ful)`).
- **Key data 2.0 / `RB20FUL.DAT`**: o programa precisa da key data
  do CD do ReBirth RB-338 2.0. Strings: `This file holds no ReBirth
  RB-338 2.0 key data`, `Locate the ReBirth RB-338 2.0 CD image (.bin
  / .iso) or RB20FUL.DAT`, `The ReBirth CD (RB20FUL.DAT) was not
  found`, `The ReBirth CD (RB20FUL.DAT) could not be read`. O
  `RbController::firstSetup` pede o CD ou o DAT na primeira execução.
- **`.mid` / `.midi` / `.rmi`**: Standard MIDI File, import e export
  (filtros `*.mid`, `*.midi`, `*.rmi` nas strings). Ver seção 6.
- **Export de áudio**: `Export Loop as AIFF File`, `Export Loop as
  Wave File`, `Export Loop as Audio File` (`rbExportLoop`,
  `ExportPage`, `Bars left to render`, `Export audio as:`).
  Formatos de saída: AIFF e WAV. **Não verificado**: taxas de
  amostragem e profundidade de bit do export.
- **Tempo**: 20 a 500 BPM (texto de ajuda: "The range is 20 to 500
  bpm (80 to 160 is a 'normal' range of tempos)"). Mensagem de erro:
  `The MIDI file changes tempo; the song keeps … BPM throughout.`
  e `The MIDI file counts in SMPTE time; it is read at 120 BPM.`

## 5. Áudio

- Saída de áudio via JUCE `AudioDeviceManager` + CoreAudio
  (`CoreAudioIODevice`, `CoreAudioIODeviceType`,
  `AudioIODeviceCombiner`). O standalone tem o seletor de dispositivo
  de áudio do JUCE (`AudioDeviceSelectorComponent`,
  `AudioDeviceSettingsPanel` com sample rate, buffer size, entradas e
  saídas) e o `StandalonePluginHolder` (`juce::AudioProcessorPlayer`).
- Amostras de mods são reamostradas para 44.100 Hz
  (`rbmm::to44100`). **Não verificado**: a taxa interna do motor e
  as taxas/buffers oferecidos no seletor (dependem do dispositivo).
- Renderização: `rb::Song::render64` (render 64-bit), `rb::Tb303`,
  `rb::Tr808`, `rb::Tr909` com `render`. Export de loop com
  progresso (`Bars left to render`).
- Preferências de áudio (strings do diálogo de Preferences):
  `Audio Driver`, `Driver Type:`, `Play ahead: 70ms`, `Under-runs:`
  (contador), `Fast response` / `Less CPU`, `Adjust Sync: 999ms`.
  Valores exatos de buffer/latência **não verificados** (são
  rótulos de UI, não medições).
- Primeira execução: `RbController::firstSetup` mostra `Welcome to
  ReBirth 2.0` e oferece o **Benchmark Test** (`Run Benchmark
  Test...`, menu 110) para medir o desempenho do computador.
- **ReWire**: não há suporte. As únicas 2 ocorrências de `ReWire`
  nas strings são textos de alerta: `You must enable ReBirth
  channels in Cubase VST:s ReWire panel before starting ReBirth.`
  Ou seja, o programa só sabe avisar quando o ReWire não está
  configurado no Cubase; não há implementação ReWire no binário.

## 6. MIDI — inventário completo

Esta seção é o inventário das funções MIDI do 1.1.0, levantado das
strings dos três binários + do texto de ajuda embutido. As funções
de MIDI Learn, export e import existem **nos três builds**: as
strings `MIDI Control ID` (6 ocorrências), `Export MIDI as` (2),
`MidiImportPage` (440), `MidiExportPage` (1170), `Quick Setup` (6) e
`Sync to MIDI Clock` (8) aparecem em igual número no `.vst` e no
`.vst3`. No macOS usa CoreMIDI (`CoreMIDI.framework`,
`MIDIInputPortCreateWithProtocol`, `juce::MidiInput/MidiOutput`,
`MidiMessageCollector`).

### 6.1 Sync to MIDI Clock

- Menu/ação **400**: `Sync to MIDI Clock=400?103000;`.
- Ajuda embutida, seção `t32`: "When this is activated, ReBirth
  RB-338 will synchronize its playback to incoming MIDI Clock."
  "When synchronized to MIDI Clock, the tempo is determined by the
  other device or application, the tempo on the ReBirth transport
  bar is of no relevance."
- Fonte do clock: ajuste **Sync Input** nas Preferences. Texto de
  ajuda: "To decide which MIDI source to synchronize to, open the
  Preferences dialog and use the Sync Input setting." Há também o
  ajuste `Adjust Sync: 999ms` no diálogo de Preferences.
- LED de sync: "This 'LED' indicates incoming MIDI sync. It blinks
  red on the downbeat and green on all other beats. Use this as an
  indication that the master device (the one transmitting the MIDI
  Clock messages) is actually started and the MIDI setup is done
  correctly." (texto de ajuda, seção de Sync).
- Erro relacionado: `Failed opening MIDI input. No MIDI will be
  available. Please select another MIDI port or re-check your MIDI
  interface installation.`

### 6.2 Mapeamento MIDI (MIDI Learn / Quick Setup)

- Diálogo **Quick Setup** (ajuda embutida, seção `t53`): "This
  dialog is used for 'mapping' incoming MIDI Controller messages to
  controls on the ReBirth front panel, in Quick Setup mode."
- Campos do diálogo (strings): `Remote MIDI Control`,
  `MIDI Control ID:`, `Received MIDI Control ID to Learn:`.
- Regra (alerta 22 do binário): "Please make sure that each ReBirth
  knob only appears once in the dialog, and that no two knobs use
  the same MIDI Control ID." Ou seja: **um MIDI Control ID por knob,
  sem repetição**.
- Preferências de Remote MIDI Control (strings do diálogo):
  `MIDI Channel`, `Use ReBirth's Standard Mapping`,
  `Use Quick Mapping`, `Edit...`. Ou seja, há dois modos de
  mapeamento — o Standard Mapping do ReBirth e o Quick Mapping
  (editável pelo diálogo Quick Setup) — e a escolha do canal MIDI.
- **Não verificado**: a lista exata de controles mapeáveis, o
  formato em que o mapeamento é salvo (arquivo de preferências? por
  música?), e se o mapeamento vale para notas (Note On/Off) ou só
  para Control Change. O texto de ajuda fala em "MIDI Controller
  messages", e o campo é "MIDI Control ID".

### 6.3 Entradas, saídas e ajustes de MIDI

Rótulos presentes no binário (standalone e plugins):

- `MIDI Input`, `MIDI Out`, `Host MIDI input`, `MIDI Channel`,
  `Active MIDI inputs:`, `No MIDI inputs available`,
  `Audio/MIDI Settings...`, `MIDI Input` (no diálogo de
  Preferences, junto a `Input` e `Sync to MIDI Clock`).
- `Host MIDI input` aparece no binário do plugin junto a
  `Separate Outputs` / `Cascade Outputs` (modos de saída de áudio),
  `Name in the Mod` e `Current patterns` — é um rótulo de ajuste do
  plugin. **Não verificado**: a função exata desse ajuste (a
  posição nas strings sugere fonte de entrada MIDI do host no
  plugin, mas o comportamento não foi verificado sem executar).
- Erros legados sobre **OMS (Open MIDI System) 2.0** — texto
  legado, **não** função atual no macOS moderno:
  - Alerta 64: `ReBirth RB-338 requires OMS (Open MIDI System)
    version 2.0 or later. Continuing without MIDI...`
  - Alerta 65: `An error occured while initializing OMS (Open MIDI
    System). Continuing without MIDI...`
  - OMS era o sistema MIDI do Mac OS clássico (anos 90). No macOS
    atual o programa usa CoreMIDI; esses alertas são texto herdado
    do original e não descrevem o caminho de MIDI usado hoje.

### 6.4 LED indicador de MIDI recebido

- Ajuda embutida, seção `t59` ("MIDI"): "This 'LED' lights up to
  indicate incoming MIDI messages. It reacts on all MIDI messages
  except System Exclusive. Use this as a visual indication that your
  MIDI setup is done correctly."
- Ou seja: o LED (no painel de transporte, arte `12041.jpg` — ver
  seção 7) acende com **qualquer mensagem MIDI recebida, exceto
  SysEx**. É um indicador de atividade, não de clock (o LED de sync
  é outro, ver 6.1).

### 6.5 Export MIDI

- Rótulo `Export MIDI as:` e texto `Export MIDI.` (função de menu).
- Código: `rbExportMidi(RbProcessor)` (`__Z12rbExportMidiR11RbProcessor`)
  e a página de UI `MidiExportPage` (com checkboxes e campos de
  texto — `MidiExportPage` com `Check` e `TextEditor`).
- Motor: `rb::MidiExport` (`MidiExport::Rec` com `drum`, `tbOn`,
  `tbOff`, `tbVel`, `meta`, `chunk`; `MidiExport::Track` com `cc`,
  `on`, `off`, `bend`).
- Formatos de saída: `.mid` / `.midi` / `.rmi` (filtros `*.mid`,
  `*.midi`, `*.rmi` nas strings).
- **Não verificado**: o que exatamente é exportado (quais trilhas,
  se inclui automação de knobs como CC, se inclui tempo/shuffle) —
  o `MidiExport::Track` com `cc/on/off/bend` sugere notas, CCs e
  pitch bend por trilha, mas os detalhes não foram verificados.

### 6.6 Import MIDI

- Código: `rbImportMidi(Component, RbProcessor, File, ...)`
  (`__Z12rbImportMidiPN4juce9ComponentER11RbProcessorRKNS_4FileEbNSt3__18functionIFvPN2rb7SongWinEEEE`)
  e a página de UI `MidiImportPage` (com `MidiImportOptions`,
  campos numéricos).
- Motor: `rb10::MidiImport` (`plan`, `track`, `drums`, `patterns`,
  `readTrak`, `writeTrak`, `tuneKnob`, `fmtBpm`, `defaultTargets`,
  `find`, `cat`, `put32`) sobre `rb7::SmfFile` (Standard MIDI File).
- Formatos de entrada: `.mid` / `.midi` / `.rmi`.
- Comportamento com tempo (strings de erro/aviso):
  - `The MIDI file changes tempo; the song keeps … BPM throughout.`
  - `The MIDI file counts in SMPTE time; it is read at 120 BPM.`
  - `The MIDI file … BPM is outside ReBirth's 20..500 BPM; the song
    uses … BPM.`
- **Não verificado**: como as trilhas do MIDI são distribuídas
  entre 303/808/909, como os patterns são gerados, e o que
  `MidiImportOptions` oferece exatamente.

### 6.7 Teclado do computador (não é MIDI)

- Menu/ação **401**: `Program Synth from Keyboard#F=401?103010;`.
- Ajuda, seção `t33`: "When this is activated, the computer
  keyboard is used to program the synthesizer that currently has
  the focus." E: "When this is activated, the computer keyboard is
  used for selecting Patterns."
- Ou seja: o teclado do computador toca/programa o sintetizador com
  foco e troca patterns. **Não é entrada MIDI** — é um modo do
  teclado do computador, distinto das funções MIDI acima.
- A barra de foco (`Focus Bar`) move-se clicando numa seção ou com
  as setas do teclado.

### 6.8 O que NÃO existe no 1.1.0

- **Rádio**: não existe função de rádio no 1.1.0. As únicas
  ocorrências de "radio" nas strings dos três binários são
  `NSAccessibilityRadioButtonRole` (4 ocorrências: o papel de
  acessibilidade "radio button" do AppKit, elemento de UI do
  macOS). Não há rádio, streaming, nem recepção de áudio de rede.
- **ReWire**: só os dois textos de alerta sobre o painel ReWire do
  Cubase VST (ver seção 5). Sem implementação.
- **Trigger de notas por MIDI**: não há evidência nas strings de
  que notas MIDI recebidas toquem os instrumentos (o MIDI de
  entrada serve a clock sync, seção 6.1, e ao mapeamento de
  controles, seção 6.2). **Não verificado** — a confirmação
  definitiva exigiria executar o programa ou ler o fonte.

## 7. Interface clássica

### 7.1 Menus (strings com IDs, formato `rótulo=ID?mapa;`)

File (100–110):

| Item | ID | Atalho |
|---|---|---|
| New | 100 | N |
| Open... | 101 | O |
| Close | 102 | W |
| Save | 103 | S |
| Save As... | 104 | — |
| Song Information... | 105 | I |
| Export Loop as AIFF File... | 106 | — |
| Export Loop as Wave File... | 107 | — |
| Export Loop as Audio File... | 108 | — |
| Run Benchmark Test... | 110 | — |

Edit (301–323): Cut (X), Copy (C), Paste (V), Paste Replace,
Clear, Initialize Loop from Pattern Mode, Initialize Song from
Pattern Mode, Copy Touched Controls to Loop (L), Copy Touched
Controls to Song (T), Shift Pattern Left (J), Shift Pattern Right
(K), Shift Drum Left, Shift Drum Right, Transpose..., Randomize
Pattern, Randomize Accents etc. (R), Randomize Drum, Randomize
Pitches, Alter Pattern (Y), Alter Drum, Alter Pitches, Alter
Accents etc. (U), Vintage ReBirth Synth Sound.

Options/Mod/MIDI (400–404): Sync to MIDI Clock (400), Program Synth
from Keyboard (401, F), Select Mod... (403, M), Update Mod List
(404).

Help (98, 500–505): Contents (98), Go to the Propellerhead
Homepage... (500), Download ReBirth Songs... (502), Download
ReBirth Mods... (503), ReBirth Tech Info and Support... (504),
Order ReBirth Now... (505).

As janelas são `rbsa::RbSongWindow` (com `RackConstrainer`) e
`rb7::SongWin`. O painel inclui: Transport Panel (com shuffle e
Bar Display), duas TB-303, TR-808, TR-909, seções PCF, Dist
(Distortion), Comp (Compressor), Delay, Mixer (canais com fader,
pan, send, level), Master Section, Mod List / Mod Selector, Focus
Bar. Os nomes exatos das seções estão na ajuda embutida (148
seções, ver 7.2).

### 7.2 Ajuda embutida (148 seções HTML)

O binário carrega uma ajuda HTML completa embutida (seções
`t10`–`t146` e outras, 148 `<section>` contadas nas strings),
incluindo o Panel Reference de cada controle (Cutoff, Decay, Env.
Mod, Accent, Flam, Pan, Fader, Feedback, Ratio, etc.), as seções de
MIDI (t32 Sync to MIDI Clock, t33 Program Synth from Keyboard, t53
Quick Setup, t56 Transport Panel, t59 MIDI, t60 Sync), de arquivo
(t10 Export Loop as Audio File, t42 Download ReBirth Songs, t43
Download ReBirth Mods) e de mods (Mod List, Mod Selector). O texto
é o do manual original do ReBirth 2.0, com referências a Windows 95
e DirectX preservadas (ex.: "If you use DirectX under Windows 95,
you will normally be able to trim the buffer sizes down to between
40 and 90 milliseconds").

### 7.3 Como a GUI é desenhada (sem assets de imagem)

- **Não há assets de imagem nos bundles.** O único arquivo em
  `Resources` do `.app` é `RecentFilesMenuTemplate.nib`; o `.vst`
  não tem `Resources`; o `.vst3` só tem `moduleinfo.json`. Não há
  `.png`, `.jpg`, `.icns` nem `.svg` nos bundles (`CFBundleIconFile`
  vazio).
- No binário há **1** ocorrência da assinatura PNG (o spacer
  4×8 embutido em base64 no HTML da ajuda:
  `iVBORw0KGgoAAAANSUhEUgAAAAQAAAAICAIAAABRUclS...`) e 4 ocorrências
  de `<svg` (strings internas do JUCE, não assets). As 2.131
  ocorrências de bytes `FF D8 FF` são falsos positivos (sequências
  de bytes no código/dados, não JPEGs).
- A GUI é desenhada **em código**, com componentes JUCE próprios e
  um LookAndFeel próprio: `rbsa::SystemFontLook`
  (subclasse de `juce::LookAndFeel_V4`), `juce::LowLevelGraphicsSoftwareRenderer`
  / `CoreGraphics Renderer`, `juce::Component`, `juce::Graphics`.
- O binário referencia a arte original por **nomes numerados**
  (`12041.jpg — Tempo LED and MIDI-in LED`, `12057.jpg — Transport
  background`, `12060.jpg — Mixer channel background`,
  `12062.jpg — Wood side panel`, `12500.jpg — 303 panel background`,
  `12501.jpg — 303 white keys and step buttons`,
  `12505.jpg — 303 LEDs`, `12507.jpg — 303 knobs`, etc.). São os
  nomes dos bitmaps do ReBirth 2.0 original, listados como tabela
  de nomes no binário; os arquivos `.jpg` em si **não** estão no
  bundle (a arte é redesenhada em código ou embutida de outra
  forma — **não verificado** qual das duas).
- Não há nenhum sistema de skin/tema no 1.1.0: as únicas ocorrências
  de "theme" são `AppleInterfaceThemeChangedNotification` (notificação
  do macOS) e as classes `juce::LookAndFeel_V2/V3/V4`. Não há
  "skin", "modern" ou "nova" como função do programa.

## 8. URLs e menus de download

URLs presentes nos binários (strings):

| URL | Usada por |
|---|---|
| `http://www.propellerheads.se` | Go to the Propellerhead Homepage... (500) |
| `http://www.propellerheads.se/songs/` | Download ReBirth Songs... (502) |
| `http://www.propellerheads.se/mods/` | Download ReBirth Mods... (503) |
| `http://www.propellerheads.se/rbtech/` | ReBirth Tech Info and Support... (504) |
| `http://www.propellerheads.se/shop/` | Order ReBirth Now... (505) |
| `ftp.propellerheads.se` | sem caminho associado visível nas strings |

Comportamento dos menus (texto de ajuda + alertas):

- `Download ReBirth Songs...` / `Download ReBirth Mods...` abrem
  o navegador no site da Propellerhead (`/songs/` e `/mods/`).
  O site da Propellerhead (empresa encerrada; o domínio hoje não é
  mais o da Propellerhead) está morto para esse fim — os links são
  de 1997/2.0 e **não** apontam para nenhum repositório atual.
- Depois do download, o programa avisa para colocar o arquivo na
  pasta Mods: alerta 30 (`Your Internet browser will now download
  the Mod file. Make sure it's placed in your Mods folder. Then quit
  the browser.`), alerta 31 (`Make sure the Mod file (.rbm) is now
  in your Mods folder. If not, move it there.`), alerta 38 (`The Mod
  file could not be found. Please reinstall it into the Mods
  folder.`), alerta 40 (`This is a Mod file. Put in the Mods folder
  in your ReBirth folder.`).
- Se a música usa um mod ausente: alerta 28/29 (`This song was made
  using the "…" Mod that can't be found in your Mods folder.`
  com botões Cancel / Standard / Download).
- **Não verificado**: se os menus abrem o navegador do sistema ou
  um navegador interno (o binário linka WebKit, mas o caminho exato
  não foi verificado).

## 9. Diferenças entre os três builds

| Aspecto | Standalone `.app` | VST2 `.vst` | VST3 `.vst3` |
|---|---|---|---|
| Tipo | Aplicativo | Plugin VST2 | Plugin VST3 |
| Invólucro | `RbStandaloneApp`, `StandalonePluginHolder` | `JuceVSTWrapper`, `VSTPluginMain` | `JuceVST3Component`, `JuceVST3EditController`, `GetPluginFactory` |
| Entrada | `main` JUCE standalone | `VSTPluginMain` | `GetPluginFactory` |
| Áudio próprio | Sim (AudioDeviceManager, seletor de dispositivo) | Não (usa o host) | Não (usa o host) |
| Recursos | `RecentFilesMenuTemplate.nib` | nenhum | `moduleinfo.json` |
| Strings | 196.522 linhas | 190.561 linhas | 192.851 linhas |
| Strings só nele | 13.304 (vs VST3) | 10.412 (vs VST3) | 11.422 (vs app) |

O motor, a UI, a ajuda e as funções MIDI são os mesmos nos três
(as strings de MIDI Learn, export/import e sync aparecem em igual
número nos três binários; as diferenças de contagem de strings são
o código do invólucro). O VST3 é o único com `moduleinfo.json`
(SDK VST 3.8.0). O VST2 é o único com o wrapper VST2 da JUCE
(`AEffect`, `pluginEntryPoint`).

## 10. A skin moderna do Reborn-338 (pesquisa no repo)

### 10.1 O que é o `skin::svg::modern`

No Reborn-338 (Rust, `crates/orb-ui/src/skin/`, task-266,
`docs/ui_spec.md` seção 22), uma skin é um look do painel da janela
principal. Ela dá um `Layout` (tamanho do painel, controles com os
ids que todas as skins compartilham, áreas de foco, strips e hit
areas) e um renderizador (`Skin::paint`) que desenha o estado do
painel (`Frame`). Um único controller (`controller.rs`) roda toda a
entrada sobre o layout da skin corrente; a skin não tem código de
entrada — pode mover controles, adicionar alguns e não ter outros.

Há **três** skins, todas sobre o mesmo renderizador genérico SVG
(`SvgSkin`, `crates/orb-ui/src/skin/svg.rs`):

| Skin (função) | Tabela de layout | Partes | Painel | Descrição |
|---|---|---|---|---|
| `modern()` | `assets/ui/layout.tsv` (879 linhas) | `assets/ui` embutidas | 624×740 | A skin moderna do fork: unificação — a linha do sampler com o look da 707, a 909 com o look da 909, as duas 303 com o look da 303, tudo ao mesmo tempo; a linha da 808 continua a linha moderna. 5 linhas: 303-1, 303-2, 707/sampler, 808, 909 + faixa de efeitos no topo. |
| `classic()` | `assets/ui/classic.tsv` (429 linhas) | `assets/ui-classic` embutidas | 624×510 | **O painel moderno do OpenRB-338 upstream, com a marca Reborn**: o layout do upstream exatamente, sem faixa horizontal de efeitos e sem linha de sampler. |
| `classic_modern()` | `assets/ui/classic-modern.tsv` (581 linhas) | `assets/ui` (modernas) | 624×625 | O layout clássico com a nossa skin: os lugares do clássico + uma linha 707 (303-1, 303-2, 707, 808, 909), desenhada com as partes modernas. |

Detalhe importante para o pedido do Elton ("pega a skin do
openrb-338, a skin moderna"): no repo, **a skin moderna do
OpenRB-338 upstream é a `classic()`** — "the upstream OpenRB-338's
modern panel, Reborn-branded" (`svg.rs`, `settings.rs`). A
`modern()` é a skin própria do fork Reborn (a unificação, com
sampler e faixa de FX). As duas existem; qual levar para o 1.1.0 é
uma decisão do Elton (ver 10.4).

### 10.2 Do que a skin é feita (assets reutilizáveis?)

- **Partes SVG**: `assets/ui/` tem 642 arquivos `.svg` (648 entradas
  no diretório, com `README.md` e outros); `assets/ui-classic/`
  tem 257 `.svg`. São arquivos SVG comuns (vetor), com `viewBox` —
  o `PartSet` lê o retângulo e o bleed do `viewBox`
  (`crates/orb-ui/src/art.rs`, `PartSet::from_svgs`).
- **Tabelas de layout**: TSV (`layout.tsv`, `classic.tsv`,
  `classic-modern.tsv`) com colunas `id, section, kind, part, x, y,
  w, h, params`. O renderizador não conhece nenhuma parte por nome:
  tudo vem da tabela ou das regras de nomeação do conjunto
  (`assets/ui/README.md`): estado `on/off`, `rest/pressed`, `lit`,
  valores `0..n`; knob é `<part>_body` + `<part>_pointer` girado
  sobre o centro; fader é a trilha + `<família>handle`; display é
  `<prefix>0..9,<blank>`; medidor mapeia estado 0..=10 via `map=`.
- **Embutimento**: `crates/orb-ui/build.rs` embute todos os SVGs de
  `assets/ui` e `assets/ui-classic` no binário (`PARTS` /
  `PARTS_CLASSIC` em `parts_gen.rs`, via `include_bytes` por
  arquivo). O gerador de arte é o crate `orb-ui-art` (que também
  mantém as seções e o layout em passo com os testes).
- **Cores próprias do renderizador**: só o nome do mod na janela
  (cor `ink` e tamanho `font` vêm da tabela).
- **Seleção**: a skin padrão é a moderna (`app.rs`: `skin:
  crate::skin::svg::modern()`; `settings.rs`: `Theme::Modern` é o
  default). O usuário troca em **View > Classic / Classic Modern /
  Modern** (task-267; `menu.rs` linhas 2865–2867) e a escolha é
  salva em `settings.rs` (`Theme`: `Modern` / `Classic` /
  `ClassicModern`). Há crossfade entre skins (`skin::fade`, task-268)
  e modo de foco por linha (`SvgSkin::focused_skin` — o clássico,
  de bitmap, não foca; o SVG foca).
- **Teste de cobertura**: `svg.rs` tem testes que garantem que toda
  parte nomeada por uma tabela existe no seu conjunto de partes.

### 10.3 Estado real da feature `skin-nova`

- `crates/orb-ui/Cargo.toml` linha 30: `skin-nova = []` — feature
  **vazia, sem código**.
- `docs/building.md` (tabela de build flags, ~linha 793):
  `skin-nova` | the new skin | **not yet: declared, wired when the
  feature lands**.
- O CI (`ci.yml`, job `experimental`) compila e testa com
  `--features rack-modular,skin-nova,fx-dedicado,vst-host`, mas a
  flag não muda nada hoje: com todas as flags desligadas o build
  se comporta como o estável ("old rack, old skin").
- Ou seja: **a "skin nova" como feature não existe** — o que existe
  são as três skins SVG acima (`modern`, `classic`,
  `classic_modern`), que já funcionam e já são selecionáveis. A
  `skin-nova` é um lugar reservado para uma quarta skin futura, sem
  conteúdo. Não confundir: a skin moderna pedida pelo Elton já está
  no repo como `svg::classic` (upstream) / `svg::modern` (fork).

### 10.4 Avaliação honesta: levar a skin para o 1.1.0 (JUCE C++)

**O que é reutilizável:**

- Os **assets SVG** (`assets/ui/*.svg`, `assets/ui-classic/*.svg`)
  são arquivos vetoriais comuns e podem ser carregados pelo JUCE:
  o JUCE tem parser SVG (`juce::Drawable::createFromSVG`,
  `juce::SVGParser`). As tabelas TSV também são dados comuns e
  podem ser lidas por qualquer programa.
- As regras de nomeação de estados (`on/off`, `rest/pressed`,
  `lit`, `<part>_body`/`_pointer`, `<prefix><dígito>`) estão
  documentadas em `svg.rs` e em `assets/ui/README.md` — dá para
  reimplementá-las.

**O que NÃO é reutilizável:**

- O **renderizador** (`SvgSkin::paint`, `paint_control`,
  `paint_display`, `paint_mark`, `paint_mod_view`, o crossfade
  `paint_over`) é código Rust sobre egui (`egui::Ui`,
  `egui::Painter`, `TextureHandle`, `Color32`, `Image`). Teria de
  ser reescrito em C++ sobre JUCE (`juce::Graphics`,
  `juce::Drawable`, rotação de ponteiros, opacidade).
- O **modelo** que o renderizador desenha (`Panel`, `Frame`,
  `pressed`, `lit`, `hidden`, `logo_t`, `mod_name`, `splash`) é o
  modelo Rust do `orb-ui`/`orb-player` — os ids de controle
  (`tb303_1.tune`, `tr808.bd_level`, `pattern1.steps`...) são os do
  fork, não os do 1.1.0. O 1.1.0 tem seus próprios controles e sua
  própria hierarquia de componentes JUCE; ligar os dois modelos é
  trabalho de integração, não só de desenho.
- As skins do repo têm **5 linhas** (com 707/sampler e faixa de FX)
  ou o layout do upstream (624×510, sem sampler nem FX); o painel
  do 1.1.0 é o do ReBirth 2.0 clássico (duas 303, 808, 909, PCF,
  Dist, Comp, Delay, mixer, master). Os lugares dos controles não
  coincidem 1:1 — seria preciso adaptar a tabela (nova TSV) ou
  aceitar o layout do upstream.
- A skin clássica do repo (`classic`) usa partes SVG vetoriais
  redesenhadas; o 1.1.0 hoje usa sua própria arte (nomes numerados
  `.jpg` do original, redesenhada em código). Trocar a arte é trocar
  o LookAndFeel inteiro (`SystemFontLook` e os componentes
  customizados), não só as cores.

**Bloqueio principal:** o código-fonte JUCE do 1.1.0 **não está
disponível** — não está no GitHub do Elton nem nos zips (só
binários). Sem o fonte, não há como trocar a interface do 1.1.0:
binário não se reedita para trocar de skin. As opções reais são:

1. **Conseguir o fonte do 1.1.0** (o projeto C++/JUCE de onde saíram
   esses builds) e aí implementar a skin nele — trabalho de porte
   do renderizador SVG + adaptação da tabela de layout aos
   controles do 1.1.0.
2. **Aplicar a skin no Reborn-338** (onde há fonte): a skin moderna
   já existe e já é selecionável lá (`View > Classic / Modern`).
   Isso não muda o 1.1.0, mas entrega a interface pedida no produto
   do Elton.
3. **Nada a fazer no binário 1.1.0**: extrair a lista de funções,
   menus, formatos e URLs (este documento) já é o máximo que o
   binário permite — suficiente para reimplementar no Reborn, não
   para modificar o 1.1.0.

## 11. Bloqueios e itens não verificados

- **Fonte do 1.1.0 ausente**: sem o código-fonte JUCE, nenhuma
  correção ou troca de skin pode ser aplicada ao 1.1.0. Só o
  Reborn-338 (Rust, com fonte no repo) pode receber as correções.
- **Rádio**: não existe no 1.1.0 (ver 6.8). Se o Elton quiser rádio
  no Reborn, precisa dizer o que "rádio" significa para ele
  (receptor de streams? rádio interna de patterns? outra coisa) —
  não há referência no 1.1.0 para copiar.
- **Download de mods**: os menus do 1.1.0 apontam para
  `http://www.propellerheads.se/mods/` e `/songs/`, mortos. Para o
  Reborn, falta o Elton dizer qual repositório/URL tem os mods dele.
- **Não verificado a partir dos binários** (exigiria executar o
  programa ou ler o fonte): a lista exata de parâmetros VST3 e seus
  IDs; taxas/buffers do seletor de áudio e do export; o que o
  Export MIDI inclui por trilha; como o Import MIDI distribui
  trilhas e gera patterns; a função exata do ajuste `Host MIDI
  input` no plugin; se notas MIDI recebidas tocam os instrumentos;
  se os menus de download abrem o navegador do sistema ou um
  WebKit interno; como a arte numerada `.jpg` é usada pelo
  renderizador (redesenho em código vs. bitmap embutido).

## 12. Método e referências

- Arquivos: `~/workspace/user/files/ReBirth_RB-338.app_0_cxwt.zip`,
  `ReBirth_RB-338.vst_1_3gz7.zip`, `ReBirth_RB-338.vst3_2_b1sg.zip`,
  `ReBirth_RB-338_3_7e2a.zip` (reenvio do `.app`, mesmo MD5).
- Extraídos em `/tmp/rb338-check/` (e `/tmp/rb338-check4/` para o
  quarto zip). Nada foi instalado ou executado.
- Ferramentas: `unzip -l`, `plistlib` (Info.plist integral),
  `file` (Mach-O universal x86_64+arm64), `strings` (app: 196.522
  linhas; vst: 190.561; vst3: 192.851), `md5sum`, leitura direta do
  `moduleinfo.json`.
- Código do repo (skin): `crates/orb-ui/src/skin/mod.rs`,
  `crates/orb-ui/src/skin/svg.rs`, `crates/orb-ui/src/skin/table.rs`,
  `crates/orb-ui/src/art.rs`, `crates/orb-ui/build.rs`,
  `crates/orb-ui/src/app.rs`, `crates/orb-ui/src/settings.rs`,
  `crates/orb-ui/src/menu.rs`, `crates/orb-ui/Cargo.toml` (linha 30),
  `docs/building.md` (tabela de build flags),
  `assets/ui/` (642 SVG, `layout.tsv` 879 linhas),
  `assets/ui-classic/` (257 SVG, `classic.tsv` 429 linhas),
  `assets/ui/classic-modern.tsv` (581 linhas).
- Regras da casa lidas antes de escrever: `AGENTS.md` (o repo é o
  OpenRB-338; docs em `docs/*.md` são documentos de conhecimento;
  este arquivo foi criado sem commit, conforme a tarefa).
