# Inventário de skins/temas — forks diretos e indiretos do OpenRB-338

Data: 2026-12-14. Método: `gh api` — lista de forks, forks dos forks, árvores
recursivas (`git/trees?recursive=1`) do branch default de cada repo e de
branches não-default com nome de plataforma/UI, diff de arquivos visuais
(`assets/**`, `**/skin/**`, `**/*theme*`, `palette*`, imagens/fontes/CSS,
`crates/orb-ui*`) contra a árvore do merge-base com `pingw33n/OpenRB-338:main`
(SHA de blob), READMEs e metadados de licença. Conteúdo externo tratado como dado.

## Contagem

- Upstream `pingw33n/OpenRB-338`: `forks_count=53`, mas só **47 forks públicos
  listáveis** via API (6 privados/removidos, inacessíveis).
- **Indiretos: 6**, todos forks do `smldms/Acid-Recall`.
- Derivados não-fork examinados: 9 (iOpenRB-338, openrb-338-android,
  OpenRB-338-WebBuild, Orb-Bass, monovolt, 4× gitribs/OpenRB-*).
- Resultado: **41 dos 47 forks diretos são espelhos sem nenhum arquivo visual
  alterado** (ahead=0 ou commits só de áudio/código). Trabalho visual próprio
  existe em 6 forks diretos + 1 branch + os derivados deenbee/Orb-Bass e monovolt.

## Baseline — upstream pingw33n/OpenRB-338 (GPL-3.0-only)

Duas skins: **Modern** (painel SVG escalável desenhado do zero no layout/look
original: faces claras nos 303/909, seções azul-acinzentadas, cabeçalhos
coloridos por máquina, laterais de madeira) e **Classic** (arte bitmap
original do mod carregado, jogável, crossfade Modern↔Classic; View > Classic/Modern).
Arquivos: `assets/ui/` 261 SVG (+ `layout.tsv`, `classic.tsv`, `classic_1x.tsv`,
`preview/`), `crates/orb-ui/src/skin/{mod,classic,bitmaps,fade,svg,table}.rs`,
`crates/orb-ui/src/palette.rs`, `crates/orb-ui-art/` (gerador da arte, fonte
Inter sob SIL OFL 1.1), `assets/readme/{logo.webp,screenshot.png}`, `site/img/` 16.
Exceção de crédito: `assets/Standard.rbm` contém samples e os 58 JPEGs de
painel originais da Propellerhead (decisão registrada em `assets/README.md`);
a arte Classic de cada mod é dos autores dos mods.

## Quem tem skin/tema próprio

| Repo | Autor/crédito | Skin/tema | Descrição visual | Arquivos-chave | Licença |
|---|---|---|---|---|---|
| KazMace/afterbirth-km41 (direto, branch `android`) | Kaz Mace ("themes by Kaz Mace"); base pingw33n | **5 temas nomeados**: Classic, Spider, Purple Haze, Acid, Arctic (Options > Theme) | Recolorização da paleta do SVG antes de rasterizar: Spider = faces vermelhas, seções azuis, madeira preta + teia desenhada sobre 303/909/transport; Purple Haze = roxos/rosa; Acid = verdes com acento verde-limão; Arctic = azul-petróleo/gelo; Classic = arte original | `crates/orb-ui/src/theme.rs` (novo, tabelas de troca de cor), `assets/ui/{logo,panel,bg_mixer,bg_tr808,step808_*}.svg` modif., ícone Android em `crates/orb-android/android/` | GPL-3.0-only |
| smldms/Acid-Recall (direto) + 6 indiretos | smldms (créditos a pingw33n/contribuidores e Matth23d no README) | **Graphite** (interface única, sem seletor de temas) | Rack grafite escuro + verde ácido, monograma AR com seta de recall, coluna de FX permanente, sampler integrado; desenhado em código egui — nenhum asset de `assets/ui` alterado | `crates/orb-ui/src/graphite_rack.rs`, `palette.rs`, `assets/brand/acid-recall.{png,ico}`, `download-windows.svg` | GPL-3.0-only |
| lovkov-ops/ORB-338X (direto) | lovkov-ops; fork declarado de pingw33n | Sem temas nomeados; **redesenho/expansão do painel Modern** | Logo/ícone próprios com animação de abertura, rótulos na fonte Inter, linhas de LFO sob os knobs dos 303, step LEDs verde/vermelho/amarelo, novos painéis de FX; `assets/ui` cresce de 261→431 arquivos, 154 assets modificados | `assets/ui/bg_{ccomp,cho,fla,…}.svg` novos, `assets/mockup/` 19 SVG, `assets/fonts/Inter-{Medium,SemiBold}.ttf`, `assets/readme/logo.svg` | GPL-3.0-only (Inter: OFL) |
| deenbee/OpenRB-338 (direto, renomeado **OpenRB-F38**) | Danubio (commits); histórico reescrito, sem merge-base com upstream | **Acabamento configurável** + conjunto de arte alternativo | Options > Grain Tone, Desk Texture e Wood Border mudam o acabamento do painel; laterais de madeira também nos editores (piano roll, step grids, timeline, tracker ORB-TKR) | `assets/modern_ui/` 182 SVG (conjunto paralelo ao `assets/ui/` 227; só 1 SHA idêntico entre os dois), `crates/orb-ui/src/palette.rs`, logo/screenshot próprios | GPL-3.0-only |
| deenbee/Orb-Bass (derivado, VCV Rack) | deenbee | **8 painéis** por módulo (menu de contexto Panel) | Light metal/dark × knobs 303, 808 (capas vermelhas), 909 (capas escuras, ponteiro laranja), ReBirth (prata) e bar knobs; trim em cores ou madeiras original/oak/walnut/cherry/ebony; fundo plain ou grain do rack OpenRB (cor própria ou azul) | `res/` 82 arquivos (`OrbBass{,-light,-grain,-light-grain}.svg`, `res/knobs/` 32, `res/wood/` 10), `docs/themes.png`, gerador `tools/make_art.py` | GPL-3.0-only |
| dougiebz/OpenRB-338 (direto; só em branches) | dougiebz | **Skin rasterizada p/ plugin** | `main` é espelho (ahead=0); branches `plugin-main` (ahead 19) e `plugin-next` (ahead 107) trazem o painel como PNG em vez de SVG | `assets/skin/` 132 PNG nas duas branches | GPL-3.0 |
| esaaraujo-lab/Open-Reborn-338 (direto, nosso) | o dono/Muse | 3 skins: Clássico, Clássico Modern, Moderno | Ver `docs/skins.md` do repo; assets PNG por máquina e conjunto clássico separado | `assets/ui/skins/{303,707,808,909}/*.png`, `assets/ui-classic/`, `site/img/skin-*.webp` | GPL-3.0 |

## Sem skin nova, mas com trabalho de UI/plataforma

| Repo | O que é | Visual |
|---|---|---|
| dengopaiv/accessible-openrb-338 (direto, ahead 115) | Acessibilidade: leitor de tela sobre as skins Classic/Modern do upstream | Nenhum asset alterado; `crates/orb-ui/src/a11y/` (13 arquivos), `screen_reader.rs`, `assets/ui/layout.tsv` modif. GPL-3.0 |
| tocoloro/iOpenRB-338 (não-fork) | Port iPad; README credita painel/engine ao upstream, packaging ao autor | Painel upstream de snapshot antigo (sem merge-base; diff vs main é evolução do upstream), `ios/AppIcon*.png`, opção Large panel. GPL-3.0-only |
| agentr303/monovolt (não-fork) | Só a voz bass do 303 como VST3/CLAP | Painel único derivado, `crates/orb-ui/src/theme_view.rs`, `docs/img/monovolt.png`. GPL-3.0-only, copyright OpenRB-338 + MonoVolt authors |
| gitribs/OpenRB-{ModLoader,PCF,Distort,Delay} (não-fork) | Efeitos/808+909 extraídos como plugins JUCE | UI desenhada em código (`plugin/PluginEditor.cpp`), zero assets de imagem; JPEGs de painel dos mods não usados. GPL-3.0 |
| kaicherry/OpenRB-338 branch `ios` | Port iOS em branch (main = espelho) | Só ícone `ios/Assets.xcassets/.../icon.png` + código |
| Ninjathune-Human/Acid-Recall branches `feat/studio-v2`, `feat/ipad`, `web-preview` | Indireto via Acid-Recall | Herda Graphite; branches mexem em código de rack/studio, sem assets novos |
| Marcoticx/OpenRB-338-WebBuild (não-fork) | Snapshot p/ build web | Skins upstream (Modern/Classic), sem arte própria. GPL-3.0 |
| Kyoaikun/openrb-338-android (não-fork) | Esqueleto Android, 9 arquivos | Sem assets, **sem licença** |

## Nomeados na ordem, sem trabalho visual

- `peterswimm/snd-move-openrb-338`: ahead=0, espelho puro (nenhum commit próprio no branch default).
- `stevexfer/openrb-338`: 1 commit próprio — engine como firmware M-VAVE FM-1; nenhum arquivo visual.
- `skottieb` (ahead 8), `tedbdd-ai` (6), `SolidJoke/rebirth-vst` (5): commits sem arquivos visuais.
- Indiretos do Acid-Recall: `yumyo` = mesmo Graphite do smldms + branches MIDI;
  `teamgroove`/`eyona` snapshot ahead 93; `Ninjathune-Human` ahead 65;
  `welovekiteboarding`/`mwi9l` snapshots antigos (ahead 9/3, pré-Graphite completo).

## Licenças e créditos (resumo)

Todos os forks diretos/indiretos e derivados examinados são **GPL-3.0**
(metadados GitHub; READMEs declaram GPL-3.0-only), exceto
`Kyoaikun/openrb-338-android` (sem licença). Fonte Inter sob SIL OFL 1.1 onde
usada. Crédito de base em todos: pingw33n e contribuidores do OpenRB-338;
arte Classic e samples do Standard são material Propellerhead/autores de mods
(ver baseline). Temas do afterbirth-km41 creditados a Kaz Mace; Graphite a
smldms; painéis do Orb-Bass e acabamentos do OpenRB-F38 a deenbee/Danubio.

## Apêndice — todos os repos examinados

`ahead` = commits à frente do upstream (merge-base); `vis` = arquivos visuais
na árvore; `+/~` = adicionados/modificados vs merge-base (sem merge-base:
vs upstream main — inclui evolução do upstream, ler com cautela).

| Repo | Tipo | ahead | vis | +/~ visuais | Licença | Branch |
|---|---|---|---|---|---|---|
| agentr303/monovolt | derivado/não-fork | — | 376 | +5 ~39 | GPL-3.0 | main |
| deenbee/Orb-Bass | derivado/não-fork | — | 82 | +82 ~0 | GPL-3.0 | main |
| gitribs/OpenRB-Delay | derivado/não-fork | — | 0 | +0 ~0 | GPL-3.0 | main |
| gitribs/OpenRB-Distort | derivado/não-fork | — | 0 | +0 ~0 | GPL-3.0 | main |
| gitribs/OpenRB-ModLoader | derivado/não-fork | — | 0 | +0 ~0 | GPL-3.0 | main |
| gitribs/OpenRB-PCF | derivado/não-fork | — | 0 | +0 ~0 | GPL-3.0 | main |
| Kyoaikun/openrb-338-android | derivado/não-fork | — | 0 | +0 ~0 | sem licença | main |
| Marcoticx/OpenRB-338-WebBuild | derivado/não-fork | — | 413 | +0 ~20 | GPL-3.0 | main |
| tocoloro/iOpenRB-338 | derivado/não-fork | — | 258 | +52 ~180 | GPL-3.0 | main |
| 1stanbul/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| aishotthesheriff/OpenRB-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| andreaslangsays/OpenRB-338 | direto | 0 | 400 | +0 ~0 | GPL-3.0 | main |
| andrewdefries/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| Banksmyth/OpenRB-338 | direto | 0 | 400 | +0 ~0 | GPL-3.0 | main |
| bitronicdb/OpenRB-338 | direto | 0 | 375 | +0 ~0 | GPL-3.0 | main |
| bpstudio/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| deenbee/OpenRB-338 | direto | — | 510 | +212 ~59 | GPL-3.0 | main |
| dengopaiv/accessible-openrb-338 | direto | 115 | 373 | +47 ~47 | GPL-3.0 | main |
| dougiebz/OpenRB-338 | direto | 0 | 296 | +0 ~0 | GPL-3.0 | main |
| esaaraujo-lab/Open-Reborn-338 | direto | 468 | 1194 | +802 ~194 | GPL-3.0 | main |
| federunix/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| Ffiiinnnn/OpenRB-338 | direto | 0 | 375 | +0 ~0 | GPL-3.0 | main |
| FIN-DSP/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| gaolivaresm/openrb-338 | direto | 0 | 407 | +0 ~0 | GPL-3.0 | main |
| ghstcoder47/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| JavierBaal/OpenRB-338 | direto | 0 | 387 | +0 ~0 | GPL-3.0 | main |
| jochenrieger/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| JohnnyRehab/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| kaicherry/OpenRB-338 | direto | 0 | 296 | +0 ~0 | GPL-3.0 | main |
| KazMace/afterbirth-km41 | direto | 8 | 266 | +14 ~34 | GPL-3.0 | android |
| lo2/OpenRB-338 | direto | 0 | 420 | +0 ~0 | GPL-3.0 | main |
| lovkov-ops/ORB-338X | direto | 198 | 565 | +336 ~197 | GPL-3.0 | main |
| luisan00/openrb-338 | direto | 0 | 420 | +0 ~0 | GPL-3.0 | main |
| mkadlec712/OpenRB-338 | direto | 0 | 295 | +0 ~0 | GPL-3.0 | main |
| Morgazmo/OpenRB-338 | direto | 0 | 405 | +0 ~0 | GPL-3.0 | main |
| Morkin23/OpenRB-338 | direto | 0 | 408 | +0 ~0 | GPL-3.0 | main |
| MrPhipps/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| NicolasChoukroun/OpenRB-338 | direto | 0 | 420 | +0 ~0 | GPL-3.0 | main |
| peterswimm/snd-move-openrb-338 | direto | 0 | 410 | +0 ~0 | GPL-3.0 | main |
| philoSurfer/OpenRB-338 | direto | 0 | 296 | +0 ~0 | GPL-3.0 | main |
| pncrs/OpenRB-338 | direto | 0 | 405 | +0 ~0 | GPL-3.0 | main |
| renewid/openrb_on_steroids | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| Schnatze/OpenRB-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| skottieb/OpenRB-338 | direto | 8 | 407 | +0 ~0 | GPL-3.0 | main |
| smldms/Acid-Recall | direto | 100 | 290 | +37 ~21 | GPL-3.0 | main |
| SolidJoke/rebirth-vst | direto | 5 | 253 | +0 ~0 | GPL-3.0 | main |
| soundsreal/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| ss-iptv/OpenRB-338 | direto | 0 | 407 | +0 ~0 | GPL-3.0 | main |
| stevexfer/openrb-338 | direto | 1 | 245 | +0 ~0 | GPL-3.0 | main |
| striddan/OpenRB-338 | direto | 0 | 371 | +0 ~0 | GPL-3.0 | main |
| tedbdd-ai/OpenRB-338 | direto | 6 | 296 | +0 ~0 | GPL-3.0 | main |
| TheAnimalsLab/OpenRB-338 | direto | 0 | 405 | +0 ~0 | GPL-3.0 | main |
| TheKikGen/OpenRB-338 | direto | 0 | 297 | +0 ~0 | GPL-3.0 | main |
| twysto/OpenRB-338 | direto | 0 | 371 | +0 ~0 | GPL-3.0 | main |
| xerydian/openrb-338 | direto | 0 | 253 | +0 ~0 | GPL-3.0 | main |
| yretamalg/OpenRB-338 | direto | 0 | 405 | +0 ~0 | GPL-3.0 | main |
| eyona/Acid-Recall | indireto (via smldms/Acid-Recall) | 93 | 289 | +36 ~21 | GPL-3.0 | main |
| mwi9l/Acid-Recall | indireto (via smldms/Acid-Recall) | 3 | 255 | +2 ~0 | GPL-3.0 | main |
| Ninjathune-Human/Acid-Recall | indireto (via smldms/Acid-Recall) | 65 | 284 | +31 ~20 | GPL-3.0 | feat/ipad |
| teamgroove/Acid-Recall | indireto (via smldms/Acid-Recall) | 93 | 289 | +36 ~21 | GPL-3.0 | main |
| welovekiteboarding/Acid-Recall | indireto (via smldms/Acid-Recall) | 9 | 255 | +2 ~0 | GPL-3.0 | main |
| yumyo/Acid-Recall | indireto (via smldms/Acid-Recall) | 100 | 290 | +37 ~21 | GPL-3.0 | main |