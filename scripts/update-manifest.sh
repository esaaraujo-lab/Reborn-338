#!/usr/bin/env bash
# Writes update.json (repo root): the desktop self-update manifest the
# standalone and Live PA check at startup and every 6 h
# (crates/orb-ui/src/update.rs). Run it in the release phase, after the
# release tag exists, and commit the result to main — installed apps
# then prompt for that version, download the complete universal
# package in-app and verify it before installing.
#
#   scripts/update-manifest.sh v2026.1216.0900 ["notas PT"] ["notes EN"]
#
# The notes are the bilingual build description (PT + EN, Elton 15/12):
# the same text as BUILD_NOTES_PT/EN in crates/orb-ui/src/about.rs.
#
# Asset names are the release ones (scripts/release-assets.sh):
# Mac universal DMG, Windows universal setup.exe, Linux universal .sh: one file per
# operating system, both architecture keys pointing at it.
#
# Each platform entry carries the package's sha256 + size, read from
# the release (gh api asset digest/size; SHA256SUMS.txt as fallback
# for the hash). Without a hash the app still downloads but refuses
# to auto-launch the installer, so a hashless manifest is a warning,
# never silent. UPDATE_MANIFEST_ASSETS_JSON=<file> feeds a saved
# `gh release view --json assets` answer instead (offline tests).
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
repo="esaaraujo-lab/Reborn-338"
base="https://github.com/$repo/releases/download/$tag"
p="OpenRB-338-$version"

assets_json=""
if [ -n "${UPDATE_MANIFEST_ASSETS_JSON:-}" ]; then
    assets_json=$(cat "$UPDATE_MANIFEST_ASSETS_JSON")
elif command -v gh >/dev/null 2>&1; then
    assets_json=$(gh release view "$tag" --repo "$repo" --json assets 2>/dev/null || true)
fi
sums=""
if [ -z "$assets_json" ]; then
    sums=$(curl -fsSL "$base/SHA256SUMS.txt" 2>/dev/null || true)
fi

python3 - "$version" "$tag" "$notes_pt" "$notes_en" "$base" "$p" \
    "$assets_json" "$sums" <<'PY'
import json, re, sys
version, tag, notes_pt, notes_en, base, p, assets_json, sums = sys.argv[1:9]

info = {}  # file name -> (sha256, size)
if assets_json:
    try:
        for a in json.loads(assets_json).get("assets", []):
            digest = (a.get("digest") or "").removeprefix("sha256:")
            if re.fullmatch(r"[0-9a-fA-F]{64}", digest):
                info[a["name"]] = (digest.lower(), a.get("size"))
    except (ValueError, KeyError, TypeError):
        info = {}
if not info and sums:
    for line in sums.splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?(.+)$", line.strip())
        if m:
            info[m.group(2).strip()] = (m.group(1).lower(), None)

files = {
    "macos-aarch64": f"{p}-universal-apple-darwin.dmg",
    "macos-x86_64": f"{p}-universal-apple-darwin.dmg",
    "windows-x86_64": f"{p}-universal-setup.exe",
    "windows-aarch64": f"{p}-universal-setup.exe",
    "linux-x86_64": f"{p}-universal-linux.sh",
    "linux-aarch64": f"{p}-universal-linux.sh",
}
platforms = {}
for key, name in files.items():
    entry = {"url": f"{base}/{name}"}
    sha, size = info.get(name, (None, None))
    if sha:
        entry["sha256"] = sha
        if size:
            entry["size"] = size
    else:
        print(f"warning: no sha256 for {name}; the app will not "
              f"auto-launch it", file=sys.stderr)
    platforms[key] = entry

# empty notes keep the ones already in update.json
if not notes_pt and not notes_en:
    try:
        with open("update.json") as f:
            old = json.load(f)
        notes_pt, notes_en = old.get("notes_pt", ""), old.get("notes_en", "")
    except (OSError, ValueError):
        pass
manifest = {
    "version": version,
    "tag": tag,
    "notes_pt": notes_pt,
    "notes_en": notes_en,
    "platforms": platforms,
}
with open("update.json", "w") as f:
    json.dump(manifest, f, indent=1, ensure_ascii=False)
    f.write("\n")
print(f"update.json: {tag}")
PY
