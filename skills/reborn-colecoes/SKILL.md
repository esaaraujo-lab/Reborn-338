---
name: reborn-colecoes
description: "Os mods e o banco de músicas .rbs do repositório do dono linkados no sistema: o app lista e abre tudo sem copiar os arquivos em massa. Pedido do dono (06/12/2026 17:27): \"linkar os mods e o banco de RBS do meu repositório... os RBS listar todos no sistema exceto a pasta de 1999 da Steinberg;…"
---

# Coleções: mods e banco de RBS do dono — Reborn 338

Os mods e o banco de músicas `.rbs` do repositório do dono linkados no
sistema: o app lista e abre tudo sem copiar os arquivos em massa.
Pedido do dono (06/12/2026 17:27): "linkar os mods e o banco de RBS do
meu repositório... os RBS listar todos no sistema exceto a pasta de 1999
da Steinberg; as outras pode listar".

## Os repositórios e as contagens

- **Mods:** `esaaraujo-lab/rb-mods` — **395 `.rbm`**, pasta `mods/`.
- **Banco de RBS:** `esaaraujo-lab/rb-songs` — **6.496 `.rbs`**, pasta
  `songs/`. **Listados: 6.392 RBS + 395 mods.**
- **o produtor:** as 19 `.rbs` pessoais do dono no Drive vão para
  `songs/o produtor/` no rb-songs (com o push: **6.411 listadas**).
  **A o produtor deve ser a PRIMEIRA da escolha** (o dono, 06/12/2026
  18:31) — na lista de músicas/coleção SONGS, ela aparece em primeiro
  lugar, antes das outras pastas.

## Como ficam linkados (o mecanismo de sempre)

- `orb web-index` gera o `index.json` no deploy (Pages) e a página baixa
  **só o arquivo usado** de `raw.githubusercontent.com`, com o commit
  pinado. Nada de cópia em massa (clone raso de um commit, só em cache
  miss).
- Novo `--owner` no `orb web-index` (padrão `pingw33n`); o `pages.yml`
  agora clona os forks do dono e combina com `--owner esaaraujo-lab`;
  `clone-collection.sh` aceita o dono como 1º arg opcional.
- Docs: `docs/web.md` §8 e `docs/ui_spec.md`. Workflow: ver a skill
  `reborn-github-actions` (job `build` indexa `rb-songs`/`rb-mods`).

## A pasta excluída: 1999

- **Excluída: `songs/propellerheads.se/1999`** (104 arquivos) via novo
  `--exclude-dir` (repetível). A pasta não é percorrida e a corrida
  **falha se ela sumir**, então uma renomeação nunca volta a listar em
  silêncio.
- **Ressalva:** nada chamado "Steinberg" existe no Drive nem nos repos
  (0 paths com "steinberg" no rb-songs, 0 arquivos no Drive) — a pasta
  de 1999 é a única interpretação plausível; se o dono quis dizer
  outra, ele precisa apontar. `propellerheads.se/` tem as pastas por ano
  1999–2004, e só a de 1999 sai.

## o produtor — estado (06/12/2026 18:41)

- **19 de 19 VÁLIDOS** (CAT RB40) — baixados do Drive do zero
  (`~/workspace/rbs-o dono-fresh/`), nenhum recusado. **NO REPO:**
  commit `f79013b` (main `4dd959d..f79013b`, verificado via API: 19
  arquivos em `songs/o produtor/`, 767.538 bytes). Total `.rbs` 6.515,
  **listáveis 6.411** (1999 com 104 continua excluída).
- O commit/push tinha travado na verificação de risco de execução do
  ambiente (hooks/filtros do git) — liberado pelo aval DIRETO do dono
  ("Pode seguir nas duas", 06/12/2026 18:40, junto com o BCD3000-live).
  Detalhe: o clone não tinha identidade git — usou a local dos commits
  do Reborn (Z User).
- **Ordenação:** a o produtor tem que ser a PRIMEIRA da escolha, mas
  hoje seria a SEGUNDA pasta (`CaveysRebirthStuff` vem antes nas duas
  ordens — web-index por bytes e navegador por nome minúsculo). Mudança
  mínima identificada: `browser.rs:401` fixar "o produtor" em primeiro
  — frente lançada, pelo fluxo normal (branch, gates, revisor, QC,
  merge).

## MethodintheMad → o produtor — pendente (06/12/2026 18:57–18:58)

- Busca no rb-songs achou **19 arquivos "MethodintheMad\*" em 6
  pastas** (5 em `propellerheads.se/1999/12`, 6 em `2000/1`, 3 em
  `2000/4`, 2 em `2000/5`, 2 em `2000/6`, 1 em `2000/7`). Os 5 da
  pasta 1999 hoje estão **excluídos do índice** e apareceriam no app ao
  mover.
- o dono pediu: mover os 19 para a o produtor no repo **e** copiar os
  19 para a pasta dele no Google com as músicas dele (Drive
  `1Zuf2kVqnFKzHohWRQczHTpCvvnSbMpVR`, a mesma de onde vieram as 19
  o produtor), com os mesmos nomes da renomeação. As 5 da 1999 entram
  nos dois (18:58, "Cópia essas também").
- **Decisão de nomes DECIDIDA (o dono, 06/12/2026 18:59, "Black Tie -
  remix" + "Remove só o Remix"):** os 19 viram "Black Tie - \<sufixo\>"
  tirando o RMX do fim (ex.: FremdlingRMX → Fremdling, CarChaseRMX →
  CarChase; os demais sufixos iguais). Frente lançada: `git mv` dos 19
  para `songs/o produtor/` com os nomes novos + commit/push no
  rb-songs + cópia dos 19 (nomes novos) para a pasta dele no Drive.
  Contagens esperadas: repo continua 6.515 `.rbs`; 1999 fica com 99
  (104 − 5), listáveis 6.411 → 6.416; o produtor com 38 no repo e 38
  no Drive.
- **Remover as infos também (o dono, 06/12/2026 19:00):** além do
  rename, limpar os campos de informação dentro de cada `.rbs`
  (título, autor, comentários — ex. USRI), deixando vazios, com todo o
  resto byte-idêntico (patterns, TRAK, BPM, SMPL). Verificar após a
  limpeza que cada arquivo continua válido RB40 e sem título/autor, com
  BPM/patterns intactos; se não der para determinar onde fica a info
  com segurança, **parar e reportar sem adivinhar**. Os dois destinos
  recebem a versão limpa.

## Diagnóstico: `.rbs` rejeitado pelo app ("not an RB40 song")

Dois casos em 06/12/2026, mesmo erro — e nos dois o arquivo estava
**válido**:

| Arquivo | Tamanho | Verificado |
|---|---|---|
| `MethodintheMad-FremdlingRMX.rbs` | 24.186 bytes | CAT + RB40 + HEAD + "1997 Propellerhead"; 142 BPM, shuffle 44, song mode |
| `songs/mEHO-XENOVOLT.rbs` | 18.160 bytes | CAT + RB40 + HEAD + "1997 Propellerhead Software" |

- **Diagnóstico:** o arquivo está certo; o app **não recebeu esses
  bytes no offset 0** — outra cópia no celular ou build/cache. O erro
  é do que chegou ao app, não do arquivo.
- **Correção:** refresh da página e abrir de novo da coleção; se
  persistir, pedir o arquivo exato que ele está abrindo e inspecionar
  essa cópia.
- **Armadilha da ferramenta:** `tools/rbs.py` falha no chunk SMPL (não
  conhece o chunk do fork) — limitação da ferramenta, não do arquivo;
  o loader Rust (`crates/rbs/src/lib.rs`, `Song::parse`) trata o SMPL.

## Estado (06/12/2026)

- Branch `collections-o dono-repos`, commit `c42422d` (7 arquivos) →
  rebase `3233e8f` → **merge no main `2f8bd4d`** (fast-forward, 2
  commits). Gates: `cargo test -p orb-cli` 109/109 (inclui o novo
  `owner_and_excluded_dir`), clippy limpo, fmt pinado OK. QC **APROVADO**,
  revisor **MERGE, nenhum defeito**. Deploy Pages feito.
- **Verificação ao vivo CONCLUÍDA (06/12/2026 18:34, webapp main
  `2f8bd4d`) — os 3 checks passaram:** (1) SONGS carrega do repo do
  o dono (File > Open from Collection, `/rb-songs/songs`, `Altax.rbs`
  aberto com patterns na tela); (2) pasta 1999 NÃO aparece
  (`propellerheads.se` só tem 2000–2004); (3) mods aparecem e carregam
  (Use Collection marcado, DR-330 e Dr110 carregados; contador 395 não
  confirmável visualmente — lista rolável A a Y). **Item fechado.**

## Catálogo por estilo — frente lançada (o dono, 06/12/2026 19:03)

- o dono pediu: "Buscar ela toda a biblioteca de RBS do meu gh para
  mover tudo. Você também vai ler todos os RBS e vai catalogar por
  estilo". Frente lançada: ler os **6.515 `.rbs`** do clone local,
  extrair BPM/título/autor/máquinas, classificar por estilo, entregar
  `catalogo.md` + `catalogo.json` em
  `research_notes/rbs-catalogo-estilos/`.
- **Destino do "mover tudo" PENDENTE de resposta dele** (opções:
  o produtor no repo, pasta no Google, os dois) — mover os 6.515 para
  a o produtor achataria a estrutura de pastas do banco e mudaria o
  índice (a exclusão da 1999 ficaria sem efeito), por isso foi
  perguntado antes de executar.

## Skills relacionadas

- `reborn-criacao-mods-songs` para o guia prático de criar um mod harmonioso e a demo RBS dele, do zero à validação, e para onde ficam os mods e as demos do banco.

## Onde está cada coisa

- Código: `crates/orb-cli/src/webindex.rs` (`--owner`, `--exclude-dir`),
  `crates/orb-cli/src/main.rs`, `crates/orb-cli/tests/web_index.rs`,
  `scripts/clone-collection.sh`, `.github/workflows/pages.yml`.
- Repos: `esaaraujo-lab/rb-mods`, `esaaraujo-lab/rb-songs`.
- Drive do dono (banco pessoal): pasta `1Zuf2kVqnFKzHohWRQczHTpCvvnSbMpVR`
  (19 `.rbs` na raiz + renders + 2 subpastas) — toda chamada ao Drive
  precisa de `supportsAllDrives=true`.
