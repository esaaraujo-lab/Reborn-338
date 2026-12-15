#!/bin/sh
# APK NATIVO do Reborn 338: motor Rust (orb-android cdylib, eframe/winit
# NativeActivity, cpal/AAudio, midir/AMidi). Sem WebView, sem web.
# Requer: JDK 17, Android SDK (build-tools + platform-34), NDK ($ANDROID_NDK_HOME
# ou $ANDROID_HOME/ndk/<versao>), rustup target aarch64-linux-android.
# Saida: android/app/build/outputs/apk/native/reborn-338-native.apk
set -e
cd "$(dirname "$0")/.."
JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk-17}"
ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
NDK="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/*/ 2>/dev/null | sort -V | tail -1)}"
NDK="${NDK%/}"
[ -d "$NDK" ] || { echo "NDK nao encontrado (ANDROID_NDK_HOME)" >&2; exit 1; }
BT="$ANDROID_HOME/build-tools/34.0.0"
[ -d "$BT" ] || BT="$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -1)"
BT="${BT%/}"
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
API=29 # libamidi (MIDI nativo) só existe do Android 10 em diante
export PATH="$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/aarch64-linux-android$API-clang"
export CC_aarch64_linux_android="$TOOLCHAIN/aarch64-linux-android$API-clang"
export CXX_aarch64_linux_android="$TOOLCHAIN/aarch64-linux-android$API-clang++"
export AR_aarch64_linux_android="$TOOLCHAIN/llvm-ar"
export CARGO_INCREMENTAL=0

read VERSION_CODE VERSION_NAME < android/version.txt
export REBORN_VERSION_CODE="$VERSION_CODE"
cargo build --locked --release -p orb-android --target aarch64-linux-android

OUT=android/app/build/outputs/apk/native
WORK=android/app/build/native
rm -rf "$WORK"
mkdir -p "$WORK/lib/arm64-v8a" "$OUT"
cp target/aarch64-linux-android/release/liborb_android.so "$WORK/lib/arm64-v8a/"
"$TOOLCHAIN/llvm-strip" "$WORK/lib/arm64-v8a/liborb_android.so" || true

"$BT/aapt2" compile --dir android/app/src/main/res -o "$WORK/compiled.zip"
"$BT/aapt2" link -I "$ANDROID_HOME/platforms/android-34/android.jar" \
    --manifest android/native/AndroidManifest.xml \
    --version-code "$VERSION_CODE" --version-name "$VERSION_NAME" \
    --min-sdk-version $API --target-sdk-version 34 \
    -o "$WORK/app.unaligned.apk" "$WORK/compiled.zip" --auto-add-overlay
python3 -c "
import zipfile
z = zipfile.ZipFile('$WORK/app.unaligned.apk', 'a', zipfile.ZIP_STORED)
z.write('$WORK/lib/arm64-v8a/liborb_android.so', 'lib/arm64-v8a/liborb_android.so')
z.close()
"
"$BT/zipalign" -f 4 "$WORK/app.unaligned.apk" "$WORK/app.aligned.apk"
# Assinatura SEMPRE a mesma (Elton 15/12): nunca gerar keystore novo,
# senao o APK nao instala por cima. CI injeta do secret ANDROID_KEYSTORE_B64.
[ -f android/debug.keystore ] || { echo "android/debug.keystore ausente: assinatura fixa obrigatoria" >&2; exit 1; }
"$BT/apksigner" sign --ks android/debug.keystore --ks-pass pass:android \
    --key-pass pass:android --out "$OUT/reborn-338-native.apk" "$WORK/app.aligned.apk"
"$BT/apksigner" verify "$OUT/reborn-338-native.apk"
ls -la "$OUT/reborn-338-native.apk"
