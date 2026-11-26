# Feature 11 — Multi-Biome Foundation, Anti-P2W Economy Parity, `WORLD` Map Tab & Biome 2: Bamboo Mist Gorge

> **Milestone:** Phase 5 (5A Multi-Biome Foundation + 5B Bamboo Mist Gorge)  
> **Status:** Complete & Verified (`31/31` unit tests pass, `93/93` sprites pass QA, 0 warnings)

---

## 1. Overview & User Value

Codock evolves from a single-spot companion into a **Multi-Biome Cozy World** while preserving 100% stress-free productivity and strict **Zero Pay-to-Win (0% P2W)** fairness:
- Adds **Biome 2: Bamboo Mist Gorge** (*Jurang Bambu Kabut*) right alongside the starter **Cozy Riverbank** (*Tepi Sungai Cozy*).
- Adds a dedicated **`WORLD` (`DUNIA`)** top-level navigation tab (`FOCUS | WORLD | MARKET | LOG | USER`) where players can browse scenic postcards, preview native species silhouettes/discoveries, and click **`[SAIL HERE]`** to travel smoothly with a `0.55s` misty wipe — **never interrupting an active Pomodoro / Deep Work timer**.
- Sailing simultaneously transforms the **`180×90` Main Diorama** AND **all 3 Smart Notch edges** (Top Overhanging Biome Strip, Slim Left/Right Bookmark Tabs, and Full-Taskbar Bottom Promenade Mini-Dock).
- **Anti-P2W Monetization-Ready Architecture (Clash of Clans Scenery / Steam DLC Style):**
  - **Normalized Economy Parity (`1.0×`):** Every biome has unique native fish species, but identical weighted average coin value (`~24.24g` vs `24.23g` = `99.96%` parity) and universal crafting material drop rates. Future paid Steam Scenery DLC biomes provide rich new vibes, sprites, and local fish to collect — **never higher coin income**.
  - **Pluggable `BiomeAccess` Policy:** Switching any biome between `Starter`, `FreeOpen`, `Unlockable { min_boat_level, min_unique_fish, coin_cost }`, or `DlcEntitlement { steam_app_id }` is a 1-line edit in `BIOMES` (`src/core/biome.rs`). Currently `BambooMistGorge` uses `FreeOpen` so it is immediately playable for evaluation.
  - **Per-Biome Separated Fishpedia (`LOG`):** Players filter `LOG` by `[RIVER x/12]` or `[BAMBOO x/8]`, and `is_base_game: bool` ensures optional DLC biomes never block 100% base-game completion. Daily Orders and `+30%` Featured Fish pull strictly from unlocked/owned biomes.

---

## 2. Functional Behavior & Rules

### 2.1 Native Species Catalog & Exact `1.0×` Economy Parity
| Biome | Native Species | Shared Loot | Weighted Expected Coin Value (Day, 0% Luck) |
|---|---|---|---|
| **Cozy Riverbank** (`cozy_riverbank`) | 12 freshwater species (Carp, Sunfish, Perch, Bluegill, Catfish, Trout, Eel, Snakehead, Koi, Silver Arowana, Golden Carp, River Spirit Koi) | Message Bottle (`biome_id: "any"`) | `~24.24g` |
| **Bamboo Mist Gorge** (`bamboo_mist_gorge`) | **8 native gorge species**: Bamboo Minnow (Common), Jade Goby (Common), Mist Loach (Common), Emerald Perch (Uncommon), Gorge Crab (Uncommon), Bamboo Eel (Rare), Cloud Koi (Rare), Mist Dragonfish (Mythic) | Message Bottle (`biome_id: "any"`) | `~24.23g` (**±0.04% parity**) |

### 2.2 Sailing & Focus Preservation
- Clicking **`[SAIL HERE]`** in `WORLD`:
  - Updates `save.active_biome`, syncs `log_biome_filter` to the destination biome, triggers `biome_transition_timer = 0.55` (hard-alpha misty canyon wipe), and shows a localized toast (`Sailing to Bamboo Mist Gorge!` / `Berlayar ke Jurang Bambu Kabut!`).
  - **Preserves active Pomodoro / Deep Work `timer.running` and exact `remaining_secs`** without resetting or pausing focus.
- All user cosmetics (Rod Lv.1–5, Boat Lv.1–3, Hat, Custom Bobber, Dock Decor, Charms) travel seamlessly with the Angler onto the new lashed bamboo dock!

### 2.3 Weather & Ambient Mist Behavior
- `BambooMistGorge` sets `ambient_mist: true`, adding subtle low-lying canyon mist along the karst cliffs even during `Sunny` weather, denser bamboo groves with hanging vines, and extra drifting green bamboo leaves during `Breezy` weather.
- `CozyRain` boosts `fish_gorge_crab`, `fish_mist_loach`, and `fish_jade_goby`; `Misty` boosts `fish_cloud_koi`, `fish_mist_dragon`, and `fish_bamboo_eel`; `Glow Firefly` bait boosts `fish_bamboo_eel`, `fish_gorge_crab`, and `fish_mist_dragon`.

---

## 3. Architecture & Code Map

| File | Key Symbols & Changes |
|---|---|
| `src/core/biome.rs` | New module: `BiomeId`, `BiomeAccess` (`Starter`, `FreeOpen`, `Unlockable`, `DlcEntitlement`), `BiomeDef`, `BIOMES`, `is_unlocked`, `can_unlock`, `access_badge`, `default_biome_id`, `default_unlocked_biomes` |
| `src/core/config.rs` | `ItemDef.biome_id` (`#[serde(default)]`), `matches_biome`, `items_for_biome`, `fish_for_biome`, `fish_for_unlocked_biomes` |
| `data/game_config.json` | Marked `loot_bottle` as `"biome_id": "any"`; added 8 Bamboo Mist Gorge species with exact `1.0×` coin parity |
| `src/core/fishing.rs` | `effective_weights_biome`, `roll_catch_biome`, `FishingMachine::tick` accepts `active_biome_id: &str`; weather & firefly bonuses support Bamboo Mist Gorge species |
| `src/core/economy.rs` | `daily_featured_fish_id_for_biomes`, `generate_daily_orders_for_biomes` strictly scoped to unlocked/owned biomes |
| `src/core/state.rs` | `ActiveTab::World`, `SaveData.active_biome` & `unlocked_biomes` (`#[serde(default)]`), `world_selected_biome`, `log_biome_filter`, `biome_transition_timer`, `owned_dlc_app_ids`, `sail_to_biome`, `try_unlock_biome`, `set_log_biome_filter`, `log_items_for_filter` |
| `src/core/i18n.rs` | Added EN/ID strings: `tab_world`, `world_title`, `sail_btn`, `current_spot_lbl`, `native_fish_lbl`, `parity_note`, `locked_lbl` |
| `src/renderer/scene.rs` | Biome-aware Layers 1/2/3/5/7 (karst cliffs, limestone banks, dense bamboo groves + vines + canyon mist, lashed bamboo dock at `(ox+114, oy+38)` preserving decor/lantern anchors, `0.55s` hard-alpha sailing mist wipe) |
| `src/renderer/notch_ui.rs` | `BiomeNotchTheme::for_biome(biome, tod)` + `BiomeNotchTheme::bamboo_mist_gorge(tod)` wired across Top Overhanging Strip, Slim Left/Right Tabs, and Bottom Full-Taskbar Promenade |
| `src/renderer/ui.rs` | 5-tab header (`FOCUS | WORLD | MARKET | LOG | USER`), `render_tab_world` (Biome Postcards + Parity Note + Inspector + Native Catches row + Sail/Unlock CTA), per-biome filter pills in `render_tab_log`, active biome short tag in `render_companion_card` |
| `scripts/art_bamboo_gorge.py` | Procedural pixel-art generator for 13 new Bamboo Mist Gorge sprites + Icon `#10` World Compass (`ui_icons_12x12.png` → `132×12`) |

---

## 4. UI / Visual Design & Art Assets

### 13 New Pixel-Art Sprites (`93/93 PASSED, 0 ERRORS`)
- **8 Native Fish (`16×16`):** `fish_bamboo_minnow`, `fish_jade_goby`, `fish_mist_loach`, `fish_emerald_perch`, `fish_gorge_crab`, `fish_bamboo_eel`, `fish_cloud_koi`, `fish_mist_dragon`
- **5 Biome Scenery & Notch Sprites:** `scenery_bamboo_cliffs_180x44`, `scenery_bamboo_bg_180x90`, `scenery_bamboo_dock_64x48`, `scenery_mini_bamboo_16x22`, `prop_bamboo_mini_dock_54x16`
- **UI Icon `#10`:** World Compass added to `ui_icons_12x12.png` (now 11 frames, `132×12`)

### Live Rust Preview Renders (`--dump-preview`)
- `preview/rust_tab_world_2x.png` — `360×240` Expanded Dashboard on `WORLD` tab
- `preview/rust_bamboo_gorge_day_2x.png` — `180×90` Bamboo Mist Gorge Day diorama
- `preview/rust_bamboo_gorge_night_2x.png` — `180×90` Bamboo Mist Gorge Night + Misty diorama
- `preview/rust_bamboo_notch_2x.png` — Bamboo Mist Gorge Top Notch (Day/Night) & Full-Taskbar Bottom Promenade
- `preview/rust_tab_log_bamboo_2x.png` — `LOG` Fishpedia filtered to `[BAMBOO x/8]`

---

## 5. Persistence & Backward Compatibility

- `SaveData` adds `active_biome: String` (`#[serde(default = "crate::core::biome::default_biome_id")]`) and `unlocked_biomes: Vec<String>` (`#[serde(default = "crate::core::biome::default_unlocked_biomes")]`).
- Existing `save.json` files from Phase 1–4 automatically default to `"cozy_riverbank"` with all `Starter`/`FreeOpen` biomes accessible and zero data loss.

---

## 6. Automated Tests & QA Verification

Added 3 dedicated Phase 5 unit tests in `src/main.rs` (`31/31` total passing, `0` warnings):
1. `test_phase5_biome_economy_parity_and_native_isolation` — Asserts `bamboo_mist_gorge` weighted coin value is within `±2%` of `cozy_riverbank` and 2,000 rolls/biome strictly respect native species boundaries.
2. `test_phase5_sailing_preserves_focus_timer_and_pluggable_access` — Asserts `sail_to_biome` preserves active Pomodoro `timer.running` & `remaining_secs`, persists in `SaveData`, and verifies all 4 `BiomeAccess` policies (`Starter`, `FreeOpen`, `Unlockable`, `DlcEntitlement`).
3. `test_phase5_bamboo_gorge_world_tab_and_notch_hard_alpha` — Renders `WORLD` tab, `LOG` biome filter pills, Bamboo Mist Gorge Main Diorama (Day/Night/Mid-Wipe), and all 4 Smart Notch edges, asserting strict hard binary alpha (`0`/`255`) and clickable hit rects.

---

## 7. Known Limitations / Future Enhancements

- **Future Biomes (Pending User Evaluation of Bamboo Mist Gorge):** Adding Biome 3+ (*Autumn Maple Pond*, *Moonlit Lotus Lake*, or future Steam Scenery DLC packs) reuses the exact `BIOMES` + `BiomeAccess` + `BiomeNotchTheme` pipeline.
- **Steamworks Entitlement Wiring:** `owned_dlc_app_ids: Vec<u32>` on `GameState` is ready to be populated from Steamworks `BIsDlcInstalled(app_id)` when shipping on Steam.
- **Quests:** Explicitly scoped out of Phase 5 for a future session.
