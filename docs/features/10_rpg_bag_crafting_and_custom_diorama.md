# Feature 10 — RPG Visual Grid Bag, Cozy Tackle Bench Crafting & Live Custom Diorama (Phase 4A + 4B + 4C)

> **Milestone:** Phase 4 (4A + 4B + 4C)  
> **Status:** Complete (28/28 unit tests passing, 80/80 sprites passing strict QA, 0 compiler warnings)  
> **Primary Modules:** `src/core/crafting.rs`, `src/core/state.rs`, `src/core/economy.rs`, `src/core/i18n.rs`, `src/renderer/mod.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `scripts/art_crafting.py`

---

## 1. Overview & User Value

Phase 4 elevates Codock's progression and personal expression without breaking its zero-stress, cozy productivity philosophy:
1. **Phase 4A — RPG Visual Grid Bag + Trophy Lock:** Replaces the cramped 3-row basket text list with a full-width 4-sub-tab Market layout (`[BAG]` | `[CRAFT]` | `[SHOP]` | `[ORDERS]`). Inside `[BAG]`, players browse a classic `6×3` (`18` slots/page) RPG pixel-art icon grid filtered by `[FISH]`, `[MATS]`, and `[GEAR]`, inspect any item in a crisp **2× zoomed sprite showcase**, and protect prized `3★` / Mythic catches with a golden padlock (`[LOCK]`/`[UNLK]`) so `SELL 1` and `SELL ALL` never sell them by mistake.
2. **Phase 4B — Cozy Crafting ("Tackle Bench"):** Introduces 5 passive, additive crafting materials (*Driftwood*, *River Moss*, *Glow Pebble*, *River Pearl*, *Golden Scale*) gathered naturally as bonus drops alongside fish catches, completed focus sessions, and claimed Daily Orders (**never replacing a fish catch**). Players craft coin-saving specialty baits, permanent passive **Charms**, and live diorama **Style** cosmetics in one click.
3. **Phase 4C — Live Custom Diorama Cosmetics:** Crafted **Angler Hats**, **Custom Bobbers**, and **Animated Dock Decor** props render live with `~0 MB` RAM overhead in **both** the `180×90` Main Diorama (`scene.rs`) and the Bottom Full-Taskbar Promenade (`notch_ui.rs`).

---

## 2. Functional Behavior & Rules

### 2.1 RPG Visual Grid Bag & Trophy Lock (Phase 4A)
- **4 Full-Width Market Sub-Tabs (`y=28..39`):** `[BAG (N)]`, `[CRAFT *]` (lights up amber with `*` whenever any recipe is craftable), `[SHOP]` (spacious 2-column layout showing all 4 baits stacked + Rod/Boat/Basket upgrades), and `[ORDERS (N)]` (full-width 3-card Daily Fishing Orders).
- **6×3 RPG Grid (`18` slots/page, `27×26` px per slot):**
  - `[FISH]` shows every catch in `save.basket` with corner badges: `5×6` golden padlock (top-left if `locked`), amber border + top-right Hot Fish square if today's `+30%` featured species, and `1`–`3` star pips (bottom-left). Auto-paginates (`< 1/N >`) when basket exceeds 18 items (up to 48 with Lv.3 Basket).
  - `[MATS]` displays all 5 crafting materials (silhouetted when `x0`, full color with `xN` count when owned) + source hints and a direct `[USE IN CRAFT ->]` button.
  - `[GEAR]` displays all unlocked Charms, Hats, Bobbers, and Dock Decor with category color pips (`AMBER_GOLD` Charm, `DENIM_COZY` Hat, `TERRACOTTA` Bobber, `PINE_BASE` Decor) and a green `E` badge on equipped items.
- **Trophy Lock Protection:**
  - `BasketItem::locked: bool` (`#[serde(default)]`, defaults to `false`).
  - `economy::sell_one` refuses to sell a locked slot and displays `"Fish is LOCKED! Unlock first."`.
  - `economy::sell_all` sells only unlocked items, preserves all locked fish intact, and displays `"Sold X (+YC), kept Z locked!"`.
  - Inspector Card dynamically displays `SELL ALL (unlocked_count) +totalC` or `ALL FISH LOCKED`.

### 2.2 Passive Materials & Tackle Bench Crafting (Phase 4B)
- **5 Additive Crafting Materials (`crafting::MATERIALS`):**
  1. `mat_driftwood` (*Driftwood / Kayu Apung*) — common drop while fishing & focusing.
  2. `mat_river_moss` (*River Moss / Lumut Sungai*) — boosted in `Breezy` & `CozyRain`.
  3. `mat_glow_pebble` (*Glow Pebble / Batu Pijar*) — boosted at `Evening`, `Night`, and `Misty`.
  4. `mat_river_pearl` (*River Pearl / Mutiara Air*) — boosted on `2★–3★` catches & guaranteed `+1` on every claimed Daily Order.
  5. `mat_golden_scale` (*Golden Scale / Sisik Emas*) — rare drop on `Rare`/`Mythic` catches, `3★` trophies, and `River Frenzy`.
- **Zero-Stress Drop Sources:**
  - Fish catch bonus roll (`roll_catch_material_drop`): `44%` base (`58%` on `2★`, `72%` on `3★`/Rare/Mythic/Frenzy) — strictly additive, never replaces fish.
  - Focus session completion (`roll_focus_material_drop`): guaranteed `+2` Driftwood/Moss/Pebble or `+1` Pearl alongside focus coins.
  - Claiming any Daily Fishing Order: guaranteed `+1` River Pearl alongside coins & bait.
- **15 One-Click Recipes (`crafting::CRAFT_RECIPES`):**
  - **`[BAIT]` (Repeatable, 3 recipes):** *Moss Crumb x3*, *Firefly Bait x2*, *Star Bait x1*.
  - **`[CHARM]` (Permanent passive trinkets, 1 active slot, 3 recipes):**
    - `charm_frog_bell` (*Frog Bell*): Si Kodock visits `+35%` faster & Frog Blessing lasts `4x` catches (up from `3x`).
    - `charm_raindrop` (*Raindrop Charm*): `+12%` Luck & `1.15×` catch speed during `CozyRain` / `Misty`.
    - `charm_golden_lure` (*Golden Lure*): `+10%` weight bonus on every catch (higher `2★`/`3★` rate).
  - **`[STYLE]` (Permanent live diorama cosmetics, 9 recipes):** 3 craftable Hats + 3 Custom Bobbers + 3 Dock Decor props.
- Crafting a permanent Charm or Style item automatically unlocks and equips it (`auto-equip`) and triggers a celebratory sparkle (`external_sparkle_timer = 1.6`).

### 2.3 Live Custom Diorama Cosmetics (Phase 4C)
- **4 Angler Hats (`hat_straw` default + 3 craftable):** `hat_rainhood` (*Raincoat Hood*), `hat_bamboo` (*Bamboo Caping*), `hat_beanie` (*Cozy Beanie*). Drawn via `scene::draw_angler_hat_overlay` synchronized frame-by-frame with all 5 Angler animations (`Waiting`, `BreakCoffee`, `Casting`, `Reeling`, `Caught`) while keeping eyes uncovered.
- **4 Custom Bobbers (`bobber_classic` default + 3 craftable `12×12` 2f):** `bobber_duck` (*Wooden Duck*), `bobber_lotus` (*Lotus Float*), `bobber_lantern` (*Lantern Float* — renders full-bright un-tinted glow + shimmering water reflection during `Evening` & `Night`!).
- **3 Animated Dock Decor Props (`16×16` 2f, toggleable `none`):** `decor_coffee` (*Hot Coffee Mug* with rising steam), `decor_bonsai` (*Mini Bonsai* swaying in wind), `decor_windchime` (*Wind Chime* fluttering in breeze). Anchored flush on pier planks at `(ox + 131, oy + 43)` in Main Diorama and `(deck_x + 1, deck_y - 12)` in Bottom Promenade.

---

## 3. Architecture & Code Map

| File | Role |
|---|---|
| `scripts/art_crafting.py` | Procedural pixel-art generator for all **18 new Phase 4 sprites** (`Cozy Riverbank 24`, zero `#000000`, hard binary alpha) |
| `scripts/generate_assets.py` & `scripts/verify_assets.py` | Updated asset pipeline & strict QA validator (**80/80 PASSED, 0 ERRORS**) |
| `assets/assets_manifest.json` | Manifest entries for all 18 new Phase 4 sprites under `assets/sprites/items/` and `assets/sprites/props/` |
| `src/core/crafting.rs` | `MaterialDef`, `GearCategory`, `GearItemDef`, `CraftCategory`, `CraftOutput`, `CraftRecipeDef`, `MATERIALS` (5), `GEAR_ITEMS` (14), `CRAFT_RECIPES` (15), `roll_catch_material_drop`, `roll_focus_material_drop` |
| `src/core/state.rs` | `MarketSubView::{Bag, Craft, Shop, Orders}`, `BagFilter::{Fish, Mats, Gear}`, `BasketItem::locked`, `SaveData` Phase 4 fields, charm passive hooks, material drop triggers, `craft_recipe`, `equip_or_toggle_gear`, `toggle_lock_selected_fish` |
| `src/core/economy.rs` | Lock-aware `sell_one` and `sell_all` |
| `src/core/i18n.rs` | Full EN/ID localization for Bag, Craft, Lock/Unlock, Equip/Remove, and Materials |
| `src/renderer/mod.rs` | `Framebuffer::blit_sprite_2x` for crisp integer 2× Inspector & Workbench sprite previews |
| `src/renderer/scene.rs` | `draw_angler_hat_overlay`, `draw_equipped_bobber`, `draw_equipped_dock_decor` + Main Diorama integration |
| `src/renderer/notch_ui.rs` | Bottom Full-Taskbar Promenade live integration of Hat, Custom Bobber, and Dock Decor |
| `src/renderer/ui.rs` | 4-sub-tab Market UI (`render_market_bag_pane`, `render_market_craft_pane`, full-width `render_market_shop_pane` & `render_market_orders_pane`), Companion Card active charm display, and 10 new `UiAction` handlers |
| `src/main.rs` | Phase 4 live Rust preview exports (`rust_tab_bag_2x.png`, `rust_tab_bag_gear_2x.png`, `rust_tab_craft_2x.png`, `rust_custom_diorama_2x.png`) + 3 new automated unit tests |

---

## 4. UI / Visual Design & Preview Artifacts

All 18 new sprites strictly follow `Cozy Riverbank 24`, 1px `Ink Plum` (`#241F2B`) outlines, and binary alpha (`0`/`255`). Verified via headless `--dump-preview` live Rust captures:
- `preview/rust_tab_bag_2x.png` — RPG `6×3` Fish Grid with golden padlock badges, Hot Fish amber borders, 2× zoomed River Spirit Koi inspector, and lock-safe `SELL ALL`.
- `preview/rust_tab_bag_gear_2x.png` — RPG Gear inventory with `E` equipped badges, category color pips, and 2× Bamboo Caping showcase.
- `preview/rust_tab_craft_2x.png` — Tackle Bench `[STYLE]` Workbench with 3-line wrapped descriptions, color-coded ingredient counts, and `[CRAFT]` CTA.
- `preview/rust_custom_diorama_2x.png` — Evening `180×90` diorama wearing **Bamboo Caping** + glowing **Lantern Float** + steaming **Hot Coffee Mug** resting flush on the dock.
- `preview/rust_tab_market_2x.png` & `preview/rust_tab_orders_2x.png` — Full-width spacious Shop (all 4 baits visible simultaneously) and Daily Fishing Orders (`+1 Pearl` bonus).
- `preview/rust_notch_states_2x.png` — Bottom Promenade showing custom Bamboo Caping, glowing Lantern Float, and Coffee Mug live on the taskbar.

---

## 5. Persistence & Backward Compatibility

All new persisted fields in `SaveData` and `BasketItem` use `#[serde(default = ...)]` so legacy `save.json` files and Google Drive cloud saves load cleanly with zero data loss:
- `BasketItem::locked` (`#[serde(default)]` → `false`)
- `SaveData::materials: HashMap<String, u32>` (`#[serde(default)]`)
- `SaveData::unlocked_gear: Vec<String>` (`#[serde(default = "default_unlocked_gear")]` → `["hat_straw", "bobber_classic"]`)
- `SaveData::equipped_charm: String` (`"none"`)
- `SaveData::equipped_hat: String` (`"hat_straw"`)
- `SaveData::equipped_bobber: String` (`"bobber_classic"`)
- `SaveData::equipped_decor: String` (`"none"`)

---

## 6. Automated Tests & QA Verification

- **Asset Pipeline QA:** `python scripts/generate_assets.py` + `python scripts/verify_assets.py` → **80/80 PASSED, 0 ERRORS**.
- **Rust Unit Tests (`cargo test`):** **28/28 passed, 0 failed, 0 compiler warnings** (`0.23s`), including:
  - `test_asset_manifest_and_hard_alpha_hit_test` (asserts all 80 sprites load with 0 fallbacks)
  - `test_phase4_trophy_lock_protects_sell_one_and_sell_all` (verifies `sell_one` block, `sell_all` selective preservation, lock toggle, and legacy JSON deserialization)
  - `test_phase4_tackle_bench_crafting_auto_equip_and_charms` (verifies bait crafting, Frog Bell `4x` blessing, Raindrop Charm `+12%` rain luck, Style auto-equip & decor toggle)
  - `test_phase4_custom_diorama_and_rpg_ui_preserve_hard_alpha` (verifies 100% hard binary window alpha across Main Diorama, Bottom Promenade, Bag Fish/Mats/Gear, Craft Bait/Charm/Style, Shop, and Orders)

---

## 7. Known Limitations / Future Enhancements

- **Multi-Biome Cosmetics Synergy:** Future biomes (Bamboo Mist Gorge, Autumn Maple Pond, Moonlit Lotus Lake) can each introduce 1–2 biome-exclusive crafting materials and themed Hats/Dock Decor directly into `crafting.rs`.
- **Dock Decor Dual Slot:** Currently 1 active Dock Decor slot is supported; expanding to 2 pier slots (`left_decor` + `right_decor`) is trivial once more props are added.
