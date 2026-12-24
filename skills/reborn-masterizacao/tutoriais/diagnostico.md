# Tutorial — diagnóstico: problema → causa → bloco que resolve

Quando alguma coisa soa errada, este arquivo diz onde procurar e qual bloco resolve — e quando a correção é na mix, não no master. Base: `reborn-masterizacao` §2 (fundamentos) e §3 (strips). Fontes: MixAnalytic, Sonar/Sonara Studio, NOLVRA, AubioMix, Lalaland, AudioSpectra, Born Creative, Mastering The Mix, Sonar.

⚠️ **Aviso transversal (todas as fontes):** a maioria destes problemas é de **mix**, não de master. O master só atenua; a correção real é no canal/grupo. A tabela indica o bloco do master que ajuda **e** onde está a correção definitiva.

## A tabela de diagnóstico

| Sintoma | Causa provável | Bloco que resolve (master) | Correção definitiva |
|---|---|---|---|
| **Kick sem punch** | Transiente esmagado por compressão/limiter excessivo; kick e baixo competindo na mesma oitava; ataque do compressor de cola rápido demais | Compressor de cola com ataque **lento (30–50 ms)** para deixar o transiente passar; clipper antes do limiter (raspa pico, preserva corpo); reduzir a redução do limiter para 2–3 dB | Na mix: escolher quem é dono do sub (<80 Hz) e quem é dono do punch (80–150 Hz); sidechain baixo↔kick |
| **Mix abafada / embaçada (muddy)** | Excesso de energia em **200–500 Hz** (zona da lama); muitos instrumentos com corpo na mesma faixa; reverb com low-mid acumulado | EQ corretivo: corte largo de 1–3 dB em 250–350 Hz; high-pass suave 20–30 Hz no início da cadeia | Na mix: high-pass em tudo que não precisa de grave (pads/teclas até 200 Hz); cortar 2–4 dB com Q largo nos canais secundários; high-pass no retorno do reverb acima de 300 Hz |
| **Mix fina, sem peso** | Falta de energia em 50–150 Hz; excesso de corte de graves; limiter comendo o corpo | EQ tonal: shelf/levante de +1 dB em 50–60 Hz; saturação (harmônicos dão densidade percebida sem subir o pico) | Na mix: verificar se kick/baixo têm energia real abaixo de 100 Hz; não resolver com boost largo no master |
| **Agudos doloridos / ásperos** | Pico em **2–5 kHz** (harshness) ou **5–10 kHz** (sibilância); boost de "ar" exagerado | EQ dinâmico na banda 2–5 kHz (só doma os momentos altos, sem embotar a track toda); de-esser na banda exata da sibilância | Na mix: EQ dinâmico no canal culpado; nunca boost largo de agudos no master |
| **Grave sem definição (lama no low-end)** | Kick e baixo com energia principal no mesmo lugar; sub estéreo com cancelamento de fase | Multibanda só na banda <120 Hz (2:1–3:1, 1–3 dB de redução) para estabilizar o sub; mono abaixo de 100–120 Hz | Na mix: um dono por oitava + sidechain; checar correlação do grave em mono |
| **Estéreo estreito** | Tudo centralizado; pouca informação de side | Widener mid/side **só acima de ~500 Hz** (médios-altos e agudos); nunca alargar o grave | Na mix: doubles/pads/percussão em hard-left/hard-right de verdade (não 20%) |
| **Estéreo largo demais** | Excesso de widener; sides com energia demais em relação ao mid | Reduzir o widener; EQ mid/side cortando side em excesso; checar correlação | Na mix: reduzir o widening na fonte; manter kick, baixo, vocal e caixa no centro |
| **Mix que some em mono** | Cancelamento de fase: baixo estéreo, widener agressivo, doubles com phase-shift | Mono-izar o grave (<100–120 Hz); reduzir largura; **checar em mono após qualquer widening** | Na mix: checar correlação do low-end (abaixo de ~150 Hz, L/R devem ser fortemente correlacionados); se o 808 some em mono, há cancelamento de fase |
| **Vocal / lead afogado** | Máscara em 2–4 kHz (presença); compressão do master duckando o vocal a cada batida | EQ dinâmico/corte estreito na banda que mascara; ataque mais lento no compressor de cola | Na mix: contraste — se dois elementos precisam do mesmo boost em 3 kHz, aumenta um e corta o outro na mesma medida |
| **Dinâmica morta (tudo no mesmo volume)** | Over-compressão + over-limiting; redução total >4–6 dB | Reduzir a redução em cada estágio (cola 1–2 dB, limiter 2–3 dB); tirar o clipper se não for necessário; **automação do limiter por seção** (menos no break/intro, mais no drop) | Na mix: a dinâmica nasce na mix; o master não a recria |
| **Master que distorce no celular / caixa pequena** | True peak acima de −1 dBTP (picos inter-sample após transcodificação AAC/Ogg); excesso de grave que o falante pequeno não reproduz e distorce | Limiter com ceiling **−1,0 dBTP com true-peak ativado**; high-pass 20–30 Hz; saturação leve (gera harmônicos que fazem o grave ser percebido em falante pequeno) | ⚠️ Divergência: Mastering The Mix (Tom Frampton) diz desligar o true peak em alguns casos; o consenso (Born Creative, AudioSpectra, Ian Shepherd) é manter −1,0 dBTP ligado — o risco é distorção audível após encode |
| **Loudness alta mas som pequeno** | Limiter fazendo todo o trabalho sozinho; falta de densidade harmônica e de controle de pico em estágios | Saturação antes do limiter (densidade = loudness que o limiter não paga); clipper raspando 1–3 dB antes do limiter; multibanda no grave estabilizando o sub | Na mix: loudness se constrói antes do limiter — mix limpa, com punch, aceita mais limiter sem soar pequena |

## Frequências de referência para diagnóstico (consenso das fontes)

Sub 20–60 Hz · baixo 60–250 Hz · lama 200–500 Hz · boxy 300–600/800 Hz · harshness 1,5–5 kHz · sibilância 5–10 kHz · ar 10 kHz+.

## Como usar esta tabela no Reborn

1. Ouve a demo RBS do começo ao fim e anota os sintomas (não abre nenhum plugin antes de ouvir).
2. Para cada sintoma, lê a linha: o bloco do master atenua, mas a correção definitiva está na mix — no Reborn, isso significa voltar ao strip da voz/máquina (`vozes/808-909.md`, `reborn-masterizacao` §3) ou ao sample (`reborn-criacao-mods-songs`).
3. Se o sintoma sobrevive à correção no canal, aí sim o bloco do master entra — com os valores da tabela, não com chute.
4. Depois de cada correção, volta ao passo 1: ouve de novo do começo. Correção que cria outro sintoma é correção errada.
