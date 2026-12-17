#!/usr/bin/env bash
# Checks the packages of a release and writes SHA256SUMS.txt over them (task-113):
#
#   scripts/release-assets.sh DIR v2026.1028.1930
#
# DIR holds the downloaded artifacts of release.yml, flat. The 11 files that a release has
# must all be there, and nothing else (a missing package fails the release instead of
# shipping without it):
#   OpenRB-338-<version>-<target>.tar.gz   x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu,
#                                          x86_64-apple-darwin, aarch64-apple-darwin
#   OpenRB-338-<version>-<target>.zip      x86_64-pc-windows-msvc, aarch64-pc-windows-msvc
#   OpenRB-338-<version>-universal-apple-darwin.dmg   the one macOS image (x86_64 + arm64)
#   OpenRB-338-Plugins-<version>-<target>.tar.gz   the Linux plugin tarballs (Fase 5)
#   OpenRB-338-<version>-universal-setup.exe   the one Windows installer (x64 + arm64)
#   OpenRB-338-<version>-universal-linux.sh    the one Linux file (both AppImages)
# The plugin .pkg installer is gone, removed 2026-12-08 (deprecated and buggy): the macOS
# .dmg carries the five VST3 bundles in a VST3 folder instead.
# SHA256SUMS.txt lists them by name, sorted, in the format of `sha256sum -c`.
# It also writes desktop-update.json, the desktop update manifest (the desktop counterpart
# of android/update.json, but generated here and shipped as a release asset instead of
# committed, so no workflow writes back to the repo): a desktop self-update check fetches
# https://github.com/<owner>/<repo>/releases/latest/download/desktop-update.json and reads
# `version` plus, per platform key, the asset `file`, its download `url` (only when
# GITHUB_REPOSITORY is set, as in release.yml) and its `sha256`. This script only
# publishes the manifest; consuming it is the app's business.
set -euo pipefail

dir=${1:?usage: scripts/release-assets.sh DIR TAG}
tag=${2:?usage: scripts/release-assets.sh DIR TAG}
[[ $tag =~ ^v[0-9]{4}\.[0-9]{4}\.[0-9]{4}$ ]] || {
    echo "not a release tag: $tag" >&2
    exit 1
}
version=${tag#v}
p=OpenRB-338-$version

expected=(
    "$p-x86_64-unknown-linux-gnu.tar.gz"
    "$p-aarch64-unknown-linux-gnu.tar.gz"
    "$p-x86_64-apple-darwin.tar.gz"
    "$p-aarch64-apple-darwin.tar.gz"
    "$p-x86_64-pc-windows-msvc.zip"
    "$p-aarch64-pc-windows-msvc.zip"
    "$p-universal-apple-darwin.dmg"
    "OpenRB-338-Plugins-$version-x86_64-unknown-linux-gnu.tar.gz"
    "OpenRB-338-Plugins-$version-aarch64-unknown-linux-gnu.tar.gz"
    "$p-universal-setup.exe"
    "$p-universal-linux.sh"
)

fail=0
for f in "${expected[@]}"; do
    [ -f "$dir/$f" ] || {
        echo "missing: $f" >&2
        fail=1
    }
done
# anything else in DIR (an old SHA256SUMS.txt aside) is a package of another version
for f in "$dir"/*; do
    name=${f##*/}
    [ "$name" = SHA256SUMS.txt ] && continue
    [ "$name" = desktop-update.json ] && continue
    found=0
    for e in "${expected[@]}"; do [ "$name" = "$e" ] && found=1; done
    [ $found = 1 ] || {
        echo "unexpected: $name" >&2
        fail=1
    }
done
[ $fail = 0 ] || exit 1

if command -v sha256sum >/dev/null; then
    sum() { sha256sum "$@"; }
else
    sum() { shasum -a 256 "$@"; }
fi
cd "$dir"
sorted=$(printf '%s\n' "${expected[@]}" | LC_ALL=C sort)
: >SHA256SUMS.txt
while read -r f; do sum "$f" >>SHA256SUMS.txt; done <<<"$sorted"
echo "wrote $dir/SHA256SUMS.txt: $(wc -l <SHA256SUMS.txt | tr -d ' ') files"

# desktop-update.json: one entry per installable desktop asset (the archives are in
# SHA256SUMS.txt; a self-update installs the .dmg / universal setup.exe / universal Linux
# .sh). The per-architecture keys stay, pointing at the universal file, so an installed
# build of an earlier release still finds its update. The sha256 is
# read back from SHA256SUMS.txt, so the two files cannot disagree.
sha_of() { awk -v f="$1" '$2 == f { print $1 }' SHA256SUMS.txt; }
entry() { # KEY FILE
    printf '    "%s": {"file": "%s", "sha256": "%s"' "$1" "$2" "$(sha_of "$2")"
    if [ -n "${GITHUB_REPOSITORY:-}" ]; then
        printf ', "url": "https://github.com/%s/releases/download/%s/%s"' \
            "$GITHUB_REPOSITORY" "$tag" "$2"
    fi
    printf '}'
}
{
    printf '{\n  "version": "%s",\n  "tag": "%s",\n  "assets": {\n' "$version" "$tag"
    entry macos-universal-dmg "$p-universal-apple-darwin.dmg"; printf ',\n'
    entry windows-universal-setup "$p-universal-setup.exe"; printf ',\n'
    entry windows-x64-setup "$p-universal-setup.exe"; printf ',\n'
    entry windows-arm64-setup "$p-universal-setup.exe"; printf ',\n'
    entry linux-universal "$p-universal-linux.sh"; printf ',\n'
    entry linux-x86_64-appimage "$p-universal-linux.sh"; printf ',\n'
    entry linux-aarch64-appimage "$p-universal-linux.sh"; printf '\n'
    printf '  }\n}\n'
} >desktop-update.json
echo "wrote $dir/desktop-update.json"
