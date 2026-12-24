---
name: reborn-timbres
description: "Timbres em projetos paralelos no GitHub + offsets prontos dos plugins Roland — a matéria-prima do motor fiel da 303 (Fase 2 do projeto paralelo RBR) e dos bancos de fábrica. Relatório completo: ~/workspace/research_notes/timbres-offsets-20261206/report.md."
---

# Timbres — Reborn 338 (motor fiel e RBR)

Timbres em projetos paralelos no GitHub + offsets prontos dos plugins
Roland — a matéria-prima do motor fiel da 303 (Fase 2 do projeto
paralelo RBR) e dos bancos de fábrica. Relatório completo:
`~/workspace/research_notes/timbres-offsets-20261206/report.md`.

## Os 6 repos clonados (somente-leitura, `~/workspace/src/`)

Verificação concluída 06/12/2026 ~17:30, com o aval direto do dono
("Pode seguir", 17:25, específico para estes repos). Só leitura +
extração de dados; nenhum código executado.

| Repo | Licença | Verificado / extraído |
|---|---|---|
| RobinSchmidt/Open303 | **MIT, © 2009 Robin Schmidt** (`License.txt`) | Filtro ladder: `Source/DSPCode/rosic_TeeBeeFilter.cpp/.h` — variação do ladder Moog com highpass no feedback (modelo Stinchcombe). Origem SourceForge confirmada + corroboração downstream (docs do jc303, VCV, Modded-Cycles). Ressalva: a página do SourceForge não exibe o campo da licença — a confirmação é a `License.txt` do clone + origem + downstream |
| midilab/jc303 | GPL-3.0 | **18 presets de fábrica em JSON** (`src/presets/factory/*.json`): init, dice_acid, floppy_drop, formant_talk, hoover, hornet_morph, mind_bender, miss_scream, muff_stomp, rail_crusher, ripple_lead, spicy_devil, squelch, stiff_spring, sub_tracker, super_jp, vowel_sync, wasp_sting — parâmetros nomeados em 0–1 |
| DanimanX/ReplicantTr8s | MIT © 2026 DanimanX | **O paralelo mais completo:** 128 factory kits (808/909/707/727/606/626/CR-78/FM) + 128 factory patterns (variações A–H) + **522 factory tones** (ACB + FM 2-op + PCM/sampler); dados em `Source/Firmware/TR8SFirmwareData.h` |
| santscho/Vinegar303 | MIT © 2026 | **CORREÇÃO: ZERO arquivos `.v303preset` no repo** — só o formato documentado + schema em Swift + 16 patterns de fábrica no estado do plugin. Formato reutilizável, nenhum preset para extrair |
| saustin2010/mpc-vst-open303 | GPL-3.0 | **13 presets confirmados** em `presets.json`: Init, Classic Acid, Squelch Lead, Deep Sub, Rubber Square, Plucky Saw, Long Sweep, Rat Acid, Distorted Square, Acid Screamer, Devilfish Snap, Devilfish Growl, Soft Attack Bass — valores 0–1 mapeáveis direto para patch RBR 303 |
| DanimanX/Replicant303Android | MIT © 2026 DanimanX | **NUANCE no "cofre de 512":** 8 bancos × 64 slots, mas **só o slot 0 de cada banco é curado** (Amber Line, Sub Level, Neon Run, Acid Rain, Blade Pulse, Rooftop Chase, Off World, Last Replicant); os 504 restantes são gerados proceduralmente (PRNG SplitMix32). Struct `Preset` em C++ + formato wire de 80 inteiros |

## Valores de fábrica já extraídos (não precisam medir)

- **`timbre-catalog-full.json` (81 timbres**, byte-idênticos nos 3
  binários de bateria: 808 idx 0–25, 909 26–41, 707 42–56, 727 57–71,
  606 72–80) + kits/patterns de fábrica nos 4 `*-koabank.json` (909: 9
  kits + 50 patterns; 808: 10+32; 707: 43+43; 303: 48 patches + 32
  patterns). Cada voz de kit carrega `timbre_id` + TUNE/DECAY/LEVEL/
  GAIN/PAN (0–255). Um conversor KoaBank→RBR lê os JSONs;
  `decode_koabank.py` é a base. Extração em
  `~/workspace/tools/roland-vst3-extraido/`.
- **"Offset" como parâmetro de SOM só existe no JV-1080 e no
  JUPITER-8** (CUTOFF/RESONANCE/ATTACK/RELEASE/VELOCITY SENSE OFFSET,
  endereços `00 22`–`26`, 1–127, default 64; `lfoOffset[0]/[1]`;
  JUPITER-8: CHORUS/FLANGER/MFX LFO EXT OFFSET, 0–255, default 128) —
  verificado nos `Script.xml`. **303/808/909/707 só têm offsets de UI**
  (`onStateOffset`/`offStateOffset`/`buttonOffset`, offsets de sprite).

## Decides — DECIDIDOS (o dono, 06/12/2026 17:33, "Aprovadas as três")

- **D-1 — 727/606 como timbres extras** (não máquinas): os timbres 727
  e 606 do catálogo (índices 57–80) entram no RBR como timbres extras
  das máquinas de bateria. Máquinas dedicadas 727/606 só depois, se o
  o dono quiser.
- **D-2 — Open303 como base de código** do motor fiel da 303 (filtro
  TeeBee + osciladores/envelopes), **com atribuição MIT** (manter
  `License.txt` + copyright Robin Schmidt em qualquer cópia). Antes de
  copiar código, confirmar a mesma licença no SourceForge original.
- **D-3 — os 512 como banco de fábrica na forma do gerador:** os 8
  padrões legados + o gerador procedural SplitMix32 com os nomes —
  **não como 512 presets curados, porque só 8 são curados** e 504 são
  gerados.

## O que só se mede no Windows do dono (plugins rodando)

Curvas Hz/ms/dB por trás das faixas 0–255; nomes dos 21 MFX / 7
reverbs / 4 delays do JV-1080; o que o BOOST faz por voz (808/909);
som dos 512 presets do JV-1080 e dos patches da JUPITER-8; choke
CH→OH e accent-que-alonga-o-decay na 909; CONDITION/CIRCUIT MOD na
JUPITER-8; RE-201 `repeatRate` em ms + decay da mola; VEG da 303 (3–4 s
vs 1230 ms — as fontes divergem); som exato das funções da 707.

## Skills relacionadas

- `reborn-criacao-mods-songs` para o guia prático de criar um mod harmonioso e a demo RBS dele, do zero à validação (usa este catálogo de timbres como ponto de partida).

## Onde está cada coisa

- Relatório: `research_notes/timbres-offsets-20261206/report.md` (§1
  offsets, §2 repos, §3 medir no Windows, §4 Decides).
- Clones (só leitura, nunca executar sem auditar):
  `~/workspace/src/Open303/`, `~/workspace/src/jc303/`,
  `~/workspace/src/ReplicantTr8s/`, `~/workspace/src/Vinegar303/`,
  `~/workspace/src/mpc-vst-open303/`, `~/workspace/src/Replicant303Android/`.
- Extração dos plugins Roland:
  `~/workspace/tools/roland-vst3-extraido/` (`decode_koabank.py` +
  JSONs). Spec dos circuitos:
  `research_notes/circuitos-replicacao/replicacao-circuitos.md`.
- Plano do staging/RBR: `memory/plugins-roland-plano.md` §6.
