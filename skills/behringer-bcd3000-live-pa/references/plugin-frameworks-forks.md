# Plugins: framework atual, alternativas (JUCE, Steinberg, CLAP) e forks

Pesquisa feita em 10/12/2026. Nenhum código foi alterado.

## 1. O que o Reborn-338 usa hoje

**Framework: nice-plug 0.4.2, VST3 apenas.**

- `crates/orb-plugin/Cargo.toml` e `crates/orb-plugin-single/Cargo.toml`:
  `nice-plug = 0.4.2` com as features `vst3` e `editor`, sem logger. O editor
  usa `nice-plug-egui 0.6.0` (wgpu) sobre `egui-baseview 0.9` — com um fork
  corrigido (o `[patch.crates-io]` do `Cargo.toml` raiz aponta
  `egui-baseview` para o fork `github.com/pingw33n/egui-baseview`, rev
  `e3db196`, e `raw-window-metal` para uma cópia vendada em `vendor/`).
- As bindings VST3 são o crate `vst3 0.3.0` (MIT ou Apache-2.0). Os testes
  de exportação (`tests/exports.rs`) carregam a biblioteca compilada como
  um host faria, via `vst3` + `libloading`.
- Licença do repositório: **GPL-3.0-only** (`Cargo.toml`, `LICENSE`).
- **Formatos gerados hoje: só VST3.** O `xtask` (`nice-plug-xtask 0.1.1`,
  `bundler.toml`) empacota `OpenRB-338.vst3` e os quatro plugins individuais
  (`Reborn 303`, `Reborn 808`, `Reborn 909` e o sampler), todos `.vst3`.
  Não há AU, AAX, LV2 nem CLAP no build atual.
- **O CLAP foi descartado por decisão do Elton em 22/11/2026 (task-278)**,
  documentado em `docs/plugin.md`: o wrapper CLAP do nice-plug da época
  dava a um `FloatParam` contínuo o intervalo CLAP 0..1 em vez do 0..127
  dos parâmetros, o que custou um fork remendado do nice-plug (tasks 275/276)
  e metade dos testes de bundle. A última versão com CLAP foi a
  `v2026.1118.0919`.
- O resto do projeto: standalone `OpenRB-338` e `live` em **eframe/egui 0.37**
  (com fallback OpenGL via `glow`), áudio por **cpal 0.18.2** (com ASIO no
  Windows x64 via `third_party/asiosdk`), MIDI por **midir 0.11**, web em
  wasm, e um host VST3 embutido (`crates/orb-vst3-host`, crate
  `vst3-host 0.11.2`) para o módulo VSTi.
- Detalhe que confunde: o crate **`clap` 4.6.7** que aparece em `orb-cli` e
  `orb-play` é o parser de linha de comando, e não tem nada a ver com o
  formato de plugin CLAP.

## 2. Comparação: JUCE, Steinberg VST3 SDK, nih-plug/nice-plug e CLAP

| | JUCE 9 | Steinberg VST3 SDK | nih-plug | nice-plug | CLAP (clack / clap-wrapper) |
|---|---|---|---|---|---|
| Linguagem | C++17 | C++ | Rust | Rust | C (headers) / Rust (clack) |
| Formatos | VST3, AUv2, AUv3, AAX, LV2, standalone, Unity | VST3 (só; AU/AAX exigem wrappers) | VST3, CLAP, standalone | VST3, CLAP, standalone | CLAP nativo; clap-wrapper gera VST3, AUv2, AUv3, AAX, standalone e WASM |
| GUI | Própria (Components; WebView desde a 8) | VSTGUI (opcional) | egui, iced, VIZIA | egui, iced, VIZIA | Nenhuma (traz a sua) |
| Licença | AGPLv3 ou comercial | **MIT desde o VST 3.8 (out/2025)** | ISC, mas as bindings VST3 são GPLv3 | **ISC** (bindings VST3 MIT/Apache-2.0) | MIT |
| Custo p/ closed-source | Grátis até US$ 20 mil/ano de receita; depois US$ 40 (Indie) a US$ 175 (Pro) por usuário/mês | Grátis | Grátis p/ CLAP; o build VST3 cai sob a GPLv3 | Grátis | Grátis |
| Maturidade (dez/2026) | JUCE 9 (21/07/2026), 9.0.4 (out/2026); 20+ anos | 15+ anos | **Em manutenção desde mai/2026** | 0.4.2 (14/09/2026), ainda experimental | CLAP 1.2.10 (jul/2026); clap-wrapper 0.17.0 (out/2026) |
| AU / AAX | Sim | Não (só via wrappers) | Não | Não | Sim, via clap-wrapper |

### JUCE 9

- **Prós:** o mais maduro e documentado, maior comunidade, cobre todos os
  formatos comerciais (AAX e AU, essenciais para Pro Tools e Logic), GUI
  completa, DSP, áudio, rede e mobile no mesmo framework.
- **Contras:** sem CLAP nativo (só por extensão de terceiros); licença
  comercial acima de US$ 20 mil/ano de receita, a menos que o projeto seja
  AGPLv3; reescrever o motor e a UI em C++ seria um trabalho enorme;
  binários grandes (4–15 MB) e compilação lenta.

### Steinberg VST3 SDK (direto, sem framework)

- **Prós:** o SDK oficial, o mais completo e mantido; desde o VST 3.8
  (outubro de 2025) a licença passou de proprietária/GPL dupla para
  **MIT puro**; binário pequeno (200–500 KB sem GUI).
- **Contras:** só VST3; sem framework de GUI (VSTGUI é opcional e cru);
  C++ e muito boilerplate; AU/AAX/LV2 exigiriam outros SDKs ou wrappers.
  Para este projeto, seria trocar um framework Rust maduro por código
  manual em C++ sem ganhar nenhum formato novo.

### nih-plug

- **Prós:** foi o framework Rust de referência — ergonomia excelente,
  `cargo xtask bundle`, plugins reais em produção.
- **Contras:** **em modo de manutenção desde maio de 2026**; as bindings
  VST3 são GPLv3; sem AU, AAX ou LV2. Não faz sentido começar nada novo
  nele hoje.

### nice-plug (o atual do projeto)

- **Prós:** o sucessor comunitário e ativo do nih-plug (Codeberg,
  RustAudio), **ISC**, bindings VST3 em MIT/Apache-2.0, VST3 + CLAP +
  standalone a partir do mesmo código Rust, `cargo xtask bundle`,
  egui/iced/VIZIA. É o caminho de menor atrito: o projeto já está nele e o
  motor já é Rust.
- **Contras:** versão 0.4.2 ainda experimental; sem AU, AAX ou LV2 — ou seja,
  **não cobre o Logic (AU) nem o Pro Tools (AAX)**; a comunidade é menor que
  a do JUCE e o suporte a macOS é menos testado (o próprio repo já carrega
  dois remendos por isso: o fork do `egui-baseview` e o `raw-window-metal`
  vendado). O CLAP foi descartado no projeto por um bug real do wrapper
  (intervalo 0..1 vs 0..127), então reativá-lo exige revalidar esse ponto
  no nice-plug 0.4.2 atual.

### CLAP em Rust (clack) e clap-wrapper

- **clack** (`https://github.com/prokopyl/clack`): wrappers Rust seguros e de
  baixo nível sobre a API C do CLAP. É base para construir, não um framework
  completo como o nih-plug.
- **clap-wrapper** (free-audio, MIT): pega um plugin CLAP e exporta como
  VST3, AUv2, AUv3, AAX, standalone ou WASM (0.17.0, out/2026). É o atalho
  mais barato para o Reborn-338 chegar ao Logic sem reescrever nada em C++.

### Outras opções

- **iPlug2** (C++17, licença tipo zlib, gratuito): VST3, AU, AAX, CLAP
  nativo e WAM, com IGraphics; comunidade menor que a do JUCE.
- **DPF — DISTRHO Plugin Framework** (ISC): leve, focado em Linux, VST2/3,
  LV2 e CLAP; AUs inacabados e sem AAX.
- **Sonore SDK** (C++17 header-only, Apache-2.0, 1.0.0 de outubro de 2026):
  promete CLAP, VST3, AUv2/AUv3, AAX, LV2, standalone, iOS e Android de um
  só código. **Ressalva:** a fonte que o coloca em primeiro lugar é o blog
  da própria empresa que o publica, o SDK tem só dois meses e não há adoção
  comprovada. Observar, não adotar agora.

## 3. Forks e projetos relacionados

### Forks diretos do Reborn-338

- **Nenhum.** Página do repositório consultada em 10/12/2026: **0 estrelas,
  0 forks**, criado em 29/11/2026, 965 commits, 3 releases, 5 tags. O próprio
  Reborn-338 é que é um fork renomeado do OpenRB-338 (o README diz:
  "rebranded fork of OpenRB-338 (by pingw33n)", com MIDI Clock e Standard
  Mapping adicionados por Black Tie).

### Forks diretos do OpenRB-ModLoader

- **Nenhum.** Página consultada em 10/12/2026: **0 estrelas, 0 forks**,
  criado em 08/12/2026, 22 commits, 1 release. O GitHub o marca como fork e
  o README diz que o DSP é uma cópia do `orb-engine` em
  `third_party/openrb-338` — ou seja, ele deriva do OpenRB-338.

### O projeto-mãe e seus forks

- **pingw33n/OpenRB-338** — o upstream de tudo. Reimplementação em Rust do
  ReBirth RB-338, bit a bit, GPL-3.0. Em 05/12/2026 tinha 491 estrelas e
  **49 forks**; a VST3 era o recurso mais pedido e já estava sendo feita em
  dois PRs externos e alguns forks.
  - https://github.com/pingw33n/OpenRB-338
- **smldms/Acid-Recall** — fork do OpenRB-338 com foco em performance: MIDI
  Learn por clique direito, MIDI Clock in/out, geradores de padrões, dois
  arpejadores e sampler integrado. É o fork mais próximo do que o Elton quer
  no Live PA (MIDI Learn e clock). Tem 3 forks.
  - https://github.com/smldms/Acid-Recall
- **deenbee/OpenRB-338** — fork empacotado como snap (OpenRB-F38) na Snap Store.
- **armin/openrb-338** — fork pessoal no Codeberg (atalho de randomizar
  padrão com Cmd/Ctrl+R, Makefile de build do app no macOS).

### Outros clones do ReBirth (outubro–novembro de 2026)

- **varyform/re-rebirth** — tributo no navegador (Web Audio, TypeScript),
  abre `.rbs` originais do ReBirth 2.0; MIT. 18 estrelas.
- **verytired/afterbirth** — groovebox ácida no navegador (Web Audio puro,
  TS + Vite), 2x303, 808, 909 e 606, com modelo de circuito do TR-808 a
  partir das Service Notes.
- **margeux.com/rb338** — emula o executável original no navegador.
- **AZARSOFT RB-338** — porte do motor real para WebAssembly, anunciado em
  30/11/2026.

## 4. Recomendação

**Não trocar de framework. Manter o nice-plug 0.4.2 no Reborn-338.**

1. **Ficar no nice-plug:** o motor, a UI (egui) e os testes já são Rust e já
   funcionam nele; migrar para JUCE ou para o VST3 SDK puro significaria
   reescrever o motor e a interface em C++ para ganhar, no máximo, AU/AAX.
2. **Reavaliar o CLAP, sem pressa:** o motivo do descarte (task-275/276,
   intervalo 0..1 vs 0..127) era do nice-plug da época do fork; no 0.4.2
   atual vale um teste pequeno — ligar a feature `clap`, rodar a suíte de
   testes de bundle e conferir se os parâmetros escalonados voltam com o
   intervalo 0..127.
3. **Para chegar ao Logic (AU), o caminho mais barato é o clap-wrapper:**
   escrever o plugin uma vez em CLAP (via nice-plug) e exportar AU/VST3/AAX
   com o wrapper. Alternativa que o Elton já tem em mãos: o
   **OpenRB-ModLoader já é um shell JUCE (VST3/AU/standalone)** que embrulha
   o `orb-engine` — se preferir não depender do clap-wrapper, o trabalho é
   extrair esse shell JUCE para um componente reutilizável, em vez de manter
   dois motores copiados (`third_party/openrb-338` no ModLoader vs. o
   workspace do Reborn-338), que vão divergir com o tempo.
4. **Não adotar o Sonore SDK agora:** é novo (out/2026), sem adoção
   comprovada. Reavaliar em 2027.
5. **Ordem sugerida:** (a) validar o CLAP no nice-plug 0.4.2; (b) testar o
   clap-wrapper para gerar o AU a partir do CLAP; (c) só se o wrapper falhar,
   unificar o shell JUCE do ModLoader como segunda saída de formato;
   (d) manter o VST3 via nice-plug como formato principal.

## 5. Fontes

- Repositório: `Cargo.toml`, `crates/orb-plugin/Cargo.toml`,
  `crates/orb-plugin-single/Cargo.toml`, `crates/orb-vst3-host/Cargo.toml`,
  `docs/plugin.md`, `bundler.toml`
- Reborn-338: https://github.com/esaaraujo-lab/Reborn-338
- OpenRB-ModLoader: https://github.com/esaaraujo-lab/OpenRB-ModLoader
- OpenRB-338 (upstream): https://github.com/pingw33n/OpenRB-338
- Comparativo de frameworks 2026: https://sonore.dev/blog/audio-plugin-frameworks-compared/
- Guia sem JUCE: https://github.com/taylorbrook/o-audio-vst-development/blob/HEAD/research/plugin-development-without-juce.md
- Plano de pesquisa de plugins de áudio 2026: https://github.com/hi-ogawa/journal/blob/HEAD/2026-01-10-audio-plugin-dev/plan.md
- nice-plug: https://codeberg.org/RustAudio/nice-plug
- Clack: https://github.com/prokopyl/clack
- Acid-Recall: https://github.com/smldms/Acid-Recall
- Re-Rebirth: https://github.com/varyform/re-rebirth
- Afterbirth: https://github.com/verytired/afterbirth
