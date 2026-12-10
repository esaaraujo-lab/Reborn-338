# Pesquisa: emulação do circuito da Roland TB-303 para melhorar o DSP do Reborn-338

Data: 10 de dezembro de 2026. Nenhum arquivo do repositório foi alterado.

## 1. Onde está o DSP do 303 no Reborn-338 (hoje)

O DSP do 303 vive em `crates/orb-engine/src/tb303.rs` (947 linhas) e nas tabelas em `crates/orb-engine/src/tables/mod.rs` (tabela de pitch de 6144 entradas, tabela de filtro `FILT` 8×1024×4 e o smoother de cutoff). Em 5 linhas:

1. É um **port bit-exato do TB-303 do ReBirth RB-338** (DLL desmontada, com os endereços originais documentados nos comentários), não um modelo do circuito analógico da Roland: dois motores de som, "ReBirth 2.0" e "Vintage", escolhidos pelo byte de sound-model da música.
2. A voz é **oscilador ingênuo** (acumulador de fase; saw direto e square por limiar, sem band-limiting) → **pré-filtro de 1 polo** → **low-pass ressonante de 2 polos** com coeficientes lidos de uma tabela pré-computada (`FILT[reso>>4][cutoff] = [c0, c1, c2, c3]`) → **DC blocker** (0,98585).
3. Os controles são atualizados **por bloco de 64 amostras** (motor 2.0) ou **a cada 4 amostras** (Vintage), com os coeficientes interpolados entre linhas de ressonância e com rampa a cada 2 amostras — ou seja, o cutoff e o envelope do filtro movem-se em degraus, não por amostra.
4. **Accent** é instantâneo e sem memória: aumenta a ressonância (`acc_coef = reso^2` no Vintage, `reso^6` no 2.0) e o ganho, e fixa o decay do envelope em 0,99969. **Slide** é um glide linear por passo de controle, `pitch = (11·pitch + target)/12`, e o passo com slide pula o note-off.
5. O **modo nota MIDI** (teclado) é uma adição do projeto, fora do original: teclas seguradas com prioridade da última nota, legato vira slide e velocidade ≥ 100 vira accent. É por isso que hoje só o 303-1 responde bem ao teclado/BCD — o comportamento de nota foi construído em cima dessa voz.

Consequência: o som é fiel ao **ReBirth**, não ao **hardware TB-303**. O filtro de 2 polos da tabela não tem a assinatura do diode ladder (polos espalhados, HP no feedback, saturação), e o oscilador sem band-limiting gera aliasing audível com ressonância alta.

## 2. Repositórios open-source que emulam o circuito da TB-303

### Open303 — a referência central (MIT, reutilizável em Rust via port)

- URL: https://github.com/RobinSchmidt/Open303 (continuação do projeto original no SourceForge: https://sourceforge.net/projects/open303/)
- Licença: **MIT** (Copyright © 2009 Robin Schmidt). Atenção: o detector de licença do GitHub marca o repositório como "NOASSERTION", mas o arquivo `LICENSE`/`License.txt` do repo e a documentação por-arquivo do jc303 confirmam MIT — conferir o `License.txt` antes de copiar.
- O que é: emulação completa da TB-303 em C++ (biblioteca `rosic`): oscilador saw/square com shaper, filtro **TeeBee** (ladder com HP no feedback e não-linearidade tanh), envelopes medidos, slide de 60 ms e accent. As constantes de calibração (leis dos knobs, tempos de envelope, curva do shaper) foram medidas em hardware real e são reutilizadas por quase todos os projetos abaixo.
- Reaproveitamento em Rust: é C++, então o caminho é **portar** (não linkar). Já existem ports em TypeScript (treeohvox), C (bass303.c) e ponto fixo (Modded-Cycles), o que prova que o modelo é portável.

### jc303 — port JUCE do Open303, com 8 modelos de filtro (GPLv3; Open303 MIT; alguns arquivos AGPL)

- URL: https://github.com/midilab/jc303
- Licença: **GPLv3 no conjunto**; a parte Open303 é **MIT**; o sequenciador Aciduino é **MIT**; **atenção: os arquivos `dfl_DiodeLadderFilter.*`, `dfl_TB303OutputNetwork.h` e `dfl_LFO.*` são AGPL-3.0 (David Lowenfels, 2026)** — não podem ser copiados para dentro de um projeto GPLv3 sem impor AGPL.
- O que traz de novo: o filtro **Spicy**, um diode ladder calibrado por modelo SPICE do VCF real, com controles estilo Devilfish (`Res Trim`, `Filter Quality` Standard/Hi-Fi, `Filter Tension`, `Bass Comp`), e outros 7 filtros (MS-20, Juno-106, Wasp, SEM, ARP 4075 etc.). É a melhor fonte de comparação A/B entre modelos de filtro.

### x0xb0x — o clone em hardware, firmware e esquemático (MIT)

- URLs: https://ladyada.net/make/x0xb0x/ (página do projeto), https://ladyada.net/make/x0xb0x/download.html (downloads, licença MIT); firmware original no SourceForge CVS; fork no GitHub: https://github.com/tsointsoin/x0xb0x-MarOS15
- Licença: **MIT** (Copyright © Limor Fried & Adafruit Industries) para esquemático, placa, firmware e software.
- O que é: réplica completa da TB-303 em hardware (ATmega162, firmware em C com avr-gcc), com os transistores originais documentados (2SK30A, 2SC536F, 2SA733P, BA6110/BA662 OTA, AN6562). Não é código DSP para plugin — o valor para o Reborn-338 são **os valores dos componentes** (ex.: o capacitor C18 de 0,18 µF contra 0,33 µF dos outros, que desloca o primeiro polo) e o **comportamento do sequenciador** (gate, accent, slide por hardware).

### Squelchbox — TB-303 em Rust, nih-plug + egui (GPL-3.0-or-later; reaproveitável direto)

- URL: https://github.com/Hornfisk/squelchbox
- Licença: **GPL-3.0-or-later** (exigida pelo nih-plug). Compatível com o Reborn-338, que também é GPLv3.
- O que é: plugin VST3/CLAP/standalone em Rust, mesma pilha do Reborn (nih-plug, egui). DSP em `src/dsp/`: oscilador saw/square band-limited (BLIT/polyBLEP), **filtro diode ladder de 3 polos com 2x oversampling** (half-band polyphase), envelopes com **accent de 300 ms RC com acúmulo de carga**, sequenciador de 16 passos e cadeia de FX. É o projeto mais próximo do Reborn em linguagem e stack — o código de oversampler e de envelope pode ser estudado e adaptado quase direto.

### DW-303 — modelo por estágios do circuito, em Rust (GPL-3.0-or-later)

- URL: https://github.com/mo0kid/DW-303 (framework RAVET: https://github.com/mo0kid/ravet)
- Licença: **GPL-3.0-or-later** para o código; nome, logo e arte do painel não estão cobertos pela licença.
- O que é: sintetizador e sequenciador modelado **estágio por estágio a partir do esquemático original** (oscilador, ladder, envelopes, VCA), com os modelos ajustados contra **medições de hardware** (ressonância, accent, slide). A documentação dos modelos está em `docs/circuit/` no repo. Depende do framework RAVET (próprio do autor), então o DSP precisaria ser extraído/portado, não copiado como crate.

### Outras fontes (documentação, não código reutilizável direto)

- **Tim Stinchcombe — análise do diode ladder**: https://www.timstinchcombe.co.uk/index.php?pge=diode — a análise matemática de referência do filtro da 303 (função de transferência, polos espalhados, o mito dos "18 dB"). Base para validar qualquer modelo.
- **Devil Fish (Robin Whittle) — manual das modificações**: https://www.firstpr.com.au/rwi/dfish/ (PDF do manual: https://ia601806.us.archive.org/22/items/manualzz-id-1172463/1172463.pdf) — documentação © Robin Whittle, usar como referência: tempos de slide (60 ms stock, até 360 ms), ataque suave (0,3–30 ms), decay do MEG (200 ms–2 s; accent fixo em 200 ms), overdrive de entrada do filtro (até 66,6x), accent sweep com 3 modos.
- **TapTools (Timothy Place) — modelo informado pelo circuito, verificado**: https://timothy.place/TapTools/acid.html e https://timothy.place/TapTools/machine/diode.html — deriva o diode ladder em forma fechada por amostra, reproduz a função de transferência de Stinchcombe com erro de **0,028 dB**, e documenta o modelo de memória do accent (capacitor C13: carga 47 ms com diodo, descarga ~150 ms). Licença do pacote não verificada — tratar como referência/documentação, não como código para copiar.
- **Zavalishin, "The Art of VA Filter Design"** (livro gratuito, distribuído pelo próprio autor): a base teórica dos filtros VA com preservação de topologia, útil para implementar o ladder de forma estável.

### Compatibilidade de licenças com o Reborn-338

O Reborn-338 é **GPLv3** (arquivo `LICENSE` no repo). Portanto: **MIT** (Open303, x0xb0x, Aciduino) pode ser usado com atribuição; **GPL-3.0** (jc303, DW-303, Squelchbox) pode ser usado mantendo GPLv3; **AGPL-3.0** (arquivos `dfl_*` do jc303) **não** deve ser copiado para dentro do projeto, pois imporia AGPL ao conjunto. "TB-303" e "Roland" são marcas da Roland — usar só para descrever o que é emulado.

## 3. Comparação dos modelos de filtro

| Modelo | Topologia | Não-linearidade | HP no feedback | Oversampling | Auto-oscilação | Custo CPU |
|---|---|---|---|---|---|---|
| **Reborn-338 hoje** (tabela FILT) | 2 polos + pré-filtro 1 polo, coeficientes em tabela | Nenhuma (linear) | Não | Não | Limitada pela tabela | Muito baixo |
| **Open303 TeeBee** | Ladder 4 estágios, polos espalhados | tanh no caminho de feedback | Sim (~150 Hz) | Não (usa pré-ênfase) | Não em stock (limite k=17) | Baixo |
| **jc303 Spicy** | Diode ladder calibrado por SPICE | tanh + solver iterativo (Hi-Fi) | Sim | Não | Sim, com Devilfish mods | Médio/alto (Hi-Fi) |
| **Squelchbox** | Diode ladder 3 polos (transformada bilinear) | Sim | Não informado | **2x** (half-band polyphase) | Sim | Baixo/médio |
| **DW-303** | Estágio por estágio do esquemático | Por estágio, ajustada a medições | Sim (do circuito) | Não informado | Conforme o hardware | Médio |
| **TapTools diode** | Ladder 4 estágios, solução fechada por amostra | tanh por estágio | Sim (~150 Hz) | Sim (implícito no solver) | Não em stock | Baixo (fast) / 1,6–3,3x (exact) |
| **Stinchcombe (linear)** | 4 polos espalhados (função de transferência) | Nenhuma (análise linear) | Sim (caps de acoplamento) | — | Limite k≈17–18 | — (referência) |

Pontos-chave da comparação:

- **O "18 dB/oitava" do painel é um mito parcial.** O circuito tem 4 polos (inclinação assintótica de 24 dB/oitava), mas os polos são espalhados (~25:1) porque os estágios do diode ladder carregam uns aos outros — sem buffering, ao contrário do ladder Moog. Perto do cutoff a inclinação efetiva é ~14–18 dB/oitava. O capacitor C18 (metade do valor) desloca o primeiro polo cerca de uma oitava para cima e impede a auto-oscilação em stock.
- **O HP de ~150 Hz no caminho de feedback é o que faz a ressonância "afinar" quando o cutoff cai** (notas graves fazem squelch, não ring). É o detalhe que mais falta no filtro atual do Reborn e o mais barato de implementar.
- **Linear vs não-linear:** o modelo linear (Stinchcombe) acerta a resposta em frequência, mas o caráter "acid" — o grito da ressonância, o amolecimento do square, o bloom dos accents — vem das não-linearidades (tanh nos estágios e no feedback) e da memória do accent (C13). Modelos com solver iterativo (jc303 Hi-Fi, TapTools exact) são mais fiéis, mas o solver rápido (forma fechada, 1 iteração) já fica a −44,9 dBr do exato no pior caso medido.
- **Oversampling:** o oscilador ingênuo e o filtro sem oversampling sofrem aliasing quando a ressonância está alta e o cutoff está alto. 2x com half-band polyphase (Squelchbox) resolve quase tudo com custo moderado; 4x só vale para o modo Hi-Fi.

## 4. Melhorias concretas de DSP para o 303 do Reborn-338, em ordem de impacto

1. **Trocar o filtro de 2 polos por um diode ladder de 4 estágios com HP de ~150 Hz no feedback (modelo Open303 TeeBee).** Maior ganho de caráter: é o que separa o som "ReBirth" do som "303 de verdade". Manter o filtro atual como modo "ReBirth 2.0/Vintage" (compatibilidade) e acrescentar o ladder como novo modo de som. Esforço médio; base: Open303 (MIT) ou o Spicy do jc303 (GPLv3, sem os arquivos AGPL).
2. **Oversampling 2x + oscilador band-limited (polyBLEP/BLIT).** Remove o aliasing do saw/square ingênuo, que hoje é o segundo maior defeito audível com ressonância alta. O oversampler do Squelchbox (GPLv3, Rust) é a referência mais direta. Esforço médio.
3. **Accent com memória entre notas (capacitor C13).** Implementar carga por diodo (τ ≈ 47 ms, só carrega quando o drive supera a carga atual) e descarga contínua (τ ≈ 150 ms): accents seguidos crescem até ~2x e depois relaxam — o "wow" famoso. Hoje o accent é instantâneo e sem memória. Esforço baixo, impacto alto no groove.
4. **Envelopes e cutoff por amostra, não por bloco.** Atualizar envelope do filtro, cutoff suavizado e coeficientes a cada amostra (ou a cada 2–4 amostras com rampa por amostra) em vez de por bloco de 64. Remove o "stepping" nos sweeps de cutoff e o zipper no decay. Esforço baixo.
5. **Slide como lag RC verdadeiro de 60 ms por amostra.** Trocar o glide linear `(11·pitch + target)/12` por passo de controle por um one-pole com τ = 60 ms por amostra, sem retrigger do envelope durante o slide. Esforço baixo.
6. **Square via shaper tanh, não pulso limpo.** O "square" da 303 é a saw passando por um shaper transistorizado: `−tanh(10^(36,9/20)·saw + 4,37)` (constantes medidas do Open303). Esforço muito baixo, impacto audível imediato no timbre.
7. **VCA com ataque suave e envelope de volume real.** Hoje o amp é um one-pole simples com constantes de release; o hardware tem ataque de ~3 ms após ~4 ms de atraso e decay de volume fixo de ~3–4 s, com o accent somando volume via accent sweep. Esforço baixo/médio.
8. **Calibração das leis dos knobs contra medições.** Mapear cutoff (40 Hz–6 kHz), ressonância (k = 17·reso, com 1,0 no limiar de oscilação), envmod e decay usando as leis medidas do Open303, e criar testes A/B contra gravações de hardware (ou contra o Open303/jc303 como referência). Esforço médio, mas é o que valida as melhorias 1–7.
9. **Modo Devilfish opcional (depois das anteriores).** Overdrive na entrada do filtro, range estendido de cutoff/reso, auto-oscilação liberada, `Bass Comp` e slide time variável. É o que o jc303 já faz no modo MOD — aproveitar como referência de UX, não reinventar.

## 5. Fontes

- Repositório Reborn-338 (código local): `crates/orb-engine/src/tb303.rs`, `crates/orb-engine/src/tables/mod.rs`, `LICENSE` (GPLv3).
- Open303: https://github.com/RobinSchmidt/Open303 — https://sourceforge.net/projects/open303/
- jc303: https://github.com/midilab/jc303
- x0xb0x: https://ladyada.net/make/x0xb0x/ — https://ladyada.net/make/x0xb0x/download.html — https://github.com/tsointsoin/x0xb0x-MarOS15
- Squelchbox: https://github.com/Hornfisk/squelchbox
- DW-303: https://github.com/mo0kid/DW-303 — RAVET: https://github.com/mo0kid/ravet
- Stinchcombe: https://www.timstinchcombe.co.uk/index.php?pge=diode
- Devil Fish: https://www.firstpr.com.au/rwi/dfish/
- TapTools: https://timothy.place/TapTools/acid.html — https://timothy.place/TapTools/machine/diode.html — https://timothy.place/TapTools/machine/tb303.html
- Sequentia (confirma Open303 MIT): https://www.sequentia.studio/acknowledgements
