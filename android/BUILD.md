# Build and test LaGnome for Android

The [Android guide](README.md) includes the regular release download and instructions for users. To build your own APK, start in the repository root on macOS or Linux.

LaGnome runs a packaged WebView with the shared Rust tracing and JEF engine. `android/assemble.py` combines the desktop editor, guide, fabric preview and mobile controls into one offline page. The Java activity owns lifecycle recovery, camera output, picker grants, file verification and removable storage. A private message port connects that page to the native code.

## Build the APK

Install stable Rust with Cargo and rustup, Python 3, JDK 21, zip, OpenSSL, Android SDK Platform 36, Build Tools 36.0.0 and NDK r30. Set `ANDROID_HOME` and `JAVA_HOME` to the SDK and JDK directories. If needed, set `BUILD_TOOLS` and `ANDROID_NDK_HOME` to the specific version directories.

Choose a **private signing directory outside the checkout** for `LAGNOME_KEYS`. The first run creates a key and password there. Keep both private, back them up and reuse them to update your own builds. Independently signed builds require a separate installation. Back up the existing catalogue before replacing an installation.

```sh
rustup target add aarch64-linux-android
export LAGNOME_KEYS=/absolute/path/to/your/private/signing-directory
./android/build.sh
```

The default output is `android/target/apk/LaGnome-Android-arm64.apk`. Change it with `ANDROID_OUT`. The script builds for arm64-v8a with minimum API 29, signs the APK, verifies its signature and checks alignment.

## Verify the official download

For the [1.0.0 release](https://github.com/FBruunA/LaGnome/releases/tag/v1.0.0), compare the downloaded APK with its entry in `SHA256SUMS.txt`. To inspect the signing certificate, run this command in the download directory.

```sh
"${BUILD_TOOLS:-$ANDROID_HOME/build-tools/36.0.0}/apksigner" verify --verbose --print-certs LaGnome-Android-arm64.apk
```

The expected **signing certificate SHA-256** for official Android releases is `e60eff43519e4732375bb321906b267bf1301b076b4f72e2108a9006512c3ed0`. The APK file checksum changes between builds.

## Host checks

Use Bash for the brace expansion. These commands assume default Cargo target directories and a Python environment with Playwright and its Chromium browser installed.

```bash
cargo test --locked --release --manifest-path android/native/Cargo.toml
cargo build --locked --release --manifest-path android/native/Cargo.toml
classes=$(mktemp -d)
javac -encoding UTF-8 -d "$classes" \
  android/src/studio/lagnome/app/{Engine,Recovery,TransferRules}.java \
  android/test/{RecoveryTest,TransferTest}.java android/native/tests/JniSmoke.java
java -cp "$classes" studio.lagnome.app.TransferTest
java -cp "$classes" studio.lagnome.app.RecoveryTest
java -Djava.library.path=android/native/target/release -cp "$classes" studio.lagnome.app.JniSmoke "$(mktemp -d)"
cargo build --release --locked --no-default-features --example pipeline
python3 android/test/phone.py target/release/examples/pipeline
```

- **Rust and JNI** exercise project snapshots, staging and verified copies, failed opens, JEF and SVG output, catalogue imports, backup acknowledgements and restoration.
- **Java** exercises draft ordering across rapid edits, undo, retries and document switches. Transfer tests cover short reads, duplicate names, folder checks, corruption, full drives and disconnects.
- **The browser harness** uses the actual Rust pipeline and simulates Android messages. Seven portrait and landscape viewports cover editing, tracing, export and responsive layout. Representative sizes also exercise Canvas, Compare, the camera and gallery requests, fabric mockup PNG output and run sheet navigation. Pass a second argument to `phone.py` for screenshots.

## Android checks

Use a disposable emulator with an ARM64 Android image or a test device. Keep test photos and storage independent of personal data.

1. Start with **Blue Garden**. Check hoop A, 6,069 stitches, six spools and five stops. Choose **Try a fill → Zigzag** and verify eight changed petals and 5,708 stitches. Undo and rotate the phone.
2. Open Gallery, cancel once and then choose a photo. Try an SVG and a v1–3 project in Android Files. Check a v4 round trip with a new fill and a pattern-size change. Switch away immediately after an edit and test recovery after process recreation. Confirm a verified project save clears the recovery prompt.
3. Save a catalogue design, star it and choose **Saved → Back up**. Verify the resulting `.loombook` using **Import** in a clean test installation. Check the name, favorite, artwork and settings. Repeat the import to check duplicate handling. Cancel an export and confirm the current artwork and unsaved state remain intact.
4. Choose **Canvas** and change the texture and color. Open **Try on fabric**, test Camera and Gallery, then save and reopen the mockup PNG. Check the original design, stitch count and JEF remain unchanged. Exercise cancellation and a device without a camera.
5. Link a removable test volume to **Embf5/MyDesign**, transfer a JEF twice and verify both filenames survive. Try removal and reconnection between transfers. Independently check the resulting hoop, thread order, stitch count and file bytes.

A virtual SD volume exercises Android’s storage provider. Verify USB OTG behavior on the intended phone and stick. Run the MC350E’s Trace check and sew a stabilized scrap before relying on placement, coverage or pauses.
