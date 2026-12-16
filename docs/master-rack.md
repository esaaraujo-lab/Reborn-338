# Master Rack adaptado (deenbee) — análise de presets e fase 1

Elton, 15/12/2026 22:01–22:02: Master Rack do Danubio (deenbee,
OpenRB-338-F38, GPL-3.0 — crédito) adaptado, presets nossos + dele;
BCSH já temos (não duplicar); Live PA com desk texture + 1 master
rack na soma.

## O que já tínhamos (não duplicado)

A cadeia dele: Trim → Sub Clean → EQ 6 bandas M/S → Stereo → Vinyl →
BCSH → saturação → comp bus → limiter → meter LUFS/correlação.
A metade de trás já era nossa: F38-BCSH (chunk `BCSH`), master bus
(glue, multiband, saturador, clipper, imager, limiter true-peak,
chunk `MBUS`) e meter LUFS/correlação. Duplicar daria dois
saturadores/limitadores brigando. O rack entra como **camada frontal
editável** que faltava: Trim, Sub Clean 24 dB/oit, EQ 6 bandas
stereo/mid/side com cortes, Stereo (largura + grave mono) e Vinyl
(cápsulas, crackle/hiss/rumble, wow/flutter, wear, seed fixa =
render repetível), antes do BCSH e do master bus existentes.
Settings no chunk `MRCK` (JSON versionado; sem chunk = desligado =
bit-exact, o frame nem entra). Nomes ORB-* viraram RBR-*.

## Presets dele × nossos 38: encaixam, somam

Nossos 38 (14 embutidos + biblioteca online; expandidos a 71 por estilo em 15/12) são **por gênero**,
calibrados por LUFS/TP com multiband e clipper. Os dele são **por
caráter/função** — eixo ortogonal, não substituto:

| Dele | Nosso mais perto | Relação |
|---|---|---|
| Console Glue (TG) | — (Dub Techno/Melodic são gênero) | novo: cola de console |
| Acid Club Punch | Acid | complementar e oposto: ele realça presença do 303 (+2,5 dB 3 kHz), nosso Acid contém a ressonância (−4,5 dB 2,5 kHz) |
| 90s Warehouse Rave | Hard Techno/Schranz | soma: mais quente (drive 5, +4 dB limiter) que o calibrado |
| Wide & Loud (Club) | Trance/Electro (largura) | novo: EQ mid/side de verdade, que nosso bus não tem |
| Clean & Transparent | Minimal Deep/Liquid DnB | sobrepõe em intenção, valores diferentes (1,5:1, shelves leves) |
| Warm Analog Tape | Lo-Fi | soma: fita no master, não lo-fi de gênero |
| 12 EQ (808 Sub Boom, 909 Punch, Acid Bite, Telephone…) | — | novos: por máquina/efeito, nosso EQ do bus é corretivo 2 picos+shelf |
| 9 Vinyl (Dusty Crate, Shellac 78…) | — | novos: não tínhamos superfície de vinil |

Tradução dos 6 de rack: parte frontal no rack, saturação/comp/
limiter no master bus (drive lido como dB; multiband/clipper/EQ/
imager do bus em bypass, pois a cadeia dele não os tem). Perdas
declaradas: warmth da saturação, knee e mix paralelo do comp,
auto-release vira 250 ms. Preset nosso continua aplicando só o bus;
preset dele aplica rack+bus; EQ/vinyl substituem só a unidade.

## Fase 1 (esta branch)

- Engine `master_rack.rs` (DSP próprio, f64, sem alocação no RT),
  ligado no frame antes do BCSH: paridade standalone/web/plugin
  pela settings box + chunk `MRCK` no `.rbs` (stock ignora; export
  padrão remove). Off = bit-exact (teste).
- Janela Master: seção Master Rack com liga/desliga, preset do rack
  (7), Trim, Sub Clean, preset de EQ (12), largura/grave mono,
  Vinil + preset (9). Knobs por banda/módulo e curva arrastável:
  fase 2 (UI), junto do FLIP RACK se aprovado.
- Live PA: desk texture na mesa do Live (mesmo eixo do standalone,
  sem Houndstooth, persistida) + **1 Master Rack na soma** das duas
  instâncias (preset de fábrica, seletor na gaveta do topo,
  persistido; desligado = soma bit-exact). Nativo; o grafo web
  ignora, como já ignora o EQ por instância — declarado.
- VST: o rack soa pela settings box/chunk da música; parâmetros
  novos apensados após os 417 = fase 2 declarada.
- Export 24-bit pelo rack: fase 2 (export atual já passa pelo
  frame, logo pelo rack quando ligado).
