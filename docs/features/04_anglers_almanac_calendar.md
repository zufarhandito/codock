# 04 — Angler's Almanac (Standalone Compact Calendar Window)

- **Milestone:** Build 2 (Phase 2B)
- **Status:** Complete (`d23b222`) — *flagged for future live-Google UX supervision/refinement*
- **Primary Files:** `src/renderer/almanac_ui.rs`, `src/platform/windows.rs` (`AlmanacWindow`), `src/core/state.rs`, `src/sync/calendar_api.rs`

---

## 1. Overview & User Value
Provides a dedicated, cozy 16-bit parchment calendar window (`460×340` logical px) launched on demand from Tab 4 (`USER`), Tab 1 (`AGENDA`), or the Windows System Tray — letting users inspect their Month/Week schedule and create/edit/delete Google Calendar events without opening a heavy browser tab.

## 2. Functional Behavior & Rules
- **Independent Layered Win32 Window (`AlmanacWindow`):**
  - Has its own `Framebuffer`, `DibSurface`, hit-test list (`AlmanacHitRect`), drag bar, and close button; shares `GameState` & `SyncHandle` with the main taskbar companion.
- **Views Supported:**
  - **Month Grid View:** 7-column calendar grid with month navigation (`<` / `>` / `TODAY`), today highlight, event indicator pips colored by calendar, and side Day Inspector listing selected date's events.
  - **5-Day Week Timeline View:** Compact workweek hourly schedule showing time-blocked events with calendar color bars.
- **Inline Event Editor Modal:**
  - Create new events or edit existing events (title, date, start/end time, all-day toggle, target calendar picker, description, delete).
  - Validates event drafts cleanly (non-empty title, valid date/time range `end > start`).
- **Recurring Event Safety Dialog:**
  - Editing or deleting a recurring event series triggers a confirmation prompt so users never accidentally wipe an entire recurring series.
- **Calendar Visibility Toggles:**
  - Left/top calendar legend allows showing/hiding individual synced Google calendars dynamically.

## 3. UI & Previews
- Rendered strictly in `Cozy Riverbank 24` parchment/wood 9-slice UI style using the same CPU `Framebuffer` + 5×7 pixel font.
- **Previews:** `preview/rust_almanac_month_2x.png`, `preview/rust_almanac_week_2x.png`, `preview/rust_almanac_editor_2x.png`.

## 4. Automated Tests
- `test_almanac_calendar_math_and_event_draft_validation`
- `test_almanac_recurring_event_confirm_and_visibility_toggle`

## 5. Notes for Future Polish
- User specifically noted that Angler's Almanac should receive interactive UX supervision/polishing during real-world Google Calendar usage (scroll ergonomics, keyboard shortcuts, recurring single-instance vs. series UX).
