# Codock Feature Documentation Registry (`docs/features/`)

> **Standing Maintenance Rule (Mandatory for All Developers & AI Agents):**
> Every time a new feature, overhaul, or visual/architectural upgrade is completed in Codock, **create a new numbered feature document here (or update the relevant existing doc)** AND **update the index table below + `PROJECT_CONTEXT.md`** before committing.

---

## Completed Features Index

| # | Feature Document | Milestone | Status | Primary Modules | Key Commit(s) |
|---|---|---|---|---|---|
| 01 | [Desktop Window, CPU Renderer & Art Pipeline](01_desktop_window_and_renderer.md) | Build 1 (MVP) | Complete | `src/platform/windows.rs`, `src/platform/tray.rs`, `src/renderer/mod.rs`, `src/renderer/scene.rs`, `src/storage/mod.rs`, `src/core/i18n.rs` | `c85dbce` |
| 02 | [Focus Timer, Local Tasks & Meeting Stealth](02_focus_timer_and_local_tasks.md) | Build 1 + 2A | Complete | `src/core/timer.rs`, `src/core/state.rs`, `src/renderer/ui.rs` | `c85dbce` |
| 03 | [Google Account, Tasks, Agenda & Drive Cloud Sync](03_google_integration_and_cloud_sync.md) | Build 2 (Phase 2A) | Complete | `src/sync/*`, `src/renderer/account_ui.rs`, `src/renderer/ui.rs` | `c85dbce`, `d23b222` |
| 04 | [Angler's Almanac — Standalone Calendar Window](04_anglers_almanac_calendar.md) | Build 2 (Phase 2B) | Complete | `src/renderer/almanac_ui.rs`, `src/platform/windows.rs`, `src/sync/calendar_api.rs` | `d23b222` |
| 05 | [Fishing Core, 12 Species, Trophy Grades & Fishpedia](05_fishing_core_trophy_and_fishpedia.md) | Build 3 (Phase 3A) | Complete | `src/core/fishing.rs`, `src/core/economy.rs`, `src/renderer/scene.rs`, `src/renderer/ui.rs` | `f0191cc` |
| 06 | [Living River: Weather, River Frenzy & Clickable Si Kodock](06_living_river_weather_frenzy_and_frog.md) | Build 3 (Phase 3B) | Complete | `src/core/fishing.rs`, `src/core/state.rs`, `src/renderer/scene.rs`, `src/renderer/ui.rs` | `905292c` |
| 07 | [Daily Fishing Orders & Gear Progression (Baits, Rods, Boats, Baskets)](07_daily_orders_and_gear_progression.md) | Build 3 (Phase 3B) | Complete | `src/core/economy.rs`, `src/core/config.rs`, `data/game_config.json`, `src/renderer/ui.rs` | `905292c` |
| 08 | [4-Plane Reusable Translucent Depth Mist & Aerial Haze VFX](08_translucent_depth_mist_vfx.md) | Visual Polish | Complete | `src/renderer/mod.rs`, `src/renderer/scene.rs`, `scripts/art_fish_props.py` | `6e34f55` |
| 09 | [Magnetic Multi-Edge Smart Notch & 3-Side Lush Biome Redesign](09_magnetic_multi_edge_notch.md) | UX / Visual Upgrade | Complete | `src/core/dock.rs`, `src/renderer/notch_ui.rs`, `src/platform/windows.rs`, `scripts/art_foliage.py` | `a97a55e`, `9d4f08c`, `35033c3` |
| 10 | [RPG Visual Grid Bag, Tackle Bench Crafting & Live Custom Diorama](10_rpg_bag_crafting_and_custom_diorama.md) | Phase 4 (4A+4B+4C) | Complete | `src/core/crafting.rs`, `src/core/state.rs`, `src/core/economy.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `scripts/art_crafting.py` | `7f61109` |
| 11 | [Multi-Biome Foundation, Anti-P2W Parity, `WORLD` Tab & Bamboo Mist Gorge V3](11_multi_biome_world_and_bamboo_gorge.md) | Phase 5 (5A+5B V3) | Complete | `src/core/biome.rs`, `src/core/config.rs`, `src/core/fishing.rs`, `src/core/economy.rs`, `src/core/state.rs`, `src/renderer/mod.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/ui.rs`, `scripts/art_bamboo_gorge.py`, `scripts/art_nature_modular.py` | *(prior)* |
| 12 | [Biome 3 — Coral Cove (*Teluk Karang*)](12_coral_cove_biome.md) | Phase 6 | Complete | `src/renderer/coral_cove.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/ui.rs`, `src/core/biome.rs`, `src/core/fishing.rs`, `data/game_config.json`, `scripts/art_coral_cove.py` | `bcb312f` |
| 13 | [Pure-Rust Procedural Cozy Audio Engine](13_cozy_procedural_audio.md) | Audio Engine | Complete | `src/audio/synth.rs`, `src/audio/mod.rs`, `src/core/state.rs`, `src/platform/windows.rs`, `src/platform/tray.rs`, `src/renderer/scene.rs`, `src/renderer/ui.rs`, `scripts/art_fish_props.py` | `c43674e` |
| 14 | [Menu UX Overhaul & 5-Pillar Re-Categorization](14_menu_ux_five_pillar_redesign.md) | UX Architecture | Complete | `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/ui.rs`, `src/renderer/account_ui.rs`, `src/main.rs` | `c43674e` |
| 15 | [Cozy Break Session Haul Card](15_session_haul_break_card.md) | Gameplay Polish | Complete | `src/core/timer.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/main.rs` | `c43674e` |
| 16 | [Modular Paper-Doll Wardrobe, Skin/Hair Studio & Outfit Boutique](16_modular_wardrobe_boutique.md) | Character Customization | Complete | `src/core/wardrobe.rs`, `src/renderer/wardrobe.rs`, `src/core/crafting.rs`, `src/core/state.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/renderer/ui.rs`, `scripts/art_crafting.py` | `c43674e` |
| 17 | [Interactive Global Archipelago World Map](17_global_archipelago_world_map.md) | World Atlas UX | Complete | `src/renderer/world_map.rs`, `src/renderer/ui.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `scripts/art_world_map.py` | `d3c00cd` |
| 18 | [Cozy Living Desktop Pack (Focus Streak & Weekly Chart, Soundscape Mixer, Si Kodock Micro-Behaviors & CPU Cozy Lighting)](18_cozy_living_desktop_pack.md) | Living Desktop UX | Complete | `src/core/state.rs`, `src/core/dock.rs`, `src/core/i18n.rs`, `src/audio/synth.rs`, `src/renderer/ui.rs`, `src/renderer/notch_ui.rs`, `src/renderer/scene.rs` | *(current)* |
| 19 | [Biome 4 — Maple Vale (*Lembah Maple*): Tall Asymmetrical Autumn Village (`180×135`) & Roaming Wildlife](19_maple_vale_autumn_biome.md) | Phase 7 (Biome 4) | Complete | `src/renderer/maple_vale.rs`, `src/core/biome.rs`, `src/core/dock.rs`, `src/core/state.rs`, `src/audio/synth.rs`, `src/renderer/notch_ui.rs`, `src/renderer/world_map.rs`, `scripts/art_maple_vale.py` | `82005c5` |
| 20 | [Multi-Monitor Edge Snapping, Angler's Almanac UX Polish, Extended Focus History & Maple Vale Wildlife Micro-Interactions](20_multi_monitor_almanac_history_and_maple_pets.md) | Ergonomics & Cozy Polish | Complete | `src/core/dock.rs`, `src/core/state.rs`, `src/platform/windows.rs`, `src/renderer/almanac_ui.rs`, `src/renderer/ui.rs`, `src/renderer/maple_vale.rs` | `0e110ea` |
| 21 | ["The Old Angler's Journal" — Guided 4-Chapter Story, Grandpa's Letters, Cozy Bundles & Fishpedia Habitat Clues](21_anglers_journal_quests_and_bundles.md) | Core Gameplay Progression | Complete | `src/core/journal.rs`, `src/core/biome.rs`, `src/core/state.rs`, `src/sync/drive_save.rs`, `src/renderer/ui.rs`, `src/renderer/world_map.rs`, `src/core/wardrobe.rs`, `src/renderer/wardrobe.rs`, `scripts/art_crafting.py` | *(current)* |
| 22 | [Icon-First UI Overhaul, Expanded Hover Tooltips & Desktop Ergonomics](22_icon_first_ux_tooltips_and_ergonomics.md) | UX & Ergonomics Overhaul | Complete | `src/renderer/icons.rs`, `src/renderer/ui.rs`, `src/platform/windows.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/account_ui.rs` | *(current)* |
| 23 | [Release Pipeline, Embedded Si Kodock App Icon & One-Click Auto-Updater](23_release_pipeline_icon_and_auto_updater.md) | Distribution & Auto-Update | Complete | `src/updater/mod.rs`, `scripts/make_app_icon.py`, `build.rs`, `assets/app_icon.ico`, `scripts/package_release.ps1`, `.github/workflows/release.yml`, `.agents/skills/riliskan/SKILL.md` | `2da18e0` |
| 24 | [Cozy Audio & Lo-Fi Studio + 1-Click Quick Productivity Popovers](24_lofi_audio_studio_and_quick_productivity_popovers.md) | `v0.2.0` Productivity & Audio | Complete | `src/audio/music.rs`, `src/audio/synth.rs`, `src/core/state.rs`, `src/renderer/icons.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/platform/windows.rs` | `be38cce` |
| 25 | [Windows Startup Toggle, Custom Timer + Focus Goal & Tray Audio Submenu](25_startup_custom_timer_focus_goal_and_tray_audio.md) | `v0.2.1` Daily-Driver Polish | Complete | `src/platform/startup.rs`, `src/platform/tray.rs`, `src/platform/windows.rs`, `src/core/timer.rs`, `src/core/state.rs`, `src/audio/music.rs`, `src/renderer/ui.rs` | *(current)* |
| 26 | [Biome 5 — Frostpine Valley (*Lembah Pinus Salju*): 4-Layer Misty Pines, Bank-Seated Angler & Pettable Winter Wildlife](26_frostpine_valley_biome.md) | `v0.3.0` Biome 5 | Complete | `src/renderer/frostpine_valley.rs`, `src/core/biome.rs`, `src/core/journal.rs`, `src/core/state.rs`, `src/core/crafting.rs`, `src/renderer/notch_ui.rs`, `src/renderer/world_map.rs`, `src/audio/synth.rs`, `src/audio/music.rs`, `scripts/art_frostpine_valley.py` | `a9b9208` |
| 27 | [Cozy Room Multiplayer (Phase M1: Modul A — Host + 3 Guests, Free Biome Visiting, Ephemeral RAM Chat & Standalone VPS Server)](27_multiplayer_cozy_room_and_server.md) | Phase M1 (Modul A) | Complete | `src/net/*`, `src/renderer/multiplayer.rs`, `src/renderer/wardrobe.rs`, `src/renderer/ui.rs`, `src/renderer/icons.rs`, `src/core/fishing.rs`, `src/core/state.rs`, `src/platform/windows.rs`, `server/*`, `.github/workflows/server_build.yml` | `7d7ce85` |
| 28 | [Official Codock Website (`web/`, Astro 5 + 7-Layer Animated Maple Vale Hero & Cloudflare Pages)](28_official_astro_website.md) | Web Presence (`distnc.my.id`) | Complete | `web/*`, `scripts/art_web_hero_maple.py`, `server/src/main.rs` | *(current)* |

---

## Standard Feature Document Template

When adding a new feature (`09_<feature_slug>.md`, etc.), include these sections:
1. **Overview & User Value** (what it does & why it fits Codock's cozy zero-stress ethos)
2. **Functional Behavior & Rules** (exact mechanics, numbers, states, edge cases)
3. **Architecture & Code Map** (exact Rust files, structs/functions, config keys, assets)
4. **UI / Visual Design & Art Assets** (layout coordinates, sprites, preview PNGs)
5. **Persistence & Backward Compatibility** (`SaveData` / SQLite / `serde(default)` details)
6. **Automated Tests & QA Verification** (test names in `src/main.rs`, asset checks, RAM impact)
7. **Known Limitations / Future Enhancements**
