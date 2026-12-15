#!/usr/bin/env bash
# The official plugin gate (docs/building.md "Validating"): every bundle of
# scripts/bundle-plugin-suite.sh (the rack and the four singles) must pass
# BOTH validators, and any failure exits 1 naming the bundle and validator:
#   1. Steinberg's official VST3 validator, built from the pinned SDK
#      checkout below (MIT since SDK 3.8; only the validator target, via
#      scripts/validator/CMakeLists.txt). Extensive tests (-e) with
#      --extensive / VALIDATE_EXTENSIVE=1, as the release gate runs it.
#   2. pluginval (Tracktion) at strictness 5 by default; --strictness 10 /
#      PLUGINVAL_STRICTNESS=10 for the release gate (parameter fuzzing,
#      thread-safety and state checks; GUI tests skipped, no display in CI).
#
#   scripts/validate-plugin.sh [BUNDLE_DIR] [--strictness N] [--extensive]
#                              [--only steinberg|pluginval]
#
# BUNDLE_DIR defaults to target/bundled and must hold the five suite bundles
# (a missing single fails here, not in a host); VALIDATE_ALLOW_PARTIAL=1
# validates whatever .vst3 is there, for a one-bundle local check.
# Hosts: Linux x86_64, macOS and Windows (Git Bash; pluginval needs a display
# on Linux, so it runs under xvfb-run when DISPLAY is empty).
# Downloads and the validator build are cached under
# ${VALIDATORS_CACHE:-target/validators}: the pluginval asset is re-checked
# against its pinned SHA-256 on every run, the SDK is fetched by pinned
# commit (submodules base/cmake/pluginterfaces/public.sdk only) and rebuilt
# only when the pin changes. Nothing is vendored into the repository.
# A missing tool (git, cmake, a C++ compiler, curl, unzip) is a clear
# failure, never a silent skip: a gate that did not run did not pass.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bundles=$root/target/bundled
strictness=${PLUGINVAL_STRICTNESS:-5}
extensive=${VALIDATE_EXTENSIVE:-0}
only=all
while [ $# -gt 0 ]; do
    case $1 in
        --strictness)
            [ $# -ge 2 ] || { echo "validators: --strictness requires a value (e.g. --strictness 10)" >&2; exit 2; }
            strictness=$2; shift 2 ;;
        --extensive) extensive=1; shift ;;
        --only)
            [ $# -ge 2 ] || { echo "validators: --only requires a value (steinberg|pluginval)" >&2; exit 2; }
            only=$2; shift 2 ;;
        -*) echo "validators: unknown option $1" >&2; exit 2 ;;
        *) bundles=$1; shift ;;
    esac
done
case $only in all|steinberg|pluginval) ;; *) echo "validators: --only steinberg|pluginval" >&2; exit 2 ;; esac
case $strictness in ''|*[!0-9]*) echo "validators: strictness must be a number" >&2; exit 2 ;; esac

shopt -s nullglob
vst3_bundles=("$bundles"/*.vst3)
[ "${#vst3_bundles[@]}" -gt 0 ] || {
    echo "validators: no bundle in $bundles (scripts/bundle-plugin-suite.sh)" >&2
    exit 1
}
if [ "${VALIDATE_ALLOW_PARTIAL:-0}" != 1 ]; then
    for name in "OpenRB-338" "Reborn 303" "Reborn 808" "Reborn 909" "Reborn 3-M4T1C"; do
        [ -e "$bundles/$name.vst3" ] || {
            echo "validators: missing bundle $name.vst3 in $bundles" >&2
            exit 1
        }
    done
fi

# The pins. A new version is a deliberate edit of these lines with its
# checksum / commit, verified by running the gate.
gh=https://github.com
pv_base=$gh/Tracktion/pluginval/releases/download/v1.0.4
sdk_commit=3cdf9ca5d1f5b1b21e0a86832aa4abe55607bd96 # VST3 SDK 3.8.1
case $(uname -s) in
    Darwin)
        os=macos
        pv_asset=pluginval_macOS.zip
        pv_sha=3c4c533bda0c5059eea3ddaea752d757ee2025041f0f47e6bcb0e87f6082b29f
        pv_rel=pluginval.app/Contents/MacOS/pluginval
        exe=
        ;;
    Linux)
        [ "$(uname -m)" = x86_64 ] || { echo "validators: Linux x86_64 only" >&2; exit 1; }
        os=linux
        pv_asset=pluginval_Linux.zip
        pv_sha=c01c49d8063965c4c2dea8324468336768f5c9139e0b1caebde14c2400b55352
        pv_rel=pluginval
        exe=
        ;;
    MINGW*|MSYS*|CYGWIN*)
        os=windows
        pv_asset=pluginval_Windows.zip
        pv_sha=c08e61ce3b96db41636f8ec7e76f4c7e2c13ebdac7fa1b5a1f52b4f32ec715ab
        pv_rel=pluginval.exe
        exe=.exe
        ;;
    *) echo "validators: Linux, macOS and Windows only (docs/building.md)" >&2; exit 1 ;;
esac

cache=${VALIDATORS_CACHE:-$root/target/validators}
mkdir -p "$cache"
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi; }
need() { command -v "$1" >/dev/null || { echo "validators: $1 not found, the gate cannot run" >&2; exit 1; }; }

# --- pluginval: pinned asset, checksum checked on every run ----------------
pv=
if [ "$only" != steinberg ]; then
    need curl
    pv_dir=$cache/pluginval-1.0.4-$os
    if [ ! -e "$pv_dir/$pv_asset" ]; then
        mkdir -p "$pv_dir"
        curl -fsSL --retry 3 -o "$pv_dir/$pv_asset.part" "$pv_base/$pv_asset"
        mv "$pv_dir/$pv_asset.part" "$pv_dir/$pv_asset"
    fi
    [ "$(sha256 "$pv_dir/$pv_asset" | cut -d' ' -f1)" = "$pv_sha" ] || {
        echo "validators: checksum mismatch for $pv_asset (delete $pv_dir and re-run)" >&2
        exit 1
    }
    if [ ! -e "$pv_dir/$pv_rel" ]; then
        # unzip is absent on the windows runner's Git Bash; python3 is not
        if command -v unzip >/dev/null; then
            unzip -q -o "$pv_dir/$pv_asset" -d "$pv_dir"
        else
            need python3
            python3 -m zipfile -e "$pv_dir/$pv_asset" "$pv_dir"
        fi
    fi
    pv=$pv_dir/$pv_rel
    chmod +x "$pv" 2>/dev/null || true
fi

# --- Steinberg validator: pinned SDK commit, built once per pin ------------
validator=
if [ "$only" != pluginval ]; then
    need git; need cmake
    sdk=$cache/vst3sdk-$sdk_commit
    if [ ! -e "$sdk/public.sdk/samples/vst-hosting/validator/CMakeLists.txt" ]; then
        rm -rf "$sdk.part"
        mkdir -p "$sdk.part"
        git -C "$sdk.part" init -q
        git -C "$sdk.part" remote add origin "$gh/steinbergmedia/vst3sdk.git"
        git -C "$sdk.part" fetch -q --depth 1 origin "$sdk_commit"
        git -C "$sdk.part" checkout -q FETCH_HEAD
        git -C "$sdk.part" submodule update -q --init --depth 1 \
            base cmake pluginterfaces public.sdk
        rm -rf "$sdk"
        mv "$sdk.part" "$sdk"
    fi
    build=$cache/validator-build-$os-$(uname -m)
    validator=$build/bin/Release/validator$exe
    if [ ! -e "$validator" ] || [ ! -e "$build/.pin-$sdk_commit" ]; then
        echo "validators: building Steinberg validator (SDK $sdk_commit)"
        VST3_SDK_ROOT=$sdk cmake -S "$root/scripts/validator" -B "$build" \
            -DCMAKE_BUILD_TYPE=Release
        cmake --build "$build" --config Release --target validator
        touch "$build/.pin-$sdk_commit"
    fi
    [ -e "$validator" ] || { echo "validators: validator build made no $validator" >&2; exit 1; }
fi

# --- run both on every bundle; collect failures, never mask one ------------
status=0
failed=()
for vst3_bundle in "${vst3_bundles[@]}"; do
    if [ -n "$validator" ]; then
        echo "=== Steinberg validator (extensive=$extensive): $vst3_bundle"
        args=()
        [ "$extensive" = 1 ] && args=(-e)
        # ${args[@]+...}: bash 3.2 (macOS) errors on an empty array under set -u
        rc=0; "$validator" ${args[@]+"${args[@]}"} "$vst3_bundle" || rc=$?
        if [ $rc -ne 0 ]; then
            echo "validators: Steinberg validator FAILED (exit $rc) on $vst3_bundle" >&2
            status=1; failed+=("steinberg: $vst3_bundle")
        fi
    fi
    if [ -n "$pv" ]; then
        echo "=== pluginval (strictness $strictness): $vst3_bundle"
        run_pv=("$pv" --strictness-level "$strictness" --skip-gui-tests --validate "$vst3_bundle")
        if [ "$os" = linux ] && [ -z "${DISPLAY:-}" ]; then
            need xvfb-run
            rc=0; xvfb-run -a "${run_pv[@]}" || rc=$?
            [ $rc -eq 0 ] || { echo "validators: pluginval FAILED (exit $rc) on $vst3_bundle" >&2; status=1; failed+=("pluginval: $vst3_bundle"); }
        else
            rc=0; "${run_pv[@]}" || rc=$?
            [ $rc -eq 0 ] || { echo "validators: pluginval FAILED (exit $rc) on $vst3_bundle" >&2; status=1; failed+=("pluginval: $vst3_bundle"); }
        fi
    fi
done

if [ $status -eq 0 ]; then
    echo "validators: passed (${#vst3_bundles[@]} bundles, strictness $strictness)"
else
    echo "validators: FAILED:" >&2
    printf '  %s\n' "${failed[@]}" >&2
fi
exit $status
