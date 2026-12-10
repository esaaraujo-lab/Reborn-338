# Live PA — `learn.json`

O Live PA (`orb-live`) já tem o mapa BCD3000 embutido no código
(`crates/orb-live-pa/src/midi.rs`): quase todos os CCs 0–19 e as 37 notas
já fazem alguma coisa. O que sobra livre para o MIDI Learn, sem duplo
disparo, são só o **CC 1 (crossfader)** e o **CC 17 (Phones Mix)** — o CC 17
só porque a ação embutida dele (`PhonesMix`) não faz nada no Live PA.

## O que este arquivo faz

- CC 1 (crossfader) → **Master** (volume geral do Live PA).
- CC 17 (Phones Mix) → **PlaylistNext** (avança a playlist da instância
  em foco). Dispara quando o knob passa de 64 para cima, e só de novo
  depois de voltar abaixo de 64 e subir outra vez.

## Como instalar

Fechar o Live PA, fazer backup de um `learn.json` que já exista e copiar
este arquivo para `~/.config/live/learn.json` (ou `$LIVE_DIR/learn.json`,
se a variável estiver definida). Reabrir com a BCD3000 ligada.

Para trocar o CC 17 para voltar a playlist, mudar `"PlaylistNext"` para
`"PlaylistPrev"`; para tirar, apagar a segunda entrada. O canal do Learn
no Live PA é o **1** (o BCD3000 já manda no 1 por padrão).

Validado contra as regras de `load_learn` (anchors com 5 nulos, kind 2 =
DJ). **Não testado com o aparelho nem rodando o app.**
