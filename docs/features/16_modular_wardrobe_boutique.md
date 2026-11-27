# Feature 16 — Modular Paper-Doll Wardrobe, Skin/Hair Studio & Outfit Boutique

> **Status:** Complete & Verified  
> **Primary Modules:** `src/core/wardrobe.rs`, `src/renderer/wardrobe.rs`, `src/core/crafting.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/ui.rs`, `scripts/art_crafting.py`

---

## 1. Overview & User Value

Codock's Angler character now supports full **mix-and-match modular dressing** across **8 independent appearance slots** (`Hat`, `Shirt`, `Outer / Vest`, `Scarf`, `Pants`, `Boots`, plus free `Skin` tone and `Hair` color), rendered dynamically via a pure-Rust zero-allocation `32×32` Paper-Doll pixel-art compositor.

Built strictly around Codock's **Zero-Stress Cozy** ethos:
- **100% Pure Cosmetics (Zero Stats / Zero P2W):** Every garment, vest, coat, scarf, hat, boot, skin tone, and hair color carries **0 gameplay stats**, so players freely dress their Angler for style and mood without any stat-min-maxing pressure.
- **Live Everywhere:** Equipped outfits render identically across **all 3 biomes** in the `180×90` Main Diorama, on the **Bottom Taskbar Promenade**, inside the **`BAG -> GEAR` Paper-Doll Wardrobe Studio**, and during **live Try-On** in the **`SHOP -> OUTFIT` Boutique**.
- **Mixed Cozy Acquisition:** Free starter defaults (including all 5 Skin tones & 5 Hair colors), Coin purchases in `SHOP -> OUTFIT` (*Butik*), and Material crafting in `BAG -> CRAFT -> [STYLE]`.

---

## 2. Functional Behavior & Rules

### 8 Modular Appearance Slots (44 Total Items)
| Slot | Count | Starter (Free) | Shop (`SHOP -> OUTFIT`) | Craft (`BAG -> CRAFT`) | Notes |
|---|---:|---:|---:|---:|---|
| **Skin** (`Skin`) | 5 | 5 | 0 | 0 | `Warm Peach` (default), `Fair Cream`, `Sunlit Sand`, `Honey Bronze`, `Deep Cedar` |
| **Hair** (`Hair`) | 5 | 5 | 0 | 0 | `Chestnut Bark` (default), `Midnight Raven`, `Honey Blonde`, `Autumn Ginger`, `Silver Mist` |
| **Hat** (`Hat`) | 7 | 2 (`Bucket Hat`, `No Hat (Hair)`) | 2 (`River Cap`, `Sun Straw Hat`) | 3 (`Raincoat Hood`, `Bamboo Caping`, `Cozy Beanie`) | `No Hat (Hair)` reveals full custom-colored hair crown |
| **Shirt** (`Shirt`) | 6 | 1 (`Terracotta Tee`) | 4 (`Cream Linen`, `Sage Sweater`, `Sailor Stripes`, `Berry Pullover`) | 1 (`Night Flannel`) | Sleeves adapt to all 7 animated arm poses |
| **Outer** (`Outer`) | 6 | 2 (`Denim Overalls`, `No Outer`) | 2 (`Angler Vest`, `Cozy Cardigan`) | 2 (`Rain Slicker`, `Bamboo Haori`) | Layered cleanly over shirt torso & shoulders |
| **Scarf** (`Scarf`) | 5 | 2 (`Cozy Scarf`, `No Scarf`) | 2 (`Forest Scarf`, `Sun Bandana`) | 1 (`Pearl Ribbon`) | Fluttering neck scarf / bandana / ribbon |
| **Pants** (`Pants`) | 5 | 1 (`Cozy Denim`) | 3 (`Moss Cargo`, `Sand Khaki`, `Beach Shorts`) | 1 (`Night Slacks`) | `Beach Shorts` expose skin legs seamlessly |
| **Boots** (`Boots`) | 5 | 1 (`Leather Boots`) | 3 (`Rain Boots`, `Cream Kicks`, `Beach Sandals`) | 1 (`Swamp Wellies`) | `Beach Sandals` expose skin toes cleanly |

### Wardrobe Studio (`BAG -> GEAR`)
- **Left Stage:** Live `2×` animated Paper-Doll preview on a cozy wooden bench stage (`draw_paperdoll_stage`), with **`[POSE]`** (cycles `Idle`, `Cast`, `Reel`, `Catch`, `Break Coffee`) and **`[RND]` / `[ACAK]`** (randomizes unlocked outfit while keeping the player's chosen Skin & Hair untouched).
- **Right Panel:** Compact 2×5 pill selector (`HAT | SHIRT | OUTER | SCARF | PANTS` + `BOOTS | SKIN | HAIR | GEAR | SHOP>`), scrollable owned item list with crisp `16×16` garment icons & `[ON]` badge, and untruncated footer description.
- **`GEAR` Pill:** Keeps all Phase 4 utility/diorama gear (`Charm`, `Bobber`, `Dock Decor`) cleanly accessible in the same `BAG -> GEAR` view.
- **`SHOP>` Pill:** One-click shortcut straight into `SHOP -> OUTFIT`.

### Outfit Boutique (`SHOP -> OUTFIT` / *Butik*)
- **Left Live Try-On Stage:** Clicking any boutique item immediately previews it on the live `2×` Paper-Doll (overlaying onto the player's current outfit without modifying save state until purchased/equipped), labeled `TRY-ON` / `COBA`, with slot tag and `[POSE]` button.
- **Right Catalog:** 4 category filters (`ALL | HAT | TOP | BTM`), scrollable list of all 16 purchasable garments showing crisp icons, prices (`55C`–`145C`), and `[OWNED]`/`[ON]` status.
- **Action Bar:** Context-aware `[BUY XXC]` (deducts coins, unlocks, and auto-equips immediately with celebratory chime), `[WEAR]` (equips owned item), or `[EQUIPPED]` badge.

### Craftable Style Garments (`BAG -> CRAFT -> [STYLE]`)
- Added **6 new craftable garment recipes** alongside existing Hats/Bobbers/Decor in `src/core/crafting.rs`:
  - `rcp_outer_raincoat` (*Rain Slicker*), `rcp_outer_haori` (*Bamboo Haori*), `rcp_shirt_navy` (*Night Flannel*), `rcp_scarf_pearl` (*Pearl Ribbon*), `rcp_pants_slate` (*Night Slacks*), `rcp_boots_moss` (*Swamp Wellies*).
- Crafting unlocks the garment into `save.unlocked_gear` and immediately auto-equips it onto the Angler.

---

## 3. Architecture & Code Map

| File | Key Symbols / Changes |
|---|---|
| `src/core/wardrobe.rs` | `WardrobeSlot`, `OutfitFilter`, `WardrobeSource`, `WardrobeItemDef`, `AnglerAppearance` (`with_preview`), `WARDROBE_ITEMS` (44 items), lookup/filter helpers |
| `src/renderer/wardrobe.rs` | Stack-allocated (`[[u8; 4]; 1024]`, 0 heap allocs) `render_angler_paperdoll` supporting all 8 slots, 5 `FishingPhase` × 4 animation frames, 7 arm sleeve poses, bare-head hair crown, shorts/sandals skin exposure, 1px `Ink Plum` outline, coffee steam, `TimeOfDay` tinting, integer scaling (`1×`/`2×`/`3×`); plus `draw_wardrobe_icon` (`16×16` & `2×` crisp garment icons strictly in `Cozy Riverbank 24`) |
| `src/core/crafting.rs` | Added 6 craftable garment recipes (`rcp_outer_raincoat`, `rcp_outer_haori`, `rcp_shirt_navy`, `rcp_scarf_pearl`, `rcp_pants_slate`, `rcp_boots_moss`) under `CraftCategory::Style` |
| `src/core/state.rs` | `ShopSubView::Outfit`, `WardrobeTab`, 7 `#[serde(default)]` `SaveData` appearance fields, Wardrobe/Boutique UI state, `angler_appearance()`, `unlocked_wardrobe_for_slot()`, `unlocked_non_hat_gear_list()`, `wardrobe_owned_count()`, `buy_wardrobe_item()`, `randomize_wardrobe()`, `cycle_wardrobe_pose()`, unified gear unlock/equip routing |
| `src/renderer/scene.rs` | Replaced static angler spritesheet + `draw_angler_hat_overlay` with live `wardrobe::render_angler_paperdoll` across all 3 biomes |
| `src/renderer/notch_ui.rs` | Replaced Bottom Promenade static angler sprite with live `wardrobe::render_angler_paperdoll` |
| `src/renderer/ui.rs` | `draw_paperdoll_stage`, `render_bag_wardrobe_pane` (Wardrobe Studio), `render_shop_outfit_pane` (Boutique + Live Try-On), 3-tab `SHOP` (`STORE | OUTFIT | ORDERS`), crisp garment icons in `BAG -> CRAFT`, and all `UiAction` handlers |
| `src/core/i18n.rs` | Complete EN & ID localization strings for all wardrobe tabs, boutique filters, actions, and pose labels |
| `scripts/art_crafting.py` | Added `make_hat_cap` (`hat_cap_16x16.png`) & `make_hat_sunhat` (`hat_sunhat_16x16.png`) + manifest/verifier registration (`124/124`) |

---

## 4. UI / Visual Design & Art Assets

- **Strict `Cozy Riverbank 24` Compliance:** Both the Paper-Doll pixel compositor and procedural garment icons use **only** the 24 palette constants from `src/renderer/palette.rs`, with 1px `Ink Plum` (`#241F2B`) outlines and hard binary alpha (`0` or `255`).
- **2 New Verified PNG Sprites (`124/124 PASSED, 0 ERRORS`):**
  - `assets/sprites/gear/hat_cap_16x16.png` (*River Cap*)
  - `assets/sprites/gear/hat_sunhat_16x16.png` (*Sun Straw Hat*)
- **Headless 2× Preview Exports (`--dump-preview`):**
  - `preview/rust_wardrobe_studio_2x.png` (`BAG -> GEAR` Paper-Doll Studio)
  - `preview/rust_outfit_boutique_2x.png` (`SHOP -> OUTFIT` Boutique with Live Try-On)

---

## 5. Persistence & Backward Compatibility

Added 7 `#[serde(default)]` fields to `SaveData` in `src/core/state.rs`:
- `equipped_skin: String` (default `"skin_peach"`)
- `equipped_hair: String` (default `"hair_bark"`)
- `equipped_shirt: String` (default `"shirt_terracotta"`)
- `equipped_outer: String` (default `"outer_overalls"`)
- `equipped_scarf: String` (default `"scarf_terracotta"`)
- `equipped_pants: String` (default `"pants_denim"`)
- `equipped_boots: String` (default `"boots_cedar"`)
- Existing `equipped_hat: Option<String>` (default `"hat_straw"`) and `unlocked_gear: HashSet<String>` are reused seamlessly so all previously crafted hats (`hat_rainhood`, `hat_bamboo`, `hat_beanie`) carry over with zero migration needed.

---

## 6. Automated Tests & QA Verification

- **Asset QA Gate:** `python scripts/verify_assets.py` -> **`124/124 PASSED, 0 ERRORS`**.
- **Unit Test (`src/main.rs`):** `test_feature16_modular_wardrobe_boutique_craft_and_hard_alpha` verifies:
  - Default starter appearance & zero-stat cosmetic contract
  - Free Skin & Hair switching
  - Purchasing boutique outfits (coin deduction, unlock, auto-equip, duplicate buy protection)
  - Crafting new `Style` garment recipes (material deduction, unlock, auto-equip)
  - Randomize outfit (preserves Skin & Hair) and pose cycling
  - Strict hard binary alpha (`0` or `255`) across `BAG -> GEAR` Studio, `SHOP -> OUTFIT` Boutique, Main Diorama (`180×90`), and Bottom Taskbar Promenade
  - `SaveData` JSON backward compatibility (old saves missing new fields load defaults cleanly)
- **Full Suite:** `38/38 passed, 0 warnings`.
- **RAM / Performance Impact:** Paper-Doll compositor uses a `4 KB` stack buffer (`[[u8; 4]; 1024]`) with **0 heap allocations per frame** and `< 0.05 ms` render time.

---

## 7. Known Limitations / Future Enhancements

- Future seasonal or biome-themed outfit bundles (e.g., *Autumn Cardigan*, *Winter Beanie*) can be appended directly to `WARDROBE_CATALOG` and `render_angler_paperdoll` without any `SaveData` schema changes.
- Optional Outfit Presets (save/load 3 favorite full looks) can be added cleanly on top of `AnglerAppearance`.
