---
name: reborn-design-audio
description: "Expansão de desenvolvimento por ordem do dono (12/12/2026 13:29 -03): skills/manuais de layout e design para software de áudio, plugins e DAW/produção musical + revisão da aparência do Reborn com base em tudo que aprendemos. Síntese própria; fontes auditadas abaixo, sem copiar asset/fonte/texto…"
---

# Design de áudio — layout e aparência (Reborn 338)

Expansão de desenvolvimento por ordem do dono (12/12/2026 13:29 -03):
skills/manuais de layout e design para software de áudio, plugins e
DAW/produção musical + revisão da aparência do Reborn com base em tudo
que aprendemos. Síntese própria; fontes auditadas abaixo, sem copiar
asset/fonte/texto proprietário.
Relacionadas: `reborn-ui-arte` (pipeline vetorial/skins),
`reborn-usabilidade-audio` (UX/estados/erro), `reborn-vst-rust-docs`,
`reborn-plugins-opensource`, `reborn-rust-dev-correcao` (egui/RT),
`skill-master-desenvolvimento`, `reborn-erros-acertos`.

## Fontes auditadas (licença / risco / uso)

| Fonte | Licença | O que aproveitar |
|---|---|---|
| Superaudio VST UI Guide — https://www.superaudio.studio/guides/plugin-interface-design | guia ©, referência | fluxo de sinal → layout, estados, resize/HiDPI, meters 30–60 fps desacoplados |
| Vector DSP workflow — https://vector-dsp.com/blog/audio-plugin-ui-design-workflow/ | blog ©, referência | propósito → wireframe → protótipo → teste em DAW real; agrupar por fluxo |
| BeatConnect Anti-Patterns — https://docs.beatconnect.com/design/anti-patterns | docs de produto | anti-padrões; ≤10 controles/face sem hierarquia é ruído; 3–4 cores |
| Taurus pedals — https://www.playtaurus.com/blog/making-software-pedals-feel-like-pedals | blog ©, referência | skeuomorfismo funcional: estado legível à distância, LED honesto, valor+unidade sempre |
| SkillThis audio interfaces — https://skillthis.ai/s/zreg_p82QM | skill IA, licença não declarada | só checklist: inventário, tapers, matriz de estados, knob 48–64 px |
| JUCE UI Bridge — https://github.com/wj4616/epiphany-analysis/blob/HEAD/.claude/skills/juce-ui-bridge/SKILL.md | sem licença clara | tamanhos por hierarquia 48–64/32–40/24–28 px, Fitts; JUCE AGPL/pago, não copiar código |
| iPlug2 — https://iPlug2.github.io/ | zlib-like | referência de comportamento: vetor/bitmap, HiDPI, UI responsiva |
| Steinberg VSTGUI | SDK VST 3.8 MIT (confirmar no SDK) | **não existe guideline oficial de GUI Steinberg**; look é do fabricante |
| KVR KnobMan/SkinMan — https://www.kvraudio.com/forum/viewtopic.php?t=232629&start=868 | fórum © autores | knob 40–50 px legível; renderizar no tamanho final ou 2× |
| egui Style/Spacing — https://docs.rs/egui/0.36.2/egui/style/struct.Spacing.html | docs da crate | `Style{spacing,interaction,visuals}` = base de tokens das 3 skins; fixar versão |
| egui-ui-design skill — http://claudecode.directory/skills/gregorycarnegie/egui-agent-skills/egui-ui-design | skill IA, conferir | menor janela primeiro, agrupar sem caixa em tudo, foco/teclado |
| Okabe-Ito via https://lucky.graphics/learn/color-blind-friendly-palette-hex-codes-guide-2026/ | paleta livre consagrada | categorias distinguíveis em daltonismo; validar sobre creme e escuro |
| ARP Journal skeuo — https://www.arpjournal.com/asarpwp/beyond-skeuomorphism-the-evolution-of-music-production-software-user-interface-metaphors-2/ | acadêmico, citação | skeuo ensina, mas metáfora morta congela; sem estudo empírico conclusivo |

Nenhuma fonte maliciosa confirmada. Nunca: instalador de skill de
terceiro, PDF pirata (Pirkle libgen apareceu — não usar), asset/fonte
proprietária (SF Pro, imagens Roland). Skills de IA secundárias são
índice, não autoridade; número só entra cruzado.

## Princípios (com números)

- **Layout = fluxo de sinal.** Fonte → shaping → FX → saída. Agrupar
  por função, não por tipo de controle; proximidade agrupa, moldura só
  onde ajuda (caixa em tudo = nada é grupo).
- **Um dominante por tela**: pattern grid / instrumento focado. Uso
  constante visível e grande; raro atrás de disclosure.
- **Grade única**: base 4, ritmo 8 (4/8/12/16/24/32/48); padding de
  painel 12–16, gap entre grupos 16–24, entre controles 8.
- **Alvos**: knob primário 48–64 px, secundário 32–40, terciário
  24–28 (mouse). Toque 44×44 a 48×48, gap ≥8; desenhar pequeno e
  acertar grande (hit area invisível sem sobrepor). Piso WCAG 2.2 AA
  24×24 — step denso compensa com zoom/foco, nunca encolhendo abaixo.
- **Contraste**: texto ≥4.5:1; texto grande e bordas/LED/foco ≥3:1;
  anel de foco ≥2 px em toda skin. Medir das cores reais, não no olho.
- **Cor com significado**: 1 acento + semânticas (ativo/armado/clip/
  erro); nunca cor sozinha — forma/posição/rótulo junto. Meter
  verde→amarelo→vermelho é convenção, não reinventar. Categorias
  (303/808/909/707, A/B) em paleta tipo Okabe-Ito, testada em
  daltonismo, cinza, estúdio escuro e skin creme.
- **Tipografia**: mínimo 11 px; rótulo de knob 11–12, corpo 13–14,
  valor/tempo tabular 14–32, título 16–20; escala ~1.2, ≤2 famílias.
  Nome curto, único, com unidade, igual na UI e na automação do host.
- **Knob/fader**: drag vertical relativo (clique não salta), curso
  150–250 px, Shift fino 0.1–0.2×, duplo/Alt-clique reset, roda em
  passos, clicar no valor digita; valor+unidade visível. Arco 270°,
  bipolar do centro com detent; taper: freq log, ganho dB, tempo exp,
  pan linear. Mesmo controle p/ mesmo parâmetro em skins/apps.
- **Skeuo × flat por skin**: Clássico = skeuo contido e legível
  (identidade, affordance); Modern/Classic Modern = flat com
  profundidade mínima. **Mesma geometria de interação nas 3 skins** —
  só a pele muda; tokens via `egui::Style/Visuals`, sem cor hardcoded.
  Textura atrás de texto derruba contraste: compensar com placa/halo,
  não trocar a arte.
- **UI leve é design**: meter 30–60 fps desacoplado do áudio, repaint
  só do que mudou, custo zero p/ sessão (CPU/estabilidade/foco).

## Anti-padrões

Painel de configurações (moldura em tudo, uniforme, cinza sem
hierarquia); >10–15 controles competindo sem dominante; knob todo
igual; nome do instrumento minúsculo; controle colado na borda; meter
gigante/decorativo; arco-íris de acentos; quente+frio sem sistema;
knob vintage com slider digital na mesma tela; knob sem valor/unidade;
drag circular obrigatório; estado só por cor; começar pelo tamanho da
face e espremer; UI fixa que quebra em 13″/5K/150%; texto <11 px.

## Revisão do Reborn (12/12/2026, evidência nos mockups)

Bom, não mexer: identidade clássica simétrica, MESTRE/ESCRAVA e Foco
MIDI em texto, nada de DJ/preto, arte vetorial gerada, singles
consistentes, paleta escura standalone ok no papel (texto 6,6:1+).

Issues (detalhe e propostas em `reborn-usabilidade-audio`):
celular Live PA a 100% ilegível/intocável e cortado à direita; zoom
sem affordance de pan; fit vertical cortando RBR 707 no desktop;
faixa do topo do Live PA duplicando transporte/BPM/volume do painel;
valores crus `1.000/0.787` sem unidade; RBR 707 em bloco egui de outro
app; diálogo Controladora quase-preto de baixo contraste; cabeçalho do
single comendo ~45% da altura, `Bar 888` parecendo valor, sem nome do
instrumento. Classic congelada (`15b3197`) não muda sem ordem.

## Relacionadas

- `reborn-ui-arte` — arte/UI.
- `reborn-usabilidade-audio` — UX.
- `reborn-bitcrusher-meters` — FX/medidores.
