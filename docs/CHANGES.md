# Change Log (incoming requests)

Append-only intake of user requests before spec/implementation.

## 2026-12-03 — Update check reports v0.0.0 (BUG)
USER SAID: "Check for update returns, you're running the latest version v0.0.0"
UNDERSTOOD AS: The in-app update check compares the running version against the latest release and concludes "up to date", but the running version is reported as `v0.0.0` instead of the real version (1.0.0/1.1.0). The version constant is not baked into the exe (or the comparison is wrong), so the update check is a no-op and the user cannot pull the sleep/wake fix.
ASSUMED: v0.0.0 is the fallback default when the build-time version is absent; needs code trace to confirm where the version comes from and how the comparison works.

## 2026-12-03 — Make the taskbar pill toggle-able (FEATURE)
USER SAID: "Make Taskbar widget pill completely toggle-able in the settings. Tray icon and info and prayer time reminders should remain."
UNDERSTOOD AS: Add a Settings toggle that fully hides/shows the taskbar pill widget. Tray icon, tray info, and prayer-time reminders must keep working regardless of the pill's on/off state.
ASSUMED: "Completely toggle-able" = a persistent on/off setting; when off the pill is not rendered/positioned and consumes no taskbar presence; when on it behaves exactly as today. Needs planner spec.

## 2026-12-03 — Tray right-click toggle for the pill (FEATURE)
USER SAID: "add, \"Show pill in taskbar\" also in the right click context menu of the tray icon right click, with a toggleable check character (not emoji)"
UNDERSTOOD AS: Add a menu item in the tray icon's context menu that toggles the same `show_widget` setting, showing a standard Windows menu checkmark (MF_CHECKED), mirroring the existing "Lock pill position" item.
ASSUMED: The "✔️ character (not emoji)" request means the native Windows menu checkmark, which the app already uses for two other items. Done in `9e9427c`.

## 2026-12-03 — Compact text-only popup when the pill is off (FEATURE)
USER SAID: "When user left clicks on the tray icon AND the widget is toggled off, a compact, text only version of \"show times\" pops up over the taskbar info window. When the widget pill is on, it already launches the \"show times\" upon left click over the tray icon, no changes needed."
UNDERSTOOD AS: With the pill OFF, a tray left-click must show a compact, text-only prayer-times panel positioned above the taskbar's tray/clock area (the pill, which normally anchors the popup, does not exist). With the pill ON, nothing changes.
ASSUMED: "Text only" = no rounded highlight fills, no accent bar, no countdown chip, no pin control; the next prayer is indicated by bold accent text instead. The panel keeps city/date and the optional Hijri date, event and fast lines, plus a plain countdown line. Placement derives from live taskbar + monitor geometry — no hardcoded coordinates or monitor names.

## 2026-12-03 — Pill toggle off→on leaves widget stuck on "loading..." (BUG)
USER SAID: "right click, Show pill in taskbar, toggle off and then on doesn't survive the widget working state. It gets stuck in \"loading...\""
UNDERSTOOD AS: Toggling the taskbar pill OFF then back ON via the tray menu does not restore a working widget; the recreated widget shows "loading..." indefinitely instead of the prayer times.
ASSUMED: The widget is destroyed on OFF and rebuilt on ON, but the data population/refresh that fills it only runs once at startup, so the rebuilt widget never receives its data. Needs code trace to confirm.

## 2026-12-09 - Tray icon shows the last quarter on the 29th of the Hijri month (BUG)
USER SAID: "One problem, it's 29th day of the hijri month and the tray icon is wrong." / "It's showing as last quarter lunar. However we're almost at the new moon. It completely skipped waning crescent. A couple of minutes later it will be new moon." / "apply the asset, moon_8.ico (proposed) is correct. Current one is wrong. Also rearrange the gaps equally. 8-9 days for the last icon is unfair and wrong."
UNDERSTOOD AS: The moon-phase tray icon must show the waning crescent during the closing days of the month, and no single phase may hold the icon for a third of the month.
ASSUMED: Root cause found by asset diff: `moon_8.ico` was a byte-identical copy of `moon_7.ico`, so days 22-30 all drew the last-quarter moon. Fix = replace `moon_8.ico` with a real waning crescent (`moon_2` mirrored horizontally inside the same ICO container/format/style) and split the 30-day month into eight even buckets (4,4,3,4,4,4,3,4 days). Maghrib rollover to day 1 (new moon) untouched. Guarded by the new `app::moon_tests`.