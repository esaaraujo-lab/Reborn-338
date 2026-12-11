#!/usr/bin/env python3
"""Gera o BCD3000-Traktor-v4.tsi a partir do .tsi original do Elton.

Uso:
    pip install py-ni-traktor-tsi
    python3 build_tsi_v4.py [origem.tsi] [saida.tsi]

A v4 e a v3 com navegacao no browser (o original nao e alterado).
Passos 1-3 sao os da v2/v3; o passo 4 e novo:

  1. Troca os IDs de comando da era Traktor 3 LE (129, 225, 330-332,
     340-347, 350-355, 360) pelos equivalentes modernos da tabela do
     py-ni-traktor-tsi (cmdr-editor). So o cmd_id muda; endereco MIDI,
     deck, condicoes de Modifier e o resto do CMAD ficam iguais, exceto
     onde a nota abaixo diz o contrario.
  2. Adiciona 10 entradas novas na camada shift (segurar FX On, que
     poe o Modifier 2 em 1): Load Prev/Next no Search, Loop In/Out no
     Set Cue/Reloop e Flux On no Sync, por deck.
  3. LEDs: os LEDs dos botoes FX ▲/▼ (CC 4/5) eram comandados por
     Effect Selector (362) e Beatjump (2380). O OUT de um comando
     seletor no Traktor devolve a posicao da selecao (indice do efeito
     / tamanho do salto), nao o estado do botao: o LED ficava aceso ou
     apagado conforme o efeito selecionado, sem relacao com o botao.
     Na v3 esses 4 OUTs (362 x2 + 2380 x2 por CC) viram 2 OUTs por CC
     com FX Unit On (369), clonando o CMAD do LED do FX On (CC 6): o
     trio FX ▲/▼/On acende junto quando a unidade de FX esta ligada.
     E o Flux On (2350), que e toggle, ganha LED: 2 OUTs novos no LED
     do Sync (CC 20/12), clonando o CMAD do LED do Sync (cmd 125). Os
     botoes Search, Set Cue e Reloop nao tem LED fisico, entao Load
     Prev/Next e Loop In/Out nao ganham LED; o LED do Loop (CC 21/13)
     continua seguindo o Loop Active (202).
  4. Browser (segurar FX On, camada shift): o jog A rola a lista de
     musicas (Browser List Select, 3200) e o jog B navega nas pastas
     (Browser Tree Select, 3328). Para o jog nao fazer as duas coisas
     ao mesmo tempo, as entradas originais do Jog Turn ganham a
     condicao Modifier 2 = 0 (so giram o jog sem o shift segurado).
     E o Load Prev/Next da v2 (Search + shift) virou Load Selected
     (3076): com o Browse disponivel, o certo e rolar ate a musica e
     carregar a selecionada no deck (Search A + shift = deck A,
     Search B + shift = deck B).

Traducao dos IDs antigos (inferencia documentada, verificar no
Controller Manager do Traktor depois de importar):
  129  -> 2302 Deck Flavor (seletor de entrada; botoes Ext In A/B)
  225  -> 120  Jog Turn (o Jog Touch 2187 ja estava certo no original)
  343/342/341/340 -> 366/367/368/365 FX Unit 1: Knob 1/2/3 + Dry/Wet
  360/350/351/352 -> 366/367/368/365 FX Unit 2: Knob 1/2/3 + Dry/Wet
  347  -> 369  FX Unit On (botao FX On)
  345  -> 362  Effect 1 Selector, Inc (FX ▲)
  346  -> 362  Effect 1 Selector, Dec (FX ▼)
  344  -> 2240 Beat Tap (botao Action/Tap)
  353  -> 2380 Beatjump, Dec (FX ▼ + FX On segurado)
  354  -> 2380 Beatjump, Inc (FX ▲ + FX On segurado)
  355  -> 2313 Quantize On (Action/Tap + FX On segurado)
  330/331/332 -> 362/363/364 Effect 1/2/3 Selector, Inc
       (FX Data 2/3/4 com FX On solto; inferencia, conferir)

Detalhe do formato: este arquivo usa CMAD de 100 bytes (era Traktor 3
LE); a biblioteca atual gera CMAD de 120 bytes. Por isso as entradas
novas CLONAM o CMAD de 100 bytes de uma entrada existente (o botao de
shift das linhas 104/106) em vez de usar os builders da biblioteca, e
o DDCB e remontado a mao para preservar o buraco no midi_idx 127 (o
DCBM original tem 131 entradas nas posicoes 0-126 e 128-131).

Condicao da camada shift: o arquivo nao documenta como o Modifier 2
e codificado, mas as linhas dos knobs da FX Unit 2 (98-103) sao o
padrao conhecido: elas so disparam com o FX On segurado, e sao as
unicas com os campos de condicao 2 em (valor 1, modificador 0). As
entradas novas copiam esses dois campos (vals[15]=1, vals[16]=0) sobre
o CMAD clonado. E inferencia a partir do proprio arquivo; conferir no
Controller Manager (colunas Modifier) depois de importar.
"""
import struct
import sys
from pathlib import Path

from traktor_tsi import parse_tsi, write_tsi
from traktor_tsi.tlv import build_tlv, find_chunk, parse_tlv
from traktor_tsi.strings import decode_utf16be_str, encode_utf16be_str

# cmd antigo -> (cmd novo, interaction nova ou None para manter)
CMD_SWAP = {
    129: (2302, 5),   # Deck Flavor, Inc (era 1)
    225: (120, None),  # Jog Turn
    343: (366, None), 342: (367, None), 341: (368, None), 340: (365, None),
    360: (366, None), 350: (367, None), 351: (368, None), 352: (365, None),
    347: (369, None),  # FX Unit On
    345: (362, 5),    # Effect 1 Selector, Inc (FX ▲)
    346: (362, 6),    # Effect 1 Selector, Dec (FX ▼)
    344: (2240, None),  # Beat Tap
    353: (2380, 6),   # Beatjump, Dec (FX ▼ + shift)
    354: (2380, 5),   # Beatjump, Inc (FX ▲ + shift)
    355: (2313, None),  # Quantize On
    330: (362, None), 331: (363, None), 332: (364, None),
}

# (nota MIDI, cmd novo, clone de qual linha: 'A' deck A / 'B' deck B)
# As linhas clonadas sao as 104 (deck A, shift) e 106 (deck B, shift).
# Na v4 o Load Prev/Next virou Load Selected (3076): com o Browse, o
# certo e rolar ate a musica e carregar a selecionada.
NEW_ENTRIES = [
    (0, 3076, "A"),   # Search << A + shift -> Load Selected deck A
    (1, 3076, "A"),   # Search >> A + shift -> Load Selected deck A
    (6, 3076, "B"),   # Search << B + shift -> Load Selected deck B
    (7, 3076, "B"),   # Search >> B + shift -> Load Selected deck B
    (4, 2392, "A"),   # Set Cue A + shift -> Loop In
    (10, 2392, "B"),  # Set Cue B + shift -> Loop In
    (5, 2393, "A"),   # Reloop A + shift -> Loop Out
    (11, 2393, "B"),  # Reloop B + shift -> Loop Out
    (16, 2350, "A"),  # Sync A + shift -> Flux On
    (24, 2350, "B"),  # Sync B + shift -> Flux On
]

NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def note_name(note):
    return f"{NOTE_NAMES[note % 12]}{note // 12 - 1}"


def patch_cmad(cmad100, interaction=None, target=None):
    vals = list(struct.unpack(">25I", cmad100))
    if interaction is not None:
        vals[2] = interaction
    if target is not None:
        vals[3] = target
    return struct.pack(">25I", *vals)


def main():
    src = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(
        "mappings/traktor/Behringer_-_BCD3000.tsi")
    dst = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(
        "mappings/traktor/BCD3000-Traktor-v4.tsi")
    blob = parse_tsi(str(src))
    diom = find_chunk(parse_tlv(blob), "DIOM")
    devs = find_chunk(parse_tlv(diom), "DEVS")
    devi = find_chunk(parse_tlv(devs, offset=4), "DEVI")
    _, off = decode_utf16be_str(devi, 0)
    ddat = find_chunk(parse_tlv(devi, offset=off), "DDAT")
    ddcb = None
    for tag, payload, _ in parse_tlv(ddat):
        if tag == "DDCB":
            ddcb = payload
    cmas = find_chunk(parse_tlv(ddcb), "CMAS")
    cmais = parse_tlv(cmas, offset=4)
    dcbm = find_chunk(parse_tlv(ddcb), "DCBM")
    names_by_pos = {}
    for _, p, _ in parse_tlv(dcbm, offset=4):
        idx = struct.unpack(">I", p[:4])[0]
        name, _ = decode_utf16be_str(p, 4)
        names_by_pos[idx] = name
    names_by_note = {}
    for name in names_by_pos.values():
        if name.startswith("Ch01.Note."):
            names_by_note[name[10:]] = name

    # CMADs modelo para as entradas novas (linhas 104/106 do original).
    cmad_template = {}
    new_cmais = []
    for i, (_, pay, _) in enumerate(cmais):
        midi_idx, mtype, cmd = struct.unpack(">III", pay[:12])
        cmad = pay[20:120]
        assert len(cmad) == 100, f"CMAD com {len(cmad)} bytes na linha {i}"
        if i in (104, 106):
            cmad_template["A" if i == 104 else "B"] = cmad
        new_cmd, new_inter = CMD_SWAP.get(cmd, (None, None))
        if new_cmd is None:
            new_cmais.append(pay)
            continue
        # A troca de interaction so vale para IN; OUT mantem o modo 8.
        cmad2 = patch_cmad(cmad,
                           interaction=new_inter if mtype == 0 else None)
        header = struct.pack(">III", midi_idx, mtype, new_cmd)
        new_cmais.append(header + pay[12:20] + cmad2)
        print(f"linha {i:3d} midi_idx {midi_idx:3d} "
              f"cmd {cmd:4d} -> {new_cmd:4d}"
              + (f" interaction -> {new_inter}" if new_inter else ""))

    next_idx = max(names_by_pos) + 1
    for note, cmd, deck in NEW_ENTRIES:
        name = names_by_note[note_name(note)]
        cmad = bytearray(cmad_template[deck])
        # A porta da camada shift: os mesmos campos de condicao 2 das
        # linhas 98-103 (FX Unit 2), que so disparam com o FX On segurado.
        vals = list(struct.unpack(">25I", bytes(cmad)))
        vals[15] = 1  # Cond2Value = 1 (Modifier 2 em 1)
        vals[16] = 0  # Cond2ModifierCmd = 0 (como nas linhas 98-103)
        cmad = struct.pack(">25I", *vals)
        header = struct.pack(">III", next_idx, 0, cmd)
        new_cmais.append(header + build_tlv("CMAD", cmad))
        names_by_pos[next_idx] = name
        print(f"nova   midi_idx {next_idx:3d} {name} cmd {cmd} (clone {deck})")
        next_idx += 1

    # Passo 3 (v3): corrige os LEDs.
    # Modelos: CMAD do LED do FX On (CC 6, cmd 369) por target, e CMAD
    # do LED do Sync (CC 20/12, cmd 125) por target, com seus midi_idx.
    idx_by_name = {v: k for k, v in names_by_pos.items()}
    fxon_cmad = {}
    sync_cmad = {}
    sync_idx = {}
    for raw in new_cmais:
        midi_idx, mtype, cmd = struct.unpack(">III", raw[:12])
        if mtype != 1:
            continue
        vals = struct.unpack(">25I", raw[20:120])
        if cmd == 369:
            fxon_cmad[vals[3]] = raw[20:120]
        elif cmd == 125:
            sync_cmad[vals[3]] = raw[20:120]
            sync_idx[vals[3]] = midi_idx
    fixed = []
    for raw in new_cmais:
        midi_idx, mtype, cmd = struct.unpack(">III", raw[:12])
        name = names_by_pos.get(midi_idx, "")
        vals = struct.unpack(">25I", raw[20:120])
        # LED do FX ▲/▼ (CC 4/5): o OUT 2380 (Beatjump + shift) some;
        # o OUT 362 (Effect Selector) vira 369 com o CMAD do LED do
        # FX On do mesmo deck. Fica 1 OUT por (CC, deck).
        if mtype == 1 and name in ("Ch01.CC.004", "Ch01.CC.005"):
            if cmd == 2380:
                print(f"led    descarta OUT {name} cmd 2380 "
                      f"(target {vals[3]})")
                continue
            if cmd == 362:
                header = struct.pack(">III", midi_idx, mtype, 369)
                fixed.append(header + raw[12:20] + fxon_cmad[vals[3]])
                print(f"led    OUT {name} cmd 362 -> 369 "
                      f"(target {vals[3]})")
                continue
        fixed.append(raw)
    new_cmais = fixed
    # LED do Flux On: 2 OUTs novos no LED do Sync, cmd 2350.
    for target in (0, 1):
        header = struct.pack(">III", sync_idx[target], 1, 2350)
        new_cmais.append(header + build_tlv("CMAD", sync_cmad[target]))
        print(f"led    novo OUT {names_by_pos[sync_idx[target]]} "
              f"cmd 2350 Flux On (target {target})")

    # Passo 4 (v4): browser na camada shift.
    # Acha os CMADs dos jogs (Jog Turn, cmd 120) para clonar.
    jog_cmad = {}
    jog_idx = {}
    for raw in new_cmais:
        midi_idx, mtype, cmd = struct.unpack(">III", raw[:12])
        if mtype == 0 and cmd == 120:
            name = names_by_pos.get(midi_idx, "")
            jog_cmad[name] = raw[20:120]
            jog_idx[name] = midi_idx
    # Trava o Jog Turn com Modifier 2 = 0 (cond2: valor 0, mod 0),
    # para o jog nao buscar na musica enquanto navega no browser.
    gated = []
    for raw in new_cmais:
        midi_idx, mtype, cmd = struct.unpack(">III", raw[:12])
        if mtype == 0 and cmd == 120:
            vals = list(struct.unpack(">25I", raw[20:120]))
            vals[15] = 0  # Cond2Value = 0 (Modifier 2 em 0)
            vals[16] = 0  # Cond2ModifierCmd = 0
            gated.append(raw[:12] + raw[12:20]
                         + struct.pack(">25I", *vals))
            print(f"browser jog {names_by_pos.get(midi_idx)} "
                  f"Jog Turn com M2=0")
        else:
            gated.append(raw)
    new_cmais = gated
    # Jog A + shift rola a lista (3200), jog B + shift navega nas
    # pastas (3328). Clonam o CMAD do proprio jog (encoder relativo,
    # mesma sensibilidade) com cond2 M2=1 e target 0 (browser e global).
    for name, cmd, label in (("Ch01.CC.019", 3200, "Browser List Select"),
                             ("Ch01.CC.018", 3328, "Browser Tree Select")):
        vals = list(struct.unpack(">25I", jog_cmad[name]))
        vals[15] = 1  # Cond2Value = 1 (Modifier 2 em 1)
        vals[16] = 0  # Cond2ModifierCmd = 0
        vals[3] = 0   # target 0 (browser e global, sem deck)
        cmad = struct.pack(">25I", *vals)
        header = struct.pack(">III", next_idx, 0, cmd)
        new_cmais.append(header + build_tlv("CMAD", cmad))
        names_by_pos[next_idx] = name
        print(f"browser nova midi_idx {next_idx:3d} {name} cmd {cmd} "
              f"({label})")
        next_idx += 1

    # Remonta o DDCB a mao: CMAS com as 141 entradas e DCBM com uma
    # entrada por midi_idx, preservando o buraco no 127 com um nome
    # sem uso (nenhuma entrada aponta para ele).
    top = max(names_by_pos)
    if 127 not in names_by_pos:
        names_by_pos[127] = "Ch01.CC.127"
    cmas_inner = struct.pack(">I", len(new_cmais))
    for raw in new_cmais:
        cmas_inner += build_tlv("CMAI", raw)
    dcbm_inner = struct.pack(">I", top + 1)
    for i in range(top + 1):
        entry = struct.pack(">I", i) + encode_utf16be_str(names_by_pos[i])
        dcbm_inner += build_tlv("DCBM", entry)
    new_ddcb = build_tlv("DDCB", build_tlv("CMAS", cmas_inner)
                         + build_tlv("DCBM", dcbm_inner))

    # Reconstroi o blob trocando so o DDCB (o resto do arquivo fica igual).
    from traktor_tsi.tsi import rebuild_tsi
    new_blob = rebuild_tsi(
        blob, new_ddcb,
        "BCD3000 Traktor v4 - mapa modernizado para Traktor Pro 3/4 "
        "com LEDs corrigidos e navegacao no browser (ver README.md). "
        "Original: Generic MIDI 1.2.0 C7414.")
    write_tsi(new_blob, str(dst), str(src))
    print(f"{len(new_cmais)} entradas, {top + 1} DCBM -> {dst}")


if __name__ == "__main__":
    main()
