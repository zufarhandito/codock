//! Full offline `--mock-google` simulator that operates end-to-end against real `codock_sync.db`.

use crate::core::state::SaveData;
use crate::sync::calendar_api::CalendarApiError;
use crate::sync::db::{
    CalendarEventRow, CalendarRow, GoogleAccountRow, GoogleTaskRow, TaskListRow,
};
use crate::sync::oauth::GrantedScopes;
use crate::sync::profile;
use chrono::{Datelike, Duration as ChronoDuration, Local, TimeZone, Utc};
use std::path::Path;

pub const MOCK_SUB: &str = "mock-sub-001";

#[derive(Debug)]
pub struct MockGoogleBackend {
    pub offline: bool,
    pub next_seq: u64,
    pub calendars: Vec<CalendarRow>,
    pub events: Vec<CalendarEventRow>,
    pub task_lists: Vec<TaskListRow>,
    pub tasks: Vec<GoogleTaskRow>,
    pub cloud_save: Option<SaveData>,
    pub simulated_phone_completed: bool,
}

impl MockGoogleBackend {
    pub fn new() -> Self {
        let now_local = Local::now();
        let today = now_local.date_naive();
        let tomorrow = today + ChronoDuration::days(1);

        // Compute upcoming Saturday for weekend event
        let days_to_sat = (6 - today.weekday().num_days_from_sunday() as i64).rem_euclid(7);
        let saturday = today + ChronoDuration::days(if days_to_sat == 0 { 7 } else { days_to_sat });
        let sunday = saturday + ChronoDuration::days(1);

        let make_dt = |date: chrono::NaiveDate, h: u32, m: u32| -> String {
            let naive = date.and_hms_opt(h, m, 0).unwrap();
            Local
                .from_local_datetime(&naive)
                .earliest()
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_else(|| format!("{}T{:02}:{:02}:00+07:00", date, h, m))
        };

        // Schedule a Deep Work block starting 15m from now (or right now + 45m) so user can test `[Focus]` immediately!
        let focus_start = now_local + ChronoDuration::minutes(5);
        let focus_end = focus_start + ChronoDuration::minutes(50);
        let standup_start = now_local + ChronoDuration::minutes(75);
        let standup_end = standup_start + ChronoDuration::minutes(30);
        let review_start = now_local + ChronoDuration::minutes(130);
        let review_end = review_start + ChronoDuration::minutes(45);

        let calendars = vec![
            CalendarRow {
                calendar_id: "primary".to_string(),
                account_sub: MOCK_SUB.to_string(),
                summary: "Personal".to_string(),
                background_color: Some("#79A368".to_string()),
                is_primary: true,
                is_visible: true,
                access_role: "owner".to_string(),
            },
            CalendarRow {
                calendar_id: "work@codock.dev".to_string(),
                account_sub: MOCK_SUB.to_string(),
                summary: "Work".to_string(),
                background_color: Some("#4C6B8A".to_string()),
                is_primary: false,
                is_visible: true,
                access_role: "owner".to_string(),
            },
            CalendarRow {
                calendar_id: "holidays@codock.dev".to_string(),
                account_sub: MOCK_SUB.to_string(),
                summary: "Holidays".to_string(),
                background_color: Some("#F0B954".to_string()),
                is_primary: false,
                is_visible: true,
                access_role: "reader".to_string(),
            },
        ];

        let events = vec![
            CalendarEventRow {
                local_id: "gcal:work@codock.dev:mock_ev_1".to_string(),
                google_event_id: Some("mock_ev_1".to_string()),
                recurring_event_id: None,
                account_sub: MOCK_SUB.to_string(),
                calendar_id: "work@codock.dev".to_string(),
                summary: "Deep Work: Coding".to_string(),
                description: Some("Ship Codock Build 2 Google sync cleanly.".to_string()),
                location: None,
                start_iso: focus_start.to_rfc3339(),
                end_iso: focus_end.to_rfc3339(),
                is_all_day: false,
                status: "confirmed".to_string(),
                hangout_link: None,
                etag: Some("\"mock-etag-1\"".to_string()),
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            CalendarEventRow {
                local_id: "gcal:work@codock.dev:mock_ev_2".to_string(),
                google_event_id: Some("mock_ev_2".to_string()),
                recurring_event_id: Some("mock_series_standup".to_string()),
                account_sub: MOCK_SUB.to_string(),
                calendar_id: "work@codock.dev".to_string(),
                summary: "Team Standup".to_string(),
                description: Some("Daily sync with riverbank crew.".to_string()),
                location: None,
                start_iso: standup_start.to_rfc3339(),
                end_iso: standup_end.to_rfc3339(),
                is_all_day: false,
                status: "confirmed".to_string(),
                hangout_link: Some("https://meet.google.com/cod-ock-dev".to_string()),
                etag: Some("\"mock-etag-2\"".to_string()),
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            CalendarEventRow {
                local_id: "gcal:primary:mock_ev_3".to_string(),
                google_event_id: Some("mock_ev_3".to_string()),
                recurring_event_id: None,
                account_sub: MOCK_SUB.to_string(),
                calendar_id: "primary".to_string(),
                summary: "Study: Rust Sync".to_string(),
                description: Some("Review SQLite WAL & PKCE notes.".to_string()),
                location: None,
                start_iso: review_start.to_rfc3339(),
                end_iso: review_end.to_rfc3339(),
                is_all_day: false,
                status: "confirmed".to_string(),
                hangout_link: None,
                etag: Some("\"mock-etag-3\"".to_string()),
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            CalendarEventRow {
                local_id: "gcal:primary:mock_ev_4".to_string(),
                google_event_id: Some("mock_ev_4".to_string()),
                recurring_event_id: None,
                account_sub: MOCK_SUB.to_string(),
                calendar_id: "primary".to_string(),
                summary: "Focus: Pixel Polish".to_string(),
                description: Some("Tweak Angler's Almanac layout.".to_string()),
                location: None,
                start_iso: make_dt(tomorrow, 9, 30),
                end_iso: make_dt(tomorrow, 10, 30),
                is_all_day: false,
                status: "confirmed".to_string(),
                hangout_link: None,
                etag: Some("\"mock-etag-4\"".to_string()),
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            CalendarEventRow {
                local_id: "gcal:holidays@codock.dev:mock_ev_5".to_string(),
                google_event_id: Some("mock_ev_5".to_string()),
                recurring_event_id: None,
                account_sub: MOCK_SUB.to_string(),
                calendar_id: "holidays@codock.dev".to_string(),
                summary: "Riverbank Fishing Day".to_string(),
                description: Some("Cozy weekend outdoors.".to_string()),
                location: None,
                start_iso: saturday.format("%Y-%m-%d").to_string(),
                end_iso: sunday.format("%Y-%m-%d").to_string(),
                is_all_day: true,
                status: "confirmed".to_string(),
                hangout_link: None,
                etag: Some("\"mock-etag-5\"".to_string()),
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
        ];

        let task_lists = vec![
            TaskListRow {
                list_id: "mock_list_primary".to_string(),
                account_sub: MOCK_SUB.to_string(),
                title: "My Tasks".to_string(),
            },
            TaskListRow {
                list_id: "mock_list_sprint".to_string(),
                account_sub: MOCK_SUB.to_string(),
                title: "Work Sprint".to_string(),
            },
        ];

        let tasks = vec![
            GoogleTaskRow {
                local_id: "gtask:mock_list_primary:mt1".to_string(),
                google_task_id: Some("mt1".to_string()),
                account_sub: MOCK_SUB.to_string(),
                list_id: "mock_list_primary".to_string(),
                title: "Review Codock sync tests".to_string(),
                notes: None,
                due_iso: None,
                completed: false,
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            GoogleTaskRow {
                local_id: "gtask:mock_list_primary:mt2".to_string(),
                google_task_id: Some("mt2".to_string()),
                account_sub: MOCK_SUB.to_string(),
                list_id: "mock_list_primary".to_string(),
                title: "Pack coffee thermos".to_string(),
                notes: None,
                due_iso: None,
                completed: false,
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            GoogleTaskRow {
                local_id: "gtask:mock_list_sprint:mt3".to_string(),
                google_task_id: Some("mt3".to_string()),
                account_sub: MOCK_SUB.to_string(),
                list_id: "mock_list_sprint".to_string(),
                title: "Ship Phase 2A Google Sync".to_string(),
                notes: None,
                due_iso: None,
                completed: false,
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
            GoogleTaskRow {
                local_id: "gtask:mock_list_sprint:mt4".to_string(),
                google_task_id: Some("mt4".to_string()),
                account_sub: MOCK_SUB.to_string(),
                list_id: "mock_list_sprint".to_string(),
                title: "Draft Almanac 720x480 wireframe".to_string(),
                notes: None,
                due_iso: None,
                completed: false,
                updated_at: Some(Utc::now().to_rfc3339()),
                is_dirty: false,
            },
        ];

        Self {
            offline: false,
            next_seq: 100,
            calendars,
            events,
            task_lists,
            tasks,
            cloud_save: None,
            simulated_phone_completed: false,
        }
    }

    pub fn make_account(&self, avatar_dir: &Path) -> (GoogleAccountRow, Vec<u8>) {
        let avatar_rgba = profile::generate_mock_angler_avatar_24x24();
        let avatar_path = avatar_dir.join(format!("{}.png", MOCK_SUB));
        let _ = profile::save_avatar_png(&avatar_path, &avatar_rgba);
        let row = GoogleAccountRow {
            sub: MOCK_SUB.to_string(),
            email: "angler@example.com".to_string(),
            display_name: "Codock Angler".to_string(),
            avatar_url: Some("mock://angler".to_string()),
            avatar_pixel_path: Some(avatar_path.to_string_lossy().into_owned()),
            granted_scopes: GrantedScopes::full_mock().raw,
            last_sync_at: Some(Utc::now().timestamp()),
            is_active: true,
        };
        (row, avatar_rgba)
    }

    pub fn create_event(&mut self, ev: &CalendarEventRow) -> Result<CalendarEventRow, CalendarApiError> {
        if self.offline {
            return Err(CalendarApiError::Network("Mock offline mode".to_string()));
        }
        self.next_seq += 1;
        let gid = format!("mock_ev_{}", self.next_seq);
        let mut created = ev.clone();
        created.google_event_id = Some(gid.clone());
        created.local_id = format!("gcal:{}:{}", ev.calendar_id, gid);
        created.etag = Some(format!("\"mock-etag-{}\"", self.next_seq));
        created.updated_at = Some(Utc::now().to_rfc3339());
        created.is_dirty = false;
        self.events.push(created.clone());
        Ok(created)
    }

    pub fn update_event(&mut self, ev: &CalendarEventRow) -> Result<CalendarEventRow, CalendarApiError> {
        if self.offline {
            return Err(CalendarApiError::Network("Mock offline mode".to_string()));
        }
        self.next_seq += 1;
        let mut updated = ev.clone();
        updated.etag = Some(format!("\"mock-etag-{}\"", self.next_seq));
        updated.updated_at = Some(Utc::now().to_rfc3339());
        updated.is_dirty = false;
        if let Some(slot) = self
            .events
            .iter_mut()
            .find(|e| e.google_event_id == ev.google_event_id || e.local_id == ev.local_id)
        {
            *slot = updated.clone();
        } else {
            self.events.push(updated.clone());
        }
        Ok(updated)
    }

    pub fn delete_event(&mut self, google_event_id: &str) -> Result<(), CalendarApiError> {
        if self.offline {
            return Err(CalendarApiError::Network("Mock offline mode".to_string()));
        }
        self.events
            .retain(|e| e.google_event_id.as_deref() != Some(google_event_id));
        Ok(())
    }

    pub fn create_task(&mut self, list_id: &str, title: &str) -> Result<GoogleTaskRow, String> {
        if self.offline {
            return Err("Mock offline mode".to_string());
        }
        self.next_seq += 1;
        let gid = format!("mt_{}", self.next_seq);
        let row = GoogleTaskRow {
            local_id: format!("gtask:{list_id}:{gid}"),
            google_task_id: Some(gid),
            account_sub: MOCK_SUB.to_string(),
            list_id: list_id.to_string(),
            title: title.to_string(),
            notes: None,
            due_iso: None,
            completed: false,
            updated_at: Some(Utc::now().to_rfc3339()),
            is_dirty: false,
        };
        self.tasks.push(row.clone());
        Ok(row)
    }

    pub fn update_task(
        &mut self,
        google_task_id: &str,
        title: &str,
        completed: bool,
    ) -> Result<GoogleTaskRow, String> {
        if self.offline {
            return Err("Mock offline mode".to_string());
        }
        if let Some(t) = self
            .tasks
            .iter_mut()
            .find(|t| t.google_task_id.as_deref() == Some(google_task_id))
        {
            t.title = title.to_string();
            t.completed = completed;
            t.updated_at = Some(Utc::now().to_rfc3339());
            t.is_dirty = false;
            return Ok(t.clone());
        }
        Err("Mock task not found".to_string())
    }

    pub fn delete_task(&mut self, google_task_id: &str) -> Result<(), String> {
        if self.offline {
            return Err("Mock offline mode".to_string());
        }
        self.tasks
            .retain(|t| t.google_task_id.as_deref() != Some(google_task_id));
        Ok(())
    }
}
