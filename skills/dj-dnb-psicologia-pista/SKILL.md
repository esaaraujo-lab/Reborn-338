---
name: dj-dnb-psicologia-pista
description: "Técnicas de DJ Drum and Bass (phrasing 16/32, blend, EQ bass swap, double drop, tease, rewind/reload) traduzidas para arranjo RBS no Reborn 338, ligadas à psicologia da pista: groove/entrainment, expectativa e violação, repetição/variação, earworm/hook e drop. Usar ao arranjar demo DnB, desenhar transições entre seções de um .rbs, ou julgar se um hook gruda e impulsiona. Não substitui ia-drum-and-bass (subestilos/sound design/harmonia) nem reborn-psicologia-musical (tensão/liberação geral)."
---

# DJ DnB + psicologia da pista — Reborn 338

Criada 15/12/2026 por ordem do dono. Ramo: Reborn (DJ/arranjo), filha de
`ia-drum-and-bass` e `reborn-psicologia-musical`. Ideia central: **um .rbs
bem arranjado é um set de DJ dentro de uma música só** — cada seção entra
como uma track entrando, cada transição obedece às mesmas leis que um DJ
de DnB obedece nos decks, e cada lei existe porque o cérebro/pista
funciona de um jeito previsível. Técnica sem psicologia é truque;
psicologia sem técnica é palestra.

## Cross-ref (não duplicar)

- `ia-drum-and-bass` — chassi 170–176, two-step, sub+reese, 14 subestilos,
  harmonia por slot. Aqui só o que é *transição e pista*.
- `reborn-psicologia-musical` — tensão/liberação, arco de energia, drop
  em geral. Aqui só o que é *específico do gesto DJ DnB*.
- `mixxx-djing` — beatmatch/sync/crossfader no Mixxx e o que vira Live PA.
- `reborn-dj-live` — **histórico**: modo DJ removido do Live PA por ordem
  do dono (11/12); esta skill é técnica de arranjo, não reintroduz UI DJ.
- `ia-patterns` / `ia-master` — geração de pattern/música completa consome
  o checklist daqui ao montar o arranjo.

## 1. Phrasing 16/32 — a grade invisível

- DnB é construído em frases de **16 compassos**, seções em 32/64. A
  170 BPM: 1 compasso = 1,41 s; 16 = 22,6 s; 32 = 45 s. Intro típica
  32 compassos, breakdown, drop — a estrutura já nasce pensada para o
  DJ contar de trás para frente a partir do drop.
- **Toda mudança estrutural cai no 1 de uma frase de 16** (entrada/saída
  de instrumento, troca de pattern, abertura de filtro). Mudança fora da
  frase soa como erro, não como surpresa — o ouvinte conta sem saber.
- Contar de trás: quer o drop no compasso X? O build começa X−16, o
  tease X−32. No RBS isso é literal: marcar as fronteiras 1/17/33/49…
  no arranjo antes de preencher patterns.
- Build clássico pré-drop: densidade dobrando 4→2→1 compassos (snare
  roll / hats 8ths→16ths→32nds) nos últimos compassos da frase.
- Violação permitida (ver §7): deslocar **um** elemento 1 compasso
  (ex.: bass entra 1 compasso depois do drop) só funciona se todo o
  resto respeita a grade — surpresa precisa de norma.

## 2. Blend — transição longa sem colisão

- Blend = duas tracks (ou duas seções) coexistindo 16–64 compassos.
  Regra de ouro espectral: **cada banda de frequência tem um dono só**
  a cada instante. Low (<250 Hz: kick+sub) = exatamente um dono;
  mid (250 Hz–4 kHz) tolera soma breve; high (>4 kHz: hats/ar) soma
  quase livre.
- No RBS: blend entre seções = sobrepor a cauda da seção A (hats, pad,
  delay da 303) com a cabeça da seção B (drums novos sem bass ainda).
  Nunca dois basses, nunca dois kicks, nunca duas 303 melódicas em
  tonalidades brigando.
- Hats dobrados = bagunça: ao sobrepor, tirar os hats de um dos lados
  (EQ high kill no deck / pattern sem hat no RBS).

## 3. EQ bass swap — a troca de dono do grave

- O gesto mais importante do DnB: track nova entra com **low EQ morto**,
  só ritmo e topo; no 1 da frase, num movimento só, low da velha morre
  e low da nova nasce. Sem glitch, sem lama, sem dois subs somando
  (+6 dB e cancelamento de fase no grave = pista murcha).
- Tradução RBS: quando o papel de bass troca de instrumento (ex.:
  303-2 assume de um reese, ou o bass muda de pattern/oitava), a troca
  é **corte seco no 1**, nunca crossfade de graves. Crossfade só em
  mid/high (pad, hats, delay).
- Variante de 4 compassos (blend longo): fader ao meio em 1 compasso,
  sobe treble, depois bass, desce o bass velho — mesma lei, mais lento.
- EQ kill como tensão: matar o low por 4–8 compassos antes do drop
  (grave some, corpo sente falta) e devolver tudo junto no 1.

## 4. Double drop — dois drops no mesmo 1

- Alinhar build-ups para dois drops caírem no **mesmo downbeat**:
  parede híbrida. Exige mesmo BPM, mesma tonalidade (ou relativa),
  frases idênticas de 16/32 — e EQ pré-esculpido: **só um dos dois
  carrega o sub**; o outro entra com low morto, contribuindo mid/high
  (lead, vocal, break). No máximo um vocal.
- Depois de 16 compassos de double, resolver com bass swap (o segundo
  assume o grave) ou retirar um lado — double eterno vira lama.
- Tradução RBS (dentro de uma música): double drop = dois eventos de
  pico simultâneos que normalmente viriam separados — ex.: entrada da
  303-1 (hook) **no mesmo 1** em que os drums voltam do breakdown com
  bass novo. Só funciona se os dois elementos ocupam bandas diferentes
  (303 melódica em mid/high sobre bass/sub em low) e mesma tonalidade.
  Se os dois querem o grave, não é double drop, é colisão.

## 5. Tease — mostrar e tirar

- Tease = tocar 4–8 compassos do fragmento mais reconhecível (hook,
  vocal, riff) sobre o que já toca, **e tirar** sem entregar a track.
  A retirada é a técnica: cria dívida de expectativa que o payoff
  posterior cobra com juros. 1–2 por set; tease constante treina a
  pista a não acreditar.
- Tradução RBS: antes da entrada oficial do hook, deixar ele aparecer
  4–8 compassos **filtrado/baixo/sem bass embaixo** (303 com cutoff
  fechado, ou só as primeiras notas do pattern), retirar por uma frase,
  e só então entrar inteiro no drop. O ouvinte reconhece no drop algo
  que "já ouviu" — familiaridade instantânea (§7).
- Tease de vocal chop: fragmento de 1 sílaba/nota repetido em 8ths,
  subindo densidade/pitch nos últimos compassos, silêncio de 1 tempo,
  hook inteiro no 1. Na 303: 1–2 notas do riff em loop curto com
  accent, depois o riff completo.

## 6. Rewind / reload / wheel up — o ritual social

- Origem soundsystem jamaicano → jungle/DnB: a pista reage tão forte
  que o DJ volta a track e dropa de novo. Valor é **social**, não
  sonoro: reconhece a reação e devolve o momento. Regras: só depois
  da reação (dar segundos ao drop), 1 por set é normal, 2 é declaração,
  3+ é ego. Rewind sem reação lê como interrupção.
- Tradução RBS: não há pista para reagir — o equivalente de arranjo é
  o **fake-out / reload interno**: drop cai, toca 2–4 compassos,
  corta tudo (spinback/silêncio de 1 compasso), e o mesmo drop volta
  **maior** (mais distorção, camada extra, variação do riff). Usar
  uma vez por música, no pico, e a segunda vez tem que ser melhor —
  senão é só repetição. Em demo gravada, rewind literal (áudio ao
  contrário) lê como defeito fora de contexto ao vivo; preferir o
  reload interno limpo.

## 7. Psicologia que faz grudar e impulsionar

- **Entrainment**: o cérebro sincroniza oscilações neurais e o córtex
  motor ao pulso — pé bate sozinho. DnB explora dois pulsos: hats a
  170, corpo balançando a ~85 (half-time do bass/snare). Quebrar o
  pulso (breakdown sem kick) só funciona porque o entrainment segura
  a grade na cabeça durante a ausência — e o retorno no 1 esperado é
  o prêmio. Se o retorno atrasa sem aviso, entrainment quebra e a
  pista tropeça: atraso só como violação calculada e rara.
- **Groove = complexidade média**: ritmos com alguma síncope geram
  mais prazer e vontade de mover que ritmos retos ou caóticos demais
  (Matthews et al., NeuroImage 2020: redes motoras + recompensa,
  gânglios da base). Tradução: two-step reto demais = metronomo;
  ghost snares e kick sincopado em dose média = groove. Síncope
  desafia a expectativa métrica sem destruí-la.
- **Expectativa e violação (prediction error)**: cérebro é máquina de
  prever; confirmação dá conforto, violação moderada dá arousal e
  dopamina — antecipação (build) já libera dopamina antes do drop, e
  o drop confirma com um desvio pequeno (timbre novo, nota extra,
  silêncio de 1 tempo antes). Fórmula: **previsível na estrutura,
  surpreendente no detalhe**. Drop totalmente previsível = tédio;
  totalmente imprevisível = ruído.
- **Frisson**: silêncio antes do clímax, entrada tímbrica inesperada,
  crescendo a partir do quase-nada. No RBS: 1 tempo de silêncio total
  antes do 1 do drop é a ferramenta mais barata e mais forte.
- **Repetição + variação**: repetição cria familiaridade (mere
  exposure: gostar cresce com exposição) e permite entrainment;
  variação micro (accent, slide, cutoff, fill a cada 4/8 compassos,
  troca de 1 nota) impede saturação. Regra prática: pattern de 1
  compasso repete 4×, na 4ª muda algo audível; frase de 16 repete
  2×, na 2ª muda camada ou timbre. Repetição sem variação = fadiga;
  variação sem repetição = nada gruda.
- **Earworm / hook**: melodias que grudam têm contorno global comum
  (sobe-e-desce típico) com um detalhe incomum dentro dele (salto
  inesperado, nota repetida demais), tempo rápido e repetição
  (Jakubowski et al. 2016). Hook de 303 ideal: 4–8 notas, contorno
  simples, **um** salto/accent estranho que vira assinatura, cabe num
  compasso e sobrevive a ser assobiado. Se precisa de 4 compassos
  para dizer, não é hook, é solo.
- **Sub físico**: 20–60 Hz vibra caixa torácica — o drop é sentido no
  corpo, não só ouvido. Por isso um dono só do grave (§3): dois subs
  brigando cancelam justamente a frequência que move a pista.
- **Arco de energia do set = arco da música**: picos precisam de vales.
  Breakdown não é pausa, é recarga de expectativa; sem vale, o próximo
  pico não tem de onde subir. (Detalhe em `reborn-psicologia-musical`.)

## 8. Checklist aplicável a arranjo RBS (transições, distorção, hook)

Antes de fechar um arranjo DnB, conferir item a item:

1. **Grade**: fronteiras de seção em múltiplos de 16 compassos?
   Builds contados de trás a partir do drop?
2. **Um dono por banda**: em nenhum compasso há dois basses/kicks/
   leads melódicos plenos ao mesmo tempo? Sobreposições têm low de
   um lado morto?
3. **Bass swap seco**: toda troca de dono do grave é corte no 1,
   nunca crossfade de low?
4. **Tease antes do hook**: o hook aparece fragmentado/filtrado
   4–8 compassos antes da entrada oficial — e some antes de entrar?
5. **Drop simultâneo**: kick + bass (+ hook, se double drop) entram
   juntos no mesmo 1, após grave ausente por 2–4 compassos e/ou
   1 tempo de silêncio?
6. **Hook earworm**: ≤8 notas, contorno simples, 1 detalhe-assinatura,
   repetido com micro-variação a cada 4 compassos?
7. **Groove médio**: two-step com síncope/ghost em dose média —
   nem metronomo, nem bagunça? Pulso de half-time claro no bass?
8. **Repetição/variação**: nenhuma frase de 16 repete idêntica mais
   de 2× sem mudar camada, timbre ou 1 nota?
9. **Distorção como arco, não como padrão**: distorção/saturação da
   303 sobe ao longo da frase (cutoff/resonance/drive acompanham o
   build) e **recua no breakdown** — se está no máximo o tempo todo,
   o drop não tem para onde ir. Distorção também é banda: 303 muito
   distorcida invade o low — high-pass/oitava acima do bass.
10. **Reload interno ≤1**: se há fake-out/reload, é uma vez, no pico,
    e a volta é maior que a primeira vez?
11. **Vale antes do pico**: há breakdown/vale real antes do maior
    drop, ou a música é um platô alto?
12. **Saída de DJ**: últimos 16–32 compassos despem camadas (bass sai,
    ficam drums/hats) como outro de track — a música poderia ser
    mixada por um DJ de verdade?

## 9. Auditoria de skills externas (GitHub, 15/12/2026)

Nada copiado; só técnica geral reescrita com palavras próprias.
Licenças conferidas via API do GitHub:

| Repo | O que é | Licença | Uso |
|---|---|---|---|
| `mitekiss/studio-copilot` | skill Claude de produção (DnB/UKG/house), sound design/mix | MIT | referência de formato; não copiado |
| `sanchitd5/null-set-ai-dj` | cookbook de transições DJ (double drop etc.) | MIT | referência conceitual; reescrito |
| `architagrawal/aiJockey` | doc de pesquisa DJ (phrasing/EQ) | AGPL-3.0 | só leitura; nada derivado copiado |
| `CytrexSGR/cypher-dj` | skill djk-live (tocar ao vivo c/ humano) | AGPL-3.0 | só leitura |
| `danlex/suno-lab` | pesquisa psicologia da escuta | **sem licença** | só leitura; fatos citados são da literatura, não do repo |
| `ai-hustler69/dj-automix` | skill automix (SkillMD) | não verificável (repo 404) | não usar |

Lição: skill de DJ/DnB pronta e licenciada para copiar quase não
existe; o que existe é cookbook MIT (reescrevível) ou AGPL/sem licença
(só leitura). Nossa skill nasce original a partir da técnica pública
do gênero + literatura de psicologia.

## Fontes

- Técnica DJ DnB (phrasing 16/32, bass swap, double drop, blend):
  blog.breakbeatsamplepacks.com/blog/dnb-mixing;
  musicworkflowacademy.store/blog/how-to-dj-drum-and-bass/;
  learnhowtobeadj.com/how-to-mix-drum-and-bass/
- Tease/rewind (definição e etiqueta): mixgraph.io/glossary/tease;
  mixgraph.io/glossary/reload-rewind; dub-stuy.com (história do rewind)
- Groove: Matthews et al., "The sensation of groove engages motor and
  reward networks", NeuroImage 214 (2020) 116768.
- Earworm: Jakubowski et al. (2016), APA "Dissecting an Earworm".
- Expectativa/dopamina/entrainment: literatura de previsão musical
  (Huron; Vuust & Witek) via sínteses citadas em §9 — fatos gerais,
  texto original.
