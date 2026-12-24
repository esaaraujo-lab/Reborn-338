---
name: reborn-masterizacao
description: "Tutorial completo + presets de masterização para o motor do Reborn 338. Criada por ordem do dono (10/12/2026 00:01): presets de masterização por canal no motor, para cada instrumento soar mais nítido e cristalino antes e depois dos efeitos, e uma masterização na saída. A pergunta dele era qual…"
---

# Masterização — Reborn 338 (presets por canal e por estilo)

Tutorial completo + presets de masterização para o motor do Reborn 338. Criada por ordem do dono (10/12/2026 00:01): presets de masterização por canal no motor, para cada instrumento soar mais nítido e cristalino antes e depois dos efeitos, e uma masterização na saída. A pergunta dele era qual a melhor abordagem — presets por estilo (hard techno/schranz um tipo, DnB outro, house outro, techno outro) — e a resposta está nesta skill: **duas camadas** (§1). **Adendo do dono (10/12 00:09):** na 808 e na 909, a masterização é **por voz** — cada tambor (BD, SD, CH, OH...) tem seu próprio strip — e não só um strip por máquina. Essa é a **terceira camada** (§1, detalhe em `vozes/808-909.md`).

**Esta skill é o spec/tutorial. NÃO é a implementação no motor.** A implementação vem depois, em outra frente, seguindo o §8. Nada aqui afirma que um bloco DSP já existe: o que existe e o que falta está mapeado no §8 com arquivo:linha do motor.

## Como usar esta skill

- Para entender o sistema: lê o §1 (as camadas) e o §2 (fundamentos). Para montar um preset: escolhe o estilo no §6 e lê o arquivo do estilo em `estilos/` — cada arquivo tem a cadeia master completa com valores.
- Para o strip de um instrumento: §3 (por máquina) e `vozes/808-909.md` (por voz, 808 e 909). O strip da voz alimenta o strip da máquina, que alimenta o master bus.
- Para implementar no motor: §8 (formato dos presets, mapeamento de parâmetros, blocos DSP necessários, o que já existe e o que falta) e §9 (Decides — o que o dono precisa escolher antes da implementação). O detalhe de DEV está em `dsp-implementacao.md` (arquitetura de cada bloco DSP: fórmulas, faixas, armadilhas, testes) e `dsp-medidores-testes.md` (medidores, dither, oversampling, latência, corpus golden, presets/automação).
- Para aprender a masterizar na prática: `tutoriais/` (masterizar do zero em 7 passos, diagnóstico de 12 sintomas, referência/A/B e gain staging, ordem da cadeia e erros clássicos) e `loudness-metering.md` (LUFS/true peak/LRA/PSR em profundidade, medidores, entrega).
- Regras que valem para tudo aqui: o ouvido do dono é o QC final; os valores são pontos de partida medidos/pesquisados, não lei — se soa certo, está certo; se soa errado, esta skill diz onde procurar.
- Não repete o que já existe: tipos de sample e frequências em `reborn-samples`; escalas e modos em `reborn-teoria-musical`; síntese e mixagem em `reborn-musica-eletronica`; BPM/papel do baixo/bumbo/303 por estilo em `ia-estilos`; aprofundamento por estilo em `ia-techno`, `ia-hard-techno` e `ia-drum-and-bass`. Lê essas skills antes de montar qualquer preset.

## Mapa da skill (navegação)

| Arquivo | O que tem |
|---|---|
| `SKILL.md` (este) | O mapa, as três camadas, fundamentos, strips por máquina, presets por estilo (tabela), fluxo de trabalho, implementação no motor, Decides, fontes |
| `estilos/hard-techno-schranz.md` | Preset master hard techno/schranz + ajustes por subestilo |
| `estilos/drum-and-bass.md` | Preset master DnB + por subestilo (14 subestilos) |
| `estilos/techno.md` | Preset master techno + ajustes por subestilo |
| `estilos/house.md` | Preset master house |
| `estilos/acid.md` | Preset master acid (house/techno/trance) |
| `estilos/trance.md` | Preset master trance (uplifting) |
| `estilos/minimal-deep.md` | Preset master deep house / minimal / deep tech |
| `estilos/electro.md` | Preset master electro (electro house / big-room) |
| `estilos/dubstep.md` | Preset master dubstep/brostep (a faixa mais pesada do catálogo) |
| `estilos/melodic-techno-prog-house.md` | Preset master melodic techno + progressive house (um preset, dois gêneros) |
| `estilos/psytrance.md` | Preset master psytrance/goa (proteger o pump kick/bass) |
| `estilos/hardstyle.md` | Preset master hardstyle (kick tonal distorcido, menor PLR do catálogo) |
| `estilos/liquid-dnb.md` | Preset master liquid DnB (a música respirar — limiter é segurança) |
| `estilos/neurofunk.md` | Preset master neurofunk (o mid-bass é o lead) |
| `vozes/808-909.md` | Strips por voz 808/909 + veredito de viabilidade + faseamento |
| `glossario.md` | Glossário — todos os termos da skill, em ordem alfabética |
| `tutoriais/masterizar-do-zero.md` | Tutorial: masterizar uma track do zero em 7 passos |
| `tutoriais/diagnostico.md` | Diagnóstico: 12 sintomas, a causa e o bloco que resolve |
| `tutoriais/referencia-gain-staging.md` | Referência/A/B, gain staging, o mito do −6 dB |
| `tutoriais/ordem-da-cadeia-e-erros.md` | Ordem da cadeia em 10 slots + 15 erros clássicos + truques |
| `dsp-implementacao.md` | O lado DEV (parte 1): arquitetura de cada bloco DSP (EQ, compressor, multibanda, saturador, clipper, limiter) — fórmulas, faixas, armadilhas, testes |
| `dsp-medidores-testes.md` | O lado DEV (parte 2): medidores LUFS/true peak/correlação, dither, oversampling, latência, corpus golden bit-exato, presets/automação |
| `loudness-metering.md` | LUFS/true peak/LRA/PSR em profundidade, medidores, formatos de entrega, dois masters (club + streaming) |

## 1. O sistema: três camadas (a melhor abordagem)

A pergunta do dono — preset por estilo ou por canal? — tem resposta nas duas, em camadas diferentes. A clareza e a loudness nascem em lugares diferentes da cadeia, e confundir os dois é o erro mais comum de masterização.

```
VOZ (808/909) → MÁQUINA (strip do canal) → EFEITOS → MASTER BUS (por estilo) → SAÍDA
   §5              §3                          §2             §6 + estilos/
```

### Camada 1 — por voz: cada tambor no seu espaço (808 e 909)

Cada voz da 808 e da 909 tem seu próprio strip (EQ + compressor + saturação). É aqui que o kick deixa de brigar com a snare, o hat deixa de apitar e cada transiente fica no seu lugar. Detalhe completo em `vozes/808-909.md`. O sampler/707 usa a mesma lógica por lane (o lane é a voz do sampler).

### Camada 2 — por máquina: cada instrumento claro e cristalino

Cada máquina (303-1, 303-2, 808, 909, 707/sampler) tem seu próprio channel strip (EQ + compressor + saturação). **A clareza vem daqui, não do master.** O strip do canal faz o EQ subtrativo (tirar o que sobra, não empilhar boost), o controle de graves (cada instrumento na sua faixa) e a saturação leve (harmônicos que fazem o instrumento aparecer sem subir o volume). A estrutura do strip é a **mesma** para todas as máquinas — o que muda é a afinação por instrumento (§3). Um instrumento que já chega claro no master bus precisa de pouco no master; um instrumento sujo no canal nenhum master salva.

**Antes e depois dos efeitos:** o strip do canal fica ANTES dos efeitos (DIST/COMP/PCF/Delay/Reverb do motor). O som entra limpo e claro no efeito, e o efeito trabalha sobre um som já definido — distorção sobre som sujo vira lama; reverb sobre som sujo vira nuvem. Depois dos efeitos, o master bus (§6) só cola, nivela e protege — não corrige o que o canal não resolveu.

### Camada 3 — por estilo no master bus: o caráter e a loudness

A cadeia master (EQ → compressão glue → multibanda → saturação → clipper → imagem estéreo → limiter) **muda por estilo**, porque cada estilo tem alvo de loudness, balanço tonal e agressividade diferentes. Hard techno/schranz é o extremo (alto, agressivo, clipper pesado); DnB é o mais alto de todos em LUFS medido, mas com o sub a carregar o peso; house e minimal/deep preservam o groove e o transiente. Os presets por estilo estão em `estilos/` — um arquivo por estilo, cada um com a cadeia completa e valores concretos.

### Por que não um preset só, e por que não só por estilo

- Um preset master único para todos os estilos erra em todos: o que deixa o hard techno implacável esmaga o groove do house; o que preserva o minimal deixa o DnB pequeno na pista.
- Só presets por estilo, sem strips por canal, também erra: o master não separa o kick da snare nem tira a lama de 300 Hz — ele só empurra tudo junto para cima. A separação acontece no canal; o caráter acontece no master.
- Regra de ouro: **o canal resolve, o master realça.** Se o master precisa de mais de 3 dB de correção em qualquer banda, o problema está no canal (ou no sample) — volta para o §3, não aperta o master.

## 2. Fundamentos

### Fluxo de sinal (o caminho do som)

```
voz 808/909 (strip da voz, §5)
  → bus da máquina → strip da máquina (§3: EQ → compressor → saturação)
  → efeitos do motor (DIST → PCF → COMP → Delay → Reverb, nesta ordem — ver §8.1)
  → master bus (§6: EQ → glue → multibanda → saturação → clipper → imager → limiter)
  → saída (teto de true peak, §2.4)
```

No motor do Reborn hoje o fluxo é: máquina → rack dedicado (PCF → Delay → Dist → Comp) → inserts compartilhados (DIST → PCF → COMP, uma instância de cada) → duck de sidechain (só nas 303) → drum trim (só 808/909) → level/pan → delay compartilhado → mix com retorno de reverb → COMP no master (se ligado) → master gain → bitcrusher → medidores de pico → saída. Os strips (§3, §5) e a cadeia master (§6) entram **antes** do master gain e **depois** dos efeitos — ver o mapa exato no §8.1.

### Clareza: o que faz um instrumento soar nítido e cristalino

- **EQ subtrativo primeiro.** A nitidez não vem de boosts empilhados — vem de tirar o que sobra. Corta a lama (200–400 Hz), corta o grave que não é do instrumento (HPF por voz/máquina, §3 e §5), e só então, se faltar alguma coisa, dá um boost pequeno (+2–3 dB no máximo, Q largo).
- **Cada instrumento na sua faixa.** Kick e sub no grave (30–120 Hz), snare/clap nos médios (150 Hz–5 kHz), hats no agudo (6–12 kHz), lead nos médios-altos (2–5 kHz). Dois sons na mesma faixa ao mesmo tempo é briga — resolve-se tirando um deles, não subindo o volume dos dois.
- **Grave mono abaixo de 120 Hz.** Kick, sub e reese em mono. Estéreo só acima de 200 Hz (hats, pads, efeitos). Grave estéreo some em mono e some na pista, que é mono em grande parte dos sistemas. Consenso prático: mono abaixo de **120 Hz** (mínimo 80 Hz; 150–200 Hz se o low-end estiver solto). Fontes: bykhani, goldwire, Burnish (130 Hz techno), MAGOS (120 Hz).
- **Saturação leve antes do volume.** Harmônicos fazem o instrumento aparecer em caixas pequenas e no meio da mix sem subir o fader. Saturação demais no grave embaça os low-mids; saturação no agudo demais deixa o som áspero.
- **O transiente é sagrado.** O click do kick (2–4 kHz) e o crack da snare (2–5 kHz) são o que o ouvido usa para localizar cada tambor. Compressor com attack rápido demais mata o transiente; limiter empurrado demais mata o transiente; clipper corta só a ponta e preserva o corpo (§2.5).

### Loudness: LUFS, true peak, LRA e crest

- **LUFS integrado:** a loudness percebida da faixa inteira (média com gating). É o número que decide se a track soa forte ou pequena ao lado das outras no set. Os alvos por estilo estão no §6 — e são **faixas, não números únicos**: as fontes medem diferente (ver §6.1).
- **True peak (dBTP):** o pico real reconstruído, com detecção inter-amostra. Um limiter com teto em 0 dBFS **não** impede violação de true peak — é preciso limiter com detecção de true peak. Teto: **−1,0 dBTP** para streaming; **−0,3 dBTP** para club. Nunca mirar TP positivo (faixas lançadas medem até +2,4 dBTP por escape na codificação — isso é o que escapa, não o alvo).
- **LRA (loudness range, em LU):** a diferença entre as partes mais altas e mais baixas. EDM: tipicamente 4–7 LU. LRA pequeno = tudo no mesmo volume (cansativo); LRA grande = contraste (o drop bate porque o breakdown estava quieto).
- **PSR / crest (dB):** a diferença entre o pico e o RMS — o quanto de transiente sobrou. Crest baixo = som esmagado; crest alto = transiente vivo. No drop do trance, PLR 8–10 dB; abaixo de 6 dB o kick está morto. **Convenção desta skill (duas definições incompatíveis circulam):** PSR = pico (true peak) − loudness short-term, com PSRmin ≥ 8 como referência (Ian Shepherd / AES 2017); a outra definição (Smax − I, do JSM Loudness) é chamada aqui de **"Smax−I"**, nunca de PSR. Detalhe em `loudness-metering.md` §1.3. No Reborn, o medidor de PSR implementa a definição (A) — ver `dsp-medidores-testes.md` §1.
- **Correlação estéreo:** manter **> 0** sempre; ideal **+0,4 a +1,0**; abaixo de 0 é problema sério de fase. Medições reais: techno/house +0,87–0,90; DnB +0,84. Checar a correlação **por banda**, não só global: low-end em −0,2 com global em +0,5 é problema escondido. Medidores e ballistics em `loudness-metering.md` §4 e implementação em `dsp-medidores-testes.md` §1.
- **Dois masters, não um:** o master de club (alto, valores do §6) e o master de streaming (−14 LUFS Spotify/YouTube/Tidal/Amazon, −16 LUFS Apple Music, TP −1 dBTP). O streaming normaliza tudo para baixo — um master de club a −6 LUFS chega ao ouvinte no mesmo volume que um a −9, só que com a dinâmica destruída. A prática corrente é entregar os dois.

### A cadeia master: ordem e valores de partida

Ordem consensual em **10 slots** (a ordem de 8 blocos do §2.4 original foi expandida — detalhe e justificativa em `tutoriais/ordem-da-cadeia-e-erros.md`). Cada bloco tem sua função — pular um bloco é válido quando ele não tem o que fazer (ex.: sem multibanda quando a mix já está equilibrada). O que **nunca** muda de lugar: o limiter sempre por último, o dither sempre por último de tudo (só ao reduzir bit depth), e o EQ corretivo sempre antes do compressor.

| # | Bloco | Valores típicos |
|---|---|---|
| 1 | HPF / EQ corretivo (fase linear) | HPF 20–30 Hz, 12 dB/oct; cortes cirúrgicos 2–4 dB em ressonâncias (geralmente 200–350 Hz); shelf de ar +1–2 dB @ 12–16 kHz |
| 2 | Compressão glue (wideband) | Ratio 1,5:1–2:1; attack 10–30 ms; release auto; GR 1–2 dB |
| 3 | EQ tonal | Shelves/bells largos para o balanço do estilo (ver cada arquivo em `estilos/`) |
| 4 | Multibanda | Crossovers ~120–250 Hz / ~2–2,5 kHz (3 bandas) ou ~120 Hz / 1 kHz / 6 kHz (4 bandas); ratio 1,5:1–3:1 por banda; máx. 4 dB de GR por banda; graves mais lentos (30–50 ms / 300–500 ms), agudos mais rápidos; default genérico 5–10 ms / 100–150 ms; banda grave só: crossover ~120 Hz, attack lento, GR 1–2 dB |
| 5 | Imager estéreo | Largura suave 100–115% para club; 115–130% widening gentil de mix cheia; 140–160% só para pad/synth isolado; mono abaixo de 120 Hz |
| 6 | Saturação | Drive 1–3 dB (soft sine/tube); mix 30–100% conforme a agressividade |
| 7 | Clipper | 1–3 dB dos picos mais altos (hard ou soft clip) |
| 8 | Limiter (sempre por último) | Teto −1,0 dBTP (streaming); GR 2–3 dB nas partes mais altas; se o alvo é ≥ −8 LUFS, teto −1,5 a −2,0 dBTP |
| 9 | Dither | Só ao reduzir bit depth (16-bit), TPDF + noise shaping, por último de tudo |
| 10 | Medidores | LUFS (M/ST/I), true peak, LRA, PSR, correlação — pós-tudo, no ponto de entrega (`loudness-metering.md` §4) |

Ordem alternativa documentada: EQ corretivo → glue → EQ tonal → saturação → limiter (sem multibanda, quando a mix já está equilibrada). Mix de pré-master: pico −6 a −3 dBFS, sem limiter no mix bus. Quando mudar a ordem: EQ tonal depois do glue quando o glue mudou o balanço; saturação antes do EQ tonal quando se quer colorir antes de moldar; multibanda depois do glue quando o problema é por faixa, não global. Detalhe em `tutoriais/ordem-da-cadeia-e-erros.md` e implementação DSP de cada bloco em `dsp-implementacao.md`.

### Saturação vs clipper vs limiter

| Processo | Mecanismo | Quando usar | Quanto (típico) | Custo |
|---|---|---|---|---|
| **Saturação** | Curva não-linear de joelho longo; dobra o sinal bem abaixo do teto, adiciona harmônicos em todo o sinal | Cor, densidade, calor; quando o objetivo é timbre | 0,5–2 dB de drive no master; 1–3 dB; 3,2 dB / 45% blend (perfil techno Burnish) | Adiciona densidade sem achatar transiente; em excesso, embaça low-mids |
| **Clipper** | Age amostra a amostra; tudo abaixo do teto passa intacto, acima é achatado (hard) ou arredondado (soft) | Picos curtos e altos que se quer eliminar sem pumping: transientes de kick/snare, picos do master | 1–2 dB; 1–3 dB; hard techno 2–4 dB; 0,5–1 dB de hard clip no kick = mais punch | Preserva o corpo; 1–2 dB em transiente curto é inaudível como distorção; em nota sustentada (pad/lead) soa quebrado |
| **Limiter** | Compressor de ratio ∞, attack 0,05–1 ms + lookahead; reduz o ganho de **todo** o sinal ao redor do pico | Último estágio: teto garantido e o mínimo de distorção adicionada | GR 2–3 dB nas partes altas; 3–6 dB no máx.; >6 dB = som esmagado | Mantém a forma de onda; empurrado, achata transientes, bombeia e "encolhe" a mix |

**Regra de ouro (3 fontes concordam): clipper um pouco + limiter um pouco, nunca um só muito.** O clipper tira 2–3 dB de pico que o limiter teria que trabalhar; o limiter a 6+ dB sozinho é pumping + transiente morto. Para preservar o transiente do kick: attack lento no glue/multibanda (≥10–30 ms), clipper antes do limiter (o clipper corta só a ponta, o limiter não precisa "respirar" a cada kick), e nunca deixar o limiter fazer todo o ganho de loudness.

### Estéreo no master

| Item | Valor |
|---|---|
| Mono abaixo de | **120 Hz** (consenso prático; 80 Hz mínimo; 150–200 Hz se o low-end estiver solto) |
| Largura (width) | Suave: 100–115% para club; 115–130% widening gentil; 140–160% só para pad/synth isolado; acima disso, risco de cancelamento em mono |
| Correlação (master) | Manter **> 0** sempre; ideal **+0,4 a +1,0**; mix geral **> +0,3** |
| Por faixa | Sub 20–80 Hz: mono sempre; baixo 80–200 Hz: mono/quase-mono; low-mid 200–500 Hz: largura mínima; médios 500 Hz–2 kHz: moderada; >2 kHz: largura total (pads, reverbs, hats) |
| Checagem | Ouvir em mono (width 0%): nada pode sumir — atenção a baixo/kick; correlação por banda, não só global |

## 3. Strips por máquina (canal) — EQ + compressor + saturação

Ordem geral do strip: **EQ corretivo → compressão → saturação → EQ criativo/pós-distorção → sends**. Threshold não se fixa em número absoluto — ajusta-se até o GR alvo. Os valores abaixo são pontos de partida pesquisados (fontes: f8ware, sellbeatsnow, mixrunners, audiospectra, beatmakingtools, armonai, sonaa, soundarchitect, roastyourmix, abletonic, weaponsounds, mixinggpt).

### 303-1 / 303-2 (baixo acid — o instrumento que mais precisa de strip)

A 303 é ao mesmo tempo baixo e melodia — e é onde a clareza mais se ganha ou se perde. Nas demos do dono a 303 é GRAVE: notas baixas, cutoff contido, ressonância a serviço do peso. Uma 303 fina e aguda é defeito.

| Bloco | Valores |
|---|---|
| EQ | HPF 30–40 Hz (50 Hz se houver sub separado; 80 Hz se o sub sine assume <80 Hz); manter 60–150 Hz se a 303 é o baixo; EQ dinâmico −3–6 dB no pico de ressonância (1–3 kHz, até 4 kHz); LPF 8–10 kHz se a distorção gerar agudos demais; pós-distorção: tirar excesso 200–400 Hz |
| Compressor | FET 4:1 (ou 6:1), attack 1–3 ms, release ~50 ms; GR 3–6 dB para conter picos de ressonância/acento |
| Saturação | Overdrive/distorção pós-303, mix 30–100% (de morno a rave acid); **saturar antes do filtro** ou antes do delay; drive 3–6 dB (Ableton Saturator Analog Clip) |
| Parâmetros de partida da 303 | Cutoff 25–35%, ressonância 60–85%, env mod 50–70%, decay 30–50%, accent 50–80% |

### 808 (máquina — o grave e o sub)

O strip da máquina 808 cola as vozes (o detalhe por voz está em `vozes/808-909.md`). O kick 808 é sub + corpo + click — e o sub é dono do grave: nada mais pode ocupar 30–90 Hz no mesmo instante.

| Bloco | Valores |
|---|---|
| EQ | HPF 25–30 Hz; fundamental = nota-raiz do kit; boost 60–80 Hz no corpo; o sub sine vive em 40–80 Hz com LPF 100–120 Hz |
| Compressor | 4:1–8:1; attack 1–3 ms (consistência) ou 10–30 ms (punch); release 100–150 ms; GR 2–4 dB |
| Saturação | Leve; a saturação ajuda a ouvir o sub em caixa pequena (harmônicos acima da fundamental, sem subir o grave) |

### 909 (máquina — o pulso four-on-the-floor)

O strip da máquina 909 cola as vozes (detalhe por voz em `vozes/808-909.md`). O kick 909 é o pulso: click + corpo + cauda curta.

| Bloco | Valores |
|---|---|
| EQ | HPF 25–30 Hz (peak-time: 45 Hz para traduzir em caixa pequena); +2–3 dB @ 50–60 Hz (corpo); −3–4 dB @ 250–400 Hz (caixa); +2 dB @ 3–5 kHz (click) |
| Compressor | 4:1; attack 10–30 ms (ou 2 ms para colar layers); release 50–100 ms; GR 2–4 dB. Muitas vezes **nenhum** — clipper 2–3 dB no lugar |
| Saturação | Leve, para o click; hard techno: overdrive serial → clipper; Saturator Soft Clip 20–30% drive (Zonneveld) |

### 707 / sampler (lanes — a voz do sampler)

O sampler/707 tem 11 lanes e cada lane é uma voz: o strip por lane usa os mesmos valores por tipo de tambor de `vozes/808-909.md` (kick de sampler usa o strip de BD, snare de sampler o de SD, e assim por diante). O strip da máquina sampler cola as lanes. Atenção: o sampler toca samples — um sample clipado na origem não se corrige com strip (vai para troca, `reborn-criacao-mods-songs`); o strip só trabalha sobre sample limpo e dentro do teto de −6 dBFS.

| Bloco | Valores |
|---|---|
| EQ | Por lane, pelo tipo de tambor (`vozes/808-909.md`); HPF por lane para tirar o grave que não é dela |
| Compressor | Glue leve por máquina; compressor por lane só quando a lane tem pico que escapa (ex.: snare de sampler) |
| Saturação | Leve por lane; o sampler já traz o caráter do sample — saturar demais apaga o que o sample tem de próprio |

### Sub / baixo sine (quando o baixo não é a 303)

| Bloco | Valores |
|---|---|
| EQ | Sine mono 40–80 Hz; HPF 25 Hz; LPF 100–120 Hz |
| Compressor | Sidechain do kick 4–6 dB (acid) a 6–12 dB (EDM pumping), release 100–200 ms; compressor próprio leve ou nenhum |
| Saturação | Nenhuma ou mínima (sine puro distorce fácil) |

### Pad / lead (quando o estilo pede)

| Instrumento | EQ | Compressor | Saturação |
|---|---|---|---|
| Pad | HPF 100–250 Hz (200–400 Hz para pads de fundo); corte 300–500 Hz (lama); M/S: cortar <200 Hz só nos sides | Raramente comprime (já é plano); sidechain do kick 4–6 dB para movimento | Sutil **antes** do EQ para synths digitais; largura 50–70% (não full) |
| Lead / supersaw | HPF 150–300 Hz (200 Hz para plucks brilhantes); "money freq" 2–3 kHz, boost +2–4 dB Q 2–4; presença 2–5 kHz; de-esser 7–9 kHz em supersaw | 3:1–4:1; attack 5–15 ms (10–20 ms para leads moderados); release 100–200 ms; GR 2–4 dB; agressivo (FET): 6:1–8:1 | Tube 20–40% drive (calor/presença); agressivo: Decapitator/Saturn para grit; harmônicos em 2–8 kHz |

### Bus de bateria (cola as máquinas de tambor antes do master)

| Bloco | Valores |
|---|---|
| Glue | 2:1–4:1, attack 10–30 ms, release auto/100 ms, GR 2–4 dB |
| Paralela | 8:1–10:1, attack 1–5 ms, GR ≥10 dB, blendada por baixo |
| Clipper | Soft clipper 2 dB no bus (acid techno: glue 4:1 paralelo 65% + soft clipper 2 dB) |

## 4. O sidechain (o ducking que deixa o kick socar e o baixo pesar)

O baixo abaixa no instante do kick e volta logo depois. É o que deixa o kick socar e o baixo pesar ao mesmo tempo. Sem ducking, kick e sub se somam e o grave estoura ou some.

- No motor do Reborn já existe um ducker de sidechain (`orb-engine/src/sidechain.rs`): fonte 808/909/ambos, depth 0–100% por TB (def. 55), release 20–1000 ms (180), attack fixo 1 ms, hold fixo 10 ms. Ducha as 303 e o sampler.
- Valores de partida: acid 4–6 dB de ducking; EDM pumping 6–12 dB; release 100–200 ms.
- No Reborn, o ducking entre kick e baixo também é decisão de arranjo e de escolha de samples: notas de baixo fora do tempo do kick, sub curto quando o kick é longo, e o teto de −6 dBFS por sample impedindo que a soma estoure (`reborn-musica-eletronica` §4).
- O que falta no ducker atual: attack ajustável (hoje fixo em 1 ms) e depth por máquina (hoje por TB) — ver §8.4.

## 5. Strips por voz — 808 e 909 (a terceira camada)

**Detalhe completo em `vozes/808-909.md`.** Resumo do sistema:

- A 808 tem 12 vozes de render em 11 saídas (BD A, BD B, SD, LT, MT, HT, RS/CL, CP/MA, CB, OH, CH, CY) e a 909 tem 12 vozes de render em 11 saídas (BD A, BD B, SD, LT, MT, HT, RS, CP, CH, OH, CC, RC). Cada voz tem seu próprio strip (EQ + compressor + saturação) — a voz é o canal. O ponto de inserção já existe no motor (`process_split`/`render_split` — cada voz rende no seu próprio buffer).
- O strip da voz alimenta o strip da máquina (§3), que alimenta o master bus (§6). A voz resolve o tambor; a máquina cola os tambores; o master dá o caráter do estilo.
- O veredito de viabilidade: **viável com ressalvas — não recomendado como v1 completa** (66 instâncias DSP novas, ~130–200 parâmetros novos no VST3, e o EQ teria de ser criado do zero; o ganho audível concentra-se em BD, SD, CP e OH/CH). Faseamento recomendado: fase 1 por máquina (v1), fase 2 por voz só onde dói (8 strips), fase 3 o resto — e só se a fase 2 provar que compensa. Detalhe e motivos em `vozes/808-909.md`; Decide D-MST-3 (§9).
- O sampler/707 usa a mesma lógica por lane — o lane é a voz do sampler, e o strip por lane usa os valores por tipo de tambor do arquivo de vozes.

## 6. Presets master por estilo

Cada estilo tem seu arquivo completo em `estilos/` (cadeia com valores). A tabela abaixo é o mapa rápido — **os valores são faixas, não números únicos**, porque as fontes medem diferente (§6.1). O arquivo do estilo é a referência; a tabela é o índice.

| Estilo | LUFS integrado (alvo club) | True peak | LRA | Arquivo |
|---|---|---|---|---|
| Hard techno / schranz | −6 a −4 | −0,3 dBTP club / −1,0 streaming | 4–8 LU | `estilos/hard-techno-schranz.md` |
| Drum and bass | −8 a −5 | −1,0 dBTP (−1,5 a −2,0 p/ streaming) | 3–6 LU | `estilos/drum-and-bass.md` |
| Techno (peak-time) | −8 a −6 | −0,3 dBTP club / −1,0 streaming | ~5 LU | `estilos/techno.md` |
| House | −9 a −7 | −1,0 dBTP | ~6 LU | `estilos/house.md` |
| Deep house / minimal / deep tech | −10 a −9 | −1,0 dBTP | até 8 LU | `estilos/minimal-deep.md` |
| Acid (house/techno/trance) | −9 a −8 | −1,0 dBTP | 8–10 dB PLR no drop | `estilos/acid.md` |
| Trance (uplifting) | −9 a −8 | −1,0 dBTP | 8–10 dB PLR no drop | `estilos/trance.md` |
| Electro (electro house) | −7 | −1,0 dBTP | — | `estilos/electro.md` |
| Dubstep / brostep | −6 | −1,0 dBTP | — | `estilos/dubstep.md` |
| Melodic techno / progressive house | −10 | −1,0 dBTP | 6–9 LU | `estilos/melodic-techno-prog-house.md` |
| Psytrance / goa | −8 | −1,0 dBTP | 4–7 LU | `estilos/psytrance.md` |
| Hardstyle | −7 | −1,0 club / < −2 streaming | 2–6 LU | `estilos/hardstyle.md` |
| Liquid DnB | −8,5 | −1,0 dBTP | 6–9 LU | `estilos/liquid-dnb.md` |
| Neurofunk | −6,5 | −1,0 club / < −2 streaming | 3–5 LU | `estilos/neurofunk.md` |

**Streaming (todos os estilos):** −14 LUFS Spotify/YouTube/Tidal/Amazon, −16 LUFS Apple Music, TP −1 dBTP. Prática corrente: dois masters — club (valores acima) + streaming (−14, ou −10 a −12 para eletrônica).

### 6.1 Por que as fontes divergem (ler antes de discutir um número)

Não existe padrão oficial de LUFS para club — os números são (a) medições de faixas lançadas ou (b) alvos de trabalho de engenheiros/serviços. Duas medições sistemáticas divergem ~1–2 LU: MasterBar (~50 faixas/gênero, out/2026, playlists curadas) mede mais alto que MixGraph (900 faixas, ago/2026, previews de loja). Exemplos:

- **DnB:** −5,3 (MasterBar, medido) vs −6,5 (MixGraph, medido) vs −6 (SIGNR) vs −7 (MAGOS) vs −8 ±2 (Unveil) vs −10 a −8 (TrackScore). Faixa honesta: **−8 a −5**, com nota de que −5,3 é o mais alto de todos os gêneros medidos.
- **Techno club:** −6,5 (MasterBar) vs −8,6 (MixGraph peak-time) vs −8 (alvos v-rma/BornCreative/SIGNR). Faixa: **−8,5 a −6,5**.
- **House:** −8,2 (MasterBar) vs −9,2 (MixGraph) vs −10,1 (DeepClass, deep house) vs −7 (Brizm). Faixa: **−10 a −7**, deep/minimal no lado baixo.
- **Hard techno/schranz:** sem medição separada de schranz — usar hard techno (−6,7 medido; alvos −6 a −4) e anotar que schranz é o extremo superior dessa faixa.
- **TP de club master:** −1,0 dBTP (regra de streaming) vs −0,3/−0,1 dBTP (prática de club) vs +0,3 a +2,4 dBTP medidos em faixas lançadas (não é alvo, é o que escapa na codificação). Recomendação: teto −1,0 dBTP para streaming, −0,3 dBTP para club, nunca mirar TP positivo.
- **LRA:** EDM 4–7 LU; DnB 3–6 LU (Unveil) vs 6,4 LU medido (MasterBar); techno 4,7 LU medido vs 4–8 LU alvo hard techno. Usar faixas por estilo, não número único.
- **Energia por faixa (MasterBar):** techno tem mais sub que house (37% vs 28% da energia abaixo de 60 Hz); DnB reparte sub/grave/low-mid quase por igual (28–29% cada).

### 6.2 Camelot / roda de produção (revisão 14/12/2026, ordem do dono)

Preset de master não existe fora da roda: cada arquivo em `estilos/` declara o lado da roda do estilo (detalhe por preset; teoria central em `reborn-teoria-musical` §10, sem duplicar a tabela).

- **Lado A (menor), miolo 4A–9A:** techno, hard techno/schranz (4A–6A, raiz grave), DnB/neuro/liquid, acid, trance, psytrance, dubstep, hardstyle, minimal/deep, melodic.
- **Lado B (maior) aparece:** house/tech house, Detroit, electro funk; relativo A↔B é a transição de humor.
- **HPF do master abaixo do fundamental da raiz** (raiz E1–A1 = 41–55 Hz no DnB; F1 ≈ 43,7 Hz): HPF 25–30 Hz preserva; raiz mais grave pede HPF mais baixo, nunca cortar a tônica.
- **Crossover mono acima do fundamental:** 120 Hz padrão; DnB 150–200 Hz (grave mono <200 Hz, `ia-drum-and-bass`); psytrance/dubstep <150 Hz rigoroso.
- **Master não corrige harmonia:** kick/rumble/sub/303 fora da roda (mesma chave, ±1, relativo; +2 só salto deliberado) é defeito de kit/mod, não de preset. Afinação de referência = sub+kick.
- **BPM confere com `ia-estilos`:** preset aplicado fora da faixa de BPM do estilo é estilo errado, não preset errado (ex.: techno >140 com kick distorcido = hard techno).

### 6.3 Biblioteca ampla + fontes auditadas (14/12/2026, ordem do dono)

Índice máquina: `presets-index.json` (38 presets desde §6.4: 14 originais + 14 da biblioteca ampla + 10 da análise da coleção). Novos da biblioteca ampla: trap, hip-hop, lo-fi, synthwave, industrial, hardcore-gabber, jungle, breakbeat, uk-garage, tech-house, prog-psy, jump-up-rollers, halftime, atmospheric-dnb — cada um arquivo completo em `estilos/` com cadeia, alvos, Camelot e erro típico.

Fontes auditadas (licença/crédito; valores factuais adaptados, nenhum material proprietário copiado):
- GitHub `ope-olatunji/audio-mastering-mcp` — MIT; método da cadeia (EQ→glue→multibanda→saturação→imager→limiter, loudnorm 2-pass) confere com a nossa.
- GitHub sarantasoundworks — licença própria SSFL; só referência de existência, nada copiado.
- mastacraf — licença não declarada; só método preset TOML/índice, nenhum valor copiado.
- Tutoriais/cursos: Ableton Atlas (industrial/hardcore/jungle), SONAA gabber, BornCreative chain builder, mastering.to hip-hop, saucemastering trap, magicmaster — faixas LUFS/TP factuais, adaptadas e creditadas por arquivo.
- VST MAGOS (manual público) — alvos LUFS por estilo factuais (psy −7,5, prog psy −8,5, house −8, DnB −7, techno −8) conferem com os nossos; cadeia proprietária não copiada.
- Regra: preset novo entra no `presets-index.json` e nesta seção no mesmo commit; fonte sem licença clara = só fato público com crédito, nunca texto/código.

### 6.4 Calibração pela coleção inteira (14/12/2026, ordem do dono)

Análise completa (`~/workspace/tools/masterizacao-analise/`, scripts + `out/*.json`): censo de **13.404 arquivos de música** (6.524 únicos por SHA-256; estilos do índice da coleção) e **845 mods** (731 com slots 808/909 analisados sample a sample: peak/crest/centroide/duração/sub; 450 com Camelot do catálogo HT/DnB, 294 confiantes), **240 kits** 707/808/909 do índice ao vivo (estilo/Camelot/centroide por lane) e **amostra renderizada estratificada por estilo e BPM: 409 renders de 8 compassos, 382 válidos** (265 com o mod próprio, resto Standard), medidos LUFS BS.1770 gated, true peak 4x, crest/PLR, correlação, espectro por banda e Camelot ponderado pelos patterns realmente usados na song.

Achados que calibraram os presets:

- **A coleção crua já clipa:** LUFS mediano −11,0, true peak mediano **+0,5 dBTP**, correlação mediana 0,997 (praticamente mono). Preset não é "mais volume": é teto true-peak + ganho de entrada calibrado por estilo (`lim_input_db` = alvo club − LUFS cru mediano do estilo, teto +5 dB) para a música típica do estilo chegar no alvo sem esmagar as já altas.
- **Espectro concentrado no grave:** low 60–250 Hz é 45–60% da energia na maioria dos estilos; sub 20–60 Hz 8–22% (minimal/ambient no topo, goa/electro embaixo); ar 6–20 kHz só 1–2%. Shelf de ar modesto e corte 250–400 Hz são a correção padrão; dub techno é a exceção (mid 250–2k = 34%, centroide mais alta).
- **Camelot da coleção é C-cêntrico:** 5A (C menor) e 8B (C maior) dominam todos os estilos (303 nasce em C); mods HT/DnB espalham melhor (5A 79/450, 11A 58, 1A 55). HPF 25–30 Hz e mono por estilo (§6.2) cobrem a roda sem cortar tônica.
- **Mods próprios já vêm com teto:** Black Tie HT/DnB com peak mediano −6,0/−6,5 dBFS nos slots (ceiling de fábrica do mod) e crest do kick HT só 5,9 dB (kick já saturado) contra 11–12 dB nos mods clássicos — preset de hard techno/DnB pode clipar menos o kick e mais o bus.
- **10 presets novos** dos estilos que a coleção/kits têm e a biblioteca não tinha: schranz, hardgroove, deep-house, detroit-techno, dub-techno, techstep, latin-afro, acoustic-jazz, idm-glitch, ambient-downtempo. Total **38**, todos publicados no índice ao vivo `mastering/index.json` do reborn-338-samples (JSON com `calibration.measured` por preset; enum `master_bus.preset` = estilo embutido mais próximo, identidade no nome/id — app antigo lê sem quebrar).
- Correções de divergência: DnB mono 120→180 Hz no JSON (skill já dizia 150–200), tetos club dubstep/neurofunk −2→−1,0 dBTP (streaming segue −2).

### 6.5 Variantes por estilo — conceitos de plugins conhecidos (15/12/2026, ordem do dono)

**33 presets novos** (total **71** no `presets-index.json`): 3 variantes × 11 estilos (techno, detroit-techno, schranz, drum-and-bass, jungle, hip-hop, trance, house, acid, electro, ambient-downtempo). IDs `<estilo>-transparente|quente|alto`, arquivo próprio em `estilos/` com cadeia completa, origem-conceito e erro típico. Os 38 existentes e seus IDs não mudaram.

| Variante | LUFS vs base | Caráter | Conceito público adaptado (crédito; nenhum preset/valor proprietário copiado) |
|---|---|---|---|
| `-transparente` | −1,5 LU | limiter invisível, dinâmica preservada, clipper 0,5 dB, GR limiter ≤1,5 dB | FabFilter Pro-L 2 Transparent/Safe + Pro-Q EQ dinâmico/mid-side; Ozone Maximizer IRC transparente + Imager multibanda; LANDR Low/Balanced, eMastered intensidade baixa |
| `-quente` | −0,5 LU | cola analógica, saturação 2,5 dB/50%, clipper 1 dB, GR ≤2 dB | Waves glue tipo SSL G-Master + truque Pultec boost+cut no grave; bx_masterdesk Foundation/Tone/THD; T-RackS vari-mu/ONE; Ozone Vintage |
| `-alto` | +0,5 LU (teto −0,3 dBTP club) | club/festival, clipper 2,5 dB compra loudness, GR ≤3 dB | FabFilter Pro-L 2 Aggressive/Punchy; Ozone Maximizer soft-clip + limiting multibanda; Waves L3 maximizer multibanda; LANDR High/Open, eMastered Punchy |

Exceções: ambient-alto +1,5 LU só até −11,5 e teto −1,0 (espaço é o som); detroit-alto = base (não endurecer); schranz-alto −4,0 é o extremo da faixa §6.1. Todos os valores são nossos, derivados do alvo club do estilo-base (§6/§6.4); dos plugins veio só o **conceito** descrito em manual/review público (fontes no fim da skill).

**Schema (compatível):** `version` segue 2; entradas novas acrescentam campos opcionais `base_style`, `variant`, `concept_origin[]` e `chain{}` (EQ/glue/multibanda/saturação/clipper/imager/limiter com valores) aos campos existentes `id/file/lufs_club_target`. Sem `measured` = variante não medida na coleção (não inventar medição). Consumidor antigo que lê só `id/file/lufs_club_target/measured` não quebra.

**Pendente publicação:** o índice ao vivo `mastering/index.json` do repo reborn-338-samples (§6.4) ainda tem os 38 — precisa update para as 33 variantes entrarem no app (enum `master_bus.preset` = estilo-base mais próximo, identidade no id/nome, como em §6.4). Não publicado nesta frente; aguarda verificação/ordem.

## 7. Como usar os presets (fluxo de trabalho)

1. **Escolhe o estilo** (§6) — um estilo por track. O estilo decide o preset master e o caráter dos strips.
2. **Monta o trio primeiro** (kick + snare + sub, `reborn-musica-eletronica` §8): se o trio não soa bem sozinho, nenhum strip salva — volta para o sample, não para o master.
3. **Aplica o strip da voz** (`vozes/808-909.md`) em cada tambor da 808/909 — HPF e corte primeiro, boost só se faltar.
4. **Aplica o strip da máquina** (§3) — cola as vozes, controla o grave, dá o caráter.
5. **Efeitos** (DIST/COMP/PCF/Delay/Reverb do motor) sobre o som já claro — o efeito trabalha sobre um som definido.
6. **Aplica o preset master do estilo** (`estilos/`) — na ordem da cadeia (§2.4). Ajusta o limiter por último, até o LUFS alvo, sem passar de 3 dB de GR no limiter.
7. **Checa em mono e em volume baixo** (`reborn-musica-eletronica` §7): se o kick e o baixo somem em volume baixo, o grave está fraco; se o som some em mono, o grave está estéreo. Os dois defeitos se corrigem na separação de frequências, não no volume.
8. **Checa o medidor** (LUFS + true peak + correlação — ver §8.4): LUFS dentro da faixa do estilo, TP ≤ −1,0 dBTP (streaming) ou ≤ −0,3 dBTP (club), correlação > 0.
9. **O ouvido decide por último:** a demo RBS é o teste. Se soa certo, não precisa de provar nada; se soa errado, esta skill diz onde procurar.

### Checklist rápido (antes de dizer que o preset está pronto)

- [ ] Cada voz da 808/909 com HPF e sem briga de faixa (`vozes/808-909.md`)
- [ ] Cada máquina com strip aplicado (§3) — nada chega sujo no master bus
- [ ] Grave mono abaixo de 120 Hz; nada some ao ouvir em mono
- [ ] Kick e sub não ocupam a mesma faixa no mesmo instante (ducking §4 ou arranjo)
- [ ] Master na ordem da cadeia (§2.4), cada bloco com bypass testado (tirar o bloco não pode piorar o som)
- [ ] Limiter com GR ≤ 3 dB nas partes mais altas; clipper + limiter, nunca limiter sozinho a 6+ dB
- [ ] LUFS dentro da faixa do estilo (§6); TP dentro do teto; correlação > 0
- [ ] Demo RBS de 5–7 min ouvida do começo ao fim — o preset vale para a track inteira, não só para o drop

## 8. Como implementar no motor

**Fonte do mapa abaixo:** investigação do código em `~/workspace/src/Reborn-338-webapp-save-export-fix` (branch `webapp-save-export-fix`, commit `88250fc`, 10/12/2026). Caminhos relativos à raiz do repo. Motor = `crates/orb-engine`, UI = `crates/orb-ui`, plugin = `crates/orb-plugin`. Se o código mudar, re-verificar antes de implementar.

### 8.1 Fluxo de sinal hoje (onde cada coisa entra)

Canais fixos: 0=303-1, 1=303-2, 2=808, 3=909 (`frame/mod.rs:541-549`; `song.rs:23-28`). Por canal, nesta ordem (`frame/mod.rs:1470-1827`, `Frame::block_taps`):

1. Máquina (303/808/909) → bus mono do canal
2. Rack dedicado do instrumento, se existir (PCF → Delay → Dist → Comp, `studio/dedicated.rs:269-274`)
3. Inserts compartilhados, **nesta ordem fixa**: DIST → PCF → COMP (`frame/mod.rs:1425-1431` — **uma única instância de cada, roteada para no máximo um canal ou o master**: DIST se `dist!=0`; PCF se `pcf_id==c+1`; COMP se `comp_id==c+2`)
4. Sidechain duck — só nas 303 (c<2), após os inserts (`frame/mod.rs`, `duck`)
5. Drum trim — só 808/909, ±12 dB (`studio/mod.rs:260-276`)
6. Medidor de pico do canal → acumulação no send bus → level/pan com smoothing 0,93/0,07 → L/R; em paralelo o sinal pós-pan alimenta o send de reverb (`studio/mod.rs:287-300`, `Studio::channel`)

Depois dos 4 canais fixos:

7. Módulos do rack modular (mesma matemática level/pan/send; **sem inserts compartilhados**) → 8. Sampler / 707 → 9. Delay compartilhado (send effect, lê o send bus) → L/R → 10. `Studio::mix`: soma o dry do sampler + retorno da reverb de convolução (predelay → HP → LP → width → return_gain) → 11. **Compressor no master, se `comp_id==1`** (estéreo) → 12. Master gain (`2*T[master]+1e-6`, `mixer_update`) → 13. **Bitcrusher F38-BCSH, se ligado** → 14. Medidores de pico master → 15. Saída: conversão `to_i16` com clamp em ±32767 (`frame/mod.rs:1829-1857`) — é um clamp na conversão, **não** um limiter.

**Sampler (TR-707 / 3-M4T1C, `studio/sampler.rs`, `studio/bus.rs:179-278`):** ordem interna: own PCF → own Delay → own DIST → own COMP → espelhos dos inserts compartilhados DIST/PCF/COMP (se ligados no sampler) → gain/pan → envia para o delay bus e para o reverb send. O dry do sampler só entra em L/R no passo 10 (`Studio::mix`), depois do delay compartilhado.

**Reverb:** convolução FIR estéreo zero-latência, 44,1 kHz (`studio/convolution.rs:1-130`), IR sintética gerada (`synthetic(preset, seconds 0,1–6,0)`) ou IR real enviada pela UI. É send/return, não insert.

### 8.2 Onde entram os strips e a cadeia master (proposta)

```
voz 808/909 ──► [NOVO strip da voz: EQ → comp → sat] ──► bus da máquina
máquina ──► [NOVO strip da máquina: EQ → comp → sat] ──► (entra no passo 2, antes do rack dedicado)
  ... fluxo atual (passos 2–10) ...
Studio::mix ──► master gain ──► bitcrusher ──► [NOVA cadeia master: EQ → glue → multibanda → sat → clipper → imager → limiter] ──► medidores ──► saída
```

- **Strip da voz:** antes do bus da máquina — cada voz é processada antes de somar com as outras vozes da máquina. É o único lugar onde o kick deixa de brigar com a snare.
- **Strip da máquina:** logo após o bus da máquina, antes do rack dedicado (passo 2) — o strip trabalha sobre o som somado da máquina, antes dos efeitos.
- **Cadeia master:** depois do bitcrusher, antes dos medidores e da saída — o limiter é o **último** bloco antes da saída, para o teto de true peak valer de verdade. O bitcrusher fica antes da cadeia master porque ele é efeito criativo (cor), não masterização — se ficasse depois do limiter, quebraria o teto.
- **Não reutilizar os inserts compartilhados** para os strips: DIST/COMP/PCF são uma instância só, roteada para um canal ou o master por vez. Os strips precisam de **instâncias novas** por voz e por máquina.

### 8.3 Blocos DSP existentes (o que dá para reaproveitar)

| Bloco | Arquivo:linha | Parâmetros / faixas | Reaproveitamento para masterização |
|---|---|---|---|
| DIST (distorção) | `orb-engine/src/dist.rs:20-28` | enabled, amount 0–127 (def. 70), shape 0–127 (def. 0; shape 0 = hard clip, grade 5×5 de waveshaper). 1 instância compartilhada | Base do saturador/clipper: o waveshaper com shape 0 já é hard clip; precisa de instâncias por voz/máquina/master e de modo soft clip |
| COMP (compressor) | `orb-engine/src/comp.rs:21-40,86` | enabled, amount 0–127 (def. 70), threshold 0–127 (def. 64). **Attack fixo 0,01, release fixo 0,9984, hold fixo 300 grupos** — sem knobs de attack/release/ratio; ratio implícito na fórmula amount/threshold | Base do glue e do compressor de canal — **mas precisa de knobs de attack/release/ratio** (hoje fixos) para os valores do §3 e do §6 |
| PCF (filtro por padrão) | `orb-engine/src/pcf.rs:30-43` | enabled, freq 0–127 (70), resonance 0–127 (64), amount 0–127 (40), wave/pattern 0–127 (24), decay 0–127 (90), mode LP/BP (1). Envelope follower | **Não é EQ** — não serve para o strip nem para o master; é efeito criativo |
| Delay (send) | `orb-engine/src/delay.rs:19-29,44-60` | enabled, steps 1–32 (3), mode 0=triplets (1), feedback 0–127 (80), pan 0–127 (64) | Efeito, não masterização |
| Reverb (convolução) | `studio/mod.rs:50-176`; `studio/convolution.rs` | sends por canal 0–1, return_gain 0–1 (def. 0,25), predelay 0–200 ms (18), low_cut 20–2000 Hz (140), high_cut 2000–20000 Hz (10000), width 0–2 (1,0). IR até 6 s | O HP/LP do retorno já existe — o resto da cadeia master não usa reverb |
| Bitcrusher F38-BCSH | `orb-engine/src/bitcrush.rs:17-107` | enabled, mode Bitcrush / HighCrush (250 Hz) / SineCrush, rate 0–1 → 1000–44100 Hz (def. 0,35), bits 1–16 (8), mix 0–1 (0,5), level_db −24…+6 dB (0). Pós-master-gain, pré-medidores | Cor criativa — fica antes da cadeia master (§8.2), não é bloco de masterização |
| Sidechain ducker | `orb-engine/src/sidechain.rs:15-55` | enabled (def. off), source 808/909/ambos, instrument 1–11 (coluna TR, def. 1=BD), depth 0–100% por TB (def. 55), release 20–1000 ms (180). Attack fixo 1 ms, hold fixo 10 ms. Ducha as 303 e o sampler | Já existe — falta attack ajustável e depth por máquina (§4) |
| Sampler bus (707) | `orb-engine/src/studio/bus.rs:15-76` | gain, pan, dist/pcf/comp (espelhos on/off), delay send, reverb_send; own PCF e own Delay | O bus do sampler é o ponto onde o strip por lane se liga |
| Dedicated rack / instrumento | `orb-engine/src/studio/dedicated.rs:34-63` | PCF→Delay→Dist→Comp, knobs 0–1: dist amount/shape, comp ratio/threshold (mapeados para bytes 0–127) | O rack dedicado é o vizinho do strip da máquina — o strip entra antes dele (§8.2) |
| Medidores | `orb-engine/src/studio/meter.rs:1-58`; `orb-ui/src/master_window.rs:157-196` | **Só pico de amostra**: release 24 dB/s, peak-hold 1 s, latch de overload 3 s, flag CLIP ≥1,0. Master L/R + 1 por canal, 10 segmentos −60…0 dB | Infra de medidores existe — estender para LUFS/correlação (§8.4) |
| Drum trim | `orb-engine/src/studio/mod.rs:260-276` | `drum_gain_db` ±12 dB por drum machine (808/909) | Ganho por máquina — não é strip, mas ajuda a nivelar antes do master |

### 8.4 O que FALTA (blocos DSP novos — verificado por grep em `orb-engine`, `orb-plugin`, `orb-ui`: zero ocorrências)

Como construir cada um desses blocos — fórmulas, parâmetros, armadilhas, testes — está em `dsp-implementacao.md` (EQ §1, compressor §2, multibanda §3, saturador §4, clipper §5, limiter §6) e `dsp-medidores-testes.md` (medidores §1, dither §2, oversampling §3, latência §4, corpus golden §5, presets/automação §6). A lista abaixo é o inventário; os dois arquivos DEV são o spec de implementação.

- **EQ**: nenhum — nem por canal, nem no master, nem biquad em lugar algum. Precisa de biquad (peaking, HPF, LPF, shelf) para os strips (§3, §5) e para o EQ corretivo/tonal do master (§2.4).
- **Compressor por canal/voz**: não — 1 instância compartilhada, roteada para 1 canal OU master por vez (`comp_id`). Precisa de instâncias por voz e por máquina, com knobs de attack/release/ratio/threshold (o COMP atual tem attack/release fixos).
- **Saturação por canal/voz**: não — só o DIST compartilhado (liga/desliga por canal, mas 1 instância, 1 amount/shape). Precisa de saturador por voz/máquina/master (o DIST pode ser a base, com instâncias novas e modo soft clip).
- **Compressor multibanda**: não. Precisa de 3–4 bandas com crossovers (§2.4: ~120 Hz / ~2 kHz, ou ~120 Hz / 1 kHz / 6 kHz) e ratio/attack/release por banda.
- **Clipper dedicado / limiter brickwall / true peak**: não — o único teto é o clamp ±32767 na conversão para int16 (`frame/mod.rs:1829`); o DIST shape 0 é hard clip de waveshaper, não clipper de master. Precisa de clipper (hard/soft) + limiter brickwall com detecção de true peak (oversampled) e teto em dBTP.
- **Medidor LUFS / RMS / correlação estéreo / goniômetro / fase**: não — só pico. Precisa de LUFS (momentary/short-term/integrado, K-weighting), true peak e correlação por banda para o usuário ver o alvo do §6.
- **Mono de graves / largura estéreo no master**: não — `width` existe só no retorno da reverb (`studio/mod.rs`). Precisa de mono abaixo de 120 Hz + width no master (§2.6).
- **Dither / oversampling**: não encontrado. Dither só ao reduzir bit depth; oversampling para o limiter/clipper não gerar alias.
- **Reverb como insert de master / EQ de reverb**: não — reverb é send/return com HP/LP só no retorno.

**Resumo para a cadeia de masterização:** hoje o master é só `master gain + comp compartilhado opcional + bitcrusher + medidor de pico`. Falta tudo o resto — e nenhum desses parâmetros existe nem como struct no motor.

### 8.5 Master section hoje (o que o usuário controla)

- **Master level** 0–127 (def. 100), `MixerParams.master` (`frame/mod.rs:658-676`); sem controller TRAK — só mensagem live 145.
- **Posicionamento do COMP** (`comp_id`: 0 off, 1 master, 2–5 canal 1–4) e do **PCF** (`pcf_id`: 0 off, 1–4 canal) — `frame/mod.rs:658-676`.
- **Master Rack** (`orb-ui/src/master_window.rs:93-206`, Options > Master): só o bitcrusher (on/off, modo, RATE 0–1, BITS 1–16, MIX 0–1, LEVEL −24…+6 dB) + medidores de pico master L/R e por canal com CLIP. A janela é provisória ("home until its skinned panel (P0-2) exists").
- Não há nenhum outro knob de master: o COMP do master usa os mesmos amount/threshold do COMP compartilhado; não há ganho de makeup, threshold/ratio dedicados ao master, nem controle de reverb no Master Rack.

### 8.6 Formato dos presets (proposta — Decide D-MST-4)

- **Preset = JSON** (mesmo estilo de `studio::Settings`, serde JSON, `studio/mod.rs:50-128`): três seções — `voices` (por voz da 808/909, por lane do sampler), `channels` (por máquina: 303-1, 303-2, 808, 909, sampler) e `master` (por estilo, com o nome do estilo). Cada bloco (EQ, comp, sat, multibanda, clipper, limiter, imager) com `bypass` próprio e parâmetros em **unidades reais** (Hz, dB, ms, ratio) — a conversão para bytes 0–127 vive no código do motor, não no preset. O sistema completo de presets/automação (três camadas de representação, smoothing, automação sample-accurate VST3, MIDI CC) está em `dsp-medidores-testes.md` §6.
- **Parâmetros seguem a convenção do motor:** bytes 0–127 onde o motor já usa bytes; os blocos novos expõem os mesmos 0–127 para o host VST3 (a tabela `SPECS` em `orb-plugin/src/params.rs` tem hoje **123 parâmetros** — os novos entram nela; ver D-MST-8).
- **Persistência:** o preset master vive junto com a música ou como preset global? Ver D-MST-4 — as opções são: chunk novo no `.rbs` (como `RACK`/`RFXD`/`BCSH`/`RKIT`), campo em `studio::Settings`, ou arquivo JSON lado a lado com o `.rbs`. **Não decidir aqui** — é Decide.
- **Automação TRAK:** hoje são automatizáveis comp_id (ctrl 1), pcf_id (ctrl 2) e, por canal, level/pan/send/dist/reverb_send; **não** são automatizáveis master level e mutes. Os parâmetros novos da cadeia master entram na TRAK como device (como DIST/COMP/PCF/Delay já entram) — ver D-MST-8 sobre quais.
- **Caveat:** existe um worktree separado `Reborn-338-mix-automacao` ("automate MIX faders and DIST/COMP knobs") — a automação de MIX/DIST/COMP por TRAK pode já existir lá, mas não está no checkout investigado. Re-verificar antes de implementar.

## 9. Decides (o que o dono precisa escolher antes da implementação)

- **D-MST-1: quais estilos entram primeiro na implementação.** Recomendação: hard techno + techno + DnB primeiro — são o catálogo do o produtor (200 mods Black Tie + 250 mods DnB + techno) e os estilos onde o master mais muda o som. House, acid, trance, minimal/deep e electro depois. o dono não respondeu ainda.
- **D-MST-2: limiter brickwall ou clipper como o trabalho pesado de loudness.** Recomendação: os dois — clipper 1–3 dB + limiter 2–3 dB (regra de ouro do §2.5). No hard techno/schranz, o clipper pode pesar mais (2–4 dB); no minimal/deep, o limiter trabalha mais leve. o dono não respondeu ainda.
- **D-MST-3: strips por voz já na v1, ou começar por máquina e evoluir para voz depois.** Veredito da pesquisa (`vozes/808-909.md`): **viável com ressalvas — não recomendado como v1 completa** (66 instâncias DSP novas, ~130–200 parâmetros novos no VST3, EQ a criar do zero; o ganho audível concentra-se em BD, SD, CP e OH/CH). Recomendação: fase 1 por máquina (v1 — aproveitar o dedicated rack, acrescentar EQ), fase 2 por voz só onde dói (8 strips: BD, SD, CP, OH/CH das duas máquinas), fase 3 o resto — e só se a fase 2 provar que compensa. o dono não respondeu ainda.
- **D-MST-4: onde o preset vive.** Opções: chunk novo no `.rbs` (como `RACK`/`RFXD`/`BCSH`/`RKIT`); campo em `studio::Settings` (serde JSON); arquivo JSON lado a lado com o `.rbs`. Cada opção tem implicação de compatibilidade (o `.rbs` precisa continuar abrindo no ReBirth original com defaults). o dono não respondeu ainda.
- **D-MST-5: medidor LUFS no Master Rack.** Recomendação: sim — sem LUFS/true peak/correlação na tela, o usuário não vê se atingiu o alvo do estilo. o dono não respondeu ainda.
- **D-MST-6: dois masters (club + streaming) ou um master com dois tetos.** Recomendação: o preset guarda os dois alvos (LUFS club + LUFS streaming) e o limiter tem dois tetos (−0,3 dBTP club, −1,0 dBTP streaming); o usuário escolhe qual renderizar. **Voz dissidente registrada:** El Stray Mastering (2026) defende um único master a ~−9/−10 LUFS com TP −1 dBTP como compromisso para lançamentos sem distribuição de DJ — aceitável quando não há master de club separado, mas nunca derivar o streaming do master de club (ver `loudness-metering.md` §6). o dono não respondeu ainda.
- **D-MST-7: bypass por bloco.** Recomendação: sim — cada bloco (EQ, glue, multibanda, sat, clipper, imager, limiter) com bypass próprio, como o rack dedicado. o dono não respondeu ainda.
- **D-MST-8: quais parâmetros novos vão para a TRAK e para o host VST3.** Recomendação: os parâmetros da cadeia master entram na TRAK como device e na tabela `SPECS` do VST3 (hoje 123 parâmetros); os strips por voz entram na TRAK, mas nem todos precisam ir para o host na v1. o dono não respondeu ainda.

## 10. Skills relacionadas

- `reborn-samples` para os tipos de sample, as regras de harmonia dentro do mod, o mapa de 46 slots e o teto de −6 dBFS. É a base; esta skill não repete o que está lá.
- `reborn-musica-eletronica` para síntese, sound design (kicks, basses, leads, pads, efeitos), basslines, ducking e mixagem para pista (§7 — separação de frequências, grave mono, headroom, teste de pista).
- `reborn-teoria-musical` para escalas e modos, acordes e progressões, harmonia e tonalidade do kit.
- `reborn-criacao-mods-songs` para o guia prático de criar um mod harmonioso e a demo RBS dele (o preset de masterização se aplica na demo).
- `ia-estilos` para BPM, papel do baixo, do bumbo e da 303 em cada estilo (o mapa rápido; os presets master desta skill são o aprofundamento).
- `ia-techno`, `ia-hard-techno`, `ia-drum-and-bass` para o aprofundamento por estilo (subestilos, sound design, harmonia, checklist por slot).
- `reborn-bitcrusher-meters` para o bitcrusher F38-BCSH e os medidores com CLIP (o que o Master Rack tem hoje).
- `reborn-vst3-suite` para a suíte de 5 plugins VST3 (os parâmetros novos entram na tabela SPECS de 123 parâmetros).
- `reborn-midi` para MIDI e automação TRAK (os parâmetros novos entram na TRAK como device).
- `mixxx-effects` para efeitos, EQ e loudness no Live PA (referência de comportamento — medidores/trim P1).

## Fontes (pesquisa web, dez/2026)

- masterbar.app/lufs-by-genre/ — medições LUFS/LRA/PSR/correlação por gênero (out/2026)
- mixgraph.io/tools/lufs-meter — medianas de 900 faixas lançadas (ago/2026)
- v-rma.com/blog/what-lufs-should-techno-be-mastered-to/ — LUFS techno club vs streaming
- weaponsounds.com/blogs/production-tips/mastering-techno-club-vs-streaming-lufs — idem + Zonneveld
- burnishaudio.com/guides/mastering-techno-ai-tracks — perfil Techno (multibanda, saturação, mono 130 Hz)
- armonai.app/en/genres/techno-hard-techno e /house-acid-house e /edm — strips e master por estilo
- bykhani.com/learn/mastering — cadeia, clipper vs limiter, LRA EDM
- borncreativeaudio.com/tools/mastering-chain-builder — cadeia 9 estágios + LUFS por gênero
- mastering.to/blog/how-to-master-loud — clipper antes do limiter, ganhos por estágio
- crystalkarat.com/blog/soft-clipping-vs-limiting; kiiveaudio.com — saturação vs clipper vs limiter
- remasterify.com (DnB streaming), unveilmusic.app (DnB), signr.live/blog/loudness-targets-per-genre, myloops.net (trance), quantaramusic.com/mastering/trance, deepclassrecords.com (house), zerrromusic.com (minimal/deep tech), aradar.app (LUFS/LRA/crest por gênero), uptrack.pro (stereo imaging + LUFS)
- sounds.f8ware.com/mp_ref_cheatsheet.html, sellbeatsnow.com, mixrunners.io, audiospectra.net, beatmakingtools.com — strips de compressor/EQ
- sonaa.ca (acid trance/techno), soundarchitect.io (lead), roastyourmix.com (synths/pads), abletonic.eu (cadeias EDM)
- insidestudiosp.com.br/manuais/MAGOS-Manual-EN.pdf — crossovers 120/1,2k/6,5k, alvos por estilo (DnB −7, techno −8, house −8)
- github.com/njoerd114/njoerd-music-pipeline — MASTERING_STANDARDS.md hard techno (−6 a −4 LUFS, LRA 4–8 LU)
- uptrack.pro/blog/stereo-imaging-tips-for-club-ready-electronic-music, mixmasterai.co/tools/stereo-widener, tools4music.com/tools/stereo-widener — estéreo/mono/correlação

### Fontes da expansão (dez/2026) — tutoriais, loudness, DSP

- Tutoriais e prática: bykhani.com/learn/mastering, borncreativeaudio.com, goldwireaudio, mastering.to, remasterify.com, unveilmusic.app, signr.live, myloops.net, quantaramusic.com, deepclassrecords.com, zerrromusic.com, aradar.app, uptrack.pro, phaseforge.com, clearedtodrop.com, mixgraph.io, hardwavestudios.com, artefactfx.com, vixsound.com, elstraymastering.com (2026, voz dissidente do master único)
- Loudness e metering: ITU-R BS.1770-5; EBU R128 / Tech 3341 / Tech 3342; Ian Shepherd / AES 2017 (definição PSR); JSM Loudness (definição Smax−I); libebur128; `broadcast-loudness` (crate Rust); FFmpeg `loudnorm`/`alimiter`; phonometry.dev; Essentia; Sonalix
- DSP e dev: Giannoulis, Massberg & Reiss, *Digital Dynamic Range Compressor Design*, JAES 2012; R. Bristow-Johnson, *Audio EQ Cookbook*; W. Pirkle, *Designing Audio Effect Plug-Ins in C++*, 3ª ed.; Zölzer (ed.), *DAFX: Digital Audio Effects*, Wiley; Vanderkooy & Lipshitz, *Dither in Digital Audio*, JAES 1987; MediaCoding (multibanda + limiter); Infinite Devices (true-peak limiter); Beautiful Bleep / Parker-Bilbao (ADAA); Julius O. Smith, *Introduction to Digital Filters*; B. J. Lynskey (EQ + compressor); Truce Audio (best practices); Steinberg VST3 SDK; SkillMD (Determinism Testing); VJP8 issue #134

### Fontes das variantes §6.5 (15/12/2026) — conceitos públicos, nada proprietário copiado

- FabFilter Pro-L 2 (estilos Transparent/Punchy/Dynamic/Allround/Aggressive/Modern/Bus/Safe): https://www.fabfilter.com/help/pro-l/using/advancedsettings
- FabFilter Pro-Q/Pro-MB (EQ dinâmico, mid/side, bandas livres, linear/dynamic phase): https://www.pluginboutique.com/products/16651
- iZotope Ozone (Maximizer IRC incl. multibanda, soft clip, Vintage, Master Assistant por alvo/intensidade): https://borncreativeaudio.com/blog/ozone-maximizer · https://www.laurentiusmusic.com/blogs/how-to-use-ozone-12
- Waves (cadeia F6→SSL G-Master glue→PuigTec Pultec trick→C4 low-end→S1→tape→L2/L3 maximizer multibanda): https://borncreativeaudio.com/blog/waves-mastering-chain · https://producerhive.com/buyer-guides/vst/best-waves-plugins-for-mastering/
- Brainworx bx_masterdesk (Volume/Foundation/Tone, THD, Mono Maker, DR VU 6–8 dB): https://www.musicradar.com/reviews/brainworx-bx_masterdesk · https://www.vst3s.com/plugins/brainworx-bx-masterdesk-classic/
- IK T-RackS (Master Match por referência, Dyna-Mu vari-mu, ONE all-in-one, Stealth Limiter, presets por estilo): https://reverb.com/item/51382194-new-ik-multimedia-t-racks-5-max-mixing-and-mastering-workstation-software-aax-vst-mac-pc-download-activation-card
- LANDR (Warm/Balanced/Open × Low/Med/High) e eMastered (Warm/Bright/Open/Punchy + referência + macros): https://www.planetarygroup.com/landr-ai-mastering-engine-overview-test/ · https://thedebutroom.com/release/landr-mastering-review/ · https://mixinggpt.com/blog/best-ai-mastering-services-2026

## Interconexão perfeita + presets de strip (18/12/2026)

Três eixos independentes e simultâneos em qualquer ordem: **estilo**
(`MBUS`, gênero calibrado), **rack frontal** (`MRCK`) e **caráter**
(deenbee/suítes famosas, índice `character: u8` no `MRCK`, serde default
0 = músicas antigas iguais). Caráter sobre estilo = overlay só de
glue+saturação, `lim_input=max`, tetos `min` por destino (teto do estilo
nunca sobe, um limiter só); trocar estilo/preset online reaplica o caráter
guardado; bypass do rack preserva o estilo. Engine:
`master_rack::apply_factory_preset`/`reapply_character`; janela Master e
menu usam a mesma semântica. Variantes Transparente/Quente/Alto derivam
de cada estilo embutido (`mastering::preset_variant`) sem subir teto.
Presets nomeados de strip (`mastering::strip_presets(StripRole)`): 12 da
303 + 4 por papel (Kick/Snare/Clap/Hats/Toms/Percussion/Cymbals/
Sampler707), seletor na janela Master por máquina/voz; salvam em
MSTR/VSTR. Limites declarados: biblioteca online (71) vive no repo
`reborn-338-samples` — expandir lá é frente própria; strips editáveis
seguem BD/SD/CP/hats por máquina (toms/perc/pratos/lanes 707 têm presets
de papel, mas strip próprio exige formato versionado + params VST novos).
