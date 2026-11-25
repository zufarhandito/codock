# CODOCK — GOOGLE ECOSYSTEM INTEGRATION SPECIFICATION (BUILD 2)

**App Name:** Codock  
**Phase:** Build 2 — Google Account, 100% Two-Way Calendar, Google Tasks & Cloud Save  
**Companion Documents:** `ART_DESIGN_SYSTEM.md` & `CODOCK_MVP_SPEC.md` (MUST be read alongside this spec)  
**Target Platforms:** Windows 10/11, macOS (Apple Silicon & Intel), Linux (X11 & Wayland)

---

## 1. Objectives & Architectural Guardrails

Build 2 upgrades Codock from an offline MVP into a **Guest-First, Zero-Backend Google Productivity Companion**. Users can still run Codock completely offline, or click **"Connect Google"** once to unlock their Angler Profile, full 100% two-way Google Calendar sync, two-way Google Tasks sync, and free cross-device Cloud Save.

### Non-Negotiable Constraints
1. **Zero Backend Server:** All OAuth flows and REST API calls run directly between the user's desktop and Google APIs.
2. **Strict Lightweight Footprint:**
   - **Target RAM (with Sync active):** `15 - 30 MB` (Hard ceiling: `< 40 MB`).
   - **NO Heavy Async Runtime:** Do **NOT** add `tokio` or `reqwest` multi-threaded async pools. Use **1 dedicated `std::thread` background sync worker** with lightweight synchronous HTTP (`ureq` with `rustls`) communicating with the UI/game loop via `std::sync::mpsc` channels.
   - **Never Block the Game Loop:** All network I/O, SQLite writes, and OAuth callbacks MUST run off the main render/event thread.
3. **Offline-First Resilience:** The UI always reads from and writes to the local SQLite cache (`codock_sync.db`) instantly. When offline, edits are queued locally and automatically flushed to Google once connectivity returns.
4. **Strict Visual Consistency:** All new UI (Account Card, Agenda, Angler's Almanac calendar window) MUST follow `ART_DESIGN_SYSTEM.md` (`Cozy Riverbank 24` palette, nearest-neighbor scaling, 1px `#241F2B` outlines, crisp pixel UI).
5. **Multi-Account Ready Schema:** Build 2 exposes **1 primary connected Google account** in the UI, but all tokens and database rows MUST be keyed by Google's unique `sub` (Subject ID) so multi-account support can be added later without schema migration.

---

## 2. Recommended Rust Dependencies (Minimal Bloat)

Add only lightweight crates to `Cargo.toml`:
* **HTTP Client:** `ureq` (sync, small binary, TLS via `rustls`)
* **OAuth Loopback Server:** `tiny_http` (spun up ephemerally ONLY during login, shut down immediately after capturing callback)
* **PKCE & Hashing:** `sha2`, `base64`, `getrandom` (for `code_verifier` & `code_challenge` `S256`)
* **Browser Launcher:** `open` (launches default OS browser for Google login & Google Meet links)
* **Secure Token Storage:** `keyring` (Windows Credential Manager, macOS Keychain, Linux Secret Service / libsecret)
* **Local-First Cache DB:** `rusqlite` (with `bundled` feature for zero external OS library headaches)

---

## 3. Google OAuth 2.0 Authentication & Account Flow

### A. OAuth Configuration (Externalized — Never Hardcode Secrets)
Read OAuth client credentials from `config/google_oauth.json` (or compile-time env vars `CODOCK_GOOGLE_CLIENT_ID` / optional `CODOCK_GOOGLE_CLIENT_SECRET` for Desktop OAuth clients):
```json
{
  "client_id": "YOUR_DESKTOP_CLIENT_ID.apps.googleusercontent.com",
  "client_secret": "OPTIONAL_DESKTOP_CLIENT_SECRET_IF_REQUIRED_BY_GOOGLE"
}
```
*Note: Include a template `config/google_oauth.example.json` and ensure `config/google_oauth.json` is listed in `.gitignore`.*

### B. Requested Scopes (100% Free Tier — Zero Restricted / CASA Scopes)
Request these exact scopes during OAuth consent:
1. `openid email profile` *(Non-sensitive)* — User's `sub`, display name, email, and avatar URL.
2. `https://www.googleapis.com/auth/calendar.calendarlist.readonly` *(Sensitive, free)* — List user's calendars, names, colors, and timezones.
3. `https://www.googleapis.com/auth/calendar.events` *(Sensitive, free)* — Full 100% two-way read/create/update/delete for calendar events.
4. `https://www.googleapis.com/auth/tasks` *(Sensitive, free)* — Full two-way read/create/complete/delete for Google Tasks.
5. `https://www.googleapis.com/auth/drive.appdata` *(Non-sensitive, free)* — Hidden app-only folder for free Cloud Save (`codock_save.json`).

**Explicitly Forbidden:** Do NOT request Gmail scopes or broad Google Drive (`drive`) scopes.

### C. Login Flow (OAuth 2.0 Loopback + PKCE)
1. User clicks **"Connect Google"** in the Account menu.
2. Sync worker generates a cryptographically random `state` and PKCE `code_verifier` + `S256` `code_challenge`.
3. Worker binds `tiny_http` to `127.0.0.1:0` (ephemeral free port) and opens the default OS browser to Google's authorization URL with `redirect_uri=http://127.0.0.1:<port>/callback`, `access_type=offline`, and `prompt=consent`.
4. Upon user approval, `tiny_http` receives `code` and verifies `state`, serves a cozy branded HTML response (`"Codock is connected! You can close this tab."`), and immediately shuts down the local HTTP server.
5. Worker exchanges `code` + `code_verifier` at `https://oauth2.googleapis.com/token`.
6. **Granular Consent Handling (CRITICAL):** Parse the returned `scope` string from Google's token response. Users can uncheck individual scopes on Google's consent screen! Store `granted_scopes` per account:
   - If Calendar scope is missing -> disable Calendar sync cleanly and show `"Permission not granted (Reconnect to enable)"` without crashing.
   - Same graceful check for Tasks and Drive AppData.
7. Store `refresh_token` securely in OS Keyring under service `"codock-google"` and key `sub`. Keep `access_token` in memory only and auto-refresh 5 minutes before expiry.

### D. Disconnect / Sign Out Flow
When user clicks **"Disconnect Account"**:
1. Attempt best-effort token revocation via `https://oauth2.googleapis.com/revoke`.
2. Delete `refresh_token` from OS Keyring.
3. Clear cached profile, Google Calendar rows, and synced Google Tasks rows from `codock_sync.db`.
4. **Preserve Local Game Progress:** Coins, caught fish, rod upgrades, local tasks, and focus stats in `save_data.json` MUST remain untouched.

---

## 4. Feature Modules

### Module 1: Account Menu ("Angler Card")
Add an **Account** section (or dedicated 4th tab `[Profile]` in the `360x240` Expanded panel):
* **Logged Out State:** Clean cozy card explaining benefits (Calendar Sync, Tasks -> Star Bait, Cloud Save) + **"Connect Google"** button.
* **Logged In State:**
  - **Pixelated Avatar (`24x24 px`):** Download the user's Google profile photo once, downscale via nearest-neighbor, and **quantize colors directly to `Cozy Riverbank 24`** with a 1px `#241F2B` frame (fallback to `char_angler` portrait or user toggle to use Frog/Angler mascot instead).
  - **Identity:** Display name + email (automatically masked as `a***@gmail.com` when **Privacy / Meeting Stealth Mode** is active).
  - **Sync Status Indicator:** Colored pixel LED + label:
    - `Sage Leaf` (`#79A368`): `Synced (2m ago)`
    - `Amber Gold` (`#F0B954`): `Syncing...`
    - `Muted Stone` (`#636073`): `Offline (N queued)`
    - `Soft Berry` (`#B55068`): `Auth Expired — Reconnect`
  - **Feature Toggles:** Independent ON/OFF switches for **Calendar Sync**, **Tasks Sync**, **Auto-Focus from Calendar**, and **Cloud Save**.
  - **Action Buttons:** `[Sync Now]` and `[Disconnect]`.

---

### Module 2: 100% Two-Way Google Calendar Sync & "Angler's Almanac"

#### Sync Engine Strategy
1. **Calendar List Sync:** Fetch `/calendar/v3/users/me/calendarList` on startup and every 30 minutes. Store calendar ID, summary, primary flag, timezone, and mapped palette accent color. Users can toggle visibility per calendar.
2. **Sliding Window Event Sync (`singleEvents=true`):**
   - Fetch events across a rolling window of **`-30 days` to `+90 days`** from today using `singleEvents=true&orderBy=startTime`.
   - Using `singleEvents=true` lets Google accurately expand complex recurring rules (`RRULE`), exceptions, and timezone DST transitions server-side without bloating the Rust binary.
   - Store normalized events in `codock_sync.db` (`calendar_events` table) including: `event_id`, `recurring_event_id`, `calendar_id`, `summary`, `description`, `location`, `start_iso`, `end_iso`, `is_all_day`, `status`, `hangout_link` (Google Meet URL), `etag`, `updated_at`.
3. **Smart Polling (Near Real-Time Without Server):**
   - Background worker syncs every **3 minutes** while online.
   - Triggers an immediate background sync whenever the user opens the Almanac window, finishes editing/creating an event, or clicks `[Sync Now]`.
4. **Two-Way CRUD & Offline Mutation Queue:**
   - Creating, editing (title, date/time, description, calendar target), rescheduling, or deleting an event in Codock immediately updates local SQLite (so UI updates in `< 16ms`) and appends an operation to `sync_outbox`.
   - Background worker flushes `sync_outbox` sequentially using Google Calendar REST `POST`, `PATCH`, and `DELETE`.
   - **Recurring Event Edits:** When editing/deleting an instance with `recurring_event_id`, prompt simply: `[This Event Only]` or `[All Events in Series]`.
   - **Conflict Resolution:** Last-write-wins with `etag` check; if Google returns `409`/`412`, re-fetch latest server version and surface a subtle non-intrusive toast in the Almanac.

#### Two-Tier Calendar UI
1. **Compact Agenda inside `360x240` Expanded Panel:**
   - Displays **Today & Tomorrow's chronological timeline** with time blocks, calendar color dot, `[Join Meet]` mini-button (if `hangout_link` exists), and `[Focus]` button to start a Codock focus session sized to the remaining duration of that event.
   - Includes a quick `[+ Event]` shortcut and an **`[Open Almanac]`** button.
2. **Full Calendar Window — "Angler's Almanac" (`720x480` logical or `2x` scalable window):**
   - Opens on demand as a cozy pixel-journal desktop window (standard draggable window, closes cleanly back to the `180x90` widget without quitting Codock, releases its pixel buffer on close to reclaim RAM!).
   - **Views:**
     - **Month Grid:** Clean 7-column calendar showing event dots/bars + **Codock Focus Stamps** (tiny fish/star pixel stamp on days with completed focus sessions).
     - **Week Schedule:** 7-day hourly timeline showing color-coded event blocks; click empty slot to create an event, click existing block to view/edit/delete.
     - **Event Editor Modal:** Title, Calendar dropdown, All-Day toggle, Date, Start/End Time, Description, `[Save]` / `[Delete]` / `[Open Meet]`.
   - **Left/Top Sidebar:** Calendar filter checkboxes (Personal, Work, Holidays, etc.) + Month navigation + `[Today]` + `[+ New Event]`.

#### Calendar -> Gameplay Integration
* **Focus Block Auto-Fishing:** If an active calendar event's title contains user-configurable keywords (default: `focus`, `deep work`, `coding`, `study`, `belajar`, `kerja`), Codock can automatically start a Focus Session matching the event's end time (toggleable in settings).
* **Meeting Auto-Break & Stealth:** If an active event has a `hangout_link`/video call or matches meeting keywords (`meeting`, `sync`, `standup`, `call`, `1:1`), character automatically switches to `char_angler_break_32x32.png` (sipping coffee), mutes SFX, and optionally masks private task/email text.
* **Completed Focus Block Reward:** Finishing a calendar-linked focus block awards an **Almanac Stamp** on that day + **+1 `bait_star`** + **+15 Coins**.

---

### Module 3: Two-Way Google Tasks Sync
Implement the `ProductivitySyncProvider` trait defined in `CODOCK_MVP_SPEC.md` (`src/core/sync_trait.rs`):
1. Fetch user's Task Lists (`/tasks/v1/users/@me/lists`) and tasks (`/tasks/v1/lists/{tasklist}/tasks?showCompleted=true&showHidden=false`).
2. Allow user in the **Tasks Tab (`360x240`)** to switch between `Local Tasks` and any synced Google Task List (default: primary `"My Tasks"`).
3. Two-way actions: Add task, edit title, check/uncheck completed, delete task — all written locally first and flushed via `sync_outbox`.
4. **Anti-Double-Reward Gameplay Hook:**
   - Track rewarded Google Task IDs in `rewarded_external_tasks` table (`account_sub`, `external_task_id`, `rewarded_at`).
   - Whenever a task transitions to `completed` (whether checked inside Codock OR checked on the user's phone and pulled during sync!), award **+1 `bait_star`** and **+5 Coins** exactly once per unique `external_task_id`, and trigger a subtle `vfx_sparkle` over the angler!

---

### Module 4: Free Cloud Save (`drive.appdata`)
* **Remote File:** Single JSON file named `codock_save_v1.json` inside Google Drive's hidden `appDataFolder` space (`/drive/v3/files?spaces=appDataFolder`).
* **Upload Triggers:** Debounced upload (max once every 2 minutes) after focus session completion, fish sale, upgrade purchase, or graceful app exit.
* **Download & Smart Merge on Startup / New Device:**
  - Compare `updated_at` timestamp and `total_focus_minutes` between local `save_data.json` and cloud `codock_save_v1.json`.
  - If cloud is newer (or local is fresh default state), pull cloud save and backup the previous local file as `save_data.backup.json` before replacing.
  - If local has higher progress while offline, push local to cloud once reconnected. Never silently wipe user progress.

---

## 5. Local Database Schema (`codock_sync.db`)

Store inside OS user data directory (`codock/codock_sync.db`) using SQLite WAL mode for fast, crash-safe access:

```sql
CREATE TABLE IF NOT EXISTS google_accounts (
    sub TEXT PRIMARY KEY,
    email TEXT NOT NULL,
    display_name TEXT NOT NULL,
    avatar_url TEXT,
    avatar_pixel_path TEXT,
    granted_scopes TEXT NOT NULL, -- space-separated granted scopes
    last_sync_at INTEGER,
    is_active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS calendars (
    calendar_id TEXT NOT NULL,
    account_sub TEXT NOT NULL,
    summary TEXT NOT NULL,
    background_color TEXT,
    is_primary INTEGER NOT NULL DEFAULT 0,
    is_visible INTEGER NOT NULL DEFAULT 1,
    access_role TEXT NOT NULL, -- owner, writer, reader
    PRIMARY KEY (account_sub, calendar_id)
);

CREATE TABLE IF NOT EXISTS calendar_events (
    local_id TEXT PRIMARY KEY,
    google_event_id TEXT,
    recurring_event_id TEXT,
    account_sub TEXT NOT NULL,
    calendar_id TEXT NOT NULL,
    summary TEXT NOT NULL,
    description TEXT,
    location TEXT,
    start_iso TEXT NOT NULL,
    end_iso TEXT NOT NULL,
    is_all_day INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'confirmed',
    hangout_link TEXT,
    etag TEXT,
    updated_at TEXT,
    is_dirty INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS task_lists (
    list_id TEXT NOT NULL,
    account_sub TEXT NOT NULL,
    title TEXT NOT NULL,
    PRIMARY KEY (account_sub, list_id)
);

CREATE TABLE IF NOT EXISTS google_tasks (
    local_id TEXT PRIMARY KEY,
    google_task_id TEXT,
    account_sub TEXT NOT NULL,
    list_id TEXT NOT NULL,
    title TEXT NOT NULL,
    notes TEXT,
    due_iso TEXT,
    completed INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT,
    is_dirty INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS rewarded_external_tasks (
    account_sub TEXT NOT NULL,
    external_task_id TEXT NOT NULL,
    rewarded_at INTEGER NOT NULL,
    PRIMARY KEY (account_sub, external_task_id)
);

CREATE TABLE IF NOT EXISTS sync_outbox (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_sub TEXT NOT NULL,
    entity_type TEXT NOT NULL, -- 'calendar_event' | 'google_task'
    operation TEXT NOT NULL,   -- 'create' | 'update' | 'delete'
    local_id TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    retry_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);
```

---

## 6. Architecture Layout Additions (`src/sync/`)

Extend the existing workspace cleanly without breaking offline MVP modules:
```text
src/
├── sync/
│   ├── mod.rs            # SyncWorker thread, mpsc command/event enums, smart polling loop
│   ├── oauth.rs          # PKCE S256, tiny_http ephemeral loopback, token refresh/revoke, keyring
│   ├── profile.rs        # Userinfo fetch + nearest-neighbor Cozy Riverbank 24 avatar pixelizer
│   ├── calendar_api.rs   # Google Calendar v3 REST client (list, sliding window, CRUD)
│   ├── tasks_api.rs      # Google Tasks v1 REST client implementing ProductivitySyncProvider
│   ├── drive_save.rs     # Google Drive appDataFolder upload/download/merge
│   ├── db.rs             # SQLite WAL cache & sync_outbox persistence
│   └── mock.rs           # Full offline simulator for `--mock-google` testing
└── renderer/
    ├── account_ui.rs     # Angler Card UI inside 360x240 panel
    └── almanac_ui.rs     # Full-view Month/Week Calendar & Event Editor window (720x480)
```

---

## 7. Built-In Mock Mode & Agent Verification Checklist

Because the user wants to inspect the **running result and UI immediately** (even before finishing Google Cloud Console setup), implement a `--mock-google` CLI flag alongside the real Google implementation.

### `--mock-google` Mode Behavior
* Clicking **"Connect Google"** immediately simulates a logged-in account (`"Codock Angler"`, `angler@example.com`) with a pixelated avatar.
* Pre-populates realistic multi-calendar events (including a `"Deep Work: Coding"` Focus Block, a `"Team Standup"` with a Meet link, and weekend events) plus sample Google Tasks.
* All two-way CRUD actions (creating/editing/deleting events in Angler's Almanac, checking tasks for `bait_star`, toggling calendars, simulating offline queue & reconnect) work end-to-end against real `codock_sync.db`.

### Mandatory Verification Before Handoff
1. **Clean Release Build:** `cargo build --release` passes with zero errors and no `tokio`/heavy async dependencies added.
2. **Automated Tests (`cargo test`):**
   - PKCE `S256` challenge vector & OAuth state validation test.
   - Granular consent parser (handles partial scopes safely without panic).
   - SQLite `sync_outbox` enqueue -> flush -> conflict handling test.
   - Anti-double-reward check for Google Tasks completed externally.
   - Cloud Save timestamp merge & backup preservation test.
   - Avatar pixelation & strict `Cozy Riverbank 24` palette clamping test.
3. **RAM Check:** Verify idle widget RAM remains within target (`< 35-40 MB`) and that closing the **Angler's Almanac** window drops its framebuffer memory cleanly.
4. **User Handoff Summary:** Provide:
   - Exact command to test immediately with `--mock-google --fast-demo`.
   - Step-by-step 5-line guide for where to drop `config/google_oauth.json` to switch from mock mode to live Google sync.