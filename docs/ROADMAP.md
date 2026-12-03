# Roadmap — Taskbar Widget Toggle

## Milestone 1: Config & App Lifecycle (T1 + T2)
**Scope**: `config.rs` field + `app.rs` build_widget/timer logic.

**Done when:**
- [ ] `cargo build --release` succeeds with new `show_widget` field.
- [ ] Fresh run (no config.json) shows pill → `show_widget` defaults to `true`.
- [ ] Existing config (no `ShowWidget` key) loads → pill shows (back-compat).
- [ ] Manual edit `config.json` → `"ShowWidget": false` → restart → pill absent, tray icon + reminders still work.
- [ ] `TIMER_POS` and `TIMER_WATCH` not created when widget OFF (verify via debug log or timer spy).

## Milestone 2: Settings UI (T3)
**Scope**: `settings.rs` checkbox + wiring.

**Done when:**
- [ ] Settings dialog opens → Appearance tab shows "Show taskbar widget" checkbox after "Hide on fullscreen".
- [ ] Checkbox state reflects current `cfg.show_widget` (checked = ON).
- [ ] Live preview (checkbox toggle without Save) does **not** create/destroy widget (only Save commits).
- [ ] Save with checkbox OFF → pill disappears immediately, no app restart.
- [ ] Save with checkbox ON → pill reappears on configured monitor immediately.
- [ ] Cancel reverts checkbox to original state.

## Milestone 3: Integration Verification
**Scope**: End-to-end smoke test.

**Done when:**
- [ ] Toggle OFF → pill gone → wait for next prayer time → reminder notification fires.
- [ ] Toggle OFF → tray tooltip updates with next prayer countdown.
- [ ] Toggle ON → pill restored on correct monitor (multi-monitor: primary vs secondary per saved setting).
- [ ] Rapid toggle ON/OFF/ON in settings → no leaked windows, no timer leaks, no crash.
- [ ] `PRAYERTRAY_ZDEBUG=1` log shows no `ShowWindow` calls for pill when OFF.

---

## Risk Order (why this sequence)

1. **Config + App lifecycle first** — single decision (`build_widget` early-return + timer gating) invalidates all downstream work if wrong. Settings UI is just a control surface for the same flag.
2. **Settings UI second** — depends on config shape from T1, but independent of T2 implementation details.
3. **Integration last** — verifies the two halves meet; no code changes expected.