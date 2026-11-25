//! Background Google Sync Engine (`std::thread` + `std::sync::mpsc` — ZERO `tokio`!).
//! Manages OAuth PKCE, SQLite WAL cache, offline `sync_outbox` flushing, two-way Calendar,
//! two-way Google Tasks, anti-double-reward tracking, and Drive AppData Cloud Save.

pub mod calendar_api;
pub mod db;
pub mod drive_save;
pub mod mock;
pub mod oauth;
pub mod profile;
pub mod tasks_api;

use crate::core::state::SaveData;
use crate::core::sync_trait::ProductivitySyncProvider;
use calendar_api::CalendarApiError;
use chrono::Utc;
use db::{CalendarEventRow, CalendarRow, GoogleAccountRow, GoogleTaskRow, SyncDb, TaskListRow};
use drive_save::CloudMergeDecision;
use mock::MockGoogleBackend;
use oauth::{GoogleOAuthConfig, GrantedScopes, TokenBundle};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tasks_api::GoogleTasksClient;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncStatus {
    Disconnected,
    Connecting,
    Synced,
    Syncing,
    Offline { queued: usize },
    AuthExpired,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct GoogleAccountView {
    #[allow(dead_code)]
    pub sub: String,
    pub email: String,
    pub display_name: String,
    pub granted_scopes: GrantedScopes,
    pub avatar_rgba_24x24: Option<Vec<u8>>,
    pub last_sync_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct SyncSnapshot {
    pub account: Option<GoogleAccountView>,
    pub status: SyncStatus,
    pub calendars: Vec<CalendarRow>,
    pub events: Vec<CalendarEventRow>,
    pub task_lists: Vec<TaskListRow>,
    pub google_tasks: Vec<GoogleTaskRow>,
    pub queued_count: usize,
    pub mock_offline: bool,
}

#[derive(Debug, Clone)]
pub struct SyncFeatureFlags {
    pub calendar_enabled: bool,
    pub tasks_enabled: bool,
    pub cloud_save_enabled: bool,
}

impl Default for SyncFeatureFlags {
    fn default() -> Self {
        Self {
            calendar_enabled: true,
            tasks_enabled: true,
            cloud_save_enabled: true,
        }
    }
}

#[derive(Debug)]
pub enum SyncCommand {
    Connect,
    Disconnect,
    SyncNow,
    UpdateFeatureFlags(SyncFeatureFlags),
    AddGoogleTask {
        list_id: String,
        title: String,
    },
    ToggleGoogleTask {
        local_id: String,
    },
    DeleteGoogleTask {
        local_id: String,
    },
    #[allow(dead_code)]
    UpsertCalendarEvent {
        event: CalendarEventRow,
        is_new: bool,
        apply_to_series: bool,
    },
    #[allow(dead_code)]
    DeleteCalendarEvent {
        local_id: String,
        apply_to_series: bool,
    },
    #[allow(dead_code)]
    ToggleCalendarVisible {
        calendar_id: String,
        visible: bool,
    },
    QueueCloudSave(SaveData),
    ToggleMockOffline,
    Shutdown {
        final_save: Option<SaveData>,
    },
}

#[derive(Debug, Clone)]
pub enum SyncEvent {
    Snapshot(SyncSnapshot),
    StatusChanged(SyncStatus),
    Toast(String),
    ExternalTaskRewarded { count: u32 },
    CloudSavePulled(SaveData),
}

#[derive(Debug, Serialize, Deserialize)]
struct TaskOutboxPayload {
    list_id: String,
    google_task_id: Option<String>,
    title: String,
    completed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct EventOutboxPayload {
    event: CalendarEventRow,
    apply_to_series: bool,
}

pub struct SyncHandle {
    tx: Sender<SyncCommand>,
    rx: Receiver<SyncEvent>,
    worker: Option<JoinHandle<()>>,
}

impl SyncHandle {
    pub fn spawn(
        resource_root: PathBuf,
        db_path: PathBuf,
        avatar_dir: PathBuf,
        save_path: PathBuf,
        initial_save: SaveData,
        flags: SyncFeatureFlags,
        mock_mode: bool,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();

        let worker = thread::Builder::new()
            .name("codock-sync".to_string())
            .spawn(move || {
                let mut runner = SyncWorker::new(
                    resource_root,
                    db_path,
                    avatar_dir,
                    save_path,
                    initial_save,
                    flags,
                    mock_mode,
                    ev_tx,
                );
                runner.run(cmd_rx);
            })
            .ok();

        Self {
            tx: cmd_tx,
            rx: ev_rx,
            worker,
        }
    }

    pub fn send(&self, cmd: SyncCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn drain_events(&self) -> Vec<SyncEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn shutdown(&mut self, final_save: Option<SaveData>) {
        let _ = self.tx.send(SyncCommand::Shutdown { final_save });
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

struct SyncWorker {
    resource_root: PathBuf,
    avatar_dir: PathBuf,
    save_path: PathBuf,
    latest_save: SaveData,
    flags: SyncFeatureFlags,
    mock_mode: bool,
    mock_backend: MockGoogleBackend,
    db: Option<SyncDb>,
    tokens: Option<TokenBundle>,
    drive_file_id: Option<String>,
    pending_cloud_upload: bool,
    last_cloud_upload: Instant,
    last_poll: Instant,
    last_cal_list_poll: Instant,
    status: SyncStatus,
    ev_tx: Sender<SyncEvent>,
}

impl SyncWorker {
    #[allow(clippy::too_many_arguments)]
    fn new(
        resource_root: PathBuf,
        db_path: PathBuf,
        avatar_dir: PathBuf,
        save_path: PathBuf,
        initial_save: SaveData,
        flags: SyncFeatureFlags,
        mock_mode: bool,
        ev_tx: Sender<SyncEvent>,
    ) -> Self {
        let db = SyncDb::open(&db_path).ok();
        let now = Instant::now();
        Self {
            resource_root,
            avatar_dir,
            save_path,
            latest_save: initial_save,
            flags,
            mock_mode,
            mock_backend: MockGoogleBackend::new(),
            db,
            tokens: None,
            drive_file_id: None,
            pending_cloud_upload: false,
            last_cloud_upload: now - Duration::from_secs(180),
            last_poll: now - Duration::from_secs(200),
            last_cal_list_poll: now - Duration::from_secs(2000),
            status: SyncStatus::Disconnected,
            ev_tx,
        }
    }

    fn emit(&self, ev: SyncEvent) {
        let _ = self.ev_tx.send(ev);
    }

    fn set_status(&mut self, status: SyncStatus) {
        self.status = status.clone();
        self.emit(SyncEvent::StatusChanged(status));
    }

    fn emit_snapshot(&self) {
        let Some(db) = &self.db else {
            return;
        };
        let acc_row = db.active_account().ok().flatten();
        let (account, calendars, events, task_lists, google_tasks, queued_count) =
            if let Some(acc) = acc_row {
                let avatar = acc
                    .avatar_pixel_path
                    .as_deref()
                    .and_then(|p| profile::load_cached_avatar_png(Path::new(p)))
                    .or_else(|| Some(profile::generate_mock_angler_avatar_24x24()));
                let view = GoogleAccountView {
                    sub: acc.sub.clone(),
                    email: acc.email,
                    display_name: acc.display_name,
                    granted_scopes: GrantedScopes::parse(&acc.granted_scopes),
                    avatar_rgba_24x24: avatar,
                    last_sync_at: acc.last_sync_at,
                };
                let cals = db.list_calendars(&acc.sub).unwrap_or_default();
                let evs = db.list_visible_events(&acc.sub).unwrap_or_default();
                let lists = db.list_task_lists(&acc.sub).unwrap_or_default();
                let tasks = db.list_google_tasks(&acc.sub).unwrap_or_default();
                let q = db.outbox_count(&acc.sub).unwrap_or(0);
                (Some(view), cals, evs, lists, tasks, q)
            } else {
                (None, Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0)
            };

        self.emit(SyncEvent::Snapshot(SyncSnapshot {
            account,
            status: self.status.clone(),
            calendars,
            events,
            task_lists,
            google_tasks,
            queued_count,
            mock_offline: self.mock_backend.offline,
        }));
    }

    fn run(&mut self, cmd_rx: Receiver<SyncCommand>) {
        // Restore existing cached account on startup without blocking UI!
        self.restore_existing_session();

        loop {
            match cmd_rx.recv_timeout(Duration::from_secs(2)) {
                Ok(cmd) => match cmd {
                    SyncCommand::Connect => self.handle_connect(),
                    SyncCommand::Disconnect => self.handle_disconnect(),
                    SyncCommand::SyncNow => {
                        if self.mock_mode
                            && !self.mock_backend.offline
                            && !self.mock_backend.simulated_phone_completed
                        {
                            if let Some(t) = self
                                .mock_backend
                                .tasks
                                .iter_mut()
                                .find(|t| t.google_task_id.as_deref() == Some("mt2") && !t.completed)
                            {
                                t.completed = true;
                                self.mock_backend.simulated_phone_completed = true;
                            }
                        }
                        self.sync_all(true);
                    }
                    SyncCommand::UpdateFeatureFlags(flags) => {
                        self.flags = flags;
                    }
                    SyncCommand::AddGoogleTask { list_id, title } => {
                        self.handle_add_google_task(&list_id, &title);
                    }
                    SyncCommand::ToggleGoogleTask { local_id } => {
                        self.handle_toggle_google_task(&local_id);
                    }
                    SyncCommand::DeleteGoogleTask { local_id } => {
                        self.handle_delete_google_task(&local_id);
                    }
                    SyncCommand::UpsertCalendarEvent {
                        event,
                        is_new,
                        apply_to_series,
                    } => {
                        self.handle_upsert_event(event, is_new, apply_to_series);
                    }
                    SyncCommand::DeleteCalendarEvent {
                        local_id,
                        apply_to_series,
                    } => {
                        self.handle_delete_event(&local_id, apply_to_series);
                    }
                    SyncCommand::ToggleCalendarVisible {
                        calendar_id,
                        visible,
                    } => {
                        if let Some(sub) = self.active_sub() {
                            if let Some(db) = &self.db {
                                let _ = db.set_calendar_visible(&sub, &calendar_id, visible);
                            }
                            self.emit_snapshot();
                        }
                    }
                    SyncCommand::QueueCloudSave(save) => {
                        self.latest_save = save;
                        self.pending_cloud_upload = true;
                        if self.last_cloud_upload.elapsed() >= Duration::from_secs(120) {
                            self.try_upload_cloud_save();
                        }
                    }
                    SyncCommand::ToggleMockOffline => {
                        if self.mock_mode {
                            self.mock_backend.offline = !self.mock_backend.offline;
                            if self.mock_backend.offline {
                                let q = self
                                    .active_sub()
                                    .and_then(|s| self.db.as_ref()?.outbox_count(&s).ok())
                                    .unwrap_or(0);
                                self.set_status(SyncStatus::Offline { queued: q });
                                self.emit(SyncEvent::Toast("Mock offline ON (queuing edits)".to_string()));
                                self.emit_snapshot();
                            } else {
                                self.emit(SyncEvent::Toast("Mock reconnected! Flushing queue".to_string()));
                                self.sync_all(false);
                            }
                        }
                    }
                    SyncCommand::Shutdown { final_save } => {
                        if let Some(save) = final_save {
                            self.latest_save = save;
                            self.pending_cloud_upload = true;
                        }
                        if self.pending_cloud_upload {
                            self.try_upload_cloud_save();
                        }
                        break;
                    }
                },
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Periodic smart polling (every 3 min) + debounced cloud save (every 2 min)
                    if self.active_sub().is_some() {
                        if self.last_poll.elapsed() >= Duration::from_secs(180) {
                            self.sync_all(false);
                        }
                        if self.pending_cloud_upload
                            && self.last_cloud_upload.elapsed() >= Duration::from_secs(120)
                        {
                            self.try_upload_cloud_save();
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn active_sub(&self) -> Option<String> {
        self.db
            .as_ref()?
            .active_account()
            .ok()
            .flatten()
            .map(|a| a.sub)
    }

    fn restore_existing_session(&mut self) {
        let Some(acc) = self.db.as_ref().and_then(|d| d.active_account().ok()).flatten() else {
            self.set_status(SyncStatus::Disconnected);
            self.emit_snapshot();
            return;
        };

        if self.mock_mode && acc.sub == mock::MOCK_SUB {
            self.set_status(SyncStatus::Synced);
            self.emit_snapshot();
            self.sync_all(true);
            return;
        }

        // Emit cached data immediately (offline-first!) before attempting network token refresh
        let q = self
            .db
            .as_ref()
            .and_then(|d| d.outbox_count(&acc.sub).ok())
            .unwrap_or(0);
        self.set_status(SyncStatus::Offline { queued: q });
        self.emit_snapshot();

        if let Ok(Some(rt)) = oauth::load_refresh_token(&acc.sub) {
            if let Ok(cfg) = GoogleOAuthConfig::load(&self.resource_root) {
                match oauth::refresh_access_token(&cfg, &rt, &acc.granted_scopes) {
                    Ok(bundle) => {
                        self.tokens = Some(bundle);
                        self.sync_all(true);
                        self.sync_cloud_save_on_startup();
                    }
                    Err(e) if e.contains("400") || e.contains("401") => {
                        self.set_status(SyncStatus::AuthExpired);
                        self.emit_snapshot();
                    }
                    Err(_) => {
                        // Stay offline safely with cached SQLite data
                        self.emit_snapshot();
                    }
                }
            }
        } else if !self.mock_mode {
            self.set_status(SyncStatus::AuthExpired);
            self.emit_snapshot();
        }
    }

    fn ensure_valid_access_token(&mut self, acc: &GoogleAccountRow) -> Result<String, SyncStatus> {
        if let Some(bundle) = &self.tokens {
            if !bundle.needs_refresh() {
                return Ok(bundle.access_token.clone());
            }
        }
        let cfg = GoogleOAuthConfig::load(&self.resource_root)
            .map_err(|e| SyncStatus::Error(e))?;
        let rt = self
            .tokens
            .as_ref()
            .and_then(|t| t.refresh_token.clone())
            .or_else(|| oauth::load_refresh_token(&acc.sub).ok().flatten())
            .ok_or(SyncStatus::AuthExpired)?;

        match oauth::refresh_access_token(&cfg, &rt, &acc.granted_scopes) {
            Ok(bundle) => {
                let tok = bundle.access_token.clone();
                if let Some(new_rt) = &bundle.refresh_token {
                    let _ = oauth::store_refresh_token(&acc.sub, new_rt);
                }
                self.tokens = Some(bundle);
                Ok(tok)
            }
            Err(e) if e.contains("400") || e.contains("401") => Err(SyncStatus::AuthExpired),
            Err(_) => {
                let q = self
                    .db
                    .as_ref()
                    .and_then(|d| d.outbox_count(&acc.sub).ok())
                    .unwrap_or(0);
                Err(SyncStatus::Offline { queued: q })
            }
        }
    }

    fn handle_connect(&mut self) {
        self.set_status(SyncStatus::Connecting);
        self.emit_snapshot();

        if self.mock_mode {
            let (acc, _avatar) = self.mock_backend.make_account(&self.avatar_dir);
            if let Some(db) = &self.db {
                let _ = db.upsert_account(&acc);
            }
            self.emit(SyncEvent::Toast("Connected: Codock Angler (Mock)".to_string()));
            self.sync_all(true);
            return;
        }

        let cfg = match GoogleOAuthConfig::load(&self.resource_root) {
            Ok(c) => c,
            Err(err) => {
                self.set_status(SyncStatus::Disconnected);
                self.emit(SyncEvent::Toast(err));
                self.emit_snapshot();
                return;
            }
        };

        let bundle = match oauth::run_interactive_login(&cfg) {
            Ok(b) => b,
            Err(err) => {
                self.set_status(SyncStatus::Disconnected);
                self.emit(SyncEvent::Toast(err));
                self.emit_snapshot();
                return;
            }
        };

        let user = match profile::fetch_userinfo(&bundle.access_token) {
            Ok(u) => u,
            Err(err) => {
                self.set_status(SyncStatus::Error(err.clone()));
                self.emit(SyncEvent::Toast(err));
                self.emit_snapshot();
                return;
            }
        };

        if let Some(rt) = &bundle.refresh_token {
            let _ = oauth::store_refresh_token(&user.sub, rt);
        }

        let avatar_dst = self.avatar_dir.join(format!("{}.png", user.sub));
        let avatar_path = if let Some(url) = &user.picture {
            if profile::download_and_pixelize_avatar(url, &avatar_dst).is_ok() {
                Some(avatar_dst.to_string_lossy().into_owned())
            } else {
                None
            }
        } else {
            None
        };

        let acc = GoogleAccountRow {
            sub: user.sub.clone(),
            email: user.email,
            display_name: user.name.clone(),
            avatar_url: user.picture,
            avatar_pixel_path: avatar_path,
            granted_scopes: bundle.granted_scopes.raw.clone(),
            last_sync_at: Some(Utc::now().timestamp()),
            is_active: true,
        };
        if let Some(db) = &self.db {
            let _ = db.upsert_account(&acc);
        }
        self.tokens = Some(bundle);
        self.emit(SyncEvent::Toast(format!("Connected as {}", user.name)));
        self.sync_all(true);
        self.sync_cloud_save_on_startup();
    }

    fn handle_disconnect(&mut self) {
        if let Some(acc) = self.db.as_ref().and_then(|d| d.active_account().ok()).flatten() {
            if !self.mock_mode {
                if let Some(tok) = self
                    .tokens
                    .as_ref()
                    .and_then(|b| b.refresh_token.as_deref())
                {
                    oauth::revoke_token_best_effort(tok);
                } else if let Ok(Some(rt)) = oauth::load_refresh_token(&acc.sub) {
                    oauth::revoke_token_best_effort(&rt);
                }
                oauth::delete_refresh_token(&acc.sub);
            }
            if let Some(db) = &self.db {
                let _ = db.clear_account_data(&acc.sub);
            }
        }
        self.tokens = None;
        self.drive_file_id = None;
        self.set_status(SyncStatus::Disconnected);
        self.emit(SyncEvent::Toast("Disconnected (local progress kept)".to_string()));
        self.emit_snapshot();
    }

    fn sync_all(&mut self, force_cal_list: bool) {
        let Some(acc) = self.db.as_ref().and_then(|d| d.active_account().ok()).flatten() else {
            self.set_status(SyncStatus::Disconnected);
            self.emit_snapshot();
            return;
        };

        self.set_status(SyncStatus::Syncing);
        let scopes = GrantedScopes::parse(&acc.granted_scopes);

        if self.mock_mode {
            self.sync_mock(&acc, &scopes);
            return;
        }

        let access_token = match self.ensure_valid_access_token(&acc) {
            Ok(t) => t,
            Err(status) => {
                self.set_status(status);
                self.emit_snapshot();
                return;
            }
        };

        // 1. Flush offline mutation outbox first
        let mut offline_hit = false;
        let mut auth_expired = false;
        self.flush_outbox_live(&acc.sub, &access_token, &mut offline_hit, &mut auth_expired);
        if auth_expired {
            self.set_status(SyncStatus::AuthExpired);
            self.emit_snapshot();
            return;
        }

        // 2. Pull Calendar List (every 30m or forced) & Sliding Window Events
        if !offline_hit && self.flags.calendar_enabled && scopes.can_sync_calendar() {
            let should_list =
                force_cal_list || self.last_cal_list_poll.elapsed() >= Duration::from_secs(1800);
            if should_list {
                match calendar_api::fetch_calendar_list(&access_token, &acc.sub) {
                    Ok(cals) => {
                        if let Some(db) = &self.db {
                            let _ = db.upsert_calendars(&acc.sub, &cals);
                        }
                        self.last_cal_list_poll = Instant::now();
                    }
                    Err(CalendarApiError::Unauthorized) => {
                        self.set_status(SyncStatus::AuthExpired);
                        self.emit_snapshot();
                        return;
                    }
                    Err(CalendarApiError::Network(_)) => offline_hit = true,
                    Err(_) => {}
                }
            }

            if !offline_hit {
                let cals = self
                    .db
                    .as_ref()
                    .and_then(|d| d.list_calendars(&acc.sub).ok())
                    .unwrap_or_default();
                for cal in cals.into_iter().filter(|c| c.is_visible) {
                    match calendar_api::fetch_events_sliding_window(
                        &access_token,
                        &acc.sub,
                        &cal.calendar_id,
                    ) {
                        Ok(evs) => {
                            if let Some(db) = &self.db {
                                let _ = db.replace_clean_events_for_calendar(
                                    &acc.sub,
                                    &cal.calendar_id,
                                    &evs,
                                );
                            }
                        }
                        Err(CalendarApiError::Unauthorized) => {
                            self.set_status(SyncStatus::AuthExpired);
                            self.emit_snapshot();
                            return;
                        }
                        Err(CalendarApiError::Network(_)) => {
                            offline_hit = true;
                            break;
                        }
                        Err(_) => {}
                    }
                }
            }
        }

        // 3. Pull Google Tasks & award anti-double-reward for externally completed tasks
        if !offline_hit && self.flags.tasks_enabled && scopes.tasks {
            let client = GoogleTasksClient::new(&access_token);
            match client.list_task_lists() {
                Ok(lists) => {
                    let rows: Vec<TaskListRow> = lists
                        .into_iter()
                        .map(|l| TaskListRow {
                            list_id: l.list_id,
                            account_sub: acc.sub.clone(),
                            title: l.title,
                        })
                        .collect();
                    if let Some(db) = &self.db {
                        let _ = db.upsert_task_lists(&acc.sub, &rows);
                    }
                    let mut newly_rewarded = 0u32;
                    let now_ts = Utc::now().timestamp();
                    for list in &rows {
                        if let Ok(ext_tasks) = client.fetch_tasks(&list.list_id) {
                            let task_rows: Vec<GoogleTaskRow> = ext_tasks
                                .into_iter()
                                .map(|t| {
                                    if t.completed {
                                        if let Some(db) = &self.db {
                                            if db
                                                .claim_external_task_reward(
                                                    &acc.sub,
                                                    &t.external_id,
                                                    now_ts,
                                                )
                                                .unwrap_or(false)
                                            {
                                                newly_rewarded += 1;
                                            }
                                        }
                                    }
                                    GoogleTaskRow {
                                        local_id: format!("gtask:{}:{}", list.list_id, t.external_id),
                                        google_task_id: Some(t.external_id),
                                        account_sub: acc.sub.clone(),
                                        list_id: list.list_id.clone(),
                                        title: t.title,
                                        notes: t.notes,
                                        due_iso: t.due_iso,
                                        completed: t.completed,
                                        updated_at: t.updated_at,
                                        is_dirty: false,
                                    }
                                })
                                .collect();
                            if let Some(db) = &self.db {
                                let _ = db.replace_clean_tasks_for_list(
                                    &acc.sub,
                                    &list.list_id,
                                    &task_rows,
                                );
                            }
                        }
                    }
                    if newly_rewarded > 0 {
                        self.emit(SyncEvent::ExternalTaskRewarded {
                            count: newly_rewarded,
                        });
                    }
                }
                Err(e) if e.contains("401") => {
                    self.set_status(SyncStatus::AuthExpired);
                    self.emit_snapshot();
                    return;
                }
                Err(_) => offline_hit = true,
            }
        }

        self.last_poll = Instant::now();
        if offline_hit {
            let q = self
                .db
                .as_ref()
                .and_then(|d| d.outbox_count(&acc.sub).ok())
                .unwrap_or(0);
            self.set_status(SyncStatus::Offline { queued: q });
        } else {
            if let Some(db) = &self.db {
                let _ = db.update_last_sync(&acc.sub, Utc::now().timestamp());
            }
            self.set_status(SyncStatus::Synced);
        }
        self.emit_snapshot();
    }

    fn sync_mock(&mut self, acc: &GoogleAccountRow, scopes: &GrantedScopes) {
        if self.mock_backend.offline {
            let q = self
                .db
                .as_ref()
                .and_then(|d| d.outbox_count(&acc.sub).ok())
                .unwrap_or(0);
            self.set_status(SyncStatus::Offline { queued: q });
            self.emit_snapshot();
            return;
        }

        // Flush outbox into mock remote backend
        if let Some(db) = &self.db {
            if let Ok(items) = db.list_outbox(&acc.sub) {
                for row in items {
                    let ok = match (row.entity_type.as_str(), row.operation.as_str()) {
                        ("google_task", "create") => {
                            if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json)
                            {
                                match self.mock_backend.create_task(&p.list_id, &p.title) {
                                    Ok(created) => {
                                        let _ = db.delete_google_task_local(&row.local_id);
                                        let _ = db.upsert_google_task(&created);
                                        true
                                    }
                                    Err(_) => false,
                                }
                            } else {
                                true
                            }
                        }
                        ("google_task", "update") => {
                            if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json)
                            {
                                if let Some(gid) = p.google_task_id.as_deref() {
                                    match self.mock_backend.update_task(gid, &p.title, p.completed) {
                                        Ok(updated) => {
                                            let _ = db.upsert_google_task(&updated);
                                            true
                                        }
                                        Err(_) => false,
                                    }
                                } else {
                                    true
                                }
                            } else {
                                true
                            }
                        }
                        ("google_task", "delete") => {
                            if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json)
                            {
                                if let Some(gid) = p.google_task_id.as_deref() {
                                    self.mock_backend.delete_task(gid).is_ok()
                                } else {
                                    true
                                }
                            } else {
                                true
                            }
                        }
                        ("calendar_event", "create") => {
                            if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json)
                            {
                                match self.mock_backend.create_event(&p.event) {
                                    Ok(created) => {
                                        let _ = db.delete_event_local(&row.local_id);
                                        let _ = db.upsert_event(&created);
                                        true
                                    }
                                    Err(_) => false,
                                }
                            } else {
                                true
                            }
                        }
                        ("calendar_event", "update") => {
                            if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json)
                            {
                                match self.mock_backend.update_event(&p.event) {
                                    Ok(updated) => {
                                        let _ = db.upsert_event(&updated);
                                        true
                                    }
                                    Err(_) => false,
                                }
                            } else {
                                true
                            }
                        }
                        ("calendar_event", "delete") => {
                            if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json)
                            {
                                if let Some(gid) = p.event.google_event_id.as_deref() {
                                    self.mock_backend.delete_event(gid).is_ok()
                                } else {
                                    true
                                }
                            } else {
                                true
                            }
                        }
                        _ => true,
                    };
                    if ok {
                        let _ = db.remove_outbox(row.id);
                    } else {
                        let _ = db.increment_outbox_retry(row.id);
                        break;
                    }
                }
            }
        }

        // Pull calendars & events into real SQLite DB
        if let Some(db) = &self.db {
            if self.flags.calendar_enabled && scopes.can_sync_calendar() {
                let _ = db.upsert_calendars(&acc.sub, &self.mock_backend.calendars);
                for cal in &self.mock_backend.calendars {
                    let evs: Vec<CalendarEventRow> = self
                        .mock_backend
                        .events
                        .iter()
                        .filter(|e| e.calendar_id == cal.calendar_id)
                        .cloned()
                        .collect();
                    let _ = db.replace_clean_events_for_calendar(&acc.sub, &cal.calendar_id, &evs);
                }
            }

            if self.flags.tasks_enabled && scopes.tasks {
                let _ = db.upsert_task_lists(&acc.sub, &self.mock_backend.task_lists);
                let mut newly_rewarded = 0u32;
                let now_ts = Utc::now().timestamp();
                for list in &self.mock_backend.task_lists {
                    let list_tasks: Vec<GoogleTaskRow> = self
                        .mock_backend
                        .tasks
                        .iter()
                        .filter(|t| t.list_id == list.list_id)
                        .cloned()
                        .collect();
                    for t in &list_tasks {
                        if t.completed {
                            if let Some(gid) = t.google_task_id.as_deref() {
                                if db
                                    .claim_external_task_reward(&acc.sub, gid, now_ts)
                                    .unwrap_or(false)
                                {
                                    newly_rewarded += 1;
                                }
                            }
                        }
                    }
                    let _ = db.replace_clean_tasks_for_list(&acc.sub, &list.list_id, &list_tasks);
                }
                if newly_rewarded > 0 {
                    self.emit(SyncEvent::ExternalTaskRewarded {
                        count: newly_rewarded,
                    });
                }
            }
            let _ = db.update_last_sync(&acc.sub, Utc::now().timestamp());
        }

        self.last_poll = Instant::now();
        self.set_status(SyncStatus::Synced);
        self.emit_snapshot();
    }

    fn flush_outbox_live(
        &mut self,
        sub: &str,
        access_token: &str,
        offline_hit: &mut bool,
        auth_expired: &mut bool,
    ) {
        let Some(db) = &self.db else { return };
        let items = db.list_outbox(sub).unwrap_or_default();
        let tasks_client = GoogleTasksClient::new(access_token);

        for row in items {
            match (row.entity_type.as_str(), row.operation.as_str()) {
                ("google_task", "create") => {
                    if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json) {
                        match tasks_client.create_task(&p.list_id, &p.title) {
                            Ok(ext) => {
                                let _ = db.delete_google_task_local(&row.local_id);
                                let _ = db.upsert_google_task(&GoogleTaskRow {
                                    local_id: format!("gtask:{}:{}", p.list_id, ext.external_id),
                                    google_task_id: Some(ext.external_id),
                                    account_sub: sub.to_string(),
                                    list_id: p.list_id,
                                    title: ext.title,
                                    notes: ext.notes,
                                    due_iso: ext.due_iso,
                                    completed: ext.completed,
                                    updated_at: ext.updated_at,
                                    is_dirty: false,
                                });
                                let _ = db.remove_outbox(row.id);
                            }
                            Err(e) if e.contains("401") => {
                                *auth_expired = true;
                                return;
                            }
                            Err(_) => {
                                let _ = db.increment_outbox_retry(row.id);
                                *offline_hit = true;
                                return;
                            }
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                ("google_task", "update") => {
                    if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json) {
                        if let Some(gid) = p.google_task_id.as_deref() {
                            match tasks_client.update_task(&p.list_id, gid, &p.title, p.completed) {
                                Ok(ext) => {
                                    let _ = db.upsert_google_task(&GoogleTaskRow {
                                        local_id: row.local_id.clone(),
                                        google_task_id: Some(ext.external_id),
                                        account_sub: sub.to_string(),
                                        list_id: p.list_id,
                                        title: ext.title,
                                        notes: ext.notes,
                                        due_iso: ext.due_iso,
                                        completed: ext.completed,
                                        updated_at: ext.updated_at,
                                        is_dirty: false,
                                    });
                                    let _ = db.remove_outbox(row.id);
                                }
                                Err(e) if e.contains("401") => {
                                    *auth_expired = true;
                                    return;
                                }
                                Err(_) => {
                                    let _ = db.increment_outbox_retry(row.id);
                                    *offline_hit = true;
                                    return;
                                }
                            }
                        } else {
                            let _ = db.remove_outbox(row.id);
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                ("google_task", "delete") => {
                    if let Ok(p) = serde_json::from_str::<TaskOutboxPayload>(&row.payload_json) {
                        if let Some(gid) = p.google_task_id.as_deref() {
                            match tasks_client.delete_task(&p.list_id, gid) {
                                Ok(()) => {
                                    let _ = db.remove_outbox(row.id);
                                }
                                Err(e) if e.contains("401") => {
                                    *auth_expired = true;
                                    return;
                                }
                                Err(_) => {
                                    let _ = db.increment_outbox_retry(row.id);
                                    *offline_hit = true;
                                    return;
                                }
                            }
                        } else {
                            let _ = db.remove_outbox(row.id);
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                ("calendar_event", "create") => {
                    if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json) {
                        match calendar_api::create_event(access_token, &p.event) {
                            Ok(created) => {
                                let _ = db.delete_event_local(&row.local_id);
                                let _ = db.upsert_event(&created);
                                let _ = db.remove_outbox(row.id);
                            }
                            Err(CalendarApiError::Unauthorized) => {
                                *auth_expired = true;
                                return;
                            }
                            Err(CalendarApiError::Network(_)) => {
                                let _ = db.increment_outbox_retry(row.id);
                                *offline_hit = true;
                                return;
                            }
                            Err(_) => {
                                let _ = db.remove_outbox(row.id);
                            }
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                ("calendar_event", "update") => {
                    if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json) {
                        let target_id = if p.apply_to_series {
                            p.event
                                .recurring_event_id
                                .as_deref()
                                .or(p.event.google_event_id.as_deref())
                        } else {
                            p.event.google_event_id.as_deref()
                        };
                        if let Some(tid) = target_id {
                            match calendar_api::patch_event(access_token, &p.event, tid) {
                                Ok(updated) => {
                                    let _ = db.upsert_event(&updated);
                                    let _ = db.remove_outbox(row.id);
                                }
                                Err(CalendarApiError::Conflict409Or412) => {
                                    // Last-write-wins: drop stale outbox mutation, clear dirty flag so next pull restores latest server version
                                    let mut clean = p.event.clone();
                                    clean.is_dirty = false;
                                    let _ = db.upsert_event(&clean);
                                    let _ = db.remove_outbox(row.id);
                                    self.emit(SyncEvent::Toast(
                                        "Event updated on Google; refreshed copy".to_string(),
                                    ));
                                }
                                Err(CalendarApiError::Unauthorized) => {
                                    *auth_expired = true;
                                    return;
                                }
                                Err(CalendarApiError::Network(_)) => {
                                    let _ = db.increment_outbox_retry(row.id);
                                    *offline_hit = true;
                                    return;
                                }
                                Err(_) => {
                                    let _ = db.remove_outbox(row.id);
                                }
                            }
                        } else {
                            let _ = db.remove_outbox(row.id);
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                ("calendar_event", "delete") => {
                    if let Ok(p) = serde_json::from_str::<EventOutboxPayload>(&row.payload_json) {
                        let target_id = if p.apply_to_series {
                            p.event
                                .recurring_event_id
                                .as_deref()
                                .or(p.event.google_event_id.as_deref())
                        } else {
                            p.event.google_event_id.as_deref()
                        };
                        if let Some(tid) = target_id {
                            match calendar_api::delete_event(
                                access_token,
                                &p.event.calendar_id,
                                tid,
                            ) {
                                Ok(()) => {
                                    let _ = db.remove_outbox(row.id);
                                }
                                Err(CalendarApiError::Unauthorized) => {
                                    *auth_expired = true;
                                    return;
                                }
                                Err(CalendarApiError::Network(_)) => {
                                    let _ = db.increment_outbox_retry(row.id);
                                    *offline_hit = true;
                                    return;
                                }
                                Err(_) => {
                                    let _ = db.remove_outbox(row.id);
                                }
                            }
                        } else {
                            let _ = db.remove_outbox(row.id);
                        }
                    } else {
                        let _ = db.remove_outbox(row.id);
                    }
                }
                _ => {
                    let _ = db.remove_outbox(row.id);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Local-First Immediate Mutations -> SQLite + sync_outbox -> Flush
    // -------------------------------------------------------------------------

    fn handle_add_google_task(&mut self, list_id: &str, title: &str) {
        let Some(sub) = self.active_sub() else { return };
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return;
        }
        let now_ts = Utc::now().timestamp();
        let local_id = format!("local_gtask_{}_{}", now_ts, fastrand::u32(1000..9999));
        let row = GoogleTaskRow {
            local_id: local_id.clone(),
            google_task_id: None,
            account_sub: sub.clone(),
            list_id: list_id.to_string(),
            title: trimmed.to_string(),
            notes: None,
            due_iso: None,
            completed: false,
            updated_at: Some(Utc::now().to_rfc3339()),
            is_dirty: true,
        };
        let payload = serde_json::to_string(&TaskOutboxPayload {
            list_id: list_id.to_string(),
            google_task_id: None,
            title: trimmed.to_string(),
            completed: false,
        })
        .unwrap_or_default();

        if let Some(db) = &self.db {
            let _ = db.upsert_google_task(&row);
            let _ = db.enqueue_outbox(&sub, "google_task", "create", &local_id, &payload, now_ts);
        }
        self.emit_snapshot();
        self.sync_all(false);
    }

    fn handle_toggle_google_task(&mut self, local_id: &str) {
        let Some(sub) = self.active_sub() else { return };
        let Some(mut task) = self
            .db
            .as_ref()
            .and_then(|d| d.get_google_task(local_id).ok())
            .flatten()
        else {
            return;
        };

        task.completed = !task.completed;
        task.is_dirty = true;
        task.updated_at = Some(Utc::now().to_rfc3339());
        let now_ts = Utc::now().timestamp();

        let payload = serde_json::to_string(&TaskOutboxPayload {
            list_id: task.list_id.clone(),
            google_task_id: task.google_task_id.clone(),
            title: task.title.clone(),
            completed: task.completed,
        })
        .unwrap_or_default();

        let mut rewarded = false;
        if let Some(db) = &self.db {
            let _ = db.upsert_google_task(&task);
            let _ = db.enqueue_outbox(&sub, "google_task", "update", local_id, &payload, now_ts);
            if task.completed {
                let reward_key = task
                    .google_task_id
                    .as_deref()
                    .unwrap_or(&task.local_id);
                rewarded = db
                    .claim_external_task_reward(&sub, reward_key, now_ts)
                    .unwrap_or(false);
            }
        }
        if rewarded {
            self.emit(SyncEvent::ExternalTaskRewarded { count: 1 });
        }
        self.emit_snapshot();
        self.sync_all(false);
    }

    fn handle_delete_google_task(&mut self, local_id: &str) {
        let Some(sub) = self.active_sub() else { return };
        let existing = self
            .db
            .as_ref()
            .and_then(|d| d.get_google_task(local_id).ok())
            .flatten();
        if let Some(db) = &self.db {
            let _ = db.delete_google_task_local(local_id);
            if let Some(t) = existing {
                if t.google_task_id.is_some() {
                    let payload = serde_json::to_string(&TaskOutboxPayload {
                        list_id: t.list_id,
                        google_task_id: t.google_task_id,
                        title: t.title,
                        completed: t.completed,
                    })
                    .unwrap_or_default();
                    let _ = db.enqueue_outbox(
                        &sub,
                        "google_task",
                        "delete",
                        local_id,
                        &payload,
                        Utc::now().timestamp(),
                    );
                }
            }
        }
        self.emit_snapshot();
        self.sync_all(false);
    }

    fn handle_upsert_event(
        &mut self,
        mut event: CalendarEventRow,
        is_new: bool,
        apply_to_series: bool,
    ) {
        let Some(sub) = self.active_sub() else { return };
        event.account_sub = sub.clone();
        event.is_dirty = true;
        let op = if is_new { "create" } else { "update" };
        let payload = serde_json::to_string(&EventOutboxPayload {
            event: event.clone(),
            apply_to_series,
        })
        .unwrap_or_default();
        if let Some(db) = &self.db {
            let _ = db.upsert_event(&event);
            let _ = db.enqueue_outbox(
                &sub,
                "calendar_event",
                op,
                &event.local_id,
                &payload,
                Utc::now().timestamp(),
            );
        }
        self.emit_snapshot();
        self.sync_all(false);
    }

    fn handle_delete_event(&mut self, local_id: &str, apply_to_series: bool) {
        let Some(sub) = self.active_sub() else { return };
        let existing = self
            .db
            .as_ref()
            .and_then(|d| d.get_event(local_id).ok())
            .flatten();
        if let Some(db) = &self.db {
            let _ = db.delete_event_local(local_id);
            if let Some(ev) = existing {
                if ev.google_event_id.is_some() {
                    let payload = serde_json::to_string(&EventOutboxPayload {
                        event: ev,
                        apply_to_series,
                    })
                    .unwrap_or_default();
                    let _ = db.enqueue_outbox(
                        &sub,
                        "calendar_event",
                        "delete",
                        local_id,
                        &payload,
                        Utc::now().timestamp(),
                    );
                }
            }
        }
        self.emit_snapshot();
        self.sync_all(false);
    }

    // -------------------------------------------------------------------------
    // Free Cloud Save (`drive.appdata`)
    // -------------------------------------------------------------------------

    fn sync_cloud_save_on_startup(&mut self) {
        if !self.flags.cloud_save_enabled {
            return;
        }
        let Some(acc) = self.db.as_ref().and_then(|d| d.active_account().ok()).flatten() else {
            return;
        };
        let scopes = GrantedScopes::parse(&acc.granted_scopes);
        if !scopes.drive_appdata {
            return;
        }

        if self.mock_mode {
            if self.mock_backend.offline {
                return;
            }
            if let Some(cloud) = self.mock_backend.cloud_save.clone() {
                match drive_save::decide_cloud_merge(&self.latest_save, &cloud) {
                    CloudMergeDecision::PullCloud => {
                        if drive_save::apply_cloud_save_with_backup(&self.save_path, &cloud).is_ok()
                        {
                            self.latest_save = cloud.clone();
                            self.emit(SyncEvent::CloudSavePulled(cloud));
                            self.emit(SyncEvent::Toast("Cloud Save restored!".to_string()));
                        }
                    }
                    CloudMergeDecision::PushLocal => {
                        self.mock_backend.cloud_save = Some(self.latest_save.clone());
                    }
                    CloudMergeDecision::InSync => {}
                }
            } else {
                self.mock_backend.cloud_save = Some(self.latest_save.clone());
            }
            return;
        }

        let Ok(token) = self.ensure_valid_access_token(&acc) else {
            return;
        };
        match drive_save::download_cloud_save(&token) {
            Ok(Some((file_id, cloud))) => {
                self.drive_file_id = Some(file_id.clone());
                match drive_save::decide_cloud_merge(&self.latest_save, &cloud) {
                    CloudMergeDecision::PullCloud => {
                        if drive_save::apply_cloud_save_with_backup(&self.save_path, &cloud).is_ok()
                        {
                            self.latest_save = cloud.clone();
                            self.emit(SyncEvent::CloudSavePulled(cloud));
                            self.emit(SyncEvent::Toast("Cloud Save restored!".to_string()));
                        }
                    }
                    CloudMergeDecision::PushLocal => {
                        if let Ok(id) =
                            drive_save::upload_cloud_save(&token, Some(&file_id), &self.latest_save)
                        {
                            self.drive_file_id = Some(id);
                            self.last_cloud_upload = Instant::now();
                            self.pending_cloud_upload = false;
                        }
                    }
                    CloudMergeDecision::InSync => {}
                }
            }
            Ok(None) => {
                if let Ok(id) = drive_save::upload_cloud_save(&token, None, &self.latest_save) {
                    self.drive_file_id = Some(id);
                    self.last_cloud_upload = Instant::now();
                    self.pending_cloud_upload = false;
                }
            }
            Err(_) => {}
        }
    }

    fn try_upload_cloud_save(&mut self) {
        if !self.flags.cloud_save_enabled {
            self.pending_cloud_upload = false;
            return;
        }
        let Some(acc) = self.db.as_ref().and_then(|d| d.active_account().ok()).flatten() else {
            return;
        };
        let scopes = GrantedScopes::parse(&acc.granted_scopes);
        if !scopes.drive_appdata {
            self.pending_cloud_upload = false;
            return;
        }

        if self.mock_mode {
            if !self.mock_backend.offline {
                self.mock_backend.cloud_save = Some(self.latest_save.clone());
                self.last_cloud_upload = Instant::now();
                self.pending_cloud_upload = false;
            }
            return;
        }

        let Ok(token) = self.ensure_valid_access_token(&acc) else {
            return;
        };
        if let Ok(id) = drive_save::upload_cloud_save(
            &token,
            self.drive_file_id.as_deref(),
            &self.latest_save,
        ) {
            self.drive_file_id = Some(id);
            self.last_cloud_upload = Instant::now();
            self.pending_cloud_upload = false;
        }
    }
}
