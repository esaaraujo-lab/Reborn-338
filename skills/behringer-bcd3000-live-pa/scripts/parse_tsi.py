#!/usr/bin/env python3
"""Decodifica um mapa Traktor .tsi (BCD3000 ou outro Generic MIDI).

Uso:
    pip install py-ni-traktor-tsi
    python3 parse_tsi.py Behringer_-_BCD3000.tsi saida.json

Regra principal: cada entrada CMAI carrega um midi_idx, e o nome MIDI
(nota ou CC) vem da entrada DCBM cujo primeiro campo e esse mesmo
midi_idx. As duas listas NAO estao na mesma ordem no arquivo, entao
nao se pode parear por posicao. Ha um buraco conhecido neste arquivo:
o midi_idx 127 nao existe (a lista vai de 126 para 128).
"""
import json
import struct
import sys
from pathlib import Path

from traktor_tsi import parse_tsi
from traktor_tsi.tlv import find_chunk, parse_tlv
from traktor_tsi.strings import decode_utf16be_str
import traktor_tsi.constants as C


def cmd_name(cmd_id):
    names = [k for k, v in vars(C).items()
             if k.startswith("CMD_") and v == cmd_id]
    return "|".join(names) if names else f"CMD_{cmd_id}"


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    blob = parse_tsi(str(src))
    diom = find_chunk(parse_tlv(blob), "DIOM")
    devs = find_chunk(parse_tlv(diom), "DEVS")
    devi = find_chunk(parse_tlv(devs, offset=4), "DEVI")
    _, off = decode_utf16be_str(devi, 0)
    ddat = find_chunk(parse_tlv(devi, offset=off), "DDAT")
    for tag, payload, _ in parse_tlv(ddat):
        if tag != "DDCB":
            continue
        cmas = find_chunk(parse_tlv(payload), "CMAS")
        cmais = parse_tlv(cmas, offset=4)
        dcbm = find_chunk(parse_tlv(payload), "DCBM")
        midi_by_idx = {}
        for _, p, _ in parse_tlv(dcbm, offset=4):
            idx = struct.unpack(">I", p[:4])[0]
            name, _ = decode_utf16be_str(p, 4)
            midi_by_idx[idx] = name
        rows = []
        for i, (_, pay, _) in enumerate(cmais):
            midi_idx, mtype, cmd = struct.unpack(">III", pay[:12])
            cmad = pay[12 + 8:12 + 8 + 100]
            vals = struct.unpack(">25I", cmad)
            rows.append({
                "n": i,
                "midi_idx": midi_idx,
                "midi": midi_by_idx.get(midi_idx),
                "type": "OUT" if mtype == 1 else "IN",
                "cmd_id": cmd,
                "cmd": cmd_name(cmd),
                "control_type": vals[1],
                "interaction": vals[2],
                "target": vals[3],
                "cond1_mod": vals[13],
                "cond1_val": vals[14],
                "cond2_mod": vals[16],
                "cond2_val": vals[15],
                "encoder_mode": vals[22],
            })
        dst.write_text(json.dumps(rows, indent=2, ensure_ascii=False))
        print(f"{len(rows)} entradas em {dst}")


if __name__ == "__main__":
    main()
