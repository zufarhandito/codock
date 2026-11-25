//! Google Calendar v3 synchronous REST client (`ureq` + `rustls`).
//! Uses `singleEvents=true` across a rolling `-30d..+90d` window so Google expands
//! RRULEs, exceptions, and DST transitions server-side with zero binary bloat.

use crate::sync::db::{CalendarEventRow, CalendarRow};
use crate::sync::oauth::url_encode;
use chrono::{Duration as ChronoDuration, Utc};
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug)]
pub enum CalendarApiError {
    Unauthorized,
    Conflict409Or412,
    Network(String),
    Other(String),
}

impl std::fmt::Display for CalendarApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalendarApiError::Unauthorized => write!(f, "Unauthorized (401)"),
            CalendarApiError::Conflict409Or412 => write!(f, "ETag conflict (409/412)"),
            CalendarApiError::Network(e) => write!(f, "Network error: {e}"),
            CalendarApiError::Other(e) => write!(f, "{e}"),
        }
    }
}

fn map_ureq_err(err: ureq::Error) -> CalendarApiError {
    match err {
        ureq::Error::Status(401, _) => CalendarApiError::Unauthorized,
        ureq::Error::Status(409 | 412, _) => CalendarApiError::Conflict409Or412,
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            CalendarApiError::Other(format!("HTTP {code}: {body}"))
        }
        ureq::Error::Transport(t) => CalendarApiError::Network(t.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct CalendarListResponse {
    #[serde(default)]
    items: Vec<CalendarListItem>,
}

#[derive(Debug, Deserialize)]
struct CalendarListItem {
    id: String,
    #[serde(default)]
    summary: String,
    #[serde(rename = "backgroundColor", default)]
    background_color: Option<String>,
    #[serde(default)]
    primary: bool,
    #[serde(rename = "accessRole", default)]
    access_role: String,
}

#[derive(Debug, Deserialize)]
struct EventListResponse {
    #[serde(default)]
    items: Vec<GoogleEventItem>,
}

#[derive(Debug, Deserialize)]
struct EventDateTime {
    #[serde(rename = "dateTime", default)]
    date_time: Option<String>,
    #[serde(default)]
    date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleEventItem {
    id: String,
    #[serde(rename = "recurringEventId", default)]
    recurring_event_id: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    start: Option<EventDateTime>,
    #[serde(default)]
    end: Option<EventDateTime>,
    #[serde(default)]
    status: Option<String>,
    #[serde(rename = "hangoutLink", default)]
    hangout_link: Option<String>,
    #[serde(default)]
    etag: Option<String>,
    #[serde(default)]
    updated: Option<String>,
}

fn convert_event(
    account_sub: &str,
    calendar_id: &str,
    item: GoogleEventItem,
) -> Option<CalendarEventRow> {
    let start = item.start?;
    let end = item.end?;
    let (start_iso, is_all_day) = if let Some(dt) = start.date_time {
        (dt, false)
    } else if let Some(d) = start.date {
        (d, true)
    } else {
        return None;
    };
    let end_iso = end.date_time.or(end.date).unwrap_or_else(|| start_iso.clone());

    Some(CalendarEventRow {
        local_id: format!("gcal:{}:{}", calendar_id, item.id),
        google_event_id: Some(item.id),
        recurring_event_id: item.recurring_event_id,
        account_sub: account_sub.to_string(),
        calendar_id: calendar_id.to_string(),
        summary: item.summary.unwrap_or_else(|| "(No title)".to_string()),
        description: item.description,
        location: item.location,
        start_iso,
        end_iso,
        is_all_day,
        status: item.status.unwrap_or_else(|| "confirmed".to_string()),
        hangout_link: item.hangout_link,
        etag: item.etag,
        updated_at: item.updated,
        is_dirty: false,
    })
}

pub fn fetch_calendar_list(
    access_token: &str,
    account_sub: &str,
) -> Result<Vec<CalendarRow>, CalendarApiError> {
    let resp = ureq::get("https://www.googleapis.com/calendar/v3/users/me/calendarList")
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(map_ureq_err)?;

    let parsed: CalendarListResponse = resp
        .into_json()
        .map_err(|e| CalendarApiError::Other(format!("calendarList parse failed: {e}")))?;

    Ok(parsed
        .items
        .into_iter()
        .map(|it| CalendarRow {
            calendar_id: it.id,
            account_sub: account_sub.to_string(),
            summary: if it.summary.is_empty() {
                "Primary".to_string()
            } else {
                it.summary
            },
            background_color: it.background_color,
            is_primary: it.primary,
            is_visible: true,
            access_role: if it.access_role.is_empty() {
                "reader".to_string()
            } else {
                it.access_role
            },
        })
        .collect())
}

/// Fetch sliding window `-30d` to `+90d` with `singleEvents=true&orderBy=startTime`.
pub fn fetch_events_sliding_window(
    access_token: &str,
    account_sub: &str,
    calendar_id: &str,
) -> Result<Vec<CalendarEventRow>, CalendarApiError> {
    let now = Utc::now();
    let time_min = (now - ChronoDuration::days(30)).to_rfc3339();
    let time_max = (now + ChronoDuration::days(90)).to_rfc3339();

    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events?singleEvents=true&orderBy=startTime&maxResults=250&timeMin={}&timeMax={}",
        url_encode(calendar_id),
        url_encode(&time_min),
        url_encode(&time_max),
    );

    let resp = ureq::get(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(map_ureq_err)?;

    let parsed: EventListResponse = resp
        .into_json()
        .map_err(|e| CalendarApiError::Other(format!("events parse failed: {e}")))?;

    Ok(parsed
        .items
        .into_iter()
        .filter_map(|it| convert_event(account_sub, calendar_id, it))
        .collect())
}

pub fn create_event(
    access_token: &str,
    ev: &CalendarEventRow,
) -> Result<CalendarEventRow, CalendarApiError> {
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events",
        url_encode(&ev.calendar_id)
    );
    let payload = event_to_google_payload(ev);
    let resp = ureq::post(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15))
        .send_json(payload)
        .map_err(map_ureq_err)?;

    let created: GoogleEventItem = resp
        .into_json()
        .map_err(|e| CalendarApiError::Other(format!("create_event parse failed: {e}")))?;
    convert_event(&ev.account_sub, &ev.calendar_id, created)
        .ok_or_else(|| CalendarApiError::Other("Google returned incomplete created event".to_string()))
}

pub fn patch_event(
    access_token: &str,
    ev: &CalendarEventRow,
    target_event_id: &str,
) -> Result<CalendarEventRow, CalendarApiError> {
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events/{}",
        url_encode(&ev.calendar_id),
        url_encode(target_event_id),
    );
    let mut req = ureq::patch(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15));
    if let Some(etag) = &ev.etag {
        req = req.set("If-Match", etag);
    }
    let resp = req
        .send_json(event_to_google_payload(ev))
        .map_err(map_ureq_err)?;

    let updated: GoogleEventItem = resp
        .into_json()
        .map_err(|e| CalendarApiError::Other(format!("patch_event parse failed: {e}")))?;
    convert_event(&ev.account_sub, &ev.calendar_id, updated)
        .ok_or_else(|| CalendarApiError::Other("Google returned incomplete patched event".to_string()))
}

pub fn delete_event(
    access_token: &str,
    calendar_id: &str,
    target_event_id: &str,
) -> Result<(), CalendarApiError> {
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events/{}",
        url_encode(calendar_id),
        url_encode(target_event_id),
    );
    let res = ureq::delete(&url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(15))
        .call();
    match res {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(404 | 410, _)) => Ok(()), // already deleted on server
        Err(e) => Err(map_ureq_err(e)),
    }
}

fn event_to_google_payload(ev: &CalendarEventRow) -> serde_json::Value {
    let (start_val, end_val) = if ev.is_all_day {
        (
            serde_json::json!({ "date": &ev.start_iso }),
            serde_json::json!({ "date": &ev.end_iso }),
        )
    } else {
        (
            serde_json::json!({ "dateTime": &ev.start_iso }),
            serde_json::json!({ "dateTime": &ev.end_iso }),
        )
    };
    let mut obj = serde_json::json!({
        "summary": &ev.summary,
        "start": start_val,
        "end": end_val,
    });
    if let Some(desc) = &ev.description {
        obj["description"] = serde_json::json!(desc);
    }
    if let Some(loc) = &ev.location {
        obj["location"] = serde_json::json!(loc);
    }
    obj
}
