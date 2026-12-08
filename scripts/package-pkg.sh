#!/usr/bin/env bash
# Builds dist/<target>/OpenRB-338-Plugins-<YYYY.MMDD.HHMM>-<target>.pkg for one macOS target
# (task-238): the installer of the VST3 plugin, a release asset of its own next to the
# .dmg (the user's decision, 2026-11-17). --universal builds one .pkg for both
# architectures (Intel and Apple Silicon in the same installer, the universal binaries
# made with lipo from the two targets' bundles):
#
#   scripts/package-pkg.sh aarch64-apple-darwin|x86_64-apple-darwin
#   scripts/package-pkg.sh --universal x86_64-apple-darwin aarch64-apple-darwin
#
# Takes the bundles scripts/build.sh made in dist/<target>/plugins/ (signed ad hoc by the
# bundler, checked here); release.yml downloads them from the macOS package job
# (`plugins-<target>`). It builds nothing else. Environment as scripts/package-dmg.sh.
# The universal .pkg is built by the pkg-universal job of release.yml, which downloads
# both `plugins-<target>` artifacts; its file is dist/universal/OpenRB-338-Plugins-<version>-universal.pkg.
#
# Why a pkg and not a link in the .dmg: macOS does not create /Library/Audio/Plug-Ins/VST3, so a
# link to it is broken on a fresh Mac and a drop onto a link does not work. A pkg creates its
# install path.
# One component package, joined by productbuild. The component plist is an empty array: pkgbuild
# then records no bundle in the package, so the Installer does not look for "the same bundle"
# elsewhere by identifier (and it would also find a copy in a project folder) and just writes the
# files at the fixed install path. The preinstall script (scripts/pkg/preinstall) removes the old
# bundle first, so an upgrade leaves no stale file inside it, and removes the OpenRB-338.clap of
# the earlier releases (CLAP was dropped, task-278) and forgets that release's CLAP receipt.
# The welcome page of the Installer (productbuild --resources) says how to open the unsigned
# package and how to remove the plugin, as nothing else is next to the file. The Installer
# window shows the Reborn phoenix (scripts/pkg/background.png, the phoenix of
# site/img/icon-fenix.png in the corner of a light background, so the dark welcome text reads).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dist=${DIST:-$root/dist}
universal=0
if [ "${1:-}" = --universal ]; then
    universal=1
    t1=${2:?usage: scripts/package-pkg.sh --universal x86_64-apple-darwin aarch64-apple-darwin}
    t2=${3:?usage: scripts/package-pkg.sh --universal x86_64-apple-darwin aarch64-apple-darwin}
    # one of each architecture, in either order; both must be macOS targets
    case "$t1" in
        x86_64-apple-darwin|aarch64-apple-darwin) ;;
        *) echo "not a macOS target: $t1" >&2; exit 1 ;;
    esac
    case "$t2" in
        x86_64-apple-darwin|aarch64-apple-darwin) ;;
        *) echo "not a macOS target: $t2" >&2; exit 1 ;;
    esac
    [ "$t1" != "$t2" ] || { echo "the two targets of --universal must differ" >&2; exit 1; }
    target=universal
    hostarch="x86_64,arm64"
    out=$dist/universal
else
    target=${1:?usage: scripts/package-pkg.sh aarch64-apple-darwin|x86_64-apple-darwin}
    case $target in
        aarch64-apple-darwin) arch=arm64 hostarch=arm64 ;;
        x86_64-apple-darwin) arch=x86_64 hostarch=x86_64,arm64 ;;
        *) echo "not a macOS target: $target" >&2; exit 1 ;;
    esac
    out=$dist/$target
fi
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$("$root/scripts/version.sh")
pkg=$out/OpenRB-338-Plugins-$version-$target.pkg

# the bundles to pack. A per-arch .pkg takes them as the package job built them; the
# universal .pkg makes universal bundles first (lipo the two targets' binaries into one),
# so the pack loop below sees the same shape either way.
plugindir=$out/plugins
if [ $universal = 1 ]; then
    plugindir=$out/plugins-universal
    rm -rf "$plugindir"
    mkdir -p "$plugindir"
    for spec in "OpenRB-338.vst3:OpenRB-338" "Reborn 303.vst3:orb-plugin-single" "Reborn 808.vst3:orb-plugin-single" "Reborn 909.vst3:orb-plugin-single" "Reborn 3-M4T1C.vst3:orb-plugin-single"; do
        p=${spec%%:*}
        bin=${spec#*:}
        for t in "$t1" "$t2"; do
            [ -e "$dist/$t/plugins/$p" ] || { echo "missing $dist/$t/plugins/$p" >&2; exit 1; }
            codesign --verify --strict "$dist/$t/plugins/$p"
        done
        # the second target's bundle is the base (its Info.plist and resources are
        # arch-independent); lipo replaces only the binary with the universal one
        cp -R "$dist/$t2/plugins/$p" "$plugindir/$p"
        lipo -create "$dist/$t1/plugins/$p/Contents/MacOS/$bin" \
            "$dist/$t2/plugins/$p/Contents/MacOS/$bin" \
            -output "$plugindir/$p/Contents/MacOS/$bin"
        lipo -archs "$plugindir/$p/Contents/MacOS/$bin" | grep -qw x86_64 \
            && lipo -archs "$plugindir/$p/Contents/MacOS/$bin" | grep -qw arm64 \
            || { echo "$p is not universal" >&2; exit 1; }
        # lipo broke the bundler's ad-hoc signature: re-sign ad hoc, then verify
        codesign -s - --force "$plugindir/$p"
        codesign --verify --strict "$plugindir/$p"
    done
fi

pkgwork=$out/pkgwork
rm -rf "$pkgwork"
mkdir -p "$pkgwork/pkgs" "$pkgwork/resources"
mkdir -p "$pkgwork/root" "$pkgwork/scripts"
# the Reborn phoenix in the Installer window (the background of the distribution below)
cp "$root/scripts/pkg/background.png" "$pkgwork/resources/background.png"
# the suite's five bundles (Fase 5): the rack and the four singles. The singles' library
# inside the bundle is orb-plugin-single (the bundle was renamed after the bundling, so
# the folder name and the binary name differ); the rack's binary is its own name.
for spec in "OpenRB-338.vst3:OpenRB-338" "Reborn 303.vst3:orb-plugin-single" "Reborn 808.vst3:orb-plugin-single" "Reborn 909.vst3:orb-plugin-single" "Reborn 3-M4T1C.vst3:orb-plugin-single"; do
    p=${spec%%:*}
    bin=${spec#*:}
    [ -e "$plugindir/$p" ] || { echo "missing $plugindir/$p" >&2; exit 1; }
    codesign --verify --strict "$plugindir/$p"
    if [ $universal = 1 ]; then
        lipo -archs "$plugindir/$p/Contents/MacOS/$bin" | grep -qw x86_64 \
            && lipo -archs "$plugindir/$p/Contents/MacOS/$bin" | grep -qw arm64 \
            || { echo "$p is not universal" >&2; exit 1; }
    else
        lipo -archs "$plugindir/$p/Contents/MacOS/$bin" | grep -qx "$arch" \
            || { echo "$p is not $arch only" >&2; exit 1; }
    fi
    cp -R "$plugindir/$p" "$pkgwork/root/$p"
    # no extended attributes (a quarantine flag, com.apple.provenance) in the payload: pkgbuild
    # would store each as a ._ file
    xattr -cr "$pkgwork/root/$p"
    codesign --verify --strict "$pkgwork/root/$p"
done
# the preinstall script (scripts/pkg/preinstall, tested by scripts/test-pkg-scripts.sh): removes
# the old VST3 bundle and the OpenRB-338.clap of the earlier releases (only that bundle)
cp "$root/scripts/pkg/preinstall" "$pkgwork/scripts/preinstall"
chmod 755 "$pkgwork/scripts/preinstall"
cat > "$pkgwork/component.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<array/>
</plist>
EOF
pkgbuild --quiet --root "$pkgwork/root" \
    --component-plist "$pkgwork/component.plist" \
    --install-location "/Library/Audio/Plug-Ins/VST3" \
    --scripts "$pkgwork/scripts" \
    --identifier "net.emphased.openrb338.plugin.vst3" --version "$version" \
    --ownership recommended "$pkgwork/pkgs/vst3.pkg"

if [ $universal = 1 ]; then
    universal_note="Universal installer: Intel and Apple Silicon in the same package."
else
    universal_note=""
fi
cat > "$pkgwork/resources/welcome.txt" <<EOF
OpenRB-338 plugins $version
$universal_note

The VST 3 instruments of OpenRB-338, an engine that reimplements Propellerhead ReBirth
RB-338 2.01: the rack (OpenRB-338.vst3, two TB-303s, TR-808, TR-909 and the 3-M4T1C) and
the four singles (Reborn 303, Reborn 808, Reborn 909, Reborn 3-M4T1C), one machine each.

This installs, for all users (it asks for an admin password once):
  OpenRB-338.vst3, Reborn 303.vst3, Reborn 808.vst3, Reborn 909.vst3 and
  Reborn 3-M4T1C.vst3 into /Library/Audio/Plug-Ins/VST3
The folder is created if it does not exist. Installing again replaces the old bundles. Rescan
plugins in your host afterwards.

This installer is not signed or notarized, so macOS blocks it the first time you open it:
  - macOS 15 (Sequoia) and newer: open it once (it is refused), then System Settings >
    Privacy & Security, scroll to Security, click "Open Anyway" and confirm.
  - macOS 14 and older: right-click the installer, choose Open, then Open.
The plugin is signed ad hoc only. It is not quarantined, so they need no xattr command
(checked on macOS 15). If a host still refuses it: sudo xattr -dr com.apple.quarantine on the
bundle.

To remove the plugins, delete the five bundles from /Library/Audio/Plug-Ins/VST3 (a pkg has
no uninstaller).
EOF

cat > "$pkgwork/distribution.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>OpenRB-338 Plugins</title>
    <background file="background.png" alignment="topleft" scaling="tofit"/>
    <welcome file="welcome.txt" mime-type="text/plain"/>
    <options customize="never" require-scripts="false" hostArchitectures="$hostarch"/>
    <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
    <choices-outline>
        <line choice="vst3"/>
    </choices-outline>
    <choice id="vst3" title="VST3 plugins" start_selected="true" start_enabled="true" start_visible="true" description="The five VST3 bundles (OpenRB-338.vst3, Reborn 303.vst3, Reborn 808.vst3, Reborn 909.vst3, Reborn 3-M4T1C.vst3), installed in /Library/Audio/Plug-Ins/VST3 for all users.">
        <pkg-ref id="net.emphased.openrb338.plugin.vst3"/>
    </choice>
    <pkg-ref id="net.emphased.openrb338.plugin.vst3" version="$version" onConclusion="none">vst3.pkg</pkg-ref>
</installer-gui-script>
EOF
rm -f "$pkg"
productbuild --quiet --distribution "$pkgwork/distribution.xml" \
    --resources "$pkgwork/resources" --package-path "$pkgwork/pkgs" "$pkg"
rm -rf "$pkgwork"
ls -l "$pkg"
