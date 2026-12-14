# Roadmap — Permanent Transparent Capsule

## Milestone 1: Layered Window + Present Pipeline (T1–T3)
**Scope:** Window creation, render-to-bitmap, `UpdateLayeredWindow` presentation. Capsule becomes transparent — nothing painted behind text/icon (no background fill). Hover tint and text shadow arrive in M2.

**Done when:**
- [ ] `cargo build --release` succeeds
- [ ] Capsule visible, fully transparent background (taskbar shows through)
- [ ] Rounded corners correct (no square artefacts)
- [ ] Left-click opens popup, right-click opens menu
- [ ] Drag moves capsule (locked/unlocked respected)
- [ ] No WM_PAINT path executed (verify: `paint()` not called, add temporary log)
- [ ] `UpdateLayeredWindow` called on data tick + hover enter/leave

## Milestone 2: Visual Polish (T4–T6)
**Scope:** Text shadow, hover tint, hit-test region verification.

**Done when:**
- [ ] All 6 themes: text readable on both dark and light taskbars (visual inspect)
- [ ] Hover tint: 10 % white on Dark/Midnight/Slate/Warm; 10 % black on Light
- [ ] No coloured fringes on text edges (ClearType preserved)
- [ ] Click/drag only works inside rounded area (region hit-test)
- [ ] Hover enter/leave repaints without flicker

## Milestone 3: Cleanup & Regression Gate (T7)
**Scope:** Remove dead code, full regression sweep.

**Done when:**
- [ ] `cargo build --release` clean (no warnings)
- [ ] `cargo test` passes (existing theme tests)
- [ ] Tray icon updates (moon phase, daily icon)
- [ ] Prayer notifications fire (azan/reminder/toast)
- [ ] Settings dialog fully functional
- [ ] Popup (pinned/unpinned) positions correctly
- [ ] Fullscreen hide/show works (watchdog + hooks)
- [ ] Multi-monitor drag follows taskbar owner
- [ ] `PRAYERTRAY_ZDEBUG=1` log clean (no spurious transitions)
- [ ] Idle CPU/memory stable for 10 min run

---

## Risk Order (why this sequence)

1. **Layered window + present pipeline first** — single architectural decision (WS_EX_LAYERED + UpdateLayeredWindow) invalidates all downstream render work if wrong. T1–T3 are sequential dependencies.
2. **Visual polish second** — depends on working transparent surface from M1, but shadow/tint/region are independent of each other (parallelizable).
3. **Cleanup & regression last** — verifies the two halves meet; no new logic, only removal and validation.

---

## Rollback Plan
If M1 reveals fatal ClearType fringing or `UpdateLayeredWindow` failure on target Windows versions:
- Revert T1–T3 (git checkout widget.rs)
- Fallback: `WS_EX_LAYERED` + `LWA_COLORKEY` with magenta key (higher churn in render_buffer, poorer text quality)
- Decision point at M1 gate.