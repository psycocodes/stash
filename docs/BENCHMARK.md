# Engine vs yt-dlp benchmark

This compares the Rust engine's CLI (`rust/cli`, release build) with yt-dlp on fixed links from one machine and network. yt-dlp is the development oracle here; the app never runs it.

## How it was measured

- **Harness.** [`rust/bench/bench.py`](../rust/bench/bench.py) runs each case with each tool. Tools alternate order on every round, and each run gets fresh output and state directories, so nothing resumes or caches between runs. yt-dlp keeps its own on-disk cache, as a normal user's would.
- **Summary.** [`rust/bench/summarize.py`](../rust/bench/summarize.py) builds the tables below from the JSONL.
- **Metrics.**
  - Wall time to a finished file, ffmpeg merge or remux included.
  - CPU of the whole process tree, ffmpeg included.
  - Peak resident memory of the tool's own process (VmHWM polled from `/proc`). This excludes ffmpeg, so it is the downloader itself.
- **Same output.** yt-dlp is pinned with `-f` to the exact formats the engine chose; the ids were read from the engine's job store. A download pair counts as a speed result only when the files have the same video codec and height, and their sizes are within 5% of each other. Pairs that differ go in a separate table. Failed runs never enter a median.
- **yt-dlp variants.** Default settings (one connection per file, one fragment at a time), then `-N 4` and, for HLS, `-N 8` concurrent fragments. yt-dlp's `-N` does not split plain HTTPS files, so on those cases its `-N` rows mostly measure noise.
- **Engine settings.**
  - Ranged HTTPS: 4 connections of 4 MiB parts.
  - HLS: 8 segment connections.
  - A separate audio stream downloads alongside the video.
  - Subtitles are switched off (`no subtitles`), because yt-dlp skips them by default.
- **Extraction only.** `download --probe URL` against `yt-dlp -J --flat-playlist URL`. Both fetch metadata and the format list and download no media.
- **Network.** About 3.3 MB/s on this line whether 1 or 4 connections are used. Where both tools reach that, the honest result is parity, and the tables say so.

## Results


Round 1: engine `2f5d0cc` (release build), yt-dlp 2026.12.12, 2026-12-15, one Linux machine on a ~3.3 MB/s line.
Raw rows: [`rust/bench/round1-2f5d0cc.jsonl`](../rust/bench/round1-2f5d0cc.jsonl); chart: `python3 rust/bench/chart.py rust/bench/round1-2f5d0cc.jsonl out.html`.

### Download time on matched output (seconds, median (min–max))

| case | output | ours | yt-dlp | yt-dlp -N 4 | yt-dlp -N 8 | fastest yt-dlp ÷ ours | ours MB/s | CPU s ours / yt-dlp |
|---|---|---|---|---|---|---|---|---|
| dailymotion | 19.5 MB, h264,480 | 8.5 (7.9–8.7) | 18.2 (16.8–18.4) | 10.4 (10.1–10.8) | 10.0 (9.5–10.2) | **1.2×** | 2.30 | 0.6 / 2.8 |
| niconico | 16.4 MB, h264,360 | 9.8 (6.8–10.9) | 16.8 (15.8–26.7) | 16.0 (15.0–16.7) | 16.0 (15.7–16.3) | **1.6×** | 1.68 | 0.8 / 4.7 |
| kickclip | 51.2 MB, h264,1080 | 15.4 (14.5–15.4) | 16.9 (15.9–20.0) | 16.0 (15.9–16.2) | 16.8 (16.0–16.8) | **1.0×** | 3.33 | 0.8 / 2.6 |
| reddit | 12.0 MB, h264,1042 | 6.4 (5.9–7.0) | fails | fails | fails | — | 1.88 | 0.5 / — |
| youtube720 | 21.1 MB, av1,720 | 7.1 (7.0–7.1) | 15.2 (14.9–15.6) | 14.6 (14.4–17.9) |  | **2.1×** | 2.97 | 0.6 / 5.0 |
| bilibili | 13.1 MB, hevc,720 | 5.2 (4.8–5.2) | 6.9 (6.4–7.3) | 7.1 (6.8–7.2) |  | **1.3×** | 2.53 | 0.4 / 1.4 |
| twitchclip | 9.0 MB, h264,720 | 3.3 (3.3–3.4) | 4.6 (4.1–5.5) | 4.9 (4.9–5.1) |  | **1.4×** | 2.69 | 0.2 / 1.4 |
| odysee | 94.0 MB, h264,720 | 30.1 (29.7–31.8) | 31.8 (31.4–32.1) | 32.3 (31.3–32.9) |  | **1.1×** | 3.12 | 0.9 / 2.4 |
| archive | 61.9 MB, h264,360 | 40.5 (37.8–61.6) | 62.9 (61.3–77.8) | 60.4 (60.0–66.8) |  | **1.5×** | 1.53 | 0.5 / 1.8 |
| instagram | 1.9 MB, h264,1280 | 2.1 (2.1–3.5) | 3.9 (3.8–6.8) | 4.3 (3.7–8.7) |  | **1.8×** | 0.92 | 0.3 / 1.1 |

### Extraction only: time to metadata and formats (no download, no ffmpeg)

| case | ours --probe s | yt-dlp -J s | yt-dlp ÷ ours | ours peak RSS MB | yt-dlp peak RSS MB | CPU s ours / yt-dlp |
|---|---|---|---|---|---|---|
| dailymotion | 0.7 (0.5–0.8) | 2.7 (2.5–2.9) | **3.8×** | 9 | 77 | 0.07 / 1.00 |
| niconico | 1.1 (0.7–1.3) | 3.9 (3.4–4.1) | **3.7×** | 9 | 81 | 0.07 / 1.11 |
| kickclip | 0.6 (0.3–1.4) | 1.5 (1.3–2.3) | **2.4×** | 9 | 77 | 0.09 / 0.98 |
| reddit | 1.8 (1.2–2.4) | fails | — | 9.75 | — | — |
| youtube720 | 1.1 (1.0–1.2) | 5.5 (5.1–5.8) | **5.0×** | 12 | 119 | 0.13 / 4.18 |
| bilibili | 1.5 (1.2–1.5) | 3.5 (3.2–3.5) | **2.4×** | 10 | 78 | 0.09 / 0.98 |
| odysee | 2.3 (2.2–4.2) | 4.2 (3.9–5.5) | **1.8×** | 9 | 77 | 0.10 / 1.03 |
| instagram | 1.3 (1.3–1.7) | 3.1 (3.1–3.7) | **2.4×** | 10 | 86 | 0.15 / 1.08 |
| ytplaylist | 0.7 (0.7–0.8) | 1.7 (1.7–1.9) | **2.4×** | 11 | 82 | 0.09 / 0.93 |

### Coverage from this network (successful runs / runs)

| case | ours | yt-dlp | ours probe | ytdlp probe | yt-dlp error |
|---|---|---|---|---|---|
| dailymotion | 3/3 | 3/3 | 5/5 | 5/5 |  |
| niconico | 3/3 | 3/3 | 5/5 | 5/5 |  |
| kickclip | 3/3 | 3/3 | 5/5 | 5/5 |  |
| reddit | 3/3 | 0/3 | 4/5 | 0/5 | cation. See  https://github.com/yt-dlp/yt-dlp/wiki/FAQ#how-do-i-pass-cookies-to-yt-dlp  for how to manually pass cookies |
| youtube720 | 3/3 | 3/3 | 5/5 | 5/5 |  |
| bilibili | 3/3 | 3/3 | 5/5 | 5/5 |  |
| twitchclip | 3/3 | 3/3 |  |  |  |
| odysee | 3/3 | 3/3 | 5/5 | 5/5 |  |
| archive | 3/3 | 3/3 |  |  |  |
| instagram | 3/3 | 3/3 | 5/5 | 5/5 |  |
| ytplaylist |  |  | 5/5 | 5/5 |  |

One of five Reddit probes by the engine failed (4/5); the downloads all succeeded.

### Batches and playlists (after `2f5d0cc`: parallel jobs, page cache, larger connection pool)

Same machine and line, 2026-12-15 13:40 IST, release build of the working tree. Single runs, so read
them as indicative, not as medians.

| workload | engine, 1 job | engine, parallel | yt-dlp (sequential, no parallel-items option) |
|---|---|---|---|
| Bilibili multi-part video as audio, 23 items, 41.6 MB (`30280` audio) | 50.6 s before the page cache, 20.3 s after | 18.0 s (4 jobs) before, **13.1 s** (4 jobs) after | 44.0 s |
| YouTube playlist `PLBCF2DAC6FFB574DE` as audio, 10 public items (mostly `251` Opus), 19.0 MB; yt-dlp `-f ba` 19.2 MB | 29.2 s | **9.1 s** (4 jobs; visitor ID reused across items) | 59.2 s (also stops on the playlist's private items) |
| Batch file of 6 links (Twitch, Instagram, Reddit, Bilibili, Niconico, YouTube) at 720p, 68.0 MB | 33.4 s, 29.7 s | 22.3 s, 31.9 s (3 jobs); 23.7 s, 26.6 s (6 jobs) | not run |

The batch is bound by the line (68 MB at ~3.3 MB/s is ~21 s), so parallel jobs help only by overlapping
extraction and muxing with transfer, and the two runs differ by more than the effect. The playlist is
bound by per-item extraction, which the page cache and parallel jobs remove: 13.1 s is ~3.2 MB/s,
the line's rate, and 3.4× faster than yt-dlp. The YouTube playlist is 6.5× faster than yt-dlp.

## What this does and does not show

- **Faster where downloads wait on latency, not bandwidth.** That means many small HLS segments, separate audio and video streams, and per-connection-throttled servers. On a faster line, the gap on large single files would depend on the server's per-connection limits. That was not measured here.
- **Much quicker to start.** The engine is a native binary with no interpreter start-up and does no player-JavaScript work. This shows up clearly in extraction time, CPU and memory.
- **Coverage on this network.** Coverage differs in both directions. A site yt-dlp fails on here, such as Reddit's API block, is a coverage result, not a speed result. Sites only yt-dlp handles (most of its 1,700+ extractors) are outside this table.
- **Limits of the test.** One machine, one network, one day: the results can shift with CDN load, so each case was run 3–5 times and reported as median (min–max).

- **Open issue: Dailymotion sometimes lists 480p only.** Twice during development the engine's Dailymotion metadata offered only 480p; six later samples all listed 380/480/720/1080. Not reproduced, so the 480p case is pinned for both tools.
