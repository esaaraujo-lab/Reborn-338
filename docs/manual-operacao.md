# Reborn 338 — Manual de Operação Completo

Manual completo de operação: standalone, Live PA, plugins VST3 e web.
Todo deploy com função nova ou alterada
atualiza este manual na mesma fase, nos dois repositórios (PT no dev, EN no
Open-Reborn-338), antes de reportar o deploy como pronto.

## 1. O que é
Continuação aberta do OpenRB-338 (pingw33n), reimplementação do ReBirth RB-338:
dois 303, 808, 909, fileira RBR 707/sampler, mixer, delay, distorção, PCF e
compressor. Motor bit-exato com o original com as funções novas inativas.

## 2. Máquinas e skins
- RBR 303-1/303-2: sequencer com accent/slide, cutoff/resonance/env-mod/decay/accent.
  Motor principal dos dois 303: DW-303, modelo de circuito do TB-303 de
  mo0kid (GPL-3.0, crédito no Sobre/About; `docs/dw303.md`). O motor
  ReBirth (2.0/Vintage pelo byte da música) continua selecionável em
  Options > "DW-303 Circuit Engine (303)" desmarcado, para renders de
  corpus/compatibilidade. A escolha é da sessão/estado do plugin, nunca
  gravada no .rbs — o ReBirth original abre o arquivo igual. Vale em
  standalone, web, Live PA, VST3 (rack e singles) e APK. Oversampling do
  circuito: 4x no macOS/Linux e no plugin/export; na saída em tempo
  real do Windows, na web e no Android o teto é 2x (metade do custo;
  no Windows o rack da release é compilado sem otimização e 4x
  estourava o callback). Na saída em tempo real
  (desktop/Live PA/Android/web) o oversampling desce sozinho sob carga
  sustentada (macOS/Linux 4x → 2x → 1x → motor ReBirth;
  Windows/Android/web 2x → 1x → ReBirth, no Android também com a tela
  apagada; na web quem mede cada quantum é o AudioWorklet, e aparelho
  fraco desce em vez de chiar/travadinhas em 2x para sempre), voltando
  um degrau ao dar Play — em vez de chiar/travar as
  outras máquinas ou sumir os 303 em dropouts. Render offline (bounce
  do plugin, export) não usa a guarda adaptativa e mantém 4x.
  **Circuit 303 SUB** (Options > "Circuit 303 SUB (303)", desligado por
  padrão; conceito do ORB-338X de lovkov-ops/Minikod, GPL-3.0): soma uma
  onda quadrada uma oitava abaixo da nota, antes do filtro, com fade de
  2 ms no gate (abertura do VCA anti-click) e o ENV MOD audível desde o
  início do knob. Vale nos dois 303 e nos módulos 303, em standalone,
  web, Live PA, VST3 (rack e singles) e APK; no render de linha de
  comando é `orb render --sub-303`. É escolha da sessão/estado do
  plugin, nunca gravada no .rbs — o arquivo abre igual no programa
  original, e desligado o som é idêntico ao DW-303 sem SUB. Não soma
  latência: a latência declarada do caminho 303 continua a do decimador
  (22,5 samples a 4x).
  Clicar numa tecla do piano do 303 toca a nota escrita (audition, como no
  ORB-338X): fora do pitch mode a qualquer momento, tocando ou não; no pitch
  mode só com a música parada. Vale em standalone, web, plugin e Live PA,
  com os knobs como estão; o pattern só muda na nota que o clique escreve.
- RBR 808/909: sequencer 16 steps, nível/pan por voz, accent, shuffle.
- RBR 707: sampler por lane (single = Reborn 707).
- Skins: Clássico (original, sem fileira 707); Clássico Modern e Moderno com
  303-1, 303-2, 808, 909 e 707 por último, abaixo do 909, FX/Mixer à direita.
  A 707 é idêntica nas duas skins modernas, steps criam beats. As fileiras
  303 são a face ORB (fork ORB-338X/Minikod): na Clássica Modern sobre a
  placa clássica, mesma cor de fundo; na Moderno larga, mantendo as cores
  da identidade Modern. Não há tema ORB avulso.
- Temas (View): Classic, Classic Modern, Modern e **Modern Grafite**
  direto no menu View (standalone/APK). Moderno é o creme (bege quente
  inteiro, bronze, vinho) padrão; Modern Grafite (grafite escovado,
  prata quente, âmbar) é a alternativa, os dois no rack inteiro; mesma
  geometria, 707 por último; na web, `?skin=modern` ou
  `?skin=grafite-premium` (`creme-premium` antigo cai no Moderno).
  Double-tap de foco só nas skins Modern/Modern Grafite: no Classic/
  Classic Modern ele avisa no status em vez de não fazer nada.
- Textura da mesa (View > Textura da mesa): Fina, Grossa, Escovada,
  Carbon, Pontos ou Limpa ao redor do rack, em todos os temas; escolha
  salva nas configurações. Conceito de Danubio (deenbee, GPL-3.0).
- Temas do Danubio (deenbee/OpenRB-F38, GPL-3.0): o Clássico antigo
  saiu; o Classic recebeu o estilo/paletas do Danubio e ficam três
  temas: Classic, Classic Modern e Modern (creme) nossos —
  geometria e
  controles idênticos em qualquer acabamento. O acabamento dele
  combina com os três temas (View): Tom do grão (Clássico, Roxo,
  Rosa, Marrom, Verde, Cinza, Preto, Personalizado com matiz 0–360°)
  nas placas, Borda de madeira (Original, Carvalho, Nogueira,
  Cerejeira, Ébano) nas laterais e Textura da mesa ao redor; escolhas
  salvas nas configurações (`grain_tone`/`grain_hue`/`wood_border`/
  `desk_texture`), fora do .rbs. Crédito no Sobre/About.
- Mensagens de status/erro são flutuantes: nunca movem a skin. Erro único em
  banner com Copiar/Fechar — clicar Copiar/Fechar consome o clique e não
  aciona o controle da skin embaixo do botão (fora dos botões, o clique
  atravessa). A pílula de status e o banner ficam contidos na tela:
  caminho/URL longo quebra no meio em vez de estourar pela direita.
- Help > About traz os links GitHub, Web e Manual (PT) — este manual só
  existe em português; a landing em inglês declara isso no botão.

## 3. Músicas, mods e compatibilidade
Abre `.rbs` 4.0–4.2 e 1.x; salva RBS 4.2 que o ReBirth original abre sem erro.
Extensões (`.rbse`/`.rbsx`, chunks sampler/RKIT/masterização) são ignoradas pelo
original. Mods `.rbm` trocam samples e arte por música. Catálogo: 11.508 músicas,
845 mods, rádio por estilo; mod que falha cai pra Standard e continua tocando.

## 4. Apps
**Descrição da versão bilíngue:** toda versão nova
de todo app (standalone, Live PA, web, plugin, APK) traz a descrição do que
mudou em português E inglês — no Sobre/About (os dois textos), na gaveta do
Live PA, no aviso de atualização (idioma do aparelho, `notes_pt`/`notes_en`
do manifest) e no changelog da release (título, intro e seções bilíngues).
Fonte única: `BUILD_NOTES_PT`/`BUILD_NOTES_EN` em `crates/orb-ui/src/about.rs`,
atualizada na mesma fase que este manual. **Idioma do aparelho (regra,
15/12):** português no aparelho → português; qualquer outro idioma → inglês,
em standalone, Live PA, web, APK e editor do plugin VST3 — uma detecção só
(`crates/orb-ui/src/locale.rs`: `navigator.language` na web,
`ORB_UI_LANGUAGE` no APK, variáveis de locale no Linux, locale do sistema
no Mac/Windows); o texto do idioma do aparelho vem primeiro no Sobre.
**Paridade:** toda função/correção vale, no
que couber, em standalone, web, Live PA, plugin e APK — mesma lista,
mesmo carregamento, mesmo rótulo; exceção só declarada (ex. web sem
MIDI, plugin sem Save).
### Standalone (macOS/Windows/Linux)
Rack completo, 3 skins, catálogo, MIDI Clock master/slave, Standard Mapping,
MIDI Learn, tocar ao vivo. É onde teclado e controladora conectam.
**Auto-update desktop (pacote completo, 18/12/2026):** ao abrir, a cada
6 h de sessão e 30 min depois de uma checagem que falhou na rede, confere
`update.json` na raiz do repo (raw do GitHub primeiro — índice de branch não pode vir do cache de até 12 h do jsDelivr —, jsDelivr de reserva, com retry);
havendo versão mais nova que a do build (`AAAA.MMDD.HHMM`), mostra o aviso
centrado "Atualização disponível" (PT/EN pelo idioma do aparelho).
"Depois" cala aquela versão na sessão (uma ainda mais nova avisa de novo).
"Baixar agora" baixa **dentro do app** o pacote universal completo da
plataforma — DMG universal no Mac, setup.exe universal no Windows
(x64+arm64, instala a build do PC), arquivo universal no Linux (os dois
AppImages, roda o da máquina) — para a pasta Downloads, com barra de
progresso (MB/total) e Cancelar, retry na mesma URL e conferência de
SHA-256 + tamanho do manifest antes de qualquer instalação: hash errado
apaga o arquivo e avisa; se o servidor enviar mais bytes que o tamanho
do manifest, o download aborta e apaga o parcial. Na hora de instalar,
o arquivo em Downloads é reconferido (tamanho + SHA-256): se mudou
desde o download, é apagado e nada é lançado. Manifest sem `sha256` nunca lança instalador
sozinho: o aviso explica e oferece abrir o download no navegador.
Baixado e conferido, instalar é outro clique: Windows roda o setup e
fecha o app, Linux dá chmod +x, roda o .sh (extrai e já abre a versão
nova) e fecha a antiga — nos dois, música com alterações não salvas
passa antes pelo Salvar / Descartar / Cancelar; no Live PA o clique pede
para voltar ao studio, onde esse fechamento acontece. Mac abre o DMG
baixado e o app fica aberto para arrastar. Nada baixa nem instala
sozinho; músicas e ajustes ficam. A fase de release regenera o manifest
com `scripts/update-manifest.sh v<versão>` (sha256/tamanho lidos da
release) e commita; sem release publicada, nenhum aviso aparece. Web não
tem aviso (é sempre a versão servida) e o plugin também não (quem
atualiza é o host/standalone).
**Windows:** o executável não precisa do Visual C++ Redistributable (CRT estático) e reserva 32 MiB de stack da thread principal; o áudio só abre depois que a janela é criada, então driver lento ou com erro mostra a janela e o aviso, em vez de fechar sem nada (correção de 18/12/2026, quando a build instalada e a portátil morriam com stack overflow antes de abrir e só o `--demo` abria). Erro de download da rádio também não fecha mais o app: vira aviso no banner e a rádio para de baixar aquela música.
**Randomizer 808/909 (editores de pattern):** nos editores da 808 e da 909
(Edit > 808/909 Pattern Editor, ou Ctrl/Cmd+E com a fileira focada), o botão
de dado no canto direito da linha superior abre o painel Randomizer. As
linhas destacadas (clique ou arrasto nos rótulos, AC incluso; ou o menu
Drums: None, All, Kick & Snare, Hats, Toms, Cymbal(s), Percussion) são as
que mudam. **Random** gera hits novos com a densidade original de cada
lane; **Groove** favorece as posições musicais do compasso; **Hits** e
**Accent** são a quantidade (50% = a distribuição original), e na 909
**High** e **Flam** repartem os hits entre altos e flam (nunca dois hats
no mesmo step). **Alter** embaralha os hits que a lane já tem, sem perder
nenhum. O pattern sorteado toca ao vivo só enquanto a janela e o painel
estão abertos: Salvar, Exportar e o estado do plugin guardam o pattern
original até o **Apply**, que grava o sorteado como uma edição só (um
Undo desfaz). **Reroll** sorteia de novo com os mesmos ajustes; fechar o
painel ou a janela volta ao original. Os ajustes de cada editor ficam
guardados (`randomizer_808`/`randomizer_909` nas configurações). Vale no
standalone, na web, no Live PA, no plugin (rack e singles 808/909) e no
APK, onde o editor abre.
### Live PA
Abre de dentro do Reborn: botão **Live PA** direto na barra superior
(File Edit View Mods Options Master Live PA Help) — interno, na mesma
janela/processo no desktop e na web (nunca um binário ao lado nem outra
página). Fora do APK Android (sanitização) e do editor do plugin. **← Reborn** na faixa superior volta ao
studio; os dois lados mantêm o estado e o lado que sai para e libera
áudio/MIDI.
Duas instâncias completas lado a lado (A/B), mesmo tempo/sync, tocar junto com
os patterns. Faixa superior fina em uma linha com gaveta recolhível (tempo, sync,
instância master, dispositivos), sem duplicar o painel. Sem modo DJ. No celular:
foco numa instância, troca A/B grande, pinch/drag, double-tap foca instrumento.
Web `/live/` toca as duas, sem MIDI. No painel MIDI, abaixo do scanner de
dispositivos conectados, a **Biblioteca de controladoras** lista todos os
mapas do índice no GitHub (206; raw primeiro por ser índice de branch, jsDelivr de reserva, retry e
cache em disco para offline) com busca por nome/fabricante/modelo e, em cada
linha, nome, nº de controles, confiança (verificado/comunidade/não
verificado), licença e crédito — a mesma lista e o mesmo carregamento da
janela Controladora do standalone. O auto-update desktop acima vale igual
no Live PA.
### Web
`/web/` com catálogo e rádio. O Modo Rádio troca para a próxima música no fim do loop mesmo com a janela do navegador em segundo plano ou inativa (um relógio de 1s dirige a troca sem depender do desenho da tela). Autosave no navegador (IndexedDB) restaura ao
recarregar; link `?song=`/`?mod=` e rádio vencem a restauração sem apagar o
trabalho. Arquivo > Salvar no GitHub: repo próprio com token pessoal (só no seu
navegador) ou contribuição via fork + PR com crédito e moderação.
### Plugins VST3
Rack completo + singles Reborn 303/808/909/707, cada single com motor
independente só da sua máquina (carregar faixa carrega só esse motor; visual
igual). Single recém-inserido, sem carregar música: o play do painel toca
só a máquina dele (template filtrado desde o nascimento). Single mostra só a
máquina, transporte compacto, placa com nome e status, Bar `--` sem host.
Um track por máquina no Ableton = singles. **Automação de knob:** arrastar
um knob ou fader do editor é um gesto só para o host (begin no toque, um
set por valor, end ao soltar), então os modos Touch/Latch gravam a curva
sem picos e sem voltar à automação antiga no meio do arrasto; enquanto a
mão segura, o valor da mão vence a automação que o host reproduz. Vale no
rack e nos singles, inclusive nas placas de efeito dedicadas. Enviar notas grava as notas da música
no DAW com o transporte do host tocando; export MIDI tipo 1 com automações CC.
**Latência reportada à DAW** (compensação automática, re-reportada ao ligar/
desligar): bloco 64 + decimador do DW-303 22,5 samples (só caminho 303,
declarado — bateria não é atrasada p/ acompanhar, skew interno 22,5/0,51ms;
single de bateria/sampler não declara) + limiter da masterização 65 quando
ligada + vinil do Master Rack 1024 quando uma música antiga (chunk MRCK) ou
automação `mr16` o liga (GUI não mostra mais). A 44,1kHz: 87 padrão, 152 com
masterização, 1111 com vinil, 1176 com ambos. A 48kHz: 129/200/1244/1315.
Saídas aux não passam pelo Master Rack/masterização: compensando pelo Mix,
um tap de bateria soa adiantado pela parte do master; o Mix é exato.
### CLI `orb`
render/info/to-json/from-json/mod, sem saída de áudio. O `orb render`
compõe a mesma cadeia do app a partir dos chunks da música: kit de
cada máquina (RKIT) tratado por voz, FX dedicado (RFXD) e a
masterização salva (MBUS/MRCK/MSTR/VSTR/BCSH) — o arquivo soa como
toca e como o export do app. `--raw` volta ao render cru do corpus
(mod GLOB único, sem tratamento nem master). `--master-preset NOME`
(hard-techno, techno, drum-and-bass, liquid-dnb etc.) declara um
preset de partida da família só para aquele render, anunciado no
terminal, sem alterar o arquivo da música. Limitação: kit que só
existe no pack publicado (sem `.rbm` local) o CLI não baixa — precisa
do `.rbm` no `--mod-dir` ou cai no Standard com `--standard-kit`.

## 5. Kits 707, 808 e 909
Barra de kit da 707: **240 kits** no GitHub, 24 estilos afinados sample a sample
pela roda de Camelot (nome traz a tonalidade, kick na tônica). Selecionar baixa
as 11 lanes com verificação SHA-256 e cache offline; kit novo no índice aparece
sozinho. LOAD SAMPLE e drag-drop por lane. ORG = mixer por lane, PANEL 1
tune/decay/flam, PANEL 2 last step/scale/shuffle, ALT = sample alternativo
(BD2/SD2/RS2/CP2) no step. 808/909 têm o mesmo sistema com kits dos mods:
salvar carrega o kit do mod salvo; abrir outra `.rbs` carrega pelo mod dela ou
Standard com aviso; trocar kit nunca deforma patterns, mix e efeitos.
O seletor de kit do 808/909 tem faixa própria acima da placa da máquina
(KIT 808/KIT 909, nome largo), alinhada à largura da placa da máquina, sem
cobrir knobs nem labels; o rótulo KIT 808/KIT 909 é gravado a laser na
madeira da faixa, em maiúsculas cursivas. A faixa usa a mesma madeira da borda do rack — a própria arte da
borda, sem veio novo (muda a madeira, ela acompanha), também no
acabamento padrão. As placas de Pattern e Mixer se estendem pela
faixa na mesma placa/cor de Pattern e Mixer (acompanha o tema), e Pattern,
MIX e efeitos descem alinhados com a máquina
em todas as skins e apps. No Classic, o display de steps do DELAY fica na
janela impressa da placa, legível sobre o rótulo STEP.
A lista de kits 808/909 é a mesma em todas as superfícies — standalone, webapp, APK, plugin rack, singles 808/909 e Live PA —
e mostra só os kits próprios (Black Tie, DnB, Hard Drum & Bass e
especiais), vindos do índice de kits — não da lista de mods. Os kits
da comunidade e os originais são mods: ficam na aba de mods, para
baixar quando quiser — só os mods próprios saem da lista de mods,
porque já estão como kits; todos os demais mods ficam nela. Mod do
GLOB fora da coleção não gera banner quando o RKIT resolve nas duas
máquinas (pack do índice ou mod local): banner só quando nem pack
nem mod resolvem a máquina (gate E-KIT-11). Uma
música que nomeia um deles continua
resolvendo — baixa só os samples sob demanda, guarda em cache para
abrir offline, e sem rede procura nos mods instalados antes de cair
para o Standard, com aviso na tela. Kit novo entra sozinho pelo
índice online do repositório de samples, sem atualizar o app.
Tocar no nome do kit ou na faixa de madeira abre a lista, igual ao botão
V. As setas prev/next, o nome e o V ficam centrados na faixa (como no
Classic), visíveis no celular em pé sem arrastar, com alvo de toque maior
que o desenho. Ao escolher, o nome muda na hora, o LCD mostra "…" depois
do nome enquanto o kit resolve/baixa e a pílula de status ("Carregando/
Baixando kit…", depois "Kit X masterizado/cru" ou o erro no banner) fica
na tela — soltar o dedo não apaga o aviso. Toque de dedo que desliza
poucos pixels sobre a seta/nome/V também conta como toque, e a escolha
aplica no mesmo toque: status, download (se ausente) e troca de som
começam na hora, mesmo com o transporte parado. Na lista aberta, arrastar
com o dedo rola os kits e soltar o dedo mantém a lista aberta na página
rolada (sem escolher nem fechar); um toque numa linha escolhe o kit, e
tocar fora fecha sem escolher.
Uma variante não
recifrada do mesmo nome nunca entra no lugar da recifrada. Escolher o
mesmo kit de novo tenta de novo (retry se a carga/download falhou).
Trocar de um kit já carregado para um ausente aplica o novo assim que o
download pousa, nas duas máquinas se as duas o escolheram; se o índice
da coleção falhar, a fila é liberada e escolher o kit de novo tenta
download outra vez, sem ficar preso esperando.
**Kit tratado por voz:** os mods jogáveis foram extraídos e medidos slot a
slot (814 kits no índice; comunidade/originais fora da lista); o índice
`drum-kits/index.json` do repositório de samples traz
ganho/passa-altas/drive por voz 808/909, e o seletor carrega o kit já
masterizado por voz (processado em memória; arquivo original intacto,
303 fora). Índice novo chega sozinho; offline vale o cache e, sem
cache nem rede, o índice embutido no programa (cópia do publicado) —
o kit tratado toca desde a primeira abertura e falha de rede nunca
vira banner de erro; a busca do índice novo repete em segundo plano
até pousar e substituir o embutido. Vale igual em todas as
versões — standalone, web, Live PA, plugin e APK: catálogo completo
carrega na abertura, kit ausente baixa em segundo plano e a carga
masterizada nunca trava a tela. Kit listado carrega de onde o catálogo
o achou — pasta Mods implícita (layout do DMG no Mac), `ORB_MOD_DIR`,
pasta configurada ou pasta de downloads — sem depender de download
quando o mod já está no computador.
**Pack de samples sem mod (18/12):** com o índice v2, cada slot do
kit também aponta o sample AIFF extraído, publicado sample a sample
no GitHub (`drum-kits/pack/<sha256>.aif`). Música cujo kit não está
instalado baixa só os samples da máquina que precisa, confere
tamanho/SHA-256 de cada um e guarda no cache
(`~/.cache/reborn-338/drum-kits/pack/`) — baixou uma vez, fica na
pasta e a próxima abertura é offline, sem baixar de novo e sem
precisar do arquivo `.rbm`. Vale em todas as versões: standalone/APK (seletor e abertura de
música, cache em disco), web (Cache API do navegador, sample a
sample, sem baixar o `.rbm` da coleção), Live PA (cache primeiro
também para o mod de reserva: o já baixado carrega direto, download
só se faltar) e VST (os AIFF crus do pack entram no estado do
projeto, como os bytes do mod — reabre offline). A 707 já funciona
assim: kits sample a sample do GitHub com cache (disco/Cache API),
baixou uma vez, fica.
**Prioridade do kit (20/12):** o pack baixado/cacheado vence
sempre, mesmo com o mod instalado no computador; só se o pack não
baixar (ou não existir) entra o kit do mod instalado, e sem nenhum
dos dois toca o Standard com aviso (o download do mod da coleção
continua como reserva antes de desistir). Vale na abertura da
música e na escolha na faixa do kit, em todas as versões; escolher
um mod inteiro pelo menu Mods continua tocando aquele mod.
Na web, abrir música da coleção cujo kit tem pack não lê o `.rbm`
da coleção (correção 21/12): o embutido toca enquanto o pack baixa
sample a sample, sem erro de mod não lido. A masterização por voz
já está assada nos samples dos mods e do pack; o índice embutido
offline guarda os nomes com tratamento zerado, para nunca reaplicar
e dobrar o tratamento sem rede.
Exportar com pack/kit ainda baixando ou falho para nomeando o kit:
nunca entrega Standard calado no lugar do kit escolhido.

## 6. Tocar ao vivo (MIDI)
Modos Song/Latch/Gate/Note; single nasce Note+omni, rack nasce Song.
Transpose segurando nota no canal da seção 303 (±24, latch opcional).
CCs de seção + aliases (71 resonance, 74 cutoff, 75 decay, 7 level, 10 pan),
canal remoto com Standard Mapping completo. Pitch bend, mod/aftertouch
atribuíveis, sustain segura gate. MIDI Learn com soft takeover, persistente,
precedência Learn > mapa > Standard. Biblioteca de **206 controladoras**:
standalone/Live reconhecem e baixam o mapa (SHA-256, cache offline); no plugin
a seleção é manual (VST3 não revela o dispositivo) e o mapa vai embutido no
estado; vale no rack e nos singles (o mapa ouve o canal da própria
controladora, e "focado" no single é a máquina dele). Scanner testa mapa controle a controle; gerador guiado cria mapa novo.
Teclados/pads/superfícies ganham o melhor patch Reborn (fileiras completas
das duas 303 primeiro); BCD3000/BCD2000 reconhecem direto no patch Reborn
completo (94 controles). Knob absoluto fora da posição do software usa
pickup escalonado: move na hora, proporcional, sem salto, e converge ao cruzar.
Botão de FX liga/desliga alternando a cada aperto (soltar não faz nada);
grade de pads numerada 0–31 seleciona o pattern direto pelo número
(0–7 dentro do banco atual, que o `pattern.bank` move).
No Windows a controladora física abre direto pelas portas reais do sistema,
sem instalar MIDI de terceiros: porta salva ausente/renomeada cai para todas
as portas reais no Windows, portas com o mesmo nome abrem todas (rótulo ` (2)`, ` (3)`),
e sem porta o app aguarda a conexão. Porta virtual só existe no Mac/Linux;
clock master no Windows usa uma saída real escolhida.

Downloads da coleção (música, mod, kit, preset) de commit fixo vão pelo
CDN jsDelivr primeiro, com o raw do GitHub de reserva; índices e arquivos de
branch (`main`: kits, presets, drum-kits, update) vão pelo raw primeiro, com
o jsDelivr de reserva — o CDN guarda branch por até 12 h e um índice velho
escondia kit recém-publicado (correção 21/12/2026). Duas tentativas em cada
com pausa curta quando a rede falha no meio ("network error"): um mod grande
como o INFERNALIZER.rbm (5,4 MB) não se perde por uma falha transitória, e o
erro só aparece depois de todas as tentativas. Os bytes sempre conferem com
o hash do índice, venham de onde vierem. Se der 404 em tudo, a coleção mudou
e recarregar a página resolve.

**Paridade em tudo, no que couber:** toda função, correção e janela igual em standalone, web,
Live PA, plugins VST3 e APK Android onde couber; correção numa é correção
em todas na mesma fase, com manual atualizado.

## 7. Masterização
Onde: menu **Master** na barra superior (ao lado de Options) >
**Abrir painel...** — janela centrada intitulada Master,
presets no topo em "Preset de masterização" (Barramento de masterização);
o submenu **Presets nossos (estilo)** vem primeiro e o **Presets do rack
(Danubio + famosos)** depois, aplicando sem abrir a janela — os dele mais
o cruzamento com os plugins famosos de masterização (conceitos estilo
Ozone/FabFilter/SSL-Waves/T-RackS/bx/LANDR, valores nossos, nada copiado).
**38 presets por estilo** calibrados medindo músicas/mods/kits: cadeia completa
(EQ → glue → multibanda → saturação → clip → imager → limiter true-peak), ganho
de entrada calibrado por estilo (a coleção crua já clipa), tetos club/streaming,
strips por máquina e por voz 808/909. Presets no índice ao vivo do GitHub —
preset novo entra sozinho. Preset escolhido salva dentro do `.rbs`; música
antiga abre igual, masterização desligada.
**Master Rack** (mesma janela Master, seção no topo; conceito de Danubio/deenbee,
GPL-3.0, adaptado): camada frontal Trim → Sub Clean → EQ 6 bandas
stereo/mid/side → largura/grave mono, antes do bitcrusher BCSH e do
barramento (saturação/comp/limiter/meter são os do barramento, sem duplicar).
Presets de fábrica dele (Console Glue, Acid Club Punch, 90s Warehouse Rave,
Wide & Loud, Clean & Transparent, Warm Analog Tape) e os conceitos de
suítes famosas são o eixo **caráter**; os nossos por estilo são o eixo
**gênero**; o rack frontal é o terceiro eixo. Os três são independentes e
simultâneos em qualquer ordem (18/12/2026): escolher caráter depois do
estilo preserva EQ/multibanda/clip/imager/tetos do estilo e sobrepõe só
cola+saturação do caráter (um limiter só, teto mais baixo manda); trocar
de estilo reaplica o caráter guardado no chunk MRCK sobre o novo estilo;
bypass do rack não apaga o estilo. Mexer no Master e salvar a música salva
tudo no `.rbs` (MRCK + MBUS + strips MSTR/VSTR + BCSH; o ReBirth original
ignora os chunks). Na carga, esses chunks e o preset online são
sanitizados na fronteira: valor NaN/extremo (música ou preset adulterado)
clampa na faixa do controle e nunca chega cru ao DSP; música sem os
chunks abre/salva byte-idêntica. Variantes Transparente/Quente/Alto derivam de cada
estilo embutido sem subir o teto do estilo (Transparente pode baixar). Presets de EQ (12) trocam só
a unidade. Strips têm presets nomeados: 12 para cada 303 (Limpa, Chicago
86, Acid Bite, Warehouse, Hard Acid, Dub/Deep, Liquid, Neuro, Trance/Psy,
Lo-Fi Fita, Sub Bass, Lead Cortante), por voz BD/SD/CP/chimbais da
808/909 e para a 707 inteira na janela Master, em "Canais das
máquinas"/"Canais das vozes" — aplicam no strip escolhido e salvam com a
música; os kits 808/909 já trazem mastering por sample e os kits 707 são
afinados por lane. Toms/pratos/lanes 707 ainda não têm strip próprio no
formato atual (presets de papel existem na biblioteca, sem seletor). Desligado =
som original bit a bit; ligado salva na música (chunk MRCK, original ignora).
No celular em vertical a janela Master abre centrada e inteira na
tela, sem deslocar nem cortar à esquerda (rótulos curtos dos sliders;
gate de render em retrato 360/412pt). Na janela, o rack é simples (16/12/2026: Vinil e traseira/patch saíram
da GUI — os presets por estilo já cobrem a masterização; os campos
seguem no chunk MRCK para músicas antigas, neutralizados ao abrir o
painel): EQ de 6 bandas editável banda a banda
(freq/ganho/Q/alvo stereo-mid-side, cortes), medidor de correlação e
export **WAV 24-bit** (menu de exportação; `orb render --wav24`).
Exportar áudio renderiza o que toca (desktop, APK e web): com um kit de
mod na 808 e outro na 909, o arquivo leva a metade de cada kit,
masterizada por voz — nunca um mod só nas duas máquinas —, com o nome
do arquivo da música (música do rádio e demo de mod também: o FLAC
sai com o nome do arquivo dela, e o Salvar continua pedindo onde
salvar) e sai com a
masterização escolhida (estilo + rack + caráter, strips de máquina/voz
e bitcrusher), nunca sem master. A janela de exportação já abre com o
nome automático da faixa (o nome da música com a extensão do formato —
trocar o formato troca a extensão; vale também para Exportar .rbs padrão
e Converter para MIDI no plugin). Durante a exportação, a linha de status
mostra a porcentagem de cada passo no desktop, no APK e na web —
"Exporting nome.flac ... N%" renderizando, "Encoding nome.flac ... N%"
codificando (o FLAC é o passo demorado) e "Writing nome.flac ... N%"
gravando o arquivo — flutuando sobre a skin, sem deslocá-la. No VST3, o bounce do DAW já renderiza
o motor ao vivo com os mesmos kits compostos e a mesma cadeia. No
VST3, 22 parâmetros do rack apensados após os 417 (ids `mr0..mr21`).
No **Live PA**, a gaveta do topo tem a textura da mesa e **1 Master Rack na
soma** das duas instâncias (preset de fábrica ou desligado; nativo — na web
o rack da soma ainda não soa).

## 8. Instalação
Releases: DMG universal macOS, instalador universal Windows, arquivo universal Linux + tarballs, plugins
junto. Assinatura ad-hoc/não notarizado: abrir mesmo assim na primeira vez.

## 9. Problemas conhecidos
707/sampler não enviam notas ao vivo/export ainda. Só VST3 (sem AU/AAX/LV2).
Editor do plugin pode falhar em hosts headless; reabrir no DAW recupera.

## 10. Créditos
OpenRB-338 de pingw33n (randomizer 808/909 com Groove e gesto único de
knob portados do upstream, GPL-3.0); continuação Black Tie. Desk texture e
Master Rack: conceito de Danubio (deenbee/OpenRB-338-F38). GPL-3.0-only.
ReBirth é marca da Reason Studios; sem afiliação com ela ou com a Roland.

## APK Android nativo (mobile, tela cheia)

APK nativo, sem WebView: motor Rust no celular (NativeActivity,
áudio AAudio, MIDI AMidi USB/Bluetooth), mesmo painel do standalone,
tela cheia imersiva com cutout nas duas orientações. O rack abre
preenchendo a tela toda (vertical ou horizontal) sem deformar: mesma
escala nos dois eixos, só o excedente é cortado e alcançado arrastando
a placa ou com dois dedos; pinça abre até o rack inteiro ou aproxima
mais, dois toques no fundo alternam tela cheia/rack inteiro, e girar
o celular reenquadra. Dois toques num módulo abrem o foco: em
horizontal o instrumento cobre a tela toda, sem menu por cima, com o
mesmo arrastar/pinça; voltar (gesto ou botão) ou dois toques saem do
foco. É o desenho do ReBirth de iPhone: interface escalável, dois
toques no aparelho para aproximar, pinça e arrastar com dois dedos. Pacote `lab.esaaraujo.reborn338`, arm64, Android 10+ (MIDI nativo libamidi).
Build no GitHub Actions (workflow `apk`, artefato
`reborn-338-apk-nativo`) ou local com `sh android/build-native-apk.sh`
(ver `android/README.md`). Instalação por sideload, permitindo
"apps desconhecidos"; instala por cima do APK híbrido antigo.
No seletor de arquivos, Places traz Songs/Mods (pastas do app) e
Downloads/Documents (pastas compartilhadas). Na primeira vez, toque em
"Permitir acesso às pastas" e conceda o acesso na tela do sistema para
navegar em Downloads/Documents; sem a concessão o seletor avisa em
português, sem erro cru. Subir da pasta do app vai direto à raiz
compartilhada — `Android/data` não é listável por nenhum app.
No celular em pé o seletor de arquivos põe os Places como botões acima
da lista em largura total (nada cortado, com ou sem teclado). O **LOAD
de sample da 707** abre esse mesmo seletor já em Downloads, só com
arquivos de áudio (wav/aiff/mp3/flac/ogg); escolher lê e decodifica
fora da tela e põe o sample na lane (limite 64 MiB por arquivo, erro
claro se não decodificar). Trocar kit 808/909 no APK resolve, carrega
e masteriza por voz fora da tela — o catálogo completo (814 kits)
chega com o índice da coleção mesmo com os mods padrão já instalados,
e o status diz "Carregando kit…" até o som trocar. O diálogo de
alterações não salvas segue o idioma do aparelho: **Salvar /
Descartar / Cancelar** em português, **Save / Discard / Cancel** em
inglês e em qualquer outro idioma. Todas as janelas secundárias
(coleção, Masterização, MIDI, baixar por estilo, editores, plugin)
ficam centradas e contidas na tela, em pé ou deitado, com ou sem
filtro de estilo: conteúdo largo quebra de linha, nunca empurra a
janela para fora cortando nomes.
**Auto-update:** ao abrir, a cada 6 h de sessão e 30 min depois de
uma checagem que falhou na rede, o APK confere `android/update.json`
(raw primeiro, jsDelivr de reserva); havendo versão nova, mostra
"Atualização disponível" e o botão abre o APK mais novo
(release `apk-latest`) para o instalador do sistema confirmar por
cima. Baixar o APK dentro do app e entregar o arquivo ao instalador
exige FileProvider + ACTION_VIEW com content URI no lado do APK
(pendência declarada 18/12/2026; o hook atual só abre URL). A
assinatura é sempre a mesma chave (secret no CI, nunca gerada de
novo), então atualiza sem desinstalar e sem perder músicas nem ajustes.


## Biblioteca RBS por estilos

File > Baixar músicas por estilo... lista os estilos do índice da coleção no GitHub e baixa as músicas .rbs marcadas para a pasta Songs, com verificação SHA-256. O índice e as músicas já baixadas ficam em cache: depois funciona offline e nada baixa de novo. Música ou mod novo na coleção entra no catálogo sozinho em até cerca de 15 minutos, sem atualizar o app; música nova numa pasta de estilo já lista naquele estilo. Fechar e reabrir o app baixa o índice novo.

File > Open from Collection... lista as faixas do GitHub como no webapp (busca e estilo), usando o índice em cache; clicar baixa só aquela faixa e o mod dela, também em cache. Na busca, um termo com `-` na frente exclui: `-method -meho` lista tudo menos esses artistas, e `acid -method` mantém as de acid sem eles. Com alterações não salvas, abrir da coleção pergunta **Salvar / Descartar / Cancelar** como o File > Open — nunca um erro mandando salvar antes: Salvar grava e depois abre a faixa escolhida, Descartar abre direto, Cancelar fica na música atual. Em pé no celular a janela cabe na tela: busca em largura total, estilo logo abaixo, linhas com título e estilo/pasta, e o teclado virtual sobe sem cobrir a busca (a janela recentra acima dele). O Modo Rádio usa o mesmo índice em cache e atualiza em segundo plano, sem baixar a lista toda vez. Escolha e download da próxima música rodam fora da tela (nada trava a interface), com o tempo decorrido e o limite de 60s na linha de status; rede lenta vira progresso, não congelamento.

## Servidor MCP — compor faixas com agente de IA

O `orb-mcp` é um servidor MCP (stdio) que deixa um agente de IA compor
faixas completas do Reborn 338: gerar patterns, montar o arranjo, ler
e gravar `.rbs` e consultar a biblioteca de produção (kits, stems MIDI
e skills de produção, só leitura). Funciona offline, sem rede e sem
chave de API: o gerador é local e semeado (mesma seed, mesma faixa).

Compilar: `cargo build --release -p orb-mcp`; o servidor é
`target/release/orb-mcp`. Registrar no cliente do agente como servidor
stdio, com `--dir PASTA` (pasta das músicas) e, para conectar a
biblioteca, as variáveis `REBORN_MCP_LIBRARY` (checkout do
reborn-338-samples) e `REBORN_MCP_SKILLS` (pasta das skills de
produção). Sem a biblioteca, compor continua funcionando.

Ferramentas: `get_guide` (guia de composição), `list_styles`,
`generate_pattern`, `alter_pattern`, `shift_pattern`, `create_track`
(faixa completa em `.rbs` + documento JSON), `list_library`,
`search_library`, `list_songs`, `read_song`, `write_song` e
`validate_song`. O arranjo gerado troca de pattern em frases
irregulares (3/5/7/11/13 compassos), dessincronizadas por máquina, com
os knobs das 303 se movendo de forma assimétrica a cada 1–3 compassos;
`create_track` e `validate_song` devolvem os compassos de troca
medidos de cada máquina. Gravar por cima de um arquivo existente só
com `overwrite=true`. Detalhes em `docs/mcp.md`.
