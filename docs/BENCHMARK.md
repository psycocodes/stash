# Engine vs yt-dlp benchmark

This compares the Rust engine's CLI (`rust/cli`, release build) with yt-dlp on fixed links from one machine and network. yt-dlp is the development oracle here; the app never runs it.

## Round 3 · 2026-12-16

The Linux CLI at `28258f9` had a lower median download time on seven of the eight matched cases. Odysee took 1.07 s longer. Results describe this run on one connection. Each case has three trials per tool, so small differences are weak evidence of a lasting advantage.

The [180 measurements](../rust/bench/round3-28258f9.jsonl) use the same case, tool and run combinations as round 2. Error messages are condensed. The new build adjusts progressive connections up to four per original host and checks finished media. This round used yt-dlp 2026.12.12 with local configuration disabled. The table uses the lower median from its default and `-N 4` runs. Each matched case produced the same file count, video codec and height across all nine trials, with sizes within 5%. Matching these properties does not establish byte identity.

| Download | Rust median (s) | Best yt-dlp median (s) | yt-dlp time ÷ Rust time |
|---|---:|---:|---:|
| YouTube 720p | 7.86 | 14.82 | 1.89× |
| Bilibili | 6.35 | 7.36 | 1.16× |
| Internet Archive | 50.61 | 59.87 | 1.18× |
| Instagram | 2.17 | 4.44 | 2.05× |
| Twitch clip | 3.53 | 4.79 | 1.36× |
| Kick clip | 15.39 | 16.70 | 1.09× |
| Odysee | 32.97 | 31.90 | 0.97× |
| Niconico | 8.57 | 17.13 | 2.00× |

**Excluded cases.** The YouTube playlist finished 10 of 10 items once and 8 of 10 twice. Each incomplete run had two HTTP 403 responses. Neither yt-dlp mode completed the playlist. A separate Rust retry with one worker finished all 10 files (450,917,849 bytes). Concurrency as the cause remains unproven. Reddit finished three times in Rust and required authentication in yt-dlp.

**Metadata only.** Across the eight cases with five successful probes per tool, median yt-dlp time divided by median Rust time ranged from 2.06× to 4.56×. Median peak RSS ranged from 9.9 to 11.9 MiB for Rust and 77.1 to 119.8 MiB for yt-dlp. The probes request different metadata and the comparison includes process startup. The Kick clip's median downloader RSS during transfer was 18.4 MiB, down from 59.6 MiB in round 2. These RSS measurements exclude external media tools. Android memory and battery use remain unmeasured.

## Engine before and after · 2026-12-22

`7564cdc` ("before") against the merged engine branch ("after"), both release builds of the CLI on one shared Linux machine.
Not a comparison with yt-dlp. Each case ran in a fresh folder, with the two builds alternating. Values are median (min–max).
Peak is the process's own `VmHWM`.

### Local server, five runs each

`rust/bench/local.py` serves the files with 20 ms of latency, so the network does not vary. No `ffmpeg` step. Load average 12–21.
The first two cases ran with the line capped at 25 MB/s, the others without a cap.

| case | wall s before | wall s after | peak MiB before | peak MiB after | CPU s before / after |
|---|---|---|---|---|---|
| direct file, 200 MiB, 25 MB/s | 12.58 (12.11–13.49) | 8.75 (8.55–9.70) | 14.5 | 13.0 | 0.83 / 0.86 |
| playlist, 20 × 6 MiB, 4 at once, 25 MB/s | 7.07 (5.67–8.31) | 6.78 (5.56–7.92) | 22.2 | 18.9 | 0.84 / 0.80 |
| small file | 0.45 (0.44–0.48) | 0.33 (0.25–0.34) | 13.2 | 11.9 | 0.06 / 0.06 |
| HLS, 256 MiB | 1.70 (1.05–1.87) | 1.45 (1.05–3.07) | 25.9 | 24.6 | 1.47 / 1.42 |
| DASH, 300 segments | 1.15 (1.15–1.37) | 1.14 (1.03–1.14) | 15.1 | 12.8 | 0.34 / 0.30 |

Request counts did not change. The direct and small files are faster. The playlist, HLS and DASH times overlap: treat them as equal.
The direct file gains because its parts start going to disk while the rest downloads, so the final sync has less to wait for.
When the disk is slower than the line, there is no gain.

### Queue of 2,000 jobs

`rust/engine/tests/store_cost.rs`, five paired rounds, load about 24. Before is `7564cdc`, after is `c7bd07a`.

| step | before ms | after ms |
|---|---|---|
| add one link and save | 27.2 | 2.0 |
| add 500 links at once | 10,072 | 54.5 |
| read the words of a command | 33.2 | 0.032 |

The cause was regular expressions compiled again on every call.

### Live sites, three runs each

Load 6–12. All 30 runs succeeded. The saved sizes matched between the builds, compared on the last run of each case.

| case | wall s before | wall s after | peak MiB before | peak MiB after |
|---|---|---|---|---|
| YouTube 1080p, 139.6 MiB | 50.5 (47.9–52.2) | 59.9 (42.2–64.1) | 18.1 | 15.8 |
| YouTube audio, 9.6 MiB | 5.3 (4.8–8.1) | 4.9 (4.6–5.9) | 16.3 | 14.3 |
| Dailymotion (HLS), 1.0 MiB | 4.0 (3.4–5.3) | 3.6 (2.8–5.9) | 19.7 | 15.6 |
| X video, 1.3 MiB | 2.0 (1.6–3.0) | 2.2 (1.7–3.6) | 15.6 | 14.6 |
| YouTube, details only | 0.5 (0.4–1.3) | 0.7 (0.6–0.8) | 11.2 | 10.5 |

No live speed gain is shown: every range overlaps, and the YouTube 1080p median is higher after. Peak memory is lower in every case.
The peak is the engine's process; `ffmpeg` is not in it. Not measured: a phone, or a line faster than this one.

## Original method for rounds 1 and 2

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

## Results from rounds 1 and 2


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

### Round 2: engine `a25c8db`, same harness and cases

Engine `a25c8db` (release build: redirect memory, size from the first part, larger connection pool), yt-dlp 2026.12.12, 2026-12-15.
Three download runs and five probe runs per case, tools alternating. Raw rows: [`rust/bench/round2-a25c8db.jsonl`](../rust/bench/round2-a25c8db.jsonl).

#### Download time on matched output (seconds, median (min–max))

| case | output | ours | yt-dlp | yt-dlp -N 4 | yt-dlp -N 8 | fastest yt-dlp ÷ ours | ours MB/s | CPU s ours / yt-dlp |
|---|---|---|---|---|---|---|---|---|
| youtube720 | 21.1 MB, av1,720 | 7.4 (7.2–9.1) | 14.3 (14.0–15.3) | 15.4 (15.3–15.7) |  | **1.9×** | 2.85 | 0.7 / 5.1 |
| ytplaylist | 450.9 MB, h264,1080 | 135.1 (122.3–135.8) | fails | fails |  | — | 3.34 | 8.0 / — |
| bilibili | 13.1 MB, hevc,720 | 5.0 (4.9–5.3) | 6.9 (6.5–7.0) | 7.0 (6.3–7.3) |  | **1.4×** | 2.61 | 0.4 / 1.5 |
| archive | 61.9 MB, h264,360 | 47.4 (27.5–59.0) | 58.2 (56.4–59.0) | 59.2 (58.4–60.2) |  | **1.2×** | 1.30 | 0.5 / 1.8 |
| reddit | 12.0 MB, h264,1042 | 7.1 (6.5–7.6) | fails | fails |  | — | 1.71 | 0.5 / — |
| instagram | 1.9 MB, h264,1280 | 2.5 (1.9–2.8) | 3.7 (3.7–3.9) | 4.4 (4.1–4.4) |  | **1.5×** | 0.79 | 0.3 / 1.1 |
| twitchclip | 9.0 MB, h264,720 | 4.0 (3.3–4.2) | 4.0 (4.0–4.0) | 4.1 (4.0–4.2) |  | **1.0×** | 2.22 | 0.2 / 1.3 |
| kickclip | 51.2 MB, h264,1080 | 15.8 (14.7–18.6) | 17.5 (15.8–29.3) | 16.5 (15.8–17.5) |  | **1.0×** | 3.23 | 0.9 / 2.6 |
| odysee | 94.0 MB, h264,720 | 29.4 (29.2–30.7) | 31.6 (31.0–32.6) | 35.3 (31.1–37.0) |  | **1.1×** | 3.20 | 0.9 / 2.1 |
| niconico | 16.4 MB, h264,360 | 11.3 (10.6–12.5) | 17.5 (16.3–17.5) | 18.0 (16.4–24.1) |  | **1.6×** | 1.45 | 0.8 / 4.7 |

#### Extraction only: time to metadata and formats (no download, no ffmpeg)

| case | ours --probe s | yt-dlp -J s | yt-dlp ÷ ours | ours peak RSS MB | yt-dlp peak RSS MB | CPU s ours / yt-dlp |
|---|---|---|---|---|---|---|
| youtube720 | 1.1 (1.1–1.5) | 5.9 (5.3–6.2) | **5.3×** | 12 | 119 | 0.12 / 4.32 |
| ytplaylist | 0.7 (0.6–0.9) | 1.8 (1.7–1.9) | **2.5×** | 11 | 82 | 0.09 / 0.93 |
| bilibili | 1.3 (1.2–1.8) | 3.5 (2.9–3.6) | **2.8×** | 11 | 78 | 0.09 / 0.99 |
| reddit | 2.0 (1.8–2.4) | fails | — | 10.3 | — | — |
| instagram | 1.4 (1.3–1.8) | 3.4 (3.2–4.1) | **2.4×** | 11 | 86 | 0.15 / 1.13 |
| twitchclip | 0.6 (0.6–1.3) | 1.8 (1.6–2.6) | **2.9×** | 9 | 80 | 0.07 / 1.26 |
| kickclip | 0.6 (0.2–1.4) | 1.3 (1.2–2.4) | **2.2×** | 10 | 77 | 0.09 / 1.00 |
| odysee | 2.2 (2.0–2.3) | 4.1 (3.9–4.5) | **1.9×** | 10 | 77 | 0.10 / 1.03 |
| niconico | 1.0 (1.0–1.2) | 4.0 (3.3–4.3) | **4.0×** | 10 | 81 | 0.09 / 1.14 |

#### Coverage from this network (successful runs / runs)

| case | ours | yt-dlp | ours probe | ytdlp probe | yt-dlp error |
|---|---|---|---|---|---|
| youtube720 | 3/3 | 3/3 | 5/5 | 5/5 |  |
| ytplaylist | 3/3 | 0/3 | 5/5 | 5/5 | ://github.com/yt-dlp/yt-dlp/wiki/Extractors#exporting-youtube-cookies  for tips on effectively exporting YouTube cookies |
| bilibili | 3/3 | 3/3 | 5/5 | 5/5 |  |
| archive | 3/3 | 3/3 |  |  |  |
| reddit | 3/3 | 0/3 | 5/5 | 0/5 | cation. See  https://github.com/yt-dlp/yt-dlp/wiki/FAQ#how-do-i-pass-cookies-to-yt-dlp  for how to manually pass cookies |
| instagram | 3/3 | 3/3 | 5/5 | 5/5 |  |
| twitchclip | 3/3 | 3/3 | 5/5 | 5/5 |  |
| kickclip | 3/3 | 3/3 | 5/5 | 5/5 |  |
| odysee | 3/3 | 3/3 | 5/5 | 5/5 |  |
| niconico | 3/3 | 3/3 | 5/5 | 5/5 |  |

Reading it:
- **Same file, faster or equal everywhere.** Downloads were 1.0–1.9× faster (YouTube 1.9×, Niconico 1.6×, Instagram 1.5×). Twitch and Kick clips are at parity, because both tools fill the line.
- **Extraction is 1.9–5.3× faster** with 9–12 MB peak memory against yt-dlp's 77–119 MB, and 10–40× less CPU.
- **Coverage in this round.** yt-dlp failed the 1080p YouTube playlist on all three runs (YouTube asked it to sign in), and the Reddit post on every run (Reddit's API block). Those are coverage results, not speed results. The engine completed every run.
- **Network.** The line ran at about 3.3 MB/s; the engine's best single file reached 3.34 MB/s.

## Interpretation of rounds 1 and 2

- **Faster where downloads wait on latency, not bandwidth.** That means many small HLS segments, separate audio and video streams, and per-connection-throttled servers. On a faster line, the gap on large single files would depend on the server's per-connection limits. That was not measured here.
- **Much quicker to start.** The engine is a native binary with no interpreter start-up and does no player-JavaScript work. This shows up clearly in extraction time, CPU and memory.
- **Coverage on this network.** Coverage differs in both directions. A site yt-dlp fails on here, such as Reddit's API block, is a coverage result, not a speed result. Sites only yt-dlp handles (most of its 1,700+ extractors) are outside this table.
- **Limits of the test.** One machine, one network, one day: the results can shift with CDN load, so each case was run 3–5 times and reported as median (min–max).

- **Open issue: Dailymotion sometimes lists 480p only.** Twice during development the engine's Dailymotion metadata offered only 480p; six later samples all listed 380/480/720/1080. Not reproduced, so the 480p case is pinned for both tools.

A closer check of YouTube after the merge, as three runs had left a slowdown open: one 80.1 MB 720p video, 8 pairs, old and new
release builds in turn, machine load 20 to 28. Median 2.15 MB/s before (1.6 to 2.7) and 2.39 after (1.8 to 2.8). The ranges overlap:
no slowdown, and no proven gain.
