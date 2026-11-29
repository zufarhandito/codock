# Feature 20 — Multi-Monitor Edge Snapping, Angler's Almanac UX Polish, Extended Focus History & Maple Vale Wildlife Micro-Interactions

> **Milestone:** Desktop Ergonomics & Cozy Polish Pack (Feature 20)  
> **Status:** Complete (45/45 unit tests pass, 0 compiler warnings, 142/142 sprites verified, visually QA'd)  
> **Primary Modules:** `src/core/dock.rs`, `src/core/state.rs`, `src/platform/windows.rs`, `src/renderer/almanac_ui.rs`, `src/renderer/ui.rs`, `src/renderer/maple_vale.rs`, `src/main.rs`

---

## 1. Overview & User Value

Feature 20 delivers four high-impact desktop ergonomics and cozy interaction upgrades with **zero new Cargo crates**, **zero extra PNG assets**, and **0 MB extra RAM**:

1. **Multi-Monitor Edge Snapping (`src/core/dock.rs` + `src/platform/windows.rs`):** Drag and dock Codock magnetically to **any edge of any connected monitor** (including left/negative-X monitors, vertical stacks, and ultrawide displays), persist the active monitor via `SettingsData::dock_monitor_origin`, adapt the Bottom Taskbar Promenade width to that monitor, center Angler's Almanac on Codock's monitor, and gracefully fall back to the primary display if an external monitor is unplugged.
2. **Angler's Almanac UX Polish (`src/renderer/almanac_ui.rs` + `src/platform/windows.rs`):**
   - **Zone-Aware Mouse Wheel Ergonomics:** Scrolling over the Calendars card scrolls calendars, over the Selected Day Inspector scrolls day events, over the Month Grid steps months, and over the Week Grid scrolls hourly slots (with a live vertical scroll thumb track).
   - **Keyboard Shortcuts & Double-Click:** `M` (Month), `W` (Week), `H` (Focus Heatmap), `T` (Today), `N` (New Event), `S` (Sync), `Up`/`Down` (week-step in Month / hour-scroll in Week), `PageUp`/`PageDown` (step period), `Shift+Tab` (reverse field navigation in Event Editor), and double-clicking any Month day cell (`CS_DBLCLKS`) immediately opens `+ NEW` on that date.
   - **Recurring Event Single-Instance vs. Series Clarity:** Displays `[R]` / `R:` tags on recurring events across Month, Week, and Day Inspector views, upgrades the Recurring Confirm modal with event title + occurrence date + explicit single-date vs. all-repeats descriptions & destructive terracotta warning, and posts a clear scope confirmation notice on save/delete.
3. **Extended Focus History (`FOCUS -> STATS` Paging & Almanac Monthly Focus Heatmap):**
   - **`FOCUS -> STATS` Week Paging:** Interactive `<` / `>` buttons navigate back up to 12 weeks (~90 days of recorded history) with dynamic date-range labels (`LAST 7D` / `Nov 15-21`).
   - **Monthly Focus Heatmap in Angler's Almanac:** Clickable `[HEAT]` button (or `H` key) transforms the Month Grid into a 4-tier botanical focus-intensity heatmap (`0m`, `1–24m`, `25–59m`, `60–119m`, `120m+`) strictly using `Cozy Riverbank 24`, complete with per-day focus duration readouts, subtle bottom event pips, and a bottom legend + monthly total bar.
4. **Maple Vale Roaming Wildlife Micro-Interactions (`src/renderer/maple_vale.rs` + `src/core/state.rs`):** Clicking the strolling **Spotted Autumn Stag Deer** (`PetMapleDeer`) or trotting **Cozy Red Fox** (`PetMapleFox`) triggers a joyful mini-hop, crisp `5×5` floating pixel heart + twinkling sparkles, gentle chime, and an off-cooldown zero-stress cozy bonus (`+3C`, plus a 35% foraging chance for `+1 Driftwood` or `+1 River Moss` from the Red Fox).

---

## 2. Functional Behavior & Rules

### A. Multi-Monitor Edge Snapping
- **Win32 Enumeration:** `enumerate_monitors()` uses `EnumDisplayMonitors` + `GetMonitorInfoW` (`rcWork`) to capture all active monitor work areas, including negative virtual-desktop coordinates.
- **Target Selection:** `detect_drop_edge_multi()` selects the monitor under the cursor via `select_monitor_for_point()` (falling back to nearest work area when hovering over a taskbar or border, or largest window overlap via `select_monitor_for_rect()`), then runs magnetic snapping (`SNAP_THRESHOLD_PX = 36`, `TOP_RIGHT_SAFE_MARGIN_PX = 148`) relative to that monitor's own edges.
- **Persistence & Unplug Resilience:** `SettingsData::dock_monitor_origin: Option<[i32; 2]>` (`#[serde(default)]`) stores the docked/floating monitor's `[left, top]` origin. `resolve_monitor_by_origin()` matches exact origin or tolerates minor taskbar/DPI work-area shifts, and cleanly falls back to the primary monitor if the external monitor was disconnected.
- **Almanac & Reset Behavior:** `open_almanac()` centers on Codock's active monitor; toggling Almanac `1x`/`2x` clamps to `work_area_for_hwnd(win.hwnd)`; Tray `Reset Position` returns Codock to the primary monitor's Bottom edge (`dock_monitor_origin = None`).

### B. Angler's Almanac UX & Monthly Focus Heatmap
- **Zero-Overlap Layout Geometry:** Month Grid rows tightened cleanly to `row_h = 38` (`y = 38..266`) and Week View to `WEEK_HOUR_H = 19` (`y = 55..264`), leaving a dedicated, unobstructed bottom strip (`y = 268..280`) for active notices, the 5-tier Focus Heatmap Legend + Monthly Total, or subtle keyboard shortcut hints.
- **Heatmap Tiers (`Cozy Riverbank 24`):**
  - `0m`: `CREAM_PAPER` (in-month) / `PARCHMENT_MID` (out-of-month)
  - `1–24m`: `HONEY_GLOW`
  - `25–59m`: `SPROUT_TIP`
  - `60–119m`: `SAGE_LEAF`
  - `120m+`: `PINE_BASE` (automatically switches text to `CREAM_PAPER` / `HONEY_GLOW`)
- **Stale Text Fix:** Updated offline notice text from `"Connect Google in USER tab"` to `"Connect Google in SETUP -> ACCOUNT"`.

### C. Weekly Focus History Paging (`FOCUS -> STATS`)
- `GameState::stats_week_offset` (`0..=12`) shifts the 7-day bar chart window backward in 7-day increments (`cycle_stats_week(-1)` / `cycle_stats_week(1)`).
- `weekly_focus_bars_for_offset()` reads `daily_focus_minutes` with automatic fallback to `focus_stamps * 25` for legacy days, marking `is_today` strictly when `date == today`.

### D. Maple Vale Wildlife Micro-Interactions
- Works in both **Tall `180×135` Peek Mode** and **Cropped `180×90` Expanded Mode** (hit rects and floating heart bursts are clipped strictly to `[min_y, max_y)`).
- **Anti-Spam & Zero-Stress:** Clicking during cooldown (`45s` normal / `6s` `--fast-demo`) still plays the cute hop + floating heart animation and cozy toast without coin farming. Respects Meeting Stealth.

---

## 3. Architecture & Code Map

| File | Key Additions |
|---|---|
| `src/core/dock.rs` | `WorkArea::{origin, contains_point, distance_sq_to_point, clamp_window_pos}`, `select_monitor_for_point`, `select_monitor_for_rect`, `resolve_monitor_by_origin`, `detect_drop_edge_multi` |
| `src/core/state.rs` | `SettingsData::dock_monitor_origin`, `set_dock_edge_on_monitor`, `stats_week_offset`, `focus_minutes_for_day`, `cycle_stats_week`, `weekly_focus_bars_for_offset`, `weekly_focus_range_label`, `monthly_focus_summary`, `maple_deer_*` / `maple_fox_*` timers, `pet_maple_deer`, `pet_maple_fox` |
| `src/platform/windows.rs` | `enumerate_monitors`, `work_area_for_hwnd`, `AppRuntime::active_work`, multi-monitor drag/drop & Almanac centering; Almanac `CS_DBLCLKS`, `WM_LBUTTONDBLCLK`, zone-aware `WM_MOUSEWHEEL`, `Shift+Tab`, `Up`/`Down`/`PgUp`/`PgDn`, single-key shortcuts |
| `src/renderer/almanac_ui.rs` | `AlmanacState::heatmap_mode`, `AlmanacAction::{ToggleHeatmap, MoveSelectedDay}`, `heatmap_cell_bg`, `[HEAT]` toggle & legend bar, Week scrollbar track, `[R]`/`R:` recurring tags, upgraded Recurring Confirm modal, `handle_almanac_shift_tab`, `handle_almanac_wheel`, `handle_almanac_shortcut` |
| `src/renderer/ui.rs` | `UiAction::{CycleStatsWeek, PetMapleDeer, PetMapleFox}`, `< [LAST 7D / Date Range] >` paging controls in `FOCUS -> STATS` |
| `src/renderer/maple_vale.rs` | `draw_wildlife_heart_burst`, clickable `PetMapleDeer` & `PetMapleFox` hit rects + joyful mini-hop animations |
| `src/main.rs` | New preview dumps (`rust_almanac_heatmap_2x.png`, `rust_almanac_recurring_2x.png`, `rust_maple_vale_wildlife_pet_2x.png`) + unit tests #42–#45 |

---

## 4. Persistence & Backward Compatibility

- `SettingsData::dock_monitor_origin: Option<[i32; 2]>` uses `#[serde(default)]` (`None` = primary monitor) — 100% backward compatible with all legacy `save.json` files.
- Focus history and monthly heatmap read existing `SaveData::daily_focus_minutes` and `SaveData::focus_stamps` with zero schema breaking changes.

---

## 5. Automated Tests & QA Verification

- **Unit Test #42:** `test_feature20_multi_monitor_edge_snapping_and_unplug_fallback` — simulates 3-monitor virtual desktop (negative-X left monitor, primary 1080p, right 2560p ultrawide), seam dragging, Top-Right caption safety margin on secondary display, ultrawide Promenade width, `dock_monitor_origin` persistence, and graceful unplug fallback.
- **Unit Test #43:** `test_feature21_almanac_ux_scroll_shortcuts_and_recurring_scope` — verifies zone-aware wheel scrolling across all 4 Almanac zones, single-key shortcuts (`M`/`W`/`H`/`T`/`N`), `Shift+Tab` reverse editor cycle, recurring single-instance vs. series confirmation modal & notices, and strict hard binary alpha.
- **Unit Test #44:** `test_feature22_focus_history_week_paging_and_almanac_heatmap` — verifies `<`/`>` weekly history paging, dynamic date ranges, `monthly_focus_summary`, and 4-tier Almanac Focus Heatmap rendering with strict hard binary alpha.
- **Unit Test #45:** `test_feature23_maple_vale_wildlife_pet_micro_interactions` — verifies clickable Stag Deer & Red Fox in Peek (`180×135`) and Expanded (`360×240`), heart/sparkle animation timers, `+3C` bonus & anti-spam cooldown, and strict hard binary alpha.
