#!/usr/bin/env bash
# Standalone Android build. No Gradle daemon, online app services or global SDK edits.
set -euo pipefail
cd "$(dirname "$0")"
: "${ANDROID_HOME:?Set ANDROID_HOME}" "${JAVA_HOME:?Set JAVA_HOME}"
BT="${BUILD_TOOLS:-$ANDROID_HOME/build-tools/36.0.0}"
NDK="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/30.0.16248370}"
ANDROID_JAR="$ANDROID_HOME/platforms/android-36/android.jar"
export PATH="$JAVA_HOME/bin:$BT:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-"$PWD/target"}"
export RUSTFLAGS="${RUSTFLAGS:---remap-path-prefix=$HOME=/builder}"
case "$(uname -s)" in
 Darwin) host=darwin-x86_64;;
 Linux) host=linux-x86_64;;
 *) echo "Use a macOS or Linux build host."; exit 2;;
esac
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/toolchains/llvm/prebuilt/$host/bin/aarch64-linux-android29-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="$RUSTFLAGS -C link-arg=-Wl,-z,max-page-size=16384"
export RUSTFLAGS="$CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS"
OUT="${ANDROID_OUT:-$PWD/target/apk}"
mkdir -p "$OUT"
stage=$(mktemp -d "$OUT/work.XXXXXXXX")
mkdir -p "$stage"/{classes,assets,dex,lib/arm64-v8a,res/drawable-nodpi}
if [[ "${SKIP_RUST:-0}" != 1 ]]; then
    cargo build --manifest-path native/Cargo.toml --release --locked --target aarch64-linux-android
fi
cp "$CARGO_TARGET_DIR/aarch64-linux-android/release/liblagnome_android.so" "$stage/lib/arm64-v8a/"
cp -R res/* "$stage/res/"
cp ../ui/gnome.png "$stage/res/drawable-nodpi/"
cp assets/Blue-Garden.loom ../THIRD-PARTY-NOTICES.txt ../MACHINE.md "$stage/assets/"
if [[ -f native/JNI-NOTICES.txt ]]; then cp native/JNI-NOTICES.txt "$stage/assets/"; fi
python3 assemble.py "$stage/assets"
aapt2 compile --dir "$stage/res" -o "$stage/res.zip"
aapt2 link -I "$ANDROID_JAR" --manifest AndroidManifest.xml -A "$stage/assets" -o "$stage/base.apk" "$stage/res.zip"
javac -encoding UTF-8 -source 8 -target 8 -Xlint:-options -bootclasspath "$ANDROID_JAR:$BT/core-lambda-stubs.jar" -d "$stage/classes" src/studio/lagnome/app/*.java
jar cf "$stage/app.jar" -C "$stage/classes" .
d8 --release --min-api 29 --lib "$ANDROID_JAR" --output "$stage/dex" "$stage/app.jar"
(cd "$stage/dex" && zip -qX ../base.apk classes*.dex)
(cd "$stage" && zip -qX0 base.apk lib/arm64-v8a/*.so)
zipalign -P 16 -f 4 "$stage/base.apk" "$stage/aligned.apk"
: "${LAGNOME_KEYS:?Set LAGNOME_KEYS to a private directory outside the repository}"
umask 077
mkdir -p "$LAGNOME_KEYS"
if [[ ! -e "$LAGNOME_KEYS/lagnome.p12" && ! -e "$LAGNOME_KEYS/password" ]]; then
    openssl rand -hex 32 > "$LAGNOME_KEYS/password"
    keytool -genkeypair -keystore "$LAGNOME_KEYS/lagnome.p12" -alias lagnome -storetype PKCS12 \
       -storepass:file "$LAGNOME_KEYS/password" -keyalg RSA -keysize 3072 -validity 12000 -dname "CN=LaGnome Android"
fi
apk="$OUT/LaGnome-Android-arm64.apk"
apksigner sign --ks "$LAGNOME_KEYS/lagnome.p12" --ks-pass "file:$LAGNOME_KEYS/password" --ks-key-alias lagnome --out "$apk" "$stage/aligned.apk"
apksigner verify --verbose --print-certs "$apk"
zipalign -P 16 -c 4 "$apk"
echo "$apk"
