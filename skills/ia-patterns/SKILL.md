---
name: ia-patterns
description: "Gera patterns E música completa para o editor de pattern (Passo 6 do plano de interação) — 303, 808, 909 e sampler. Não gera só pattern avulso: gera a faixa inteira — patterns + a ALTERNÂNCIA deles (ordem, variação, fill, arranjo)."
---

# ia-patterns — Motor de geração de patterns e MÚSICA COMPLETA (Reborn 338)

Gera patterns E música completa para o editor de pattern (Passo 6 do plano de interação) — 303, 808, 909 e sampler. Não gera só pattern avulso: gera a faixa inteira — patterns + a ALTERNÂNCIA deles (ordem, variação, fill, arranjo).

## Princípio: OFFLINE-FIRST

- A base é o gerador LOCAL (Rust nativo e/ou Python, sem API): funciona sem rede, sem login, sem chave.
- API free sem login (ex.: Pollinations texto, sem chave) é só SUGESTÃO opcional online, atrás de uma opção desligada por padrão. Nunca é obrigatória.
- Nada que exija login ou chave. O motor é só para standalone e web — o VST NÃO tem IA (ordem do dono, 04/12 11:39).

## O gerador local

- **Markov:** cadeia treinada nos patterns da própria música + corpus; gera notas/passos prováveis, não aleatórios puros.
- **Ritmos euclidianos (Bjorklund):** distribui k batidas em n passos — para 808/909 (bombo, caixa, hats).
- **Escalas:** 37 escalas (como o GENERATE do ORB-338X) + todas as teclas; notas geradas sempre dentro da escala escolhida.
- **GENERATE / ALTER / SHIFT (como o ORB-338X):** GENERATE escreve um pattern novo na escala (down, up, accent, slide, nota, com pausas); ALTER muda o pattern que já existe; SHIFT desloca -2/-1/aleatório/+1/+2 passos. RESET volta ao início; UNDO/REDO percorrem as mudanças.
- **Seed determinística:** mesma seed → mesmo pattern. Obrigatória para testes.

## Música completa (arranjo), não só pattern avulso

- O motor gera a FAIXA INTEIRA: patterns de cada instrumento + a ALTERNÂNCIA deles — ordem dos patterns, variação a cada repetição (ALTER leve), fill no fim de 4/8 compassos, estrutura (intro / desenvolvimento / quebra / fim).
- Saída: cadeia de patterns (song mode) com variações e fills, pronta para tocar do início ao fim.
- Controles: estrutura, duração (compassos), densidade de variação, frequência de fill, seed.

## Referência: Meggy (Reborn AI)

- A "Reborn AI" tem como referência a Meggy, no repo `esaaraujo-lab/gdi_server` (`gdi-meggy.js`, ApiService, builds desktop/native, plano de evolução) — o agente que implementar o motor lê esse repo antes de desenhar a integração.
- O motor local (Markov / euclidiano / escalas) é a base; a Meggy é referência de arquitetura/serviço, não dependência — o gerador funciona sem ela e sem rede.

- `PluginPattern` (notas 303) / steps de bateria (808/909) / slices do sampler. Sempre válido: 16 passos, notas na escala, valores dentro dos limites do instrumento.
- Nunca inventa instrumento, mod ou parâmetro fora do pattern.

## Aceite

- Gera pattern válido offline (rede desligada) para 303, 808 e 909.
- Mesma seed, mesmo pattern (teste com seed fixa).
- Sugestão online só com a opção ligada e com rede; sem rede, cai para o local sem erro.

- **Regra de ouro irrevogável da produção** (`ia-producao-musical`, o dono
  20/12/2026): perfeita sem soar IA — nunca troca de pattern a cada
  8 compassos nem máquinas sincronizadas; frases 3/5/7/11/13 por máquina,
  knobs 303 assimétricos a cada 1–3 compassos. O gerador de música
  completa tem de gerar essa irregularidade e o aceite mede os compassos
  de troca por máquina antes de entregar.

## Procedimento de uso e aceite

1. Escolher instrumento, escala, densidade e seed; GENERATE para pattern novo, ALTER/SHIFT para variar o existente.
2. Música completa: definir estrutura/duração/fills e gerar a cadeia de patterns do song mode.
3. Aceite: válido offline (16 passos, na escala), mesma seed = mesmo pattern, online só como sugestão opt-in.
4. Integrações: `ia-pattern` (standalone + web); VST sem IA.

## Relacionadas

- `ia-pattern` — integração standalone + web.
- `ia-master` — roteamento.
- `ia-estilos` — escalas/estilos.

## Bibliotecas conectadas (kits × MIDI stems × patterns)

1. Kits/samples: reborn-338-samples `drum-kits/` + índice drum-kits (788 kits tocáveis), `ia-hard-kits` (196), `ia-dnb-kits` (250).
2. MIDI stems por máquina: reborn-338-samples `Midi/midi/` (bass/blip/drums + bass-produtor/blip-produtor/drums-808/909/707), índices `Midi/index.json`, `Midi/produtores-midi.json`, `Midi/stems-midi.json`.
3. Patterns: `ia-patterns` + receitas `producao-*` do corpus medido. Árvore: `producao-techno-arvore` (A hard `ia-hard-techno`, B `producao-techno-vertentes`, C `ia-drum-and-bass`).

