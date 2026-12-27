---
name: producao-hipnotico-seco
description: "Produção estilo hipnótico-seco no Reborn 338, a partir do corpus medido de 49 arquivos únicos: techno hipnótico seco a 140–146 BPM, kick 909 four-on-the-floor dono da parede, sd/ch/oh quase sempre vazios, duas 303 fechadas em pedal com slides ~50%, pattern único por 303, estrutura por seleção de drums e mutes, quase sem automação de knob. Receita de faixa nova sem copiar pattern, correção do estático pela regra de ouro e QC."
---

# Produção hipnótico-seco — Reborn 338

Ramo de estilo da árvore de produção techno (`producao-techno-arvore`),
vizinho de `producao-techno-classico` e `producao-minimal-techno`. hipnótico-seco é
hipnose por subtração extrema: parede seca de kick, duas 303 fechadas em
pedal que nunca mudam de pattern, faixa acontecendo só na entrada/saída
dos drums. Quem reconhece o estilo é o vazio, não o BPM.

## 1. O corpus em números (n=49)

49 arquivos, 49 únicos por SHA-256, 0 cópias. Estilos declarados: Techno
44, Hard Techno 2, House/Minimal/Trance 1 cada. Análise completa em
`producao-todos/analise-hipnotico-seco.txt`. Quando há dois valores, são 303-1/303-2.

| Métrica | Valor medido |
|---|---|
| BPM | 140–146, todos; mediana 140 |
| Compassos | mediana 196 (115–470) |
| Shuffle | 64 |
| 909 bd | four-on-the-floor `X...X...X...X...` em 47/49 |
| 909 sd | quase sempre vazio; pattern dominante vazio em 43/49 |
| 909 ch/oh | patterns dominantes vazios |
| 808 bd | pattern dominante vazio em 17/49 (camada, não dono) |
| 303-1 | notas med 289, slides 52%, accents 45%, pedal em C 48%, cutoff med 27 |
| 303-2 | notas med 335, slides 50%, pedal 65% |
| Seleção de pattern | 303 med 1/1; drums sel med 20/25 |
| Automação (trak) | knobs 303 med só 9/9 eventos |

Leitura: pattern único por 303 (sel 1/1), estrutura inteira por seleção
de drums (20/25) + mutes, automação quase inexistente (9 eventos de knob
por 303 em ~196 compassos = estático por desenho). Pedal domina as duas
linhas, slides em metade das notas, cutoff fechado: 303 é textura grave
deslizante, não lead.

## 2. Assinatura sonora

- **Parede seca:** kick 909 four-on-the-floor é o único elemento rítmico
  garantido; sem sd (43/49) nem ch/oh dominantes, nada marca contratempo
  ou offbeat. O groove é o pulso nu contra o deslize das 303.
- **808 como camada:** bd 808 vazio como dominante em 17/49 — quando entra,
  reforça ou pontua por baixo do 909, nunca assume o four-on-the-floor.
- **303 fechada em pedal:** cutoff med 27, raiz repetida, slides 50–52%,
  accents 45% na 303-1; melodia é inflexão sobre o pedal
  (`producao-pedal-grave-303`).
- **Estático hipnótico:** um pattern por 303, knobs parados; hipnose da
  repetição exata, risco de a faixa não ter arco.

## 3. Mods declarados e cruzamento com os nossos kits

Mods declarados: Standard ReBirth 23/49, Plasmafire 3, minimod e Pitch
Black 2 cada, resto 1 cada (Detroit Bass, Matija's Minimal, HouseMOD...).
O caráter pede mod seco/standard-like: kick 909 limpo e dono, 303 fechada
sem coloração exótica. Mod de assinatura forte quebra a parede seca mesmo
com os patterns certos.

Contagens conferidas nos índices nossos (20/12/2026):

- `src/rb-mods/mods/`: 869 arquivos no topo, 861 `.rbm`, mais 450 capas em
  `covers/` dos kits próprios hard/DnB.
- Índice drum-kits v2 (`src/reborn-338-samples/drum-kits/index.json`):
  869 mods, 788 tocáveis/kits; 446 kits próprios hard/DnB nomeados, dos
  quais 251 com DnB no nome.
- Skills de kits: `ia-hard-kits` 196 kits hard (hard techno moderno 114,
  industrial 54, neo-rave 17, schranz 7, acid hard 4); `ia-dnb-kits` 250
  kits DnB. Plasmafire e minimod existem no índice drum-kits — dá para
  reproduzir o timbre declarado sem sair do acervo.

Quais famílias reproduzem o hipnótico-seco:
- **Hard seco (serve):** dos 196 de `ia-hard-kits`, preferir hard techno
  moderno e acid hard com kick 909 seco e curto; industrial/schranz só sem
  kick distorcido ou cauda longa — parede seca não aceita sujeira.
- **DnB (não serve como base):** os 250 de `ia-dnb-kits` são para
  break/two-step, sd presente e hats vivos — o oposto do vazio 43/49. No
  máximo um kit DnB seco como camada 808 pontual, sd/ch/oh mutados.
- **Standard-like (referência):** na dúvida, Standard ReBirth ou
  Plasmafire/minimod do índice: é o que 23/49 + 3 + 2 do corpus declara.

## 4. Receita — faixa nova estilo hipnótico-seco (sem copiar pattern)

Nenhum pattern do corpus é copiado: os números são alvo estatístico, a
linha é escrita nova (`ia-patterns`). Base em `ia-techno` e
`ia-producao-musical` §6; drums em `producao-drums-808-909`.

1. **Grade:** 140–142 BPM (mediana 140; teto do corpus 146), shuffle 64,
   ~196 compassos como alvo de duração, mod seco/standard-like.
2. **Parede:** 909 bd `X...X...X...X...` do primeiro ao último compasso
   útil. sd vazio, ch/oh vazios como estado normal — hat só como evento
   raro de transição, nunca como camada contínua.
3. **Camada 808:** bd 808 entra/sai por seleção/mute reforçando o pulso
   ou marcando virada; fora na maior parte da faixa (vazio dominante em
   17/49 é o espírito, não obrigação literal).
4. **303-1:** um único pattern, pedal na raiz ~48% das notas, slides ~52%,
   accents ~45%, cutoff parado em torno de 27. Notas na casa das 289
   medidas é densidade da faixa, não meta por pattern.
5. **303-2:** um único pattern, pedal mais fundo (~65%), slides ~50%,
   contraponto grave à 303-1 — as duas deslizam sobre a mesma raiz.
6. **Estrutura:** seleção de drums na casa de 20/25 patterns + mutes por
   máquina; 303 sel 1/1 a faixa inteira. É a entrada/saída de 808, hats
   raros e mutes das 303 que desenha intro, corpo e saída.

## 5. Corrigir o estático sem perder a hipnose (regra de ouro)

O defeito do modelo é o estático total: 9/9 eventos de knob e pattern
único sem arco viram loop, não faixa. Correção pela regra de ouro de
`ia-producao-musical` e `producao-estrutura-automacao`, sem trair a assinatura:

- **Frases irregulares:** mudanças de seleção/mute em frases de 3/5/7/11/13
  compassos, dessincronizadas por máquina — nunca tudo junto a cada 8.
  O pattern da 303 continua único; quem fraseia é a parede.
- **Automação mínima e assimétrica:** sair dos 9/9 eventos para uma
  respiração lenta de cutoff/resonance a cada 1–3 compassos no clímax,
  voltando ao fechado (~27) no corpo. Hipnose é o estado normal; a
  abertura é o evento.
- **Clímax por adição mínima:** o pico é 808 cheio + as duas 303 juntas +
  um hat raro, não uma máquina nova. Se o clímax precisa de sd para
  funcionar, a faixa já saiu do estilo.
- **Contraste:** onde `producao-sampler-techno` trabalha variação
  e energia, aqui variação é subtração programada — tirar a 303-2 por 5
  compassos vale mais que qualquer fill.

## 6. QC

- [ ] BPM 140–146, shuffle 64, duração na casa dos 196 compassos.
- [ ] 909 bd four-on-the-floor presente como dono; sd/ch/oh vazios ou
      raros — se sd marca 2 e 4, não é hipnótico-seco.
- [ ] 808 é camada que entra/sai, nunca substitui o 909.
- [ ] Um pattern por 303 (sel 1/1); estrutura só por drums (sel ~20/25)
      e mutes; nenhum pattern copiado do corpus.
- [ ] Pedal ~48%/65%, slides ~52%/50%, accents ~45% na 303-1, cutoff
      fechado (~27) como estado normal.
- [ ] Mod seco/standard-like ou kit hard seco de `ia-hard-kits`; nenhum
      kit DnB como base; kick sem distorção/cauda que suje a parede.
- [ ] Regra de ouro medida: mudanças de seleção/mute fora dos múltiplos
      de 8, máquinas dessincronizadas, automação presente mas mínima,
      clímax por adição mínima — estático corrigido, hipnose intacta.
- [ ] Ouvir a faixa inteira: se algum trecho soa como loop esquecido,
      falta frase; se soa cheio, sobrou elemento. Cortar antes de somar.

## 7. Referências cruzadas

`producao-techno-arvore` (mãe), `producao-techno-classico`, `producao-minimal-techno`, `producao-sampler-techno` (contraste), `ia-techno`, `ia-producao-musical` §6, `ia-patterns`, `producao-pedal-grave-303`, `producao-drums-808-909`, `producao-estrutura-automacao`, `ia-hard-kits`, `ia-dnb-kits`.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

