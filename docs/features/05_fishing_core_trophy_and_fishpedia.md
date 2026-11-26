# 05 — Fishing Core, 12 Species, Trophy Grades & Fishpedia

- **Milestone:** Build 3 (Phase 3A)
- **Status:** Complete (`f0191cc`)
- **Primary Files:** `src/core/fishing.rs`, `src/core/economy.rs`, `src/core/state.rs`, `src/core/config.rs`, `data/game_config.json`, `src/renderer/scene.rs`, `src/renderer/ui.rs`, `scripts/art_fish_props.py`

---

## 1. Overview & User Value
Transforms Codock's passive idle fishing loop into a rich, rewarding, yet 100% stress-free freshwater angling experience. Players automatically hook 12 distinct freshwater fish species (plus cozy Message Bottles) tuned to the real time of day, chase personal weight records & `1★`–`3★` Trophy Grades, enjoy optional zero-penalty active interactions (**Quick-Hook `!`** and **Manual Break Cast**), and fill out a paginated **Fishpedia** collection journal.

---

## 2. Functional Behavior & Rules

### Fishing State Machine (`FishingMachine` / `FishingPhase`)
1. **`BreakCoffee`:** Angler rests on the boat sipping coffee when timer is paused, on Break, or suppressed by Meeting Stealth (rod rendered behind angler, frame `16..19`).
2. **`Casting` (`0.5s`):** Casts rod forward (frames `4..7`), then triggers `vfx_splash` (`0.4s`) and enters `Waiting`.
3. **`Waiting`:** Waits `wait_target_secs` computed via:
   - Base interval: `120.0s` normal (`8.0s` in `--fast-demo`)
   - Divided by `total_speed_mult = rod.speed_multiplier × boat.speed_multiplier × weather.speed_multiplier() × frenzy_speed`
   - Multiplied by `(1.0 - bait_speed_reduction).clamp(0.5, 1.0)`
   - Natural variance: `±15%` jitter (`0.85..=1.15`), clamped to minimum `1.8s`
4. **`Reeling` (`BITE_WINDOW_SECS = 2.2s`):** Bobber dips (`+2px`) with animated water-foam ripples, `vfx_alert` (`!`) pulses above the angler.
   - **Zero-Stress Guarantee:** Ignoring `!` still automatically lands the fish cleanly at `2.2s` with zero penalty.
   - **Optional Quick-Hook (`!`):** Clicking the bobber, angler, or `!` alert during the `2.2s` window (`GameState::trigger_quick_hook` → `FishingMachine::try_quick_hook`) immediately lands the catch with:
     - **+25% catch weight** (capped at `1.15 × max_weight_g` jumbo ceiling — higher Trophy chance!)
     - **+5 Coins** instant bonus
     - **20% chance** for **+1 Star Bait**
     - Extra `vfx_splash` (`0.45s`) + `external_sparkle_timer` (`1.8s`) + `stats.perfect_hooks` increment.
5. **`Caught` (`CAUGHT_CELEBRATION_SECS = 2.0s`):** Angler celebrates holding catch overhead with rarity sparkles, Trophy stars, and `NEW!` / `REC!` badges, then seamlessly recasts (or returns to `BreakCoffee` after a manual break cast).

### Optional Manual Break Cast
- While resting in `BreakCoffee` (and **not** in Meeting Stealth), clicking the calm river casting zone (`(ox+22, oy+54, 30×22)`) triggers `GameState::trigger_manual_cast`.
- Runs a quick relaxed single cast (`4.5s..7.0s` normal, `2.5s..4.0s` `--fast-demo`), lets the player click `!` for Quick-Hook, and returns to `BreakCoffee` right after celebrating.

### Complete 13-Entry Species & Loot Roster (`data/game_config.json`)
| ID | Name (EN / ID) | Rarity | Base Weight | Price | Weight (g) | Time / Luck Modifier |
|---|---|---|---:|---:|---|---|
| `fish_carp` | River Carp / Ikan Mas Sungai | Common | 24.0 | 10C | 280–780 | `none` |
| `fish_loach` | River Loach / Ikan Seluang | Common | 22.0 | 9C | 80–240 | `none` |
| `fish_catfish` | Whiskered Catfish / Ikan Lele Kumis | Common | 18.0 | 13C | 350–1150 | `night_15` (`×1.15` Night) |
| `fish_bluegill` | Sunlit Bluegill / Ikan Sepat Surya | Common | 16.0 | 14C | 160–460 | `day_15` (`×1.20` Day) |
| `fish_snakehead` | Moss Snakehead / Ikan Gabus Lumut | Common | 14.0 | 16C | 450–1450 | `morning_10` (`×1.10` Morning) |
| `fish_trout` | Morning Trout / Trout Pagi | Uncommon | 9.0 | 28C | 380–1100 | `morning_20` (`×1.25` Morning) |
| `fish_eel` | Lantern Eel / Belut Lentera | Uncommon | 8.0 | 32C | 400–1350 | `night_25` (`×1.35` Night) |
| `fish_koi` | Crimson Koi / Koi Merah | Uncommon | 7.5 | 38C | 520–1600 | `luck_boosted` (`×(1 + 2.0×luck)`) |
| `fish_arowana` | Silver Arowana / Arwana Perak | Rare | 4.0 | 85C | 900–2600 | `evening_25` (`×1.35` Evening) |
| `fish_turtle` | Jade River Turtle / Kura Giok | Rare | 3.5 | 95C | 750–2200 | `luck_boosted` (`×(1 + 2.0×luck)`) |
| `fish_golden_carp` | Golden Carp / Ikan Mas Emas | Rare | 2.5 | 125C | 650–2100 | `luck_strong` (`×(1 + 4.5×luck)`) |
| `fish_spirit_koi` | River Spirit Koi / Koi Roh Sungai | Mythic | 1.0 | 240C | 1100–3200 | `luck_strong` (`×(1 + 4.5×luck)`) |
| `loot_bottle` | Message Bottle / Botol Pesan | Bonus | 3.5 | 45C | 180–260 | `is_fish: false`; picks cozy EN/ID quote |

### Trophy Weight & Star Grades (`FishingMachine::compute_grade` & `economy::grade_multiplier`)
- Ratio `r = (weight_g - min_weight_g) / (max_weight_g - min_weight_g)`:
  - `r < 0.60` → **`1★`** (`1.0×` sell price)
  - `0.60 <= r < 0.85` → **`2★`** (`1.25×` sell price)
  - `r >= 0.85` → **`3★` Trophy** (`1.60×` sell price)
- Stacks multiplicatively on top of the **Daily Featured Fish `+30%`** bonus (`sell_price_with_grade`).
- When basket is full during focus, overflow auto-sells at **80% base price × grade multiplier** (`overflow_auto_sell_price_with_grade`) so no catch is ever lost.

### Paginated Fishpedia (Tab 3 — `LOG`)
- Displays all 13 entries across pages (`6` entries per page via `log_page_count()` / `cycle_log_page()`).
- Undiscovered species render via `Framebuffer::blit_sprite_silhouette` as dark plum silhouettes with `???`.
- Discovered species show full `16×16` pixel art, localized name, catch count (`caught_count`), personal weight record (`max_weight_g`), and best Trophy star grade (`best_grade`).

---

## 3. Architecture & Code Map
- `src/core/fishing.rs` — `FishingMachine`, `FishingPhase`, `CatchOutcome`, `compute_grade`, `effective_weights_ext`, `roll_catch_ext`, `try_quick_hook`, `trigger_manual_cast`.
- `src/core/economy.rs` — `daily_featured_fish_id` (FNV-1a deterministic hash), `grade_multiplier`, `sell_price_with_grade`, `overflow_auto_sell_price_with_grade`, `sell_one`, `sell_all`.
- `src/core/state.rs` — `CollectionEntry`, `BasketItem::effective_grade()`, `handle_catch`, `trigger_quick_hook`, `trigger_manual_cast`, `discovered_species_count`, `log_page_count`.
- `src/renderer/scene.rs` — Quick-Hook & Manual-Cast hitboxes, bite water ripples, `vfx_alert`, celebration toast (`NEW!` / `REC!` / `★`).
- `src/renderer/ui.rs` — Tab 3 (`LOG`) paginated Fishpedia grid & stats display.
- `scripts/art_fish_props.py` — Generates all 13 `16×16` species/loot sprites in strict `Cozy Riverbank 24`.

---

## 4. UI / Visual Design & Art Assets
- **Sprites (`16×16`):** `fish_carp`, `fish_loach`, `fish_catfish`, `fish_bluegill`, `fish_snakehead`, `fish_trout`, `fish_eel`, `fish_koi`, `fish_arowana`, `fish_turtle`, `fish_golden_carp`, `fish_spirit_koi`, `loot_bottle`.
- **VFX:** `vfx_alert` (`16×16`, 2f), `vfx_splash` (`16×16`, 4f), `vfx_sparkle` (`16×16`, 4f), `prop_bobber` (`8×8`, 2f).
- **Previews:** `preview/rust_tab3_log_2x.png`, `preview/rust_peek_day_2x.png`.

---

## 5. Persistence & Backward Compatibility
- `SaveData.collection: BTreeMap<String, CollectionEntry>` stores `caught_count`, `max_weight_g`, and `#[serde(default)] best_grade: u8`.
- `BasketItem` uses `#[serde(default)] pub grade: u8`; legacy saves with `grade == 0` gracefully normalize to `1` via `BasketItem::effective_grade()`.
- `PlayerStats` tracks `#[serde(default)] pub perfect_hooks: u32`.

---

## 6. Automated Tests & QA Verification
- `test_weighted_fishing_rng_and_luck_distribution`
- `test_daily_market_deterministic_and_30_percent_bonus`
- `test_trophy_grade_computation_and_sell_pricing`
- `test_optional_quick_hook_bonus_and_passive_autofish`
- `test_manual_break_cast_and_new_time_of_day_species_weights`

---

## 7. Known Limitations / Future Enhancements
- Future **Phase 4A (Bag Redesign)** will replace the 3-row basket text list with a visual `16×16` icon grid and add a **Lock/Favorite** toggle for prized `3★` Trophy catches.
- Future **Multiple Biomes** can introduce biome-specific species tables reusing the same `FishingMachine` architecture.
