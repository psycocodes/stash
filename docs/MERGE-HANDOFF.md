# Merge handoff for Claude Duet

Repo: private `psycocodes/stash` (renamed from `download`; the old URL redirects, so run `git remote set-url origin https://github.com/psycocodes/stash.git`). Read `AGENTS.md`, `README.md` and `docs/CONTEXT.md` first. `main` is `59539d6` and nothing below is merged yet.

## Goal
Bring the finished branches into `main` in a safe order. Each step must build and pass tests before the next. Do not force-push, do not touch deployments, do not add credentials, cookies, signing keys, local SDK paths, model weights or build outputs to Git. Keep the repo private. Stage with explicit paths.

## Ground rule
Merge on a green build and passing tests only. Real-device validation is a separate later step, so do not add reliability or performance claims to docs or commit messages.

## Dry-run results (git merge-tree against main)
Clean: add-audio-extractors, reduce-downloader-memory, noir-share-sheet, cloud/result-cli-ios, cloud/result-desktop, cloud/result-landing, cloud/result-android-ux, cloud/handoff.
Conflicts: add-media-extractors (`rust/engine/src/extract/mod.rs`, keep both module registrations) and geo-extractor-validation (`extract/pbs.rs` and `extract/tiktok.rs`, main is newer, so re-apply the branch intent onto main, don't overwrite).
A clean textual merge does not mean it builds. Combined results were not tested.

## Order
1. Engine: `t3/add-audio-extractors`, then `t3/reduce-downloader-memory` (resume only from the same file; check it doesn't change the memory budget behaviour), then `t3/add-media-extractors` (TVer needs a VPN check, so mark it unverified), then `t3/geo-extractor-validation`. After each: `cd rust && cargo test --workspace`.
2. Android: `cloud/result-android-ux` contains all 34 `t3/noir-share-sheet` commits plus 3 design commits. Merge that one and not both. Check what the 3 design commits add first. Then `./gradlew :app:assembleDebug` and the relevant tests. Never run the emulator and Gradle together (13 GB RAM).
3. `cloud/result-cli-ios`, then `cloud/result-desktop`. They both edit `rust/Cargo.lock` and the workspace, so regenerate the lockfile after the second, then run the full workspace tests. CLI touches `engine.rs` and `jobs.rs` (a small shared live-state change): check other callers. The desktop crate needs GPUI system deps, so a build failure there should be reported, not worked around by dropping the crate.
4. `cloud/result-landing` (`web/landing`: `npm ci && npm run build`) and `cloud/handoff` docs. `.impeccable/` is a tool folder: leave it out unless AGENTS.md says otherwise.
5. Leave `frontend` and `dot/readme-attribution-test-mxsvgega` alone. The `t3/*` extractor worktrees with uncommitted changes are separate: list them, do not discard them.

## Report back
One line per branch: merged / skipped / blocked, the commit, the exact test commands and results, conflicts and how they were resolved, and anything you could not check (SDK, device, VPN). Then stop; do not push to `main` without the owner's go-ahead. Work on `integration/merge-2026-12-19` and open a draft PR.
