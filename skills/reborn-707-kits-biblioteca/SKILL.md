---
name: reborn-707-kits-biblioteca
description: "Criada 13/12/2026 (ordem do dono 17:06: \"Tudo com skills\" — kits guiados/documentados por skills ramificadas). Documenta e guia TODO o sistema de kits entregue em 13/12/2026: análise sample a sample, montagem harmônica/Camelot, geração determinística, hospedagem/índice no GitHub, download/cache…"
---

# reborn-707-kits-biblioteca — Biblioteca de kits harmônicos da RBR 707

> Criada 13/12/2026 (ordem do dono 17:06: "Tudo com skills" — kits
> guiados/documentados por skills ramificadas). Documenta e guia TODO o
> sistema de kits entregue em 13/12/2026: análise sample a sample,
> montagem harmônica/Camelot, geração determinística, hospedagem/índice
> no GitHub, download/cache no app, kit novo sem atualizar o programa,
> licenças, validação/QC.
>
> **Teoria NÃO mora aqui:** Círculo de Quintas, roda de Camelot completa
> 1A–12B, relativos, ±1, salto +2, afinação kick/toms/baixo/303 e resumo
> por estilo = `reborn-teoria-musical` §10 (fonte única; esta skill só
> referencia). Caráter de cada estilo = `ia-estilos` + skills de estilo
> (`ia-techno`, `ia-hard-techno`, `ia-drum-and-bass`, …). A fileira/skin
> 707 e a troca de kit na UI = `reborn-707-skin-sampler`; o sampler
> 3-M4T1C e o kit padrão embutido = `reborn-sampler-kit`; harmonia dentro
> de mod (46 slots) = `reborn-samples`. Não duplicar nada disso aqui.

## 1. O que existe (estado 14/12/2026, onda 4)

- **240 kits harmônicos Camelot**: 32 estilos × 6 kits em quatro ondas
  + 48 kits de mod (24+24), roda coberta inteira — nas ondas de estilo
  cada chave A (menor) ×12, cada chave B (maior relativa) ×4 (menor
  predomina: techno/hard/DnB vivem lá); com os kits de mod: A ×14–18,
  B ×4. Onda 1:
  `techno`, `hard-techno`, `schranz`, `hardgroove`, `acid`, `house`,
  `electro`, `drum-and-bass`. Onda 2 (o dono 13/12 20:19, "monta mais
  kits com a skill de música"): `deep-house`, `tech-house`, `minimal`,
  `trance`, `breakbeat`, `jungle`, `industrial`, `hardcore` — caráter
  de `ia-estilos`/`ia-techno`/`ia-hard-techno`/`ia-drum-and-bass`.
  Onda 2 é planejada/gerada DEPOIS da onda 1: os 48 originais ficam
  byte-idênticos. Onda 3 (o dono 13/12 20:29, bibliotecas de samples
  no GitHub para os outros estilos): `trap`, `hip-hop`, `lo-fi`,
  `idm-glitch`, `dubstep`, `synthwave`, `latin-afro`, `acoustic-jazz`,
  de fontes CC0 auditadas arquivo a arquivo em
  `~/workspace/scratch-kits-gh/` — Boochi44/free-drum-samples (CC0 1.0
  no README; parte derivada do set TR-808 de Edward Loveall, CC0) e
  august-byrne/phazite-sounds (CC0 1.0 em LICENSE.txt, proveniência em
  pack/sources.json). Pool externo só é elegível para estilos da
  onda 3 (ondas 1–2 byte-idênticas, conferido por hash), loops/FX/
  piano fora, FLAC decodificado via ffmpeg (nenhum código externo
  executado), crédito/licença por lane no índice (231/720 lanes da
  onda 3 externas; resto pool autoral, BD sempre na raiz). Fontes
  royalty-free sem direito de republicar sample cru: rejeitadas. BD/BD2 sempre na raiz (filtro duro de pitch: só
  candidata dentro da janela de tuning de ±120 cents do alvo).
  Onda 4 (o dono 14/12 10:03–10:04, "mais kits 707, nova onda além dos
  144" + "reforçar DnB" + kits dos kits 808/909 dos mods): 8 subestilos
  ×6 — `neurofunk`, `liquid-dnb`, `jump-up`, `techstep` (caráter/BPM de
  `ia-drum-and-bass`), `dub-techno`, `psytrance`, `uk-garage`, `gabber`
  (pool CC0 elegível sem boost de caráter; 6/720 lanes externas, resto
  autoral) — + **48 kits de mod nomeados pelo mod de origem**:
  `mod-hard-techno` ×24 (Black Tie) e `mod-drum-and-bass` ×24 (DnB
  Black Tie), lanes = slots 808/909 do próprio mod extraídos do `.rbm`
  com `orb mod unpack` (cache em `scratch-kits-gh/mods-extracted/`),
  BD afinado na raiz/Camelot do kick do mod (DnB: BD = slot 909, que
  varia; o 808 fixo Ab1 vira BD2), demais lanes tonais só afinadas
  dentro de ±120 cents do alvo harmônico (identidade do mod preservada,
  nota real registrada). Seleção determinística: 2 por chave A da roda
  (hard 12/12 chaves; DnB 11/12 — sem kick Eb elegível, 1A ×4),
  confiança do BD primeiro, fonte de BD distinta, subestilo DnB
  espalhado. **Proveniência auditada nos manifestos de build dos mods**
  (`tools/mods-o dono-matic/staging/manifest.json` e
  `staging-dnb/manifest.json`, slot→sample): só mod com todos os slots
  mapeados da biblioteca autoral entra (153/200 hard e 176/250 DnB
  elegíveis após filtro de pitch do BD; slots de pack comercial —
  Zenhiser/Rafal Kulik nos mods DnB — excluem o mod; originais 1998
  nunca lidos). Ondas 1–3 byte-idênticas conferido por hash (0 lanes
  alteradas). Índice registra `origin_mod` no kit e `slot` por lane de
  mod (campos opcionais novos, formato v1 mantido).
- **Cada kit**: 11 lanes (BD SD LT MT HT RS CP CH OH CC RC) + alt
  BD2/SD2/RS2/CP2, AIFF puro 16-bit estéreo 44,1 kHz. Nome =
  estilo + Camelot + número (ex.: "Hard Techno 8A 01"); id =
  `<estilo>-<camelot minúsculo>-<nn>` (ex.: `techno-1a-01`). Kit de mod:
  nome = `<nome do mod> <Camelot>` (ex.: "DnB - Black Tie Liquid Break
  3A"); id = `mod-<slug do mod>-<camelot minúsculo>`.
- **Hospedagem**: repo `esaaraujo-lab/reborn-338-samples`, pasta `kits/`
  (um diretório por kit) + `kits/index.json` + `kits/analysis.json`.
  URL que o app lê em runtime:
  `https://raw.githubusercontent.com/esaaraujo-lab/reborn-338-samples/main/kits/index.json`
- **Gerador**: `tools/707-kits/build_library.py` no repo do Reborn
  (worktree `~/workspace/src/Reborn-338-707-kits`, branch
  `707-kits-biblioteca`). Determinístico: sem aleatoriedade em lugar
  nenhum; re-rodar reproduz os mesmos kits e índice (só o campo
  `generated` do índice muda).
- **App**: baixa o kit sozinho ao selecionar, com cache offline
  (frente em andamento em 13/12/2026 — o contrato é o §6; conferir o
  estado real no código antes de afirmar que está ligado).

## 2. Análise sample a sample (a base de tudo)

Pool de fontes (biblioteca própria do dono + CC0 da onda 3 — §7):
`~/workspace/src/reborn-338-samples/samples/hard-techno/one-shots`
(pool grande) + `samples/<estilo>/one-shots` (starter kits por estilo).
**2.573 fontes** analisadas após a onda 4 (1.853 após a onda 3; inclui 720 slots extraídos dos 48 mods, fonte `mod:<mod>/<slot>`).

Para cada candidata, por grupo de lane (toms LT/MT/HT compartilham o
grupo TOM): duração, RMS, pico, centroide espectral, razão de energia
grave e **pitch** — fundamental por **autocorrelação normalizada do
corpo/cauda** (ataque pulado, passa-baixas por lane: BD 400 Hz,
TOM 900, SD 700, RS 2200, CP 1400), nota mais próxima, desvio em cents
e **confiança** = pico da autocorrelação. Faixas de pitch por grupo
(BD 30–95 Hz, TOM 45–420, SD 90–420, RS 180–1300, CP 140–900) e janelas
de corpo/cauda estão em `PITCH_CFG` no gerador — mexer nelas exige subir
`PITCH_CFG_VERSION` (hoje 2), senão o cache mistura medições velhas.

- **Confiança mínima para declarar nota: 0,35** (`CONF_NOTE`). Abaixo
  disso a lane sai com `note/hz/cents/camelot = null` — nunca inventar
  nota. Hats/pratos (CH/OH/CC/RC) são inarmônicos por desenho: sempre
  `null` + `centroid_hz`.
- **Cache**: `kits/analysis.json` (formato `reborn-707-sample-analysis`
  v1, com `pitch_cfg_version` e `method` declarados), chaveado por
  fonte + sha256 + grupo. Re-rodar com cache é rápido e reproduzível;
  `--no-cache` força re-análise completa.
- Filtros de pool por nome (`POOL_RE`/`BAD_RE`): loop, reverse, bass,
  stab, vocal, fx etc. nunca entram como one-shot de lane.

## 3. Montagem harmônica / Camelot

Regras de compatibilidade e o porquê: `reborn-teoria-musical` §10.
Aqui só a aplicação mecânica no gerador:

- **Raiz do kit = tônica da chave Camelot** (8A = Lá menor, 8B = Dó
  maior; tabela completa na teoria §10). Raiz do BD na oitava do kick
  (Eb1=27 … D2=38). A atribuição chave→estilo é otimização inteira
  determinística (HiGHS via scipy): 6 chaves distintas por estilo,
  A×3/B×1 na roda, minimizando distância à raiz de kick preferida do
  estilo, com desempate determinístico.
- **Alvos por lane tonal** (relativos à raiz `r`, terça = 3 menor /
  4 maior): BD = `r`; toms alternam dois layouts por slot — compacto
  LT `r+12`, MT `r+12+terça`, HT `r+19`; aberto LT `r+12`, MT `r+19`,
  HT `r+24`; SD `r+24+terça`; RS `r+31`; CP `r+36`. Ou seja: mesma
  chave, ±1 na roda ou relativo — o kit soa harmônico com linha de 303
  naquela chave.
- **Escolha da sample**: score de estilo (duração/centroide ideais por
  lane + bônus/evitar por nome, ex.: hard-techno bônus
  `rumble|industrial|kortex`, evitar `schranz|hardstyle`) + score de
  pitch (proximidade ao alvo) − penalidade forte por fonte já usada
  (fonte única sempre que o pool permite; lane escassa — crash/ride —
  reusa com tuning/processamento distintos e `"reused": true` no
  índice, nunca escondido).
- **Tuning fino por resample**: desvio ≤ **120 cents** (`TUNE_MAX_CENTS`)
  é corrigido por resampling e registrado em `tune_cents`; além disso a
  candidata perde no score em vez de ser esticada. Resultado medido na
  entrega: re-medição pós-tuning **|cents| médio 5** (BD/toms).
- **Camelot por lane**: código cuja tônica é a nota da lane, variante
  A/B mais próxima na roda da chave do kit (mesmo número = relativo,
  ±1 = quinta). Lane sem nota declarada = `camelot: null`.
- **Processamento de saída**: corte por lane (duração máx. e pico-alvo
  em `LANE_CAP`: BD 0,80 s/−3 dBFS … CH 0,25 s/−10, CC 2,20 s/−7),
  AIFF puro escrito pelo gerador (FORM/COMM/SSND, sem chunk estranho).

## 4. Geração determinística (comandos)

Pré-requisitos: clone de `reborn-338-samples` em
`~/workspace/src/reborn-338-samples` (ou `--samples-repo PATH`), Python
com numpy + scipy. A partir da worktree do Reborn:

```bash
cd ~/workspace/src/Reborn-338-707-kits
python3 tools/707-kits/build_library.py --selftest       # pitch sintético + roda/plan (192 estilo A×12/B×4 + 48 mod)
python3 tools/707-kits/build_library.py --analyze-only   # só análise -> kits/analysis.json
python3 tools/707-kits/build_library.py                  # gera kits/ + kits/index.json + seção do README
python3 tools/707-kits/build_library.py --validate       # QC completo (§8)
python3 tools/707-kits/build_library.py --no-cache       # força re-análise (combinável)
```

- A geração também atualiza a seção `<!-- kits:start -->…<!-- kits:end -->`
  do README do repo de samples — não editar essa seção à mão.
- Determinismo é contrato: mesma entrada ⇒ mesmos bytes de kit e mesmo
  índice (exceto `generated`). Se uma mudança no gerador alterar kits
  existentes, isso é decisão consciente: regenerar, validar (§8) e
  registrar o porquê — nunca "drift" silencioso.

## 5. Índice hospedado (`kits/index.json`)

Formato **`reborn-707-kit-index` v1**: `{format, version, generated, kits[]}`.
Por kit: `id`, `name`, `style`, `bpm`, `camelot`, `root_note`, `root_hz`,
`note` (caráter + raiz + layout), `lanes{}` e `alt{}`. Por lane:
`file` (`kits/<id>/<LANE>.aif`), `sha256`, `size`, `note`, `hz`, `cents`,
`camelot`, `tune_cents`, `centroid_hz`, `confidence`, `source` (caminho
da fonte no repo), `credit`, `license` e `reused` quando aplicável.

- O índice é a **única fonte de verdade** para o app: kit que não está
  no índice não existe para o programa; arquivo sem entrada no índice é
  órfão.
- Mudança de formato = subir `version` e manter leitura da v1 no app
  (kits antigos em cache precisam continuar abrindo). Campo novo
  opcional pode entrar sem subir versão; campo removido/renomeado, não.

## 6. Download/cache no app (contrato)

Frente em andamento (13/12/2026); o desenho que o app implementa:

- Ao abrir a lista de kits, o app busca `kits/index.json` na URL raw do
  GitHub (§1) e lista estilo + Camelot + raiz — **sem deploy do
  programa** para kit novo aparecer.
- Ao **selecionar** um kit, baixa só os arquivos daquele kit
  (11 lanes + alt) e confere `sha256`/`size` do índice antes de tocar;
  divergência = descartar e baixar de novo, nunca tocar arquivo
  corrompido.
- **Cache offline**: kit baixado fica em disco e toca sem rede; índice
  em cache permite listar/selecionar offline o que já foi baixado.
  Sem rede e sem cache = lista vazia com aviso visível, nunca crash nem
  silêncio (causa na tela, regra geral do Reborn).
- Kit baixado entra na fileira 707 como kit nomeado (prev/next + lista,
  ver `reborn-707-skin-sampler`); o Alt por passo usa BD2/SD2/RS2/CP2.
  Persistência na música segue o sampler (chunk `SMPL` no `.rbse`,
  `reborn-sampler-kit`) — música salva não depende de rede para abrir.
- **Implementado 14/12/2026** (branch `707-alt-sample`, sobre a main
  com 48 kits; os 144 da branch de kits integram no coordenador):
  download/cache nativo e web aplicam os 4 alt (slots 11–14 do player),
  SMPL v5 guarda nome+lanes+alt, e música/autosave com kit nomeado
  incompleto restaura o kit inteiro ao abrir (download se preciso).
  Detalhe do Alt em `reborn-707-skin-sampler`.

## 7. Licenças (regra dura)

- **Só samples próprios/livres.** Pool = biblioteca do próprio o dono em
  `reborn-338-samples`. **Nunca** conteúdo de fábrica
  Ableton/Kontakt/BFD/Reason (nem Roland) entra em kit, índice ou repo
  público — vale também para sample "só de referência".
- Toda lane carrega `source` + `credit` + `license` no índice
  (hoje: "author sample library (o dono), via reborn-338-samples" /
  "author's own library; no factory library content"). Fonte nova de
  terceiro livre só entra com licença registrada nesses campos e
  crédito — sem licença conhecida, não entra.
- Sample gerada/derivada (stem de IA etc.) segue `ia-producao-musical`
  antes de virar fonte de kit.
- **Kit de mod (onda 4):** só mod próprio/livre com proveniência
  auditada slot a slot no manifesto de build — todos os slots mapeados
  da biblioteca autoral. Pack comercial dentro do mod (ex.: Zenhiser
  nos DnB Black Tie) exclui o mod inteiro do kit; originais 1998
  intocados, nunca fonte. Crédito/licença por lane registram mod+slot.

## 8. Validação / QC de kit

Gate obrigatório antes de publicar qualquer geração:

```bash
python3 tools/707-kits/build_library.py --selftest
python3 tools/707-kits/build_library.py --validate
```

`--validate` confere, com assert (falha = não publica): formato/versão
do índice; 11 lanes + 4 alt por kit; tônica Camelot == `root_note`;
sha256 e size de cada arquivo == índice; **nenhum arquivo de saída
duplicado** entre kits; e re-mede BD/toms pós-tuning (imprime n,
|cents| médio/p90/máx — referência da entrega: médio 5). Também imprime
contagem por estilo/Camelot/raiz, lanes reusadas e tuning aplicado
(médio/máx de |tune_cents| ≤ 120).

Checklist manual complementar:

- [ ] Roda completa: estilo A×12, B×4, 6 por estilo + 24+24 mod (saída do `--validate`; onda 4: 240 kits, 3.600 lanes, 362,4 MB, re-medição BD/toms |cents| médio 9).
- [ ] Nenhuma lane tonal com nota declarada abaixo de confiança 0,35;
      hats/pratos `null` + centroide.
- [ ] `reused` só onde o pool é escasso e sempre declarado.
- [ ] Nenhuma fonte de fábrica no `source` (§7); crédito/licença em
      todas as lanes.
- [ ] Ouvir pelo menos 1 kit por estilo alterado + conferir contra
      linha de 303 na chave do kit (teoria §10) antes de anunciar.
- [ ] App: selecionar kit novo baixa, confere hash, toca; desligar a
      rede e reabrir toca do cache (§6) — declarar não-testado o que
      não foi testado.

## 9. Adicionar kit novo sem atualizar o programa

O caminho normal é **regenerar**, não editar à mão:

1. Fonte nova entra no pool (`samples/<estilo>/one-shots` ou
   `samples/hard-techno/one-shots`) já conferida a licença (§7).
2. Estilo novo ou mais kits por estilo = ajustar `STYLES`/`KITS_PER_STYLE`
   no gerador mantendo a cobertura da roda (A×3/B×1 ou nova regra
   declarada) e o caráter ancorado na skill do estilo.
3. Rodar `--selftest`, geração e `--validate` (§4/§8).
4. Commit + push no repo `reborn-338-samples` (`kits/` + índice +
   `analysis.json` + README gerado). O app lê o índice em runtime:
   **kit novo aparece sem nova versão do programa** (§6).
5. Kit manual (fora do gerador) só se seguir o mesmo contrato: AIFF
   16-bit estéreo 44,1 kHz, 11+4 lanes, entrada completa no índice com
   análise real (nota/hz/cents/confiança medidos, nunca chutados),
   sha256/size corretos e `--validate` verde. Se não passa no
   validador, não publica.

## 10. Relação com as outras skills (mapa do ramo)

- `reborn-teoria-musical` §10 — Camelot/Círculo de Quintas, compatibilidade,
  afinação por estilo. **Ler antes** de mudar regra harmônica daqui.
- `ia-estilos`, `ia-techno`, `ia-hard-techno`, `ia-drum-and-bass` —
  caráter/BPM de cada estilo; o `STYLES` do gerador deriva daí.
- `reborn-707-skin-sampler` — fileira 707, kit prev/next + lista, Alt.
- `reborn-sampler-kit` — sampler 3-M4T1C, kit padrão embutido, `SMPL`.
- `reborn-samples` — harmonia dentro de mod (outro sistema; não confundir
  kit 707 com mod `.rbm`).
- `plugin-tr-707` — referência Roland (só análise; nada proprietário
  entra no kit/app).
- `reborn-erros-acertos` — lição Camelot/skills (9.x) e futuras lições
  de kit; registrar antes de reportar "pronto".
- Registrada em `skill-master-reborn` §6 e no `INDICE-SISTEMA.md`.
  Espelho Drive/GitHub segue a regra geral (AGENTS.md): skill nova ou
  alterada é espelhada; nome `reborn-*` cai no ramo `reborn/skills` do
  backup (regex do `split_gh_tree.sh`).

## Relacionadas

- `plugin-tr-707` — plugin 707.
- `reborn-707-skin-sampler` — RBR 707.
- `reborn-samples` — samples.
- `reborn-sampler-kit` — kit padrão.
