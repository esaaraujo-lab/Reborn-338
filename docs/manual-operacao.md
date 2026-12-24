# Reborn 338 — Manual de Operação Completo

Manual completo de operação: standalone, Live PA, plugins VST3 e web.
Regra permanente (Elton, 14/12/2026): todo deploy com função nova ou alterada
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
  standalone, web, Live PA, VST3 (rack e singles) e APK.
  Clicar numa tecla do piano do 303 toca a nota escrita (audition, como no
  ORB-338X): fora do pitch mode a qualquer momento, tocando ou não; no pitch
  mode só com a música parada. Vale em standalone, web, plugin e Live PA,
  com os knobs como estão; o pattern só muda na nota que o clique escreve.
- RBR 808/909: sequencer 16 steps, nível/pan por voz, accent, shuffle.
- RBR 707: sampler por lane (single = Reborn 3-M4T1C).
- Skins: Clássico (original, sem fileira 707); Clássico Modern e Moderno com
  303-1, 303-2, 808, 909 e 707 por último, abaixo do 909, FX/Mixer à direita.
  A 707 é idêntica nas duas skins modernas, steps criam beats. As fileiras
  303 são a face ORB (fork ORB-338X/Minikod): na Clássica Modern sobre a
  placa clássica, mesma cor de fundo; na Moderno larga, mantendo as cores
  da identidade Modern. Não há tema ORB avulso.
- Temas (View): Moderno é o creme (bege quente inteiro, bronze, vinho)
  padrão; Grafite premium (grafite escovado, prata quente, âmbar) é a
  alternativa, os dois no rack inteiro; mesma geometria, 707 por
  último; na web, `?skin=modern` ou `?skin=grafite-premium`
  (`creme-premium` antigo cai no Moderno).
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
  banner com Copiar/Fechar.

## 3. Músicas, mods e compatibilidade
Abre `.rbs` 4.0–4.2 e 1.x; salva RBS 4.2 que o ReBirth original abre sem erro.
Extensões (`.rbse`/`.rbsx`, chunks sampler/RKIT/masterização) são ignoradas pelo
original. Mods `.rbm` trocam samples e arte por música. Catálogo: 11.508 músicas,
845 mods, rádio por estilo; mod que falha cai pra Standard e continua tocando.

## 4. Apps
**Descrição da versão bilíngue (regra, Elton 15/12/2026):** toda versão nova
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
**Paridade (regra, Elton 15/12/2026):** toda função/correção vale, no
que couber, em standalone, web, Live PA, plugin e APK — mesma lista,
mesmo carregamento, mesmo rótulo; exceção só declarada (ex. web sem
MIDI, plugin sem Save).
### Standalone (macOS/Windows/Linux)
Rack completo, 3 skins, catálogo, MIDI Clock master/slave, Standard Mapping,
MIDI Learn, tocar ao vivo. É onde teclado e controladora conectam.
**Auto-update desktop:** ao abrir, confere `update.json` na raiz do repo
(jsDelivr, raw de reserva, com retry); havendo versão mais nova que a do
build (`AAAA.MMDD.HHMM`), mostra o aviso centrado "Atualização disponível"
(PT/EN pelo idioma do aparelho) e o botão abre o download do instalador da
plataforma — DMG no Mac, setup.exe no Windows, AppImage no Linux. Nada
instala sozinho; músicas e ajustes ficam. A fase de release regenera o
manifest com `scripts/update-manifest.sh v<versão>` e commita; sem release
publicada, nenhum aviso aparece. Web não tem aviso (é sempre a versão
servida) e o plugin também não (quem atualiza é o host/standalone).
### Live PA
Abre de dentro do Reborn: menu **Live PA > Abrir Live PA** na barra superior
— interno, na mesma janela/processo no desktop, Android e web (nunca um
binário ao lado nem outra página). **← Reborn** na faixa superior volta ao
studio; os dois lados mantêm o estado e o lado que sai para e libera
áudio/MIDI.
Duas instâncias completas lado a lado (A/B), mesmo tempo/sync, tocar junto com
os patterns. Faixa superior fina em uma linha com gaveta recolhível (tempo, sync,
instância master, dispositivos), sem duplicar o painel. Sem modo DJ. No celular:
foco numa instância, troca A/B grande, pinch/drag, double-tap foca instrumento.
Web `/live/` toca as duas, sem MIDI. No painel MIDI, abaixo do scanner de
dispositivos conectados, a **Biblioteca de controladoras** lista todos os
mapas do índice no GitHub (205; jsDelivr primeiro, raw de reserva, retry e
cache em disco para offline) com busca por nome/fabricante/modelo e, em cada
linha, nome, nº de controles, confiança (verificado/comunidade/não
verificado), licença e crédito — a mesma lista e o mesmo carregamento da
janela Controladora do standalone. O auto-update desktop acima vale igual
no Live PA.
### Web
`/web/` com catálogo e rádio. Autosave no navegador (IndexedDB) restaura ao
recarregar; link `?song=`/`?mod=` e rádio vencem a restauração sem apagar o
trabalho. Arquivo > Salvar no GitHub: repo próprio com token pessoal (só no seu
navegador) ou contribuição via fork + PR com crédito e moderação.
### Plugins VST3
Rack completo + singles 303/808/909/sampler, mesmo motor. Single mostra só a
máquina, transporte compacto, placa com nome e status, Bar `--` sem host.
Um track por máquina no Ableton = singles. Enviar notas grava as notas da música
no DAW com o transporte do host tocando; export MIDI tipo 1 com automações CC.
### CLI `orb`
render/info/to-json/from-json/mod, sem saída de áudio.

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
madeira da faixa, em maiúsculas cursivas. As setas e o botão de lista do
seletor têm as cores da própria máquina — tecla escura com seta creme no
808, tecla creme com seta escura no 909, filete laranja no pé — no mesmo
tamanho e alinhamento do display do kit. As placas de Pattern e Mixer se estendem pela
faixa com respiro na mesma placa/cor de Pattern e Mixer (acompanha o tema),
e Pattern, MIX e efeitos descem alinhados com a máquina
em todas as skins e apps. A faixa usa a mesma madeira da borda do rack — a própria arte da borda,
sem veio novo (muda a madeira, ela acompanha), também no acabamento padrão. Variante no menu
View > Faixa de madeira estendida: a madeira se estende sobre Pattern e
Mixer, com textos e troca de kit sob a máquina. No celular em pé a barra
de menus compacta para todos os menus caberem na largura. No Classic, o display de steps do DELAY fica na
janela impressa da placa, legível sobre o rótulo STEP.
A lista de kits 808/909 oferece só os kits autorais (Black Tie, DnB e
Hard Drum & Bass) do índice de kits publicado, além do Standard e do
kit atual da música; ela nasce do índice embutido no app e se atualiza
pelo índice online, sem precisar atualizar o aplicativo. Kits da
comunidade e originais não entram nessa lista: são mods, ficam na aba
de mods e baixam sob demanda quando a música os nomeia.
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
303 fora). Exportar áudio renderiza o que toca: com um kit de mod
na 808 e outro na 909, o arquivo leva a metade de cada kit,
masterizada por voz — nunca um mod só nas duas máquinas. Índice novo chega sozinho; offline vale o cache e, sem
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
Sem pack publicado ou com o download falhando, cai para o mod
local/baixado e depois para o Standard com aviso, como antes.
Exportar com pack/kit ainda baixando ou falho para nomeando o kit:
nunca entrega Standard calado no lugar do kit escolhido.

## 6. Tocar ao vivo (MIDI)
Modos Song/Latch/Gate/Note; single nasce Note+omni, rack nasce Song.
Transpose segurando nota no canal da seção 303 (±24, latch opcional).
CCs de seção + aliases (71 resonance, 74 cutoff, 75 decay, 7 level, 10 pan),
canal remoto com Standard Mapping completo. Pitch bend, mod/aftertouch
atribuíveis, sustain segura gate. MIDI Learn com soft takeover, persistente,
precedência Learn > mapa > Standard. Biblioteca de **205 controladoras**:
standalone/Live reconhecem e baixam o mapa (SHA-256, cache offline); no plugin
a seleção é manual (VST3 não revela o dispositivo) e o mapa vai embutido no
estado. Scanner testa mapa controle a controle; gerador guiado cria mapa novo.

Downloads da coleção (música, mod, kit, preset) vão pelo CDN
jsDelivr primeiro, com o raw do GitHub de reserva, duas tentativas em cada
com pausa curta quando a rede falha no meio ("network error"): um mod grande
como o INFERNALIZER.rbm (5,4 MB) não se perde por uma falha transitória, e o
erro só aparece depois de todas as tentativas. Os bytes sempre conferem com
o hash do índice, venham de onde vierem. Se der 404 em tudo, a coleção mudou
e recarregar a página resolve.

**Regra de ouro — paridade em tudo, todos, no que couber** (Elton,
15/12/2026): toda função, correção e janela igual em standalone, web,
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
Wide & Loud, Clean & Transparent, Warm Analog Tape) aplicam rack+barramento;
presets de EQ (12) trocam só a unidade. Somam aos 38 por
estilo: os dele são caráter, os nossos são gênero calibrado. Desligado =
som original bit a bit; ligado salva na música (chunk MRCK, original ignora).
No celular em vertical a janela Master abre centrada e inteira na
tela, sem deslocar nem cortar à esquerda (rótulos curtos dos sliders;
gate de render em retrato 360/412pt). Na janela, o rack é simples (16/12/2026: Vinil e traseira/patch saíram
da GUI — os presets por estilo já cobrem a masterização; os campos
seguem no chunk MRCK para músicas antigas, neutralizados ao abrir o
painel): EQ de 6 bandas editável banda a banda
(freq/ganho/Q/alvo stereo-mid-side, cortes), medidor de correlação e
export **WAV 24-bit** (menu de exportação; `orb render --wav24`). No
VST3, 22 parâmetros do rack apensados após os 417 (ids `mr0..mr21`).
No **Live PA**, a gaveta do topo tem a textura da mesa e **1 Master Rack na
soma** das duas instâncias (preset de fábrica ou desligado; nativo — na web
o rack da soma ainda não soa).

## 8. Instalação
Releases: DMG macOS, instalador Windows, tarballs/AppImages Linux, plugins
junto. Assinatura ad-hoc/não notarizado: abrir mesmo assim na primeira vez.

## 9. Problemas conhecidos
707/sampler não enviam notas ao vivo/export ainda. Só VST3 (sem AU/AAX/LV2).
Editor do plugin pode falhar em hosts headless; reabrir no DAW recupera.

## 10. Créditos
OpenRB-338 de pingw33n; continuação Black Tie (Elton Matic). Desk texture e
Master Rack: conceito de Danubio (deenbee/OpenRB-338-F38). GPL-3.0-only.
ReBirth é marca da Reason Studios; sem afiliação com ela ou com a Roland.

## APK Android nativo (mobile, tela cheia)

APK nativo, sem WebView: motor Rust no celular (NativeActivity,
áudio AAudio, MIDI AMidi USB/Bluetooth), mesmo painel do standalone,
tela cheia imersiva com cutout nas duas orientações. O rack abre
inteiro e centralizado, com todas as máquinas visíveis, sem deformar:
mesma escala nos dois eixos. Pinça aproxima mais, arrastar a placa ou
dois dedos move o corte, dois toques no fundo (fora dos módulos) ou na
barra de transporte fora dos botões alternam tela cheia/rack inteiro;
dois toques ou mais sobre play, stop, rewind ou fast forward só
ativam o botão, sem zoom. Girar o celular mantém o tipo de
enquadramento (tela cheia reenquadra, rack inteiro continua inteiro).
Alternar Classic/Modern no menu reenquadra a tela cheia para a altura
da nova skin, e os toques no menu não contam como dois toques no fundo. Ao soltar a pinça, a imagem
refina sozinha até a qualidade cheia do zoom (uma parte por vez, sem
travar nem estourar a memória). Dois toques na placa de um módulo
(espaços entre os controles, título, faixa do kit ou coluna MIX —
não num knob, botão ou step, que operam com o toque) abrem o foco: em
horizontal o instrumento cobre a tela toda, sem menu por cima, com o
mesmo arrastar/pinça; voltar (gesto ou botão) ou dois toques saem do
foco. É o desenho do ReBirth de iPhone: interface escalável, dois
toques no aparelho para aproximar, pinça e arrastar com dois dedos. Pacote `lab.esaaraujo.reborn338`, arm64, Android 10+ (MIDI nativo libamidi).
O som continua sem estalo com a tela desligada ou o app minimizado:
o APK segura um wake lock parcial e o foco de áudio enquanto está
aberto (gasta mais bateria com o app aberto; feche o app para parar). No Android o DW-303 e adaptativo: comeca em 2x e, se o callback de audio ficar sobrecarregado ou o Android atrasar/congelar o callback com a tela apagada ou o app minimizado, desce sozinho para 1x e, em ultimo caso, para o motor ReBirth ate o proximo Play tentar subir de novo -- em segundo plano toca limpo no nivel que o aparelho aguenta, sem precisar desmarcar o DW e as texturas refinam em tamanho cheio uma parte por vez em segundo plano, para nao travar nem estourar a memoria do celular; troca de rota de audio se recupera em silencio, sem aviso, quando o dispositivo padrao assume.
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
Exportar áudio/MIDI/.rbs padrão no APK abre o seletor já na pasta
compartilhada **Downloads**, onde o arquivo fica visível no gerenciador
de arquivos (a pasta Songs do app fica em `Android/data`, escondida);
sem a concessão de acesso o erro é mostrado, e o sucesso só é
anunciado com o arquivo gravado e conferido em disco. No celular em pé
os botões de formato (wav/wav 24-bit/flac/ogg) ficam em linha própria
abaixo do nome, sem empurrar a janela para fora da tela.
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
**Auto-update:** ao abrir, o APK confere `android/update.json`
(jsDelivr, raw de reserva); havendo versão nova, mostra
"Atualização disponível" e o botão baixa o APK mais novo
(release `apk-latest`) e instala por cima. A assinatura é sempre a
mesma chave (secret no CI, nunca gerada de novo), então atualiza
sem desinstalar e sem perder músicas nem ajustes.


## Biblioteca RBS por estilos

File > Baixar músicas por estilo... lista os estilos do índice da coleção no GitHub e baixa as músicas .rbs marcadas para a pasta Songs, com verificação SHA-256. O índice e as músicas já baixadas ficam em cache: depois funciona offline e nada baixa de novo.

File > Open from Collection... lista as faixas do GitHub como no webapp (busca e estilo), usando o índice em cache; clicar baixa só aquela faixa e o mod dela, também em cache. Com alterações não salvas, abrir da coleção pergunta **Salvar / Descartar / Cancelar** como o File > Open — nunca um erro mandando salvar antes: Salvar grava e depois abre a faixa escolhida, Descartar abre direto, Cancelar fica na música atual. Em pé no celular a janela cabe na tela: busca em largura total, estilo logo abaixo, linhas com título e estilo/pasta, e o teclado virtual sobe sem cobrir a busca (a janela recentra acima dele). O Modo Rádio usa o mesmo índice em cache e atualiza em segundo plano, sem baixar a lista toda vez. Escolha e download da próxima música rodam fora da tela (nada trava a interface), com o tempo decorrido e o limite de 60s na linha de status; rede lenta vira progresso, não congelamento.

## Editores e rack FX dedicado no celular

Os editores de pattern (303-1, 303-2, 808 e 909) cabem na tela em pé:
o cabeçalho quebra de linha, a grade encolhe e a janela nunca abre cortada
nem deslocada, mesmo com posição salva de uma tela maior. Todas as
janelas secundárias seguem a mesma regra: contidas na tela, conteúdo
largo quebra ou rola dentro da janela. A janela Sobre/About escala o
conteúdo inteiro para caber na largura (e altura) da tela do celular,
centrada, sem deslocar para a esquerda.

Adicionar um **rack FX dedicado** a uma máquina abre na hora a janela
**FX** dela (PCF, Delay, Dist e Comp só daquela máquina, antes do
Master), em qualquer skin — na clássica não há banda do rack no painel.
Com o rack criado, o menu da máquina (toque longo/botão direito na
fileira) ganha o botão **Open dedicated FX rack** para reabrir a janela.
Os sliders da janela são os mesmos controles da banda/MIX: em modo Song
com Record ligado, mover DIST e COMP grava a automação na música.
