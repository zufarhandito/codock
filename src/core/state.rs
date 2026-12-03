use chrono::{DateTime, Duration as ChronoDuration, Local, NaiveDate, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

use crate::audio::{AudioPreset, AudioSnapshot, MusicStation, SfxEvent};
use crate::core::biome::{self, BiomeId};
use crate::core::config::GameConfig;
use crate::core::crafting::{self, CraftCategory, CraftOutput, GearCategory};
use crate::core::dock::{DockEdge, DockState};
use crate::core::economy;
use crate::core::fishing::{CatchOutcome, FishingMachine, FishingPhase};
use crate::core::i18n::Locale;
use crate::core::journal::{self, JournalSaveData};
use crate::core::timer::{FocusTimer, TimerEvent, TimerMode, TimerPhase};
use crate::core::wardrobe::{self, AnglerAppearance, OutfitFilter, WardrobeSlot};
use crate::net::protocol::{
    sanitize_line, ClientMsg, GuestAppearanceDto, MAX_CHAT_CHARS, PROTOCOL_VERSION,
};
use crate::net::room::{ConnectionStatus, MultiplayerState, OutgoingNetAction, PendingRoomIntent};
use crate::net::NetEvent;
use crate::renderer::palette;
use crate::sync::db::{CalendarEventRow, CalendarRow, GoogleTaskRow, TaskListRow};
use crate::sync::{GoogleAccountView, SyncEvent, SyncFeatureFlags, SyncStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    Day,
    Evening,
    Night,
}

impl TimeOfDay {
    pub fn from_hour(hour: u32) -> Self {
        match hour {
            5..=9 => TimeOfDay::Morning,
            10..=15 => TimeOfDay::Day,
            16..=18 => TimeOfDay::Evening,
            _ => TimeOfDay::Night,
        }
    }

    pub fn from_setting(time_mode: &str, local_hour: u32) -> Self {
        match time_mode {
            "morning" => TimeOfDay::Morning,
            "day" => TimeOfDay::Day,
            "evening" => TimeOfDay::Evening,
            "night" => TimeOfDay::Night,
            _ => Self::from_hour(local_hour),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherKind {
    Sunny,
    Breezy,
    CozyRain,
    Misty,
}

impl WeatherKind {
    pub fn from_setting(mode: &str, auto_weather: WeatherKind, deep_work_active: bool) -> Self {
        match mode {
            "sunny" => WeatherKind::Sunny,
            "breezy" => WeatherKind::Breezy,
            "rain" => WeatherKind::CozyRain,
            "misty" => WeatherKind::Misty,
            _ => {
                if deep_work_active {
                    WeatherKind::CozyRain
                } else {
                    auto_weather
                }
            }
        }
    }

    pub fn speed_multiplier(self) -> f64 {
        match self {
            WeatherKind::Breezy | WeatherKind::CozyRain => 1.10,
            WeatherKind::Sunny | WeatherKind::Misty => 1.0,
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            WeatherKind::Sunny => "SUN",
            WeatherKind::Breezy => "BRZ",
            WeatherKind::CozyRain => "RAIN",
            WeatherKind::Misty => "MIST",
        }
    }

    pub fn next_auto(self, rng: &mut fastrand::Rng) -> Self {
        let choices = [
            WeatherKind::Sunny,
            WeatherKind::Breezy,
            WeatherKind::CozyRain,
            WeatherKind::Misty,
        ];
        // Pick a different weather for fresh atmosphere variety
        let mut pick = choices[rng.usize(0..choices.len())];
        if pick == self {
            let idx = (choices.iter().position(|w| *w == self).unwrap_or(0) + 1) % choices.len();
            pick = choices[idx];
        }
        pick
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickPopoverKind {
    Tasks,
    Agenda,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiMode {
    Minimized,
    QuickPopover(QuickPopoverKind),
    Expanded,
}

impl UiMode {
    pub fn is_popover(self) -> bool {
        matches!(self, UiMode::QuickPopover(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    FocusTasks,
    Audio,
    World,
    Bag,
    Shop,
    Setup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSubView {
    Tasks,
    Agenda,
    Stats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldSubView {
    Spots,
    Journal,
    Bundles,
    Fishpedia,
    Party,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BagSubView {
    Fish,
    Mats,
    Gear,
    Craft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopSubView {
    Store,
    Outfit,
    Orders,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardrobeTab {
    Slot(WardrobeSlot),
    Gear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupSubView {
    General,
    Account,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DailyOrderKind {
    CatchSpecies { item_id: String },
    CatchTrophyOrRare,
    CatchAnyOrHook { require_perfect: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyOrder {
    pub id: String,
    pub kind: DailyOrderKind,
    pub target: u32,
    pub progress: u32,
    pub reward_coins: u32,
    pub reward_bait_id: String,
    pub reward_bait_qty: u32,
    pub claimed: bool,
}

impl DailyOrder {
    pub fn is_claimable(&self) -> bool {
        !self.claimed && self.progress >= self.target
    }
}

fn default_grade() -> u8 {
    1
}

fn default_one_u8() -> u8 {
    1
}

fn default_auto_str() -> String {
    "auto".to_string()
}

fn default_none_str() -> String {
    "none".to_string()
}

fn default_hat_str() -> String {
    "hat_straw".to_string()
}

fn default_bobber_str() -> String {
    "bobber_classic".to_string()
}

fn default_skin_str() -> String {
    wardrobe::DEFAULT_SKIN.to_string()
}

fn default_hair_str() -> String {
    wardrobe::DEFAULT_HAIR.to_string()
}

fn default_shirt_str() -> String {
    wardrobe::DEFAULT_SHIRT.to_string()
}

fn default_outer_str() -> String {
    wardrobe::DEFAULT_OUTER.to_string()
}

fn default_scarf_str() -> String {
    wardrobe::DEFAULT_SCARF.to_string()
}

fn default_pants_str() -> String {
    wardrobe::DEFAULT_PANTS.to_string()
}

fn default_boots_str() -> String {
    wardrobe::DEFAULT_BOOTS.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BasketItem {
    pub item_id: String,
    pub weight_g: u32,
    #[serde(default = "default_grade")]
    pub grade: u8,
    #[serde(default)]
    pub locked: bool,
}

impl BasketItem {
    pub fn effective_grade(&self) -> u8 {
        self.grade.clamp(1, 3)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct CollectionEntry {
    pub caught_count: u32,
    pub max_weight_g: u32,
    #[serde(default)]
    pub best_grade: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub rewarded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct StatsData {
    pub total_focus_minutes: u32,
    pub completed_sessions: u32,
    #[serde(default)]
    pub perfect_hooks: u32,
    #[serde(default)]
    pub frog_blessings: u32,
    #[serde(default)]
    pub best_focus_streak: u32,
}

fn default_true() -> bool {
    true
}

fn default_focus_keywords() -> Vec<String> {
    vec![
        "focus".to_string(),
        "deep work".to_string(),
        "coding".to_string(),
        "study".to_string(),
        "belajar".to_string(),
        "kerja".to_string(),
    ]
}

fn default_meeting_keywords() -> Vec<String> {
    vec![
        "meeting".to_string(),
        "sync".to_string(),
        "standup".to_string(),
        "call".to_string(),
        "1:1".to_string(),
    ]
}

fn default_dock_ratio_permille() -> u16 {
    900
}

fn default_ambient_volume() -> u8 {
    65
}

fn default_sfx_volume() -> u8 {
    75
}

fn default_music_volume() -> u8 {
    70
}

fn default_music_station() -> MusicStation {
    MusicStation::LoFi
}

fn default_custom_focus_minutes() -> u32 {
    35
}

fn default_custom_break_minutes() -> u32 {
    5
}

fn default_mp_nickname() -> String {
    "Angler".to_string()
}

fn default_mp_server_url() -> String {
    "wss://codock.distnc.my.id/ws".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusSessionLog {
    pub date: String,
    pub minutes: u32,
    #[serde(default)]
    pub goal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SettingsData {
    pub scale: u32,
    pub sound_enabled: bool,
    #[serde(default = "default_ambient_volume")]
    pub ambient_volume: u8,
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: u8,
    #[serde(default = "default_music_volume")]
    pub music_volume: u8,
    #[serde(default = "default_music_station")]
    pub music_station: MusicStation,
    #[serde(default)]
    pub mixer_rain: bool,
    #[serde(default)]
    pub mixer_campfire: bool,
    #[serde(default)]
    pub mixer_breeze: bool,
    #[serde(default)]
    pub mixer_vinyl: bool,
    #[serde(default)]
    pub mixer_brown_noise: bool,
    #[serde(default)]
    pub mixer_thunder: bool,
    #[serde(default = "default_true")]
    pub pomodoro_auto_mood: bool,
    #[serde(default = "default_true")]
    pub diorama_music_notes: bool,
    #[serde(default = "default_true")]
    pub global_hotkeys_enabled: bool,
    #[serde(default = "default_auto_str")]
    pub language_override: String,
    #[serde(default = "default_custom_focus_minutes")]
    pub custom_focus_minutes: u32,
    #[serde(default = "default_custom_break_minutes")]
    pub custom_break_minutes: u32,
    #[serde(default)]
    pub launch_on_startup: bool,
    pub always_on_top: bool,
    pub time_mode: String,
    #[serde(default = "default_auto_str")]
    pub weather_mode: String,
    pub focus_minutes: u32,
    pub break_minutes: u32,
    #[serde(default)]
    pub dock_edge: DockEdge,
    #[serde(default = "default_dock_ratio_permille")]
    pub dock_ratio_permille: u16,
    #[serde(default)]
    pub dock_monitor_origin: Option<[i32; 2]>,
    #[serde(default = "default_true")]
    pub notch_auto_hide: bool,
    #[serde(default = "default_true")]
    pub google_calendar_enabled: bool,
    #[serde(default = "default_true")]
    pub google_tasks_enabled: bool,
    #[serde(default = "default_true")]
    pub google_auto_focus_calendar: bool,
    #[serde(default = "default_true")]
    pub google_cloud_save_enabled: bool,
    #[serde(default = "default_true")]
    pub meeting_stealth_enabled: bool,
    #[serde(default)]
    pub avatar_use_mascot: bool,
    #[serde(default = "default_focus_keywords")]
    pub focus_keywords: Vec<String>,
    #[serde(default = "default_meeting_keywords")]
    pub meeting_keywords: Vec<String>,
    /// Phase M1: Cozy Room Multiplayer preferences (100% opt-in, offline by default).
    #[serde(default = "default_mp_nickname")]
    pub mp_nickname: String,
    #[serde(default = "default_mp_server_url")]
    pub mp_server_url: String,
    #[serde(default)]
    pub mp_guest_id: String,
    #[serde(default)]
    pub mp_hide_guests_deep_work: bool,
    #[serde(default)]
    pub mp_mute_chat: bool,
    #[serde(default)]
    pub mp_mute_guest_sfx: bool,
}

impl SettingsData {
    pub fn dock_ratio(&self) -> f32 {
        (self.dock_ratio_permille.min(1000) as f32) / 1000.0
    }

    pub fn set_dock_ratio(&mut self, ratio: f32) {
        self.dock_ratio_permille = (ratio.clamp(0.0, 1.0) * 1000.0).round() as u16;
    }
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            scale: 2,
            sound_enabled: true,
            ambient_volume: default_ambient_volume(),
            sfx_volume: default_sfx_volume(),
            music_volume: default_music_volume(),
            music_station: default_music_station(),
            mixer_rain: false,
            mixer_campfire: false,
            mixer_breeze: false,
            mixer_vinyl: false,
            mixer_brown_noise: false,
            mixer_thunder: false,
            pomodoro_auto_mood: true,
            diorama_music_notes: true,
            global_hotkeys_enabled: true,
            language_override: "auto".to_string(),
            custom_focus_minutes: default_custom_focus_minutes(),
            custom_break_minutes: default_custom_break_minutes(),
            launch_on_startup: false,
            always_on_top: true,
            time_mode: "auto".to_string(),
            weather_mode: "auto".to_string(),
            focus_minutes: 25,
            break_minutes: 5,
            dock_edge: DockEdge::Bottom,
            dock_ratio_permille: default_dock_ratio_permille(),
            dock_monitor_origin: None,
            notch_auto_hide: true,
            google_calendar_enabled: true,
            google_tasks_enabled: true,
            google_auto_focus_calendar: true,
            google_cloud_save_enabled: true,
            meeting_stealth_enabled: true,
            avatar_use_mascot: false,
            focus_keywords: default_focus_keywords(),
            meeting_keywords: default_meeting_keywords(),
            mp_nickname: default_mp_nickname(),
            mp_server_url: default_mp_server_url(),
            mp_guest_id: String::new(),
            mp_hide_guests_deep_work: false,
            mp_mute_chat: false,
            mp_mute_guest_sfx: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveData {
    pub version: u32,
    pub coins: u32,
    pub rod_level: u8,
    pub basket_level: u8,
    #[serde(default = "default_one_u8")]
    pub boat_level: u8,
    pub equipped_bait: String,
    pub bait_counts: BTreeMap<String, u32>,
    pub basket: Vec<BasketItem>,
    pub collection: BTreeMap<String, CollectionEntry>,
    pub tasks: Vec<TaskItem>,
    pub stats: StatsData,
    pub settings: SettingsData,
    /// Unix epoch seconds of last local save update (used for Drive AppData smart merge).
    #[serde(default)]
    pub updated_at: i64,
    /// Almanac Focus Stamps keyed by `YYYY-MM-DD`.
    #[serde(default)]
    pub focus_stamps: BTreeMap<String, u32>,
    /// Daily focus minutes keyed by `YYYY-MM-DD` (last ~90 days kept for Weekly Pixel Chart & Cozy Streak).
    #[serde(default)]
    pub daily_focus_minutes: BTreeMap<String, u32>,
    /// Calendar event IDs that already awarded the +1 Star Bait / +15C Focus Block bonus.
    #[serde(default)]
    pub rewarded_focus_events: Vec<String>,
    /// Remaining catches boosted by Si Kodock's +15% Luck Blessing.
    #[serde(default)]
    pub frog_blessing_catches: u8,
    /// Date (`YYYY-MM-DD`) of active Daily Fishing Orders.
    #[serde(default)]
    pub daily_orders_date: String,
    /// Active Daily Fishing Orders (3 deterministic quests per day).
    #[serde(default)]
    pub daily_orders: Vec<DailyOrder>,
    /// Phase 4B: Passive bonus crafting materials (`mat_driftwood`, `mat_river_moss`, etc.).
    #[serde(default)]
    pub materials: BTreeMap<String, u32>,
    /// Phase 4B/4C: Unlocked charms, hats, custom bobbers, and dock decor IDs.
    #[serde(default = "crafting::default_unlocked_gear")]
    pub unlocked_gear: Vec<String>,
    /// Equipped passive charm (`"none"` or `"charm_*"`).
    #[serde(default = "default_none_str")]
    pub equipped_charm: String,
    /// Equipped Angler hat (`"hat_straw"` default or crafted `"hat_*"`).
    #[serde(default = "default_hat_str")]
    pub equipped_hat: String,
    /// Equipped custom bobber (`"bobber_classic"` default or crafted `"bobber_*"`).
    #[serde(default = "default_bobber_str")]
    pub equipped_bobber: String,
    /// Equipped wooden dock decor prop (`"none"` or crafted `"decor_*"`).
    #[serde(default = "default_none_str")]
    pub equipped_decor: String,
    /// Feature 16: Modular Angler Paper-Doll appearance (100% pure cosmetics, backward-compatible).
    #[serde(default = "default_skin_str")]
    pub equipped_skin: String,
    #[serde(default = "default_hair_str")]
    pub equipped_hair: String,
    #[serde(default = "default_shirt_str")]
    pub equipped_shirt: String,
    #[serde(default = "default_outer_str")]
    pub equipped_outer: String,
    #[serde(default = "default_scarf_str")]
    pub equipped_scarf: String,
    #[serde(default = "default_pants_str")]
    pub equipped_pants: String,
    #[serde(default = "default_boots_str")]
    pub equipped_boots: String,
    /// Active fishing biome ID (`"cozy_riverbank"`, `"bamboo_mist_gorge"`, etc.).
    #[serde(default = "biome::default_biome_id")]
    pub active_biome: String,
    /// Explicitly unlocked progression biome IDs (future-ready for Unlockable/Expedition gates).
    #[serde(default = "biome::default_unlocked_biomes")]
    pub unlocked_biomes: Vec<String>,
    /// Feature 21: "The Old Angler's Journal" story chapters, Grandpa letters & manual Cozy Bundles.
    #[serde(default)]
    pub journal: JournalSaveData,
    /// Feature 25: Current 1-line Focus Goal ("What am I working on?") & recent focus log.
    #[serde(default)]
    pub focus_goal: String,
    #[serde(default)]
    pub recent_focus_sessions: Vec<FocusSessionLog>,
}

impl Default for SaveData {
    fn default() -> Self {
        let mut bait_counts = BTreeMap::new();
        bait_counts.insert("bait_worm".to_string(), 3);
        bait_counts.insert("bait_star".to_string(), 1);
        Self {
            version: 1,
            coins: 25,
            rod_level: 1,
            basket_level: 1,
            boat_level: 1,
            equipped_bait: "none".to_string(),
            bait_counts,
            basket: Vec::new(),
            collection: BTreeMap::new(),
            tasks: vec![
                TaskItem {
                    id: "t1".to_string(),
                    title: "Start a focus session".to_string(),
                    completed: false,
                    rewarded: false,
                },
                TaskItem {
                    id: "t2".to_string(),
                    title: "Sell your first catch".to_string(),
                    completed: false,
                    rewarded: false,
                },
            ],
            stats: StatsData::default(),
            settings: SettingsData::default(),
            updated_at: 0,
            focus_stamps: BTreeMap::new(),
            daily_focus_minutes: BTreeMap::new(),
            rewarded_focus_events: Vec::new(),
            frog_blessing_catches: 0,
            daily_orders_date: String::new(),
            daily_orders: Vec::new(),
            materials: BTreeMap::new(),
            unlocked_gear: crafting::default_unlocked_gear(),
            equipped_charm: default_none_str(),
            equipped_hat: default_hat_str(),
            equipped_bobber: default_bobber_str(),
            equipped_decor: default_none_str(),
            equipped_skin: default_skin_str(),
            equipped_hair: default_hair_str(),
            equipped_shirt: default_shirt_str(),
            equipped_outer: default_outer_str(),
            equipped_scarf: default_scarf_str(),
            equipped_pants: default_pants_str(),
            equipped_boots: default_boots_str(),
            active_biome: biome::default_biome_id(),
            unlocked_biomes: biome::default_unlocked_biomes(),
            journal: JournalSaveData::default(),
            focus_goal: String::new(),
            recent_focus_sessions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SyncUiState {
    pub account: Option<GoogleAccountView>,
    pub status: SyncStatus,
    pub calendars: Vec<CalendarRow>,
    pub events: Vec<CalendarEventRow>,
    pub task_lists: Vec<TaskListRow>,
    pub google_tasks: Vec<GoogleTaskRow>,
    /// `None` = Local Tasks, `Some(list_id)` = synced Google Task List.
    pub selected_task_list_id: Option<String>,
    pub queued_count: usize,
    pub mock_mode: bool,
    pub mock_offline: bool,
}

impl SyncUiState {
    pub fn new(mock_mode: bool) -> Self {
        Self {
            account: None,
            status: SyncStatus::Disconnected,
            calendars: Vec::new(),
            events: Vec::new(),
            task_lists: Vec::new(),
            google_tasks: Vec::new(),
            selected_task_list_id: None,
            queued_count: 0,
            mock_mode,
            mock_offline: false,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.account.is_some()
    }

    pub fn active_google_tasks(&self) -> Vec<&GoogleTaskRow> {
        let Some(list_id) = self.selected_task_list_id.as_deref() else {
            return Vec::new();
        };
        self.google_tasks
            .iter()
            .filter(|t| t.list_id == list_id)
            .collect()
    }

    pub fn selected_task_list_title<'a>(&'a self, local_lbl: &'a str) -> &'a str {
        let Some(list_id) = self.selected_task_list_id.as_deref() else {
            return local_lbl;
        };
        self.task_lists
            .iter()
            .find(|l| l.list_id == list_id)
            .map(|l| l.title.as_str())
            .unwrap_or("My Tasks")
    }
}

#[derive(Debug, Clone)]
pub struct AgendaEntry {
    pub local_id: String,
    pub summary: String,
    pub time_label: String,
    pub day_badge: &'static str,
    pub color: [u8; 4],
    pub hangout_link: Option<String>,
    pub remaining_secs: f64,
    pub is_live: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrogSpot {
    LeftBoulder,
    RightDock,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpingFishEvent {
    pub x: i32,
    pub y: i32,
    pub flip_x: bool,
    pub elapsed: f64,
    pub duration: f64,
}

impl JumpingFishEvent {
    pub fn frame_index(&self) -> usize {
        let ratio = (self.elapsed / self.duration).clamp(0.0, 0.9999);
        (ratio * 6.0) as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrogEvent {
    pub spot: FrogSpot,
    pub elapsed: f64,
    pub sit_duration: f64,
    pub crouch_duration: f64,
    pub jump_duration: f64,
    pub splash_duration: f64,
    pub blessed: bool,
}

impl FrogEvent {
    pub fn total_duration(&self) -> f64 {
        self.sit_duration + self.crouch_duration + self.jump_duration + self.splash_duration
    }

    pub fn is_clickable(&self) -> bool {
        !self.blessed && self.elapsed < self.sit_duration + self.crouch_duration
    }

    /// Returns `(rel_x, rel_y, frame_idx, flip_x)` relative to diorama origin `(ox, oy)`.
    pub fn render_pose(&self) -> (i32, i32, usize, bool) {
        let (sx, sy, ex, ey, arc_h, flip_x) = match self.spot {
            FrogSpot::LeftBoulder => (6.0, 62.0, 29.0, 65.0, 9.5, false),
            FrogSpot::RightDock => (126.0, 45.0, 96.0, 61.0, 8.0, true),
        };

        let e = self.elapsed;
        if e < self.sit_duration {
            let croaking = (e >= 0.70 && e < 1.15) || (e >= 1.75 && e < 2.15);
            let frame = if croaking { 1 } else { 0 };
            return (sx as i32, sy as i32, frame, flip_x);
        }

        let t_crouch = e - self.sit_duration;
        if t_crouch < self.crouch_duration {
            return (sx as i32, sy as i32, 2, flip_x);
        }

        let t_jump = t_crouch - self.crouch_duration;
        if t_jump < self.jump_duration {
            let u = (t_jump / self.jump_duration).clamp(0.0, 1.0);
            let x = sx + (ex - sx) * u;
            let y = sy + (ey - sy) * u - 4.0 * arc_h * u * (1.0 - u);
            let frame = if u < 0.48 { 3 } else { 4 };
            return (x.round() as i32, y.round() as i32, frame, flip_x);
        }

        (ex as i32, ey as i32, 5, flip_x)
    }
}

#[derive(Debug, Clone)]
pub struct AmbientWildlife {
    pub fish_jump: Option<JumpingFishEvent>,
    pub fish_cooldown: f64,
    pub frog: Option<FrogEvent>,
    pub frog_cooldown: f64,
}

impl AmbientWildlife {
    pub fn new(fast_demo: bool, rng: &mut fastrand::Rng) -> Self {
        let (fish_cd, frog_cd) = if fast_demo {
            (2.5 + rng.f64() * 3.0, 4.0 + rng.f64() * 3.5)
        } else {
            (5.0 + rng.f64() * 5.0, 8.0 + rng.f64() * 7.0)
        };
        Self {
            fish_jump: None,
            fish_cooldown: fish_cd,
            frog: None,
            frog_cooldown: frog_cd,
        }
    }

    pub fn tick(
        &mut self,
        dt: f64,
        fast_demo: bool,
        frenzy_active: bool,
        frog_bell_active: bool,
        rng: &mut fastrand::Rng,
    ) {
        if let Some(ev) = &mut self.fish_jump {
            ev.elapsed += dt;
            if ev.elapsed >= ev.duration {
                self.fish_jump = None;
                self.fish_cooldown = if frenzy_active {
                    1.1 + rng.f64() * 1.4
                } else if fast_demo {
                    5.0 + rng.f64() * 6.0
                } else {
                    10.0 + rng.f64() * 14.0
                };
            }
        } else {
            self.fish_cooldown -= if frenzy_active { dt * 2.2 } else { dt };
            if self.fish_cooldown <= 0.0 {
                let chance = if frenzy_active { 0.92 } else { 0.72 };
                if rng.f64() < chance {
                    const SPOTS: [(i32, i32); 5] = [
                        (96, 55),
                        (97, 64),
                        (64, 67),
                        (26, 67),
                        (36, 48),
                    ];
                    let (bx, by) = SPOTS[rng.usize(0..SPOTS.len())];
                    let jx = rng.i32(-2..=2);
                    let jy = rng.i32(-1..=1);
                    self.fish_jump = Some(JumpingFishEvent {
                        x: bx + jx,
                        y: by + jy,
                        flip_x: rng.bool(),
                        elapsed: 0.0,
                        duration: 0.86,
                    });
                } else {
                    self.fish_cooldown = if frenzy_active {
                        1.0 + rng.f64() * 1.0
                    } else if fast_demo {
                        2.5 + rng.f64() * 2.5
                    } else {
                        4.5 + rng.f64() * 4.5
                    };
                }
            }
        }

        if let Some(ev) = &mut self.frog {
            ev.elapsed += dt;
            if ev.elapsed >= ev.total_duration() {
                self.frog = None;
                self.frog_cooldown = if fast_demo {
                    7.0 + rng.f64() * 7.0
                } else {
                    16.0 + rng.f64() * 16.0
                };
            }
        } else {
            let frog_dt = if frog_bell_active { dt * 1.35 } else { dt };
            self.frog_cooldown -= frog_dt;
            if self.frog_cooldown <= 0.0 {
                let visit_chance = if frog_bell_active { 0.85 } else { 0.68 };
                if rng.f64() < visit_chance {
                    let spot = if rng.bool() {
                        FrogSpot::LeftBoulder
                    } else {
                        FrogSpot::RightDock
                    };
                    self.frog = Some(FrogEvent {
                        spot,
                        elapsed: 0.0,
                        sit_duration: 2.6 + rng.f64() * 1.0,
                        crouch_duration: 0.28,
                        jump_duration: 0.62,
                        splash_duration: 0.30,
                        blessed: false,
                    });
                } else {
                    self.frog_cooldown = if fast_demo {
                        3.0 + rng.f64() * 3.0
                    } else {
                        6.0 + rng.f64() * 5.0
                    };
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct GameState {
    pub cfg: GameConfig,
    pub save: SaveData,
    pub timer: FocusTimer,
    pub fishing: FishingMachine,
    pub wildlife: AmbientWildlife,
    pub dock: DockState,
    pub sync_ui: SyncUiState,
    pub locale: Locale,
    pub ui_mode: UiMode,
    pub popover_pinned: bool,
    pub active_audio_preset: Option<AudioPreset>,
    pub active_tab: ActiveTab,
    pub focus_sub_view: FocusSubView,
    pub world_sub_view: WorldSubView,
    pub bag_sub_view: BagSubView,
    pub shop_sub_view: ShopSubView,
    pub setup_sub_view: SetupSubView,
    pub bag_page: usize,
    pub selected_mat_idx: usize,
    pub selected_gear_idx: usize,
    pub wardrobe_tab: WardrobeTab,
    pub wardrobe_scroll: usize,
    pub wardrobe_pose: usize,
    pub outfit_filter: OutfitFilter,
    pub outfit_selected_idx: usize,
    pub outfit_scroll: usize,
    pub craft_filter: CraftCategory,
    pub selected_recipe_idx: usize,
    pub craft_scroll: usize,
    pub shop_bait_idx: usize,
    pub auto_weather: WeatherKind,
    pub weather_timer: f64,
    pub frenzy_timer: f64,
    pub frenzy_cooldown: f64,
    pub hovered: bool,
    pub hovered_action: Option<crate::renderer::ui::UiAction>,
    pub hovered_action_rect: Option<(i32, i32, i32, i32)>,
    pub hovered_action_timer: f64,
    pub hidden_to_tray: bool,
    pub anim_time: f64,
    pub task_input: String,
    pub task_input_focused: bool,
    pub focus_goal_focused: bool,
    pub selected_basket_idx: usize,
    pub basket_scroll: usize,
    pub task_scroll: usize,
    pub agenda_scroll: usize,
    pub log_page: usize,
    pub stats_week_offset: u32,
    pub maple_deer_react_timer: f64,
    pub maple_deer_cooldown: f64,
    pub maple_fox_react_timer: f64,
    pub maple_fox_cooldown: f64,
    pub frost_capybara_react_timer: f64,
    pub frost_capybara_cooldown: f64,
    pub frost_bird_react_timer: f64,
    pub frost_bird_cooldown: f64,
    pub world_selected_biome: BiomeId,
    pub world_map_card_open: bool,
    pub world_map_pan_x: f32,
    pub journal_selected_chapter: usize,
    pub journal_letter_modal: Option<String>,
    pub bundle_selected_idx: usize,
    pub bundle_selected_slot: usize,
    pub unlock_all_biomes: bool,
    pub log_biome_filter: BiomeId,
    pub biome_transition_timer: f64,
    /// Owned Steam DLC App IDs (populated by Steamworks bridge when DLC biomes are introduced).
    pub owned_dlc_app_ids: Vec<u32>,
    pub last_bottle_quote: Option<String>,
    pub toast_text: Option<String>,
    pub toast_timer: f64,
    pub external_sparkle_timer: f64,
    pub meeting_stealth_active: bool,
    pub active_meeting_title: Option<String>,
    auto_started_events: HashSet<String>,
    cal_hook_accum: f64,
    pub dirty_save: bool,
    pub today_date: String,
    pub featured_fish_id: String,
    pub session_tracker: SessionHaulTracker,
    pub session_haul: Option<SessionHaulSummary>,
    pub update_status: crate::updater::UpdateStatus,
    pub update_modal_open: bool,
    pub update_dismissed_version: Option<String>,
    pub pending_update_cmd: Option<crate::updater::UpdateCommand>,
    pub pending_restart_staging: Option<std::path::PathBuf>,
    pub mp: MultiplayerState,
    pub pending_sfx: Vec<SfxEvent>,
    pub rng: fastrand::Rng,
}

#[derive(Debug, Clone, Default)]
pub struct SessionHaulTracker {
    pub fish_caught: u32,
    pub new_species: u32,
    pub coins_earned: u32,
    pub materials_dropped: u32,
    pub best_sprite_id: Option<String>,
    pub best_fish_name: Option<String>,
    pub best_grade: u8,
    pub best_weight_g: u32,
}

impl SessionHaulTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn record_catch(
        &mut self,
        sprite_id: &str,
        fish_name: &str,
        grade: u8,
        weight_g: u32,
        is_new_species: bool,
        coins_gained: u32,
        mats_gained: u32,
    ) {
        self.fish_caught = self.fish_caught.saturating_add(1);
        if is_new_species {
            self.new_species = self.new_species.saturating_add(1);
        }
        self.coins_earned = self.coins_earned.saturating_add(coins_gained);
        self.materials_dropped = self.materials_dropped.saturating_add(mats_gained);
        if self.best_sprite_id.is_none()
            || (grade, weight_g) > (self.best_grade, self.best_weight_g)
        {
            self.best_sprite_id = Some(sprite_id.to_string());
            self.best_fish_name = Some(fish_name.to_string());
            self.best_grade = grade;
            self.best_weight_g = weight_g;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHaulSummary {
    pub focus_minutes: u32,
    pub fish_caught: u32,
    pub new_species: u32,
    pub coins_earned: u32,
    pub materials_dropped: u32,
    pub best_sprite_id: Option<String>,
    pub best_fish_name: Option<String>,
    pub best_grade: u8,
    pub best_weight_g: u32,
    pub dismissed: bool,
}

impl GameState {
    pub fn new(cfg: GameConfig, mut save: SaveData, fast_demo: bool, locale: Locale) -> Self {
        save.settings.scale = save.settings.scale.clamp(1, 3);
        save.settings.ambient_volume = save.settings.ambient_volume.min(100);
        save.settings.sfx_volume = save.settings.sfx_volume.min(100);
        save.settings.music_volume = save.settings.music_volume.min(100);
        let locale = match save.settings.language_override.as_str() {
            "en" => Locale::En,
            "id" => Locale::Id,
            _ => locale,
        };
        save.boat_level = save.boat_level.clamp(1, 3);
        for def_id in crafting::default_unlocked_gear() {
            if !save.unlocked_gear.contains(&def_id) {
                save.unlocked_gear.push(def_id);
            }
        }
        for def_id in wardrobe::default_unlocked_wardrobe() {
            if !save.unlocked_gear.contains(&def_id) {
                save.unlocked_gear.push(def_id);
            }
        }
        if save.equipped_hat.is_empty() {
            save.equipped_hat = wardrobe::DEFAULT_HAT.to_string();
        }
        if save.equipped_bobber.is_empty() {
            save.equipped_bobber = "bobber_classic".to_string();
        }
        if save.equipped_charm.is_empty() {
            save.equipped_charm = "none".to_string();
        }
        if save.equipped_decor.is_empty() {
            save.equipped_decor = "none".to_string();
        }
        if save.equipped_skin.is_empty() {
            save.equipped_skin = wardrobe::DEFAULT_SKIN.to_string();
        }
        if save.equipped_hair.is_empty() {
            save.equipped_hair = wardrobe::DEFAULT_HAIR.to_string();
        }
        if save.equipped_shirt.is_empty() {
            save.equipped_shirt = wardrobe::DEFAULT_SHIRT.to_string();
        }
        if save.equipped_outer.is_empty() {
            save.equipped_outer = wardrobe::DEFAULT_OUTER.to_string();
        }
        if save.equipped_scarf.is_empty() {
            save.equipped_scarf = wardrobe::DEFAULT_SCARF.to_string();
        }
        if save.equipped_pants.is_empty() {
            save.equipped_pants = wardrobe::DEFAULT_PANTS.to_string();
        }
        if save.equipped_boots.is_empty() {
            save.equipped_boots = wardrobe::DEFAULT_BOOTS.to_string();
        }
        for b_id in biome::default_unlocked_biomes() {
            if !save.unlocked_biomes.contains(&b_id) {
                save.unlocked_biomes.push(b_id);
            }
        }
        let mut migrated_journal = journal::migrate_legacy_save_journal(&mut save, &cfg);
        if journal::is_chapter_claimed(&save, "ch4_maple")
            && !save
                .unlocked_biomes
                .iter()
                .any(|id| id == BiomeId::FrostpineValley.id())
        {
            save.unlocked_biomes
                .push(BiomeId::FrostpineValley.id().to_string());
            migrated_journal = true;
        }
        let init_chapter = journal::STORY_CHAPTERS
            .iter()
            .position(|c| !journal::is_chapter_claimed(&save, c.id))
            .unwrap_or(journal::STORY_CHAPTERS.len().saturating_sub(1));
        let active_biome = BiomeId::from_id(&save.active_biome);
        save.active_biome = active_biome.id().to_string();
        let owned_dlc_app_ids: Vec<u32> = Vec::new();
        let effective_unlocked: Vec<String> = biome::BIOMES
            .iter()
            .filter(|b| b.is_unlocked(&save.unlocked_biomes, &owned_dlc_app_ids))
            .map(|b| b.id.id().to_string())
            .collect();
        let mut timer = FocusTimer::new(
            save.settings.focus_minutes,
            save.settings.break_minutes,
            fast_demo,
            &cfg,
        );
        save.settings.custom_focus_minutes = save.settings.custom_focus_minutes.clamp(10, 120);
        save.settings.custom_break_minutes = save.settings.custom_break_minutes.clamp(5, 30);
        timer.custom_focus_minutes = save.settings.custom_focus_minutes;
        timer.custom_break_minutes = save.settings.custom_break_minutes;
        let today = Local::now().format("%Y-%m-%d").to_string();
        let featured = economy::daily_featured_fish_id_for_biomes(&today, &effective_unlocked, &cfg);
        if save.daily_orders_date != today || save.daily_orders.is_empty() {
            save.daily_orders_date = today.clone();
            save.daily_orders =
                economy::generate_daily_orders_for_biomes(&today, &effective_unlocked, &cfg);
        }
        let mut rng = fastrand::Rng::new();
        if save.settings.mp_guest_id.trim().is_empty() {
            save.settings.mp_guest_id = format!("guest_{:08x}{:08x}", rng.u32(..), rng.u32(..));
            migrated_journal = true;
        }
        if save.settings.mp_nickname.trim().is_empty() {
            save.settings.mp_nickname = default_mp_nickname();
        }
        if save.settings.mp_server_url.trim().is_empty()
            || save.settings.mp_server_url == "ws://127.0.0.1:8080/ws"
        {
            save.settings.mp_server_url = default_mp_server_url();
        }
        let mut mp = MultiplayerState::default();
        mp.local_player_id = save.settings.mp_guest_id.clone();
        mp.nick_input = save.settings.mp_nickname.clone();
        mp.server_url_input = save.settings.mp_server_url.clone();
        let wildlife = AmbientWildlife::new(fast_demo, &mut rng);
        let weather_timer = if fast_demo { 28.0 } else { 300.0 };
        let frenzy_cooldown = if fast_demo { 22.0 } else { 210.0 };
        Self {
            cfg,
            save,
            timer,
            fishing: FishingMachine::default(),
            wildlife,
            dock: DockState::default(),
            sync_ui: SyncUiState::new(false),
            locale,
            ui_mode: UiMode::Minimized,
            popover_pinned: false,
            active_audio_preset: None,
            active_tab: ActiveTab::FocusTasks,
            focus_sub_view: FocusSubView::Tasks,
            world_sub_view: WorldSubView::Spots,
            bag_sub_view: BagSubView::Fish,
            shop_sub_view: ShopSubView::Store,
            setup_sub_view: SetupSubView::General,
            bag_page: 0,
            selected_mat_idx: 0,
            selected_gear_idx: 0,
            wardrobe_tab: WardrobeTab::Slot(WardrobeSlot::Hat),
            wardrobe_scroll: 0,
            wardrobe_pose: 0,
            outfit_filter: OutfitFilter::All,
            outfit_selected_idx: 0,
            outfit_scroll: 0,
            craft_filter: CraftCategory::Bait,
            selected_recipe_idx: 0,
            craft_scroll: 0,
            shop_bait_idx: 0,
            auto_weather: WeatherKind::Sunny,
            weather_timer,
            frenzy_timer: 0.0,
            frenzy_cooldown,
            hovered: false,
            hovered_action: None,
            hovered_action_rect: None,
            hovered_action_timer: 0.0,
            hidden_to_tray: false,
            anim_time: 0.0,
            task_input: String::new(),
            task_input_focused: false,
            focus_goal_focused: false,
            selected_basket_idx: 0,
            basket_scroll: 0,
            task_scroll: 0,
            agenda_scroll: 0,
            log_page: 0,
            stats_week_offset: 0,
            maple_deer_react_timer: 0.0,
            maple_deer_cooldown: 0.0,
            maple_fox_react_timer: 0.0,
            maple_fox_cooldown: 0.0,
            frost_capybara_react_timer: 0.0,
            frost_capybara_cooldown: 0.0,
            frost_bird_react_timer: 0.0,
            frost_bird_cooldown: 0.0,
            world_selected_biome: active_biome,
            world_map_card_open: false,
            world_map_pan_x: 0.0,
            journal_selected_chapter: init_chapter,
            journal_letter_modal: None,
            bundle_selected_idx: 0,
            bundle_selected_slot: 0,
            unlock_all_biomes: false,
            log_biome_filter: active_biome,
            biome_transition_timer: 0.0,
            owned_dlc_app_ids,
            last_bottle_quote: None,
            toast_text: if fast_demo {
                Some("FAST DEMO: 8s fish / 60s focus".to_string())
            } else {
                None
            },
            toast_timer: if fast_demo { 4.0 } else { 0.0 },
            external_sparkle_timer: 0.0,
            meeting_stealth_active: false,
            active_meeting_title: None,
            auto_started_events: HashSet::new(),
            cal_hook_accum: 0.0,
            dirty_save: migrated_journal,
            today_date: today,
            featured_fish_id: featured,
            session_tracker: SessionHaulTracker::default(),
            session_haul: None,
            update_status: crate::updater::UpdateStatus::Idle,
            update_modal_open: false,
            update_dismissed_version: None,
            pending_update_cmd: None,
            pending_restart_staging: None,
            mp,
            pending_sfx: Vec::new(),
            rng,
        }
    }

    /// Handle status updates emitted by the background `UpdateHandle` thread.
    pub fn apply_update_status(&mut self, status: crate::updater::UpdateStatus) {
        use crate::updater::UpdateStatus;
        match &status {
            UpdateStatus::Available(info) => {
                let already_dismissed =
                    self.update_dismissed_version.as_deref() == Some(info.version.as_str());
                if !already_dismissed && !self.meeting_stealth_active {
                    self.update_modal_open = true;
                    let msg = match self.locale {
                        Locale::En => format!("Update v{} available!", info.version),
                        Locale::Id => format!("Update v{} tersedia!", info.version),
                    };
                    self.set_toast(msg);
                }
            }
            UpdateStatus::ReadyToRestart { version, .. } => {
                self.update_modal_open = true;
                self.push_sfx(SfxEvent::FocusComplete);
                let msg = match self.locale {
                    Locale::En => format!("Update v{} ready! Restart Codock.", version),
                    Locale::Id => format!("Update v{} siap! Restart Codock.", version),
                };
                self.set_toast(msg);
            }
            UpdateStatus::UpToDate => {
                let msg = match self.locale {
                    Locale::En => format!("Codock v{} is up to date!", crate::updater::CURRENT_VERSION),
                    Locale::Id => format!("Codock v{} sudah versi terbaru!", crate::updater::CURRENT_VERSION),
                };
                self.set_toast(msg);
            }
            UpdateStatus::Error(err) => {
                self.set_toast(err.clone());
            }
            _ => {}
        }
        self.update_status = status;
    }

    pub fn request_check_updates(&mut self) {
        self.update_dismissed_version = None;
        self.update_status = crate::updater::UpdateStatus::Checking;
        self.pending_update_cmd = Some(crate::updater::UpdateCommand::CheckNow { manual: true });
        self.set_toast(match self.locale {
            Locale::En => "Checking for updates...",
            Locale::Id => "Memeriksa update...",
        });
    }

    pub fn start_update_download(&mut self) {
        if let crate::updater::UpdateStatus::Available(info) = self.update_status.clone() {
            self.update_modal_open = true;
            self.update_status = crate::updater::UpdateStatus::Downloading {
                version: info.version.clone(),
                downloaded: 0,
                total: info.size_bytes,
            };
            self.pending_update_cmd = Some(crate::updater::UpdateCommand::StartDownload(info));
        }
    }

    pub fn dismiss_update_modal(&mut self) {
        if let crate::updater::UpdateStatus::Available(info) = &self.update_status {
            self.update_dismissed_version = Some(info.version.clone());
        }
        self.update_modal_open = false;
    }

    pub fn request_restart_to_apply_update(&mut self) {
        if let crate::updater::UpdateStatus::ReadyToRestart { staging_dir, .. } =
            self.update_status.clone()
        {
            self.pending_restart_staging = Some(staging_dir);
        }
    }

    pub fn active_session_haul(&self) -> Option<&SessionHaulSummary> {
        if self.meeting_stealth_active || !self.timer.is_on_break() {
            return None;
        }
        self.session_haul.as_ref().filter(|h| !h.dismissed)
    }

    pub fn dismiss_session_haul(&mut self) {
        if let Some(h) = &mut self.session_haul {
            h.dismissed = true;
        }
    }

    pub fn active_logical_size(&self) -> (u32, u32) {
        let (pw, ph) = self.active_biome().peek_dimensions();
        self.dock.active_logical_size_for_peek(
            self.save.settings.dock_edge,
            self.save.settings.notch_auto_hide,
            self.ui_mode,
            self.fishing.is_biting(),
            self.meeting_stealth_active,
            pw,
            ph,
        )
    }

    pub fn visible_logical_size(&self) -> (u32, u32) {
        let (pw, ph) = self.active_biome().peek_dimensions();
        self.dock.visible_logical_size_for_peek(
            self.save.settings.dock_edge,
            self.save.settings.notch_auto_hide,
            self.ui_mode,
            self.fishing.is_biting(),
            self.meeting_stealth_active,
            pw,
            ph,
        )
    }

    #[allow(dead_code)]
    pub fn set_dock_edge(&mut self, edge: DockEdge, ratio: f32) {
        self.save.settings.dock_edge = edge;
        self.save.settings.set_dock_ratio(ratio);
        self.dirty_save = true;
    }

    pub fn set_dock_edge_on_monitor(
        &mut self,
        edge: DockEdge,
        ratio: f32,
        monitor_origin: Option<[i32; 2]>,
    ) {
        self.save.settings.dock_edge = edge;
        self.save.settings.set_dock_ratio(ratio);
        self.save.settings.dock_monitor_origin = monitor_origin;
        self.dirty_save = true;
    }

    pub fn toggle_notch_auto_hide(&mut self) {
        self.save.settings.notch_auto_hide = !self.save.settings.notch_auto_hide;
        if !self.save.settings.notch_auto_hide {
            self.dock.force_reveal();
            self.set_toast("Diorama PINNED (Always Open)");
        } else {
            if self.save.settings.dock_edge == DockEdge::Floating {
                self.save.settings.dock_edge = DockEdge::Bottom;
            }
            self.dock.leave_grace_timer = 0.45;
            self.set_toast(format!(
                "Notch Auto-Hide ON ({})",
                self.save.settings.dock_edge.short_tag()
            ));
        }
        self.dirty_save = true;
    }

    pub fn toggle_sound(&mut self) {
        self.save.settings.sound_enabled = !self.save.settings.sound_enabled;
        if self.save.settings.sound_enabled {
            if self.save.settings.ambient_volume == 0 && self.save.settings.sfx_volume == 0 {
                self.save.settings.ambient_volume = 65;
                self.save.settings.sfx_volume = 75;
            }
            self.push_sfx(SfxEvent::CoinClink);
            self.set_toast(match self.locale {
                Locale::En => "Cozy Audio ON",
                Locale::Id => "Audio Cozy NYALA",
            });
        } else {
            self.pending_sfx.clear();
            self.set_toast(match self.locale {
                Locale::En => "Cozy Audio MUTED",
                Locale::Id => "Audio Cozy MATI",
            });
        }
        self.dirty_save = true;
    }

    pub fn cycle_ambient_volume(&mut self) {
        let next = match self.save.settings.ambient_volume {
            0..=19 => 35,
            20..=50 => 65,
            51..=85 => 100,
            _ => 0,
        };
        self.save.settings.ambient_volume = next;
        if next > 0 && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.dirty_save = true;
    }

    pub fn cycle_sfx_volume(&mut self) {
        let next = match self.save.settings.sfx_volume {
            0..=19 => 40,
            20..=59 => 75,
            60..=89 => 100,
            _ => 0,
        };
        self.save.settings.sfx_volume = next;
        if next > 0 {
            if !self.save.settings.sound_enabled {
                self.save.settings.sound_enabled = true;
            }
            self.push_sfx(SfxEvent::CoinClink);
        }
        self.dirty_save = true;
    }

    pub fn push_sfx(&mut self, event: SfxEvent) {
        if self.save.settings.sound_enabled
            && self.save.settings.sfx_volume > 0
            && !self.meeting_stealth_active
        {
            self.pending_sfx.push(event);
        }
    }

    pub fn take_pending_sfx(&mut self) -> Vec<SfxEvent> {
        std::mem::take(&mut self.pending_sfx)
    }

    pub fn toggle_mixer_rain(&mut self) {
        self.save.settings.mixer_rain = !self.save.settings.mixer_rain;
        if self.save.settings.mixer_rain && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn toggle_mixer_campfire(&mut self) {
        self.save.settings.mixer_campfire = !self.save.settings.mixer_campfire;
        if self.save.settings.mixer_campfire && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn toggle_mixer_breeze(&mut self) {
        self.save.settings.mixer_breeze = !self.save.settings.mixer_breeze;
        if self.save.settings.mixer_breeze && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.active_audio_preset = None;
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn set_music_station(&mut self, station: MusicStation) {
        self.save.settings.music_station = station;
        self.active_audio_preset = None;
        if station.is_active() {
            if !self.save.settings.sound_enabled {
                self.save.settings.sound_enabled = true;
            }
            if self.save.settings.music_volume == 0 {
                self.save.settings.music_volume = 70;
            }
        }
        self.push_sfx(SfxEvent::CoinClink);
        self.set_toast(format!(
            "Music: {}",
            station.display_title(self.active_biome())
        ));
        self.dirty_save = true;
    }

    pub fn cycle_music_volume(&mut self) {
        let next = match self.save.settings.music_volume {
            0..=19 => 35,
            20..=50 => 70,
            51..=85 => 100,
            _ => 0,
        };
        self.save.settings.music_volume = next;
        if next > 0 && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.dirty_save = true;
    }

    pub fn toggle_mixer_vinyl(&mut self) {
        self.save.settings.mixer_vinyl = !self.save.settings.mixer_vinyl;
        if self.save.settings.mixer_vinyl && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.active_audio_preset = None;
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn toggle_mixer_brown_noise(&mut self) {
        self.save.settings.mixer_brown_noise = !self.save.settings.mixer_brown_noise;
        if self.save.settings.mixer_brown_noise && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.active_audio_preset = None;
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn toggle_mixer_thunder(&mut self) {
        self.save.settings.mixer_thunder = !self.save.settings.mixer_thunder;
        if self.save.settings.mixer_thunder && !self.save.settings.sound_enabled {
            self.save.settings.sound_enabled = true;
        }
        self.active_audio_preset = None;
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
    }

    pub fn apply_audio_preset(&mut self, preset: AudioPreset) {
        let s = &mut self.save.settings;
        s.sound_enabled = true;
        s.mixer_rain = false;
        s.mixer_campfire = false;
        s.mixer_breeze = false;
        s.mixer_vinyl = false;
        s.mixer_brown_noise = false;
        s.mixer_thunder = false;
        let label = match preset {
            AudioPreset::RainyLofi => {
                s.music_station = MusicStation::LoFi;
                s.music_volume = 75;
                s.ambient_volume = 60;
                s.mixer_rain = true;
                s.mixer_vinyl = true;
                "Rainy Lo-Fi"
            }
            AudioPreset::DeepWork => {
                s.music_station = MusicStation::Piano;
                s.music_volume = 60;
                s.ambient_volume = 60;
                s.mixer_brown_noise = true;
                "Deep Work"
            }
            AudioPreset::NightCamp => {
                s.music_station = MusicStation::Off;
                s.ambient_volume = 80;
                s.mixer_campfire = true;
                s.mixer_breeze = true;
                "Night Camp"
            }
            AudioPreset::ZenStudy => {
                s.music_station = MusicStation::Biome;
                s.music_volume = 65;
                s.ambient_volume = 55;
                s.mixer_breeze = true;
                "Zen Study"
            }
        };
        self.active_audio_preset = Some(preset);
        self.push_sfx(SfxEvent::CoinClink);
        self.set_toast(format!("Preset: {}", label));
        self.dirty_save = true;
    }

    pub fn toggle_pomodoro_auto_mood(&mut self) {
        self.save.settings.pomodoro_auto_mood = !self.save.settings.pomodoro_auto_mood;
        self.dirty_save = true;
    }

    pub fn toggle_diorama_music_notes(&mut self) {
        self.save.settings.diorama_music_notes = !self.save.settings.diorama_music_notes;
        self.dirty_save = true;
    }

    pub fn toggle_global_hotkeys(&mut self) {
        self.save.settings.global_hotkeys_enabled = !self.save.settings.global_hotkeys_enabled;
        self.dirty_save = true;
    }

    pub fn cycle_language(&mut self) {
        let next = match self.locale {
            Locale::En => (Locale::Id, "id", "Bahasa: Indonesia"),
            Locale::Id => (Locale::En, "en", "Language: English"),
        };
        self.locale = next.0;
        self.save.settings.language_override = next.1.to_string();
        self.set_toast(next.2);
        self.dirty_save = true;
    }

    pub fn is_music_actively_playing(&self) -> bool {
        self.save.settings.sound_enabled
            && !self.meeting_stealth_active
            && self.save.settings.music_station.is_active()
            && self.save.settings.music_volume > 0
    }

    pub fn active_music_bpm(&self) -> u16 {
        if self.is_music_actively_playing() {
            self.save.settings.music_station.bpm(self.active_biome())
        } else {
            0
        }
    }

    pub fn open_tasks_count(&self) -> usize {
        let local_open = self.save.tasks.iter().filter(|t| !t.completed).count();
        let google_open = self
            .sync_ui
            .google_tasks
            .iter()
            .filter(|t| !t.completed)
            .count();
        local_open + google_open
    }

    pub fn open_quick_popover(&mut self, kind: QuickPopoverKind) {
        // Clicking the same active popover toggles it closed (unless switching kinds)
        if self.ui_mode == UiMode::QuickPopover(kind) {
            self.close_quick_popover();
            return;
        }
        self.ui_mode = UiMode::QuickPopover(kind);
        self.dock.force_reveal();
        if kind != QuickPopoverKind::Tasks {
            self.task_input_focused = false;
        }
    }

    pub fn switch_quick_popover(&mut self, kind: QuickPopoverKind) {
        self.ui_mode = UiMode::QuickPopover(kind);
        self.dock.force_reveal();
        if kind != QuickPopoverKind::Tasks {
            self.task_input_focused = false;
        }
    }

    pub fn close_quick_popover(&mut self) {
        if self.ui_mode.is_popover() {
            self.ui_mode = UiMode::Minimized;
            self.task_input_focused = false;
        }
    }

    /// Smart Auto-Close on external app focus: closes unpinned Quick Popover cleanly back to Minimized.
    pub fn on_window_focus_lost(&mut self) -> bool {
        if self.ui_mode.is_popover() && !self.popover_pinned {
            self.ui_mode = UiMode::Minimized;
            self.task_input_focused = false;
            return true;
        }
        false
    }

    pub fn toggle_popover_pin(&mut self) {
        self.popover_pinned = !self.popover_pinned;
        let msg = match (self.popover_pinned, self.locale) {
            (true, Locale::Id) => "Popover DI-PIN (tetap buka)",
            (true, Locale::En) => "Popover PINNED (stays open)",
            (false, Locale::Id) => "Popover Auto-Close ON",
            (false, Locale::En) => "Popover Auto-Close ON",
        };
        self.set_toast(msg);
    }

    pub fn open_full_from_popover(&mut self) {
        match self.ui_mode {
            UiMode::QuickPopover(QuickPopoverKind::Tasks) => {
                self.active_tab = ActiveTab::FocusTasks;
                self.focus_sub_view = FocusSubView::Tasks;
            }
            UiMode::QuickPopover(QuickPopoverKind::Agenda) => {
                self.active_tab = ActiveTab::FocusTasks;
                self.focus_sub_view = FocusSubView::Agenda;
            }
            UiMode::QuickPopover(QuickPopoverKind::Audio) => {
                self.active_tab = ActiveTab::Audio;
            }
            _ => {}
        }
        self.ui_mode = UiMode::Expanded;
    }

    /// Record focus minutes for today and update cozy streak records (keeps at most 90 recent days).
    pub fn record_focus_minute_for_day(&mut self, date_key: &str, mins: u32) {
        if mins == 0 {
            return;
        }
        *self
            .save
            .daily_focus_minutes
            .entry(date_key.to_string())
            .or_insert(0) += mins;
        while self.save.daily_focus_minutes.len() > 90 {
            if let Some(oldest) = self.save.daily_focus_minutes.keys().next().cloned() {
                self.save.daily_focus_minutes.remove(&oldest);
            } else {
                break;
            }
        }
        let cur = self.current_focus_streak();
        if cur > self.save.stats.best_focus_streak {
            self.save.stats.best_focus_streak = cur;
        }
    }

    fn day_has_focus_activity(&self, date_key: &str) -> bool {
        self.save
            .daily_focus_minutes
            .get(date_key)
            .copied()
            .unwrap_or(0)
            > 0
            || self
                .save
                .focus_stamps
                .get(date_key)
                .copied()
                .unwrap_or(0)
                > 0
    }

    /// Stress-free Cozy Streak: counts consecutive days with focus activity ending today,
    /// OR ending yesterday if today hasn't had a session yet (no mid-day reset stress!).
    pub fn current_focus_streak(&self) -> u32 {
        let Ok(today) = chrono::NaiveDate::parse_from_str(&self.today_date, "%Y-%m-%d") else {
            return 0;
        };
        let mut day = if self.day_has_focus_activity(&self.today_date) {
            today
        } else {
            let yday = today - chrono::Duration::days(1);
            let yk = yday.format("%Y-%m-%d").to_string();
            if self.day_has_focus_activity(&yk) {
                yday
            } else {
                return 0;
            }
        };
        let mut streak = 0u32;
        for _ in 0..366 {
            let key = day.format("%Y-%m-%d").to_string();
            if self.day_has_focus_activity(&key) {
                streak += 1;
                day -= chrono::Duration::days(1);
            } else {
                break;
            }
        }
        streak
    }

    /// Returns recorded focus minutes for `YYYY-MM-DD`, gracefully falling back to
    /// `focus_stamps * 25` for pre-Feature-18 days.
    pub fn focus_minutes_for_day(&self, date_key: &str) -> u32 {
        self.save
            .daily_focus_minutes
            .get(date_key)
            .copied()
            .unwrap_or_else(|| self.save.focus_stamps.get(date_key).copied().unwrap_or(0) * 25)
    }

    /// Navigate the `FOCUS -> STATS` weekly chart (`delta < 0` goes back in history,
    /// `delta > 0` returns toward the current week, up to 12 weeks / ~90 days).
    pub fn cycle_stats_week(&mut self, delta: i32) {
        let cur = self.stats_week_offset as i32;
        let next = (cur - delta).clamp(0, 12);
        self.stats_week_offset = next as u32;
    }

    /// Returns a 7-day window ending `week_offset * 7` days before `self.today_date`
    /// as `(day_short_label, minutes, is_today)`.
    pub fn weekly_focus_bars_for_offset(&self, week_offset: u32) -> Vec<(&'static str, u32, bool)> {
        use chrono::Datelike;
        let today = chrono::NaiveDate::parse_from_str(&self.today_date, "%Y-%m-%d")
            .unwrap_or_else(|_| chrono::Local::now().date_naive());
        let anchor = today - chrono::Duration::days((week_offset.min(12) as i64) * 7);
        let mut out = Vec::with_capacity(7);
        for offset in (0..=6).rev() {
            let d = anchor - chrono::Duration::days(offset);
            let key = d.format("%Y-%m-%d").to_string();
            let mins = self.focus_minutes_for_day(&key);
            let wd = match (d.weekday(), self.locale) {
                (chrono::Weekday::Mon, Locale::En) => "Mo",
                (chrono::Weekday::Tue, Locale::En) => "Tu",
                (chrono::Weekday::Wed, Locale::En) => "We",
                (chrono::Weekday::Thu, Locale::En) => "Th",
                (chrono::Weekday::Fri, Locale::En) => "Fr",
                (chrono::Weekday::Sat, Locale::En) => "Sa",
                (chrono::Weekday::Sun, Locale::En) => "Su",
                (chrono::Weekday::Mon, Locale::Id) => "Sn",
                (chrono::Weekday::Tue, Locale::Id) => "Sl",
                (chrono::Weekday::Wed, Locale::Id) => "Rb",
                (chrono::Weekday::Thu, Locale::Id) => "Km",
                (chrono::Weekday::Fri, Locale::Id) => "Jm",
                (chrono::Weekday::Sat, Locale::Id) => "Sb",
                (chrono::Weekday::Sun, Locale::Id) => "Mg",
            };
            out.push((wd, mins, d == today));
        }
        out
    }

    /// Returns the currently viewed 7-day window in `FOCUS -> STATS`.
    pub fn weekly_focus_bars(&self) -> Vec<(&'static str, u32, bool)> {
        self.weekly_focus_bars_for_offset(self.stats_week_offset)
    }

    /// Compact ASCII date-range label for the currently viewed week in `FOCUS -> STATS`.
    pub fn weekly_focus_range_label(&self) -> String {
        use chrono::Datelike;
        if self.stats_week_offset == 0 {
            return match self.locale {
                Locale::En => "LAST 7D".to_string(),
                Locale::Id => "7 HARI".to_string(),
            };
        }
        let today = chrono::NaiveDate::parse_from_str(&self.today_date, "%Y-%m-%d")
            .unwrap_or_else(|_| chrono::Local::now().date_naive());
        let end_d = today - chrono::Duration::days((self.stats_week_offset.min(12) as i64) * 7);
        let start_d = end_d - chrono::Duration::days(6);
        let mon = |m: u32| -> &'static str {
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
        };
        if start_d.month() == end_d.month() {
            format!("{} {}-{}", mon(start_d.month()), start_d.day(), end_d.day())
        } else {
            format!(
                "{} {}-{} {}",
                mon(start_d.month()),
                start_d.day(),
                mon(end_d.month()),
                end_d.day()
            )
        }
    }

    /// Returns `(total_minutes, active_days, total_stamps)` for a given calendar month.
    pub fn monthly_focus_summary(&self, year: i32, month: u32) -> (u32, u32, u32) {
        let mut total_mins = 0u32;
        let mut active_days = 0u32;
        let mut total_stamps = 0u32;
        for day in 1..=31u32 {
            let Some(d) = NaiveDate::from_ymd_opt(year, month, day) else {
                break;
            };
            let key = d.format("%Y-%m-%d").to_string();
            let mins = self.focus_minutes_for_day(&key);
            let st = self.save.focus_stamps.get(&key).copied().unwrap_or(0);
            if mins > 0 {
                total_mins = total_mins.saturating_add(mins);
                active_days += 1;
            }
            total_stamps = total_stamps.saturating_add(st);
        }
        (total_mins, active_days, total_stamps)
    }

    /// Collect a cozy treasure discovered by Si Kodock on the Bottom Taskbar Promenade!
    pub fn collect_frog_find(&mut self) -> bool {
        let Some(find) = self.dock.taskbar_frog.collect_find() else {
            return false;
        };
        let mut label = String::new();
        if let Some(mat_id) = find.material_id {
            self.add_material(mat_id, 1);
            let mname = crafting::find_material(mat_id)
                .map(|m| m.name(self.locale))
                .unwrap_or(mat_id);
            label.push_str(&format!("+1 {}", mname));
        }
        if find.bonus_coins > 0 {
            self.save.coins = self.save.coins.saturating_add(find.bonus_coins);
            if !label.is_empty() {
                label.push(' ');
            }
            label.push_str(&format!("+{}C", find.bonus_coins));
        }
        self.external_sparkle_timer = 1.6;
        self.push_sfx(SfxEvent::CoinClink);
        self.set_toast(format!("Si Kodock! {}", label));
        self.dirty_save = true;
        true
    }

    pub fn audio_snapshot(&self) -> AudioSnapshot {
        AudioSnapshot {
            enabled: self.save.settings.sound_enabled,
            muted_by_stealth: self.meeting_stealth_active,
            biome: self.active_biome(),
            weather: self.effective_weather(),
            time_of_day: self.current_time_of_day(),
            ambient_volume: (self.save.settings.ambient_volume.min(100) as f32) / 100.0,
            sfx_volume: (self.save.settings.sfx_volume.min(100) as f32) / 100.0,
            is_frenzy: self.is_frenzy_active(),
            mixer_rain: self.save.settings.mixer_rain,
            mixer_campfire: self.save.settings.mixer_campfire,
            mixer_breeze: self.save.settings.mixer_breeze,
            music_station: self.save.settings.music_station,
            music_volume: (self.save.settings.music_volume.min(100) as f32) / 100.0,
            mixer_vinyl: self.save.settings.mixer_vinyl,
            mixer_brown_noise: self.save.settings.mixer_brown_noise,
            mixer_thunder: self.save.settings.mixer_thunder,
            pomodoro_auto_mood: self.save.settings.pomodoro_auto_mood,
            is_break: self.timer.is_on_break(),
        }
    }

    pub fn sync_feature_flags(&self) -> SyncFeatureFlags {
        SyncFeatureFlags {
            calendar_enabled: self.save.settings.google_calendar_enabled,
            tasks_enabled: self.save.settings.google_tasks_enabled,
            cloud_save_enabled: self.save.settings.google_cloud_save_enabled,
        }
    }

    pub fn current_time_of_day(&self) -> TimeOfDay {
        let hour = Local::now().hour();
        TimeOfDay::from_setting(&self.save.settings.time_mode, hour)
    }

    pub fn effective_weather(&self) -> WeatherKind {
        let deep_work_active =
            self.timer.is_actively_focusing() && self.timer.mode == TimerMode::DeepWork;
        WeatherKind::from_setting(
            &self.save.settings.weather_mode,
            self.auto_weather,
            deep_work_active,
        )
    }

    pub fn cycle_weather_mode(&mut self) {
        self.save.settings.weather_mode = match self.save.settings.weather_mode.as_str() {
            "auto" => "sunny",
            "sunny" => "breezy",
            "breezy" => "rain",
            "rain" => "misty",
            _ => "auto",
        }
        .to_string();
        self.dirty_save = true;
    }

    pub fn is_frenzy_active(&self) -> bool {
        self.frenzy_timer > 0.0
    }

    pub fn total_base_luck(&self) -> f64 {
        let rod = self.cfg.rod_for_level(self.save.rod_level);
        let boat = self.cfg.boat_for_level(self.save.boat_level);
        let frenzy = if self.is_frenzy_active() { 0.15 } else { 0.0 };
        let frog = if self.save.frog_blessing_catches > 0 {
            0.15
        } else {
            0.0
        };
        let rain_charm = if self.save.equipped_charm == "charm_raindrop"
            && matches!(
                self.effective_weather(),
                WeatherKind::CozyRain | WeatherKind::Misty
            ) {
            0.12
        } else {
            0.0
        };
        self.timer.focus_luck_bonus() + rod.base_luck + boat.base_luck + frenzy + frog + rain_charm
    }

    pub fn cycle_shop_bait(&mut self, delta: i32) {
        self.shop_bait_idx = ((self.shop_bait_idx as i32 + delta).rem_euclid(4)) as usize;
    }

    pub fn claimable_orders_count(&self) -> usize {
        self.save
            .daily_orders
            .iter()
            .filter(|o| o.is_claimable())
            .count()
    }

    pub fn claim_daily_order(&mut self, idx: usize) -> bool {
        if let Some((coins, bait_id, bait_qty)) = economy::claim_daily_order(&mut self.save, idx) {
            let bait_name = match bait_id.as_str() {
                "bait_moss" => "Moss",
                "bait_firefly" => "Firefly",
                "bait_star" => "Star",
                _ => "Worm",
            };
            self.add_material("mat_river_pearl", 1);
            self.save.journal.orders_claimed_total =
                self.save.journal.orders_claimed_total.saturating_add(1);
            self.external_sparkle_timer = 2.0;
            self.push_sfx(SfxEvent::CoinClink);
            self.set_toast(format!(
                "Order! +{}C +{} {} +1 Pearl",
                coins, bait_qty, bait_name
            ));
            self.dirty_save = true;
            return true;
        }
        false
    }

    // -------------------------------------------------------------------------
    // Phase 4: Materials, Trophy Lock, Tackle Bench Crafting & Live Gear Equip
    // -------------------------------------------------------------------------

    pub fn material_count(&self, mat_id: &str) -> u32 {
        *self.save.materials.get(mat_id).unwrap_or(&0)
    }

    pub fn add_material(&mut self, mat_id: &str, qty: u32) {
        if qty == 0 {
            return;
        }
        let entry = self.save.materials.entry(mat_id.to_string()).or_insert(0);
        *entry = entry.saturating_add(qty);
    }

    pub fn is_gear_unlocked(&self, gear_id: &str) -> bool {
        if wardrobe::find_item(gear_id).is_some_and(|w| w.default_unlocked()) {
            return true;
        }
        self.save.unlocked_gear.iter().any(|id| id == gear_id)
    }

    pub fn is_gear_equipped(&self, gear_id: &str) -> bool {
        self.save.equipped_charm == gear_id
            || self.save.equipped_hat == gear_id
            || self.save.equipped_bobber == gear_id
            || self.save.equipped_decor == gear_id
            || self.save.equipped_skin == gear_id
            || self.save.equipped_hair == gear_id
            || self.save.equipped_shirt == gear_id
            || self.save.equipped_outer == gear_id
            || self.save.equipped_scarf == gear_id
            || self.save.equipped_pants == gear_id
            || self.save.equipped_boots == gear_id
    }

    pub fn unlocked_gear_list(&self) -> Vec<&'static crafting::GearItemDef> {
        crafting::GEAR_ITEMS
            .iter()
            .filter(|g| self.is_gear_unlocked(g.id))
            .collect()
    }

    /// Unlocked non-Hat fishing gear (Charms, Bobbers, Dock Decor) shown in Wardrobe's `[GEAR]` tab.
    pub fn unlocked_non_hat_gear_list(&self) -> Vec<&'static crafting::GearItemDef> {
        crafting::GEAR_ITEMS
            .iter()
            .filter(|g| g.category != GearCategory::Hat && self.is_gear_unlocked(g.id))
            .collect()
    }

    /// Unlocked Wardrobe items for a specific Angler appearance slot.
    pub fn unlocked_wardrobe_for_slot(&self, slot: WardrobeSlot) -> Vec<&'static wardrobe::WardrobeItemDef> {
        wardrobe::WARDROBE_ITEMS
            .iter()
            .filter(|i| i.slot == slot && self.is_gear_unlocked(i.id))
            .collect()
    }

    /// Count of owned non-starter (Shop + Craft) wardrobe items vs total collectable wardrobe items.
    pub fn wardrobe_owned_count(&self) -> (usize, usize) {
        let total = wardrobe::WARDROBE_ITEMS.len();
        let owned = wardrobe::WARDROBE_ITEMS
            .iter()
            .filter(|i| self.is_gear_unlocked(i.id))
            .count();
        (owned, total)
    }

    pub fn angler_appearance(&self) -> AnglerAppearance {
        AnglerAppearance {
            skin: self.save.equipped_skin.clone(),
            hair: self.save.equipped_hair.clone(),
            hat: self.save.equipped_hat.clone(),
            shirt: self.save.equipped_shirt.clone(),
            outer: self.save.equipped_outer.clone(),
            scarf: self.save.equipped_scarf.clone(),
            pants: self.save.equipped_pants.clone(),
            boots: self.save.equipped_boots.clone(),
        }
    }

    pub fn toggle_lock_selected_fish(&mut self) -> bool {
        let info = if let Some(item) = self.save.basket.get_mut(self.selected_basket_idx) {
            item.locked = !item.locked;
            Some((item.item_id.clone(), item.locked))
        } else {
            None
        };
        if let Some((item_id, locked)) = info {
            let name = self.item_display_name(&item_id).to_string();
            if locked {
                self.set_toast(format!("Locked {} (safe from Sell All)", name));
            } else {
                self.set_toast(format!("Unlocked {}", name));
            }
            self.dirty_save = true;
            return true;
        }
        false
    }

    pub fn unlocked_sell_summary(&self) -> (usize, u32) {
        let mut count = 0usize;
        let mut total = 0u32;
        for item in &self.save.basket {
            if !item.locked {
                count += 1;
                total = total.saturating_add(economy::sell_price_with_grade(
                    &item.item_id,
                    item.effective_grade(),
                    &self.featured_fish_id,
                    &self.cfg,
                ));
            }
        }
        (count, total)
    }

    pub fn can_craft(&self, recipe_id: &str) -> bool {
        let Some(rcp) = crafting::find_recipe(recipe_id) else {
            return false;
        };
        if let CraftOutput::Gear { gear_id } = rcp.output {
            if self.is_gear_unlocked(gear_id) {
                return false;
            }
        }
        rcp.ingredients
            .iter()
            .all(|(mat_id, need)| self.material_count(mat_id) >= *need)
    }

    pub fn any_craftable_recipe(&self) -> bool {
        crafting::CRAFT_RECIPES
            .iter()
            .any(|r| self.can_craft(r.id))
    }

    pub fn craft_recipe(&mut self, recipe_id: &str) -> bool {
        let Some(rcp) = crafting::find_recipe(recipe_id) else {
            return false;
        };
        if !self.can_craft(recipe_id) {
            return false;
        }
        for (mat_id, need) in rcp.ingredients {
            if let Some(entry) = self.save.materials.get_mut(*mat_id) {
                *entry = entry.saturating_sub(*need);
                if *entry == 0 {
                    self.save.materials.remove(*mat_id);
                }
            }
        }
        match rcp.output {
            CraftOutput::Bait { bait_id, qty } => {
                *self.save.bait_counts.entry(bait_id.to_string()).or_insert(0) += qty;
                self.external_sparkle_timer = 1.6;
                self.set_toast(format!("Crafted {}!", rcp.name(self.locale)));
            }
            CraftOutput::Gear { gear_id } => {
                if !self.save.unlocked_gear.iter().any(|x| x == gear_id) {
                    self.save.unlocked_gear.push(gear_id.to_string());
                }
                // Auto-equip newly crafted style/charm so the user sees it LIVE right away!
                self.equip_gear_internal(gear_id);
                self.external_sparkle_timer = 2.0;
                self.set_toast(format!("Crafted & Equipped {}!", rcp.name(self.locale)));
            }
        }
        self.save.journal.items_crafted_total =
            self.save.journal.items_crafted_total.saturating_add(1);
        self.push_sfx(SfxEvent::CoinClink);
        self.dirty_save = true;
        true
    }

    fn equip_gear_internal(&mut self, gear_id: &str) {
        if let Some(w) = wardrobe::find_item(gear_id) {
            match w.slot {
                WardrobeSlot::Skin => self.save.equipped_skin = gear_id.to_string(),
                WardrobeSlot::Hair => self.save.equipped_hair = gear_id.to_string(),
                WardrobeSlot::Hat => self.save.equipped_hat = gear_id.to_string(),
                WardrobeSlot::Shirt => self.save.equipped_shirt = gear_id.to_string(),
                WardrobeSlot::Outer => self.save.equipped_outer = gear_id.to_string(),
                WardrobeSlot::Scarf => self.save.equipped_scarf = gear_id.to_string(),
                WardrobeSlot::Pants => self.save.equipped_pants = gear_id.to_string(),
                WardrobeSlot::Boots => self.save.equipped_boots = gear_id.to_string(),
            }
            return;
        }
        if let Some(def) = crafting::find_gear(gear_id) {
            match def.category {
                GearCategory::Charm => self.save.equipped_charm = gear_id.to_string(),
                GearCategory::Hat => self.save.equipped_hat = gear_id.to_string(),
                GearCategory::Bobber => self.save.equipped_bobber = gear_id.to_string(),
                GearCategory::Decor => self.save.equipped_decor = gear_id.to_string(),
            }
        }
    }

    pub fn equip_or_toggle_gear(&mut self, gear_id: &str) -> bool {
        if !self.is_gear_unlocked(gear_id) {
            return false;
        }
        if let Some(w) = wardrobe::find_item(gear_id) {
            self.equip_gear_internal(gear_id);
            let msg = match self.locale {
                Locale::En => format!("Wearing {}!", w.name(self.locale)),
                Locale::Id => format!("Memakai {}!", w.name(self.locale)),
            };
            self.set_toast(msg);
            self.dirty_save = true;
            return true;
        }
        let Some(def) = crafting::find_gear(gear_id) else {
            return false;
        };
        let already = self.is_gear_equipped(gear_id);
        match def.category {
            GearCategory::Charm => {
                if already {
                    self.save.equipped_charm = "none".to_string();
                    self.set_toast(format!("Removed {}", def.name(self.locale)));
                } else {
                    self.save.equipped_charm = gear_id.to_string();
                    self.set_toast(format!("Equipped {}", def.name(self.locale)));
                }
            }
            GearCategory::Decor => {
                if already {
                    self.save.equipped_decor = "none".to_string();
                    self.set_toast(format!("Removed {}", def.name(self.locale)));
                } else {
                    self.save.equipped_decor = gear_id.to_string();
                    self.set_toast(format!("Placed {} on dock!", def.name(self.locale)));
                }
            }
            GearCategory::Hat => {
                self.save.equipped_hat = gear_id.to_string();
                self.set_toast(format!("Wearing {}!", def.name(self.locale)));
            }
            GearCategory::Bobber => {
                self.save.equipped_bobber = gear_id.to_string();
                self.set_toast(format!("Using {}!", def.name(self.locale)));
            }
        }
        self.dirty_save = true;
        true
    }

    /// Purchase a pure-cosmetic outfit item from `SHOP -> OUTFIT` using Coins and equip it live!
    pub fn buy_wardrobe_item(&mut self, item_id: &str) -> bool {
        let Some(item) = wardrobe::find_item(item_id) else {
            return false;
        };
        if self.is_gear_unlocked(item_id) {
            return self.equip_or_toggle_gear(item_id);
        }
        let Some(price) = item.shop_price() else {
            return false;
        };
        if self.save.coins < price {
            let msg = match self.locale {
                Locale::En => format!("Need {}C for {}!", price, item.name(self.locale)),
                Locale::Id => format!("Butuh {}C untuk {}!", price, item.name(self.locale)),
            };
            self.set_toast(msg);
            return false;
        }
        self.save.coins = self.save.coins.saturating_sub(price);
        if !self.save.unlocked_gear.iter().any(|x| x == item_id) {
            self.save.unlocked_gear.push(item_id.to_string());
        }
        self.equip_gear_internal(item_id);
        self.external_sparkle_timer = 1.8;
        self.push_sfx(SfxEvent::CoinClink);
        let msg = match self.locale {
            Locale::En => format!("Bought & Wearing {}!", item.name(self.locale)),
            Locale::Id => format!("Dibeli & Dipakai: {}!", item.name(self.locale)),
        };
        self.set_toast(msg);
        self.dirty_save = true;
        true
    }

    /// Randomize clothing slots (`Hat`, `Shirt`, `Outer`, `Scarf`, `Pants`, `Boots`) from owned items.
    /// Keeps Skin Tone & Hair Color untouched so the player's identity stays personal!
    pub fn randomize_wardrobe(&mut self) {
        let slots = [
            WardrobeSlot::Hat,
            WardrobeSlot::Shirt,
            WardrobeSlot::Outer,
            WardrobeSlot::Scarf,
            WardrobeSlot::Pants,
            WardrobeSlot::Boots,
        ];
        for slot in slots {
            let owned = self.unlocked_wardrobe_for_slot(slot);
            if !owned.is_empty() {
                let pick = owned[self.rng.usize(0..owned.len())];
                self.equip_gear_internal(pick.id);
            }
        }
        self.push_sfx(SfxEvent::SailWhoosh);
        let msg = match self.locale {
            Locale::En => "Fresh randomized outfit!".to_string(),
            Locale::Id => "Gaya outfit acak baru!".to_string(),
        };
        self.set_toast(msg);
        self.dirty_save = true;
    }

    pub fn cycle_wardrobe_pose(&mut self) {
        self.wardrobe_pose = (self.wardrobe_pose + 1) % 4;
    }

    /// Click Si Kodock while perched (or hopping along the Bottom Taskbar Promenade!)
    /// to receive +15% Luck for the next 3 catches (4 catches with Frog Bell!) & +5C!
    pub fn click_frog(&mut self) -> bool {
        let bless_catches: u8 = if self.save.equipped_charm == "charm_frog_bell" {
            4
        } else {
            3
        };
        if self.dock.is_bottom_promenade_active(
            self.save.settings.dock_edge,
            self.save.settings.notch_auto_hide,
            self.ui_mode,
        ) {
            let pw = self.dock.promenade_logical_w;
            let granted = self.dock.taskbar_frog.on_pet(pw);
            self.push_sfx(SfxEvent::FrogRibbit);
            if granted {
                self.save.frog_blessing_catches = bless_catches;
                self.save.coins = self.save.coins.saturating_add(5);
                self.save.stats.frog_blessings = self.save.stats.frog_blessings.saturating_add(1);
                self.external_sparkle_timer = 2.2;
                self.set_toast(format!("Si Kodock! +15% Luck({}x) +5C", bless_catches));
                self.dirty_save = true;
            }
            return true;
        }
        let Some(frog) = &mut self.wildlife.frog else {
            return false;
        };
        if !frog.is_clickable() {
            return false;
        }
        frog.blessed = true;
        // Prompt a joyful crouch-and-splash leap right after blessing!
        if frog.elapsed < frog.sit_duration {
            frog.elapsed = frog.sit_duration;
        }
        self.save.frog_blessing_catches = bless_catches;
        self.save.coins = self.save.coins.saturating_add(5);
        self.save.stats.frog_blessings = self.save.stats.frog_blessings.saturating_add(1);
        self.external_sparkle_timer = 2.2;
        self.push_sfx(SfxEvent::FrogRibbit);
        self.set_toast(format!("Si Kodock! +15% Luck({}x) +5C", bless_catches));
        self.dirty_save = true;
        true
    }

    /// Click the roaming Spotted Autumn Stag Deer in Maple Vale for a cozy heart/sparkle reaction
    /// and a gentle zero-stress flavor bonus (`+3C` when off cooldown).
    pub fn pet_maple_deer(&mut self) -> bool {
        if self.meeting_stealth_active || self.active_biome() != BiomeId::MapleVale {
            return false;
        }
        if !self.save.journal.petted_maple_deer {
            self.save.journal.petted_maple_deer = true;
            self.dirty_save = true;
        }
        self.maple_deer_react_timer = 2.2;
        self.push_sfx(SfxEvent::CoinClink);
        if self.maple_deer_cooldown <= 0.0 {
            self.maple_deer_cooldown = if self.timer.fast_demo { 6.0 } else { 45.0 };
            self.save.coins = self.save.coins.saturating_add(3);
            self.external_sparkle_timer = self.external_sparkle_timer.max(1.4);
            let msg = match self.locale {
                Locale::En => "Autumn Stag nods warmly! +3C",
                Locale::Id => "Rusa Maple menyapa hangat! +3C",
            };
            self.set_toast(msg);
            self.dirty_save = true;
            true
        } else {
            let msg = match self.locale {
                Locale::En => "Autumn Stag looks peaceful!",
                Locale::Id => "Rusa Maple tampak tenang!",
            };
            self.set_toast(msg);
            false
        }
    }

    /// Click the roaming Red Fox in Maple Vale for a playful hop, heart/sparkle reaction,
    /// and a gentle zero-stress flavor bonus (`+3C` + 35% chance for a cozy foraging material!).
    pub fn pet_maple_fox(&mut self) -> bool {
        if self.meeting_stealth_active || self.active_biome() != BiomeId::MapleVale {
            return false;
        }
        if !self.save.journal.petted_maple_fox {
            self.save.journal.petted_maple_fox = true;
            self.dirty_save = true;
        }
        self.maple_fox_react_timer = 2.2;
        self.push_sfx(SfxEvent::CoinClink);
        if self.maple_fox_cooldown <= 0.0 {
            self.maple_fox_cooldown = if self.timer.fast_demo { 6.0 } else { 45.0 };
            self.save.coins = self.save.coins.saturating_add(3);
            self.external_sparkle_timer = self.external_sparkle_timer.max(1.4);
            let bonus_mat = if self.rng.f64() < 0.35 {
                let mat_id = if self.rng.bool() {
                    "mat_driftwood"
                } else {
                    "mat_river_moss"
                };
                self.add_material(mat_id, 1);
                crafting::find_material(mat_id).map(|m| m.name(self.locale))
            } else {
                None
            };
            let msg = match (self.locale, bonus_mat) {
                (Locale::En, Some(m)) => format!("Red Fox shares +1 {} +3C!", m),
                (Locale::Id, Some(m)) => format!("Rubah Merah bawa +1 {} +3C!", m),
                (Locale::En, None) => "Red Fox wags happily! +3C".to_string(),
                (Locale::Id, None) => "Rubah Merah melompat senang! +3C".to_string(),
            };
            self.set_toast(msg);
            self.dirty_save = true;
            true
        } else {
            let msg = match self.locale {
                Locale::En => "Red Fox trots happily!",
                Locale::Id => "Rubah Merah tampak ceria!",
            };
            self.set_toast(msg);
            false
        }
    }

    /// Click the soaking Capybara with Golden Yuzu in Frostpine Valley for a cozy blissful wiggle,
    /// warm heart reaction, and gentle zero-stress flavor bonus (`+3C` + 35% foraging material!).
    pub fn pet_frost_capybara(&mut self) -> bool {
        if self.meeting_stealth_active || self.active_biome() != BiomeId::FrostpineValley {
            return false;
        }
        if !self.save.journal.petted_frost_capybara {
            self.save.journal.petted_frost_capybara = true;
            self.dirty_save = true;
        }
        self.frost_capybara_react_timer = 2.4;
        self.push_sfx(SfxEvent::Cast);
        if self.frost_capybara_cooldown <= 0.0 {
            self.frost_capybara_cooldown = if self.timer.fast_demo { 6.0 } else { 45.0 };
            self.save.coins = self.save.coins.saturating_add(3);
            self.external_sparkle_timer = self.external_sparkle_timer.max(1.4);
            let bonus_mat = if self.rng.f64() < 0.35 {
                let mat_id = if self.rng.bool() {
                    "mat_glow_pebble"
                } else {
                    "mat_river_moss"
                };
                self.add_material(mat_id, 1);
                crafting::find_material(mat_id).map(|m| m.name(self.locale))
            } else {
                None
            };
            let msg = match (self.locale, bonus_mat) {
                (Locale::En, Some(m)) => format!("Yuzu Capybara shares +1 {} +3C!", m),
                (Locale::Id, Some(m)) => format!("Kapibara Yuzu beri +1 {} +3C!", m),
                (Locale::En, None) => "Yuzu Capybara relaxes happily! +3C".to_string(),
                (Locale::Id, None) => "Kapibara Yuzu merem nikmat! +3C".to_string(),
            };
            self.set_toast(msg);
            self.dirty_save = true;
            true
        } else {
            let msg = match self.locale {
                Locale::En => "Yuzu Capybara enjoys the warm spring!",
                Locale::Id => "Kapibara Yuzu santai berendam!",
            };
            self.set_toast(msg);
            false
        }
    }

    /// Click the perched Shima-Enaga snow fairy bird in Frostpine Valley for a fluffy wing-flutter,
    /// rosy blush heart pop, and gentle zero-stress flavor bonus (`+3C` when off cooldown).
    pub fn pet_frost_bird(&mut self) -> bool {
        if self.meeting_stealth_active || self.active_biome() != BiomeId::FrostpineValley {
            return false;
        }
        if !self.save.journal.petted_frost_bird {
            self.save.journal.petted_frost_bird = true;
            self.dirty_save = true;
        }
        self.frost_bird_react_timer = 2.2;
        self.push_sfx(SfxEvent::CoinClink);
        if self.frost_bird_cooldown <= 0.0 {
            self.frost_bird_cooldown = if self.timer.fast_demo { 6.0 } else { 45.0 };
            self.save.coins = self.save.coins.saturating_add(3);
            self.external_sparkle_timer = self.external_sparkle_timer.max(1.4);
            let msg = match self.locale {
                Locale::En => "Shima-Enaga chirps & puffs up! +3C",
                Locale::Id => "Shima-Enaga berkicau menggemaskan! +3C",
            };
            self.set_toast(msg);
            self.dirty_save = true;
            true
        } else {
            let msg = match self.locale {
                Locale::En => "Shima-Enaga tilts its fluffy head!",
                Locale::Id => "Shima-Enaga memiringkan kepala!",
            };
            self.set_toast(msg);
            false
        }
    }

    pub fn item_display_name<'a>(&'a self, item_id: &'a str) -> &'a str {
        if let Some(it) = self.cfg.find_item(item_id) {
            match self.locale {
                Locale::En => &it.name_en,
                Locale::Id => &it.name_id,
            }
        } else {
            item_id
        }
    }

    pub fn bait_count(&self, bait_id: &str) -> u32 {
        *self.save.bait_counts.get(bait_id).unwrap_or(&0)
    }

    pub fn basket_capacity(&self) -> usize {
        self.cfg.basket_for_level(self.save.basket_level).capacity
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast_text = Some(msg.into());
        self.toast_timer = 3.5;
    }

    pub fn toggle_focus(&mut self) {
        self.timer.toggle();
        if self.timer.is_actively_focusing() {
            self.session_haul = None;
        }
    }

    pub fn reset_focus(&mut self) {
        self.timer.reset(&self.cfg);
        self.session_tracker.reset();
        self.session_haul = None;
    }

    pub fn set_timer_mode(&mut self, mode: TimerMode) {
        self.timer.custom_focus_minutes = self.save.settings.custom_focus_minutes.clamp(10, 120);
        self.timer.custom_break_minutes = self.save.settings.custom_break_minutes.clamp(5, 30);
        self.timer.set_mode(mode, &self.cfg);
        self.session_tracker.reset();
        self.session_haul = None;
    }

    pub fn adjust_custom_focus_minutes(&mut self, delta: i32) {
        let cur = self.save.settings.custom_focus_minutes.clamp(10, 120) as i32;
        let next = (cur + delta).clamp(10, 120) as u32;
        self.save.settings.custom_focus_minutes = next;
        self.timer.custom_focus_minutes = next;
        self.timer.custom_break_minutes = self.save.settings.custom_break_minutes.clamp(5, 30);
        if self.timer.mode != TimerMode::Custom {
            self.timer.set_mode(TimerMode::Custom, &self.cfg);
        } else if !self.timer.running {
            self.timer.reset_phase_duration(&self.cfg);
        }
        self.dirty_save = true;
    }

    pub fn adjust_custom_break_minutes(&mut self, delta: i32) {
        let cur = self.save.settings.custom_break_minutes.clamp(5, 30) as i32;
        let next = (cur + delta).clamp(5, 30) as u32;
        self.save.settings.custom_break_minutes = next;
        self.timer.custom_break_minutes = next;
        if self.timer.mode == TimerMode::Custom && !self.timer.running && self.timer.is_on_break() {
            self.timer.reset_phase_duration(&self.cfg);
        }
        self.dirty_save = true;
    }

    pub fn clear_focus_goal(&mut self) {
        self.save.focus_goal.clear();
        self.focus_goal_focused = false;
        self.dirty_save = true;
    }

    pub fn active_focus_goal_display(&self) -> Option<&str> {
        let trimmed = self.save.focus_goal.trim();
        if trimmed.is_empty() {
            None
        } else if self.meeting_stealth_active {
            Some("[Focus Session]")
        } else {
            Some(trimmed)
        }
    }

    pub fn toggle_launch_on_startup(&mut self) {
        let target = !self.save.settings.launch_on_startup;
        match crate::platform::startup::set_startup_enabled(target) {
            Ok(()) => {
                self.save.settings.launch_on_startup = target;
                self.dirty_save = true;
                let msg = match (target, self.locale) {
                    (true, Locale::Id) => "Auto-Start Windows: AKTIF",
                    (true, Locale::En) => "Windows Startup: ON",
                    (false, Locale::Id) => "Auto-Start Windows: MATI",
                    (false, Locale::En) => "Windows Startup: OFF",
                };
                self.set_toast(msg);
            }
            Err(err) => {
                self.set_toast(format!("Startup err: {}", err));
            }
        }
    }

    pub fn sync_startup_from_os(&mut self) {
        self.save.settings.launch_on_startup = crate::platform::startup::is_startup_enabled();
    }

    pub fn start_focus_for_event(&mut self, local_id: &str) {
        if let Some(entry) = self
            .today_and_tomorrow_events()
            .into_iter()
            .find(|e| e.local_id == local_id)
        {
            let dur = if entry.remaining_secs >= 60.0 {
                entry.remaining_secs
            } else {
                25.0 * 60.0
            };
            self.session_tracker.reset();
            self.session_haul = None;
            self.timer.start_calendar_focus(
                dur,
                entry.local_id.clone(),
                entry.summary.clone(),
                &self.cfg,
            );
            self.auto_started_events.insert(entry.local_id);
            let mins = (dur / 60.0).round() as u32;
            self.set_toast(format!("Focus: {} ({}m)", entry.summary, mins));
        }
    }

    pub fn toggle_expand(&mut self) {
        self.ui_mode = match self.ui_mode {
            UiMode::Minimized => UiMode::Expanded,
            UiMode::QuickPopover(_) => {
                self.open_full_from_popover();
                return;
            }
            UiMode::Expanded => {
                self.task_input_focused = false;
                UiMode::Minimized
            }
        };
    }

    pub fn set_scale(&mut self, scale: u32) {
        let clamped = scale.clamp(1, 3);
        if self.save.settings.scale != clamped {
            self.save.settings.scale = clamped;
            self.dirty_save = true;
        }
    }

    pub fn cycle_time_mode(&mut self) {
        self.save.settings.time_mode = match self.save.settings.time_mode.as_str() {
            "auto" => "day",
            "day" => "evening",
            "evening" => "night",
            _ => "auto",
        }
        .to_string();
        self.dirty_save = true;
    }

    pub fn toggle_always_on_top(&mut self) {
        self.save.settings.always_on_top = !self.save.settings.always_on_top;
        self.dirty_save = true;
    }

    pub fn equip_bait(&mut self, bait_id: &str) {
        if bait_id == "none" || self.bait_count(bait_id) > 0 {
            self.save.equipped_bait = bait_id.to_string();
            self.dirty_save = true;
        }
    }

    pub fn cycle_task_list(&mut self, delta: i32) {
        if !self.sync_ui.is_connected() || self.sync_ui.task_lists.is_empty() {
            self.sync_ui.selected_task_list_id = None;
            return;
        }
        let total = 1 + self.sync_ui.task_lists.len(); // 0 = Local, 1.. = Google Lists
        let cur_idx = match self.sync_ui.selected_task_list_id.as_deref() {
            None => 0usize,
            Some(id) => self
                .sync_ui
                .task_lists
                .iter()
                .position(|l| l.list_id == id)
                .map(|i| i + 1)
                .unwrap_or(0),
        };
        let next = ((cur_idx as i32 + delta).rem_euclid(total as i32)) as usize;
        self.sync_ui.selected_task_list_id = if next == 0 {
            None
        } else {
            self.sync_ui
                .task_lists
                .get(next - 1)
                .map(|l| l.list_id.clone())
        };
        self.task_scroll = 0;
    }

    pub fn add_task_from_input(&mut self) {
        let trimmed = self.task_input.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let next_num = self.save.tasks.len() + 1;
        let id = format!("t{}_{}", next_num, self.rng.u32(100..999));
        self.save.tasks.push(TaskItem {
            id,
            title: trimmed,
            completed: false,
            rewarded: false,
        });
        self.task_input.clear();
        self.dirty_save = true;
    }

    pub fn toggle_task(&mut self, idx: usize) {
        if let Some(id) = self.save.tasks.get(idx).map(|t| t.id.clone()) {
            let rewarded = economy::toggle_task_complete(&mut self.save, &id, &self.cfg);
            if rewarded {
                self.set_toast("+1 Star Bait, +5 Coins!");
            }
            self.dirty_save = true;
        }
    }

    pub fn delete_task(&mut self, idx: usize) {
        if idx < self.save.tasks.len() {
            self.save.tasks.remove(idx);
            self.dirty_save = true;
        }
    }

    pub fn apply_sync_event(&mut self, ev: SyncEvent) {
        match ev {
            SyncEvent::Snapshot(snap) => {
                let was_connected = self.sync_ui.is_connected();
                self.sync_ui.account = snap.account;
                self.sync_ui.status = snap.status;
                self.sync_ui.calendars = snap.calendars;
                self.sync_ui.events = snap.events;
                self.sync_ui.task_lists = snap.task_lists;
                self.sync_ui.google_tasks = snap.google_tasks;
                self.sync_ui.queued_count = snap.queued_count;
                self.sync_ui.mock_offline = snap.mock_offline;

                // Validate selected Google Task List still exists; default to primary list on first connect
                if let Some(sel) = &self.sync_ui.selected_task_list_id {
                    if !self.sync_ui.task_lists.iter().any(|l| &l.list_id == sel) {
                        self.sync_ui.selected_task_list_id = None;
                    }
                } else if !was_connected && self.sync_ui.is_connected() {
                    if let Some(first) = self.sync_ui.task_lists.first() {
                        self.sync_ui.selected_task_list_id = Some(first.list_id.clone());
                    }
                }
                if !self.sync_ui.is_connected() {
                    self.sync_ui.selected_task_list_id = None;
                    self.meeting_stealth_active = false;
                    self.active_meeting_title = None;
                }
                self.evaluate_calendar_hooks();
            }
            SyncEvent::StatusChanged(st) => {
                self.sync_ui.status = st;
            }
            SyncEvent::Toast(msg) => {
                self.set_toast(msg);
            }
            SyncEvent::ExternalTaskRewarded { count } => {
                if count > 0 {
                    *self
                        .save
                        .bait_counts
                        .entry("bait_star".to_string())
                        .or_insert(0) += count;
                    let coins = count.saturating_mul(self.cfg.task_reward_coins);
                    self.save.coins = self.save.coins.saturating_add(coins);
                    self.external_sparkle_timer = 2.6;
                    self.set_toast(format!("Google Task done! +{} Star, +{}C", count, coins));
                    self.dirty_save = true;
                }
            }
            SyncEvent::CloudSavePulled(cloud) => {
                self.save = cloud;
                self.save.settings.scale = self.save.settings.scale.clamp(1, 3);
                self.save.settings.ambient_volume = self.save.settings.ambient_volume.min(100);
                self.save.settings.sfx_volume = self.save.settings.sfx_volume.min(100);
                self.dirty_save = false;
            }
        }
    }

    pub fn calendar_color(&self, calendar_id: &str) -> [u8; 4] {
        let hex = self
            .sync_ui
            .calendars
            .iter()
            .find(|c| c.calendar_id == calendar_id)
            .and_then(|c| c.background_color.as_deref())
            .unwrap_or("#79A368");
        map_hex_to_cozy_accent(hex)
    }

    /// Returns Today & Tomorrow's chronological events for the `360x240` Compact Agenda.
    pub fn today_and_tomorrow_events(&self) -> Vec<AgendaEntry> {
        let now = Local::now();
        let today = now.date_naive();
        let tomorrow = today + ChronoDuration::days(1);
        let mut out = Vec::new();

        for ev in &self.sync_ui.events {
            if ev.status == "cancelled" {
                continue;
            }
            if ev.is_all_day {
                if let Ok(d) = NaiveDate::parse_from_str(&ev.start_iso, "%Y-%m-%d") {
                    if d == today || d == tomorrow {
                        out.push(AgendaEntry {
                            local_id: ev.local_id.clone(),
                            summary: ev.summary.clone(),
                            time_label: "ALL".to_string(),
                            day_badge: if d == today { "TDY" } else { "TMR" },
                            color: self.calendar_color(&ev.calendar_id),
                            hangout_link: ev.hangout_link.clone(),
                            remaining_secs: 25.0 * 60.0,
                            is_live: d == today,
                        });
                    }
                }
            } else if let Ok(st) = DateTime::parse_from_rfc3339(&ev.start_iso) {
                let st_local = st.with_timezone(&Local);
                let en_local = DateTime::parse_from_rfc3339(&ev.end_iso)
                    .map(|e| e.with_timezone(&Local))
                    .unwrap_or_else(|_| st_local + ChronoDuration::minutes(30));

                let d = st_local.date_naive();
                if d != today && d != tomorrow {
                    continue;
                }
                // Skip events that already ended more than 5 minutes ago
                if en_local < now - ChronoDuration::minutes(5) {
                    continue;
                }
                let is_live = st_local <= now && en_local >= now;
                let rem = if is_live {
                    (en_local - now).num_seconds().max(60) as f64
                } else {
                    (en_local - st_local).num_seconds().max(60) as f64
                };
                out.push(AgendaEntry {
                    local_id: ev.local_id.clone(),
                    summary: ev.summary.clone(),
                    time_label: st_local.format("%H:%M").to_string(),
                    day_badge: if d == today { "TDY" } else { "TMR" },
                    color: self.calendar_color(&ev.calendar_id),
                    hangout_link: ev.hangout_link.clone(),
                    remaining_secs: rem,
                    is_live,
                });
            }
        }
        out
    }

    fn evaluate_calendar_hooks(&mut self) {
        if !self.sync_ui.is_connected() || !self.save.settings.google_calendar_enabled {
            self.meeting_stealth_active = false;
            self.active_meeting_title = None;
            return;
        }
        let now = Local::now();
        let mut live_meeting: Option<String> = None;
        let mut live_focus: Option<(String, String, f64)> = None;

        for ev in &self.sync_ui.events {
            if ev.is_all_day || ev.status == "cancelled" {
                continue;
            }
            let Ok(st) = DateTime::parse_from_rfc3339(&ev.start_iso) else {
                continue;
            };
            let Ok(en) = DateTime::parse_from_rfc3339(&ev.end_iso) else {
                continue;
            };
            let st_l = st.with_timezone(&Local);
            let en_l = en.with_timezone(&Local);
            if now < st_l || now > en_l {
                continue;
            }
            let lower = ev.summary.to_ascii_lowercase();
            let is_meeting = ev.hangout_link.is_some()
                || self
                    .save
                    .settings
                    .meeting_keywords
                    .iter()
                    .any(|kw| !kw.is_empty() && lower.contains(&kw.to_ascii_lowercase()));
            if is_meeting {
                live_meeting = Some(ev.summary.clone());
                break;
            }
            let is_focus = self
                .save
                .settings
                .focus_keywords
                .iter()
                .any(|kw| !kw.is_empty() && lower.contains(&kw.to_ascii_lowercase()));
            if is_focus {
                let rem = (en_l - now).num_seconds().max(60) as f64;
                live_focus = Some((ev.local_id.clone(), ev.summary.clone(), rem));
            }
        }

        if let Some(title) = live_meeting {
            if self.save.settings.meeting_stealth_enabled {
                self.meeting_stealth_active = true;
                self.active_meeting_title = Some(title);
                return;
            }
        }
        self.meeting_stealth_active = false;
        self.active_meeting_title = None;

        if self.save.settings.google_auto_focus_calendar && !self.timer.running {
            if let Some((ev_id, title, rem)) = live_focus {
                if !self.auto_started_events.contains(&ev_id) {
                    self.auto_started_events.insert(ev_id.clone());
                    self.timer
                        .start_calendar_focus(rem, ev_id, title.clone(), &self.cfg);
                    self.set_toast(format!("Auto-Focus: {}", title));
                }
            }
        }
    }

    /// Effective biome rendered, fished, and scored for audio.
    /// When visiting a Cozy Room as a guest, returns the Host's room biome (Free Biome Visiting!)
    /// without mutating `save.active_biome` or unlocking `save.unlocked_biomes` permanently.
    pub fn active_biome(&self) -> BiomeId {
        if let Some(room_biome) = self.mp.room_biome {
            return room_biome;
        }
        BiomeId::from_id(&self.save.active_biome)
    }

    #[allow(dead_code)]
    pub fn home_biome(&self) -> BiomeId {
        BiomeId::from_id(&self.save.active_biome)
    }

    pub fn is_biome_unlocked(&self, biome: BiomeId) -> bool {
        if self.unlock_all_biomes {
            return true;
        }
        biome
            .def()
            .is_unlocked(&self.save.unlocked_biomes, &self.owned_dlc_app_ids)
    }

    pub fn unlocked_biome_ids(&self) -> Vec<String> {
        biome::BIOMES
            .iter()
            .filter(|b| self.is_biome_unlocked(b.id))
            .map(|b| b.id.id().to_string())
            .collect()
    }

    /// Base-game Fishpedia completion `(discovered, total)` strictly counting `is_base_game == true`
    /// biomes so optional paid DLC expansions never block 100% base completion!
    pub fn base_discovered_fish_count(&self) -> (usize, usize) {
        let mut disc = 0usize;
        let mut tot = 0usize;
        for b in biome::BIOMES.iter().filter(|b| b.is_base_game) {
            for it in self.cfg.fish_for_biome(b.id.id()) {
                tot += 1;
                if self
                    .save
                    .collection
                    .get(&it.id)
                    .map(|e| e.caught_count > 0)
                    .unwrap_or(false)
                {
                    disc += 1;
                }
            }
        }
        (disc, tot)
    }

    // -------------------------------------------------------------------------
    // Feature 21: "The Old Angler's Journal" (Main Story, Letters & Cozy Bundles)
    // -------------------------------------------------------------------------

    pub fn open_story_letter(&mut self, letter_id: &str) {
        let Some(letter) = journal::find_letter(letter_id) else {
            return;
        };
        if !journal::is_letter_unlocked(&self.save, letter) {
            return;
        }
        if !self.save.journal.read_letters.iter().any(|id| id == letter_id) {
            self.save.journal.read_letters.push(letter_id.to_string());
            self.dirty_save = true;
        }
        self.journal_letter_modal = Some(letter_id.to_string());
    }

    pub fn close_story_letter(&mut self) {
        self.journal_letter_modal = None;
    }

    pub fn claim_story_chapter(&mut self, chapter_id: &str) -> bool {
        let Some(ch) = journal::find_chapter(chapter_id) else {
            return false;
        };
        if !journal::is_chapter_ready_to_claim(self, ch) {
            return false;
        }
        self.save.journal.claimed_chapters.push(ch.id.to_string());
        self.save.coins = self.save.coins.saturating_add(ch.reward_coins);
        if ch.reward_bait_qty > 0 {
            *self
                .save
                .bait_counts
                .entry(ch.reward_bait_id.to_string())
                .or_insert(0) += ch.reward_bait_qty;
        }
        if let Some((mat_id, qty)) = ch.reward_material {
            self.add_material(mat_id, qty);
        }
        if let Some(gear_id) = ch.reward_gear_id {
            if !self.save.unlocked_gear.iter().any(|x| x == gear_id) {
                self.save.unlocked_gear.push(gear_id.to_string());
            }
            self.equip_gear_internal(gear_id);
        }
        if let Some(next_biome) = ch.unlocks_biome {
            let bid = next_biome.id().to_string();
            if !self.save.unlocked_biomes.contains(&bid) {
                self.save.unlocked_biomes.push(bid);
            }
            // Advance selected chapter tab cleanly to the next chapter
            self.journal_selected_chapter = (ch.chapter_num as usize).min(journal::STORY_CHAPTERS.len() - 1);
        }
        // Automatically open the newly unlocked Grandpa Letter as the warm reward moment!
        self.open_story_letter(ch.reward_letter_id);
        self.external_sparkle_timer = 2.6;
        self.push_sfx(SfxEvent::FocusComplete);
        let msg = match (self.locale, ch.unlocks_biome) {
            (Locale::En, Some(nb)) => format!(
                "Chapter {} complete! Unlocked {}!",
                ch.chapter_num,
                nb.def().name(Locale::En)
            ),
            (Locale::Id, Some(nb)) => format!(
                "Bab {} selesai! {} terbuka!",
                ch.chapter_num,
                nb.def().name(Locale::Id)
            ),
            (Locale::En, None) => "Finale Complete! Keeper of Codock Island!".to_string(),
            (Locale::Id, None) => "Cerita Tamat! Penjaga Pulau Codock!".to_string(),
        };
        self.set_toast(msg);
        self.dirty_save = true;
        true
    }

    pub fn is_bundle_unlocked(&self, bundle: &journal::CozyBundleDef) -> bool {
        self.is_biome_unlocked(bundle.biome)
    }

    pub fn is_bundle_slot_donated(&self, bundle_id: &str, slot_idx: usize) -> bool {
        let key = format!("{}:{}", bundle_id, slot_idx);
        self.save
            .journal
            .donated_bundle_slots
            .iter()
            .any(|k| k == &key)
    }

    pub fn bundle_donated_count(&self, bundle_id: &str) -> usize {
        (0..4)
            .filter(|&i| self.is_bundle_slot_donated(bundle_id, i))
            .count()
    }

    pub fn is_bundle_claimed(&self, bundle_id: &str) -> bool {
        self.save
            .journal
            .claimed_bundles
            .iter()
            .any(|id| id == bundle_id)
    }

    /// Returns `(unlocked_available, locked_available, ready_to_donate)` for a bundle slot.
    pub fn bundle_slot_availability(&self, slot: &journal::BundleSlotDef) -> (u32, u32, bool) {
        match slot.kind {
            journal::BundleItemKind::Fish { item_id } => {
                let mut unlocked = 0u32;
                let mut locked = 0u32;
                for b in &self.save.basket {
                    if b.item_id == item_id {
                        if b.locked {
                            locked += 1;
                        } else {
                            unlocked += 1;
                        }
                    }
                }
                (unlocked, locked, unlocked >= 1)
            }
            journal::BundleItemKind::Material { mat_id, qty } => {
                let have = self.material_count(mat_id);
                (have, 0, have >= qty)
            }
        }
    }

    /// Manual item donation from the player's Bag into a Cozy Bundle slot (consumes the item).
    /// Prefers the lowest star-grade & lightest unlocked fish first; never consumes locked trophies!
    pub fn donate_bundle_slot(&mut self, bundle_id: &str, slot_idx: usize) -> bool {
        let Some(bundle) = journal::find_bundle(bundle_id) else {
            return false;
        };
        if !self.is_bundle_unlocked(bundle) || slot_idx >= bundle.slots.len() {
            return false;
        }
        if self.is_bundle_slot_donated(bundle_id, slot_idx) {
            return false;
        }
        let slot = bundle.slots[slot_idx];
        match slot.kind {
            journal::BundleItemKind::Fish { item_id } => {
                let best_idx = self
                    .save
                    .basket
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.item_id == item_id && !b.locked)
                    .min_by_key(|(_, b)| (b.effective_grade(), b.weight_g))
                    .map(|(i, _)| i);
                let Some(remove_idx) = best_idx else {
                    let has_locked = self
                        .save
                        .basket
                        .iter()
                        .any(|b| b.item_id == item_id && b.locked);
                    if has_locked {
                        self.set_toast(match self.locale {
                            Locale::En => "Fish is LOCKED! Unlock in BAG first.",
                            Locale::Id => "Ikan DIKUNCI! Buka kunci di TAS dulu.",
                        });
                    }
                    return false;
                };
                self.save.basket.remove(remove_idx);
                if self.selected_basket_idx >= self.save.basket.len() && !self.save.basket.is_empty()
                {
                    self.selected_basket_idx = self.save.basket.len() - 1;
                }
            }
            journal::BundleItemKind::Material { mat_id, qty } => {
                if self.material_count(mat_id) < qty {
                    return false;
                }
                if let Some(entry) = self.save.materials.get_mut(mat_id) {
                    *entry = entry.saturating_sub(qty);
                    if *entry == 0 {
                        self.save.materials.remove(mat_id);
                    }
                }
            }
        }

        self.save
            .journal
            .donated_bundle_slots
            .push(bundle.slot_key(slot_idx));
        self.push_sfx(SfxEvent::CoinClink);

        // Auto-claim Bundle reward as soon as all 4 slots are donated!
        if self.bundle_donated_count(bundle.id) >= 4 && !self.is_bundle_claimed(bundle.id) {
            self.save.journal.claimed_bundles.push(bundle.id.to_string());
            self.save.coins = self.save.coins.saturating_add(bundle.reward_coins);
            *self
                .save
                .bait_counts
                .entry(bundle.reward_bait_id.to_string())
                .or_insert(0) += bundle.reward_bait_qty;
            if !self.save.unlocked_gear.iter().any(|x| x == bundle.reward_gear_id) {
                self.save
                    .unlocked_gear
                    .push(bundle.reward_gear_id.to_string());
            }
            self.equip_gear_internal(bundle.reward_gear_id);
            self.external_sparkle_timer = 2.4;
            self.push_sfx(SfxEvent::FocusComplete);

            // Check Grand 4-Bundle Perfection reward!
            if self.save.journal.claimed_bundles.len() >= journal::COZY_BUNDLES.len()
                && !self.save.journal.grand_bundle_claimed
            {
                self.save.journal.grand_bundle_claimed = true;
                if !self
                    .save
                    .unlocked_gear
                    .iter()
                    .any(|x| x == journal::GRAND_BUNDLE_REWARD_GEAR)
                {
                    self.save
                        .unlocked_gear
                        .push(journal::GRAND_BUNDLE_REWARD_GEAR.to_string());
                }
                self.equip_gear_internal(journal::GRAND_BUNDLE_REWARD_GEAR);
                self.set_toast(match self.locale {
                    Locale::En => "ALL 4 BUNDLES DONE! Grandpa's Coat unlocked!",
                    Locale::Id => "4 BUNDLE SELESAI! Mantel Warisan Kakek terbuka!",
                });
            } else {
                self.set_toast(match self.locale {
                    Locale::En => format!("Bundle Complete! {}", bundle.reward_label(Locale::En)),
                    Locale::Id => format!("Bundle Selesai! {}", bundle.reward_label(Locale::Id)),
                });
            }
        } else {
            self.set_toast(match self.locale {
                Locale::En => format!("Donated to {}!", bundle.name(Locale::En)),
                Locale::Id => format!("Diserahkan ke {}!", bundle.name(Locale::Id)),
            });
        }
        self.dirty_save = true;
        true
    }

    /// Subtle Stardew-style hint for `BAG -> FISH`: true when an unlocked incomplete Bundle
    /// wants this fish species (player still decides manually whether to lock, donate, or sell!).
    pub fn is_item_needed_by_bundle(&self, item_id: &str) -> bool {
        self.find_bundle_slot_for_fish(item_id).is_some()
    }

    /// Returns `(bundle_idx, slot_idx)` for the first unlocked incomplete Bundle slot wanting `item_id`.
    pub fn find_bundle_slot_for_fish(&self, item_id: &str) -> Option<(usize, usize)> {
        for (bi, b) in journal::COZY_BUNDLES.iter().enumerate() {
            if !self.is_bundle_unlocked(b) {
                continue;
            }
            for (si, s) in b.slots.iter().enumerate() {
                if !self.is_bundle_slot_donated(b.id, si)
                    && matches!(s.kind, journal::BundleItemKind::Fish { item_id: req } if req == item_id)
                {
                    return Some((bi, si));
                }
            }
        }
        None
    }

    pub fn bundles_has_donatable(&self) -> bool {
        journal::COZY_BUNDLES.iter().any(|b| {
            self.is_bundle_unlocked(b)
                && b.slots.iter().enumerate().any(|(i, s)| {
                    !self.is_bundle_slot_donated(b.id, i) && self.bundle_slot_availability(s).2
                })
        })
    }

    pub fn journal_has_notification(&self) -> bool {
        let unread = journal::STORY_LETTERS
            .iter()
            .any(|l| journal::is_letter_unread(&self.save, l));
        let claimable = journal::STORY_CHAPTERS
            .iter()
            .any(|c| journal::is_chapter_ready_to_claim(self, c));
        unread || claimable
    }

    pub fn world_has_notification(&self) -> bool {
        self.journal_has_notification() || self.bundles_has_donatable()
    }

    pub fn discovered_fish_in_biome(&self, biome: BiomeId) -> usize {
        self.cfg
            .fish_for_biome(biome.id())
            .into_iter()
            .filter(|it| {
                self.save
                    .collection
                    .get(&it.id)
                    .map(|e| e.caught_count > 0)
                    .unwrap_or(false)
            })
            .count()
    }

    pub fn total_fish_in_biome(&self, biome: BiomeId) -> usize {
        self.cfg.fish_for_biome(biome.id()).len()
    }

    /// Sail smoothly to another unlocked biome WITHOUT resetting the active Focus/Pomodoro timer.
    pub fn select_world_biome(&mut self, biome: BiomeId) {
        self.world_selected_biome = biome;
        self.world_map_card_open = true;
    }

    pub fn close_world_spot_card(&mut self) {
        self.world_map_card_open = false;
    }

    pub fn target_world_map_pan(&self) -> f32 {
        if !self.world_map_card_open {
            0.0
        } else if matches!(
            self.world_selected_biome,
            BiomeId::MapleVale | BiomeId::FrostpineValley
        ) {
            crate::renderer::world_map::PAN_WHEN_EAST_DRAWER_OPEN
        } else {
            crate::renderer::world_map::PAN_WHEN_DRAWER_OPEN
        }
    }

    pub fn snap_world_map_pan(&mut self) {
        self.world_map_pan_x = self.target_world_map_pan();
    }

    pub fn sail_to_biome(&mut self, biome: BiomeId) -> bool {
        if !self.is_biome_unlocked(biome) {
            return false;
        }
        self.world_selected_biome = biome;
        if self.active_biome() == biome {
            return false;
        }
        self.save.active_biome = biome.id().to_string();
        if self.mp.in_room() && self.mp.is_host() {
            self.mp.room_biome = Some(biome);
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::HostSwitchBiome {
                    biome_id: biome.id().to_string(),
                }));
        }
        self.log_biome_filter = biome;
        self.log_page = 0;
        self.biome_transition_timer = 0.55;
        self.push_sfx(SfxEvent::SailWhoosh);
        let spot_name = biome.def().name(self.locale);
        self.set_toast(match self.locale {
            Locale::En => format!("Sailing to {}!", spot_name),
            Locale::Id => format!("Berlayar ke {}!", spot_name),
        });
        self.save.updated_at = Utc::now().timestamp();
        self.dirty_save = true;
        true
    }

    /// Pluggable unlock handler for future `BiomeAccess::Unlockable` biomes.
    pub fn try_unlock_biome(&mut self, biome: BiomeId) -> bool {
        if self.is_biome_unlocked(biome) {
            return self.sail_to_biome(biome);
        }
        let def = biome.def();
        let discovered = self.discovered_species_count();
        if !def.can_unlock(self.save.boat_level, discovered, self.save.coins) {
            return false;
        }
        let cost = def.unlock_coin_cost();
        self.save.coins = self.save.coins.saturating_sub(cost);
        let id = biome.id().to_string();
        if !self.save.unlocked_biomes.contains(&id) {
            self.save.unlocked_biomes.push(id);
        }
        self.dirty_save = true;
        self.sail_to_biome(biome)
    }

    pub fn set_log_biome_filter(&mut self, biome: BiomeId) {
        self.log_biome_filter = biome;
        self.log_page = 0;
    }

    pub fn log_items_for_filter(&self) -> Vec<&crate::core::config::ItemDef> {
        self.cfg.items_for_biome(self.log_biome_filter.id())
    }

    pub fn log_page_count(&self) -> usize {
        self.log_items_for_filter().len().div_ceil(6).max(1)
    }

    pub fn cycle_log_page(&mut self, delta: i32) {
        let total = self.log_page_count() as i32;
        self.log_page = ((self.log_page as i32 + delta).rem_euclid(total)) as usize;
    }

    pub fn discovered_species_count(&self) -> usize {
        self.cfg
            .items
            .iter()
            .filter(|it| {
                self.save
                    .collection
                    .get(&it.id)
                    .map(|e| e.caught_count > 0)
                    .unwrap_or(false)
            })
            .count()
    }

    #[allow(dead_code)]
    pub fn discovered_fish_species_count(&self) -> usize {
        self.cfg
            .items
            .iter()
            .filter(|it| {
                it.is_fish
                    && self
                        .save
                        .collection
                        .get(&it.id)
                        .map(|e| e.caught_count > 0)
                        .unwrap_or(false)
            })
            .count()
    }

    #[allow(dead_code)]
    pub fn total_fish_species_count(&self) -> usize {
        self.cfg.items.iter().filter(|it| it.is_fish).count()
    }

    #[allow(dead_code)]
    pub fn discovered_in_log_filter(&self) -> usize {
        self.log_items_for_filter()
            .into_iter()
            .filter(|it| {
                self.save
                    .collection
                    .get(&it.id)
                    .map(|e| e.caught_count > 0)
                    .unwrap_or(false)
            })
            .count()
    }

    /// Optional active Quick-Hook click during `Reeling` (`!` bite window).
    pub fn trigger_quick_hook(&mut self) -> bool {
        if let Some(outcome) = self.fishing.try_quick_hook(&self.cfg, &mut self.rng) {
            self.handle_catch(outcome);
            return true;
        }
        false
    }

    /// Optional cozy manual cast when idle/on break (`BreakCoffee`), respecting Meeting Stealth.
    pub fn trigger_manual_cast(&mut self) -> bool {
        if self.meeting_stealth_active {
            return false;
        }
        if self
            .fishing
            .trigger_manual_cast(self.timer.fast_demo, &mut self.rng)
        {
            self.push_sfx(SfxEvent::Cast);
            self.set_toast("Relaxed cast! Click ! to hook");
            return true;
        }
        false
    }

    pub fn handle_catch(&mut self, outcome: CatchOutcome) {
        let is_rare = matches!(outcome.rarity.as_str(), "Rare" | "Mythic");
        if outcome.grade >= 2 {
            self.save.journal.trophy_catches_total =
                self.save.journal.trophy_catches_total.saturating_add(1);
        }
        if is_rare {
            self.save.journal.rare_or_mythic_catches_total = self
                .save
                .journal
                .rare_or_mythic_catches_total
                .saturating_add(1);
        }
        self.push_sfx(SfxEvent::Catch {
            stars: outcome.grade,
            is_rare,
        });
        let eq = self.save.equipped_bait.clone();
        let caught_bait_summary = crate::core::fishing::BaitEffectProfile::from_equipped_id(&eq)
            .map(|p| p.to_network_summary());
        if self.mp.in_room() {
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::ReportCatch {
                    fish_id: outcome.item_id.clone(),
                    weight_g: outcome.weight_g,
                    grade: outcome.grade,
                    bait: caught_bait_summary,
                }));
        }
        if matches!(
            eq.as_str(),
            "bait_worm" | "bait_moss" | "bait_firefly" | "bait_star"
        ) && self.bait_count(&eq) > 0
        {
            let entry = self.save.bait_counts.entry(eq).or_insert(0);
            *entry = entry.saturating_sub(1);
            if *entry == 0 {
                self.save.equipped_bait = "none".to_string();
            }
        }

        if self.save.frog_blessing_catches > 0 {
            self.save.frog_blessing_catches = self.save.frog_blessing_catches.saturating_sub(1);
        }

        let order_done = economy::record_catch_for_daily_orders(
            &mut self.save.daily_orders,
            &outcome,
            &self.cfg,
        );
        if order_done {
            self.external_sparkle_timer = self.external_sparkle_timer.max(1.8);
        }

        let (is_new_species, is_new_record) = {
            let col = self
                .save
                .collection
                .entry(outcome.item_id.clone())
                .or_default();
            let was_new = col.caught_count == 0;
            let was_rec = !was_new && outcome.weight_g > col.max_weight_g;
            col.caught_count = col.caught_count.saturating_add(1);
            if outcome.weight_g > col.max_weight_g {
                col.max_weight_g = outcome.weight_g;
            }
            if outcome.grade > col.best_grade {
                col.best_grade = outcome.grade;
            }
            (was_new, was_rec)
        };
        self.fishing
            .mark_catch_celebration(is_new_species, is_new_record);

        if outcome.perfect_hook {
            self.save.stats.perfect_hooks = self.save.stats.perfect_hooks.saturating_add(1);
            if outcome.bonus_coins > 0 {
                self.save.coins = self.save.coins.saturating_add(outcome.bonus_coins);
            }
            if outcome.bonus_star_bait {
                *self
                    .save
                    .bait_counts
                    .entry("bait_star".to_string())
                    .or_insert(0) += 1;
            }
            self.external_sparkle_timer = 1.8;
        }

        if outcome.item_id == "loot_bottle" {
            let quotes = match self.locale {
                Locale::En => &self.cfg.bottle_quotes_en,
                Locale::Id => &self.cfg.bottle_quotes_id,
            };
            if !quotes.is_empty() {
                let q = quotes[self.rng.usize(0..quotes.len())].clone();
                self.last_bottle_quote = Some(q);
            }
        }

        let stars = match outcome.grade {
            3 => "***",
            2 => "**",
            _ => "*",
        };
        let item_name = self.item_display_name(&outcome.item_id).to_string();
        let sell_est = economy::sell_price_with_grade(
            &outcome.item_id,
            outcome.grade,
            &self.featured_fish_id,
            &self.cfg,
        );
        // Phase 4B: Passive bonus crafting material drop (never replaces the fish!)
        let weather_now = self.effective_weather();
        let tod_now = self.current_time_of_day();
        let mat_drop = crafting::roll_catch_material_drop(
            weather_now,
            tod_now,
            outcome.grade,
            &outcome.rarity,
            self.is_frenzy_active(),
            &mut self.rng,
        );
        let mat_qty_gained = mat_drop.map(|(_, q)| q).unwrap_or(0);
        let mat_suffix = if let Some((mat_id, qty)) = mat_drop {
            self.add_material(mat_id, qty);
            let mname = crafting::find_material(mat_id)
                .map(|m| m.name(self.locale))
                .unwrap_or(mat_id);
            format!(" +{} {}", qty, mname)
        } else {
            String::new()
        };

        let mut catch_coins_gained = if outcome.perfect_hook {
            outcome.bonus_coins
        } else {
            0
        };
        let cap = self.basket_capacity();
        if self.save.basket.len() < cap {
            self.save.basket.push(BasketItem {
                item_id: outcome.item_id.clone(),
                weight_g: outcome.weight_g,
                grade: outcome.grade.clamp(1, 3),
                locked: false,
            });
            let notch_title = if outcome.rarity == "Bonus" {
                item_name.clone()
            } else {
                format!("{} {}", item_name, stars)
            };
            let notch_sub = if outcome.perfect_hook {
                format!("HOOK! +{}C ({}g)", outcome.bonus_coins, outcome.weight_g)
            } else if is_new_species {
                format!("NEW! ~{}C {}g", sell_est, outcome.weight_g)
            } else if is_new_record {
                format!("REC! ~{}C {}g", sell_est, outcome.weight_g)
            } else if order_done {
                format!("ORDER READY! ~{}C", sell_est)
            } else {
                format!("~{}C  {}g", sell_est, outcome.weight_g)
            };
            self.dock.show_catch_toast(
                outcome.sprite_id.clone(),
                notch_title,
                notch_sub,
                outcome.rarity.clone(),
                outcome.grade,
                outcome.perfect_hook,
            );

            let toast = if outcome.perfect_hook {
                if outcome.bonus_star_bait {
                    format!("HOOK! {} {} +{}C +1*", item_name, stars, outcome.bonus_coins)
                } else {
                    format!(
                        "HOOK! {} {} +{}C{}",
                        item_name, stars, outcome.bonus_coins, mat_suffix
                    )
                }
            } else if order_done {
                format!("ORDER READY! {} {}", item_name, stars)
            } else if is_new_species {
                format!("NEW! {} {} ({}g)", item_name, stars, outcome.weight_g)
            } else if is_new_record {
                format!("REC! {} {} ({}g)", item_name, stars, outcome.weight_g)
            } else if !mat_suffix.is_empty() {
                format!("{} {}{}", item_name, stars, mat_suffix)
            } else {
                format!("{} {} ({}g)", item_name, stars, outcome.weight_g)
            };
            self.set_toast(toast);
        } else {
            let coins = economy::overflow_auto_sell_price_with_grade(
                &outcome.item_id,
                outcome.grade,
                &self.cfg,
            );
            self.save.coins = self.save.coins.saturating_add(coins);
            catch_coins_gained = catch_coins_gained.saturating_add(coins);
            self.dock.show_catch_toast(
                outcome.sprite_id.clone(),
                format!("{} {}", item_name, stars),
                format!("SOLD +{}C (FULL)", coins),
                outcome.rarity.clone(),
                outcome.grade,
                outcome.perfect_hook,
            );
            self.set_toast(format!("Basket full! Auto-sold +{}C{}", coins, mat_suffix));
        }

        if self.timer.phase == TimerPhase::Focus {
            self.session_tracker.record_catch(
                &outcome.sprite_id,
                &item_name,
                outcome.grade.clamp(1, 3),
                outcome.weight_g,
                is_new_species,
                catch_coins_gained,
                mat_qty_gained,
            );
        }
        self.dirty_save = true;
    }

    pub fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.5);
        self.anim_time += dt;

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
            if self.toast_timer <= 0.0 {
                self.toast_text = None;
            }
        }
        if self.external_sparkle_timer > 0.0 {
            self.external_sparkle_timer = (self.external_sparkle_timer - dt).max(0.0);
        }
        if self.biome_transition_timer > 0.0 {
            self.biome_transition_timer = (self.biome_transition_timer - dt).max(0.0);
        }
        if self.maple_deer_react_timer > 0.0 {
            self.maple_deer_react_timer = (self.maple_deer_react_timer - dt).max(0.0);
        }
        if self.maple_deer_cooldown > 0.0 {
            self.maple_deer_cooldown = (self.maple_deer_cooldown - dt).max(0.0);
        }
        if self.maple_fox_react_timer > 0.0 {
            self.maple_fox_react_timer = (self.maple_fox_react_timer - dt).max(0.0);
        }
        if self.maple_fox_cooldown > 0.0 {
            self.maple_fox_cooldown = (self.maple_fox_cooldown - dt).max(0.0);
        }
        if self.frost_capybara_react_timer > 0.0 {
            self.frost_capybara_react_timer = (self.frost_capybara_react_timer - dt).max(0.0);
        }
        if self.frost_capybara_cooldown > 0.0 {
            self.frost_capybara_cooldown = (self.frost_capybara_cooldown - dt).max(0.0);
        }
        if self.frost_bird_react_timer > 0.0 {
            self.frost_bird_react_timer = (self.frost_bird_react_timer - dt).max(0.0);
        }
        if self.frost_bird_cooldown > 0.0 {
            self.frost_bird_cooldown = (self.frost_bird_cooldown - dt).max(0.0);
        }

        // Smooth camera pan easing for the Global Archipelago World Map
        let pan_target = self.target_world_map_pan();
        let pan_diff = pan_target - self.world_map_pan_x;
        if pan_diff.abs() < 0.25 {
            self.world_map_pan_x = pan_target;
        } else {
            self.world_map_pan_x += pan_diff * (1.0 - (-12.0 * dt as f32).exp());
        }

        // Refresh daily market & daily orders if midnight crossed
        let now = Local::now();
        let today = now.format("%Y-%m-%d").to_string();
        if today != self.today_date {
            self.today_date = today.clone();
            let unlocked = self.unlocked_biome_ids();
            self.featured_fish_id =
                economy::daily_featured_fish_id_for_biomes(&self.today_date, &unlocked, &self.cfg);
            if self.save.daily_orders_date != today {
                self.save.daily_orders_date = today;
                self.save.daily_orders = economy::generate_daily_orders_for_biomes(
                    &self.today_date,
                    &unlocked,
                    &self.cfg,
                );
                self.dirty_save = true;
            }
        }

        // Auto-cycle dynamic river weather (~5 min normal, ~28s fast-demo)
        self.weather_timer -= dt;
        if self.weather_timer <= 0.0 {
            self.auto_weather = self.auto_weather.next_auto(&mut self.rng);
            self.weather_timer = if self.timer.fast_demo {
                26.0 + self.rng.f64() * 8.0
            } else {
                270.0 + self.rng.f64() * 90.0
            };
        }

        // Evaluate Calendar -> Gameplay hooks every 5 seconds
        self.cal_hook_accum += dt;
        if self.cal_hook_accum >= 5.0 {
            self.cal_hook_accum = 0.0;
            self.evaluate_calendar_hooks();
        }

        // Tick Focus Timer
        let events = self.timer.tick(dt, &self.cfg);
        for ev in events {
            match ev {
                TimerEvent::FocusMinuteTicked => {
                    self.save.stats.total_focus_minutes =
                        self.save.stats.total_focus_minutes.saturating_add(1);
                    let today = self.today_date.clone();
                    self.record_focus_minute_for_day(&today, 1);
                    self.dirty_save = true;
                }
                TimerEvent::FocusSessionCompleted {
                    bonus_coins,
                    completed_minutes,
                    linked_event_id,
                } => {
                    self.save.coins = self.save.coins.saturating_add(bonus_coins);
                    self.save.stats.completed_sessions =
                        self.save.stats.completed_sessions.saturating_add(1);
                    let log_goal = self.save.focus_goal.trim().to_string();
                    self.save.recent_focus_sessions.push(FocusSessionLog {
                        date: self.today_date.clone(),
                        minutes: completed_minutes,
                        goal: log_goal,
                    });
                    if self.save.recent_focus_sessions.len() > 20 {
                        let excess = self.save.recent_focus_sessions.len() - 20;
                        self.save.recent_focus_sessions.drain(0..excess);
                    }
                    *self
                        .save
                        .focus_stamps
                        .entry(self.today_date.clone())
                        .or_insert(0) += 1;
                    // Ensure at least completed_minutes are reflected even in --fast-demo runs
                    let cur_today = self
                        .save
                        .daily_focus_minutes
                        .get(&self.today_date)
                        .copied()
                        .unwrap_or(0);
                    if cur_today == 0 && completed_minutes > 0 {
                        let today = self.today_date.clone();
                        self.record_focus_minute_for_day(&today, completed_minutes);
                    } else {
                        let cur_streak = self.current_focus_streak();
                        if cur_streak > self.save.stats.best_focus_streak {
                            self.save.stats.best_focus_streak = cur_streak;
                        }
                    }
                    // Si Kodock joyful victory jumps on the Bottom Taskbar Promenade!
                    let pw = self.dock.promenade_logical_w;
                    self.dock.taskbar_frog.trigger_celebration(pw);

                    // Guaranteed passive bonus crafting material drop on Focus completion!
                    let (fmat_id, fmat_qty) = crafting::roll_focus_material_drop(&mut self.rng);
                    self.add_material(fmat_id, fmat_qty);
                    let fmat_name = crafting::find_material(fmat_id)
                        .map(|m| m.name(self.locale))
                        .unwrap_or(fmat_id);

                    let mut cal_extra_coins = 0u32;
                    // Calendar-linked Focus Block bonus: Almanac Stamp + +1 Star Bait + +15C (once per event)
                    if let Some(ev_id) = linked_event_id {
                        if !self.save.rewarded_focus_events.contains(&ev_id) {
                            self.save.rewarded_focus_events.push(ev_id);
                            *self
                                .save
                                .bait_counts
                                .entry("bait_star".to_string())
                                .or_insert(0) += 1;
                            self.save.coins = self.save.coins.saturating_add(15);
                            cal_extra_coins = 15;
                            self.external_sparkle_timer = 2.6;
                            self.set_toast(format!(
                                "Focus Block! +1* +15C +{} {}",
                                fmat_qty, fmat_name
                            ));
                        } else {
                            self.set_toast(format!(
                                "Focus done! +{}C +{} {}",
                                bonus_coins, fmat_qty, fmat_name
                            ));
                        }
                    } else {
                        self.set_toast(format!(
                            "Focus done! +{}C +{} {}",
                            bonus_coins, fmat_qty, fmat_name
                        ));
                    }

                    // Build cozy Break Session Haul summary card (pure recap — zero extra bonus!)
                    let total_session_coins = self
                        .session_tracker
                        .coins_earned
                        .saturating_add(bonus_coins)
                        .saturating_add(cal_extra_coins);
                    let total_session_mats = self
                        .session_tracker
                        .materials_dropped
                        .saturating_add(fmat_qty);
                    let haul = SessionHaulSummary {
                        focus_minutes: completed_minutes,
                        fish_caught: self.session_tracker.fish_caught,
                        new_species: self.session_tracker.new_species,
                        coins_earned: total_session_coins,
                        materials_dropped: total_session_mats,
                        best_sprite_id: self.session_tracker.best_sprite_id.clone(),
                        best_fish_name: self.session_tracker.best_fish_name.clone(),
                        best_grade: self.session_tracker.best_grade,
                        best_weight_g: self.session_tracker.best_weight_g,
                        dismissed: false,
                    };
                    let s = crate::core::i18n::strings(self.locale);
                    let notch_title = format!("{}m {}", haul.focus_minutes, s.haul_title_suffix);
                    let notch_sub = if haul.new_species > 0 {
                        format!(
                            "{} {}, {} {}, +{}C",
                            haul.fish_caught,
                            s.haul_fish_lbl,
                            haul.new_species,
                            s.haul_new_short,
                            haul.coins_earned
                        )
                    } else {
                        format!(
                            "{} {}, +{}C",
                            haul.fish_caught, s.haul_fish_lbl, haul.coins_earned
                        )
                    };
                    self.dock.show_catch_toast(
                        haul.best_sprite_id
                            .clone()
                            .unwrap_or_else(|| "decor_coffee".to_string()),
                        notch_title,
                        notch_sub,
                        "Rare".to_string(),
                        haul.best_grade.max(2),
                        false,
                    );
                    self.session_haul = Some(haul);
                    self.session_tracker.reset();

                    self.push_sfx(SfxEvent::FocusComplete);
                    self.save.updated_at = Utc::now().timestamp();
                    self.dirty_save = true;
                }
                TimerEvent::BreakCompleted => {
                    self.session_haul = None;
                    self.push_sfx(SfxEvent::BreakComplete);
                    self.set_toast("Break done! Ready to focus");
                }
            }
        }

        // Tick River Frenzy micro-event (triggers during active focus; 100% stress-free!)
        let active_fishing = self.timer.is_actively_focusing() && !self.meeting_stealth_active;
        if self.frenzy_timer > 0.0 {
            self.frenzy_timer = (self.frenzy_timer - dt).max(0.0);
            if self.frenzy_timer <= 0.0 {
                self.frenzy_cooldown = if self.timer.fast_demo {
                    24.0 + self.rng.f64() * 12.0
                } else {
                    220.0 + self.rng.f64() * 110.0
                };
            }
        } else if active_fishing {
            self.frenzy_cooldown -= dt;
            if self.frenzy_cooldown <= 0.0 {
                self.frenzy_timer = if self.timer.fast_demo { 20.0 } else { 35.0 };
                self.external_sparkle_timer = 1.6;
                self.push_sfx(SfxEvent::FrenzyStart);
                self.set_toast("RIVER FRENZY! 1.5x Spd +15% Luck");
            }
        }

        // Tick Auto-Fishing (Meeting Stealth pauses active fishing -> cozy BreakCoffee!)
        let rod = self.cfg.rod_for_level(self.save.rod_level).clone();
        let boat = self.cfg.boat_for_level(self.save.boat_level).clone();
        let weather = self.effective_weather();
        let frenzy_speed = if self.is_frenzy_active() { 1.50 } else { 1.0 };
        let rain_charm_speed = if self.save.equipped_charm == "charm_raindrop"
            && matches!(weather, WeatherKind::CozyRain | WeatherKind::Misty)
        {
            1.15
        } else {
            1.0
        };
        let total_speed_mult = rod.speed_multiplier
            * boat.speed_multiplier
            * weather.speed_multiplier()
            * frenzy_speed
            * rain_charm_speed;

        let worm_avail =
            self.save.equipped_bait == "bait_worm" && self.bait_count("bait_worm") > 0;
        let moss_avail =
            self.save.equipped_bait == "bait_moss" && self.bait_count("bait_moss") > 0;
        let firefly_avail =
            self.save.equipped_bait == "bait_firefly" && self.bait_count("bait_firefly") > 0;
        let star_avail =
            self.save.equipped_bait == "bait_star" && self.bait_count("bait_star") > 0;

        let bait_speed_red = if moss_avail {
            self.cfg.bait_moss_speed_reduction
        } else if worm_avail {
            self.cfg.bait_worm_speed_reduction
        } else {
            0.0
        };
        let lure_charm_weight = if self.save.equipped_charm == "charm_golden_lure" {
            0.10
        } else {
            0.0
        };
        let weight_bonus = boat.weight_bonus
            + lure_charm_weight
            + if moss_avail {
                self.cfg.bait_moss_weight_bonus
            } else {
                0.0
            };
        let base_luck_total = self.total_base_luck();
        let tod = TimeOfDay::from_setting(&self.save.settings.time_mode, now.hour());

        let active_biome_id = self.active_biome().id();
        let was_casting = matches!(self.fishing.phase, FishingPhase::Casting);
        let was_reeling = matches!(self.fishing.phase, FishingPhase::Reeling);
        let outcome = self.fishing.tick(
            dt,
            active_fishing,
            &self.cfg,
            active_biome_id,
            tod,
            weather,
            total_speed_mult,
            base_luck_total,
            weight_bonus,
            bait_speed_red,
            star_avail,
            firefly_avail,
            self.timer.fast_demo,
            &mut self.rng,
        );
        if !was_casting && matches!(self.fishing.phase, FishingPhase::Casting) {
            self.push_sfx(SfxEvent::Cast);
        } else if !was_reeling && matches!(self.fishing.phase, FishingPhase::Reeling) {
            self.push_sfx(SfxEvent::Bite);
        }
        if let Some(caught) = outcome {
            self.handle_catch(caught);
        }

        // Tick chance-based ambient river wildlife (jumping fish + mascot frog "Si Kodock")
        let frog_bell = self.save.equipped_charm == "charm_frog_bell";
        self.wildlife.tick(
            dt,
            self.timer.fast_demo,
            self.is_frenzy_active(),
            frog_bell,
            &mut self.rng,
        );

        // Tick Magnetic Multi-Edge Notch & Dock animations (incl. Full-Taskbar Frog AI)
        let is_night = self.current_time_of_day() == TimeOfDay::Night;
        self.dock.tick(
            dt,
            self.save.settings.dock_edge,
            self.save.settings.notch_auto_hide,
            self.ui_mode,
            self.hovered,
            self.fishing.is_biting(),
            self.meeting_stealth_active,
            is_night,
            self.timer.fast_demo,
            &mut self.rng,
        );

        // Tick 150ms hover tooltip timer for main Peek toolbar buttons
        if self.hovered && !self.dock.dragging && self.hovered_action.is_some() {
            self.hovered_action_timer = (self.hovered_action_timer + dt).min(10.0);
        } else {
            self.hovered_action = None;
            self.hovered_action_rect = None;
            self.hovered_action_timer = 0.0;
        }

        // Tick Cozy Room Multiplayer timers & broadcast deduplicated pose deltas
        self.mp.tick(dt);
        self.sync_mp_pose_if_changed();
    }

    // -------------------------------------------------------------------------
    // Feature 27: Cozy Room Multiplayer (Phase M1 — Modul A)
    // -------------------------------------------------------------------------

    pub fn local_guest_appearance(&self) -> GuestAppearanceDto {
        GuestAppearanceDto::from_angler(
            &self.angler_appearance(),
            self.save.rod_level,
            self.save.boat_level,
            &self.save.equipped_bobber,
        )
    }

    pub fn local_fishing_phase_str(&self) -> &'static str {
        match &self.fishing.phase {
            FishingPhase::BreakCoffee => "BreakCoffee",
            FishingPhase::Casting => "Casting",
            FishingPhase::Waiting => "Waiting",
            FishingPhase::Reeling => "Reeling",
            FishingPhase::Caught { .. } => "Caught",
        }
    }

    pub fn should_hide_mp_guests(&self) -> bool {
        if self.meeting_stealth_active {
            return true;
        }
        if self.save.settings.mp_hide_guests_deep_work
            && self.timer.mode == TimerMode::DeepWork
            && self.timer.phase == TimerPhase::Focus
            && self.timer.running
        {
            return true;
        }
        false
    }

    pub fn mp_connect(&mut self) {
        let nick = sanitize_line(&self.mp.nick_input, 16);
        let nick = if nick.is_empty() {
            "Angler".to_string()
        } else {
            nick
        };
        let url = sanitize_line(&self.mp.server_url_input, 128);
        if !url.starts_with("ws://") && !url.starts_with("wss://") {
            self.mp.last_status_note = Some(match self.locale {
                Locale::En => "URL must start with ws:// or wss://".to_string(),
                Locale::Id => "URL harus diawali ws:// atau wss://".to_string(),
            });
            return;
        }
        self.save.settings.mp_nickname = nick.clone();
        self.save.settings.mp_server_url = url.clone();
        self.mp.nick_input = nick.clone();
        self.mp.server_url_input = url.clone();
        self.dirty_save = true;

        let (base_id, auth_provider) = if let Some(acc) = &self.sync_ui.account {
            if !acc.email.is_empty() {
                (format!("g_{}", acc.email), "google".to_string())
            } else {
                (self.save.settings.mp_guest_id.clone(), "guest".to_string())
            }
        } else {
            (self.save.settings.mp_guest_id.clone(), "guest".to_string())
        };
        // Unique per-instance suffix so 2+ Codock windows on the same PC (sharing save.json)
        // never collide on `player_id` and always render side-by-side as distinct anglers!
        let inst_tag = format!("{:04x}", (std::process::id() ^ self.rng.u32(..)) & 0xFFFF);
        let player_id = format!("{base_id}#{inst_tag}");
        self.mp.local_player_id = player_id.clone();
        self.mp.status = ConnectionStatus::Connecting;
        self.mp.last_status_note = Some(match self.locale {
            Locale::En => "Connecting...".to_string(),
            Locale::Id => "Menghubungkan...".to_string(),
        });
        let hello = ClientMsg::Hello {
            protocol: PROTOCOL_VERSION,
            player_id,
            nickname: nick,
            auth_provider,
            appearance: self.local_guest_appearance(),
            client_version: crate::updater::CURRENT_VERSION.to_string(),
        };
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Connect { url, hello });
    }

    pub fn mp_disconnect(&mut self) {
        self.mp.clear_room();
        self.mp.status = ConnectionStatus::Offline;
        self.mp.session_id = None;
        self.mp.public_rooms.clear();
        self.mp.last_status_note = Some(match self.locale {
            Locale::En => "Offline (ephemeral room cleared)".to_string(),
            Locale::Id => "Offline (chat sementara dihapus)".to_string(),
        });
        self.mp.pending_actions.push(OutgoingNetAction::Disconnect);
    }

    pub fn mp_create_room(&mut self, is_public: bool) {
        if self.mp.status != ConnectionStatus::Connected {
            self.mp.pending_room_intent = Some(PendingRoomIntent::CreateRoom(is_public));
            if self.mp.status == ConnectionStatus::Offline {
                self.mp_connect();
            }
            return;
        }
        let biome_id = self.home_biome().id().to_string();
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Send(ClientMsg::CreateRoom {
                biome_id,
                is_public,
                max_members: 8,
            }));
    }

    pub fn mp_join_room(&mut self, raw_code: &str) {
        let code: String = raw_code
            .trim()
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(6)
            .collect();
        if code.len() < 4 {
            self.mp.last_status_note = Some(match self.locale {
                Locale::En => "Enter a 6-char room code!".to_string(),
                Locale::Id => "Masukkan 6 karakter kode room!".to_string(),
            });
            return;
        }
        if self.mp.status != ConnectionStatus::Connected {
            self.mp.pending_room_intent = Some(PendingRoomIntent::JoinRoom(code));
            if self.mp.status == ConnectionStatus::Offline {
                self.mp_connect();
            }
            return;
        }
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Send(ClientMsg::JoinRoom {
                room_code: code,
            }));
    }

    pub fn mp_leave_room(&mut self) {
        if self.mp.in_room() {
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::LeaveRoom));
            self.mp.clear_room();
            self.mp.last_status_note = Some(match self.locale {
                Locale::En => "Left room (ephemeral chat cleared)".to_string(),
                Locale::Id => "Keluar room (chat sementara dihapus)".to_string(),
            });
        }
    }

    pub fn mp_refresh_public_rooms(&mut self) {
        if self.mp.status == ConnectionStatus::Connected {
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::ListPublicRooms));
        } else if self.mp.status == ConnectionStatus::Offline {
            self.mp_connect();
        }
    }

    pub fn mp_send_emote(&mut self, emote_id: &str) {
        if !self.mp.in_room() {
            return;
        }
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Send(ClientMsg::SendEmote {
                emote_id: emote_id.to_string(),
            }));
    }

    pub fn mp_send_quick_phrase(&mut self, phrase_id: &str) {
        if !self.mp.in_room() {
            return;
        }
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Send(ClientMsg::SendQuickPhrase {
                phrase_id: phrase_id.to_string(),
            }));
    }

    pub fn mp_send_chat(&mut self, raw: &str) {
        if !self.mp.in_room() {
            return;
        }
        let text = sanitize_line(raw, MAX_CHAT_CHARS);
        if text.is_empty() {
            return;
        }
        self.mp
            .pending_actions
            .push(OutgoingNetAction::Send(ClientMsg::SendChat { text }));
        self.mp.chat_input.clear();
    }

    pub fn mp_host_toggle_lock(&mut self) {
        if self.mp.in_room() && self.mp.is_host() {
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::HostToggleLock));
        }
    }

    pub fn mp_host_kick(&mut self, target_player_id: &str) {
        if self.mp.in_room() && self.mp.is_host() && target_player_id != self.mp.local_player_id {
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::HostKick {
                    target_player_id: target_player_id.to_string(),
                }));
        }
    }

    pub fn apply_net_event(&mut self, ev: NetEvent) {
        match ev {
            NetEvent::Connecting => {
                self.mp.status = ConnectionStatus::Connecting;
            }
            NetEvent::Connected => {
                self.mp.status = ConnectionStatus::Connected;
            }
            NetEvent::Reconnecting { attempt, reason } => {
                self.mp.status = ConnectionStatus::Reconnecting;
                self.mp.clear_room();
                self.mp.last_status_note = Some(format!("Reconnecting (#{attempt}): {reason}"));
            }
            NetEvent::Disconnected { reason } => {
                self.mp.status = ConnectionStatus::Offline;
                self.mp.clear_room();
                self.mp.last_status_note = Some(reason);
            }
            NetEvent::Message(srv) => {
                let is_welcome = matches!(srv, crate::net::protocol::ServerMsg::Welcome { .. });
                let sfx_hint =
                    self.mp
                        .apply_server_msg(srv, self.locale, self.save.settings.mp_mute_chat);
                if is_welcome {
                    if let Some(intent) = self.mp.pending_room_intent.take() {
                        match intent {
                            PendingRoomIntent::CreateRoom(is_public) => {
                                self.mp_create_room(is_public);
                            }
                            PendingRoomIntent::JoinRoom(code) => {
                                self.mp_join_room(&code);
                            }
                        }
                    }
                }
                if !self.save.settings.mp_mute_guest_sfx && !self.meeting_stealth_active {
                    match sfx_hint {
                        Some("join") | Some("emote") | Some("chat") => {
                            self.push_sfx(SfxEvent::CoinClink);
                        }
                        Some("biome") => {
                            self.biome_transition_timer = 0.55;
                            self.push_sfx(SfxEvent::SailWhoosh);
                        }
                        Some("guest_catch") => {
                            self.push_sfx(SfxEvent::Bite);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn sync_mp_pose_if_changed(&mut self) {
        if !self.mp.in_room() || self.mp.status != ConnectionStatus::Connected {
            return;
        }
        let phase = self.local_fishing_phase_str();
        let is_focusing = self.timer.phase == TimerPhase::Focus && self.timer.running;
        let goal = if self.save.focus_goal.trim().is_empty() {
            None
        } else {
            Some(sanitize_line(&self.save.focus_goal, 32))
        };
        let app = self.local_guest_appearance();
        let key = format!(
            "{phase}|{is_focusing}|{:?}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            goal,
            app.skin,
            app.hair,
            app.hat,
            app.shirt,
            app.outer,
            app.scarf,
            app.pants,
            app.boots,
            app.rod_level,
            app.boat_level,
            app.bobber
        );
        if key != self.mp.last_sent_pose_key {
            self.mp.last_sent_pose_key = key;
            self.mp
                .pending_actions
                .push(OutgoingNetAction::Send(ClientMsg::UpdatePose {
                    fishing_phase: phase.to_string(),
                    is_focusing,
                    public_goal: goal,
                    appearance: Some(app),
                }));
        }
    }

    pub fn set_hovered_hit(&mut self, hit: Option<(crate::renderer::ui::UiAction, i32, i32, i32, i32)>) {
        match hit {
            Some((action, x, y, w, h)) => {
                if self.hovered_action.as_ref() != Some(&action) {
                    self.hovered_action = Some(action);
                    self.hovered_action_timer = 0.0;
                }
                self.hovered_action_rect = Some((x, y, w, h));
            }
            None => {
                self.hovered_action = None;
                self.hovered_action_rect = None;
                self.hovered_action_timer = 0.0;
            }
        }
    }

    pub fn needs_tooltip_timer(&self) -> bool {
        self.hovered && self.hovered_action.is_some() && self.hovered_action_timer < 0.18
    }
}

/// Map any hex calendar color into a harmonious `Cozy Riverbank 24` accent swatch.
pub fn map_hex_to_cozy_accent(hex: &str) -> [u8; 4] {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return crate::sync::profile::quantize_to_cozy_palette(r, g, b);
        }
    }
    palette::SAGE_LEAF
}
