# Download: confirmed product requirements (v1)

Recorded 2026-12-15 from the user's confirmed brief, relayed by the Main thread. These requirements **supersede** the earlier Python + yt-dlp architecture proposed in [On device ytdlp mobile architecture.md](On%20device%20ytdlp%20mobile%20architecture.md). That research stays in the repo as historical reference, with its source links intact. Progress against these requirements is tracked in [PRODUCTION.md](PRODUCTION.md).

## Core workflow

- Send or paste a link, then download the media.
- Receive real shared files (any accessible type, including WhatsApp attachments and PDFs) and copy them to a chosen directory. The app uses only the share grant. It never reads private chat databases.

## Engine

- The app uses its own Rust extraction and download engine. It has **no** yt-dlp runtime dependency, no yt-dlp shell invocation, no hidden yt-dlp downloader library, and no Python backend.
- Upstream yt-dlp behavior and source may be studied as a reference. yt-dlp is released under the Unlicense.
- Existing Rust libraries, JS runtimes and media components are acceptable. ffmpeg is explicitly approved.
- One shared Rust core runs on Android, Arch Linux and Windows 10/11.
- The user's target is full yt-dlp site coverage. Treat it as compatibility work and keep an honest per-site status. Never claim that a generic downloader matches all sites.
- Acceptance priorities:
  1. A YouTube playlist downloads as videos, plus any existing captions.
  2. An X link downloads as video.
  3. A YouTube playlist downloads as music.
- No generated speech transcription in v1.
- Extractor components should be independently updateable, with versioning, verification and rollback. Do not invent universal declarative rules that cannot handle real extractors. Unsupported links get honest errors, plus generic discovery where feasible.

## Platforms and UI

- Android 10+ with a native UI over the shared Rust core.
- A desktop Rust GUI. Evaluate GPUI; if it is unsuitable, choose a viable toolkit and record why.
- Minimal, clean UI/UX on both platforms.
- Built-in viewers for HTML, TXT, Markdown, PDF, video and audio at minimum. Other files can be saved or opened externally. Untrusted HTML must be handled safely. Viewers may be platform specific.

## Jobs and storage

- Queue, batches and playlists, with cancel, pause, resume and retry.
- Persistent recovery after process death or reboot, within platform limits. Do not promise recovery after an Android force-stop.
- The user chooses a specific output directory.
- Sensible file names, playlist folders, history and duplicate handling.
- Preserve the actual imported bytes and metadata by default.

## Quality defaults

- Preserve the source where possible and avoid unnecessary transcoding.
- Offer a compatibility preset and an audio-only option.
- Support ffmpeg merging and conversion.
- Preserve available subtitles, preferring English. No speech recognition. Existing captions are not ASR performed by this app.

## Share UX and commands

- Sharing opens a compact preview with options and one Download button, and remembers preferences.
- URL input also accepts surrounding text and extracts the links from it.
- Minimal permissions: normal network declarations, notifications, and scoped storage, share grants or a folder picker instead of broad media or all-files access.
- Simple natural-language commands go through a deterministic parser (for example "download playlist as music" or "save video at 720p") that produces validated, typed actions. An LLM comes in v2.

## Privacy and scope

- All processing happens on the device. Android and desktop run independently, with no required backend, cloud or remote extraction.
- **Version 2 only**: Instagram/Facebook login and session connectors, the LLM, Reddit-specific cleanup and comment export, channel monitoring, and LAN MCP. Public content on those sites may still be supported through extractors. None of these may be pulled into v1 silently.
- The source stays private. Installers may be shared. Open-sourcing needs further authorization.

## Validation rules

- Run `./gradlew :app:assembleDebug` plus the relevant tests for app changes. Run Rust checks and tests and the appropriate desktop builds.
- Claims that need a real device require real-device evidence. Emulator runs, builds and unit tests are not proof.
- Deliver a debug-signed test APK, clearly labelled as such, when no release signing is available.
