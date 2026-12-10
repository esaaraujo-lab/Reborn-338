#!/usr/bin/env bash
# Builds dist/<target>/OpenRB-338-<YYYY.MMDD.HHMM>-<target>.dmg for one macOS target (the
# version is the UTC build time, scripts/version.sh; task-110, task-136): a single-architecture
# OpenRB-338.app with the CLI inside, a Live PA.app (the Live PA standalone app, the `live`
# binary as its executable), the five VST3 plugin bundles in a VST3 folder, an
# /Applications link for drag-install, the license and a readme. One image per architecture,
# Apple silicon and Intel; there is no universal binary. The .dmg is the macOS installer:
# standalone and plugins in the same image (the plugin .pkg installer is gone, removed
# 2026-12-08: deprecated and buggy).
#
#   scripts/package-dmg.sh aarch64-apple-darwin|x86_64-apple-darwin
#
# Builds the target with scripts/build.sh first (on a Mac only); SKIP_BUILD=1 uses the binaries
# already in dist/<target>/bin/ (release.yml downloads them from the macOS package job). The
# CLI sits in the bundle, at OpenRB-338.app/Contents/MacOS/orb (orb-play next to it): dragging the app to
# Applications installs both, the bundle's ad-hoc seal covers both (orb is signed first), and `orb`
# goes on PATH with one `ln -s` (README.txt). A second file next to the app would be left
# behind by the drag.
# Environment as scripts/build.sh and scripts/macos-app.sh.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dist=${DIST:-$root/dist}
target=${1:?usage: scripts/package-dmg.sh aarch64-apple-darwin|x86_64-apple-darwin}
case $target in
    aarch64-apple-darwin) arch=arm64 desc="Macs with Apple silicon (M1 and newer)" ;;
    x86_64-apple-darwin) arch=x86_64 desc="Intel Macs (get the Apple silicon image for an M1 or newer)" ;;
    *) echo "not a macOS target: $target" >&2; exit 1 ;;
esac
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$("$root/scripts/version.sh")
out=$dist/$target

if [ -z "${SKIP_BUILD:-}" ]; then
    "$root/scripts/build.sh" "$target"
fi

for b in orb orb-play OpenRB-338 live; do
    [ -f "$out/bin/$b" ] || { echo "missing $out/bin/$b" >&2; exit 1; }
    archs=$(lipo -archs "$out/bin/$b")
    [ "$archs" = "$arch" ] || { echo "$b is not $arch only: $archs" >&2; exit 1; }
done

plugins=$out/plugins
# the suite's five bundles (Fase 5): the rack and the four singles
for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    [ -e "$plugins/$p" ] || { echo "missing $plugins/$p" >&2; exit 1; }
    for b in "$plugins/$p/Contents/MacOS/"*; do
        [ -f "$b" ] || continue
        archs=$(lipo -archs "$b")
        [ "$archs" = "$arch" ] || { echo "$p binary is not $arch only: $archs" >&2; exit 1; }
    done
done

stage=$out/stage
rm -rf "$stage"
mkdir -p "$stage"
"$root/scripts/macos-app.sh" "$stage" "$out/bin/OpenRB-338" "$out/bin/orb" "$out/bin/orb-play"
# Live PA.app: the Live PA standalone app as a second bundle in the same image (the `live`
# binary is its executable; drag it onto Applications next to OpenRB-338.app). It reuses the
# OpenRB-338 icon — a second icon would need new art, and the two apps are one release — and
# the same ad-hoc signature (Apple silicon refuses an unsigned bundle). The bundle id is the
# main app's with `.livepa`, the version the same build time; LSMinimumSystemVersion is read
# from the live binary the same way macos-app.sh reads it from the UI binary.
live_app="$stage/Live PA.app"
mkdir -p "$live_app/Contents/MacOS" "$live_app/Contents/Resources"
cp -p "$out/bin/live" "$live_app/Contents/MacOS/live"
chmod 755 "$live_app/Contents/MacOS/live"
cp "$stage/OpenRB-338.app/Contents/Resources/OpenRB-338.icns" \
    "$live_app/Contents/Resources/OpenRB-338.icns"
live_minos=$(otool -l "$live_app/Contents/MacOS/live" | awk '
    $1 == "minos" { print $2 }
    $1 == "cmd" && $2 == "LC_VERSION_MIN_MACOSX" { want = 1 }
    want && $1 == "version" { print $2; want = 0 }' | sort -V | tail -1)
[ -n "$live_minos" ] || { echo "no minos in the Mach-O headers of $out/bin/live" >&2; exit 1; }
cat > "$live_app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>live</string>
    <key>CFBundleIconFile</key>
    <string>OpenRB-338</string>
    <key>CFBundleIdentifier</key>
    <string>net.emphased.openrb338.livepa</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Live PA</string>
    <key>CFBundleDisplayName</key>
    <string>Live PA</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.music</string>
    <key>LSMinimumSystemVersion</key>
    <string>$live_minos</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright (C) 2026 the OpenRB-338 authors. GPL-3.0-only.</string>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
</dict>
</plist>
EOF
plutil -lint "$live_app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$live_app/Contents/MacOS/live"
codesign --force --sign - "$live_app"
codesign --verify --deep --strict "$live_app"
ln -s /Applications "$stage/Applications"
cp "$root/LICENSE" "$stage/LICENSE"
# the VST3 plugins: the five bundles, with a readme on how to install and allow them
mkdir "$stage/VST3"
for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
    cp -R "$plugins/$p" "$stage/VST3/"
done
cat > "$stage/VST3/README.txt" <<EOF
OpenRB-338 VST3 plugins $version

The five VST3 plugin bundles: the full rack (OpenRB-338.vst3) and the four
single-machine plugins (Reborn 303, Reborn 808, Reborn 909, Reborn 3-M4T1C).

Install: copy the bundles to your VST3 folder (one of):
    ~/Library/Audio/Plug-Ins/VST3/      (just you)
    /Library/Audio/Plug-Ins/VST3/       (all users; needs administrator rights)
Then rescan plugins in your DAW. To remove a plugin, delete its bundle from that folder.

The plugins are unsigned too: the first time your DAW loads one, macOS may refuse it
("cannot be opened because the developer cannot be verified"). Allow it in
System Settings > Privacy & Security (scroll to Security, click "Allow Anyway"), or
in Terminal, for each bundle you use:
    xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/OpenRB-338.vst3
Allowing the app with "Allow OpenRB-338.command" does not cover the plugins: allow
each plugin once, the same way.
EOF
# Gatekeeper helper: installs the apps into /Applications (if not there yet), removes
# the quarantine attribute, and opens Privacy & Security, so macOS stops refusing the
# apps. Double-click it in the image; it asks for the administrator password to copy.
# It covers both apps of the image (OpenRB-338.app and Live PA.app). The VST3 plugins
# in the VST3 folder need the same treatment once each (see VST3/README.txt).
cat > "$stage/Allow OpenRB-338.command" <<'EOF'
#!/bin/bash
# Allow OpenRB-338 and Live PA: copies the apps to /Applications (if not there yet),
# removes the quarantine attribute, and opens Privacy & Security, so macOS stops
# refusing the apps ("cannot be opened because the developer cannot be verified").
# Double-click this file in the image. The VST3 plugins in the VST3 folder need the
# same treatment once each (see VST3/README.txt).
set -u
here=$(cd "$(dirname "$0")" && pwd)
for name in "OpenRB-338.app" "Live PA.app"; do
    app="/Applications/$name"
    if [ ! -e "$app" ]; then
        echo "copying $name to /Applications (needs your administrator password)"
        sudo cp -R "$here/$name" "$app" || {
            echo "could not copy: drag $name onto Applications yourself, then run this again" >&2
        }
    fi
    if [ -e "$app" ]; then
        echo "removing quarantine from $app"
        xattr -dr com.apple.quarantine "$app"
    fi
done
open "x-apple.systempreferences:com.apple.preference.security"
echo "Done. Open OpenRB-338 or Live PA from /Applications."
EOF
chmod +x "$stage/Allow OpenRB-338.command"
cat > "$stage/README.txt" <<EOF
OpenRB-338 $version

A reimplementation of the audio engine of Propellerhead ReBirth RB-338 2.01.

Install: drag OpenRB-338.app onto Applications. It needs no file of the original program (the
standard drum kit is built in). This image is for $desc.

Live PA is in this image too, as Live PA.app: two Reborn instances to play live, with MIDI
Clock Sync, MIDI Learn and the BCD3000/BCD2000 map. Drag it onto Applications next to
OpenRB-338.app. It keeps its learned MIDI map in ~/.config/live/learn.json (or \$LIVE_DIR).
"Allow OpenRB-338.command" in this image covers both apps.

The app is not signed or notarized, so macOS blocks it the first time ("cannot be opened because
the developer cannot be verified"). Pick one:
  - Double-click "Allow OpenRB-338.command" in this image: it copies the apps to
    /Applications, removes the quarantine attribute, and opens Privacy & Security.
  - macOS 15 (Sequoia) and newer: open the app once (it is refused), then System Settings >
    Privacy & Security, scroll to Security, click "Open Anyway" for OpenRB-338 and confirm.
    Control-click > Open no longer bypasses the check there.
  - macOS 14 and older: right-click the app, choose Open, then Open.
  - Any version, in Terminal:
        xattr -dr com.apple.quarantine /Applications/OpenRB-338.app
        xattr -dr com.apple.quarantine "/Applications/Live PA.app"

The VST3 plugins are in the VST3 folder of this image: the full rack and the four
single-machine plugins. Copy the bundles to ~/Library/Audio/Plug-Ins/VST3 (just you) or
/Library/Audio/Plug-Ins/VST3 (all users), then rescan plugins in your DAW; see
VST3/README.txt. Each plugin needs to be allowed once, the same way as the app.

The command line tool orb is inside the app, with its player orb-play next to it ("orb play" runs
it from orb's own folder, through the link too). To use it from a terminal:
    sudo ln -s /Applications/OpenRB-338.app/Contents/MacOS/orb /usr/local/bin/orb
    orb render SONG.rbs -o SONG.flac    render a song to FLAC, Ogg Vorbis or WAV
    orb --help                          all commands
    orb play SONG.rbs                   play a song

Licensed under the GNU General Public License, version 3 only (GPL-3.0-only; see LICENSE).
EOF

dmg=$out/OpenRB-338-$version-$target.dmg
rm -f "$dmg"
# the same fixed times as the bundle (macos-app.sh)
stamp=$(TZ=UTC date -r "${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m%d%H%M.%S)
find "$stage" -exec touch -h -t "$stamp" {} +
# hdiutil sometimes reports "Resource busy" right after the files were written; retry.
for attempt in 1 2 3; do
    hdiutil create -quiet -volname "OpenRB-338" -srcfolder "$stage" -fs HFS+ \
        -format UDZO -ov "$dmg" && break
    [ "$attempt" -lt 3 ] || { echo "hdiutil create failed" >&2; exit 1; }
    sleep 5
done
rm -rf "$stage"
ls -l "$dmg"
