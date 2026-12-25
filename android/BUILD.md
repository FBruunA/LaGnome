# Build LaGnome for Android

The APK uses the shared Rust tracing and JEF implementation with desktop features disabled. A small Java activity owns the photo picker, document grants, recovery and removable storage. A packaged WebView runs the phone editor. The build reuses the desktop editor and guide through checked substitutions in `assemble.py`. No development server is needed.

## Prerequisites

Use macOS or Linux, stable Rust with Cargo and rustup, Python 3, JDK 21, zip, OpenSSL, Android SDK Platform 36, Build Tools 36.0.0 and NDK r30. Set `ANDROID_HOME` and `JAVA_HOME` to the SDK and JDK directories. If necessary set `BUILD_TOOLS` and `ANDROID_NDK_HOME` to the specific version directories.

From the repository root, choose a **private signing directory outside the checkout** for `LAGNOME_KEYS`. The first run creates a signing key and password there. Keep both private and backed up. Reuse them for updates to your own builds. Independently signed builds cannot update the official preview in place.

```sh
rustup target add aarch64-linux-android
export LAGNOME_KEYS=/absolute/path/to/your/private/signing-directory
./android/build.sh
```

The default output is `android/target/apk/LaGnome-Android-arm64.apk`. Change it with `ANDROID_OUT`. The build signs and verifies the APK and checks alignment. The runtime target is arm64-v8a with minimum API 29. The signing key and the SDK are separate from the public source.

## Host checks

From the repository root, use a Python environment with Playwright and its Chromium browser installed. These commands assume default Cargo target directories.

```sh
cargo test --locked --release --manifest-path android/native/Cargo.toml
cargo build --locked --release --manifest-path android/native/Cargo.toml
classes=$(mktemp -d)
javac -encoding UTF-8 -d "$classes" android/src/studio/lagnome/app/{Engine,TransferRules}.java android/test/TransferTest.java android/native/tests/JniSmoke.java
java -cp "$classes" studio.lagnome.app.TransferTest
java -Djava.library.path=android/native/target/release -cp "$classes" studio.lagnome.app.JniSmoke "$(mktemp -d)"
cargo build --release --locked --no-default-features --example pipeline
python3 android/test/phone.py target/release/examples/pipeline
```

Use Bash for the brace expansion. Pass a second argument to `phone.py` for screenshots. The browser test uses the real Rust pipeline and simulates platform messages. The Java transfer test simulates unavailable, corrupt and disconnected storage as well as duplicate names and folder checks.

## Android checks

Use a disposable emulator with an ARM64 Android image or a test device. Test the system photo picker and Files, save and reopen a project, change one pattern, switch away and check recovery. Connect removable storage, select the machine directory, verify the exported JEF, repeat the transfer and confirm both copies survive. Try unplugging and reconnecting between transfers. Verify the filename, hoop, colors and stitch count independently.

The emulator can exercise Android's storage provider using a virtual SD volume. Only a physical USB OTG test can establish behavior with a particular phone and stick. A 350E sew-out is a separate check.
