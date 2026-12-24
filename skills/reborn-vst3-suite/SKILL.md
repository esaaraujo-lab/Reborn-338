---
name: reborn-vst3-suite
description: "A suíte de 5 plugins VST3: o rack completo + um plugin por instrumento, todos num único instalador. Plano completo em ~/workspace/src/OpenRB-338/memory/vst-plugin-suite-plano.md (item 13 da fila). Estado: plano, nada implementado."
---

# Suíte de plugins VST3 — Reborn 338

A suíte de 5 plugins VST3: o rack completo + um plugin por instrumento, todos
num único instalador. Plano completo em
`~/workspace/src/OpenRB-338/memory/vst-plugin-suite-plano.md` (item 13 da
fila). **Estado: plano, nada implementado.**

## Os 5 produtos (um instalador)

| Plugin (bundle) | Class ID | O que lá está dentro |
|---|---|---|
| **Reborn 338 Rack** (`Reborn-338-Rack.vst3`) | o atual `EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6` | O rack completo: 2× 303, 808, 909, 3-M4T1C + módulos + Master |
| **Reborn 338 TB-303** (`Reborn-338-303.vst3`) | novo UUID | Uma 303 + Master |
| **Reborn 338 TR-808** (`Reborn-338-808.vst3`) | novo UUID | Uma 808 + Master |
| **Reborn 338 TR-909** (`Reborn-338-909.vst3`) | novo UUID | Uma 909 + Master |
| **Reborn 338 3-M4T1C** (`Reborn-338-3M4T1C.vst3`) | novo UUID | O sampler (11 lanes + AC, motor da 909) + Master |

- **Uma base de código:** o crate `orb-plugin` fica o rack completo; um crate
  novo `orb-plugin-single` com **uma feature Cargo por instrumento** (`303`,
  `808`, `909`, `sampler`) compila o mesmo crate num bundle diferente (nome +
  class ID + device + Master + editor filtrado). Cada plugin novo precisa do
  seu próprio class ID — nunca reutilizar o do rack completo.
- **Todos incluem o rack Master** (Master + Mixer do instrumento + PCF +
  Delay + Distortion + Compressor), os mesmos DSPs do `orb-engine`.
- **Racks dedicados INTERLIGADOS (o dono, 06/12/2026 12:32):** o rack dedicado
  de cada instrumento é o MESMO no rack completo e no plugin separado — lê-se
  do mesmo `.rbse` (`RACK` v2 / `RFXD`) — o som com FX é idêntico nos dois
  lados, e o FX viaja no ficheiro de estado do módulo e volta pelo Import.
  O Master continua a ser de cada plugin (não viaja — `Decide` D2).
- **Pré-requisito:** o caminho Studio no plugin (fundação 4 canais,
  branch `vst-plugin-4-canais`, QC APROVADO, não integrada) — hoje o motor
  do plugin NÃO tem Studio, por isso o rack dedicado, o sampler e o
  `drum_gain_db` são inalcançáveis no plugin.

## Carregar .rbs — pergunta qual 303 (decidido pelo dono, 06/12/2026)

- O módulo separado abre o mesmo `.rbs`/`.rbse` e assume só o seu instrumento
  (os 32 patterns dele, os controlos dele, o kit/mod dele, o rack dedicado
  dele; os outros são ignorados, **não apagados** — o guardar preserva byte a
  byte os chunks e as entradas do `RACK` que não são dele; teste S-4).
- **Se a song tem dois 303s e o módulo aberto é o TB-303, o plugin PERGUNTA
  qual carregar** ("esta song tem 303-1 e 303-2 — qual carregar?"), com o
  primeiro pré-selecionado. Abrindo um segundo plugin 303 e carregando o
  mesmo `.rbs` de novo, escolhe-se o segundo 303. O mesmo para 808 e 909
  quando o rack tem duas instâncias do kind. É UM tipo de plugin 303,
  instanciado duas vezes — não dois bundles 303 diferentes. Sem duas
  instâncias, carrega direto o único.
- "Guardar como" no separado escreve um `.rbse` com SÓ o seu instrumento —
  é o ficheiro de estado do módulo.

## Os fluxos MIDI

- **Fluxo A — botão "Converter para MIDI" (rack completo):** gera um ficheiro
  MIDI tipo 1 (uma track por instrumento + track `Master`) e inicia o
  arrastar do SO; soltar na DAW cria as tracks com os itens desenhados.
  **Com as automações (NOVO 06/12):** as notas percorrem o arranjo da song
  barra a barra (em pattern mode, o pattern selecionado) e cada track leva
  lanes de CC — os valores dos controlos da song no tick 0 + a performance
  gravada, se houver. O mapa de CCs é o do Standard Mapping
  (`docs/standard_midi_mapping.md`): CC 7 Master; 14–22 level/pan/delay;
  23–36 as 303s; 37–63 a 808; 65–82 a 909; CC 64 Instrument Selection;
  CC 120/123 reservados. Os CCs do FX dedicado e do Master FX não existem no
  mapa original — precisam de CCs novos (`Decide` D10).
- **Fluxo B — Import de um clique (separado):** com o `.rbs` carregado, um
  clique no botão Import gera o clip MIDI do pattern selecionado (`clip.rs`,
  tipo 0) e inicia o arrastar; o drop desenha o item na track.
- **Fluxo C — arrastar o instrumento do rack completo:** leva DOIS ficheiros
  (o `.mid` do instrumento + o `.rbse` de um só módulo, com patterns, kit
  por referência, FX dedicado e nível/pan); depois, um clique no Import do
  plugin separado nessa track repõe tudo. **Dois gestos, não um.**

## Honestidade técnica (não prometer o impossível)

- Um plugin VST3 **não cria tracks, não insere plugins, não escreve itens
  MIDI nas tracks da DAW**. O botão gera o ficheiro e inicia o arrastar; a
  criação das tracks é do host. O arrastar sozinho não configura o plugin da
  track de destino — é preciso o clique no Import.
- O `.rbs` **não tem lanes de automação por passo** — tem patterns + valores
  dos controlos (estáticos). "Automações completas" = valores da song como
  CCs + performance gravada, se houver. **A performance ao vivo só vira CC
  se existir um gravador de automação no plugin — não existe** (`Decide` D9:
  construir o gravador, ou exportar só os valores estáticos?).
- **As automações do host não se exportam:** as lanes que a DAW gravou dos
  119 parâmetros VST3 pertencem à DAW. O plugin exporta só o que ele sabe.
- Kits/mods **não viajam em MIDI** (só por referência INFO name + SHA-256 no
  `.rbse`, com fallback Standard + aviso). Os dados do pattern não são
  automatizáveis (não são parâmetros VST3).

## .rbm por instrumento

- Cada plugin separado carrega o seu `.rbm` (seletor de mod por instrumento);
  o rack completo carrega um por instrumento (`RKIT`/`RACK`). O seletor
  aceita QUALQUER `.rbm` válido (decisão do dono 03/12) — referência por
  INFO name + SHA-256, resolvido na pasta de mods do plugin (setting nova),
  fallback Standard + aviso visível se não estiver na máquina. Um mod em
  falta degrada para o Standard, nunca impede abrir.

## Instalador único

- **Windows:** NSIS (um componente por plugin, todos ligados por defeito) →
  `%COMMONPROGRAMFILES%\VST3`. **macOS:** `.pkg` com os 5 bundles + o
  standalone no `.dmg` (apaga o velho CLAP). **Linux:** AppImage só o
  standalone; os bundles instalam-se por cópia manual (`~/.vst3`).
- Validação: gate oficial `scripts/validate-plugin.sh` — Steinberg validator (SDK pinado) + pluginval nos 5 bundles; CI nível 5 (ubuntu/mac/windows), release nível 10+extensivo bloqueando o draft (item 11, 13/12/2026; detalhe em `reborn-vst-rust-docs`).
- Versão única para a suíte (`YYYY.MMDD.HHMM (<hash>)`).

## Fases (critério de aceite no plano)

0. Spike: um separado toca (feature `808`) — decide feature-gating ou 4 crates.
1. Os 4 separados + rack completo lado a lado, sem regressões.
2. Carregar `.rbs` nos separados + Import de um clique (teste S-4).
3. Arrastar o instrumento do rack completo (FX colado viaja).
4. O botão do MIDI completo (com automações — depende dos `Decide`s D9/D10).
5. O instalador único (NSIS + `.pkg` com os 5).
6. `.rbm` de ponta a ponta (pasta de mods + SHA + fallback).
7. Instrumentos futuros (+1 feature + 1 class ID + 1 entrada no instalador).

## Decides abertos (para o dono)

- **D9 — gravador de automação:** construir antes da Fase 4, ou o botão
  exporta só os valores estáticos? (Recomendação: Fase 4 com os estáticos +
  o gravador como Fase 4b.)
- **D10 — CCs do FX dedicado e do Master FX:** que CCs, sem colidir com o
  mapa original nem com 120/123? (Recomendação: faixa livre acima de 82,
  registar em `docs/midi.md` §5.)
- D1 (fonte do Import), D2 (o Master viaja?), D3 (dois gestos), D4 (nomes
  dos ficheiros), D6 (VSTi como separado — só depois do host T10) — no plano.
- **Decididos:** D7 (pergunta qual 303 — o dono 06/12/2026), D8 (referência
  por SHA; carrega qualquer `.rbm` — o dono 03/12/2026).

## Onde está cada coisa

- Plano: `~/workspace/src/OpenRB-338/memory/vst-plugin-suite-plano.md` (§§0–15).
- Fundação 4 canais: `memory/vst-4canais-plano.md` (branch `vst-plugin-4-canais`).
- Plugin atual: `crates/orb-plugin/` (`clip.rs`, `drag.rs`, `instance.rs`,
  `params.rs` — 119 parâmetros), `docs/plugin.md`, `docs/plugin_usage.md`.
- MIDI: `docs/midi.md`, `docs/standard_midi_mapping.md`, skill `reborn-midi`.
- Deploy/instaladores: skill `reborn-deploy` (`release.yml`, `package-*.sh`).

## Relacionadas

- `reborn-vst-rust-docs` — docs.
- `reborn-midi` — fluxos MIDI.
- `reborn-deploy` — bundle/validação.
- `reborn-plugins-opensource` — referências.

## Atualização 15/12/2026 22:13 — motor independente por single + Reborn 707

Ordem do dono: visual do VST mantém; cada single tem motor independente só
do seu instrumento (303/808/909/707); carregar uma faixa carrega só o motor
dela, não o Reborn completo; o single do sampler renomeia de **Reborn
3-M4T1C** para **Reborn 707** (mesmo class ID — projetos salvos acham).

Implementação (branch `vst-singles-motor-independente`): `Devices::single_with`
no orb-engine constrói só o device do canal escolhido (0/1 303, 2 808, 3 909;
707 = nenhum canal do frame, vozes no Studio), outros canais são placeholders
`Silent` nunca construídos; FX insert/send reais (cadeia dedicada+master do
single). `Player::with_call_frames_single`/`set_single` no orb-player (rack
inalterado nos outros apps); plugin liga via `single_engine_of` em
activate/view/build_song/reload. Single de módulo RACK mantém motor do rack
(o módulo vive lá) — declarado. Patterns das outras máquinas no documento
preservados (engine single não os detém). Nome novo em plugin-single, scripts
de bundle/instalador/pacote/validador, manual PT e docs/plugin.md; arte do
painel e nome interno do sampler não mudam.
