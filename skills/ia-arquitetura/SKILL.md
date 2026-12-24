---
name: ia-arquitetura
description: "Como a Reborn AI é hospedada, carregada e executada. Motor offline-first (ia-patterns)."
---

# ia-arquitetura — Arquitetura da Reborn AI

Como a Reborn AI é hospedada, carregada e executada. Motor offline-first (`ia-patterns`).

## 1. Skills hospedadas no GitHub (jsDelivr, sob demanda, com cache)

- As skills vivem num repo no GitHub (ex.: `esaaraujo-lab/reborn-ai-skills`), uma pasta por skill com `SKILL.md`.
- A IA embarcada no Reborn busca online via **jsDelivr** (`https://cdn.jsdelivr.net/gh/<user>/<repo>@<tag>/<path>`), carregando **sob demanda** à medida que precisar.
- **Cache local offline:** tudo que é baixado fica em cache no disco (com versão/tag pinada); sem rede, o motor usa o cache — nunca trava por falta de rede.
- Atualização: checar versão nova só quando há rede; o cache velho continua valendo até lá.

## 2. Motor de IA silencioso (Python, segundo plano)

- Um processo Python rodando em segundo plano, sem UI, que **cria e busca skills**: gera `SKILL.md` novas a partir de patterns/estilos, busca no repo, atualiza o cache.
- Comunica com o Reborn por arquivos/IPC local; nunca bloqueia a UI nem o áudio.

## 3. Motor de IA em .exe (igual ao motor de áudio)

- Um executável completo de IA (empacotado, ex.: PyInstaller — um `.exe` só), que o Reborn **carrega e abre** como processo filho, igual ao motor de áudio.
- Ele **cria prompts** com base no estilo, no BPM e nos artistas daquele estilo; os prompts alimentam o gerador local (e as APIs opcionais, se ligadas).
- Sem rede obrigatória: o `.exe` carrega o gerador local + o cache de skills; online só busca skills novas.

## Regras

- Offline-first sempre: sem rede, tudo funciona com cache + gerador local.
- Nenhuma chave obrigatória; nenhuma skill some se o GitHub cair (cache).

## Procedimento de verificação

1. Sem rede: motor sobe do cache local + gerador local, nenhuma skill some.
2. Com rede: checar versão nova no jsDelivr e atualizar o cache sem apagar o anterior até validar.
3. Confirmar que o processo Python/`.exe` nunca bloqueia UI nem áudio (IPC por arquivos/local).
4. Nenhuma chave exigida em nenhum caminho (`ia-apis-opcionais`).

## Relacionadas

- `ia-master` — roteamento.
- `ia-mcps` — MCPs.
- `ia-apis-opcionais` — APIs opcionais.
- `ia-patterns` — motor offline.
