# Mixagem por estilo × ritmo — producao-tecnicas

Arquivo irmão de `producao-tecnicas/SKILL.md` (20/12/2026,
ampliação 9). Receita de mix por estilo/ritmo dos ramos A/B/C +
Hard Drum & Bass, traduzida para knobs/FX/presets do Reborn.
Tom/Camelot: `producao-roda-de-notas`. Master: `masterizacao.md`
(irmão) + `reborn-masterizacao` (presets/3 eixos/strips, sem
duplicar). Limite real repetido: sem sidechain chaveado no rack —
ducking é por pattern/automação/filtro (`SKILL.md` §3); onde a
fonte diz "sidechain 3–6 dB", a receita Reborn é o equivalente.

## Base comum (todos os estilos)

- **Ganho/headroom**: mix sem limiter no Master, picos do bus em
  −6 a −3 dBFS; kick âncora −10 a −6 dBFS, resto abaixo dele
  [vo10]. No Reborn: volumes de máquina/mixer antes de qualquer
  FX; Master só entra na masterização.
- **Um dono do sub**: kick-led (techno/hard: fundamental 45–60 Hz
  do kick, baixo cortado abaixo de 60–100 Hz e entre os kicks) ou
  bass-led (DnB: sub/reese sustenta, kick curto 60–90 Hz)
  [vo10, sunsetmixing via busca].
- **Mono grave**: tudo abaixo de ~100–150 Hz em mono; largura só
  no médio/agudo (hats, delay, camadas 707). Teste: colapsar
  mono 10 s — kick/rumble não podem perder peso [tracksensei].
- **Cortar antes de aumentar**: HPF em pad/camada 150–250 Hz,
  corte 2–4 dB em 250–400 Hz nas camadas sem hook, retorno de
  delay filtrado 300–500 Hz [tracksensei]. No Reborn: EQ do strip
  por máquina/voz + CUTOFF das 303.
- **Glue**: compressor de bus ataque lento 10–30 ms, GR 1–2 dB
  [tracksensei]; no Reborn, COMP do rack por máquina para a
  camada, glue final no Master (não na mix).
- **Drop × breakdown**: drop 2–3 dB acima do breakdown nos
  medidores, contraste por elementos que saem de verdade
  [tracksensei] — mapa em `producao-estrutura-automacao`.
- **Referência em loudness igual**: A/B sempre no mesmo nível
  percebido; mais alto sempre parece melhor [vo10, dnbacademy].

## A — Hard / schranz (145–160, schranz 150–160)

- **Dono do grave**: kick. Corpo afinado na tônica (F–A típico,
  4A/5A), cauda curta para o rumble/offbeat caber: a 150 BPM o
  beat tem 400 ms, offbeat cai a 200 ms — cauda maior que isso
  atropela o baixo [sample.agency via busca].
- **Kick em camadas**: clique/transiente + corpo 50–100 Hz +
  distorção do conjunto [ghostproduceredm]. No Reborn: 909 BD
  (clique) × 808 BD (corpo) é um dono só — escolher um como BD
  principal e o outro curto/baixo, ou kick do kit especial
  `listed:true` do ramo A; DIST do rack do drum dono.
- **Rumble**: método clássico é reverb longo low-pass + distorção
  + ducking [ghostproduceredm]; no Reborn sem reverb assumido, o
  equivalente é pedal 303 grave recortado no offbeat
  (`producao-pedal-grave-303`) ou sample tonal do 707 filtrado,
  calando no tempo do kick (ducking por pattern).
- **Percussão schranz**: loops de topo saturados/comprimidos
  duros (fonte: ratio 4–5, GR 12–15 dB nos loops) virando cama de
  ruído [calyr via busca]; no Reborn: hats/ride 909/707 em
  16 avos com DIST+COMP do rack da máquina, EQ tirando sub,
  volume abaixo do kick. Quase nada melódico: 303 é tensão.
- **EQ por voz**: baixo/rumble low-cut íngreme logo acima da
  fundamental do kick (kick G1=49 Hz → corte 60–90 Hz), corte
  estreito no baixo onde o corpo do kick mora (100–300 Hz)
  [sample.agency].
- **Estéreo**: mono <120 Hz; largura só em hats/ride/delay curto.
- Link: `producao-schranz`, `producao-hard-150-158`,
  `ia-hard-techno`; stems `drums-909/808` + `bass-produtor`;
  kits Especiais ramo A `listed:true`.

## B — Techno / vertentes

### Acid (130–145)
- 303 manda na chave e no médio; distorção DEPOIS do filtro,
  HPF 60–100 Hz antes da distorção para ela trabalhar no médio e
  não no sub, EQ domando fizz >8–10 kHz e pico 2–4 kHz
  [sodamusic]. No Reborn: DIST do rack da 303-2, strip EQ.
- Delay sincronizado pontuado (3/8, 3/16) contra o pattern de
  16 avos, repeats escurecendo; reverb curto/filtrado ou só no
  breakdown — wash longo borra os 16 avos [sodamusic]. DELY
  dedicado da 303, feedback contido.
- Kick four-floor dono do sub, hats 6–10 dB abaixo do kick
  [tracksensei]; 303-1 pedal ou cala no grave.
- Link: `producao-acid-303`; stems `blip/bass-produtor`;
  presets PCF/DIST/DELY em `Midi/patterns.json`.

### Minimal (125–135)
- Poucos elementos, cada um grande: pattern único + automação é
  a mix (`producao-minimal-techno`). Headroom generoso, glue
  leve, espaço por delay curto e silêncio — não encher.
- Swing manual/ghost/rolls de snare como groove (referência
  Spastik: 707/808/909, swing desenhado, hats com variação)
  [attackmagazine via busca] — detalhe em `drum-machines.md`.
- Mono grave rigoroso; largura pontual (hat pan, delay).

### Industrial (130–145)
- Textura e ruído como camada: DIST em percussão 707/909, EQ
  médio áspero controlado (corte onde fere, não onde caracteriza),
  COMP duro nas camadas de ruído. Estimativa declarada: sem fonte
  dedicada convertida nesta frente; receita extrapolada do hard
  com menos sub e mais médio. Preset master: `industrial.md` em
  `reborn-masterizacao/estilos/`.
- Link: `producao-techno-classico` (trait industrial).

### Hardgroove (135–145)
- Groove tribal/percussão rolante: transiente preservado, glue
  leve (GR ≤2 dB no master, preset interno), swing sobrevive —
  não achatar hats/toms. Toms afinados em graus da roda
  (`producao-roda-de-notas` §4) como percussão melódica.
- Link: `producao-techno-classico` (trait hardgroove); stems
  `drums-707/909`.

### Dub techno (115–125)
- Acorde/stab com delay longo filtrado é o instrumento: retorno
  HPF 300–500 Hz, repeats escuros, kick macio dono do sub,
  muito espaço e headroom (preset interno é dos mais quietos).
  No Reborn: 303-2 square filtrada ou sample de acorde no 707 +
  DELY dedicado com feedback alto só no breakdown.
- Link: `producao-techno-classico` (trait dub); preset
  `dub-techno.md`.

## C — DnB (160–180, padrão ~174)

### Base two-step
- Bass-led: sub sine limpo mono <100 Hz nas raízes + mid-bass
  (reese/growl) com low-cut ~90 Hz, sub high-cut ~125 Hz,
  sobreposição leve para colar [dnbacademy, solarheavy].
  No Reborn: sub = pedal 303 grave ou sample sub do 707; mid =
  303-2/reese do kit; um dono do sub, sempre.
- Ducking do sub sob o kick: fonte pede sidechain 3–6 dB,
  ataque 0–5 ms, release 50–100 ms [presetdrive via busca];
  equivalente Reborn: sub cala/encurta nos steps do kick
  (pattern) + automação de volume desenhada.
- Drums em bus: balancear kick/snare picos parecidos, saturar,
  glue, clipar picos do grupo (fonte: clipper tirando >6 dB de
  pico sem perder loudness) [dnbacademy]; no Reborn: COMP/DIST
  do rack da máquina de drums + clipper no master por voz
  (`masterizacao.md`), nunca esmagar o sub junto.
- Mono <100–120 Hz inegociável; largura em tops/FX [presetdrive].

### Liquid (172–176)
- Sub triangular/quente, acordes/pads largos acima de 250 Hz,
  delay/reverb generosos mas filtrados, drums suaves (glue
  leve, sem clip duro). Harmonia anda: relativa/progressão
  (`producao-roda-de-notas` §7C). Preset `liquid-dnb.md`
  (interno, mais quieto do DnB).
### Neurofunk (172–176)
- Mid-bass é o lead: FM/distorção/filtro rápido, sub sine
  saturado leve (drive 15–25%, high-cut 120 Hz) [presetdrive];
  drums apertados e clipados, espaço seco/curto. No Reborn:
  DIST+PCF automatizados na 303-2/707, DELY curto percussivo.
  Preset `neurofunk.md` (mais quente do DnB).
### Jump-up (172–176)
- Riff de baixo simples e saltitante mora mais alto (audível em
  caixa pequena), sub de apoio; drums grandes, pouca camada,
  impacto por contraste. Preset `jump-up-rollers.md`.
### Techstep (170–176)
- Pedal escuro, drums secos e pesados, espaço mínimo, tensão
  por filtro e silêncio. Preset `techstep.md`.
### Halftime (~85/170 com snare no 3)
- Snare única no tempo 3, muito ar entre hits: sub longo pode
  respirar, delay longo aparece, headroom vira peso. Ponte
  entre ramos (`producao-halftime-85`). Preset `halftime.md`.

## Hard Drum & Bass (fusão A×C)
- Chassis DnB (two-step/halftime, bass-led) com parede hard
  (kick distorcido, saturação por camada) — ou o inverso.
  Regra: um dono do sub só, escolhido por seção; se o kick hard
  assume o grave no drop, o reese sobe/cala. Estimativa
  declarada: sem fonte externa dedicada; receita composta das
  duas bases acima + skill `ia-hard-drums-bass` (24 mods, 12
  Camelot × 2 orientações). Master: entre hard e DnB
  (`masterizacao.md`).

## QC de mixagem
- [ ] Bus sem limiter, picos −6 a −3 dBFS, kick âncora?
- [ ] Um dono do sub declarado por seção; mono <120 Hz testado?
- [ ] Ducking por pattern/automação onde a fonte pede sidechain?
- [ ] HPF/cortes por camada antes de qualquer boost?
- [ ] Hats 6–10 dB abaixo do kick (techno) / tops sob controle?
- [ ] Delay filtrado, sem wash borrando 16 avos nem sub?
- [ ] Drop 2–3 dB acima do breakdown, referência em loudness igual?

## Fontes (convertidas pela fila pdf-to-md, 20/12/2026)
- vo10.net — Mix & Master Cheat Sheet Techno (convertido).
- app.dnbacademy.net — How to Mix Drum and Bass (convertido).
- ghostproduceredm.com — How to Make Hard Techno (convertido).
- sodamusic.tech — Acid Bassline 303 Guide (convertido).
- Via resultado de busca (página não convertida — proxy/403):
  tracksensei.com, sample.agency, calyr.app, presetdrive.com,
  solarheavystudios.com, attackmagazine.com, sunsetmixing.com.
  Números citados dessas fontes são de snippet, conferir na
  página antes de virar regra dura.

## Bibliotecas conectadas (kits × MIDI stems × patterns)
1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (802 kits, especiais por ramo `listed:true`), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*`. Árvore: `producao-techno-arvore` (A `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`); teoria `producao-roda-de-notas`, técnicas `producao-tecnicas` (+ irmãos mixagem/masterizacao/drum-machines/efeitos-por-estilo).
