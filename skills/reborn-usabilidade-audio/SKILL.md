---
name: reborn-usabilidade-audio
description: "Expansão de desenvolvimento por ordem do dono (12/12/2026 13:29 -03): skills/manuais/tutoriais de usabilidade + revisão do Reborn com base em tudo que aprendemos. Par de reborn-design-audio (aparência); esta skill é comportamento: fluxo, estados, erro, descoberta. Relacionadas: reborn-ui-arte,…"
---

# Usabilidade de áudio — UX de plugin/DAW (Reborn 338)

Expansão de desenvolvimento por ordem do dono (12/12/2026 13:29 -03):
skills/manuais/tutoriais de usabilidade + revisão do Reborn com base em
tudo que aprendemos. Par de `reborn-design-audio` (aparência);
esta skill é comportamento: fluxo, estados, erro, descoberta.
Relacionadas: `reborn-ui-arte`, `reborn-midi`, `reborn-controladoras`,
`reborn-vst3-suite`, `qc-reborn-338`, `reborn-erros-acertos`.

## Fontes auditadas

| Fonte | Licença | O que aproveitar |
|---|---|---|
| Nielsen Norman 10 heurísticas — https://www.nngroup.com/articles/ten-usability-heuristics/ | © NN/g, citação | status visível, prevenção de erro, reconhecimento > memória, erro simples |
| WCAG 2.2 — https://www.w3.org/TR/WCAG22/ | padrão W3C livre | contraste 4.5/3:1, alvo ≥24 (44 confortável), foco visível, arrastar tem alternativa por toque |
| Apple HIG (resumos) — https://appinstitute.com/app-design-guide/ | HIG © Apple | alvo 44×44 pt, texto mín. 11 pt; não copiar fonte/asset |
| Material 3 (resumos) | aberto, confirmar termos | alvo 48×48 dp, gap 8, grade 8, feedback ≤100 ms |
| Superaudio/Vector DSP/BeatConnect/Taurus | guias ©, referência | estados desenhados, teste em DAW/celular real, anti-padrões (ver `reborn-design-audio`) |

## Regras de comportamento

1. **Status sempre visível**: tocando/parado, host parado (plugin não
   envia nota), MIDI conectado/desconectado, sync/mestre, foco de
   instrumento, clip, não-salvo. Silêncio nunca é feedback — função
   que não age diz por quê na tela (lição Enviar notas).
2. **Erro visível, não-bloqueante, com saída**: banner dispensável em
   linguagem simples + causa + próximo passo ("sem MIDI — conectar ou
   continuar sem"), um idioma só, igual nos apps (paridade). Modal
   bloqueante só p/ decisão que impede continuar. Nunca fechar sem
   causa na tela.
3. **Matriz de estados desenhada**: default/hover/active/disabled/
   automatizado/armado/erro por controle. Disabled explica por quê
   (tooltip/status), não só acinzenta. Selecionado não é só cor:
   peso/borda/posição junto.
4. **Reconhecimento > memória**: rótulo visível, não ícone misterioso;
   função importante não mora só em clique-direito/atalho (Learn,
   scanner, load têm caminho visível). Valor sempre com unidade
   formatada (%/dB/BPM), nunca float cru de programador.
5. **Prevenir > corrigir**: confirmar só destrutivo/caro; undo/A/B
   onde experimentar é o fluxo; reset de knob (duplo-clique) e fino
   (Shift) são convenção, não feature escondida.
6. **Descoberta e ajuda no contexto**: primeiro uso mostra o caminho
   mínimo (tocar, trocar pattern, salvar); ajuda buscável, curta,
   fonte única em `docs/*.md` embutida (E-VST-19). Tooltip nos
   controles não-óbvios; foco de teclado visível e ordem de leitura.
7. **Toque/celular**: alvo 44–48, feedback ≤100 ms, arrastar tem
   alternativa, zoom/pan com affordance visível (scrollbar/dica) e
   cabeçalho dentro do enquadramento. Se o alvo calculado
   (layout × escala) cai abaixo de ~24 px, o desenho é **foco numa
   instância/instrumento**, não encolher dois racks. Desktop não
   substitui teste no aparelho (E-VM-09/10); fit nunca encosta na
   borda (margem de mesa, `FOCUS_MARGIN`).
8. **Paridade entre apps**: mesmo gesto, mesmo nome, mesmo estado em
   standalone/Live PA/plugin/web no que couber; divergência declarada
   na tela, nunca silenciosa. Mockup real aprovado antes de polir;
   erro de rótulo de mockup nunca vai p/ tela (E-ENG-08).

## Revisão do Reborn (12/12/2026) — priorizado

**P0 bloqueia uso**
1. Live PA celular 100%: dois racks de 624 px em ~185 px cada
   (escala ~0,3), alvos de poucos px, conteúdo cortado à direita
   (`mockup-celular.png`). Zoom 250% lê, mas sem affordance de pan e
   cabeçalho fora do zoom (`mockup-celular-zoom.png`).
2. Fit vertical: sliders do RBR 707 cortados embaixo no desktop
   (`live-1137.png`); sobra bege no mockup — falta matriz de resize
   provando fit+margem (390×844, 844×390, 1280×800, 1600×1000).
3. Erro de abertura inconsistente: standalone modal bloqueante
   PT+EN × Live PA banner certo. Unificar no banner com ação.

**P1 atrapalha/confunde**
4. Topo do Live PA não é fino/neutro: 2 linhas + erro, tripla
   duplicação (BPM/Play/Stop/Volume no chrome e no painel), egui
   claro colado em skin escura/madeira — dois programas numa tela.
5. Valores crus `1.000/0.787/0.503`, slider sem rótulo, selecionado
   só por azul claro; fonte 10 pt e setas de 16 px no editor.
6. RBR 707 em bloco egui bege “parafusado” abaixo do rack — é o que
   corta. Integrar ao acabamento da skin ou gaveta recolhível.
7. Controladora: modal quase-preto, texto cinza baixo contraste,
   “Usar este mapa” repetido, sem contador/scrollbar/crédito, estados
   vazios empilhados sem próximo passo único. Linha clicável + chip
   “casou com seu dispositivo” + contador resolve.
8. Single: cabeçalho ~45% da altura quase vazio, `Bar 888` parece
   valor, sem nome do instrumento, sem linha de status, MIX
   microscópico sobre textura.

**P2 polimento**: textura derrubando micro-rótulo (placa/halo),
vermelho/verde como único código, mistura PT/EN nos menus, foco de
teclado/tooltip raros (26 `on_hover_text` em orb-ui+orb-live-pa).

## Propostas ordenadas p/ aprovação do dono

1. **Celular Live PA**: mockup real antes de código — A) foco numa
   instância/instrumento com troca A/B grande; B) racks empilhados
   com scroll. (Recomendado A: mantém instrumento focado visível.)
2. **Topo Live PA em 1 linha** (tempo, sync, mestre, status, Rec,
   master) e resto recolhível; sem duplicar transporte do painel.
3. **Banner de erro único** nos apps, PT, com ação; fim do modal.
4. **Valores formatados + rótulo sempre** e selecionado com
   peso/borda; alvos do editor ≥24 px.
5. **RBR 707 no acabamento da skin** (ou gaveta) + matriz resize.
6. **Controladora**: linha clicável, chip de match, contador,
   scrollbar, crédito/licença, contraste ≥4.5:1, um próximo passo.
7. **Single**: cabeçalho menor, placa com nome, `888`→`--`, status
   permanente (paridade com rack).
8. **Gate de design no QC**: screenshot menor/médio/maior por app,
   contraste medido, alvo mínimo calculado, estados conferidos —
   junto dos gates de código, sem baseline vermelho (E-RUST-01).

## Relacionadas

- `reborn-design-audio` — design.
- `reborn-ui-arte` — arte/UI.
- `reborn-dj-live` — uso ao vivo.
