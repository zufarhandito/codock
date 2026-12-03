use crate::assets::AssetBank;
use crate::core::biome::BiomeId;
use crate::core::dock::{
    bottom_deck_anchor_x, DockEdge, NotchCatchToast, NOTCH_TOP_IDLE_H, NOTCH_TOP_IDLE_W,
    NOTCH_V_IDLE_H, NOTCH_V_IDLE_W,
};
use crate::core::fishing::FishingPhase;
use crate::core::state::{GameState, TimeOfDay, WeatherKind};
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::scene;
use crate::renderer::ui::{HitRect, UiAction};
use crate::renderer::Framebuffer;

/// Reusable, data-driven multi-biome theme configuration for all 3 Smart Notch sides.
/// Adding future biomes (e.g., Sakura Pond, Snowy Pier, Autumn Creek) only requires
/// adding a new `BiomeNotchTheme` constructor with its palette & sprite IDs.
#[derive(Debug, Clone, Copy)]
pub struct BiomeNotchTheme {
    pub sky_top: [u8; 4],
    pub sky_mid: [u8; 4],
    pub hill_col: [u8; 4],
    pub water_mid: [u8; 4],
    pub water_deep: [u8; 4],
    pub water_shimmer: [u8; 4],
    pub water_accent: [u8; 4],
    pub mini_pine_sprite: &'static str,
    pub tree_cozy_sprite: &'static str,
    pub tree_pine_sprite: &'static str,
    pub bush_sprite: &'static str,
    pub reeds_sprite: &'static str,
    pub vines_sprite: &'static str,
    pub rock_large_sprite: &'static str,
    pub rock_mini_sprite: &'static str,
    pub tuft_mini_sprite: &'static str,
    pub mini_dock_sprite: &'static str,
    pub lantern_sprite: &'static str,
    pub bobber_sprite: &'static str,
}

impl BiomeNotchTheme {
    pub fn for_biome(biome: BiomeId, tod: TimeOfDay) -> Self {
        match biome {
            BiomeId::CozyRiverbank => Self::cozy_riverbank(tod),
            BiomeId::BambooMistGorge => Self::bamboo_mist_gorge(tod),
            BiomeId::CoralCove => Self::coral_cove(tod),
            BiomeId::MapleVale => Self::maple_vale(tod),
            BiomeId::FrostpineValley => Self::frostpine_valley(tod),
        }
    }

    pub fn cozy_riverbank(tod: TimeOfDay) -> Self {
        let (sky_top, sky_mid, hill_col, water_mid, water_deep, water_shimmer, water_accent) =
            match tod {
                TimeOfDay::Morning => (
                    palette::RIVER_SHALLOW,
                    palette::WATER_FOAM,
                    palette::PINE_BASE,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::CREAM_PAPER,
                    palette::RIVER_SHALLOW,
                ),
                TimeOfDay::Day => (
                    palette::RIVER_SHALLOW,
                    palette::WATER_FOAM,
                    palette::PINE_BASE,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::WATER_FOAM,
                    palette::RIVER_SHALLOW,
                ),
                TimeOfDay::Evening => (
                    palette::DENIM_COZY,
                    palette::TERRACOTTA,
                    palette::MOSS_SHADOW,
                    palette::DENIM_COZY,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::AMBER_GOLD,
                ),
                TimeOfDay::Night => (
                    palette::INK_PLUM,
                    palette::RIVER_DEEP,
                    palette::MOSS_SHADOW,
                    palette::DENIM_COZY,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::RIVER_MID,
                ),
            };

        Self {
            sky_top,
            sky_mid,
            hill_col,
            water_mid,
            water_deep,
            water_shimmer,
            water_accent,
            mini_pine_sprite: "scenery_mini_pine",
            tree_cozy_sprite: "scenery_tree_cozy",
            tree_pine_sprite: "scenery_tree_pine",
            bush_sprite: "scenery_bush_lush",
            reeds_sprite: "scenery_reeds",
            vines_sprite: "scenery_hanging_vines",
            rock_large_sprite: "scenery_rock_mossy",
            rock_mini_sprite: "prop_mini_rock",
            tuft_mini_sprite: "prop_mini_tuft",
            mini_dock_sprite: "prop_mini_dock",
            lantern_sprite: "prop_lantern",
            bobber_sprite: "prop_bobber",
        }
    }

    pub fn bamboo_mist_gorge(tod: TimeOfDay) -> Self {
        let (sky_top, sky_mid, hill_col, water_mid, water_deep, water_shimmer, water_accent) =
            match tod {
                TimeOfDay::Morning => (
                    palette::WATER_FOAM,
                    palette::RIVER_SHALLOW,
                    palette::MOSS_SHADOW,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::CREAM_PAPER,
                    palette::SAGE_LEAF,
                ),
                TimeOfDay::Day => (
                    palette::WATER_FOAM,
                    palette::RIVER_SHALLOW,
                    palette::MOSS_SHADOW,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::WATER_FOAM,
                    palette::SAGE_LEAF,
                ),
                TimeOfDay::Evening => (
                    palette::DENIM_COZY,
                    palette::MUTED_STONE,
                    palette::DEEP_SLATE,
                    palette::DENIM_COZY,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::AMBER_GOLD,
                ),
                TimeOfDay::Night => (
                    palette::INK_PLUM,
                    palette::DEEP_SLATE,
                    palette::MOSS_SHADOW,
                    palette::RIVER_DEEP,
                    palette::DEEP_SLATE,
                    palette::HONEY_GLOW,
                    palette::PINE_BASE,
                ),
            };

        Self {
            sky_top,
            sky_mid,
            hill_col,
            water_mid,
            water_deep,
            water_shimmer,
            water_accent,
            mini_pine_sprite: "scenery_mini_bamboo",
            tree_cozy_sprite: "scenery_bamboo",
            tree_pine_sprite: "scenery_bamboo_leaning",
            bush_sprite: "scenery_grass_undergrowth",
            reeds_sprite: "scenery_mini_bamboo",
            vines_sprite: "scenery_hanging_vines",
            rock_large_sprite: "scenery_rock_mossy",
            rock_mini_sprite: "prop_mini_rock",
            tuft_mini_sprite: "scenery_bamboo_shoot",
            mini_dock_sprite: "prop_bamboo_mini_dock",
            lantern_sprite: "prop_stone_toro",
            bobber_sprite: "prop_bobber",
        }
    }

    pub fn coral_cove(tod: TimeOfDay) -> Self {
        let (sky_top, sky_mid, hill_col, water_mid, water_deep, water_shimmer, water_accent) =
            match tod {
                TimeOfDay::Morning => (
                    palette::RIVER_SHALLOW,
                    palette::WATER_FOAM,
                    palette::RIVER_MID,
                    palette::RIVER_SHALLOW,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::CORAL_FISH,
                ),
                TimeOfDay::Day => (
                    palette::RIVER_SHALLOW,
                    palette::WATER_FOAM,
                    palette::RIVER_MID,
                    palette::RIVER_SHALLOW,
                    palette::RIVER_DEEP,
                    palette::WATER_FOAM,
                    palette::CORAL_FISH,
                ),
                TimeOfDay::Evening => (
                    palette::DENIM_COZY,
                    palette::CORAL_FISH,
                    palette::SOFT_BERRY,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::AMBER_GOLD,
                ),
                TimeOfDay::Night => (
                    palette::INK_PLUM,
                    palette::RIVER_DEEP,
                    palette::DEEP_SLATE,
                    palette::RIVER_DEEP,
                    palette::INK_PLUM,
                    palette::WATER_FOAM,
                    palette::RIVER_SHALLOW,
                ),
            };

        Self {
            sky_top,
            sky_mid,
            hill_col,
            water_mid,
            water_deep,
            water_shimmer,
            water_accent,
            mini_pine_sprite: "scenery_mini_palm",
            tree_cozy_sprite: "scenery_palm_tree",
            tree_pine_sprite: "scenery_mini_palm",
            bush_sprite: "scenery_coral_bush",
            reeds_sprite: "scenery_coral_cluster",
            vines_sprite: "scenery_coral_bush",
            rock_large_sprite: "scenery_coral_cluster",
            rock_mini_sprite: "scenery_coral_cluster",
            tuft_mini_sprite: "scenery_coral_bush",
            mini_dock_sprite: "prop_coral_mini_dock",
            lantern_sprite: "prop_beach_lantern",
            bobber_sprite: "prop_bobber",
        }
    }

    pub fn maple_vale(tod: TimeOfDay) -> Self {
        let (sky_top, sky_mid, hill_col, water_mid, water_deep, water_shimmer, water_accent) =
            match tod {
                TimeOfDay::Morning => (
                    palette::PARCHMENT_MID,
                    palette::PEACH_SKIN,
                    palette::TERRACOTTA,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::AMBER_GOLD,
                ),
                TimeOfDay::Day => (
                    palette::RIVER_SHALLOW,
                    palette::PARCHMENT_MID,
                    palette::CORAL_FISH,
                    palette::RIVER_MID,
                    palette::RIVER_DEEP,
                    palette::AMBER_GOLD,
                    palette::CORAL_FISH,
                ),
                TimeOfDay::Evening => (
                    palette::DEEP_SLATE,
                    palette::CORAL_FISH,
                    palette::SOFT_BERRY,
                    palette::DENIM_COZY,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::AMBER_GOLD,
                ),
                TimeOfDay::Night => (
                    palette::INK_PLUM,
                    palette::DEEP_SLATE,
                    palette::BARK_DARK,
                    palette::RIVER_DEEP,
                    palette::INK_PLUM,
                    palette::AMBER_GOLD,
                    palette::CORAL_FISH,
                ),
            };

        Self {
            sky_top,
            sky_mid,
            hill_col,
            water_mid,
            water_deep,
            water_shimmer,
            water_accent,
            mini_pine_sprite: "scenery_mini_maple",
            tree_cozy_sprite: "scenery_mini_maple",
            tree_pine_sprite: "scenery_mini_pine",
            bush_sprite: "scenery_autumn_bush",
            reeds_sprite: "scenery_reeds",
            vines_sprite: "scenery_hanging_vines",
            rock_large_sprite: "scenery_rock_mossy",
            rock_mini_sprite: "prop_mini_rock",
            tuft_mini_sprite: "prop_mini_tuft",
            mini_dock_sprite: "prop_autumn_mini_dock",
            lantern_sprite: "prop_campfire",
            bobber_sprite: "prop_bobber",
        }
    }

    pub fn frostpine_valley(tod: TimeOfDay) -> Self {
        let (sky_top, sky_mid, hill_col, water_mid, water_deep, water_shimmer, water_accent) =
            match tod {
                TimeOfDay::Morning => (
                    palette::WATER_FOAM,
                    palette::CREAM_PAPER,
                    palette::MOSS_SHADOW,
                    palette::RIVER_SHALLOW,
                    palette::RIVER_DEEP,
                    palette::CREAM_PAPER,
                    palette::WATER_FOAM,
                ),
                TimeOfDay::Day => (
                    palette::RIVER_SHALLOW,
                    palette::WATER_FOAM,
                    palette::MOSS_SHADOW,
                    palette::RIVER_SHALLOW,
                    palette::RIVER_DEEP,
                    palette::CREAM_PAPER,
                    palette::WATER_FOAM,
                ),
                TimeOfDay::Evening => (
                    palette::DENIM_COZY,
                    palette::PEACH_SKIN,
                    palette::DEEP_SLATE,
                    palette::DENIM_COZY,
                    palette::RIVER_DEEP,
                    palette::HONEY_GLOW,
                    palette::WATER_FOAM,
                ),
                TimeOfDay::Night => (
                    palette::INK_PLUM,
                    palette::RIVER_DEEP,
                    palette::DEEP_SLATE,
                    palette::RIVER_DEEP,
                    palette::INK_PLUM,
                    palette::WATER_FOAM,
                    palette::HONEY_GLOW,
                ),
            };

        Self {
            sky_top,
            sky_mid,
            hill_col,
            water_mid,
            water_deep,
            water_shimmer,
            water_accent,
            mini_pine_sprite: "scenery_mini_frostpine",
            tree_cozy_sprite: "scenery_mini_frostpine",
            tree_pine_sprite: "scenery_mini_frostpine",
            bush_sprite: "scenery_snow_bush",
            reeds_sprite: "scenery_reeds",
            vines_sprite: "scenery_hanging_vines",
            rock_large_sprite: "scenery_rock_mossy",
            rock_mini_sprite: "prop_mini_rock",
            tuft_mini_sprite: "prop_mini_tuft",
            mini_dock_sprite: "prop_frost_mini_dock",
            lantern_sprite: "prop_lantern",
            bobber_sprite: "prop_bobber",
        }
    }
}

/// Render the minimized widget according to the Magnetic Multi-Edge Notch & Dock state machine.
/// Strictly preserves hard binary window alpha (`0` or `255`) in every mode and animation frame.
pub fn render_minimized_with_dock(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let edge = state.save.settings.dock_edge;
    let auto_hide = state.save.settings.notch_auto_hide;
    let (lw, lh) = state.active_logical_size();
    fb.resize_if_needed(lw, lh);
    fb.clear();

    // 1. Floating, Pinned (Auto-Hide OFF), or actively being dragged -> full 180x90 organic diorama
    if !edge.is_docked() || !auto_hide || state.dock.dragging {
        scene::render_diorama(fb, assets, state, 0, 0, hits, !state.dock.dragging);
        if state.dock.dragging {
            if let Some(preview_edge) = state.dock.drag_preview_edge {
                if preview_edge.is_docked() {
                    render_drag_snap_hint(fb, preview_edge);
                }
            }
        }
        return;
    }

    // 2. Collapsed compact Notch / Slim Side Tab / Full-Taskbar Bottom Promenade
    if state.dock.reveal <= 0.001 {
        let (vis_w, vis_h) = state.visible_logical_size();
        match edge {
            DockEdge::Bottom => {
                render_bottom_taskbar_promenade(fb, assets, state, hits);
            }
            DockEdge::Top => {
                let stage_w = fb.width as i32;
                let w = (vis_w as i32).clamp(96, stage_w);
                let h = (vis_h as i32).clamp(20, fb.height as i32);
                let px = (stage_w - w) / 2;
                render_top_organic_biome_notch(fb, assets, state, px, 0, w, h, hits);
            }
            DockEdge::Left | DockEdge::Right => {
                let stage_w = fb.width as i32;
                let stage_h = fb.height as i32;
                let w = (vis_w as i32).clamp(16, stage_w);
                let h = (vis_h as i32).clamp(20, stage_h);
                let px = if edge == DockEdge::Right {
                    stage_w - w
                } else {
                    0
                };
                let py = (stage_h - h) / 2;
                render_slim_side_tab_or_activity(fb, assets, state, edge, px, py, w, h, hits);
            }
            DockEdge::Floating => {}
        }
        return;
    }

    // 3. Animating reveal/hide OR fully revealed docked diorama inside FIXED transparent stage
    let show_toolbar = state.dock.reveal >= 0.88;
    let stage_w = fb.width as i32;
    let stage_h = fb.height as i32;
    let (peek_w_u, peek_h_u) = state.active_biome().peek_dimensions();
    let peek_w = peek_w_u as i32;
    let peek_h = peek_h_u as i32;
    let (vis_w_u, vis_h_u) = state.visible_logical_size();
    let vis_w = (vis_w_u as i32).clamp(16, stage_w);
    let vis_h = (vis_h_u as i32).clamp(12, stage_h);

    match edge {
        DockEdge::Bottom => {
            // Organic taskbar slide-up / slide-down: NO box frame!
            let oy = stage_h - vis_h;
            scene::render_diorama(fb, assets, state, 0, oy, hits, show_toolbar);
        }
        DockEdge::Top => {
            let bx = (stage_w - vis_w) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), bx, 0, vis_w, vis_h);
            let ox = (stage_w - peek_w) / 2;
            let oy = vis_h - peek_h - 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            clear_rect(fb, 0, vis_h, stage_w, stage_h - vis_h);
            clear_rect(fb, 0, 0, bx, stage_h);
            clear_rect(fb, bx + vis_w, 0, stage_w - (bx + vis_w), stage_h);
            draw_bay_outer_trim_rect(fb, edge, bx, 0, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (NOTCH_TOP_IDLE_W as i32, NOTCH_TOP_IDLE_H as i32);
                let px = (stage_w - pw) / 2;
                render_top_organic_biome_notch(fb, assets, state, px, 0, pw, ph, hits);
            }
        }
        DockEdge::Right => {
            let rx0 = stage_w - vis_w;
            let by = (stage_h - vis_h) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), rx0, by, vis_w, vis_h);
            let ox = rx0 + 2;
            let oy = (stage_h - peek_h) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            clear_rect(fb, 0, 0, rx0, stage_h);
            clear_rect(fb, 0, 0, stage_w, by);
            clear_rect(fb, 0, by + vis_h, stage_w, stage_h - (by + vis_h));
            draw_bay_outer_trim_rect(fb, edge, rx0, by, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (NOTCH_V_IDLE_W as i32, NOTCH_V_IDLE_H as i32);
                let px = stage_w - pw;
                let py = (stage_h - ph) / 2;
                render_slim_side_tab_or_activity(fb, assets, state, edge, px, py, pw, ph, hits);
            }
        }
        DockEdge::Left => {
            let by = (stage_h - vis_h) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), 0, by, vis_w, vis_h);
            let ox = vis_w - peek_w - 2;
            let oy = (stage_h - peek_h) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            clear_rect(fb, vis_w, 0, stage_w - vis_w, stage_h);
            clear_rect(fb, 0, 0, stage_w, by);
            clear_rect(fb, 0, by + vis_h, stage_w, stage_h - (by + vis_h));
            draw_bay_outer_trim_rect(fb, edge, 0, by, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (NOTCH_V_IDLE_W as i32, NOTCH_V_IDLE_H as i32);
                let py = (stage_h - ph) / 2;
                render_slim_side_tab_or_activity(fb, assets, state, edge, 0, py, pw, ph, hits);
            }
        }
        DockEdge::Floating => {
            scene::render_diorama(fb, assets, state, 0, 0, hits, true);
        }
    }
}

// =============================================================================
// 1. TOP EDGE — LUSH ORGANIC OVERHANGING BIOME STRIP
// No clipped smooth box border! Swaying mini pines, lush bushes, reeds, mossy
// stones, and dangling vines break organically past left, right, and bottom edges.
// =============================================================================

#[allow(clippy::too_many_arguments)]
fn render_top_organic_biome_notch(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    hits: &mut Vec<HitRect>,
) {
    let t = state.anim_time;
    let tod = state.current_time_of_day();
    let weather = state.effective_weather();
    let biome = state.active_biome();
    let theme = BiomeNotchTheme::for_biome(biome, tod);
    let stealth = state.meeting_stealth_active;
    let is_biting = state.fishing.is_biting() && !stealth;
    let is_night_or_eve = matches!(tod, TimeOfDay::Evening | TimeOfDay::Night);
    let wind = if weather == WeatherKind::Breezy {
        1.7
    } else {
        1.0
    };

    // Core sky+water strip inset horizontally (6px each side) & vertically (bottom 6px)
    // so overhanging trees, bushes, corals, rocks & vines break freely into alpha=0 space!
    let core_x = px + 6;
    let core_w = (w - 12).max(24);
    let core_h = (h - 6).max(16);

    // 1. Sky backdrop + horizon band
    fb.fill_rect(core_x, py, core_w, core_h, theme.sky_top);
    fb.fill_rect(core_x, py + (core_h / 2) - 2, core_w, 5, theme.sky_mid);

    // 2. Biome-specific distant silhouette + water strip
    match biome {
        BiomeId::CoralCove => {
            // Distant sunlit tropical islet dome peeking above turquoise horizon
            let islet_cx = core_x + core_w / 2 - 12;
            for dx in -16..=16 {
                let ix = islet_cx + dx;
                if ix > core_x + 4 && ix < core_x + core_w - 4 {
                    let h_peak = ((1.0 - (dx as f32 / 16.0).powi(2)).max(0.0) * 4.2) as i32;
                    if h_peak > 0 {
                        fb.fill_rect(ix, py + core_h - 8 - h_peak, 1, h_peak, theme.hill_col);
                    }
                }
            }
            // Crystal-clear sunlit turquoise-to-navy coral lagoon (8px deep!)
            let wy = py + core_h - 8;
            let (w_top, w_mid, w_deep, sand_c) = coral_lagoon_colors(tod);
            fb.fill_rect(core_x, wy, core_w, 2, w_top);
            fb.fill_rect(core_x, wy + 2, core_w, 3, w_mid);
            fb.fill_rect(core_x, wy + 5, core_w, 2, w_deep);
            // Sunlit golden sand channel peeking in the center floor
            let sand_w = (core_w / 3).max(18);
            let sand_x = core_x + (core_w - sand_w) / 2;
            fb.fill_rect(sand_x, wy + 6, sand_w, 1, sand_c);
            fb.fill_rect(core_x, py + core_h - 1, core_w, 1, palette::INK_PLUM);

            // Surface shimmer ripples
            let wave_shift = ((t * 4.5) as i32) % 8;
            for base_off in [22, 52, core_w - 48, core_w - 24] {
                let sx = core_x + base_off + (wave_shift / 2) - 2;
                if sx >= core_x + 10 && sx + 5 <= core_x + core_w - 10 {
                    fb.fill_rect(sx, wy, 5, 1, theme.water_shimmer);
                }
            }

            // Tiny animated reef fish & rising pearl bubbles swimming inside the lagoon!
            let f1_x = core_x + 28 + (((t * 7.0).sin() * 14.0).round() as i32);
            let f2_x = core_x + core_w - 42 + (((t * 5.5 + 1.8).cos() * 12.0).round() as i32);
            draw_tiny_notch_fish(fb, f1_x, wy + 3, notch_tint([0xF0, 0x7A, 0x3A], tod), true);
            draw_tiny_notch_fish(fb, f2_x, wy + 4, notch_tint([0x54, 0xC8, 0xE8], tod), false);
            let bub_y = wy + 5 - (((t * 3.0) as i32) % 4);
            fb.put_pixel(core_x + 42, bub_y, theme.water_shimmer);
            fb.put_pixel(core_x + core_w - 46, wy + 5 - (((t * 3.0 + 2.0) as i32) % 4), theme.water_shimmer);
        }
        BiomeId::BambooMistGorge => {
            // Sharp misty karst mountain peaks
            for hx in (core_x + 2)..(core_x + core_w - 2) {
                let rel = (hx - core_x) as f32;
                let peak = ((rel * 0.14).sin().abs() * 4.5 + (rel * 0.06).cos().abs() * 2.0) as i32;
                fb.fill_rect(hx, py + core_h - 7 - peak, 1, peak + 2, theme.hill_col);
            }
            let wy = py + core_h - 6;
            fb.fill_rect(core_x, wy, core_w, 3, theme.water_mid);
            fb.fill_rect(core_x, wy + 3, core_w, 2, theme.water_deep);
            fb.fill_rect(core_x, py + core_h - 1, core_w, 1, palette::INK_PLUM);
            // Soft misty jade shimmer bands
            let wave_shift = ((t * 3.2) as i32) % 10;
            for base_off in [18, 46, core_w - 48, core_w - 24] {
                let sx = core_x + base_off + (wave_shift / 2) - 2;
                if sx >= core_x + 8 && sx + 7 <= core_x + core_w - 8 {
                    fb.fill_rect(sx, wy + 1, 7, 1, theme.water_shimmer);
                }
            }
            for base_off in [30, 64] {
                let sx = core_x + base_off - (wave_shift / 3);
                if sx >= core_x + 8 && sx + 6 <= core_x + core_w - 8 {
                    fb.fill_rect(sx, wy + 3, 6, 1, theme.water_accent);
                }
            }
        }
        BiomeId::CozyRiverbank | BiomeId::MapleVale | BiomeId::FrostpineValley => {
            // Irregular distant treeline silhouette (pine green for Riverbank, layered autumn foliage for Maple Vale,
            // snow-frosted evergreen ridge for Frostpine Valley!)
            for hx in (core_x + 2)..(core_x + core_w - 2) {
                let ridge = 2 + (((hx - core_x) * 7) / 13) % 3;
                let hc = if biome == BiomeId::MapleVale {
                    if is_night_or_eve {
                        if ((hx / 6) % 2) == 0 { palette::BARK_DARK } else { palette::CEDAR_BASE }
                    } else if ((hx / 7) % 3) == 0 {
                        palette::TERRACOTTA
                    } else if ((hx / 5) % 2) == 0 {
                        palette::CORAL_FISH
                    } else {
                        palette::OAK_WARM
                    }
                } else if biome == BiomeId::FrostpineValley {
                    if is_night_or_eve {
                        if ((hx / 5) % 2) == 0 { palette::DEEP_SLATE } else { palette::RIVER_DEEP }
                    } else if ((hx / 5) % 3) == 0 {
                        palette::PINE_BASE
                    } else {
                        palette::MOSS_SHADOW
                    }
                } else {
                    theme.hill_col
                };
                fb.fill_rect(hx, py + core_h - 7 - ridge, 1, ridge + 2, hc);
                if biome == BiomeId::FrostpineValley {
                    let cap = if is_night_or_eve { palette::RIVER_SHALLOW } else { palette::CREAM_PAPER };
                    fb.put_pixel(hx, py + core_h - 7 - ridge, cap);
                }
            }
            // Animated mini water strip along bottom of core
            let wy = py + core_h - 6;
            fb.fill_rect(core_x, wy, core_w, 5, theme.water_mid);
            fb.fill_rect(core_x, wy + 3, core_w, 2, theme.water_deep);
            fb.fill_rect(core_x, py + core_h - 1, core_w, 1, palette::INK_PLUM);

            let wave_shift = ((t * 4.0) as i32) % 8;
            for base_off in [20, 48, core_w - 46, core_w - 22] {
                let sx = core_x + base_off + (wave_shift / 2) - 2;
                if sx >= core_x + 8 && sx + 6 <= core_x + core_w - 8 {
                    fb.fill_rect(sx, wy + 1, 6, 1, theme.water_shimmer);
                }
            }
            for base_off in [32, 66] {
                let sx = core_x + base_off - (wave_shift / 3);
                if sx >= core_x + 8 && sx + 5 <= core_x + core_w - 8 {
                    fb.fill_rect(sx, wy + 3, 5, 1, theme.water_accent);
                }
            }
        }
    }

    // Twinkling stars at night OR drifting mini cloud at day
    if is_night_or_eve {
        let blink = ((t * 2.5) as usize) % 2;
        let stars = [
            (core_x + 24, py + 3, 0usize),
            (core_x + 38, py + 5, 1),
            (core_x + core_w - 38, py + 3, 1),
            (core_x + core_w - 26, py + 6, 0),
        ];
        for (sx, sy, ph) in stars {
            if sx > core_x + 6 && sx < core_x + core_w - 6 {
                let col = if ph == blink {
                    palette::HONEY_GLOW
                } else {
                    palette::CREAM_PAPER
                };
                fb.put_pixel(sx, sy, col);
            }
        }
    } else {
        let cloud_dx = ((t * 2.0) as i32) % 14;
        let cx = core_x + 24 + cloud_dx;
        if cx + 10 < core_x + core_w - 20 {
            fb.fill_rect(cx, py + 2, 10, 3, palette::CREAM_PAPER);
            fb.fill_rect(cx + 2, py + 1, 6, 1, palette::CREAM_PAPER);
        }
    }

    // Rain streaks if CozyRain — OR heavy swirling snowflakes in Frostpine Valley!
    if weather == WeatherKind::CozyRain {
        if biome == BiomeId::FrostpineValley {
            let snow_c = if is_night_or_eve {
                palette::WATER_FOAM
            } else {
                palette::CREAM_PAPER
            };
            let snow_s = if is_night_or_eve {
                palette::RIVER_SHALLOW
            } else {
                palette::WATER_FOAM
            };
            let fall = ((t * 16.0) as i32).max(0);
            for i in 0..14i32 {
                let rx = core_x + 8 + ((i * 11 + (fall / 2)) % (core_w - 16).max(8));
                let ry = py + ((fall + i * 5) % (core_h - 3).max(4));
                fb.put_pixel(rx, ry, if i % 2 == 0 { snow_c } else { snow_s });
                if i % 3 == 0 && rx + 1 < core_x + core_w - 4 && ry + 1 < py + core_h - 1 {
                    fb.put_pixel(rx + 1, ry, snow_c);
                    fb.put_pixel(rx, ry + 1, snow_s);
                }
            }
        } else {
            let rain_sheet = assets.get("fx_raindrop");
            let fall = ((t * 26.0) as i32) % (core_h.max(8));
            for rx_off in [22, 48, 76, core_w - 32] {
                let rx = core_x + rx_off;
                let ry = py + ((fall + rx_off) % (core_h - 6).max(4));
                if rx > core_x + 4 && rx + 4 < core_x + core_w - 4 {
                    fb.blit_sprite(rain_sheet, 0, rx, ry, None);
                }
            }
        }
    } else if weather == WeatherKind::Misty && biome == BiomeId::FrostpineValley {
        let fog_rgb = if is_night_or_eve {
            [0x72u8, 0xA6, 0xBA]
        } else {
            [0xE8u8, 0xF0, 0xF0]
        };
        for my in (py + core_h / 2)..(py + core_h - 1) {
            for mx in (core_x + 4)..(core_x + core_w - 4) {
                let wave = 0.36 + 0.12 * ((mx as f64 * 0.12 + t * 0.18).sin() as f32);
                fb.blend_opaque_pixel(mx, my, fog_rgb, wave);
            }
        }
    }

    // 4. Biome-specific organic overhanging edges bursting past LEFT, RIGHT, and BOTTOM!
    let pine_sheet = assets.get(theme.mini_pine_sprite);
    let bush_sheet = assets.get(theme.bush_sprite);
    let rock_sheet = assets.get(theme.rock_mini_sprite);
    let tuft_sheet = assets.get(theme.tuft_mini_sprite);

    let pine_f0 = ((t * 1.4 * wind) as usize) % pine_sheet.frames.max(1);
    let pine_f1 = (((t * 1.3 * wind) as usize) + 1) % pine_sheet.frames.max(1);
    let bush_f = ((t * 1.3 * wind) as usize) % bush_sheet.frames.max(1);
    let tuft_f = ((t * 1.8 * wind) as usize) % tuft_sheet.frames.max(1);

    match biome {
        BiomeId::CoralCove => {
            // Left overhanging tropical palm + sandstone reef + vibrant multi-color coral reef!
            fb.blit_sprite(pine_sheet, pine_f0, px, py, Some(tod));
            fb.blit_sprite(rock_sheet, 0, px + 8, py + core_h - 11, Some(tod));
            draw_notch_coral_fan(fb, px + 7, py + core_h + 1, 7, notch_tint([0xF0, 0x6E, 0x3A], tod), notch_tint([0xFF, 0xCA, 0x64], tod));
            draw_notch_coral_dome(fb, px + 18, py + core_h + 1, 5, notch_tint([0xDE, 0x4E, 0x84], tod), notch_tint([0xFF, 0x9C, 0xBC], tod));
            draw_notch_kelp_sprig(fb, px + 26, py + core_h + 2, 7, t, 0.0, tod);
            draw_notch_coral_fan(fb, px + 32, py + core_h + 2, 5, notch_tint([0x46, 0xC6, 0xE6], tod), notch_tint([0xB4, 0xF2, 0xFA], tod));
            draw_notch_starfish(fb, px + 23, py + core_h, notch_tint([0xF4, 0xB8, 0x48], tod));

            // Right overhanging tropical palm + vibrant coral cluster & kelp!
            fb.blit_sprite(pine_sheet, pine_f1, px + w - 16, py, Some(tod));
            fb.blit_sprite(rock_sheet, 0, px + w - 26, py + core_h - 11, Some(tod));
            draw_notch_coral_fan(fb, px + w - 12, py + core_h + 1, 7, notch_tint([0xEC, 0x5A, 0x8C], tod), notch_tint([0xFF, 0xB6, 0xCE], tod));
            draw_notch_coral_dome(fb, px + w - 24, py + core_h + 1, 5, notch_tint([0x96, 0x5C, 0xCC], tod), notch_tint([0xD4, 0xA8, 0xF8], tod));
            draw_notch_kelp_sprig(fb, px + w - 33, py + core_h + 2, 7, t, 1.4, tod);
            draw_notch_coral_fan(fb, px + w - 38, py + core_h + 2, 5, notch_tint([0xF2, 0x7A, 0x3C], tod), notch_tint([0xFF, 0xD2, 0x6E], tod));
            draw_notch_starfish(fb, px + w - 30, py + core_h, notch_tint([0xF0, 0x68, 0x7E], tod));
        }
        BiomeId::BambooMistGorge => {
            let vines_sheet = assets.get(theme.vines_sprite);
            let vines_f0 = ((t * 1.5 * wind) as usize) % vines_sheet.frames.max(1);
            let vines_f1 = (((t * 1.5 * wind) as usize) + 1) % vines_sheet.frames.max(1);

            // Left misty bamboo grove + wildflower undergrowth + mossy karst rock
            fb.blit_sprite(pine_sheet, pine_f0, px, py, Some(tod));
            fb.blit_sprite(pine_sheet, pine_f1, px + 8, py + 1, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f, px + 3, py + core_h - 9, Some(tod));
            fb.blit_sprite(rock_sheet, 0, px + 11, py + core_h - 10, Some(tod));
            fb.blit_sprite(tuft_sheet, 0, px + 22, py + core_h - 8, Some(tod));

            // Right misty bamboo grove + wildflower undergrowth + bamboo shoots
            fb.blit_sprite(pine_sheet, pine_f1, px + w - 16, py, Some(tod));
            fb.blit_sprite(pine_sheet, pine_f0, px + w - 24, py + 1, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f, px + w - 28, py + core_h - 9, Some(tod));
            fb.blit_sprite(tuft_sheet, 0, px + w - 34, py + core_h - 8, Some(tod));

            // Delicate hanging misty vines beneath the karst ledge
            fb.blit_sprite(vines_sheet, vines_f0, px + 24, py + core_h - 2, Some(tod));
            fb.blit_sprite(vines_sheet, vines_f1, px + w - 50, py + core_h - 2, Some(tod));
        }
        BiomeId::CozyRiverbank | BiomeId::MapleVale | BiomeId::FrostpineValley => {
            let reeds_sheet = assets.get(theme.reeds_sprite);
            let vines_sheet = assets.get(theme.vines_sprite);
            let reeds_f = ((t * 2.0 * wind) as usize) % reeds_sheet.frames.max(1);
            let vines_f0 = ((t * 1.5 * wind) as usize) % vines_sheet.frames.max(1);
            let vines_f1 = (((t * 1.5 * wind) as usize) + 1) % vines_sheet.frames.max(1);

            // Left overhanging grove
            fb.blit_sprite(pine_sheet, pine_f0, px, py, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f, px + 3, py + core_h - 11, Some(tod));
            fb.blit_sprite(reeds_sheet, reeds_f, px + 16, py + core_h - 19, Some(tod));
            fb.blit_sprite(rock_sheet, 0, px + 11, py + core_h - 10, Some(tod));

            // Right overhanging grove
            fb.blit_sprite(pine_sheet, pine_f1, px + w - 16, py, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f, px + w - 27, py + core_h - 11, Some(tod));
            fb.blit_sprite(tuft_sheet, tuft_f, px + w - 22, py + core_h - 10, Some(tod));

            if biome == BiomeId::MapleVale {
                // Drifting golden/crimson autumn leaves along Top Notch rim
                for (lx, ly, lc) in [
                    (px + 28, py + core_h - 1, palette::CORAL_FISH),
                    (px + w - 34, py + core_h - 2, palette::AMBER_GOLD),
                    (px + w / 2, py + core_h - 1, palette::TERRACOTTA),
                ] {
                    fb.put_pixel(lx, ly, lc);
                    fb.put_pixel(lx + 1, ly + 1, palette::AMBER_GOLD);
                }
            } else if biome == BiomeId::FrostpineValley {
                // Gentle snowy drift glints & falling flakes along Top Notch rim
                let snow_c = if is_night_or_eve { palette::WATER_FOAM } else { palette::CREAM_PAPER };
                let drop = ((t * 10.0) as i32) % (core_h.max(6));
                for (idx, ox_s) in [26, 52, w / 2, w - 44, w - 28].iter().enumerate() {
                    let sy = py + ((drop + (idx as i32) * 5) % (core_h - 2).max(2));
                    fb.put_pixel(px + ox_s, sy, snow_c);
                }
            } else {
                // Dangling vines & wildflowers gently hanging below the waterline
                fb.blit_sprite(vines_sheet, vines_f0, px + 22, py + core_h - 2, Some(tod));
                fb.blit_sprite(
                    vines_sheet,
                    vines_f1,
                    px + w - 48,
                    py + core_h - 2,
                    Some(tod),
                );
            }
        }
    }

    // 5. Priority Content Overlays: Catch Morph -> Bite Alert -> Idle Living Biome HUD
    if let Some(toast) = &state.dock.catch_toast {
        if !stealth && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
            render_top_catch_plaque(fb, assets, px, py, w, core_h, toast, t, &theme, tod, tuft_f);
            return;
        }
    }

    if is_biting && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
        let pulse = ((t * 6.0) as usize) % 2 == 0;
        let accent = if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        let plaque_x = px + 24;
        let plaque_w = (w - 48).max(60);
        let plaque_h = (core_h - 3).max(14);
        fb.fill_rect(plaque_x, py + 2, plaque_w, plaque_h, palette::DEEP_SLATE);
        fb.stroke_rect(plaque_x, py + 2, plaque_w, plaque_h, palette::INK_PLUM);
        fb.fill_rect(plaque_x + 1, py + 3, plaque_w - 2, 1, accent);
        let af = ((t * 6.0) as usize) % 2;
        fb.blit_sprite(assets.get("vfx_alert"), af, plaque_x + 4, py + 3, None);
        font::draw_text_clipped(
            fb,
            plaque_x + 16,
            py + 6,
            (plaque_w - 20).max(12),
            "BITE! CLICK!",
            palette::HONEY_GLOW,
        );
        hits.push(HitRect::new(px, py, w, h, UiAction::QuickHook));
        return;
    }

    // Idle Living Top Biome elements: Si Kodock peeking on left rock + biome lantern/bobber on right
    let frog_f = if ((t * 0.7) as usize) % 7 == 0 { 1 } else { 0 };
    fb.blit_sprite(
        assets.get("fx_frog"),
        frog_f,
        px + 12,
        py + core_h - 17,
        Some(tod),
    );

    if is_night_or_eve || weather == WeatherKind::CozyRain {
        let lantern_sheet = assets.get(theme.lantern_sprite);
        let lf = 1 + (((t * 3.0) as usize) % 2);
        let ly = (py + core_h - lantern_sheet.frame_height as i32).max(py);
        fb.blit_sprite(lantern_sheet, lf, px + w - 30, ly, None);
    } else {
        let bf = ((t * 3.0) as usize) % 2;
        fb.blit_sprite(
            assets.get(theme.bobber_sprite),
            bf,
            px + w - 34,
            py + core_h - 9,
            None,
        );
    }

    // Centered crisp outlined Pomodoro timer + status dot
    let clock = state.timer.display_clock();
    let status_col = status_dot_color(state);
    let clock_col = if is_night_or_eve {
        palette::HONEY_GLOW
    } else {
        palette::CREAM_PAPER
    };
    let tw = font::measure_text(&clock);
    let tx = px + (w - tw) / 2 - 4;
    let ty = py + 4;
    font::draw_text_outlined(fb, tx, ty, &clock, clock_col, palette::INK_PLUM);

    let dx = tx + tw + 4;
    fb.fill_rect(dx + 1, ty + 1, 4, 4, status_col);
    fb.stroke_rect(dx, ty, 6, 6, palette::INK_PLUM);

    // Subtle online room member pill when hanging out in a Cozy Room
    if state.mp.in_room() && !stealth {
        let count = state.mp.members.len().max(1);
        let badge = format!("P:{count}");
        font::draw_text_outlined(fb, dx + 8, ty, &badge, palette::SAGE_LEAF, palette::INK_PLUM);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_top_catch_plaque(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    px: i32,
    py: i32,
    w: i32,
    core_h: i32,
    toast: &NotchCatchToast,
    t: f64,
    theme: &BiomeNotchTheme,
    tod: TimeOfDay,
    tuft_f: usize,
) {
    let accent = rarity_accent(&toast.rarity);
    let plaque_x = px + 22;
    let plaque_w = (w - 44).max(80);
    let plaque_h = (core_h - 2).max(20);

    fb.fill_rect(plaque_x, py + 2, plaque_w, plaque_h, palette::DEEP_SLATE);
    fb.stroke_rect(plaque_x, py + 2, plaque_w, plaque_h, palette::INK_PLUM);
    fb.fill_rect(plaque_x + 1, py + 3, plaque_w - 2, 1, palette::OAK_WARM);

    let bounce = if ((t * 6.0) as usize) % 2 == 0 { 0 } else { -1 };
    fb.blit_sprite(
        assets.get(&toast.sprite_id),
        0,
        plaque_x + 3,
        py + 4 + bounce,
        None,
    );

    if toast.perfect_hook
        || toast.grade >= 3
        || toast.rarity == "Rare"
        || toast.rarity == "Mythic"
    {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(
            assets.get("vfx_sparkle"),
            spf,
            plaque_x + plaque_w - 15,
            py + 5,
            None,
        );
    }

    let text_max_w = (plaque_w - 36).max(24);
    font::draw_text_clipped(fb, plaque_x + 21, py + 4, text_max_w, &toast.title, accent);
    font::draw_text_clipped(
        fb,
        plaque_x + 21,
        py + 13,
        text_max_w,
        &toast.subtitle,
        palette::CREAM_PAPER,
    );

    let pct = (toast.timer / toast.duration.max(0.01)).clamp(0.0, 1.0);
    let bar_w = (((plaque_w - 8).max(0) as f64) * pct).round() as i32;
    if bar_w > 0 {
        fb.fill_rect(plaque_x + 4, py + plaque_h - 1, bar_w, 1, accent);
    }

    // Foreground tufts peeking playfully over the bottom plaque corners!
    let tuft_sheet = assets.get(theme.tuft_mini_sprite);
    fb.blit_sprite(tuft_sheet, tuft_f, px + 8, py + core_h - 9, Some(tod));
    fb.blit_sprite(
        tuft_sheet,
        tuft_f,
        px + w - 24,
        py + core_h - 9,
        Some(tod),
    );
}

// =============================================================================
// 2. LEFT / RIGHT EDGE — SLIM LIVING BOOKMARK TAB (18x60, -20% THINNER!)
// =============================================================================

#[allow(clippy::too_many_arguments)]
fn render_slim_side_tab_or_activity(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    edge: DockEdge,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    hits: &mut Vec<HitRect>,
) {
    let t = state.anim_time;
    let tod = state.current_time_of_day();
    let biome = state.active_biome();
    let theme = BiomeNotchTheme::for_biome(biome, tod);
    let stealth = state.meeting_stealth_active;
    let is_biting = state.fishing.is_biting() && !stealth;
    let is_night = matches!(tod, TimeOfDay::Evening | TimeOfDay::Night);

    // Priority 1: Live Catch Toast morph pill
    if let Some(toast) = &state.dock.catch_toast {
        if !stealth && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
            render_side_catch_pill(fb, assets, edge, biome, px, py, w, h, toast, t);
            return;
        }
    }

    // Priority 2: Active Bite (`!`) morph pill — clickable Quick-Hook!
    if is_biting && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
        let pulse = ((t * 6.0) as usize) % 2 == 0;
        let accent = if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        draw_side_pill_shell(fb, edge, px, py, w, h, biome, is_night, Some(accent));
        let af = ((t * 6.0) as usize) % 2;
        let iy = py + ((h - 12) / 2).max(1);
        fb.blit_sprite(assets.get("vfx_alert"), af, px + 6, iy, None);
        let ty = py + ((h - font::GLYPH_H) / 2).max(2);
        font::draw_text_clipped(
            fb,
            px + 20,
            ty,
            (w - 24).max(8),
            "BITE! CLICK!",
            palette::HONEY_GLOW,
        );
        hits.push(HitRect::new(px, py, w, h, UiAction::QuickHook));
        return;
    }

    // Priority 3: Slim 18x60 Living Bookmark Tab (biome-themed!)
    let accent = if state.is_frenzy_active() && !stealth {
        let pulse = ((t * 4.0) as usize) % 2 == 0;
        Some(if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        })
    } else {
        None
    };

    draw_side_pill_shell(fb, edge, px, py, w, h, biome, is_night, accent);

    // Biome-themed inner panel & clock band
    let (inner_col, clock_band) = match biome {
        BiomeId::CoralCove => {
            if is_night {
                (palette::RIVER_DEEP, palette::INK_PLUM)
            } else {
                (palette::RIVER_MID, palette::RIVER_DEEP)
            }
        }
        BiomeId::BambooMistGorge => {
            if is_night {
                (palette::DEEP_SLATE, palette::INK_PLUM)
            } else {
                (palette::MOSS_SHADOW, palette::DEEP_SLATE)
            }
        }
        BiomeId::CozyRiverbank => {
            if is_night {
                (palette::RIVER_DEEP, palette::DEEP_SLATE)
            } else {
                (palette::CEDAR_BASE, palette::BARK_DARK)
            }
        }
        BiomeId::MapleVale => {
            if is_night {
                (palette::DEEP_SLATE, palette::INK_PLUM)
            } else {
                (palette::TERRACOTTA, palette::BARK_DARK)
            }
        }
        BiomeId::FrostpineValley => {
            if is_night {
                (palette::RIVER_DEEP, palette::INK_PLUM)
            } else {
                (palette::DENIM_COZY, palette::RIVER_DEEP)
            }
        }
    };
    fb.fill_rect(px + 3, py + 4, (w - 6).max(1), (h - 8).max(1), inner_col);
    fb.fill_rect(px + 2, py + 20, (w - 4).max(1), 21, clock_band);

    // Top living prop: Biome perch + Si Kodock perched facing inward!
    let fx = px + ((w - 16) / 2).max(1);
    match biome {
        BiomeId::CoralCove => {
            // Colorful mini coral reef perch beneath Si Kodock
            draw_notch_coral_dome(
                fb,
                px + w / 2,
                py + 19,
                5,
                notch_tint([0xEC, 0x5A, 0x8C], tod),
                notch_tint([0xFF, 0xB8, 0xCE], tod),
            );
            draw_notch_coral_fan(
                fb,
                px + 4,
                py + 19,
                4,
                notch_tint([0xF2, 0x7A, 0x3C], tod),
                notch_tint([0xFF, 0xD2, 0x6E], tod),
            );
            draw_notch_coral_fan(
                fb,
                px + w - 5,
                py + 19,
                4,
                notch_tint([0x46, 0xC6, 0xE6], tod),
                notch_tint([0xB4, 0xF2, 0xFA], tod),
            );
        }
        BiomeId::BambooMistGorge => {
            fb.blit_sprite(assets.get(theme.rock_mini_sprite), 0, fx, py + 11, Some(tod));
            fb.blit_sprite(assets.get("scenery_bamboo_shoot"), 0, fx + 3, py + 10, Some(tod));
        }
        BiomeId::CozyRiverbank | BiomeId::MapleVale | BiomeId::FrostpineValley => {
            fb.blit_sprite(assets.get(theme.rock_mini_sprite), 0, fx, py + 11, Some(tod));
            if biome == BiomeId::FrostpineValley {
                fb.fill_rect(fx + 2, py + 12, 12, 2, if is_night { palette::WATER_FOAM } else { palette::CREAM_PAPER });
            }
        }
    }
    let frog_f = if ((t * 0.7) as usize) % 8 == 0 { 1 } else { 0 };
    // fx_frog faces right by default -> flip on Right edge so it faces inward toward center screen
    fb.blit_sprite_flipped(
        assets.get("fx_frog"),
        frog_f,
        fx,
        py + 2,
        Some(tod),
        edge == DockEdge::Right,
    );

    // Middle: Slim stacked MM / SS clock
    let clock = state.timer.display_clock();
    let mut parts = clock.split(':');
    let mm = parts.next().unwrap_or("25");
    let ss = parts.next().unwrap_or("00");
    let mm_x = px + ((w - font::measure_text(mm)) / 2).max(2);
    let ss_x = px + ((w - font::measure_text(ss)) / 2).max(2);
    font::draw_text(fb, mm_x, py + 22, mm, palette::CREAM_PAPER);
    fb.put_pixel(px + w / 2 - 2, py + 30, palette::PARCHMENT_MID);
    fb.put_pixel(px + w / 2 + 1, py + 30, palette::PARCHMENT_MID);
    font::draw_text(fb, ss_x, py + 32, ss, palette::HONEY_GLOW);

    // Bottom living prop: Biome lantern (glows warmly at Evening/Night!) + accent + status bar
    let lantern_sheet = assets.get(theme.lantern_sprite);
    let lantern_f = if is_night {
        1 + (((t * 3.0) as usize) % 2)
    } else {
        0
    };
    let ly = (py + h - 4 - lantern_sheet.frame_height as i32).max(py + 37);
    fb.blit_sprite(lantern_sheet, lantern_f, fx, ly, None);
    if biome == BiomeId::CoralCove {
        draw_notch_starfish(fb, px + w / 2 - 5, py + h - 8, notch_tint([0xF4, 0xB8, 0x48], tod));
    }
    fb.fill_rect(px + (w / 2) - 2, py + h - 5, 4, 2, status_dot_color(state));
}

#[allow(clippy::too_many_arguments)]
fn draw_side_pill_shell(
    fb: &mut Framebuffer,
    edge: DockEdge,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    biome: BiomeId,
    is_night: bool,
    accent: Option<[u8; 4]>,
) {
    if w < 6 || h < 6 {
        return;
    }
    let (body, default_trim) = match biome {
        BiomeId::CoralCove => {
            if is_night {
                (palette::INK_PLUM, palette::RIVER_SHALLOW)
            } else {
                (palette::RIVER_DEEP, palette::CORAL_FISH)
            }
        }
        BiomeId::BambooMistGorge => {
            if is_night {
                (palette::DEEP_SLATE, palette::SAGE_LEAF)
            } else {
                (palette::DEEP_SLATE, palette::SAGE_LEAF)
            }
        }
        BiomeId::CozyRiverbank => {
            if is_night {
                (palette::DEEP_SLATE, palette::AMBER_GOLD)
            } else {
                (palette::BARK_DARK, palette::OAK_WARM)
            }
        }
        BiomeId::MapleVale => {
            if is_night {
                (palette::DEEP_SLATE, palette::CORAL_FISH)
            } else {
                (palette::BARK_DARK, palette::AMBER_GOLD)
            }
        }
        BiomeId::FrostpineValley => {
            if is_night {
                (palette::INK_PLUM, palette::WATER_FOAM)
            } else {
                (palette::RIVER_DEEP, palette::CREAM_PAPER)
            }
        }
    };
    let trim = accent.unwrap_or(default_trim);

    fb.fill_rect(px, py, w, h, body);
    fb.stroke_rect(px, py, w, h, palette::INK_PLUM);

    match edge {
        DockEdge::Right => {
            fb.fill_rect(px + w - 1, py + 1, 1, h - 2, body);
            fb.fill_rect(px + 1, py + 3, 1, (h - 6).max(0), trim);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (0, h - 1), (1, h - 1), (0, h - 2)] {
                clear_px(fb, px + dx, py + dy);
            }
            fb.put_pixel(px + 1, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + 1, py + h - 2, palette::INK_PLUM);
        }
        DockEdge::Left => {
            fb.fill_rect(px, py + 1, 1, h - 2, body);
            fb.fill_rect(px + w - 2, py + 3, 1, (h - 6).max(0), trim);
            for (dx, dy) in [
                (w - 1, 0),
                (w - 2, 0),
                (w - 1, 1),
                (w - 1, h - 1),
                (w - 2, h - 1),
                (w - 1, h - 2),
            ] {
                clear_px(fb, px + dx, py + dy);
            }
            fb.put_pixel(px + w - 2, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + w - 2, py + h - 2, palette::INK_PLUM);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn render_side_catch_pill(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    edge: DockEdge,
    biome: BiomeId,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    toast: &NotchCatchToast,
    t: f64,
) {
    let accent = rarity_accent(&toast.rarity);
    draw_side_pill_shell(fb, edge, px, py, w, h, biome, true, Some(accent));

    let bounce = if ((t * 6.0) as usize) % 2 == 0 { 0 } else { -1 };
    let iy = py + ((h - 16) / 2 + bounce).max(1);
    fb.blit_sprite(assets.get(&toast.sprite_id), 0, px + 5, iy, None);

    if toast.perfect_hook
        || toast.grade >= 3
        || toast.rarity == "Rare"
        || toast.rarity == "Mythic"
    {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(
            assets.get("vfx_sparkle"),
            spf,
            px + w - 18,
            py + ((h - 12) / 2).max(1),
            None,
        );
    }

    let text_max_w = (w - 30).max(16);
    font::draw_text_clipped(fb, px + 24, py + 4, text_max_w, &toast.title, accent);
    font::draw_text_clipped(
        fb,
        px + 24,
        py + 13,
        text_max_w,
        &toast.subtitle,
        palette::CREAM_PAPER,
    );
    let pct = (toast.timer / toast.duration.max(0.01)).clamp(0.0, 1.0);
    let bar_w = (((w - 10).max(0) as f64) * pct).round() as i32;
    if bar_w > 0 {
        fb.fill_rect(px + 5, py + h - 3, bar_w, 1, accent);
    }
}

// =============================================================================
// 3. BOTTOM EDGE — FULL-TASKBAR TRANSPARENT LUSH PROMENADE
// 100% transparent click-through sky (alpha=0).
// - Autonomous Si Kodock hopping full-width across the taskbar (clickable anywhere!)
// - Biome-specific Mini-Dock Grove anchored at dock_ratio with real Angler & Rod
// - Scattered biome clusters (Riverbank reeds, Bamboo wildflowers, Coral reefs!)
// =============================================================================

fn render_bottom_taskbar_promenade(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    hits: &mut Vec<HitRect>,
) {
    let pw = fb.width as i32;
    let ph = fb.height as i32;
    let t = state.anim_time;
    let tod = state.current_time_of_day();
    let weather = state.effective_weather();
    let biome = state.active_biome();
    let theme = BiomeNotchTheme::for_biome(biome, tod);
    let stealth = state.meeting_stealth_active;
    let is_biting = state.fishing.is_biting() && !stealth;
    let is_night_or_eve = matches!(tod, TimeOfDay::Evening | TimeOfDay::Night);
    let wind = if weather == WeatherKind::Breezy {
        1.7
    } else {
        1.0
    };

    let tree_cozy = assets.get(theme.tree_cozy_sprite);
    let tree_pine = assets.get(theme.tree_pine_sprite);
    let bush_sheet = assets.get(theme.bush_sprite);
    let reeds_sheet = assets.get(theme.reeds_sprite);
    let rock_large = assets.get(theme.rock_large_sprite);
    let rock_mini = assets.get(theme.rock_mini_sprite);
    let tuft_mini = assets.get(theme.tuft_mini_sprite);

    let pine_f = ((t * 1.25 * wind) as usize) % tree_pine.frames.max(1);
    let cozy_f = ((t * 1.35 * wind) as usize) % tree_cozy.frames.max(1);
    let bush_f0 = ((t * 1.3 * wind) as usize) % bush_sheet.frames.max(1);
    let bush_f1 = (((t * 1.2 * wind) as usize) + 1) % bush_sheet.frames.max(1);
    let reeds_f0 = ((t * 2.0 * wind) as usize) % reeds_sheet.frames.max(1);
    let reeds_f1 = (((t * 1.9 * wind) as usize) + 1) % reeds_sheet.frames.max(1);
    let tuft_f = ((t * 1.8 * wind) as usize) % tuft_mini.frames.max(1);

    let dock_ratio = state.save.settings.dock_ratio();
    let deck_x = bottom_deck_anchor_x(fb.width, dock_ratio);
    let deck_y = ph - 16;

    // 1. Scattered biome micro-clusters along the taskbar (skip any overlapping the dock grove!)
    let dock_clear_l = deck_x - 36;
    let dock_clear_r = deck_x + 124;

    let candidate_clusters: [(i32, bool); 4] = [
        (10, true),
        ((pw as f32 * 0.36).round() as i32, false),
        ((pw as f32 * 0.64).round() as i32, true),
        (pw - 52, false),
    ];
    for (idx, (cx, variant_a)) in candidate_clusters.into_iter().enumerate() {
        if cx < 4 || cx + 40 > pw {
            continue;
        }
        if cx + 40 > dock_clear_l && cx < dock_clear_r {
            continue;
        }
        match biome {
            BiomeId::CoralCove => {
                if variant_a {
                    draw_notch_coral_cluster_a(fb, assets, cx, ph, t, tod);
                } else {
                    draw_notch_coral_cluster_b(fb, assets, cx, ph, t, tod);
                }
            }
            BiomeId::BambooMistGorge => {
                let bf = if idx % 2 == 0 { reeds_f0 } else { reeds_f1 };
                if variant_a {
                    fb.blit_sprite(reeds_sheet, bf, cx, ph - 22, Some(tod));
                    fb.blit_sprite(bush_sheet, bush_f0, cx + 8, ph - 12, Some(tod));
                    fb.blit_sprite(tuft_mini, 0, cx + 22, ph - 10, Some(tod));
                } else {
                    fb.blit_sprite(reeds_sheet, bf, cx + 2, ph - 22, Some(tod));
                    fb.blit_sprite(rock_large, 0, cx + 14, ph - 14, Some(tod));
                    fb.blit_sprite(bush_sheet, bush_f1, cx + 18, ph - 12, Some(tod));
                }
            }
            BiomeId::CozyRiverbank | BiomeId::MapleVale | BiomeId::FrostpineValley => {
                let rf = if idx % 2 == 0 { reeds_f0 } else { reeds_f1 };
                if variant_a {
                    if matches!(biome, BiomeId::MapleVale | BiomeId::FrostpineValley) {
                        fb.blit_sprite(assets.get(theme.mini_pine_sprite), bush_f0, cx, ph - 22, Some(tod));
                    } else {
                        fb.blit_sprite(reeds_sheet, rf, cx, ph - 22, Some(tod));
                    }
                    fb.blit_sprite(bush_sheet, bush_f0, cx + 6, ph - 14, Some(tod));
                    fb.blit_sprite(rock_mini, 0, cx + 20, ph - 11, Some(tod));
                } else {
                    fb.blit_sprite(reeds_sheet, rf, cx, ph - 21, Some(tod));
                    fb.blit_sprite(tuft_mini, tuft_f, cx + 10, ph - 11, Some(tod));
                    fb.blit_sprite(rock_large, 0, cx + 18, ph - 14, Some(tod));
                }
            }
        }
    }

    // 2. Biome-specific Overgrown Mini-Dock Grove anchored at `deck_x`
    // 2a. Back swaying trees / palms / bamboo / corals behind the pier/cliff
    match biome {
        BiomeId::CoralCove => {
            // Leaning coconut palm arching gracefully behind the sandstone cliff + mini palm on right!
            fb.blit_sprite(tree_cozy, cozy_f, deck_x + 14, ph - 44, Some(tod));
            fb.blit_sprite(tree_pine, pine_f, deck_x + 54, ph - 25, Some(tod));
            draw_notch_kelp_sprig(fb, deck_x - 3, ph - 2, 13, t, 0.3, tod);
            draw_notch_coral_fan(
                fb,
                deck_x - 7,
                ph - 1,
                9,
                notch_tint([0xF0, 0x6E, 0x3A], tod),
                notch_tint([0xFF, 0xCA, 0x64], tod),
            );
            draw_notch_kelp_sprig(fb, deck_x + 56, ph - 2, 14, t, 1.7, tod);
        }
        BiomeId::BambooMistGorge => {
            // Dense misty bamboo grove behind stone-and-bamboo mini pier
            fb.blit_sprite(tree_pine, pine_f, deck_x + 44, ph - 40, Some(tod));
            fb.blit_sprite(tree_cozy, cozy_f, deck_x + 26, ph - 44, Some(tod));
            fb.blit_sprite(reeds_sheet, reeds_f0, deck_x - 5, ph - 22, Some(tod));
            fb.blit_sprite(reeds_sheet, reeds_f1, deck_x + 52, ph - 22, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f1, deck_x + 42, ph - 13, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f0, deck_x - 2, ph - 13, Some(tod));
        }
        BiomeId::CozyRiverbank => {
            fb.blit_sprite(tree_pine, pine_f, deck_x + 42, ph - 43, Some(tod));
            fb.blit_sprite(tree_cozy, cozy_f, deck_x + 22, ph - 39, Some(tod));
            fb.blit_sprite(reeds_sheet, reeds_f0, deck_x - 4, ph - 23, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f1, deck_x + 46, ph - 16, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f0, deck_x + 2, ph - 17, Some(tod));
        }
        BiomeId::MapleVale | BiomeId::FrostpineValley => {
            // Swaying mini maples / snow-frosted spruces framing the timber dock!
            fb.blit_sprite(tree_pine, pine_f, deck_x + 45, ph - 32, Some(tod));
            fb.blit_sprite(tree_cozy, cozy_f, deck_x + 28, ph - 33, Some(tod));
            fb.blit_sprite(tree_cozy, cozy_f, deck_x + 12, ph - 31, Some(tod));
            fb.blit_sprite(reeds_sheet, reeds_f0, deck_x - 4, ph - 23, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f1, deck_x + 46, ph - 16, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f0, deck_x + 2, ph - 16, Some(tod));
        }
    }

    // 2b. Compact Biome Pier / Sandstone Cliff + Biome Lantern on right post
    fb.blit_sprite(
        assets.get(theme.mini_dock_sprite),
        0,
        deck_x,
        deck_y,
        Some(tod),
    );
    let lantern_sheet = assets.get(theme.lantern_sprite);
    let lantern_f = if is_night_or_eve || weather == WeatherKind::CozyRain {
        1 + (((t * 3.0) as usize) % 2)
    } else {
        0
    };
    let lantern_x = if biome == BiomeId::CoralCove {
        deck_x + 43
    } else {
        deck_x + 41
    };
    let lantern_y = (deck_y + 3 - lantern_sheet.frame_height as i32).max(0);
    fb.blit_sprite(lantern_sheet, lantern_f, lantern_x, lantern_y, None);

    // Phase 4C: Equipped Dock Decor resting on left edge of mini pier!
    scene::draw_equipped_dock_decor(
        fb,
        assets,
        &state.save.equipped_decor,
        deck_x + 1,
        deck_y - 12,
        t,
        wind,
        tod,
    );

    // 2c. Live Angler + Equipped Rod Lv.1..5 seated on the Mini Pier / Sandstone Cliff!
    let (char_id, char_fps, rod_state_base, rod_behind, rod_tip_local) = match &state.fishing.phase
    {
        FishingPhase::BreakCoffee => ("char_angler_break", 3.0, 16usize, true, None),
        FishingPhase::Casting => {
            let f = ((state.fishing.phase_elapsed * 8.0) as usize).min(3);
            let tip = match f {
                0 => (28, 4),
                1 => (7, 2),
                2 => (1, 17),
                _ => (1, 11),
            };
            ("char_angler_cast", 8.0, 4usize, false, Some(tip))
        }
        FishingPhase::Waiting => {
            let f = ((t * 4.0) as usize) % 4;
            let dy = [0, -1, 0, 1][f];
            ("char_angler_idle", 4.0, 0usize, false, Some((1, 11 + dy)))
        }
        FishingPhase::Reeling => {
            let f = ((t * 8.0) as usize) % 4;
            let tips = [(1, 16), (2, 17), (1, 15), (2, 18)];
            ("char_angler_reel", 8.0, 8usize, false, Some(tips[f]))
        }
        FishingPhase::Caught { .. } => ("char_angler_catch", 6.0, 12usize, false, None),
    };
    let char_sheet = assets.get(char_id);
    let char_frame = match &state.fishing.phase {
        FishingPhase::Casting => ((state.fishing.phase_elapsed * char_fps) as usize).min(3),
        _ => ((t * char_fps) as usize) % char_sheet.frames.max(1),
    };
    let ax = deck_x + 12;
    let ay = deck_y - 21;
    let rod_sprite_id = &state.cfg.rod_for_level(state.save.rod_level).sprite_id;
    let rod_sheet = assets.get(rod_sprite_id);
    let rod_frame = rod_state_base + (char_frame % 4);

    if rod_behind {
        fb.blit_sprite(rod_sheet, rod_frame, ax, ay, Some(tod));
    }
    let appearance = state.angler_appearance();
    crate::renderer::wardrobe::render_angler_paperdoll(
        fb,
        assets,
        &appearance,
        &state.fishing.phase,
        char_frame,
        ax,
        ay,
        1,
        Some(tod),
    );
    if !rod_behind {
        fb.blit_sprite(rod_sheet, rod_frame, ax, ay, Some(tod));
    }

    // 2d. Foreground biome accents hugging the pier pilings / cliff base!
    match biome {
        BiomeId::CoralCove => {
            // Vibrant multi-color coral reef border hugging the sandstone cliff base!
            draw_notch_coral_dome(
                fb,
                deck_x + 3,
                ph - 1,
                5,
                notch_tint([0xDE, 0x4E, 0x84], tod),
                notch_tint([0xFF, 0x9E, 0xBE], tod),
            );
            draw_notch_coral_fan(
                fb,
                deck_x + 11,
                ph - 1,
                6,
                notch_tint([0x46, 0xC6, 0xE6], tod),
                notch_tint([0xB4, 0xF2, 0xFA], tod),
            );
            draw_notch_table_coral(
                fb,
                deck_x + 48,
                ph - 3,
                11,
                notch_tint([0xF2, 0x7A, 0x3C], tod),
                notch_tint([0xFF, 0xD2, 0x6E], tod),
            );
            draw_notch_coral_fan(
                fb,
                deck_x + 61,
                ph - 1,
                9,
                notch_tint([0xEC, 0x5A, 0x8C], tod),
                notch_tint([0xFF, 0xB8, 0xD0], tod),
            );
            draw_notch_coral_dome(
                fb,
                deck_x + 68,
                ph - 1,
                5,
                notch_tint([0x96, 0x5C, 0xCC], tod),
                notch_tint([0xD4, 0xA8, 0xF8], tod),
            );
            draw_notch_starfish(fb, deck_x + 28, ph - 3, notch_tint([0xF4, 0xB8, 0x48], tod));
            draw_notch_starfish(fb, deck_x + 53, ph - 3, notch_tint([0xF0, 0x68, 0x7E], tod));
        }
        BiomeId::BambooMistGorge => {
            fb.blit_sprite(rock_large, 0, deck_x + 54, ph - 14, Some(tod));
            fb.blit_sprite(bush_sheet, bush_f0, deck_x + 42, ph - 11, Some(tod));
            fb.blit_sprite(tuft_mini, 0, deck_x - 8, ph - 10, Some(tod));
            fb.blit_sprite(rock_mini, 0, deck_x + 2, ph - 10, Some(tod));
        }
        BiomeId::CozyRiverbank | BiomeId::MapleVale | BiomeId::FrostpineValley => {
            fb.blit_sprite(rock_large, 0, deck_x + 54, ph - 14, Some(tod));
            fb.blit_sprite(tuft_mini, tuft_f, deck_x + 46, ph - 10, Some(tod));
            fb.blit_sprite(tuft_mini, tuft_f, deck_x - 10, ph - 10, Some(tod));
            fb.blit_sprite(rock_mini, 0, deck_x + 2, ph - 10, Some(tod));
        }
    }

    // 2e. Fishing Line -> Bobber dipping into a cozy water shimmer / reef tidepool patch on taskbar rim!
    let bobber_x = deck_x - 18;
    let bobber_y = ph - 9 + if is_biting { ((t * 10.0) as i32) % 2 } else { 0 };
    if let Some((tip_dx, tip_dy)) = rod_tip_local {
        fb.draw_line(
            ax + tip_dx,
            ay + tip_dy,
            bobber_x + 4,
            bobber_y + 3,
            palette::CREAM_PAPER,
        );
        if biome == BiomeId::CoralCove {
            // Crystal-clear turquoise reef tidepool beneath the bobber with tiny coral & fish!
            let (w_top, w_mid, w_deep, sand_c) = coral_lagoon_colors(tod);
            fb.fill_rect(deck_x - 26, ph - 4, 22, 1, w_top);
            fb.fill_rect(deck_x - 27, ph - 3, 24, 2, w_mid);
            fb.fill_rect(deck_x - 25, ph - 1, 20, 1, w_deep);
            fb.fill_rect(deck_x - 21, ph - 1, 10, 1, sand_c);
            fb.fill_rect(deck_x - 22, ph - 4, 12, 1, theme.water_shimmer);
            // Tiny clownfish darting inside the tidepool rim!
            let fx = deck_x - 23 + (((t * 4.0).sin() * 4.0).round() as i32);
            draw_tiny_notch_fish(fb, fx, ph - 3, notch_tint([0xF0, 0x7A, 0x3A], tod), true);
            draw_notch_coral_fan(
                fb,
                deck_x - 27,
                ph - 1,
                5,
                notch_tint([0xEC, 0x5A, 0x8C], tod),
                notch_tint([0xFF, 0xB8, 0xD0], tod),
            );
        } else {
            // Subtle water ripple patch right under the bobber
            fb.fill_rect(deck_x - 22, ph - 2, 16, 2, theme.water_mid);
            fb.fill_rect(deck_x - 19, ph - 2, 10, 1, theme.water_shimmer);
        }
        let bf = if is_biting {
            1
        } else {
            ((t * 3.0) as usize) % 2
        };
        scene::draw_equipped_bobber(
            fb,
            assets,
            &state.save.equipped_bobber,
            bf,
            bobber_x,
            bobber_y,
            tod,
        );
    }

    // Active Bite `!` alert above bobber -> clickable Quick-Hook!
    if is_biting {
        let af = ((t * 6.0) as usize) % 2;
        fb.blit_sprite(assets.get("vfx_alert"), af, bobber_x, ph - 22, None);
        hits.push(HitRect::new(
            bobber_x - 6,
            ph - 26,
            24,
            26,
            UiAction::QuickHook,
        ));
    }

    // Subtle celebratory floating catch badge beside the Angler when a fish is caught!
    if let Some(toast) = &state.dock.catch_toast {
        if !stealth {
            let accent = rarity_accent(&toast.rarity);
            let badge_w = 104;
            let badge_h = 20;
            let bx = (deck_x - badge_w - 6).max(4);
            let by = (ph - badge_h - 14).max(2);
            fb.fill_rect(bx, by, badge_w, badge_h, palette::DEEP_SLATE);
            fb.stroke_rect(bx, by, badge_w, badge_h, palette::INK_PLUM);
            fb.fill_rect(bx + 1, by + 1, badge_w - 2, 1, accent);
            let bounce = if ((t * 6.0) as usize) % 2 == 0 { 0 } else { -1 };
            fb.blit_sprite(
                assets.get(&toast.sprite_id),
                0,
                bx + 3,
                by + 2 + bounce,
                None,
            );
            font::draw_text_clipped(fb, bx + 21, by + 3, badge_w - 24, &toast.title, accent);
            font::draw_text_clipped(
                fb,
                bx + 21,
                by + 11,
                badge_w - 24,
                &toast.subtitle,
                palette::CREAM_PAPER,
            );
        }
    }

    // 2f. Outlined Pomodoro timer + status dot neatly beside the lush dock grove!
    let clock = state.timer.display_clock();
    let clock_col = if is_night_or_eve {
        palette::HONEY_GLOW
    } else {
        palette::CREAM_PAPER
    };
    let timer_x = (deck_x + 76).min(pw - 42);
    let timer_y = ph - 11;
    font::draw_text_outlined(fb, timer_x, timer_y, &clock, clock_col, palette::INK_PLUM);
    let dot_x = timer_x + font::measure_text(&clock) + 4;
    if dot_x + 6 <= pw {
        fb.fill_rect(dot_x + 1, timer_y + 1, 4, 4, status_dot_color(state));
        fb.stroke_rect(dot_x, timer_y, 6, 6, palette::INK_PLUM);
    }

    // 3. Autonomous Si Kodock freely hopping full-width along the taskbar (drawn on top + clickable!)
    if !stealth {
        // 3a. Optional shimmering treasure discovered by Si Kodock (clickable pickup!)
        if let Some(find) = &state.dock.taskbar_frog.active_find {
            let bob = if ((t * 2.6) as i32) % 2 == 0 { 0 } else { 1 };
            let tx = find.x.clamp(10, pw - 20);
            let ty = (ph - 16 - bob).max(2);
            fb.blit_sprite(assets.get(find.sprite_id), 0, tx, ty, None);
            if ((t * 5.0) as usize) % 2 == 0 {
                let spf = ((t * 8.0) as usize) % 4;
                fb.blit_sprite(
                    assets.get("vfx_sparkle"),
                    spf,
                    (tx + 5).min(pw - 12),
                    (ty - 5).max(0),
                    None,
                );
            }
            hits.push(HitRect::new(
                (tx - 2).max(0),
                (ty - 2).max(0),
                20,
                20,
                UiAction::CollectFrogFind,
            ));
        }

        let (fx, mut fy, ff, fflip) = state.dock.taskbar_frog.render_pose(ph);
        let vibing = state.is_music_actively_playing()
            && state.save.settings.diorama_music_notes
            && !state.dock.taskbar_frog.is_sleeping()
            && ff <= 1;
        if vibing {
            let bpm = state.active_music_bpm().max(60) as f64;
            let beat = (t * (bpm / 60.0) * std::f64::consts::TAU).sin();
            if beat > 0.35 {
                fy += 1;
            }
        }
        fb.blit_sprite_flipped(assets.get("fx_frog"), ff, fx, fy, Some(tod), fflip);
        if vibing {
            // Subtle floating golden pixel note drifting above Si Kodock on the taskbar!
            let cyc = (t * 0.65) % 1.0;
            let nx = fx + 12 + ((cyc * std::f64::consts::TAU).sin() * 2.0).round() as i32;
            let ny = (fy - 5 - (cyc * 8.0).round() as i32).max(1);
            fb.fill_rect(nx + 1, ny, 3, 2, palette::INK_PLUM);
            fb.fill_rect(nx, ny + 2, 3, 2, palette::INK_PLUM);
            fb.put_pixel(nx + 2, ny, palette::AMBER_GOLD);
            fb.put_pixel(nx + 2, ny + 1, palette::AMBER_GOLD);
            fb.put_pixel(nx + 1, ny + 2, palette::HONEY_GLOW);
        }

        // 3b. Cozy floating 'z Z' animation while napping peacefully at Night!
        if state.dock.taskbar_frog.is_sleeping() {
            let zp = ((t * 1.6) % 1.0) as f32;
            let z1x = fx + 11;
            let z1y = (fy - 3 - (zp * 5.0).round() as i32).max(1);
            let z2x = fx + 16;
            let z2y = (fy - 8 - (((zp + 0.5) % 1.0) * 5.0).round() as i32).max(1);
            font::draw_text_outlined(fb, z1x, z1y, "z", palette::WATER_FOAM, palette::INK_PLUM);
            font::draw_text_outlined(fb, z2x, z2y, "Z", palette::HONEY_GLOW, palette::INK_PLUM);
        }

        if state.dock.taskbar_frog.sparkle_timer > 0.0 {
            let spf = ((t * 10.0) as usize) % 4;
            fb.blit_sprite(assets.get("vfx_sparkle"), spf, fx + 8, (fy - 6).max(0), None);
        }
        hits.push(HitRect::new(
            (fx - 3).max(0),
            (fy - 3).max(0),
            22,
            22,
            UiAction::ClickFrog,
        ));
    }
}

// =============================================================================
// Shared Helpers (Bay frames, Drag preview banner, Status colors, Alpha utils)
// =============================================================================

fn status_dot_color(state: &GameState) -> [u8; 4] {
    if state.meeting_stealth_active {
        palette::MUTED_STONE
    } else if !state.timer.running {
        palette::PARCHMENT_MID
    } else if state.timer.is_on_break() {
        palette::AMBER_GOLD
    } else {
        palette::SAGE_LEAF
    }
}

fn rarity_accent(rarity: &str) -> [u8; 4] {
    match rarity {
        "Mythic" | "Rare" => palette::HONEY_GLOW,
        "Uncommon" => palette::SPROUT_TIP,
        "Bonus" => palette::WATER_FOAM,
        _ => palette::AMBER_GOLD,
    }
}

fn sky_backdrop_for_time(tod: TimeOfDay) -> [u8; 4] {
    match tod {
        TimeOfDay::Morning | TimeOfDay::Day => palette::RIVER_SHALLOW,
        TimeOfDay::Evening => palette::DENIM_COZY,
        TimeOfDay::Night => palette::RIVER_DEEP,
    }
}

/// Clear a rectangular region of the framebuffer to hard transparent (`alpha = 0`).
fn clear_rect(fb: &mut Framebuffer, rx: i32, ry: i32, rw: i32, rh: i32) {
    if rw <= 0 || rh <= 0 {
        return;
    }
    let x0 = rx.max(0).min(fb.width as i32);
    let y0 = ry.max(0).min(fb.height as i32);
    let x1 = (rx + rw).max(0).min(fb.width as i32);
    let y1 = (ry + rh).max(0).min(fb.height as i32);
    for y in y0..y1 {
        let row = (y as u32) * fb.width;
        for x in x0..x1 {
            let idx = ((row + (x as u32)) * 4) as usize;
            fb.pixels[idx] = 0;
            fb.pixels[idx + 1] = 0;
            fb.pixels[idx + 2] = 0;
            fb.pixels[idx + 3] = 0;
        }
    }
}

/// Clear a single framebuffer pixel to fully transparent (`alpha = 0`).
#[inline]
fn clear_px(fb: &mut Framebuffer, x: i32, y: i32) {
    if x < 0 || y < 0 || x >= fb.width as i32 || y >= fb.height as i32 {
        return;
    }
    let idx = (((y as u32) * fb.width + (x as u32)) * 4) as usize;
    fb.pixels[idx] = 0;
    fb.pixels[idx + 1] = 0;
    fb.pixels[idx + 2] = 0;
    fb.pixels[idx + 3] = 0;
}

/// Fill the wooden drop-down / slide-in bay backdrop inside `(rx, ry, rw, rh)`.
fn render_bay_frame_rect(
    fb: &mut Framebuffer,
    edge: DockEdge,
    tod: TimeOfDay,
    rx: i32,
    ry: i32,
    rw: i32,
    rh: i32,
) {
    fb.fill_rect(rx, ry, rw, rh, palette::BARK_DARK);
    let sky = sky_backdrop_for_time(tod);
    match edge {
        DockEdge::Top => {
            fb.fill_rect(rx + 2, ry, (rw - 4).max(1), (rh - 2).max(1), sky);
        }
        DockEdge::Right => {
            fb.fill_rect(rx + 2, ry + 2, (rw - 2).max(1), (rh - 4).max(1), sky);
        }
        DockEdge::Left => {
            fb.fill_rect(rx, ry + 2, (rw - 2).max(1), (rh - 4).max(1), sky);
        }
        _ => {}
    }
}

/// Draw crisp 1px Ink Plum + Oak Warm outer trim along non-flush edges of the sliding bay rect.
fn draw_bay_outer_trim_rect(
    fb: &mut Framebuffer,
    edge: DockEdge,
    rx: i32,
    ry: i32,
    rw: i32,
    rh: i32,
) {
    if rw < 4 || rh < 4 {
        return;
    }
    match edge {
        DockEdge::Top => {
            fb.fill_rect(rx, ry, 1, rh, palette::INK_PLUM);
            fb.fill_rect(rx + 1, ry, 1, (rh - 1).max(0), palette::CEDAR_BASE);
            fb.fill_rect(rx + rw - 1, ry, 1, rh, palette::INK_PLUM);
            fb.fill_rect(rx + rw - 2, ry, 1, (rh - 1).max(0), palette::CEDAR_BASE);
            fb.fill_rect(rx, ry + rh - 1, rw, 1, palette::INK_PLUM);
            fb.fill_rect(rx + 1, ry + rh - 2, (rw - 2).max(0), 1, palette::OAK_WARM);
        }
        DockEdge::Right => {
            fb.fill_rect(rx, ry, rw, 1, palette::INK_PLUM);
            fb.fill_rect(rx + 1, ry + 1, (rw - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(rx, ry + rh - 1, rw, 1, palette::INK_PLUM);
            fb.fill_rect(rx + 1, ry + rh - 2, (rw - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(rx, ry, 1, rh, palette::INK_PLUM);
            fb.fill_rect(rx + 1, ry + 1, 1, (rh - 2).max(0), palette::OAK_WARM);
        }
        DockEdge::Left => {
            fb.fill_rect(rx, ry, rw, 1, palette::INK_PLUM);
            fb.fill_rect(rx, ry + 1, (rw - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(rx, ry + rh - 1, rw, 1, palette::INK_PLUM);
            fb.fill_rect(rx, ry + rh - 2, (rw - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(rx + rw - 1, ry, 1, rh, palette::INK_PLUM);
            fb.fill_rect(rx + rw - 2, ry + 1, 1, (rh - 2).max(0), palette::OAK_WARM);
        }
        _ => {}
    }
}

/// Subtle magnetic snap preview pill shown while dragging near a screen edge.
fn render_drag_snap_hint(fb: &mut Framebuffer, edge: DockEdge) {
    let label = edge.snap_banner();
    let tw = font::measure_text(label);
    let bw = tw + 10;
    let bh = 13;
    let bx = ((fb.width as i32 - bw) / 2).max(2);
    let by = match edge {
        DockEdge::Top => 2,
        DockEdge::Bottom => (fb.height as i32 - bh - 6).max(2),
        DockEdge::Left | DockEdge::Right => 4,
        DockEdge::Floating => 4,
    };
    fb.fill_rect(bx, by, bw, bh, palette::DEEP_SLATE);
    fb.stroke_rect(bx, by, bw, bh, palette::HONEY_GLOW);
    font::draw_text(fb, bx + 5, by + 3, label, palette::HONEY_GLOW);
}

// =============================================================================
// Coral Cove Smart Notch Helpers (100% Hard Binary Alpha, TimeOfDay-Tinted)
// =============================================================================

#[inline]
fn notch_tint(rgb: [u8; 3], tod: TimeOfDay) -> [u8; 4] {
    let (r, g, b) = match tod {
        TimeOfDay::Morning | TimeOfDay::Day => (rgb[0], rgb[1], rgb[2]),
        TimeOfDay::Evening => (
            ((rgb[0] as u16 * 102) / 100).min(255) as u8,
            ((rgb[1] as u16 * 90) / 100) as u8,
            ((rgb[2] as u16 * 86) / 100) as u8,
        ),
        TimeOfDay::Night => (
            ((rgb[0] as u16 * 66) / 100) as u8,
            ((rgb[1] as u16 * 74) / 100) as u8,
            ((rgb[2] as u16 * 92) / 100).min(255) as u8,
        ),
    };
    [r, g, b, 255]
}

fn coral_lagoon_colors(tod: TimeOfDay) -> ([u8; 4], [u8; 4], [u8; 4], [u8; 4]) {
    match tod {
        TimeOfDay::Morning | TimeOfDay::Day => (
            [0x6A, 0xDF, 0xDF, 255],
            [0x2F, 0xA8, 0xB8, 255],
            [0x19, 0x5A, 0x7A, 255],
            [0xEA, 0xC4, 0x78, 255],
        ),
        TimeOfDay::Evening => (
            [0x76, 0xC6, 0xBC, 255],
            [0x36, 0x86, 0x9C, 255],
            [0x1C, 0x48, 0x6A, 255],
            [0xDF, 0xA8, 0x6A, 255],
        ),
        TimeOfDay::Night => (
            [0x34, 0x7A, 0x94, 255],
            [0x1E, 0x4D, 0x6E, 255],
            [0x13, 0x29, 0x46, 255],
            [0x5E, 0x8A, 0x98, 255],
        ),
    }
}

fn draw_tiny_notch_fish(fb: &mut Framebuffer, x: i32, y: i32, col: [u8; 4], right: bool) {
    let dir = if right { 1 } else { -1 };
    fb.put_pixel(x, y, col);
    fb.put_pixel(x + dir, y, palette::CREAM_PAPER);
    fb.put_pixel(x + dir * 2, y, col);
    fb.put_pixel(x - dir, y - 1, col);
    fb.put_pixel(x - dir, y + 1, col);
    fb.put_pixel(x + dir * 2, y - 1, palette::INK_PLUM);
}

fn draw_notch_coral_fan(
    fb: &mut Framebuffer,
    bx: i32,
    by: i32,
    h: i32,
    body: [u8; 4],
    tip: [u8; 4],
) {
    let branches: [(i32, i32, i32); 3] = [(-1, 2, h - 1), (0, 1, h), (1, 2, h - 2)];
    for (dir, start_dy, bh) in branches {
        for dy in 0..bh.max(1) {
            let yy = by - dy;
            let xx = if dy < start_dy {
                bx
            } else {
                bx + dir * ((dy - start_dy) / 2 + 1)
            };
            let c = if dy >= bh - 2 { tip } else { body };
            fb.put_pixel(xx, yy, c);
            if dy < bh / 2 {
                fb.put_pixel(xx + if dir == 0 { 1 } else { 0 }, yy, body);
            }
        }
    }
    fb.put_pixel(bx, by, palette::INK_PLUM);
}

fn draw_notch_coral_dome(
    fb: &mut Framebuffer,
    cx: i32,
    by: i32,
    rx: i32,
    body: [u8; 4],
    hi: [u8; 4],
) {
    let ry = (rx - 1).max(2);
    for dy in 0..=ry {
        let frac = dy as f32 / ry as f32;
        let span = ((1.0 - frac * frac).max(0.0).sqrt() * rx as f32).round() as i32;
        for dx in -span..=span {
            let px = cx + dx;
            let py = by - dy;
            let dot = (px + py * 2) % 3 == 0 && dy >= ry / 2;
            fb.put_pixel(px, py, if dot { hi } else { body });
        }
    }
    for dx in -rx..=rx {
        fb.put_pixel(cx + dx, by, palette::INK_PLUM);
    }
}

fn draw_notch_table_coral(
    fb: &mut Framebuffer,
    cx: i32,
    by: i32,
    w: i32,
    body: [u8; 4],
    hi: [u8; 4],
) {
    let half = w / 2;
    fb.fill_rect(cx - 1, by - 2, 3, 4, palette::INK_PLUM);
    fb.fill_rect(cx, by - 2, 1, 3, body);
    fb.fill_rect(cx - half, by - 3, w, 2, body);
    fb.fill_rect(cx - half + 1, by - 4, (w - 2).max(1), 1, hi);
}

fn draw_notch_kelp_sprig(
    fb: &mut Framebuffer,
    bx: i32,
    by: i32,
    h: i32,
    t: f64,
    phase: f64,
    tod: TimeOfDay,
) {
    let stem_c = notch_tint([0x36, 0x9C, 0x58], tod);
    let leaf_c = notch_tint([0x68, 0xD2, 0x6C], tod);
    let sway = (t * 2.2 + phase).sin();
    for dy in 0..h {
        let f = dy as f32 / (h.max(1) as f32);
        let dx = (sway * f as f64 * 1.6).round() as i32;
        let px = bx + dx;
        let py = by - dy;
        fb.put_pixel(px, py, if dy >= h - 2 { leaf_c } else { stem_c });
        if dy > 1 && dy % 3 == 0 {
            let side = if (dy / 3) % 2 == 0 { -1 } else { 1 };
            fb.put_pixel(px + side, py, leaf_c);
        }
    }
}

fn draw_notch_starfish(fb: &mut Framebuffer, cx: i32, cy: i32, col: [u8; 4]) {
    for (dx, dy) in [(0, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (1, 1)] {
        fb.put_pixel(cx + dx, cy + dy, col);
    }
}

/// Taskbar Promenade Coral Reef Cluster A: Sandstone reef + orange staghorn + pink dome + kelp + pearl clam.
fn draw_notch_coral_cluster_a(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    cx: i32,
    ph: i32,
    t: f64,
    tod: TimeOfDay,
) {
    draw_notch_kelp_sprig(fb, cx + 2, ph - 1, 14, t, 0.2, tod);
    draw_notch_kelp_sprig(fb, cx + 6, ph - 1, 11, t, 1.1, tod);
    fb.blit_sprite(assets.get("scenery_coral_cluster"), 0, cx + 12, ph - 14, Some(tod));
    draw_notch_coral_fan(
        fb,
        cx + 9,
        ph - 1,
        10,
        notch_tint([0xF0, 0x6E, 0x3A], tod),
        notch_tint([0xFF, 0xCE, 0x66], tod),
    );
    draw_notch_coral_dome(
        fb,
        cx + 18,
        ph - 1,
        6,
        notch_tint([0xDE, 0x4E, 0x84], tod),
        notch_tint([0xFF, 0xA6, 0xC6], tod),
    );
    draw_notch_coral_fan(
        fb,
        cx + 28,
        ph - 1,
        8,
        notch_tint([0x46, 0xC6, 0xE6], tod),
        notch_tint([0xB4, 0xF2, 0xFA], tod),
    );
    draw_notch_starfish(fb, cx + 14, ph - 3, notch_tint([0xF4, 0xB8, 0x48], tod));
    // Tiny pearl clam sitting beside the coral dome
    fb.fill_rect(cx + 32, ph - 4, 6, 3, notch_tint([0x96, 0x5C, 0xCC], tod));
    fb.fill_rect(cx + 33, ph - 3, 4, 1, notch_tint([0xEE, 0x9C, 0xBA], tod));
    fb.put_pixel(cx + 35, ph - 3, palette::CREAM_PAPER);
}

/// Taskbar Promenade Coral Reef Cluster B: Table coral + magenta fan + purple dome + cyan staghorn + swaying kelp.
fn draw_notch_coral_cluster_b(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    cx: i32,
    ph: i32,
    t: f64,
    tod: TimeOfDay,
) {
    draw_notch_kelp_sprig(fb, cx + 31, ph - 1, 15, t, 2.0, tod);
    draw_notch_kelp_sprig(fb, cx + 35, ph - 1, 11, t, 0.7, tod);
    fb.blit_sprite(assets.get("scenery_coral_cluster"), 0, cx + 8, ph - 14, Some(tod));
    draw_notch_table_coral(
        fb,
        cx + 8,
        ph - 3,
        12,
        notch_tint([0xF2, 0x7A, 0x3C], tod),
        notch_tint([0xFF, 0xD2, 0x6E], tod),
    );
    draw_notch_coral_fan(
        fb,
        cx + 16,
        ph - 1,
        11,
        notch_tint([0xEC, 0x5A, 0x8C], tod),
        notch_tint([0xFF, 0xB8, 0xD0], tod),
    );
    draw_notch_coral_dome(
        fb,
        cx + 25,
        ph - 1,
        5,
        notch_tint([0x96, 0x5C, 0xCC], tod),
        notch_tint([0xD4, 0xA8, 0xF8], tod),
    );
    draw_notch_coral_fan(
        fb,
        cx + 2,
        ph - 1,
        7,
        notch_tint([0x46, 0xC6, 0xE6], tod),
        notch_tint([0xB4, 0xF2, 0xFA], tod),
    );
    draw_notch_starfish(fb, cx + 22, ph - 3, notch_tint([0xF4, 0xB8, 0x48], tod));
}

