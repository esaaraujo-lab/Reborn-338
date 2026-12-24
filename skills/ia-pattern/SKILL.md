---
name: ia-pattern
description: "Integra o motor ia-patterns no standalone (orb-ui + orb-player) e na web (orb-web, wasm)."
---

# ia-pattern — Gerador de patterns no standalone e na web (Reborn 338)

> Fusão de `ia-pattern-standalone` + `ia-pattern-web` por decisão do dono (13/12/2026): motor comum aqui, seção por plataforma abaixo. As duas skills antigas foram apagadas.

Integra o motor `ia-patterns` nos dois apps. Os dois modos (pattern avulso e MÚSICA COMPLETA) e os controles do arranjo (estrutura, duração, fills, seed) são do motor: ver `ia-patterns` §"Música completa". Aqui só entra a integração por plataforma.

## Comum às duas plataformas

- Botão "Gerar" no editor de pattern, mesmos controles: escala, densidade, seed, instrumento (303/808/909/sampler).
- Offline-first: gerador local é o padrão, sem rede. Sugestão online (Pollinations texto, sem chave) só atrás de opção desligada por padrão; sem rede, gera local sem erro.
- Mesma seed, mesmo pattern nas duas plataformas (para a mesma versão do motor).
- Nada é salvo sem o usuário confirmar.

## Standalone (orb-ui + orb-player)

- No editor de pattern (Passo 6: `plugin_editor.rs`, `PluginNote`/`PluginPattern`/`App.plugin_patterns`).
- O pattern gerado vai para `App.plugin_patterns` e toca pelo slot (`Command::ModuleMidi`); UNDO restaura o pattern anterior.
- Gerador local em processo (Rust nativo).

## Web (orb-web, wasm)

- Mesmo núcleo Rust do standalone, compilado para wasm; roda no navegador, sem servidor próprio.
- Cuidar do tamanho do wasm: o motor não pode inflar o bundle além do orçamento do build web.

## Aceite

- Standalone: "Gerar" funciona com a rede desligada e o pattern toca; UNDO volta ao anterior.
- Web: "Gerar" funciona com o navegador offline; sem regressão no tempo de carregamento.
- Mesma seed gera o mesmo pattern nas duas.

## Procedimento de conferência

1. Gerar pattern avulso e música completa offline nas duas plataformas; ambos tocam.
2. Mesma seed nas duas gera o mesmo pattern na mesma versão do motor.
3. Standalone: UNDO restaura o anterior. Web: medir o bundle wasm antes/depois, sem regressão no carregamento.

## Relacionadas

- `ia-patterns` — motor.
- `ia-master` — roteamento.
- `reborn-deploy` — deploy web.
