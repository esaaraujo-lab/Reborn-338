#!/usr/bin/env bash
# Checks the plugin .pkg's preinstall script (scripts/pkg/preinstall, task-278) without
# installing anything: it runs the script against a scratch "volume" in a temporary folder
# (the script's $3) with a stand-in pkgutil first on PATH, and asserts that
#   - the old VST3 bundles (the rack and the four singles) and OpenRB-338.clap are gone,
#   - every other file in the VST3 and CLAP folders (and the folders) is still there,
#   - the receipt of the old CLAP package is forgotten (pkgutil --forget the identifier).
# It also runs the script on a volume with none of the bundles (a fresh Mac). No /Library is
# read or written. Runs on macOS and Linux (CI: ci.yml).
#
#   scripts/test-pkg-scripts.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
script=$root/scripts/pkg/preinstall
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

# a stand-in pkgutil: records its arguments
mkdir "$tmp/bin"
cat > "$tmp/bin/pkgutil" <<EOF
#!/bin/sh
echo "\$@" >> "$tmp/pkgutil.log"
EOF
chmod +x "$tmp/bin/pkgutil"

vol=$tmp/vol
plug=$vol/Library/Audio/Plug-Ins
mkdir -p "$plug/VST3/OpenRB-338.vst3/Contents/MacOS" "$plug/VST3/Other.vst3" \
    "$plug/CLAP/OpenRB-338.clap/Contents/MacOS" "$plug/CLAP/Other.clap" \
    "$plug/CLAP/OpenRB-338.clap.keep"
for b in "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    mkdir -p "$plug/VST3/$b/Contents/MacOS"
    touch "$plug/VST3/$b/Contents/MacOS/orb-plugin-single"
done
touch "$plug/VST3/OpenRB-338.vst3/Contents/MacOS/OpenRB-338" \
    "$plug/CLAP/OpenRB-338.clap/Contents/MacOS/OpenRB-338" "$plug/CLAP/note.txt"

PATH=$tmp/bin:$PATH sh "$script" "" "" "$vol" || fail "the script failed"

[ ! -e "$plug/VST3/OpenRB-338.vst3" ] || fail "the old VST3 bundle is still there"
for b in "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    [ ! -e "$plug/VST3/$b" ] || fail "the old single $b is still there"
done
[ ! -e "$plug/CLAP/OpenRB-338.clap" ] || fail "the old CLAP bundle is still there"
[ -d "$plug/VST3/Other.vst3" ] || fail "another VST3 plugin was removed"
[ -d "$plug/CLAP/Other.clap" ] || fail "another CLAP plugin was removed"
[ -d "$plug/CLAP/OpenRB-338.clap.keep" ] || fail "a sibling of the bundle was removed"
[ -f "$plug/CLAP/note.txt" ] || fail "a file in the CLAP folder was removed"
[ -d "$plug/CLAP" ] && [ -d "$plug/VST3" ] || fail "a plugin folder was removed"
grep -qx -- "--volume $vol --forget net.emphased.openrb338.plugin.clap" "$tmp/pkgutil.log" \
    || fail "the old CLAP receipt is not forgotten: $(cat "$tmp/pkgutil.log")"

# a fresh Mac: no folders at all; and a pkgutil that fails changes nothing
fresh=$tmp/fresh
mkdir "$fresh"
cat > "$tmp/bin/pkgutil" <<EOF
#!/bin/sh
exit 1
EOF
PATH=$tmp/bin:$PATH sh "$script" "" "" "$fresh" || fail "the script failed on a fresh volume"
[ -z "$(ls -A "$fresh")" ] || fail "the script created something on a fresh volume"

echo "pkg scripts: all passed"

# package-pkg.sh: the argument handling (the macOS tools are not here, so only the
# usage errors are checked) and the Installer background image
"$root/scripts/package-pkg.sh" --universal x86_64-apple-darwin x86_64-apple-darwin 2>/dev/null \
    && fail "--universal with the same target twice did not fail"
"$root/scripts/package-pkg.sh" --universal x86_64-unknown-linux-gnu aarch64-apple-darwin 2>/dev/null \
    && fail "--universal with a Linux target did not fail"
"$root/scripts/package-pkg.sh" windows 2>/dev/null \
    && fail "a non-macOS target did not fail"
# the background of the Installer window: the Reborn phoenix on a light background,
# 1240x836 (the Retina size of the Installer's 620x418 window)
file "$root/scripts/pkg/background.png" | grep -q "1240 x 836" \
    || fail "background.png is not 1240x836: $(file "$root/scripts/pkg/background.png")"

echo "pkg scripts: all passed"
