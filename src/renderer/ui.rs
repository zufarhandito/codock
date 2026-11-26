use crate::assets::AssetBank;
use crate::core::biome::{self, BiomeAccess, BiomeId};
use crate::core::crafting::{self, CraftCategory, CraftOutput, GearCategory};
use crate::core::economy;
use crate::core::i18n;
use crate::core::state::{
    ActiveTab, BagFilter, DailyOrderKind, FocusSubView, GameState, MarketSubView, UiMode,
};
use crate::core::timer::TimerMode;
use crate::renderer::account_ui;
use crate::renderer::font;
use crate::renderer::notch_ui;
use crate::renderer::palette;
use crate::renderer::scene;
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
    SetMarketSubView(MarketSubView),
    SetBagFilter(BagFilter),
    CycleBagPage(i32),
    SelectMaterial(usize),
    SelectGear(usize),
    ToggleLockFish,
    EquipGear(String),
    SetCraftFilter(CraftCategory),
    SelectRecipe(usize),
    ScrollCraft(i32),
    CraftRecipe(String),
    #[allow(dead_code)]
    CycleShopBait(i32),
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
    #[allow(dead_code)]
    ScrollBasket(i32),
    SellOne,
    SellAll,
    BuyWorm,
    BuyMoss,
    BuyFirefly,
    BuyStar,
    EquipBait(String),
    BuyRod,
    BuyBoat,
    BuyBasket,
    ClaimDailyOrder(usize),
    SetScale(u32),
    CycleTimeMode,
    CycleWeatherMode,
    ToggleAlwaysOnTop,
    ToggleNotchAutoHide,
    ConnectGoogle,
    DisconnectGoogle,
    SyncNow,
    ToggleMockOffline,
    ToggleSyncSetting(SyncSettingKind),
    ToggleAvatarMascot,
    QuickHook,
    ManualCast,
    ClickFrog,
    CycleLogPage(i32),
    SelectWorldBiome(BiomeId),
    SailBiome(BiomeId),
    UnlockBiome(BiomeId),
    SetLogBiome(BiomeId),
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
            notch_ui::render_minimized_with_dock(fb, assets, state, hits);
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

    // 5 Tabs in Header: Focus, World, Market, Log, Profile (with live Sync LED dot)
    let icon_tabs = [
        (ActiveTab::FocusTasks, 6usize, s.tab_focus, 8, 52),
        (ActiveTab::World, 10usize, s.tab_world, 62, 54),
        (ActiveTab::BasketMarket, 4usize, s.tab_market, 118, 56),
        (ActiveTab::LogSettings, 7usize, s.tab_log, 176, 46),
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
        font::draw_text_clipped(fb, tx + 15, 11, tw - 17, label, fg);
        hits.push(HitRect::new(tx, 7, tw, 15, UiAction::SelectTab(tab)));
    }

    // 5th Tab: [USER/AKUN] with crisp Sync LED indicator
    {
        let tx = 224;
        let tw = 52;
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
        fb.fill_rect(tx + 4, 11, 6, 6, led);
        fb.stroke_rect(tx + 4, 11, 6, 6, palette::INK_PLUM);
        font::draw_text_clipped(fb, tx + 13, 11, tw - 16, s.tab_profile, fg);
        hits.push(HitRect::new(
            tx,
            7,
            tw,
            15,
            UiAction::SelectTab(ActiveTab::Profile),
        ));
    }

    // Coin counter badge in header
    fb.blit_sprite(icons, 5, 280, 8, None);
    let coins_str = format!("{}", state.save.coins);
    font::draw_text_clipped(fb, 294, 11, 40, &coins_str, palette::BARK_DARK);

    // [Minimize] button top-right
    fb.fill_rect(336, 7, 16, 15, palette::TERRACOTTA);
    fb.stroke_rect(336, 7, 16, 15, palette::INK_PLUM);
    fb.blit_sprite(icons, 3, 338, 8, None);
    hits.push(HitRect::new(336, 7, 16, 15, UiAction::ToggleExpand));

    // Active Tab Body (x=8..352, y=28..143)
    match state.active_tab {
        ActiveTab::FocusTasks => render_tab_focus(fb, state, hits),
        ActiveTab::World => render_tab_world(fb, assets, state, hits),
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

fn render_tab_world(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let active_biome = state.active_biome();
    let selected_biome = state.world_selected_biome;

    // Left column (x=10..172): Biome Postcard List + Anti-P2W Economy Parity Note
    font::draw_text_clipped(fb, 10, 29, 162, s.world_title, palette::CEDAR_BASE);

    for (idx, b) in biome::BIOMES.iter().enumerate() {
        let cy = 39 + (idx as i32) * 41;
        let is_sel = selected_biome == b.id;
        let is_here = active_biome == b.id;
        let unlocked = state.is_biome_unlocked(b.id);

        let card_bg = if is_sel {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        let border = if is_sel {
            palette::INK_PLUM
        } else {
            palette::CEDAR_BASE
        };
        fb.fill_rect(10, cy, 162, 38, card_bg);
        fb.stroke_rect(10, cy, 162, 38, border);

        // Mini biome emblem thumbnail (24x30)
        let thumb_bg = if b.id == BiomeId::BambooMistGorge {
            palette::WATER_FOAM
        } else {
            palette::RIVER_SHALLOW
        };
        fb.fill_rect(14, cy + 4, 24, 30, thumb_bg);
        fb.fill_rect(14, cy + 26, 24, 8, palette::RIVER_MID);
        let emb = assets.get(b.emblem_sprite);
        let ex = 14 + (24 - emb.frame_width as i32) / 2;
        let ey = cy + 4 + (26 - emb.frame_height as i32).max(0);
        fb.blit_sprite(emb, 0, ex, ey, None);
        fb.stroke_rect(14, cy + 4, 24, 30, palette::INK_PLUM);

        // Biome title & vibe + discovered species count
        font::draw_text_clipped(fb, 42, cy + 5, 126, b.name(state.locale), palette::INK_PLUM);
        let disc = state.discovered_fish_in_biome(b.id);
        let tot = state.total_fish_in_biome(b.id);
        let sub = format!("{}  {}/{}", b.vibe_tag(state.locale), disc, tot);
        font::draw_text_clipped(fb, 42, cy + 16, 126, &sub, palette::BARK_DARK);

        // Status pill bottom-left of text block
        let (pill_lbl, pill_bg, pill_fg) = if is_here {
            ("HERE", palette::SAGE_LEAF, palette::INK_PLUM)
        } else if unlocked {
            ("OPEN", palette::DENIM_COZY, palette::CREAM_PAPER)
        } else if matches!(b.access, BiomeAccess::DlcEntitlement { .. }) {
            ("DLC", palette::AMBER_GOLD, palette::INK_PLUM)
        } else {
            ("LOCK", palette::MUTED_STONE, palette::CREAM_PAPER)
        };
        let pw = (font::measure_text(pill_lbl) + 8).max(28);
        fb.fill_rect(42, cy + 25, pw, 10, pill_bg);
        fb.stroke_rect(42, cy + 25, pw, 10, palette::INK_PLUM);
        let ptw = font::measure_text(pill_lbl);
        font::draw_text(fb, 42 + ((pw - ptw) / 2).max(2), cy + 27, pill_lbl, pill_fg);

        // Access tag next to pill
        font::draw_text_clipped(
            fb,
            42 + pw + 5,
            cy + 27,
            168 - (42 + pw + 5),
            b.access_badge(state.locale),
            palette::CEDAR_BASE,
        );

        hits.push(HitRect::new(
            10,
            cy,
            162,
            38,
            UiAction::SelectWorldBiome(b.id),
        ));
    }

    // Anti-P2W Economy Parity guarantee footer on left column
    fb.fill_rect(10, 123, 162, 18, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 123, 162, 18, palette::CEDAR_BASE);
    font::draw_text_clipped(fb, 15, 129, 152, s.parity_note, palette::PINE_BASE);

    // Center divider
    fb.fill_rect(176, 28, 1, 113, palette::CEDAR_BASE);

    // Right column (x=181..350): Selected Biome Inspector Card
    let b = selected_biome.def();
    let is_here = active_biome == selected_biome;
    let unlocked = state.is_biome_unlocked(selected_biome);

    fb.fill_rect(181, 28, 169, 113, palette::PARCHMENT_MID);
    fb.stroke_rect(181, 28, 169, 113, palette::CEDAR_BASE);

    // Header: Biome Name + Access Badge pill
    let badge = b.access_badge(state.locale);
    let bw = (font::measure_text(badge) + 6).min(56);
    let bx = 346 - bw;
    font::draw_text_clipped(fb, 186, 33, bx - 189, b.name(state.locale), palette::INK_PLUM);
    fb.fill_rect(
        bx,
        31,
        bw,
        11,
        if is_here {
            palette::SAGE_LEAF
        } else {
            palette::SAND_HIGHLIGHT
        },
    );
    fb.stroke_rect(bx, 31, bw, 11, palette::INK_PLUM);
    let btw = font::measure_text(badge);
    font::draw_text_clipped(
        fb,
        bx + ((bw - btw) / 2).max(2),
        33,
        bw - 4,
        badge,
        palette::INK_PLUM,
    );

    // Wrapped description (2 lines)
    draw_text_wrapped_2lines(fb, 186, 45, 159, b.desc(state.locale), palette::BARK_DARK);

    // Native Catches preview row (up to 8 slots, 18x18 each)
    let native_fish = state.cfg.fish_for_biome(selected_biome.id());
    let disc = state.discovered_fish_in_biome(selected_biome);
    let tot = native_fish.len();
    let fish_hdr = format!("{} ({}/{})", s.native_fish_lbl, disc, tot);
    font::draw_text_clipped(fb, 186, 68, 159, &fish_hdr, palette::CEDAR_BASE);

    let max_slots = 8usize;
    let has_overflow = tot > max_slots;
    let fish_to_draw = if has_overflow {
        max_slots - 1
    } else {
        tot.min(max_slots)
    };

    for slot in 0..max_slots {
        let sx = 186 + (slot as i32) * 20;
        let sy = 79;
        if slot < fish_to_draw {
            let item = native_fish[slot];
            let entry = state.save.collection.get(&item.id);
            let caught = entry.map(|e| e.caught_count > 0).unwrap_or(false);
            let best_g = entry.map(|e| e.best_grade).unwrap_or(0);
            let sbg = if caught && best_g >= 3 {
                palette::SAND_HIGHLIGHT
            } else {
                palette::CREAM_PAPER
            };
            fb.fill_rect(sx, sy, 18, 18, sbg);
            fb.stroke_rect(sx, sy, 18, 18, palette::CEDAR_BASE);
            let sheet = assets.get(&item.sprite_id);
            if caught {
                fb.blit_sprite(sheet, 0, sx + 1, sy + 1, None);
            } else {
                fb.blit_sprite_silhouette(sheet, 0, sx + 1, sy + 1, palette::DEEP_SLATE);
            }
        } else if has_overflow && slot == max_slots - 1 {
            let extra = tot - fish_to_draw;
            fb.fill_rect(sx, sy, 18, 18, palette::SAND_HIGHLIGHT);
            fb.stroke_rect(sx, sy, 18, 18, palette::INK_PLUM);
            let lbl = format!("+{}", extra);
            let lw = font::measure_text(&lbl);
            font::draw_text(fb, sx + ((18 - lw) / 2).max(1), sy + 6, &lbl, palette::INK_PLUM);
        }
    }

    // Status / Requirement line above CTA
    let info_line = match b.access {
        BiomeAccess::Unlockable {
            min_boat_level,
            min_unique_fish,
            coin_cost,
        } if !unlocked => format!(
            "Req: Boat Lv.{} | {}sp | {}C",
            min_boat_level, min_unique_fish, coin_cost
        ),
        BiomeAccess::DlcEntitlement { .. } if !unlocked => {
            "Cosmetic Scenery DLC (0% P2W)".to_string()
        }
        _ => format!("{} | 1.0x Rate", b.vibe_tag(state.locale)),
    };
    font::draw_text_clipped(fb, 186, 102, 159, &info_line, palette::BARK_DARK);

    // Bottom CTA Button (x=186..345, y=117..135)
    if is_here {
        fb.fill_rect(186, 117, 159, 18, palette::SAND_HIGHLIGHT);
        fb.stroke_rect(186, 117, 159, 18, palette::CEDAR_BASE);
        let tw = font::measure_text(s.current_spot_lbl);
        font::draw_text_clipped(
            fb,
            186 + ((159 - tw) / 2).max(2),
            123,
            155,
            s.current_spot_lbl,
            palette::PINE_BASE,
        );
    } else if unlocked {
        draw_button(
            fb,
            186,
            117,
            159,
            18,
            s.sail_btn,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::SailBiome(selected_biome),
        );
    } else if let BiomeAccess::Unlockable { coin_cost, .. } = b.access {
        let can = b.can_unlock(
            state.save.boat_level,
            state.discovered_species_count(),
            state.save.coins,
        );
        let lbl = if coin_cost > 0 {
            format!("{} ({}C)", s.unlock_btn, coin_cost)
        } else {
            s.unlock_btn.to_string()
        };
        draw_button(
            fb,
            186,
            117,
            159,
            18,
            &lbl,
            if can {
                palette::AMBER_GOLD
            } else {
                palette::MUTED_STONE
            },
            if can {
                palette::INK_PLUM
            } else {
                palette::CREAM_PAPER
            },
            hits,
            UiAction::UnlockBiome(selected_biome),
        );
    } else {
        fb.fill_rect(186, 117, 159, 18, palette::MUTED_STONE);
        fb.stroke_rect(186, 117, 159, 18, palette::INK_PLUM);
        let tw = font::measure_text(s.locked_lbl);
        font::draw_text_clipped(
            fb,
            186 + ((159 - tw) / 2).max(2),
            123,
            155,
            s.locked_lbl,
            palette::CREAM_PAPER,
        );
    }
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

fn draw_mini_padlock(fb: &mut Framebuffer, x: i32, y: i32) {
    // 5x6 golden pixel-art padlock icon for locked trophy fish
    fb.fill_rect(x + 1, y, 3, 1, palette::INK_PLUM);
    fb.put_pixel(x + 1, y + 1, palette::INK_PLUM);
    fb.put_pixel(x + 3, y + 1, palette::INK_PLUM);
    fb.fill_rect(x, y + 2, 5, 4, palette::INK_PLUM);
    fb.fill_rect(x + 1, y + 3, 3, 2, palette::AMBER_GOLD);
    fb.put_pixel(x + 2, y + 3, palette::HONEY_GLOW);
}

fn draw_text_wrapped_2lines(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    max_w: i32,
    text: &str,
    color: [u8; 4],
) {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", cur, word)
        };
        if font::measure_text(&candidate) <= max_w || cur.is_empty() {
            cur = candidate;
        } else {
            lines.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    for (idx, line) in lines.iter().take(3).enumerate() {
        font::draw_text_clipped(fb, x, y + (idx as i32) * 9, max_w, line, color);
    }
}

fn draw_showcase_box_2x(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    sprite_id: &str,
    frame: usize,
    x: i32,
    y: i32,
    dimmed: bool,
) {
    fb.fill_rect(x, y, 40, 40, palette::CREAM_PAPER);
    fb.stroke_rect(x, y, 40, 40, palette::INK_PLUM);
    fb.stroke_rect(x + 1, y + 1, 38, 38, palette::SAND_HIGHLIGHT);

    let sheet = assets.get(sprite_id);
    let draw_w = (sheet.frame_width as i32) * 2;
    let draw_h = (sheet.frame_height as i32) * 2;
    let sx = x + (40 - draw_w) / 2;
    let sy = y + (40 - draw_h) / 2;
    if dimmed {
        fb.blit_sprite_silhouette(
            sheet,
            frame % sheet.frames.max(1),
            x + (40 - sheet.frame_width as i32) / 2,
            y + (40 - sheet.frame_height as i32) / 2,
            palette::MUTED_STONE,
        );
    } else {
        fb.blit_sprite_2x(sheet, frame % sheet.frames.max(1), sx, sy, None);
    }
}

fn render_tab_market(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let active = state.market_sub_view;

    let bag_lbl = if state.save.basket.is_empty() {
        s.bag_tab_lbl.to_string()
    } else {
        format!("{} ({})", s.bag_tab_lbl, state.save.basket.len())
    };
    let craftable = state.any_craftable_recipe();
    let craft_lbl = if craftable && active != MarketSubView::Craft {
        format!("{} *", s.craft_tab_lbl)
    } else {
        s.craft_tab_lbl.to_string()
    };
    let claimable = state.claimable_orders_count();
    let orders_lbl = if claimable > 0 {
        format!("{} ({})", s.orders_tab_lbl, claimable)
    } else {
        s.orders_tab_lbl.to_string()
    };

    let tabs: [(MarketSubView, i32, i32, String, bool); 4] = [
        (MarketSubView::Bag, 10, 82, bag_lbl, false),
        (MarketSubView::Craft, 94, 84, craft_lbl, craftable),
        (MarketSubView::Shop, 180, 82, s.shop_tab_lbl.to_string(), false),
        (MarketSubView::Orders, 264, 86, orders_lbl, claimable > 0),
    ];

    for (sub, bx, bw, label, highlight) in tabs {
        let is_act = active == sub;
        let bg = if is_act {
            palette::OAK_WARM
        } else if highlight {
            palette::AMBER_GOLD
        } else {
            palette::PARCHMENT_MID
        };
        let fg = if is_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        draw_button(
            fb,
            bx,
            28,
            bw,
            11,
            &label,
            bg,
            fg,
            hits,
            UiAction::SetMarketSubView(sub),
        );
    }

    match active {
        MarketSubView::Bag => render_market_bag_pane(fb, assets, state, s, hits),
        MarketSubView::Craft => render_market_craft_pane(fb, assets, state, s, hits),
        MarketSubView::Shop => render_market_shop_pane(fb, assets, state, s, hits),
        MarketSubView::Orders => render_market_orders_pane(fb, state, s, hits),
    }
}

fn render_market_bag_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Filter pills above left 6x3 RPG grid (x=10..186, y=42..53)
    let filters = [
        (BagFilter::Fish, 10, 40, s.bag_fish_lbl),
        (BagFilter::Mats, 52, 40, s.bag_mats_lbl),
        (BagFilter::Gear, 94, 40, s.bag_gear_lbl),
    ];
    for (flt, fx, fw, lbl) in filters {
        let is_act = state.bag_filter == flt;
        draw_button(
            fb,
            fx,
            42,
            fw,
            11,
            lbl,
            if is_act {
                palette::DENIM_COZY
            } else {
                palette::PARCHMENT_MID
            },
            if is_act {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetBagFilter(flt),
        );
    }

    // Header right indicator / pagination
    let per_page = 18usize;
    let total_count = match state.bag_filter {
        BagFilter::Fish => state.save.basket.len(),
        BagFilter::Mats => crafting::MATERIALS.len(),
        BagFilter::Gear => state.unlocked_gear_list().len(),
    };
    let total_pages = total_count.div_ceil(per_page).max(1);
    let page = state.bag_page.min(total_pages - 1);

    if total_pages > 1 {
        draw_button(
            fb,
            138,
            42,
            12,
            11,
            "<",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::CycleBagPage(-1),
        );
        let pg = format!("{}/{}", page + 1, total_pages);
        let pw = font::measure_text(&pg);
        font::draw_text(
            fb,
            151 + ((21 - pw) / 2).max(0),
            44,
            &pg,
            palette::BARK_DARK,
        );
        draw_button(
            fb,
            174,
            42,
            12,
            11,
            ">",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::CycleBagPage(1),
        );
    } else {
        let count_lbl = match state.bag_filter {
            BagFilter::Fish => format!("{}/{}", state.save.basket.len(), state.basket_capacity()),
            BagFilter::Mats => {
                let sum: u32 = crafting::MATERIALS
                    .iter()
                    .map(|m| state.material_count(m.id))
                    .sum();
                format!("x{}", sum)
            }
            BagFilter::Gear => format!(
                "{}/{}",
                state.unlocked_gear_list().len(),
                crafting::GEAR_ITEMS.len()
            ),
        };
        let cw = font::measure_text(&count_lbl);
        font::draw_text(fb, 184 - cw, 44, &count_lbl, palette::BARK_DARK);
    }

    // Left 6x3 RPG Icon Grid (18 slots, 27x26 each, 2px gap -> x=10..182, y=56..138)
    let page_start = page * per_page;
    let unlocked_gear = if state.bag_filter == BagFilter::Gear {
        state.unlocked_gear_list()
    } else {
        Vec::new()
    };

    for slot in 0..per_page {
        let col = (slot % 6) as i32;
        let row = (slot / 6) as i32;
        let sx = 10 + col * 29;
        let sy = 56 + row * 28;
        let idx = page_start + slot;

        match state.bag_filter {
            BagFilter::Fish => {
                if let Some(item) = state.save.basket.get(idx) {
                    let selected = idx == state.selected_basket_idx;
                    let is_hot = item.item_id == state.featured_fish_id;
                    let bg = if selected {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::PARCHMENT_MID
                    };
                    fb.fill_rect(sx, sy, 27, 26, bg);
                    fb.stroke_rect(
                        sx,
                        sy,
                        27,
                        26,
                        if selected {
                            palette::INK_PLUM
                        } else if is_hot {
                            palette::AMBER_GOLD
                        } else {
                            palette::CEDAR_BASE
                        },
                    );
                    if selected {
                        fb.stroke_rect(sx + 1, sy + 1, 25, 24, palette::AMBER_GOLD);
                    }

                    let sprite_id = state
                        .cfg
                        .find_item(&item.item_id)
                        .map(|i| i.sprite_id.as_str())
                        .unwrap_or("fish_carp");
                    let sheet = assets.get(sprite_id);
                    let ix = sx + (27 - sheet.frame_width as i32) / 2;
                    let iy = sy + (24 - sheet.frame_height as i32) / 2;
                    fb.blit_sprite(sheet, 0, ix, iy, None);

                    if item.locked {
                        draw_mini_padlock(fb, sx + 2, sy + 2);
                    }
                    if is_hot {
                        fb.fill_rect(sx + 21, sy + 2, 4, 4, palette::AMBER_GOLD);
                        fb.stroke_rect(sx + 21, sy + 2, 4, 4, palette::INK_PLUM);
                    }

                    let is_fish = state
                        .cfg
                        .find_item(&item.item_id)
                        .map(|i| i.is_fish)
                        .unwrap_or(true);
                    if is_fish {
                        let grade = item.effective_grade();
                        let pip_col = match grade {
                            3 => palette::TERRACOTTA,
                            2 => palette::AMBER_GOLD,
                            _ => palette::CEDAR_BASE,
                        };
                        for p in 0..grade as i32 {
                            fb.fill_rect(sx + 3 + p * 4, sy + 22, 3, 2, pip_col);
                        }
                    }

                    hits.push(HitRect::new(sx, sy, 27, 26, UiAction::SelectBasket(idx)));
                } else {
                    fb.fill_rect(sx, sy, 27, 26, palette::CREAM_PAPER);
                    fb.stroke_rect(sx, sy, 27, 26, palette::PARCHMENT_MID);
                    fb.put_pixel(sx + 13, sy + 13, palette::CEDAR_BASE);
                }
            }
            BagFilter::Mats => {
                if let Some(mat) = crafting::MATERIALS.get(idx) {
                    let selected = idx == state.selected_mat_idx;
                    let qty = state.material_count(mat.id);
                    let bg = if selected {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::PARCHMENT_MID
                    };
                    fb.fill_rect(sx, sy, 27, 26, bg);
                    fb.stroke_rect(
                        sx,
                        sy,
                        27,
                        26,
                        if selected {
                            palette::INK_PLUM
                        } else {
                            palette::CEDAR_BASE
                        },
                    );
                    if selected {
                        fb.stroke_rect(sx + 1, sy + 1, 25, 24, palette::AMBER_GOLD);
                    }

                    let sheet = assets.get(mat.sprite_id);
                    let ix = sx + (27 - sheet.frame_width as i32) / 2;
                    let iy = sy + 2;
                    if qty > 0 {
                        fb.blit_sprite(sheet, 0, ix, iy, None);
                    } else {
                        fb.blit_sprite_silhouette(sheet, 0, ix, iy, palette::MUTED_STONE);
                    }
                    let qty_lbl = format!("x{}", qty.min(99));
                    let qw = font::measure_text(&qty_lbl);
                    font::draw_text(
                        fb,
                        sx + 25 - qw,
                        sy + 18,
                        &qty_lbl,
                        if qty > 0 {
                            palette::INK_PLUM
                        } else {
                            palette::MUTED_STONE
                        },
                    );

                    hits.push(HitRect::new(sx, sy, 27, 26, UiAction::SelectMaterial(idx)));
                } else {
                    fb.fill_rect(sx, sy, 27, 26, palette::CREAM_PAPER);
                    fb.stroke_rect(sx, sy, 27, 26, palette::PARCHMENT_MID);
                }
            }
            BagFilter::Gear => {
                if let Some(gear) = unlocked_gear.get(idx) {
                    let selected = idx == state.selected_gear_idx;
                    let equipped = state.is_gear_equipped(gear.id);
                    let bg = if selected {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::PARCHMENT_MID
                    };
                    fb.fill_rect(sx, sy, 27, 26, bg);
                    fb.stroke_rect(
                        sx,
                        sy,
                        27,
                        26,
                        if selected {
                            palette::INK_PLUM
                        } else if equipped {
                            palette::PINE_BASE
                        } else {
                            palette::CEDAR_BASE
                        },
                    );
                    if selected {
                        fb.stroke_rect(sx + 1, sy + 1, 25, 24, palette::AMBER_GOLD);
                    }

                    let sheet = assets.get(gear.sprite_id);
                    let ix = sx + (27 - sheet.frame_width as i32) / 2;
                    let iy = sy + (26 - sheet.frame_height as i32) / 2;
                    fb.blit_sprite(sheet, 0, ix, iy, None);

                    // Category indicator pip bottom-left
                    let cat_col = match gear.category {
                        GearCategory::Charm => palette::AMBER_GOLD,
                        GearCategory::Hat => palette::DENIM_COZY,
                        GearCategory::Bobber => palette::TERRACOTTA,
                        GearCategory::Decor => palette::PINE_BASE,
                    };
                    fb.fill_rect(sx + 2, sy + 21, 4, 3, cat_col);

                    if equipped {
                        fb.fill_rect(sx + 17, sy + 2, 8, 9, palette::SAGE_LEAF);
                        fb.stroke_rect(sx + 17, sy + 2, 8, 9, palette::INK_PLUM);
                        font::draw_text(fb, sx + 19, sy + 3, "E", palette::INK_PLUM);
                    }

                    hits.push(HitRect::new(sx, sy, 27, 26, UiAction::SelectGear(idx)));
                } else {
                    fb.fill_rect(sx, sy, 27, 26, palette::CREAM_PAPER);
                    fb.stroke_rect(sx, sy, 27, 26, palette::PARCHMENT_MID);
                }
            }
        }
    }

    // Vertical divider
    fb.fill_rect(188, 42, 1, 98, palette::CEDAR_BASE);

    // Right RPG Inspector Card (x=193..350, w=157, y=42..140, h=98)
    fb.fill_rect(193, 42, 157, 98, palette::PARCHMENT_MID);
    fb.stroke_rect(193, 42, 157, 98, palette::CEDAR_BASE);

    match state.bag_filter {
        BagFilter::Fish => {
            // Hot Fish banner inside inspector card
            fb.fill_rect(197, 91, 149, 11, palette::AMBER_GOLD);
            fb.stroke_rect(197, 91, 149, 11, palette::INK_PLUM);
            let hot_str = format!(
                "{} {}",
                s.market_hot,
                state.item_display_name(&state.featured_fish_id)
            );
            font::draw_text_clipped(fb, 200, 93, 143, &hot_str, palette::INK_PLUM);

            if let Some(item) = state.save.basket.get(state.selected_basket_idx) {
                let cfg_item = state.cfg.find_item(&item.item_id);
                let sprite_id = cfg_item.map(|i| i.sprite_id.as_str()).unwrap_or("fish_carp");
                let rarity = cfg_item.map(|i| i.rarity.as_str()).unwrap_or("Common");
                let is_fish = cfg_item.map(|i| i.is_fish).unwrap_or(true);
                let grade = item.effective_grade();
                let price = economy::sell_price_with_grade(
                    &item.item_id,
                    grade,
                    &state.featured_fish_id,
                    &state.cfg,
                );
                let is_hot = item.item_id == state.featured_fish_id;

                draw_showcase_box_2x(fb, assets, sprite_id, 0, 197, 46, false);
                if item.locked {
                    draw_mini_padlock(fb, 199, 48);
                }

                let name = state.item_display_name(&item.item_id);
                font::draw_text_clipped(fb, 241, 47, 105, name, palette::INK_PLUM);

                // Weight & Star Grade
                let wt = format!("{}g", item.weight_g);
                font::draw_text(fb, 241, 57, &wt, palette::BARK_DARK);
                if is_fish {
                    let stars = match grade {
                        3 => "***",
                        2 => "**",
                        _ => "*",
                    };
                    let scol = match grade {
                        3 => palette::TERRACOTTA,
                        2 => palette::OAK_WARM,
                        _ => palette::MUTED_STONE,
                    };
                    font::draw_text(fb, 245 + font::measure_text(&wt), 57, stars, scol);
                }

                // Rarity + Value
                font::draw_text_clipped(fb, 241, 67, 56, rarity, rarity_color(rarity));
                let val_str = if is_hot {
                    format!("+{}C!", price)
                } else {
                    format!("{}C", price)
                };
                let vw = font::measure_text(&val_str);
                font::draw_text(
                    fb,
                    346 - vw,
                    67,
                    &val_str,
                    if is_hot {
                        palette::PINE_BASE
                    } else {
                        palette::INK_PLUM
                    },
                );

                // Lock state line
                if item.locked {
                    font::draw_text_clipped(
                        fb,
                        241,
                        77,
                        105,
                        "LOCKED (SAFE)",
                        palette::TERRACOTTA,
                    );
                } else if is_hot {
                    font::draw_text_clipped(fb, 241, 77, 105, "HOT +30% BONUS", palette::PINE_BASE);
                } else {
                    font::draw_text_clipped(fb, 241, 77, 105, "Ready to sell", palette::MUTED_STONE);
                }

                // Row 1 buttons: [LOCK/UNLK] + [SELL 1]
                draw_button(
                    fb,
                    197,
                    105,
                    50,
                    14,
                    if item.locked {
                        s.unlock_btn
                    } else {
                        s.lock_btn
                    },
                    if item.locked {
                        palette::AMBER_GOLD
                    } else {
                        palette::CREAM_PAPER
                    },
                    palette::INK_PLUM,
                    hits,
                    UiAction::ToggleLockFish,
                );
                let sell1_lbl = if item.locked {
                    "LOCKED".to_string()
                } else {
                    format!("{} +{}C", s.sell_one, price)
                };
                draw_button(
                    fb,
                    250,
                    105,
                    96,
                    14,
                    &sell1_lbl,
                    if item.locked {
                        palette::MUTED_STONE
                    } else {
                        palette::OAK_WARM
                    },
                    palette::CREAM_PAPER,
                    hits,
                    UiAction::SellOne,
                );
            } else {
                draw_text_wrapped_2lines(fb, 200, 56, 142, s.empty_basket, palette::MUTED_STONE);
            }

            // Row 2 button: [SELL ALL] (skipping locked fish!)
            let (sell_cnt, sell_total) = state.unlocked_sell_summary();
            let sell_all_lbl = if sell_cnt > 0 {
                format!("{} ({}) +{}C", s.sell_all, sell_cnt, sell_total)
            } else if !state.save.basket.is_empty() {
                "ALL FISH LOCKED".to_string()
            } else {
                s.sell_all.to_string()
            };
            draw_button(
                fb,
                197,
                122,
                149,
                14,
                &sell_all_lbl,
                if sell_cnt > 0 {
                    palette::SAGE_LEAF
                } else {
                    palette::MUTED_STONE
                },
                palette::INK_PLUM,
                hits,
                UiAction::SellAll,
            );
        }
        BagFilter::Mats => {
            let idx = state
                .selected_mat_idx
                .min(crafting::MATERIALS.len().saturating_sub(1));
            if let Some(mat) = crafting::MATERIALS.get(idx) {
                let qty = state.material_count(mat.id);
                draw_showcase_box_2x(fb, assets, mat.sprite_id, 0, 197, 46, qty == 0);
                font::draw_text_clipped(fb, 241, 48, 105, mat.name(state.locale), palette::INK_PLUM);
                font::draw_text(
                    fb,
                    241,
                    59,
                    &format!("Owned: x{}", qty),
                    if qty > 0 {
                        palette::PINE_BASE
                    } else {
                        palette::MUTED_STONE
                    },
                );
                draw_text_wrapped_2lines(
                    fb,
                    198,
                    92,
                    146,
                    if qty > 0 {
                        mat.hint(state.locale)
                    } else {
                        s.empty_mats
                    },
                    palette::BARK_DARK,
                );
                draw_button(
                    fb,
                    197,
                    121,
                    149,
                    15,
                    s.open_craft_btn,
                    palette::SAGE_LEAF,
                    palette::INK_PLUM,
                    hits,
                    UiAction::SetMarketSubView(MarketSubView::Craft),
                );
            }
        }
        BagFilter::Gear => {
            if let Some(gear) = unlocked_gear.get(state.selected_gear_idx) {
                let equipped = state.is_gear_equipped(gear.id);
                let anim_f = ((state.anim_time * 2.0) as usize) % 2;
                draw_showcase_box_2x(fb, assets, gear.sprite_id, anim_f, 197, 46, false);

                font::draw_text_clipped(
                    fb,
                    241,
                    47,
                    105,
                    gear.name(state.locale),
                    palette::INK_PLUM,
                );

                // Category badge + Equipped badge
                let cat_lbl = gear.category.short_tag(state.locale);
                let cw = font::measure_text(cat_lbl) + 6;
                fb.fill_rect(241, 57, cw, 10, palette::SAND_HIGHLIGHT);
                fb.stroke_rect(241, 57, cw, 10, palette::CEDAR_BASE);
                font::draw_text(fb, 244, 59, cat_lbl, palette::BARK_DARK);
                if equipped {
                    font::draw_text(fb, 245 + cw, 59, s.equipped_lbl, palette::PINE_BASE);
                }

                draw_text_wrapped_2lines(fb, 198, 92, 146, gear.desc(state.locale), palette::BARK_DARK);

                let removable = matches!(gear.category, GearCategory::Charm | GearCategory::Decor);
                let (btn_lbl, btn_bg, btn_fg) = if equipped && removable {
                    (s.unequip_btn, palette::TERRACOTTA, palette::CREAM_PAPER)
                } else if equipped {
                    (s.equipped_lbl, palette::SAND_HIGHLIGHT, palette::PINE_BASE)
                } else {
                    (s.equip, palette::SAGE_LEAF, palette::INK_PLUM)
                };
                draw_button(
                    fb,
                    197,
                    121,
                    149,
                    15,
                    btn_lbl,
                    btn_bg,
                    btn_fg,
                    hits,
                    UiAction::EquipGear(gear.id.to_string()),
                );
            } else {
                draw_text_wrapped_2lines(
                    fb,
                    200,
                    58,
                    142,
                    "Craft Charms, Hats, Floats & Dock Decor!",
                    palette::MUTED_STONE,
                );
            }
        }
    }
}

fn render_market_craft_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Left category filter row (y=42..53)
    let cats = [
        (CraftCategory::Bait, 10, 56, s.craft_bait_lbl),
        (CraftCategory::Charm, 68, 58, s.craft_charm_lbl),
        (CraftCategory::Style, 128, 58, s.craft_style_lbl),
    ];
    for (cat, cx, cw, lbl) in cats {
        let is_act = state.craft_filter == cat;
        draw_button(
            fb,
            cx,
            42,
            cw,
            11,
            lbl,
            if is_act {
                palette::DENIM_COZY
            } else {
                palette::PARCHMENT_MID
            },
            if is_act {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetCraftFilter(cat),
        );
    }

    let recipes = crafting::recipes_for_category(state.craft_filter);
    let visible = 4usize;
    let max_scroll = recipes.len().saturating_sub(visible);
    let scroll = state.craft_scroll.min(max_scroll);
    let sel_idx = state.selected_recipe_idx.min(recipes.len().saturating_sub(1));
    let row_w = if recipes.len() > visible { 160 } else { 176 };

    for slot in 0..visible {
        let idx = scroll + slot;
        let Some(rcp) = recipes.get(idx) else {
            break;
        };
        let ry = 56 + (slot as i32) * 21;
        let selected = idx == sel_idx;
        let owned = match rcp.output {
            CraftOutput::Gear { gear_id } => state.is_gear_unlocked(gear_id),
            CraftOutput::Bait { .. } => false,
        };
        let ready = state.can_craft(rcp.id);

        fb.fill_rect(
            10,
            ry,
            row_w,
            19,
            if selected {
                palette::SAND_HIGHLIGHT
            } else {
                palette::PARCHMENT_MID
            },
        );
        fb.stroke_rect(
            10,
            ry,
            row_w,
            19,
            if selected {
                palette::INK_PLUM
            } else {
                palette::CEDAR_BASE
            },
        );

        let sheet = assets.get(rcp.sprite_id);
        let ix = 12 + (16 - sheet.frame_width as i32) / 2;
        let iy = ry + (19 - sheet.frame_height as i32) / 2;
        fb.blit_sprite(sheet, 0, ix, iy, None);

        font::draw_text_clipped(
            fb,
            30,
            ry + 2,
            row_w - 30,
            rcp.name(state.locale),
            palette::INK_PLUM,
        );

        let (sub_txt, sub_col) = if owned {
            let eq = match rcp.output {
                CraftOutput::Gear { gear_id } => state.is_gear_equipped(gear_id),
                _ => false,
            };
            (
                if eq { s.equipped_lbl } else { s.owned_lbl }.to_string(),
                palette::PINE_BASE,
            )
        } else if ready {
            ("READY!".to_string(), palette::PINE_BASE)
        } else {
            let parts: Vec<String> = rcp
                .ingredients
                .iter()
                .map(|(mid, need)| {
                    let have = state.material_count(mid);
                    let short = crafting::find_material(mid)
                        .map(|m| m.name(state.locale))
                        .unwrap_or(mid);
                    let first_word = short.split_whitespace().next().unwrap_or(short);
                    format!("{}/{} {}", have, need, first_word)
                })
                .collect();
            (parts.join(" "), palette::MUTED_STONE)
        };
        font::draw_text_clipped(fb, 30, ry + 11, row_w - 30, &sub_txt, sub_col);

        if ready {
            fb.fill_rect(10 + row_w - 7, ry + 3, 4, 4, palette::SAGE_LEAF);
            fb.stroke_rect(10 + row_w - 7, ry + 3, 4, 4, palette::INK_PLUM);
        } else if owned {
            fb.fill_rect(10 + row_w - 7, ry + 3, 4, 4, palette::AMBER_GOLD);
            fb.stroke_rect(10 + row_w - 7, ry + 3, 4, 4, palette::INK_PLUM);
        }

        hits.push(HitRect::new(10, ry, row_w, 19, UiAction::SelectRecipe(idx)));
    }

    if recipes.len() > visible {
        draw_button(
            fb,
            172,
            56,
            14,
            18,
            "^",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollCraft(-1),
        );
        draw_button(
            fb,
            172,
            120,
            14,
            18,
            "v",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollCraft(1),
        );
    }

    // Divider
    fb.fill_rect(188, 42, 1, 98, palette::CEDAR_BASE);

    // Right Workbench Inspector Card (x=193..350, w=157, y=42..140, h=98)
    fb.fill_rect(193, 42, 157, 98, palette::PARCHMENT_MID);
    fb.stroke_rect(193, 42, 157, 98, palette::CEDAR_BASE);

    if let Some(rcp) = recipes.get(sel_idx) {
        let anim_f = ((state.anim_time * 2.0) as usize) % 2;
        draw_showcase_box_2x(fb, assets, rcp.sprite_id, anim_f, 197, 46, false);

        font::draw_text_clipped(fb, 241, 47, 105, rcp.name(state.locale), palette::INK_PLUM);
        draw_text_wrapped_2lines(fb, 241, 58, 105, rcp.desc(state.locale), palette::BARK_DARK);

        // Ingredient requirements list (y=91, y=105)
        for (i, (mat_id, need)) in rcp.ingredients.iter().take(2).enumerate() {
            let iy = 91 + (i as i32) * 14;
            let have = state.material_count(mat_id);
            let ok = have >= *need;
            fb.fill_rect(197, iy, 149, 12, palette::CREAM_PAPER);
            fb.stroke_rect(197, iy, 149, 12, palette::CEDAR_BASE);

            fb.fill_rect(
                200,
                iy + 3,
                5,
                6,
                if ok {
                    palette::SAGE_LEAF
                } else {
                    palette::TERRACOTTA
                },
            );
            let mname = crafting::find_material(mat_id)
                .map(|m| m.name(state.locale))
                .unwrap_or(mat_id);
            font::draw_text_clipped(fb, 208, iy + 3, 102, mname, palette::INK_PLUM);
            let ratio = format!("{}/{}", have, need);
            let rw = font::measure_text(&ratio);
            font::draw_text(
                fb,
                343 - rw,
                iy + 3,
                &ratio,
                if ok {
                    palette::PINE_BASE
                } else {
                    palette::TERRACOTTA
                },
            );
        }

        // Bottom CTA button: [CRAFT] or [EQUIP]/[EQUIPPED] if permanent gear is already unlocked
        match rcp.output {
            CraftOutput::Gear { gear_id } if state.is_gear_unlocked(gear_id) => {
                let equipped = state.is_gear_equipped(gear_id);
                draw_button(
                    fb,
                    197,
                    121,
                    149,
                    15,
                    if equipped { s.equipped_lbl } else { s.equip },
                    if equipped {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::SAGE_LEAF
                    },
                    if equipped {
                        palette::PINE_BASE
                    } else {
                        palette::INK_PLUM
                    },
                    hits,
                    UiAction::EquipGear(gear_id.to_string()),
                );
            }
            _ => {
                let ready = state.can_craft(rcp.id);
                draw_button(
                    fb,
                    197,
                    121,
                    149,
                    15,
                    s.craft_btn,
                    if ready {
                        palette::AMBER_GOLD
                    } else {
                        palette::MUTED_STONE
                    },
                    palette::INK_PLUM,
                    hits,
                    UiAction::CraftRecipe(rcp.id.to_string()),
                );
            }
        }
    }
}

fn render_market_shop_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Full-width spacious Shop: Left = All 4 Baits stacked (x=10..176), Right = Rod/Boat/Basket Upgrades (x=184..350)
    let bait_specs: [(&str, &str, String, UiAction, u32); 4] = [
        (
            "bait_worm",
            s.bait_worm,
            format!(
                "{}C/{} -10%t",
                state.cfg.bait_worm_pack_price, state.cfg.bait_worm_pack_qty
            ),
            UiAction::BuyWorm,
            state.cfg.bait_worm_pack_price,
        ),
        (
            "bait_moss",
            s.bait_moss,
            format!(
                "{}C/{} +20%g",
                state.cfg.bait_moss_pack_price, state.cfg.bait_moss_pack_qty
            ),
            UiAction::BuyMoss,
            state.cfg.bait_moss_pack_price,
        ),
        (
            "bait_firefly",
            s.bait_firefly,
            format!(
                "{}C/{} +25%L",
                state.cfg.bait_firefly_pack_price, state.cfg.bait_firefly_pack_qty
            ),
            UiAction::BuyFirefly,
            state.cfg.bait_firefly_pack_price,
        ),
        (
            "bait_star",
            s.bait_star,
            format!("{}C +35%L", state.cfg.bait_star_price),
            UiAction::BuyStar,
            state.cfg.bait_star_price,
        ),
    ];

    for (idx, (bait_id, bait_name, bait_sub, buy_act, bait_cost)) in bait_specs.iter().enumerate() {
        let ry = 43 + (idx as i32) * 25;
        let qty = state.bait_count(bait_id);
        let equipped = state.save.equipped_bait == *bait_id;

        fb.fill_rect(10, ry, 166, 22, palette::PARCHMENT_MID);
        fb.stroke_rect(
            10,
            ry,
            166,
            22,
            if equipped {
                palette::PINE_BASE
            } else {
                palette::CEDAR_BASE
            },
        );
        fb.blit_sprite(assets.get(bait_id), 0, 13, ry + 3, None);
        font::draw_text_clipped(
            fb,
            31,
            ry + 3,
            79,
            &format!("{} x{}", bait_name, qty),
            palette::INK_PLUM,
        );
        font::draw_text_clipped(fb, 31, ry + 12, 79, bait_sub, palette::MUTED_STONE);

        let afford_bait = state.save.coins >= *bait_cost;
        draw_button(
            fb,
            112,
            ry + 4,
            30,
            14,
            s.buy,
            if afford_bait {
                palette::AMBER_GOLD
            } else {
                palette::MUTED_STONE
            },
            palette::INK_PLUM,
            hits,
            buy_act.clone(),
        );
        let next_equip = if equipped { "none" } else { *bait_id };
        draw_button(
            fb,
            144,
            ry + 4,
            29,
            14,
            if equipped { s.active } else { s.equip },
            if equipped {
                palette::SAGE_LEAF
            } else {
                palette::CREAM_PAPER
            },
            palette::INK_PLUM,
            hits,
            UiAction::EquipBait(next_equip.to_string()),
        );
    }

    fb.fill_rect(180, 43, 1, 97, palette::CEDAR_BASE);

    // Right Column: Rod (Lv.1..5), Boat (Lv.1..3), Basket (Lv.1..3)
    // 1. Rod Upgrade Card (y=43..73)
    fb.fill_rect(185, 43, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 43, 165, 30, palette::CEDAR_BASE);
    if let Some(next_rod) = state.cfg.next_rod(state.save.rod_level) {
        let rname = match state.locale {
            crate::core::i18n::Locale::En => &next_rod.name_en,
            crate::core::i18n::Locale::Id => &next_rod.name_id,
        };
        font::draw_text_clipped(fb, 189, 47, 117, rname, palette::INK_PLUM);
        let luck_p = (next_rod.base_luck * 100.0).round() as u32;
        let sub = if luck_p > 0 {
            format!("{}C {:.1}x +{}%L", next_rod.cost, next_rod.speed_multiplier, luck_p)
        } else {
            format!("{}C ({:.2}x Spd)", next_rod.cost, next_rod.speed_multiplier)
        };
        font::draw_text_clipped(fb, 189, 59, 117, &sub, palette::BARK_DARK);
        let afford = state.save.coins >= next_rod.cost;
        draw_button(
            fb,
            309,
            50,
            37,
            16,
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
        let rname = match state.locale {
            crate::core::i18n::Locale::En => &cur.name_en,
            crate::core::i18n::Locale::Id => &cur.name_id,
        };
        let mw = font::measure_text(s.max_lvl);
        font::draw_text_clipped(fb, 189, 54, 151 - mw, rname, palette::INK_PLUM);
        font::draw_text(fb, 344 - mw, 54, s.max_lvl, palette::PINE_BASE);
    }

    // 2. Boat Upgrade Card (y=76..106)
    fb.fill_rect(185, 76, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 76, 165, 30, palette::CEDAR_BASE);
    if let Some(next_boat) = state.cfg.next_boat(state.save.boat_level) {
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &next_boat.name_en,
            crate::core::i18n::Locale::Id => &next_boat.name_id,
        };
        font::draw_text_clipped(fb, 189, 80, 117, bname, palette::INK_PLUM);
        let luck_p = (next_boat.base_luck * 100.0).round() as u32;
        let sub = if next_boat.speed_multiplier > 1.01 {
            format!(
                "{}C {:.2}x +{}%L",
                next_boat.cost, next_boat.speed_multiplier, luck_p
            )
        } else {
            let wt_p = (next_boat.weight_bonus * 100.0).round() as u32;
            format!("{}C +{}%L +{}%g", next_boat.cost, luck_p, wt_p)
        };
        font::draw_text_clipped(fb, 189, 92, 117, &sub, palette::BARK_DARK);
        let afford = state.save.coins >= next_boat.cost;
        draw_button(
            fb,
            309,
            83,
            37,
            16,
            s.buy,
            if afford {
                palette::SAGE_LEAF
            } else {
                palette::MUTED_STONE
            },
            palette::INK_PLUM,
            hits,
            UiAction::BuyBoat,
        );
    } else {
        let cur = state.cfg.boat_for_level(state.save.boat_level);
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &cur.name_en,
            crate::core::i18n::Locale::Id => &cur.name_id,
        };
        let mw = font::measure_text(s.max_lvl);
        font::draw_text_clipped(fb, 189, 87, 151 - mw, bname, palette::INK_PLUM);
        font::draw_text(fb, 344 - mw, 87, s.max_lvl, palette::PINE_BASE);
    }

    // 3. Basket Upgrade Card (y=109..139)
    fb.fill_rect(185, 109, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 109, 165, 30, palette::CEDAR_BASE);
    if let Some(next_b) = state.cfg.next_basket(state.save.basket_level) {
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &next_b.name_en,
            crate::core::i18n::Locale::Id => &next_b.name_id,
        };
        font::draw_text_clipped(fb, 189, 113, 117, bname, palette::INK_PLUM);
        font::draw_text_clipped(
            fb,
            189,
            125,
            117,
            &format!("{}C (Cap {})", next_b.cost, next_b.capacity),
            palette::BARK_DARK,
        );
        let afford = state.save.coins >= next_b.cost;
        draw_button(
            fb,
            309,
            116,
            37,
            16,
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
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &cur.name_en,
            crate::core::i18n::Locale::Id => &cur.name_id,
        };
        let mw = font::measure_text(s.max_lvl);
        font::draw_text_clipped(fb, 189, 120, 151 - mw, bname, palette::INK_PLUM);
        font::draw_text(fb, 344 - mw, 120, s.max_lvl, palette::PINE_BASE);
    }
}

fn render_market_orders_pane(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Full-width spacious Daily Fishing Orders (340px wide, 3 cards)
    for (idx, ord) in state.save.daily_orders.iter().take(3).enumerate() {
        let cy = 43 + (idx as i32) * 33;
        let bg = if ord.is_claimable() {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(10, cy, 340, 30, bg);
        fb.stroke_rect(10, cy, 340, 30, palette::CEDAR_BASE);

        let goal = match &ord.kind {
            DailyOrderKind::CatchSpecies { item_id } => {
                format!("Catch {}x {}", ord.target, state.item_display_name(item_id))
            }
            DailyOrderKind::CatchTrophyOrRare => "Catch 1x 2*+ Trophy or Rare Fish".to_string(),
            DailyOrderKind::CatchAnyOrHook { require_perfect } => {
                if *require_perfect {
                    "Land 1x Quick-Hook (!) Catch".to_string()
                } else {
                    format!("Catch {}x River Fish", ord.target)
                }
            }
        };
        font::draw_text_clipped(fb, 16, cy + 4, 244, &goal, palette::INK_PLUM);

        // Wide progress bar (x=16..156, h=5)
        fb.fill_rect(16, cy + 14, 140, 5, palette::DEEP_SLATE);
        let ratio = (ord.progress as f64 / ord.target.max(1) as f64).clamp(0.0, 1.0);
        let fill_w = (138.0 * ratio).round() as i32;
        if fill_w > 0 {
            let fcol = if ord.claimed || ord.progress >= ord.target {
                palette::SAGE_LEAF
            } else {
                palette::AMBER_GOLD
            };
            fb.fill_rect(17, cy + 15, fill_w, 3, fcol);
        }
        font::draw_text(
            fb,
            162,
            cy + 13,
            &format!("{}/{}", ord.progress, ord.target),
            palette::BARK_DARK,
        );

        let bait_short = match ord.reward_bait_id.as_str() {
            "bait_moss" => s.bait_moss,
            "bait_firefly" => s.bait_firefly,
            "bait_star" => s.bait_star,
            _ => s.bait_worm,
        };
        let reward = format!(
            "+{}C  +{} {}  +1 Pearl",
            ord.reward_coins, ord.reward_bait_qty, bait_short
        );
        font::draw_text_clipped(fb, 16, cy + 21, 250, &reward, palette::PINE_BASE);

        if ord.claimed {
            let dw = font::measure_text(s.done_lbl);
            font::draw_text(fb, 342 - dw, cy + 12, s.done_lbl, palette::PINE_BASE);
        } else if ord.is_claimable() {
            draw_button(
                fb,
                286,
                cy + 7,
                56,
                16,
                s.claim_btn,
                palette::AMBER_GOLD,
                palette::INK_PLUM,
                hits,
                UiAction::ClaimDailyOrder(idx),
            );
        } else {
            fb.fill_rect(286, cy + 7, 56, 16, palette::CREAM_PAPER);
            fb.stroke_rect(286, cy + 7, 56, 16, palette::CEDAR_BASE);
            let p_str = format!("{}/{}", ord.progress, ord.target);
            let pw = font::measure_text(&p_str);
            font::draw_text(
                fb,
                286 + ((56 - pw) / 2).max(2),
                cy + 12,
                &p_str,
                palette::MUTED_STONE,
            );
        }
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

    // Per-Biome Fishpedia filter pills (keeps base-game vs extra/DLC species neatly separated)
    for (idx, b) in biome::BIOMES.iter().enumerate() {
        let bx = 10 + (idx as i32) * 71;
        let bw = 70;
        let active = state.log_biome_filter == b.id;
        let disc = state.discovered_fish_in_biome(b.id);
        let tot = state.total_fish_in_biome(b.id);
        let lbl = format!("{} {}/{}", b.short_name(state.locale), disc, tot);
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
        fb.fill_rect(bx, 27, bw, 11, bg);
        fb.stroke_rect(bx, 27, bw, 11, palette::INK_PLUM);
        let tw = font::measure_text(&lbl);
        let tx = bx + ((bw - tw) / 2).max(2);
        font::draw_text_clipped(fb, tx, 29, bw - 2, &lbl, fg);
        hits.push(HitRect::new(bx, 27, bw, 11, UiAction::SetLogBiome(b.id)));
    }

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

    let log_items = state.log_items_for_filter();
    let start = page * 6;
    for (idx, item) in log_items.into_iter().skip(start).take(6).enumerate() {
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

    font::draw_text(fb, 218, 41, s.scale_lbl, palette::INK_PLUM);
    for sc in 1..=3u32 {
        let bx = 262 + (sc as i32 - 1) * 29;
        let active = state.save.settings.scale == sc;
        draw_button(
            fb,
            bx,
            38,
            26,
            13,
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

    font::draw_text(fb, 218, 56, s.time_lbl, palette::INK_PLUM);
    let tm_lbl = match state.save.settings.time_mode.as_str() {
        "day" => s.time_day,
        "evening" => s.time_eve,
        "night" => s.time_night,
        _ => s.time_auto,
    };
    draw_button(
        fb,
        262,
        53,
        84,
        13,
        tm_lbl,
        palette::DENIM_COZY,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleTimeMode,
    );

    font::draw_text(fb, 218, 71, s.weather_lbl, palette::INK_PLUM);
    let wthr_lbl = match state.save.settings.weather_mode.as_str() {
        "sunny" => s.wthr_sun,
        "breezy" => s.wthr_brz,
        "rain" => s.wthr_rain,
        "misty" => s.wthr_mist,
        _ => s.wthr_auto,
    };
    draw_button(
        fb,
        262,
        68,
        84,
        13,
        wthr_lbl,
        palette::OAK_WARM,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleWeatherMode,
    );

    font::draw_text(fb, 218, 86, s.top_lbl, palette::INK_PLUM);
    let top_on = state.save.settings.always_on_top;
    draw_button(
        fb,
        292,
        83,
        54,
        13,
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

    font::draw_text(fb, 218, 101, "Notch:", palette::INK_PLUM);
    let notch_on = state.save.settings.notch_auto_hide && state.save.settings.dock_edge.is_docked();
    let notch_lbl = format!(
        "{} {}",
        if notch_on { "AUTO" } else { "PIN" },
        state.save.settings.dock_edge.short_tag()
    );
    draw_button(
        fb,
        262,
        98,
        84,
        13,
        &notch_lbl,
        if notch_on {
            palette::SAGE_LEAF
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleNotchAutoHide,
    );

    fb.fill_rect(218, 115, 130, 25, palette::PARCHMENT_MID);
    fb.stroke_rect(218, 115, 130, 25, palette::CEDAR_BASE);
    font::draw_text_clipped(
        fb,
        222,
        119,
        122,
        &format!(
            "{}:{}m | {}:{}",
            s.mins_lbl,
            state.save.stats.total_focus_minutes,
            s.sessions_lbl,
            state.save.stats.completed_sessions
        ),
        palette::INK_PLUM,
    );
    font::draw_text_clipped(
        fb,
        222,
        129,
        122,
        &format!(
            "Hook:{} | Frog:{}",
            state.save.stats.perfect_hooks, state.save.stats.frog_blessings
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
    font::draw_text_clipped(
        fb,
        30,
        163,
        104,
        &format!("{} {}", state.timer.display_clock(), phase_lbl),
        palette::INK_PLUM,
    );

    // Compact Weather / Frenzy pill top-right of companion card
    let (tag, tag_bg, tag_fg) = if state.is_frenzy_active() {
        ("FRZY", palette::AMBER_GOLD, palette::INK_PLUM)
    } else {
        (
            state.effective_weather().short_tag(),
            palette::PARCHMENT_MID,
            palette::BARK_DARK,
        )
    };
    fb.fill_rect(138, 160, 32, 12, tag_bg);
    fb.stroke_rect(138, 160, 32, 12, palette::CEDAR_BASE);
    let tw = font::measure_text(tag);
    font::draw_text(fb, 138 + ((32 - tw) / 2).max(2), 163, tag, tag_fg);

    let luck_pct = (state.total_base_luck() * 100.0).round() as u32;
    let bait_lbl = match state.save.equipped_bait.as_str() {
        "bait_worm" => format!("{}({})", s.bait_worm, state.bait_count("bait_worm")),
        "bait_moss" => format!("{}({})", s.bait_moss, state.bait_count("bait_moss")),
        "bait_firefly" => format!("{}({})", s.bait_firefly, state.bait_count("bait_firefly")),
        "bait_star" => format!("{}({})", s.bait_star, state.bait_count("bait_star")),
        _ => s.bait_none.to_string(),
    };
    let spot_short = state.active_biome().def().short_name(state.locale);
    font::draw_text_clipped(
        fb,
        10,
        180,
        160,
        &format!(
            "R{} B{} | {} | +{}%",
            state.save.rod_level, state.save.boat_level, spot_short, luck_pct
        ),
        palette::BARK_DARK,
    );
    let bait_line = if state.save.frog_blessing_catches > 0 {
        format!("Bait:{} | F:{}x", bait_lbl, state.save.frog_blessing_catches)
    } else if state.save.equipped_charm != "none" && !state.save.equipped_charm.is_empty() {
        let cname = crafting::find_gear(&state.save.equipped_charm)
            .map(|g| g.name(state.locale))
            .unwrap_or("Charm");
        format!("Bait:{} | {}", bait_lbl, cname)
    } else {
        format!("Bait: {}", bait_lbl)
    };
    font::draw_text_clipped(
        fb,
        10,
        191,
        160,
        &bait_line,
        if state.save.frog_blessing_catches > 0 {
            palette::PINE_BASE
        } else {
            palette::CEDAR_BASE
        },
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
        } else if state.is_frenzy_active() {
            "River Frenzy! 1.5x Spd"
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
        UiAction::SetMarketSubView(sub) => {
            state.market_sub_view = sub;
        }
        UiAction::SetBagFilter(flt) => {
            state.bag_filter = flt;
            state.bag_page = 0;
        }
        UiAction::CycleBagPage(delta) => {
            let total_count = match state.bag_filter {
                BagFilter::Fish => state.save.basket.len(),
                BagFilter::Mats => crafting::MATERIALS.len(),
                BagFilter::Gear => state.unlocked_gear_list().len(),
            };
            let pages = total_count.div_ceil(18).max(1) as i32;
            state.bag_page = ((state.bag_page as i32 + delta).rem_euclid(pages)) as usize;
        }
        UiAction::SelectMaterial(idx) => {
            if idx < crafting::MATERIALS.len() {
                state.selected_mat_idx = idx;
            }
        }
        UiAction::SelectGear(idx) => {
            if idx < state.unlocked_gear_list().len() {
                state.selected_gear_idx = idx;
            }
        }
        UiAction::ToggleLockFish => {
            state.toggle_lock_selected_fish();
        }
        UiAction::EquipGear(gear_id) => {
            state.equip_or_toggle_gear(&gear_id);
        }
        UiAction::SetCraftFilter(cat) => {
            state.craft_filter = cat;
            state.selected_recipe_idx = 0;
            state.craft_scroll = 0;
        }
        UiAction::SelectRecipe(idx) => {
            let count = crafting::recipes_for_category(state.craft_filter).len();
            if idx < count {
                state.selected_recipe_idx = idx;
            }
        }
        UiAction::ScrollCraft(delta) => {
            let count = crafting::recipes_for_category(state.craft_filter).len();
            let max_scroll = count.saturating_sub(4);
            let next = (state.craft_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.craft_scroll = next as usize;
        }
        UiAction::CraftRecipe(recipe_id) => {
            state.craft_recipe(&recipe_id);
        }
        UiAction::CycleShopBait(delta) => state.cycle_shop_bait(delta),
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
            if state.save.basket.get(idx).map(|i| i.locked).unwrap_or(false) {
                state.set_toast("Fish is LOCKED! Unlock first.");
            } else if let Some((item, coins)) =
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
                state.bag_page = 0;
                let kept = state.save.basket.len();
                if kept > 0 {
                    state.set_toast(format!("Sold {} (+{}C), kept {} locked!", cnt, coins, kept));
                } else {
                    state.set_toast(format!("Sold {} items +{}C!", cnt, coins));
                }
                state.dirty_save = true;
            } else if !state.save.basket.is_empty() {
                state.set_toast("All fish in bag are locked!");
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
        UiAction::BuyMoss => {
            if economy::buy_moss_pack(&mut state.save, &state.cfg) {
                state.set_toast("Bought +3 Moss Crumb");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyFirefly => {
            if economy::buy_firefly_pack(&mut state.save, &state.cfg) {
                state.set_toast("Bought +2 Glow Firefly");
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
        UiAction::BuyBoat => {
            if economy::buy_next_boat(&mut state.save, &state.cfg) {
                state.external_sparkle_timer = 2.0;
                state.set_toast(format!("Upgraded Boat Lv.{}!", state.save.boat_level));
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
        UiAction::ClaimDailyOrder(idx) => {
            state.claim_daily_order(idx);
        }
        UiAction::SetScale(sc) => state.set_scale(sc),
        UiAction::CycleTimeMode => state.cycle_time_mode(),
        UiAction::CycleWeatherMode => state.cycle_weather_mode(),
        UiAction::ToggleAlwaysOnTop => state.toggle_always_on_top(),
        UiAction::ToggleNotchAutoHide => state.toggle_notch_auto_hide(),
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
        UiAction::ClickFrog => {
            state.click_frog();
        }
        UiAction::CycleLogPage(delta) => {
            state.cycle_log_page(delta);
        }
        UiAction::SelectWorldBiome(biome) => {
            state.world_selected_biome = biome;
        }
        UiAction::SailBiome(biome) => {
            state.sail_to_biome(biome);
        }
        UiAction::UnlockBiome(biome) => {
            state.try_unlock_biome(biome);
        }
        UiAction::SetLogBiome(biome) => {
            state.set_log_biome_filter(biome);
        }
    }
    cmds
}
