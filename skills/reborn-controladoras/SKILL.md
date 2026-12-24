---
name: reborn-controladoras
description: "Suporte a todas as controladoras do mercado, antigas e novas, sem mexer no programa: mapas JSON hospedados no GitHub, o app reconhece o dispositivo acoplado pelo nome da porta e baixa só o mapa certo. Ordem do dono 11/12/2026 21:44 (+ fontes ampliadas 21:46). Vale para Reborn 338 e…"
---

# Biblioteca de controladoras MIDI — Reborn 338

Suporte a todas as controladoras do mercado, antigas e novas, sem
mexer no programa: mapas JSON hospedados no GitHub, o app reconhece
o dispositivo acoplado pelo nome da porta e baixa só o mapa certo.
Ordem do dono 11/12/2026 21:44 (+ fontes ampliadas 21:46). Vale
para Reborn 338 e Open-Reborn-338 (mesma pasta `controllers/`).
Doc canônica do repo: `docs/controllers.md`. Skills irmãs:
`reborn-midi` (MIDI ao vivo/Learn/Standard Mapping),
`reborn-dj-live` (histórico do modo DJ — NÃO é o desenho atual:
sem modo DJ nem parecido), `skill-master-desenvolvimento`.

## Arquitetura

- **Formato** (`reborn-controller-map` v1): um JSON por dispositivo
  em `controllers/maps/<id>.json` — identificação (fabricante,
  modelo, `port_patterns`, VID/PID quando conhecido, `any_channel`
  para canal configurável), fonte com crédito/licença/confiança,
  controles (tipo físico, mensagem MIDI, comportamento
  absoluto/relativo/momentary/toggle, soft takeover, alvo, LED).
- **Arquivo master** `controllers/index.json`
  (`reborn-controller-index` v1): lista dispositivos + arquivo +
  SHA-256 de cada mapa. Gerado por
  `tools/controllers/build_index.py`, nunca editado à mão.
- **Código** `crates/orb-controllers` (sem dependência de engine):
  parse/validação, `identify` (padrão mais longo vence; empate
  determinístico: `match.priority` explícita → confiança
  verified>community>unverified → menor id, nunca ordem do
  índice; padrão só-de-marca/família fora dos genéricos é recusado
  na validação — desconhecido de marca conhecida cai no genérico),
  `MapRuntime` (mensagem → `ControllerAction`, soft takeover com
  re-arme, jog relativo, LED), feature `fetch` (download do índice
  com fallback Open-Reborn-338, cache offline, hash verificado
  antes de aplicar). Desconhecido = caminho genérico (notas ao vivo
  + Learn), nunca erro.
- **Alvos** (`FUNCTIONS`): vocabulário estável
  transport/tempo/shuffle/instance/instrument/pattern/mixer/fx/
  loop/live_notes/live_transpose_latch/macro/live_bend/live_mod/
  live_sustain/jog, com
  instance a/b/focused/both e instrument 303-1/303-2/808/909/707/
  focused. Controle sem alvo = hardware conhecido disponível para
  Learn. DJ-only (cue/crossfader/sync) fica SEM vínculo — sem modo
  DJ. Função nova é compatível; renomear não é.
- **Camada modifier (segunda página)**: controle com
  `"modifier": "<nome>"` só age enquanto um botão
  `"sets_modifier": "<nome>"` está segurado (momentary) ou ligado
  (toggle); na mesma mensagem, a camada ativa substitui a página
  primária (nunca vínculo duplo). Setter sem alvo/camada própria;
  validação recusa camada sem setter. Aditivo no v1: mapa antigo
  lê igual; app antigo recusa mapa com camada e cai no genérico.
- **Mapa ideal BCD3000 do Reborn** (`behringer-bcd3000-reborn`,
  o dono 11/12 22:59): lado = instância (A esquerda, B direita),
  EQ = instrumento focado (HIGH cutoff/MID resonance/LOW decay),
  GAIN = volume da instância, fader = nível do focado, PITCH =
  tempo da instância, BEND = nudge, hotcue = pattern 1–3,
  SYNC/CUE ciclam o instrumento do lado com LED, FX do centro =
  FX do focado, crossfader livre p/ Learn, KEY segura a página 2
  (linha 707, shuffle, pattern 4–6, banco, transpose latch,
  macros). Mensagens da tabela do manual; desenho nosso.
  Reconhecimento pelo nome próprio; porta padrão fica no manual.
- **Integração**: tradução `ControllerAction` → comandos é do
  roteamento do app (standalone + Live PA, paridade), junto da
  entrada MIDI ciente da fonte (identidade por porta — sem isso,
  mapa por dispositivo não é seguro), Learn e soft takeover.
  Plugin recebe MIDI do host da DAW: mapa só onde couber.

## Fontes, licenças, confiança

- **Mixxx** (`res/controllers/*.midi.xml`, 144 presets): dado de
  mapeamento convertido por `tools/controllers/convert_mixxx.py`;
  GPL-2.0-or-later → projeto GPL-3.0-only; crédito do preset/autor
  em cada mapa; NENHUM JavaScript copiado — controle script-binding
  sem função conhecida pelo dado fica sem vínculo. Deck 1/2 =
  instância A/B, 3/4 = focused. Confiança: `community`.
- **Fabricantes**: manuais e MIDI implementation charts = dado com
  crédito, `verified`. PDF passa pela fila de conversão
  (`tools/pdf-to-md/convert.py`) antes de ler — regra de ouro.
- **Comunidades** (DJ TechTools etc.): crédito, `community`.
- **Fóruns** (Reddit, produção/DJ): crédito, `unverified` até
  passar pelo schema/conversor + conferência de consistência
  (canais/números plausíveis, sem conflito interno) — e continua
  marcado até confirmação.
- **Wikipedia**: cobertura/lista de modelos antigos e novos para
  conferir lacunas, não fonte de mapa.
- BCD3000/BCD2000: tabela do manual do fabricante
  (`tools/controllers/make_bcd_maps.py`), controladoras de mercado
  como as outras; configuração pessoal do dono NUNCA entra em repo.
  Templates genéricos keyboard/pads no mesmo script.

## Adicionar uma controladora (sem mexer no programa)

1. Achar o mapa numa fonte acima; respeitar licença, creditar.
2. Escrever/converter `controllers/maps/<fabricante>-<modelo>.json`.
3. `python3 tools/controllers/validate.py controllers` (schema +
   consistência; espelho da validação Rust).
4. `python3 tools/controllers/build_index.py controllers`.
5. Commit mapa + índice. App instalado reconhece no próximo refresh
   do índice.

## Estado e fases

- Lote inicial (branch `controllers-biblioteca`): **203 dispositivos,
  19.311 controles, 3.582 vinculados** (resto conhecido sem
  vínculo/Learn, maioria script-binding do Mixxx): Mixxx 139 +
  Ardour 43 (`convert_ardour.py`, GPL-2.0+, teclados/superfícies) +
  open-audiovisual 17 (`convert_openav.py`, MIT, 9 unverified) +
  BCD3000/2000 manual + 2 genéricos. VID/PID enriquecido de
  `usb.ids` só com match exato (`enrich_usb.py`/`usb_ids.py`).
  Presets só-JS do Mixxx (BCR2000, DDM4000) não convertem — precisam
  de manual/fórum. Formato v1 não expressa program change/SysEx
  (131 bindings do Ardour pulados) — extensão candidata.
- Fases seguintes da biblioteca massiva: teclados/superfícies que o
  Mixxx não cobre (manuais/fóruns), VID/PID completos, promoção de
  confiança com teste em hardware, integração no roteamento
  (standalone/Live PA) quando a frente do Live PA fechar a entrada
  ciente da fonte, versão em inglês no Open-Reborn-338 pela frente
  do fork.
- Testes: `cargo test -p orb-controllers --features fetch`
  (schema/conversor sobre a biblioteca real, reconhecimento,
  download local mock + cache offline, desconhecido genérico, mapa
  aplicado com MIDI sintético, soft takeover). Hardware real é o
  teste do dono.

## Revisão P0→P2 × apps e controladoras no plugin (11/12 23:13)

Matriz auditada no código (plugin P2 `10ef85e`, Live PA
`live-pa-performance-classica`, biblioteca `57c2f38`):
P0+P1 iguais de verdade em plugin/standalone/Live PA (mesmo núcleo
`orb-player`); standalone/Live vão além (707 canal 5, PC, fontes).
Web: sem Web MIDI, declarado. Lacunas: smoothing só no Learn do
plugin (~5 ms), standalone/Live sem smoothing; macros CC41–48 em
nenhum app (no remoto são parâmetros 808 do Standard Mapping);
Learn do plugin só knobs/faders (sem botões/transporte/mode/
bitcrusher/reverb pela UI); PC diverge (plugin 0–31 canais 1–5,
standalone/Live 32–63 pattern + 0–9 foco/instrumento); biblioteca
de mapas ainda NÃO ligada a nenhum app (crate isolada).

**Plugin: reconhecimento automático é impossível** — VST3 Event
não carrega origem/dispositivo (só busIndex/canal/payload; CC vira
parameter change via IMidiMapping); IPlugInterfaceSupport/
IMidiMapping2 não dão identidade; UMP/MIDI 2.0 fora do SDK e sem
identidade de dispositivo ao plugin; CLAP idem. Desenho final:
mesmo formato v1 + mesma crate; **seleção manual do mapa no
editor** (lista do índice, download/cache na thread do editor),
mapa compilado em tabela RT (MapRuntime::feed aloca — não usar
cru na thread de áudio), um só Pickup (o do Learn do P2) para
mapa e Learn, Learn como override (Learn > mapa > Standard/
aliases, canal exato), persistência no estado (id+sha+JSON
embutido), ações sem equivalente no plugin (transporte/tempo/
load/loop/jog/instância a-b) listadas na UI como sem função.
Vocabulário atual alcança só ~22/250 parâmetros: falta registro
canônico nome→SPECS para knob nomeado entrar em mapa. LED:
possível (nota já sai; CC exige MIDI_OUTPUT=MidiCCs), mas o bus
único de saída já carrega "Enviar notas" e o Ableton pode
descartar CC de saída de VST3 — verificar no Ableton do dono.

## Biblioteca ligada nos apps + scanner/gerador (11/12 23:20–23:43, branch `controllers-apps`)

Implementado sobre main `cf2c0de` (mapa BCD ideal já dentro):
registro canônico `orb-controllers::targets` (knob nomeado
cutoff/resonance/vozes/FX/707/bitcrusher/reverb alcançável;
cobertura: todo target vinculado dos 205 mapas resolve, teste);
tabela compilada RT `compiled.rs` (sem alocação, página 2,
pickup cruzamento/salto = mesmo mecanismo do Learn P2);
roteamento compartilhado `orb-player::controllers` (smoothing
~5 ms agora também standalone/Live; `InstanceMaps` = Live PA
mapa por fonte/instância, A/B caem na instância certa).
Standalone: reconhecimento por nome de porta, download GitHub
hash+cache em thread, desconhecido→genérico/Learn, precedência
Learn > mapa > Standard, status na janela MIDI. Plugin:
seleção manual Options > Controladora (lista buscável),
download/cache na thread do editor, estado id+sha+JSON
embutido (reabre offline), sem-função listado, LED não enviado
(não brigar com Enviar notas). Scanner/gerador
(`orb-controllers::generate` + janela): varre portas, identifica
no índice, teste guiado controle a controle; desconhecido ou
problema → gerador guiado (mover cada controle) produz mapa v1
validado, salvo no perfil/instância, exportado p/ cache,
importável; nada é enviado (oferecer à biblioteca é do usuário).
707 sem filtro/rack dedicado: EQ página 2 varre PCF master
(declarado). PC divergente e macros seguem follow-up nomeado.

**Correção pós-revisor (12/12, sobre `27abba1` P2+Live PA):**
smoothing real (`apply` enfileira, tick dt real frame/bloco;
teste pelo caminho público), pickup semeado do snapshot na
carga/troca + refresh por frame/bloco (painel/automação
re-arma; pickup esperando reivindica, sem queda no Standard;
refresh NÃO re-arma no glide do smoothing — só fora do casco
dos valores enviados desde o engajamento ou afastando com o
knob parado, correção 12/12 03:42),
lista sem-função exibida na janela do plugin, teste guiado
tolerante a sweep (repetições ignoradas, gerador idem),
precedência Learn > mapa completa (standalone/Live
fonte+canal+CC/nota + Learn armado; plugin Learn P2 antes do
mapa), Load/Studio ligados ou declarados na UI, captura do
gerador no plugin em anel fixo sem alocação RT, `loop.toggle`
alterna do estado real. Lição E-MIDI-04: declarado ≠ ligado —
função anunciada exige chamador no caminho real + teste
público.

## Diálogo Controladora — item 6 (13/12, branch `dialogo-controladora`, `beccc29` sobre main `c230fe6`)

Janela única (`orb-ui::controller_window`, standalone/Live PA/plugin)
com paleta clara própria (creme do Live PA) em todos os apps —
cabeçalho próprio sem title bar escura do egui; todo par
texto/fundo ≥4,5:1 medido (pior 5,52:1; selo 7,99:1), teste
unitário WCAG. Linha inteira clicável (48 px), seleção por
borda+fill+marcador (nunca só cor), selo "casou com seu
dispositivo" no mapa que casa com dispositivo conectado
(pré-selecionado; plugin nunca mostra — host esconde identidade;
web declara sem portas), contadores (dispositivos; "X de Y
mapas" nomeando o teto de 40), crédito/licença/confiança em
cada linha e no painel de detalhe — ações uma vez só no detalhe,
sem botão repetido; duplo clique usa o mapa; linhas rolam em
área própria (280 px) para o detalhe ficar alcançável. Índice
ganhou campos aditivos `source_name`/`license`/`credit`
(`build_index.py` regenera; índice antigo ainda parseia; IDs/
hashes/mapas intactos, 205). Lições do uso real no Linux/Xvfb:
subtítulo longo quebrava e invadia a linha seguinte (agora uma
linha com reticências; completo no detalhe); detalhe após 40
linhas era inalcançável; janela não crescia após carregar o
índice (`default_height` 760). Selo sem screenshot: VM sem ALSA
(`/dev/snd` ausente) — coberto por teste `matched_ids`; hardware
real é teste do dono. Quota de disco da VM estourou várias
vezes com frentes paralelas: liberados caches/staging
regeneráveis próprios (pip/mesa, `.stage-gh-split`,
`.stage-gh-commit`, registry/src+cache, node_modules do
remotion, toolchain nightly genérica) — reinstalar/baixar de
novo quando precisar; espelho Drive/GitHub da skill pendente
por quota. Sem merge/deploy/release (aguarda revisor/QC).

## Relacionadas

- `reborn-midi` — MIDI.
- `mixxx-controlling` — controle no Mixxx.
- `reborn-dj-live` — Live PA.

## Best patch + BCD padrão + pickup escalonado (16/12)

- Reconhecimento BCD3000/BCD2000 cai no patch Reborn completo
  (94 controles, 93 vinculados, KEY setter página 2), não no mapa
  manual de 55/47 — era por isso que só ~50 ações apareciam.
  Crossfader=env mod 303 focada, phones=accent; página 2 FX
  completa a fileira 303 (tune/env/accent/waveform), sem macros
  mortas. Mapas manuais seguem selecionáveis.
- `tools/controllers/best_patch.py`: teclados/pads/superfícies e
  superfícies de knobs mantêm vínculos curados; duplicados
  `fx.data` de conversor e unbound são preenchidos em ordem
  física determinística — fileiras completas das duas 303
  primeiro, tempo/shuffle/master, mixer, vozes, FX dedicado/
  master, studio; botões/pads transporte/foco/patterns/toggles.
  Labels DJ e placeholders de script ficam Learn. Biblioteca
  206 mapas, 10.664/19.553 vinculados, idempotente.
- Pickup escalonado (compiled + MapRuntime): knob absoluto fora
  da posição do software move na hora proporcional aos ranges
  restantes, sem salto, converge ao cruzar — knob 303 estacionado
  não fica mudo. Refresh distingue glide próprio de edição painel.

## Plugin singles: mapa ouve canal original (18/12)

- Auditoria plugins: rack ok (seleção manual, VST3 sem identidade,
  mapa embutido no estado, restaura offline), mas nos singles o
  mapa estava morto: `single_message` reescrevia o canal para a
  seção da máquina (omni) ou descartava canais de outras seções
  antes de `controller_message`; bindings são canal-exatos.
  Captura do scanner sofria a mesma reescrita.
- Correção: captura+mapa em `message()` após Learn/preview/
  module-single, antes de `single_message`; "focused" no single
  é `single_channel`, não a fileira do painel (303-1 sempre).
  Precedência Learn > mapa > Standard intacta.
- Lição: teste de controladora no plugin precisa cobrir single,
  não só rack; âncora de edição duplicada (`previewing()`) já
  inseriu bloco na função errada — revisor pegou.

## Windows sem MIDI de terceiros (18/12)

- Causa: porta escolhida ausente/renomeada (nome salvo no Mac) ou
  nenhuma porta caía para a porta virtual; WinMM não tem virtual →
  banner mandando instalar loopMIDI com a controladora plugada e
  sem abrir. Idem clock master sem saída escolhida.
- Correção (`fix-midi-windows-sem-terceiros`): no Windows, escolhida
  ausente abre todas as portas reais; sem porta aguarda rescan;
  virtual só Mac/Linux; clock master espera saída real escolhida e
  reabre no rescan. Mac/Linux: "Só:" explícito continua explícito.
- Portas duplicadas (comum no Windows): abrir por índice de
  enumeração (buracos preservados), rótulo único sem colidir com
  nome cru; standalone + Live PA. "Só: X" isola a primeira.
