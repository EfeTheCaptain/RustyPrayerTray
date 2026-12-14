# Permanent Transparent Capsule — Specification

## 1. Goal
Remove the solid capsule background entirely. The widget becomes a transparent rounded-rect overlay showing only text, icon, and urgency-coloured countdown. No settings toggle, no config field — permanent for all users, all themes.

---

## 2. Transparency Mechanism: `WS_EX_LAYERED` + `UpdateLayeredWindow` (per-pixel alpha)

**Decision:** Replace the `WM_PAINT` → `BeginPaint` → `draw_bitmap` path with `UpdateLayeredWindow` driven from the existing render tick.  
**Justification:**
- **Text antialiasing quality:** Current `TextRenderingHintClearTypeGridFit` produces sub-pixel ClearType edges that blend text colour with background. Colour-key (`LWA_COLORKEY`) leaves coloured fringes on those edges because blended pixels ≠ the key colour. Per-pixel alpha preserves ClearType correctly.
- **Code churn:** Contained to `widget.rs` (window creation, render/present, hit-test region). The offscreen GDI+ bitmap already uses `PixelFormat32bppARGB`; we convert it to an `HBITMAP` via `GdipCreateHBITMAPFromBitmap` and hand that to `UpdateLayeredWindow` — ~60 lines changed.
- **Perf budget:** 200×32 px @ 20 s cadence + hover repaints. HBITMAP copy is ~25 KB, trivial.

**Exact changes:**
| Location | Change |
|----------|--------|
| `Widget::new` (line 164) | Add `WS_EX_LAYERED` to `ex_style` |
| `Widget::new` | Remove `WM_ERASEBKGND` handler (line 709) — layered windows ignore it |
| `render_buffer` (line 626) | After drawing, call new `present()` instead of storing buffer + `invalidate()` |
| `present()` (new) | `GdipCreateHBITMAPFromBitmap` → memory DC → `UpdateLayeredWindow(hwnd, ..., ULW_ALPHA, blend={SourceConstantAlpha=255, AlphaFormat=AC_SRC_ALPHA})` → cleanup |
| `update_region` (line 604) | **Keep** `SetWindowRgn` for hit-testing (click/drag only on rounded area). Visual shape comes from fully transparent bitmap (alpha=0 everywhere) — only text, icon, and hover tint have alpha &gt; 0. |
| Hover handlers (lines 735-748) | Call `render_buffer()` → `present()` directly (no `invalidate`) |
| `rerender` / `render_tick` callers | Same — call `present()` at end of `render_buffer` |

**Functions/messages added/removed:**
- **Removed:** `paint()`, `invalidate()`, `WM_ERASEBKGND` handler, buffer field `buffer: Option<Bitmap>` (replaced by transient HBITMAP in `present()`)
- **Added:** `present()` method, `BLENDFUNCTION` setup, `GdipCreateHBITMAPFromBitmap` call

---

## 3. Hover Feedback: Faint Translucent Tint

**Decision:** On hover, draw a 10 % opacity rounded-rect fill over the entire capsule — white for dark-theme palettes (`is_dark=true`), black for light-theme palettes (`is_dark=false`). No text colour shift.

**Implementation:** In `render_buffer`, draw tint FIRST (under text/icon), then text/icon on top:
```rust
if self.hover {
    let tint = if pal.is_dark { argb(26, 255, 255, 255) } else { argb(26, 0, 0, 0) }; // 10% ≈ 26/255
    let r = self.s(8.0);
    g.fill_rounded(&SolidBrush::new(tint), rectf(0.0, 0.0, wf, hf), r as f32);
}
// THEN draw text/icon
```
`fill_rounded` already exists in `gdip.rs` (line 232).

**Residual risk:** On very busy wallpapers the 10 % tint may be barely noticeable. Acceptable — hover is a secondary affordance; click/drag still works.

---

## 4. Text Contrast Safeguard: Subtle Text Shadow

**Decision:** Draw all text twice — first a 1 px offset shadow at 50 % opacity (black for dark themes, white for light themes), then the primary text. No theme-aware colour adjustment.

**Implementation:** In `render_buffer`, wrap each `draw_string` call:
```rust
fn draw_text_shadowed(g: &Graphics, s: &str, font: &Font, brush: &SolidBrush, rect: RectF, fmt: &StringFormat, pal: &Palette) {
    let shadow_colour = if pal.is_dark { argb(128, 0, 0, 0) } else { argb(128, 255, 255, 255) };
    let shadow = SolidBrush::new(shadow_colour);
    let mut r = rect; r.X += 1.0; r.Y += 1.0;
    g.draw_string(s, font, &shadow, r, fmt);
    g.draw_string(s, font, brush, rect, fmt);
}
```
Applied to: name, countdown (urgency colour), icon not affected.

**Residual risk:** On extreme wallpaper colours (e.g., mid-grey) contrast may still dip. Shadow lifts readability ~95 % of cases; full outline would be heavier churn. Acceptable.

---

## 5. Hit-Testing: Keep `SetWindowRgn`

**Decision:** Retain `CreateRoundRectRgn` + `SetWindowRgn` (line 607-608). The region defines the clickable/draggable area. Per-pixel alpha handles visual transparency; the region handles input transparency. They align because the bitmap's only non-zero-alpha pixels form a rounded rect (text/icon area and hover tint); no background fill exists.

**Change in `render_buffer`:** Remove `g.clear(...)` entirely. Bitmap starts fully transparent (alpha 0 everywhere). Only text, icon, and hover tint (when hovered) have alpha &gt; 0. The region defines the clickable/draggable area; transparent corners outside the rounded rect are simply not painted — clicks there fall through outside the region.

---

## 6. Other Visual Elements — Confirmation

| Element | Current Code | Works Transparently? | Notes |
|---------|--------------|---------------------|-------|
| Daily icon (`draw_bitmap_rect`) | Line 649/664 | **Yes** — icon has its own alpha |
| Urgency-coloured countdown | Line 640, 660/675 | **Yes** — text with shadow |
| Name text | Line 657/672 | **Yes** — text with shadow |
| RTL layout | Lines 646-660 | **Yes** — unchanged logic |
| Popup window | Separate `WS_EX_TOOLWINDOW \| WS_EX_TOPMOST` window | **Untouched** — separate HWND, not layered |
| Settings window | Separate window | **Untouched** |
| Tray icon / toasts | Separate | **Untouched** |

---

## 7. Acceptance Criteria (Done When)

### Build Gate
- `cargo build --release` succeeds (no new dependencies)

### Visual Checks (all 6 themes: Auto→Dark, Auto→Light, Dark, Light, Midnight, Slate, Warm)
- [ ] Capsule background fully transparent — taskbar colour/wallpaper shows through
- [ ] Rounded corners visually correct (no square corners, no fringing)
- [ ] Text readable on dark taskbar (Dark, Midnight, Slate, Warm themes)
- [ ] Text readable on light taskbar (Light theme)
- [ ] Hover tint appears (10 % white on dark themes, 10 % black on Light)
- [ ] No coloured fringes on text edges (ClearType preserved)

### Interaction Checks
- [ ] Left-click opens popup
- [ ] Right-click opens menu
- [ ] Drag moves capsule (locked/unlocked)
- [ ] Drag constrained to taskbar strip (no off-screen loss)
- [ ] Hover enter/leave repaints correctly (tint appears/disappears)

### Regression Checks
- [ ] Tray icon updates (moon phase, daily icon)
- [ ] Prayer-time notifications fire (azan/reminder/toast)
- [ ] Settings dialog opens, all tabs work
- [ ] Popup (pinned/unpinned) positions correctly relative to capsule
- [ ] Fullscreen hide/show still works (watchdog + hooks)
- [ ] Multi-monitor: capsule follows taskbar owner monitor on drag
- [ ] `PRAYERTRAY_ZDEBUG=1` log shows no spurious hide/show

### Performance
- [ ] Idle CPU unchanged (verify with Task Manager / `typeperf`)
- [ ] No memory leak (observe 10 min run, `render_buffer` creates/frees HBITMAP each frame)

---

## 8. File-Level Task Decomposition

| Task | File | Seam / Signature | Acceptance | Out of Scope |
|------|------|------------------|------------|--------------|
| **T1: Window style + layered init** | `rust/src/ui/widget.rs` | `Widget::new` — add `WS_EX_LAYERED`; remove `WM_ERASEBKGND` arm | Window created layered; no erase-bg flicker | — |
| **T2: Transparent bitmap + text/icon draw** | `rust/src/ui/widget.rs` | `render_buffer` — remove `g.clear`; bitmap starts fully transparent (alpha 0). Draw text/icon; hover tint drawn first (under) if `self.hover` | No background painted; only text/icon/tint have alpha &gt; 0 | — |
| **T3: Present via UpdateLayeredWindow** | `rust/src/ui/widget.rs` | New `present(&self)` method; called at end of `render_buffer`, hover handlers | `UpdateLayeredWindow` succeeds; capsule visible; no WM_PAINT path used | — |
| **T4: Text shadow** | `rust/src/ui/widget.rs` | Helper `draw_text_shadowed` used for name + countdown | All text has 1 px 50 % shadow; no double-draw artifacts | Icon, urgency colour logic unchanged |
| **T5: Hover tint** | `rust/src/ui/widget.rs` | In `render_buffer` after text: `if hover { fill_rounded(tint, ...) }` | Tint appears on hover, vanishes on leave; 10 % opacity per theme | — |
| **T6: Hit-test region retained** | `rust/src/ui/widget.rs` | `update_region` unchanged | Click/drag only on rounded area; no clicks through transparent corners | — |
| **T7: Cleanup dead code** | `rust/src/ui/widget.rs` | Remove `buffer` field, `paint()`, `invalidate()`, `WM_ERASEBKGND` arm | `cargo check` clean; no unused code warnings | — |

**Dependencies:** T1 → T2 → T3 (sequential). T4, T5, T6 can be done in parallel after T2. T7 last.

**Parallel batches:**
- Batch 1 (seq): T1 → T2 → T3
- Batch 2 (parallel after T2): T4, T5, T6
- Batch 3: T7

**Single gate command:** `cargo build --release && cargo test` (existing tests in `theme.rs` cover palette/urgency logic)

---

## 9. Assumptions (Explicit — Require User Confirmation)

| # | Assumption | Tag |
|---|------------|-----|
| A1 | Text/icon colours stay theme-driven today (no new palette entries) | `[assumed]` |
| A2 | Hover feedback = faint translucent tint (10 % white/black) — not text colour shift | `[assumed]` |
| A3 | All 6 themes in scope (Auto/Dark/Light/Midnight/Slate/Warm) | `[assumed]` |
| A4 | Text shadow (1 px, 50 % opacity) is the only contrast safeguard — no outline, no theme-aware recolour | `[assumed]` |
| A5 | `SetWindowRgn` kept for hit-testing; visual rounded corners from alpha | `[assumed]` |
| A6 | Popup, settings, tray, toasts are separate windows — untouched | `[assumed]` |
| A7 | No config field / checkbox added (user said permanent) | `[decided]` |

---
**If any `[assumed]` item is incorrect, reply with the corrected decision and I will update the spec.**