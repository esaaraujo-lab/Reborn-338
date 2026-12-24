#!/usr/bin/env python3
"""Gate de demo nossa: RKIT 808/909 + GLOB dentro do indice drum-kits.

Falha (exit 1) se:
- nao houver chunk RKIT (demo confiando so no GLOB);
- RKIT 808/909 nao for kind 1 (mod/kit nomeado);
- o kit do RKIT 808 nao existir no indice ou nao tiver slots 808
  (idem 909) -- pega RKIT trocado 808<->909;
- GLOB != nome do kit da 808, ou GLOB fora do indice (mod solto
  fora da colecao -> banner "mod nao foi achado" no app).

Uso: check-demo-kit.py [--index <index.json|URL>] <demo.rbs> [...]
Indice padrao: drum-kits/index.json do reborn-338-samples local,
senao o raw do GitHub.
"""
import json, os, struct, sys, urllib.request

RAW = ("https://raw.githubusercontent.com/esaaraujo-lab/"
       "reborn-338-samples/main/drum-kits/index.json")
LOCAL = os.path.expanduser(
    "~/workspace/src/reborn-338-samples/drum-kits/index.json")


def load_index(src):
    if src and src.startswith("http"):
        return json.load(urllib.request.urlopen(src))
    if src:
        return json.load(open(src))
    if os.path.exists(LOCAL):
        return json.load(open(LOCAL))
    return json.load(urllib.request.urlopen(RAW))


def parse_rbs(path):
    d = open(path, "rb").read()
    glob, rkit = None, None
    off = 12  # CAT + size + RB40
    while off + 8 <= len(d):
        tag = d[off:off + 4]
        size = struct.unpack(">I", d[off + 4:off + 8])[0]
        body = d[off + 8:off + 8 + size]
        if tag == b"GLOB":
            glob = body[15:80].split(b"\0")[0].decode("utf-8", "replace")
        elif tag == b"RKIT":
            def ref(at):
                return body[at], body[at + 1:at + 257].split(b"\0")[0].decode(
                    "utf-8", "replace")
            rkit = (ref(2), ref(2 + 257))
        off += 8 + size + (size & 1)
    return glob, rkit


def check(path, kits):
    errs = []
    glob, rkit = parse_rbs(path)
    if rkit is None:
        errs.append("sem RKIT (demo confiando so no GLOB)")
        rkit = ((None, None), (None, None))
    for (kind, name), mach in zip(rkit, ("808", "909")):
        if name is None:
            continue
        if kind != 1:
            errs.append(f"RKIT {mach} kind={kind} (esperado 1=kit nomeado)")
        kit = kits.get(name)
        if kit is None:
            errs.append(f"RKIT {mach} '{name}' fora do indice drum-kits")
        elif mach not in kit.get("slots", {}):
            errs.append(
                f"RKIT {mach} '{name}' nao tem slots {mach} "
                f"(tem {sorted(kit.get('slots', {}))}) -- trocado?")
    name808 = rkit[0][1]
    if glob is None:
        errs.append("sem GLOB")
    else:
        if glob not in kits:
            errs.append(f"GLOB '{glob}' fora da colecao/indice drum-kits")
        if name808 and glob != name808:
            errs.append(f"GLOB '{glob}' != kit da 808 '{name808}'")
    return errs, glob, rkit


def main(argv):
    src, files, i = None, [], 0
    while i < len(argv):
        if argv[i] == "--index":
            src, i = argv[i + 1], i + 2
        else:
            files.append(argv[i]); i += 1
    if not files:
        print(__doc__); return 2
    kits = {k["name"]: k for k in load_index(src)["kits"]}
    bad = 0
    for f in files:
        errs, glob, rkit = check(f, kits)
        print(f"{'FAIL' if errs else 'PASS'} {f}")
        print(f"  GLOB={glob!r} RKIT808={rkit[0][1]!r} RKIT909={rkit[1][1]!r}")
        for e in errs:
            print(f"  - {e}")
        bad += bool(errs)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
