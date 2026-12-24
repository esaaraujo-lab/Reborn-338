# Masterização por estilo × ritmo — producao-tecnicas

Arquivo irmão de `producao-tecnicas/SKILL.md` (20/12/2026,
ampliação 9). Alvos e cadeia por estilo traduzidos para os 3
eixos/presets do Reborn. Base sem duplicar: `reborn-masterizacao`
(presets por estilo em `estilos/`, strips em `vozes/808-909.md`,
loudness em `loudness-metering.md`, tutoriais) e
`reborn-masterizacao-voz-kits-mods` (kit/mod por voz). Mix antes:
`mixagem.md` (irmão). Aqui mora o mapa estilo→alvo→preset.

## Princípios (fontes + base interna)

- **Dois masters**: club/DJ (não normaliza, loudness conta) ×
  streaming (−14 LUFS, −1 dBTP; Apple −16) [vo10, weaponsounds
  via busca]. Master club quente no streaming só é abaixado e
  soa achatado — entregar os dois quando o destino pede.
- **Loudness por pico controlado em estágios**, não um limiter
  herói: clipper de drums tirando 1–4 dB de pico, glue 1–2 dB,
  limiter final 1–3 dB [ableton.onefootstep convertido,
  theghostproduction via busca]. No Reborn: voz→bus da máquina→
  Master, clipper/limiter nos estágios do preset.
- **TP**: teto −1 dBTP streaming; club WAV −0,3 a −0,5 dBTP na
  prática dos presets internos (alguns −1,0); regra interna:
  master >−14 LUFS pede margem maior (`loudness-metering.md` §2).
  Só limiter true-peak controla TP; clipper por amostra não vê
  overshoot.
- **PSR/PLR**: PSRmin ≥8 no drop; PLR <6 = limiter fazendo dano
  (kick morto) [base interna]. Crest de drop club saudável
  ~6–8 dB mesmo a −8 LUFS [theghostproduction].
- **Pré-master**: picos −6 dBFS, sem limiter na mix, 24-bit;
  referência em loudness igual antes de julgar [vo10, kansamples
  via busca].

## Alvos por estilo (preset interno manda; web é referência)

LUFS integrado club do preset `reborn-masterizacao/estilos/`
(medido/definido na base) × faixa externa típica. Divergência
declarada: presets internos de hard são mais quentes que a
referência web genérica (−8 a −6) — vale o preset, ouvido final.

| Estilo/ritmo | LUFS club (preset interno) | Web típico | Preset |
|---|---|---|---|
| Schranz 150–160 | −5 a −4 (extremo) | −8 a −6 hard | `schranz.md` (−4,5) |
| Hard techno 145–160 | −6 a −4 | −8 a −6, ~−7 | `hard-techno-schranz.md` |
| Industrial | −6 a −4* | sem fonte dedicada | `industrial.md` |
| Hardgroove 135–145 | −7 a −6, GR≤2 | — | `hardgroove.md` |
| Acid 130–145 | ver preset (família acid) | −9 a −6 techno | `acid.md` + variantes |
| Techno clássico | ver preset | −9 a −6 | `techno.md` |
| Minimal/deep | ver preset (quieto) | −10 a −8 streaming | `minimal-deep.md` |
| Dub techno 115–125 | −10 (quieto) | — | `dub-techno.md` |
| DnB geral | ~−7 | −8 a −6 club | `drum-and-bass.md` |
| Neurofunk | −6,5 (−7 a −5) | −8 a −6 | `neurofunk.md` |
| Jump-up/rollers | −7 a −5 | −8 a −6 | `jump-up-rollers.md` |
| Techstep | −6,5 | −8 a −6 | `techstep.md` |
| Liquid | −8,5 (quieto do DnB) | −9 a −8 streaming | `liquid-dnb.md` |
| Halftime | −9 a −7 | — | `halftime.md` |
| Hard Drum & Bass | −7 a −5 (estimativa) | sem fonte | compor hard×DnB |

\* industrial medido sobre a coleção hard na base interna.
Streaming de todos: segundo master −14 LUFS / −1 dBTP.

## Cadeia por estilo (estágios no Reborn)

Ordem fixa: **strip por voz → bus da máquina → Master (3 eixos:
estilo × rack × caráter Transparent/Warm/Loud) → limiter TP**.
O que muda por estilo é a dose:

- **Schranz/hard**: clipper 3–4 dB nos drums/kick, saturação de
  mix alta, limiter empurrando ao alvo; preservar só o click do
  kick — se o click some, voltar a distorção (teste do preset).
  Harmonia é afinação do kick: master não corrige kick desafinado
  (`producao-roda-de-notas`).
- **Hardgroove/minimal/dub**: clipper 1–2 dB, saturação leve
  (drive 1–2 dB, mix 50–70% no hardgroove), limiter GR ≤2 dB —
  transiente e swing sobrevivem; dub/minimal ganham por espaço,
  não por loudness.
- **Acid/techno**: clipper de drum bus 3–4 dB no kick, master
  clip ~+1 dB, limiter 2–3 dB [ableton.onefootstep]; cuidar do
  pico de resonance da 303 (é ele que estoura o TP, não o sub).
- **DnB neuro/jump-up/techstep**: EQ master 1–3 dB, glue 1–2 dB
  ataque/release lentos, saturação leve, M/S opcional, limiter
  TP −1 dBTP [kansamples]; clipar drums antes, nunca clipar sub
  puro. Liquid/halftime: mesma cadeia, doses menores e alvo
  mais quieto — dinâmica é o estilo.
- **Hard Drum & Bass** (estimativa declarada): clipper de drums
  dose hard, sub protegido dose DnB, alvo entre os dois; validar
  PSRmin no drop e mono do grave antes de subir loudness.

## Regras de entrega

- Export renderiza o que a reprodução toca: kit de cada máquina
  + mastering escolhido, salvo na faixa; sem chunk = original.
- Kit intencional nunca se troca para masterizar: resolve por
  voz/bus (`reborn-masterizacao-voz-kits-mods`).
- Medir e registrar: LUFS I/S no drop, TP, PSRmin, LRA/PLR,
  correlação mono; comparar com referência em loudness igual e
  com o pré-limiter no mesmo nível [vo10].
- Versões DJ + normal quando a faixa é para mixar; nome autoral
  completo no arquivo entregue.

## QC de masterização
- [ ] Alvo do estilo conferido no preset, destino club×streaming?
- [ ] Clipper/glue/limiter em estágios, limiter final ≤3 dB?
- [ ] TP dentro do teto do destino, medido depois do limiter?
- [ ] PSRmin ≥8 no drop, PLR ≥6, click do kick vivo?
- [ ] Mono grave e correlação ok depois do master?
- [ ] A/B com referência e pré-master em loudness igual?

## Fontes
- Convertidas pela fila pdf-to-md: vo10.net (cheat sheet techno),
  ableton.onefootstep.us (loudness & limiting),
  ghostproduceredm.com (hard techno, ~−7 LUFS).
- Via busca (snippet, não convertido): weaponsounds.com,
  kansamples.com (DnB −9 a −8 streaming / −8 a −6 club),
  theghostproduction.com, vortexsamples.com.
- Base interna medida: `reborn-masterizacao/estilos/*.md`,
  `loudness-metering.md` (BS.1770/EBU R128).

## Bibliotecas conectadas (kits × MIDI stems × patterns)
1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (802 kits, especiais por ramo `listed:true`), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*`. Árvore: `producao-techno-arvore` (A `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`); teoria `producao-roda-de-notas`, técnicas `producao-tecnicas` (+ irmãos).
