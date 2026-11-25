# CODOCK — MVP PRODUCT & TECHNICAL SPECIFICATION
**App Name:** Codock (Code + Dock + Cozy Riverbank Companion)  
**Version:** 0.1.0 (MVP — Starter Riverbank)  
**Companion Document:** `ART_DESIGN_SYSTEM.md` (MUST be read alongside this spec)  
**Target Platforms:** Windows 10/11, macOS (Apple Silicon & Intel), Linux (X11 & Wayland)

---

## 1. Product Vision & Core Rules

**Codock** is an ultra-lightweight, multiplatform desktop taskbar companion that blends **low-friction productivity** (focus timer + micro-tasks) with a **cozy pixel-art idle fishing game** perched quietly in the bottom-right corner of the screen.

### Non-Negotiable Design Pillars
1. **Work Passively, Play on Break:** During an active focus session, Codock runs completely on autopilot with low visual noise. Active interaction (selling fish, buying upgrades, checking collection) happens during breaks.
2. **Ultra-Lightweight Footprint:** Because Codock stays open alongside heavy IDEs and browsers all day, resource budgets are strict:
   - **Target RAM:** `10 - 25 MB` (Hard ceiling: `< 35 MB`)
   - **Target CPU (Minimized Idle):** `< 1%`
   - **Startup Time:** `< 500 ms`
3. **Strict Sync with `ART_DESIGN_SYSTEM.md`:** All dimensions, animation strip rules, palette colors (`Cozy Riverbank 24`), time-of-day tinting, and asset filenames MUST adhere 100% to `ART_DESIGN_SYSTEM.md` and `assets/assets_manifest.json`.
4. **Data-Driven Content:** Game balancing (fish prices, rarities, upgrade costs) and visual assets MUST be loaded from external files in `assets/` and `data/` so assets and tuning can be modified without recompiling Rust code.

---

## 2. Ultra-Lightweight Technical Architecture (Rust)

To avoid the 80–120 MB RAM overhead typical of GPU-backed frameworks (WebView, Electron, Vulkan/DX12/GPUI), Codock uses **Rust + CPU Software Pixel Rendering**.

### Recommended Crate Stack (Minimal Dependencies)
- **Language:** Rust (Edition 2021 / 2024)
- **Rendering:** Custom **CPU RGBA Software Blitter** writing directly into a small logical pixel buffer (`180x90` = ~64 KB; `360x240` = ~345 KB), integer-scaled (`1x`, `2x`, `3x`) using strict **Nearest-Neighbor** sampling.
- **Windowing & OS Layer:**
  - *Primary approach (Lowest RAM):* Thin OS-specific layered/transparent window wrapper (`windows` crate `UpdateLayeredWindow` on Windows, `objc2`/Cocoa `NSWindow` on macOS, `wayland-client` `wlr-layer-shell` / `x11rb` on Linux) OR lightweight cross-platform windowing (`winit` / `sdl3`) **without** initializing a heavy 3D GPU context.
  - *System Tray:* `tray-icon` (cross-platform native tray menu).
- **Image Loading:** `png` (lightweight pure-Rust PNG decoder, no heavy `image` multi-format bloat).
- **Text Rendering:** Custom built-in crisp `5x7` / `6x8` pixel bitmap font for game numbers/UI labels + optional `fontdue` only if UTF-8 user task text requires non-ASCII glyphs.
- **Serialization & Storage:** `serde` + `serde_json` (for `assets_manifest.json`, `game_config.json`, and `save_data.json`), `directories` (for standard OS user config/save path), `chrono` (for local OS time-of-day & daily market seed).
- **RNG:** `fastrand` (tiny, zero-bloat PRNG).
- **Audio (Optional / Non-blocking):** `rodio` or minimal WAV playback (must fail gracefully with silent mode if no audio device is available).

### Modular Workspace Layout
```text
codock/
├── ART_DESIGN_SYSTEM.md
├── CODOCK_MVP_SPEC.md
├── Cargo.toml
├── assets/                    # 27 pixel art PNGs + palette + assets_manifest.json
├── data/
│   └── game_config.json       # Fish drop table, prices, upgrades, timer defaults
└── src/
    ├── main.rs                # Entry point, event loop, adaptive FPS scheduler
    ├── core/
    │   ├── mod.rs
    │   ├── state.rs           # Master GameState (Focus, Fishing, Inventory, Tasks)
    │   ├── timer.rs           # Pomodoro / Stopwatch logic & streak calculation
    │   ├── fishing.rs         # Auto-fishing state machine & weighted RNG
    │   ├── economy.rs         # Daily market demand, selling, upgrades
    │   └── sync_trait.rs      # Clean V2 stub trait for Google Calendar & Tasks
    ├── assets/
    │   ├── mod.rs             # Manifest loader, PNG RGBA decoder, missing-asset fallback
    │   └── sprite.rs          # Horizontal sprite strip slicing & tint math
    ├── renderer/
    │   ├── mod.rs             # CPU RGBA framebuffer, nearest-neighbor integer scaler
    │   ├── scene.rs           # 180x90 diorama compositor (layers, time tint, particles)
    │   ├── ui.rs              # 9-slice panel, pixel bitmap font, 360x240 expanded tabs
    │   └── palette.rs         # Exact Cozy Riverbank 24 constants
    ├── platform/
    │   ├── mod.rs             # Transparent frameless window, always-on-top, click-through
    │   └── tray.rs            # Native system tray icon & context menu
    └── storage/
        └── mod.rs             # Atomic JSON save/load in OS AppData/Config dir
```

### Adaptive Event Loop (Battery & CPU Saver)
- **Minimized (Unhovered):** Sleep between ticks, update at **12 - 15 FPS** (~66–83 ms frame budget).
- **Peek (Hovered) or Expanded:** Increase to **30 FPS** (~33 ms) for responsive clicks, scrolling, and typing.
- **Hidden (Minimized to Tray):** **1 FPS** logic-only tick (no rendering, only updates focus timer and background auto-fishing).

---

## 3. Window Modes, Click-Through & UX States

### Window Behavior
- **Frameless & Transparent:** Zero OS titlebar, zero drop shadow, transparent background (`alpha = 0`).
- **Always-On-Top:** Floats above normal application windows.
- **Default Anchor:** Bottom-right corner of the primary monitor's **work area** (resting flush right above the OS taskbar / Dock).
- **Integer Scaling:** User selectable `1x`, `2x` (recommended default on 1080p/1440p), or `3x` (4K/HiDPI). Logical coordinates never change.
- **Selective Click-Through (Pixel-Accurate):**
  - Because the full frame resides in the CPU RGBA buffer, hit-testing checks the rendered pixel at `(cursor_x / scale, cursor_y / scale)`.
  - If `alpha == 0` -> pass mouse events through to the underlying desktop/app.
  - If `alpha == 255` (solid diorama, dock, boat, character, or expanded UI panel) -> capture mouse hover & clicks.
- **Drag to Reposition:** Holding left-click and dragging the dock/water area moves the widget horizontally along the taskbar edge (or freely, with optional snap-to-bottom-right in settings).

### Three UX States
1. **Minimized / Widget Mode (`180 x 90` logical px)**
   - Shows only the living Starter Riverbank diorama (`scenery_river_bg`, animated `scenery_river_water`, `scenery_river_dock`, `boat_starter`, `char_angler`, `prop_lantern`, `prop_bobber`, ambient particles) and the **4px bottom focus progress bar**.
   - Zero clutter, no text popups during work.
2. **Peek Mode (On Mouse Hover over solid pixels in `180 x 90`)**
   - Reveals a minimal floating micro-toolbar at the top-right corner of the widget using `ui_icons_12x12.png`:
     - `[Play/Pause]` Toggle Focus Timer
     - `[Expand]` Open `360 x 240` panel
     - Small timer countdown readout (`24:15`) in `Cream Paper` (`#F4EBD9`) with 1px `Ink Plum` (`#241F2B`) outline.
3. **Expanded Mode (`360 x 240` logical px)**
   - Expands upward and leftward from the bottom-right anchor (so the bottom-right dock stays anchored cleanly).
   - Top half or right preview preserves a compact live view of the diorama/status, while the main area renders a warm wooden-framed panel using `ui_panel_9slice_24x24.png` with **3 Tabs**:
     - **Tab 1: Focus & Tasks (`Checkmark` icon)** — Start/Pause/Reset timer, switch mode (`Pomodoro 25/5`, `Deep Work 50/10`, `Stopwatch`), and local To-Do checklist (add/toggle/delete micro-tasks).
     - **Tab 2: Basket & Market (`Fish Basket` / `Coin` icon)** — View caught fish & bottles, see today's `+30%` featured fish, **Sell One / Sell All**, buy **Bait** (`bait_worm`, `bait_star`) and **Upgrades** (Fishing Rod Lv 1–3, Basket Capacity Lv 1–3).
     - **Tab 3: Log & Settings (`Gear` icon)** — Fish Encyclopedia (5 river fish + 1 bottle with silhouette/caught count & max weight), Display Scale (`1x` / `2x` / `3x`), Time-of-Day mode (`Auto OS Clock` / manual preview `Day` / `Evening` / `Night`), Sound On/Off, Always-on-Top toggle.

### System Tray Menu (Native OS)
- Tray Icon: `16x16` pixel icon (using `fish_carp` or `prop_bobber` for MVP; Frog mascot icon optional).
- Menu Items:
  - `Start / Pause Focus`
  - `Expand / Minimize Widget`
  - `Hide to Tray / Show Widget`
  - `Scale: 1x / 2x / 3x`
  - `Quit Codock` (triggers immediate save)

---

## 4. Visual Composition & Rendering Spec (`180 x 90` Diorama)

All sprite coordinates below are in **logical pixels** `(x, y)` from top-left `(0, 0)` of the `180x90` viewport.

### Render Layer Order (Back to Front)
1. **Layer 0 — Background Scenery:** `scenery_river_bg_180x90.png` at `(0, 0)` (sky area `y = 0..56` remains transparent).
2. **Layer 1 — Animated River Water:** `scenery_river_water_180x32.png` at `(0, 54)` (4 frames @ 4 FPS).
3. **Layer 2 — Ambient Behind (Optional):** `fx_raindrop_4x8.png` (active during Deep Work / Focus streak optional toggle) & `fx_leaf_6x6.png` drifting slowly.
4. **Layer 3 — Starter Boat:** `boat_starter_bob_48x24.png` at `(48, 48)` (2 frames @ 2 FPS, bobbing 1px vertically).
5. **Layer 4 — Character (`char_angler`):** `32x32` sprite anchored on boat bench at `(56, 26)` (moves vertically by +1px in sync with boat frame 1!).
   - Fishing line rendered procedurally as a 1px crisp pixel line (`#3B3749` or `#DEC9A8`) connecting the rod tip anchor to `prop_bobber`.
6. **Layer 5 — Bobber & Water VFX:**
   - `prop_bobber_8x8.png` at `(24, 62)` (2 frames @ 3 FPS; dips +2px when fish bites).
   - `vfx_splash_16x16.png` at `(20, 56)` (plays once on cast land and on catch).
7. **Layer 6 — Wooden Dock:** `scenery_river_dock_64x48.png` anchored bottom-right at `(116, 38)`.
8. **Layer 7 — Dock Lantern:** `prop_lantern_16x16.png` anchored on dock post at `(154, 28)`:
   - Daytime (`05:00 - 18:59`): Frame `0` (off).
   - Nighttime (`19:00 - 04:59`): Frames `1..2` @ 4 FPS (**rendered FULL BRIGHT without night tint**).
9. **Layer 8 — Reaction & Celebration VFX:**
   - `vfx_alert_8x12.png` above angler head at `(68, 12)` during bite.
   - Caught fish icon (`16x16`) + `vfx_sparkle_12x12.png` (for Uncommon/Rare) floating gently above angler at `(64, 8)` during `char_angler_catch`.
   - `fx_firefly_4x4.png` (2–4 subtle drifting dots, **FULL BRIGHT**, Nighttime only).
10. **Layer 9 — Procedural Focus Progress Bar:** `y = 86..89` (full width `x = 0..179`, height `4 px`):
    - 1px outer border: `Ink Plum` (`#241F2B`)
    - Empty track: `Deep Slate` (`#3B3749`)
    - Fill (Focus active): `Sage Leaf` (`#79A368`)
    - Fill (Break active): `Amber Gold` (`#F0B954`)
    - Fill (Paused): `Muted Stone` (`#636073`)

### Real-Time Time-of-Day Tinting
Applied in CPU blitter to Layers 0–6 based on local OS clock (unless overridden in Settings):
- **Morning (`05:00 - 09:59`):** Blend 10% `#FFF5EB`
- **Day (`10:00 - 15:59`):** Neutral (100% original palette)
- **Evening (`16:00 - 18:59`):** Blend 22% `#F2B588`
- **Night (`19:00 - 04:59`):** Multiply/Blend 45% `#5A6B9C` (Layers 7 lantern glow & 8 fireflies bypass tint)

---

## 5. Productivity & Idle Fishing Gameplay Loop

### A. Character Animation State Machine
| App State | Character Sprite | FPS | Behavior |
| :--- | :--- | :--- | :--- |
| **Break / Idle / Paused** | `char_angler_break_32x32.png` | 3 FPS | Sips warm coffee; bobber hidden. |
| **Focusing — Waiting** | `char_angler_idle_32x32.png` | 4 FPS | Holds rod patiently; bobber floats on water. |
| **Focusing — Casting** | `char_angler_cast_32x32.png` | 8 FPS | Plays once (0.5s) at start of cycle -> triggers `vfx_splash`. |
| **Focusing — Bite/Reel** | `char_angler_reel_32x32.png` | 8 FPS | Plays for 1.5s when bite occurs -> shows `vfx_alert` & bobber dip. |
| **Focusing — Caught** | `char_angler_catch_32x32.png` | 6 FPS | Plays for 1.5s -> displays caught `16x16` sprite above head + auto-adds to basket. |

### B. Focus Timer & Reward Math
- **Modes:** `Pomodoro` (25m Focus / 5m Break), `Deep Work` (50m Focus / 10m Break), `Stopwatch` (open-ended focus).
- **Auto-Catch Interval:** While Focus Timer is running, an auto-catch triggers every $T_{\text{catch}}$ seconds (with $\pm 15\%$ natural variance):
  $$T_{\text{catch}} = \frac{T_{\text{base}}}{\text{RodSpeedMultiplier}}$$
  - Default $T_{\text{base}} = 120\text{ seconds}$ (2 minutes per catch in production; configurable in `game_config.json` and faster test flag `--fast-demo` = 10 seconds for quick QA!).
- **Focus Luck Bonus:** Uninterrupted focus minutes increase rare drop luck:
  $$\text{LuckBonus} = \min\left(0.50,\; 0.01 \times \text{MinutesFocusedInSession}\right)$$
- **Micro-Tasks (`To-Do List`):**
  - Checking off any task immediately awards **+1 `bait_star`** (Special Star Bait) and **+5 Coins** (anti-spam cooldown: max 1 reward per unique task).
  - When `bait_star` is equipped/consumed on a catch, it adds `+0.35` Luck Bonus for that catch and triggers `vfx_sparkle`.
- **Session Completion Reward:** Completing a full Pomodoro/Deep Work timer switches cleanly to Break Mode (`char_angler_break`), plays a gentle audio chime (if unmuted), and grants a **+20 Coin Focus Bonus**.

### C. Starter Riverbank Drop Table (`data/game_config.json`)
| Item ID | Display Name | Rarity | Base Weight | Base Price | Time / Condition Bonus |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `fish_carp` | River Carp (Ikan Mas) | Common | 38 | 10 Coins | Standard all day |
| `fish_catfish` | Whiskered Catfish (Lele) | Common | 28 | 12 Coins | $+15\%$ weight at Night (`19:00-04:59`) |
| `fish_snakehead` | Moss Snakehead (Gabus) | Common | 18 | 15 Coins | $+10\%$ weight in Morning |
| `fish_koi` | Crimson Koi | Uncommon | 10 | 35 Coins | Boosted by Focus Luck & `bait_star` |
| `fish_golden_carp` | Golden Carp | Rare | 3 | 120 Coins | Strongly boosted by Focus Luck & `bait_star` |
| `loot_bottle` | Message Bottle | Bonus | 3 | 45 Coins | Displays a short cozy encouraging quote in Log |

### D. Daily Market & MVP Upgrades
- **Daily Market Demand:** Deterministic per local calendar date (`YYYY-MM-DD`). Picks 1 of the 5 fish to have **+30% Sell Price** today (highlighted in Market tab).
- **Basket Capacity:** Starts at `12` items. If full during long focus sessions, newly caught fish are auto-sold at 80% base value so focus time is never wasted.
- **MVP Shop Items:**
  - `bait_worm` — 5 Coins (packs of 5; reduces catch time by 10%).
  - `bait_star` — Earned via To-Do Tasks (or purchasable for 30 Coins).
  - **Wooden Rod Lv. 2** — 100 Coins (`RodSpeedMultiplier = 1.25`).
  - **Bamboo Rod Lv. 3** — 300 Coins (`RodSpeedMultiplier = 1.55`, `+0.10` base luck).
  - **Woven Basket Lv. 2** — 80 Coins (Capacity `24`).
  - **Cedar Basket Lv. 3** — 220 Coins (Capacity `48`).

---

## 6. Data Persistence & V2 Extensibility

### Save File (`save_data.json`)
Stored atomically (write temp file -> rename) in the OS user data directory (`codock/save_data.json`):
```json
{
  "version": 1,
  "coins": 25,
  "rod_level": 1,
  "basket_level": 1,
  "equipped_bait": "none",
  "bait_counts": {
    "bait_worm": 3,
    "bait_star": 1
  },
  "basket": [
    { "item_id": "fish_carp", "weight_g": 420 }
  ],
  "collection": {
    "fish_carp": { "caught_count": 4, "max_weight_g": 510 }
  },
  "tasks": [
    { "id": "t1", "title": "Finish MVP assets", "completed": false, "rewarded": false }
  ],
  "stats": {
    "total_focus_minutes": 50,
    "completed_sessions": 2
  },
  "settings": {
    "scale": 2,
    "sound_enabled": true,
    "always_on_top": true,
    "time_mode": "auto",
    "focus_minutes": 25,
    "break_minutes": 5
  }
}
```

### V2 Ready Stub (`src/core/sync_trait.rs`)
Do **NOT** implement live OAuth or Google network calls in MVP. Instead, define a clean trait interface so V2 Google Tasks & Calendar integration plugs in without refactoring core state:
```rust
pub struct ExternalTask {
    pub external_id: String,
    pub title: String,
    pub completed: bool,
}

pub trait ProductivitySyncProvider {
    fn fetch_tasks(&self) -> Result<Vec<ExternalTask>, String>;
    fn mark_task_completed(&self, external_id: &str) -> Result<(), String>;
}
```

---

## 7. Explicit Scope Boundaries

### IN-SCOPE (MVP v0.1.0)
- Ultra-lightweight Rust desktop executable with transparent background, always-on-top, bottom-right anchor, selective pixel-alpha click-through, and system tray icon.
- Full loader for all 27 sprites in `assets/` via `assets/assets_manifest.json` (with graceful colored placeholder fallback if any file is missing—NEVER panic).
- Living `180x90` Starter Riverbank diorama with time-of-day tinting, lantern night glow, and ambient particles.
- Hover Peek controls + `360x240` Expanded UI panel (Focus/Tasks, Basket/Market, Log/Settings).
- Complete Pomodoro/Deep Work/Stopwatch timer, auto-fishing loop, 5 river fish + message bottle, daily +30% market, upgrades, and atomic JSON save/load.
- CLI flag `--fast-demo` (sets catch interval to 8 seconds and 1-minute Pomodoro so the user can test the entire game loop immediately).

### OUT-OF-SCOPE (Deferred to V2+)
- Live Google Calendar / Google Tasks OAuth & HTTP sync (trait stub only in MVP).
- Swamp and Ocean biomes / additional boats.
- Homestead building & interactive yard tile placement editor.
- Cloud saves or multiplayer/leaderboards.

---

## 8. Agent Verification & Delivery Checklist

Because the user will evaluate **only the running app, visual quality, and RAM usage** (not the source code), the AI Agent MUST verify all items below before completing the task:

1. **Zero Panics & Clean Build:** `cargo build --release` compiles cleanly with zero errors.
2. **Core Logic Unit Tests (`cargo test`):** Automated tests MUST pass for:
   - Weighted fishing RNG & Luck bonus distribution.
   - Focus timer transitions (Focus -> Break + bonus coins).
   - Daily market deterministic selection & +30% price math.
   - Task completion reward (grants `bait_star` once, prevents double-farming).
   - JSON save/load round-trip serialization.
   - Asset manifest parsing & hard-alpha hit-test logic.
3. **Runtime Sanity Check:** Confirm app launches cleanly, positions itself bottom-right, renders crisp nearest-neighbor pixel art without blur, passes clicks through empty sky pixels, and toggles cleanly between Minimized (`180x90`) and Expanded (`360x240`).
4. **User Handoff Summary:** Provide ONLY the exact single command to launch the release build (plus the `--fast-demo` test command), the observed binary size, and a short checklist of what the user can click to test every feature.