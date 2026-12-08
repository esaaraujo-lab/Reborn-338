#!/usr/bin/env bash
# Builds dist/<target>/OpenRB-338-Plugins-<YYYY.MMDD.HHMM>-<target>.tar.gz for one Linux
# target (Fase 5): the plugin suite's five VST3 bundles, the Linux release asset next to
# the macOS .pkg and the Windows installer. It takes the bundles scripts/build.sh made in
# dist/<target>/plugins/ (release.yml downloads them from the Linux package job); it
# builds nothing. Environment as scripts/package.sh.
#
#   scripts/package-plugins.sh x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu
#
# The archive holds the five bundles and a readme: copy the bundles into a plugin folder
# (~/.vst3, or /usr/lib/vst3 for all users), then rescan plugins in the host. There is no
# Linux installer: the AppImage is the standalone app only, and a .deb would tie the
# suite to one distribution's layout.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
target=${1:?usage: scripts/package-plugins.sh x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu}
case $target in
    *-unknown-linux-gnu) ;;
    *) echo "not a Linux target: $target" >&2; exit 2 ;;
esac
dist=${DIST:-$root/dist}
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$("$root/scripts/version.sh")
name=OpenRB-338-Plugins-$version-$target

plugins=$dist/$target/plugins
for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    [ -e "$plugins/$p" ] || { echo "missing $plugins/$p" >&2; exit 1; }
done

stage=$dist/$target/plugins-stage/$name
rm -rf "$dist/$target/plugins-stage"
mkdir -p "$stage"
for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    cp -R "$plugins/$p" "$stage/$p"
done
cp "$root/LICENSE" "$stage/LICENSE"
cat > "$stage/README.txt" <<EOF
OpenRB-338 plugins $version ($target)

The VST 3 instruments of OpenRB-338, an engine that reimplements Propellerhead ReBirth
RB-338 2.01: the rack (OpenRB-338.vst3, two TB-303s, TR-808, TR-909 and the 3-M4T1C) and
the four singles (Reborn 303, Reborn 808, Reborn 909, Reborn 3-M4T1C), one machine each.

Install: copy the bundles into a plugin folder, then rescan plugins in the host:

  VST3: ~/.vst3/   (or /usr/lib/vst3 for all users)

The bundles are not signed. They need no file of the original program: the standard drum
kit is built in.
Licensed under the GNU General Public License, version 3 only (GPL-3.0-only; see LICENSE).
EOF

# owner, group and (with GNU tar) mtime and order are fixed; bsdtar keeps the file mtimes
epoch=${SOURCE_DATE_EPOCH:-$(date +%s)}
archive=$dist/$target/$name.tar.gz
rm -f "$archive"
if tar --version 2>/dev/null | grep -q GNU; then
    (cd "$dist/$target/plugins-stage" && tar --sort=name --owner=0 --group=0 --numeric-owner \
        --mtime="@$epoch" -cf - "$name") | gzip -n > "$archive"
else
    (cd "$dist/$target/plugins-stage" && tar --no-xattrs --uid 0 --gid 0 --numeric-owner \
        -cf - "$name") \
        | gzip -n > "$archive"
fi
rm -rf "$dist/$target/plugins-stage"
ls -l "$archive"
