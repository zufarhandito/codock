# Feature 09 — Magnetic Multi-Edge Smart Notch & Live Dynamic Activity Pill

> **Milestone:** UX / Window Architecture Upgrade  
> **Status:** Complete (Core Mechanics & Win32 Engine — Visual Skin Isolated for Future Redesign)  
> **Primary Modules:** `src/core/dock.rs`, `src/renderer/notch_ui.rs`, `src/platform/windows.rs`, `src/platform/tray.rs`, `src/core/state.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`

---

## 1. Overview & User Value

To keep Codock's riverbank diorama completely out of the user's way while working — yet always reachable in a glance — Codock now supports a **Magnetic Multi-Edge Smart Notch** system inspired by Dynamic Island & desktop edge-docking utilities:

- **Drop-Anywhere Magnetic Edge Snapping:** Drag Codock near **Top**, **Bottom (Taskbar)**, **Left**, or **Right** monitor edges and release → Codock smoothly slides (`ease_out_cubic`, `0.20s`) and locks flush against that edge. Drop it away from all edges → it stays **Floating/Pinned** (`180×90`) anywhere on screen.
- **Always-Visible Compact Edge Tab / Notch:** When collapsed (auto-hide ON), Codock shrinks into a sleek edge-flush pill (`88×16` horizontal on Top/Bottom, `22×56` vertical on Left/Right) showing Si Kodock, the live Focus timer (`MM:SS`), and status dot so users never lose track of where Codock is docked.
- **Hover-to-Reveal with Anti-Jitter Hysteresis:** Hovering over the Notch reveals the full diorama with a smooth `ease_out_cubic` slide animation (`0.13s` hover intent prevents accidental triggers when grazing the edge; `0.45s` leave grace prevents flickering when briefly stepping off).
- **Dynamic Island-Style Live Micro-Animations:** Even while collapsed:
  - **Fish Catch Celebration Toast (`3.0s`):** The Notch smoothly morphs wider (`156×24` horizontal / `152×26` vertical) with the bouncing fish sprite, star grade (`*`/`**`/`***`), weight, coin reward, sparkle VFX (for Rare/Mythic/3★/Quick-Hook), and a live countdown progress accent bar.
  - **Clickable Quick-Hook Bite Alert (`2.2s`):** When a fish bites while collapsed, the pill morphs into a pulsing golden `BITE! CLICK!` banner — clicking it directly lands an instant Quick-Hook bonus (`+5C`, `+25%` weight, `20%` Star Bait chance) without even opening the diorama!
- **Skin-Swappable Architecture:** All Notch visual drawing is cleanly isolated in `src/renderer/notch_ui.rs` so the visual skin can be redesigned later without touching docking physics, Win32 windowing, or state logic.

---

## 2. Functional Behavior & Rules

### Magnetic Edge Detection & Positioning (`src/core/dock.rs`)
| Rule | Value / Behavior |
|---|---|
| Magnetic Snap Threshold | `SNAP_THRESHOLD_PX = 36` screen pixels from `WorkArea` edge |
| Supported Edges | `DockEdge::Top`, `DockEdge::Bottom`, `DockEdge::Left`, `DockEdge::Right`, `DockEdge::Floating` |
| Tie-Breaker Priority | `Top` → `Bottom` → `Right` → `Left` |
| Top-Right Safety Margin | `TOP_RIGHT_SAFE_MARGIN_PX = 148` px — prevents Top Notch from overlapping Windows `_ [] X` maximize/close buttons |
| Live Drag Preview | While dragging near a screen edge, a floating gold banner (`SNAP: TOP NOTCH`, `SNAP: TASKBAR`, `SNAP: LEFT EDGE`, `SNAP: RIGHT EDGE`) previews the snap target before release |
| Snap-Slide Animation | Smooth `0.20s` `ease_out_cubic` slide from release coordinates to exact docked anchor |
| Expanded Dashboard Anchor | Opening `Expanded` (`360×240`) from any edge smoothly anchors inward within `WorkArea` (e.g., drops down from Top, slides right from Left, slides left from Right, rises up from Bottom) |

### Hover Hysteresis, Reveal & Live Morph Timings
| Parameter | Value | Purpose |
|---|---|---|
| `HOVER_INTENT_SECS` | `0.13s` | Prevents accidental pop-open when cursor briefly grazes screen edge |
| `LEAVE_GRACE_SECS` | `0.45s` | Prevents collapse jitter when cursor momentarily exits the diorama |
| `REVEAL_OPEN_SECS` | `0.24s` | Smooth `ease_in_out_cubic` slide-out / drop-down reveal inside fixed transparent stage |
| `REVEAL_CLOSE_SECS` | `0.26s` | Smooth `ease_in_out_cubic` tuck-in collapse inside fixed transparent stage (zero GDI/DWM resize stutter) |
| `MORPH_OPEN_SECS` / `MORPH_CLOSE_SECS` | `0.18s` / `0.22s` | Dynamic Island pill expand/shrink inside fixed activity stage (zero GDI realloc) |
| `CATCH_TOAST_SECS` | `3.0s` | Duration of collapsed Catch celebration toast before shrinking back |
| Launch Grace | `1.4s` | Starts revealed briefly on launch (`reveal = 1.0`) so user sees Codock before it gently tucks into its docked edge |
| Adaptive FPS | `10ms` `SetTimer` (fires on every `15.625ms` Windows kernel tick = **true 64 FPS**) while animating/dragging/tooltip-waiting; drops to `33ms`/`66ms` when idle | Silky 60+ FPS transitions with zero idle CPU/RAM penalty |

### User Controls & Escape Hatches
1. **Pixel-Art Pin Button + 150ms Hover Tooltips (`src/renderer/scene.rs`):** The 3 main display toolbar buttons (**Pin**, **Pomodoro Play/Pause**, **Maximize**) feature a custom 2-state pixel-art pushpin asset (`ui_icons_12x12.png` frame `8` tilted unpinned / frame `9` upright golden pinned), immediate `HONEY_GLOW` hover border feedback, and crisp localized (EN/ID) hover tooltips with upward caret after **150ms** (`Pin Widget` / `Unpin (Auto-Hide)`, `Start Focus` / `Pause Focus`, `Maximize`).
2. **Tab 3 Settings Toggle:** `Notch: AUTO <EDGE>` / `Notch: PIN <EDGE>` (`TOP`/`BOT`/`LFT`/`RGT`/`FLT`) right below `Always Top`.
3. **System Tray Menu:** Checked `Notch Auto-Hide` item (`IDM_TOGGLE_NOTCH`) for instant toggle even if collapsed.
4. **Direct Drag from Notch:** Users can click-and-drag directly on the collapsed Notch pill OR on the revealed diorama to relocate or switch edges at any time.
5. **Meeting Stealth Respect:** During active Meeting Stealth, collapsed Notch suppresses Bite/Catch activity popups and dims its status accent to muted stone.

---

## 3. Architecture & Code Map

| File | Key Symbols & Role |
|---|---|
| `src/core/dock.rs` | Platform-independent dock math & animator: `DockEdge`, `WorkArea`, `SnapSlide`, `NotchCatchToast`, `DockState`, `detect_drop_edge`, `compute_dock_ratio`, `compute_window_pos_for_edge`, `ease_out_cubic`, `DockState::tick`, `DockState::active_logical_size`, `DockState::is_animating` |
| `src/renderer/notch_ui.rs` | Isolated Notch skin & reveal renderer: `render_minimized_with_dock`, `render_collapsed_notch`, `render_catch_activity_pill`, `render_bay_frame`, `draw_bay_outer_trim`, `render_drag_snap_hint`, `draw_pill_shell` |
| `src/core/state.rs` | `SettingsData` (`dock_edge`, `dock_ratio_permille`, `notch_auto_hide`), `GameState::dock`, `GameState::active_logical_size`, `GameState::set_dock_edge`, `GameState::toggle_notch_auto_hide`; wires `dock.show_catch_toast` inside `handle_catch()` and `dock.tick(...)` inside `tick()` |
| `src/renderer/ui.rs` | Routes `UiMode::Minimized` → `notch_ui::render_minimized_with_dock`; adds `UiAction::ToggleNotchAutoHide` and Settings `Notch:` button |
| `src/renderer/scene.rs` | Adds 1-click `P` (Pin / Auto-Hide) button to Peek hover toolbar |
| `src/platform/windows.rs` | Multi-edge `AppRuntime` positioning (`float_x`/`float_y`, `reposition_window_for_dock`), drag-from-Notch + live `drag_preview_edge`, `SnapSlide` execution, adaptive `16ms`/`33ms` timer cadence |
| `src/platform/tray.rs` | `IDM_TOGGLE_NOTCH` checked tray menu entry |

---

## 4. UI / Visual Design & Art Assets

- **Bottom Edge (`DockEdge::Bottom`):** Organic taskbar slide-up with **no box frame** (`180×90` revealed, `88×16` collapsed warm wooden tab).
- **Top / Left / Right Edges:** Crisp wooden bay frame (`184×94` revealed) tinted to `TimeOfDay` sky backdrop so the diorama drops/slides cleanly out of the screen bezel.
- **Strict Binary Window Alpha (`0` or `255`):** Every pixel across all 5 edges, rounded pill corners, mid-transition frames (`reveal = 0.0 / 0.5 / 1.0`), and live Bite/Catch pills strictly preserves `alpha == 0 || alpha == 255`.
- **Preview Export:** `preview/rust_notch_states_2x.png` (generated via `--dump-preview`) showcases 6 real Rust states side-by-side (`1. TOP IDLE`, `2. TOP BITE`, `3. TOP CATCH MORPH`, `4. BOTTOM TAB`, `5. RIGHT TAB`, `6. TOP BAY REVEAL`).

---

## 5. Persistence & Backward Compatibility

Added to `SettingsData` (`src/core/state.rs`) with `#[serde(default)]`:
- `dock_edge: DockEdge` (default `DockEdge::Bottom`)
- `dock_ratio_permille: u16` (default `900`, i.e. `0.90` along edge — stored as integer permille to preserve `PartialEq, Eq` on `SaveData` with zero float serialization drift)
- `notch_auto_hide: bool` (default `true`)

Existing `save.json` files without these keys load cleanly with default Bottom-Right (`0.90`) auto-hide enabled.

---

## 6. Automated Tests & QA Verification

Added **3 automated unit tests** in `src/main.rs` (bringing total suite to **24/24 passing, 0 warnings**):
1. `test_magnetic_edge_detection_and_top_right_safety_margin` — validates Top/Bottom/Left/Right/Floating snap detection, normalized ratio clamping, flush edge alignment, and `TOP_RIGHT_SAFE_MARGIN_PX = 148` clearance.
2. `test_dock_hover_intent_leave_grace_and_live_catch_morph` — validates `< 0.13s` graze rejection, sustained hover reveal to `1.0`, `0.45s` leave grace anti-jitter, collapse to `88×16`, live catch toast expansion to `156×24`, and auto-shrink after `3.0s`.
3. `test_notch_rendering_all_edges_preserve_hard_binary_alpha` — renders every edge (`Top`, `Bottom`, `Left`, `Right`, `Floating`) across `reveal ∈ {0.0, 0.5, 1.0}` plus active Bite state, verifying strict `0`/`255` window alpha and clickable `UiAction::QuickHook` hit rect on every docked edge.

---

## 7. Known Limitations / Future Enhancements

- **Notch Visual Skin Redesign (Planned):** Current pill/tab skin in `src/renderer/notch_ui.rs` is intentionally clean & functional to validate mechanics first; future polish can redesign the Notch aesthetics (e.g., cozy carved wooden signage, animated mini lilypad/lantern tab, custom pixel badges, or sleek minimal macOS-style curved pixel ears) purely inside `src/renderer/notch_ui.rs`.
- **Multi-Monitor Edge Drag:** Currently snaps against the primary monitor's `SPI_GETWORKAREA`; future enhancement can query `MonitorFromWindow` + `GetMonitorInfoW` for seamless multi-monitor edge docking.
