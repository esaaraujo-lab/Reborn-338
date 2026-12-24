---
name: ia-manual-rebirth
description: "Como o ReBirth RB-338 original funciona, baseado no manual oficial da Propellerhead (Owner's Manual 2.0.1, 1998, © Propellerhead Software). Fonte convertida: ~/workspace/tools/pdf-to-md/converted/rebirth-2.0.1-manual.md (archive.org)."
---

# ia-manual-rebirth — Manual do ReBirth RB-338 original (Reborn AI)

Como o ReBirth RB-338 original funciona, baseado no manual oficial da Propellerhead (Owner's Manual 2.0.1, 1998, © Propellerhead Software). Fonte convertida: `~/workspace/tools/pdf-to-md/converted/rebirth-2.0.1-manual.md` (archive.org).

## O que é

- ReBirth RB-338: duas TB-303, uma TR-808 e uma TR-909 (a 909 entrou na v2.0), mixer, PCF, Delay, Distortion, Compressor e Master — simulação digital com permissão escrita da Roland.

## Song Mode vs Pattern Mode

- **Pattern Mode:** toca o pattern selecionado em loop; troca de pattern na hora.
- **Song Mode:** toca a song — sequência de patterns por barra, com Record (grava trocas de pattern e movimentos de knob).
- Foco (Focus Bar): a fileira com foco recebe o teclado do computador e os controles.

## Programar patterns

- **Ritmo (808/909):** grade de 16 passos por instrumento; clicar liga/desliga o passo; tap recording; a 909 tem flam (batida dupla com intervalo curto).
- **Synth (303):** pitch por passo + gate, accent e slide; programação por step, não por teclado ao vivo.
- **Mixer:** 4 canais (303, 303, 808, 909) + sampler, com level, pan e sends (DLY/DIST/PCF/COMP) por canal.

## Efeitos

- **PCF (Pattern Controlled Filter):** filtro com pattern próprio (frequência, ressonância, amount, decay, modo LP/BP).
- **Delay:** comprimento em semicolcheias, pan e feedback; triplet ou semicolcheia.
- **Distortion:** deixa o som mais sujo e pesado (amount = intensidade, shape = tipo de corte).
- **Compressor:** ratio e threshold no bus.
- **Master:** volume geral e medidores.

## MIDI, Mods e ReWire

- **MIDI:** duas coisas — tocar/controle remoto (knobs por CC, seleção de pattern por nota) e sincronizar (clock).
- **Mods (`.rbm`):** trocam samples e a cara do painel; ficam na pasta Mods, "Scan for New Mods" no menu Mods; dá para criar o próprio mod.
- **ReWire:** ReBirth como instrumento no Cubase VST (áudio por ReWire, transporte sincronizado).

## Para o motor (`ia-patterns`)

- O gerador respeita este manual: 16 passos, pattern por instrumento, song = sequência de patterns, efeitos com os parâmetros acima.
- Nada fora do manual entra como "comportamento original" — o resto é extensão do Reborn, marcada como tal.

## Procedimento de consulta

1. Dúvida de comportamento original → localizar aqui (Pattern/Song, mixer, FX, MIDI, mods) e na fonte convertida citada no topo.
2. Comportamento fora do manual = extensão do Reborn, marcar como tal, nunca como original.
3. Ao gerar (`ia-patterns`), respeitar 16 passos, pattern por instrumento e song como sequência de patterns.

## Relacionadas

- `ia-patterns` — motor que respeita o manual.
- `openrb-orb-acid` — codebases.
- `manuais-roland` — manuais Roland.
