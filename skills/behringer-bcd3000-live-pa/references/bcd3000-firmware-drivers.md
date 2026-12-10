# BCD3000 — firmware, drivers e mapa completo

Pesquisa feita em 10/12/2026, verificada contra o manual oficial, o `.tsi`
decodificado do Elton e `memory/dj-live-bcd.md`.

## Firmware — veredito: não existe atualização

Não há firmware atualizável para a BCD3000. Não há nenhuma atualização de
firmware publicada, nenhuma ferramenta de flash e nenhuma versão de firmware
documentada.

- O manual oficial (edições de 2010, 2012 e 2013) não menciona firmware
  nenhuma vez em 16 páginas. O único software mencionado é o driver USB e
  o Traktor 3 LE incluso.
- Tudo o que a Behringer publicou foram **drivers USB de áudio/MIDI**.
- O produto foi descontinuado e a página oficial
  `behringer.com/EN/Products/BCD3000.aspx` não existe mais.
- O mapa MIDI é fixo no hardware. O único "modo" que existe é o
  **GLOBAL MODE (B-DJ x ADVANCED)**, trocado na aba MIDI do painel de
  controle do driver no Windows — não é firmware, e só muda se o botão é
  momentâneo ou trava (liga/desliga a cada aperto).

Conclusão prática: não há nada para "buscar de firmware" — o trabalho é
mapear o que o aparelho já envia, que é fixo e está todo no manual, cap. 6.

## Drivers

| Versão | Data | Sistema | Observações |
|---|---|---|---|
| 1.2.0.0 | 28/09/2008 | Windows XP/Vista (32 bits) | Driver original do CD |
| 1.3.4.0 | 05/08/2010 | Windows XP/Vista/7 **32 bits** | Último driver lançado. **Sem suporte a Windows 7 64 bits para MIDI** |

- Hardware ID: `USB\VID_1397&PID_00BF`.
- **macOS e Linux: não precisam de driver.** O aparelho é class-compliant:
  MIDI via CoreMIDI/ALSA e áudio via USB Audio. É por isso que ele funciona
  no Hackintosh do Elton (macOS 15.8, porta EHC1).
- **Windows moderno (10/11):** não há driver oficial. Saídas: driver 1.3.4.0
  em modo de compatibilidade (32 bits, sem garantia), **ASIO4ALL** só para o
  áudio (sem PFL/cue nos fones), ou usar o aparelho só como controlador MIDI
  com outra interface de áudio.
- Problemas conhecidos nos fóruns do VirtualDJ: o chipset da placa de som
  embutida causa travamentos em muitos PCs (recomendação: usar o aparelho só
  como MIDI); conflito com adaptador Wi-Fi ligado; jog wheels não são
  sensíveis ao toque (só giram — param a música enquanto giram, não seguram
  como vinil).

Fontes: [DriverMax 1.3.4.0](https://www.drivermax.com/Behringer-BCD3000-V1_3_4_0-Behringer-USB-VID-1397-PID-00BF-1_3_4_0-2010-08-05-1748586-driver.htm),
[Outbyte 1.3.4.0](https://outbyte.com/drivers/sound-cards/behringer/behringer-bcd3000-v1-3-4-0/),
[fórum VirtualDJ — driver 1.3.4 beta Win7](https://virtualdj.com/forums/126828/Old_versions/Windows_7_with_bcd3000__new_driver_1_3_4_beta_available_.html).

## Mapa completo do hardware (manual, cap. 6)

Canal padrão: **1**. Botões mandam Note On ao apertar e Note Off ao soltar.
Sem conector MIDI de 5 pinos — tudo por USB.

### Controles contínuos — 20 CCs

| CC | Controle | CC | Controle |
|---|---|---|---|
| 0 | Volume fader A | 10 | Gain B (rotativo) |
| 1 | Crossfader A<>B | 11 | Pitch fader A |
| 2 | Volume fader B | 12 | Pitch fader B |
| 3 | EQ Low A | 13 | FX Data 1 |
| 4 | EQ Mid A | 14 | FX Data 2 |
| 5 | EQ High A | 15 | FX Data 3 |
| 6 | Gain A (rotativo) | 16 | FX Data 4 |
| 7 | EQ Low B | 17 | Phones / PFL Mix |
| 8 | EQ Mid B | 18 | Jog wheel B (relativo) |
| 9 | EQ High B | 19 | Jog wheel A (relativo) |

Jogs: valores relativos — **63 = −1, 65 = +1** (girar rápido manda passos
maiores com a aceleração ligada).

### Botões — 37 notas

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

Compartilhados: **28** Key, **29** Ext In A, **30** Ext In B, **31** FX On,
**32** FX ▼, **33** FX ▲, **34** Action/Tap, **35** Cue Select A,
**36** Cue Select B.

Diferença para a BCD2000: na 2000, Play A/B são as notas 19/27 e Cue A/B
são 18/26 — trocados. O resto é igual.

### LEDs — 25 CCs de saída (0–63 apaga, 64–127 acende)

| CC | LED | CC | LED |
|---|---|---|---|
| 1 | Cue Select B | 14 | High Kill B |
| 2 | Cue Select A | 15 | Mid Kill B |
| 3 | Action/Tap | 16 | Low Kill B |
| 4 | FX ▲ | 17 | Cue A |
| 5 | FX ▼ | 18 | Play A |
| 6 | FX On | 19 | Scratch A |
| 7 | Ext In B | 20 | Sync A |
| 8 | Ext In A | 21 | Reloop A |
| 9 | Cue B | 22 | High Kill A |
| 10 | Play B | 23 | Mid Kill A |
| 11 | Scratch B | 24 | Low Kill A |
| 12 | Sync B | 25 | Key |
| 13 | Reloop B | | |

Sem LED: Search, Bend, Set Cue e Set Loop.

### Comandos especiais (canal 1)

- **CC 100 (para o aparelho) — Data Request:** o aparelho devolve o estado
  atual de todos os knobs e faders (não das wheels nem dos botões). O app
  deve enviar ao conectar.
- **CC 99 (para o aparelho) — aceleração do jog:** 0–63 desliga, 64–127
  liga (padrão ligado). Com Scratch ativado, a aceleração desliga sozinha.
- **Program Change 0/1 — entrada analógica A:** PC 0 = Phono A In,
  PC 1 = Mic In. Não é controle DJ.

Áudio: interface 4 canais, 24 bits, 44,1 kHz; Master nas saídas 1–2,
fones nas saídas 3–4; 2 pré-amplificadores phono (um chaveável para CD) e
pré de microfone XLR.

## O `.tsi` do Elton — o que tem e o que falta

Base: `mappings/traktor/bcd3000-traktor-tsi-decodificado.csv` (131 entradas,
decodificação corrigida por `midi_idx`).

### Cobertura de endereços: completa

**20 de 20 CCs** têm entrada (IN). **37 de 37 notas** têm entrada (IN).
**25 de 25 LEDs** têm saída (OUT). Total: 95 IN + 36 OUT = 131. Nenhum botão,
knob, fader, jog ou LED está sem linha no `.tsi`.

### O que falta de verdade

**a) 56 das 131 linhas (43%) usam IDs de comando que não existem em nenhuma
tabela moderna de comandos do Traktor.** São IDs da era Traktor 3 LE. Por
contexto (endereço MIDI + condição de Modifier), a inferência é:

| IDs | Linhas | Inferência (a confirmar) |
|---|---|---|
| 340–343 | CC 13–16, com Modifier 1 = deck A/B | Knobs 1–4 da FX Unit 1 |
| 344–347 | Notas 31–34 + LEDs CC 3–6 | Botões 1–4 da FX Unit 1 |
| 350–352, 360 | CC 14–16 e CC 13, com Modifier 1 | Knobs da FX Unit 2 |
| 353–355 | Notas 32–34 + LEDs CC 3–5 | Botões da FX Unit 2 |
| 330–332 | CC 14–16, com Modifier 2 (= FX On segurado) | Knobs de FX na camada do Modifier 2 |
| 225 | CC 18/19 (jogs) | Jog Turn (no moderno seria o ID 120) |
| 129 | Notas 29/30 (Ext In A/B) + LEDs CC 7/8 | Seletor de entrada (phono/mic) |

Sem a tabela de comandos do Traktor 3 LE (ou sem abrir o arquivo no
Controller Manager do Traktor 3 LE), esses nomes são inferência. Como o
arquivo é da era 3 LE, importar no Traktor Pro 3/4 pode ignorar ou quebrar
silenciosamente essas linhas de FX.

**b) Funções de DJ moderno que o `.tsi` não tem:**
- **Load / navegação do browser:** os botões Search (notas 0/1, 6/7)
  mapeiam para Seek Position, não para carregar faixa nem navegar na lista.
- **Hotcues:** nenhum. **Flux, Quantize, Master Tempo, Key Adjust:** nenhum
  (só Keylock liga/desliga, nota 28). **Loop In/Out e Beatjump:** não há
  (só Loop Size Select+Set e Loop Active). **Dry/Wet e FX Unit On/Off:**
  não identificáveis por nome (provavelmente entre os IDs desconhecidos).
- **Master Volume / Monitor Volume:** não mapeados (não há knob físico
  para isso no aparelho — lacuna do hardware, não do arquivo).

**c) Comportamentos da época, não erros:**
- Os botões **Set Cue (notas 4/10)** mapeiam para Monitor Cue On (PFL),
  não para marcar cue point.
- Os botões **Cue Select A/B (notas 35/36)** têm função dupla: definem o
  Modifier 1 (deck A/B) e disparam Send Monitor State. O **FX On (nota 31)**
  também é duplo: dispara o botão de FX e define o Modifier 2 enquanto
  segurado.

**d) Coisas que nunca podem estar num `.tsi`:**
- **CC 99 e CC 100** (aceleração do jog e data request) — o Traktor não tem
  comando para enviá-los; o app tem que mandar ao conectar. O Live PA já faz.
- **Program Change 0/1** (phono/mic) — no Traktor, o equivalente é o
  comando 129 nos botões Ext In.

### Proposta de `.tsi` completo (IDs modernos do Traktor Pro)

Usar os botões/funções que hoje estão ociosos ou duplicados, sem quebrar o
que já existe. IDs da lista do ivanz (Traktor Pro 2.x, mesmos nomes no Pro 3/4):

- Search << / >> (notas 0/1, 6/7): manter Seek, e acrescentar
  **Load Previous/Next (2177/2176)** numa camada de Modifier.
- FX Data + FX On/▼/▲/Action: re-mapear com nomes modernos —
  **Knob 1–3 (366–368), Button 1–3 (370–372), Unit On (369), Dry/Wet (365),
  Effect 1–3 Selector (362–364), FX Unit Mode Selector (2301)** —
  substituindo os IDs 340–355 não identificados.
- Jogs (CC 18/19): **Jog Turn (120)** no lugar do 225, com
  **Jog Touch On (2187)** já presente.
- Adicionar: **Beat Tap / TAP tempo (2240 ou 2469)**, **Quantize On (2313)**,
  **Flux Mode (2350)**, **Loop In/Set Cue (2392) / Loop Out (2393)**,
  **Beatjump (2380)**, **Key Adjust (402)**, **Deck Flavor (2302)**.
- Manter os 25 LEDs com OUT e o Send Monitor State nas notas 35/36.

## Fontes

- Manual oficial BCD3000, cap. 6: [manua.ls p. 13](https://www.manua.ls/behringer/b-control-deejay-bcd3000/manual?p=13),
  [manua.ls p. 14](https://www.manua.ls/behringer/b-control-deejay-bcd3000/manual?p=14),
  [PDF iFixit](https://www.ifixit.com/Document/qAALmHyB3R3AMpVO/B-CONTROL-DEEJAY-BCD3000-User-Manual.pdf)
- Mixxx: [manual 2.5](https://manual.mixxx.org/2.5/it/hardware/controllers/behringer_bcd3000),
  [wiki de compatibilidade](https://github.com/mixxxdj/mixxx/wiki/Hardware-Compatibility)
- VirtualDJ: [hardware BCD-3000](https://autoupdate.virtualdj.com/products/hardware.html?model=BCD3000)
- Formato TSI e lista de comandos: [ivanz/TraktorMappingFileFormat](https://github.com/ivanz/TraktorMappingFileFormat),
  [Traktor Commands List](https://github.com/ivanz/TraktorMappingFileFormat/wiki/Traktor-Commands-List)
- DJ ProMixer: [BCD-3000](https://djpromixerblog.com/2015/05/26/behringer-bcd-3000/)
