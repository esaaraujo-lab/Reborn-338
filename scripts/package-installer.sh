#!/usr/bin/env bash
# Builds dist/<target>/OpenRB-338-<YYYY.MMDD.HHMM>-<x64|arm64>-setup.exe, the NSIS installer of
# OpenRB-338, orb and live (Live PA, the live performance app) for a Windows target (task-111; the version is the UTC build time,
# scripts/version.sh). With `universal` it builds ONE
# dist/universal/OpenRB-338-<YYYY.MMDD.HHMM>-universal-setup.exe carrying both architectures:
# the NSIS stub is 32-bit x86, so it runs on x64 and on Windows on Arm (emulated), reads the
# native architecture from the registry and installs only the matching binaries and plugins --
# the Windows counterpart of the universal .dmg, so a release ships one setup.exe, not two.
#
#   scripts/package-installer.sh x86_64-pc-windows-msvc|aarch64-pc-windows-msvc|universal
#
# Builds the target with scripts/build.sh first; SKIP_BUILD=1 uses the binaries already in
# dist/<target>/bin/ and the plugin bundles in dist/<target>/plugins/ (release.yml downloads
# them from the package jobs; the plugin is the installer's optional component). makensis runs
# on any host (macOS: brew install makensis; Ubuntu: apt install nsis; Windows runners: choco install
# nsis), so one script serves this Mac and CI. The installer itself is scripts/installer/
# openrb.nsi; docs/building.md ("The Windows installer") describes it.
# Environment as scripts/build.sh. MAKENSIS names the makensis to use; MAKENSIS_FLAGS replaces
# the default flag -WX (release.yml sets it empty: Ubuntu's NSIS is older than the 3.13 this
# was written against, and a new warning there should not stop a release).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
target=${1:?usage: scripts/package-installer.sh x86_64-pc-windows-msvc|aarch64-pc-windows-msvc|universal}
dist=${DIST:-$root/dist}
case $target in
    x86_64-pc-windows-msvc) arch=x64; targets=$target ;;
    aarch64-pc-windows-msvc) arch=arm64; targets=$target ;;
    universal) arch=universal; targets="x86_64-pc-windows-msvc aarch64-pc-windows-msvc" ;;
    *) echo "not a Windows target: $target" >&2; exit 2 ;;
esac
arch_of() { case $1 in x86_64-*) echo x64 ;; *) echo arm64 ;; esac; }
makensis=${MAKENSIS:-makensis}
command -v "$makensis" >/dev/null || {
    echo "makensis is missing (brew install makensis; apt install nsis; choco install nsis)" >&2
    exit 1
}
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$("$root/scripts/version.sh")

for t in $targets; do
    [ -n "${SKIP_BUILD:-}" ] || "$root/scripts/build.sh" "$t"
    for f in OpenRB-338.exe orb.exe orb-play.exe live.exe; do
        [ -f "$dist/$t/bin/$f" ] || { echo "missing $dist/$t/bin/$f (run scripts/build.sh $t)" >&2; exit 1; }
    done
    # the suite's five bundles (Fase 5): the rack and the four singles
    for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
        [ -e "$dist/$t/plugins/$p" ] || { echo "missing $dist/$t/plugins/$p (run scripts/build.sh $t)" >&2; exit 1; }
    done
done

# The license page and the readme are shown by Windows programs: CRLF line ends.
stage=$dist/$target/installer-stage
rm -rf "$stage"
mkdir -p "$stage"
# the readme names the architecture; the universal one says what it does instead
arch_label=$arch
[ "$arch" = universal ] && arch_label="universal: x64 + arm64, installs the build for this PC"
crlf() { awk '{ printf "%s\r\n", $0 }' "$1" > "$2"; }
crlf "$root/LICENSE" "$stage/LICENSE.txt"
# the x86_64 build carries ASIO: its SDK's license and notices (task-193); the universal
# installer carries that build too, so it carries the notices
notices=
if [ "$arch" != arm64 ]; then
    "$root/scripts/asio-notices.sh" "$stage/notices.in"
    crlf "$stage/notices.in" "$stage/THIRD-PARTY-NOTICES.txt"
    rm "$stage/notices.in"
    notices=1
fi
cat > "$stage/readme.in" <<EOF
OpenRB-338 $version ($arch_label)

A reimplementation of the audio engine of Propellerhead ReBirth RB-338 2.01.
It needs no file of the original program: the standard drum kit is built in.

OpenRB-338.exe is the desktop app (Start menu: OpenRB-338). orb.exe is the command line tool, and orb-play.exe
the player that "orb play" runs (keep it next to orb.exe). live.exe is Live PA, the live
performance app: two Reborn instances to play live, with MIDI Clock Sync, MIDI Learn and the
BCD3000/BCD2000 map (Start menu: Live PA; the learned map lives in %APPDATA%\\live\\learn.json):

  orb render SONG.rbs -o SONG.flac    render a song to FLAC, Ogg Vorbis or WAV
  orb --help                          all commands
  orb-play SONG.rbs                   play a song (also: orb play SONG.rbs)

To run orb from any folder, add this folder to your PATH: run the installer again with "Add orb to
the PATH" ticked, or add it in Settings > System > About > Advanced system settings > Environment
Variables. The uninstaller (Settings > Apps) removes what the installer added; your songs and the
settings file (%APPDATA%\OpenRB-338) are kept.

The installer is for all users and asks for administrator rights: the program goes to Program
Files, the optional PATH entry to the machine's PATH. The VST3 plugins (component "VST3 plugins",
on by default) go to the plugin folder every host scans: the five bundles (OpenRB-338.vst3, Reborn
303.vst3, Reborn 808.vst3, Reborn 909.vst3, Reborn 3-M4T1C.vst3) to %COMMONPROGRAMFILES%\VST3.
Rescan plugins in your host. The uninstaller removes the plugins and nothing else in that folder.

An earlier per-user install (versions before the plugins) is not removed: take it out in
Settings > Apps.

The installer and the programs are not signed, so Windows SmartScreen may say "Windows protected
your PC": choose "More info", then "Run anyway".
Licensed under the GNU General Public License, version 3 only (GPL-3.0-only; see LICENSE.txt).
EOF
if [ -n "$notices" ]; then
    cat >> "$stage/readme.in" <<'EOF'

OpenRB-338.exe can play through ASIO drivers: Options > Audio Output..., Driver: ASIO. The default
stays WASAPI; ASIO is never chosen by itself. THIRD-PARTY-NOTICES.txt holds the license of the
ASIO SDK.
ASIO is a trademark and software of Steinberg Media Technologies GmbH.
EOF
fi
crlf "$stage/readme.in" "$stage/README.txt"
rm "$stage/readme.in"
# NSIS stores the time of every file it packs: copy all of them here and give them the build
# time, so two runs of one build make the same installer (BSD date -r, GNU date -d)
cp "$root/scripts/installer/path.ps1" "$stage/"
# one payload folder per architecture ($stage/<arch>/ with its exes and plugins/); a
# single-architecture installer stages just its own, the universal one both
for t in $targets; do
    a=$(arch_of "$t")
    mkdir -p "$stage/$a/plugins"
    cp "$dist/$t/bin/OpenRB-338.exe" "$dist/$t/bin/orb.exe" "$dist/$t/bin/orb-play.exe" \
        "$dist/$t/bin/live.exe" "$stage/$a/"
    # the plugin bundles (Fase 5): five .vst3 folders on Windows
    for p in "OpenRB-338.vst3" "Reborn 303.vst3" "Reborn 808.vst3" "Reborn 909.vst3" "Reborn 3-M4T1C.vst3"; do
        cp -R "$dist/$t/plugins/$p" "$stage/$a/plugins/"
        [ -d "$stage/$a/plugins/$p" ] || { echo "$p must be a folder" >&2; exit 1; }
    done
done
stamp=$(TZ=UTC date -r "$SOURCE_DATE_EPOCH" +%Y%m%d%H%M.%S 2>/dev/null \
    || TZ=UTC date -d "@$SOURCE_DATE_EPOCH" +%Y%m%d%H%M.%S)
find "$stage" -exec touch -t "$stamp" {} +

out=$dist/$target/OpenRB-338-$version-$arch-setup.exe
rm -f "$out"
# shellcheck disable=SC2086  # the flags are words on purpose
# -WX (the default of MAKENSIS_FLAGS; set it empty to drop it): a warning fails the build. The time inside the file comes from SOURCE_DATE_EPOCH.
defines=("-DICON=$root/scripts/installer/phoenix.ico" "-DVERSION=$version" "-DARCH=$arch"
    "-DSTAGEDIR=$stage" "-DPATHPS1=$stage/path.ps1" "-DOUTFILE=$out")
[ -n "$notices" ] && defines+=("-DNOTICES=$stage/THIRD-PARTY-NOTICES.txt")
if [ "$arch" = universal ]; then
    defines+=("-DBINDIR_X64=$stage/x64" "-DBINDIR_ARM64=$stage/arm64"
        "-DPLUGINDIR_X64=$stage/x64/plugins" "-DPLUGINDIR_ARM64=$stage/arm64/plugins")
else
    defines+=("-DBINDIR=$stage/$arch" "-DPLUGINDIR=$stage/$arch/plugins")
fi
# shellcheck disable=SC2086  # the flags are words on purpose
"$makensis" -V2 ${MAKENSIS_FLAGS--WX} "${defines[@]}" "$root/scripts/installer/openrb.nsi"
rm -rf "$stage"
ls -l "$out"
