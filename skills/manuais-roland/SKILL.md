---
name: manuais-roland
description: "Referência viva para corrigir o motor e as máquinas do Reborn a partir dos manuais originais da Roland (hardware TR-909/TR-808/TB-303 e plugins Roland Cloud). Comparar cada função com o código do repo e aplicar as correções priorizadas. Análise do 909 em…"
---

# Manuais Roland — hardware + plugins Roland Cloud — Reborn 338

Referência viva para corrigir o motor e as máquinas do Reborn a partir dos
manuais originais da Roland (hardware TR-909/TR-808/TB-303 e plugins Roland
Cloud). Comparar cada função com o código do repo e aplicar as correções
priorizadas. Análise do 909 em
`~/workspace/research_notes/tr-909-manual-sampler/tr-909-aplicado-sampler.md`;
spec da migração `.RBS`→MIDI em
`~/workspace/src/OpenRB-338/memory/rbs-para-midi-ableton.md`.

## 0. Enquadramento (ordem do dono, 06/12/2026)

- **O ReBirth é uma aplicação DEPRECADA** (Propellerhead RB-338, 1997) —
  referência histórica morta, não produto vivo para copiar. **O OpenRB-338
  é a continuação open-source** dele (projeto ABERTO, `esaaraujo-lab/Reborn-338`).
- **Os manuais são a referência viva** (hardware Roland + plugins Roland
  Cloud): **citar e referenciar, NÃO reproduzir** os manuais. O programa
  original (`Rebirth.exe`/`ReBirth.dll`) nunca entra no git (copyright) —
  vive só na máquina do usuário; o que se sabe do motor está em `docs/`.
- **A conversão `.RBS`→MIDI é a migração para fora do app deprecado**: as
  músicas saem do `.rbs` e passam a viver como MIDI por instrumento no
  Ableton, tocadas pelos VSTs separados. O `.rbs` **grava performance ao
  vivo** (tracks TRAK com timestamps — ver §6), não só patterns estáticos.

## Quando usar

- Para corrigir o comportamento de uma máquina (303, 808, 909, sampler)
  contra o original documentado — ler a tabela da máquina antes de mexer
  no motor (`crates/orb-engine/src/`).
- Para comparar um parâmetro ou função dos plugins Roland Cloud com o
  nosso código — ver §5 e a lista de material do dono (§7).
- Para converter `.rbs` em MIDI — ver §6 e a spec completa.

## 1. Fontes (todas convertidas para .md antes de ler — Regra de Ouro)

Conversor: `~/workspace/tools/pdf-to-md/convert.py` (usar o venv do
conversor: `./venv/bin/python convert.py convert <arquivo-da-fila> --out`;
o `process` com o python do sistema falha). `.md` em
`~/workspace/tools/pdf-to-md/converted/`.

| Fonte | .md convertido |
|---|---|
| TR-909 Owner's Manual (Roland, 1983) | `tr-909-owners-manual.md` |
| TR-909 Service Notes 1ª ed. (15/06/1984) | `tr-909-service-notes.md` |
| TR-909 análise de circuito (Gazillion, 20/09/2026) | `tr-909-gazillion.md` |
| TR-909 tabela por voz (Tapechild) | `tr-909-tapechild.md` |
| TB-303 accent sweep (Robin Whittle, 1999) | `tb-303-whittle-accent.md` |
| TB-303 Software Bass Line — manual do plugin | `tb-303-roland-manual.md` |
| TR-808 hardware — Service Notes 1ª ed. (1981) + Owner's Manual (1980, via transcrição Simonklee) + Gazillion + Werner (BD/cymbal) + Tonalux + Tapechild | `tr-808-service-notes-txt.md`, `tr-808-simonklee-panel.md`, `tr-808-gazillion.md`, `tr-808-werner-cymbal.md`, `tr-808-tonalux-hihat.md`, `tr-808-tonalux-bassdrum.md`, `tr-808-tapechild-analog.md`, `tr-808-tapechild-808-vs-909.md` |
| TB-303 hardware — Owner's Manual (1981) + Service Notes 1ª ed. (1982, 403 no conversor — lidas por fetch) + Whittle (accent/slide) + Stinchcombe (diode ladder) + Tools on Tap + Rephlex + Apparat | `tb-303-owners-manual.md`, `tb-303-whittle-accent.md`, `tb-303-whittle-slide.md`, `tb-303-stinchcombe-diode2.md`, `tb-303-timothy-diode.md`, `tb-303-rephlex.md`, `tb-303-apparat.md` |
| TR-808 Software — manual do plugin (2018) | `tr-808-software-manual.md` |
| TR-909 Software — manual do plugin (2018) | `tr-909-software-manual.md` |

## 2. TR-909 — tabela canônica (hardware)

| Voz | Fonte | Controles | Accent por voz | Flam |
|---|---|---|---|---|
| Bass Drum | analógico | Level, Tune, Attack, Decay | sim | sim |
| Snare Drum | analógico | Level, Tune, Tone, Snappy | sim | sim |
| Low/Mid/Hi Tom | analógico | Level, Tune, Decay (cada) | sim | sim |
| Rim Shot | analógico | Level | só Total | não |
| Hand Clap | analógico | Level | só Total | não |
| Closed Hi-Hat | sample 6-bit | Level (compartilhado), CH Decay | sim | não |
| Open Hi-Hat | sample 6-bit | Level (compartilhado), OH Decay | só Total | não |
| Crash | sample 6-bit | Level, Tune | só Total | não |
| Ride | sample 6-bit | Level, Tune | só Total | não |

- **Retrigger = restart:** TRIG é pulso 5 V/2 ms que zera contadores
  (digitais) e descarrega o VCO-1 travando a fase (analógicas) — o som
  recomeça do zero.
- **Accent — dois tipos:** Total (por passo, todas as vozes, com knob de
  intensidade) + por voz (só BD, SD, LT, MT, HT, CH). Accent **alonga o
  decay** junto com o ganho (manda tensão aos envelopes) — não é só
  volume. Passo tem 3 estados: apagado / fraco / forte (accent).
- **Flam:** só nas 5 vozes (BD/SD/toms), 8 intervalos, tempo **absoluto**
  (não escala com BPM), checado no tick sem shuffle. Primeiro hit no
  passo, segundo depois.
- **Choke CH→OH — uma voz só:** dividem o mesmo ROM e contadores; qualquer
  TRIG reinicia a voz — o CH corta o OH. Level compartilhado, decays
  separados.
- **TUNE do kick:** tempo de decay de um pitch sweep descendente
  (~30–120 ms), não pitch base. ATTACK = nível de click. Nas vozes
  sampleadas, TUNE = taxa de leitura do ROM (pitch + duração juntos).
- **Pattern/song:** troca de pattern só no início do próximo compasso
  (Manual p. 14); Track Play encadeia patterns (até 896 compassos/banco).
- **MIDI original:** mapa 35–51 (BD 35/36, RS 37, SD 38/40, CP 39, LT
  41/43, CH 42/44, MT 45/47, OH 46, HT 48/50, CC 49, RC 51; resto
  ignorado; duplicatas = tecla preta/branca). Receber: Note On = trigger
  (velocity NÃO vira volume nem accent; Note Off e vel 0 ignorados).
  Transmitir: velocity 64 (normal) / 96 (accented) — só 2 velocidades.
  Ao ligar: receber Omni, transmitir canal 11.
- **O manual NÃO dá:** tabela numérica de decay/accent em dB, nem os 8
  intervalos de flam em ms — são decisão de implementação (medir num 909
  real ou emulação de referência).

**No nosso código:** motor 909 em `crates/orb-engine/src/tr909.rs`
(KV_LT 1,2 / KV_MT 1,1 / KV_HT 1,4 / C_CP 2,3; tabela DT em
`tables::tr909_decay`, `dt()`; `simple()`/`pitched()`; `live_note_on`).
Choke CH→OH existe no 909 (multiplicador do OH em 0,996 quando o CH
toca). O sampler usa o motor de passos do 909 — ver §4.

## 3. TB-303 — o filtro NÃO é o do hardware; o accent não tem memória

Análise completa em `research_notes/tr-808-tb-303-analise/tb-303.md`.
Enquadramento: o motor é clone bit-exato do **ReBirth 2.01**, não do
hardware — cada divergência abaixo é decisão do dono (manter =
fidelidade ao ReBirth; corrigir = fidelidade ao 303), nunca correção
automática. As duas estruturais estão **travadas pelo corpus**.

**VCF — a maior divergência:** hardware = ladder de diodos de 4 polos
(sem buffers entre estágios; polos espalhados ~25:1; H(s) =
1/(s⁴+6,727s³+14,142s²+9,514s+1); capacitor do topo metade dos outros,
C18 0,18 µF vs 0,33 µF; HP de ~150 Hz no feedback; limiar de oscilação
k = 17, knob para em 17) — **um 303 de fábrica nunca auto-oscila**; ~14
dB caem na primeira oitava acima do cutoff (o "18 dB" é aproximação);
pico ressonante em ~8 Hz reforça os graves. Motor = passa-baixas
ressonante de **2 polos** + pré-filtro de 1 polo + DC blocker, tabela
FILT 8×1024×4 (`tb303.rs`, `tb303_filter()`), sem HP no feedback, sem
pico de 8 Hz, sem teto k = 17. Caminho honesto para um "modo hardware":
modelo Stinchcombe/Open303, não ladder de Moog.

**Accent — dois envelopes + varredura com memória:** VEG (volume, decay
fixo longo) e MEG (filtro, 200 ms–2 s pelo Decay; **~200 ms fixos** no
accent). Na nota acentuada o MEG soma ao VCA (rede 47 kΩ + 0,033 µF) e
ao filtro via **Accent Sweep Circuit** (diodo + 47 kΩ + pot 100 kΩ +
capacitor **1 µF**; carga ~147 ms, descarga ~100 ms; o pot é a segunda
seção do pot de Resonance). Curva suave ("Wow"), e **acentos repetidos
sobem mais alto** (o capacitor não descarrega entre eles). Motor: accent
usa decay fixo curto (`ACC_DECAY` 0,99969) e soma ao ganho e ao cutoff —
a estrutura existe, mas o `acc_env` é one-pole por bloco **sem memória
entre notas: não empilha**. Env Mod nunca zera (`em = envmod*0,00299 +
0,08`) — confere com o hardware. **Um envelope só no motor:** não há
VEG nem contribuição do MEG ao VCA — o fim das notas, sobretudo
acentuadas, morre mais cedo que no hardware. (Caveat: VEG do hardware
tem fontes em desacordo, ~3–4 s Whittle vs 1230 ms Open303 — não
escolher sem medir.)

**VCO:** serra por tiristor (curva-S, harmônicos pares) e quadrada
derivada por waveshaper — duty **~71% (65 Hz) → ~45% (660 Hz)**
dependente da nota. Motor: serra linear, quadrada com limiar fixo
(`SQ_THRESH` 0,0457 → duty fixo ≈ 47,7%). TUNE: hardware ±500 cents
(publicado) / ±700 cents (serviço); motor ±12 semitonos.

**Slide:** gate alto 3,5/6 pulsos (**58,3%** de duty); o slide do passo
N age no passo N+1 (sem re-disparo, sem antecipação); glide exponencial
τ ≈ 12 ms (~60 ms para assentar). Motor: semântica confirmada (flag no
passo anterior), mas gate **50%** (`gate_off = v + 24` de 48 ticks) e
glide τ ≈ 17 ms (fórmula 1/12 do restante por bloco).

**Pattern/song:** hardware 64 patterns, 7 tracks × 64 compassos, D.C.
no fim da track, transpose por pattern; troca de track = latch no **fim
da track**. Motor: 32 patterns (formato .rbs), latch de pattern na
virada do compasso (comportamento do 909 — o manual do 303 não
documenta latch em PATTERN PLAY). Note mode nosso: velocity ≥ 100 =
accent (Sequentix usa 101 — cosmético), nota nova com outra segurada =
legato/slide.

**O manual NÃO dá:** cutoff/ressonância/env mod em Hz; slide em ms
(~60 ms vêm do Devil Fish); accent em dB (só o circuito e as
constantes RC); tabela de decay em ms. **Caveats:** Service Notes da
303 com 403 no conversor (lidas por fetch de texto); TUNING ±500 vs
±700 cents entre os documentos Roland.

## 4. TR-808 + sampler 3-M4T1C — restart e choke certos; BD em duas vozes é ReBirth

Análise completa em `research_notes/tr-808-tb-303-analise/tr-808.md`.
Totalmente analógico, zero samples: o bloco comum é a rede **bridged-T**
(filtro que ressoa ao pulso e morre sozinho). 11 vozes + accent, tempo
40–300 BPM, 32 patterns, 12 tracks × 64 compassos. **Sem MIDI** (DIN
sync); sem shuffle e sem flam no hardware (são acréscimos do ReBirth/
plugin).

**Como cada som é gerado:** BD = bridged-T com feedback + salto de
frequência no ataque (~4–6 ms, dobra a frequência por meio ciclo) e
queda lenta ("sigh"); ~56 Hz, decay 300–800 ms; TONE tira o click.
SD = dois bridged-T + ruído branco (transistor rejeitado 2SC828-R);
LEVEL/TONE/SNAPPY, sem DECAY/TUNE. Toms = mesmo circuito do BD, mais
agudo (LT mistura ruído rosa); LEVEL/TUNING, sem decay. RS/CL =
bridged-T + VCA "swing"; CP/MA = ruído branco, envelope dente-de-serra
(duas palmas desencontradas), accent entra no VCA; CB = dois osciladores
quadrados 540 + 800 Hz; CY/OH/CH = seis quadrados 205–800 Hz + dois
passa-banda ~3440/~7100 Hz — decays CY 350–1200 ms, OH 90–600 ms,
CH 50 ms fixos.

**Accent — uma linha por passo** (AC, igual para todas as vozes; NÃO
existe accent por voz no 808 — diferença para o 909): amplitude do
COMMON TRIG 4 V sem accent, 4–14 V com accent (7–14 V em CB/CY/OH/CH);
spec 0–10 dB (×1–×3,16). Motor (`tr808.rs`, `set_accent`):
`accent = (AC * knob) * 0,03125 + 1,0`, knob 127 → **×4,97** (~+13,9
dB) — **acima do teto do hardware**; semântica certa, faixa a decidir
(clampar em ×3,16 ou recalibrar).

**Controles por voz (hardware — o motor reproduz exatamente):** BD
LEVEL/TONE/DECAY; SD LEVEL/TONE/SNAPPY; toms LEVEL/TUNING (+ chave
→ conga); RS/CP/CB/CH só LEVEL (+ chave RS/CP); CY LEVEL/TONE/DECAY;
OH LEVEL/DECAY; CH só LEVEL. Os 29 controladores do `tr808.rs` cobrem
a tabela — **nada falta e nada sobra** (o plugin adiciona TUNE/DECAY/
COMP por voz e SHUFFLE — copiar isso seria divergir do 808).

**Retrigger = re-excita (não empilha):** `Voice::trigger` zera `pos` —
restart, uma voz por lane, correto e testado. **Exceção — BD em duas
vozes:** o motor alterna BD A/B com fade 0,99 (`BD_FADE`) — fiel ao
ReBirth, mas o hardware tem **um só circuito** re-excitado; em BD
denso o motor deixa duas caudas soarem juntas. **Choke CH→OH
correto:** trigger do CH zera o `hold` das SIMPLE (só o OH carrega
hold) — fiel ao ReBirth e ao hardware.

**Pattern/song:** troca de rhythm só no fim do compasso tocado
(Owner's Manual p. 13) — motor trava pattern/enable na virada
(`s16 == 0`, `pattern_gate.latch`), certo. **Exceção do primeiro
tempo não modelada:** no hardware, trocando no tempo 1 o novo rhythm
entra no tempo 2 do compasso corrente. TAP = fill uma vez no próximo
compasso (ou intro, parado); AUTO FILL IN a cada 2/4/8/12/16
compassos; PRE-SCALE muda o valor do passo (12/24/16/32 passos).
**Sem DIN sync, trigger outs, fill/intro ou pre-scale no motor** —
correto: nada disso existe no ReBirth (trigger outs do hardware:
+15 V, 20 ms, nos passos de CB / CP(MA) / AC).

**Saídas:** MULTI OUT 11 vozes (BD, SD, LC, MC, HC, CL, MA, CB, CY,
OH, CH); ligar o cabo tira a voz do MASTER. Motor: 11 saídas
(`OUTPUTS`) + mix — equivalente funcional.

**Mapa de notas — GM vs plugin Roland (decisão):** nosso mapa
(`docs/midi.md` §5.4, GM): 36 BD, 37 RS, 38 SD, 39 CP, 42 CH, 43/47/
50 toms, 46 OH, 49 CY, **56 CB, 62–64 congas, 70 MA, 75 CL** — sem
duplicatas. Plugin: 35/36 BD, 37 RS/CL, 38/40 SD, 39 CP/MA, 42/44 CH,
41/43 LT, 46 OH, 45/47 MT, 49 CY, 48/50 HT, **51 CB**; 24–31 variações
A–H (é o mapa do 909 aplicado ao 808). Recomendação da análise:
alinhar com o plugin (referência viva); o hardware não resolve (não
tem MIDI).

**Caveats:** tabela de amplitudes por voz com OCR embaralhado nas
linhas dos toms (conferir no original antes de usar número de tom);
Owner's Manual 1980 via transcrição Simonklee (PDF direto com 403);
decays do motor enquadram os do manual mas a forma do OH difere
(hold + queda rápida vs decay exponencial) — medir por render.

**Sampler 3-M4T1C (motor 909, gaps da revisão 06/12/2026):**
- Pool de 4 vozes por lane **descarta** hits (o 909 reinicia a voz) —
  com LT 3,44 s / CC 3,43 s a 160 BPM o pool esgota em ~0,4 s.
- Sem choke CH→OH; sem song mode/latch de pattern/enable; sem MIDI
  (canal 5 sem destino); pattern selecionado não persiste (SMPL sem
  campo); no plugin o SMPL nunca é aplicado; flam usa o tick com shuffle.
- Kit desequilibrado (toms ~24 dB abaixo do BD em RMS); ganho quente +
  clip duro no master sem limitador (acento chega a ×4,0); DECAY
  inventado (τ 0,02–2,02 s), não a tabela DT do 909.
- **NÃO é bug (confirmado pelo manual):** ciclo de 3 estados do passo;
  knobs "faltando" (RS/CP sem TUNE, CC/RC sem DEC, SD sem DEC, CH/OH
  dividem HH) é o layout do próprio 909; knobs só com arrasto vertical.

## 5. Plugins Roland Cloud — TR-808 / TR-909 / TB-303 Software

Manuais oficiais (2018/2019, versão de lançamento — o VST3 do dono pode
ter mais parâmetros). Nota completa em
`~/workspace/research_notes/roland-cloud-plugins/nota.md`.

**Arquitetura comum:** patterns × variações + kits/patches, bancos
ilimitados exportáveis como arquivo; 808/909: 128 patterns × 8 variações
(A–H) + 128 kits; 303: 64 patterns + 64 patches, 8 variações por pattern.
**Pattern-only — sem modo song/track** (o hardware compunha tracks; o
arranjo fica para a DAW). Drag & drop do pattern como MIDI ou áudio;
Position Lock to DAW; MIDI Learn (botão direito em qualquer knob);
multi-out por instrumento na DAW.

**MIDI — 808 e 909 compartilham o mesmo mapa de CCs** (um controlador
mapeia os dois sem reconfigurar): CC 9 SHUFFLE; 20–24 BD (TUNE/TONE/
**COMP**/DECAY/LEVEL); 25–29 SD (TONE/SNAPPY/**COMP**/DECAY/LEVEL);
46–57 LT/MT/HT/RS; 58–60 CP; 61–63 CH; **71 TOTAL ACCENT**; 80–82 OH;
83–85 CY (TONE/DECAY/LEVEL no 808; CC TONE no 909); 86–88 CB (808) /
RC TUNE/DECAY/LEVEL (909). Notas 35–51 = as do hardware 909; mais
24–31 Variation Select A–H e (só 909) 32 Start / 33 Stop.

**MIDI — TB-303 Software:** CC 1 VCF BEND DOWN, 11 MASTER LEVEL, 12 ENV
MOD, 16 ACCENT, 17 DRIVE DEPTH, 18 DELAY TIME, 19 DELAY LEVEL, 64 HOLD,
71 RESONANCE, 74 CUT OFF, 75 DECAY, 104 TUNING (mapa "for TB-3": DECAY
no CC 13, sem delay). Notas com KEYBOARD OFF: 60–72 variações 1–8, 73
RUN, 75 STOP, 78 GENERATE, 80 MODIFY, 82 UNDO.

**Flam em ms (documentado):** TYPE1 = 0 ms; TYPE2–9 = 20–48 ms em
passos de 4 ms — valor concreto para calibrar o nosso flam (o manual do
hardware só diz "absoluto, 8 intervalos", sem ms).

**Extras vs hardware:** WEAK, SUB STEP (duplet/triplet/quadruplet),
LAST STEP por instrumento, shuffle por instrumento, mute/solo por
instrumento, GAIN/PAN por instrumento, **COMP no BD e no SD** (CC 22/27
— compressor por voz, inexistente no hardware), INVERT/ALL, editor
visual; 303: **CONDITION** (idade simulada), **DRIVE** (tipo/tom/
profundidade), **DELAY** + TEMPO SYNC, VCF TRIM / MASTER TUNE,
**RANDOMIZE GENERATE/MODIFY** com SCALE SETTING (tônica + notas
constituintes), ROTATE/TRANSPOSE. O que o plugin **perde**: modo
track/song, DIN sync, trigger outs, CV/gate (303), tape/cartridge (909).

**Confirmar no VST3 do dono (o manual não diz):** accent da 909 é só
TOTAL ou também por voz (e alonga o hit?); flam — quais vozes e
intervalos reais; choke CH→OH existe?; ciclo de 3 estados por passo
existe?; COMP do BD/SD — o que faz de fato; CONDITION da 303 — o que
muda; distribuição do RANDOMIZE; versão instalada; lista de parâmetros
que a DAW expõe; canal MIDI; se o plugin envia CCs.

**Hands-on nos VST3 do dono (06/12/2026 — confirmado por
strings/Script.xml/Preset.bin, sem executar; notas em
`research_notes/plugins-roland/*/analise.md`, skills
`plugin-*/SKILL.md`):**
- **909 — accent é só TOTAL no plugin** (sem accent por voz; o nosso
  motor já faz assim). **Flam discreto em ms:** 9 tipos (0, 20–48 ms em
  passos de 4 ms) — mapear no nosso knob 0–127: 20→45, 24→54, 28→63,
  32→72, 36→81, 40→90, 44→99, 48→108. **COMP/BOOST por voz** com
  defaults extraídos (Attack 158, Release 49, Thre 8/40, Gain 47/80,
  Ratio 3/13, Knee 0/9; BOOST 128 neutro). **LAST STEP e shuffle por
  voz** (o Preset 003 é polirrítmico de fábrica); sub-step por passo.
  **O plugin 1.1.3 é o motor do TR-8S** (ACB/FM/PCM por slot, Scatter,
  Motion, delay/reverb/MFX, LFO por voz, sidechain) — não o 909 de
  2018. Banco de fábrica decodificado (nibbles): 9 kits com valores
  reais, 128 patterns. O painel clássico do nosso `layout.tsv` já é
  idêntico ao do plugin — nada a mudar no layout. Ainda a confirmar no
  Windows: choke CH→OH, accent alonga o decay?, o que o BOOST faz,
  nomes dos FX.
- **808 — TUNE+DECAY nas 11 vozes** (o nosso só tem nível em
  LT/MT/HT/RS/CP/CB/CH); **PAN (0–255) e GAIN (0–161) por voz**;
  **COMP por voz e por kit** (8 controles: ataque 10, liberação 20,
  limiar 28, ganho 46, razão 11, joelho 4); reverb (7 tipos), delay
  (4 tipos), MFX (21 tipos) por kit + efeito por voz. Sequenciador:
  shuffle global × por voz, **flam no 808 (0–48 ms)**, sub-passos,
  batida fraca, scatter, probabilidade, motion, comprimento e variação
  por voz. **Mapa de CCs diferente do ReBirth** (CC 7/9/20–88, notas
  24–33 de controle) — mapa da família TR-8S; confirmar se o 909
  partilha o mesmo mapa. Banco: 10 kits + 32 presets.
- **303 — RANDOMIZE medido:** NOTE 50 / GATE 75 / ACCENT 50 / SLIDE
  50, tônica E1 (28), faixa E1–B2 (28–47), máscara de notas 2228;
  GENERATE cria, MODIFY preserva ritmo e tom. **PLAY MODE**
  (frente/trás/vai-e-volta/invertido/aleatório) e **SCALE** (1/8T, 1/16T,
  1/16, 1/32) por pattern. **CONDITION / DRIVE (6 tipos) / DELAY com
  TEMPO SYNC** (16 valores rítmicos 1/32–1/1). Banco decodificado: 64
  patches × 4643 bytes + 64 patterns × 560 bytes
  (`KoaBankFile00003PG-TB303`); 47 patches e 32 patterns nomeados.
  Defaults divergem do ReBirth (0–255 vs 0–127) — importar patch exige
  converter escala. **Divergência aberta:** transporte por nota — o
  manual convertido diz variações nas notas 36–48 (RUN 49, STOP 51,
  GENERATE 54, MODIFY 56, UNDO 58); a §5 acima diz 60–72 (73, 75, 78,
  80, 82). Mesmo desenho, 2 oitavas de diferença; o binário não
  desempata por strings — confirmar no Windows do dono.
- **707 / RE-201 / JV-1080 / JUPITER-8:** skills próprias
  (`plugin-tr-707`, `plugin-re-201`, `plugin-jv-1080`,
  `plugin-jupiter-8`) — ver o plano
  `memory/plugins-roland-plano.md`.

**Caveats:** os manuais não dão faixas numéricas dos knobs nem internos
de DSP; o manual da 909 tem erros de copia-e-cola (cita "TR-808" em duas
opções; a descrição do SNAPPY é cópia da do DECAY) — não confiar
cegamente no texto.

## 6. .RBS→MIDI — a migração (spec completa em `memory/rbs-para-midi-ableton.md`)

- **Correção à premissa D9:** o `.rbs` **grava performance ao vivo** —
  tracks TRAK com timestamps (ex.: `A Taste of Haste.rbs`, 140 BPM, 177
  compassos: 3.656 eventos; cutoff da 303-1 com 916 eventos). O gravador
  que falta (D9) é só para performance **nova dentro do Reborn**.
- **Converte:** patterns 303 → notas (key 36+nota, accent vel 127,
  slide legato); 808/909 → notas GM com velocity bands; arranjo barra a
  barra; `enabled` → gate; estáticos → CCs no tick 0 (**usar TRAK tick
  0, não DEVL**); TRAK → lanes de CC; FX master CC 94–107; shuffle
  CC 108; tempo = meta Set Tempo. Saída: MIDI tipo 1, 192 PPQ, tracks
  303-1/303-2/808/909/3-M4T1C (vazia)/Master.
- **Não converte:** vintage, kits/samples do mod, racks de FX dedicados
  (só no `.rbse`), sampler, automações do host, performance nova no
  Reborn (D9).
- **Gaps no Fluxo A:** estado inicial tick-0, TRAK→CCs, tempo no
  ficheiro, dist/pcf/comp/enabled (D10), flam grace-note vs
  velocity-band, track Master + sampler vazia, verificar no Ableton.

## 7. Material do dono — pedir / quando chegar

- **Plugins Roland (tem os 7, comprados):** chegaram no Drive
  06/12/2026 15:11 (pasta `1tQ8jlnrnI33_vdu0LP9k74EjyO0qm1OW` — TR-909,
  TR-808, TB-303, TR-707, RE-201, JV-1080, JUPITER-8, cada um com
  `.vst3` + zip de imagens + Script/Patch/Manual) e foram baixados para
  `~/workspace/tools/roland-vst3/` (privado). **Ficam PRIVADOS — nunca no
  repo nem no backup.** Limite honesto: nesta máquina Linux **não dá
  para EXECUTAR** plugins VST3 de Windows/macOS (não dá para ouvir nem
  testar ao vivo); dá para inspecionar estrutura/parâmetros/recursos e
  comparar com o nosso código.
- **Análise hands-on feita 06/12/2026:** 7 skills (`plugin-tr-909`,
  `plugin-tr-808`, `plugin-tb-303`, `plugin-tr-707`, `plugin-re-201`,
  `plugin-jv-1080`, `plugin-jupiter-8`) + 7 skins ramificadas + plano
  `memory/plugins-roland-plano.md`. Achados na §5 acima.
- **.RBS dele (2000–2004):** chegaram no Drive 06/12 14:41 (pasta
  `1Zuf2kVqnFKzHohWRQczHTpCvvnSbMpVR`, 19 .RBS: 2002 Arrogancia,
  Arrogancia Rmx, MORFINA, JEOVÁ, Eb@ss, Eb@ss Rmx, Pandeiro Remix,
  Pandeiro Remix2, ILEGAN; 1997 Cancan, Plateu, Piano Bar; 2006
  Pandeiro, Bumbo; 2024 AC1D 1L3G4N, ILEGAN; + São Paulo e 4- Binha) —
  `Arrogancia.rbs` baixado (`~/workspace/rbs-o dono/`); dump no arquivo
  real lançado 14:41; revalidar a spec §6 contra ele quando o dump
  voltar (o formato é o mesmo; mudam valores, patterns e densidade
  dos TRAK).

## 8. Correções priorizadas (o que aplicar primeiro)

1. **Sampler retrigger = restart** (uma voz por lane; pool de 4 vira
   teto, nunca descarte) — acaba com o sumiço de hits.
2. **Choke CH→OH no sampler** (uma voz só, como o 909).
3. **Accent alonga o decay + Total vs por-voz** (só 6 vozes têm accent
   próprio) — o groove acentuado do 909.
4. **Flam absoluto, só 5 vozes, no tick sem shuffle.**
5. **Latch de pattern na virada do compasso** (+ song mode no sampler).
6. **MIDI canal 5 com o mapa original 35–51** — Decide: alinhar ou
   manter o 36+i do sampler (hoje: 36..46, AC = accent).
7. **Trim por lane + limiter/soft-clip no master** (medir por render
   solo, não por duração).
8. **303: verificar o Accent Sweep com acentos repetidos** (subir como
   o capacitor) e o Env Mod que nunca zera.
9. **Fluxo A (Converter para MIDI):** arranjo barra a barra, TRAK→CCs,
   tick-0, tempo no ficheiro, verificar no Ableton (gaps §6).
10. **Flam calibrado em ms** (plugin: TYPE1 0 ms, TYPE2–9 20–48 ms em
    passos de 4 ms) — aplicar aos 8 intervalos do nosso flam.
11. **Mapa de CCs compartilhado 808/909 do plugin** (CC 9, 20–29, 46–63,
    71, 80–88) como referência de MIDI do Reborn — um controlador mapeia
    os dois.
12. **COMP no BD/SD (CC 22/27) e extras do plugin** — investigar no VST3
    do dono; RANDOMIZE da 303 com SCALE SETTING como modelo para a
    Reborn AI gerar patterns.
13. **Filtro da 303 (modo hardware?)** — maior divergência estrutural,
    travada pelo corpus bit-exato; frente própria com decisão do dono.
14. **Accent da 303 com memória (capacitor 1 µF)** — medir 4 accents
    seguidos (hardware/Open303 vs motor) antes de decidir.
15. **BD da 808 em duas vozes** — medir em BD denso; decidir se vale
    divergir do ReBirth (hardware tem um só circuito re-excitado).
16. **Accent da 808 acima do teto (+13,9 dB vs +10 dB)** — medir e
    decidir se clampamos em ×3,16.
17. **Mapa de notas da 808: GM vs plugin Roland** — decisão
    (recomendação: plugin, referência viva).
18. **303: gate 50% vs 58,3%, glide ~17 ms vs ~12 ms, duty da quadrada**
    — medir antes de tocar; TUNE ±12 vs ±5–7 semitonos é decisão de
    "modo hardware".
19. **Flam discreto do plugin** (0, 20–48 ms) — mapear no knob 0–127
    (909: 20→45 … 48→108); aplicar também ao 808 (flam 0–48 ms no
    plugin).
20. **COMP/BOOST por voz no 909 e COMP no 808** (defaults extraídos na
    §5) — primeiro como parâmetro/CC (CC 22/27 são os buracos do mapa),
    DSP depois.
21. **RANDOMIZE da 303 com SCALE SETTING** (taxas medidas) — modelo
    para a Reborn AI gerar patterns; PLAY MODE + SCALE por pattern.
22. **LAST STEP + shuffle por voz + sub-step** (909/808/707) — o
    sequenciador precisa crescer (comprimento por voz, polirritmia).
23. **TUNE/DECAY/PAN/GAIN por voz no 808** (11 vozes) — o hardware não
    tinha; é função do plugin, decidir se entra no "modo plugin".
24. **RE-201 multi-tap no Delay** (3 cabeçotes 0.5/1.0/1.5, 12 modos,
    filtro na realimentação, mola) — o Delay do rack vira eco de fita.
25. **TR-707 como máquina nova** (primeira PCM; precisa de motor de
    amostras ou reaproveitar o sampler + amostras próprias) — frente
    própria, depois da suíte VST3.

## 9. O que NÃO fazer

- **Não reproduzir os manuais** — citar e referenciar (fonte + seção).
- **Não baixar binário pirata/crack** — os plugins são comerciais; o
  o dono tem os originais.
- **Não commitar os VST3 dele** — ficam privados, fora do repo e do
  backup.
- **Não inventar valores** que o manual não dá (decay/accent em dB,
  intervalos de flam em ms) — são decisão de implementação, medir num
  909 real ou emulação de referência.

## Relacionadas

- `plugin-tb-303` — plugin 303.
- `plugin-tr-707` — plugin 707.
- `plugin-tr-808` — plugin 808.
- `plugin-tr-909` — plugin 909.
- `reborn-motor` — motor bit-exact.
