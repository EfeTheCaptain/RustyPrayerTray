# Changelog — Taskbar Widget Toggle

## [Unreleased] — Spec Created
- Added `show_widget` boolean to `AppConfig` (default `true`, PascalCase `ShowWidget`).
- Specified Appearance-tab checkbox mirroring `Hide on fullscreen`.
- Defined timer gating: `TIMER_DATA` always; `TIMER_POS`/`TIMER_WATCH` only when widget exists.
- Live apply path in `run_settings()`: immediate widget build/destroy + timer rebuild on Save.
- Acceptance criteria cover back-compat, immediate teardown, tray/reminder survival, monitor restore, z-order law preservation.
- Task decomposition: T1 (config), T2 (app lifecycle), T3 (settings UI) — no shared files.
## 2026-12-14 - Transparent capsule paused after 5 coder shell-loops
- 5 CODER dispatches (ses_d8e5de90, ses_d8e5aea4, ses_d8e58fd2, ses_d8e5630d, ses_d8e51b6e) each burned max steps probing denied shell; zero edits applied. Verified by git status: only docs/CHANGES.md, docs/ROADMAP.md, docs/SPEC.md modified; rust/src untouched.
- User chose Pause here over direct orchestrator edits. Spec docs/SPEC.md + docs/ROADMAP.md approved and ready; perf finding: negligible (20s cadence, ~200x32 px).
- Resume options: direct edits with build-after-stage, or retry coders after tooling fix. Slice plan E1-E12 in CHANGES history.
