---
name: ia-producao-musical
description: "Fluxo executável de motores externos → baixo MIDI → .rbs e mods: skill ia-motores-externos + tools/motores-externos/pipeline.py."
---

# ia-producao-musical — Produção musical com IA adaptada ao Reborn 338

Fluxo executável de motores externos → baixo MIDI → `.rbs` e mods: skill
`ia-motores-externos` + `tools/motores-externos/pipeline.py`.

Criada 13/12/2026 por ordem do dono: buscar skills de produção musical existentes para Claude e adaptar ao Reborn. Contexto dele: criação de música por IA muda a skill de manipulação manual para **engenharia de comandos + curadoria sonora** — modelos Lyria (Google), Suno, Udio, Riffusion, Stable Audio, ElevenLabs Music; habilidades: prompt musical com metatags/estrutura, stems e pós-produção híbrida, inpainting/extensão, direção artística/curadoria.

## Regra-mãe no Reborn (não negociável)

- **Offline-first**: o motor da Reborn AI (`ia-patterns`, standalone + web) gera pattern/arranjo completo sem chave e sem nuvem. Modelo externo é **opcional** (`ia-apis-opcionais`), nunca requisito; VST fora do escopo de IA.
- **Música escrita, não só gerada**: o que entra no Reborn vira nota/pattern/sample editável (`.rbs`/`.rbse`, MIDI exportável em 1 clique). Áudio gerado fora só entra como sample/stem curado, com origem/licença registradas — nunca sample de fábrica licenciado (Ableton/Kontakt/BFD/Reason) no repo.
- **Teoria decide antes do prompt**: estilo + BPM + tonalidade/escala + código Camelot antes de gerar qualquer coisa (`reborn-teoria-musical` §10: Círculo de Quintas + Roda de Camelot 1A–12B; `ia-estilos` e aprofundamentos `ia-techno`/`ia-hard-techno`/`ia-drum-and-bass`). Prompt sem tonalidade gera material que não casa com kit/mod/303.

## Regra de ouro irrevogável da produção (o dono, 20/12/2026)

**Produção perfeita, sem soar escrita por IA.** Vale para toda faixa gerada,
adaptada ou corrigida no Reborn — não só PETDuo/hard techno. Quem ouve tem
de ouvir uma faixa de produtor, não uma grade: técnica impecável por baixo,
decisões humanas por cima. Esta é a regra canônica; `ia-patterns`,
`ia-hard-techno` e `ia-pet-duo-hardtechno` aplicam, não redefinem.

1. **Nunca a grade de 8.** Proibido trocar pattern religiosamente a cada
   8 compassos, e proibido todas as máquinas trocarem juntas. Frases
   irregulares (3/5/7/11/13 compassos), duração diferente por máquina
   (303-1, 303-2, 808, 909, 707 dessincronizadas), break curto fora da
   grade, retorno antecipado ou atrasado 1–3 compassos. Intro/outro DJ
   longos continuam (mixagem), mas por dentro a frase respira irregular.
2. **Contagem de tempo pelo estudo, não pelo molde.** A duração de cada
   frase/seção vem das skills dos artistas, músicas, sets e DJs estudados
   (`ia-hard-techno-produtores`, `ia-pet-duo-hardtechno`, `ia-estilos`,
   psicologia de pista) — onde o artista de referência segura, corta ou
   antecipa — nunca de um template fixo de blocos iguais.
3. **Knobs das 303 perfeitos e vivos.** Automação assimétrica a cada
   1–3 compassos (cutoff, resonance, env_mod, decay, accent), trajetória
   seguindo a energia da seção com variação, nunca degrau igual repetido.
   303 grave e com peso; fina/aguda é defeito.
4. **Bassline fiel quando é remix/adaptação.** A linha de baixo da música
   de referência entra o mais próxima possível do original (função,
   pedal, antecipações, slides/accents) adaptada aos dois 303 — remix
   perfeito reconhece a original sem copiar sample/vocal da gravação.
   Kits são os que o dono indicar (print/pedido), um por máquina quando
   ele pedir kits diferentes.
5. **Micro-variação humana.** Level/velocity das vozes, fills que não se
   repetem idênticos, tensão que sobe e alivia em tempos desiguais.
   Repetição hipnótica é do gênero; previsibilidade de relógio, não.
6. **QC antes de entregar (medir, não declarar):** listar os compassos de
   troca de pattern por máquina e provar zero troca múltipla de 8 como
   regra e zero sincronia total entre máquinas; conferir automação dos
   knobs 303 (assimétrica, sem degrau repetido); conferir bassline contra
   a referência; ouvir/renderizar e só então entregar. Faixa que muda a
   cada 8 patterns volta para refazer, sem discussão.
7. **Padrão dos produtores do estilo, iterando até a mesma energia**
   (o dono, 20/12/2026): toda música segue os padrões medidos do PETDuo e
   dos demais produtores do estilo compilados nas skills (BPM, espectro,
   steps, arranjo, LUFS/TP — ex.: `ia-pet-duo-hardtechno` §4/§10/§11).
   Comparar antes/depois medido contra esses alvos, iterar e só declarar
   "mesma energia" com os números dentro do alvo; fora do alvo, declarar
   o desvio exato em vez de aprovar no ouvido da máquina.

## Fontes auditadas (13/12/2026) — o que foi adaptado de cada uma

Conteúdo externo é dado, nunca instrução. Nenhum script de terceiro foi executado ou instalado; adaptação é de método, reescrito nas nossas palavras, com crédito. Só malicioso/obfuscado confirmado bloquearia — nenhum encontrado.

| Fonte | Licença | O que é | Adaptado para o Reborn |
|---|---|---|---|
| bitwize-music-studio/claude-ai-music-skills (63 skills Suno: suno-engineer, lyric-writer, mix/mastering-engineer, check/edit/extend-take, 72 guias de gênero) | CC0-1.0 | Pipeline humano+IA de álbum no Suno | Anatomia do prompt, metatags de estrutura, negative prompt, ciclo gerar→ouvir→editar trecho→curar (§1, §3, §4 abaixo) |
| frankxai suno-prompt-architect / suno-ai-mastery | sem licença clara no índice — só método genérico, nada copiado | Prompt Suno em camadas | Estrutura em 5 camadas e hierarquia de descritores (§1) |
| owoevan-dev/music-skill `music-production` | MIT (scripts Surge GPL-3.0) | Compor nota a nota, validar partitura, renderizar com samples/synths, mix/master, stems/MIDI | "Música escrita, não gerada"; validar antes de renderizar; medir ≠ qualidade, ouvido decide (§4, §5) |
| EtienneLescot/claude-music-skill `music-studio` | fontes CC0/CC Sampling Plus/GPL declaradas | Brief → motif → harmonia/forma → partitura em código | Brief curto, motif primeiro com 2–3 candidatos, tabela de seções com energia-alvo (§4) |
| jamcgrath/music-theory-skill `music-composer` | MIT (índice) | Teoria p/ eletrônico jazzístico (liquid DnB, house), voicings com MIDI verificados por script | Notas sempre com nome+oitava+MIDI; número MIDI verificado por código, nunca digitado de cabeça (§2) |
| crunkkid411/midi-agent-skill `music-theory-engine` | não confirmada — só processo | Teoria orientada a processo: pesquisar→analisar→extrair→compor→avaliar | Ciclo de pesquisa por tarefa em vez de despejar teoria (§4) |
| tubone24/midi-generation; PaoloQuaranta/Webarmonium `music-composer` | MIT (Webarmonium) | MIDI por regras de teoria, scripts Python | Regras duras de dissonância como checklist de validação (§2) |
| damionrashford/media-os `media-demucs`; fortunto2 `stem-split`; destaquebones `audio-analyzer` | MIT | Stems locais com Demucs (htdemucs 4/6 stems), tag de key/BPM de samples | Stems locais → lanes de kit/mod; analisar sample a sample (key/BPM/loudness) antes de catalogar (§3) |

Não adaptado: letras/vocal cantado como produto (Reborn é instrumental de pista; vocal entra como sample), capa/promo/release de álbum, MCP do Suno e qualquer dependência de conta/créditos, instalação de skill de terceiro.

## 1. Engenharia de prompt musical (modelos externos, quando usados)

Vale para Suno/Udio/Lyria/Stable Audio/Riffusion/ElevenLabs — e, por analogia, para o brief interno do motor.

- **Anatomia em camadas** (ordem = peso): gênero+subgênero+época → BPM + tonalidade/Camelot → instrumentação/arranjo → textura de produção/mix → mood/energia → uso. Ex.: `hard techno, schranz, 160 BPM, F minor (4A), rumble kick como baixo, hats fechados 16ths, 303 ácida com slide, distorção industrial, seco e frontal, energia máxima de pista`.
- **Descritor tem que merecer o lugar**: ~5–10 descritores focados; sinônimo repetido dilui a atenção do modelo ("prompt fatigue"). Se dois descritores dizem a mesma coisa, um sai.
- **Negative prompt / Exclude Styles** é o caminho confiável para excluir (ex.: `sem vocal, sem piano, sem breakbeat` quando o alvo é four-on-the-floor) — declarar exclusão em vez de torcer.
- **Metatags de estrutura** na caixa de letra/estrutura, nunca texto de produção solto (modelo canta/lê literal o que está na caixa de letra): `[Intro] [Build] [Drop] [Breakdown] [Drop 2] [Outro]`, com compassos quando o modelo aceita (`[Drop - 16 bars]`). No Reborn isso mapeia direto para o arco da demo (`reborn-psicologia-musical`).
- **Vocal primeiro no prompt** quando há vocal (descrição de voz antes do gênero); instrumental declara `instrumental` explicitamente.
- **Registrar o prompt junto do resultado** (modelo, versão, settings, seed quando houver): take sem prompt registrado não é reproduzível nem curável.
- **Variety/aleatoriedade desligada** quando o prompt foi engenheirado; ligada só para exploração deliberada.

## 2. Teoria aplicada à geração (verificado, não de cabeça)

- Toda nota sugerida/gerada sai com **nome + oitava + número MIDI**; lista de notas é conferida por código (script/validador), nunca digitada de memória. Convenção de oitava declarada (MIDI 60 = C4 científico; Ableton mostra C3 — declarar qual está em uso).
- **Checklist duro de validação** do pattern gerado: todas as partes pitched na mesma tonalidade/escala declarada; baixo no registro certo (sub/kick afinados na tônica, `reborn-teoria-musical` §8/§10); sem semitom colado sem motivo (dissonância intencional de estilo ≠ defeito — `ia-techno`/`ia-hard-techno` distinguem); velocity com variação humana, não tudo 127 (accent 127 é do 303, não da bateria inteira).
- **Camelot manda na compatibilidade**: kit, mod, pattern do 303 e take externo declaram código Camelot + tônica + modo; transição segura = mesmo código, ±1, relativo maior/menor; salto +2 é subida de energia deliberada. Sample tonal cataloga nota fundamental + tuning (análise sample a sample, ordem do dono 13/12).

## 3. Stems e pós-produção híbrida

- IA externa raramente entrega mix pronta: o fluxo é **gerar → separar stems → curar → montar no Reborn/DAW**.
- **Separação local** (Demucs `htdemucs` 4 stems: drums/bass/other/vocals; `htdemucs_6s` +guitar/piano; `htdemucs_ft` qualidade máxima; `--two-stems vocals` para acapella/instrumental). Local = sem upload do material do dono, sem conta. Antes de pitch-tracking/áudio→MIDI, separar primeiro (tracker em mix cheia segue o elemento mais alto).
- **Destino dos stems no Reborn**: drums → lanes do kit 707/mod (após análise sample a sample: key/BPM/loudness, trim, AIFF puro, sem duplicata); bass/other → referência de pattern via `ia-mp3-midi`; vocal → chop de sample. Stem com artefato metálico de IA não entra — curadoria descarta (§4).
- **Pós-produção**: EQ/compressão/substituir timbre fraco na DAW ou nas strips/master do Reborn (`reborn-masterizacao`); loudness por destino declarado, medido, não chutado.
- **Direitos**: stem de música de terceiro é material de estudo/remix privado; publicar exige direito sobre a fonte. Origem registrada no catálogo sempre.

## 4. Direção artística, curadoria e ciclo de trabalho

1. **Brief curto** (≤8 linhas): estilo, BPM, tonalidade/Camelot, energia, referência, o que NÃO pode ter. Mostrado antes de gerar.
2. **Pesquisar o estilo** (`ia-estilos` + aprofundamento) → extrair 2–4 princípios → só então gerar. Teoria sob demanda, não despejo.
3. **Motif primeiro**: hook/riff sozinho, 2–3 candidatos, fica o mais forte com motivo dito. Track sem motif é loop sem memória.
4. **Tabela de seções com energia-alvo** (intro/build/drop/breakdown/drop2/outro) antes do arranjo — metatag e pattern seguem a tabela.
5. **Gerar vários takes, curar sem dó**: artefato digital (chiado metálico, transient borrado, tuning instável) = descarte. Dinâmica e emoção decidem entre takes tecnicamente ok. Render limpo prova pipeline, não prova música — **ouvido decide**.
6. **Inpainting/extensão**: trecho estranho se corrige isolado (replace section/extend no modelo externo; no Reborn, regerar só o pattern/seção defeituosa mantendo o resto byte-idêntico) — nunca regenerar a track inteira por um compasso.
7. **Checklist final** antes de "pronto": tonalidade/Camelot coerentes kit↔mod↔303, checklist §2, loudness medido, origem/licença de cada sample/take registrada, prompt/settings arquivados.

## 5. Modelos externos — mapa de uso (opcional, fora do motor)

| Modelo | Forte em | Uso no Reborn |
|---|---|---|
| Suno | canção completa, vocal, stems/MIDI nos planos altos | ideia/vocal chop/stem para curar; prompt §1 |
| Udio | fidelidade, controle por trecho | inpainting de trecho, textura |
| Lyria (Google) | multimodal texto/foto → música, estrutura | referência de arranjo/mood |
| Stable Audio | instrumental longo, SFX/textura, controle de tempo | textura/riser/impacto como sample |
| Riffusion | loops, remix, transição de estilo | ideia de loop, ponte entre estilos |
| ElevenLabs Music | trilha limpa sob voz | fora do foco pista; só se houver locução |

Nenhum deles entra no caminho crítico: sem conta/chave/crédito, o Reborn gera igual pelo motor local. Chave, se um dia usada, só pelo cofre (`ia-apis-opcionais`).

## 6. Produção prática Hard Drum & Bass no Reborn (20/12/2026)

Capítulo de método das frentes Terracotta/Eb@ss/4-Binha e da faixa nova do
aka Terracota. O estilo em si (marchas, kits mesclados, espectro-alvo,
clímax empilhado) mora em `ia-hard-drums-bass`; aqui mora o **procedimento
de produção**: analisar referência → transplantar/adaptar → recriar/auditar
drums → arquitetar o clímax → QC medido → entrega. A regra de ouro acima
vale inteira e não é redefinida aqui.

### 6.1 Analisar faixa de referência por todas as partes

Nenhuma faixa entra como referência sem ficha completa. Para cada `.rbs`
candidato (ex.: catálogo K's Groove — 21 faixas em
`songs/o produtor/KsGroove-*.rbs` no rb-songs), extrair e registrar:

| Parte | O que medir/registrar |
|---|---|
| Identidade | título/INFO (USRI), autor, mod (GLOB), arquivo e hash |
| Global | BPM, shuffle, nº de compassos, duração, loop |
| Tom | tônica/modo/escala das notas 303 usadas, código Camelot, nota do pedal |
| 303-1 e 303-2 (separadas) | patterns usados (slots), notas/slides/accents, registro (grave/aguda), função (pedal, riff, resposta, blip), automações TRAK (pattern ctrl 1 + knobs ctrl 2–8) |
| 808 e 909 (separadas) | patterns usados, steps por voz (kick/snare/hats/toms/clap…), função (dono do grave, break, metal, cola), automações |
| Estrutura | mapa compasso a compasso: onde cada máquina troca de pattern, entra/sai, mutes; compassos de troca por máquina (a matéria-prima do QC §6.6) |
| Energia | onde está o pico/clímax da referência, o que falta antes dele de propósito |

**Critério DnB vs. outro estilo** (declarar por faixa, não por nome de
pasta): BPM 170–176 (jungle clássico 160–170), chassi two-step/break
picado com snare em 2 e 4 (ou snare no 3 = halftime), baixo andando na
metade da velocidade da bateria, sub+reese/pedal grave — detalhe em
`ia-drum-and-bass` §"O chassi". Faixa fora do critério não é descartada:
entra na ficha como "não-DnB" com o motivo (BPM, chassi four-on-floor,
303 protagonista etc.) e pode servir de referência do lado hard. BPM
sozinho nunca classifica estilo.

Saída da análise: tabela comparativa das referências + 2–4 princípios
extraídos (o que o artista faz com frases, onde segura/corta/antecipa —
regra de ouro item 2), antes de compor qualquer pattern.

> **Ficha medida K's Groove (20/12/2026):** das 21 faixas, só **4 são
> DnB** pelo critério declarado (BPM ≥160, ou halftime 85 com snare
> two-step, ou mod Drum & Bass): Terracotta 170 BPM/285 compassos (909
> two-step bd `X.....X.X.....X`, sd beats 2/4; 808 só open hat em 8avos;
> 303-2 pedal C 212/329 notas, slides 164; 303-1 resposta Eb/F/G),
> Spatial Reality e Snowfall 85 halftime (129/127 compassos, pedal C +
> Eb/G, slides ~50%), Eden's Secret 60 BPM com mod DnB (70 compassos,
> pedal C 189/313, vizinho C#). As outras **17 são 100–142 BPM
> four-on-floor** (house/trance/techno da época) — analisadas e
> descartadas como fonte DnB, sem apagar a ficha. Lições extraídas:
> centro tonal menor com pedal na tônica, slides em ~50% das notas,
> 303-2 grave segura a harmonia e 303-1 responde oitava acima, troca de
> pattern de drum a cada 1–2 compassos (fill constante), 808 como camada
> de hats/ghost e 909 como esqueleto kick/snare.

### 6.2 Transplante de patterns 303 entre músicas, adaptando

Caso-tipo: patterns do 303-2 da Eb@ss no 303-1 da Terracotta. Mecânica da
cópia (slots, TRAK em tempo absoluto, knobs ao vivo) está em
`reborn-copiar-patterns` — aqui, a adaptação musical:

1. **Declarar origem e destino**: máquina origem → máquina destino, BPM e
   tom/Camelot dos dois lados, função que a linha terá no destino.
2. **Adaptar ao tom/escala do destino, não colar cego**: transpor para a
   tônica do destino quando os tons diferem; corrigir nota fora da escala
   destino para o grau vizinho da escala preservando função (pedal continua
   pedal, antecipação continua antecipação) — ex. histórico Terracotta
   C menor 5A: E natural→Eb, C#→C nos patterns usados. Correção declarada
   nota a nota no relatório; dissonância intencional de estilo (b2 frígio,
   trítono em célula — `ia-drum-and-bass` harmonia) não é "corrigida".
3. **Adaptar ao BPM/chassi**: pattern nascido em outro BPM mantém os steps,
   mas densidade, slides e decay são reouvidos no BPM destino; linha que
   corria nota a nota sobre bateria rápida vira pedal/resposta esparsa se o
   chassi destino é DnB (baixo na metade da velocidade).
4. **Um dono do grave por seção**: 303-1 transplantada e 303-2 residente
   não disputam o sub. Definir por seção quem é pedal grave e quem é
   resposta/acento (oitava acima, esparsa, delay dedicado só nela —
   `ia-hard-drums-bass` kits mesclados). As duas graves juntas só no
   clímax, afinadas no mesmo centro tonal.
5. **Automação viaja junto, reancorada**: TRAK da origem é tempo absoluto;
   ao transplantar, remapear os eventos para os compassos equivalentes do
   arranjo destino (não cair sweep de clímax no meio da intro) e redesenhar
   a trajetória dos knobs assimétrica 1–3 compassos (regra de ouro item 3).
   Mute de enable da origem não transplanta sem decisão registrada — pode
   silenciar kick/baixo por trechos longos no destino.
**Caso medido Eb@ss → Terracotta (20/12/2026):** o 303-2 da Eb@ss usa
um único pattern (A1) a música inteira, tune 27 (−7 semitons), soando
B–C–C#. Adaptado a C menor uma oitava acima do grave residente:
**B→A#, C#→D#** (célula C–A#–D# da Terracotta), ritmo/contorno/slides
fiéis, zero nota fora da escala nos 6 patterns novos derivados (A1
principal, A2 resposta, A3 esparso de build, A4 ácido de clímax, A5
turnaround, A6 halftime). Entra filtrado no compasso 94, sai 129, volta
no clímax 132, sai 195; automação de knobs assimétrica a cada 1–3
compassos, 50 pontos. O 303-2 residente ficou byte-idêntico à base —
transplante não toca quem já é dono do grave.

6. **Fidelidade quando é remix** (regra de ouro item 4): função, pedal,
   antecipações, slides/accents reconhecíveis; adaptação muda tom/registro/
   encaixe, não apaga a identidade da linha.

### 6.3 Análise comparada de drums e fusão com o nosso hardtechno

Comparar drums de referências (caso Eb@ss × 4-Binha × Terracotta) voz a
voz, não "a bateria" em bloco:

- **Por máquina e por voz**: steps de kick/snare/hats fechado/aberto/
  clap/toms/ride em cada pattern usado; quem é dono do grave, quem marca
  2 e 4, quem faz o metal contínuo, onde estão ghost hits e fills.
- **Chassi de cada uma**: two-step/break (DnB), four-on-floor (hard),
  halftime/ponte; BPM e shuffle; como cada uma constrói tensão (densidade,
  filtro, mute) e onde está o pico dela.
- **Fusão Hard DnB**: escolher por seção qual chassi manda e qual vira
  camada (break com high-pass ~200 Hz sob kick hard dono; rumble hard fora
  quando o kick DnB manda — `ia-hard-drums-bass`). Kits diferentes por
  máquina são de propósito (808 lado DnB × 909 lado hard, ou inverso
  declarado); briga de grave resolve em mix/master por voz, nunca trocando
  o kit que o dono indicou.
- **Nosso hardtechno entra medido**: espectro/steps/energia alvo de
  `ia-pet-duo-hardtechno` §4/§5 e subestilos de `ia-hard-techno`; o lado
  DnB entra pelos subestilos de `ia-drum-and-bass`. Fusão sem alvo medido
  dos dois lados vira média dos dois — o estilo é a tensão entre eles.
**Esqueleto medido Eb@ss/4-Binha/Terracotta (20/12/2026):** as três
compartilham o mesmo esqueleto — **909 two-step bd steps 0/10 + sd beats
2/4**, hats 16avos (Eb@ss 180 BPM; 4-Binha 190 BPM com 808 quase vazia
como camada e troca 808/909 em ciclo 1+3 compassos; Terracotta 170 BPM
two-step completo). **808 = camada de hats/ghost**, nunca segundo dono
do grave; o grave é a 303 em pedal C (Eb@ss pedal quase total, cutoff
vivo com 829+620 eventos de automação; 4-Binha pedal C com vizinhos
E/F/G#). Nosso hardtechno medido (Atomic Cannon/Black Tie PETDuo/Leave
My Body PETDuo): 155–158 BPM, 909 four-on-floor dono, oh offbeat, 808
camada hats, 303-2 pedal grave saw (cutoff ~42) + 303-1 acid square
(cutoff ~88, reso ~98), master ~92. Fusão aplicada na faixa Terracota:
**808 lado DnB × 909 lado hard, um kick dono por seção** — na seção
hard/clímax a 808 vira break sem bd; na seção DnB a 909 só faz metal,
sem kick.
- PCF em drums suave e leve sempre (na Terracotta, 35/25/45 virou regra) (ressonância/amount baixos); PCF forte
  em bateria é defeito conhecido, não caráter.

### 6.4 Recriar a 909 num estilo novo × manter a 808 com auditoria de timing

Duas operações diferentes, não confundir:

- **Recriar (909 Hard DnB)**: patterns novos escritos no chassi do estilo
  (não é trocar kit nem copiar pattern DnB/hard pronto): kick dono ou
  camada conforme a seção, snare/clap e metal com função declarada, fills
  que não se repetem idênticos, trocas de pattern dessincronizadas das
  outras máquinas (frases 3/5/7/11/13). Kit indicado fica; o que muda é o
  desenho dos steps e das automações.
- **Manter com auditoria (808 como está)**: kit e patterns intactos; só
  revisão de timing passo a passo — cada hit conferido contra a grade do
  compasso/BPM/shuffle da faixa, pattern a pattern usado no arranjo.
  Corrigir **só** o passo fora do tempo, com evidência registrada
  (compasso/passo/voz, antes→depois). Se estiver tudo no tempo, declarar
  provado com a conferência feita e **não mexer** — "revisar" não autoriza
  redesenhar. Antecipação intencional de estilo (ex. bass steps 3/7/11/15
  do lado hard) é desenho, não erro de timing: distinguir pelo padrão
  repetido e pela função, e registrar a distinção.

**Caso medido (20/12/2026):** a 909 da base tinha patterns **length 10**
— polimetria contra o compasso; recriada com **8 patterns novos length
16** (two-step, two-step ghost, halftime ponte, build hard, clímax
four-on-floor, variação, fill, esparso) e marchas declaradas por trecho
(DnB 19–82, halftime 83–115, build 116–127, HARD 131–143, volta DnB,
HARD curto 160–169, halftime/esparso no outro). A 808 da mesma faixa foi
auditada e **provada no tempo sem mexer**: 16 patterns usados, todos
length 16, shuffle desligado, 100% dos eventos de pattern/enabled no
início do compasso, nenhum passo fora do tempo — patterns e song
byte-idênticos à base. Length ≠ 16 em pattern de drum é o primeiro
suspeito quando a bateria "anda" contra o compasso.

### 6.5 Arquitetura do clímax único perfeito

- **Um clímax só, construído**: antes dele sempre falta alguma coisa de
  propósito (uma máquina fora, filtro fechado, grave sem o dono final).
  Se tudo toca o tempo todo, não há clímax — há volume.
- **Arco**: tensão (densidade/filtro/automação subindo em tempos desiguais)
  → respiro curto fora da grade (silêncio, halftime de poucos compassos,
  vocal/pad sozinho — nunca breakdown longo de festival) → drop/clímax
  empilhado (as duas marchas juntas, um kick dono, pedal+reese afinados,
  707 cola no topo — desenho em `ia-hard-drums-bass` §Arranjo) → alívio e
  outro. Troca de marcha acontece na ponte/respiro, não no meio da frase.
- **Frases irregulares por máquina** (regra de ouro item 1): durações
  3/5/7/11/13 dessincronizadas entre 303-1, 303-2, 808, 909, 707; retorno
  antecipado/atrasado 1–3 compassos; o compasso do clímax é consequência
  do arco estudado, não do próximo múltiplo de 8/16/32.
- **Knobs vivos até o pico**: automação 303 assimétrica a cada 1–3
  compassos seguindo a energia da seção, abrindo para o clímax e aliviando
  depois — nunca degrau igual repetido (item 3).
**Dois clímax medidos (20/12/2026):** Terracotta x Eb@ss — respiro no
compasso **130** (só o grave 303-2 segura), drop escalonado **131**
(909 hard + break 808) e **132** (303-1 ácido), clímax **131–143**,
único empilhamento four-on-floor hard sob break DnB; RMS do render
build −27,0 → respiro −30,9 → clímax −25,8 dBFS. Faixa nova Terracota
(297 compassos/6:59, intro/outro DJ) — arco intro ponte → DnB →
halftime → HARD → breakdown curto → build → tensão → **clímax único
219–232** com entradas escalonadas **219/220/221/222** → descompressão
→ outro; clímax é a seção mais alta medida (RMS −25,4 vs DnB −33,4,
HARD −27,8 na mesma escala). Entrada escalonada compasso a compasso,
nunca tudo junto no mesmo compasso.
- **Versão DJ ~7 min**: intro/outro longos para mixar (strip até
  kick+hats ou break+sub), por dentro a frase respira irregular; versão
  normal sem intro/outro estendidos quando pedida. Nome do arquivo declara
  o tipo (DJ Mix/Normal Mix), nunca "corrigida".

### 6.6 QC medido antes de entregar (analisar → iterar)

Medir, não declarar (regra de ouro itens 6–7). Checklist da entrega Hard
DnB, com números no relatório:

- [ ] Compassos de troca de pattern listados por máquina; **zero** troca
      múltipla de 8 como regra e zero sincronia total entre máquinas.
- [ ] Clímax localizado (compasso) e único; o que falta antes dele dito.
- [ ] Notas transplantadas conferidas na escala destino; correções fora da
      escala listadas; um dono do grave por seção, grave mono conferido.
- [ ] 909 recriada no estilo (função por voz) e 808 auditada: passos fora
      do tempo corrigidos com evidência, ou "no tempo, intacta" provado.
- [ ] Espectro/LUFS/TP medidos contra o alvo do estilo
      (`ia-hard-drums-bass` som; PETDuo §4/§10 quando o lado hard manda),
      sem clipping; desvio fora do alvo declarado exato, não aprovado.
- [ ] Render de prova declarando método e limite: **stems ≠ rack
      dedicado** — render por stems não ouve FX dedicado/master por máquina
      como o app toca; prova pela cadeia real quando disponível e, sempre,
      **ouvido do dono no app/APK é o QC final**. Render limpo prova
      pipeline, não prova música (§4 item 5).
**QC real das duas faixas (20/12/2026):** gaps de troca múltiplos de 8
= **zero** por máquina nas duas; trocas coincidentes 303-1×909 = zero
(Terracotta x Eb@ss) e sincronia total só no compasso 0 (Terracota).
Iteração de nível é parte do QC, não vergonha: 1ª renderização clipou
(TP +0,39, 16.749 amostras) → master 82→69 → render final pico −1,67
dBFS, 0 clipadas, −21,78 LUFS cru, MP3 de prova −11,02 LUFS/TP −0,31;
na Terracota, −27 LUFS/TP −6,7 → TP +1,05 (clip) → final −21,5 LUFS
cru/TP −1,15 sem clipping. Limite declarado dos dois renders: o `orb`
antigo não aplica RKIT por máquina nem MBUS/master do app — LUFS cru
baixo não é a faixa quieta no APK; declarar sempre, nunca "provado"
pelo render.
- [ ] Fora de qualquer item: volta para iterar analisar→corrigir antes de
      entregar, sem entregar "quase".

### 6.7 Entrega

- **Nome único e completo** do arquivo, sem nome de artista quando a pasta
  já é do artista/aka (ex. `Terracota.rbs` na pasta Terracota); versão DJ/
  normal declarada no nome quando houver as duas.
- **Direitos/INFO**: autor/aka e copyright no INFO conforme o pedido (ex.
  o produtor Terracota), **sem site** nos campos de info/mod e sem a
  palavra "corrigida" nem equivalente — só o tipo da faixa/versão.
- **Pasta do artista/aka** no rb-songs (paralela às existentes, ex.
  `songs/o produtor/Terracota/` ao lado de `BlackTie/`), visível para
  APK/apps; commit/push só com ordem expressa e confirmação no remoto.
- **RB40 stock-compatível**: `.rbs` válido que abre no ReBirth original
  sem erro; chunks extras do Reborn (kit/master/FX dedicado) ignoráveis
  pelo stock, nunca quebrando o arquivo.
- Entrega completa no mesmo pacote: `.rbs` baixável com nome final +
  render de prova + QC medido (§6.6) + o que mudou por máquina. Nada de
  só-ouvir nem nome curto para caçar depois.
- **Cada RBS novo vira um kit 808+909 no Reborn (o dono, 23/12/2026
  16:50, regra permanente):** toda faixa nova nossa gera o kit próprio
  do par 808+909 dela, publicado no índice drum-kits do
  `esaaraujo-lab/reborn-338-samples` com `listed: true`, masterizado
  por voz (`reborn-masterizacao-voz-kits-mods`), RKIT certo/GLOB sem
  banner (gate E-KIT-11, `reborn-kits-808-909`) — entra sozinho nos
  apps pelo índice online, sem release nova. Commit/push sob a
  autorização permanente (21/12/2026). Registrar o kit no relatório
  da entrega (nome, índice, commit). Master: `skill-master-reborn`.

## Skills relacionadas

- `ia-master` — roteador da Reborn AI (esta skill registrada lá).
- `ia-estilos`, `ia-techno`, `ia-hard-techno`, `ia-drum-and-bass` — estilo/BPM/baixo/303 e harmonização por slot.
- `ia-hard-drums-bass` — o estilo Hard Drum & Bass (marchas, kits, clímax); §6 aqui é o procedimento de produção dele.
- `ia-pet-duo-hardtechno`, `ia-hard-techno-produtores` — alvos medidos do lado hard (espectro/steps/energia).
- `reborn-copiar-patterns` — mecânica de copiar slots/TRAK/knobs entre músicas (§6.2 é a adaptação musical).
- `reborn-teoria-musical` §10 — Círculo de Quintas + Roda de Camelot (teoria central única; aqui só aplicação).
- `reborn-musica-eletronica`, `reborn-psicologia-musical` — sound design/mix e arco de energia.
- `ia-patterns`, `ia-mp3-midi`, `ia-apis-opcionais` — motor, MP3→MIDI, APIs opcionais.
- `reborn-samples`, `reborn-sampler-kit`, `reborn-criacao-mods-songs`, `reborn-masterizacao` — destino dos stems/samples curados.
- `producao-dnb-two-step` §7 — fusão dos três reels de 23/12/2026
  (club 175 snare deslocado/hats offbeat + two-step clássico 174
  ghost/ride/velocity + tabela de mix gain staging kick>baixo>lead>
  hats>FX), modelo "Club Loop 175"; reusar sempre que o pedido for
  DnB club/two-step com mix hierarquizada.
- **Regra permanente (23/12/2026): cada RBS novo vira kit 808/909**
  próprio ("Especial <faixa> 808/909", slots completos, listed:true,
  índice drum-kits do reborn-338-samples commit/push) e entra no
  RKIT/GLOB da faixa sem banner — detalhe em
  `producao-dnb-two-step` §7.
