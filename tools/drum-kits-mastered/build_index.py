#!/usr/bin/env python3
"""Indice de masterizacao por voz dos kits 808/909 de TODOS os mods .rbm.

Le cada mod com `orb mod unpack` (original intacto, nada e escrito nele),
mede cada slot AIFF presente (peak/rms/crest/centroid/sub60/dc) e calcula
o tratamento por voz [gain_db, hpf_hz, drive]. O 303 fica fora (nao e
sample). Saida: drum-kits/index.json no repo reborn-338-samples.

Algoritmo (declarado tambem no JSON e no README):
  gain_db = alvo_peak(papel) - peak_db, clamp [-12, +12]
    alvo: BD -1 | SD/CP -2 | toms -3 | hats/cymbals -6 | resto -3
    crest baixo reduz o ganho: se crest < 8 dB, gain -= (8-crest)*0.5
    (sample ja denso/clipado nao e empurrado), re-clamp depois.
  hpf_hz: BD 25 | SD/CP 80 | hats/cymbals 250 | toms 60 |
    resto por espectro: sub60>0.15 -> 40; centroid<500 -> 60;
    centroid<2000 -> 100; senao 180. |dc|>0.01 eleva o minimo a 60
    (exceto BD). Clamp [20, 400].
  drive 0..0.5: crest>=14 -> min(0.5, (crest-14)*0.03) (transiente
    solto ganha corpo); clipado (peak>=-0.1 e crest<=6) -> 0.15;
    senao 0.
Slots silenciosos (peak <= -60 dB) ou nao-AIFF (cifrados) sao omitidos;
kit entra se tiver >=1 slot mensuravel. Dedup por INFO name
(case-insensitive), preferindo o mod com mais slots mensuraveis
("recifrado"), depois o arquivo maior. Ordenado por nome.
"""
import argparse, concurrent.futures as cf, datetime, hashlib, json, math, os
import re, shutil, statistics, subprocess, sys, tempfile

import numpy as np

HOME = os.path.expanduser("~")
SLOTS_808 = ["BD", "SD1", "SD2", "SD3", "SD4", "SD5", "N1", "N2", "N3", "N4",
             "CB", "CH", "CL", "CP", "CY", "HC", "HT", "LC", "LT", "MA",
             "MC", "MT", "OH", "RS"]
SLOTS_909 = ["BD1", "BD2", "BD3", "BD4", "SD1", "SD2", "SD3", "SD4", "SD5",
             "SDN1", "SDN2", "SDN3", "LT", "MT", "HT", "RS", "HC", "CHH",
             "OHH", "CCY", "RCY"]


def role(machine, slot):
    if slot.startswith("BD"):
        return "bd"
    if slot.startswith(("SD", "CP")):
        return "sd"
    if slot in ("CH", "OH", "CY", "CHH", "OHH", "CCY", "RCY"):
        return "hat"
    if slot in ("LT", "MT", "HT", "LC", "MC", "HC"):
        return "tom"
    return "rest"


TARGET_PEAK = {"bd": -1.0, "sd": -2.0, "tom": -3.0, "hat": -6.0, "rest": -3.0}
HPF_BASE = {"bd": 25, "sd": 80, "tom": 60, "hat": 250}


def parse_aiff(data):
    """AIFF PCM big-endian -> (sr, float array mono) ou None."""
    if data[:4] != b"FORM" or data[8:12] not in (b"AIFF", b"AIFC"):
        return None
    pos, sr, ch, bits, ssnd = 12, None, 1, 16, None
    while pos + 8 <= len(data):
        cid, size = data[pos:pos + 4], int.from_bytes(data[pos + 4:pos + 8], "big")
        body = data[pos + 8:pos + 8 + size]
        if cid == b"COMM" and len(body) >= 18:
            ch = int.from_bytes(body[0:2], "big")
            bits = int.from_bytes(body[6:8], "big")
            exp = int.from_bytes(body[8:10], "big") - 16383
            mant = int.from_bytes(body[10:18], "big")
            sr = mant / 2 ** (63 - exp) if exp < 63 else float(mant << (exp - 63))
        elif cid == b"SSND" and len(body) >= 8:
            off = int.from_bytes(body[0:4], "big")
            ssnd = body[8 + off:]
        pos += 8 + size + (size & 1)
    if ssnd is None or not sr or bits not in (8, 16, 24, 32):
        return None
    if bits == 24:
        raw = np.frombuffer(ssnd[:len(ssnd) // 3 * 3], dtype=np.uint8).reshape(-1, 3)
        x = (raw[:, 0].astype(np.int32) << 16 | raw[:, 1].astype(np.int32) << 8
             | raw[:, 2].astype(np.int32))
        x = np.where(x >= 2 ** 23, x - 2 ** 24, x) / 2 ** 23
    else:
        dt = {8: ">i1", 16: ">i2", 32: ">i4"}[bits]
        n = len(ssnd) // (bits // 8) * (bits // 8)
        x = np.frombuffer(ssnd[:n], dtype=dt).astype(np.float64) / 2 ** (bits - 1)
    if ch > 1:
        x = x[:len(x) // ch * ch].reshape(-1, ch).mean(axis=1)
    return sr, x


def engine_ok(data):
    """O motor so aceita AIFF 16-bit com COMM/SSND e audio inteiro
    (samples/aiff.rs); slot fora disso nao entra no pack (o app
    cairia para o mod) mas mantem o tratamento no indice."""
    if data[:4] != b"FORM" or len(data) < 12:
        return False
    pos, comm, ssnd = 12, None, None
    while pos + 8 <= len(data):
        cid, size = data[pos:pos + 4], int.from_bytes(data[pos + 4:pos + 8], "big")
        if cid == b"COMM" and comm is None:
            comm = data[pos + 8:pos + 8 + max(size, 18)]
        elif cid == b"SSND" and ssnd is None:
            ssnd = data[pos + 8:]
        pos += 8 + size + (size & 1)
    if not comm or len(comm) < 18 or not ssnd or len(ssnd) < 8:
        return False
    ch = int.from_bytes(comm[0:2], "big")
    frames = int.from_bytes(comm[2:6], "big")
    bits = int.from_bytes(comm[6:8], "big")
    if ch == 0 or frames == 0 or bits != 16:
        return False
    offset = max(0, int.from_bytes(ssnd[0:4], "big", signed=True))
    return len(ssnd) - 8 - offset >= frames * ch * 2


def metrics(x, sr):
    peak = float(np.max(np.abs(x)))
    if peak <= 0:
        return None
    rms = float(np.sqrt(np.mean(x ** 2)))
    mag = np.abs(np.fft.rfft(x * np.hanning(len(x))))
    freqs = np.fft.rfftfreq(len(x), 1 / sr)
    tot = mag.sum() + 1e-12
    return {
        "peak_db": 20 * math.log10(peak),
        "rms_db": 20 * math.log10(rms + 1e-12),
        "crest": 20 * math.log10(peak / (rms + 1e-12)),
        "centroid": float((freqs * mag).sum() / tot),
        "sub60": float(mag[freqs < 60].sum() / tot),
        "dc": float(np.mean(x)),
    }


def treatment(machine, slot, m):
    r = role(machine, slot)
    gain = TARGET_PEAK[r] - m["peak_db"]
    if m["crest"] < 8:
        gain -= (8 - m["crest"]) * 0.5
    gain = max(-12.0, min(12.0, gain))
    if r in HPF_BASE:
        hpf = HPF_BASE[r]
    elif m["sub60"] > 0.15:
        hpf = 40
    elif m["centroid"] < 500:
        hpf = 60
    elif m["centroid"] < 2000:
        hpf = 100
    else:
        hpf = 180
    if abs(m["dc"]) > 0.01 and r != "bd":
        hpf = max(hpf, 60)
    hpf = max(20, min(400, hpf))
    if m["crest"] >= 14:
        drive = min(0.5, (m["crest"] - 14) * 0.03)
    elif m["peak_db"] >= -0.1 and m["crest"] <= 6:
        drive = 0.15
    else:
        drive = 0.0
    return [round(gain, 2), hpf, round(drive, 3)]


def process_mod(args):
    path, orb = args
    rec = {"file": os.path.basename(path), "size": os.path.getsize(path),
           "_path": path}
    tmp = tempfile.mkdtemp(prefix="kitidx-")
    try:
        r = subprocess.run([orb, "mod", "unpack", "--output", tmp, path],
                           capture_output=True, text=True, timeout=60)
        if r.returncode != 0:
            rec["error"] = (r.stderr or r.stdout).strip()[:160]
            return rec
        toml = open(os.path.join(tmp, "mod.toml"), errors="replace").read()
        m = re.search(r'^name = "(.*)"', toml, re.M)
        rec["name"] = m.group(1) if m else rec["file"][:-4]
        rec["slots"], rec["_m"] = {}, {}
        for machine, names in (("808", SLOTS_808), ("909", SLOTS_909)):
            for slot in names:
                for ext in (".aif", ".aiff"):
                    p = os.path.join(tmp, f"TR{machine}{slot}{ext}")
                    if not os.path.exists(p):
                        continue
                    data = open(p, "rb").read()
                    parsed = parse_aiff(data)
                    if parsed:
                        sr, x = parsed
                        mm = metrics(x, sr) if len(x) else None
                        if mm and mm["peak_db"] > -60:
                            rec["slots"].setdefault(machine, {})[slot] = \
                                treatment(machine, slot, mm)
                            rec["_m"].setdefault(machine, []).append(mm)
                        elif engine_ok(data):
                            # slot presente mas silencioso/quase mudo:
                            # entra no pack com tratamento neutro, senao
                            # o pack comporia o Standard por cima do
                            # silencio intencional do mod (revisor 18/12)
                            rec["slots"].setdefault(machine, {})[slot] = \
                                [0.0, 0, 0.0]
                    break
    except Exception as e:  # noqa: BLE001 - censo: registra e segue
        rec["error"] = str(e)[:160]
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return rec


def summarize(ms):
    med = lambda k: round(statistics.median(m[k] for m in ms), 2)  # noqa: E731
    return {"slots": len(ms), "peak_db": med("peak_db"), "rms_db": med("rms_db"),
            "crest": med("crest"), "centroid_hz": round(statistics.median(
                m["centroid"] for m in ms)),
            "sub60": round(statistics.mean(m["sub60"] for m in ms), 3),
            "dc_max": round(max(abs(m["dc"]) for m in ms), 4)}



def extract_pack(rec, orb, packs_out):
    """Segunda passada so nos kits vencedores: copia o AIFF de cada
    slot tratado para packs_out/<sha256>.aif e devolve os slots v2.
    Sample igual em varios kits = um arquivo so."""
    tmp = tempfile.mkdtemp(prefix="kitpack-")
    try:
        r = subprocess.run([orb, "mod", "unpack", "--output", tmp, rec["_path"]],
                           capture_output=True, text=True, timeout=60)
        if r.returncode != 0:
            return None
        out = {}
        for machine, names in (("808", SLOTS_808), ("909", SLOTS_909)):
            for slot, treat in rec["slots"].get(machine, {}).items():
                data = None
                for ext in (".aif", ".aiff"):
                    p = os.path.join(tmp, f"TR{machine}{slot}{ext}")
                    if os.path.exists(p):
                        data = open(p, "rb").read()
                        break
                if not data or not engine_ok(data):
                    # sem sample no pack: mantem so o tratamento (v1),
                    # nunca descarta o slot inteiro
                    out.setdefault(machine, {})[slot] = treat
                    continue
                sha = hashlib.sha256(data).hexdigest()
                dest = os.path.join(packs_out, f"{sha}.aif")
                if not os.path.exists(dest):
                    part = f"{dest}.part-{os.getpid()}"
                    with open(part, "wb") as f:
                        f.write(data)
                    os.rename(part, dest)
                out.setdefault(machine, {})[slot] = {
                    "treatment": treat,
                    "file": f"pack/{sha}.aif",
                    "sha256": sha,
                    "size": len(data),
                }
        return out or None
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mods", default=f"{HOME}/workspace/src/rb-mods/mods")
    ap.add_argument("--orb", default=f"{HOME}/workspace/standalone-linux/"
                    "OpenRB-338-2026.1212.1137-x86_64-unknown-linux-gnu/orb")
    ap.add_argument("--out", default=f"{HOME}/workspace/src/reborn-338-samples/"
                    "drum-kits/index.json")
    ap.add_argument("--styles", default=f"{HOME}/workspace/src/Reborn-338-707-kits/"
                    "assets/rbm-styles.json")
    ap.add_argument("--camelot", default=f"{HOME}/workspace/src/rb-mods-camelot/"
                    "camelot-catalog.json")
    ap.add_argument("--workers", type=int, default=12)
    ap.add_argument("--packs-out", default=None,
                    help="pasta do pack de samples (Elton 18/12): extrai "
                         "cada slot AIFF dos kits vencedores para "
                         "<sha256>.aif (enderecado pelo conteudo) e o "
                         "indice sai v2, slot = {treatment, file, "
                         "sha256, size}; a musica toca o kit sem .rbm")
    a = ap.parse_args()

    paths = []
    for root, _, files in os.walk(a.mods):
        paths += [os.path.join(root, f) for f in files
                  if f.lower().endswith(".rbm")]
    paths.sort()
    with cf.ThreadPoolExecutor(a.workers) as ex:
        recs = list(ex.map(process_mod, [(p, a.orb) for p in paths]))

    styles = json.load(open(a.styles)) if os.path.exists(a.styles) else {}
    camelot = (json.load(open(a.camelot)).get("mods", {})
               if os.path.exists(a.camelot) else {})

    playable = [r for r in recs if r.get("slots")]
    best = {}
    for r in playable:
        n = sum(len(v) for v in r["slots"].values())
        key = r["name"].strip().lower()
        if key not in best or (n, r["size"]) > best[key][0]:
            best[key] = ((n, r["size"]), r)

    kits = []
    for _, r in sorted(best.values(), key=lambda t: t[1]["name"].lower()):
        kit = {"name": r["name"], "file": r["file"]}
        style = styles.get(f"mods/{r['file']}")
        if style and style != "sem estilo":
            kit["style"] = style
        cam = camelot.get(r["file"], {}).get("camelot")
        if cam:
            kit["camelot"] = cam
        if a.packs_out:
            os.makedirs(a.packs_out, exist_ok=True)
            kit["slots"] = extract_pack(r, a.orb, a.packs_out) or r["slots"]
        else:
            kit["slots"] = r["slots"]
        kit["metrics"] = {mach: summarize(ms) for mach, ms in r["_m"].items()}
        kits.append(kit)

    index = {
        "format": "reborn-drum-kit-mastering-index",
        "version": 2 if a.packs_out else 1,
        "generated": datetime.datetime.now(datetime.timezone.utc)
                     .strftime("%Y-%m-%dT%H:%M:%SZ"),
        "algorithm": {
            "slots": "[gain_db, hpf_hz, drive] por voz 808/909 presente e "
                     "mensuravel (peak > -60 dB); 303 fora",
            "gain_db": "alvo_peak(papel)-peak_db, clamp [-12,12]; alvo BD -1, "
                       "SD/CP -2, toms -3, hats/cymbals -6, resto -3; "
                       "crest<8 reduz gain em (8-crest)*0.5",
            "hpf_hz": "BD 25, SD/CP 80, toms 60, hats/cymbals 250; resto por "
                      "espectro (sub60>0.15:40, centroid<500:60, <2000:100, "
                      "senao 180); |dc|>0.01 minimo 60 (exceto BD); clamp [20,400]",
            "drive": "crest>=14: min(0.5,(crest-14)*0.03); clipado "
                     "(peak>=-0.1 e crest<=6): 0.15; senao 0",
            "metrics": "mediana por maquina de peak_db/rms_db/crest/centroid_hz, "
                       "media sub60, max |dc|",
            "dedup": "INFO name (case-insensitive), preferindo mais slots "
                     "mensuraveis, depois arquivo maior",
            "pack": "v2: slot = {treatment, file, sha256, size}; sample "
                    "AIFF extraido em drum-kits/pack/<sha256>.aif "
                    "(conteudo enderecado, dedup entre kits); o app "
                    "baixa so os samples da maquina, confere e cacheia, "
                    "sem precisar do .rbm",
        },
        "counts": {"mods_total": len(recs),
                   "mods_playable": len(playable),
                   "kits": len(kits)},
        "kits": kits,
    }
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    with open(a.out, "w") as f:
        json.dump(index, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    errors = [r for r in recs if "error" in r]
    print(f"mods {len(recs)} jogaveis {len(playable)} kits {len(kits)} "
          f"erros_unpack {len(errors)} -> {a.out} "
          f"({os.path.getsize(a.out)} bytes)")
    for r in errors[:10]:
        print("  erro:", r["file"], r["error"][:100])
    return 0


if __name__ == "__main__":
    sys.exit(main())
