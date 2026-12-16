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

## Request of 2026-12-15 08:43 IST (03:13Z): social sites, second-tier sites, faster downloads, yt-dlp comparison

The user allowed at most two five-hour blocks for this request.

| Item | Value |
| --- | --- |
| Block 1 | 2026-12-15T03:13Z – 08:13Z (08:43 – 13:43 IST) |
| Block 2 | Only if needed: 08:13Z – 13:13Z |
| Adjusted boundaries | The usage-limit wait 04:40:15Z–08:00:04Z does not count, so block 1 ends 11:33Z (17:03 IST) and the 10 h budget ends 16:33Z (22:03 IST). Further documented limit waits shift both. |

### Progress (2026-12-15)

- Committed: Bilibili (`5d2013a`), Niconico with AES-128 HLS (`1297020`), browser header order and redirects plus Dailymotion and Vimeo DRM message (`4d73d48`), Kick (`4aa1c4f`), Odysee (`53375c8`), site notes (`cd87015`), audio alongside video and 8 HLS workers (`2f5d0cc`).
- Benchmark round 1 against yt-dlp 2026.12.12 is in [BENCHMARK.md](BENCHMARK.md). On matched output the engine was 1.0–2.1× faster than the fastest yt-dlp setting, extraction 1.8–5× faster, with 2.7–32× less CPU, and 3× (downloads) to 8× (extraction) less peak memory. Reddit works only in the engine.
- Second request (10:02 IST: "optimise further, haiku swarms, better architecture, remaining extractors, parallel playlist downloads"):
  - Jobs run on several worker threads (`Engine::run_all`). The CLI has `--jobs N` (default 3) and `--batch-file FILE`.
  - Extractors are now a registry table instead of an if-chain. The connection pool keeps 32 idle connections per host, up from ureq's default of 3. Progress is written to disk at most every 2 s.
  - `Http::get_cached` gives a 120 s page cache, used for Bilibili's video page.
  - Result: a 23-item Bilibili playlist downloads as audio in 13.1 s, against 44.0 s for yt-dlp.
  - YouTube reuses watch-page visitor data across videos (`8867132`): a 10-item playlist as audio takes 9.1 s with 4 jobs, against 59.2 s for yt-dlp.
  - Haiku swarm, 8 groups (Claude Haiku 5.5), 32 sites researched. Each group drafted extractors from yt-dlp's source and live API checks into a scratch folder. The main session reviewed, fixed, compiled and verified every draft live before committing it.
    - Commits: `bdefc3f`, `61bb4fd`, `205b0c9`, `53a5ff4`, `a9678a5`, `8856fad`.
    - Downloads verified: Dropbox, Telegram, BitChute, OK.ru, JW Player, Vidyard, Mastodon, Snapchat Spotlight, LinkedIn, Tumblr, Medal, 9GAG, Coub, Loom, Naver TV, Chzzk VODs, AcFun, Vidio, ARD, SVT Play, NRK.
    - Probe or stream range verified only: Google Drive, Mixcloud, Apple Podcasts, Podbean, Wistia, ZDF.
    - Unverified from this network: Rutube (stream host times out) and Flickr (API answered 502).
    - Not added: VK (no anonymous request found), Threads (client-side media loading), Audiomack (needs an API key), Gofile (needs its client token reproduced; yt-dlp dropped it).
  - Engine fixes found by the new sites:
    - HLS child playlists inherit a signed parent query (CloudFront `Key-Pair-Id`, Akamai `__gda__`/`hdnts`/`hdnea`).
    - A height cap below every rendition picks the smallest one instead of failing.
    - The generic extractor hands embedded Wistia, JW Player, Vidyard and Mastodon players off to their extractors.
  - `download --sites` lists 51 entries. Engine tests: 101.
  - Tester round 4 (Gemini, 141 live probes: 64 pass, 37 partial, 13 ours fail, 27 both fail, no regressions; `--jobs 3` batch 13.0 s vs 25.4 s, byte-identical). Fixed from its list: Loom's uploaded `.webm` was treated as HLS; Tumblr durations were milliseconds; `embed.vidyard.com/share/<id>` iframes were not handed to Vidyard. Engine tests: 102.
  - Also fixed: NRK `/serie/…/sesong/…/episode/…` (followed to the programme id) and `/video/PS*<n>` links; Naver accepts every `serviceType` yt-dlp maps (CLIP, BLOG, NEWS, …). Naver reported a missing codec as the string `none`, so audio-only renditions counted as video and a capped download saved audio only; it now reports no codec.
  - Open from round 4: ZDF items cross-published from ARD, Wistia playlists, subtitles for Wistia, JW Player, Vidyard, ZDF and TED, and the YouTube empty-playlist exit code.

## Interruptions log

| When (UTC) | What | Resumed |
| --- | --- | --- |
| 2026-12-15T04:40Z | The account's usage limit stopped the session and all eight Haiku swarm agents (10:10 IST). | 08:00Z (13:30 IST), when the limit reset. Block 2 starts at 08:13Z. |
| 2026-12-14T23:32Z | Scope change from the user (not an interruption): Rust core only; Android and the desktop GUI paused. | Continuing on the engine. |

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
   - The JS-less `VISIONOS` InnerTube client returns direct stream URLs. It needs the watch page's visitor data, sent as `X-Goog-Visitor-Id` and in the client context; without it YouTube answers `LOGIN_REQUIRED`. No cookie jar is needed.
   - A 5 MB range downloaded at about 3–4 MB/s.
   - Fallback is `IOS_PRODUCER`, which offers H.264/AAC only.
   - Known limit: visionos cannot play "made for kids" videos.
   - No JS challenge solver is implemented yet.
5. **Updateable extractor parameters (planned, not built yet).** Volatile values (client versions, public tokens) are meant to live in a versioned parameter set. Extractor code ships with the app. See the compatibility matrix for status.

## Slice checklist

- [x] 0. Toolchain set up; baseline `:app:assembleDebug` is green.
- [x] 1. Durable docs and a superseded-architecture note committed.
- [x] 2. Rust engine and host CLI: a single YouTube video.
- [x] 3. JNI `.so` packaged in the APK, with the 16 KB alignment checked.
- [x] 4. Android paste/share → download → SAF folder.
- [x] 5. Queue persistence, pause/resume/cancel/retry, WorkManager recovery.
- [x] 6. YouTube playlists, captions, audio-only / music.
- [x] 7. X video.
- [x] 8. Viewers (HTML, TXT, Markdown, PDF, video, audio).
- [x] 9. Natural-language command parser wired into the UI.
- [ ] 10. Desktop GUI (GPUI evaluation, then a toolkit choice).
- [ ] 11. More extractors and a generic/HLS fallback.
- [ ] 12. Compatibility matrix, APK delivery, limitations.

## Checkpoint notes

- 2026-12-14T22:30Z: oriented; toolchain installed; baseline build green; live YouTube probe done. Next: Rust engine.
- 2026-12-14T22:50Z: engine (8b9b091) and Android app (aae15bf) committed. Host CLI end-to-end: YouTube single video with captions, a 1,048-entry playlist probe, X video, and a playlist as music (6 `.opus` files).
- 2026-12-14T23:05Z: emulator checks passed (Android 15 x86_64 emulator; not real-device evidence):
  - Shared PDF, Markdown and HTML from the Files app were saved byte-identical (`cmp`).
  - Viewers: PDF renders. Markdown renders. HTML shows static text, does not run the page's script, and blocks the remote image. The X MP4 plays, and so does an `.opus` track.
  - Process death mid-download (`kill -9` at 50%): WorkManager restarted the job. It resumed from the part file and produced a 1080p VP9+Opus WebM (634 s) that decodes fully.
  - Pause held the byte count for 10 s. Resume continued from 14.4%. Cancel deleted the work directory.
  - Downloading the same video twice gives `name (1).webm`.
  - Fixes from these runs: the HTML/Markdown sandbox blocked its own document; retries counted restarts instead of failures; subtitle names did not follow the deduplicated media name; the UI refreshed even when nothing had changed.
  - Not tested: reboot recovery and network-loss retry.
- 2026-12-14T23:32Z: **scope change from the user.** Port yt-dlp logic into the Rust core and cover as many sites as possible. Android and the desktop GUI are paused.
  - Utility functions are checked against yt-dlp with rust-anything (record → port → diff). Extractors are checked live by a separate tester agent (Gemini 4 Hydrogen), which the user explicitly asked for.
  - yt-dlp, the oracle harness and the rust-anything bridge crates live in `~/.cache/download-dev/`. They are development-only, outside the repo and the build. `cargo test` never needs Python.
  - Resource limits: one cargo build at a time, 3 jobs, `nice`. The tester never runs cargo; it uses copied binaries.
- 2026-12-15T00:40Z: `ytdlp-utils` crate (no network, no Python at build or test time). The ports and their differential checks against yt-dlp 2026.12.12:

  | Commit | Helpers | Recorded cases | Held-out inputs (fresh + perturbed) |
  |---|---|---|---|
  | 99fac02 | `parse_duration` | 265/265 | 19 + 50 |
  | 7f398f3 | `determine_ext`, `mimetype2ext`, `parse_codecs`, `parse_resolution`, `str_to_int`, `parse_count`/`parse_filesize`/`parse_bitrate` | 1821/1821 | 155 + 400 |
  | b3fe7fa | `unescape_html` (full HTML5 entity table), `clean_html`, `url_or_none`, `js_to_json` (with a Python-compatible `json` module) | 1044/1044 | 124 + 200 |

  - Each rust-anything gate passes every check except `size`. That check is not meaningful here because the bridge is a one-line shim over the crate.
  - Known limits: lone UTF-16 surrogates (`&#xD800;`) stay literal; integers in the number parsers are bounded to i64.
  - Tester round 1 (live extractor checks against binary 99fac02) is still running.
  - Next: use these helpers in the engine (generic extractor, meta/JSON-LD), then DASH, then more site extractors.
- 2026-12-15T06:00Z: helpers wired into the engine, five new extractors, and the tester's round-1 findings fixed.
  - **Tester round 1** (binary 99fac02, Gemini 4 Hydrogen): 63 live comparisons against yt-dlp. 18 pass, 17 partial, 13 fail on our side, 15 fail for both tools.
    - Real download and decode passed for YouTube, X and Bluesky. Dailymotion fails with HTTP 403; Vimeo fails because its HLS is encrypted.
    - Report: `~/.cache/download-dev/reports/round-1/summary.md`.
  - Commits:
    - e6f4b9b: the generic extractor uses `unescape_html`/`clean_html` and reads JSON-LD.
    - cb52c9a: Internet Archive, Bandcamp, Imgur and PeerTube extractors.
    - 903ca0d: SoundCloud.
    - 9f90856: round-1 fixes for YouTube (Shorts playlists, embedded playlists, escaped `&amp;`, youtubekids) and Bluesky (quoted videos, `at://` links, original upload, captions).
  - Live CLI downloads checked with ffprobe:

    | Site | Result |
    |---|---|
    | archive.org | Theora/Vorbis, 2086 s |
    | Bandcamp | MP3, 261 s |
    | Imgur | H.264 MP4 |
    | PeerTube | H.264+AAC 360p, with captions |
    | SoundCloud | AAC, 143 s |
    | Bluesky quoted post | H.264 1080p, with English captions |

  - Not fixed yet:
    - X: broadcasts, long-form video, multi-video posts and captions.
    - Vimeo: channel URLs.
    - Dailymotion: the CDN answers 403.
    - SoundCloud: legacy private-link tracks answer 401.
    - YouTube: bare video IDs.
  - **Tester round 2** started on binary 9f90856.
- 2026-12-15T08:40Z: round-2 findings fixed; tester round 3 running on binary 11f2dc2.
  - **Tester round 2** (binary 9f90856): 88 live comparisons. 31 pass, 37 partial, 11 fail on our side, 9 fail for both tools. All 6 downloads decoded.
    - Report: `~/.cache/download-dev/reports/round-2/summary.md`.
  - Commits:
    - decf01a, SoundCloud:
      - Private-link tracks: the stream URL already carries `?secret_token=`, and appending a second `?` caused the 404 or 401.
      - `api.soundcloud.com/{tracks,playlists,users}/ID` links are now handled.
      - Artist root pages list uploads and reposts. The /tracks, /albums, /sets, /reposts, /likes and /spotlight tabs use yt-dlp's api-v2 endpoints.
    - 11f2dc2, generic extractor:
      - RSS, podcast, Atom and XSPF feeds become playlists.
      - The browser user agent is now Chrome 156; media.w3.org rejects Chrome 140 with 403.
    - 11f2dc2, other sites:
      - PeerTube: `/api/v1/videos/<id>` paths and the `peertube:host:id` shorthand.
      - Imgur: `/r/` and `/topic/` links.
      - archive.org: duration of the original file, including `.shn`.
      - Bandcamp: album ids are the URL slug.
      - Bluesky: titles use yt-dlp's format.
      - YouTube: the empty-playlist error quotes YouTube's hidden-videos notice.
  - Verified live:
    - SoundCloud private track: MP3, 9.9 s, decodes.
    - All SoundCloud URL forms and tabs probe with entries.
    - Feeds: 50, 1 and 12 entries.
    - PeerTube API path and archive.org `.shn` duration (338 s) match yt-dlp.
  - Intentional differences from yt-dlp:
    - A watch or embed link with `list=` returns the video.
    - A single-item Imgur album returns the media item.
    - An HLS master is one format; the variant is picked at download.
  - Not done yet:
    - DASH (`.mpd`) support.
    - X: broadcasts, long-form video, multi-video posts and captions.
    - Vimeo: channel URLs and encrypted HLS.
    - Dailymotion: the CDN answers 403.
    - YouTube: bare video IDs.
    - PeerTube captions: we fetch every track the author published (34 on FramaTube), while yt-dlp returns none. This policy needs the user's decision.
- 2026-12-15T10:05Z (15:35 IST): round-4 fixes committed (`c29eab1`, `8c58e69`, `0e53729`), 103 engine tests, pinned binary `~/.cache/download-dev/bin/download-0e53729-release`. The user asked for a status answer and got it; a scheduled continuation resumed the authorised work (engine only; the Android app stays paused).
  - Next, in order: ZDF items cross-published from ARD; Wistia playlists and captions; URL-form gaps (Bilibili `/festival/`, Dropbox `/e/scl/fi/`, Vidyard `/type/standalone`, Rutube `/play/embed/<n>`, Dailymotion `/swf/`, Vimeo `moogaloop.swf`); captions for JW Player, Vidyard, ZDF and TED; Pinterest heights; OK.ru external-player handoff. Then tester round 5 on the result, then a repeated benchmark (round 2) with the network otherwise idle.
  - Waiting on the user, current behaviour kept: an empty YouTube playlist is an error; PeerTube downloads every published caption track.
- 2026-12-15T11:00Z (16:30 IST): the user asked to continue with system and network optimisation as the priority, small tasks on Gemini 4 Hydrogen and Haiku agents, run in parallel.
  - Agents (in parallel, each in its own worktree, none compiling; the main session reviewed, built and verified every patch):
    - Gemini 4 Hydrogen, tester round 5 on `ed25850`: 141 live probes, 69 pass, 39 partial, 4 ours-only failures on real user links (13 in round 4), 26 fail for both; link forms recognised 81/96 (77% → 84%; 88% without yt-dlp's internal pseudo-URLs); no regressions across the 237 round-4 rows; `--jobs` outputs byte-identical. Report: `~/.cache/download-dev/reports/round-5/summary.md`.
    - Gemini 4 Hydrogen, Pinterest heights: Pinterest's API reports 1138 for every MP4 rendition (the real files are 960 and 1138); not an engine bug. A unit test was added.
    - Haiku 5.5, OK.ru external players: the sample hands off to Coub; the engine now follows such videos to the hosting site's extractor (`b345688`).
    - Haiku 5.5, TED captions: subtitle renditions from the HLS master, segmented WebVTT joined into one file (absolute cue times, duplicate boundary cues dropped). 16 languages; the English file has 225 cues and ends at 11:16 of a 680 s talk (`b345688`).
  - Network and system changes:
    - `62c5e73`: `Http::open` remembers where a media URL redirected and goes straight there next time (5 min). archive.org's redirect costs about 0.3 s per request even on a pooled connection. Dropbox targets are single-use (403 on reuse), so a refused target turns the memo off for that URL. Local-server test.
    - `0b061d0`: a download of unknown size reads the total from its first part's response instead of a separate 1-byte probe: one request for a one-part file, one round trip earlier for larger ones. Local-server test counts the requests.
    - `a25c8db`: `DL_TRACE=1` lists each request on stderr.
  - Measured, no change needed: connections are pooled (a YouTube download opens 3, an NRK HLS download 9); extraction takes 2 requests on YouTube and Reddit, 1 on Bilibili; SoundCloud's client id is already cached per process; idle CLI start is 12 MB RSS.
  - Not measurable on this network: the line carries about 2.4 MB/s on one connection and 2.6 MB/s on four, so part size and worker count cannot show a throughput difference here. Redirect-memo and probe timings stayed inside the noise while the tester shared the line; their effect is shown by request counts, not wall time.
- 2026-12-15T13:20Z (18:50 IST), block-1 checkpoint. Excluded waits: 04:40:15Z–08:00:04Z and 11:15:03Z–13:01:22Z (usage limits). Final boundary 18:19:42Z, shifted only by further documented waits.
  - The user asked (16:33 IST) about geo-blocks (use ProtonVPN), live streams, more optimisation, the low site count, and whether more extractors make the app bigger.
  - Done and verified live:
    - `5bf5aca` live HLS recording. The recorder starts 3 segments behind the live edge, reloads at the target duration (RFC 8216 §6.3.4), and ends on `#EXT-X-ENDLIST`, a stalled playlist or Ctrl-C. Ctrl-C keeps the recording; a second Ctrl-C quits. Twitch's stitched ads are skipped. Recorded: Twitch 30 s (MP4), Kick 24 s (480p), Rumble 26 s.
    - YouTube live is implemented through the `VISIONOS` HLS manifest. At 16:40 IST the manifest and segments downloaded without a PO token. From 18:30 IST YouTube answered `LOGIN_REQUIRED` for live videos from this IP (VODs still work), so the end-to-end recording is unverified.
    - HLS memory. Segment buffers are sized from `Content-Length`, and buffered segments are capped at 24 MB. Kick clip peak RSS without ffmpeg: 42–48 MB, against 48–66 MB on `a25c8db`, at the same speed.
    - `1289c13` benchmark round 2 (`docs/BENCHMARK.md`): downloads 1.0–1.9× faster on matched files, extraction 1.9–5.3× faster. The engine completed every run; yt-dlp failed the YouTube 1080p playlist (sign-in request) and Reddit.
    - New extractors, drafted by Hydrogen and Haiku agents and reviewed, built and verified in the main session:
      - `8a1539c` Brightcove (HLS download; found in generic pages), Spreaker (episode, plus a 143-episode show), Streamable (unverified: unreachable from this ISP).
      - `4be4210` Rumble: MP4, HLS and live. Its Cloudflare refuses a browser User-Agent from our TLS client 4 times in 5, and accepts an honest tool User-Agent.
      - `4be4210` Kaltura: 360p MP4 of 38 MB, plus English TTML. Kaltura's sizes are rounded kilobytes, which broke ranged parts, so the size is now learned from the first response.
    - `e4dbc98` files from feeds and playlists are named after the entry title, not `default.mp3`.
  - Dropped after review:
    - Newgrounds: NG Guard bot wall, not bypassed.
    - The feed module: duplicates the existing generic RSS/Atom support, which already lists NPR's 355 episodes.
    - Wikimedia Commons: the API works, but `upload.wikimedia.org` answers 429 to this client. The draft is parked at `/tmp/claude-1000/swarm-r6/wikimedia.rs.parked`.
  - Size: in a symbol build, extractor code is 533 KB for about 56 extractors (about 9.5 KB each), out of a 6.37 MB binary. Dependencies and std (TLS, regex, HTTP, JSON) are 4.2 MB.
  - Blocked: ProtonVPN's saved session expired (401). The secret prompt for re-sign-in got no answer, so TikTok, Streamable and YouTube-live checks from outside India are still pending.
  - Plan for block 2:
    - Re-sign into the VPN when the user is present.
    - Fix the Android/engine `pause` of a live job (a resume restarts the recording).
    - Add more extractors with agents.
    - Cache YouTube visitor data and the SoundCloud client id across runs.
- 2026-12-15T13:20Z onward, block 2 (engine only):
  - `5df89ac`: YouTube visitor data and SoundCloud's client id are kept between runs in `<data>/session-cache.json` (atomic write, expiry per key). A second YouTube run needs 1 request and 0.32 s, down from 2 requests and 0.98 s. A second SoundCloud run needs 3 requests and 0.95 s, down from 5 and 1.51 s.
  - `43dcd4b`: the CLI said "#1 Running" for a failed attempt that another worker had already retried; it now says "will retry".
  - New extractors, drafted by Hydrogen and Haiku agents; each was reviewed, built and verified live in the main session:
    - `2d37ff8` Steam store trailers. CS2 (730) lists 4 trailers; Portal (400) downloaded as H.264 394p + AAC, 142 s.
    - `fe0e6c3` Pixeldrain files and lists. `pixeldrain.net/u/VFjemoqC` downloaded (1.8 MB). `pixeldrain.com` does not answer from this ISP; the link is not rewritten to `.net` automatically.
    - `4dd2b8a` Bilibili live rooms. Extraction works. Recording is unverified because the bilivideo.com CDN times out from this network.
    - `bfac036` MediaFire files and folders. Both downloaded exactly (233,373 bytes).
    - `9123b23` OneDrive / SharePoint share links. A public SharePoint business video downloaded exactly (10,644,750 bytes, 6.3 s, 14 MB RSS). Personal `1drv.ms` links are unverified: no working public link was found.
  - `9123b23`: the shared HTTP client now sends cookies set during a redirect chain to later hops on the same host, as browsers do. SharePoint sets its guest cookie on the first 302; without it the chain ended at the sign-in page. Local-server test. The guest cookie is stored in the job's saved headers in local state, not in Git; it is an anonymous share session, not a credential.
  - Engine tests: 157.
  - Still open:
    - VPN checks for TikTok, Streamable, YouTube live and Bilibili live recording. ProtonVPN needs a fresh sign-in.
    - YouTube live has answered `LOGIN_REQUIRED` from this IP since about 18:30 IST.
    - Pausing a live job and resuming it now continues the same file (`e7a0614`, unit test only; the time between pause and resume is a gap in the recording).
    - Live streams with a separate audio track cannot be recorded.
    - DASH is not supported.
  - `94caa2d`: cookies set on a redirect hop no longer travel past a change of host, either in the next request or in the returned page cookies. Local-server test (127.0.0.1 → localhost).
  - 13:55Z: extractor round 7 dispatched in parallel, one draft per agent, no builds in agents:
    - Gemini 4 Hydrogen: Giphy, Tenor, Vocaroo.
    - Haiku 5.5: Audius, ARTE, Substack.
    - Every site was checked as reachable from this network first. Trovo and DLive do not answer here, and iVoox returns 451, so they were not drafted.
  - Round 7 results (all built, tested and downloaded live in the main session):
    - `f340088` Vocaroo: MP3 exact, 158,405 bytes.
    - `af1dc77` Audius: track exact, 10,111,865 bytes; a 62-track playlist and an artist page listed.
    - `af1dc77` Substack: 69-minute podcast MP3 and a 29-minute 1080p HLS video (1.15 GB in 376 s, 71 MB RSS).
    - `eebda15` Giphy (GIF as MP4, a clip with audio), Tenor, and ARTE (43-minute episode, H.264 1080p + French audio, 773 MB in 222 s, 74 MB RSS, no failed requests).
    - Review fix: Tenor took its duration from the looped rendition (4.5 s instead of 1.5 s).
    - Unverified: gated Audius tracks, paid Substack posts, ARTE's region-restriction message.
  - `337d972`: at equal height the HLS picker prefers H.264 over HEVC, AV1, VP9 and Dolby Vision. ARTE's 1080p HEVC variant had the higher bandwidth and was picked, while the format said `avc1` and the compat preset expects H.264. Unit test.
  - `--sites`: 67 entries. Engine tests: 178.
  - Round 8 (dispatched 14:25Z; Haiku 5.5 drafted JioSaavn, ShareChat/Moj and MX Player; Hydrogen drafted Jamendo, Audioboom and Picarto):
    - `280579d` Jamendo, written in the main session after the agent stopped. The site API needs the web player's SHA-1 request signature, and SHA-1 comes from `aws-lc-rs`, which is already linked. A track's FLAC downloaded exact (12,128,898 bytes) and an album listed 12 named tracks.
    - `5d63a76` JioSaavn: one song downloaded at 320 kbps AAC. The stream URL comes from JioSaavn's own auth-token endpoint, with no client-side decryption.
    - `5d63a76` ShareChat / Moj: a 960p ShareChat MP4 and a 746p Moj MP4. An image post fails at once with a permanent "no video" error.
    - `5d63a76` Picarto: a live 1080p60 channel was recorded for 40 s and finalised on Ctrl-C. A VOD (2.4 h) was sampled for 25 s: 104 segments downloaded with no errors, and its playlist ends with `#EXT-X-ENDLIST`.
    - `a866b4b` Audioboom: a 28-minute episode MP3, and channel lists of 33 and 206 episodes from their RSS feeds.
    - Dropped: MX Player. Every www.mxplayer.in page now redirects (301) to Prime Video, and only a leftover API answers.
    - Unverified: JioSaavn playlists past 50 songs, JioSaavn Pro and region-locked songs, ShareChat `/post/` videos, Picarto private channels, Audioboom locked episodes.
  - `--sites`: 72 entries. Engine tests: 190.
  - 14:47:50Z–18:16:01Z: excluded wait. This session and the Haiku agents hit the 5-hour usage limit, which reset at 23:30 IST. The final boundary shifts by the same amount, from 18:19:42Z to about 21:48Z.
  - `0f34142`: Icecast/Shoutcast radio streams (HTTP 200, `icy-*` headers, no length). Ctrl-C or pause used to cancel such a stream, and the next start truncated it. Stopping now keeps the recording and a resume appends to it. Local-server test; SomaFM recorded live (128 kbps MP3).
  - Round 9 (dispatched 14:45Z):
    - `0f573ae` Radio Garden, written in the main session: a station recorded for 24 s and kept on Ctrl-C.
    - `0f573ae` Deutsche Welle (Hydrogen): a 1080p video, a 28-minute podcast MP3, and the English live channel (42 s at 1080p).
    - `0f573ae` hearthis.at (Hydrogen): the original WAV exact (12,399,856 bytes) and a 6-track set.
    - NHK World, TwitCasting and CBS News (Haiku) failed on the usage limit before drafting anything. They are not added.
  - `--sites`: 75 entries. Engine tests: 205.
  - 18:20Z: the user asked to wrap up and wait for their go-ahead. Next on their go-ahead: a separate thread with an "Astra 6.3" design advisor, building dark, minimal screens for the extension, iOS and extensions. This lifts the earlier UI pause for that work only.
    - Also on the go-ahead: Codex agents edit the Figma file `E9Apy8toWjNZJFDBmxCbDT` ("coding", node 0-1).

## Request of 2026-12-16 02:49 IST (21:19Z on 12-15): frontend thread, backend completion

- The user's words: "remember astra 6.3 in a different thread named Frontend with advisor for design and small Sol or Terra codex agents doing the editing and also use impeccable and other taste skills for this, here complete the backend that you were doing optimizing the heck out of it and covering most bases."
- The Frontend thread is open: Codex GPT-6.3 Astra, worktree branch `frontend`. It also edits the Figma file. This main thread does the Rust backend only.
- Backend plan, in order:
  1. Retry classification: retry only transient failures.
  2. Measure HLS memory without ffmpeg.
  3. Generic HLS subtitles.
  4. Static DASH.
  5. Live HLS with separate audio.
  6. Re-dispatch NHK World, TwitCasting and CBS News, then tester round 6.
  7. Benchmark round 3.

### Progress (2026-12-16)

1. Retry classification: done in `981947b`. An expired Vocaroo link now fails after 1 attempt in 726 ms, where it took 3 attempts before.
2. HLS memory: done in `4589893`. The test was DW's 8-minute 1080p HLS (52 segments, 411 MB), engine only (`--no-ffmpeg`), and the output hash is unchanged.
   - Peak RSS went from 96–97 MB to 73 MB.
   - Live heap went from 81 MB to 53 MB, measured with a temporary counting allocator that was not committed.
   - Cause: the window was sized from the average segment so far. DW's first segments are about 2 MB and later ones about 10 MB, so up to 8 large segments were in flight at once.
   - Fix: each segment reserves its Content-Length against `HLS_WINDOW_BYTES`, and the segment written next never waits. Buffers come from a pool only after admission, and use `reserve_exact`.
   - Without the pool, RSS was 114 MB, because glibc's per-thread arenas keep freed buffers.
   - New test: segments bigger than half the window download in order. It fails, with a stall, when the exemption is removed.
3. Generic HLS subtitles: done. `hls()` returns the master's subtitle renditions, and the engine saves them when the extractor listed none.
   - Verified on an ARTE 43-minute episode: six WebVTT sidecars (fr, de, en, es, pl, it), each with 530–778 cues ending near 42:40, against a runtime of 43:08.
   - `small()` now recognises a playlist by its `#EXTM3U` body. The HLS spec makes every SUBTITLES URI a playlist, whatever its name.
   - Unverified: segmented WebVTT with relative cue times (`X-TIMESTAMP-MAP`), which the merge still ignores.
   - Forced tracks sort after full ones, so the one-per-language pick gets the full track.
   - Live subtitle playlists are refused rather than saved partially. NHK live: the recording is kept and no subtitle file is written.
4. Static DASH: done. `dash.rs` gained a small XML tree parser, with no new dependency. Templated and listed representations become `Protocol::Dash` formats, downloaded through the HLS segment workers via a built `MediaPlaylist`, so they get the byte window, buffer pool, resume and retries. Direct `.mpd` links work through the generic extractor.
   - Verified on the public test vectors from the dash.js reference player list:
     - Qualcomm `$Time$` SegmentTimeline: 720p plus AAC, 654 s.
     - Akamai bbb `$Number$`: 2160p plus AAC, 635 s.
     - axprod single files: 1080p plus AAC, 734 s.
     - nomor two-period manifest: refused.
   - Refused: live (`type="dynamic"`) manifests, multi-period manifests, and all-DRM manifests. Protected representations are skipped.
   - Video and audio now download in parallel (`alongside`, as HTTPS pairs do). Qualcomm vector: same output size (312,328,708 bytes), 123 s against 237 s sequential, with the network shared with tester round 6, so indicative only.
   - Not done: segmented DASH subtitles are not saved.
5. Live HLS with a separate audio track: done in `7d56d01`. Video and audio share one start sequence, and `alongside()` keeps a stopped live pair.
   - NHK live, 45 s: both tracks were fetched at sequences 1465842–1465850. The output is H.264 720p plus AAC, 54.054 s and 54.059 s.
   - Known limit: pausing and resuming such a pair can drift by the difference in where each track stopped.
6. NHK WORLD-JAPAN, CBS News and TwitCasting: integrated in `9663b4b`, verified live:
   - NHK: a 28-minute episode at 720p, the top variant.
   - CBS: 275 s at 1080p with English WebVTT, and 52 s of the 24/7 live stream.
   - TwitCasting: a 20-minute movie at 396p.
- Disk: `/tmp` is a RAM-backed tmpfs (6.8 GB). The ARTE check filled the quota when it reached mux. Verified media in scratch is now deleted after each check.

### Tester round 6 (2026-12-16)

- Linux CLI `d33fee9` compared with `ed25850`. None of the three apparent regressions reproduced as a difference between builds. OK.ru and Pinterest passed on retry. Snapchat returned 403 on both. This run predates parallel DASH audio in `74d5569`.
- Of 138 real links, 68 matched the reference, 38 were partial, 4 failed only in our engine and 28 failed in both. Routing matched 82 of 92 real URL forms. These are probe results, not a download success rate.
- The tester reported 20 complete, decodable downloads from 22 checks. The long Picarto VOD was only sampled. Personal OneDrive was untested. The seven-file parallel batch matched byte for byte. Nine Opus playlist files differed at the container level.
- DW 1080p HLS without ffmpeg peaked at 75,308 KiB (73.54 MiB) when measured directly. No real-device measurements.
- Moj `3881241022` exposed a filename bug. After the 150-character cutoff, the Hindi and emoji filename was still 279 bytes including the extension. Shared filename sanitization now also limits stems to 220 UTF-8 bytes on a character boundary, leaving 35 bytes for ordinary extensions, duplicate counters and subtitle tags. The regression test writes a duplicate and a Hindi subtitle to disk.
- After the fix, the Linux debug CLI saved that Moj link with a 223-byte filename. The 2,840,898-byte MP4 contained H.264 and AAC and passed full ffmpeg decoding. All 237 Rust workspace tests passed. Android debug assembly succeeded for arm64-v8a and x86_64. The Android unit-test task had no sources.

### Backend integration for tester round 7 (2026-12-16, IST)

- The starting point at 12:30 was `ec6a3c8`. It included C1–C3, S1–S2 and batches E1, E2 and E5. These brought HTTP and manifest limits, output validation, audio extraction, Android track handling, WebVTT timing, single-file DASH text, storage preflight, an append-only job log and JNI change feed. Android folder providers without rename support still need a non-atomic copy fallback. Segmented DASH captions remain open.
- Integrated the remaining five Hydrogen batches starting at 13:29. The release CLI lists 113 entries, up from 92. These are coverage descriptions, some for multiple URL forms or partial features. The agent reports document at least one live example for 19 of the 21 additions. TVer playback in Japan and PBS playback in the US remain unverified. The VPN stayed off.
  - `8550ef6` — Simplecast, Acast, Art19, Omny.fm.
  - `f54b8f6` — BandLab, Freesound previews, Genius video, Mixlr, TuneIn, iHeartRadio podcasts.
  - `6cf2908` — ESPN, FIFA+, MLB.
  - `43207f0` — SOOP, Aparat, TVer.
  - `a400886` — Wikimedia Commons, media.ccc.de, InfoQ, Zoom, PBS. The Wikimedia tests hit HTTP 429 on larger transfers.
  - Audiomack and Weverse stayed out of main because their drafts embedded third-party signing secrets. No replacement credentials were added.
- The T1 lead hit a provider limit after committing the transfer changes. The reported retry time was 17:36. Integrated its saved work in `516cd54` and `b7e6cb8`. Progressive transfers share a four-request cap per original host, validate range resumes and can refresh an expired URL once. Segmented transfers share a memory pool and spill large out-of-order segments. Encrypted segments, live capture and external tools can exceed the pool. See the [V1 measurements and limitations](V1-PLAN.md).
- `0b7432e` corrected ABC News duration when a 180-second feed value disagrees with a complete HLS playlist. `29b8e89` reused regular expressions and fixed podcast artwork taking precedence over media. `28258f9` fixed a reproduced case of zero-filled output after a missing partial file. Recovery now checks the segment count and available bytes. Those checks cannot detect different media of identical length.
- Linux release CLI pinned at `28258f9` (17:44 commit). Rust workspace tests passed 419 checks with the manual job-store timing test ignored. Clippy completed with 46 engine warnings. The benchmark harness in `eca8394` isolates probe data, ignores local yt-dlp configuration and excludes empty output and mismatched file counts from timing comparisons.
- The pinned CLI saved ABC News `20411932` at 360p with H.264 and AAC (229,350,976 bytes, 1096.13 s) and an Art19 MP3 (8,819,424 bytes, 527.44 s). Both passed a full FFmpeg decode. Test media was removed.
- At 17:53, Android debug assembly succeeded for `dev.download.app` 0.2.0 (2), engine `28258f9`. The APK is 24,252,500 bytes, SHA-256 `5941cadac49692e5475644fc021bcda07bf4121b698f430363b02b436f88e3b8`. Verified debug v2 signature, ZIP alignment and 16 KiB ELF LOAD alignment on both arm64-v8a and x86_64 JNI libraries. Android unit tests had no sources. No device was connected. Device installation, background recovery, provider behavior, muxing and resource use remain unverified.
- One Hydrogen High tester ran round 7 against the pinned CLI, followed by benchmark round 3, with isolated data and the VPN off.

### Tester round 7 and follow-up (2026-12-16, IST)

- The same 237 tests ran on `28258f9`. Of 138 live HTTP(S) URLs, 70 matched the reference, 37 were partial, 4 failed only in our CLI and 27 failed in both. Three additional pseudo-URLs failed locally. The sole downgrade, an NRK timeout, cleared on two side-by-side retries with both binaries. No reproducible regression was found. The other three local failures were an unsupported Odysee livestream, an empty YouTube playlist and a Vimeo player refusal.
- The routing harness counted 82 of 96 cases as routed. Only 43 returned the expected extractor directly. It inferred another 39 from site or network errors. Eight URL variants were unsupported and six inputs were rejected, including four pseudo-URLs and a bare YouTube ID. This is a routing heuristic, not a measure of playable media.
- Nineteen of the 21 new sites returned media metadata. TVer and PBS remained region-limited. Seven sample files decoded fully, including an MLB video with English captions. The Commons file had no caption sidecars on the tester's run.
- [Round 3 measurements](BENCHMARK.md) show lower median times on seven of eight matched downloads. The YouTube playlist failed two of three times with HTTP 403 on two items each. A separate one-worker run succeeded for all ten. The engine still treats an immediate refusal as a failure and only refreshes a link after transfer has started. No evidence establishes that the refusals were caused by concurrency or expiration.
- During follow-up at 19:09–19:15, the original CLI saved two of the three advertised Commons tracks. All three were accessible separately. In `e766353`, caption requests to Commons identify the application and temporary HTTP 429/503 failures get one retry. The patched debug CLI saved German, British English and Dutch VTT files with 11, 9 and 11 cues. A local HLS test with one missing track kept the MP4 and the German subtitle, printed a warning for English and preserved `missing_subtitles` after restart. The job field is available over JNI. Android UI presentation is pending.
- The patched Rust workspace passed 421 tests. The manual store timing test remained ignored. The full comparison used `28258f9` and predates the caption patch.
- At 19:18, the `e766353` Linux release CLI also saved all three Commons captions with the same cue counts and the video passed a full decode. Clippy completed with 46 engine warnings, unchanged in count. Android debug assembly succeeded for version 0.2.0 (2), 24,248,764 bytes, SHA-256 `7d407acdeb6899f1b95c3ed2318a913925e43068b94ae7d5a07beb712443132a`. Verified the debug v2 signature, ZIP alignment and 16 KiB ELF LOAD alignment for both ABIs. Android unit tests had no sources and there was no device run.
