# Feature 17 — Interactive Global Archipelago World Map (`WORLD -> SPOTS`)

## 1. Overview & User Value
Replaces the flat 3-row text list inside `WORLD -> SPOTS` with a **full-width (`340×99` logical px) hand-drawn cozy pixel-art World Atlas** (*Codock Island & Eastern Horizon*). Players explore a cohesive main island with carved mountain chains, interconnected rivers & ponds, stepped cliffs, scalloped forests, natural satellite islets, and an uncharted cloud-veiled eastern frontier island ready for future biome scaling.

Clicking any fishing spot pin smoothly pans the atlas camera left and opens a floating wooden **Spot Detail Drawer** with native species previews, `[DEX >]` shortcut, and 1-click `[SAIL HERE]` — while keeping all 3 active main-island spots visible and clickable beside the card.

## 2. Functional Behavior & Rules
- **Full-Width Overview Default (`world_map_card_open = false`):**
  - Displays the full `340×99` atlas (`pan_x = 0.0`) showing *Codock Island* (`RIVER`, `BAMBOO`, `CORAL`), surrounding satellite islets, and the cloud-veiled Eastern Frontier (`???`) with a bottom-right `CLICK PIN TO EXPLORE` / `KLIK PIN UTK JELAJAH` hint pill.
- **Pin Interaction & Smooth Camera Auto-Pan:**
  - Clicking any active biome pin (`RIVER` / `SUNGAI`, `BAMBOO` / `BAMBU`, `CORAL` / `KARANG`) triggers `UiAction::SelectWorldBiome(biome)` → sets `world_selected_biome = biome`, opens the floating Spot Detail Drawer (`world_map_card_open = true`), and smoothly eases `world_map_pan_x` toward `-38.0` (`1 - exp(-12 * dt)` in `GameState::tick`).
  - All 3 main-island pins remain visible and clickable left of the drawer (`x < 178`), allowing rapid spot-to-spot comparison without closing the card.
  - Clicking `[X]` on the drawer OR clicking open sea background outside pins triggers `UiAction::CloseWorldSpotCard`, smoothly gliding `world_map_pan_x` back to `0.0`.
  - Clicking the uncharted Eastern Frontier `???` waypoint triggers `UiAction::WorldFrontierHint`, showing a cozy localized toast teasing upcoming biomes.
- **Live World Feedback:**
  - The vintage twin-masted sailing ship automatically anchors near the player's currently active biome (`CozyRiverbank` harbor bay, `BambooMistGorge` cove strait, or `CoralCove` turquoise lagoon) and gently bobs on the waves.
  - When a non-active biome is selected in the drawer, the dotted sailing route between `active_biome` and `selected_biome` lights up in animated warm gold (`HONEY_GLOW` / `AMBER_GOLD`).
  - Volumetric translucent clouds, cirrus wisps, waterfall shimmer, cape lighthouse beacon rays, and ocean wave glints animate gently in real time.

## 3. Architecture & Code Map
- **`scripts/art_world_map.py`** — Procedural pixel-art generator for `assets/sprites/scenery/scenery_world_map_340x99.png` (`340×99`, strict `Cozy Riverbank 24` palette, hard binary alpha `255`).
- **`assets/assets_manifest.json`**, **`scripts/generate_assets.py`**, **`scripts/verify_assets.py`** — Registers and validates sprite #125 (`scenery_world_map`, `125/125 PASSED, 0 ERRORS`).
- **`src/renderer/world_map.rs`** — Zero-allocation live atlas renderer:
  - Clipped `scenery_world_map` blit with horizontal camera pan (`MAP_X=10, MAP_Y=42, MAP_W=340, MAP_H=99`).
  - Stack-allocated (`[u8; 96 * 48]`) painter's-order volumetric cumulus cloud renderer + soft ocean cast shadows + wispy cirrus ribbons using `Framebuffer::blend_opaque_pixel` (strictly preserving hard binary outer window alpha `0`/`255`).
  - Animated waterfall, lighthouse beacon, ocean glints, dotted routes, anchored vintage sailing ship, interactive map pins with variable-width 5px mini atlas font, screen-space `CODOCK ISLAND` banner & ornate 8-point Compass Rose, and the floating wooden Spot Detail Drawer (`x=178..349, y=43..140`).
- **`src/core/state.rs`** — Added `world_map_card_open`, `world_map_pan_x`, `select_world_biome()`, `close_world_spot_card()`, `snap_world_map_pan()`, and smooth pan easing inside `GameState::tick()`.
- **`src/core/i18n.rs`** — Added EN/ID strings (`world_map_title`, `world_map_hint`, `world_compass_n`, `world_frontier_toast`).
- **`src/renderer/ui.rs`** — Added `UiAction::CloseWorldSpotCard` and `UiAction::WorldFrontierHint`; delegated `render_world_spots_pane` to `world_map::render_world_spots_map`.

## 4. UI / Visual Design & Art Assets
- **Sprite Asset:** `assets/sprites/scenery/scenery_world_map_340x99.png` (1 frame, `340×99`, strict 24-color palette, zero `#000000`, hard alpha `255`).
- **Art Style:** Soft pastel storybook ocean & terrain (`RIVER_MID`/`RIVER_SHALLOW`, `SAGE_LEAF`/`SPROUT_TIP`), selective warm-ink (`BARK_DARK`) coastlines & hand-carved jagged mountain ridge chains (snowy northern peaks, karst bamboo massif, warm southern coastal crags, eastern frontier peaks), scalloped organic forest canopies, stepped inland cliffs, 5 interconnected rivers/ponds, and layered translucent cumulus + cirrus clouds.
- **Visual QA Captures (`--dump-preview`):**
  - `preview/rust_tab_world_2x.png` — Full-width Global Archipelago Overview
  - `preview/rust_tab_world_selected_2x.png` — Bamboo Mist Gorge pin selected (auto-pan + golden route + floating drawer)
  - `preview/rust_tab_world_coral_2x.png` — Coral Cove pin selected (auto-pan + golden coastal route + floating drawer)

## 5. Persistence & Backward Compatibility
- `world_map_card_open` and `world_map_pan_x` are purely transient UI state on `GameState`; zero `SaveData` schema changes required (100% backward-compatible with all existing saves).

## 6. Automated Tests & QA Verification
- **`test_asset_manifest_and_hard_alpha_hit_test`** (`src/main.rs`) — Updated and passing for all **125/125** sprites with 0 fallbacks.
- **`test_feature17_global_world_map_overview_drawer_and_hard_alpha`** (`src/main.rs`) — Verifies Overview default state, all 3 biome pins + `???` frontier waypoint hitboxes, frontier toast, pin selection → drawer open + smooth camera auto-pan easing, `[X]` drawer close + return pan, EN/ID rendering, and strict hard binary alpha (`0`/`255`) across all pixels.
- **`cargo test`**: **39/39 passed, 0 warnings**.
- **`python scripts/verify_assets.py`**: **125/125 PASSED, 0 ERRORS**.

## 7. Known Limitations / Future Enhancements
- When future biomes unlock on the Eastern Frontier island (or beyond), the base atlas canvas can be widened beyond `340px` and the camera pan target generalized per-pin (e.g., centering each selected pin left of the drawer).
