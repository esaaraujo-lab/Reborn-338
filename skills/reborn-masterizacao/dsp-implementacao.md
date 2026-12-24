# Implementação DSP — blocos de masterização no motor (parte 1: EQ, compressor, multibanda, saturador, clipper, limiter)

Como implementar cada bloco DSP da cadeia master no motor do Reborn. Este arquivo é o spec de DEV — o que o motor precisa ter, como funciona por dentro, as armadilhas e os testes. A parte 2 (`dsp-medidores-testes.md`) cobre medidores, dither, oversampling, latência, testes do corpus golden e presets/automação. Fontes: Giannoulis/Massberg/Reiss (JAES 2012), R. Bristow-Johnson (Audio EQ Cookbook), W. Pirkle (Designing Audio Effect Plug-Ins in C++), Zölzer (DAFX), MediaCoding (multiband + limiter), Infinite Devices (true-peak limiter), Beautiful Bleep / Parker-Bilbao (ADAA), Julius O. Smith (Introduction to Digital Filters), B. J. Lynskey (EQ + compressor).

## Contrato do motor (vale para todos os blocos)

Rust, processamento interno em `f64`, pontos de arredondamento exatos para `f32` só na fronteira de I/O, **sem FMA** (nunca `mul_add`, nunca `-C target-cpu` que contraia `a*b+c`), ordem dos operandos preservada, `fs = 44,1 kHz` (Nyquist 22 050 Hz), processamento por frame, estado carregado entre blocos. Consequência direta: transcendentais da `libm` (`sin/cos/exp/log/pow/tanh`) **não são bit-exatos entre plataformas/toolchains** — usar aproximações polinomiais próprias determinísticas (ou tabelas fixas) nos caminhos quentes, ou aceitar que o corpus golden só vale no toolchain pinado. Nada de `-ffast-math` / fast-math no TU do DSP. Denormals: fixar o modo FTZ/DAZ **uma vez, no início do callback**, igual em todos os caminhos — modo diferente entre caminhos = golden diferente.

## 1. EQ paramétrico

### Arquitetura

Cascata de biquads **RBJ** (Robert Bristow-Johnson, *Audio EQ Cookbook*, derivado do protótipo analógico via transformada bilinear com pré-warping). Um biquad, forma direta I normalizada (`a0=1`):

```
y[n] = b0·x[n] + b1·x[n-1] + b2·x[n-2] − a1·y[n-1] − a2·y[n-2]
```

Preferir **Direct Form II Transposed (DF2T)** em produção: 2 estados em vez de 4, melhor comportamento numérico com Q alto; DF-I só para referência/teste. Intermediários comuns a todos os tipos: `w0 = 2π·f0/fs`, `A = 10^(dBgain/40)` (só peaking/shelf), `α = sin(w0)/(2Q)` (ou via `BW` em oitavas: `α = sin(w0)·sinh(ln2/2·BW·w0/sin(w0))`; ou via `S` para shelf: `α = sin(w0)/2·√((A+1/A)(1/S−1)+2)`).

| Tipo | b0 | b1 | b2 | a0 | a1 | a2 |
|---|---|---|---|---|---|---|
| LPF | (1−cos w0)/2 | 1−cos w0 | (1−cos w0)/2 | 1+α | −2cos w0 | 1−α |
| HPF | (1+cos w0)/2 | −(1+cos w0) | (1+cos w0)/2 | 1+α | −2cos w0 | 1−α |
| Peaking | 1+α·A | −2cos w0 | 1−α·A | 1+α/A | −2cos w0 | 1−α/A |
| Notch | 1 | −2cos w0 | 1 | 1+α | −2cos w0 | 1−α |
| Low shelf | A·((A+1)−(A−1)cos w0+2√A·α) | 2A·((A−1)−(A+1)cos w0) | A·((A+1)−(A−1)cos w0−2√A·α) | (A+1)+(A−1)cos w0+2√A·α | −2((A−1)+(A+1)cos w0) | (A+1)+(A−1)cos w0−2√A·α |
| High shelf | A·((A+1)+(A−1)cos w0+2√A·α) | −2A·((A−1)+(A+1)cos w0) | A·((A+1)+(A−1)cos w0−2√A·α) | (A+1)−(A−1)cos w0+2√A·α | 2((A−1)−(A+1)cos w0) | (A+1)+(A−1)cos w0−2√A·α |

Dividir todos os coeficientes por `a0` **em f64, uma vez por mudança de parâmetro**, nunca por amostra. Detalhe RBJ: no peaking, o Q é definido como `A·Q` clássico, de modo que boost de +N dB seguido de cut de −N dB (mesmo f0 e Q) soma exatamente plano — propriedade útil em teste de null.

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Frequência f0 | Hz | 20–20 000 (clamp interno ≤ 0,45·fs ≈ 19 845 Hz a 44,1 kHz) |
| Ganho | dB | ±15 dB (peaking/shelf); ±24 dB em EQ de master |
| Q | — | 0,1–10 (0,71 = Butterworth plano p/ LPF/HPF) |
| BW alternativo | oitavas | 0,1–4 |
| Slope S (shelf) | — | 0,3–2 (S=1 = inclinação máxima monotônica) |
| Tipo por banda | enum | LPF, HPF, peaking, low/high shelf, notch, BPF |
| Nº de bandas | — | 4–8 em master (2 shelves + 2–4 peaking + HPF/LPF) |

### Armadilhas

- **Instabilidade:** Q alto + f0 perto de 0 ou de Nyquist → polos perto do círculo unitário; em DF-I com f32 o erro explode. Mitigação: f64 interno, DF2T, clamp de f0 e de Q em função de f0/fs, e verificar `|a2| < 1` e `|a1| < 1 + a2` após calcular coeficientes.
- **Zipper noise:** trocar coeficientes de repente = clique. Interpolar **os coeficientes** linearmente por amostra ao longo de 5–20 ms (ou suavizar f0/ganho/Q com one-pole e recalcular coeficientes por amostra — mais caro, mais correto). Interpolar coeficientes linearmente entre dois conjuntos estáveis mantém estabilidade em DF2T; interpolar cada coeficiente com one-pole independente pode instabilizar.
- **Warping:** perto de Nyquist a resposta desvia do protótipo analógico — é inerente ao bilinear; não "corrigir" à mão, documentar.
- **Bypass:** trocar bypass não pode zerar o estado do filtro (gera clique no retorno) nem deixar o estado divergir enquanto bypassed. Bypass = crossfade seco/molhado em 5–10 ms com a mesma latência, mantendo o filtro processando em silêncio ou congelando o estado de forma determinística.

### Latência / Oversampling

**0 amostras** (IIR mínimo-fase). Oversampling **não** é necessário para EQ linear — só se houver saturação acoplada à banda.

### Testes

- Resposta em frequência medida (sweep senoidal log 20 Hz–20 kHz ou FFT de impulso) vs. `|H(e^jω)|` teórica: tolerância ±0,05 dB na banda passante em f64.
- Pontos de verificação RBJ: LPF/HPF −3 dB exatamente em f0 com Q=1/√2; peaking = ganho exato em f0; shelf = metade do ganho em f0.
- Null: boost +N seguido de cut −N (mesmo f0/Q) → saída ≡ entrada bit a bit (em f64, antes do arredondamento f32).
- Estabilidade: impulso + ruído branco 10 s com Q=10, f0=30 Hz e f0=19 kHz — saída limitada, sem NaN/Inf.
- Golden: resposta ao impulso (primeiros 4096 samples) hasheada por banda/tipo.

## 2. Compressor

### Arquitetura

Topologia canônica (Giannoulis–Massberg–Reiss, *Digital Dynamic Range Compressor Design*, JAES 2012): **feed-forward** (detector olha a entrada; feedback é o modelo do hardware vintage, mais difícil de estabilizar e de prever). Cadeia: `entrada → detector de envelope → conversor p/ dB → gain computer (curva) → ballistics (attack/release) → ganho linear × sinal original`.

1. **Detector:** pico (`|x|`) ou RMS (`√(média de x²)` numa janela — RMS de 1 amostra é idêntico a pico; janela típica 5–50 ms, implementada como one-pole sobre `x²`). Estéreo: detector *linkado* — `√(média dos quadrados dos canais)` — e **um único ganho** aplicado aos dois canais (nunca comprimir L/R independentemente: desloca a imagem).
2. **Gain computer (domínio log):** nível `L = 20·log10(env)`. Hard knee: `GR = 0` se `L ≤ T`; `GR = (L−T)·(1 − 1/R)` se `L > T`. Soft knee de largura `W` (Giannoulis): região `|L−T| < W/2` com transição quadrática — `GR = (1−1/R)·(L−T+W/2)²/(2W)`. Saída desejada `y = L − GR`; ganho-alvo em dB `g_dB = −GR`.
3. **Ballistics:** suavização do ganho com constantes separadas — one-pole ramificado: se `g_alvo < g_atual` usa `α_atk`, senão `α_rel`, com `α = exp(−1/(τ·fs))` (τ em segundos). Atenção: attack/release aqui são do **ganho**, não do envelope — as duas arquiteturas (suavizar envelope vs. suavizar ganho) soam diferente; documentar qual o Reborn usa e não misturar.
4. **Aplicação:** `g_lin = 10^(g_dB/20)` (ou `exp(g_dB·ln10/20)` com `exp` determinístico) e `y[n] = g_lin·x[n]`. **Make-up gain** depois, em dB, com smoothing próprio.

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Threshold | dBFS | −60–0 |
| Ratio | — | 1:1–20:1 (∞:1 = limiter, ver §6) |
| Attack | ms | 0,01–300 (0,1–30 o mais usado) |
| Release | ms | 10–2000 (50–300 o mais usado) |
| Knee | dB | 0–24 (0 = hard) |
| Make-up gain | dB | 0–+24 (ou auto-makeup) |
| Detector | enum | peak / RMS |
| Sidechain HPF | Hz | off, 20–500 (evita o grave disparar o detector) |
| Mix (paralelo) | % | 0–100 |
| Lookahead | ms | 0–10 (opcional; vira limiter se grande) |

### Armadilhas

- **Distorção no grave com attack/release muito rápido:** o detector passa a seguir o ciclo da onda (ex.: 50 Hz tem período 20 ms) e modula o ganho dentro do ciclo → harmônicos. Regra: attack+release ≳ 1 período da menor frequência relevante, ou usar detector RMS com janela ≥ 10 ms, ou HPF no sidechain.
- **Pumping/breathing:** release curto + material com dinâmica grande. Release program-dependent (auto-release: τ_rel cresce com a profundidade do GR) é o remédio clássico.
- **Detector RMS ingênuo:** `pow(|x|², 0.5)` por amostra não é RMS. RMS exige janela; implementar como média móvel de `x²` com one-pole.
- **log10(0):** envelope zero → −∞. Clampar o envelope a um piso (ex.: −120 dBFS / `1e-6`) **antes** do log — e o piso faz parte do golden.
- **Overshoot de transiente:** feed-forward sem lookahead sempre deixa passar o início do transiente (attack > 0). Não é bug; se precisar segurar, é limiter com lookahead (§6).

### Latência / Oversampling

**0 amostras** sem lookahead; lookahead = N amostras de atraso (ver §6). Oversampling desnecessário (processo linear por partes no ganho; o ganho é banda-limitada pelo ballistics).

### Testes

- **Curva estática medida:** tons senoidais estacionários em vários níveis → plotar entrada×saída, conferir threshold/ratio/knee com tolerância ±0,1 dB.
- **GR medido:** injetar degrau de nível e registrar `GR(t)`; conferir attack = tempo até 63% do GR final e release idem.
- **Seno 50 Hz, attack 0,1 ms:** medir THD — deve subir (prova que o teste detecta o defeito); com attack 10 ms deve ficar < 0,1%.
- **Link estéreo:** seno em L e silêncio em R → ganho aplicado igual nos dois canais.
- **Null de bypass:** ratio 1:1 → saída ≡ entrada.

## 3. Compressor multibanda

### Arquitetura

`entrada → crossover (banco de filtros) → N compressores independentes (§2, um por banda) → soma → (opcional) limiter final`. O crossover é o bloco crítico; o resto é o §2 repetido.

**Linkwitz-Riley de 4ª ordem (LR4)** — o padrão: LPF LR4 = dois Butterworth de 2ª ordem (Q = 1/√2, fórmulas RBJ) em cascata; HPF idem. Cada banda está −6 dB em fc, as duas estão **em fase** em todas as frequências, e a soma é plana em magnitude (0,00 dB medido). O preço: a soma é um **all-pass de 2ª ordem** — fase rotacionada, magnitude plana.

**Armadilha clássica das 3 bandas:** divide-se em low/resto em f1, depois resto em mid/high em f2. `mid + high` = resto passado pelo all-pass de f2; o low **não** passou por ele → soma não-plana. Correção obrigatória: passar o low pelo **all-pass correspondente a f2** (RBJ APF com o mesmo f0/Q). Sem isso, dip de vários dB perto de f1 quando as bandas estão próximas; com f1/f2 afastados o erro encolhe e passa despercebido — testar com crossovers próximos (ex.: 500 Hz e 2000 Hz, depois 1000 Hz e 1500 Hz). Alternativa: **Butterworth** (soma com +3 dB de bump em cada fc — precisa inverter uma banda ou compensar ganho) ou **FIR de fase linear** (soma exata, fase zero, mas com latência).

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Crossovers (2 p/ 3 bandas, 3 p/ 4 bandas) | Hz | low 40–800; high 800–12 000 |
| Ordem do crossover | — | LR2 (12 dB/oit) / LR4 (24) / LR8 (48); LR4 default |
| Por banda: threshold / ratio / attack / release / knee / makeup | como §2 | attack/release mais lentos no grave, mais rápidos no agudo |
| Ganho por banda | dB | ±12 |
| Solo/mute por banda | — | para ajuste |
| Mix global | % | 0–100 |

### Armadilhas

- **Fase nos crossovers:** LR é mínimo-fase — mesmo com ratio 1:1 o sinal sai com fase rotacionada perto de fc. Audível em transientes e em soma com o seco (mix paralelo < 100% pode gerar comb filtering se o seco não passar pelo mesmo all-pass — o seco deve ser a soma do crossover, não a entrada direta).
- **Mudança de crossover em tempo real:** recalcular biquads = mesmo zipper do §1; suavizar fc com one-pole e interpolar coeficientes; nunca zerar estados.
- **Interação entre bandas:** compressão forte numa banda muda o balanço espectral; auto-makeup por banda tende a "sorrir" o espectro — documentar o default (makeup 0 por banda).
- **Custo:** 3 bandas × (2 biquads de crossover + compressor) ≈ 3× o §2 + filtros; ainda barato em f64 a 44,1 kHz.

### Latência / Oversampling

**0 amostras** com crossover IIR (LR/Butterworth/Bessel). FIR de fase linear: `(N_taps − 1)/2` amostras — ex.: kernel de 5240 taps a 44,1 kHz ≈ 119 ms; só usar se o host compensar (VST3 reporta) e nunca em monitoramento ao vivo. Oversampling desnecessário.

### Testes

- **Soma plana:** ratio 1:1 em todas as bandas, sweep senoidal → soma vs. entrada: ±0,1 dB em toda a banda (o teste que pega o all-pass esquecido).
- **Isolamento:** seno em 100 Hz com crossover em 200/2000 Hz → energia nas bandas mid/high < −40 dB.
- **Energia do impulso:** soma da resposta ao impulso tem energia = 1 (prova de soma plana no domínio do tempo).
- **Por banda:** repetir os testes do §2 com sinal limitado à banda.

## 4. Saturador

### Arquitetura

**Waveshaper sem memória:** `y = f(g·x)`, com `g` = drive. Curvas canônicas:
- `tanh(k·x)` — suave, só harmônicos ímpares (simétrica), assíntota ±1; o padrão para "quente".
- Hard clip: `y = clamp(x, −c, +c)` — harmônicos ímpares + aliasing forte.
- Curvas assimétricas (ex.: `tanh` com bias DC ou polinômio cúbico) geram harmônicos **pares** (som de válvula); bias deve ser removido depois com HPF suave (~10–20 Hz) ou vira offset DC.
- Modelos com memória (tube/tape com histerese, sag) são outro bloco — não cabem aqui; se o Reborn quiser "válvula", especificar como waveshaper + filtro, não como simulação de circuito.

Ordem do bloco: `ganho de entrada (drive) → waveshaper → ganho de saída compensado (−drive aprox.) → mix seco/molhado`. A compensação de ganho é o que torna o drive utilizável; sem ela o usuário confunde "mais alto" com "melhor".

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Drive | dB | 0–+24 (linear 1–16× antes do shaper) |
| Tipo de curva | enum | tanh / hard / soft-cubic / foldback |
| Bias / assimetria | — | −1–+1 (0 = simétrico) |
| Output / compensação | dB | −24–0 (ou auto) |
| Mix | % | 0–100 |
| Oversampling | enum | off / 2× / 4× / 8× |

### Armadilhas

- **Aliasing (o defeito nº 1):** o shaper cria harmônicos acima de Nyquist que **dobram** para dentro da banda audível (ex.: seno 5 kHz em `tanh` gera 35 kHz → reaparece em 13 kHz a 48 kHz; 45 kHz → 3 kHz, no meio da zona sensível). Soa como granulado/ringing desafinado, pior em agudos. Ver `dsp-medidores-testes.md` §3 (oversampling).
- **DC offset:** curva assimétrica ou entrada com DC → offset na saída; medir e remover.
- **Drive dependente do nível de entrada:** o mesmo drive soa diferente em material quieto vs. quente. Opção: normalizar o pico de entrada antes do shaper (modo "input reference") — documentar o default.
- **Mix paralelo sem alinhamento de fase:** o caminho seco deve passar pelo **mesmo atraso** do oversampler; seco direto + molhado atrasado = comb filtering.

### Latência / Oversampling

Ver `dsp-medidores-testes.md` §3 (oversampling consolidado). Resumo: **saturador é o bloco que mais precisa de oversampling**; sem ele, alias audível em qualquer drive além de leve.

### Testes

- **Alias check:** senos puros em 997 Hz, 4987 Hz e 8999 Hz, +12 dB de drive → FFT: energia em frequências que **não** são harmônicas da fundamental, abaixo de 16 kHz, deve ficar < −60 dBFS com 4× (medir 1×/2×/4×/8× e tabelar).
- **Curva estática:** varrer DC de −2 a +2, plotar `f(x)` — confere simetria, assíntota e ganho unitário em pequenos sinais (`tanh(x) ≈ x`).
- **THD vs. drive:** seno 1 kHz, THD cresce monotonicamente com o drive; em drive 0, THD ≈ 0.
- **Null:** drive 0 + mix 0 → saída ≡ entrada.

## 5. Clipper

### Arquitetura

Caso-limite do saturador: `y = clamp(g·x, −c, +c)` com `c` = teto (tipicamente 0 dBFS ou o ceiling do master). É um waveshaper **sem memória e sem lookahead** — o pico é cortado no instante em que ocorre. Diferença para o limiter (§6): o clipper não tem ataque/release nem lookahead; corta a forma de onda, gerando distorção harmônica (mais áspera que o limiter) mas com **latência zero**. Uso no Reborn: último estágio de segurança / "ceiling de emergência" depois do limiter, ou como efeito criativo (hard clipping de bumbo/303).

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Ceiling / threshold | dBFS | −6–0 |
| Drive / ganho de entrada | dB | 0–+12 |
| Knee (soft clip) | dB | 0–6 (0 = hard; >0 = transição tanh na borda) |
| Oversampling | enum | 2× / 4× / 8× (nunca off em master) |

### Armadilhas

- **Aliasing pior que o saturador:** a descontinuidade da derivada no joelho do hard clip gera harmônicos que decaem devagar — sem oversampling o alias domina o som. 4× é o mínimo; 8× para material com muito agudo.
- **Distorção inter-amostra:** clipar amostras não garante que a onda reconstruída fique abaixo do teto (ver true peak, `dsp-medidores-testes.md` §1). Clipper sozinho **não** é garantia de teto — é o limiter com detector true-peak que garante.
- **DC / assimetria:** clipping assimétrico (teto positivo ≠ negativo) gera DC; manter tetos simétricos salvo decisão explícita.

### Latência / Oversampling

**0 amostras** sem oversampling; com oversampling, a latência do filtro (ver `dsp-medidores-testes.md` §3). Na prática, o clipper de master vive **dentro** do limiter (como clamp final de segurança, "seat belt" de ±1 LSB).

### Testes

- Onda quadrada/seno cortado: medir THD e alias como no §4; comparar 1× vs. 4× vs. 8×.
- Impulso de amplitude 2,0 com teto 1,0 → saída exatamente 1,0, sem overshoot de amostra.
- Teste de null com drive 0.

## 6. Limiter brickwall

### Arquitetura

A única topologia que **prova** o teto (MediaCoding; Infinite Devices): três estágios + delay de áudio.

1. **Ganho-alvo por amostra:** `t[n] = min(1, C / |x[n]|)`, com `C` = ceiling linear. Estéreo linkado: `|x|` = maior dos canais (ou o true peak, abaixo).
2. **Minimum-hold deslizante:** `w[n] = min(t[n−i])`, `i = 0..W−1`, `W` = janela de lookahead. Implementar com **fila monotônica** (ring fixo, O(1) amortizado por amostra, zero alocação) — nunca re-escanear a janela.
3. **Release one-pole com ataque instantâneo:** `e[n] = w[n]` se `w[n] < e[n−1]`; senão `e[n] = w[n] + (e[n−1] − w[n])·α_rel`, `α_rel = exp(−1/(T_rel·fs))`. Invariante: `e[n] ≤ w[n]` sempre.
4. **Rampa box-averaged (o ponto que os limiters ingênuos erram):** `g[n] = média dos últimos W valores de e`. Um smoother one-pole com τ = lookahead só cobre 63,2% da redução quando o transiente chega → overshoot de ~+2,7 dB num transiente de +6 dB. A média box tem suporte FIR contido na janela de lookahead: o ganho chega **exatamente** ao valor necessário na amostra exata em que o pico sai do delay.
5. **Delay de áudio = W−1 amostras** (não W). A prova depende de: janela do mínimo = janela da média = W **e** delay = W−1. Mudar qualquer um dos três quebra a garantia — re-rodar o teste de ruído após qualquer alteração.
6. **Clamp final:** `clamp(y, −C, +C)` como seat belt de arredondamento (±1 LSB), nunca como mecanismo principal.

**True-peak:** o detector acima usa amostras; a onda reconstruída pode exceder o teto entre amostras. Limiter de entrega **tem** que medir o pico nas fases interpoladas 1/4, 1/2, 3/4 (4× polyphase, `dsp-medidores-testes.md` §1) e usar esse `L[k]` no cálculo de `t[k]`. Detecção a 8× é recomendada internamente (4× subestima transientes perto de Nyquist em até ~0,5 dB).

### Parâmetros e faixas

| Parâmetro | Unidade | Faixa típica |
|---|---|---|
| Ceiling | dBTP | −12–0 (streaming: −1,0 dBTP; EBU R128: −1 dBTP) |
| Lookahead | ms | 0–10 (1,5 ms default bom; 5 ms = equilíbrio; 10 ms = máxima segurança) |
| Release | ms | 10–500 (80 ms default; 10–50 = pumpy; 200–500 = glue) |
| Input gain / drive | dB | 0–+24 (empurra o material para o teto) |
| True-peak | on/off | on para entrega; off só p/ monitoramento |
| (Sem attack) | — | ataque é instantâneo por construção; não expor "attack" — confunde |

### Armadilhas

- **One-pole no ataque = overshoot garantido** (ver acima). É o erro mais comum em limiters caseiros.
- **Pumping/distorção no grave:** rampa de 6 dB em 1 ms sobre seno de 50 Hz = rugosidade audível; 5 ms é bem mais suave. Refinamento: dois estágios — um lento (constantes longas) para sobrecarga sustentada + o lookahead rápido só para o resto.
- **Mudar lookahead/ceiling em tempo real:** lookahead novo = latência nova = realocação — **proibido na thread de áudio**; só permitir com processamento parado (ou reconstruir o processador). Ceiling menor afeta só as amostras que entram agora; as que já estão no delay foram medidas com o teto antigo — o clamp segura por alguns ms; rampar o ceiling ao longo de várias janelas.
- **Soma acumulada (running sum) da média box:** deriva por arredondamento ao longo de horas. Em f64 o drift é minúsculo, mas a implementação de referência soma os W valores do zero a cada amostra (73 somas em f64 a 44,1 kHz = custo desprezível) — determinístico e sem drift.
- **Fim de arquivo:** dar flush alimentando `latency()` zeros; senão os últimos ms nunca saem. Incluir o tail no arquivo e aparar o mesmo nº de amostras do início para manter alinhamento.
- **Out-gain após o limiter** anula o teto: ganho de saída > 0 dB depois do estágio de limitação quebra a garantia. Se houver out-gain, ele deve ser ≤ 0 dB quando o teto é contratual, ou o teto deve ser aplicado **depois** dele.

### Latência

| Lookahead | Amostras @44,1 kHz | ms |
|---|---|---|
| 1 ms | 44 | 1,0 |
| 1,5 ms | 66 (+8 do detector TP = 74 total) | 1,68 |
| 5 ms | 220 | 5,0 |
| 10 ms | 441 | 10,0 |

Latência total = `(W−1) + lag_do_interpolador_TP` (ex.: 8 amostras p/ 16 taps/fase). **Reportar o total exato** ao host (VST3 `getLatencySamples`); latência errada = mix desalinhado.

### Testes

- **Impulso:** amplitude 1,0, ceiling 0,5, lookahead 1 ms → pico de saída **exatamente** 0,5, atrasado de 43 amostras (W−1 a 48 kHz; 43 a 44,1 kHz p/ W=44).
- **Ruído branco alto por 10 s, com o clamp removido:** máximo absoluto nunca excede o ceiling — se falhar, as janelas estão desalinhadas. Este é o teste que valida a prova.
- **True peak:** tom em Fs/4 com fase deslocada (`[+1,+1,−1,−1]` lê 0 dBFS em sample-peak e +3,01 dBTP) → o limiter com TP on deve segurar em ≤ ceiling; com TP off, pode passar.
- **Release:** degrau de GR e medir o retorno a 63% — confere `T_rel`.
- **GR reportado:** o medidor deve mostrar o **mínimo** ganho desde o último refresh da UI (via atômico), não a média — a média esconde exatamente os eventos que o limiter existe para pegar.

## 7. Ordem recomendada da cadeia de master (para a skill)

`EQ corretivo (HPF + cortes) → Compressor (cola) → Multibanda (correção por faixa) → Saturador (cor, opcional, 4×) → EQ de cor (shelves) → Limiter true-peak (teto) → Clipper seat-belt (±1 LSB) → Dither (só na redução de bit depth) → Medidores (LUFS/TP/correlação, pós-tudo)`.

## Livros de referência (para a skill citar)

- Giannoulis, Massberg & Reiss, *Digital Dynamic Range Compressor Design*, JAES 2012.
- Zölzer (ed.), *DAFX: Digital Audio Effects*, Wiley — capítulos de dinâmica, waveshaping e oversampling.
- Pirkle, *Designing Audio Effect Plug-Ins in C++*, 3ª ed. — detector de envelope, biquads, smoothing.
- ITU-R BS.1770-5; EBU R128 / Tech 3341 / Tech 3342.
- Vanderkooy & Lipshitz, *Dither in Digital Audio*, JAES 1987.
