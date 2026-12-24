# Implementação DSP — medidores, dither, oversampling, latência, testes e presets (parte 2)

Continuação de `dsp-implementacao.md` (blocos EQ, compressor, multibanda, saturador, clipper, limiter). Esta parte cobre o que observa e o que valida: medidores LUFS/true peak/correlação, dither, oversampling, latência, o corpus golden bit-exato e o sistema de presets/automação. Fontes: ITU-R BS.1770-5, EBU R128 / Tech 3341/3342, Vanderkooy & Lipshitz (JAES 1987), MediaCoding, Infinite Devices, Tonalux, Beautiful Bleep / Parker-Bilbao (ADAA), Truce Audio (best practices), Steinberg VST3 SDK, SkillMD (Determinism Testing), VJP8 issue #134, phonometry.dev, Essentia, `broadcast-loudness` crate, Sonalix.

## 1. Medidores — LUFS / true peak / correlação

Estes blocos **não tocam o áudio** (só observam), mas compartilham o contrato bit-exato: os valores exibidos e os valores usados pelo limiter/golden devem vir do mesmo código.

### LUFS (ITU-R BS.1770-5, EBU R128 / Tech 3341/3342)

Cadeia: `canal → K-weighting (2 biquads) → quadrado → média em blocos → soma ponderada por canal → gating → LUFS`.

1. **K-weighting:** pré-filtro = high-shelf ≈ +4 dB em 1681,97 Hz (Q 0,70718) + filtro RLB = HPF ≈ 38,14 Hz (Q 0,50033). A 48 kHz os coeficientes são tabelados na norma (pré-filtro: b = [1,53512486, −2,69169619, 1,19839281], a = [1, −1,69065929, 0,73248077]); **a 44,1 kHz re-derivar** via RBJ high-shelf/HPF com as mesmas frequências/Q de protótipo (o erro fica < 0,02 dB acima de 32 kHz). Âncora de calibração: seno 997 Hz a 0 dBFS num canal frontal lê **−3,01 LKFS**; estéreo dual-mono do mesmo sinal lê 0,00.
2. **Blocos:** 400 ms com 75% de overlap (hop 100 ms). Loudness do bloco: `L_k = −0,691 + 10·log10(média dos quadrados ponderados)`.
3. **Gating (integrated):** gate absoluto descarta blocos < −70 LUFS; média dos restantes define o gate relativo = média − 10 LU; descartam-se os blocos abaixo dele; integrated = média energética dos sobreviventes.
4. **Momentary (M):** 400 ms sem gating; **Short-term (ST):** 3 s sem gating; **LRA** (Tech 3342): distribuição dos blocos ST com gate absoluto −70 e relativo −20 LU, LRA = P95 − P10.
5. **Pesos de canal:** L/R/C = 1,0; surrounds = 1,41 (+1,5 dB); LFE = 0 (excluído). Estéreo: L e R peso 1,0 cada — somar, não mediar.

### True peak (BS.1770 Anexo 2)

`atenuação 12,04 dB (só p/ ponto fixo; em f64 as etapas se cancelam) → oversampling 4× (inserir 3 zeros) → FIR passa-baixa polifásica de 48 taps (4 fases × 12 taps, janela Kaiser β ≈ 5,65) → |·| → máximo → 20·log10(max) = dBTP`. A 44,1/48 kHz usa-se 4×; a 96 kHz, 2× basta. Limite do método: 4× ainda subestima picos perto de Nyquist em até **0,69 dB** (fórmula do erro: `20·log10(cos(π·f_norm/4))`); na prática, em música, o resíduo é de centésimos de dB — por isso as entregas deixam margem (−1 dBTP). **Medidor sem modo dBTP explícito é medidor de sample-peak**, não de true peak.

### Correlação / fase

`ρ = E[L·R] / √(E[L²]·E[R²])`, com os três momentos suavizados por EMA (one-pole, τ ≈ 100–300 ms), clamp em [−1, +1]. Escala: +1 = mono idêntico; 0 = não-correlacionado; −1 = antifase (cancela em mono). Alvo prático em master: média 0,2–0,8; abaixo de −0,5 sustentado = problema. Não usar `atan()` (ignora magnitude: L=seno, R=0,001·seno daria +100% — errado). Goniômetro: plotar (L+R, L−R) ou (L, R) como nuvem de pontos; vertical = mono, horizontal = antifase.

### Parâmetros e faixas (medidores)

| Medidor | Unidade / faixa |
|---|---|
| Momentary / Short-term / Integrated | LUFS, −70 a 0 (integrated típico de master: −14 a −8) |
| True peak | dBTP, teto −1 (EBU R128 / streaming) |
| Sample peak | dBFS |
| LRA | LU, 0–20 |
| Correlação | −1 a +1 |
| Crest factor | dB (pico − RMS) |

### Armadilhas

- **Medir antes do dither/limiter** vs. depois: o LUFS de entrega é medido **no ponto de entrega** (pós-limiter, pré-dither). Medidor no lugar errado = número errado.
- **Blocos curtos:** áudio < 400 ms não forma um bloco — usar fallback de buffer inteiro e sinalizar.
- **K-weighting a 44,1 kHz com coeficientes de 48 kHz:** erro sistemático; re-derivar sempre por sample rate.
- **Correlação instantânea por amostra** é ruído — sempre EMA; e nunca dividir por zero (silêncio → ρ indefinido; segurar o último valor ou reportar 0 com flag de silêncio).
- **Ballistics do medidor de pico:** peak-hold com decaimento lento; GR/limiter reportam mínimo (ver `dsp-implementacao.md` §6).

### Latência / Oversampling

Medidores: **0 amostras de latência no áudio** (não estão no caminho). O true-peak tem latência interna de análise (12 taps/fase) que só afeta o *display*, não o som — exceto quando alimenta o limiter (`dsp-implementacao.md` §6). Oversampling 4× só para o true peak; LUFS não usa oversampling.

### Testes

- **Tons de referência BS.1770/EBU:** seno 997 Hz 0 dBFS → −3,01 LUFS; sequências de teste EBU Tech 3341 (tons, ruído rosa, sequências com gating) dentro das tolerâncias oficiais (±0,1 LU em tons estacionários).
- **Gating:** 10 s de tom a −20 LUFS + 10 s de silêncio → integrated ≈ −20 (o silêncio não pode puxar o número para baixo); tom a −20 + tom a −40 → o relativo (−30) exclui o segundo.
- **True peak:** sequência `[+1,+1,−1,−1]` (Fs/4) → +3,01 dBTP; seno a 0 dBFS em fase arbitrária → ≤ +0,7 dB de subleitura a 4×.
- **Correlação:** L=R → +1; L=−R → −1; ruídos independentes → ≈0; L=seno, R=0,001·seno → ≈0 (não +1 — este teste pega o `atan()`).
- **Null de medição:** os medidores nunca alteram o áudio — teste de bypass bit-exato com medidores ligados.

## 2. Dither

### Arquitetura

Último bloco da cadeia, **só quando há redução de bit depth** (f64/f32 interno → 16 ou 24 bit int na entrega). `y[n] = quantizar(x[n] + d[n])`, onde `d[n]` é ruído de dither somado **imediatamente antes** da quantização, depois de todo ganho/fade/limiter.

- **RPDF** (uniforme, ±0,5 LSB): remove distorção harmônica, mas o ruído **modula com o sinal** (o hiss respira no fade).
- **TPDF** (padrão): soma de **duas** uniformes independentes → distribuição triangular, 2 LSB pico-a-pico, erro RMS total 0,5 LSB, piso 16-bit −96,3 dBFS. É o menor ruído que remove distorção **e** modulação de ruído (Vanderkooy & Lipshitz, JAES 1987). Implementação: `d = (u1 + u2 − 1) · LSB`, `u1,u2 ~ U(0,1)` — o gerador de `u` **deve ser determinístico e semeado** (ex.: xorshift/PCG com seed fixa por render), senão o golden quebra.
- **Noise shaping:** filtrar o ruído de dither (feedback do erro de quantização por um filtro) empurrando energia para > 10–16 kHz, onde o ouvido é menos sensível. POW-r tipo 1 (plano, clássico), tipo 2 (suave), tipo 3 (agressivo, até ~115 dB de faixa dinâmica percebida em 16-bit). Shaping é um filtro IIR no erro — os coeficientes fazem parte do golden; começar com TPDF plano e só adicionar shaping como variante nomeada.

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa |
|---|---|---|
| Tipo | enum | off / RPDF / TPDF / TPDF+shaping (POW-r 1/2/3-like) |
| Bit depth de destino | bits | 16 / 24 (24-bit raramente precisa de dither audível, mas o correto é aplicar) |
| Amplitude | LSB | 1 LSB (TPDF = 2 LSB pico-a-pico) |

### Armadilhas

- **Dither duas vezes:** dither é cumulativo — aplicar só **uma vez**, no final absoluto. Se a cadeia tem dois pontos de redução, só o último tem dither.
- **Dither sem redução:** exportar em 24-bit/float com dither de 16-bit = só ruído adicionado, sem benefício.
- **Dither antes de um ganho/fade:** qualquer processamento depois do dither re-quantiza sem dither — ordem errada anula o benefício.
- **Gerador de ruído não-determinístico** (`rand` do sistema, seed de relógio): quebra o corpus golden e torna o null test impossível. Seed fixa, documentada, parte do preset/render.
- **Dither não restaura** detalhe destruído por clipping/truncamento anterior — só lineariza a quantização atual.

### Latência / Oversampling

**0 amostras.** Oversampling irrelevante.

### Testes

- **Linearidade:** seno a −90 dBFS em 16-bit com TPDF → espectro sem harmônicos discretos (só piso de ruído plano); sem dither, o mesmo seno vira onda quase quadrada com harmônicos fortes.
- **Fade:** fade-out de 20 s até o silêncio — com TPDF o decaimento é suave até desaparecer no hiss; sem dither, granulação/degraus audíveis e silêncio abrupto.
- **Nível do piso:** medir o piso de ruído em silêncio ditherizado: TPDF 16-bit ≈ −96,3 dBFS RMS.
- **Determinismo:** mesmo seed + mesmo áudio → saída bit-idêntica; seed diferente → saída diferente mas com as mesmas estatísticas.

## 3. Oversampling — consolidado

| Bloco | Precisa? | Fator recomendado | Sem ele | Custo |
|---|---|---|---|---|
| EQ / compressor / multibanda | Não | — | — | — |
| Saturador (tanh) | Sim | **4×** (2× p/ drive leve) | Alias audível em agudos | 4× CPU no bloco + latência do filtro |
| Clipper (hard) | Sim, obrigatório | **4×–8×** | Alias dominante | 4–8× CPU no bloco |
| Limiter (detector TP) | Sim, só no detector | 4× (8× p/ garantia estrita) | Overshoot inter-amostra de até +3 dB | Detector a 4× ≈ barato (polifásico, sem upsample do áudio) |
| Medidor TP | Sim | 4× | Submedição | Barato (polifásico) |
| Dither / LUFS | Não | — | — | — |

**Implementação recomendada:** cascata de estágios half-band 2× (2×→4×→8×) com FIR Kaiser de fase linear, em vez de um único filtro 8× — cada estágio só precisa rejeitar imagens acima da sua banda, então os estágios externos são baratos (poucos taps). Alternativa de baixa latência: oversampler de **fase mínima** (elíptico IIR allpass): ~5 amostras de latência vs. ~73 do FIR linear a 48 kHz, ao custo de distorção de fase (aceitável dentro de um saturador, inaceitável se o seco for somado sem compensação). **Regra de ouro:** o caminho seco tem que passar pelo mesmo atraso total do caminho molhado; seco direto + molhado atrasado = comb filtering (notch de até 24 dB em mix 0,5). Latência do FIR linear = `(N_taps − 1)/2` amostras **no rate oversampleado**, converter para amostras base antes de reportar. Filtro de upsampling e downsampling: mesmo protótipo (Kaiser β ≈ 10, ~100 dB de rejeição, plano até 20 kHz a 44,1 kHz). **ADAA** (antiderivative antialiasing: `y = (F(x)−F(x₁))/(x−x₁)`, `F = ln cosh` p/ tanh, com forma estável `|x| + ln(1+e^(−2|x|)) − ln 2`) é o complemento barato: reduz alias sem oversampling ou permite baixar o fator (ex.: ADAA + 2× ≈ 4× puro em muitos casos) — avaliar como opção de baixo custo no Reborn.

## 4. Latência — tabela consolidada (@44,1 kHz)

| Bloco | Latência (amostras) | Compensação |
|---|---|---|
| EQ (IIR) | 0 | — |
| Compressor | 0 (lookahead 0) | — |
| Multibanda LR | 0 | — |
| Multibanda FIR linear-phase | (N−1)/2 (ex.: 2620 p/ 5240 taps ≈ 59 ms) | Reportar; nunca em monitoração |
| Saturador/clipper 4× FIR | ~30–70 (depende do protótipo) | Reportar; seco alinhado |
| Limiter 1,5 ms + TP | 74 | Reportar |
| Limiter 5 ms + TP | 228 | Reportar |
| Limiter 10 ms + TP | 449 | Reportar |
| Medidores | 0 no áudio | — |

**VST3:** latência via `IAudioProcessor::getLatencySamples()`; qualquer mudança (lookahead, oversampling, FIR on/off) exige `restartComponent(kLatencyChanged)` — e o host pode não aplicar em tempo real. Na prática do Reborn: parâmetros que mudam latência **só mudam com o transporte parado** (ou recriam o processador). A latência reportada deve ser o **total exato** da cadeia (soma de todos os blocos), em amostras, e o `tail` (reverb/delay) via `getTailSamples()`.

## 5. Testes e validação — o corpus golden bit-exato

1. **Contrato de determinismo:** `(parâmetros, seed, posição absoluta em amostras) → bytes idênticos`. Fontes de não-determinismo a fechar antes de qualquer golden: RNG sem seed (dither, qualquer ruído), estado não inicializado (delay lines, `z⁻¹`), ordem de soma dependente de thread (somar vozes/bandas em ordem fixa de índice — soma float não é associativa), FTZ/DAZ inconsistente, fast-math/FMA.
2. **Golden files:** para cada bloco, um corpus pequeno e versionado — entradas sintéticas canônicas (impulso, degrau, senos em 100/997/1000/5000 Hz, ruído branco com seed fixa, sweep log) + saidas esperadas **hasheadas** (SHA-256 do buffer f32 final + do buffer f64 intermediário, quando houver ponto de checagem). Guardar o hash, não o WAV inteiro, no CI; o WAV fica como artefato.
3. **Invariância a fronteira de bloco:** processar o mesmo sinal em blocos de 1, 64, 512 e 4096 amostras deve dar **saída idêntica** — este teste pega estado carregado errado, smoother reiniciado por bloco e lookahead com flush errado. É o teste mais importante do motor por-frame.
4. **Null tests:** bypass de cada bloco, ratio 1:1, drive 0, EQ plano → saída ≡ entrada bit a bit.
5. **Referência externa (não golden):** comparar resposta em frequência / curva de GR / LUFS contra implementações de referência independentes (ex.: `libebur128`, `broadcast-loudness`, FFmpeg `loudnorm`/`alimiter`) com **tolerância** (±0,1 dB / ±0,1 LU) — tolerância aqui, bit-exatidão só contra o próprio golden.
6. **Regra de evolução do corpus:** quando o DSP muda intencionalmente, o golden muda junto — com **decisão registrada** (o que mudou, por quê, diff do hash) e re-aprovação, nunca silenciosamente. Dois builds: **referência** (bit-exato, sem FMA/fast-math, carrega os goldens) e **otimizado** (só depois que a referência estiver correta; o otimizado é medido *contra* a referência, e um passo de performance que não mantém bit-exatidão é descartado, não forçado).
7. **Medição de drift:** build otimizado vs. referência no mesmo corpus — reportar max |Δ| em LSB e em dB; drift aceitável é documentado, não assumido.

## 6. Presets e automação

### Representação de parâmetros — três camadas, nunca misturar

1. **Valor real (plain value):** o que o usuário vê e o que o preset guarda — Hz, dB, ms, ratio `4.0`. **Presets guardam sempre plain values + versão do formato** (ex.: `{"version": 1, "eq": [{"type": "peaking", "freq_hz": 3000, "gain_db": 2.5, "q": 1.2}]}`). Nunca guardar normalizado 0–1 (a curva de mapeamento pode mudar e o preset apodrece) e nunca guardar bytes 0–127 (MIDI CC é transporte, não armazenamento — 7 bits = 128 passos = zipper garantido).
2. **Valor normalizado 0–1:** só na interface com o host (VST3 `ParamValue`). Conversão por **mapeamento com curva**: frequência e ratio em log (`freq = 20·(1000)^(norm)`), ganho/threshold em linear-dB, tempo em log. A curva de mapeamento é parte do contrato do parâmetro — mudá-la quebra automação antiga; versionar.
3. **Valor DSP:** o que o motor usa (coeficiente, linear, α). Conversão plain→DSP feita **uma vez por mudança**, com cache (ex.: `dB→linear` só recalcula quando o valor suavizado muda — evita `powf` por amostra).

### Suavização (parameter smoothing)

- **Todo parâmetro audível é suavizado** — ganho, cutoff, mix, threshold, drive. Sem smoothing, um salto de parâmetro é um degrau no áudio = clique/zipper (um degrau tem energia até Nyquist).
- Implementação: one-pole `y[n] = α·x[n] + (1−α)·y[n−1]`, `α = 1 − exp(−2π·fc/fs)`, fc ≈ 10 Hz → τ ≈ 16 ms, 99% em ~73 ms. **Multiplicativo (domínio log)** para ganho e frequência (interpola linear em dB/oitavas — soa uniforme); **linear** para mix/pan. JUCE `SmoothedValue` tem os dois modos; replicar a semântica.
- **Coeficientes de filtro:** suavizar o *parâmetro* e recalcular coeficientes por amostra é o ideal; interpolar os *coeficientes* linearmente ao longo de 5–20 ms é o compromisso padrão (estável em DF2T se os dois extremos forem estáveis). Nunca interpolar cada coeficiente com one-pole independente.
- **Snap no reset:** ao ativar/carregar preset, o smoother salta para o alvo — senão o primeiro bloco após ativação rampeia do zero.
- **Bypass:** crossfade seco/molhado 5–10 ms, mesma latência nos dois caminhos.

### Automação — por bloco vs. por amostra

- **VST3:** o host entrega automação como `IParamValueQueue` com `sampleOffset` por ponto. **Aplicar no offset exato** — aplicar tudo no topo do bloco borra a automação em até um buffer inteiro. Implementação: dividir o bloco nos offsets dos eventos e processar cada sub-bloco com o valor vigente (sample-accurate automation). Parâmetros sem evento no bloco mantêm o valor suavizado.
- **Por amostra vs. por bloco:** smoothing por amostra (o smoother avança a cada frame) é o correto para o Reborn; "por bloco" (um valor por buffer) gera degraus audíveis em buffers grandes e quebra o golden de fronteira de bloco se o host mudar o tamanho do buffer. Exceção: parâmetros que disparam recálculo caro (redesenhar crossover FIR, trocar lookahead) — esses são **por bloco com rampa** ou **só com transporte parado**.
- **MIDI CC (0–127):** mapear para plain value com a mesma curva do normalizado; 7 bits sempre zipperam sem smoothing — o smoother é obrigatório, não opcional, nesse caminho. Se houver NRPN/14-bit, usar.
- **Preset como automação:** carregar preset = escrever todos os plain values de uma vez + snap dos smoothers + (se mudar latência) reinicializar com transporte parado. Preset nunca escreve direto no DSP sem passar pelo smoother, salvo o snap de carregamento.
