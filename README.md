# stash

Paste a link, get the file. stash downloads media from the web on your own device. One Rust engine does the work, and
every client uses it. There is no stash server and no account.

**Private test builds.** [docs/BUILD-REQUIREMENTS.md](docs/BUILD-REQUIREMENTS.md) says what is finished, what was
tested and on what.

## What ships

| Client | Where | What it is |
| --- | --- | --- |
| Android app | `app/`, `rust/android/`, `web/app/` | The engine inside a native app, for phones and tablets. The screens are the web app's |
| Desktop app | `rust/desktop/` | A native app for Linux, macOS and Windows (GPUI) |
| CLI and host | `rust/cli/` | Downloads from the terminal. `stash serve` lets other devices use this computer |
| Web app | `web/app/` | The same screens in a browser, served by `stash serve` |
| Browser extension | `web/extension/` | Chromium and Firefox. Sends links to a running host |
| iOS Shortcut | [docs/IOS-SHORTCUT.md](docs/IOS-SHORTCUT.md) | Share a link from an iPhone to a running host |

The web app, the extension and the iOS Shortcut download nothing themselves. They need a paired computer running
`stash serve`. The web app needs `stash serve --web web/app`, run from this folder.

## Installing

[docs/INSTALL.md](docs/INSTALL.md) has the install scripts for Linux, macOS and Windows, the Android app, the web app, the
browser extension and the iPhone Shortcut.

## Building

The CLI and the engine need Rust with edition 2024 support. The desktop app needs Rust 1.100.1. Install FFmpeg and
FFprobe to join video with sound and to make GIFs on a computer.

```
cargo build --manifest-path rust/Cargo.toml --release -p stash-cli
rust/target/release/stash --help
rust/target/release/stash --sites
```

Android needs a full JDK 17, Android SDK platform 37, NDK 29.0.14206865 and the Rust Android targets. Gradle builds
both native libraries with cargo-ndk.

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

## Documentation

- [Build requirements](docs/BUILD-REQUIREMENTS.md): scope, the decided look and motion, status and open work.
- [UX guide](docs/UX-GUIDE.md): words, sounds, tablets and behaviour the clients share.
- [CLI screens](docs/CLI-SCREENS.md) and [desktop screens](docs/DESKTOP-SCREENS.md).
- [Host bridge](web/app/HOST.md): what the web screens ask of Android and of `stash serve`.
- [Folder rules](docs/RULES.md), [engine progress](docs/PRODUCTION.md) and [benchmark](docs/BENCHMARK.md).
- [Confirmed requirements](docs/REQUIREMENTS.md), [V1 plan](docs/V1-PLAN.md) and [context handoff](docs/CONTEXT.md).
- [Agent guidance](AGENTS.md): repository workflow and checks.

## Historical research

The research below recommended Python with yt-dlp. That was dropped on 15 December 2026: stash runs its own Rust engine,
with no yt-dlp or Python in it. The notes are kept for reference.

The main report ([docs/On device ytdlp mobile architecture.md](docs/On%20device%20ytdlp%20mobile%20architecture.md)) recommends an Android-first hybrid design:

- **Keep `yt-dlp` as the extraction engine.** The official zipapp is about 2.93 MB and covers about 1,700 sites. It can update itself from GitHub Releases without an app release. Its size is not the main problem.
- **Drop full ffmpeg from the base APK.** Full ffmpeg is about 35.6 MB compressed and 78.1 MB unpacked on arm64, and is the largest removable part. The research suggests Android's built-in `MediaMuxer` for MP4/WebM merging.
- **Keep QuickJS for YouTube challenges.** It adds about 0.92 MB on arm64 and is needed for YouTube's JavaScript challenges.
- **Treat CPython as the required core.** It is about 14.3 MB compressed and 41.7 MB unpacked, and the research notes that the packaged runtimes need verification.
- **Keep AI models outside the base APK.** The candidates are small 0.5–2 B models, downloaded on demand. The TypeSafe Jev model is cloud-only and cannot be bundled.
- **iOS needs a separate distribution investigation.** The report proposes personal sideloading because content authorization and executable-code update rules constrain an App Store version. Confirm applicable policies before choosing a distribution route.

Supporting notes:

- [Runtime options](docs/research/runtime_options.md): embedding options, slimming, the YouTube JS runtime, and ffmpeg alternatives.
- [Extractor porting and sites](docs/research/extractor_porting_and_sites.md): yt-dlp internals, per-site mechanics, and porting strategies.
- [Side features](docs/research/side_features.md): background downloads on Android and iOS, batch processing, Reddit shortlink handling, and MCP.
- [On-device models](docs/research/on_device_models.md): the Jev question, JEPA, small LLMs, runtimes, and speech-to-text.

### Questions it left open

The report lists three hands-on checks before the build is locked: `youtubedl-android` 0.18.1 against 16 KB page sizes, `MediaMuxer` with AV1/Opus streams across Android API levels, and a grammar-constrained tool-calling test of a small model on a mid-range device.

Further device checks cover background lifecycle and Android 16 quotas, current YouTube challenges, Reddit authentication, MCP pairing, and model RAM/latency/thermal behavior. Model licenses and platform availability also need confirmation.
