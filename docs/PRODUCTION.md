# Production progress and checkpoints

This is the durable log for the two five-hour implementation blocks. A scheduled continuation reads it to find unfinished work, the time used and any provider-limit reset. The requirements are in [REQUIREMENTS.md](REQUIREMENTS.md).

## Time budget

| Item | Value |
| --- | --- |
| Work start | 2026-12-14T22:05:39Z (03:35:39 IST) |
| Nominal end of block 1 | 2026-12-15T03:05:39Z |
| Nominal end of block 2 | 2026-12-15T08:05:39Z |
| Budget | 10 h of work. Time spent waiting on provider limits does not count. |
| Model | Claude Opus 5.5, high effort (as requested) |

## Interruptions log

| When (UTC) | What | Resumed |
| --- | --- | --- |
| (none yet) | | |

## Toolchain (local, not in Git)

- JDK: the Gradle-provisioned Adoptium 25 JDK, set through `org.gradle.java.home` in `~/.gradle/gradle.properties`. The system has only a JRE 17, which has no `javac`.
- Rust: rustup in `~/.cargo` (stable 1.100.1) with the targets `aarch64-linux-android`, `x86_64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android` and `x86_64-pc-windows-gnu`. Put `~/.cargo/bin` before `/usr/bin` on `PATH`, because Arch's system Rust has no Android std.
- Android NDK r29 (`29.0.14206865`) in the SDK `ndk/` folder, plus `cargo-ndk`.
- Emulator: x86_64 Android 35 system image (KVM available). Emulator runs are smoke tests only, not real-device evidence.

## Architecture decisions (2026-12-15)

1. **Shared Rust engine** (`rust/engine`). It handles link extraction from text, the deterministic command parser, extractors, format selection, chunked and resumable HTTP downloads, a persistent job store (a JSON file written atomically) and history. It knows nothing about the platform.
2. **Android** (`app/`) uses plain Views, like the existing scaffold. A JNI `cdylib` (`rust/android`) exposes a small JSON-in/JSON-out API. WorkManager runs the queue as foreground work (`dataSync`), which covers process death and reboot without a boot receiver. Rust writes to app-private storage. Kotlin muxes there with `MediaMuxer`, then copies the result into the user's SAF folder.
3. **Muxing.** Android uses `MediaMuxer`: H.264 + AAC goes to MP4 and VP9 + Opus goes to WebM. The default format selection only picks pairs the muxer can handle. Desktop uses the system `ffmpeg` when it is present. AV1 in MP4 on Android is unverified per API level, so the default selection avoids it.
4. **YouTube.** Live probe on 2026-12-15:
   - The JS-less `VISIONOS` InnerTube client returns direct stream URLs. It needs watch-page visitor data and cookies; without them YouTube answers `LOGIN_REQUIRED`.
   - A 5 MB range downloaded at about 3–4 MB/s.
   - Fallback is `IOS_PRODUCER`, which offers H.264/AAC only.
   - Known limit: visionos cannot play "made for kids" videos.
   - No JS challenge solver is implemented yet.
5. **Updateable extractor parameters.** Volatile values (client versions, public tokens) live in a versioned parameter set. Extractor code ships with the app. See the compatibility matrix for status.

## Slice checklist

- [x] 0. Toolchain set up; baseline `:app:assembleDebug` is green.
- [ ] 1. Durable docs and a superseded-architecture note committed.
- [ ] 2. Rust engine and host CLI: a single YouTube video.
- [ ] 3. JNI `.so` packaged in the APK, with the 16 KB alignment checked.
- [ ] 4. Android paste/share → download → SAF folder.
- [ ] 5. Queue persistence, pause/resume/cancel/retry, WorkManager recovery.
- [ ] 6. YouTube playlists, captions, audio-only / music.
- [ ] 7. X video.
- [ ] 8. Viewers (HTML, TXT, Markdown, PDF, video, audio).
- [ ] 9. Natural-language command parser wired into the UI.
- [ ] 10. Desktop GUI (GPUI evaluation, then a toolkit choice).
- [ ] 11. More extractors and a generic/HLS fallback.
- [ ] 12. Compatibility matrix, APK delivery, limitations.

## Checkpoint notes

- 2026-12-14T22:30Z: oriented; toolchain installed; baseline build green; live YouTube probe done. Next: Rust engine.
