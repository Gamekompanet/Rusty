#!/usr/bin/env bash
# Build the native Android TV port. Signing key must be owner-provided and outside the repo.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
: "${ANDROID_HOME:?SDK path required}"
: "${ANDROID_NDK_HOME:?NDK path required}"
TOOLS="${ANDROID_BUILD_TOOLS:-$ANDROID_HOME/build-tools/35.0.0}"
PLATFORM="$ANDROID_HOME/platforms/android-35/android.jar"
NDK="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
BUILD="$ROOT/android/out"
mkdir -p "$BUILD/classes" "$BUILD/dex" "$BUILD/resources"
rm -rf "$BUILD/classes" "$BUILD/dex" "$BUILD/resources"
mkdir -p "$BUILD/classes" "$BUILD/dex" "$BUILD/resources"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/aarch64-linux-android26-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$NDK/armv7a-linux-androideabi26-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$NDK/x86_64-linux-android26-clang"
export CARGO_TARGET_I686_LINUX_ANDROID_LINKER="$NDK/i686-linux-android26-clang"
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
for target in aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android;do
 cargo build --manifest-path android/native/Cargo.toml --release --locked --target "$target"
done
"$TOOLS/aapt2" compile --dir android/app/src/main/res -o "$BUILD/resources/res.zip"
"$TOOLS/aapt2" link -I "$PLATFORM" --manifest android/app/src/main/AndroidManifest.xml --java "$BUILD/resources" -o "$BUILD/base.apk" "$BUILD/resources/res.zip"
find android/app/src/main/java "$BUILD/resources" -name '*.java' -print0 | xargs -0 "$JAVA_HOME/bin/javac" -source 8 -target 8 -classpath "$PLATFORM" -d "$BUILD/classes"
# Java compiler emits only application classes; standard Android framework is not bundled.
(cd "$BUILD/classes" && zip -q -r "$BUILD/classes.jar" .)
"$TOOLS/d8" --min-api 26 --lib "$PLATFORM" --output "$BUILD/dex" "$BUILD/classes.jar"
python3 - "$BUILD" <<'PY'
from pathlib import Path
import zipfile,sys
b=Path(sys.argv[1])
with zipfile.ZipFile(b/'base.apk','a',zipfile.ZIP_DEFLATED) as z:
 z.write(b/'dex/classes.dex','classes.dex')
 for abi,target in [('arm64-v8a','aarch64-linux-android'),('armeabi-v7a','armv7-linux-androideabi'),('x86_64','x86_64-linux-android'),('x86','i686-linux-android')]:
  z.write(Path('android/native/target')/target/'release/librusty_android.so',f'lib/{abi}/librusty_android.so')
PY
"$TOOLS/zipalign" -f -P 16 4 "$BUILD/base.apk" "$BUILD/aligned.apk"
if [[ "${RUSTY_UNSIGNED_ONLY:-0}" == 1 ]]; then exit 0; fi
: "${RUSTY_ANDROID_KEYSTORE:?Release PKCS12 path required}"
: "${RUSTY_ANDROID_KEYPASS_FILE:?Keystore password file required}"
: "${JAVA_HOME:?Java 17+ JDK required}"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' android/native/Cargo.toml)
out="$ROOT/dist/rusty-$version-android.apk"
"$TOOLS/apksigner" sign --ks "$RUSTY_ANDROID_KEYSTORE" --ks-type PKCS12 --ks-key-alias rusty-android --ks-pass "file:$RUSTY_ANDROID_KEYPASS_FILE" --out "$out" "$BUILD/aligned.apk"
"$TOOLS/apksigner" verify --verbose --print-certs "$out"
printf '%s %s\n' "$version" "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest-android.txt
