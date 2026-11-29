use crate::assets::AssetBank;
use crate::core::biome::{self, BiomeId};
use crate::core::crafting::{self, CraftCategory, CraftOutput, GearCategory};
use crate::core::economy;
use crate::core::fishing::FishingPhase;
use crate::core::i18n;
use crate::core::state::{
    ActiveTab, BagSubView, DailyOrderKind, FocusSubView, GameState, SessionHaulSummary,
    SetupSubView, ShopSubView, UiMode, WardrobeTab, WorldSubView,
};
use crate::core::timer::TimerMode;
use crate::core::wardrobe::{self, OutfitFilter, WardrobeSlot};
use crate::renderer::account_ui;
use crate::renderer::font;
use crate::renderer::notch_ui;
use crate::renderer::palette;
use crate::renderer::scene;
use crate::renderer::wardrobe as wardrobe_gfx;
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
    SetWorldSubView(WorldSubView),
    OpenBiomeDex(BiomeId),
    SetBagSubView(BagSubView),
    SetShopSubView(ShopSubView),
    SetSetupSubView(SetupSubView),
    OpenAccountSetup,
    OpenBaitShop,
    OpenOutfitBoutique,
    TestAudioChime,
    CycleBagPage(i32),
    SelectMaterial(usize),
    #[allow(dead_code)]
    SelectGear(usize),
    ToggleLockFish,
    EquipGear(String),
    SetWardrobeTab(WardrobeTab),
    ScrollWardrobe(i32),
    CycleWardrobePose,
    RandomizeWardrobe,
    SetOutfitFilter(OutfitFilter),
    SelectOutfitItem(usize),
    ScrollOutfit(i32),
    BuyWardrobeItem(String),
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
    ToggleSound,
    CycleAmbientVolume,
    CycleSfxVolume,
    ToggleMixerRain,
    ToggleMixerCampfire,
    ToggleMixerBreeze,
    CollectFrogFind,
    ConnectGoogle,
    DisconnectGoogle,
    SyncNow,
    ToggleMockOffline,
    ToggleSyncSetting(SyncSettingKind),
    ToggleAvatarMascot,
    QuickHook,
    ManualCast,
    ClickFrog,
    PetMapleDeer,
    PetMapleFox,
    CycleStatsWeek(i32),
    CycleLogPage(i32),
    SelectWorldBiome(BiomeId),
    CloseWorldSpotCard,
    WorldFrontierHint,
    SailBiome(BiomeId),
    UnlockBiome(BiomeId),
    SetLogBiome(BiomeId),
    DismissSessionHaul,
    OpenHaulBag,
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

    // 5 Pillar Tabs: FOCUS | WORLD | BAG | SHOP | SETUP (all with crisp pixel icons & status dots)
    let bag_dot = if state.any_craftable_recipe() {
        Some(palette::AMBER_GOLD)
    } else {
        None
    };
    let shop_dot = if state.claimable_orders_count() > 0 {
        Some(palette::AMBER_GOLD)
    } else {
        None
    };
    let setup_dot = if state.sync_ui.is_connected() {
        Some(account_ui::sync_status_led_color(&state.sync_ui.status))
    } else {
        None
    };

    let tabs = [
        (ActiveTab::FocusTasks, 6usize, s.tab_focus, 8, 50, None),
        (ActiveTab::World, 10usize, s.tab_world, 60, 50, None),
        (ActiveTab::Bag, 4usize, s.tab_bag, 112, 42, bag_dot),
        (ActiveTab::Shop, 5usize, s.tab_shop, 156, 46, shop_dot),
        (ActiveTab::Setup, 7usize, s.tab_setup, 204, 52, setup_dot),
    ];
    for (tab, icon_idx, label, tx, tw, dot_col) in tabs {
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
        if let Some(dcol) = dot_col {
            fb.fill_rect(tx + tw - 5, 8, 4, 4, dcol);
            fb.stroke_rect(tx + tw - 5, 8, 4, 4, palette::INK_PLUM);
        }
        hits.push(HitRect::new(tx, 7, tw, 15, UiAction::SelectTab(tab)));
    }

    // Coin counter badge in header (x=260..314)
    fb.blit_sprite(icons, 5, 260, 8, None);
    let coins_str = format!("{}", state.save.coins);
    font::draw_text_clipped(fb, 274, 11, 41, &coins_str, palette::BARK_DARK);

    // Quick 1-click Audio Mute/Unmute button top-right (x=318..334)
    let aud_on = state.save.settings.sound_enabled;
    let aud_bg = if aud_on && !state.meeting_stealth_active {
        palette::SAGE_LEAF
    } else if aud_on {
        palette::DENIM_COZY
    } else {
        palette::PARCHMENT_MID
    };
    let aud_icon = if aud_on && !state.meeting_stealth_active {
        11usize
    } else {
        12usize
    };
    fb.fill_rect(318, 7, 16, 15, aud_bg);
    fb.stroke_rect(318, 7, 16, 15, palette::INK_PLUM);
    fb.blit_sprite(icons, aud_icon, 320, 8, None);
    hits.push(HitRect::new(318, 7, 16, 15, UiAction::ToggleSound));

    // [Minimize] button top-right (x=336..352)
    fb.fill_rect(336, 7, 16, 15, palette::TERRACOTTA);
    fb.stroke_rect(336, 7, 16, 15, palette::INK_PLUM);
    fb.blit_sprite(icons, 3, 338, 8, None);
    hits.push(HitRect::new(336, 7, 16, 15, UiAction::ToggleExpand));

    // Active Tab Body (x=8..352, y=28..143) — or cozy Break Session Haul Card when Pomodoro finishes!
    if let Some(haul) = state.active_session_haul() {
        render_session_haul_expanded(fb, assets, state, haul, hits);
    } else {
        match state.active_tab {
            ActiveTab::FocusTasks => render_tab_focus(fb, state, hits),
            ActiveTab::World => render_tab_world(fb, assets, state, hits),
            ActiveTab::Bag => render_tab_bag(fb, assets, state, hits),
            ActiveTab::Shop => render_tab_shop(fb, assets, state, hits),
            ActiveTab::Setup => render_tab_setup(fb, assets, state, hits),
        }
    }

    // 2. Bottom-Left Companion Wooden Status Card (180 x 90 at (0, 150))
    fb.blit_9slice(panel, 0, 150, 180, 90);
    render_companion_card(fb, assets, state, hits);

    // 3. Bottom-Right Live Floating Diorama (180 x 90 at (180, 150) — zero jump on minimize!)
    scene::render_diorama(fb, assets, state, 180, 150, hits, false);
}

fn render_session_haul_expanded(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    haul: &SessionHaulSummary,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);

    // Cozy warm wooden-framed summary card centered inside upper dashboard (x=14..346, y=28..141)
    fb.fill_rect(14, 28, 332, 113, palette::CREAM_PAPER);
    fb.stroke_rect(14, 28, 332, 113, palette::INK_PLUM);
    fb.stroke_rect(15, 29, 330, 111, palette::AMBER_GOLD);

    // Warm Header Ribbon (y=30..47)
    fb.fill_rect(16, 30, 328, 17, palette::OAK_WARM);
    fb.fill_rect(16, 47, 328, 1, palette::INK_PLUM);

    let spf = ((state.anim_time * 4.0) as usize) % 4;
    fb.blit_sprite(assets.get("vfx_sparkle"), spf, 20, 33, None);

    let title = format!("{}m {}", haul.focus_minutes, s.haul_title_suffix);
    font::draw_text_clipped(fb, 34, 35, 286, &title, palette::HONEY_GLOW);

    draw_button(
        fb,
        329,
        32,
        13,
        13,
        "x",
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        UiAction::DismissSessionHaul,
    );

    // Left 2x Showcase Box (Best Catch or Cozy Steaming Coffee Mug)
    let sprite_id = haul.best_sprite_id.as_deref().unwrap_or("decor_coffee");
    let anim_f = ((state.anim_time * 2.0) as usize) % 2;
    draw_showcase_box_2x(fb, assets, sprite_id, anim_f, 24, 54, false);
    if haul.best_fish_name.is_some() && haul.best_grade >= 1 {
        let stars = match haul.best_grade {
            3 => "***",
            2 => "**",
            _ => "*",
        };
        let scol = match haul.best_grade {
            3 => palette::TERRACOTTA,
            2 => palette::OAK_WARM,
            _ => palette::MUTED_STONE,
        };
        let sw = font::measure_text(stars);
        font::draw_text(fb, 24 + ((40 - sw) / 2).max(0), 97, stars, scol);
    }

    // Right Primary Headline Strip (e.g. "4 Ikan, 1 Spesies Baru, +30C")
    fb.fill_rect(72, 54, 264, 22, palette::SAND_HIGHLIGHT);
    fb.stroke_rect(72, 54, 264, 22, palette::CEDAR_BASE);
    let summary_line = if haul.new_species > 0 {
        format!(
            "{} {}, {} {}, +{}C",
            haul.fish_caught, s.haul_fish_lbl, haul.new_species, s.haul_new_lbl, haul.coins_earned
        )
    } else {
        format!(
            "{} {}, +{}C",
            haul.fish_caught, s.haul_fish_lbl, haul.coins_earned
        )
    };
    let slw = font::measure_text(&summary_line);
    font::draw_text_clipped(
        fb,
        72 + ((264 - slw) / 2).max(6),
        62,
        252,
        &summary_line,
        palette::INK_PLUM,
    );

    // Line 2: Highlight Catch (or Calm Waters message if 0 catches)
    if let Some(best_name) = &haul.best_fish_name {
        let stars = match haul.best_grade {
            3 => "***",
            2 => "**",
            _ => "*",
        };
        let best_line = format!(
            "{} {} {} ({}g)",
            s.haul_best_lbl, best_name, stars, haul.best_weight_g
        );
        font::draw_text_clipped(fb, 74, 82, 260, &best_line, palette::BARK_DARK);
    } else {
        font::draw_text_clipped(fb, 74, 82, 260, s.haul_quiet_msg, palette::BARK_DARK);
    }

    // Line 3: Passive Materials + Break Relax Copy
    let sub_line = if haul.materials_dropped > 0 {
        format!(
            "{} +{}  |  {}",
            s.haul_mats_lbl, haul.materials_dropped, s.haul_enjoy_break
        )
    } else {
        s.haul_enjoy_break.to_string()
    };
    font::draw_text_clipped(fb, 74, 96, 260, &sub_line, palette::PINE_BASE);

    // Bottom Row: Live Break Countdown + [NICE!/SIP!] + [OPEN BAG/BUKA TAS]
    let brk_txt = format!("{} {}", s.brk, state.timer.display_clock());
    font::draw_text_clipped(fb, 24, 121, 108, &brk_txt, palette::CEDAR_BASE);

    draw_button(
        fb,
        140,
        116,
        94,
        18,
        s.haul_ok_btn,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::DismissSessionHaul,
    );
    draw_button(
        fb,
        242,
        116,
        94,
        18,
        s.haul_bag_btn,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::OpenHaulBag,
    );
}

fn render_tab_world(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let sub = state.world_sub_view;

    // Level-2 Sub-Tab Bar (y=28..39): [SPOTS] | [FISHPEDIA (disc/tot)] + active spot badge
    let spots_act = sub == WorldSubView::Spots;
    draw_button(
        fb,
        10,
        28,
        96,
        11,
        s.world_spots_lbl,
        if spots_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if spots_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetWorldSubView(WorldSubView::Spots),
    );

    let disc_all = state.discovered_fish_species_count();
    let tot_all = state.total_fish_species_count();
    let dex_lbl = format!("{} ({}/{})", s.world_dex_lbl, disc_all, tot_all);
    draw_button(
        fb,
        110,
        28,
        134,
        11,
        &dex_lbl,
        if !spots_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if !spots_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetWorldSubView(WorldSubView::Fishpedia),
    );

    // Active fishing spot status pill on right (x=250..350)
    let here_lbl = format!("HERE: {}", state.active_biome().def().short_name(state.locale));
    fb.fill_rect(250, 28, 100, 11, palette::PARCHMENT_MID);
    fb.stroke_rect(250, 28, 100, 11, palette::CEDAR_BASE);
    let hw = font::measure_text(&here_lbl);
    font::draw_text_clipped(
        fb,
        250 + ((100 - hw) / 2).max(3),
        30,
        94,
        &here_lbl,
        palette::PINE_BASE,
    );

    match sub {
        WorldSubView::Spots => render_world_spots_pane(fb, assets, state, s, hits),
        WorldSubView::Fishpedia => render_world_fishpedia_pane(fb, assets, state, s, hits),
    }
}

fn render_world_spots_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    crate::renderer::world_map::render_world_spots_map(fb, assets, state, s, hits);
}

fn render_world_fishpedia_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Row 1 (y=42..53): 4 Biome filter pills (left) + biome discovery counter + pagination (right)
    for (idx, b) in biome::BIOMES.iter().enumerate() {
        let bx = 10 + (idx as i32) * 46;
        let bw = 44;
        let active = state.log_biome_filter == b.id;
        let lbl = b.short_name(state.locale);
        draw_button(
            fb,
            bx,
            42,
            bw,
            11,
            lbl,
            if active {
                palette::DENIM_COZY
            } else {
                palette::PARCHMENT_MID
            },
            if active {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetLogBiome(b.id),
        );
    }

    let disc = state.discovered_fish_in_biome(state.log_biome_filter);
    let tot = state.total_fish_in_biome(state.log_biome_filter);
    let biome_stat = format!("Found: {}/{}", disc, tot);
    font::draw_text_clipped(fb, 198, 44, 92, &biome_stat, palette::BARK_DARK);

    let total_pages = state.log_page_count();
    let page = state.log_page.min(total_pages.saturating_sub(1));
    if total_pages > 1 {
        draw_button(
            fb,
            294,
            42,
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
        font::draw_text(
            fb,
            310 + ((24 - pg_w) / 2).max(0),
            44,
            &pg_lbl,
            palette::BARK_DARK,
        );
        draw_button(
            fb,
            336,
            42,
            14,
            11,
            ">",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::CycleLogPage(1),
        );
    }

    // FULL-WIDTH 2x3 Wide Fishpedia Cards (167x21 each, zero fish name truncation!)
    let log_items = state.log_items_for_filter();
    let start = page * 6;
    for (idx, item) in log_items.into_iter().skip(start).take(6).enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;
        let cx = 10 + col * 173;
        let cy = 56 + row * 23;

        let entry = state.save.collection.get(&item.id);
        let caught = entry.map(|e| e.caught_count > 0).unwrap_or(false);
        let best_grade = entry.map(|e| e.best_grade).unwrap_or(0);
        let card_bg = if caught && best_grade >= 3 {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(cx, cy, 167, 21, card_bg);
        fb.stroke_rect(cx, cy, 167, 21, palette::CEDAR_BASE);

        let sheet = assets.get(&item.sprite_id);
        let sx = cx + 3 + (16 - sheet.frame_width as i32).max(0) / 2;
        let sy = cy + (21 - sheet.frame_height as i32).max(0) / 2;

        if caught {
            fb.blit_sprite(sheet, 0, sx, sy, None);

            // Top line: Full Fish Name (left) + Star Grade (right)
            let name = state.item_display_name(&item.id);
            font::draw_text_clipped(fb, cx + 23, cy + 3, 118, name, palette::INK_PLUM);
            if item.is_fish {
                let g = best_grade.clamp(1, 3);
                let stars = match g {
                    3 => "***",
                    2 => "**",
                    _ => "*",
                };
                let scol = match g {
                    3 => palette::TERRACOTTA,
                    2 => palette::OAK_WARM,
                    _ => palette::MUTED_STONE,
                };
                let sw = font::measure_text(stars);
                font::draw_text(fb, cx + 163 - sw, cy + 3, stars, scol);
            }

            // Bottom line: Rarity (left) + Count & Best Weight (right)
            font::draw_text_clipped(
                fb,
                cx + 23,
                cy + 12,
                64,
                &item.rarity,
                rarity_color(&item.rarity),
            );
            if let Some(e) = entry {
                let stat = format!("x{}  {}g", e.caught_count, e.max_weight_g);
                let sw = font::measure_text(&stat);
                font::draw_text(fb, cx + 163 - sw, cy + 12, &stat, palette::BARK_DARK);
            }
        } else {
            fb.blit_sprite_silhouette(sheet, 0, sx, sy, palette::DEEP_SLATE);
            font::draw_text(fb, cx + 23, cy + 3, "???", palette::MUTED_STONE);

            let hint = time_bonus_hint(&item.time_bonus);
            let hw = font::measure_text(hint);
            font::draw_text(fb, cx + 163 - hw, cy + 3, hint, palette::CEDAR_BASE);

            font::draw_text_clipped(
                fb,
                cx + 23,
                cy + 12,
                72,
                &item.rarity,
                rarity_color(&item.rarity),
            );
            let unk = "Undiscovered";
            let uw = font::measure_text(unk);
            font::draw_text(fb, cx + 163 - uw, cy + 12, unk, palette::MUTED_STONE);
        }
    }

    // Full-Width Career Stats Bar (x=10..350, y=127..141)
    fb.fill_rect(10, 127, 340, 14, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 127, 340, 14, palette::CEDAR_BASE);
    let c1 = format!("{}: {}m", s.mins_lbl, state.save.stats.total_focus_minutes);
    let c2 = format!("{}: {}", s.sessions_lbl, state.save.stats.completed_sessions);
    let c3 = format!("Hooks: {}", state.save.stats.perfect_hooks);
    let c4 = format!("Frogs: {}", state.save.stats.frog_blessings);
    font::draw_text_clipped(fb, 16, 131, 86, &c1, palette::INK_PLUM);
    font::draw_text_clipped(fb, 108, 131, 74, &c2, palette::INK_PLUM);
    font::draw_text_clipped(fb, 188, 131, 76, &c3, palette::BARK_DARK);
    font::draw_text_clipped(fb, 270, 131, 74, &c4, palette::PINE_BASE);
}

fn render_tab_focus(fb: &mut Framebuffer, state: &GameState, hits: &mut Vec<HitRect>) {
    let s = i18n::strings(state.locale);

    // Row 1: Timer Modes + Controls + Session Progress Pill (y=29..44)
    // Live clock lives exclusively in the bottom-left Companion Card (no duplicate 25:00!)
    let modes = [
        (TimerMode::Pomodoro, s.mode_pomo, 10, 42),
        (TimerMode::DeepWork, s.mode_deep, 54, 46),
        (TimerMode::Stopwatch, s.mode_sw, 102, 46),
    ];
    for (mode, lbl, mx, mw) in modes {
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
            mw,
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
        154,
        29,
        56,
        15,
        start_lbl,
        start_bg,
        palette::INK_PLUM,
        hits,
        UiAction::ToggleFocus,
    );
    draw_button(
        fb,
        213,
        29,
        46,
        15,
        s.reset,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::ResetFocus,
    );

    // Cozy Session Summary Pill (x=263..350, w=87) instead of duplicate clock
    fb.fill_rect(263, 29, 87, 15, palette::PARCHMENT_MID);
    fb.stroke_rect(263, 29, 87, 15, palette::CEDAR_BASE);
    let sess_txt = format!(
        "{}:{}  {}m",
        s.sessions_lbl, state.save.stats.completed_sessions, state.save.stats.total_focus_minutes
    );
    let stw = font::measure_text(&sess_txt);
    font::draw_text_clipped(
        fb,
        263 + ((87 - stw) / 2).max(3),
        33,
        81,
        &sess_txt,
        palette::BARK_DARK,
    );

    // Row 2: Sub-View Toggle `[TASKS]` | `[AGENDA]` | `[STATS]` + Context Controls (y=47..58)
    let focus_sub = state.focus_sub_view;
    let focus_tabs = [
        (FocusSubView::Tasks, s.tasks_tab_lbl, 10, 44),
        (FocusSubView::Agenda, s.agenda_tab_lbl, 56, 48),
        (FocusSubView::Stats, s.stats_tab_lbl, 106, 42),
    ];
    for (sub, lbl, tx, tw) in focus_tabs {
        let act = focus_sub == sub;
        draw_button(
            fb,
            tx,
            47,
            tw,
            11,
            lbl,
            if act {
                palette::OAK_WARM
            } else {
                palette::PARCHMENT_MID
            },
            if act {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetFocusSubView(sub),
        );
    }

    match focus_sub {
        FocusSubView::Tasks => {
            if state.sync_ui.is_connected() && !state.sync_ui.task_lists.is_empty() {
                draw_button(
                    fb,
                    152,
                    47,
                    13,
                    11,
                    "<",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::CycleTaskList(-1),
                );
                fb.fill_rect(166, 47, 104, 11, palette::CREAM_PAPER);
                fb.stroke_rect(166, 47, 104, 11, palette::CEDAR_BASE);
                let list_title = state.sync_ui.selected_task_list_title(s.local_tasks_lbl);
                font::draw_text_clipped(fb, 170, 49, 96, list_title, palette::BARK_DARK);
                draw_button(
                    fb,
                    271,
                    47,
                    13,
                    11,
                    ">",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::CycleTaskList(1),
                );
                font::draw_text_clipped(fb, 288, 49, 62, "+1* +5C", palette::CEDAR_BASE);
            } else {
                font::draw_text_clipped(
                    fb,
                    154,
                    49,
                    196,
                    "+1 Star Bait, +5C per task",
                    palette::CEDAR_BASE,
                );
            }

            render_tasks_subview(fb, state, s, hits);
        }
        FocusSubView::Agenda => {
            font::draw_text_clipped(fb, 154, 49, 82, "Today/Tmrw", palette::CEDAR_BASE);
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
        FocusSubView::Stats => {
            let streak = state.current_focus_streak();
            let badge = format!("{}: {}{}", s.streak_lbl, streak, s.streak_days_unit);
            let bw = (font::measure_text(&badge) + 10).clamp(64, 104);
            let bx = 350 - bw;
            fb.fill_rect(
                bx,
                47,
                bw,
                11,
                if streak > 0 {
                    palette::SAGE_LEAF
                } else {
                    palette::PARCHMENT_MID
                },
            );
            fb.stroke_rect(bx, 47, bw, 11, palette::CEDAR_BASE);
            let btw = font::measure_text(&badge);
            font::draw_text_clipped(
                fb,
                bx + ((bw - btw) / 2).max(3),
                49,
                bw - 4,
                &badge,
                palette::INK_PLUM,
            );
            render_focus_stats_subview(fb, state, s, hits);
        }
    }
}

fn render_focus_stats_subview(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let bars = state.weekly_focus_bars();
    let week_total: u32 = bars.iter().map(|(_, m, _)| *m).sum();
    let streak = state.current_focus_streak();
    let best = state.save.stats.best_focus_streak.max(streak);

    // ------------------------------------------------------------------
    // Left Card: Cozy Streak & Summary (x=10..118, w=108, y=61..141, h=80)
    // ------------------------------------------------------------------
    fb.fill_rect(10, 61, 108, 80, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 61, 108, 80, palette::CEDAR_BASE);

    // Cozy pixel flame / spark emblem (top-left of streak card)
    let fx = 16;
    let fy = 66;
    fb.fill_rect(fx + 2, fy, 2, 1, palette::AMBER_GOLD);
    fb.fill_rect(fx + 1, fy + 1, 4, 2, palette::CORAL_FISH);
    fb.fill_rect(fx, fy + 3, 6, 3, palette::CORAL_FISH);
    fb.fill_rect(fx + 1, fy + 6, 4, 1, palette::TERRACOTTA);
    fb.fill_rect(fx + 2, fy + 3, 2, 3, palette::HONEY_GLOW);

    let streak_str = format!("{} {}{}", s.streak_lbl, streak, s.streak_days_unit);
    font::draw_text_clipped(
        fb,
        26,
        67,
        88,
        &streak_str,
        if streak > 0 {
            palette::PINE_BASE
        } else {
            palette::BARK_DARK
        },
    );
    fb.fill_rect(15, 77, 98, 1, palette::CEDAR_BASE);

    let best_str = format!("{} {}{}", s.best_streak_lbl, best, s.streak_days_unit);
    font::draw_text_clipped(fb, 15, 82, 98, &best_str, palette::INK_PLUM);

    let week_str = if week_total >= 60 {
        format!("{} {}h{:02}m", s.weekly_total_lbl, week_total / 60, week_total % 60)
    } else {
        format!("{} {}m", s.weekly_total_lbl, week_total)
    };
    font::draw_text_clipped(fb, 15, 95, 98, &week_str, palette::BARK_DARK);

    let sess_str = format!("{}: {}", s.sessions_lbl, state.save.stats.completed_sessions);
    font::draw_text_clipped(fb, 15, 108, 98, &sess_str, palette::CEDAR_BASE);

    // Gentle cozy zero-stress footer pill
    fb.fill_rect(14, 123, 100, 13, palette::CREAM_PAPER);
    fb.stroke_rect(14, 123, 100, 13, palette::CEDAR_BASE);
    let nw = font::measure_text(s.streak_cozy_note);
    font::draw_text_clipped(
        fb,
        14 + ((100 - nw) / 2).max(2),
        126,
        96,
        s.streak_cozy_note,
        palette::PINE_BASE,
    );

    // ------------------------------------------------------------------
    // Right Card: 7-Day Weekly Focus Pixel Bar Chart (x=122..350, w=228, y=61..141, h=80)
    // ------------------------------------------------------------------
    fb.fill_rect(122, 61, 228, 80, palette::CREAM_PAPER);
    fb.stroke_rect(122, 61, 228, 80, palette::CEDAR_BASE);

    let max_m = bars.iter().map(|(_, m, _)| *m).max().unwrap_or(0);
    let ceil_m = if max_m <= 30 {
        30
    } else if max_m <= 60 {
        60
    } else if max_m <= 90 {
        90
    } else if max_m <= 120 {
        120
    } else {
        ((max_m + 29) / 30) * 30
    };

    // Interactive week-paging header: [<] [LAST 7D / Nov 15-21] [>] ... [60m]
    let can_prev = state.stats_week_offset < 12;
    let can_next = state.stats_week_offset > 0;
    draw_button(
        fb,
        126,
        64,
        12,
        11,
        "<",
        if can_prev {
            palette::PARCHMENT_MID
        } else {
            palette::CREAM_PAPER
        },
        if can_prev {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
        hits,
        UiAction::CycleStatsWeek(-1),
    );
    let range_lbl = state.weekly_focus_range_label();
    let rlw = font::measure_text(&range_lbl);
    font::draw_text_clipped(
        fb,
        140 + ((76 - rlw) / 2).max(0),
        66,
        76,
        &range_lbl,
        if state.stats_week_offset == 0 {
            palette::BARK_DARK
        } else {
            palette::DENIM_COZY
        },
    );
    draw_button(
        fb,
        218,
        64,
        12,
        11,
        ">",
        if can_next {
            palette::PARCHMENT_MID
        } else {
            palette::CREAM_PAPER
        },
        if can_next {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
        hits,
        UiAction::CycleStatsWeek(1),
    );
    let ceil_lbl = format!("max {}m", ceil_m);
    let clw = font::measure_text(&ceil_lbl);
    font::draw_text(fb, 344 - clw, 66, &ceil_lbl, palette::MUTED_STONE);

    // Chart plot area (y=77..125 -> 48px bar height, baseline at y=126)
    let plot_top = 82;
    let plot_bot = 125;
    let max_bar_h = plot_bot - plot_top;

    // Dotted 50% and 100% horizontal guide lines
    let mid_y = (plot_top + plot_bot) / 2;
    for gx in (130..344).step_by(4) {
        fb.put_pixel(gx, plot_top, palette::PARCHMENT_MID);
        fb.put_pixel(gx, mid_y, palette::PARCHMENT_MID);
    }
    // Crisp baseline
    fb.fill_rect(128, plot_bot + 1, 216, 1, palette::CEDAR_BASE);

    for (idx, (day_lbl, mins, is_today)) in bars.iter().enumerate() {
        let bx = 134 + (idx as i32) * 30;
        let bw = 20;
        let bar_h = if *mins == 0 {
            0
        } else {
            ((*mins as f32 / ceil_m as f32) * max_bar_h as f32)
                .round()
                .clamp(4.0, max_bar_h as f32) as i32
        };

        if bar_h > 0 {
            let by = plot_bot - bar_h + 1;
            let (body_col, cap_col, border_col) = if *is_today {
                (palette::AMBER_GOLD, palette::HONEY_GLOW, palette::BARK_DARK)
            } else {
                (palette::SAGE_LEAF, palette::SPROUT_TIP, palette::PINE_BASE)
            };
            fb.fill_rect(bx, by, bw, bar_h, body_col);
            // Sunlit 2px pixel highlight cap
            if bar_h >= 3 {
                fb.fill_rect(bx + 1, by + 1, bw - 2, 2, cap_col);
            }
            fb.stroke_rect(bx, by, bw, bar_h, border_col);

            // Minute label directly above bar
            let mlbl = format!("{}", mins);
            let mlw = font::measure_text(&mlbl);
            font::draw_text(
                fb,
                bx + ((bw - mlw) / 2).max(0),
                (by - 8).max(73),
                &mlbl,
                if *is_today {
                    palette::TERRACOTTA
                } else {
                    palette::BARK_DARK
                },
            );
        } else {
            // Subtle calm resting dash on zero-minute days (no harsh red/penalty!)
            fb.fill_rect(bx + 6, plot_bot - 1, 8, 1, palette::PARCHMENT_MID);
        }

        // Day-of-week label below baseline
        let dlw = font::measure_text(day_lbl);
        font::draw_text(
            fb,
            bx + ((bw - dlw) / 2).max(0),
            130,
            day_lbl,
            if *is_today {
                palette::PINE_BASE
            } else {
                palette::BARK_DARK
            },
        );
    }
}

fn draw_empty_tasks_card(fb: &mut Framebuffer, s: &'static i18n::Strings) {
    fb.fill_rect(10, 78, 340, 61, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 78, 340, 61, palette::CEDAR_BASE);
    let w1 = font::measure_text(s.empty_tasks);
    font::draw_text_clipped(
        fb,
        10 + ((340 - w1) / 2).max(6),
        96,
        328,
        s.empty_tasks,
        palette::BARK_DARK,
    );
    let w2 = font::measure_text(s.empty_tasks_sub);
    font::draw_text_clipped(
        fb,
        10 + ((340 - w2) / 2).max(6),
        109,
        328,
        s.empty_tasks_sub,
        palette::PINE_BASE,
    );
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
            draw_empty_tasks_card(fb, s);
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
            let row_w = if gtasks.len() > visible { 322 } else { 340 };
            fb.fill_rect(10, ry, row_w, 14, palette::PARCHMENT_MID);
            fb.stroke_rect(10, ry, row_w, 14, palette::CEDAR_BASE);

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
            let del_x = 10 + row_w - 20;
            hits.push(HitRect::new(
                10,
                ry,
                del_x - 12,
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
            font::draw_text_clipped(fb, 27, ry + 4, del_x - 31, &title_disp, title_col);

            draw_button(
                fb,
                del_x,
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
        draw_empty_tasks_card(fb, s);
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
        let row_w = if state.save.tasks.len() > visible {
            322
        } else {
            340
        };
        fb.fill_rect(10, ry, row_w, 14, palette::PARCHMENT_MID);
        fb.stroke_rect(10, ry, row_w, 14, palette::CEDAR_BASE);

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
        let del_x = 10 + row_w - 20;
        hits.push(HitRect::new(10, ry, del_x - 12, 14, UiAction::ToggleTask(idx)));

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
        font::draw_text_clipped(fb, 27, ry + 4, del_x - 31, title_str, title_col);

        draw_button(
            fb,
            del_x,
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
        let hw = font::measure_text(s.agenda_connect_hint);
        font::draw_text_clipped(
            fb,
            10 + ((340 - hw) / 2).max(8),
            80,
            324,
            s.agenda_connect_hint,
            palette::BARK_DARK,
        );
        draw_button(
            fb,
            116,
            100,
            128,
            18,
            s.connect_google,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::OpenAccountSetup,
        );
        return;
    }

    let entries = state.today_and_tomorrow_events();
    if entries.is_empty() {
        fb.fill_rect(10, 62, 340, 76, palette::PARCHMENT_MID);
        fb.stroke_rect(10, 62, 340, 76, palette::CEDAR_BASE);
        let ew = font::measure_text(s.empty_agenda);
        font::draw_text_clipped(
            fb,
            10 + ((340 - ew) / 2).max(8),
            95,
            324,
            s.empty_agenda,
            palette::MUTED_STONE,
        );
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

        // Day + Time with dynamic tighter gap before event summary
        let dt_lbl = format!("{} {}", ev.day_badge, ev.time_label);
        font::draw_text_clipped(fb, 22, ry + 5, 56, &dt_lbl, palette::BARK_DARK);
        let title_x = (22 + font::measure_text(&dt_lbl).min(56) + 6).min(82);

        // Summary
        let has_meet = ev.hangout_link.is_some();
        let right_edge = 10 + row_w - 4;
        let foc_x = right_edge - 36;
        let meet_x = foc_x - 38;
        let title_max_w = if has_meet {
            (meet_x - title_x - 4).max(20)
        } else {
            (foc_x - title_x - 4).max(20)
        };
        font::draw_text_clipped(fb, title_x, ry + 5, title_max_w, &ev.summary, palette::INK_PLUM);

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

pub(crate) fn draw_text_wrapped_nlines(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    max_w: i32,
    text: &str,
    color: [u8; 4],
    max_lines: usize,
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
    for (idx, line) in lines.iter().take(max_lines).enumerate() {
        font::draw_text_clipped(fb, x, y + (idx as i32) * 9, max_w, line, color);
    }
}

fn draw_text_wrapped_2lines(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    max_w: i32,
    text: &str,
    color: [u8; 4],
) {
    draw_text_wrapped_nlines(fb, x, y, max_w, text, color, 3);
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

    if !dimmed && wardrobe::find_item(sprite_id).is_some() {
        wardrobe_gfx::draw_wardrobe_icon(fb, assets, sprite_id, x + 4, y + 4, 2);
        return;
    }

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

/// Shared cozy 2x Paper-Doll Dressing Stage (`x=10..112, y=42..141`) used in both
/// `BAG -> GEAR` (Wardrobe) and `SHOP -> OUTFIT` (Live Boutique Try-On!).
fn draw_paperdoll_stage(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    appearance: &wardrobe::AnglerAppearance,
    pose_idx: usize,
    anim_time: f64,
    badge_text: &str,
    badge_bg: [u8; 4],
    badge_fg: [u8; 4],
) {
    // Stage frame (x=10..112, y=42..121, 102x80)
    fb.fill_rect(10, 42, 102, 80, palette::CREAM_PAPER);
    fb.stroke_rect(10, 42, 102, 80, palette::INK_PLUM);
    fb.stroke_rect(11, 43, 100, 78, palette::SAND_HIGHLIGHT);

    // Subtle sunlit sky & cozy wooden pier bench floor inside stage
    fb.fill_rect(12, 44, 98, 64, palette::WATER_FOAM);
    fb.fill_rect(12, 104, 98, 4, palette::RIVER_SHALLOW);
    fb.fill_rect(12, 108, 98, 12, palette::OAK_WARM);
    fb.fill_rect(12, 108, 98, 1, palette::INK_PLUM);
    fb.fill_rect(12, 109, 98, 1, palette::SAND_HIGHLIGHT);
    fb.fill_rect(12, 117, 98, 3, palette::CEDAR_BASE);

    // Top-left stage tag (pose name or TRY-ON)
    let bw = (font::measure_text(badge_text) + 6).min(56);
    fb.fill_rect(14, 46, bw, 10, badge_bg);
    fb.stroke_rect(14, 46, bw, 10, palette::INK_PLUM);
    font::draw_text_clipped(fb, 17, 48, bw - 4, badge_text, badge_fg);

    // Choose live animation pose
    let (phase, fps) = match pose_idx % 4 {
        1 => (FishingPhase::Casting, 5.0),
        2 => (
            FishingPhase::Caught {
                item_id: String::new(),
                sprite_id: String::new(),
                rarity: String::new(),
                used_star_bait: false,
                grade: 1,
                perfect_hook: false,
                is_new_species: false,
                is_new_record: false,
            },
            5.0,
        ),
        3 => (FishingPhase::BreakCoffee, 3.0),
        _ => (FishingPhase::Waiting, 3.5),
    };
    let frame = ((anim_time * fps) as usize) % 4;
    wardrobe_gfx::render_angler_paperdoll(fb, assets, appearance, &phase, frame, 29, 52, 2, None);
}

fn render_tab_bag(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let active = state.bag_sub_view;

    // Flat 2-Level Navigation (y=28..39): [FISH (N)] | [MATS] | [STYLE (x/y)] | [CRAFT *]
    let fish_lbl = if state.save.basket.is_empty() {
        s.bag_fish_lbl.to_string()
    } else {
        format!("{} ({})", s.bag_fish_lbl, state.save.basket.len())
    };
    let (w_owned, w_total) = state.wardrobe_owned_count();
    let gear_lbl = format!("{} ({}/{})", s.bag_gear_lbl, w_owned, w_total);
    let craftable = state.any_craftable_recipe();
    let craft_lbl = if craftable && active != BagSubView::Craft {
        format!("{} *", s.craft_tab_lbl)
    } else {
        s.craft_tab_lbl.to_string()
    };

    let tabs: [(BagSubView, i32, i32, String, bool); 4] = [
        (BagSubView::Fish, 10, 80, fish_lbl, false),
        (BagSubView::Mats, 93, 72, s.bag_mats_lbl.to_string(), false),
        (BagSubView::Gear, 168, 96, gear_lbl, false),
        (BagSubView::Craft, 267, 83, craft_lbl, craftable),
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
            UiAction::SetBagSubView(sub),
        );
    }

    match active {
        BagSubView::Gear => render_bag_wardrobe_pane(fb, assets, state, s, hits),
        BagSubView::Craft => render_bag_craft_pane(fb, assets, state, s, hits),
        _ => render_bag_inventory_pane(fb, assets, state, s, hits),
    }
}

/// Feature 16 — Modular Paper-Doll Wardrobe & Fishing Gear Studio (`BAG -> GEAR/GAYA`).
fn render_bag_wardrobe_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let appearance = state.angler_appearance();
    let pose_name = match state.wardrobe_pose % 4 {
        1 => "CAST",
        2 => "HAPPY",
        3 => "BREAK",
        _ => "IDLE",
    };
    draw_paperdoll_stage(
        fb,
        assets,
        &appearance,
        state.wardrobe_pose,
        state.anim_time,
        pose_name,
        palette::SAND_HIGHLIGHT,
        palette::INK_PLUM,
    );

    // Stage controls below preview (y=124..139)
    draw_button(
        fb,
        10,
        125,
        49,
        14,
        s.wardrobe_pose_btn,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::CycleWardrobePose,
    );
    draw_button(
        fb,
        63,
        125,
        49,
        14,
        s.wardrobe_rnd_btn,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
        hits,
        UiAction::RandomizeWardrobe,
    );

    // Right Column (x=118..350, w=232): 2 rows of 5 compact slot pills (44px each, 3px gap)
    let row1: [(WardrobeTab, &str); 5] = [
        (
            WardrobeTab::Slot(WardrobeSlot::Hat),
            WardrobeSlot::Hat.short_label(state.locale),
        ),
        (
            WardrobeTab::Slot(WardrobeSlot::Shirt),
            WardrobeSlot::Shirt.short_label(state.locale),
        ),
        (
            WardrobeTab::Slot(WardrobeSlot::Outer),
            WardrobeSlot::Outer.short_label(state.locale),
        ),
        (
            WardrobeTab::Slot(WardrobeSlot::Scarf),
            WardrobeSlot::Scarf.short_label(state.locale),
        ),
        (
            WardrobeTab::Slot(WardrobeSlot::Pants),
            WardrobeSlot::Pants.short_label(state.locale),
        ),
    ];
    for (i, (tab, lbl)) in row1.iter().enumerate() {
        let bx = 118 + (i as i32) * 47;
        let act = state.wardrobe_tab == *tab;
        draw_button(
            fb,
            bx,
            42,
            44,
            11,
            lbl,
            if act {
                palette::OAK_WARM
            } else {
                palette::PARCHMENT_MID
            },
            if act {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetWardrobeTab(*tab),
        );
    }

    let row2: [(Option<WardrobeTab>, &str, bool); 5] = [
        (
            Some(WardrobeTab::Slot(WardrobeSlot::Boots)),
            WardrobeSlot::Boots.short_label(state.locale),
            false,
        ),
        (
            Some(WardrobeTab::Slot(WardrobeSlot::Skin)),
            WardrobeSlot::Skin.short_label(state.locale),
            false,
        ),
        (
            Some(WardrobeTab::Slot(WardrobeSlot::Hair)),
            WardrobeSlot::Hair.short_label(state.locale),
            false,
        ),
        (Some(WardrobeTab::Gear), s.wardrobe_gear_pill, false),
        (None, s.wardrobe_shop_pill, true),
    ];
    for (i, (tab_opt, lbl, is_shop)) in row2.iter().enumerate() {
        let bx = 118 + (i as i32) * 47;
        if let Some(tab) = tab_opt {
            let act = state.wardrobe_tab == *tab;
            draw_button(
                fb,
                bx,
                55,
                44,
                11,
                lbl,
                if act {
                    palette::OAK_WARM
                } else {
                    palette::PARCHMENT_MID
                },
                if act {
                    palette::CREAM_PAPER
                } else {
                    palette::INK_PLUM
                },
                hits,
                UiAction::SetWardrobeTab(*tab),
            );
        } else if *is_shop {
            draw_button(
                fb,
                bx,
                55,
                44,
                11,
                lbl,
                palette::AMBER_GOLD,
                palette::INK_PLUM,
                hits,
                UiAction::OpenOutfitBoutique,
            );
        }
    }

    // Owned items list for active tab (y=69..121, 3 visible rows x 17px)
    let visible = 3usize;
    let mut footer_desc = String::new();

    match state.wardrobe_tab {
        WardrobeTab::Slot(slot) => {
            let items = state.unlocked_wardrobe_for_slot(slot);
            let max_scroll = items.len().saturating_sub(visible);
            let scroll = state.wardrobe_scroll.min(max_scroll);
            let row_w = if items.len() > visible { 215 } else { 232 };

            for vis in 0..visible {
                let idx = scroll + vis;
                let Some(item) = items.get(idx) else { break };
                let ry = 69 + (vis as i32) * 18;
                let eq = state.is_gear_equipped(item.id);
                if eq {
                    footer_desc = item.desc(state.locale).to_string();
                }

                fb.fill_rect(
                    118,
                    ry,
                    row_w,
                    17,
                    if eq {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::PARCHMENT_MID
                    },
                );
                fb.stroke_rect(
                    118,
                    ry,
                    row_w,
                    17,
                    if eq {
                        palette::INK_PLUM
                    } else {
                        palette::CEDAR_BASE
                    },
                );

                wardrobe_gfx::draw_wardrobe_icon(fb, assets, item.id, 120, ry + 1, 1);

                let tag_w = if eq { 28 } else { 0 };
                font::draw_text_clipped(
                    fb,
                    139,
                    ry + 5,
                    row_w - 26 - tag_w,
                    item.name(state.locale),
                    palette::INK_PLUM,
                );

                if eq {
                    let bx = 118 + row_w - 26;
                    fb.fill_rect(bx, ry + 3, 22, 11, palette::PINE_BASE);
                    fb.stroke_rect(bx, ry + 3, 22, 11, palette::INK_PLUM);
                    let lw = font::measure_text(s.active);
                    font::draw_text(fb, bx + (22 - lw) / 2, ry + 5, s.active, palette::CREAM_PAPER);
                }

                hits.push(HitRect::new(
                    118,
                    ry,
                    row_w,
                    17,
                    UiAction::EquipGear(item.id.to_string()),
                ));
            }

            if items.len() > visible {
                draw_button(
                    fb,
                    336,
                    69,
                    14,
                    24,
                    "^",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::ScrollWardrobe(-1),
                );
                draw_button(
                    fb,
                    336,
                    97,
                    14,
                    24,
                    "v",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::ScrollWardrobe(1),
                );
            }
        }
        WardrobeTab::Gear => {
            let gear_items = state.unlocked_non_hat_gear_list();
            let max_scroll = gear_items.len().saturating_sub(visible);
            let scroll = state.wardrobe_scroll.min(max_scroll);
            let row_w = if gear_items.len() > visible { 215 } else { 232 };

            for vis in 0..visible {
                let idx = scroll + vis;
                let Some(gear) = gear_items.get(idx) else {
                    break;
                };
                let ry = 69 + (vis as i32) * 18;
                let eq = state.is_gear_equipped(gear.id);
                if eq && footer_desc.is_empty() {
                    footer_desc = gear.desc(state.locale).to_string();
                }

                fb.fill_rect(
                    118,
                    ry,
                    row_w,
                    17,
                    if eq {
                        palette::SAND_HIGHLIGHT
                    } else {
                        palette::PARCHMENT_MID
                    },
                );
                fb.stroke_rect(
                    118,
                    ry,
                    row_w,
                    17,
                    if eq {
                        palette::INK_PLUM
                    } else {
                        palette::CEDAR_BASE
                    },
                );

                let sheet = assets.get(gear.sprite_id);
                let ix = 120 + (16 - sheet.frame_width as i32) / 2;
                let iy = ry + (17 - sheet.frame_height as i32) / 2;
                fb.blit_sprite(sheet, 0, ix, iy, None);

                let cat_tag = gear.category.short_tag(state.locale);
                font::draw_text_clipped(
                    fb,
                    139,
                    ry + 5,
                    row_w - 64,
                    gear.name(state.locale),
                    palette::INK_PLUM,
                );

                let bx = 118 + row_w - 38;
                if eq {
                    let removable = matches!(gear.category, GearCategory::Charm | GearCategory::Decor);
                    let lbl = if removable { s.unequip_btn } else { s.active };
                    let bg = if removable {
                        palette::TERRACOTTA
                    } else {
                        palette::PINE_BASE
                    };
                    fb.fill_rect(bx, ry + 3, 35, 11, bg);
                    fb.stroke_rect(bx, ry + 3, 35, 11, palette::INK_PLUM);
                    let lw = font::measure_text(lbl);
                    font::draw_text_clipped(
                        fb,
                        bx + ((35 - lw) / 2).max(2),
                        ry + 5,
                        31,
                        lbl,
                        palette::CREAM_PAPER,
                    );
                } else {
                    fb.fill_rect(bx, ry + 3, 35, 11, palette::CREAM_PAPER);
                    fb.stroke_rect(bx, ry + 3, 35, 11, palette::CEDAR_BASE);
                    let lw = font::measure_text(cat_tag);
                    font::draw_text_clipped(
                        fb,
                        bx + ((35 - lw) / 2).max(2),
                        ry + 5,
                        31,
                        cat_tag,
                        palette::BARK_DARK,
                    );
                }

                hits.push(HitRect::new(
                    118,
                    ry,
                    row_w,
                    17,
                    UiAction::EquipGear(gear.id.to_string()),
                ));
            }

            if gear_items.len() > visible {
                draw_button(
                    fb,
                    336,
                    69,
                    14,
                    24,
                    "^",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::ScrollWardrobe(-1),
                );
                draw_button(
                    fb,
                    336,
                    97,
                    14,
                    24,
                    "v",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::ScrollWardrobe(1),
                );
            }
        }
    }

    // Cozy bottom description strip (x=118..350, y=125..139)
    fb.fill_rect(118, 125, 232, 14, palette::PARCHMENT_MID);
    fb.stroke_rect(118, 125, 232, 14, palette::CEDAR_BASE);
    if footer_desc.is_empty() {
        footer_desc = match state.locale {
            crate::core::i18n::Locale::En => "Mix & match freely — 100% cozy style!".to_string(),
            crate::core::i18n::Locale::Id => "Bebas padu-padan gaya tanpa batas!".to_string(),
        };
    }
    font::draw_text_clipped(fb, 123, 129, 222, &footer_desc, palette::BARK_DARK);
}

fn render_bag_inventory_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // Clean header bar above left 6x3 RPG grid (x=10..186, y=42..53) — zero 3rd-level tabs!
    let per_page = 18usize;
    let unlocked_gear = if state.bag_sub_view == BagSubView::Gear {
        state.unlocked_gear_list()
    } else {
        Vec::new()
    };
    let total_count = match state.bag_sub_view {
        BagSubView::Fish => state.save.basket.len(),
        BagSubView::Mats => crafting::MATERIALS.len(),
        BagSubView::Gear => unlocked_gear.len(),
        BagSubView::Craft => 0,
    };
    let total_pages = total_count.div_ceil(per_page).max(1);
    let page = state.bag_page.min(total_pages - 1);

    let header_title = match state.bag_sub_view {
        BagSubView::Fish => format!(
            "Catch Bag ({}/{})",
            state.save.basket.len(),
            state.basket_capacity()
        ),
        BagSubView::Mats => {
            let sum: u32 = crafting::MATERIALS
                .iter()
                .map(|m| state.material_count(m.id))
                .sum();
            format!("Materials (x{} total)", sum)
        }
        BagSubView::Gear => format!(
            "Angler Gear ({}/{})",
            unlocked_gear.len(),
            crafting::GEAR_ITEMS.len()
        ),
        BagSubView::Craft => String::new(),
    };
    font::draw_text_clipped(fb, 10, 44, 126, &header_title, palette::CEDAR_BASE);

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
    }

    // Left 6x3 RPG Icon Grid (18 slots, 27x26 each, 2px gap -> x=10..182, y=56..138)
    let page_start = page * per_page;

    for slot in 0..per_page {
        let col = (slot % 6) as i32;
        let row = (slot / 6) as i32;
        let sx = 10 + col * 29;
        let sy = 56 + row * 28;
        let idx = page_start + slot;

        match state.bag_sub_view {
            BagSubView::Fish => {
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
            BagSubView::Mats => {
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
            BagSubView::Gear => {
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
            BagSubView::Craft => {}
        }
    }

    // Vertical divider
    fb.fill_rect(188, 42, 1, 98, palette::CEDAR_BASE);

    // Right RPG Inspector Card (x=193..350, w=157, y=42..140, h=98)
    fb.fill_rect(193, 42, 157, 98, palette::PARCHMENT_MID);
    fb.stroke_rect(193, 42, 157, 98, palette::CEDAR_BASE);

    match state.bag_sub_view {
        BagSubView::Fish => {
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
                    font::draw_text_clipped(
                        fb,
                        241,
                        77,
                        105,
                        "HOT +30% BONUS",
                        palette::PINE_BASE,
                    );
                } else {
                    font::draw_text_clipped(
                        fb,
                        241,
                        77,
                        105,
                        "Ready to sell",
                        palette::MUTED_STONE,
                    );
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
        BagSubView::Mats => {
            let idx = state
                .selected_mat_idx
                .min(crafting::MATERIALS.len().saturating_sub(1));
            if let Some(mat) = crafting::MATERIALS.get(idx) {
                let qty = state.material_count(mat.id);
                draw_showcase_box_2x(fb, assets, mat.sprite_id, 0, 197, 46, qty == 0);
                font::draw_text_clipped(
                    fb,
                    241,
                    48,
                    105,
                    mat.name(state.locale),
                    palette::INK_PLUM,
                );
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
                    UiAction::SetBagSubView(BagSubView::Craft),
                );
            }
        }
        BagSubView::Gear => {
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

                draw_text_wrapped_2lines(
                    fb,
                    198,
                    92,
                    146,
                    gear.desc(state.locale),
                    palette::BARK_DARK,
                );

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
        BagSubView::Craft => {}
    }
}

fn render_bag_craft_pane(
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

        if wardrobe::find_item(rcp.sprite_id).is_some() {
            wardrobe_gfx::draw_wardrobe_icon(fb, assets, rcp.sprite_id, 12, ry + 1, 1);
        } else {
            let sheet = assets.get(rcp.sprite_id);
            let ix = 12 + (16 - sheet.frame_width as i32) / 2;
            let iy = ry + (19 - sheet.frame_height as i32) / 2;
            fb.blit_sprite(sheet, 0, ix, iy, None);
        }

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

fn render_tab_shop(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let active = state.shop_sub_view;
    let claimable = state.claimable_orders_count();
    let orders_lbl = if claimable > 0 {
        format!("{} ({})", s.orders_tab_lbl, claimable)
    } else {
        s.orders_tab_lbl.to_string()
    };

    let store_act = active == ShopSubView::Store;
    let outfit_act = active == ShopSubView::Outfit;
    let orders_act = active == ShopSubView::Orders;

    draw_button(
        fb,
        10,
        28,
        74,
        11,
        s.store_tab_lbl,
        if store_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if store_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetShopSubView(ShopSubView::Store),
    );
    draw_button(
        fb,
        88,
        28,
        78,
        11,
        s.outfit_tab_lbl,
        if outfit_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if outfit_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetShopSubView(ShopSubView::Outfit),
    );
    draw_button(
        fb,
        170,
        28,
        88,
        11,
        &orders_lbl,
        if orders_act {
            palette::OAK_WARM
        } else if claimable > 0 {
            palette::AMBER_GOLD
        } else {
            palette::PARCHMENT_MID
        },
        if orders_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetShopSubView(ShopSubView::Orders),
    );

    // Right status pill (x=262..350, w=88)
    let right_lbl = if outfit_act {
        let (owned, total) = state.wardrobe_owned_count();
        format!("{} {}/{}", s.bag_gear_lbl, owned, total)
    } else {
        format!("Rod {} | Boat {}", state.save.rod_level, state.save.boat_level)
    };
    fb.fill_rect(262, 28, 88, 11, palette::PARCHMENT_MID);
    fb.stroke_rect(262, 28, 88, 11, palette::CEDAR_BASE);
    let lw = font::measure_text(&right_lbl);
    font::draw_text_clipped(
        fb,
        262 + ((88 - lw) / 2).max(2),
        30,
        84,
        &right_lbl,
        palette::BARK_DARK,
    );

    match active {
        ShopSubView::Store => render_shop_store_pane(fb, assets, state, s, hits),
        ShopSubView::Outfit => render_shop_outfit_pane(fb, assets, state, s, hits),
        ShopSubView::Orders => render_shop_orders_pane(fb, state, s, hits),
    }
}

/// Feature 16 — Outfit Boutique (`SHOP -> OUTFIT/BUTIK`) with Live 2x Try-On Paper-Doll!
fn render_shop_outfit_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let items = wardrobe::shop_items(state.outfit_filter);
    let sel_idx = if items.is_empty() {
        0
    } else {
        state.outfit_selected_idx.min(items.len() - 1)
    };
    let selected_item = items.get(sel_idx).copied();

    // Left Live Try-On Stage (`x=10..112, y=42..141`)
    let base_app = state.angler_appearance();
    let preview_app = match selected_item {
        Some(item) => base_app.with_preview(item),
        None => base_app,
    };
    draw_paperdoll_stage(
        fb,
        assets,
        &preview_app,
        state.wardrobe_pose,
        state.anim_time,
        s.wardrobe_tryon_lbl,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
    );

    // Bottom stage slot pill + POSE cycler (`y=125..139`)
    let slot_lbl = selected_item
        .map(|i| i.slot.short_label(state.locale))
        .unwrap_or(s.outfit_tab_lbl);
    fb.fill_rect(10, 125, 54, 14, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 125, 54, 14, palette::CEDAR_BASE);
    let sw = font::measure_text(slot_lbl);
    font::draw_text_clipped(
        fb,
        10 + ((54 - sw) / 2).max(2),
        129,
        50,
        slot_lbl,
        palette::BARK_DARK,
    );
    draw_button(
        fb,
        67,
        125,
        45,
        14,
        s.wardrobe_pose_btn,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::CycleWardrobePose,
    );

    // Right Boutique Shelf (`x=118..350, w=232`)
    // Row 1: 4 Filter Pills (55px each, 4px gap = 232px exact!)
    let filters: [(OutfitFilter, &str); 4] = [
        (OutfitFilter::All, s.outfit_all_lbl),
        (OutfitFilter::Hat, s.outfit_hat_lbl),
        (OutfitFilter::Top, s.outfit_top_lbl),
        (OutfitFilter::Bottom, s.outfit_btm_lbl),
    ];
    for (i, (flt, lbl)) in filters.iter().enumerate() {
        let fx = 118 + (i as i32) * 59;
        let act = state.outfit_filter == *flt;
        draw_button(
            fb,
            fx,
            42,
            55,
            11,
            lbl,
            if act {
                palette::OAK_WARM
            } else {
                palette::PARCHMENT_MID
            },
            if act {
                palette::CREAM_PAPER
            } else {
                palette::INK_PLUM
            },
            hits,
            UiAction::SetOutfitFilter(*flt),
        );
    }

    // Scrollable Outfit Rows (`y=56..117`, 3 visible rows x 19px + 1px gap)
    let visible = 3usize;
    let max_scroll = items.len().saturating_sub(visible);
    let scroll = state.outfit_scroll.min(max_scroll);
    let row_w = if items.len() > visible { 215 } else { 232 };

    for vis in 0..visible {
        let idx = scroll + vis;
        let Some(item) = items.get(idx) else { break };
        let ry = 56 + (vis as i32) * 20;
        let selected = idx == sel_idx;
        let owned = state.is_gear_unlocked(item.id);
        let eq = state.is_gear_equipped(item.id);
        let price = item.shop_price().unwrap_or(0);
        let can_buy = state.save.coins >= price;

        fb.fill_rect(
            118,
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
            118,
            ry,
            row_w,
            19,
            if selected {
                palette::INK_PLUM
            } else {
                palette::CEDAR_BASE
            },
        );

        wardrobe_gfx::draw_wardrobe_icon(fb, assets, item.id, 120, ry + 1, 1);

        font::draw_text_clipped(
            fb,
            139,
            ry + 2,
            row_w - 64,
            item.name(state.locale),
            palette::INK_PLUM,
        );
        font::draw_text_clipped(
            fb,
            139,
            ry + 11,
            row_w - 64,
            item.slot.short_label(state.locale),
            palette::CEDAR_BASE,
        );

        let (badge_txt, badge_bg, badge_fg) = if eq {
            (s.active.to_string(), palette::PINE_BASE, palette::CREAM_PAPER)
        } else if owned {
            (
                s.owned_lbl.to_string(),
                palette::SAGE_LEAF,
                palette::INK_PLUM,
            )
        } else if can_buy {
            (
                format!("{}C", price),
                palette::AMBER_GOLD,
                palette::INK_PLUM,
            )
        } else {
            (
                format!("{}C", price),
                palette::CREAM_PAPER,
                palette::MUTED_STONE,
            )
        };
        let bw = 38;
        let bx = 118 + row_w - bw - 3;
        fb.fill_rect(bx, ry + 4, bw, 11, badge_bg);
        fb.stroke_rect(bx, ry + 4, bw, 11, palette::INK_PLUM);
        let tw = font::measure_text(&badge_txt);
        font::draw_text_clipped(
            fb,
            bx + ((bw - tw) / 2).max(2),
            ry + 6,
            bw - 4,
            &badge_txt,
            badge_fg,
        );

        hits.push(HitRect::new(
            118,
            ry,
            row_w,
            19,
            UiAction::SelectOutfitItem(idx),
        ));
    }

    if items.len() > visible {
        draw_button(
            fb,
            336,
            56,
            14,
            27,
            "^",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollOutfit(-1),
        );
        draw_button(
            fb,
            336,
            88,
            14,
            27,
            "v",
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::ScrollOutfit(1),
        );
    }

    // Bottom Purchase / Equip Bar (`x=118..350, y=120..139`)
    fb.fill_rect(118, 120, 146, 19, palette::PARCHMENT_MID);
    fb.stroke_rect(118, 120, 146, 19, palette::CEDAR_BASE);
    if let Some(item) = selected_item {
        draw_text_wrapped_2lines(fb, 122, 122, 138, item.desc(state.locale), palette::BARK_DARK);

        let owned = state.is_gear_unlocked(item.id);
        let eq = state.is_gear_equipped(item.id);
        let price = item.shop_price().unwrap_or(0);
        let can_buy = state.save.coins >= price;

        if owned {
            draw_button(
                fb,
                268,
                120,
                82,
                19,
                if eq { s.equipped_lbl } else { s.wear_btn },
                if eq {
                    palette::SAND_HIGHLIGHT
                } else {
                    palette::SAGE_LEAF
                },
                if eq {
                    palette::PINE_BASE
                } else {
                    palette::INK_PLUM
                },
                hits,
                UiAction::EquipGear(item.id.to_string()),
            );
        } else {
            let buy_lbl = format!("{} {}C", s.buy, price);
            draw_button(
                fb,
                268,
                120,
                82,
                19,
                &buy_lbl,
                if can_buy {
                    palette::SAGE_LEAF
                } else {
                    palette::PARCHMENT_MID
                },
                if can_buy {
                    palette::INK_PLUM
                } else {
                    palette::MUTED_STONE
                },
                hits,
                UiAction::BuyWardrobeItem(item.id.to_string()),
            );
        }
    }
}

fn render_shop_store_pane(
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

fn render_shop_orders_pane(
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

fn draw_volume_meter_button(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    pct: u8,
    active_audio: bool,
    fill_col: [u8; 4],
    hits: &mut Vec<HitRect>,
    action: UiAction,
) {
    let bg = if active_audio && pct > 0 {
        palette::CREAM_PAPER
    } else {
        palette::PARCHMENT_MID
    };
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);

    // 4-segment stepped pixel volume bar on left (each 10x7, 2px gap)
    let filled_segs = match pct {
        0 => 0,
        1..=35 => 1,
        36..=60 => 2,
        61..=85 => 3,
        _ => 4,
    };
    for seg in 0..4i32 {
        let sx = x + 4 + seg * 12;
        let sy = y + 3;
        let col = if active_audio && seg < filled_segs {
            fill_col
        } else {
            palette::SAND_HIGHLIGHT
        };
        fb.fill_rect(sx, sy, 10, 7, col);
        fb.stroke_rect(sx, sy, 10, 7, palette::CEDAR_BASE);
    }

    // Percentage label right-aligned
    let pct_str = format!("{}%", pct);
    let pw = font::measure_text(&pct_str);
    font::draw_text(
        fb,
        x + w - pw - 4,
        y + 3,
        &pct_str,
        if active_audio && pct > 0 {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
    );

    hits.push(HitRect::new(x, y, w, h, action));
}

fn render_tab_setup(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let s = i18n::strings(state.locale);
    let sub = state.setup_sub_view;
    let gen_act = sub == SetupSubView::General;

    // Level-2 Sub-Tab Bar (y=28..39): [GENERAL] | [ACCOUNT + sync LED] + live status
    draw_button(
        fb,
        10,
        28,
        108,
        11,
        s.setup_general_lbl,
        if gen_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if gen_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetSetupSubView(SetupSubView::General),
    );

    draw_button(
        fb,
        122,
        28,
        116,
        11,
        s.setup_account_lbl,
        if !gen_act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if !gen_act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::SetSetupSubView(SetupSubView::Account),
    );
    // Live Google Sync LED inside ACCOUNT sub-tab pill
    let led_col = match &state.sync_ui.status {
        crate::sync::SyncStatus::Synced => palette::SAGE_LEAF,
        crate::sync::SyncStatus::Syncing | crate::sync::SyncStatus::Connecting => {
            palette::AMBER_GOLD
        }
        crate::sync::SyncStatus::Offline { .. }
        | crate::sync::SyncStatus::AuthExpired
        | crate::sync::SyncStatus::Error(_) => palette::TERRACOTTA,
        crate::sync::SyncStatus::Disconnected => palette::MUTED_STONE,
    };
    fb.fill_rect(229, 31, 5, 5, led_col);
    fb.stroke_rect(229, 31, 5, 5, palette::INK_PLUM);

    // Right status pill (x=244..350): Google account sync state
    let status_txt = match &state.sync_ui.status {
        crate::sync::SyncStatus::Synced => "GOOGLE SYNCED",
        crate::sync::SyncStatus::Syncing => "SYNCING...",
        crate::sync::SyncStatus::Connecting => "CONNECTING...",
        crate::sync::SyncStatus::Offline { .. } => "OFFLINE QUEUE",
        crate::sync::SyncStatus::AuthExpired => "RE-SIGN IN",
        crate::sync::SyncStatus::Error(_) => "SYNC ERROR",
        crate::sync::SyncStatus::Disconnected => "LOCAL MODE",
    };
    fb.fill_rect(244, 28, 106, 11, palette::PARCHMENT_MID);
    fb.stroke_rect(244, 28, 106, 11, palette::CEDAR_BASE);
    let sw = font::measure_text(status_txt);
    font::draw_text_clipped(
        fb,
        244 + ((106 - sw) / 2).max(3),
        30,
        100,
        status_txt,
        if state.sync_ui.is_connected() {
            palette::PINE_BASE
        } else {
            palette::BARK_DARK
        },
    );

    match sub {
        SetupSubView::General => render_setup_general_pane(fb, state, s, hits),
        SetupSubView::Account => account_ui::render_tab_profile(fb, assets, state, hits),
    }
}

fn render_setup_general_pane(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    // ------------------------------------------------------------------
    // Left Column: DISPLAY & WINDOW (x=10..176, w=166, y=42..141, h=99)
    // ------------------------------------------------------------------
    fb.fill_rect(10, 42, 166, 99, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 42, 166, 99, palette::CEDAR_BASE);

    font::draw_text_clipped(fb, 16, 46, 154, s.display_section_lbl, palette::CEDAR_BASE);
    fb.fill_rect(16, 54, 154, 1, palette::CEDAR_BASE);

    // Row 1: Scale (1x / 2x / 3x)
    font::draw_text(fb, 16, 61, s.scale_lbl, palette::INK_PLUM);
    for sc in 1..=3u32 {
        let bx = 68 + (sc as i32 - 1) * 34;
        let active = state.save.settings.scale == sc;
        draw_button(
            fb,
            bx,
            58,
            32,
            13,
            &format!("{}x", sc),
            if active {
                palette::SAGE_LEAF
            } else {
                palette::CREAM_PAPER
            },
            palette::INK_PLUM,
            hits,
            UiAction::SetScale(sc),
        );
    }

    // Row 2: Time of Day
    font::draw_text(fb, 16, 77, s.time_lbl, palette::INK_PLUM);
    let tm_lbl = match state.save.settings.time_mode.as_str() {
        "day" => s.time_day,
        "evening" => s.time_eve,
        "night" => s.time_night,
        _ => s.time_auto,
    };
    draw_button(
        fb,
        68,
        74,
        100,
        13,
        tm_lbl,
        palette::DENIM_COZY,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleTimeMode,
    );

    // Row 3: Weather
    font::draw_text(fb, 16, 93, s.weather_lbl, palette::INK_PLUM);
    let wthr_lbl = match state.save.settings.weather_mode.as_str() {
        "sunny" => s.wthr_sun,
        "breezy" => s.wthr_brz,
        "rain" => s.wthr_rain,
        "misty" => s.wthr_mist,
        _ => s.wthr_auto,
    };
    draw_button(
        fb,
        68,
        90,
        100,
        13,
        wthr_lbl,
        palette::OAK_WARM,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleWeatherMode,
    );

    // Row 4: Always On Top
    font::draw_text(fb, 16, 109, s.top_lbl, palette::INK_PLUM);
    let top_on = state.save.settings.always_on_top;
    draw_button(
        fb,
        68,
        106,
        100,
        13,
        if top_on { s.on_lbl } else { s.off_lbl },
        if top_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleAlwaysOnTop,
    );

    // Row 5: Human-readable Notch / Dock state (no cryptic "PIN FLT"!)
    font::draw_text(fb, 16, 125, s.notch_lbl, palette::INK_PLUM);
    let notch_on =
        state.save.settings.notch_auto_hide && state.save.settings.dock_edge.is_docked();
    let notch_lbl = match state.save.settings.dock_edge {
        crate::core::dock::DockEdge::Floating => "FLOATING".to_string(),
        edge => {
            let edge_name = match edge {
                crate::core::dock::DockEdge::Top => "TOP",
                crate::core::dock::DockEdge::Bottom => "BOT",
                crate::core::dock::DockEdge::Left => "LEFT",
                crate::core::dock::DockEdge::Right => "RIGHT",
                crate::core::dock::DockEdge::Floating => "FLT",
            };
            if state.save.settings.notch_auto_hide {
                format!("AUTO {}", edge_name)
            } else {
                format!("PIN {}", edge_name)
            }
        }
    };
    draw_button(
        fb,
        68,
        122,
        100,
        13,
        &notch_lbl,
        if notch_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleNotchAutoHide,
    );

    // ------------------------------------------------------------------
    // Right Column: COZY AUDIO STUDIO (x=184..350, w=166, y=42..141, h=99)
    // ------------------------------------------------------------------
    fb.fill_rect(184, 42, 166, 99, palette::PARCHMENT_MID);
    fb.stroke_rect(184, 42, 166, 99, palette::CEDAR_BASE);

    font::draw_text_clipped(fb, 190, 45, 154, s.audio_section_lbl, palette::CEDAR_BASE);
    fb.fill_rect(190, 53, 154, 1, palette::CEDAR_BASE);

    // Row 1: Master Sound toggle (y=56..67)
    font::draw_text(fb, 190, 58, s.audio_lbl, palette::INK_PLUM);
    let aud_on = state.save.settings.sound_enabled;
    let aud_lbl = if aud_on && state.meeting_stealth_active {
        "STEALTH"
    } else if aud_on {
        s.on_lbl
    } else {
        s.off_lbl
    };
    draw_button(
        fb,
        242,
        56,
        100,
        11,
        aud_lbl,
        if aud_on && !state.meeting_stealth_active {
            palette::SAGE_LEAF
        } else if aud_on {
            palette::DENIM_COZY
        } else {
            palette::CREAM_PAPER
        },
        if aud_on && state.meeting_stealth_active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::ToggleSound,
    );

    // Row 2: Ambient Volume bar stepper (y=70..81)
    font::draw_text(fb, 190, 72, s.ambient_lbl, palette::INK_PLUM);
    draw_volume_meter_button(
        fb,
        242,
        70,
        100,
        11,
        state.save.settings.ambient_volume,
        aud_on && !state.meeting_stealth_active,
        palette::RIVER_SHALLOW,
        hits,
        UiAction::CycleAmbientVolume,
    );

    // Row 3: Effects (SFX) Volume bar stepper (y=84..95)
    font::draw_text(fb, 190, 86, s.sfx_lbl, palette::INK_PLUM);
    draw_volume_meter_button(
        fb,
        242,
        84,
        100,
        11,
        state.save.settings.sfx_volume,
        aud_on && !state.meeting_stealth_active,
        palette::AMBER_GOLD,
        hits,
        UiAction::CycleSfxVolume,
    );

    // Row 4: Custom Cozy Soundscape Mixer (y=98..110) — Layer RAIN / FIRE / WIND anytime!
    font::draw_text(fb, 190, 100, s.mixer_lbl, palette::INK_PLUM);
    let rain_on = state.save.settings.mixer_rain;
    let fire_on = state.save.settings.mixer_campfire;
    let wind_on = state.save.settings.mixer_breeze;
    draw_button(
        fb,
        218,
        98,
        40,
        12,
        s.mixer_rain_lbl,
        if rain_on {
            palette::RIVER_SHALLOW
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleMixerRain,
    );
    draw_button(
        fb,
        260,
        98,
        40,
        12,
        s.mixer_fire_lbl,
        if fire_on {
            palette::CORAL_FISH
        } else {
            palette::CREAM_PAPER
        },
        if fire_on {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::ToggleMixerCampfire,
    );
    draw_button(
        fb,
        302,
        98,
        40,
        12,
        s.mixer_wind_lbl,
        if wind_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleMixerBreeze,
    );

    // Row 5: Live Soundscape Status + Compact [TEST CHIME] button (y=114..137)
    fb.fill_rect(190, 113, 152, 11, palette::CREAM_PAPER);
    fb.stroke_rect(190, 113, 152, 11, palette::CEDAR_BASE);
    let mut mix_tags = String::new();
    if rain_on {
        mix_tags.push_str(" +R");
    }
    if fire_on {
        mix_tags.push_str(" +F");
    }
    if wind_on {
        mix_tags.push_str(" +W");
    }
    let now_playing = if !aud_on {
        "Audio Muted (Click Sound)".to_string()
    } else if state.meeting_stealth_active {
        "Silenced by Meeting Stealth".to_string()
    } else {
        format!(
            "Now: {}|{}{}",
            state.active_biome().def().short_name(state.locale),
            state.effective_weather().short_tag(),
            mix_tags
        )
    };
    font::draw_text_clipped(
        fb,
        194,
        115,
        144,
        &now_playing,
        if aud_on && !state.meeting_stealth_active {
            palette::PINE_BASE
        } else {
            palette::MUTED_STONE
        },
    );

    draw_button(
        fb,
        190,
        126,
        152,
        12,
        s.test_chime_btn,
        if aud_on && !state.meeting_stealth_active {
            palette::AMBER_GOLD
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::TestAudioChime,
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

    // Human-readable Rod / Boat / Luck stats (no cryptic "R3 B1")
    let luck_pct = (state.total_base_luck() * 100.0).round() as u32;
    font::draw_text_clipped(
        fb,
        10,
        180,
        160,
        &format!(
            "Rod {} | Boat {} | +{}%",
            state.save.rod_level, state.save.boat_level, luck_pct
        ),
        palette::BARK_DARK,
    );

    // Clickable Bait row (jumps straight to SHOP -> STORE!)
    let bait_lbl = match state.save.equipped_bait.as_str() {
        "bait_worm" => format!("{}({})", s.bait_worm, state.bait_count("bait_worm")),
        "bait_moss" => format!("{}({})", s.bait_moss, state.bait_count("bait_moss")),
        "bait_firefly" => format!("{}({})", s.bait_firefly, state.bait_count("bait_firefly")),
        "bait_star" => format!("{}({})", s.bait_star, state.bait_count("bait_star")),
        _ => s.bait_none.to_string(),
    };
    let bait_line = if state.save.frog_blessing_catches > 0 {
        format!("Bait: {} | Frog {}x", bait_lbl, state.save.frog_blessing_catches)
    } else if state.save.equipped_charm != "none" && !state.save.equipped_charm.is_empty() {
        let cname = crafting::find_gear(&state.save.equipped_charm)
            .map(|g| g.name(state.locale))
            .unwrap_or("Charm");
        format!("Bait: {} | {}", bait_lbl, cname)
    } else {
        format!("Bait: {}  [SHOP>]", bait_lbl)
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
    hits.push(HitRect::new(8, 189, 164, 12, UiAction::OpenBaitShop));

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
        } else if state.timer.is_on_break() {
            s.haul_enjoy_break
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
            state.dismiss_session_haul();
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
        UiAction::SetWorldSubView(sub) => {
            state.world_sub_view = sub;
        }
        UiAction::OpenBiomeDex(biome) => {
            state.active_tab = ActiveTab::World;
            state.world_sub_view = WorldSubView::Fishpedia;
            state.set_log_biome_filter(biome);
        }
        UiAction::SetBagSubView(sub) => {
            state.bag_sub_view = sub;
            state.bag_page = 0;
        }
        UiAction::SetShopSubView(sub) => {
            state.shop_sub_view = sub;
        }
        UiAction::SetSetupSubView(sub) => {
            state.setup_sub_view = sub;
        }
        UiAction::OpenAccountSetup => {
            state.active_tab = ActiveTab::Setup;
            state.setup_sub_view = SetupSubView::Account;
            state.task_input_focused = false;
        }
        UiAction::OpenBaitShop => {
            state.active_tab = ActiveTab::Shop;
            state.shop_sub_view = ShopSubView::Store;
            state.task_input_focused = false;
        }
        UiAction::OpenOutfitBoutique => {
            state.active_tab = ActiveTab::Shop;
            state.shop_sub_view = ShopSubView::Outfit;
            state.outfit_selected_idx = 0;
            state.outfit_scroll = 0;
            state.task_input_focused = false;
        }
        UiAction::TestAudioChime => {
            if !state.save.settings.sound_enabled {
                state.set_toast("Enable Sound first!");
            } else if state.meeting_stealth_active {
                state.set_toast("Audio silenced (Meeting Stealth)");
            } else {
                state.push_sfx(crate::audio::SfxEvent::Catch {
                    stars: 2,
                    is_rare: false,
                });
                state.set_toast("Chime played!");
            }
        }
        UiAction::CycleBagPage(delta) => {
            let total_count = match state.bag_sub_view {
                BagSubView::Fish => state.save.basket.len(),
                BagSubView::Mats => crafting::MATERIALS.len(),
                BagSubView::Gear => state.unlocked_gear_list().len(),
                BagSubView::Craft => 0,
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
        UiAction::SetWardrobeTab(tab) => {
            state.wardrobe_tab = tab;
            state.wardrobe_scroll = 0;
        }
        UiAction::ScrollWardrobe(delta) => {
            let count = match state.wardrobe_tab {
                WardrobeTab::Slot(slot) => state.unlocked_wardrobe_for_slot(slot).len(),
                WardrobeTab::Gear => state.unlocked_non_hat_gear_list().len(),
            };
            let max_scroll = count.saturating_sub(3);
            let next = (state.wardrobe_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.wardrobe_scroll = next as usize;
        }
        UiAction::CycleWardrobePose => {
            state.cycle_wardrobe_pose();
        }
        UiAction::RandomizeWardrobe => {
            state.randomize_wardrobe();
        }
        UiAction::SetOutfitFilter(flt) => {
            state.outfit_filter = flt;
            state.outfit_selected_idx = 0;
            state.outfit_scroll = 0;
        }
        UiAction::SelectOutfitItem(idx) => {
            let count = wardrobe::shop_items(state.outfit_filter).len();
            if idx < count {
                state.outfit_selected_idx = idx;
            }
        }
        UiAction::ScrollOutfit(delta) => {
            let count = wardrobe::shop_items(state.outfit_filter).len();
            let max_scroll = count.saturating_sub(3);
            let next = (state.outfit_scroll as i32 + delta).clamp(0, max_scroll as i32);
            state.outfit_scroll = next as usize;
        }
        UiAction::BuyWardrobeItem(item_id) => {
            state.buy_wardrobe_item(&item_id);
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
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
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
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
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
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.set_toast("Bought +5 Worm Bait");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyMoss => {
            if economy::buy_moss_pack(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.set_toast("Bought +3 Moss Crumb");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyFirefly => {
            if economy::buy_firefly_pack(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.set_toast("Bought +2 Glow Firefly");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyStar => {
            if economy::buy_star_bait(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.set_toast("Bought +1 Star Bait");
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::EquipBait(b) => state.equip_bait(&b),
        UiAction::BuyRod => {
            if economy::buy_next_rod(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.set_toast(format!("Upgraded Rod Lv.{}!", state.save.rod_level));
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyBoat => {
            if economy::buy_next_boat(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
                state.external_sparkle_timer = 2.0;
                state.set_toast(format!("Upgraded Boat Lv.{}!", state.save.boat_level));
                state.dirty_save = true;
            } else {
                state.set_toast("Not enough coins!");
            }
        }
        UiAction::BuyBasket => {
            if economy::buy_next_basket(&mut state.save, &state.cfg) {
                state.push_sfx(crate::audio::SfxEvent::CoinClink);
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
        UiAction::ToggleSound => state.toggle_sound(),
        UiAction::CycleAmbientVolume => state.cycle_ambient_volume(),
        UiAction::CycleSfxVolume => state.cycle_sfx_volume(),
        UiAction::ToggleMixerRain => state.toggle_mixer_rain(),
        UiAction::ToggleMixerCampfire => state.toggle_mixer_campfire(),
        UiAction::ToggleMixerBreeze => state.toggle_mixer_breeze(),
        UiAction::CollectFrogFind => {
            state.collect_frog_find();
        }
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
        UiAction::PetMapleDeer => {
            state.pet_maple_deer();
        }
        UiAction::PetMapleFox => {
            state.pet_maple_fox();
        }
        UiAction::CycleStatsWeek(delta) => {
            state.cycle_stats_week(delta);
        }
        UiAction::CycleLogPage(delta) => {
            state.cycle_log_page(delta);
        }
        UiAction::SelectWorldBiome(biome) => {
            state.select_world_biome(biome);
        }
        UiAction::CloseWorldSpotCard => {
            state.close_world_spot_card();
        }
        UiAction::WorldFrontierHint => {
            let msg = i18n::strings(state.locale).world_frontier_toast;
            state.set_toast(msg);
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
        UiAction::DismissSessionHaul => {
            state.dismiss_session_haul();
        }
        UiAction::OpenHaulBag => {
            state.dismiss_session_haul();
            state.active_tab = ActiveTab::Bag;
            state.bag_sub_view = BagSubView::Fish;
            state.bag_page = 0;
            state.task_input_focused = false;
        }
    }
    cmds
}
