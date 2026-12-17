#!/usr/bin/env bash
# Builds dist/universal-linux/OpenRB-338-<YYYY.MMDD.HHMM>-universal-linux.sh, the ONE Linux
# download for x86_64 and aarch64, from the two per-architecture AppImages.
#
#   scripts/package-linux-universal.sh X86_64.AppImage AARCH64.AppImage
#
# Linux has no fat binary: an AppImage's runtime is an ELF of one architecture, so no single
# AppImage runs on both (unlike the macOS universal .dmg, lipo, and the Windows universal
# setup.exe, whose 32-bit NSIS stub runs everywhere and picks its payload). The universal
# Linux file is therefore a self-extracting shell script carrying both AppImages: it reads
# `uname -m`, extracts the matching AppImage once into
# ${XDG_CACHE_HOME:-~/.cache}/openrb-338/universal-<version>/ and runs it with the arguments
# it was given (--live included). A release ships this one file instead of two AppImages;
# the per-architecture AppImages stay workflow artifacts. The cost is size: the file holds
# both, so it is about twice one AppImage.
#
# ORB_UNIVERSAL_EXTRACT_ONLY=1 extracts and prints the AppImage path instead of running it
# (the smoke test of release.yml). SOURCE_DATE_EPOCH stamps the payload, as everywhere.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
x64=${1:?usage: scripts/package-linux-universal.sh X86_64.AppImage AARCH64.AppImage}
arm64=${2:?usage: scripts/package-linux-universal.sh X86_64.AppImage AARCH64.AppImage}
for f in "$x64" "$arm64"; do
    [ -f "$f" ] || { echo "missing $f" >&2; exit 1; }
done
case ${x64##*/} in *-x86_64.AppImage) ;; *) echo "not the x86_64 AppImage: $x64" >&2; exit 2 ;; esac
case ${arm64##*/} in *-aarch64.AppImage) ;; *) echo "not the aarch64 AppImage: $arm64" >&2; exit 2 ;; esac
version=$(basename "$x64" | sed -E 's/^OpenRB-338-([0-9]{4}\.[0-9]{4}\.[0-9]{4})-x86_64\.AppImage$/\1/')
[ -n "$version" ] && [ "$version" != "$(basename "$x64")" ] || {
    echo "cannot read the version of $x64" >&2; exit 2; }
arm_version=$(basename "$arm64" | sed -E 's/^OpenRB-338-([0-9]{4}\.[0-9]{4}\.[0-9]{4})-aarch64\.AppImage$/\1/')
[ "$arm_version" = "$version" ] || {
    echo "AppImage versions differ: x86_64 $version, aarch64 $arm_version" >&2; exit 2; }

dist=${DIST:-$root/dist}
out=$dist/universal-linux/OpenRB-338-$version-universal-linux.sh
mkdir -p "$(dirname "$out")"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "$x64" "$stage/app-x86_64.AppImage"
cp "$arm64" "$stage/app-aarch64.AppImage"
chmod +x "$stage"/app-*.AppImage
stamp=$(TZ=UTC date -r "${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m%d%H%M.%S 2>/dev/null \
    || TZ=UTC date -d "@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m%d%H%M.%S)
touch -t "$stamp" "$stage"/app-*.AppImage

# the header: everything above __PAYLOAD__ is the script the user runs; below it, a tar.gz
# with the two AppImages. It extracts only its own architecture, once per version.
cat >"$out" <<EOF
#!/bin/sh
# OpenRB-338 $version, universal Linux (x86_64 + aarch64): extracts the AppImage of this
# machine into ~/.cache/openrb-338/universal-$version/ and runs it. Arguments pass through
# (--live runs Live PA). Delete that folder to force a fresh extraction.
set -eu
case \$(uname -m) in
    x86_64) arch=x86_64 ;;
    aarch64|arm64) arch=aarch64 ;;
    *) echo "OpenRB-338 needs x86_64 or aarch64 Linux; this machine is \$(uname -m)." >&2; exit 1 ;;
esac
dir="\${XDG_CACHE_HOME:-\$HOME/.cache}/openrb-338/universal-$version"
app="\$dir/app-\$arch.AppImage"
if [ ! -x "\$app" ]; then
    mkdir -p "\$dir"
    line=\$(awk '/^__PAYLOAD__\$/ { print NR + 1; exit }' "\$0")
    tmp="\$dir/.app-\$arch.AppImage.tmp.\$\$"
    trap 'rm -f "\$tmp"' EXIT INT TERM
    tail -n +"\$line" "\$0" | tar -xzOf - "app-\$arch.AppImage" > "\$tmp"
    chmod +x "\$tmp"
    mv "\$tmp" "\$app"
    trap - EXIT INT TERM
fi
if [ -n "\${ORB_UNIVERSAL_EXTRACT_ONLY:-}" ]; then
    echo "\$app"
    exit 0
fi
exec "\$app" "\$@"
__PAYLOAD__
EOF
# deterministic payload: sorted names, no owner, the build time, gzip without a timestamp
tar --sort=name --owner=0 --group=0 --numeric-owner \
    --mtime="@${SOURCE_DATE_EPOCH:-$(date +%s)}" \
    -cf - -C "$stage" app-x86_64.AppImage app-aarch64.AppImage | gzip -n >>"$out"
chmod +x "$out"
ls -l "$out"
