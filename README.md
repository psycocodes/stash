# stash

Paste a link, get the file. stash saves media from the web on your own device. No account, no stash server.

- **Android:** phones and tablets. Share a link from any app.
- **Desktop:** Linux, macOS and Windows.
- **Command line:** `stash <link>`.
- **Browser and iPhone:** a web app, an extension and a Shortcut that send links to your own computer.

## Install

[Installation guide](docs/INSTALL.md)

## Build

The desktop app and the command line need Rust 1.100.1.

```
cargo build --manifest-path rust/Cargo.toml --release -p stash-cli -p stash-desktop
```

Android needs JDK 17, Android SDK platform 37, NDK 29.0.14206865 and `cargo-ndk`.

```
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
./gradlew :app:assembleDebug
```

Tests:

```
cargo test --manifest-path rust/Cargo.toml
./gradlew :app:testDebugUnitTest
(cd web && node --test)
```
