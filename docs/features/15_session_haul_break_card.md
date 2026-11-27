# Feature 15 — Cozy Break Session Haul Card

> **Milestone:** Gameplay & Focus Feedback Polish  
> **Status:** Complete, Verified (`37/37` unit tests, `122/122` assets, 0 warnings)  
> **Primary Modules:** `src/core/timer.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/main.rs`

---

## 1. Overview & User Value

Previously, finishing a Pomodoro or Deep Work focus block incremented coins quietly in the background with only a brief toast. **Feature 15** introduces a warm, non-intrusive **Break Session Haul Card** that appears automatically upon entering `Break`, celebrating everything the angler accomplished during that focus session (*e.g.*, `"25m Focus Complete! — 4 Fish, 1 New Species, +30C"` / `"25m Fokus Selesai! — 4 Ikan, 1 Spesies Baru, +30C"`) with **zero extra gameplay bonuses** and zero stress.

---

## 2. Functional Behavior & Rules

- **Pure Session Recap (Zero Extra Bonus):**
  - Tracks catches landed while `TimerPhase::Focus` is active via `SessionHaulTracker`:
    - Total fish/loot caught (`fish_caught`)
    - First-time Fishpedia species discoveries (`new_species`)
    - Coins earned during that session (Quick-Hook bonuses + overflow auto-sell + standard `session_completion_bonus_coins` + calendar focus-block coins if linked — **no additional bonus coins or rewards are added**)
    - Passive bonus crafting materials dropped (`materials_dropped`)
    - Highlight best catch (ranked by `(grade, weight_g)`, falling back to `decor_coffee` when `0` fish were caught)
  - Emits exact `completed_minutes` from `FocusTimer::tick` when transitioning `Focus -> Break`.
- **Consistent Cross-Mode Visibility:**
  - **Expanded Mode (`360×240`):** Renders a cozy parchment summary card (`x=14..346, y=28..141`) in the upper dashboard while keeping the 5-pillar Top Nav Bar, bottom-left Companion Card (live Break clock), and bottom-right Live Diorama (angler sipping coffee) unobstructed. Includes `[x]`, `[NICE!/SIP!]`, and `[OPEN BAG/BUKA TAS]` (1-click jump to `BAG -> FISH`).
  - **Peek Mode (`180×90`):** Renders a compact parchment overlay (`x=8..172, y=18..80`) clear of the top hover toolbar and 4px bottom progress bar, with `[x]` and `[NICE!/SIP!]` dismiss controls.
  - **Collapsed Smart Notch:** Triggers a live Notch summary toast (`"25m Focus Complete!"` / `"4 Fish, 1 New, +30C"`) so the user still gets a gentle celebration even when docked.
- **Zero-Friction Dismissal & Lifecycle:**
  - Dismisses immediately via `[x]`, `[NICE!/SIP!]`, `[OPEN BAG/BUKA TAS]`, or clicking any top navigation tab (`FOCUS | WORLD | BAG | SHOP | SETUP`).
  - Auto-clears when `BreakCompleted` fires, when starting/resetting Focus, or when switching timer modes.
  - Hidden cleanly during **Meeting Stealth**.

---

## 3. Architecture & Code Map

| File | Key Symbols / Changes |
|---|---|
| `src/core/timer.rs` | Extended `TimerEvent::FocusSessionCompleted` with `completed_minutes: u32`. |
| `src/core/state.rs` | Added `SessionHaulTracker`, `SessionHaulSummary`, `GameState::active_session_haul()`, `GameState::dismiss_session_haul()`; wired catch tracking in `handle_catch()` and summary creation/clearing in `tick()`, `toggle_focus()`, `reset_focus()`, `set_timer_mode()`, `start_focus_for_event()`. |
| `src/core/i18n.rs` | Added EN & ID localization strings (`haul_title_suffix`, `haul_fish_lbl`, `haul_new_lbl`, `haul_new_short`, `haul_best_lbl`, `haul_mats_lbl`, `haul_quiet_msg`, `haul_enjoy_break`, `haul_break_short`, `haul_ok_btn`, `haul_bag_btn`). |
| `src/renderer/ui.rs` | Added `UiAction::{DismissSessionHaul, OpenHaulBag}`, `render_session_haul_expanded()`, Companion Card break hint, and tab-click auto-dismiss. |
| `src/renderer/scene.rs` | Added compact Peek Mode Session Haul Card overlay inside `render_diorama()` (strictly opaque `Cozy Riverbank 24` pixels). |
| `src/main.rs` | Added `preview/rust_session_haul_expanded_2x.png`, `preview/rust_session_haul_peek_2x.png`, and `test_session_haul_card_break_summary_no_extra_bonus_and_hard_alpha`. |

---

## 4. Persistence & Backward Compatibility

- **100% Save Compatible:** `SessionHaulTracker` and `SessionHaulSummary` are pure runtime session state — `save.json` schema is untouched.
- **Zero New Assets / Zero New Crates:** Reuses existing fish sprites, `decor_coffee`, and `vfx_sparkle` (`122/122` assets).

---

## 5. Automated Tests & QA Verification

- **`test_session_haul_card_break_summary_no_extra_bonus_and_hard_alpha`** (`src/main.rs`):
  - Verifies catch tracking, new species counting, best catch selection, and strict **zero extra bonus coins** beyond `session_completion_bonus_coins`.
  - Verifies card appears on `Break`, exposes `DismissSessionHaul` & `OpenHaulBag` hit rects, and transitions cleanly to `BAG -> FISH`.
  - Asserts **100% hard binary alpha (`a == 0 || a == 255`)** in both Expanded (`360×240`) and Peek (`180×90`) renders.
- Full test suite: **37/37 passed, 0 failed, 0 warnings**.
- Asset QA: **`python scripts/verify_assets.py` -> 122/122 PASSED, 0 ERRORS**.
