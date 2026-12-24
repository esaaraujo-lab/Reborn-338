---
name: producao-techno-arvore
description: "MASTER navegável da árvore massiva de produção techno do Reborn 338 (análise de corpus 20/12/2026): mapa vertente→skill→receita→irmã, corpus por pasta, escolha de vertente por traits (nunca só BPM), rotas de produção e QC comum."
---

# producao-techno-arvore — MASTER da árvore de produção techno

Skill master de navegação (cima/baixo/lado) da árvore de produção
techno do Reborn 338, a partir da análise de corpus de 20/12/2026.
Não substitui nenhuma skill de vertente: aponta para onde ir,
em que ordem ler e como voltar. Fundamento de estilo em
`ia-techno` e `ia-hard-techno`; regra de ouro de produção em
`ia-producao-musical` §6; geração de patterns em `ia-patterns`;
fronteira com DnB/hard em `ia-hard-drums-bass`.

## Corpus medido (base da árvore)

- Total: 3216 arquivos únicos por SHA-256, 0 cópias entre pastas.
- 2634 RB40 analisados em todas as partes.
- 582 MIDI/SysEx ReBirth, com BPM vindo do tempo MIDI.
- Schranz é Hard Techno (regra da casa, não opinião de pasta).
- BPM sozinho nunca define estilo.
- Outliers de 270–500 BPM são codificação dobrada provável;
  usar medianas robustas, nunca a média crua nem o outlier.

| Pasta | Total | RB40 | MIDI/SysEx |
|---|---:|---:|---:|
| Techno | 393 | 388 | 5 |
| Minimal | 263 | 263 | 0 |
| Acid | 583 | 526 | 57 |
| Hard Techno | 29 | 29 | 0 |
| Schranz | 1747 | 1228 | 519 |
| Hardcore | 65 | 65 | 0 |
| Electro | 136 | 135 | 1 |
| **Total** | **3216** | **2634** | **582** |

Leitura da tabela: o corpus é dominado por Schranz; Hard Techno
de pasta é amostra pequena e não manda sozinho na receita hard
— para isso existe a receita medida própria em
`producao-hard-150-158`. Pasta é origem do arquivo, não veredito
de estilo: quem classifica é o trait ouvido/medido, não o rótulo.

## Mapa completo: vertente → skill → receita → irmã

| Vertente | Skill de produção | Receita central | Irmã(s) ao lado |
|---|---|---|---|
| Techno clássico | `producao-techno-classico` | four-floor melódico/harmônico, groove antes da parede | `producao-four-floor-melodico`, `producao-minimal-techno` |
| Minimal | `producao-minimal-techno` | poucos elementos, repetição hipnótica, espaço | `producao-techno-classico`, `producao-acid-303` |
| Acid | `producao-acid-303` | linha 303 protagonista, slide/accent como frase | `producao-pedal-grave-303`, `producao-schranz` |
| Hard Techno | `producao-hard-150-158` | parede four-floor, pedal grave, energia de pista | `producao-schranz`, `ia-hard-techno` |
| Schranz | `producao-schranz` | parede densa, hats e distorção, pedal, automação densa | `producao-hard-150-158`, `producao-hardcore-electro` |
| Hardcore | `producao-hardcore-electro` | impacto e agressividade acima do groove | `producao-schranz` |
| Electro | `producao-hardcore-electro` | máquina, síncope e timbre sintético em primeiro plano | `producao-techno-classico`, `producao-minimal-techno` |

Navegação:

- **Para cima:** desta master para o fundamento — `ia-techno`
  (vertentes e harmonização), `ia-hard-techno` (ramo hard),
  `ia-producao-musical` §6 (regra de ouro) e `ia-patterns`
  (geração de patterns).
- **Para baixo:** da vertente escolhida para a receita dela na
  tabela acima; a receita manda nos detalhes, esta master não.
- **Para o lado:** irmã da mesma linha quando o trait dominante
  muda no meio da faixa (ex.: acid que vira parede desce para
  `producao-schranz`; hard que abre melodia sobe para
  `producao-four-floor-melodico`).

## Escolher a vertente por traits (não por BPM)

Perguntar nesta ordem, ouvindo a referência ou a intenção:

- **Quem é o protagonista?** Linha 303 ácida → `producao-acid-303`.
  Melodia/harmonia sobre four-floor → `producao-techno-classico`
  com `producao-four-floor-melodico`. Quase nada, hipnose e
  espaço → `producao-minimal-techno`.
- **Qual é a textura da bateria?** Parede densa, hats contínuos
  e distorção como matéria → `producao-schranz`. Four-floor
  limpo e pesado, energia sem sujeira dominante →
  `producao-hard-150-158`. Impacto/agressividade como fim em si
  → hardcore em `producao-hardcore-electro`. Síncope de máquina
  e timbre sintético → electro na mesma skill.
- **Qual é o papel do grave?** Pedal grave sustentando a faixa
  → `producao-pedal-grave-303` atravessa acid, hard e schranz;
  é técnica transversal, não vertente.
- **BPM entra por último**, só como conferência de sanidade
  dentro da vertente já escolhida. BPM igual em vertentes
  diferentes não funde as vertentes; BPM fora da faixa esperada
  não reclassifica sozinho — conferir traits e outliers de
  codificação dobrada antes de qualquer conclusão.

## Rotas de produção (ordem de trabalho)

- **Rota vertente primeiro:** escolher pela tabela de traits →
  abrir a skill da vertente → receita dela → QC comum abaixo.
- **Rota bateria primeiro:** desenho e dono do bumbo em
  `producao-drums-808-909`; depois conferir se a vertente
  continua a mesma — trocar o dono 808/909 pode mudar a leitura
  da faixa sem mudar o BPM.
- **Rota 303 primeiro:** pedal em `producao-pedal-grave-303` ou
  linha ácida em `producao-acid-303`; bateria e parede entram
  depois, sem engolir a linha que define a vertente.
- **Rota estrutura primeiro:** arranjo, frases e automação em
  `producao-estrutura-automacao`, sempre sob a regra de ouro de
  `ia-producao-musical` §6 — frases irregulares e dessincronizadas
  por máquina, nunca troca mecânica de tudo ao mesmo tempo.
- **Rota melódica:** four-floor com melodia em
  `producao-four-floor-melodico`, fundamento em `ia-techno`;
  se a parede tomar a frente, migrar para o lado hard/schranz
  em vez de forçar o rótulo clássico.

## Onde moram as famílias vizinhas

- **Família hard:** `ia-hard-techno` (fundamento),
  `producao-hard-150-158` (receita medida) e `producao-schranz`
  (o ramo schranz do hard, maior pasta do corpus).
- **Família DnB / hard drums:** `ia-hard-drums-bass` guarda a
  fronteira — four-floor não vira DnB por ser pesado, e DnB não
  entra nesta árvore por compartilhar máquinas.
- **Família K's Groove:** mora ao lado da árvore como família de
  groove de referência; consultar pelo nome quando a intenção é
  groove, sem forçar encaixe em vertente do corpus.
- **Transversais (servem todas as vertentes):**
  `producao-drums-808-909`, `producao-pedal-grave-303`,
  `producao-estrutura-automacao`, `producao-four-floor-melodico`
  e `ia-patterns`.

## QC comum da árvore

- Vertente declarada por traits antes de produzir; se só o BPM
  justifica o rótulo, o rótulo está errado.
- Números citados vêm do corpus medido; outlier de codificação
  dobrada nunca vira meta de andamento.
- Um dono claro para o bumbo por seção; troca de dono 808/909 é
  decisão de arranjo, não acidente.
- Regra de ouro (`ia-producao-musical` §6) conferida por máquina:
  frases irregulares, automação viva, nada trocando tudo junto
  em ciclo mecânico previsível.
- Skill irmã conferida quando o trait dominante muda; migrar de
  receita no meio da faixa é válido, misturar receitas sem
  declarar não é.
- Ouvir a faixa inteira antes de declarar pronta; QC de trecho
  não aprova estrutura.

## Ramo produtores (mega skill)

`ia-hard-techno-produtores` (64 hard/schranz/industrial/hardgroove/acid/
neo-rave + `produtores-classicos.md`: Detroit/Berlin/minimal/acid clássico/
atual, obrigatórios PETDuo/O.B.I./Liebing/Cristian Varela/DJ Mahatma) ↔
vertente `producao-*` ↔ receita ↔ corpus medido. PETDuo em
`ia-pet-duo-hardtechno`.

Banco MIDI por produtor: 122 linhas completas (303-2+303-1) em reborn-338-samples `Midi/midi/bass-produtor/` + `blip-produtor/`, índice `Midi/produtores-midi.json` com knobs/FX por item.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

## Ramo C massivo DnB (21/12/2026)

`ia-drum-and-bass` ganhou ramo massivo ramificado:
`faixas-bem-avaliadas.md` (faixas mais bem avaliadas por subestilo —
darkstep/neurofunk/techstep/jungle/liquid/halftime — como base de
remix traduzível), `corpus-circle-humanmistake.md` (artista original
da Circuito Fechado, 166 BPM shuffle 108, trocas 1–4) e
`kits-midi-patterns-dnb.md` (drum-kits index 802 × MIDI stems ×
patterns, QC). Irmãs do ramo: `producao-dnb-two-step`,
`producao-halftime-85`, `producao-dnb-pesado`, `ia-dnb-kits`,
`ia-dnb-artistas-djs`; fusão `ia-hard-drums-bass` sem fundir ramos.
