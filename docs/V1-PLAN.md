# V1 plan: optimisation and extractor coverage

Started 2026-12-16. The [production log](PRODUCTION.md) records the integrated build and test evidence. The workstream table below records original assignments. The later extractor batches used Hydrogen High and the final T1 handoff used Astra with Haiku editors. Regional tests remain deferred after a machine-wide VPN interruption.

## Decisions (user, 2026-12-16)

- The X extractor keeps `User-Agent: Googlebot` on the syndication endpoint. yt-dlp sends the same header to the same endpoint (`yt_dlp/extractor/twitter.py:1160`). Revisit before any store release.
- The first ship covers every viable extractor, not a 15–20 site cut. Geo-locked sites are tested through the developer's Proton VPN. The app itself never fakes a location.
- The Frontend thread owns Android UI files (`MainActivity.kt` and layouts). The 700 ms polling change waits for that work; the backend supplies a change feed.

## Benchmark targets

The targets come from Astra's pre-launch review. Baselines were measured on `00de3e8` (binary `~/.cache/download-dev/bin/download-00de3e8`) by H1 on 2026-12-16 while other agents were compiling; see `~/.cache/download-dev/reports/round-7/H1-baseline.md`.

| Item | Target | Method | Baseline | After |
|---|---|---|---|---|
| DW 8-min 1080p HLS, peak RSS | ≤ 40 MB | `timeit.py`, same URL | 71.9 MiB median (66.2–73.9), 3.3 s CPU | 62.0 MiB in one T1 run with external validation. Target missed. |
| 3 downloads at once (`--jobs 3`), peak RSS | ≤ 64 MB | `timeit.py` | 100.5 MiB median (DW + NHK + CBS HLS) | 59.2 MiB once. In both builds CBS failed at the merge step with FFmpeg disabled. |
| HTTP page cache, worst case | bounded in bytes | code and test | 32 × 16 MiB in theory | 8 MiB retained strings, 2 MiB per entry, max 32 entries |
| Extraction CPU and RSS | no regression | 10 URLs, `timeit.py` | 0.07–0.10 s CPU, 12.0 MB | |
| Regex compile cost | profile before changing | `perf` on extraction | not measured: perf isn't installed | |
| Job store save, 1k and 10k jobs | measure, then decide | synthetic release test | 3.4–5.8 ms and 31–53 ms for a full rewrite | 0.5–0.8 ms and 5–6 ms for one change in the append log |
| Throughput at 100 Mbps, 1 Gbps, lossy | ≥ baseline | `netlab.py` local server | progressive 22.5 s at 100 Mbps, 74.6 s lossy; HLS 14.8 s / 50 MB RSS at 100 Mbps, 77.7 s / 64 MB lossy (180 MB file) | |
| Resume after the file changed or the link expired | correct | tests | | Progressive validator checks, one refresh on expiry and stale segment checkpoint tests passed. Same-length changes without reliable validators remain ambiguous. |
| Android polling, battery, thermal | device-only | Nothing Phone 4a | not measured | |

### Measurement limits

These are Linux development builds. The T1 memory runs predate the final extractor merges. A separate sample of the DW downloader alone peaked at 22.44 MiB. The process-tree measurement also sees external tools such as FFprobe. The 16 MiB segment pool budgets read-ahead and can be exceeded, especially during live capture or decryption.

The first non-interleaved network test was slower than the older baseline. A follow-up alternated fixed and adaptive builds with output validation enabled in both. Each profile had three runs per build. Median times were 4.923 s fixed and 4.722 s adaptive on the unrestricted local server, and 18.439 s fixed and 17.256 s adaptive at 100 Mbps. All 12 outputs matched the 179,785,660-byte fixture byte for byte. Run-to-run variation was large. The lossy profile still needs a paired rerun.

## Workstreams

| ID | Model | Owns | Work |
|---|---|---|---|
| T1 | Opus 5.5 Ultracode | `download.rs`, memory parts of `engine.rs` | One memory budget across all streams and jobs; spill large segments to disk; `If-Range` resume; re-extract expired links; adaptive range connections |
| C1 | Codex Sol | `http.rs`, manifest limits in `hls.rs`/`dash.rs` | Cache capped by bytes; `Retry-After`; jittered backoff; redirect and size limits |
| C2 | Codex Sol | `select.rs`, `Finalizer.kt`, validation in `finalize.rs` | Remux keeps every track; audio-only never saves video; check finished files |
| S1 | Sonnet 5.5 | subtitle code | `X-TIMESTAMP-MAP`; DASH text tracks |
| S2 | Sonnet 5.5 | `jobs.rs`, storage parts of `finalize.rs`, `rust/android` | Free-space preflight; temp cleanup; atomic publish; job store; change feed; notification throttling |
| H1 | Hydrogen | reports only | Baselines above; `netlab.py` controlled-network harness |
| H2 | Hydrogen | reports only | Ranked list of viable extractor candidates |
| E* | Sonnet 5.5 | new `extract/*.rs` files only | Extractor batches from the H2 list |
| G1 | Sonnet 5.5 | geo-locked extractors | Proton VPN window: TikTok, Streamable, YouTube live, Bilibili live, geo-locked candidates |
| R* | Opus 5.5 Ultracode | — | Review of large diffs before merge |

## Agent rules

Every child agent follows these. Briefs repeat the essentials because children start without this conversation.

1. Read `AGENTS.md` and `README.md` first. The Rust workspace is `rust/`; the engine crate is `download-engine`, the CLI binary is `download`.
2. No yt-dlp at runtime, no shelling out to it, no Python backend. The checkout at `~/.cache/download-dev/yt-dlp` is a reference and a test oracle only.
3. No DRM, login, paywall or bot-wall bypass. When porting from yt-dlp, leave out its geo-bypass (fake `X-Forwarded-For`, `_GEO_BYPASS`), cookie and login paths.
4. No credentials, cookies, account names or local SDK paths in code, docs, reports or commits.
5. Git: commit on your own branch only, stage explicit paths, Conventional Commit messages. Never push, never touch `main`.
6. Builds: run cargo only through `~/.cache/download-dev/bin/cargo-agent` from `<checkout>/rust`. It shares one target directory and allows one build at a time, so "Blocking waiting for file lock" is normal. Release CLI for live checks: `cargo-agent bin <dest>`. Gradle: `cargo-agent gradle <task>` from the checkout root, after copying `local.properties` from `/shared/code/root/download/`.
7. Disk: `/tmp` is a 6.8 GB RAM disk. Put downloads under `/shared/code/root/.download-scratch/<task-id>/` and delete them after each check.
8. Network: `~/.cache/download-dev/VPN_ON` exists while Proton VPN is connected; only G1 connects it. `~/.cache/download-dev/BENCH_RUNNING` exists while a timing benchmark runs. Don't time anything while `VPN_ON` exists; G1 doesn't connect while `BENCH_RUNNING` exists.
9. Shared files: don't edit `extract/mod.rs`, the `--sites` list or `docs/PRODUCTION.md` in extractor branches. Put the registration lines and the SITES line in your report; the integrator applies them.
10. Claims: SITES lines and reports state only what you verified, and say what you didn't check.
11. Tests: `cargo-agent test -q -p download-engine` passes; new logic gets a small test; clippy is clean on files you touch.
12. Report: write the full report to `~/.cache/download-dev/reports/round-7/<ID>.md`. The final reply is at most 10 lines: branch, commits, tests, numbers, open risks.

## Merge order

1. C1 and C2 (small, independent).
2. S1, S2.
3. T1 after an R* review.
4. Extractor batches, applying registrations and SITES lines at merge.
5. Tester round 7 on merged `main`, then benchmark round 3 with no VPN and no other agents downloading.
