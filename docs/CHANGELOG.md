# Changelog

All notable changes to PrayerTray are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/).

## [1.2.2] - 2026-12-14

### Fixed
- **The tray icon skipped the waning crescent** — `moon_8.ico` shipped as a byte-identical copy
  of `moon_7.ico`, so days 22-30 all drew the last-quarter moon and the icon jumped straight from
  a half moon to the new moon at the end of the month. `moon_8.ico` is now a real waning crescent
  (the waxing crescent mirrored, lit on the left like the phase it follows), and the eight phases
  are spread evenly over the 30-day month (4,4,3,4,4,4,3,4 days) instead of the last bucket
  running nine days.

## [Unreleased]

## [1.2.3] - 2026-12-14

### Changed
- **The taskbar pill lost its solid background** — the capsule is now fully transparent, so it
  sits naturally on a clear or custom taskbar instead of looking like a grey block. Only the text
  and the icon are painted; the text carries a subtle 1px shadow so it stays readable on bright or
  busy wallpapers. Hovering the pill shows a faint rounded tint for a moment, which is also the
  only visible hint of where the pill sits.
- **The whole pill is clickable** — with no visible background it matters that the gaps between
  letters still respond, so the window keeps a rectangular hit area covering the entire capsule:
  left-click opens the popup, right-click opens the menu, and dragging works anywhere on the pill,
  not just on glyphs.

### Fixed
- **The pill jumped to the top-left of the screen** — the transparent-painting rewrite let the
  window reposition itself to (0,0) on every repaint. It now stays anchored in the taskbar strip,
  including after drags, DPI changes and monitor moves.

## [1.2.1] - 2026-12-03

### Added
- **The taskbar pill can be switched from the tray icon too** — the right-click menu now has
  a "Show pill in taskbar" entry with the standard Windows checkmark, mirroring the
  Settings -> Appearance switch. Same setting either way, so the choice is remembered.
- **A compact text-only times panel when the pill is off** — left-clicking the tray icon used to
  have nothing to anchor its popup to once the pill was hidden. It now opens a narrow, text-only
  panel just above the clock on the monitor that holds your taskbar: city, date, the optional
  Hijri date / event / fast lines, all six times with the next prayer in bold, and the countdown
  as a plain line. With the pill on, the popup is exactly as before.

### Fixed
- **Settings showed placeholder text instead of names** — the "Use 24-hour clock" and
  "Show taskbar widget" switches appeared as their internal codes (`chk.use24`, `chk.showWidget`).
  The text table is searched by binary search, which only works when the entries are in key order;
  newly added entries had been appended out of order. The whole table is now in key order, and a
  guard keeps the other labels that had silently fallen back to English working again.
- **The pill stayed empty after switching it off and back on** — turning the pill back on rebuilt
  the window but did not hand it its prayer times until the next background refresh, which took up
  to 20 seconds. It now fills with the times immediately.

## [1.2.0] - 2026-12-03

### Added
- **The taskbar pill can be turned off entirely** — a new "Show taskbar widget" switch in
  Settings -> Appearance. Off means the pill window is not created at all (no taskbar presence,
  no reposition/watch timers); the tray icon, its info/tooltip, and all prayer-time reminders and
  notifications keep working exactly as before. Existing installs default to on, so nothing changes
  until you switch it off.

### Fixed
- **In-app update check no longer misreports the version** — the "dev build" test treated any
  version `<= 1.0.0` as a non-updating dev build, so a genuine v1.0.0 install could never
  self-update and reported itself as `v0.0.0`. Only the `0.0.0` default (and pre-1.0 dev builds)
  is now treated as dev; v1.0.0 and later compare and update normally.

## [1.1.0] - 2026-11-28

### Fixed

- **Pill returns to its locked monitor after sleep/wake**: the monitor was remembered by the
  GDI slot name (`\\.\DISPLAY2`), which Windows reassigns when the display stack re-inits on
  wake — the lookup then missed and the pill silently fell back to the primary monitor.
  The monitor is now identified by its stable hardware identity (the friendly name / device
  path Windows itself shows in display settings), with the old GDI name kept as a fallback
  for existing configs. Wake also re-asserts the pill's position (position-only, the
  z-order choke point is untouched), drag-to-move rebinds the saved identity, and the
  settings-OK rebuild check now compares resolved monitors instead of raw slot names.
- **Portable outputs renamed to the product name**: `make-portable.ps1` staged
  `PrayerTray-portable/`, `PrayerTray-portable-win-x64.zip` and `PrayerTray-win-x64.exe`
  under `dist\`; all three are now `RustyPrayerTray-*`. Settings data location unchanged.

- **Self-update could destroy the installed exe**: the update download was staged under
  `RustyPrayerTray-new.exe` while the swap looked for `PrayerTray-new.exe`, so the rename
  always failed after the running exe had been renamed to `.old`, and no path restored it —
  the next launch deleted the `.old` backup, leaving nothing to start. One shared filename
  constant now covers both sides, and every failure path restores the original exe before
  reporting.
- **Nightly UI-thread stalls after Isha**: with no prayer left for today, the countdown asked
  the network for tomorrow's times — synchronously, on the window thread, every 20 s until
  midnight (up to an 8 s freeze per tick, late or lost azan if a prayer minute fell inside
  one). Tomorrow's times now come from the already-cached month array, and on the last day of
  a Gregorian month from today's array; the after-Isha path performs no I/O at all.
- **Prefetch no longer evicts the offline cache**: the next-month background prefetch now
  saves its response, so month-end recomputes no longer cache-miss and refetch.

### Added

- **Islamic events are back**: the Religious → "Show Islamic events" checkbox now works. The
  popup shows the day's event — Islamic New Year, Ashura, Mid-Sha'ban, Ramadan begins,
  Laylat al-Qadr, Eid al-Fitr, Day of Arafah, Eid al-Adha — translated in all six languages,
  computed offline from the Hijri month number and day already present in the API response.
  The line follows the Maghrib rollover like the Hijri date does, and it stays **empty**
  whenever the Hijri date is not verified against real calendar data — the app never asserts
  a religious date it is not sure of.

### Removed

- Dead code from the C# port era: `TZ_SYSTEM`, `find_today`, `taskbar_visible`,
  `tick_count64`, `today_key`, `day_key_offset`, `utc_offset_hours`, `set_default_icon`,
  `clear_icon` (≈85 lines, zero callers).

- **Multi-monitor fullscreen z-order bleed**: with a fullscreen app on Monitor A, clicking the
  taskbar on Monitor B no longer pops the pill over the game. Full write-up:
  [docs/ZORDER_POSTMORTEM.md](docs/ZORDER_POSTMORTEM.md).
  - Z-order is now **stateless**: `WS_EX_TOPMOST` + taskbar ownership are set once at creation
    and never toggled (all `HWND_NOTOPMOST` band switches removed) — this also fixes the pill
    falling *behind* the Win11 XAML taskbar.
  - Fullscreen detection switched to a per-monitor **occupancy predicate**
    (`is_fullscreen_on_monitor`): a visible root window whose rect contains the monitor bounds,
    excluding shell/self/owned/DWM-cloaked windows — completely focus-independent.
  - All pill visibility funnels through one choke point (`Widget::update_visibility`,
    edge-triggered latch) — the only `ShowWindow` path for the pill.
  - Taskbar-click burying fixed by re-asserting the top of the band (`raise()`:
    `HWND_TOPMOST` with `NOMOVE|NOSIZE|NOACTIVATE`) instead of toggling z-order.
  - Removed the dead foreground-based `is_fullscreen_app_on`.

### Added

- **Aladhan API prayer times**: the current month is cached to `%APPDATA%\PrayerTray\cache.json`
  (valid for 7 days; stale cache serves when offline), and the tooltip shows the Hijri date from
  the API response.
- **Calculation-method dropdown** (Settings → Location): Diyanet (default), MWL, ISNA, Umm
  al-Qura, Egyptian General Authority, University of Karachi, Moonsighting Committee. Changing it
  invalidates the cache and re-fetches immediately; the method is now part of the cache key.
- **Hijri rollover at Maghrib**: the displayed Hijri date, moon-phase tray icon, and popup flip at
  Maghrib (the Islamic day start), not midnight. The date is taken from tomorrow's entry in the
  cached month array after Maghrib, with a next-month pre-fetch on the last two days of the
  Gregorian month as a safety net (`App::get_current_hijri_date`).
- **Moon-phase tray icon** derived from the API's Hijri day number via the 8-phase lunar
  mapping (`moon_1`…`moon_8`: day 1-2 new, 3-6 waxing crescent, 7-8 first quarter, 9-12 waxing
  gibbous, 13-15 full, 16-18 waning gibbous, 19-21 last quarter, 22-30 waning crescent).
- **Daily prayer icon** on the pill, following the day's arc (night / sunrise / midday /
  sunset), scaled to text height and swapped at most 4x/day.
- 1 s visibility watchdog timer (`TIMER_WATCH`) that self-heals fullscreen transitions which
  fired no win-event, plus a visibility evaluation at pill creation.
- `PRAYERTRAY_ZDEBUG=1` env var: appends every pill hide/show transition (trigger event +
  covering window class) to `%TEMP%\prayertray_zdebug.log`.

### Changed

- Settings UI overhaul: Location (City, Lat/Long, Detect, Pick Map, **Refresh Data Now**,
  Calculation Method), Appearance (Language, Theme, Font, Font Size, Widget Side/Gap/Monitor,
  24-hour clock, Hide over Fullscreen), Religious (Hijri date, Islamic events, Sunnah fast
  & Friday reminders), Notifications (rich toasts, reminders, sounds, azan, mute-when-busy).
- Pill renders a single hardcoded layout — **Daily icon + Name + Countdown** (the daily icon is
  always shown; the old "Taskbar pill icon" toggle and the layout picker were removed) — with
  offline GDI+ rendering to a buffer and a pure bitblt paint.
- Performance: tooltip and icons update only on actual changes; timer interval 15 s → 20 s;
  countdown redraw guarded by an equality check.
- i18n: removed dead strings, fixed `card.*` ordering for binary-search lookup, added
  `card.system` / `card.trayIcons`.
- Build: serde features trimmed; `make-portable.ps1` builds release and copies to `dist/`.

### Removed

- **Offline calculation engine**: `src/calc/*` (PrayTimes engine, Umm al-Qura Hijri
  conversion, Islamic events, data tables) and its config fields (`method`, `asr`,
  `high_lats`, `hijri_adjust`, `timezone_hours`, imsak adjust) and methods
  (`calc_method()`, `asr_juristic()`, `high_lat()`, `time_adjust()`, `resolve_timezone()`,
  `Offsets`). The six per-prayer ± minute adjustments remain.
- **Network meters** (download/upload speed, ping, per-day data usage, CPU/memory, VPN
  tunnel marker) and their backing services and `native/net.rs` adapter layer — the pill is
  prayer-only now.
- Settings: the Calculation tab, the pill-layout dropdown (single layout by design), the
  daily-icon / moon-icon / tray-icon checkboxes, the Hijri-date adjuster, and the settings
  font-size option.
- Stale test suites (`net_logic`, `calc_reference`, `config_roundtrip`) and their fixtures —
  they targeted the removed offline engine and net-meter services.
- `WHEN-BROKEN.txt` — its content now lives in
  [docs/ZORDER_POSTMORTEM.md](docs/ZORDER_POSTMORTEM.md) and
  [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).
