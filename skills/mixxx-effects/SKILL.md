---
name: mixxx-effects
description: "O sistema de efeitos do Mixxx — e o que dele vale para o Live PA. Fonte: Mixxx v2.5.6, manual cap. 11 (\"Effects\") e página de features. Docs convertidos em ~/workspace/tools/pdf-to-md/converted/effects.md. Regra: estudar o comportamento e reimplementar em Rust; não copiar C++ (ver mixxx)."
---

# Mixxx — Efeitos (FX units, EQ, filter, medidores, loudness)

**O sistema de efeitos do Mixxx — e o que dele vale para o Live PA.**
Fonte: Mixxx v2.5.6, manual cap. 11 ("Effects") e página de features.
Docs convertidos em `~/workspace/tools/pdf-to-md/converted/effects.md`.
Regra: estudar o comportamento e reimplementar em Rust; **não copiar
C++** (ver `mixxx`).

## Effect units (unidades de efeito)

- **4 effect units** (2 visíveis por padrão; as outras 2 por ajuste de
  skin). Cada unit carrega **até 3 efeitos em cadeia, em série** — a
  ordem muda o som.
- **Roteamento:** cada unit pode processar decks, microfones, entradas
  aux, o mix principal, o mix PFL (fone) e os buses esquerdo/meio/direito
  do crossfader. Um deck pode ir para várias units; várias units podem
  encadear (mais de 3 efeitos por vez).
- **Mix knob:** mistura dry (entrada) e wet (saída do último efeito).
  Dois modos:
  - **Dry/Wet (padrão):** o knob faz crossfade dry ↔ wet; totalmente à
    esquerda, nada da unit; totalmente à direita, só o efeito.
  - **Dry+Wet:** o dry fica sempre em volume cheio; o knob soma o wet.
    Útil com filter/EQ antes do Echo: tira o grave do eco sem tirar do
    sinal direto.
- **Ordem do processamento:** efeitos vêm **depois** dos faders dos
  decks e do crossfader — Echo e Reverb continuam soando depois que a
  entrada é cortada. E podem ser ouvidos no fone mesmo processados
  pós-fader.
- **EQ/filter e fase:** equalizador e filter criam phase shift; com o
  mix no meio e um desses efeitos ligado, há **comb filtering**
  (indesejado).

## Parâmetros e metaknobs

- Cada efeito tem seus parâmetros (escondidos por padrão). Um único
  **metaknob** por efeito controla vários parâmetros de uma vez.
- **Modos de link do metaknob** (botão sob o nome do parâmetro):
  inativo (não ligado), ativo (move com o metaknob), metade esquerda,
  metade direita, vai-e-volta (metade do giro vai, metade volta). O
  botão abaixo inverte a relação com o metaknob.
- **Sincronia de tempo:** efeitos com parâmetro de tempo (exceto Reverb)
  são sincronizados ao tempo dos decks.
- **Cadeias personalizadas:** dá para exportar/compartilhar cadeias e
  atribuir uma cadeia ao knob Filter/QuickEffect.

## Efeitos no fone (preview)

- Para ouvir o efeito antes de mixar: atribuir o deck à unit e ligar o
  fone do deck (custa mais CPU — o efeito roda em paralelo para fone
  pré-fader e main pós-fader).
- Para deck já tocando ao público: desligar a unit do deck → ligar fone
  do deck → ligar fone da unit → ajustar → mix todo à esquerda (dry) →
  ligar a unit no deck → abrir o mix → desligar o fone da unit.

## Mapeamento de efeitos no controlador

- Layout padrão: **4 knobs + 4 botões** por seção de efeitos. 3 knobs
  controlam os metaknobs (botões abaixo ligam/desligam cada efeito);
  o 4º knob é o mix (dry/wet) da cadeia.
- **Botão focus:** segurar e os botões de enable passam a escolher qual
  efeito focar; os knobs passam a controlar os 3 primeiros parâmetros
  do efeito focado. O LED indica foco. Shift + focus troca entre units
  (1↔3, 2↔4). Shift + botão carrega presets de cadeia 1–4; shift + knob
  carrega outro efeito.
- Implementado com a biblioteca Components-JS (blocos para units/decks
  inteiros ou controles isolados).

## EQ e crossfader (mixer)

- **Vários equalizadores e isoladores** com shelves ajustáveis — o DJ
  escolhe o modelo. **Curva do crossfader** ajustável (cortes rápidos
  ou fades longos e suaves).
- Ver também `mixxx-djing` (crossfader equal-power, orientação de deck).

## Medidores e normalização de loudness

- **ReplayGain:** o volume é ajustado automaticamente ao carregar o
  deck, para o mix manter volume consistente. Lê tags ReplayGain
  existentes ou analisa as faixas sem tag.
- **Gain staging:** ver `mixxx-djing` — verde no topo, amarelo é
  headroom, vermelho é clipping.

## Adaptação Reborn (o que vale, o que não vale)

- **Os FX do Reborn não são effect units do Mixxx.** O rack tem
  PCF/DELAY/DIST/COMP por máquina — o som e o roteamento são do motor
  ReBirth, não de cadeias de efeitos genéricas.
- **Automação do MIX já existe** (mix-automação, merge `cb2214f`):
  DIST/COMP em todos os canais + LEVEL/PAN do sampler via SMPL v3 kind 2;
  LEVEL/PAN dos canais 0–3 pelo TRAK 147. **EQ hi/mid/lo NÃO tem
  parâmetro no motor — não dá para automatizar.**
- **FX por deck é P3:** começar com **1 FX por deck**, não o rack
  inteiro. Key lock / Master Tempo é P3 (time-stretch sobre áudio
  renderizado — difícil).
- **Loudness no Live PA (P1):** medidores por deck + master e trim de
  loudness — o equivalente prático do ReplayGain para músicas `.rbs`
  (não há tags ReplayGain em `.rbs`).
- Microfone/aux: **fora de escopo** no Reborn.

## Relacionadas

- `mixxx` — master.
- `reborn-design-audio` — design de áudio/FX.
- `reborn-masterizacao` — master.
