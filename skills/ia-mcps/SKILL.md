---
name: ia-mcps
description: "Quais MCPs o motor usa e como. O motor é offline-first (ia-patterns); as MCPs ampliam o que ele alcança, nunca são obrigatórias."
---

# ia-mcps — MCPs integradas no motor de IA (Reborn AI)

Quais MCPs o motor usa e como. O motor é offline-first (`ia-patterns`); as MCPs ampliam o que ele alcança, nunca são obrigatórias.

## O motor como servidor MCP (a construir)

- O motor expõe ferramentas MCP: `generate_pattern`, `generate_arrangement`, `alter_pattern`, `shift_pattern`, `list_styles`.
- O host (Muse) chama o motor por MCP; o motor responde com patterns/arranjos válidos (mesmo formato do `ia-patterns`).

## O motor como cliente MCP (as que existem)

- **GitHub MCP (existe):** buscar skills no repo de skills (`ia-arquitetura`) e código de referência (ORB-338X, Acid-Recall, upstream) — só leitura, só com rede.
- **Arquivos (existe):** ler a biblioteca de songs (`.rbs`/`.rbse`) para treinar o Markov e escrever os patterns gerados.
- **Memória (existe):** preferências do usuário (estilos, BPM, artistas) para os prompts do `.exe`.

## Regras

- Sem MCP, o motor funciona: o gerador local + o cache de skills bastam.
- MCPs novas (ex.: um servidor MCP de patterns da coleção) entram como ferramentas novas, sem mudar o motor.
- Nenhuma MCP recebe chave de API; chaves ficam no cofre (`ia-apis-opcionais`).

## Procedimento

1. Sem MCP nenhuma: gerar local (`ia-patterns`) — é o caminho padrão e o aceite.
2. Com MCP: usar só leitura (skills/código/biblioteca) e preferências; nunca enviar chave de API.
3. Ferramenta MCP nova entra como ferramenta adicional, sem mudar o motor nem virar dependência.

## Relacionadas

- `ia-arquitetura` — hospedagem.
- `ia-apis-opcionais` — chaves/APIs.
- `ia-patterns` — motor.

## Servidor MCP implantado (22/12/2026, branch ia-mcp-2212)

- Crate `crates/orb-mcp` no Reborn-338: JSON-RPC stdio (initialize,
  tools/list/call, resources, prompts), 12 tools — `get_guide`,
  `list_styles`, `generate_pattern`, `alter_pattern`, `shift_pattern`,
  `create_track`, `list_library`, `search_library`, `list_songs`,
  `read_song`, `write_song`, `validate_song`. Docs: `docs/mcp.md` +
  seção no manual PT.
- Ideia do `orb-mcp` do fork johnhunt/OpenRB-338 (GPL-3.0, creditado
  em docs/mcp.md); implementação própria — o clone do fork falhou na
  verificação de risco de execução, então nada dele foi executado nem
  copiado, só o texto do docs/mcp.md foi lido p/ conferir as tools.
- Biblioteca conectada read-only por env: `REBORN_MCP_LIBRARY`
  (reborn-338-samples: drum-kits/index 806, Midi/index 44,
  produtores 122, stems 723, Midi/midi, Midi/skills) e
  `REBORN_MCP_SKILLS` (95 skills de produção). Busca devolve nome/caminho,
  nunca conteúdo de sample/melodia; pular `drum-kits/pack` (payload).
- `create_track`: gerador local semeado offline, frases 3/5/7/11/13
  dessincronizadas por máquina, knobs 303 assimétricos 1–3 compassos;
  devolve compassos de troca medidos do documento; escrita valida via
  `rbs::json` + parse round-trip; overwrite só com flag.
- Prova: `cargo test -p orb-mcp` 5/5, clippy limpo, servidor dirigido
  por stdio com biblioteca/skills reais (faixa hard-techno 96 compassos
  seed 2212 validada). Sem play/render ao vivo nem paridade
  web/APK/VST (VST sem IA por regra); sync Open/manual EN pendente do
  merge no Reborn.
