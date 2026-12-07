#!/usr/bin/env bash
# OpenRB-338 as a web page (task-172, docs/web.md section 7, docs/building.md "The web page"):
# builds the AudioWorklet's module (crates/orb-worklet) and the page's module (crates/orb-web,
# orb-ui on eframe's web runner, through wasm-bindgen) for wasm32-unknown-unknown in release,
# and writes the static site to dist/web/:
#
#   index.html  img/ (the icons and the logo plate)  orb_worklet.wasm  pkg/orb_web.js  pkg/orb_web_bg.wasm
#
# and the RBR 707 page to dist/web-707/ and the RBR 909 page to dist/web-909/: the same
# build, their index.html carrying `<meta name="orb-skin" content="sampler-707">` /
# `<meta name="orb-skin" content="rbr-909">` and the titles "Reborn 338 — RBR 707" /
# "Reborn 338 — RBR 909", so the pages open with the sampler's row in the 707's look and
# the 909's row in the 909's look (option B, the Elton's decision of 2026-12-06; the
# current web app is untouched).
#
# and the RBR 303 page to dist/web-303/: the same build, its index.html carrying
# `<meta name="orb-skin" content="rbr-303">` and the title "Reborn 338 — RBR 303", so the
# page opens with the two 303 rows in the 303's look (option B, the Elton's decision of
# 2026-12-06; the current web app is untouched).
#
# Every URL in it is relative, so it can be served from any path (GitHub Pages serves the
# project site under /OpenRB-338/). With --serve it then serves dist/web/ at
# http://localhost:PORT/OpenRB-338/web/ (default port 8338), dist/web-707/ at
# http://localhost:PORT/OpenRB-338/web-707/, dist/web-909/ at
# http://localhost:PORT/OpenRB-338/web-909/ and dist/web-303/ at
# http://localhost:PORT/OpenRB-338/web-303/ until interrupted, through a folder
# of links that puts the site under that sub-path.
#
#   scripts/build-web.sh [--index FILE] [--serve [PORT]]
#
# --index FILE copies FILE (the collection index `orb web-index` writes, docs/web.md section 8)
# into the site as index.json, which the page fetches for File > Open from Collection... and the mod
# collection (task-174, docs/web.md section 9). Without it the site has no index and the page
# has no collections.
#
# Needs the pinned toolchain's wasm32-unknown-unknown target (rust-toolchain.toml) and
# wasm-bindgen-cli of the lockfile's wasm-bindgen version (0.2.129):
#   cargo install wasm-bindgen-cli --version 0.2.129 --locked
# wasm-opt of binaryen (the pinned version_133, downloaded into target/ and checked by SHA-256 by
# scripts/binaryen.sh; macOS and Linux). The version and commit of the About box come from
# orb-ui's build script, as natively (SOURCE_DATE_EPOCH and ORB_BUILD_BRANCH apply).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
target="${CARGO_TARGET_DIR:-$root/target}"
out="$root/dist/web"
want=0.2.129
index=""
serve=""
port=8338
while [[ $# -gt 0 ]]; do
    case "$1" in
        --index) index="${2:?--index needs a file}"; shift 2 ;;
        --serve)
            serve=1
            shift
            if [[ $# -gt 0 && "$1" != --* ]]; then port="$1"; shift; fi
            ;;
        *) echo "usage: scripts/build-web.sh [--index FILE] [--serve [PORT]]" >&2; exit 2 ;;
    esac
done
if [[ -n "$index" ]]; then
    index="$(cd "$(dirname "$index")" && pwd)/$(basename "$index")"
    [[ -f "$index" ]] || { echo "--index $index: no such file" >&2; exit 1; }
fi

if ! have="$(wasm-bindgen --version 2>/dev/null)"; then
    echo "wasm-bindgen not found: cargo install wasm-bindgen-cli --version $want --locked" >&2
    exit 1
fi
if [[ "$have" != "wasm-bindgen $want" ]]; then
    echo "$have, but the lockfile has $want: cargo install wasm-bindgen-cli --version $want --locked" >&2
    exit 1
fi

cd "$root"
# two builds: one with the page's module would put orb-player's feature `web` (wasm-bindgen)
# into the worklet's module too (features are unified within a build)
cargo build --locked --release --target wasm32-unknown-unknown -p orb-worklet
# the page's module only is built with wasm SIMD (tiny-skia under resvg, which rasterizes the
# modern skin's panel, has SIMD paths; task-323); the worklet's module (the engine) is not
RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+simd128" \
    cargo build --locked --release --target wasm32-unknown-unknown -p orb-web

wasm="$target/wasm32-unknown-unknown/release"
rm -rf "$out"
mkdir -p "$out"
cp "$wasm/orb_worklet.wasm" "$out/"
wasm-bindgen --target web --no-typescript --out-dir "$out/pkg" "$wasm/orb_web.wasm"
# binaryen's wasm-opt on the page's module (pinned, scripts/binaryen.sh). -g keeps the name
# section, so a panic's stack shows function names (task-172); -O3, not -Oz: speed is the aim.
wasm_opt="$(scripts/binaryen.sh)"
"$wasm_opt" -O3 -g --enable-simd "$out/pkg/orb_web_bg.wasm" -o "$out/pkg/orb_web_bg.wasm"
cp crates/orb-web/index.html "$out/"
# the landing page's icon files and the logo plate, under the same tags (site/index.html), relative to the page
mkdir -p "$out/img"
cp site/img/favicon.svg site/img/favicon-32.png site/img/apple-touch-icon.png site/img/logo-reborn-338-phoenix.webp "$out/img/"
if [[ -n "$index" ]]; then
    cp "$index" "$out/index.json"
fi
# the skin pages (RBR 707, RBR 909, RBR 303): the same build, their index.html derived (the skin
# meta tag after the viewport meta, the skin's title); the script fails loudly when either
# pattern is absent, so a changed index.html cannot ship a skin page that opens as the
# modern one
for spec in "web-707|sampler-707|RBR 707" "web-909|rbr-909|RBR 909" "web-303|rbr-303|RBR 303"; do
    dir="${spec%%|*}"
    rest="${spec#*|}"
    skin_value="${rest%%|*}"
    title_suffix="${rest#*|}"
    page="$root/dist/$dir"
    rm -rf "$page"
    cp -r "$out" "$page"
    python3 - "$page/index.html" "$skin_value" "$title_suffix" <<'PYEOF'
import sys
path, skin_value, title_suffix = sys.argv[1], sys.argv[2], sys.argv[3]
text = open(path, encoding="utf-8").read()
meta = '<meta name="viewport" content="width=device-width, initial-scale=1">'
skin = f'<meta name="orb-skin" content="{skin_value}">'
if meta not in text:
    sys.exit(f"{path}: the viewport meta is gone from index.html, cannot add the skin tag")
if skin in text:
    sys.exit(f"{path}: the skin meta is already in index.html, refusing to double it")
text = text.replace(meta, meta + "\n" + skin, 1)
title = "<title>Reborn 338</title>"
if title not in text:
    sys.exit(f"{path}: the title is gone from index.html, cannot retitle the page")
text = text.replace(title, f"<title>Reborn 338 — {title_suffix}</title>", 1)
open(path, "w", encoding="utf-8").write(text)
PYEOF
    echo "built $page:"
    (cd "$page" && find . -type f | sort | while read -r f; do
        printf '  %-24s %8d bytes\n' "${f#./}" "$(wc -c < "$f")"
    done)
done
echo "built $out:"
(cd "$out" && find . -type f | sort | while read -r f; do
    printf '  %-24s %8d bytes\n' "${f#./}" "$(wc -c < "$f")"
done)

if [[ -n "$serve" ]]; then
    serve="$target/web-serve"
    rm -rf "$serve"
    mkdir -p "$serve/OpenRB-338"
    ln -s "$out" "$serve/OpenRB-338/web"
    ln -s "$root/dist/web-707" "$serve/OpenRB-338/web-707"
    ln -s "$root/dist/web-909" "$serve/OpenRB-338/web-909"
    ln -s "$root/dist/web-303" "$serve/OpenRB-338/web-303"
    echo "serving http://localhost:$port/OpenRB-338/web/, http://localhost:$port/OpenRB-338/web-707/, http://localhost:$port/OpenRB-338/web-909/ and http://localhost:$port/OpenRB-338/web-303/ (Ctrl-C stops)"
    exec python3 -m http.server --bind 127.0.0.1 --directory "$serve" "$port"
fi
