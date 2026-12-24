# Preset master — Ambient / downtempo · Alto / club

Variante criada 15/12/2026 (ordem do dono: múltiplos presets por estilo a partir de conceitos públicos de plugins conhecidos). Base: `estilos/ambient-downtempo.md` (alvo club -13 LUFS) e `reborn-masterizacao` §6/§6.5. **Nenhum material proprietário copiado**: só o conceito público (manual/review) foi adaptado; todos os valores abaixo são nossos, derivados do alvo do estilo-base.

**Foco do estilo:** espaço, caudas longas e dinâmica ampla.

## Origem-conceito (crédito)

- FabFilter Pro-L 2 — estilos Aggressive/Punchy (quase-clipping, EDM/club) (conceito público do manual)
- iZotope Ozone Maximizer — soft clip + limiting multibanda (só a banda do pico recua) (conceito público)
- Waves L3 — maximizer multibanda (um threshold, atenuação repartida por banda) e LANDR High/Open, eMastered Punchy (conceitos públicos)

## Alvos

| Medida | Alvo |
|---|---|
| LUFS integrado (club) | **-11.5** (base -13 +1.5) |
| True peak | **-1.0 dBTP club / −1,0 dBTP streaming** |
| Streaming | −14 LUFS / −1 dBTP (segundo master, §2.3) |

## A cadeia master (valores)

| # | Bloco | Valores |
|---|---|---|
| 1 | EQ corretivo + dinâmico | HPF 30 Hz 12 dB/oct (abaixo do fundamental da raiz, §6.2); corte lama 250–400 Hz -2.5 dB; shelf de ar +2.0 dB @ 12 kHz; banda dinâmica (só atua no pico) onde o estilo fura, GR máx. 2 dB |
| 2 | Glue | Ratio 2.0:1; attack 10 ms; release auto/no BPM; GR 2.0 dB |
| 3 | Multibanda | Crossovers 120 Hz / 1000 Hz / 6000 Hz; banda grave GR 2.0 dB (attack 30–50 ms); demais bandas só onde o estilo pede |
| 4 | Saturação | 3.0 dB drive / 45% blend |
| 5 | Clipper | 1.0 dB dos picos mais altos |
| 6 | Imager | Mono abaixo de 90 Hz; width 115% |
| 7 | Limiter | agressivo/punchy, clipper compra loudness antes do limiter; teto -1.0 dBTP club / −1,0 streaming; GR máx. 3.0 dB; lookahead 1,5–3 ms |
| 8 | Dither | Só ao reduzir para 16-bit |

## Erro típico

- compressão achatando reverb/delay (o espaço é o som). Se o limiter passar de 3.0 dB de GR, o problema é mix/strip (§3/§7), não preset — não empurrar o teto.
