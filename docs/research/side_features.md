# Side Features: Download Automation, Batch Processing, Reddit Shortlink Converter, MCP Integration

Research date: 2026-12-09/10. Empirical HTTP tests were run once from a single Linux host on 2026-12-09 with curl. They are single observations, not guarantees.

## Download automation on Android 14-16: which background primitive, scheduling, share/clipboard, and how Seal/YTDLnis do it

### Takeaway
For downloads the user starts, Android 14+ wants a user-initiated data transfer (UIDT) job: JobScheduler `setUserInitiated(true)` plus a notification. The fallback is a `dataSync`/`mediaProcessing` foreground service. For apps targeting Android 15+, those two types are capped at 6 h per 24 h while the app is in the background. On Android 16, WorkManager or JobScheduler work that runs alongside a foreground service counts against the job runtime quota. YTDLnis still uses a WorkManager foreground worker typed `dataSync`, plus AlarmManager for its "observe source" scheduling. Seal uses a `specialUse` foreground service.

### Cited Findings
**Foreground service timeouts (Android 15+)**
- If an app targets Android 15+, `dataSync` and `mediaProcessing` FGS may run for a total of 6 hours in any 24-hour period while the app is in the background. The system then calls `Service.onTimeout(int, int)`, and the service has a few seconds to call `stopSelf()`. Otherwise it crashes with `RemoteServiceException: "A foreground service of type [type] did not stop within its timeout"`. — [Android FGS timeout docs](https://developer.android.com/develop/background-work/services/fgs/timeout)
- The `mediaProcessing` FGS type was added in Android 15. Its 6 h budget is tracked separately from `dataSync`, so a remux/ffmpeg step can use `mediaProcessing` without eating into the download's `dataSync` budget. — [Android FGS timeout docs](https://developer.android.com/develop/background-work/services/fgs/timeout)
- The limit is shared by all of an app's services of that type. "If the user brings the app to the foreground, the timer resets." Once the budget is exhausted, starting another `dataSync` FGS throws `ForegroundServiceStartNotAllowedException` ("Time limit already exhausted for foreground service type dataSync"). — [Android FGS timeout docs](https://developer.android.com/develop/background-work/services/fgs/timeout)
- Testing: `adb shell am compat enable FGS_INTRODUCE_TIME_LIMITS <pkg>`, and `adb shell device_config put activity_manager data_sync_fgs_timeout_duration <ms>` (also `media_processing_fgs_timeout_duration`). — [Android FGS timeout docs](https://developer.android.com/develop/background-work/services/fgs/timeout)

**User-initiated data transfer (UIDT) jobs (Android 14+)**
- UIDT was introduced in Android 14 (API 34) "for longer-duration data transfers that are initiated by the device user, such as downloading a file". UIDT jobs require a notification, start immediately, "may be able to run for an extended period of time as system conditions allow", and several can run concurrently. — [UIDT docs](https://developer.android.com/develop/background-work/background-tasks/uidt)
- Setup requires four things: the `RUN_USER_INITIATED_JOBS` permission, a `JobService` with `BIND_JOB_SERVICE`, and `JobInfo.Builder.setUserInitiated(true)` with `setRequiredNetwork(...)` (mandatory). `setEstimatedNetworkBytes()` is recommended, and the estimate can be revised with `updateEstimatedNetworkBytes()`. Inside `onStartJob()`, call `setNotification(params, id, notif, JOB_END_NOTIFICATION_POLICY_DETACH)` and do the work asynchronously. — [UIDT docs](https://developer.android.com/develop/background-work/background-tasks/uidt)
- UIDT jobs must be scheduled while the app is visible, or under the background-activity-start exemptions, which are not the same as the FGS start exemptions. Otherwise scheduling fails with `RESULT_FAILURE`. This makes UIDT a fit for share-sheet or tap-to-download, but not for a fully unattended periodic "watch channel" job. — [UIDT docs](https://developer.android.com/develop/background-work/background-tasks/uidt)
- UIDT jobs are "unaffected by App Standby Buckets quotas". The system can still stop them in four cases: a constraint is no longer met, the job "has run for longer than necessary", thermal pressure, or a low-memory kill. A Task Manager "Stop" kills the process without calling `onStopJob()`, so transfer state must be persisted independently (resume via HTTP Range). — [UIDT docs](https://developer.android.com/develop/background-work/background-tasks/uidt)
- Allowed constraints include `setRequiresCharging`, `setRequiresBatteryNotLow`, `setRequiresStorageNotLow`, `setRequiredNetworkType` (for example unmetered), `setPersisted`, and exponential backoff. There is no Jetpack/WorkManager wrapper for UIDT. Google's suggested fallback below API 34 is a WorkManager foreground worker. — [UIDT docs](https://developer.android.com/develop/background-work/background-tasks/uidt)
- Google reports that Maps improved download reliability by 10% using UIDT. — [Android Developers Blog (linked from UIDT docs), 2024](https://android-developers.googleblog.com/2024/09/google-maps-improved-download-reliability-user-initiated-data-transfer-api.html)

**Android 16 (API 36) changes, applying to all apps regardless of targetSdk**
- Regular and expedited job runtime quota now depends on three things: the standby bucket (active buckets get "a generous runtime quota"), whether the job started while the app was top/visible ("will adhere to the job runtime quota" after the app becomes invisible), and whether it ran concurrently with an FGS ("jobs that are executing concurrently with a foreground service will adhere to the job runtime quota. If you're leveraging jobs for user initiated data transfer, consider using user initiated data transfer jobs instead"). This affects WorkManager, JobScheduler and DownloadManager. — [Android 16 behavior changes (all apps)](https://developer.android.com/about/versions/16/behavior-changes-all)
- Debugging hooks: `WorkInfo.getStopReason()` / `JobParameters.getStopReason()`, the new `JobScheduler#getPendingJobReasonsHistory`, and the adb overrides `OVERRIDE_QUOTA_ENFORCEMENT_TO_TOP_STARTED_JOBS` / `OVERRIDE_QUOTA_ENFORCEMENT_TO_FGS_JOBS`. — [Android 16 behavior changes](https://developer.android.com/about/versions/16/behavior-changes-all)
- Two smaller changes: a new `STOP_REASON_TIMEOUT_ABANDONED` for jobs whose `JobParameters` were GC'd without `jobFinished` (WorkManager users are unaffected), and `setImportantWhileForeground` is now ignored. Android 16 also hardens against intent redirection by default, with an opt-out via `Intent.removeLaunchSecurityProtection()`. This is relevant if automation intents carry nested intents. — [Android 16 behavior changes](https://developer.android.com/about/versions/16/behavior-changes-all)

**YTDLnis (deniscerri/ytdlnis, latest release v1.9.1.1, 2026-10-19) — source read via GitHub API**
- The manifest overrides WorkManager's `androidx.work.impl.foreground.SystemForegroundService` with `foregroundServiceType="dataSync"`. It declares `FOREGROUND_SERVICE_DATA_SYNC`, `FOREGROUND_SERVICE_SPECIAL_USE`, `SCHEDULE_EXACT_ALARM`, `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`, `POST_NOTIFICATIONS`, `POST_PROMOTED_NOTIFICATIONS` and `MANAGE_EXTERNAL_STORAGE`. Two other services (`BgUtilsPoTokenGeneratorService`, `TerminalSessionService`) use `specialUse`. — [ytdlnis AndroidManifest.xml](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/AndroidManifest.xml)
- `DownloadWorker` is a CoroutineWorker. `getForegroundInfo()` returns `ForegroundInfo(..., FOREGROUND_SERVICE_TYPE_DATA_SYNC)` and it calls `setForegroundSafely()`. A single "download" worker drains a Room-backed queue, taking `concurrent_downloads` items (a user preference, default 1) minus the running count, with priority items first. It also has special handling when `--download-archive` is set and yields no files. — [ytdlnis DownloadWorker.kt](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/java/com/deniscerri/ytdl/work/DownloadWorker.kt)
- The "Observe sources" feature (watch a channel/playlist and fetch new items) works like this. `ObserveAlarmScheduler` uses `AlarmManager.setExactAndAllowWhileIdle(RTC_WAKEUP, …)` when `canScheduleExactAlarms()` is true, and otherwise falls back to `setAndAllowWhileIdle`. An `ObserveBootReceiver` re-arms alarms after reboot, and `ObserveSourceAlarmReceiver` kicks `ObserveSourceWorker`. Daily, weekly and monthly configs exist. — [ObserveAlarmScheduler.kt](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/java/com/deniscerri/ytdl/util/ObserveAlarmScheduler.kt); [repo tree](https://github.com/deniscerri/ytdlnis/tree/main/app/src/main/java/com/deniscerri/ytdl)
- `ObserveSourceWorker` dedupes against its own state rather than a yt-dlp archive. It skips `ignoredLinks` and `alreadyProcessedLinks`, and checks download history by URL and type plus whether the file still exists on disk. A "retryMissingDownloads" option re-queues entries whose files are gone, and "only new uploads" on first run marks existing items as ignored. New items go to `DownloadQueueUtil.enqueue()`. — [ObserveSourceWorker.kt](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/java/com/deniscerri/ytdl/work/background/ObserveSourceWorker.kt)
- Share entry point: `ShareActivity` has many intent filters, including `ACTION_SEND` with `text/plain` and with `video/*`/`audio/*`. Scheduled one-off downloads use `ScheduleAlarmReceiver` and `CancelScheduledDownloadWorker`. — [ytdlnis AndroidManifest.xml](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/AndroidManifest.xml)

**Seal (JunkFood02/Seal) — FLAG: last release v1.13.1 dated 2024-10-16, so main may differ from shipped builds**
- The manifest declares only `FOREGROUND_SERVICE` and `FOREGROUND_SERVICE_SPECIAL_USE`. `DownloadService` is `foregroundServiceType="specialUse"`, and `ACTION_SEND` filters exist. — [Seal AndroidManifest.xml](https://github.com/JunkFood02/Seal/blob/main/app/src/main/AndroidManifest.xml)
- `DownloaderV2.kt` hard-codes `MAX_CONCURRENCY = 3` and refuses to start a task while 3 are running. — [Seal DownloaderV2.kt](https://github.com/JunkFood02/Seal/blob/main/app/src/main/java/com/junkfood/seal/download/DownloaderV2.kt)

**Feeds for "watch this channel"**
- `https://www.youtube.com/feeds/videos.xml?channel_id=<UC…>` returned HTTP 200 Atom with 15 `<entry>` elements and `<yt:videoId>` tags (one test, 2026-12-09). A `playlist_id=` variant returned 404 in one test, but the playlist ID may simply have been bad, so this is not evidence that playlist RSS is gone. — empirical curl test (this research)

### Inferences
- YTDLnis's design is exposed to two limits. The Android 15 `dataSync` 6 h/24 h budget applies to it (its `SystemForegroundService` is `dataSync`). It is also likely affected by Android 16's rule that WorkManager jobs running with an FGS count against job quota. A long unattended overnight batch could hit `onTimeout`. This is inferred from the sourced manifest and the sourced platform rules; YTDLnis behaviour was not tested.
- Recommended architecture (inference):
  1. User-initiated downloads (share sheet, paste, tap) use a UIDT job on API 34+ with `setRequiredNetwork` and `setEstimatedNetworkBytes` from the yt-dlp `filesize`/`filesize_approx`. The fallback is a WorkManager `setForeground` worker with `dataSync`.
  2. The post-download ffmpeg merge/convert runs as a separate `mediaProcessing` FGS or worker, which has its own 6 h budget.
  3. Scheduled "watch" checks use periodic WorkManager, which is cheap metadata only. They poll YouTube RSS or `--flat-playlist`, and enqueue new IDs as notification-gated downloads.
  4. Because UIDT can't be scheduled from the background, background-discovered items either download inside a regular expedited/periodic worker (quota-limited), or post a notification the user taps, which makes the app visible and allows UIDT.
- Doze: exact alarms (`setExactAndAllowWhileIdle`) are the only way YTDLnis gets near-on-time wakeups. A battery-optimization exemption (`REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`) is acceptable for a sideloaded personal app, but is policy-restricted on Play.
- Tasker/Automate integration: the cheapest route is the existing `ACTION_SEND text/plain` filter. Tasker's "Send Intent" can target it. An explicit exported activity or broadcast with a custom action (for example `…DOWNLOAD` with a `url` extra) would allow silent queueing. This is inferred from the YTDLnis/Seal manifests; no Tasker docs were fetched.
- Clipboard monitoring: since Android 10, background apps cannot read the clipboard, and Android 12+ shows an access toast. A "paste detected" prompt therefore only works when the app gains focus. This is not fetched in this session; verify against the [Android 10 privacy changes](https://developer.android.com/about/versions/10/privacy/changes).

### Gaps
- No primary doc was fetched on Doze maintenance windows or on exact-alarm permission defaults for Android 14+ (`SCHEDULE_EXACT_ALARM` is denied by default for new installs targeting 13+). Verify before relying on it.
- Android 16's local-network-access permission was not on the fetched page and was not checked. It may matter for a LAN MCP server.
- The Seal main-branch scheduling and queue code beyond `MAX_CONCURRENCY` was not read. Seal has no observed "watch channel" feature in the file tree.
- No Android 17 behavior-change info was gathered.

## iOS limits: background URLSession, BGTaskScheduler / BGContinuedProcessingTask, Share Extension, Shortcuts

### Takeaway
On iOS the only robust way to fetch big files in the background is a background `URLSession`, which runs out-of-process and survives suspension. That only works for plain HTTP(S) media URLs. yt-dlp-style extraction, DASH/HLS fragment loops and ffmpeg muxing need the app to be running. iOS 26's `BGContinuedProcessingTask` lets a user-started job continue in the background with a system Live Activity, but developers report it being terminated unpredictably and not cooperating with background URLSession.

### Cited Findings
- `BGContinuedProcessingTask` is available on iOS/iPadOS 26.0+. It is "a task that starts in the foreground and can continue running in the background as needed". "The system displays the progress of this task in a Live Activity and a person can cancel it." The system "can terminate a continuous background task abruptly depending on run-time conditions" and "prioritizes the termination of tasks that reflect minimal or no progress", so tasks must report progress via `ProgressReporting`. It works with `BGContinuedProcessingTaskRequest`. — [Apple docs: BGContinuedProcessingTask](https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtask)
- An Apple DTS engineer recommends a background `URLSession` for large HTTP downloads and references the URLSession resume rate limiter as a background restriction. — [Apple Developer Forums: Background URLSession uploads stalled by scheduler budget policies](https://developer.apple.com/forums/thread/849761) (seen via search summary only; the thread was not read in full)
- Developers report two problems: background URLSession progress is not visible to a `BGContinuedProcessingTask` because the session runs in a separate process, and continued-processing tasks expire unpredictably or pause when the device is locked. — [Forum 796915](https://developer.apple.com/forums/thread/796915); [Forum 805554](https://developer.apple.com/forums/thread/805554); [Forum 796138](https://developer.apple.com/forums/thread/796138) (search-result level; not read in full)

### Inferences
- Practical iOS design:
  1. Do extraction in the foreground (resolve formats, pick progressive or adaptive URLs).
  2. Hand each direct media URL to a background `URLSessionConfiguration.background(withIdentifier:)` download task.
  3. Mux audio and video when the app is next foregrounded, or inside a `BGContinuedProcessingTask` started from the user's tap.
  4. HLS/DASH fragment downloads don't map cleanly onto background URLSession. `AVAssetDownloadURLSession` handles HLS, but the details were not verified here.
- Share Extension: it can receive the URL, but extensions have tight memory and time limits, so the extension should only enqueue (into the shared App Group container) and open or notify the main app. App Intents/Shortcuts can expose "Download URL" as an intent so automations (Shortcuts personal automations) can trigger it. None of this was verified against Apple docs in this session.
- Periodic "watch channel" on iOS: `BGAppRefreshTask` runs at the system's discretion (often hours apart or not at all), so RSS polling would be best-effort only.

### Gaps
- Apple's "Performing long-running tasks on iOS and iPadOS" guide, the Share Extension memory limits, and the App Intents docs were not fetched. No numeric limits for background URLSession or BGContinuedProcessingTask were found.
- yt-dlp on iOS itself (Python embedding or a Swift port) is out of scope here.

## Batch processing: multi-URL paste, playlist expansion, concurrency, retry/resume, archive dedupe, rate-limit friendliness

### Takeaway
yt-dlp already provides every primitive needed: `-a/--batch-file`, `--flat-playlist`/`--lazy-playlist`, `-I` playlist slicing, `--download-archive` plus `--break-on-existing`, `-c` resume, `-R`/`--fragment-retries`/`--retry-sleep`, `-N` concurrent fragments, `-r` rate limit, and `--sleep-requests`/`--sleep-interval`/`--max-sleep-interval`. Existing Android apps cap whole-item concurrency at about 1-3.

### Cited Findings
- **Batch input:** `-a, --batch-file FILE` takes one URL per line, `-` for stdin, and lines starting with `#`, `;` or `]` are comments. — [yt-dlp README](https://github.com/yt-dlp/yt-dlp/blob/master/README.md)
- **Playlist expansion:** `--flat-playlist` doesn't extract entry details ("some entry metadata may be missing"). `--lazy-playlist` processes entries as they are received. `-I, --playlist-items` takes ranges `[START]:[STOP][:STEP]`. `--dateafter DATE` filters by upload date. — [yt-dlp README](https://github.com/yt-dlp/yt-dlp/blob/master/README.md)
- **Dedupe:** `--download-archive FILE` downloads "only videos not listed in the archive file" and records the IDs of downloaded videos. `--break-on-existing` stops when an archived item is hit, which suits incremental channel checks. `--break-per-input` resets that per URL, and `--force-write-archive` writes entries even in simulate mode. — [yt-dlp README](https://github.com/yt-dlp/yt-dlp/blob/master/README.md)
- **Resume and retry:** `-c, --continue` resumes partial files and fragments (the default). `-R, --retries` defaults to 10 or can be "infinite". `--fragment-retries` covers DASH/HLS/ISM. `--retry-sleep [TYPE:]EXPR` sets backoff per retry type (http, fragment, file_access, extractor). — [yt-dlp README](https://github.com/yt-dlp/yt-dlp/blob/master/README.md)
- **Concurrency and politeness:** `-N, --concurrent-fragments N` defaults to 1. `-r, --limit-rate` sets bytes/s, and `--throttled-rate` triggers re-extraction below a threshold. `--sleep-requests` sleeps between extraction requests, and `--sleep-interval`/`--max-sleep-interval` add a random sleep before each download. `--max-downloads N` caps a run. — [yt-dlp README](https://github.com/yt-dlp/yt-dlp/blob/master/README.md)
- **Real app defaults:** YTDLnis `concurrent_downloads` is a user preference defaulting to 1, and Seal `MAX_CONCURRENCY = 3`. — [ytdlnis DownloadWorker.kt](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/java/com/deniscerri/ytdl/work/DownloadWorker.kt); [Seal DownloaderV2.kt](https://github.com/JunkFood02/Seal/blob/main/app/src/main/java/com/junkfood/seal/download/DownloaderV2.kt)
- **Dedupe beyond the archive:** YTDLnis keeps its own history (URL, type, file-exists check) plus ignored and processed link lists for observed sources, instead of relying solely on the archive file. — [ObserveSourceWorker.kt](https://github.com/deniscerri/ytdlnis/blob/main/app/src/main/java/com/deniscerri/ytdl/work/background/ObserveSourceWorker.kt)

### Inferences
- Paste-many-URLs UX:
  1. Split on whitespace and newlines and extract with a URL regex.
  2. Normalize each URL: resolve shortlinks (Reddit `/s/`, `redd.it`, `youtu.be`), strip tracking params, and canonicalize to extractor ID (for example `youtube:<id>` in the same `extractor id` format the archive uses).
  3. Dedupe within the paste and against the archive/DB before any network extraction.
  4. Expand playlists flat to show a selectable list.
- Concurrency: 2-3 concurrent items, each with `-N 2-4` fragments, is a reasonable phone default given battery, thermal stops (UIDT can be stopped for thermal state) and per-site throttling. Per-host limits of 1-2 for rate-limit-sensitive sites, plus `--sleep-requests 1-2` for large playlist expansions, keep the client polite.
- Resume across process death: plain HTTP (progressive) files resume via `Range: bytes=<n>-` on the `.part` file, which yt-dlp's `-c` already does. Fragmented downloads resume via the `.ytdl` fragment state file. Persist queue state in a DB (as YTDLnis does with Room), because UIDT/FGS kills may not deliver callbacks.
- Archive format: one `<extractor_key> <id>` line per item (yt-dlp convention). Mirror it into SQLite with a unique index for fast in-app dedupe, and export or import the plain file for desktop interop.

### Gaps
- yt-dlp archive line format and `.ytdl` resume-file internals were not re-verified from source in this session.
- No published per-site rate-limit numbers (YouTube, etc.) were found or searched.

## Reddit shortlinks: /s/ and redd.it resolution, canonical comment permalink, fetching content, API terms/limits (2025-2026), v.redd.it

### Takeaway
Both `reddit.com/r/<sub>/s/<code>` and `redd.it/<id>` resolve with a single anonymous HTTP 301. The `Location` header gives the full permalink, and share links include the comment ID when the share was of a comment. One request without following the redirect is enough to canonicalize. Fetching the content is now the hard part. Reddit shut off anonymous `.json` in mid-2026, then hardened further: yt-dlp's old.reddit session workaround was reported broken by October 2026, old.reddit access is being restricted, and the official API requires a registered OAuth client under the Responsible Builder Policy at 100 QPM.

### Cited Findings
**Share-link resolution (empirical, 2026-12-09)**
- `GET https://www.reddit.com/r/Funnymemes/s/gQvAMV57Pu` returns `HTTP/2 301` with `location: https://www.reddit.com/r/Funnymemes/comments/1v4dk5z/comment/ozdbd59?share_id=X9ngmVSOOq-MNe3EpON4s&utm_content=2&utm_medium=android_app&utm_name=androidcss&utm_source=share&utm_term=1`. The response was identical with a browser UA and with curl's default UA. — empirical curl test (this research); link taken from [ayvah/copytools PR #1 (2026-07)](https://github.com/ayvah/copytools/pull/1)
- `GET https://reddit.com/r/Unexpected/s/hk6r0GRYOM` (a post-level share from 2023) returns `301` to `…/r/Unexpected/comments/16sxwbs/may_i_know_what_the_actual_bible_scene_was_that/?share_id=…&utm_medium=ios_app&utm_name=ioscss&utm_source=share&utm_term=1`. — empirical curl test; link from [libreddit issue #859 (2023)](https://github.com/libreddit/libreddit/issues/859)
- `GET https://redd.it/1v4dk5z` returns `301` to `https://www.reddit.com/comments/1v4dk5z`. There is no subreddit, slug or tracking params, and it is post-level only. — empirical curl test
- From the `/s/` link alone you can't tell whether it is a post or a comment. Following the redirect settles it, giving either `/comments/<post>/comment/<comment>/` or `/comments/<post>/<slug>/`. copytools resolves server-side "stripping the tracking params" and exchanges only the URL. — [ayvah/copytools PR #1](https://github.com/ayvah/copytools/pull/1)
- Redlib (the libreddit successor) handles `/r/:sub/s/:id` for ids of length 8-11 by following the share link server-side (`canonical_path(...)`) and redirecting to the canonical path. A code comment notes this "still forces the server to follow the share link", which is a privacy signal to Reddit. — [redlib src/main.rs](https://github.com/redlib-org/redlib/blob/main/src/main.rs)
- Libreddit issue (2023) on share links: "Reddit probably uses [these] to track shares". The issue suggests an "Are you sure?" prompt because resolving leaks a signal to Reddit. — [libreddit #859](https://github.com/libreddit/libreddit/issues/859)
- yt-dlp's `RedditIE._VALID_URL` only matches `…/comments/<id>` URLs, with no `/s/` pattern. Share links are handled only if a redirect is followed first (generic extractor or app-side resolution). — [yt-dlp reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)

**Fetching content: anonymous access status 2026**
- Empirical, 2026-12-09: anonymous `GET …/comments/1v4dk5z/comment/ozdbd59/.json` with a browser UA returned `403 text/html` (an HTML block page, not JSON). One observation from one host: `www.reddit.com/r/videos/new/.rss` returned `404 application/atom+xml`, and `old.reddit.com/r/videos/new/.json` returned `302`. — empirical curl tests (single host; may be IP-reputation dependent)
- yt-dlp PR #16839 (merged 2026-06-09), "Work around anonymous JSON API depreciation", says: "Now the JSON endpoints are not working anymore for unauthenticated clients, also the `www.reddit.com` endpoints are returning a CAPTCHA. It seems that they still work on `old.reddit.com` as long as a session cookie (that can be obtained by requesting a HTML page) is passed." It cites the Reddit announcement r/modnews "Protecting communities from scrapers and platform…" (post id 1tq9vxo). The announcement itself was not read; it is quoted second-hand. — [yt-dlp PR #16839](https://github.com/yt-dlp/yt-dlp/pull/16839)
- The current extractor gets a `loid` session cookie by hitting `https://old.reddit.com/`. The fallback is `https://www.reddit.com/svc/shreddit/<slug>` with browser impersonation. It then fetches `https://www.reddit.com/<slug>/.json`, setting cookies `over18=1` and `_options={"pref_gated_sr_optin":true}`. — [yt-dlp reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)
- yt-dlp PR #17038 (merged 2026-06-26) removed Reddit login support "Because of Google Captcha verification required for both old.reddit.com and www.reddit.com". — [yt-dlp PR #17038](https://github.com/yt-dlp/yt-dlp/pull/17038)
- yt-dlp issue #17856 (opened 2026-10-19, still open), as reported by users:
  - Even with all session cookies, the post `.json` URL shows "You've been blocked by network security" while the HTML page loads.
  - One commenter says `.json` "is now only for logged-in/authenticated users" and logged-out clients must parse HTML behind a small JS challenge.
  - Another reports that non-account session cookies plus `curl_firefox147` impersonation still fetch the HTML, while the Chrome target gets a CAPTCHA.
  - A 2026-12-01 comment quotes r/modnews (post 1wubgvt) on restricting Old Reddit to users who used it in the last six months (quoted second-hand).
  - [yt-dlp #17856](https://github.com/yt-dlp/yt-dlp/issues/17856)
- In yt-dlp issue #17775 (2026-10), `i.redd.it` GIFs returned 403 "Blocked". A commenter reported it works with `--impersonate ''`, suggesting TLS/client fingerprinting. — [yt-dlp #17775](https://github.com/yt-dlp/yt-dlp/issues/17775)
- Reddit API rules (Data API Wiki, current page):
  - Access is subject to the Responsible Builder Policy, Developer Terms and Data API Terms, and you "request" access via a support form.
  - "Clients must authenticate with a registered OAuth token. We can and will freely throttle or block unidentified Data API users."
  - "Traffic not using OAuth or login credentials will be blocked."
  - Free-tier limit is "100 queries per minute (QPM) per OAuth client id", averaged over 10 minutes. Headers are `X-Ratelimit-Used`, `X-Ratelimit-Remaining` and `X-Ratelimit-Reset`.
  - The User-Agent format must be `<platform>:<app ID>:<version string> (by /u/<username>)`. "Many default User-Agents (like 'Python/urllib' or 'Java') are drastically limited", and "NEVER lie about your User-Agent."
  - Deleted content must be removed, and Reddit recommends deleting stored data within 48 hours.
  - [Reddit Data API Wiki](https://support.reddithelp.com/hc/en-us/articles/16160319875092-Reddit-Data-API-Wiki)

**v.redd.it video (from yt-dlp extractor source)**
- A Reddit-hosted video's metadata is at `secure_media.reddit_video` or `media.reddit_video` (also in `crosspost_parent_list`). The fields are `fallback_url`, `dash_url`, `hls_url`, `height`, `width`, `bitrate_kbps` and `duration`. — [yt-dlp reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)
- `fallback_url` is treated as video-only (`acodec: 'none'`, `vcodec: h264`, "DASH video, mp4_dash"). Audio is only available through the DASH or HLS manifests, so a full-quality file requires downloading separate video and audio representations and muxing them (ffmpeg). — [yt-dlp reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)
- The manifest fallbacks are `https://v.redd.it/<id>/DASHPlaylist.mpd` and `https://v.redd.it/<id>/HLSPlaylist.m3u8`. The HLS URL gets `f=hd,subsAll` appended for subtitles, and the caption fallback is `https://v.redd.it/<id>/wh_ben_en.vtt`. A `v.redd.it` URL without a reddit_video entry is reported as "This video is processing". — [yt-dlp reddit.py](https://github.com/yt-dlp/yt-dlp/blob/master/yt_dlp/extractor/reddit.py)
- There is an open yt-dlp PR to add Reddit comment extraction (#17020, 2026-06). — [yt-dlp PR #17020](https://github.com/yt-dlp/yt-dlp/pull/17020)

### Inferences
- Converter algorithm (implementable, no API needed for step 1):
  1. Match `^(https?://)?(www\.|old\.|new\.)?reddit\.com/r/[^/]+/s/[A-Za-z0-9]+` or `redd\.it/[a-z0-9]+`.
  2. Send one `GET` or `HEAD` with redirects disabled, and read `Location`.
  3. Parse `/r/<sub>/comments/<postId>(/<slug>)?(/comment/<commentId>)?`.
  4. Drop the query (`share_id`, `utm_*`).
  5. Emit the canonical form `https://www.reddit.com/r/<sub>/comments/<postId>/comment/<commentId>/`, or `…/comments/<postId>/` for posts.
- Optional extra outputs: an `old.reddit.com` variant, a `?context=3` variant for comments, a `redd.it/<postId>` short form, and the plain IDs `t3_<postId>` / `t1_<commentId>` (useful for the API's `/api/info?id=` or `/comments/<post>?comment=<id>`).
- Privacy: `share_id` ties the link to the sharer's account and `utm_medium` reveals the sharer's platform. Always strip them. Resolving the link also sends a "share clicked" signal to Reddit; warn the user or make resolution opt-in.
- Fetching comment text or a thread export in 2026, three options:
  - (a) Official route: the user registers a personal "script"/"installed app" OAuth client (if Reddit approves it under the Responsible Builder Policy) and calls `https://oauth.reddit.com/comments/<post>?comment=<id>&context=N` with a compliant UA. 100 QPM is ample for personal use.
  - (b) Unofficial route: an in-app WebView where the user is logged in, then extract from the rendered page or capture its cookies for yt-dlp (`--cookies`). This is fragile and likely against the terms.
  - (c) Anonymous scraping with impersonation: breaking as of late 2026.
  - For personal use, (a) with graceful degradation to "canonical URL only" is the defensible design.
- Converter outputs, in order of increasing cost: canonical URL (free, anonymous) → post/comment IDs → comment text plus author/score (needs auth) → full thread export as Markdown/JSON with parent chain (needs auth, recursive `morechildren`) → media download (v.redd.it via the yt-dlp path, likely needing cookies or impersonation now).
- v.redd.it: the CDN media URLs themselves may still download once obtained. Getting them requires post JSON, which is the blocked step, so the Reddit video feature depends on the same auth problem.

### Gaps
- The r/modnews posts (1tq9vxo, and 1wubgvt on Old Reddit restrictions) could not be fetched; Firecrawl doesn't support reddit.com. Their exact wording and dates are known only second-hand via yt-dlp threads.
- Not verified: whether Reddit currently grants OAuth API access to individuals for personal, non-commercial apps under the Responsible Builder Policy, or how long approval takes.
- Not verified: whether `HEAD` on `/s/` links behaves identically to `GET`, or whether `/s/` resolution gets rate-limited or challenged at volume.
- No direct test of v.redd.it DASH/HLS manifest access with a real video ID was performed.

## MCP on/with a phone: hosting a server on Android, client to on-device model, yt-dlp MCP servers, security

### Takeaway
It is technically feasible. The official Kotlin MCP SDK (v0.16.0, 2026-10-27) ships Streamable HTTP server and client transports on Ktor, so an Android app could embed an MCP server exposing tools like `download(url)` and `queue_status()`. Several hobby projects already run on-device MCP servers on Android. Usefulness is limited, though. Desktop AI clients would reach the phone over LAN, which needs an exposed port, auth and Origin checks, and the server only lives while a foreground service keeps the process alive. Existing yt-dlp MCP servers are all desktop/Node-based.

### Cited Findings
- The Kotlin SDK is "The official Kotlin SDK for Model Context Protocol servers and clients. Maintained in collaboration with JetBrains", latest release 0.16.0 (2026-10-27). It targets "JVM, Native, JS, and Wasm" (badge: JVM 11+). The README does not explicitly name Android. — [modelcontextprotocol/kotlin-sdk](https://github.com/modelcontextprotocol/kotlin-sdk)
- The SDK provides STDIO, Streamable HTTP, SSE and WebSocket transports, plus a test ChannelTransport. The server is an embedded Ktor server (`embeddedServer(CIO…)`) with `mcpStreamableHttp { … }`, and the client uses `StreamableHttpClientTransport` over a Ktor `HttpClient { install(SSE) }`. Ktor engines are not pulled in transitively (add for example `ktor-server-cio` or `ktor-client-cio`). — [kotlin-sdk README](https://github.com/modelcontextprotocol/kotlin-sdk/blob/main/README.md)
- Current spec (2025-11-25) transports are stdio and Streamable HTTP. Streamable HTTP uses a single endpoint supporting POST and GET, with optional SSE, an `MCP-Session-Id` header, and a required `MCP-Protocol-Version` header (example `2025-11-25`). — [MCP spec: Transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)
- Spec security warning: "Servers MUST validate the Origin header on all incoming connections to prevent DNS rebinding attacks" (403 if invalid). "When running locally, servers SHOULD bind only to localhost (127.0.0.1) rather than all network interfaces (0.0.0.0)". "Servers SHOULD implement proper authentication for all connections". — [MCP spec: Transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)
- Existing yt-dlp MCP servers:
  - `kevinwatt/yt-dlp-mcp` (about 323 stars, Node ≥18, npm `@kevinwatt/yt-dlp-mcp`): search, metadata, subtitles/transcripts, video/audio download and comments tools, for desktop clients such as Claude Code, Cursor and Cline.
  - Others include `sol1560/Captae` (desktop downloader with an MCP server), `guimatheus92/mcp-video-analyzer`, and `samson-art/transcriptor-mcp`.
  - None found runs on Android.
  - [kevinwatt/yt-dlp-mcp](https://github.com/kevinwatt/yt-dlp-mcp); [GitHub search "yt-dlp mcp"](https://github.com/search?q=yt-dlp+mcp&type=repositories)
- On-device Android MCP servers exist as small projects:
  - `zephyr7030/DroidBridge` ("On-device MCP server for Android", tunnels to ChatGPT).
  - `pluginslab/android-agent-bridge` ("exposing an on-device AccessibilityService as an MCP server over LAN").
  - `Dinesh210805/aura-android-use` and `Allenwang0730/HabitatEngine` (embeddable runtime with an on-device MCP server).
  - All have under 50 stars, with activity in 2026.
  - [GitHub search](https://github.com/search?q=android+mcp+server+on-device&type=repositories)
- Reddit-focused MCP servers also exist, for example `karanb192/reddit-mcp-buddy`, which was active in Dec 2026. — [reddit-mcp-buddy PR #111](https://github.com/karanb192/reddit-mcp-buddy/pull/111)

### Inferences
- Patterns, in order of realism:
  - (1) Phone as MCP server for a desktop agent. Expose tools `enqueue_download(url, format?)`, `list_queue()`, `get_metadata(url)`, `resolve_reddit_link(url)` and `list_downloads()`, so Claude Desktop or Claude Code on a laptop can say "save this to my phone". This needs a LAN-bound port (0.0.0.0), which conflicts with the spec's localhost SHOULD. Mitigate with:
    - an opt-in toggle with auto-off
    - a random per-session bearer token shown as a QR code
    - an Origin allowlist
    - restricting tools to enqueue and read-only (no arbitrary yt-dlp args, no `--exec` or file-path parameters, to avoid command injection and arbitrary file writes)
    - rate limiting
    - optionally an adb-forward or USB-only mode
  - (2) Tunnel instead of LAN (DroidBridge-style). This works off-LAN but sends traffic through a third party, which breaks the "no backend" ethos.
  - (3) Phone as MCP client to an on-device model. The on-device LLM (for example via Gemini Nano/AICore or a llama.cpp/MediaPipe runtime) would call the app's own tools in-process via ChannelTransport. In-process function-calling without MCP is simpler and gains nothing from the protocol unless the same tool surface is reused externally.
  - (4) Simplest alternative: the desktop runs `kevinwatt/yt-dlp-mcp`, and the phone app just receives files. This doesn't use the phone at all.
- Lifecycle: an embedded Ktor server only runs while the process lives. A background-listening server needs an FGS. `dataSync` is a poor fit for an idle listener, and `specialUse` is the honest type for a sideloaded personal app. The Android 15+ 6 h/24 h limit applies to `dataSync`/`mediaProcessing`, not to `specialUse`. Downloads triggered via MCP still go through the UIDT/worker path, but UIDT scheduling from the background requires the app to be visible, so MCP-triggered downloads may have to fall back to a regular expedited worker or FGS.
- Overall, MCP is a low-priority "nice-to-have". Its main value is letting a desktop agent queue downloads to the phone. The security surface (an open LAN port on a device that holds cookies and session tokens for sites) is the main cost.

### Gaps
- No confirmation that kotlin-sdk 0.16.0's server module builds or runs on Android (JVM target via Ktor CIO is plausible but untested). No Android sample was found in the README.
- Android 16/17 local-network permission impact on LAN listeners was not checked.
- No evaluation of on-device LLM runtimes' tool-calling or MCP client support (AICore, MediaPipe LLM Inference, llama.cpp Android) was done.
