#!/usr/bin/env bash
# Live PA as a web page (the separate /live-pa/ route, wired by the Pages
# integration): builds the AudioWorklet's module (crates/orb-worklet) and the
# page's module (crates/orb-live-pa, through wasm-bindgen) for
# wasm32-unknown-unknown in release, and writes the static site to
# dist/live-pa/:
#
#   index.html  img/ (the icons and the logo plate)  orb_worklet.wasm  pkg/orb_live_pa.js  pkg/orb_live_pa_bg.wasm
#
# Every URL in it is relative, so it can be served from any path (GitHub Pages serves the
# project site under /Reborn-338/). With --serve it then serves dist/live-pa/ at
# http://localhost:PORT/Reborn-338/live-pa/ (default port 8339) until interrupted, through a
# folder of links that puts the site under that sub-path.
#
#   scripts/build-live-pa-web.sh [--serve [PORT]]
#
# The catalog is the main web app's: the Live PA catalog fetches the absolute
# /web/index.json (crates/orb-live-pa/src/catalog.rs INDEX_URL), so this build
# takes no --index and carries no index of its own.
#
# Needs the pinned toolchain's wasm32-unknown-unknown target (rust-toolchain.toml) and
# wasm-bindgen-cli of the lockfile's wasm-bindgen version (0.2.129):
#   cargo install wasm-bindgen-cli --version 0.2.129 --locked
# wasm-opt of binaryen (the pinned version_133, downloaded into target/ and checked by SHA-256 by
# scripts/binaryen.sh; macOS and Linux).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
target="${CARGO_TARGET_DIR:-$root/target}"
out="$root/dist/live-pa"
want=0.2.129
serve=""
port=8339
while [[ $# -gt 0 ]]; do
    case "$1" in
        --serve)
            serve=1
            shift
            if [[ $# -gt 0 && "$1" != --* ]]; then port="$1"; shift; fi
            ;;
        *) echo "usage: scripts/build-live-pa-web.sh [--serve [PORT]]" >&2; exit 2 ;;
    esac
done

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
# the page's module only is built with wasm SIMD (as the main web app's page
# module is, scripts/build-web.sh); the worklet's module (the engine) is not.
# --lib: the crate also has the desktop `live-pa` binary, which has no wasm
# target (eframe's run_native).
RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+simd128" \
    cargo build --locked --release --target wasm32-unknown-unknown -p orb-live-pa --lib

wasm="$target/wasm32-unknown-unknown/release"
rm -rf "$out"
mkdir -p "$out"
cp "$wasm/orb_worklet.wasm" "$out/"
wasm-bindgen --target web --no-typescript --out-dir "$out/pkg" "$wasm/orb_live_pa.wasm"
# binaryen's wasm-opt on the page's module (pinned, scripts/binaryen.sh). -g keeps the name
# section, so a panic's stack shows function names; -O3, not -Oz: speed is the aim.
wasm_opt="$(scripts/binaryen.sh)"
"$wasm_opt" -O3 -g --enable-simd "$out/pkg/orb_live_pa_bg.wasm" -o "$out/pkg/orb_live_pa_bg.wasm"
cp crates/orb-live-pa/live-pa.html "$out/index.html"
# the landing page's icon files and the logo plate, under the same tags (site/index.html), relative to the page
mkdir -p "$out/img"
cp site/img/favicon.svg site/img/favicon-32.png site/img/apple-touch-icon.png site/img/logo-reborn-338-phoenix.webp "$out/img/"
echo "built $out:"
(cd "$out" && find . -type f | sort | while read -r f; do
    printf '  %-28s %8d bytes\n' "${f#./}" "$(wc -c < "$f")"
done)

if [[ -n "$serve" ]]; then
    serve="$target/live-pa-web-serve"
    rm -rf "$serve"
    mkdir -p "$serve/Reborn-338"
    ln -s "$out" "$serve/Reborn-338/live-pa"
    echo "serving http://localhost:$port/Reborn-338/live-pa/ (Ctrl-C stops)"
    exec python3 -m http.server --bind 127.0.0.1 --directory "$serve" "$port"
fi
