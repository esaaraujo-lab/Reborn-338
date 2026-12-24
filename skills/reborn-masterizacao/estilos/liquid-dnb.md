# Preset master — Liquid DnB (variante do DnB geral)

O DnB feito para a música respirar: pads/keys/vocal no centro, sub sine limpo e suave, reese rolante contido, topo aberto e arejado. 1,5 LU mais quieto que o DnB geral, o dobro de LRA — e o limiter é segurança, não instrumento de loudness. Base: `estilos/drum-and-bass.md` (preset DnB geral) e `reborn-masterizacao` §6. Fontes: Mixgraph, unveilmusic (DnB mix analysis), quantaramusic (mastering DnB), clearedtodrop.

## O som (o que o master tem que entregar)

- **Liquid (170–176 BPM, 174 comum):** acordes exuberantes, piano, Rhodes, cordas, pads e vocais soul sobre two-step rolante e baixo quente e redondo. O sub CANTA: segue a raiz de cada acorde em vez de ficar numa nota só.
- **Harmonia é o centro:** acordes de sétima menor e nona (m7, m9, maj9), progressões i–VI–III–VII e i–v–VI–III, mudanças a cada 1–2 compassos. Bateria nítida com swing e ghost notes. Nada de baixo distorcido agressivo aqui.
- **Diferença vs. DnB geral:** o DnB geral é feito para o break bater no club; o liquid é feito para a música respirar — 1,5 LU mais quieto, o dobro de LRA, e o limiter é segurança, não instrumento de loudness.

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **−8,5** (mais quieto que o DnB geral −7) |
| True peak | **−1 dBTP** |
| PLR | **9–11 dB** |
| LRA | **6–9 LU** |
| Crest factor | 8–10 dB |
| Correlação | > 0 (ideal +0,4 a +1,0) |
| Streaming | −14 LUFS / −1 dBTP (segundo master, `loudness-metering.md` §6) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo | HP 30 Hz; +0,5 dB ar 10 kHz; −1 dB 200–300 Hz para abrir espaço de pads/vocal |
| 2 | Glue (lento) | 2:1, attack 20–30 ms, release auto, GR 1 dB |
| 3 | Multibanda | Mínimo — só se houver problema por faixa |
| 4 | Saturação | 0,5–1 dB — mínima; a harmonia não pode ser embaçada |
| 5 | Clipper | 0,5–1 dB — mínimo |
| 6 | Imager | Mono abaixo de 120 Hz; width 100–115% — o pad pede largura, mas o sub fica mono |
| 7 | Limiter (transparente) | **GR 1–2 dB máx.**; teto −1 dBTP |
| 8 | Dither | Só ao reduzir para 16-bit |

## O que observar (erros típicos)

- **Harmonia esmagada:** se os acordes de 7ª e 9ª sumiram, o glue e o limiter estão pesados — o liquid vive da harmonia.
- **Sub que não canta:** o sub segue a raiz de cada acorde — se o sub ficou numa nota só, o problema é o arranjo, não o master.
- **Master de DnB geral aplicado aqui:** o DnB geral empurra o break; aqui o break acompanha. Se a bateria engoliu o pad, o master está pesado demais.
- **Sub e reese sempre em camadas separadas:** sub mono <100 Hz; reese com HP 100–150 Hz — se as duas camadas brigam, o corte de 200–300 Hz no EQ corretivo é o que separa.

## Camelot / roda de produção (revisão 14/12/2026)

- Relativo e progressões que andam (i–VI–III–VII); sub segue a raiz de cada acorde.
- Regra geral (§6.2 da skill): HPF do master abaixo do fundamental da raiz; crossover mono acima dele; preset não corrige kit fora da roda — mesma chave, ±1 ou relativo (`reborn-teoria-musical` §10).
