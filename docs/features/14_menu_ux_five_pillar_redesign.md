# Feature 14 — Menu UX Overhaul & 5-Pillar Re-Categorization (`360×240` Expanded Dashboard)

> **Milestone:** UX Architecture Overhaul  
> **Status:** Complete, Verified (`36/36` unit tests, `122/122` assets, 0 warnings)  
> **Primary Modules:** `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/ui.rs`, `src/renderer/account_ui.rs`, `src/main.rs`

---

## 1. Overview & User Value

As Codock grew across 6 phases (Focus, Multi-Biome World, RPG Grid Bag, Crafting, Shop, Daily Orders, Fishpedia, Google Sync, and Procedural Cozy Audio), the legacy Expanded `360×240` dashboard accumulated three structural friction points:
1. **3-Level Nested Navigation:** Reaching Fish/Materials/Gear required `MARKET -> BAG -> FISH/MATS/GEAR`.
2. **Mismatched Categories:** `LOG` mixed Fishpedia, Career Stats, Display/Window Settings, and Cozy Audio controls in a cramped split-pane that truncated fish names; `USER` was separate from Settings.
3. **Duplicated Chrome & Hidden Audio Controls:** The Focus timer clock rendered twice (top row + bottom-left Companion Card), and toggling Cozy Audio in Expanded mode required hunting inside `LOG`.

Feature 14 redesigns the Expanded `360×240` navigation into **5 crystal-clear cozy pillars** (`FOCUS | WORLD | BAG | SHOP | SETUP`) with **max 2 navigation levels**, a **1-click Top-Bar Quick-Mute Speaker**, a **full-width `2×3` Fishpedia** inside `WORLD`, and a unified **2-column `SETUP` (`GENERAL` + `ACCOUNT`)** featuring a dedicated **Cozy Audio Studio** panel.

---

## 2. Functional Behavior & Rules

### 2.1 Top Navigation Bar (`y = 6..23`)
| Element | Position | Behavior & Live Indicators |
|---|---|---|
| **`FOCUS`** | `x=8..57` | Timer modes (`POMO` / `DEEP` / `FREE`), `START/PAUSE`, `RESET`, Session Summary Pill (`Sess:N  Xm`), and `TASKS \| AGENDA` sub-views. |
| **`WORLD`** | `x=60..109` | Exploration pillar with `SPOTS` (3-biome map + quick `[DEX >]`) and `FISHPEDIA` (`2×3` full-width cards + Career Stats strip). |
| **`BAG`** | `x=112..153` | Inventory & crafting pillar. Shows a **4×4 amber indicator dot** when any recipe is craftable or the basket is full. |
| **`SHOP`** | `x=156..201` | Commerce pillar (`STORE \| ORDERS`). Shows a **4×4 amber indicator dot** when any Daily Order is claimable. |
| **`SETUP`** | `x=204..255` | Unified settings & account pillar (`GENERAL \| ACCOUNT`). Shows a **4×4 live Google Sync LED** (green synced, amber syncing, terracotta offline/error) when connected. |
| **Coin Badge** | `x=259..315` | Live gold coin icon + balance. |
| **Quick-Mute Speaker** | `x=318..333` | **1-click master audio toggle** right in Expanded top bar (`ui_audio_on` on sage green, `ui_audio_off` on muted stone; shows terracotta when paused by Meeting Stealth). |
| **Minimize (`-`)** | `x=336..351` | Collapses back to Peek/Notch mode. |

### 2.2 Pillar-by-Pillar Re-Categorization (Max 2 Levels)
1. **`FOCUS` (`ActiveTab::FocusTasks`):**
   - Removed duplicate `MM:SS` clock from Row 1 (timer lives exclusively in the bottom-left Companion Card).
   - Replaced the right slot with a centered **Session Summary Pill** (`Sess:9  325m`).
   - Centered empty-task state inside a warm bordered card (`All clear! Relax & fish.` / `Add a task below to earn +1 Star Bait & +5C`).
   - Tightened Agenda row spacing dynamically using `font::measure_text` so event titles sit neatly beside `TDY HH:MM`.
2. **`WORLD` (`ActiveTab::World` -> `WorldSubView::{Spots, Fishpedia}`):**
   - **`SPOTS`:** 3-biome selector postcards + clickable bottom footer (`Dex: X/Y | 3 Spots >`) + right biome inspector with native catches icons and `[DEX >]` shortcut (clicking any fish icon or `[DEX >]` jumps straight to that biome in `FISHPEDIA`).
   - **`FISHPEDIA`:** Full-width `2×3` cards (`167×21` px each) eliminating fish name truncation (`Message Bottle`, `Coral Clownfish`, `Reef Blue Tang`, `Sun Butterflyfish`, `Luminous Squid`), right-aligned star grades (`*`/`**`/`***`) & `xN  Wg` records, plus a full-width bottom Career Stats strip (`Focus`, `Sess`, `Hooks`, `Frogs`).
3. **`BAG` (`ActiveTab::Bag` -> `BagSubView::{Fish, Mats, Gear, Craft}`):**
   - Flattened 3-level `MARKET -> BAG -> FISH/MATS/GEAR` into a single 2-level sub-tab row: `FISH (N) | MATS | GEAR (x/14) | CRAFT *`.
   - `CRAFT` highlights in amber when any recipe is ready.
   - Clean `Catch Bag (N/Cap)` / `Materials (xN total)` / `Angler Gear (x/14)` header above the `6×3` RPG grid, and untruncated `HOT +30%: <Fish>` banner.
4. **`SHOP` (`ActiveTab::Shop` -> `ShopSubView::{Store, Orders}`):**
   - Dedicated `STORE` (4 baits + Rod/Boat/Basket upgrades) and `ORDERS (N)` (highlights amber when claimable), plus a right-aligned `Rod X | Boat Y` quick summary pill.
5. **`SETUP` (`ActiveTab::Setup` -> `SetupSubView::{General, Account}`):**
   - **`GENERAL`:** Clean 2-column layout:
     - Left **`DISPLAY & WINDOW`:** `Scale (1x/2x/3x)`, `Time`, `Weather`, `On Top`, human-readable `Notch` (`FLOATING`, `AUTO BOT`, `PIN TOP`, etc. — no cryptic `PIN FLT`).
     - Right **`COZY AUDIO` Studio:** `Sound (ON/OFF/STEALTH)`, 4-segment visual level meters for `Ambient` and `Effects` (25% steps), live soundscape readout (`Now: RIVER | SUN`), and `[TEST CHIME]` button that triggers a cozy 3★ catch chime preview!
   - **`ACCOUNT`:** Full Google Sync profile card (`Connected` or `Guest`) fitted cleanly inside `y = 42..140` under the `GENERAL | ACCOUNT` sub-tab bar with live sync LED and status badge (`GOOGLE SYNCED` / `LOCAL MODE`).

### 2.3 Polished Companion Card (`y = 152..239`, bottom-left)
- Cleaner equipment line: `Rod X | Boat Y | +Z%` (replaces dense `R4 B2 | L+41%`).
- Clickable **Bait status row** (`Bait: Firefly(2) | Frog 3x`) jumps straight to `SHOP -> STORE` for quick bait swapping/refills.

---

## 3. Architecture & Code Map

| File | Key Symbols / Changes |
|---|---|
| `src/core/state.rs` | Replaced `ActiveTab` with `{ FocusTasks, World, Bag, Shop, Setup }`; added `WorldSubView`, `BagSubView`, `ShopSubView`, `SetupSubView`; added `discovered_fish_species_count()` and `total_fish_species_count()`. |
| `src/core/i18n.rs` | Added EN/ID labels for 5-pillar top tabs (`tab_bag`, `tab_shop`, `tab_setup`), `WORLD` sub-tabs (`world_spots_lbl`, `world_fishpedia_lbl`, `view_dex_btn`), `SHOP` (`store_tab_lbl`), `SETUP` (`setup_general_lbl`, `setup_account_lbl`, `display_section_lbl`, `audio_section_lbl`, `test_chime_btn`, `empty_tasks_sub`), and shortened `hot_prefix` (`HOT +30%:`). |
| `src/renderer/ui.rs` | Added `UiAction::{SetWorldSubView, OpenBiomeDex, SetBagSubView, SetShopSubView, SetSetupSubView, TestAudioChime}`; implemented 5-pillar top bar with pixel icons/dots/speaker in `render_expanded`, `render_tab_world`, `render_world_spots_pane`, `render_world_fishpedia_pane`, `render_tab_focus`, `render_tab_bag`, `render_tab_shop`, `render_tab_setup`, `render_setup_general_pane`, `draw_audio_level_meter`, and polished `render_companion_card`. |
| `src/renderer/account_ui.rs` | Shifted `render_tab_profile` (connected & guest layouts) into `y = 42..140` to align beneath the `SETUP` sub-tab bar. |
| `src/main.rs` | Updated `dump_rust_ui_previews` (added `preview/rust_tab_setup_general_2x.png`) and added `test_feature14_five_pillar_navigation_and_hard_alpha`. |

---

## 4. UI / Visual Design & Preview Gallery

All preview PNGs regenerated at 2× integer nearest-neighbor scale (`720×480` px) with strict `Cozy Riverbank 24` palette compliance and hard binary alpha:
- `preview/rust_tab_focus_2x.png` — Clean Focus tab (no duplicate clock, session pill, bordered empty-task card)
- `preview/rust_tab_agenda_2x.png` — Agenda tab with tightened `TDY HH:MM` dynamic gap
- `preview/rust_tab_world_coral_2x.png` — `WORLD -> SPOTS` with `[DEX >]` and `Dex: X/Y | 3 Spots >`
- `preview/rust_tab_log_2x.png` — `WORLD -> FISHPEDIA` full-width `2×3` cards + Career Stats bar
- `preview/rust_tab_bag_2x.png` / `rust_tab_bag_gear_2x.png` / `rust_tab_craft_2x.png` — Flat 2-level `BAG` (`FISH | MATS | GEAR | CRAFT`)
- `preview/rust_tab_market_2x.png` / `rust_tab_orders_2x.png` — Dedicated `SHOP` (`STORE | ORDERS`)
- `preview/rust_tab_setup_general_2x.png` — `SETUP -> GENERAL` 2-col Display & Window + Cozy Audio Studio
- `preview/rust_tab_profile_connected_2x.png` / `rust_tab_profile_guest_2x.png` — `SETUP -> ACCOUNT` connected & guest views

---

## 5. Persistence & Backward Compatibility

- **100% Save Compatible:** All new tab/sub-view enums (`ActiveTab`, `WorldSubView`, `BagSubView`, `ShopSubView`, `SetupSubView`) are runtime UI session state only — `SaveData` and `SettingsData` JSON schemas are completely unchanged.
- **Zero New Assets / Zero New Crates:** Reuses existing `ui_audio_on`, `ui_audio_off`, `ui_tab_focus`, `ui_tab_world`, `ui_tab_bag`, `ui_tab_coin`, and `ui_tab_gear` sprites (`122/122` assets).

---

## 6. Automated Tests & QA Verification

- **`test_feature14_five_pillar_navigation_and_hard_alpha`** (`src/main.rs`):
  - Verifies clicking `WORLD -> OpenBiomeDex(CoralCove)` transitions to `WorldSubView::Fishpedia` with `log_biome_filter == BiomeId::CoralCove`.
  - Verifies flat `BAG` sub-tab navigation (`Fish`, `Mats`, `Gear`, `Craft`), `SHOP` (`Store`, `Orders`), and `SETUP` (`General`, `Account`).
  - Verifies `[TEST CHIME]` queues `SfxEvent::Catch { grade: 3 }` when audio is active.
  - Renders every new Expanded pillar/sub-view into a `360×240` `Framebuffer` and asserts **100% hard binary alpha (`a == 0 || a == 255`)**.
- Full test suite: **36/36 passed, 0 failed, 0 compiler warnings**.
- Asset QA: **`python scripts/verify_assets.py` -> 122/122 PASSED, 0 ERRORS**.

---

## 7. Known Limitations / Future Enhancements

- Keyboard shortcuts (`1`–`5` to jump between `FOCUS`/`WORLD`/`BAG`/`SHOP`/`SETUP`, `M` to toggle mute) can be layered cleanly on top of the new 5-pillar enum in a future ergonomics pass.
