# 06 — Living River: Weather, River Frenzy & Clickable Si Kodock

- **Milestone:** Build 3 (Phase 3B)
- **Status:** Complete (`905292c`)
- **Primary Files:** `src/core/state.rs`, `src/core/fishing.rs`, `src/renderer/scene.rs`, `src/renderer/ui.rs`, `scripts/art_foliage.py`, `scripts/art_fish_props.py`

---

## 1. Overview & User Value
Brings the floating `180×90` taskbar riverbank alive with organic micro-events and cozy ambient weather that enrich both visuals and fishing variety without ever demanding stressful attention. Deep Work sessions automatically summon relaxing rain, periodic **River Frenzies** reward ongoing focus with sparkling schools of fish, and Codock's namesake frog mascot (**Si Kodock**) hops by to offer a gentle blessing if clicked.

---

## 2. Functional Behavior & Rules

### 4 Dynamic Cozy Weathers (`WeatherKind`)
Cycles automatically in `weather_mode == "auto"` every `270s..360s` (`~5 min` normal; `26s..34s` in `--fast-demo`) via `WeatherKind::next_auto()`, or can be manually overridden in **Tab 3 (`LOG` → Settings)**: `AUTO → SUNNY → BREEZY → RAIN → MISTY`.

| Weather | Catch Speed | Species Weight Boost | Visual & Ambient Behavior |
|---|---:|---|---|
| **Sunny** | `1.00×` | Baseline | Clear sky, 1 drifting leaf, standard foliage sway (`1.0×`). |
| **Breezy** | `1.10×` | Baseline | **3 drifting leaves** (`14 px/s` vs `8 px/s`), **`1.65×` foliage sway** speed on all trees, pines, bamboo, bushes, and reeds. |
| **Cozy Rain** | `1.10×` | **`+25%`** for bottom-dwellers (`fish_catfish`, `fish_eel`, `fish_turtle`, `fish_snakehead`) | 9 diagonal `fx_raindrop` streaks + 4 animated expanding surface water rings. **Auto-activates whenever `TimerMode::DeepWork` is actively focusing in `AUTO` mode!** |
| **Misty** | `1.00×` | **`+30%`** for prized species (`fish_koi`, `fish_arowana`, `fish_golden_carp`, `fish_spirit_koi`) | Full **4-Plane Smooth Translucent Depth Mist & Aerial Haze** (see [Feature 08](08_translucent_depth_mist_vfx.md)) + extra ambient fireflies. |

### River Frenzy Micro-Event
- **Trigger:** Countdown (`frenzy_cooldown`) ticks only during active fishing (`is_actively_focusing && !meeting_stealth_active`).
  - Initial cooldown: `210s` normal (`22s` `--fast-demo`).
  - Post-frenzy cooldown: `220s..330s` normal (`24s..36s` `--fast-demo`).
- **Duration (`frenzy_timer`):** **`35s`** normal / **`20s`** `--fast-demo`.
- **Bonuses:** **`1.50×` catch speed** (stacks multiplicatively with rod, boat, and weather) + **`+15%` Luck** (`total_base_luck()`).
- **Visuals:**
  - Pulsing golden-foam school ripples (`HONEY_GLOW` / `AMBER_GOLD` / `WATER_FOAM`) shimmering in the river casting zone.
  - Pulsing `FRENZY!` outlined badge at top-left of diorama (`(ox+5, oy+4)`).
  - Higher jumping fish cadence (`2.2×` faster cooldown, `92%` spawn chance vs `72%`, `1.1s..2.5s` gap).
  - Cozy toast: `"RIVER FRENZY! 1.5x Spd +15% Luck"`.

### Ambient Wildlife & Clickable Mascot Frog ("Si Kodock")
- **Jumping River Fish (`JumpingFishEvent`):** Periodically arcs cleanly above 5 curated river spots (`fx_fish_jump`, `0.86s` duration, random `flip_x`).
- **Si Kodock (`FrogEvent`):**
  - Spawns periodically (`16s..32s` cooldown normal; `7s..14s` `--fast-demo`; `68%` spawn chance) on one of two spots: `FrogSpot::LeftBoulder` or `FrogSpot::RightDock`.
  - Lifecycle: **Sit (`2.6s..3.6s`)** → **Crouch (`0.28s`)** → **Jump (`0.62s`)** → **Splash (`0.30s`)**.
  - **Clickable Blessing (`GameState::click_frog`):**
    - While perched and unblessed (`frog.is_clickable()`), a subtle blinking golden pixel sparkle appears above Si Kodock with a generous `20×20` hit rect (`UiAction::ClickFrog`).
    - Clicking grants **Frog Blessing (`+15%` Luck for the next 3 catches, persisted in `SaveData.frog_blessing_catches`)** + **`+5 Coins`** + increments `stats.frog_blessings`.
    - Immediately transitions Si Kodock into a joyful crouch-and-splash leap (`frog.elapsed = frog.sit_duration`) and sets `frog.blessed = true` (**anti-double-click guarantee** per visit).
    - Toast: `"Si Kodock! +15% Luck(3x) +5C"`.

---

## 3. Architecture & Code Map
- `src/core/state.rs` — `WeatherKind` (`from_setting`, `next_auto`, `speed_multiplier`), `AmbientWildlife`, `JumpingFishEvent`, `FrogEvent` (`render_pose`, `is_clickable`), `GameState::effective_weather`, `cycle_weather_mode`, `is_frenzy_active`, `total_base_luck`, `click_frog`, and Frenzy/Weather tick loops.
- `src/core/fishing.rs` — `effective_weights_ext` weather multipliers (`CozyRain` `×1.25`, `Misty` `×1.30`).
- `src/renderer/scene.rs` — Breeze wind multiplier (`1.65×`), leaf particles, rain streaks + surface rings, River Frenzy shimmering school & `FRENZY!` badge, `fx_fish_jump`, `fx_frog` + sparkle cue + `UiAction::ClickFrog` hitbox.
- `src/renderer/ui.rs` — Tab 3 Settings `WEATHER` cycle pill (`AUTO`/`SUNNY`/`BREEZY`/`RAIN`/`MISTY`), Companion Card live status badges (`FRENZY`, Frog Blessing remaining charges).

---

## 4. UI / Visual Design & Art Assets
- **Sprites:** `fx_frog` (`16×16`, 4f), `fx_fish_jump` (`16×16`, 4f), `fx_leaf` (`8×8`, 4f), `fx_raindrop` (`8×8`, 1f), plus 4-plane mist assets (`fx_mist_*`).
- **Previews:** `preview/rust_peek_rain_2x.png`, `preview/rust_peek_misty_2x.png`, `preview/rust_peek_frenzy_2x.png`.

---

## 5. Persistence & Backward Compatibility
- `SettingsData.weather_mode: String` (`#[serde(default = "default_weather_mode")]` → `"auto"`).
- `SaveData.frog_blessing_catches: u8` (`#[serde(default)]`) persists remaining Frog Blessing charges across restarts.
- `PlayerStats.frog_blessings: u32` (`#[serde(default)]`) tracks lifetime Si Kodock blessings.

---

## 6. Automated Tests & QA Verification
- `test_weather_species_weights_speed_and_deep_work_auto_rain`
- `test_river_frenzy_activation_and_luck_boost`
- `test_clickable_frog_blessing_and_anti_double_click`

---

## 7. Known Limitations / Future Enhancements
- Future **Phase 4B (Cozy Crafting)** plans charms that synergize directly with Living River mechanics (e.g., *Raindrop Charm* `+10%` Rain Luck, *Frog Bell* higher Si Kodock visit frequency).
- Future **Optional Ambient Audio** could tie soft rainfall and breeze sounds directly to `effective_weather()`.
