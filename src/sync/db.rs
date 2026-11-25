//! Local-first SQLite WAL cache (`codock_sync.db`) & offline mutation outbox.
//! All account-scoped rows are keyed by Google `sub` (Subject ID) so multi-account
//! support can be added later without schema migration.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GoogleAccountRow {
    pub sub: String,
    pub email: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub avatar_pixel_path: Option<String>,
    pub granted_scopes: String,
    pub last_sync_at: Option<i64>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CalendarRow {
    pub calendar_id: String,
    pub account_sub: String,
    pub summary: String,
    pub background_color: Option<String>,
    pub is_primary: bool,
    pub is_visible: bool,
    pub access_role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CalendarEventRow {
    pub local_id: String,
    pub google_event_id: Option<String>,
    pub recurring_event_id: Option<String>,
    pub account_sub: String,
    pub calendar_id: String,
    pub summary: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start_iso: String,
    pub end_iso: String,
    pub is_all_day: bool,
    pub status: String,
    pub hangout_link: Option<String>,
    pub etag: Option<String>,
    pub updated_at: Option<String>,
    pub is_dirty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskListRow {
    pub list_id: String,
    pub account_sub: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GoogleTaskRow {
    pub local_id: String,
    pub google_task_id: Option<String>,
    pub account_sub: String,
    pub list_id: String,
    pub title: String,
    pub notes: Option<String>,
    pub due_iso: Option<String>,
    pub completed: bool,
    pub updated_at: Option<String>,
    pub is_dirty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncOutboxRow {
    pub id: i64,
    pub account_sub: String,
    pub entity_type: String, // "calendar_event" | "google_task"
    pub operation: String,   // "create" | "update" | "delete"
    pub local_id: String,
    pub payload_json: String,
    pub retry_count: i32,
    pub created_at: i64,
}

pub struct SyncDb {
    conn: Connection,
}

impl SyncDb {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create sync db dir failed: {e}"))?;
            }
        }
        let conn = Connection::open(path).map_err(|e| format!("open sqlite failed: {e}"))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("sqlite memory failed: {e}"))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "
                PRAGMA journal_mode = WAL;
                PRAGMA synchronous = NORMAL;
                PRAGMA busy_timeout = 3000;

                CREATE TABLE IF NOT EXISTS google_accounts (
                    sub TEXT PRIMARY KEY,
                    email TEXT NOT NULL,
                    display_name TEXT NOT NULL,
                    avatar_url TEXT,
                    avatar_pixel_path TEXT,
                    granted_scopes TEXT NOT NULL,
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
                    access_role TEXT NOT NULL,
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
                    entity_type TEXT NOT NULL,
                    operation TEXT NOT NULL,
                    local_id TEXT NOT NULL,
                    payload_json TEXT NOT NULL,
                    retry_count INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );
                ",
            )
            .map_err(|e| format!("init schema failed: {e}"))?;
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Accounts
    // -------------------------------------------------------------------------

    pub fn upsert_account(&self, acc: &GoogleAccountRow) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO google_accounts
                    (sub, email, display_name, avatar_url, avatar_pixel_path, granted_scopes, last_sync_at, is_active)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(sub) DO UPDATE SET
                    email = excluded.email,
                    display_name = excluded.display_name,
                    avatar_url = excluded.avatar_url,
                    avatar_pixel_path = COALESCE(excluded.avatar_pixel_path, google_accounts.avatar_pixel_path),
                    granted_scopes = excluded.granted_scopes,
                    last_sync_at = COALESCE(excluded.last_sync_at, google_accounts.last_sync_at),
                    is_active = excluded.is_active",
                params![
                    acc.sub,
                    acc.email,
                    acc.display_name,
                    acc.avatar_url,
                    acc.avatar_pixel_path,
                    acc.granted_scopes,
                    acc.last_sync_at,
                    if acc.is_active { 1 } else { 0 },
                ],
            )
            .map_err(|e| format!("upsert_account failed: {e}"))?;
        Ok(())
    }

    pub fn update_last_sync(&self, sub: &str, ts: i64) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE google_accounts SET last_sync_at = ?1 WHERE sub = ?2",
                params![ts, sub],
            )
            .map_err(|e| format!("update_last_sync failed: {e}"))?;
        Ok(())
    }

    pub fn active_account(&self) -> Result<Option<GoogleAccountRow>, String> {
        self.conn
            .query_row(
                "SELECT sub, email, display_name, avatar_url, avatar_pixel_path, granted_scopes, last_sync_at, is_active
                 FROM google_accounts WHERE is_active = 1 LIMIT 1",
                [],
                |row| {
                    Ok(GoogleAccountRow {
                        sub: row.get(0)?,
                        email: row.get(1)?,
                        display_name: row.get(2)?,
                        avatar_url: row.get(3)?,
                        avatar_pixel_path: row.get(4)?,
                        granted_scopes: row.get(5)?,
                        last_sync_at: row.get(6)?,
                        is_active: row.get::<_, i32>(7)? != 0,
                    })
                },
            )
            .optional()
            .map_err(|e| format!("active_account failed: {e}"))
    }

    /// Clear all Google-synced cache rows for `sub` while preserving local `save_data.json`.
    pub fn clear_account_data(&self, sub: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM sync_outbox WHERE account_sub = ?1", params![sub])
            .map_err(|e| format!("clear outbox failed: {e}"))?;
        self.conn
            .execute(
                "DELETE FROM calendar_events WHERE account_sub = ?1",
                params![sub],
            )
            .map_err(|e| format!("clear events failed: {e}"))?;
        self.conn
            .execute("DELETE FROM calendars WHERE account_sub = ?1", params![sub])
            .map_err(|e| format!("clear calendars failed: {e}"))?;
        self.conn
            .execute("DELETE FROM google_tasks WHERE account_sub = ?1", params![sub])
            .map_err(|e| format!("clear google_tasks failed: {e}"))?;
        self.conn
            .execute("DELETE FROM task_lists WHERE account_sub = ?1", params![sub])
            .map_err(|e| format!("clear task_lists failed: {e}"))?;
        self.conn
            .execute("DELETE FROM google_accounts WHERE sub = ?1", params![sub])
            .map_err(|e| format!("clear account failed: {e}"))?;
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Calendars & Events
    // -------------------------------------------------------------------------

    pub fn upsert_calendars(&self, sub: &str, cals: &[CalendarRow]) -> Result<(), String> {
        for cal in cals {
            self.conn
                .execute(
                    "INSERT INTO calendars
                        (calendar_id, account_sub, summary, background_color, is_primary, is_visible, access_role)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT(account_sub, calendar_id) DO UPDATE SET
                        summary = excluded.summary,
                        background_color = excluded.background_color,
                        is_primary = excluded.is_primary,
                        access_role = excluded.access_role",
                    params![
                        cal.calendar_id,
                        sub,
                        cal.summary,
                        cal.background_color,
                        if cal.is_primary { 1 } else { 0 },
                        if cal.is_visible { 1 } else { 0 },
                        cal.access_role,
                    ],
                )
                .map_err(|e| format!("upsert_calendars failed: {e}"))?;
        }
        Ok(())
    }

    pub fn list_calendars(&self, sub: &str) -> Result<Vec<CalendarRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT calendar_id, account_sub, summary, background_color, is_primary, is_visible, access_role
                 FROM calendars WHERE account_sub = ?1 ORDER BY is_primary DESC, summary ASC",
            )
            .map_err(|e| format!("list_calendars prepare failed: {e}"))?;
        let rows = stmt
            .query_map(params![sub], |r| {
                Ok(CalendarRow {
                    calendar_id: r.get(0)?,
                    account_sub: r.get(1)?,
                    summary: r.get(2)?,
                    background_color: r.get(3)?,
                    is_primary: r.get::<_, i32>(4)? != 0,
                    is_visible: r.get::<_, i32>(5)? != 0,
                    access_role: r.get(6)?,
                })
            })
            .map_err(|e| format!("list_calendars query failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("list_calendars row failed: {e}"))?);
        }
        Ok(out)
    }

    #[allow(dead_code)]
    pub fn set_calendar_visible(
        &self,
        sub: &str,
        calendar_id: &str,
        visible: bool,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE calendars SET is_visible = ?1 WHERE account_sub = ?2 AND calendar_id = ?3",
                params![if visible { 1 } else { 0 }, sub, calendar_id],
            )
            .map_err(|e| format!("set_calendar_visible failed: {e}"))?;
        Ok(())
    }

    pub fn upsert_event(&self, ev: &CalendarEventRow) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO calendar_events
                    (local_id, google_event_id, recurring_event_id, account_sub, calendar_id,
                     summary, description, location, start_iso, end_iso, is_all_day, status,
                     hangout_link, etag, updated_at, is_dirty)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
                 ON CONFLICT(local_id) DO UPDATE SET
                    google_event_id = excluded.google_event_id,
                    recurring_event_id = excluded.recurring_event_id,
                    calendar_id = excluded.calendar_id,
                    summary = excluded.summary,
                    description = excluded.description,
                    location = excluded.location,
                    start_iso = excluded.start_iso,
                    end_iso = excluded.end_iso,
                    is_all_day = excluded.is_all_day,
                    status = excluded.status,
                    hangout_link = excluded.hangout_link,
                    etag = excluded.etag,
                    updated_at = excluded.updated_at,
                    is_dirty = excluded.is_dirty",
                params![
                    ev.local_id,
                    ev.google_event_id,
                    ev.recurring_event_id,
                    ev.account_sub,
                    ev.calendar_id,
                    ev.summary,
                    ev.description,
                    ev.location,
                    ev.start_iso,
                    ev.end_iso,
                    if ev.is_all_day { 1 } else { 0 },
                    ev.status,
                    ev.hangout_link,
                    ev.etag,
                    ev.updated_at,
                    if ev.is_dirty { 1 } else { 0 },
                ],
            )
            .map_err(|e| format!("upsert_event failed: {e}"))?;
        Ok(())
    }

    /// Replace non-dirty remote events for a calendar while preserving locally edited (`is_dirty=1`) rows.
    pub fn replace_clean_events_for_calendar(
        &self,
        sub: &str,
        calendar_id: &str,
        remote_events: &[CalendarEventRow],
    ) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM calendar_events WHERE account_sub = ?1 AND calendar_id = ?2 AND is_dirty = 0",
                params![sub, calendar_id],
            )
            .map_err(|e| format!("prune clean events failed: {e}"))?;
        for ev in remote_events {
            // Skip overwriting if a dirty local copy with same local_id exists
            let dirty: Option<i32> = self
                .conn
                .query_row(
                    "SELECT is_dirty FROM calendar_events WHERE local_id = ?1",
                    params![ev.local_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| format!("check dirty event failed: {e}"))?;
            if dirty == Some(1) {
                continue;
            }
            self.upsert_event(ev)?;
        }
        Ok(())
    }

    pub fn delete_event_local(&self, local_id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM calendar_events WHERE local_id = ?1",
                params![local_id],
            )
            .map_err(|e| format!("delete_event_local failed: {e}"))?;
        Ok(())
    }

    pub fn get_event(&self, local_id: &str) -> Result<Option<CalendarEventRow>, String> {
        self.conn
            .query_row(
                "SELECT local_id, google_event_id, recurring_event_id, account_sub, calendar_id,
                        summary, description, location, start_iso, end_iso, is_all_day, status,
                        hangout_link, etag, updated_at, is_dirty
                 FROM calendar_events WHERE local_id = ?1",
                params![local_id],
                |r| {
                    Ok(CalendarEventRow {
                        local_id: r.get(0)?,
                        google_event_id: r.get(1)?,
                        recurring_event_id: r.get(2)?,
                        account_sub: r.get(3)?,
                        calendar_id: r.get(4)?,
                        summary: r.get(5)?,
                        description: r.get(6)?,
                        location: r.get(7)?,
                        start_iso: r.get(8)?,
                        end_iso: r.get(9)?,
                        is_all_day: r.get::<_, i32>(10)? != 0,
                        status: r.get(11)?,
                        hangout_link: r.get(12)?,
                        etag: r.get(13)?,
                        updated_at: r.get(14)?,
                        is_dirty: r.get::<_, i32>(15)? != 0,
                    })
                },
            )
            .optional()
            .map_err(|e| format!("get_event failed: {e}"))
    }

    pub fn list_visible_events(&self, sub: &str) -> Result<Vec<CalendarEventRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT e.local_id, e.google_event_id, e.recurring_event_id, e.account_sub, e.calendar_id,
                        e.summary, e.description, e.location, e.start_iso, e.end_iso, e.is_all_day, e.status,
                        e.hangout_link, e.etag, e.updated_at, e.is_dirty
                 FROM calendar_events e
                 LEFT JOIN calendars c
                   ON c.account_sub = e.account_sub AND c.calendar_id = e.calendar_id
                 WHERE e.account_sub = ?1
                   AND e.status != 'cancelled'
                   AND COALESCE(c.is_visible, 1) = 1
                 ORDER BY e.start_iso ASC",
            )
            .map_err(|e| format!("list_visible_events prepare failed: {e}"))?;
        let rows = stmt
            .query_map(params![sub], |r| {
                Ok(CalendarEventRow {
                    local_id: r.get(0)?,
                    google_event_id: r.get(1)?,
                    recurring_event_id: r.get(2)?,
                    account_sub: r.get(3)?,
                    calendar_id: r.get(4)?,
                    summary: r.get(5)?,
                    description: r.get(6)?,
                    location: r.get(7)?,
                    start_iso: r.get(8)?,
                    end_iso: r.get(9)?,
                    is_all_day: r.get::<_, i32>(10)? != 0,
                    status: r.get(11)?,
                    hangout_link: r.get(12)?,
                    etag: r.get(13)?,
                    updated_at: r.get(14)?,
                    is_dirty: r.get::<_, i32>(15)? != 0,
                })
            })
            .map_err(|e| format!("list_visible_events query failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("list_visible_events row failed: {e}"))?);
        }
        Ok(out)
    }

    // -------------------------------------------------------------------------
    // Google Tasks & Anti-Double-Reward
    // -------------------------------------------------------------------------

    pub fn upsert_task_lists(&self, sub: &str, lists: &[TaskListRow]) -> Result<(), String> {
        for l in lists {
            self.conn
                .execute(
                    "INSERT INTO task_lists (list_id, account_sub, title)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(account_sub, list_id) DO UPDATE SET title = excluded.title",
                    params![l.list_id, sub, l.title],
                )
                .map_err(|e| format!("upsert_task_lists failed: {e}"))?;
        }
        Ok(())
    }

    pub fn list_task_lists(&self, sub: &str) -> Result<Vec<TaskListRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT list_id, account_sub, title FROM task_lists WHERE account_sub = ?1 ORDER BY rowid ASC",
            )
            .map_err(|e| format!("list_task_lists prepare failed: {e}"))?;
        let rows = stmt
            .query_map(params![sub], |r| {
                Ok(TaskListRow {
                    list_id: r.get(0)?,
                    account_sub: r.get(1)?,
                    title: r.get(2)?,
                })
            })
            .map_err(|e| format!("list_task_lists query failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("list_task_lists row failed: {e}"))?);
        }
        Ok(out)
    }

    pub fn upsert_google_task(&self, task: &GoogleTaskRow) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO google_tasks
                    (local_id, google_task_id, account_sub, list_id, title, notes, due_iso, completed, updated_at, is_dirty)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(local_id) DO UPDATE SET
                    google_task_id = excluded.google_task_id,
                    list_id = excluded.list_id,
                    title = excluded.title,
                    notes = excluded.notes,
                    due_iso = excluded.due_iso,
                    completed = excluded.completed,
                    updated_at = excluded.updated_at,
                    is_dirty = excluded.is_dirty",
                params![
                    task.local_id,
                    task.google_task_id,
                    task.account_sub,
                    task.list_id,
                    task.title,
                    task.notes,
                    task.due_iso,
                    if task.completed { 1 } else { 0 },
                    task.updated_at,
                    if task.is_dirty { 1 } else { 0 },
                ],
            )
            .map_err(|e| format!("upsert_google_task failed: {e}"))?;
        Ok(())
    }

    pub fn replace_clean_tasks_for_list(
        &self,
        sub: &str,
        list_id: &str,
        remote_tasks: &[GoogleTaskRow],
    ) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM google_tasks WHERE account_sub = ?1 AND list_id = ?2 AND is_dirty = 0",
                params![sub, list_id],
            )
            .map_err(|e| format!("prune clean tasks failed: {e}"))?;
        for t in remote_tasks {
            let dirty: Option<i32> = self
                .conn
                .query_row(
                    "SELECT is_dirty FROM google_tasks WHERE local_id = ?1",
                    params![t.local_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| format!("check dirty task failed: {e}"))?;
            if dirty == Some(1) {
                continue;
            }
            self.upsert_google_task(t)?;
        }
        Ok(())
    }

    pub fn delete_google_task_local(&self, local_id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM google_tasks WHERE local_id = ?1",
                params![local_id],
            )
            .map_err(|e| format!("delete_google_task_local failed: {e}"))?;
        Ok(())
    }

    pub fn get_google_task(&self, local_id: &str) -> Result<Option<GoogleTaskRow>, String> {
        self.conn
            .query_row(
                "SELECT local_id, google_task_id, account_sub, list_id, title, notes, due_iso, completed, updated_at, is_dirty
                 FROM google_tasks WHERE local_id = ?1",
                params![local_id],
                |r| {
                    Ok(GoogleTaskRow {
                        local_id: r.get(0)?,
                        google_task_id: r.get(1)?,
                        account_sub: r.get(2)?,
                        list_id: r.get(3)?,
                        title: r.get(4)?,
                        notes: r.get(5)?,
                        due_iso: r.get(6)?,
                        completed: r.get::<_, i32>(7)? != 0,
                        updated_at: r.get(8)?,
                        is_dirty: r.get::<_, i32>(9)? != 0,
                    })
                },
            )
            .optional()
            .map_err(|e| format!("get_google_task failed: {e}"))
    }

    pub fn list_google_tasks(&self, sub: &str) -> Result<Vec<GoogleTaskRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT local_id, google_task_id, account_sub, list_id, title, notes, due_iso, completed, updated_at, is_dirty
                 FROM google_tasks WHERE account_sub = ?1 ORDER BY completed ASC, rowid ASC",
            )
            .map_err(|e| format!("list_google_tasks prepare failed: {e}"))?;
        let rows = stmt
            .query_map(params![sub], |r| {
                Ok(GoogleTaskRow {
                    local_id: r.get(0)?,
                    google_task_id: r.get(1)?,
                    account_sub: r.get(2)?,
                    list_id: r.get(3)?,
                    title: r.get(4)?,
                    notes: r.get(5)?,
                    due_iso: r.get(6)?,
                    completed: r.get::<_, i32>(7)? != 0,
                    updated_at: r.get(8)?,
                    is_dirty: r.get::<_, i32>(9)? != 0,
                })
            })
            .map_err(|e| format!("list_google_tasks query failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("list_google_tasks row failed: {e}"))?);
        }
        Ok(out)
    }

    /// Anti-double-reward check: returns `true` ONLY the first time `(sub, external_task_id)`
    /// is recorded in `rewarded_external_tasks`. Subsequent calls return `false`.
    pub fn claim_external_task_reward(
        &self,
        sub: &str,
        external_task_id: &str,
        now_ts: i64,
    ) -> Result<bool, String> {
        let changed = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO rewarded_external_tasks (account_sub, external_task_id, rewarded_at)
                 VALUES (?1, ?2, ?3)",
                params![sub, external_task_id, now_ts],
            )
            .map_err(|e| format!("claim_external_task_reward failed: {e}"))?;
        Ok(changed > 0)
    }

    // -------------------------------------------------------------------------
    // Offline Mutation Queue (`sync_outbox`)
    // -------------------------------------------------------------------------

    pub fn enqueue_outbox(
        &self,
        sub: &str,
        entity_type: &str,
        operation: &str,
        local_id: &str,
        payload_json: &str,
        created_at: i64,
    ) -> Result<i64, String> {
        self.conn
            .execute(
                "INSERT INTO sync_outbox (account_sub, entity_type, operation, local_id, payload_json, retry_count, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                params![sub, entity_type, operation, local_id, payload_json, created_at],
            )
            .map_err(|e| format!("enqueue_outbox failed: {e}"))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_outbox(&self, sub: &str) -> Result<Vec<SyncOutboxRow>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, account_sub, entity_type, operation, local_id, payload_json, retry_count, created_at
                 FROM sync_outbox WHERE account_sub = ?1 ORDER BY id ASC",
            )
            .map_err(|e| format!("list_outbox prepare failed: {e}"))?;
        let rows = stmt
            .query_map(params![sub], |r| {
                Ok(SyncOutboxRow {
                    id: r.get(0)?,
                    account_sub: r.get(1)?,
                    entity_type: r.get(2)?,
                    operation: r.get(3)?,
                    local_id: r.get(4)?,
                    payload_json: r.get(5)?,
                    retry_count: r.get(6)?,
                    created_at: r.get(7)?,
                })
            })
            .map_err(|e| format!("list_outbox query failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("list_outbox row failed: {e}"))?);
        }
        Ok(out)
    }

    pub fn outbox_count(&self, sub: &str) -> Result<usize, String> {
        let cnt: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sync_outbox WHERE account_sub = ?1",
                params![sub],
                |r| r.get(0),
            )
            .map_err(|e| format!("outbox_count failed: {e}"))?;
        Ok(cnt.max(0) as usize)
    }

    pub fn remove_outbox(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM sync_outbox WHERE id = ?1", params![id])
            .map_err(|e| format!("remove_outbox failed: {e}"))?;
        Ok(())
    }

    pub fn increment_outbox_retry(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE sync_outbox SET retry_count = retry_count + 1 WHERE id = ?1",
                params![id],
            )
            .map_err(|e| format!("increment_outbox_retry failed: {e}"))?;
        Ok(())
    }
}
