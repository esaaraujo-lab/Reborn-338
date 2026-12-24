---
name: producao-roda-de-notas
description: "Roda de notas do Reborn 338 (20/12/2026): círculo de quintas + roda de Camelot como nó navegável da mega árvore — escolher/transpor tom das 303-1/303-2, harmonia baixo×kick×samples com altura, mixagem harmônica entre faixas/ramos A/B/C, modulação de energia +1/-1/relativa, tabela Camelot→raiz 303 e QC zero nota fora da escala. Base teórica em reborn-teoria-musical §10, sem duplicar."
---

# producao-roda-de-notas — Roda de notas (teoria aplicada)

Nó de TEORIA da mega árvore de produção: conecta os três ramos
(A hard `ia-hard-techno`, B techno/vertentes
`producao-techno-vertentes`, C DnB `ia-drum-and-bass`) pela
harmonia. A teoria completa (escalas, modos, acordes, círculo de
quintas, tabela Camelot, compatibilidade, afinação de kit) vive em
`reborn-teoria-musical` §1–§10 — esta skill NÃO duplica: ela é o
mapa de uso da roda dentro da produção, com receitas por ramo e QC.
Índice da árvore: `producao-techno-arvore`. Método/regra de ouro:
`ia-producao-musical` §6. Técnicas de som/mix: `producao-tecnicas`
(irmã deste nó). Geração de patterns: `ia-patterns`.

Regra de entrada: nenhuma faixa nasce sem código Camelot + modo
declarados (ex.: `6A frígio`). Kit, 303-1, 303-2, baixo/sub e
samples com altura respondem ao mesmo código. Sem código = faixa
não verificada (`reborn-teoria-musical` §10, D-4).

## 1. A roda em 30 segundos (resumo; detalhe §10 da base)

- Círculo de quintas: vizinhas diferem por UMA nota da escala.
  Horário = quinta acima (+1 Camelot, tende a levantar);
  anti-horário = quarta acima/quinta abaixo (−1, assenta/escurece).
- Camelot: número = posição no círculo, **A = menor, B = maior**.
  Mesmo número, outra letra = relativa (mesma escala, outro centro:
  troca de humor sem choque). Paralela (mesma tônica maior↔menor)
  NÃO é vizinha — difere 3 notas, não confundir.
- Compatibilidade, da segura à arriscada: mesma chave → ±1 mesma
  letra → relativa → +2 salto de energia (pico, não mistura longa)
  → diagonal ±1+letra (transição curta) → resto só com corte seco
  ou breakdown sem harmonia. ±6 = trítono entre tônicas, choque
  máximo.
- Modos não têm código próprio: registra-se código da tônica +
  modo ao lado (`4A frígio` ≠ `4A` eólio — o b2 muda a faixa).

## 2. Tabela Camelot → nota raiz da 303

Raiz = nota pedal/home da linha. Frequência do fundamental na
oitava grave de trabalho; MIDI da raiz grave sugerida para o pedal
(a linha pode viver 1–2 oitavas acima, a raiz não muda).

| Código | Tônica | Raiz pedal | MIDI | Fund. aprox. | Uso típico |
|---|---|---|---|---|---|
| 1A | Sol#m/Abm | G#1 | 32 | 51,9 Hz | escuro, raro |
| 2A | Ré#m/Ebm | D#2 | 39 | 77,8 Hz | neuro/techstep |
| 3A | Lá#m/Bbm | A#1 | 34 | 58,3 Hz | DnB sombrio |
| 4A | Fá m | F1 | 29 | 43,7 Hz | hard/schranz, raiz clássica |
| 5A | Dó m | C2 | 36 | 65,4 Hz | hard/techno, pedal forte |
| 6A | Sol m | G1 | 31 | 49,0 Hz | hard/techno, miolo útil |
| 7A | Ré m | D2 | 38 | 73,4 Hz | techno/DnB |
| 8A | Lá m | A1 | 33 | 55,0 Hz | universal, sem acidentes |
| 9A | Mi m | E2 | 40 | 82,4 Hz | acid/techno |
| 10A | Si m | B1 | 35 | 61,7 Hz | techno melódico |
| 11A | Fá#m | F#1 | 30 | 46,2 Hz | hard grave |
| 12A | Dó#m | C#2 | 37 | 69,3 Hz | acid escuro |
| 1B | Si | B1 | 35 | 61,7 Hz | raro em pista escura |
| 2B | Fá# | F#1 | 30 | 46,2 Hz | melódico |
| 3B | Ré b | C#2 | 37 | 69,3 Hz | melódico |
| 4B | Lá b | G#1 | 32 | 51,9 Hz | relativo de 4A |
| 5B | Mi b | D#2 | 39 | 77,8 Hz | relativo de 5A |
| 6B | Si b | A#1 | 34 | 58,3 Hz | relativo de 6A |
| 7B | Fá | F1 | 29 | 43,7 Hz | four-floor melódico |
| 8B | Dó | C2 | 36 | 65,4 Hz | melódico/eufórico |
| 9B | Sol | G1 | 31 | 49,0 Hz | melódico |
| 10B | Ré | D2 | 38 | 73,4 Hz | melódico |
| 11B | Lá | A1 | 33 | 55,0 Hz | melódico |
| 12B | Mi | E2 | 40 | 82,4 Hz | melódico |

- Miolo útil de pista escura: 4A–9A. Raiz abaixo de ~Fá1 vira só
  pressão sem nota; acima de ~Mi2 o sub afina e perde peso (§8).
- Escolher a raiz pelo kit quando o kit já existe: a tônica que
  exige MENOS pitch-shift nos samples tonais vence a favorita no
  papel. Pitch-shift > ±2 semitons muda caráter — trocar o sample.

## 3. Escolher e transpor o tom das 303-1/303-2

### Escolher (faixa nova)
1. Ramo + BPM primeiro (`ia-hard-techno` /
   `producao-techno-vertentes` / `ia-drum-and-bass`); tom depois.
2. Kit escolhido → medir fundamental de kick/toms/samples tonais →
   código do kit manda (§10: afinação de referência é sub+kick).
3. Sem kit ainda: escolher no miolo 4A–9A pelo caráter — 4A/5A
   peso e escuridão, 6A/7A groove, 8A neutralidade, 9A brilho
   acid. Modo: eólio padrão, frígio para mordida, dórico para
   groove menor com brilho (`reborn-teoria-musical` §1).
4. 303-1 e 303-2 no MESMO código por padrão: uma é pedal/baixo
   (`producao-pedal-grave-303`), outra é linha/blip
   (`producao-acid-303`). Divergência só deliberada: 303-2 na
   quinta (+1) como camada de tensão que resolve na tônica, ou
   relativa para abrir o breakdown — declarar no mapa da faixa.

### Transpor (pattern existente para outro tom)
- Transposição = somar o mesmo intervalo a TODAS as notas do
  pattern, mantendo accent/slide/gate. Na roda: mover de X para
  X±1 = ±7 semitons (ou ∓5, mesma classe de altura, outra oitava —
  preferir a direção que mantém a raiz no miolo grave).
- +2 na roda = +2 semitons (tom inteiro acima): a modulação de
  pico clássica, aplicada ao pattern inteiro de uma vez.
- Relativa A↔B: NÃO é transposição — é recentrar a mesma escala
  (pedal muda para a relativa, notas da escala ficam). Reescrever
  o pedal e os pontos de repouso, não somar intervalo.
- Ao transpor, revalidar: raiz nova dentro do miolo grave, kick/
  toms/sub ainda na tônica (ou transpor/afinar o kit junto),
  samples tonais do 707 ainda na escala. Transpor só a 303 sobre
  kit de outro tom = desafinação, não modulação.
- Patterns do banco MIDI já nascem com Camelot 1A–12A
  (`Midi/patterns.json`): escolher pelo código, transpor só se o
  kit mandar, e registrar o código final.

## 4. Harmonia baixo × kick × samples com altura

- **Kick**: fundamental da cauda na tônica (ou quinta/oitava).
  Kick 808 longo É nota de baixo — afina como baixo e ocupa o
  lugar do sub; não empilhar sub sustentado em outra nota.
  Kick 909 curto tem pitch fraco, mas cauda a semitom/trítono do
  sub ainda bate — conferir, não assumir.
- **Baixo/sub/303 pedal**: tônica no tempo forte; sustentados
  seguros = tônica, quinta, oitava. b3 e b7 como cor curta, nunca
  pedal. b2 só como mordida frígia curta e resolvendo.
- **Toms** (808/909/707 LT/MT/HT): graus da escala, arranjo
  descendente tônica–quinta–b3 (ex. 8A: HT=E, MT=C, LT=A) ou
  quinta–b3–tônica conforme o fill. Tom sustentado a semitom da
  tônica = defeito.
- **Samples com altura no 707** (riff, stab, vocal, cowbell,
  percussão tonal): nota fundamental dentro da escala e tuning a
  ±15–20 cents da nota-alvo; fora disso soa desafinado contra o
  sub mesmo "na nota certa". Medir e registrar nota+cents.
- **Intervalos graves proibidos sustentados**: b2, trítono,
  segunda maior, terça maior sobre kit menor (briga com a b3).
- Um dono do grave por vez: kick longo OU sub OU pedal 303
  sustentado — os outros encurtam, calam ou sobem de oitava
  (técnica em `producao-tecnicas`, layering/sub).

## 5. Mixagem harmônica entre faixas e entre ramos

A roda é a ponte entre ramos: chassis de um ramo + baixo de outro
+ drums/clímax de outro só funciona se os códigos conversam.

- **Dentro da faixa (Live PA, duas instâncias, troca de mod)**:
  mesma chave, ±1 ou relativa tocam juntos. Fora disso: cortar no
  breakdown, filtrar o grave de um lado (sem sub o choque some)
  ou declarar choque intencional.
- **Entre faixas (set/coleção)**: catalogar cada faixa/kit/mod com
  código+modo e andar pela roda: ±1 para fluir, relativa para
  trocar humor, +2 guardado para o pico, −2 para baixar
  (breakdown/fim). Sequência longa na mesma chave = monotonia
  harmônica; planejar o arco de códigos como se planeja o BPM.
- **Entre ramos**: A hard (4A–6A típico) → B techno (5A–9A, lado B
  no melódico) → C DnB (pedal, código = tônica do reese/sub) só
  se cruzam por vizinhança na roda. Ex.: faixa hard 6A recebe
  linha acid 6A/7A/6B; faixa DnB 3A recebe blip 3A/4A/2A — nunca
  importar pattern de outro ramo sem conferir o código dele.
- Troca de kit/mod no meio da faixa = modulação: motivo +
  preparação (breakdown, riser, corte) ou é desafinação (§8).

## 6. Modulação de energia pela roda

| Movimento | Intervalo | Efeito | Onde usar |
|---|---|---|---|
| +1 (mesma letra) | quinta acima | levanta, abre | virada de seção, entrada de camada |
| −1 (mesma letra) | quarta acima | assenta, escurece | respiro, volta ao groove |
| Relativa A→B | mesma escala | menor→maior, alívio/luz | breakdown melódico, four-floor |
| Relativa B→A | mesma escala | maior→menor, peso | queda para o drop escuro |
| +2 | tom inteiro acima | salto de energia audível | pico/drop único, não repetir |
| −2 | tom inteiro abaixo | baixa a energia | breakdown longo, outro |
| ±6 | trítono | choque máximo | só efeito declarado, corte seco |

- Modulação dentro da faixa segue a regra de ouro
  (`ia-producao-musical` §6): em frase irregular (3/5/7/11/13),
  dessincronizada por máquina — nunca todas modulando juntas a
  cada 8 compassos. Ex.: 303-2 sobe +1 no compasso 53, pedal
  acompanha no 61, kit troca no clímax escalonado
  (`producao-estrutura-automacao`).
- +2 repetido vira truque previsível: um salto de pico por faixa,
  preparado por tensão (filtro, riser, silêncio) e resolvido com
  a tônica nova firme no drop (`producao-tecnicas`, tensão/clímax).
- Modular sem mover kick/sub/toms junto quebra §4: ou o kit
  inteiro modula (troca de kit/mod no mesmo código novo), ou a
  modulação é só da camada aguda filtrada, sem grave.

## 7. Receitas por ramo

### A — Hard (`ia-hard-techno`, `producao-schranz`, `producao-hard-150-158`)
- Código 4A–6A, eólio ou frígio; harmonia = afinação do kick/sub.
- 303-1 pedal grave na tônica, 303-2 blip/linha na mesma chave;
  tensão vem de filtro/distorção, não de nota fora.
- Energia: +1 na virada, +2 uma vez no pico. Choque fora disso =
  lama distorcida. Kit especial do ramo: kits Especiais
  `listed:true` no índice drum-kits.

### B — Techno/vertentes (`producao-techno-vertentes`)
- 5A–9A eólio/dórico; acid (`producao-acid-303`) a 303 manda na
  chave e o kit afina por ela; minimal (`producao-minimal-techno`)
  um código só, movimento por filtro; clássico
  (`producao-techno-classico`) pode visitar o lado B (relativa);
  four-floor melódico (`producao-four-floor-melodico`) vive de
  relativa A↔B e progressões que andam (`reborn-teoria-musical` §2).
- Energia: ±1 e relativa como respiração; +2 raro e melódico.

### C — DnB (`ia-drum-and-bass`, `producao-dnb-two-step`, `producao-halftime-85`)
- Código = tônica do reese/sub; two-step/neuro ficam no pedal,
  liquid usa relativa e progressão. 303 entra como blip/lead na
  mesma chave ou ±1, nunca brigando com o reese no grave.
- Halftime 85 é a ponte: mesmo código da faixa DnB ou ±1 permite
  cruzar para hard/techno sem choque — é a dobradiça entre ramos.
- Energia: +1/+2 no drop; −2 ou relativa no breakdown.

## 8. QC da roda (zero nota fora da escala)

- [ ] Código Camelot + modo declarados no mapa da faixa/kit/mod?
- [ ] Toda nota de 303-1/303-2 dentro da escala do código+modo
      (conferir pattern a pattern, incluindo transposições)?
- [ ] Pedal/repousos na tônica (ou quinta/oitava declarada)?
- [ ] Fundamental do kick (cauda) na tônica/quinta/oitava?
- [ ] Toms LT/MT/HT em graus da escala, sem semitom sustentado?
- [ ] Samples tonais do 707 medidos (nota+cents), dentro da
      escala e a ±15–20 cents do alvo?
- [ ] Um só dono do grave sustentado por vez (§4)?
- [ ] Modulações no mapa: movimento, compasso irregular,
      preparação — e kit/sub acompanhando ou camada sem grave?
- [ ] Patterns importados de outro ramo/banco MIDI com código
      compatível (mesma/±1/relativa) ou transpostos e registrados?
- [ ] Ouvido final: mutar drums 8 compassos — 303+sub sozinhos
      soam uma tonalidade só? Se brigam, a roda foi furada.

Nota fora da escala só com motivo declarado (mordida frígia b2,
dominante da menor harmônica, choque ±6 de efeito) e resolução à
vista. Fora isso é defeito, não estilo.

## 9. Referências cruzadas

- `reborn-teoria-musical` — base: §1 escalas/modos, §2 acordes,
  §8 escolher tonalidade, §10 círculo/Camelot completo.
- `producao-tecnicas` — irmã deste nó: som, layering, EQ, FX,
  automação, tensão/clímax, master, pista.
- `producao-techno-arvore` — mapa da mega árvore (A/B/C).
- `ia-hard-techno` (A), `producao-techno-vertentes` (B),
  `ia-drum-and-bass` (C) — ramos que este nó conecta.
- `ia-producao-musical` §6 — regra de ouro anti-mecânica.
- `producao-pedal-grave-303`, `producao-acid-303`,
  `producao-drums-808-909`, `producao-estrutura-automacao` —
  transversais que aplicam a roda.
- `ia-patterns` — geração de patterns já ciente de escala/código.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (802 kits, especiais por ramo `listed:true`), `ia-hard-kits` (196), `ia-dnb-kits` (250). Escolher kit pelo código Camelot do índice; kit sem código = não verificado.
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`; banco base em `Midi/patterns.json` com Camelot 1A–12A por pattern.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`); teoria `producao-roda-de-notas`/`reborn-teoria-musical`, técnicas `producao-tecnicas`.
