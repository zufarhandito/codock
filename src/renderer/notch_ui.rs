use crate::assets::AssetBank;
use crate::core::dock::{DockEdge, NotchCatchToast};
use crate::core::state::{GameState, TimeOfDay};
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::scene::{self, MIN_H, MIN_W};
use crate::renderer::ui::{HitRect, UiAction};
use crate::renderer::Framebuffer;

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

    // 2. Collapsed compact Notch / Edge Tab (with live Bite & Catch morphing!)
    if state.dock.reveal <= 0.03 {
        render_collapsed_notch(fb, assets, state, edge, hits);
        return;
    }

    // 3. Animating reveal/hide OR fully revealed docked diorama
    let show_toolbar = state.dock.reveal >= 0.88;
    let w = fb.width as i32;
    let h = fb.height as i32;

    match edge {
        DockEdge::Bottom => {
            // Organic taskbar slide-up: NO box frame! Trees & mountains rise first from the taskbar.
            let ox = (w - MIN_W as i32) / 2;
            let oy = 0;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
        }
        DockEdge::Top => {
            render_bay_frame(fb, edge, state.current_time_of_day());
            let ox = (w - MIN_W as i32) / 2;
            let oy = h - (MIN_H as i32) - 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            // Re-stamp crisp outer wooden lip at bottom so rising/dropping water stays cleanly framed
            draw_bay_outer_trim(fb, edge);
        }
        DockEdge::Right => {
            render_bay_frame(fb, edge, state.current_time_of_day());
            let ox = 2;
            let oy = (h - MIN_H as i32) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            draw_bay_outer_trim(fb, edge);
        }
        DockEdge::Left => {
            render_bay_frame(fb, edge, state.current_time_of_day());
            let ox = w - (MIN_W as i32) - 2;
            let oy = (h - MIN_H as i32) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            draw_bay_outer_trim(fb, edge);
        }
        DockEdge::Floating => {
            scene::render_diorama(fb, assets, state, 0, 0, hits, true);
        }
    }
}

fn sky_backdrop_for_time(tod: TimeOfDay) -> [u8; 4] {
    match tod {
        TimeOfDay::Morning => palette::RIVER_SHALLOW,
        TimeOfDay::Day => palette::RIVER_SHALLOW,
        TimeOfDay::Evening => palette::DENIM_COZY,
        TimeOfDay::Night => palette::RIVER_DEEP,
    }
}

/// Fill the wooden drop-down / slide-in bay backdrop for Top / Left / Right edges.
fn render_bay_frame(fb: &mut Framebuffer, edge: DockEdge, tod: TimeOfDay) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    fb.fill_rect(0, 0, w, h, palette::BARK_DARK);
    let sky = sky_backdrop_for_time(tod);
    match edge {
        DockEdge::Top => {
            fb.fill_rect(2, 0, (w - 4).max(1), (h - 2).max(1), sky);
        }
        DockEdge::Right => {
            fb.fill_rect(2, 2, (w - 2).max(1), (h - 4).max(1), sky);
        }
        DockEdge::Left => {
            fb.fill_rect(0, 2, (w - 2).max(1), (h - 4).max(1), sky);
        }
        _ => {}
    }
}

/// Draw crisp 1px Ink Plum + Oak Warm outer trim along non-flush edges of the docked bay.
fn draw_bay_outer_trim(fb: &mut Framebuffer, edge: DockEdge) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    match edge {
        DockEdge::Top => {
            fb.fill_rect(0, 0, 1, h, palette::INK_PLUM);
            fb.fill_rect(1, 0, 1, (h - 1).max(0), palette::CEDAR_BASE);
            fb.fill_rect(w - 1, 0, 1, h, palette::INK_PLUM);
            fb.fill_rect(w - 2, 0, 1, (h - 1).max(0), palette::CEDAR_BASE);
            fb.fill_rect(0, h - 1, w, 1, palette::INK_PLUM);
            fb.fill_rect(1, h - 2, (w - 2).max(0), 1, palette::OAK_WARM);
        }
        DockEdge::Right => {
            fb.fill_rect(0, 0, w, 1, palette::INK_PLUM);
            fb.fill_rect(1, 1, (w - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(0, h - 1, w, 1, palette::INK_PLUM);
            fb.fill_rect(1, h - 2, (w - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(0, 0, 1, h, palette::INK_PLUM);
            fb.fill_rect(1, 1, 1, (h - 2).max(0), palette::OAK_WARM);
        }
        DockEdge::Left => {
            fb.fill_rect(0, 0, w, 1, palette::INK_PLUM);
            fb.fill_rect(0, 1, (w - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(0, h - 1, w, 1, palette::INK_PLUM);
            fb.fill_rect(0, h - 2, (w - 1).max(0), 1, palette::CEDAR_BASE);
            fb.fill_rect(w - 1, 0, 1, h, palette::INK_PLUM);
            fb.fill_rect(w - 2, 1, 1, (h - 2).max(0), palette::OAK_WARM);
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

/// Clear a single framebuffer pixel to fully transparent (`alpha = 0`) for crisp rounded corners.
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

/// Draw the compact edge-flush pill shell with rounded non-flush corners & optional highlight trim.
fn draw_pill_shell(fb: &mut Framebuffer, edge: DockEdge, accent: Option<[u8; 4]>) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    if w < 6 || h < 6 {
        return;
    }
    let body = if edge == DockEdge::Top {
        palette::DEEP_SLATE
    } else {
        palette::BARK_DARK
    };
    let trim = if edge == DockEdge::Top {
        palette::CEDAR_BASE
    } else {
        palette::OAK_WARM
    };

    fb.fill_rect(0, 0, w, h, body);
    fb.stroke_rect(0, 0, w, h, palette::INK_PLUM);

    match edge {
        DockEdge::Top => {
            // Flush top bezel, rounded bottom corners
            fb.fill_rect(1, 0, w - 2, 1, body);
            fb.fill_rect(2, h - 2, (w - 4).max(0), 1, trim);
            clear_px(fb, 0, h - 1);
            clear_px(fb, 1, h - 1);
            clear_px(fb, 0, h - 2);
            clear_px(fb, w - 1, h - 1);
            clear_px(fb, w - 2, h - 1);
            clear_px(fb, w - 1, h - 2);
            fb.put_pixel(1, h - 2, palette::INK_PLUM);
            fb.put_pixel(2, h - 1, palette::INK_PLUM);
            fb.put_pixel(w - 2, h - 2, palette::INK_PLUM);
            fb.put_pixel(w - 3, h - 1, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(4, h - 2, (w - 8).max(0), 1, col);
            }
        }
        DockEdge::Bottom => {
            // Flush bottom taskbar, rounded top corners
            fb.fill_rect(1, h - 1, w - 2, 1, body);
            fb.fill_rect(2, 1, (w - 4).max(0), 1, trim);
            clear_px(fb, 0, 0);
            clear_px(fb, 1, 0);
            clear_px(fb, 0, 1);
            clear_px(fb, w - 1, 0);
            clear_px(fb, w - 2, 0);
            clear_px(fb, w - 1, 1);
            fb.put_pixel(1, 1, palette::INK_PLUM);
            fb.put_pixel(2, 0, palette::INK_PLUM);
            fb.put_pixel(w - 2, 1, palette::INK_PLUM);
            fb.put_pixel(w - 3, 0, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(4, 1, (w - 8).max(0), 1, col);
            }
        }
        DockEdge::Right => {
            // Flush right edge, rounded left corners
            fb.fill_rect(w - 1, 1, 1, h - 2, body);
            fb.fill_rect(1, 2, 1, (h - 4).max(0), trim);
            clear_px(fb, 0, 0);
            clear_px(fb, 1, 0);
            clear_px(fb, 0, 1);
            clear_px(fb, 0, h - 1);
            clear_px(fb, 1, h - 1);
            clear_px(fb, 0, h - 2);
            fb.put_pixel(1, 1, palette::INK_PLUM);
            fb.put_pixel(1, h - 2, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(1, 4, 1, (h - 8).max(0), col);
            }
        }
        DockEdge::Left => {
            // Flush left edge, rounded right corners
            fb.fill_rect(0, 1, 1, h - 2, body);
            fb.fill_rect(w - 2, 2, 1, (h - 4).max(0), trim);
            clear_px(fb, w - 1, 0);
            clear_px(fb, w - 2, 0);
            clear_px(fb, w - 1, 1);
            clear_px(fb, w - 1, h - 1);
            clear_px(fb, w - 2, h - 1);
            clear_px(fb, w - 1, h - 2);
            fb.put_pixel(w - 2, 1, palette::INK_PLUM);
            fb.put_pixel(w - 2, h - 2, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(w - 2, 4, 1, (h - 8).max(0), col);
            }
        }
        DockEdge::Floating => {}
    }
}

fn render_collapsed_notch(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    edge: DockEdge,
    hits: &mut Vec<HitRect>,
) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    let t = state.anim_time;
    let stealth = state.meeting_stealth_active;
    let is_biting = state.fishing.is_biting() && !stealth;
    let frenzy = state.is_frenzy_active() && !stealth;

    // Priority 1: Live Catch Celebration Toast (Dynamic Island expand!)
    if let Some(toast) = &state.dock.catch_toast {
        if !stealth && state.dock.activity_morph > 0.25 {
            render_catch_activity_pill(fb, assets, edge, toast, t);
            return;
        }
    }

    // Priority 2: Active Bite (`!`) — clickable directly for instant Quick-Hook!
    if is_biting && state.dock.activity_morph > 0.25 {
        let pulse = ((t * 6.0) as usize) % 2 == 0;
        let accent = if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        draw_pill_shell(fb, edge, Some(accent));
        let af = ((t * 6.0) as usize) % 2;
        let iy = ((h - 16) / 2).max(1);
        fb.blit_sprite(assets.get("vfx_alert"), af, 4, iy, None);
        let ty = ((h - font::GLYPH_H) / 2).max(2);
        font::draw_text_clipped(
            fb,
            22,
            ty,
            (w - 26).max(8),
            "BITE! CLICK!",
            palette::HONEY_GLOW,
        );
        hits.push(HitRect::new(0, 0, w, h, UiAction::QuickHook));
        return;
    }

    // Priority 3: Standard Idle Compact Notch / Edge Tab
    let accent = if frenzy {
        let pulse = ((t * 4.0) as usize) % 2 == 0;
        Some(if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        })
    } else if stealth {
        Some(palette::MUTED_STONE)
    } else if state.timer.running && !state.timer.is_on_break() {
        Some(palette::SAGE_LEAF)
    } else {
        None
    };

    draw_pill_shell(fb, edge, accent);

    let clock = state.timer.display_clock();
    let status_col = if stealth {
        palette::MUTED_STONE
    } else if !state.timer.running {
        palette::PARCHMENT_MID
    } else if state.timer.is_on_break() {
        palette::AMBER_GOLD
    } else {
        palette::SAGE_LEAF
    };

    if edge.is_vertical() {
        // Vertical Side Tab (22x56): Frog + MM / SS + status dot
        let fx = ((w - 16) / 2).max(1);
        fb.blit_sprite(assets.get("fx_frog"), 0, fx, 4, None);
        let mut parts = clock.split(':');
        let mm = parts.next().unwrap_or("25");
        let ss = parts.next().unwrap_or("00");
        let mm_x = ((w - font::measure_text(mm)) / 2).max(2);
        let ss_x = ((w - font::measure_text(ss)) / 2).max(2);
        font::draw_text(fb, mm_x, 23, mm, palette::CREAM_PAPER);
        font::draw_text(fb, ss_x, 32, ss, palette::HONEY_GLOW);
        fb.fill_rect((w / 2) - 2, 44, 4, 4, status_col);
    } else {
        // Horizontal Top / Bottom Pill (88x16): Frog + MM:SS + status dot + bobber
        let iy = ((h - 16) / 2).max(0);
        fb.blit_sprite(assets.get("fx_frog"), 0, 4, iy, None);
        let ty = ((h - font::GLYPH_H) / 2).max(2);
        font::draw_text_clipped(fb, 22, ty, 36, &clock, palette::CREAM_PAPER);
        fb.fill_rect(59, (h / 2) - 2, 4, 4, status_col);
        let bobber_f = ((t * 3.0) as usize) % 2;
        let by = ((h - 8) / 2).max(1);
        fb.blit_sprite(assets.get("prop_bobber"), bobber_f, w - 16, by, None);
    }
}

fn render_catch_activity_pill(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    edge: DockEdge,
    toast: &NotchCatchToast,
    t: f64,
) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    let accent = match toast.rarity.as_str() {
        "Mythic" | "Rare" => palette::HONEY_GLOW,
        "Uncommon" => palette::SPROUT_TIP,
        "Bonus" => palette::WATER_FOAM,
        _ => palette::AMBER_GOLD,
    };

    draw_pill_shell(fb, edge, Some(accent));

    // Animated fish icon bounce
    let bounce = if ((t * 6.0) as usize) % 2 == 0 { 0 } else { -1 };
    let iy = ((h - 16) / 2 + bounce).max(1);
    fb.blit_sprite(assets.get(&toast.sprite_id), 0, 5, iy, None);

    // Sparkle on Rare / Mythic / 3* / Quick-Hook
    if toast.perfect_hook
        || toast.grade >= 3
        || toast.rarity == "Rare"
        || toast.rarity == "Mythic"
    {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(assets.get("vfx_sparkle"), spf, w - 19, ((h - 16) / 2).max(1), None);
    }

    let text_max_w = (w - 30).max(16);
    let top_y = if h >= 22 { 4 } else { 2 };
    font::draw_text_clipped(fb, 24, top_y, text_max_w, &toast.title, accent);
    if h >= 22 {
        font::draw_text_clipped(
            fb,
            24,
            top_y + 9,
            text_max_w,
            &toast.subtitle,
            palette::CREAM_PAPER,
        );
        let pct = (toast.timer / toast.duration.max(0.01)).clamp(0.0, 1.0);
        let bar_w = (((w - 10).max(0) as f64) * pct).round() as i32;
        if bar_w > 0 {
            let bar_y = if edge == DockEdge::Bottom { 2 } else { h - 3 };
            fb.fill_rect(5, bar_y, bar_w, 1, accent);
        }
    }
}
