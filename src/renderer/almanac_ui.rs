//! Module 2: "Angler's Almanac" — Compact Pixel-Journal Calendar & Event Editor Window.
//! Logical resolution: 432x286 (rendered at 2x = 864x572 by default, toggleable to 1x = 432x286).
//! Strictly adheres to `Cozy Riverbank 24` palette, nearest-neighbor scaling, and 1px `#241F2B` outlines.

use crate::assets::AssetBank;
use crate::core::state::GameState;
use crate::renderer::account_ui;
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::Framebuffer;
use crate::sync::db::CalendarEventRow;
use crate::sync::SyncCommand;
use chrono::{
    DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate, NaiveTime, TimeZone,
    Timelike, Utc,
};

pub const ALMANAC_W: u32 = 432;
pub const ALMANAC_H: u32 = 286;

const WEEK_VISIBLE_HOURS: u32 = 11;
const WEEK_HOUR_H: i32 = 19;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlmanacView {
    Month,
    Week,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorField {
    Title,
    Date,
    StartTime,
    EndTime,
    Description,
}

#[derive(Debug, Clone)]
pub struct EventEditorDraft {
    pub is_new: bool,
    pub local_id: String,
    pub google_event_id: Option<String>,
    pub recurring_event_id: Option<String>,
    pub etag: Option<String>,
    pub hangout_link: Option<String>,
    pub calendar_id: String,
    pub read_only: bool,
    pub title: String,
    pub date_str: String,
    pub all_day: bool,
    pub start_time: String,
    pub end_time: String,
    pub description: String,
    pub focused_field: EditorField,
}

#[derive(Debug, Clone)]
pub enum AlmanacModal {
    Editor(EventEditorDraft),
    RecurringConfirm {
        draft: EventEditorDraft,
        is_delete: bool,
    },
}

#[derive(Debug, Clone)]
pub struct AlmanacState {
    pub view: AlmanacView,
    pub heatmap_mode: bool,
    pub display_year: i32,
    pub display_month: u32,
    pub selected_date: NaiveDate,
    pub week_start_hour: u32,
    pub cal_scroll: usize,
    pub day_ev_scroll: usize,
    pub modal: Option<AlmanacModal>,
    pub notice: Option<String>,
    pub scale: u32,
}

impl AlmanacState {
    pub fn new(initial_scale: u32) -> Self {
        let today = Local::now().date_naive();
        Self {
            view: AlmanacView::Month,
            heatmap_mode: false,
            display_year: today.year(),
            display_month: today.month(),
            selected_date: today,
            week_start_hour: 8,
            cal_scroll: 0,
            day_ev_scroll: 0,
            modal: None,
            notice: None,
            scale: initial_scale.clamp(1, 2),
        }
    }

    pub fn jump_today(&mut self) {
        let today = Local::now().date_naive();
        self.selected_date = today;
        self.display_year = today.year();
        self.display_month = today.month();
        self.day_ev_scroll = 0;
    }

    pub fn step_period(&mut self, delta: i32) {
        match self.view {
            AlmanacView::Month => {
                let mut y = self.display_year;
                let mut m = self.display_month as i32 + delta;
                while m < 1 {
                    m += 12;
                    y -= 1;
                }
                while m > 12 {
                    m -= 12;
                    y += 1;
                }
                self.display_year = y;
                self.display_month = m as u32;
                let clamped_day = self
                    .selected_date
                    .day()
                    .min(days_in_month(self.display_year, self.display_month));
                if let Some(d) =
                    NaiveDate::from_ymd_opt(self.display_year, self.display_month, clamped_day)
                {
                    self.selected_date = d;
                }
                self.day_ev_scroll = 0;
            }
            AlmanacView::Week => {
                self.selected_date += ChronoDuration::days((delta as i64) * 7);
                self.display_year = self.selected_date.year();
                self.display_month = self.selected_date.month();
                self.day_ev_scroll = 0;
            }
        }
    }

    pub fn open_new_event(&mut self, state: &GameState, date: NaiveDate, start_hour: Option<u32>) {
        self.selected_date = date;
        self.display_year = date.year();
        self.display_month = date.month();
        self.notice = None;

        let default_cal = first_writable_calendar_id(state).unwrap_or_else(|| "primary".to_string());
        let sh = start_hour.unwrap_or_else(|| (Local::now().hour() + 1).clamp(8, 21));
        let eh = (sh + 1).min(23);
        let em = if sh == 23 { 59 } else { 0 };
        let local_id = format!(
            "local:ev:{}:{}",
            Utc::now().timestamp_millis(),
            fastrand::u32(1000..9999)
        );

        self.modal = Some(AlmanacModal::Editor(EventEditorDraft {
            is_new: true,
            local_id,
            google_event_id: None,
            recurring_event_id: None,
            etag: None,
            hangout_link: None,
            calendar_id: default_cal,
            read_only: false,
            title: String::new(),
            date_str: date.format("%Y-%m-%d").to_string(),
            all_day: false,
            start_time: format!("{:02}:00", sh),
            end_time: format!("{:02}:{:02}", eh, em),
            description: String::new(),
            focused_field: EditorField::Title,
        }));
    }

    pub fn open_edit_event(&mut self, state: &GameState, local_id: &str) {
        let Some(ev) = state
            .sync_ui
            .events
            .iter()
            .find(|e| e.local_id == local_id)
        else {
            return;
        };
        self.notice = None;
        let read_only = state
            .sync_ui
            .calendars
            .iter()
            .find(|c| c.calendar_id == ev.calendar_id)
            .map(|c| c.access_role == "reader")
            .unwrap_or(false);

        let (date, start_time, end_time) = if ev.is_all_day {
            let d = NaiveDate::parse_from_str(&ev.start_iso, "%Y-%m-%d")
                .unwrap_or(self.selected_date);
            (d, "09:00".to_string(), "10:00".to_string())
        } else if let Ok(st) = DateTime::parse_from_rfc3339(&ev.start_iso) {
            let st_l = st.with_timezone(&Local);
            let en_l = DateTime::parse_from_rfc3339(&ev.end_iso)
                .map(|e| e.with_timezone(&Local))
                .unwrap_or_else(|_| st_l + ChronoDuration::minutes(60));
            (
                st_l.date_naive(),
                st_l.format("%H:%M").to_string(),
                en_l.format("%H:%M").to_string(),
            )
        } else {
            (self.selected_date, "09:00".to_string(), "10:00".to_string())
        };

        self.selected_date = date;
        self.modal = Some(AlmanacModal::Editor(EventEditorDraft {
            is_new: false,
            local_id: ev.local_id.clone(),
            google_event_id: ev.google_event_id.clone(),
            recurring_event_id: ev.recurring_event_id.clone(),
            etag: ev.etag.clone(),
            hangout_link: ev.hangout_link.clone(),
            calendar_id: ev.calendar_id.clone(),
            read_only,
            title: ev.summary.clone(),
            date_str: date.format("%Y-%m-%d").to_string(),
            all_day: ev.is_all_day,
            start_time,
            end_time,
            description: ev.description.clone().unwrap_or_default(),
            focused_field: EditorField::Title,
        }));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlmanacAction {
    Close,
    SetView(AlmanacView),
    ToggleHeatmap,
    StepPeriod(i32),
    MoveSelectedDay(i64),
    JumpToday,
    NewEventOn(NaiveDate, Option<u32>),
    SyncNow,
    ToggleScale,
    SelectDate(NaiveDate),
    EditEvent(String),
    ToggleCalendar(String),
    ScrollCalendars(i32),
    ScrollDayEvents(i32),
    ScrollWeekHours(i32),
    ConnectGoogleFromAlmanac,
    // Modal actions
    ModalFocusField(EditorField),
    ModalCycleCalendar(i32),
    ModalToggleAllDay,
    ModalStepDate(i32),
    ModalStepStartTime(i32),
    ModalStepEndTime(i32),
    ModalSave,
    ModalDelete,
    ModalCancel,
    ModalOpenMeet(String),
    ModalStartFocus(String),
    RecurringConfirm { apply_to_series: bool },
    RecurringBack,
    HeaderDragArea,
    ModalBackdropNoop,
}

#[derive(Debug, Clone)]
pub struct AlmanacHitRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: AlmanacAction,
}

impl AlmanacHitRect {
    pub fn new(x: i32, y: i32, w: i32, h: i32, action: AlmanacAction) -> Self {
        Self { x, y, w, h, action }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Debug, Default)]
pub struct AlmanacOutcome {
    pub commands: Vec<SyncCommand>,
    pub close_window: bool,
    pub scale_changed: bool,
    pub start_drag: bool,
    pub redraw_main_widget: bool,
}

// ============================================================================
// Calendar Math & Event Projection Helpers
// ============================================================================

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let next_first = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    (next_first - first).num_days() as u32
}

/// Returns the 42 dates (6 weeks x 7 days, Sunday-first) for a Month Grid.
pub fn month_grid_dates(year: i32, month: u32) -> [NaiveDate; 42] {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let offset = first.weekday().num_days_from_sunday() as i64;
    let grid_start = first - ChronoDuration::days(offset);
    std::array::from_fn(|i| grid_start + ChronoDuration::days(i as i64))
}

/// Returns the 7 dates (Sunday..Saturday) containing `anchor`.
pub fn week_dates_for(anchor: NaiveDate) -> [NaiveDate; 7] {
    let offset = anchor.weekday().num_days_from_sunday() as i64;
    let start = anchor - ChronoDuration::days(offset);
    std::array::from_fn(|i| start + ChronoDuration::days(i as i64))
}

fn month_short(m: u32) -> &'static str {
    match m {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

fn weekday_short(wd: chrono::Weekday) -> &'static str {
    match wd {
        chrono::Weekday::Sun => "Sun",
        chrono::Weekday::Mon => "Mon",
        chrono::Weekday::Tue => "Tue",
        chrono::Weekday::Wed => "Wed",
        chrono::Weekday::Thu => "Thu",
        chrono::Weekday::Fri => "Fri",
        chrono::Weekday::Sat => "Sat",
    }
}

fn weekday_two(wd: chrono::Weekday) -> &'static str {
    match wd {
        chrono::Weekday::Sun => "Su",
        chrono::Weekday::Mon => "Mo",
        chrono::Weekday::Tue => "Tu",
        chrono::Weekday::Wed => "We",
        chrono::Weekday::Thu => "Th",
        chrono::Weekday::Fri => "Fr",
        chrono::Weekday::Sat => "Sa",
    }
}

fn text_color_on_bg(bg: [u8; 4]) -> [u8; 4] {
    let lum = 0.299 * (bg[0] as f32) + 0.587 * (bg[1] as f32) + 0.114 * (bg[2] as f32);
    if lum < 130.0 {
        palette::CREAM_PAPER
    } else {
        palette::INK_PLUM
    }
}

fn first_writable_calendar_id(state: &GameState) -> Option<String> {
    state
        .sync_ui
        .calendars
        .iter()
        .find(|c| c.is_primary && c.access_role != "reader")
        .or_else(|| {
            state
                .sync_ui
                .calendars
                .iter()
                .find(|c| c.access_role != "reader")
        })
        .map(|c| c.calendar_id.clone())
}

fn writable_calendar_ids(state: &GameState) -> Vec<String> {
    let mut ids: Vec<String> = state
        .sync_ui
        .calendars
        .iter()
        .filter(|c| c.access_role != "reader")
        .map(|c| c.calendar_id.clone())
        .collect();
    if ids.is_empty() {
        ids.push("primary".to_string());
    }
    ids
}

#[derive(Debug, Clone)]
struct ProjectedEvent<'a> {
    row: &'a CalendarEventRow,
    color: [u8; 4],
    is_all_day: bool,
    start_min: i32,
    end_min: i32,
    time_label: String,
}

fn is_calendar_visible(state: &GameState, calendar_id: &str) -> bool {
    state
        .sync_ui
        .calendars
        .iter()
        .find(|c| c.calendar_id == calendar_id)
        .map(|c| c.is_visible)
        .unwrap_or(true)
}

fn events_on_date<'a>(state: &'a GameState, date: NaiveDate) -> Vec<ProjectedEvent<'a>> {
    let mut out = Vec::new();
    for ev in &state.sync_ui.events {
        if ev.status == "cancelled" || !is_calendar_visible(state, &ev.calendar_id) {
            continue;
        }
        if ev.is_all_day {
            let Ok(sd) = NaiveDate::parse_from_str(&ev.start_iso, "%Y-%m-%d") else {
                continue;
            };
            let ed = NaiveDate::parse_from_str(&ev.end_iso, "%Y-%m-%d")
                .unwrap_or_else(|_| sd + ChronoDuration::days(1));
            let inclusive_end = if ed > sd {
                ed - ChronoDuration::days(1)
            } else {
                sd
            };
            if date >= sd && date <= inclusive_end {
                out.push(ProjectedEvent {
                    row: ev,
                    color: state.calendar_color(&ev.calendar_id),
                    is_all_day: true,
                    start_min: 0,
                    end_min: 24 * 60,
                    time_label: "ALL".to_string(),
                });
            }
        } else if let Ok(st) = DateTime::parse_from_rfc3339(&ev.start_iso) {
            let st_l = st.with_timezone(&Local);
            if st_l.date_naive() != date {
                continue;
            }
            let en_l = DateTime::parse_from_rfc3339(&ev.end_iso)
                .map(|e| e.with_timezone(&Local))
                .unwrap_or_else(|_| st_l + ChronoDuration::minutes(60));
            let start_min = (st_l.hour() * 60 + st_l.minute()) as i32;
            let end_min = if en_l.date_naive() == date {
                ((en_l.hour() * 60 + en_l.minute()) as i32).max(start_min + 15)
            } else {
                24 * 60
            };
            out.push(ProjectedEvent {
                row: ev,
                color: state.calendar_color(&ev.calendar_id),
                is_all_day: false,
                start_min,
                end_min,
                time_label: st_l.format("%H:%M").to_string(),
            });
        }
    }
    out.sort_by_key(|e| (!e.is_all_day, e.start_min));
    out
}

pub fn build_event_row_from_draft(
    draft: &EventEditorDraft,
    account_sub: &str,
) -> Result<CalendarEventRow, String> {
    let title = draft.title.trim();
    if title.is_empty() {
        return Err("Title cannot be empty".to_string());
    }
    let date = NaiveDate::parse_from_str(draft.date_str.trim(), "%Y-%m-%d")
        .map_err(|_| "Date must be YYYY-MM-DD".to_string())?;

    let (start_iso, end_iso) = if draft.all_day {
        let next_day = date + ChronoDuration::days(1);
        (
            date.format("%Y-%m-%d").to_string(),
            next_day.format("%Y-%m-%d").to_string(),
        )
    } else {
        let st_t = NaiveTime::parse_from_str(draft.start_time.trim(), "%H:%M")
            .map_err(|_| "Start time must be HH:MM".to_string())?;
        let en_t = NaiveTime::parse_from_str(draft.end_time.trim(), "%H:%M")
            .map_err(|_| "End time must be HH:MM".to_string())?;
        if en_t <= st_t {
            return Err("End time must be after start".to_string());
        }
        let st_naive = date.and_time(st_t);
        let en_naive = date.and_time(en_t);
        let st_iso = Local
            .from_local_datetime(&st_naive)
            .earliest()
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| format!("{}T{}:00+00:00", draft.date_str.trim(), draft.start_time.trim()));
        let en_iso = Local
            .from_local_datetime(&en_naive)
            .earliest()
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| format!("{}T{}:00+00:00", draft.date_str.trim(), draft.end_time.trim()));
        (st_iso, en_iso)
    };

    let desc = draft.description.trim();
    Ok(CalendarEventRow {
        local_id: draft.local_id.clone(),
        google_event_id: draft.google_event_id.clone(),
        recurring_event_id: draft.recurring_event_id.clone(),
        account_sub: account_sub.to_string(),
        calendar_id: draft.calendar_id.clone(),
        summary: title.to_string(),
        description: if desc.is_empty() {
            None
        } else {
            Some(desc.to_string())
        },
        location: None,
        start_iso,
        end_iso,
        is_all_day: draft.all_day,
        status: "confirmed".to_string(),
        hangout_link: draft.hangout_link.clone(),
        etag: draft.etag.clone(),
        updated_at: Some(Utc::now().to_rfc3339()),
        is_dirty: true,
    })
}

fn step_hhmm(raw: &str, delta_mins: i32) -> String {
    let mins = NaiveTime::parse_from_str(raw.trim(), "%H:%M")
        .map(|t| (t.hour() * 60 + t.minute()) as i32)
        .unwrap_or(9 * 60);
    let next = (mins + delta_mins).clamp(0, 23 * 60 + 45);
    format!("{:02}:{:02}", next / 60, next % 60)
}

// ============================================================================
// Pixel Rendering (`Cozy Riverbank 24`, 432x286)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn draw_btn(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    bg: [u8; 4],
    fg: [u8; 4],
    hits: &mut Vec<AlmanacHitRect>,
    action: AlmanacAction,
) {
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);
    let tw = font::measure_text(label);
    let tx = x + (w - tw) / 2;
    let ty = y + (h - font::GLYPH_H) / 2;
    font::draw_text_clipped(fb, tx.max(x + 2), ty, w - 4, label, fg);
    hits.push(AlmanacHitRect::new(x, y, w, h, action));
}

/// Tiny 7x7 crisp pixel star-stamp for days with completed Codock Focus Sessions.
fn draw_focus_stamp(fb: &mut Framebuffer, x: i32, y: i32) {
    const PATTERN: [&str; 7] = [
        "...#...",
        "..#*#..",
        ".#*#*#.",
        "#*#H#*#",
        ".#*#*#.",
        "..#*#..",
        "...#...",
    ];
    for (dy, row) in PATTERN.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            let col = match ch {
                '#' => palette::INK_PLUM,
                '*' => palette::AMBER_GOLD,
                'H' => palette::HONEY_GLOW,
                _ => continue,
            };
            fb.put_pixel(x + dx as i32, y + dy as i32, col);
        }
    }
}

pub fn render_almanac(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    almanac: &AlmanacState,
    hits: &mut Vec<AlmanacHitRect>,
) {
    hits.clear();
    fb.resize_if_needed(ALMANAC_W, ALMANAC_H);

    // Journal page outer shell
    fb.fill_rect(0, 0, ALMANAC_W as i32, ALMANAC_H as i32, palette::CREAM_PAPER);
    fb.stroke_rect(0, 0, ALMANAC_W as i32, ALMANAC_H as i32, palette::INK_PLUM);
    fb.stroke_rect(
        1,
        1,
        ALMANAC_W as i32 - 2,
        ALMANAC_H as i32 - 2,
        palette::OAK_WARM,
    );

    render_header(fb, state, almanac, hits);
    render_sidebar(fb, assets, state, almanac, hits);

    match almanac.view {
        AlmanacView::Month => render_month_grid(fb, state, almanac, hits),
        AlmanacView::Week => render_week_schedule(fb, state, almanac, hits),
    }

    // Bottom status bar: active toast/notice, OR Focus Heatmap Legend, OR subtle shortcut hints
    if almanac.modal.is_none() {
        if let Some(toast) = almanac.notice.as_deref().or(state.toast_text.as_deref()) {
            fb.fill_rect(114, 268, 310, 12, palette::BARK_DARK);
            fb.stroke_rect(114, 268, 310, 12, palette::INK_PLUM);
            font::draw_text_clipped(fb, 118, 271, 302, toast, palette::HONEY_GLOW);
        } else if almanac.heatmap_mode && almanac.view == AlmanacView::Month {
            let (m_mins, m_days, _) =
                state.monthly_focus_summary(almanac.display_year, almanac.display_month);
            fb.fill_rect(114, 268, 310, 12, palette::PARCHMENT_MID);
            fb.stroke_rect(114, 268, 310, 12, palette::CEDAR_BASE);
            font::draw_text(fb, 118, 271, "HEAT:", palette::BARK_DARK);
            let tiers = [
                (palette::CREAM_PAPER, "0"),
                (palette::HONEY_GLOW, "1m"),
                (palette::SPROUT_TIP, "25m"),
                (palette::SAGE_LEAF, "1h"),
                (palette::PINE_BASE, "2h+"),
            ];
            let mut lx = 152;
            for (col, lbl) in tiers {
                fb.fill_rect(lx, 271, 6, 6, col);
                fb.stroke_rect(lx, 271, 6, 6, palette::INK_PLUM);
                font::draw_text(fb, lx + 8, 271, lbl, palette::BARK_DARK);
                lx += 10 + font::measure_text(lbl) + 4;
            }
            let sum_lbl = if m_mins >= 60 {
                format!("{}h{:02}m ({}d)", m_mins / 60, m_mins % 60, m_days)
            } else {
                format!("{}m ({}d)", m_mins, m_days)
            };
            let sw = font::measure_text(&sum_lbl);
            font::draw_text_clipped(
                fb,
                (420 - sw).max(lx + 4),
                271,
                (420 - lx).max(20),
                &sum_lbl,
                palette::PINE_BASE,
            );
        } else {
            fb.fill_rect(114, 268, 310, 12, palette::PARCHMENT_MID);
            fb.stroke_rect(114, 268, 310, 12, palette::CEDAR_BASE);
            font::draw_text_clipped(
                fb,
                118,
                271,
                302,
                "M:Mon W:Wk H:Heat T:Today N:New | Wheel:Scroll",
                palette::CEDAR_BASE,
            );
        }
    }

    if let Some(modal) = &almanac.modal {
        render_modal(fb, state, almanac, modal, hits);
    }
}

fn render_header(
    fb: &mut Framebuffer,
    state: &GameState,
    almanac: &AlmanacState,
    hits: &mut Vec<AlmanacHitRect>,
) {
    fb.fill_rect(1, 1, ALMANAC_W as i32 - 2, 19, palette::CEDAR_BASE);
    fb.fill_rect(1, 19, ALMANAC_W as i32 - 2, 1, palette::INK_PLUM);

    // Drag bar underneath buttons
    hits.push(AlmanacHitRect::new(
        1,
        1,
        ALMANAC_W as i32 - 2,
        19,
        AlmanacAction::HeaderDragArea,
    ));

    // Journal emblem + title
    draw_focus_stamp(fb, 6, 7);
    font::draw_text(fb, 17, 7, "ANGLER'S ALMANAC", palette::CREAM_PAPER);

    // View tabs
    let month_active = almanac.view == AlmanacView::Month;
    draw_btn(
        fb,
        142,
        4,
        42,
        13,
        "MONTH",
        if month_active {
            palette::AMBER_GOLD
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        AlmanacAction::SetView(AlmanacView::Month),
    );
    draw_btn(
        fb,
        186,
        4,
        38,
        13,
        "WEEK",
        if !month_active {
            palette::AMBER_GOLD
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        AlmanacAction::SetView(AlmanacView::Week),
    );

    draw_btn(
        fb,
        232,
        4,
        40,
        13,
        "TODAY",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        AlmanacAction::JumpToday,
    );

    draw_btn(
        fb,
        276,
        4,
        44,
        13,
        "+ NEW",
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        AlmanacAction::NewEventOn(almanac.selected_date, None),
    );

    // Sync button with live status LED
    fb.fill_rect(324, 4, 44, 13, palette::PARCHMENT_MID);
    fb.stroke_rect(324, 4, 44, 13, palette::INK_PLUM);
    let led_col = account_ui::sync_status_led_color(&state.sync_ui.status);
    fb.fill_rect(327, 8, 5, 5, led_col);
    fb.stroke_rect(327, 8, 5, 5, palette::INK_PLUM);
    font::draw_text(fb, 335, 7, "SYNC", palette::INK_PLUM);
    hits.push(AlmanacHitRect::new(324, 4, 44, 13, AlmanacAction::SyncNow));

    // 1x / 2x compact scale toggle
    let scale_lbl = if almanac.scale == 2 { "2x" } else { "1x" };
    draw_btn(
        fb,
        372,
        4,
        24,
        13,
        scale_lbl,
        palette::SAND_HIGHLIGHT,
        palette::INK_PLUM,
        hits,
        AlmanacAction::ToggleScale,
    );

    // Close button (frees Almanac RAM buffer on close!)
    draw_btn(
        fb,
        402,
        4,
        22,
        13,
        "X",
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        AlmanacAction::Close,
    );
}

fn render_sidebar(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    almanac: &AlmanacState,
    hits: &mut Vec<AlmanacHitRect>,
) {
    // -------------------------------------------------------------------------
    // Card 1: Month/Week Navigation + Monthly Focus Stamps Summary (y=24..64)
    // -------------------------------------------------------------------------
    fb.fill_rect(6, 24, 102, 40, palette::PARCHMENT_MID);
    fb.stroke_rect(6, 24, 102, 40, palette::CEDAR_BASE);

    draw_btn(
        fb,
        9,
        27,
        14,
        13,
        "<",
        palette::CREAM_PAPER,
        palette::INK_PLUM,
        hits,
        AlmanacAction::StepPeriod(-1),
    );
    let period_lbl = format!("{} {}", month_short(almanac.display_month), almanac.display_year);
    let pw = font::measure_text(&period_lbl);
    font::draw_text(fb, 57 - pw / 2, 30, &period_lbl, palette::INK_PLUM);
    draw_btn(
        fb,
        91,
        27,
        14,
        13,
        ">",
        palette::CREAM_PAPER,
        palette::INK_PLUM,
        hits,
        AlmanacAction::StepPeriod(1),
    );

    let (month_mins, _month_days, month_stamps) =
        state.monthly_focus_summary(almanac.display_year, almanac.display_month);
    draw_focus_stamp(fb, 9, 48);
    let m_summary = if month_mins >= 60 {
        format!("{}h{:02}", month_mins / 60, month_mins % 60)
    } else if month_mins > 0 {
        format!("{}m", month_mins)
    } else {
        format!("{}s", month_stamps)
    };
    font::draw_text_clipped(fb, 19, 48, 42, &m_summary, palette::BARK_DARK);
    draw_btn(
        fb,
        64,
        45,
        40,
        14,
        "HEAT",
        if almanac.heatmap_mode {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        AlmanacAction::ToggleHeatmap,
    );

    // -------------------------------------------------------------------------
    // Card 2: Calendars Filter List (y=68..154)
    // -------------------------------------------------------------------------
    fb.fill_rect(6, 68, 102, 86, palette::PARCHMENT_MID);
    fb.stroke_rect(6, 68, 102, 86, palette::CEDAR_BASE);
    font::draw_text(fb, 10, 72, "CALENDARS", palette::BARK_DARK);

    if !state.sync_ui.is_connected() {
        fb.blit_sprite(assets.get("fx_frog"), 0, 10, 86, None);
        font::draw_text_clipped(fb, 28, 88, 76, "Offline Mode", palette::INK_PLUM);
        font::draw_text_clipped(fb, 28, 98, 76, "Stamps saved", palette::CEDAR_BASE);
        draw_btn(
            fb,
            10,
            132,
            94,
            16,
            "CONNECT",
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ConnectGoogleFromAlmanac,
        );
    } else if state.sync_ui.calendars.is_empty() {
        font::draw_text_clipped(fb, 10, 92, 94, "Loading...", palette::MUTED_STONE);
    } else {
        let visible_cals = 4usize;
        let max_scroll = state.sync_ui.calendars.len().saturating_sub(visible_cals);
        let scroll = almanac.cal_scroll.min(max_scroll);
        if state.sync_ui.calendars.len() > visible_cals {
            draw_btn(
                fb,
                78,
                70,
                12,
                10,
                "^",
                palette::CREAM_PAPER,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ScrollCalendars(-1),
            );
            draw_btn(
                fb,
                92,
                70,
                12,
                10,
                "v",
                palette::CREAM_PAPER,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ScrollCalendars(1),
            );
        }

        for slot in 0..visible_cals {
            let Some(cal) = state.sync_ui.calendars.get(scroll + slot) else {
                break;
            };
            let ry = 85 + (slot as i32) * 16;
            let swatch = state.calendar_color(&cal.calendar_id);
            fb.fill_rect(10, ry + 1, 10, 10, if cal.is_visible { swatch } else { palette::CREAM_PAPER });
            fb.stroke_rect(10, ry + 1, 10, 10, palette::INK_PLUM);
            if cal.is_visible {
                font::draw_text(fb, 12, ry + 3, "v", text_color_on_bg(swatch));
            }
            let name = if cal.access_role == "reader" {
                format!("{}*", cal.summary)
            } else {
                cal.summary.clone()
            };
            let name_col = if cal.is_visible {
                palette::INK_PLUM
            } else {
                palette::MUTED_STONE
            };
            font::draw_text_clipped(fb, 24, ry + 3, 80, &name, name_col);
            hits.push(AlmanacHitRect::new(
                8,
                ry,
                98,
                14,
                AlmanacAction::ToggleCalendar(cal.calendar_id.clone()),
            ));
        }
    }

    // -------------------------------------------------------------------------
    // Card 3: Selected Day Inspector (y=158..280)
    // -------------------------------------------------------------------------
    fb.fill_rect(6, 158, 102, 122, palette::PARCHMENT_MID);
    fb.stroke_rect(6, 158, 102, 122, palette::CEDAR_BASE);

    let day_hdr = format!(
        "{} {} {}",
        weekday_short(almanac.selected_date.weekday()),
        almanac.selected_date.day(),
        month_short(almanac.selected_date.month())
    );
    font::draw_text_clipped(fb, 10, 162, 76, &day_hdr, palette::BARK_DARK);
    draw_btn(
        fb,
        90,
        160,
        14,
        12,
        "+",
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        AlmanacAction::NewEventOn(almanac.selected_date, None),
    );

    let day_events = events_on_date(state, almanac.selected_date);
    if day_events.is_empty() {
        font::draw_text_clipped(fb, 10, 184, 94, "No events", palette::MUTED_STONE);
        font::draw_text_clipped(fb, 10, 196, 94, "Click + to add", palette::CEDAR_BASE);
    } else {
        let visible = 4usize;
        let max_sc = day_events.len().saturating_sub(visible);
        let sc = almanac.day_ev_scroll.min(max_sc);
        for slot in 0..visible {
            let Some(ev) = day_events.get(sc + slot) else {
                break;
            };
            let ry = 175 + (slot as i32) * 21;
            fb.fill_rect(9, ry, 96, 19, palette::CREAM_PAPER);
            fb.stroke_rect(9, ry, 96, 19, palette::CEDAR_BASE);
            fb.fill_rect(10, ry + 1, 3, 17, ev.color);
            let time_tag = if ev.row.recurring_event_id.is_some() {
                format!("{} [R]", ev.time_label)
            } else {
                ev.time_label.clone()
            };
            font::draw_text_clipped(fb, 16, ry + 2, 86, &time_tag, palette::CEDAR_BASE);
            let title = if state.meeting_stealth_active {
                "[Event]"
            } else {
                &ev.row.summary
            };
            font::draw_text_clipped(fb, 16, ry + 10, 86, title, palette::INK_PLUM);
            hits.push(AlmanacHitRect::new(
                9,
                ry,
                96,
                19,
                AlmanacAction::EditEvent(ev.row.local_id.clone()),
            ));
        }
        if day_events.len() > visible {
            draw_btn(
                fb,
                10,
                258,
                44,
                10,
                "^",
                palette::CREAM_PAPER,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ScrollDayEvents(-1),
            );
            draw_btn(
                fb,
                58,
                258,
                44,
                10,
                "v",
                palette::CREAM_PAPER,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ScrollDayEvents(1),
            );
        }
    }

    // Selected Day Focus Minutes & Stamps badge
    let key = almanac.selected_date.format("%Y-%m-%d").to_string();
    let stamps = state.save.focus_stamps.get(&key).copied().unwrap_or(0);
    let day_mins = state.focus_minutes_for_day(&key);
    if (stamps > 0 || day_mins > 0) && day_events.len() <= 4 {
        fb.fill_rect(9, 261, 96, 15, palette::HONEY_GLOW);
        fb.stroke_rect(9, 261, 96, 15, palette::OAK_WARM);
        draw_focus_stamp(fb, 12, 265);
        let focus_badge = if day_mins >= 60 {
            format!("{}h{:02}m ({}*)", day_mins / 60, day_mins % 60, stamps)
        } else if day_mins > 0 {
            format!("{}m ({}*)", day_mins, stamps)
        } else {
            format!("{} Focus Stamp", stamps)
        };
        font::draw_text_clipped(fb, 23, 265, 80, &focus_badge, palette::BARK_DARK);
    }
}

fn heatmap_cell_bg(mins: u32, in_month: bool) -> [u8; 4] {
    match mins {
        0 => {
            if in_month {
                palette::CREAM_PAPER
            } else {
                palette::PARCHMENT_MID
            }
        }
        1..=24 => palette::HONEY_GLOW,
        25..=59 => palette::SPROUT_TIP,
        60..=119 => palette::SAGE_LEAF,
        _ => palette::PINE_BASE,
    }
}

fn render_month_grid(
    fb: &mut Framebuffer,
    state: &GameState,
    almanac: &AlmanacState,
    hits: &mut Vec<AlmanacHitRect>,
) {
    let grid_x = 115;
    let col_w = 44;
    let row_h = 38;
    let header_y = 24;
    let grid_y = 38;

    // Weekday Header Strip (7 x 44 = 308px)
    const DAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
    for (col, lbl) in DAYS.iter().enumerate() {
        let cx = grid_x + (col as i32) * col_w;
        let bg = if col == 0 || col == 6 {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(cx, header_y, col_w, 13, bg);
        fb.stroke_rect(cx, header_y, col_w, 13, palette::CEDAR_BASE);
        let tw = font::measure_text(lbl);
        font::draw_text(fb, cx + (col_w - tw) / 2, header_y + 3, lbl, palette::BARK_DARK);
    }

    let today = Local::now().date_naive();
    let dates = month_grid_dates(almanac.display_year, almanac.display_month);

    for (idx, date) in dates.iter().enumerate() {
        let row = (idx / 7) as i32;
        let col = (idx % 7) as i32;
        let cx = grid_x + col * col_w;
        let cy = grid_y + row * row_h;

        let in_month = date.month() == almanac.display_month;
        let is_today = *date == today;
        let is_selected = *date == almanac.selected_date;
        let dkey = date.format("%Y-%m-%d").to_string();
        let day_mins = state.focus_minutes_for_day(&dkey);
        let stamps = state.save.focus_stamps.get(&dkey).copied().unwrap_or(0);

        let cell_bg = if almanac.heatmap_mode {
            heatmap_cell_bg(day_mins, in_month)
        } else if is_today {
            palette::HONEY_GLOW
        } else if in_month {
            palette::CREAM_PAPER
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(cx, cy, col_w, row_h, cell_bg);
        fb.stroke_rect(cx, cy, col_w, row_h, palette::CEDAR_BASE);

        if is_selected {
            fb.stroke_rect(cx + 1, cy + 1, col_w - 2, row_h - 2, palette::DENIM_COZY);
        } else if is_today {
            fb.stroke_rect(cx + 1, cy + 1, col_w - 2, row_h - 2, palette::AMBER_GOLD);
        }

        // Click anywhere in cell selects date
        hits.push(AlmanacHitRect::new(
            cx,
            cy,
            col_w,
            row_h,
            AlmanacAction::SelectDate(*date),
        ));

        let dark_heat = almanac.heatmap_mode && day_mins >= 120;
        // Day number
        let num_col = if dark_heat {
            palette::CREAM_PAPER
        } else if is_today {
            palette::TERRACOTTA
        } else if in_month {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        };
        font::draw_text(fb, cx + 3, cy + 3, &date.day().to_string(), num_col);

        // Codock Focus Stamp badge on top-right of cell
        if stamps > 0 {
            draw_focus_stamp(fb, cx + col_w - 10, cy + 2);
            if stamps > 1 {
                let s_txt = format!("{}", stamps.min(9));
                font::draw_text(
                    fb,
                    cx + col_w - 17,
                    cy + 3,
                    &s_txt,
                    if dark_heat {
                        palette::HONEY_GLOW
                    } else {
                        palette::CEDAR_BASE
                    },
                );
            }
        }

        let evs = events_on_date(state, *date);
        if almanac.heatmap_mode {
            // Heatmap focus-duration readout + subtle bottom event color dots
            if day_mins > 0 {
                let mlbl = if day_mins >= 60 {
                    format!("{}h{:02}", day_mins / 60, day_mins % 60)
                } else {
                    format!("{}m", day_mins)
                };
                let tw = font::measure_text(&mlbl);
                let fg = if dark_heat {
                    palette::HONEY_GLOW
                } else {
                    palette::INK_PLUM
                };
                font::draw_text_clipped(
                    fb,
                    cx + ((col_w - tw) / 2).max(2),
                    cy + 16,
                    col_w - 4,
                    &mlbl,
                    fg,
                );
            }
            for (i, ev) in evs.iter().take(5).enumerate() {
                let dx = cx + 4 + (i as i32) * 7;
                fb.fill_rect(dx, cy + row_h - 7, 5, 4, ev.color);
                fb.stroke_rect(dx, cy + row_h - 7, 5, 4, palette::INK_PLUM);
            }
        } else {
            // Up to 2 event pills + "+N" overflow indicator
            for (i, ev) in evs.iter().take(2).enumerate() {
                let py = cy + 12 + (i as i32) * 10;
                fb.fill_rect(cx + 2, py, col_w - 4, 9, ev.color);
                fb.stroke_rect(cx + 2, py, col_w - 4, 9, palette::INK_PLUM);
                let fg = text_color_on_bg(ev.color);
                let txt = if state.meeting_stealth_active {
                    "Event".to_string()
                } else if ev.row.recurring_event_id.is_some() {
                    format!("R:{}", ev.row.summary)
                } else {
                    ev.row.summary.clone()
                };
                font::draw_text_clipped(fb, cx + 4, py + 1, col_w - 8, &txt, fg);
                hits.push(AlmanacHitRect::new(
                    cx + 2,
                    py,
                    col_w - 4,
                    9,
                    AlmanacAction::EditEvent(ev.row.local_id.clone()),
                ));
            }
            if evs.len() > 2 {
                font::draw_text(
                    fb,
                    cx + 4,
                    cy + 30,
                    &format!("+{} more", evs.len() - 2),
                    palette::BARK_DARK,
                );
            }
        }
    }
}

fn render_week_schedule(
    fb: &mut Framebuffer,
    state: &GameState,
    almanac: &AlmanacState,
    hits: &mut Vec<AlmanacHitRect>,
) {
    let gutter_x = 114;
    let gutter_w = 30;
    let days_x = gutter_x + gutter_w; // 144
    let col_w = 40; // 7 * 40 = 280 -> ends at 424
    let hdr_y = 24;
    let allday_y = 40;
    let grid_y = 55;

    let today = Local::now().date_naive();
    let week = week_dates_for(almanac.selected_date);

    // Hour scroll buttons inside top-left gutter
    draw_btn(
        fb,
        gutter_x,
        hdr_y,
        14,
        15,
        "^",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        AlmanacAction::ScrollWeekHours(-2),
    );
    draw_btn(
        fb,
        gutter_x + 15,
        hdr_y,
        14,
        15,
        "v",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        AlmanacAction::ScrollWeekHours(2),
    );

    // All-day gutter label
    fb.fill_rect(gutter_x, allday_y, gutter_w, 14, palette::PARCHMENT_MID);
    fb.stroke_rect(gutter_x, allday_y, gutter_w, 14, palette::CEDAR_BASE);
    font::draw_text(fb, gutter_x + 4, allday_y + 4, "ALL", palette::BARK_DARK);

    // Day Headers + All-Day row
    for (col, date) in week.iter().enumerate() {
        let cx = days_x + (col as i32) * col_w;
        let is_today = *date == today;
        let is_sel = *date == almanac.selected_date;
        let hdr_bg = if is_today {
            palette::AMBER_GOLD
        } else if is_sel {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(cx, hdr_y, col_w, 15, hdr_bg);
        fb.stroke_rect(cx, hdr_y, col_w, 15, palette::CEDAR_BASE);
        let lbl = format!("{} {}", weekday_two(date.weekday()), date.day());
        font::draw_text(fb, cx + 4, hdr_y + 4, &lbl, palette::INK_PLUM);
        hits.push(AlmanacHitRect::new(
            cx,
            hdr_y,
            col_w,
            15,
            AlmanacAction::SelectDate(*date),
        ));

        // All-Day slot
        fb.fill_rect(cx, allday_y, col_w, 14, palette::CREAM_PAPER);
        fb.stroke_rect(cx, allday_y, col_w, 14, palette::CEDAR_BASE);
        let evs = events_on_date(state, *date);
        if let Some(ad) = evs.iter().find(|e| e.is_all_day) {
            fb.fill_rect(cx + 2, allday_y + 2, col_w - 4, 10, ad.color);
            fb.stroke_rect(cx + 2, allday_y + 2, col_w - 4, 10, palette::INK_PLUM);
            let txt = if state.meeting_stealth_active {
                "All"
            } else {
                &ad.row.summary
            };
            font::draw_text_clipped(
                fb,
                cx + 4,
                allday_y + 4,
                col_w - 8,
                txt,
                text_color_on_bg(ad.color),
            );
            hits.push(AlmanacHitRect::new(
                cx + 2,
                allday_y + 2,
                col_w - 4,
                10,
                AlmanacAction::EditEvent(ad.row.local_id.clone()),
            ));
        }
    }

    // Hourly Grid Background & Clickable Empty Slots
    let start_h = almanac.week_start_hour.min(24 - WEEK_VISIBLE_HOURS);
    let total_grid_h = (WEEK_VISIBLE_HOURS as i32) * WEEK_HOUR_H;
    fb.fill_rect(
        gutter_x,
        grid_y,
        gutter_w + 7 * col_w,
        total_grid_h,
        palette::CREAM_PAPER,
    );

    for slot in 0..WEEK_VISIBLE_HOURS {
        let hour = start_h + slot;
        let ry = grid_y + (slot as i32) * WEEK_HOUR_H;

        // Gutter hour label
        fb.fill_rect(gutter_x, ry, gutter_w, WEEK_HOUR_H, palette::PARCHMENT_MID);
        fb.stroke_rect(gutter_x, ry, gutter_w, WEEK_HOUR_H, palette::CEDAR_BASE);
        font::draw_text(
            fb,
            gutter_x + 2,
            ry + 2,
            &format!("{:02}h", hour),
            palette::BARK_DARK,
        );

        for (col, date) in week.iter().enumerate() {
            let cx = days_x + (col as i32) * col_w;
            let cell_bg = if *date == today {
                palette::HONEY_GLOW
            } else if slot % 2 == 1 {
                palette::CREAM_PAPER
            } else {
                [0xF8, 0xF1, 0xE2, 0xFF] // wait -> stick strictly to Cozy Riverbank 24!
            };
            let _ = cell_bg;
            let strict_bg = if *date == today {
                palette::HONEY_GLOW
            } else {
                palette::CREAM_PAPER
            };
            fb.fill_rect(cx, ry, col_w, WEEK_HOUR_H, strict_bg);
            fb.fill_rect(cx, ry, col_w, 1, palette::PARCHMENT_MID);
            fb.fill_rect(cx, ry, 1, WEEK_HOUR_H, palette::PARCHMENT_MID);

            hits.push(AlmanacHitRect::new(
                cx,
                ry,
                col_w,
                WEEK_HOUR_H,
                AlmanacAction::NewEventOn(*date, Some(hour)),
            ));
        }
    }

    // Outer frame of week grid + crisp vertical scroll track on right edge
    fb.stroke_rect(
        days_x,
        grid_y,
        7 * col_w,
        total_grid_h,
        palette::CEDAR_BASE,
    );
    let track_x = days_x + 7 * col_w + 1;
    fb.fill_rect(track_x, grid_y, 3, total_grid_h, palette::PARCHMENT_MID);
    let thumb_h = ((WEEK_VISIBLE_HOURS as i32 * total_grid_h) / 24).max(18);
    let max_start = (24 - WEEK_VISIBLE_HOURS).max(1) as i32;
    let thumb_y = grid_y + ((start_h as i32) * (total_grid_h - thumb_h)) / max_start;
    fb.fill_rect(track_x, thumb_y, 3, thumb_h, palette::CEDAR_BASE);

    // Timed Event Blocks
    let window_start_min = (start_h * 60) as i32;
    let window_end_min = ((start_h + WEEK_VISIBLE_HOURS) * 60) as i32;

    for (col, date) in week.iter().enumerate() {
        let cx = days_x + (col as i32) * col_w;
        let evs = events_on_date(state, *date);
        for ev in evs.into_iter().filter(|e| !e.is_all_day) {
            if ev.end_min <= window_start_min || ev.start_min >= window_end_min {
                continue;
            }
            let clamped_s = ev.start_min.max(window_start_min);
            let clamped_e = ev.end_min.min(window_end_min);
            let top = grid_y + ((clamped_s - window_start_min) * WEEK_HOUR_H) / 60;
            let bot = grid_y + ((clamped_e - window_start_min) * WEEK_HOUR_H) / 60;
            let h = (bot - top).max(12).min(grid_y + total_grid_h - top);
            let bx = cx + 2;
            let bw = col_w - 4;

            fb.fill_rect(bx, top, bw, h, ev.color);
            fb.stroke_rect(bx, top, bw, h, palette::INK_PLUM);

            let fg = text_color_on_bg(ev.color);
            let title = if state.meeting_stealth_active {
                "Event".to_string()
            } else if ev.row.recurring_event_id.is_some() {
                format!("R:{}", ev.row.summary)
            } else {
                ev.row.summary.clone()
            };
            font::draw_text_clipped(fb, bx + 2, top + 2, bw - 4, &title, fg);
            if h >= 22 {
                font::draw_text_clipped(fb, bx + 2, top + 11, bw - 4, &ev.time_label, fg);
            }
            hits.push(AlmanacHitRect::new(
                bx,
                top,
                bw,
                h,
                AlmanacAction::EditEvent(ev.row.local_id.clone()),
            ));
        }

        // Current-time needle on Today's column
        if *date == today {
            let now = Local::now();
            let now_min = (now.hour() * 60 + now.minute()) as i32;
            if now_min >= window_start_min && now_min <= window_end_min {
                let ny = grid_y + ((now_min - window_start_min) * WEEK_HOUR_H) / 60;
                fb.fill_rect(cx, ny, col_w, 2, palette::SOFT_BERRY);
                fb.fill_rect(cx - 2, ny - 1, 4, 4, palette::SOFT_BERRY);
            }
        }
    }
}

fn render_modal(
    fb: &mut Framebuffer,
    state: &GameState,
    almanac: &AlmanacState,
    modal: &AlmanacModal,
    hits: &mut Vec<AlmanacHitRect>,
) {
    // Capture all background clicks while modal is open
    hits.push(AlmanacHitRect::new(
        0,
        0,
        ALMANAC_W as i32,
        ALMANAC_H as i32,
        AlmanacAction::ModalBackdropNoop,
    ));

    // Subtle pixel checkerboard dither dim over background (100% hard alpha, Cozy Ink Plum)
    for y in (20..ALMANAC_H as i32).step_by(2) {
        for x in (2..ALMANAC_W as i32 - 2).step_by(2) {
            fb.put_pixel(x, y, palette::DEEP_SLATE);
        }
    }

    match modal {
        AlmanacModal::Editor(draft) => render_editor_modal(fb, state, almanac, draft, hits),
        AlmanacModal::RecurringConfirm { draft, is_delete } => {
            render_recurring_modal(fb, draft, *is_delete, hits);
        }
    }
}

fn render_editor_modal(
    fb: &mut Framebuffer,
    state: &GameState,
    almanac: &AlmanacState,
    draft: &EventEditorDraft,
    hits: &mut Vec<AlmanacHitRect>,
) {
    let mx = 74;
    let my = 32;
    let mw = 284;
    let mh = 222;

    // Shadow & Panel
    fb.fill_rect(mx + 3, my + 3, mw, mh, palette::INK_PLUM);
    fb.fill_rect(mx, my, mw, mh, palette::CREAM_PAPER);
    fb.stroke_rect(mx, my, mw, mh, palette::INK_PLUM);

    // Modal Titlebar
    fb.fill_rect(mx + 1, my + 1, mw - 2, 17, palette::CEDAR_BASE);
    fb.fill_rect(mx + 1, my + 18, mw - 2, 1, palette::INK_PLUM);
    let hdr = if draft.is_new {
        "NEW CALENDAR EVENT"
    } else if draft.read_only {
        "VIEW EVENT (READ-ONLY)"
    } else {
        "EDIT CALENDAR EVENT"
    };
    font::draw_text(fb, mx + 8, my + 6, hdr, palette::CREAM_PAPER);
    draw_btn(
        fb,
        mx + mw - 22,
        my + 3,
        18,
        13,
        "X",
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        AlmanacAction::ModalCancel,
    );

    let blink = ((state.anim_time * 2.2) as u32) % 2 == 0;
    let label_x = mx + 10;
    let field_x = mx + 68;
    let field_w = mw - 78;

    // 1. Title
    let y1 = my + 26;
    font::draw_text(fb, label_x, y1 + 4, "Title:", palette::BARK_DARK);
    draw_text_input(
        fb,
        field_x,
        y1,
        field_w,
        15,
        &draft.title,
        "Event title...",
        draft.focused_field == EditorField::Title && !draft.read_only,
        blink,
        hits,
        AlmanacAction::ModalFocusField(EditorField::Title),
    );

    // 2. Calendar selector
    let y2 = y1 + 21;
    font::draw_text(fb, label_x, y2 + 4, "Calendar:", palette::BARK_DARK);
    let cal_name = state
        .sync_ui
        .calendars
        .iter()
        .find(|c| c.calendar_id == draft.calendar_id)
        .map(|c| c.summary.as_str())
        .unwrap_or("Primary");
    let cal_col = state.calendar_color(&draft.calendar_id);
    if !draft.read_only {
        draw_btn(
            fb,
            field_x,
            y2,
            16,
            15,
            "<",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalCycleCalendar(-1),
        );
        draw_btn(
            fb,
            field_x + field_w - 16,
            y2,
            16,
            15,
            ">",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalCycleCalendar(1),
        );
    }
    let mid_x = if draft.read_only { field_x } else { field_x + 18 };
    let mid_w = if draft.read_only {
        field_w
    } else {
        field_w - 36
    };
    fb.fill_rect(mid_x, y2, mid_w, 15, palette::PARCHMENT_MID);
    fb.stroke_rect(mid_x, y2, mid_w, 15, palette::CEDAR_BASE);
    fb.fill_rect(mid_x + 4, y2 + 3, 9, 9, cal_col);
    fb.stroke_rect(mid_x + 4, y2 + 3, 9, 9, palette::INK_PLUM);
    font::draw_text_clipped(fb, mid_x + 17, y2 + 4, mid_w - 21, cal_name, palette::INK_PLUM);

    // 3. Date + All-Day toggle
    let y3 = y2 + 21;
    font::draw_text(fb, label_x, y3 + 4, "Date:", palette::BARK_DARK);
    if !draft.read_only {
        draw_btn(
            fb,
            field_x,
            y3,
            15,
            15,
            "<",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalStepDate(-1),
        );
    }
    let dx = if draft.read_only { field_x } else { field_x + 17 };
    draw_text_input(
        fb,
        dx,
        y3,
        72,
        15,
        &draft.date_str,
        "YYYY-MM-DD",
        draft.focused_field == EditorField::Date && !draft.read_only,
        blink,
        hits,
        AlmanacAction::ModalFocusField(EditorField::Date),
    );
    if !draft.read_only {
        draw_btn(
            fb,
            dx + 74,
            y3,
            15,
            15,
            ">",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalStepDate(1),
        );
    }

    // All-Day toggle
    let ad_x = field_x + 111;
    let ad_w = field_w - 111;
    let ad_bg = if draft.all_day {
        palette::SAGE_LEAF
    } else {
        palette::PARCHMENT_MID
    };
    if draft.read_only {
        fb.fill_rect(ad_x, y3, ad_w, 15, ad_bg);
        fb.stroke_rect(ad_x, y3, ad_w, 15, palette::INK_PLUM);
        font::draw_text(
            fb,
            ad_x + 6,
            y3 + 4,
            if draft.all_day { "All-Day: ON" } else { "All-Day: OFF" },
            palette::INK_PLUM,
        );
    } else {
        draw_btn(
            fb,
            ad_x,
            y3,
            ad_w,
            15,
            if draft.all_day { "All-Day: ON" } else { "All-Day: OFF" },
            ad_bg,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalToggleAllDay,
        );
    }

    // 4. Start & End Time (when not all-day)
    let y4 = y3 + 21;
    font::draw_text(fb, label_x, y4 + 4, "Time:", palette::BARK_DARK);
    if draft.all_day {
        fb.fill_rect(field_x, y4, field_w, 15, palette::PARCHMENT_MID);
        fb.stroke_rect(field_x, y4, field_w, 15, palette::CEDAR_BASE);
        font::draw_text(fb, field_x + 6, y4 + 4, "All-day event", palette::MUTED_STONE);
    } else {
        if !draft.read_only {
            draw_btn(
                fb,
                field_x,
                y4,
                14,
                15,
                "-",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ModalStepStartTime(-15),
            );
        }
        let sx = if draft.read_only { field_x } else { field_x + 16 };
        draw_text_input(
            fb,
            sx,
            y4,
            44,
            15,
            &draft.start_time,
            "09:00",
            draft.focused_field == EditorField::StartTime && !draft.read_only,
            blink,
            hits,
            AlmanacAction::ModalFocusField(EditorField::StartTime),
        );
        if !draft.read_only {
            draw_btn(
                fb,
                sx + 46,
                y4,
                14,
                15,
                "+",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ModalStepStartTime(15),
            );
        }

        font::draw_text(fb, field_x + 81, y4 + 4, "to", palette::BARK_DARK);

        let ex_base = field_x + 98;
        if !draft.read_only {
            draw_btn(
                fb,
                ex_base,
                y4,
                14,
                15,
                "-",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ModalStepEndTime(-15),
            );
        }
        let ex = if draft.read_only { ex_base } else { ex_base + 16 };
        draw_text_input(
            fb,
            ex,
            y4,
            44,
            15,
            &draft.end_time,
            "10:00",
            draft.focused_field == EditorField::EndTime && !draft.read_only,
            blink,
            hits,
            AlmanacAction::ModalFocusField(EditorField::EndTime),
        );
        if !draft.read_only {
            draw_btn(
                fb,
                ex + 46,
                y4,
                14,
                15,
                "+",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                AlmanacAction::ModalStepEndTime(15),
            );
        }
    }

    // 5. Description
    let y5 = y4 + 21;
    font::draw_text(fb, label_x, y5 + 4, "Notes:", palette::BARK_DARK);
    draw_text_input(
        fb,
        field_x,
        y5,
        field_w,
        34,
        &draft.description,
        "Optional description...",
        draft.focused_field == EditorField::Description && !draft.read_only,
        blink,
        hits,
        AlmanacAction::ModalFocusField(EditorField::Description),
    );

    // Notice / Recurring hint
    let y_hint = y5 + 40;
    if let Some(err) = &almanac.notice {
        fb.fill_rect(label_x, y_hint, mw - 20, 14, palette::TERRACOTTA);
        fb.stroke_rect(label_x, y_hint, mw - 20, 14, palette::INK_PLUM);
        font::draw_text_clipped(fb, label_x + 4, y_hint + 3, mw - 28, err, palette::CREAM_PAPER);
    } else if draft.recurring_event_id.is_some() {
        font::draw_text_clipped(
            fb,
            label_x,
            y_hint + 3,
            mw - 20,
            "Recurring series: Save/Delete asks scope.",
            palette::DENIM_COZY,
        );
    } else {
        font::draw_text_clipped(
            fb,
            label_x,
            y_hint + 3,
            mw - 20,
            "Tab: next field | Enter: save | Esc: cancel",
            palette::MUTED_STONE,
        );
    }

    // Footer Action Buttons
    let fy = my + mh - 26;
    let mut bx = mx + 10;

    if !draft.read_only {
        draw_btn(
            fb,
            bx,
            fy,
            52,
            18,
            "SAVE",
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalSave,
        );
        bx += 56;
    }

    if !draft.is_new && !draft.read_only {
        draw_btn(
            fb,
            bx,
            fy,
            52,
            18,
            "DELETE",
            palette::TERRACOTTA,
            palette::CREAM_PAPER,
            hits,
            AlmanacAction::ModalDelete,
        );
        bx += 56;
    }

    if let Some(link) = &draft.hangout_link {
        draw_btn(
            fb,
            bx,
            fy,
            48,
            18,
            "MEET",
            palette::DENIM_COZY,
            palette::CREAM_PAPER,
            hits,
            AlmanacAction::ModalOpenMeet(link.clone()),
        );
        bx += 52;
    }

    if !draft.is_new {
        draw_btn(
            fb,
            bx,
            fy,
            48,
            18,
            "FOCUS",
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            AlmanacAction::ModalStartFocus(draft.local_id.clone()),
        );
    }

    draw_btn(
        fb,
        mx + mw - 58,
        fy,
        48,
        18,
        "CANCEL",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        AlmanacAction::ModalCancel,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_text_input(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    value: &str,
    placeholder: &str,
    focused: bool,
    blink: bool,
    hits: &mut Vec<AlmanacHitRect>,
    action: AlmanacAction,
) {
    let bg = if focused {
        palette::CREAM_PAPER
    } else {
        palette::PARCHMENT_MID
    };
    let border = if focused {
        palette::DENIM_COZY
    } else {
        palette::CEDAR_BASE
    };
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, border);
    if focused {
        fb.stroke_rect(x + 1, y + 1, w - 2, h - 2, palette::RIVER_SHALLOW);
    }

    let cursor = if focused && blink { "_" } else { "" };
    if value.is_empty() && !focused {
        font::draw_text_clipped(fb, x + 4, y + 4, w - 8, placeholder, palette::MUTED_STONE);
    } else if h >= 28 {
        // Two-line display for description box
        let disp = format!("{value}{cursor}");
        let max_chars_per_line = ((w - 8) / font::CHAR_ADVANCE).max(1) as usize;
        let line1: String = disp.chars().take(max_chars_per_line).collect();
        let line2: String = disp
            .chars()
            .skip(max_chars_per_line)
            .take(max_chars_per_line)
            .collect();
        font::draw_text_clipped(fb, x + 4, y + 4, w - 8, &line1, palette::INK_PLUM);
        if !line2.is_empty() {
            font::draw_text_clipped(fb, x + 4, y + 15, w - 8, &line2, palette::INK_PLUM);
        }
    } else {
        let disp = format!("{value}{cursor}");
        font::draw_text_clipped(fb, x + 4, y + 4, w - 8, &disp, palette::INK_PLUM);
    }

    hits.push(AlmanacHitRect::new(x, y, w, h, action));
}

fn render_recurring_modal(
    fb: &mut Framebuffer,
    draft: &EventEditorDraft,
    is_delete: bool,
    hits: &mut Vec<AlmanacHitRect>,
) {
    let mx = 80;
    let my = 80;
    let mw = 272;
    let mh = 124;

    fb.fill_rect(mx + 3, my + 3, mw, mh, palette::INK_PLUM);
    fb.fill_rect(mx, my, mw, mh, palette::CREAM_PAPER);
    fb.stroke_rect(mx, my, mw, mh, palette::INK_PLUM);
    let hdr_bg = if is_delete {
        palette::TERRACOTTA
    } else {
        palette::DENIM_COZY
    };
    fb.fill_rect(mx + 1, my + 1, mw - 2, 16, hdr_bg);
    fb.fill_rect(mx + 1, my + 17, mw - 2, 1, palette::INK_PLUM);

    let hdr = if is_delete {
        "DELETE RECURRING EVENT"
    } else {
        "UPDATE RECURRING EVENT"
    };
    font::draw_text(fb, mx + 8, my + 5, hdr, palette::CREAM_PAPER);

    // Event context badge (title + occurrence date)
    let ev_info = format!("{} ({})", draft.title.trim(), draft.date_str.trim());
    fb.fill_rect(mx + 10, my + 23, mw - 20, 14, palette::PARCHMENT_MID);
    fb.stroke_rect(mx + 10, my + 23, mw - 20, 14, palette::CEDAR_BASE);
    font::draw_text_clipped(fb, mx + 14, my + 26, mw - 28, &ev_info, palette::BARK_DARK);

    let prompt = if is_delete {
        "Delete this date only, or whole series?"
    } else {
        "Apply edit to this date or whole series?"
    };
    font::draw_text_clipped(fb, mx + 10, my + 42, mw - 20, prompt, palette::INK_PLUM);

    draw_btn(
        fb,
        mx + 10,
        my + 55,
        122,
        18,
        "THIS EVENT ONLY",
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        AlmanacAction::RecurringConfirm {
            apply_to_series: false,
        },
    );
    draw_btn(
        fb,
        mx + 140,
        my + 55,
        122,
        18,
        "ALL IN SERIES",
        if is_delete {
            palette::TERRACOTTA
        } else {
            palette::AMBER_GOLD
        },
        if is_delete {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        AlmanacAction::RecurringConfirm {
            apply_to_series: true,
        },
    );

    font::draw_text_clipped(
        fb,
        mx + 14,
        my + 77,
        114,
        "Single date only",
        palette::PINE_BASE,
    );
    font::draw_text_clipped(
        fb,
        mx + 144,
        my + 77,
        116,
        if is_delete {
            "Removes all repeats!"
        } else {
            "Updates all repeats"
        },
        if is_delete {
            palette::TERRACOTTA
        } else {
            palette::CEDAR_BASE
        },
    );

    draw_btn(
        fb,
        mx + 102,
        my + 98,
        68,
        16,
        "BACK",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        AlmanacAction::RecurringBack,
    );
}

// ============================================================================
// Input & Action Handling
// ============================================================================

pub fn apply_almanac_action(
    state: &mut GameState,
    almanac: &mut AlmanacState,
    action: AlmanacAction,
) -> AlmanacOutcome {
    let mut out = AlmanacOutcome::default();
    match action {
        AlmanacAction::Close => {
            almanac.modal = None;
            out.close_window = true;
        }
        AlmanacAction::HeaderDragArea => {
            out.start_drag = true;
        }
        AlmanacAction::ModalBackdropNoop => {}
        AlmanacAction::SetView(v) => {
            almanac.view = v;
            almanac.display_year = almanac.selected_date.year();
            almanac.display_month = almanac.selected_date.month();
        }
        AlmanacAction::ToggleHeatmap => {
            almanac.heatmap_mode = !almanac.heatmap_mode;
            if almanac.heatmap_mode {
                almanac.view = AlmanacView::Month;
            }
            almanac.notice = None;
        }
        AlmanacAction::StepPeriod(delta) => almanac.step_period(delta),
        AlmanacAction::MoveSelectedDay(days) => {
            almanac.selected_date += ChronoDuration::days(days);
            almanac.display_year = almanac.selected_date.year();
            almanac.display_month = almanac.selected_date.month();
            almanac.day_ev_scroll = 0;
        }
        AlmanacAction::JumpToday => almanac.jump_today(),
        AlmanacAction::NewEventOn(date, hour) => {
            if !state.sync_ui.is_connected() {
                almanac.notice =
                    Some("Connect Google in SETUP -> ACCOUNT to sync events".to_string());
            } else {
                almanac.open_new_event(state, date, hour);
            }
        }
        AlmanacAction::SyncNow => {
            almanac.notice = None;
            out.commands.push(SyncCommand::SyncNow);
        }
        AlmanacAction::ToggleScale => {
            almanac.scale = if almanac.scale == 2 { 1 } else { 2 };
            out.scale_changed = true;
        }
        AlmanacAction::SelectDate(date) => {
            almanac.selected_date = date;
            almanac.display_year = date.year();
            almanac.display_month = date.month();
            almanac.day_ev_scroll = 0;
        }
        AlmanacAction::EditEvent(local_id) => {
            almanac.open_edit_event(state, &local_id);
        }
        AlmanacAction::ToggleCalendar(cal_id) => {
            if let Some(cal) = state
                .sync_ui
                .calendars
                .iter_mut()
                .find(|c| c.calendar_id == cal_id)
            {
                cal.is_visible = !cal.is_visible;
                out.commands.push(SyncCommand::ToggleCalendarVisible {
                    calendar_id: cal_id,
                    visible: cal.is_visible,
                });
                out.redraw_main_widget = true;
            }
        }
        AlmanacAction::ScrollCalendars(delta) => {
            let max_sc = state.sync_ui.calendars.len().saturating_sub(4);
            almanac.cal_scroll = (almanac.cal_scroll as i32 + delta).clamp(0, max_sc as i32) as usize;
        }
        AlmanacAction::ScrollDayEvents(delta) => {
            let max_sc = events_on_date(state, almanac.selected_date)
                .len()
                .saturating_sub(4);
            almanac.day_ev_scroll =
                (almanac.day_ev_scroll as i32 + delta).clamp(0, max_sc as i32) as usize;
        }
        AlmanacAction::ScrollWeekHours(delta) => {
            let max_h = (24 - WEEK_VISIBLE_HOURS) as i32;
            almanac.week_start_hour =
                (almanac.week_start_hour as i32 + delta).clamp(0, max_h) as u32;
        }
        AlmanacAction::ConnectGoogleFromAlmanac => {
            out.commands.push(SyncCommand::Connect);
            out.redraw_main_widget = true;
        }
        AlmanacAction::ModalFocusField(field) => {
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                if !draft.read_only {
                    draft.focused_field = field;
                }
            }
        }
        AlmanacAction::ModalCycleCalendar(delta) => {
            let ids = writable_calendar_ids(state);
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                let idx = ids
                    .iter()
                    .position(|id| id == &draft.calendar_id)
                    .unwrap_or(0) as i32;
                let next = (idx + delta).rem_euclid(ids.len() as i32) as usize;
                draft.calendar_id = ids[next].clone();
            }
        }
        AlmanacAction::ModalToggleAllDay => {
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                draft.all_day = !draft.all_day;
                if draft.all_day
                    && matches!(
                        draft.focused_field,
                        EditorField::StartTime | EditorField::EndTime
                    )
                {
                    draft.focused_field = EditorField::Title;
                }
            }
        }
        AlmanacAction::ModalStepDate(delta) => {
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                let cur = NaiveDate::parse_from_str(draft.date_str.trim(), "%Y-%m-%d")
                    .unwrap_or(almanac.selected_date);
                let next = cur + ChronoDuration::days(delta as i64);
                draft.date_str = next.format("%Y-%m-%d").to_string();
            }
        }
        AlmanacAction::ModalStepStartTime(delta) => {
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                draft.start_time = step_hhmm(&draft.start_time, delta);
                // Keep end_time at least 15m after start_time
                if let (Ok(st), Ok(en)) = (
                    NaiveTime::parse_from_str(&draft.start_time, "%H:%M"),
                    NaiveTime::parse_from_str(&draft.end_time, "%H:%M"),
                ) {
                    if en <= st {
                        draft.end_time = step_hhmm(&draft.start_time, 60);
                    }
                }
            }
        }
        AlmanacAction::ModalStepEndTime(delta) => {
            if let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal {
                draft.end_time = step_hhmm(&draft.end_time, delta);
            }
        }
        AlmanacAction::ModalSave => {
            let Some(AlmanacModal::Editor(draft)) = almanac.modal.clone() else {
                return out;
            };
            if draft.read_only {
                return out;
            }
            let sub = state
                .sync_ui
                .account
                .as_ref()
                .map(|a| a.sub.as_str())
                .unwrap_or("local");
            match build_event_row_from_draft(&draft, sub) {
                Ok(ev) => {
                    almanac.notice = None;
                    if !draft.is_new && draft.recurring_event_id.is_some() {
                        almanac.modal = Some(AlmanacModal::RecurringConfirm {
                            draft,
                            is_delete: false,
                        });
                    } else {
                        out.commands.push(SyncCommand::UpsertCalendarEvent {
                            event: ev,
                            is_new: draft.is_new,
                            apply_to_series: false,
                        });
                        almanac.modal = None;
                        out.redraw_main_widget = true;
                    }
                }
                Err(msg) => {
                    almanac.notice = Some(msg);
                }
            }
        }
        AlmanacAction::ModalDelete => {
            let Some(AlmanacModal::Editor(draft)) = almanac.modal.clone() else {
                return out;
            };
            if draft.is_new || draft.read_only {
                return out;
            }
            almanac.notice = None;
            if draft.recurring_event_id.is_some() {
                almanac.modal = Some(AlmanacModal::RecurringConfirm {
                    draft,
                    is_delete: true,
                });
            } else {
                out.commands.push(SyncCommand::DeleteCalendarEvent {
                    local_id: draft.local_id,
                    apply_to_series: false,
                });
                almanac.modal = None;
                out.redraw_main_widget = true;
            }
        }
        AlmanacAction::ModalCancel => {
            almanac.modal = None;
            almanac.notice = None;
        }
        AlmanacAction::ModalOpenMeet(url) => {
            if open::that(&url).is_ok() {
                state.set_toast("Opening Google Meet...");
            } else {
                almanac.notice = Some("Could not open browser".to_string());
            }
            out.redraw_main_widget = true;
        }
        AlmanacAction::ModalStartFocus(local_id) => {
            state.start_focus_for_event(&local_id);
            almanac.modal = None;
            out.redraw_main_widget = true;
        }
        AlmanacAction::RecurringConfirm { apply_to_series } => {
            let Some(AlmanacModal::RecurringConfirm { draft, is_delete }) = almanac.modal.take()
            else {
                return out;
            };
            if is_delete {
                out.commands.push(SyncCommand::DeleteCalendarEvent {
                    local_id: draft.local_id,
                    apply_to_series,
                });
                almanac.notice = Some(if apply_to_series {
                    "Deleted entire recurring series".to_string()
                } else {
                    "Deleted this event occurrence only".to_string()
                });
            } else {
                let sub = state
                    .sync_ui
                    .account
                    .as_ref()
                    .map(|a| a.sub.as_str())
                    .unwrap_or("local");
                if let Ok(ev) = build_event_row_from_draft(&draft, sub) {
                    out.commands.push(SyncCommand::UpsertCalendarEvent {
                        event: ev,
                        is_new: false,
                        apply_to_series,
                    });
                    almanac.notice = Some(if apply_to_series {
                        "Updated entire recurring series".to_string()
                    } else {
                        "Updated this event occurrence only".to_string()
                    });
                }
            }
            out.redraw_main_widget = true;
        }
        AlmanacAction::RecurringBack => {
            if let Some(AlmanacModal::RecurringConfirm { draft, .. }) = almanac.modal.take() {
                almanac.modal = Some(AlmanacModal::Editor(draft));
            }
        }
    }
    out
}

pub fn handle_almanac_char(almanac: &mut AlmanacState, ch: char) -> bool {
    if !ch.is_ascii() || ch.is_ascii_control() {
        return false;
    }
    let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal else {
        return false;
    };
    if draft.read_only {
        return false;
    }
    match draft.focused_field {
        EditorField::Title => {
            if draft.title.len() < 48 {
                draft.title.push(ch);
                return true;
            }
        }
        EditorField::Date => {
            if (ch.is_ascii_digit() || ch == '-') && draft.date_str.len() < 10 {
                draft.date_str.push(ch);
                return true;
            }
        }
        EditorField::StartTime => {
            if !draft.all_day && (ch.is_ascii_digit() || ch == ':') && draft.start_time.len() < 5 {
                draft.start_time.push(ch);
                return true;
            }
        }
        EditorField::EndTime => {
            if !draft.all_day && (ch.is_ascii_digit() || ch == ':') && draft.end_time.len() < 5 {
                draft.end_time.push(ch);
                return true;
            }
        }
        EditorField::Description => {
            if draft.description.len() < 90 {
                draft.description.push(ch);
                return true;
            }
        }
    }
    false
}

pub fn handle_almanac_backspace(almanac: &mut AlmanacState) -> bool {
    let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal else {
        return false;
    };
    if draft.read_only {
        return false;
    }
    match draft.focused_field {
        EditorField::Title => draft.title.pop().is_some(),
        EditorField::Date => draft.date_str.pop().is_some(),
        EditorField::StartTime => draft.start_time.pop().is_some(),
        EditorField::EndTime => draft.end_time.pop().is_some(),
        EditorField::Description => draft.description.pop().is_some(),
    }
}

pub fn handle_almanac_tab(almanac: &mut AlmanacState) -> bool {
    let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal else {
        return false;
    };
    if draft.read_only {
        return false;
    }
    draft.focused_field = match draft.focused_field {
        EditorField::Title => EditorField::Date,
        EditorField::Date => {
            if draft.all_day {
                EditorField::Description
            } else {
                EditorField::StartTime
            }
        }
        EditorField::StartTime => EditorField::EndTime,
        EditorField::EndTime => EditorField::Description,
        EditorField::Description => EditorField::Title,
    };
    true
}

pub fn handle_almanac_shift_tab(almanac: &mut AlmanacState) -> bool {
    let Some(AlmanacModal::Editor(draft)) = &mut almanac.modal else {
        return false;
    };
    if draft.read_only {
        return false;
    }
    draft.focused_field = match draft.focused_field {
        EditorField::Title => EditorField::Description,
        EditorField::Description => {
            if draft.all_day {
                EditorField::Date
            } else {
                EditorField::EndTime
            }
        }
        EditorField::EndTime => EditorField::StartTime,
        EditorField::StartTime => EditorField::Date,
        EditorField::Date => EditorField::Title,
    };
    true
}

/// Zone-aware mouse-wheel scroll ergonomics for Angler's Almanac:
/// - Over Sidebar Calendars (`x=6..108, y=68..154`) -> scrolls calendars list
/// - Over Sidebar Day Inspector (`x=6..108, y=158..280`) -> scrolls selected day's events
/// - Over Week Grid (`x>=114`, Week view) -> scrolls hourly timeline
/// - Over Month Grid (`x>=114`, Month view) -> steps previous / next month
pub fn handle_almanac_wheel(
    state: &mut GameState,
    almanac: &mut AlmanacState,
    lx: i32,
    ly: i32,
    delta_step: i32,
) -> bool {
    if almanac.modal.is_some() || delta_step == 0 {
        return false;
    }
    let action = if (6..=108).contains(&lx) && (68..=154).contains(&ly) {
        AlmanacAction::ScrollCalendars(delta_step)
    } else if (6..=108).contains(&lx) && (158..=280).contains(&ly) {
        AlmanacAction::ScrollDayEvents(delta_step)
    } else if lx >= 114 {
        match almanac.view {
            AlmanacView::Week => AlmanacAction::ScrollWeekHours(delta_step),
            AlmanacView::Month => AlmanacAction::StepPeriod(delta_step),
        }
    } else {
        return false;
    };
    let _ = apply_almanac_action(state, almanac, action);
    true
}

/// Single-key productivity shortcuts when no modal is open (`M`, `W`, `H`, `T`, `N`, `S`).
pub fn handle_almanac_shortcut(
    state: &mut GameState,
    almanac: &mut AlmanacState,
    ch: char,
) -> Option<AlmanacOutcome> {
    if almanac.modal.is_some() {
        return None;
    }
    let action = match ch.to_ascii_lowercase() {
        'm' => AlmanacAction::SetView(AlmanacView::Month),
        'w' => AlmanacAction::SetView(AlmanacView::Week),
        'h' => AlmanacAction::ToggleHeatmap,
        't' => AlmanacAction::JumpToday,
        'n' => AlmanacAction::NewEventOn(almanac.selected_date, None),
        's' => AlmanacAction::SyncNow,
        _ => return None,
    };
    Some(apply_almanac_action(state, almanac, action))
}
