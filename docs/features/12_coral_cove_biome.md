# Feature 12: Biome 3 — Coral Cove (*Teluk Karang*)

> **Milestone:** Phase 6 — Biome 3 Expansion  
> **Status:** Complete (33/33 tests pass, 122/122 assets pass strict QA, 0 warnings)  
> **Primary Modules:** `src/renderer/coral_cove.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/ui.rs`, `src/core/biome.rs`, `src/core/fishing.rs`, `data/game_config.json`, `scripts/art_coral_cove.py`

---

## 1. Overview & User Value

**Coral Cove (*Teluk Karang*)** introduces Codock's third playable biome and first **open-ocean coastal reef diorama**, contrasting sharply with the inland pine river (*Cozy Riverbank*) and misty highland gorge (*Bamboo Mist Gorge*).

- **Seated-on-Cliff Pose (No Boat):** Instead of floating in a boat, the angler sits relaxed on a sunlit coastal sandstone overhang under a leaning swaying coconut palm tree, casting down into a crystal-clear underwater reef canyon.
- **Vibrant Living Reef Ecosystem:** Showcases abundant multi-layered coral walls (staghorns, table corals, sea fans, polyp domes, tube sponges, sea anemones, swaying kelp), sunlit turquoise-to-deep-navy ocean depth fog, shimmering diagonal sunbeams, a gliding distant Manta Ray silhouette, animated swimming reef fish, a pulsing bioluminescent Reef Squid, a scuttling Red Reef Crab, giant pearl clam, starfish, and rising pearl bubbles.
- **Zero-Stress Anti-P2W Parity:** Immediately open (`BiomeAccess::FreeOpen`) with **exact `1.0×` coin EV parity (±2%)** against Cozy Riverbank and Bamboo Mist Gorge. Sailing from the `WORLD` tab never pauses or resets an active Pomodoro timer.

---

## 2. Functional Behavior & Rules

1. **Access & Sailing:**
   - Registered as `BiomeId::CoralCove` (`"coral_cove"`) in `src/core/biome.rs` with `BiomeAccess::FreeOpen`, `ambient_mist: false`, and `short_label` (`"CORAL"` / `"KARANG"`).
   - Selectable in the expanded **`WORLD`** tab alongside Cozy Riverbank and Bamboo Mist Gorge (3 compact `162×28` postcards on the left + live preview & `SAIL HERE` CTA on the right).
2. **8 Native Marine Species (`data/game_config.json`, strictly isolated):**
   - **Common:** Clownfish (`fish_clownfish`, 10g, Day), Blue Tang (`fish_blue_tang`, 12g, Morning), Red Reef Crab (`fish_reef_crab`, 14g, Any).
   - **Uncommon:** Golden Butterflyfish (`fish_butterflyfish`, 30g, Morning), Bioluminescent Reef Squid (`fish_reef_squid`, 35g, Evening).
   - **Rare:** Crowned Seahorse (`fish_seahorse`, 90g, Night), Crimson Lionfish (`fish_lionfish`, 110g, Night).
   - **Legendary:** Pearl Manta (`fish_pearl_manta`, 240g, Any — Rain/Misty/Firefly Bait boosted).
   - Exact weight/price curve matches Bamboo Mist Gorge (`34.0@10g`, `32.0@12g`, `28.0@14g`, `13.0@30g`, `11.5@35g`, `5.5@90g`, `4.5@110g`, `1.0@240g`) for mathematically verified `1.0×` economy parity.
3. **Weather & Bait Synergy (`src/core/fishing.rs`):**
   - `CozyRain` boosts `fish_reef_squid`, `fish_lionfish`, and `fish_pearl_manta`.
   - `Misty` boosts `fish_seahorse`, `fish_reef_squid`, and `fish_pearl_manta`.
   - `bait_firefly` boosts `fish_reef_squid`, `fish_seahorse`, `fish_lionfish`, and `fish_pearl_manta`.
4. **Night Lighting & Bioluminescence:**
   - At Night, the cliffside driftwood `prop_beach_lantern` casts a warm radial amber glow, while the Reef Squid shifts to glowing cyan-teal bioluminescence alongside 5 subtle underwater reef glows — all blended strictly onto opaque pixels (`dst_alpha == 255`) so the window preserves strict hard binary alpha (`0` / `255`).

---

## 3. Architecture & Code Map

| File | Role |
|---|---|
| `scripts/art_coral_cove.py` | Procedural generator for all **16 new modular Coral Cove sprites** (8 marine species + 8 coastal/reef scenery & notch props), strict `Cozy Riverbank 24` palette & hard binary alpha |
| `scripts/generate_assets.py` & `scripts/verify_assets.py` | Registers & validates all **122 sprites** (`0 ERRORS`) |
| `assets/assets_manifest.json` | Manifest entries for all 16 Coral Cove assets (`assets/sprites/*.png`) |
| `data/game_config.json` | Adds the 8 native `coral_cove` marine fish items (`29` total items: `28` fish + `1` Message Bottle) |
| `src/core/biome.rs` | Adds `BiomeId::CoralCove` variant, `BIOMES` 3rd entry, i18n names/descriptions/short labels, sprite bindings |
| `src/core/fishing.rs` | Adds Coral Cove species to `CozyRain`, `Misty`, and `bait_firefly` weight bonuses |
| `src/renderer/coral_cove.rs` | Dedicated modular Coral Cove diorama renderer (`render_coral_cove_environment` + `render_coral_cove_lighting`) |
| `src/renderer/scene.rs` | Wires `BiomeId::CoralCove` across sky, ocean waterline rain/frenzy ripples, seated-on-cliff angler (`ox+110, oy+14`, **no boat**), submerged bobber line, cliffside Dock Decor (`ox+137, oy+28`), left tidepool Si Kodock perch, cliffside `prop_beach_lantern` (`ox+157, oy+20`), and hitboxes |
| `src/renderer/notch_ui.rs` | Adds `BiomeNotchTheme::coral_cove(tod)` with tropical turquoise water, `scenery_mini_palm`, `scenery_palm_tree`, `scenery_coral_bush`, `scenery_coral_cluster`, `prop_coral_mini_dock` |
| `src/renderer/ui.rs` | Updates `WORLD` tab to fit 3 compact `162×28` biome postcards (`y=37, 67, 97`) and `LOG` tab to fit 3 `48px` filter pills (`RIVER` / `BAMBOO` / `CORAL`) cleanly beside `< 1/2 >` |

---

## 4. UI / Visual Design & Art Assets

### 16 New Modular Sprites (`Cozy Riverbank 24`, Hard Binary Alpha)
- **8 Marine Species (`16×16`):** `fish_clownfish`, `fish_blue_tang`, `fish_reef_crab`, `fish_butterflyfish`, `fish_reef_squid`, `fish_seahorse`, `fish_lionfish`, `fish_pearl_manta`.
- **8 Reusable Coastal/Reef Scenery & Notch Props:** `scenery_coral_islet` (`180×44`), `scenery_coral_bg` (`180×90`), `scenery_palm_tree` (`48×44`, 2f), `scenery_mini_palm` (`16×22`, 2f), `scenery_coral_bush` (`24×16`, 2f), `scenery_coral_cluster` (`20×16`), `prop_beach_lantern` (`16×22`, 3f), `prop_coral_mini_dock` (`54×16`).

### Live Rust Headless Previews (`preview/`)
- `preview/rust_coral_cove_day_2x.png` — Sunlit turquoise reef canyon, cliffside angler & palm, abundant corals, animated marine life.
- `preview/rust_coral_cove_evening_2x.png` — Sunset glow over distant palm islet and warm reef water.
- `preview/rust_coral_cove_night_2x.png` — Crescent moon, drifting fireflies, glowing driftwood beach lantern & bioluminescent Reef Squid.
- `preview/rust_coral_notch_2x.png` — Top Smart Notch (Day/Night) & Bottom Full-Taskbar Promenade in Coral Cove theme.
- `preview/rust_tab_world_coral_2x.png` — 3-biome `WORLD` tab with Coral Cove selected and 8 marine silhouettes.
- `preview/rust_tab_log_coral_2x.png` — 3-pill `LOG` Fishpedia tab (`RIVER` / `BAMBOO` / `CORAL`) + live Coral Cove mini-diorama.

---

## 5. Persistence & Backward Compatibility

- Uses existing `SaveData.active_biome` (`String`, defaults to `"cozy_riverbank"` via `#[serde(default)]`).
- Existing saves load with zero migration required; sailing to `"coral_cove"` persists cleanly across restarts and Google Drive Cloud Sync.

---

## 6. Automated Tests & QA Verification

- **Asset Pipeline QA:** `python scripts/verify_assets.py` → **122/122 PASSED, 0 ERRORS**.
- **Rust Unit Tests (`cargo test`, 33/33 passed, 0 warnings):**
  - `test_asset_manifest_and_hard_alpha_hit_test` — verifies all 122 sprites load with 0 fallbacks.
  - `test_trophy_grade_computation_and_sell_pricing` — verifies 29 items (`12` Riverbank + `8` Bamboo + `8` Coral Cove + `1` Message Bottle).
  - `test_phase6_coral_cove_economy_parity_and_isolation` — verifies exact `1.0×` coin EV parity (±2%) across all 3 biomes and 2000-roll strict native marine species isolation.
  - `test_phase6_coral_cove_world_log_and_notch_hard_alpha` — verifies Pomodoro-safe sailing, `SaveData` roundtrip, 3-biome `WORLD` & `LOG` hitboxes, and strict binary alpha (`0`/`255`) + open-sky click-through across Day/Evening/Night/Rain/Misty/Transition & all 4 Smart Notch edges.

---

## 7. Known Limitations / Future Enhancements

- Adding a 4th biome in future phases will benefit from scroll or 2×2 card pagination in the `WORLD` left list and `LOG` filter strip (currently sized neatly for 3 biomes).
