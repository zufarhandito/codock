# 03 — Google Account, Tasks, Agenda & Drive Cloud Sync

- **Milestone:** Build 2 (Phase 2A)
- **Status:** Complete (`c85dbce`, env fallback added in `d23b222`)
- **Primary Files:** `src/sync/mod.rs`, `src/sync/oauth.rs`, `src/sync/db.rs`, `src/sync/calendar_api.rs`, `src/sync/tasks_api.rs`, `src/sync/drive_save.rs`, `src/sync/profile.rs`, `src/sync/mock.rs`, `src/core/sync_trait.rs`, `src/renderer/account_ui.rs`, `src/renderer/ui.rs`
- **Detailed Spec Reference:** `codock_google_integration_specification.md`

---

## 1. Overview & User Value
Connects Codock directly to a user's real productivity workflow (Google Tasks, Google Calendar Agenda, and Google Drive private cloud backup) while keeping the UI thread 100% responsive, offline-capable, and completely free of `tokio`/`reqwest` bloat.

## 2. Functional Behavior & Rules
- **OAuth 2.0 Desktop Loopback + PKCE (`S256`):**
  - Opens the system browser to Google's consent page, listens on an ephemeral localhost loopback port via `tiny_http`, validates cryptographic `state` and PKCE verifier/challenge (`sha2` + `base64`), and exchanges tokens via `ureq`.
  - Reads OAuth client configuration from `config/google_oauth.json` (gitignored; see `config/google_oauth.example.json`) or environment variable fallback.
  - Tokens are stored securely in the Windows Credential Manager via `keyring` (never stored in plaintext JSON).
  - Supports **granular consent scope parsing** (`openid/profile/email`, Calendar read/write, Tasks read/write, Drive `appDataFolder`) so partial consents degrade gracefully.
- **Pixelated Profile Avatar (`src/sync/profile.rs`):**
  - Downloads user profile photo (PNG/JPEG), center-crops & downscales to `24×24`, and clamps every pixel strictly to the `Cozy Riverbank 24` palette before caching on disk.
- **Local-First SQLite Cache & Offline Outbox (`src/sync/db.rs`):**
  - Dedicated background worker thread (`SyncHandle`) owns a bundled `rusqlite` SQLite database (`sync.db` or isolated `sync_mock.db`).
  - Mutations (create/complete/uncheck tasks, create/edit/delete events) write locally immediately and enqueue into a persistent outbox table; the worker flushes changes to Google when online and resolves conflicts safely without losing dirty local edits.
- **Google Tasks Bidirectional Sync (`src/sync/tasks_api.rs`):**
  - Lists user task lists, syncs tasks into Tab 1 (`FOCUS → TASKS`), and allows toggling completion directly from Codock.
  - **Anti-Double-Reward Ledger:** `claim_external_task_reward(sub, task_id, ts)` records rewarded external task IDs in SQLite scoped by Google account `sub`, ensuring completing a task on phone/desktop grants coins strictly once.
- **Compact Calendar Agenda (`src/sync/calendar_api.rs`, Tab 1 → `AGENDA`):**
  - Displays today's and tomorrow's events with calendar color bars, time badges, live meeting highlight, `MEET` quick-join button (opens `hangoutLink`), and `FOC` 1-click focus starter.
- **Google Drive Cloud Save (`src/sync/drive_save.rs`):**
  - Stores `codock_save.json` in hidden private `appDataFolder`.
  - **Safe Merge Policy (`decide_cloud_merge`):** Compares `updated_at` and offline progress (`total_focus_minutes`), preventing stale cloud saves from wiping higher offline progress, and preserves local `.bak` backup before overwriting.
- **Full Offline Mock Mode (`--mock-google`):**
  - `MockGoogleBackend` (`src/sync/mock.rs`) simulates full sign-in, mock avatar, multiple calendars, events (including live meeting + Meet link), task lists, tasks, and Drive sync with zero network calls.

## 3. UI Surfaces
- **Tab 4 (`USER` / `src/renderer/account_ui.rs`):** Guest connect prompt vs. connected profile card (pixel avatar, email, sync status badge, scope toggles, Sync Now, Open Almanac, Sign Out).
- **Tab 1 (`FOCUS`):** Seamless Local vs. Google Tasks switching + Compact Agenda sub-view.
- **Previews:** `preview/rust_tab_profile_guest_2x.png`, `preview/rust_tab_profile_connected_2x.png`, `preview/rust_tab_gtasks_2x.png`, `preview/rust_tab_agenda_2x.png`.

## 4. Automated Tests
- `test_pkce_s256_vector_and_oauth_state_validation`
- `test_granular_consent_scope_parser`
- `test_sqlite_outbox_enqueue_flush_and_conflict_handling`
- `test_anti_double_reward_external_google_tasks`
- `test_cloud_save_timestamp_merge_and_backup_preservation`
- `test_avatar_pixelation_and_strict_cozy_riverbank_24_clamping`

## 5. Public Distribution Note
End-users do **not** create their own Google Cloud Console Client ID. Public releases ship a single developer-registered Desktop OAuth Client ID (verified for sensitive scopes with Google) or route token exchange through a lightweight broker.
