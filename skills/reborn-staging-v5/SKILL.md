# Staging V5 — layout de verdade sobre o motor (Reborn 338)

o dono aprovou o mockup V5 (17/12/2026 21:49, editor 303 retrátil) e
ordenou (22:41): geometria própria, placas separadas, sem colunas
Pattern/MIX, cores do V5 — recolor do Modern foi rejeitado
("não tem nada parecido"). Branch `staging-skin-motor`, commit
`e67cbcfa`, sem merge/deploy até ordem dele.

## Como funciona
- `crates/orb-ui/src/skin/staging.rs`: gera as linhas V5 da tabela
  Modern (todos os ids/funções preservados = paridade por
  construção). Painel 1352×4244, moldura madeira 48, placas 1256,
  prateleiras 30: FX escura 358 (302 módulos + 56 transporte),
  303 prateadas 1009 (face 482 + gaveta 443 + pé 84), 808
  preta/laranja 546, 909 creme 564, 707 creme 512. Pattern+MIX no
  pé de cada placa. Serigrafia = linhas `silk` (kind novo).
- Arte das placas: SVG procedural (`plate_parts`, gradiente + ruído
  escovado + parafusos), sobre os controles embutidos recoloridos
  (`staging_map`). Frame sem prateleiras pintadas (esticaria ao
  retrair); panel_bg/madeira pintam ANTES das placas (frame opaco).
- `rack_layout::build` deriva a geometria da tabela base (painel,
  rects `row=N`, gaps, params `editor/drawer/toggle_*/bar_*/fx_h`):
  collapse, módulos, FX dedicado e editor funcionam nas duas
  geometrias. App rebuild usa `base_rows()` do tema.
- Editor 303: gaveta sai, pé sobe, placa encolhe 443 por 303.

## Lições
- Tema novo com geometria própria exige generalizar o rebuild, não
  só a tabela (auditoria: rebuild sempre partia do Modern).
- Ordem de pintura do `under` é a ordem das linhas: fundo opaco
  depois das placas cobre tudo (screenshot todo madeira).
- Knobs/LEDs em affine ky≫kx precisam boost (1.35/1.6) ou somem.
- Build debug + glow + Xvfb satura CPU (>100%, Modern idem): clique
  xdotool faminto não prova defeito; provar por teste de eventos UI
  (`the_staging_plates_drive_the_engine`) + screenshot real.
- Falhas pré-existentes confirmadas em HEAD limpo (classic 4,
  embed corner, clippy update.rs/orb-engine): não atribuir à frente.

## Limites declarados
Face 303 mais vazia que o mockup (sem inventar controle), teclas sem
rótulo, plugin Modern / Live Classic como outros temas, foco/scroll
do painel alto a provar no aparelho do dono. Evidência em
`~/workspace/goals/rbr-338-parallel-staging-webapp/files/mockup-aprovacao/`
(screenshot-v5-motor.png, comparativo-v5-motor.png). Relacionadas:
[[reborn-layout-anti-overflow]], skill-master-reborn, qc-reborn-338.
