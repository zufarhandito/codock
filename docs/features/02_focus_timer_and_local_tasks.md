# 02 — Focus Timer, Local Tasks & Meeting Stealth

- **Milestone:** Build 1 (MVP) + Build 2 Phase 2A (Meeting Stealth)
- **Status:** Complete (`c85dbce`)
- **Primary Files:** `src/core/timer.rs`, `src/core/state.rs`, `src/renderer/ui.rs`

---

## 1. Overview & User Value
Drives the core productivity loop of Codock: while the user focuses in a Pomodoro or Deep Work block, the angler automatically fishes in the background; when the timer transitions to Break, the angler takes a cozy coffee break. Completing focus sessions and checking off tasks awards coins to fuel fishing progression.

## 2. Functional Behavior & Rules
- **Timer Presets (`TimerPreset`):**
  - `Pomodoro`: 25 min Focus / 5 min Break (`60s` / `20s` under `--fast-demo`).
  - `DeepWork`: 50 min Focus / 10 min Break (also triggers automatic `CozyRain` weather in `AUTO` weather mode).
  - `Custom`: User-adjustable focus/break durations.
- **Session Completion Rewards:**
  - Finishing a Focus phase automatically transitions to Break, increments `stats.sessions_completed` and `stats.total_focus_minutes`, and awards `session_completion_bonus_coins` (`20C` in `data/game_config.json`).
  - Progress bar renders cleanly along the bottom edge of the diorama in Peek Mode and inside the Companion Card in Expanded Mode.
- **Local Task List (Tab 1 `FOCUS` → `TASKS`):**
  - Supports adding new local tasks (inline text input), scrolling, toggling completion, and deleting tasks.
  - **Anti-Double-Farming Guarantee:** Each local task stores `rewarded: bool`. Checking off a task grants `task_reward_coins` (`5C`) **strictly once**; unchecking and re-checking never awards coins again.
- **Meeting Stealth Auto-Pause:**
  - When connected to Google Calendar (or `--mock-google`) and a live meeting is active while `SettingsData.meeting_stealth_enabled` is on, Codock automatically pauses focus fishing and dims distractions until the meeting finishes.
- **Event Focus (`FOC`):**
  - Users can start a focus block directly tied to a Calendar Agenda event from Tab 1 (`AGENDA` sub-view).

## 3. UI & Controls
- **Tab 1 (`FOCUS`):** Sub-view switcher `[TASKS]` | `[AGENDA]`, preset buttons (`25/5`, `50/10`, `CUST`), Play/Pause & Skip controls, inline task input bar, scrollable task list with checkboxes.
- **Peek Mode Quick Controls:** Top-right compact countdown clock, Pause/Resume button, and Expand button.

## 4. Persistence
- Persisted in `SaveData.tasks` (`Vec<LocalTask>`), `SaveData.stats` (`total_focus_minutes`, `sessions_completed`), and `SaveData.settings` (`focus_preset`, `custom_focus_mins`, `custom_break_mins`, `meeting_stealth_enabled`).

## 5. Automated Tests
- `test_focus_timer_transition_and_bonus_coins`
- `test_task_reward_once_and_no_double_farming`
