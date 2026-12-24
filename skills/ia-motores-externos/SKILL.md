---
name: ia-motores-externos
description: "Criada 13/12/2026 por ordem do dono: \"Adicionar motores externos para criar os MIDIs linhas de baixo para nossas RBS e também para poder criar mods perfeitos\" + \"Tudo com skills\". Ramo de ia-master; método de prompt/curadoria em ia-producao-musical, teoria/Camelot em reborn-teoria-musical §10…"
---

# ia-motores-externos — Motores externos → baixo MIDI → .rbs e mods perfeitos

Criada 13/12/2026 por ordem do dono: "Adicionar motores externos para criar os
MIDIs linhas de baixo para nossas RBS e também para poder criar mods perfeitos" +
"Tudo com skills". Ramo de `ia-master`; método de prompt/curadoria em
`ia-producao-musical`, teoria/Camelot em `reborn-teoria-musical` §10 (não duplicar),
APIs opcionais em `ia-apis-opcionais`, transcrição local em `ia-mp3-midi`,
kits harmônicos em `reborn-707-kits-biblioteca`.

## Regra-mãe (não negociável)

- **Offline-first**: motor local (Reborn AI) gera tudo sem chave/rede. Motor externo é
  **opcional** e só fornece ideia/stem/MIDI; quem escreve o pattern final é o pipeline
  local. VST fora do escopo de IA.
- **Chaves só no cofre** do Muse (nome por motor no registro); script nunca lê,
  grava ou loga valor de chave. Sem chave, fluxo local completo a partir de qualquer
  `.mid`/áudio local.
- **Nada licenciado no repo**: sample de fábrica (Ableton/Kontakt/BFD/Reason/Roland)
  nunca entra; áudio gerado fora só entra curado, com origem/licença/prompt registrados
  no relatório/manifesto. Biblioteca local do usuário entra por importação, sem upload.
- **Inspirado, não copiado** quando a fonte é música de terceiro (`ia-mp3-midi`).

## Motores ligados (registro vivo em `tools/motores-externos/pipeline.py motores`)

| Motor | Foco | Rota p/ MIDI/baixo | Chave (cofre) | Rota grátis |
|---|---|---|---|---|
| Suno | canção completa c/ vocal | Studio: export MIDI + stems | `suno` | web limitada |
| Udio | alta fidelidade/vocal | stem → transcrição local | `udio` | web limitada |
| Lyria (Google) | trilha/canção | áudio → stem/transcrição local | `google-lyria` | MusicFX/Gemini limitado |
| Stable Audio | instrumental/sound design | áudio → transcrição local | `stability` | web limitada |
| Riffusion | loops/remix | loop → transcrição local | `riffusion` | web |
| ElevenLabs Music | trilha p/ falado | áudio → transcrição local | `elevenlabs` | web limitada |
| **Local (padrão)** | Reborn AI offline | pattern nativo + MIDI 1 clique | — | total |

Só o Suno Studio exporta MIDI nativo; os demais entregam áudio — o baixo sai por
stem (Demucs local, `ia-producao-musical` §3) + transcrição (`ia-mp3-midi`), nunca
por upload a serviço de transcrição sem ordem do dono.

## Fluxo baixo → .rbs (ferramenta: `~/workspace/tools/motores-externos/pipeline.py`)

1. **Teoria antes do prompt**: estilo + BPM + Camelot decididos (`reborn-teoria-musical`
   §10). `pipeline.py prompt --motor suno --camelot 4A` monta prompt em camadas +
   metatags + exclusões (`ia-producao-musical` §1) e declara a rota de volta.
2. **Gerar e curar** no motor (ou local): registrar prompt+modelo+settings junto do
   take; descartar artefato de IA sem dó.
3. **Trazer o baixo**: MIDI exportado (Suno Studio) ou stem de baixo transcrito local.
4. **Quantizar p/ 303**: `pipeline.py midi-para-rbs baixo.mid --motor suno
   --camelot 4A --nome <nome> --saida <pasta>`
   - escolhe a track de baixo (nome bass/baixo/303 ou a mais grave);
   - grade de 16 steps/compasso, compassos viram patterns A1, A2…;
   - nota fora da escala do Camelot é **corrigida p/ a nota da escala mais próxima e
     declarada** no relatório (`--sem-snap` só declara);
   - accent = velocity ≥100; slide = legato real (nota encosta no próximo step) com
     salto ≤ quinta; oitavas dobradas p/ faixa do teclado 303 (`v`/`^`/`C'`).
5. **Gravar e validar**: escreve `.mid` quantizado (accent 127, slide com overlap) e
   `.rbs` RBS 4.2 via `orb from-json` (formato que o ReBirth stock abre sem erro),
   com origem/motor/Camelot no texto da song. Validação automática: `orb info` +
   round-trip `to-json` com steps idênticos + `orb render` com RMS > 0. Relatório
   JSON ao lado dos arquivos. Falhou qualquer gate = não entrega.

## Fluxo mods perfeitos (mesmo pipeline, lado sample)

1. **Analisar sample a sample**: `pipeline.py analisar-samples <pasta> --origem …
   --licenca …` → manifesto com duração, RMS, frequência fundamental (autocorrelação),
   nota nome+oitava+MIDI e código Camelot candidato por sample.
2. **Honestidade de medição**: lane afinada (BD, toms, baixo) mede bem; lane de ruído
   (hats, pratos, clap) devolve pitch indicativo — **não declarar nota** sem confiança
   (padrão E-KIT-01: confiança ≥0,35, hats/pratos `null`+centroide, em
   `reborn-707-kits-biblioteca`). Este analisador é a porta de entrada; kit/mod final
   se gera pelo gerador da biblioteca, nunca à mão.
3. **Montar harmônico**: agrupar por Camelot compatível (mesma chave, ±1, relativo —
   `reborn-teoria-musical` §10), tuning fino por resample quando preciso, AIFF puro,
   sem duplicata exata, origem/crédito/licença por sample no índice.
4. **Fechar o ciclo**: mod/kit com Camelot declarado casa com a linha de baixo do
   mesmo código vinda do fluxo acima — baixo, kit e 303 na mesma roda.

## Evidência (13/12/2026, Linux)

`tools/motores-externos/exemplos/`: MIDI sintético de baixo em Fá menor (4A, 160 BPM,
1 nota fora da escala) → steps `Fv! . Fv~ G#v~ A#v! . Fv F | Fv! . C~ D# D#! . C#~ C`,
correção E→D# declarada, `.mid` + `.rbs` gerados, round-trip idêntico, render RMS
835,3. Manifesto de análise dos 15 samples do kit Techno 01 ao lado.
Não testado: geração real nos motores externos (exige conta/chave do dono no cofre)
e abertura no ReBirth stock do Mac (teste do dono) — o `.rbs` é RBS 4.2 do
`orb from-json`, mesmo escritor dos songs validados do projeto.

## Relacionadas

- `ia-producao-musical` — produção com IA.
- `ia-mp3-midi` — MP3→MIDI.
- `reborn-criacao-mods-songs` — mods harmônicos.
- `reborn-teoria-musical` — Camelot §10.
