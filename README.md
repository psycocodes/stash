# download

Download is an on-device media downloader with a shared Rust engine, a Linux CLI and an Android app.

> **Architecture superseded (2026-12-15).** The user has since decided against the Python + yt-dlp runtime described below. The app is being built on its own Rust engine, with no yt-dlp or Python runtime. See [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) for the confirmed requirements and [docs/PRODUCTION.md](docs/PRODUCTION.md) for implementation progress. A measured comparison of the engine with yt-dlp is in [docs/BENCHMARK.md](docs/BENCHMARK.md). The research below is kept as historical reference.

## Status

**Private test builds.** The engine handles site extraction, playlists, resumable transfers, subtitles and persistent jobs. Run `download --sites` for per-site coverage and limitations. The [V1 plan](docs/V1-PLAN.md) tracks performance work and outstanding checks. Linux results do not establish Android reliability, memory use or battery life.

## Project context

- [Context handoff](docs/CONTEXT.md): decisions, research history, and remaining device validation.
- [Agent guidance](AGENTS.md): repository workflow and validation expectations.
- Private repository: [psycocodes/download](https://github.com/psycocodes/download).

## Historical research conclusions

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

## Historical research questions

The report lists three hands-on checks before the build is locked: `youtubedl-android` 0.18.1 against 16 KB page sizes, `MediaMuxer` with AV1/Opus streams across Android API levels, and a grammar-constrained tool-calling test of a small model on a mid-range device.

Further device checks cover background lifecycle and Android 16 quotas, current YouTube challenges, Reddit authentication, MCP pairing, and model RAM/latency/thermal behavior. Model licenses and platform availability also need confirmation.

## Repository layout

```
docs/                    research report and notes (copied from the research folder)
settings.gradle.kts      Gradle settings (single :app module)
build.gradle.kts         root build file (AGP 9.3.2)
app/                     Android app (package dev.download.app)
rust/                    shared engine, CLI, Android JNI bridge and benchmarks
gradle/wrapper/          Gradle 9.5.0 wrapper
```

## Building

The CLI requires Rust with edition 2024 support. Install FFmpeg and FFprobe for desktop media processing and verification.

```
cargo build --manifest-path rust/Cargo.toml --release -p download-cli
rust/target/release/download --sites
```

Android requires a full JDK 17, Android SDK platform 37, NDK 29.0.14206865 and the Rust Android targets. Gradle builds both native libraries with cargo-ndk.

```
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
./gradlew :app:assembleDebug
```
