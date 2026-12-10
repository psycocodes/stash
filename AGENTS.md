# Download agent guidance

Read `README.md` for implemented status and build requirements. Read `docs/CONTEXT.md` when continuing the research-to-app work; it records the handoff, decisions, and open validation gaps.

## Working rules

- Keep this `AGENTS.md` on disk and versioned with the project.
- On this machine, follow `/home/Mohikshit/.codex/RTK.md` and prefix shell commands with `rtk` when available.
- The app is a placeholder. Describe proposals as proposals until code and validation support them.
- Before changing the runtime, extraction engine, background jobs, muxing, or AI, read the relevant report and research notes linked in the README. Preserve their source links and distinguish historical claims from current verification.
- Start from the existing Android scaffold. Keep extraction deterministic; translate any future model output into validated typed actions rather than raw yt-dlp flags.
- Keep credentials, cookies, tokens, signing keys, local SDK paths, model weights, and generated build outputs out of Git.
- Keep the repository private. Preserve existing work and use explicit file paths when staging changes.

## Validation

For app changes, run `./gradlew :app:assembleDebug` and relevant tests, reporting any SDK/JDK or dependency blocker. Documentation-only changes need link/path checks and `git diff --check`; they do not require an Android build. Claims about download reliability, native runtime compatibility, muxing, or local-model performance require real-device evidence.
