//! Dedicated animated tall diorama renderer for Biome 4: Maple Vale (*Lembah Maple*).
//!
//! Renders the approved V4 Asymmetrical Open-Left -> Soaring Autumn Hillside Village (`180x135`
//! in Peek Mode, or smoothly cropped to the lower `180x90` lakeside slice in `360x240` Expanded
//! Mode), complete with:
//! - True real-time rippled Mirror Autumn Lake reflections of the hillside village & trees
//! - Roaming autumn wildlife: strolling & drinking Stag Deer, trotting Red Fox, gliding Mallard Duck
//! - Live Paper-Doll Angler, Boat Lv.1-3, Separated Rods Lv.1-5, Custom Bobbers & Quick-Hook
//! - Crackling stone-ringed lakeside campfire, rising woodsmoke, clickable Si Kodock & Dock Decor
//! - CPU "Shader-Style" Evening/Night glowing multi-paned village windows, golden lake reflections,
//!   warm campfire radial glow, valley mist, tumbling autumn leaves & double-ring CozyRain ripples
//! - 100% strict hard binary outer window alpha (`0` or `255`) & non-boxy organic floating edges.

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

pub const MAPLE_FULL_H: u32 = 135;
const WATER_Y: i32 = 93;

/// Glowing village window anchors `(lx, ly, is_lakeside)` in `180x135` local coordinates.
const VILLAGE_WINDOWS: &[(i32, i32, bool)] = &[
    // Alpine bell-spire tower (upper right)
    (134, 42, false),
    // Upper-mid half-timbered red-roofed cottage (x=94, y=50)
    (98, 54, false),
    (110, 54, false),
    // Mid-slope right cottage (x=124, y=58)
    (128, 62, false),
    (138, 62, false),
    // Center-left waterfront timber cottage (x=66, y=75)
    (70, 79, true),
    (77, 79, true),
    (85, 79, true),
    (70, 85, true),
    (85, 85, true),
    // Hero right 2-story timber lodge (x=106, y=71) + gable attic dormer
    (114, 69, true),
    (110, 75, true),
    (117, 75, true),
    (135, 75, true),
    (110, 81, true),
    (135, 81, true),
    // Right cream-plaster side wing (x=140, y=77)
    (147, 81, true),
    (147, 87, true),
];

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

#[inline]
fn organic_cove_bounds(y: i32) -> (i32, i32) {
    let yf = y as f32;
    let wob = 1.8 * (yf * 0.23).sin() + 1.0 * (yf * 0.51).cos();
    let (left, right) = if y < WATER_Y {
        (18.0f32, 165.0f32)
    } else {
        let t = ((y - WATER_Y) as f32 / (MAPLE_FULL_H as f32 - 2.0 - WATER_Y as f32)).clamp(0.0, 1.0);
        let l = 18.0 + 14.0 * t.powf(1.65);
        let r = (MIN_W as f32 - 1.0) - (15.0 + 11.0 * t.powf(1.75));
        (l, r)
    };
    ((left + wob).round() as i32, (right + wob * 0.7).round() as i32)
}

/// Blit a sprite frame clipped strictly to `y in [min_y, max_y)` (prevents Expanded UI bleed).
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

#[allow(clippy::too_many_arguments)]
fn blend_radial_glow_clipped(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    radius: f32,
    col: [u8; 3],
    max_alpha: f32,
    min_y: i32,
    max_y: i32,
) {
    let ir = radius.ceil() as i32;
    let r2 = radius * radius;
    for dy in -ir..=ir {
        let py = cy + dy;
        if py < min_y || py >= max_y {
            continue;
        }
        for dx in -ir..=ir {
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 < r2 {
                let t = 1.0 - d2.sqrt() / radius;
                fb.blend_opaque_pixel(cx + dx, py, col, max_alpha * t * t);
            }
        }
    }
}

fn draw_line_clipped(
    fb: &mut Framebuffer,
    mut x0: i32,
    mut y0: i32,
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
    loop {
        put_clipped(fb, x0, y0, rgba, min_y, max_y);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// Crisp 5x5 pixel heart + twinkling sparkles floating upward when the user pets
/// the Maple Vale Stag Deer or Red Fox (strictly hard binary alpha, clipped to `[min_y, max_y)`).
fn draw_wildlife_heart_burst(
    fb: &mut Framebuffer,
    cx: i32,
    base_y_pos: i32,
    react_timer: f64,
    min_y: i32,
    max_y: i32,
) {
    let elapsed = (2.2 - react_timer).clamp(0.0, 2.2);
    let lift = (elapsed * 5.2).round() as i32;
    let sway = ((elapsed * 5.5).sin() * 1.6).round() as i32;
    let hx = cx + sway - 2;
    let hy = base_y_pos - lift;

    const HEART: [&str; 5] = [
        ".#.#.",
        "#H#C#",
        "#CCC#",
        ".#C#.",
        "..#..",
    ];
    for (dy, row) in HEART.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            let col = match ch {
                '#' => palette::INK_PLUM,
                'C' => palette::CORAL_FISH,
                'H' => palette::HONEY_GLOW,
                _ => continue,
            };
            put_clipped(fb, hx + dx as i32, hy + dy as i32, col, min_y, max_y);
        }
    }

    // Two twinkling golden sparkles flanking the rising heart
    let blink = ((elapsed * 8.0) as usize) % 2 == 0;
    let sp1 = if blink { palette::CREAM_PAPER } else { palette::HONEY_GLOW };
    let sp2 = if blink { palette::HONEY_GLOW } else { palette::AMBER_GOLD };
    put_clipped(fb, hx - 3, hy + 1, sp1, min_y, max_y);
    put_clipped(fb, hx + 7, hy + 2, sp2, min_y, max_y);
    if elapsed < 1.5 {
        put_clipped(fb, hx + 2, hy - 2, sp2, min_y, max_y);
    }
}

/// Render the full Maple Vale biome diorama (`180x135` tall in Peek, or cleanly cropped lower
/// `180x90` lakeside slice in Expanded `360x240` mode).
#[allow(clippy::too_many_arguments)]
pub fn render_maple_vale_diorama(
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
    let is_tall = state.ui_mode == UiMode::Minimized && (allow_peek_toolbar || fb.height >= (oy as u32) + MAPLE_FULL_H);
    let src_y0: i32 = if is_tall { 0 } else { 45 };
    let view_h: i32 = if is_tall { MAPLE_FULL_H as i32 } else { 90 };
    let min_y = oy;
    let max_y = oy + view_h;
    // Map local Maple Vale `180x135` coordinate `ly` -> framebuffer `py = base_y + ly`
    let base_y = oy - src_y0;

    // -------------------------------------------------------------------------
    // Layer 0 — Open-Left Sky Celestials (Harvest Sun / Morning Sun / Crescent Moon + Stars)
    // Drawn BEFORE hillside so sun/moon tucks organically behind the distant autumn ridge!
    // -------------------------------------------------------------------------
    match tod {
        TimeOfDay::Morning => {
            for dy in -5i32..=5 {
                for dx in -5i32..=5 {
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 22 {
                        let col = if d2 <= 9 { palette::CREAM_PAPER } else { palette::HONEY_GLOW };
                        put_clipped(fb, ox + 54 + dx, base_y + 38 + dy, col, min_y, max_y);
                    }
                }
            }
        }
        TimeOfDay::Evening => {
            for dy in -9i32..=9 {
                for dx in -9i32..=9 {
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 74 {
                        let col = if d2 <= 24 {
                            palette::CREAM_PAPER
                        } else if d2 <= 48 {
                            palette::HONEY_GLOW
                        } else {
                            palette::AMBER_GOLD
                        };
                        put_clipped(fb, ox + 54 + dx, base_y + 42 + dy, col, min_y, max_y);
                    }
                }
            }
        }
        TimeOfDay::Night => {
            for dy in -5i32..=5 {
                for dx in -5i32..=5 {
                    if dx * dx + dy * dy <= 20 && (dx - 2) * (dx - 2) + (dy + 1) * (dy + 1) > 14 {
                        put_clipped(fb, ox + 54 + dx, base_y + 28 + dy, palette::HONEY_GLOW, min_y, max_y);
                    }
                }
            }
            let twinkle = (t * 2.0) as usize;
            for (i, (sx, sy)) in [(32, 22), (44, 16), (72, 20), (88, 28), (64, 42), (102, 16)]
                .iter()
                .enumerate()
            {
                let st = (twinkle + i) % 4;
                if st < 3 {
                    let col = if st == 0 { palette::CREAM_PAPER } else { palette::HONEY_GLOW };
                    put_clipped(fb, ox + sx, base_y + sy, col, min_y, max_y);
                }
            }
        }
        TimeOfDay::Day => {
            // Crisp gentle drifting autumn cloud in open upper-left sky
            let clouds = assets.get("scenery_sky_cloud");
            let cx = ox + 36 + ((t * 0.16).sin() * 6.0).round() as i32;
            blit_clipped(fb, clouds, 0, cx, base_y + 18, None, false, min_y, max_y);
        }
    }

    // -------------------------------------------------------------------------
    // Layer 1 — Asymmetrical Terraced Autumn Hillside Village (`scenery_maple_vale_bg`)
    // -------------------------------------------------------------------------
    let bg_sheet = assets.get("scenery_maple_vale_bg");
    blit_clipped(fb, bg_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);

    // Layer 1b — Evening/Night glowing multi-paned village windows (drawn BEFORE foreground pines & wildlife!)
    if matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
        let is_night = tod == TimeOfDay::Night;
        let w_rad = if is_night { 8.5 } else { 6.0 };
        let w_alpha = if is_night { 0.34 } else { 0.18 };
        for &(wx, wy, _) in VILLAGE_WINDOWS {
            let px = ox + wx;
            let py = base_y + wy;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    put_clipped(fb, px + dx, py + dy, palette::AMBER_GOLD, min_y, max_y);
                }
            }
            put_clipped(fb, px, py, palette::HONEY_GLOW, min_y, max_y);
            blend_radial_glow_clipped(fb, px, py, w_rad, rgb(palette::AMBER_GOLD), w_alpha, min_y, max_y);
        }
    }

    // -------------------------------------------------------------------------
    // Layer 2 — Live Animated Mirror Autumn Lake Water (y = 94..132)
    // Real-time horizontally rippled reflection of the hillside village & autumn canopy!
    // -------------------------------------------------------------------------
    let water_deep = tint_rgb(rgb(palette::RIVER_DEEP), tod);
    let water_mid = tint_rgb(rgb(palette::RIVER_MID), tod);
    let water_shallow = tint_rgb(rgb(palette::RIVER_SHALLOW), tod);
    let ink_tinted = tint_rgb(rgb(palette::INK_PLUM), tod);
    let phase = (t * 2.1 * wind) as f32;

    for ly in (WATER_Y + 1)..(MAPLE_FULL_H as i32 - 2) {
        let py = base_y + ly;
        if py < min_y || py >= max_y {
            continue;
        }
        let wy = ly - (WATER_Y + 1);
        let wy_f = wy as f32;
        let base_col = if wy < 5 || wy > 32 { water_deep } else { water_mid };
        let wave_dx = ((wy_f * 0.56 + phase).sin() * (0.9 + wy_f * 0.04)).round() as i32;
        let src_y = ((WATER_Y - 1) as f32 - wy_f * 1.18).round() as i32;
        let refl_alpha = (0.58 - wy_f * 0.010).max(0.18);

        let (lb, rb) = organic_cove_bounds(ly);
        for lx in lb..=rb {
            let dist_c = ((lx - 62).abs() as f32 / 74.0).min(1.0);
            let mut c = lerp_rgb(water_shallow, base_col, (0.28 + dist_c * 0.72).min(1.0));
            if wy < 3 {
                c = lerp_rgb(c, ink_tinted, 0.35 * (3 - wy) as f32 / 3.0);
            }
            fb.put_pixel(ox + lx, py, [c[0], c[1], c[2], 255]);

            if (0..=WATER_Y).contains(&src_y) {
                let sx = (lx + wave_dx).clamp(0, MIN_W as i32 - 1) as u32;
                let mut sc = bg_sheet.pixel_in_frame(0, sx, src_y as u32);
                if sc[3] == 255 {
                    sc = apply_time_tint(sc, tod);
                    let band = if (ly + (lx / 6)) % 3 != 0 { 1.0 } else { 0.55 };
                    fb.blend_opaque_pixel(ox + lx, py, [sc[0], sc[1], sc[2]], refl_alpha * band);
                }
            }
        }

        // Golden harvest sun / morning sun shimmering path across the open-left lake!
        if matches!(tod, TimeOfDay::Evening | TimeOfDay::Morning) && (wy % 2 == 0 || wy % 5 == 1) {
            let sun_col = if tod == TimeOfDay::Evening {
                rgb(palette::AMBER_GOLD)
            } else {
                rgb(palette::HONEY_GLOW)
            };
            let sun_core = if tod == TimeOfDay::Evening {
                rgb(palette::HONEY_GLOW)
            } else {
                rgb(palette::CREAM_PAPER)
            };
            let path_hw = (9.0 + wy_f * 0.44 + (wy_f * 0.85 + phase * 0.6).sin() * 3.0).round() as i32;
            let shift = ((wy_f * 0.65 + phase * 0.5).sin() * 1.8).round() as i32;
            let peak_a = if tod == TimeOfDay::Evening { 0.40 } else { 0.24 };
            for dx in -path_hw..=path_hw {
                let lx = 54 + dx + shift;
                if lx >= lb && lx <= rb {
                    let frac = 1.0 - (dx.abs() as f32 / (path_hw as f32 + 0.5));
                    let col = if frac > 0.62 { sun_core } else { sun_col };
                    fb.blend_opaque_pixel(ox + lx, py, col, peak_a * frac * frac);
                }
            }
        }
    }

    // Gentle animated horizontal water specular shimmer streaks
    let (shim_col, shim_a) = match tod {
        TimeOfDay::Evening => (rgb(palette::HONEY_GLOW), 0.28f32),
        TimeOfDay::Night => (rgb(palette::RIVER_SHALLOW), 0.22),
        _ => (rgb(palette::WATER_FOAM), 0.26),
    };
    for (idx, (sy, sx, sw)) in [
        (WATER_Y + 4, 42, 18),
        (WATER_Y + 8, 72, 22),
        (WATER_Y + 13, 38, 16),
        (WATER_Y + 18, 92, 18),
        (WATER_Y + 24, 58, 24),
        (WATER_Y + 30, 48, 20),
        (WATER_Y + 35, 76, 20),
    ]
    .iter()
    .enumerate()
    {
        let drift = ((t * 0.7 + idx as f64 * 1.1).sin() * 2.2).round() as i32;
        let (lb, rb) = organic_cove_bounds(*sy);
        for dx in 0..*sw {
            let lx = sx + dx + drift;
            if lx >= lb && lx <= rb {
                let edge = 1.0 - ((dx as f32 - *sw as f32 * 0.5).abs() / (*sw as f32 * 0.5 + 0.5));
                blend_clipped(fb, ox + lx, base_y + sy, shim_col, shim_a * edge, min_y, max_y);
            }
        }
    }

    // Floating fallen autumn leaves drifting lazily on the mirror lake surface
    for (idx, (lx0, ly, lcol)) in [
        (36, WATER_Y + 8, palette::CORAL_FISH),
        (46, WATER_Y + 27, palette::AMBER_GOLD),
        (104, WATER_Y + 8, palette::TERRACOTTA),
        (114, WATER_Y + 22, palette::AMBER_GOLD),
        (92, WATER_Y + 32, palette::CORAL_FISH),
        (34, WATER_Y + 23, palette::SOFT_BERRY),
    ]
    .iter()
    .enumerate()
    {
        let drift = ((t * 0.45 + idx as f64 * 1.7).sin() * 2.5).round() as i32;
        let lx = lx0 + drift;
        let (lb, rb) = organic_cove_bounds(*ly);
        if lx >= lb + 2 && lx <= rb - 2 {
            let c1 = apply_time_tint(*lcol, tod);
            put_clipped(fb, ox + lx, base_y + ly, c1, min_y, max_y);
            put_clipped(fb, ox + lx + 1, base_y + ly, c1, min_y, max_y);
            blend_clipped(fb, ox + lx - 1, base_y + ly + 1, rgb(palette::WATER_FOAM), 0.34, min_y, max_y);
            blend_clipped(fb, ox + lx + 2, base_y + ly + 1, rgb(palette::WATER_FOAM), 0.34, min_y, max_y);
        }
    }

    // River Frenzy shimmering golden swimming schools on mirror lake
    if frenzy {
        for i in 0..6i32 {
            let sx = 32 + (((t * 15.0) as i32 + i * 21) % 92);
            let sy = WATER_Y + 10 + (i % 3) * 8;
            let col = if (i + (t * 6.0) as i32) % 2 == 0 {
                palette::HONEY_GLOW
            } else {
                palette::AMBER_GOLD
            };
            put_clipped(fb, ox + sx, base_y + sy, col, min_y, max_y);
            put_clipped(fb, ox + sx + 1, base_y + sy, col, min_y, max_y);
        }
    }

    // Layer 2b — Evening/Night golden window & campfire water reflections
    // Drawn strictly ON the water BEFORE Boat, Angler, Mallard Duck & Foreground Boulders!
    if matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
        for &(wx, _, is_lakeside) in VILLAGE_WINDOWS {
            if is_lakeside {
                for ry in ((WATER_Y + 3)..(WATER_Y + 23)).step_by(2) {
                    let rx = wx + ((ry as f32 * 0.65 + wx as f32 * 0.2 + phase).sin() * 1.4).round() as i32;
                    let (lb, rb) = organic_cove_bounds(ry);
                    let a = (0.50 - (ry - (WATER_Y + 3)) as f32 * 0.022).max(0.10);
                    for dx in -1..=1 {
                        let lx = rx + dx;
                        if lx >= lb && lx <= rb {
                            blend_clipped(fb, ox + lx, base_y + ry, rgb(palette::AMBER_GOLD), a, min_y, max_y);
                        }
                    }
                }
            }
        }
        // Dancing campfire water reflection (foreground boulders paint cleanly over edges in Layer 5!)
        for ry in ((WATER_Y + 18)..(MAPLE_FULL_H as i32 - 3)).step_by(2) {
            let rx = 119 + ((ry as f32 * 0.8 + phase).sin() * 2.0).round() as i32;
            let (lb, rb) = organic_cove_bounds(ry);
            let a = (0.38 - (ry - (WATER_Y + 18)) as f32 * 0.015).max(0.08);
            for dx in -5..=5 {
                let lx = rx + dx;
                if lx >= lb && lx <= rb {
                    let col = if dx.abs() > 2 {
                        rgb(palette::CORAL_FISH)
                    } else {
                        rgb(palette::AMBER_GOLD)
                    };
                    blend_clipped(fb, ox + lx, base_y + ry, col, a, min_y, max_y);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Layer 3 — Roaming Autumn Wildlife! (Stag Deer, Red Fox, Mallard Duck)
    // Positioned along clear unobstructed lakeside lanes so all 3 stay visible!
    // -------------------------------------------------------------------------
    // 3a. Spotted Autumn Stag strolling along the open-left lakeside promenade & sipping water!
    let deer_sheet = assets.get("wildlife_autumn_deer");
    let deer_cycle = t % 24.0;
    let (deer_x, deer_flip, deer_frame) = if deer_cycle < 7.5 {
        // Walk rightward along open-left promenade (x: 18 -> 50)
        let u = deer_cycle / 7.5;
        let x = 18.0 + u * 32.0;
        let f = ((t * 4.2) as usize) % 3;
        (x.round() as i32, true, f)
    } else if deer_cycle < 12.0 {
        // Pause & gently dip antlers to drink from the mirror lake!
        let drinking = deer_cycle >= 8.2 && deer_cycle <= 11.4;
        (50, true, if drinking { 3 } else { 1 })
    } else if deer_cycle < 19.5 {
        // Walk peacefully back leftward (x: 50 -> 18)
        let u = (deer_cycle - 12.0) / 7.5;
        let x = 50.0 - u * 32.0;
        let f = ((t * 4.2) as usize) % 3;
        (x.round() as i32, false, f)
    } else {
        // Calm graze/sip pause by the left autumn grove!
        let drinking = deer_cycle >= 20.2 && deer_cycle <= 23.4;
        (18, false, if drinking { 3 } else { 1 })
    };
    let deer_hop = if state.maple_deer_react_timer > 1.85 { -2 } else { 0 };
    let deer_px = ox + deer_x;
    let deer_py = base_y + 73 + deer_hop;
    blit_clipped(
        fb,
        deer_sheet,
        deer_frame,
        deer_px,
        deer_py,
        Some(tod),
        deer_flip,
        min_y,
        max_y,
    );
    if deer_py + 16 > min_y && deer_py < max_y {
        let hit_y = deer_py.max(min_y);
        let hit_h = ((deer_py + 20).min(max_y) - hit_y).max(6);
        hits.push(HitRect::new(deer_px, hit_y, 20, hit_h, UiAction::PetMapleDeer));
    }
    if state.maple_deer_react_timer > 0.0 {
        draw_wildlife_heart_burst(
            fb,
            deer_px + 10,
            deer_py - 2,
            state.maple_deer_react_timer,
            min_y,
            max_y,
        );
    }

    // 3b. Cozy Red Fox trotting playfully along the right lakeside lodges & timber pier!
    let fox_sheet = assets.get("wildlife_autumn_fox");
    let fox_cycle = (t + 2.5) % 20.0;
    let (fox_x, fox_flip, fox_frame) = if fox_cycle < 6.5 {
        // Trot leftward in front of the big right timber lodge (x: 132 -> 98)
        let u = fox_cycle / 6.5;
        let x = 132.0 - u * 34.0;
        let f = ((t * 5.5) as usize) % 3;
        (x.round() as i32, false, f)
    } else if fox_cycle < 10.0 {
        // Curious sniff pause
        (98, false, 3)
    } else if fox_cycle < 16.5 {
        // Trot back rightward (x: 98 -> 132)
        let u = (fox_cycle - 10.0) / 6.5;
        let x = 98.0 + u * 34.0;
        let f = ((t * 5.5) as usize) % 3;
        (x.round() as i32, true, f)
    } else {
        (132, true, 3)
    };
    let fox_hop = if state.maple_fox_react_timer > 1.85 {
        -3
    } else if state.maple_fox_react_timer > 1.55 {
        -1
    } else {
        0
    };
    let fox_px = ox + fox_x;
    let fox_py = base_y + 81 + fox_hop;
    blit_clipped(
        fb,
        fox_sheet,
        fox_frame,
        fox_px,
        fox_py,
        Some(tod),
        fox_flip,
        min_y,
        max_y,
    );
    if fox_py + 12 > min_y && fox_py < max_y {
        let hit_y = fox_py.max(min_y);
        let hit_h = ((fox_py + 14).min(max_y) - hit_y).max(6);
        hits.push(HitRect::new(fox_px, hit_y, 16, hit_h, UiAction::PetMapleFox));
    }
    if state.maple_fox_react_timer > 0.0 {
        draw_wildlife_heart_burst(
            fb,
            fox_px + 8,
            fox_py - 2,
            state.maple_fox_react_timer,
            min_y,
            max_y,
        );
    }

    // 3c. Gliding Autumn Mallard Duck paddling across the clear right-center mirror lake!
    let duck_sheet = assets.get("wildlife_autumn_duck");
    let duck_cycle = (t + 1.5) % 18.0;
    let (duck_x, duck_flip) = if duck_cycle < 9.0 {
        let u = duck_cycle / 9.0;
        ((96.0 + u * 26.0).round() as i32, true)
    } else {
        let u = (duck_cycle - 9.0) / 9.0;
        ((122.0 - u * 26.0).round() as i32, false)
    };
    let duck_y = WATER_Y + 14 + ((t * 0.9).sin() * 2.0).round() as i32;
    let duck_frame = ((t * 3.0) as usize) % 4;
    blit_clipped(
        fb,
        duck_sheet,
        duck_frame,
        ox + duck_x,
        base_y + duck_y,
        Some(tod),
        duck_flip,
        min_y,
        max_y,
    );

    // -------------------------------------------------------------------------
    // Layer 4 — Boat Lv.1-3, Live Paper-Doll Angler, Separated Rod, Line & Custom Bobber
    // -------------------------------------------------------------------------
    let bx = ox + 52;
    let by = base_y + WATER_Y - 3;
    let boat_frame = ((t * 2.0) as usize) % 2;
    let boat_bob = boat_frame as i32;

    // Subtle dark hull shadow on the mirror lake
    for sx in (bx + 6)..(bx + 42) {
        blend_clipped(fb, sx, by + 24, rgb(palette::INK_PLUM), 0.40, min_y, max_y);
        blend_clipped(fb, sx + 2, by + 25, rgb(palette::RIVER_DEEP), 0.28, min_y, max_y);
    }

    let boat_sprite_id = &state.cfg.boat_for_level(state.save.boat_level).sprite_id;
    blit_clipped(
        fb,
        assets.get(boat_sprite_id),
        boat_frame,
        bx,
        by + 2,
        Some(tod),
        false,
        min_y,
        max_y,
    );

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

    let char_x = bx + 11;
    let char_y = by - 14 + boat_bob;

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

    // Fishing line, custom bobber & splash ripples
    let bobber_x = ox + 39;
    let bobber_y = base_y + WATER_Y + 16;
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
                ((t * 2.6).sin() * 1.0).round() as i32
            };
            let by_live = bobber_y + bob_dy;
            let line_col = if tod == TimeOfDay::Night {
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
            for dx in [-3, -2, 2, 3] {
                blend_clipped(fb, bobber_x + 4 + dx, by_live + 6, rgb(palette::WATER_FOAM), 0.52, min_y, max_y);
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
        crate::core::biome::BiomeId::MapleVale,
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
    // Layer 5 — Non-Boxy Foreground Frame + Crackling Campfire + Woodsmoke + Si Kodock + Dock Decor
    // -------------------------------------------------------------------------
    let fg_sheet = assets.get("scenery_maple_vale_fg");
    blit_clipped(fb, fg_sheet, 0, ox, base_y, Some(tod), false, min_y, max_y);

    // Animated stone-ringed lakeside campfire (un-tinted bright flames even at Night!)
    let campfire_sheet = assets.get("prop_campfire");
    let fire_frame = ((t * 6.5) as usize) % campfire_sheet.frames.max(1);
    let fire_x = ox + 139;
    let fire_y = base_y + 96;
    blit_clipped(fb, campfire_sheet, fire_frame, fire_x, fire_y, None, false, min_y, max_y);

    // Delicate curling woodsmoke wisps rising from campfire (strictly blended onto opaque pixels!)
    for i in 0..18i32 {
        let sy = base_y + 102 - i;
        let sx = ox + 147 + ((i as f64 * 0.42 - t * 2.2).sin() * 2.0 + i as f64 * 0.10).round() as i32;
        let a = (0.24 - i as f32 * 0.01).max(0.05);
        blend_clipped(fb, sx, sy, rgb(palette::CREAM_PAPER), a, min_y, max_y);
        blend_clipped(fb, sx + 1, sy, rgb(palette::PARCHMENT_MID), a * 0.7, min_y, max_y);
    }

    // Equipped Dock Decor perched cleanly on right lakeside stone shelf
    if base_y + 94 >= min_y {
        draw_equipped_dock_decor(
            fb,
            assets,
            &state.save.equipped_decor,
            ox + 154,
            base_y + 94,
            t,
            wind,
            tod,
        );
    }

    // Clickable Si Kodock perched cozily beside the campfire on the mossy stone bank!
    if let Some(frog) = state.wildlife.frog {
        let (_, raw_fy, f_frame, flip_x) = frog.render_pose();
        let hop_dy = (raw_fy - 42).clamp(-10, 2);
        let frog_sheet = assets.get("fx_frog");
        let fx = ox + 130;
        let fy = base_y + 100 + hop_dy;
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
    // Layer 6 — Soft Valley Mist & CPU "Shader-Style" Cozy Autumn Lighting
    // -------------------------------------------------------------------------
    let mist_col = match tod {
        TimeOfDay::Morning => rgb(palette::CREAM_PAPER),
        TimeOfDay::Evening => rgb(palette::PEACH_SKIN),
        TimeOfDay::Night => rgb(palette::DENIM_COZY),
        TimeOfDay::Day => rgb(palette::PARCHMENT_MID),
    };
    let mist_strength = if weather == WeatherKind::Misty {
        0.38f32
    } else if tod == TimeOfDay::Morning {
        0.28
    } else if tod == TimeOfDay::Evening {
        0.16
    } else {
        0.12
    };
    for ly in 48..72 {
        let py = base_y + ly;
        if py < min_y || py >= max_y {
            continue;
        }
        let band = 1.0 - ((ly as f32 - 60.0).abs() / 12.5);
        if band <= 0.0 {
            continue;
        }
        for lx in 22..(MIN_W as i32 - 22) {
            let wave = 0.72 + 0.28 * (lx as f32 * 0.07 + ly as f32 * 0.28 + (t * 0.45) as f32).sin();
            fb.blend_opaque_pixel(ox + lx, py, mist_col, mist_strength * band * wave);
        }
    }

    // Warm radial campfire glow (pulsing softly!)
    let fire_flicker = (0.91 + 0.09 * (t * 5.2).sin()) as f32;
    let (fire_r, fire_a) = match tod {
        TimeOfDay::Night => (26.0f32, 0.54f32 * fire_flicker),
        TimeOfDay::Evening => (19.0, 0.36 * fire_flicker),
        _ => (11.0, 0.18 * fire_flicker),
    };
    let fcx = ox + 147;
    let fcy = base_y + 106;
    blend_radial_glow_clipped(fb, fcx, fcy, fire_r, rgb(palette::AMBER_GOLD), fire_a, min_y, max_y);
    blend_radial_glow_clipped(
        fb,
        fcx,
        fcy,
        fire_r * 0.5,
        rgb(palette::HONEY_GLOW),
        fire_a * 0.85,
        min_y,
        max_y,
    );

    // Lv.3 Boat bow lantern warm glow (Evening/Night)
    if state.save.boat_level >= 3 && matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
        let is_night = tod == TimeOfDay::Night;
        let lcx = bx + 4;
        let lcy = by + 11 + boat_bob;
        blend_radial_glow_clipped(
            fb,
            lcx,
            lcy,
            if is_night { 12.0 } else { 8.0 },
            rgb(palette::AMBER_GOLD),
            if is_night { 0.38 } else { 0.22 },
            min_y,
            max_y,
        );
    }

    // -------------------------------------------------------------------------
    // Layer 7 — Tumbling Autumn Leaves, CozyRain Ripples, Fireflies & Bottom Progress Bar
    // -------------------------------------------------------------------------
    let leaf_count = if weather == WeatherKind::Breezy { 12 } else { 7 };
    for i in 0..leaf_count {
        let seed = i as f64;
        let prog = (t * (0.14 * wind) + seed * 0.19) % 1.0;
        let ly = (18.0 + prog * 102.0) as i32;
        let lx = (158.0 - prog * 124.0 + (t * 2.1 + seed * 2.4).sin() * 7.0) as i32;
        if (12..168).contains(&lx) {
            let (c1, c2) = match i % 3 {
                0 => (palette::CORAL_FISH, palette::TERRACOTTA),
                1 => (palette::AMBER_GOLD, palette::OAK_WARM),
                _ => (palette::HONEY_GLOW, palette::AMBER_GOLD),
            };
            put_clipped(fb, ox + lx, base_y + ly, apply_time_tint(c1, tod), min_y, max_y);
            put_clipped(fb, ox + lx + 1, base_y + ly + 1, apply_time_tint(c2, tod), min_y, max_y);
        }
    }

    // Double-ring CozyRain splashes & diagonal droplets
    if weather == WeatherKind::CozyRain {
        let drop_sheet = assets.get("fx_raindrop");
        for i in 0..8i32 {
            let prog = ((t * 1.15) + (i as f64) * 0.23) % 1.0;
            let rx = 24 + ((i * 23 + ((t * 14.0) as i32)) % 132);
            let ry = (12.0 + prog * 108.0) as i32;
            blit_clipped(fb, drop_sheet, 0, ox + rx, base_y + ry, None, false, min_y, max_y);
        }
        for i in 0..4i32 {
            let phase_r = ((t * 1.9) + (i as f64) * 0.31) % 1.0;
            let sx = 34 + i * 24 + ((i * 7) % 9);
            let sy = WATER_Y + 12 + (i % 3) * 8;
            let r_outer = 1 + (phase_r * 4.5) as i32;
            let r_inner = (r_outer - 2).max(0);
            for dx in [-r_outer, r_outer] {
                blend_clipped(fb, ox + sx + dx, base_y + sy, rgb(palette::WATER_FOAM), 0.72, min_y, max_y);
            }
            if r_inner > 0 {
                for dx in [-r_inner, r_inner] {
                    blend_clipped(fb, ox + sx + dx, base_y + sy, rgb(palette::RIVER_SHALLOW), 0.55, min_y, max_y);
                }
            }
            if phase_r < 0.28 {
                put_clipped(fb, ox + sx, base_y + sy - 1, palette::WATER_FOAM, min_y, max_y);
            }
        }
    }

    // Warm Night fireflies hovering around the autumn village trees
    if tod == TimeOfDay::Night {
        let ff_sheet = assets.get("fx_firefly");
        for (i, (fx0, fy0)) in [(42, 82), (98, 66), (138, 64), (154, 86), (72, 74)]
            .iter()
            .enumerate()
        {
            let ph = t * 1.4 + i as f64 * 2.1;
            let fx = ox + fx0 + (ph.sin() * 3.0) as i32;
            let fy = base_y + fy0 + ((ph * 1.3).cos() * 2.5) as i32;
            let ff_idx = ((t * 3.0) as usize + i) % 2;
            blit_clipped(fb, ff_sheet, ff_idx, fx, fy, None, false, min_y, max_y);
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
