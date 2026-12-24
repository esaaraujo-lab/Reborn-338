---
name: reborn-kits-808-909
description: "Sistema de kits da 808 e da 909 (o dono, 14/12/2026): barra de kit igual à da 707 nas duas fileiras (nome/Camelot, lista, setas), kit = mod (metade do SampleSet por máquina, composto), catálogo Standard + mods locais/baixados/índice GitHub com download automático verificado e cache offline, persistência por máquina no chunk RKIT + GLOB referenciando mod p/ stock, abrir outra .rbs carrega pelo mod dela ou Standard sem herdar, ausente cai Standard com aviso, troca preserva patterns/mix/efeitos exatamente, paridade skins (Modern/Classic Modern/Classic)/Live PA/plugin/single, autosave incluso. Usar antes de mexer em kit/mod da 808/909, RKIT, barra de kit ou download de mod."
---

# reborn-kits-808-909 — Kits da 808 e da 909 (kit = mod, por máquina)

> Criada 14/12/2026 (ordens do dono 10:05–10:08). A 707 tem biblioteca
> própria (`reborn-707-kits-biblioteca`); a 808/909 usa **kits dos mods**:
> um mod é o kit completo de 46 samples (`reborn-samples`), e cada máquina
> toca a metade dele. Teoria Camelot = `reborn-teoria-musical` §10.

## 1. Modelo

- **Kit por máquina**: 808 e 909 independentes. `SampleSet::composed(a,b)`
  monta o set: IDs 1000–1024 (808) de `a`, 1025–1045 (909) de `b`.
  Mesmo kit nas duas = kit inteiro.
- **Identidade = nome INFO do mod** (nunca nome de arquivo), ou
  `Standard ReBirth` (kit embutido). Estado: `Panel::drum_kit[2]`
  (0=808, 1=909), `Document::kit_names[2]` + `Document::kits[2]`
  (arquivo resolvido; ausente = Standard tocando, nome mantido).
- **Barra igual à da 707** nas fileiras 808/909: `kit_prev`/`kit_name`
  (LCD)/`kit_next`/`kit_list`, lista overlay compartilhada
  (`paint_kit_rows`/`kit_rows_click`, geometria `kit_list_window_at`
  ancorada no LCD da máquina). Nas 3 skins (Modern, Classic Modern,
  Classic — a do Live PA; paridade ordenada 14/12, exceção ao congelamento
  da clássica só nesta barra). Single/plugin usam a mesma fileira focada.
- **Catálogo** (`crates/orb-ui/src/drum_kits.rs`, process-wide como o da
  707): Standard primeiro, depois mods conhecidos uma vez só, ordenados
  como o menu Mods — pasta Mods + baixados (`publish_local`, via
  `refresh_mods`), índice GitHub da coleção (`publish_index`, só
  recrypted, com estilo do catálogo), os 10 standard mods mesmo antes do
  índice, e o kit atual da música sempre (mesmo desconhecido).
  **Camelot**: só quando o nome do mod carrega o token (`8A`, `12B` —
  mods organizados por Camelot); rótulo = nome · Camelot · estilo quando
  conhecidos e fora do nome. Nunca inventar código/estilo.
- **Índice**: é o índice da coleção de mods (`mod_download`/radio), NÃO o
  `kits/index.json` da 707 — não sobrescrever o índice da frente de kits
  nova onda. Kit novo no índice aparece sem atualizar o programa.

## 2. Download automático + cache offline

- Escolher kit não instalado: standalone baixa em segundo plano
  (`download_mod`, SHA-256 do índice conferido, pasta Reborn de mods =
  cache offline); Standard toca aquela máquina meanwhile com aviso na
  linha de status; ao pousar, `adopt_mod_download` aplica só na(s)
  máquina(s) que esperam aquele nome. Web: mod da coleção é arquivo lazy,
  lido antes de aplicar (`Picked::DrumKit`). Live PA: app baixa pelo
  catálogo (`load_mod_kit`, cache em disco, offline usa cache) e aplica
  via `PerfMode::apply_drum_kit`. Plugin: sem download (só mods locais),
  como o menu Mods.
- **Só mods próprios/livres entram em kit publicado** (regra da biblioteca
  707 §7 vale aqui): nada de fábrica Ableton/Kontakt/BFD/Reason/Roland
  extraído p/ repo/índice. Mod de terceiro da coleção toca como mod
  (download do índice existente), não é republicado como kit nosso.

## 3. Persistência (salvar → fechar → reabrir, autosave incluso)

- Save grava **`RKIT`** com a atribuição por máquina
  (`document::compose_rkit`/`rkit_of`; ambas Standard = sem chunk, música
  antiga byte-idêntica) e o **GLOB** referencia um mod (o da 808, senão o
  da 909) p/ o ReBirth stock abrir a música num mod nomeado, sem erro
  (chunk desconhecido é ignorado lá; `Exportar .rbs padrão` tira o RKIT).
- Autosave web compõe a mesma `.rbs` — RKIT/SMPL vão junto; restaurar
  carrega os kits da música, baixando se preciso.
- 707: nome do kit + samples no `SMPL` (como antes, sem rede p/ reabrir).
- Plugin/single: estado guarda os dois mods embutidos (`kit` + `kit909`
  no JSON do estado, campo novo opcional — estado antigo carrega igual,
  kit único nas duas). Projeto reabre exato, offline.
- Live PA: instância guarda nomes + halves; recarregar mantém.

## 4. Abrir outra música (sem herdar)

- A música manda: `kit_names_of` = RKIT por máquina, senão GLOB nas duas,
  senão Standard. `settle`/`embed_refresh`/Live `load_kits` põem os nomes
  no painel e no documento — nunca o kit da música anterior.
- Mod ausente/não-recrypted/erro de download: **Standard naquela máquina
  + aviso visível** (causa na tela), nome mantido p/ aplicar quando baixar.
  A música nunca falha por causa do kit.

## 5. Preservação (gate)

Troca de kit/mod muda **só** o sample set enviado ao player
(`Link::set_mod`) e a atribuição (RKIT/GLOB). Patterns, knobs, mixer,
efeitos, tracks e blocos dos devices byte-idênticos antes/depois —
provado em `crates/orb-ui/tests/drum_kits.rs`
(`kit_change_preserves_patterns_mix_and_effects_exactly`), junto com
salvar-fechar-reabrir, não-herdar, fallback Standard e barra nas 3 skins.
Alinhado máquinas/apps/skins: mesma escolha, mesmo nome, mesmo som em
standalone/web/Live/plugin/single.

## 6. Onde mexer / QC

- Código: `drum_kits.rs` (catálogo), `model.rs` (`drum_kit`, press,
  `Event::DrumKit`), `menu.rs` (`apply_drum_kit(s)`, `samples_for`,
  `settle`), `document.rs` (`rkit_of`, `kit_names_of`, `compose_rkit`),
  `skin/svg.rs` + `panel_input.rs` (lista), layouts `assets/ui/*.tsv`,
  `mod_download.rs` (índice/download), Live `catalog.rs`/`performance.rs`,
  plugin `instance.rs` (`kit909`, `set_drum_kits`) + `editor.rs`.
- Gates: `scripts/qc.sh` (fmt nightly pinado, clippy, testes, corpus
  golden 4/4 — compatibilidade stock), screenshots das fileiras com a
  barra e a lista aberta, revisor independente contra a ordem original +
  QC (`qc-reborn-338` + `skill-master-desenvolvimento`) antes do merge.
  Um cargo por vez; VM saturada = esperar, nunca dois builds.
- Relacionadas: `reborn-707-kits-biblioteca`, `reborn-707-skin-sampler`,
  `reborn-samples`, `reborn-teoria-musical` §10, `plugin-tr-808`,
  `plugin-tr-909`, `reborn-erros-acertos`.

## 7. Demos/entregas nossas (21/12/2026)

Demo nossa com kit próprio: publicar antes o kit no índice drum-kits
(Especial … 808/909, listed, pack por sha256, treatment [0,0,0]),
`.rbs` com RKIT 808/909 kind 1 + GLOB = kit da 808. Nunca GLOB de
mod `.rbm` solto fora da coleção/índice (banner "mod não foi achado"
no APK — caso demo Chemical Brothers v2, corrigida 21/12). Regra
completa e gate em `producao-drums-808-909`.
Gate: `check-demo-kit.py` (skill `producao-drums-808-909` /
samples `Midi/tools/`) falha sem RKIT, com RKIT 808/909 trocado ou
GLOB fora do índice — rodar em toda demo nossa antes de entregar.
