---
name: ia-master
description: "Roteia qualquer pedido da Reborn AI para a sub-skill certa — por link direto ou por slug — e permite criar QUALQUER TIMBRE NOVO a partir das sub-skills."
---

# ia-master — Reborn AI: skill master (MEGA SKILL)

Roteia qualquer pedido da Reborn AI para a sub-skill certa — por link direto ou por slug — e permite criar QUALQUER TIMBRE NOVO a partir das sub-skills.

## Como criar um timbre novo

1. Escolha o **instrumento** (`instrumento:tb-303`, `instrumento:tr-808`, `instrumento:tr-909`, `instrumento:sampler`).
2. Escolha o **estilo** (`estilo:acid-house`, `estilo:techno`, ...) — ver `ia-estilos`.
3. Escolha a **receita de synth** (`synth:minimoog`, `synth:sh-101`, ...) — ver `ia-synth-*`: cada receita mapeia o timbre original para os knobs da 303 (waveform, cutoff, reso, env mod, decay, accent, slide) + FX.
4. Gere o pattern/arranjo com o motor (`ia-patterns`): notas na escala do estilo, variação e fills.
5. Consulte o **manual** certo (`manual:rebirth-rb338`, `manual:tb-303-roland`) quando o comportamento original estiver em dúvida.

## Sub-skills (link direto)

- Motor: `ia-patterns` (gerador local + arranjo), `ia-pattern`.
- Arquitetura: `ia-arquitetura` (GitHub + jsDelivr + cache, motor Python silencioso, `.exe`), `ia-mcps`, `ia-apis-opcionais`.
- Conhecimento: `ia-estilos` (estilos eletrônicos), `ia-303-completa` (303 + notação), `ia-manual-rebirth` (manual ReBirth 2.0.1), `ia-tb303-roland` (TB-303 Roland Cloud).
- Synths (receitas de timbre na 303): `ia-synth-analog-mono`, `ia-synth-analog-poly`, `ia-synth-digital`, `ia-synth-303`.
- Pipeline: `ia-mp3-midi` (MP3 → MIDI → remix/inspirado).
- Produção com IA: `ia-producao-musical` (prompt/metatags p/ Suno/Udio/Lyria/Stable Audio opcionais, stems Demucs locais → kit/mod, inpainting de seção, curadoria; teoria/Camelot de `reborn-teoria-musical` §10).
- Motores externos → baixo/.rbs/mods: `ia-motores-externos` (registro Suno/Udio/Lyria/Stable/Riffusion/ElevenLabs + local, MIDI de baixo quantizado 16 steps/Camelot/accent/slide → `.mid`+`.rbs` validado via `orb from-json`, análise sample a sample p/ mods harmônicos; ferramenta `tools/motores-externos/pipeline.py`; chaves só no cofre).

## Slugs (índice em `index.json`)

Padrão: `<tipo>:<nome>` — `estilo:acid-house`, `artista:...`, `instrumento:tb-303`, `manual:rebirth-rb338`, `sample:...`, `synth:minimoog`, `skill:ia-patterns`. O `index.json` resolve cada slug para o arquivo da sub-skill (caminho no repo). Slugs novos entram no índice sem mudar o master.

## Regras

- Offline-first: o master e as sub-skills funcionam do cache local; o GitHub/jsDelivr só traz skills novas.
- VST não tem IA. O motor é standalone + web.
- Nenhuma chave obrigatória; APIs só opcionais (`ia-apis-opcionais`).

## Procedimento de roteamento

1. Classificar o pedido: motor, arquitetura, conhecimento, synth, pipeline ou produção (lista acima).
2. Abrir só a sub-skill dona do assunto; timbre novo segue os 5 passos de "Como criar um timbre novo".
3. Slug novo entra no `index.json` sem mudar o master; conferir que resolve para arquivo existente.
4. Aceite: funciona do cache offline e o VST fica fora da IA.

## Relacionadas

- `ia-patterns` — motor.
- `ia-arquitetura` — arquitetura.
- `ia-estilos` — estilos.
- `ia-producao-musical` — produção com IA.
- `producao-dnb-two-step` §7 — fusão três reels 23/12/2026 (club 175 + two-step 174 + gain staging), modelo Club Loop 175.
- `ia-motores-externos` — motores externos.
