# BCD3000 no Live PA — tabelas completas

Fontes: manual oficial da Behringer (cap. 6, tabelas 6.1 a 6.8), `memory/dj-live-bcd.md` do Reborn-338, e o código do Reborn-338 em `crates/orb-live-pa/src/midi.rs` (`bcd_action`), `crates/orb-live-pa/src/bcd.rs` (banco FX e LEDs), `crates/orb-live-pa/src/performance.rs` (`apply_live`) e `crates/orb-live/src/app.rs` (`apply_midi_action`, `apply_learned_dj`). Commit de referência: `f883100` (2026-12-10). O binário do usuário, `live_0_o4s3.bin`, é o app `live` desse repositório.

## 1. O aparelho

Controladora DJ de 2007, descontinuada, com interface de áudio USB de 4 canais (24 bits), 2 decks, 3-band kill EQ por canal, faders, crossfader e talkover. Não tem conector MIDI de 5 pinos: tudo vai por USB. Botões mandam Note On ao apertar e Note Off ao soltar. Controles contínuos mandam Control Change. LEDs acendem com CC de entrada, valor 64 a 127 ligado e 0 a 63 desligado. Canal MIDI padrão: 1.

Áudio: Master nas saídas 1 e 2, fones nas saídas 3 e 4 (conforme o `.tsi` do usuário: Master Left 0, Right 1; Monitor Left 2, Right 3; 44,1 kHz).

## 2. Mapa do hardware — CCs contínuos

| CC | Controle | Tipo |
|---|---|---|
| 0 | Volume fader A | absoluto 0–127 |
| 1 | Crossfader A<>B | absoluto 0–127 |
| 2 | Volume fader B | absoluto 0–127 |
| 3 | EQ Low A (rotativo) | absoluto 0–127 |
| 4 | EQ Mid A (rotativo) | absoluto 0–127 |
| 5 | EQ High A (rotativo) | absoluto 0–127 |
| 6 | Gain A (rotativo) | absoluto 0–127 |
| 7 | EQ Low B (rotativo) | absoluto 0–127 |
| 8 | EQ Mid B (rotativo) | absoluto 0–127 |
| 9 | EQ High B (rotativo) | absoluto 0–127 |
| 10 | Gain B (rotativo) | absoluto 0–127 |
| 11 | Pitch fader A | absoluto 0–127 |
| 12 | Pitch fader B | absoluto 0–127 |
| 13 | FX Data 1 (rotativo) | absoluto 0–127 |
| 14 | FX Data 2 (rotativo) | absoluto 0–127 |
| 15 | FX Data 3 (rotativo) | absoluto 0–127 |
| 16 | FX Data 4 (rotativo) | absoluto 0–127 |
| 17 | Phones / PFL Mix (rotativo) | absoluto 0–127 |
| 18 | Jog wheel B | relativo: 63 = −1, 65 = +1 |
| 19 | Jog wheel A | relativo: 63 = −1, 65 = +1 |
| 99 | Jog acceleration (para o aparelho) | 0–63 desliga, 64–127 liga (padrão ligado) |
| 100 | Data Request (para o aparelho) | aparelho devolve o estado de knobs e faders |

## 3. Mapa do hardware — botões (notas, canal 1)

| Nota | Deck A | Nota | Deck B |
|---|---|---|---|
| 0 | Search << | 6 | Search << |
| 1 | Search >> | 7 | Search >> |
| 2 | Bend − | 8 | Bend − |
| 3 | Bend + | 9 | Bend + |
| 4 | Set Cue | 10 | Set Cue |
| 5 | Reloop | 11 | Reloop |
| 12 | Low Kill | 20 | Low Kill |
| 13 | Mid Kill | 21 | Mid Kill |
| 14 | High Kill | 22 | High Kill |
| 15 | Set Loop | 23 | Set Loop |
| 16 | Sync | 24 | Sync |
| 17 | Scratch | 25 | Scratch |
| 18 | **Play** | 26 | **Play** |
| 19 | **Cue** | 27 | **Cue** |

Botões compartilhados: 28 Key, 29 Ext In A, 30 Ext In B, 31 FX On, 32 FX ▼, 33 FX ▲, 34 Action/Tap, 35 Cue Select A, 36 Cue Select B.

Diferença para a BCD2000: na 2000, Play A/B são as notas 19/27 e Cue A/B são 18/26 — trocados em relação à 3000. O resto do mapa é o mesmo.

## 4. LEDs — CCs de entrada 1 a 25

Os LEDs do hardware são CCs 1 a 25. Os significados abaixo são os do Live PA atual (`bcd.rs::compute_leds`), e vários diferem do rótulo impresso no painel — isso é intencional no código.

| CC | LED no Live PA | CC | LED no Live PA |
|---|---|---|---|
| 1 | Gravando (Rec) | 14 | PCF desligado (invertido) |
| 2 | Modo song (playlist) | 15 | Sampler (707) mudo |
| 3 | TAP (pisca no beat) | 16 | 909 mudo |
| 4 | Foco em 808 | 17 | Cue A / instância A parada |
| 5 | Foco em 303-2 | 18 | Play A / instância A tocando |
| 6 | Foco em 303-1 | 19 | Scratch A |
| 7 | Playlist tem próxima faixa | 20 | Sync A / instância A sincronizada |
| 8 | Foco em 707 | 21 | Reloop A (retriggers) |
| 9 | Cue B | 22 | 808 mudo |
| 10 | Play B / instância B tocando | 23 | 303-2 mudo |
| 11 | Scratch B | 24 | 303-1 mudo |
| 12 | Sync B / instância B sincronizada | 25 | Modo Key (sintetizador) |
| 13 | Reloop B | | |

LEDs de Kill são o estado mudo do canal do instrumento em foco; os botões Search, Bend, Set Cue e Set Loop não têm LED.

## 5. O que o Live PA já faz com o BCD3000 (mapa embutido)

O mapa embutido (`bcd_action`) ignora o canal MIDI. Ele age sempre, separado do MIDI Learn.

### Controles contínuos

| CC | Controle | Ação no Live PA |
|---|---|---|
| 0 | Volume A | Ganho da instância A |
| 1 | Crossfader | **Sem função** |
| 2 | Volume B | Ganho da instância B |
| 3/4/5 | LOW/MID/HIGH A | Rotativo do instrumento em foco da instância A (ver §6) |
| 6 | GAIN A | Nível do canal MIX do instrumento em foco da instância A |
| 7/8/9 | LOW/MID/HIGH B | Rotativo do instrumento em foco da instância B |
| 10 | GAIN B | Nível do canal MIX do instrumento em foco da instância B |
| 11 | Pitch A | **MasterTempo**: 0–127 vira 60–200 BPM |
| 12 | Pitch B | **Shuffle**, nas duas instâncias |
| 13–16 | FX Data 1–4 | Parâmetros do banco FX do instrumento em foco (§6) |
| 17 | Phones Mix | **Sem função** (a ação existe, mas o despacho não faz nada) |
| 18 | Jog B | Passo relativo, conforme §7 |
| 19 | Jog A | Passo relativo, conforme §7 |

### Botões

| Nota | Botão | Ação no Live PA |
|---|---|---|
| 0/1 (A), 6/7 (B) | Search << / >> | Música anterior / próxima no catálogo da instância |
| 2/3 (A), 8/9 (B) | Bend − / + | Nudge: desloca a instância um beat para trás / para frente |
| 4 (A), 10 (B) | Set Cue | Liga/desliga o pattern em foco |
| 5 (A), 11 (B) | Reloop | Retrigger: volta ao início do compasso atual |
| 12/13/14 (A), 20/21/22 (B) | Kill Low/Mid/High | Mute do canal MIX do instrumento em foco (os três fazem a mesma coisa; 707 não tem canal e fica inerte) |
| 15 (A), 23 (B) | Set Loop | Liga/desliga o loop da instância |
| 16 (A), 24 (B) | Sync | Re-sincroniza a instância com a outra (o sync em si é automático, por clock externo) |
| 17 (A), 25 (B) | Scratch | Segurado: jog rola a posição; solto: jog volta a escolher foco |
| 18 (A), 26 (B) | Play | Toca / para a instância |
| 19 (A), 27 (B) | Cue | Pré-escuta (split cue); apertar de novo desliga; cuear uma desliga a outra |
| 28 | Key | Liga/desliga o modo de sintetizador por teclado (só modo e LED) |
| 29, 30 | Ext In A/B | **Sem função** |
| 31 | FX On | **Sem função** (status: sem caminho de toggle) |
| 32 | FX ▼ | Foco para o instrumento anterior |
| 33 | FX ▲ | Foco para o próximo instrumento |
| 34 | Action/Tap | Volta o foco para a 303-1 e calcula o tempo por TAP (100 ms a 2 s entre toques, 20–500 BPM) |
| 35 | Cue Select A | Foco no deck A (instância A) |
| 36 | Cue Select B | Foco no deck B (instância B) |

Atenção: o código mapeia a nota 32 (rótulo FX ▼) para próximo instrumento e a nota 33 (rótulo FX ▲) para anterior. Isso pode ser intencional ou uma inversão — testar no aparelho antes de afirmar que está errado.

### O que o Live PA não tem

Não há decks de DJ, crossfader, nem rádio: são duas instâncias Reborn lado a lado, com o mix fixo no centro e as duas audíveis. O sync segue clock MIDI externo quando presente; sem clock externo, o tempo vem do knob de tempo.

## 6. Foco e banco FX

Ordem do foco: 303-1 → 303-2 → 808 → 909 → 707 (sampler). Não volta no fim. Início: 303-1.

Rotativos LOW/MID/HIGH no instrumento em foco:
- 303-1 ou 303-2: LOW = Tune (ctrl 0), MID = Accent (ctrl 1), HIGH = Waveform (ctrl 2) do 303 em foco.
- 808 ou 909: LOW/MID/HIGH agem no Level da voz selecionada (slot 0 do banco FX).
- 707: sem controle de rotativo — inerte, com aviso na tela.

Banco FX (FX Data 1–4 → slots 0–3):
- 303-1/303-2: Cutoff, Resonance, EnvMod, Decay.
- 808/909: Level, Tune, Decay e Extra da voz selecionada (vários slots vazios).
- 707: Level, Tune e Decay da lane, mas inertes no Live PA v1.

GAIN (CC 6/10) é o nível do canal MIX do instrumento em foco; o 707 não tem canal MIX e fica inerte. Todos os rotativos e o banco FX passam por soft takeover: só valem quando o controle físico alcança o valor atual do software.

## 7. Jog

- Sem SCRATCH segurado: 303 → escolhe o pattern (0–31); 808 → escolhe a voz (0–11); 909/707 → escolhe a voz/lane (0–10).
- Com SCRATCH segurado: rola a posição, um beat por passo.
- Valores relativos: 63 = −1, 65 = +1; com aceleração ligada, giros rápidos mandam passos maiores na mesma direção.

## 8. MIDI Learn e `learn.json`

O Learn liga um CC a um alvo. Ele não liga notas de botões. Alvos de Knob e Button são controles de aparelhos da instância em foco; alvos de transporte e playlist são os controles DJ.

### Alvos DJ (códigos usados no arquivo)

`Play:A`, `Play:B`, `Cue:A`, `Cue:B`, `Sync:A`, `Sync:B`, `Pitch:A`, `Pitch:B`, `Gain:A`, `Gain:B`, `Jog:A`, `Jog:B`, `NudgeBack:A`, `NudgeBack:B`, `NudgeFwd:A`, `NudgeFwd:B`, `LoadPrev:A`, `LoadPrev:B`, `LoadNext:A`, `LoadNext:B`, `Xfade`, `Master`, `PlaylistNext`, `PlaylistPrev`, `EqLow:A`, `EqLow:B`, `EqMid:A`, `EqMid:B`, `EqHigh:A`, `EqHigh:B`.

Regras de disparo dos alvos DJ: botões agem no aperto, quando o CC chega a 64 ou mais; knobs usam o valor 0–127. Pitch = ±8%, Gain = 0–1, EQ = valor/127 × 2 (64 é plano), Jog relativo 65–127 = +1 e 1–63 = −1. `Xfade` não faz nada no Live PA. `Master` ajusta o ganho master do cabeçalho.

### Formato do `learn.json`

```json
{
  "anchors": [null, null, null, null, null],
  "cc": [
    {"cc": 1, "kind": 2, "device": 0, "ctrl": 0, "dj": "Master"},
    {"cc": 17, "kind": 2, "device": 0, "ctrl": 0, "dj": "PlaylistNext"}
  ]
}
```

- `anchors`: 5 posições, uma por aparelho (303-1, 303-2, 808, 909, sampler); `null` quando não aprendido.
- `kind`: 0 = Knob, 1 = Button, 2 = DJ.
- `device`: 0 Mixer, 1 Tb303_1, 2 Tb303_2, 3 Tr808, 4 Tr909, 5 Delay, 6 Distortion, 7 Pcf, 8 Compressor. Para `kind` 2, usar `device: 0` e `ctrl: 0`.
- `dj`: código do alvo DJ, obrigatório quando `kind` é 2.
- Local: `$HOME/.config/live/learn.json` no macOS/Linux, ou `$LIVE_DIR/learn.json` quando `LIVE_DIR` existe. Fazer backup do arquivo existente antes de substituir.

### O limite que decide tudo

O BCD3000 só manda CCs 0 a 19 (mais 99 e 100, que são de saída). Quase todos já são usados pelo mapa embutido, e um CC ligado nos dois dispara os dois. Os únicos CCs reaproveitáveis sem duplo disparo são o CC 1 (crossfader, sem função) e o CC 17 (Phones Mix, sem função). O `learn.json` pronto usa esses dois: CC 1 → Master, CC 17 → PlaylistNext. Qualquer outro CC aprendido vai disparar duas vezes.

## 9. Mapa Traktor `.tsi` do usuário — resumo

Arquivo: `Behringer_-_BCD3000.tsi`, 643.548 bytes, `Generic MIDI` versão 1.2.0 (C7414), 131 entradas (95 IN, 36 OUT). Áudio: Master 0/1, Monitor 2/3, 44,1 kHz, latência 512. Tabela completa em `~/workspace/your_files/BCD3000-Live-PA/bcd3000-traktor-tsi-decodificado.csv` (e `.json` no mesmo lugar). Decodificado com `py-ni-traktor-tsi`, ligando cada `CMAI` ao nome MIDI do `DCBM` pelo campo `midi_idx` (a ordem das listas não é a mesma).

Principais atribuições (canal 1, deck A = target 0, deck B = target 1):
- Play: notas 18 (F#0) / 26 (D1); LEDs: CC 18 / CC 10.
- Cue: notas 19 (G0) / 27 (D#1); LEDs: CC 17 / CC 9.
- Bend: notas 2/3 (A) e 8/9 (B); Seek: notas 0/1 (A) e 6/7 (B).
- EQ: Low CC 3/7, Mid CC 4/8, High CC 5/9; Kills nas notas 12/13/14 (A) e 20/21/22 (B), com LEDs CC 24/23/22 (A) e 16/15/14 (B).
- Volume CC 0/2, Crossfader CC 1, Gain CC 6/10, Tempo CC 11/12, Phones Mix CC 17.
- Sync notas 16/24; Keylock nota 28; Loop size notas 15/23 e 4/10; Loop active LEDs CC 21/13.
- Jog: CC 19/18 (cmd 225, relativo), Jog Touch notas 17/25, LEDs CC 19/11.
- FX Data CC 13–16 e botões FX notas 31–34 funcionam por Modifier: o Modifier 1, ligado pelas notas 35 (B1) e 36 (C2), escolhe o deck (valor 1 = A, 2 = B); os comandos 330 a 332 usam o Modifier 2, ligado pela nota 31 (G1). Os comandos 340 a 347, 350 a 355, 360, 330 a 332, 225 e 129 não constam na tabela moderna de comandos: pelo contexto são knobs e botões de FX Units do Traktor 3 LE — confirmar no Controller Manager antes de usar como referência.

## 10. Outros softwares

- **Mixxx**: tem mapeamento nativo da BCD3000 (`Behringer BCD3000.midi.xml`) e uma versão Advanced (`Behringer BCD3000 Advanced.midi.xml`), em `res/controllers/` do Mixxx. É o caminho mais pronto fora do Traktor.
- **VirtualDJ**: a BCD3000 era mapeada nativamente no VirtualDJ Pro 6/7; hoje depende de mapeamento genérico ou de mapas da comunidade, e o download de mapas antigos era restrito a usuários Pro registrados.
- **DJ ProMixer**: tem mapa `BEHRINGER BCD-3000.XML`, com Master nas saídas 1 e 2 e fones nas 3 e 4.
- **Serato, rekordbox, djay, Ableton**: sem suporte nativo conhecido para a BCD3000. Usar mapeamento MIDI genérico com a tabela de hardware das seções 2 e 3.
- **Áudio no Windows**: usar o driver ASIO da Behringer; no macOS/Linux, o aparelho aparece como dispositivo de áudio USB e MIDI por CoreMIDI/ALSA.

## 11. Solução de problemas

- Nada responde: verificar se o app mostra `BCD3000`, se a porta MIDI aparece no sistema, se o canal está em 1 e se o aparelho está numa porta USB 2.0. No Hackintosh do usuário, a porta certa é a 2 do EHC1 (0x1a), traseira.
- Knob só mexe depois de um tempo: soft takeover, não defeito.
- Play e Cue invertidos: o mapa está no modo BCD2000, ou o aparelho é uma 2000. Conferir a identificação da porta.
- LEDs com significado estranho: no Live PA vários LEDs são remapeados (§4); conferir a tabela, não o rótulo impresso.
- Jog pula ou anda para trás: conferir a aceleração (CC 99) e o modo relativo do software (63/65).
- Som congela ou trava no Windows: relatos de fórum atribuem ao chipset da placa de som embutida; usar o BCD só como controlador MIDI, com outra interface de áudio, costuma resolver.

## 12. Verificação em hardware — 10 dez 2026

Rodada com `scripts/bcd3000_probe.py` no Hackintosh (~60 s, porta
`BCD3000`). Log bruto em `references/bcd3000-probe-2026-12-10.log`
(1.874 linhas). Resultado: o mapa das seções 2 e 3 está confirmado
no aparelho.

- CC 100 (Data Request) funcionou: em 0,02 s o aparelho devolveu a
  posição atual de todos os CCs 0–17. Jogs e botões não respondem ao
  Data Request, como esperado.
- As 37 notas (0–36) foram apertadas e soltadas: Note On vel 127 +
  Note Off em todas. Notas 6/7 duas vezes, 29 duas, 30 três.
- Todos os CCs contínuos 0–17 mandaram. Varredura completa 0–127:
  FX Data 13–16, Phones Mix 17 e EQ High B 9. Varredura parcial:
  EQ A 3/4/5 e Gain 6/10 só foram mexidos para baixo a partir do
  centro; Pitch A 11 só entre 62–70, Pitch B 12 entre 40–66.
- O crossfader (CC 1) é liso nas varreduras lentas. Aos 34,59–34,64 s
  os valores pulam rápido entre 109 e 77–94: movimento manual rápido,
  não defeito — pote sujo daria picos aleatórios também nas
  varreduras lentas, e elas são monotônicas.
- Os knobs mandam 64 repetido ao passar pelo detente central: normal.
- Nenhuma mensagem fora do esperado (sem Program Change, sem CC fora
  de 0–17, sem nota fora de 0–36).

Ainda sem verificar no hardware: os jogs (CC 18/19 não foram girados
nesta rodada — rodar a sonda de novo girando os dois jogs e conferir
os valores 63/65) e os LEDs (o `--led-test` não foi rodado).

### Jogs — 10 dez 2026 (segunda rodada)

Log em `references/bcd3000-probe-jogs-2026-12-10.log` (561 linhas).
Os dois jogs funcionam, com e sem o Scratch segurado (notas 17/25):
CC 19 (Jog A) e CC 18 (Jog B) mandam valores relativos em torno de
64 — 63 = −1, 65 = +1, e a aceleração manda passos maiores conforme
a velocidade do giro: 62/66 (±2), 61/67 (±3), 60/68 (±4), 59/69
(±5). O Traktor (Jog Turn 120) e o Live PA leem esse relativo; o
valor 64 em si nunca aparece, porque o jog não tem posição absoluta.
O Data Request (CC 100) não devolve os jogs; o CC 19 = 63 que aparece
aos 0,02 s é o Elton já girando o jog quando a sonda abriu. Falta só
o `--led-test`.
