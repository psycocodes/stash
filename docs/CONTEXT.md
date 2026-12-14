# Download context handoff

## Purpose and current state

Build a small personal-use, on-device media downloader for phones, starting with Android. The repository currently has research and a placeholder Activity; extraction, downloads, queues, muxing, automation, and AI are not implemented.

Private repository: https://github.com/psycocodes/download
Local workspace: `/shared/code/root/download`.

## Research history

The original context was the Claude Docs Download project at https://claude.ai/code/artifact/d7ac1282-c991-47e9-86c3-2e0ebec7c4e4. Initial ideation targeted `/shared/code/root/ideation/download.md`. Work expanded into four research tracks: runtime embedding, extractor/site coverage, side features, and on-device models. All four tracks completed; reuse them rather than restarting the research.

The synthesized report is `docs/On device ytdlp mobile architecture.md`; supporting tracks are in `docs/research/`. Originals remain outside this repo at `/shared/code/root/reports/On device ytdlp mobile architecture.md` and `/shared/code/root/research_notes/On device ytdlp mobile architecture/`. Repository copies make the handoff portable.

The preceding wrap-up checked coverage, not independent correctness of every external claim. Research is a December 2026 snapshot. Recheck time-sensitive upstream behavior, availability, licensing, distribution rules, and benchmark claims when implementation depends on them.

## Superseded architecture note (2026-12-15)

The user confirmed new requirements in [REQUIREMENTS.md](REQUIREMENTS.md). They replace the embedded CPython + yt-dlp + QuickJS plan below with an independent Rust extraction and download engine, shared across Android, Arch Linux and Windows. That engine has no yt-dlp runtime and no Python. The proposal below is kept as historical research, and its claims have not been re-verified. Implementation progress is tracked in [PRODUCTION.md](PRODUCTION.md).

## Proposed architecture (historical, superseded)

- Android first: embedded CPython + official yt-dlp zipapp + QuickJS. Preserve broad site coverage rather than rewriting every extractor.
- Minimize base size by using MediaExtractor/MediaMuxer for supported stream combinations. Keep ffmpeg postprocessing optional; transcoding requires an appropriate codec-capable package, not merely a remuxer.
- The report resolves the upstream youtubedl-android documentation conflict as Python 3.12.11 in 0.18.x binaries, despite stale README references to 3.8. Verify the exact artifact chosen for implementation.
- User-started transfers: Android 14+ UIDT; older-device fallback and scheduled discovery must respect foreground-service and Android 16 job quotas. Batch work can reuse yt-dlp playlist, archive, retry, resume, and concurrency features.
- Reddit: distinguish canonicalizing shortlink redirects from authenticated comment/media retrieval. Access failures need graceful fallback.
- LAN MCP: low-priority, opt-in, session-paired, narrow tools, explicit lifetime and authentication; keep site cookies private.
- iOS: investigate separately. Runtime execution, background transfers, dynamic updates, and content authorization constrain distribution. The report proposes personal sideloading; treat store-policy conclusions as conditional, not blanket guarantees.
- AI weights stay outside the base APK. The user's lead was “JEV is a system one model by typesafe AI.” The research identifies TypeSafe AI Jev as a closed cloud service, separate from Meta JEPA and the unaffiliated Jev-Style-0.8B model. It evaluates Jev-Style-0.8B, LFM3-1.7B, Gemma 4 E2B/AICore, and Qwen alternatives. Local availability, licenses, device support, and accuracy remain implementation gates.

## Remaining validation

1. Verify native Python/QuickJS packaging, Android 15/16 16 KB page compatibility, and extractNativeLibs behavior; measure actual APK and installed size.
2. Exercise MediaMuxer with real AV1/VP9/H.264 and Opus/AAC inputs across supported API levels, including failure and fallback paths.
3. Test current YouTube EJS/PO-token handling and download formats, including SABR limitations.
4. Test UIDT/background lifecycle, cancellation, resume, quotas, process death, and OEM behavior on devices.
5. Benchmark local models on a mid-range phone: typed-action accuracy, latency, peak RAM, thermal impact, and download size. Resolve license and AICore availability questions first.
6. Check Reddit redirect/auth behavior and MCP pairing/lifecycle on real networks before promising those features.

## Latest user request and completed setup

The user requested a private repo, an on-disk AGENTS.md, updated README, repo update, and a Download T3 project thread named Main containing this context. The existing GitHub repo was already private; setup retains it rather than creating a duplicate. AGENTS.md, README, and this handoff are the documentation update. Main is a continuity thread, not authorization to start implementing additional features.
