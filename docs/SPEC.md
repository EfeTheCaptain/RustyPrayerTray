# Taskbar Widget Toggle — Specification

## 1. Config Field

| Field | Type | Default | Serde | Back-compat |
|-------|------|---------|-------|-------------|
| `show_widget` | `bool` | `true` | PascalCase (`ShowWidget`) | Existing config files lack this key → serde default applies → `true` → current behavior preserved for all existing installs. |

Add to `AppConfig` in `rust/src/config.rs` after `lock_widget` (line 45 area):

```rust
pub lock_widget: bool,
pub show_widget: bool,          // NEW
pub language: String,
```

`Default` impl: `show_widget: true,`

No `sanitize()` change needed (bool clamps itself).

---

## 2. Settings UI

**Tab**: Appearance (page 1, index 1) — same tab as Widget Side, Widget Gap, Monitor, Hide on fullscreen.

**Placement**: Immediately after the existing "Hide on fullscreen" checkbox (`ID_HIDEFS`, line 446 in `settings.rs`).

**Label (English)**: `Show taskbar widget`  
**I18n key**: `chk.showWidget` (add to translation catalogs separately).

**Mirror pattern**: Exact clone of `ID_HIDEFS` checkbox — owner-drawn, same width (380), same `check_at` call, same live-preview wiring.

**New control ID**: `ID_SHOWWIDGET = 249` (next free after `ID_HIDEFS = 248`).

---

## 3. Precise Lifecycle

### 3.1 `build_widget()` (app.rs ~line 286)

```rust
fn build_widget(&mut self) {
    self.widget = None; // drop old window/hooks first
    if !self.cfg.show_widget {       // NEW: early exit when OFF
        return;
    }
    let mut w = Widget::new(self.hwnd, self.cfg.monitor_friendly_name.clone(), self.cfg.monitor_device_name.clone());
    w.anchor_right = !self.cfg.widget_anchor.eq_ignore_ascii_case("Left");
    w.offset = self.cfg.widget_offset;
    w.hide_on_fullscreen = self.cfg.hide_on_fullscreen;
    w.locked = self.cfg.lock_widget;
    self.widget = Some(w);
}
```

- When `show_widget = false`: `self.widget` stays `None`; no window created, no hooks installed, no taskbar parenting.

### 3.2 Timers

| Timer | Interval | Purpose | Runs when widget OFF? |
|-------|----------|---------|----------------------|
| `TIMER_DATA` (id 2) | 20 s | Prayer times, notifications, tray icon, tooltip, reminder sounds | **YES** — core app logic, independent of pill |
| `TIMER_POS` (id 1) | 30 s | Widget reposition / seconds countdown | **NO** — only serves the pill |
| `TIMER_WATCH` (id 3) | 1 s | Pill visibility watchdog (fullscreen self-heal) | **NO** — only serves the pill |

**Startup (`run()`)** — after `build_widget()`:

```rust
unsafe {
    SetTimer(Some(hwnd), TIMER_DATA, 20_000, None); // always
    if self.widget.is_some() {                      // NEW: conditional
        SetTimer(Some(hwnd), TIMER_POS, 30_000, None);
        SetTimer(Some(hwnd), TIMER_WATCH, 1_000, None);
    }
}
```

**Settings dialog (`run_settings()`)** — on `SettingsResult::Ok`:

```rust
// After live_preview() and before restarting timers:
let widget_was_some = self.widget.is_some();
let widget_now_some = self.cfg.show_widget; // because build_widget() respects it

if widget_was_some != widget_now_some {
    self.build_widget(); // creates or destroys live
}

unsafe {
    let _ = KillTimer(Some(self.hwnd), TIMER_POS);
    let _ = KillTimer(Some(self.hwnd), TIMER_DATA);
    let _ = KillTimer(Some(self.hwnd), TIMER_WATCH);
    SetTimer(Some(self.hwnd), TIMER_DATA, 20_000, None); // always
    if self.widget.is_some() {                            // NEW: conditional
        SetTimer(Some(self.hwnd), TIMER_POS, 30_000, None);
        SetTimer(Some(self.hwnd), TIMER_WATCH, 1_000, None);
    }
}
```

**Timer handlers** — already guard with `if let Some(w) = &mut self.widget` (`pos_tick`, `watch_tick`, `render_tick`, `update_tray_icon`). No change needed.

**Power broadcast (`WM_POWERBROADCAST`)** — already guards `if let Some(w) = self.widget.as_mut()`. No change.

**TaskbarCreated (`WM_TASKBAR_CREATED`)** — calls `self.build_widget()`; new logic handles OFF correctly.

### 3.3 Settings Apply Path (Live)

User toggles checkbox → `on_command` handles `ID_SHOWWIDGET` with `BN_CLICKED` → calls `live(|c| c.show_widget = v)` → `live_preview()` → **no widget action yet** (live preview only updates theme/widget props).

User clicks **Save** → `on_save()` → `collect()` writes `show_widget` → `run_settings()` sees `SettingsResult::Ok` → executes the block in 3.2 above → widget built/destroyed **immediately**, timers adjusted → pill appears/disappears without app restart.

---

## 4. Acceptance Criteria (Done When:)

1. **Default ON** — Fresh install and existing installs (config missing `ShowWidget`) show the pill.
2. **Immediate teardown** — Toggle OFF → Save → pill window destroyed, no HWND leaked, no taskbar slot occupied, `TIMER_POS`/`TIMER_WATCH` killed.
3. **Tray & reminders survive** — With pill OFF: tray icon present, tooltip updates, prayer-time notifications (adhan/reminder) fire, rich toasts/balloons work, `TIMER_DATA` still runs.
4. **Restore on configured monitor** — Toggle ON → Save → pill reappears on the monitor selected in settings (via existing `by_saved_name` ladder using `monitor_friendly_name` / `monitor_device_name`).
5. **No z-order law changes** — Pill still created with `WS_EX_TOPMOST` + taskbar ownership once; visibility only via `SW_HIDE`/`SW_SHOWNA` in `Widget::update_visibility`; no `SetWindowPos(..., HWND_NOTOPMOST)` introduced.

---

## 5. File-Level Task Decomposition

| Task | File | Seam / Signature | Acceptance | Out of Scope |
|------|------|------------------|------------|--------------|
| **T1: Config field** | `rust/src/config.rs` | Add `pub show_widget: bool` to `AppConfig` struct; `Default::default()` returns `true`; serde PascalCase. | Config loads/saves with `ShowWidget` key; missing key → `true`. | Translation catalog updates. |
| **T2: App lifecycle** | `rust/src/app.rs` | Modify `build_widget()`, `run()` timer setup, `run_settings()` Ok-path timer rebuild. | Widget created iff `show_widget`; `TIMER_POS`/`TIMER_WATCH` gated; live toggle works. | Popup positioning when widget absent (uses default rect — acceptable). |
| **T3: Settings UI** | `rust/src/ui/settings.rs` | Add `ID_SHOWWIDGET = 249`; checkbox in Appearance tab after `ID_HIDEFS`; `load_values()`/`collect()`/`on_command`/`sync_enabled` wiring. | Checkbox appears, reads/writes `cfg.show_widget`, live preview no-op (widget props unchanged), Save triggers live rebuild. | I18n key `chk.showWidget` (handled by separate localization task). |

**Dependencies**: T1 must land before T2 and T3. T2 and T3 can be done in parallel (separate files). No task shares a file.