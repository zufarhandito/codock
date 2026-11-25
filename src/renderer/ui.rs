use crate::assets::AssetBank;
use crate::core::economy;
use crate::core::i18n;
use crate::core::state::{ActiveTab, FocusSubView, GameState, UiMode};
use crate::core::timer::TimerMode;
use crate::renderer::account_ui;
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::scene::{self, MIN_H, MIN_W};
use crate::renderer::Framebuffer;
use crate::sync::SyncCommand;

pub const EXP_W: u32 = 360;
pub const EXP_H: u32 = 240;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncSettingKind {
    Calendar,
    Tasks,
    AutoFocus,
    CloudSave,
    MeetingStealth,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    ToggleFocus,
    ResetFocus,
    ToggleExpand,
    SelectTab(ActiveTab),
    SetTimerMode(TimerMode),
    SetFocusSubView(FocusSubView),
    CycleTaskList(i32),
    FocusTaskInput,
    AddTask,
    ToggleTask(usize),
    DeleteTask(usize),
    ToggleGoogleTask(String),
    DeleteGoogleTask(String),
    ScrollTasks(i32),
    ScrollAgenda(i32),
    OpenMeetLink(String),
    StartEventFocus(String),
    OpenAlmanac,
    QuickNewEvent,
    SelectBasket(usize),
    ScrollBasket(i32),
    SellOne,
    SellAll,
    BuyWorm,
    BuyStar,
    EquipBait(String),
    BuyRod,
    BuyBasket,
    SetScale(u32),
    CycleTimeMode,
    ToggleAlwaysOnTop,
    ConnectGoogle,
    DisconnectGoogle,
    SyncNow,
    ToggleMockOffline,
    ToggleSyncSetting(SyncSettingKind),
    ToggleAvatarMascot,
    QuickHook,
    ManualCast,
    CycleLogPage(i32),
}

#[derive(Debug, Clone)]
pub struct HitRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: UiAction,
}

impl HitRect {
    pub fn new(x: i32, y: i32, w: i32, h: i32, action: UiAction) -> Self {
        Self { x, y, w, h, action }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub fn render_app(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    hits.clear();
    match state.ui_mode {
        UiMode::Minimized => {
            fb.resize_if_needed(MIN_W, MIN_H);
            fb.clear();
            scene::render_diorama(fb, assets, state, 0, 0, hits, true);
        }
        UiMode::Expanded => {
            fb.resize_if_needed(EXP_W, EXP_H);
            fb.clear();
            render_expanded(fb, assets, state, hits);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_button(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    bg: [u8; 4],
    fg: [u8; 4],
    hits: &mut Vec<HitRect>,
    action: UiAction,
) {
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);
    let tw = font::measure_text(label);
    let tx = x + ((w - tw) / 2).max(2);
    let ty = y + ((h - font::GLYPH_H) / 2).max(1);
    font::draw_text_clipped(fb, tx, ty, w - 4, label, fg);
    hits.push(HitRect::new(x, y, w, h, action));
}

fn render_expanded(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let panel = assets.get("ui_panel_9slice");
    let icons = assets.get("ui_icons");
    let s = i18n::strings(state.locale);

    // 1. Top Main Wooden Panel (360 x 150)
    fb.blit_9slice(panel, 0, 0, 360, 150);

    // Header separator strip
    fb.fill_rect(6, 24, 348, 1, palette::CEDAR_BASE);

    // 4 Tabs in Header: Focus, Market, Log, Profile (with live Sync LED dot)
    let icon_tabs = [
        (ActiveTab::FocusTasks, 6usize, s.tab_focus, 8, 56),
        (ActiveTab::BasketMarket, 4usize, s.tab_market, 66, 58),
        (ActiveTab::LogSettings, 7usize, s.tab_log, 126, 46),
    ];
    for (tab, icon_idx, label, tx, tw) in icon_tabs {
        let active = state.active_tab == tab;
        let bg = if active {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        };
        let fg = if active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        fb.fill_rect(tx, 7, tw, 15, bg);
        fb.stroke_rect(tx, 7, tw, 15, palette::INK_PLUM);
        fb.blit_sprite(icons, icon_idx, tx + 2, 8, None);
        font::draw_text_clipped(fb, tx + 16, 11, tw - 18, label, fg);
        hits.push(HitRect::new(tx, 7, tw, 15, UiAction::SelectTab(tab)));
    }

    // 4th Tab: [USER/AKUN] with crisp Sync LED indicator
    {
        let tx = 174;
        let tw = 56;
        let active = state.active_tab == ActiveTab::Profile;
        let bg = if active {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        };
        let fg = if active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        fb.fill_rect(tx, 7, tw, 15, bg);
        fb.stroke_rect(tx, 7, tw, 15, palette::INK_PLUM);
        let led = account_ui::sync_status_led_color(&state.sync_ui.status);
        fb.fill_rect(tx + 5, 11, 6, 6, led);
        fb.stroke_rect(tx + 5, 11, 6, 6, palette::INK_PLUM);
        font::draw_text_clipped(fb, tx + 15, 11, tw - 18, s.tab_profile, fg);
        hits.push(HitRect::new(
            tx,
            7,
            tw,
            15,
            UiAction::SelectTab(ActiveTab::Profile),
        ));
    }

    // Coin counter badge in header
    fb.blit_sprite(icons, 5, 240, 8, None);
    let coins_str = format!("{}", state.save.coins);
    font::draw_text_clipped(fb, 254, 11, 78, &coins_str, palette::BARK_DARK);

    // [Minimize] button top-right
    fb.fill_rect(336, 7, 16, 15, palette::TERRACOTTA);
    fb.stroke_rect(336, 7, 16, 15, palette::INK_PLUM);
    fb.blit_sprite(icons, 3, 338, 8, None);
    hits.push(HitRect::new(336, 7, 16, 15, UiAction::ToggleExpand));

    // Active Tab Body (x=8..352, y=28..143)
    match state.active_tab {
        ActiveTab::FocusTasks => render_tab_focus(fb, state, hits),
        ActiveTab::BasketMarket => render_tab_market(fb, assets, state, hits),
        ActiveTab::LogSettings => render_tab_log(fb, assets, state, hits),
        ActiveTab::Profile => account_ui::render_tab_profile(fb, assets, state, hits),
    }

    // 2. Bottom-Left Companion Wooden Status Card (180 x 90 at (0, 150))
    fb.blit_9slice(panel, 0, 150, 180, 90);
    render_companion_card(fb, assets, state, hits);

    // 3. Bottom-Right Live Floating Diorama (180 x 90 at (180, 150) — zero jump on minimize!)
    scene::render_diorama(fb, assets, state, 180, 150, hits, false);
}

fn render_tab_focus(fb: &mut Framebuffer, state: &GameState, hits: &mut Vec<HitRect>) {
    let s = i18n::strings(state.locale);

    // Row 1: Timer Modes + Controls (y=29..44)
    let modes = [
        (TimerMode::Pomodoro, s.mode_pomo, 10),
        (TimerMode::DeepWork, s.mode_deep, 54),
        (TimerMode::Stopwatch, s.mode_sw, 102),
    ];
    for (mode, lbl, mx) in modes {
        let active = state.timer.mode == mode;
        let bg = if active {
            palette::DENIM_COZY
        } else {
            palette::PARCHMENT_MID
        };
        let fg = if active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        draw_button(
            fb,
            mx,
            29,
            42,
            15,
            lbl,
            bg,
            fg,
            hits,
            UiAction::SetTimerMode(mode),
        );
    }

    let start_lbl = if state.timer.running { s.pause } else { s.start };
    let start_bg = if state.timer.running {
        palette::AMBER_GOLD
    } else {
        palette::SAGE_LEAF
    };
    draw_button(
        fb,
        160,
        29,
        54,
        15,
        start_lbl,
        start_bg,
        palette::INK_PLUM,
        hits,
        UiAction::ToggleFocus,
    );
    draw_button(
        fb,
        218,
        29,
        46,
        15,
        s.reset,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::ResetFocus,
    );

    let clock = state.timer.display_clock();
    fb.fill_rect(270, 29, 80, 15, palette::DEEP_SLATE);
    fb.stroke_rect(270, 29, 80, 15, palette::INK_PLUM);
    let phase_lbl = if !state.timer.running {
        s.paused
    } else if state.timer.is_on_break() {
        s.brk
    } else {
        s.focus
    };
    let status = format!("{} {}", clock, &phase_lbl[..phase_lbl.len().min(5)]);
    font::draw_text_clipped(fb, 274, 33, 72, &status, palette::CREAM_PAPER);

    // Row 2: Sub-View Toggle `[TASKS]` | `[AGENDA]` + List Switcher / Almanac Button (y=47..58)
    let tasks_active = state.focus_sub_view == FocusSubView::Tasks;
    draw_button(
        fb,
        10,
        47,
        46,
        11,
        s.tasks_tab_lbl,
        if tasks_active {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if tasks_active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetFocusSubView(FocusSubView::Tasks),
    );
    draw_button(
        fb,
        58,
        47,
        50,
        11,
        s.agenda_tab_lbl,
        if !tasks_active {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if !tasks_active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetFocusSubView(FocusSubView::Agenda),
    );

    if tasks_active {
        if state.sync_ui.is_connected() && !state.sync_ui.task_lists.is_empty() {
            draw_button(
                fb,
                114,
                47,
                13,
                11,
                "<",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::CycleTaskList(-1),
            );
            fb.fill_rect(128, 47, 100, 11, palette::CREAM_PAPER);
            fb.stroke_rect(128, 47, 100, 11, palette::CEDAR_BASE);
            let list_title = state.sync_ui.selected_task_list_title(s.local_tasks_lbl);
            font::draw_text_clipped(fb, 132, 49, 92, list_title, palette::BARK_DARK);
            draw_button(
                fb,
                229,
                47,
                13,
                11,
                ">",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::CycleTaskList(1),
            );
            font::draw_text_clipped(fb, 248, 49, 102, "+1 Star +5C", palette::CEDAR_BASE);
        } else {
            font::draw_text_clipped(
                fb,
                116,
                49,
                234,
                "+1 Star Bait, +5C per task",
                palette::CEDAR_BASE,
            );
        }

        render_tasks_subview(fb, state, s, hits);
    } else {
        font::draw_text_clipped(fb, 114, 49, 122, "Today & Tomorrow", palette::CEDAR_BASE);
        draw_button(
            fb,
            240,
            47,
            40,
            11,
            "+ EV",
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::QuickNewEvent,
        );
        draw_button(
            fb,
            284,
            47,
            66,
            11,
            s.open_almanac,
            palette::DENIM_COZY,
            palette::CREAM_PAPER,
            hits,
            UiAction::OpenAlmanac,
        );
        render_agenda_subview(fb, state, s, hits);
    }
}

fn render_tasks_subview(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Task Input Bar (y=60..73)
    let input_bg = if state.task_input_focused {
        palette::CREAM_PAPER
    } else {
        palette::PARCHMENT_MID
    };
    let input_border = if state.task_input_focused {
        palette::DENIM_COZY
    } else {
        palette::INK_PLUM
    };
    fb.fill_rect(10, 60, 286, 14, input_bg);
    fb.stroke_rect(10, 60, 286, 14, input_border);
    if state.task_input.is_empty() && !state.task_input_focused {
        font::draw_text_clipped(fb, 14, 64, 278, s.add_task_hint, palette::MUTED_STONE);
    } else {
        let cursor = if state.task_input_focused && ((state.anim_time * 2.0) as u32) % 2 == 0 {
            "_"
        } else {
            ""
        };
        let disp = format!("{}{}", state.task_input, cursor);
        font::draw_text_clipped(fb, 14, 64, 278, &disp, palette::INK_PLUM);
    }
    hits.push(HitRect::new(10, 60, 286, 14, UiAction::FocusTaskInput));

    draw_button(
        fb,
        300,
        60,
        50,
        14,
        s.add_btn,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::AddTask,
    );

    let visible = 4usize;

    // Render Google Tasks if a Google Task List is selected, otherwise Local Tasks
    if state.sync_ui.selected_task_list_id.is_some() {
        let gtasks = state.sync_ui.active_google_tasks();
        if gtasks.is_empty() {
            font::draw_text(fb, 14, 96, s.empty_tasks, palette::MUTED_STONE);
            return;
        }
        let max_scroll = gtasks.len().saturating_sub(visible);
        let scroll = state.task_scroll.min(max_scroll);

        for slot in 0..visible {
            let idx = scroll + slot;
            let Some(task) = gtasks.get(idx) else {
                break;
            };
            let ry = 77 + (slot as i32) * 16;
            fb.fill_rect(10, ry, 322, 14, palette::PARCHMENT_MID);
            fb.stroke_rect(10, ry, 322, 14, palette::CEDAR_BASE);

            let cb_bg = if task.completed {
                palette::SAGE_LEAF
            } else {
                palette::CREAM_PAPER
            };
            fb.fill_rect(13, ry + 2, 10, 10, cb_bg);
            fb.stroke_rect(13, ry + 2, 10, 10, palette::INK_PLUM);
            if task.completed {
                font::draw_text(fb, 15, ry + 4, "v", palette::INK_PLUM);
            }
            hits.push(HitRect::new(
                10,
                ry,
                294,
                14,
                UiAction::ToggleGoogleTask(task.local_id.clone()),
            ));

            let title_col = if task.completed {
                palette::MUTED_STONE
            } else {
                palette::INK_PLUM
            };
            let title_disp = if state.meeting_stealth_active {
                "[Stealth Task]".to_string()
            } else if task.is_dirty {
                format!("* {}", task.title)
            } else {
                task.title.clone()
            };
            font::draw_text_clipped(fb, 27, ry + 4, 272, &title_disp, title_col);

            draw_button(
                fb,
                312,
                ry + 1,
                18,
                12,
                "X",
                palette::TERRACOTTA,
                palette::CREAM_PAPER,
                hits,
                UiAction::DeleteGoogleTask(task.local_id.clone()),
            );
        }

        if gtasks.len() > visible {
            draw_task_scroll_arrows(fb, hits);
        }
        return;
    }

    // Local Tasks list
    if state.save.tasks.is_empty() {
        font::draw_text(fb, 14, 96, s.empty_tasks, palette::MUTED_STONE);
        return;
    }

    let max_scroll = state.save.tasks.len().saturating_sub(visible);
    let scroll = state.task_scroll.min(max_scroll);

    for slot in 0..visible {
        let idx = scroll + slot;
        let Some(task) = state.save.tasks.get(idx) else {
            break;
        };
        let ry = 77 + (slot as i32) * 16;
        fb.fill_rect(10, ry, 322, 14, palette::PARCHMENT_MID);
        fb.stroke_rect(10, ry, 322, 14, palette::CEDAR_BASE);

        let cb_bg = if task.completed {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        };
        fb.fill_rect(13, ry + 2, 10, 10, cb_bg);
        fb.stroke_rect(13, ry + 2, 10, 10, palette::INK_PLUM);
        if task.completed {
            font::draw_text(fb, 15, ry + 4, "v", palette::INK_PLUM);
        }
        hits.push(HitRect::new(10, ry, 294, 14, UiAction::ToggleTask(idx)));

        let title_col = if task.completed {
            palette::MUTED_STONE
        } else {
            palette::INK_PLUM
        };
        let title_str = if state.meeting_stealth_active {
            "[Stealth Task]"
        } else {
            &task.title
        };
        font::draw_text_clipped(fb, 27, ry + 4, 272, title_str, title_col);

        draw_button(
            fb,
            312,
            ry + 1,
            18,
            12,
            "X",
            palette::TERRACOTTA,
            palette::CREAM_PAPER,
            hits,
            UiAction::DeleteTask(idx),
        );
    }

    if state.save.tasks.len() > visible {
        draw_task_scroll_arrows(fb, hits);
    }
}

fn draw_task_scroll_arrows(fb: &mut Framebuffer, hits: &mut Vec<HitRect>) {
    draw_button(
        fb,
        336,
        77,
        14,
        16,
        "^",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::ScrollTasks(-1),
    );
    draw_button(
        fb,
        336,
        123,
        14,
        16,
        "v",
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::ScrollTasks(1),
    );
}

fn render_agenda_subview(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    if !state.sync_ui.is_connected() {
        fb.fill_rect(10, 62, 340, 76, palette::PARCHMENT_MID);
        fb.stroke_rect(10, 62, 340, 76, palette::CEDAR_BASE);
        font::draw_text_clipped(
            fb,
            18,
            82,
            324,
            s.agenda_connect_hint,
            palette::BARK_DARK,
        );
        draw_button(
            fb,
            116,
            102,
            128,
            18,
            s.connect_google,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::SelectTab(ActiveTab::Profile),
        );
        return;
    }

    let entries = state.today_and_tomorrow_events();
    if entries.is_empty() {
        fb.fill_rect(10, 62, 340, 76, palette::PARCHMENT_MID);
        fb.stroke_rect(10, 62, 340, 76, palette::CEDAR_BASE);
        font::draw_text_clipped(fb, 18, 94, 324, s.empty_agenda, palette::MUTED_STONE);
        return;
    }

    let visible = 4usize;
    let max_scroll = entries.len().saturating_sub(visible);
    let scroll = state.agenda_scroll.min(max_scroll);

    for slot in 0..visible {
        let idx = scroll + slot;
        let Some(ev) = entries.get(idx) else {
            break;
        };
        let ry = 61 + (slot as i32) * 20;
        let row_bg = if ev.is_live {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        let row_w = if entries.len() > visible { 322 } else { 340 };
        fb.fill_rect(10, ry, row_w, 18, row_bg);
        fb.stroke_rect(10, ry, row_w, 18, palette::CEDAR_BASE);

        // Calendar color dot strip
        fb.fill_rect(13, ry + 3, 5, 12, ev.color);
        fb.stroke_rect(13, ry + 3, 5, 12, palette::INK_PLUM);

        // Day + Time
        let dt_lbl = format!("{} {}", ev.day_badge, ev.time_label);
        font::draw_text_clipped(fb, 22, ry + 5, 58, &dt_lbl, palette::BARK_DARK);

        // Summary
        let has_meet = ev.hangout_link.is_some();
        let right_edge = 10 + row_w - 4;
        let foc_x = right_edge - 36;
        let meet_x = foc_x - 38;
        let title_max_w = if has_meet {
            meet_x - 86
        } else {
            foc_x - 86
        };
        font::draw_text_clipped(fb, 82, ry + 5, title_max_w, &ev.summary, palette::INK_PLUM);

        if let Some(link) = &ev.hangout_link {
            draw_button(
                fb,
                meet_x,
                ry + 3,
                34,
                12,
                s.join_meet,
                palette::DENIM_COZY,
                palette::CREAM_PAPER,
                hits,
                UiAction::OpenMeetLink(link.clone()),
            );
        }

        draw_button(
            fb,
            foc_x,
            ry + 3,
            36,
            12,
            "FOC",
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::StartEventFocus(ev.local_id.clone()),
        );
    }

    if entries.len() > visible {
        draw_button(
            fb,
            336,
            61,
            14,
            18,
            "^",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollAgenda(-1),
        );
        draw_button(
            fb,
            336,
            121,
            14,
            18,
            "v",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollAgenda(1),
        );
    }
}

fn render_tab_market(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);

    fb.fill_rect(10, 28, 178, 14, palette::AMBER_GOLD);
    fb.stroke_rect(10, 28, 178, 14, palette::INK_PLUM);
    let hot_name = state.item_display_name(&state.featured_fish_id);
    let hot_str = format!("{} {}", s.market_hot, hot_name);
    font::draw_text_clipped(fb, 13, 32, 172, &hot_str, palette::INK_PLUM);

    let b_hdr = format!(
        "{} ({}/{})",
        s.basket_lbl,
        state.save.basket.len(),
        state.basket_capacity()
    );
    font::draw_text(fb, 10, 46, &b_hdr, palette::CEDAR_BASE);

    let visible = 3usize;
    if state.save.basket.is_empty() {
        fb.fill_rect(10, 56, 178, 64, palette::PARCHMENT_MID);
        fb.stroke_rect(10, 56, 178, 64, palette::CEDAR_BASE);
        font::draw_text_clipped(fb, 15, 84, 168, s.empty_basket, palette::MUTED_STONE);
    } else {
        let max_scroll = state.save.basket.len().saturating_sub(visible);
        let scroll = state.basket_scroll.min(max_scroll);
        for slot in 0..visible {
            let idx = scroll + slot;
            let Some(item) = state.save.basket.get(idx) else {
                break;
            };
            let ry = 56 + (slot as i32) * 21;
            let selected = idx == state.selected_basket_idx;
            let bg = if selected {
                palette::SAND_HIGHLIGHT
            } else {
                palette::PARCHMENT_MID
            };
            let w_row = if state.save.basket.len() > visible {
                162
            } else {
                178
            };
            fb.fill_rect(10, ry, w_row, 19, bg);
            fb.stroke_rect(10, ry, w_row, 19, palette::INK_PLUM);

            let sprite_id = state
                .cfg
                .find_item(&item.item_id)
                .map(|i| i.sprite_id.as_str())
                .unwrap_or("fish_carp");
            fb.blit_sprite(assets.get(sprite_id), 0, 12, ry + 2, None);

            let name = state.item_display_name(&item.item_id);
            let grade = item.effective_grade();
            let price = economy::sell_price_with_grade(
                &item.item_id,
                grade,
                &state.featured_fish_id,
                &state.cfg,
            );
            let bonus_mark = if item.item_id == state.featured_fish_id {
                "+"
            } else {
                ""
            };
            font::draw_text_clipped(fb, 30, ry + 3, w_row - 60, name, palette::INK_PLUM);
            let is_fish = state
                .cfg
                .find_item(&item.item_id)
                .map(|i| i.is_fish)
                .unwrap_or(true);
            let sub = format!("{}g", item.weight_g);
            font::draw_text(fb, 30, ry + 11, &sub, palette::MUTED_STONE);
            if is_fish {
                let stars = match grade {
                    3 => "***",
                    2 => "**",
                    _ => "*",
                };
                let star_col = match grade {
                    3 => palette::TERRACOTTA,
                    2 => palette::CEDAR_BASE,
                    _ => palette::MUTED_STONE,
                };
                let sx = 30 + font::measure_text(&sub) + 4;
                font::draw_text(fb, sx, ry + 11, stars, star_col);
            }
            let price_str = format!("{}{}C", bonus_mark, price);
            font::draw_text(
                fb,
                10 + w_row - font::measure_text(&price_str) - 4,
                ry + 6,
                &price_str,
                palette::BARK_DARK,
            );

            hits.push(HitRect::new(10, ry, w_row, 19, UiAction::SelectBasket(idx)));
        }

        if state.save.basket.len() > visible {
            draw_button(
                fb,
                174,
                56,
                14,
                18,
                "^",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::ScrollBasket(-1),
            );
            draw_button(
                fb,
                174,
                100,
                14,
                18,
                "v",
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::ScrollBasket(1),
            );
        }
    }

    draw_button(
        fb,
        10,
        124,
        84,
        16,
        s.sell_one,
        palette::OAK_WARM,
        palette::CREAM_PAPER,
        hits,
        UiAction::SellOne,
    );
    draw_button(
        fb,
        100,
        124,
        88,
        16,
        s.sell_all,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::SellAll,
    );

    fb.fill_rect(193, 28, 1, 113, palette::CEDAR_BASE);

    font::draw_text(fb, 198, 29, s.shop_title, palette::CEDAR_BASE);

    let worm_qty = state.bait_count("bait_worm");
    let worm_on = state.save.equipped_bait == "bait_worm";
    fb.fill_rect(198, 40, 152, 20, palette::PARCHMENT_MID);
    fb.stroke_rect(198, 40, 152, 20, palette::CEDAR_BASE);
    fb.blit_sprite(assets.get("bait_worm"), 0, 200, 42, None);
    font::draw_text_clipped(
        fb,
        218,
        43,
        56,
        &format!("{} x{}", s.bait_worm, worm_qty),
        palette::INK_PLUM,
    );
    font::draw_text(fb, 218, 51, "5C / 5x", palette::MUTED_STONE);
    draw_button(
        fb,
        276,
        43,
        34,
        14,
        s.buy,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
        hits,
        UiAction::BuyWorm,
    );
    let next_worm = if worm_on { "none" } else { "bait_worm" };
    draw_button(
        fb,
        313,
        43,
        34,
        14,
        if worm_on { s.active } else { s.equip },
        if worm_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::EquipBait(next_worm.to_string()),
    );

    let star_qty = state.bait_count("bait_star");
    let star_on = state.save.equipped_bait == "bait_star";
    fb.fill_rect(198, 63, 152, 20, palette::PARCHMENT_MID);
    fb.stroke_rect(198, 63, 152, 20, palette::CEDAR_BASE);
    fb.blit_sprite(assets.get("bait_star"), 0, 200, 65, None);
    font::draw_text_clipped(
        fb,
        218,
        66,
        56,
        &format!("{} x{}", s.bait_star, star_qty),
        palette::INK_PLUM,
    );
    font::draw_text(fb, 218, 74, "30C +35%", palette::MUTED_STONE);
    draw_button(
        fb,
        276,
        66,
        34,
        14,
        s.buy,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
        hits,
        UiAction::BuyStar,
    );
    let next_star = if star_on { "none" } else { "bait_star" };
    draw_button(
        fb,
        313,
        66,
        34,
        14,
        if star_on { s.active } else { s.equip },
        if star_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::EquipBait(next_star.to_string()),
    );

    fb.fill_rect(198, 88, 152, 23, palette::PARCHMENT_MID);
    fb.stroke_rect(198, 88, 152, 23, palette::CEDAR_BASE);
    if let Some(next_rod) = state.cfg.next_rod(state.save.rod_level) {
        let rname = match state.locale {
            crate::core::i18n::Locale::En => &next_rod.name_en,
            crate::core::i18n::Locale::Id => &next_rod.name_id,
        };
        font::draw_text_clipped(fb, 202, 91, 102, rname, palette::INK_PLUM);
        font::draw_text(
            fb,
            202,
            101,
            &format!("{}C ({:.2}x)", next_rod.cost, next_rod.speed_multiplier),
            palette::BARK_DARK,
        );
        let afford = state.save.coins >= next_rod.cost;
        draw_button(
            fb,
            306,
            92,
            40,
            15,
            s.buy,
            if afford {
                palette::SAGE_LEAF
            } else {
                palette::MUTED_STONE
            },
            palette::INK_PLUM,
            hits,
            UiAction::BuyRod,
        );
    } else {
        let cur = state.cfg.rod_for_level(state.save.rod_level);
        font::draw_text_clipped(fb, 202, 95, 102, &cur.name_en, palette::INK_PLUM);
        font::draw_text(fb, 316, 95, s.max_lvl, palette::PINE_BASE);
    }

    fb.fill_rect(198, 115, 152, 23, palette::PARCHMENT_MID);
    fb.stroke_rect(198, 115, 152, 23, palette::CEDAR_BASE);
    if let Some(next_b) = state.cfg.next_basket(state.save.basket_level) {
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &next_b.name_en,
            crate::core::i18n::Locale::Id => &next_b.name_id,
        };
        font::draw_text_clipped(fb, 202, 118, 102, bname, palette::INK_PLUM);
        font::draw_text(
            fb,
            202,
            128,
            &format!("{}C (Cap {})", next_b.cost, next_b.capacity),
            palette::BARK_DARK,
        );
        let afford = state.save.coins >= next_b.cost;
        draw_button(
            fb,
            306,
            119,
            40,
            15,
            s.buy,
            if afford {
                palette::SAGE_LEAF
            } else {
                palette::MUTED_STONE
            },
            palette::INK_PLUM,
            hits,
            UiAction::BuyBasket,
        );
    } else {
        let cur = state.cfg.basket_for_level(state.save.basket_level);
        font::draw_text_clipped(fb, 202, 122, 100, &cur.name_en, palette::INK_PLUM);
        font::draw_text(fb, 316, 122, s.max_lvl, palette::PINE_BASE);
    }
}

fn rarity_color(rarity: &str) -> [u8; 4] {
    match rarity {
        "Common" => palette::PINE_BASE,
        "Uncommon" => palette::DENIM_COZY,
        "Rare" => palette::TERRACOTTA,
        "Mythic" => palette::SOFT_BERRY,
        "Bonus" => palette::OAK_WARM,
        _ => palette::BARK_DARK,
    }
}

fn time_bonus_hint(time_bonus: &str) -> &'static str {
    match time_bonus {
        "morning_10" | "morning_20" => "MORN",
        "day_15" => "DAY",
        "evening_25" => "EVE",
        "night_15" | "night_25" => "NIGHT",
        "luck_boosted" | "luck_strong" => "LUCK+",
        _ => "ANY",
    }
}

fn render_tab_log(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);

    let total_items = state.cfg.items.len();
    let discovered = state.discovered_species_count();
    let hdr = format!("{} {}/{}", s.log_title, discovered, total_items);
    font::draw_text_clipped(fb, 10, 29, 140, &hdr, palette::CEDAR_BASE);

    let total_pages = state.log_page_count();
    let page = state.log_page.min(total_pages.saturating_sub(1));
    if total_pages > 1 {
        draw_button(
            fb,
            152,
            27,
            14,
            11,
            "<",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::CycleLogPage(-1),
        );
        let pg_lbl = format!("{}/{}", page + 1, total_pages);
        let pg_w = font::measure_text(&pg_lbl);
        font::draw_text(fb, 168 + ((22 - pg_w) / 2).max(0), 29, &pg_lbl, palette::BARK_DARK);
        draw_button(
            fb,
            192,
            27,
            14,
            11,
            ">",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::CycleLogPage(1),
        );
    }

    let start = page * 6;
    for (idx, item) in state.cfg.items.iter().skip(start).take(6).enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;
        let cx = 10 + col * 100;
        let cy = 40 + row * 33;

        let entry = state.save.collection.get(&item.id);
        let caught = entry.map(|e| e.caught_count > 0).unwrap_or(false);
        let best_grade = entry.map(|e| e.best_grade).unwrap_or(0);
        let card_bg = if caught && best_grade >= 3 {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(cx, cy, 96, 30, card_bg);
        fb.stroke_rect(cx, cy, 96, 30, palette::CEDAR_BASE);

        let sheet = assets.get(&item.sprite_id);

        if caught {
            fb.blit_sprite(sheet, 0, cx + 3, cy + 7, None);
            let name = state.item_display_name(&item.id);
            font::draw_text_clipped(fb, cx + 22, cy + 3, 71, name, palette::INK_PLUM);
            if let Some(e) = entry {
                font::draw_text_clipped(
                    fb,
                    cx + 22,
                    cy + 12,
                    71,
                    &format!("x{} {}g", e.caught_count, e.max_weight_g),
                    palette::BARK_DARK,
                );
            }
            font::draw_text_clipped(
                fb,
                cx + 22,
                cy + 21,
                48,
                &item.rarity,
                rarity_color(&item.rarity),
            );
            if item.is_fish {
                let g = best_grade.clamp(1, 3);
                let stars = match g {
                    3 => "***",
                    2 => "**",
                    _ => "*",
                };
                let scol = if g >= 3 {
                    palette::TERRACOTTA
                } else {
                    palette::BARK_DARK
                };
                let sw = font::measure_text(stars);
                font::draw_text(fb, cx + 93 - sw, cy + 21, stars, scol);
            }
        } else {
            fb.blit_sprite_silhouette(sheet, 0, cx + 3, cy + 7, palette::DEEP_SLATE);
            font::draw_text(fb, cx + 22, cy + 4, "???", palette::MUTED_STONE);
            font::draw_text_clipped(
                fb,
                cx + 22,
                cy + 13,
                71,
                &item.rarity,
                rarity_color(&item.rarity),
            );
            font::draw_text(
                fb,
                cx + 22,
                cy + 21,
                time_bonus_hint(&item.time_bonus),
                palette::CEDAR_BASE,
            );
        }
    }

    fb.fill_rect(212, 28, 1, 113, palette::CEDAR_BASE);

    font::draw_text(fb, 218, 29, s.settings_title, palette::CEDAR_BASE);

    font::draw_text(fb, 218, 44, s.scale_lbl, palette::INK_PLUM);
    for sc in 1..=3u32 {
        let bx = 262 + (sc as i32 - 1) * 29;
        let active = state.save.settings.scale == sc;
        draw_button(
            fb,
            bx,
            40,
            26,
            15,
            &format!("{}x", sc),
            if active {
                palette::SAGE_LEAF
            } else {
                palette::PARCHMENT_MID
            },
            palette::INK_PLUM,
            hits,
            UiAction::SetScale(sc),
        );
    }

    font::draw_text(fb, 218, 64, s.time_lbl, palette::INK_PLUM);
    let tm_lbl = match state.save.settings.time_mode.as_str() {
        "day" => s.time_day,
        "evening" => s.time_eve,
        "night" => s.time_night,
        _ => s.time_auto,
    };
    draw_button(
        fb,
        262,
        60,
        84,
        15,
        tm_lbl,
        palette::DENIM_COZY,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleTimeMode,
    );

    font::draw_text(fb, 218, 84, s.top_lbl, palette::INK_PLUM);
    let top_on = state.save.settings.always_on_top;
    draw_button(
        fb,
        292,
        80,
        54,
        15,
        if top_on { s.on_lbl } else { s.off_lbl },
        if top_on {
            palette::SAGE_LEAF
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleAlwaysOnTop,
    );

    font::draw_text(fb, 218, 103, s.audio_lbl, palette::INK_PLUM);
    font::draw_text(fb, 262, 103, s.audio_off, palette::MUTED_STONE);

    fb.fill_rect(218, 116, 130, 24, palette::PARCHMENT_MID);
    fb.stroke_rect(218, 116, 130, 24, palette::CEDAR_BASE);
    font::draw_text_clipped(
        fb,
        222,
        120,
        122,
        &format!("{}: {}m", s.mins_lbl, state.save.stats.total_focus_minutes),
        palette::INK_PLUM,
    );
    font::draw_text_clipped(
        fb,
        222,
        130,
        122,
        &format!(
            "{}:{} | Hook:{}",
            s.sessions_lbl, state.save.stats.completed_sessions, state.save.stats.perfect_hooks
        ),
        palette::BARK_DARK,
    );
}

fn render_companion_card(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let icons = assets.get("ui_icons");

    let pp_icon = if state.timer.running { 1 } else { 0 };
    fb.fill_rect(10, 159, 16, 16, palette::CEDAR_BASE);
    fb.stroke_rect(10, 159, 16, 16, palette::INK_PLUM);
    fb.blit_sprite(icons, pp_icon, 12, 161, None);
    hits.push(HitRect::new(10, 159, 16, 16, UiAction::ToggleFocus));

    let phase_lbl = if state.meeting_stealth_active {
        "MEET"
    } else if !state.timer.running {
        s.paused
    } else if state.timer.is_on_break() {
        s.brk
    } else {
        s.focus
    };
    font::draw_text(
        fb,
        30,
        163,
        &format!("{} {}", state.timer.display_clock(), phase_lbl),
        palette::INK_PLUM,
    );

    let rod = state.cfg.rod_for_level(state.save.rod_level);
    let luck_pct = ((state.timer.focus_luck_bonus() + rod.base_luck) * 100.0).round() as u32;
    let bait_lbl = match state.save.equipped_bait.as_str() {
        "bait_worm" => format!("{}({})", s.bait_worm, state.bait_count("bait_worm")),
        "bait_star" => format!("{}({})", s.bait_star, state.bait_count("bait_star")),
        _ => s.bait_none.to_string(),
    };
    font::draw_text_clipped(
        fb,
        10,
        181,
        160,
        &format!("Rod Lv.{} | {}: +{}%", state.save.rod_level, s.luck_lbl, luck_pct),
        palette::BARK_DARK,
    );
    font::draw_text_clipped(
        fb,
        10,
        192,
        160,
        &format!("Bait: {}", bait_lbl),
        palette::CEDAR_BASE,
    );

    fb.fill_rect(10, 204, 160, 26, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 204, 160, 26, palette::CEDAR_BASE);
    if let Some(toast) = &state.toast_text {
        font::draw_text_clipped(fb, 14, 213, 152, toast, palette::PINE_BASE);
    } else if let Some(meeting) = &state.active_meeting_title {
        font::draw_text(fb, 14, 207, "Meeting Stealth:", palette::DENIM_COZY);
        font::draw_text_clipped(fb, 14, 218, 152, meeting, palette::INK_PLUM);
    } else if let Some(ev_title) = &state.timer.linked_event_title {
        font::draw_text(fb, 14, 207, "Focus Block:", palette::PINE_BASE);
        font::draw_text_clipped(fb, 14, 218, 152, ev_title, palette::INK_PLUM);
    } else if let Some(quote) = &state.last_bottle_quote {
        font::draw_text(fb, 14, 207, s.bottle_lbl, palette::DENIM_COZY);
        font::draw_text_clipped(fb, 14, 218, 152, quote, palette::INK_PLUM);
    } else {
        let hint = if state.fishing.is_biting() {
            "Bite! Click ! for bonus"
        } else if state.timer.is_actively_focusing() {
            "Auto-fishing active..."
        } else {
            "Click river or Start!"
        };
        font::draw_text_clipped(fb, 14, 213, 152, hint, palette::MUTED_STONE);
    }
}

/// Apply a UI click action to `GameState` and return any async `SyncCommand`s
/// to dispatch non-blockingly to the background `SyncWorker` thread.
pub fn apply_ui_action(state: &mut GameState, action: UiAction) -> Vec<SyncCommand> {
    let mut cmds = Vec::new();
    match action {
        UiAction::ToggleFocus => state.toggle_focus(),
        UiAction::ResetFocus => state.reset_focus(),
        UiAction::ToggleExpand => state.toggle_expand(),
        UiAction::SelectTab(tab) => {
            state.active_tab = tab;
            if tab != ActiveTab::FocusTasks {
                state.task_input_focused = false;
            }
        }
        UiAction::SetTimerMode(mode) => state.set_timer_mode(mode),
        UiAction::SetFocusSubView(sub) => {
            state.focus_sub_view = sub;
            if sub != FocusSubView::Tasks {
                state.task_input_focused = false;
            }
        }
        UiAction::CycleTaskList(delta) => state.cycle_task_list(delta),
        UiAction::FocusTaskInput => state.task_input_focused = true,
        UiAction::AddTask => {
            if let Some(list_id) = state.sync_ui.selected_task_list_id.clone() {
                let title = state.task_input.trim().to_string();
                if !title.is_empty() {
                    state.task_input.clear();
                    cmds.push(SyncCommand::AddGoogleTask { list_id, title });
                }
            } else {
                state.add_task_from_input();
            }
        }
        UiAction::ToggleTask(idx) => state.toggle_task(idx),
        UiAction::DeleteTask(idx) => state.delete_task(idx),
        UiAction::ToggleGoogleTask(local_id) => {
            cmds.push(SyncCommand::ToggleGoogleTask { local_id });
        }
        UiAction::DeleteGoogleTask(local_id) => {
            cmds.push(SyncCommand::DeleteGoogleTask { local_id });
        }
        UiAction::ScrollTasks(delta) => {
            let len = if state.sync_ui.selected_task_list_id.is_some() {
                state.sync_ui.active_google_tasks().len()
            } else {
                state.save.tasks.len()
            };
            let max_scroll = len.saturating_sub(4);
            let next = (state.task_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.task_scroll = next as usize;
        }
        UiAction::ScrollAgenda(delta) => {
            let max_scroll = state.today_and_tomorrow_events().len().saturating_sub(4);
            let next = (state.agenda_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.agenda_scroll = next as usize;
        }
        UiAction::OpenMeetLink(url) => {
            if open::that(&url).is_ok() {
                state.set_toast("Opening Google Meet...");
            } else {
                state.set_toast("Could not open browser");
            }
        }
        UiAction::StartEventFocus(local_id) => {
            state.start_focus_for_event(&local_id);
        }
        UiAction::OpenAlmanac | UiAction::QuickNewEvent => {
            if state.sync_ui.is_connected() {
                cmds.push(SyncCommand::SyncNow);
            }
        }
        UiAction::SelectBasket(idx) => {
            if idx < state.save.basket.len() {
                state.selected_basket_idx = idx;
            }
        }
        UiAction::ScrollBasket(delta) => {
            let max_scroll = state.save.basket.len().saturating_sub(3);
            let next = (state.basket_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.basket_scroll = next as usize;
        }
        UiAction::SellOne => {
            let idx = state
                .selected_basket_idx
                .min(state.save.basket.len().saturating_sub(1));
            if let Some((item, coins)) =
                economy::sell_one(&mut state.save, idx, &state.featured_fish_id, &state.cfg)
            {
                let name = state.item_display_name(&item.item_id).to_string();
                state.set_toast(format!("Sold {} +{}C", name, coins));
                if state.selected_basket_idx >= state.save.basket.len()
                    && !state.save.basket.is_empty()
                {
                    state.selected_basket_idx = state.save.basket.len() - 1;
                }
                state.dirty_save = true;
            }
        }
        UiAction::SellAll => {
            let (cnt, coins) =
                economy::sell_all(&mut state.save, &state.featured_fish_id, &state.cfg);
            if cnt > 0 {
                state.selected_basket_idx = 0;
                state.basket_scroll = 0;
                state.set_toast(format!("Sold {} items +{}C!", cnt, coins));
                state.dirty_save = true;
            }
        }
        UiAction::BuyWorm => {
            if economy::buy_worm_pack(&mut state.save, &state.cfg) {
                state.set_toast("Bought +5 Worm Bait");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyStar => {
            if economy::buy_star_bait(&mut state.save, &state.cfg) {
                state.set_toast("Bought +1 Star Bait");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::EquipBait(b) => state.equip_bait(&b),
        UiAction::BuyRod => {
            if economy::buy_next_rod(&mut state.save, &state.cfg) {
                state.set_toast(format!("Upgraded Rod Lv.{}!", state.save.rod_level));
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyBasket => {
            if economy::buy_next_basket(&mut state.save, &state.cfg) {
                state.set_toast(format!("Upgraded Basket Lv.{}!", state.save.basket_level));
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::SetScale(sc) => state.set_scale(sc),
        UiAction::CycleTimeMode => state.cycle_time_mode(),
        UiAction::ToggleAlwaysOnTop => state.toggle_always_on_top(),
        UiAction::ConnectGoogle => {
            cmds.push(SyncCommand::Connect);
        }
        UiAction::DisconnectGoogle => {
            cmds.push(SyncCommand::Disconnect);
        }
        UiAction::SyncNow => {
            cmds.push(SyncCommand::SyncNow);
        }
        UiAction::ToggleMockOffline => {
            cmds.push(SyncCommand::ToggleMockOffline);
        }
        UiAction::ToggleSyncSetting(kind) => {
            match kind {
                SyncSettingKind::Calendar => {
                    state.save.settings.google_calendar_enabled =
                        !state.save.settings.google_calendar_enabled;
                }
                SyncSettingKind::Tasks => {
                    state.save.settings.google_tasks_enabled =
                        !state.save.settings.google_tasks_enabled;
                }
                SyncSettingKind::AutoFocus => {
                    state.save.settings.google_auto_focus_calendar =
                        !state.save.settings.google_auto_focus_calendar;
                }
                SyncSettingKind::CloudSave => {
                    state.save.settings.google_cloud_save_enabled =
                        !state.save.settings.google_cloud_save_enabled;
                }
                SyncSettingKind::MeetingStealth => {
                    state.save.settings.meeting_stealth_enabled =
                        !state.save.settings.meeting_stealth_enabled;
                }
            }
            state.dirty_save = true;
            cmds.push(SyncCommand::UpdateFeatureFlags(state.sync_feature_flags()));
        }
        UiAction::ToggleAvatarMascot => {
            state.save.settings.avatar_use_mascot = !state.save.settings.avatar_use_mascot;
            state.dirty_save = true;
        }
        UiAction::QuickHook => {
            state.trigger_quick_hook();
        }
        UiAction::ManualCast => {
            state.trigger_manual_cast();
        }
        UiAction::CycleLogPage(delta) => {
            state.cycle_log_page(delta);
        }
    }
    cmds
}
