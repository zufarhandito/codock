# Feature 21 — "The Old Angler's Journal" (Guided 4-Chapter Story, Grandpa's Letters, Cozy Bundles & Fishpedia Habitat Clues)

> **Status:** Complete & Visually QA'd  
> **Specification Source:** [codock_fishing_journey_specification.md](../../codock_fishing_journey_specification.md)  
> **Primary Modules:** `src/core/journal.rs`, `src/core/biome.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/core/crafting.rs`, `src/core/wardrobe.rs`, `src/sync/drive_save.rs`, `src/renderer/ui.rs`, `src/renderer/world_map.rs`, `src/renderer/wardrobe.rs`, `src/renderer/scene.rs`, `scripts/art_crafting.py`

---

## 1. Overview & User Value

**The Old Angler's Journal** gives Codock's cozy idle fishing loop a clear, gentle narrative arc inspired by *Stardew Valley*'s sense of discovery and Community Center bundles — while strictly protecting Codock's **zero-stress, 0% Pay-to-Win** desktop productivity ethos:

- **Guided 4-Chapter Main Story (`WORLD -> JOURNAL`):** Guides new players organically from **Cozy Riverbank** → **Bamboo Mist Gorge** → **Coral Cove** → **Maple Vale**, culminating in the warm Base Game Ending (*"Keeper of Codock Island"* / *"Penjaga Pulau Codock"*).
- **5 Bilingual Grandpa Letters (EN/ID):** Short heartfelt letters delivered by Si Kodock, readable anytime via the parchment reader modal in `WORLD -> JOURNAL`, with a gentle Break Haul line when unread — never interrupting active Focus or Meeting Stealth.
- **4 Manual-Donation Cozy Bundles (`WORLD -> BUNDLES`):** Stardew Community Center-style biome collections (4 slots each = 16 offerings total) where players manually `[DONATE]` fish or crafting materials from `BAG` to unlock exclusive **stat-free** cosmetics (plus a Grand 4-Bundle Perfection reward). Zero forced auto-locking — players stay 100% in control of `[LOCK]`, `[DONATE]`, and `[SELL]`.
- **Fishpedia Habitat Clues (`WORLD -> FISHPEDIA`):** Undiscovered silhouettes reveal accurate Time-of-Day, Rain/Mist weather, and Bait/Luck hints derived directly from `data/game_config.json` and `src/core/fishing.rs`.
- **Future-Proof Paid Scenery DLC Architecture:** Uses `StoryArcId::{MainJourney, Expedition(BiomeId)}`, `BiomeAccess::StoryChapter { chapter }`, and `base_discovered_fish_count()` so future Steam Scenery DLC biomes plug in cleanly as self-contained Expedition Postcards without breaking Base Game 100% (`36/36`) or creating Pay-to-Win advantages.

---

## 2. Functional Behavior & Rules

### 2.1 Guided 4-Chapter Main Journey (`STORY_CHAPTERS`)
- **Ch. 1 (`ch1_riverbank` — Cozy Riverbank, 1–2 days):** 2 Focus sessions (or 50m), discover 5 Riverbank fish, upgrade Rod Lv.2, pet Si Kodock or catch Message Bottle → Unlocks **Bamboo Mist Gorge**, `+50C`, `+3 Moss Bait`, and Grandpa's Letter #2.
- **Ch. 2 (`ch2_bamboo` — Bamboo Mist Gorge, 3–5 days):** Discover 5 Bamboo fish, claim 3 Daily Orders, craft 2 items at Tackle Bench, upgrade Boat Lv.2 → Unlocks **Coral Cove**, `+80C`, `+2 Firefly Bait`, `+2 River Pearl`, and Letter #3.
- **Ch. 3 (`ch3_coral` — Coral Cove, 5–8 days):** Discover 6 Coral fish, catch 5 Trophy fish (`2★–3★`), craft/own 1 Passive Charm, upgrade Boat Lv.3 → Unlocks **Maple Vale**, `+120C`, `+2 Star Bait`, `+1 Golden Scale`, and Letter #4.
- **Ch. 4 (`ch4_maple` — Maple Vale, 1–2 weeks):** Pet both Stag Deer & Red Fox, discover 7 Maple fish, catch 1 Mythic (or 8 Rare) fish, reach 600m total focus & 2 completed Bundles → **Base Game Ending**, `+200C`, `+3 Star Bait`, exclusive **Keeper's Crown (`hat_keeper_crown`)**, and Finale Letter #5.
- **QA/Demo Override:** Launching with `--unlock-all` unlocks all biomes in-memory (`state.unlock_all_biomes = true`) without mutating `SaveData.unlocked_biomes`.

### 2.2 Manual-Donation Cozy Bundles (`COZY_BUNDLES`)
| Bundle | Biome | 4 Required Offerings | Exclusive Cosmetic Reward (0 Stats) | Bonus |
|---|---|---|---|---|
| **Riverbank Heritage** | Cozy Riverbank | Common Carp, Morning Trout, Lantern Eel, 3× River Moss | **River Lily Float** (`bobber_lily`) | `+60C`, `+2 Firefly` |
| **Misty Gorge Zen** | Bamboo Mist Gorge | Jade Goby, Emerald Perch, Gorge Crab, 2× Glow Pebble | **Zen Teapot** (`decor_teapot`) | `+80C`, `+2 Star` |
| **Coral Reef Treasury** | Coral Cove | Coral Clownfish, Lantern Reef Squid, Golden Seahorse, 2× River Pearl | **Coral Shell Float** (`bobber_shell`) | `+100C`, `+2 Star` |
| **Autumn Harvest Hearth** | Maple Vale | Amber Bitterling, Autumn Crayfish, Harvest Salmon, 1× Golden Scale | **Maple Lantern** (`decor_maple_lamp`) | `+150C`, `+3 Star` |
| **Grand 4-Bundle Perfection** | All 4 Complete | Complete all 4 Biome Bundles (`16/16` slots) | **Grandpa's Heritage Coat** (`outer_heritage`) | Paper-Doll Outer |

- **Lock-Safe & Lowest-Grade First:** `donate_bundle_slot()` strictly refuses to consume `locked == true` fish and automatically picks the lowest star-grade & lightest unlocked matching fish in `BAG`, keeping `3★` trophies safe.
- **Subtle Bag Hint:** `BAG -> FISH` shows a tiny `4×4` `SAGE_LEAF` pip on grid slots and a compact `BND` pill + `"Needed for Bundle!"` subtitle in the Inspector Card for fish wanted by an unlocked incomplete bundle.

### 2.3 Fishpedia Habitat Clues (`journal::habitat_clue`)
- Single source of truth: combines `ItemDef.time_bonus` from `data/game_config.json` with exact `CozyRain` (+25%) and `Misty` (+30%) species tables from `src/core/fishing.rs` to generate crisp bilingual `(time_weather_clue, bait_luck_clue)` lines on undiscovered Fishpedia cards.

---

## 3. Architecture & Code Map

- `src/core/journal.rs` — `StoryArcId`, `JournalSaveData`, `STORY_LETTERS` (5), `STORY_CHAPTERS` (4), `COZY_BUNDLES` (4), `GRAND_BUNDLE_REWARD_GEAR`, `eval_objective()`, `is_chapter_*()`, `is_letter_*()`, `habitat_clue()`, `migrate_legacy_save_journal()`, `merge_monotonic_journal()`.
- `src/core/biome.rs` — Added `BiomeAccess::StoryChapter { chapter: u8 }` and gated Biomes 2–4 cleanly behind Chapters 1–3.
- `src/core/state.rs` — Expanded `WorldSubView` to `{ Spots, Journal, Bundles, Fishpedia }`, added `SaveData::journal`, wired migration in `GameState::new()`, lifetime counters in `claim_daily_order`/`craft_recipe`/`pet_maple_*`/`handle_catch`, plus `claim_story_chapter`, `open_story_letter`, `donate_bundle_slot`, `base_discovered_fish_count`, and notification badge queries.
- `src/sync/drive_save.rs` — `apply_cloud_save_with_backup()` merges `JournalSaveData`, `unlocked_biomes`, and `unlocked_gear` monotonically via `journal::merge_monotonic_journal()`.
- `src/renderer/ui.rs` — Upgraded `WORLD` top-nav notification dot, Break Haul gentle hint, 4-tab `WORLD` bar (`SPOTS | JOURNAL | BUNDLES | FISHPEDIA`), `render_world_journal_pane`, click-blocking `render_story_letter_modal`, `render_world_bundles_pane`, Fishpedia Habitat Clues, and `BAG -> FISH` `BND` pip/badge.
- `src/renderer/world_map.rs` — Locked `StoryChapter` Spot Detail Drawer displays `"Finish Ch.X in JOURNAL"` and clickable `[OPEN JOURNAL]` button.
- `src/core/crafting.rs`, `src/core/wardrobe.rs`, `src/renderer/wardrobe.rs`, `src/renderer/scene.rs` — Registered & live-rendered all 5 exclusive cosmetics (`hat_keeper_crown`, `outer_heritage`, `bobber_lily`, `bobber_shell`, `decor_teapot`, `decor_maple_lamp` with Evening/Night glow).

---

## 4. UI / Visual Design & Art Assets

- **5 New `Cozy Riverbank 24` Sprites (`147/147 PASSED, 0 ERRORS`):**
  - `assets/sprites/props/hat_keeper_crown_16x16.png`
  - `assets/sprites/props/bobber_lily_12x12.png` (2 frames)
  - `assets/sprites/props/bobber_shell_12x12.png` (2 frames)
  - `assets/sprites/props/decor_teapot_16x16.png` (2 frames)
  - `assets/sprites/props/decor_maple_lamp_16x16.png` (2 frames, full-bright Evening/Night glow)
  - Plus procedural stack-allocated Paper-Doll garment rendering for `outer_heritage` (*Grandpa's Heritage Coat*) in `src/renderer/wardrobe.rs`.
- **Verified Preview Captures (`--dump-preview`):**
  - `preview/rust_world_journal_2x.png`
  - `preview/rust_world_letter_2x.png`
  - `preview/rust_world_bundles_2x.png`
  - `preview/rust_fishpedia_clues_2x.png`
  - `preview/rust_world_map_locked_2x.png`

---

## 5. Persistence & Backward Compatibility

- `SaveData::journal: JournalSaveData` uses `#[serde(default)]` at both struct and field levels, ensuring 100% backward compatibility with all prior `save.json` files.
- **Smart Retroactive Migration (`migrate_legacy_save_journal`):** Runs once (`migrated_v1 = true`) on pre-Feature-21 saves: keeps `active_biome` and every biome with `>= 1` discovered native fish permanently unlocked (zero player regression!), backfills lifetime counters from existing collection/gear/orders, and leaves Grandpa's Letters unread & chapters claimable so returning veterans enjoy the full narrative and rewards.
- **Monotonic Cloud Merge (`merge_monotonic_journal`):** Multi-PC Google Drive sync takes set-unions for claimed chapters, read letters, donated bundle slots, claimed bundles, unlocked biomes/gear, and `max` on lifetime counters so no milestone is ever lost.

---

## 6. Automated Tests & QA Verification

- **49/49 Unit Tests Passing, 0 Compiler Warnings** (`cargo test` & `cargo build --release`):
  - `test_feature21_journal_chapter_progression_and_guided_biome_unlocks`
  - `test_feature21_retroactive_migration_and_monotonic_cloud_merge`
  - `test_feature21_cozy_bundles_manual_donation_lock_safety_and_rewards`
  - `test_feature21_fishpedia_habitat_clues_base_isolation_and_hard_alpha`
- **Asset QA Gate:** `python scripts/verify_assets.py` → **`147/147 PASSED, 0 ERRORS`**.
- **Hard Binary Window Alpha (`0` or `255`):** Verified pixel-by-pixel across `JOURNAL`, Grandpa Letter modal, `BUNDLES`, `FISHPEDIA`, locked `SPOTS` drawer, and `BAG -> FISH`.

---

## 7. Known Limitations / Future Enhancements

- Future Steam Scenery DLC biomes (Biome 5+) can plug directly into `StoryArcId::Expedition(BiomeId)` + `BiomeAccess::DlcEntitlement { steam_app_id }` with their own Expedition Postcard mini-arc & optional biome bundle, keeping Base Game 100% (`36/36` fish, `Ch.1–4`, `4/4` Base Bundles) permanently complete and fair.
