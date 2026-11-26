# Feature 09 — Magnetic Multi-Edge Smart Notch & 3-Side Lush Biome Redesign

> **Milestone:** UX / Window Architecture & Visual Redesign (V2 — Lush Organic Silhouettes)  
> **Status:** Complete (Core Mechanics, 64 FPS Zero-Realloc Stage, Pixel Pin/Tooltips, and 3-Side Multi-Biome Visual Redesign)  
> **Primary Modules:** `src/core/dock.rs`, `src/renderer/notch_ui.rs`, `src/platform/windows.rs`, `src/platform/tray.rs`, `src/core/state.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `scripts/art_foliage.py`

---

## 1. Overview & User Value

To keep Codock's riverbank diorama completely out of the user's way while working — yet alive, cozy, and reachable in a glance — Codock features a **Magnetic Multi-Edge Smart Notch** system with **3 distinct, side-tailored visual designs** built on a scalable multi-biome architecture (`BiomeNotchTheme`):

- **Drop-Anywhere Magnetic Edge Snapping:** Drag Codock near **Top**, **Bottom (Taskbar)**, **Left**, or **Right** monitor edges and release → Codock smoothly slides (`ease_out_cubic`, `0.20s`) and locks flush against that edge. Drop it away from all edges → it stays **Floating/Pinned** (`180×90`) anywhere on screen.
- **3 Distinct Living Side Designs (Always Visible):**
  1. **Top Edge — Lush Organic Overhanging Biome Strip (`136×26` idle, `148×26` bite, `172×30` catch):** No smooth/clipped pill frame — swaying mini pines (`scenery_mini_pine`), lush bushes (`prop_mini_tuft`), reeds, mossy rocks (`prop_mini_rock`), Si Kodock, live `TimeOfDay` sky + weather (clouds/stars/rain/glowing night lantern), bobber shimmer, and dangling vines (`scenery_hanging_vines`) break organically past the left, right, and bottom edges into transparent `alpha = 0` space.
  2. **Left / Right Edge — Slim Living Bookmark Tab (`18×60`):** Ultra-slim ~20% thinner wooden edge bookmark featuring Si Kodock perched on a mossy stone at the top (facing inward), crisp vertical `MM / SS` Pomodoro clock in the center, and a mini dock lantern at the bottom that glows warm amber during evening/night — morphing smoothly on Bite (`152×26`) and Catch (`164×28`).
  3. **Bottom Edge — Full-Taskbar 100% Transparent Lush Promenade (`work_width/scale × 44`):**
     - Spans the full monitor work-area width directly above the Windows taskbar with **100% transparent click-through sky** (`alpha = 0`) so IDE/code windows behind remain unobstructed.
     - **Autonomous Full-Width Hopping Si Kodock (`TaskbarFrogState`):** Hops smoothly across the entire taskbar left ↔ right with parabolic jump arcs, idle resting pauses, and golden sparkle blessing cues — clickable anywhere on the taskbar for **Frog Blessing (+15% Luck for 3 catches, +5C)** without triggering the diorama pop-open!
     - **Overgrown Mini-Dock Grove (anchored at `dock_ratio`):** Swaying pines & cozy trees, lush bushes, reeds, mossy rocks, `prop_mini_dock` (`54×16`), glowing night `prop_lantern`, live Angler + equipped Rod Lv.1–5, 1px fishing line to a bobber on a taskbar water shimmer patch, clickable `!` Bite Quick-Hook, floating Catch toast, and outlined `MM:SS` timer + status dot beside the dock.
     - **Deck-Only Hover-to-Reveal:** Only hovering the Angler's Mini-Dock Grove (`bottom_deck_hover_rect`) reveals the full `180×90` diorama; hovering empty taskbar, scattered reed tufts, or hopping Si Kodock never interrupts work.
- **Dynamic Island-Style Live Micro-Animations:** Even while collapsed, fish catches expand/display a live celebration toast (`3.0s` bouncing fish sprite, `*`/`**`/`***` stars, weight, coin reward, sparkles & countdown bar), and bites show a clickable Quick-Hook alert (`2.2s`, `+5C`, `+25%` weight, `20%` Star Bait chance).
- **Multi-Biome Scalability (`BiomeNotchTheme`):** `src/renderer/notch_ui.rs` encapsulates biome sky/foliage/water/trim palettes and sprite selections inside `BiomeNotchTheme::cozy_riverbank(tod)` so future biomes (e.g. *Bamboo Mist Gorge*, *Autumn Maple Pond*, *Moonlit Lotus Lake*) plug into all 3 edges without rewriting layout or docking code.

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
| Bottom Full-Width Promenade | When `DockEdge::Bottom` + `notch_auto_hide == true` + `reveal <= 0.001`, Win32 window spans full monitor work-area width (`promenade_logical_w × 44`) at `y = work_area.bottom - 44*scale`; hovering `bottom_deck_hover_rect` smoothly reveals the `180×90` diorama anchored at `dock_ratio` |
| Expanded Dashboard Anchor | Opening `Expanded` (`360×240`) from any edge smoothly anchors inward within `WorkArea` |

### Hover Hysteresis, Reveal, Frog Promenade & Adaptive FPS Timings
| Parameter | Value | Purpose |
|---|---|---|
| `HOVER_INTENT_SECS` | `0.13s` | Prevents accidental pop-open when cursor briefly grazes screen edge or Bottom Mini-Dock |
| `LEAVE_GRACE_SECS` | `0.45s` | Prevents collapse jitter when cursor momentarily exits the diorama |
| `REVEAL_OPEN_SECS` | `0.24s` | Smooth `ease_in_out_cubic` slide-out / drop-down reveal inside fixed transparent stage |
| `REVEAL_CLOSE_SECS` | `0.26s` | Smooth `ease_in_out_cubic` tuck-in collapse inside fixed transparent stage (zero GDI/DWM resize stutter) |
| `MORPH_OPEN_SECS` / `MORPH_CLOSE_SECS` | `0.18s` / `0.22s` | Dynamic Island pill/plaque expand/shrink inside fixed activity stage (zero GDI realloc) |
| `CATCH_TOAST_SECS` | `3.0s` | Duration of collapsed Catch celebration toast before shrinking back |
| `TaskbarFrogState` Hop Physics | Parabolic hop (`~0.52s`, `18–34` logical px stride, `10–15` px arc) + `1.8–4.8s` rest pauses | Smooth 60 FPS hopping (`16ms` timer during active hops, dropping to `66ms` while sitting to minimize idle CPU) |
| Launch Grace | `1.4s` | Starts revealed briefly on launch (`reveal = 1.0`) so user sees Codock before it gently tucks into its docked edge |
| Adaptive FPS | `10ms` `SetTimer` (**true 64 FPS**) during reveal/morph/drag/tooltip; `16ms` (**60 FPS**) while taskbar frog hops; `33ms`/`66ms` when idle | Silky smooth animations with ultra-lean idle CPU/RAM |

### User Controls & Escape Hatches
1. **Pixel-Art Pin Button + 150ms Hover Tooltips (`src/renderer/scene.rs`):** The 3 main display toolbar buttons (**Pin**, **Pomodoro Play/Pause**, **Maximize**) feature a custom 2-state pixel-art pushpin asset (`ui_icons_12x12.png` frame `8` tilted unpinned / frame `9` upright golden pinned), immediate `HONEY_GLOW` hover border feedback, and crisp localized (EN/ID) hover tooltips with upward caret after **150ms** (`Pin Widget` / `Unpin (Auto-Hide)`, `Start Focus` / `Pause Focus`, `Maximize`).
2. **Tab 3 Settings Toggle:** `Notch: AUTO <EDGE>` / `Notch: PIN <EDGE>` (`TOP`/`BOT`/`LFT`/`RGT`/`FLT`) right below `Always Top`.
3. **System Tray Menu:** Checked `Notch Auto-Hide` item (`IDM_TOGGLE_NOTCH`) for instant toggle even if collapsed.
4. **Direct Drag from Notch / Mini-Dock:** Users can click-and-drag directly on the Top Biome Strip, Side Bookmark Tab, Bottom Mini-Dock Grove, or revealed diorama to relocate or switch edges at any time.
5. **Meeting Stealth Respect:** During active Meeting Stealth, collapsed Notch suppresses Bite/Catch activity popups and dims its status accent to muted stone.

---

## 3. Architecture & Code Map

| File | Key Symbols & Role |
|---|---|
| `src/core/dock.rs` | Platform-independent dock math, animator & taskbar frog AI: `DockEdge`, `WorkArea`, `SnapSlide`, `NotchCatchToast`, `TaskbarFrogPhase`, `TaskbarFrogState` (`tick`, `on_pet`, `is_hopping`), `DockState` (`promenade_logical_w`, `is_bottom_promenade_active`, `bottom_deck_anchor_x`, `bottom_deck_hover_rect`, `visible_logical_size`, `active_logical_size`, `is_animating`), `detect_drop_edge`, `compute_dock_ratio`, `compute_window_pos_for_edge` |
| `src/renderer/notch_ui.rs` | Multi-biome 3-side Notch renderer: `BiomeNotchTheme::cozy_riverbank(tod)`, `render_minimized_with_dock`, `render_top_organic_biome_notch`, `render_top_catch_plaque`, `render_slim_side_tab_or_activity`, `render_bottom_taskbar_promenade`, `render_bay_frame`, `render_drag_snap_hint` |
| `src/core/state.rs` | `SettingsData` (`dock_edge`, `dock_ratio_permille`, `notch_auto_hide`), `GameState::dock`, `GameState::click_frog` (works on both diorama and Bottom Promenade), `GameState::active_logical_size`, `GameState::set_dock_edge`, `GameState::toggle_notch_auto_hide` |
| `src/renderer/ui.rs` | Routes `UiMode::Minimized` → `notch_ui::render_minimized_with_dock`; `UiAction::ToggleNotchAutoHide` and Settings `Notch:` toggle |
| `src/renderer/scene.rs` | Pixel-art 2-state Pin icon + Play/Pause + Maximize hover toolbar with 150ms localized tooltips |
| `src/platform/windows.rs` | `sync_promenade_width()`, full-monitor `window_rect()` when `is_bottom_promenade_active()`, Deck-only `cursor_in_reveal_zone()`, drag-from-Notch + live `drag_preview_edge`, `SnapSlide`, adaptive `10ms`/`16ms`/`33ms`/`66ms` timer cadence |
| `src/platform/tray.rs` | `IDM_TOGGLE_NOTCH` checked tray menu entry |
| `scripts/art_foliage.py` | 5 new reusable mini-biome pixel art sprite generators |

---

## 4. UI / Visual Design & Art Assets

### 5 New Reusable Mini-Biome Pixel Art Sprites (`62 / 62` Total Assets)
All strictly `Cozy Riverbank 24` palette, zero `#000000`, 100% hard binary alpha (`0` or `255`), verified via `python scripts/verify_assets.py` (**62/62 PASSED, 0 ERRORS**):
- `assets/sprites/scenery/scenery_mini_pine_16x22.png` (`2` frames, `32×22`) — compact swaying overhanging pine tree
- `assets/sprites/scenery/scenery_hanging_vines_24x10.png` (`2` frames, `48×10`) — gentle swaying overhanging moss & vines
- `assets/sprites/props/prop_mini_rock_16x12.png` (`1` frame, `16×12`) — mossy riverbank stone perch for Si Kodock & ground tufts
- `assets/sprites/props/prop_mini_tuft_16x12.png` (`2` frames, `32×12`) — swaying bush & reed cluster
- `assets/sprites/props/prop_mini_dock_54x16.png` (`1` frame, `54×16`) — compact wooden pier deck with pilings for Bottom Promenade

### Hard Binary Alpha & Live Rust Preview
- **Strict Binary Window Alpha (`0` or `255`):** Every pixel across all 5 edges, overhanging pine/vine silhouettes, slim tabs, full-width Bottom Promenade, and live Bite/Catch overlays strictly preserves `alpha == 0 || alpha == 255`.
- **Preview Export:** `preview/rust_notch_states_2x.png` (generated directly by Rust `--dump-preview`) showcases all 3 redesigned sides live:
  1. `TOP EDGE: LUSH ORGANIC OVERHANGING BIOME (DAY / NIGHT+RAIN / CATCH)`
  2. `LEFT (DAY) & RIGHT (NIGHT): SLIM 18×60 LIVING TABS`
  3. `BOTTOM: FULL-TASKBAR TRANSPARENT LUSH PROMENADE (460×44 LIVE RUST)`

---

## 5. Persistence & Backward Compatibility

Added to `SettingsData` (`src/core/state.rs`) with `#[serde(default)]`:
- `dock_edge: DockEdge` (default `DockEdge::Bottom`)
- `dock_ratio_permille: u16` (default `900`, i.e. `0.90` along edge — stored as integer permille to preserve `PartialEq, Eq` on `SaveData` with zero float serialization drift)
- `notch_auto_hide: bool` (default `true`)

Existing `save.json` files without these keys load cleanly with default Bottom-Right (`0.90`) auto-hide enabled.

---

## 6. Automated Tests & QA Verification

**4 automated unit tests** in `src/main.rs` cover Feature 09 (bringing total suite to **25/25 passing, 0 warnings**):
1. `test_magnetic_edge_detection_and_top_right_safety_margin` — validates Top/Bottom/Left/Right/Floating snap detection, normalized ratio clamping, flush edge alignment, and `TOP_RIGHT_SAFE_MARGIN_PX = 148` clearance.
2. `test_dock_hover_intent_leave_grace_and_live_catch_morph` — validates `< 0.13s` graze rejection, sustained hover reveal to `1.0`, `0.45s` leave grace anti-jitter, collapse to `136×26` Top Biome Strip, live catch plaque expansion to `172×30`, and auto-shrink after `3.0s`.
3. `test_notch_rendering_all_edges_preserve_hard_binary_alpha` — renders every edge (`Top`, `Bottom`, `Left`, `Right`, `Floating`) across `reveal ∈ {0.0, 0.5, 1.0}` plus active Bite state, verifying strict `0`/`255` window alpha and clickable `UiAction::QuickHook` hit rect on every docked edge.
4. `test_bottom_promenade_frog_hopping_blessing_and_deck_hover_bounds` — validates full-width Bottom Promenade sizing (`480×44`), Deck-only hover rect isolation (`bottom_deck_hover_rect` rejects empty taskbar), autonomous Si Kodock horizontal travel & parabolic hopping across the taskbar, clickable Frog Blessing (`+15% Luck`, `+5C`) without opening the diorama, and strict binary alpha across the full promenade framebuffer.

---

## 7. Known Limitations / Future Enhancements

- **Future Biomes Plug-In:** Adding new fishing biomes (*Bamboo Mist Gorge*, *Autumn Maple Pond*, *Moonlit Lotus Lake*) simply adds new constructors to `BiomeNotchTheme` in `src/renderer/notch_ui.rs`.
- **Multi-Monitor Edge Drag:** Currently snaps against the primary monitor's `SPI_GETWORKAREA`; future enhancement can query `MonitorFromWindow` + `GetMonitorInfoW` for seamless multi-monitor edge docking.

