---
name: ia-hard-techno-produtores
description: "Curadoria de produtores e DJs de hard techno por família (schranz, industrial, hardgroove/raw, acid hard, neo-rave/moderno, fronteiras EBM/psy/bounce): 89 atos produtores em produtores.md e 30 DJs em djs.md (22 contados só como DJ nesta curadoria + 8 de overlap declarado com a lista de produtores), com estilo, peso 1-5, BPM típico, assinatura sonora e técnica traduzida ao Reborn 338 (303/808/909/707, kits diferentes de propósito por máquina, mix/master por voz). Usar para escolher referência de timbre, montar kit/mod hard techno com identidade, ou decidir técnica de arranjo/Live PA sem copiar melodia, sample ou gravação de nenhum artista."
---

# Hard Techno — produtores e DJs (curadoria por família)

Ramo de referências do hard techno para o Reborn 338. Esta skill responde
**quem faz o quê, com que peso e BPM, e como traduzir a técnica** para as
quatro máquinas (303/808/909/707). Ela não repete a teoria dos subestilos:
isso vive em `ia-hard-techno` (kick = baixo, rumble, checklist por slot) e o
resumo rápido de BPM/baixo/bumbo/303 por estilo vive em `ia-estilos`.

## Arquivos desta skill

- `produtores.md` — **89 atos produtores** (linhas `| P01 |` … `| P89 |`; P65–P88 madrugada 21/12/2026, seção G; P89 hard-zaag perfil 25/12/2026, seção H),
  agrupados por família, com estilo, peso, BPM típico, assinatura e técnica
  Reborn por ato.
- `djs.md` — **30 DJs** (linhas `| D01 |` … `| D30 |`): técnica de set,
  seleção, energia e tradução para arranjo/Live PA.
- `produtores-classicos.md` — **expansão mega skill (20/12/2026)**: obrigatórios verificados (hard 4-decks, O.B.I., Chris Liebing, Cristian Varela, DJ Mahatma = Andreas Wiegand → Andomat 3000) + Detroit pioneiros, Berlin/dub, minimal/microhouse/romeno, acid clássico, hardgroove/Espanha e atual — cada um com ramo do corpus .rbs (`producao-*`).
- Este `SKILL.md` — método de contagem, mapa de famílias, matriz de tradução
  por máquina e regras de kit/mix por voz.

Contagem verificável (na pasta desta skill):

```sh
grep -c '^| P[0-9][0-9] |' produtores.md   # produtores (atos)
grep -c '^| D[0-9][0-9] |' djs.md          # DJs
grep -c '^| D[0-9][0-9] |.*overlap' djs.md  # overlap declarado
```

## Método de contagem (sem duplicar de forma enganosa)

- **Unidade = ato**, não pessoa: duo conta 1 (ex.: hard 4-decks, 999999999,
  Funk Assault, Brutalismus 3000). Declarado na linha quando é duo/grupo.
- **Produtores: 89 atos** em `produtores.md`, cada um uma única vez.
- **DJs: 30 nomes** em `djs.md`, dos quais **22 são contados só como DJ
  nesta curadoria** (não entram na contagem de produtores, mesmo quando
  também produzem) e **8 são overlap declarado** (já estão em
  `produtores.md` e reaparecem só pela técnica de DJ, marcados `overlap`).
- Total de atos distintos nas duas listas: **89 + 22 = 111**. Nenhum nome é
  contado duas vezes para inflar o total.
- BPM é **faixa típica de pista/faixa do ato**, não promessa: DJs aceleram
  sets clássicos e produtores variam por lançamento. Peso é escala interna
  desta curadoria (abaixo), não ranking de qualidade nem de fama.

## Escala de peso (1–5)

Peso = intensidade sonora típica do ato (distorção do kick, densidade,
velocidade e agressividade média), para casar referência com alvo:

| Peso | Leitura | Uso no Reborn |
|---|---|---|
| 1 | groove leve, kick limpo/soco curto | hardgroove dançante, warm-up |
| 2 | duro mas respirável, percussão manda | raw/hardgroove, industrial contido |
| 3 | hard clássico: kick distorcido + rumble | alvo central hard techno |
| 4 | muito pesado: saturação alta, pouca folga | schranz/industrial/neo-rave de pico |
| 5 | extremo: parede, quase sem melodia ou gabber-adjacente | pico curto, não a faixa inteira sem respiro |

Regra: peso 5 por 6 minutos sem variação de densidade cansa e achata a
master; peso alto pede arranjo com respiros (breakdown curto, queda de
camadas), como detalhado em `ia-hard-techno` §4 e `ia-hardtechno-4decks`.

## Mapa de famílias

| Família | BPM típico | Kick/baixo | Melodia | Identidade em 1 frase |
|---|---|---|---|---|
| Schranz (loop alemão) | 145–160, pico 165+ | kick em loop saturado é o baixo; sem sub separado | quase nenhuma; vocal chop/stab raro | repetição de fábrica, ferramenta de mixagem longa |
| Industrial (Birmingham/Berlim) | 130–150 | kick duro, baixo mínimo, metal dissonante | textura, não tema | o metal é a música |
| Hardgroove / raw groove | 135–146 | kick com soco, não esmagado; baixo curto sincopado | stab funky curto, acid ocasional | o hard dançante: swing e percussão rolante |
| Acid hard | 140–158 | kick distorcido + 303 grave como segundo motor | linha ácida é o tema | 303 manda, bateria sustenta a pressão |
| Neo-rave / hard moderno | 145–160 | kick industrial + rumble, bass offbeat/rolante | stab hoover/sirene/supersaw, vocal seco | rave dos 90 em velocidade e peso de hoje |
| Fronteiras (EBM/psy/bounce/nu-gabber) | 140–165 | varia: EBM seco, psy rolante, bounce saltitante | gancho pop/punk/psy declarado | usar como tempero, declarar a mistura |

Um kit/mod declara **uma família principal**; tempero de outra família é
permitido se declarado (ex.: schranz + stab neo-rave no segundo drop).
Mistura não declarada de três famílias é defeito de identidade
(`ia-hard-techno` D-1).

## Tradução para o Reborn 338 (matriz por máquina)

Princípio central: **kits diferentes de propósito por máquina**. 808, 909 e
707 não são três cópias do mesmo kit: cada uma tem função, e a diferença
entre elas é o que permite camadas, trocas de kit por máquina e exportação
com o kit de cada máquina. Mix e master são **por voz** (strip por voz
antes do bus), método em `reborn-correcao-masterizacao-rbs` e cadeias em
`reborn-masterizacao`; aqui fica só a intenção por família.

| Máquina | Função no hard techno | Kit de propósito (diferente das outras) | Mix por voz (intenção) |
|---|---|---|---|
| 303-1 | motor ácido grave / riff principal | — (síntese, não kit): onda, cutoff e accent/slide por `ia-303-completa`; grave, não fina | presença nos médios, distorção controlada, nunca competir com o sub do kick |
| 303-2 | contraponto: stab ácido, sirene, resposta | timbre mais curto/agudo que a 303-1 ou em oitava acima | mais baixo que a 303-1, entra só em build/drop 2 |
| 808 | peso e sub: BD longo, toms graves, cowbell/clave de acento | kit **grave e redondo**: BD com cauda/rumble, toms afinados na raiz, hats macios | BD é dono de 40–120 Hz; toms com decay curto p/ não virar lama |
| 909 | ataque e corte: BD click, clap, hats abertos, ride | kit **seco e cortante**: click 2–4 kHz audível, clap com reverb curta, hats brilhantes | hats/ride acima de 6 kHz sem aspereza; clap atrás do kick, não na frente |
| 707 | percussão PCM e groove: shaker, tambourine, rim, toms médios | kit **percussivo e dançante**: amostras PCM curtas, swing/ghost notes | camada de groove em volume menor; é a máquina que se muta p/ respiro |

Regras que valem para qualquer referência desta curadoria:

1. **Afinação única do kit**: kick (808+909), sub/rumble, toms e raiz da
   303 na mesma tonalidade declarada (Camelot em `reborn-teoria-musical`
   §10 via `ia-hard-techno` §3). Referência de artista não muda a raiz.
2. **Um dono do grave por instante**: ou o kick+rumble, ou o bass
   offbeat/rolante nos steps entre kicks (3/7/11/15 ou rolante .xx.), nunca
   os dois cheios ao mesmo tempo. É a tradução Reborn do sidechain.
3. **Click sobrevive à distorção**: se o ataque do 909 sumiu, passou da
   saturação (teste em `ia-hard-techno` §2).
4. **707 não é enfeite**: no hardgroove ela é protagonista (groove); no
   schranz ela é a cola metálica contínua; no neo-rave ela marca o
   offbeat. Kit 707 igual ao 909 desperdiça a máquina.
5. **Troca de kit por máquina é arranjo**: trocar só o kit da 909 no
   drop 2 (mais click) ou só o da 808 (mais rumble) muda o peso sem mudar
   pattern — técnica equivalente ao DJ trocar de ferramenta no pico.
6. **Comportamento original em dúvida**: sequenciador, accent, slide,
   flam e limites das máquinas seguem `ia-manual-rebirth` (manual do
   RB-338 original) e `ia-303-completa` (síntese/notação da 303), não a
   referência de artista.

## Como escolher uma referência (fluxo)

1. Declarar família + peso-alvo + BPM-alvo (ex.: schranz, peso 4, 155 BPM).
2. Pegar 2–3 atos da família em `produtores.md` com peso/BPM próximos;
   usar a coluna de técnica, não a melodia nem o sample.
3. Se o problema é arranjo/energia de set, ir a `djs.md` (técnica de DJ:
   camadas, cortes, duração de mixagem, intro/outro).
4. Montar kits diferentes por máquina (matriz acima) e conferir no
   checklist por slot de `ia-hard-techno` §6.
5. Corrigir/masterizar pelo método de `reborn-correcao-masterizacao-rbs`
   (mix por voz, LUFS/TP medidos), com o alvo sonoro da família escolhida.
   Para a assinatura hard 4-decks medida em áudio, o alvo detalhado é
   `ia-hardtechno-4decks` — não repetir as medições aqui.

## Anti-cópia

Referência é direção de timbre, função e técnica. Não copiar melodia,
riff, vocal, sample nem gravação de nenhum ato listado; não usar nome de
artista como nome de kit/preset comercial. Sons são sintetizados ou
amostrados de fonte própria/livre, afinados na raiz do kit.

## Skills relacionadas (sem duplicar)

- `ia-hard-techno` — subestilos, kick=rumble/baixo, harmonia, checklist.
- `ia-hardtechno-4decks` — assinatura hard 4-decks medida (alvo concreto).
- `ia-estilos` — resumo rápido por estilo (BPM/baixo/bumbo/303).
- `ia-303-completa` — síntese, sequenciador e notação da 303.
- `ia-manual-rebirth` — comportamento do RB-338 original.
- `reborn-correcao-masterizacao-rbs` — método de correção/masterização
  por voz das músicas .rbs.
- `reborn-masterizacao` — cadeias e presets de master por estilo/voz.

## Fontes principais da curadoria

Guias de gênero e listas usados para conferir famílias, BPM e nomes
(consultados em 20/12/2026; assinatura/técnica é síntese própria):

- TechnoHouse, tipos de techno por BPM/artistas:
  https://technohouse.com/guides/types-of-techno
- HardCultr, hard techno explicado e hard techno × schranz:
  https://www.hardcultr.com/guides/hard-techno-explained/ e
  https://www.hardcultr.com/guides/hard-techno-vs-schranz-explained-2026/
- Genre AI, história/artistas do hard techno:
  https://genre-ai.app/genre/hard-techno
- SONAA, guias de produção hard techno / schranz / neo-rave / hardgroove:
  https://sonaa.ca/en/styles/techno/hard-techno/ ,
  https://sonaa.ca/en/styles/techno/schranz/ ,
  https://sonaa.ca/en/styles/techno/neo-rave/ ,
  https://sonaa.ca/en/styles/techno/hardgroove/
- Lista ampla de DJs/artistas hard techno (conferência de nomes do circuito):
  https://hardtechnolivesets.com/hard-techno-djs-list/
- História do schranz em discos: https://maximschunk.com/news/schranz-records-that-explain-hard-techno
- Referência oficial do setup 4 decks (fonte da medição).
- Técnica de rumble (cadeia reverb→distorção→filtro→sidechain):
  https://crystalkarat.com/blog/techno-rumble-kick

## Mega skill ramificada: produtor ↔ vertente ↔ receita ↔ corpus

Índice navegável completo em `producao-techno-arvore`. Rota: escolher
produtor aqui (família/era/peso) → receita da vertente em `producao-*`
(schranz/acid/minimal/clássico/hardcore-electro/hard-150-158) → transversal
(`producao-pedal-grave-303`, `producao-drums-808-909`,
`producao-estrutura-automacao`) → corpus medido que prova o trait
(3216 únicos techno/vertentes, 49 hipnótico-seco, 44 sampler-techno, 21 referência DnB).
hard 4-decks medido em `ia-hardtechno-4decks`; método/regra de ouro em
`ia-producao-musical` §6. Produtor é referência de técnica, nunca cópia.

Banco MIDI por produtor: 122 linhas completas (303-2+303-1) em reborn-338-samples `Midi/midi/bass-produtor/` + `blip-produtor/`, índice `Midi/produtores-midi.json` com knobs/FX por item.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).


## Rodada madrugada 23/12/2026 — hard-atual pesado × industrial/hipnótico
16 atos novos com stems por máquina (80 arquivos): hard-atual 150–158
(Shlømo, Trym, Parfait, Dyen, Basswell, Alignment, Azyr, Fantasm —
kick dono, rolling offbeat 303-2, acid/stab 303-1 em resposta, hats
16avos com acento no offbeat) e industrial/hipnótico 134–141 (Oscar
Mulero, Rrose, Blawan, Function, Mike Parker, Donato Dozzy, Sigha,
Karenn — pedal com slide, blip raro, metal 808 cowbell/rim, hats
esparsos; peso por textura, não velocidade). Receita em
`producao-hard-150-158`; banco `Midi/stems-midi.json`, vertentes
hard-atual/industrial.

## Rodada madrugada 24/12/2026 — hard-atual/schranz bounce × industrial/hipnótico
16 atos novos com stems por máquina (80 arquivos): hard-atual 150–158
(Vendex, Airod, Jacidorex, Cloudy, Sikoti, Omaks, XRTM, Schacke —
kick dono saturado, rolling offbeat 303-2, acid/stab 303-1 em resposta;
Cloudy = bounce/groove com schranz, Schacke = trance-acid declarado) e
industrial/hipnótico 135–141 (Dasha Rush, Adriana Lopez, Kr!z, Zadig,
Marcal, Arnaud Le Texier, Henning Baer, Jeroen Search — pedal com
slide, blip raro, metal 808, peso por textura). Receita em
`producao-hard-150-158`; banco `Midi/stems-midi.json`.

## Rodada madrugada 25/12/2026 — hard rave atual × industrial/hipnótico
16 atos novos com stems por máquina (80 arquivos): hard-atual/hard rave
152–160 (Novah, Vieze Asbak, Raxeller, Holy Priest, KUKO, Nicolas
Julian, KLOFAMA, Toxic Machinery — kick dono saturado, rolling offbeat
303-2, acid/stab 303-1 em resposta; Vieze Asbak = bounce tekno com bass
emborrachado, Nicolas Julian = acid 303 na frente, Raxeller/KLOFAMA =
industrial cinematográfico) e industrial/hipnótico 134–141 (Ancient
Methods, Ansome, UVB, Inhalt der Nacht, Claudio PRC, Kangding Ray,
Svreca, Scalameriya — pedal com slide, blip raro, metal 808, peso por
textura; Ancient Methods = EBM/war funk, Claudio PRC/Svreca = hipnose
profunda/clínica). Receita em `producao-hard-150-158`; banco
`Midi/stems-midi.json`.

## Perfil 25/12/2026 — hard zaag (sem nome de artista)
Ficha P89 em `produtores.md` §H. Auditoria de 23 reels sem escuta
direta (tonalidade/síntese exata não acessíveis, inferências
marcadas na skill): bio Hard Techno/Hardstyle/ZAAG, parceiro
@beyondbelief.ofc (schranz/hardtekk/groove/hardbounce);
schranz/industrial x zaag, remix melódico emotivo com kick
industrial protagonista em variantes Stomper/Puncher/Jumper por
seção, cauda saw = baixo sem stem separado, 150–160 núcleo
(168 Yard Man, 180 zaag, rampa 160→180), breakdown
piano/pad/vocal x drop industrial, drop 8 compassos sem hats.
Receita completa por máquina em `producao-hard-zaag`; stems hard-zaag
160 BPM vertente schranz no banco.

## Rodada madrugada 26/12/2026 — schranz clássico/atual × acid Londres
16 atos novos com stems por máquina (80 arquivos): schranz 150–160
(PETDuo, Jason Little, Golpe, DJ Lukas, Waldhaus, Withecker, Leo Laker,
Fatima Hajji — loop comprimido/metálico, pedal 303-2 com antecipação
3/7/11/15, hats 909 como parede; PETDuo = quatro decks como um
instrumento, Fatima Hajji = percussão tribal/industrial, Leo Laker =
live pelado de hardware) e acid techno de Londres 143–149 (Chris,
Aaron e Julian Liberator, D.A.V.E. The Drummer, The Geezer, Sterling
Moss, DDR, Rowland The Bastard — 303-1 protagonista densa com
slide/accent sobre kick duro, 303-2 pedal na raiz). Receitas em
`producao-schranz` e `producao-acid-303`; banco `Midi/stems-midi.json`.

## Rodada madrugada 27/12/2026 — hard atual neo-rave × schranz clássico
16 atos novos com stems por máquina (80 arquivos): hard-atual 148–158
(Restricted, blk., Odymel, Mischluft, Funk Tribu, Narciss, In Verruf,
Alt8 — kick saturado dono, 303-2 rolling offbeat, euforia trance/rave
por cima sem trocar o dono do bumbo; Restricted = rawstyle/industrial
com drops múltiplos) e schranz clássico alemão 148–155 (DJ Amok,
Weichentechnikk, Tomash Gee, Chris Noise, Felix Kröcher, Klaudia
Gawlas, Linda Pearl, Greg Notill — loop comprimido como bloco de
fricção, pedal antecipado 3/7/11/15, melodia mínima). Receitas em
`producao-hard-150-158` e `producao-schranz`; banco
`Midi/stems-midi.json`.
