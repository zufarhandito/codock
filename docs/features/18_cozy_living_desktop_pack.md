# Feature 18 — Cozy Living Desktop Pack (Focus Streak & Weekly Chart, Custom Soundscape Mixer, Si Kodock Micro-Behaviors & CPU Cozy Lighting)

> **Milestone:** Cozy Living Desktop Pack (Feature 18)  
> **Status:** Complete (40/40 unit tests pass, 0 compiler warnings, 125/125 sprites verified, visually QA'd)  
> **Primary Modules:** `src/core/state.rs`, `src/core/dock.rs`, `src/core/i18n.rs`, `src/audio/synth.rs`, `src/renderer/ui.rs`, `src/renderer/notch_ui.rs`, `src/renderer/scene.rs`, `src/main.rs`

---

## 1. Overview & User Value

Feature 18 brings Codock's desktop atmosphere and gentle productivity loop to life with four tightly integrated, zero-stress cozy upgrades—using **zero new Cargo crates**, **zero extra PNG assets**, and **0 MB extra RAM**:

1. **Focus Streak & Weekly Pixel Chart (`FOCUS -> STATS`):** Tracks daily focus minutes in a compact local history map and visualizes the last 7 days as an auto-scaled pixel bar chart alongside a stress-free daily streak & personal best card (`"Cozy & steady!"` / `"Santai & rutin!"`).
2. **Custom Cozy Soundscape Mixer (`SETUP -> GENERAL`):** Extends the pure-Rust procedural audio engine with 3 independent 1-click ambient layers—**`RAIN`**, **`FIRE` (new procedural Campfire Crackle DSP)**, and **`WIND`**—so users can layer cozy rain or a crackling hearth over any biome or sunny weather.
3. **Si Kodock Living Taskbar Micro-Behaviors (Bottom Promenade):** Makes the taskbar frog companion feel truly alive—peacefully dozing off at Night with floating `z Z`, jumping in celebratory victory hops whenever a Pomodoro session finishes, and occasionally uncovering shimmering clickable taskbar treasures (`loot_bottle` or crafting materials).
4. **CPU "Shader-Style" Cozy Lighting Polish (`src/renderer/scene.rs`):** Adds warm radial golden glow + dancing horizontal water reflections around the Evening/Night Riverbank dock lantern and Lv.3 Boat bow lantern, animated sunlit/moonlit water shimmer bands, and richer double-ring `CozyRain` splash ripples—100% CPU (`< 0.5 ms/frame`) while strictly preserving hard binary outer window alpha (`0`/`255`).

---

## 2. Functional Behavior & Rules

### A. Focus Streak & Weekly Pixel Chart (`FOCUS -> STATS`)
- **Daily Recording:** Every `FocusMinuteTicked` event (and fallback on `FocusSessionCompleted` when finishing quickly) increments `SaveData::daily_focus_minutes["YYYY-MM-DD"]` for today's local date and updates `StatsData::best_focus_streak`.
- **Automatic 90-Day Pruning:** Keeps `daily_focus_minutes` lean by pruning entries older than 90 days on write.
- **Stress-Free Streak Grace Rule:** `GameState::current_focus_streak()` counts consecutive days with `>= 1` focus minute ending **today**; if the user hasn't started focusing yet today, it gracefully anchors from **yesterday** so the streak is never prematurely wiped at midnight.
- **7-Day Bar Chart (`weekly_focus_bars`):** Returns the rolling 7-day window (`today - 6d` through `today`) with short weekday labels (`Mo..Su`), exact minutes, and today highlighted in warm amber (`AMBER_GOLD`) while prior active days render in `SAGE_LEAF`. Vertical scale auto-fits cleanly (`30m`, `60m`, `90m`, `120m`, or next `30m` step).

### B. Custom Cozy Soundscape Mixer (`SETUP -> GENERAL`)
- **3 Independent Toggle Layers:** `SettingsData::{mixer_rain, mixer_campfire, mixer_breeze}` (all `false` by default).
- **Procedural Campfire Crackle DSP (`src/audio/synth.rs`):**
  - Low-frequency warm hearth bed (dual stereo one-pole low-pass + bandpass noise modulated by gentle flame flicker).
  - Stochastic woody ember crackle pops (`VoiceKind::CampfireCrackle { pitch_hz }`, 900–2800 Hz fast-decay impulses) triggered organically inside the 24-voice pool.
- **Additive Layering:**
  - `mixer_rain` boosts `target_rain` to at least `0.85` even in `Sunny` weather.
  - `mixer_breeze` boosts `target_breeze` to at least `0.80`.
  - `mixer_campfire` smoothly ramps `campfire_gain` to `0.90`.
- **Live Status Tags:** The `Now:` strip in `SETUP -> GENERAL` appends active layer badges (`+R`, `+F`, `+W`). Respects master `Audio = OFF` and **Meeting Stealth** auto-mute at `0.00% CPU`.

### C. Si Kodock Living Taskbar Micro-Behaviors (`src/core/dock.rs` + `src/renderer/notch_ui.rs`)
- **Night Nap (`TaskbarFrogPhase::Sleeping`):** During `TimeOfDay::Night`, Si Kodock peacefully enters `Sleeping` after resting (unless mid-celebration), displaying crisp outlined floating `z` and `Z` particles bobbing gently above its head. Clicking a sleeping frog still wakes it with the normal Frog Blessing (`+15% Luck`, `+5C`)!
- **Pomodoro Victory Hops:** `TimerEvent::FocusSessionCompleted` calls `dock.taskbar_frog.trigger_celebration(promenade_w)`, queueing `3` joyful in-place celebration hops on the Bottom Promenade.
- **Clickable Taskbar Treasure (`FrogFind`):** Periodically (`240s`–`420s` normal, `16s`–`28s` in `--fast-demo`) while hopping across the taskbar promenade, Si Kodock uncovers a shimmering collectible (`loot_bottle` → `+15C` + `+1 Star Bait`, or a random crafting material `mat_driftwood` / `mat_moss` / `mat_glow_pebble` / `mat_river_pearl` → `+1` material). Remains clickable (`UiAction::CollectFrogFind`) for `75s` with gentle bobbing + `vfx_sparkle` before peacefully washing away (zero stress if missed).

### D. CPU "Shader-Style" Cozy Lighting Polish (`src/renderer/scene.rs`)
- **Warm Radial Lantern Glows:** Soft multi-stop radial amber/honey glow composited strictly onto opaque diorama pixels (`Framebuffer::blend_opaque_pixel`) around:
  - Riverbank Dock Lantern during `Evening` & `Night` (pulsing subtly with `sin(anim_time * 3.1)`).
  - Lv.3 Lantern Boat bow lantern during `Evening` & `Night`.
- **Dancing Water Lantern Reflections:** Animated horizontal golden reflection streaks shimmering beneath the dock lantern on the river water surface.
- **River Water Shimmer Bands:** Subtle animated sky-tinted horizontal shimmer ripples gliding across `CozyRiverbank` water.
- **Richer `CozyRain` Splash Ripples:** Upgraded to expanding double-ring surface ripples with tiny upward white rebound droplets at impact.

---

## 3. Architecture & Code Map

| File | Key Additions |
|---|---|
| `src/core/i18n.rs` | 11 new EN/ID strings (`stats_tab_lbl`, `streak_lbl`, `best_streak_lbl`, `weekly_total_lbl`, `weekly_chart_title`, `streak_days_unit`, `streak_cozy_note`, `mixer_lbl`, `mixer_rain_lbl`, `mixer_fire_lbl`, `mixer_wind_lbl`) |
| `src/audio/synth.rs` | `AudioSnapshot::{mixer_rain, mixer_campfire, mixer_breeze}`, `VoiceKind::CampfireCrackle`, hearth bed + crackle generator in `CozySynth` |
| `src/core/dock.rs` | `TaskbarFrogPhase::Sleeping`, `FrogFind`, `celebration_hops`, `find_cooldown`, `active_find`, `is_sleeping()`, `trigger_celebration()`, `collect_find()`, updated `TaskbarFrogState::tick` & `DockState::tick` |
| `src/core/state.rs` | `FocusSubView::Stats`, `StatsData::best_focus_streak`, `SettingsData::{mixer_rain, mixer_campfire, mixer_breeze}`, `SaveData::daily_focus_minutes`, `toggle_mixer_*`, `record_focus_minute_for_day`, `current_focus_streak`, `weekly_focus_bars`, `collect_frog_find` |
| `src/renderer/ui.rs` | `UiAction::{ToggleMixerRain, ToggleMixerCampfire, ToggleMixerBreeze, CollectFrogFind}`, `FOCUS` Row 2 `[STATS]` sub-tab, `render_focus_stats_subview`, `SETUP -> GENERAL` Row 4 `Mix: [RAIN] [FIRE] [WIND]` |
| `src/renderer/notch_ui.rs` | Shimmering clickable `active_find` treasure & floating `z Z` sleep indicators in `render_bottom_promenade` |
| `src/renderer/scene.rs` | `blend_warm_radial_glow`, dock & boat lantern glows, dancing water lantern reflection, animated water shimmer bands, double-ring rain ripples |
| `src/main.rs` | Preview dumps (`rust_tab_focus_stats_2x.png`, updated `rust_tab_setup_general_2x.png`, `rust_frog_micro_2x.png`, `rust_rain_frenzy_lantern_2x.png`) + unit test #40 (`test_feature18_streak_mixer_frog_behaviors_and_cozy_lighting`) |

---

## 4. UI / Visual Design & Art Assets

- **No new PNG files needed:** Reuses verified `Cozy Riverbank 24` sprites (`loot_bottle`, `mat_*`, `fx_frog`, `vfx_sparkle`, `prop_lantern`, `boat_lantern_bob`), keeping total asset count at **125/125 PASSED**.
- **Verified Preview Renders (`preview/`):**
  - `preview/rust_tab_focus_stats_2x.png` — `FOCUS -> STATS` Cozy Streak card + 7-day weekly focus pixel bar chart.
  - `preview/rust_tab_setup_general_2x.png` — `SETUP -> GENERAL` Cozy Audio Studio with `Mix: [RAIN] [FIRE] [WIND]` (`RAIN` + `FIRE` active, `+R +F` live badge).
  - `preview/rust_frog_micro_2x.png` — Bottom Taskbar Promenade at Night showing sleeping Si Kodock (`z Z`) + shimmering clickable Message Bottle (`loot_bottle`).
  - `preview/rust_rain_frenzy_lantern_2x.png` — Night + `CozyRain` + `River Frenzy` + Lv.3 Boat showcasing warm radial dock/boat lantern glow, dancing water reflection, water shimmer, and double-ring rain ripples with zero alpha leakage.

---

## 5. Persistence & Backward Compatibility

All new persistent fields carry `#[serde(default)]` for 100% seamless loading of legacy `save.json` files:
- `SaveData::daily_focus_minutes: BTreeMap<String, u32>` (default empty map; pruned to 90 days)
- `StatsData::best_focus_streak: u32` (default `0`)
- `SettingsData::mixer_rain: bool` (default `false`)
- `SettingsData::mixer_campfire: bool` (default `false`)
- `SettingsData::mixer_breeze: bool` (default `false`)

---

## 6. Automated Tests & QA Verification

- **Unit Test #40 (`src/main.rs`):** `test_feature18_streak_mixer_frog_behaviors_and_cozy_lighting` verifies:
  1. Consecutive daily focus recording, yesterday-grace streak preservation, `best_focus_streak` tracking, and 7-day rolling `weekly_focus_bars()` accuracy.
  2. Soundscape mixer toggles (`RAIN`/`FIRE`/`WIND`) wiring into `AudioSnapshot` and producing non-silent, non-clipping stereo campfire PCM even in `Sunny` weather.
  3. Si Kodock Night sleeping (`is_sleeping()`), Pomodoro completion celebration hops (`trigger_celebration`), and taskbar treasure collection (`collect_frog_find` granting coins + Star Bait / materials).
  4. Strict hard binary window alpha (`0` or `255` ONLY) across `FOCUS -> STATS`, `SETUP -> GENERAL` with Mixer ON, Night + `CozyRain` + Lv.3 Boat cozy lighting, and Night Bottom Promenade with sleeping frog + treasure.
- **Full Suite:** `cargo test` → **40 passed, 0 failed** (`< 0.5s`), **0 warnings**.
- **Release Build:** `cargo build --release` → **0 warnings**, **0 MB extra RAM**.

---

## 7. Known Limitations / Future Enhancements

- Weekly Focus Chart currently displays the rolling last 7 days; a future update could allow paging back to previous weeks or viewing a monthly heatmap inside Angler's Almanac.
- Additional procedural soundscape mixer layers (e.g. *Night Crickets* or *Soft Lo-Fi Chimes*) can be added to `CozySynth` using the same toggle pattern.
