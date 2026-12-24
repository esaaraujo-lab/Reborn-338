# Efeitos por máquina × estilo — producao-tecnicas

Arquivo irmão de `producao-tecnicas/SKILL.md` (20/12/2026,
ampliação 9). DIST/PCF/COMP/DELY do rack dedicado por máquina ×
Master, com parâmetros de partida por estilo. Doses são ponto de
partida para o ouvido, não regra — estimativa declarada onde a
fonte é snippet ou extrapolação. Mix/master: irmãos
`mixagem.md`/`masterizacao.md`. Presets PCF/DIST/DELY por pattern
em `Midi/patterns.json`.

## Arquitetura (onde cada efeito mora)

- **Rack dedicado por máquina** (303-1, 303-2, 808, 909, 707):
  caráter daquela máquina — DIST, PCF, COMP, DELY. É aqui que
  acid grita, kick endurece e blip responde.
- **Master**: cola e loudness do conjunto (3 eixos estilo × rack
  × caráter, clipper/limiter TP) — nunca "sujar tudo" no Master
  para consertar máquina limpa demais.
- **Limites reais**: sem sidechain chaveado, sem envio/retorno
  livre, reverb não assumido (espaço = DELY filtrado + arranjo).
  Ducking equivalente em `SKILL.md` §3.

## DIST (distorção/saturação)

- Regra acid: distorção depois do filtro da 303, HPF 60–100 Hz
  antes dela, EQ depois domando fizz >8–10 kHz [sodamusic
  convertido]. Várias distorções pequenas em série > uma grande
  [calyr via busca, schranz].
- Partida por estilo (drive aproximado do rack, ajustar de ouvido):
  - Schranz/hard: kick/topo drive alto (parede), 303 médio-alto;
    teste = click do kick vivo.
  - Acid: 303-2 médio (overdrive de pedal) + segundo estágio
    leve se faltar grão; pedal 303-1 baixo ou limpo.
  - Minimal/dub: drive baixo ou zero — caráter é espaço.
  - Industrial: percussão 707/909 médio-alto, médio áspero.
  - Neuro/jump-up: mid-bass alto, sub saturado leve 15–25% com
    high-cut 120 Hz [presetdrive via busca].
  - Liquid/halftime: saturação quente leve, sem crunch.
- Distorção distorce a nota: nota fora da roda vira lama
  (`producao-roda-de-notas` QC antes de subir drive).

## PCF (filtro programável)

- Gesto acid quando o pattern é único: varredura de PCF +
  CUTOFF/RESONANCE dessincronizados, automação assimétrica
  1–3 compassos (`SKILL.md` §7). Resonance alta + DIST = grito;
  cutoff fechando nos tempos fortes = ducking por filtro.
- Por estilo: acid (PCF é instrumento), hard (PCF na 303 de
  tensão, pedal fixo), neuro (PCF rápido no mid-bass), minimal
  (varredura lenta de arco longo), liquid/dub (PCF suave em
  camada de acorde/blip), schranz (pouco PCF — textura manda).

## COMP (compressor)

- Rack por máquina: camada de topo schranz comprimida dura
  (fonte: ratio 4–5, GR 12–15 dB nos loops de topo [calyr]);
  drums DnB glue/clip de grupo [dnbacademy convertido]; 303
  geralmente sem COMP ou leve (accent já é dinâmica).
- Bus/Master: glue ataque 10–30 ms, GR 1–2 dB [tracksensei via
  busca]; limiter final é do master (`masterizacao.md`), não da
  mix. COMP não é sidechain: não prometer pump chaveado.

## DELY (delay/espaço)

- Sincronizado ao BPM, repeats escurecendo e filtrados
  (retorno HPF 300–500 Hz [tracksensei]); pontuado 3/8 ou 3/16
  contra 16 avos no acid [sodamusic]; 1/4 dub; curto percussivo
  no hard/neuro.
- Feedback: contido no drop (não embolar slide/sub), alto no
  breakdown (cauda vira pad), cortado na volta do drop.
- Por estilo: dub/liquid/halftime (delay é instrumento, longo e
  filtrado), acid (pontuado), minimal (curto, define espaço),
  hard/schranz (curto percussivo ou nada), neuro/techstep
  (seco, respostas curtas), jump-up (delay de riff pontuado).

## Tabela de partida por estilo

| Estilo | DIST | PCF | COMP | DELY |
|---|---|---|---|---|
| Schranz | alto kick/topo | pouco | duro no topo | curto/nada |
| Hard 150–158 | alto kick, médio 303 | tensão 303-2 | glue leve | curto |
| Acid | médio 303-2 | instrumento | leve/nada | 3/8–3/16 |
| Minimal | baixo/zero | arco lento | leve | curto |
| Industrial | médio-alto perc. | médio | duro camadas | curto seco |
| Hardgroove | leve | leve | leve GR≤2 | pontuado leve |
| Dub techno | baixo quente | suave | leve | longo filtrado |
| Liquid DnB | quente leve | suave | leve | longo filtrado |
| Neurofunk | alto mid, leve sub | rápido mid | clip drums | curto seco |
| Jump-up | médio-alto riff | médio | clip drums | pontuado |
| Techstep | médio escuro | tensão | médio | seco curto |
| Halftime | leve-médio | arco | leve | longo com ar |
| Hard DnB | alto kick/mid* | médio* | clip+glue* | curto/pontuado* |

\* Hard Drum & Bass: estimativa composta A×C, sem fonte dedicada.

## QC de efeitos
- [ ] Caráter no rack da máquina, cola/loudness só no Master?
- [ ] DIST depois do filtro, HPF antes, fizz domado?
- [ ] PCF/automação assimétrica, sem varredura a cada 8?
- [ ] COMP com função nomeada (cama, glue, clip) — não sidechain?
- [ ] DELY sincronizado/filtrado, feedback por seção?
- [ ] Dose confere com a tabela do estilo e com o ouvido?

## Fontes
- Convertidas pela fila pdf-to-md: sodamusic.tech (acid 303),
  app.dnbacademy.net (mix DnB), ghostproduceredm.com (hard),
  vo10.net (cheat sheet), ableton.onefootstep.us (loudness).
- Via busca (snippet): calyr.app (schranz), tracksensei.com,
  presetdrive.com (sub DnB). Conferir antes de regra dura.

## Bibliotecas conectadas (kits × MIDI stems × patterns)
1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (802 kits, especiais por ramo `listed:true`), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*`. Árvore: `producao-techno-arvore` (A `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`); teoria `producao-roda-de-notas`, técnicas `producao-tecnicas` (+ irmãos).
