# Tutorial — referência, A/B e gain staging

Como comparar com referências sem se enganar, e como manter os níveis certos em cada estágio. Base: `reborn-masterizacao` §2 (fundamentos) e `loudness-metering.md`. Fontes: Mastering The Mix ("How to Use Reference Tracks"), Matchbox Plugins ("How to level-match a reference track"), FreeAI Mastering, Lacquer/NoDAW Labs, Audio.com, Sampled Music Blog, Keep Thinking Music ("The −6 dB Headroom Myth"), MixDiagnose.

## Referência e A/B

### Como escolher

- **2–3 referências** no mesmo gênero, faixa de andamento e época (lançamentos recentes refletem como o estilo soa hoje). Uma referência principal + uma ou duas de apoio (ex.: uma para o grave, outra para a voz/lead — Mastering The Mix).
- A referência é uma **régua, não um template**: a música tem outra tonalidade, arranjo e cantor; copiar número por número seria estranho. O objetivo é estar "no mesmo bairro" nas grandes coisas, para nada soar errado numa playlist (Lacquer).
- ⚠️ Referência de outro gênero pede mudanças absurdas: medir hip-hop vs. folk mostrou que o EQ de matching pediria +11,9 dB em 39 Hz e −4,4 dB em 198 Hz (FreeAI Mastering, medido em 91 tracks de hip-hop vs. 69 de folk). Referência errada desvia a track inteira.

### Gain-match — o passo que decide tudo

- **Erro nº 1: comparar sem gain-match.** "Mais alto quase sempre soa melhor no início: parece mais cheio, mais claro, mais excitante" (Mastering The Mix). Sem alinhar, a comparação não é só menos útil — aponta ativamente para o lado errado (Matchbox).
- **Como fazer:** medir a loudness percebida (LUFS), não picos. Usar **short-term LUFS** (janela de 3 s) da seção correspondente, ou integrated resetado na mesma seção; ajustar até ficar **dentro de ~0,5 dB**. Depois finalizar **de ouvido**, alternando rápido (poucos segundos de cada lado).
- **Direção do ajuste:** baixar o lado mais alto — quase sempre a **referência**. Nunca subir a sua mix para encontrar a referência: isso empurra o master para o clip ou para um limiter que não estava em uso, e muda o que se está julgando (Matchbox). Se baixar a própria mix, fazer no **fim da cadeia**, depois de tudo que se quer julgar.
- **Roteamento:** a referência **não pode passar pela cadeia do master** — senão o limiter e o processamento atuam sobre ela também. Colocar numa track roteada direto para a saída, ou usar ferramenta que toca fora da DAW (Matchbox, Mastering The Mix).
- **Comparar seção com seção:** refrão com refrão, verso com verso, drop com drop. Um refrão costuma ser vários dB mais alto que a intro; comparar intro própria com drop da referência desregula tudo (Matchbox). Loopar a mesma seção dos dois lados.
- **O que comparar, em ordem:** (1) balanço tonal (espectro médio por bandas); (2) loudness e dinâmica (LUFS + crest factor / PLR); (3) largura estéreo e fase; (4) transientes (o ataque do kick/caixa sobrevive?); (5) volume relativo dos elementos (vocal/lead vs. bateria vs. baixo).

### Quantas referências e quando trocar

- 2–3 por projeto; manter as mesmas durante toda a sessão — trocar no meio perde a âncora. Trocar de referência quando: muda o gênero/alvo da track, a referência escolhida se mostra de outro subestilo, ou quando a track já está próxima e se quer um segundo ponto de vista (ex.: uma referência mais dinâmica para checar se não se passou do ponto).
- **Armadilhas:** (a) comparar sem gain-match (erro nº 1); (b) referência passando pela cadeia do master; (c) copiar o nível de pico da referência — muitos masters comerciais são mais quentes do que o streaming vai tocar (Lacquer); (d) usar referência de gênero diferente; (e) comparar seções diferentes; (f) usar o ouvido cansado como juiz — a referência corrige a deriva do ouvido, que muda em minutos (Born Creative).

## Gain staging

### Níveis em cada estágio

| Estágio | Alvo |
|---|---|
| Gravação (tracking) | Picos mais altos em **−12 a −6 dBFS**; média perto de −18 dBFS em fontes dinâmicas |
| Antes de qualquer plugin (clip gain/trim) | Média ~**−18 dBFS**, picos até ~−6 dBFS |
| Entrada de cada plugin | Cada plugin devolve aproximadamente o nível que recebeu (**unity gain**); se a entrada está quente (picos acima de −6 dBFS), baixar com trim antes dele |
| Buses (soma de grupos) | Picos ~**−6 dBFS** — dois canais a −8 dBFS somados chegam 3–6 dB mais quentes; usar trim no início do bus e baixar 6–10 dB se necessário |
| Master bus (pré-master) | Pico em torno de **−6 dBFS**, nunca 0; headroom de **3–6 dB** |
| Dentro da cadeia de master | EQ corretivo/tonal: entrada ≈ saída (compensar o ganho do boost/cut); compressor: 1–3 dB de redução; limiter: ceiling −1,0 dBTP, redução 2–3 dB |

### Por que importa no digital

- **0 dBFS é teto absoluto:** acima dele o sinal é cortado reto (clipping digital, distorção áspera) e não há como desfazer — o dano acontece quando o áudio **sai** da DAW (interface ou export para WAV 24-bit), não dentro dela: DAWs modernas têm headroom interno enorme e um canal pode ir ao vermelho sem dano interno (Keep Thinking Music).
- **Plugins modelados em analógico** são projetados para trabalhar em torno de **−18 dBFS** (equivalente a 0 VU analógico). Entrada muito quente = saturação/distorção não intencional; muito fria = ruído elevado ao compensar depois.
- **Headroom é margem de trabalho:** boosts de EQ no master podem elevar picos em até 6 dB; começar a −6 dB significa não brigar com o teto desde o primeiro movimento (Keep Thinking Music).
- **Não esconder o problema no fader do master:** se o master clipa, baixar os buses/grupos (ou o trim no início do master), não o fader — o fader esconde o problema no medidor sem resolver o nível que os plugins recebem (Audio.com, Sampled Music Blog).

### ⚠️ Divergência — o mito dos −6 dB

Keep Thinking Music ("The −6 dB Headroom Myth", 2026-11-01) argumenta que **o número exato não é mágico**: uma mix com pico a −12, −6 ou até −1 dBTP pode ser masterizada sem compromisso, **desde que nada tenha clipado e não haja limiter no master**. A −6 dB custa 1 bit de 24 — inaudível. O motivo de pedir −6 dB é prático: dá espaço para EQ, consistência entre mixes e nível adequado para o equipamento analógico da cadeia.

**Consenso prático para a skill:** pedir pico de pré-master **−6 a −3 dBFS** (Born Creative aceita −6 a −3; SoundBridge/OBRA/MuseHub pedem −6 a −3), mas registrar que −3 dBFS também é aceitável e que o que realmente importa é: nada clipado + sem limiter no bus + headroom suficiente para os boosts de EQ.

### Como evitar clipar entre blocos

1. Trim/gain no **início** da cadeia, antes do primeiro plugin.
2. Unity gain em cada plugin: depois de um boost de EQ, compensar a saída; depois do compressor, o makeup gain só repõe o que a redução tirou (1–2 dB).
3. Medidor de pico + true peak no fim da cadeia desde o início, visível o tempo todo.
4. Se algum estágio clipa, baixar a entrada dele — nunca "resolver" com o limiter do fim.
