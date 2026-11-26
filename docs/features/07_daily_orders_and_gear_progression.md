# 07 — Daily Fishing Orders & Gear Progression (Baits, Rods, Boats, Baskets)

- **Milestone:** Build 3 (Phase 3B)
- **Status:** Complete (`905292c`)
- **Primary Files:** `src/core/economy.rs`, `src/core/config.rs`, `src/core/state.rs`, `data/game_config.json`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `scripts/art_rods.py`, `scripts/art_scenery.py`, `scripts/art_fish_props.py`

---

## 1. Overview & User Value
Gives players meaningful, cozy long-term goals to spend coins earned from focus sessions, tasks, and catches — without introducing punishing decay or grind. Every morning brings **3 fresh Daily Fishing Orders** rewarding coins and specialty baits, while the Market Shop offers **4 tactical Baits**, **5 visually distinct modular Rods**, **3 visually upgraded Boats**, and **3 Basket capacities**.

---

## 2. Functional Behavior & Rules

### Daily Fishing Orders (`Tab 2 → MARKET → [ORDERS]`)
- Generated deterministically per local date (`YYYY-MM-DD`) via FNV-1a hash (`economy::generate_daily_orders`), automatically rolling over at midnight (and on fresh launch if `save.daily_orders_date != today`).
- Every day provides **3 structured orders**:
  1. **`CatchSpecies` (`ord_sp_<date>`):** Catch `2×` of a deterministic Common/Uncommon species → Reward: **`40C` + `3× Moss Crumb`**.
  2. **`CatchTrophyOrRare` (`ord_tr_<date>`):** Catch `1×` Trophy (`2★+`) or `Rare`/`Mythic` fish → Reward: **`55C` + `2× Glow Firefly`**.
  3. **`CatchAnyOrHook` (`ord_ac_<date>`):** Alternates deterministically by day hash between `1× Quick-Hook (!)` or `3× Any Fish` → Reward: **`45C` + `1× Star Bait`**.
- Progress auto-increments inside `GameState::handle_catch` (`record_catch_for_daily_orders`); completed orders display a claimable indicator badge (`claimable_orders_count()`) on the `ORDERS` sub-tab and trigger sparkle celebration when claimed (`claim_daily_order`).
- **Anti-double-claim:** `DailyOrder.claimed` locks each order strictly once per day.

### 4 Tactical Baits (`Tab 2 → [SHOP]` 4-Bait Carousel)
Consumed `1` unit per catch while equipped (`handle_catch`); auto-unequips to `"none"` when count reaches `0`.

| Bait ID | Name | Pack Cost / Qty | Mechanics |
|---|---|---:|---|
| `bait_worm` | River Worm | `5C` / `5×` | `-10%` catch wait time |
| `bait_moss` | Moss Crumb | `12C` / `3×` | `-15%` catch wait time + **`+20%` fish weight bonus** (easier `2★`/`3★` Trophy!) |
| `bait_firefly` | Glow Firefly | `25C` / `2×` | **`+25%` Luck** + **`×1.45` species weight** for `fish_eel`, `fish_arowana`, and `fish_spirit_koi` at **any time of day** |
| `bait_star` | Star Bait | `30C` / `1×` | **`+35%` Luck** (also earned free from tasks, Quick-Hook, Daily Orders, and Calendar Focus Blocks) |

### Modular Rods Lv.1–5 (`data/game_config.json`)
Rendered as a **separate 20-frame sprite sheet** synchronized pixel-for-pixel with the rod-free Angler animations (`0..3` idle, `4..7` cast, `8..11` reel, `12..15` catch, `16..19` break behind angler).

| Lv | Sprite ID | Name (EN / ID) | Cost | Speed Mult | Base Luck |
|---:|---|---|---:|---:|---:|
| 1 | `rod_twig` | Twig Rod / Joran Ranting | `0C` | `1.00×` | `+0%` |
| 2 | `rod_wooden` | Wooden Rod / Joran Kayu | `100C` | `1.25×` | `+0%` |
| 3 | `rod_bamboo` | Bamboo Rod / Joran Bambu | `300C` | `1.55×` | `+10%` |
| 4 | `rod_cedar` | Master Cedar / Joran Cedar | `550C` | `1.80×` | `+18%` |
| 5 | `rod_spirit` | River Spirit / Joran Roh | `950C` | `2.10×` | `+28%` |

### Visual Boat Upgrades Lv.1–3 (`data/game_config.json`)
Visible live in the taskbar river diorama (`64×36`, 2-frame bobbing animation).

| Lv | Sprite ID | Name (EN / ID) | Cost | Speed Mult | Base Luck | Weight Bonus | Visual Perk |
|---:|---|---|---:|---:|---:|---:|---|
| 1 | `boat_starter_bob` | Starter Skiff / Perahu Awal | `0C` | `1.00×` | `+0%` | `+0%` | Classic cozy wooden rowboat |
| 2 | `boat_cedar_bob` | Cedar Skiff / Perahu Cedar | `350C` | `1.00×` | `+8%` | `+10%` | Reinforced warm cedar hull & trim |
| 3 | `boat_lantern_bob` | Lantern Sampan / Sampan Lentera | `750C` | `1.15×` | `+16%` | `+15%` | Ornate sampan with **glowing golden bow-lantern water reflection at Night** |

### Basket Capacity Upgrades Lv.1–3 (`data/game_config.json`)
| Lv | Name (EN / ID) | Cost | Capacity |
|---:|---|---:|---:|
| 1 | Starter Basket / Keranjang Awal | `0C` | `12` |
| 2 | Woven Basket / Keranjang Anyam | `80C` | `24` |
| 3 | Cedar Basket / Keranjang Cedar | `220C` | `48` |

---

## 3. Architecture & Code Map
- `data/game_config.json` — Canonical source of truth for all prices, quantities, speed multipliers, luck bonuses, weight bonuses, and bilingual names.
- `src/core/config.rs` — `RodUpgradeDef`, `BoatUpgradeDef`, `BasketUpgradeDef`, bait fields, and lookup helpers (`rod_for_level`, `next_rod`, `boat_for_level`, `next_boat`, `basket_for_level`, `next_basket`).
- `src/core/economy.rs` — `generate_daily_orders`, `record_catch_for_daily_orders`, `claim_daily_order`, `buy_worm_pack`, `buy_moss_pack`, `buy_firefly_pack`, `buy_star_bait`, `buy_next_rod`, `buy_next_boat`, `buy_next_basket`.
- `src/core/state.rs` — `DailyOrder`, `DailyOrderKind`, `MarketSubView` (`Shop` | `Orders`), `shop_bait_idx`, `cycle_shop_bait`, `claim_daily_order`, `total_base_luck`, `tick()` speed/weight stacking.
- `src/renderer/ui.rs` — Tab 2 (`MARKET`) dual sub-view (`[SHOP]` with 4-bait `<` `>` carousel + Rod/Boat/Basket upgrade cards; `[ORDERS]` with 3 progress/claim cards + claimable counter).
- `src/renderer/scene.rs` — Live rendering of `boat_level` (including Night bow-lantern reflection for Lv.3) and `rod_level`.

---

## 4. UI / Visual Design & Art Assets
- **Rods (`32×32`, 20f each):** `rod_twig`, `rod_wooden`, `rod_bamboo`, `rod_cedar`, `rod_spirit` (`scripts/art_rods.py`).
- **Boats (`64×36`, 2f each):** `boat_starter_bob`, `boat_cedar_bob`, `boat_lantern_bob` (`scripts/art_scenery.py`).
- **Baits (`16×16`, 1f each):** `bait_worm`, `bait_moss`, `bait_firefly`, `bait_star` (`scripts/art_fish_props.py`).
- **Previews:** `preview/rust_tab2_market_2x.png`, `preview/rust_tab2_orders_2x.png`.

---

## 5. Persistence & Backward Compatibility
- `SaveData` additions all use `#[serde(default)]`:
  - `boat_level: u8` (default `1`, clamped `1..=3` on load)
  - `daily_orders_date: String`
  - `daily_orders: Vec<DailyOrder>`
- `bait_counts: BTreeMap<String, u32>` seamlessly accommodates `bait_moss` and `bait_firefly` alongside legacy `bait_worm` and `bait_star`.

---

## 6. Automated Tests & QA Verification
- `test_daily_orders_and_new_baits_rods_boats_progression`
- `test_json_save_load_roundtrip`

---

## 7. Known Limitations / Future Enhancements
- Future **Phase 4B (Cozy Crafting / Tackle Bench)** will allow crafting specialty baits and passive charms from bonus resource drops as an alternative to coin-only upgrades.
- Future **Phase 4C (Custom Items)** will extend the modular gear rendering pipeline to custom bobbers, angler hats, and pier decor props.
