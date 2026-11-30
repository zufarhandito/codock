# Codock — Complete Project Context & AI Agent Handoff Document

> **Last Updated:** 2026-11-29  
> **Repository:** `D:\projects\codock` (`https://github.com/zufarhandito/codock.git`, branch `main`)  
> **Current Status:** Production-ready Windows desktop companion — **Build 1 (MVP)**, **Build 2 (Phase 2A + 2B Google Sync & Angler's Almanac)**, **Build 3 (Phase 3A + 3B Fishing & Living River Overhaul)**, **4-Plane Translucent Depth Mist**, **Feature 09: Magnetic Multi-Edge Smart Notch & 3-Side Lush Biome Redesign**, **Feature 10: Phase 4 (RPG Grid Bag + Lock, Tackle Bench Crafting, Live Custom Diorama Cosmetics)**, **Feature 11: Phase 5 (Multi-Biome Foundation, Anti-P2W `1.0×` Parity, `WORLD` Tab & Biome 2: Bamboo Mist Gorge)**, **Feature 12: Phase 6 (Biome 3: Coral Cove / *Teluk Karang*)**, **Feature 13: Pure-Rust Procedural Cozy Audio Engine**, **Feature 14: Menu UX Overhaul & 5-Pillar Re-Categorization (`FOCUS | WORLD | BAG | SHOP | SETUP`)**, **Feature 15: Cozy Break Session Haul Card**, **Feature 16: Modular Paper-Doll Wardrobe, Skin/Hair Studio & Outfit Boutique**, **Feature 17: Interactive Global Archipelago World Map**, **Feature 18: Cozy Living Desktop Pack**, **Feature 19: Biome 4 — Maple Vale (*Lembah Maple*) Tall Asymmetrical Autumn Village (`180×135`) & Roaming Wildlife**, **Feature 20: Multi-Monitor Edge Snapping, Angler's Almanac UX Polish, Extended Focus History & Maple Vale Wildlife Micro-Interactions**, and **Feature 21: "The Old Angler's Journal" (Guided 4-Chapter Story, 5 Bilingual Grandpa Letters, 4 Manual-Donation Cozy Bundles, Fishpedia Habitat Clues, Smart Retroactive Migration & Monotonic Cloud Merge)** are all **complete, tested (49/49 pass, 0 warnings), and visually QA'd**.

---

## 1. Project Identity & Core Vision

**Codock** is an ultra-lightweight, **16-bit cozy pixel-art desktop taskbar idle fishing & productivity companion** built in pure **Rust** (Windows-first).

- Docks magnetically to **any screen edge** (**Top Lush Organic Biome Strip**, **Bottom Full-Taskbar Transparent Promenade** with autonomous hopping Si Kodock + overgrown Mini-Dock Grove, **Left / Right Slim Living Bookmark Tabs**) or floats freely anywhere on screen. Hovering the docked Notch (or Mini-Dock Grove on Bottom) smoothly reveals (`64 FPS` zero-realloc stage) the organic `180×90` multi-biome diorama (`Peek Mode`, default 2x = `360×180` screen px) with **pixel-accurate click-through** over transparent sky pixels, while live **Catch Toasts** and clickable **`!`** Quick-Hook bite alerts animate right on the collapsed edge.
- Expands on click into a compact wooden 9-slice companion dashboard (`Expanded Mode`: `360×240` logical px) with 5 flat 2-level pillars (`FOCUS`, `WORLD`, `BAG`, `SHOP`, `SETUP`) + top-bar 1-click Quick-Mute Speaker: Pomodoro focus timer + Break Session Haul Card, local + Google Tasks, Google Calendar Agenda, Multi-Biome World Map (`Cozy Riverbank`, `Bamboo Mist Gorge`, `Coral Cove`) + full-width `2×3` Fishpedia, flat RPG `6×3` Grid Bag (`FISH | MATS | GEAR (Paper-Doll Wardrobe Studio) | CRAFT` + Trophy Lock), dedicated Shop & Boutique (`STORE | OUTFIT | ORDERS` with live Try-On), unified `SETUP` (`GENERAL` 2-col Display & Cozy Audio Studio + `ACCOUNT` Google Sync), and an optional standalone **Angler's Almanac** compact calendar window (`460×340` logical px).
- **Design Philosophy ("Stress-Free Cozy Productivity"):**
  - Fishing progresses automatically while focusing; **no punish mechanics, no fish escaping on missed clicks, no item durability, no stressful grinding, 0% Pay-to-Win across biomes & 100% stat-free cosmetics**.
  - Active interactions (Quick-Hook `!`, Clickable Si Kodock frog, Manual Break Cast) are **100% optional bonuses**.
  - **Meeting Stealth Auto-Pause & Auto-Mute:** Pauses active timers and smoothly mutes procedural audio cleanly during live calendar meetings when enabled.

### Measured Production Footprint (`target/release/codock.exe`)
| Metric | Current Value | Target Ceiling |
|---|---|---|
| Release Binary Size | **~3.3 MB** (single exe + `assets/` & `data/`) | Keep ultra-lean |
| Live Private Memory | **~3.6 MB** | `< 40 MB` |
| Live Working Set RAM | **~15 MB** | `< 40 MB` |
| Unit Tests | **51 passed, 0 failed** (`< 1s`) | 100% pass, 0 warnings |
| Pixel Art Assets | **147 / 147 PASSED** automated strict QA | 100% palette & hard-alpha compliance |

---

## 2. Non-Negotiable Technical & Art Constraints

Any AI agent continuing work on Codock **MUST** uphold these rules unless the user explicitly approves changing them:

### Technical Constraints
1. **CPU Software Framebuffer Only:** Pure Rust RGBA8 `Framebuffer` (`src/renderer/mod.rs`) → integer nearest-neighbor scaling → Win32 GDI `CreateDIBSection` + `UpdateLayeredWindow` (`src/platform/windows.rs`). **No GPU crate (`wgpu`, `eframe`, `bevy`), no WebView/Electron/Tauri.**
2. **Zero Heavy Async Runtime:** **No `tokio`**, **no `reqwest`**. Background Google sync uses a single lightweight `std::thread` + `std::sync::mpsc` + `ureq` (sync HTTPS) + `tiny_http` (loopback OAuth callback) + `rusqlite` (`bundled`).
3. **Hard Binary Window Alpha (`0` or `255` ONLY):** Every pixel in the final window framebuffer MUST have alpha `0` (click-through sky/outside) or `255` (solid interactive pixel). Translucent effects inside the diorama (like the 4-plane mist) are blended strictly onto opaque pixels (`dst_alpha == 255`) so window alpha stays strictly binary.
4. **Zero Compiler Warnings:** Keep `cargo test` and `cargo build --release` warning-free.
5. **Backward-Compatible Saves:** New fields in `SaveData`, `SettingsData`, or `GameConfig` MUST use `#[serde(default)]` so existing user saves load seamlessly without data loss.
6. **Zero-Crate Procedural Audio (`src/audio/`):** Pure-Rust stereo 44.1 kHz DSP synthesis (`synth.rs`) + native `winmm.dll` (`waveOut*`, `mod.rs`) with zero third-party audio files and zero extra Cargo crates; closes audio device at **0% CPU** when `Audio = OFF` or Meeting Stealth is active.
7. **Never Modify `D:\projects\bpdf`:** The local Rust + MSVC toolchain resides in `D:\projects\bpdf\.tools` — treat that directory as strictly **READ-ONLY**.

### Art Direction Constraints
1. **Strict `Cozy Riverbank 24` Palette:** All PNG assets must use **ONLY** the exact 24 hex colors defined in `assets/palette/cozy_riverbank_24.hex` (and mirrored in `src/renderer/palette.rs` & `scripts/palette.py`).
2. **Zero Pure Black (`#000000`):** Outlines use 1px `Ink Plum` (`#241F2B`).
3. **100% Hard Binary Alpha in PNG Assets:** Lossless PNG-32 RGBA with alpha strictly `0` or `255` (no soft anti-aliased alpha fringes).
4. **Nearest-Neighbor Scaling Only:** Never blur or bilinear-scale pixel art.
5. **Automated Asset QA Gate:** After modifying or adding any sprite in `scripts/`, always run `python scripts/generate_assets.py` and `python scripts/verify_assets.py` and confirm **0 ERRORS**.

---

## 3. Development Environment, Build & CLI Reference

### Local Rust + MSVC Toolchain (Windows PowerShell 5.1)
> **Important:** Windows PowerShell 5.1 does **not** support `&&`; chain commands with `; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`.  
> Always stop any running `codock.exe` before building release (file lock on Windows).

```powershell
# Stop running instance
Stop-Process -Name codock -ErrorAction SilentlyContinue

# Activate local Rust + MSVC toolchain (READ-ONLY tools dir)
$tools = "D:\projects\bpdf\.tools"
$msvc = "$tools\vs2022\VC\Tools\MSVC\14.44.35207"
$sdk = "$tools\windows-sdk"
$sdkVer = "10.0.26100.0"
$env:CARGO_HOME = "$tools\cargo"
$env:RUSTUP_HOME = "$tools\rustup"
$env:PATH = "$tools\cargo\bin;$msvc\bin\Hostx64\x64;$sdk\bin\$sdkVer\x64;$env:PATH"
$env:LIB = "$msvc\lib\x64;$sdk\Lib\$sdkVer\um\x64;$sdk\Lib\$sdkVer\ucrt\x64"
$env:INCLUDE = "$msvc\include;$sdk\Include\$sdkVer\um;$sdk\Include\$sdkVer\ucrt;$sdk\Include\$sdkVer\shared"

# Run all 25 unit tests
cargo test

# Build optimized release binary (3.24 MB, windows_subsystem = "windows")
cargo build --release
```

### Runtime CLI Flags (`target\release\codock.exe`)
Because release builds use `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, invoke CLI modes like `--dump-preview` via `Start-Process ... -Wait` in PowerShell:

| Flag | Purpose |
|---|---|
| *(none)* | Normal production desktop mode (loads real save & real Google OAuth config if configured) |
| `--fast-demo` | Accelerates focus timer, bite/catch intervals, weather cycle (~28s), River Frenzy (20s), and wildlife cadence for quick testing |
| `--mock-google` | Uses deterministic in-memory/isolated `MockGoogleBackend` (fake account, calendars, events, Google Tasks, Drive sync) — safe for offline testing without touching real Google data |
| `--dump-preview` | Headlessly renders 20+ 2x PNG previews of every UI tab, diorama weather/time mood, 3-side redesigned Notch states, Journal/Bundles/Clues, and Angler's Almanac view into `preview/rust_*.png`, then exits immediately |
| `--unlock-all` | QA/Demo override unlocking all biomes in-memory without modifying `SaveData.unlocked_biomes` |
| `--mock-update` | Simulates an available GitHub Release update (`v0.1.1`) + live download progress bar + mock restart offline |

### Python Asset Pipeline
```powershell
python scripts/generate_assets.py   # Regenerates all 80 PNG sprites from code
python scripts/verify_assets.py     # Enforces exact dimensions, manifest sync, hard alpha, 24-color palette
```

---

## 4. Repository Structure & Complete Codebase Map

### Top-Level Files
- `Cargo.toml` — Lean dependency list (`windows-sys`, `png`, `rusqlite`, `ureq`, `tiny_http`, `keyring`, `serde`/`serde_json`, `chrono`, `sha2`, `base64`, `fastrand`, `getrandom`, `jpeg-decoder`, `directories`, `open`). Release profile uses `opt-level = "z"`, `lto = true`, `strip = true`, `panic = "abort"`.
- `codock_mvp_specification.md` — Original Build 1 MVP spec.
- `codock_google_integration_specification.md` — Build 2 Google Account/Calendar/Tasks/Drive/Almanac spec.
- `docs/features/` — **Complete per-feature documentation registry** (`README.md` + numbered feature specs `01`–`10`). Must be updated every time a feature is completed!
- `data/game_config.json` — All gameplay tuning: 12 fish species + Message Bottle loot, time/weather weights, 4 baits, 5 rods, 3 boats, 3 baskets, timer presets, reward amounts.
- `assets/palette/cozy_riverbank_24.hex` — Master 24-color palette.
- `assets/assets_manifest.json` — Registry of all **80 sprites** (paths, frame sizes, frame counts, fps, categories).
- `config/google_oauth.example.json` — Template for Google Desktop OAuth client config (`config/google_oauth.json` is gitignored!).

### Rust Source Modules (`src/` — ~18,000 lines total)

| File | Lines | Responsibility |
|---|---:|---|
| `src/main.rs` | 3,073 | Entry point, CLI flags, `dump_rust_ui_previews` headless PNG exporter, and all **38 automated unit tests** |
| `src/assets/mod.rs` | 134 | `AssetBank` manifest loader with fallback handling |
| `src/assets/sprite.rs` | 115 | Lossless PNG RGBA decoder (`SpriteSheet`) and frame pixel accessors |
| `src/audio/mod.rs` | 343 | Zero-dependency Windows `winmm.dll` triple-buffered background audio streamer (`AudioHandle`, 0% CPU idle sleep when muted/stealth) |
| `src/audio/synth.rs` | 1,111 | Pure-Rust stereo 44.1 kHz procedural DSP cozy soundscape & 24-voice polyphonic SFX synthesizer (`CozySynth`, `AudioSnapshot`, `SfxEvent`) |
| `src/core/config.rs` | 238 | Deserialization of `data/game_config.json` (`FishItemDef`, `RodUpgradeDef`, `BoatUpgradeDef`, `BasketUpgradeDef`, 4 bait configs) + lookup helpers |
| `src/core/crafting.rs` | 730 | Phase 4B+4C + Feature 16 catalog: 5 passive additive materials, Gear items (3 passive Charms, Hats, Bobbers, Dock Decor), 21 one-click Tackle Bench recipes (incl. 6 craftable `Style` outfits), and catch/focus material drop rolls |
| `src/core/wardrobe.rs` | 310 | Feature 16 modular Angler wardrobe catalog: 8 slots (`Skin`, `Hair`, `Hat`, `Shirt`, `Outer`, `Scarf`, `Pants`, `Boots`), 44 stat-free cosmetic items (`Starter`, `Shop`, `Craft`), `AnglerAppearance` with live Boutique `with_preview` |
| `src/core/dock.rs` | 640 | Magnetic Multi-Edge Smart Notch & Dock engine (`DockEdge`, `WorkArea`, `SnapSlide`, `NotchCatchToast`, `TaskbarFrogState` parabolic full-width taskbar frog AI, `DockState`, Deck-only hover rect, hover intent/leave grace, live morph, Top-Right caption safety margin) |
| `src/core/fishing.rs` | 458 | `FishingMachine` state machine (`BreakCoffee` / `Casting` / `Waiting` / `Reeling` / `Caught`), `WeatherKind` (`Sunny`, `Breezy`, `CozyRain`, `Misty`), Trophy Grade (`1★`/`2★`/`3★`), weighted species RNG by TimeOfDay + Weather + Bait + Luck, Quick-Hook & Manual Break Cast |
| `src/core/economy.rs` | 325 | Deterministic daily featured fish (+30% price), Trophy grade sell multipliers (`1.0x`/`1.25x`/`1.60x`), deterministic **3 Daily Fishing Orders** generator/tracker/claimer, lock-safe basket selling & gear purchase logic |
| `src/core/timer.rs` | 233 | Focus timer (`Pomodoro 25/5`, `Deep Work 50/10`, `Custom`), pause/resume, completion rewards |
| `src/core/state.rs` | 2,360 | Central `GameState`, `SaveData` schema (incl. Phase 4 `materials`, `unlocked_gear`, Feature 16 `equipped_skin`..`equipped_boots`), `SettingsData`, `DockState`, `WildlifeState`, `River Frenzy`, crafting/wardrobe/boutique/equip/lock logic, charm passives |
| `src/core/i18n.rs` | 420 | Bilingual localization (`Locale::En` & `Locale::Id`, auto-detected from OS) |
| `src/core/sync_trait.rs` | 87 | Sync command/event bridge types shared between UI thread and background sync worker |
| `src/storage/mod.rs` | 61 | Atomic JSON save/load (`save.json`) with `.tmp` rename and path resolution |
| `src/renderer/mod.rs` | 470 | CPU `Framebuffer`, `blit_sprite`, `blit_sprite_2x`, `blit_sprite_flipped`, `blit_9slice`, `TimeOfDay` palette LUT, **`blit_sprite_aerial_haze`**, **`blit_mist_translucent`** (4-tier SNES color-math fog preserving hard binary alpha), nearest-neighbor BGRA premultiplied scaler |
| `src/renderer/palette.rs` | 33 | Exact 24 `Cozy Riverbank 24` RGBA constants |
| `src/renderer/font.rs` | 162 | Crisp custom 5×7 bitmap pixel font renderer with clipping & outlines |
| `src/renderer/wardrobe.rs` | 680 | Pure-Rust stack-allocated (`0` heap allocs) `32×32` Paper-Doll Angler compositor (`render_angler_paperdoll`: 8 slots, 5 phases × 4 frames, 7 arm sleeve poses, bare-head hair, shorts/sandals skin, 1px `Ink Plum` outline, `TimeOfDay` tint, `1×`/`2×`/`3×` scaling) + `draw_wardrobe_icon` (`16×16` & `2×` crisp garment icons) |
| `src/renderer/coral_cove.rs` | 530 | Modular Biome 3 Coral Cove renderer: sunlit turquoise-to-navy ocean depth canyon, receding foggy reef walls, animated Manta Ray, multi-layer left & right coral reefs, swaying kelp, swimming reef fish, pulsing bioluminescent Reef Squid, scuttling Red Reef Crab, pearl clam, bubbles, cliffside palm & Night bioluminescent/lantern glow |
| `src/renderer/notch_ui.rs` | 1,260 | Multi-biome 3-side Smart Notch renderer (`cozy_riverbank`, `bamboo_mist_gorge`, `coral_cove` themes; Top Lush Organic Overhanging Biome Strip, Left/Right Slim `18×60` Living Tabs, Bottom Full-Taskbar Transparent Lush Promenade with hopping Si Kodock, live custom Paper-Doll Angler/Bobber/Dock Decor, and overgrown Mini-Dock Grove) |
| `src/renderer/scene.rs` | 1,220 | Modular `180×90` multi-biome diorama renderer (Cozy Riverbank, Bamboo Mist Gorge V3, Coral Cove seated-on-cliff reef diorama): Sky/Celestials, Layer 1 Mountains/Islet (+ Aerial Haze), 4-Plane Parallax Depth Mist, Boats Lv.1–3 (or cliff perch in Coral Cove), Live Paper-Doll Angler + Separated Rods Lv.1–5, Line/Custom Bobber/Splash, Dock/Cliff Decor + Lantern, Clickable Si Kodock, Trophy Catch Toast, Peek Toolbar |
| `src/renderer/ui.rs` | 3,300 | Full `360×240` Expanded Dashboard UI: Top nav tabs (`FOCUS`, `WORLD`, `BAG`, `SHOP`, `SETUP`), delegates `WORLD -> SPOTS` to `world_map.rs`, full-width `2×3` Fishpedia, `BAG` (`FISH`, `MATS`, `GEAR` Paper-Doll Wardrobe Studio, `CRAFT`), `SHOP` (`STORE`, `OUTFIT` Boutique + live Try-On, `ORDERS`), unified `SETUP`, Companion Card |
| `src/renderer/world_map.rs` | 730 | Feature 17 Interactive Global Archipelago World Map (`WORLD -> SPOTS`): `340×99` atlas viewport, smooth auto-pan, zero-alloc stack-buffered volumetric translucent cumulus & cirrus clouds + soft sea shadows, live animated waterfall/lighthouse/waves/routes/ship, clickable spot pins + Eastern Frontier `???`, vintage 8-point compass rose, and floating wooden Spot Detail Drawer |
| `src/renderer/account_ui.rs` | 284 | Profile & Google Account connection (`SETUP -> ACCOUNT`), pixelated 24×24 avatar, scope toggles, sync status, Manual Sync, Open Almanac button |
| `src/renderer/almanac_ui.rs` | 2,269 | Standalone `460×340` **Angler's Almanac** compact calendar UI: Month grid, 5-day Week timeline, Day inspector, inline Event Editor, recurring confirmation dialog, calendar visibility toggles |
| `src/platform/windows.rs` | 1,300 | Win32 layered transparent main window + secondary `AlmanacWindow`, `DibSurface`, pixel-accurate click-through (`WM_NCHITTEST`), full-width Bottom Promenade window sync + Deck-only reveal zone, multi-edge magnetic drag-to-snap + smooth `SnapSlide`, adaptive 64/60/30/15 FPS render loop |
| `src/platform/tray.rs` | 195 | Windows system tray icon & context menu (Show/Hide, Peek/Expand, Notch Auto-Hide, Open Almanac, Quit) |
| `src/sync/mod.rs` | 1,490 | Background sync worker thread (`SyncHandle`), offline outbox flushing, conflict handling, Meeting Stealth detection, cloud save merge orchestration |
| `src/sync/db.rs` | 804 | Local SQLite cache (`rusqlite`), calendar/event/task tables, transactional outbox queue, external task reward anti-double-farming ledger |
| `src/sync/oauth.rs` | 467 | Google OAuth 2.0 Desktop loopback flow with PKCE `S256`, state validation, granular scope parsing, OS keyring token storage (`keyring`), env/file config fallback |
| `src/sync/calendar_api.rs` | 301 | Google Calendar REST v3 client (list calendars, sync events, create/update/delete events) |
| `src/sync/tasks_api.rs` | 195 | Google Tasks REST v1 client (list task lists, sync/create/complete/uncheck tasks) |
| `src/sync/drive_save.rs` | 183 | Google Drive `appDataFolder` cloud save upload/download + timestamp/focus-progress merge + local backup preservation |
| `src/sync/profile.rs` | 350 | Google userinfo fetch + avatar JPEG/PNG downscale & clamping to strict `Cozy Riverbank 24` `24×24` pixel art |
| `src/sync/mock.rs` | 370 | Full offline deterministic `--mock-google` backend |

### Python Pixel-Art Pipeline (`scripts/`)
- `scripts/palette.py` — Master palette & `Canvas` pixel helper.
- `scripts/art_char.py` — Rod-free Angler animations (`idle`, `cast`, `reel`, `catch`, `break`).
- `scripts/art_rods.py` — 5 modular separated rods (`rod_twig`, `rod_wooden`, `rod_bamboo`, `rod_cedar`, `rod_spirit`, 20 frames each).
- `scripts/art_scenery.py` — 3 boats (`boat_starter_bob`, `boat_cedar_bob`, `boat_lantern_bob`), mountains, riverbank, animated water, wooden dock.
- `scripts/art_foliage.py` — Animated trees, pines, bushes, bamboo, reeds, mossy rock, sky celestials, clouds, jumping fish, Si Kodock frog, plus **5 reusable mini-biome Notch sprites** (`scenery_mini_pine`, `scenery_hanging_vines`, `prop_mini_rock`, `prop_mini_tuft`, `prop_mini_dock`).
- `scripts/art_fish_props.py` — 12 Riverbank fish species, 4 baits, bobber, dock lantern, loot bottle, VFX, UI kit (incl. 2-state pixel Pin icons), and **3 reusable atmospheric mist sheets**.
- `scripts/art_crafting.py` — **20 Phase 4 + Feature 16 sprites**: 5 crafting materials, 3 passive Charms, 6 Angler Hats (`hat_straw`, `hat_frog_hood`, `hat_lotus_crown`, `hat_bamboo_kasa`, `hat_cap`, `hat_sunhat`), 3 animated Custom Bobbers, and 3 animated Dock Decor props.
- `scripts/art_bamboo_gorge.py` & `scripts/art_nature_modular.py` — **26 Phase 5 sprites**: 8 Bamboo Mist Gorge native species + 18 modular bamboo/karst/grass/stone/waterfall scenery & notch props.
- `scripts/art_coral_cove.py` — **16 Phase 6 sprites**: 8 Coral Cove marine species (`fish_clownfish`, `fish_blue_tang`, `fish_reef_crab`, `fish_butterflyfish`, `fish_reef_squid`, `fish_seahorse`, `fish_lionfish`, `fish_pearl_manta`) + 8 coastal/reef scenery & notch props (`scenery_coral_islet`, `scenery_coral_bg`, `scenery_palm_tree`, `scenery_mini_palm`, `scenery_coral_bush`, `scenery_coral_cluster`, `prop_beach_lantern`, `prop_coral_mini_dock`).
- `scripts/art_world_map.py` — **1 Feature 17 sprite**: `scenery_world_map_340x99.png` hand-drawn Global Archipelago World Map base atlas (carved mountain ridge chains, 5 interconnected rivers & ponds, stepped cliffs, scalloped forest canopies, village/watermill/camp/pagoda/pier/lighthouse, satellite islets & Eastern Frontier island).
- `scripts/generate_assets.py` & `scripts/verify_assets.py` — Batch generator and strict QA validator (**125/125 sprites**).

---

## 5. Complete Implemented Feature Inventory

### Build 1 — Cozy Desktop Idle Companion (MVP)
- Floating organic `180×90` Peek Mode & `360×240` Expanded Dashboard above taskbar (`1x`/`2x`/`3x` integer scaling, Always-on-Top toggle, system tray icon, pixel-accurate click-through).
- Pomodoro (`25/5`), Deep Work (`50/10`), and Custom focus timers with session coin bonuses and auto-fishing during Focus / coffee break during Break.
- Local task list with one-time completion coin reward (anti-double-farming).
- Dynamic 4-period Day/Night cycle (`Morning`, `Day`, `Evening`, `Night`) via real local clock or manual override, with palette LUT tinting, sunrise/sunset/moon, stars, fireflies, and glowing night dock lantern.
- Bilingual **English / Indonesian** UI auto-detected from OS locale.
- Atomic JSON persistence (`save.json`).

### Build 2 — Google Integration & Angler's Almanac
- **Phase 2A (Account, Tasks, Agenda, Cloud Save):**
  - Desktop OAuth 2.0 + PKCE (`S256`) loopback flow, granular scope consent, OS Credential Manager (`keyring`) storage, plus full offline `--mock-google` mode.
  - Pixelated `24×24` Google profile avatar strictly clamped to `Cozy Riverbank 24`.
  - Bidirectional **Google Tasks** sync with offline SQLite outbox + anti-double-reward ledger (`claim_external_task_reward` keyed by Google `sub`).
  - Compact **Today/Tomorrow Calendar Agenda** inside Tab 1 with live meeting highlight, Google Meet quick-join (`MEET`), 1-click event focus (`FOC`), and **Meeting Stealth Auto-Pause**.
  - **Google Drive `appDataFolder` Cloud Save** with smart merge (never overwrites higher offline progress; preserves local backup).
- **Phase 2B (Angler's Almanac):**
  - Separate borderless cozy pixel-art calendar window (`460×340` logical px) with **Month View**, **5-Day Week View**, **Event Editor** (create/edit/delete), **Calendar visibility toggles**, and **recurring event confirmation safety dialog**.

### Build 3 — Gameplay & Living River Overhaul
- **Phase 3A (Fishing Core & Fishpedia):**
  - Expanded to **12 distinct freshwater fish species** + **Message Bottle** (`loot_bottle`) bonus loot (time-of-day weighted: e.g., Morning Trout, Sunlit Bluegill, Lantern Eel, Evening Silver Arowana, Rare Golden Carp, Mythic River Spirit Koi).
  - **Trophy Weight & Star Grades (`1★` / `2★` / `3★`)** with sell price multipliers (`1.0×` / `1.25×` / `1.60×`) and personal weight records.
  - **Optional Quick-Hook (`!`):** Clicking the bobber/angler/alert during the `2.2s` bite window grants instant reel + **+25% weight** (up to `1.15×` jumbo cap, higher Trophy chance) + **+5C** + **20% chance for +1 Star Bait** (missing it still auto-catches stress-free!).
  - **Optional Manual Break Cast:** Clicking the calm river during Break lets you cast manually even while resting.
  - **Paginated Fishpedia (Tab 3):** Tracks discovered/undiscovered silhouettes, catch counts, best weight, and highest star grade across all 13 entries.
- **Phase 3B (Living River & Progression):**
  - **4 Dynamic Cozy Weathers:** `Sunny`, `Breezy` (3 drifting leaves, `1.65×` foliage sway, `1.10×` catch speed), `Cozy Rain` (diagonal raindrops + water rings, `+25%` bottom-dweller species weight, `1.10×` speed; auto-enables during **Deep Work** in `AUTO` mode), and `Misty` (`+30%` koi/arowana/rare species weight, extra fireflies). Manual override in Tab 3 Settings.
  - **4-Plane Smooth Translucent Depth Mist VFX:** 3 reusable 4-tier density-encoded PNG assets (`fx_mist_bank_tall`, `fx_mist_bank_low`, `fx_mist_wisp_near`) sandwiched across 4 parallax depth planes + vertical **Aerial Perspective Haze** on distant mountains & back pines, adapting to all 4 `TimeOfDay` moods while preserving 100% hard binary window alpha (`0`/`255`).
  - **River Frenzy:** Periodic focus event (`35s` normal / `20s` `--fast-demo`) → `1.50×` catch speed, `+15%` luck, shimmering golden school ripples, and pulsing `FRENZY!` badge.
  - **Clickable Mascot Frog ("Si Kodock"):** Perched on left boulder or wooden dock with subtle golden sparkle cue; clicking grants **Frog Blessing (+15% Luck for next 3 catches, or 4 catches with Frog Bell)** + **+5C** + immediate leap (anti-double-click per visit).
  - **Daily Fishing Orders (Tab 2 → `ORDERS`):** 3 deterministic daily orders per `YYYY-MM-DD` (species quota, `2★+`/Rare catch, any/Quick-Hook catch), auto-tracked on catch, awarding coins + Moss/Firefly/Star bait + `+1 River Pearl`.
  - **Expanded Progression (Tab 2 → `SHOP`):** Full-width 2-column Shop showing all 4 Baits stacked simultaneously + Rods Lv.1–5 + Boats Lv.1–3 + Baskets Lv.1–3.

### Feature 09 — Magnetic Multi-Edge Smart Notch & 3-Side Lush Biome Redesign
- **Drop-Anywhere Magnetic Edge Snapping:** Drag Codock near **Top**, **Bottom**, **Left**, or **Right** (`36px` snap zone) with live `SNAP: <EDGE>` preview banner and smooth `0.20s` `ease_out_cubic` slide into place (or drop in center for Floating/Pinned). Enforces `TOP_RIGHT_SAFE_MARGIN_PX = 148` px on Top edge so Windows `_ [] X` buttons stay unobstructed.
- **3 Distinct Living Side Designs (Multi-Biome `BiomeNotchTheme`):**
  1. **Top Edge (`136×26` idle, `148×26` bite, `172×30` catch):** Lush organic overhanging mini-biome strip with swaying mini pines, bushes, reeds, mossy stones, Si Kodock, live sky/weather/lantern, and dangling vines breaking cleanly past the edges into transparent space.
  2. **Left / Right Edge (`18×60`):** Slim living bookmark tab with Si Kodock perched on mossy stone (facing inward), vertical `MM / SS` Pomodoro clock, and glowing night dock lantern.
  3. **Bottom Edge (`work_width/scale × 44` Full-Taskbar Promenade):** 100% transparent click-through sky spanning the full monitor taskbar width, autonomous parabolic-hopping **Si Kodock** (`TaskbarFrogState`) clickable anywhere for Frog Blessing (`+15% Luck`, `+5C`), overgrown **Mini-Dock Grove** with live Angler + Rod Lv.1–5 + custom cosmetics + bobber + clickable `!` Quick-Hook + outlined timer, and **Deck-only hover-to-reveal** (`bottom_deck_hover_rect`).
- **True 64 FPS Zero-Realloc Reveal & User Polish:** Zero GDI/DWM resize stutter during reveal/morph (`10ms` timer = 64 FPS), `16ms` (60 FPS) during taskbar frog hops, custom 2-state pixel-art Pin icon + 150ms localized tooltips on Peek toolbar, `Notch: AUTO/PIN <EDGE>` in Tab 3 Settings, and checked `Notch Auto-Hide` in System Tray menu.

### Feature 10 — Phase 4: RPG Visual Grid Bag, Tackle Bench Crafting & Live Custom Diorama
- **Phase 4A (RPG Visual Grid Bag + Trophy Lock):** Tab 2 (`MARKET / PASAR`) upgraded to 4 full-width sub-tabs (`[BAG]` | `[CRAFT]` | `[SHOP]` | `[ORDERS]`). `[BAG]` features `[FISH]`/`[MATS]`/`[GEAR]` filters, a `6×3` (`18`-slot/page) RPG pixel-art icon grid with golden padlock / Hot Fish amber border / star pips / stack counts / green `E` equipped badges, and a right-hand RPG Inspector Card with **2× zoomed sprite preview**, `[LOCK]`/`[UNLK]` trophy protection (skipping locked fish on `SELL 1` & `SELL ALL`), and `[EQUIP]`/`[REMOVE]` live gear buttons.
- **Phase 4B (Cozy Crafting — "Tackle Bench"):** 5 passive additive materials (*Driftwood*, *River Moss*, *Glow Pebble*, *River Pearl*, *Golden Scale* — bonus drops on catches, focus completions, and claimed Daily Orders, never replacing fish), 15 one-click recipes across `[BAIT]` (3), `[CHARM]` (3), and `[STYLE]` (9), and 3 permanent passive Charms (*Frog Bell*, *Raindrop Charm*, *Golden Lure*).
- **Phase 4C (Live Custom Diorama Cosmetics):** 4 Angler Hats (*Bucket Hat*, *Raincoat Hood*, *Bamboo Caping*, *Cozy Beanie*), 4 Custom Bobbers (*Classic Float*, *Wooden Duck*, *Lotus Float*, *Lantern Float* glowing full-bright at Evening/Night), and 3 Animated Dock Decor props (*Hot Coffee Mug*, *Mini Bonsai*, *Wind Chime*) rendered live in **both** the `180×90` Main Diorama (`scene.rs`) and Bottom Taskbar Promenade (`notch_ui.rs`).

### Feature 11 — Phase 5: Multi-Biome Foundation, Anti-P2W `1.0×` Parity, `WORLD` Tab & Biome 2: Bamboo Mist Gorge V3
- **Anti-P2W Scenery / Steam DLC-Ready Architecture (`src/core/biome.rs`):** Pluggable `BiomeAccess` (`Starter`, `FreeOpen`, `Unlockable`, `DlcEntitlement { steam_app_id }`), strict **`1.0×` Normalized Economy Parity** (weighted avg coin value `24.24g` vs `24.23g` = 99.96% parity, universal crafting drops), and `is_base_game` completion separation so optional DLC biomes never create Pay-to-Win or block 100% base completion.
- **Dedicated `WORLD` (`DUNIA`) Tab (`FOCUS | WORLD | MARKET | LOG | USER`):** Scenic biome postcards, `1.0× Coin Parity (0% P2W)` badge, right-hand inspector with 8 native species preview slots, and 1-click `[SAIL HERE]` with `0.55s` misty wipe that **preserves active Pomodoro/Focus timers**.
- **Biome 2: Bamboo Mist Gorge V3 (`scripts/art_bamboo_gorge.py` + `scripts/art_nature_modular.py` — 25 new sprites, `105/105` total):** 8 native gorge species (*Bamboo Minnow*, *Jade Goby*, *Mist Loach*, *Emerald Perch*, *Gorge Crab*, *Bamboo Eel*, *Cloud Koi*, *Mist Dragonfish*) + **12 reusable modular nature assets** (4f cliff waterfall, deep bamboo thicket, 4f tall swaying bamboo, foreground framing bamboo, 4f diagonal jade whitewater stream, dockless mossy rock headland & left boulder bank, swaying ferns, dense *rimbun* grass & wildflowers, bobbing lily pads, bamboo shoots, 3f Mossy Stone Toro pagoda lantern). Features a **6-layer multi-depth stack with 4-plane depth mist weaving**, emerald-jade spring water glaze, volumetric diagonal god-rays / night silver moonbeams + Stone Toro warm radial glow (`Framebuffer::blend_opaque_pixel` preserving strict binary alpha `0`/`255`), live-themed across `180×90` Main Diorama AND all 3 Smart Notch edges (`BiomeNotchTheme::bamboo_mist_gorge(tod)`), plus per-biome Fishpedia filters (`[RIVER x/12]` | `[BAMBOO x/8]`) in `LOG`.

### Feature 12 — Phase 6: Biome 3 — Coral Cove (*Teluk Karang*)
- **Underwater Reef Diorama (`src/renderer/coral_cove.rs`):** Sunlit turquoise-to-navy ocean depth canyon with sunlit surface waves, cliffside palm perch, swaying kelp, animated Manta Ray, pulsing bioluminescent Reef Squid, scuttling Red Reef Crab, pearl clam, rising bubbles, strict above-waterline `Misty` sea-fog (`y <= 43`), and Coral Cove Smart Notch theming across all 4 edges (`Top`/`Left`/`Right`/`Bottom Promenade`).
- **8 Native Marine Species (`122/122` assets):** *Coral Clownfish*, *Reef Blue Tang*, *Red Reef Crab*, *Sunburst Butterflyfish*, *Lantern Reef Squid*, *Golden Seahorse*, *Crown Lionfish*, and *Pearl Manta* with strict `1.0×` anti-P2W economy parity and dedicated `[CORAL]` Fishpedia pill.

### Feature 13 — Pure-Rust Procedural Cozy Audio Engine
- **Zero-Crate, Zero-Asset Procedural DSP (`src/audio/synth.rs` + `src/audio/mod.rs`):** 100% original stereo 44.1 kHz math-synthesized audio streamed via native Windows `winmm.dll` (`waveOut*` triple-buffered ring). Closes the audio device and parks at **0.00% CPU** whenever `Audio = OFF` or **Meeting Stealth** is active.
- **Adaptive Soundscapes & Polyphonic Cozy SFX:** Smooth crossfades between *Cozy Riverbank* (babbling stream, droplets, daytime birds, night crickets), *Bamboo Mist Gorge* (cliff waterfall, bamboo wind, zen *shishi-odoshi* knocks), and *Coral Cove* (ocean surf waves, foam, reef bubbles), layered with `CozyRain` / `Breezy` / `Misty` weather and a 24-voice SFX pool (`Cast`, `Bite`, 1–3★ `Catch` kalimba chimes, `FrogRibbit`, `FocusComplete`/`BreakComplete`, `FrenzyStart`, `SailWhoosh`, `CoinClink`) through a soft `tanh` limiter.
- **1-Click Controls Everywhere:** Plays continuously across Notch, Peek, and Expanded modes when `Audio = ON`, with 1-click Mute/Unmute on **Peek Toolbar** (pixel speaker icon + 150ms tooltip), **Expanded Top Bar** (Quick-Mute Speaker), **`SETUP -> GENERAL` Cozy Audio Studio** (`Sound` + 4-seg `Ambient`/`Effects` meters + `[TEST CHIME]`), and **System Tray** (`Cozy Audio`).

### Feature 14 — Menu UX Overhaul & 5-Pillar Re-Categorization
- **Flat 5-Pillar Top Navigation (`FOCUS | WORLD | BAG | SHOP | SETUP`) + Quick-Mute Speaker:** Eliminates 3-level nested sub-tabs, adds amber craft/order notification dots + live Google Sync LED on `SETUP`, and places 1-click Mute/Unmute right beside the coin counter.
- **Cleaner Pillar Architecture:**
  - `FOCUS`: Zero duplicate clock, Session Summary Pill (`Sess:N  Xm`), bordered cozy empty-task card, tighter dynamic Agenda spacing.
  - `WORLD`: `SPOTS` (3 biomes + clickable `[DEX >]` & `Dex: X/Y | 3 Spots >`) + full-width `2×3` `FISHPEDIA` (zero fish name truncation) + bottom Career Stats strip.
  - `BAG`: Flat 2-level `FISH (N) | MATS | GEAR (x/14) | CRAFT *`, clean `Catch Bag` header, untruncated `HOT +30%:` banner.
  - `SHOP`: Dedicated `STORE | ORDERS (N)` with `Rod X | Boat Y` summary pill.
  - `SETUP`: Unified `GENERAL` (2-col `DISPLAY & WINDOW` with human-readable `Notch` + `COZY AUDIO` studio with 4-seg meters & `[TEST CHIME]`) + `ACCOUNT` (Google Sync & Cloud Save).
- **Companion Card Polish:** Readable `Rod X | Boat Y | +Z%` line + clickable Bait row jumping straight to `SHOP -> STORE`.

### Feature 15 — Cozy Break Session Haul Card
- **Pure Focus Recap on Break (Zero Extra Bonus):** Tracks catches, new species discoveries, best catch `(grade, weight_g)`, materials dropped, and session coins via `SessionHaulTracker` -> automatically surfaces a cozy summary card upon entering `Break` (*e.g.*, `"25m Focus Complete! — 4 Fish, 1 New Species, +30C"` / `"25m Fokus Selesai! — 4 Ikan, 1 Spesies Baru, +30C"`).
- **Cross-Mode Presentation:** Displays cleanly inside Expanded (`360×240`) with 2× best-catch showcase + `[NICE!]` + `[OPEN BAG]`, as a compact overlay in Peek (`180×90`), and as a live toast on collapsed Smart Notches; dismissible in 1 click or auto-cleared on Break end / new Focus.

### Feature 16 — Modular Paper-Doll Wardrobe, Skin/Hair Studio & Outfit Boutique
- **8 Independent Pure-Cosmetic Slots (44 Items, 0 Stats):** `Skin` (5 free), `Hair` (5 free), `Hat` (7 incl. removable bare-head hair), `Shirt` (6), `Outer / Vest` (6), `Scarf` (5), `Pants` (5 incl. shorts), and `Boots` (5 incl. sandals) — zero stats, zero P2W, 100% free mix-and-match.
- **Zero-Allocation Pure-Rust `32×32` Paper-Doll Compositor (`src/renderer/wardrobe.rs`):** Stack-allocated `4 KB` buffer supporting all 5 `FishingPhase` × 4 animation frames, 7 arm sleeve poses, custom hair crowns, skin-showing shorts/sandals, 1px `Ink Plum` outlines, `TimeOfDay` LUT, and live rendering across all 3 Main Diorama biomes, the Bottom Taskbar Promenade, `BAG -> GEAR` Wardrobe Studio (`[POSE]` + `[RND/ACAK]`), and `SHOP -> OUTFIT` Boutique (live `2×` Try-On preview + `ALL | HAT | TOP | BTM` filters).
- **Mixed Cozy Acquisition:** Free starter defaults, Coin purchases in `SHOP -> OUTFIT` (16 boutique garments), and 6 new Material-craftable garments under `BAG -> CRAFT -> [STYLE]`, backed by 7 `#[serde(default)]` `SaveData` fields for 100% save compatibility.

### Feature 17 — Interactive Global Archipelago World Map (`WORLD -> SPOTS`)
- **Full-Width `340×99` Hand-Drawn Pixel Atlas (`scripts/art_world_map.py` + `src/renderer/world_map.rs`):** Replaces the flat biome text list with a cohesive main island (*Codock Island* housing `RIVER`, `BAMBOO`, and `CORAL`), surrounding natural satellite islets, and a cloud-veiled Eastern Frontier (`???`) ready for future biome scaling. Features soft pastel ocean/terrain, selective warm-ink (`BARK_DARK`) coastlines, carved mountain ridge chains, scalloped woodland canopies, stepped cliffs, 5 interconnected rivers/ponds, and grounded cozy landmarks.
- **Artistic Volumetric & Translucent Live Clouds:** Zero-allocation stack-buffered painter's-order cumulus clouds, translucent mist skirts, delicate cirrus streaks, and soft ocean cast shadows composited strictly via `Framebuffer::blend_opaque_pixel` (preserving 100% hard binary outer window alpha `0`/`255`), alongside animated waterfall shimmer, cape lighthouse beacon, ocean glints, vintage 8-point compass rose, and an anchored sailing ship tracking the active biome.
- **Smooth Auto-Pan & Floating Spot Detail Drawer:** Clicking any pin smoothly glides `world_map_pan_x` to `-38px`, highlights the golden dotted sailing route, and opens a wooden Spot Detail Card (`[X]` close, `[DEX >]`, 8 native fish slots, `[SAIL HERE]`) while keeping all 3 main-island pins visible and clickable on the left.

### Feature 18 — Cozy Living Desktop Pack (Focus Streak & Weekly Chart, Soundscape Mixer, Si Kodock Micro-Behaviors & CPU Cozy Lighting)
- **Focus Streak & Weekly Pixel Chart (`FOCUS -> STATS`):** Tracks daily focus minutes in `SaveData::daily_focus_minutes` (90-day auto-pruned, `#[serde(default)]`) with stress-free yesterday-grace streak counting (`current_focus_streak` + `best_focus_streak`) and a 7-day auto-scaled pixel bar chart highlighting today in warm amber.
- **Custom Cozy Soundscape Mixer (`SETUP -> GENERAL`):** Adds 3 independent 1-click ambient layers (`RAIN` / `FIRE` / `WIND`) playable over any biome/weather, including a new pure-Rust procedural **Campfire Crackle DSP** (stereo hearth warmth + stochastic woody ember pops) with live `+R`/`+F`/`+W` status tags and 0% CPU Stealth/OFF sleep.
- **Si Kodock Living Taskbar Micro-Behaviors (Bottom Promenade):** Peaceful Night napping (`TaskbarFrogPhase::Sleeping`) with crisp outlined floating `z Z`, celebratory 3-hop victory jumps on Pomodoro completion, and periodic shimmering clickable taskbar treasures (`loot_bottle` or crafting materials via `UiAction::CollectFrogFind`).
- **CPU "Shader-Style" Cozy Lighting Polish (`src/renderer/scene.rs`):** Warm radial golden glow + dancing water reflection around Evening/Night Riverbank dock lantern and Lv.3 Boat bow lantern, animated water shimmer bands, and double-ring `CozyRain` splash ripples with rebound droplets—all `< 0.5 ms/frame` on CPU with strict binary outer window alpha (`0`/`255`).

### Feature 19 — Biome 4: Maple Vale (*Lembah Maple*) — Tall Asymmetrical Autumn Village (`180×135`) & Roaming Wildlife
- **Tall Asymmetrical Organic Diorama (`src/renderer/maple_vale.rs` + `scripts/art_maple_vale.py`):** First per-biome dynamic Peek height (`180×135` in Peek Mode, seamlessly cropped to the lower `180×90` lakeside slice in `360×240` Expanded Mode) featuring a realistic non-boxy floating silhouette: open left sky & harvest sun/moon -> soaring 6-building terraced autumn hillside village (timber lodges, half-timbered red-roofed cottages, alpine bell-spire) framed by sweeping golden-crimson maple boughs, tall dark pines, and a crackling lakeside campfire.
- **Mirror Autumn Lake & 3 Animated Roaming Autumn Wildlife Creatures:** Real-time rippled mirror reflections of the hillside village & trees + golden sun reflection path + glowing Evening/Night village windows & water reflections, brought to life by a strolling & drinking **Spotted Autumn Stag Deer** (`wildlife_autumn_deer`), trotting **Red Fox** (`wildlife_autumn_fox`), and gliding **Mallard Duck** (`wildlife_autumn_duck`).
- **8 Native Autumn Species, Procedural Audio, World Map Eastern Isle & Smart Notch:** Adds 8 autumn species (`1.0×` Anti-P2W parity, `36` fish total, 4-pill `FISHPEDIA`), reveals the **Eastern Maple Vale Isle** with clickable 4th pin `MAPLE` & auto-panning golden route on `WORLD -> SPOTS`, adds `BiomeNotchTheme::maple_vale` across all 4 screen edges, and adds calm autumn lake + crisp breeze + hearth undertone + village wooden wind-chime audio (`142/142` sprites, 41/41 tests).

### Feature 20 — Multi-Monitor Edge Snapping, Angler's Almanac UX Polish, Extended Focus History & Maple Vale Wildlife Micro-Interactions
- **Multi-Monitor Edge Snapping (`src/core/dock.rs` + `src/platform/windows.rs`):** Enumerates all active monitor work areas via Win32 `EnumDisplayMonitors` + `GetMonitorInfoW`, snaps magnetically to any edge of any monitor (including negative-X left displays & ultrawides), persists `SettingsData::dock_monitor_origin` (`#[serde(default)]`) with graceful primary fallback if unplugged, adapts Bottom Promenade width per monitor, and centers Angler's Almanac on Codock's active display.
- **Angler's Almanac UX Polish (`src/renderer/almanac_ui.rs` + `src/platform/windows.rs`):** Zone-aware mouse wheel scrolling across Calendars, Day Inspector, Month Grid & Week Timeline (with vertical scroll track); keyboard shortcuts (`M`, `W`, `H`, `T`, `N`, `S`, `Up`/`Down`, `PageUp`/`PageDown`, `Shift+Tab` in Editor); double-click Month day cell (`CS_DBLCLKS`) to create event; `[R]`/`R:` recurring event badges and upgraded single-instance vs. series confirmation modal + notices.
- **Extended Focus History (`FOCUS -> STATS` + Almanac Monthly Focus Heatmap):** Interactive `<` / `>` week paging up to 12 weeks (~90 days) with date-range headers in `FOCUS -> STATS`, plus a 4-tier botanical **Monthly Focus Heatmap** (`[HEAT]` toggle / `H` key) in Angler's Almanac with per-day minute readouts, event pips, and bottom legend bar.
- **Maple Vale Roaming Wildlife Micro-Interactions (`src/renderer/maple_vale.rs`):** Clickable **Spotted Autumn Stag Deer** (`PetMapleDeer`) and **Red Fox** (`PetMapleFox`) across both Peek (`180×135`) and Expanded (`360×240`) with joyful mini-hops, `5×5` floating pixel hearts + golden sparkles, gentle chimes, and zero-stress off-cooldown bonuses (`+3C` + 35% Red Fox foraging material drop).

### Feature 21 — "The Old Angler's Journal" (Guided 4-Chapter Story, Grandpa's Letters, Cozy Bundles & Fishpedia Habitat Clues)
- **Guided 4-Chapter Main Story (`src/core/journal.rs` + `WORLD -> JOURNAL`):** Guides new players across `Cozy Riverbank` → `Bamboo Mist Gorge` → `Coral Cove` → `Maple Vale` (`BiomeAccess::StoryChapter { chapter }`) with 4 cozy objectives per chapter, 5 bilingual (EN/ID) **Grandpa's Letters** readable via a parchment reader overlay, subtle Break Haul note hint, Base Game Ending (*"Keeper of Codock Island"* + **Keeper's Crown** `hat_keeper_crown`), and `--unlock-all` QA flag.
- **4 Manual-Donation Cozy Bundles (`WORLD -> BUNDLES`):** Stardew Community Center-style biome collections (16 slots total) with manual lock-safe lowest-grade-first `[DONATE]` consuming fish/materials from `BAG`, subtle `SAGE_LEAF` pip & `BND` badge in `BAG -> FISH` (zero forced auto-lock), 4 exclusive stat-free cosmetics (`bobber_lily`, `decor_teapot`, `bobber_shell`, `decor_maple_lamp` with Evening/Night glow), and Grand 4-Bundle Perfection reward (`outer_heritage` *Grandpa's Heritage Coat* rendered live on the Paper-Doll).
- **Fishpedia Habitat Clues, Smart Retroactive Migration & Monotonic Cloud Merge:** Derives bilingual Time + Rain/Mist + Bait/Luck clues directly from `data/game_config.json` + `src/core/fishing.rs`; `base_discovered_fish_count()` isolates Base 100% (`36/36`) from future Expedition Postcard DLC (`StoryArcId::Expedition(BiomeId)`); `migrate_legacy_save_journal()` preserves all legacy unlocked/discovered biomes & backfills counters; `merge_monotonic_journal()` ensures multi-PC Drive Cloud Sync never loses journal or bundle progress (`147/147` sprites, 49/49 tests).

### Feature 22 — Icon-First UI Overhaul, Expanded Hover Tooltips & Desktop Ergonomics
- **33 Handcrafted Pure-Rust Mini Pixel Icons (`src/renderer/icons.rs`):** Strictly `Cozy Riverbank 24`, zero `#000000`, 0 heap allocations. Powers Stardew-style Active-Expands Top Nav (`28px` inactive icons / `74px` active icon+label), single-row 10-icon Wardrobe bar (`BAG -> STYLE`), icon-only Focus Play/Pause/Reset & Agenda Meet/Focus/Add, icon-only Soundscape Mixer (`Rain`/`Campfire`/`Wind`), Padlock + 1-click `[🎁 BND]` jump in `BAG -> FISH`, and `14×14` Rod/Boat/Basket icons in `SHOP -> STORE`.
- **Expanded Hover Highlights, `IDC_HAND`, 150ms Tooltips, Wheel Scroll & Shortcuts (`src/platform/windows.rs` + `src/renderer/ui.rs`):** Unified `HONEY_GLOW` hover ring + 150ms bilingual pixel tooltip on every Expanded button, `WM_MOUSEWHEEL` scrolling across every dashboard list/grid, `1–5`/`Space`/`M`/`Esc` keyboard shortcuts, recessed non-clickable status pills vs. beveled buttons, and clickable Companion Card weather & shop shortcuts (`147/147` sprites, 50/50 tests).

### Feature 23 — Release Pipeline, Embedded Si Kodock App Icon & One-Click Auto-Updater
- **Embedded Multi-Size Si Kodock `.ico` (`scripts/make_app_icon.py` + `build.rs`):** Crisp `Cozy Riverbank 24` multi-resolution (`16..256`) Windows icon embedded into `codock.exe` via Windows SDK `rc.exe` with auto-synced `Cargo.toml` version metadata and Win32 `LoadIconW`.
- **Non-Blocking GitHub Releases Auto-Updater (`src/updater/mod.rs`):** Uses existing `ureq` + `sha2` (0 extra crates) to check `zufarhandito/codock/releases/latest`, displays a cozy bilingual prompt (`[UPDATE NOW]` / `[MAYBE LATER]`), streams the portable ZIP with a real-time pixel progress bar + SHA-256 verification, and performs a safe detached `apply_update.cmd` swap + automatic relaunch without touching `%APPDATA%\codock\codock\save_data.json`.
- **One-Command Release Automation (`"riliskan"`):** Includes `scripts/package_release.ps1`, `.github/workflows/release.yml`, `CHANGELOG.md`, `README.md`, and `.agents/skills/riliskan/SKILL.md` so pushing any `v*` tag builds, tests, packages `Codock-vX.Y.Z-windows-x64.zip` + `SHA256SUMS.txt`, and publishes to GitHub Releases (`147/147` sprites, 51/51 tests).

---

## 6. Automated Test Suite (51/51 Passing in `src/main.rs`)

All 51 unit tests run in `< 1s` via `cargo test`:
1. `test_focus_timer_transition_and_bonus_coins`
2. `test_weighted_fishing_rng_and_luck_distribution`
3. `test_daily_market_deterministic_and_30_percent_bonus`
4. `test_task_reward_once_and_no_double_farming`
5. `test_json_save_load_roundtrip`
6. `test_asset_manifest_and_hard_alpha_hit_test` *(validates 124 sprites, 0 fallbacks, click-through, AND strict binary alpha during 4-plane Misty rendering)*
7. `test_pkce_s256_vector_and_oauth_state_validation`
8. `test_granular_consent_scope_parser`
9. `test_sqlite_outbox_enqueue_flush_and_conflict_handling`
10. `test_anti_double_reward_external_google_tasks`
11. `test_cloud_save_timestamp_merge_and_backup_preservation`
12. `test_avatar_pixelation_and_strict_cozy_riverbank_24_clamping`
13. `test_almanac_calendar_math_and_event_draft_validation`
14. `test_almanac_recurring_event_confirm_and_visibility_toggle`
15. `test_trophy_grade_computation_and_sell_pricing`
16. `test_optional_quick_hook_bonus_and_passive_autofish`
17. `test_manual_break_cast_and_new_time_of_day_species_weights`
18. `test_weather_species_weights_speed_and_deep_work_auto_rain`
19. `test_river_frenzy_activation_and_luck_boost`
20. `test_clickable_frog_blessing_and_anti_double_click`
21. `test_daily_orders_and_new_baits_rods_boats_progression`
22. `test_magnetic_edge_detection_and_top_right_safety_margin`
23. `test_dock_hover_intent_leave_grace_and_live_catch_morph`
24. `test_notch_rendering_all_edges_preserve_hard_binary_alpha`
25. `test_bottom_promenade_frog_hopping_blessing_and_deck_hover_bounds`
26. `test_phase4_trophy_lock_protects_sell_one_and_sell_all`
27. `test_phase4_tackle_bench_crafting_auto_equip_and_charms`
28. `test_phase4_custom_diorama_and_rpg_ui_preserve_hard_alpha`
29. `test_phase5_biome_economy_parity_and_native_isolation`
30. `test_phase5_sailing_preserves_focus_timer_and_pluggable_access`
31. `test_phase5_bamboo_gorge_world_tab_and_notch_hard_alpha`
32. `test_phase6_coral_cove_economy_parity_and_isolation`
33. `test_phase6_coral_cove_world_log_and_notch_hard_alpha`
34. `test_procedural_audio_engine_biomes_sfx_and_stealth_mute`
35. `test_audio_settings_backward_compat_ui_and_triggers`
36. `test_feature14_five_pillar_navigation_and_hard_alpha`
37. `test_session_haul_card_break_summary_no_extra_bonus_and_hard_alpha`
38. `test_feature16_modular_wardrobe_boutique_craft_and_hard_alpha`
39. `test_feature17_global_world_map_overview_drawer_and_hard_alpha`
40. `test_feature18_streak_mixer_frog_behaviors_and_cozy_lighting`
41. `test_feature19_maple_vale_tall_diorama_wildlife_parity_and_hard_alpha`
42. `test_feature20_multi_monitor_edge_snapping_and_unplug_fallback`
43. `test_feature21_almanac_ux_scroll_shortcuts_and_recurring_scope`
44. `test_feature22_focus_history_week_paging_and_almanac_heatmap`
45. `test_feature23_maple_vale_wildlife_pet_micro_interactions`
46. `test_feature21_journal_chapter_progression_and_guided_biome_unlocks`
47. `test_feature21_retroactive_migration_and_monotonic_cloud_merge`
48. `test_feature21_cozy_bundles_manual_donation_lock_safety_and_rewards`
49. `test_feature21_fishpedia_habitat_clues_base_isolation_and_hard_alpha`
50. `test_feature22_icon_first_hover_tooltip_wheel_shortcuts_and_bundle_jump`
51. `test_feature23_auto_updater_semver_sha256_script_and_ui_hard_alpha`

---

## 7. Progress Log & Git Commit History

| Commit | Milestone | Summary |
|---|---|---|
| `c85dbce` | Build 1 + Phase 2A | Initial MVP (taskbar diorama, Pomodoro, local tasks, Market, Save) + Google OAuth PKCE, Tasks, Agenda, Drive Cloud Save, Mock Mode |
| `d23b222` | Build 2 Phase 2B | Standalone Angler's Almanac compact calendar window (Month/Week/Editor/Recurring Confirm) + OAuth env fallback |
| `f0191cc` | Build 3 Phase 3A | 12 fish species, Trophy 1–3★ grades, optional Quick-Hook, manual Break cast, paginated Fishpedia |
| `905292c` | Build 3 Phase 3B | Living River weather, River Frenzy, clickable Si Kodock, Daily Fishing Orders, 4 baits, Rod Lv.1–5, Boat Lv.1–3 |
| `6e34f55` | Visual Polish (Mist) | 3 reusable 4-tier density mist assets + 4-plane smooth translucent depth fog + aerial mountain/pine haze |
| `0607a69` | Feature Docs Registry | Added `PROJECT_CONTEXT.md` + complete `docs/features/` registry (`01`–`08`) |
| `a97a55e` | Feature 09 (Core) | Magnetic Multi-Edge Smart Notch (`Top`/`Bottom`/`Left`/`Right`/`Floating`), hover reveal, live Catch/Bite morph |
| `9d4f08c` | Feature 09 (64 FPS & UX) | True 64 FPS zero-realloc slide stage, 2-state pixel Pin icon, and 150ms localized hover tooltips |
| `35033c3` | Feature 09 (3-Side Redesign) | 3-Side Lush Biome Redesign V2 (`BiomeNotchTheme`, 5 new reusable mini-biome sprites `62/62`, Top Organic Strip, Slim `18×60` Side Tabs, Bottom Full-Taskbar Transparent Promenade + autonomous hopping Si Kodock) |
| `7f61109` | Feature 10 (Phase 4A+4B+4C) | RPG `6×3` Visual Grid Bag + Trophy Lock, Tackle Bench Crafting (5 passive materials, 15 recipes, 3 Charms), Live Custom Diorama Cosmetics (4 Hats, 4 Bobbers, 3 Dock Decor in Main Diorama & Bottom Promenade), 18 new sprites (`80/80`), 28/28 tests |
| `bcb312f` | Feature 11 & 12 (Phase 5 & 6) | Multi-Biome Anti-P2W Foundation, `WORLD` Tab, Bamboo Mist Gorge V3, and Biome 3: **Coral Cove** (underwater reef diorama, above-waterline mist, 8 marine species, Coral Notch across all 4 edges, `122/122` sprites, 33/33 tests) |
| `c43674e` | Features 13–16 | Procedural Cozy Audio Engine, 5-Pillar Menu UX (`FOCUS \| WORLD \| BAG \| SHOP \| SETUP`), Cozy Break Session Haul Card, and Modular Paper-Doll Wardrobe & Outfit Boutique (`124/124` sprites, 38/38 tests) |
| `d3c00cd` | Feature 17 (World Map & RAM Opt) | Interactive `340×99` Global Archipelago World Map (`WORLD -> SPOTS`) with carved ridge mountains, scalloped forests, stepped cliffs, 5 rivers/ponds, live volumetric translucent clouds + sea shadows, smooth auto-pan, golden routes, anchored sailing ship, floating Spot Detail Drawer, plus zero-copy `dib.bits` scaling & `shrink_to_fit` RAM optimization (`5.65 MB` live private RAM, `125/125` sprites, 39/39 tests) |
| `82005c5` | Feature 18 & 19 (Living Desktop & Maple Vale) | Cozy Living Desktop Pack (Focus Streak & 7-Day Weekly Chart, Campfire/Rain/Wind Mixer, Si Kodock Night Nap/Victory/Treasure, CPU Cozy Lighting) + Biome 4 Maple Vale tall asymmetrical `180×135` autumn village, Mirror Lake, 3 roaming wildlife creatures, 8 autumn species (`142/142` sprites, 41/41 tests) |
| `0e110ea` | Feature 20 (Multi-Monitor, Almanac UX, Focus History & Maple Pets) | Multi-Monitor Edge Snapping (`EnumDisplayMonitors` + `GetMonitorInfoW` + `dock_monitor_origin` & unplug fallback), Angler's Almanac UX polish (zone-aware wheel scroll, `M`/`W`/`H`/`T`/`N`/`S`/`Shift+Tab`/`Up`/`Down`/DblClick, `[R]` recurring tags & upgraded scope modal), `FOCUS -> STATS` 12-week paging + Almanac Monthly Focus Heatmap, and clickable Maple Vale Stag Deer & Red Fox heart/sparkle micro-interactions (`142/142` sprites, 45/45 tests) |
| *(current)* | Feature 21 ("The Old Angler's Journal") | Guided 4-Chapter Main Story (`Cozy Riverbank` → `Maple Vale`), 5 bilingual Grandpa Letters & parchment reader overlay, 4 Manual-Donation Cozy Bundles (lock-safe, lowest-grade-first, `BAG -> FISH` `BND` badge), 5 new stat-free exclusive cosmetics (`hat_keeper_crown`, `outer_heritage`, `bobber_lily`, `bobber_shell`, `decor_teapot`, `decor_maple_lamp`), Fishpedia Habitat Clues, Smart Retroactive Migration, Monotonic Cloud Merge, `StoryArcId` DLC isolation & `--unlock-all` flag (`147/147` sprites, 49/49 tests) |

---

## 8. Task List (Status Tracker)

### Completed
- [x] Build 1 — Core MVP (CPU framebuffer, organic floating Peek/Expanded window, Pomodoro, local tasks, fishing loop, market, atomic JSON save, i18n EN/ID)
- [x] Build 2 Phase 2A — Google Account OAuth PKCE, SQLite offline cache + outbox, Google Tasks sync + anti-double-reward, Calendar Agenda + Meeting Stealth, Drive `appDataFolder` Cloud Save, pixelated `24×24` avatar, `--mock-google` mode
- [x] Build 2 Phase 2B — Standalone **Angler's Almanac** compact calendar window (Month/Week/Editor/Visibility/Recurring Confirm)
- [x] Build 3 Phase 3A — 12 fish species, Trophy 1–3★ system, optional Quick-Hook (`!`), manual Break cast, paginated Fishpedia
- [x] Build 3 Phase 3B — Dynamic Weather (`Sunny`/`Breezy`/`CozyRain`/`Misty` + Deep Work auto-rain), River Frenzy, clickable Si Kodock frog blessing, Daily Fishing Orders, 4 baits, Rod Lv.1–5, Boat Lv.1–3
- [x] Atmospheric VFX Polish — Reusable 4-plane smooth translucent depth mist & aerial haze
- [x] Feature 09 — Magnetic Multi-Edge Smart Notch & 3-Side Lush Biome Redesign (64 FPS zero-realloc stage, pixel Pin + 150ms tooltips, `BiomeNotchTheme`, Top Organic Overhanging Strip, Slim `18×60` Living Side Tabs, Bottom Full-Taskbar Transparent Promenade + autonomous hopping Si Kodock)
- [x] Feature 10 — Phase 4 (4A RPG Grid Bag + Lock, 4B Tackle Bench Crafting + 5 Passive Materials + 3 Charms, 4C Live Custom Hats / Bobbers / Dock Decor in Diorama & Promenade)
- [x] Feature 11 — Phase 5 (5A Multi-Biome Anti-P2W Foundation + Pluggable `BiomeAccess` + `WORLD` Tab + Per-Biome Fishpedia, 5B Biome 2: Bamboo Mist Gorge across Main Diorama & all 3 Smart Notch Edges)
- [x] Feature 12 — Phase 6 (Biome 3: Coral Cove underwater reef diorama, above-waterline mist, 8 marine species, Coral Notch across all 4 edges)
- [x] Feature 13 — Pure-Rust Procedural Cozy Audio Engine (Adaptive per-biome & weather DSP soundscapes, 24-voice polyphonic SFX, zero-crate `winmm.dll` streamer, Meeting Stealth auto-mute, Peek/TopBar/SETUP/Tray 1-click controls)
- [x] Feature 14 — Menu UX Overhaul & 5-Pillar Re-Categorization (`FOCUS | WORLD | BAG | SHOP | SETUP`, Top-Bar Quick-Mute Speaker, Full-Width `2×3` Fishpedia, Flattened 2-Level `BAG`, Dedicated `SHOP`, Unified 2-Col `SETUP` with Cozy Audio Studio & `ACCOUNT`, Polished Companion Card)
- [x] Feature 15 — Cozy Break Session Haul Card (Automatic focus recap upon entering Break across Expanded, Peek, and Smart Notch, zero extra bonus, EN/ID localized)
- [x] Feature 16 — Modular Paper-Doll Wardrobe, Skin/Hair Studio & Outfit Boutique (8 pure-cosmetic slots, 44 items, 0-alloc `32×32` Paper-Doll renderer live across Diorama & Bottom Promenade, `BAG -> GEAR` Studio, `SHOP -> OUTFIT` Boutique with live Try-On, 6 craftable `Style` outfits, `124/124` sprites, 38/38 tests)
- [x] Feature 17 — Interactive Global Archipelago World Map (`WORLD -> SPOTS` full-width `340×99` hand-drawn atlas, carved ridge mountains, scalloped forests, stepped cliffs, 5 rivers/ponds, zero-alloc live volumetric translucent cumulus/cirrus clouds + soft sea shadows, smooth auto-pan, golden route highlight, anchored sailing ship, floating wooden Spot Detail Drawer, `125/125` sprites, 39/39 tests)
- [x] Feature 18 — Cozy Living Desktop Pack (Focus Streak & 7-Day Weekly Pixel Chart in `FOCUS -> STATS`, Custom Cozy Soundscape Mixer `RAIN`/`FIRE` Campfire Crackle DSP/`WIND` in `SETUP -> GENERAL`, Si Kodock Living Taskbar Micro-Behaviors with Night `z Z` nap / Pomodoro victory hops / clickable taskbar treasures, CPU "Shader-Style" Cozy Lighting with dock & Lv.3 boat lantern glow / water reflection / shimmer / double-ring rain ripples, `125/125` sprites, 40/40 tests)
- [x] Feature 19 — Biome 4: Maple Vale (*Lembah Maple*) (Tall asymmetrical `180×135` autumn village diorama with non-boxy organic edges, dynamic per-biome Peek height, real-time Mirror Autumn Lake reflections, 3 animated roaming wildlife creatures — Stag Deer, Red Fox & Mallard Duck — 8 native autumn species with `1.0×` Anti-P2W parity, Eastern Isle `MAPLE` pin on World Map, Maple Vale Smart Notch across all 4 edges & autumn procedural audio, `142/142` sprites, 41/41 tests)
- [x] Feature 20 — Multi-Monitor Edge Snapping, Angler's Almanac UX Polish, Extended Focus History & Maple Vale Wildlife Micro-Interactions (`EnumDisplayMonitors` multi-monitor docking + unplug fallback, Almanac zone-aware scroll + keyboard shortcuts + double-click + recurring scope modal, `FOCUS -> STATS` 12-week paging + Almanac Monthly Focus Heatmap, clickable Stag Deer & Red Fox heart/sparkle bonuses, `142/142` sprites, 45/45 tests)
- [x] Feature 21 — "The Old Angler's Journal" (Guided 4-Chapter Main Story, 5 bilingual Grandpa Letters, 4 Manual-Donation Cozy Bundles, 5 new exclusive stat-free cosmetics, Fishpedia Habitat Clues, Smart Retroactive Migration, Monotonic Cloud Merge, Expedition Postcard DLC isolation & `--unlock-all` QA flag, `147/147` sprites, 49/49 tests)
- [x] Feature 22 — Icon-First UI Overhaul, Expanded Hover Tooltips & Desktop Ergonomics (`src/renderer/icons.rs` 33 mini icons, Active-Expands Top Nav, single-row 10-icon Wardrobe bar, Expanded hover glow + `IDC_HAND` + 150ms tooltips, dashboard `WM_MOUSEWHEEL` scroll, `1–5`/`Space`/`M`/`Esc` shortcuts, `[🎁 BND]` 1-click jump, `147/147` sprites, 50/50 tests)
- [x] Feature 23 — Release Pipeline, Embedded Si Kodock App Icon & One-Click Auto-Updater (`assets/app_icon.ico` + `build.rs`, pure-Rust GitHub Releases updater with SHA-256 + progress bar + safe restart, `scripts/package_release.ps1`, `.github/workflows/release.yml`, `.agents/skills/riliskan/SKILL.md`, `147/147` sprites, 51/51 tests)
- [x] **Feature 24 — Cozy Audio & Lo-Fi Studio + 1-Click Quick Productivity Popovers (`src/audio/music.rs` pure-Rust procedural Lo-Fi / Felt Piano / Biome Adaptive / 8-Bit Lullaby synth, 6-layer mixer `Rain`/`Fire`/`Wind`/`Vinyl`/`Brown`/`Thunder`, 4 1-click Mood Presets, Pomodoro Auto-Mood, 1-click Peek Quick-Bar `[Tasks][Agenda][Audio]`, 3 Compact `264×240` Quick Popovers with Smart Auto-Close + Sticky Pin, 6-Pillar Top Nav `[1..6]` with dedicated `AUDIO` tab & decluttered `SETUP -> GENERAL`, Windows Global Hotkeys `Alt+Shift+T/C/L/F`, wooden mini-radio + BPM notes & Si Kodock taskbar head-bob, `147/147` sprites, 53/53 tests)**

### Backlog / Saved Future Ideas
- [ ] **Biome 5+ Expansion & Quests:** Add future cozy spots (*Snowy Hot Spring*, *Moonlit Sakura Shrine*, or Steam Scenery DLC packs using `BiomeAccess::DlcEntitlement`) in the far-northeast cloud frontier (`???`) and optional Cozy Exploration Quests.
- [ ] **Live 2nd-Monitor & Real Google Calendar Field Verification:** Core multi-monitor logic & Almanac UX are unit-tested (`45/45`); perform live QA once a physical 2nd monitor or production Google account is connected.
- [ ] **Public Distribution & Google OAuth Production Setup:**
  - *Important architecture fact already discussed with user:* End-users do **NOT** create their own Google Cloud Console Client ID. For public release, the developer ships **one** verified Desktop OAuth Client ID (with Google OAuth consent screen verification for restricted/sensitive scopes like Calendar/Tasks/Drive `appDataFolder`, or a lightweight OAuth broker if keeping client secret server-side), plus installer/zip packaging with `assets/` + `data/` bundled cleanly.
- [ ] **GPU Renderer Evaluation (Only if Scope Changes Dramatically):**
  - *Already analyzed with user:* Staying on **CPU Framebuffer** is strongly recommended for the `180×90` / `360×240` pixel-art taskbar companion (`~15 MB` RAM, `3.24 MB` exe, zero dGPU wakeup on laptops, 100% click-through & RDP/sleep-wake reliability).
  - Only switch to **Raw Win32 Direct3D 11 + DirectComposition** (via `windows-sys`, avoiding heavy `wgpu`) if Codock ever pivots to high-resolution (720p+) 60 FPS widgets with full real-time 2D dynamic normal-map lighting, bloom, and hundreds of particles (note: D3D11 drivers will raise RAM to ~50–100+ MB).

---

## 9. Quick-Start Checklist for an Incoming AI Agent

1. Read this file (`PROJECT_CONTEXT.md`) and browse `docs/features/README.md` first; consult `codock_mvp_specification.md` and `codock_google_integration_specification.md` only for deep historical spec details.
2. **Mandatory Feature Documentation Rule:** Whenever you complete any new feature, visual upgrade, or gameplay/architecture overhaul, **create a new numbered doc (or update the relevant existing doc) inside `docs/features/`**, update `docs/features/README.md`, and update `PROJECT_CONTEXT.md` before committing.
3. When proposing new pixel art or visual effects (like water or mist), prefer generating a **standalone visual mockup first** (in scratch/preview) before modifying `src/` or `assets/` if the user asks to evaluate aesthetics first.
4. Whenever editing sprites in `scripts/`, run `python scripts/generate_assets.py` → `python scripts/verify_assets.py` (must be `0 ERRORS`) and update the sprite count assertion in `src/main.rs` (`test_asset_manifest_and_hard_alpha_hit_test`).
5. Before every release build, stop any running `codock.exe`, run `cargo test` (0 warnings, all tests pass), `cargo build --release`, then dump and visually inspect `preview/rust_*.png` using `--dump-preview` via `Start-Process -Wait`.
6. Keep user communication concise (Indonesian by default unless user switches language), include clickable `file://` links, and embed preview PNGs directly when showcasing visual changes.
