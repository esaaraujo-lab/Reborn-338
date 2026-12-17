#!/usr/bin/env bash
# Writes update.json (repo root): the desktop self-update manifest the
# standalone and Live PA check at startup (crates/orb-ui/src/update.rs).
# Run it in the release phase, after the release tag exists, and commit
# the result to main — installed apps then prompt for that version.
#
#   scripts/update-manifest.sh v2026.1216.0900 ["notas PT"] ["notes EN"]
#
# The notes are the bilingual build description (PT + EN, Elton 15/12):
# the same text as BUILD_NOTES_PT/EN in crates/orb-ui/src/about.rs.
#
# Asset names are the release ones (scripts/release-assets.sh):
# Mac universal DMG, Windows universal setup.exe, Linux universal .sh: one file per
# operating system, both architecture keys pointing at it.
set -euo pipefail
cd "$(dirname "$0")/.."

tag=${1:?usage: scripts/update-manifest.sh vYYYY.MMDD.HHMM [notas PT] [notes EN]}
[[ $tag =~ ^v[0-9]{4}\.[0-9]{4}\.[0-9]{4}$ ]] || {
    echo "not a release tag (v2026.1216.0900): $tag" >&2
    exit 1
}
version=${tag#v}
notes_pt=${2:-}
notes_en=${3:-}
base="https://github.com/esaaraujo-lab/Reborn-338/releases/download/$tag"
p="OpenRB-338-$version"

python3 - "$version" "$tag" "$notes_pt" "$notes_en" "$base" "$p" <<'PY'
import json, sys
version, tag, notes_pt, notes_en, base, p = sys.argv[1:7]
manifest = {
    "version": version,
    "tag": tag,
    "notes_pt": notes_pt,
    "notes_en": notes_en,
    "platforms": {
        "macos-aarch64": {"url": f"{base}/{p}-universal-apple-darwin.dmg"},
        "macos-x86_64": {"url": f"{base}/{p}-universal-apple-darwin.dmg"},
        "windows-x86_64": {"url": f"{base}/{p}-universal-setup.exe"},
        "windows-aarch64": {"url": f"{base}/{p}-universal-setup.exe"},
        "linux-x86_64": {"url": f"{base}/{p}-universal-linux.sh"},
        "linux-aarch64": {"url": f"{base}/{p}-universal-linux.sh"},
    },
}
with open("update.json", "w") as f:
    json.dump(manifest, f, indent=1, ensure_ascii=False)
    f.write("\n")
print(f"update.json: {tag}")
PY
