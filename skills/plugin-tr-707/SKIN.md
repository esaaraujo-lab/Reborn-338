# SKIN — TR-707 ramificada para o Reborn 338

> Especificação de adaptação da pele moderna do plugin TR-707 para o Reborn.
> As imagens PNG da Roland são REFERÊNCIA apenas — nunca copiar para o repo.
> O `orb-ui-art` redesenha tudo em vetor a partir desta especificação.
> Medidas em pixels do leiaute original (base 1600 px de largura); o Reborn
> escala proporcionalmente.

## 1. Princípio da ramificação

- Manter a identidade da 707: painel claro, quente, oitentista — o oposto do
  visual industrial escuro das 303/808/909 do Reborn. A 707 entra como a
  máquina "clara" do rack.
- Manter a geometria e a hierarquia do original; trocar a renderização
  (bitmap → vetor) e adaptar ao sistema de skins do Reborn (painel único por
  máquina, sem as 4 variantes de leiaute do plugin).
- Não copiar: nenhuma imagem, nenhum texto de marca, nenhuma fonte proprietária.
  Rótulos em caixa alta, fonte condensada sem serifa, como no original.

## 2. Paleta (amostrada dos painéis originais)

| Uso | Cor | Nota |
|---|---|---|
| Fundo do painel principal | `#D8D9D3` | cinza quente claro |
| Fundo secundário / sombras suaves | `#D2D3CC` | |
| Fundo claro / destaques | `#DFE0DB` / `#E3E4DF` | |
| Texto principal | `#1A1A1A` (quase preto) | rótulos em cinza bem escuro no original |
| Fundo da janela de edição | `#9CA99E` | verde-sálvia |
| Fundo da janela de edição (variante) | `#9DAA9E` / `#8B978C` | |
| Botão de passo aceso | branco | acende branco ao tocar |
| Botão de passo fraco (weak) | branco fraco / cinza claro | acende fraco |
| Indicação de som alternado | vermelho (metade diagonal do passo) | |
| Indicação de flam | amarelo | botão FLAM aceso em amarelo |
| Sub-step duplas | azul claro | |
| Sub-step tercinas | verde | |
| Sub-step quádruplas | azul escuro | |
| Last step / instrumento divergente | contorno vermelho | |
| Botão LAST STEP ativo | roxo (pisca) | |
| Botão ALT ativo | vermelho (metade diagonal) | |
| LCD / display | fundo escuro com pontos claros | estilo matriz de pontos |
| Medidor de nível | verde → amarelo → vermelho | barra vertical |

Cores de slider por instrumento (12 tons, 0–11; padrão por instrumento):

| Instrumento | Cor (índice) | Sugestão de tom |
|---|---|---|
| BD | 0 | laranja/vermelho |
| SD | 1 | amarelo |
| LT / MT / HT | 3 | verde |
| RS / HC | 1 | amarelo |
| CH / OH / CC / RC | 2 | azul/ciano |

> Os tons exatos das 12 cores só se confirmam vendo a pele ao vivo no Windows;
> os índices acima são o mapa — o vetor usa a paleta do Reborn para cada índice.

## 3. Geometria — janela principal

- **Original**: 1600 × 930. **Compacta**: 1600 × 740 (sem o espaço extra da
  seção de kit estendida). O Reborn usa a proporção da compacta como base e
  deixa a seção de kit recolhível (botão PANEL: ORG / PANEL 1 / PANEL 2).
- Zoom por arraste do canto inferior direito (o Reborn já tem zoom de painel;
  manter o comportamento).
- Posições-chave (origem no canto superior esquerdo, base 1600 × 930):
  - LCD de passos (matriz de pontos, 192 × 96): (412, 144)
  - Lista de memórias (banco/pattern/kit): (310, 246)
  - Medidor de nível: (691, 101)
  - Painel de edição do kit (812 × 266): (709, 104)
  - Botões A–H de variação: fileira superior, à direita do display de pattern
  - Pads de instrumento: fileira inferior, 11 pads na ordem BD, SD, LT, MT,
    HT, RS, HC, CH, OH, CC, RC
  - START/STOP: canto inferior esquerdo da seção de transporte
  - Nome do pattern + nome do kit + nome do banco: faixa superior central,
    com botões prev/next (‹ ›) e salvar ao lado de cada nome

## 4. Painel de edição do kit (812 × 266)

Três abas, mesma área:

- **ORG** — 11 sliders verticais (um por instrumento: AC, BD, SD, LT, MT, HT,
  RIM/COW, HCP/TAMB, HH, CRASH, RIDE) + slider VOLUME geral. Cada slider com
  a cor do instrumento (ver §2) e rótulo em caixa alta abaixo.
- **PANEL 1 / PANEL 2** — grade de knobs 4 linhas × 11 colunas:
  - Linhas (y): 24 / 85 / 146 / 207
  - Colunas (x): 15 + 60·n (n = 0..10), passo de 60 px
  - Knob grande (knobL) para os controles principais, knob pequeno (knobS)
    para os secundários; rótulo curto abaixo de cada knob.
  - Linha 1: TUNE por instrumento. Linha 2: DECAY por instrumento.
    Linha 3: LEVEL / PAN. Linha 4: GAIN / envios (reverb, delay) — a
    distribuição exata entre PANEL 1 e PANEL 2 segue o original: PANEL 1 =
    afinação/decaimento/nível, PANEL 2 = pan/envios/FX por instrumento.
- **PCM CLK**: knob dedicado, fora da grade, com marca central (relógio original);
  girar para a esquerda abaixa o tom geral, para a direita sobe.

## 5. Janela de edição de pattern (1600 × 612)

Dois estilos (alternáveis em OPTION → Edit Window):

- **Botões**: grade de passos física — 12 linhas (TOTAL ACCENT no topo +
  11 instrumentos) × 16 colunas de botões quadrados, com listras verticais de
  fundo a cada semínima. Linhas com nome do instrumento à esquerda, botões
  M (mute) / S (solo) e slider de shuffle por linha. Indicador de variação
  A–H por instrumento à direita.
- **LCD**: mesma grade em estilo display de matriz de pontos (fundo escuro,
  pontos claros), com o LCD de passos 192 × 96 por instrumento.

Elementos da janela de edição:

- Seletor de variação em edição: A–H + CURRENT (a que está tocando).
- SCALE (alterna a divisão a cada toque), LAST STEP (pisca roxo; tocar o passo
  final por instrumento), ALT, WEAK, FLAM (+ texto TYPE clicável p/ 9 tipos),
  SUB STEP (+ texto TYPE clicável p/ 3 tipos).
- O passo aceso: branco cheio (normal), branco fraco (weak), metade diagonal
  colorida (alternado), amarelo (flam), azul claro/verde/azul escuro (sub-step).
- O passo que está tocando acende branco no momento do disparo.
- Variação tocando pisca; instrumento com last step divergente tem o nome
  contornado em vermelho.

## 6. Controles — inventário (para o vetor)

Contagem extraída da Script UI (ScriptViewCommon.xml):

- 65 knobs (2 tamanhos), 25 sliders (3 estilos: branco, laranja, pequeno)
- 22 botões de grupo com trava (A–H e grupos de modo), 22 rótulos
- 16 botões de prévia de instrumento, 15 indicadores de variação
- 11 botões de instrumento, 11 displays, 9 botões de variação
- 8 botões de seleção de variação, 7 botões de incremento (‹ › e listas)
- 6 botões sem trava, 5 multi-estado, 4 com trava
- 3 editores de passo, 3 controles de shuffle, 3 de mute/solo,
  3 de nome de instrumento, 3 de função, 3 LCDs de edição
- 2 LCDs/botões de last step, 2 nomes de patch, 2 botões de escrita em LCD,
  2 combos, 2 medidores de barra, 1 botão start, 1 rótulo de acento,
  1 nome de banco

Botões do topo (da esquerda para a direita): OPTION, HELP, ABOUT, EDIT,
SHUFFLE (knob), POSITION LOCK TO DAW, A–H, DRAG&DROP, SUB OUT, SCALE,
cartucho M-64C (banco), LIST, PTN (nome/‹/›/salvar), KIT (nome/‹/›/salvar),
PANEL, START/STOP.

## 7. Variantes de leiaute

O plugin tem 4: Original/Compacta × Normal/Envelhecido (painel desgastado,
cores desbotadas). Para o Reborn:

- Implementar **uma** variante: Original Compacta Normal (a mais limpa).
- A variante Envelhecida vira opção futura de "vintage" no seletor de skins
  do Reborn — mesmo vetor, paleta desbotada (cinzas mais quentes, contraste
  menor, textura leve), sem redesenhar nada.

## 8. O que o vetor precisa desenhar (checklist)

- [ ] Painel base 1600 × 740 com textura sutil de metal claro
- [ ] Faixa superior: displays de pattern/kit/banco + botões prev/next/salvar
- [ ] LCD de passos (matriz de pontos) + lista de memórias + medidor
- [ ] Fileira A–H com pisca da variação ativa
- [ ] 11 pads de instrumento com rótulo
- [ ] Painel de kit 812 × 266 nas 3 abas (ORG sliders / PANEL 1 / PANEL 2 knobs)
- [ ] Knobs L e S com indicador de posição e marca central no PCM CLK
- [ ] Sliders com cor por instrumento
- [ ] Janela de edição 1600 × 612 (botões + LCD) com grade 12 × 16
- [ ] Estados de passo: apagado / aceso / fraco / alternado / flam / sub-step
- [ ] Botões de modo (ALT/WEAK/FLAM/SUB STEP/SCALE/LAST STEP) com cores de ativo
- [ ] Ícones: cartucho M-64C, SUB OUT, DRAG&DROP, POSITION LOCK, PANEL

## 9. Referências (privadas, só consulta)

- `~/workspace/tools/roland-vst3/TR-707/707_zip/Script/*.png` — painéis e
  controles originais (referência visual; nunca copiar o arquivo)
- `~/workspace/tools/roland-vst3/TR-707/Script/ScriptView*.xml` — geometria
- `~/workspace/tools/roland-vst3/TR-707/Script/Script.xml` — parâmetros
- `~/workspace/research_notes/plugins-roland/tr-707/analise.md` — análise completa
- Skill irmã: `~/workspace/custom-skills/plugin-tr-707/SKILL.md`
