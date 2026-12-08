#!/usr/bin/env bash
# Bundles the plugin suite (task-204, suite plan section 2, Fase 5): the rack
# (OpenRB-338.vst3) and the four singles (Reborn 303, Reborn 808, Reborn 909,
# Reborn 3-M4T1C) into DIR (default target/bundled).
#
#   scripts/bundle-plugin-suite.sh [DIR] [--profile P | --release] [--target T]
#
# The singles share one package (orb-plugin-single) and so one bundle name
# (bundler.toml has no entry for it, so the bundler falls back to the package
# name): each single is bundled and moved aside before the next feature builds
# over its library. The bundle names are the plugins' names
# (crates/orb-plugin-single/src/lib.rs NAME); keep the list in step with
# scripts/build.sh, which bundles the same suite for the cross targets (it
# builds the libraries with cargo-xwin or in Docker, so it cannot use this
# script's plain cargo build).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dir=$root/target/bundled
# DIR is optional: a first argument that starts with `-` is a build option, not the folder
if [ $# -gt 0 ] && [ "${1#-}" = "$1" ]; then
    dir=$1
    shift
fi
target_dir=${CARGO_TARGET_DIR:-$root/target}

rm -rf "$target_dir/bundled"
mkdir -p "$dir"
(cd "$root" && cargo xtask bundle orb-plugin "$@")
p=OpenRB-338.vst3
[ -e "$target_dir/bundled/$p" ] || { echo "the bundler made no $p" >&2; exit 1; }
cp -R "$target_dir/bundled/$p" "$dir/$p"
# -R: a bundle is a folder (cp -R keeps a macOS bundle's signature files)
for spec in "303:Reborn 303" "808:Reborn 808" "909:Reborn 909" "sampler:Reborn 3-M4T1C"; do
    f=${spec%%:*}
    name=${spec#*:}.vst3
    (cd "$root" && cargo xtask bundle orb-plugin-single --features "$f" "$@")
    [ -e "$target_dir/bundled/orb-plugin-single.vst3" ] || {
        echo "the bundler made no orb-plugin-single.vst3 for --features $f" >&2
        exit 1
    }
    mv "$target_dir/bundled/orb-plugin-single.vst3" "$dir/$name"
done
echo "bundled the plugin suite -> $dir"
ls "$dir"
