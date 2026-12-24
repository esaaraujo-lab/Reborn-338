# Tutorial — como masterizar uma track do zero

Passo a passo completo, do mix exportado ao arquivo entregue. Base: `reborn-masterizacao` §2 (fundamentos) e §6 (presets por estilo). Fontes: Born Creative Audio ("How to Master a Song", 2026), OBRA (Free Mastering Course, 8 lições), SoundBridge, MuseHub, Titan Audio, Lalaland, AudioSpectra.

## A sequência (7 passos)

| Passo | O que fazer | Tempo / regra |
|---|---|---|
| **0. Preparar a mix (o passo mais importante)** | Exportar o mix em WAV 24-bit (ou 32-bit float), na sample rate nativa da sessão, **sem limiter no master bus** (só cola suave já assumida, se houver). Pico do pré-master entre **−6 e −3 dBFS**. Ouvir o bounce inteiro, do início ao fim, antes de qualquer plugin: cliques, caudas de reverb cortadas, uma nota de baixo que salta — corrigir **na mix**, não no master | Born Creative: "90% dos masters ruins são mixes ruins com um limiter por cima". Não pular por ser chato — é o passo de maior alavancagem |
| **1. Ouvir e medir antes de tocar em nada** | Nova sessão, de preferência em outro dia que não o da mix. Importar a mix + 2–3 referências comerciais do gênero, com volumes alinhados. Ouvir a track inteira sem tocar em plugin. Medir: espectro médio (analisador), LUFS integrado, true peak, onde está o grave, onde há aspereza. Anotar em palavras simples o que não se ouve ("perco a caixa no refrão") | OBRA lição 1: "mastering começa ouvindo, não com plugins". Tempo: 10–15 min de escuta + medição |
| **2. Montar a cadeia** | Ordem padrão (`ordem-da-cadeia-e-erros.md`): EQ corretivo → compressor de cola → EQ tonal → controle de graves (multibanda) → largura/mono → saturação → clipper → limiter. Meter no fim da cadeia desde o início, para ver o que se faz o tempo todo | Montagem: ~5 min |
| **3. EQ corretivo + tonal** | Primeiro cortar o problema (lama 200–400 Hz, aspereza 2–5 kHz) com cortes estreitos de 1–3 dB; depois moldar o tom com movimentos largos (shelves, Q baixo), **todos abaixo de 1,5 dB** (Born Creative) ou no máximo 1–3 dB (SoundBridge). Cortar antes de aumentar | O EQ é onde se gasta mais tempo de decisão; movimentos pequenos, sempre com bypass para conferir |
| **4. Compressão de cola** | Ratio 1,5:1 a 2:1, ataque 30–50 ms (deixa o transiente passar), release 150–300 ms ou program-dependent. Meta: **1–2 dB de redução** nos picos (SoundBridge aceita até 3 dB). Se estiver puxando 6 dB, a mix precisava de trabalho, não o master | Ajuste fino: poucos minutos; se demorar, o problema é da mix |
| **5. Saturação / largura / clipper (opcionais)** | Só os que a track pedir. Saturação: drive 1–3 dB, só o suficiente para ouvir diferença no bypass. Clipper: raspar 1–3 dB dos picos para o limiter trabalhar menos | Pular o que não for necessário — default é menos plugins, não mais |
| **6. Limiter + loudness** | Ceiling de true peak **−1,0 dBTP** (streaming) ou −2 dBTP em masters muito altos. Redução do limiter: **2–3 dB no máximo** (Born Creative); 3–4 dB no drop em EDM/club (Lalaland). Subir o ganho gradualmente, não de uma vez. Alvo de LUFS por gênero (`reborn-masterizacao` §6) | O limiter é o último ajuste de loudness; se precisar de mais de 4 dB de redução, voltar aos estágios anteriores |
| **7. Verificação e entrega** | Conferir LUFS integrado vs. alvo do gênero, true peak vs. teto, teste de tradução (`ordem-da-cadeia-e-erros.md` §7), ouvir no dia seguinte com ouvidos frescos. Exportar WAV 24-bit na sample rate da sessão; **guardar também uma versão sem limiter** (para sync, vídeo e remaster futuro) e o mix sem masterizar (Born Creative, OBRA lição 8) | Verificação: 2 min de medição + teste de tradução |

## Quando parar — master pronto vs. over-processado

**Sinais de que está pronto:**
- O master soa bem em **todos** os sistemas do teste de tradução (monitores, fone, earbuds baratos, alto-falante de celular, carro). "Um sistema discordando = ajustar e rebater; todos concordando = pronto" (Born Creative).
- Bypass de cada plugin, um por um: cada estágio melhora audivelmente o som; se algum não melhora, sai da cadeia.
- Crest factor (pico − RMS) ainda acima de ~7 dB após o limiter; se estiver bem abaixo da referência do mesmo gênero, houve over-processing em algum ponto (AudioSpectra).
- A dinâmica entre seções sobrevive: o drop ainda "cai" mais forte que o break — contraste entre a seção mais quieta e a mais alta preservado (Born Creative / Mastering The Mix).
- Você consegue ouvir a track inteira sem fadiga e sem vontade de mexer em mais nada.

**Sinais de over-processado:**
- Limiter puxando mais de 3–4 dB de redução constante; som "achatado", tudo no mesmo volume, transientes mortos (kick sem ataque, caixa sem estalo).
- Fadiga auditiva rápida ao ouvir o master; agudos que doem em volume moderado.
- O master soa pior que a mix em algum sistema (especialmente celular/caixa pequena) — sintoma clássico de excesso de limiter ou de largura.
- Cada novo ajuste piora outra coisa: é o ponto de parar e voltar 2 passos, não de adicionar mais um plugin.

**Regra de ouro de tempo:** uma sessão de master dura de ~30 min a 2 h por track; se passar disso, a causa quase sempre é problema de mix. OBRA sugere fazer **3 versões** (uma que respira, uma intermediária, uma densa) e escolher a que serve à música, não a mais alta.

## Alvos de loudness por gênero (integrated LUFS — consenso Born Creative, Lalaland, Vortex, Weapon Sounds)

| Gênero / destino | LUFS integrado | True peak |
|---|---|---|
| Techno (club) | −8 a −6 | −1 dBTP (streaming) / −0,1 dBTP (club — ⚠️ divergência: Weapon Sounds aceita −0,1 para club; Born Creative/AudioSpectra mantêm −1,0 sempre por causa do transcode) |
| House / tech house | −7 a −5 | −1 dBTP |
| EDM / festival / bass music | −6 a −4 (Lalaland: −9 a −7 club/big room, −11 a −9 melodic — ⚠️ faixa mais conservadora) | −1 dBTP |
| Hip-hop / trap | −9 a −6 | −1 dBTP |
| Pop | −10 a −8 | −1 dBTP |
| Streaming (Spotify −14 / Apple −16 / YouTube −13) | plataformas normalizam de qualquer forma; masterizar para o gênero, não para o número da plataforma | −1 dBTP |
| **Prática 2026: dois masters** — um club (−8 a −6 LUFS) e um streaming (−10 a −12 LUFS, mais dinâmico) | | |

Ver `loudness-metering.md` para os valores de LUFS momentary/short-term por seção (drop vs. breakdown) e a tabela de plataformas.
