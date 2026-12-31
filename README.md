<p align="center">
  <a href="https://stash-anything.vercel.app"><img src="docs/readme/header.png" width="100%" alt="stash. The whole internet, one folder. Download anything with a link."></a>
</p>

<p align="center">
  <a href="https://stash-anything.vercel.app/install"><img src="docs/readme/button-get.png" width="220" alt="Get stash"></a>
  <a href="https://buymeacoffee.com/mohikshit"><img src="docs/readme/button-coffee.png" width="220" alt="Buy me a coffee"></a>
</p>

<p align="center">
  No account · No stash server · Android, Windows, Mac, Linux, terminal and browser
</p>

<p align="center">
  <a href="https://stash-anything.vercel.app">Website</a> · <a href="#install">Install</a> · <a href="#next-to-yt-dlp">Next to yt-dlp</a> · <a href="#for-the-builders">Build</a> · <a href="#privacy">Privacy</a>
</p>

---

Share or paste a link and stash saves the file on your own device: video, audio, photos, GIFs, playlists and captions, from more than 100 sites. Then it files it. YouTube links go to your YouTube folder, reels to Instagram, songs to Music, and you can write your own rules.

<p align="center">
  <img src="docs/readme/phones.png" width="760" alt="stash on Android: the welcome screen, the Home screen with its Paste button, and the share sheet with a YouTube video ready to save.">
</p>

## Install

| Device | Get it |
| :--- | :--- |
| **Android** 10 or newer | [Download the APK](https://github.com/psycocodes/stash/releases/latest/download/stash-android.apk) and open it |
| **Windows** 10 or newer | [Download the app](https://github.com/psycocodes/stash/releases/latest/download/stash-desktop-windows-x64.exe) and open it |
| **Mac** 11 or newer | [Download the app](https://github.com/psycocodes/stash/releases/latest/download/stash-desktop-macos.tar.gz), for Apple silicon and Intel |
| **Linux** x86_64 | [Download the app](https://github.com/psycocodes/stash/releases/latest/download/stash-desktop-linux-x64.tar.gz), or use the line below |
| **Browser** | [Chrome, Edge and Brave](https://github.com/psycocodes/stash/releases/latest/download/stash-extension-chromium.zip) or [Firefox](https://github.com/psycocodes/stash/releases/latest/download/stash-extension-firefox.zip), with stash running on the same computer |
| **iPhone** | [A Shortcut](docs/IOS-SHORTCUT.md) that sends links to your computer |

### Terminal

One ready program, nothing to build. On Linux and Mac:

```sh
curl -fsSL https://stash-anything.vercel.app/install.sh | sh -s -- cli
```

In PowerShell on Windows:

```powershell
& ([scriptblock]::Create((irm https://stash-anything.vercel.app/install.ps1))) cli
```

Say `all` in place of `cli` to get the desktop app too. Then:

```sh
stash "https://www.youtube.com/watch?v=jNQXAC9IVRw"
stash --help
```

On a computer stash uses [FFmpeg](docs/INSTALL.md#ffmpeg) to join video with sound. First-time warnings, updates and removal are in the [installation guide](docs/INSTALL.md).

## Next to yt-dlp

The same YouTube video in 720p, saved by both.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme/bars-dark.png">
    <img src="docs/readme/bars-light.png" width="100%" alt="stash next to yt-dlp. Memory 16 against 126 MB, processor time 0.8 against 5.9 seconds, reading the link 1.9 against 8.5 seconds, saving 7.9 against 14.8 seconds.">
  </picture>
</p>

<details>
<summary><b>All eight sites</b></summary>

Each cell is stash / yt-dlp. Lower is better.

| Site | Time | Peak memory | Processor time |
| :--- | ---: | ---: | ---: |
| YouTube | **7.9** / 14.8 s | **16** / 126 MB | **0.8** / 5.9 s |
| Instagram | **2.2** / 4.4 s | **15** / 89 MB | **0.4** / 1.5 s |
| Twitch clip | **3.5** / 4.8 s | **16** / 91 MB | **0.4** / 1.8 s |
| Odysee | 33.0 / **31.9** s | **16** / 92 MB | **1.4** / 2.4 s |
| Internet Archive | **50.6** / 59.9 s | **17** / 90 MB | **0.7** / 2.0 s |
| Bilibili | **6.4** / 7.4 s | **16** / 88 MB | **0.6** / 1.8 s |
| Kick clip | **15.4** / 16.7 s | **19** / 90 MB | **1.3** / 3.1 s |
| Niconico | **8.6** / 17.1 s | **39** / 83 MB | **1.1** / 5.6 s |

</details>

Medians of repeated runs on one Linux computer and one 3.3 MB/s line, 16 December 2026, against yt-dlp 2026.12.12 at its better setting. Memory leaves out FFmpeg. Phones are not measured yet, and yt-dlp covers far more sites. [Method and raw numbers](docs/BENCHMARK.md).

---

## For the builders

**Stack:** Rust · Kotlin · JavaScript · GPUI · Next.js

One Rust engine reads links, picks formats and downloads. The Android app, the desktop app and the command line all run that same engine on your device. It does not run yt-dlp.

```text
stash/
├── rust/
│   ├── engine/    Sites, formats, downloads and the job store
│   ├── cli/       The stash command, and stash serve
│   ├── desktop/   The desktop app
│   └── android/   The engine as a library for Android
├── app/           The Android app
├── web/
│   ├── app/       The screens Android and the browser share
│   ├── extension/ The browser extension
│   └── site/      stash-anything.vercel.app
├── install/       The install scripts
└── docs/          Guides and the benchmark
```

### Build it yourself

You only need this to change stash. The desktop app and the command line need Rust 1.100.1:

```sh
cargo build --manifest-path rust/Cargo.toml --release -p stash-cli -p stash-desktop
```

Android needs JDK 17, Android SDK platform 37, NDK 29.0.14206865 and `cargo-ndk`:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
./gradlew :app:assembleDebug
```

The website:

```sh
cd web/site && npm ci && npm run dev
```

Tests:

```sh
cargo test --manifest-path rust/Cargo.toml
./gradlew :app:testDebugUnitTest
(cd web && node --test)
```

## Privacy

Links go from your device straight to the site they point at. There is no account and no stash server in between. The extension and the iPhone Shortcut talk only to your own computer, with a token you can replace at any time.

Save what you have the right to save. stash does not open posts that need you to sign in, or anything with copy protection.

---

<p align="center">
  Made by <a href="https://github.com/psycocodes"><b>Mohikshit Ghorai</b></a> · <a href="https://x.com/mohikshitghorai">X</a> · <a href="https://www.linkedin.com/in/mohikshitghorai">LinkedIn</a>
</p>

<p align="center">
  <a href="https://buymeacoffee.com/mohikshit"><img src="docs/readme/button-coffee.png" width="220" alt="Buy me a coffee"></a>
</p>
