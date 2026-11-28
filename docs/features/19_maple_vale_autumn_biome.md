# Feature 19 — Biome 4: Maple Vale (*Lembah Maple*) — Tall Asymmetrical Autumn Village (`180×135`), Roaming Autumn Wildlife & Eastern Isle

> **Milestone:** Phase 7 — Biome 4: Maple Vale  
> **Status:** Complete (41/41 unit tests pass, 0 compiler warnings, 142/142 sprites strictly verified, visually QA'd)  
> **Primary Modules:** `src/core/biome.rs`, `src/core/dock.rs`, `src/core/state.rs`, `src/core/fishing.rs`, `src/audio/synth.rs`, `src/renderer/maple_vale.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/world_map.rs`, `src/renderer/ui.rs`, `scripts/art_maple_vale.py`, `scripts/art_world_map.py`, `data/game_config.json`

---

## 1. Overview & User Value

**Maple Vale (*Lembah Maple*)** is Codock's fourth playable fishing biome, designed with a **grounded, realistic 16-bit painterly autumn atmosphere** and a **first-of-its-kind tall scenic asymmetrical diorama (`180×135` in Peek Mode)** whose organic non-boxy sides melt effortlessly onto any desktop wallpaper:

- **Asymmetrical Golden-Ratio Silhouette (Open Left → Soaring Village Right):** Opens wide to the sky, low misty autumn hills, harvest sun / crescent moon, golden reeds, and calm mirror water on the left, while rising diagonally into a **dense 6-building terraced lakeside autumn hillside village** (2-story timber lodges, cream half-timbered red-roofed cottages, and an alpine bell-spire tower) framed by sweeping golden-crimson maple boughs, dark alpine pines, and a crackling lakeside campfire on the right.
- **Roaming Autumn Wildlife:** Brings the lakeside to life with 3 smoothly animated autumn creatures strolling & paddling along clear unobstructed paths: a **Spotted Autumn Stag Deer** strolling the open-left promenade and dipping its antlers to drink, a **Cozy Red Fox** trotting beside the waterfront timber lodges, and an **Autumn Mallard Duck** gliding calmly across the mirror lake.
- **Zero-Boxy Organic Silhouette & Dynamic Per-Biome Peek Height:** Uses `BiomeId::peek_dimensions()` (`180×135` for Maple Vale, `180×90` for Biomes 1–3) so Peek Mode showcases the full soaring autumn hillside while `360×240` Expanded Mode smoothly frames the lower `180×90` lakeside slice without shifting a single dashboard pixel.
- **Strict `1.0×` Anti-P2W Economy Parity:** Ships with **8 native autumn fish species** matching Cozy Riverbank's expected coin curve (`< 4%` delta) and unlocks freely (`BiomeAccess::FreeOpen`) on the newly revealed **Eastern Maple Vale Isle** in `WORLD -> SPOTS`.

---

## 2. Functional Behavior & Rules

### A. Dynamic Per-Biome Peek Size & Cropped Expanded Viewport
- `BiomeId::MapleVale.peek_dimensions()` returns `(180, 135)` (`360×270` screen px at 2×); Biomes 1–3 continue using `(180, 90)`.
- `DockState::active_logical_size_for_peek` and `visible_logical_size_for_peek` dynamically scale Peek, Bottom slide-up, and Top/Left/Right reveal bays (`184×139` when docked on Top/Left/Right) while keeping collapsed Smart Notch footprints unchanged.
- In `UiMode::Expanded` (`360×240`), `maple_vale::render_maple_vale_diorama` automatically clips to `src_y = 45..135` (`view_h = 90`), displaying both lakeside timber lodges, mid hillside cottages, mirror lake reflections, wildlife, boat + angler, campfire, and Si Kodock inside the bottom-right `180×90` slot with zero UI bleed.

### B. Live Mirror Autumn Lake & Roaming Wildlife AI
- **Real-Time Mirror Lake Reflections:** Samples `scenery_maple_vale_bg` rows `y = 92..44` directly with live sine-wave ripple distortion (`sin(wy * 0.56 + phase)`), layered with a shimmering Morning/Evening golden sun reflection path, specular glints, floating autumn leaves, and `River Frenzy` golden school sparkles.
- **3 Autonomous Roaming Wildlife Creatures (0 extra RAM):**
  - `wildlife_autumn_deer` (`20×20`, 4f): Patrols `x = 18..50` along the open-left stone promenade (`24s` cycle), pausing to lower its head (`frame 3`) and drink from the lake.
  - `wildlife_autumn_fox` (`16×12`, 4f): Trots `x = 98..132` past the hero right timber lodge (`20s` cycle) with curious sniffing pauses (`frame 3`).
  - `wildlife_autumn_duck` (`12×10`, 4f): Glides `x = 96..122` across the open right-center mirror lake (`18s` cycle) with gentle vertical bobbing.

### C. CPU "Shader-Style" Cozy Autumn Lighting & Weather
- **Evening & Night Village Glow:** Illuminates 18 multi-paned window anchors across all 6 terraced buildings with soft radial amber light + dancing golden vertical reflections on the dark lake beneath the waterfront lodges.
- **Crackling Campfire & Woodsmoke:** Live 4-frame `prop_campfire` at `(139, 96)` casting flickering radial firelight, curling translucent woodsmoke wisps, and water-clipped reflection streaks (never bleeding onto boulders), plus Lv.3 boat lantern glow.
- **Tumbling Autumn Leaves & Weather:** 7 drifting crimson/amber/gold leaves (`12` in `Breezy`), double-ring `CozyRain` ripples, valley `Misty` fog, and Night village fireflies — strictly preserving hard binary outer window alpha (`0` or `255`).

### D. 8 Native Maple Vale Species (`data/game_config.json`)
| ID | EN / ID Name | Rarity | Weight | Price | Bonus |
|---|---|---|---:|---:|---|
| `fish_maple_minnow` | Maple Minnow / *Wader Maple* | Common | 34.0 | 10C | `day_15` |
| `fish_copper_loach` | Copper Loach / *Uceng Tembaga* | Common | 32.0 | 12C | `none` (`CozyRain +25%`) |
| `fish_amber_bitterling` | Amber Bitterling / *Bitterling Senja* | Common | 28.0 | 14C | `morning_10` |
| `fish_autumn_crayfish` | Crimson Crayfish / *Udang Merah* | Uncommon | 13.0 | 30C | `evening_25` (`CozyRain +25%`) |
| `fish_crimson_perch` | Crimson Perch / *Perch Maple* | Uncommon | 11.5 | 35C | `morning_20` |
| `fish_golden_medaka` | Golden Medaka / *Medaka Emas* | Rare | 5.5 | 90C | `night_25` (`Misty +30%`, `Firefly +45%`) |
| `fish_harvest_salmon` | Harvest Salmon / *Salmon Gugur* | Rare | 4.5 | 110C | `luck_boosted` (`Misty +30%`, `Firefly +45%`) |
| `fish_ember_koi` | Ember Lantern Koi / *Koi Lentera Senja* | Mythic | 1.0 | 240C | `luck_strong` (`Misty +30%`, `Firefly +45%`) |

### E. Procedural Audio, World Map & Smart Notch Integration
- **Procedural Audio (`src/audio/synth.rs`):** Smoothly crossfades `maple_gain` into calm mirror-lake lapping, crisp autumn leaf breeze (`0.55` base), warm lakeside campfire hearth undertone (`0.42` base, boosting to `1.0` with `FIRE` mixer), birds/twilight crickets, and periodic wooden village wind-chimes (`WindChime`).
- **World Map (`WORLD -> SPOTS`):** Reveals the Eastern Isle in `scenery_world_map_340x99.png` with crimson/amber autumn canopies, inland lake, village lodge & alpine spire, clickable 4th pin **`MAPLE`** (`x=286, y=53`), golden sailing route across the Eastern Strait, anchored sailing ship (`x=258, y=56`), and smooth camera pan (`PAN_WHEN_EAST_DRAWER_OPEN = -142.0`) when opening the Spot Detail Drawer!
- **Smart Notch (`src/renderer/notch_ui.rs`):** Full `BiomeNotchTheme::maple_vale(tod)` across Top Organic Strip (mini maples, autumn bushes, falling leaves, crackling campfire at Night), Left/Right Slim Tabs (terracotta/amber trim + crackling campfire), and Bottom Taskbar Promenade (mini maples, autumn bushes, weathered autumn mini-dock, crackling pier campfire).
- **Fishpedia (`WORLD -> FISHPEDIA`):** Updated to 4 balanced `44px` biome filter pills (`RIVER | BAMBOO | CORAL | MAPLE`, 36 fish total).

---

## 3. Architecture & Code Map

| File | Responsibility |
|---|---|
| `scripts/art_maple_vale.py` | Procedural pixel-art generator for all 17 new Maple Vale sprites (8 fish, 3 animated wildlife, 2 `180×135` diorama layers, campfire, mini maple, autumn bush, autumn mini-dock) |
| `scripts/art_world_map.py` | Reveals Eastern Maple Vale Isle (autumn forests, inland mirror lake, village & alpine spire) |
| `scripts/generate_assets.py`, `scripts/verify_assets.py`, `assets/assets_manifest.json` | Registers & strictly validates all **142/142** sprites (`Cozy Riverbank 24`, hard binary alpha `0`/`255`) |
| `src/core/biome.rs` | Adds `BiomeId::MapleVale`, `BIOMES[3]`, and `BiomeId::peek_dimensions()` |
| `src/core/dock.rs`, `src/core/state.rs` | Per-biome dynamic Peek sizing (`visible_logical_size_for_peek`, `active_logical_size_for_peek`) & Eastern Isle World Map auto-pan (`target_world_map_pan`) |
| `src/core/fishing.rs`, `data/game_config.json` | 8 native Maple Vale species with `1.0×` Anti-P2W parity + Rain/Mist/Firefly bonus rules |
| `src/audio/synth.rs` | `maple_gain` ambient autumn lake + crisp breeze + hearth undertone + village wooden wind-chime |
| `src/renderer/maple_vale.rs` | Dedicated tall `180×135` / cropped `180×90` Maple Vale renderer (mirror lake, 3 roaming wildlife creatures, boat/angler, campfire, cozy village lighting) |
| `src/renderer/scene.rs` | Routes `BiomeId::MapleVale` + exposes shared `render_diorama_overlays` |
| `src/renderer/notch_ui.rs` | `BiomeNotchTheme::maple_vale` across all 4 screen edges + dynamic Peek bay centering |
| `src/renderer/world_map.rs`, `src/renderer/ui.rs` | 4th clickable `MAPLE` pin + golden strait route + 4-pill `FISHPEDIA` filter bar |
| `src/main.rs` | 5 new preview dumps (`rust_maple_vale_*_2x.png`) + unit test #41 (`test_feature19_maple_vale_tall_diorama_wildlife_parity_and_hard_alpha`) |

---

## 4. UI / Visual Design & Art Assets

- **17 New Verified Pixel-Art Sprites (`142/142 PASSED, 0 ERRORS`):**
  - 8 fish (`fish_maple_minnow` .. `fish_ember_koi`, `16×16`)
  - 3 animated roaming wildlife (`wildlife_autumn_deer` `20×20×4f`, `wildlife_autumn_fox` `16×12×4f`, `wildlife_autumn_duck` `12×10×4f`)
  - 6 scenery/notch sprites (`scenery_maple_vale_bg` `180×135`, `scenery_maple_vale_fg` `180×135`, `prop_campfire` `16×16×4f`, `scenery_mini_maple` `16×22×2f`, `scenery_autumn_bush` `24×16×2f`, `prop_autumn_mini_dock` `54×16`)
- **Verified Preview Renders (`preview/`):**
  - `preview/rust_maple_vale_day_2x.png`
  - `preview/rust_maple_vale_evening_2x.png`
  - `preview/rust_maple_vale_night_2x.png`
  - `preview/rust_maple_vale_world_2x.png`
  - `preview/rust_maple_vale_notch_2x.png`

---

## 5. Persistence & Backward Compatibility

- Uses existing `SaveData::active_biome` and `unlocked_biomes` strings with `BiomeId::from_id("maple_vale")` — **100% backward compatible** with all existing `save.json` files (`MapleVale` uses `BiomeAccess::FreeOpen` so existing players can sail there immediately!).

---

## 6. Automated Tests & QA Verification

- **Asset QA Gate:** `python scripts/verify_assets.py` → **142/142 PASSED, 0 ERRORS**.
- **Unit Test #41 (`src/main.rs`):** `test_feature19_maple_vale_tall_diorama_wildlife_parity_and_hard_alpha` verifies:
  1. 8 native Maple Vale species & `< 4%` `1.0×` Anti-P2W economy parity against `CozyRiverbank`.
  2. Dynamic Peek dimensions `(180, 135)` for `MapleVale` vs `(180, 90)` for `CozyRiverbank`.
  3. Day / Evening / Night+Rain / Morning+Misty renders preserving open-left sky & non-boxy edge click-through and strict binary alpha (`0`/`255`).
  4. `WORLD -> SPOTS` clickable `MAPLE` pin, Eastern Isle auto-pan (`< -100px`), cropped `180×90` Expanded diorama, and all 4 Smart Notch edges preserving strict binary alpha.
  5. Maple Vale procedural stereo audio synthesis.
- **Full Suite:** `cargo test` → **41 passed, 0 failed**, **0 compiler warnings** in both test and release builds.

---

## 7. Known Limitations / Future Enhancements

- Future Biome 5+ (e.g., *Snowy Winter Hot Spring* or *Moonlit Sakura Shrine*) can expand into the cloud-veiled far-northeast peaks (`???`) using the exact same modular biome renderer + per-biome `peek_dimensions()` hook.
- Optional clickable micro-interactions on the roaming Stag Deer or Red Fox (e.g. a cute heart/sparkle reaction) can be added cleanly as zero-stress flavor bonuses.
