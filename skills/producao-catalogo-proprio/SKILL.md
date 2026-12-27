---
name: producao-catalogo-proprio
description: "Ramo catálogo próprio / casa (20/12/2026): analise medida de todas as musicas proprias e referencias da pasta (109 RBS unicos), mods/samples do indice drum-kits, 14 kits especiais por ramo A/B/C/Hard DnB/artistas reaproveitando samples masterizados do pack, conexao as 3 bibliotecas (kits, MIDI, patterns). Kits por maquina dele sao intencionais — nunca trocar; resolver mix/master por voz. Regra de ouro em ia-producao-musical."
---

# producao-catalogo-proprio — ramo do produtor (casa)

Metodo e regra de ouro (frases irregulares 3/5/7/11/13 dessincronizadas,
knobs 303 assimetricos, bassline fiel no remix, QC medido de trocas):
`ia-producao-musical` — nao redefinir aqui. Arvore A/B/C e familias:
`producao-techno-arvore` + relatorio do corpus. Este ramo e a ficha do
catalogo proprio e a ponte kits especiais <-> musicas novas/remixes.

## 1. Corpus analisado (20/12/2026, todas as partes)

Pasta do catálogo próprio em `songs/` (incl. subpastas por aka): **119
arquivos, 110 unicos SHA-256 (9 duplicados, todos copias raiz x subpasta do aka/
das versoes DJ/FX), 109 RBS unicos analisados** com o analisador
(`composer/target/release/analyze`: BPM/compassos/shuffle/mod, 303-1/2
patterns/notas/slides/accents/pedal/params, 808/909 patterns e pattern
dominante bd/sd/ch/oh, TRAK eventos e sel/gaps por maquina, mixer) + 1 MIDI.
Ficha completa por faixa: `producao-todos/analise-catalogo-proprio.txt`.

| Familia | n | BPM med (faixa) | Compassos med | Mod dominante |
|---|---|---|---|---|
| Proprias (DJ/normal/hard 4-decks/FX) | 16 | 155 (127-170) | 272 | mod ragga jungle da casa (10) |
| Sampler-techno (prefixo da casa) | 44 | 142,5 (127-149) | 240 | Standard ReBirth (34) |
| DnB/Hard DnB referencias (>=160) | 23 | 176 (160-190) | 235 | Pitch Black Edition 2.0 (7) |
| Referencia DnB/four-floor | 21 | 125 (60-170) | 164 | variado (4 DnB, 17 four-floor) |
| Outras proprias/refs | 5 | 144 (132-158) | 184 | Standard/Pitch Black |

Global (109): BPM med 144, compassos med 235, shuffle med 48.
303-1: pats med 10, notas 63, slides 16, accents 13, pedal med 41%
(top C em 78/109). 303-2: pats 10, notas 43, slides 13, accents 6,
pedal med 60% (top C 84/109) — 303-2 segura o grave, 303-1 responde.
808 pats med 13, 909 pats med 21. Sel (trocas) med por maquina:
303-1 39, 303-2 30, 808 27, 909 43 — estrutura viva, nao grade.
Pattern dominante mais comum: 909 four-floor `X...X...X...X...` com
ch/oh vivos (13) e 808 camada `bd x... / sd ..x.....x / oh 16avos`
(12, o desenho da casa); 808 vazia em 27 (909/303 carregam);
two-step 909 `bd X.....X.X.....X. sd 2/4` em 4+3 (Terracotta/Ebass).

**Kits por maquina sao intencionais** (ordem 20/12): kit 808 != kit 909
na mesma faixa e escolha, nunca "corrigir" trocando kit. Desequilibrio
resolve-se na mix/master por voz (`reborn-masterizacao-voz-kits-mods`,
strips por voz, um kick dono — `producao-drums-808-909`).

## 2. Mods/samples — indice drum-kits (medido por programacao)

`reborn-338-samples/drum-kits/index.json` v2, pack masterizado por voz
(`pack/<sha>.aif`, treatment `[0,0,0]` em todo slot — assar de novo
dobra; 707 fora do indice, biblioteca propria):

- Antes dos especiais: **788 kits** (869 mods, 788 tocaveis), 755 com
  808, 738 com 909, **31.499 referencias de slot, 10.833 samples unicos**,
  3.318 samples reusados em >1 kit. Reuso maximo 262-270x = sample
  canonico/Standard embutido em centenas de mods (808 BD/SD1/CH/OH).
- Slots: 808 = 24 (BD, SD1-5, N1-4, CB, CH, OH, CY, CL, CP, HC, HT,
  LC, LT, MA, MC, MT, RS), 909 = 21 (BD1-4, SD1-5, SDN1-3, LT/MT/HT,
  CHH, OHH, CCY, RCY, RS, HC). Cobertura por slot 665-721 kits.
  Slots duplos 808 (LC/MC/HC/CL/MA) = riff/stab, nao bateria
  (`reborn-samples`, mapa de 46 slots em `reborn-criacao-mods-songs`).
- Metricas medianas: 808 peak -1,75 dB/RMS -17,0/crest 14,8/centroide
  1666 Hz/sub60 0,06; 909 peak -1,49/RMS -16,3/crest 14,4/1921 Hz/0,12.
- Mods declarados nas 109 faixas: 41 nomes; Standard ReBirth 38 e
  Pitch Black Edition 2.0 10 **nao estao no indice** (Standard e o kit
  de fabrica do app; Pitch Black ausente — limite declarado, nao
  inventar sample). Os demais 39 estao (Ragga Jungle Nova/Ultra,
  Orbit 2.0, IQ mod, minimod, Trancer, Millennium, Wrath Cannon...).
- Familias do indice: DnB 250, casa 196, Hard Drum & Bass 24,
  comunidade o resto. `listed`: comunidade `false`, nossos/especiais
  `true` (picker filtrado, frente de dev 20/12).

## 3. Kits especiais (14, 20/12/2026, listed:true)

Composicao: consenso por slot (sample mais votado naquele
maquina+slot entre os doadores; empate = doador prioritario), so
samples ja masterizados do pack, slot/tipo certo, treatment `[0,0,0]`,
slots completos (808=24, 909=21; faltante preenchido por consenso
global e declarado em `filled_slots_consenso_global`). Kit que sairia
identico ao doador troca 4 slots nao-core pelo 2o voto. Campos novos:
`listed:true`, `origin:"especial-2026-12-20"`, `branch`, `donors`,
`donor_count`, `uso`. Schema v2 intacto; `counts.kits` 788->802
(`mods_playable` segue 788: especial nao e mod). 707 nao entrou:
indice nao suporta (biblioteca propria).

| Kit | Ramo | Maq | Doadores (mods reais das faixas/corpus) |
|---|---|---|---|
| Especial Hard Schranz 909/808 | A-hard-schranz | 909+808 | Schranz, Wrath Eruption, Atomic Riot, hard da casa * |
| Especial 4-decks 155 909/808 | A-hard-4decks | 909+808 | Ragga Jungle Nova/Ultra, Wrath Eruption, Atomic Riot |
| Especial Techno Classico 909 | B-techno | 909 | TechnoBox mkII, Millennium, Trancer, Nord Beat, Techno |
| Especial Acid 303 808 | B-acid | 808 | Acid Glyph, Poison-Box, Millennium, Acid Eruption |
| Especial Minimal 909 | B-minimal | 909 | minimod, TechnoBox mkII, Millennium |
| Especial DnB Two-Step 909/808 | C-dnb-two-step | 909+808 | IQ mod, Orbit 2.0, Ragga Nova/Ultra, Rollers Nebula |
| Especial Halftime 85 808 | C-halftime | 808 | Trancer, 030 microdot v100, Millennium, IQ mod |
| Especial Hard DnB 909/808 | C-hard-dnb | 909+808 | 24 Hard Drum & Bass * + Orbit 2.0 |
| Especial hipnótico-seco 909 | hipnotico-seco | 909 | consenso canonico do indice (faixas em Standard) |
| Especial Method Sampler 808 | artista-method | 808 | consenso canonico do indice (faixas em Standard) |

Uso: musica nova/remix escolhe o par do ramo (909 esqueleto + 808
camada, um kick dono), pattern da familia (`producao-hard-150-158`,
`producao-schranz`, `producao-techno-classico`, `producao-acid-303`,
`producao-minimal-techno`, `producao-dnb-two-step`,
`producao-halftime-85`, `ia-hard-drums-bass`, `producao-hipnotico-seco`,
`producao-sampler-techno`) e QC da regra de ouro antes de
entregar. Kit especial nao substitui kit indicado pelo produtor numa
faixa existente — e biblioteca para faixa nova.

## 4. As 3 bibliotecas (navegacao)

1. **Kits**: `drum-kits/index.json` (802 kits, pack por sha) +
   `ia-hard-kits` (196), `ia-dnb-kits` (250), `reborn-kits-808-909`.
2. **MIDI**: `Midi/index.json` + `Midi/produtores-midi.json` (122
   linhas 303) + `Midi/stems-midi.json` (363 stems 808/909/707/303) —
   581 .mid; assinatura de estilo, nao transcricao.
3. **Patterns**: `ia-patterns` (motor offline, standalone+web; VST fora
   de IA) + familias `producao-*` acima. Teoria/Camelot:
   `reborn-teoria-musical` §10 antes de gerar.

Limites: Pitch Black/Standard fora do indice; metricas dos especiais
sao mediana dos doadores (sample real, metrica herdada — remedir se o
app passar a exibir); ouvido do produtor e o QC final de kit novo.

## Bibliotecas conectadas (kits × MIDI stems × patterns)
1. Kits/samples: `reborn-338-samples/drum-kits/index.json` (802 kits; 14 Especiais `listed:true`; comunidade sob demanda) + `ia-hard-kits`/`ia-dnb-kits`.
2. MIDI stems: `reborn-338-samples/Midi/midi/` + `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json` (581 .mid).
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus.

## Lote 1 Drive (23/12/2026) — kits e faixas da biblioteca

Regra nova: cada RBS novo vira kit 808+909 próprio publicado antes
da faixa. Lote 1 (EDMWorkFiles, 27 analisados): kits **Especial
Subterraneo Drive 808/909** (hard) e **Especial Arp de Vidro Drive
808/909** (techno), índice 812 kits, commit 239e5de
(reborn-338-samples). Faixas DJ ~7min em your_files: *Subterraneo*
152 BPM/266 compassos e *Arp de Vidro* 140 BPM/245, Sol menor,
regra de ouro medida (gaps mult-8 = 0, clímax único escalonado),
chunks MBUS/MSTR/VSTR por canal/voz, RKIT/GLOB gate PASS, provas
MP3 −11,1/−10,2 LUFS TP −0,69/−0,78. Detalhe de papéis/agrupamento:
`ia-estilos` § Lote 1 executado; drums: `producao-drums-808-909`.
Não subiu para rb-songs (ordem do lote).
