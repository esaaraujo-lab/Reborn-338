---
name: ia-apis-opcionais
description: "Opção do usuário incluir APIs free no motor de IA. O motor continua offline-first e funciona sem nenhuma chave."
---

# ia-apis-opcionais — APIs free opcionais (Reborn AI)

Opção do usuário incluir APIs free no motor de IA. O motor continua offline-first e funciona sem nenhuma chave.

## Regras

- **Opcional, por chave do usuário:** o usuário pode cadastrar chaves de APIs free (ex.: OpenAI free tier, Pollinations texto sem chave) numa opção desligada por padrão.
- **Sem chave, funciona:** sem nenhuma chave cadastrada, o motor gera tudo local (`ia-patterns`) — nenhuma função some.
- **Chaves no cofre, nunca em arquivo:** chaves vão no cofre de credenciais do Muse, nunca em código, `SKILL.md`, log ou backup.
- **Só sugestão:** a API só dá sugestões (ideias de pattern/arranjo); o gerador local é quem escreve o pattern final. Sem rede ou com erro, cai para o local sem erro.
- **Nada de login obrigatório:** o motor nunca exige login; a API só é chamada se o usuário ligou e cadastrou a chave.

## Aceite

- Com a opção desligada (padrão), nenhuma chamada de rede acontece.
- Com chave cadastrada e rede, a sugestão chega e o pattern final continua local.

## Procedimento

1. Confirmar a opção desligada por padrão; sem chave cadastrada, não chamar rede.
2. Se o usuário ligar e cadastrar chave (cofre), pedir só sugestão à API.
3. Validar a sugestão e gerar o pattern final no gerador local (`ia-patterns`).
4. Em erro/sem rede, cair para o local sem travar nem mostrar erro fatal.

## Relacionadas

- `ia-arquitetura` — hospedagem/cache.
- `ia-patterns` — gerador local.
- `ia-mcps` — ferramentas do motor.

## FreeLLMAPI (auditado 13/12/2026)

Roteador local open source (`tashfeenahmed/freellmapi`, MIT) que agrega
free tiers com **chaves próprias do usuário** (uma conta por provedor,
sem revenda/compartilhar endpoint) atrás de endpoint OpenAI/Anthropic-
compatível — serve de reserva p/ Claude Code. Auditoria completa, limites
e ressalvas de ToS (uso pessoal/experimental, não produção; evitar
Cohere/NVIDIA-eval) na skill `ferramentas-ia`. Não instalado; instalar só
por ordem nomeada, chaves via cofre.

## Nemotron 3 Ultra (15/12/2026)

Rota free testada e cliente instalado: ver `ferramentas-ia` §Nemotron
Ultra e `~/workspace/tools/nemotron-ultra/README.md`. Resumo: Kilo
Gateway sem chave, `nvidia/nemotron-3-ultra-550b-a55b:free`, 200 req/h
por IP, streaming obrigatório, prompts podem treinar o provedor —
nada sensível. Local inviável (pesos ≥117 GiB, VM 7,8 GiB sem GPU).
