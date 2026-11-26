# Feature 11 — Multi-Biome Foundation, Anti-P2W Economy Parity, `WORLD` Map Tab & Biome 2: Bamboo Mist Gorge

> **Milestone:** Phase 5 (5A Multi-Biome Foundation + 5B Bamboo Mist Gorge V4c Final)  
> **Status:** Complete & Verified (`31/31` unit tests pass, `106/106` sprites pass QA, 0 warnings)

---

## 1. Overview & User Value

Codock evolves from a single-spot companion into a **Multi-Biome Cozy World** while preserving 100% stress-free productivity and strict **Zero Pay-to-Win (0% P2W)** fairness:
- Adds **Biome 2: Bamboo Mist Gorge** (*Jurang Bambu Kabut*) right alongside the starter **Cozy Riverbank** (*Tepi Sungai Cozy*), featuring a completely distinct **6-layer multi-depth scenic composition**: open asymmetric Guilin karst valley sky, shaded bamboo thicket behind a 4-frame animated cliff waterfall, **silky smooth crystal-clear mountain spring water** (100% opaque to Windows while subtly revealing pale white-sand shallows, 5 smooth submerged stones, 5 tiny pale pebbles, feathered boat/lily-pad underwater shadows, and localized waterfall plunge foam), lush *rimbun* grass/ferns/reeds/wildflowers/lily pads, **organic non-boxy outer edges** (curved leaning young bamboo, overhanging left foliage, stepped mossy left boulders, organically rounded right headland — zero vertical box borders), and a **dockless mossy boulder plateau** with a cozy **Mossy Stone Toro pagoda lantern** glowing warmly at Night!
- Adds a dedicated **`WORLD` (`DUNIA`)** top-level navigation tab (`FOCUS | WORLD | MARKET | LOG | USER`) where players can browse scenic postcards, preview native species silhouettes/discoveries, and click **`[SAIL HERE]`** to travel smoothly with a `0.55s` misty wipe — **never interrupting an active Pomodoro / Deep Work timer**.
- Sailing simultaneously transforms the **`180×90` Main Diorama** AND **all 3 Smart Notch edges** (Top Overhanging Biome Strip, Slim Left/Right Bookmark Tabs, and Full-Taskbar Bottom Promenade natural mossy boulder Mini-Dock).
- **100% Reusable Modular Nature Asset Architecture:** Every new scenery prop (waterfall cliff, tall swaying bamboo stands, curved leaning bamboo, mossy rock headland/bank, ferns, lush grass undergrowth, lily pads, bamboo shoots, Stone Toro lantern) is built as a standalone reusable sprite sheet in `scripts/art_nature_modular.py` so future biomes can freely remix them.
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
- All user cosmetics (Rod Lv.1–5, Boat Lv.1–3, Hat, Custom Bobber, Dock Decor perched on the flat mossy boulder at `(130, 58)`, Charms) travel seamlessly with the Angler!

### 2.3 Weather, Multi-Plane Depth Mist, Crystal-Clear Water & Night Lighting
- `BambooMistGorge` sets `ambient_mist: true` and weaves **4 translucent depth-mist planes** organically between 6 serene depth layers:
  1. **Layer 1 + Mist Plane 1:** Asymmetric Guilin karst peaks + distant valley foothills (open sky center-right for celestials/clouds) veiled in `aerial_haze` and valley fog.
  2. **Layer 2 + Mist Plane 2:** Shaded deep bamboo thicket (`scenery_bamboo_grove_back`, tucked inward) + 4-frame animated cliff waterfall (`scenery_waterfall_cliff`) separated by mid-forest mist.
  3. **Layer 3 (Crystal-Clear Water & Organic Grove):** Tapered mossy shoreline bank (`scenery_bamboo_bg`), `render_crystal_clear_spring_water` (silky continuous depth gradient from pale white-sand shallows to deep emerald-teal, 5 smooth submerged stones, 5 pale pebbles, boat & lily-pad underwater shadows, localized waterfall plunge foam, and 5 gentle glassy surface glints), staggered tall bamboo (`scenery_bamboo_tall`), curved outer-edge leaning bamboo (`scenery_bamboo_leaning`), and dense *rimbun* undergrowth (`scenery_bush_lush`, `scenery_reeds`, `scenery_grass_undergrowth`, `scenery_fern_clump`, `scenery_bamboo_shoot`).
  4. **Layer 4 + Mist Plane 3:** Bobbing lily pads (`scenery_lily_pad`) floating above their feathered underwater shadow + low water-skimming mist wisps.
  5. **Layer 5–6 (Boat, Angler & Organic Dockless Foreground):** Boat (`+8` dx), Angler, Custom Hat, Rod, Bobber (`32, 66`) floating over the bright sandy shallows, overhanging left bush/ferns + stepped mossy boulders (`scenery_rock_bank_left`), organically rounded right boulder headland (`scenery_rock_headland`), Dock Decor (`130, 58`), **Mossy Stone Toro Lantern** (`prop_stone_toro` at `150, 49`), and grounded Si Kodock frog.
  6. **Serene Night Lighting + Mist Plane 4:** `render_bamboo_gorge_lighting` renders a cozy Night-only warm radial Stone Toro amber lantern glow & subtle golden water reflection (zero distracting god-rays or pollen noise), using `Framebuffer::blend_opaque_pixel` so window alpha stays strictly binary (`0`/`255`).
- `CozyRain` boosts `fish_gorge_crab`, `fish_mist_loach`, and `fish_jade_goby`; `Misty` boosts `fish_cloud_koi`, `fish_mist_dragon`, and `fish_bamboo_eel`; `Glow Firefly` bait boosts `fish_bamboo_eel`, `fish_gorge_crab`, and `fish_mist_dragon`.

---

## 3. Architecture & Code Map

| File | Key Symbols & Changes |
|---|---|
| `src/core/biome.rs` | `BiomeId`, `BiomeAccess` (`Starter`, `FreeOpen`, `Unlockable`, `DlcEntitlement`), `BiomeDef`, `BIOMES`, `is_unlocked`, `can_unlock`, `access_badge`, `default_biome_id`, `default_unlocked_biomes` |
| `src/core/config.rs` | `ItemDef.biome_id` (`#[serde(default)]`), `matches_biome`, `items_for_biome`, `fish_for_biome`, `fish_for_unlocked_biomes` |
| `data/game_config.json` | Marked `loot_bottle` as `"biome_id": "any"`; added 8 Bamboo Mist Gorge species with exact `1.0×` coin parity |
| `src/core/fishing.rs` | `effective_weights_biome`, `roll_catch_biome`, `FishingMachine::tick` accepts `active_biome_id: &str`; weather & firefly bonuses support Bamboo Mist Gorge species |
| `src/core/economy.rs` | `daily_featured_fish_id_for_biomes`, `generate_daily_orders_for_biomes` strictly scoped to unlocked/owned biomes |
| `src/core/state.rs` | `ActiveTab::World`, `SaveData.active_biome` & `unlocked_biomes` (`#[serde(default)]`), `world_selected_biome`, `log_biome_filter`, `biome_transition_timer`, `owned_dlc_app_ids`, `sail_to_biome`, `try_unlock_biome`, `set_log_biome_filter`, `log_items_for_filter` |
| `src/core/i18n.rs` | Added EN/ID strings: `tab_world`, `world_title`, `sail_btn`, `current_spot_lbl`, `native_fish_lbl`, `parity_note`, `locked_lbl` |
| `src/renderer/mod.rs` | `Framebuffer::blend_opaque_pixel` — blends crystal-clear water layers and Stone Toro lantern glow strictly onto `alpha == 255` diorama pixels, preserving hard binary window alpha |
| `src/renderer/scene.rs` | 6-layer multi-depth `BambooMistGorge` stack, 4-plane mist weaving, `render_crystal_clear_spring_water` (silky white-sand shallows, 5 submerged stones, boat/lily shadows, localized waterfall foam, 5 surface glints), organic curved edges (`scenery_bamboo_leaning`, overhanging left bush/boulders, rounded right headland), Night-only `render_bamboo_gorge_lighting`, `boat_dx`-aligned catch/bite VFX, `0.55s` sailing mist wipe |
| `src/renderer/notch_ui.rs` | `BiomeNotchTheme::for_biome(biome, tod)` + `BiomeNotchTheme::bamboo_mist_gorge(tod)` wired across Top Overhanging Strip, Slim Left/Right Tabs, and Bottom Full-Taskbar Promenade (natural mossy boulder mini-dock) |
| `src/renderer/ui.rs` | 5-tab header (`FOCUS | WORLD | MARKET | LOG | USER`), `render_tab_world` (Biome Postcards + Parity Note + Inspector + Native Catches row + Sail/Unlock CTA), per-biome filter pills in `render_tab_log`, active biome short tag in `render_companion_card` |
| `scripts/art_bamboo_gorge.py` | Procedural pixel-art generator for 8 native fish, open-valley Guilin karst cliffs (`180×44`), tapered mossy shoreline + curved pond silhouette (`180×90`), natural mossy boulder mini-dock (`54×16`), mini-bamboo emblem, and Icon `#10` World Compass |
| `scripts/art_nature_modular.py` | 13 reusable modular nature sprites (`scenery_waterfall_cliff`, `scenery_bamboo_grove_back`, `scenery_bamboo_tall`, `scenery_bamboo_leaning`, `scenery_bamboo_frame`, `scenery_jade_stream`, `scenery_rock_headland`, `scenery_rock_bank_left`, `scenery_fern_clump`, `scenery_grass_undergrowth`, `scenery_lily_pad`, `scenery_bamboo_shoot`, `prop_stone_toro`) |

---

## 4. UI / Visual Design & Art Assets

### 26 Phase 5 & Modular Nature Sprites (`106/106 PASSED, 0 ERRORS`)
- **8 Native Fish (`16×16`):** `fish_bamboo_minnow`, `fish_jade_goby`, `fish_mist_loach`, `fish_emerald_perch`, `fish_gorge_crab`, `fish_bamboo_eel`, `fish_cloud_koi`, `fish_mist_dragon`
- **5 Biome Base & Notch Sprites:** `scenery_bamboo_cliffs_180x44`, `scenery_bamboo_bg_180x90`, `scenery_bamboo_dock_64x48`, `scenery_mini_bamboo_16x22`, `prop_bamboo_mini_dock_54x16`
- **13 Reusable Modular Nature Assets (`scripts/art_nature_modular.py`):** `scenery_waterfall_cliff_44x38` (4f), `scenery_bamboo_grove_back_48x54`, `scenery_bamboo_tall_24x56` (4f), `scenery_bamboo_leaning_16x40` (2f), `scenery_bamboo_frame_16x78` (2f), `scenery_jade_stream_76x32` (4f), `scenery_rock_headland_68x40`, `scenery_rock_bank_left_28x18`, `scenery_fern_clump_16x12` (2f), `scenery_grass_undergrowth_24x12` (2f), `scenery_lily_pad_20x10` (2f), `scenery_bamboo_shoot_12x10`, `prop_stone_toro_16x22` (3f)
- **UI Icon `#10`:** World Compass added to `ui_icons_12x12.png` (now 11 frames, `132×12`)

### Live Rust Preview Renders (`--dump-preview`)
- `preview/rust_bamboo_gorge_day_2x.png` — `180×90` Bamboo Mist Gorge V4c Day Sunny (silky crystal-clear spring water + organic non-boxy edges)
- `preview/rust_bamboo_gorge_day_misty_2x.png` — `180×90` Bamboo Mist Gorge V4c Day Misty (4-plane depth mist weaving)
- `preview/rust_bamboo_gorge_evening_2x.png` — `180×90` Bamboo Mist Gorge V4c Evening (sunset between karst peaks + warm sandy shallows)
- `preview/rust_bamboo_gorge_night_2x.png` — `180×90` Bamboo Mist Gorge V4c Night Misty (moon, fireflies & cozy Stone Toro lantern glow)
- `preview/rust_tab_world_2x.png` — `360×240` Expanded Dashboard on `WORLD` tab
- `preview/rust_bamboo_notch_2x.png` — Bamboo Mist Gorge Top Notch (Day/Night) & Full-Taskbar Bottom Promenade (natural mossy boulder mini-dock)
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

- **Future Biomes:** Adding Biome 3+ (*Autumn Maple Pond*, *Moonlit Lotus Lake*, or future Steam Scenery DLC packs) reuses the exact `BIOMES` + `BiomeAccess` + `BiomeNotchTheme` + `scripts/art_nature_modular.py` asset library.
- **Steamworks Entitlement Wiring:** `owned_dlc_app_ids: Vec<u32>` on `GameState` is ready to be populated from Steamworks `BIsDlcInstalled(app_id)` when shipping on Steam.
- **Quests:** Explicitly scoped out of Phase 5 for a future session.
