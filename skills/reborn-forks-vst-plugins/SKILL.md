---
name: reborn-forks-vst-plugins
description: "Plugins VST do OpenRB e derivados/inspirados (15/12/2026): upstream instrumento+4 efeitos, gitribs JUCE, dougiebz plugin-next, smldms drag MIDI, Orb-Bass VCV, Minikod Recall/Remote — o que cabe no Reborn, licença/crédito, fila."
---

# Forks/derivados OpenRB — plugins VST (15/12/2026, ordem o dono 01:43)

Hub: `reborn-forks-openrb`. Ramos: `reborn-forks-motor-plugin` (DSP/MIDI),
`reborn-vst3-suite` (nossa suíte), `reborn-vst-rust-docs` (normas),
`reborn-plugins-opensource` (estado da arte). Relatório:
`~/workspace/forks-openrb/vst-plugins-derivados.md`.
Regra-mãe: **VST3-only** (decisão o dono; CLAP/AU/AAX/LV2 só com ordem nova),
nice-plug sem fork, efeito off = bit-exact, ParamID/class ID estáveis,
port conceito a conceito de base velha, nunca merge. Tudo GPL-3.0 credita
autor+repo em commit/About; JUCE é AGPL — **não importar código JUCE**,
só conceito/DSP nosso já existente.

## 1. Upstream pingw33n/OpenRB-338 (GPL-3.0) — já é nossa base
Instrumento VST3 mesmo motor/painel, modos Note/Latch/Gate, MIDI mapping de
pattern; **saídas por máquina** 303-1/303-2/808/909 pós-FX do canal,
pré-level/pan (taps tipo ReWire); **4 efeitos separados** no mesmo bundle:
PCF, Distortion, Delay (send), Compressor (Stereo Link), painéis próprios.
Cabe no Reborn (fila): (a) efeito singles PCF/Dist/Delay/Comp como 6º–9º
produtos da suíte — DSP já temos, falta bundle/class ID/painel mínimo;
(b) multi-output stems no rack (dougiebz `engine-stem-taps` confirma o
desenho) sem quebrar o bus Note Output único. Crédito pingw33n.

## 2. gitribs/OpenRB-{PCF,Distort,Delay,ModLoader} (GPL-3.0, JUCE AGPL)
Derivados não-fork, clones locais só leitura em `~/workspace/src/OpenRB-*`.
JUCE VST3/AU/standalone embrulhando cópia do `orb-engine`: grade fixa
44100 Hz/64 samples com resample de entrada/saída; PCF com clock de pattern
travado na posição do host (seek no próximo bloco, parado segura tick,
120 BPM sem tempo do host) + sequencer custom 1–32 steps; Delay insert
dry+wet com curva de send `T[]` original (não wet/dry linear); Distort
shape 0 = hard clip 1.5; ModLoader = instrumento 808+909 com mods `.rbm`,
abre/salva `.rbs` 2.x autêntico, song mode segue transporte do host.
Cabe: conceito do clock PCF travado no host e do sequencer custom no nosso
PCF single; grade 44.1k/64 como referência de fidelidade. Não cabe: JUCE,
AU, cópia de engine (já temos a nossa). Crédito gitribs/Erik Howard.

## 3. dougiebz `plugin-next` (GPL-3.0) — prioridade 1 do ramo motor
MIDI-out das notas dos sequencers, Song Mode sincronizado ao host,
Save/Save As no editor, Panic, grooves, gerador+pattern library, remote
HTTP/MCP, flush de subnormais no PCF; `engine-stem-taps` stems por canal.
AU/CLAP dele contrariam VST3-only — resto entra. Detalhe e ordem de port em
`reborn-forks-motor-plugin`. Crédito dougiebz.

## 4. smldms/Acid-Recall `feat/windows-vst3` (GPL-3.0)
Drag de frase MIDI do plugin pra DAW (arrastar pattern vira clip). Cabe:
conceito reimplementado sobre nosso export `.mid` (drag-out no editor
egui/baseview é o risco técnico — provar em host antes de prometer).
Crédito smldms. ORB-338X (lovkov-ops/Minikod) é standalone sem VST/MIDI:
nada de plugin a portar, só DSP/UI (`reborn-forks-motor-plugin`).

## 5. deenbee/Orb-Bass (GPL-3.0) — VCV Rack 2, não VST
Módulos sample-exact do motor: ORB Bass (voz 303 + sequencer 16 steps +
random), ORB FX (dist+delay+comp), ORB PCF (55 patterns), ORB Mix
(4 canais level/pan/delay send/mute + send/return), painéis metal/dark
808/dark 909. Cabe: só como referência de modularização/painel; VCV não é
formato nosso — entrar exigiria decisão nova do dono. Crédito deenbee.

## 6. Minikod Recall/Remote (comercial, sem código) — inspirado, não derivado
VST3/AU pagos (€9,50; TD-3 Recall grátis): Recall guarda no projeto da DAW
o estado de hardware sem memória de patch (espelho manual do painel +
notas); Remote edita/automata hardware via MIDI e amplia memória de patch.
Cabe como conceito: (a) bloco de notas de patch no estado do plugin;
(b) "recall" do nosso estado ao reabrir projeto já fazemos — declarar no
manual. Não copiar arte/nome; Minikod já creditado pela UI ORB-338X.

## 7. Outros
- armin/openrb-338 (Codeberg, GPL-3.0): VST3/CLAP nice-plug, timing
  64-frame — CLAP fora por decisão; timing já é nosso padrão.
- Open303 (RobinSchmidt, GPL): 303 standalone/VST antigo, referência de
  DSP apenas; nosso motor é bit-exact ReBirth, não trocar.
- Kyoaikun/android sem licença: não copiar (regra do hub).

## Fila do que cabe (proposta, merge só com o dono nomeando)
1. Efeito singles PCF/Dist/Delay/Comp na suíte (DSP pronto, bundle novo).
2. Stems multi-output no rack + PCF clock travado no host.
3. Drag MIDI pra DAW (prova de host primeiro) + notas de patch no estado.
4. dougiebz plugin-next conforme `reborn-forks-motor-plugin`.
Fora sem ordem nova: CLAP/AU/AAX/LV2/VCV, JUCE, fork do nice-plug.

## Comparação corretiva derivados × Reborn (15/12 01:46)
Conferido no código atual: já temos aux/stems por máquina e saída de bateria
(`orb-plugin/src/routing.rs`), drag MIDI (`drag.rs`), all-notes/sound-off
CC120/123, seek do host relocaliza tick, grade/resample próprio, denormal
guard no motor. Não reimplementar. Gaps reais restantes, nesta ordem:
1. Efeito singles PCF/Dist/Delay/Comp (upstream/gitribs) — DSP pronto.
2. PCF sequencer custom 1–32 steps (gitribs) no single PCF.
3. Notas de patch no estado do plugin (conceito Minikod Recall).
4. Conferir Save/Save As + Panic visível no editor (dougiebz) contra UI atual
   antes de codar — pode já existir com outro nome.
Correção de código só em branch própria com reviewer/QC; frentes ativas
(kit 808/909, grafite) têm prioridade e não são tocadas por esta auditoria.
