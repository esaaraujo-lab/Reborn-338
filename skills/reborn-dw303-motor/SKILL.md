# DW-303 — motor principal das 303 (Reborn 338)

Decisão o dono 15–16/12/2026: DW-303 (mo0kid, GPL-3.0, modelo de
circuito do TB-303) é o motor principal dos dois 303 em todos os apps
(standalone, web, Live PA, VST3 rack+singles, APK — motor compartilhado
`orb-engine`). ReBirth (2.0/Vintage pelo byte da música) selecionável
p/ corpus/compatibilidade: Options > "DW-303 Circuit Engine (303)"
desmarcado; código `Devices::implemented_rebirth`/`Tb303::rebirth`.
Escolha é sessão/estado do plugin, nunca gravada no .rbs.

## Implementação
- Vendorado commit 55eff2a em `crates/orb-engine/src/dw303/`
  (osc/vcf/env/voice), cabeçalho GPL-3.0 em cada arquivo, crédito no
  About. Sem nome/arte do painel; sequenciador/editor/shells não copiados.
- Modificações marcadas: paths de módulo; decimador half-band elíptico
  do ravet-signal trocado por FIR Kaiser 63 taps local (sem dependência
  git; atraso ~23 amostras host a 44,1 kHz).
- Integração `tb303.rs`: nota pattern 0 = MIDI 36, voz DW 0 = MIDI 24,
  índice = semis+tune+12; slide da nota anterior = glide sem retrigger;
  knobs = bytes live como fração de painel (mod/aftertouch inclusos),
  bend no knob tuning, velocity contínua escala accent, ganho casado
  com nível ReBirth (medido: DW_GAIN 22,7). Circuito oversampled 4x.
- Corpus byte-exato intacto: testes de corpus usam
  `implemented_rebirth`. Doc do repo: `docs/dw303.md`.
- Prova API: `crates/orb-engine/tests/dw303_engine.rs` (default soa,
  nível <3 dB do ReBirth, accent/slide/rest/knobs finitos).

## Armadilhas
- `Devices::implemented` = DW. Render de corpus/golden novo tem que
  usar `implemented_rebirth`, senão reprova defeito inexistente.
- Toggle alcança os dois 303 do rack principal; módulos 303 extras do
  rack nascem DW (default) e não seguem o toggle — mesma limitação do
  Vintage hoje.
- CPU: circuito 4x por voz; medir em release antes de culpar o host.

Ver também: `ia-303-completa`, `ia-synth-303`, `qc-reborn-338`,
`reborn-erros-acertos`.

## Lição 16/12: crate própria sempre otimizada
Builds release Windows/standalone pinam opt-level 0/1 (OOM rustc) — DW sem otimizar travou validator pluginval >45min. Solução: crate `orb-dw303` separada + `[profile.release.package.orb-dw303] opt-level=3` no Cargo.toml raiz; orb-engine re-exporta `pub use orb_dw303 as dw303`. Nunca voltar DW para dentro de orb-engine. Cargo.lock precisa acompanhar crate nova (Pages --locked falha).

## Lição 18/12: guarda adaptativa é da saída realtime, não do engine
Desktop 4x estourou o callback do dono (outras máquinas chiando, 303s sem soar). A guarda `AdaptiveDw` só liga em `Output` realtime (standalone/Live/APK): teto 4x macOS/Linux, 2x Windows/web/Android aplicado ao ligar a guarda; deadline perdido desce em 2 chamadas, depois 1x e fallback ReBirth; Play tenta um passo acima. **Não** baixar o default do engine no Windows: vazaria para plugin/export/rádio, mudando timbre e latência declarada e quebrando determinismo — bounce/export seguem 4x. Knobs inalterados reenviados pelo host não reiniciam o smoothing (bit-exato; NaN mantém caminho antigo). Prova final continua sendo o PC do dono: 303s soando, demais máquinas sem chiar.

## Circuit 303 SUB (22/12/2026, branch feat/sub303-circuit)
Opção do ORB-338X (lovkov-ops/Minikod, GPL-3.0) reimplementada sem copiar
código (clone externo falhou checagem de risco de execução): quadrada
polyBLEP −1 oitava pré-VCF em `orb-dw303 voice.rs` (`Knobs.sub_level`,
0=off bit-exato), fade gate/VCA 2 ms anti-click, ENV MOD sqrt desde o
início do knob. Toggle Options > "Circuit 303 SUB (303)" off por padrão,
sessão/estado plugin, nunca .rbs; paridade standalone/web(wire 48)/Live
PA/VST3 rack+singles/APK via engine; CLI `orb render --sub-303`. Sem
latência nova (22,5 samples declarada inalterada). A/B medido: bin −1
oitava +37,4 dB (fund 130 Hz), sub −6 dB do fundamental.
