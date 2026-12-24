---
name: ia-hard-techno-midi-db
description: "Banco MIDI/stems de referência hard techno/schranz do Reborn 338: 96 patterns ORIGINAIS (48 linhas de baixo 303, 24 blips acid, 24 baterias 808/909/707) derivados de medições agregadas de áudio (155 BPM, bass antecipando nos steps 3/7/11/15, espectro grave dominante), com .mid reais, índice JSON/CSV (graus, accent/slide, Camelot, BPM, peso), presets PCF/DIST/delay por estilo/peso e script reutilizável de análise local/URL (yt-dlp) + stems por filtro. Usar ao gerar patterns 303/drums hard techno, alimentar a Reborn AI ou medir faixa nova contra a assinatura. Nunca copiar melodias/samples de artistas: só tipo de som, função e estatística agregada."
---

# Banco MIDI/stems hard techno — Reborn 338

Ramo de `ia-hard-techno` (subestilos/sound design) e de
`ia-pet-duo-hardtechno` (assinatura medida: eras/BPM, espectro-alvo,
perfil de steps, receitas por máquina). Esta skill é a parte
**executável**: patterns prontos em MIDI + índice + script de medição.
Harmonia/Camelot: `reborn-teoria-musical`; geração: `ia-patterns`,
`ia-master`; samples/afinação: `reborn-samples`.

**Regra de ouro:** todo pattern é original, gerado por regras a partir de
estatística agregada (perfil médio de steps, bandas de espectro, BPM por
era). Nenhuma melodia, sample ou gravação de artista entra no banco.
Áudio de análise é temporário e apagado após medir; nunca vai para repo,
kit ou release.

## 1. Onde está

`~/workspace/hardtechno-midi-db/`

| Arquivo | Conteúdo |
|---|---|
| `hardtechno_midi_db.py` | script reutilizável (stdlib; numpy/ffmpeg só p/ analyze) |
| `index.json` | índice completo: patterns + drum map + presets FX |
| `index.csv` | mesmo índice tabular (1 linha/pattern) |
| `midi/bass/` | 48 `.mid` de baixo 303 (canal 1) |
| `midi/blip/` | 24 `.mid` de blip acid 303-1 (canal 2) |
| `midi/drums/` | 24 `.mid` de bateria (canal 10, mapa GM) |

Totais validados na criação (20/12/2026): 96 MIDIs, 1.868 notas,
0 inválidos (parser SMF próprio confere contagem/faixa de notas).
Regenerar é determinístico (sementes fixas): `build` reproduz o banco.

## 2. O que as medições viraram (regra → pattern)

Steps **0-indexados** em 16 por compasso, 2 compassos por pattern:

- **Kick four-on-the-floor** nos steps 0/4/8/12, velocity mais alta da
  bateria; nenhuma voz percussiva acima dele.
- **Bass antecipa em 3/7/11/15** (último 16º antes do beat): presença
  ~97% nesses steps — é o groove medido, não o offbeat.
- **Offbeat reto 2/6/10/14 é o ponto mais fraco** do perfil medido:
  probabilidade baixa no bass; hats é que ocupam entre beats.
- **Sobre o kick (0/4/8/12)** o bass quase não entra (rumble do kick
  dono ocupa); quando entra, é tônica curta.
- **Percussão metálica contínua em 16ºs com acento deslocado 1/6/13**
  (hat fechado/ride), clap em 4/12 fora do techno, hat aberto no 14,
  toms/cowbell nos 7/15 como virada curta.
- **Espectro grave dominante** (~2/3 da energia em 40–120 Hz, grave
  ~54–94 Hz): tônica do bass em MIDI 36–47 (C2–B2), blip uma oitava
  acima; médios vazios = nada de pad/lead competindo em 200–1000 Hz.
- **Shuffle 0**: grade reta, sem swing.

## 3. Eixos do banco

| Estilo | BPM | Modo | Densidade | Uso |
|---|---|---|---|---|
| techno | 133 | menor | 0,45 | abertura/transição, groove |
| transicao | 148 | menor | 0,60 | pista aquecendo |
| hard | 155 | frígio | 0,75 | padrão moderno medido |
| schranz | 160 | frígio | 0,90 | teto, percussão manda |

Peso (leve/médio/pesado/extremo) multiplica densidade (0,75–1,40),
velocity base (84–118) e os FX (§5). Bass: 4 estilos × 4 pesos × 3
variantes. Blip: 4 × 3 pesos × 2. Drums: 3 máquinas × 4 estilos × 2
pesos (médio/pesado).

**Papéis por máquina** (uma camada por máquina, um kick dono):
909 = kick dono + clap/hats/ride; 808 = camada complementar (rim,
clap, toms, cowbell; kick extra só no step 14 em hard/schranz, abaixo
do dono); 707 = percussão metálica (rim, hats, crash, tom agudo).

**Harmonia:** tonalidades menores Camelot 1A–12A rodando pelo banco
(índice traz `camelot`, `tonalidade`, `root_midi`). Graus do bass:
tônica domina (~65%), depois 8/5/b3/b6 e, no frígio, b2 como tensão;
b7/4 são raros. Notação no índice: grau por step, `.` = pausa,
`!` = accent (velocity +16/18), `~` = slide (overlap + portamento
CC65 no MIDI). Último step do 2º compasso sempre antecipa o loop na
tônica acentuada.

**Blips:** esparsos (4–13 notas/2 compassos conforme densidade),
oitava acima do bass, accent/slide mais frequentes — função stab/acid,
não melodia; domar nível para não furar o kick.

## 4. Script (reutilizável)

```bash
cd ~/workspace/hardtechno-midi-db
python3 hardtechno_midi_db.py build            # gera patterns+MIDIs+índice
python3 hardtechno_midi_db.py validate         # parse + contagem de notas
python3 hardtechno_midi_db.py analyze <arq>    # BPM/onset por step/bandas
python3 hardtechno_midi_db.py analyze <URL>    # idem via yt-dlp (se houver)
python3 hardtechno_midi_db.py stems <arq> <out># stems por filtro ffmpeg
```

- `analyze` local: decodifica com ffmpeg, BPM por autocorrelação do
  onset, perfil de onset nos 16 steps, energia por banda — comparável
  direto com o perfil medido (bass forte em 3/7/11/15, grave 40–120 Hz
  dominante). Com URL usa `yt-dlp -x` para áudio temporário, mede e
  **apaga**; sem yt-dlp no PATH, erro claro e nenhum download. Não
  baixar dezenas de vídeos: medir amostras pequenas, quota é real.
- `stems` é **recorte espectral por filtro** (grave 20–120, bass
  60–250, mid 800–4000, hat 6000+), não separação de fontes: serve
  para conferir onde cada camada mora e alimentar medição, não para
  extrair sample utilizável de faixa alheia.
- MIDI é escrito/parseado só com stdlib (sem mido): formato 1, PPQ 480,
  tempo e compasso na trilha meta, nome do pattern embutido.

## 5. Presets FX por estilo/peso (no `index.json: fx_presets`)

Valores de partida 0–127, ajustar medindo; efeito audível ou desligado
(amount 0 com automação reprova):

| Peso | DIST | PCF amount/res | Delay bass | Delay blip |
|---|---|---|---|---|
| leve | 12 | 35/40 | — | 3/16 |
| medio | 28 | 55/60 | — | 3/16 |
| pesado | 42 | 75/78 | ~97 ms slap, fb 35 | 3/16, fb 35 |
| extremo | 58 | 90/90 | ~94 ms slap, fb 48 | 3/16, fb 48 |

Delay só nas 303/stab, nunca na bateria. Delay do blip = 3/16 do BPM
do estilo (ex.: 290 ms a 155). PCF com automação de cutoff ao longo de
≤32 compassos; DIST sobe com o peso, sem esmagar o grave mono.

## 6. Como usar na composição/AI

1. Escolher era (BPM) e peso antes de compor; filtrar o índice por
   `estilo`/`peso`/`camelot` compatível com o kit (Camelot vizinho
   ±1 ou relativo maior para empilhar camadas).
2. Bass 303-2 = pattern `bass-*` na tônica do kick; blip 303-1 =
   `blip-*` mesma tonalidade; bateria = `drums909-*` dono +
   `drums707-*`/`drums808-*` como camada, nunca dois kicks donos.
3. Pattern é ponto de partida original: variar graus mantendo
   antecipação 3/7/11/15 e tônica dominante; girar patterns a cada
   ≤32 compassos; breakdown curto em 1/3 e/ou 2/3 sem arco de volume.
4. Conferir com `analyze` no render: grave 40–120 Hz ≈ 2/3, médios
   vazios, mono-compatível, LUFS/TP do alvo da skill de assinatura.
5. Expandir o banco = nova regra medida, não transcrição: medir
   amostra pequena, registrar a estatística, gerar variantes semeadas,
   `validate` e atualizar contagens aqui.
