---
name: ia-dnb-kits
description: "250 kits DnB analisados, cada kit uma skill individual extensa e interconectada (subestilo, Camelot, slots, receita, par hard techno, QC), navegavel cima/baixo/lado para produzir DnB e Hard Drums & Bass no Reborn 338."
---

# ia-dnb-kits — cada kit DnB e uma skill

Ordem 20/12/2026: analisar os kits de DnB, cada kit vira skill individual extensa e interconectada com as skills do estilo, para juntar estilos e criar estilo novo. Sao **250 kits** `DnB - Black Tie ...` do indice drum-kits v2, um arquivo por kit em `kits/<slug>.md`, indice machine-readable em `index.json`.

## Navegacao (cima -> baixo -> lado)
- **Cima (estilo):** `ia-drum-and-bass` (14 subestilos, harmonia, sound design) e `ia-hard-drums-bass` (fusao com hard techno).
- **Baixo (kit):** arquivo individual do kit — slots reais, Camelot, receita, par hard, QC.
- **Lado (irmaos):** kits do mesmo subestilo linkados no fim de cada arquivo; artistas/DJs em `ia-dnb-artistas-djs`; producao em `ia-producao-musical`; masterizacao por voz em `reborn-masterizacao-voz-kits-mods`.

## Kits por subestilo
- **Atmospheric**: 5 kits
- **Dancefloor**: 15 kits
- **Darkstep**: 5 kits
- **Deep**: 15 kits
- **Drumfunk**: 5 kits
- **Halftime**: 10 kits
- **Hardstep**: 5 kits
- **Jump Up**: 20 kits
- **Jungle**: 60 kits
- **Liquid**: 30 kits
- **Neurofunk**: 30 kits
- **Ragga Jungle**: 20 kits
- **Rollers**: 20 kits
- **Techstep**: 10 kits

## Regras que valem para todos
- Kit diferente por maquina e de proposito; nao trocar kit nem apagar lane para resolver briga — mix/master por voz.
- Masterizacao por voz ja assada no sample do pack; nao retratar (dobra o tratamento).
- FX dedicado por maquina, nunca FX geral no Master; PCF em drums suave/leve.
- Regra de ouro: producao perfeita sem soar IA — sem grade de 8, frases irregulares dessincronizadas, QC medindo trocas por maquina.
- Analise de cada kit vem do indice (slots/tamanhos/Camelot); ouvido no app e o QC final.

## Revisao 20/12/2026 — comunidade x nossos (medido)
Relatorio completo em `~/workspace/dnb-mods-analise/relatorio.md`.
- Comunidade: 318 kits, so 6 declarados DnB pelo nome (3 com style),
  50% incompletos (sem 24+21), samples curtos/secos (BD 0,21 s).
- Nossos DnB: 250 completos, BD 0,40 s/+2 dB RMS, mas reuso de
  sample 86% (variedade nominal > sonora) e CHH 909 quente
  (peak mediano -2,6 dB, alvo hats ~-6) — domar nos pais.
- Hard DnB: 24 completos, reuso 25%, 909 BD RMS -8,9 (maior soco);
  808 herdada do pai DnB soa igual — orientacao inversa muda pouco.
- 296 kits sem style: etiquetar para download por estilo enxergar
  a comunidade, nao so os nossos.
