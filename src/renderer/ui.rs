use crate::assets::AssetBank;
use crate::audio::{AudioPreset, MusicStation};
use crate::core::biome::{self, BiomeId};
use crate::core::crafting::{self, CraftCategory, CraftOutput, GearCategory};
use crate::core::economy;
use crate::core::fishing::FishingPhase;
use crate::core::i18n;
use crate::core::journal;
use crate::core::state::{
    ActiveTab, BagSubView, DailyOrderKind, FocusSubView, GameState, QuickPopoverKind,
    SessionHaulSummary, SetupSubView, ShopSubView, UiMode, WardrobeTab, WorldSubView,
};
use crate::core::timer::TimerMode;
use crate::core::wardrobe::{self, OutfitFilter, WardrobeSlot};
use crate::renderer::account_ui;
use crate::renderer::font;
use crate::renderer::icons::{self, MiniIcon};
use crate::renderer::notch_ui;
use crate::renderer::palette;
use crate::renderer::scene;
use crate::renderer::wardrobe as wardrobe_gfx;
use crate::renderer::Framebuffer;
use crate::sync::SyncCommand;

pub const EXP_W: u32 = 360;
pub const EXP_H: u32 = 240;
pub const POPOVER_W: u32 = 264;
pub const POPOVER_H: u32 = 240;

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
    OpenJournal,
    SelectJournalChapter(usize),
    ClaimStoryChapter(String),
    OpenStoryLetter(String),
    CloseStoryLetter,
    SelectBundle(usize),
    SelectBundleSlot(usize),
    DonateBundleSlot(String, usize),
    OpenBundleForFish(String),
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
    PetFrostCapybara,
    PetFrostBird,
    CycleStatsWeek(i32),
    CycleLogPage(i32),
    SelectWorldBiome(BiomeId),
    CloseWorldSpotCard,
    #[allow(dead_code)]
    WorldFrontierHint,
    SailBiome(BiomeId),
    UnlockBiome(BiomeId),
    SetLogBiome(BiomeId),
    DismissSessionHaul,
    OpenHaulBag,
    OpenUpdateModal,
    DismissUpdateModal,
    CheckForUpdates,
    StartUpdateDownload,
    RestartToApplyUpdate,
    // Feature 24: 1-Click Quick Productivity Popovers & Procedural Cozy Audio Studio
    OpenQuickPopover(QuickPopoverKind),
    SwitchQuickPopover(QuickPopoverKind),
    CloseQuickPopover,
    TogglePopoverPin,
    OpenFullFromPopover,
    SetMusicStation(MusicStation),
    CycleMusicVolume,
    ToggleMixerVinyl,
    ToggleMixerBrownNoise,
    ToggleMixerThunder,
    ApplyAudioPreset(AudioPreset),
    TogglePomodoroAutoMood,
    ToggleDioramaMusicNotes,
    ToggleGlobalHotkeys,
    CycleLanguage,
    // Feature 25 (Jalur 1): Windows Startup, Custom Timer & Focus Goal
    AdjustCustomFocus(i32),
    AdjustCustomBreak(i32),
    FocusGoalInput,
    ClearFocusGoal,
    ToggleLaunchOnStartup,
    // Feature 27 (Phase M1): Cozy Room Multiplayer (WORLD -> PARTY)
    MpConnect,
    MpDisconnect,
    MpCreateRoom(bool),
    MpJoinRoom(String),
    MpJoinCodeInput,
    MpLeaveRoom,
    MpRefreshPublicRooms,
    MpCopyRoomCode,
    MpHostToggleLock,
    MpHostKick(String),
    MpSendEmote(String),
    MpSendQuickPhrase(String),
    MpSendChat,
    MpFocusInput(&'static str),
    MpToggleHideDeepWork,
    MpToggleMuteChat,
    MpToggleMuteGuestSfx,
    MpToggleCustomHost,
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
        UiMode::QuickPopover(kind) => {
            fb.resize_if_needed(POPOVER_W, POPOVER_H);
            fb.clear();
            render_quick_popover(fb, assets, state, kind, hits);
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
    // Subtle 1px cozy top highlight bevel to distinguish clickable buttons from recessed status pills
    if w > 4 && h > 5 {
        let bevel = if bg == palette::OAK_WARM || bg == palette::DENIM_COZY || bg == palette::TERRACOTTA {
            palette::SAND_HIGHLIGHT
        } else if bg == palette::AMBER_GOLD {
            palette::HONEY_GLOW
        } else {
            palette::CREAM_PAPER
        };
        if bevel != bg {
            fb.fill_rect(x + 1, y + 1, w - 2, 1, bevel);
        }
    }
    let tw = font::measure_text(label);
    let tx = x + ((w - tw) / 2).max(2);
    let ty = y + ((h - font::GLYPH_H) / 2).max(1);
    font::draw_text_clipped(fb, tx, ty, w - 4, label, fg);
    hits.push(HitRect::new(x, y, w, h, action));
}

#[allow(clippy::too_many_arguments)]
fn draw_icon_button(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: MiniIcon,
    bg: [u8; 4],
    fg: [u8; 4],
    hits: &mut Vec<HitRect>,
    action: UiAction,
) {
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);
    if w > 4 && h > 5 {
        let bevel = if bg == palette::OAK_WARM || bg == palette::DENIM_COZY || bg == palette::TERRACOTTA {
            palette::SAND_HIGHLIGHT
        } else if bg == palette::AMBER_GOLD {
            palette::HONEY_GLOW
        } else {
            palette::CREAM_PAPER
        };
        if bevel != bg {
            fb.fill_rect(x + 1, y + 1, w - 2, 1, bevel);
        }
    }
    let (iw, ih) = icon.size();
    let ix = x + (w - iw) / 2;
    let iy = y + (h - ih) / 2;
    icons::draw_mini_icon(fb, icon, ix, iy, fg);
    hits.push(HitRect::new(x, y, w, h, action));
}

#[allow(clippy::too_many_arguments)]
fn draw_icon_label_button(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: MiniIcon,
    label: &str,
    bg: [u8; 4],
    fg: [u8; 4],
    hits: &mut Vec<HitRect>,
    action: UiAction,
) {
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);
    if w > 4 && h > 5 {
        let bevel = if bg == palette::OAK_WARM || bg == palette::DENIM_COZY || bg == palette::TERRACOTTA {
            palette::SAND_HIGHLIGHT
        } else if bg == palette::AMBER_GOLD {
            palette::HONEY_GLOW
        } else {
            palette::CREAM_PAPER
        };
        if bevel != bg {
            fb.fill_rect(x + 1, y + 1, w - 2, 1, bevel);
        }
    }
    let (iw, ih) = icon.size();
    let gap = 2;
    let tw = font::measure_text(label);
    let content_w = (iw + gap + tw).min(w - 4);
    let sx = x + ((w - content_w) / 2).max(2);
    let iy = y + (h - ih) / 2;
    icons::draw_mini_icon(fb, icon, sx, iy, fg);
    let tx = sx + iw + gap;
    let ty = y + ((h - font::GLYPH_H) / 2).max(1);
    let max_tw = (x + w - 2 - tx).max(6);
    font::draw_text_clipped(fb, tx, ty, max_tw, label, fg);
    hits.push(HitRect::new(x, y, w, h, action));
}

/// Recessed non-clickable status pill (soft `CEDAR_BASE` border, never looks like a clickable button).
#[allow(clippy::too_many_arguments)]
fn draw_status_pill(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    bg: [u8; 4],
    fg: [u8; 4],
) {
    fb.fill_rect(x, y, w, h, bg);
    fb.stroke_rect(x, y, w, h, palette::CEDAR_BASE);
    let tw = font::measure_text(label);
    let tx = x + ((w - tw) / 2).max(3);
    let ty = y + ((h - font::GLYPH_H) / 2).max(1);
    font::draw_text_clipped(fb, tx, ty, w - 6, label, fg);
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

    // 6 Pillar Tabs (Stardew-style Active-Expands): inactive = crisp 24px icon-only with corner dot,
    // active = spacious 68px icon + label! (`5*24 + 68 + 5*2 = 198px`, fits x=8..206 cleanly before coin pill)
    let audio_dot = if state.is_music_actively_playing() {
        Some(palette::AMBER_GOLD)
    } else if state.save.settings.sound_enabled && !state.meeting_stealth_active {
        Some(palette::SAGE_LEAF)
    } else {
        None
    };
    let world_dot = if state.world_has_notification() {
        Some(palette::AMBER_GOLD)
    } else {
        None
    };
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
    let setup_dot = if state.update_status.has_attention() {
        Some(palette::AMBER_GOLD)
    } else if state.sync_ui.is_connected() {
        Some(account_ui::sync_status_led_color(&state.sync_ui.status))
    } else {
        None
    };

    let tabs: [(ActiveTab, Option<usize>, &str, Option<[u8; 4]>); 6] = [
        (ActiveTab::FocusTasks, Some(6), s.tab_focus, None),
        (ActiveTab::Audio, None, s.tab_audio, audio_dot),
        (ActiveTab::World, Some(10), s.tab_world, world_dot),
        (ActiveTab::Bag, Some(4), s.tab_bag, bag_dot),
        (ActiveTab::Shop, Some(5), s.tab_shop, shop_dot),
        (ActiveTab::Setup, Some(7), s.tab_setup, setup_dot),
    ];
    let mut tx = 8i32;
    for (tab, icon_opt, label, dot_col) in tabs {
        let active = state.active_tab == tab;
        let tw = if active { 68 } else { 24 };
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
        fb.fill_rect(
            tx + 1,
            8,
            tw - 2,
            1,
            if active {
                palette::SAND_HIGHLIGHT
            } else {
                palette::CREAM_PAPER
            },
        );
        if active {
            let lw = font::measure_text(label);
            let iw = if icon_opt.is_some() { 12 } else { 7 };
            let content_w = iw + 3 + lw;
            let sx = tx + ((tw - content_w) / 2).max(4);
            if let Some(icon_idx) = icon_opt {
                fb.blit_sprite(icons, icon_idx, sx, 8, None);
            } else {
                icons::draw_mini_icon(fb, MiniIcon::MusicNote, sx, 11, fg);
            }
            font::draw_text_clipped(fb, sx + iw + 3, 11, tw - iw - 7, label, fg);
        } else if let Some(icon_idx) = icon_opt {
            fb.blit_sprite(icons, icon_idx, tx + (tw - 12) / 2, 8, None);
        } else {
            icons::draw_mini_icon(fb, MiniIcon::MusicNote, tx + (tw - 7) / 2, 11, fg);
        }
        if let Some(dcol) = dot_col {
            fb.fill_rect(tx + tw - 5, 8, 4, 4, dcol);
            fb.stroke_rect(tx + tw - 5, 8, 4, 4, palette::INK_PLUM);
        }
        hits.push(HitRect::new(tx, 7, tw, 15, UiAction::SelectTab(tab)));
        tx += tw + 2;
    }

    // Recessed Coin counter pill in header (x=254..312, w=58)
    fb.fill_rect(254, 7, 58, 15, palette::CREAM_PAPER);
    fb.stroke_rect(254, 7, 58, 15, palette::CEDAR_BASE);
    fb.blit_sprite(icons, 5, 257, 8, None);
    let coins_str = format!("{}", state.save.coins);
    font::draw_text_clipped(fb, 271, 11, 39, &coins_str, palette::BARK_DARK);

    // Quick 1-click Audio Mute/Unmute button top-right (x=316..333)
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
    fb.fill_rect(316, 7, 17, 15, aud_bg);
    fb.stroke_rect(316, 7, 17, 15, palette::INK_PLUM);
    fb.fill_rect(317, 8, 15, 1, palette::CREAM_PAPER);
    fb.blit_sprite(icons, aud_icon, 319, 8, None);
    hits.push(HitRect::new(316, 7, 17, 15, UiAction::ToggleSound));

    // [Minimize] button top-right (x=335..352)
    fb.fill_rect(335, 7, 17, 15, palette::TERRACOTTA);
    fb.stroke_rect(335, 7, 17, 15, palette::INK_PLUM);
    fb.fill_rect(336, 8, 15, 1, palette::SAND_HIGHLIGHT);
    fb.blit_sprite(icons, 3, 338, 8, None);
    hits.push(HitRect::new(335, 7, 17, 15, UiAction::ToggleExpand));

    // Active Tab Body (x=8..352, y=28..143) — or cozy Update Modal / Break Session Haul Card!
    if state.update_modal_open && !state.meeting_stealth_active {
        render_update_modal(fb, assets, state, hits);
    } else if let Some(haul) = state.active_session_haul() {
        render_session_haul_expanded(fb, assets, state, haul, hits);
    } else {
        match state.active_tab {
            ActiveTab::FocusTasks => render_tab_focus(fb, state, hits),
            ActiveTab::Audio => render_tab_audio(fb, state, hits),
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

    // 4. Unified Expanded Mode Hover Highlight + 150ms Crisp Pixel Tooltip (strict binary alpha 255!)
    render_expanded_hover_and_tooltip(fb, state, hits);
}

fn render_expanded_hover_and_tooltip(
    fb: &mut Framebuffer,
    state: &GameState,
    hits: &[HitRect],
) {
    let Some(hovered) = state.hovered_action.as_ref() else {
        return;
    };
    let Some(hr) = hits.iter().rev().find(|h| &h.action == hovered) else {
        return;
    };
    // Subtle crisp inner warm glow on hovered interactive controls (skip full diorama click zones)
    if hr.w <= 220 && hr.h <= 44 && !matches!(hovered, UiAction::ManualCast | UiAction::ClickFrog | UiAction::PetMapleDeer | UiAction::PetMapleFox | UiAction::PetFrostCapybara | UiAction::PetFrostBird) {
        fb.stroke_rect(hr.x + 1, hr.y + 1, (hr.w - 2).max(1), (hr.h - 2).max(1), palette::HONEY_GLOW);
    }
    if state.hovered_action_timer < 0.15 {
        return;
    }
    let Some(tip) = expanded_tooltip_text(state, hovered) else {
        return;
    };
    let tw = font::measure_text(&tip);
    let max_bw = (fb.width as i32 - 8).min(240).max(40);
    let bw = (tw + 8).min(max_bw);
    let bh = 13;
    let bx = (hr.x + (hr.w - bw) / 2).clamp(4, (fb.width as i32 - bw - 4).max(4));
    let below_y = hr.y + hr.h + 3;
    let by = if below_y + bh <= fb.height as i32 - 3 {
        below_y
    } else {
        (hr.y - bh - 3).max(3)
    };
    fb.fill_rect(bx, by, bw, bh, palette::CREAM_PAPER);
    fb.stroke_rect(bx, by, bw, bh, palette::INK_PLUM);
    font::draw_text_clipped(fb, bx + 4, by + 3, bw - 8, &tip, palette::INK_PLUM);
}

fn expanded_tooltip_text(state: &GameState, action: &UiAction) -> Option<String> {
    let id = matches!(state.locale, i18n::Locale::Id);
    let text = match action {
        UiAction::SelectTab(ActiveTab::FocusTasks) => {
            if id { "Fokus, Tugas & Agenda [1]" } else { "Focus, Tasks & Agenda [1]" }
        }
        UiAction::SelectTab(ActiveTab::Audio) => {
            if id { "Studio Lo-Fi & Mixer Suara [2]" } else { "Lo-Fi Music & Sound Mixer [2]" }
        }
        UiAction::SelectTab(ActiveTab::World) => {
            if id { "Peta, Jurnal, Bundle & Dex [3]" } else { "Map, Journal, Bundles & Dex [3]" }
        }
        UiAction::SelectTab(ActiveTab::Bag) => {
            if id { "Tas Ikan, Bahan, Gaya & Rakit [4]" } else { "Fish Bag, Mats, Style & Craft [4]" }
        }
        UiAction::SelectTab(ActiveTab::Shop) => {
            if id { "Toko Umpan, Butik & Order [5]" } else { "Bait Store, Boutique & Orders [5]" }
        }
        UiAction::SelectTab(ActiveTab::Setup) => {
            if id { "Pengaturan, Hotkey & Akun [6]" } else { "Settings, Hotkeys & Sync [6]" }
        }
        UiAction::SwitchQuickPopover(QuickPopoverKind::Tasks) => {
            if id { "Tugas Cepat (Alt+Shift+T)" } else { "Quick Tasks (Alt+Shift+T)" }
        }
        UiAction::SwitchQuickPopover(QuickPopoverKind::Agenda) => {
            if id { "Agenda Hari Ini (Alt+Shift+C)" } else { "Today's Agenda (Alt+Shift+C)" }
        }
        UiAction::SwitchQuickPopover(QuickPopoverKind::Audio) => {
            if id { "Studio Lo-Fi & Mixer (Alt+Shift+L)" } else { "Lo-Fi & Mixer Studio (Alt+Shift+L)" }
        }
        UiAction::TogglePopoverPin => {
            if state.popover_pinned {
                if id { "Lepas Pin (Auto-Close saat klik luar)" } else { "Unpin (Auto-Close on click away)" }
            } else if id {
                "Pin Popover (Tetap buka saat kerja)"
            } else {
                "Pin Popover (Stay open while working)"
            }
        }
        UiAction::OpenFullFromPopover => {
            if id { "Buka Dashboard Lengkap" } else { "Open Full Dashboard" }
        }
        UiAction::CloseQuickPopover => {
            if id { "Tutup ke Diorama [Esc]" } else { "Close to Diorama [Esc]" }
        }
        UiAction::SetMusicStation(MusicStation::LoFi) => "Lo-Fi Beats (72 BPM Rhodes + Swing)",
        UiAction::SetMusicStation(MusicStation::Piano) => {
            if id { "Cozy Felt Piano (62 BPM, Tanpa Drum)" } else { "Cozy Felt Piano (62 BPM, No Drums)" }
        }
        UiAction::SetMusicStation(MusicStation::Biome) => {
            if id { "Biome Radio (Adaptif per Bioma)" } else { "Biome Adaptive Radio" }
        }
        UiAction::SetMusicStation(MusicStation::EightBit) => "8-Bit Lullaby (Soft Low-Pass)",
        UiAction::SetMusicStation(MusicStation::Off) => {
            if id { "Matikan Musik (Hanya Suara Alam)" } else { "Music Off (Ambience Only)" }
        }
        UiAction::CycleMusicVolume => {
            if id { "Atur Volume Musik" } else { "Cycle Music Volume" }
        }
        UiAction::ToggleMixerVinyl => {
            if id { "Desis Piringan Hitam (Vinyl)" } else { "Vinyl Crackle & Tape Hiss" }
        }
        UiAction::ToggleMixerBrownNoise => {
            if id { "Brown Noise (Deep Focus / ADHD)" } else { "Brown Noise (Deep Focus)" }
        }
        UiAction::ToggleMixerThunder => {
            if id { "Guntur Jauh Pelan (Cocok + Hujan)" } else { "Soft Distant Thunder" }
        }
        UiAction::ApplyAudioPreset(AudioPreset::RainyLofi) => "Preset: Lo-Fi + Rain + Vinyl",
        UiAction::ApplyAudioPreset(AudioPreset::DeepWork) => "Preset: Cozy Piano + Brown Noise",
        UiAction::ApplyAudioPreset(AudioPreset::NightCamp) => "Preset: Ambience + Campfire + Wind",
        UiAction::ApplyAudioPreset(AudioPreset::ZenStudy) => "Preset: Biome Radio + Breeze",
        UiAction::TogglePomodoroAutoMood => {
            if id { "Musik Otomatis Kalem saat Fokus" } else { "Auto-Shift Mood for Focus/Break" }
        }
        UiAction::ToggleDioramaMusicNotes => {
            if id { "Radio Mini & Not Balok di Diorama" } else { "Mini Radio & BPM Notes in Diorama" }
        }
        UiAction::ToggleGlobalHotkeys => {
            if id { "Shortcut Global Alt+Shift+T/C/L/F" } else { "Global Hotkeys Alt+Shift+T/C/L/F" }
        }
        UiAction::CycleLanguage => {
            if id { "Ganti Bahasa UI (EN / ID)" } else { "Switch UI Language (EN / ID)" }
        }
        UiAction::ToggleSound => {
            if state.save.settings.sound_enabled {
                if id { "Bisukan Audio [M]" } else { "Mute Audio [M]" }
            } else if id {
                "Nyalakan Audio [M]"
            } else {
                "Enable Audio [M]"
            }
        }
        UiAction::ToggleExpand => {
            if id { "Kecilkan ke Diorama [Esc]" } else { "Minimize to Diorama [Esc]" }
        }
        UiAction::ToggleFocus => {
            if state.timer.running {
                if id { "Jeda Timer [Space]" } else { "Pause Timer [Space]" }
            } else if id {
                "Mulai Fokus [Space]"
            } else {
                "Start Focus [Space]"
            }
        }
        UiAction::ResetFocus => {
            if id { "Reset Timer Sesi" } else { "Reset Session Timer" }
        }
        UiAction::SetTimerMode(TimerMode::Pomodoro) => "Pomodoro 25m / 5m",
        UiAction::SetTimerMode(TimerMode::DeepWork) => "Deep Work 50m / 10m",
        UiAction::SetTimerMode(TimerMode::Custom) => {
            if id { "Timer Kustom (Klik +/- ubah durasi)" } else { "Custom Timer (Use +/- to adjust)" }
        }
        UiAction::SetTimerMode(TimerMode::Stopwatch) => {
            if id { "Stopwatch Bebas" } else { "Free Stopwatch" }
        }
        UiAction::AdjustCustomFocus(_) => {
            if id { "Ubah Durasi Fokus Kustom (+/- 5m)" } else { "Adjust Custom Focus (+/- 5m)" }
        }
        UiAction::AdjustCustomBreak(_) => {
            if id { "Ubah Durasi Rehat Kustom (+/- 5m)" } else { "Adjust Custom Break (+/- 5m)" }
        }
        UiAction::FocusGoalInput => {
            if id { "Ketik Target Fokus Sesi Ini" } else { "Set Current Focus Goal" }
        }
        UiAction::ClearFocusGoal => {
            if id { "Hapus Target Fokus" } else { "Clear Focus Goal" }
        }
        UiAction::ToggleLaunchOnStartup => {
            if id { "Buka Codock Otomatis saat Windows Nyala" } else { "Launch Codock on Windows Startup" }
        }
        UiAction::QuickNewEvent => {
            if id { "Buat Acara Kalender Baru" } else { "New Calendar Event" }
        }
        UiAction::OpenAlmanac => {
            if id { "Buka Jendela Kalender Almanac" } else { "Open Almanac Calendar" }
        }
        UiAction::OpenMeetLink(_) => {
            if id { "Gabung Google Meet" } else { "Join Google Meet" }
        }
        UiAction::StartEventFocus(_) => {
            if id { "Mulai Fokus Sesuai Acara" } else { "Start Focus for Event" }
        }
        UiAction::ToggleLockFish => {
            if id { "Kunci / Buka Kunci Ikan" } else { "Lock / Unlock Trophy Fish" }
        }
        UiAction::OpenBundleForFish(_) => {
            if id { "Buka Slot Bundle Ikan Ini" } else { "Jump to Bundle Slot" }
        }
        UiAction::SetWardrobeTab(WardrobeTab::Slot(slot)) => match (slot, id) {
            (WardrobeSlot::Hat, true) => "Topi & Penutup Kepala",
            (WardrobeSlot::Hat, false) => "Hats & Headwear",
            (WardrobeSlot::Shirt, true) => "Baju & Kaus",
            (WardrobeSlot::Shirt, false) => "Shirts & Tops",
            (WardrobeSlot::Outer, true) => "Jaket & Rompi",
            (WardrobeSlot::Outer, false) => "Outerwear & Vests",
            (WardrobeSlot::Scarf, true) => "Syal & Aksesori Leher",
            (WardrobeSlot::Scarf, false) => "Scarves & Bandanas",
            (WardrobeSlot::Pants, true) => "Celana",
            (WardrobeSlot::Pants, false) => "Pants & Shorts",
            (WardrobeSlot::Boots, true) => "Sepatu & Sandal",
            (WardrobeSlot::Boots, false) => "Boots & Sandals",
            (WardrobeSlot::Skin, true) => "Warna Kulit",
            (WardrobeSlot::Skin, false) => "Skin Tone",
            (WardrobeSlot::Hair, true) => "Warna Rambut",
            (WardrobeSlot::Hair, false) => "Hair Color",
        },
        UiAction::SetWardrobeTab(WardrobeTab::Gear) => {
            if id { "Jimat, Pelampung & Dekorasi" } else { "Charms, Floats & Dock Decor" }
        }
        UiAction::OpenOutfitBoutique => {
            if id { "Buka Butik Pakaian" } else { "Open Outfit Boutique" }
        }
        UiAction::CycleWardrobePose => {
            if id { "Ganti Pose Pratinjau" } else { "Cycle Preview Pose" }
        }
        UiAction::RandomizeWardrobe => {
            if id { "Acak Kombinasi Gaya" } else { "Randomize Outfit" }
        }
        UiAction::EquipBait(b) => {
            if b == "none" {
                if id { "Lepas Umpan Aktif" } else { "Unequip Active Bait" }
            } else if id {
                "Pakai Umpan Ini"
            } else {
                "Equip This Bait"
            }
        }
        UiAction::ToggleMixerRain => {
            if id { "Lapisan Suara Hujan" } else { "Layer Rain Ambient" }
        }
        UiAction::ToggleMixerCampfire => {
            if id { "Lapisan Api Unggun" } else { "Layer Campfire Crackle" }
        }
        UiAction::ToggleMixerBreeze => {
            if id { "Lapisan Angin Sejuk" } else { "Layer Forest Breeze" }
        }
        UiAction::CycleWeatherMode => {
            if id { "Ganti Cuaca (Auto/Cerah/Hujan/Kabut)" } else { "Cycle Weather" }
        }
        UiAction::CycleTimeMode => {
            if id { "Ganti Waktu (Auto/Siang/Sore/Malam)" } else { "Cycle Time of Day" }
        }
        UiAction::OpenBaitShop => {
            if id { "Buka Toko Umpan & Upgrade" } else { "Open Bait & Gear Store" }
        }
        UiAction::OpenStoryLetter(_) => {
            if id { "Baca Surat Kakek" } else { "Read Grandpa's Letter" }
        }
        UiAction::CheckForUpdates => {
            if id { "Cek Update Codock" } else { "Check for Codock Updates" }
        }
        UiAction::OpenUpdateModal => {
            if id { "Lihat Detail Update" } else { "View Update Details" }
        }
        _ => return None,
    };
    Some(text.to_string())
}

fn render_update_modal(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    use crate::updater::{UpdateStatus, CURRENT_VERSION};
    let id = matches!(state.locale, i18n::Locale::Id);

    // Cozy parchment modal matching Grandpa's Letter & Break Session Haul (x=14..346, y=28..141)
    fb.fill_rect(14, 28, 332, 113, palette::CREAM_PAPER);
    fb.stroke_rect(14, 28, 332, 113, palette::INK_PLUM);
    fb.stroke_rect(15, 29, 330, 111, palette::AMBER_GOLD);

    let (hdr_bg, hdr_title) = match &state.update_status {
        UpdateStatus::Available(info) => (
            palette::OAK_WARM,
            if id {
                format!("UPDATE BARU: v{} -> v{}", CURRENT_VERSION, info.version)
            } else {
                format!("NEW UPDATE: v{} -> v{}", CURRENT_VERSION, info.version)
            },
        ),
        UpdateStatus::Downloading { version, .. } => (
            palette::DENIM_COZY,
            if id {
                format!("MENGUNDUH CODOCK v{}...", version)
            } else {
                format!("DOWNLOADING CODOCK v{}...", version)
            },
        ),
        UpdateStatus::Extracting { version } => (
            palette::DENIM_COZY,
            if id {
                format!("MENYIAPKAN UPDATE v{}...", version)
            } else {
                format!("PREPARING UPDATE v{}...", version)
            },
        ),
        UpdateStatus::ReadyToRestart { version, .. } => (
            palette::PINE_BASE,
            if id {
                format!("UPDATE v{} SIAP DIPASANG!", version)
            } else {
                format!("UPDATE v{} READY TO INSTALL!", version)
            },
        ),
        UpdateStatus::Error(_) => (
            palette::TERRACOTTA,
            if id {
                "UPDATE GAGAL".to_string()
            } else {
                "UPDATE FAILED".to_string()
            },
        ),
        _ => (
            palette::OAK_WARM,
            format!("CODOCK v{}", CURRENT_VERSION),
        ),
    };

    // Header Ribbon (y=30..47)
    fb.fill_rect(16, 30, 328, 17, hdr_bg);
    fb.fill_rect(16, 47, 328, 1, palette::INK_PLUM);
    let spf = ((state.anim_time * 4.0) as usize) % 4;
    fb.blit_sprite(assets.get("vfx_sparkle"), spf, 20, 33, None);
    font::draw_text_clipped(fb, 34, 35, 288, &hdr_title, palette::HONEY_GLOW);

    if !matches!(
        state.update_status,
        UpdateStatus::Downloading { .. } | UpdateStatus::Extracting { .. }
    ) {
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
            UiAction::DismissUpdateModal,
        );
    }

    match &state.update_status {
        UpdateStatus::Available(info) => {
            let mb = (info.size_bytes as f64) / (1024.0 * 1024.0);
            let sub = if id {
                format!("Ukuran: {:.1} MB  |  Save & ikan kamu 100% aman!", mb.max(0.1))
            } else {
                format!("Size: {:.1} MB  |  Your save & fish stay 100% safe!", mb.max(0.1))
            };
            font::draw_text_clipped(fb, 24, 54, 312, &sub, palette::PINE_BASE);

            fb.fill_rect(24, 65, 312, 42, palette::PARCHMENT_MID);
            fb.stroke_rect(24, 65, 312, 42, palette::CEDAR_BASE);
            draw_text_wrapped_nlines(fb, 29, 69, 302, &info.notes, palette::INK_PLUM, 4);

            draw_button(
                fb,
                24,
                114,
                164,
                19,
                if id { "UPDATE SEKARANG" } else { "UPDATE NOW" },
                palette::AMBER_GOLD,
                palette::INK_PLUM,
                hits,
                UiAction::StartUpdateDownload,
            );
            draw_button(
                fb,
                196,
                114,
                140,
                19,
                if id { "NANTI SAJA" } else { "MAYBE LATER" },
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::DismissUpdateModal,
            );
        }
        UpdateStatus::Downloading {
            downloaded, total, ..
        } => {
            let ratio = state.update_status.progress_ratio().unwrap_or(0.0);
            let pct = (ratio * 100.0).round() as u32;
            let dl_mb = (*downloaded as f64) / (1024.0 * 1024.0);
            let tot_mb = (*total as f64) / (1024.0 * 1024.0);
            let line = if *total > 0 {
                format!("{}%   ({:.2} / {:.2} MB)", pct, dl_mb, tot_mb)
            } else {
                format!("{:.2} MB...", dl_mb)
            };
            let lw = font::measure_text(&line);
            font::draw_text(fb, 180 - lw / 2, 58, &line, palette::INK_PLUM);

            // Wide Cozy Pixel Progress Bar (x=28..332, y=74..88)
            fb.fill_rect(28, 74, 304, 14, palette::DEEP_SLATE);
            fb.stroke_rect(28, 74, 304, 14, palette::INK_PLUM);
            let fill_w = ((300.0 * ratio).round() as i32).clamp(0, 300);
            if fill_w > 0 {
                fb.fill_rect(30, 76, fill_w, 10, palette::SAGE_LEAF);
                fb.fill_rect(30, 76, fill_w, 2, palette::SPROUT_TIP);
            }

            let note = if id {
                "Tunggu sebentar... cek SHA-256 otomatis."
            } else {
                "Please wait... verifying SHA-256 checksum."
            };
            let nw = font::measure_text(note);
            font::draw_text_clipped(fb, (180 - nw / 2).max(22), 98, 316, note, palette::BARK_DARK);

            let safe = if id {
                "Data save kamu tersimpan aman di AppData."
            } else {
                "Your save data is safely stored in AppData."
            };
            let sw = font::measure_text(safe);
            font::draw_text_clipped(fb, (180 - sw / 2).max(22), 114, 316, safe, palette::PINE_BASE);
        }
        UpdateStatus::Extracting { .. } => {
            let msg = if id {
                "Mengekstrak paket update & memverifikasi file..."
            } else {
                "Extracting update package & verifying files..."
            };
            let mw = font::measure_text(msg);
            font::draw_text_clipped(fb, (180 - mw / 2).max(22), 62, 316, msg, palette::INK_PLUM);

            fb.fill_rect(28, 78, 304, 14, palette::DEEP_SLATE);
            fb.stroke_rect(28, 78, 304, 14, palette::INK_PLUM);
            fb.fill_rect(30, 80, 294, 10, palette::AMBER_GOLD);
            fb.fill_rect(30, 80, 294, 2, palette::HONEY_GLOW);
        }
        UpdateStatus::ReadyToRestart { version, .. } => {
            let l1 = if id {
                format!("Codock v{} sudah selesai diunduh & terverifikasi!", version)
            } else {
                format!("Codock v{} downloaded & verified!", version)
            };
            let l2 = if id {
                "Klik RESTART untuk menerapkan update sekarang."
            } else {
                "Click RESTART NOW to apply the update and relaunch."
            };
            fb.fill_rect(24, 56, 312, 48, palette::SAND_HIGHLIGHT);
            fb.stroke_rect(24, 56, 312, 48, palette::CEDAR_BASE);
            font::draw_text_clipped(fb, 30, 64, 300, &l1, palette::PINE_BASE);
            draw_text_wrapped_nlines(fb, 30, 78, 300, l2, palette::INK_PLUM, 2);

            draw_button(
                fb,
                24,
                114,
                182,
                19,
                if id { "RESTART SEKARANG" } else { "RESTART NOW" },
                palette::SAGE_LEAF,
                palette::INK_PLUM,
                hits,
                UiAction::RestartToApplyUpdate,
            );
            draw_button(
                fb,
                214,
                114,
                122,
                19,
                if id { "NANTI" } else { "LATER" },
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::DismissUpdateModal,
            );
        }
        UpdateStatus::Error(err) => {
            fb.fill_rect(24, 56, 312, 48, palette::PARCHMENT_MID);
            fb.stroke_rect(24, 56, 312, 48, palette::TERRACOTTA);
            draw_text_wrapped_nlines(fb, 30, 62, 300, err, palette::TERRACOTTA, 4);

            draw_button(
                fb,
                24,
                114,
                152,
                19,
                if id { "COBA LAGI" } else { "RETRY" },
                palette::AMBER_GOLD,
                palette::INK_PLUM,
                hits,
                UiAction::CheckForUpdates,
            );
            draw_button(
                fb,
                184,
                114,
                152,
                19,
                if id { "TUTUP" } else { "CLOSE" },
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::DismissUpdateModal,
            );
        }
        _ => {
            draw_button(
                fb,
                120,
                114,
                120,
                19,
                if id { "TUTUP" } else { "CLOSE" },
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::DismissUpdateModal,
            );
        }
    }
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

    // Line 3: Gentle Journal note hint (zero modal collision) OR Passive Materials + Break Relax Copy
    if state.journal_has_notification() && !state.meeting_stealth_active {
        font::draw_text_clipped(fb, 74, 96, 260, s.journal_break_note, palette::OAK_WARM);
    } else {
        let sub_line = if haul.materials_dropped > 0 {
            format!(
                "{} +{}  |  {}",
                s.haul_mats_lbl, haul.materials_dropped, s.haul_enjoy_break
            )
        } else {
            s.haul_enjoy_break.to_string()
        };
        font::draw_text_clipped(fb, 74, 96, 260, &sub_line, palette::PINE_BASE);
    }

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
    let modal_open = state.journal_letter_modal.is_some();
    let mut ignored_hits = Vec::new();
    let pane_hits: &mut Vec<HitRect> = if modal_open {
        &mut ignored_hits
    } else {
        hits
    };

    // Level-2 Sub-Tab Bar (y=28..39): [SPOTS] | [JOURN] | [BUNDL] | [DEX] | [PARTY] + status pill
    let sub_tabs = [
        (WorldSubView::Spots, MiniIcon::MapPin, "SPOT", 10, 46, false),
        (
            WorldSubView::Journal,
            MiniIcon::Journal,
            "JRNL",
            58,
            48,
            state.journal_has_notification(),
        ),
        (
            WorldSubView::Bundles,
            MiniIcon::Bundle,
            "BNDL",
            108,
            48,
            state.bundles_has_donatable(),
        ),
        (WorldSubView::Fishpedia, MiniIcon::Fish, "DEX", 158, 42, false),
        (
            WorldSubView::Party,
            MiniIcon::Party,
            "PARTY",
            202,
            56,
            state.mp.in_room(),
        ),
    ];
    for (view, icon, lbl, bx, bw, has_dot) in sub_tabs {
        let act = sub == view;
        draw_icon_label_button(
            fb,
            bx,
            28,
            bw,
            11,
            icon,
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
            pane_hits,
            UiAction::SetWorldSubView(view),
        );
        if has_dot && !act {
            let dot_col = if view == WorldSubView::Party {
                palette::SAGE_LEAF
            } else {
                palette::AMBER_GOLD
            };
            fb.fill_rect(bx + bw - 5, 29, 4, 4, dot_col);
            fb.stroke_rect(bx + bw - 5, 29, 4, 4, palette::INK_PLUM);
        }
    }

    // Recessed right context pill (x=262..350, w=88)
    let (pill_lbl, pill_bg, pill_fg) = match sub {
        WorldSubView::Spots => (
            state.active_biome().def().short_name(state.locale).to_string(),
            palette::CREAM_PAPER,
            palette::PINE_BASE,
        ),
        WorldSubView::Journal => {
            let total_ch = journal::STORY_CHAPTERS.len();
            let done = state.save.journal.claimed_chapters.len().min(total_ch);
            if done >= total_ch {
                ("KEEPER!".to_string(), palette::SAND_HIGHLIGHT, palette::INK_PLUM)
            } else {
                (
                    format!("CH.{}/{}", done, total_ch),
                    palette::CREAM_PAPER,
                    palette::BARK_DARK,
                )
            }
        }
        WorldSubView::Bundles => {
            let total_slots = journal::COZY_BUNDLES.len() * 4;
            let donated: usize = journal::COZY_BUNDLES
                .iter()
                .map(|b| state.bundle_donated_count(b.id))
                .sum();
            let done_all = state.save.journal.grand_bundle_claimed;
            (
                format!("{}/{}", donated, total_slots),
                if done_all {
                    palette::SAND_HIGHLIGHT
                } else {
                    palette::CREAM_PAPER
                },
                if done_all {
                    palette::INK_PLUM
                } else {
                    palette::PINE_BASE
                },
            )
        }
        WorldSubView::Fishpedia => {
            let (disc, tot) = state.base_discovered_fish_count();
            (
                format!("{}/{}", disc, tot),
                if tot > 0 && disc >= tot {
                    palette::SAND_HIGHLIGHT
                } else {
                    palette::CREAM_PAPER
                },
                if tot > 0 && disc >= tot {
                    palette::INK_PLUM
                } else {
                    palette::PINE_BASE
                },
            )
        }
        WorldSubView::Party => {
            use crate::net::room::ConnectionStatus;
            if let Some(code) = state.mp.room_code.as_deref() {
                (
                    format!("{} ({})", code, state.mp.members.len().max(1)),
                    palette::SAGE_LEAF,
                    palette::CREAM_PAPER,
                )
            } else {
                match state.mp.status {
                    ConnectionStatus::Connected => (
                        "ONLINE".to_string(),
                        palette::CREAM_PAPER,
                        palette::PINE_BASE,
                    ),
                    ConnectionStatus::Connecting | ConnectionStatus::Reconnecting => (
                        "SYNC..".to_string(),
                        palette::HONEY_GLOW,
                        palette::INK_PLUM,
                    ),
                    ConnectionStatus::Offline => (
                        "OFFLINE".to_string(),
                        palette::PARCHMENT_MID,
                        palette::DEEP_SLATE,
                    ),
                }
            }
        }
    };
    draw_status_pill(fb, 262, 28, 88, 11, &pill_lbl, pill_bg, pill_fg);

    match sub {
        WorldSubView::Spots => render_world_spots_pane(fb, assets, state, s, pane_hits),
        WorldSubView::Journal => render_world_journal_pane(fb, state, s, pane_hits),
        WorldSubView::Bundles => render_world_bundles_pane(fb, assets, state, s, pane_hits),
        WorldSubView::Fishpedia => render_world_fishpedia_pane(fb, assets, state, s, pane_hits),
        WorldSubView::Party => render_world_party_pane(fb, state, pane_hits),
    }

    if let Some(letter_id) = state.journal_letter_modal.as_deref() {
        render_story_letter_modal(fb, assets, state, s, letter_id, hits);
    }
}

/// Feature 27 (Phase M1) — `WORLD -> PARTY`: Cozy Room Multiplayer Lobby & Ephemeral Chat.
/// Strictly fits inside Expanded top content viewport `x = 10..350, y = 41..143` (102px tall)
/// so the lower Companion Card & Live Diorama (`y = 148..240`) stay 100% unobstructed!
fn render_world_party_pane(
    fb: &mut Framebuffer,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    use crate::core::i18n::Locale;
    use crate::net::protocol::EMOTE_IDS;
    use crate::net::room::ConnectionStatus;

    let is_id = state.locale == Locale::Id;

    if state.mp.in_room() {
        let code = state.mp.room_code.as_deref().unwrap_or("------");
        let is_host = state.mp.is_host();
        let active_biome = state.active_biome();
        let visiting_locked = !state.is_biome_unlocked(active_biome);

        // Top Room Header Bar (x=10..350, y=41..54, h=13)
        fb.fill_rect(10, 41, 340, 13, palette::CREAM_PAPER);
        fb.stroke_rect(10, 41, 340, 13, palette::INK_PLUM);
        let code_lbl = format!("ROOM:{code}");
        font::draw_text(fb, 13, 44, &code_lbl, palette::INK_PLUM);

        draw_button(
            fb,
            82,
            42,
            32,
            11,
            "COPY",
            palette::HONEY_GLOW,
            palette::INK_PLUM,
            hits,
            UiAction::MpCopyRoomCode,
        );

        let spot_tag = if visiting_locked {
            format!("{}*", active_biome.def().short_name(state.locale))
        } else {
            active_biome.def().short_name(state.locale).to_string()
        };
        draw_status_pill(
            fb,
            116,
            42,
            52,
            11,
            &spot_tag,
            if visiting_locked {
                palette::WATER_FOAM
            } else {
                palette::PARCHMENT_MID
            },
            palette::PINE_BASE,
        );

        if is_host {
            let lock_lbl = if state.mp.room_locked { "LOCK" } else { "OPEN" };
            draw_button(
                fb,
                170,
                42,
                34,
                11,
                lock_lbl,
                if state.mp.room_locked {
                    palette::AMBER_GOLD
                } else {
                    palette::PARCHMENT_MID
                },
                palette::INK_PLUM,
                hits,
                UiAction::MpHostToggleLock,
            );
        }

        // Compact Privacy Toggles right in the header bar (x=207..296)
        draw_button(
            fb,
            207,
            42,
            30,
            11,
            if state.save.settings.mp_mute_chat { "MUTE" } else { "CHAT" },
            if state.save.settings.mp_mute_chat {
                palette::TERRACOTTA
            } else {
                palette::SAGE_LEAF
            },
            palette::CREAM_PAPER,
            hits,
            UiAction::MpToggleMuteChat,
        );
        draw_button(
            fb,
            239,
            42,
            28,
            11,
            if state.save.settings.mp_hide_guests_deep_work { "HID" } else { "VIS" },
            palette::PARCHMENT_MID,
            palette::INK_PLUM,
            hits,
            UiAction::MpToggleHideDeepWork,
        );
        draw_button(
            fb,
            269,
            42,
            27,
            11,
            if state.save.settings.mp_mute_guest_sfx { "S:0" } else { "SFX" },
            if state.save.settings.mp_mute_guest_sfx {
                palette::PARCHMENT_MID
            } else {
                palette::HONEY_GLOW
            },
            palette::INK_PLUM,
            hits,
            UiAction::MpToggleMuteGuestSfx,
        );

        draw_button(
            fb,
            299,
            42,
            49,
            11,
            if is_id { "KELUAR" } else { "LEAVE" },
            palette::TERRACOTTA,
            palette::CREAM_PAPER,
            hits,
            UiAction::MpLeaveRoom,
        );

        // Left Column (x=10..136, y=56..143): Roster (56..113) + 6 Emotes (115..143)
        fb.fill_rect(10, 56, 126, 57, palette::CREAM_PAPER);
        fb.stroke_rect(10, 56, 126, 57, palette::INK_PLUM);
        let vis_count = (1 + state.mp.visible_other_anglers().len()).min(4);
        let roster_hdr = format!("ROSTER {} ({} VIS)", state.mp.members.len().max(1), vis_count);
        font::draw_text_clipped(fb, 14, 58, 118, &roster_hdr, palette::BARK_DARK);
        fb.fill_rect(12, 66, 122, 1, palette::PARCHMENT_MID);

        let host_id = state.mp.host_id.as_deref().unwrap_or("");
        for (idx, m) in state.mp.members.iter().take(4).enumerate() {
            let ry = 68 + (idx as i32) * 11;
            let dot = if m.is_focusing {
                palette::SAGE_LEAF
            } else {
                palette::AMBER_GOLD
            };
            fb.fill_rect(14, ry + 3, 3, 3, dot);
            fb.stroke_rect(13, ry + 2, 5, 5, palette::INK_PLUM);
            let crown = if m.player_id == host_id { "*" } else { "" };
            let row_txt = format!("{}{}", crown, m.nickname);
            font::draw_text_clipped(fb, 20, ry + 1, 94, &row_txt, palette::INK_PLUM);
            if is_host && m.player_id != state.mp.local_player_id {
                draw_button(
                    fb,
                    120,
                    ry,
                    13,
                    9,
                    "X",
                    palette::CORAL_FISH,
                    palette::CREAM_PAPER,
                    hits,
                    UiAction::MpHostKick(m.player_id.clone()),
                );
            }
        }

        // 6 Cozy Pixel Emotes Strip (y=115..143, h=28)
        fb.fill_rect(10, 115, 126, 28, palette::CREAM_PAPER);
        fb.stroke_rect(10, 115, 126, 28, palette::INK_PLUM);
        for (idx, (eid, lbl)) in EMOTE_IDS.iter().enumerate() {
            let col = (idx % 3) as i32;
            let row = (idx / 3) as i32;
            let bx = 13 + col * 40;
            let by = 118 + row * 12;
            draw_button(
                fb,
                bx,
                by,
                38,
                10,
                lbl,
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::MpSendEmote((*eid).to_string()),
            );
        }

        // Right Column (x=140..350, y=56..143, h=87): Ephemeral RAM Chat + Quick Phrases + Input
        fb.fill_rect(140, 56, 210, 87, palette::CREAM_PAPER);
        fb.stroke_rect(140, 56, 210, 87, palette::INK_PLUM);
        font::draw_text(
            fb,
            144,
            58,
            if is_id { "CHAT ROOM (RAM ONLY)" } else { "ROOM CHAT (RAM ONLY)" },
            palette::BARK_DARK,
        );
        fb.fill_rect(142, 66, 206, 1, palette::PARCHMENT_MID);

        // Ephemeral chat feed (4 recent lines, y=68..108)
        if state.mp.ephemeral_chat.is_empty() {
            let empty_msg = if is_id {
                "Auto-hapus saat keluar room!"
            } else {
                "Auto-wiped when room closes!"
            };
            font::draw_text_clipped(fb, 145, 84, 200, empty_msg, palette::DEEP_SLATE);
        } else {
            let total = state.mp.ephemeral_chat.len();
            let skip = total.saturating_sub(4);
            for (row_idx, entry) in state.mp.ephemeral_chat.iter().skip(skip).enumerate() {
                let cy = 68 + (row_idx as i32) * 10;
                let line = format!("{}: {}", entry.nickname, entry.text);
                font::draw_text_clipped(fb, 144, cy, 202, &line, palette::INK_PLUM);
            }
        }

        // 6 Quick Phrases compact row (y=111..122)
        fb.fill_rect(142, 109, 206, 1, palette::PARCHMENT_MID);
        let short_phrases = [
            ("focus_go", "FOC"),
            ("coffee_break", "COF"),
            ("nice_catch", "NIC"),
            ("keep_going", "GO!"),
            ("hello_all", "HI!"),
            ("gg_session", "GG!"),
        ];
        for (idx, (pid, lbl)) in short_phrases.iter().enumerate() {
            let bx = 143 + (idx as i32) * 34;
            draw_button(
                fb,
                bx,
                111,
                32,
                11,
                lbl,
                palette::PARCHMENT_MID,
                palette::INK_PLUM,
                hits,
                UiAction::MpSendQuickPhrase((*pid).to_string()),
            );
        }

        // Custom Ephemeral Chat Input (y=125..139) + SEND button
        let chat_focused = state.mp.focused_input == Some("chat");
        fb.fill_rect(143, 125, 162, 14, palette::CREAM_PAPER);
        fb.stroke_rect(
            143,
            125,
            162,
            14,
            if chat_focused {
                palette::AMBER_GOLD
            } else {
                palette::INK_PLUM
            },
        );
        let chat_preview = if state.mp.chat_input.is_empty() && !chat_focused {
            if is_id { "Ketik pesan (80 maks)..." } else { "Type msg (80 max)..." }
        } else {
            state.mp.chat_input.as_str()
        };
        let chat_col = if state.mp.chat_input.is_empty() && !chat_focused {
            palette::DEEP_SLATE
        } else {
            palette::INK_PLUM
        };
        let shown_chat = if chat_focused {
            format!("{}_", state.mp.chat_input)
        } else {
            chat_preview.to_string()
        };
        font::draw_text_clipped(fb, 146, 129, 156, &shown_chat, chat_col);
        hits.push(HitRect::new(143, 125, 162, 14, UiAction::MpFocusInput("chat")));

        draw_button(
            fb,
            308,
            125,
            39,
            14,
            if is_id { "KIRIM" } else { "SEND" },
            palette::SAGE_LEAF,
            palette::CREAM_PAPER,
            hits,
            UiAction::MpSendChat,
        );
        return;
    }

    // =========================================================================
    // LOBBY VIEW (Not currently in a room — strictly fits y = 41..143!)
    // =========================================================================
    let connected = state.mp.status == ConnectionStatus::Connected;
    let busy = matches!(
        state.mp.status,
        ConnectionStatus::Connecting | ConnectionStatus::Reconnecting
    );

    // Left Column Top Card (x=10..176, y=41..98): Identity + 1-Click Create Room (optional [LAN] host)
    fb.fill_rect(10, 41, 166, 57, palette::CREAM_PAPER);
    fb.stroke_rect(10, 41, 166, 57, palette::INK_PLUM);

    // Nickname input box (y=43..54) + tiny [LAN] toggle for self-hosters
    let nick_foc = state.mp.focused_input == Some("nick");
    font::draw_text(fb, 13, 46, "NAME", palette::DEEP_SLATE);
    fb.fill_rect(40, 43, 102, 11, palette::CREAM_PAPER);
    fb.stroke_rect(
        40,
        43,
        102,
        11,
        if nick_foc {
            palette::AMBER_GOLD
        } else {
            palette::INK_PLUM
        },
    );
    let nick_disp = if nick_foc {
        format!("{}_", state.mp.nick_input)
    } else {
        state.mp.nick_input.clone()
    };
    font::draw_text_clipped(fb, 43, 46, 96, &nick_disp, palette::INK_PLUM);
    hits.push(HitRect::new(40, 43, 102, 11, UiAction::MpFocusInput("nick")));

    draw_button(
        fb,
        145,
        43,
        28,
        11,
        "LAN",
        if state.mp.show_custom_host {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        },
        if state.mp.show_custom_host {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::MpToggleCustomHost,
    );

    if state.mp.show_custom_host {
        // Optional LAN / Custom Server URL editor
        let srv_foc = state.mp.focused_input == Some("server");
        font::draw_text(fb, 13, 59, "HOST", palette::DEEP_SLATE);
        fb.fill_rect(40, 56, 132, 11, palette::CREAM_PAPER);
        fb.stroke_rect(
            40,
            56,
            132,
            11,
            if srv_foc {
                palette::AMBER_GOLD
            } else {
                palette::INK_PLUM
            },
        );
        let srv_disp = if srv_foc {
            format!("{}_", state.mp.server_url_input)
        } else {
            state.mp.server_url_input.clone()
        };
        font::draw_text_clipped(fb, 43, 59, 126, &srv_disp, palette::INK_PLUM);
        hits.push(HitRect::new(40, 56, 132, 11, UiAction::MpFocusInput("server")));

        if connected || busy {
            draw_button(
                fb,
                13,
                70,
                160,
                11,
                if is_id { "PUTUSKAN SERVER" } else { "DISCONNECT" },
                palette::TERRACOTTA,
                palette::CREAM_PAPER,
                hits,
                UiAction::MpDisconnect,
            );
        } else {
            draw_button(
                fb,
                13,
                70,
                160,
                11,
                if is_id { "HUBUNGKAN SERVER" } else { "CONNECT SERVER" },
                palette::SAGE_LEAF,
                palette::CREAM_PAPER,
                hits,
                UiAction::MpConnect,
            );
        }

        draw_button(
            fb,
            13,
            83,
            78,
            12,
            if is_id { "+ PRIVAT" } else { "+ PRIVATE" },
            palette::OAK_WARM,
            palette::CREAM_PAPER,
            hits,
            UiAction::MpCreateRoom(false),
        );
        draw_button(
            fb,
            95,
            83,
            78,
            12,
            if is_id { "+ PUBLIK" } else { "+ PUBLIC" },
            palette::HONEY_GLOW,
            palette::INK_PLUM,
            hits,
            UiAction::MpCreateRoom(true),
        );
    } else {
        // Default 1-Click Cozy Mode: Auto-connects to wss://codock.distnc.my.id/ws!
        draw_button(
            fb,
            13,
            58,
            160,
            16,
            if is_id { "+ BUAT ROOM PRIVAT" } else { "+ CREATE PRIVATE ROOM" },
            palette::OAK_WARM,
            palette::CREAM_PAPER,
            hits,
            UiAction::MpCreateRoom(false),
        );
        draw_button(
            fb,
            13,
            78,
            160,
            16,
            if is_id { "+ BUAT ROOM PUBLIK" } else { "+ CREATE PUBLIC ROOM" },
            palette::HONEY_GLOW,
            palette::INK_PLUM,
            hits,
            UiAction::MpCreateRoom(true),
        );
    }

    // Left Column Bottom Card (x=10..176, y=100..143): Join Code + Privacy + Status
    fb.fill_rect(10, 100, 166, 43, palette::CREAM_PAPER);
    fb.stroke_rect(10, 100, 166, 43, palette::INK_PLUM);
    let code_foc = state.mp.focused_input == Some("code");
    fb.fill_rect(13, 103, 102, 12, palette::CREAM_PAPER);
    fb.stroke_rect(
        13,
        103,
        102,
        12,
        if code_foc {
            palette::AMBER_GOLD
        } else {
            palette::INK_PLUM
        },
    );
    let code_disp = if state.mp.join_code_input.is_empty() && !code_foc {
        "CODE: AB12CD".to_string()
    } else if code_foc {
        format!("{}_", state.mp.join_code_input)
    } else {
        state.mp.join_code_input.clone()
    };
    font::draw_text_clipped(
        fb,
        16,
        106,
        96,
        &code_disp,
        if state.mp.join_code_input.is_empty() && !code_foc {
            palette::DEEP_SLATE
        } else {
            palette::INK_PLUM
        },
    );
    hits.push(HitRect::new(13, 103, 102, 12, UiAction::MpFocusInput("code")));

    draw_button(
        fb,
        118,
        103,
        55,
        12,
        if is_id { "GABUNG" } else { "JOIN" },
        palette::SAGE_LEAF,
        palette::CREAM_PAPER,
        hits,
        UiAction::MpJoinCodeInput,
    );

    // Privacy row (y=117..128)
    draw_button(
        fb,
        13,
        117,
        52,
        11,
        if state.save.settings.mp_mute_chat { "CHAT:0" } else { "CHAT:1" },
        if state.save.settings.mp_mute_chat {
            palette::TERRACOTTA
        } else {
            palette::PARCHMENT_MID
        },
        if state.save.settings.mp_mute_chat {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::MpToggleMuteChat,
    );
    draw_button(
        fb,
        67,
        117,
        52,
        11,
        if state.save.settings.mp_hide_guests_deep_work { "DEEP:0" } else { "DEEP:1" },
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::MpToggleHideDeepWork,
    );
    draw_button(
        fb,
        121,
        117,
        52,
        11,
        if state.save.settings.mp_mute_guest_sfx { "SFX:0" } else { "SFX:1" },
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::MpToggleMuteGuestSfx,
    );

    let note = state.mp.last_status_note.as_deref().unwrap_or(if is_id {
        "Bebas mampir | Host+3 | Chat RAM"
    } else {
        "Free visit | Host+3 | RAM Chat"
    });
    font::draw_text_clipped(fb, 14, 132, 158, note, palette::PINE_BASE);

    // Right Column (x=180..350, w=170, y=41..143): Public Cozy Rooms Directory
    fb.fill_rect(180, 41, 170, 102, palette::CREAM_PAPER);
    fb.stroke_rect(180, 41, 170, 102, palette::INK_PLUM);
    font::draw_text(
        fb,
        184,
        45,
        if is_id { "ROOM PUBLIK" } else { "PUBLIC ROOMS" },
        palette::BARK_DARK,
    );
    draw_button(
        fb,
        294,
        43,
        52,
        11,
        if is_id { "SEGAR" } else { "REFRSH" },
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::MpRefreshPublicRooms,
    );
    fb.fill_rect(182, 56, 166, 1, palette::PARCHMENT_MID);

    if state.mp.public_rooms.is_empty() {
        let msg1 = if connected {
            if is_id { "Belum ada room publik." } else { "No public rooms open." }
        } else if is_id {
            "Hubungkan ke server dulu"
        } else {
            "Connect to browse rooms"
        };
        let msg2 = if is_id { "Klik + PUBLIK untuk buka!" } else { "Click + PUBLIC to host!" };
        font::draw_text_clipped(fb, 186, 84, 158, msg1, palette::DEEP_SLATE);
        font::draw_text_clipped(fb, 186, 98, 158, msg2, palette::BARK_DARK);
    } else {
        for (idx, room) in state.mp.public_rooms.iter().take(3).enumerate() {
            let ry = 59 + (idx as i32) * 27;
            fb.fill_rect(184, ry, 162, 24, palette::PARCHMENT_MID);
            fb.stroke_rect(184, ry, 162, 24, palette::INK_PLUM);
            let b_short = BiomeId::from_id(&room.biome_id).def().short_name(state.locale);
            let top_line = format!(
                "{} | {} ({}/{})",
                room.room_code, b_short, room.member_count, room.max_members
            );
            font::draw_text_clipped(fb, 188, ry + 3, 118, &top_line, palette::INK_PLUM);
            let sub_line = format!("Host: {}", room.host_name);
            font::draw_text_clipped(fb, 188, ry + 13, 118, &sub_line, palette::BARK_DARK);
            draw_button(
                fb,
                310,
                ry + 4,
                32,
                16,
                "JOIN",
                palette::SAGE_LEAF,
                palette::CREAM_PAPER,
                hits,
                UiAction::MpJoinRoom(room.room_code.clone()),
            );
        }
    }
}

/// Feature 21 — `WORLD -> JOURNAL`: Guided 4-Chapter Main Story & Grandpa's Letters.
fn render_world_journal_pane(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let ch_idx = state
        .journal_selected_chapter
        .min(journal::STORY_CHAPTERS.len() - 1);
    let ch = &journal::STORY_CHAPTERS[ch_idx];
    let unlocked = journal::is_chapter_unlocked(&state.save, ch);
    let claimed = journal::is_chapter_claimed(&state.save, ch.id);
    let ready = journal::is_chapter_ready_to_claim(state, ch);

    // Row 1 (y=42..53): 5 Chapter pills + [LETTERS] archive button
    for (idx, c) in journal::STORY_CHAPTERS.iter().enumerate() {
        let bx = 10 + (idx as i32) * 54;
        let bw = 52;
        let sel = idx == ch_idx;
        let c_unlk = journal::is_chapter_unlocked(&state.save, c);
        let c_done = journal::is_chapter_claimed(&state.save, c.id);
        let c_rdy = journal::is_chapter_ready_to_claim(state, c);
        let short = match c.biome {
            BiomeId::CozyRiverbank => "RIV",
            BiomeId::BambooMistGorge => "BMB",
            BiomeId::CoralCove => "CRL",
            BiomeId::MapleVale => "MPL",
            BiomeId::FrostpineValley => "FRS",
        };
        let lbl = if c_done {
            format!("v{}:{}", c.chapter_num, short)
        } else if c_rdy {
            format!("*{}:{}", c.chapter_num, short)
        } else {
            format!("{}:{}", c.chapter_num, short)
        };
        let (bg, fg) = if sel {
            (palette::DENIM_COZY, palette::CREAM_PAPER)
        } else if c_rdy {
            (palette::AMBER_GOLD, palette::INK_PLUM)
        } else if c_done {
            (palette::SAGE_LEAF, palette::INK_PLUM)
        } else if c_unlk {
            (palette::PARCHMENT_MID, palette::INK_PLUM)
        } else {
            (palette::CREAM_PAPER, palette::MUTED_STONE)
        };
        draw_button(
            fb,
            bx,
            42,
            bw,
            11,
            &lbl,
            bg,
            fg,
            hits,
            UiAction::SelectJournalChapter(idx),
        );
    }

    // [LETTERS] archive shortcut (opens first unread letter, or latest unlocked letter)
    let unread_letter = journal::STORY_LETTERS
        .iter()
        .find(|l| journal::is_letter_unread(&state.save, l));
    let target_letter_id = unread_letter
        .or_else(|| {
            journal::STORY_LETTERS
                .iter()
                .rev()
                .find(|l| journal::is_letter_unlocked(&state.save, l))
        })
        .map(|l| l.id)
        .unwrap_or("letter_ch1_intro");
    draw_icon_label_button(
        fb,
        280,
        42,
        70,
        11,
        MiniIcon::Envelope,
        s.journal_letters_lbl,
        if unread_letter.is_some() {
            palette::AMBER_GOLD
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        UiAction::OpenStoryLetter(target_letter_id.to_string()),
    );

    // Left Card (x=10..214, w=204, y=56..140, h=84): Chapter Title + 4 Checklist Objectives
    fb.fill_rect(10, 56, 204, 84, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 56, 204, 84, palette::CEDAR_BASE);
    font::draw_text_clipped(
        fb,
        14,
        59,
        196,
        ch.title(state.locale),
        if unlocked {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
    );
    fb.fill_rect(14, 68, 196, 1, palette::CEDAR_BASE);

    let mut done_count = 0usize;
    for (i, obj) in ch.objectives.iter().enumerate() {
        let ry = 72 + (i as i32) * 14;
        let (cur, target, done) = journal::eval_objective(state, obj.kind);
        let obj_done = claimed || done;
        if obj_done {
            done_count += 1;
        }

        // Checkbox
        fb.fill_rect(
            14,
            ry,
            9,
            9,
            if obj_done {
                palette::SAGE_LEAF
            } else {
                palette::CREAM_PAPER
            },
        );
        fb.stroke_rect(14, ry, 9, 9, palette::INK_PLUM);
        if obj_done {
            fb.put_pixel(16, ry + 4, palette::INK_PLUM);
            fb.put_pixel(17, ry + 5, palette::INK_PLUM);
            fb.put_pixel(18, ry + 6, palette::INK_PLUM);
            fb.put_pixel(19, ry + 5, palette::INK_PLUM);
            fb.put_pixel(20, ry + 4, palette::INK_PLUM);
            fb.put_pixel(21, ry + 3, palette::INK_PLUM);
        }

        // Counter on right
        let cnt = if obj_done {
            "OK".to_string()
        } else if target == 100 {
            format!("{}%", cur)
        } else {
            format!("{}/{}", cur, target)
        };
        let cw = font::measure_text(&cnt);
        font::draw_text(
            fb,
            210 - cw,
            ry + 1,
            &cnt,
            if obj_done {
                palette::PINE_BASE
            } else {
                palette::BARK_DARK
            },
        );

        let max_lbl_w = (207 - cw - 26).max(60);
        font::draw_text_clipped(
            fb,
            26,
            ry + 1,
            max_lbl_w,
            obj.label(state.locale),
            if !unlocked {
                palette::MUTED_STONE
            } else if obj_done {
                palette::PINE_BASE
            } else {
                palette::INK_PLUM
            },
        );
    }

    // Bottom Progress Bar inside Left Card (x=14..210, y=130..136)
    fb.fill_rect(14, 130, 196, 6, palette::DEEP_SLATE);
    let fill_w = ((194 * done_count as i32) / 4).clamp(0, 194);
    if fill_w > 0 {
        fb.fill_rect(
            15,
            131,
            fill_w,
            4,
            if done_count >= 4 {
                palette::SAGE_LEAF
            } else {
                palette::AMBER_GOLD
            },
        );
    }

    // Right Column (x=218..350, w=132, y=56..140, h=84): Grandpa's Note + Reward + Claim CTA
    let intro_letter = journal::find_letter(ch.intro_letter_id);
    let letter_unlk = intro_letter
        .map(|l| journal::is_letter_unlocked(&state.save, l))
        .unwrap_or(false);
    let letter_unread = intro_letter
        .map(|l| journal::is_letter_unread(&state.save, l))
        .unwrap_or(false);

    // Parchment Note Box (y=56..98, h=42)
    fb.fill_rect(218, 56, 132, 42, palette::CREAM_PAPER);
    fb.stroke_rect(218, 56, 132, 42, palette::CEDAR_BASE);
    font::draw_text_clipped(fb, 222, 59, 96, s.journal_grandpa_lbl, palette::OAK_WARM);
    if letter_unread {
        let nw = font::measure_text("NEW");
        font::draw_text(fb, 346 - nw, 59, "NEW", palette::TERRACOTTA);
    }
    let ltitle = if letter_unlk {
        intro_letter
            .map(|l| l.title(state.locale))
            .unwrap_or(s.journal_grandpa_lbl)
    } else {
        s.locked_lbl
    };
    font::draw_text_clipped(
        fb,
        222,
        69,
        124,
        ltitle,
        if letter_unlk {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
    );
    if letter_unlk {
        draw_icon_label_button(
            fb,
            222,
            81,
            124,
            13,
            MiniIcon::Envelope,
            s.journal_read_btn,
            if letter_unread {
                palette::AMBER_GOLD
            } else {
                palette::PARCHMENT_MID
            },
            palette::INK_PLUM,
            hits,
            UiAction::OpenStoryLetter(ch.intro_letter_id.to_string()),
        );
    } else {
        fb.fill_rect(222, 81, 124, 13, palette::PARCHMENT_MID);
        fb.stroke_rect(222, 81, 124, 13, palette::CEDAR_BASE);
        let lw = font::measure_text(s.locked_lbl);
        font::draw_text(fb, 222 + ((124 - lw) / 2).max(2), 84, s.locked_lbl, palette::MUTED_STONE);
    }

    // Reward Box (y=100..121, h=21)
    fb.fill_rect(
        218,
        100,
        132,
        21,
        if ready {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        },
    );
    fb.stroke_rect(218, 100, 132, 21, palette::CEDAR_BASE);
    draw_text_wrapped_nlines(
        fb,
        222,
        102,
        124,
        ch.reward_summary(state.locale),
        palette::PINE_BASE,
        2,
    );

    // Bottom Claim / Progress CTA (y=124..140, h=16)
    if claimed {
        fb.fill_rect(218, 124, 132, 16, palette::SAGE_LEAF);
        fb.stroke_rect(218, 124, 132, 16, palette::INK_PLUM);
        let dw = font::measure_text(s.journal_done_lbl);
        font::draw_text_clipped(
            fb,
            218 + ((132 - dw) / 2).max(2),
            129,
            128,
            s.journal_done_lbl,
            palette::INK_PLUM,
        );
    } else if ready {
        draw_button(
            fb,
            218,
            124,
            132,
            16,
            s.journal_claim_btn,
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            UiAction::ClaimStoryChapter(ch.id.to_string()),
        );
    } else if !unlocked {
        fb.fill_rect(218, 124, 132, 16, palette::MUTED_STONE);
        fb.stroke_rect(218, 124, 132, 16, palette::INK_PLUM);
        let lbl = match state.locale {
            i18n::Locale::En => format!("Finish Ch.{} First", ch.chapter_num.saturating_sub(1)),
            i18n::Locale::Id => format!("Tamat Bab {} Dulu", ch.chapter_num.saturating_sub(1)),
        };
        let lw = font::measure_text(&lbl);
        font::draw_text_clipped(
            fb,
            218 + ((132 - lw) / 2).max(2),
            129,
            128,
            &lbl,
            palette::CREAM_PAPER,
        );
    } else {
        fb.fill_rect(218, 124, 132, 16, palette::CREAM_PAPER);
        fb.stroke_rect(218, 124, 132, 16, palette::CEDAR_BASE);
        let lbl = format!("Progress: {}/4", done_count);
        let lw = font::measure_text(&lbl);
        font::draw_text_clipped(
            fb,
            218 + ((132 - lw) / 2).max(2),
            129,
            128,
            &lbl,
            palette::BARK_DARK,
        );
    }
}

/// Cozy Parchment Letter Reader Overlay inside the `360x150` top dashboard panel.
fn render_story_letter_modal(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    letter_id: &str,
    hits: &mut Vec<HitRect>,
) {
    let Some(letter) = journal::find_letter(letter_id) else {
        return;
    };

    // Parchment Card (x=16..344, y=28..141, 328x113)
    fb.fill_rect(16, 28, 328, 113, palette::CREAM_PAPER);
    fb.stroke_rect(16, 28, 328, 113, palette::INK_PLUM);
    fb.stroke_rect(17, 29, 326, 111, palette::AMBER_GOLD);

    // Header Ribbon (y=30..46)
    fb.fill_rect(18, 30, 324, 16, palette::OAK_WARM);
    fb.fill_rect(18, 46, 324, 1, palette::INK_PLUM);
    let spf = ((state.anim_time * 3.0) as usize) % 4;
    fb.blit_sprite(assets.get("vfx_sparkle"), spf, 22, 32, None);
    let hdr = format!("{}: {}", s.journal_grandpa_lbl, letter.title(state.locale));
    font::draw_text_clipped(fb, 36, 34, 286, &hdr, palette::HONEY_GLOW);

    draw_button(
        fb,
        327,
        32,
        13,
        12,
        "x",
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        UiAction::CloseStoryLetter,
    );

    // Wrapped full letter body (x=24..336, w=312, y=52..106 -> up to 6 crisp lines!)
    draw_text_wrapped_nlines(
        fb,
        24,
        52,
        312,
        letter.body(state.locale),
        palette::INK_PLUM,
        6,
    );

    let sig = match state.locale {
        i18n::Locale::En => "- Grandpa",
        i18n::Locale::Id => "- Kakek",
    };
    let sw = font::measure_text(sig);
    font::draw_text(fb, 336 - sw, 108, sig, palette::OAK_WARM);

    // Footer separator + Letter Archive Switcher [1][2][3][4][*] + [CLOSE]
    fb.fill_rect(22, 118, 316, 1, palette::CEDAR_BASE);
    for (idx, l) in journal::STORY_LETTERS.iter().enumerate() {
        let bx = 22 + (idx as i32) * 26;
        let unlk = journal::is_letter_unlocked(&state.save, l);
        let active = l.id == letter.id;
        let unread = journal::is_letter_unread(&state.save, l);
        if unlk {
            draw_button(
                fb,
                bx,
                122,
                23,
                14,
                l.chapter_tag,
                if active {
                    palette::DENIM_COZY
                } else if unread {
                    palette::AMBER_GOLD
                } else {
                    palette::PARCHMENT_MID
                },
                if active {
                    palette::CREAM_PAPER
                } else {
                    palette::INK_PLUM
                },
                hits,
                UiAction::OpenStoryLetter(l.id.to_string()),
            );
        } else {
            fb.fill_rect(bx, 122, 23, 14, palette::PARCHMENT_MID);
            fb.stroke_rect(bx, 122, 23, 14, palette::CEDAR_BASE);
            let tw = font::measure_text("-");
            font::draw_text(fb, bx + (23 - tw) / 2, 126, "-", palette::MUTED_STONE);
        }
    }

    let close_lbl = match state.locale {
        i18n::Locale::En => "CLOSE",
        i18n::Locale::Id => "TUTUP",
    };
    draw_button(
        fb,
        270,
        122,
        68,
        14,
        close_lbl,
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::CloseStoryLetter,
    );
}

/// Feature 21 — `WORLD -> BUNDLES`: Manual-Donation Cozy Bundles (Stardew Community Center style).
fn render_world_bundles_pane(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let b_idx = state
        .bundle_selected_idx
        .min(journal::COZY_BUNDLES.len() - 1);
    let bundle = &journal::COZY_BUNDLES[b_idx];
    let slot_idx = state.bundle_selected_slot.min(bundle.slots.len() - 1);
    let bundle_unlk = state.is_bundle_unlocked(bundle);
    let donated_cnt = state.bundle_donated_count(bundle.id);

    // Row 1 (y=42..53): 5 Biome Bundle selector pills + total completed sets pill
    for (idx, b) in journal::COZY_BUNDLES.iter().enumerate() {
        let bx = 10 + (idx as i32) * 54;
        let bw = 52;
        let sel = idx == b_idx;
        let unlk = state.is_bundle_unlocked(b);
        let done = state.is_bundle_claimed(b.id);
        let cnt = state.bundle_donated_count(b.id);
        let has_rdy = unlk
            && b.slots.iter().enumerate().any(|(i, sl)| {
                !state.is_bundle_slot_donated(b.id, i) && state.bundle_slot_availability(sl).2
            });
        let short = match b.biome {
            BiomeId::CozyRiverbank => "RIV",
            BiomeId::BambooMistGorge => "BMB",
            BiomeId::CoralCove => "CRL",
            BiomeId::MapleVale => "MPL",
            BiomeId::FrostpineValley => "FRS",
        };
        let lbl = if done {
            format!("{} OK", short)
        } else {
            format!("{} {}/4", short, cnt)
        };
        let (bg, fg) = if sel {
            (palette::DENIM_COZY, palette::CREAM_PAPER)
        } else if has_rdy {
            (palette::AMBER_GOLD, palette::INK_PLUM)
        } else if done {
            (palette::SAGE_LEAF, palette::INK_PLUM)
        } else if unlk {
            (palette::PARCHMENT_MID, palette::INK_PLUM)
        } else {
            (palette::CREAM_PAPER, palette::MUTED_STONE)
        };
        draw_button(
            fb,
            bx,
            42,
            bw,
            11,
            &lbl,
            bg,
            fg,
            hits,
            UiAction::SelectBundle(idx),
        );
    }

    let sets_lbl = format!(
        "SETS {}/{}",
        state.save.journal.claimed_bundles.len(),
        journal::COZY_BUNDLES.len()
    );
    fb.fill_rect(
        280,
        42,
        70,
        11,
        if state.save.journal.grand_bundle_claimed {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        },
    );
    fb.stroke_rect(280, 42, 70, 11, palette::CEDAR_BASE);
    let sw = font::measure_text(&sets_lbl);
    font::draw_text_clipped(
        fb,
        280 + ((70 - sw) / 2).max(2),
        44,
        66,
        &sets_lbl,
        palette::PINE_BASE,
    );

    // Left Offering Card (x=10..212, w=202, y=56..140, h=84)
    fb.fill_rect(10, 56, 202, 84, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 56, 202, 84, palette::CEDAR_BASE);
    font::draw_text_clipped(
        fb,
        14,
        59,
        158,
        bundle.name(state.locale),
        if bundle_unlk {
            palette::INK_PLUM
        } else {
            palette::MUTED_STONE
        },
    );
    let prog = format!("{}/4", donated_cnt);
    let prw = font::measure_text(&prog);
    font::draw_text(
        fb,
        208 - prw,
        59,
        &prog,
        if donated_cnt >= 4 {
            palette::PINE_BASE
        } else {
            palette::BARK_DARK
        },
    );

    // 4 Chunky Visual Offering Slots (y=70..108, w=45, h=38)
    for (i, sl) in bundle.slots.iter().enumerate() {
        let sx = 14 + (i as i32) * 49;
        let sy = 70;
        let sel = i == slot_idx;
        let donated = state.is_bundle_slot_donated(bundle.id, i);
        let (unlk_avail, _lock_avail, rdy) = state.bundle_slot_availability(sl);
        let discovered = match sl.kind {
            journal::BundleItemKind::Fish { item_id } => state
                .save
                .collection
                .get(item_id)
                .map(|e| e.caught_count > 0)
                .unwrap_or(false),
            journal::BundleItemKind::Material { .. } => unlk_avail > 0,
        };
        let show_full = donated || discovered || unlk_avail > 0;

        let sbg = if sel {
            palette::SAND_HIGHLIGHT
        } else if donated {
            palette::CREAM_PAPER
        } else {
            palette::CREAM_PAPER
        };
        let sborder = if sel {
            palette::INK_PLUM
        } else if donated {
            palette::PINE_BASE
        } else if bundle_unlk && rdy {
            palette::AMBER_GOLD
        } else {
            palette::CEDAR_BASE
        };
        fb.fill_rect(sx, sy, 45, 38, sbg);
        fb.stroke_rect(sx, sy, 45, 38, sborder);
        if sel {
            fb.stroke_rect(sx + 1, sy + 1, 43, 36, palette::AMBER_GOLD);
        }

        let sheet = assets.get(sl.sprite_id());
        let ix = sx + (45 - sheet.frame_width as i32) / 2;
        let iy = sy + 6;
        if show_full {
            fb.blit_sprite(sheet, 0, ix, iy, None);
        } else {
            fb.blit_sprite_silhouette(sheet, 0, ix, iy, palette::DEEP_SLATE);
        }

        // Top-right badge: green check if donated, amber pip if ready to donate
        if donated {
            fb.fill_rect(sx + 34, sy + 2, 9, 9, palette::SAGE_LEAF);
            fb.stroke_rect(sx + 34, sy + 2, 9, 9, palette::INK_PLUM);
            fb.put_pixel(sx + 36, sy + 6, palette::INK_PLUM);
            fb.put_pixel(sx + 37, sy + 7, palette::INK_PLUM);
            fb.put_pixel(sx + 38, sy + 8, palette::INK_PLUM);
            fb.put_pixel(sx + 39, sy + 7, palette::INK_PLUM);
            fb.put_pixel(sx + 40, sy + 6, palette::INK_PLUM);
            fb.put_pixel(sx + 41, sy + 5, palette::INK_PLUM);
        } else if bundle_unlk && rdy {
            fb.fill_rect(sx + 38, sy + 3, 4, 4, palette::AMBER_GOLD);
            fb.stroke_rect(sx + 38, sy + 3, 4, 4, palette::INK_PLUM);
        }

        // Short bottom status tag inside slot
        let (st_lbl, st_col) = if donated {
            ("OK".to_string(), palette::PINE_BASE)
        } else if !bundle_unlk {
            ("LOCK".to_string(), palette::MUTED_STONE)
        } else if rdy {
            ("READY".to_string(), palette::OAK_WARM)
        } else {
            match sl.kind {
                journal::BundleItemKind::Fish { .. } => ("NEED".to_string(), palette::MUTED_STONE),
                journal::BundleItemKind::Material { qty, .. } => {
                    (format!("{}/{}", unlk_avail.min(qty), qty), palette::MUTED_STONE)
                }
            }
        };
        let tw = font::measure_text(&st_lbl);
        font::draw_text(fb, sx + ((45 - tw) / 2).max(2), sy + 28, &st_lbl, st_col);

        hits.push(HitRect::new(sx, sy, 45, 38, UiAction::SelectBundleSlot(i)));
    }

    // Bottom Reward Strip inside Left Card (x=14..208, y=111..137, h=26)
    fb.fill_rect(14, 111, 194, 26, palette::CREAM_PAPER);
    fb.stroke_rect(14, 111, 194, 26, palette::CEDAR_BASE);
    let rwd_line = format!("Rwd: {}", bundle.reward_label(state.locale));
    font::draw_text_clipped(fb, 18, 114, 186, &rwd_line, palette::PINE_BASE);
    let grand_line = if state.save.journal.grand_bundle_claimed {
        match state.locale {
            i18n::Locale::En => "4/4 DONE: Grandpa's Coat Owned!",
            i18n::Locale::Id => "4/4 SELESAI: Mantel Kakek Dimiliki!",
        }
    } else {
        s.bundle_grand_lbl
    };
    font::draw_text_clipped(
        fb,
        18,
        125,
        186,
        grand_line,
        if state.save.journal.grand_bundle_claimed {
            palette::PINE_BASE
        } else {
            palette::OAK_WARM
        },
    );

    // Right Slot Inspector Card (x=216..350, w=134, y=56..140, h=84)
    fb.fill_rect(216, 56, 134, 84, palette::PARCHMENT_MID);
    fb.stroke_rect(216, 56, 134, 84, palette::CEDAR_BASE);

    let sel_slot = &bundle.slots[slot_idx];
    let donated = state.is_bundle_slot_donated(bundle.id, slot_idx);
    let (unlk_avail, lock_avail, rdy) = state.bundle_slot_availability(sel_slot);
    let discovered = match sel_slot.kind {
        journal::BundleItemKind::Fish { item_id } => state
            .save
            .collection
            .get(item_id)
            .map(|e| e.caught_count > 0)
            .unwrap_or(false),
        journal::BundleItemKind::Material { .. } => unlk_avail > 0,
    };
    let dimmed = !(donated || discovered || unlk_avail > 0);
    draw_showcase_box_2x(fb, assets, sel_slot.sprite_id(), 0, 220, 58, dimmed);

    let slot_name = match sel_slot.kind {
        journal::BundleItemKind::Fish { item_id } => state.item_display_name(item_id).to_string(),
        journal::BundleItemKind::Material { mat_id, qty } => {
            let mname = crafting::find_material(mat_id)
                .map(|m| m.name(state.locale))
                .unwrap_or(mat_id);
            format!("{}x {}", qty, mname)
        }
    };
    draw_text_wrapped_nlines(fb, 264, 59, 82, &slot_name, palette::INK_PLUM, 2);

    let (avail_txt, avail_col) = if donated {
        (s.bundle_donated_lbl.to_string(), palette::PINE_BASE)
    } else if !bundle_unlk {
        (s.locked_lbl.to_string(), palette::MUTED_STONE)
    } else {
        match sel_slot.kind {
            journal::BundleItemKind::Fish { .. } => {
                if unlk_avail > 0 {
                    (format!("In Bag: {}", unlk_avail), palette::PINE_BASE)
                } else if lock_avail > 0 {
                    ("Locked in Bag".to_string(), palette::TERRACOTTA)
                } else {
                    ("Not in Bag".to_string(), palette::MUTED_STONE)
                }
            }
            journal::BundleItemKind::Material { qty, .. } => (
                format!("Have: {}/{}", unlk_avail, qty),
                if rdy {
                    palette::PINE_BASE
                } else {
                    palette::MUTED_STONE
                },
            ),
        }
    };
    font::draw_text_clipped(fb, 264, 86, 82, &avail_txt, avail_col);

    // Hint strip (y=100..119, h=19)
    fb.fill_rect(220, 100, 126, 19, palette::CREAM_PAPER);
    fb.stroke_rect(220, 100, 126, 19, palette::CEDAR_BASE);
    draw_text_wrapped_nlines(
        fb,
        224,
        102,
        118,
        sel_slot.hint(state.locale),
        palette::BARK_DARK,
        2,
    );

    // Bottom Manual Donation CTA (y=121..137, h=16)
    if donated {
        fb.fill_rect(220, 121, 126, 16, palette::SAGE_LEAF);
        fb.stroke_rect(220, 121, 126, 16, palette::INK_PLUM);
        let dw = font::measure_text(s.bundle_donated_lbl);
        font::draw_text_clipped(
            fb,
            220 + ((126 - dw) / 2).max(2),
            126,
            122,
            s.bundle_donated_lbl,
            palette::INK_PLUM,
        );
    } else if !bundle_unlk {
        fb.fill_rect(220, 121, 126, 16, palette::MUTED_STONE);
        fb.stroke_rect(220, 121, 126, 16, palette::INK_PLUM);
        let lw = font::measure_text(s.locked_lbl);
        font::draw_text_clipped(
            fb,
            220 + ((126 - lw) / 2).max(2),
            126,
            122,
            s.locked_lbl,
            palette::CREAM_PAPER,
        );
    } else if rdy {
        draw_icon_label_button(
            fb,
            220,
            121,
            126,
            16,
            MiniIcon::Bundle,
            s.bundle_donate_btn,
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            UiAction::DonateBundleSlot(bundle.id.to_string(), slot_idx),
        );
    } else if lock_avail > 0 {
        fb.fill_rect(220, 121, 126, 16, palette::PARCHMENT_MID);
        fb.stroke_rect(220, 121, 126, 16, palette::TERRACOTTA);
        let lbl = match state.locale {
            i18n::Locale::En => "Unlock in BAG",
            i18n::Locale::Id => "Buka Kunci di TAS",
        };
        let lw = font::measure_text(lbl);
        font::draw_text_clipped(
            fb,
            220 + ((126 - lw) / 2).max(2),
            126,
            122,
            lbl,
            palette::TERRACOTTA,
        );
    } else {
        fb.fill_rect(220, 121, 126, 16, palette::CREAM_PAPER);
        fb.stroke_rect(220, 121, 126, 16, palette::CEDAR_BASE);
        let lbl = match state.locale {
            i18n::Locale::En => "Catch / Gather",
            i18n::Locale::Id => "Pancing / Cari",
        };
        let lw = font::measure_text(lbl);
        font::draw_text_clipped(
            fb,
            220 + ((126 - lw) / 2).max(2),
            126,
            122,
            lbl,
            palette::MUTED_STONE,
        );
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
    // Row 1 (y=42..53): 5 Biome filter pills (left) + biome discovery counter + pagination (right)
    for (idx, b) in biome::BIOMES.iter().enumerate() {
        let bx = 10 + (idx as i32) * 42;
        let bw = 40;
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
    font::draw_text_clipped(fb, 222, 44, 70, &biome_stat, palette::BARK_DARK);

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

            let (clue1, clue2) = journal::habitat_clue(item, state.locale);
            let w1 = font::measure_text(&clue1).min(112);
            font::draw_text_clipped(fb, cx + 163 - w1, cy + 3, 112, &clue1, palette::CEDAR_BASE);

            let rw = font::measure_text(&item.rarity).min(48);
            font::draw_text_clipped(
                fb,
                cx + 23,
                cy + 12,
                48,
                &item.rarity,
                rarity_color(&item.rarity),
            );
            let max_c2 = (140 - rw - 4).max(48);
            let w2 = font::measure_text(clue2).min(max_c2);
            font::draw_text_clipped(fb, cx + 163 - w2, cy + 12, max_c2, clue2, palette::BARK_DARK);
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
    let id = matches!(state.locale, i18n::Locale::Id);

    // Row 1: 4 Timer Modes (25/5 | 50/10 | Custom | SW) + Play/Reset + Custom Steppers or Focus Goal (y=29..44)
    let custom_lbl = format!(
        "{}/{}",
        state.save.settings.custom_focus_minutes, state.save.settings.custom_break_minutes
    );
    let modes: [(TimerMode, &str, i32, i32); 4] = [
        (TimerMode::Pomodoro, s.mode_pomo, 10, 34),
        (TimerMode::DeepWork, s.mode_deep, 46, 38),
        (TimerMode::Custom, &custom_lbl, 86, 38),
        (TimerMode::Stopwatch, "SW", 126, 26),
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

    // Crisp Icon-Only Play/Pause + Reset (x=155..193)
    let start_icon = if state.timer.running {
        MiniIcon::Pause
    } else {
        MiniIcon::Play
    };
    let start_bg = if state.timer.running {
        palette::AMBER_GOLD
    } else {
        palette::SAGE_LEAF
    };
    draw_icon_button(
        fb,
        155,
        29,
        18,
        15,
        start_icon,
        start_bg,
        palette::INK_PLUM,
        hits,
        UiAction::ToggleFocus,
    );
    draw_icon_button(
        fb,
        175,
        29,
        18,
        15,
        MiniIcon::Reset,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::ResetFocus,
    );

    // Right Zone (x=196..350, w=154): Custom Duration Steppers when Custom active, else Current Focus Goal!
    if state.timer.mode == TimerMode::Custom {
        draw_button(fb, 196, 29, 14, 15, "-", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::AdjustCustomFocus(-5));
        let flbl = format!("F:{}m", state.save.settings.custom_focus_minutes);
        draw_status_pill(fb, 211, 29, 44, 15, &flbl, palette::CREAM_PAPER, palette::INK_PLUM);
        draw_button(fb, 256, 29, 14, 15, "+", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::AdjustCustomFocus(5));

        draw_button(fb, 276, 29, 14, 15, "-", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::AdjustCustomBreak(-5));
        let blbl = format!("B:{}m", state.save.settings.custom_break_minutes);
        draw_status_pill(fb, 291, 29, 44, 15, &blbl, palette::CREAM_PAPER, palette::BARK_DARK);
        draw_button(fb, 336, 29, 14, 15, "+", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::AdjustCustomBreak(5));
    } else {
        let has_goal = !state.save.focus_goal.trim().is_empty();
        let box_w = if has_goal && !state.focus_goal_focused { 139 } else { 154 };
        fb.fill_rect(196, 29, box_w, 15, palette::CREAM_PAPER);
        fb.stroke_rect(
            196,
            29,
            box_w,
            15,
            if state.focus_goal_focused {
                palette::AMBER_GOLD
            } else {
                palette::CEDAR_BASE
            },
        );
        if state.save.focus_goal.is_empty() && !state.focus_goal_focused {
            let ph = if id { "Target sesi ini..." } else { "Set focus goal..." };
            font::draw_text_clipped(fb, 200, 33, box_w - 8, ph, palette::MUTED_STONE);
        } else {
            let cur = if state.focus_goal_focused && ((state.anim_time * 2.0) as i32) % 2 == 0 {
                "_"
            } else {
                ""
            };
            let raw = if state.meeting_stealth_active && !state.focus_goal_focused {
                "[Focus Session]".to_string()
            } else {
                format!("{}{}", state.save.focus_goal, cur)
            };
            font::draw_text_clipped(fb, 200, 33, box_w - 8, &raw, palette::PINE_BASE);
        }
        hits.push(HitRect::new(196, 29, box_w, 15, UiAction::FocusGoalInput));
        if has_goal && !state.focus_goal_focused {
            draw_button(
                fb,
                337,
                29,
                13,
                15,
                "x",
                palette::PARCHMENT_MID,
                palette::TERRACOTTA,
                hits,
                UiAction::ClearFocusGoal,
            );
        }
    }

    // Row 2: Icon + Label Sub-Views `[TASKS]` | `[AGENDA]` | `[STATS]` + Context Controls (y=47..58)
    let focus_sub = state.focus_sub_view;
    let focus_tabs = [
        (FocusSubView::Tasks, MiniIcon::Tasks, s.tasks_tab_lbl, 10, 50),
        (FocusSubView::Agenda, MiniIcon::Calendar, s.agenda_tab_lbl, 62, 56),
        (FocusSubView::Stats, MiniIcon::Flame, s.stats_tab_lbl, 120, 48),
    ];
    for (sub, icon, lbl, tx, tw) in focus_tabs {
        let act = focus_sub == sub;
        draw_icon_label_button(
            fb,
            tx,
            47,
            tw,
            11,
            icon,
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
                    172,
                    47,
                    12,
                    11,
                    "<",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::CycleTaskList(-1),
                );
                fb.fill_rect(185, 47, 94, 11, palette::CREAM_PAPER);
                fb.stroke_rect(185, 47, 94, 11, palette::CEDAR_BASE);
                let list_title = state.sync_ui.selected_task_list_title(s.local_tasks_lbl);
                font::draw_text_clipped(fb, 189, 49, 86, list_title, palette::BARK_DARK);
                draw_button(
                    fb,
                    280,
                    47,
                    12,
                    11,
                    ">",
                    palette::PARCHMENT_MID,
                    palette::INK_PLUM,
                    hits,
                    UiAction::CycleTaskList(1),
                );
                font::draw_text_clipped(fb, 296, 49, 54, "+1* +5C", palette::CEDAR_BASE);
            } else {
                font::draw_text_clipped(
                    fb,
                    174,
                    49,
                    176,
                    "+1 Star Bait, +5C / task",
                    palette::CEDAR_BASE,
                );
            }

            render_tasks_subview(fb, state, s, hits);
        }
        FocusSubView::Agenda => {
            font::draw_text_clipped(fb, 174, 49, 80, "Today/Tmrw", palette::CEDAR_BASE);
            draw_icon_button(
                fb,
                258,
                47,
                16,
                11,
                MiniIcon::Plus,
                palette::SAGE_LEAF,
                palette::INK_PLUM,
                hits,
                UiAction::QuickNewEvent,
            );
            draw_icon_label_button(
                fb,
                276,
                47,
                74,
                11,
                MiniIcon::Calendar,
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

        // Summary (wider thanks to crisp icon-only Meet & Focus buttons!)
        let has_meet = ev.hangout_link.is_some();
        let right_edge = 10 + row_w - 4;
        let foc_x = right_edge - 18;
        let meet_x = foc_x - 21;
        let title_max_w = if has_meet {
            (meet_x - title_x - 4).max(20)
        } else {
            (foc_x - title_x - 4).max(20)
        };
        font::draw_text_clipped(fb, title_x, ry + 5, title_max_w, &ev.summary, palette::INK_PLUM);

        if let Some(link) = &ev.hangout_link {
            draw_icon_button(
                fb,
                meet_x,
                ry + 3,
                18,
                12,
                MiniIcon::Camera,
                palette::DENIM_COZY,
                palette::CREAM_PAPER,
                hits,
                UiAction::OpenMeetLink(link.clone()),
            );
        }

        draw_icon_button(
            fb,
            foc_x,
            ry + 3,
            18,
            12,
            MiniIcon::Play,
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

    // Stage controls below preview (y=125..139): crisp icon + label [POSE] & [RND]
    draw_icon_label_button(
        fb,
        10,
        125,
        49,
        14,
        MiniIcon::Pose,
        s.wardrobe_pose_btn,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::CycleWardrobePose,
    );
    draw_icon_label_button(
        fb,
        63,
        125,
        49,
        14,
        MiniIcon::Dice,
        s.wardrobe_rnd_btn,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
        hits,
        UiAction::RandomizeWardrobe,
    );

    // Right Column (x=118..350, w=232): ONE clean row of 10 visual pixel-icon slot buttons (`22x20`, 1px gap)!
    // Eliminates the 2-row wall of 10 text boxes; each icon shows a live pixel garment + 150ms tooltip.
    let icon_slots: [(Option<WardrobeTab>, Option<&str>, Option<MiniIcon>); 10] = [
        (Some(WardrobeTab::Slot(WardrobeSlot::Hat)), Some("hat_cap"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Shirt)), Some("shirt_sailor"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Outer)), Some("outer_vest"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Scarf)), Some("scarf_amber"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Pants)), Some("pants_cargo"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Boots)), Some("boots_rain"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Skin)), Some("skin_sand"), None),
        (Some(WardrobeTab::Slot(WardrobeSlot::Hair)), Some("hair_honey"), None),
        (Some(WardrobeTab::Gear), None, Some(MiniIcon::Tackle)),
        (None, None, Some(MiniIcon::ShopBag)),
    ];
    for (i, (tab_opt, sample_id, mini_ic)) in icon_slots.iter().enumerate() {
        let bx = 118 + (i as i32) * 23;
        let is_shop = tab_opt.is_none();
        let act = tab_opt.map(|t| state.wardrobe_tab == t).unwrap_or(false);
        let bg = if is_shop {
            palette::AMBER_GOLD
        } else if act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(bx, 42, 22, 18, bg);
        fb.stroke_rect(bx, 42, 22, 18, palette::INK_PLUM);
        fb.fill_rect(
            bx + 1,
            43,
            20,
            1,
            if act {
                palette::SAND_HIGHLIGHT
            } else if is_shop {
                palette::HONEY_GLOW
            } else {
                palette::CREAM_PAPER
            },
        );
        if let Some(wid) = sample_id {
            wardrobe_gfx::draw_wardrobe_icon(fb, assets, wid, bx + 3, 43, 1);
        } else if let Some(mic) = mini_ic {
            let (iw, ih) = mic.size();
            icons::draw_mini_icon(
                fb,
                *mic,
                bx + (22 - iw) / 2,
                42 + (18 - ih) / 2,
                palette::INK_PLUM,
            );
        }
        let action = match tab_opt {
            Some(tab) => UiAction::SetWardrobeTab(*tab),
            None => UiAction::OpenOutfitBoutique,
        };
        hits.push(HitRect::new(bx, 42, 22, 18, action));
    }

    // Active Category Breadcrumb Strip (`y=61..68`, crisp breathing room above rows at `y=70`)
    let cat_hdr = match state.wardrobe_tab {
        WardrobeTab::Slot(slot) => {
            let cnt = state.unlocked_wardrobe_for_slot(slot).len();
            format!("{} ({})", slot.short_label(state.locale), cnt)
        }
        WardrobeTab::Gear => {
            let cnt = state.unlocked_non_hat_gear_list().len();
            format!("{} ({})", s.wardrobe_gear_pill, cnt)
        }
    };
    font::draw_text_clipped(fb, 120, 61, 160, &cat_hdr, palette::BARK_DARK);
    let wheel_hint = match state.locale {
        i18n::Locale::En => "Scroll/Click",
        i18n::Locale::Id => "Gulir/Klik",
    };
    let whw = font::measure_text(wheel_hint);
    font::draw_text(fb, 348 - whw, 61, wheel_hint, palette::MUTED_STONE);

    // Owned items list for active tab (y=70..123, 3 visible rows x 17px)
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
                let ry = 70 + (vis as i32) * 18;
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
                    70,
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
                    98,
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
                let ry = 70 + (vis as i32) * 18;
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
                    if state.is_item_needed_by_bundle(&item.item_id) {
                        fb.fill_rect(sx + 21, sy + 20, 4, 4, palette::SAGE_LEAF);
                        fb.stroke_rect(sx + 21, sy + 20, 4, 4, palette::INK_PLUM);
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

                let wanted = state.is_item_needed_by_bundle(&item.item_id);
                let name = state.item_display_name(&item.item_id);
                font::draw_text_clipped(
                    fb,
                    241,
                    47,
                    if wanted { 80 } else { 105 },
                    name,
                    palette::INK_PLUM,
                );
                if wanted {
                    fb.fill_rect(324, 45, 22, 10, palette::SAGE_LEAF);
                    fb.stroke_rect(324, 45, 22, 10, palette::INK_PLUM);
                    let bw = font::measure_text(s.bundle_wanted_tag);
                    font::draw_text(
                        fb,
                        324 + ((22 - bw) / 2).max(2),
                        47,
                        s.bundle_wanted_tag,
                        palette::INK_PLUM,
                    );
                }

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

                // Lock / Bundle / Hot state line
                if item.locked {
                    font::draw_text_clipped(
                        fb,
                        241,
                        77,
                        105,
                        "LOCKED (SAFE)",
                        palette::TERRACOTTA,
                    );
                } else if wanted {
                    font::draw_text_clipped(
                        fb,
                        241,
                        77,
                        105,
                        s.bundle_wanted_sub,
                        palette::PINE_BASE,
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

                // Row 1 buttons: Icon-only [LOCK] + optional 1-click [BND] jump + [SELL 1]
                draw_icon_button(
                    fb,
                    197,
                    105,
                    22,
                    14,
                    if item.locked {
                        MiniIcon::PadlockLocked
                    } else {
                        MiniIcon::PadlockOpen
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
                let (sell_x, sell_w) = if wanted {
                    draw_icon_label_button(
                        fb,
                        222,
                        105,
                        40,
                        14,
                        MiniIcon::Bundle,
                        s.bundle_wanted_tag,
                        palette::SAGE_LEAF,
                        palette::INK_PLUM,
                        hits,
                        UiAction::OpenBundleForFish(item.item_id.clone()),
                    );
                    (265, 81)
                } else {
                    (222, 124)
                };
                let sell1_lbl = if item.locked {
                    "LOCKED".to_string()
                } else {
                    format!("{} +{}C", s.sell_one, price)
                };
                draw_button(
                    fb,
                    sell_x,
                    105,
                    sell_w,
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

    // Recessed status pill (x=262..350, w=88)
    let right_lbl = if outfit_act {
        let (owned, total) = state.wardrobe_owned_count();
        format!("{} {}/{}", s.bag_gear_lbl, owned, total)
    } else {
        format!("Rod {}  Boat {}", state.save.rod_level, state.save.boat_level)
    };
    draw_status_pill(
        fb,
        262,
        28,
        88,
        11,
        &right_lbl,
        palette::CREAM_PAPER,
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
    draw_icon_label_button(
        fb,
        67,
        125,
        45,
        14,
        MiniIcon::Pose,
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
        draw_icon_label_button(
            fb,
            112,
            ry + 4,
            36,
            14,
            MiniIcon::Coin,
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
        draw_icon_button(
            fb,
            151,
            ry + 4,
            22,
            14,
            if equipped {
                MiniIcon::Check
            } else {
                MiniIcon::Tackle
            },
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

    // Right Column: Rod (Lv.1..5), Boat (Lv.1..3), Basket (Lv.1..3) with crisp 14x14 gear icons!
    // 1. Rod Upgrade Card (y=43..73)
    fb.fill_rect(185, 43, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 43, 165, 30, palette::CEDAR_BASE);
    fb.fill_rect(188, 49, 18, 18, palette::CREAM_PAPER);
    fb.stroke_rect(188, 49, 18, 18, palette::CEDAR_BASE);
    icons::draw_mini_icon(fb, MiniIcon::RodCard, 190, 51, palette::INK_PLUM);
    if let Some(next_rod) = state.cfg.next_rod(state.save.rod_level) {
        let rname = match state.locale {
            crate::core::i18n::Locale::En => &next_rod.name_en,
            crate::core::i18n::Locale::Id => &next_rod.name_id,
        };
        font::draw_text_clipped(fb, 209, 47, 106, rname, palette::INK_PLUM);
        let luck_p = (next_rod.base_luck * 100.0).round() as u32;
        let sub = if luck_p > 0 {
            format!("{}C {:.1}x +{}%L", next_rod.cost, next_rod.speed_multiplier, luck_p)
        } else {
            format!("{}C ({:.2}x Spd)", next_rod.cost, next_rod.speed_multiplier)
        };
        font::draw_text_clipped(fb, 209, 59, 106, &sub, palette::BARK_DARK);
        let afford = state.save.coins >= next_rod.cost;
        draw_button(
            fb,
            317,
            50,
            29,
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
        font::draw_text_clipped(fb, 209, 54, 131 - mw, rname, palette::INK_PLUM);
        font::draw_text(fb, 344 - mw, 54, s.max_lvl, palette::PINE_BASE);
    }

    // 2. Boat Upgrade Card (y=76..106)
    fb.fill_rect(185, 76, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 76, 165, 30, palette::CEDAR_BASE);
    fb.fill_rect(188, 82, 18, 18, palette::CREAM_PAPER);
    fb.stroke_rect(188, 82, 18, 18, palette::CEDAR_BASE);
    icons::draw_mini_icon(fb, MiniIcon::BoatCard, 190, 84, palette::INK_PLUM);
    if let Some(next_boat) = state.cfg.next_boat(state.save.boat_level) {
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &next_boat.name_en,
            crate::core::i18n::Locale::Id => &next_boat.name_id,
        };
        font::draw_text_clipped(fb, 209, 80, 106, bname, palette::INK_PLUM);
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
        font::draw_text_clipped(fb, 209, 92, 106, &sub, palette::BARK_DARK);
        let afford = state.save.coins >= next_boat.cost;
        draw_button(
            fb,
            317,
            83,
            29,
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
        font::draw_text_clipped(fb, 209, 87, 131 - mw, bname, palette::INK_PLUM);
        font::draw_text(fb, 344 - mw, 87, s.max_lvl, palette::PINE_BASE);
    }

    // 3. Basket Upgrade Card (y=109..139)
    fb.fill_rect(185, 109, 165, 30, palette::PARCHMENT_MID);
    fb.stroke_rect(185, 109, 165, 30, palette::CEDAR_BASE);
    fb.fill_rect(188, 115, 18, 18, palette::CREAM_PAPER);
    fb.stroke_rect(188, 115, 18, 18, palette::CEDAR_BASE);
    icons::draw_mini_icon(fb, MiniIcon::BasketCard, 190, 117, palette::INK_PLUM);
    if let Some(next_b) = state.cfg.next_basket(state.save.basket_level) {
        let bname = match state.locale {
            crate::core::i18n::Locale::En => &next_b.name_en,
            crate::core::i18n::Locale::Id => &next_b.name_id,
        };
        font::draw_text_clipped(fb, 209, 113, 106, bname, palette::INK_PLUM);
        font::draw_text_clipped(
            fb,
            209,
            125,
            106,
            &format!("{}C (Cap {})", next_b.cost, next_b.capacity),
            palette::BARK_DARK,
        );
        let afford = state.save.coins >= next_b.cost;
        draw_button(
            fb,
            317,
            116,
            29,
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
        font::draw_text_clipped(fb, 209, 120, 131 - mw, bname, palette::INK_PLUM);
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

    // Right Version & Auto-Update Action Button (x=244..350)
    use crate::updater::{UpdateStatus, CURRENT_VERSION};
    let (upd_lbl, upd_bg, upd_fg, upd_act) = match &state.update_status {
        UpdateStatus::Available(info) => (
            format!("UPD v{}!", info.version),
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            UiAction::OpenUpdateModal,
        ),
        UpdateStatus::Downloading { .. } => {
            let pct = (state.update_status.progress_ratio().unwrap_or(0.0) * 100.0).round() as u32;
            (
                format!("DL {}%...", pct),
                palette::DENIM_COZY,
                palette::CREAM_PAPER,
                UiAction::OpenUpdateModal,
            )
        }
        UpdateStatus::Extracting { .. } => (
            "INSTALLING".to_string(),
            palette::DENIM_COZY,
            palette::CREAM_PAPER,
            UiAction::OpenUpdateModal,
        ),
        UpdateStatus::ReadyToRestart { .. } => (
            "RESTART!".to_string(),
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            UiAction::OpenUpdateModal,
        ),
        UpdateStatus::Checking => (
            "CHECKING..".to_string(),
            palette::PARCHMENT_MID,
            palette::BARK_DARK,
            UiAction::CheckForUpdates,
        ),
        _ => (
            format!("v{} [UPD]", CURRENT_VERSION),
            palette::CREAM_PAPER,
            palette::BARK_DARK,
            UiAction::CheckForUpdates,
        ),
    };
    draw_button(fb, 244, 28, 106, 11, &upd_lbl, upd_bg, upd_fg, hits, upd_act);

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

    // Row 2: Time of Day (with Sun/Sunset/Moon/Clock icon!)
    font::draw_text(fb, 16, 77, s.time_lbl, palette::INK_PLUM);
    let (tm_icon, tm_lbl) = match state.save.settings.time_mode.as_str() {
        "day" => (MiniIcon::Sun, s.time_day),
        "evening" => (MiniIcon::Sunset, s.time_eve),
        "night" => (MiniIcon::Moon, s.time_night),
        _ => (MiniIcon::ClockAuto, s.time_auto),
    };
    draw_icon_label_button(
        fb,
        68,
        74,
        100,
        13,
        tm_icon,
        tm_lbl,
        palette::DENIM_COZY,
        palette::CREAM_PAPER,
        hits,
        UiAction::CycleTimeMode,
    );

    // Row 3: Weather (with Sun/Wind/Rain/Mist icon!)
    font::draw_text(fb, 16, 93, s.weather_lbl, palette::INK_PLUM);
    let (wthr_icon, wthr_lbl) = match state.save.settings.weather_mode.as_str() {
        "sunny" => (MiniIcon::Sun, s.wthr_sun),
        "breezy" => (MiniIcon::Wind, s.wthr_brz),
        "rain" => (MiniIcon::Raindrop, s.wthr_rain),
        "misty" => (MiniIcon::MistCloud, s.wthr_mist),
        _ => (MiniIcon::ClockAuto, s.wthr_auto),
    };
    draw_icon_label_button(
        fb,
        68,
        90,
        100,
        13,
        wthr_icon,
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
    // Right Column: PREFERENCES & HOTKEYS (x=184..350, w=166, y=42..141, h=99)
    // (Audio now lives in its own dedicated top-level AUDIO tab & 1-click Popover!)
    // ------------------------------------------------------------------
    let id = matches!(state.locale, i18n::Locale::Id);
    fb.fill_rect(184, 42, 166, 99, palette::PARCHMENT_MID);
    fb.stroke_rect(184, 42, 166, 99, palette::CEDAR_BASE);

    font::draw_text_clipped(
        fb,
        190,
        46,
        154,
        if id { "PREFERENSI & HOTKEY" } else { "PREFERENCES & KEYS" },
        palette::CEDAR_BASE,
    );
    fb.fill_rect(190, 54, 154, 1, palette::CEDAR_BASE);

    // Row 1: Language Toggle (EN / ID)
    font::draw_text(fb, 190, 61, if id { "Bahasa:" } else { "Lang:" }, palette::INK_PLUM);
    draw_button(
        fb,
        244,
        58,
        100,
        13,
        if id { "INDONESIA" } else { "ENGLISH" },
        palette::CREAM_PAPER,
        palette::INK_PLUM,
        hits,
        UiAction::CycleLanguage,
    );

    // Row 2: 1-Click Launch on Windows Startup (HKCU\...\Run)
    font::draw_text(fb, 190, 77, "Startup:", palette::INK_PLUM);
    let st_on = state.save.settings.launch_on_startup;
    draw_button(
        fb,
        244,
        74,
        100,
        13,
        if st_on { s.on_lbl } else { s.off_lbl },
        if st_on { palette::SAGE_LEAF } else { palette::CREAM_PAPER },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleLaunchOnStartup,
    );

    // Row 3: Windows Global Hotkeys (Alt+Shift+T/C/L/F)
    font::draw_text(fb, 190, 93, "Hotkeys:", palette::INK_PLUM);
    let hk_on = state.save.settings.global_hotkeys_enabled;
    draw_button(
        fb,
        244,
        90,
        100,
        13,
        if hk_on { "ALT+SHF ON" } else { s.off_lbl },
        if hk_on { palette::SAGE_LEAF } else { palette::CREAM_PAPER },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleGlobalHotkeys,
    );

    // Row 4: Pomodoro Auto-Mood Audio Shift
    font::draw_text(fb, 190, 109, "Mood:", palette::INK_PLUM);
    let pm_on = state.save.settings.pomodoro_auto_mood;
    draw_button(
        fb,
        244,
        106,
        100,
        13,
        if pm_on { "AUTO SHIFT" } else { "MANUAL" },
        if pm_on { palette::SAGE_LEAF } else { palette::CREAM_PAPER },
        palette::INK_PLUM,
        hits,
        UiAction::TogglePomodoroAutoMood,
    );

    // Row 5: Diorama Mini-Radio & BPM Music Notes
    font::draw_text(fb, 190, 125, "Notes:", palette::INK_PLUM);
    let dn_on = state.save.settings.diorama_music_notes;
    draw_button(
        fb,
        244,
        122,
        100,
        13,
        if dn_on {
            if id { "TAMPIL" } else { "SHOW" }
        } else if id {
            "SEMBUNYI"
        } else {
            "HIDE"
        },
        if dn_on { palette::SAGE_LEAF } else { palette::CREAM_PAPER },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleDioramaMusicNotes,
    );
}

/// Shared retro wooden cassette deck visualizer (spinning reels + station/BPM + 5-bar EQ meter).
fn draw_cassette_window(
    fb: &mut Framebuffer,
    state: &GameState,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    let station = state.save.settings.music_station;
    let playing = state.is_music_actively_playing();
    let biome = state.active_biome();

    fb.fill_rect(x, y, w, h, palette::BARK_DARK);
    fb.stroke_rect(x, y, w, h, palette::INK_PLUM);

    // Top paper label strip inside cassette
    let label_bg = if playing {
        palette::AMBER_GOLD
    } else {
        palette::SAND_HIGHLIGHT
    };
    fb.fill_rect(x + 2, y + 2, w - 4, 10, label_bg);
    let title = station.display_title(biome);
    let bpm = station.bpm(biome);
    let bpm_str = if bpm > 0 {
        format!("{}BPM", bpm)
    } else {
        String::new()
    };
    let bw = font::measure_text(&bpm_str);
    font::draw_text_clipped(fb, x + 5, y + 4, (w - bw - 14).max(32), title, palette::INK_PLUM);
    if !bpm_str.is_empty() {
        font::draw_text(fb, x + w - bw - 5, y + 4, &bpm_str, palette::BARK_DARK);
    }

    // Bottom tape window with 2 spinning pixel reels + 5-bar EQ on right
    let eq_w = 34;
    let tape_w = (w - eq_w - 10).max(58);
    let ty = y + 14;
    let th = (h - 16).max(8);
    fb.fill_rect(x + 4, ty, tape_w, th, palette::DEEP_SLATE);
    fb.stroke_rect(x + 4, ty, tape_w, th, palette::INK_PLUM);
    // Tape ribbon across center
    fb.fill_rect(x + 14, ty + 3, (tape_w - 20).max(8), 3, palette::INK_PLUM);

    // Animated spinning cassette reels (left & right)
    let spin = if playing {
        ((state.anim_time * 4.5) as usize) % 4
    } else {
        0
    };
    let spokes: [(i32, i32); 4] = [(0, -2), (2, 0), (0, 2), (-2, 0)];
    let (sdx, sdy) = spokes[spin];
    let left_rx = x + 13;
    let right_rx = x + 4 + tape_w - 9;
    let ry = ty + th / 2;
    for rx in [left_rx, right_rx] {
        fb.fill_rect(rx - 3, ry - 3, 7, 6, palette::CREAM_PAPER);
        fb.fill_rect(rx - 1, ry - 1, 3, 2, palette::INK_PLUM);
        fb.put_pixel(rx + sdx, ry + sdy, palette::BARK_DARK);
    }

    // Center focus/break mood badge between reels
    if tape_w >= 84 {
        let tag = if state.meeting_stealth_active {
            "MEET"
        } else if !state.save.settings.sound_enabled {
            "MUTE"
        } else if state.save.settings.pomodoro_auto_mood {
            if state.timer.is_on_break() {
                "BREAK"
            } else {
                "FOCUS"
            }
        } else {
            "FREE"
        };
        let tw = font::measure_text(tag);
        let tcx = x + 4 + (tape_w - tw) / 2;
        font::draw_text(
            fb,
            tcx,
            ty + 2,
            tag,
            if playing {
                palette::HONEY_GLOW
            } else {
                palette::MUTED_STONE
            },
        );
    }

    // 5-bar animated pixel EQ meter on right
    let ex = x + 6 + tape_w;
    fb.fill_rect(ex, ty, eq_w, th, palette::INK_PLUM);
    let vol_f = (state.save.settings.music_volume as f64) / 100.0;
    let max_bar = (th - 2).max(2);
    for b in 0..5i32 {
        let amp = if playing {
            let wave = (state.anim_time * (5.2 + (b as f64) * 1.4) + (b as f64) * 1.1)
                .sin()
                .abs();
            ((1.0 + wave * (max_bar as f64 - 1.0) * vol_f.max(0.25)).round() as i32)
                .clamp(1, max_bar)
        } else if state.save.settings.sound_enabled && !state.meeting_stealth_active {
            1
        } else {
            0
        };
        let col = if amp >= max_bar - 1 {
            palette::AMBER_GOLD
        } else if amp >= max_bar / 2 {
            palette::SAGE_LEAF
        } else {
            palette::RIVER_SHALLOW
        };
        if amp > 0 {
            fb.fill_rect(ex + 2 + b * 6, ty + th - 1 - amp, 4, amp, col);
        }
    }
}

/// Feature 24 — Full Top-Level Pillar `[2] AUDIO` Studio (`x=10..350, y=28..141`, `340×113`).
fn render_tab_audio(fb: &mut Framebuffer, state: &GameState, hits: &mut Vec<HitRect>) {
    let s = i18n::strings(state.locale);
    let id = matches!(state.locale, i18n::Locale::Id);
    let aud_on = state.save.settings.sound_enabled && !state.meeting_stealth_active;

    // ------------------------------------------------------------------
    // Left Column: CASSETTE DECK (x=10..186, w=176, y=28..141, h=113)
    // ------------------------------------------------------------------
    fb.fill_rect(10, 28, 176, 113, palette::PARCHMENT_MID);
    fb.stroke_rect(10, 28, 176, 113, palette::CEDAR_BASE);

    font::draw_text_clipped(fb, 16, 32, 120, "CASSETTE DECK", palette::CEDAR_BASE);
    let master_lbl = if state.save.settings.sound_enabled && state.meeting_stealth_active {
        "MEET"
    } else if state.save.settings.sound_enabled {
        s.on_lbl
    } else {
        s.off_lbl
    };
    draw_button(
        fb,
        146,
        30,
        34,
        10,
        master_lbl,
        if aud_on {
            palette::SAGE_LEAF
        } else if state.save.settings.sound_enabled {
            palette::DENIM_COZY
        } else {
            palette::CREAM_PAPER
        },
        if state.save.settings.sound_enabled && state.meeting_stealth_active {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        },
        hits,
        UiAction::ToggleSound,
    );
    fb.fill_rect(16, 42, 164, 1, palette::CEDAR_BASE);

    // Animated Retro Wooden Cassette Window (x=16..180, y=45..73, 164x28)
    draw_cassette_window(fb, state, 16, 45, 164, 28);

    // 5 Station Selector Pills (x=16..180, y=76..88)
    let widths = [31i32, 35, 35, 31, 24];
    let mut sx = 16i32;
    for (idx, st) in MusicStation::ALL.iter().copied().enumerate() {
        let w = widths[idx];
        let act = state.save.settings.music_station == st;
        let bg = if act {
            if st == MusicStation::Off {
                palette::MUTED_STONE
            } else {
                palette::AMBER_GOLD
            }
        } else {
            palette::CREAM_PAPER
        };
        let fg = if act && st == MusicStation::Off {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        draw_button(
            fb,
            sx,
            76,
            w,
            12,
            st.short_label(),
            bg,
            fg,
            hits,
            UiAction::SetMusicStation(st),
        );
        sx += w + 2;
    }

    // 3 Independent Volume Steppers (y=92..136)
    font::draw_text(fb, 16, 94, if id { "Musik" } else { "Music" }, palette::INK_PLUM);
    draw_volume_meter_button(
        fb,
        56,
        92,
        124,
        13,
        state.save.settings.music_volume,
        aud_on && state.save.settings.music_station.is_active(),
        palette::AMBER_GOLD,
        hits,
        UiAction::CycleMusicVolume,
    );

    font::draw_text(fb, 16, 110, "Ambi", palette::INK_PLUM);
    draw_volume_meter_button(
        fb,
        56,
        108,
        124,
        13,
        state.save.settings.ambient_volume,
        aud_on,
        palette::RIVER_SHALLOW,
        hits,
        UiAction::CycleAmbientVolume,
    );

    font::draw_text(fb, 16, 126, "SFX", palette::INK_PLUM);
    draw_volume_meter_button(
        fb,
        56,
        124,
        124,
        13,
        state.save.settings.sfx_volume,
        aud_on,
        palette::SAGE_LEAF,
        hits,
        UiAction::CycleSfxVolume,
    );

    // ------------------------------------------------------------------
    // Right Column: 6-LAYER SOUNDSCAPE MIXER + 4 PRESETS (x=192..350)
    // ------------------------------------------------------------------
    fb.fill_rect(192, 28, 158, 113, palette::PARCHMENT_MID);
    fb.stroke_rect(192, 28, 158, 113, palette::CEDAR_BASE);

    font::draw_text_clipped(fb, 198, 32, 124, "SOUNDSCAPE MIXER", palette::CEDAR_BASE);
    draw_icon_button(
        fb,
        328,
        30,
        16,
        11,
        MiniIcon::Bell,
        if aud_on {
            palette::AMBER_GOLD
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::TestAudioChime,
    );
    fb.fill_rect(198, 42, 146, 1, palette::CEDAR_BASE);

    // 2x3 Mixer Grid (y=46..88)
    let mix_defs: [(bool, MiniIcon, &str, [u8; 4], [u8; 4], UiAction); 6] = [
        (
            state.save.settings.mixer_rain,
            MiniIcon::Raindrop,
            "RAIN",
            palette::RIVER_SHALLOW,
            palette::INK_PLUM,
            UiAction::ToggleMixerRain,
        ),
        (
            state.save.settings.mixer_campfire,
            MiniIcon::Campfire,
            "FIRE",
            palette::CORAL_FISH,
            palette::CREAM_PAPER,
            UiAction::ToggleMixerCampfire,
        ),
        (
            state.save.settings.mixer_breeze,
            MiniIcon::Wind,
            "WIND",
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            UiAction::ToggleMixerBreeze,
        ),
        (
            state.save.settings.mixer_vinyl,
            MiniIcon::Vinyl,
            "VINYL",
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            UiAction::ToggleMixerVinyl,
        ),
        (
            state.save.settings.mixer_brown_noise,
            MiniIcon::BrownWave,
            "BROWN",
            palette::OAK_WARM,
            palette::CREAM_PAPER,
            UiAction::ToggleMixerBrownNoise,
        ),
        (
            state.save.settings.mixer_thunder,
            MiniIcon::Thunder,
            "THNDR",
            palette::DENIM_COZY,
            palette::CREAM_PAPER,
            UiAction::ToggleMixerThunder,
        ),
    ];
    for (i, (on, icon, lbl, on_bg, on_fg, act)) in mix_defs.into_iter().enumerate() {
        let col = (i % 3) as i32;
        let row = (i / 3) as i32;
        let mx = 198 + col * 50;
        let my = 46 + row * 21;
        draw_icon_label_button(
            fb,
            mx,
            my,
            46,
            18,
            icon,
            lbl,
            if on { on_bg } else { palette::CREAM_PAPER },
            if on { on_fg } else { palette::INK_PLUM },
            hits,
            act,
        );
    }

    // 1-Click Mood Presets (y=91..137)
    font::draw_text_clipped(
        fb,
        198,
        92,
        146,
        if id { "PRESET 1-KLIK:" } else { "1-CLICK PRESETS:" },
        palette::CEDAR_BASE,
    );
    let presets = [
        (AudioPreset::RainyLofi, "RAINY LOFI"),
        (AudioPreset::DeepWork, "DEEP WORK"),
        (AudioPreset::NightCamp, "NIGHT CAMP"),
        (AudioPreset::ZenStudy, "ZEN STUDY"),
    ];
    for (i, (pr, lbl)) in presets.into_iter().enumerate() {
        let col = (i % 2) as i32;
        let row = (i / 2) as i32;
        let px = 198 + col * 75;
        let py = 103 + row * 17;
        let act = state.active_audio_preset == Some(pr);
        draw_button(
            fb,
            px,
            py,
            71,
            14,
            lbl,
            if act {
                palette::SAGE_LEAF
            } else {
                palette::CREAM_PAPER
            },
            palette::INK_PLUM,
            hits,
            UiAction::ApplyAudioPreset(pr),
        );
    }
}

/// Feature 24 — 1-Click Compact Quick Productivity & Audio Popover (`264×240` logical px).
/// Top `264×146` wooden card + bottom-right `180×90` live diorama (zero jump, alpha=0 around diorama).
fn render_quick_popover(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    kind: QuickPopoverKind,
    hits: &mut Vec<HitRect>,
) {
    let panel = assets.get("ui_panel_9slice");
    let s = i18n::strings(state.locale);
    let id = matches!(state.locale, i18n::Locale::Id);

    // 1. Top Compact Wooden Popover Frame (264 x 146)
    fb.blit_9slice(panel, 0, 0, POPOVER_W as i32, 146);
    fb.fill_rect(6, 23, POPOVER_W as i32 - 12, 1, palette::CEDAR_BASE);

    // Popover Header Switcher: [✓] [📅] [♪] (active expands with label!)
    let items: [(QuickPopoverKind, MiniIcon, &str); 3] = [
        (QuickPopoverKind::Tasks, MiniIcon::Tasks, s.tasks_tab_lbl),
        (QuickPopoverKind::Agenda, MiniIcon::Calendar, s.agenda_tab_lbl),
        (QuickPopoverKind::Audio, MiniIcon::MusicNote, s.tab_audio),
    ];
    let mut hx = 7i32;
    for (k, icon, lbl) in items {
        let act = k == kind;
        let w = if act { 68 } else { 22 };
        let bg = if act {
            palette::OAK_WARM
        } else {
            palette::PARCHMENT_MID
        };
        let fg = if act {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        if act {
            draw_icon_label_button(
                fb,
                hx,
                7,
                w,
                14,
                icon,
                lbl,
                bg,
                fg,
                hits,
                UiAction::SwitchQuickPopover(k),
            );
        } else {
            draw_icon_button(
                fb,
                hx,
                7,
                w,
                14,
                icon,
                bg,
                fg,
                hits,
                UiAction::SwitchQuickPopover(k),
            );
        }
        hx += w + 2;
    }

    // Mini Timer Clock + Right Header Controls: [Pin] [Full] [Close]
    let clock = state.timer.display_clock();
    font::draw_text(fb, 144, 11, &clock, palette::BARK_DARK);

    draw_icon_button(
        fb,
        204,
        7,
        16,
        14,
        MiniIcon::PinTiny,
        if state.popover_pinned {
            palette::SAGE_LEAF
        } else {
            palette::PARCHMENT_MID
        },
        palette::INK_PLUM,
        hits,
        UiAction::TogglePopoverPin,
    );
    draw_icon_button(
        fb,
        222,
        7,
        16,
        14,
        MiniIcon::ExpandTiny,
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::OpenFullFromPopover,
    );
    draw_icon_button(
        fb,
        240,
        7,
        16,
        14,
        MiniIcon::CloseTiny,
        palette::TERRACOTTA,
        palette::CREAM_PAPER,
        hits,
        UiAction::CloseQuickPopover,
    );

    // 2. Popover Body (x=8..256, w=248, y=27..139, h=112)
    match kind {
        QuickPopoverKind::Tasks => render_popover_tasks(fb, state, s, id, hits),
        QuickPopoverKind::Agenda => render_popover_agenda(fb, state, s, id, hits),
        QuickPopoverKind::Audio => render_popover_audio(fb, state, s, id, hits),
    }

    // 3. Bottom-Right Live Floating Diorama (180x90 at (84, 150) — zero jump on minimize!)
    scene::render_diorama(fb, assets, state, 84, 150, hits, false);

    // 4. Unified Hover Highlight + 150ms Crisp Bilingual Tooltip
    render_expanded_hover_and_tooltip(fb, state, hits);
}

fn render_popover_tasks(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    id: bool,
    hits: &mut Vec<HitRect>,
) {
    // Row 1 (y=27..39): Task list switcher (Local / Google) + remaining count pill
    let list_lbl = if let Some(lid) = &state.sync_ui.selected_task_list_id {
        state
            .sync_ui
            .task_lists
            .iter()
            .find(|l| &l.list_id == lid)
            .map(|l| format!("G: {}", l.title))
            .unwrap_or_else(|| "G: Tasks".to_string())
    } else {
        s.local_tasks_lbl.to_string()
    };
    if state.sync_ui.is_connected() && !state.sync_ui.task_lists.is_empty() {
        draw_button(fb, 8, 27, 15, 12, "<", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::CycleTaskList(-1));
        draw_status_pill(fb, 25, 27, 134, 12, &list_lbl, palette::CREAM_PAPER, palette::BARK_DARK);
        draw_button(fb, 161, 27, 15, 12, ">", palette::PARCHMENT_MID, palette::INK_PLUM, hits, UiAction::CycleTaskList(1));
    } else {
        draw_status_pill(fb, 8, 27, 168, 12, &list_lbl, palette::CREAM_PAPER, palette::BARK_DARK);
    }
    let open_cnt = state.open_tasks_count();
    let cnt_lbl = if id {
        format!("{} SISA", open_cnt)
    } else {
        format!("{} OPEN", open_cnt)
    };
    draw_status_pill(fb, 180, 27, 76, 12, &cnt_lbl, palette::PARCHMENT_MID, palette::PINE_BASE);

    // Row 2 (y=42..56): Quick Add Input + [+] button
    fb.fill_rect(8, 42, 206, 14, palette::CREAM_PAPER);
    fb.stroke_rect(
        8,
        42,
        206,
        14,
        if state.task_input_focused {
            palette::AMBER_GOLD
        } else {
            palette::CEDAR_BASE
        },
    );
    if state.task_input.is_empty() && !state.task_input_focused {
        font::draw_text_clipped(fb, 12, 46, 198, s.add_task_hint, palette::MUTED_STONE);
    } else {
        let cursor = if state.task_input_focused && ((state.anim_time * 2.0) as i32) % 2 == 0 {
            "_"
        } else {
            ""
        };
        let disp = format!("{}{}", state.task_input, cursor);
        font::draw_text_clipped(fb, 12, 46, 198, &disp, palette::INK_PLUM);
    }
    hits.push(HitRect::new(8, 42, 206, 14, UiAction::FocusTaskInput));
    draw_button(
        fb,
        217,
        42,
        39,
        14,
        "+ADD",
        palette::SAGE_LEAF,
        palette::INK_PLUM,
        hits,
        UiAction::AddTask,
    );

    // Rows 3..7 (y=59..139): 5 crisp compact task rows (15px each)
    let visible = 5usize;
    if state.sync_ui.selected_task_list_id.is_some() {
        let gtasks = state.sync_ui.active_google_tasks();
        if gtasks.is_empty() {
            fb.fill_rect(8, 59, 248, 78, palette::PARCHMENT_MID);
            fb.stroke_rect(8, 59, 248, 78, palette::CEDAR_BASE);
            font::draw_text_clipped(fb, 18, 92, 228, s.empty_tasks, palette::MUTED_STONE);
            return;
        }
        let scroll = state.task_scroll.min(gtasks.len().saturating_sub(visible));
        for slot in 0..visible {
            let Some(task) = gtasks.get(scroll + slot) else { break; };
            let ry = 59 + (slot as i32) * 16;
            fb.fill_rect(8, ry, 248, 14, palette::PARCHMENT_MID);
            fb.stroke_rect(8, ry, 248, 14, palette::CEDAR_BASE);
            let cb_bg = if task.completed { palette::SAGE_LEAF } else { palette::CREAM_PAPER };
            fb.fill_rect(11, ry + 2, 10, 10, cb_bg);
            fb.stroke_rect(11, ry + 2, 10, 10, palette::INK_PLUM);
            if task.completed {
                font::draw_text(fb, 13, ry + 4, "v", palette::INK_PLUM);
            }
            hits.push(HitRect::new(8, ry, 226, 14, UiAction::ToggleGoogleTask(task.local_id.clone())));
            let title = if state.meeting_stealth_active {
                "[Stealth Task]"
            } else {
                &task.title
            };
            font::draw_text_clipped(
                fb,
                25,
                ry + 4,
                206,
                title,
                if task.completed { palette::MUTED_STONE } else { palette::INK_PLUM },
            );
            draw_button(
                fb,
                238,
                ry + 1,
                16,
                12,
                "X",
                palette::TERRACOTTA,
                palette::CREAM_PAPER,
                hits,
                UiAction::DeleteGoogleTask(task.local_id.clone()),
            );
        }
        return;
    }

    if state.save.tasks.is_empty() {
        fb.fill_rect(8, 59, 248, 78, palette::PARCHMENT_MID);
        fb.stroke_rect(8, 59, 248, 78, palette::CEDAR_BASE);
        font::draw_text_clipped(fb, 16, 86, 232, s.empty_tasks, palette::BARK_DARK);
        font::draw_text_clipped(fb, 16, 100, 232, s.empty_tasks_sub, palette::MUTED_STONE);
        return;
    }

    let scroll = state.task_scroll.min(state.save.tasks.len().saturating_sub(visible));
    for slot in 0..visible {
        let idx = scroll + slot;
        let Some(task) = state.save.tasks.get(idx) else { break; };
        let ry = 59 + (slot as i32) * 16;
        fb.fill_rect(8, ry, 248, 14, palette::PARCHMENT_MID);
        fb.stroke_rect(8, ry, 248, 14, palette::CEDAR_BASE);
        let cb_bg = if task.completed { palette::SAGE_LEAF } else { palette::CREAM_PAPER };
        fb.fill_rect(11, ry + 2, 10, 10, cb_bg);
        fb.stroke_rect(11, ry + 2, 10, 10, palette::INK_PLUM);
        if task.completed {
            font::draw_text(fb, 13, ry + 4, "v", palette::INK_PLUM);
        }
        hits.push(HitRect::new(8, ry, 226, 14, UiAction::ToggleTask(idx)));
        let title = if state.meeting_stealth_active {
            "[Stealth Task]"
        } else {
            &task.title
        };
        font::draw_text_clipped(
            fb,
            25,
            ry + 4,
            206,
            title,
            if task.completed { palette::MUTED_STONE } else { palette::INK_PLUM },
        );
        draw_button(
            fb,
            238,
            ry + 1,
            16,
            12,
            "X",
            palette::TERRACOTTA,
            palette::CREAM_PAPER,
            hits,
            UiAction::DeleteTask(idx),
        );
    }
}

fn render_popover_agenda(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    id: bool,
    hits: &mut Vec<HitRect>,
) {
    // Top action row (y=27..41): Date pill + [+ NEW] + [ALMANAC] (1-click standalone calendar!)
    draw_status_pill(
        fb,
        8,
        27,
        118,
        14,
        &state.today_date,
        palette::CREAM_PAPER,
        palette::BARK_DARK,
    );
    draw_button(
        fb,
        130,
        27,
        46,
        14,
        if id { "+BARU" } else { "+NEW" },
        palette::PARCHMENT_MID,
        palette::INK_PLUM,
        hits,
        UiAction::QuickNewEvent,
    );
    draw_icon_label_button(
        fb,
        180,
        27,
        76,
        14,
        MiniIcon::Calendar,
        s.open_almanac,
        palette::AMBER_GOLD,
        palette::INK_PLUM,
        hits,
        UiAction::OpenAlmanac,
    );

    if !state.sync_ui.is_connected() {
        fb.fill_rect(8, 45, 248, 92, palette::PARCHMENT_MID);
        fb.stroke_rect(8, 45, 248, 92, palette::CEDAR_BASE);
        font::draw_text_clipped(
            fb,
            16,
            60,
            232,
            if id {
                "Hubungkan Google untuk Agenda,"
            } else {
                "Connect Google for live Agenda,"
            },
            palette::BARK_DARK,
        );
        font::draw_text_clipped(
            fb,
            16,
            73,
            232,
            if id {
                "atau buka Almanak offline!"
            } else {
                "or open Almanac offline!"
            },
            palette::MUTED_STONE,
        );
        draw_button(
            fb,
            20,
            96,
            106,
            18,
            s.connect_google,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::OpenAccountSetup,
        );
        draw_button(
            fb,
            134,
            96,
            106,
            18,
            s.open_almanac,
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            UiAction::OpenAlmanac,
        );
        return;
    }

    let entries = state.today_and_tomorrow_events();
    if entries.is_empty() {
        fb.fill_rect(8, 45, 248, 92, palette::PARCHMENT_MID);
        fb.stroke_rect(8, 45, 248, 92, palette::CEDAR_BASE);
        font::draw_text_clipped(fb, 18, 76, 228, s.empty_agenda, palette::MUTED_STONE);
        draw_button(
            fb,
            64,
            98,
            136,
            18,
            if id { "BUKA KALENDER ALMANAK" } else { "OPEN FULL ALMANAC" },
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            UiAction::OpenAlmanac,
        );
        return;
    }

    let visible = 4usize;
    let scroll = state.agenda_scroll.min(entries.len().saturating_sub(visible));
    for slot in 0..visible {
        let Some(ev) = entries.get(scroll + slot) else { break; };
        let ry = 46 + (slot as i32) * 23;
        let bg = if ev.is_live {
            palette::SAND_HIGHLIGHT
        } else {
            palette::PARCHMENT_MID
        };
        fb.fill_rect(8, ry, 248, 20, bg);
        fb.stroke_rect(8, ry, 248, 20, palette::CEDAR_BASE);
        fb.fill_rect(11, ry + 3, 4, 14, ev.color);
        fb.stroke_rect(11, ry + 3, 4, 14, palette::INK_PLUM);

        let dt_lbl = format!("{} {}", ev.day_badge, ev.time_label);
        font::draw_text_clipped(fb, 19, ry + 2, 175, &dt_lbl, palette::BARK_DARK);
        font::draw_text_clipped(fb, 19, ry + 11, 175, &ev.summary, palette::INK_PLUM);

        if let Some(link) = &ev.hangout_link {
            draw_icon_button(
                fb,
                214,
                ry + 3,
                18,
                14,
                MiniIcon::Camera,
                palette::DENIM_COZY,
                palette::CREAM_PAPER,
                hits,
                UiAction::OpenMeetLink(link.clone()),
            );
        }
        draw_icon_button(
            fb,
            234,
            ry + 3,
            18,
            14,
            MiniIcon::Play,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::StartEventFocus(ev.local_id.clone()),
        );
    }
}

fn render_popover_audio(
    fb: &mut Framebuffer,
    state: &GameState,
    s: &'static i18n::Strings,
    _id: bool,
    hits: &mut Vec<HitRect>,
) {
    let aud_on = state.save.settings.sound_enabled && !state.meeting_stealth_active;

    // Row 1 (y=27..53): Compact Cassette Window (w=208) + Master [ON/OFF] (w=36)
    draw_cassette_window(fb, state, 8, 27, 208, 26);
    draw_button(
        fb,
        220,
        27,
        36,
        26,
        if aud_on { s.on_lbl } else { s.off_lbl },
        if aud_on {
            palette::SAGE_LEAF
        } else {
            palette::CREAM_PAPER
        },
        palette::INK_PLUM,
        hits,
        UiAction::ToggleSound,
    );

    // Row 2 (y=56..68): 5 Station Pills across x=8..256 (w=248)
    let widths = [49i32, 51, 51, 49, 40];
    let mut sx = 8i32;
    for (idx, st) in MusicStation::ALL.iter().copied().enumerate() {
        let w = widths[idx];
        let act = state.save.settings.music_station == st;
        let bg = if act {
            if st == MusicStation::Off {
                palette::MUTED_STONE
            } else {
                palette::AMBER_GOLD
            }
        } else {
            palette::CREAM_PAPER
        };
        let fg = if act && st == MusicStation::Off {
            palette::CREAM_PAPER
        } else {
            palette::INK_PLUM
        };
        draw_button(
            fb,
            sx,
            56,
            w,
            12,
            st.short_label(),
            bg,
            fg,
            hits,
            UiAction::SetMusicStation(st),
        );
        sx += w + 2;
    }

    // Row 3 (y=71..89): 6-Layer Mixer Strip (6 crisp icon buttons across x=8..256, 39x18 each)
    let mix: [(bool, MiniIcon, [u8; 4], [u8; 4], UiAction); 6] = [
        (state.save.settings.mixer_rain, MiniIcon::Raindrop, palette::RIVER_SHALLOW, palette::INK_PLUM, UiAction::ToggleMixerRain),
        (state.save.settings.mixer_campfire, MiniIcon::Campfire, palette::CORAL_FISH, palette::CREAM_PAPER, UiAction::ToggleMixerCampfire),
        (state.save.settings.mixer_breeze, MiniIcon::Wind, palette::SAGE_LEAF, palette::INK_PLUM, UiAction::ToggleMixerBreeze),
        (state.save.settings.mixer_vinyl, MiniIcon::Vinyl, palette::AMBER_GOLD, palette::INK_PLUM, UiAction::ToggleMixerVinyl),
        (state.save.settings.mixer_brown_noise, MiniIcon::BrownWave, palette::OAK_WARM, palette::CREAM_PAPER, UiAction::ToggleMixerBrownNoise),
        (state.save.settings.mixer_thunder, MiniIcon::Thunder, palette::DENIM_COZY, palette::CREAM_PAPER, UiAction::ToggleMixerThunder),
    ];
    for (i, (on, icon, on_bg, on_fg, act)) in mix.into_iter().enumerate() {
        let mx = 8 + (i as i32) * 42;
        draw_icon_button(
            fb,
            mx,
            71,
            38,
            17,
            icon,
            if on { on_bg } else { palette::CREAM_PAPER },
            if on { on_fg } else { palette::INK_PLUM },
            hits,
            act,
        );
    }

    // Row 4 (y=91..119): Compact 3 Volume Steppers (M / A / S side-by-side compact pills)
    let vols: [(&str, u8, bool, [u8; 4], UiAction); 3] = [
        ("MUS", state.save.settings.music_volume, aud_on && state.save.settings.music_station.is_active(), palette::AMBER_GOLD, UiAction::CycleMusicVolume),
        ("AMB", state.save.settings.ambient_volume, aud_on, palette::RIVER_SHALLOW, UiAction::CycleAmbientVolume),
        ("SFX", state.save.settings.sfx_volume, aud_on, palette::SAGE_LEAF, UiAction::CycleSfxVolume),
    ];
    for (i, (lbl, pct, active, col, act)) in vols.into_iter().enumerate() {
        let vx = 8 + (i as i32) * 84;
        let vw = 80;
        fb.fill_rect(vx, 92, vw, 24, palette::PARCHMENT_MID);
        fb.stroke_rect(vx, 92, vw, 24, palette::INK_PLUM);
        let top = format!("{} {}%", lbl, pct);
        font::draw_text(
            fb,
            vx + 4,
            95,
            &top,
            if active && pct > 0 { palette::INK_PLUM } else { palette::MUTED_STONE },
        );
        // Compact 4-bar fill meter underneath
        let segs = match pct { 0 => 0, 1..=35 => 1, 36..=60 => 2, 61..=85 => 3, _ => 4 };
        for s_i in 0..4i32 {
            let sx = vx + 4 + s_i * 18;
            fb.fill_rect(sx, 106, 15, 6, if active && s_i < segs { col } else { palette::SAND_HIGHLIGHT });
            fb.stroke_rect(sx, 106, 15, 6, palette::CEDAR_BASE);
        }
        hits.push(HitRect::new(vx, 92, vw, 24, act));
    }

    // Row 5 (y=121..136): 4 Compact 1-Click Presets
    let presets = [
        (AudioPreset::RainyLofi, "LOFI"),
        (AudioPreset::DeepWork, "WORK"),
        (AudioPreset::NightCamp, "CAMP"),
        (AudioPreset::ZenStudy, "ZEN"),
    ];
    for (i, (pr, lbl)) in presets.into_iter().enumerate() {
        let px = 8 + (i as i32) * 63;
        let act = state.active_audio_preset == Some(pr);
        draw_button(
            fb,
            px,
            121,
            59,
            15,
            lbl,
            if act { palette::SAGE_LEAF } else { palette::CREAM_PAPER },
            palette::INK_PLUM,
            hits,
            UiAction::ApplyAudioPreset(pr),
        );
    }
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

    // Compact Clickable Weather / Frenzy pill top-right of companion card (click cycles weather!)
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
    fb.stroke_rect(138, 160, 32, 12, palette::INK_PLUM);
    let tw = font::measure_text(tag);
    font::draw_text(fb, 138 + ((32 - tw) / 2).max(2), 163, tag, tag_fg);
    hits.push(HitRect::new(138, 160, 32, 12, UiAction::CycleWeatherMode));

    // Human-readable Rod / Boat / Luck stats (clickable -> jumps straight to SHOP -> STORE!)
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
    hits.push(HitRect::new(8, 178, 164, 11, UiAction::OpenBaitShop));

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
    fb.stroke_rect(
        10,
        204,
        160,
        26,
        if state.focus_goal_focused {
            palette::AMBER_GOLD
        } else {
            palette::CEDAR_BASE
        },
    );
    if let Some(toast) = &state.toast_text {
        font::draw_text_clipped(fb, 14, 213, 152, toast, palette::PINE_BASE);
    } else if let Some(meeting) = &state.active_meeting_title {
        font::draw_text(fb, 14, 207, "Meeting Stealth:", palette::DENIM_COZY);
        font::draw_text_clipped(fb, 14, 218, 152, meeting, palette::INK_PLUM);
    } else if let Some(ev_title) = &state.timer.linked_event_title {
        font::draw_text(fb, 14, 207, "Focus Block:", palette::PINE_BASE);
        font::draw_text_clipped(fb, 14, 218, 152, ev_title, palette::INK_PLUM);
    } else if state.focus_goal_focused || state.active_focus_goal_display().is_some() {
        let lbl = if matches!(state.locale, i18n::Locale::Id) {
            "Target Fokus:"
        } else {
            "Focus Goal:"
        };
        font::draw_text(fb, 14, 207, lbl, palette::PINE_BASE);
        let cur = if state.focus_goal_focused && ((state.anim_time * 2.0) as i32) % 2 == 0 {
            "_"
        } else {
            ""
        };
        let disp = if state.focus_goal_focused {
            format!("{}{}", state.save.focus_goal, cur)
        } else {
            state.active_focus_goal_display().unwrap_or("").to_string()
        };
        font::draw_text_clipped(fb, 14, 218, 152, &disp, palette::INK_PLUM);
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
            "Click to set Focus Goal!"
        };
        font::draw_text_clipped(fb, 14, 213, 152, hint, palette::MUTED_STONE);
    }
    hits.push(HitRect::new(10, 204, 160, 26, UiAction::FocusGoalInput));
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
            state.close_story_letter();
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
            state.close_story_letter();
            if sub == WorldSubView::Party
                && state.mp.status == crate::net::room::ConnectionStatus::Offline
            {
                state.mp_connect();
            }
        }
        UiAction::OpenJournal => {
            state.active_tab = ActiveTab::World;
            state.world_sub_view = WorldSubView::Journal;
            state.close_world_spot_card();
            state.close_story_letter();
        }
        UiAction::SelectJournalChapter(idx) => {
            if idx < journal::STORY_CHAPTERS.len() {
                state.journal_selected_chapter = idx;
            }
        }
        UiAction::ClaimStoryChapter(ch_id) => {
            state.claim_story_chapter(&ch_id);
        }
        UiAction::OpenStoryLetter(letter_id) => {
            state.open_story_letter(&letter_id);
        }
        UiAction::CloseStoryLetter => {
            state.close_story_letter();
        }
        UiAction::SelectBundle(idx) => {
            if idx < journal::COZY_BUNDLES.len() {
                state.bundle_selected_idx = idx;
                state.bundle_selected_slot = 0;
            }
        }
        UiAction::SelectBundleSlot(slot_idx) => {
            if slot_idx < 4 {
                state.bundle_selected_slot = slot_idx;
            }
        }
        UiAction::DonateBundleSlot(bundle_id, slot_idx) => {
            state.donate_bundle_slot(&bundle_id, slot_idx);
        }
        UiAction::OpenBundleForFish(item_id) => {
            if let Some((bi, si)) = state.find_bundle_slot_for_fish(&item_id) {
                state.active_tab = ActiveTab::World;
                state.world_sub_view = WorldSubView::Bundles;
                state.bundle_selected_idx = bi;
                state.bundle_selected_slot = si;
                state.close_story_letter();
            }
        }
        UiAction::OpenBiomeDex(biome) => {
            state.active_tab = ActiveTab::World;
            state.world_sub_view = WorldSubView::Fishpedia;
            state.close_story_letter();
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
        UiAction::PetFrostCapybara => {
            state.pet_frost_capybara();
        }
        UiAction::PetFrostBird => {
            state.pet_frost_bird();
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
        UiAction::OpenUpdateModal => {
            state.update_modal_open = true;
        }
        UiAction::DismissUpdateModal => {
            state.dismiss_update_modal();
        }
        UiAction::CheckForUpdates => {
            state.request_check_updates();
        }
        UiAction::StartUpdateDownload => {
            state.start_update_download();
        }
        UiAction::RestartToApplyUpdate => {
            state.request_restart_to_apply_update();
        }
        UiAction::OpenQuickPopover(kind) => {
            state.open_quick_popover(kind);
        }
        UiAction::SwitchQuickPopover(kind) => {
            state.switch_quick_popover(kind);
        }
        UiAction::CloseQuickPopover => {
            state.close_quick_popover();
        }
        UiAction::TogglePopoverPin => {
            state.toggle_popover_pin();
        }
        UiAction::OpenFullFromPopover => {
            state.open_full_from_popover();
        }
        UiAction::SetMusicStation(st) => {
            state.set_music_station(st);
        }
        UiAction::CycleMusicVolume => {
            state.cycle_music_volume();
        }
        UiAction::ToggleMixerVinyl => {
            state.toggle_mixer_vinyl();
        }
        UiAction::ToggleMixerBrownNoise => {
            state.toggle_mixer_brown_noise();
        }
        UiAction::ToggleMixerThunder => {
            state.toggle_mixer_thunder();
        }
        UiAction::ApplyAudioPreset(pr) => {
            state.apply_audio_preset(pr);
        }
        UiAction::TogglePomodoroAutoMood => {
            state.toggle_pomodoro_auto_mood();
        }
        UiAction::ToggleDioramaMusicNotes => {
            state.toggle_diorama_music_notes();
        }
        UiAction::ToggleGlobalHotkeys => {
            state.toggle_global_hotkeys();
        }
        UiAction::CycleLanguage => {
            state.cycle_language();
        }
        UiAction::AdjustCustomFocus(delta) => {
            state.adjust_custom_focus_minutes(delta);
        }
        UiAction::AdjustCustomBreak(delta) => {
            state.adjust_custom_break_minutes(delta);
        }
        UiAction::FocusGoalInput => {
            state.focus_goal_focused = true;
            state.task_input_focused = false;
        }
        UiAction::ClearFocusGoal => {
            state.clear_focus_goal();
        }
        UiAction::ToggleLaunchOnStartup => {
            state.toggle_launch_on_startup();
        }
        UiAction::MpConnect => {
            state.mp.focused_input = None;
            state.mp_connect();
        }
        UiAction::MpDisconnect => {
            state.mp.focused_input = None;
            state.mp_disconnect();
        }
        UiAction::MpCreateRoom(is_public) => {
            state.mp.focused_input = None;
            state.mp_create_room(is_public);
        }
        UiAction::MpJoinRoom(code) => {
            state.mp.focused_input = None;
            state.mp_join_room(&code);
        }
        UiAction::MpJoinCodeInput => {
            state.mp.focused_input = None;
            let code = state.mp.join_code_input.clone();
            state.mp_join_room(&code);
        }
        UiAction::MpLeaveRoom => {
            state.mp.focused_input = None;
            state.mp_leave_room();
        }
        UiAction::MpRefreshPublicRooms => {
            state.mp_refresh_public_rooms();
        }
        UiAction::MpCopyRoomCode => {
            if let Some(code) = state.mp.room_code.clone() {
                let _ = crate::platform::copy_text_to_clipboard(&code);
                state.set_toast(format!("Copied room code: {code}"));
            }
        }
        UiAction::MpHostToggleLock => {
            state.mp_host_toggle_lock();
        }
        UiAction::MpHostKick(pid) => {
            state.mp_host_kick(&pid);
        }
        UiAction::MpSendEmote(eid) => {
            state.mp_send_emote(&eid);
        }
        UiAction::MpSendQuickPhrase(pid) => {
            state.mp_send_quick_phrase(&pid);
        }
        UiAction::MpSendChat => {
            let txt = state.mp.chat_input.clone();
            state.mp_send_chat(&txt);
        }
        UiAction::MpFocusInput(which) => {
            state.mp.focused_input = Some(which);
            state.task_input_focused = false;
            state.focus_goal_focused = false;
        }
        UiAction::MpToggleHideDeepWork => {
            state.save.settings.mp_hide_guests_deep_work =
                !state.save.settings.mp_hide_guests_deep_work;
            state.dirty_save = true;
        }
        UiAction::MpToggleMuteChat => {
            state.save.settings.mp_mute_chat = !state.save.settings.mp_mute_chat;
            state.dirty_save = true;
        }
        UiAction::MpToggleMuteGuestSfx => {
            state.save.settings.mp_mute_guest_sfx = !state.save.settings.mp_mute_guest_sfx;
            state.dirty_save = true;
        }
        UiAction::MpToggleCustomHost => {
            state.mp.show_custom_host = !state.mp.show_custom_host;
            if !state.mp.show_custom_host && state.mp.focused_input == Some("server") {
                state.mp.focused_input = None;
            }
        }
    }
    cmds
}

/// Feature 22 & 24 — Unified mouse wheel scrolling across Expanded Mode & Quick Popovers.
pub fn handle_expanded_wheel(state: &mut GameState, step: i32) -> bool {
    if step == 0 || state.journal_letter_modal.is_some() {
        return false;
    }
    let action = match state.ui_mode {
        UiMode::QuickPopover(QuickPopoverKind::Tasks) => Some(UiAction::ScrollTasks(step)),
        UiMode::QuickPopover(QuickPopoverKind::Agenda) => Some(UiAction::ScrollAgenda(step)),
        UiMode::Expanded => match state.active_tab {
            ActiveTab::FocusTasks => match state.focus_sub_view {
                FocusSubView::Tasks => Some(UiAction::ScrollTasks(step)),
                FocusSubView::Agenda => Some(UiAction::ScrollAgenda(step)),
                FocusSubView::Stats => Some(UiAction::CycleStatsWeek(-step)),
            },
            ActiveTab::Audio => None,
            ActiveTab::World => match state.world_sub_view {
                WorldSubView::Fishpedia => Some(UiAction::CycleLogPage(step)),
                _ => None,
            },
            ActiveTab::Bag => match state.bag_sub_view {
                BagSubView::Fish | BagSubView::Mats => Some(UiAction::CycleBagPage(step)),
                BagSubView::Gear => Some(UiAction::ScrollWardrobe(step)),
                BagSubView::Craft => Some(UiAction::ScrollCraft(step)),
            },
            ActiveTab::Shop => match state.shop_sub_view {
                ShopSubView::Outfit => Some(UiAction::ScrollOutfit(step)),
                _ => None,
            },
            ActiveTab::Setup => None,
        },
        _ => None,
    };
    if let Some(act) = action {
        let _ = apply_ui_action(state, act);
        true
    } else {
        false
    }
}

/// Feature 22 & 24 — Lightweight keyboard shortcuts in Expanded Mode & Quick Popovers:
/// `1..6` switch 6 Pillar tabs (Expanded), `Space` toggles Play/Pause, `M` toggles Mute, `Esc` dismisses/minimizes.
pub fn handle_expanded_shortcut(state: &mut GameState, vk: u16) -> bool {
    if state.ui_mode == UiMode::Minimized
        || state.task_input_focused
        || state.focus_goal_focused
        || state.mp.focused_input.is_some()
    {
        return false;
    }
    if state.ui_mode.is_popover() {
        return match vk {
            0x20 => {
                let _ = apply_ui_action(state, UiAction::ToggleFocus);
                true
            }
            0x4D => {
                let _ = apply_ui_action(state, UiAction::ToggleSound);
                true
            }
            0x1B => {
                state.close_quick_popover();
                true
            }
            _ => false,
        };
    }
    match vk {
        0x31 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::FocusTasks));
            true
        }
        0x32 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::Audio));
            true
        }
        0x33 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::World));
            true
        }
        0x34 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::Bag));
            true
        }
        0x35 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::Shop));
            true
        }
        0x36 => {
            let _ = apply_ui_action(state, UiAction::SelectTab(ActiveTab::Setup));
            true
        }
        0x20 => {
            let _ = apply_ui_action(state, UiAction::ToggleFocus);
            true
        }
        0x4D => {
            let _ = apply_ui_action(state, UiAction::ToggleSound);
            true
        }
        0x1B => {
            if state.update_modal_open {
                state.dismiss_update_modal();
            } else if state.journal_letter_modal.is_some() {
                state.close_story_letter();
            } else if state.active_session_haul().is_some() {
                state.dismiss_session_haul();
            } else if state.world_map_card_open {
                state.close_world_spot_card();
            } else {
                state.toggle_expand();
            }
            true
        }
        _ => false,
    }
}
