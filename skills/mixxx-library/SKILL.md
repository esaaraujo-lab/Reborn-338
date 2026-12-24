---
name: mixxx-library
description: "Como o Mixxx organiza a música — e como isso vira a biblioteca do Live PA. Fonte: Mixxx v2.5.6, manual cap. 4 (\"The Mixxx Library\") e cap. 12.8 (\"Auto DJ\"). Docs convertidos em ~/workspace/tools/pdf-to-md/converted/library.md e djing-with-mixxx.md. Regra: estudar o comportamento e reimplementar…"
---

# Mixxx — Biblioteca (crates, playlists, Auto DJ, rádio)

**Como o Mixxx organiza a música — e como isso vira a biblioteca do
Live PA.** Fonte: Mixxx v2.5.6, manual cap. 4 ("The Mixxx Library") e
cap. 12.8 ("Auto DJ"). Docs convertidos em
`~/workspace/tools/pdf-to-md/converted/library.md` e
`djing-with-mixxx.md`. Regra: estudar o comportamento e reimplementar
em Rust; **não copiar C++** (ver `mixxx`).

## A biblioteca (visão geral)

- **Sidebar:** Search, Tracks, Auto DJ, Playlists, Crates, Computer,
  Recordings, History, Analyze, External Libraries.
- **Track list:** ordenar por colunas (mover/esconder/redimensionar),
  clicar no cabeçalho inverte a ordem; dá para ordenar por várias tags
  de uma vez.
- **Carregar:** arrastar a faixa para o waveform/deck. **Editar:** nota
  (rating) e propriedades na própria lista.
- **Busca:** digitar para achar; operadores de busca para filtrar por
  tag específica.
- **Preview:** ouvir a faixa antes de carregar.
- **Analisar:** gerar dados Mixxx da faixa antes do show (BPM, key,
  beatgrid, waveform) — **não se aplica ao Reborn** (não há análise de
  arquivo; a "análise" do Live PA é o `WavePrecompute` no load).

## Crates vs playlists (a distinção que importa)

- **Crates — coleções NÃO ordenadas** (como caixas de discos). Não aceitam
  duplicata nem rearranjo. Servem para agrupar por gênero, favoritos ou
  "para tocar nesta festa" — a ordem se decide na hora, conforme a pista.
  Analogia: labels/tags (como no Gmail).
- **Playlists — listas ORDENADAS.** Servem para planejar um set e treinar
  as transições. A ordem é o conteúdo.
- **Criar:** botão direito no item da sidebar → Create New. Total de
  faixas e duração aparecem ao lado do nome.
- **Adicionar faixas:** arrastar da biblioteca para o nome na sidebar,
  ou menu de contexto da track list.
- **Menu de contexto:** Add to Auto DJ, Rename, Duplicate, Remove (a
  faixa continua na biblioteca), Lock/Unlock, Analyze entire,
  Import/Export (m3u, m3u8, pls, txt, csv), Export Track Files (copia
  os arquivos para USB — sem metadados Mixxx).
- **Crate como fonte do Auto DJ:** "Auto DJ Track Source" no menu da
  crate. Export to Engine DJ também existe para crates.

## Auto DJ — o DJ automático (referência do Auto Mix P6)

- **O que é:** fila especial (playlist com controles extras) que carrega
  faixas nos decks e mistura sozinha. Para dar um descanso ao DJ ou usar
  o Mixxx como player. **Não substitui o DJ humano:** não leva em conta
  volume, conteúdo de frequência nem ritmo.
- **Controles:** Enable (liga/desliga), Fade now (força a transição),
  Skip track, seletor de modo de transição, tempo de transição (negativo
  = pausa entre faixas), Shuffle, Add Random, Repeat (re-enfileira após
  tocar).
- **Fontes de faixas:** playlist do Auto DJ (manual), crates marcadas
  como fonte (sorteio aleatório — o Mixxx tenta pegar faixas ainda não
  tocadas; mínimo configurável em Preferences → Auto DJ), ou a biblioteca
  inteira se não houver fonte.
- **Exige decks opostos:** pelo menos um deck à esquerda e um à direita
  do crossfader (chaves de orientação ao lado do crossfader); deck
  centrado não é afetado. Ao ligar, usa os dois primeiros decks opostos
  que encontrar (padrão 1 e 2). Sem decks opostos, não inicia.
- **Ao desligar,** o crossfader fica na última posição.
- **Modos de mix:**
  - **Full Intro + Outro (padrão):** usa os cues de intro/outro; o tempo
    de crossfade é a duração da seção mais curta. Se o outro é mais longo
    que o intro, alinha o **fim** da intro com o **fim** do outro
    (começa a próxima durante o outro) — toca intro e outro inteiros.
    Soa bem com a maior variedade de faixas.
  - **Fade At Outro Start:** alinha o **início** da intro com o início
    do outro; se o outro é mais longo, corta o fim dele (evita queda de
    energia num outro longo, mas pode soar abrupto com intro curta).
  - **Full Track:** toca a faixa inteira; crossfade de N segundos
    configuráveis. **Skip Silence:** igual, mas corta o silêncio do
    início/fim (definido por −60 dBFS).
  - Com tempo de transição 0, vira um player normal.
- **Intro/outro cues:** ver `mixxx-djing` — seções definidas por dois
  pontos cada; limiar −60 dBFS.

## History e Recordings

- **History:** listas de faixas tocadas em sessões passadas.
- **Recordings:** mixes gravados (WAV/FLAC/Ogg), com arquivos cue;
  aparecem na biblioteca e podem ser arrastados para um deck.
  Ver `mixxx-djing` (gravação).

## O que NÃO se aplica ao Reborn

- **MusicBrainz:** fingerprint e busca de tags — não se aplica (as
  músicas `.rbs` não são arquivos de áudio com tags).
- **Bibliotecas externas:** iTunes, Traktor, Rhythmbox, Banshee,
  Rekordbox, Serato — não se aplica.
- **Formatos de arquivo:** FLAC/WAV/AIFF/MP3/M4A/Ogg/Opus — não se
  aplica; o Reborn usa `.rbs` (músicas) e `.rbm` (mods).

## Adaptação Reborn (biblioteca do Live PA)

- **A biblioteca é o catálogo online de `.rbs`/`.rbm`** (11.508 músicas,
  845 mods), não arquivos locais. LOAD por deck vem do catálogo.
- **Crates e playlists existem no Live PA** (`crates/orb-live-pa`,
  `library.rs`): seção de playlists com +A/+B/−/New playlist, seleção
  crate/playlist mutuamente exclusiva, tudo salvo via `Library::save`
  (nativo; **na web não persiste**, como o resto da biblioteca).
  Criação/edição de crates na UI é Decide (o arquivo carrega, nada o
  salva ainda).
- **Ordem por BPM (P1):** a biblioteca ordena por BPM; playlist mostra
  as músicas **em ordem de execução** ("a playlist É a ordem" — sem
  reordenar por BPM).
- **Rádio sem repetição (P1):** sorteio sem repetir até esgotar; fonte
  selecionável (Catalog / Style / Crate / Playlist). Estilo vem do
  catálogo por estilo v2 (USRI + nome do arquivo, sem fallback por BPM;
  sem estilo = "Sem Estilo").
- **Auto DJ = referência direta do Auto Mix P6:** intro/outro cues e
  transição Full Intro+Outro; o Auto Mix (P6) é fase separada — decks +
  crossfader + sync já dão a base. Decisão pendente do dono: lançar o
  P6 e de onde vem a próxima música.
- **Intro/outro automático em −60 dBFS** no Live PA (mesmo limiar do
  Mixxx).

## Relacionadas

- `mixxx` — master.
- `reborn-colecoes` — coleções do Reborn.
- `reborn-dj-live` — Live PA.
