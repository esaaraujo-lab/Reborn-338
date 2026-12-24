---
name: ia-mp3-midi
description: "Converte MP3 em MIDI, aplica no Reborn, remixa músicas de outros artistas e faz músicas inspiradas nelas."
---

# ia-mp3-midi — MP3 → MIDI, remix e músicas inspiradas (Reborn AI)

Converte MP3 em MIDI, aplica no Reborn, remixa músicas de outros artistas e faz músicas inspiradas nelas.

## Pipeline

1. **MP3 → MIDI (local, offline):** transcrição por detecção de onsets + pitch (ex.: Basic Pitch / librosa) — separa baixo, bateria e melodia em trilhas MIDI.
2. **Mapear para o Reborn:** baixo → TB-303 (notas + accent/slide por contorno), bumbo/caixa/hats → TR-808/909 (onsets por faixa de frequência), resto → sampler/ignorar.
3. **Remixar:** a transcrição é a SEMENTE, não a cópia — aplica ALTER/SHIFT do motor (`ia-patterns`): muda tom, andamento, estilo e arranjo; gera patterns novos inspirados no original.
4. **Aplicar no Reborn:** o MIDI vira patterns (303/808/909) no editor; a faixa pode tocar e ser editada como qualquer música.

## Regras

- Inspirado, não copiado: o remix gera patterns novos no estilo/BPM do original; nunca reproduz o áudio original.
- Tudo local e offline; a transcrição roda no `.exe`/Python do motor, sem upload.
- O usuário escolhe a fonte (MP3 local); nada é baixado sem ele pedir.

## Aceite e conferência

1. Transcrição local, sem upload; fonte escolhida pelo usuário.
2. Mapeamento confere: baixo→303 com accent/slide, bateria→808/909 por faixa, resto→sampler/ignorado.
3. Resultado é inspirado (ALTER/SHIFT mudam tom/andamento/estilo/arranjo), nunca cópia do áudio.
4. Patterns resultantes editáveis e tocáveis como qualquer música.

## Relacionadas

- `ia-patterns` — ALTER/SHIFT.
- `ia-motores-externos` — baixo→.rbs.
- `reborn-midi` — MIDI do app.
