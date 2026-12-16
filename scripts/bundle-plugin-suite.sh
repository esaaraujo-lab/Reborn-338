#!/usr/bin/env bash
# Bundles the plugin suite (task-204, suite plan section 2, Fase 5): the rack
# (OpenRB-338.vst3) and the four singles (Reborn 303, Reborn 808, Reborn 909,
# Reborn 707) into DIR (default target/bundled).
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
# DIR may be relative; resolve it so it can be compared with the bundler's
# own output folder below
dir=$(cd "$dir" && pwd)
(cd "$root" && cargo xtask bundle orb-plugin "$@")
p=OpenRB-338.vst3
[ -e "$target_dir/bundled/$p" ] || { echo "the bundler made no $p" >&2; exit 1; }
# the default DIR is the bundler's own folder: copying the rack onto itself
# fails ("cannot copy a directory into itself") and took the CI validators
# job down on Linux and macOS; only copy when DIR is somewhere else
if [ "$dir" != "$(cd "$target_dir/bundled" && pwd)" ]; then
    cp -R "$target_dir/bundled/$p" "$dir/$p"
fi
# -R: a bundle is a folder (cp -R keeps a macOS bundle's signature files)
for spec in "303:Reborn 303" "808:Reborn 808" "909:Reborn 909" "sampler:Reborn 707"; do
    f=${spec%%:*}
    name=${spec#*:}.vst3
    (cd "$root" && cargo xtask bundle orb-plugin-single --features "$f" "$@")
    [ -e "$target_dir/bundled/orb-plugin-single.vst3" ] || {
        echo "the bundler made no orb-plugin-single.vst3 for --features $f" >&2
        exit 1
    }
    mv "$target_dir/bundled/orb-plugin-single.vst3" "$dir/$name"
    # The VST3 binary inside must carry the bundle's name: Steinberg's
    # validator (and hosts on Linux/Windows) look for "<Plugin>.so/.vst3"
    # inside Contents/<arch>/, and the bundler left "orb-plugin-single"
    # there when the folder was renamed above -- the singles did not load
    # at all on Linux (CI run 49135762670). macOS finds the binary through
    # Info.plist, so rename there too and point the plist at the new name.
    bundle="$dir"/"$name"
    base=${name%.vst3}
    for bin in "$bundle"/Contents/*/orb-plugin-single*; do
        [ -e "$bin" ] || continue
        ext=
        case "$bin" in
            *.so) ext=.so ;;
            *.vst3) ext=.vst3 ;;
            *.dll) ext=.dll ;;
        esac
        mv "$bin" "$(dirname "$bin")/$base$ext"
    done
    if [ -f "$bundle/Contents/Info.plist" ]; then
        sed -i.bak "s/orb-plugin-single/$base/g" "$bundle/Contents/Info.plist"
        rm -f "$bundle/Contents/Info.plist.bak"
    fi
done
echo "bundled the plugin suite -> $dir"
ls "$dir"
