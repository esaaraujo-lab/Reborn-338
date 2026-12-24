---
name: reborn-forks-web-ferramentas
description: "Forks OpenRB ramo web/coleções/ferramentas/CI/build: lovkov PWA, smldms CI Windows, monovolt, dengopaiv diagnóstico, coleções sem licença."
---

# Forks OpenRB — web / coleções / ferramentas / CI (15/12/2026)

Hub: `reborn-forks-openrb`. Relatório:
`~/workspace/forks-openrb/web-colecoes-ferramentas.md`. GPL-3.0 salvo
coleções (sem licença).

## Web — lovkov-ops/ORB-338X (prioridade)
AudioWorklet FIFO, PWA offline, IndexedDB (upload/download/autosave), FS
local (File System Access), touch (long-press=botão direito, 2 dedos
scroll/zoom), diálogos Rename/Delete/Share, zip web no release, CI verde.
Portar conceito/cherry-pick revisado (base −375). Crédito lovkov-ops.
Marcoticx/WebBuild: ponte MOD LAB→engine + página de teste da engine
(padrão útil); workflows duplicam upstream, não adotar.

## CI/build/packaging
- smldms: `midi-windows.yml` isolado, rolling windows-preview, publish
  script, setup ASIO — aproveitar workflow Windows.
- agentr303/monovolt: workflow macOS-arm, instalador NSIS, preview
  screenshot sem host — aproveitar; CLAP não (VST3-only).
- dengopaiv: win_diag/uia_tree/debug kit, portable zip, changelog no zip,
  manifests de coleções — ferramentas Windows.
- gitribs JUCE (ModLoader/PCF/Distort/Delay): só ideias UX (drag-MIDI,
  print TRAK, DAT/ISO); JUCE AGPLv3 — não importar código.
- deenbee Orb-Bass: módulos VCV + make_art.py — só se houver frente VCV.

## Coleções
rb-songs/rb-mods oficiais sem arquivo de licença, conteúdo de terceiros:
linkar/indexar com crédito, nunca incorporar como nosso. Forks
TheKikGen/twysto 0 ahead. peffre idem (rótulo GPL não limpa direito de
songs/mods de terceiros).

## Backlog — funções ainda não implementadas (prioridade)
P1 lovkov web PWA offline/IndexedDB/FS local/touch long-press/diálogos Share. P2 smldms CI Windows isolado+rolling preview, monovolt macOS-arm/NSIS/preview sem host, dengopaiv diagnóstico Windows/portable. P3 Marcoticx ponte MOD LAB/página teste engine, gitribs ideias drag-MIDI/print TRAK (sem JUCE), Orb-Bass VCV (se frente). Coleções: só link/índice creditado.
