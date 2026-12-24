# Tutorial — ordem da cadeia, o que NÃO fazer, dicas e truques

A ordem dos blocos, os erros clássicos e os truques que fazem a diferença. Base: `reborn-masterizacao` §2 (fundamentos) e `dsp-implementacao.md` (por que cada ordem funciona). Fontes: AudioSpectra ("Mastering Chain Order"), Born Creative Audio, MidiCN, Sound Under Control, Waves ("7 Common Mistakes"), Product London, TrackGlow, Moozix, MyMusical.link, Mastering.com, Roland VS8F-3 Workshop Manual, OBRA, Lalaland, Sonar.

## Ordem da cadeia

### Ordem padrão (consenso quase total)

| Slot | Bloco | Opcional? | Função em uma frase |
|---|---|---|---|
| 1 | High-pass filter | Sim | Cortar sub-rumble abaixo de 20–30 Hz (12–24 dB/oct) antes que qualquer plugin reaja a ele |
| 2 | EQ corretivo | Quase sempre | Cortes cirúrgicos estreitos (1–3 dB, às vezes 4–5 dB) em lama/aspereza/ressonância |
| 3 | Compressão (cola) | Quase sempre | 1,5:1–2:1, 1–3 dB de redução, ataque ≥30 ms |
| 4 | EQ tonal | Quase sempre | Shelves/bells largos, ±1–2 dB, Q ≤ 1,0 |
| 5 | Multibanda (só graves) | Sim | Banda <120 Hz, 2:1–3:1, 1–3 dB — estabiliza o sub (posição varia: no slot 3 ou após o EQ tonal) |
| 6 | Largura estéreo | Sim | Só acima de ~500 Hz; mono-check depois |
| 7 | Saturação | Sim | Drive 1–3 dB; densidade percebida |
| 8 | Clipper | Sim | Raspar 1–3 dB dos picos para o limiter trabalhar menos |
| 9 | **Limiter** | **Sempre, por último** | Ceiling −1,0 dBTP; 2–3 dB de redução máx. |
| 10 | **Dither** | Só ao reduzir bit depth | **Sempre por último de tudo**, só para 16-bit |

Princípio organizador (AudioSpectra/MidiCN): **a ordem segue dependência, não hábito**. Ferramentas corretivas antes da compressão (o compressor reage a um sinal limpo); ferramentas tonais/de caráter depois (moldam o som já colado). Cada plugin só vê o que o anterior entregou.

### Quando mudar a ordem — e o que muda no som

- **Saturação antes do compressor:** o compressor passa a reagir aos transientes saturados → sensação mais grossa e colada (rock/indie). Efeito: a saturação fica "presa" no corpo da mix em vez de sentar por cima (AudioSpectra).
- **EQ tonal antes do compressor:** o compressor "trava" o balanço tonal levantado — os movimentos de EQ ficam colados no corpo da mix em vez de flutuar por cima. Útil quando a mix tem uma inclinação tonal clara que se quer fixar (AudioSpectra, MidiCN).
- **Multibanda só de graves antes da compressão wideband:** dividir primeiro mantém o compressor full-band longe do grave instável e fora do midrange (MidiCN).
- **Clipper antes da multibanda:** o clipper raspa os picos transitórios primeiro, então a multibanda trabalha num sinal com menos picos espúrios — menos artefatos no grave.
- **Dois compressores em série** (um antes, um depois do par de EQs): cada um puxa só ~1 dB — cola + leve movimento de bus sem esmagar (AudioSpectra).
- **EQ linear-phase:** pode precisar ir para a frente da cadeia e realinhar com delay compensation, porque sua latência pode confundir o lookahead do limiter (MidiCN).
- Regra de validação de qualquer desvio: **A/B contra a ordem padrão; se o desvio não ganhar claramente, voltar ao padrão** (AudioSpectra).

### O que NUNCA muda de lugar

- **Limiter sempre por último.** Nada depois dele, exceto medidor de loudness (que não altera o sinal). Qualquer EQ depois do limiter empurra os picos de volta acima do teto e destrói a proteção de true peak (AudioSpectra, Born Creative, SoundBridge).
- **Dither sempre por último de tudo** — depois do limiter, só ao reduzir o bit depth (ex.: 24-bit → 16-bit). Qualquer processamento depois do dither apaga o noise shaping dele (MidiCN).
- **EQ corretivo sempre antes do compressor:** comprimir antes de cortar a lama de 250 Hz faz o compressor bombear a cada kick/caixa, duckando a mix inteira (AudioSpectra).

## O que NÃO fazer — erros clássicos

1. **Masterizar com o limiter já ligado desde o começo.** O limiter mascara todos os outros problemas e impede julgar EQ/compressão. Limiter entra por último, depois que tom e dinâmica estão decididos.
2. **Corrigir problema de mix no master.** Vocal enterrado, kick vs. baixo brigando, lama de 200–500 Hz — o master não desenterra, não separa e não limpa. Voltar à mix (Waves erro nº 7; Born Creative: "mastering NÃO conserta mixes").
3. **Boost largo de graves.** Levantar o grave com shelf largo no master empurra o limiter, come headroom e gera lama; o peso tem que existir na mix. No master, no máximo +1 dB em 50–60 Hz.
4. **Multibanda pesada numa mix equilibrada.** Multibanda é ferramenta de especialista, não slot padrão. Usar em toda master é sinal de que a mix chegou com problema. Redução pesada por banda altera o groove e a continuidade tonal (Sound Under Control, AudioSpectra).
5. **Width exagerado.** Widening em excesso (ou no grave) colapsa em mono — some em celular, caixa Bluetooth e club. Nunca alargar abaixo de ~500 Hz; sempre mono-check depois (Waves erro nº 3; AudioSpectra).
6. **Dither duas vezes.** Dither só uma vez, no final, ao reduzir bit depth. Dither duplo = ruído acumulado sem benefício; e dither antes do limiter é apagado pelo processamento seguinte.
7. **Normalizar depois do limiter.** Normalizar (peak ou loudness) após o limiter empurra os picos acima do teto que o limiter acabou de fixar — destrói a proteção de true peak. Se precisar normalizar, que seja antes do limiter, ou re-limitar depois.
8. **Over-limiting por loudness.** Empurrar o limiter para competir em LUFS esmaga a dinâmica, gera distorção e fadiga. O alvo de loudness se decide por gênero; mais alto que o material tolera soa menor, não maior (Waves erro nº 1; Product London).
9. **Ignorar o gain staging no digital.** "No digital não importa" é mito: plugins analógico-modelados, soma de buses e o teto de 0 dBFS continuam valendo (Waves erro nº 6).
10. **Não testar em mono.** (Waves erro nº 3.) Ver §7 de escuta abaixo.
11. **Não testar em vários sistemas.** (Waves erro nº 2.) Ver §7 de escuta abaixo.
12. **Confiar mais nos medidores que nos ouvidos.** Analisador e LUFS são suplemento, não substituto; o ouvido decide, o medidor confirma (Product London).
13. **Empilhar todos os slots opcionais.** HPF + widener + saturação + clipper em toda master é sinal de medo, não de ofício. Profissionais usam 1–2 slots opcionais e pulam o resto (AudioSpectra).
14. **Acreditar que existe "o jeito certo" único — ou que precisa de gear caro.** A ordem e as decisões importam mais que a marca do plugin; plugin stock no slot certo faz o trabalho (Waves erros nº 4 e 5; AudioSpectra).
15. **Exportar em MP3 ou com limiter no bounce da mix.** Sempre WAV 24-bit/32-bit float na sample rate nativa, sem limiter no bus da mix (OBRA, Born Creative).

## Dicas e truques

### Escuta

- **Ouvir em volume baixo** (nível de conversa): em volume baixo só as frequências mais importantes carregam a track. Se soar fina, sem vida ou perder o caráter, a loudness estava escondendo o problema. Checar: ainda se ouve o 808? A caixa ainda tem punch? A melodia sobrevive? (TrackGlow). Ideal de monitoração para sessão longa: ~65–75 dB SPL (Moozix: 70–75 dB; MyMusical: ~65 dB; ⚠️ divergência: uma fonte cita 75–85 dB como ideal, mas o mesmo guia alerta que 80 dB por tempo prolongado já causa dano — ficar no terço baixo).
- **Ouvir em mono:** botão mono da interface/DAW. Verificar especificamente o grave: se o 808 some ou afina, há cancelamento de fase (TrackGlow, Moozix).
- **Ouvir fora da sala / de outro cômodo:** a mudança de perspectiva revela desequilíbrios que a posição de mix esconde (prática clássica; MyMusical: "toque em outro lugar que não onde você fez").
- **Ouvir de costas / sem olhar para a tela:** tira o viés visual dos medidores.
- **Regra do "dial in e volta um pouco":** para efeitos sutis, ajustar até ouvir claramente e depois recuar um toque — deve-se *quase* ouvir a diferença ao mutar (Mastering.com).

### Ouvido e pausas

- **Fadiga auditiva chega em 30–45 min** de escuta focada, sem se perceber; a sensibilidade cai primeiro em 2–5 kHz (presença vocal). Sinais: a mix que soava bem há uma hora soa péssima sem motivo; perda de profundidade; subir o volume sem decidir; zumbido persistente (Moozix, MyMusical).
- **Pausas:** 20 min a cada hora (Moozix) ou a cada 60–90 min, com 10–15 min de pausa (MyMusical); sessões curtas de 45 min + 5–10 min de descanso também funcionam. **Pausa longa antes de masterizar:** terminar a mix, fechar a DAW, ouvir outra música por 30–60 min (ou dormir e voltar no dia seguinte) — o ouvido se adapta à própria mix e perde o julgamento (TrackGlow; Born Creative: masterizar em dia diferente da mix, se possível).
- **Não loopar uma seção até ela "soar certa" por familiaridade:** repetição cria falsa sensação de acerto; trocar de sistema reseta o julgamento (MyMusical).

### Tradução (teste em vários sistemas)

- **Mínimo de 3 sistemas:** monitores/fones principais → earbuds baratos → alto-falante de celular → carro, se possível (Born Creative, OBRA, Moozix). Cada um revela uma coisa: monitores mostram detalhe e imagem estéreo; fones revelam balanço de médios e clareza do grave; celular expõe aspereza e inteligibilidade (Moozix).
- **Sempre em loudness percebida equivalente** entre sistemas — comparar volumes diferentes invalida o teste.
- **Teste rápido de clareza:** mutar todos os reverbs/delays de uma vez; se a mix clarear de repente, o problema é ambiência, não EQ (Sonar).
- **Teste rápido de balanço:** ouvir em volume muito baixo e anotar o que ainda se ouve — o que sobrevive é o elemento mais alto, intencional ou não (Sonar).

### Truques de cadeia e loudness

- **Automação do limiter por seção:** menos redução no break/intro, mais no drop — preserva contraste entre seções em vez de achatar a track inteira (prática documentada em Lalaland/Born Creative para EDM). Nota de escopo: nenhuma fonte consultada cobre automação de limiter por seção como técnica nomeada isolada — aparece como consequência das práticas de dinâmica por seção, não como truque canônico com nome próprio.
- **Drop 1 dB mais alto que o resto:** a diferença de loudness entre seções é parte do impacto; medir o short-term LUFS do drop vs. break e garantir contraste (Born Creative: "o drop ainda tem que cair"; Lalaland: drop −7 a −6 LUFS short-term vs. break bem abaixo).
- **Shave de picos em 2–3 estágios suaves** (clipper 1–2 dB + saturação + limiter 2–3 dB) em vez de um limiter fazendo tudo: chega-se ao mesmo LUFS com menos artefatos (Lalaland).
- **Fazer 3 versões do master** (respira / intermediária / densa) e escolher com ouvidos frescos no dia seguinte, comparando com a mix e as referências em loudness igual (OBRA lição 8).
- **Guardar a versão sem limiter** e o mix original — para sync, vídeo e remaster futuro (Born Creative).
- **Marcar o nível de monitoração de referência** (fita no knob da interface) e medir com app de SPL no celular, para voltar sempre ao mesmo volume entre sessões (Moozix).
- **Rotina de auditoria diária:** sempre começar a sessão com a mesma sequência — referência → mix, sem tocar em nada, anotar diferenças imediatas — antes de qualquer ajuste (Moozix).
- **Subir o volume em vez de subir o grave:** o ouvido é menos sensível a graves em volume baixo; antes de somar grave, testar se subir a monitoração resolve (Roland VS8F-3 Manual).
- **Bypass é o teste:** após cada ajuste, bypass do plugin; se não houver melhora audível, o plugin sai (Mastering.com, AudioSpectra).
