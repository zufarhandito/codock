# Feature 26 — Biome 5: Frostpine Valley (*Lembah Pinus Salju*)

## 1. Overview & User Value
**Frostpine Valley (*Lembah Pinus Salju*)** is Codock's fifth playable biome — a serene, pristine alpine winter forest & steaming snowmelt valley (`180×135` tall organic floating diorama in Peek Mode, cropped smoothly to `180×90` in Expanded Mode) that unlocks the far-northeast snow-capped frontier on the Global Archipelago World Map.

Designed around the cozy zero-stress desktop ethos:
- **Zero-Boxy Organic Floating Silhouette:** Every side and bottom contour melts organically into any light or dark desktop wallpaper via feathery snow-laden evergreen pine boughs, curved snowbanks, a tapered floating cove basin, 3D snow-capped boulders, and frosted reeds (`alpha = 0` outside, `255` inside).
- **4-Plane Multi-Layer Depth & Live Translucent Mist:** Exports 4 independent scenic depth planes (`Far Alpine Peaks & Clouds`, `Far Valley Treeline`, `Mid Misty Spruce Grove`, `Near Hero Lush Spruces`) with **4 live independently-drifting translucent winter mist veils** sandwiched between them + rising warm spring steam.
- **Bank-Seated Angler (No Boat Sprite):** Instead of sitting in a boat, the player sits cozily on a sculpted cedar log on the right snowbank beside a flickering camp lantern (supporting live Paper-Doll Wardrobe, Rods Lv.1–5, custom Bobbers, and Dock Decor — while Boat Level speed/luck upgrades still apply passively for full parity).
- **Pettable Cozy Winter Wildlife:** Clickable **Capybara with Golden Yuzu** soaking in the left warm spring pocket + clickable **Shima-Enaga** Hokkaido snow fairy bird perched on the right alpine pine + gliding winter ducks.

## 2. Functional Behavior & Rules
- **Unlock Policy (`BiomeAccess::StoryChapter { chapter: 5 }`):** Unlocks automatically upon claiming Chapter 4 (`ch4_maple`) in Grandpa's Journal, via `--unlock-all`, or retroactively on startup for pre-Feature-26 saves that already claimed `ch4_maple`.
- **8 Iconic Winter Species (`1.0×` Anti-P2W Economy Parity):**
  - *Common:* `Ice Minnow` (`fish_ice_minnow`), `Snow Smelt` (`fish_snow_smelt`), `Frost Dace` (`fish_frost_dace`)
  - *Uncommon:* `Glacier Crayfish` (`fish_glacier_crayfish`), `Alpine Arctic Char` (`fish_alpine_char`)
  - *Rare:* `Winter Grayling` (`fish_winter_grayling`), `Aurora Trout` (`fish_aurora_trout`)
  - *Mythic:* `Frost Spirit Sturgeon` (`fish_celestial_sturgeon`)
- **Weather Synergy:** `CozyRain` renders as cozy heavier snowfall and boosts `fish_snow_smelt` & `fish_glacier_crayfish` (+25%); `Misty` intensifies the 4-plane valley mist and boosts `fish_winter_grayling`, `fish_aurora_trout`, and `fish_celestial_sturgeon` (+30%).
- **Pettable Wildlife Micro-Interactions:**
  - Clicking Capybara (`PetFrostCapybara`) plays a soft water plop, shows a floating pixel heart, awards `+3C` (35% chance to share `+1 Glow Pebble` or `+1 River Moss`, 45s cooldown / 6s fast-demo), and records `petted_frost_capybara`.
  - Clicking Shima-Enaga (`PetFrostBird`) triggers a fluffy wing-flutter & heart pop, awards `+3C`, and records `petted_frost_bird`.
- **Journal Chapter 5, Grandpa Letters & Cozy Bundle #5:**
  - **Chapter 5 (`ch5_frostpine`):** Pet Capybara & Snow Bird, Discover 6 Frostpine fish, Catch 1 Mythic / 10 Rare, Reach 750m Focus & 3 Bundles -> unlocks **Grandpa Letter #6 (`letter_ch5_epilogue`)** + `+250C`, `+4 Star Bait`, `+2 Golden Scale`.
  - **Cozy Bundle #5 (`bnd_frostpine` — "Frostpine Winter Hearth"):** Donate `Snow Smelt`, `Alpine Arctic Char`, `Aurora Trout`, and `Glow Pebble ×3` -> awards exclusive animated Dock Decor **`decor_yuzu_tub` (Steaming Yuzu Tub)** + `+160C` + `+3 Star Bait`.
- **Winter Soundscape & Biome Radio:**
  - Ambient DSP (`src/audio/synth.rs`): snowmelt alpine brook + hushed crisp pine wind + crystalline alpine wind-bells + occasional warm spring bubble pops.
  - Biome Radio (`src/audio/music.rs`): `BIOME: FROST` (`62 BPM`), warm Felt Piano chords (`PROG_FROSTPINE`: `Ebmaj9 -> Cm9 -> Abmaj7 -> Bb6`) + high crystalline winter celesta/music-box melody (`SCALE_EB_WINTER`).

## 3. Architecture & Code Map
- `scripts/art_frostpine_valley.py` — Generates 20 new strict `Cozy Riverbank 24` assets (8 fish, 3 animated wildlife, 5 `180×135` multi-layer scenery planes, 3 Smart Notch props, 1 animated `decor_yuzu_tub`). Registered in `scripts/generate_assets.py`, `scripts/verify_assets.py`, and `assets/assets_manifest.json` (**167/167 PASSED, 0 ERRORS**).
- `src/core/biome.rs` — `BiomeId::FrostpineValley` (`"frostpine_valley"`, `180×135` peek dimensions).
- `data/game_config.json` & `src/core/fishing.rs` — 8 winter species at exact `1.0×` parity + weather synergy hooks.
- `src/core/crafting.rs` — Exclusive `decor_yuzu_tub` gear definition.
- `src/core/journal.rs` & `src/core/state.rs` — Chapter 5, Letters `letter_ch5_frostpine` & `letter_ch5_epilogue`, Bundle `bnd_frostpine`, `GreetFrostpineWildlife`, pet handlers & retroactive Ch.4 unlock guard.
- `src/renderer/frostpine_valley.rs` — Dedicated animated renderer with 4-plane live mist, real-time mirror lake reflections inside organic floating cove bounds, bank-seated Paper-Doll Angler + Rods Lv.1–5, flickering camp lantern + water reflection, pettable wildlife, falling snow, and shared overlays.
- `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/world_map.rs`, `src/renderer/ui.rs` — Diorama routing, 4-edge winter Smart Notch theme (`frostpine_valley`), unlocked northeast `FROST` World Map node + sailing route, and 5-pill Journal / Bundle / Fishpedia header layouts (`CH.X/5`, `X/20`).
- `src/audio/synth.rs` & `src/audio/music.rs` — `frostpine_gain` ambient snowmelt/wind-bell DSP & `BIOME: FROST` (`62 BPM`) winter radio.

## 4. Visual Previews
Generated headlessly via `target/release/codock.exe --dump-preview`:
- `preview/rust_frostpine_day_2x.png`
- `preview/rust_frostpine_night_2x.png`
- `preview/rust_frostpine_world_2x.png`
- `preview/rust_frostpine_journal_2x.png`
- `preview/rust_frostpine_notch_2x.png`

## 5. Persistence & Backward Compatibility
- Added `#[serde(default)]` fields `petted_frost_capybara` and `petted_frost_bird` to `JournalSaveData` (with monotonic union in `merge_monotonic_journal`).
- Existing saves with `ch4_maple` already claimed automatically unlock `"frostpine_valley"` on load.

## 6. Automated Tests & QA Verification
- `python scripts/verify_assets.py` -> **167/167 PASSED, 0 ERRORS**.
- `cargo test` -> **55/55 passed, 0 warnings**, including `test_feature26_frostpine_valley_biome_wildlife_audio_and_journal`.
- `cargo build --release` -> **0 warnings**.
