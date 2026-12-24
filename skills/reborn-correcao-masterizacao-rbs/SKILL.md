---
name: reborn-correcao-masterizacao-rbs
description: "Correção e masterização das músicas .rbs do dono (o produtor aka Black Tie): analisar como produtor do estilo alvo, corrigir falhas (303 muda, kits brigando na mix, efeitos fantasmas, platô, clipping), estrutura DJ ~7 min com intro/outro de mixagem, nome autoral completo sem site e sem mencionar correção, render por stems com os dois kits, masterizar medindo LUFS/true peak, entregar RBS+FLAC+MP3 e subir em rb-songs/songs/o produtor. Criada por ordem do dono (19/12/2026 23:49). Casos provados: Atomic Cannon (DJ Mix) e Black Tie (DJ Mix)."
---

# Correção e masterização das músicas .rbs do dono — Reborn 338

Procedimento completo para quando o dono manda uma música dele (`.rbs` e/ou FLAC exportado) e pede análise, correção e/ou masterização. Nasceu de dois casos reais na mesma noite (19/12/2026): **Atomic Cannon** (430 compassos, 143 BPM, 303s mudas, FLAC a +2,48 dBTP estourando → DJ Mix 272 compassos, 158 BPM, 6:53, −8,76 LUFS/TP −0,87, aprovada: "ficou perfeita, amei") e **Black Tie** (305 compassos, 140 BPM, 303s mudas → DJ Mix 264 compassos, **150 BPM por ordem dele**, 7:02, −9,02 LUFS/TP −0,77).

Não duplica as skills irmãs — usa cada uma no seu passo:
- `reborn-masterizacao` — presets/cadeias por estilo, LUFS/TP, tutoriais (o PORQUÊ da masterização).
- `ia-hard-techno` / `ia-techno` / `ia-drum-and-bass` / `ia-estilos` — BPM, papel de kick/baixo/303 por estilo.
- `reborn-teoria-musical` §10 — Camelot, centro tonal.
- `dj-dnb-psicologia-pista` — energia de pista, tensão, drops.
- `reborn-criacao-mods-songs` — mods/kits, slots, harmonia dentro do mod.
- `ia-303-completa` — notação e sequenciador da 303.

## Regras do dono (inegociáveis)

1. **Nome autoral completo em tudo**: arquivos e metadados `o produtor aka Black Tie - <Faixa> (DJ Mix)`; artist/composer/album_artist = `o produtor aka Black Tie`; copyright `(c) <ano> o produtor aka Black Tie. All rights reserved.`
2. **Nunca mencionar "corrigida"** nem qualquer marca de correção — no nome, no título interno, no texto, nos metadados. Só o **tipo** da faixa: `(DJ Mix)`.
3. **Sem site nas infos do RBS**: campos Mod web/ftp e Web page vazios (mods antigos trazem propellerheads/xoom — limpar sempre).
4. **Músicas de aproximadamente 7 minutos**, com **início e final para o DJ mixar**: intro longa só com bateria (32–48 compassos) e outro com strip progressivo terminando só no kick/hats (24–56 compassos).
5. **Entregar os arquivos aqui no chat** (RBS + FLAC; MP3 320k junto porque FLAC de ~60 MB pode barrar no celular — ele já relatou "não consigo baixar, só ouvir") **e subir o RBS** em `rb-songs/songs/o produtor/`.
6. BPM/estilo que ele nomear vencem a recomendação (Black Tie: análise recomendou 145–148, ele ordenou **150** — vale 150).
7. **Kits diferentes são de propósito — não mexer nos kits** (ordem dele, 19/12/2026 23:52: "Os kits diferentes são de propósito. Não mexer nos kits, só baixa o kit para você entender, e mexer para não brigar os sons entre eles"). Nunca trocar kit/mod, nunca apagar lane nem zerar voz (ex.: BD da 808) para resolver briga de sons. Baixar/ler os mods, medir cada kit (raiz, espectro por banda, nível, decay) e resolver **na mix**: nível de voz/canal, decay/tune, PCF/EQ separando bandas, headroom. Dois kicks de kits diferentes são camada intencional — um dono do sub, o outro corpo/clique em nível baixo.
8. **Duas versões para a pista** quando ele pedir: **DJ** (~7 min, intro/outro longos de mixagem) e **normal** (intro/outro curtos, miolo condensado), mesmo som/kits/masterização.
9. O ouvido dele exportando no app é a prova final. Render de prova é por stems com motor ReBirth; no app (DW-303 + masterização salva no .rbs) pode variar um pouco — declarar sempre.

## Passo 1 — Analisar como produtor (antes de corrigir)

Ferramenta: `orb` (standalone Linux em `~/workspace/standalone-linux/OpenRB-338-*/orb`; conferir versão mais nova instalada).

```
orb info <musica.rbs>                 # título, mod, BPM, loop, infos/site
orb to-json -o original.json <musica.rbs>
```

Do JSON, levantar com evidência (compasso, valor, pattern):
- **303s soam?** `enabled` nos song events dentro do loop + level do mixer > 0. Falha nº 1 dos dois casos: 303 desligada/fora do loop com fades de level caprichados = automação fantasma. Patterns B/C/D acid existentes e nunca usados são o material da correção — usar o dele antes de inventar.
- **Centro tonal/Camelot**: notas dos patterns 303 (A1 costuma ser pedal da tônica). Tune das 303 fora do centro (64) desafina tudo — voltar a 64.
- **Kits**: chunk RKIT = kit por máquina (808 de um mod, 909 de outro — **de propósito, manter sempre**). Baixar os mods e entender cada kit antes de mexer: renderizar o BD de cada um isolado (`orb render --mod <mod>`) e medir raiz dominante, energia por banda (20–60/60–120/120–250/250–1k), pico/RMS e decay. Caso Black Tie medido: 909 Rollers Bass = sub (81% da energia em 60–120 Hz, pico 0,163) × 808 Ragga Jungle Nova = corpo/clique (38% em 120–250 Hz, pico 0,046) — complementares, camada intencional; a briga era nível/decay, não os kits.
- **Efeitos fantasmas**: PCF com amount alto mas frequency/resonance 0 ou roteamento off; DIST amount 0; COMP off ou threshold 127; delay com send alto em máquina muda/bateria. Efeito que não se ouve não existe.
- **Energia/compassos**: pattern parado >32 compassos = platô; sem breakdown audível; loop cortando seco sem outro. Construção por camadas e fills de 1 compasso costumam estar certos — não mexer.
- **Clipping**: se ele mandar o FLAC, medir (`ffmpeg -af loudnorm=print_format=json`): LUFS integrado e true peak. TP > 0 = estourando (Atomic: −5,22 LUFS/+2,48 dBTP). Causa típica: levels 127/127, master alto, comp esmagando, dois kicks.
- **Infos**: copyright antigo, site no mod — limpar no passo 2.

Relatório curto: veredito, falhas por gravidade com evidência, melhorias propostas, o que já está certo. Se ele já mandou corrigir, não travar no relatório — corrigir e relatar junto.

## Passo 2 — Corrigir (editar o JSON, nunca o binário na mão)

Script Python sobre `original.json` (modelos provados: `~/workspace/black-tie-atomic-cannon-corrigida/corrigir.py`, `~/workspace/black-tie-dj/corrigir.py`):

1. **Global**: BPM do estilo/ordem dele; shuffle moderado (28–56 conforme groove); loop cobrindo a estrutura nova. Duração alvo ~7:00 → compassos ≈ 7×60×BPM/240 (150 BPM → 262; usar múltiplo de 8: 264 = 7:02; 158 BPM → 272 = 6:53).
2. **Kits intactos, mix separando as bandas**: nenhuma lane apagada, nenhuma voz zerada, nenhum kit trocado. Quem domina o sub (medido) fica dono do grave com decay controlado; o outro kick entra como camada de corpo/clique em nível de voz/canal mais baixo (Black Tie: 909 `bass_level=108`/decay 84/canal 88 × 808 `bass_level=96`/canal 78 + PCF bandpass na 808 cortando o sub dela). Se embolar, baixar nível/decay da camada — nunca apagar a voz.
3. **303-2 grave + 303-1 acid**: 303-2 no pattern pedal/grave dele (saw, cutoff ~58, resonance ~72); 303-1 nos patterns B/C/D dele (square, cutoff ~82, resonance ~94, accent ~94), girando a cada 8 compassos. Tune 64 nas duas. Se não houver material, compor na tônica/Camelot medido (303-2 offbeat grave, 303-1 acid com accent/slide — modelo Atomic Cannon).
4. **Estrutura DJ** em blocos de 8 compassos `(início, 909, 808, 303-2, 303-1)`, pattern ou `None`=off:
   intro DJ 48 (só 909; 808 percussão entra no 33) → groove 32 (303-2 entra, acid entra no meio) → drop 32–48 → breakdown 16 (sem kick dono, acid sozinha com delay, build de cutoff) → drop 32–48 → break 8–16 → drop final 32 → outro DJ 24–56 (strip progressivo, últimos 16 só 909). Nenhum pattern parado >32 compassos.
5. **Headroom antes da masterização**: levels 909 ~88, 808 ~78, 303-2 ~82, 303-1 ~76, master 92; vozes com hierarquia (nada em 127 sem motivo; bass_level da 909 ~108, tune/decay sem extremo). Mix cru alvo: ≈ −16 a −18 LUFS, TP ≈ −5 a −7 dB.
6. **Efeitos audíveis**: PCF roteado na 808 (amount ~56, resonance ~62) com automação de frequency/modo por seção; DIST amount 24–48 por seção (808 + 303-1); delay 3 steps, feedback ~44, send só nas 303 (46 acid / 16 grave), bateria 0; COMP no master como cola (amount ~55, threshold ~72). Automação de cutoff das 303 por seção (build no breakdown, abertura no drop).
7. **Infos limpas**: título interno `<Faixa> (DJ Mix)` (limite 40 chars), texto com style/BPM/Camelot/compassos/intro-outro/kits/copyright, `web_page=''`, `mod.www=''`, `mod.ftp=''`, copyright autoral. Nada de "corrigida", nada de site.
8. **Estado inicial completo no compasso 1**: evento de mixer (comp/pcf + canais), devices e effects inteiros — a música tem que soar certa desde o primeiro compasso sem depender de estado anterior.

## Passo 3 — Gerar o RBS preservando os chunks

```
orb from-json dj.json -o "<nome autoral>.rbs"
```

⚠️ **Armadilha provada**: o `from-json` **descarta os chunks RKIT/MBUS/MRCK** (kits por máquina e masterização salva). Transplantar do arquivo original: os chunks são IFF no fim do arquivo (tag 4 bytes + tamanho big-endian + dados, pad par); copiar RKIT/MBUS/MRCK do original, anexar ao novo e corrigir o tamanho do CAT inicial (offset 4, big-endian = tamanho total − 8). Conferir: `orb info` abre, chunks presentes, sem site, sem "corrigid" no binário. MBUS/MRCK antigos com EQ de grave exagerado (+2 dB @70 Hz sobre dois kicks) pioram o embolamento — com um kick dono e headroom, o preset salvo trabalha; se o preset for de outro estilo, declarar e deixar o ouvido dele decidir no app.

## Passo 4 — Render por stems + masterizar medindo

O `orb render` usa **um mod só**; com dois kits, renderizar stems e somar (é o que o export do app faz desde a correção dos dois kits — aqui é só a prova):

- stem-a: 909+303s audíveis, 808 level 0 → `orb render --mod <mod da 909>.rbm`
- stem-b: só 808 → `orb render --mod <mod da 808>.rbm`
- mods em `~/workspace/src/rb-mods/mods/` pelo nome INFO do RKIT.
- Somar sem normalizar: `ffmpeg -i a.wav -i b.wav -filter_complex amix=inputs=2:normalize=0`.
- Medir o mix cru (loudnorm JSON): LUFS/TP dentro do alvo do passo 2.5; se TP > −3, baixar levels no JSON e repetir — não "consertar no limiter".
- Masterizar para **≈ −8,5 a −9 LUFS, TP ≤ −0,7 dB** (referência aprovada dele): `loudnorm=I=-8.6:TP=-1.0:LRA=4:measured_...:linear=false`, `aresample=44100`, FLAC com metadados autorais completos + comment BPM/Camelot/intro-outro; MP3 320k do FLAC.
- Medir o FLAC final e declarar os números. Sem clipping é critério, não opinião.

## Passo 5 — Entregar e subir

1. Anexar no chat: **RBS + FLAC** (MP3 junto), nas duas versões se pedidas (DJ + normal). Nome autoral completo em todos; normal sem sufixo, DJ com `(DJ Mix)`.
2. Subir os RBS (DJ + normal): copiar para `~/workspace/src/rb-songs/songs/o produtor/`, commit + push, conferir SHA-256 local = remoto.
3. Relatório curto: o que mudou (BPM, compassos, duração, kick dono, 303s, efeitos, headroom), números LUFS/TP antes/depois, ressalva stems×app, prova final = ouvido dele.
4. Registrar o caso nesta skill se aparecer falha/armadilha nova (Regra de Ouro) e espelhar (Drive lote + GitHub privado; skill Reborn **nunca** no público mimi-skills).

## Análise do conjunto + masterização por voz (ordem do dono, 20/12/2026 00:12)

"A skill de Músicas do Reborn deve analisar a música em todo o conjunto" — nunca só o kit ou só um defeito. Toda revisão cobre, com medição: estrutura/compassos, BPM, centro tonal/Camelot, 303s (ligadas, patterns, tune), kits dos dois mods (raiz, espectro, nível), **cada voz dos dois kits**, efeitos (audíveis × fantasmas), mixer/headroom, masterização salva (MBUS/MRCK), infos/nome. Correção num eixo não pode quebrar outro (ex.: domar blip sem perder o peso do kick — conferir LUFS/TP do mix inteiro antes/depois).

**Masterização por voz medida** (caso Black Tie × Wrath Eruption, 20/12/2026 — "os blips do novo kit alguns estão bem altos"):
1. Renderizar **cada voz isolada** dos dois kits (pattern de 1 hit, canal/master 127, efeitos off, `orb render --mod <mod>`) e medir pico dB, RMS dB, centroide, bandas e decay. Modelo: `~/workspace/black-tie-blips/vozes.py`.
2. Cruzar com o uso real: hits por lane nos patterns usados e quantos são acentuados (`X` + lane `ac` cheia = blip ainda mais alto no drop). Voz não usada também entra na revisão (level são preventivo).
3. Hierarquia alvo (pico solo, canal 127): kick dono é a referência (≈ −7 dB); blips (clap/rim/toms/cowbell/ride) **abaixo** do kick, −13 a −20 dB; hats −14 a −16; camada do outro kit abaixo disso. Caso medido: 909 Wrath cp −1,9 dB (**+4,8 acima do kick**), rs −8,3, ht −10,5 com decay 127; 808 Ragga sd **0,0 dB solo (estourando)**, lt/mt/ht/cb altos.
4. Corrigir só em `*_level`/`*_decay` das vozes (devices + evento do compasso 1), kits/lanes/patterns intactos. Atenção: `hi_tom_decay` da 909 mexe forte na amplitude (127→72 derrubou o pico 14 dB) — recalibrar level+decay juntos e **re-medir a voz** depois.
5. Resultado do caso: cp 84→44 (−1,9→−13,1 dB), rs 84→56, ht 80/127→78/110, mt/lt 82/80→64, rc 74→58, hihat 72→66; 808 sd 82→58 (0,0→−4,7), lt 88→66, mt/ht 86/84→68, cb 66→54, cp 86→70; canal 909 88→92 devolveu o peso. Mix inteiro: −17,96 LUFS/TP −4,66 → **−17,93/TP −5,51** (mesma pressão, mais headroom, blips domados); FLAC −8,81 LUFS/TP −0,79.

## Checklist final (antes de dizer "pronto")

- [ ] BPM = ordem dele/estilo; duração ≈ 7 min; intro/outro DJ presentes
- [ ] 303s ligadas dentro do loop, patterns girando, tune 64, centro/Camelot declarado
- [ ] Kits originais intactos (nenhuma lane apagada/voz zerada); briga resolvida na mix com medição dos kits
- [ ] Efeitos audíveis e automatizados; nenhum amount/frequency fantasma
- [ ] Nenhum pattern parado >32 compassos; breakdown audível
- [ ] Mix cru com headroom medido; FLAC final LUFS/TP medidos, TP < 0
- [ ] RKIT/MBUS(/MRCK) transplantados e conferidos no binário
- [ ] Nome autoral completo; sem site; sem "corrigida"; só o tipo (DJ Mix)
- [ ] RBS+FLAC+MP3 entregues no chat; RBS subido em o produtor com SHA conferido
- [ ] Ressalva declarada: prova por stems, ouvido dele no app é o QC final

**Blip favorito dele (20/12/2026 00:17):** os blips do pattern **A3 da 909** (low tom nos steps 5 e 13, kit Wrath Eruption) ele gostou bastante e mandou manter por mais tempo. Na Black Tie, A3 dobrou: intro 9–24 e break 193–208 (16 compassos cada, 32 no total), sem mudar duração/drop — estender seção favorita trocando o pattern vizinho esparso (A2/A7), nunca cortando o drop nem o outro DJ. Ao domar blips altos, preservar os que ele aprova: domar nível, não apagar a ideia.
