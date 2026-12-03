//! Dedicated animated tall diorama renderer for Biome 5: Frostpine Valley (*Lembah Pinus Salju*).
//!
//! Renders the approved V5 Organic Floating Desktop-Blended Silhouette (`180x135` in Peek Mode,
//! or cleanly cropped to the lower `180x90` lakeside slice in `360x240` Expanded Mode), featuring:
//! - True **4-Plane Multi-Layer Landscape Depth** with **4 live independently-drifting translucent
//!   winter mist veils** sandwiched between each depth plane (Alpine Peaks -> Mist #1 -> Far Valley
//!   Treeline -> Mist #2 -> Mid Misty Spruce Grove -> Mist #3 -> Near Hero Lush Spruces -> Water
//!   & Warm Spring Steam #4) — strictly preserving hard binary window alpha (`0` or `255`)!
//! - Real-time rippled Mirror-Lake reflections inside a curved non-boxy floating cove basin
//! - Bank-seated Live Paper-Doll Angler on a cedar log beside a flickering camp lantern (NO boat
//!   sprite, while Boat Level luck/speed upgrades still apply passively!) + Separated Rods Lv.1-5
//! - Pettable Winter Wildlife: soaking **Capybara with Golden Yuzu** (`PetFrostCapybara`) +
//!   perched **Shima-Enaga** snow fairy bird (`PetFrostBird`) + gliding **Winter Ducks**
//! - Living alpine snowfall (gentle flurries normally, cozy heavier snowfall during `CozyRain`),
//!   clickable Si Kodock, equipped Dock Decor (including steaming Yuzu Tub), and shared overlays.

use crate::assets::sprite::{apply_time_tint, SpriteSheet};
use crate::assets::AssetBank;
use crate::core::fishing::FishingPhase;
use crate::core::state::{GameState, TimeOfDay, UiMode, WeatherKind};
use crate::renderer::palette;
use crate::renderer::scene::{
    draw_equipped_bobber, draw_equipped_dock_decor, render_diorama_overlays, MIN_W,
};
use crate::renderer::ui::{HitRect, UiAction};
use crate::renderer::wardrobe as wardrobe_gfx;
use crate::renderer::Framebuffer;

pub const FROSTPINE_FULL_H: u32 = 135;
const WATER_Y: i32 = 77;

#[inline]
fn rgb(rgba: [u8; 4]) -> [u8; 3] {
    [rgba[0], rgba[1], rgba[2]]
}

#[inline]
fn lerp_rgb(c1: [u8; 3], c2: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (c1[0] as f32 + (c2[0] as f32 - c1[0] as f32) * t).round() as u8,
        (c1[1] as f32 + (c2[1] as f32 - c1[1] as f32) * t).round() as u8,
        (c1[2] as f32 + (c2[2] as f32 - c1[2] as f32) * t).round() as u8,
    ]
}

#[inline]
fn tint_rgb(c: [u8; 3], tod: TimeOfDay) -> [u8; 3] {
    let t = apply_time_tint([c[0], c[1], c[2], 255], tod);
    [t[0], t[1], t[2]]
}

/// Exact V5 curved floating cove basin silhouette — tapers organically inward at sides & bottom.
#[inline]
fn organic_cove_bounds(y: i32) -> (i32, i32) {
    let yf = y as f32;
    let wob_l = 1.6 * (yf * 0.21 + 0.4).sin() + 0.9 * (yf * 0.47).cos();
    let wob_r = 1.6 * (yf * 0.19 - 0.3).cos() + 0.9 * (yf * 0.43).sin();
    if y < WATER_Y {
        return (12, MIN_W as i32 - 12);
    }
    let t = ((y - WATER_Y) as f32 / (FROSTPINE_FULL_H as f32 - 3.0 - WATER_Y as f32)).clamp(0.0, 1.0);
    let top_pinch = 4.5 * (1.0 - (t / 0.22).min(1.0)).powf(1.6);
    let bot_curve = 30.0 * t.powf(2.35);
    let left = 8.0 + top_pinch + bot_curve + wob_l;
    let right = (MIN_W as f32 - 1.0) - (8.0 + top_pinch + bot_curve * 0.96) + wob_r;
    (left.round() as i32, right.round() as i32)
}

/// Gentle undulating rounded bottom arc of the floating water pool (zero flat horizontal box!).
#[inline]
fn organic_bottom_y(x: i32) -> i32 {
    let u = (x as f32 - (MIN_W as f32) * 0.5) / ((MIN_W as f32) * 0.44);
    let arch = 131.5 - 6.0 * (u * u);
    let ripple = 1.1 * (x as f32 * 0.16).sin() + 0.6 * (x as f32 * 0.37).cos();
    (arch + ripple).round() as i32
}

#[allow(clippy::too_many_arguments)]
fn blit_clipped(
    fb: &mut Framebuffer,
    sheet: &SpriteSheet,
    frame: usize,
    dst_x: i32,
    dst_y: i32,
    tint: Option<TimeOfDay>,
    flip_x: bool,
    min_y: i32,
    max_y: i32,
) {
    let fw = sheet.frame_width as i32;
    let fh = sheet.frame_height as i32;
    for sy in 0..fh {
        let py = dst_y + sy;
        if py < min_y || py >= max_y {
            continue;
        }
        for sx in 0..fw {
            let px = dst_x + if flip_x { fw - 1 - sx } else { sx };
            let mut c = sheet.pixel_in_frame(frame, sx as u32, sy as u32);
            if c[3] == 0 {
                continue;
            }
            if let Some(tod) = tint {
                c = apply_time_tint(c, tod);
            }
            fb.put_pixel(px, py, c);
        }
    }
}

#[inline]
fn put_clipped(fb: &mut Framebuffer, x: i32, y: i32, rgba: [u8; 4], min_y: i32, max_y: i32) {
    if y >= min_y && y < max_y {
        fb.put_pixel(x, y, rgba);
    }
}

#[inline]
fn blend_clipped(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    tint: [u8; 3],
    alpha: f32,
    min_y: i32,
    max_y: i32,
) {
    if y >= min_y && y < max_y {
        fb.blend_opaque_pixel(x, y, tint, alpha);
    }
}

/// Apply a live drifting horizontal translucent mist ribbon strictly onto opaque pixels
/// (preserves 100% hard binary alpha while creating lush SNES-style atmospheric depth!).
#[allow(clippy::too_many_arguments)]
fn blend_mist_band_clipped(
    fb: &mut Framebuffer,
    ox: i32,
    base_y: i32,
    y_top: i32,
    y_bot: i32,
    peak_alpha: f32,
    mist_rgb: [u8; 3],
    phase: f32,
    x_min: i32,
    x_max: i32,
    min_y: i32,
    max_y: i32,
) {
    for lx in x_min.max(1)..x_max.min(MIN_W as i32 - 1) {
        let xf = lx as f32;
        let wave_top = 3.0 * (xf * 0.065 + phase).sin() + 1.6 * (xf * 0.14 - phase * 0.7).cos();
        let wave_bot = 1.9 * (xf * 0.05 + phase + 1.4).sin();
        let yt = y_top as f32 + wave_top;
        let yb = y_bot as f32 + wave_bot;
        let local_span = (yb - yt).max(2.0);
        let ly_start = (yt.floor() as i32 - 1).max(2);
        let ly_end = (yb.ceil() as i32 + 1).min(FROSTPINE_FULL_H as i32 - 2);
        for ly in ly_start..=ly_end {
            let py = base_y + ly;
            if py < min_y || py >= max_y {
                continue;
            }
            let t = (ly as f32 - yt) / local_span;
            if t <= 0.0 || t >= 1.0 {
                continue;
            }
            let bell = (t * std::f32::consts::PI).sin().powf(0.78);
            let puff = 0.76 + 0.24 * (xf * 0.09 + ly as f32 * 0.12 + phase * 1.25).sin();
            let a = (peak_alpha * bell * puff).clamp(0.0, 0.85);
            if a > 0.04 {
                fb.blend_opaque_pixel(ox + lx, py, mist_rgb, a);
            }
        }
    }
}

/// Apply a localized rising steam puff strictly onto opaque pixels.
#[allow(clippy::too_many_arguments)]
fn blend_mist_puff_clipped(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    peak_alpha: f32,
    mist_rgb: [u8; 3],
    min_y: i32,
    max_y: i32,
) {
    let rxf = rx.max(1) as f32;
    let ryf = ry.max(1) as f32;
    for dy in -ry..=ry {
        let py = cy + dy;
        if py < min_y || py >= max_y {
            continue;
        }
        for dx in -rx..=rx {
            let d = (dx as f32 / rxf).powi(2) + (dy as f32 / ryf).powi(2);
            if d > 1.0 {
                continue;
            }
            let a = peak_alpha * (1.0 - d).powf(0.85);
            if a > 0.05 {
                fb.blend_opaque_pixel(cx + dx, py, mist_rgb, a);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blend_radial_glow_clipped(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    radius: f32,
    tint: [u8; 3],
    peak_alpha: f32,
    min_y: i32,
    max_y: i32,
) {
    let r = radius.ceil() as i32;
    let r2 = radius * radius;
    for dy in -r..=r {
        let py = cy + dy;
        if py < min_y || py >= max_y {
            continue;
        }
        for dx in -r..=r {
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 > r2 {
                continue;
            }
            let falloff = (1.0 - (d2.sqrt() / radius)).powf(1.65);
            let a = peak_alpha * falloff;
            if a > 0.025 {
                fb.blend_opaque_pixel(cx + dx, py, tint, a);
            }
        }
    }
}

fn draw_line_clipped(
    fb: &mut Framebuffer,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    rgba: [u8; 4],
    min_y: i32,
    max_y: i32,
) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut cx = x0;
    let mut cy = y0;
    loop {
        put_clipped(fb, cx, cy, rgba, min_y, max_y);
        if cx == x1 && cy == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            cx += sx;
        }
        if e2 <= dx {
            err += dx;
            cy += sy;
        }
    }
}

/// Tiny cozy floating pixel heart & sparkle shown when petting Capybara or Shima-Enaga.
fn draw_pet_heart_clipped(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    timer: f64,
    min_y: i32,
    max_y: i32,
) {
    let progress = (1.0 - (timer / 2.2).clamp(0.0, 1.0)) as f32;
    let lift = (progress * 10.0).round() as i32;
    let hx = cx + ((timer * 5.0).sin() * 1.5).round() as i32;
    let hy = cy - lift;
    const HEART: [&str; 5] = [".X.X.", "XXXXX", "XXXXX", ".XXX.", "..X.."];
    for (dy, row) in HEART.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            if ch == b'X' {
                let col = if dy == 1 && dx == 1 {
                    palette::HONEY_GLOW
                } else {
                    palette::CORAL_FISH
                };
                put_clipped(fb, hx + dx as i32 - 2, hy + dy as i32, col, min_y, max_y);
            }
        }
    }
}

/// Render the full Frostpine Valley biome diorama (`180x135` tall in Peek, or cleanly cropped
/// lower `180x90` lakeside slice in Expanded `360x240` mode).
#[allow(clippy::too_many_arguments)]
pub fn render_frostpine_valley_diorama(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    ox: i32,
    oy: i32,
    hits: &mut Vec<HitRect>,
    allow_peek_toolbar: bool,
) {
    let tod = state.current_time_of_day();
    let weather = state.effective_weather();
    let frenzy = state.is_frenzy_active();
    let t = state.anim_time;
    let wind = if weather == WeatherKind::Breezy { 1.65 } else { 1.0 };

    // Tall 180x135 in Minimized/Peek/Notch Reveal; compact cropped 180x90 in Expanded 360x240!
    let is_tall = state.ui_mode == UiMode::Minimized
        && (allow_peek_toolbar || fb.height >= (oy as u32) + FROSTPINE_FULL_H);
    let src_y0: i32 = if is_tall { 0 } else { 45 };
    let view_h: i32 = if is_tall {
        FROSTPINE_FULL_H as i32
    } else {
        90
    };
    let min_y = oy;
    let max_y = oy + view_h;
    let base_y = oy - src_y0;

    let is_night = tod == TimeOfDay::Night;
    let is_misty = weather == WeatherKind::Misty;
    let is_heavy_snow = weather == WeatherKind::CozyRain;
    let mist_mult = if is_misty {
        1.15f32
    } else if is_heavy_snow {
        1.08
    } else if tod == TimeOfDay::Morning {
        1.10
    } else if is_night {
        0.86
    } else {
        1.0
    };
    // Exact Cozy Riverbank serene slow mist drift & animation cadence (calm zen ~1-3 px/sec!)
    let mist_tall_sheet = assets.get("fx_mist_bank_tall");
    let mist_low_sheet = assets.get("fx_mist_bank_low");
    let mist_wisp_sheet = assets.get("fx_mist_wisp_near");
    let mist_f0 = ((t * 0.55) as usize) % mist_tall_sheet.frames.max(1);
    let mist_f1 = (((t * 0.48) as usize) + 1) % mist_low_sheet.frames.max(1);
    let mist_d1 = ((t * 0.20).sin() * 4.0).round() as i32;
    let mist_d2 = ((t * 0.28 + 1.4).sin() * 5.0).round() as i32;
    let mist_d3 = ((t * 0.34 + 2.7).sin() * 6.0).round() as i32;
    let mist_d4 = ((t * 0.42 + 4.1).sin() * 7.0).round() as i32;
    let mist_far_rgb = match tod {
        TimeOfDay::Night => rgb(palette::DENIM_COZY),
        TimeOfDay::Evening => rgb(palette::PEACH_SKIN),
        _ => rgb(palette::CREAM_PAPER),
    };
    let mist_mid_rgb = match tod {
        TimeOfDay::Night => rgb(palette::RIVER_SHALLOW),
        TimeOfDay::Evening => rgb(palette::SAND_HIGHLIGHT),
        _ => rgb(palette::CREAM_PAPER),
    };
    let mist_near_rgb = match tod {
        TimeOfDay::Night => rgb(palette::WATER_FOAM),
        TimeOfDay::Evening => rgb(palette::CREAM_PAPER),
        _ => rgb(palette::CREAM_PAPER),
    };

    // -------------------------------------------------------------------------
    // Layer 0 — Open Winter Sky Celestials (Crescent Moon & Twinkling Stars / Winter Sun / Birds)
    // -------------------------------------------------------------------------
    match tod {
        TimeOfDay::Morning => {
            for dy in -5i32..=5 {
                for dx in -5i32..=5 {
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 22 {
                        let col = if d2 <= 9 {
                            palette::CREAM_PAPER
                        } else {
                            palette::HONEY_GLOW
                        };
                        put_clipped(fb, ox + 96 + dx, base_y + 24 + dy, col, min_y, max_y);
                    }
                }
            }
        }
        TimeOfDay::Evening => {
            for dy in -7i32..=7 {
                for dx in -7i32..=7 {
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 46 {
                        let col = if d2 <= 16 {
                            palette::CREAM_PAPER
                        } else if d2 <= 30 {
                            palette::HONEY_GLOW
                        } else {
                            palette::PEACH_SKIN
                        };
                        put_clipped(fb, ox + 96 + dx, base_y + 26 + dy, col, min_y, max_y);
                    }
                }
            }
        }
        TimeOfDay::Night => {
            // Crisp golden winter crescent moon in open sky center
            for dy in -4i32..=4 {
                for dx in -4i32..=4 {
                    if dx * dx + dy * dy <= 14 && (dx - 2) * (dx - 2) + (dy + 1) * (dy + 1) > 10 {
                        put_clipped(
                            fb,
                            ox + 95 + dx,
                            base_y + 15 + dy,
                            palette::HONEY_GLOW,
                            min_y,
                            max_y,
                        );
                    }
                }
            }
            let twinkle = (t * 2.1) as usize;
            for (i, (sx, sy)) in [(66, 17), (79, 9), (117, 12), (132, 18), (85, 22)]
                .iter()
                .enumerate()
            {
                let st = (twinkle + i) % 4;
                if st < 3 {
                    let col = if st == 0 {
                        palette::CREAM_PAPER
                    } else {
                        palette::HONEY_GLOW
                    };
                    put_clipped(fb, ox + sx, base_y + sy, col, min_y, max_y);
                }
            }
        }
        TimeOfDay::Day => {}
    }

    // -------------------------------------------------------------------------
    // Plane 1 — Far Alpine Snow Peaks & Billowing Winter Clouds + SILKY MIST PLANE #1
    // -------------------------------------------------------------------------
    let far_sheet = assets.get("scenery_frostpine_far");
    if is_misty && is_tall {
        // Aerial perspective haze on distant alpine peaks (exact Cozy Riverbank Misty technique!)
        fb.blit_sprite_aerial_haze(far_sheet, 0, ox, base_y, tod, 0.85);
    } else {
        blit_clipped(fb, far_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);
    }

    // Subtle animated distant winter birds gliding over the alpine clouds during Day/Morning
    if matches!(tod, TimeOfDay::Day | TimeOfDay::Morning) {
        let flap = ((t * 4.0) as usize) % 2;
        for (i, (bx0, by0)) in [(77, 25), (106, 26), (118, 34), (127, 30)]
            .iter()
            .enumerate()
        {
            let dx = ((t * 1.4 + i as f64 * 1.1).sin() * 3.0).round() as i32;
            let bx = ox + bx0 + dx;
            let by = base_y + by0;
            let wy = if (flap + i) % 2 == 0 { -1 } else { 0 };
            put_clipped(fb, bx, by, palette::DEEP_SLATE, min_y, max_y);
            put_clipped(fb, bx - 1, by + wy, palette::DEEP_SLATE, min_y, max_y);
            put_clipped(fb, bx + 1, by + wy, palette::DEEP_SLATE, min_y, max_y);
            put_clipped(fb, bx - 2, by + wy, palette::MUTED_STONE, min_y, max_y);
        }
    }

    // Overcast winter snow-storm sky cooling during `CozyRain` so bright white snowfall pops dramatically!
    if is_heavy_snow {
        let storm_tint = if is_night {
            rgb(palette::INK_PLUM)
        } else {
            rgb(palette::DENIM_COZY)
        };
        let storm_alpha = if is_night { 0.32 } else { 0.44 };
        for ly in 14..=WATER_Y + 2 {
            let py = base_y + ly;
            if py < min_y || py >= max_y {
                continue;
            }
            for lx in 16..(MIN_W as i32 - 16) {
                fb.blend_opaque_pixel(ox + lx, py, storm_tint, storm_alpha);
            }
        }
    }

    // MIST PLANE #1: Serene alpine valley mist behind the distant treeline
    blend_mist_band_clipped(
        fb,
        ox,
        base_y,
        51,
        77,
        (0.42 * mist_mult).min(0.56),
        mist_far_rgb,
        (t * 0.08 * wind) as f32 + 0.4,
        22,
        160,
        min_y,
        max_y,
    );
    if is_misty && is_tall {
        fb.blit_mist_translucent_clamped(
            mist_tall_sheet,
            mist_f0,
            ox + 26 + mist_d1,
            base_y + 38,
            0.78,
            tod,
            false,
            false,
            ox,
            base_y,
            WATER_Y + 2,
        );
        fb.blit_mist_translucent_clamped(
            mist_tall_sheet,
            mist_f1,
            ox + 78 - mist_d1,
            base_y + 36,
            0.74,
            tod,
            true,
            false,
            ox,
            base_y,
            WATER_Y + 2,
        );
    }

    // -------------------------------------------------------------------------
    // Plane 2 — Far Frosted Valley Treeline + SILKY MIST PLANE #2
    // -------------------------------------------------------------------------
    let trees_sheet = assets.get("scenery_frostpine_trees");
    if is_misty && is_tall {
        fb.blit_sprite_aerial_haze(trees_sheet, 0, ox, base_y, tod, 0.58);
    } else {
        blit_clipped(fb, trees_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);
    }

    // MIST PLANE #2: Soft drifting mid-valley fog ribbon separating Far Treeline from Mid Grove
    blend_mist_band_clipped(
        fb,
        ox,
        base_y,
        59,
        78,
        (0.46 * mist_mult).min(0.60),
        mist_mid_rgb,
        -(t * 0.11 * wind) as f32 + 2.1,
        18,
        162,
        min_y,
        max_y,
    );
    if is_misty && is_tall {
        fb.blit_mist_translucent_clamped(
            mist_low_sheet,
            mist_f1,
            ox + 44 + mist_d2,
            base_y + 54,
            0.66,
            tod,
            false,
            false,
            ox,
            base_y,
            WATER_Y + 3,
        );
    }

    // -------------------------------------------------------------------------
    // Plane 3 — Midground Misty Spruce Grove & Far Center Islet + SILKY MIST PLANE #3
    // -------------------------------------------------------------------------
    let mid_sheet = assets.get("scenery_frostpine_mid");
    blit_clipped(fb, mid_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);

    // Depth-1 Background Snowfall falling BETWEEN midground pines and foreground hero pines!
    if is_heavy_snow {
        let back_snow = if is_night {
            palette::RIVER_SHALLOW
        } else {
            palette::WATER_FOAM
        };
        for i in 0..28usize {
            let seed = i as f64;
            let prog = (t * (0.16 + (i % 3) as f64 * 0.03) + seed * 0.137) % 1.0;
            let ly = (18.0 + prog * 64.0) as i32;
            let lx = (20 + ((i as i32 * 23) % 140)) - (prog * 14.0).round() as i32
                + ((t * 1.6 + seed * 2.1).sin() * 3.0).round() as i32;
            let px = ox + lx;
            let py = base_y + ly;
            if (16..164).contains(&lx) && py >= min_y && py < max_y {
                let idx = ((py as u32 * fb.width + px as u32) * 4) as usize;
                if idx + 3 < fb.pixels.len() && fb.pixels[idx + 3] == 255 {
                    put_clipped(fb, px, py, back_snow, min_y, max_y);
                }
            }
        }
    }

    // MIST PLANE #3: Silky translucent mist rolling gently behind near hero pine trunks!
    blend_mist_band_clipped(
        fb,
        ox,
        base_y,
        65,
        81,
        (0.44 * mist_mult).min(0.56),
        mist_near_rgb,
        (t * 0.14 * wind) as f32 + 4.3,
        14,
        166,
        min_y,
        max_y,
    );
    if is_misty {
        if base_y + 56 >= min_y {
            fb.blit_mist_translucent_clamped(
                mist_low_sheet,
                mist_f0,
                ox + 16 + mist_d3,
                base_y + 56,
                0.62,
                tod,
                false,
                false,
                ox,
                base_y,
                WATER_Y + 5,
            );
            fb.blit_mist_translucent_clamped(
                mist_low_sheet,
                mist_f1,
                ox + 84 - mist_d3,
                base_y + 58,
                0.58,
                tod,
                true,
                false,
                ox,
                base_y,
                WATER_Y + 5,
            );
        }
    }

    // -------------------------------------------------------------------------
    // Plane 4A — Ultra-Lush Overlapping Hero Snow Spruces & Right Windswept Pine
    // -------------------------------------------------------------------------
    let hero_sheet = assets.get("scenery_frostpine_hero");
    blit_clipped(fb, hero_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);

    // -------------------------------------------------------------------------
    // Layer 5 — Real-Time Rippled Mirror-Lake Reflections (Organic Floating Cove Basin!)
    // -------------------------------------------------------------------------
    let (water_top_col, water_bot_col, sky_ref_col, glint_col) = match tod {
        TimeOfDay::Morning => (
            rgb(palette::RIVER_MID),
            rgb(palette::RIVER_SHALLOW),
            rgb(palette::CREAM_PAPER),
            palette::CREAM_PAPER,
        ),
        TimeOfDay::Day => (
            rgb(palette::RIVER_MID),
            rgb(palette::RIVER_SHALLOW),
            rgb(palette::WATER_FOAM),
            palette::WATER_FOAM,
        ),
        TimeOfDay::Evening => (
            rgb(palette::RIVER_DEEP),
            rgb(palette::DENIM_COZY),
            rgb(palette::PEACH_SKIN),
            palette::SAND_HIGHLIGHT,
        ),
        TimeOfDay::Night => (
            rgb(palette::INK_PLUM),
            rgb(palette::RIVER_DEEP),
            rgb(palette::RIVER_DEEP),
            palette::RIVER_SHALLOW,
        ),
    };

    // Snapshot upper reflected scenery cleanly so mirror reflections work identically in both
    // Peek (180x135) and cropped Expanded (180x90) modes!
    let mut upper_rgb = [[0u8; 3]; (MIN_W as usize) * (WATER_Y as usize + 1)];
    let mut upper_opaque = [false; (MIN_W as usize) * (WATER_Y as usize + 1)];
    let sample_from_fb = is_tall;
    if sample_from_fb {
        for ly in 0..=WATER_Y {
            let py = base_y + ly;
            if py < min_y || py >= max_y {
                continue;
            }
            for lx in 0..MIN_W as i32 {
                let px = ox + lx;
                if px >= 0 && px < fb.width as i32 && py >= 0 && py < fb.height as i32 {
                    let idx = ((py as u32 * fb.width + px as u32) * 4) as usize;
                    if fb.pixels[idx + 3] == 255 {
                        let ui = (ly as usize) * (MIN_W as usize) + (lx as usize);
                        upper_rgb[ui] = [fb.pixels[idx], fb.pixels[idx + 1], fb.pixels[idx + 2]];
                        upper_opaque[ui] = true;
                    }
                }
            }
        }
    } else {
        // Cropped Expanded mode: compose from hero -> mid -> far sprite pixels for true reflection!
        for ly in 0..=WATER_Y {
            for lx in 0..MIN_W as i32 {
                let p = {
                    let h_px = hero_sheet.pixel_in_frame(0, lx as u32, ly as u32);
                    if h_px[3] == 255 {
                        h_px
                    } else {
                        let m_px = mid_sheet.pixel_in_frame(0, lx as u32, ly as u32);
                        if m_px[3] == 255 {
                            m_px
                        } else {
                            let tr_px = trees_sheet.pixel_in_frame(0, lx as u32, ly as u32);
                            if tr_px[3] == 255 {
                                tr_px
                            } else {
                                far_sheet.pixel_in_frame(0, lx as u32, ly as u32)
                            }
                        }
                    }
                };
                if p[3] == 255 {
                    let tinted = apply_time_tint(p, tod);
                    let ui = (ly as usize) * (MIN_W as usize) + (lx as usize);
                    upper_rgb[ui] = rgb(tinted);
                    upper_opaque[ui] = true;
                }
            }
        }
    }

    for ly in (WATER_Y + 1)..(FROSTPINE_FULL_H as i32 - 2) {
        let py = base_y + ly;
        if py < min_y || py >= max_y {
            continue;
        }
        let dy = ly - WATER_Y;
        let depth_t = (dy as f32 / (FROSTPINE_FULL_H as f32 - 2.0 - WATER_Y as f32)).clamp(0.0, 1.0);
        let (x0, x1) = organic_cove_bounds(ly);
        let src_y = (WATER_Y - ((dy as f32) * 0.85).round() as i32).clamp(0, WATER_Y);
        let wave_dx = ((dy as f64 * 0.52 - t * 2.6 * wind).sin() * (1.2 + dy as f64 * 0.035)).round() as i32;
        let base_col = lerp_rgb(water_top_col, water_bot_col, depth_t);

        for lx in x0.max(2)..x1.min(MIN_W as i32 - 2) {
            let bot_lim = organic_bottom_y(lx);
            if ly > bot_lim {
                continue;
            }
            let dist_edge = (lx - x0).min(x1 - 1 - lx).min(bot_lim - ly);
            if dist_edge == 0 && (lx + ly) % 3 == 0 {
                continue; // Delicate feathery pixel breakup along the curved floating water rim!
            }
            let col_rgb = if dist_edge <= 1 && ly > WATER_Y + 6 {
                rgb(glint_col)
            } else {
                let rx = (lx + wave_dx).clamp(0, MIN_W as i32 - 1);
                let ui = (src_y as usize) * (MIN_W as usize) + (rx as usize);
                if upper_opaque[ui] {
                    let mix = if dy < 24 { 0.46 } else { 0.32 };
                    lerp_rgb(base_col, upper_rgb[ui], mix)
                } else {
                    let mix = 0.24 + 0.22 * depth_t;
                    lerp_rgb(base_col, sky_ref_col, mix)
                }
            };
            fb.put_pixel(ox + lx, py, [col_rgb[0], col_rgb[1], col_rgb[2], 255]);
        }
    }

    // Crisp animated glassy horizontal winter water glints (clamped strictly inside organic cove!)
    let glint_rows: [(i32, i32, i32, f64); 6] = [
        (88, 60, 24, 0.0),
        (95, 56, 32, 1.3),
        (104, 62, 38, 2.4),
        (113, 52, 42, 3.7),
        (120, 66, 32, 4.9),
        (125, 76, 20, 0.8),
    ];
    for &(ry, rx0, rw, ph) in &glint_rows {
        let (bx0, bx1) = organic_cove_bounds(ry);
        let drift = ((t * 1.1 + ph).sin() * 2.5).round() as i32;
        let sx0 = (rx0 + drift).max(bx0 + 4);
        let sx1 = (rx0 + drift + rw).min(bx1 - 4);
        for lx in sx0..sx1 {
            if ry <= organic_bottom_y(lx) - 2 {
                blend_clipped(fb, ox + lx, base_y + ry, rgb(glint_col), 0.55, min_y, max_y);
            }
        }
    }

    // Subtle river-mouth mist kissing the upper water surface!
    blend_mist_band_clipped(
        fb,
        ox,
        base_y,
        75,
        87,
        (0.32 * mist_mult).min(0.46),
        mist_near_rgb,
        (t * 0.10 * wind) as f32 + 5.6,
        60,
        138,
        min_y,
        max_y,
    );

    // -------------------------------------------------------------------------
    // Plane 4B — Organic Curved Snowbanks, Golden Reeds, 3D Boulders, Cedar Log & Frosted FG Reeds
    // -------------------------------------------------------------------------
    let fg_sheet = assets.get("scenery_frostpine_fg");
    blit_clipped(fb, fg_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);

    // Soft vertical reflections of right-bank golden reeds & undercuts in the water
    let undercut_col = if is_night {
        rgb(palette::INK_PLUM)
    } else {
        rgb(palette::RIVER_DEEP)
    };
    let reed_ref_col = tint_rgb(rgb(palette::CEDAR_BASE), tod);
    for lx in (106..166).step_by(2) {
        let len = 4 + ((lx * 7) % 5);
        for k in 1..=len {
            let ry = 104 + k;
            let (bx0, bx1) = organic_cove_bounds(ry);
            if ry < organic_bottom_y(lx) - 1 && lx >= bx0 + 2 && lx <= bx1 - 2 {
                let c = if k <= 3 && lx % 4 == 0 {
                    reed_ref_col
                } else {
                    undercut_col
                };
                blend_clipped(fb, ox + lx, base_y + ry, c, 0.55, min_y, max_y);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Layer 6A — Live Rising Warm Spring Steam (Behind Capybara)
    // -------------------------------------------------------------------------
    for &(sx, sy, rx, ry, ph) in &[
        (36i32, 91i32, 13i32, 5i32, 0.0f64),
        (53, 86, 14, 6, 1.8),
        (76, 91, 14, 5, 3.4),
        (94, 86, 11, 4, 4.9),
    ] {
        let lift = ((t * 0.42 + ph).sin() * 1.5).round() as i32;
        let drift = ((t * 0.30 + ph).cos() * 1.5).round() as i32;
        blend_mist_puff_clipped(
            fb,
            ox + sx + drift,
            base_y + sy - lift,
            rx,
            ry,
            (0.30 * mist_mult).min(0.44),
            mist_near_rgb,
            min_y,
            max_y,
        );
    }

    // -------------------------------------------------------------------------
    // Layer 6B — Warm Flickering Camp Lantern + Equipped Dock Decor + Si Kodock
    // -------------------------------------------------------------------------
    let lan_x = ox + 140;
    let lan_y = base_y + 89;
    let flicker = (0.90 + 0.10 * (t * 5.6).sin()) as f32;
    let (lan_rad, lan_alpha) = match tod {
        TimeOfDay::Night => (22.0f32, 0.52f32 * flicker),
        TimeOfDay::Evening => (16.0, 0.34 * flicker),
        _ => (9.0, 0.16 * flicker),
    };
    blend_radial_glow_clipped(
        fb,
        lan_x + 3,
        lan_y + 5,
        lan_rad,
        rgb(palette::AMBER_GOLD),
        lan_alpha,
        min_y,
        max_y,
    );
    blend_radial_glow_clipped(
        fb,
        lan_x + 3,
        lan_y + 4,
        lan_rad * 0.45,
        rgb(palette::HONEY_GLOW),
        lan_alpha * 0.85,
        min_y,
        max_y,
    );

    // Crisp 6x9 wooden camp lantern beside the cedar log seat
    for dy in 0..8 {
        for dx in 0..6 {
            put_clipped(fb, lan_x + dx, lan_y + dy, palette::INK_PLUM, min_y, max_y);
        }
    }
    for dy in 1..7 {
        for dx in 1..5 {
            put_clipped(fb, lan_x + dx, lan_y + dy, palette::BARK_DARK, min_y, max_y);
        }
    }
    let flame_col = if matches!(tod, TimeOfDay::Night | TimeOfDay::Evening) || ((t * 4.0) as usize) % 2 == 0 {
        palette::HONEY_GLOW
    } else {
        palette::AMBER_GOLD
    };
    for dy in 2..6 {
        for dx in 1..5 {
            put_clipped(fb, lan_x + dx, lan_y + dy, flame_col, min_y, max_y);
        }
    }
    put_clipped(fb, lan_x + 2, lan_y + 3, palette::CREAM_PAPER, min_y, max_y);
    for dx in 1..5 {
        put_clipped(fb, lan_x + dx, lan_y - 1, palette::CEDAR_BASE, min_y, max_y);
    }
    put_clipped(fb, lan_x + 2, lan_y - 2, palette::INK_PLUM, min_y, max_y);
    put_clipped(fb, lan_x + 3, lan_y - 2, palette::INK_PLUM, min_y, max_y);

    // Shimmering warm camp lantern reflection in Evening/Night water!
    if matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
        let ref_a = if is_night { 0.85 } else { 0.48 };
        for r in 0..6i32 {
            let ry = 109 + r * 4;
            let rw = (11 - r).max(2);
            let ox_r = ((r as f64 * 1.3 + t * 2.4).sin() * 1.8).round() as i32;
            let (bx0, bx1) = organic_cove_bounds(ry);
            let cx_l = 142 + ox_r;
            let sx0 = (cx_l - rw / 2).max(bx0 + 2);
            let sx1 = (cx_l + rw / 2).min(bx1 - 2);
            for lx in sx0..sx1 {
                if ry < organic_bottom_y(lx) - 1 {
                    let is_core = (lx - cx_l).abs() <= (rw / 4).max(1);
                    let col = if is_core {
                        rgb(palette::HONEY_GLOW)
                    } else {
                        rgb(palette::AMBER_GOLD)
                    };
                    blend_clipped(fb, ox + lx, base_y + ry, col, ref_a * flicker, min_y, max_y);
                }
            }
        }
    }

    // Equipped Dock Decor perched cleanly on the snowy right bank beside the lantern
    if base_y + 82 >= min_y {
        draw_equipped_dock_decor(
            fb,
            assets,
            &state.save.equipped_decor,
            ox + 150,
            base_y + 82,
            t,
            wind,
            tod,
        );
    }

    // Clickable Si Kodock perched cozily on the snowy left bank edge when visiting!
    if let Some(frog) = state.wildlife.frog {
        let (_, raw_fy, f_frame, flip_x) = frog.render_pose();
        let hop_dy = (raw_fy - 42).clamp(-10, 2);
        let frog_sheet = assets.get("fx_frog");
        let fx = ox + 71;
        let fy = base_y + 73 + hop_dy;
        blit_clipped(fb, frog_sheet, f_frame, fx, fy, Some(tod), flip_x, min_y, max_y);
        if frog.is_clickable() {
            if ((t * 4.0) as usize) % 2 == 0 {
                put_clipped(fb, fx + 7, fy - 1, palette::HONEY_GLOW, min_y, max_y);
                put_clipped(fb, fx + 8, fy - 2, palette::CREAM_PAPER, min_y, max_y);
            }
            hits.push(HitRect::new(fx - 2, fy - 2, 20, 20, UiAction::ClickFrog));
        }
    }

    // -------------------------------------------------------------------------
    // Layer 6C — REAL Bank-Seated Paper-Doll Angler + Separated Rod Lv.1-5 + Bobber
    // (Seated on the right snowy cedar log — NO boat sprite, Boat Lv luck applies passively!)
    // -------------------------------------------------------------------------
    let (char_fps, rod_state_base, rod_behind, rod_tip_local) = match &state.fishing.phase {
        FishingPhase::BreakCoffee => (3.0, 16usize, true, None),
        FishingPhase::Casting => {
            let f = ((state.fishing.phase_elapsed * 8.0) as usize).min(3);
            let tip = match f {
                0 => (28, 4),
                1 => (7, 2),
                2 => (1, 17),
                _ => (1, 11),
            };
            (8.0, 4usize, false, Some(tip))
        }
        FishingPhase::Waiting => {
            let f = ((t * 4.0) as usize) % 4;
            let tip = match f {
                1 | 3 => (1, 9),
                _ => (1, 8),
            };
            (4.0, 0usize, false, Some(tip))
        }
        FishingPhase::Reeling => {
            let f = ((t * 8.0) as usize) % 4;
            let tip = match f {
                0 => (2, 10),
                1 => (3, 7),
                2 => (2, 11),
                _ => (3, 8),
            };
            (8.0, 8usize, false, Some(tip))
        }
        FishingPhase::Caught { .. } => {
            let f = ((t * 6.0) as usize) % 4;
            let tip = match f {
                1 | 2 => (3, 1),
                _ => (3, 2),
            };
            (6.0, 12usize, false, Some(tip))
        }
    };
    let char_frame = match &state.fishing.phase {
        FishingPhase::Casting => ((state.fishing.phase_elapsed * 8.0) as usize).min(3),
        _ => ((t * char_fps) as usize) % 4,
    };

    let rod_sprite_id = &state.cfg.rod_for_level(state.save.rod_level).sprite_id;
    let rod_sheet = assets.get(rod_sprite_id);
    let rod_frame = rod_state_base + (char_frame % 4);

    let char_x = ox + 114;
    let char_y = base_y + 65;

    if rod_behind {
        blit_clipped(fb, rod_sheet, rod_frame, char_x, char_y, Some(tod), false, min_y, max_y);
    }
    let appearance = state.angler_appearance();
    wardrobe_gfx::render_angler_paperdoll(
        fb,
        assets,
        &appearance,
        &state.fishing.phase,
        char_frame,
        char_x,
        char_y,
        1,
        Some(tod),
    );
    if !rod_behind {
        blit_clipped(fb, rod_sheet, rod_frame, char_x, char_y, Some(tod), false, min_y, max_y);
    }

    // Fishing line, custom bobber & water ripple rings extending LEFT into the center winter stream
    let bobber_x = ox + 84;
    let bobber_y = base_y + 104;
    if let Some((tip_dx, tip_dy)) = rod_tip_local {
        let line_x0 = char_x + tip_dx;
        let line_y0 = char_y + tip_dy;
        let show_bobber = matches!(
            state.fishing.phase,
            FishingPhase::Waiting | FishingPhase::Reeling | FishingPhase::Casting
        );
        if show_bobber {
            let bob_dy = if state.fishing.is_biting() {
                ((t * 14.0).sin() * 2.0).round() as i32
            } else {
                ((t * 2.4).sin() * 1.0).round() as i32
            };
            let by_live = bobber_y + bob_dy;
            let line_col = if is_night {
                palette::WATER_FOAM
            } else {
                palette::CREAM_PAPER
            };
            draw_line_clipped(fb, line_x0, line_y0, bobber_x + 3, by_live + 2, line_col, min_y, max_y);
            if by_live >= min_y && by_live + 8 <= max_y {
                let b_frame = ((t * 3.0) as usize) % 2;
                draw_equipped_bobber(
                    fb,
                    assets,
                    &state.save.equipped_bobber,
                    b_frame,
                    bobber_x,
                    by_live,
                    tod,
                );
            }
            for dx in [-4, -3, 3, 4] {
                blend_clipped(fb, bobber_x + 4 + dx, by_live + 6, rgb(palette::WATER_FOAM), 0.56, min_y, max_y);
            }
            if state.fishing.phase == FishingPhase::Reeling || state.fishing.is_biting() {
                let sf = ((t * 10.0) as usize) % 4;
                blit_clipped(
                    fb,
                    assets.get("vfx_splash"),
                    sf,
                    bobber_x - 4,
                    by_live - 3,
                    None,
                    false,
                    min_y,
                    max_y,
                );
            }
        }
    }

    // Feature 27: Cozy Room Multiplayer — Render up to 3 Guests + local speech/emote bubbles!
    crate::renderer::multiplayer::render_room_guests(
        fb,
        assets,
        state,
        crate::core::biome::BiomeId::FrostpineValley,
        ox,
        base_y,
        min_y,
        max_y,
        tod,
    );
    crate::renderer::multiplayer::render_local_chat_and_emote(
        fb,
        state,
        char_x,
        char_y,
        ox,
        min_y,
        max_y,
    );

    // -------------------------------------------------------------------------
    // Layer 6D — Pettable Winter Wildlife: Capybara Yuzu, Shima-Enaga & Winter Ducks!
    // -------------------------------------------------------------------------
    // 1. Pettable Soaking Capybara with Golden Yuzu (left warm spring pocket!)
    let capy_sheet = assets.get("wildlife_snow_capybara");
    let capy_frame = if state.frost_capybara_react_timer > 0.0 {
        if ((t * 7.0) as usize) % 2 == 0 { 1 } else { 3 }
    } else {
        let cycle = (t * 0.9) as usize % 8;
        match cycle {
            0..=2 => 0,
            3..=4 => 1,
            5..=6 => 2,
            _ => 3,
        }
    };
    let capy_hop = if state.frost_capybara_react_timer > 2.0 { -1 } else { 0 };
    let capy_px = ox + 35;
    let capy_py = base_y + 90 + capy_hop;
    blit_clipped(fb, capy_sheet, capy_frame, capy_px, capy_py, Some(tod), false, min_y, max_y);
    if !state.meeting_stealth_active {
        let hit_y = capy_py.max(min_y);
        let hit_h = (capy_py + 16).min(max_y) - hit_y;
        if hit_h > 4 {
            hits.push(HitRect::new(
                capy_px,
                hit_y,
                20,
                hit_h,
                UiAction::PetFrostCapybara,
            ));
        }
        if state.frost_capybara_react_timer > 0.0 {
            draw_pet_heart_clipped(
                fb,
                capy_px + 10,
                capy_py - 4,
                state.frost_capybara_react_timer,
                min_y,
                max_y,
            );
        }
    }

    // 2. Pettable Plump White Shima-Enaga Snow Fairy Bird (perched on right alpine pine!)
    let bird_sheet = assets.get("wildlife_shima_enaga");
    let bird_frame = if state.frost_bird_react_timer > 0.0 {
        if ((t * 9.0) as usize) % 2 == 0 { 3 } else { 2 }
    } else {
        let cycle = (t * 1.1) as usize % 8;
        match cycle {
            0..=3 => 0,
            4..=5 => 1,
            6 => 2,
            _ => 3,
        }
    };
    let bird_hop = if state.frost_bird_react_timer > 1.85 {
        -2
    } else if state.frost_bird_react_timer > 1.55 {
        -1
    } else {
        0
    };
    let bird_px = ox + 135;
    let bird_py = base_y + 31 + bird_hop;
    blit_clipped(fb, bird_sheet, bird_frame, bird_px, bird_py, Some(tod), false, min_y, max_y);
    if !state.meeting_stealth_active && bird_py + 12 >= min_y && bird_py < max_y {
        let hit_y = bird_py.max(min_y);
        let hit_h = (bird_py + 12).min(max_y) - hit_y;
        if hit_h > 4 {
            hits.push(HitRect::new(
                bird_px - 1,
                hit_y,
                16,
                hit_h,
                UiAction::PetFrostBird,
            ));
        }
        if state.frost_bird_react_timer > 0.0 {
            draw_pet_heart_clipped(
                fb,
                bird_px + 7,
                bird_py - 4,
                state.frost_bird_react_timer,
                min_y,
                max_y,
            );
        }
    }

    // 3. Two Cozy Gliding Winter Ducks paddling gently in the center mirror stream
    let duck_sheet = assets.get("wildlife_winter_duck");
    let duck_f = ((t * 2.4) as usize) % duck_sheet.frames.max(1);
    let d1_dx = ((t * 0.42).sin() * 5.0).round() as i32;
    let d1_flip = (t * 0.42).cos() < 0.0;
    let d2_dx = ((t * 0.36 + 1.8).sin() * 4.0).round() as i32;
    let d2_flip = (t * 0.36 + 1.8).cos() >= 0.0;
    blit_clipped(fb, duck_sheet, duck_f, ox + 64 + d1_dx, base_y + 109, Some(tod), d1_flip, min_y, max_y);
    blit_clipped(
        fb,
        duck_sheet,
        (duck_f + 2) % duck_sheet.frames.max(1),
        ox + 78 + d2_dx,
        base_y + 111,
        Some(tod),
        d2_flip,
        min_y,
        max_y,
    );

    // 4. Delicate Rising Foreground Steam Wisps curling above Capybara's warm spring pocket
    for &(sx, sy, rx, ry, ph) in &[(45i32, 82i32, 8i32, 3i32, 0.7f64), (32, 86, 7, 3, 2.3), (59, 81, 7, 3, 4.1)] {
        let lift = ((t * 0.55 + ph).sin() * 1.5).round() as i32;
        blend_mist_puff_clipped(
            fb,
            ox + sx,
            base_y + sy - lift,
            rx,
            ry,
            if is_misty { 0.34 } else { (0.24 * mist_mult).min(0.36) },
            mist_near_rgb,
            min_y,
            max_y,
        );
    }

    // 5. MIST PLANE #4: Silky Cozy Riverbank-style translucent foreground wisps gliding slowly over
    //    the shoreline & water (calm 1-3 px/sec drift, silky 0.44..0.52 opacity so details glow through!)
    if is_misty {
        if base_y + 72 >= min_y {
            fb.blit_mist_translucent_clamped(
                mist_wisp_sheet,
                mist_f0,
                ox + 14 + mist_d4,
                base_y + 74,
                0.50,
                tod,
                false,
                false,
                ox,
                base_y,
                124,
            );
            fb.blit_mist_translucent_clamped(
                mist_low_sheet,
                mist_f1,
                ox + 56 - mist_d4,
                base_y + 82,
                0.46,
                tod,
                true,
                false,
                ox,
                base_y,
                124,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp_sheet,
                mist_f1,
                ox + 114 + mist_d3,
                base_y + 78,
                0.48,
                tod,
                true,
                false,
                ox,
                base_y,
                124,
            );
        }
        if base_y + 104 >= min_y {
            fb.blit_mist_translucent_clamped(
                mist_wisp_sheet,
                mist_f0,
                ox + 36 - mist_d3,
                base_y + 106,
                0.44,
                tod,
                false,
                false,
                ox,
                base_y,
                126,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp_sheet,
                mist_f1,
                ox + 98 + mist_d4,
                base_y + 108,
                0.44,
                tod,
                true,
                false,
                ox,
                base_y,
                126,
            );
        }
    }

    // -------------------------------------------------------------------------
    // Layer 7 — Living Alpine Snowfall (Gentle Flurries OR Heavy Cozy Snowfall in CozyRain!)
    // -------------------------------------------------------------------------
    let snow_col = if is_night {
        palette::WATER_FOAM
    } else {
        palette::CREAM_PAPER
    };
    let snow_soft = if is_night {
        palette::RIVER_SHALLOW
    } else {
        palette::WATER_FOAM
    };

    if is_heavy_snow {
        // Cool overcast storm atmosphere tint across the mid-lower scene so snowflakes pop crisply
        blend_mist_band_clipped(
            fb,
            ox,
            base_y,
            22,
            92,
            if is_night { 0.18 } else { 0.24 },
            if is_night {
                rgb(palette::RIVER_DEEP)
            } else {
                rgb(palette::RIVER_SHALLOW)
            },
            (t * 0.65) as f32,
            10,
            170,
            min_y,
            max_y,
        );

        let flake_shadow = if is_night {
            palette::RIVER_MID
        } else {
            palette::RIVER_SHALLOW
        };

        // Depth-2: 64 brisk mid-air slanted snowflakes swirling steadily across storm sky, pines & stream
        for i in 0..64usize {
            let seed = i as f64;
            let speed = 0.26 + (i % 5) as f64 * 0.045;
            let prog = (t * speed * wind + seed * 0.117) % 1.0;
            let ly = (10.0 + prog * 119.0) as i32;
            let slant = -(prog * 26.0 * wind);
            let sway = (t * 2.1 + seed * 2.7).sin() * 4.5;
            let lx = ((10 + ((i as i32 * 23) % 160)) + (slant + sway).round() as i32).rem_euclid(160) + 10;
            let px = ox + lx;
            let py = base_y + ly;
            if (8..172).contains(&lx) && py >= min_y && py < max_y && py < base_y + organic_bottom_y(lx) {
                let idx = ((py as u32 * fb.width + px as u32) * 4) as usize;
                let on_scene = idx + 3 < fb.pixels.len() && fb.pixels[idx + 3] == 255;
                if on_scene || (ly > 14 && ly < 84 && (18..162).contains(&lx)) {
                    put_clipped(fb, px, py, if i % 3 == 0 { snow_soft } else { snow_col }, min_y, max_y);
                    // Wind-slanted 2px snow streak on fast flakes!
                    if i % 2 == 0 && py > min_y {
                        put_clipped(fb, px + 1, py - 1, snow_soft, min_y, max_y);
                    }
                }
            }
        }

        // Depth-3: 28 plump fluffy 2x2 & delicate '+' foreground snowflakes drifting right across camera!
        for i in 0..28usize {
            let seed = i as f64 + 7.3;
            let speed = 0.32 + (i % 4) as f64 * 0.055;
            let prog = (t * speed * wind + seed * 0.163) % 1.0;
            let ly = (12.0 + prog * 116.0) as i32;
            let slant = -(prog * 32.0 * wind);
            let sway = (t * 2.4 + seed * 3.1).sin() * 5.5;
            let lx = ((12 + ((i as i32 * 29) % 156)) + (slant + sway).round() as i32).rem_euclid(156) + 12;
            let px = ox + lx;
            let py = base_y + ly;
            if (10..169).contains(&lx) && py >= min_y + 1 && py + 2 < max_y && py < base_y + organic_bottom_y(lx) - 1 {
                let idx = ((py as u32 * fb.width + px as u32) * 4) as usize;
                let on_scene = idx + 3 < fb.pixels.len() && fb.pixels[idx + 3] == 255;
                if on_scene || (ly > 18 && ly < 82 && (22..158).contains(&lx)) {
                    if i % 3 == 0 {
                        // Delicate 3x3 crisp '+' winter snowstar with subtle icy under-rim!
                        put_clipped(fb, px, py, snow_col, min_y, max_y);
                        put_clipped(fb, px - 1, py, snow_soft, min_y, max_y);
                        put_clipped(fb, px + 1, py, snow_soft, min_y, max_y);
                        put_clipped(fb, px, py - 1, snow_soft, min_y, max_y);
                        put_clipped(fb, px, py + 1, flake_shadow, min_y, max_y);
                    } else {
                        // Plump 2x2 fluffy snowfall cluster (pops cleanly even over snowbanks!)
                        put_clipped(fb, px, py, snow_col, min_y, max_y);
                        put_clipped(fb, px + 1, py, snow_col, min_y, max_y);
                        put_clipped(fb, px, py + 1, snow_soft, min_y, max_y);
                        put_clipped(fb, px + 1, py + 1, flake_shadow, min_y, max_y);
                    }
                }
            }
        }

        // Gentle icy water dimple ripples where heavy snowflakes land on the mirror stream
        for i in 0..6i32 {
            let phase_r = ((t * 1.75) + (i as f64) * 0.23) % 1.0;
            let sx = 40 + i * 18 + ((i * 7) % 7);
            let sy = WATER_Y + 16 + (i % 3) * 10;
            let r_outer = 1 + (phase_r * 3.8) as i32;
            for dx in [-r_outer, r_outer] {
                blend_clipped(fb, ox + sx + dx, base_y + sy, rgb(palette::WATER_FOAM), 0.72, min_y, max_y);
            }
            if phase_r < 0.30 {
                put_clipped(fb, ox + sx, base_y + sy, snow_col, min_y, max_y);
            }
        }
    } else {
        // Calm gentle alpine flurries (Sunny / Breezy / Misty)
        let snow_count = match weather {
            WeatherKind::Breezy => 24usize,
            WeatherKind::Misty => 18,
            _ => 14,
        };
        for i in 0..snow_count {
            let seed = i as f64;
            let speed = 0.10 + (i % 4) as f64 * 0.025;
            let prog = (t * speed * wind + seed * 0.173) % 1.0;
            let ly = (14.0 + prog * 112.0) as i32;
            let sway = (t * 1.4 + seed * 2.3).sin() * (4.0 * wind);
            let lx = (18 + ((i as i32 * 29) % 144)) + sway.round() as i32;
            let px = ox + lx;
            let py = base_y + ly;
            if px >= ox + 8
                && px < ox + MIN_W as i32 - 8
                && py >= min_y
                && py < max_y
                && py < base_y + organic_bottom_y(lx)
            {
                let idx = ((py as u32 * fb.width + px as u32) * 4) as usize;
                let on_scene = idx + 3 < fb.pixels.len() && fb.pixels[idx + 3] == 255;
                if on_scene || (ly > 24 && ly < 78 && (24..156).contains(&lx)) {
                    put_clipped(fb, px, py, if i % 3 == 0 { snow_col } else { snow_soft }, min_y, max_y);
                }
            }
        }
    }

    // CozyRiver Frenzy subtle icy-gold aurora sparkles over water
    if frenzy {
        for i in 0..5i32 {
            let ph = t * 2.2 + i as f64 * 1.3;
            let sx = ox + 52 + i * 18 + (ph.sin() * 4.0) as i32;
            let sy = base_y + 92 + ((ph * 1.4).cos() * 6.0) as i32;
            put_clipped(fb, sx, sy, palette::HONEY_GLOW, min_y, max_y);
        }
    }

    // Organic tapered 4px bottom focus progress bar (x = 24..156 so corners stay rounded & non-boxy!)
    let bar_x = ox + 24;
    let bar_w = 132;
    let bar_y = oy + view_h - 4;
    fb.fill_rect(bar_x, bar_y, bar_w, 4, palette::INK_PLUM);
    fb.fill_rect(bar_x + 1, bar_y + 1, bar_w - 2, 2, palette::DEEP_SLATE);
    let fill_col = if !state.timer.running {
        palette::MUTED_STONE
    } else if state.timer.is_on_break() {
        palette::AMBER_GOLD
    } else {
        palette::SAGE_LEAF
    };
    let ratio = state.timer.progress_ratio(&state.cfg);
    let inner_w = bar_w - 2;
    let fill_w = ((inner_w as f64) * ratio).round() as i32;
    if fill_w > 0 {
        fb.fill_rect(bar_x + 1, bar_y + 1, fill_w.min(inner_w), 2, fill_col);
    }

    // Shared overlays: Quick-Hook !, Manual Break Cast, Catch Celebration, FRENZY!, Haul Card & Peek Toolbar!
    render_diorama_overlays(
        fb,
        assets,
        state,
        ox,
        oy,
        view_h,
        char_x,
        char_y,
        bobber_x,
        bobber_y,
        hits,
        allow_peek_toolbar,
    );
}
