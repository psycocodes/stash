# On-device yt-dlp-style extraction on phones: runtime options, sizes, updates

Research date: 2026-12-10. "Measured" means I downloaded the artifact and unpacked it with Python `zipfile`, or read the byte size from the GitHub API or git tree. Anything dated before 2025 is flagged as possibly outdated.

## 1. Embedding CPython + yt-dlp on Android (youtubedl-android, Chaquopy, python-for-android, BeeWare): real sizes and runtime updates

### Takeaway
youtubedl-android is the de facto way to do this. It is a Termux-built CPython 3.12 plus the yt-dlp zipapp plus QuickJS, shipped as zip blobs disguised as `.so` files. For arm64 that is about 15 MB compressed in the APK for Python+QuickJS, and about 36 MB more if you add the full ffmpeg. On first run the blobs unpack to about 42 MB (Python) and about 78 MB (ffmpeg). yt-dlp updates without an app update: the library downloads the newest `yt-dlp` zipapp (about 2.9 MB) from GitHub Releases into app-private storage.

### Cited Findings
- **youtubedl-android jniLibs sizes per ABI** (from the git tree, in bytes → MB). Source: [youtubedl-android tree](https://github.com/yausername/youtubedl-android/tree/master/library/src/main/jniLibs).

  | ABI | libpython.zip.so | libqjs.so (QuickJS) | libffmpeg.zip.so | libaria2c.zip.so + .so |
  |---|---|---|---|---|
  | arm64-v8a | 14.31 MB | 0.92 MB | 35.62 MB | 4.30 + 2.54 MB |
  | armeabi-v7a | 12.82 MB | 0.63 MB | 30.48 MB | 3.89 + 1.61 MB |
  | x86_64 | 14.30 MB | 0.98 MB | 38.60 MB | 4.33 + 2.43 MB |
  | x86 | 13.98 MB | 0.95 MB | 34.54 MB | 4.25 + 2.76 MB |

  The ffmpeg, ffprobe and aria2c tree paths are under [ffmpeg/](https://github.com/yausername/youtubedl-android/tree/master/ffmpeg/src/main/jniLibs) and [aria2c/](https://github.com/yausername/youtubedl-android/tree/master/aria2c/src/main/jniLibs).
- **Unpacked arm64 Python blob (measured): 1,007 files, 41.7 MB.** The biggest items are:
  - libpython3.12.so: 6.7 MB
  - `usr/lib/quickjs/libquickjs.a` (a static archive): 6.2 MB
  - lib-dynload: 5.3 MB
  - libcrypto.so.3: 5.1 MB
  - site-packages: 3.9 MB
  - encodings: 1.4 MB
  - libc++_shared: 1.3 MB
  - libsqlite3: 1.1 MB

  The yt-dlp zipapp is not inside this blob. It is copied separately into the yt-dlp directory. Source: [libpython.zip.so arm64](https://github.com/yausername/youtubedl-android/blob/master/library/src/main/jniLibs/arm64-v8a/libpython.zip.so) (measured by unzipping).
- **Unpacked arm64 ffmpeg blob (measured): 184 files, 78.1 MB.** The biggest items are:
  - libavcodec: 13.1 MB
  - libaom: 6.7 MB
  - libavfilter: 4.6 MB
  - libSvtAv1Enc: 4.4 MB
  - libavformat: 2.7 MB
  - libx265: 2.6 MB
  - librav1e: 2.3 MB
  - libvpx: 2.2 MB

  Several of these are encoders. Source: [libffmpeg.zip.so arm64](https://github.com/yausername/youtubedl-android/blob/master/ffmpeg/src/main/jniLibs/arm64-v8a/libffmpeg.zip.so) (measured by unzipping).
- **Version history.**
  - 0.18.0 (2025-09-27) bumped Python to 3.12.11, ffmpeg to 7.1.1 and aria2 to 1.37.0.
  - "Add quickJS" landed on 2025-11-07.
  - 0.18.1 (2025-11-16) bundles yt-dlp 2025.11.12.

  The README still says "yt-dlp executable and python 3.8 are bundled", which is stale. Sources: [commit log](https://github.com/yausername/youtubedl-android/commits/master); [README](https://github.com/yausername/youtubedl-android).
- **Python build provenance.** Python is built from the Termux package recipes. BUILD_PYTHON.md still references Python 3.7.2 and OpenSSL 1.1.1a, so that document is outdated. Source: [BUILD_PYTHON.md](https://github.com/yausername/youtubedl-android/blob/master/BUILD_PYTHON.md).
- **Release sample APKs.** These are debug builds of the sample app with ffmpeg+aria2c included: arm64 63.57 MB, armeabi-v7a 56.66 MB, x86_64 66.45 MB (0.18.1). They are not representative of a minimal release build. Source: [releases](https://github.com/yausername/youtubedl-android/releases).
- **Update mechanism (from code).**
  - `YoutubeDLUpdater.kt` queries one of three endpoints:
    - `api.github.com/repos/yt-dlp/yt-dlp/releases/latest`
    - `yt-dlp-nightly-builds`
    - `yt-dlp-master-builds`
  - It downloads the asset whose name matches `ytdlpBin` to a temp file in `cacheDir`.
  - It copies the file to `noBackupFilesDir/<baseName>/<ytdlpDir>`, and records the tag in SharedPreferences.
  - The public API is `YoutubeDL.getInstance().updateYoutubeDL(ctx, UpdateChannel.STABLE|NIGHTLY)`.

  Sources: [YoutubeDLUpdater.kt](https://github.com/yausername/youtubedl-android/blob/master/library/src/main/java/com/yausername/youtubedl_android/YoutubeDLUpdater.kt); [README](https://github.com/yausername/youtubedl-android).
- **Runtime layout (from code).**
  - Native binaries (python, ffmpeg, quickJs) are resolved from `applicationInfo.nativeLibraryDir`.
  - The zip packages unpack into `noBackupFilesDir/.../packages/{python,ffmpeg,aria2c}`.
  - `LD_LIBRARY_PATH` and `PYTHONHOME` point into the unpacked Python directory.
  - There is a separate `updatePython(appContext, version)` routine.

  Source: [YoutubeDL.kt](https://github.com/yausername/youtubedl-android/blob/master/library/src/main/java/com/yausername/youtubedl_android/YoutubeDL.kt).
- **Integration notes.** The library is on Maven Central as `io.github.junkfood02.youtubedl-android:{library,ffmpeg,aria2c}`. The README recommends `abiFilters` plus ABI splits to reduce APK size. Source: [README](https://github.com/yausername/youtubedl-android).
- **Official CPython guidance.** The CPython docs for Android recommend Briefcase (BeeWare), Buildozer (Kivy), Chaquopy, Flet, pyqtdeploy or Termux rather than embedding by hand. Source: [Using Python on Android](https://docs.python.org/3/using/android.html).
- **Chaquopy packaging.** Python modules load directly from the APK and are not extracted. `extractPackages` forces extraction for packages that need real files, and each extracted file slows startup. Source: [Chaquopy Android docs](https://chaquo.com/chaquopy/doc/current/android.html).

### Inferences
- Installed footprint of a youtubedl-android app on arm64 with ffmpeg is roughly:
  - about 52 MB of compressed blobs in the APK,
  - plus about 120 MB unpacked (41.7 + 78.1),
  - plus the 3 MB zipapp,
  - which is about 170 MB or more on disk.

  `binDir` is `nativeLibraryDir`, so native libs must be extracted (legacy packaging). The `.zip.so` files therefore likely sit on disk twice: once extracted, once unpacked. This is an inference from code; I did not measure it on a device.
- Easy wins inside the Python blob:
  - Drop `libquickjs.a` (6.2 MB, a static lib with no runtime use).
  - Drop sqlite (1.1 MB) if unused.
  - Drop unused lib-dynload modules.
  - Ship `.pyc` only.

  A plausible result is roughly 25–30 MB unpacked. This estimate is untested.
- A runtime yt-dlp zipapp update also updates the EJS solver scripts, because the official zipimport binary bundles `yt-dlp-ejs` (see Q4). One 2.9 MB download keeps both the extractors and the YouTube solver current.

### Gaps
- No measured Chaquopy APK or installed size for a yt-dlp app. The Chaquopy FAQ fetch returned no size figures. Next step: build a hello-world app with `pip install yt-dlp` per ABI and measure it.
- No measured python-for-android (Buildozer) or BeeWare Briefcase Android sizes for yt-dlp. Next step: build hello-world apps with each.
- Not verified on a device whether youtubedl-android works with `extractNativeLibs=false`, or with Play's 16 KB page-size requirement.

## 2. How the leading open-source Android apps do it (Seal, YTDLnis, NewPipe/Tubular, LibreTube)

### Takeaway
There are two architectures.

- **yt-dlp wrappers (Seal, YTDLnis).** Per-ABI APKs of about 40–68 MB that cover the full yt-dlp site list (1000+).
- **JVM-native extractors (NewPipe, Tubular, LibreTube).** Single universal APKs of about 9–16 MB that cover only YouTube plus a handful of services. They need app updates whenever the extractor breaks.

YTDLnis is the most current yt-dlp wrapper. Seal has not shipped a release since November 2024.

### Cited Findings
- **Size, release and coverage comparison** (latest releases from GitHub API):

  | App | Engine | Latest release | APK size | Coverage |
  |---|---|---|---|---|
  | YTDLnis | yt-dlp (own packages or youtubedl-android) | v1.9.1.1, 2026-10-19; nightly 2026-12-08 | github arm64 66.71 MB, armeabi-v7a 56.26 MB, universal 208 MB; izzy arm64 47.85 MB | 1000+ sites |
  | Seal | youtubedl-android 0.17.3 | v1.13.1, 2024-10-16; 2.0.0-alpha.5, 2024-11-29 (possibly outdated) | arm64 41.07 MB, armeabi-v7a 38.73 MB, universal 138 MB | yt-dlp sites |
  | NewPipe | NewPipeExtractor (Java) | v0.29.3, 2026-11-10 | 16.19 MB universal (v0.29.1 was 10.97 MB) | 5 services |
  | Tubular (NewPipe fork) | NewPipeExtractor | v0.28.4, 2026-03-09 | 10.48 MB universal | as NewPipe |
  | LibreTube | YouTube only | v32.1, 2026-08-20 | 8.82 MB universal | YouTube |

  Sources: [YTDLnis releases](https://github.com/deniscerri/ytdlnis/releases), [Seal releases](https://github.com/JunkFood02/Seal/releases), [NewPipe releases](https://github.com/TeamNewPipe/NewPipe/releases), [Tubular releases](https://github.com/polymorphicshade/Tubular/releases), [LibreTube releases](https://github.com/libre-tube/LibreTube/releases).
- **Seal is stale.**
  - Its last code-relevant releases date from 2024.
  - The 2025–2026 commits are README sponsor updates only (latest 2026-11-25).
  - It is not archived and has 31.5k stars.
  - `libs.versions.toml` pins `youtubedlAndroid = "0.17.3"`.

  Sources: [Seal commits](https://github.com/JunkFood02/Seal/commits); [libs.versions.toml](https://github.com/JunkFood02/Seal/blob/main/gradle/libs.versions.toml).
- **YTDLnis features.**
  - Full terminal with bash, Python and pip.
  - "Choose NewPipe or yt-dlp as the data fetching extractor".
  - "Python with curl-cffi bundled, plus JS runtimes (QuickJS, Deno, NodeJS)".
  - Custom yt-dlp sources, automatic yt-dlp updates, and stable/beta/nightly channels.

  Source: [YTDLnis README](https://github.com/deniscerri/ytdlnis).
- **YTDLnis flavors.**
  - The `github` and `fdroid` flavors use the author's own Maven packages: `ytdlnis_packages.python:3.14.10`, `ffmpeg:9.0.2`, `aria2c:3.1.0` and `bash:1.0.0`. Deno 2.7.7 is commented out.
  - The `izzy` flavor uses `youtubedl-android:library:0.18.1`, `ffmpeg:0.17.2` and `aria2c:0.18.1`.

  Source: [YTDLnis app/build.gradle](https://github.com/deniscerri/ytdlnis/blob/main/app/build.gradle).
- **NewPipeExtractor.**
  - Services: bandcamp, media_ccc, peertube, soundcloud and youtube.
  - Dependencies: nanojson, jsoup 1.24.1, protobuf-javalite 4.36.2 and Mozilla Rhino 1.8.1. A comment notes "rhino 1.9.0 requires Android minSDK >= 26".

  Sources: [services dir](https://github.com/TeamNewPipe/NewPipeExtractor/tree/dev/extractor/src/main/java/org/schabi/newpipe/extractor/services); [libs.versions.toml](https://github.com/TeamNewPipe/NewPipeExtractor/blob/dev/gradle/libs.versions.toml).
- **LibreTube** supports only YouTube content and offers optional Piped accounts and sync. Source: [LibreTube README](https://github.com/libre-tube/LibreTube).

### Inferences
- The izzy flavor of YTDLnis is about 19 MB smaller on arm64 (47.85 vs 66.71 MB). This is likely because of the older or smaller youtubedl-android ffmpeg plus no bash/curl-cffi package. This is an inference from the dependency lists; I did not confirm that anything downloads at runtime.
- Seal (youtubedl-android 0.17.3) predates the QuickJS addition (0.18.x, Nov 2025). Unless a JS runtime is supplied some other way, it probably cannot solve current YouTube EJS challenges. This is unverified.
- A JVM extractor is the smallest route (about 10 MB) but covers only 5 services, versus yt-dlp's 1000+ sites. A personal "many sites" downloader needs yt-dlp itself.

### Gaps
- No Play Store or F-Droid sizes, and no Snaptube-style closed-app data.
- LibreTube's current extraction path (local NewPipeExtractor versus Piped API) was not confirmed from the README excerpt. Do not assume either.
- The YTDLnis `ytdlnis_packages` contents and update mechanism were not inspected.

## 3. Slimming yt-dlp: lazy extractors, stripping extractors, zipapp size

### Takeaway
The official yt-dlp zipapp is 2.93 MB. It holds 1,051 files and 10.2 MB of raw Python, and 87% of it is the 975 extractor modules. yt-dlp itself is not the size problem: even a YouTube-only build saves at most about 2.5 MB. The real weight is CPython (about 14 MB compressed, 42 MB unpacked) and ffmpeg (about 36 MB compressed, 78 MB unpacked).

### Cited Findings
- **Size of yt-dlp 2026.12.06 per asset:**

  | Asset | Size |
  |---|---|
  | `yt-dlp` zipapp | 2.93 MB |
  | `yt-dlp.tar.gz` | 5.75 MB |
  | `yt-dlp_linux_aarch64` (PyInstaller binary) | 38.87 MB |
  | `yt-dlp_linux` | 39.24 MB |

  Source: [release 2026.12.06](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.06).
- **Zipapp composition (measured by unzipping 2026.12.06):**

  | Component | Files | Raw | Zipped |
  |---|---|---|---|
  | Extractors | 975 | 8.85 MB | 2.51 MB |
  | Non-extractor core | 76 | 1.35 MB | 0.37 MB |
  | YouTube extractor package | 34 | 0.55 MB | 0.13 MB |
  | `lazy_extractors.py` (present) | 1 | 0.78 MB | 0.13 MB |
  | `extractor/common.py` | 1 | 0.20 MB | 0.05 MB |
  | `yt_dlp_ejs` (bundled) | 6 | 0.15 MB | 0.04 MB |
  | postprocessor | 10 | 0.10 MB | 0.03 MB |

  Source: [release asset `yt-dlp`](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.06/yt-dlp).
- **EJS solver script sizes:** `yt.solver.lib.min.js` 0.13 MB, `yt.solver.core.min.js` about 0.01 MB, Python wheel 0.04 MB (ejs 0.9.0, 2026-12-05). Source: [yt-dlp/ejs releases](https://github.com/yt-dlp/ejs/releases).

### Inferences
- A YouTube-only or "top N sites" build would be about 0.6–1 MB zipped (core + common + youtube + ejs). That is an estimate I have not tested.
- Custom builds lose the free "download the official zipapp" update path. You would have to host and rebuild your own zipapp, which recreates the backend/maintenance cost the user wants to avoid. Recommendation: keep the official zipapp and slim the interpreter and ffmpeg instead.
- `lazy_extractors` is already in the official zipapp, so startup only imports the matched extractor. Stripping extractors helps disk size, not runtime speed.

### Gaps
- No measured cold-start or extraction latency of yt-dlp on a phone (Python start + import + extract). Next step: benchmark `python -m yt_dlp -j URL` on a mid-range arm64 device.
- Stdlib-trimming numbers (for example, removing tkinter, test, ensurepip or idlelib) are not measured for the youtubedl-android blob.

## 4. yt-dlp's JavaScript runtime requirement (EJS) and what runs on Android/iOS

### Takeaway
YouTube in yt-dlp now needs an external JS runtime plus the EJS solver scripts. The supported runtimes are:
- Deno (the default),
- Node ≥ 22,
- QuickJS (≥ 2025-04-26) or QuickJS-NG (≥ 0.12.0) for acceptable speed,
- Bun (deprecated).

QuickJS is the practical phone option. youtubedl-android already ships it at about 0.9 MB per ABI. Hermes, JavaScriptCore and WebView are not supported out of the box. On Apple there is a maintainer-written WebKit plugin.

### Cited Findings
- **Runtime support table** from the EJS wiki:
  - Deno: recommended, enabled by default, min 2.3.0, runs with restricted permissions.
  - Node: `--js-runtimes node`, min 22.0.0.
  - QuickJS: `--js-runtimes quickjs`.
  - Bun: deprecated, unsupported after 1.3.14, no permission restrictions.

  EJS "replaces the prior JSInterp and PhantomJS based approach". Source: [yt-dlp wiki: EJS](https://github.com/yt-dlp/yt-dlp/wiki/EJS).
- **QuickJS caveats from the wiki:**
  - QuickJS before 2025-4-26 and QuickJS-NG before 0.12.0 "are missing optimizations which can lead to execution times of several minutes".
  - QuickJS uses temp files for each script (a theoretical TOCTOU risk).
  - The executable must be named `qjs`, or you pass its path.

  Source: [EJS wiki](https://github.com/yt-dlp/yt-dlp/wiki/EJS).
- **How the solver scripts arrive:** the official zipimport binary bundles `yt-dlp-ejs`, so "no additional action required". Otherwise, `--remote-components ejs:npm` (Deno/Bun only) or `ejs:github` fetches them. Source: [EJS wiki](https://github.com/yt-dlp/yt-dlp/wiki/EJS).
- **Custom JS runtimes:**
  - The featured plugin `yt-dlp-apple-webkit-jsi` (maintained by a yt-dlp maintainer) solves n/sig via Apple WebKit on iOS/iPadOS 14+ and macOS 11+. It needs CPython 3.10+ and yt-dlp ≥ 2025.11.12.
  - The public API covers only the base JSC Provider. The hook into EJS scripts "is private at this time".

  Sources: [EJS wiki](https://github.com/yt-dlp/yt-dlp/wiki/EJS); [yt-dlp-apple-webkit-jsi](https://github.com/grqz/yt-dlp-apple-webkit-jsi).
- **Sizes:** youtubedl-android `libqjs.so` is 0.92 MB on arm64 and 0.63 MB on armeabi-v7a. Source: [tree](https://github.com/yausername/youtubedl-android/tree/master/library/src/main/jniLibs).
- **YTDLnis** bundles QuickJS, Deno and NodeJS. Deno is currently commented out in its Gradle dependencies. Sources: [YTDLnis README](https://github.com/deniscerri/ytdlnis); [build.gradle](https://github.com/deniscerri/ytdlnis/blob/main/app/build.gradle).
- **NewPipeExtractor** runs YouTube's JS in Mozilla Rhino (pure Java). Source: [libs.versions.toml](https://github.com/TeamNewPipe/NewPipeExtractor/blob/dev/gradle/libs.versions.toml).

### Inferences
- On Android, use QuickJS (about 1 MB) and confirm the bundled version is ≥ 2025-04-26 or NG ≥ 0.12.0. Android WebView or Hermes would need a custom JSC provider plugin against an API the maintainers call private and unstable. That means real maintenance cost.
- On iOS, WebKit/JavaScriptCore through the apple-webkit-jsi plugin costs 0 MB extra. Spawning a `qjs` subprocess is not allowed in iOS apps; in-process use would need patching.

### Gaps
- No measured EJS solve time with QuickJS on a phone.
- QuickJS version inside youtubedl-android 0.18.1 not confirmed.
- No Deno-on-Android size measured.

## 5. ffmpeg on mobile after ffmpeg-kit's retirement, and MediaMuxer/AVFoundation instead of ffmpeg

### Takeaway
ffmpeg-kit was retired on 2025-01-06, and its prebuilt binaries vanished by April 2025. The options now are:
- a low-adoption community fork,
- self-built minimal ffmpeg,
- or the platform muxers.

The full ffmpeg is the single biggest size item: 35.6 MB compressed and 78 MB unpacked on arm64 in youtubedl-android, much of it encoders. A merge-only app can skip ffmpeg by using Android MediaMuxer, which writes MP4, WebM, OGG, 3GPP and HEIF.

### Cited Findings
- **Retirement:** "As of January 6, 2025, FFmpegKit is officially retired". Source: [Taner Sener, "Saying Goodbye to FFmpegKit"](https://tanersener.medium.com/saying-goodbye-to-ffmpegkit-33ae939767e1). A secondary source says prebuilt distribution ended in April 2025: [itpathsolutions](https://www.itpathsolutions.com/ffmpegkit-shutdown-what-to-do-next). The upstream repo's last releases are v6.0.LTS (2023-09-18): [arthenica/ffmpeg-kit releases](https://github.com/arthenica/ffmpeg-kit/releases).
- **Community fork** `ffmpegkit-maintained/ffmpeg-kit`:
  - Group ID `dev.ffmpegkit-maintained`, version 8.1.7.
  - Keeps the full/https/min/audio/video artifacts and the GPL variants.
  - Supports SDK 35 and 16 KB pages, which Play has required for new and updated apps since November 2025.
  - Low adoption: 26 stars, pushed 2026-12-01.

  Source: [ffmpegkit-maintained/ffmpeg-kit](https://github.com/ffmpegkit-maintained/ffmpeg-kit).
- **Developer practice:** writing your own JNI bindings against only the needed ffmpeg libraries is common. Source: [r/androiddev thread](https://www.reddit.com/r/androiddev/comments/1i25lzo/ffmpegkit_is_being_retired_are_there_any/).
- **youtubedl-android ffmpeg is a full build** (7.1.1 per the commit log). It includes libaom (6.7 MB), SvtAv1Enc (4.4 MB), x265 (2.6 MB), rav1e (2.3 MB), vpx (2.2 MB) and libavfilter (4.6 MB). Source: [libffmpeg.zip.so](https://github.com/yausername/youtubedl-android/blob/master/ffmpeg/src/main/jniLibs/arm64-v8a/libffmpeg.zip.so) (measured by unzipping).
- **MediaMuxer output formats:** `MUXER_OUTPUT_MPEG_4`, `MUXER_OUTPUT_WEBM`, `MUXER_OUTPUT_OGG`, `MUXER_OUTPUT_3GPP` and `MUXER_OUTPUT_HEIF`. Source: [MediaMuxer.OutputFormat](https://developer.android.com/reference/android/media/MediaMuxer.OutputFormat).

### Inferences
- A remux-only ffmpeg (avformat + avcodec parsers/bsfs only, no encoders, no avfilter) would likely be about 3–6 MB per ABI. This is an estimate, not measured; it is based on libavformat being 2.7 MB unpacked and most of libavcodec's 13.1 MB being codecs that would be disabled.
- The no-ffmpeg path: ask yt-dlp for pre-merged formats, or for pairs a platform muxer accepts (avc1+m4a → MP4, VP9/AV1+Opus → WebM). Then merge with MediaMuxer, using MediaExtractor → MediaMuxer with sample copy and no re-encode. This saves about 36 MB of APK and about 78 MB installed. You lose:
  - audio extraction to mp3,
  - embedding thumbnails and metadata,
  - subtitle embedding,
  - SponsorBlock cuts.

  Those are all ffmpeg postprocessors in yt-dlp.

### Gaps
- Per-format codec acceptance in MediaMuxer was not captured; the supported-formats page fetch yielded nothing. In particular, AV1-in-MP4 and Opus-in-MP4 by API level need checking.
- AVFoundation (`AVAssetExportSession` passthrough / `AVAssetWriter`) codec support for VP9/Opus/WebM was not checked. iOS natively cannot read WebM in AVFoundation (unverified), which would force avc1/AAC format selection on iOS.
- No measured minimal ffmpeg build size.

## 6. iOS: on-device Python/yt-dlp feasibility, App Store policy, sideloading

### Takeaway
The technical answer is yes: CPython now officially supports iOS embedding, and the WebKit JSC plugin handles YouTube challenges. The App Store answer is effectively no. Guideline 5.2.3 explicitly bans downloading media from third-party sources "such as … YouTube, SoundCloud, Vimeo" without authorization. Guideline 2.5.2 bans downloading code that changes functionality, which rules out runtime yt-dlp updates. A personal iOS build therefore means sideloading (a free/paid developer account, AltStore) or an EU alternative marketplace.

### Cited Findings
- **Guideline 5.2.3:** "Apps should not facilitate illegal file sharing or include the ability to save, convert, or download media from third-party sources (such as Apple Music, YouTube, SoundCloud, Vimeo, etc.) without explicit authorization from those sources." Source: [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/).
- **Guideline 2.5.2:** apps "may not … download, install, or execute code which introduces or changes features or functionality of the app". There is a limited exception for educational apps. Source: [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/).
- **Real rejections:** developers report rejections under 5.2.3 for YouTube-related and streaming apps. Sources: [EnDavid](https://endavid.com/index.php?entry=88); [appstorereject.com](https://appstorereject.com/rejections/apple/5/guideline-523-legal-unauthorized-third-party-content-access).
- **CPython on iOS:** the interpreter, stdlib and app code "packaged as a standalone bundle that can be distributed via the iOS App Store". The docs have an "App Store Compliance" section covering incompatible stdlib code and privacy manifests, and they point newcomers to BeeWare, Kivy and Flet. Source: [Using Python on iOS](https://docs.python.org/3/using/ios.html).
- **WebKit JSC plugin:** `yt-dlp-apple-webkit-jsi` works on iOS/iPadOS 14+ with CPython 3.10+. Source: [repo](https://github.com/grqz/yt-dlp-apple-webkit-jsi).

### Inferences
- iOS apps cannot spawn subprocesses. So yt-dlp must run in-process via the embedding API, JS must go through WebKit rather than `qjs`, and ffmpeg must be linked as a library rather than invoked as a CLI. Pyto and a-Shell are known to work around this, but I did not verify that here.
- On a sideloaded build, yt-dlp updates can still download a new zipapp at runtime, since 2.5.2 is a review rule and not a technical block. On the App Store that would be a violation.

### Gaps
- Not researched in this pass:
  - a-Shell, Pyto and Pythonista's current yt-dlp support,
  - AltStore/SideStore free-account limits (7-day signing, 3-app limit),
  - EU DMA alternative-marketplace rules (notarization still applies, and whether 5.2.3-type content rules carry over).

  Next step: search the AltStore docs, Apple's "Distributing apps in the EU" page, and the a-Shell GitHub.
- No measured IPA size for an embedded CPython + yt-dlp app.

## 7. Alternatives: Pyodide/WASM in a WebView, Kotlin Multiplatform, native reimplementations

### Takeaway
The only proven alternative to embedding yt-dlp is a native reimplementation like NewPipeExtractor (Java plus Rhino). It is small at about 10–16 MB per app, but it covers only 5 services and needs an app release whenever YouTube changes. I found no evidence of production apps running yt-dlp under Pyodide/WASM or a KMP port.

### Cited Findings
- NewPipeExtractor is pure JVM (jsoup, nanojson, protobuf-javalite, Rhino) with 5 services. Source: [NewPipeExtractor](https://github.com/TeamNewPipe/NewPipeExtractor/blob/dev/gradle/libs.versions.toml).
- NewPipe apps ship as single universal APKs of 10.5–16.2 MB, because there are no native libs to split per ABI. Sources: [NewPipe releases](https://github.com/TeamNewPipe/NewPipe/releases); [Tubular releases](https://github.com/polymorphicshade/Tubular/releases).

### Inferences
- Pyodide in a WebView would hit browser CORS and cookie limits on raw HTTP requests. You would need a native HTTP bridge, which erases the simplicity benefit. Pyodide's runtime is also multi-MB. This is unverified.
- KMP could share a NewPipeExtractor-style engine across Android and iOS. However, NewPipeExtractor depends on JVM-only libraries (jsoup, Rhino), so it would not run on Kotlin/Native for iOS without rewrites.

### Gaps
- No Pyodide size figures, no yt-dlp-on-Pyodide experiments, and no KMP extractor projects were found or searched in this pass. Next step: search "pyodide yt-dlp" and "kotlin multiplatform youtube extractor".
