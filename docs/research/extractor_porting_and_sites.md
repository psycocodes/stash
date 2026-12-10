# yt-dlp extractor internals, per-site mechanics, and porting strategies for an on-device Android downloader (state as of Dec 2026)

Method note: most facts below come from reading primary sources directly through the GitHub API on 2026-12-09/10: yt-dlp `master` source, release notes, `supportedsites.md`, NewPipe/NewPipeExtractor, cobalt, gallery-dl, and the youtubedl-android README. They also draw on two yt-dlp wiki pages (EJS, PO-Token-Guide) and the Google Play Device and Network Abuse policy page. Commit counts were made with the GitHub commits API (`?path=…&since=2025-12-01`) and cover roughly the last 12 months. Statements that come only from background knowledge are marked as inferences or gaps.

## 1. yt-dlp internals: InfoExtractor, info dict, format selection, GenericExtractor, extractor count, breakage frequency

### Takeaway
yt-dlp is a registry of about 1,730 URL-regex-matched `InfoExtractor` subclasses, each returning a normalized "info dict". The core (`YoutubeDL`) then does format sorting/selection, downloading (HTTP/HLS/DASH fragment downloaders) and ffmpeg post-processing. Only about 20 sites matter for most users, but those are the files with the most churn. The YouTube package alone got about 85 commits in the last 12 months, and yt-dlp shipped 14 releases in 2026.

### Cited Findings
- `yt_dlp/extractor/common.py` (4,202 lines) defines `class InfoExtractor`. Subclasses "should define `_VALID_URL` as a regexp or a Sequence of regexps, and re-define the `_real_extract()` and (optionally) `_real_initialize()` methods." Other class attributes: `_EMBED_REGEX` (a list searched in arbitrary webpages to find embeds; "Embed-only extractors can be defined by setting `_VALID_URL = False`"), `_WORKING` (False for broken IEs), `_NETRC_MACHINE` (login support), `_GEO_BYPASS`, and `IE_DESC`. It also holds shared helpers such as `_extract_m3u8_formats`, `_extract_mpd_formats`, `_search_json_ld` and `_get_cookies`. — [common.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/common.py)
- `yt_dlp/extractor/generic.py` is 1,299 lines. It is the fallback when no `_VALID_URL` matches. It has a `_extract_embeds(...)` method (line 982), extracts manifests directly with `_extract_mpd_formats_and_subtitles` and `_extract_m3u8_formats_and_subtitles` (lines 1053-1058), runs `_search_json_ld` and uses the JSON-LD `url` (lines 1107-1118), and reads `twitter:player:stream`/`twitter:player` meta tags (lines 1177-1181). Embed scanning uses each IE's `_EMBED_REGEX`, per the common.py doc. — [generic.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/generic.py), [common.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/common.py)
- `supportedsites.md` lists 1,733 extractor entries. 135 are marked "(**Currently broken**)" and 228 carry a "netrc machine", meaning they support login. The file warns: "Not all sites listed here are guaranteed to work… The only reliable way to check if a site is supported is to try it." — [supportedsites.md](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- The `yt_dlp/extractor/` directory holds 942 entries (files and packages). Many files define several IEs (for example, BiliBili has about 20 IE classes). — [GitHub API listing](https://github.com/yt-dlp/yt-dlp/tree/master/yt_dlp/extractor)
- Some of the listed extractors for top sites are themselves broken: `instagram:user` "(Currently broken)"; `tiktok:effect`, `tiktok:sound` and `tiktok:tag` "(Currently broken)". — [supportedsites.md](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- Issue frequency, counted as yt-dlp issues created since 2025-12-01 with the site name in the title (GitHub search, 2026-12-09):

  | Site | Issues |
  | --- | --- |
  | youtube | **371** |
  | tiktok | 57 |
  | facebook | 36 |
  | instagram | 30 |
  | bilibili | 23 |
  | twitter | 19 (excludes "x"-titled issues) |
  | vimeo | 16 |
  | twitch | 14 |
  | soundcloud | 12 |
  | reddit | 10 |

  This is a title-match proxy that includes feature requests and duplicates. — [GitHub issue search](https://github.com/yt-dlp/yt-dlp/issues?q=is%3Aissue+created%3A%3E%3D2025-12-01+in%3Atitle+youtube)
- Release cadence: 14 releases tagged 2026.x as of 2026-12-09, including 2026.02.04, 02.21, 03.03, 03.13, 03.17, 06.09, 07.04, 08.19, 10.21, 10.26, 11.23 and 12.06 (latest, 2026-12-06). — [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases)
- Commits per file since 2025-12-01, counted on 2026-12-09:

  | Path | Commits |
  | --- | --- |
  | `extractor/youtube/` | **85** |
  | `common.py` | 21 |
  | `twitter.py` | 9 |
  | `facebook.py` | 8 |
  | `tiktok.py` | 7 |
  | `soundcloud.py` | 7 |
  | `instagram.py` | 5 |
  | `vimeo.py` | 5 |
  | `twitch.py` | 4 |
  | `dailymotion.py` | 4 |
  | `bilibili.py` | 3 |
  | `generic.py` | 3 |
  | `reddit.py` | 2 |
  | `tumblr.py` | 1 |
  | `pinterest.py` | 0 |
  | `bluesky.py` | 0 |

  — [GitHub commits API, yt-dlp](https://github.com/yt-dlp/yt-dlp/commits/master/yt_dlp/extractor/youtube)
- Repo health: about 214k stars, 2,741 open issues and PRs, last push 2026-12-08. — [yt-dlp repo](https://github.com/yt-dlp/yt-dlp)
- Extractor file sizes (lines) give a sense of porting effort:

  | File | Lines |
  | --- | --- |
  | `youtube/_video.py` | about 223 KB of source |
  | `youtube/_base.py` | about 59 KB |
  | bilibili | 2,670 |
  | vimeo | 2,298 |
  | twitter | 1,839 |
  | tiktok | 1,749 |
  | soundcloud | 1,360 |
  | twitch | 1,289 |
  | facebook | 1,231 |
  | instagram | 767 |
  | dailymotion | 650 |
  | tumblr | 574 |
  | reddit | 459 |
  | bluesky | 393 |
  | pinterest | 266 |

  — [yt-dlp extractor sources](https://github.com/yt-dlp/yt-dlp/tree/master/yt_dlp/extractor)
- Platform drift: 2026.10.26 raised the minimum required Python to 3.11. 2026.10.21 carried a security notice that old executables are vulnerable to MITM through the bundled `certifi`. 2026.07.04 fixed CVE-2026-55404 (command injection via `--write-link`). — [2026.10.26](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.26), [2026.10.21](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.21), [2026.07.04](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.07.04)

### Inferences
- The info dict is the portable contract. It holds `id`, `title`, `formats[]` (each with `url`, `protocol` such as https/m3u8_native/http_dash_segments, `vcodec`/`acodec`, `height`, `tbr`, `http_headers`, `fragments`), `subtitles` and `thumbnails`. A native port that emits the same shape can reuse one format sorter and one downloader/muxer layer across all sites. This mirrors how yt-dlp separates extraction from download. The field names come from background knowledge of the common.py docstring, which was not re-read line by line here.
- Breakage is concentrated. YouTube needs roughly weekly attention (85 commits a year). Instagram, TikTok, X, Facebook and SoundCloud each need a fix every 1 to 2 months. Reddit, Bluesky, Pinterest and Tumblr are nearly static. A native rewrite therefore pays off for stable, simple sites and is costly for YouTube.
- The long tail, about 1,700 extractors, is what makes embedding yt-dlp attractive. No native port will cover it.

### Gaps
- I did not compute a per-site "time-to-fix after breakage" (issue open to close) metric. Commit counts are a proxy only.
- I found no authoritative popularity ranking of which extractors users actually hit. yt-dlp does no telemetry.

## 2. YouTube in late 2025–2026: InnerTube clients, sig/n challenges, EJS, PO tokens, SABR, NewPipe

### Takeaway
YouTube is now a moving target on four axes:
- **JS challenges** (signature and `n`). Since 2025.11.12 these require a real JS runtime (EJS). The default is Deno ≥ 2.3.0; QuickJS is also supported.
- **PO tokens.** These are BotGuard attestation tokens required for GVS (stream) requests on web-family clients. NewPipe stopped using Android/iOS clients in 2026 because their DroidGuard/iOSGuard tokens cannot be generated.
- **SABR-only streaming** on `web`.
- **Client churn.** In 2026, yt-dlp's defaults moved from `android_vr` to `tv_samsung` plus `visionos`.

A small on-device app either embeds a JS engine plus WebView BotGuard (NewPipe's route) or accepts frequent breakage.

### Cited Findings
- **InnerTube clients defined in yt-dlp** (`INNERTUBE_CLIENTS` in `_base.py`): `web`, `web_safari`, `web_embedded`, `web_music`, `web_creator`, `android` (clientName `ANDROID`, clientVersion `21.26.364`, UA `com.google.android.youtube/21.26.364 (Linux; U; Android 11) gzip`), `android_vr` (`ANDROID_VR` 1.65.10), `ios`, `ios_producer` (`IOS_PRODUCER` 0.147.945), `visionos` (`VISIONOS` 1.02), `mweb` (`MWEB` 2.20260708.05.00), `tv` (`TVHTML5` 7.20260707.07.00), `tv_downgraded` and `tv_samsung` (`TVHTML5` 5.20260707), and `tv_simply` (`TVHTML5_SIMPLY` 1.0). — [_base.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_base.py)
- **Default client selection** in `_video.py`:
  - `_DEFAULT_CLIENTS = ('tv_samsung', 'visionos')`
  - `_DEFAULT_JSLESS_CLIENTS = ('visionos',)`
  - `_DEFAULT_AUTHED_CLIENTS = ('tv_downgraded', 'web')`
  - `_DEFAULT_PREMIUM_CLIENTS = ('tv_downgraded', 'web')`

  `_get_requested_clients` picks the JS-less set when no JS challenge provider is available. It warns "YouTube extraction without a JS runtime has been deprecated, and some formats may be missing." Clients without `SUPPORTS_COOKIES` are dropped when the user is authenticated. — [_video.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_video.py)
- **Client churn in 2026:**
  - 2026.03.13: "Fix `android_vr` player client".
  - 2026.08.19: "Remove `android_vr` from default clients" (#17461).
  - 2026.10.21: "Add `tv_samsung` client" (#17723) and "Set `tv_samsung` as a default client" (#17805).

  — [2026.03.13](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.03.13), [2026.08.19](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.08.19), [2026.10.21](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.21)
- Source comments on `android_vr`:
  - "Using a clientVersion>1.65 may return SABR streams only."
  - "Since 2026.07, intermittent/selective POT enforcement has been observed for non-HLS formats."
  - "Since 2026.08.17, ALL formats (including live HLS and itag 18) are 403'd with version 1.65.10."

  — [_base.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_base.py)
- **PO token policy in code.** `WEB_PO_TOKEN_POLICIES` marks a GVS PO token as `required=True` for HTTPS and DASH and `required=False` for HLS, `not_required_for_premium=True`. The Player token is not required. The Subs token is "In rollout, currently detected via experiment; Premium users DO require a PO Token for subtitles". The `android` client requires a GVS token unless a Player token is supplied (`not_required_with_player_token=True`). — [_base.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_base.py)
- **PO Token Guide.** A PO token is a "Proof of Origin" token. Without one, requests "may return HTTP Error 403, or result in your account or IP address being blocked." Tokens come from attestation providers: BotGuard (web), DroidGuard (Android) and iOSGuard (iOS), and are not cross-platform. Contexts are GVS, Player and Subs. Client table:
  - `web`: Subs and GVS; only SABR formats.
  - `web_safari`: GVS; provides HLS that currently doesn't need a GVS token.
  - `tv`: not required, but all formats are DRM'd without cookies, and SABR-only in some cases.
  - `web_embedded`: not required; embeddable videos only.
  - `android_vr`: not required; no "made for kids" videos.
  - `android` and `ios`: GVS or Player; no account cookies.

  Tokens are bound to the session (visitor ID or account session) or to the video ID; most web GVS/Player tokens are video-bound. They "may be valid" as little as 12 hours. Recommended providers are `bgutil-ytdlp-pot-provider` (Brainicism, maintained by a yt-dlp maintainer, built on LuanRT/BgUtils) and `yt-dlp-getpot-wpc` (coletdjnz, browser-based). — [PO Token Guide](https://github.com/yt-dlp/yt-dlp/wiki/PO-Token-Guide)
- **POT provider plugin framework.** Public APIs are `yt_dlp.extractor.youtube.pot.provider`, `.cache` and `.utils`. Provider class names must end in `PTP`. Built-in providers are `memory_cache` and `webpo_cachespec` only, with no built-in token minting. — [pot/README.md](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/pot/README.md)
- **Ecosystem activity:**
  - bgutil-ytdlp-pot-provider 2.0.0 (2026-09-08) → 2.0.2 (2026-10-07); about 936 stars.
  - LuanRT/BgUtils v4.0.3 (2026-08-04).
  - LuanRT/YouTube.js v18.3.0 (2026-10-23).

  — [bgutil releases](https://github.com/Brainicism/bgutil-ytdlp-pot-provider/releases), [BgUtils](https://github.com/LuanRT/BgUtils), [YouTube.js](https://github.com/LuanRT/YouTube.js)
- **EJS / JS runtime requirement.** 2025.11.12 "Important changes": "An external JavaScript runtime is now required for full YouTube support… (e.g. Deno)… to solve the JavaScript challenges presented by YouTube" (issue #15012). — [2025.11.12 release](https://github.com/yt-dlp/yt-dlp/releases/tag/2025.11.12)
- **EJS wiki details:**
  - EJS replaced the old in-Python JSInterp/PhantomJS approach for YouTube.
  - Runtimes: Deno (recommended and default, min 2.3.0, sandboxed permissions, can fetch EJS from npm); Node (min 22, opt-in via `--js-runtimes node`); Bun (deprecated, 1.2.11–1.3.14); QuickJS ≥ 2023-12-9 or any QuickJS-NG (`--js-runtimes quickjs`).
  - QuickJS before 2025-4-26 or QuickJS-NG before 0.12.0 "are missing optimizations which can lead to execution times of several minutes". QuickJS uses temp files, which carries a TOCTOU caveat.
  - Solver scripts live in the companion `yt-dlp-ejs` package. They are bundled in official executables, installed via `pip install -U "yt-dlp[default]"`, or downloaded with `--remote-components ejs:npm` or `ejs:github`.

  — [EJS wiki](https://github.com/yt-dlp/yt-dlp/wiki/EJS)
- **JSC provider plugin framework.** Public API `yt_dlp.extractor.youtube.jsc.provider` (`JsChallengeProvider`, `JsChallengeType.N`, …; classes end in `JCP`). Built-in providers: `bun.py`, `deno.py`, `ejs.py`, `node.py`, `quickjs.py`. — [jsc/README.md](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/jsc/README.md); [jsc/_builtin listing](https://github.com/yt-dlp/yt-dlp/tree/master/yt_dlp/extractor/youtube/jsc/_builtin)
- **EJS churn:**
  - yt-dlp-ejs releases: 0.5.0 (2026-02-21), 0.6.0 and 0.7.0 (2026-03-13), 0.8.0 (2026-03-17), 0.9.0 (2026-12-05).
  - 2026.06.09 raised minimums to Deno v2.3.0, Node v22 and up, plus a new Bun minimum.

  — [yt-dlp/ejs releases](https://github.com/yt-dlp/ejs/releases), [2026.06.09](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.06.09)
- **SABR.** When `signatureCipher` formats lack a URL, yt-dlp logs "Some {client} client https formats have been skipped as they are missing a URL… See https://github.com/yt-dlp/yt-dlp/issues/12482". For `web`/`web_safari` the reason given is "YouTube is forcing SABR streaming for this client". Otherwise the log says "YouTube may have enabled the SABR-only streaming experiment for your account / the current session". — [_video.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/_video.py), [issue #12482](https://github.com/yt-dlp/yt-dlp/issues/12482)
- **NewPipeExtractor (Java library):**
  - Services: `youtube`, `soundcloud`, `bandcamp`, `peertube`, `media_ccc`.
  - Dependencies: nanojson, jsoup, protobuf, and Mozilla Rhino (core and engine) for executing YouTube player JS.
  - About 89 commits to `services/youtube` since 2025-12-01 (comparable to yt-dlp's 85). Examples: 2026-10-20 "[YouTube] Update n-sig parsing", "[YouTube] Extract client version from service worker data", 2026-08-06 "[YouTube] Remove usage of ANDROID, IOS and WEB_EMBEDDED_PLAYER clients".

  — [NPE build.gradle.kts](https://github.com/TeamNewPipe/NewPipeExtractor/blob/dev/extractor/build.gradle.kts), [NPE services dir](https://github.com/TeamNewPipe/NewPipeExtractor/tree/dev/extractor/src/main/java/org/schabi/newpipe/extractor/services), [NPE commits](https://github.com/TeamNewPipe/NewPipeExtractor/commits/dev/extractor/src/main/java/org/schabi/newpipe/extractor/services/youtube)
- **NPE v0.27.0 (2026-11-07):** "Following methods are removed because poToken for ANDROID and IOS clients cannot be generated anymore". Removed: `forceFetchIosClient`, `InnertubeClientRequestInfo.ofAndroidClient`/`ofIosClient`/`ofWebEmbeddedPlayerClient`, `PoTokenProvider.getAndroidClientPoToken`/`getIosClientPoToken`/`getWebEmbedClientPoToken` (#1529). The release also moved to Java 17. v0.27.1 followed on 2026-11-10; v0.26.5 (2026-08-15) was a hotfix. — [NPE v0.27.0](https://github.com/TeamNewPipe/NewPipeExtractor/releases/tag/v0.27.0), [NPE releases](https://github.com/TeamNewPipe/NewPipeExtractor/releases)
- **NewPipe app PO token generation.** `PoTokenProviderImpl.kt` produces web-client PO tokens by running BotGuard in an Android **WebView** (`PoTokenWebView`). It fetches `visitorData` from InnerTube, generates a "streaming pot" bound to visitorData, recreates the generator on expiry, and handles "BadWebViewException" for broken system WebViews. — [PoTokenProviderImpl.kt](https://github.com/TeamNewPipe/NewPipe/blob/dev/app/src/main/java/org/schabi/newpipe/util/potoken/PoTokenProviderImpl.kt)
- NewPipe app releases: v0.29.1 (2026-08-15), v0.29.2 (2026-11-07), v0.29.3 (2026-11-10). Hotfixes arrive in pairs with extractor releases. — [NewPipe releases](https://github.com/TeamNewPipe/NewPipe/releases)

### Inferences
- The minimum viable on-device YouTube stack in Dec 2026 has three parts:
  1. An InnerTube client mimicking a TV/visionOS/web client, with versions that must be bumped.
  2. A JS engine to run YouTube's base.js n/sig challenge. On Android that means QuickJS-NG via JNI, Rhino (NewPipe), or a hidden WebView. Deno/Node are impractical on-device.
  3. A WebView-hosted BotGuard run for web PO tokens (NewPipe's pattern), since DroidGuard tokens for the `android` client are reportedly no longer generatable by third parties.
- SABR is the existential risk. If YouTube makes SABR mandatory for all clients, every downloader needs a SABR protocol implementation (protobuf-based UMP streaming). yt-dlp's warning text shows this is already forced for `web`.
- On-device has one advantage: requests come from a residential or mobile IP rather than a datacenter. That is why server-side services such as cobalt struggle more with YouTube than personal on-device apps do.

### Gaps
- Exact guest vs. logged-in rate limits (videos/hour) were not stated on the PO Token Guide page as fetched. I found no primary source in this pass.
- yt-dlp's `yt_dlp/downloader/` contains `__init__, bunnycdn, common, dash, external, f4m, fc2, fragment, hls, http, ism, mhtml, niconico, rtmp, soop, websocket, youtube_live_chat`. There is **no SABR downloader on master** as of 2026-12-09 ([downloader dir](https://github.com/yt-dlp/yt-dlp/tree/master/yt_dlp/downloader)). So SABR-only formats are skipped, not downloaded. I did not read issue #12482 in full for roadmap status.
- NewPipe breakage frequency in user-facing terms (days broken per year) was not measured.

## 3. Other key sites: mechanics, login/anti-bot, HLS/DASH/muxing

### Takeaway
Most non-YouTube sites are "fetch a JSON/GraphQL endpoint, read progressive MP4 or HLS/DASH URLs". The hard parts are app/guest tokens that rotate (X, TikTok, Instagram, SoundCloud `client_id`), login walls (Instagram increasingly, Reddit NSFW/quarantine, Facebook private content), and request signing (Bilibili WBI). Muxing separate audio and video is needed for Reddit, Facebook, Bilibili, Vimeo (DASH), Tumblr (DASH), and Twitch/Bluesky/Dailymotion/Pinterest HLS remuxes.

### Cited Findings (from grepping each yt-dlp extractor on master, 2026-12-10, unless noted)
- **Instagram** (`instagram.py`, 767 lines): uses the web app id `X-IG-App-ID: 936619743392459` against `_API_BASE_URL` (`/api/v1/media/…`), plus a GraphQL `doc_id` (`27130156389949648`). It detects login via an auth cookie and raises "Main webpage is locked behind the login page" in four places. It logs "Found Instagram account cookies" when cookies are present. `instagram:user` is marked "Currently broken"; `instagram:story` exists and needs login. — [instagram.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/instagram.py), [supportedsites.md](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- **TikTok** (`tiktok.py`, 1,749 lines) has two paths:
  - Web page `__UNIVERSAL_DATA_FOR_REHYDRATION__` JSON.
  - The mobile app API `aweme/v1/…` on `api16-normal-c-useast1a.tiktokv.com`, with a rotating `_APP_INFO_POOL` and user-tunable `app_info`/`device_id` extractor-args.

  It also has `aweme/v1/web/aweme/detail/`, 12 cookie references, and HLS for lives. `tiktok:sound`, `:tag` and `:effect` are "Currently broken". — [tiktok.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/tiktok.py)
- **X/Twitter** (`twitter.py`, 1,839 lines): a hardcoded public bearer token (`AAAAAAAAAAAAAAAAAAAAA…`), a guest token (`x-guest-token`), GraphQL `TweetResultByRestId`, the syndication API fallback (11 references), and legacy `api.x.com/1.1/`. Variant MP4s are progressive; m3u8 is also extracted. Login and cookies are needed for NSFW/protected posts. It is the most-patched non-YouTube extractor, with 9 commits in 12 months. — [twitter.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/twitter.py)
- **Reddit** (`reddit.py`, 459 lines): `v.redd.it` video with `DASHPlaylist` + `HLSPlaylist` (`_extract_mpd_formats` and `_extract_m3u8_formats`). Audio is a separate DASH representation, so muxing is required. It uses a `fallback_url` and captions at `v.redd.it/{id}/wh_ben_en.vtt`. It checks the `reddit_session`/`loid` cookies and raises login-required for "Account authentication is required", "Quarantined subreddit…" and "Private subreddit…". — [reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)
- **Facebook** (`facebook.py`, 1,231 lines): DASH-heavy (19 "dash" references, `_extract_mpd_formats`) with separate audio and video. Cookies and login are used for non-public content. 8 commits in 12 months. — [facebook.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/facebook.py)
- **Vimeo** (`vimeo.py`, 2,298 lines): `api.vimeo.com` with OAuth/JWT (`api.vimeo.com/oauth/authorize/client`, 15 jwt and 13 oauth references) and `_NETRC_MACHINE='vimeo'`. HLS and DASH come with separate audio. — [vimeo.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/vimeo.py)
- **SoundCloud** (`soundcloud.py`, 1,360 lines): scrapes a rotating public `client_id` (19 references) for `api-v2.soundcloud.com`. Has OAuth/login (`api-auth.soundcloud.com/web-auth/sign-in/password`), and streams are mostly HLS. — [soundcloud.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/soundcloud.py)
- **Twitch** (`twitch.py`, 1,289 lines): GraphQL at `gql.twitch.tv/gql` with a public `client_id`, a `PlaybackAccessToken` query, then the HLS master from `usher.ttvnw.net`. VODs and clips are HLS; clips also have MP4. — [twitch.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/twitch.py)
- **Dailymotion** (`dailymotion.py`, 650 lines): `api.dailymotion.com/oauth/token` with `client_id`, then HLS. — [dailymotion.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/dailymotion.py)
- **Bilibili** (`bilibili.py`, 2,670 lines): `api.bilibili.com/x/player/wbi/v2` and `/x/web-interface/wbi/view/detail`. Uses **WBI request signing** (`w_rid`, 13 "wbi" references) and DASH with separate audio. Higher qualities need login (9 `login_required`). bilibili.tv (intl) is separate (`_NETRC_MACHINE='biliintl'`). — [bilibili.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/bilibili.py)
- **Pinterest** (`pinterest.py`, 266 lines): HLS via `_extract_m3u8_formats`; 0 commits in 12 months. — [pinterest.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/pinterest.py)
- **Tumblr** (`tumblr.py`, 574 lines): DASH references, `_NETRC_MACHINE='tumblr'`, OAuth/login for dashboard-only/NSFW posts. — [tumblr.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/tumblr.py)
- **Bluesky** (`bluesky.py`, 393 lines): public AT Protocol XRPC `api.bsky.app/xrpc/app.bsky.feed.getPostThread`, video HLS at `video.bsky.app`. No auth, 0 commits in 12 months. — [bluesky.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/bluesky.py)
- **Threads**: yt-dlp has **no** Threads extractor (0 matches in supportedsites.md). — [supportedsites.md](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- **Login-capable sites.** yt-dlp marks netrc login for dailymotion, soundcloud, twitch, tumblr, vimeo and biliintl, among 228 entries. Instagram, TikTok, X, Reddit and Facebook rely on **cookies** (`--cookies` / `--cookies-from-browser`) rather than netrc. — [supportedsites.md](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md); per-file greps above

### Inferences
- Summary matrix. "Breaks often" means at least 5 commits a year; "Effort" is effort to port natively.

  | Site | Auth | Stream type | Mux needed | Breaks often | Effort |
  | --- | --- | --- | --- | --- | --- |
  | YouTube | optional cookies | DASH (separate A/V); HLS on some clients | yes | yes (85) | very high |
  | Instagram | often (cookies) | DASH/progressive | sometimes | yes | medium |
  | TikTok | rarely | progressive MP4 | no | yes | medium |
  | X | for NSFW/protected | progressive MP4 + HLS | no | yes | medium |
  | Facebook | private content | DASH | yes | yes | medium-high |
  | Reddit | NSFW/quarantined | DASH/HLS | yes | no | low |
  | Vimeo | private/showcase | HLS/DASH | yes | moderate | medium |
  | SoundCloud | Go+ tracks | HLS audio | remux | moderate | low-medium |
  | Twitch | subs-only VODs | HLS | remux | low | low |
  | Dailymotion | — | HLS | remux | low | low |
  | Bilibili | for HD | DASH + WBI signing | yes | low | medium |
  | Pinterest / Bluesky / Tumblr | — | HLS/MP4 | minor | very low | low |
  | Threads | unsupported in yt-dlp | — | — | — | needs a WebView sniffer or a new port |

- Rotating secrets (X bearer and guest tokens, SoundCloud `client_id`, TikTok app info, Instagram `doc_id`) are exactly the values that should be remotely updatable config rather than compiled code.

### Gaps
- I did not verify current Instagram anonymous-access rates (how often logged-out reels work in Dec 2026). The code shows login-wall handling but no success rate.
- Facebook's specific endpoints were not extracted in the grep. Details beyond "DASH + cookies" are not sourced.
- I did not verify Threads support in gallery-dl or cobalt beyond the cobalt service list below (cobalt does not list Threads).

## 4. Architecture strategies for broad coverage with a small app; OTA code and Play policy; cobalt and gallery-dl as references; cookie/WebView login

### Takeaway
The best size-to-coverage ratio is the hybrid. Native Kotlin (or JS-in-QuickJS) fast paths cover the about 15 sites users actually use. An embedded yt-dlp (Python on Android via youtubedl-android, self-updatable) covers the 1,700-site long tail. A WebView sniffer handles anything else and doubles as the cookie-login and BotGuard host. Play policy forbids downloading dex/JAR/.so but exempts interpreted code with indirect API access, and also bans ToS-violating API use. So this class of app is realistically sideloaded or F-Droid distributed (as NewPipe, Seal and YTDLnis are), and OTA script updates are mainly a maintenance question, not a store question.

### Cited Findings
- **Play policy.** "an app may not download executable code (such as dex, JAR, .so files) from a source other than Google Play. This restriction does not apply to code that runs in a virtual machine or an interpreter" where the environment "provides indirect access to Android APIs" (e.g. JavaScript in a webview/browser). Listed violation: "Apps that access or use a service or API in a manner that violates its terms of service." The page does not mention YouTube explicitly. — [Google Play Device and Network Abuse policy](https://support.google.com/googleplay/android-developer/answer/16559646)
- **Embedding yt-dlp on Android.** youtubedl-android states "yt-dlp executable and python 3.8 are bundled in the library". It offers optional `ffmpeg` and `aria2c` modules, recommends ABI splits "to reduce apk size", and lets the yt-dlp binary "be updated from within the library" (`updateYoutubeDL(this, UpdateChannel.NIGHTLY|STABLE)`). Latest is 0.18.1 (pre-release, 2025-11-16). Maven coordinates are now `io.github.junkfood02.youtubedl-android`. — [youtubedl-android README](https://github.com/yausername/youtubedl-android), [releases](https://github.com/yausername/youtubedl-android/releases)
- **Conflict and its resolution.** The upstream youtubedl-android README still says Python 3.8, which current yt-dlp (≥ 3.11 since 2026.10.26) cannot run, and the `JunkFood02/youtubedl-android` fork was last pushed 2024-12-02. So the stock library is stale. — [youtubedl-android README](https://github.com/yausername/youtubedl-android), [yt-dlp 2026.10.26](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.26), [JunkFood02/youtubedl-android](https://github.com/JunkFood02/youtubedl-android)
- **YTDLnis shows that embedded yt-dlp on Android with full YouTube support is viable in 2026.** Its changelog includes:
  - 1.8.0 (2024-10): moved to Python 3.11.
  - 1.8.3 (2025-03): "po token generator using it's WebView".
  - 1.8.7 (2025-11): "Implements yt-dlp's --js-runtimes", adding QuickJS.
  - 1.8.8 (2026-03): youtubedl-android was rewritten and integrated into the app; "downloadable packages are shipped as apks u can install".
  - 1.9.0 (2026-09): "python 3.14 is preinstalled within the app, which also includes curl-cffi"; "a plugin system where you can upgrade packages like python, ffmpeg, nodejs, deno"; an in-app hosted BgUtils POT server, which needs the Deno package.
  - 1.9.1 (2026-11): background auto-update of yt-dlp.

  Its source has `core/packages/QuickJS.kt`, `core/packages/Deno.kt`, `core/RuntimeManager.kt`, `util/BgUtilsPoTokenGeneratorUtil.kt` and `services/BgUtilsPoTokenGeneratorService.kt`. — [YTDLnis CHANGELOG](https://github.com/deniscerri/ytdlnis/blob/main/CHANGELOG.md), [YTDLnis source (code search)](https://github.com/deniscerri/ytdlnis/tree/main/app/src/main/java/com/deniscerri/ytdl/core)
- Seal: a code search found no QuickJS or `--js-runtimes` references, only "deno" in two translation string files. Its latest stable release is from 2024-10. I did not verify whether Seal solves YouTube JS challenges. — [Seal](https://github.com/JunkFood02/Seal)
- **Apps that embed yt-dlp.** Seal is about 31.5k stars, latest stable v1.13.1 (2024-10-16), 2.0 alphas, last push 2026-11-25. YTDLnis is about 11.5k stars, v1.9.1.1 (2026-10-19), nightly builds daily (2026-12-08). — [Seal](https://github.com/JunkFood02/Seal), [YTDLnis](https://github.com/deniscerri/ytdlnis)
- **cobalt (imputnet/cobalt)** as a compact multi-site reference:
  - **21 services** under `api/src/processing/services/`: bilibili, bluesky, dailymotion, facebook, instagram, loom, newgrounds, ok, pinterest, reddit, rutube, snapchat, soundcloud, streamable, tiktok, tumblr, twitch, twitter, vimeo, vk, youtube.
  - Each service is one JS module, with URL routing in `service-config.js` using `url-pattern` patterns, subdomains and altDomains (e.g. facebook `reel/:id`, `share/:shareType/:id`, alt `fb.watch`).
  - `hlsExceptions = {dailymotion, vimeo, rutube, bsky, youtube}`.
  - YouTube uses `youtubei.js` (LuanRT InnerTube), `isolated-vm` for running player JS, `hls-parser`, a cookie manager and a `youtube-session` helper (PO token/visitor data), plus a list of `clientsWithNoCipher = ['IOS','ANDROID','YTSTUDIO_ANDROID','YTMUSIC_ANDROID']`.
  - Last commit on main/develop is 2026-04-06 (v11.7). On 2026-03-30 it removed xiaohongshu support. About 47.8k stars.

  — [cobalt services dir](https://github.com/imputnet/cobalt/tree/main/api/src/processing/services), [service-config.js](https://github.com/imputnet/cobalt/blob/main/api/src/processing/service-config.js), [youtube.js](https://github.com/imputnet/cobalt/blob/main/api/src/processing/services/youtube.js), [cobalt commits](https://github.com/imputnet/cobalt/commits/main)
- **gallery-dl** (image and gallery sites): 258 entries in `gallery_dl/extractor/` and about 390 table rows in `docs/supportedsites.md`. Very active: v1.32.20 (2026-11-14), v1.32.21 (2026-11-21), v1.32.22 (2026-12-04), i.e. about weekly. About 20.8k stars. — [gallery-dl](https://github.com/mikf/gallery-dl), [supportedsites](https://github.com/mikf/gallery-dl/blob/master/docs/supportedsites.md), [releases](https://github.com/mikf/gallery-dl/releases)
- **WebView as an attestation and cookie host.** NewPipe already runs BotGuard in a WebView for PO tokens, which shows WebView is viable on-device for YouTube attestation. — [PoTokenProviderImpl.kt](https://github.com/TeamNewPipe/NewPipe/blob/dev/app/src/main/java/org/schabi/newpipe/util/potoken/PoTokenProviderImpl.kt)
- **yt-dlp's own plugin boundaries** for JS challenges (`JCP`) and PO tokens (`PTP`) are public APIs. An Android host could register a provider that delegates to an in-app QuickJS or WebView instead of Deno. — [jsc/README.md](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/jsc/README.md), [pot/README.md](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/youtube/pot/README.md)

### Inferences
- **Strategy comparison:**
  1. **Embed full yt-dlp.** Maximum coverage (about 1,730 extractors) and fixes for free via self-update. It needs a CPython ≥ 3.11 runtime and ffmpeg; APK size was not measured. YouTube needs a JS runtime. YTDLnis proves the full stack works on Android: Python 3.14, QuickJS or Deno as add-on packages, and WebView/BgUtils PO tokens. It also shows the cost: you become the maintainer of an Android build of Python, ffmpeg and JS runtimes, distributed as separate package APKs. Without a JS runtime, yt-dlp falls back to `visionos`-only JS-less mode with missing formats. The stock youtubedl-android (Python 3.8) and the JunkFood02 fork (2024) are too stale to use as-is.
  2. **Native rewrite of top N.** cobalt shows that about 21 services fit in about 21 small modules plus a router. NewPipe shows that YouTube alone needs a dedicated team (about 89 commits a year) and still needs Rhino plus WebView BotGuard. The app stays small (MBs) but the maintenance load is permanent. Note that cobalt itself has been dormant since April 2026, so its service code may be stale.
  3. **Hybrid** (recommended): native or script fast paths for YouTube (via a NewPipeExtractor dependency rather than rewriting), TikTok, Instagram, X, Reddit, Facebook, Twitch, SoundCloud, Vimeo and Bluesky, with yt-dlp as an optional on-demand fallback module. Android dynamic feature modules from Play, or a separate sideloaded plugin APK, keep the base app small.
  4. **OTA extractor scripts (JS/Lua/WASM).** Allowed under Play's interpreter exception only if they have "indirect access" to Android APIs, and still subject to the ToS clause. Technically attractive: ship QuickJS, put each site as a cobalt-like JS module in a signed bundle, and update secrets and endpoints without an app release. Because the app is already off-Play in practice, the main risk is supply-chain security: sign the bundles and pin the keys.
  5. **WebView network sniffing.** Universal fallback. Intercept `shouldInterceptRequest` for `.m3u8`/`.mpd`/`video/*` responses. It handles any site the user can play, including Threads. It cannot see MSE blob segments fetched by SABR-like or custom protocols, and it misses split audio. It is also the natural place for in-app login: harvest cookies from `CookieManager` and pass them to the extractors.
- **Cookie and login.** Use an in-app WebView login per site and export cookies in Netscape format to yt-dlp (`--cookies`) or to native extractors. On YouTube, logged-in mode switches the default clients to `tv_downgraded`+`web` and exposes the account to ban risk ("account or IP address being blocked"). Recommend guest mode by default for YouTube.
- **Muxing.** An on-device muxer is required for Reddit, Facebook, Bilibili, YouTube and DASH Vimeo. Options include Android `MediaMuxer` (MP4 only, no WebM/Opus-in-MP4 edge cases) or a slim ffmpeg build (the youtubedl-android ffmpeg module).
- **Legal.** Personal use and no DRM: the `tv` client without cookies serves DRM'd formats per the PO Token Guide, so the app must skip DRM formats and not attempt to decrypt them.

### Gaps
- No measured APK sizes for an embedded Python 3.11+/3.14, ffmpeg and QuickJS/Deno stack. YTDLnis ships these as separate package APKs, but their sizes were not checked.
- No primary source on Google Play enforcement against YouTube downloaders specifically (the policy page does not name YouTube). Anecdotal removals are not sourced here.
- Not verified whether cobalt's April-2026 dormancy reflects project abandonment or a move elsewhere.
- No source found for how "video downloader browser" apps handle MSE/SABR streams. The inference above (they fail on them) is unverified.
