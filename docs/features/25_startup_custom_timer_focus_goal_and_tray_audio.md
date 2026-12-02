# Feature 25 — Windows Startup Toggle, Custom Timer + Focus Goal & Tray Audio Submenu (`v0.2.1`)

> **Status:** Complete & Visually QA'd (`54/54` tests, `0` warnings)
> **Primary Modules:** `src/platform/startup.rs` *(new)*, `src/platform/tray.rs`, `src/platform/windows.rs`, `src/core/timer.rs`, `src/core/state.rs`, `src/audio/music.rs`, `src/renderer/ui.rs`, `src/main.rs`

---

## 1. Overview & User Value

Three high-impact daily-driver polish upgrades (`Jalur 1`) that make Codock effortless to live with every day on Windows:
1. **1-Click `Launch on Windows Startup`:** Pure-Rust `advapi32` HKCU Registry toggle (`SETUP -> GENERAL` and System Tray) — no manual `shell:startup` shortcut required, zero admin rights needed.
2. **Custom Focus Duration + Current Focus Goal:** Inline `TimerMode::Custom` (`10..120m` Focus / `5..30m` Break in `5m` steps) plus a 1-line **Focus Goal** (*"What am I working on?"*) editable from `FOCUS` or the Companion Card, privacy-masked during Meeting Stealth, and automatically recorded into `recent_focus_sessions`.
3. **System Tray Quick Music & Presets + Lo-Fi Musicality Polish:** Native Win32 **`Music & Presets >`** submenu + Quick Tasks/Agenda/Audio entries in the System Tray, alongside richer 3-bank chord progressions, turnaround bass passing notes, and softer hi-hat balance in `src/audio/music.rs`.

---

## 2. Persistence & Backward Compatibility

All new fields carry `#[serde(default)]`:
- `SettingsData`: `custom_focus_minutes` (`35`), `custom_break_minutes` (`5`), `launch_on_startup` (`false`, synced from real HKCU Run key on startup).
- `SaveData`: `focus_goal` (`""`), `recent_focus_sessions: Vec<FocusSessionLog>` (capped to 20 most recent completed sessions).

---

## 3. Verification & Visual QA

- `cargo test`: **54/54 passed, 0 warnings** (includes `test_feature25_startup_custom_timer_focus_goal_and_ui_hard_alpha`).
- `cargo build --release`: **0 warnings**.
- Visually inspected `preview/rust_tab_focus_custom_2x.png`, `preview/rust_tab_focus_2x.png`, and `preview/rust_tab_setup_general_2x.png` — exact 5-row symmetry in `SETUP -> GENERAL`, zero overlap in `FOCUS`, hard binary alpha preserved.
