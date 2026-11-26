use crate::assets::AssetBank;
use crate::core::dock::{DockEdge, NotchCatchToast};
use crate::core::state::{GameState, TimeOfDay};
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::scene::{self, MIN_H, MIN_W};
use crate::renderer::ui::{HitRect, UiAction};
use crate::renderer::Framebuffer;

/// Render the minimized widget according to the Magnetic Multi-Edge Notch & Dock state machine.
/// During reveal/hide and activity morphing, the stage framebuffer stays at a FIXED size while
/// the diorama or pill slides/morphs smoothly inside transparent (`alpha = 0`) margins — eliminating
/// Win32 GDI DIB reallocations and DWM resize stutters for true silky 60+ FPS motion.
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

    // 2. Collapsed compact Notch / Edge Tab (with smooth zero-realloc Bite & Catch morphing!)
    if state.dock.reveal <= 0.001 {
        let (vis_w, vis_h) = state.visible_logical_size();
        render_collapsed_notch(fb, assets, state, edge, vis_w as i32, vis_h as i32, hits);
        return;
    }

    // 3. Animating reveal/hide OR fully revealed docked diorama inside FIXED transparent stage
    let show_toolbar = state.dock.reveal >= 0.88;
    let stage_w = fb.width as i32;
    let stage_h = fb.height as i32;
    let (vis_w_u, vis_h_u) = state.visible_logical_size();
    let vis_w = (vis_w_u as i32).clamp(16, stage_w);
    let vis_h = (vis_h_u as i32).clamp(12, stage_h);

    match edge {
        DockEdge::Bottom => {
            // Organic taskbar slide-up / slide-down: NO box frame!
            // Entire diorama smoothly rises from y = stage_h - vis_h -> 0 (and glides back down on close).
            let oy = stage_h - vis_h;
            scene::render_diorama(fb, assets, state, 0, oy, hits, show_toolbar);
            // When nearly tucked in, cross-stamp the compact taskbar tab at the very bottom edge
            // so settling to `reveal == 0.0` is seamless with zero pop!
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (
                    crate::core::dock::NOTCH_H_IDLE_W as i32,
                    crate::core::dock::NOTCH_H_IDLE_H as i32,
                );
                let px = (stage_w - pw) / 2;
                let py = stage_h - ph;
                render_collapsed_notch_at(fb, assets, state, edge, px, py, pw, ph, hits);
            }
        }
        DockEdge::Top => {
            // Wooden bay glides smoothly DOWN out of the top monitor bezel (0..vis_h)
            let bx = (stage_w - vis_w) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), bx, 0, vis_w, vis_h);
            let ox = (stage_w - MIN_W as i32) / 2;
            let oy = vis_h - (MIN_H as i32) - 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            // Clip anything outside the sliding bay rect back to hard alpha 0
            clear_rect(fb, 0, vis_h, stage_w, stage_h - vis_h);
            clear_rect(fb, 0, 0, bx, stage_h);
            clear_rect(fb, bx + vis_w, 0, stage_w - (bx + vis_w), stage_h);
            draw_bay_outer_trim_rect(fb, edge, bx, 0, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (
                    crate::core::dock::NOTCH_H_IDLE_W as i32,
                    crate::core::dock::NOTCH_H_IDLE_H as i32,
                );
                let px = (stage_w - pw) / 2;
                render_collapsed_notch_at(fb, assets, state, edge, px, 0, pw, ph, hits);
            }
        }
        DockEdge::Right => {
            // Wooden bay glides smoothly LEFT out of the right monitor bezel (rx0..stage_w)
            let rx0 = stage_w - vis_w;
            let by = (stage_h - vis_h) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), rx0, by, vis_w, vis_h);
            let ox = rx0 + 2;
            let oy = (stage_h - MIN_H as i32) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            clear_rect(fb, 0, 0, rx0, stage_h);
            clear_rect(fb, 0, 0, stage_w, by);
            clear_rect(fb, 0, by + vis_h, stage_w, stage_h - (by + vis_h));
            draw_bay_outer_trim_rect(fb, edge, rx0, by, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (
                    crate::core::dock::NOTCH_V_IDLE_W as i32,
                    crate::core::dock::NOTCH_V_IDLE_H as i32,
                );
                let px = stage_w - pw;
                let py = (stage_h - ph) / 2;
                render_collapsed_notch_at(fb, assets, state, edge, px, py, pw, ph, hits);
            }
        }
        DockEdge::Left => {
            // Wooden bay glides smoothly RIGHT out of the left monitor bezel (0..vis_w)
            let by = (stage_h - vis_h) / 2;
            render_bay_frame_rect(fb, edge, state.current_time_of_day(), 0, by, vis_w, vis_h);
            let ox = vis_w - (MIN_W as i32) - 2;
            let oy = (stage_h - MIN_H as i32) / 2;
            scene::render_diorama(fb, assets, state, ox, oy, hits, show_toolbar);
            clear_rect(fb, vis_w, 0, stage_w - vis_w, stage_h);
            clear_rect(fb, 0, 0, stage_w, by);
            clear_rect(fb, 0, by + vis_h, stage_w, stage_h - (by + vis_h));
            draw_bay_outer_trim_rect(fb, edge, 0, by, vis_w, vis_h);
            if state.dock.reveal < 0.14 {
                let (pw, ph) = (
                    crate::core::dock::NOTCH_V_IDLE_W as i32,
                    crate::core::dock::NOTCH_V_IDLE_H as i32,
                );
                let py = (stage_h - ph) / 2;
                render_collapsed_notch_at(fb, assets, state, edge, 0, py, pw, ph, hits);
            }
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

/// Draw the compact edge-flush pill shell inside `(px, py, w, h)` with rounded non-flush corners.
fn draw_pill_shell_rect(
    fb: &mut Framebuffer,
    edge: DockEdge,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    accent: Option<[u8; 4]>,
) {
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

    fb.fill_rect(px, py, w, h, body);
    fb.stroke_rect(px, py, w, h, palette::INK_PLUM);

    match edge {
        DockEdge::Top => {
            fb.fill_rect(px + 1, py, w - 2, 1, body);
            fb.fill_rect(px + 2, py + h - 2, (w - 4).max(0), 1, trim);
            clear_px(fb, px, py + h - 1);
            clear_px(fb, px + 1, py + h - 1);
            clear_px(fb, px, py + h - 2);
            clear_px(fb, px + w - 1, py + h - 1);
            clear_px(fb, px + w - 2, py + h - 1);
            clear_px(fb, px + w - 1, py + h - 2);
            fb.put_pixel(px + 1, py + h - 2, palette::INK_PLUM);
            fb.put_pixel(px + 2, py + h - 1, palette::INK_PLUM);
            fb.put_pixel(px + w - 2, py + h - 2, palette::INK_PLUM);
            fb.put_pixel(px + w - 3, py + h - 1, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(px + 4, py + h - 2, (w - 8).max(0), 1, col);
            }
        }
        DockEdge::Bottom => {
            fb.fill_rect(px + 1, py + h - 1, w - 2, 1, body);
            fb.fill_rect(px + 2, py + 1, (w - 4).max(0), 1, trim);
            clear_px(fb, px, py);
            clear_px(fb, px + 1, py);
            clear_px(fb, px, py + 1);
            clear_px(fb, px + w - 1, py);
            clear_px(fb, px + w - 2, py);
            clear_px(fb, px + w - 1, py + 1);
            fb.put_pixel(px + 1, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + 2, py, palette::INK_PLUM);
            fb.put_pixel(px + w - 2, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + w - 3, py, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(px + 4, py + 1, (w - 8).max(0), 1, col);
            }
        }
        DockEdge::Right => {
            fb.fill_rect(px + w - 1, py + 1, 1, h - 2, body);
            fb.fill_rect(px + 1, py + 2, 1, (h - 4).max(0), trim);
            clear_px(fb, px, py);
            clear_px(fb, px + 1, py);
            clear_px(fb, px, py + 1);
            clear_px(fb, px, py + h - 1);
            clear_px(fb, px + 1, py + h - 1);
            clear_px(fb, px, py + h - 2);
            fb.put_pixel(px + 1, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + 1, py + h - 2, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(px + 1, py + 4, 1, (h - 8).max(0), col);
            }
        }
        DockEdge::Left => {
            fb.fill_rect(px, py + 1, 1, h - 2, body);
            fb.fill_rect(px + w - 2, py + 2, 1, (h - 4).max(0), trim);
            clear_px(fb, px + w - 1, py);
            clear_px(fb, px + w - 2, py);
            clear_px(fb, px + w - 1, py + 1);
            clear_px(fb, px + w - 1, py + h - 1);
            clear_px(fb, px + w - 2, py + h - 1);
            clear_px(fb, px + w - 1, py + h - 2);
            fb.put_pixel(px + w - 2, py + 1, palette::INK_PLUM);
            fb.put_pixel(px + w - 2, py + h - 2, palette::INK_PLUM);
            if let Some(col) = accent {
                fb.fill_rect(px + w - 2, py + 4, 1, (h - 8).max(0), col);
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
    vis_w: i32,
    vis_h: i32,
    hits: &mut Vec<HitRect>,
) {
    let stage_w = fb.width as i32;
    let stage_h = fb.height as i32;
    let w = vis_w.clamp(16, stage_w);
    let h = vis_h.clamp(12, stage_h);
    let (px, py) = match edge {
        DockEdge::Top => ((stage_w - w) / 2, 0),
        DockEdge::Bottom => ((stage_w - w) / 2, stage_h - h),
        DockEdge::Right => (stage_w - w, (stage_h - h) / 2),
        DockEdge::Left => (0, (stage_h - h) / 2),
        DockEdge::Floating => (0, 0),
    };
    render_collapsed_notch_at(fb, assets, state, edge, px, py, w, h, hits);
}

#[allow(clippy::too_many_arguments)]
fn render_collapsed_notch_at(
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
    let stealth = state.meeting_stealth_active;
    let is_biting = state.fishing.is_biting() && !stealth;
    let frenzy = state.is_frenzy_active() && !stealth;

    // Priority 1: Live Catch Celebration Toast (Dynamic Island expand!)
    if let Some(toast) = &state.dock.catch_toast {
        if !stealth && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
            render_catch_activity_pill(fb, assets, edge, px, py, w, h, toast, t);
            return;
        }
    }

    // Priority 2: Active Bite (`!`) — clickable directly for instant Quick-Hook!
    if is_biting && state.dock.activity_morph > 0.25 && state.dock.reveal <= 0.001 {
        let pulse = ((t * 6.0) as usize) % 2 == 0;
        let accent = if pulse {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        draw_pill_shell_rect(fb, edge, px, py, w, h, Some(accent));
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

    draw_pill_shell_rect(fb, edge, px, py, w, h, accent);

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
        let fx = px + ((w - 16) / 2).max(1);
        fb.blit_sprite(assets.get("fx_frog"), 0, fx, py + 4, None);
        let mut parts = clock.split(':');
        let mm = parts.next().unwrap_or("25");
        let ss = parts.next().unwrap_or("00");
        let mm_x = px + ((w - font::measure_text(mm)) / 2).max(2);
        let ss_x = px + ((w - font::measure_text(ss)) / 2).max(2);
        font::draw_text(fb, mm_x, py + 23, mm, palette::CREAM_PAPER);
        font::draw_text(fb, ss_x, py + 32, ss, palette::HONEY_GLOW);
        fb.fill_rect(px + (w / 2) - 2, py + 44, 4, 4, status_col);
    } else {
        // Horizontal Top / Bottom Pill (88x16): Frog + MM:SS + status dot + bobber
        let iy = py + ((h - 16) / 2).max(0);
        fb.blit_sprite(assets.get("fx_frog"), 0, px + 4, iy, None);
        let ty = py + ((h - font::GLYPH_H) / 2).max(2);
        font::draw_text_clipped(fb, px + 22, ty, 36, &clock, palette::CREAM_PAPER);
        fb.fill_rect(px + 59, py + (h / 2) - 2, 4, 4, status_col);
        let bobber_f = ((t * 3.0) as usize) % 2;
        let by = py + ((h - 8) / 2).max(1);
        fb.blit_sprite(assets.get("prop_bobber"), bobber_f, px + w - 16, by, None);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_catch_activity_pill(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    edge: DockEdge,
    px: i32,
    py: i32,
    w: i32,
    h: i32,
    toast: &NotchCatchToast,
    t: f64,
) {
    let accent = match toast.rarity.as_str() {
        "Mythic" | "Rare" => palette::HONEY_GLOW,
        "Uncommon" => palette::SPROUT_TIP,
        "Bonus" => palette::WATER_FOAM,
        _ => palette::AMBER_GOLD,
    };

    draw_pill_shell_rect(fb, edge, px, py, w, h, Some(accent));

    // Animated fish icon bounce
    let bounce = if ((t * 6.0) as usize) % 2 == 0 { 0 } else { -1 };
    let iy = py + ((h - 16) / 2 + bounce).max(1);
    fb.blit_sprite(assets.get(&toast.sprite_id), 0, px + 5, iy, None);

    // Sparkle on Rare / Mythic / 3* / Quick-Hook
    if toast.perfect_hook
        || toast.grade >= 3
        || toast.rarity == "Rare"
        || toast.rarity == "Mythic"
    {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(
            assets.get("vfx_sparkle"),
            spf,
            px + w - 19,
            py + ((h - 16) / 2).max(1),
            None,
        );
    }

    let text_max_w = (w - 30).max(16);
    let top_y = py + if h >= 22 { 4 } else { 2 };
    font::draw_text_clipped(fb, px + 24, top_y, text_max_w, &toast.title, accent);
    if h >= 22 {
        font::draw_text_clipped(
            fb,
            px + 24,
            top_y + 9,
            text_max_w,
            &toast.subtitle,
            palette::CREAM_PAPER,
        );
        let pct = (toast.timer / toast.duration.max(0.01)).clamp(0.0, 1.0);
        let bar_w = (((w - 10).max(0) as f64) * pct).round() as i32;
        if bar_w > 0 {
            let bar_y = if edge == DockEdge::Bottom {
                py + 2
            } else {
                py + h - 3
            };
            fb.fill_rect(px + 5, bar_y, bar_w, 1, accent);
        }
    }
}
